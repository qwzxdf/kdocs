//! git の出力の解析と、リポジトリの読み込み。
use std::path::Path;
use std::thread;

use crate::graph;
use crate::run::run_git;
use crate::types::*;

pub fn lines(s: &str) -> Vec<&str> {
    s.lines().collect()
}

/// `%D` の「HEAD -> main, origin/main, tag: v1」を分ける。
pub fn parse_decoration(d: &str) -> Vec<RefLabel> {
    let mut out = Vec::new();
    for tok in d.split(',') {
        let mut tok = tok.trim();
        if tok.is_empty() {
            continue;
        }
        let mut head = false;
        if let Some(r) = tok.strip_prefix("HEAD -> ") {
            head = true;
            tok = r;
        } else if tok == "HEAD" {
            out.push(RefLabel { name: "HEAD".into(), kind: RefKind::Local, head: true });
            continue;
        }
        let mut kind = RefKind::Local;
        if let Some(r) = tok.strip_prefix("tag: ") {
            kind = RefKind::Tag;
            tok = r;
        } else if tok.contains('/') && !head {
            // origin/main のように「/」を含み、ローカルのブランチ名ではないもの
            kind = RefKind::Remote;
        }
        if kind == RefKind::Remote && tok.ends_with("/HEAD") {
            continue;
        }
        out.push(RefLabel { name: tok.into(), kind, head });
    }
    out
}

pub fn parse_log(s: &str) -> Vec<Commit> {
    let mut out = Vec::new();
    for rec in s.split('\x1e') {
        let rec = rec.trim_start_matches(['\n', '\r']);
        if rec.is_empty() {
            continue;
        }
        let f: Vec<&str> = rec.split('\x1f').collect();
        if f.len() < 6 {
            continue;
        }
        out.push(Commit {
            hash: f[0].into(),
            parents: f[1].split(' ').filter(|p| !p.is_empty()).map(String::from).collect(),
            author: f[2].into(),
            time: f[3].parse().unwrap_or(0),
            refs: parse_decoration(f[4]),
            subject: f[5].into(),
            email: f.get(6).map(|s| s.to_string()).unwrap_or_default(),
            ..Default::default()
        });
    }
    out
}

/// `git status --porcelain=v1 -z -b` を読む。
pub fn parse_status(s: &str) -> RepoStatus {
    let mut st = RepoStatus::default();
    let mut it = s.split('\0');
    while let Some(tok) = it.next() {
        if let Some(h) = tok.strip_prefix("## ") {
            if let Some(b) = h.strip_prefix("No commits yet on ").or_else(|| h.strip_prefix("Initial commit on ")) {
                st.no_commits = true;
                st.branch = b.into();
                continue;
            }
            if h.starts_with("HEAD (no branch)") {
                st.detached = true;
                st.branch = "HEAD".into();
                continue;
            }
            let (mut head, track) = match h.find(" [") {
                Some(i) => (&h[..i], &h[i + 2..]),
                None => (h, ""),
            };
            if let Some(i) = head.find("...") {
                st.upstream = head[i + 3..].into();
                head = &head[..i];
            }
            st.branch = head.into();
            let num = |key: &str| {
                track.find(key).map(|i| {
                    track[i + key.len()..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0)
                })
            };
            st.ahead = num("ahead ").unwrap_or(0);
            st.behind = num("behind ").unwrap_or(0);
            st.gone = track.contains("gone");
            continue;
        }
        let chars: Vec<char> = tok.chars().collect();
        if chars.len() < 4 {
            continue;
        }
        let (x, y) = (chars[0], chars[1]);
        let path: String = chars[3..].iter().collect();
        let orig = if matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C') {
            it.next().unwrap_or("").to_string()
        } else {
            String::new()
        };
        let conflicted = x == 'U' || y == 'U' || (x == 'A' && y == 'A') || (x == 'D' && y == 'D');
        st.files.push(FileChange { x, y, path, orig, conflicted });
    }
    st
}

/// リポジトリの状態を読む。`full` が false なら status だけ。
/// 各コミットの +N −N（`git log --shortstat`）。履歴が大きいと数秒かかる。
/// `skip` 件目から `n` 件ぶんを、小さな範囲に割って、並列に読む。
pub fn load_commit_stats(path: &Path, skip: usize, n: usize) -> std::collections::HashMap<String, (u32, u32)> {
    // 40 件ずつに分けて、同時に走らせるのは 3 つまで（全部を一度に走らせると、CPU とディスクを取り合って、画面が重くなる）
    const CHUNK: usize = 40;
    const PARALLEL: usize = 3;
    let mut ranges = Vec::new();
    let mut at = skip;
    while at < skip + n {
        let len = CHUNK.min(skip + n - at);
        ranges.push((at, len));
        at += len;
    }
    let mut out = std::collections::HashMap::new();
    for wave in ranges.chunks(PARALLEL) {
        let handles: Vec<_> = wave
            .iter()
            .map(|&(from, len)| {
                let p = path.to_path_buf();
                thread::spawn(move || {
                    let (sk, nn) = (from.to_string(), len.to_string());
                    run_git(&p, &["log", "--exclude=refs/stash", "--all", "--topo-order", "--skip", &sk, "-n", &nn, "--shortstat", "--no-renames", "--format=%x1e%H"])
                })
            })
            .collect();
        for h in handles {
            let r = h.join().unwrap_or_default();
            for chunk in r.out.split('\x1e').filter(|c| !c.trim().is_empty()) {
                let mut lines = chunk.lines();
                let Some(hash) = lines.next().map(str::trim) else { continue };
                let (mut a, mut b) = (0u32, 0u32);
                for l in lines {
                    for part in l.split(',') {
                        let part = part.trim();
                        let n: u32 = part.split_whitespace().next().and_then(|x| x.parse().ok()).unwrap_or(0);
                        if part.contains("insertion") {
                            a = n;
                        } else if part.contains("deletion") {
                            b = n;
                        }
                    }
                }
                out.insert(hash.to_string(), (a, b));
            }
        }
    }
    out
}

pub fn load_repo(path: &Path, n_commits: usize, full: bool) -> Result<RepoData, String> {
    let p = path.to_path_buf();
    let n = n_commits.to_string();
        let spawn = |args: Vec<String>| {
        let p = p.clone();
        thread::spawn(move || {
            let a: Vec<&str> = args.iter().map(String::as_str).collect();
            run_git(&p, &a)
        })
    };
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let h_status = spawn(s(&["status", "--porcelain=v1", "-z", "-b"]));
    let h_dir = spawn(s(&["rev-parse", "--absolute-git-dir"]));
    let h_stat = spawn(s(&["diff", "--numstat", "--no-renames", "--no-ext-diff", "HEAD"]));
    let h_full = full.then(|| {
        (
            spawn(vec![
                "log".into(), "--exclude=refs/stash".into(), "--all".into(), "--topo-order".into(), "-n".into(), n,
                "--format=%H%x1f%P%x1f%an%x1f%at%x1f%D%x1f%s%x1f%ae%x1e".into(),
            ]),
            spawn(s(&[
                "for-each-ref", "--format=%(refname)%1f%(upstream:short)%1f%(HEAD)%1f%(committerdate:unix)",
                "refs/heads", "refs/remotes", "refs/tags",
            ])),
            spawn(s(&["stash", "list", "--format=%gd%x1f%s"])),
            spawn(s(&["remote"])),
        )
    });
    let rs = h_status.join().unwrap_or_default();
    let rd = h_dir.join().unwrap_or_default();
    let rst = h_stat.join().unwrap_or_default();
    let full_res = h_full.map(|(a, b, c, d)| {
        (a.join().unwrap_or_default(), b.join().unwrap_or_default(), c.join().unwrap_or_default(), d.join().unwrap_or_default())
    });
    if !rd.ok() {
        let e = rd.err.trim();
        return Err(if e.is_empty() { "Git リポジトリを開けませんでした".into() } else { e.into() });
    }
    let mut d = RepoData { git_dir: rd.out.trim().into(), status: parse_status(&rs.out), max_lanes: 1, ..Default::default() };
    let g = Path::new(&d.git_dir);
    for line in rst.out.lines() {
        let mut f = line.splitn(3, '\t');
        if let (Some(a), Some(b), Some(p)) = (f.next(), f.next(), f.next()) {
            if let (Ok(a), Ok(b)) = (a.parse(), b.parse()) {
                d.stats.insert(p.to_string(), (a, b));
            }
        }
    }
    d.status.rebasing = g.join("rebase-merge").exists() || g.join("rebase-apply").exists();
    d.status.merging = g.join("MERGE_HEAD").exists();
    d.status.picking = g.join("CHERRY_PICK_HEAD").exists();
    d.status.reverting = g.join("REVERT_HEAD").exists();
    let Some((rl, rr, rt, rm)) = full_res else { return Ok(d) };
    d.commits = parse_log(&rl.out);
    d.max_lanes = graph::layout(&mut d.commits);
    for line in rr.out.lines() {
        let f: Vec<&str> = line.split('\x1f').collect();
        if f.len() < 3 {
            continue;
        }
        let (name, kind) = if let Some(n) = f[0].strip_prefix("refs/heads/") {
            (n, RefKind::Local)
        } else if let Some(n) = f[0].strip_prefix("refs/remotes/") {
            if n.ends_with("/HEAD") {
                continue;
            }
            (n, RefKind::Remote)
        } else if let Some(n) = f[0].strip_prefix("refs/tags/") {
            (n, RefKind::Tag)
        } else {
            continue;
        };
        d.branches.push(BranchInfo {
            name: name.into(),
            upstream: f[1].into(),
            head: f[2] == "*",
            kind,
            time: f.get(3).and_then(|t| t.parse().ok()).unwrap_or(0),
        });
    }
    // 「feature/x」のようなローカルのブランチ名を、リモートと取り違えていたら直す。
    for c in &mut d.commits {
        for r in &mut c.refs {
            if r.kind == RefKind::Remote
                && d.branches.iter().any(|b| b.kind == RefKind::Local && b.name == r.name)
            {
                r.kind = RefKind::Local;
            }
        }
    }
    for line in rt.out.lines() {
        if let Some((a, b)) = line.split_once('\x1f') {
            d.stashes.push(StashInfo { reference: a.into(), subject: b.into() });
        }
    }
    d.remotes = rm.out.lines().map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect();
    Ok(d)
}

const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// コミットの情報（作者・日時・メッセージ・変更ファイル）。git を 2 つ同時に走らせる（情報と、親との差のファイル一覧）。
/// 親は、情報に入れた `%P` の先頭（最初の親）。親が無い（最初の）コミットだけ、あとで空の木と比べ直す。
pub fn load_commit_detail(path: &Path, hash: &str) -> Option<CommitDetail> {
    let parent_spec = format!("{hash}^");
    let (info, guess) = thread::scope(|s| {
        let a = s.spawn(|| run_git(path, &["show", "-s", "--format=%an%x1f%ae%x1f%at%x1f%P%x1f%B", hash]));
        let b = s.spawn(|| run_git(path, &["diff", "--name-status", "-M", "-z", "--no-ext-diff", &parent_spec, hash]));
        (a.join().ok(), b.join().ok())
    });
    let info = info?;
    if !info.ok() {
        return None;
    }
    let f: Vec<&str> = info.out.split('\x1f').collect();
    if f.len() < 5 {
        return None;
    }
    let parent = f[3].split(' ').next().unwrap_or("").to_string();
    let files = match guess {
        Some(g) if g.ok() && !parent.is_empty() => g,
        _ => run_git(path, &["diff", "--name-status", "-M", "-z", "--no-ext-diff", if parent.is_empty() { EMPTY_TREE } else { parent.as_str() }, hash]),
    };
    let mut d = CommitDetail {
        hash: hash.into(),
        author: f[0].into(),
        email: f[1].into(),
        date: format_datetime(f[2].parse().unwrap_or(0)),
        message: f[4..].join("\x1f").trim().into(),
        parent,
        files: Vec::new(),
    };
    let mut it = files.out.split('\0');
    while let Some(st) = it.next() {
        let Some(c) = st.chars().next() else { continue };
        let mut e = FileEntry { st: c, ..Default::default() };
        if matches!(c, 'R' | 'C') {
            e.orig = it.next().unwrap_or("").into();
        }
        e.path = it.next().unwrap_or("").into();
        d.files.push(e);
    }
    Some(d)
}

/// コミットの 1 つのファイルの差分（親との差。最初のコミットは空の木との差）。
pub fn load_commit_file_diff(path: &Path, d: &CommitDetail, file: &str, ignore_ws: bool) -> Vec<DiffLine> {
    let base = if d.parent.is_empty() { EMPTY_TREE } else { d.parent.as_str() };
    let mut a = vec!["diff", "--no-ext-diff"];
    if ignore_ws {
        a.push("-w");
    }
    a.extend([base, d.hash.as_str(), "--", file]);
    parse_diff(&run_git(path, &a).out, 5000)
}

/// コミットの情報と、最初のファイルの差分を、まとめて読む（切り替えて すぐ全部を出せるように）。
pub fn load_commit_bundle(path: &Path, hash: &str, ignore_ws: bool) -> Option<(CommitDetail, Vec<DiffLine>)> {
    let d = load_commit_detail(path, hash)?;
    let lines = d.files.first().map(|f| load_commit_file_diff(path, &d, &f.path, ignore_ws)).unwrap_or_default();
    Some((d, lines))
}

/// unified diff を行ごとに分ける。`max_lines` を超えたら打ち切る。
pub fn parse_diff(diff: &str, max_lines: usize) -> Vec<DiffLine> {
    let mut out = Vec::new();
    let (mut in_hunk, mut old_no, mut new_no) = (false, 0u32, 0u32);
    let note = |t: &str| DiffLine { kind: DiffKind::Note, old_no: 0, new_no: 0, text: t.into() };
    for raw in diff.lines() {
        if out.len() >= max_lines {
            out.push(note("…（長いのでここから先は表示していません）"));
            break;
        }
        if raw.starts_with("@@") {
            in_hunk = true;
            // @@ -a,b +c,d @@ 見出し
            let num = |c: char| {
                raw.find(c).map(|i| raw[i + 1..].chars().take_while(|x| x.is_ascii_digit()).collect::<String>().parse().unwrap_or(0))
            };
            old_no = num('-').unwrap_or(0);
            new_no = num('+').unwrap_or(0);
            out.push(DiffLine { kind: DiffKind::Hunk, old_no: 0, new_no: 0, text: raw.into() });
            continue;
        }
        if !in_hunk {
            if raw.starts_with("Binary files") || raw.starts_with("GIT binary patch") {
                out.push(note("バイナリ ファイルです（中身は表示しません）"));
            }
            continue;
        }
        let skip = raw.chars().next().map_or(0, |c| c.len_utf8());
        let text: String = raw[skip..].replace('\t', "    ");
        let line = match raw.chars().next() {
            Some('+') => {
                new_no += 1;
                DiffLine { kind: DiffKind::Add, old_no: 0, new_no: new_no - 1, text }
            }
            Some('-') => {
                old_no += 1;
                DiffLine { kind: DiffKind::Del, old_no: old_no - 1, new_no: 0, text }
            }
            Some('\\') => note("改行コードが末尾にありません"),
            _ => {
                old_no += 1;
                new_no += 1;
                DiffLine { kind: DiffKind::Context, old_no: old_no - 1, new_no: new_no - 1, text }
            }
        };
        out.push(line);
    }
    out
}

pub fn format_datetime(t: i64) -> String {
    let (y, mo, d, h, mi) = civil_local(t);
    format!("{y:04}/{mo:02}/{d:02} {h:02}:{mi:02}")
}

/// 「たった今」「3 分前」のような相対表記。`now` は UNIX 秒。
pub fn format_rel_time(t: i64, now: i64) -> String {
    let d = now - t;
    if d < 60 {
        return "たった今".into();
    }
    if d < 3600 {
        return format!("{} 分前", d / 60);
    }
    if d < 86400 {
        return format!("{} 時間前", d / 3600);
    }
    if d < 86400 * 7 {
        return format!("{} 日前", d / 86400);
    }
    let (y, mo, da, _, _) = civil_local(t);
    let (ny, ..) = civil_local(now);
    if y == ny { format!("{mo}/{da}") } else { format!("{y}/{mo}/{da}") }
}

/// UNIX 秒を（日本時間 UTC+9 固定ではなく）OS のローカル時刻に直すのは標準では難しい。
/// 当面は UTC からの差を `KGIT_TZ_OFFSET_MIN` か、既定の +9 時間で足す。
fn civil_local(t: i64) -> (i64, u32, u32, u32, u32) {
    let off: i64 = std::env::var("KGIT_TZ_OFFSET_MIN").ok().and_then(|s| s.parse().ok()).unwrap_or(540) * 60;
    let t = t + off;
    let days = t.div_euclid(86400);
    let secs = t.rem_euclid(86400);
    // Howard Hinnant の civil_from_days
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d, (secs / 3600) as u32, (secs % 3600 / 60) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoration() {
        let v = parse_decoration("HEAD -> main, origin/main, origin/HEAD, tag: v1");
        assert_eq!(v.len(), 3);
        assert!(v[0].head && v[0].kind == RefKind::Local);
        assert_eq!(v[1].kind, RefKind::Remote);
        assert_eq!(v[2].kind, RefKind::Tag);
    }

    #[test]
    fn status_branch_and_files() {
        let s = "## main...origin/main [ahead 2, behind 1]\0 M a.txt\0R  new.txt\0old.txt\0?? u.txt\0UU c.txt\0";
        let st = parse_status(s);
        assert_eq!((st.branch.as_str(), st.upstream.as_str(), st.ahead, st.behind), ("main", "origin/main", 2, 1));
        assert_eq!(st.files.len(), 4);
        assert!(st.files[0].unstaged() && !st.files[0].staged());
        assert_eq!(st.files[1].orig, "old.txt");
        assert!(st.files[2].untracked());
        assert_eq!(st.conflict_count(), 1);
    }

    #[test]
    fn diff_line_numbers() {
        let d = parse_diff("diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -3,2 +3,2 @@\n a\n-b\n+c\n", 100);
        assert_eq!(d.len(), 4);
        assert_eq!((d[1].old_no, d[1].new_no), (3, 3));
        assert_eq!(d[2].kind, DiffKind::Del);
        assert_eq!((d[2].old_no, d[3].new_no), (4, 4));
    }

    #[test]
    fn dates() {
        // 2026-12-15 00:00:00 UTC = 1797292800。+9 時間で 09:00
        assert_eq!(format_datetime(1797292800), "2026/12/15 09:00");
        assert_eq!(format_rel_time(100, 130), "たった今");
        assert_eq!(format_rel_time(0, 7200), "2 時間前");
    }
}
