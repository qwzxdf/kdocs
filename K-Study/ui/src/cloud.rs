//! 画面から、ログインとフレンドの操作をする。通信は時間がかかるので、すべて別のスレッドで行い、
//! 結果を `Cloud` に書く。画面は 5 秒おきに `Cloud` を読んで描き直す。

use std::sync::{Arc, Mutex};
use std::time::Duration;

use kstudy_store::Store;
use kstudy_sync::{Client, CompareRow, Friend, FriendRequest, Poll, Post};

/// K-Study の GitHub OAuth App の Client ID。秘密ではない（Client Secret はデバイスフローでは使わない）。
pub const GITHUB_CLIENT_ID: &str = "Ov23liWO7mhT805n9URj";
pub const DEFAULT_SERVER: &str = "https://kstudy.kstudy-worker.workers.dev";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    LoggedOut,
    /// GitHub で承認するのを待っている。
    Waiting { user_code: String, uri: String },
    LoggedIn,
}

#[derive(Clone, Debug)]
pub struct Cloud {
    pub phase: Phase,
    pub friends: Vec<Friend>,
    pub requests: Vec<FriendRequest>,
    pub invite: Option<String>,
    /// 比べる画面のデータ（自分が先頭）。
    pub compare: Vec<CompareRow>,
    /// 画面に出すひとこと（失敗の理由など）。
    pub message: String,
    /// タイムライン（新しい順）。自分と友達の投稿。
    pub timeline: Vec<Post>,
}

pub type Shared = Arc<Mutex<Cloud>>;

pub fn new_shared(db: &str) -> Shared {
    let logged_in = !db.is_empty()
        && Store::open(db).ok().and_then(|s| s.setting("token").ok().flatten()).is_some_and(|t| !t.is_empty());
    Arc::new(Mutex::new(Cloud {
        phase: if logged_in { Phase::LoggedIn } else { Phase::LoggedOut },
        friends: vec![],
        requests: vec![],
        invite: None,
        compare: vec![],
        message: String::new(),
        timeline: vec![],
    }))
}

fn set(shared: &Shared, f: impl FnOnce(&mut Cloud)) {
    if let Ok(mut g) = shared.lock() {
        f(&mut g);
    }
}

fn client(db: &str) -> Result<Client, String> {
    let store = Store::open(db).map_err(|e| e.to_string())?;
    let url = store.setting("server_url").ok().flatten().unwrap_or_else(|| DEFAULT_SERVER.into());
    let token = store.setting("token").ok().flatten().filter(|t| !t.is_empty()).ok_or("ログインしていません")?;
    Ok(Client::new(&url, &token))
}

/// GitHub のデバイスフローでログインする。承認を待つ間、コードを画面に出す。
pub fn login(db: String, shared: Shared) {
    std::thread::spawn(move || {
        let store = match Store::open(&db) {
            Ok(s) => s,
            Err(e) => return set(&shared, |c| c.message = e.to_string()),
        };
        let client_id = store
            .setting("github_client_id")
            .ok()
            .flatten()
            .filter(|v| !v.trim().is_empty())
            .or_else(|| std::env::var("KSTUDY_GITHUB_CLIENT_ID").ok().filter(|v| !v.trim().is_empty()))
            .unwrap_or_else(|| GITHUB_CLIENT_ID.into());
        let code = match kstudy_sync::start_device_flow(&client_id) {
            Ok(c) => c,
            Err(e) => return set(&shared, |c| c.message = format!("ログインを始められません: {e}")),
        };
        set(&shared, |c| {
            c.message.clear();
            c.phase = Phase::Waiting { user_code: code.user_code.clone(), uri: code.verification_uri.clone() };
        });
        let _ = std::process::Command::new("cmd").args(["/C", "start", "", &code.verification_uri]).spawn();

        let mut interval = code.interval.max(5);
        let mut waited = 0;
        while waited < code.expires_in {
            std::thread::sleep(Duration::from_secs(interval));
            waited += interval;
            match kstudy_sync::poll_device_flow(&client_id, &code.device_code) {
                Ok(Poll::Pending) => {}
                Ok(Poll::SlowDown) => interval += 5,
                Ok(Poll::Granted(gh)) => {
                    let url = store.setting("server_url").ok().flatten().unwrap_or_else(|| DEFAULT_SERVER.into());
                    match Client::login(&url, &gh) {
                        Ok(cl) => {
                            let _ = store.set_setting("server_url", &url);
                            let _ = store.set_setting("token", cl.token());
                            return set(&shared, |c| c.phase = Phase::LoggedIn);
                        }
                        Err(e) => return fail(&shared, format!("サーバーにつながりません: {e}")),
                    }
                }
                Ok(Poll::Expired) => return fail(&shared, "時間切れです。もう一度ログインしてください".into()),
                Ok(Poll::Denied) => return fail(&shared, "ログインが拒否されました".into()),
                Err(e) => return fail(&shared, format!("確認に失敗しました: {e}")),
            }
        }
        fail(&shared, "時間切れです。もう一度ログインしてください".into());
    });
}

fn fail(shared: &Shared, msg: String) {
    set(shared, |c| {
        c.phase = Phase::LoggedOut;
        c.message = msg;
    });
}

/// フレンドと申請を読み直す。
pub fn refresh(db: String, shared: Shared, today_start: i64, week_start: i64) {
    std::thread::spawn(move || {
        let result = client(&db).and_then(|cl| Ok((cl.friends(today_start, week_start)?, cl.requests()?)));
        match result {
            Ok((friends, requests)) => set(&shared, |c| {
                c.friends = friends;
                c.requests = requests;
                c.message.clear();
            }),
            Err(e) => set(&shared, |c| c.message = format!("つながりません: {e}")),
        }
    });
}

/// 比べる画面のデータを読み直す。`from` は最初の日の始まり、`days` は 7 か 30。
pub fn refresh_compare(db: String, shared: Shared, from: i64, days: i64) {
    std::thread::spawn(move || match client(&db).and_then(|c| c.compare(from, days)) {
        Ok(rows) => set(&shared, |c| c.compare = rows),
        Err(e) => set(&shared, |c| c.message = format!("つながりません: {e}")),
    });
}

/// タイムラインを読み直す。
pub fn timeline_refresh(db: String, shared: Shared) {
    std::thread::spawn(move || match client(&db).and_then(|c| c.timeline()) {
        Ok(t) => set(&shared, |c| c.timeline = t),
        Err(e) => set(&shared, |c| c.message = format!("つながりません: {e}")),
    });
}

/// 投稿して、タイムラインを読み直す。
pub fn post(db: String, shared: Shared, body: String) {
    std::thread::spawn(move || {
        if let Err(e) = client(&db).and_then(|c| c.post(&body)) {
            return set(&shared, |c| c.message = format!("投稿できませんでした: {e}"));
        }
        timeline_refresh(db, shared);
    });
}

/// 自分の投稿を消して、タイムラインを読み直す。
pub fn delete_post(db: String, shared: Shared, id: i64) {
    std::thread::spawn(move || {
        if let Err(e) = client(&db).and_then(|c| c.delete_post(id)) {
            return set(&shared, |c| c.message = format!("消せませんでした: {e}"));
        }
        timeline_refresh(db, shared);
    });
}

/// 開発者モード用: 通信せずに、自分の投稿を足す。少しあとに、友達が返事をする。
pub fn dev_post(shared: Shared, body: String) {
    let next_id = |c: &Cloud| c.timeline.iter().map(|m| m.id).max().unwrap_or(0) + 1;
    let now = || kstudy_tracker::win::now_ms() as i64;
    set(&shared, |c| {
        let id = next_id(c);
        c.timeline.insert(0, Post { id, user_id: 0, name: "you".into(), from_me: true, body, sent_ms: now() });
    });
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(2));
        set(&shared, |c| {
            let id = next_id(c);
            c.timeline.insert(0, Post { id, user_id: 1, name: "mika".into(), from_me: false, body: "了解！".into(), sent_ms: now() });
        });
    });
}

pub fn make_invite(db: String, shared: Shared) {
    std::thread::spawn(move || match client(&db).and_then(|c| c.create_invite()) {
        Ok(code) => set(&shared, |c| c.invite = Some(code)),
        Err(e) => set(&shared, |c| c.message = format!("コードを作れません: {e}")),
    });
}

/// 招待コードを入力する。相手に申請が届く。
pub fn accept(db: String, shared: Shared, code: String) {
    std::thread::spawn(move || match client(&db).and_then(|c| c.accept_invite(code.trim())) {
        Ok(()) => set(&shared, |c| c.message = "申請を送りました。相手が承認すると表示されます".into()),
        Err(e) => set(&shared, |c| c.message = format!("追加できません（コードが違うか、期限切れです）: {e}")),
    });
}

pub fn approve(db: String, shared: Shared, user_id: i64, today_start: i64, week_start: i64) {
    std::thread::spawn(move || {
        if let Err(e) = client(&db).and_then(|c| c.approve(user_id)) {
            return set(&shared, |c| c.message = format!("承認できません: {e}"));
        }
        refresh(db, shared, today_start, week_start);
    });
}

/// ログアウト: 保存したトークンを消す。サーバーのデータは残る（消すのは退会）。
pub fn logout(db: String, shared: Shared) {
    if let Ok(store) = Store::open(&db) {
        let _ = store.set_setting("token", "");
        // 設定を消す API はないので、空にする。読む側は、空を「ログインしていない」として扱う。
    }
    set(&shared, |c| {
        c.phase = Phase::LoggedOut;
        c.friends.clear();
        c.requests.clear();
        c.invite = None;
        c.timeline.clear();
    });
}

/// 見た目の確認用の例（`--demo`）。
pub fn demo() -> Shared {
    let f = |id, name: &str, state: &str, today, keys, week| Friend {
        user_id: id,
        name: name.into(),
        avatar_url: String::new(),
        state: state.into(),
        since_ms: 0,
        today_ms: today,
        today_keys: keys,
        week_ms: week,
    };
    Arc::new(Mutex::new(Cloud {
        phase: Phase::LoggedIn,
        friends: vec![
            f(1, "mika", "active", 5_400_000, 6_120, 22_000_000),
            f(2, "ren", "thinking", 3_100_000, 3_480, 14_500_000),
            f(3, "sota", "offline", 0, 0, 9_800_000),
        ],
        requests: vec![FriendRequest { user_id: 9, name: "haruka".into() }],
        invite: Some("7F3A9C21".into()),
        compare: demo_compare(),
        message: String::new(),
        timeline: demo_timeline(),
    }))
}

/// 見た目の確認用のタイムライン（新しい順）。
fn demo_timeline() -> Vec<Post> {
    let now = kstudy_tracker::win::now_ms() as i64;
    let m = |id, uid, name: &str, ago_min: i64, body: &str| Post { id, user_id: uid, name: name.into(), from_me: uid == 0, body: body.into(), sent_ms: now - ago_min * 60_000 };
    vec![
        m(4, 1, "mika", 3, "いっしょに終わらせよ"),
        m(3, 0, "you", 12, "おつかれ！こっちは今から VS 開く"),
        m(2, 2, "ren", 55, "ポインタのところ、やっとわかった。参照との違いは寿命の扱いだった"),
        m(1, 1, "mika", 140, "今日のノルマ、あと 1 時間で終わりそう"),
    ]
}

/// 見た目の確認用: 30 日ぶんの、4 人の日ごとの時間。
pub fn demo_compare() -> Vec<CompareRow> {
    let person = |id: i64, name: &str, me: bool, base: i64, rest_every: i64| CompareRow {
        user_id: id,
        name: name.into(),
        is_me: me,
        days: (0..30i64)
            .map(|d| if d % rest_every == 0 { 0 } else { (base + (d * 37 + id * 11) % 90) * 60_000 })
            .collect(),
        // 打鍵数は、1 分あたり 70〜130 打鍵くらい（人ごとに少し違う）
        keys: (0..30i64)
            .map(|d| if d % rest_every == 0 { 0 } else { (base + (d * 37 + id * 11) % 90) * (70 + id * 20 + d % 7 * 5) })
            .collect(),
    };
    vec![person(0, "you", true, 70, 5), person(1, "mika", false, 100, 7), person(2, "ren", false, 60, 4), person(3, "sota", false, 40, 3)]
}
