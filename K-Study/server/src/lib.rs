//! K-Study のサーバー。ログイン（GitHub）、セッションの同期、フレンド、状態の配信。
//! 友達に見せるのは、合計時間と状態だけ。セッションの時刻やプロジェクト名は見せない。

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{get, post, put};
pub use axum::Router;
use axum::Json;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// 最後の通信からこの時間がたつと、オフラインとみなす。
const OFFLINE_AFTER_MS: i64 = 90_000;
/// 招待コードの有効期間（24 時間）。
const INVITE_TTL_MS: i64 = 86_400_000;

/// テストや他のクレートが、サーバーを組み立てるのに使う。

pub use rusqlite::Connection as Db;

/// 組み立てた `Router` を、開いたポートで動かす。
pub async fn serve(listener: tokio::net::TcpListener, app: Router) {
    axum::serve(listener, app).await.unwrap();
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// GitHub のトークンから本人を確かめた結果。
#[derive(Debug, Clone)]
pub struct GithubUser {
    pub id: i64,
    pub login: String,
    pub avatar_url: String,
}

/// GitHub のトークンを確かめる処理。本番は GitHub の API を呼び、テストは偽物に差し替える。
pub type Verifier =
    Arc<dyn Fn(String) -> Pin<Box<dyn Future<Output = Option<GithubUser>> + Send>> + Send + Sync>;

/// 本番の確かめ方: `GET https://api.github.com/user`。
pub fn github_verifier() -> Verifier {
    Arc::new(|token: String| {
        Box::pin(async move {
            #[derive(Deserialize)]
            struct U {
                id: i64,
                login: String,
                avatar_url: String,
            }
            let res = reqwest::Client::new()
                .get("https://api.github.com/user")
                .header("User-Agent", "K-Study-Server")
                .header("Accept", "application/vnd.github+json")
                .bearer_auth(token)
                .send()
                .await
                .ok()?;
            if !res.status().is_success() {
                return None;
            }
            let u: U = res.json().await.ok()?;
            Some(GithubUser { id: u.id, login: u.login, avatar_url: u.avatar_url })
        })
    })
}

pub struct AppState {
    db: Mutex<Connection>,
    verifier: Verifier,
}

type Shared = Arc<AppState>;

pub fn new_state(db: Connection, verifier: Verifier) -> rusqlite::Result<Shared> {
    db.execute_batch(
        "PRAGMA journal_mode = WAL;
         CREATE TABLE IF NOT EXISTS users(
             id INTEGER PRIMARY KEY AUTOINCREMENT,
             github_id INTEGER NOT NULL UNIQUE,
             name TEXT NOT NULL,
             avatar_url TEXT NOT NULL DEFAULT ''
         );
         CREATE TABLE IF NOT EXISTS tokens(
             hash TEXT PRIMARY KEY,
             user_id INTEGER NOT NULL REFERENCES users(id)
         );
         CREATE TABLE IF NOT EXISTS sessions(
             user_id INTEGER NOT NULL,
             id TEXT NOT NULL,
             start_ms INTEGER NOT NULL,
             end_ms INTEGER NOT NULL,
             counted_ms INTEGER NOT NULL,
             app TEXT NOT NULL DEFAULT '',
             project TEXT NOT NULL DEFAULT '',
             updated_ms INTEGER NOT NULL,
             deleted INTEGER NOT NULL DEFAULT 0,
             keys INTEGER NOT NULL DEFAULT 0,
             PRIMARY KEY(user_id, id)
         );
         CREATE TABLE IF NOT EXISTS invites(
             code TEXT PRIMARY KEY,
             owner_id INTEGER NOT NULL,
             expires_ms INTEGER NOT NULL,
             used INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS friendships(
             owner_id INTEGER NOT NULL,
             friend_id INTEGER NOT NULL,
             status TEXT NOT NULL,
             PRIMARY KEY(owner_id, friend_id)
         );
         CREATE TABLE IF NOT EXISTS presence(
             user_id INTEGER PRIMARY KEY,
             state TEXT NOT NULL,
             since_ms INTEGER NOT NULL,
             seen_ms INTEGER NOT NULL
         );",
    )?;
    Ok(Arc::new(AppState { db: Mutex::new(db), verifier }))
}

// ---- 型 ----

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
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
    #[serde(default)]
    pub keys: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct FriendDto {
    pub user_id: i64,
    pub name: String,
    pub avatar_url: String,
    /// "active" / "thinking" / "idle" / "offline"
    pub state: String,
    pub since_ms: i64,
    pub today_ms: i64,
    pub week_ms: i64,
}

fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers.get("authorization")?.to_str().ok()?.strip_prefix("Bearer ")
}

/// ヘッダーのトークンから、ユーザー ID を求める。
fn auth(state: &AppState, headers: &HeaderMap) -> Result<i64, StatusCode> {
    let token = bearer(headers).ok_or(StatusCode::UNAUTHORIZED)?;
    let db = state.db.lock().unwrap();
    db.query_row("SELECT user_id FROM tokens WHERE hash=?1", params![hash_token(token)], |r| r.get(0))
        .optional()
        .map_err(internal)?
        .ok_or(StatusCode::UNAUTHORIZED)
}

fn internal<E>(_: E) -> StatusCode {
    StatusCode::INTERNAL_SERVER_ERROR
}

// ---- ログイン ----

#[derive(Deserialize)]
struct LoginReq {
    github_token: String,
}

#[derive(Serialize)]
struct LoginRes {
    token: String,
    user_id: i64,
    name: String,
}

/// アプリが GitHub のデバイスフローで得たトークンを送ると、本人を確かめて、このサーバー用のトークンを返す。
/// GitHub のトークンは保存しない。
async fn login(State(st): State<Shared>, Json(req): Json<LoginReq>) -> Result<Json<LoginRes>, StatusCode> {
    let gh = (st.verifier)(req.github_token).await.ok_or(StatusCode::UNAUTHORIZED)?;
    let db = st.db.lock().unwrap();
    db.execute(
        "INSERT INTO users(github_id,name,avatar_url) VALUES(?1,?2,?3)
         ON CONFLICT(github_id) DO UPDATE SET avatar_url=?3",
        params![gh.id, gh.login, gh.avatar_url],
    )
    .map_err(internal)?;
    let (user_id, name): (i64, String) = db
        .query_row("SELECT id,name FROM users WHERE github_id=?1", params![gh.id], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(internal)?;
    let token = format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());
    db.execute("INSERT INTO tokens(hash,user_id) VALUES(?1,?2)", params![hash_token(&token), user_id]).map_err(internal)?;
    Ok(Json(LoginRes { token, user_id, name }))
}

// ---- 同期 ----

#[derive(Deserialize)]
struct PushReq {
    sessions: Vec<SessionDto>,
}

/// セッションを受け取る。同じ ID は、更新時刻が新しいほうを残す（何度届いても同じ結果になる）。
async fn push_sessions(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<PushReq>) -> Result<StatusCode, StatusCode> {
    let uid = auth(&st, &headers)?;
    let db = st.db.lock().unwrap();
    let now = now_ms();
    for s in req.sessions {
        let updated = if s.updated_ms > 0 { s.updated_ms } else { now };
        db.execute(
            "INSERT INTO sessions(user_id,id,start_ms,end_ms,counted_ms,app,project,updated_ms,deleted,keys)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
             ON CONFLICT(user_id,id) DO UPDATE SET start_ms=?3,end_ms=?4,counted_ms=?5,app=?6,project=?7,updated_ms=?8,deleted=?9,keys=?10
             WHERE excluded.updated_ms >= sessions.updated_ms",
            params![uid, s.id, s.start_ms, s.end_ms, s.counted_ms, s.app, s.project, updated, s.deleted as i64, s.keys],
        )
        .map_err(internal)?;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct SinceQ {
    #[serde(default)]
    since: i64,
}

/// この時刻より後に更新された自分のセッションを返す（別の PC で取り込む）。
async fn pull_sessions(State(st): State<Shared>, headers: HeaderMap, Query(q): Query<SinceQ>) -> Result<Json<Vec<SessionDto>>, StatusCode> {
    let uid = auth(&st, &headers)?;
    let db = st.db.lock().unwrap();
    let mut stmt = db
        .prepare("SELECT id,start_ms,end_ms,counted_ms,app,project,updated_ms,deleted,keys FROM sessions WHERE user_id=?1 AND updated_ms>?2 ORDER BY updated_ms")
        .map_err(internal)?;
    let rows = stmt
        .query_map(params![uid, q.since], |r| {
            Ok(SessionDto {
                id: r.get(0)?,
                start_ms: r.get(1)?,
                end_ms: r.get(2)?,
                counted_ms: r.get(3)?,
                app: r.get(4)?,
                project: r.get(5)?,
                updated_ms: r.get(6)?,
                deleted: r.get::<_, i64>(7)? != 0,
                keys: r.get(8)?,
            })
        })
        .map_err(internal)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(internal)?;
    Ok(Json(rows))
}

// ---- 状態 ----

#[derive(Deserialize)]
struct PresenceReq {
    state: String,
    #[serde(default)]
    since_ms: i64,
}

/// 自分の状態を送る。状態が変わったときと、60 秒おきの生存確認で呼ぶ。
async fn put_presence(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<PresenceReq>) -> Result<StatusCode, StatusCode> {
    let uid = auth(&st, &headers)?;
    if !["active", "thinking", "idle"].contains(&req.state.as_str()) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let db = st.db.lock().unwrap();
    db.execute(
        "INSERT INTO presence(user_id,state,since_ms,seen_ms) VALUES(?1,?2,?3,?4)
         ON CONFLICT(user_id) DO UPDATE SET
             since_ms = CASE WHEN state=?2 THEN since_ms ELSE ?3 END, state=?2, seen_ms=?4",
        params![uid, req.state, if req.since_ms > 0 { req.since_ms } else { now_ms() }, now_ms()],
    )
    .map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---- フレンド ----

#[derive(Serialize)]
struct InviteRes {
    code: String,
    expires_ms: i64,
}

/// 招待コードを作る。24 時間、1 回だけ使える。
async fn create_invite(State(st): State<Shared>, headers: HeaderMap) -> Result<Json<InviteRes>, StatusCode> {
    let uid = auth(&st, &headers)?;
    let code: String = uuid::Uuid::new_v4().simple().to_string()[..8].to_uppercase();
    let expires = now_ms() + INVITE_TTL_MS;
    st.db.lock().unwrap()
        .execute("INSERT INTO invites(code,owner_id,expires_ms) VALUES(?1,?2,?3)", params![code, uid, expires])
        .map_err(internal)?;
    Ok(Json(InviteRes { code, expires_ms: expires }))
}

#[derive(Deserialize)]
struct AcceptReq {
    code: String,
}

/// 招待コードを入力する。コードの持ち主に「申請」が届く（承認されるまで、お互いは見えない）。
async fn accept_invite(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<AcceptReq>) -> Result<StatusCode, StatusCode> {
    let me = auth(&st, &headers)?;
    let db = st.db.lock().unwrap();
    let code = req.code.trim().to_uppercase();
    let row: Option<(i64, i64, i64)> = db
        .query_row("SELECT owner_id,expires_ms,used FROM invites WHERE code=?1", params![code], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .optional()
        .map_err(internal)?;
    let (owner, expires, used) = row.ok_or(StatusCode::NOT_FOUND)?;
    if used != 0 || expires < now_ms() {
        return Err(StatusCode::GONE);
    }
    if owner == me {
        return Err(StatusCode::BAD_REQUEST);
    }
    db.execute("UPDATE invites SET used=1 WHERE code=?1", params![code]).map_err(internal)?;
    // owner から見て、me が申請中。
    db.execute(
        "INSERT OR IGNORE INTO friendships(owner_id,friend_id,status) VALUES(?1,?2,'pending')",
        params![owner, me],
    )
    .map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
struct RequestDto {
    user_id: i64,
    name: String,
}

/// 自分に届いている申請。
async fn list_requests(State(st): State<Shared>, headers: HeaderMap) -> Result<Json<Vec<RequestDto>>, StatusCode> {
    let me = auth(&st, &headers)?;
    let db = st.db.lock().unwrap();
    let mut stmt = db
        .prepare("SELECT u.id,u.name FROM friendships f JOIN users u ON u.id=f.friend_id WHERE f.owner_id=?1 AND f.status='pending'")
        .map_err(internal)?;
    let rows = stmt
        .query_map(params![me], |r| Ok(RequestDto { user_id: r.get(0)?, name: r.get(1)? }))
        .map_err(internal)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(internal)?;
    Ok(Json(rows))
}

/// 申請を承認する。お互いに見えるようになる。
async fn approve(State(st): State<Shared>, headers: HeaderMap, Path(friend): Path<i64>) -> Result<StatusCode, StatusCode> {
    let me = auth(&st, &headers)?;
    let db = st.db.lock().unwrap();
    let n = db
        .execute("UPDATE friendships SET status='accepted' WHERE owner_id=?1 AND friend_id=?2 AND status='pending'", params![me, friend])
        .map_err(internal)?;
    if n == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    db.execute("INSERT OR REPLACE INTO friendships(owner_id,friend_id,status) VALUES(?1,?2,'accepted')", params![friend, me]).map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

/// フレンドを外す。お互いの表示がすぐ消える。
async fn unfriend(State(st): State<Shared>, headers: HeaderMap, Path(friend): Path<i64>) -> Result<StatusCode, StatusCode> {
    let me = auth(&st, &headers)?;
    st.db.lock().unwrap()
        .execute(
            "DELETE FROM friendships WHERE (owner_id=?1 AND friend_id=?2) OR (owner_id=?2 AND friend_id=?1)",
            params![me, friend],
        )
        .map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct RangeQ {
    /// 今日の始まり（クライアントのタイムゾーンでの 0 時、UNIX ミリ秒）。
    #[serde(default)]
    today: i64,
    /// 今週の始まり。
    #[serde(default)]
    week: i64,
}

fn friends_of(db: &Connection, me: i64, q: &RangeQ) -> rusqlite::Result<Vec<FriendDto>> {
    let now = now_ms();
    let mut stmt = db.prepare(
        "SELECT u.id,u.name,u.avatar_url,
                COALESCE(p.state,'offline'),COALESCE(p.since_ms,0),COALESCE(p.seen_ms,0),
                COALESCE((SELECT SUM(counted_ms) FROM sessions s WHERE s.user_id=u.id AND s.deleted=0 AND s.start_ms>=?2),0),
                COALESCE((SELECT SUM(counted_ms) FROM sessions s WHERE s.user_id=u.id AND s.deleted=0 AND s.start_ms>=?3),0)
         FROM friendships f JOIN users u ON u.id=f.friend_id
         LEFT JOIN presence p ON p.user_id=u.id
         WHERE f.owner_id=?1 AND f.status='accepted' ORDER BY u.name",
    )?;
    stmt.query_map(params![me, q.today, q.week], |r| {
        let state: String = r.get(3)?;
        let seen: i64 = r.get(5)?;
        let alive = now - seen <= OFFLINE_AFTER_MS;
        Ok(FriendDto {
            user_id: r.get(0)?,
            name: r.get(1)?,
            avatar_url: r.get(2)?,
            state: if alive { state } else { "offline".into() },
            since_ms: r.get(4)?,
            today_ms: r.get(6)?,
            week_ms: r.get(7)?,
        })
    })?
    .collect()
}

/// フレンド一覧（今日・今週の合計と状態つき）。
async fn list_friends(State(st): State<Shared>, headers: HeaderMap, Query(q): Query<RangeQ>) -> Result<Json<Vec<FriendDto>>, StatusCode> {
    let me = auth(&st, &headers)?;
    let db = st.db.lock().unwrap();
    friends_of(&db, me, &q).map(Json).map_err(internal)
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct CompareRow {
    pub user_id: i64,
    pub name: String,
    pub is_me: bool,
    /// `from` から 1 日ずつ。各日の勉強時間（ミリ秒）。
    pub days: Vec<i64>,
    /// 同じく、各日の打鍵数。
    pub keys: Vec<i64>,
}

#[derive(Deserialize)]
struct CompareQ {
    /// 最初の日の始まり（クライアントのタイムゾーンでの 0 時、UNIX ミリ秒）。
    from: i64,
    #[serde(default = "seven")]
    days: i64,
}

fn seven() -> i64 {
    7
}

/// 自分とフレンドの、日ごとの勉強時間を並べて返す（統計を比べる画面用）。
/// 見せるのは日ごとの合計だけ。セッションの時刻・プロジェクト名は含まない。
async fn compare(State(st): State<Shared>, headers: HeaderMap, Query(q): Query<CompareQ>) -> Result<Json<Vec<CompareRow>>, StatusCode> {
    let me = auth(&st, &headers)?;
    let days = q.days.clamp(1, 60);
    let db = st.db.lock().unwrap();
    let mut users: Vec<(i64, String)> = Vec::new();
    {
        let mut stmt = db
            .prepare(
                "SELECT id,name FROM users WHERE id=?1
                 UNION ALL
                 SELECT u.id,u.name FROM friendships f JOIN users u ON u.id=f.friend_id
                 WHERE f.owner_id=?1 AND f.status='accepted'",
            )
            .map_err(internal)?;
        let rows = stmt.query_map(params![me], |r| Ok((r.get(0)?, r.get(1)?))).map_err(internal)?;
        for r in rows {
            users.push(r.map_err(internal)?);
        }
    }
    // 自分を先頭に、フレンドは名前順。
    users[1..].sort_by(|a, b| a.1.cmp(&b.1));
    let mut out = Vec::new();
    for (id, name) in users {
        let mut per_day = vec![0i64; days as usize];
        let mut per_keys = vec![0i64; days as usize];
        let mut stmt = db
            .prepare(
                "SELECT CAST((start_ms-?2)/86400000 AS INTEGER) AS d, SUM(counted_ms), SUM(keys) FROM sessions
                 WHERE user_id=?1 AND deleted=0 AND start_ms>=?2 AND start_ms<?2+?3*86400000 GROUP BY d",
            )
            .map_err(internal)?;
        let rows = stmt.query_map(params![id, q.from, days], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))).map_err(internal)?;
        for r in rows {
            let (d, ms, keys) = r.map_err(internal)?;
            if (0..days).contains(&d) {
                per_day[d as usize] = ms;
                per_keys[d as usize] = keys;
            }
        }
        out.push(CompareRow { user_id: id, name, is_me: id == me, days: per_day, keys: per_keys });
    }
    Ok(Json(out))
}

/// 変化を知らせ続ける（SSE）。5 秒おきにフレンド一覧を作り、前回から変わったときだけ送る。
async fn stream_friends(State(st): State<Shared>, headers: HeaderMap, Query(q): Query<RangeQ>) -> Result<Sse<impl futures_core::Stream<Item = Result<Event, std::convert::Infallible>>>, StatusCode> {
    let me = auth(&st, &headers)?;
    let stream = async_stream::stream! {
        let mut last = String::new();
        loop {
            let json = {
                let db = st.db.lock().unwrap();
                friends_of(&db, me, &q).ok().and_then(|f| serde_json::to_string(&f).ok())
            };
            if let Some(json) = json {
                if json != last {
                    last = json.clone();
                    yield Ok(Event::default().event("friends").data(json));
                }
            }
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    };
    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

/// 退会する。サーバーにある自分のデータを、すべて消す。
async fn delete_me(State(st): State<Shared>, headers: HeaderMap) -> Result<StatusCode, StatusCode> {
    let me = auth(&st, &headers)?;
    let db = st.db.lock().unwrap();
    for sql in [
        "DELETE FROM sessions WHERE user_id=?1",
        "DELETE FROM presence WHERE user_id=?1",
        "DELETE FROM invites WHERE owner_id=?1",
        "DELETE FROM friendships WHERE owner_id=?1 OR friend_id=?1",
        "DELETE FROM tokens WHERE user_id=?1",
        "DELETE FROM users WHERE id=?1",
    ] {
        db.execute(sql, params![me]).map_err(internal)?;
    }
    Ok(StatusCode::NO_CONTENT)
}

pub fn router(state: Shared) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/auth/github", post(login))
        .route("/sessions", put(push_sessions).get(pull_sessions))
        .route("/presence", put(put_presence))
        .route("/invites", post(create_invite))
        .route("/invites/accept", post(accept_invite))
        .route("/friends", get(list_friends))
        .route("/friends/stream", get(stream_friends))
        .route("/compare", get(compare))
        .route("/friends/requests", get(list_requests))
        .route("/friends/{id}/approve", post(approve))
        .route("/friends/{id}", axum::routing::delete(unfriend))
        .route("/me", axum::routing::delete(delete_me))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, header};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn fake_verifier() -> Verifier {
        // トークンが "gh-<数字>" なら、その数字の GitHub ユーザーとして通す。
        Arc::new(|t: String| {
            Box::pin(async move {
                let n: i64 = t.strip_prefix("gh-")?.parse().ok()?;
                Some(GithubUser { id: n, login: format!("user{n}"), avatar_url: String::new() })
            })
        })
    }

    fn app() -> Router {
        router(new_state(Connection::open_in_memory().unwrap(), fake_verifier()).unwrap())
    }

    async fn call(app: &Router, method: &str, uri: &str, token: Option<&str>, body: Option<serde_json::Value>) -> (StatusCode, serde_json::Value) {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        let body = match body {
            Some(b) => {
                req = req.header(header::CONTENT_TYPE, "application/json");
                Body::from(b.to_string())
            }
            None => Body::empty(),
        };
        let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null))
    }

    async fn login_as(app: &Router, n: i64) -> (String, i64) {
        let (s, v) = call(app, "POST", "/auth/github", None, Some(serde_json::json!({"github_token": format!("gh-{n}")}))).await;
        assert_eq!(s, StatusCode::OK);
        (v["token"].as_str().unwrap().to_string(), v["user_id"].as_i64().unwrap())
    }

    fn sess_k(id: &str, start: i64, counted: i64, updated: i64, keys: i64) -> serde_json::Value {
        serde_json::json!({"id": id, "start_ms": start, "end_ms": start + counted, "counted_ms": counted, "updated_ms": updated, "keys": keys})
    }

    fn sess(id: &str, start: i64, counted: i64, updated: i64) -> serde_json::Value {
        serde_json::json!({"id": id, "start_ms": start, "end_ms": start + counted, "counted_ms": counted, "updated_ms": updated})
    }

    #[tokio::test]
    async fn 偽のgithubトークンは通らない() {
        let app = app();
        let (s, _) = call(&app, "POST", "/auth/github", None, Some(serde_json::json!({"github_token": "bad"}))).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
        let (s, _) = call(&app, "GET", "/sessions", None, None).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
        let (s, _) = call(&app, "GET", "/sessions", Some("invalid-token"), None).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn 同じ人は何回ログインしても同じユーザー() {
        let app = app();
        let (_, a) = login_as(&app, 1).await;
        let (_, b) = login_as(&app, 1).await;
        assert_eq!(a, b);
    }

    #[tokio::test]
    async fn 同期は何度送っても重複せず_新しいほうが残る() {
        let app = app();
        let (t, _) = login_as(&app, 1).await;
        let body = serde_json::json!({"sessions": [sess("a", 1000, 5000, 10)]});
        call(&app, "PUT", "/sessions", Some(&t), Some(body.clone())).await;
        call(&app, "PUT", "/sessions", Some(&t), Some(body)).await; // 同じものをもう一度
        call(&app, "PUT", "/sessions", Some(&t), Some(serde_json::json!({"sessions": [sess("a", 1000, 9000, 20)]}))).await;
        call(&app, "PUT", "/sessions", Some(&t), Some(serde_json::json!({"sessions": [sess("a", 1000, 1, 5)]}))).await; // 古い更新は負ける
        let (_, v) = call(&app, "GET", "/sessions?since=0", Some(&t), None).await;
        assert_eq!(v.as_array().unwrap().len(), 1);
        assert_eq!(v[0]["counted_ms"], 9000);
        let (_, v) = call(&app, "GET", "/sessions?since=20", Some(&t), None).await;
        assert!(v.as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn 他人のセッションは読めない() {
        let app = app();
        let (t1, _) = login_as(&app, 1).await;
        let (t2, _) = login_as(&app, 2).await;
        call(&app, "PUT", "/sessions", Some(&t1), Some(serde_json::json!({"sessions": [sess("a", 1, 1, 1)]}))).await;
        let (_, v) = call(&app, "GET", "/sessions?since=0", Some(&t2), None).await;
        assert!(v.as_array().unwrap().is_empty());
    }

    /// 招待 → 申請 → 承認までを通す。戻り値は（トークン 1、トークン 2、ユーザー 1 の ID、ユーザー 2 の ID）。
    async fn make_friends(app: &Router) -> (String, String, i64, i64) {
        let (t1, u1) = login_as(app, 1).await;
        let (t2, u2) = login_as(app, 2).await;
        let (_, inv) = call(app, "POST", "/invites", Some(&t1), None).await;
        let code = inv["code"].as_str().unwrap().to_string();
        let (s, _) = call(app, "POST", "/invites/accept", Some(&t2), Some(serde_json::json!({"code": code}))).await;
        assert_eq!(s, StatusCode::NO_CONTENT);
        let (_, reqs) = call(app, "GET", "/friends/requests", Some(&t1), None).await;
        assert_eq!(reqs[0]["user_id"], u2);
        let (s, _) = call(app, "POST", &format!("/friends/{u2}/approve"), Some(&t1), None).await;
        assert_eq!(s, StatusCode::NO_CONTENT);
        (t1, t2, u1, u2)
    }

    #[tokio::test]
    async fn 承認されるまでは見えず_承認するとお互いに見える() {
        let app = app();
        let (t1, _) = login_as(&app, 1).await;
        let (t2, _) = login_as(&app, 2).await;
        let (_, inv) = call(&app, "POST", "/invites", Some(&t1), None).await;
        call(&app, "POST", "/invites/accept", Some(&t2), Some(serde_json::json!({"code": inv["code"]}))).await;
        let (_, f) = call(&app, "GET", "/friends", Some(&t1), None).await;
        assert!(f.as_array().unwrap().is_empty()); // 申請中は見えない
        let (_, f) = call(&app, "GET", "/friends", Some(&t2), None).await;
        assert!(f.as_array().unwrap().is_empty());

        let app = self::app();
        let (t1, t2, u1, u2) = make_friends(&app).await;
        let (_, f) = call(&app, "GET", "/friends", Some(&t1), None).await;
        assert_eq!(f[0]["user_id"], u2);
        let (_, f) = call(&app, "GET", "/friends", Some(&t2), None).await;
        assert_eq!(f[0]["user_id"], u1);
    }

    #[tokio::test]
    async fn 招待コードは1回だけ_自分のコードは使えない() {
        let app = app();
        let (t1, _) = login_as(&app, 1).await;
        let (t2, _) = login_as(&app, 2).await;
        let (t3, _) = login_as(&app, 3).await;
        let (_, inv) = call(&app, "POST", "/invites", Some(&t1), None).await;
        let body = serde_json::json!({"code": inv["code"]});
        let (s, _) = call(&app, "POST", "/invites/accept", Some(&t1), Some(body.clone())).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
        let (s, _) = call(&app, "POST", "/invites/accept", Some(&t2), Some(body.clone())).await;
        assert_eq!(s, StatusCode::NO_CONTENT);
        let (s, _) = call(&app, "POST", "/invites/accept", Some(&t3), Some(body)).await;
        assert_eq!(s, StatusCode::GONE);
        let (s, _) = call(&app, "POST", "/invites/accept", Some(&t3), Some(serde_json::json!({"code": "NOTEXIST"}))).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn フレンドには合計と状態だけが見える() {
        let app = app();
        let (t1, t2, _, u2) = make_friends(&app).await;
        let now = now_ms();
        call(&app, "PUT", "/sessions", Some(&t2), Some(serde_json::json!({"sessions": [
            sess("a", now - 1000, 600_000, now), sess("b", now - 5 * 86_400_000, 300_000, now)]}))).await;
        call(&app, "PUT", "/presence", Some(&t2), Some(serde_json::json!({"state": "active"}))).await;
        let q = format!("/friends?today={}&week={}", now - 3_600_000, now - 7 * 86_400_000);
        let (_, f) = call(&app, "GET", &q, Some(&t1), None).await;
        assert_eq!(f[0]["user_id"], u2);
        assert_eq!(f[0]["today_ms"], 600_000);
        assert_eq!(f[0]["week_ms"], 900_000);
        assert_eq!(f[0]["state"], "active");
        // 生のセッションの情報（プロジェクト名など）は含まれない
        assert!(f[0].get("project").is_none() && f[0].get("sessions").is_none());
    }

    #[tokio::test]
    async fn 状態を一度も送っていない友達はオフライン() {
        let app = app();
        let (t1, _, _, _) = make_friends(&app).await;
        let (_, f) = call(&app, "GET", "/friends", Some(&t1), None).await;
        assert_eq!(f[0]["state"], "offline");
    }

    #[tokio::test]
    async fn 不正な状態は断る() {
        let app = app();
        let (t, _) = login_as(&app, 1).await;
        let (s, _) = call(&app, "PUT", "/presence", Some(&t), Some(serde_json::json!({"state": "hacking"}))).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn フレンドを外すとお互いの表示が消える() {
        let app = app();
        let (t1, t2, _, u2) = make_friends(&app).await;
        call(&app, "DELETE", &format!("/friends/{u2}"), Some(&t1), None).await;
        let (_, f) = call(&app, "GET", "/friends", Some(&t1), None).await;
        assert!(f.as_array().unwrap().is_empty());
        let (_, f) = call(&app, "GET", "/friends", Some(&t2), None).await;
        assert!(f.as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn 退会すると全部消えてトークンも使えない() {
        let app = app();
        let (t1, t2, _, _) = make_friends(&app).await;
        call(&app, "PUT", "/sessions", Some(&t1), Some(serde_json::json!({"sessions": [sess("a", 1, 1, 1)]}))).await;
        let (s, _) = call(&app, "DELETE", "/me", Some(&t1), None).await;
        assert_eq!(s, StatusCode::NO_CONTENT);
        let (s, _) = call(&app, "GET", "/sessions?since=0", Some(&t1), None).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
        let (_, f) = call(&app, "GET", "/friends", Some(&t2), None).await;
        assert!(f.as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn 比較は自分とフレンドの日ごとの合計だけを返す() {
        let app = app();
        let (t1, t2, _, u2) = make_friends(&app).await;
        let day = 86_400_000i64;
        let from = 10 * day;
        // 自分: 0 日目に 30 分と 10 分。フレンド: 2 日目に 60 分。期間の外（-1 日目と 7 日目）は入らない
        call(&app, "PUT", "/sessions", Some(&t1), Some(serde_json::json!({"sessions": [
            sess_k("a", from + 1000, 1_800_000, 1, 700), sess_k("b", from + 5000, 600_000, 1, 300), sess("c", from - 1000, 999, 1)]}))).await;
        call(&app, "PUT", "/sessions", Some(&t2), Some(serde_json::json!({"sessions": [
            sess("d", from + 2 * day + 1000, 3_600_000, 1), sess("e", from + 7 * day, 5, 1)]}))).await;
        let (s, v) = call(&app, "GET", &format!("/compare?from={from}&days=7"), Some(&t1), None).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v.as_array().unwrap().len(), 2);
        assert_eq!(v[0]["is_me"], true);
        assert_eq!(v[0]["days"][0], 2_400_000);
        assert_eq!(v[0]["keys"][0], 1000); // 打鍵数も、日ごとに足される
        assert_eq!(v[1]["keys"][2], 0);
        assert_eq!(v[0]["days"].as_array().unwrap().len(), 7);
        assert_eq!(v[1]["user_id"], u2);
        assert_eq!(v[1]["days"][2], 3_600_000);
        assert_eq!(v[1]["days"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).sum::<i64>(), 3_600_000);
        // フレンドでない人は含まれない
        let (t3, _) = login_as(&app, 3).await;
        let (_, v) = call(&app, "GET", &format!("/compare?from={from}&days=7"), Some(&t3), None).await;
        assert_eq!(v.as_array().unwrap().len(), 1);
    }
}
