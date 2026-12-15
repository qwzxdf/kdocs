-- K-Study のサーバーのテーブル。`wrangler d1 migrations apply kstudy` で作る。
CREATE TABLE IF NOT EXISTS users(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    github_id INTEGER NOT NULL UNIQUE,
    name TEXT NOT NULL,
    avatar_url TEXT NOT NULL DEFAULT ''
);
-- トークンは、SHA-256 のハッシュだけを保存する（漏れても、そのままでは使えない）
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
    PRIMARY KEY(user_id, id)
);
CREATE INDEX IF NOT EXISTS sessions_by_start ON sessions(user_id, start_ms);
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
);
