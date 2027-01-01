//! 画面の描画。
use std::ops::Range;

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, ease_out_quint, relative, AnyElement, Bounds, Context, Div, ElementId, FontWeight, Focusable, IntoElement, MouseButton, Render, Rgba,
    SharedString, Stateful, Window, actions, canvas, deferred, div, point, prelude::*, px, rgba, size, uniform_list,
};
use kgit_core::conflict::{Choice, Segment};
use kgit_core::encoding::Eol;
use kgit_core::parse::format_rel_time;
use kgit_core::settings;
use kgit_core::{BranchInfo, Commit, DiffKind, DiffLine, FileChange, RefKind};

use crate::app::*;
use crate::help::help;
use crate::theme::*;

/// 等幅（コード・差分・コミット ID）。Windows 11 に入っている Cascadia Mono。
pub const MONO: &str = "Cascadia Mono";

actions!(kgit, [DoCommit, Refresh, CloseDialog, Submit, OpenFolder, FocusFilter, OpenSettings]);

/// 記号の文字 → アイコンの名前
fn icon_name(g: char) -> Option<&'static str> {
    Some(match g {
        '🔔' => "bell", '⚙' => "gear", '🗎' => "file", '✎' => "pencil", '↺' => "history", '▤' => "repo", '⑂' => "branch", '◈' => "tag", '☁' => "cloud",
        '⤒' => "upload", '⤓' => "download", '⟳' => "refresh", '⌄' => "chevron", '✓' => "check", '−' | '－' => "minus", '＋' => "plus", '➜' => "arrow",
        '⚠' => "alert", '▷' => "play", '✕' => "close", '↶' => "undo", '💾' => "save", '⇄' => "swap", '☼' => "pilcrow",
        _ => return None,
    })
}

/// 記号の文字を、線のアイコン（SVG）に置き換える。知らない文字は、文字のまま出す。
fn icon(g: &str, size: f32, color: Rgba) -> AnyElement {
    match g.chars().next().and_then(icon_name) {
        Some(n) => gpui::svg().path(format!("icons/{n}.svg")).size(px(size)).flex_none().text_color(color).into_any_element(),
        None => div().text_size(px(size)).text_color(color).child(g.to_string()).into_any_element(),
    }
}

/// ボタンの文字の頭にある記号を、アイコンにして並べる。
fn label_parts(label: SharedString, color: Rgba) -> Vec<AnyElement> {
    let first = label.chars().next();
    match first.and_then(icon_name) {
        Some(_) => {
            let rest: String = label.chars().skip(1).collect::<String>().trim_start().to_string();
            vec![icon(&label[..first.unwrap().len_utf8()], 14., color), div().child(rest).into_any_element()]
        }
        None => vec![div().child(label).into_any_element()],
    }
}

pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, enabled: bool) -> Stateful<Div> {
    let b = div()
        .id(id)
        .px_4()
        .h(px(32.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded_md()
        .border_1()
        .border_color(border())
        .text_size(px(13.))
        .whitespace_nowrap()
        .children(label_parts(label.into(), if enabled { fg() } else { dim() }));
    if enabled {
        b.bg(panel_hi()).hover(|s| s.bg(hover())).cursor_pointer().text_color(fg())
    } else {
        b.bg(panel_hi()).text_color(dim()).opacity(0.7)
    }
}

/// 主ボタン（ティールの地）。使えないときは地を落とす。
pub fn primary(id: impl Into<ElementId>, label: impl Into<SharedString>, enabled: bool) -> Stateful<Div> {
    let b = div()
        .id(id)
        .px_4()
        .h(px(32.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded_md()
        .text_size(px(13.))
        .whitespace_nowrap()
        .children(label_parts(label.into(), on_primary()));
    if enabled {
        b.bg(crate::theme::primary()).text_color(on_primary()).cursor_pointer().hover(|s| s.opacity(0.9))
    } else {
        b.bg(accent()).text_color(on_primary()).opacity(0.75)
    }
}

fn checkbox(id: impl Into<ElementId>, checked: bool, partial: bool) -> Stateful<Div> {
    let b = div()
        .id(id)
        .w(px(20.))
        .h(px(20.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .cursor_pointer()
        .text_size(px(13.))
        .hover(|s| s.border_color(dim()));
    if checked || partial {
        b.bg(accent()).border_color(accent()).text_color(on_primary()).child(icon(if partial { "−" } else { "✓" }, 14., on_primary()))
    } else {
        b.bg(input_bg()).border_color(dim())
    }
}

/// 拡張子の小さい札（文字と色）。
fn ext_badge(name: &str) -> (String, Rgba) {
    let ext = name.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
    let up3: String = ext.to_ascii_uppercase().chars().take(3).collect();
    let (t, c): (String, u32) = match ext.as_str() {
        "cpp" | "cc" | "cxx" | "ixx" | "cppm" => ("C++".into(), 0x00599C),
        "c" => ("C".into(), 0x5C6BC0),
        "h" | "hh" => ("H".into(), 0x8E6FD8),
        "hpp" | "hxx" => ("H++".into(), 0x8E6FD8),
        "inl" => ("INL".into(), 0x8E6FD8),
        "cs" => ("C#".into(), 0x68217A),
        "hlsl" | "hlsli" | "shader" => ("HLS".into(), 0x2E9E9E),
        "fx" | "fxh" => ("FX".into(), 0x2E9E9E),
        "glsl" => ("GLS".into(), 0x5586A4),
        "sln" | "slnx" => ("SLN".into(), 0x854CC7),
        "vcxproj" => ("VC".into(), 0x854CC7),
        "csproj" => ("CSP".into(), 0x854CC7),
        "props" | "targets" | "filters" => ("PRP".into(), 0x854CC7),
        "cmake" => ("CMK".into(), 0x3F8F3F),
        "py" => ("PY".into(), 0x3776AB),
        "js" | "mjs" => ("JS".into(), 0xF0DB4F),
        "ts" => ("TS".into(), 0x3178C6),
        "rs" => ("RS".into(), 0xDEA584),
        "json" => ("{}".into(), 0xCBCB41),
        "yml" | "yaml" => ("YML".into(), 0xCB171E),
        "toml" => ("TML".into(), 0x9C4221),
        "ini" | "cfg" | "editorconfig" => ("CFG".into(), 0x6D8086),
        "xml" | "xsd" => ("XML".into(), 0xE37933),
        "xaml" => ("XAM".into(), 0x0C7BD4),
        "md" | "markdown" => ("MD".into(), 0x519ABA),
        "txt" => ("TXT".into(), 0x78909C),
        "html" | "htm" => ("HTM".into(), 0xE34C26),
        "css" => ("CSS".into(), 0x264DE4),
        "svg" => ("SVG".into(), 0xFFB13B),
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "tga" | "dds" => (up3.clone(), 0x26A69A),
        "ps1" => ("PS".into(), 0x012456),
        "sh" => ("SH".into(), 0x4EAA25),
        "bat" | "cmd" => ("BAT".into(), 0x4D4D4D),
        "gitignore" | "gitattributes" => ("GIT".into(), 0xF05133),
        "vsix" => ("VSX".into(), 0x854CC7),
        "iss" => ("ISS".into(), 0x6D4C41),
        "exe" | "dll" | "lib" => (up3.clone(), 0x5E6AD2),
        "zip" | "7z" | "rar" => (up3.clone(), 0xF9A825),
        _ => (up3.clone(), 0x78909C),
    };
    (if t.is_empty() { "—".to_string() } else { t }, gpui::rgb(c))
}

/// 行の中に置く、小さい文字だけのボタン。
fn link(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .px_2()
        .h(px(22.))
        .flex()
        .flex_none()
        .items_center()
        .rounded_sm()
        .text_size(px(12.))
        .text_color(dim())
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|s| s.bg(panel_hi()).text_color(fg()))
        .child(label.into())
}

fn status_color(c: char) -> Rgba {
    match c {
        'A' | '?' => add_fg(),
        'D' => del_fg(),
        'U' => warn(),
        _ => accent(),
    }
}

fn lane_color(i: u8) -> Rgba {
    const C: [u32; 8] = [0x4c8bf5, 0xe5aa28, 0x3fb950, 0xf47067, 0xb083f0, 0x39c5cf, 0xff8fb1, 0xa5d6a7];
    gpui::rgb(C[(i % 8) as usize])
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn heading(t: impl Into<SharedString>) -> Div {
    div().px_2().h(px(26.)).flex().items_center().text_size(px(12.)).text_color(dim()).child(t.into())
}

impl KGit {
    /// 操作の横に置く「？」。押すと説明と、実際に実行される git の命令が出る。
    fn help_btn(&self, key: &'static str, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id(SharedString::from(format!("help-{key}")))
            .w(px(20.))
            .h(px(20.))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(border())
            .text_size(px(11.))
            .text_color(dim())
            .cursor_pointer()
            .hover(|s| s.bg(panel_hi()).text_color(fg()))
            .child("?")
            .on_click(cx.listener(move |this, _, _, cx| {
                let (t, b, c) = help(key);
                this.dialog = Some(Dialog::Info { title: t.into(), body: format!("{b}\n\n実行される命令: {c}") });
                cx.notify();
            }))
    }

    // ------------------------------------------------------------ 上: メニューバー・ツールバー

    fn menu_items(i: usize, signed_in: bool) -> Vec<Option<(&'static str, &'static str, MenuAct)>> {
        use MenuAct::*;
        let m = |l, k, a| Some((l, k, a));
        match i {
            0 => vec![m("フォルダーを開く…", "Ctrl+O", OpenFolder), m("クローン…", "", Clone), None, m("フォルダーを GitHub に公開…", "", PublishFolder), None, m("設定…", "Ctrl+,", Settings), None, m("終了", "", Quit)],
            1 => vec![m("今のリポジトリを公開…", "", Publish), None, m("フェッチ", "", Fetch), m("プル", "", Pull), m("プッシュ", "", Push), None, m("再読み込み", "F5", Reload), None, m("文字コード・改行をそろえる…", "", Encoding)],
            2 => vec![m("新しいブランチ…", "", NewBranch), m("ブランチ・タグの管理…", "", Branches), m("タグを作る…", "", NewTag)],
            3 => vec![m("変更をスタッシュ…", "", StashNow), m("スタッシュの一覧…", "", Stashes)],
            4 => vec![m("変更", "", ShowChanges), m("履歴", "", ShowHistory), m("履歴を絞り込む", "Ctrl+F", FilterHistory), None, m("テーマを切り替える", "", ToggleTheme)],
            5 => vec![m("文字コード・改行をそろえる…", "", Encoding), m("設定…", "Ctrl+,", Settings)],
            6 => vec![if signed_in { m("サインアウト", "", GhSignOut) } else { m("サインイン…", "", GhSignIn) }],
            _ => vec![
                m("フェッチ・プル・プッシュとは", "", Help("fetch")),
                m("コミットとは", "", Help("commit")),
                m("ブランチ・マージ・リベースとは", "", Help("branch")),
                m("スタッシュとは", "", Help("stash")),
                m("タグとは", "", Help("tag")),
                m("文字コード・改行とは", "", Help("encoding")),
            ],
        }
    }

    /// ドロップダウンやメニューの、浮かぶ箱。
    fn flyout(w: f32) -> Div {
        div()
            .absolute()
            .top(px(34.))
            .left(px(0.))
            .w(px(w))
            .p_1()
            .flex()
            .flex_col()
            .rounded_lg()
            .bg(flyout())
            .border_1()
            .border_color(border())
            .shadow_lg()
            .occlude()
    }

    fn fly_row(id: impl Into<ElementId>, label: String, right: String, on: bool) -> Stateful<Div> {
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .px_3()
            .h(px(32.))
            .rounded_md()
            .cursor_pointer()
            .text_size(px(13.))
            .bg(if on { select() } else { flyout() })
            .hover(|s| s.bg(hover()))
            .child(div().overflow_hidden().whitespace_nowrap().child(label))
            .child(div().text_size(px(12.)).text_color(dim()).child(right))
    }

    /// 実行中だけ動く、細い進捗バー（終わりが分からない処理用）。
    fn progress_bar(&self) -> AnyElement {
        let track = div().h(px(3.)).flex_none().w_full().relative().overflow_hidden();
        if self.busy.is_none() {
            return track.into_any_element();
        }
        track
            .child(
                div()
                    .absolute()
                    .top_0()
                    .h_full()
                    .w(relative(0.3))
                    .rounded_full()
                    .bg(accent())
                    .with_animation("progress", Animation::new(Duration::from_millis(1300)).repeat().with_easing(gpui::ease_in_out), |el, t| el.left(relative(-0.3 + 1.3 * t))),
            )
            .into_any_element()
    }

    fn menubar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let gh_label = match &self.gh {
            Some((l, _)) => format!("GitHub: {l}"),
            None => "GitHub にログイン".to_string(),
        };
        let names: Vec<String> = ["ファイル", "リポジトリ", "ブランチ", "スタッシュ", "表示", "ツール", gh_label.as_str(), "ヘルプ"].iter().map(|s| s.to_string()).collect();
        let mut bar = div().h(px(38.)).flex_none().flex().items_center().px_3().gap_0p5();
        // ヘルプまでは左に並べ、「GitHub にログイン」だけ ウィンドウの右はしに置く
        for i in [0usize, 1, 2, 3, 4, 5, 7, 99, 6] {
            if i == 99 {
                bar = bar.child(div().flex_1());
                continue;
            }
            let n = &names[i];
            let open = self.pop == Some(Pop::Menu(i));
            let mut item = div().relative().child(
                div()
                    .id(("menu", i))
                    .px_3()
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .rounded_md()
                    .text_size(px(13.))
                    .cursor_pointer()
                    .bg(if open { hover() } else { bg() })
                    .hover(|s| s.bg(hover()))
                    .child(n.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.pop = Some(Pop::Menu(i));
                        cx.notify();
                    })),
            );
            if open {
                let mut f = Self::flyout(if i == 6 { 200. } else { 280. });
                if i == 6 {
                    // 右はしのメニューは、右をそろえて 左へ開く
                    let item_w = n.chars().count() as f32 * 7.2 + 26.;
                    f = f.left(px(item_w - 200.));
                }
                for (k, it) in Self::menu_items(i, self.gh.is_some()).into_iter().enumerate() {
                    match it {
                        None => f = f.child(div().h_px().my_1().mx_2().bg(border())),
                        Some((label, key, a)) => {
                            f = f.child(Self::fly_row(("mi", i * 100 + k), label.into(), key.into(), false).on_click(cx.listener(move |this, _, _, cx| this.do_menu(a, cx))));
                        }
                    }
                }
                item = item.child(deferred(f.with_animation("fly", Animation::new(Duration::from_millis(170)).with_easing(ease_out_quint()), |el, t| el.opacity(t).mt(px(-8. * (1. - t))))).with_priority(10));
            }
            bar = bar.child(item);
        }
        bar
    }

    /// 左に置く縦長のブランチ一覧。押すと切り替わる。
    fn branch_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = div().id("branch-side-list").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap_0p5().px_2().pb_2();
        let heading = |t: String| div().px_2().pt_3().pb_1().text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(dim()).child(t);
        if let Some(d) = &self.data {
            let mut local: Vec<_> = d.branches.iter().filter(|b| b.kind == RefKind::Local).collect();
            local.sort_by(|a, b| b.head.cmp(&a.head).then(b.time.cmp(&a.time)));
            list = list.child(heading(format!("ローカル（{}）", local.len())));
            for (i, b) in local.into_iter().enumerate() {
                let name = b.name.clone();
                let n_menu = b.name.clone();
                let head = b.head;
                list = list.child(
                    div()
                        .id(("bs-l", i))
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .h(px(28.))
                        .rounded_md()
                        .text_size(px(13.))
                        .cursor_pointer()
                        .bg(if head { select() } else { panel() })
                        .hover(|s| s.bg(hover()))
                        .child(icon("⑂", 14., if head { accent() } else { dim() }))
                        .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().font_weight(if head { FontWeight::SEMIBOLD } else { FontWeight::NORMAL }).child(b.name.clone()))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !head {
                                this.switch(&name, cx);
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                                let mut items: Vec<(String, CtxAct)> = Vec::new();
                                if !head {
                                    items.push(("切り替える".into(), CtxAct::Switch(n_menu.clone())));
                                    items.push(("今のブランチに マージ".into(), CtxAct::Merge(n_menu.clone())));
                                    items.push(("今のブランチを、これの上へ リベース".into(), CtxAct::Rebase(n_menu.clone())));
                                }
                                items.push(("名前を変える".into(), CtxAct::RenameBranch(n_menu.clone())));
                                items.push(("プッシュ".into(), CtxAct::PushBranch(n_menu.clone())));
                                items.push(("ブランチ名をコピー".into(), CtxAct::CopyText(n_menu.clone())));
                                if !head {
                                    items.push(("削除".into(), CtxAct::DeleteBranch(n_menu.clone())));
                                }
                                this.ctx = Some((ev.position, items));
                                cx.notify();
                            }),
                        ),
                );
            }
            let remote: Vec<_> = d.branches.iter().filter(|b| b.kind == RefKind::Remote).collect();
            if !remote.is_empty() {
                list = list.child(heading(format!("リモート（{}）", remote.len())));
                for (i, b) in remote.into_iter().enumerate() {
                    let name = b.name.clone();
                    let n_menu = b.name.clone();
                    list = list.child(
                        div()
                            .id(("bs-r", i))
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_2()
                            .h(px(26.))
                            .rounded_md()
                            .text_size(px(12.))
                            .text_color(dim())
                            .cursor_pointer()
                            .hover(|s| s.bg(hover()).text_color(fg()))
                            .child(icon("☁", 13., dim()))
                            .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().child(b.name.clone()))
                            .on_click(cx.listener(move |this, _, _, cx| this.switch_remote(&name, cx)))
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                                    this.ctx = Some((
                                        ev.position,
                                        vec![
                                            ("取得して切り替える".into(), CtxAct::SwitchRemote(n_menu.clone())),
                                            ("今のブランチに マージ".into(), CtxAct::Merge(n_menu.clone())),
                                            ("ブランチ名をコピー".into(), CtxAct::CopyText(n_menu.clone())),
                                            ("リモートから削除".into(), CtxAct::DeleteRemote(n_menu.clone())),
                                        ],
                                    ));
                                    cx.notify();
                                }),
                            ),
                    );
                }
            }
        }
        div()
            .flex()
            .flex_col()
            .w(px(210.))
            .flex_none()
            .h_full()
            .child(div().px_4().pt_4().pb_1().flex().items_center().gap_2().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child(icon("⑂", 15., accent())).child("ブランチ"))
            .child(list)
            .child(
                div()
                    .p_2()
                    .child(button("bs-new", "＋ 新しいブランチ", true).w_full().on_click(cx.listener(|this, _, _, cx| this.do_menu(MenuAct::NewBranch, cx)))),
            )
    }

    fn tool_card(id: &'static str, icon_s: &str, title: String, value: String, chev: bool, w: f32, enabled: bool) -> Stateful<Div> {
        let c = div()
            .id(id)
            .w(px(w))
            .h(px(48.))
            .flex_none()
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .rounded_lg()
            .bg(if enabled { panel() } else { bg() })
            .border_1()
            .border_color(border())
            .child(div().w(px(22.)).flex().justify_center().child(icon(icon_s, 20., if enabled { fg() } else { dim() })))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().text_size(px(11.)).text_color(dim()).whitespace_nowrap().child(title))
                    .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).overflow_hidden().whitespace_nowrap().text_color(if enabled { fg() } else { dim() }).child(value)),
            )
            .children(chev.then(|| icon("⌄", 14., dim())));
        if enabled { c.cursor_pointer().hover(|s| s.bg(hover())) } else { c }
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let repo_name = self.cur.and_then(|i| self.settings.repos.get(i)).map(|r| settings::base_name(&r.path)).unwrap_or_else(|| "選んでください".into());
        let st = self.data.as_ref().map(|d| &d.status);
        let branch = st.map(|s| if s.detached { "(HEAD 分離)".to_string() } else { s.branch.clone() }).unwrap_or_else(|| "—".into());
        let remote = self.data.as_ref().and_then(|d| d.remotes.first().cloned()).unwrap_or_else(|| "origin".into());
        let no_remote = self.data.as_ref().is_some_and(|d| d.remotes.is_empty() && !d.status.detached);
        let (title, sub, icon) = match st {
            _ if no_remote => ("リポジトリを公開".to_string(), "まだ GitHub にありません".to_string(), "⤒"),
            _ if self.can_publish_branch() => ("ブランチを公開（プッシュ）".to_string(), format!("このブランチは まだ {remote} にありません"), "⤒"),
            Some(s) if s.behind > 0 && !s.upstream.is_empty() => (format!("プル {remote}"), format!("{} 件の新しい変更", s.behind), "⤓"),
            Some(s) if s.ahead > 0 => (format!("プッシュ {remote}"), format!("{} 件のコミット", s.ahead), "⤒"),
            _ => (
                format!("フェッチ {remote}"),
                match self.last_fetch {
                    Some(t) => format!("最終 {}", format_rel_time(t, now())),
                    None => "まだ フェッチ していません".into(),
                },
                "⟳",
            ),
        };
        let idle = self.busy.is_none() && self.data.is_some() && (!self.data.as_ref().is_some_and(|d| d.remotes.is_empty()) || no_remote);

        let mut repo_card = div().relative().child(Self::tool_card("t-repo", "▤", "リポジトリ".into(), repo_name, true, 220., true).on_click(cx.listener(|this, _, _, cx| {
            this.pop = Some(Pop::Repo);
            cx.notify();
        })));
        if self.pop == Some(Pop::Repo) {
            let mut f = Self::flyout(320.).top(px(58.));
            for (i, r) in self.settings.repos.iter().enumerate() {
                let sel = self.cur == Some(i);
                let name = settings::base_name(&r.path);
                f = f.child(Self::fly_row(("pr", i), name, if sel { "✓".into() } else { String::new() }, sel).on_click(cx.listener(move |this, _, _, cx| {
                    this.pop = None;
                    this.select_repo(i, cx);
                })));
            }
            f = f
                .child(div().h_px().my_1().mx_2().bg(border()))
                .child(Self::fly_row("pr-add", "フォルダーを追加…".into(), "Ctrl+O".into(), false).on_click(cx.listener(|this, _, _, cx| this.do_menu(MenuAct::OpenFolder, cx))))
                .child(Self::fly_row("pr-pub", "フォルダーを GitHub に公開…".into(), String::new(), false).on_click(cx.listener(|this, _, _, cx| this.do_menu(MenuAct::PublishFolder, cx))))
                .child(Self::fly_row("pr-clone", "クローン…".into(), String::new(), false).on_click(cx.listener(|this, _, _, cx| this.do_menu(MenuAct::Clone, cx))));
            if let Some(i) = self.cur {
                f = f.child(Self::fly_row("pr-rm", "このリポジトリを一覧から外す".into(), String::new(), false).on_click(cx.listener(move |this, _, _, cx| {
                    this.pop = None;
                    this.remove_repo(i, cx);
                })));
            }
            repo_card = repo_card.child(deferred(f.with_animation("fly", Animation::new(Duration::from_millis(170)).with_easing(ease_out_quint()), |el, t| el.opacity(t).mt(px(-8. * (1. - t))))).with_priority(10));
        }

        let mut branch_card = div().relative().child(Self::tool_card("t-branch", "⑂", "ブランチ".into(), branch, true, 200., self.data.is_some()).on_click(cx.listener(|this, _, _, cx| {
            if this.data.is_some() {
                this.pop = Some(Pop::Branch);
                cx.notify();
            }
        })));
        if self.pop == Some(Pop::Branch) {
            let mut f = Self::flyout(300.).top(px(58.)).max_h(px(480.));
            if let Some(d) = &self.data {
                let mut local: Vec<_> = d.branches.iter().filter(|b| b.kind == RefKind::Local).collect();
                local.sort_by(|a, b| b.head.cmp(&a.head).then(b.time.cmp(&a.time)));
                for (i, b) in local.into_iter().enumerate() {
                    let name = b.name.clone();
                    let head = b.head;
                    f = f.child(Self::fly_row(("pb", i), b.name.clone(), if head { "●".into() } else { String::new() }, head).on_click(cx.listener(move |this, _, _, cx| {
                        this.pop = None;
                        if !head {
                            this.switch(&name, cx);
                        }
                        cx.notify();
                    })));
                }
            }
            f = f
                .child(div().h_px().my_1().mx_2().bg(border()))
                .child(Self::fly_row("pb-new", "新しいブランチ…".into(), String::new(), false).on_click(cx.listener(|this, _, _, cx| this.do_menu(MenuAct::NewBranch, cx))))
                .child(Self::fly_row("pb-mng", "ブランチ・タグの管理…".into(), String::new(), false).on_click(cx.listener(|this, _, _, cx| this.do_menu(MenuAct::Branches, cx))));
            branch_card = branch_card.child(deferred(f.with_animation("fly", Animation::new(Duration::from_millis(170)).with_easing(ease_out_quint()), |el, t| el.opacity(t).mt(px(-8. * (1. - t))))).with_priority(10));
        }

        div()
            .h(px(78.))
            .flex_none()
            .flex()
            .items_center()
            .gap_3()
            .px(px(20.))
            .child(repo_card)
            .child(Self::tool_card("t-sync", icon, title, sub, false, 290., idle).on_click(cx.listener(|this, _, _, cx| this.primary_sync(cx))))
            .child(Self::tool_card("t-pubf", "＋", "新しく GitHub に公開".into(), "フォルダーを選ぶ…".into(), false, 210., self.busy.is_none()).on_click(cx.listener(|this, _, _, cx| {
                if this.busy.is_none() {
                    this.pick_publish_folder(cx);
                }
            })))
            .child(div().flex_1())
            .child(
                div()
                    .id("t-bell")
                    .w(px(40.))
                    .h(px(36.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_lg()
                    .bg(panel_hi())
                    .cursor_pointer()
                    .hover(|s| s.bg(hover()))
                    .child(self::icon("🔔", 18., warn()))
                    .on_click(cx.listener(|this, _, _, cx| {
                        let body = this.log.as_ref().map(|(_, t)| t.clone()).unwrap_or_else(|| "通知はありません".into());
                        this.dialog = Some(Dialog::Info { title: "通知".into(), body });
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("t-gear")
                    .w(px(40.))
                    .h(px(36.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_lg()
                    .bg(panel())
                    .cursor_pointer()
                    .hover(|s| s.bg(hover()))
                    .child(self::icon("⚙", 19., fg()))
                    .on_click(cx.listener(|this, _, _, cx| this.do_menu(MenuAct::Settings, cx))),
            )
    }

    /// 直前の操作を元に戻す帯（ブランチの削除・マージ・切り替えなど）。
    fn undo_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (label, _) = self.undo.as_ref()?;
        let idle = self.busy.is_none();
        Some(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_3()
                .mx_5()
                .mb_2()
                .px_4()
                .h(px(40.))
                .rounded_lg()
                .bg(panel_hi())
                .border_1()
                .border_color(border())
                .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_size(px(13.)).child(format!("{label}を、元に戻せます")))
                .child(button("undo-op", "↶ 元に戻す", idle).on_click(cx.listener(|this, _, _, cx| this.do_undo(cx))))
                .child(button("undo-x", "✕", true).on_click(cx.listener(|this, _, _, cx| {
                    this.undo = None;
                    cx.notify();
                })))
                .into_any_element(),
        )
    }

    /// 新しい版があるときの帯。
    fn update_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let u = self.update.as_ref()?;
        let busy = self.updating;
        Some(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_3()
                .mx_5()
                .mb_2()
                .px_4()
                .h(px(40.))
                .rounded_lg()
                .bg(panel_hi())
                .border_1()
                .border_color(border())
                .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_size(px(13.)).child(if busy {
                    "更新をダウンロードしています…".to_string()
                } else {
                    format!("新しい版 {} があります", u.version)
                }))
                .child(button("update-go", "更新して再起動", !busy).on_click(cx.listener(|this, _, _, cx| this.do_update(cx))))
                .child(button("update-x", "✕", true).on_click(cx.listener(|this, _, _, cx| {
                    this.update = None;
                    cx.notify();
                })))
                .into_any_element(),
        )
    }

    /// リベース・マージなどの途中で出す帯。
    fn trouble_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let st = &self.data.as_ref()?.status;
        if !st.in_trouble() {
            return None;
        }
        let what = if st.rebasing {
            "リベース中"
        } else if st.merging {
            "マージ中"
        } else if st.picking {
            "チェリーピック中"
        } else if st.reverting {
            "リバート中"
        } else {
            "競合があります"
        };
        let n = st.conflict_count();
        let in_progress = st.rebasing || st.merging || st.picking || st.reverting;
        let rebasing = st.rebasing;
        let idle = self.busy.is_none();
        Some(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap_2()
                .p_4()
                .bg(warn_bg())
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(div().w(px(20.)).h(px(20.)).flex_none().flex().items_center().justify_center().rounded_full().bg(warn()).text_color(on_primary()).text_size(px(12.)).font_weight(FontWeight::BOLD).child("!"))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(what))
                                .child(div().text_size(px(13.)).child(if n > 0 { format!("{n} 件の競合があります。ファイルを選んで解決してください") } else { "競合は解決しました。続行を押してください".to_string() })),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .children(in_progress.then(|| button("continue", "▷ 続行", idle && n == 0).on_click(cx.listener(|this, _, _, cx| this.continue_or_abort(false, cx)))))
                        .children((in_progress && rebasing).then(|| button("skip", "このコミットを飛ばす", idle).on_click(cx.listener(|this, _, _, cx| this.skip_rebase(cx)))))
                        .children(in_progress.then(|| button("abort", "✕ 中止", idle).on_click(cx.listener(|this, _, _, cx| this.continue_or_abort(true, cx))))),
                )
                .into_any_element(),
        )
    }

    fn tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tab = |id: &'static str, icon_s: &str, label: String, t: Tab, cur: Tab, cx: &mut Context<Self>| {
            div()
                .id(id)
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .cursor_pointer()
                .text_size(px(14.))
                .text_color(if t == cur { fg() } else { dim() })
                .hover(|s| s.text_color(fg()))
                .child(div().flex().items_center().gap_2().child(icon(icon_s, 15., if t == cur { accent() } else { dim() })).child(label))
                .child(div().w(px(22.)).h(px(3.)).rounded_full().bg(if t == cur { accent() } else { panel() }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this.flush_inline(cx) {
                        return;
                    }
                    this.tab = t;
                    this.set_diff(Vec::new());
                    if matches!(this.right, Right::Diff) {
                        this.sel_file = None;
                    }
                    cx.notify();
                }))
        };
        let n = self.data.as_ref().map(|d| d.status.files.len()).unwrap_or(0);
        div()
            .flex()
            .flex_none()
            .gap_5()
            .px_5()
            .pt_4()
            .pb_2()
            .child(tab("tab-changes", "✎", format!("変更 {n}"), Tab::Changes, self.tab, cx))
            .child(tab("tab-history", "↺", "履歴".into(), Tab::History, self.tab, cx))
    }

    // ------------------------------------------------------------ 変更

    fn file_row(&self, f: &FileChange, idx: usize, order: &std::sync::Arc<Vec<String>>, cx: &mut Context<Self>) -> impl IntoElement {
        let mark = if f.conflicted { 'U' } else if f.staged() && !f.unstaged() { f.x } else if f.untracked() { '?' } else if f.unstaged() { f.y } else { f.x };
        let sel = self.sel_file.as_ref().is_some_and(|(p, _)| *p == f.path) || self.sel_files.contains(&f.path);
        let path = f.path.clone();
        let order = order.clone();
        let p2 = f.path.clone();
        let (dir, name) = match f.path.trim_end_matches('/').rfind('/') {
            Some(i) => (f.path[..=i].to_string(), f.path[i + 1..].to_string()),
            None => (String::new(), f.path.clone()),
        };
        let conflicted = f.conflicted;
        let staged_all = f.staged() && !f.unstaged() && !f.untracked();
        let partial = f.staged() && (f.unstaged() || f.untracked());
        let (icon, icol, ibg) = match mark {
            'U' => ("⚠", del_fg(), del_bg()),
            'A' | '?' => ("＋", add_fg(), add_bg()),
            'D' => ("－", del_fg(), del_bg()),
            'R' | 'C' => ("➜", accent(), hunk_bg()),
            _ => ("✎", warn(), warn_bg()),
        };
        let (add, del) = self.data.as_ref().and_then(|d| d.stats.get(&f.path).copied()).unwrap_or((0, 0));
        let (badge, bcol) = ext_badge(&name);
        let is_dir = f.path.ends_with('/');
        let (c1, c2, c3, c4) = (f.path.clone(), f.path.clone(), f.path.clone(), f.path.clone());
        let mut row = div()
            .id(("file", idx))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                    let mut items = vec![("パスをコピー".to_string(), CtxAct::CopyText(c1.clone())), ("エクスプローラーで表示".to_string(), CtxAct::Reveal(c1.clone()))];
                    if !conflicted {
                        items.insert(0, ("編集".into(), CtxAct::EditFile(c2.clone())));
                        items.insert(1, if staged_all { ("ステージを外す".into(), CtxAct::UnstageFile(c2.clone())) } else { ("ステージする".into(), CtxAct::StageFile(c2.clone())) });
                        items.insert(2, ("変更を破棄".into(), CtxAct::DiscardFile(c3.clone())));
                        items.insert(3, ("無視に追加".into(), CtxAct::IgnoreFile(c4.clone())));
                    }
                    this.ctx = Some((ev.position, items));
                    cx.notify();
                }),
            )
            .flex()
            .items_center()
            .gap_3()
            .mx_2()
            .px_3()
            .h(px(38.))
            .rounded_md()
            .cursor_pointer()
            .bg(if sel { select() } else { panel() })
            .hover(|s| s.bg(hover()))
            .on_click(cx.listener(move |this, ev: &gpui::ClickEvent, _, cx| {
                if conflicted {
                    this.open_conflict(path.clone(), cx)
                } else {
                    this.click_file(path.clone(), &order, ev.modifiers(), cx)
                }
            }));
        row = row
            .child(checkbox(("chk", idx), staged_all, partial).on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                if conflicted {
                    this.open_conflict(p2.clone(), cx)
                } else if this.sel_files.len() > 1 && this.sel_files.contains(&p2) {
                    // 複数選んでいるときは、選んだ全部をまとめてステージ（全部ステージ済みなら解除）
                    let all = this.sel_files.clone();
                    this.stage_files(all, !staged_all, cx)
                } else {
                    this.toggle_file(&p2, cx)
                }
            })))
            .child(div().w(px(26.)).h(px(26.)).flex_none().flex().items_center().justify_center().rounded_md().bg(ibg).text_color(icol).child(self::icon(icon, 14., icol)))
            .child(div().min_w(px(30.)).flex_none().flex().justify_center().px_1().py_0p5().rounded_sm().bg(bcol).text_color(gpui::white()).text_size(px(10.)).font_weight(FontWeight::BOLD).opacity(0.85).child(if is_dir { "DIR".to_string() } else { badge }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(px(13.))
                    .child(div().flex().child(div().font_weight(FontWeight::SEMIBOLD).child(name)).child(div().text_color(dim()).text_size(px(11.)).pl_2().child(dir))),
            );
        if add > 0 {
            row = row.child(div().text_size(px(12.)).text_color(add_fg()).child(format!("+{add}")));
        }
        if del > 0 {
            row = row.child(div().text_size(px(12.)).text_color(del_fg()).child(format!("-{del}")));
        }
        row
    }

    fn changes_pane(&self, cx: &mut Context<Self>) -> AnyElement {
        let q = self.file_filter.read(cx).text().trim().to_lowercase();
        let mut conflicts = Vec::new();
        let mut rows = Vec::new();
        let mut all_staged = true;
        let mut any = false;
        // 画面に出ている順のパス（Shift + クリックの範囲に使う。競合のファイルは除く）
        let order: std::sync::Arc<Vec<String>> = std::sync::Arc::new(
            self.data.as_ref().map(|d| d.status.files.iter().filter(|f| !f.conflicted && (q.is_empty() || f.path.to_lowercase().contains(&q))).map(|f| f.path.clone()).collect()).unwrap_or_default(),
        );
        if let Some(d) = &self.data {
            for (i, f) in d.status.files.iter().enumerate() {
                if !q.is_empty() && !f.path.to_lowercase().contains(&q) {
                    continue;
                }
                if f.conflicted {
                    conflicts.push(self.file_row(f, i, &order, cx).into_any_element());
                } else {
                    any = true;
                    if !(f.staged() && !f.unstaged() && !f.untracked()) {
                        all_staged = false;
                    }
                    rows.push(self.file_row(f, i, &order, cx).into_any_element());
                }
            }
        }
        let mut list = div().id("files").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap_0p5();
        if !conflicts.is_empty() {
            list = list
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_5()
                        .h(px(30.))
                        .child(div().w(px(8.)).h(px(8.)).rounded_full().bg(del_fg()))
                        .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(dim()).child("競合を解決する"))
                        .child(div().px_2().rounded_full().bg(panel_hi()).text_size(px(11.)).child(conflicts.len().to_string())),
                )
                .children(conflicts);
        }
        list = list.children(rows);
        if self.data.as_ref().is_some_and(|d| d.status.files.is_empty()) {
            list = list.child(div().p_6().text_center().text_size(px(13.)).text_color(dim()).child("変更はありません"));
        }
        let idle = self.busy.is_none();
        let amend = self.amend;
        let tlen = self.msg.read(cx).content.chars().count();
        let branch = self.data.as_ref().map(|d| d.status.branch.clone()).unwrap_or_default();
        // Push 前（まだリモートにない）のコミットだけ、取り消せる
        let undo = self.last_commit.clone().filter(|_| self.data.as_ref().is_some_and(|d| d.status.ahead > 0 || d.status.upstream.is_empty()));
        div()
            .w(px(450.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .child(self.tabs(cx))
            .children(self.trouble_banner(cx))
            .children(self.update_bar(cx))
            .children(self.undo_bar(cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_5()
                    .py_2()
                    .child(div().flex().items_center().gap_2().child(checkbox("chk-all", any && all_staged, false).on_click(cx.listener(|this, _, _, cx| this.toggle_all(cx)))).child(div().text_size(px(13.)).child("すべて")))
                    .child(div().flex_1().px_3().py_1p5().rounded_md().bg(input_bg()).child(self.file_filter.clone())),
            )
            .child(list)
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .child(div().px_3().py_2().rounded_md().bg(input_bg()).border_1().border_color(border()).child(self.msg.clone()))
                    .child(div().h(px(96.)).px_2().py_2().rounded_md().bg(input_bg()).border_1().border_color(border()).overflow_hidden().child(self.desc.clone()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("amend")
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .cursor_pointer()
                                    .text_size(px(13.))
                                    .child(checkbox("chk-amend", amend, false))
                                    .child("直前のコミットを修正する（amend）")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.amend = !this.amend;
                                        cx.notify();
                                    })),
                            )
                            .child(self.help_btn("commit", cx))
                            .child(div().flex_1())
                            .child(div().text_size(px(12.)).text_color(if tlen > 72 { warn() } else { dim() }).child(format!("{tlen} / 72"))),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(primary("commit", format!("✓ {branch} にコミット"), idle).flex_1().on_click(cx.listener(|this, _, _, cx| this.commit(false, cx))))
                            .child(button("commit-push", "⤒ コミットして プッシュ", idle).flex_1().on_click(cx.listener(|this, _, _, cx| this.commit(true, cx)))),
                    )
                    .children(undo.map(|t| {
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(panel_hi())
                            .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_size(px(12.)).child(format!("コミットしました：{t}")))
                            .child(button("undo", "↶ Undo", idle).on_click(cx.listener(|this, _, _, cx| this.undo_commit(cx))))
                    })),
            )
            .into_any_element()
    }

    // ------------------------------------------------------------ 右: 差分・編集・競合

    fn right_pane(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.right {
            Right::Diff => self.diff_pane(cx).into_any_element(),
            Right::Edit(st) => {
                let dirty = st.editor.read(cx).dirty;
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(px(40.))
                            .flex_none()
                            .px_3()
                            .flex()
                            .items_center()
                            .gap_2()
                            .border_b_1()
                            .border_color(border())
                            .child(div().text_size(px(13.)).child(format!("編集: {}{}", st.path, if dirty { "（未保存）" } else { "" })))
                            .child(div().flex_1())
                            .child(button("save", "保存（Ctrl+S）", dirty).on_click(cx.listener(|this, _, _, cx| this.save_editor(cx))))
                            .child(button("close-edit", "閉じる", true).on_click(cx.listener(|this, _, _, cx| {
                                this.close_right(cx);
                                this.reload(cx, true);
                            }))),
                    )
                    .child(div().flex_1().min_h_0().bg(input_bg()).child(st.editor.clone()))
                    .into_any_element()
            }
            Right::Conflict(st) => self.conflict_pane(st, cx).into_any_element(),
        }
    }

    /// 差分そのもの（行番号つき）。何も選んでいないときは案内を出す。
    fn diff_body(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.diff.is_empty() {
            if self.diff_loading || self.sel_commit.as_deref().is_some_and(|h| self.detail.as_ref().is_none_or(|d| d.hash != h)) {
                return div().flex_1().min_w_0().into_any_element();
            }
            return if self.sel_file.is_some() || self.detail.is_some() {
                div().flex_1().flex().items_center().justify_center().text_color(dim()).child("差分はありません").into_any_element()
            } else {
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .items_center()
                    .justify_center()
                    .child(icon("🗎", 44., dim()))
                    .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child("差分を表示します"))
                    .child(div().text_size(px(12.)).text_color(dim()).child("左の一覧から ファイルやコミットを選んでください"))
                    .into_any_element()
            };
        }
        // 作業中の変更は、そのままクリックして書き換えられる
        if let (Tab::Changes, Some(il)) = (self.tab, &self.inline) {
            return div().flex_1().min_w_0().min_h_0().child(il.editor.clone()).into_any_element();
        }
        if self.side_by_side {
            let rows = {
                let mut c = self.sbs_cache.borrow_mut();
                match c.as_ref() {
                    Some((rev, r)) if *rev == self.diff_rev => r.clone(),
                    _ => {
                        let r = std::rc::Rc::new(pair_lines(&self.diff));
                        *c = Some((self.diff_rev, r.clone()));
                        r
                    }
                }
            };
            return uniform_list(
                "diff-sbs",
                rows.len(),
                cx.processor(move |this, range: Range<usize>, _w, _cx| {
                    let ext = ext_of(&this.diff_title);
                    range.map(|i| sbs_row(&this.diff, rows[i], i, &ext)).collect::<Vec<_>>()
                }),
            )
            .track_scroll(&self.diff_scroll)
            .flex_1()
            .into_any_element();
        }
        uniform_list(
            "diff",
            self.diff.len(),
            cx.processor(|this, range: Range<usize>, _w, _cx| {
                let ext = ext_of(&this.diff_title);
                range.map(|i| diff_row(&this.diff[i], i, &ext)).collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.diff_scroll)
        .flex_1()
        .into_any_element()
    }

    fn diff_pane(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.sel_file.clone();
        let (add, del) = selected
            .as_ref()
            .and_then(|(p, _)| self.data.as_ref().and_then(|d| d.stats.get(p).copied()))
            .unwrap_or((0, 0));
        let dirty = self.tab == Tab::Changes && self.inline.as_ref().is_some_and(|il| il.editor.read(cx).dirty);
        let mut head = div().h(px(52.)).flex_none().px_4().flex().items_center().gap_3();
        if let Some((p, _)) = selected.clone() {
            let name = p.rsplit('/').next().unwrap_or(&p).to_string();
            head = head
                .children(dirty.then(|| div().flex_none().text_size(px(12.)).text_color(warn()).child("●")))
                .child(div().min_w_0().overflow_hidden().whitespace_nowrap().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child(name))
                .children((add > 0).then(|| div().text_size(px(12.)).text_color(add_fg()).child(format!("+{add}"))))
                .children((del > 0).then(|| div().text_size(px(12.)).text_color(del_fg()).child(format!("−{del}"))));
        }
        head = head.child(div().flex_1());
        if self.tab == Tab::Changes {
            if let Some((p, _)) = selected {
                if dirty {
                    head = head
                        .child(primary("il-save", "保存（Ctrl+S）", true).on_click(cx.listener(|this, _, _, cx| {
                            this.flush_inline(cx);
                        })))
                        .child(button("il-cancel", "取り消す", true).on_click(cx.listener(|this, _, _, cx| this.cancel_inline(cx))));
                }
                if !dirty {
                    // 書きかけのときは、保存と取り消しを出すぶん、場所を空ける
                    head = head.child(button("a-edit", "✎ ファイル全体", true).on_click(cx.listener(move |this, _, _, cx| this.start_edit(p.clone(), cx))));
                }
            }
        }
        let ws = self.ignore_ws;
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(head.child(button("sbs", "⇄ 左右に並べる", true).bg(if self.side_by_side { select() } else { panel_hi() }).on_click(cx.listener(|this, _, _, cx| {
                this.side_by_side = !this.side_by_side;
                let split = this.side_by_side;
                if let Some(il) = &this.inline {
                    il.editor.update(cx, |e, cx| e.set_split(split, cx));
                }
                cx.notify();
            }))).child(button("ws", "☼ 空白を無視", true).bg(if ws { select() } else { panel_hi() }).on_click(cx.listener(|this, _, _, cx| this.toggle_ws(cx)))))
            .child(self.diff_body(cx))
    }

    fn conflict_pane(&self, st: &ConflictState, cx: &mut Context<Self>) -> impl IntoElement {
        let total = kgit_core::conflict::conflict_count(&st.segs);
        let left = st.results.iter().filter(|e| e.read(cx).text().is_empty()).count();
        let mono = |t: String| div().font_family(MONO).text_size(px(12.)).text_color(dim()).whitespace_nowrap().overflow_hidden().child(t);
        let mut body = div().id("cards").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap_2().px_4().pb_3();
        let mut n = 0usize;
        for s in &st.segs {
            match s {
                Segment::Text(t) => {
                    // 長い文脈は、前と後ろの数行だけ見せる
                    let lines: Vec<&str> = t.trim_end_matches('\n').split('\n').collect();
                    let mut col = div().flex().flex_col();
                    if lines.len() > 8 {
                        for l in &lines[..3] {
                            col = col.child(mono(l.to_string()));
                        }
                        col = col.child(mono(format!("…（{} 行）", lines.len() - 6)));
                        for l in &lines[lines.len() - 3..] {
                            col = col.child(mono(l.to_string()));
                        }
                    } else if !t.is_empty() {
                        for l in lines {
                            col = col.child(mono(l.to_string()));
                        }
                    }
                    body = body.child(col);
                }
                Segment::Conflict { ours, theirs, ours_label, theirs_label, choice } => {
                    let i = n;
                    n += 1;
                    let resolved = !st.results[i].read(cx).text().is_empty();
                    let pick = |id: &'static str, label: &str, c: Choice, cx: &mut Context<Self>| {
                        let on = *choice == c && resolved;
                        button((id, i), label.to_string(), true).bg(if on { accent_bg() } else { panel_hi() }).on_click(cx.listener(move |this, _, _, cx| this.resolve_choice(i, c, cx)))
                    };
                    let side = |label: &str, sub: &str, text: &str, color: Rgba, tint: Rgba| {
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .gap_2()
                            .rounded_md()
                            .bg(tint)
                            .child(div().w(px(3.)).flex_none().rounded_l_md().bg(color))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .py_1p5()
                                    .pr_2()
                                    .flex()
                                    .flex_col()
                                    .child(div().flex().gap_2().text_size(px(12.)).text_color(color).font_weight(FontWeight::SEMIBOLD).child(label.to_string()).child(sub.to_string()))
                                    .child(
                                        div()
                                            .font_family(MONO)
                                            .text_size(px(12.))
                                            .max_h(px(96.))
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(if text.is_empty() { "（なし）".to_string() } else { text.trim_end().to_string() }),
                                    ),
                            )
                    };
                    body = body.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_3()
                            .rounded_lg()
                            .bg(panel_hi())
                            .child(
                                div()
                                    .flex()
                                    .justify_between()
                                    .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(format!("競合 {} / {}", i + 1, total)))
                                    .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(if resolved { add_fg() } else { warn() }).child(if resolved { "解決済み" } else { "未解決" })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(side("手元（ours）", ours_label, ours, add_fg(), add_bg()))
                                    .child(side("相手（theirs）", theirs_label, theirs, rgba(0x4c8bf5ff).into(), rgba(0x4c8bf526).into())),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(pick("c-ours", "手元を採用", Choice::Ours, cx))
                                    .child(pick("c-theirs", "相手を採用", Choice::Theirs, cx))
                                    .child(pick("c-both", "両方（手元 → 相手）", Choice::Both, cx))
                                    .child(pick("c-both2", "両方（相手 → 手元）", Choice::BothReverse, cx)),
                            )
                            .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).child("結果（直接書き換えられます）"))
                            .child(div().h(px(64.)).px_2().py_1().rounded_md().bg(input_bg()).overflow_hidden().child(st.results[i].clone())),
                    );
                }
            }
        }
        if total == 0 {
            body = body.child(div().text_size(px(13.)).text_color(dim()).child("このファイルには競合のマーカーがありません（片方で削除・変更された競合など）。どちらの版を使うか選んでください。"));
        }
        let (p1, p2) = (st.path.clone(), st.path.clone());
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .px_4()
                    .pt_4()
                    .pb_2()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().flex().gap_3().items_baseline().child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child(st.path.clone())).child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child(if total > 0 { format!("競合 {total} 件") } else { "競合".to_string() })))
                    .child(div().text_size(px(12.)).text_color(dim()).child("左（手元）と右（相手）を見比べて 採用するボタンを押してください。「結果」の欄は 直接書き換えられます。")),
            )
            .child(body)
            .child(
                div()
                    .flex_none()
                    .px_4()
                    .py_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(if left == 0 { add_fg() } else { fg() }).child(if left == 0 { "すべて解決しました".to_string() } else { format!("未解決 {left} 件") }))
                    .child(div().flex_1())
                    .child(button("whole-ours", "✓ すべて手元", total > 0 || true).on_click(cx.listener(move |this, _, _, cx| {
                        if total == 0 { this.resolve_whole(&p1, true, cx) } else { this.resolve_all(Choice::Ours, cx) }
                    })))
                    .child(button("whole-theirs", "✓ すべて相手", true).on_click(cx.listener(move |this, _, _, cx| {
                        if total == 0 { this.resolve_whole(&p2, false, cx) } else { this.resolve_all(Choice::Theirs, cx) }
                    })))
                    .child(button("close-conflict", "✕ あとにする", true).on_click(cx.listener(|this, _, _, cx| this.close_right(cx))))
                    .child(primary("save-conflict", "💾 保存して解決済みにする", left == 0 && self.busy.is_none()).on_click(cx.listener(|this, _, _, cx| this.save_conflict(cx)))),
            )
    }

    // ------------------------------------------------------------ 履歴

    /// 左: 履歴の一覧（絞り込み つき）。
    fn history_pane(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(d) = &self.data else { return div().into_any_element() };
        let q = self.filter.read(cx).text().trim().to_lowercase();
        let filtering = !q.is_empty();
        self.filtered = if filtering {
            d.commits
                .iter()
                .enumerate()
                .filter(|(_, c)| c.subject.to_lowercase().contains(&q) || c.author.to_lowercase().contains(&q) || c.hash.starts_with(&q) || c.refs.iter().any(|r| r.name.to_lowercase().contains(&q)))
                .map(|(i, _)| i)
                .collect()
        } else {
            (0..d.commits.len()).collect()
        };
        let lanes = if filtering { 0 } else { d.max_lanes.min(10) };
        let list = uniform_list(
            "history",
            self.filtered.len(),
            cx.processor(move |this, range: Range<usize>, _w, cx| {
                let Some(d) = &this.data else { return Vec::new() };
                range
                    .filter_map(|k| {
                        let i = *this.filtered.get(k)?;
                        let c = &d.commits[i];
                        let sel = this.sel_commit.as_deref() == Some(c.hash.as_str());
                        let hash = c.hash.clone();
                        let (h2, h3, h4, h5) = (c.hash.clone(), c.hash.clone(), c.hash.clone(), c.hash.clone());
                        let stats = d.commit_stats.get(&c.hash).copied().unwrap_or((0, 0));
                        Some(
                            commit_row(c, k, lanes, sel, stats)
                                .on_click(cx.listener(move |this, _, _, cx| this.show_commit(hash.clone(), cx)))
                                .on_mouse_down(
                                    MouseButton::Right,
                                    cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                                        this.ctx = Some((
                                            ev.position,
                                            vec![
                                                ("ここからブランチを作る".into(), CtxAct::BranchAt(h2.clone())),
                                                ("タグを付ける".into(), CtxAct::TagAt(h3.clone())),
                                                ("チェリーピック".into(), CtxAct::CherryPick(h4.clone())),
                                                ("リバート".into(), CtxAct::Revert(h5.clone())),
                                                ("コミット ID をコピー".into(), CtxAct::CopyText(h2.clone())),
                                                ("ここまで戻す（変更は残す）".into(), CtxAct::ResetSoft(h2.clone())),
                                                ("ここまで戻す（変更も捨てる）".into(), CtxAct::ResetHard(h2.clone())),
                                                ("このコミットをチェックアウト".into(), CtxAct::Checkout(h2.clone())),
                                            ],
                                        ));
                                        cx.notify();
                                    }),
                                ),
                        )
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.history_scroll)
        .flex_1();
        div()
            .w(px(360.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .child(self.tabs(cx))
            .children(self.trouble_banner(cx))
            .children(self.update_bar(cx))
            .children(self.undo_bar(cx))
            .child(div().px_3().py_2().child(div().px_3().py_1p5().rounded_md().bg(input_bg()).child(self.filter.clone())))
            .child(list)
            .into_any_element()
    }

    /// 右: 選んだコミットの情報（題名・ID・作者・日時・変更ファイル）と、差分。
    fn history_right(&self, cx: &mut Context<Self>) -> AnyElement {
        // 切り替えた直後は、新しい情報が届くまで前のコミットの情報を出したままにする（消して出し直すとちらつく）
        let loaded = self.detail.clone().filter(|_| self.sel_commit.is_some());
        let loading = loaded.is_none();
        // 1 つ目を読んでいる間も、同じ幅の情報欄を出しておく（差分の幅が変わらないように）
        let Some(dt) = loaded.or_else(|| self.placeholder_detail()) else {
            return self.diff_pane(cx).into_any_element();
        };
        let (title, body) = match dt.message.trim().split_once('\n') {
            Some((t, b)) => (t.trim().to_string(), b.trim().to_string()),
            None => (dt.message.trim().to_string(), String::new()),
        };
        let (ta, td) = self.data.as_ref().and_then(|d| d.commit_stats.get(&dt.hash).copied()).unwrap_or((0, 0));
        let label = |t: &str| div().w(px(62.)).flex_none().text_size(px(11.)).text_color(dim()).child(t.to_string());
        let hash = dt.hash.clone();
        let mut files = div().id("cfiles").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap_0p5();
        for (i, f) in dt.files.iter().enumerate() {
            let p = f.path.clone();
            let name = f.path.rsplit('/').next().unwrap_or(&f.path).to_string();
            let dir = f.path.rsplit_once('/').map(|x| format!("{}/", x.0)).unwrap_or_default();
            let (badge, bcol) = ext_badge(&name);
            let sel = self.sel_cfile.as_deref() == Some(f.path.as_str());
            files = files.child(
                div()
                    .id(("cf", i))
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .px_1p5()
                    .h(px(24.))
                    .rounded_sm()
                    .cursor_pointer()
                    .bg(if sel { select() } else { panel() })
                    .hover(|s| s.bg(hover()))
                    .on_click(cx.listener(move |this, _, _, cx| this.show_commit_file(p.clone(), cx)))
                    .child(div().w(px(26.)).h(px(14.)).flex_none().flex().items_center().justify_center().rounded_sm().bg(bcol).text_color(gpui::white()).text_size(px(8.)).font_weight(FontWeight::BOLD).opacity(0.85).child(badge))
                    .child(div().flex_none().max_w(px(150.)).overflow_hidden().whitespace_nowrap().text_size(px(12.)).child(name))
                    .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_size(px(10.)).text_color(dim()).child(dir)),
            );
        }
        let info = div()
            .w(px(280.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .gap_2()
            .px_3()
            .pb_3()
            .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child(title))
            .children((!body.is_empty()).then(|| div().id("cbody").max_h(px(110.)).overflow_y_scroll().text_size(px(12.)).text_color(dim()).child(body)))
            .child(div().h_px().my_1().bg(border()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(label("コミット ID"))
                    .child(
                        div()
                            .id("cid")
                            .px_2()
                            .py_0p5()
                            .rounded_md()
                            .bg(panel_hi())
                            .cursor_pointer()
                            .hover(|s| s.bg(hover()))
                            .font_family(MONO)
                            .text_size(px(12.))
                            .font_weight(FontWeight::BOLD)
                            .child(hash[..hash.len().min(7)].to_string())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(hash.clone()));
                                this.log = Some((true, "コミット ID をコピーしました".into()));
                                cx.notify();
                            })),
                    ),
            )
            .child(div().flex().gap_2().child(label("作者")).child(div().flex().flex_col().child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(dt.author.clone())).child(div().text_size(px(11.)).text_color(dim()).child(dt.email.clone()))))
            .child(div().flex().items_center().gap_2().child(label("日時")).child(div().text_size(px(12.)).child(dt.date.clone())))
            .child(div().pt_1().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(if loading { dim() } else { fg() }).child(if loading { "読み込み中…".to_string() } else { format!("{} 件の変更ファイル", dt.files.len()) }))
            .child(files);
        let ws = self.ignore_ws;
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(52.))
                    .flex_none()
                    .px_4()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(div().min_w_0().overflow_hidden().whitespace_nowrap().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child(self.diff_title.clone()))
                    .children((ta > 0).then(|| div().text_size(px(12.)).text_color(add_fg()).child(format!("+{ta}"))))
                    .children((td > 0).then(|| div().text_size(px(12.)).text_color(del_fg()).child(format!("−{td}"))))
                    .child(div().flex_1())
                    .child(button("sbs", "⇄ 左右に並べる", true).bg(if self.side_by_side { select() } else { panel_hi() }).on_click(cx.listener(|this, _, _, cx| {
                        this.side_by_side = !this.side_by_side;
                        cx.notify();
                    })))
                    .child(button("ws", "☼ 空白を無視", true).bg(if ws { select() } else { panel_hi() }).on_click(cx.listener(|this, _, _, cx| this.toggle_ws(cx)))),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .overflow_hidden()
                    .flex()
                    .child(info)
                    .child(div().w_px().flex_none().bg(border()))
                    .child(self.diff_body(cx)),
            )
            .into_any_element()
    }

    // ------------------------------------------------------------ ブランチ・タグ

    fn branches_pane(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(d) = &self.data else { return div().into_any_element() };
        let idle = self.busy.is_none();
        let mut local = d.branches.iter().filter(|b| b.kind == RefKind::Local).cloned().collect::<Vec<BranchInfo>>();
        local.sort_by(|a, b| b.head.cmp(&a.head).then(b.time.cmp(&a.time)));
        let mut remote = d.branches.iter().filter(|b| b.kind == RefKind::Remote).cloned().collect::<Vec<BranchInfo>>();
        remote.sort_by(|a, b| b.time.cmp(&a.time));
        let tags = d.branches.iter().filter(|b| b.kind == RefKind::Tag).cloned().collect::<Vec<BranchInfo>>();

        let row = |id: (&'static str, usize), name: &str, sub: String, head: bool| {
            div()
                .id(id)
                .flex()
                .items_center()
                .gap_2()
                .px_3()
                .h(px(30.))
                .hover(|s| s.bg(hover()))
                .child(div().w(px(14.)).text_color(accent()).child(if head { "●" } else { "" }))
                .child(div().text_size(px(13.)).font_weight(if head { FontWeight::SEMIBOLD } else { FontWeight::NORMAL }).child(name.to_string()))
                .child(div().text_size(px(12.)).text_color(dim()).child(sub))
                .child(div().flex_1())
        };

        let mut list = div().id("branch-list").flex_1().min_h_0().overflow_y_scroll().flex().flex_col();
        list = list.child(heading(format!("ローカルのブランチ ({})", local.len())));
        for (i, b) in local.iter().enumerate() {
            let (n1, n2, n3, n4) = (b.name.clone(), b.name.clone(), b.name.clone(), b.name.clone());
            let mut r = row(("lb", i), &b.name, if b.upstream.is_empty() { String::new() } else { format!("→ {}", b.upstream) }, b.head);
            if !b.head {
                r = r
                    .child(link(("lb-sw", i), "切り替え").on_click(cx.listener(move |this, _, _, cx| this.switch(&n1, cx))))
                    .child(link(("lb-mg", i), "マージ").on_click(cx.listener(move |this, _, _, cx| this.merge(&n2, cx))))
                    .child(link(("lb-rb", i), "リベース").on_click(cx.listener(move |this, _, _, cx| this.rebase_onto(&n3, cx))))
                    .child(link(("lb-del", i), "削除").on_click(cx.listener(move |this, _, _, cx| this.delete_branch(&n4, cx))));
            }
            list = list.child(r);
        }
        list = list.child(heading(format!("リモートのブランチ ({})", remote.len())));
        for (i, b) in remote.iter().enumerate() {
            let (n1, n2, n3) = (b.name.clone(), b.name.clone(), b.name.clone());
            let exists_local = local.iter().any(|l| Some(l.name.as_str()) == b.name.split_once('/').map(|x| x.1));
            let mut r = row(("rb", i), &b.name, String::new(), false);
            if !exists_local {
                r = r.child(link(("rb-sw", i), "取得して切り替え").on_click(cx.listener(move |this, _, _, cx| this.switch_remote(&n1, cx))));
            }
            r = r
                .child(link(("rb-mg", i), "マージ").on_click(cx.listener(move |this, _, _, cx| this.merge(&n2, cx))))
                .child(link(("rb-del", i), "削除").on_click(cx.listener(move |this, _, _, cx| this.delete_remote_branch(&n3, cx))));
            list = list.child(r);
        }
        list = list.child(heading(format!("タグ ({})", tags.len())));
        for (i, b) in tags.iter().enumerate() {
            let (n1, n2) = (b.name.clone(), b.name.clone());
            list = list.child(
                row(("tg", i), &b.name, String::new(), false)
                    .child(link(("tg-push", i), "Push").on_click(cx.listener(move |this, _, _, cx| this.push_tag(&n1, cx))))
                    .child(link(("tg-del", i), "削除").on_click(cx.listener(move |this, _, _, cx| this.delete_tag(&n2, cx)))),
            );
        }
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(44.))
                    .flex_none()
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_b_1()
                    .border_color(border())
                    .child(button("new-branch", "新しいブランチ", idle).on_click(cx.listener(|this, _, _, cx| this.open_prompt("ブランチを作成", "新しいブランチの名前", PromptKind::NewBranch, "", cx))))
                    .child(self.help_btn("branch", cx))
                    .child(button("new-tag", "タグを作る", idle).on_click(cx.listener(|this, _, _, cx| this.open_prompt("タグを作成", "タグの名前", PromptKind::NewTag, "", cx))))
                    .child(self.help_btn("tag", cx))
                    .child(self.help_btn("merge", cx))
                    .child(self.help_btn("rebase", cx)),
            )
            .child(list)
            .into_any_element()
    }

    // ------------------------------------------------------------ スタッシュ

    fn stashes_pane(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(d) = &self.data else { return div().into_any_element() };
        let idle = self.busy.is_none();
        let can = !d.status.files.is_empty();
        let mut list = div().id("stash-list").flex_1().min_h_0().overflow_y_scroll().flex().flex_col();
        if d.stashes.is_empty() {
            list = list.child(div().p_3().text_size(px(13.)).text_color(dim()).child("スタッシュはありません"));
        }
        for (i, s) in d.stashes.iter().enumerate() {
            let (r1, r2, r3, r4) = (s.reference.clone(), s.reference.clone(), s.reference.clone(), s.reference.clone());
            list = list.child(
                div()
                    .id(("st", i))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .px_3()
                    .py_1p5()
                    .cursor_pointer()
                    .hover(|x| x.bg(hover()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dialog = None;
                        this.tab = Tab::Changes;
                        this.sel_file = None;
                        this.show_stash(r1.clone(), cx)
                    }))
                    .child(div().text_size(px(13.)).child(s.subject.clone()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(div().text_size(px(11.)).text_color(dim()).child(s.reference.clone()))
                            .child(div().flex_1())
                            .child(link(("st-ap", i), "適用").on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.stash_apply(&r2, false, cx)
                            })))
                            .child(link(("st-pop", i), "取り出し").on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.stash_apply(&r3, true, cx)
                            })))
                            .child(link(("st-del", i), "削除").on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.stash_drop(&r4, cx)
                            }))),
                    ),
            );
        }
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(44.))
                    .flex_none()
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_b_1()
                    .border_color(border())
                    .child(button("stash-now", "変更をスタッシュ", idle && can).on_click(cx.listener(|this, _, _, cx| this.open_prompt("スタッシュ", "メモ（あとで見分けるための名前）", PromptKind::Stash, "作業中", cx))))
                    .child(self.help_btn("stash", cx)),
            )
            .child(list)
            .into_any_element()
    }

    // ------------------------------------------------------------ ダイアログ

    /// 右クリックのメニュー（クリックした位置に出す）。
    fn ctx_menu_view(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (pos, items) = self.ctx.as_ref()?;
        let mut m = div().absolute().left(pos.x).top(pos.y).w(px(220.)).p_1().flex().flex_col().rounded_lg().bg(flyout()).border_1().border_color(border()).shadow_lg().occlude();
        for (i, (label, a)) in items.iter().enumerate() {
            let a = a.clone();
            m = m.child(Self::fly_row(("ctx", i), label.clone(), String::new(), false).on_click(cx.listener(move |this, _, _, cx| this.do_ctx(a.clone(), cx))));
        }
        Some(
            div()
                .absolute()
                .size_full()
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.ctx = None;
                    cx.notify();
                }))
                .on_mouse_down(MouseButton::Right, cx.listener(|this, _, _, cx| {
                    this.ctx = None;
                    cx.notify();
                }))
                .child(deferred(m.with_animation("ctx-fly", Animation::new(Duration::from_millis(120)).with_easing(ease_out_quint()), |el, t| el.opacity(t))).with_priority(20))
                .into_any_element(),
        )
    }

    fn dialog_view(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.dialog.as_ref()?;
        let title_row = |t: &str| div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child(t.to_string());
        let mut panel_el = div()
            .key_context("Dialog")
            .w(px(560.))
            .max_h(px(620.))
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded_lg()
            .bg(flyout())
            .border_1()
            .border_color(border())
            .shadow_lg()
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation());
        let close_btn = |label: &str, cx: &mut Context<Self>| button("dlg-close", label.to_string(), true).on_click(cx.listener(|this, _, _, cx| {
            this.dialog = None;
            cx.notify();
        }));
        match d {
            Dialog::Info { title, body } => {
                panel_el = panel_el
                    .child(title_row(title))
                    .child(div().text_size(px(13.)).line_height(px(20.)).child(body.clone()))
                    .child(div().flex().justify_end().child(close_btn("閉じる", cx)));
            }
            Dialog::Confirm { title, body, buttons } => {
                let mut row = div().flex().justify_end().gap_2().child(close_btn("キャンセル", cx));
                for (i, (label, a)) in buttons.iter().enumerate() {
                    let a = a.clone();
                    row = row.child(button(("dlg-act", i), label.clone(), true).bg(accent_bg()).on_click(cx.listener(move |this, _, _, cx| this.run_act(a.clone(), cx))));
                }
                panel_el = panel_el.child(title_row(title)).child(div().text_size(px(13.)).line_height(px(20.)).child(body.clone())).child(row);
            }
            Dialog::Prompt { title, label, input, .. } => {
                panel_el = panel_el
                    .child(title_row(title))
                    .child(div().text_size(px(12.)).text_color(dim()).child(label.clone()))
                    .child(div().px_2().py_1().rounded_md().bg(input_bg()).border_1().border_color(border()).child(input.clone()))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(close_btn("キャンセル", cx))
                            .child(button("dlg-ok", "OK", true).bg(accent_bg()).on_click(cx.listener(|this, _, _, cx| this.submit_prompt(cx)))),
                    );
            }
            Dialog::Clone { url, dir } => {
                panel_el = panel_el
                    .child(title_row("クローン"))
                    .child(div().text_size(px(12.)).text_color(dim()).child("リポジトリの URL"))
                    .child(div().px_2().py_1().rounded_md().bg(input_bg()).border_1().border_color(border()).child(url.clone()))
                    .child(div().text_size(px(12.)).text_color(dim()).child("置き場所（この中に、リポジトリ名のフォルダーができます）"))
                    .child(div().px_2().py_1().rounded_md().bg(input_bg()).border_1().border_color(border()).child(dir.clone()))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(close_btn("キャンセル", cx))
                            .child(button("dlg-clone", "クローン", true).bg(accent_bg()).on_click(cx.listener(|this, _, _, cx| this.do_clone(cx)))),
                    );
            }
            Dialog::Branches | Dialog::Stashes => {
                let is_b = matches!(d, Dialog::Branches);
                panel_el = panel_el
                    .w(px(760.))
                    .h(px(560.))
                    .child(title_row(if is_b { "ブランチ・タグの管理" } else { "スタッシュ" }))
                    .child(if is_b { self.branches_pane(cx) } else { self.stashes_pane(cx) })
                    .child(div().flex().justify_end().child(close_btn("閉じる", cx)));
            }
            Dialog::GitHubSignIn { user_code, uri, status } => {
                let (code, uri2) = (user_code.clone(), uri.clone());
                panel_el = panel_el
                    .w(px(480.))
                    .child(title_row("GitHub にサインイン"))
                    .child(div().text_size(px(13.)).line_height(px(20.)).child("ブラウザーが開きます。次のコードを入れて承認してください（コードはコピー済みです）。"))
                    .child(
                        div()
                            .py_3()
                            .flex()
                            .justify_center()
                            .rounded_md()
                            .bg(input_bg())
                            .font_family(MONO)
                            .text_size(px(28.))
                            .font_weight(FontWeight::BOLD)
                            .child(if user_code.is_empty() { "…".to_string() } else { user_code.clone() }),
                    )
                    .child(div().text_size(px(12.)).text_color(dim()).child(status.clone()))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(close_btn("キャンセル", cx))
                            .child(button("gh-copy", "コードをコピー", !code.is_empty()).on_click(cx.listener(move |_, _, _, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string(code.clone())))))
                            .child(primary("gh-open", "ブラウザーを開く", !uri2.is_empty()).on_click(cx.listener(move |_, _, _, _| crate::toast::open_url(&uri2)))),
                    );
            }
            Dialog::Published { url } => {
                let url2 = url.clone();
                panel_el = panel_el
                    .w(px(480.))
                    .child(title_row("GitHub に公開しました"))
                    .child(div().text_size(px(13.)).child(url.clone()))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(close_btn("閉じる", cx))
                            .child(primary("pub-open", "ブラウザーで開く", url.starts_with("https://")).on_click(cx.listener(move |this, _, _, cx| {
                                if url2.starts_with("https://") {
                                    crate::toast::open_url(&url2);
                                }
                                this.dialog = None;
                                cx.notify();
                            }))),
                    );
            }
            Dialog::Publish { name, private, folder, error } => {
                let private = *private;
                let small = |t: String| div().text_size(px(12.)).line_height(px(18.)).text_color(dim()).child(t);
                panel_el = panel_el.w(px(540.)).child(title_row(if folder.is_some() { "フォルダーを GitHub に公開" } else { "GitHub に公開" }));
                let mut ready = true; // 下見が終わっているか
                if let Some(f) = folder {
                    panel_el = panel_el.child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(f.path.display().to_string()));
                    if let Some(top) = &f.inside {
                        panel_el = panel_el.child(div().text_size(px(12.)).line_height(px(18.)).text_color(warn()).child(format!("このフォルダーは、別のリポジトリ（{}）の中にあります。公開すると、中に独立したリポジトリができます。", top.display())));
                    }
                    match &f.scan {
                        None => {
                            ready = false;
                            panel_el = panel_el.child(small("入るファイルを調べています…".into()));
                        }
                        Some(Err(e)) => {
                            ready = false;
                            panel_el = panel_el.child(div().text_size(px(12.)).text_color(del_fg()).child(format!("フォルダーを調べられませんでした: {}", crate::app::first_lines(e, 3))));
                        }
                        Some(Ok(sc)) => {
                            panel_el = panel_el.child(div().text_size(px(13.)).child(format!("{} 個のファイル（{}）を送ります", sc.files, kgit_core::publish::human_size(sc.bytes))));
                            if !sc.has_gitignore && !sc.kinds.is_empty() {
                                panel_el = panel_el.child(small(format!("{} のビルドで作り直せるファイルは、.gitignore を作って外します", sc.kinds.join("・"))));
                            }
                            if !sc.excluded.is_empty() {
                                let mut list = div().id("pub-ex").max_h(px(110.)).overflow_y_scroll().p_2().rounded_md().bg(input_bg()).flex().flex_col().gap_0p5().text_size(px(12.));
                                for (p, why) in sc.excluded.iter().take(50) {
                                    list = list.child(div().flex().justify_between().gap_3().child(div().min_w_0().overflow_hidden().whitespace_nowrap().child(p.clone())).child(div().flex_none().text_color(warn()).child(*why)));
                                }
                                if sc.excluded.len() > 50 {
                                    list = list.child(small(format!("ほか {} 個", sc.excluded.len() - 50)));
                                }
                                panel_el = panel_el.child(small(format!("次の {} 個は送りません（手元のファイルは消えません）", sc.excluded.len()))).child(list);
                            }
                        }
                    }
                }
                if let Some(e) = error {
                    panel_el = panel_el.child(div().text_size(px(12.)).line_height(px(18.)).text_color(del_fg()).child(crate::app::first_lines(e, 4)));
                }
                let mut row = div().flex().justify_end().gap_2().child(close_btn("キャンセル", cx));
                if folder.is_some() {
                    row = row.child(button("pub-local", "公開せず Git の管理だけ始める", ready).on_click(cx.listener(move |this, _, _, cx| {
                        if ready {
                            this.do_publish(false, cx);
                        }
                    })));
                }
                match self.gh.clone() {
                    None => {
                        let back = folder.as_ref().map(|f| (f.path.clone(), f.inside.clone()));
                        panel_el = panel_el
                            .child(div().text_size(px(13.)).line_height(px(20.)).child("GitHub にサインインすると、新しいリポジトリを作って、そのまま送れます。"))
                            .child(row.child(primary("pub-login", "GitHub にサインイン", true).on_click(cx.listener(move |this, _, _, cx| {
                                this.publish_after_login = true;
                                this.publish_folder = back.clone();
                                this.gh_sign_in(cx);
                            }))));
                    }
                    Some((login, _)) => {
                        panel_el = panel_el
                            .child(small(format!("{login} のアカウントに作る、リポジトリの名前")))
                            .child(div().px_2().py_1().rounded_md().bg(input_bg()).border_1().border_color(border()).child(name.clone()))
                            .child(
                                div()
                                    .id("pub-private")
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .cursor_pointer()
                                    .text_size(px(13.))
                                    .child(checkbox("pub-priv-chk", private, false))
                                    .child("非公開（自分だけが見られる）にする")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let Some(Dialog::Publish { private, .. }) = &mut this.dialog {
                                            *private = !*private;
                                        }
                                        cx.notify();
                                    })),
                            )
                            .child(row.child(primary("pub-go", if private { "非公開で送る" } else { "全員に公開する" }, ready).on_click(cx.listener(move |this, _, _, cx| {
                                if ready {
                                    this.do_publish(true, cx);
                                }
                            }))));
                    }
                }
            }
            Dialog::Settings => {
                let s = &self.settings;
                let onoff = |b: bool| if b { "オン" } else { "オフ" };
                let row = |label: &str, btn: Stateful<Div>| {
                    div().flex().items_center().justify_between().gap_3().child(div().text_size(px(13.)).child(label.to_string())).child(btn)
                };
                let minutes = if s.auto_minutes == 0 { "しない".to_string() } else { format!("{} 分ごと", s.auto_minutes) };
                let pull_mode = ["早送りのみ", "リベース", "マージ"][s.pull_mode as usize % 3];
                let theme_name = ["システムに合わせる", "ライト", "ダーク"][s.theme as usize % 3];
                let startup = settings::startup_registered();
                let mut repos = div().flex().flex_col().gap_1();
                for (i, r) in s.repos.iter().enumerate() {
                    repos = repos.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_size(px(12.)).text_color(dim()).overflow_hidden().whitespace_nowrap().child(r.path.clone()))
                            .child(link(("sr", i), if r.auto_sync { "自動で同期する" } else { "同期しない" }).on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_auto_sync(i);
                                cx.notify();
                            }))),
                    );
                }
                panel_el = panel_el
                    .child(title_row("設定"))
                    .child(row("開いている間の自動 Fetch", button("s-min", minutes, true).on_click(cx.listener(|this, _, _, cx| {
                        let order = [0u32, 1, 5, 10, 30, 60];
                        let p = order.iter().position(|m| *m == this.settings.auto_minutes).unwrap_or(2);
                        this.settings.auto_minutes = order[(p + 1) % order.len()];
                        this.save_settings();
                        cx.notify();
                    }))))
                    .child(row("手元に変更がないとき、自動で Pull（早送り）", button("s-apull", onoff(s.auto_pull), true).on_click(cx.listener(|this, _, _, cx| {
                        this.settings.auto_pull = !this.settings.auto_pull;
                        this.save_settings();
                        cx.notify();
                    }))))
                    .child(row("Pull の方法", button("s-pull", pull_mode, true).on_click(cx.listener(|this, _, _, cx| {
                        this.settings.pull_mode = (this.settings.pull_mode + 1) % 3;
                        this.save_settings();
                        cx.notify();
                    }))))
                    .child(row("リポジトリを開いたとき Fetch", button("s-open", onoff(s.fetch_on_open), true).on_click(cx.listener(|this, _, _, cx| {
                        this.settings.fetch_on_open = !this.settings.fetch_on_open;
                        this.save_settings();
                        cx.notify();
                    }))))
                    .child(row("ステージが空のとき、すべて追加してコミット", button("s-stageall", onoff(s.stage_all_if_empty), true).on_click(cx.listener(|this, _, _, cx| {
                        this.settings.stage_all_if_empty = !this.settings.stage_all_if_empty;
                        this.save_settings();
                        cx.notify();
                    }))))
                    .child(row("更新があったとき通知する", button("s-notify", onoff(s.notify), true).on_click(cx.listener(|this, _, _, cx| {
                        this.settings.notify = !this.settings.notify;
                        this.save_settings();
                        cx.notify();
                    }))))
                    .child(row("Windows の起動時に自動で Fetch / Pull", button("s-startup", onoff(startup), true).on_click(cx.listener(move |this, _, _, cx| {
                        settings::set_startup_registered(!startup);
                        let _ = &this;
                        cx.notify();
                    }))))
                    .child(row("テーマ", button("s-theme", theme_name, true).on_click(cx.listener(|this, _, _, cx| {
                        this.settings.theme = (this.settings.theme + 1) % 3;
                        set_light(match this.settings.theme {
                            1 => true,
                            2 => false,
                            _ => system_is_light(),
                        });
                        this.save_settings();
                        cx.notify();
                    }))))
                    .child(row("背景（Mica）", button("s-mica", onoff(s.mica), true).on_click(cx.listener(|this, _, window, cx| {
                        this.settings.mica = !this.settings.mica;
                        crate::theme::set_mica(this.settings.mica);
                        window.set_background_appearance(if this.settings.mica { gpui::WindowBackgroundAppearance::MicaBackdrop } else { gpui::WindowBackgroundAppearance::Opaque });
                        this.save_settings();
                        cx.notify();
                    }))))
                    .child(div().text_size(px(12.)).text_color(dim()).child("同期の対象"))
                    .child(repos)
                    .child(div().flex().justify_end().child(close_btn("閉じる", cx)));
            }
            Dialog::Encoding { opts, report, applied } => {
                let eol_name = match opts.eol {
                    Eol::Crlf => "CRLF",
                    Eol::Lf => "LF",
                    Eol::Keep => "変えない",
                };
                let row = |label: &str, btn: Stateful<Div>| {
                    div().flex().items_center().justify_between().gap_3().child(div().text_size(px(13.)).child(label.to_string())).child(btn)
                };
                let mut body = div().text_size(px(12.)).line_height(px(18.)).text_color(dim());
                let mut text = String::new();
                if let Some(r) = report {
                    text += &format!("調べたファイル {} 件 / {} {} 件", r.scanned, if *applied { "変換した" } else { "変わる" }, r.changed);
                    text += &format!("\n（Shift_JIS から {} / UTF-16 から {} / BOM 追加 {} / BOM 削除 {}）", r.from_sjis, r.from_utf16, r.bom_added, r.bom_removed);
                    text += &format!("\n飛ばした: バイナリ {} / 判定できない {} / 文字コードの宣言つき {} / 失敗 {}", r.skipped_binary, r.skipped_unknown, r.skipped_declared, r.failed);
                    if !r.samples.is_empty() {
                        text += &format!("\n例: {}", r.samples.join(", "));
                    }
                    if !r.notes.is_empty() {
                        text += &format!("\n{}", r.notes.trim_end());
                    }
                } else {
                    text = "「確認する」で、書き換えずに、変わるファイルの数を調べます。".into();
                }
                body = body.child(text);
                let can_apply = report.as_ref().is_some_and(|r| r.changed > 0 || !*applied) && !*applied && self.busy.is_none();
                panel_el = panel_el
                    .child(title_row("文字コード・改行をそろえる"))
                    .child(div().text_size(px(12.)).text_color(dim()).child("対象は Git が管理しているテキストファイルです（拡張子で選びます）。変換先は UTF-8 です。"))
                    .child(row("BOM", button("e-bom", if opts.bom { "UTF-8（BOM あり。非 ASCII を含む所だけ）" } else { "UTF-8（BOM なし）" }, true).on_click(cx.listener(|this, _, _, cx| {
                        if let Some(Dialog::Encoding { opts, report, applied }) = &mut this.dialog {
                            opts.bom = !opts.bom;
                            *report = None;
                            *applied = false;
                        }
                        cx.notify();
                    }))))
                    .child(row("改行", button("e-eol", eol_name, true).on_click(cx.listener(|this, _, _, cx| {
                        if let Some(Dialog::Encoding { opts, report, applied }) = &mut this.dialog {
                            opts.eol = match opts.eol {
                                Eol::Crlf => Eol::Lf,
                                Eol::Lf => Eol::Keep,
                                Eol::Keep => Eol::Crlf,
                            };
                            *report = None;
                            *applied = false;
                        }
                        cx.notify();
                    }))))
                    .child(row(".editorconfig を作る", button("e-ec", if opts.editorconfig { "作る" } else { "作らない" }, true).on_click(cx.listener(|this, _, _, cx| {
                        if let Some(Dialog::Encoding { opts, .. }) = &mut this.dialog {
                            opts.editorconfig = !opts.editorconfig;
                        }
                        cx.notify();
                    }))))
                    .child(row(".gitattributes を作る", button("e-ga", if opts.gitattributes { "作る" } else { "作らない" }, true).on_click(cx.listener(|this, _, _, cx| {
                        if let Some(Dialog::Encoding { opts, .. }) = &mut this.dialog {
                            opts.gitattributes = !opts.gitattributes;
                        }
                        cx.notify();
                    }))))
                    .child(body)
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(close_btn("閉じる", cx))
                            .child(button("e-check", "確認する", self.busy.is_none()).on_click(cx.listener(|this, _, _, cx| this.run_encoding(false, cx))))
                            .child(button("e-apply", "変換する", can_apply).bg(if can_apply { accent_bg() } else { panel() }).on_click(cx.listener(|this, _, _, cx| this.run_encoding(true, cx)))),
                    );
            }
        }
        Some(
            div()
                .absolute()
                .size_full()
                .bg(rgba(0x0000008c))
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(gpui::MouseButton::Left, |_, _, _| {})
                .child(panel_el.with_animation("dlg-pop", Animation::new(Duration::from_millis(200)).with_easing(ease_out_quint()), |el, t| el.opacity(t).mt(px(16. * (1. - t)))))
                .with_animation("dlg-scrim", Animation::new(Duration::from_millis(160)), |el, t| el.opacity(t))
                .into_any_element(),
        )
    }
}

pub fn ext_of(path: &str) -> String {
    path.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default()
}

/// コードの 1 行を、構文の色で分けて並べる。
fn code_line(ext: &str, text: &str, base: Rgba) -> Div {
    // 1 つの文字列のまま色だけを変える（断片ごとに並べると幅が丸められて、カーソルの位置とずれる）
    let mut at = 0;
    let mut marks = Vec::new();
    for (s, t) in crate::syntax::highlight(ext, text) {
        let end = at + s.len();
        if t != crate::syntax::Tok::Plain {
            marks.push((at..end, gpui::HighlightStyle { color: Some(tok_color(t).into()), ..Default::default() }));
        }
        at = end;
    }
    div().flex_none().whitespace_nowrap().text_color(base).child(gpui::StyledText::new(text.to_string()).with_highlights(marks))
}

fn diff_colors(k: DiffKind) -> (Rgba, Rgba) {
    match k {
        DiffKind::Add => (add_bg(), add_fg()),
        DiffKind::Del => (del_bg(), del_fg()),
        DiffKind::Hunk => (hunk_bg(), accent()),
        DiffKind::Note => (panel(), dim()),
        DiffKind::Context => (panel(), fg()),
    }
}

pub fn diff_row(l: &DiffLine, i: usize, ext: &str) -> Stateful<Div> {
    let (b, f) = diff_colors(l.kind);
    let no = |n: u32| if n == 0 { String::new() } else { n.to_string() };
    let body = if matches!(l.kind, DiffKind::Hunk | DiffKind::Note) { div().text_color(f).whitespace_nowrap().child(l.text.clone()) } else { code_line(ext, &l.text, fg()) };
    div()
        .id(i)
        .h(px(20.))
        .w_full()
        .flex()
        .bg(b)
        .font_family(MONO)
        .text_size(px(13.))
        .child(div().w(px(3.)).flex_none().bg(match l.kind {
            DiffKind::Add => add_fg(),
            DiffKind::Del => del_fg(),
            _ => rgba(0x00000000).into(),
        }))
        .child(div().w(px(46.)).flex_none().text_right().pr_2().text_color(dim()).child(no(l.old_no)))
        .child(div().w(px(46.)).flex_none().text_right().pr_2().text_color(dim()).child(no(l.new_no)))
        .child(div().w(px(14.)).flex_none().text_color(f).child(match l.kind {
            DiffKind::Add => "+",
            DiffKind::Del => "-",
            _ => "",
        }))
        .child(body)
}

/// 左右に並べる 1 行分（差分の行の番号。None は空欄）。`full` は、見出し（@@）や注記で、左右にまたがる。
#[derive(Clone, Copy)]
pub struct SbsRow {
    left: Option<usize>,
    right: Option<usize>,
    full: Option<usize>,
}

/// 削除の連なりと、そのすぐ後ろの追加の連なりを、同じ高さに並べる。
fn pair_lines(d: &[DiffLine]) -> Vec<SbsRow> {
    let mut rows = Vec::new();
    let mut i = 0;
    while i < d.len() {
        match d[i].kind {
            DiffKind::Hunk | DiffKind::Note => {
                rows.push(SbsRow { left: None, right: None, full: Some(i) });
                i += 1;
            }
            DiffKind::Context => {
                rows.push(SbsRow { left: Some(i), right: Some(i), full: None });
                i += 1;
            }
            _ => {
                let (mut dels, mut adds) = (Vec::new(), Vec::new());
                while i < d.len() && d[i].kind == DiffKind::Del {
                    dels.push(i);
                    i += 1;
                }
                while i < d.len() && d[i].kind == DiffKind::Add {
                    adds.push(i);
                    i += 1;
                }
                for k in 0..dels.len().max(adds.len()) {
                    rows.push(SbsRow { left: dels.get(k).copied(), right: adds.get(k).copied(), full: None });
                }
            }
        }
    }
    rows
}

fn sbs_half(l: Option<&DiffLine>, left: bool, ext: &str) -> Div {
    let half = div().flex_1().min_w_0().h_full().flex().overflow_hidden();
    let Some(l) = l else { return half.bg(panel_hi()).opacity(0.6) };
    let (b, _) = diff_colors(l.kind);
    let n = if left { l.old_no } else { l.new_no };
    half.bg(b)
        .child(div().w(px(3.)).flex_none().bg(match l.kind {
            DiffKind::Add => add_fg(),
            DiffKind::Del => del_fg(),
            _ => rgba(0x00000000).into(),
        }))
        .child(div().w(px(46.)).flex_none().text_right().pr_2().text_color(dim()).child(if n == 0 { String::new() } else { n.to_string() }))
        .child(code_line(ext, &l.text, fg()))
}

fn sbs_row(d: &[DiffLine], r: SbsRow, i: usize, ext: &str) -> Stateful<Div> {
    match r.full {
        Some(f) => {
            let (b, c) = diff_colors(d[f].kind);
            div().id(("sbs", i)).h(px(20.)).w_full().flex().font_family(MONO).text_size(px(13.)).bg(b).text_color(c).whitespace_nowrap().pl_4().child(d[f].text.clone())
        }
        None => sbs_pair(r.left.map(|i| &d[i]), r.right.map(|i| &d[i]), i, ext),
    }
}

/// 左右に並べる 1 行。
pub fn sbs_pair(l: Option<&DiffLine>, r: Option<&DiffLine>, i: usize, ext: &str) -> Stateful<Div> {
    div()
        .id(("sbs", i))
        .h(px(20.))
        .w_full()
        .flex()
        .font_family(MONO)
        .text_size(px(13.))
        .child(sbs_half(l, true, ext))
        .child(div().w_px().flex_none().bg(border()))
        .child(sbs_half(r, false, ext))
}

fn commit_row(c: &Commit, i: usize, lanes: usize, sel: bool, stats: (u32, u32)) -> Stateful<Div> {
    const LANE_W: f32 = 14.0;
    const ROW_H: f32 = 32.0;
    let segs = c.segs.clone();
    let (col, color) = (c.col, c.col_color);
    let graph = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let x = |lane: i16| bounds.left() + px(LANE_W * (lane.clamp(0, 9) as f32) + LANE_W / 2.0);
            let y = |k: u8| bounds.top() + px(ROW_H * (k as f32) / 2.0);
            for s in &segs {
                let mut b = gpui::PathBuilder::stroke(px(2.0));
                b.move_to(point(x(s.x0), y(s.y0)));
                b.line_to(point(x(s.x1), y(s.y1)));
                if let Ok(p) = b.build() {
                    window.paint_path(p, lane_color(s.color));
                }
            }
            let r = px(4.5);
            let (cx0, cy) = (x(col as i16), y(1));
            window.paint_quad(gpui::quad(
                Bounds::new(point(cx0 - r, cy - r), size(r * 2.0, r * 2.0)),
                r,
                lane_color(color),
                0.0,
                lane_color(color),
                gpui::BorderStyle::default(),
            ));
        },
    )
    .w(px(LANE_W * lanes as f32 + 6.0))
    .h(px(ROW_H))
    .flex_none();

    // 作者の頭文字の丸（色は名前から決める）
    let initial = c.author.chars().next().map(|ch| ch.to_uppercase().to_string()).unwrap_or_else(|| "?".into());
    let hue = c.author.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)) % 8;
    let avatar = div().w(px(22.)).h(px(22.)).flex_none().flex().items_center().justify_center().rounded_full().bg(lane_color(hue as u8)).text_color(gpui::white()).text_size(px(11.)).font_weight(FontWeight::BOLD).child(initial);

    let mut refs = div().flex().gap_1().flex_none();
    for r in c.refs.iter().take(3) {
        let (b, f, icon) = match (r.kind, r.head) {
            (RefKind::Tag, _) => (warn_bg(), warn(), "◈"),
            (RefKind::Remote, _) => (panel_hi(), dim(), "☁"),
            (_, true) => (accent_bg(), fg(), "⑂"),
            _ => (add_bg(), add_fg(), "⑂"),
        };
        refs = refs.child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .px_1p5()
                .h(px(20.))
                .rounded_md()
                .bg(b)
                .text_color(f)
                .text_size(px(11.))
                .child(self::icon(icon, 12., f))
                .child(r.name.clone()),
        );
    }
    div()
        .id(("c", i))
        .w_full()
        .overflow_hidden()
        .h(px(ROW_H))
        .flex()
        .items_center()
        .gap_2()
        .pr_3()
        .cursor_pointer()
        .bg(if sel { select() } else { panel() })
        .hover(|s| s.bg(hover()))
        .child(graph)
        .child(avatar)
        .child(refs)
        .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_size(px(13.)).child(c.subject.clone()))
        .children((stats.0 > 0).then(|| div().flex_none().text_size(px(11.)).text_color(add_fg()).child(format!("+{}", stats.0))))
        .children((stats.1 > 0).then(|| div().flex_none().text_size(px(11.)).text_color(del_fg()).child(format!("−{}", stats.1))))
        .child(div().flex_none().text_size(px(12.)).text_color(dim()).child(format_rel_time(c.time, now())))
}

fn card() -> Div {
    div().min_w_0().h_full().flex().flex_col().rounded_lg().bg(panel()).overflow_hidden()
}

impl Render for KGit {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.pending_focus) {
            let h = match (&self.dialog, &self.right) {
                (Some(Dialog::Prompt { input, .. }), _) => Some(input.read(cx).focus_handle.clone()),
                (Some(Dialog::Clone { url, .. }), _) => Some(url.read(cx).focus_handle.clone()),
                (Some(Dialog::Publish { name, .. }), _) => Some(name.read(cx).focus_handle.clone()),
                (None, Right::Edit(st)) => Some(st.editor.focus_handle(cx)),
                _ => None,
            };
            if let Some(h) = h {
                window.focus(&h, cx);
            }
        }

        let main = if let Some(e) = &self.error {
            {
            // Git で管理していないフォルダーなら、ここからそのまま始められるようにする
            let plain = self.repo().filter(|p| p.is_dir() && !p.join(".git").exists());
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_3()
                .items_center()
                .justify_center()
                .child(if plain.is_some() { div().text_color(dim()).child("このフォルダーは、まだ Git で管理していません") } else { div().text_color(del_fg()).child(e.clone()) })
                .children(plain.map(|p| primary("err-pub", "このフォルダーを GitHub に公開…", true).on_click(cx.listener(move |this, _, _, cx| this.plan_publish(p.clone(), cx)))))
                .into_any_element()
        }
        } else if self.cur.is_none() {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_3()
                .items_center()
                .justify_center()
                .child(div().text_color(dim()).child("フォルダーを選ぶと始められます"))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(primary("e-pub", "フォルダーを GitHub に公開…", true).on_click(cx.listener(|this, _, _, cx| this.pick_publish_folder(cx))))
                        .child(button("e-open", "フォルダーを開く…", true).on_click(cx.listener(|this, _, _, cx| this.pick_folder(cx))))
                        .child(button("e-clone", "クローン…", true).on_click(cx.listener(|this, _, _, cx| this.open_clone(cx)))),
                )
                .into_any_element()
        } else {
            let body = match self.tab {
                Tab::Changes => div().flex_1().min_h_0().flex().gap_3().child(card().child(self.branch_sidebar(cx)).w(px(210.)).flex_none()).child(card().child(self.changes_pane(cx)).w(px(450.)).flex_none()).child(card().flex_1().child(self.right_pane(cx))),
                Tab::History => {
                    let l = self.history_pane(cx);
                    let r = self.history_right(cx);
                    div().flex_1().min_h_0().flex().gap_3().child(card().child(self.branch_sidebar(cx)).w(px(210.)).flex_none()).child(card().w(px(360.)).flex_none().child(l)).child(card().flex_1().child(r))
                }
            };
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .child(div().flex_1().min_h_0().flex().flex_col().px(px(20.)).pb(px(20.)).child(body))
                .into_any_element()
        };

        let status = if let Some(b) = &self.busy {
            Some((dim(), format!("{b} を実行中…")))
        } else {
            self.log.as_ref().map(|(ok, t)| (if *ok { add_fg() } else { del_fg() }, t.clone()))
        };

        div()
            .key_context("Root")
            .on_action(cx.listener(|this, _: &DoCommit, _, cx| this.commit(false, cx)))
            .on_action(cx.listener(|this, _: &Refresh, _, cx| this.reload(cx, true)))
            .on_action(cx.listener(|this, _: &OpenFolder, _, cx| this.pick_folder(cx)))
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| {
                this.dialog = Some(Dialog::Settings);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &FocusFilter, window, cx| {
                this.tab = Tab::History;
                let h = this.filter.read(cx).focus_handle.clone();
                window.focus(&h, cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CloseDialog, _, cx| {
                if this.dialog.take().is_some() {
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &Submit, _, cx| match &this.dialog {
                Some(Dialog::Prompt { .. }) => this.submit_prompt(cx),
                Some(Dialog::Clone { .. }) => this.do_clone(cx),
                Some(Dialog::Publish { folder, .. }) if this.gh.is_some() && folder.as_ref().is_none_or(|f| matches!(f.scan, Some(Ok(_)))) => this.do_publish(true, cx),
                _ => {}
            }))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(bg())
            .text_color(fg())
            .font_family("Noto Sans JP")
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                if this.pop.is_some() {
                    this.pop = None;
                    cx.notify();
                }
            }))
            .child(self.menubar(cx))
            .child(self.toolbar(cx))
            .child(self.progress_bar())
            .child(main)
            .children(status.map(|(c, t)| {
                div()
                    .flex_none()
                    .px_3()
                    .py_1()
                    .max_h(px(110.))
                    .overflow_hidden()
                    .border_t_1()
                    .border_color(border())
                    .bg(panel())
                    .text_size(px(12.))
                    .text_color(c)
                    .child(t)
            }))
            .children(self.ctx_menu_view(cx))
            .children(self.dialog_view(cx))
    }
}
