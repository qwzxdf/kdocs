//! サーバーとの同期を、裏のスレッドで続ける。ログインしていなければ、何もしない。
//! 設定は `settings` に保存する: `server_url`（サーバーの URL）と `token`（ログインで得たトークン）。

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kstudy_store::Store;
use kstudy_sync::Client;

/// 友達に見せる、いまの様子。トレイ側が書いて、同期のスレッドが読む。
#[derive(Debug, Clone, Default)]
pub struct Presence {
    /// "active" / "thinking" / "idle"
    pub state: String,
    /// その状態になった時刻。
    pub since: i64,
    /// いま計測中のセッションの時間（ミリ秒）と打鍵数。まだ保存されていない分。
    pub live_ms: i64,
    pub live_keys: i64,
}

pub type SharedState = Arc<Mutex<Presence>>;

pub fn new_shared() -> SharedState {
    Arc::new(Mutex::new(Presence { state: "idle".into(), ..Default::default() }))
}

/// 同期のスレッドを始める。
/// - 状態が変わったら、すぐ送る。計測中は 10 秒おき（友達の画面で、時間と打鍵数が増えていくため）、止まっているときは 45 秒おきに送る
///   （生存確認。サーバーは 90 秒で離席扱いにする）。
/// - セッションの同期は、60 秒おき。
pub fn spawn(db_path: String, shared: SharedState) {
    std::thread::spawn(move || {
        let mut last_sent: Option<(String, Instant)> = None;
        let mut last_sync = Instant::now() - Duration::from_secs(3600);
        loop {
            std::thread::sleep(Duration::from_secs(3));
            // 毎回開き直す。設定（ログイン）が、あとから変わっても、すぐ使えるように。
            let Ok(store) = Store::open(&db_path) else { continue };
            let (Some(url), Some(token)) =
                (store.setting("server_url").ok().flatten(), store.setting("token").ok().flatten().filter(|t| !t.is_empty()))
            else {
                continue;
            };
            let client = Client::new(&url, &token);

            let pr = shared.lock().map(|g| g.clone()).unwrap_or_default();
            let every = if pr.state == "idle" { 45 } else { 10 };
            let due = match &last_sent {
                Some((s, at)) => *s != pr.state || at.elapsed() >= Duration::from_secs(every),
                None => true,
            };
            if due && client.put_presence(&pr.state, pr.since, pr.live_ms, pr.live_keys).is_ok() {
                last_sent = Some((pr.state, Instant::now()));
            }
            if last_sync.elapsed() >= Duration::from_secs(60) {
                last_sync = Instant::now();
                let _ = client.sync_once(&store);
            }
        }
    });
}
