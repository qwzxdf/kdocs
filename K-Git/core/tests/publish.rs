//! Git で管理していないフォルダーを、リポジトリにして送るまで（送り先は、手元の bare リポジトリ）。
use std::path::{Path, PathBuf};

use kgit_core::publish::*;
use kgit_core::run_git;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("kgit-pub-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn put(d: &Path, p: &str, t: &str) {
    let f = d.join(p);
    std::fs::create_dir_all(f.parent().unwrap()).unwrap();
    std::fs::write(f, t).unwrap();
}

fn tracked(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = run_git(d, &["ls-files", "-z"]).out.split('\0').filter(|s| !s.is_empty()).map(String::from).collect();
    v.sort();
    v
}

#[test]
fn plain_folder_to_remote() {
    let d = tmp("ゲーム 作品");
    put(&d, "Game.slnx", "<Solution/>");
    put(&d, "src/main.cpp", "int main() {}\n");
    put(&d, "src/日本語.txt", "あ\n");
    put(&d, "x64/Debug/Game.exe", "bin");
    put(&d, ".vs/a.db", "x");
    put(&d, ".env", "TOKEN=1");
    put(&d, ".env.example", "TOKEN=");
    put(&d, "key [1].pem", "k");
    put(&d, "lib/dep/a.txt", "dep");
    assert!(run_git(&d.join("lib/dep"), &["init", "-q"]).ok());
    let big = std::fs::File::create(d.join("movie.mp4")).unwrap();
    big.set_len(MAX_FILE + 1).unwrap(); // 中身のない大きなファイル
    drop(big);

    assert_eq!(folder_state(&d), FolderState::Plain);
    let s = scan(&d).unwrap();
    assert!(!d.join(".git").exists() && !d.join(".gitignore").exists(), "下見では何も書かない");
    assert_eq!(s.files, 4, "{s:?}"); // Game.slnx, main.cpp, 日本語.txt, .env.example
    assert_eq!(s.kinds, ["Visual Studio"]);
    let mut ex: Vec<&str> = s.excluded.iter().map(|e| e.0.as_str()).collect();
    ex.sort();
    assert_eq!(ex, [".env", "key [1].pem", "lib/dep/", "movie.mp4"]);

    init_and_commit(&d, Some("tester")).unwrap();
    assert_eq!(tracked(&d), [".env.example", ".gitignore", "Game.slnx", "src/main.cpp", "src/日本語.txt"]);
    assert_eq!(run_git(&d, &["status", "--porcelain"]).out, "");
    assert_eq!(folder_state(&d), FolderState::Repo { commits: true, remote: false });
    assert!(init_and_commit(&d, Some("tester")).is_err(), "2 回目は断る");

    let bare = tmp("bare.git");
    assert!(run_git(&bare, &["init", "-q", "--bare", "-b", "main"]).ok());
    connect_and_push(&d, &bare.to_string_lossy(), None).unwrap();
    assert_eq!(folder_state(&d), FolderState::Repo { commits: true, remote: true });
    let h = |p: &Path| run_git(p, &["rev-parse", "main"]).out;
    assert_eq!(h(&d), h(&bare));
    assert_eq!(run_git(&d, &["rev-parse", "--abbrev-ref", "@{u}"]).out.trim(), "origin/main");
    let _ = std::fs::remove_file(d.join("movie.mp4")); // 大きいので残さない
}

#[test]
fn keeps_existing_gitignore_and_unstages_secrets() {
    let d = tmp("existing");
    assert!(run_git(&d, &["init", "-q", "-b", "main"]).ok());
    put(&d, ".gitignore", "*.log");
    put(&d, "a.log", "x");
    put(&d, "a.txt", "x");
    put(&d, ".env", "x");
    // K-Git は変更を自動でステージするので、.env が先に入っていることがある
    assert!(run_git(&d, &["add", "-A"]).ok());
    assert_eq!(folder_state(&d), FolderState::Repo { commits: false, remote: false });
    init_and_commit(&d, Some("tester")).unwrap();
    assert_eq!(tracked(&d), [".gitignore", "a.txt"]);
    let t = std::fs::read_to_string(d.join(".gitignore")).unwrap();
    assert!(t.starts_with("*.log\n") && t.contains("\n/.env\n"), "{t}");
    assert!(d.join(".env").exists() && d.join("a.log").exists(), "ファイルは消さない");
}

#[test]
fn inside_another_repo_and_empty_folder() {
    let d = tmp("outer");
    assert!(run_git(&d, &["init", "-q"]).ok());
    let sub = d.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    assert!(matches!(folder_state(&sub), FolderState::Inside(_)));

    let e = tmp("empty");
    init_and_commit(&e, Some("tester")).unwrap();
    assert_eq!(tracked(&e), [".gitignore"]);
}

#[test]
fn names_and_refusals() {
    assert_eq!(repo_name(Path::new("C:/x/My Game (2)")), "My-Game-2");
    assert_eq!(repo_name(Path::new("C:/x/作品")), "");
    assert!(name_error("").is_some() && name_error("a b").is_some() && name_error("作品").is_some());
    assert!(name_error("K-Git_2.0").is_none());
    assert!(refuse_reason(Path::new("C:\\")).is_some());
    assert!(refuse_reason(Path::new(&std::env::var("USERPROFILE").unwrap())).is_some());
    assert_eq!(human_size(1536 * 1024), "1.5 MB");
}

/// 手元に変更があって Fetch だけで止めたときは、通知しない印が付く。
#[test]
fn fetch_only_is_marked_as_skipped() {
    let a = tmp("sync-a");
    put(&a, "a.txt", "1");
    init_and_commit(&a, Some("tester")).unwrap();
    let bare = tmp("sync-bare.git");
    assert!(run_git(&bare, &["init", "-q", "--bare", "-b", "main"]).ok());
    connect_and_push(&a, &bare.to_string_lossy(), None).unwrap();
    let b = tmp("sync-b");
    assert!(run_git(&b, &["clone", "-q", &bare.to_string_lossy(), "."]).ok());
    put(&a, "a.txt", "2");
    assert!(run_git(&a, &["-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qam", "2"]).ok());
    assert!(run_git(&a, &["push", "-q"]).ok());

    put(&b, "new.txt", "x");
    let o = kgit_core::sync::sync_repo(&b.to_string_lossy(), 1, true);
    assert!(o.skipped && o.behind == 1 && !o.updated && !o.failed, "{o:?}");
    std::fs::remove_file(b.join("new.txt")).unwrap();
    let o = kgit_core::sync::sync_repo(&b.to_string_lossy(), 1, true);
    assert!(o.updated && !o.skipped, "{o:?}");
}
