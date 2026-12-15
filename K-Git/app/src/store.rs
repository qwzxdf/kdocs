//! 開いたリポジトリの一覧の保存（`%APPDATA%\KGit\repos-rs.txt`。1 行に 1 つ）。
use std::path::PathBuf;

fn file() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    Some(base.join("KGit").join("repos-rs.txt"))
}

pub fn load_repos() -> Vec<PathBuf> {
    let Some(f) = file() else { return Vec::new() };
    std::fs::read_to_string(f)
        .map(|s| s.lines().map(str::trim).filter(|l| !l.is_empty()).map(PathBuf::from).collect())
        .unwrap_or_default()
}

pub fn save_repos(v: &[PathBuf]) {
    let Some(f) = file() else { return };
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let s: String = v.iter().map(|p| format!("{}\n", p.display())).collect();
    let _ = std::fs::write(f, s);
}
