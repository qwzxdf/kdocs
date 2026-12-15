//! 監視の中心。OS から集めた「いまの様子」（Snapshot）を受け取って、`kstudy-core` を動かし、
//! 確定したセッションを `kstudy-store` に保存する。OS を呼ばないので、偽の Snapshot でテストできる。
//! 時刻はすべて UNIX 時刻のミリ秒。

use kstudy_core::{Config, State, Tracker};
use kstudy_store::{Session, Store};

use crate::classify::{Kind, Rules, project_hint};

/// 前回の確認からこれ以上あいたら、スリープから戻ったとみなす。
const RESUME_GAP_MS: u64 = 15_000;

/// OS から集めた、ある瞬間の様子。
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub now: u64,
    /// 前面のウィンドウ（プロセス名、タイトル）。取れなければ `None`。
    pub foreground: Option<(String, String)>,
    /// 最後にキーが押された時刻。
    pub last_key: Option<u64>,
    /// 画面がロックされているか。
    pub locked: bool,
    /// 起動してからの打鍵数（増え続ける数。差を取って使う）。
    pub keys: u64,
}

/// `step` が起こした出来事。画面や通知に使う。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// 前面の種類が変わった。
    Kind { kind: Kind, process: String, title: String },
    /// 状態が変わった。`live` は、いまのセッションの表示用の時間。
    State { state: State, live: u64 },
    /// セッションを確定して保存した。
    Saved(Session),
}

pub struct Engine {
    rules: Rules,
    tracker: Tracker,
    store: Store,
    seen_key: Option<u64>,
    /// 前回の確認のときの打鍵数。今回との差が、その間の打鍵数。
    seen_keys: u64,
    /// いまのセッションの、ここまでの打鍵数（保存前）。
    open_keys: i64,
    last_kind: Option<Kind>,
    last_state: State,
    last_poll: Option<u64>,
    app: String,
    project: String,
}

impl Engine {
    pub fn new(rules: Rules, config: Config, store: Store) -> Self {
        Self {
            rules,
            tracker: Tracker::new(config),
            store,
            seen_key: None,
            seen_keys: 0,
            open_keys: 0,
            last_kind: None,
            last_state: State::Idle,
            last_poll: None,
            app: String::new(),
            project: String::new(),
        }
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    /// いまのセッションの表示用の時間と状態。
    pub fn live(&self, now: u64) -> (State, u64) {
        (self.tracker.state(now), self.tracker.live_counted(now))
    }

    /// いまのセッションの、ここまでの打鍵数。
    pub fn live_keys(&self) -> i64 {
        self.open_keys
    }

    /// 数秒おきに呼ぶ。
    pub fn step(&mut self, snap: &Snapshot) -> Vec<Event> {
        let mut events = Vec::new();
        let now = snap.now;
        // 前回からの打鍵数。最初の確認では、起動前の分を持ち込まない
        let new_keys = if self.last_poll.is_some() { snap.keys.saturating_sub(self.seen_keys) as i64 } else { 0 };
        self.seen_keys = snap.keys;

        // スリープから戻った: 止まっていた時間を数えないよう、前回の確認の時刻で確定する。
        if let Some(prev) = self.last_poll {
            if now.saturating_sub(prev) > RESUME_GAP_MS {
                let done = self.tracker.on_stop(prev);
                self.finish(done, now, &mut events);
            }
        }
        self.last_poll = Some(now);

        // 画面ロック中は、すぐ確定して、何も数えない。
        if snap.locked {
            let done = self.tracker.on_stop(now);
            self.finish(done, now, &mut events);
            self.tracker.set_target_foreground(false);
            self.sync_key(snap);
            self.push_state(now, &mut events);
            return events;
        }

        let (process, title) = snap.foreground.clone().unwrap_or_default();
        let kind = if snap.foreground.is_some() { self.rules.classify(&process, &title) } else { Kind::Other };
        if self.last_kind != Some(kind) {
            self.last_kind = Some(kind);
            events.push(Event::Kind { kind, process: process.clone(), title: title.clone() });
        }
        self.tracker.set_target_foreground(kind == Kind::Target);
        if kind == Kind::Assistant {
            self.tracker.set_assistant_foreground(true);
        }

        if snap.last_key != self.seen_key {
            self.seen_key = snap.last_key;
            if let Some(k) = snap.last_key {
                let finished = self.tracker.on_input(k);
                // 確定したのは前のセッション。名前を更新するのは、保存したあと。
                self.finish(finished, now, &mut events);
                if kind == Kind::Target {
                    // 前のセッションを保存したあとなので、この分は、いまのセッションに入る
                    self.open_keys += new_keys;
                    self.app = process.clone();
                    let hint = project_hint(&process, &title);
                    if !hint.is_empty() {
                        self.project = hint;
                    }
                }
            }
        }
        let done = self.tracker.on_tick(now);
        self.finish(done, now, &mut events);
        self.push_state(now, &mut events);
        events
    }

    /// 終了のとき（アプリを閉じる、シャットダウン）。
    pub fn shutdown(&mut self, now: u64) -> Vec<Event> {
        let mut events = Vec::new();
        let done = self.tracker.on_stop(now);
        self.finish(done, now, &mut events);
        events
    }

    fn sync_key(&mut self, snap: &Snapshot) {
        // ロック中に打たれたキーは、あとで「新しい入力」として扱わない。
        self.seen_key = snap.last_key;
    }

    fn push_state(&mut self, now: u64, events: &mut Vec<Event>) {
        let state = self.tracker.state(now);
        if state != self.last_state {
            self.last_state = state;
            events.push(Event::State { state, live: self.tracker.live_counted(now) });
        }
    }

    fn finish(&mut self, session: Option<kstudy_core::Session>, now: u64, events: &mut Vec<Event>) {
        if let Some(s) = session {
            let keys = std::mem::take(&mut self.open_keys);
            let saved = Session::auto(s.start as i64, s.end as i64, s.counted as i64, &self.app, &self.project).with_keys(keys);
            if self.store.upsert_session(&saved, now as i64).is_ok() {
                events.push(Event::Saved(saved));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: u64 = 1_000;
    const T0: u64 = 1_700_000_000_000;

    fn engine() -> Engine {
        Engine::new(Rules::default(), Config::default(), Store::open_in_memory().unwrap())
    }

    fn vs() -> Option<(String, String)> {
        Some(("devenv.exe".into(), "Prest - Scene.cpp - Microsoft Visual Studio".into()))
    }

    fn snap(now: u64, fg: Option<(String, String)>, key: Option<u64>) -> Snapshot {
        Snapshot { now, foreground: fg, last_key: key, locked: false, keys: 0 }
    }

    /// from から to まで、5 秒おきに確認を続ける（本物は 0.5 秒おき）。
    fn run(e: &mut Engine, from: u64, to: u64, fg: Option<(String, String)>, key: Option<u64>) -> Vec<Event> {
        let mut out = Vec::new();
        let mut t = from;
        while t <= to {
            out.extend(e.step(&snap(t, fg.clone(), key)));
            t += 5 * S;
        }
        out
    }

    fn saved(events: &[Event]) -> Vec<Session> {
        events.iter().filter_map(|e| if let Event::Saved(s) = e { Some(s.clone()) } else { None }).collect()
    }

    #[test]
    fn 打って止まると保存される() {
        let mut e = engine();
        let mut all = e.step(&snap(T0, vs(), Some(T0)));
        all.extend(run(&mut e, T0 + 5 * S, T0 + 300 * S, vs(), Some(T0 + 5 * S)));
        let s = saved(&all);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].project, "Prest");
        assert_eq!(s[0].app, "devenv.exe");
        assert_eq!(s[0].counted_ms, 5_000 + 60_000);
        assert_eq!(e.store().sessions_between(0, i64::MAX).unwrap().len(), 1);
    }

    #[test]
    fn 画面ロックですぐ保存される() {
        let mut e = engine();
        e.step(&snap(T0, vs(), Some(T0)));
        run(&mut e, T0 + 5 * S, T0 + 15 * S, vs(), Some(T0));
        let mut locked = snap(T0 + 20 * S, vs(), Some(T0));
        locked.locked = true;
        let s = saved(&e.step(&locked));
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].counted_ms, 20_000);
    }

    #[test]
    fn スリープから戻ったら止まっていた時間を数えない() {
        let mut e = engine();
        e.step(&snap(T0, vs(), Some(T0)));
        e.step(&snap(T0 + 3 * S, vs(), Some(T0 + 3 * S)));
        // 1 時間あとに確認が再開（その間は眠っていた）
        let s = saved(&e.step(&snap(T0 + 3_600 * S, vs(), Some(T0 + 3 * S))));
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].counted_ms, 3_000); // 眠る前の確認（+3 秒）までで確定。止まっていた分は数えない
    }

    #[test]
    fn 対象でないアプリでの入力は保存されない() {
        let mut e = engine();
        let browser = Some(("firefox.exe".to_string(), "Rust - Mozilla Firefox".to_string()));
        let mut all = e.step(&snap(T0, browser.clone(), Some(T0)));
        all.extend(run(&mut e, T0 + 5 * S, T0 + 600 * S, browser, Some(T0)));
        assert!(saved(&all).is_empty());
    }

    #[test]
    fn 前面の種類の変化と状態の変化を知らせる() {
        let mut e = engine();
        let ev = e.step(&snap(T0, vs(), Some(T0)));
        assert!(ev.iter().any(|x| matches!(x, Event::Kind { kind: Kind::Target, .. })));
        assert!(ev.iter().any(|x| matches!(x, Event::State { state: State::Active, .. })));
        let ev = run(&mut e, T0 + 5 * S, T0 + 30 * S, vs(), Some(T0));
        assert!(ev.iter().any(|x| matches!(x, Event::State { state: State::Thinking, .. })));
    }

    #[test]
    fn aiを見て戻っても思考中の上限が延びて続きになる() {
        let mut e = engine();
        e.step(&snap(T0, vs(), Some(T0)));
        let claude = Some(("claude.exe".to_string(), "Claude".to_string()));
        let mut all = run(&mut e, T0 + 5 * S, T0 + 230 * S, claude, Some(T0));
        // 4 分後に戻って打つ（通常の 3 分は超えるが、AI を見たので続き）
        all.extend(e.step(&snap(T0 + 240 * S, vs(), Some(T0 + 240 * S))));
        assert!(saved(&all).is_empty());
        let s = saved(&e.shutdown(T0 + 240 * S));
        assert_eq!(s[0].counted_ms, 240_000);
    }

    #[test]
    fn 打鍵数は_対象のアプリで打った分だけが_そのセッションに入る() {
        let mut e = engine();
        let step = |e: &mut Engine, now: u64, fg: Option<(String, String)>, key: Option<u64>, keys: u64| {
            e.step(&Snapshot { now, foreground: fg, last_key: key, locked: false, keys })
        };
        let other = || Some(("chrome.exe".to_string(), "メモ".to_string()));
        step(&mut e, T0, vs(), None, 1000); // 起動前の分（1000）は持ち込まない
        step(&mut e, T0 + S, vs(), Some(T0 + S), 1010); // VS で 10 回
        step(&mut e, T0 + 2 * S, other(), Some(T0 + 2 * S), 1030); // 別のアプリで 20 回: 数えない
        step(&mut e, T0 + 3 * S, vs(), Some(T0 + 3 * S), 1035); // VS で 5 回
        assert_eq!(e.live_keys(), 15);
        let all = run(&mut e, T0 + 10 * S, T0 + 400 * S, vs(), Some(T0 + 3 * S));
        let s = saved(&all);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].keys, 15);
        assert_eq!(e.live_keys(), 0); // 保存したら、次のセッションの分に切り替わる
    }
}
