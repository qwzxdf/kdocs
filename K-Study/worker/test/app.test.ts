// Rust 版（../server）のテストと同じ内容。D1 の代わりに、Node 組み込みの SQLite を使う。
import { test } from "node:test";
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { readFileSync } from "node:fs";
import { handle, type Db, type Stmt, type Env } from "../src/app.ts";

function d1(sqlite: DatabaseSync): Db {
  const mk = (sql: string, args: unknown[] = []): Stmt => ({
    bind: (...v) => mk(sql, v),
    first: async <T,>() => ((sqlite.prepare(sql).get(...(args as never[])) as T | undefined) ?? null),
    all: async <T,>() => ({ results: sqlite.prepare(sql).all(...(args as never[])) as T[] }),
    run: async () => {
      const r = sqlite.prepare(sql).run(...(args as never[]));
      return { meta: { changes: Number(r.changes) } };
    },
  });
  return {
    prepare: (sql) => mk(sql),
    batch: async (stmts) => Promise.all(stmts.map((s) => s.run())),
  };
}

function newEnv(): Env {
  const sqlite = new DatabaseSync(":memory:");
  for (const f of ["0001_init.sql", "0002_keys.sql", "0003_presence_live.sql", "0004_chat.sql"]) sqlite.exec(readFileSync(new URL(`../migrations/${f}`, import.meta.url), "utf8"));
  return {
    DB: d1(sqlite),
    // トークンが "gh-<数字>" なら、その数字の GitHub ユーザーとして通す
    verifier: async (t) => {
      const n = Number(t.startsWith("gh-") ? t.slice(3) : NaN);
      return Number.isFinite(n) ? { id: n, login: `user${n}`, avatar_url: "" } : null;
    },
  };
}

async function call(env: Env, method: string, uri: string, token?: string | null, body?: unknown) {
  const headers: Record<string, string> = {};
  if (token) headers.authorization = `Bearer ${token}`;
  if (body !== undefined) headers["content-type"] = "application/json";
  const res = await handle(
    new Request("http://x" + uri, { method, headers, body: body === undefined ? undefined : JSON.stringify(body) }),
    env,
  );
  const text = await res.text();
  return { s: res.status, v: text ? (() => { try { return JSON.parse(text); } catch { return text; } })() : null };
}

async function loginAs(env: Env, n: number) {
  const { s, v } = await call(env, "POST", "/auth/github", null, { github_token: `gh-${n}` });
  assert.equal(s, 200);
  return { token: v.token as string, id: v.user_id as number };
}

const sess = (id: string, start: number, counted: number, updated: number, keys = 0) => ({
  id, start_ms: start, end_ms: start + counted, counted_ms: counted, updated_ms: updated, keys,
});

/** 招待 → 申請 → 承認までを通す。 */
async function makeFriends(env: Env) {
  const a = await loginAs(env, 1);
  const b = await loginAs(env, 2);
  const inv = await call(env, "POST", "/invites", a.token);
  const acc = await call(env, "POST", "/invites/accept", b.token, { code: inv.v.code });
  assert.equal(acc.s, 204);
  const reqs = await call(env, "GET", "/friends/requests", a.token);
  assert.equal(reqs.v[0].user_id, b.id);
  assert.equal((await call(env, "POST", `/friends/${b.id}/approve`, a.token)).s, 204);
  return { t1: a.token, t2: b.token, u1: a.id, u2: b.id };
}

test("偽の github トークンは通らない", async () => {
  const env = newEnv();
  assert.equal((await call(env, "POST", "/auth/github", null, { github_token: "bad" })).s, 401);
  assert.equal((await call(env, "GET", "/sessions")).s, 401);
  assert.equal((await call(env, "GET", "/sessions", "invalid-token")).s, 401);
});

test("同じ人は何回ログインしても同じユーザー", async () => {
  const env = newEnv();
  assert.equal((await loginAs(env, 1)).id, (await loginAs(env, 1)).id);
});

test("同期は何度送っても重複せず、新しいほうが残る", async () => {
  const env = newEnv();
  const { token: t } = await loginAs(env, 1);
  const put = (s: unknown) => call(env, "PUT", "/sessions", t, { sessions: [s] });
  await put(sess("a", 1000, 5000, 10));
  await put(sess("a", 1000, 5000, 10)); // 同じものをもう一度
  await put(sess("a", 1000, 9000, 20));
  await put(sess("a", 1000, 1, 5)); // 古い更新は負ける
  const r = await call(env, "GET", "/sessions?since=0", t);
  assert.equal(r.v.length, 1);
  assert.equal(r.v[0].counted_ms, 9000);
  assert.equal(r.v[0].keys, 0); // 古い版のアプリは keys を送らない（0 になる）
  assert.equal(r.v[0].deleted, false);
  assert.deepEqual((await call(env, "GET", "/sessions?since=20", t)).v, []);
});

test("他人のセッションは読めない", async () => {
  const env = newEnv();
  const a = await loginAs(env, 1);
  const b = await loginAs(env, 2);
  await call(env, "PUT", "/sessions", a.token, { sessions: [sess("a", 1, 1, 1)] });
  assert.deepEqual((await call(env, "GET", "/sessions?since=0", b.token)).v, []);
});

test("承認されるまでは見えず、承認するとお互いに見える", async () => {
  const env = newEnv();
  const a = await loginAs(env, 1);
  const b = await loginAs(env, 2);
  const inv = await call(env, "POST", "/invites", a.token);
  await call(env, "POST", "/invites/accept", b.token, { code: inv.v.code });
  assert.deepEqual((await call(env, "GET", "/friends", a.token)).v, []); // 申請中は見えない
  assert.deepEqual((await call(env, "GET", "/friends", b.token)).v, []);

  const env2 = newEnv();
  const { t1, t2, u1, u2 } = await makeFriends(env2);
  assert.equal((await call(env2, "GET", "/friends", t1)).v[0].user_id, u2);
  assert.equal((await call(env2, "GET", "/friends", t2)).v[0].user_id, u1);
});

test("招待コードは 1 回だけ、自分のコードは使えない", async () => {
  const env = newEnv();
  const a = await loginAs(env, 1);
  const b = await loginAs(env, 2);
  const c = await loginAs(env, 3);
  const inv = await call(env, "POST", "/invites", a.token);
  const body = { code: inv.v.code };
  assert.equal((await call(env, "POST", "/invites/accept", a.token, body)).s, 400);
  assert.equal((await call(env, "POST", "/invites/accept", b.token, body)).s, 204);
  assert.equal((await call(env, "POST", "/invites/accept", c.token, body)).s, 410);
  assert.equal((await call(env, "POST", "/invites/accept", c.token, { code: "NOTEXIST" })).s, 404);
});

test("フレンドには合計と状態だけが見える", async () => {
  const env = newEnv();
  const { t1, t2, u2 } = await makeFriends(env);
  const now = Date.now();
  await call(env, "PUT", "/sessions", t2, { sessions: [sess("a", now - 1000, 600_000, now), sess("b", now - 5 * 86_400_000, 300_000, now)] });
  await call(env, "PUT", "/presence", t2, { state: "active" });
  const { v: f } = await call(env, "GET", `/friends?today=${now - 3_600_000}&week=${now - 7 * 86_400_000}`, t1);
  assert.equal(f[0].user_id, u2);
  assert.equal(f[0].today_ms, 600_000);
  assert.equal(f[0].week_ms, 900_000);
  assert.equal(f[0].state, "active");
  // 生のセッションの情報（プロジェクト名など）は含まれない
  assert.equal(f[0].project, undefined);
  assert.equal(f[0].sessions, undefined);
});

test("友達の画面には、いま計測中の時間と打鍵数が足される", async () => {
  const env = newEnv();
  const { t1, t2 } = await makeFriends(env);
  const now = Date.now();
  await call(env, "PUT", "/sessions", t2, { sessions: [sess("a", now - 1000, 600_000, now, 400)] });
  await call(env, "PUT", "/presence", t2, { state: "active", live_ms: 90_000, live_keys: 120 });
  const { v: f } = await call(env, "GET", `/friends?today=${now - 3_600_000}&week=${now - 7 * 86_400_000}`, t1);
  assert.equal(f[0].today_ms, 690_000); // 保存済み 10 分 + 計測中 1 分半
  assert.equal(f[0].today_keys, 520); // 400 + 120
  assert.equal(f[0].live_ms, undefined); // 内訳は見せない
});

test("状態を一度も送っていない友達はオフライン", async () => {
  const env = newEnv();
  const { t1 } = await makeFriends(env);
  assert.equal((await call(env, "GET", "/friends", t1)).v[0].state, "offline");
});

test("不正な状態は断る", async () => {
  const env = newEnv();
  const { token } = await loginAs(env, 1);
  assert.equal((await call(env, "PUT", "/presence", token, { state: "hacking" })).s, 400);
});

test("フレンドを外すとお互いの表示が消える", async () => {
  const env = newEnv();
  const { t1, t2, u2 } = await makeFriends(env);
  await call(env, "DELETE", `/friends/${u2}`, t1);
  assert.deepEqual((await call(env, "GET", "/friends", t1)).v, []);
  assert.deepEqual((await call(env, "GET", "/friends", t2)).v, []);
});

test("退会すると全部消えて、トークンも使えない", async () => {
  const env = newEnv();
  const { t1, t2 } = await makeFriends(env);
  await call(env, "PUT", "/sessions", t1, { sessions: [sess("a", 1, 1, 1)] });
  assert.equal((await call(env, "DELETE", "/me", t1)).s, 204);
  assert.equal((await call(env, "GET", "/sessions?since=0", t1)).s, 401);
  assert.deepEqual((await call(env, "GET", "/friends", t2)).v, []);
});

test("比較は自分とフレンドの日ごとの合計だけを返す", async () => {
  const env = newEnv();
  const { t1, t2, u2 } = await makeFriends(env);
  const day = 86_400_000;
  const from = 10 * day;
  // 自分: 0 日目に 30 分と 10 分。フレンド: 2 日目に 60 分。期間の外（-1 日目と 7 日目）は入らない
  await call(env, "PUT", "/sessions", t1, { sessions: [sess("a", from + 1000, 1_800_000, 1, 700), sess("b", from + 5000, 600_000, 1, 300), sess("c", from - 1000, 999, 1, 9)] });
  await call(env, "PUT", "/sessions", t2, { sessions: [sess("d", from + 2 * day + 1000, 3_600_000, 1, 2000), sess("e", from + 7 * day, 5, 1, 9)] });
  const { s, v } = await call(env, "GET", `/compare?from=${from}&days=7`, t1);
  assert.equal(s, 200);
  assert.equal(v.length, 2);
  assert.equal(v[0].is_me, true);
  assert.equal(v[0].days[0], 2_400_000);
  assert.equal(v[0].keys[0], 1000); // 打鍵数も、日ごとに足される。期間の外は入らない
  assert.equal(v[1].keys[2], 2000);
  assert.equal(v[1].keys.reduce((a: number, b: number) => a + b, 0), 2000);
  assert.equal(v[0].days.length, 7);
  assert.equal(v[1].user_id, u2);
  assert.equal(v[1].days[2], 3_600_000);
  assert.equal(v[1].days.reduce((a: number, b: number) => a + b, 0), 3_600_000);
  // フレンドでない人は含まれない
  const c = await loginAs(env, 3);
  assert.equal((await call(env, "GET", `/compare?from=${from}&days=7`, c.token)).v.length, 1);
});

test("チャットは友達の間だけで、送った分が両方に見える", async () => {
  const env = newEnv();
  const { t1, t2, u1, u2 } = await makeFriends(env);
  assert.equal((await call(env, "POST", `/chat/${u2}`, t1, { body: "こんにちは" })).s, 201);
  assert.equal((await call(env, "POST", `/chat/${u1}`, t2, { body: "  やあ  " })).s, 201);
  const a = await call(env, "GET", `/chat/${u2}`, t1);
  assert.deepEqual(a.v.map((m: { body: string; from_me: boolean }) => [m.body, m.from_me]), [["こんにちは", true], ["やあ", false]]);
  const b = await call(env, "GET", `/chat/${u1}`, t2);
  assert.deepEqual(b.v.map((m: { from_me: boolean }) => m.from_me), [false, true]); // 相手から見ると、向きが逆
  // after で、新しい分だけ
  assert.equal((await call(env, "GET", `/chat/${u2}?after=${a.v[0].id}`, t1)).v.length, 1);
  // 未読の目印: 相手から届いた最新の id
  const sum = await call(env, "GET", "/chat/summary", t1);
  assert.equal(sum.v.length, 1);
  assert.equal(sum.v[0].user_id, u2);
  assert.equal(sum.v[0].last_id, a.v[1].id);
});

test("チャットは、友達でない人・空の文・長すぎる文を断る", async () => {
  const env = newEnv();
  const { t1, u2 } = await makeFriends(env);
  const c = await loginAs(env, 3);
  assert.equal((await call(env, "POST", `/chat/${c.id}`, t1, { body: "x" })).s, 403); // 友達ではない
  assert.equal((await call(env, "GET", `/chat/${u2}`, c.token)).s, 403);
  assert.equal((await call(env, "POST", `/chat/${u2}`, t1, { body: "   " })).s, 400);
  assert.equal((await call(env, "POST", `/chat/${u2}`, t1, { body: "あ".repeat(501) })).s, 400);
  assert.equal((await call(env, "POST", `/chat/${u2}`, t1, { body: "あ".repeat(500) })).s, 201);
});

test("フレンドを外すと、会話も消える", async () => {
  const env = newEnv();
  const { t1, t2, u1, u2 } = await makeFriends(env);
  await call(env, "POST", `/chat/${u2}`, t1, { body: "hi" });
  await call(env, "DELETE", `/friends/${u2}`, t1);
  assert.equal((await call(env, "GET", "/chat/summary", t2)).v.length, 0);
  // 友達に戻しても、前の会話は残っていない
  const inv = await call(env, "POST", "/invites", t1);
  await call(env, "POST", "/invites/accept", t2, { code: inv.v.code });
  await call(env, "POST", `/friends/${u2}/approve`, t1);
  assert.deepEqual((await call(env, "GET", `/chat/${u1}`, t2)).v, []);
});

test("health は認証なしで答える", async () => {
  assert.equal((await call(newEnv(), "GET", "/health")).s, 200);
});
