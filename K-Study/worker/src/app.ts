// K-Study のサーバー（Cloudflare Workers + D1）。Rust 版（../server）と同じ API。
// 友達に見せるのは、合計時間と状態だけ。セッションの時刻やプロジェクト名は見せない。

/** D1 の、使う部分だけの型。テストでは Node の SQLite をこの形に包む。 */
export interface Stmt {
  bind(...v: unknown[]): Stmt;
  first<T = Record<string, unknown>>(): Promise<T | null>;
  all<T = Record<string, unknown>>(): Promise<{ results: T[] }>;
  run(): Promise<unknown>;
}
export interface Db {
  prepare(sql: string): Stmt;
  batch(s: Stmt[]): Promise<unknown[]>;
}

export interface GithubUser {
  id: number;
  login: string;
  avatar_url: string;
}
export type Verifier = (githubToken: string) => Promise<GithubUser | null>;

export interface Env {
  DB: Db;
  /** 本番は GitHub の API。テストは偽物に差し替える。 */
  verifier?: Verifier;
}

/** 最後の通信からこの時間がたつと、オフラインとみなす。 */
const OFFLINE_AFTER_MS = 90_000;
/** 招待コードの有効期間（24 時間）。 */
const INVITE_TTL_MS = 86_400_000;
const DAY = 86_400_000;

/** 本番の確かめ方: `GET https://api.github.com/user`。 */
export const githubVerifier: Verifier = async (token) => {
  const res = await fetch("https://api.github.com/user", {
    headers: { "User-Agent": "K-Study-Server", Accept: "application/vnd.github+json", Authorization: `Bearer ${token}` },
  });
  if (!res.ok) return null;
  const u = (await res.json()) as GithubUser;
  return { id: u.id, login: u.login, avatar_url: u.avatar_url };
};

class HttpError extends Error {
  status: number;
  constructor(status: number) {
    super(String(status));
    this.status = status;
  }
}

const json = (v: unknown, status = 200) =>
  new Response(JSON.stringify(v), { status, headers: { "content-type": "application/json" } });
const noContent = () => new Response(null, { status: 204 });

async function sha256Hex(s: string): Promise<string> {
  const d = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s));
  return [...new Uint8Array(d)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

const uuid = () => crypto.randomUUID().replaceAll("-", "");

/** ヘッダーのトークンから、ユーザー ID を求める。 */
async function auth(db: Db, req: Request): Promise<number> {
  const h = req.headers.get("authorization");
  if (!h?.startsWith("Bearer ")) throw new HttpError(401);
  const row = await db
    .prepare("SELECT user_id FROM tokens WHERE hash=?1")
    .bind(await sha256Hex(h.slice(7)))
    .first<{ user_id: number }>();
  if (!row) throw new HttpError(401);
  return row.user_id;
}

const num = (v: unknown, d = 0) => {
  const n = Number(v);
  return Number.isFinite(n) ? Math.trunc(n) : d;
};

async function body<T>(req: Request): Promise<T> {
  try {
    return (await req.json()) as T;
  } catch {
    throw new HttpError(400);
  }
}

// ---- ログイン ----

/** GitHub のトークンを送ると、本人を確かめて、このサーバー用のトークンを返す。GitHub のトークンは保存しない。 */
async function login(env: Env, req: Request) {
  const { github_token } = await body<{ github_token?: string }>(req);
  if (!github_token) throw new HttpError(400);
  const gh = await (env.verifier ?? githubVerifier)(github_token);
  if (!gh) throw new HttpError(401);
  const db = env.DB;
  await db
    .prepare(
      `INSERT INTO users(github_id,name,avatar_url) VALUES(?1,?2,?3)
       ON CONFLICT(github_id) DO UPDATE SET avatar_url=?3`,
    )
    .bind(gh.id, gh.login, gh.avatar_url)
    .run();
  const u = await db.prepare("SELECT id,name FROM users WHERE github_id=?1").bind(gh.id).first<{ id: number; name: string }>();
  if (!u) throw new HttpError(500);
  const token = uuid() + uuid();
  await db.prepare("INSERT INTO tokens(hash,user_id) VALUES(?1,?2)").bind(await sha256Hex(token), u.id).run();
  return json({ token, user_id: u.id, name: u.name });
}

// ---- 同期 ----

interface SessionDto {
  id: string;
  start_ms: number;
  end_ms: number;
  counted_ms: number;
  app?: string;
  project?: string;
  updated_ms?: number;
  deleted?: boolean;
  /** 打鍵数。古い版のアプリからは来ないので、なければ 0。 */
  keys?: number;
}

/** セッションを受け取る。同じ ID は、更新時刻が新しいほうを残す（何度届いても同じ結果になる）。 */
async function pushSessions(env: Env, req: Request) {
  const uid = await auth(env.DB, req);
  const { sessions } = await body<{ sessions: SessionDto[] }>(req);
  if (!Array.isArray(sessions)) throw new HttpError(400);
  const now = Date.now();
  const stmts = sessions.map((s) =>
    env.DB.prepare(
      `INSERT INTO sessions(user_id,id,start_ms,end_ms,counted_ms,app,project,updated_ms,deleted,keys)
       VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
       ON CONFLICT(user_id,id) DO UPDATE SET start_ms=?3,end_ms=?4,counted_ms=?5,app=?6,project=?7,updated_ms=?8,deleted=?9,keys=?10
       WHERE excluded.updated_ms >= sessions.updated_ms`,
    ).bind(uid, String(s.id), num(s.start_ms), num(s.end_ms), num(s.counted_ms), s.app ?? "", s.project ?? "", num(s.updated_ms) > 0 ? num(s.updated_ms) : now, s.deleted ? 1 : 0, Math.max(0, num(s.keys))),
  );
  // 1 回の batch が大きくなりすぎないよう、50 件ずつ送る
  for (let i = 0; i < stmts.length; i += 50) await env.DB.batch(stmts.slice(i, i + 50));
  return noContent();
}

/** この時刻より後に更新された自分のセッションを返す（別の PC で取り込む）。 */
async function pullSessions(env: Env, req: Request, url: URL) {
  const uid = await auth(env.DB, req);
  const { results } = await env.DB
    .prepare(
      "SELECT id,start_ms,end_ms,counted_ms,app,project,updated_ms,deleted,keys FROM sessions WHERE user_id=?1 AND updated_ms>?2 ORDER BY updated_ms",
    )
    .bind(uid, num(url.searchParams.get("since")))
    .all<Record<string, unknown> & { deleted: number }>();
  return json(results.map((r) => ({ ...r, deleted: r.deleted !== 0 })));
}

// ---- 状態 ----

/** 自分の状態を送る。状態が変わったときと、定期の生存確認で呼ぶ。 */
async function putPresence(env: Env, req: Request) {
  const uid = await auth(env.DB, req);
  const { state, since_ms, live_ms, live_keys } = await body<{ state: string; since_ms?: number; live_ms?: number; live_keys?: number }>(req);
  if (!["active", "thinking", "idle"].includes(state)) throw new HttpError(400);
  const now = Date.now();
  await env.DB
    .prepare(
      `INSERT INTO presence(user_id,state,since_ms,seen_ms,live_ms,live_keys) VALUES(?1,?2,?3,?4,?5,?6)
       ON CONFLICT(user_id) DO UPDATE SET
         since_ms = CASE WHEN state=?2 THEN since_ms ELSE ?3 END, state=?2, seen_ms=?4, live_ms=?5, live_keys=?6`,
    )
    .bind(uid, state, num(since_ms) > 0 ? num(since_ms) : now, now, Math.max(0, num(live_ms)), Math.max(0, num(live_keys)))
    .run();
  return noContent();
}

// ---- フレンド ----

/** 招待コードを作る。24 時間、1 回だけ使える。 */
async function createInvite(env: Env, req: Request) {
  const uid = await auth(env.DB, req);
  const code = uuid().slice(0, 8).toUpperCase();
  const expires = Date.now() + INVITE_TTL_MS;
  await env.DB.prepare("INSERT INTO invites(code,owner_id,expires_ms) VALUES(?1,?2,?3)").bind(code, uid, expires).run();
  return json({ code, expires_ms: expires });
}

/** 招待コードを入力する。コードの持ち主に「申請」が届く（承認されるまで、お互いは見えない）。 */
async function acceptInvite(env: Env, req: Request) {
  const me = await auth(env.DB, req);
  const { code: raw } = await body<{ code: string }>(req);
  const code = String(raw ?? "").trim().toUpperCase();
  const inv = await env.DB
    .prepare("SELECT owner_id,expires_ms,used FROM invites WHERE code=?1")
    .bind(code)
    .first<{ owner_id: number; expires_ms: number; used: number }>();
  if (!inv) throw new HttpError(404);
  if (inv.used !== 0 || inv.expires_ms < Date.now()) throw new HttpError(410);
  if (inv.owner_id === me) throw new HttpError(400);
  // 使用済みにする更新が 1 件に当たったときだけ進む（同時に 2 人が使っても、1 人だけが通る）
  const r = (await env.DB.prepare("UPDATE invites SET used=1 WHERE code=?1 AND used=0").bind(code).run()) as { meta?: { changes?: number } };
  if (r.meta?.changes === 0) throw new HttpError(410);
  await env.DB
    .prepare("INSERT OR IGNORE INTO friendships(owner_id,friend_id,status) VALUES(?1,?2,'pending')")
    .bind(inv.owner_id, me)
    .run();
  return noContent();
}

/** 自分に届いている申請。 */
async function listRequests(env: Env, req: Request) {
  const me = await auth(env.DB, req);
  const { results } = await env.DB
    .prepare("SELECT u.id AS user_id,u.name FROM friendships f JOIN users u ON u.id=f.friend_id WHERE f.owner_id=?1 AND f.status='pending'")
    .bind(me)
    .all();
  return json(results);
}

/** 申請を承認する。お互いに見えるようになる。 */
async function approve(env: Env, req: Request, friend: number) {
  const me = await auth(env.DB, req);
  const r = (await env.DB
    .prepare("UPDATE friendships SET status='accepted' WHERE owner_id=?1 AND friend_id=?2 AND status='pending'")
    .bind(me, friend)
    .run()) as { meta?: { changes?: number } };
  if (r.meta?.changes === 0) throw new HttpError(404);
  await env.DB.prepare("INSERT OR REPLACE INTO friendships(owner_id,friend_id,status) VALUES(?1,?2,'accepted')").bind(friend, me).run();
  return noContent();
}

/** フレンドを外す。お互いの表示がすぐ消える。 */
async function unfriend(env: Env, req: Request, friend: number) {
  const me = await auth(env.DB, req);
  await env.DB
    .prepare("DELETE FROM friendships WHERE (owner_id=?1 AND friend_id=?2) OR (owner_id=?2 AND friend_id=?1)")
    .bind(me, friend)
    .run();
  // フレンドを外したら、二人の会話も消す
  await env.DB
    .prepare("DELETE FROM messages WHERE (from_id=?1 AND to_id=?2) OR (from_id=?2 AND to_id=?1)")
    .bind(me, friend)
    .run();
  return noContent();
}

/** フレンド一覧（今日・今週の合計と状態つき）。 */
async function listFriends(env: Env, req: Request, url: URL) {
  const me = await auth(env.DB, req);
  const today = num(url.searchParams.get("today"));
  const week = num(url.searchParams.get("week"));
  const { results } = await env.DB
    .prepare(
      `SELECT u.id AS user_id,u.name,u.avatar_url,
              COALESCE(p.state,'offline') AS state,COALESCE(p.since_ms,0) AS since_ms,COALESCE(p.seen_ms,0) AS seen_ms,
              COALESCE(p.live_ms,0) AS live_ms,COALESCE(p.live_keys,0) AS live_keys,
              COALESCE((SELECT SUM(counted_ms) FROM sessions s WHERE s.user_id=u.id AND s.deleted=0 AND s.start_ms>=?2),0) AS today_ms,
              COALESCE((SELECT SUM(keys) FROM sessions s WHERE s.user_id=u.id AND s.deleted=0 AND s.start_ms>=?2),0) AS today_keys,
              COALESCE((SELECT SUM(counted_ms) FROM sessions s WHERE s.user_id=u.id AND s.deleted=0 AND s.start_ms>=?3),0) AS week_ms
       FROM friendships f JOIN users u ON u.id=f.friend_id
       LEFT JOIN presence p ON p.user_id=u.id
       WHERE f.owner_id=?1 AND f.status='accepted' ORDER BY u.name`,
    )
    .bind(me, today, week)
    .all<{ user_id: number; name: string; avatar_url: string; state: string; since_ms: number; seen_ms: number; live_ms: number; live_keys: number; today_ms: number; today_keys: number; week_ms: number }>();
  const now = Date.now();
  return json(
    results.map(({ seen_ms, live_ms, live_keys, ...f }) => {
      const alive = now - seen_ms <= OFFLINE_AFTER_MS;
      // いま計測中の分（まだ保存されていない）は、オンラインのときだけ足す
      return {
        ...f,
        state: alive ? f.state : "offline",
        today_ms: f.today_ms + (alive ? live_ms : 0),
        today_keys: f.today_keys + (alive ? live_keys : 0),
        week_ms: f.week_ms + (alive ? live_ms : 0),
      };
    }),
  );
}

// ---- チャット ----

/** 1 通の長さの上限（文字数）。 */
const CHAT_MAX_CHARS = 500;

async function assertFriends(db: Db, me: number, friend: number) {
  const r = await db
    .prepare("SELECT 1 AS ok FROM friendships WHERE owner_id=?1 AND friend_id=?2 AND status='accepted'")
    .bind(me, friend)
    .first();
  if (!r) throw new HttpError(403);
}

/** メッセージを送る。承認済みの友達にだけ送れる。 */
async function chatSend(env: Env, req: Request, friend: number) {
  const me = await auth(env.DB, req);
  await assertFriends(env.DB, me, friend);
  const { body: raw } = await body<{ body?: string }>(req);
  const text = String(raw ?? "").trim();
  if (text.length === 0 || [...text].length > CHAT_MAX_CHARS) throw new HttpError(400);
  const now = Date.now();
  await env.DB.prepare("INSERT INTO messages(from_id,to_id,body,sent_ms) VALUES(?1,?2,?3,?4)").bind(me, friend, text, now).run();
  const row = await env.DB.prepare("SELECT MAX(id) AS id FROM messages WHERE from_id=?1 AND to_id=?2").bind(me, friend).first<{ id: number }>();
  return json({ id: row?.id ?? 0, sent_ms: now }, 201);
}

/** その友達との会話を、`after` より新しい分だけ返す（古い順、最大 200 件）。 */
async function chatFetch(env: Env, req: Request, url: URL, friend: number) {
  const me = await auth(env.DB, req);
  await assertFriends(env.DB, me, friend);
  const { results } = await env.DB
    .prepare(
      `SELECT id, from_id, body, sent_ms FROM messages
       WHERE ((from_id=?1 AND to_id=?2) OR (from_id=?2 AND to_id=?1)) AND id>?3 ORDER BY id LIMIT 200`,
    )
    .bind(me, friend, num(url.searchParams.get("after")))
    .all<{ id: number; from_id: number; body: string; sent_ms: number }>();
  return json(results.map((m) => ({ id: m.id, from_me: m.from_id === me, body: m.body, sent_ms: m.sent_ms })));
}

/** 友達ごとの「相手から届いた最新のメッセージ」。未読の目印に使う（既読は、アプリが覚える）。 */
async function chatSummary(env: Env, req: Request) {
  const me = await auth(env.DB, req);
  const { results } = await env.DB
    .prepare(
      `SELECT m.from_id AS user_id, MAX(m.id) AS last_id, MAX(m.sent_ms) AS last_sent_ms
       FROM messages m JOIN friendships f ON f.owner_id=?1 AND f.friend_id=m.from_id AND f.status='accepted'
       WHERE m.to_id=?1 GROUP BY m.from_id`,
    )
    .bind(me)
    .all();
  return json(results);
}

/** 自分とフレンドの、日ごとの勉強時間を並べて返す。セッションの時刻・プロジェクト名は含まない。 */
async function compare(env: Env, req: Request, url: URL) {
  const me = await auth(env.DB, req);
  const from = num(url.searchParams.get("from"));
  const days = Math.min(60, Math.max(1, num(url.searchParams.get("days"), 7)));
  const { results: people } = await env.DB
    .prepare(
      `SELECT id AS user_id,name FROM users WHERE id=?1
       UNION ALL
       SELECT u.id,u.name FROM friendships f JOIN users u ON u.id=f.friend_id WHERE f.owner_id=?1 AND f.status='accepted'`,
    )
    .bind(me)
    .all<{ user_id: number; name: string }>();
  const rest = people.slice(1).sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
  const ordered = [people[0], ...rest];
  const out = [];
  for (const p of ordered) {
    const perDay = new Array<number>(days).fill(0);
    const perKeys = new Array<number>(days).fill(0);
    const { results } = await env.DB
      .prepare(
        `SELECT CAST((start_ms-CAST(?2 AS INTEGER))/${DAY} AS INTEGER) AS d, SUM(counted_ms) AS ms, SUM(keys) AS keys FROM sessions
         WHERE user_id=?1 AND deleted=0 AND start_ms>=?2 AND start_ms<?2+?3*${DAY} GROUP BY d`,
      )
      .bind(p.user_id, from, days)
      .all<{ d: number; ms: number; keys: number }>();
    for (const r of results) {
      if (r.d >= 0 && r.d < days) {
        perDay[r.d] = r.ms;
        perKeys[r.d] = r.keys;
      }
    }
    out.push({ user_id: p.user_id, name: p.name, is_me: p.user_id === me, days: perDay, keys: perKeys });
  }
  return json(out);
}

/** 退会する。サーバーにある自分のデータを、すべて消す。 */
async function deleteMe(env: Env, req: Request) {
  const me = await auth(env.DB, req);
  const q = (sql: string) => env.DB.prepare(sql).bind(me);
  await env.DB.batch([
    q("DELETE FROM sessions WHERE user_id=?1"),
    q("DELETE FROM presence WHERE user_id=?1"),
    q("DELETE FROM invites WHERE owner_id=?1"),
    q("DELETE FROM friendships WHERE owner_id=?1 OR friend_id=?1"),
    q("DELETE FROM messages WHERE from_id=?1 OR to_id=?1"),
    q("DELETE FROM tokens WHERE user_id=?1"),
    q("DELETE FROM users WHERE id=?1"),
  ]);
  return noContent();
}

export async function handle(req: Request, env: Env): Promise<Response> {
  const url = new URL(req.url);
  const path = url.pathname;
  const m = req.method;
  try {
    if (path === "/health" && m === "GET") return new Response("ok");
    if (path === "/auth/github" && m === "POST") return await login(env, req);
    if (path === "/sessions" && m === "PUT") return await pushSessions(env, req);
    if (path === "/sessions" && m === "GET") return await pullSessions(env, req, url);
    if (path === "/presence" && m === "PUT") return await putPresence(env, req);
    if (path === "/invites" && m === "POST") return await createInvite(env, req);
    if (path === "/invites/accept" && m === "POST") return await acceptInvite(env, req);
    if (path === "/friends" && m === "GET") return await listFriends(env, req, url);
    if (path === "/friends/requests" && m === "GET") return await listRequests(env, req);
    if (path === "/compare" && m === "GET") return await compare(env, req, url);
    if (path === "/me" && m === "DELETE") return await deleteMe(env, req);
    if (path === "/chat/summary" && m === "GET") return await chatSummary(env, req);
    const c = path.match(/^\/chat\/(\d+)$/);
    if (c) {
      if (m === "POST") return await chatSend(env, req, Number(c[1]));
      if (m === "GET") return await chatFetch(env, req, url, Number(c[1]));
    }
    const f = path.match(/^\/friends\/(\d+)(\/approve)?$/);
    if (f) {
      const id = Number(f[1]);
      if (f[2] && m === "POST") return await approve(env, req, id);
      if (!f[2] && m === "DELETE") return await unfriend(env, req, id);
    }
    return new Response("not found", { status: 404 });
  } catch (e) {
    if (e instanceof HttpError) return new Response(null, { status: e.status });
    console.error(e);
    return new Response(null, { status: 500 });
  }
}
