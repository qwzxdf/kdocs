---
title: Glaze：HTTP クライアント
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze：HTTP クライアント

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/net/http_client.hpp>`
</div>

ランキングの取得・ゲームのお知らせ・外部サービスへの記録などゲームから別のサーバーへ HTTP で話しかける場面は多いです。毎回、接続してリダイレクトを追って、切れた接続をやり直してチャンク形式の応答を組み立てて、と書くのは大変です。

Glaze の `glz::http_client` はそれらを引き受けます。接続を使い回し（プール）、`std::expected` で成功と失敗を返し JSON の構造体をそのまま送れます。同期・`std::future`・コールバックの 3 つの呼び方があり大きなファイルをチャンクごとに受け取る**ストリーム**にも対応します。このページではクライアントと URL のエンコード・解析の道具を説明します。サーバー側は [Glaze：HTTP サーバー](glaze-http.md) にあります。

公式ドキュメントの `networking/http-client.md`・`url.md`・`body-size-limits.md`（クライアントの部分）を全部読んで書いています。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。ASIO が必要です（入れ方は [Glaze：HTTP サーバー](glaze-http.md#asio-setup)）。HTTPS には OpenSSL も要ります。

!!! tip "ポイント"
    - 戻り値は `std::expected<response, std::error_code>`。`if (response)` で成功を確かめてから `response->status_code` と `response->response_body` を読む。
    - 3 xx は既定では追わない。`max_redirects(n)` で許す。
    - 接続はプールされる。`glz::http_client` を使い回し毎回作らない。複数のスレッドから同じものを使ってよい。
    - 冪等なメソッド（GET・HEAD・OPTIONS・PUT・DELETE・TRACE）は、切断で 1 回だけ自動で再試行する。POST と PATCH は再試行しない。
    - HTTPS は OS と OpenSSL の信頼する証明書で、既定で検証する。足りなければ `add_ca_certificate_file` で足す。検証を切らない。
    - 応答の本体には既定で 100 MB の上限がある。

## 全体像 {#overview}

クライアントの内部にある接続プールと再試行の条件を図にします。

<svg class="fig flow" viewBox="0 0 720 240" role="img" aria-label="HTTP クライアントの接続プールと再試行"><defs><marker id="gnE" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">HTTP クライアント：接続プールと再試行</text><rect x="16" y="70" width="130" height="60" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="81.0" y="97.0" text-anchor="middle" style="font-size:13px;font-weight:600">http_client</text><text x="81.0" y="114.0" text-anchor="middle" style="font-size:11px">スレッド安全</text><rect x="210" y="50" width="170" height="100" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="295.0" y="90.0" text-anchor="middle" style="font-size:13px;font-weight:600">接続プール</text><text x="295.0" y="107.0" text-anchor="middle" style="font-size:11px">(host, port, scheme)</text><text x="295.0" y="121.0" text-anchor="middle" style="font-size:11px">ごとに最大 10 本</text><rect x="450" y="50" width="110" height="44" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="505.0" y="76.0" text-anchor="middle" style="font-size:13px;font-weight:600">サーバー A</text><rect x="450" y="106" width="110" height="44" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="505.0" y="132.0" text-anchor="middle" style="font-size:13px;font-weight:600">サーバー B</text><line x1="146" y1="100" x2="210" y2="100" stroke="currentColor" stroke-width="2" marker-end="url(#gnE)"/><line x1="380" y1="72" x2="450" y2="72" stroke="currentColor" stroke-width="2" marker-end="url(#gnE)"/><line x1="380" y1="128" x2="450" y2="128" stroke="currentColor" stroke-width="2" marker-end="url(#gnE)"/><text x="630" y="100" text-anchor="middle" style="font-size:11px">待機 4 秒を超えた</text><text x="630" y="116" text-anchor="middle" style="font-size:11px">接続は捨てる</text><text x="360" y="190" text-anchor="middle" style="font-size:12px">GET・HEAD・OPTIONS・PUT・DELETE・TRACE は、応答が始まる前の切断なら 1 回だけ再試行する。</text><text x="360" y="210" text-anchor="middle" style="font-size:12px">POST・PATCH は自動では再試行しない（二重に実行する恐れがあるため）。</text></svg>

## 最初の例 {#basic}

```cpp
#include "glaze/net/http_client.hpp"

int main() {
    glz::http_client client;                                 // 接続プールを持つクライアント

    auto response = client.get("https://example.com");       // GET。戻りは std::expected

    if (response) {                                          // 成功（通信が成り立った）
        std::cout << "Status: " << response->status_code << std::endl;     // 200 など
        std::cout << "Body: " << response->response_body << std::endl;     // 本体

        // 応答のヘッダー
        for (const auto& [name, value] : response->response_headers) {
            std::cout << name << ": " << value << std::endl;
        }
    } else {
        std::cerr << "Error: " << response.error().message() << std::endl;  // 通信の失敗
    }

    return 0;
}
```

`if (response)` が `true` でも状態コードが `404` や `500` のことはあります。`expected` が表すのは**通信が成り立ったか**で、サーバーが成功と答えたかは `status_code` で確かめます。

## 特徴 {#features}

接続のプール（待機中の接続は時刻による廃棄と実際の TCP の確認で古いものを見分けます）、リダイレクトの追跡（任意。RFC 9110 のメソッドの書き換えと別のオリジンへ行くときの認証情報の除去つき）、透過的な再試行（冪等な要求をサーバーが応答を始める前の接続レベルの失敗でやり直す）、チャンク形式の応答の透過的な復号（同期・非同期・ストリームのすべてで）、非同期の操作（future かコールバック）、JSON の直列化つきの POST、スレッド安全（複数のスレッドが同じクライアントを使える）、`std::expected` によるエラー処理、が特徴です。

## HTTPS の信頼する証明書 {#trust-store}

新しい `http_client` は証明書の検証（`verify_peer`）が有効で、プラットフォームの信頼の起点が最初から入っています。OpenSSL の既定の検証パスに加えて、Windows では `ROOT` 証明書ストアも入ります。たいていの環境で設定なしで HTTPS が動きます。

### 自前の CA 証明書を足す {#add-ca}

プラットフォームが信頼しないもの（社内の認証局・自己署名の開発サーバー・アプリに同梱する CA の束）を信頼したいときは、足します。3 つとも**追加**で構築時に読み込んだ起点は残ります。

```cpp
glz::http_client client;

// ディスク上の PEM の束から
if (auto result = client.add_ca_certificate_file("cacert.pem"); !result) {
    std::cerr << "Failed to add CA: " << result.error().message() << '\n';
}

// メモリ上の PEM の束から（バイナリに埋め込んだものなど）。複数の証明書をつないだものでもよい
client.add_ca_certificates_pem(embedded_cacert_pem);

// OpenSSL のハッシュ化したディレクトリから（openssl rehash で索引を作っておく）
client.add_ca_certificate_directory("/etc/ssl/certs");
```

`add_ca_certificate_file`・`add_ca_certificates_pem`・`add_os_ca_certificates` はほかのスレッドが要求を出している最中でもいつ呼んでも安全です。`add_ca_certificate_directory` は安全ではありません。OpenSSL は鍵なしで検索の一覧へ追加し、検証中に鍵なしで読むので**最初の要求の前**に呼びます。

`set_ssl_verify_mode(asio::ssl::verify_none)` よりこちらを使います。検証を切ると証明書の確認が全部なくなり中間者攻撃を受けるようになります。起点を足せば検証は保たれ「何を信頼するか」を教えるだけで済みます。

非対称な点が 1 つあります。`add_ca_certificate_file` はパスをその場で検証し見つからないか壊れた束を報告します。`add_ca_certificate_directory` は報告できません。OpenSSL がディレクトリを握手のときに遅延して引くため、間違ったパスでもここでは成功を返し、あとで検証の失敗として現れます。

### certificate verify failed のとき {#verify-failed}

普通の公開エンドポイントへの握手が `certificate verify failed` で失敗したら、サーバーが信頼できないのではなく、**信頼の起点が空**であることがほとんどです。`std::error_code` の値は `167772294`（`0x0A000086`）で OpenSSL のライブラリ `20`（`ERR_LIB_SSL`）と理由 `134`（`SSL_R_CERTIFICATE_VERIFY_FAILED`）に分解できます。

vcpkg や Conan などパッケージ管理ソフトで入れた OpenSSL でよく起きます。これらのビルドはビルドした機械を指す `OPENSSLDIR` を埋め込み CA の束を同梱しません。そのため、`set_default_verify_paths()` は成功を報告しますが自分の機械にないディレクトリを指しています。Windows では OpenSSL が OS の証明書ストアを自分では見ないので、以前はクライアントに起点が 1 つもない状態になっていました。

Glaze はクライアントの構築時に Windows の `ROOT` ストアを `crypt32` 経由で直接読みます。これで多くの機械は救われます。ただし限界が 2 つあります。

- `ROOT` ストアは「キャッシュ」で、Microsoft のルートプログラムの全部ではありません。Windows は初期の一式を持ち残りは SChannel が必要としたときに取得します。Glaze は構築時にあるものを読み OpenSSL はその取得を起こせないので、新しい機械・オフラインの機械・厳しく制限された機械では、一部の公開エンドポイントの起点が欠けることがあります。
- 読み込みは**1 回だけ**です。あとで（Windows Update や管理者が）入れたルートは、すでに作ったクライアントには反映されません。

どちらかに当たったら `add_ca_certificate_file` か `add_ca_certificates_pem` で束を明示的に渡します。配布するソフトにとっては再現しやすい選択でもあります。

関連する制御が 2 つあります。`add_os_ca_certificates()` は OS の起点を読み直し、追加した数を返します。OpenSSL の既定の検証パスがそのままシステムのストアである Linux・macOS・BSD では `0` を返します。`GLZ_DISABLE_WINDOWS_CERT_STORE` を定義すると Windows の経路をコンパイルから除けます（信頼を自分の束に固定したいときなど）。`crypt32` のシステムライブラリはリンクの行に残ります。利用側が定義したマクロは Glaze の CMake からは見えないからです。Windows が TLS 以外の目的（たとえばコード署名）だけに制限しているルートは、読み飛ばされます。

Windows 以外では束を明示的に指します。

```cpp
glz::http_client client;
client.add_ca_certificate_file("cacert.pem");  // 例：https://curl.se/docs/caextract.html で配布されている束
```

### 環境から設定する {#system-ca}

`configure_system_ca_certificates` は複数の場所を順に探して束を決めます。配備先ごとに場所が違うときに便利です。

```cpp
std::expected<void, std::error_code> configure_system_ca_certificates(
    std::optional<std::string_view> cert_bundle_file = std::nullopt
);
```

探す順序は 1 つめが引数で明示した `cert_bundle_file`、2 つめが環境変数 `SSL_CERT_FILE`、3 つめが `SSL_CERT_DIR`、4 つめが OpenSSL の既定の検証パス（`set_default_verify_paths`）です。

```cpp
glz::http_client client;

if (auto result = client.configure_system_ca_certificates("/path/to/cert.pem"); !result) {
    std::cerr << "Failed to configure CA trust roots: " << result.error().message() << '\n';
    return;
}

auto response = client.get("https://example.com");
```

4 つめはパスの中に何があっても成功します。OpenSSL があとで引くために登録するだけだからです。本物の起点が読み込まれたことを確かめたいなら自分が管理する束を `add_ca_certificate_file` で渡します。Homebrew の OpenSSL の macOS では、`SSL_CERT_FILE` を Homebrew の CA の束（多くは `/opt/homebrew/etc/ca-certificates/cert.pem`）へ向ける必要があるかもしれません。OpenSSL の証明書の探し方はプラットフォームとパッケージ管理ソフトで違うので、再現できる配備には明示的な設定が勧められています。

## 同期のメソッド {#sync}

すべて `std::expected<response, std::error_code>` を返します。

### get {#get}

```cpp
std::expected<response, std::error_code> get(
    std::string_view url,
    const glz::http_headers& headers = {}
);
```

### post {#post}

```cpp
std::expected<response, std::error_code> post(
    std::string_view url,
    std::string_view body,                 // 送る本体
    const glz::http_headers& headers = {}
);
```

### put {#put}

```cpp
std::expected<response, std::error_code> put(
    std::string_view url,
    const std::string& body,
    const glz::http_headers& headers = {}
);
```

### patch {#patch}

```cpp
std::expected<response, std::error_code> patch(
    std::string_view url,
    const std::string& body,
    const glz::http_headers& headers = {}
);
```

### head {#head}

```cpp
std::expected<response, std::error_code> head(
    std::string_view url,
    const glz::http_headers& headers = {}
);
```

応答は同じ URL への GET が返すヘッダー（`Content-Length` を含む）を持ち本体は空です。

### del {#del}

```cpp
std::expected<response, std::error_code> del(
    std::string_view url,
    const glz::http_headers& headers = {}
);
```

### options {#options}

```cpp
std::expected<response, std::error_code> options(
    std::string_view url,
    const glz::http_headers& headers = {}
);
```

CORS の事前確認（preflight）を送るには、`headers` に `Origin` と `Access-Control-Request-Method` を渡します。

### post_json・put_json・patch_json {#json}

構造体を JSON にして送る版です。`Content-Type` などは必要なら `headers` で渡します。

```cpp
template<class T>
std::expected<response, std::error_code> post_json(
    std::string_view url,
    const T& data,                         // 構造体など。Glaze が JSON にする
    const glz::http_headers& headers = {}
);
// put_json・patch_json も同じ形
```

## 非同期のメソッド {#async}

非同期のメソッドはすべて 2 つの形があります。`std::future` を返す形と完了したときに呼ばれるコールバックを渡す形です。

### get_async {#get_async}

```cpp
// future の形
std::future<std::expected<response, std::error_code>> get_async(
    std::string_view url,
    const glz::http_headers& headers = {}
);

// コールバックの形
template<typename CompletionHandler>
void get_async(
    std::string_view url,
    const glz::http_headers& headers,
    CompletionHandler&& handler
);
```

### head_async {#head_async}

`get_async` と同じ形の `head_async` があります。同期の `head` と同じく応答は GET と同じヘッダーを持ち本体は空です。

### post_async {#post_async}

```cpp
std::future<std::expected<response, std::error_code>> post_async(
    std::string_view url, std::string_view body,
    const glz::http_headers& headers = {}
);

template<typename CompletionHandler>
void post_async(
    std::string_view url, std::string_view body,
    const glz::http_headers& headers,
    CompletionHandler&& handler
);
```

### post_json_async {#post_json_async}

```cpp
template<class T>
std::future<std::expected<response, std::error_code>> post_json_async(
    std::string_view url, const T& data,
    const glz::http_headers& headers = {}
);

template<class T, typename CompletionHandler>
void post_json_async(
    std::string_view url, const T& data,
    const glz::http_headers& headers,
    CompletionHandler&& handler
);
```

## ストリーム {#streaming}

大きなファイルや終わりのない応答は全部を受け取ってから処理するのではなく、チャンクごとに受け取れます。

```cpp
std::shared_ptr<http_stream_connection> stream_request_v2(const stream_request_params_v2& params);
```

引数の構造体は次のとおりです。

```cpp
struct stream_request_params_v2 {
    std::string method{"GET"};
    std::string url;
    std::chrono::seconds timeout{30s};
    stream_read_strategy strategy{stream_read_strategy::bulk_transfer};
    size_t max_buffer_size{1024 * 1024};
    std::string body;
    glz::http_headers headers;
    http_data_handler on_data;
    http_error_handler on_error;
    http_progress_handler on_progress;
    http_progress_handler on_upload_progress;
    http_connect_handler on_connect;
    http_disconnect_handler on_disconnect;
    std::function<bool(int)> status_is_error{[](int status){ return status >= 400; }};
};
```

項目の意味を順に説明します。

`method` は HTTP のメソッドで、既定は `"GET"` です。`url` は要求する URL です。`timeout` は応答のヘッダーを待つ時間で、既定は 30 秒です。先に切れると `on_error` が `std::errc::timed_out` を受け取り続けて `on_disconnect` が呼ばれます。

`strategy` は `bulk_transfer`（既定。大きなまとまりで受け取り処理量が増える）か `immediate_delivery`（小さなまとまりで、遅れが少ない）です。`max_buffer_size` は内部のバッファの大きさで、既定は 1 MiB です。大きいと途切れが減り処理量が増えますが、メモリを使います。

`body` は送る本体、`headers` は送るヘッダーです。`on_data` はデータを受け取るたびに `on_error` はエラーが起きたときに呼ばれます。`on_connect` は接続が確立してヘッダーを受け取ったときに呼ばれます。`on_disconnect` は始まったストリームが**どんな理由でも**終わったときに 1 回だけ呼ばれます。要求が `nullptr` を返したときは呼ばれません。

`on_progress` はダウンロードの進み具合を知らせる省略可能なコールバックで、`false` を返すと転送を取り消せます。`on_upload_progress` は本体の送信の進み具合です。どちらも次の節で詳しく説明します。

`status_is_error` は状態コードが `on_error` を起こすかどうかを決める述語で、既定は 400 以上です。差し替えられます。

```cpp
auto conn = client.stream_request_v2({
    .url = "http://localhost/typesense",
    .on_data = on_data,
    .on_error = on_error,
    .status_is_error = [](int status) { return status >= 500; }   // 4xx は無視する
});
```

返される `http_stream_connection` の `disconnect()` で接続を閉じられます。どのスレッドからも `on_data` や `on_progress` の中からも呼べます。ストリームは `on_disconnect` で終わります。サーバーが送るのをやめていても終わります。ソケットは閉じられプールには戻りません。止めることはエラーではないので、`on_error` は呼ばれません。

### 進み具合と取り消し {#progress}

`on_progress` は応答の本体がどれだけ届いたかを知らせます。ダウンロードの進行バーと取り消しの操作に使えます。

```cpp
using http_progress_handler = std::function<bool(size_t transferred, size_t total)>;
```

`transferred` は `on_data` に渡された本体のバイト数です。`total` は応答が自分で示した大きさです。事前に分からない場合（チャンク形式・接続を閉じて終わる形式）は `0` で、空と示された応答も `0` です。どの場合でも `0` は「確定した合計がない」と見て、不確定の表示にします。`false` を返すと取り消します。ストリームはその場で止まりソケットは閉じられてプールへは戻らず `on_disconnect` が、呼び出し側が `disconnect()` した場合と同じように続きます。

コールバックは応答のヘッダーを解析した直後に `(0, total)` で 1 回呼ばれ合計が先に分かります。そのあと `on_data` に渡した塊のたびに呼ばれます。クライアントの入出力のスレッドで動くので、軽く保ち UI へは自分のスレッドへ渡します。

ダウンロードを取り消しできる進行表示つきで、ファイルへ直接書く例です。

```cpp
std::ofstream file{"download.bin", std::ios::binary};
std::atomic<bool> cancelled{false};    // ユーザーが取り消せる場所から立てる

auto conn = client.stream_request_v2({
    .url = "https://example.com/large-file",
    .on_data = [&](std::string_view data) { file.write(data.data(), data.size()); },  // 届いた分を書く
    .on_error = [](std::error_code ec) { std::cerr << "Download failed: " << ec.message() << '\n'; },
    .on_progress = [&](size_t transferred, size_t total) {
        if (total) {
            std::cout << (transferred * 100 / total) << "%\r" << std::flush;   // 合計が分かるときだけ割合を出す
        }
        return !cancelled.load();                                              // true なら続ける
    },
    .on_disconnect = [&] { file.close(); }                                     // 終わったらファイルを閉じる
});
```

### アップロードの進み具合 {#upload-progress}

`on_upload_progress` は要求の本体について同じことをします。アップロードの進行表示・取り消し・リンクが止まったことの検知に使えます。

`transferred` はソケットが受け取った本体のバイト数です（OS の送信バッファに入っただけで、サーバーが受け取ったわけではありません）。`total` は `body` の大きさです。`false` を返すと `on_progress` の場合と同じ結果で取り消します。

コールバックは要求を書く前に `(0, total)` で 1 回、ソケットが本体を受け取るたびに全部が出ていったときに `(total, total)` で呼ばれます。本体のない要求は `(0, 0)` を 1 回だけ報告します。`on_progress` と同じくクライアントの入出力のスレッドで動きます。

`timeout` は要求の開始から応答のヘッダーまでの時間なので、遅いリンクで送る大きな本体はその中に収まる必要があります。数が増えているかどうかで遅いアップロードと止まったアップロードを見分けられます。数が増えなくなったらサーバーかリンクが読むのをやめています。`disconnect()` でストリームを終えられます。

大きな本体を送り 30 秒間まったく出ていかなければ捨てる例です。

```cpp
std::atomic<bool> moved{false};
std::atomic<bool> sent_all{false};

auto conn = client.stream_request_v2({
    .method = "PUT",
    .url = "https://example.com/upload",
    .timeout = std::chrono::seconds{600},          // 応答のヘッダーまで 10 分。本体の送信もこの中に入る
    .body = std::move(payload),
    .on_data = [](std::string_view) {},
    .on_error = [](std::error_code ec) { std::cerr << "Upload failed: " << ec.message() << '\n'; },
    .on_upload_progress = [&](size_t sent, size_t total) {
        moved = true;                  // 進みがあった印
        sent_all = sent == total;      // 全部送り終えたか
        return true;                   // 続ける
    },
});

// 30 秒ごとに、自分のタイマーから、全部が出ていくまで確かめる
if (!sent_all && !moved.exchange(false)) {
    conn->disconnect();                // 前の確認から、何も出ていかなかった
}
```

### 本体の区切り {#body-framing}

ストリームの応答は区切りが示すところで終わります。本体なしの形（`HEAD` への返事、`1xx`・`204`・`304`）はヘッダーを読んだ時点で終わります。そのような応答の `Content-Length` は同じ URL への GET の長さを示す（RFC 9110 6.4.1）ので、合計として報告されますが本体は待ちません。`Content-Length` つきならその数のバイトのあとで終わり `on_disconnect` は相手が閉じるのを待たずに本体の境界で呼ばれ、接続はプールへ戻って再利用されます。`Transfer-Encoding: chunked` は最後のチャンクとトレーラーのあとで終わり接続は再利用できます。どちらもないなら相手が接続を閉じるまでが本体で、そのソケットは再利用できません。`Connection: keep-alive` を求めなかった HTTP/1.0 の応答も同じ理由で 1 回限りです（RFC 9112 9.3）。

宣言された最後のバイトの前に相手が閉じたら、メッセージが不完全です（RFC 9112 8）。`on_error` がそれを報告するので途中で切れたダウンロードが完全なものに見えることはありません。`Content-Length` が食い違う応答は本体が 1 つに決まらないので、`glz::http_client_error::unframed_response` で拒否されます。

### ストリームの HTTP エラー {#stream-errors}

サーバーが HTTP のエラー（状態コード 400 以上）で答えると、クライアントはすぐに `on_error` を呼びます。渡される `std::error_code` のカテゴリは `glz::http_status_category()` です。数値の状態コードはカテゴリを比べるか補助関数 `glz::http_status_from(ec)` で取り出せます。

```cpp
auto on_error = [](std::error_code ec) {
    if (auto status = glz::http_status_from(ec)) {        // HTTP の状態なら値が入る
        std::cerr << "Server failed with HTTP status " << *status << "\n";
        return;
    }

    std::cerr << "Stream error: " << ec.message() << "\n";   // 通信の失敗
};
```

## リダイレクトを追う {#redirects}

既定では追いません。3xx の応答はそのまま呼び出し側へ返ります。自動で追ってよい回数を `max_redirects` で指定します。

```cpp
glz::http_client client{};
client.max_redirects(10);                                  // 最大 10 回まで追う

auto response = client.get("http://example.com/old-path");
// response は、連鎖の最後の応答
```

このオプションは同期と非同期の要求に効きます。ストリーム（`stream_request_v2`）は必ず 3xx の応答そのものを返します。

1 回ごとに応答の `Location` の指す先をその応答を作った URL から解決して進みます。絶対形・スキーム相対（`//host/path`）・ルート相対（`/path`）・クエリだけ（`?page=2`）・相対（`../v2/thing`）のどれも使えます。

メソッドは RFC 9110 15.4 に従って書き換えます。301 と 302 では `POST` が本体なしの `GET` として続きほかのメソッドは保たれます。303 は要求が `HEAD` でなければ、本体なしの `GET` で続きます。307 と 308 はメソッドと本体を保ちます。本体を落とすときは `Content-Type` も落とします。300（Multiple Choices）と 305（Use Proxy）は、1 つの行き先を示さないので、追いません。

**認証情報**（`Authorization`・`Proxy-Authorization`・`Cookie`）と呼び出し側が付けた `Host` は、スキーム・ホスト・ポートのどれかが別になる移動のとき落とされます。ほかの呼び出し側のヘッダーは連鎖の全体で保たれます。

この経路に固有のエラーが 2 つあります。連鎖が `max_redirects()` を超えると `glz::http_client_error::too_many_redirects`。`Location` がない・空・`http` か `https` に解決できない・制御文字を含むときは `glz::http_client_error::invalid_redirect` です。URL の中の空白は拒否せずパーセントエンコードします（ブラウザーや curl と同じです）。

どちらも応答の代わりに返ります。つまり、長すぎる連鎖の最後の 3xx は返りません。1 つずつ見たいなら `max_redirects(0)` にして、自分で追います。

## 応答の型 {#response}

```cpp
struct response {
    uint16_t status_code;                  // HTTP の状態コード
    glz::http_headers response_headers;    // 応答のヘッダー
    std::string response_body;             // 応答の本体
};
```

`glz::http_headers` は名前の大文字小文字を区別せずに検索でき同じ名前の繰り返しを許す容器です。サーバー側の説明は [Glaze：HTTP サーバー](glaze-http.md#http_headers)にあります。

## エラー処理 {#errors}

同期・非同期の要求は応答かエラーコードを持つ `std::expected` を返します。`has_value()` や `if (response)` で確かめ失敗なら `error()` で取り出します。

```cpp
auto response = client.get("https://example.com");

if (response) {
    std::cout << "Status: " << response->status_code << std::endl;    // 成功
} else {
    std::error_code ec = response.error();
    std::cerr << "Error: " << ec.message() << std::endl;              // 失敗
}
```

ストリームのエラーは `on_error` のコールバックで届きます。公式の文書にはクライアントが HTTP の 4xx と 5xx の状態を `std::errc::connection_refused` に変換する、という記述もあります。ただし、別の節にある `glz::http_status_category()` を使う記述（上の「ストリームの HTTP エラー」）と並べて読むと、どちらが今の動作か文書だけでは確かめられませんでした。ストリームでは `glz::http_status_from(ec)` で状態を調べる書き方をまず試します（これは筆者の判断です）。

クライアント固有のエラーとして、`glz::http_client_error` に `response_too_large`・`unframed_response`・`too_many_redirects`・`invalid_redirect` が出てきます。一覧の全体は公式の文書で確かめていません。

## 例 {#examples}

### ヘッダー付きの POST {#ex-post}

```cpp
#include "glaze/net/http_client.hpp"

int main() {
    glz::http_client client;

    glz::http_headers headers = {
        {"Content-Type", "text/plain"},
        {"Authorization", "Bearer your-token"}        // トークンはソースに書かず、設定から読む
    };

    auto response = client.post("https://api.example.com/data", "Hello, World!", headers);

    if (response) {
        std::cout << "Status: " << response->status_code << std::endl;
        std::cout << "Response: " << response->response_body << std::endl;
    } else {
        std::cerr << "Error: " << response.error().message() << std::endl;
    }
    return 0;
}
```

### JSON の POST {#ex-json}

```cpp
#include "glaze/net/http_client.hpp"
#include "glaze/glaze.hpp"

struct User {
    int id;
    std::string name;
    std::string email;
};

int main() {
    glz::http_client client;

    User user{123, "John Doe", "john@example.com"};

    auto response = client.post_json("https://api.example.com/users", user);   // 構造体をそのまま JSON にして送る

    if (response) {
        std::cout << "User created! Status: " << response->status_code << std::endl;
        std::cout << "Response: " << response->response_body << std::endl;
    } else {
        std::cerr << "Error: " << response.error().message() << std::endl;
    }
    return 0;
}
```

### future を使った並行の要求 {#ex-future}

```cpp
#include "glaze/net/http_client.hpp"
#include <future>
#include <vector>

int main() {
    glz::http_client client;

    std::vector<std::future<std::expected<glz::response, std::error_code>>> futures;

    futures.push_back(client.get_async("https://api.github.com/users/octocat"));   // 3 件を同時に出す
    futures.push_back(client.get_async("https://api.github.com/users/defunkt"));
    futures.push_back(client.get_async("https://api.github.com/users/pjhyett"));

    for (auto& future : futures) {
        auto response = future.get();                 // 完了を待つ
        if (response) {
            std::cout << "Status: " << response->status_code << std::endl;
        } else {
            std::cerr << "Error: " << response.error().message() << std::endl;
        }
    }
    return 0;
}
```

### コールバックを使った非同期の要求 {#ex-callback}

```cpp
#include "glaze/net/http_client.hpp"
#include <iostream>

int main() {
    glz::http_client client;

    client.get_async("https://api.github.com/users/octocat", {},       // 2 つめは空のヘッダー
        [](std::expected<glz::response, std::error_code> result) {     // 完了したときに呼ばれる
            if (result) {
                std::cout << "Async GET completed! Status: " << result->status_code << std::endl;
            } else {
                std::cerr << "Async GET failed: " << result.error().message() << std::endl;
            }
        });

    struct Data { int value = 42; };
    Data data;

    client.post_json_async("https://httpbin.org/post", data, {},
        [](std::expected<glz::response, std::error_code> result) {
            if (result) {
                std::cout << "Async JSON POST completed! Status: " << result->status_code << std::endl;
            } else {
                std::cerr << "Async JSON POST failed: " << result.error().message() << std::endl;
            }
        });

    // 非同期の処理が終わるまで、メインスレッドを生かす（例のための待ち）
    std::this_thread::sleep_for(std::chrono::seconds(2));
    return 0;
}
```

### 使い回すクライアント {#ex-reuse}

接続プールを活かすにはクライアントをクラスのメンバーにして、使い回します。

```cpp
class APIClient {
    glz::http_client client_;  // 同じインスタンスを使い続ける

public:
    std::vector<User> get_all_users() {
        auto response = client_.get("https://api.example.com/users");     // 接続はプールされる
        if (response && response->status_code == 200) {
            return glz::read_json<std::vector<User>>(response->response_body).value_or(std::vector<User>{});
        }
        return {};
    }

    User get_user(int id) {
        auto response = client_.get("https://api.example.com/users/" + std::to_string(id));  // プールの接続を再利用
        if (response && response->status_code == 200) {
            return glz::read_json<User>(response->response_body).value_or(User{});
        }
        return {};
    }
};
```

## URL の解析 {#parse_url}

クライアントのヘッダーには URL を部分に分ける道具があります。

```cpp
#include "glaze/net/http_client.hpp"

auto url_parts = glz::parse_url("https://api.example.com:8080/v1/users");
if (url_parts) {
    std::cout << "Protocol: " << url_parts->protocol << std::endl; // "https"
    std::cout << "Host: " << url_parts->host << std::endl;         // "api.example.com"
    std::cout << "Port: " << url_parts->port << std::endl;         // 8080
    std::cout << "Path: " << url_parts->path << std::endl;         // "/v1/users"
}
```

## チャンク形式の復号 {#chunked}

`Transfer-Encoding: chunked` の応答は自動で復号されます。呼び出し側からは見えません。サーバーが `Content-Length` を使ったかチャンクを使ったかにかかわらず `response_body` に組み上がった本体が入ります。チャンクの拡張（`;key=value`）は RFC 7230 に従って無視します。最後のチャンクのあとのトレーラーのヘッダーは、読んで捨てます。不正なチャンクの大きさは `protocol_error` を返します。ストリーム（`stream_request_v2`）ではチャンクが届くたびに `on_data` へ少しずつ渡します。

## 接続プール {#pool}

`http_client` は待機中の接続を `(ホスト, ポート, スキーム)` ごとに保って再利用します。取り出すときに 2 つの検査を通った接続だけを使います。

1 つめは**待機時間**です。`pool_idle_timeout` より前にプールへ戻った接続は再利用の前に捨てられます。既定は 4 秒で uvicorn の既定の `--timeout-keep-alive`（5 秒）のすぐ下に合わせてあります。サーバーの keep-alive の待機時間が違うならそれより少し短くします。

2 つめは**生きているかの能動的な確認**です。素の TCP のソケットには非ブロッキングの `MSG_PEEK` で、相手がすでに FIN か RST を送ったかを確かめます。SSL のソケットでは見えるのが暗号文だけなので、この確認は省き時刻による捨て方と透過的な再試行に任せます。

接続がプールへ戻るのは完全な応答のあとで、接続が開いたままのときだけです。`Connection: close`・`Connection: keep-alive` を求めない HTTP/1.0 の応答（RFC 9112 9.3）・`101 Switching Protocols` のあとは戻りません。最終の応答の前の `1xx` の応答はどの経路でも捨てられます（RFC 9110 15.2）。16 個を超えて送る相手には `std::errc::protocol_error` で失敗します。

```cpp
glz::http_client client;

// keep-alive の待機時間が 10 秒のサーバー向けに、8 秒にする
client.set_pool_idle_timeout(std::chrono::seconds(8));

// 1 つのホストに持つ待機中の接続を増やす（既定 10。urllib3 と同じ）
client.set_pool_max_connections_per_host(64);

// 能動的な確認を切る（時刻と再試行に任せる）。主に試験用。
// 切ると、取り出すたびのシステムコールを 1 回省ける代わりに、古い接続からの回復が少し遅れる
client.set_pool_active_liveness_check(false);

// プールの接続を全部捨てて閉じる。試験や、ホストが「今の接続を全部捨てて」と合図したとき（503 など）に使う
client.clear_connection_pool();
```

### 性能の注意 {#pool-perf}

接続の上限はホストごとに既定 10 本です。urllib3（requests）と同じ値です。OkHttp は 5 本、Java の HttpClient は HTTP/1.1 の RFC が勧める 6 本です。ピークで同じホストに対する並行数が上限を超えると、上限を超えて戻ってきた接続はプールされずに閉じられ K 本めを超える要求のたびに、接続と TLS の握手の費用を払います。持続的な並行数が既定を超えるなら観測した定常の並行数以上へ上限を上げます。

作業のスレッドは外部の executor なしで作った `http_client` なら自分の `io_context` を回すために内部で持ちます。外部の executor を渡した場合は、呼び出し側が回す責任を持ちます（`io_ctx.run()` など）。

## 透過的な再試行 {#retry}

接続レベルの失敗（`EOF`・`ECONNRESET`・`EPIPE`・`ECONNABORTED`・`ENOTCONN`・`ESHUTDOWN`）は、次の条件が**全部**そろうと新しい接続で**ちょうど 1 回だけ**再試行されます。メソッドが冪等（`GET`・`HEAD`・`OPTIONS`・`PUT`・`DELETE`・`TRACE`）であること。そして、その試行でサーバーがまだ応答を送り始めていないこと（ヘッダーの読み込みが終わっていないこと）です。

実運用で出会う 2 つの失敗に効きます。1 つめは**古いプールの接続**です。keep-alive の接続が、サーバー側の待機時間を過ぎて待ちました（uvicorn の既定は 5 秒）。手元の TCP は接続が開いていると言い要求の書き込みは OS の送信バッファに入り、読み込みが EOF か RST で失敗します。新しい接続でやり直すと成功します。2 つめは**新しいソケットへの書き込みでの失敗**です。サーバーは接続を受け付けたのに、要求を処理できません（受付の過負荷・`accept` と `read` のあいだのクラッシュ・レート制限による即時の切断）。書き込みは手元で成功し読み込みが失敗します。新しい接続でやり直せば成功します。

応答のバイトを 1 つでも受け取ったあとは、冪等なメソッドでも再試行されません。本体の途中で RST が来たときにサーバーがすでに処理した要求をクライアントが黙って出し直すことはありません。

### POST と PATCH {#retry-post}

`POST` と `PATCH` は**自動では再試行されません**。「要求が届かなかった」のか「届いたが応答が失われた」のかをクライアントは見分けられず、再試行すると冪等でない操作を黙って二重に実行しかねないからです。POST や PATCH を再試行したいならアプリの層で、冪等性のキーや明示的な再試行のトークンを使って作ります。

```cpp
auto resp = client.post("https://api.example.com/payments", body);
if (!resp) {
    // エラーを明示的に処理する。要求は処理されたかもしれないし、されていないかもしれない
    // 再試行するかどうかは、アプリの冪等性の状態を調べてから決める
}
```

### 再試行を切るには {#retry-off}

再試行を切るグローバルな設定は意図して用意されていません。再試行の条件は再試行が正しい場合に絞ってあるので、切っても挙動が変わるのは再試行が正しいはずの場面だけだからです。試験でどうしても必要なら `pool_idle_timeout` を小さくして古い接続を先に捨てさせ再試行を起こす失敗がそもそも起きないようにします。

## 応答の本体の上限 {#max_response_body_size}

悪意のあるまたは大きすぎる応答で、メモリを使い切られないようにクライアントにも上限があります。既定は `glz::http_default_max_body_size`（100 MB）で、超えると `glz::http_client_error::response_too_large` を返します。

```cpp
glz::http_client client;
client.max_response_body_size(10 * 1024 * 1024);   // 10 MB に制限する

auto result = client.get("http://example.com/large-file");
if (!result && result.error() == glz::http_client_error::response_too_large) {
    // 大きすぎる応答の処理
}
```

`0` は無制限です。この上限はストリームでない応答の経路すべてで守られます。`Content-Length` つきの応答は本体を読む前に検査するので、確保そのものを避けます。チャンク形式の応答は 1 つのチャンクを読む前に毎回検査し、積み上がる大きさに上限をかけます。

ストリームの API（`stream_request_v2`）はデータをコールバックで渡すだけで、内部で本体を溜めないのでこの上限は効きません。ストリームの内部のバッファが際限なく伸びるのを避けるには、`stream_request_params_v2` の `max_buffer_size` を使います。

## URL の道具 {#url}

クエリ文字列・フォームのデータ・URL のパスの部品をエンコード・デコード・解析する道具です。`application/x-www-form-urlencoded` の解析について[WHATWG の URL 規格](https://url.spec.whatwg.org/)に従います。

```cpp
#include "glaze/net/url.hpp"
```

`glaze/net/http.hpp` や `glaze/net/http_router.hpp` を読み込んでも使えます。

### デコード {#url_decode}

パーセントエンコードされた文字列を戻します。

```cpp
std::string decoded = glz::url_decode("hello%20world");  // "hello world"
std::string path = glz::url_decode("path%2Fto%2Ffile");  // "path/to/file"

std::string query = glz::url_decode("search+term");       // "search term"。+ は空白になる（フォーム形式）
```

`%20` は空白、`%2F` は `/`、`%3D` は `=`、`%26` は `&`、`%3F` は `?`、`%23` は `#` に戻ります。`+` が空白になるのは `url_decode` だけです。

### パスの要素のデコード {#url_decode_path}

`+` が空白を表すのはクエリ文字列とフォームの本体だけです。URL のパスでは `+` は**そのままの `+`** です（RFC 3986）。パスの要素には `%XX` だけを戻して `+` に触れない `url_decode_path` を使います。HTTP ルーターは `:param` と `*wildcard` の取り出しにこれを使っています。

```cpp
std::string segment = glz::url_decode_path("a+b%20c");  // "a+b c"
```

### バッファの再利用 {#url-buffer}

速さが要る場面では再利用できるバッファを渡して、確保を避けます。

```cpp
std::string buffer;
buffer.reserve(1024);                        // 最初に 1 回だけ確保

glz::url_decode("hello%20world", buffer);    // バッファに容量があれば確保なしで済む
std::cout << buffer << std::endl;            // "hello world"

glz::url_decode("foo%2Fbar", buffer);
std::cout << buffer << std::endl;            // "foo/bar"
```

### エンコード {#url_encode}

URL に安全に入れられる形にします。

```cpp
std::string encoded = glz::url_encode("hello world");     // "hello+world"
std::string path = glz::url_encode("path/to/file");       // "path%2Fto%2Ffile"
std::string special = glz::url_encode("a=b&c=d");         // "a%3Db%26c%3Dd"
```

規則は 3 つです。予約されていない文字（`A-Z`・`a-z`・`0-9`・`-`・`.`・`_`・`~`）は、そのまま通ります。空白は `+` になります（`application/x-www-form-urlencoded` に従います）。そのほかの文字はすべてパーセントエンコード（`%XX`）されます。

### パスの要素のエンコード {#url_encode_path_segment}

`url_encode` はクエリ文字列とフォームの本体向けです。URL のパスの要素には `url_encode_path_segment` を使います。空白を `%20` にし（パスの `+` はそのままの `+` だからです）、予約されていない文字以外を全部パーセントエンコードします。`/` と `+` も対象なので値は 1 つの要素のままです。要素ごとにエンコードして `/` でつなぎます。`url_decode_path` が逆の操作です。

```cpp
std::string url = "http://localhost:8080/files/" + glz::url_encode_path_segment("Q3 report+notes.txt");
// "http://localhost:8080/files/Q3%20report%2Bnotes.txt"
// "/files/:name" の経路は、"Q3 report+notes.txt" を取り出す
```

### クエリ文字列を組み立てる {#url-build}

```cpp
std::string query = "q=" + glz::url_encode(user_search) +
                    "&category=" + glz::url_encode(category);

// user_search = "C++ templates"、category = "programming/advanced" のとき
// "q=C%2B%2B+templates&category=programming%2Fadvanced"
```

エンコードとデコードは対称なので、往復で元に戻ります。

```cpp
std::string original = "Hello World! Special: /=&?#";
std::string encoded = glz::url_encode(original);
std::string decoded = glz::url_decode(encoded);
// decoded == original
```

### parse_urlencoded {#parse_urlencoded}

`key=value&key2=value2` の形を解析します。URL のクエリ文字列（`?limit=10&offset=20`）とフォームの POST の本体（`application/x-www-form-urlencoded`）に使えます。

```cpp
auto params = glz::parse_urlencoded("limit=10&offset=20&sort=name");

std::cout << params["limit"];   // "10"
std::cout << params["offset"];  // "20"
std::cout << params["sort"];    // "name"
```

キーと値は自動でデコードされます。

```cpp
auto params = glz::parse_urlencoded("name=John%20Doe&city=New+York");
std::cout << params["name"];  // "John Doe"
std::cout << params["city"];  // "New York"
```

端の場合の挙動です。

```cpp
auto p1 = glz::parse_urlencoded("key=");           // 値が空
// p1["key"] == ""

auto p2 = glz::parse_urlencoded("flag");           // 値のないキー
// p2["flag"] == ""

auto p3 = glz::parse_urlencoded("a=1&a=2&a=3");    // キーの重複は、最後の値が勝つ
// p3["a"] == "3"

auto p4 = glz::parse_urlencoded("");               // 空の文字列
// p4 は空

auto p5 = glz::parse_urlencoded("=value&a=1");     // 空のキーは読み飛ばす
// p5.size() == 1、p5["a"] == "1"
```

多くの要求を処理するサーバーではバッファを再利用して確保を減らします。

```cpp
std::unordered_map<std::string, std::string> params;   // 1 回だけ確保して使い回す
std::string key_buffer;
std::string value_buffer;

key_buffer.reserve(64);                                // 先に容量を確保
value_buffer.reserve(256);

for (const auto& query : incoming_queries) {
    glz::parse_urlencoded(query, params, key_buffer, value_buffer);  // 確保なしで解析
    handle_request(params);
}
```

内部でキーと値のバッファを管理する、引数 2 つの版もあります（`glz::parse_urlencoded("foo=bar&baz=qux", params);`）。

### split_target {#split_target}

URL のパスとクエリ文字列を分けます。

```cpp
auto [path, query] = glz::split_target("/api/users?limit=10&offset=20");
// path  == "/api/users"
// query == "limit=10&offset=20"

auto [path2, query2] = glz::split_target("/api/users");
// path2  == "/api/users"
// query2 == ""（空）
```

パスとクエリを別々に処理したいときに使います。

```cpp
std::string_view target = "/search?q=hello%20world&page=1";

auto [path, query_string] = glz::split_target(target);
auto params = glz::parse_urlencoded(query_string);

std::cout << "Path: " << path << std::endl;           // "/search"
std::cout << "Query: " << params["q"] << std::endl;    // "hello world"
std::cout << "Page: " << params["page"] << std::endl;  // "1"
```

### サーバーとの組み合わせ {#url-server}

Glaze の HTTP サーバーでは、クエリのパラメーターが自動で解析されて、要求のオブジェクトの `req.query` に入ります。`req.path` はクエリを除いたパス、`req.target` は全体の URL です。

フォームの POST（`application/x-www-form-urlencoded`）は本体に `parse_urlencoded` を使います。

```cpp
server.post("/login", [](const glz::request& req, glz::response& res) {
    // 種類を確かめる。メディアタイプは "; charset=utf-8" のようなパラメーターを持ちうるので、前方一致で見る
    auto ct = req.headers.first_value("content-type");
    if (!ct || !ct->starts_with("application/x-www-form-urlencoded")) {
        res.status(415).json({{"error", "Unsupported content type"}});
        return;
    }

    auto form = glz::parse_urlencoded(req.body);   // 本体を解析

    std::string username = form["username"];
    std::string password = form["password"];

    // 認証する...
});
```

### 関数の一覧 {#url-api}

宣言の形を引く用にまとめます。`url_decode` と `url_encode` と `url_decode_path` と `url_encode_path_segment` はどれも「文字列を返す版」と「出力のバッファを渡す版」の 2 つがあります。

```cpp
[[nodiscard]] std::string url_decode(std::string_view input);
void url_decode(std::string_view input, std::string& output);

[[nodiscard]] std::string url_decode_path(std::string_view input);       // + をそのまま残す
void url_decode_path(std::string_view input, std::string& output);

[[nodiscard]] std::string url_encode(std::string_view input);
void url_encode(std::string_view input, std::string& output);

[[nodiscard]] std::string url_encode_path_segment(std::string_view input);  // 空白は %20、/ は %2F
void url_encode_path_segment(std::string_view input, std::string& output);

// 新しいマップを返す
[[nodiscard]] std::unordered_map<std::string, std::string>
    parse_urlencoded(std::string_view query_string);

// 渡したマップへ書く（容量を再利用）
void parse_urlencoded(std::string_view query_string,
                      std::unordered_map<std::string, std::string>& output);

// バッファを全部渡す（確保が最小）
void parse_urlencoded(std::string_view query_string,
                      std::unordered_map<std::string, std::string>& output,
                      std::string& key_buffer,
                      std::string& value_buffer);

struct target_components {
    std::string_view path{};
    std::string_view query_string{};
};
constexpr target_components split_target(std::string_view target) noexcept;

// 16 進の 1 文字を 0〜15 にする。不正なら -1
constexpr int hex_char_to_int(char c) noexcept;
```

## よくあるミス

??? failure "`if (response)` が真なのに、失敗している"
    **原因**: `expected` が表すのは通信の成否だけ。サーバーが 404 や 500 を返しても、通信は成功している。
    **対処**: `response->status_code` も確かめる。

??? failure "リダイレクトされず 301 や 302 が返る"
    **原因**: 3xx は既定では追わない。
    **対処**: `client.max_redirects(10)` などで許す。ストリームの要求は設定にかかわらず追わない。

??? failure "HTTPS で certificate verify failed"
    **原因**: 信頼する証明書の起点が空（vcpkg や Conan の OpenSSL では、CA の束が同梱されていないことがある）。サーバーが信頼できないわけではない。
    **対処**: `add_ca_certificate_file` か `add_ca_certificates_pem` で束を渡す。`verify_none` で検証を切らない。

??? failure "POST が失敗したあとで、二重に処理されていた"
    **原因**: POST と PATCH は自動の再試行をしない。呼び出し側が失敗を見てそのまま出し直した。サーバーは最初の要求を処理していたかもしれない。
    **対処**: アプリで冪等性のキーを使い再試行の可否を決める。

??? failure "大きな応答で response_too_large になる"
    **原因**: 本体が `max_response_body_size`（既定 100 MB）を超えた。
    **対処**: 大きなファイルはストリームで受ける。上限が小さすぎるなら上げる。

??? failure "毎回の接続で、握手が遅い"
    **原因**: 要求のたびに `glz::http_client` を作っている。プールが空で毎回接続と TLS の握手をしている。
    **対処**: クライアントを 1 つ作って使い回す。

## これだけ覚える

- `glz::http_client` は 1 つを使い回す。戻り値は `std::expected`。状態コードは別に確かめる。
- 同期・future・コールバックの 3 通り。大きな応答は `stream_request_v2`。
- 3xx は `max_redirects` で許す。認証情報は別のオリジンへ持ち出さない。
- 冪等なメソッドだけ切断で 1 回再試行する。POST と PATCH はしない。
- HTTPS は既定で検証する。足りないときは起点を**足す**。切らない。
- URL の道具はクエリには `url_encode`・`parse_urlencoded`、パスの要素には `url_encode_path_segment`・`url_decode_path`。

## 関連ページ

- [Glaze](glaze.md)
- [Glaze：RPC・HTTP・性能](glaze-network.md)
- [Glaze：HTTP サーバー](glaze-http.md)
- [Glaze：WebSocket](glaze-websocket.md)
- [Glaze：JSON の詳細](glaze-json.md)

## 参考資料

Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>、v9.1.0 の時点）の次の文書を全部読んで書きました。

- `docs/networking/http-client.md`
- `docs/networking/url.md`
- `docs/networking/body-size-limits.md`（クライアントの節）
- `docs/networking/http-rest-support.md`（本体の区切りの節）

読めていない範囲（解説していません）: `glz::http_client_error` の全列挙子、HTTP クライアントのプロキシ・Cookie の扱い（公式の文書に記述がありませんでした）、`http_stream_connection` のほかのメンバー。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。エラー処理の節の「ストリームのエラー」の食い違いは、文書だけでは決められなかった点で、手元で試していません。
