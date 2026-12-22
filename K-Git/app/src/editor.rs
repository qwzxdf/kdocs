//! 複数行のテキストエディター（差分欄での直接編集と、競合の「結果」欄に使う）。
//! 日本語の変換中の文字に対応する。文字列は `\n` 区切りで持ち、保存のときに元の改行へ戻す。
use std::ops::Range;

use gpui::{
    App, Bounds, ClipboardItem, Context, ElementInputHandler, Entity, EntityInputHandler, EventEmitter,
    FocusHandle, Focusable, KeyBinding, MouseButton, MouseDownEvent, Pixels, SharedString, TextRun, UTF16Selection,
    UniformListScrollHandle, Window, actions, canvas, div, font, point, prelude::*, px, uniform_list,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::theme::*;

actions!(
    editor,
    [
        Left, Right, Up, Down, Home, End, Top, Bottom, PageUp, PageDown, SelLeft, SelRight, SelUp, SelDown,
        SelHome, SelEnd, Backspace, Delete, Enter, Tab, SelectAll, Copy, Cut, Paste, Undo, Save
    ]
);

pub fn bind_keys(cx: &mut App) {
    let c = Some("Editor");
    cx.bind_keys([
        KeyBinding::new("left", Left, c),
        KeyBinding::new("right", Right, c),
        KeyBinding::new("up", Up, c),
        KeyBinding::new("down", Down, c),
        KeyBinding::new("home", Home, c),
        KeyBinding::new("end", End, c),
        KeyBinding::new("ctrl-home", Top, c),
        KeyBinding::new("ctrl-end", Bottom, c),
        KeyBinding::new("pageup", PageUp, c),
        KeyBinding::new("pagedown", PageDown, c),
        KeyBinding::new("shift-left", SelLeft, c),
        KeyBinding::new("shift-right", SelRight, c),
        KeyBinding::new("shift-up", SelUp, c),
        KeyBinding::new("shift-down", SelDown, c),
        KeyBinding::new("shift-home", SelHome, c),
        KeyBinding::new("shift-end", SelEnd, c),
        KeyBinding::new("backspace", Backspace, c),
        KeyBinding::new("delete", Delete, c),
        KeyBinding::new("enter", Enter, c),
        KeyBinding::new("tab", Tab, c),
        KeyBinding::new("ctrl-a", SelectAll, c),
        KeyBinding::new("ctrl-c", Copy, c),
        KeyBinding::new("ctrl-x", Cut, c),
        KeyBinding::new("ctrl-v", Paste, c),
        KeyBinding::new("ctrl-z", Undo, c),
        KeyBinding::new("ctrl-s", Save, c),
    ]);
}

pub enum EditorEvent {
    Save,
}

const LINE_H: f32 = 20.0;
const GUTTER_W: f32 = 52.0;
const FONT_SIZE: f32 = 13.0;

pub struct Editor {
    focus: FocusHandle,
    text: String,
    cursor: usize,
    anchor: Option<usize>,
    marked: Option<Range<usize>>,
    /// 行の先頭のバイト位置
    starts: Vec<usize>,
    scroll: UniformListScrollHandle,
    bounds: Option<Bounds<Pixels>>,
    undo: Vec<(String, usize)>,
    pub dirty: bool,
    pub read_only: bool,
    /// 行番号を出すか（コードの編集用。説明欄では出さない）
    pub gutter: bool,
    pub family: SharedString,
    pub placeholder: SharedString,
}

impl EventEmitter<EditorEvent> for Editor {}

impl Focusable for Editor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Editor {
    pub fn new(cx: &mut Context<Self>, text: &str) -> Self {
        let mut e = Self {
            focus: cx.focus_handle(),
            text: String::new(),
            cursor: 0,
            anchor: None,
            marked: None,
            starts: vec![0],
            scroll: UniformListScrollHandle::new(),
            bounds: None,
            undo: Vec::new(),
            dirty: false,
            read_only: false,
            gutter: true,
            family: "Cascadia Mono".into(),
            placeholder: "".into(),
        };
        e.text = text.to_string();
        e.reindex();
        e
    }

    /// 行番号なしの、普通の文章用（コミットの説明欄）。
    pub fn plain(cx: &mut Context<Self>, placeholder: &str) -> Self {
        let mut e = Self::new(cx, "");
        e.gutter = false;
        e.family = "Noto Sans JP".into();
        e.placeholder = placeholder.to_string().into();
        e
    }

    fn gutter_w(&self) -> f32 {
        if self.gutter { GUTTER_W } else { 8.0 }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// 内容を置き換える（取り消しの履歴は消す）。
    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.text = text.to_string();
        self.cursor = 0;
        self.anchor = None;
        self.marked = None;
        self.undo.clear();
        self.dirty = false;
        self.reindex();
        cx.notify();
    }

    fn reindex(&mut self) {
        self.starts.clear();
        self.starts.push(0);
        for (i, b) in self.text.bytes().enumerate() {
            if b == b'\n' {
                self.starts.push(i + 1);
            }
        }
    }

    fn line_of(&self, off: usize) -> usize {
        match self.starts.binary_search(&off) {
            Ok(i) => i,
            Err(i) => i - 1,
        }
    }

    fn line_range(&self, i: usize) -> Range<usize> {
        let s = self.starts[i];
        let e = if i + 1 < self.starts.len() { self.starts[i + 1] - 1 } else { self.text.len() };
        s..e
    }

    fn sel(&self) -> Range<usize> {
        match self.anchor {
            Some(a) if a != self.cursor => a.min(self.cursor)..a.max(self.cursor),
            _ => self.cursor..self.cursor,
        }
    }

    // ------------------------------------------------------------ 文字列の操作

    fn push_undo(&mut self) {
        if self.undo.len() >= 200 {
            self.undo.remove(0);
        }
        self.undo.push((self.text.clone(), self.cursor));
    }

    fn replace(&mut self, range: Range<usize>, new: &str, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        self.push_undo();
        self.text.replace_range(range.clone(), new);
        self.cursor = range.start + new.len();
        self.anchor = None;
        self.dirty = true;
        self.reindex();
        cx.notify();
    }

    fn prev_boundary(&self, off: usize) -> usize {
        self.text[..off].grapheme_indices(true).next_back().map(|(i, _)| i).unwrap_or(0)
    }

    fn next_boundary(&self, off: usize) -> usize {
        self.text[off..].graphemes(true).next().map(|g| off + g.len()).unwrap_or(self.text.len())
    }

    fn shape(&self, window: &Window, line: &str) -> gpui::ShapedLine {
        let run = TextRun {
            len: line.len(),
            font: font(self.family.clone()),
            color: fg().into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window.text_system().shape_line(SharedString::from(line.to_string()), px(FONT_SIZE), &[run], None)
    }

    fn x_in_line(&self, window: &Window, off: usize) -> Pixels {
        let l = self.line_of(off);
        let r = self.line_range(l);
        self.shape(window, &self.text[r.clone()]).x_for_index(off - r.start)
    }

    fn move_to(&mut self, off: usize, select: bool, cx: &mut Context<Self>) {
        if select {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
        } else {
            self.anchor = None;
        }
        self.cursor = off.min(self.text.len());
        self.scroll_to_cursor();
        cx.notify();
    }

    fn scroll_to_cursor(&self) {
        let l = self.line_of(self.cursor);
        self.scroll.scroll_to_item(l, gpui::ScrollStrategy::Nearest);
    }

    fn vertical(&mut self, delta: isize, select: bool, window: &Window, cx: &mut Context<Self>) {
        let l = self.line_of(self.cursor) as isize;
        let t = (l + delta).clamp(0, self.starts.len() as isize - 1) as usize;
        if t as isize == l {
            let to = if delta < 0 { 0 } else { self.text.len() };
            self.move_to(to, select, cx);
            return;
        }
        let x = self.x_in_line(window, self.cursor);
        let r = self.line_range(t);
        let idx = self.shape(window, &self.text[r.clone()]).closest_index_for_x(x);
        self.move_to(r.start + idx.min(r.len()), select, cx);
    }

    // ------------------------------------------------------------ アクション

    fn left(&mut self, select: bool, cx: &mut Context<Self>) {
        let s = self.sel();
        let off = if !select && !s.is_empty() { s.start } else { self.prev_boundary(self.cursor) };
        self.move_to(off, select, cx);
    }

    fn right(&mut self, select: bool, cx: &mut Context<Self>) {
        let s = self.sel();
        let off = if !select && !s.is_empty() { s.end } else { self.next_boundary(self.cursor) };
        self.move_to(off, select, cx);
    }

    fn home(&mut self, select: bool, cx: &mut Context<Self>) {
        let l = self.line_of(self.cursor);
        self.move_to(self.starts[l], select, cx);
    }

    fn end(&mut self, select: bool, cx: &mut Context<Self>) {
        let l = self.line_of(self.cursor);
        self.move_to(self.line_range(l).end, select, cx);
    }

    fn backspace(&mut self, cx: &mut Context<Self>) {
        let s = self.sel();
        if !s.is_empty() {
            self.replace(s, "", cx);
        } else if self.cursor > 0 {
            let p = self.prev_boundary(self.cursor);
            self.replace(p..self.cursor, "", cx);
        }
    }

    fn delete(&mut self, cx: &mut Context<Self>) {
        let s = self.sel();
        if !s.is_empty() {
            self.replace(s, "", cx);
        } else if self.cursor < self.text.len() {
            let n = self.next_boundary(self.cursor);
            self.replace(self.cursor..n, "", cx);
        }
    }

    fn insert(&mut self, t: &str, cx: &mut Context<Self>) {
        let s = self.sel();
        self.replace(s, t, cx);
    }

    fn selected_text(&self) -> String {
        self.text[self.sel()].to_string()
    }

    fn click(&mut self, line: usize, x: Pixels, shift: bool, window: &Window, cx: &mut Context<Self>) {
        let r = self.line_range(line.min(self.starts.len() - 1));
        let idx = self.shape(window, &self.text[r.clone()]).closest_index_for_x(x);
        self.move_to(r.start + idx.min(r.len()), shift, cx);
    }

    // ------------------------------------------------------------ UTF-16 の変換（IME 用）

    fn from_utf16(&self, o: usize) -> usize {
        let (mut b, mut u) = (0, 0);
        for ch in self.text.chars() {
            if u >= o {
                break;
            }
            u += ch.len_utf16();
            b += ch.len_utf8();
        }
        b
    }

    fn to_utf16(&self, o: usize) -> usize {
        let (mut b, mut u) = (0, 0);
        for ch in self.text.chars() {
            if b >= o {
                break;
            }
            b += ch.len_utf8();
            u += ch.len_utf16();
        }
        u
    }
}

impl EntityInputHandler for Editor {
    fn text_for_range(
        &mut self,
        r: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let b = self.from_utf16(r.start)..self.from_utf16(r.end);
        actual.replace(self.to_utf16(b.start)..self.to_utf16(b.end));
        Some(self.text[b].to_string())
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        let s = self.sel();
        Some(UTF16Selection { range: self.to_utf16(s.start)..self.to_utf16(s.end), reversed: false })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.as_ref().map(|m| self.to_utf16(m.start)..self.to_utf16(m.end))
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.marked = None;
    }

    fn replace_text_in_range(&mut self, r: Option<Range<usize>>, new: &str, _: &mut Window, cx: &mut Context<Self>) {
        let range = r
            .map(|r| self.from_utf16(r.start)..self.from_utf16(r.end))
            .or(self.marked.clone())
            .unwrap_or(self.sel());
        self.replace(range, new, cx);
        self.marked = None;
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        new: &str,
        sel: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = r
            .map(|r| self.from_utf16(r.start)..self.from_utf16(r.end))
            .or(self.marked.clone())
            .unwrap_or(self.sel());
        let start = range.start;
        self.replace(range, new, cx);
        self.marked = if new.is_empty() { None } else { Some(start..start + new.len()) };
        if let Some(s) = sel {
            let u0 = self.to_utf16(start);
            let n = new.encode_utf16().count();
            self.cursor = self.from_utf16(u0 + s.end.min(n));
        }
    }

    fn bounds_for_range(
        &mut self,
        r: Range<usize>,
        element: Bounds<Pixels>,
        window: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        // 変換候補の窓を出す位置（見えている行の中のカーソルの位置）
        let this_gutter = self.gutter_w();
        let off = self.from_utf16(r.start);
        let l = self.line_of(off);
        let x = self.x_in_line(window, off);
        let top = element.top() + px(LINE_H * (l as f32));
        Some(Bounds::new(point(element.left() + px(this_gutter) + x, top), gpui::size(px(2.), px(LINE_H))))
    }

    fn character_index_for_point(&mut self, _: gpui::Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        None
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let focused = self.focus.is_focused(window);
        let n = self.starts.len();
        let list = uniform_list(
            "editor-lines",
            n,
            cx.processor(move |this, range: Range<usize>, window, cx| {
                let sel = this.sel();
                let this_gutter = this.gutter_w();
                range
                    .map(|i| {
                        let r = this.line_range(i);
                        let line = this.text[r.clone()].to_string();
                        let shaped = this.shape(window, &line);
                        let mut row = div()
                            .id(("l", i))
                            .relative()
                            .h(px(LINE_H))
                            .flex()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                                    let left = this.bounds.map(|b| b.left()).unwrap_or_default();
                                    this.click(i, ev.position.x - left - px(this_gutter), ev.modifiers.shift, window, cx);
                                    window.focus(&this.focus, cx);
                                }),
                            )
                            .child(if this.gutter {
                                div().w(px(this_gutter)).flex_none().pr_2().text_right().text_color(dim()).child((i + 1).to_string())
                            } else {
                                div().w(px(this_gutter)).flex_none()
                            });
                        // 選択範囲
                        let ls = r.start;
                        let le = r.end;
                        if !sel.is_empty() && sel.start <= le && sel.end > ls {
                            let a = sel.start.max(ls) - ls;
                            let b = sel.end.min(le) - ls;
                            let x0 = shaped.x_for_index(a);
                            let mut x1 = shaped.x_for_index(b);
                            if sel.end > le {
                                x1 += px(6.0); // 改行も選ばれていることを示す
                            }
                            row = row.child(
                                div().absolute().left(px(this_gutter) + x0).w(x1 - x0).h(px(LINE_H)).bg(accent_bg()).opacity(0.5),
                            );
                        }
                        if this.text.is_empty() && i == 0 {
                            row = row.child(div().whitespace_nowrap().text_color(dim()).child(this.placeholder.clone()));
                        } else {
                            row = row.child(div().whitespace_nowrap().child(line));
                        }
                        if this.focus.is_focused(window) && this.cursor >= ls && this.cursor <= le {
                            let x = shaped.x_for_index(this.cursor - ls);
                            row = row.child(div().absolute().left(px(this_gutter) + x).w(px(2.)).h(px(LINE_H)).bg(accent()));
                        }
                        row
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();

        let _ = focused;
        div()
            .key_context("Editor")
            .track_focus(&self.focus)
            .size_full()
            .font_family(self.family.clone())
            .text_size(px(FONT_SIZE))
            .on_action(cx.listener(|t, _: &Left, _, cx| t.left(false, cx)))
            .on_action(cx.listener(|t, _: &Right, _, cx| t.right(false, cx)))
            .on_action(cx.listener(|t, _: &SelLeft, _, cx| t.left(true, cx)))
            .on_action(cx.listener(|t, _: &SelRight, _, cx| t.right(true, cx)))
            .on_action(cx.listener(|t, _: &Up, w, cx| t.vertical(-1, false, w, cx)))
            .on_action(cx.listener(|t, _: &Down, w, cx| t.vertical(1, false, w, cx)))
            .on_action(cx.listener(|t, _: &SelUp, w, cx| t.vertical(-1, true, w, cx)))
            .on_action(cx.listener(|t, _: &SelDown, w, cx| t.vertical(1, true, w, cx)))
            .on_action(cx.listener(|t, _: &PageUp, w, cx| t.vertical(-20, false, w, cx)))
            .on_action(cx.listener(|t, _: &PageDown, w, cx| t.vertical(20, false, w, cx)))
            .on_action(cx.listener(|t, _: &Home, _, cx| t.home(false, cx)))
            .on_action(cx.listener(|t, _: &End, _, cx| t.end(false, cx)))
            .on_action(cx.listener(|t, _: &SelHome, _, cx| t.home(true, cx)))
            .on_action(cx.listener(|t, _: &SelEnd, _, cx| t.end(true, cx)))
            .on_action(cx.listener(|t, _: &Top, _, cx| t.move_to(0, false, cx)))
            .on_action(cx.listener(|t, _: &Bottom, _, cx| {
                let n = t.text.len();
                t.move_to(n, false, cx)
            }))
            .on_action(cx.listener(|t, _: &Backspace, _, cx| t.backspace(cx)))
            .on_action(cx.listener(|t, _: &Delete, _, cx| t.delete(cx)))
            .on_action(cx.listener(|t, _: &Enter, _, cx| t.insert("\n", cx)))
            .on_action(cx.listener(|t, _: &Tab, _, cx| t.insert("\t", cx)))
            .on_action(cx.listener(|t, _: &SelectAll, _, cx| {
                t.anchor = Some(0);
                t.cursor = t.text.len();
                cx.notify();
            }))
            .on_action(cx.listener(|t, _: &Copy, _, cx| {
                if !t.sel().is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(t.selected_text()));
                }
            }))
            .on_action(cx.listener(|t, _: &Cut, _, cx| {
                if !t.sel().is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(t.selected_text()));
                    t.insert("", cx);
                }
            }))
            .on_action(cx.listener(|t, _: &Paste, _, cx| {
                if let Some(s) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    t.insert(&s.replace("\r\n", "\n").replace('\r', "\n"), cx);
                }
            }))
            .on_action(cx.listener(|t, _: &Undo, _, cx| {
                if let Some((s, c)) = t.undo.pop() {
                    t.text = s;
                    t.cursor = c.min(t.text.len());
                    t.anchor = None;
                    t.dirty = true;
                    t.reindex();
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|_, _: &Save, _, cx| cx.emit(EditorEvent::Save)))
            .child(list)
            .child(
                // 全体の位置を記録し、文字入力（IME を含む）を受け取る
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        let focus = entity.read(cx).focus.clone();
                        entity.update(cx, |e, _| e.bounds = Some(bounds));
                        window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
                    },
                )
                .absolute()
                .size_full(),
            )
    }
}

pub fn new_editor(cx: &mut App, text: &str) -> Entity<Editor> {
    cx.new(|cx| Editor::new(cx, text))
}
