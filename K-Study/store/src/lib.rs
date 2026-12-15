//! 勉強セッションの保存と集計。時刻は UNIX 時刻のミリ秒（UTC）。
//! 「日」の区切りは、呼び出し側が渡すタイムゾーンのずれ（ミリ秒）で決める。

use rusqlite::{Connection, OptionalExtension, params};

pub use rusqlite::Error;
pub type Result<T> = std::result::Result<T, Error>;

const DAY_MS: i64 = 86_400_000;

/// 保存する 1 回のセッション。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// 端末をまたいで同じものを指す ID（UUID）。同期で重複を防ぐ。
    pub id: String,
    pub start_ms: i64,
    pub end_ms: i64,
    /// 勉強として数えた時間。
    pub counted_ms: i64,
    /// 計測したアプリ（`devenv.exe` など）。手動の記録は空。
    pub app: String,
    /// ソリューション名やフォルダー名。
    pub project: String,
    /// 教材の ID。なければ 0。
    pub material_id: i64,
    /// 記録のしかた: "auto"（自動）、"timer"（タイマー）、"manual"（手入力）。
    pub source: String,
    pub note: String,
    /// 打鍵数（キーを押した回数。長押しの繰り返しと、Shift などの修飾キーだけの押下は数えない）。
    /// 入力した「文字数」ではない。日本語入力では、変換前のキーの数になる。
    pub keys: i64,
}

impl Session {
    /// 自動計測のセッション。ID は新しく振る。
    pub fn auto(start_ms: i64, end_ms: i64, counted_ms: i64, app: &str, project: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            start_ms,
            end_ms,
            counted_ms,
            app: app.into(),
            project: project.into(),
            material_id: 0,
            source: "auto".into(),
            note: String::new(),
            keys: 0,
        }
    }

    /// 打鍵数を付ける。
    pub fn with_keys(mut self, keys: i64) -> Self {
        self.keys = keys;
        self
    }
}

/// 同期でやりとりする 1 行（セッション + 更新時刻 + 削除の印）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    pub session: Session,
    pub updated_ms: i64,
    pub deleted: bool,
}

/// 教材（参考書、動画講座、プロジェクトなど）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Material {
    pub id: i64,
    pub name: String,
    /// 全体の量（ページ数、章数など）。0 なら未設定。
    pub total: i64,
    /// 終わった量。
    pub done: i64,
    /// 科目やジャンル。
    pub category: String,
}

/// 目標。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goal {
    /// "daily"（1 日）、"weekly"（週）、"exam"（試験日までの総時間）。
    pub kind: String,
    pub target_ms: i64,
    /// 試験日の UNIX 時刻（ミリ秒）。daily と weekly では 0。
    pub deadline_ms: i64,
}

pub struct Store {
    conn: Connection,
}

/// 日ごとの合計。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayTotal {
    /// 1970-01-01 からの日数（タイムゾーンのずれを加えたあと）。
    pub day: i64,
    pub counted_ms: i64,
}

impl Store {
    pub fn open(path: &str) -> Result<Self> {
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS sessions(
                 id TEXT PRIMARY KEY,
                 start_ms INTEGER NOT NULL,
                 end_ms INTEGER NOT NULL,
                 counted_ms INTEGER NOT NULL,
                 app TEXT NOT NULL DEFAULT '',
                 project TEXT NOT NULL DEFAULT '',
                 material_id INTEGER NOT NULL DEFAULT 0,
                 source TEXT NOT NULL DEFAULT 'auto',
                 note TEXT NOT NULL DEFAULT '',
                 updated_ms INTEGER NOT NULL DEFAULT 0,
                 deleted INTEGER NOT NULL DEFAULT 0
             );
             CREATE INDEX IF NOT EXISTS sessions_start ON sessions(start_ms);
             CREATE TABLE IF NOT EXISTS materials(
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 name TEXT NOT NULL,
                 total INTEGER NOT NULL DEFAULT 0,
                 done INTEGER NOT NULL DEFAULT 0,
                 category TEXT NOT NULL DEFAULT ''
             );
             CREATE TABLE IF NOT EXISTS goals(
                 kind TEXT PRIMARY KEY,
                 target_ms INTEGER NOT NULL,
                 deadline_ms INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS settings(
                 key TEXT PRIMARY KEY,
                 value TEXT NOT NULL
             );",
        )?;
        // 古いデータベースには列がないので足す（すでにあれば失敗するだけで、害はない）。
        let _ = conn.execute("ALTER TABLE sessions ADD COLUMN pushed_ms INTEGER NOT NULL DEFAULT 0", []);
        let _ = conn.execute("ALTER TABLE sessions ADD COLUMN keys INTEGER NOT NULL DEFAULT 0", []);
        Ok(Self { conn })
    }

    // ---- セッション ----

    /// セッションを保存する。同じ ID があれば上書きする（同期で何度届いても同じ結果になる）。
    pub fn upsert_session(&self, s: &Session, now_ms: i64) -> Result<()> {
        self.conn.execute(
            "INSERT INTO sessions(id,start_ms,end_ms,counted_ms,app,project,material_id,source,note,updated_ms,deleted,keys)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,0,?11)
             ON CONFLICT(id) DO UPDATE SET start_ms=?2,end_ms=?3,counted_ms=?4,app=?5,project=?6,
                 material_id=?7,source=?8,note=?9,updated_ms=?10,deleted=0,keys=?11",
            params![s.id, s.start_ms, s.end_ms, s.counted_ms, s.app, s.project, s.material_id, s.source, s.note, now_ms, s.keys],
        )?;
        Ok(())
    }

    /// セッションを消す。同期のために、行は残して印だけ付ける。
    pub fn delete_session(&self, id: &str, now_ms: i64) -> Result<()> {
        self.conn.execute("UPDATE sessions SET deleted=1, updated_ms=?2 WHERE id=?1", params![id, now_ms])?;
        Ok(())
    }

    pub fn session(&self, id: &str) -> Result<Option<Session>> {
        self.conn
            .query_row(
                "SELECT id,start_ms,end_ms,counted_ms,app,project,material_id,source,note,keys FROM sessions WHERE id=?1 AND deleted=0",
                params![id],
                row_to_session,
            )
            .optional()
    }

    /// 期間 [from_ms, to_ms) に始まったセッションを、開始の古い順に返す。
    pub fn sessions_between(&self, from_ms: i64, to_ms: i64) -> Result<Vec<Session>> {
        let mut st = self.conn.prepare(
            "SELECT id,start_ms,end_ms,counted_ms,app,project,material_id,source,note,keys FROM sessions
             WHERE deleted=0 AND start_ms>=?1 AND start_ms<?2 ORDER BY start_ms",
        )?;
        st.query_map(params![from_ms, to_ms], row_to_session)?.collect()
    }

    /// 同期用: この時刻より後に更新されたもの（削除の印つきを含む）の ID と更新時刻。
    pub fn changed_since(&self, since_ms: i64) -> Result<Vec<(String, i64, bool)>> {
        let mut st = self.conn.prepare("SELECT id,updated_ms,deleted FROM sessions WHERE updated_ms>?1 ORDER BY updated_ms")?;
        st.query_map(params![since_ms], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? != 0)))?.collect()
    }

    // ---- 同期 ----

    /// まだサーバーに送っていないセッション（削除の印つき）。サーバーが知っている更新時刻より新しいものだけ。
    pub fn unsynced_sessions(&self) -> Result<Vec<Remote>> {
        let mut st = self.conn.prepare(
            "SELECT id,start_ms,end_ms,counted_ms,app,project,material_id,source,note,keys,updated_ms,deleted
             FROM sessions WHERE updated_ms>pushed_ms ORDER BY updated_ms",
        )?;
        st.query_map([], |r| {
            Ok(Remote { session: row_to_session(r)?, updated_ms: r.get(10)?, deleted: r.get::<_, i64>(11)? != 0 })
        })?
        .collect()
    }

    /// 送ったセッションに、「この更新時刻までサーバーが知っている」という印を付ける。
    pub fn mark_pushed(&self, sent: &[(String, i64)]) -> Result<()> {
        for (id, updated_ms) in sent {
            self.conn.execute("UPDATE sessions SET pushed_ms=?2 WHERE id=?1", params![id, updated_ms])?;
        }
        Ok(())
    }

    /// サーバーから届いたセッションを取り込む。ローカルより新しいときだけ上書きして `true` を返す。
    /// 取り込んだ行は「サーバーが知っている」印も付ける（取り込んだだけのものを、また送り返さないため）。
    pub fn apply_remote(&self, r: &Remote) -> Result<bool> {
        let local: Option<i64> =
            self.conn.query_row("SELECT updated_ms FROM sessions WHERE id=?1", params![r.session.id], |x| x.get(0)).optional()?;
        if local.is_some_and(|l| l >= r.updated_ms) {
            return Ok(false);
        }
        let s = &r.session;
        self.conn.execute(
            "INSERT INTO sessions(id,start_ms,end_ms,counted_ms,app,project,material_id,source,note,updated_ms,deleted,pushed_ms,keys)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?10,?12)
             ON CONFLICT(id) DO UPDATE SET start_ms=?2,end_ms=?3,counted_ms=?4,app=?5,project=?6,
                 material_id=?7,source=?8,note=?9,updated_ms=?10,deleted=?11,pushed_ms=?10,keys=?12",
            params![s.id, s.start_ms, s.end_ms, s.counted_ms, s.app, s.project, s.material_id, s.source, s.note, r.updated_ms, r.deleted as i64, s.keys],
        )?;
        Ok(true)
    }

    // ---- 集計 ----

    /// 日ごとの合計。日をまたぐセッションは、日ごとの重なりの長さで、数えた時間を按分する。
    pub fn daily_totals(&self, from_ms: i64, to_ms: i64, tz_offset_ms: i64) -> Result<Vec<DayTotal>> {
        // 期間にかかるセッションを取るため、前後に 1 日の余裕を持たせる。
        let all = self.sessions_between(from_ms - DAY_MS, to_ms)?;
        let mut map: std::collections::BTreeMap<i64, i64> = Default::default();
        for s in &all {
            for (day, ms) in split_by_day(s.start_ms, s.end_ms, s.counted_ms, tz_offset_ms) {
                let day_start = day * DAY_MS - tz_offset_ms;
                if day_start + DAY_MS > from_ms && day_start < to_ms {
                    *map.entry(day).or_default() += ms;
                }
            }
        }
        Ok(map.into_iter().map(|(day, counted_ms)| DayTotal { day, counted_ms }).collect())
    }

    /// 日ごとの打鍵数。日をまたぐセッションは、時間と同じ按分をする。
    pub fn daily_keys(&self, from_ms: i64, to_ms: i64, tz_offset_ms: i64) -> Result<Vec<(i64, i64)>> {
        let all = self.sessions_between(from_ms - DAY_MS, to_ms)?;
        let mut map: std::collections::BTreeMap<i64, i64> = Default::default();
        for s in &all {
            for (day, keys) in split_by_day(s.start_ms, s.end_ms, s.keys, tz_offset_ms) {
                let day_start = day * DAY_MS - tz_offset_ms;
                if day_start + DAY_MS > from_ms && day_start < to_ms {
                    *map.entry(day).or_default() += keys;
                }
            }
        }
        Ok(map.into_iter().collect())
    }

    /// プロジェクト別の合計（多い順）。
    pub fn totals_by_project(&self, from_ms: i64, to_ms: i64) -> Result<Vec<(String, i64)>> {
        let mut st = self.conn.prepare(
            "SELECT project, SUM(counted_ms) AS t FROM sessions
             WHERE deleted=0 AND start_ms>=?1 AND start_ms<?2 GROUP BY project ORDER BY t DESC",
        )?;
        st.query_map(params![from_ms, to_ms], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
    }

    /// 教材別の合計（多い順）。
    pub fn totals_by_material(&self, from_ms: i64, to_ms: i64) -> Result<Vec<(i64, i64)>> {
        let mut st = self.conn.prepare(
            "SELECT material_id, SUM(counted_ms) AS t FROM sessions
             WHERE deleted=0 AND start_ms>=?1 AND start_ms<?2 GROUP BY material_id ORDER BY t DESC",
        )?;
        st.query_map(params![from_ms, to_ms], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
    }

    /// 連続日数。今日がまだ 0 なら、昨日までの連続を数える（今日これから勉強すれば続くので、途切れ扱いにしない）。
    /// `min_ms` 以上の日だけを、勉強した日として数える。
    pub fn streak(&self, now_ms: i64, tz_offset_ms: i64, min_ms: i64) -> Result<i64> {
        let today = (now_ms + tz_offset_ms).div_euclid(DAY_MS);
        let from = (today - 400) * DAY_MS - tz_offset_ms;
        let totals = self.daily_totals(from, now_ms + 1, tz_offset_ms)?;
        let has = |d: i64| totals.iter().any(|t| t.day == d && t.counted_ms >= min_ms);
        let mut day = if has(today) { today } else { today - 1 };
        let mut n = 0;
        while has(day) {
            n += 1;
            day -= 1;
        }
        Ok(n)
    }

    // ---- 教材 ----

    pub fn add_material(&self, name: &str, total: i64, category: &str) -> Result<i64> {
        self.conn.execute("INSERT INTO materials(name,total,category) VALUES(?1,?2,?3)", params![name, total, category])?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn set_material_done(&self, id: i64, done: i64) -> Result<()> {
        self.conn.execute("UPDATE materials SET done=?2 WHERE id=?1", params![id, done])?;
        Ok(())
    }

    pub fn set_material_total(&self, id: i64, total: i64) -> Result<()> {
        self.conn.execute("UPDATE materials SET total=?2 WHERE id=?1", params![id, total])?;
        Ok(())
    }

    pub fn delete_material(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM materials WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn materials(&self) -> Result<Vec<Material>> {
        let mut st = self.conn.prepare("SELECT id,name,total,done,category FROM materials ORDER BY id")?;
        st.query_map([], |r| {
            Ok(Material { id: r.get(0)?, name: r.get(1)?, total: r.get(2)?, done: r.get(3)?, category: r.get(4)? })
        })?
        .collect()
    }

    // ---- 目標・設定 ----

    pub fn set_goal(&self, g: &Goal) -> Result<()> {
        self.conn.execute(
            "INSERT INTO goals(kind,target_ms,deadline_ms) VALUES(?1,?2,?3)
             ON CONFLICT(kind) DO UPDATE SET target_ms=?2, deadline_ms=?3",
            params![g.kind, g.target_ms, g.deadline_ms],
        )?;
        Ok(())
    }

    pub fn goal(&self, kind: &str) -> Result<Option<Goal>> {
        self.conn
            .query_row("SELECT kind,target_ms,deadline_ms FROM goals WHERE kind=?1", params![kind], |r| {
                Ok(Goal { kind: r.get(0)?, target_ms: r.get(1)?, deadline_ms: r.get(2)? })
            })
            .optional()
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=?2",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        self.conn.query_row("SELECT value FROM settings WHERE key=?1", params![key], |r| r.get(0)).optional()
    }
}

fn row_to_session(r: &rusqlite::Row) -> rusqlite::Result<Session> {
    Ok(Session {
        id: r.get(0)?,
        start_ms: r.get(1)?,
        end_ms: r.get(2)?,
        counted_ms: r.get(3)?,
        app: r.get(4)?,
        project: r.get(5)?,
        material_id: r.get(6)?,
        source: r.get(7)?,
        note: r.get(8)?,
        keys: r.get(9)?,
    })
}

/// セッションを日の境目で分けて、数えた時間を、日ごとの重なりの長さで按分する。
/// 返すのは（日、その日の分）。合計は `counted_ms` に一致する（端数は最後の日に足す）。
pub fn split_by_day(start_ms: i64, end_ms: i64, counted_ms: i64, tz_offset_ms: i64) -> Vec<(i64, i64)> {
    let span = end_ms - start_ms;
    let first = (start_ms + tz_offset_ms).div_euclid(DAY_MS);
    let last = (end_ms + tz_offset_ms).div_euclid(DAY_MS);
    if span <= 0 || first == last {
        return vec![(first, counted_ms)];
    }
    let mut out = Vec::new();
    let mut given = 0;
    for day in first..=last {
        let day_start = day * DAY_MS - tz_offset_ms;
        let overlap = end_ms.min(day_start + DAY_MS) - start_ms.max(day_start);
        let part = if day == last { counted_ms - given } else { counted_ms * overlap / span };
        given += part;
        out.push((day, part));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: i64 = 3_600_000;
    const JST: i64 = 9 * H;

    fn s(start: i64, counted: i64, project: &str) -> Session {
        Session::auto(start, start + counted, counted, "devenv.exe", project)
    }

    #[test]
    fn 保存して読み戻せる() {
        let st = Store::open_in_memory().unwrap();
        let a = s(1000, 5000, "Prest");
        st.upsert_session(&a, 1).unwrap();
        assert_eq!(st.session(&a.id).unwrap(), Some(a));
    }

    #[test]
    fn 同じidは上書きで増えない() {
        let st = Store::open_in_memory().unwrap();
        let mut a = s(1000, 5000, "Prest");
        st.upsert_session(&a, 1).unwrap();
        a.counted_ms = 9000;
        st.upsert_session(&a, 2).unwrap();
        let all = st.sessions_between(0, 10_000).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].counted_ms, 9000);
    }

    #[test]
    fn 消した行は読めず_同期用には印つきで残る() {
        let st = Store::open_in_memory().unwrap();
        let a = s(1000, 5000, "Prest");
        st.upsert_session(&a, 1).unwrap();
        st.delete_session(&a.id, 5).unwrap();
        assert_eq!(st.session(&a.id).unwrap(), None);
        assert_eq!(st.changed_since(2).unwrap(), vec![(a.id.clone(), 5, true)]);
    }

    #[test]
    fn 日をまたぐセッションは按分して合計が変わらない() {
        // JST の 23:00 から 1 時間 + 1 時間 = 2 時間のセッション、数えた時間は 100 分
        let start = 14 * H; // UTC 14:00 = JST 23:00
        let parts = split_by_day(start, start + 2 * H, 100 * 60_000, JST);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].1, 50 * 60_000);
        assert_eq!(parts[1].1, 50 * 60_000);
        assert_eq!(parts.iter().map(|p| p.1).sum::<i64>(), 100 * 60_000);
        assert_eq!(parts[1].0, parts[0].0 + 1);
    }

    #[test]
    fn 日ごとの合計() {
        let st = Store::open_in_memory().unwrap();
        // JST の 1 日目 10:00 に 30 分、同じ日 15:00 に 20 分、2 日目に 10 分
        let d1 = DAY_MS * 10 - JST;
        st.upsert_session(&s(d1 + 10 * H, 30 * 60_000, "a"), 1).unwrap();
        st.upsert_session(&s(d1 + 15 * H, 20 * 60_000, "a"), 1).unwrap();
        st.upsert_session(&s(d1 + DAY_MS + 10 * H, 10 * 60_000, "a"), 1).unwrap();
        let t = st.daily_totals(d1, d1 + 2 * DAY_MS, JST).unwrap();
        assert_eq!(t, vec![DayTotal { day: 10, counted_ms: 50 * 60_000 }, DayTotal { day: 11, counted_ms: 10 * 60_000 }]);
    }

    #[test]
    fn プロジェクト別は多い順() {
        let st = Store::open_in_memory().unwrap();
        st.upsert_session(&s(0, 1000, "a"), 1).unwrap();
        st.upsert_session(&s(5000, 9000, "b"), 1).unwrap();
        st.upsert_session(&s(20_000, 2000, "a"), 1).unwrap();
        let t = st.totals_by_project(0, 100_000).unwrap();
        assert_eq!(t, vec![("b".to_string(), 9000), ("a".to_string(), 3000)]);
    }

    #[test]
    fn 連続日数は今日が空なら昨日から数える() {
        let st = Store::open_in_memory().unwrap();
        let today_start = DAY_MS * 100 - JST;
        let now = today_start + 8 * H; // 今日の 8:00（まだ勉強していない）
        for back in 1..=3 {
            st.upsert_session(&s(today_start - back * DAY_MS + 10 * H, 30 * 60_000, "a"), 1).unwrap();
        }
        // 5 日前にも 1 回あるが、4 日前が空なので連続には入らない
        st.upsert_session(&s(today_start - 5 * DAY_MS + 10 * H, 30 * 60_000, "a"), 1).unwrap();
        assert_eq!(st.streak(now, JST, 60_000).unwrap(), 3);
        // 今日も勉強したら 4
        st.upsert_session(&s(today_start + 6 * H, 30 * 60_000, "a"), 1).unwrap();
        assert_eq!(st.streak(now, JST, 60_000).unwrap(), 4);
    }

    #[test]
    fn 教材と目標と設定() {
        let st = Store::open_in_memory().unwrap();
        let id = st.add_material("C++ 入門", 300, "プログラミング").unwrap();
        st.set_material_done(id, 120).unwrap();
        let m = st.materials().unwrap();
        assert_eq!((m[0].total, m[0].done), (300, 120));
        st.set_goal(&Goal { kind: "daily".into(), target_ms: 2 * H, deadline_ms: 0 }).unwrap();
        st.set_goal(&Goal { kind: "daily".into(), target_ms: 3 * H, deadline_ms: 0 }).unwrap();
        assert_eq!(st.goal("daily").unwrap().unwrap().target_ms, 3 * H);
        assert_eq!(st.goal("exam").unwrap(), None);
        st.set_setting("grace_s", "180").unwrap();
        assert_eq!(st.setting("grace_s").unwrap().as_deref(), Some("180"));
    }

    #[test]
    fn 同期の取り込みは新しいほうだけ上書きし_取り込んだ行は送り返さない() {
        let st = Store::open_in_memory().unwrap();
        let a = s(1000, 5000, "x");
        st.upsert_session(&a, 100).unwrap();
        // 古い更新は負ける
        let mut old = a.clone();
        old.counted_ms = 1;
        assert!(!st.apply_remote(&Remote { session: old, updated_ms: 50, deleted: false }).unwrap());
        assert_eq!(st.session(&a.id).unwrap().unwrap().counted_ms, 5000);
        // 新しい更新は勝つ。更新時刻はサーバーの値のまま
        let mut newer = a.clone();
        newer.counted_ms = 9000;
        assert!(st.apply_remote(&Remote { session: newer, updated_ms: 200, deleted: false }).unwrap());
        assert_eq!(st.session(&a.id).unwrap().unwrap().counted_ms, 9000);
        assert!(st.unsynced_sessions().unwrap().iter().all(|r| r.session.id != a.id));
        // 削除の印も取り込める
        assert!(st.apply_remote(&Remote { session: a.clone(), updated_ms: 300, deleted: true }).unwrap());
        assert_eq!(st.session(&a.id).unwrap(), None);
        // 知らない行は追加される
        let b = s(9000, 100, "y");
        assert!(st.apply_remote(&Remote { session: b.clone(), updated_ms: 10, deleted: false }).unwrap());
        assert_eq!(st.unsynced_sessions().unwrap().len(), 0);
    }

    #[test]
    fn 打鍵数は保存され_日ごとに数えられる() {
        let st = Store::open_in_memory().unwrap();
        let a = Session::auto(10 * DAY_MS + 1000, 10 * DAY_MS + 61_000, 60_000, "devenv.exe", "A").with_keys(500);
        let b = Session::auto(10 * DAY_MS + 5000, 10 * DAY_MS + 65_000, 60_000, "devenv.exe", "A").with_keys(250);
        st.upsert_session(&a, 1).unwrap();
        st.upsert_session(&b, 1).unwrap();
        assert_eq!(st.session(&a.id).unwrap().unwrap().keys, 500);
        assert_eq!(st.daily_keys(10 * DAY_MS, 11 * DAY_MS, 0).unwrap(), vec![(10, 750)]);
        // 同期に載る行にも入っている
        assert_eq!(st.unsynced_sessions().unwrap().iter().map(|r| r.session.keys).sum::<i64>(), 750);
    }
}
