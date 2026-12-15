//! サーバーとの同期を、裏のスレッドで続ける。ログインしていなければ、何もしない。
//! 設定は `settings` に保存する: `server_url`（サーバーの URL）と `token`（ログインで得たトークン）。

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kstudy_store::Store;
use kstudy_sync::Client;

/// 計測の状態と、その状態になった時刻。トレイ側が書いて、同期のスレッドが読む。
pub type SharedState = Arc<Mutex<(String, i64)>>;

pub fn new_shared() -> SharedState {
    Arc::new(Mutex::new(("idle".to_string(), 0)))
}

/// 同期のスレッドを始める。
/// - 状態が変わったら、すぐ送る。変わらなくても 45 秒おきに送る（生存確認。サーバーは 90 秒で離席扱いにする）。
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

            let (state, since) = shared.lock().map(|g| g.clone()).unwrap_or_default();
            let due = match &last_sent {
                Some((s, at)) => *s != state || at.elapsed() >= Duration::from_secs(45),
                None => true,
            };
            if due && client.put_presence(&state, since).is_ok() {
                last_sent = Some((state, Instant::now()));
            }
            if last_sync.elapsed() >= Duration::from_secs(60) {
                last_sync = Instant::now();
                let _ = client.sync_once(&store);
            }
        }
    });
}
