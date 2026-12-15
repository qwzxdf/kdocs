#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! K-Git: 起動が速い日本語の Git クライアント（Rust + GPUI）。

mod input;
mod store;
mod theme;

use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui::{
    App, AsyncApp, Bounds, Context, Entity, FontWeight, IntoElement, MouseButton, PathPromptOptions,
    Render, SharedString, Stateful, UniformListScrollHandle, WeakEntity, Window, WindowBounds,
    WindowOptions, actions, canvas, div, point, prelude::*, px, size, uniform_list, KeyBinding,
};
use kgit_core::parse::{self, format_rel_time, parse_diff};
use kgit_core::{
    Commit, CommitDetail, DiffKind, DiffLine, FileChange, RefKind, RepoData, run_git,
};

use input::TextInput;
use theme::*;

actions!(kgit, [DoCommit, Refresh]);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Changes,
    History,
}

struct KGit {
    repos: Vec<PathBuf>,
    cur: Option<usize>,
    data: Option<RepoData>,
    error: Option<String>,
    tab: Tab,
    /// 変更タブで選んだファイル（パス、ステージ側か）
    sel_file: Option<(String, bool)>,
    diff: Vec<DiffLine>,
    diff_title: String,
    sel_commit: Option<String>,
    detail: Option<CommitDetail>,
    msg: Entity<TextInput>,
    /// 下のバーに出す結果（成功か、本文）
    log: Option<(bool, String)>,
    busy: Option<String>,
    /// 古い読み込み結果を捨てるための世代番号
    generation: u64,
    diff_scroll: UniformListScrollHandle,
    history_scroll: UniformListScrollHandle,
}

impl KGit {
    fn new(cx: &mut Context<Self>) -> Self {
        let msg = cx.new(|cx| TextInput::new(cx, "コミットメッセージ（Ctrl+Enter でコミット）"));
        let repos = store::load_repos();
        let mut this = Self {
            cur: if repos.is_empty() { None } else { Some(0) },
            repos,
            data: None,
            error: None,
            tab: if std::env::var("KGIT_TAB").as_deref() == Ok("history") { Tab::History } else { Tab::Changes },
            sel_file: None,
            diff: Vec::new(),
            diff_title: String::new(),
            sel_commit: None,
            detail: None,
            msg,
            log: None,
            busy: None,
            generation: 0,
            diff_scroll: UniformListScrollHandle::new(),
            history_scroll: UniformListScrollHandle::new(),
        };
        // コマンドラインでフォルダーを渡されたら、それを追加して開く
        if let Some(arg) = std::env::args().nth(1) {
            this.add_repo_path(PathBuf::from(arg));
        }
        this.reload(cx, true);
        // 外で変更されたぶんを拾うため、一定間隔で状態だけ読み直す
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor().timer(Duration::from_secs(10)).await;
                let ok = this
                    .update(cx, |this, cx| {
                        if this.busy.is_none() {
                            this.reload(cx, false);
                        }
                    })
                    .is_ok();
                if !ok {
                    break;
                }
            }
        })
        .detach();
        this
    }

    fn repo(&self) -> Option<PathBuf> {
        self.cur.and_then(|i| self.repos.get(i).cloned())
    }

    fn add_repo_path(&mut self, p: PathBuf) {
        let p = p.canonicalize().unwrap_or(p);
        let p = PathBuf::from(p.to_string_lossy().trim_start_matches(r"\\?\").to_string());
        let i = match self.repos.iter().position(|r| *r == p) {
            Some(i) => i,
            None => {
                self.repos.push(p);
                self.repos.len() - 1
            }
        };
        self.cur = Some(i);
        store::save_repos(&self.repos);
    }

    fn select_repo(&mut self, i: usize, cx: &mut Context<Self>) {
        self.cur = Some(i);
        self.data = None;
        self.sel_file = None;
        self.diff.clear();
        self.sel_commit = None;
        self.detail = None;
        self.reload(cx, true);
    }

    fn remove_repo(&mut self, i: usize, cx: &mut Context<Self>) {
        self.repos.remove(i);
        store::save_repos(&self.repos);
        self.cur = if self.repos.is_empty() { None } else { Some(0) };
        self.data = None;
        self.error = None;
        self.diff.clear();
        self.reload(cx, true);
    }

    fn pick_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Git リポジトリのフォルダーを選ぶ".into()),
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(p) = paths.into_iter().next() {
                    this.update(cx, |this, cx| {
                        this.add_repo_path(p);
                        this.select_repo(this.cur.unwrap_or(0), cx);
                    })
                    .ok();
                }
            }
        })
        .detach();
    }

    // ------------------------------------------------------------ 読み込み

    fn reload(&mut self, cx: &mut Context<Self>, full: bool) {
        let Some(path) = self.repo() else {
            cx.notify();
            return;
        };
        self.generation += 1;
        let generation = self.generation;
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let p = path.clone();
            let r = cx.background_spawn(async move { parse::load_repo(&p, 400, full) }).await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                match r {
                    Ok(mut d) => {
                        this.error = None;
                        if !full {
                            // 軽い読み込みのときは、履歴・ブランチを前のまま残す
                            if let Some(old) = this.data.take() {
                                d.commits = old.commits;
                                d.max_lanes = old.max_lanes;
                                d.branches = old.branches;
                                d.stashes = old.stashes;
                                d.remotes = old.remotes;
                            }
                        }
                        // 選んでいたファイルが消えたら選択を外す
                        if let Some((p, staged)) = this.sel_file.clone() {
                            let alive = d.status.files.iter().any(|f| {
                                f.path == p && (if staged { f.staged() } else { f.unstaged() || f.untracked() || f.conflicted })
                            });
                            if !alive {
                                this.sel_file = None;
                                this.diff.clear();
                            }
                        }
                        this.data = Some(d);
                    }
                    Err(e) => {
                        this.data = None;
                        this.error = Some(e);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn show_file_diff(&mut self, path: String, staged: bool, cx: &mut Context<Self>) {
        let Some(repo) = self.repo() else { return };
        let untracked = self
            .data
            .as_ref()
            .is_some_and(|d| d.status.files.iter().any(|f| f.path == path && f.untracked()));
        self.sel_file = Some((path.clone(), staged));
        self.diff_title = path.clone();
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let p = path.clone();
            let lines = cx
                .background_spawn(async move {
                    let r = if untracked {
                        run_git(&repo, &["diff", "--no-index", "--no-ext-diff", "--", "NUL", &p])
                    } else if staged {
                        run_git(&repo, &["diff", "--cached", "--no-ext-diff", "--", &p])
                    } else {
                        run_git(&repo, &["diff", "--no-ext-diff", "--", &p])
                    };
                    parse_diff(&r.out, 5000)
                })
                .await;
            this.update(cx, |this, cx| {
                if this.sel_file.as_ref().is_some_and(|(p, s)| *p == path && *s == staged) {
                    this.diff = lines;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn show_commit(&mut self, hash: String, cx: &mut Context<Self>) {
        let Some(repo) = self.repo() else { return };
        self.sel_commit = Some(hash.clone());
        self.detail = None;
        self.diff.clear();
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let h = hash.clone();
            let d = cx.background_spawn(async move { parse::load_commit_detail(&repo, &h) }).await;
            this.update(cx, |this, cx| {
                if this.sel_commit.as_deref() == Some(hash.as_str()) {
                    this.detail = d;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn show_commit_file(&mut self, path: String, cx: &mut Context<Self>) {
        let (Some(repo), Some(d)) = (self.repo(), self.detail.clone()) else { return };
        self.diff_title = path.clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let lines = cx
                .background_spawn(async move {
                    let base = if d.parent.is_empty() {
                        "4b825dc642cb6eb9a060e54bf8d69288fbee4904".to_string()
                    } else {
                        d.parent.clone()
                    };
                    let r = run_git(&repo, &["diff", "--no-ext-diff", &base, &d.hash, "--", &path]);
                    parse_diff(&r.out, 5000)
                })
                .await;
            this.update(cx, |this, cx| {
                this.diff = lines;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    // ------------------------------------------------------------ 操作

    /// git の命令を順に実行する。最初に失敗した所で止め、終わったら読み直す。
    fn run_ops(&mut self, label: &str, cmds: Vec<Vec<String>>, cx: &mut Context<Self>) {
        let Some(repo) = self.repo() else { return };
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(label.to_string());
        let label = label.to_string();
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let result = cx
                .background_spawn(async move {
                    let mut last_out = String::new();
                    for c in cmds {
                        let a: Vec<&str> = c.iter().map(String::as_str).collect();
                        let r = run_git(&repo, &a);
                        if !r.ok() {
                            let e = if r.err.trim().is_empty() { r.out } else { r.err };
                            return Err(e.trim().to_string());
                        }
                        last_out = format!("{}{}", r.out.trim(), r.err.trim());
                    }
                    Ok(last_out)
                })
                .await;
            this.update(cx, |this, cx| {
                this.busy = None;
                this.log = Some(match result {
                    Ok(o) => (true, if o.is_empty() { format!("{label}: 完了") } else { format!("{label}: {}", first_lines(&o, 3)) }),
                    Err(e) => (false, format!("{label}に失敗: {}", first_lines(&e, 6))),
                });
                this.reload(cx, true);
                if let Some((p, s)) = this.sel_file.clone() {
                    this.show_file_diff(p, s, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn stage(&mut self, path: &str, cx: &mut Context<Self>) {
        self.run_ops("ステージ", vec![vec!["add".into(), "--".into(), path.into()]], cx);
    }

    fn unstage(&mut self, path: &str, cx: &mut Context<Self>) {
        let no_commits = self.data.as_ref().is_some_and(|d| d.status.no_commits);
        let cmd = if no_commits {
            vec!["rm".into(), "--cached".into(), "-q".into(), "--".into(), path.into()]
        } else {
            vec!["restore".into(), "--staged".into(), "--".into(), path.into()]
        };
        self.run_ops("ステージ解除", vec![cmd], cx);
    }

    fn stage_all(&mut self, cx: &mut Context<Self>) {
        self.run_ops("すべてステージ", vec![vec!["add".into(), "-A".into()]], cx);
    }

    fn commit(&mut self, push: bool, cx: &mut Context<Self>) {
        let m = self.msg.read(cx).text();
        let m = m.trim().to_string();
        if m.is_empty() {
            self.log = Some((false, "コミットメッセージを入力してください".into()));
            cx.notify();
            return;
        }
        let has_staged = self.data.as_ref().is_some_and(|d| d.status.files.iter().any(|f| f.staged()));
        let mut cmds: Vec<Vec<String>> = Vec::new();
        if !has_staged {
            // ステージが空なら、すべての変更を入れる（このクライアントの既定の動き）
            cmds.push(vec!["add".into(), "-A".into()]);
        }
        cmds.push(vec!["commit".into(), "-m".into(), m]);
        if push {
            cmds.push(push_cmd(self.data.as_ref()));
        }
        self.msg.update(cx, |t, cx| {
            // 失敗しても書き直さずに済むよう、成功を待たずに消さない（成功時に空にする）
            let _ = t;
            cx.notify();
        });
        let msg = self.msg.clone();
        let label = if push { "コミットして Push" } else { "コミット" };
        self.run_ops(label, cmds, cx);
        // 成功したかは run_ops のあとに分かる。ここでは、ログが成功なら空にする監視を 1 回だけ置く
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            for _ in 0..600 {
                cx.background_executor().timer(Duration::from_millis(200)).await;
                let state = this.update(cx, |t, _| (t.busy.is_some(), t.log.clone())).ok();
                match state {
                    Some((false, log)) => {
                        if matches!(log, Some((true, _))) {
                            msg.update(cx, |t, cx| {
                                t.clear(cx);
                            });
                        }
                        break;
                    }
                    Some(_) => {}
                    None => break,
                }
            }
        })
        .detach();
    }

    fn fetch(&mut self, cx: &mut Context<Self>) {
        self.run_ops("Fetch", vec![vec!["fetch".into(), "--all".into(), "--prune".into()]], cx);
    }
    fn pull(&mut self, cx: &mut Context<Self>) {
        self.run_ops("Pull", vec![vec!["pull".into(), "--ff-only".into()]], cx);
    }
    fn push(&mut self, cx: &mut Context<Self>) {
        let c = push_cmd(self.data.as_ref());
        self.run_ops("Push", vec![c], cx);
    }

    #[allow(dead_code)]
    fn checkout(&mut self, name: &str, cx: &mut Context<Self>) {
        self.run_ops("ブランチを切り替え", vec![vec!["switch".into(), name.into()]], cx);
    }
}

fn push_cmd(d: Option<&RepoData>) -> Vec<String> {
    // 追跡先がまだ無いブランチは、origin に作って追跡させる
    match d {
        Some(d) if d.status.upstream.is_empty() && !d.status.detached => {
            vec!["push".into(), "-u".into(), "origin".into(), d.status.branch.clone()]
        }
        _ => vec!["push".into()],
    }
}

fn first_lines(s: &str, n: usize) -> String {
    s.lines().take(n).collect::<Vec<_>>().join("\n")
}

// ---------------------------------------------------------------- 描画

fn button(id: impl Into<gpui::ElementId>, label: impl Into<SharedString>, enabled: bool) -> Stateful<gpui::Div> {
    let b = div()
        .id(id)
        .px_3()
        .h(px(28.))
        .flex()
        .items_center()
        .rounded_md()
        .border_1()
        .border_color(BORDER)
        .text_size(px(13.))
        .child(label.into());
    if enabled {
        b.bg(PANEL_HI).hover(|s| s.bg(HOVER)).cursor_pointer().text_color(TEXT)
    } else {
        b.bg(PANEL).text_color(DIM)
    }
}

fn status_color(c: char) -> gpui::Rgba {
    match c {
        'A' | '?' => ADD_FG,
        'D' => DEL_FG,
        'U' => WARN,
        _ => ACCENT,
    }
}

impl KGit {
    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = div().id("repos").flex().flex_col().gap_0p5().overflow_y_scroll().flex_1();
        for (i, r) in self.repos.iter().enumerate() {
            let name = r.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| r.to_string_lossy().to_string());
            let sel = self.cur == Some(i);
            list = list.child(
                div()
                    .id(("repo", i))
                    .group("row")
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_2()
                    .h(px(30.))
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if sel { SELECT } else { PANEL })
                    .hover(|s| s.bg(HOVER))
                    .on_click(cx.listener(move |this, _, _, cx| this.select_repo(i, cx)))
                    .child(div().text_size(px(13.)).overflow_hidden().child(name))
                    .child(
                        div()
                            .id(("rm", i))
                            .invisible()
                            .group_hover("row", |s| s.visible())
                            .px_1()
                            .text_color(DIM)
                            .hover(|s| s.text_color(DEL_FG))
                            .child("×")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.remove_repo(i, cx)
                            })),
                    ),
            );
        }
        div()
            .w(px(210.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .bg(PANEL)
            .border_r_1()
            .border_color(BORDER)
            .child(div().px_1().text_size(px(12.)).text_color(DIM).child("リポジトリ"))
            .child(list)
            .child(button("add", "＋ フォルダーを追加", true).on_click(cx.listener(|this, _, _, cx| this.pick_folder(cx))))
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(d) = &self.data else {
            return div().h(px(48.)).flex_none().border_b_1().border_color(BORDER);
        };
        let st = &d.status;
        let idle = self.busy.is_none();
        let sync = if st.upstream.is_empty() {
            "追跡先なし".to_string()
        } else {
            format!("↑{} ↓{}", st.ahead, st.behind)
        };
        let mut trouble = div();
        if st.in_trouble() {
            let what = if st.rebasing { "リベース中" } else if st.merging { "マージ中" } else if st.picking { "チェリーピック中" } else if st.reverting { "リバート中" } else { "競合あり" };
            trouble = trouble
                .px_2()
                .py_0p5()
                .rounded_md()
                .bg(WARN_BG)
                .text_color(WARN)
                .text_size(px(12.))
                .child(format!("{what}（競合 {} 件）", st.conflict_count()));
        }
        div()
            .h(px(48.))
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .border_b_1()
            .border_color(BORDER)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().font_weight(FontWeight::SEMIBOLD).text_size(px(15.)).child(if st.detached { "(HEAD 分離)".to_string() } else { st.branch.clone() }))
                    .child(div().text_size(px(12.)).text_color(DIM).child(sync)),
            )
            .child(trouble)
            .child(div().flex_1())
            .child(button("fetch", "Fetch", idle).on_click(cx.listener(|this, _, _, cx| this.fetch(cx))))
            .child(button("pull", "Pull", idle).on_click(cx.listener(|this, _, _, cx| this.pull(cx))))
            .child(button("push", "Push", idle).on_click(cx.listener(|this, _, _, cx| this.push(cx))))
            .child(button("refresh", "再読み込み", idle).on_click(cx.listener(|this, _, _, cx| this.reload(cx, true))))
    }

    fn tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tab = |id: &'static str, label: String, t: Tab, cur: Tab, cx: &mut Context<Self>| {
            div()
                .id(id)
                .px_3()
                .h(px(34.))
                .flex()
                .items_center()
                .cursor_pointer()
                .text_size(px(13.))
                .border_b_2()
                .border_color(if t == cur { ACCENT } else { BG })
                .text_color(if t == cur { TEXT } else { DIM })
                .hover(|s| s.text_color(TEXT))
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.tab = t;
                    this.diff.clear();
                    this.sel_file = None;
                    cx.notify();
                }))
        };
        let n = self.data.as_ref().map(|d| d.status.files.len()).unwrap_or(0);
        div()
            .flex()
            .h(px(34.))
            .flex_none()
            .px_2()
            .border_b_1()
            .border_color(BORDER)
            .child(tab("tab-changes", format!("変更 {n}"), Tab::Changes, self.tab, cx))
            .child(tab("tab-history", "履歴".to_string(), Tab::History, self.tab, cx))
    }

    fn file_row(&self, f: &FileChange, staged: bool, idx: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let mark = if f.conflicted { 'U' } else if staged { f.x } else if f.untracked() { '?' } else { f.y };
        let sel = self.sel_file.as_ref().is_some_and(|(p, s)| *p == f.path && *s == staged);
        let path = f.path.clone();
        let p2 = f.path.clone();
        let (dir, name) = match f.path.rfind('/') {
            Some(i) => (f.path[..=i].to_string(), f.path[i + 1..].to_string()),
            None => (String::new(), f.path.clone()),
        };
        let conflicted = f.conflicted;
        div()
            .id(("file", idx * 2 + staged as usize))
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .h(px(26.))
            .cursor_pointer()
            .bg(if sel { SELECT } else { BG })
            .hover(|s| s.bg(HOVER))
            .on_click(cx.listener(move |this, _, _, cx| this.show_file_diff(path.clone(), staged, cx)))
            .child(div().w(px(14.)).text_color(status_color(mark)).font_weight(FontWeight::BOLD).text_size(px(12.)).child(mark.to_string()))
            .child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .text_size(px(13.))
                    .whitespace_nowrap()
                    .child(div().flex().child(div().text_color(DIM).child(dir)).child(name)),
            )
            .child(
                div()
                    .id(("stage", idx * 2 + staged as usize))
                    .px_2()
                    .rounded_sm()
                    .text_size(px(12.))
                    .text_color(DIM)
                    .hover(|s| s.bg(PANEL_HI).text_color(TEXT))
                    .child(if conflicted { "" } else if staged { "解除" } else { "追加" })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if staged { this.unstage(&p2, cx) } else { this.stage(&p2, cx) }
                    })),
            )
    }

    fn changes_pane(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut staged = Vec::new();
        let mut unstaged = Vec::new();
        if let Some(d) = &self.data {
            for (i, f) in d.status.files.iter().enumerate() {
                if f.staged() {
                    staged.push(self.file_row(f, true, i, cx).into_any_element());
                }
                if f.conflicted || f.unstaged() || f.untracked() {
                    unstaged.push(self.file_row(f, false, i, cx).into_any_element());
                }
            }
        }
        let section = |title: String, rows: Vec<gpui::AnyElement>, id: &'static str| {
            div()
                .flex()
                .flex_col()
                .min_h_0()
                .flex_1()
                .child(div().px_2().h(px(24.)).flex().items_center().text_size(px(12.)).text_color(DIM).child(title))
                .child(div().id(id).flex_1().overflow_y_scroll().children(rows))
        };
        let has_msg = !self.msg.read(cx).content.is_empty();
        let idle = self.busy.is_none();
        div()
            .w(px(360.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .border_r_1()
            .border_color(BORDER)
            .child(section(format!("ステージ済み ({})", staged.len()), staged, "staged"))
            .child(div().h_px().bg(BORDER))
            .child(section(format!("変更 ({})", unstaged.len()), unstaged, "unstaged"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_2()
                    .border_t_1()
                    .border_color(BORDER)
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(INPUT_BG)
                            .border_1()
                            .border_color(BORDER)
                            .child(self.msg.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(button("all", "すべて追加", idle).on_click(cx.listener(|this, _, _, cx| this.stage_all(cx))))
                            .child(div().flex_1())
                            .child(button("commit", "コミット", idle && has_msg).on_click(cx.listener(|this, _, _, cx| this.commit(false, cx))))
                            .child(
                                button("commit-push", "コミットして Push", idle && has_msg)
                                    .bg(if idle && has_msg { ACCENT_BG } else { PANEL })
                                    .on_click(cx.listener(|this, _, _, cx| this.commit(true, cx))),
                            ),
                    ),
            )
    }

    fn diff_pane(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let body = if self.diff.is_empty() {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(DIM)
                .child(if self.sel_file.is_some() || self.detail.is_some() { "差分はありません" } else { "ファイルを選ぶと、差分を表示します" })
                .into_any_element()
        } else {
            uniform_list(
                "diff",
                self.diff.len(),
                cx.processor(|this, range: std::ops::Range<usize>, _w, _cx| {
                    range.map(|i| diff_row(&this.diff[i], i)).collect::<Vec<_>>()
                }),
            )
            .track_scroll(&self.diff_scroll)
            .flex_1()
            .into_any_element()
        };
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(34.))
                    .flex_none()
                    .px_3()
                    .flex()
                    .items_center()
                    .border_b_1()
                    .border_color(BORDER)
                    .text_size(px(13.))
                    .text_color(DIM)
                    .child(self.diff_title.clone()),
            )
            .child(body)
    }

    fn history_pane(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(d) = &self.data else { return div().into_any_element() };
        let lanes = d.max_lanes.min(10);
        let list = uniform_list(
            "history",
            d.commits.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _w, cx| {
                let Some(d) = &this.data else { return Vec::new() };
                range
                    .map(|i| {
                        let c = &d.commits[i];
                        let sel = this.sel_commit.as_deref() == Some(c.hash.as_str());
                        let hash = c.hash.clone();
                        commit_row(c, i, lanes, sel).on_click(cx.listener(move |this, _, _, cx| this.show_commit(hash.clone(), cx)))
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.history_scroll)
        .flex_1();

        let detail = match &self.detail {
            Some(dt) => {
                let mut files = div().id("cfiles").max_h(px(180.)).overflow_y_scroll();
                for (i, f) in dt.files.iter().enumerate() {
                    let p = f.path.clone();
                    files = files.child(
                        div()
                            .id(("cf", i))
                            .flex()
                            .gap_2()
                            .px_2()
                            .h(px(24.))
                            .items_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(HOVER))
                            .on_click(cx.listener(move |this, _, _, cx| this.show_commit_file(p.clone(), cx)))
                            .child(div().w(px(14.)).text_size(px(12.)).font_weight(FontWeight::BOLD).text_color(status_color(f.st)).child(f.st.to_string()))
                            .child(div().text_size(px(13.)).child(f.path.clone())),
                    );
                }
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_2()
                    .border_t_1()
                    .border_color(BORDER)
                    .child(div().text_size(px(13.)).child(dt.message.clone()))
                    .child(div().text_size(px(12.)).text_color(DIM).child(format!("{} <{}>  {}  {}", dt.author, dt.email, dt.date, &dt.hash[..dt.hash.len().min(8)])))
                    .child(files)
                    .into_any_element()
            }
            None => div().into_any_element(),
        };
        div()
            .w(px(520.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .border_r_1()
            .border_color(BORDER)
            .child(list)
            .child(detail)
            .into_any_element()
    }
}

fn diff_row(l: &DiffLine, i: usize) -> Stateful<gpui::Div> {
    let (bg, fg) = match l.kind {
        DiffKind::Add => (ADD_BG, ADD_FG),
        DiffKind::Del => (DEL_BG, DEL_FG),
        DiffKind::Hunk => (HUNK_BG, ACCENT),
        DiffKind::Note => (BG, DIM),
        DiffKind::Context => (BG, TEXT),
    };
    let no = |n: u32| if n == 0 { String::new() } else { n.to_string() };
    div()
        .id(i)
        .h(px(20.))
        .flex()
        .bg(bg)
        .font_family("Consolas")
        .text_size(px(13.))
        .child(div().w(px(46.)).flex_none().text_right().pr_2().text_color(DIM).child(no(l.old_no)))
        .child(div().w(px(46.)).flex_none().text_right().pr_2().text_color(DIM).child(no(l.new_no)))
        .child(div().w(px(14.)).flex_none().text_color(fg).child(match l.kind { DiffKind::Add => "+", DiffKind::Del => "-", _ => "" }))
        .child(div().text_color(fg).whitespace_nowrap().child(l.text.clone()))
}

fn lane_color(i: u8) -> gpui::Rgba {
    const C: [u32; 8] = [0x4c8bf5, 0xe5aa28, 0x3fb950, 0xf47067, 0xb083f0, 0x39c5cf, 0xff8fb1, 0xa5d6a7];
    gpui::rgb(C[(i % 8) as usize])
}

fn commit_row(c: &Commit, i: usize, lanes: usize, sel: bool) -> Stateful<gpui::Div> {
    const LANE_W: f32 = 14.0;
    const ROW_H: f32 = 28.0;
    let segs = c.segs.clone();
    let (col, color) = (c.col, c.col_color);
    let graph = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let x = |lane: i16| bounds.left() + px(LANE_W * (lane.min(9) as f32) + LANE_W / 2.0);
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
            let cx0 = x(col as i16);
            let cy = y(1);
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

    let mut refs = div().flex().gap_1().flex_none();
    for r in c.refs.iter().take(4) {
        let (bg, fg) = match (r.kind, r.head) {
            (_, true) => (ACCENT_BG, TEXT),
            (RefKind::Tag, _) => (WARN_BG, WARN),
            (RefKind::Remote, _) => (PANEL_HI, DIM),
            _ => (ADD_BG, ADD_FG),
        };
        refs = refs.child(div().px_1p5().rounded_sm().bg(bg).text_color(fg).text_size(px(11.)).child(r.name.clone()));
    }
    div()
        .id(("c", i))
        .w_full()
        .overflow_hidden()
        .h(px(ROW_H))
        .flex()
        .items_center()
        .gap_2()
        .pr_2()
        .cursor_pointer()
        .bg(if sel { SELECT } else { BG })
        .hover(|s| s.bg(HOVER))
        .child(graph)
        .child(refs)
        .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_size(px(13.)).child(c.subject.clone()))
        .child(div().flex_none().text_size(px(12.)).text_color(DIM).child(format_rel_time(c.time, now())))
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

impl Render for KGit {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let main = if let Some(e) = &self.error {
            div().flex_1().flex().items_center().justify_center().text_color(DEL_FG).child(e.clone()).into_any_element()
        } else if self.cur.is_none() {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(DIM)
                .child("左の「＋ フォルダーを追加」から、Git リポジトリを開きます")
                .into_any_element()
        } else {
            let left = match self.tab {
                Tab::Changes => self.changes_pane(cx).into_any_element(),
                Tab::History => self.history_pane(cx).into_any_element(),
            };
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(self.toolbar(cx))
                .child(self.tabs(cx))
                .child(div().flex_1().min_h_0().flex().child(left).child(self.diff_pane(cx)))
                .into_any_element()
        };

        let status = if let Some(b) = &self.busy {
            Some((DIM, format!("{b} を実行中…")))
        } else {
            self.log.as_ref().map(|(ok, t)| (if *ok { ADD_FG } else { DEL_FG }, t.clone()))
        };

        div()
            .key_context("Root")
            .on_action(cx.listener(|this, _: &DoCommit, _, cx| this.commit(false, cx)))
            .on_action(cx.listener(|this, _: &Refresh, _, cx| this.reload(cx, true)))
            .size_full()
            .flex()
            .flex_col()
            .bg(BG)
            .text_color(TEXT)
            .font_family("Segoe UI")
            .child(div().flex_1().min_h_0().flex().child(self.sidebar(cx)).child(main))
            .children(status.map(|(c, t)| {
                div()
                    .flex_none()
                    .px_3()
                    .py_1()
                    .max_h(px(110.))
                    .overflow_hidden()
                    .border_t_1()
                    .border_color(BORDER)
                    .bg(PANEL)
                    .text_size(px(12.))
                    .text_color(c)
                    .child(t)
            }))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        input::bind_keys(cx);
        cx.bind_keys([
            KeyBinding::new("ctrl-enter", DoCommit, None),
            KeyBinding::new("f5", Refresh, None),
        ]);
        let bounds = Bounds::centered(None, size(px(1240.), px(780.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions { title: Some("K-Git".into()), ..Default::default() }),
                ..Default::default()
            },
            |window, cx| {
                let v = cx.new(KGit::new);
                let h = v.read(cx).msg.read(cx).focus_handle.clone();
                window.focus(&h, cx);
                v
            },
        )
        .detach();
        cx.activate(true);
    });
}

#[allow(dead_code)]
fn _unused(_: &Path, _: &MouseButton) {}
