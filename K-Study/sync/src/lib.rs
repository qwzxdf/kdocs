//! サーバーとの通信。GitHub のデバイスフローでログインし、セッションを同期し、フレンドを扱う。
//! 通信は同期（ブロッキング）で書いてある。呼ぶ側は、画面を止めないよう、別のスレッドで呼ぶ。

use kstudy_store::{Remote, Session, Store};
use serde::{Deserialize, Serialize};

pub type Result<T> = std::result::Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

// ---- GitHub のデバイスフロー ----

/// 「このコードを、この URL で入力してください」という案内。
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct DeviceCode {
    pub device_code: String,
    /// 画面に出して、ユーザーに入力してもらうコード（例: `WDJB-MJHT`）。
    pub user_code: String,
    /// 入力する場所（`https://github.com/login/device`）。
    pub verification_uri: String,
    pub expires_in: u64,
    /// 承認を確かめに行く間隔（秒）。
    pub interval: u64,
}

/// 承認待ちの確認の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Poll {
    /// まだ承認されていない。同じ間隔で、もう一度確かめる。
    Pending,
    /// 確かめすぎ。間隔を 5 秒のばして、もう一度確かめる。
    SlowDown,
    /// 承認された。GitHub のアクセストークン。
    Granted(String),
    /// 時間切れ。最初からやり直す。
    Expired,
    /// ユーザーが拒否した。
    Denied,
}

/// 確認の応答（JSON）を読む。通信と分けてあるので、テストできる。
pub fn parse_poll(body: &serde_json::Value) -> Poll {
    if let Some(token) = body.get("access_token").and_then(|t| t.as_str()) {
        return Poll::Granted(token.to_string());
    }
    match body.get("error").and_then(|e| e.as_str()) {
        Some("authorization_pending") => Poll::Pending,
        Some("slow_down") => Poll::SlowDown,
        Some("expired_token") => Poll::Expired,
        Some("access_denied") => Poll::Denied,
        _ => Poll::Expired,
    }
}

/// デバイスフローを始める。`client_id` は、GitHub の OAuth App のもの（「Enable Device Flow」を入れておく）。
/// スコープは付けない（公開プロフィールだけ読めればよい）。
pub fn start_device_flow(client_id: &str) -> Result<DeviceCode> {
    let resp = reqwest::blocking::Client::new()
        .post("https://github.com/login/device/code")
        .header("Accept", "application/json")
        .json(&serde_json::json!({ "client_id": client_id }))
        .send()
        .map_err(err)?;
    let status = resp.status();
    let text = resp.text().map_err(err)?;
    if !status.is_success() {
        // GitHub は、理由を本文に書いて返す。画面に出して、原因が分かるようにする
        return Err(format!("GitHub が断りました（{status}）: {}", text.chars().take(200).collect::<String>()));
    }
    serde_json::from_str::<DeviceCode>(&text).map_err(err)
}

/// 承認されたかを 1 回確かめる。
pub fn poll_device_flow(client_id: &str, device_code: &str) -> Result<Poll> {
    let body: serde_json::Value = reqwest::blocking::Client::new()
        .post("https://github.com/login/oauth/access_token")
        .header("Accept", "application/json")
        .json(&serde_json::json!({
            "client_id": client_id,
            "device_code": device_code,
            "grant_type": "urn:ietf:params:oauth:grant-type:device_code",
        }))
        .send()
        .map_err(err)?
        .json()
        .map_err(err)?;
    Ok(parse_poll(&body))
}

// ---- サーバーとのやりとり ----

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionDto {
    pub id: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub counted_ms: i64,
    #[serde(default)]
    pub app: String,
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub updated_ms: i64,
    #[serde(default)]
    pub deleted: bool,
    /// 打鍵数。古いサーバー・古い版のアプリからは来ないので、なければ 0。
    #[serde(default)]
    pub keys: i64,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Friend {
    pub user_id: i64,
    pub name: String,
    pub avatar_url: String,
    /// "active" / "thinking" / "idle" / "offline"
    pub state: String,
    pub since_ms: i64,
    /// 今日の勉強時間。計測中の分を含む。
    pub today_ms: i64,
    /// 今日の打鍵数。計測中の分を含む。古いサーバーでは 0。
    #[serde(default)]
    pub today_keys: i64,
    pub week_ms: i64,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct FriendRequest {
    pub user_id: i64,
    pub name: String,
}

/// 自分とフレンドの、日ごとの勉強時間（比べる画面用）。
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct CompareRow {
    pub user_id: i64,
    pub name: String,
    pub is_me: bool,
    /// 日ごとの勉強時間（ミリ秒）。
    pub days: Vec<i64>,
    /// 日ごとの打鍵数。`days` と同じ長さ。古いサーバーでは空。
    #[serde(default)]
    pub keys: Vec<i64>,
}

/// タイムラインの 1 件。
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    /// 自分の投稿か。
    pub from_me: bool,
    pub body: String,
    pub sent_ms: i64,
}

/// 同期の結果。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Report {
    pub pushed: usize,
    pub pulled: usize,
}

pub struct Client {
    base: String,
    token: String,
    http: reqwest::blocking::Client,
}

impl Client {
    /// 保存してあるトークンで作る。
    pub fn new(base_url: &str, token: &str) -> Self {
        Self { base: base_url.trim_end_matches('/').to_string(), token: token.to_string(), http: reqwest::blocking::Client::new() }
    }

    /// GitHub のアクセストークンを渡して、サーバー用のトークンを受け取る。
    /// 受け取ったトークンは、アプリの設定に保存する。GitHub のトークンはここで捨てる。
    pub fn login(base_url: &str, github_token: &str) -> Result<Self> {
        let base = base_url.trim_end_matches('/');
        let res: serde_json::Value = reqwest::blocking::Client::new()
            .post(format!("{base}/auth/github"))
            .json(&serde_json::json!({ "github_token": github_token }))
            .send()
            .and_then(|r| r.error_for_status())
            .map_err(err)?
            .json()
            .map_err(err)?;
        let token = res["token"].as_str().ok_or("サーバーの応答にトークンがありません")?;
        Ok(Self::new(base, token))
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    fn get(&self, path: &str) -> reqwest::blocking::RequestBuilder {
        self.http.get(format!("{}{path}", self.base)).bearer_auth(&self.token)
    }

    fn send<T: serde::de::DeserializeOwned>(&self, rb: reqwest::blocking::RequestBuilder) -> Result<T> {
        rb.send().and_then(|r| r.error_for_status()).map_err(err)?.json().map_err(err)
    }

    fn send_empty(&self, rb: reqwest::blocking::RequestBuilder) -> Result<()> {
        rb.send().and_then(|r| r.error_for_status()).map(|_| ()).map_err(err)
    }

    /// 送る分を送って、届いている分を取り込む。何度呼んでも、結果は同じになる。
    pub fn sync_once(&self, store: &Store) -> Result<Report> {
        let mut report = Report::default();
        let setting = |k: &str| store.setting(k).ok().flatten().and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);

        // 送る: サーバーが知らない更新があるもの（取り込んだだけのものは含まれない）
        let changed = store.unsynced_sessions().map_err(err)?;
        if !changed.is_empty() {
            let sessions: Vec<SessionDto> = changed
                .iter()
                .map(|r| SessionDto {
                    id: r.session.id.clone(),
                    start_ms: r.session.start_ms,
                    end_ms: r.session.end_ms,
                    counted_ms: r.session.counted_ms,
                    app: r.session.app.clone(),
                    project: r.session.project.clone(),
                    updated_ms: r.updated_ms,
                    deleted: r.deleted,
                    keys: r.session.keys,
                })
                .collect();
            self.send_empty(self.http.put(format!("{}/sessions", self.base)).bearer_auth(&self.token).json(&serde_json::json!({ "sessions": sessions })))?;
            report.pushed = sessions.len();
            let sent: Vec<(String, i64)> = changed.iter().map(|r| (r.session.id.clone(), r.updated_ms)).collect();
            store.mark_pushed(&sent).map_err(err)?;
        }

        // 取り込む: 前回の取り込みより後にサーバーで変わったもの
        let pulled_since = setting("sync_pulled");
        let remote: Vec<SessionDto> = self.send(self.get(&format!("/sessions?since={pulled_since}")))?;
        let mut newest = pulled_since;
        for d in remote {
            newest = newest.max(d.updated_ms);
            let r = Remote {
                session: Session {
                    id: d.id,
                    start_ms: d.start_ms,
                    end_ms: d.end_ms,
                    counted_ms: d.counted_ms,
                    app: d.app,
                    project: d.project,
                    material_id: 0,
                    source: "auto".into(),
                    note: String::new(),
                    keys: d.keys,
                },
                updated_ms: d.updated_ms,
                deleted: d.deleted,
            };
            if store.apply_remote(&r).map_err(err)? {
                report.pulled += 1;
            }
        }
        store.set_setting("sync_pulled", &newest.to_string()).map_err(err)?;
        Ok(report)
    }

    /// 自分の状態を送る。`state` は "active" / "thinking" / "idle"。
    /// `live_ms` と `live_keys` は、いま計測中のセッションの時間と打鍵数（友達の画面で、リアルタイムに増やすため）。
    pub fn put_presence(&self, state: &str, since_ms: i64, live_ms: i64, live_keys: i64) -> Result<()> {
        self.send_empty(self.http.put(format!("{}/presence", self.base)).bearer_auth(&self.token).json(
            &serde_json::json!({ "state": state, "since_ms": since_ms, "live_ms": live_ms, "live_keys": live_keys }),
        ))
    }

    /// フレンド一覧。`today` と `week` は、今日と今週の始まり（UNIX ミリ秒）。
    pub fn friends(&self, today: i64, week: i64) -> Result<Vec<Friend>> {
        self.send(self.get(&format!("/friends?today={today}&week={week}")))
    }

    /// 自分とフレンドの日ごとの勉強時間。`from` は最初の日の始まり（UNIX ミリ秒）、`days` は日数（最大 60）。
    pub fn compare(&self, from: i64, days: i64) -> Result<Vec<CompareRow>> {
        self.send(self.get(&format!("/compare?from={from}&days={days}")))
    }

    /// 投稿する（自分と、承認済みの友達に見える。1 件 500 文字まで）。
    pub fn post(&self, body: &str) -> Result<()> {
        self.send_empty(self.http.post(format!("{}/timeline", self.base)).bearer_auth(&self.token).json(&serde_json::json!({ "body": body })))
    }

    /// 自分と友達の投稿を、新しい順に取る（100 件）。
    pub fn timeline(&self) -> Result<Vec<Post>> {
        self.send(self.get("/timeline"))
    }

    /// 自分の投稿を消す。
    pub fn delete_post(&self, id: i64) -> Result<()> {
        self.send_empty(self.http.delete(format!("{}/timeline/{id}", self.base)).bearer_auth(&self.token))
    }

    /// 招待コードを作る。
    pub fn create_invite(&self) -> Result<String> {
        let v: serde_json::Value = self.send(self.http.post(format!("{}/invites", self.base)).bearer_auth(&self.token))?;
        v["code"].as_str().map(str::to_string).ok_or_else(|| "コードがありません".into())
    }

    /// 招待コードを入力する（相手に申請が届く）。
    pub fn accept_invite(&self, code: &str) -> Result<()> {
        self.send_empty(self.http.post(format!("{}/invites/accept", self.base)).bearer_auth(&self.token).json(&serde_json::json!({ "code": code })))
    }

    /// 自分に届いている申請。
    pub fn requests(&self) -> Result<Vec<FriendRequest>> {
        self.send(self.get("/friends/requests"))
    }

    pub fn approve(&self, user_id: i64) -> Result<()> {
        self.send_empty(self.http.post(format!("{}/friends/{user_id}/approve", self.base)).bearer_auth(&self.token))
    }

    pub fn unfriend(&self, user_id: i64) -> Result<()> {
        self.send_empty(self.http.delete(format!("{}/friends/{user_id}", self.base)).bearer_auth(&self.token))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn 承認待ちの応答を読む() {
        use serde_json::json;
        assert_eq!(parse_poll(&json!({"error": "authorization_pending"})), Poll::Pending);
        assert_eq!(parse_poll(&json!({"error": "slow_down"})), Poll::SlowDown);
        assert_eq!(parse_poll(&json!({"error": "expired_token"})), Poll::Expired);
        assert_eq!(parse_poll(&json!({"error": "access_denied"})), Poll::Denied);
        assert_eq!(parse_poll(&json!({"access_token": "gho_x", "token_type": "bearer"})), Poll::Granted("gho_x".into()));
        assert_eq!(parse_poll(&json!({})), Poll::Expired);
    }

    /// 本物のサーバー（偽の GitHub 確認つき）を、空いているポートで起動する。
    fn start_server() -> String {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let verifier: kstudy_server::Verifier = Arc::new(|t: String| {
                    Box::pin(async move {
                        let n: i64 = t.strip_prefix("gh-")?.parse().ok()?;
                        Some(kstudy_server::GithubUser { id: n, login: format!("user{n}"), avatar_url: String::new() })
                    })
                });
                let state = kstudy_server::new_state(rusqlite_memory(), verifier).unwrap();
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                tx.send(listener.local_addr().unwrap().port()).unwrap();
                axum_serve(listener, kstudy_server::router(state)).await;
            });
        });
        format!("http://127.0.0.1:{}", rx.recv().unwrap())
    }

    fn rusqlite_memory() -> kstudy_server::Db {
        kstudy_server::Db::open_in_memory().unwrap()
    }

    async fn axum_serve(listener: tokio::net::TcpListener, app: kstudy_server::Router) {
        kstudy_server::serve(listener, app).await;
    }

    fn session(start: i64, counted: i64) -> Session {
        Session::auto(start, start + counted, counted, "devenv.exe", "Prest")
    }

    #[test]
    fn 二台のpcで同期できる() {
        let base = start_server();
        let pc1 = Client::login(&base, "gh-1").unwrap();
        let pc2 = Client::login(&base, "gh-1").unwrap(); // 同じ GitHub アカウント、別の PC
        let (s1, s2) = (Store::open_in_memory().unwrap(), Store::open_in_memory().unwrap());

        let a = session(1_000_000, 60_000);
        s1.upsert_session(&a, 1_000).unwrap();
        assert_eq!(pc1.sync_once(&s1).unwrap(), Report { pushed: 1, pulled: 0 });
        assert_eq!(pc2.sync_once(&s2).unwrap().pulled, 1);
        assert_eq!(s2.session(&a.id).unwrap().unwrap().counted_ms, 60_000);

        // もう一度同期しても、何も動かない
        assert_eq!(pc1.sync_once(&s1).unwrap(), Report { pushed: 0, pulled: 0 });
        assert_eq!(pc2.sync_once(&s2).unwrap(), Report { pushed: 0, pulled: 0 });

        // PC2 で消すと、PC1 からも消える
        s2.delete_session(&a.id, 2_000).unwrap();
        assert_eq!(pc2.sync_once(&s2).unwrap().pushed, 1);
        assert_eq!(pc1.sync_once(&s1).unwrap().pulled, 1);
        assert_eq!(s1.session(&a.id).unwrap(), None);
    }

    #[test]
    fn 招待からフレンド表示まで() {
        let base = start_server();
        let me = Client::login(&base, "gh-1").unwrap();
        let friend = Client::login(&base, "gh-2").unwrap();
        let friend_store = Store::open_in_memory().unwrap();

        let code = me.create_invite().unwrap();
        friend.accept_invite(&code).unwrap();
        let reqs = me.requests().unwrap();
        assert_eq!(reqs.len(), 1);
        me.approve(reqs[0].user_id).unwrap();

        let now = 5_000_000_000_000i64;
        friend_store.upsert_session(&session(now - 1_000, 600_000), now).unwrap();
        friend.sync_once(&friend_store).unwrap();
        friend.put_presence("active", now - 60_000, 0, 0).unwrap();

        let list = me.friends(now - 3_600_000, now - 86_400_000 * 7).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "user2");
        assert_eq!(list[0].today_ms, 600_000);
        assert_eq!(list[0].state, "active");

        let rows = me.compare(now - 86_400_000, 7).unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows[0].is_me && rows[0].days.len() == 7);
        assert_eq!(rows[1].name, "user2");
        assert_eq!(rows[1].days.iter().sum::<i64>(), 600_000);

        me.unfriend(list[0].user_id).unwrap();
        assert!(me.friends(0, 0).unwrap().is_empty());
    }

    #[test]
    fn 偽のトークンではログインできない() {
        let base = start_server();
        assert!(Client::login(&base, "bad").is_err());
    }
}
