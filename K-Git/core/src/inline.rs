//! 差分をそのまま編集するための、画面の行とファイルの行の対応づけ。UI に依存しない。
//!
//! 差分に出ている行（文脈と追加）はファイルの行とつながっていて書き換えられる。
//! 削除された行と見出しは見せるだけの行（Ghost）。差分に出ていない行は「隠れている行」で、編集の対象にしない。
use crate::types::{DiffKind, DiffLine};

#[derive(Debug, Clone)]
pub enum Row {
    /// ファイルの `line` 行目（0 始まり）。`old_no` は元の行番号（追加した行は 0）
    Line { line: usize, old_no: u32, add: bool },
    /// 見せるだけの行（削除・見出し・注記）
    Ghost(DiffLine),
}

/// 画面の 1 行。値は Row の番号。`full` は左右にまたがる行（左右に並べないときは全部これ）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vis {
    pub left: Option<usize>,
    pub right: Option<usize>,
    pub full: Option<usize>,
}

/// 差分とファイルの行から対応を作る。中身が食い違うとき（差分のあとでファイルが変わった など）は None。
pub fn build(diff: &[DiffLine], lines: &[&str]) -> Option<Vec<Row>> {
    let mut out = Vec::with_capacity(diff.len());
    for d in diff {
        match d.kind {
            DiffKind::Context | DiffKind::Add => {
                let line = (d.new_no as usize).checked_sub(1)?;
                let now = lines.get(line)?;
                // 差分の側は、タブを空白 4 つに直し、改行の \r を落としてある。BOM は 1 行目に残る
                let shown = now.strip_suffix('\r').unwrap_or(now).replace('\t', "    ");
                let want = if line == 0 { d.text.trim_start_matches('\u{feff}') } else { d.text.as_str() };
                if shown != want {
                    return None;
                }
                out.push(Row::Line { line, old_no: d.old_no, add: d.kind == DiffKind::Add });
            }
            _ => out.push(Row::Ghost(d.clone())),
        }
    }
    out.iter().any(|r| matches!(r, Row::Line { .. })).then_some(out)
}

/// 見えているファイルの行（上から順）。
pub fn visible(rows: &[Row]) -> Vec<usize> {
    rows.iter().filter_map(|r| if let Row::Line { line, .. } = r { Some(*line) } else { None }).collect()
}

/// `first` 行目から始まる `old` を `new` に書き換えたあとの対応を返す。隠れている行にかかる編集なら None。
pub fn edit(rows: &[Row], first: usize, old: &[&str], new: &[&str]) -> Option<Vec<Row>> {
    let pos = |n: usize| rows.iter().position(|r| matches!(r, Row::Line { line, .. } if *line == n));
    let last = first + old.len().checked_sub(1)?;
    let (i0, i1) = (pos(first)?, pos(last)?);
    let mid = &rows[i0..=i1];
    let count = mid.iter().filter(|r| matches!(r, Row::Line { .. })).count();
    if count != old.len() || mid.iter().any(|r| matches!(r, Row::Ghost(d) if d.kind == DiffKind::Hunk)) {
        return None;
    }
    // 前後の変わらない行は、そのまま残す
    let max = old.len().min(new.len());
    let pre = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suf = old.iter().rev().zip(new.iter().rev()).take(max - pre).take_while(|(a, b)| a == b).count();
    let shift = |line: usize| line + new.len() - old.len();

    let mut out: Vec<Row> = rows[..i0].to_vec();
    let (mut dels, mut tail) = (Vec::new(), Vec::new());
    for r in mid {
        match r {
            Row::Line { line, .. } if *line < first + pre => out.push(r.clone()),
            Row::Line { line, old_no, add } if *line >= first + old.len() - suf => tail.push(Row::Line { line: shift(*line), old_no: *old_no, add: *add }),
            // 元からある行を書き換えたら、元の中身を削除の行として残す
            Row::Line { line, old_no, add: false } => {
                let t = old[*line - first];
                let text = t.strip_suffix('\r').unwrap_or(t).replace('\t', "    ");
                dels.push(Row::Ghost(DiffLine { kind: DiffKind::Del, old_no: *old_no, new_no: 0, text }));
            }
            Row::Line { .. } => {}
            Row::Ghost(_) if !tail.is_empty() => tail.push(r.clone()),
            Row::Ghost(_) if dels.is_empty() && out.len() > i0 && last_line(&out) + 1 < first + pre => out.push(r.clone()),
            Row::Ghost(_) => dels.push(r.clone()),
        }
    }
    out.extend(dels);
    out.extend((first + pre..first + new.len() - suf).map(|line| Row::Line { line, old_no: 0, add: true }));
    out.extend(tail);
    out.extend(rows[i1 + 1..].iter().map(|r| match r {
        Row::Line { line, old_no, add } => Row::Line { line: shift(*line), old_no: *old_no, add: *add },
        g => g.clone(),
    }));
    Some(out)
}

fn last_line(rows: &[Row]) -> usize {
    rows.iter().rev().find_map(|r| if let Row::Line { line, .. } = r { Some(*line) } else { None }).unwrap_or(0)
}

/// 画面の行を組み立てる。`split` なら、続いた削除と、そのすぐ後ろの追加を同じ高さに並べる。
pub fn layout(rows: &[Row], split: bool) -> Vec<Vis> {
    let full = |i| Vis { left: None, right: None, full: Some(i) };
    if !split {
        return (0..rows.len()).map(full).collect();
    }
    let is_del = |i: usize| matches!(rows.get(i), Some(Row::Ghost(d)) if d.kind == DiffKind::Del);
    let is_add = |i: usize| matches!(rows.get(i), Some(Row::Line { add: true, .. }));
    let mut out = Vec::new();
    let mut i = 0;
    while i < rows.len() {
        if is_del(i) || is_add(i) {
            let d0 = i;
            while is_del(i) {
                i += 1;
            }
            let a0 = i;
            while is_add(i) {
                i += 1;
            }
            let (nd, na) = (a0 - d0, i - a0);
            for k in 0..nd.max(na) {
                out.push(Vis { left: (k < nd).then_some(d0 + k), right: (k < na).then_some(a0 + k), full: None });
            }
        } else {
            out.push(if matches!(rows[i], Row::Line { .. }) { Vis { left: Some(i), right: Some(i), full: None } } else { full(i) });
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse_diff;

    // 元は a b c d … / b を B に変え、離れた所に z を足した差分
    const DIFF: &str = "@@ -1,3 +1,3 @@\n a\n-b\n+B\n c\n@@ -10,2 +10,3 @@\n j\n+\tz\n k\n";
    const TEXT: &str = "a\nB\nc\nd\ne\nf\ng\nh\ni\nj\n\tz\nk\n";

    fn show(rows: &[Row]) -> String {
        rows.iter()
            .map(|r| match r {
                Row::Line { line, add, .. } => format!("{}{line}", if *add { "+" } else { "=" }),
                Row::Ghost(d) if d.kind == DiffKind::Del => format!("-{}", d.text),
                Row::Ghost(_) => "@".into(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn rows() -> Vec<Row> {
        build(&parse_diff(DIFF, 100), &TEXT.split('\n').collect::<Vec<_>>()).unwrap()
    }

    #[test]
    fn builds_and_rejects_stale() {
        assert_eq!(show(&rows()), "@ =0 -b +1 =2 @ =9 +10 =11");
        let changed = TEXT.replace('B', "X");
        assert!(build(&parse_diff(DIFF, 100), &changed.split('\n').collect::<Vec<_>>()).is_none());
        assert!(build(&parse_diff(DIFF, 100), &["a"]).is_none());
    }

    #[test]
    fn crlf_and_bom() {
        let d = parse_diff("@@ -0,0 +1,2 @@\n+\u{feff}a\n+b\n", 10);
        assert_eq!(show(&build(&d, &["a\r", "b"]).unwrap()), "@ +0 +1");
    }

    #[test]
    fn edits() {
        let r = rows();
        // 文脈の行を書き換えると、元の中身が削除の行になる
        assert_eq!(show(&edit(&r, 2, &["c"], &["cc"]).unwrap()), "@ =0 -b +1 -c +2 @ =9 +10 =11");
        // 追加した行の書き換えは、追加のまま
        assert_eq!(show(&edit(&r, 1, &["B"], &["BB"]).unwrap()), "@ =0 -b +1 =2 @ =9 +10 =11");
        // 行末で改行すると、下の行の番号がずれる
        assert_eq!(show(&edit(&r, 0, &["a"], &["a", ""]).unwrap()), "@ =0 +1 -b +2 =3 @ =10 +11 =12");
        // 行をつなぐ
        assert_eq!(show(&edit(&r, 0, &["a", "B"], &["aB"]).unwrap()), "@ -a -b +0 =1 @ =8 +9 =10");
        // 追加した行を消す
        assert_eq!(show(&edit(&r, 9, &["j", "\tz"], &["j"]).unwrap()), "@ =0 -b +1 =2 @ =9 =10");
    }

    #[test]
    fn hidden_lines_are_protected() {
        let r = rows();
        assert!(edit(&r, 2, &["c", "d"], &["cd"]).is_none());
        assert!(edit(&r, 8, &["i", "j"], &["ij"]).is_none());
        assert!(edit(&r, 2, &["c", "d", "e", "f", "g", "h", "i", "j"], &[""]).is_none());
    }

    #[test]
    fn split_layout() {
        let r = rows();
        let v = layout(&r, true);
        assert_eq!(v.len(), 8);
        assert_eq!(v[2], Vis { left: Some(2), right: Some(3), full: None });
        assert_eq!(v[6], Vis { left: None, right: Some(7), full: None });
        assert_eq!(layout(&r, false).len(), r.len());
    }
}
