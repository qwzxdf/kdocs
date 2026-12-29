//! Git で管理していないフォルダーを、リポジトリにして GitHub へ送るまでの処理。
//! 送ると困るもの（ビルドの出力・大きすぎるファイル・秘密の情報）は、最初のコミットに入れない。
use std::path::{Path, PathBuf};

use crate::github;
use crate::run::{GitResult, run_git};

/// GitHub が受け取らない大きさ（100 MiB を超えるファイルは、Push が拒否される）。
pub const MAX_FILE: u64 = 100 * 1024 * 1024;

/// 選んだフォルダーが、今どういう状態か。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderState {
    /// どのリポジトリにも入っていない
    Plain,
    /// 別のリポジトリの中にある（その一番上のフォルダー）
    Inside(PathBuf),
    /// リポジトリの一番上。コミットがあるか、公開先（リモート）があるか
    Repo { commits: bool, remote: bool },
}

/// 最初のコミットに入るものの下見。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scan {
    pub files: usize,
    pub bytes: u64,
    /// 自動で外すもの（パス, 理由）
    pub excluded: Vec<(String, &'static str)>,
    /// 見分けたプロジェクトの種類（.gitignore の中身に使う）
    pub kinds: Vec<&'static str>,
    pub has_gitignore: bool,
}

fn message(r: &GitResult) -> String {
    let t = if r.err.trim().is_empty() { r.out.trim() } else { r.err.trim() };
    t.to_string()
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let r = run_git(dir, args);
    if r.ok() { Ok(r.out.trim().to_string()) } else { Err(message(&r)) }
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

pub fn folder_state(dir: &Path) -> FolderState {
    match git(dir, &["rev-parse", "--show-toplevel"]) {
        Ok(top) if !top.is_empty() => {
            let top = PathBuf::from(top);
            if !same_dir(&top, dir) {
                return FolderState::Inside(top);
            }
            let commits = run_git(dir, &["rev-parse", "--verify", "-q", "HEAD"]).ok();
            let remote = git(dir, &["remote"]).is_ok_and(|r| !r.is_empty());
            FolderState::Repo { commits, remote }
        }
        _ => FolderState::Plain,
    }
}

/// ドライブ全体やユーザーのフォルダー全体のような、丸ごと公開してはいけない場所なら、その説明を返す。
pub fn refuse_reason(dir: &Path) -> Option<&'static str> {
    if dir.parent().is_none() {
        return Some("ドライブ全体は公開できません。公開したいフォルダーを選んでください。");
    }
    for v in ["USERPROFILE", "WINDIR", "ProgramFiles", "APPDATA", "LOCALAPPDATA"] {
        if std::env::var_os(v).is_some_and(|h| same_dir(Path::new(&h), dir)) {
            return Some("このフォルダーには、個人の設定やほかのアプリのファイルが入っています。公開したいフォルダーだけを選んでください。");
        }
    }
    None
}

/// フォルダーの名前を、GitHub で使える名前にする（英数字と - _ . 以外は - に置き換わる）。
pub fn repo_name(dir: &Path) -> String {
    let base = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut o = String::new();
    for c in base.chars() {
        let ok = c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
        if ok {
            o.push(c);
        } else if !o.ends_with('-') {
            o.push('-');
        }
    }
    o.trim_matches('-').to_string()
}

/// 名前が使えないときの説明。
pub fn name_error(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        Some("リポジトリの名前を入れてください")
    } else if !name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
        Some("名前に使えるのは、半角の英数字と - _ . だけです")
    } else if matches!(name, "." | "..") || name.len() > 100 {
        Some("この名前は使えません")
    } else {
        None
    }
}

fn detect(dir: &Path) -> Vec<&'static str> {
    let mut names: Vec<String> = Vec::new();
    let read = |d: &Path, names: &mut Vec<String>| -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().to_lowercase();
            let is_dir = e.file_type().is_ok_and(|t| t.is_dir());
            if is_dir && !n.starts_with('.') && n != "node_modules" {
                dirs.push(e.path());
            }
            names.push(n);
        }
        dirs
    };
    let top = read(dir, &mut names);
    let top_names = names.clone();
    for d in top {
        read(&d, &mut names); // 1 段下まで見る（.sln と .vcxproj が別のフォルダーにある形）
    }
    let has = |f: &dyn Fn(&str) -> bool| names.iter().any(|n| f(n));
    let mut k = Vec::new();
    if has(&|n| n.ends_with(".sln") || n.ends_with(".slnx") || n.ends_with(".vcxproj") || n.ends_with(".csproj")) {
        k.push("Visual Studio");
    }
    if has(&|n| n.ends_with(".csproj")) {
        k.push("C#");
    }
    if has(&|n| n == "cmakelists.txt") {
        k.push("CMake");
    }
    if top_names.iter().any(|n| n == "assets") && top_names.iter().any(|n| n == "projectsettings") {
        k.push("Unity");
    }
    if has(&|n| n.ends_with(".uproject")) {
        k.push("Unreal Engine");
    }
    if has(&|n| n == "package.json") {
        k.push("Node.js");
    }
    if has(&|n| n == "cargo.toml") {
        k.push("Rust");
    }
    if has(&|n| n.ends_with(".py")) {
        k.push("Python");
    }
    k
}

/// 種類ごとの、入れないもの（ビルドで作り直せるもの）。
fn template(kinds: &[&str]) -> String {
    let mut t = String::from("# OS が作るファイル\nThumbs.db\ndesktop.ini\n.DS_Store\n");
    for k in kinds {
        let lines = match *k {
            "Visual Studio" => ".vs/\nx64/\nWin32/\n[Dd]ebug/\n[Rr]elease/\nipch/\n*.user\n*.suo\n*.obj\n*.pdb\n*.ilk\n*.idb\n*.pch\n*.tlog\n*.VC.db\n*.VC.opendb\n",
            "C#" => "[Bb]in/\n[Oo]bj/\n",
            "CMake" => "build/\nout/\nCMakeUserPresets.json\n",
            "Unity" => "/Library/\n/Temp/\n/Obj/\n/Logs/\n/UserSettings/\n/Build/\n/Builds/\n",
            "Unreal Engine" => "Binaries/\nIntermediate/\nSaved/\nDerivedDataCache/\n",
            "Node.js" => "node_modules/\n",
            "Rust" => "target/\n",
            "Python" => "__pycache__/\n*.pyc\n.venv/\nvenv/\n",
            _ => continue,
        };
        t += &format!("\n# {k}\n{lines}");
    }
    t
}

/// 秘密の情報（パスワードや鍵）が入っていることが多い名前。
fn is_secret(path: &str) -> bool {
    let n = path.rsplit('/').next().unwrap_or(path).to_lowercase();
    if n == ".env" || n.starts_with(".env.") {
        return ![".example", ".sample", ".template"].iter().any(|e| n.ends_with(e));
    }
    matches!(n.as_str(), "id_rsa" | "id_dsa" | "id_ecdsa" | "id_ed25519" | "credentials.json" | "secrets.json")
        || [".pem", ".pfx", ".p12", ".ppk"].iter().any(|e| n.ends_with(e))
}

/// パスを .gitignore の 1 行にする。記号が、パターンとして読まれないようにする。
fn ignore_line(path: &str) -> String {
    let mut o = String::from("/");
    for c in path.chars() {
        if matches!(c, '*' | '?' | '[' | '\\') {
            o.push('\\');
        }
        o.push(c);
    }
    // 行末の空白は、\ を付けないと無視される
    if let Some(t) = o.strip_suffix(' ') {
        o = format!("{t}\\ ");
    }
    o
}

/// 使い捨てのフォルダー。使い終わると消える。
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> std::io::Result<TempDir> {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!("kgit-scan-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&d)?;
        Ok(TempDir(d))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// 公開すると何が入るかを調べる。選んだフォルダーには、何も書かない。
/// git の除外の判定をそのまま使うため、別の場所に作った空の .git から、このフォルダーを見る。
pub fn scan(dir: &Path) -> Result<Scan, String> {
    let tmp = TempDir::new().map_err(|e| format!("作業用のフォルダーを作れませんでした（{e}）"))?;
    git(&tmp.0, &["init", "-q"])?;
    let has_gitignore = dir.join(".gitignore").exists();
    let kinds = detect(dir);
    let tpl = tmp.0.join("template");
    std::fs::write(&tpl, if has_gitignore { String::new() } else { template(&kinds) }).map_err(|e| e.to_string())?;
    let gd = format!("--git-dir={}", tmp.0.join(".git").display());
    let wt = format!("--work-tree={}", dir.display());
    let ex = format!("--exclude-from={}", tpl.display());
    let r = run_git(dir, &[&gd, &wt, "ls-files", "-z", "--others", "--exclude-standard", &ex]);
    if !r.ok() {
        return Err(message(&r));
    }
    let mut s = Scan { kinds, has_gitignore, ..Default::default() };
    for p in r.out.split('\0').filter(|p| !p.is_empty()) {
        if p.ends_with('/') {
            s.excluded.push((p.to_string(), "別の Git リポジトリ"));
            continue;
        }
        let len = std::fs::symlink_metadata(dir.join(p)).map(|m| m.len()).unwrap_or(0);
        if is_secret(p) {
            s.excluded.push((p.to_string(), "秘密の情報かもしれない"));
        } else if len > MAX_FILE {
            s.excluded.push((p.to_string(), "100 MB を超える"));
        } else {
            s.files += 1;
            s.bytes += len;
        }
    }
    Ok(s)
}

fn write_gitignore(dir: &Path, s: &Scan) -> Result<(), String> {
    let path = dir.join(".gitignore");
    let mut text = if s.has_gitignore { std::fs::read(&path).map_err(|e| e.to_string())? } else { template(&s.kinds).into_bytes() };
    if !s.excluded.is_empty() {
        if !text.is_empty() && !text.ends_with(b"\n") {
            text.push(b'\n');
        }
        text.extend_from_slice("\n# K-Git が公開するときに外したもの\n".as_bytes());
        for (p, _) in &s.excluded {
            text.extend_from_slice(format!("{}\n", ignore_line(p)).as_bytes());
        }
    } else if s.has_gitignore {
        return Ok(()); // 足すものがなければ、元のファイルに触らない
    }
    std::fs::write(&path, text).map_err(|e| format!(".gitignore を書けませんでした（{e}）"))
}

/// フォルダーをリポジトリにして、最初のコミットを作る。`login` は、名前が未設定のときに使う GitHub のユーザー名。
pub fn init_and_commit(dir: &Path, login: Option<&str>) -> Result<(), String> {
    if let Some(m) = refuse_reason(dir) {
        return Err(m.into());
    }
    let state = folder_state(dir);
    if matches!(state, FolderState::Repo { commits: true, .. }) {
        return Err("このフォルダーには、もうコミットがあります".into());
    }
    let s = scan(dir)?;
    if !matches!(state, FolderState::Repo { .. }) {
        git(dir, &["init", "-q", "-b", "main"])?;
    }
    // コミットする人の名前がないと、git はコミットを断る。ないときだけ、このリポジトリに設定する
    for (key, make) in [("user.name", None), ("user.email", Some("@users.noreply.github.com"))] {
        if git(dir, &["config", key]).is_ok_and(|v| !v.is_empty()) {
            continue;
        }
        let Some(l) = login else {
            return Err("コミットする人の名前が、まだ git に設定されていません。GitHub にサインインすると、そのユーザー名を使います。".into());
        };
        git(dir, &["config", key, &format!("{l}{}", make.unwrap_or(""))])?;
    }
    write_gitignore(dir, &s)?;
    // 前にステージしたものに、外したいファイルが残っていることがあるので、いったん空にしてから入れ直す
    git(dir, &["read-tree", "--empty"])?;
    git(dir, &["add", "-A"])?;
    git(dir, &["commit", "-q", "--allow-empty", "-m", "最初のコミット"])?;
    Ok(())
}

/// 公開先を `origin` に登録して、今のブランチを送る。`token` は GitHub へ送るときだけ渡す。
pub fn connect_and_push(dir: &Path, url: &str, token: Option<&str>) -> Result<(), String> {
    let branch = git(dir, &["branch", "--show-current"])?;
    if branch.is_empty() {
        return Err("ブランチの上にいません（HEAD が分離しています）".into());
    }
    git(dir, &["remote", "add", "origin", url])?;
    let auth = token.map(github::auth_header_arg);
    let mut a: Vec<&str> = Vec::new();
    if let Some(h) = &auth {
        a.extend(["-c", h.as_str()]);
    }
    a.extend(["push", "-u", "origin", &branch]);
    git(dir, &a).map(|_| ())
}

/// 大きさを、読みやすい単位にする。
pub fn human_size(b: u64) -> String {
    match b {
        0..1024 => format!("{b} B"),
        1024..1_048_576 => format!("{:.0} KB", b as f64 / 1024.0),
        1_048_576..1_073_741_824 => format!("{:.1} MB", b as f64 / 1_048_576.0),
        _ => format!("{:.1} GB", b as f64 / 1_073_741_824.0),
    }
}
