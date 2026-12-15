//! git.exe の実行。時間切れで子プロセスごと止める。
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Default)]
pub struct GitResult {
    pub code: i32,
    pub timed_out: bool,
    pub out: String,
    pub err: String,
}

impl GitResult {
    pub fn ok(&self) -> bool {
        self.code == 0
    }
}

/// index や作業ツリーを書き換える命令は、同時に走らせない（index.lock の衝突を避ける）。
fn needs_lock(c: &str) -> bool {
    matches!(
        c,
        "add" | "rm" | "reset" | "commit" | "checkout" | "switch" | "merge" | "rebase" | "pull"
            | "cherry-pick" | "revert" | "stash" | "restore" | "clean" | "mv"
    )
}

/// ネットワークを使う命令は長く、手元だけの命令は短くする（認証待ちで止まり続けないように）。
fn timeout_for(c: &str) -> Duration {
    match c {
        "fetch" | "pull" | "push" | "clone" | "ls-remote" | "remote" => Duration::from_secs(600),
        _ => Duration::from_secs(180),
    }
}

fn index_lock() -> &'static Mutex<()> {
    static L: OnceLock<Mutex<()>> = OnceLock::new();
    L.get_or_init(|| Mutex::new(()))
}

/// `git` を同期実行する。`repo` が空なら現在のフォルダで実行する。
pub fn run_git(repo: &Path, args: &[&str]) -> GitResult {
    // 先頭の `-c key=value` は飛ばして、命令の名前を見る
    let mut i = 0;
    while args.get(i) == Some(&"-c") {
        i += 2;
    }
    let name = args.get(i).copied();
    let _guard = name.filter(|c| needs_lock(c)).map(|_| index_lock().lock().unwrap_or_else(|e| e.into_inner()));
    let limit = name.map(timeout_for).unwrap_or(Duration::from_secs(180));

    let mut cmd = Command::new("git");
    cmd.args(["-c", "core.quotepath=off", "-c", "i18n.logOutputEncoding=UTF-8", "-c", "color.ui=never"])
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0") // 認証の質問で固まらない
        .env("GIT_EDITOR", "true") // rebase --continue などでエディターを開かない
        .env("GIT_MERGE_AUTOEDIT", "no")
        .env("GIT_OPTIONAL_LOCKS", "0") // status が index を書き換えない
        .env("LC_ALL", "C") // rejected などの判定のため英語に固定
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if !repo.as_os_str().is_empty() {
        cmd.current_dir(repo);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(_) => {
            return GitResult {
                code: -1,
                err: "git を起動できませんでした。git が PATH に入っているか確認してください。".into(),
                ..Default::default()
            };
        }
    };
    let mut so = child.stdout.take().unwrap();
    let mut se = child.stderr.take().unwrap();
    let t_out = thread::spawn(move || {
        let mut b = Vec::new();
        let _ = so.read_to_end(&mut b);
        b
    });
    let t_err = thread::spawn(move || {
        let mut b = Vec::new();
        let _ = se.read_to_end(&mut b);
        b
    });

    // 見張り役: 時間内に終わらなければ止める（止めるとパイプが閉じて読み取りも終わる）
    let id = child.id();
    let (tx, rx) = mpsc::channel::<()>();
    let timed_out = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = timed_out.clone();
    let watchdog = thread::spawn(move || {
        if rx.recv_timeout(limit).is_err() {
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
            kill_tree(id);
        }
    });
    let status = child.wait();
    let _ = tx.send(());
    let _ = watchdog.join();
    let out = t_out.join().unwrap_or_default();
    let err = t_err.join().unwrap_or_default();

    let timed = timed_out.load(std::sync::atomic::Ordering::SeqCst);
    let mut r = GitResult {
        code: status.ok().and_then(|s| s.code()).unwrap_or(1),
        timed_out: timed,
        out: String::from_utf8_lossy(&out).into_owned(),
        err: String::from_utf8_lossy(&err).into_owned(),
    };
    if timed {
        r.code = 124;
        let note = "git が時間内に終わらなかったので止めました（認証の入力待ちか、ネットワークの停止かもしれません）。";
        r.err = if r.err.is_empty() { note.into() } else { format!("{note}\n{}", r.err) };
    }
    r
}

/// 子プロセス（認証の補助や ssh）ごと止める。
fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(0x0800_0000)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
    }
}
