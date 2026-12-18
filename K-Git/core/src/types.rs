//! 画面に渡すデータ。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphSeg {
    pub x0: i16,
    pub x1: i16,
    /// 0 = 行の上端、1 = 中央（コミットの丸）、2 = 下端
    pub y0: u8,
    pub y1: u8,
    pub color: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefKind {
    Local,
    Remote,
    Tag,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefLabel {
    pub name: String,
    pub kind: RefKind,
    pub head: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Commit {
    pub hash: String,
    pub author: String,
    pub email: String,
    pub parents: Vec<String>,
    pub time: i64,
    pub subject: String,
    pub refs: Vec<RefLabel>,
    pub col: usize,
    pub col_color: u8,
    pub segs: Vec<GraphSeg>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileChange {
    /// ステージ側
    pub x: char,
    /// 作業ツリー側
    pub y: char,
    pub path: String,
    /// 改名元
    pub orig: String,
    pub conflicted: bool,
}

impl FileChange {
    pub fn untracked(&self) -> bool {
        self.x == '?'
    }
    pub fn staged(&self) -> bool {
        !self.conflicted && self.x != ' ' && self.x != '?'
    }
    pub fn unstaged(&self) -> bool {
        !self.conflicted && self.y != ' ' && self.y != '?'
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RepoStatus {
    pub branch: String,
    pub upstream: String,
    pub detached: bool,
    pub no_commits: bool,
    /// 追跡先のブランチがリモートから消えた
    pub gone: bool,
    pub ahead: u32,
    pub behind: u32,
    pub rebasing: bool,
    pub merging: bool,
    pub picking: bool,
    pub reverting: bool,
    pub files: Vec<FileChange>,
}

impl RepoStatus {
    pub fn conflict_count(&self) -> usize {
        self.files.iter().filter(|f| f.conflicted).count()
    }
    pub fn in_trouble(&self) -> bool {
        self.rebasing || self.merging || self.picking || self.reverting || self.conflict_count() > 0
    }
}

#[derive(Debug, Clone)]
pub struct BranchInfo {
    pub name: String,
    pub upstream: String,
    pub head: bool,
    pub kind: RefKind,
    /// 先頭コミットの日時（UNIX 秒）
    pub time: i64,
}

#[derive(Debug, Clone)]
pub struct StashInfo {
    pub reference: String,
    pub subject: String,
}

#[derive(Debug, Clone, Default)]
pub struct RepoData {
    pub git_dir: String,
    pub status: RepoStatus,
    pub branches: Vec<BranchInfo>,
    pub stashes: Vec<StashInfo>,
    pub commits: Vec<Commit>,
    pub max_lanes: usize,
    pub remotes: Vec<String>,
    /// ファイルごとの（追加行数, 削除行数）。HEAD との差
    pub stats: std::collections::HashMap<String, (u32, u32)>,
    /// コミットごとの（追加行数, 削除行数）
    pub commit_stats: std::collections::HashMap<String, (u32, u32)>,
}

#[derive(Debug, Clone, Default)]
pub struct FileEntry {
    pub st: char,
    pub path: String,
    pub orig: String,
}

#[derive(Debug, Clone, Default)]
pub struct CommitDetail {
    pub hash: String,
    pub author: String,
    pub email: String,
    pub date: String,
    pub message: String,
    pub parent: String,
    pub files: Vec<FileEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffKind {
    Context,
    Add,
    Del,
    Hunk,
    Note,
}

#[derive(Debug, Clone)]
pub struct DiffLine {
    pub kind: DiffKind,
    pub old_no: u32,
    pub new_no: u32,
    pub text: String,
}
