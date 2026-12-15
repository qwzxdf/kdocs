//! コミットグラフのレーン割り当て。
use crate::types::{Commit, GraphSeg};

struct Lane {
    hash: String,
    color: usize,
}

/// 各コミットに、描く線分（`segs`）と、丸を置く列を決める。戻り値は最大のレーン数。
pub fn layout(cs: &mut [Commit]) -> usize {
    let mut lanes: Vec<Lane> = Vec::new();
    let mut next_color = 0usize;
    let mut max_lanes = 1usize;

    fn first_empty(lanes: &mut Vec<Lane>) -> usize {
        if let Some(i) = lanes.iter().position(|l| l.hash.is_empty()) {
            return i;
        }
        lanes.push(Lane { hash: String::new(), color: 0 });
        lanes.len() - 1
    }

    for c in cs.iter_mut() {
        c.segs.clear();
        let mine: Vec<usize> =
            lanes.iter().enumerate().filter(|(_, l)| l.hash == c.hash).map(|(i, _)| i).collect();
        let (col, color) = if mine.is_empty() {
            let col = first_empty(&mut lanes);
            let color = next_color;
            next_color += 1;
            (col, color)
        } else {
            (mine[0], lanes[mine[0]].color)
        };
        // 素通りするレーン
        for (i, l) in lanes.iter().enumerate() {
            if !l.hash.is_empty() && l.hash != c.hash {
                c.segs.push(GraphSeg { x0: i as i16, x1: i as i16, y0: 0, y1: 2, color: (l.color % 8) as u8 });
            }
        }
        // このコミットに向かうレーン
        for &i in &mine {
            c.segs.push(GraphSeg { x0: i as i16, x1: col as i16, y0: 0, y1: 1, color: (lanes[i].color % 8) as u8 });
        }
        for &i in &mine {
            lanes[i].hash.clear();
        }
        // 親へ向かう線
        let parents = c.parents.clone();
        for (p, ph) in parents.iter().enumerate() {
            if let Some(j) = lanes.iter().position(|l| &l.hash == ph) {
                c.segs.push(GraphSeg { x0: col as i16, x1: j as i16, y0: 1, y1: 2, color: (lanes[j].color % 8) as u8 });
            } else {
                let (k, cc) = if p == 0 {
                    (col, color)
                } else {
                    let k = first_empty(&mut lanes);
                    let cc = next_color;
                    next_color += 1;
                    (k, cc)
                };
                if k >= lanes.len() {
                    lanes.resize_with(k + 1, || Lane { hash: String::new(), color: 0 });
                }
                lanes[k] = Lane { hash: ph.clone(), color: cc };
                c.segs.push(GraphSeg { x0: col as i16, x1: k as i16, y0: 1, y1: 2, color: (cc % 8) as u8 });
            }
        }
        c.col = col;
        c.col_color = (color % 8) as u8;
        while lanes.last().is_some_and(|l| l.hash.is_empty()) {
            lanes.pop();
        }
        max_lanes = max_lanes.max(lanes.len()).max(col + 1);
        for s in &c.segs {
            max_lanes = max_lanes.max(s.x0.max(s.x1) as usize + 1);
        }
    }
    max_lanes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(h: &str, parents: &[&str]) -> Commit {
        Commit { hash: h.into(), parents: parents.iter().map(|s| s.to_string()).collect(), ..Default::default() }
    }

    #[test]
    fn linear_history_uses_one_lane() {
        let mut v = vec![c("c", &["b"]), c("b", &["a"]), c("a", &[])];
        assert_eq!(layout(&mut v), 1);
        assert!(v.iter().all(|x| x.col == 0));
    }

    #[test]
    fn merge_uses_two_lanes_and_rejoins() {
        // m（a と b のマージ）→ b → a
        let mut v = vec![c("m", &["a", "b"]), c("b", &["a"]), c("a", &[])];
        assert_eq!(layout(&mut v), 2);
        assert_eq!(v[0].col, 0);
        assert_eq!(v[1].col, 1);
        assert_eq!(v[2].col, 0);
    }
}
