//! 画面の状態と、git への操作。
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gpui::{AppContext, AsyncApp, Context, Entity, PathPromptOptions, Subscription, UniformListScrollHandle, WeakEntity};
use kgit_core::conflict::{self, Choice, Segment};
use kgit_core::encoding::{self, EncOptions, EncReport, Kind};
use kgit_core::inline;
use kgit_core::parse::{self, parse_diff};
use kgit_core::publish::{self, FolderState};
use kgit_core::settings::{self, Settings};
use kgit_core::sync::sync_all;
use kgit_core::{CommitDetail, DiffLine, RepoData, run_git};

use crate::editor::{Editor, EditorEvent};
use crate::input::TextInput;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Changes,
    History,
}

/// 開いているメニュー・ドロップダウン。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pop {
    Menu(usize),
    Repo,
    Branch,
}

/// メニューの項目。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MenuAct {
    OpenFolder,
    Clone,
    Settings,
    Quit,
    Fetch,
    Pull,
    Push,
    Reload,
    Encoding,
    NewBranch,
    Branches,
    NewTag,
    StashNow,
    Stashes,
    ShowChanges,
    ShowHistory,
    FilterHistory,
    ToggleTheme,
    Help(&'static str),
    /// ブランチ（リポジトリ）を公開する
    Publish,
    /// Git で管理していないフォルダーを選んで、GitHub に公開する
    PublishFolder,
    GhSignIn,
    GhSignOut,
}

/// 実行する git の命令の並び（最初に失敗した所で止まる）。
#[derive(Clone)]
pub struct Act {
    pub label: String,
    pub cmds: Vec<Vec<String>>,
    /// 終わったあとに出す「元に戻す」（見出し, 命令）
    pub undo: Option<(String, Vec<Vec<String>>)>,
}

impl Act {
    pub fn with_undo(mut self, label: &str, cmds: Vec<Vec<String>>) -> Act {
        self.undo = Some((label.into(), cmds));
        self
    }
}

pub fn g(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| s.to_string()).collect()
}

pub fn act(label: &str, cmds: Vec<Vec<String>>) -> Act {
    Act { label: label.into(), cmds, undo: None }
}

#[derive(Clone)]
pub enum PromptKind {
    NewBranch,
    NewTag,
    Stash,
    BranchAt(String),
    TagAt(String),
    RenameBranch(String),
    /// リモートの URL を登録して、今のブランチを公開する
    Publish,
}

pub enum Dialog {
    Prompt { title: String, label: String, input: Entity<TextInput>, kind: PromptKind },
    Confirm { title: String, body: String, buttons: Vec<(String, Act)> },
    Info { title: String, body: String },
    Settings,
    /// ブランチ・タグの管理
    Branches,
    /// スタッシュの一覧
    Stashes,
    Encoding { opts: EncOptions, report: Option<EncReport>, applied: bool },
    Clone { url: Entity<TextInput>, dir: Entity<TextInput> },
    /// GitHub のサインイン（デバイスフロー）。画面に出すコードと、今の状態
    GitHubSignIn { user_code: String, uri: String, status: String },
    /// GitHub に新しいリポジトリを作って公開する
    /// `folder` があれば、そのフォルダーをリポジトリにするところから始める
    Publish { name: Entity<TextInput>, private: bool, folder: Option<FolderPub>, error: Option<String> },
    /// 公開が終わった（公開先の URL）
    Published { url: String },
}

/// これからリポジトリにするフォルダー。
pub struct FolderPub {
    pub path: PathBuf,
    /// 別のリポジトリの中にあるときは、その場所
    pub inside: Option<PathBuf>,
    /// 何が入るかの下見（調べている間は None）
    pub scan: Option<Result<kgit_core::publish::Scan, String>>,
}

/// 公開の途中の、どこで止まったか。
enum PubFail {
    Init(String),
    Create(String),
    Push(String),
}

/// 右側に出すもの。
pub enum Right {
    Diff,
    Edit(EditState),
    Conflict(ConflictState),
}

pub struct EditState {
    pub path: String,
    pub editor: Entity<Editor>,
    pub crlf: bool,
    pub bom: bool,
}

/// 読み込んだ作業中のファイル（UTF-8 のものだけ）。
pub struct Loaded {
    /// ディスクにあったままの中身。保存のときに、外で変わっていないかを確かめる
    raw: Vec<u8>,
    text: String,
    crlf: bool,
    bom: bool,
}

/// 差分の画面での直接編集。
pub struct InlineState {
    pub path: String,
    pub editor: Entity<Editor>,
    abs: PathBuf,
    raw: Vec<u8>,
    crlf: bool,
    bom: bool,
    _sub: Subscription,
}

/// 直接編集のためにファイルを読む。大きすぎるもの・UTF-8 でないものは None（差分を見るだけになる）。
fn load_text(abs: &Path) -> Option<Loaded> {
    if std::fs::metadata(abs).ok()?.len() > 2 * 1024 * 1024 {
        return None;
    }
    let raw = std::fs::read(abs).ok()?;
    let (kind, text) = encoding::decode(&raw).ok()?;
    if !matches!(kind, Kind::Utf8 | Kind::Utf8Bom) {
        return None;
    }
    // 改行が混ざったファイルは、触っていない行の改行を変えないように、\r を残したまま扱う
    let n = text.matches("\r\n").count();
    let crlf = n > 0 && n == text.matches('\n').count();
    let text = if crlf { text.replace("\r\n", "\n") } else { text };
    Some(Loaded { raw, text, crlf, bom: kind == Kind::Utf8Bom })
}

/// 画面の文字列を、元の改行と BOM に戻す。
fn to_bytes(text: &str, crlf: bool, bom: bool) -> Vec<u8> {
    let mut b = if bom { vec![0xEF, 0xBB, 0xBF] } else { Vec::new() };
    b.extend(if crlf { text.replace('\n', "\r\n").into_bytes() } else { text.as_bytes().to_vec() });
    b
}

/// 作業中のファイルの差分（ステージ済みと未ステージをまとめて、HEAD との差）。
fn load_file_diff(repo: &Path, p: &str, untracked: bool, no_commits: bool, ws: bool) -> Vec<DiffLine> {
    let r = if untracked {
        if p.ends_with('/') {
            return vec![note("フォルダーです。追加すると、中のファイルが一覧に出ます")];
        }
        run_git(repo, &["diff", "--no-index", "--no-ext-diff", "--", "NUL", p])
    } else {
        let mut a = vec!["diff", "--no-ext-diff"];
        if ws {
            a.push("-w");
        }
        a.push(if no_commits { "--cached" } else { "HEAD" });
        a.push("--");
        a.push(p);
        run_git(repo, &a)
    };
    parse_diff(&r.out, 5000)
}

/// 右クリックのメニューの項目。
#[derive(Clone)]
pub enum CtxAct {
    CopyText(String),
    DiscardFile(String),
    IgnoreFile(String),
    EditFile(String),
    BranchAt(String),
    TagAt(String),
    CherryPick(String),
    Revert(String),
    StageFile(String),
    UnstageFile(String),
    Reveal(String),
    Switch(String),
    Merge(String),
    Rebase(String),
    DeleteBranch(String),
    RenameBranch(String),
    PushBranch(String),
    SwitchRemote(String),
    DeleteRemote(String),
    ResetSoft(String),
    ResetHard(String),
    Checkout(String),
}

pub struct ConflictState {
    pub path: String,
    pub segs: Vec<Segment>,
    /// 競合ごとの「結果」の欄（空なら、まだ解決していない）
    pub results: Vec<Entity<Editor>>,
    pub crlf: bool,
    pub swapped: bool,
}

pub struct KGit {
    pub settings: Settings,
    /// GitHub にサインイン済みなら（ユーザー名, トークン）
    pub gh: Option<(String, String)>,
    /// サインインが終わったら、公開の続きをするか
    pub publish_after_login: bool,
    /// サインインのあとに続きをするフォルダー
    pub publish_folder: Option<(PathBuf, Option<PathBuf>)>,
    /// サインインの待ちを止めるための番号（閉じたら変える）
    pub gh_session: u64,
    pub cur: Option<usize>,
    pub data: Option<RepoData>,
    pub error: Option<String>,
    pub tab: Tab,
    pub sel_file: Option<(String, bool)>,
    /// 変更ファイルの複数選択（Shift / Ctrl + クリック）。ふつうのクリックでは 1 件になる
    pub sel_files: Vec<String>,
    /// Shift で範囲を選ぶときの起点
    pub sel_anchor: Option<String>,
    /// 差分の読み込み済みの結果（パスと空白無視の有無ごと）。選び直したときに、すぐ出すため
    pub diff_cache: std::collections::HashMap<(String, bool), Vec<DiffLine>>,
    /// 差分を読み込み中（前のファイルの差分を残さず、案内も出さない）
    pub diff_loading: bool,
    pub diff: Vec<DiffLine>,
    pub diff_title: String,
    pub right: Right,
    /// 差分の画面での直接編集（作業中の、UTF-8 のファイルを見ているとき）
    pub inline: Option<InlineState>,
    inline_gen: u64,
    /// 直接編集で保存して、まだコミットしていないファイル（リポジトリ, パス）
    saved: std::collections::HashSet<(String, String)>,
    pub sel_commit: Option<String>,
    pub detail: Option<CommitDetail>,
    /// 読んだコミットの情報と最初のファイルの差分（切り替え直しや隣のコミットが すぐ出る）。空白を無視しない状態のものだけ
    pub commit_cache: std::collections::HashMap<String, (CommitDetail, Vec<DiffLine>)>,
    pub commit_cache_order: std::collections::VecDeque<String>,
    /// 左右に並べる行の組み立て結果（差分が変わるまで使い回す）
    pub diff_rev: u64,
    pub sbs_cache: std::cell::RefCell<Option<(u64, std::rc::Rc<Vec<crate::views::SbsRow>>)>>,
    pub filter: Entity<TextInput>,
    pub filtered: Vec<usize>,
    /// コミットのタイトル
    pub msg: Entity<TextInput>,
    /// コミットの説明
    pub desc: Entity<Editor>,
    pub amend: bool,
    pub ignore_ws: bool,
    /// 差分を左右に並べて見せる
    pub side_by_side: bool,
    pub pop: Option<Pop>,
    pub last_fetch: Option<i64>,
    pub file_filter: Entity<TextInput>,
    pub log: Option<(bool, String)>,
    pub busy: Option<String>,
    pub generation: u64,
    /// 全部読む読み込みが動いている世代（その間は、軽い読み直しで上書きしない）
    pub full_gen: u64,
    /// 直前の軽い読み込みの結果（変わっていなければ、画面を作り直さない）
    pub prev_light: Option<(kgit_core::RepoStatus, std::collections::HashMap<String, (u32, u32)>)>,
    /// 見つかった新しい版（あれば、帯で知らせる）
    pub update: Option<kgit_core::update::Update>,
    pub updating: bool,
    /// 自分でチェックを外したファイル（リポジトリ, パス）。これ以外の変更は、いつも自動でステージする
    pub seen: std::collections::HashSet<(String, String)>,
    pub diff_scroll: UniformListScrollHandle,
    pub history_scroll: UniformListScrollHandle,
    pub dialog: Option<Dialog>,
    pub open_conflict_after: bool,
    pub subs: Vec<Subscription>,
    pub last_sync: Instant,
    pub pending_focus: bool,
    /// 右クリックのメニュー（位置, 項目）
    pub ctx: Option<(gpui::Point<gpui::Pixels>, Vec<(String, CtxAct)>)>,
    /// 直前に作ったコミットの題名（Undo の表示用）
    pub last_commit: Option<String>,
    /// 直前の操作を元に戻す命令（見出し, 命令）
    pub undo: Option<(String, Vec<Vec<String>>)>,
    /// いま走らせている操作が成功したら、undo にする
    pub pending_undo: Option<(String, Vec<Vec<String>>)>,
    /// 通知した「リモートの新しい変更」の件数（リポジトリごと）。増えたときだけ、また知らせる
    pub notified: std::collections::HashMap<String, u32>,
    /// コミットの詳細で選んでいるファイル
    pub sel_cfile: Option<String>,
}

impl KGit {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let settings = settings::load();
        let msg = cx.new(|cx| TextInput::new(cx, "コミット タイトル（空なら Commit）"));
        let desc = cx.new(|cx| Editor::plain(cx, "説明"));
        let file_filter = cx.new(|cx| TextInput::new(cx, "ファイル名で絞り込み（Ctrl+F）"));
        let filter = cx.new(|cx| TextInput::new(cx, "履歴を絞り込む（Ctrl+F）"));
        let cur = if settings.repos.is_empty() { None } else { Some(settings.active.min(settings.repos.len() - 1)) };
        // 動作確認用: KGIT_TAB で、最初に開くタブを選べる
        let tab = match std::env::var("KGIT_TAB").as_deref() {
            Ok("history") => Tab::History,
            _ => Tab::Changes,
        };
        let mut this = Self {
            settings,
            cur,
            data: None,
            error: None,
            tab,
            sel_file: None,
            sel_files: Vec::new(),
            sel_anchor: None,
            diff_cache: Default::default(),
            diff_loading: false,
            diff: Vec::new(),
            diff_title: String::new(),
            right: Right::Diff,
            inline: None,
            inline_gen: 0,
            saved: Default::default(),
            sel_commit: None,
            detail: None,
            commit_cache: std::collections::HashMap::new(),
            commit_cache_order: std::collections::VecDeque::new(),
            diff_rev: 0,
            sbs_cache: std::cell::RefCell::new(None),
            filter,
            filtered: Vec::new(),
            msg,
            desc,
            amend: false,
            ignore_ws: false,
            side_by_side: std::env::var_os("KGIT_SBS").is_some(),
            pop: None,
            last_fetch: None,
            file_filter,
            log: None,
            busy: None,
            generation: 0,
            full_gen: 0,
            prev_light: None,
            update: None,
            updating: false,
            diff_scroll: UniformListScrollHandle::new(),
            history_scroll: UniformListScrollHandle::new(),
            dialog: None,
            open_conflict_after: std::env::var_os("KGIT_OPEN_CONFLICT").is_some(),
            subs: Vec::new(),
            last_sync: Instant::now(),
            pending_focus: false,
            seen: Default::default(),
            gh: kgit_core::github::load_token(),
            publish_after_login: false,
            publish_folder: None,
            gh_session: 0,
            ctx: None,
            last_commit: None,
            undo: None,
            notified: Default::default(),
            pending_undo: None,
            sel_cfile: None,
        };
        crate::theme::set_mica(this.settings.mica);
        crate::theme::set_light(match this.settings.theme {
            1 => true,
            2 => false,
            _ => crate::theme::system_is_light(),
        });
        // 動作確認用: KGIT_OPEN で、起動時にメニューやダイアログを開く
        match std::env::var("KGIT_OPEN").as_deref() {
            Ok("repo") => this.pop = Some(Pop::Repo),
            Ok("branch") => this.pop = Some(Pop::Branch),
            Ok("menu") => this.pop = Some(Pop::Menu(1)),
            Ok("gh") => this.pop = Some(Pop::Menu(6)),
            Ok("branches") => this.dialog = Some(Dialog::Branches),
            Ok("stashes") => this.dialog = Some(Dialog::Stashes),
            Ok("settings") => this.dialog = Some(Dialog::Settings),
            Ok("publish") => this.open_publish(cx),
            Ok("publish-folder") => this.plan_publish(PathBuf::from(std::env::var("KGIT_PUBLISH_DIR").unwrap_or_default()), cx),
            Ok("menu0") => this.pop = Some(Pop::Menu(0)),
            _ => {}
        }
        if let Some(arg) = std::env::args().nth(1).filter(|a| !a.starts_with("--")) {
            this.add_repo_path(PathBuf::from(arg));
        }
        this.reload(cx, true);
        if this.settings.fetch_on_open {
            this.sync_background(cx, false);
        }
        if let Ok(v) = std::env::var("KGIT_FAKE_UPDATE") {
            this.update = Some(kgit_core::update::Update { version: v, url: String::new() });
        }
        // 新しい版の確認（起動の少しあとに 1 回、そのあとは 6 時間ごと）
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor().timer(Duration::from_secs(8)).await;
            loop {
                let r = cx.background_spawn(async { kgit_core::update::check(env!("CARGO_PKG_VERSION")) }).await;
                let ok = this
                    .update(cx, |this, cx| {
                        if let Ok(Some(u)) = r {
                            this.update = Some(u);
                            cx.notify();
                        }
                    })
                    .is_ok();
                if !ok {
                    break;
                }
                cx.background_executor().timer(Duration::from_secs(6 * 3600)).await;
            }
        })
        .detach();
        // 外で変更されたぶんを拾うために状態を読み直す（10 秒ごと）。設定の間隔で、裏で Fetch / Pull もする。
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor().timer(Duration::from_secs(10)).await;
                let ok = this
                    .update(cx, |this, cx| {
                        if this.busy.is_none() {
                            this.reload(cx, false);
                        }
                        let m = this.settings.auto_minutes as u64;
                        if m > 0 && this.last_sync.elapsed() >= Duration::from_secs(m * 60) {
                            this.sync_background(cx, true);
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

    pub fn repo(&self) -> Option<PathBuf> {
        self.cur.and_then(|i| self.settings.repos.get(i)).map(|r| PathBuf::from(&r.path))
    }

    pub fn save_settings(&self) {
        settings::save(&self.settings);
    }

    // ------------------------------------------------------------ リポジトリの一覧

    pub fn add_repo_path(&mut self, p: PathBuf) {
        let p = p.canonicalize().unwrap_or(p);
        let s = p.to_string_lossy().trim_start_matches(r"\\?\").to_string();
        let i = match self.settings.repos.iter().position(|r| r.path == s) {
            Some(i) => i,
            None => {
                self.settings.repos.push(settings::RepoEntry { path: s, auto_sync: true });
                self.settings.repos.len() - 1
            }
        };
        self.cur = Some(i);
        self.settings.active = i;
        self.save_settings();
    }

    pub fn select_repo(&mut self, i: usize, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        self.cur = Some(i);
        self.settings.active = i;
        self.save_settings();
        self.data = None;
        self.sel_file = None;
        self.sel_files.clear();
        self.sel_anchor = None;
        self.set_diff(Vec::new());
        self.right = Right::Diff;
        self.sel_commit = None;
        self.detail = None;
        self.reload(cx, true);
    }

    pub fn remove_repo(&mut self, i: usize, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        self.settings.repos.remove(i);
        self.settings.active = 0;
        self.save_settings();
        self.cur = if self.settings.repos.is_empty() { None } else { Some(0) };
        self.data = None;
        self.error = None;
        self.set_diff(Vec::new());
        self.right = Right::Diff;
        self.reload(cx, true);
    }

    pub fn pick_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("フォルダーを選ぶ".into()),
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(p) = paths.into_iter().next() {
                    let p2 = p.clone();
                    let st = cx.background_spawn(async move { publish::folder_state(&p2) }).await;
                    this.update(cx, |this, cx| {
                        if st == FolderState::Plain {
                            // Git で管理していないフォルダーは、開いてもエラーになるだけなので、始め方を出す
                            this.plan_publish(p, cx);
                        } else {
                            this.add_repo_path(p);
                            this.select_repo(this.cur.unwrap_or(0), cx);
                        }
                    })
                    .ok();
                }
            }
        })
        .detach();
    }

    /// 公開したいフォルダーを選んでもらう。
    pub fn pick_publish_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions { files: false, directories: true, multiple: false, prompt: Some("公開するフォルダーを選ぶ".into()) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(p) = paths.into_iter().next() {
                    this.update(cx, |this, cx| this.plan_publish(p, cx)).ok();
                }
            }
        })
        .detach();
    }

    /// 選んだフォルダーの今の状態に合わせて、公開の続きを出す。
    pub fn plan_publish(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let p = path.clone();
            let (refuse, st) = cx.background_spawn(async move { (publish::refuse_reason(&p), publish::folder_state(&p)) }).await;
            this.update(cx, |this, cx| {
                match st {
                    // もうリポジトリになっているものは、開いてから、いつもの公開に進む
                    FolderState::Repo { commits, remote } if commits || remote => {
                        this.add_repo_path(path);
                        this.select_repo(this.cur.unwrap_or(0), cx);
                        if remote {
                            this.log = Some((true, "このフォルダーには、もう公開先があります。変更は「プッシュ」で送れます".into()));
                        } else {
                            this.open_publish(cx);
                        }
                    }
                    _ if refuse.is_some() => {
                        this.dialog = Some(Dialog::Info { title: "このフォルダーは公開できません".into(), body: refuse.unwrap_or_default().into() });
                    }
                    FolderState::Inside(top) => this.open_publish_folder(path, Some(top), cx),
                    _ => this.open_publish_folder(path, None, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// フォルダーを公開するダイアログを出して、何が入るかを裏で調べる。
    pub fn open_publish_folder(&mut self, path: PathBuf, inside: Option<PathBuf>, cx: &mut Context<Self>) {
        let init = publish::repo_name(&path);
        self.show_publish(&init, Some(FolderPub { path: path.clone(), inside, scan: None }), cx);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let p = path.clone();
            let r = cx.background_spawn(async move { publish::scan(&p) }).await;
            this.update(cx, |this, cx| {
                if let Some(Dialog::Publish { folder: Some(f), .. }) = &mut this.dialog {
                    if f.path == path {
                        f.scan = Some(r);
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    fn show_publish(&mut self, init: &str, folder: Option<FolderPub>, cx: &mut Context<Self>) {
        let init = init.to_string();
        let name = cx.new(|cx| {
            let mut t = TextInput::new(cx, "リポジトリの名前（半角の英数字）");
            t.set_text(&init, cx);
            t
        });
        self.dialog = Some(Dialog::Publish { name, private: true, folder, error: None });
        self.pending_focus = true;
        cx.notify();
    }

    /// 新しい版を落として入れる。入れ替わるときは、インストーラーが K-Git を閉じて、起動し直す。
    pub fn do_update(&mut self, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        let Some(u) = self.update.clone() else { return };
        if self.updating {
            return;
        }
        self.updating = true;
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = cx.background_spawn(async move { kgit_core::update::download_and_run(&u) }).await;
            this.update(cx, |this, cx| {
                this.updating = false;
                if let Err(e) = r {
                    this.dialog = Some(Dialog::Info { title: "更新できませんでした".into(), body: e });
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn toggle_auto_sync(&mut self, i: usize) {
        if let Some(r) = self.settings.repos.get_mut(i) {
            r.auto_sync = !r.auto_sync;
        }
        self.save_settings();
    }

    // ------------------------------------------------------------ 読み込み

    pub fn reload(&mut self, cx: &mut Context<Self>, full: bool) {
        // まだ何も読めていないときに軽い読み込みで済ませると、履歴とリモートが空のままになる
        // （先に始めた全体の読み込みを、あとの軽い読み込みが追い越して捨てるため）
        let full = full || self.data.is_none();
        let Some(path) = self.repo() else {
            cx.notify();
            return;
        };
        let full = full || self.data.is_none();
        // 全部読む読み込みの最中に軽い読み直しをすると、結果が捨てられて、リモートやブランチが空のままになる
        if !full && self.full_gen == self.generation && self.full_gen != 0 {
            return;
        }
        self.generation += 1;
        let generation = self.generation;
        if full {
            self.full_gen = generation;
        }
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let p = path.clone();
            let r = cx.background_spawn(async move { parse::load_repo(&p, 400, full) }).await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                if this.full_gen == generation {
                    this.full_gen = 0;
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
                                d.commit_stats = old.commit_stats;
                            }
                        }
                        // 選んでいるファイルが、自動のステージなどで「ステージ済み」⇔「未ステージ」に移っても、選択を外さない
                        let mut retarget: Option<(String, bool)> = None;
                        if let Some((p, staged)) = this.sel_file.clone() {
                            match d.status.files.iter().find(|f| f.path == p) {
                                Some(f) => {
                                    let now_staged = !(f.unstaged() || f.untracked() || f.conflicted);
                                    if now_staged != staged {
                                        retarget = Some((p, now_staged));
                                    }
                                }
                                // 直接編集で書きかけなら、残す
                                None if this.inline_dirty(cx) => {}
                                None if matches!(this.right, Right::Diff) => {
                                    this.sel_file = None;
                                    this.set_diff(Vec::new());
                                }
                                None => {}
                            }
                        }
                        this.sel_files.retain(|p| d.status.files.iter().any(|f| f.path == *p));
                        // 状態が変わったので、差分のキャッシュは捨てる
                        this.diff_cache.clear();
                        // 動作確認用: KGIT_SELECT=commit|file で、起動時に 1 つ目を選ぶ
                        let auto_commit = (std::env::var("KGIT_SELECT").as_deref() == Ok("commit") && this.sel_commit.is_none()).then(|| d.commits.first().map(|c| c.hash.clone())).flatten();
                        let auto_file = (std::env::var("KGIT_SELECT").as_deref() == Ok("file") && this.sel_file.is_none()).then(|| d.status.files.first().map(|f| f.path.clone())).flatten();
                        let first_conflict = d.status.files.iter().find(|f| f.conflicted).map(|f| f.path.clone());
                        // 初めて見つけた変更ファイルには、自動でチェック（ステージ）を入れる。外したファイルは外したまま
                        let repo_key = this.repo().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                        // 変更の一覧から消えたファイル（コミットした・捨てた）は、外した記録も消す
                        this.seen.retain(|(r, p)| *r != repo_key || d.status.files.iter().any(|f| f.path == *p));
                        let mut fresh: Vec<String> = Vec::new();
                        if !d.status.in_trouble() {
                            for f in &d.status.files {
                                if !this.seen.contains(&(repo_key.clone(), f.path.clone())) && !f.conflicted && (f.unstaged() || f.untracked()) {
                                    fresh.push(f.path.clone());
                                }
                            }
                        }
                        // 軽い読み直しで、何も変わっていなければ、画面を作り直さない（10 秒ごとの無駄をなくす）
                        let unchanged = !full
                            && fresh.is_empty()
                            && retarget.is_none()
                            && this.error.is_none()
                            && this.prev_light.as_ref().is_some_and(|(s, st)| *s == d.status && *st == d.stats);
                        this.prev_light = Some((d.status.clone(), d.stats.clone()));
                        this.data = Some(d);
                        // 見ているファイルが外で変わっていたら、差分も新しくする
                        let stale = this.inline.as_ref().is_some_and(|il| std::fs::read(&il.abs).ok().as_ref() != Some(&il.raw));
                        if stale && retarget.is_none() {
                            this.refresh_inline(cx);
                        }
                        if unchanged {
                            return;
                        }
                        if !fresh.is_empty() {
                            if let Some(repo) = this.repo() {
                                cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                                    cx.background_spawn(async move {
                                        for chunk in fresh.chunks(100) {
                                            let mut a: Vec<&str> = vec!["add", "--"];
                                            a.extend(chunk.iter().map(String::as_str));
                                            run_git(&repo, &a);
                                        }
                                    })
                                    .await;
                                    this.update(cx, |this, cx| this.reload(cx, false)).ok();
                                })
                                .detach();
                            }
                        }
                        if std::mem::take(&mut this.open_conflict_after) {
                            if let Some(p) = first_conflict {
                                this.tab = Tab::Changes;
                                this.open_conflict(p, cx);
                            }
                        }
                        if let Some(h) = auto_commit {
                            this.show_commit(h, cx);
                        }
                        if let Some(p) = auto_file {
                            this.show_file_diff(p, false, cx);
                        }
                        if let Some((p, st)) = retarget {
                            this.show_file_diff(p, st, cx);
                        }
                        if full {
                            // +N −N は遅いので、画面を出したあとに、裏で読む
                            if let Some(repo) = this.repo() {
                                cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                                    // 見えている先頭の 80 件を先に、続きの 120 件をそのあとに（1 件ずつ重いので、遠い所までは読まない）
                                    for (skip, n) in [(0usize, 80usize), (80, 120)] {
                                        let r2 = repo.clone();
                                        let r3 = repo.clone();
                                        let st = cx.background_spawn(async move { parse::load_commit_stats(&r2, skip, n) }).await;
                                        let alive = this
                                            .update(cx, |this, cx| {
                                                // 読んでいる間に、別のリポジトリへ移っていたら、捨てる
                                                if this.repo().as_ref() != Some(&r3) {
                                                    return false;
                                                }
                                                if let Some(d) = this.data.as_mut() {
                                                    d.commit_stats.extend(st);
                                                    cx.notify();
                                                }
                                                true
                                            })
                                            .unwrap_or(false);
                                        if !alive {
                                            break;
                                        }
                                    }
                                })
                                .detach();
                            }
                        }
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
        if full {
            cx.notify();
        }
    }

    pub fn show_file_diff(&mut self, path: String, staged: bool, cx: &mut Context<Self>) {
        let Some(repo) = self.repo() else { return };
        if self.inline.as_ref().is_some_and(|il| il.path == path && il.abs == repo.join(&path)) {
            // 今見ているファイル（ステージで状態が変わったときなど）。カーソルとスクロールを残して、差分だけ新しくする
            self.sel_file = Some((path, staged));
            self.refresh_inline(cx);
            cx.notify();
            return;
        }
        if !self.flush_inline(cx) {
            return;
        }
        let ws = self.ignore_ws;
        let (untracked, no_commits) = self.diff_mode(&path);
        self.right = Right::Diff;
        self.sel_file = Some((path.clone(), staged));
        self.diff_title = path.clone();
        if let Some(lines) = self.diff_cache.get(&(path.clone(), ws)).cloned() {
            // 読み込み済みなら、git を呼ばずにすぐ出す
            self.set_diff(lines);
            self.diff_loading = false;
            let loaded = load_text(&repo.join(&path));
            self.make_inline(&repo, &path, loaded, cx);
            self.diff_scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
            cx.notify();
            return;
        }
        // 前のファイルの差分を、読み込み中に見せ続けない
        self.set_diff(Vec::new());
        self.diff_loading = true;
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let (p, r) = (path.clone(), repo.clone());
            let (lines, loaded) = cx
                .background_spawn(async move { (load_file_diff(&r, &p, untracked, no_commits, ws), load_text(&r.join(&p))) })
                .await;
            this.update(cx, |this, cx| {
                if this.sel_file.as_ref().is_some_and(|(p, s)| *p == path && *s == staged) {
                    this.diff_cache.insert((path.clone(), ws), lines.clone());
                    this.set_diff(lines);
                    this.make_inline(&repo, &path, loaded, cx);
                    this.diff_scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    // ------------------------------------------------------------ 差分の画面での直接編集

    /// 差分の取り方（追跡していないファイルか, まだコミットがないか）。
    fn diff_mode(&self, path: &str) -> (bool, bool) {
        self.data.as_ref().map_or((false, false), |d| (d.status.files.iter().any(|f| f.path == path && f.untracked()), d.status.no_commits))
    }

    fn inline_dirty(&self, cx: &gpui::App) -> bool {
        self.inline.as_ref().is_some_and(|il| il.editor.read(cx).dirty)
    }

    /// 出ている差分を、そのまま書き換えられるようにする。できないファイル（削除・バイナリ・UTF-8 以外）では何もしない。
    fn make_inline(&mut self, repo: &Path, path: &str, loaded: Option<Loaded>, cx: &mut Context<Self>) {
        let Some(l) = loaded else { return };
        let Some(rows) = inline::build(&self.diff, &l.text.split('\n').collect::<Vec<_>>()) else { return };
        let ext = crate::views::ext_of(path);
        let split = self.side_by_side;
        let editor = cx.new(|cx| Editor::inline(cx, &l.text, rows, split, &ext));
        let sub = cx.subscribe(&editor, |this, _, ev: &EditorEvent, cx| match ev {
            EditorEvent::Save => {
                this.flush_inline(cx);
            }
            EditorEvent::Blocked => {
                this.log = Some((false, "差分に出ていない行にかかるので書き換えませんでした。「ファイル全体」で編集できます".into()));
                cx.notify();
            }
        });
        self.inline = Some(InlineState { path: path.to_string(), editor, abs: repo.join(path), raw: l.raw, crlf: l.crlf, bom: l.bom, _sub: sub });
    }

    /// 直接編集で書きかけの中身を保存する。別の画面へ移る前にも呼ぶ。保存できなかったら false（移るのをやめる）。
    pub fn flush_inline(&mut self, cx: &mut Context<Self>) -> bool {
        let rk = self.repo_key();
        let Some(il) = &mut self.inline else { return true };
        if !il.editor.read(cx).dirty {
            return true;
        }
        let bytes = to_bytes(il.editor.read(cx).text(), il.crlf, il.bom);
        // 外（エディターや git）で変わっていたら、上書きしない
        let err = if std::fs::read(&il.abs).ok().as_ref() != Some(&il.raw) {
            Some("がほかのアプリで変わっているので、保存しませんでした。「取り消す」を押すと、今の中身を読み直します".to_string())
        } else {
            std::fs::write(&il.abs, &bytes).err().map(|e| format!("を保存できませんでした: {e}"))
        };
        let path = il.path.clone();
        if let Some(e) = err {
            self.log = Some((false, format!("{path} {e}")));
            cx.notify();
            return false;
        }
        il.raw = bytes;
        il.editor.update(cx, |e, _| e.dirty = false);
        self.log = Some((true, format!("{path} を保存しました")));
        self.saved.insert((rk, path));
        self.diff_cache.clear();
        self.refresh_inline(cx);
        self.reload(cx, false);
        cx.notify();
        true
    }

    /// 書きかけの直接編集を捨てて、ディスクの中身に戻す。
    pub fn cancel_inline(&mut self, cx: &mut Context<Self>) {
        let Some(il) = self.inline.take() else { return };
        self.diff_cache.clear();
        let staged = self.sel_file.as_ref().is_some_and(|(_, s)| *s);
        self.show_file_diff(il.path, staged, cx);
    }

    /// 差分を読み直す。中身が同じなら、カーソル・スクロール・取り消しの履歴を残す。
    fn refresh_inline(&mut self, cx: &mut Context<Self>) {
        let (Some(repo), Some(il)) = (self.repo(), &self.inline) else { return };
        let path = il.path.clone();
        let (untracked, no_commits) = self.diff_mode(&path);
        let ws = self.ignore_ws;
        self.inline_gen += 1;
        let generation = self.inline_gen;
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let (p, r) = (path.clone(), repo.clone());
            let (lines, loaded) = cx
                .background_spawn(async move { (load_file_diff(&r, &p, untracked, no_commits, ws), load_text(&r.join(&p))) })
                .await;
            this.update(cx, |this, cx| {
                // 読んでいる間に続きを打ったら、次の保存のときに新しくする
                if this.inline_gen != generation || this.inline_dirty(cx) {
                    return;
                }
                let Some(il) = this.inline.as_mut().filter(|il| il.abs == repo.join(&path)) else { return };
                let old = il.editor.clone();
                let same = loaded.as_ref().filter(|l| l.text == old.read(cx).text());
                let rows = same.and_then(|l| inline::build(&lines, &l.text.split('\n').collect::<Vec<_>>()));
                if let (Some(rows), Some(l)) = (rows, loaded.as_ref()) {
                    il.raw = l.raw.clone();
                    old.update(cx, |e, cx| e.set_rows(rows, cx));
                    this.diff = lines;
                    this.diff_rev += 1;
                } else {
                    this.set_diff(lines);
                    this.make_inline(&repo, &path, loaded, cx);
                    if let Some(il) = &this.inline {
                        il.editor.update(cx, |e, cx| e.keep_scroll(old.read(cx)));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// コミットの詳細を読み込む間の仮の中身。一覧にある題名と作者だけ入れる。
    pub fn placeholder_detail(&self) -> Option<CommitDetail> {
        let h = self.sel_commit.as_deref()?;
        let c = self.data.as_ref()?.commits.iter().find(|c| c.hash == h)?;
        Some(CommitDetail { hash: c.hash.clone(), author: c.author.clone(), email: c.email.clone(), message: c.subject.clone(), ..Default::default() })
    }

    pub fn set_diff(&mut self, lines: Vec<DiffLine>) {
        self.diff = lines;
        self.inline = None;
        self.diff_loading = false;
        self.diff_rev += 1;
    }

    fn cache_commit(&mut self, hash: String, v: (CommitDetail, Vec<DiffLine>)) {
        if self.commit_cache.insert(hash.clone(), v).is_none() {
            self.commit_cache_order.push_back(hash);
            while self.commit_cache_order.len() > 48 {
                if let Some(old) = self.commit_cache_order.pop_front() {
                    self.commit_cache.remove(&old);
                }
            }
        }
    }

    /// 履歴で、今のコミットの前後を、裏で先に読んでおく（次に選んだとき すぐ出る）。
    fn prefetch_neighbors(&mut self, hash: &str, cx: &mut Context<Self>) {
        let Some(repo) = self.repo() else { return };
        let Some(d) = &self.data else { return };
        let Some(pos) = self.filtered.iter().position(|&i| d.commits.get(i).is_some_and(|c| c.hash == hash)) else { return };
        let mut want = Vec::new();
        for k in [pos + 1, pos.wrapping_sub(1), pos + 2] {
            if let Some(c) = self.filtered.get(k).and_then(|&i| d.commits.get(i)) {
                if !self.commit_cache.contains_key(&c.hash) {
                    want.push(c.hash.clone());
                }
            }
        }
        if want.is_empty() || self.ignore_ws {
            return;
        }
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            for h in want {
                let r = repo.clone();
                let hh = h.clone();
                let v = cx.background_spawn(async move { parse::load_commit_bundle(&r, &hh, false) }).await;
                let Some(v) = v else { continue };
                let alive = this
                    .update(cx, |this, _| {
                        if this.repo().as_deref() == Some(repo.as_path()) {
                            this.cache_commit(h, v);
                        }
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn show_commit(&mut self, hash: String, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        let Some(repo) = self.repo() else { return };
        self.sel_commit = Some(hash.clone());
        self.sel_cfile = None;
        // 前に読んだものがあれば、すぐ出す
        if !self.ignore_ws {
            if let Some((d, lines)) = self.commit_cache.get(&hash).cloned() {
                self.sel_cfile = d.files.first().map(|f| f.path.clone());
                self.diff_title = self.sel_cfile.clone().unwrap_or_default();
                self.detail = Some(d);
                self.set_diff(lines);
                self.diff_scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
                self.prefetch_neighbors(&hash, cx);
                cx.notify();
                return;
            }
        }
        cx.notify();
        let ws = self.ignore_ws;
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let h = hash.clone();
            // 情報と、最初のファイルの差分を、1 回で読む（途中で画面を行き来しない）
            let v = cx.background_spawn(async move { parse::load_commit_bundle(&repo, &h, ws) }).await;
            this.update(cx, |this, cx| {
                if this.sel_commit.as_deref() == Some(hash.as_str()) {
                    match v {
                        Some((d, lines)) => {
                            this.sel_cfile = d.files.first().map(|f| f.path.clone());
                            this.diff_title = this.sel_cfile.clone().unwrap_or_default();
                            this.detail = Some(d.clone());
                            this.set_diff(lines.clone());
                            this.diff_scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
                            if !ws {
                                this.cache_commit(hash.clone(), (d, lines));
                            }
                            this.prefetch_neighbors(&hash, cx);
                        }
                        None => {
                            this.detail = None;
                            this.set_diff(Vec::new());
                        }
                    }
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// 直前のコミットを取り消す（変更はステージに戻る）。Push 前のときだけ。
    /// 今の HEAD のコミット（Undo の戻り先）
    pub fn head_hash(&self) -> Option<String> {
        let r = run_git(&self.repo()?, &["rev-parse", "HEAD"]);
        r.ok().then(|| r.out.trim().to_string())
    }

    /// 直前の操作を元に戻す。
    pub fn do_undo(&mut self, cx: &mut Context<Self>) {
        if let Some((label, cmds)) = self.undo.take() {
            self.pending_undo = None;
            self.run_ops(&format!("元に戻す: {label}"), cmds, cx);
        }
    }

    pub fn undo_commit(&mut self, cx: &mut Context<Self>) {
        let t = self.last_commit.take().unwrap_or_default();
        self.msg.update(cx, |m, cx| {
            m.set_text(&t, cx);
        });
        self.run_ops("コミットを取り消し", vec![g(&["reset", "--soft", "HEAD~1"])], cx);
    }

    pub fn do_ctx(&mut self, a: CtxAct, cx: &mut Context<Self>) {
        self.ctx = None;
        match a {
            CtxAct::CopyText(t) => cx.write_to_clipboard(gpui::ClipboardItem::new_string(t)),
            CtxAct::DiscardFile(p) => self.discard(&p, cx),
            CtxAct::IgnoreFile(p) => self.ignore(&p, cx),
            CtxAct::EditFile(p) => self.start_edit(p, cx),
            CtxAct::BranchAt(h) => self.open_prompt("ブランチを作成", "新しいブランチの名前", PromptKind::BranchAt(h), "", cx),
            CtxAct::TagAt(h) => self.open_prompt("タグを作成", "タグの名前", PromptKind::TagAt(h), "", cx),
            CtxAct::CherryPick(h) => self.cherry_pick(&h, cx),
            CtxAct::Revert(h) => self.revert(&h, cx),
            CtxAct::StageFile(p) => self.stage(&p, cx),
            CtxAct::UnstageFile(p) => self.unstage(&p, cx),
            CtxAct::Reveal(p) => {
                if let Some(repo) = self.repo() {
                    let full = repo.join(p.trim_end_matches('/')).to_string_lossy().replace('/', "\\");
                    let _ = std::process::Command::new("explorer").arg(format!("/select,{full}")).spawn();
                }
            }
            CtxAct::Switch(n) => self.switch(&n, cx),
            CtxAct::Merge(n) => self.merge(&n, cx),
            CtxAct::Rebase(n) => self.rebase_onto(&n, cx),
            CtxAct::DeleteBranch(n) => self.delete_branch(&n, cx),
            CtxAct::RenameBranch(n) => self.open_prompt("ブランチの名前を変える", "新しい名前", PromptKind::RenameBranch(n.clone()), &n, cx),
            CtxAct::PushBranch(n) => {
                let remote = self.remote_name();
                self.run_ops("ブランチをプッシュ", vec![g(&["push", "-u", &remote, &n])], cx)
            }
            CtxAct::SwitchRemote(n) => self.switch_remote(&n, cx),
            CtxAct::DeleteRemote(n) => self.delete_remote_branch(&n, cx),
            CtxAct::ResetSoft(h) => {
                let before = self.head_hash();
                let body = format!("今のブランチを {} まで戻します。それより後のコミットは外れますが、変更はステージに残ります。", &h[..h.len().min(8)]);
                let mut a = act("ここまで戻す", vec![g(&["reset", "--soft", &h])]);
                if let Some(b) = before {
                    a = a.with_undo("ここまで戻す", vec![g(&["reset", "--soft", &b])]);
                }
                self.confirm("ここまで戻す（変更は残す）", &body, a, cx);
            }
            CtxAct::ResetHard(h) => {
                let before = self.head_hash();
                let body = format!("今のブランチを {} まで戻して、それ以降のコミットと手元の変更を捨てます。「元に戻す」で、コミットは戻せますが、手元の未コミットの変更は戻せません。", &h[..h.len().min(8)]);
                let mut a = act("ここまで戻す（変更も捨てる）", vec![g(&["reset", "--hard", &h])]);
                if let Some(b) = before {
                    a = a.with_undo("ここまで戻す", vec![g(&["reset", "--hard", &b])]);
                }
                self.confirm("ここまで戻す（変更も捨てる）", &body, a, cx);
            }
            CtxAct::Checkout(h) => self.run_ops("コミットをチェックアウト", vec![g(&["checkout", "--detach", &h])], cx),
        }
        cx.notify();
    }

    pub fn show_commit_file(&mut self, path: String, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        let (Some(repo), Some(d)) = (self.repo(), self.detail.clone()) else { return };
        self.sel_cfile = Some(path.clone());
        let ws = self.ignore_ws;
        self.diff_title = path.clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let lines = cx.background_spawn(async move { parse::load_commit_file_diff(&repo, &d, &path, ws) }).await;
            this.update(cx, |this, cx| {
                this.set_diff(lines);
                this.diff_scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn toggle_ws(&mut self, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        self.ignore_ws = !self.ignore_ws;
        if matches!(self.right, Right::Diff) {
            if let Some((p, s)) = self.sel_file.clone() {
                self.show_file_diff(p, s, cx);
            } else if self.detail.is_some() && !self.diff_title.is_empty() {
                let t = self.diff_title.clone();
                self.show_commit_file(t, cx);
            }
        }
        cx.notify();
    }

    /// 変更ファイルの行のクリック。Shift で範囲、Ctrl で 1 件ずつ足し引き、何も押さなければ 1 件だけ。
    /// `order` は、画面に出ている順のパス（範囲の計算に使う）。
    pub fn click_file(&mut self, path: String, order: &[String], mods: gpui::Modifiers, cx: &mut Context<Self>) {
        if mods.shift {
            let anchor = self.sel_anchor.clone().or_else(|| self.sel_file.as_ref().map(|(p, _)| p.clone())).unwrap_or_else(|| path.clone());
            let a = order.iter().position(|p| *p == anchor);
            let b = order.iter().position(|p| *p == path);
            if let (Some(a), Some(b)) = (a, b) {
                let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                // Ctrl も押していれば、いまの選択に範囲を足す
                let mut v = if mods.control { std::mem::take(&mut self.sel_files) } else { Vec::new() };
                for p in &order[lo..=hi] {
                    if !v.contains(p) {
                        v.push(p.clone());
                    }
                }
                self.sel_files = v;
            } else {
                self.sel_files = vec![path.clone()];
                self.sel_anchor = Some(path.clone());
            }
        } else if mods.control || mods.platform {
            if let Some(i) = self.sel_files.iter().position(|p| *p == path) {
                self.sel_files.remove(i);
            } else {
                if self.sel_files.is_empty() {
                    if let Some((p, _)) = &self.sel_file {
                        self.sel_files.push(p.clone());
                    }
                }
                self.sel_files.push(path.clone());
            }
            self.sel_anchor = Some(path.clone());
        } else {
            self.sel_files = vec![path.clone()];
            self.sel_anchor = Some(path.clone());
        }
        self.show_file_diff(path, false, cx);
    }

    /// 複数のファイルをまとめてステージ（`stage` が true）か、ステージ解除する。
    pub fn stage_files(&mut self, paths: Vec<String>, stage: bool, cx: &mut Context<Self>) {
        if paths.is_empty() {
            return;
        }
        let no_commits = self.data.as_ref().is_some_and(|d| d.status.no_commits);
        let mut cmd: Vec<String> = if stage {
            g(&["add", "--"])
        } else if no_commits {
            g(&["rm", "--cached", "-q", "--"])
        } else {
            g(&["restore", "--staged", "--"])
        };
        cmd.extend(paths);
        self.run_ops(if stage { "ステージ" } else { "ステージ解除" }, vec![cmd], cx);
    }

    /// チェックボックス: ステージ済みなら解除し、そうでなければステージする。
    pub fn toggle_file(&mut self, path: &str, cx: &mut Context<Self>) {
        let staged_only = self.data.as_ref().is_some_and(|d| d.status.files.iter().any(|f| f.path == path && f.staged() && !f.unstaged() && !f.untracked()));
        if staged_only {
            self.unstage(path, cx)
        } else {
            self.stage(path, cx)
        }
    }

    pub fn toggle_all(&mut self, cx: &mut Context<Self>) {
        let all = self.data.as_ref().is_some_and(|d| !d.status.files.is_empty() && d.status.files.iter().filter(|f| !f.conflicted).all(|f| f.staged() && !f.unstaged() && !f.untracked()));
        if all {
            let no_commits = self.data.as_ref().is_some_and(|d| d.status.no_commits);
            let rk = self.repo_key();
            let paths: Vec<String> = self.data.as_ref().map(|d| d.status.files.iter().map(|f| f.path.clone()).collect()).unwrap_or_default();
            self.seen.extend(paths.into_iter().map(|p| (rk.clone(), p)));
            let c = if no_commits { g(&["rm", "--cached", "-r", "-q", "."]) } else { g(&["reset", "-q"]) };
            self.run_ops("すべてステージ解除", vec![c], cx);
        } else {
            self.stage_all(cx);
        }
    }

    pub fn show_stash(&mut self, reference: String, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        let Some(repo) = self.repo() else { return };
        self.diff_title = reference.clone();
        self.right = Right::Diff;
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let lines = cx
                .background_spawn(async move {
                    let r = run_git(&repo, &["stash", "show", "-p", "--include-untracked", "--no-ext-diff", &reference]);
                    parse_diff(&r.out, 5000)
                })
                .await;
            this.update(cx, |this, cx| {
                this.set_diff(lines);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    // ------------------------------------------------------------ 操作

    /// git の命令を順に実行する。最初に失敗した所で止まり、終わったら読み直す。
    pub fn run_ops(&mut self, label: &str, cmds: Vec<Vec<String>>, cx: &mut Context<Self>) {
        self.run_ops_then(label, cmds, cx, |_, _, _| {});
    }

    pub fn run_ops_then(
        &mut self,
        label: &str,
        cmds: Vec<Vec<String>>,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut KGit, &Result<String, String>, &mut Context<KGit>) + 'static,
    ) {
        let Some(repo) = self.repo() else { return };
        if self.busy.is_some() || !self.flush_inline(cx) {
            return;
        }
        self.busy = Some(label.to_string());
        let label = label.to_string();
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let result = cx
                .background_spawn(async move {
                    let mut last = String::new();
                    for c in cmds {
                        let a: Vec<&str> = c.iter().map(String::as_str).collect();
                        let r = run_git(&repo, &a);
                        if !r.ok() {
                            let e = if r.err.trim().is_empty() { r.out } else { format!("{}\n{}", r.err.trim(), r.out.trim()) };
                            return Err(e.trim().to_string());
                        }
                        last = format!("{}{}", r.out.trim(), r.err.trim());
                    }
                    Ok(last)
                })
                .await;
            this.update(cx, |this, cx| {
                this.busy = None;
                this.undo = if result.is_ok() { this.pending_undo.take() } else { this.pending_undo = None; this.undo.take() };
                this.log = Some(match &result {
                    Ok(o) => (true, if o.is_empty() { format!("{label}: 完了") } else { format!("{label}: {}", first_lines(o, 3)) }),
                    Err(e) => (false, format!("{label}に失敗: {}", first_lines(e, 6))),
                });
                // 競合などで止まったときは、競合の解決画面を開く
                this.open_conflict_after = result.is_err();
                this.reload(cx, true);
                if let Some((p, s)) = this.sel_file.clone() {
                    if matches!(this.right, Right::Diff) {
                        this.show_file_diff(p, s, cx);
                    }
                }
                then(this, &result, cx);
            })
            .ok();
        })
        .detach();
    }

    pub fn run_act(&mut self, a: Act, cx: &mut Context<Self>) {
        self.dialog = None;
        if !a.cmds.is_empty() {
            if self.busy.is_none() {
                self.pending_undo = a.undo;
            }
            self.run_ops(&a.label, a.cmds, cx);
        }
        cx.notify();
    }

    pub fn confirm(&mut self, title: &str, body: &str, ok: Act, cx: &mut Context<Self>) {
        self.dialog = Some(Dialog::Confirm { title: title.into(), body: body.into(), buttons: vec![(ok.label.clone(), ok)] });
        cx.notify();
    }

    fn repo_key(&self) -> String {
        self.repo().map(|p| p.to_string_lossy().to_string()).unwrap_or_default()
    }

    pub fn stage(&mut self, path: &str, cx: &mut Context<Self>) {
        let k = (self.repo_key(), path.to_string());
        self.seen.remove(&k);
        self.run_ops("ステージ", vec![g(&["add", "--", path])], cx);
    }

    pub fn unstage(&mut self, path: &str, cx: &mut Context<Self>) {
        // 自分で外したファイルは、自動でステージし直さない
        let k = (self.repo_key(), path.to_string());
        self.seen.insert(k);
        let no_commits = self.data.as_ref().is_some_and(|d| d.status.no_commits);
        let cmd = if no_commits { g(&["rm", "--cached", "-q", "--", path]) } else { g(&["restore", "--staged", "--", path]) };
        self.run_ops("ステージ解除", vec![cmd], cx);
    }

    pub fn stage_all(&mut self, cx: &mut Context<Self>) {
        let rk = self.repo_key();
        self.seen.retain(|(r, _)| *r != rk);
        self.run_ops("すべてステージ", vec![g(&["add", "-A"])], cx);
    }

    pub fn discard(&mut self, path: &str, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        let untracked = self.data.as_ref().is_some_and(|d| d.status.files.iter().any(|f| f.path == path && f.untracked()));
        let cmd = if untracked { g(&["clean", "-f", "-d", "--", path]) } else { g(&["restore", "--source=HEAD", "--staged", "--worktree", "--", path]) };
        let mut a = act("破棄", vec![cmd]);
        let mut body = format!("「{path}」の変更を捨てて、直前のコミットの状態に戻します。");
        // 追跡中のファイルは、変更を差分として控えておき、「元に戻す」で当て直せるようにする
        if !untracked {
            if let Some(repo) = self.repo() {
                let r = run_git(&repo, &["diff", "HEAD", "--binary", "--no-ext-diff", "--", path]);
                let gd = self.data.as_ref().map(|d| d.git_dir.clone()).unwrap_or_default();
                if r.ok() && !r.out.is_empty() && !gd.is_empty() {
                    let f = std::path::Path::new(&gd).join("kgit-undo-discard.patch");
                    if std::fs::write(&f, r.out.as_bytes()).is_ok() {
                        a = a.with_undo(&format!("「{path}」の破棄"), vec![g(&["apply", "--index", &f.to_string_lossy()])]);
                        body += "破棄のあとに出る「元に戻す」で、当て直せます。";
                    }
                }
            }
        } else {
            body += "追跡していないファイルなので、元に戻せません。";
        }
        self.confirm("変更を破棄", &body, a, cx);
    }

    pub fn ignore(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(repo) = self.repo() else { return };
        let f = repo.join(".gitignore");
        let mut s = std::fs::read_to_string(&f).unwrap_or_default();
        if !s.is_empty() && !s.ends_with('\n') {
            s.push('\n');
        }
        s += &format!("/{}\n", path.trim_end_matches('/'));
        let ok = std::fs::write(&f, s).is_ok();
        self.log = Some((ok, if ok { format!("{path} を .gitignore に追加しました") } else { ".gitignore を書けませんでした".into() }));
        self.reload(cx, true);
    }

    pub fn commit(&mut self, push: bool, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        let title = self.msg.read(cx).text().trim().to_string();
        let body = self.desc.read(cx).text().trim().to_string();
        // タイトルが空のままなら、「Commit」というタイトルで コミットする（amend のときは、前のメッセージをそのまま使う）
        let title = if title.is_empty() && !self.amend { "Commit".to_string() } else { title };
        let m = if body.is_empty() { title } else if title.is_empty() { body } else { format!("{title}\n\n{body}") };
        let st = self.data.as_ref().map(|d| d.status.clone());
        let has_staged = st.as_ref().is_some_and(|s| s.files.iter().any(|f| f.staged()));
        let mut cmds: Vec<Vec<String>> = Vec::new();
        if !has_staged && self.settings.stage_all_if_empty && !self.amend {
            // ステージが空なら、すべての変更を入れる
            cmds.push(g(&["add", "-A"]));
        }
        // 直接編集で保存したばかりのファイルは、自動のステージを待たずに、今の中身を入れる（自分で外したファイルは入れない）
        if self.busy.is_none() {
            let rk = self.repo_key();
            let files = st.as_ref().map(|s| s.files.as_slice()).unwrap_or_default();
            let mut add: Vec<String> = Vec::new();
            for (r, p) in &self.saved {
                let known = files.iter().any(|f| f.path == *p && !f.conflicted);
                if *r == rk && known && !self.seen.contains(&(r.clone(), p.clone())) && self.repo().is_some_and(|d| d.join(p).exists()) {
                    add.push(p.clone());
                }
            }
            if !add.is_empty() {
                let mut a = g(&["add", "--"]);
                a.extend(add);
                cmds.push(a);
            }
            self.saved.retain(|(r, _)| *r != rk);
        }
        let mut c = g(&["commit"]);
        if self.amend {
            c.push("--amend".into());
            if m.is_empty() {
                c.push("--no-edit".into());
            }
        }
        if !m.is_empty() {
            c.push("-m".into());
            c.push(m);
        }
        cmds.push(c);
        if push {
            cmds.push(self.push_cmd());
            if self.amend {
                // 修正したコミットは、Push 済みなら履歴が変わるので、安全な強制 Push にする
                if let Some(l) = cmds.last_mut() {
                    l.insert(1, "--force-with-lease".into());
                }
            }
        }
        let label = if push { "コミットして Push" } else { "コミット" };
        let was_push = push;
        self.run_ops_then(label, cmds, cx, move |this, r, cx| match r {
            Ok(_) => {
                this.last_commit = Some(this.msg.read(cx).text().trim().to_string());
                this.msg.update(cx, |t, cx| t.clear(cx));
                this.desc.update(cx, |e, cx| e.set_text("", cx));
                this.amend = false;
            }
            Err(e) => {
                if was_push {
                    this.offer_integrate(e, cx);
                }
            }
        });
    }

    pub fn push_cmd(&self) -> Vec<String> {
        match &self.data {
            // 追跡先がまだ無いブランチは、origin に作って追跡させる
            Some(d) if (d.status.upstream.is_empty() || d.status.gone) && !d.status.detached => g(&["push", "-u", &self.remote_name(), &d.status.branch]),
            _ => g(&["push"]),
        }
    }

    /// 公開・取得に使うリモートの名前（origin があれば origin）。
    pub fn remote_name(&self) -> String {
        match &self.data {
            Some(d) if d.remotes.iter().any(|r| r == "origin") => "origin".into(),
            Some(d) if !d.remotes.is_empty() => d.remotes[0].clone(),
            _ => "origin".into(),
        }
    }

    /// 今のブランチが、まだリモートにないか（公開できる状態か）。
    pub fn can_publish_branch(&self) -> bool {
        self.data.as_ref().is_some_and(|d| {
            let s = &d.status;
            (s.upstream.is_empty() || s.gone) && !s.detached && !s.no_commits && !d.remotes.is_empty()
        })
    }

    /// 公開する。リモートがなければ URL を聞いて登録し、あれば今のブランチを送る。
    pub fn publish(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &self.data else { return };
        if d.status.no_commits && d.remotes.is_empty() {
            // 最初のコミットから、まとめて作る
            if let Some(p) = self.repo() {
                self.plan_publish(p, cx);
            }
        } else if d.status.no_commits {
            self.dialog = Some(Dialog::Info { title: "公開できません".into(), body: "まだコミットがありません。最初のコミットを作ってから公開してください。".into() });
        } else if d.status.detached {
            self.dialog = Some(Dialog::Info { title: "公開できません".into(), body: "ブランチの上にいません（HEAD が分離しています）。ブランチを作るか切り替えてから公開してください。".into() });
        } else if d.remotes.is_empty() || !self.remote_url_ok() {
            // URL ではない文字（リポジトリ名だけ など）で登録されたリモートは、壊れているので外す
            if !d.remotes.is_empty() {
                if let Some(repo) = self.repo() {
                    for r in d.remotes.clone() {
                        run_git(&repo, &["remote", "remove", &r]);
                    }
                }
                if let Some(d) = &mut self.data {
                    d.remotes.clear();
                    d.status.upstream.clear();
                }
            }
            self.open_publish(cx);
        } else {
            let c = self.push_cmd();
            self.run_ops("ブランチを公開", vec![c], cx);
        }
        cx.notify();
    }

    /// 登録してあるリモートの URL が、URL（またはあるフォルダー）として読めるか。
    fn remote_url_ok(&self) -> bool {
        let Some(repo) = self.repo() else { return true };
        let name = self.remote_name();
        let u = run_git(&repo, &["remote", "get-url", &name]).out.trim().to_string();
        u.contains("://") || u.contains('@') || Path::new(&u).exists()
    }

    pub fn open_publish(&mut self, cx: &mut Context<Self>) {
        let init = self.repo().map(|p| publish::repo_name(&p)).unwrap_or_default();
        self.show_publish(&init, None, cx);
    }

    /// GitHub にサインインする（ブラウザーでコードを入れてもらう）。
    pub fn gh_sign_in(&mut self, cx: &mut Context<Self>) {
        self.gh_session += 1;
        let session = self.gh_session;
        self.dialog = Some(Dialog::GitHubSignIn { user_code: String::new(), uri: String::new(), status: "GitHub に接続しています…".into() });
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let id = kgit_core::github::DEFAULT_CLIENT_ID.to_string();
            let id2 = id.clone();
            let dc = cx.background_spawn(async move { kgit_core::github::start_device(&id2) }).await;
            let dc = match dc {
                Ok(d) => d,
                Err(e) => {
                    this.update(cx, |this, cx| {
                        this.dialog = Some(Dialog::Info { title: "サインインを始められません".into(), body: e });
                        cx.notify();
                    })
                    .ok();
                    return;
                }
            };
            let (code, uri) = (dc.user_code.clone(), dc.verify_uri.clone());
            this.update(cx, |this, cx| {
                this.dialog = Some(Dialog::GitHubSignIn { user_code: code.clone(), uri: uri.clone(), status: "ブラウザーで承認すると、自動で進みます".into() });
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(code));
                crate::toast::open_url(&uri);
                cx.notify();
            })
            .ok();
            let mut wait = dc.interval.max(3);
            let deadline = Instant::now() + Duration::from_secs(dc.expires);
            loop {
                let (alive, ..) = match this.update(cx, |this, _| (this.gh_session == session && matches!(this.dialog, Some(Dialog::GitHubSignIn { .. })),)) {
                    Ok(v) => v,
                    Err(_) => return,
                };
                if !alive || Instant::now() > deadline {
                    return;
                }
                let (id3, dcode) = (id.clone(), dc.device_code.clone());
                let w = wait;
                let r = cx
                    .background_spawn(async move {
                        std::thread::sleep(Duration::from_secs(w));
                        kgit_core::github::poll_token(&id3, &dcode)
                    })
                    .await;
                match r {
                    kgit_core::github::Poll::Pending => {}
                    kgit_core::github::Poll::SlowDown => wait += 5,
                    kgit_core::github::Poll::Failed(e) => {
                        this.update(cx, |this, cx| {
                            this.dialog = Some(Dialog::Info { title: "サインインできませんでした".into(), body: e });
                            cx.notify();
                        })
                        .ok();
                        return;
                    }
                    kgit_core::github::Poll::Token(t) => {
                        let t2 = t.clone();
                        let user = cx.background_spawn(async move { kgit_core::github::get_user(&t2) }).await;
                        this.update(cx, |this, cx| {
                            match user {
                                Ok(login) => {
                                    kgit_core::github::save_token(&login, &t);
                                    this.gh = Some((login.clone(), t));
                                    this.log = Some((true, format!("GitHub に {login} としてサインインしました")));
                                    this.dialog = None;
                                    if std::mem::take(&mut this.publish_after_login) {
                                        match this.publish_folder.take() {
                                            Some((p, inside)) => this.open_publish_folder(p, inside, cx),
                                            None => this.open_publish(cx),
                                        }
                                    }
                                }
                                Err(e) => this.dialog = Some(Dialog::Info { title: "サインインできませんでした".into(), body: e }),
                            }
                            cx.notify();
                        })
                        .ok();
                        return;
                    }
                }
            }
        })
        .detach();
    }

    /// GitHub にリポジトリを作って、今のブランチを送る。フォルダーを選んでいれば、リポジトリにするところから始める。
    /// `push` が false なら、手元で Git の管理を始めるところまで。
    pub fn do_publish(&mut self, push: bool, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        let gh = self.gh.clone();
        let current = self.repo();
        let Some(Dialog::Publish { name, private, folder, error }) = &mut self.dialog else { return };
        let name = name.read(cx).text().trim().to_string();
        let private = *private;
        if push {
            if gh.is_none() {
                return;
            }
            if let Some(e) = publish::name_error(&name) {
                *error = Some(e.into());
                cx.notify();
                return;
            }
        }
        let make = folder.is_some();
        let Some(path) = folder.as_ref().map(|f| f.path.clone()).or(current) else { return };
        let inside = folder.as_ref().and_then(|f| f.inside.clone());
        self.dialog = None;
        self.busy = Some(if push { "GitHub に公開" } else { "Git の管理を始める準備" }.into());
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let (p, n) = (path.clone(), name.clone());
            let r: Result<Option<String>, PubFail> = cx
                .background_spawn(async move {
                    if make {
                        publish::init_and_commit(&p, gh.as_ref().map(|g| g.0.as_str())).map_err(PubFail::Init)?;
                    }
                    let (true, Some((_, token))) = (push, &gh) else { return Ok(None) };
                    let c = kgit_core::github::create_repo(token, &n, private).map_err(PubFail::Create)?;
                    publish::connect_and_push(&p, &c.clone_url, Some(token)).map_err(PubFail::Push)?;
                    Ok(Some(c.html_url))
                })
                .await;
            this.update(cx, |this, cx| {
                this.busy = None;
                if make && !matches!(r, Err(PubFail::Init(_))) {
                    // もうリポジトリになったので、一覧に足して開く
                    this.add_repo_path(path.clone());
                    this.select_repo(this.cur.unwrap_or(0), cx);
                } else if !make && this.repo().as_ref() == Some(&path) {
                    this.reload(cx, true);
                }
                let mut retry = None;
                match r {
                    Ok(Some(url)) => {
                        this.log = Some((true, format!("公開しました: {url}")));
                        this.dialog = Some(Dialog::Published { url });
                    }
                    Ok(None) => this.log = Some((true, "Git の管理を始めました。最初のコミットも作ってあります".into())),
                    Err(PubFail::Init(e)) => {
                        this.open_publish_folder(path, inside, cx);
                        retry = Some(e);
                    }
                    // 名前がもう使われているときなど。名前を直して、もう一度できるようにする
                    Err(PubFail::Create(e)) => {
                        if e == kgit_core::github::EXPIRED {
                            this.gh = None; // ダイアログに「サインイン」のボタンを出す
                        }
                        if this.repo().as_ref().is_some_and(|r| publish::repo_name(r) == publish::repo_name(&path)) {
                            this.open_publish(cx);
                            retry = Some(e);
                        } else {
                            this.dialog = Some(Dialog::Info { title: "リポジトリを作れませんでした".into(), body: e });
                        }
                    }
                    Err(PubFail::Push(e)) => {
                        this.dialog = Some(Dialog::Info {
                            title: "GitHub に送れませんでした".into(),
                            body: format!("リポジトリは作れましたが、中身を送るところで止まりました。上の「ブランチを公開」から、もう一度送れます。\n\n{}", first_lines(&e, 6)),
                        });
                    }
                }
                if let (Some(e), Some(Dialog::Publish { error, private: p, name: input, .. })) = (retry, &mut this.dialog) {
                    *error = Some(e);
                    *p = private;
                    if !name.is_empty() {
                        input.update(cx, |t, cx| t.set_text(&name, cx));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn pull_cmd(&self) -> Vec<String> {
        match self.settings.pull_mode {
            1 => g(&["pull", "--rebase"]),
            2 => g(&["pull", "--no-rebase", "--no-edit"]),
            _ => g(&["pull", "--ff-only"]),
        }
    }

    pub fn fetch(&mut self, cx: &mut Context<Self>) {
        self.run_ops_then("Fetch", vec![g(&["fetch", "--all", "--prune"])], cx, |this, r, _| {
            if r.is_ok() {
                this.last_fetch = Some(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0));
            }
        });
    }

    /// ツールバーの主ボタン: 遅れていれば Pull、進んでいれば Push、そうでなければ Fetch。
    pub fn primary_sync(&mut self, cx: &mut Context<Self>) {
        let (ahead, behind, has_up) = self.data.as_ref().map(|d| (d.status.ahead, d.status.behind, !d.status.upstream.is_empty())).unwrap_or((0, 0, false));
        let no_remote = self.data.as_ref().is_some_and(|d| d.remotes.is_empty());
        if no_remote || self.can_publish_branch() {
            self.publish(cx)
        } else if behind > 0 && has_up {
            self.pull(cx)
        } else if ahead > 0 || (!has_up && self.data.as_ref().is_some_and(|d| !d.status.no_commits && !d.remotes.is_empty())) {
            self.push(cx)
        } else {
            self.fetch(cx)
        }
    }

    pub fn do_menu(&mut self, a: MenuAct, cx: &mut Context<Self>) {
        self.pop = None;
        match a {
            MenuAct::OpenFolder => self.pick_folder(cx),
            MenuAct::Clone => self.open_clone(cx),
            MenuAct::Settings => self.dialog = Some(Dialog::Settings),
            MenuAct::Quit => cx.quit(),
            MenuAct::Publish => self.publish(cx),
            MenuAct::PublishFolder => self.pick_publish_folder(cx),
            MenuAct::GhSignIn => self.gh_sign_in(cx),
            MenuAct::GhSignOut => {
                kgit_core::github::clear_token();
                self.gh = None;
                self.log = Some((true, "GitHub からサインアウトしました".into()));
            }
            MenuAct::Fetch => self.fetch(cx),
            MenuAct::Pull => self.pull(cx),
            MenuAct::Push => self.push(cx),
            MenuAct::Reload => self.reload(cx, true),
            MenuAct::Encoding => self.open_encoding(cx),
            MenuAct::NewBranch => self.open_prompt("ブランチを作成", "新しいブランチの名前", PromptKind::NewBranch, "", cx),
            MenuAct::Branches => self.dialog = Some(Dialog::Branches),
            MenuAct::NewTag => self.open_prompt("タグを作成", "タグの名前", PromptKind::NewTag, "", cx),
            MenuAct::StashNow => self.open_prompt("スタッシュ", "メモ（あとで見分けるための名前）", PromptKind::Stash, "作業中", cx),
            MenuAct::Stashes => self.dialog = Some(Dialog::Stashes),
            MenuAct::ShowChanges => {
                self.tab = Tab::Changes;
                self.right = Right::Diff;
            }
            MenuAct::ShowHistory => self.tab = Tab::History,
            MenuAct::FilterHistory => {
                self.tab = Tab::History;
                self.pending_focus = true;
            }
            MenuAct::ToggleTheme => {
                self.settings.theme = (self.settings.theme + 1) % 3;
                crate::theme::set_light(match self.settings.theme {
                    1 => true,
                    2 => false,
                    _ => crate::theme::system_is_light(),
                });
                self.save_settings();
            }
            MenuAct::Help(k) => {
                let (t, b, c) = crate::help::help(k);
                self.dialog = Some(Dialog::Info { title: t.into(), body: format!("{b}\n\n実行される命令: {c}") });
            }
        }
        cx.notify();
    }

    pub fn pull(&mut self, cx: &mut Context<Self>) {
        let c = self.pull_cmd();
        self.run_ops("Pull", vec![c], cx);
    }

    pub fn push(&mut self, cx: &mut Context<Self>) {
        let c = self.push_cmd();
        self.run_ops_then("Push", vec![c], cx, |this, r, cx| {
            if let Err(e) = r {
                this.offer_integrate(e, cx);
            }
        });
    }

    /// Push が「リモートのほうが新しい」で拒否されたら、取り込む方法を選んでもらう。
    pub fn offer_integrate(&mut self, err: &str, cx: &mut Context<Self>) {
        let rejected = err.contains("rejected") || err.contains("non-fast-forward") || err.contains("fetch first");
        if !rejected {
            return;
        }
        let push = self.push_cmd();
        self.dialog = Some(Dialog::Confirm {
            title: "Push が拒否されました".into(),
            body: "リモートに、手元にない新しいコミットがあります。取り込んでから Push しなおします。取り込み方を選んでください。競合したときは、1 ファイルずつ解決する画面が開きます。".into(),
            buttons: vec![
                ("リベースで取り込む".into(), act("リベースして Push", vec![g(&["pull", "--rebase"]), push.clone()])),
                ("マージで取り込む".into(), act("マージして Push", vec![g(&["pull", "--no-rebase", "--no-edit"]), push])),
            ],
        });
        cx.notify();
    }

    pub fn switch(&mut self, name: &str, cx: &mut Context<Self>) {
        let cur = self.data.as_ref().filter(|d| !d.status.detached).map(|d| d.status.branch.clone()).filter(|b| !b.is_empty());
        if let (Some(c), None) = (cur, &self.busy) {
            self.pending_undo = Some((format!("切り替え（{c} へ戻る）"), vec![g(&["switch", &c])]));
        }
        self.run_ops("ブランチを切り替え", vec![g(&["switch", name])], cx);
    }

    pub fn switch_remote(&mut self, remote_name: &str, cx: &mut Context<Self>) {
        let local = remote_name.split_once('/').map(|(_, b)| b).unwrap_or(remote_name);
        self.run_ops("リモートのブランチを取得", vec![g(&["switch", "-c", local, "--track", remote_name])], cx);
    }

    pub fn open_prompt(&mut self, title: &str, label: &str, kind: PromptKind, initial: &str, cx: &mut Context<Self>) {
        let init = initial.to_string();
        let input = cx.new(|cx| {
            let mut t = TextInput::new(cx, "");
            t.content = init.into();
            t.selected_range = t.content.len()..t.content.len();
            t
        });
        self.dialog = Some(Dialog::Prompt { title: title.into(), label: label.into(), input, kind });
        self.pending_focus = true;
        cx.notify();
    }

    pub fn submit_prompt(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Prompt { input, kind, .. }) = &self.dialog else { return };
        let v = input.read(cx).text().trim().to_string();
        if v.is_empty() {
            return;
        }
        let kind = kind.clone();
        self.dialog = None;
        match kind {
            PromptKind::NewBranch => self.run_ops("ブランチを作成", vec![g(&["switch", "-c", &v])], cx),
            PromptKind::RenameBranch(old) => {
                self.pending_undo = Some((format!("名前変更（{old}）"), vec![g(&["branch", "-m", &v, &old])]));
                self.run_ops("ブランチの名前を変える", vec![g(&["branch", "-m", &old, &v])], cx)
            }
            PromptKind::BranchAt(h) => self.run_ops("ブランチを作成", vec![g(&["switch", "-c", &v, &h])], cx),
            PromptKind::NewTag => self.run_ops("タグを作成", vec![g(&["tag", &v])], cx),
            PromptKind::TagAt(h) => self.run_ops("タグを作成", vec![g(&["tag", &v, &h])], cx),
            PromptKind::Publish => {
                let branch = self.data.as_ref().map(|d| d.status.branch.clone()).unwrap_or_default();
                self.run_ops("リポジトリを公開", vec![g(&["remote", "add", "origin", &v]), g(&["push", "-u", "origin", &branch])], cx)
            }
            PromptKind::Stash => self.run_ops("スタッシュ", vec![g(&["stash", "push", "-u", "-m", &v])], cx),
        }
        cx.notify();
    }

    pub fn delete_branch(&mut self, name: &str, cx: &mut Context<Self>) {
        let body = format!("ブランチ「{name}」を削除します。「削除」は、マージ済みのときだけ消します。まだマージしていない変更ごと消すには「強制削除」を選びます。どちらも、削除のあとに出る「元に戻す」で、ブランチを作り直せます。");
        let tip = self.repo().map(|r| run_git(&r, &["rev-parse", name])).filter(|r| r.ok()).map(|r| r.out.trim().to_string());
        let mk = |a: Act| match &tip {
            Some(h) => a.with_undo(&format!("ブランチ「{name}」の削除"), vec![g(&["branch", name, h])]),
            None => a,
        };
        self.dialog = Some(Dialog::Confirm {
            title: "ブランチを削除".into(),
            body,
            buttons: vec![
                ("削除".into(), mk(act("ブランチを削除", vec![g(&["branch", "-d", name])]))),
                ("強制削除".into(), mk(act("ブランチを強制削除", vec![g(&["branch", "-D", name])]))),
            ],
        });
        cx.notify();
    }

    pub fn delete_tag(&mut self, name: &str, cx: &mut Context<Self>) {
        let body = format!("タグ「{name}」を手元から削除します（リモートのタグは消しません）。");
        let tip = self.repo().map(|r| run_git(&r, &["rev-parse", &format!("{name}^{{}}")])).filter(|r| r.ok()).map(|r| r.out.trim().to_string());
        let mut a = act("タグを削除", vec![g(&["tag", "-d", name])]);
        if let Some(h) = tip {
            a = a.with_undo(&format!("タグ「{name}」の削除"), vec![g(&["tag", name, &h])]);
        }
        self.confirm("タグを削除", &body, a, cx);
    }

    pub fn delete_remote_branch(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some((remote, b)) = name.split_once('/') else { return };
        let body = format!("リモート「{remote}」のブランチ「{b}」を削除します。ほかの人にも影響します。");
        self.confirm("リモートのブランチを削除", &body, act("リモートのブランチを削除", vec![g(&["push", remote, "--delete", b])]), cx);
    }

    pub fn merge(&mut self, name: &str, cx: &mut Context<Self>) {
        let cur = self.data.as_ref().map(|d| d.status.branch.clone()).unwrap_or_default();
        let body = format!("「{name}」を、今のブランチ「{cur}」に取り込みます（マージ）。競合したときは、解決する画面が開きます。");
        let mut a = act("マージ", vec![g(&["merge", "--no-edit", name])]);
        if let Some(b) = self.head_hash() {
            a = a.with_undo("マージ", vec![g(&["reset", "--hard", &b])]);
        }
        self.confirm("マージ", &body, a, cx);
    }

    pub fn rebase_onto(&mut self, name: &str, cx: &mut Context<Self>) {
        let cur = self.data.as_ref().map(|d| d.status.branch.clone()).unwrap_or_default();
        let body = format!("今のブランチ「{cur}」のコミットを、「{name}」の先頭へ付け替えます（リベース）。履歴が書き換わります。Push 済みのブランチには使わないでください。");
        let mut a = act("リベース", vec![g(&["rebase", name])]);
        if let Some(b) = self.head_hash() {
            a = a.with_undo("リベース", vec![g(&["reset", "--hard", &b])]);
        }
        self.confirm("リベース", &body, a, cx);
    }

    pub fn push_tag(&mut self, name: &str, cx: &mut Context<Self>) {
        self.run_ops("タグを Push", vec![g(&["push", "origin", &format!("refs/tags/{name}")])], cx);
    }

    pub fn stash_apply(&mut self, r: &str, pop: bool, cx: &mut Context<Self>) {
        self.run_ops(if pop { "スタッシュを取り出し" } else { "スタッシュを適用" }, vec![g(&["stash", if pop { "pop" } else { "apply" }, r])], cx);
    }

    pub fn stash_drop(&mut self, r: &str, cx: &mut Context<Self>) {
        let body = format!("スタッシュ「{r}」を削除します。元に戻せません。");
        self.confirm("スタッシュを削除", &body, act("スタッシュを削除", vec![g(&["stash", "drop", r])]), cx);
    }

    pub fn cherry_pick(&mut self, h: &str, cx: &mut Context<Self>) {
        let body = format!("コミット {} を、今のブランチにコピーします（チェリーピック）。", &h[..h.len().min(8)]);
        let mut a = act("チェリーピック", vec![g(&["cherry-pick", h])]);
        if let Some(b) = self.head_hash() {
            a = a.with_undo("チェリーピック", vec![g(&["reset", "--hard", &b])]);
        }
        self.confirm("チェリーピック", &body, a, cx);
    }

    pub fn revert(&mut self, h: &str, cx: &mut Context<Self>) {
        let body = format!("コミット {} の変更を打ち消す、新しいコミットを作ります（リバート）。", &h[..h.len().min(8)]);
        let mut a = act("リバート", vec![g(&["revert", "--no-edit", h])]);
        if let Some(b) = self.head_hash() {
            a = a.with_undo("リバート", vec![g(&["reset", "--hard", &b])]);
        }
        self.confirm("リバート", &body, a, cx);
    }

    /// 作業の途中（リベース・マージ・チェリーピック・リバート）を続ける・中止する。
    pub fn continue_or_abort(&mut self, abort: bool, cx: &mut Context<Self>) {
        let Some(st) = self.data.as_ref().map(|d| d.status.clone()) else { return };
        let (name, cmd) = if st.rebasing {
            ("リベース", if abort { g(&["rebase", "--abort"]) } else { g(&["rebase", "--continue"]) })
        } else if st.merging {
            ("マージ", if abort { g(&["merge", "--abort"]) } else { g(&["commit", "--no-edit"]) })
        } else if st.picking {
            ("チェリーピック", if abort { g(&["cherry-pick", "--abort"]) } else { g(&["cherry-pick", "--continue"]) })
        } else {
            ("リバート", if abort { g(&["revert", "--abort"]) } else { g(&["revert", "--continue"]) })
        };
        let label = format!("{name}を{}", if abort { "中止" } else { "続ける" });
        if abort {
            let body = format!("{name}を中止して、始める前の状態に戻します。");
            self.confirm(&label, &body, act(&label, vec![cmd]), cx);
        } else {
            self.run_ops(&label, vec![cmd], cx);
        }
    }

    pub fn skip_rebase(&mut self, cx: &mut Context<Self>) {
        self.run_ops("このコミットを飛ばす", vec![g(&["rebase", "--skip"])], cx);
    }

    // ------------------------------------------------------------ クローン

    pub fn open_clone(&mut self, cx: &mut Context<Self>) {
        let url = cx.new(|cx| TextInput::new(cx, "https://github.com/ユーザー/リポジトリ.git"));
        let base = if self.settings.clone_dir.is_empty() {
            std::env::var("USERPROFILE").map(|u| format!(r"{u}\Documents\GitHub")).unwrap_or_default()
        } else {
            self.settings.clone_dir.clone()
        };
        let dir = cx.new(|cx| {
            let mut t = TextInput::new(cx, "置き場所");
            t.content = base.clone().into();
            t.selected_range = t.content.len()..t.content.len();
            t
        });
        self.dialog = Some(Dialog::Clone { url, dir });
        self.pending_focus = true;
        cx.notify();
    }

    pub fn do_clone(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Clone { url, dir }) = &self.dialog else { return };
        let url = url.read(cx).text().trim().to_string();
        let base = dir.read(cx).text().trim().to_string();
        if url.is_empty() || base.is_empty() {
            return;
        }
        let name = url.trim_end_matches('/').rsplit(['/', ':']).next().unwrap_or("repo").trim_end_matches(".git").to_string();
        let dest = Path::new(&base).join(&name);
        self.dialog = None;
        self.busy = Some("クローン".into());
        self.settings.clone_dir = base.clone();
        cx.notify();
        let d2 = dest.clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = cx
                .background_spawn(async move {
                    let _ = std::fs::create_dir_all(&base);
                    let r = run_git(Path::new(&base), &["clone", "--", &url, &d2.to_string_lossy()]);
                    if r.ok() { Ok(()) } else { Err(r.err.trim().to_string()) }
                })
                .await;
            this.update(cx, |this, cx| {
                this.busy = None;
                match r {
                    Ok(()) => {
                        this.log = Some((true, format!("クローンしました: {}", dest.display())));
                        this.add_repo_path(dest);
                        this.select_repo(this.cur.unwrap_or(0), cx);
                    }
                    Err(e) => {
                        this.log = Some((false, format!("クローンに失敗: {}", first_lines(&e, 5))));
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    // ------------------------------------------------------------ 直接編集

    pub fn start_edit(&mut self, path: String, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        let Some(repo) = self.repo() else { return };
        match load_text(&repo.join(&path)) {
            Some(l) => {
                let ed = cx.new(|cx| Editor::new(cx, &l.text));
                self.subscribe_editor(&ed, cx);
                self.inline = None;
                self.right = Right::Edit(EditState { path, editor: ed, crlf: l.crlf, bom: l.bom });
                self.pending_focus = true;
            }
            None => {
                self.log = Some((false, "UTF-8 のテキストファイル（2 MB まで）だけ編集できます".into()));
            }
        }
        cx.notify();
    }

    fn subscribe_editor(&mut self, ed: &Entity<Editor>, cx: &mut Context<Self>) {
        let s = cx.subscribe(ed, |this, _, ev: &EditorEvent, cx| match ev {
            EditorEvent::Save => this.save_editor(cx),
            EditorEvent::Blocked => {}
        });
        self.subs.push(s);
    }

    pub fn save_editor(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo() else { return };
        match &self.right {
            Right::Edit(st) => {
                let bytes = to_bytes(st.editor.read(cx).text(), st.crlf, st.bom);
                let path = st.path.clone();
                let ok = std::fs::write(repo.join(&path), bytes).is_ok();
                self.log = Some((ok, if ok { format!("{path} を保存しました") } else { "保存できませんでした".into() }));
                if ok {
                    if let Right::Edit(st) = &self.right {
                        st.editor.update(cx, |e, _| e.dirty = false);
                    }
                    self.reload(cx, false);
                }
            }
            Right::Conflict(_) => self.save_conflict(cx),
            Right::Diff => {}
        }
        cx.notify();
    }

    pub fn close_right(&mut self, cx: &mut Context<Self>) {
        self.right = Right::Diff;
        self.set_diff(Vec::new());
        self.sel_file = None;
        cx.notify();
    }

    // ------------------------------------------------------------ 競合の解決

    pub fn open_conflict(&mut self, path: String, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        let Some(repo) = self.repo() else { return };
        let rebasing = self.data.as_ref().is_some_and(|d| d.status.rebasing);
        let text = match std::fs::read(repo.join(&path)) {
            Ok(b) => match encoding::decode(&b) {
                Ok((_, t)) => t,
                Err(_) => String::from_utf8_lossy(&b).into_owned(),
            },
            Err(_) => String::new(),
        };
        let crlf = text.contains("\r\n");
        let mut segs = conflict::parse(&text.replace("\r\n", "\n"));
        if rebasing {
            // リベース中は、ours が取り込み先で、theirs が自分のコミット。画面では「手元」が自分のものになるよう入れ替える
            for s in &mut segs {
                if let Segment::Conflict { ours, theirs, ours_label, theirs_label, .. } = s {
                    std::mem::swap(ours, theirs);
                    std::mem::swap(ours_label, theirs_label);
                }
            }
        }
        let n = conflict::conflict_count(&segs);
        let results = (0..n)
            .map(|_| {
                cx.new(|cx| {
                    let mut e = Editor::plain(cx, "上のボタンで選ぶか ここに直接書いてください");
                    e.family = "Cascadia Mono".into();
                    e
                })
            })
            .collect();
        self.sel_file = Some((path.clone(), false));
        self.inline = None;
        self.right = Right::Conflict(ConflictState { path, segs, results, crlf, swapped: rebasing });
        cx.notify();
    }

    pub fn resolve_choice(&mut self, idx: usize, c: Choice, cx: &mut Context<Self>) {
        if let Right::Conflict(st) = &mut self.right {
            let mut n = 0;
            for s in &mut st.segs {
                if let Segment::Conflict { choice, .. } = s {
                    if n == idx {
                        *choice = c;
                    }
                    n += 1;
                }
            }
            Self::fill_result(st, idx, c, cx);
        }
        cx.notify();
    }

    /// 競合 idx の「結果」の欄を、選んだ方法で埋める。
    fn fill_result(st: &ConflictState, idx: usize, c: Choice, cx: &mut Context<Self>) {
        let mut n = 0;
        for s in &st.segs {
            if let Segment::Conflict { ours, theirs, ours_label, theirs_label, .. } = s {
                if n == idx {
                    let one = Segment::Conflict { ours: ours.clone(), theirs: theirs.clone(), ours_label: ours_label.clone(), theirs_label: theirs_label.clone(), choice: c };
                    let t = if c == Choice::Unresolved { String::new() } else { conflict::build(&[one]) };
                    if let Some(e) = st.results.get(idx) {
                        e.update(cx, |e, cx| e.set_text(&t, cx));
                    }
                }
                n += 1;
            }
        }
    }

    /// すべての競合を、同じ方法で解決する（画面下の「すべて手元」「すべて相手」）。
    pub fn resolve_all(&mut self, c: Choice, cx: &mut Context<Self>) {
        if let Right::Conflict(st) = &mut self.right {
            for s in &mut st.segs {
                if let Segment::Conflict { choice, .. } = s {
                    *choice = c;
                }
            }
            for i in 0..st.results.len() {
                Self::fill_result(st, i, c, cx);
            }
        }
        cx.notify();
    }

    /// ファイル全体を、片方の版にする（中身の競合マーカーがない、削除と変更の競合などにも使う）。
    pub fn resolve_whole(&mut self, path: &str, ours: bool, cx: &mut Context<Self>) {
        let swapped = matches!(&self.right, Right::Conflict(st) if st.swapped);
        let side = if ours != swapped { "--ours" } else { "--theirs" };
        let p = path.to_string();
        self.right = Right::Diff;
        self.run_ops("ファイル全体を採用", vec![g(&["checkout", side, "--", &p]), g(&["add", "--", &p])], cx);
    }

    pub fn save_conflict(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo() else { return };
        let Right::Conflict(st) = &self.right else { return };
        let mut t = String::new();
        let mut n = 0;
        for s in &st.segs {
            match s {
                Segment::Text(x) => t += x,
                Segment::Conflict { .. } => {
                    let r = st.results.get(n).map(|e| e.read(cx).text().to_string()).unwrap_or_default();
                    n += 1;
                    if r.is_empty() {
                        self.log = Some((false, "まだ解決していない競合があります。すべて解決してから保存してください".into()));
                        cx.notify();
                        return;
                    }
                    t += &r;
                    if !r.ends_with('\n') {
                        t.push('\n');
                    }
                }
            }
        }
        if st.crlf {
            t = t.replace('\n', "\r\n");
        }
        let path = st.path.clone();
        if std::fs::write(repo.join(&path), t).is_err() {
            self.log = Some((false, "保存できませんでした".into()));
            cx.notify();
            return;
        }
        self.right = Right::Diff;
        self.sel_file = None;
        self.run_ops("解決済みにする", vec![g(&["add", "--", &path])], cx);
    }

    // ------------------------------------------------------------ 文字コード・改行

    pub fn open_encoding(&mut self, cx: &mut Context<Self>) {
        self.dialog = Some(Dialog::Encoding { opts: EncOptions::default(), report: None, applied: false });
        cx.notify();
    }

    pub fn run_encoding(&mut self, apply: bool, cx: &mut Context<Self>) {
        if !self.flush_inline(cx) {
            return;
        }
        let (Some(repo), Some(Dialog::Encoding { opts, .. })) = (self.repo(), &self.dialog) else { return };
        let opts = opts.clone();
        self.busy = Some("文字コードの確認".into());
        cx.notify();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let r = cx
                .background_spawn(async move {
                    let ls = run_git(&repo, &["ls-files", "-z", "--cached", "--others", "--exclude-standard"]);
                    let files: Vec<String> = ls.out.split('\0').filter(|s| !s.is_empty()).map(String::from).collect();
                    encoding::convert_files(&repo, &files, &opts, apply)
                })
                .await;
            this.update(cx, |this, cx| {
                this.busy = None;
                if let Some(Dialog::Encoding { report, applied, .. }) = &mut this.dialog {
                    *report = Some(r);
                    *applied = apply;
                }
                if apply {
                    this.reload(cx, true);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    // ------------------------------------------------------------ 自動同期

    /// 登録したリポジトリを裏で Fetch する（`pull` なら、安全なときだけ Pull もする）。
    pub fn sync_background(&mut self, cx: &mut Context<Self>, pull: bool) {
        self.last_sync = Instant::now();
        let paths: Vec<String> = self.settings.repos.iter().filter(|r| r.auto_sync).map(|r| r.path.clone()).collect();
        if paths.is_empty() {
            return;
        }
        let do_pull = pull && self.settings.auto_pull;
        let notify = self.settings.notify;
        let names = paths.clone();
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let out = cx.background_spawn(async move { sync_all(&paths, 1, do_pull) }).await;
            this.update(cx, |this, cx| {
                let updated = out.iter().filter(|o| o.updated).count();
                let failed = out.iter().filter(|o| o.failed).count();
                // 同じ「新しい変更があります」を、何度も出さない。取り込んだとき、または件数が増えたときだけ知らせる
                let mut news: Vec<String> = Vec::new();
                for (o, p) in out.iter().zip(names.iter()) {
                    let prev = this.notified.get(p).copied().unwrap_or(0);
                    if o.updated {
                        this.notified.insert(p.clone(), 0);
                        news.push(o.line.clone());
                    } else if o.skipped {
                        // 手元の作業を守って Fetch だけにしたときは、知らせない（件数は上のボタンに出る）
                    } else if o.behind > prev {
                        this.notified.insert(p.clone(), o.behind);
                        news.push(o.line.clone());
                    } else if o.behind == 0 {
                        this.notified.insert(p.clone(), 0);
                    }
                }
                if !news.is_empty() {
                    let text = news.join("\n");
                    this.log = Some((true, format!("自動同期: {}", first_lines(&text, 3))));
                    if notify && !cx.active_window().is_some() {
                        crate::toast::show("KGit  自動同期", &text);
                    }
                } else if failed > 0 && this.log.is_none() {
                    this.log = Some((false, "自動同期: うまくいかなかったリポジトリがあります".into()));
                }
                if this.busy.is_none() {
                    this.reload(cx, true);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

pub fn note(t: &str) -> DiffLine {
    DiffLine { kind: kgit_core::DiffKind::Note, old_no: 0, new_no: 0, text: t.into() }
}

pub fn first_lines(s: &str, n: usize) -> String {
    s.lines().take(n).collect::<Vec<_>>().join("\n")
}
