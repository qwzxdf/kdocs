//! 競合マーカー（<<<<<<< / ======= / >>>>>>>）を読んで、1 つずつ解決するための形にする。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Unresolved,
    Ours,
    Theirs,
    /// 手元（ours）→ 相手（theirs）の順に両方
    Both,
    /// 相手 → 手元の順に両方
    BothReverse,
}

#[derive(Debug, Clone)]
pub enum Segment {
    Text(String),
    Conflict { ours: String, theirs: String, ours_label: String, theirs_label: String, choice: Choice },
}

fn marker(line: &str, c: char) -> bool {
    let t = line.trim_end_matches(['\r', '\n']);
    t.len() >= 7 && t.chars().take(7).all(|x| x == c) && t[7..].chars().next().is_none_or(|x| x == ' ')
}

/// 競合マーカーを含むファイルの中身を、区間に分ける。行末（\r\n）は保つ。
pub fn parse(text: &str) -> Vec<Segment> {
    let mut segs = Vec::new();
    let mut cur = String::new();
    let mut it = text.split_inclusive('\n').peekable();
    while let Some(line) = it.next() {
        if marker(line, '<') {
            let ours_label = line.trim_end().get(8..).unwrap_or("").to_string();
            let (mut ours, mut theirs) = (String::new(), String::new());
            let mut in_theirs = false;
            let mut in_base = false;
            let mut theirs_label = String::new();
            let mut closed = false;
            for l in it.by_ref() {
                if marker(l, '|') {
                    in_base = true; // diff3 の共通の祖先は捨てる
                } else if marker(l, '=') {
                    in_theirs = true;
                    in_base = false;
                } else if marker(l, '>') {
                    theirs_label = l.trim_end().get(8..).unwrap_or("").to_string();
                    closed = true;
                    break;
                } else if in_base {
                } else if in_theirs {
                    theirs += l;
                } else {
                    ours += l;
                }
            }
            if closed {
                if !cur.is_empty() {
                    segs.push(Segment::Text(std::mem::take(&mut cur)));
                }
                segs.push(Segment::Conflict { ours, theirs, ours_label, theirs_label, choice: Choice::Unresolved });
                continue;
            }
            // 閉じていないマーカーは、ただの本文として残す
            cur += line;
            cur += &ours;
            cur += &theirs;
            continue;
        }
        cur += line;
    }
    if !cur.is_empty() {
        segs.push(Segment::Text(cur));
    }
    segs
}

pub fn conflict_count(segs: &[Segment]) -> usize {
    segs.iter().filter(|s| matches!(s, Segment::Conflict { .. })).count()
}

pub fn unresolved_count(segs: &[Segment]) -> usize {
    segs.iter().filter(|s| matches!(s, Segment::Conflict { choice: Choice::Unresolved, .. })).count()
}

fn with_nl(s: &str) -> String {
    if s.is_empty() || s.ends_with('\n') { s.to_string() } else { format!("{s}\n") }
}

/// 選択に従って、解決後の本文を作る。未解決の競合はマーカーつきでそのまま残す。
pub fn build(segs: &[Segment]) -> String {
    let mut o = String::new();
    for s in segs {
        match s {
            Segment::Text(t) => o += t,
            Segment::Conflict { ours, theirs, ours_label, theirs_label, choice } => match choice {
                Choice::Ours => o += ours,
                Choice::Theirs => o += theirs,
                Choice::Both => {
                    o += &with_nl(ours);
                    o += theirs;
                }
                Choice::BothReverse => {
                    o += &with_nl(theirs);
                    o += ours;
                }
                Choice::Unresolved => {
                    o += &format!("<<<<<<< {ours_label}\n{}=======\n{}>>>>>>> {theirs_label}\n", with_nl(ours), with_nl(theirs));
                }
            },
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "a\n<<<<<<< HEAD\nours1\n=======\ntheirs1\ntheirs2\n>>>>>>> feature\nz\n";

    #[test]
    fn parse_and_resolve() {
        let mut v = parse(SRC);
        assert_eq!((v.len(), conflict_count(&v), unresolved_count(&v)), (3, 1, 1));
        assert_eq!(build(&v), SRC);
        if let Segment::Conflict { choice, .. } = &mut v[1] {
            *choice = Choice::Both;
        }
        assert_eq!(build(&v), "a\nours1\ntheirs1\ntheirs2\nz\n");
        if let Segment::Conflict { choice, .. } = &mut v[1] {
            *choice = Choice::Theirs;
        }
        assert_eq!(build(&v), "a\ntheirs1\ntheirs2\nz\n");
    }

    #[test]
    fn diff3_base_is_dropped_and_crlf_kept() {
        let s = "<<<<<<< a\r\nx\r\n||||||| base\r\nb\r\n=======\r\ny\r\n>>>>>>> b\r\n";
        let mut v = parse(s);
        if let Segment::Conflict { ours, theirs, choice, .. } = &mut v[0] {
            assert_eq!((ours.as_str(), theirs.as_str()), ("x\r\n", "y\r\n"));
            *choice = Choice::Ours;
        }
        assert_eq!(build(&v), "x\r\n");
    }
}
