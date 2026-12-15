//! 実際の git で、アプリが使う命令の流れ（コミット・ブランチ・競合・スタッシュ・リベース）を通す。
use std::path::{Path, PathBuf};

use kgit_core::conflict::{self, Choice, Segment};
use kgit_core::parse::load_repo;
use kgit_core::run_git;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("kgit-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn git(d: &Path, a: &[&str]) -> kgit_core::GitResult {
    let r = run_git(d, a);
    r
}

fn ok(d: &Path, a: &[&str]) {
    let r = git(d, a);
    assert!(r.ok(), "git {a:?} failed: {} {}", r.err, r.out);
}

fn init(name: &str) -> PathBuf {
    let d = tmp(name);
    ok(&d, &["init", "-b", "main"]);
    ok(&d, &["config", "user.email", "t@example.com"]);
    ok(&d, &["config", "user.name", "tester"]);
    ok(&d, &["config", "core.autocrlf", "false"]);
    d
}

#[test]
fn commit_branch_merge_conflict_resolve() {
    let d = init("merge");
    std::fs::write(d.join("a.txt"), "1\n2\n3\n").unwrap();
    ok(&d, &["add", "-A"]);
    ok(&d, &["commit", "-m", "first"]);
    ok(&d, &["switch", "-c", "feature"]);
    std::fs::write(d.join("a.txt"), "1\nfeature\n3\n").unwrap();
    ok(&d, &["commit", "-am", "feature change"]);
    ok(&d, &["switch", "main"]);
    std::fs::write(d.join("a.txt"), "1\nmain\n3\n").unwrap();
    ok(&d, &["commit", "-am", "main change"]);

    let r = git(&d, &["merge", "--no-edit", "feature"]);
    assert!(!r.ok());
    let data = load_repo(&d, 50, true).unwrap();
    assert!(data.status.merging && data.status.in_trouble());
    assert_eq!(data.status.conflict_count(), 1);

    // 競合の解析と「両方」の採用
    let text = std::fs::read_to_string(d.join("a.txt")).unwrap();
    let mut segs = conflict::parse(&text);
    assert_eq!(conflict::conflict_count(&segs), 1);
    if let Segment::Conflict { choice, .. } = &mut segs[1] {
        *choice = Choice::Both;
    }
    std::fs::write(d.join("a.txt"), conflict::build(&segs)).unwrap();
    ok(&d, &["add", "--", "a.txt"]);
    ok(&d, &["commit", "--no-edit"]);
    let data = load_repo(&d, 50, true).unwrap();
    assert!(!data.status.in_trouble());
    assert!(data.commits[0].parents.len() == 2);
    assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "1\nmain\nfeature\n3\n");

    // マージ済みなので -d で消せる
    ok(&d, &["branch", "-d", "feature"]);
    let data = load_repo(&d, 50, true).unwrap();
    assert!(!data.branches.iter().any(|b| b.name == "feature"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn whole_file_choice_and_rebase_swaps_sides() {
    let d = init("rebase");
    std::fs::write(d.join("a.txt"), "base\n").unwrap();
    ok(&d, &["add", "-A"]);
    ok(&d, &["commit", "-m", "base"]);
    ok(&d, &["switch", "-c", "topic"]);
    std::fs::write(d.join("a.txt"), "topic\n").unwrap();
    ok(&d, &["commit", "-am", "topic"]);
    ok(&d, &["switch", "main"]);
    std::fs::write(d.join("a.txt"), "main\n").unwrap();
    ok(&d, &["commit", "-am", "main"]);
    ok(&d, &["switch", "topic"]);

    let r = git(&d, &["rebase", "main"]);
    assert!(!r.ok());
    let data = load_repo(&d, 50, true).unwrap();
    assert!(data.status.rebasing);
    // リベース中は --ours が取り込み先（main）、--theirs が自分のコミット（topic）
    let text = std::fs::read_to_string(d.join("a.txt")).unwrap();
    let segs = conflict::parse(&text);
    if let Segment::Conflict { ours, theirs, .. } = &segs[0] {
        assert_eq!((ours.as_str(), theirs.as_str()), ("main\n", "topic\n"));
    } else {
        panic!("conflict expected");
    }
    // 「手元（自分のコミット）」を採用 = --theirs
    ok(&d, &["checkout", "--theirs", "--", "a.txt"]);
    ok(&d, &["add", "--", "a.txt"]);
    ok(&d, &["rebase", "--continue"]);
    let data = load_repo(&d, 50, true).unwrap();
    assert!(!data.status.in_trouble());
    assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "topic\n");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn stash_tag_cherry_pick_revert_discard() {
    let d = init("misc");
    std::fs::write(d.join("a.txt"), "a\n").unwrap();
    ok(&d, &["add", "-A"]);
    ok(&d, &["commit", "-m", "c1"]);

    // スタッシュ（新しいファイルも含む）
    std::fs::write(d.join("a.txt"), "changed\n").unwrap();
    std::fs::write(d.join("new.txt"), "new\n").unwrap();
    ok(&d, &["stash", "push", "-u", "-m", "作業中"]);
    let data = load_repo(&d, 50, true).unwrap();
    assert_eq!(data.stashes.len(), 1);
    assert!(data.status.files.is_empty());
    let show = git(&d, &["stash", "show", "-p", "--include-untracked", "--no-ext-diff", "stash@{0}"]);
    assert!(show.ok() && show.out.contains("changed"), "{}", show.err);
    ok(&d, &["stash", "pop", "stash@{0}"]);
    assert!(load_repo(&d, 50, false).unwrap().status.files.len() == 2);

    // 破棄: 追跡中は restore、新規は clean
    ok(&d, &["restore", "--source=HEAD", "--staged", "--worktree", "--", "a.txt"]);
    ok(&d, &["clean", "-f", "-d", "--", "new.txt"]);
    assert!(load_repo(&d, 50, false).unwrap().status.files.is_empty());
    assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "a\n");

    // タグ・ブランチ作成（コミットから）
    ok(&d, &["tag", "v1"]);
    ok(&d, &["switch", "-c", "other"]);
    std::fs::write(d.join("b.txt"), "b\n").unwrap();
    ok(&d, &["add", "-A"]);
    ok(&d, &["commit", "-m", "add b"]);
    let h = git(&d, &["rev-parse", "HEAD"]).out.trim().to_string();
    ok(&d, &["switch", "main"]);
    ok(&d, &["cherry-pick", &h]);
    assert!(d.join("b.txt").exists());
    ok(&d, &["revert", "--no-edit", "HEAD"]);
    assert!(!d.join("b.txt").exists());
    ok(&d, &["switch", "-c", "from-tag", "v1"]);
    let data = load_repo(&d, 50, true).unwrap();
    assert!(data.branches.iter().any(|b| b.name == "v1" && b.kind == kgit_core::RefKind::Tag));
    assert_eq!(data.status.branch, "from-tag");
    // 修正コミット
    std::fs::write(d.join("c.txt"), "c\n").unwrap();
    ok(&d, &["add", "-A"]);
    ok(&d, &["commit", "-m", "x"]);
    ok(&d, &["commit", "--amend", "-m", "y"]);
    let data = load_repo(&d, 5, true).unwrap();
    assert_eq!(data.commits[0].subject, "y");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn push_rejected_then_rebase_integrates() {
    let root = tmp("remote");
    let bare = root.join("origin.git");
    std::fs::create_dir_all(&bare).unwrap();
    ok(&bare, &["init", "--bare", "-b", "main"]);
    let a = root.join("a");
    let b = root.join("b");
    std::fs::create_dir_all(&a).unwrap();
    ok(&root, &["clone", "--", bare.to_str().unwrap(), a.to_str().unwrap()]);
    for d in [&a] {
        ok(d, &["config", "user.email", "t@example.com"]);
        ok(d, &["config", "user.name", "tester"]);
    }
    std::fs::write(a.join("f.txt"), "1\n").unwrap();
    ok(&a, &["add", "-A"]);
    ok(&a, &["commit", "-m", "init"]);
    // 追跡先がないブランチは、-u で origin に作る（アプリの push_cmd と同じ）
    ok(&a, &["push", "-u", "origin", "main"]);
    ok(&root, &["clone", "--", bare.to_str().unwrap(), b.to_str().unwrap()]);
    ok(&b, &["config", "user.email", "t@example.com"]);
    ok(&b, &["config", "user.name", "tester"]);
    std::fs::write(b.join("g.txt"), "g\n").unwrap();
    ok(&b, &["add", "-A"]);
    ok(&b, &["commit", "-m", "from b"]);
    ok(&b, &["push"]);

    std::fs::write(a.join("h.txt"), "h\n").unwrap();
    ok(&a, &["add", "-A"]);
    ok(&a, &["commit", "-m", "from a"]);
    let r = git(&a, &["push"]);
    assert!(!r.ok());
    assert!(r.err.contains("rejected") || r.err.contains("fetch first"), "{}", r.err);
    ok(&a, &["pull", "--rebase"]);
    ok(&a, &["push"]);

    // 同期: 手元に変更がなく、相手だけが進んでいれば、早送りで取り込む
    std::fs::write(b.join("i.txt"), "i\n").unwrap();
    ok(&b, &["add", "-A"]);
    ok(&b, &["commit", "-m", "again"]);
    ok(&b, &["pull", "--rebase"]);
    ok(&b, &["push"]);
    let o = kgit_core::sync::sync_repo(a.to_str().unwrap(), 1, true);
    assert!(o.updated && !o.failed, "{}", o.line);
    assert!(a.join("i.txt").exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn publish_adds_remote_then_pushes_with_upstream() {
    let d = init("publish");
    std::fs::write(d.join("a.txt"), "x\n").unwrap();
    ok(&d, &["add", "-A"]);
    ok(&d, &["commit", "-m", "first"]);
    let bare = tmp("publish-bare");
    ok(&bare, &["init", "--bare", "-q"]);
    let before = load_repo(&d, 10, true).unwrap();
    assert!(before.remotes.is_empty());
    ok(&d, &["remote", "add", "origin", bare.to_str().unwrap()]);
    let branch = before.status.branch.clone();
    ok(&d, &["push", "-u", "origin", &branch]);
    let after = load_repo(&d, 10, true).unwrap();
    assert_eq!(after.remotes, vec!["origin".to_string()]);
    assert_eq!(after.status.upstream, format!("origin/{branch}"));
    // 新しいブランチは、追跡先がないので「公開できる」状態
    ok(&d, &["switch", "-c", "topic"]);
    let t = load_repo(&d, 10, true).unwrap();
    assert!(t.status.upstream.is_empty());
}
