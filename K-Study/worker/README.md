# K-Study のサーバー（Cloudflare Workers + D1）

`../server`（Rust）と同じ API を、Cloudflare の無料枠で動かすための版。サーバーを自分で置かなくてよい。
管理する人が 1 人、デプロイすればよい。友達は K-Study を入れて GitHub でログインするだけ。

## 試す（Cloudflare なしでも動く）

```powershell
npm test
```

D1 の代わりに、Node 組み込みの SQLite で 13 個のテストを回す。

## デプロイ（管理する人が 1 回だけ）

```powershell
cd K-Study\worker
npx wrangler login
npx wrangler d1 create kstudy
```

`d1 create` が出す `database_id` を、`wrangler.toml` の `database_id` に貼る。そのあと:

```powershell
npx wrangler d1 migrations apply kstudy --remote
npx wrangler deploy
```

`deploy` の最後に出る `https://kstudy.<アカウント名>.workers.dev` が、サーバーの URL。
`/health` を開いて `ok` と出れば動いている。

## 無料枠

- Workers: 1 日 10 万リクエスト（全員の合計）
- D1: 1 日の書き込み 10 万行、読み込み 500 万行、保存 5 GB

上限を超えた日は、その日の残りが失敗する。超えそうなら、アプリ側の通信の間隔を空ける。

## Rust 版との違い

- `GET /friends/stream`（SSE）は、移していない。アプリは 30 秒おきに `GET /friends` を取りに行く。
