//! 複数行のテキストエディター（差分欄での直接編集と、競合の「結果」欄に使う）。
//! 日本語の変換中の文字に対応する。文字列は `\n` 区切りで持ち、保存のときに元の改行へ戻す。
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, Bounds, ClipboardItem, Context, ElementInputHandler, Entity, EntityInputHandler, EventEmitter,
    FocusHandle, Focusable, KeyBinding, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, TextRun, UTF16Selection,
    UniformListScrollHandle, Window, actions, canvas, div, font, point, prelude::*, px, uniform_list,
};
use kgit_core::inline::{self, Row, Vis};
use kgit_core::{DiffKind, DiffLine};
use unicode_segmentation::UnicodeSegmentation;

use crate::theme::*;

actions!(
    editor,
    [
        Left, Right, Up, Down, Home, End, Top, Bottom, PageUp, PageDown, SelLeft, SelRight, SelUp, SelDown,
        SelHome, SelEnd, Backspace, Delete, Enter, Tab, SelectAll, Copy, Cut, Paste, Undo, Redo, Save,
        WordLeft, WordRight, SelWordLeft, SelWordRight, DelWordLeft, DelWordRight, SelTop, SelBottom, SelPageUp,
        SelPageDown, Outdent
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
        KeyBinding::new("shift-backspace", Backspace, c),
        KeyBinding::new("ctrl-left", WordLeft, c),
        KeyBinding::new("ctrl-right", WordRight, c),
        KeyBinding::new("ctrl-shift-left", SelWordLeft, c),
        KeyBinding::new("ctrl-shift-right", SelWordRight, c),
        KeyBinding::new("ctrl-backspace", DelWordLeft, c),
        KeyBinding::new("ctrl-delete", DelWordRight, c),
        KeyBinding::new("ctrl-shift-home", SelTop, c),
        KeyBinding::new("ctrl-shift-end", SelBottom, c),
        KeyBinding::new("shift-pageup", SelPageUp, c),
        KeyBinding::new("shift-pagedown", SelPageDown, c),
        KeyBinding::new("shift-tab", Outdent, c),
        KeyBinding::new("ctrl-y", Redo, c),
        KeyBinding::new("ctrl-shift-z", Redo, c),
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
    /// 差分に出ていない行にかかる編集だったので、何もしなかった
    Blocked,
}

/// 取り消し・やり直しの 1 段。差分の行の対応も一緒に戻す。
struct Snap {
    text: String,
    cursor: usize,
    rows: Option<Rc<Vec<Row>>>,
}

/// 画面に出す形（タブは空白 4 つ。差分の表示と同じ）。
fn disp(line: &str) -> String {
    line.replace('\t', "    ")
}

/// 行の中のバイト位置を、`disp` した文字列での位置に直す。
fn to_disp(line: &str, off: usize) -> usize {
    off + 3 * line[..off].matches('\t').count()
}

fn from_disp(line: &str, d: usize) -> usize {
    let mut at = 0;
    for (i, c) in line.char_indices() {
        let w = if c == '\t' { 4 } else { c.len_utf8() };
        // タブの途中は、近い側に寄せる
        if at + w > d {
            return if c == '\t' && d - at >= 2 { i + 1 } else { i };
        }
        at += w;
    }
    line.len()
}

/// 単語の区切りに使う文字の種類。
fn class(c: char) -> u8 {
    match c {
        '\n' | '\r' => 0,
        c if c.is_whitespace() => 1,
        '_' => 2,
        c if c.is_ascii_alphanumeric() => 2,
        'ぁ'..='ゟ' => 3,
        'ァ'..='ヿ' => 4,
        c if c.is_alphanumeric() => 5,
        _ => 6,
    }
}

/// 差分の表示での、コードの左端（色の帯 3 + 行番号 46 × 2 + 記号 14）。左右に並べるときは（帯 3 + 行番号 46）
const DIFF_LEFT: f32 = 109.0;
const SPLIT_LEFT: f32 = 49.0;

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
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    /// 続けて打った文字を 1 回の取り消しにまとめるための、最後に打った位置
    typing: Option<usize>,
    /// 差分をそのまま編集するときの、画面の行（None なら、ファイル全体を出す普通のエディター）
    rows: Option<Rc<Vec<Row>>>,
    vis: Vec<Vis>,
    /// 見えているファイルの行
    shown: Vec<usize>,
    split: bool,
    ext: String,
    /// ドラッグで選択している間の、マウスの位置
    drag: Option<Point<Pixels>>,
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
            redo: Vec::new(),
            typing: None,
            rows: None,
            vis: Vec::new(),
            shown: Vec::new(),
            split: false,
            ext: String::new(),
            drag: None,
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

    /// 差分の画面で、そのまま編集するエディター。差分に出ていない行は見せず、触らせない。
    pub fn inline(cx: &mut Context<Self>, text: &str, rows: Vec<Row>, split: bool, ext: &str) -> Self {
        let mut e = Self::new(cx, text);
        e.split = split;
        e.ext = ext.to_string();
        e.apply_rows(Some(Rc::new(rows)));
        e
    }

    /// 保存のあとなど、中身は同じまま差分だけが新しくなったとき。カーソルと取り消しは残す。
    pub fn set_rows(&mut self, rows: Vec<Row>, cx: &mut Context<Self>) {
        self.apply_rows(Some(Rc::new(rows)));
        cx.notify();
    }

    pub fn set_split(&mut self, split: bool, cx: &mut Context<Self>) {
        self.split = split;
        self.apply_rows(self.rows.clone());
        cx.notify();
    }

    /// 作り直したエディターで、前のスクロールの位置を引き継ぐ。
    pub fn keep_scroll(&mut self, from: &Editor) {
        self.scroll = from.scroll.clone();
    }

    fn apply_rows(&mut self, rows: Option<Rc<Vec<Row>>>) {
        self.rows = rows;
        if let Some(rows) = &self.rows {
            self.vis = inline::layout(rows, self.split);
            self.shown = inline::visible(rows);
            // カーソルのある行が差分から消えたら、近くの見えている行へ移す
            let to = self.snap(self.cursor, false);
            if to != self.cursor {
                self.cursor = to;
                self.anchor = None;
            }
        }
    }

    /// 隠れている行を指す位置を、見えている行の位置に直す。
    fn snap(&self, off: usize, forward: bool) -> usize {
        if self.rows.is_none() || self.shown.is_empty() {
            return off;
        }
        let l = self.line_of(off);
        match self.shown.binary_search(&l) {
            Ok(_) => off,
            Err(i) if forward => match self.shown.get(i) {
                Some(&n) => self.starts[n],
                None => self.line_range(self.shown[i - 1]).end,
            },
            Err(0) => self.starts[self.shown[0]],
            Err(i) => self.line_range(self.shown[i - 1]).end,
        }
    }

    /// 画面に出ている行の数。
    fn count(&self) -> usize {
        if self.rows.is_some() { self.vis.len() } else { self.starts.len() }
    }

    /// 画面の `v` 番目に出ている、書き換えられるファイルの行。
    fn line_at(&self, v: usize) -> Option<usize> {
        let Some(rows) = &self.rows else { return (v < self.starts.len()).then_some(v) };
        let vis = self.vis.get(v)?;
        match rows.get(vis.right.or(vis.full)?)? {
            Row::Line { line, .. } => Some(*line),
            Row::Ghost(_) => None,
        }
    }

    /// ファイルの行が、画面の何番目に出ているか。
    fn vis_of(&self, line: usize) -> usize {
        if self.rows.is_none() {
            return line;
        }
        (0..self.vis.len()).find(|&v| self.line_at(v) == Some(line)).unwrap_or(0)
    }

    /// コードの左端の位置（エディターの左からの距離）。
    fn text_left(&self) -> Pixels {
        match (&self.rows, self.split) {
            (None, _) => px(if self.gutter { GUTTER_W } else { 8.0 }),
            (Some(_), false) => px(DIFF_LEFT),
            (Some(_), true) => {
                let w = self.bounds.map(|b| b.size.width).unwrap_or_default();
                (w - px(1.)) / 2. + px(1. + SPLIT_LEFT)
            }
        }
    }

    fn scroll_y(&self) -> Pixels {
        self.scroll.0.borrow().base_handle.offset().y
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
        self.redo.clear();
        self.typing = None;
        self.rows = None;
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
        // 改行が混ざったファイルでは \r が残っている。カーソルは \r の前まで
        s..if self.text[s..e].ends_with('\r') { e - 1 } else { e }
    }

    fn sel(&self) -> Range<usize> {
        match self.anchor {
            Some(a) if a != self.cursor => a.min(self.cursor)..a.max(self.cursor),
            _ => self.cursor..self.cursor,
        }
    }

    // ------------------------------------------------------------ 文字列の操作

    fn snapshot(&self) -> Snap {
        Snap { text: self.text.clone(), cursor: self.cursor, rows: self.rows.clone() }
    }

    fn restore(&mut self, s: Snap, cx: &mut Context<Self>) {
        self.text = s.text;
        self.cursor = s.cursor.min(self.text.len());
        self.anchor = None;
        self.marked = None;
        self.typing = None;
        self.dirty = true;
        self.reindex();
        self.apply_rows(s.rows);
        self.scroll_to_cursor();
        cx.notify();
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.undo.pop() {
            self.redo.push(self.snapshot());
            self.restore(s, cx);
        }
    }

    fn redo(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.redo.pop() {
            self.undo.push(self.snapshot());
            self.restore(s, cx);
        }
    }

    /// 書き換える。差分に出ていない行にかかるときは、何もせず false を返す。
    fn replace(&mut self, range: Range<usize>, new: &str, cx: &mut Context<Self>) -> bool {
        if self.read_only || (range.is_empty() && new.is_empty()) {
            return false;
        }
        let mut rows = None;
        if let Some(now) = &self.rows {
            let (l0, l1) = (self.line_of(range.start), self.line_of(range.end));
            let (s, e) = (self.starts[l0], self.starts.get(l1 + 1).map_or(self.text.len(), |n| n - 1));
            let old: Vec<&str> = self.text[s..e].split('\n').collect();
            let after = format!("{}{new}{}", &self.text[s..range.start], &self.text[range.end..e]);
            match inline::edit(now, l0, &old, &after.split('\n').collect::<Vec<_>>()) {
                Some(r) => rows = Some(Rc::new(r)),
                None => {
                    cx.emit(EditorEvent::Blocked);
                    return false;
                }
            }
        }
        // 続けて打った文字と、変換中の文字は、まとめて 1 回で取り消せるようにする
        let typed = new.chars().count() == 1 && new != "\n" && range.is_empty();
        if !(self.marked.is_some() || (typed && self.typing == Some(range.start))) {
            if self.undo.len() >= 200 {
                self.undo.remove(0);
            }
            let s = self.snapshot();
            self.undo.push(s);
        }
        self.redo.clear();
        self.text.replace_range(range.clone(), new);
        self.cursor = range.start + new.len();
        self.typing = (typed && new != " ").then_some(self.cursor);
        self.anchor = None;
        self.dirty = true;
        self.reindex();
        if rows.is_some() {
            self.apply_rows(rows);
        }
        self.scroll_to_cursor();
        cx.notify();
        true
    }

    fn prev_boundary(&self, off: usize) -> usize {
        self.text[..off].grapheme_indices(true).next_back().map(|(i, _)| i).unwrap_or(0)
    }

    fn next_boundary(&self, off: usize) -> usize {
        self.text[off..].graphemes(true).next().map(|g| off + g.len()).unwrap_or(self.text.len())
    }

    /// 単語の区切り（左 / 右）。
    fn word_left(&self, off: usize) -> usize {
        let mut it = self.text[..off].char_indices().rev().peekable();
        let mut at = off;
        while let Some((i, _)) = it.next_if(|(_, c)| class(*c) == 1) {
            at = i;
        }
        if let Some(&(_, c)) = it.peek() {
            let k = class(c);
            if k == 0 {
                return if at < off { at } else { self.prev_boundary(off) };
            }
            while let Some((i, _)) = it.next_if(|(_, c)| class(*c) == k) {
                at = i;
            }
        }
        at
    }

    fn word_right(&self, off: usize) -> usize {
        let Some(c) = self.text[off..].chars().next() else { return off };
        let k = class(c);
        if k == 0 {
            return self.next_boundary(off);
        }
        let rest = &self.text[off..];
        let a = rest.find(|c| class(c) != k).unwrap_or(rest.len());
        let b = rest[a..].find(|c| class(c) != 1).unwrap_or(rest.len() - a);
        off + a + b
    }

    /// `off` を含む単語の範囲（ダブルクリック用）。
    fn word_at(&self, off: usize) -> Range<usize> {
        let r = self.line_range(self.line_of(off));
        let line = &self.text[r.clone()];
        let at = off - r.start;
        let Some(c) = line[at..].chars().next().or_else(|| line.chars().next_back()) else { return off..off };
        let k = class(c);
        let a = line[..at].char_indices().rev().take_while(|(_, c)| class(*c) == k).last().map_or(at, |x| x.0);
        let b = line[at..].find(|c| class(c) != k).map_or(line.len(), |i| at + i);
        r.start + a..r.start + b
    }

    fn shape(&self, window: &Window, line: &str) -> gpui::ShapedLine {
        let line = disp(line);
        let run = TextRun {
            len: line.len(),
            font: font(self.family.clone()),
            color: fg().into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window.text_system().shape_line(SharedString::from(line), px(FONT_SIZE), &[run], None)
    }

    fn x_in_line(&self, window: &Window, off: usize) -> Pixels {
        let r = self.line_range(self.line_of(off));
        let line = &self.text[r.clone()];
        self.shape(window, line).x_for_index(to_disp(line, (off - r.start).min(line.len())))
    }

    /// 行 `line` の、左から `x` の所にある文字の位置。
    fn index_at(&self, window: &Window, line: usize, x: Pixels) -> usize {
        let r = self.line_range(line);
        let t = &self.text[r.clone()];
        r.start + from_disp(t, self.shape(window, t).closest_index_for_x(x))
    }

    fn move_to(&mut self, off: usize, select: bool, cx: &mut Context<Self>) {
        if select {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
        } else {
            self.anchor = None;
        }
        let off = off.min(self.text.len());
        self.cursor = self.snap(off, off > self.cursor);
        self.typing = None;
        self.scroll_to_cursor();
        cx.notify();
    }

    fn scroll_to_cursor(&self) {
        let l = self.vis_of(self.line_of(self.cursor));
        self.scroll.scroll_to_item(l, gpui::ScrollStrategy::Nearest);
    }

    fn vertical(&mut self, delta: isize, select: bool, window: &Window, cx: &mut Context<Self>) {
        // 差分では、削除された行や隠れている行を飛ばして、見えている行の間を動く
        let inline = self.rows.is_some();
        let n = if inline { self.shown.len() } else { self.starts.len() } as isize;
        let l = self.line_of(self.cursor);
        let at = if inline { self.shown.binary_search(&l).unwrap_or(0) } else { l } as isize;
        let t = (at + delta).clamp(0, (n - 1).max(0));
        if t == at {
            let to = if delta < 0 { 0 } else { self.text.len() };
            self.move_to(to, select, cx);
            return;
        }
        let line = if inline { self.shown[t as usize] } else { t as usize };
        let x = self.x_in_line(window, self.cursor);
        self.move_to(self.index_at(window, line, x), select, cx);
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

    /// 行の先頭へ。コードでは、まず字下げの後ろへ、もう一度押すと行頭へ。
    fn home(&mut self, select: bool, cx: &mut Context<Self>) {
        let r = self.line_range(self.line_of(self.cursor));
        let line = &self.text[r.clone()];
        let indent = r.start + line.len() - line.trim_start_matches([' ', '\t']).len();
        let to = if self.gutter && self.cursor != indent { indent } else { r.start };
        self.move_to(to, select, cx);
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

    /// 改行する。コードでは、今の行の字下げを引き継ぐ。
    fn enter(&mut self, cx: &mut Context<Self>) {
        let at = self.sel().start;
        let head = &self.text[self.starts[self.line_of(at)]..at];
        let indent = if self.gutter { &head[..head.len() - head.trim_start_matches([' ', '\t']).len()] } else { "" };
        let t = format!("\n{indent}");
        self.insert(&t, cx);
    }

    /// 字下げ 1 段ぶん。ファイルの中の使い方に合わせる。
    fn indent_unit(&self) -> &'static str {
        if !self.gutter {
            return "\t";
        }
        let mut min = usize::MAX;
        for l in self.text.split('\n').take(5000) {
            if l.starts_with('\t') {
                return "\t";
            }
            let n = l.len() - l.trim_start_matches(' ').len();
            if n >= 2 && n < l.len() {
                min = min.min(n);
            }
        }
        match min {
            usize::MAX => "\t",
            2 | 3 => "  ",
            _ => "    ",
        }
    }

    /// 選んだ行をまとめて字下げする・戻す。
    fn shift_lines(&mut self, out: bool, cx: &mut Context<Self>) {
        let unit = self.indent_unit();
        let s = self.sel();
        let l0 = self.line_of(s.start);
        let mut l1 = self.line_of(s.end);
        if l1 > l0 && s.end == self.starts[l1] {
            l1 -= 1; // 次の行の先頭まで選んでいるだけなら、その行は含めない
        }
        let range = self.starts[l0]..self.line_range(l1).end;
        let old = &self.text[range.clone()];
        let new: Vec<String> = old
            .split('\n')
            .map(|l| {
                if !out {
                    return if l.trim().is_empty() { l.to_string() } else { format!("{unit}{l}") };
                }
                let w = if unit == "\t" { 4 } else { unit.len() };
                let n = l.len() - l.trim_start_matches(' ').len();
                l.strip_prefix('\t').unwrap_or(&l[n.min(w)..]).to_string()
            })
            .collect();
        let new = new.join("\n");
        if new == old {
            return;
        }
        let multi = l1 > l0;
        let (start, delta) = (range.start, new.len() as isize - old.len() as isize);
        let cur = self.cursor;
        if self.replace(range, &new, cx) {
            if multi {
                self.anchor = Some(start);
            } else {
                self.cursor = (cur as isize + delta).max(start as isize) as usize;
            }
        }
    }

    fn tab(&mut self, cx: &mut Context<Self>) {
        let s = self.sel();
        if self.gutter && self.line_of(s.start) != self.line_of(s.end) {
            self.shift_lines(false, cx);
        } else {
            self.insert(self.indent_unit(), cx);
        }
    }

    fn select_all(&mut self, cx: &mut Context<Self>) {
        let (mut a, mut b) = (0, self.text.len());
        if self.rows.is_some() {
            // 差分では、続けて見えているひとかたまりだけを選ぶ（隠れている行を巻き込まない）
            let Ok(i) = self.shown.binary_search(&self.line_of(self.cursor)) else { return };
            let (mut lo, mut hi) = (i, i);
            while lo > 0 && self.shown[lo - 1] + 1 == self.shown[lo] {
                lo -= 1;
            }
            while hi + 1 < self.shown.len() && self.shown[hi] + 1 == self.shown[hi + 1] {
                hi += 1;
            }
            (a, b) = (self.starts[self.shown[lo]], self.line_range(self.shown[hi]).end);
        }
        self.anchor = Some(a);
        self.cursor = b;
        self.typing = None;
        cx.notify();
    }

    /// 選んでいる文字。差分では、見えている行の分だけ。
    fn selected_text(&self) -> String {
        let s = self.sel();
        if self.rows.is_none() {
            return self.text[s].to_string();
        }
        let (l0, l1) = (self.line_of(s.start), self.line_of(s.end));
        let parts: Vec<&str> = self
            .shown
            .iter()
            .filter(|l| (l0..=l1).contains(*l))
            .map(|&l| {
                let r = self.line_range(l);
                let a = r.start.max(s.start).min(r.end);
                &self.text[a..r.end.min(s.end).max(a)]
            })
            .collect();
        parts.join("\n")
    }

    /// 窓の中の位置にある文字の位置。
    fn hit(&self, pos: Point<Pixels>, window: &Window) -> usize {
        let Some(b) = self.bounds else { return self.cursor };
        let n = self.count().max(1);
        let v = ((pos.y - b.top() - self.scroll_y()) / px(LINE_H)).floor().clamp(0., (n - 1) as f32) as usize;
        if let Some(line) = self.line_at(v) {
            return self.index_at(window, line, pos.x - b.left() - self.text_left());
        }
        // 削除された行や見出しの上なら、すぐ下の行の先頭（なければ上の行の末尾）
        if let Some(l) = (v..n).find_map(|i| self.line_at(i)) {
            return self.starts[l];
        }
        (0..v).rev().find_map(|i| self.line_at(i)).map_or(self.cursor, |l| self.line_range(l).end)
    }

    fn mouse_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        let off = self.hit(ev.position, window);
        match ev.click_count {
            2 => {
                let w = self.word_at(off);
                self.anchor = Some(w.start);
                self.cursor = w.end;
                self.typing = None;
                cx.notify();
            }
            n if n >= 3 => {
                let l = self.line_of(off);
                let next = l + 1;
                let whole = next < self.starts.len() && (self.rows.is_none() || self.shown.binary_search(&next).is_ok());
                self.anchor = Some(self.starts[l]);
                self.cursor = if whole { self.starts[next] } else { self.line_range(l).end };
                self.typing = None;
                cx.notify();
            }
            _ => {
                self.move_to(off, ev.modifiers.shift, cx);
                if self.anchor.is_none() {
                    self.anchor = Some(self.cursor);
                }
                self.drag = Some(ev.position);
                // 枠の外までドラッグしたまま止めても、スクロールして選び続ける
                cx.spawn_in(window, async move |this, cx| {
                    loop {
                        cx.background_executor().timer(Duration::from_millis(50)).await;
                        let go = this.update_in(cx, |e, window, cx| {
                            let (Some(p), Some(b)) = (e.drag, e.bounds) else { return false };
                            if p.y < b.top() || p.y > b.bottom() {
                                e.drag_to(p, window, cx);
                            }
                            true
                        });
                        if !go.unwrap_or(false) {
                            break;
                        }
                    }
                })
                .detach();
            }
        }
    }

    fn drag_to(&mut self, pos: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        self.drag = Some(pos);
        let off = self.hit(pos, window);
        if off != self.cursor {
            self.move_to(off, true, cx);
        }
    }

    /// 選択範囲の帯とカーソル。`left` はコードの左端。
    fn marks(&self, line: usize, left: Pixels, window: &Window) -> (Option<gpui::Div>, Option<gpui::Div>) {
        let r = self.line_range(line);
        let t = &self.text[r.clone()];
        let sel = self.sel();
        let picked = !sel.is_empty() && sel.start <= r.end && sel.end > r.start;
        let caret = self.focus.is_focused(window) && self.cursor >= r.start && self.cursor <= r.end;
        if !picked && !caret {
            return (None, None);
        }
        let shaped = self.shape(window, t);
        let x = |off: usize| left + shaped.x_for_index(to_disp(t, off.clamp(r.start, r.end) - r.start));
        let band = picked.then(|| {
            // 改行も選ばれていれば、少しはみ出して示す
            let (x0, x1) = (x(sel.start), x(sel.end) + px(if sel.end > r.end { 6.0 } else { 0.0 }));
            div().absolute().left(x0).w(x1 - x0).h(px(LINE_H)).bg(accent()).opacity(0.35)
        });
        let caret = caret.then(|| div().absolute().left(x(self.cursor)).w(px(2.)).h(px(LINE_H)).bg(accent()));
        (band, caret)
    }

    /// 差分の 1 行。見た目は、編集できない差分と同じ。
    fn diff_row(&self, v: usize, window: &Window) -> gpui::Stateful<gpui::Div> {
        let rows = self.rows.as_ref().expect("差分のときだけ呼ぶ");
        let to_line = |i: usize| match &rows[i] {
            Row::Ghost(d) => d.clone(),
            Row::Line { line, old_no, add } => DiffLine {
                kind: if *add { DiffKind::Add } else { DiffKind::Context },
                old_no: *old_no,
                new_no: *line as u32 + 1,
                text: disp(&self.text[self.line_range(*line)]),
            },
        };
        let vis = self.vis[v];
        let row = match vis.full {
            Some(i) => crate::views::diff_row(&to_line(i), v, &self.ext),
            None => crate::views::sbs_pair(vis.left.map(to_line).as_ref(), vis.right.map(to_line).as_ref(), v, &self.ext),
        };
        let (band, caret) = self.line_at(v).map_or((None, None), |l| self.marks(l, self.text_left(), window));
        row.relative().children(band).children(caret)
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
        // 変換を終えるときは、変換中の文字を置き換えるだけ（取り消しの段は、変換の始めに積んである）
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
        if !range.is_empty() || !new.is_empty() {
            if !self.replace(range, new, cx) {
                return;
            }
        }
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
        let off = self.from_utf16(r.start);
        let v = self.vis_of(self.line_of(off));
        let x = self.x_in_line(window, off);
        let top = element.top() + self.scroll_y() + px(LINE_H * v as f32);
        Some(Bounds::new(point(element.left() + self.text_left() + x, top), gpui::size(px(2.), px(LINE_H))))
    }

    fn character_index_for_point(&mut self, _: gpui::Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        None
    }
}

impl Render for Editor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let list = uniform_list(
            "editor-lines",
            self.count(),
            cx.processor(move |this, range: Range<usize>, window, _cx| {
                let left = this.text_left();
                range
                    .map(|i| {
                        if this.rows.is_some() {
                            return this.diff_row(i, window);
                        }
                        let (band, caret) = this.marks(i, left, window);
                        let no = div().w(left).flex_none();
                        let text = if this.text.is_empty() && i == 0 {
                            div().whitespace_nowrap().text_color(dim()).child(this.placeholder.clone())
                        } else {
                            div().whitespace_nowrap().child(disp(&this.text[this.line_range(i)]))
                        };
                        div()
                            .id(("l", i))
                            .relative()
                            .h(px(LINE_H))
                            .flex()
                            .child(if this.gutter { no.pr_2().text_right().text_color(dim()).child((i + 1).to_string()) } else { no })
                            .children(band)
                            .child(text)
                            .children(caret)
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();

        div()
            .key_context("Editor")
            .track_focus(&self.focus)
            .size_full()
            .font_family(self.family.clone())
            .text_size(px(FONT_SIZE))
            .cursor_text()
            .on_mouse_down(MouseButton::Left, cx.listener(|t, ev: &MouseDownEvent, window, cx| t.mouse_down(ev, window, cx)))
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
            .on_action(cx.listener(|t, _: &Enter, _, cx| t.enter(cx)))
            .on_action(cx.listener(|t, _: &Tab, _, cx| t.tab(cx)))
            .on_action(cx.listener(|t, _: &Outdent, _, cx| t.shift_lines(true, cx)))
            .on_action(cx.listener(|t, _: &WordLeft, _, cx| t.move_to(t.word_left(t.cursor), false, cx)))
            .on_action(cx.listener(|t, _: &WordRight, _, cx| t.move_to(t.word_right(t.cursor), false, cx)))
            .on_action(cx.listener(|t, _: &SelWordLeft, _, cx| t.move_to(t.word_left(t.cursor), true, cx)))
            .on_action(cx.listener(|t, _: &SelWordRight, _, cx| t.move_to(t.word_right(t.cursor), true, cx)))
            .on_action(cx.listener(|t, _: &DelWordLeft, _, cx| {
                let s = t.sel();
                let r = if s.is_empty() { t.word_left(t.cursor)..t.cursor } else { s };
                t.replace(r, "", cx);
            }))
            .on_action(cx.listener(|t, _: &DelWordRight, _, cx| {
                let s = t.sel();
                let r = if s.is_empty() { t.cursor..t.word_right(t.cursor) } else { s };
                t.replace(r, "", cx);
            }))
            .on_action(cx.listener(|t, _: &SelTop, _, cx| t.move_to(0, true, cx)))
            .on_action(cx.listener(|t, _: &SelBottom, _, cx| t.move_to(t.text.len(), true, cx)))
            .on_action(cx.listener(|t, _: &SelPageUp, w, cx| t.vertical(-20, true, w, cx)))
            .on_action(cx.listener(|t, _: &SelPageDown, w, cx| t.vertical(20, true, w, cx)))
            .on_action(cx.listener(|t, _: &SelectAll, _, cx| t.select_all(cx)))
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
            .on_action(cx.listener(|t, _: &Undo, _, cx| t.undo(cx)))
            .on_action(cx.listener(|t, _: &Redo, _, cx| t.redo(cx)))
            .on_action(cx.listener(|_, _: &Save, _, cx| cx.emit(EditorEvent::Save)))
            .child(list)
            .child(
                // 全体の位置を記録し、文字入力（IME を含む）を受け取る
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        let focus = entity.read(cx).focus.clone();
                        entity.update(cx, |e, _| e.bounds = Some(bounds));
                        // ドラッグは枠の外に出ても追いかけるので、窓全体の動きを見る
                        if entity.read(cx).drag.is_some() {
                            let e = entity.clone();
                            window.on_mouse_event(move |ev: &MouseMoveEvent, _, window, cx| {
                                e.update(cx, |e, cx| {
                                    if e.drag.is_none() {
                                    } else if ev.pressed_button == Some(MouseButton::Left) {
                                        e.drag_to(ev.position, window, cx);
                                    } else {
                                        e.drag = None;
                                    }
                                });
                            });
                            let e = entity.clone();
                            window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                                e.update(cx, |e, _| e.drag = None);
                            });
                        }
                        window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }
}

pub fn new_editor(cx: &mut App, text: &str) -> Entity<Editor> {
    cx.new(|cx| Editor::new(cx, text))
}
