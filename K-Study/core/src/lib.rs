//! 勉強時間を数える状態機械。
//!
//! 時刻は呼び出し側が「ミリ秒」で渡す（`Millis`）。時計を持たないので、
//! テストで時間を自由に進められる。キー入力の内容は受け取らない。

/// 時刻・時間の単位（ミリ秒）。時刻の基準は呼び出し側が決める（起動からの経過でも UNIX 時刻でもよい）。
pub type Millis = u64;

/// 判定のしきい値。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// 最後の入力からこの時間までは「入力中（Active）」。
    pub active_window: Millis,
    /// 入力が止まってもこの時間までは「思考中（Thinking）」として数え続ける。
    pub grace: Millis,
    /// セッションを終えるとき、最後の入力にこの時間だけ足して終わりにする。
    /// `grace` より大きいと、思考中の分より多く数えてしまうので、`new` で `grace` に切り詰める。
    pub tail: Millis,
    /// AI アシスタント（Claude・ChatGPT・Gemini・Copilot など）を見ていたときの、`grace` の倍率。
    /// 回答を読んで考える時間は長くなるので、既定は 2 倍。1 にすると延ばさない。
    pub assist_factor: u64,
}

impl Config {
    pub fn new(active_window: Millis, grace: Millis, tail: Millis) -> Self {
        Self {
            active_window: active_window.min(grace),
            grace,
            tail: tail.min(grace),
            assist_factor: 2,
        }
    }

    /// AI アシスタントを見ていたときの倍率を変える（1 以上）。
    pub fn with_assist_factor(mut self, factor: u64) -> Self {
        self.assist_factor = factor.max(1);
        self
    }
}

impl Default for Config {
    /// 入力中 10 秒、思考中 180 秒、終わりの余白 60 秒。
    fn default() -> Self {
        Self::new(10_000, 180_000, 60_000)
    }
}

/// いまの状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// 数えていない。
    Idle,
    /// 入力中。
    Active,
    /// 入力は止まっているが、思考中として数えている。
    Thinking,
}

/// 確定した 1 回の勉強セッション。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    /// 最初の入力の時刻。
    pub start: Millis,
    /// 終わりの時刻（最後の入力 + 余白）。
    pub end: Millis,
    /// 勉強として数える時間。入力と入力の間（思考中を含む）と、終わりの余白の合計。
    pub counted: Millis,
}

#[derive(Debug, Clone, Copy)]
struct Open {
    start: Millis,
    last_input: Millis,
    /// last_input までに確定した時間。
    counted: Millis,
    /// 最後の入力のあとに、AI アシスタントが前面に出たか。出ていたら、思考中の上限を延ばす。
    /// 次の入力があると false に戻る（延ばすのは、その 1 回の空白だけ）。
    assisted: bool,
}

/// 状態機械の本体。
#[derive(Debug, Clone)]
pub struct Tracker {
    config: Config,
    target_foreground: bool,
    open: Option<Open>,
}

impl Tracker {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            target_foreground: false,
            open: None,
        }
    }

    /// AI アシスタントが前面に出ているか、を伝える。
    /// 出ていたら、いまのセッションの思考中の上限を `assist_factor` 倍にする。
    /// 回答を読んでいる時間は考えている時間なので、途切れさせない。
    /// セッションがないときは何も起きない（勉強の外で AI を見ていても、数えない）。
    pub fn set_assistant_foreground(&mut self, foreground: bool) {
        if foreground {
            if let Some(open) = self.open.as_mut() {
                open.assisted = true;
            }
        }
    }

    /// この空白に許す上限。AI アシスタントを見ていたら延びる。
    fn limit(&self, open: &Open) -> Millis {
        if open.assisted {
            self.config.grace.saturating_mul(self.config.assist_factor)
        } else {
            self.config.grace
        }
    }

    /// 対象のアプリ（Visual Studio など）が前面に出ているか、を伝える。
    /// 前面を離れても、セッションはすぐには終えない。資料を見に行って戻ってくる時間も、
    /// 思考中の範囲なら数える。
    pub fn set_target_foreground(&mut self, foreground: bool) {
        self.target_foreground = foreground;
    }

    /// キー入力があった。対象が前面にないときは無視する。
    /// 前のセッションが `grace` を超えて途切れていたら、それを確定して返す。
    pub fn on_input(&mut self, now: Millis) -> Option<Session> {
        if !self.target_foreground {
            return None;
        }
        let mut finished = None;
        match self.open {
            Some(mut open) => {
                let gap = now.saturating_sub(open.last_input);
                if gap > self.limit(&open) {
                    finished = self.close(now);
                    self.open = Some(Open { start: now, last_input: now, counted: 0, assisted: false });
                } else {
                    open.counted += gap;
                    open.last_input = open.last_input.max(now);
                    open.assisted = false;
                    self.open = Some(open);
                }
            }
            None => {
                self.open = Some(Open { start: now, last_input: now, counted: 0, assisted: false });
            }
        }
        finished
    }

    /// 時間が進んだ。`grace` を超えて入力がなければ、セッションを確定して返す。
    /// 定期的（数秒おき）に呼ぶ。
    pub fn on_tick(&mut self, now: Millis) -> Option<Session> {
        match self.open {
            Some(open) if now.saturating_sub(open.last_input) > self.limit(&open) => self.close(now),
            _ => None,
        }
    }

    /// 画面ロック・スリープ・シャットダウンなど。思考中の余白を待たずに、すぐ確定する。
    pub fn on_stop(&mut self, now: Millis) -> Option<Session> {
        self.close(now)
    }

    /// いまの状態。
    pub fn state(&self, now: Millis) -> State {
        match self.open {
            None => State::Idle,
            Some(open) => {
                let since = now.saturating_sub(open.last_input);
                if since <= self.config.active_window {
                    State::Active
                } else if since <= self.limit(&open) {
                    State::Thinking
                } else {
                    State::Idle
                }
            }
        }
    }

    /// 画面に出す「いまのセッションの時間」。思考中は、その分を足して進める。
    /// セッションが確定すると、`tail` までに巻き戻る。
    pub fn live_counted(&self, now: Millis) -> Millis {
        match self.open {
            None => 0,
            Some(open) => open.counted + now.saturating_sub(open.last_input).min(self.limit(&open)),
        }
    }

    /// 開いているセッションを確定する。最後の入力に足すのは、`tail` と、実際に経った時間の短いほう。
    fn close(&mut self, now: Millis) -> Option<Session> {
        let open = self.open.take()?;
        let extra = now.saturating_sub(open.last_input).min(self.config.tail);
        Some(Session {
            start: open.start,
            end: open.last_input + extra,
            counted: open.counted + extra,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: Millis = 1_000;

    fn tracker() -> Tracker {
        let mut t = Tracker::new(Config::default());
        t.set_target_foreground(true);
        t
    }

    #[test]
    fn 入力が一度だけなら余白の分だけ数える() {
        let mut t = tracker();
        assert_eq!(t.on_input(0), None);
        let s = t.on_tick(300 * S).unwrap();
        assert_eq!(s, Session { start: 0, end: 60 * S, counted: 60 * S });
    }

    #[test]
    fn 打ち続けた時間と余白を数える() {
        let mut t = tracker();
        for i in 0..=12 {
            t.on_input(i * 5 * S); // 5 秒おきに 60 秒間
        }
        let s = t.on_stop(60 * S).unwrap();
        // 60 秒の入力 + すぐ止めたので余白は 0
        assert_eq!(s.counted, 60 * S);
        let mut t = tracker();
        for i in 0..=12 {
            t.on_input(i * 5 * S);
        }
        let s = t.on_tick(600 * S).unwrap();
        assert_eq!(s.start, 0);
        assert_eq!(s.end, 120 * S);
        assert_eq!(s.counted, 120 * S); // 60 秒 + 余白 60 秒
    }

    #[test]
    fn 思考中の空白は全部数える() {
        let mut t = tracker();
        t.on_input(0);
        assert_eq!(t.on_input(120 * S), None); // 2 分考えて再開
        let s = t.on_stop(120 * S).unwrap();
        assert_eq!(s.counted, 120 * S);
    }

    #[test]
    fn 思考中の上限を超えたら別のセッションに分かれる() {
        let mut t = tracker();
        t.on_input(0);
        let first = t.on_input(200 * S).unwrap(); // 200 秒空いた
        assert_eq!(first, Session { start: 0, end: 60 * S, counted: 60 * S });
        let second = t.on_stop(210 * S).unwrap();
        assert_eq!(second.start, 200 * S);
        assert_eq!(second.counted, 10 * S);
    }

    #[test]
    fn ちょうど上限なら続きとして数える() {
        let mut t = tracker();
        t.on_input(0);
        assert_eq!(t.on_input(180 * S), None);
        assert_eq!(t.on_stop(180 * S).unwrap().counted, 180 * S);
    }

    #[test]
    fn 対象が前面にないときの入力は無視する() {
        let mut t = Tracker::new(Config::default());
        assert_eq!(t.on_input(0), None);
        assert_eq!(t.state(0), State::Idle);
        t.set_target_foreground(true);
        t.on_input(10 * S);
        assert_eq!(t.state(10 * S), State::Active);
    }

    #[test]
    fn 資料を見に行って戻ってきても続きとして数える() {
        let mut t = tracker();
        t.on_input(0);
        t.set_target_foreground(false); // ブラウザへ
        assert_eq!(t.on_input(30 * S), None); // ブラウザでの入力は数えない
        assert_eq!(t.on_tick(60 * S), None); // まだ思考中の範囲
        t.set_target_foreground(true);
        assert_eq!(t.on_input(90 * S), None);
        assert_eq!(t.on_stop(90 * S).unwrap().counted, 90 * S);
    }

    #[test]
    fn 画面ロックはすぐ確定して余白は実際の経過まで() {
        let mut t = tracker();
        t.on_input(0);
        let s = t.on_stop(20 * S).unwrap();
        assert_eq!(s, Session { start: 0, end: 20 * S, counted: 20 * S });
    }

    #[test]
    fn 状態は入力中から思考中を経て停止へ進む() {
        let mut t = tracker();
        assert_eq!(t.state(0), State::Idle);
        t.on_input(0);
        assert_eq!(t.state(10 * S), State::Active);
        assert_eq!(t.state(11 * S), State::Thinking);
        assert_eq!(t.state(180 * S), State::Thinking);
        assert_eq!(t.state(181 * S), State::Idle);
    }

    #[test]
    fn 画面の表示は思考中も進み確定すると巻き戻る() {
        let mut t = tracker();
        t.on_input(0);
        assert_eq!(t.live_counted(100 * S), 100 * S);
        assert_eq!(t.live_counted(180 * S), 180 * S);
        assert_eq!(t.live_counted(250 * S), 180 * S); // 上限で止まる
        let s = t.on_tick(250 * S).unwrap();
        assert_eq!(s.counted, 60 * S); // 確定すると余白の分まで巻き戻る
        assert_eq!(t.live_counted(250 * S), 0);
    }

    #[test]
    fn 余白は思考中の上限を超えない() {
        let c = Config::new(10 * S, 30 * S, 90 * S);
        assert_eq!(c.tail, 30 * S);
    }

    #[test]
    fn aiを見ていたなら思考中の上限が2倍になる() {
        let mut t = tracker();
        t.on_input(0);
        t.set_assistant_foreground(true); // 回答を読む
        t.set_assistant_foreground(false);
        assert_eq!(t.on_tick(300 * S), None); // 180 秒を超えても、まだ続き
        assert_eq!(t.state(300 * S), State::Thinking);
        assert_eq!(t.on_input(300 * S), None);
        assert_eq!(t.on_stop(300 * S).unwrap().counted, 300 * S);
    }

    #[test]
    fn aiを見ていなければ延びない() {
        let mut t = tracker();
        t.on_input(0);
        let first = t.on_input(300 * S).unwrap();
        assert_eq!(first.counted, 60 * S);
    }

    #[test]
    fn 延ばした上限も超えたら終わる() {
        let mut t = tracker();
        t.on_input(0);
        t.set_assistant_foreground(true);
        assert_eq!(t.state(360 * S), State::Thinking);
        assert_eq!(t.state(361 * S), State::Idle);
        assert_eq!(t.live_counted(500 * S), 360 * S); // 表示も 360 秒で止まる
        let s = t.on_tick(361 * S).unwrap();
        assert_eq!(s.counted, 60 * S);
    }

    #[test]
    fn 延ばすのは次の入力までの1回だけ() {
        let mut t = tracker();
        t.on_input(0);
        t.set_assistant_foreground(true);
        t.on_input(300 * S); // 延びた分で続けた
        // ここからは通常の 180 秒に戻る
        let first = t.on_input(300 * S + 200 * S).unwrap();
        assert_eq!(first.counted, 300 * S + 60 * S);
    }

    #[test]
    fn セッションがないときにaiを見ても何も起きない() {
        let mut t = tracker();
        t.set_assistant_foreground(true);
        t.on_input(10 * S);
        // 先に見たことは持ち越さない。通常の上限のまま
        let s = t.on_tick(10 * S + 181 * S).unwrap();
        assert_eq!(s.counted, 60 * S);
    }

    #[test]
    fn 倍率は設定で変えられる() {
        let mut t = Tracker::new(Config::default().with_assist_factor(3));
        t.set_target_foreground(true);
        t.on_input(0);
        t.set_assistant_foreground(true);
        assert_eq!(t.state(540 * S), State::Thinking);
        assert_eq!(t.state(541 * S), State::Idle);
        assert_eq!(Config::default().with_assist_factor(0).assist_factor, 1);
    }

    #[test]
    fn 時刻が戻っても壊れない() {
        let mut t = tracker();
        t.on_input(100 * S);
        assert_eq!(t.on_input(50 * S), None);
        assert!(t.on_stop(50 * S).is_some());
    }
}
