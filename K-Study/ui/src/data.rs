//! 画面に出す数字を、`kstudy-store` から集める。画面の部品とは分けてあるので、単体でテストできる。

use kstudy_store::{Goal, Material, Store};

const DAY_MS: i64 = 86_400_000;

/// 画面 1 枚ぶんの数字。
#[derive(Debug, Clone, Default)]
pub struct Overview {
    /// 今日の合計（ミリ秒）。
    pub today_ms: i64,
    /// 今日の目標。0 なら未設定。
    pub goal_ms: i64,
    /// 週の目標。0 なら未設定。
    pub week_goal_ms: i64,
    /// 連続日数。
    pub streak: i64,
    /// 直近 7 日（古い順、最後が今日）の合計と、その曜日（0=月）。
    pub week: Vec<(i64, i64)>,
    /// 今週（月曜から）の合計。
    pub this_week_ms: i64,
    /// 先週（前の月曜から 7 日）の合計。比べるため。
    pub last_week_ms: i64,
    /// 直近 18 週ぶんのヒートマップ。列＝週（古い順）、行＝曜日（月〜日）。未来の日は -1。
    pub heat: Vec<[i64; 7]>,
    /// 直近 30 日のプロジェクト別（多い順）。
    pub projects: Vec<(String, i64)>,
    pub materials: Vec<Material>,
    /// 全期間の合計。
    pub total_ms: i64,
}

/// 月曜を 0 とした曜日。1970-01-01（木曜）が基準。
pub fn weekday(day: i64) -> i64 {
    (day + 3).rem_euclid(7)
}

/// 1970-01-01 からの日数 → （年、月、日）。うるう年も含めた、普通のカレンダー（Howard Hinnant の方法）。
pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (yoe + era * 400 + if m <= 2 { 1 } else { 0 }) as i32;
    (y, m, d)
}

/// （年、月、日）→ 1970-01-01 からの日数。
pub fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m as i64 - 3 } else { m as i64 + 9 };
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// その月の日数。
pub fn month_len(y: i32, m: u32) -> u32 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    (days_from_civil(ny, nm, 1) - days_from_civil(y, m, 1)) as u32
}

pub fn load(store: &Store, now_ms: i64, tz: i64) -> Overview {
    let today = (now_ms + tz).div_euclid(DAY_MS);
    let day_start = |d: i64| d * DAY_MS - tz;
    let mut o = Overview::default();

    let from = day_start(today - 18 * 7 - 7);
    let totals = store.daily_totals(from, day_start(today + 1), tz).unwrap_or_default();
    let at = |d: i64| totals.iter().find(|t| t.day == d).map_or(0, |t| t.counted_ms);

    o.today_ms = at(today);
    o.week = (0..7).map(|i| (today - 6 + i, at(today - 6 + i))).map(|(d, ms)| (weekday(d), ms)).collect();

    let monday = today - weekday(today);
    o.this_week_ms = (monday..=today).map(at).sum();
    o.last_week_ms = (monday - 7..monday).map(at).sum();

    // 18 週。いちばん右の列が今週。
    for w in (0..18).rev() {
        let mut col = [0i64; 7];
        for (r, cell) in col.iter_mut().enumerate() {
            let d = monday - w * 7 + r as i64;
            *cell = if d > today { -1 } else { at(d) };
        }
        o.heat.push(col);
    }

    o.streak = store.streak(now_ms, tz, 60_000).unwrap_or(0);
    o.goal_ms = store.goal("daily").ok().flatten().map_or(0, |g: Goal| g.target_ms);
    o.week_goal_ms = store.goal("weekly").ok().flatten().map_or(0, |g: Goal| g.target_ms);
    o.projects = store
        .totals_by_project(day_start(today - 29), day_start(today + 1))
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, _)| !name.is_empty())
        .take(6)
        .collect();
    o.materials = store.materials().unwrap_or_default();
    o.total_ms = store.daily_totals(0, day_start(today + 1), tz).unwrap_or_default().iter().map(|t| t.counted_ms).sum();
    o
}

/// ヒートマップの濃さ（0〜4）。未来の日（-1）は 0 を返さず呼ばない前提。
pub fn heat_level(ms: i64) -> usize {
    match ms {
        i64::MIN..=0 => 0,
        1..=1_800_000 => 1,   // 30 分まで
        1_800_001..=7_200_000 => 2, // 2 時間まで
        7_200_001..=14_400_000 => 3, // 4 時間まで
        _ => 4,
    }
}

/// 「1時間05分」のような表示。
pub fn hm(ms: i64) -> String {
    let m = ms.max(0) / 60_000;
    if m >= 60 { format!("{}時間{:02}分", m / 60, m % 60) } else { format!("{}分", m) }
}

/// 秒まで出す形（計測中の、動いている数字用）。
pub fn hms(ms: i64) -> String {
    let sec = ms.max(0) / 1000;
    let (h, m, s) = (sec / 3600, sec / 60 % 60, sec % 60);
    if h > 0 { format!("{}時間{:02}分{:02}秒", h, m, s) } else { format!("{}分{:02}秒", m, s) }
}

/// 見た目の確認用の例データ（`--demo`）。毎日だいたい決まった時間に、少しずつ違う量を入れる。
pub fn demo_store(now_ms: i64, tz: i64) -> Store {
    let store = Store::open_in_memory().unwrap();
    let today = (now_ms + tz).div_euclid(DAY_MS);
    let projects = ["Prest", "kdocs", "K-Study", "Shader 練習"];
    for back in 0..120i64 {
        // 3 日に 1 日は休む。直近 12 日は連続させる。
        if back > 12 && back % 3 == 0 {
            continue;
        }
        let minutes = 25 + ((back * 37) % 140);
        let start = (today - back) * DAY_MS - tz + (10 + back % 8) * 3_600_000;
        let counted = minutes * 60_000;
        let mut s = kstudy_store::Session::auto(start, start + counted + 300_000, counted, "devenv.exe", projects[(back % 4) as usize]);
        if back == 0 {
            s.start_ms = (now_ms - counted - 600_000).max(today * DAY_MS - tz);
            s.end_ms = s.start_ms + counted;
        }
        store.upsert_session(&s, now_ms).unwrap();
    }
    store.set_goal(&Goal { kind: "daily".into(), target_ms: 3 * 3_600_000, deadline_ms: 0 }).unwrap();
    for (name, total, done, cat) in [("C++ 入門", 300, 210, "プログラミング"), ("DirectX 11 の本", 420, 95, "グラフィックス"), ("線形代数", 200, 40, "数学")] {
        let id = store.add_material(name, total, cat).unwrap();
        store.set_material_done(id, done).unwrap();
    }
    store
}

#[cfg(test)]
mod tests {
    use super::*;

    const JST: i64 = 9 * 3_600_000;

    #[test]
    fn 曜日は月曜が0() {
        assert_eq!(weekday(0), 3); // 1970-01-01 は木曜
        assert_eq!(weekday(4), 0); // 1970-01-05 は月曜
        assert_eq!(weekday(-1), 2); // 1969-12-31 は水曜
    }

    #[test]
    fn 濃さの境目() {
        assert_eq!(heat_level(0), 0);
        assert_eq!(heat_level(1), 1);
        assert_eq!(heat_level(1_800_000), 1);
        assert_eq!(heat_level(1_800_001), 2);
        assert_eq!(heat_level(20_000_000), 4);
    }

    #[test]
    fn 時間の表示() {
        assert_eq!(hm(0), "0分");
        assert_eq!(hm(59 * 60_000), "59分");
        assert_eq!(hm(65 * 60_000), "1時間05分");
    }

    #[test]
    fn 例データから集計できる() {
        let now = 1_800_000_000_000i64;
        let store = demo_store(now, JST);
        let o = load(&store, now, JST);
        assert_eq!(o.week.len(), 7);
        assert_eq!(o.heat.len(), 18);
        assert!(o.today_ms > 0);
        assert!(o.streak >= 12);
        assert_eq!(o.goal_ms, 3 * 3_600_000);
        assert!(!o.projects.is_empty());
        assert_eq!(o.materials.len(), 3);
        // 最後の列（今週）に、未来の日は -1 で入る
        let today_wd = weekday((now + JST).div_euclid(DAY_MS)) as usize;
        let last = o.heat.last().unwrap();
        assert!(last[today_wd] >= 0);
        if today_wd < 6 {
            assert_eq!(last[today_wd + 1], -1);
        }
        assert!(o.total_ms >= o.today_ms);
    }

    #[test]
    fn 日付と日数の変換は往復できる() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(days_from_civil(2026, 12, 16), 20_803);
        for z in [-800, -1, 0, 59, 60, 11_016, 19_782, 20_803, 30_000] {
            let (y, m, d) = civil_from_days(z);
            assert_eq!(days_from_civil(y, m, d), z);
        }
        assert_eq!(month_len(2024, 2), 29); // うるう年
        assert_eq!(month_len(2026, 2), 28);
        assert_eq!(month_len(2026, 12), 31);
        // 2026-12-16 は水曜日（月曜 = 0）
        assert_eq!(weekday(days_from_civil(2026, 12, 16)), 2);
    }
}
