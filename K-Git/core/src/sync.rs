//! 登録したリポジトリの自動 Fetch / Pull。手元の作業を壊さないときだけ Pull する。
use std::path::Path;
use std::time::Duration;

use crate::parse::load_repo;
use crate::run::run_git;
use crate::settings::base_name;

#[derive(Debug, Clone, Default)]
pub struct SyncOutcome {
    pub path: String,
    pub line: String,
    pub behind: u32,
    pub updated: bool,
    pub failed: bool,
    /// 手元の作業を守るために、Fetch だけで止めた（いつものことなので、通知しない）
    pub skipped: bool,
    /// 取り込んだ（取り込める）先頭の数件（「作者: 件名」）
    pub commits: String,
}

/// `pull` が false なら Fetch だけ。`attempts` は、起動直後でネットワークが未接続のときの再試行回数。
pub fn sync_repo(path: &str, attempts: u32, pull: bool) -> SyncOutcome {
    let mut o = SyncOutcome { path: path.into(), ..Default::default() };
    let name = base_name(path);
    let p = Path::new(path);
    let mut ok = false;
    for i in 0..attempts.max(1) {
        if run_git(p, &["fetch", "--all", "--prune", "--jobs=4"]).ok() {
            ok = true;
            break;
        }
        if i + 1 < attempts {
            std::thread::sleep(Duration::from_secs(15));
        }
    }
    if !ok {
        o.line = format!("{name}: Fetch に失敗しました（ネットワークか認証）");
        o.failed = true;
        return o;
    }
    let d = match load_repo(p, 0, false) {
        Ok(d) => d,
        Err(_) => {
            o.line = format!("{name}: リポジトリを開けませんでした");
            o.failed = true;
            return o;
        }
    };
    let st = &d.status;
    o.behind = st.behind;
    if st.behind > 0 && !st.upstream.is_empty() {
        // 取り込む前に、何が来るのかを控える
        o.commits = run_git(p, &["log", "-n", "5", "--format=%an: %s", "HEAD..@{u}"]).out.trim().to_string();
    }
    o.line = if !pull {
        if st.behind > 0 { format!("{name}: {} 件の新しい変更があります", st.behind) } else { format!("{name}: 最新です") }
    } else if st.in_trouble() {
        o.skipped = true;
        format!("{name}: 作業の途中なので Fetch だけにしました")
    } else if !st.files.is_empty() {
        o.skipped = true;
        format!("{name}: 変更があるので Fetch だけにしました")
    } else if st.upstream.is_empty() {
        o.skipped = true;
        format!("{name}: 追跡先がないので Fetch だけにしました")
    } else if st.behind > 0 && st.ahead == 0 {
        // 作業中のファイルや手元のコミットを壊さない
        if run_git(p, &["pull", "--ff-only"]).ok() {
            o.updated = true;
            format!("{name}: {} 件の更新を取り込みました", st.behind)
        } else {
            o.failed = true;
            format!("{name}: Pull に失敗しました")
        }
    } else if st.behind > 0 {
        o.skipped = true;
        format!("{name}: 手元にも未 Push のコミットがあるので Fetch だけにしました")
    } else {
        format!("{name}: 最新です")
    };
    o
}

/// 複数のリポジトリを並べて同期する。
pub fn sync_all(paths: &[String], attempts: u32, pull: bool) -> Vec<SyncOutcome> {
    let hs: Vec<_> = paths
        .iter()
        .cloned()
        .map(|p| std::thread::spawn(move || sync_repo(&p, attempts, pull)))
        .collect();
    hs.into_iter().filter_map(|h| h.join().ok()).collect()
}
