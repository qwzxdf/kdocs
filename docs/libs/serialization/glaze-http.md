---
title: Glaze：HTTP サーバー
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze：HTTP サーバー

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/net/http_server.hpp>`
</div>

ゲームのランキング・セーブデータの同期・マッチングの受付など小さなサーバーを自分で書く場面があります。ブラウザーやほかのツールから、JSON でやり取りできれば十分なことが多いです。ところが、HTTP サーバーを一から作ると、受信・解析・ルーティング・応答・接続の管理と手間がかさみます。

Glaze は JSON の読み書きと同じ道具で、**HTTP サーバーとクライアント**も持っています。ASIO（非同期の入出力ライブラリ）の上で動き構造体をそのまま `res.json(obj)` で返せます。クラスを登録すれば REST の API を自動で作る機能もあります。このページでは**サーバー側**（導入・ルーティング・ミドルウェア・REST・CORS・TLS）を説明します。クライアントと URL の道具は [Glaze：HTTP クライアント](glaze-http-client.md)、WebSocket は [Glaze：WebSocket](glaze-websocket.md) にあります。

公式ドキュメントの `networking/` フォルダーの `http-server.md`・`http-router.md`・`http-rest-support.md`・`rest-registry.md`・`http-examples.md`・`advanced-networking.md`・`asio-setup.md`・`tls-support.md`・`body-size-limits.md` を読んで書いています。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。

!!! tip "ポイント"
    - ASIO が必要。Glaze のコアのシリアライズは何にも依存しないが、HTTP は別。
    - `server.get("/path", [](const glz::request& req, glz::response& res) {...})` で経路を登録し、`bind(...).with_signals()` のあとで `start()` と `wait_for_signal()`。
    - `start()` は待たずに戻る。`wait_for_signal()` で止まらないと `main` がすぐ終わる。
    - 経路は `:param` と `*wildcard`。優先は静的 → パラメーター → ワイルドカードの順。
    - ミドルウェアは `use()`（前だけ）と `wrap()`（前後）。`next()` は同期で呼ぶ。
    - 本体の大きさ（既定 100 MB）とヘッダーの大きさ（既定 64 KB）には上限がある。公開サーバーでは小さくする。

## 全体像 {#overview}

1 件の要求がサーバーの中をどの順に通るかを図にします。

<svg class="fig flow" viewBox="0 0 720 270" role="img" aria-label="HTTP サーバーが 1 件の要求を処理する順序"><defs><marker id="gnD" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">HTTP サーバー：要求が通る順序</text><rect x="14" y="60" width="106" height="70" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="67.0" y="99.0" text-anchor="middle" style="font-size:13px;font-weight:600">受信</text><text x="67" y="150" text-anchor="middle" style="font-size:10px">ヘッダー上限 64 KB</text><text x="67" y="164" text-anchor="middle" style="font-size:10px">ボディ上限 100 MB</text><line x1="120" y1="95" x2="132" y2="95" stroke="currentColor" stroke-width="2" marker-end="url(#gnD)"/><rect x="132" y="60" width="106" height="70" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="185.0" y="99.0" text-anchor="middle" style="font-size:13px;font-weight:600">use()</text><text x="185" y="150" text-anchor="middle" style="font-size:10px">ログ・認証・CORS</text><text x="185" y="164" text-anchor="middle" style="font-size:10px">全部が必ず走る</text><line x1="238" y1="95" x2="250" y2="95" stroke="currentColor" stroke-width="2" marker-end="url(#gnD)"/><rect x="250" y="60" width="106" height="70" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="303.0" y="99.0" text-anchor="middle" style="font-size:13px;font-weight:600">ルート探し</text><text x="303" y="150" text-anchor="middle" style="font-size:10px">WebSocket → ストリーム</text><text x="303" y="164" text-anchor="middle" style="font-size:10px">→ 通常の順</text><line x1="356" y1="95" x2="368" y2="95" stroke="currentColor" stroke-width="2" marker-end="url(#gnD)"/><rect x="368" y="60" width="106" height="70" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="421.0" y="99.0" text-anchor="middle" style="font-size:13px;font-weight:600">wrap()</text><text x="421" y="150" text-anchor="middle" style="font-size:10px">前後に処理</text><text x="421" y="164" text-anchor="middle" style="font-size:10px">next() を同期で</text><line x1="474" y1="95" x2="486" y2="95" stroke="currentColor" stroke-width="2" marker-end="url(#gnD)"/><rect x="486" y="60" width="106" height="70" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="539.0" y="99.0" text-anchor="middle" style="font-size:13px;font-weight:600">ハンドラー</text><text x="539" y="150" text-anchor="middle" style="font-size:10px">res.json(...)</text><text x="539" y="164" text-anchor="middle" style="font-size:10px">res.status(...)</text><line x1="592" y1="95" x2="604" y2="95" stroke="currentColor" stroke-width="2" marker-end="url(#gnD)"/><rect x="604" y="60" width="106" height="70" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="657.0" y="99.0" text-anchor="middle" style="font-size:13px;font-weight:600">送信</text><text x="657" y="150" text-anchor="middle" style="font-size:10px">HEAD・204 などは</text><text x="657" y="164" text-anchor="middle" style="font-size:10px">ボディなし</text><text x="360" y="205" text-anchor="middle" style="font-size:12px">ミドルウェアが 400 以上の状態を入れると、ハンドラーと wrap は飛ばされる。</text><text x="360" y="225" text-anchor="middle" style="font-size:12px">404（経路なし）・405（メソッドが違う）・OPTIONS も、この順序の途中でサーバーが返す。</text><text x="360" y="250" text-anchor="middle" style="font-size:12px">応答フック（response hooks）は、サーバー自身が返す応答すべてを見る。</text></svg>

受信した要求は先にヘッダーと本体の上限で検査されます。そのあと `use()` で足したミドルウェアが登録順に**全部**走ります。経路は WebSocket、ストリーム、通常の順で探します。`wrap()` は見つけたハンドラーの前後を包みます。ミドルウェアが 400 以上の状態を入れると、ハンドラーと `wrap` は飛ばされますが、`use()` 側の CORS のヘッダーなどは応答に残ります。

## ASIO を入れる {#asio-setup}

Glaze の核になるシリアライズのライブラリは、外部に依存しません。ASIO が要るのは通信機能だけです。

JSON・BEVE の読み書きと CSV・TOML の解析は、ASIO を要しません。HTTP サーバー（`glaze/net/http_server.hpp`）・HTTP クライアント（`glaze/net/http_client.hpp`）・WebSocket クライアント（`glaze/net/websocket_client.hpp`）・REPE の `asio_server` と `asio_client`（`glaze/ext/glaze_asio.hpp`）は、ASIO が必要です。

Glaze は `__has_include` で ASIO を自動検出します。優先は**スタンドアロンの ASIO**（`<asio.hpp>`）で、見つからなければ **Boost.Asio**（`<boost/asio.hpp>`）を使います。インクルードのパスにヘッダーがあれば、設定は要りません。

### スタンドアロンの ASIO（推奨） {#asio-standalone}

ヘッダーだけのライブラリで依存はありません（TLS を使うなら OpenSSL が要ります）。パッケージ管理ソフトで入れます。

```bash
# macOS（Homebrew）
brew install asio

# Ubuntu / Debian
sudo apt-get install libasio-dev

# Arch Linux
sudo pacman -S asio

# vcpkg
vcpkg install asio

# Conan
conan install asio/1.28.0@
```

Windows の Visual Studio なら vcpkg が一番手軽です。CMake の FetchContent で取る方法もあります。

```cmake
include(FetchContent)

FetchContent_Declare(
  asio
  GIT_REPOSITORY https://github.com/chriskohlhoff/asio.git
  GIT_TAG asio-1-36-0        # 版を固定する
  GIT_SHALLOW TRUE           # 履歴は取らない
)
FetchContent_MakeAvailable(asio)

# インクルードのパスを足す
target_include_directories(your_target PRIVATE ${asio_SOURCE_DIR}/asio/include)
```

[think-async.com](https://think-async.com/Asio/) から手でダウンロードして、`include` ディレクトリをコンパイラーのパスへ足す方法もあります。

### Boost.Asio {#asio-boost}

すでに Boost を使っているなら Boost.Asio も使えます。

```bash
# macOS（Homebrew）
brew install boost
# Ubuntu / Debian
sudo apt-get install libboost-system-dev
# Arch Linux
sudo pacman -S boost
# vcpkg
vcpkg install boost-asio
# Conan
conan install boost/1.83.0@
```

CMake からは `find_package(Boost REQUIRED COMPONENTS system)` と `target_link_libraries(your_target PRIVATE Boost::system)` で結びます。

### CMake の設定 {#asio-cmake}

Glaze には CMake の補助 `glaze_setup_asio()` があります。ASIO の実装を 1 つだけ選んで、`glaze::asio` というターゲットとして公開します。`glaze::asio` に結ぶのが通信機能をつなぐ推奨の方法です。`find_package` でも `FetchContent`・`add_subdirectory` でも使えます。

```cmake
find_package(glaze CONFIG REQUIRED)   # または FetchContent_MakeAvailable(glaze)

glaze_setup_asio()                    # Boost・スタンドアロン・同梱の ASIO から 1 つ選ぶ

add_executable(myapp main.cpp)
target_link_libraries(myapp PRIVATE glaze::glaze glaze::asio)
```

`glaze_setup_asio()` は次の順で探します。1 つめは Boost.Asio（`find_package(Boost CONFIG)`）で、見つかれば `GLZ_USE_BOOST_ASIO` も定義します。2 つめはスタンドアロンの ASIO（`find_package(Asio)`、同梱の `FindAsio.cmake`）、3 つめは `glaze_USE_BUNDLED_ASIO=ON`（既定）のときの `FetchContent` による同梱の ASIO です。

この仕組みの利点は Boost が選ばれたときに `glaze::asio` が `GLZ_USE_BOOST_ASIO` を持ち `glaze/ext/glaze_asio.hpp` を Boost 側へ固定することです。これがないとスタンドアロンの `<asio.hpp>` と Boost の両方がパスにある環境で、CMake は Boost を結んだのに、ヘッダーは静かにスタンドアロンの ASIO でコンパイルされる、という食い違いが起きえます。`glaze::asio` に結んでおけば CMake とヘッダーが連動します。マクロを手で設定する必要はありません。`-Dglaze_USE_BUNDLED_ASIO=OFF` にするとダウンロードせずシステムのパッケージを必須にできます。

FetchContent で Glaze と ASIO を両方取る完全な例です。

```cmake
cmake_minimum_required(VERSION 3.31)
project(MyNetworkingApp LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

include(FetchContent)

FetchContent_Declare(
  glaze
  GIT_REPOSITORY https://github.com/stephenberry/glaze.git
  GIT_TAG main               # 本番ではリリースのタグへ固定する
  GIT_SHALLOW TRUE
)
FetchContent_MakeAvailable(glaze)

FetchContent_Declare(
  asio
  GIT_REPOSITORY https://github.com/chriskohlhoff/asio.git
  GIT_TAG asio-1-36-0
  GIT_SHALLOW TRUE
)
FetchContent_MakeAvailable(asio)

add_executable(myapp main.cpp)
target_link_libraries(myapp PRIVATE glaze::glaze)
target_include_directories(myapp PRIVATE ${asio_SOURCE_DIR}/asio/include)

# MSVC では、標準準拠のプリプロセッサーが要る
if(MSVC)
    target_compile_options(myapp PRIVATE /Zc:preprocessor)
endif()
```

システムの ASIO を使うなら `find_package(asio CONFIG QUIET)` で探し、見つからなければ `find_path(ASIO_INCLUDE_DIR asio.hpp)` で手探りし、それでもなければ `message(FATAL_ERROR ...)` で止めます。Boost.Asio なら `target_link_libraries(myapp PRIVATE glaze::glaze Boost::system)` です。

### 設定のオプション {#asio-options}

スタンドアロンの ASIO と Boost.Asio の両方があるとき Glaze は**スタンドアロンを優先**します。Boost.Asio へ強制するには、ヘッダーの前に `#define GLZ_USE_BOOST_ASIO` を書くか CMake の `target_compile_definitions(myapp PRIVATE GLZ_USE_BOOST_ASIO)` を使います。どちらが有効かは `glaze/ext/glaze_asio.hpp` を読んだあと `GLZ_USING_BOOST_ASIO` が定義されているかで分かります。

### OpenSSL（HTTPS・WSS） {#asio-ssl}

HTTPS と安全な WebSocket（wss://）には OpenSSL が必要です。`brew install openssl`、`sudo apt-get install libssl-dev`、`sudo pacman -S openssl`、`vcpkg install openssl` で入れます。CMake では次のようにします。

```cmake
find_package(OpenSSL REQUIRED)
target_link_libraries(myapp PRIVATE OpenSSL::SSL OpenSSL::Crypto)

# Glaze の SSL を有効にする
target_compile_definitions(myapp PRIVATE GLZ_ENABLE_SSL)
```

macOS の Homebrew では、OpenSSL のパスを指定する必要があるかもしれません。`brew --prefix openssl` の結果を `OPENSSL_ROOT_DIR` に設定してから `find_package(OpenSSL REQUIRED)` を呼びます。

### プラットフォーム別の注意 {#asio-platform}

Windows では ASIO が Winsock の `ws2_32` を要するので、`target_link_libraries(myapp PRIVATE ws2_32)` を足します。MSVC では `/Zc:preprocessor` も必要です。macOS は TLS 用の OpenSSL のパス以外に特別な設定はありません。Linux も同様ですがスレッドを使うなら `find_package(Threads REQUIRED)` と `Threads::Threads` を結びます。

### つまずいたとき {#asio-trouble}

- 「asio.hpp not found」: ヘッダーがインクルードのパスにありません。パッケージで入れるかパスを足すか FetchContent を使います。
- 「standalone or boost asio must be included」: どちらの ASIO も見つからないときの `static_assert` です。入れ方とパスを確かめます。
- Boost.Asio でリンクエラー: `Boost::system` に結びます。
- SSL のハンドシェイクが失敗する: OpenSSL が正しく入って結ばれているか確かめます。macOS ではシステムの LibreSSL ではなく Homebrew の OpenSSL を使っているかを確かめます。
- Linux で pthread の未定義参照: `Threads::Threads` を結びます。

### 動く最小の例 {#asio-hello}

ここまでの設定ができているか確かめる最小のサーバーです。

```cpp
// main.cpp
#include "glaze/net/http_server.hpp"
#include <iostream>

int main() {
    glz::http_server server;

    server.get("/hello", [](const glz::request&, glz::response& res) {    // GET /hello の経路
        res.json({{"message", "Hello from Glaze!"}});                      // JSON で返す
    });

    server.bind("127.0.0.1", 8080).with_signals();  // 自分の PC からだけ受ける。Ctrl+C で止まるようにする

    std::cout << "Server running on http://127.0.0.1:8080\n";

    server.start();             // 待たずに戻る
    server.wait_for_signal();   // Ctrl+C まで待つ

    return 0;
}
```

## サーバーを作る {#server}

### 最初のサーバー {#server-basic}

```cpp
#include "glaze/net/http_server.hpp"
#include <iostream>

glz::http_server server;

// 経路を登録する
server.get("/hello", [](const glz::request& /*req*/, glz::response& res) {
    res.body("Hello, World!");   // 本文を文字列で返す
});

// start() は待たずに戻る。main が終わらないよう、あとで待つ
server.bind("127.0.0.1", 8080)    // アドレスとポート
      .with_signals();            // Ctrl+C（SIGINT）で止まるようにする

std::cout << "Server running on http://127.0.0.1:8080\n";
std::cout << "Press Ctrl+C to stop\n";

server.start();                   // 受付を始める
server.wait_for_signal();         // 止められるまでここで待つ
```

`bind` と `with_signals` は同じサーバーを返すので、つなげて書けます。

### HTTPS のサーバー {#server-https}

テンプレート引数で TLS を有効にした型 `glz::https_server`（`glz::http_server<true>` と同じ）を使います。証明書と秘密鍵を読み込みます。

```cpp
#include "glaze/net/http_server.hpp"

glz::https_server server;                         // TLS つきのサーバー

server.load_certificate("cert.pem", "key.pem");   // 証明書と秘密鍵（PEM）
server.set_ssl_verify_mode(0);                    // クライアント証明書は検査しない

server.get("/secure", [](const glz::request& req, glz::response& res) {
    res.json({{"secure", true}, {"message", "This is HTTPS!"}});
});

server.bind(8443);
server.start();
```

詳しくは「[TLS（HTTPS）](#tls)」にあります。

### 待ち受けるアドレスとポート {#server-bind}

```cpp
server.bind("127.0.0.1", 8080);  // 自分の PC からだけ受ける
server.bind("0.0.0.0", 8080);    // すべてのネットワークインターフェースで受ける
server.bind(8080);               // ポートだけ。アドレスを省くと全部で受ける
server.bind("::1", 8080);        // IPv6 のローカルホスト
server.bind("::", 8080);         // IPv6 のすべて
```

開発中は `127.0.0.1` にしておくとほかの PC から届かず安全です。公開するときだけ `0.0.0.0` にします。

### スレッド数 {#server-threads}

```cpp
server.start();   // 既定。std::thread::hardware_concurrency() 本（最低 1 本）の作業スレッド
server.start(4);  // 4 本のスレッドで処理する
server.start(0);  // 作業スレッドを作らない。io_context::run() は呼び出し側が回す
```

`start(0)` は ASIO の `io_context` を自分で管理するとき（次の「外部の io_context」）に使います。

### エラーのハンドラー {#server-error}

サーバー内で起きたエラーを受け取る関数をコンストラクターか `on_error()` で渡せます。

```cpp
// 方法 1：コンストラクターに渡す
auto error_handler = [](std::error_code ec, std::source_location loc) {
    std::fprintf(stderr, "Server error at %s:%d: %s\n",
                loc.file_name(), loc.line(), ec.message().c_str());   // どこで何が起きたか
};
glz::http_server server(nullptr, error_handler);

// 方法 2：作ってから設定する
server.on_error([](std::error_code ec, std::source_location loc) {
    std::fprintf(stderr, "Server error at %s:%d: %s\n",
                loc.file_name(), loc.line(), ec.message().c_str());
});
```

### 外部の io_context を使う {#server-io-context}

ほかの ASIO のコンポーネントと入出力のループを共有したいときや生存期間を外から管理したいときは、自分の `asio::any_io_executor` を渡せます。

```cpp
#include "glaze/net/http_server.hpp"
#include <asio/io_context.hpp>
#include <memory>
#include <thread>

auto io_ctx = std::make_shared<asio::io_context>();     // 共有する io_context

glz::http_server server(io_ctx->get_executor());        // その executor を渡す

server.get("/hello", [](const glz::request&, glz::response& res) {
    res.body("Hello, World!");
});

server.bind(8080);
server.start(0);                                        // 作業スレッドは作らない（0）

std::thread io_thread([io_ctx]() {                      // io_context は自分のスレッドで回す
    io_ctx->run();
});

// ... 終わるとき ...
server.stop();       // 先にサーバーを止めて
io_ctx->stop();      // io_context を止め
io_thread.join();    // スレッドを待つ
```

使いどころは複数のサーバーやクライアントで `io_context` を共有するときスレッドの管理を細かく制御したいとき、すでに ASIO を使っているアプリへ組み込むときです。**外部の `io_context` を使うときは `start(0)` を渡し**、自分で `io_context::run()` を呼びます。

複数のサーバーを同じ `io_context` で動かすこともできます。

```cpp
auto io_ctx = std::make_shared<asio::io_context>();

glz::http_server http_server(io_ctx);                   // HTTP
http_server.get("/api/v1", [](const glz::request&, glz::response& res) {
    res.json({{"version", "1.0"}});
});
http_server.bind(8080);
http_server.start(0);

glz::https_server https_server(io_ctx);                 // HTTPS。同じ io_context
https_server.load_certificate("cert.pem", "key.pem");
https_server.get("/api/v2", [](const glz::request&, glz::response& res) {
    res.json({{"version", "2.0"}, {"secure", true}});
});
https_server.bind(8443);
https_server.start(0);

std::vector<std::thread> threads;                       // 1 つのスレッド群で両方を処理する
const size_t num_threads = std::thread::hardware_concurrency();
for (size_t i = 0; i < num_threads; ++i) {
    threads.emplace_back([io_ctx]() { io_ctx->run(); });
}

// ... 終了待ちのあと ...
http_server.stop();
https_server.stop();
io_ctx->stop();
for (auto& t : threads) { if (t.joinable()) t.join(); }
```

## 経路（ルート）を登録する {#routes}

### 基本の経路 {#routes-basic}

```cpp
// GET
server.get("/users", [](const glz::request& req, glz::response& res) {
    res.json(get_all_users());       // 構造体や配列をそのまま JSON にして返す
});

// POST
server.post("/users", [](const glz::request& req, glz::response& res) {
    User user;
    if (auto ec = glz::read_json(user, req.body)) {   // 本体を構造体へ読む
        res.status(400).body("Invalid JSON");         // 読めなければ 400
        return;
    }
    create_user(user);
    res.status(201).json(user);                       // 作ったので 201
});

// そのほかのメソッド
server.route(glz::http_method::PUT, "/users/:id", handler);
server.route(glz::http_method::DELETE, "/users/:id", handler);
```

`get`・`post`・`put`・`del`（DELETE）・`patch` があり `route(メソッド, パス, ハンドラー)` で HEAD や OPTIONS も登録できます。

### 経路のパラメーター {#routes-params}

パスの一部を `:名前` で変数として受けられます。複数も書けます。`*名前` は残りのパス全部を受けるワイルドカードです。

```cpp
server.get("/users/:id", [](const glz::request& req, glz::response& res) {
    int user_id = std::stoi(req.params.at("id"));      // パスの :id が文字列で入る
    res.json(get_user_by_id(user_id));
});

server.get("/users/:user_id/posts/:post_id",           // 複数のパラメーター
    [](const glz::request& req, glz::response& res) {
        int user_id = std::stoi(req.params.at("user_id"));
        int post_id = std::stoi(req.params.at("post_id"));
        res.json(get_user_post(user_id, post_id));
    });

server.get("/files/*path", [](const glz::request& req, glz::response& res) {
    std::string file_path = req.params.at("path");     // /files/ より後ろ全部（スラッシュを含む）
    serve_static_file(file_path, res);
});
```

取り出したパラメーターは**パーセントデコード済み**です。`+` はそのまま `+` で空白にはなりません。`+` が空白になるのはクエリ文字列とフォームの本体だけだからです。

デコードしたあとの `:param` と `*wildcard` が、次のどれかなら経路は**一致しません**。`..` という要素を含む。先頭が `/` か `\`。先頭が Windows のドライブ（1 文字のあとに `:`、たとえば `C:`）。NUL バイト（`%00`）を含む。途中のエンコードされた区切りやほかの場所のコロン（`ab:c`・`notes/C:x`）は有効です。ファイルのパスへ使う値がディレクトリの外へ出るのを防ぐ防御のための規則です。

### 一致しない要求 {#routes-unmatched}

パスに経路がなければ `404 Not Found` を返します。パスに経路があるのにそのメソッドの経路がなければ `405 Method Not Allowed` を返します。`Allow` ヘッダーに登録されているメソッド（通常・ストリーム・WebSocket。WebSocket は GET と数えます）を並べ `GET` があれば `HEAD` も足し、サーバー自身が答える `OPTIONS` も足します。WebSocket の経路へのアップグレードを求めない `GET` には、`Upgrade: websocket` を添えた `426 Upgrade Required` を返します。

これらの応答は経路のハンドラーが動く位置で作られます。要求フックとミドルウェア（CORS など）のあとで、応答フックの前です。そのため、フックが足したヘッダーは残りフックはすべての応答を見ます。`wrap()` が包むのは経路のハンドラーだけです。`OPTIONS` の扱いは後述の「[CORS](#cors)」にあります。

### クエリのパラメーター {#routes-query}

`?q=hello&page=1` のようなクエリは自動で解析されて `req.query` に入ります。

```cpp
// GET /search?q=hello&page=1&limit=20
server.get("/search", [](const glz::request& req, glz::response& res) {
    std::string query;
    int page = 1;       // 既定値
    int limit = 10;

    if (auto it = req.query.find("q"); it != req.query.end()) {
        query = it->second;                // URL デコード済み
    }
    if (auto it = req.query.find("page"); it != req.query.end()) {
        page = std::stoi(it->second);
    }
    if (auto it = req.query.find("limit"); it != req.query.end()) {
        limit = std::stoi(it->second);
    }

    res.json(search(query, page, limit));
});
```

要求のオブジェクトで使える値は 4 つあります。`req.target` はクエリ込みの URL（`/search?q=hello&page=1`）、`req.path` はクエリを除いたパス（`/search`）、`req.params` は経路のパラメーター（URL デコード済み）、`req.query` は解析したクエリの表です。クエリ文字列だけを単独で解析したいときは、[URL の道具](glaze-http-client.md#url)を使います。

### パラメーターの制約 {#routes-constraints}

パラメーターの値を検査する関数を経路ごとに付けられます。正規表現でも自前の解析でも書けます。

```cpp
// 数字だけの ID
glz::param_constraint id_constraint{
    .description = "User ID must be numeric",       // 説明（OpenAPI などの文書に使う）
    .validation = [](std::string_view value) {      // true なら合格
        if (value.empty()) return false;
        for (char c : value) {
            if (!std::isdigit(c)) return false;
        }
        return true;
    }
};

server.get("/users/:id", handler, {.constraints = {{"id", id_constraint}}});   // 経路の spec に渡す
```

ほかの例を短く並べます。UUID は正規表現でユーザー名は「3〜20 文字の英数字かアンダースコア」で、16 進のカラーコードは「# のあとに 6 つの 16 進数」で検査できます。

```cpp
glz::param_constraint uuid{
    .description = "Must be a valid UUID",
    .validation = [](std::string_view value) {
        std::regex uuid_regex(R"([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})");
        return std::regex_match(std::string(value), uuid_regex);
    }
};
router.get("/sessions/:session_id", session_handler, {.constraints = {{"session_id", uuid}}});

glz::param_constraint username{
    .description = "Username: 3-20 alphanumeric characters or underscore",
    .validation = [](std::string_view value) {
        if (value.size() < 3 || value.size() > 20) return false;     // 長さ
        for (char c : value) {
            if (!std::isalnum(c) && c != '_') return false;          // 使える文字
        }
        return true;
    }
};

glz::param_constraint hex_color{
    .description = "Valid hex color code",
    .validation = [](std::string_view value) {
        if (value.size() != 7 || value[0] != '#') return false;
        for (size_t i = 1; i < value.size(); ++i) {
            if (!std::isxdigit(value[i])) return false;
        }
        return true;
    }
};
```

ほかにも拡張子の確認（`value.ends_with(".txt")`）、完全一致（`value == "admin"`）、「2 で始まる 4 桁の年」といった検査が同じ形で書けます。ワイルドカードにも制約が付けられます。ファイルのパスなら使える文字を絞ります。

```cpp
glz::param_constraint safe_path{
    .description = "Safe file path",
    .validation = [](std::string_view value) {
        for (char c : value) {
            if (!(std::isalnum(c) || c == '/' || c == '.' || c == '_' || c == '-')) return false;
        }
        return true;
    }
};

router.get("/files/*path", file_handler, {.constraints = {{"path", safe_path}}});
```

制約が `false` を返すとその経路は**一致しなかった**ものとして扱われます。`router.match(...)` はハンドラーなしを返し `glz::http_server` では既定で `404 Not Found`（ほかのメソッドの経路が一致するなら `405`）になります。`400` で検査の詳細を返したいなら制約ではなくハンドラーの中で検査して、応答を自分で設定します。`description` は OpenAPI のパスパラメーターの説明とデバッグの出力に使われます。実行時の応答の本文にはなりません。

## 要求と応答の型 {#request-response}

### request {#request}

ハンドラーが受け取る要求です。

```cpp
struct request {
    http_method method;                                    // GET・POST など
    std::string target;                                    // "/users/123"
    std::unordered_map<std::string, std::string> params;   // 経路のパラメーター
    glz::http_headers headers;                             // HTTP ヘッダー
    std::string body;                                      // 要求の本体
    std::string remote_ip;                                 // クライアントの IP
    uint16_t remote_port;                                  // クライアントのポート
};
```

### response {#response}

応答を組み立てるためのものです。メソッドをつなげて書けます。

```cpp
struct response {
    int status_code = 200;
    glz::http_headers response_headers;
    std::string response_body;

    response& status(int code);
    response& header(std::string_view name, std::string_view value);     // 同じ名前があれば置き換える
    response& add_header(std::string_view name, std::string_view value); // 追加する。Set-Cookie など用
    response& body(std::string_view content);
    response& content_type(std::string_view type);

    template <class T = glz::generic>
    response& json(T&& value);                // 任意の型 T を JSON にする

    template <auto Opts, class T>
    response& body(T&& value);                // 任意の型 T を、Opts の形式で書く
};
```

`glz::generic`（以前の名前は `glz::json_t`）は動的な JSON の型です。`response::json` の既定の引数になっていて、柔軟なデータを書くときに使えます。

応答の組み立ては次のように書きます。

```cpp
server.get("/api/data", [](const glz::request& req, glz::response& res) {
    res.status(200);                              // 状態コード
    res.header("X-Custom-Header", "value");       // ヘッダー
    res.content_type("application/json");
    res.body("{\"message\": \"Hello\"}");         // 本体

    // つなげて書く
    res.status(201)
       .header("Location", "/api/data/123")
       .json({{"id", 123}, {"created", true}});
});
```

### JSON の応答 {#response-json}

構造体はそのまま `res.json(...)` で JSON になります。整形が必要なら `glz::opts` を渡す形を使います。

```cpp
struct User {
    int id;
    std::string name;
    std::string email;
};

server.get("/users/:id", [](const glz::request& req, glz::response& res) {
    User user = get_user(std::stoi(req.params.at("id")));
    res.json(user);                                  // 自動で JSON に直列化
});

server.get("/users/:id/detailed", [](const glz::request& req, glz::response& res) {
    User user = get_user(std::stoi(req.params.at("id")));
    res.body<glz::opts{.prettify = true}>(user);     // 読みやすい形に整形して返す
});
```

### エラーの応答 {#response-error}

```cpp
server.get("/users/:id", [](const glz::request& req, glz::response& res) {
    try {
        int id = std::stoi(req.params.at("id"));     // 数字でなければ例外
        User user = get_user(id);

        if (user.id == 0) {
            res.status(404).json({{"error", "User not found"}});  // 見つからない
            return;
        }

        res.json(user);
    } catch (const std::exception& e) {
        res.status(400).json({{"error", "Invalid user ID"}});     // ID が不正
    }
});
```

### ヘッダーの名前の大文字小文字 {#header-case}

ヘッダーの名前は**書かれたとおりの大文字小文字**で保たれます。`request::headers` はクライアントが送ったとおりの名前を持ち `response::header` はハンドラーが渡したとおりの大文字小文字で書き出します。

一方、検索は大文字小文字を**区別しません**。`find`・`contains`・`first_value`・`values`・`count`・`contains_token`・`set`・`erase` はどの大文字小文字でも一致します。`req.headers.find("content-type")` はクライアントが `Content-Type` と送ったヘッダーを見つけます。

容器を自分でたどって名前を比べるコードは、同じ扱いをする必要があります。

```cpp
for (const auto& field : req.headers) {
    if (field.name == "content-type") {                // "Content-Type" を見逃す
    }
    if (glz::striequal(field.name, "content-type")) {  // どんな大文字小文字でも一致する
    }
}
```

どちらもコンパイルできるので、前者の間違いは静かに起きます。

### glz::http_headers {#http_headers}

`request::headers` と `response::response_headers` はどちらも `glz::http_headers` です。`{名前, 値}` のヘッダーを**届いた順に**持ち同じ名前を何度も持てます。

読む側の呼び出しは次の 8 つです。`contains(name)` はその名前のヘッダーがあるか。`count(name)` は何個あるか。`first_value(name)` は最初の値の `std::optional<std::string_view>`。`values(name)` は全部の値の範囲。`fields(name)` は一致する全部の `http_header`（名前つき）の範囲。`contains_token(name, token)` はコンマ区切りの値のどれかが `token` かどうか。`find(name)` は最初の一致の反復子（なければ `end()`）。`names()` と `values()` は全ヘッダーの範囲です。

書く側の呼び出しは 5 つです。`add(name, value)` は同じ名前があっても**必ず追加**します。`set(name, value)` はその名前がちょうど 1 つになるようにします。`erase(name)` はその名前のヘッダーを全部消します（戻り値は `void`）。`append(other)` はほかの容器のヘッダーを名前の統合なしに追加します。`clear()` は全部を消します。

`set` は「最初の一致の上書き」ではありません。最初の一致を置き換え**ほかの一致を全部消します**。

```cpp
headers.add("Set-Cookie", "session=abc");
headers.add("Set-Cookie", "theme=dark");
headers.set("Set-Cookie", "session=xyz"); // 前の 2 つの Cookie が両方消える
```

`Content-Type` のように 1 つだけ持つヘッダーには、これが望ましい動作です。`Set-Cookie` のように繰り返せるヘッダーには逆で、`add` が正しい呼び出しです。`set` は渡された名前の大文字小文字を採用するので `set("content-type", v)` は、クライアントが `Content-Type` と送ったヘッダーを小文字で書き出させます。

`first_value`・`values`・`fields`・`names` は容器の中を**借りて**返します。容器へ追加・`set`・`erase`・破棄をする前に `std::string` へコピーします。

#### std::unordered_map からの移行 {#headers-migration}

`request::headers` と `response::response_headers` は以前は `std::unordered_map<std::string, std::string>` でした。`http_headers` は届いた順に持ち名前の繰り返しを許すので、「1 つの名前に 1 つの値」を前提にしたマップの操作はなくなりました。書き換えは次のとおりです（名前は大文字小文字を区別しません）。

- `headers["Accept"]`（読み出し）は `headers.first_value("Accept").value_or("")` へ。
- `headers.at("Accept")` は `headers.first_value("Accept").value()` へ。
- 応答への `headers["Accept"] = v` は `res.header("Accept", v)` へ。
- 存在の確認の `headers.count("Accept")` は `headers.contains("Accept")` へ。個数としての `count` は同じ呼び出しで、繰り返しも数えるようになりました。
- `it->first` と `it->second` は `it->name` と `it->value` へ。
- `headers.erase("Accept")` は同じ呼び出しで一致を全部消し、`void` を返します。

`at()` の代わりには `.value()` を使い `operator*` は使いません。`at()` はキーがないと `std::out_of_range` を投げました。`.value()` は `std::bad_optional_access` を投げます。ヘッダーがないときの `operator*` は**未定義動作**です。

繰り返されるヘッダーの全部の値は次のように読みます。

```cpp
for (std::string_view cookie : req.headers.values("Cookie")) {
    // ...
}
```

コンマ区切りの 1 つの要素だけを調べたいなら値全体の部分一致ではなく `contains_token` を使います。

```cpp
if (req.headers.contains_token("Connection", "upgrade")) {  // "keep-alive, Upgrade" にも一致する
}
```

応答では `header()` が同じ名前を置き換え `add_header()` が追加します。`Set-Cookie` のような繰り返せるヘッダーには `add_header` です。

```cpp
res.add_header("Set-Cookie", "session=abc; Path=/; HttpOnly")
   .add_header("Set-Cookie", "theme=dark; Path=/");
```

`Content-Length` と `Transfer-Encoding` だけは `add_header` でも**置き換え**になります。食い違う 2 つ目を足すと本体の長さが決まらなくなるからです（RFC 9112 §6.3）。この防御は `header()` と `add_header()` の中にあるので、`response_headers` の容器へ直接 `.add()` すると、それをすり抜けて矛盾する 2 つのヘッダーが通信に出る場合があります。

### クライアントの要求の本体の長さ {#body-framing}

`http_client` は自分が送る要求の本体の区切り（framing）を自分で決めます。送る本体の長さに合う `Content-Length` を書き呼び出し側のヘッダーにある `Content-Length` と `Transfer-Encoding` は捨てます。矛盾するしかないからです（RFC 9112 §6.3）。内容を伴うメソッド（`POST`・`PUT`・`PATCH`）の要求は、本体が空でも必ず `Content-Length`（空なら `0`）を持ちます。

クライアントは**応答**の本体の長さが 1 つに決まらないときも拒否します。`Content-Length` が食い違うまたは値が 10 進数だけでないとき推測せずに `glz::http_client_error::unframed_response` で失敗させます。同じ長さの繰り返しは受け付けます。チャンク形式の応答は例外です。`Transfer-Encoding` が `Content-Length` に優先する（RFC 9112 §6.3）ので、本体はチャンクの大きさから決まり並んだ `Content-Length` は、拒否されるはずの値でも読まれません。

### 本体のない応答 {#no-body}

`HEAD` への応答と `1xx`・`204`・`304` の応答はヘッダーのあとの空行で終わります（RFC 9112 6.3）。ハンドラーが本体を設定していても、サーバーは本体を送りません。受け取る側がこれらの応答から本体を読むことはなく送れば、keep-alive の接続で次の応答の先頭と取り違えられるからです。

- `HEAD`: `Content-Length` はハンドラーが作った本体から作られます。`GET` が返すはずの長さです。`HEAD` に専用の経路がなければ `GET` の経路が動き（RFC 9110 9.3.2）、`req.method` は `HEAD` になります。`GET` の経路を登録するだけで `HEAD` にも答えられます。
- `1xx`・`204`: `Content-Length` は送りません。ハンドラーが設定したものも送りません（RFC 9110 8.6）。
- `304`: `Content-Length` は作りません。ハンドラーが設定したものは残ります。`304` が代わりになる `200` の長さをハンドラーが知っているかもしれないからです。

```cpp
server.get("/report", [](const glz::request&, glz::response& res) { res.json(build_report()); });
// HEAD /report も同じハンドラーが動く。ヘッダーだけを同じ Content-Length で返す
// 本体を作らずに答えたいなら、HEAD の経路を別に登録する
```

ストリームの経路も同じ規則です。専用の `HEAD` の経路がなければ、ストリームの `GET` の経路が動きます。`1xx`・`204`・`304` で `start_stream` を呼んだあとまたは `HEAD` の要求では、`send` は何も書かず `close` は終端のチャンクなしで応答を閉じます。ストリームの接続の送信コールバックには `std::errc::operation_not_permitted` が渡されるので、`streaming_utils::send_periodic_data` のような送信のループはすぐストリームを閉じます。`Transfer-Encoding: chunked` が作られるのは `HEAD` のときだけで、`GET` なら使う区切りを示します。`1xx` と `204` はハンドラーが `start_stream` に渡した `Content-Length` や `Transfer-Encoding` を捨てます。

## ミドルウェア {#middleware}

### use で足す {#middleware-use}

`use()` で足したミドルウェアは経路のハンドラーの**前に**、登録順に全部走ります。ログ・認証・CORS などの共通処理を書く場所です。

```cpp
// ログ
server.use([](const glz::request& req, glz::response& res) {
    std::cout << glz::to_string(req.method) << " " << req.target << std::endl;   // メソッドと URL
});

// 認証
server.use([](const glz::request& req, glz::response& res) {
    // ヘッダー名は大文字小文字を区別しない（RFC 7230）
    if (!req.headers.contains("authorization")) {
        res.status(401).json({{"error", "Authorization required"}});             // 認証がない
        return;
    }
    // トークンを検査する...
});

// CORS（組み込み）
server.enable_cors();
```

ミドルウェアは 400 以上の状態を設定して要求を**拒否**します。拒否されても残りのミドルウェアは全部動きます。そのため CORS のヘッダーなどは拒否の応答にも付きます。ただし、経路のハンドラーと `wrap` のミドルウェアは飛ばされ拒否の応答は、ミドルウェアが残したままの形で送られます。

ストリームと WebSocket の経路もハンドラーが接続を引き取る前に、要求フックとミドルウェアを通ります。同じミドルウェアで守れます。拒否された要求はミドルウェアの応答を受け取ります（応答フックもそれを見ます）。拒否された WebSocket のアップグレードは、接続も閉じます。`101` 以外の応答を受けたクライアントは、接続を失敗として扱う決まりです（RFC 6455 4.1）。受け入れられたストリームはミドルウェアが設定したヘッダーを自分のヘッダーと一緒に送ります。ハンドラーが `start_stream` に渡した同名のヘッダーは、ミドルウェアのものを置き換えます。受け入れられたアップグレードの `101` は、ミドルウェアのヘッダーを持ちません。`wrap` と応答フックが動くのはサーバー自身が送る応答だけで、ストリームと WebSocket の接続には動きません。

### 自作のミドルウェア {#middleware-custom}

IP ごとに数える単純なレート制限の例です。

```cpp
auto rate_limiter = [](const glz::request& req, glz::response& res) {
    static std::unordered_map<std::string, int> request_counts;   // IP ごとの回数（複数スレッドでは鍵が要る）

    auto& count = request_counts[req.remote_ip];
    if (++count > 100) {                                          // IP ごとに 100 回まで
        res.status(429).json({{"error", "Rate limit exceeded"}});
        return;
    }
};

server.use(rate_limiter);
```

この例の表は鍵も期限もありません。複数のスレッドで動かすサーバーでは `std::mutex` で守り一定時間で数をリセットする必要があります（これは公式の例への筆者の補足です。公式の `advanced-networking.md` には鍵と時間窓つきの `RateLimiter` クラスの例があります）。

### wrap で前後を包む {#middleware-wrap}

`wrap()` はハンドラーの**前後**で処理を動かせます。計測・例外の処理・応答の加工に向きます。

```cpp
server.wrap([](const glz::request& req, glz::response& res, const auto& next) {
    auto start = std::chrono::steady_clock::now();   // 前の処理

    next();                                          // 次のミドルウェアかハンドラーを動かす

    auto duration = std::chrono::steady_clock::now() - start;     // あとの処理
    std::cout << req.target << " completed in "
              << std::chrono::duration_cast<std::chrono::milliseconds>(duration).count()
              << "ms\n";
});
```

#### 安全の条件：next() は同期で呼ぶ {#wrap-safety}

**`next()` は同期的に呼ばなければなりません。** `next` はコピーも移動もできない型にしてあります。保存して非同期に呼び出す事故（ぶら下がった参照）をコンパイルの時点で防ぐためです。

```cpp
server.wrap([](const glz::request& req, glz::response& res, const auto& next) {
    // 前の処理
    next();   // 同期で呼ぶ
    // あとの処理
});

// 次の書き方はコンパイルエラーになる（next がコピーできない）
// std::thread([next]() { next(); }).detach();
```

非同期の処理が要るときは `next()` の**前**か**後**に終わらせます。

```cpp
server.wrap([](const glz::request& req, glz::response& res, const auto& next) {
    auto data = fetch_data_async().get();   // ハンドラーの前に、非同期の処理を済ませる

    next();                                 // ハンドラーは同期で動く

    // 後の「撃ちっぱなし」の非同期処理。コピーした値だけを使う
    std::async([status = res.status_code]() {
        log_to_remote(status);
    });
});
```

#### 使いどころ {#wrap-uses}

計測では要求の数・応答の数・応答時間をアトミックな変数で集計できます。

```cpp
struct Metrics {
    std::atomic<uint64_t> total_requests{0};
    std::atomic<uint64_t> total_responses{0};
    std::atomic<double> response_time_sum{0.0};
};

Metrics metrics;

server.wrap([&metrics](const glz::request&, glz::response& res, const auto& next) {
    metrics.total_requests++;
    auto start = std::chrono::steady_clock::now();
    next();
    auto duration = std::chrono::duration<double>(std::chrono::steady_clock::now() - start).count();
    metrics.response_time_sum += duration;
    metrics.total_responses++;
});
```

例外の処理では `next()` を `try` で包みハンドラーが投げた例外を 500 の応答にします。

```cpp
server.wrap([](const glz::request&, glz::response& res, const auto& next) {
    try {
        next();
    } catch (const std::exception& e) {
        res.status(500).json({{"error", "Internal server error"}});   // 内部の詳細は返さない
        log_error(e.what());                                          // 詳細はログへ
    }
});
```

応答の加工ではハンドラーが終わった**あと**にセキュリティのヘッダーを付けられます。

```cpp
server.wrap([](const glz::request&, glz::response& res, const auto& next) {
    next();
    res.header("X-Content-Type-Options", "nosniff");      // ブラウザーに型の推測をさせない
    res.header("X-Frame-Options", "DENY");                // iframe への埋め込みを禁止
    res.header("X-XSS-Protection", "1; mode=block");
});
```

ログに状態コードや所要時間といった、ハンドラーのあとにしか分からない情報を入れたいときも `wrap` です。

```cpp
server.wrap([](const glz::request& req, glz::response& res, const auto& next) {
    auto start = std::chrono::steady_clock::now();
    next();
    auto duration = std::chrono::steady_clock::now() - start;
    log_request(req.method, req.target, res.status_code, duration);   // 状態コードもここで分かる
});
```

#### 実行の順序 {#wrap-order}

複数の `wrap` は登録順に外側から内側へ入り戻りは逆順です。

```cpp
server.wrap([](const glz::request&, glz::response&, const auto& next) {
    std::cout << "Middleware 1 before\n";
    next();
    std::cout << "Middleware 1 after\n";
});

server.wrap([](const glz::request&, glz::response&, const auto& next) {
    std::cout << "Middleware 2 before\n";
    next();
    std::cout << "Middleware 2 after\n";
});

// 出力の順序
// Middleware 1 before
// Middleware 2 before
// （ハンドラーが動く）
// Middleware 2 after
// Middleware 1 after
```

`use()` のミドルウェアも登録順です（ログ → 認証 → レート制限 → ハンドラー）。

## ルーター {#router}

`glz::http_server` の内部にある経路探索が `glz::http_router` です。単独でも作れてサーバーへ `mount` できます。

ルーターは**基数木**（radix tree）で経路を探します。静的な経路・`:param` の経路・`*param` のワイルドカード・パラメーターの制約・ミドルウェアを持ちます。パラメーターのない経路は別の表で O(1) に引きパラメーターつきの経路は木で O(log n) に探します。

### メソッド {#router-methods}

```cpp
glz::http_router router;

router.get("/users", get_users);            // GET
router.post("/users", create_user);         // POST
router.put("/users/:id", update_user);      // PUT
router.del("/users/:id", delete_user);      // DELETE
router.patch("/users/:id", patch_user);     // PATCH

router.route(glz::http_method::HEAD, "/users", head_users);          // 汎用の登録
router.route(glz::http_method::OPTIONS, "/users", options_users);
```

### 経路の優先順位 {#router-priority}

1 つの木の中では静的な経路、パラメーター、ワイルドカードの順に探します。

```cpp
router.get("/users/admin", admin_handler);        // 1. 静的（完全一致）
router.get("/users/:id", user_handler);           // 2. パラメーター
router.get("/users/*action", user_action);        // 3. ワイルドカード

// "/users/admin"        → admin_handler
// "/users/123"          → user_handler
// "/users/edit/profile" → user_action
```

通常・ストリーム・WebSocket の 3 種類の経路をまたぐとサーバーは要求ごとに次の順で探します。1 つめは WebSocket です。`Upgrade: websocket` の要求ならまず WebSocket の経路の表を見ます。2 つめはストリームで一致すれば接続を引き取って（keep-alive のループなしで）ストリームのハンドラーを動かします。3 つめが通常の経路です。同じパスとメソッドでストリームと通常の経路を両方登録しないでください。ストリームが必ず勝ちます。

### 同じ位置で名前が違うパラメーター {#router-conflict}

ルーターは経路の衝突を見つけて防ぎます。

```cpp
router.get("/users/:id", user_handler);
router.get("/users/:user_id", another_handler);   // 例外：同じ位置でパラメーターの名前が違う
// std::runtime_error("Route conflict: different parameter names at same position")
```

### ストリームの経路 {#router-streaming}

ストリームのハンドラーは通常のハンドラーと並べて登録できます。通常の経路と同じ基数木を使うので、`:param` と `*wildcard` が同じように動き取り出した値はハンドラーが動く前に `request.params` へ入ります。

```cpp
glz::http_router router;

// パス・パラメーターつきの GET のストリーム
router.stream_get("/items/:id/events",
    [](glz::request& req, glz::streaming_response& res) {
        const auto id = req.params.at("id");
        res.start_stream(200, {{"Content-Type", "text/event-stream"}});   // ストリームを始める
        res.send("data: streaming events for item " + id + "\n\n");      // 1 つ送る
        res.close();                                                       // 終わり
    });

// POST のストリーム
router.stream_post("/upload/:bucket",
    [](glz::request& req, glz::streaming_response& res) { /* ... */ });

// 汎用の形
router.stream(glz::http_method::PUT, "/jobs/:id", job_handler);
```

サーバーへはほかのルーターと同じように mount します。

```cpp
glz::http_server server;
server.mount("/api", router);   // ストリームの経路は /api/items/:id/events などで届く
```

ストリームのハンドラーは接続を引き取り（keep-alive のループにしない）、`streaming_response` を通してチャンク形式の応答を書きます。ストリームが終わるとサーバーが接続を閉じるので、ハンドラーが自分のヘッダーを設定しなければ、応答には `Connection: close` が付きます。空の `send` は何も書きません。長さ 0 のチャンクは本体の終わりを意味するからです。

挙動が変わった点があります（公式の注記）。以前はストリームの経路が完全一致の探索だったため、`/items/:id` をストリームの経路として登録しても事実上死んでいて、`/items/42` への要求は通常のルーターへ回りました。ストリームと WebSocket が同じ探索を共有するようになってから、ストリームの経路が先に一致します。ストリームの `/items/:id` は静的な通常の `/items/42` が拾うはずだった要求を横取りします。同じパスに両方の種類を登録していたコードは、この順序に気をつけます。

#### Server-Sent Events {#sse}

`as_event_stream()` は `text/event-stream` の応答を始め `send_event(event_type, data, id)` が 1 つのイベントを書きます。

```cpp
router.stream_get("/rooms/:room/events",
    [](glz::request& req, glz::streaming_response& res) {
        res.as_event_stream();                                       // イベントストリームを始める
        res.send_event("chat", "first line\nsecond line", "42");     // 種類・データ・id
        res.close();
    });
```

イベントストリームは行の区切りで枠が決まります。1 つの改行が 1 つの欄を終え空行がイベントを確定させます。`send_event` は引数の中の改行が枠の区切りとして読まれないようにするので、要求から取った文字列をそのまま中継できます。`data` は 1 行ごとに 1 つの `data:` 欄として書かれ受け取る側は行を `\n` で連結して受け取ります。`\r\n` や単独の `\r` は `\n` になります。`event_type` と `id` は 1 行でなければなりません。`\r` か `\n` を含むイベントは**書き出されず**、`res.stream->send_event` に渡した送信コールバックが `std::errc::invalid_argument` を受け取ります。

### WebSocket の経路 {#router-websocket}

WebSocket のハンドラーもルーターに登録でき `:param` つきのパスが使えます。HTTP サーバーがアップグレードの握手を見つけて、一致する `websocket_server` へ回し `request.params` をパスから埋めます。

```cpp
glz::http_router router;
auto chat = std::make_shared<glz::websocket_server>();
// ... chat を設定する（on_open・on_message・on_close・on_error）...

router.websocket("/rooms/:room/ws", chat);        // パス・パラメーターつきの WebSocket の経路

glz::http_server server;
server.mount("/api", router);
// ws://host/api/rooms/lobby/ws に接続したクライアントでは、
// on_open の request.params["room"] == "lobby" になる
```

WebSocket のアップグレードは、定義上 HTTP の `GET` なので、ルーターは内部で `GET` として保存します。登録のときにメソッドは指定しません。WebSocket のサーバーの側の使い方は [Glaze：WebSocket](glaze-websocket.md) にあります。

### 経路の組織化 {#router-groups}

経路は関数ごとに分けて登録できます。

```cpp
void setup_api_v1(glz::http_router& router) {
    router.get("/api/v1/users", get_users_v1);
    router.post("/api/v1/users", create_user_v1);
    router.get("/api/v1/users/:id", get_user_v1);
}

void setup_api_v2(glz::http_router& router) {
    router.get("/api/v2/users", get_users_v2);
    router.post("/api/v2/users", create_user_v2);
    router.get("/api/v2/users/:id", get_user_v2);
}

glz::http_router router;
setup_api_v1(router);
setup_api_v2(router);
```

あるいはルーターごとに作って、接頭辞つきで mount します。

```cpp
glz::http_router api_router;
api_router.get("/users", get_users);
api_router.post("/users", create_user);

glz::http_router admin_router;
admin_router.get("/dashboard", admin_dashboard);
admin_router.get("/settings", admin_settings);

glz::http_server server;
server.mount("/api", api_router);       // GET /api/users、POST /api/users
server.mount("/admin", admin_router);   // GET /admin/dashboard、GET /admin/settings
```

`mount()` は通常・ストリーム（`stream_get`・`stream_post`・`stream`）・WebSocket（`websocket`）の 3 種類の経路をすべて引き継ぎます。それぞれ接頭辞をつけ直してサーバーのルートのルーターへ足されます。

### 経路の中のミドルウェア {#router-middleware}

ルーターにも `use()` がありサーバーと同じ書き方で、全体のミドルウェアを足せます。特定のパスだけに効かせたいときはミドルウェアの中でパスを調べます。

```cpp
router.use([](const glz::request& req, glz::response& res) {
    if (req.target.starts_with("/admin/")) {         // /admin/ の下だけ
        if (!is_admin_user(req)) {
            res.status(403).json({{"error", "Admin access required"}});
            return;
        }
    }
});
```

実行順は登録順です。ログ → 認証 → レート制限 → 経路のハンドラーの順になります。

### 非同期のハンドラー {#router-async}

ハンドラーが `std::future<void>` を返す形があります。`get_async` とメソッドを指定する `route_async` です。

```cpp
router.get_async("/slow-data", [](const glz::request& req, glz::response& res) -> std::future<void> {
    return std::async([&req, &res]() {                    // 別スレッドで動かす
        std::this_thread::sleep_for(std::chrono::seconds(2));   // 遅い処理の代わり
        auto data = fetch_slow_data();
        res.json(data);
    });
});

router.route_async(glz::http_method::POST, "/async-upload",
    [](const glz::request& req, glz::response& res) -> std::future<void> {
        return std::async([&]() {
            process_large_upload(req.body);
            res.status(204);   // 内容なし
        });
    });
```

### デバッグ {#router-debug}

`print_tree()` で木の構造を出力できます。`match()` でメソッドとパスから一致を試せます。

```cpp
router.print_tree();   // 例：Node[api, endpoint=false, ...] のような木が出る

auto [handler, params] = router.match(glz::http_method::GET, "/api/v1/users");

if (handler) {
    std::cout << "Route matched!" << std::endl;
    for (const auto& [key, value] : params) {
        std::cout << key << " = " << value << std::endl;     // 取り出したパラメーター
    }
} else {
    std::cout << "No route matched" << std::endl;
}
```

### 速さと経路の置き方 {#router-perf}

アクセスの多い経路を先にワイルドカードは最後にという書き方が公式の例にあります。ただし公式の説明にはパラメーターのない経路は自動で直接の表（O(1)）に入り、パラメーターつきは木（O(log n)）で探すとあります。

### ハンドラーの例外と検証 {#router-errors}

ハンドラーが投げうる例外は自分で捕まえて応答にします。

```cpp
router.get("/api/data", [](const glz::request& req, glz::response& res) {
    try {
        auto data = get_data_that_might_throw();
        res.json(data);
    } catch (const database_error& e) {
        res.status(503).json({{"error", "Database unavailable"}});    // 依存先の障害
    } catch (const validation_error& e) {
        res.status(400).json({{"error", e.what()}});                  // 入力の不正
    } catch (const std::exception& e) {
        res.status(500).json({{"error", "Internal server error"}});   // それ以外
    }
});
```

URL から来るパラメーターは必ず検証します。

```cpp
router.get("/users/:id", [](const glz::request& req, glz::response& res) {
    auto id_str = req.params.at("id");

    try {
        int id = std::stoi(id_str);
        if (id <= 0) {
            res.status(400).json({{"error", "User ID must be positive"}});
            return;
        }
        res.json(get_user(id));
    } catch (const std::invalid_argument&) {
        res.status(400).json({{"error", "Invalid user ID format"}});   // 数字でない
    }
});
```

資源の名前を中心にした経路の付け方は、`GET /users`（一覧）、`POST /users`（作成）、`GET /users/:id`（取得）、`PUT /users/:id`（更新）、`DELETE /users/:id`（削除）、`GET /users/:id/posts`（入れ子の資源）の形です。

## 静的ファイルと基本の経路の例 {#static}

ワイルドカードでファイルを返す例です。

```cpp
server.get("/static/*path", [](const glz::request& req, glz::response& res) {
    std::string file_path = "public/" + req.params.at("path");   // ワイルドカードの中身を足す

    std::ifstream file(file_path);
    if (!file.is_open()) {
        res.status(404).body("File not found");
        return;
    }

    std::string content((std::istreambuf_iterator<char>(file)),
                        std::istreambuf_iterator<char>());

    // 拡張子から種類を決める
    if (file_path.ends_with(".html")) {
        res.content_type("text/html");
    } else if (file_path.ends_with(".css")) {
        res.content_type("text/css");
    } else if (file_path.ends_with(".js")) {
        res.content_type("application/javascript");
    }

    res.body(content);
});
```

この例はワイルドカードの検査（`..` や先頭の `/` の拒否）に頼っています。ファイルを返す経路はその規則に加えて、使える文字を絞る制約（前の `safe_path`）も付けると、より安全です（筆者の補足です）。

## サーバーの起動と停止 {#lifecycle}

### 起動と停止 {#lifecycle-start}

`bind` のあと `with_signals()` を呼び `start()` で受付を始め `wait_for_signal()` で待ちます。

```cpp
int main() {
    glz::http_server server;

    server.get("/api/hello", [](const glz::request&, glz::response& res) {
        res.json({{"message", "Hello, World!"}});
    });

    server.bind(8080)
          .with_signals();       // シグナルの処理を有効にする

    server.start();              // 待たずに戻る
    server.wait_for_signal();    // 停止の合図があるまで待つ

    return 0;
}
```

大きなアプリへ組み込むときはクラスで包みます。

```cpp
class APIServer {
    glz::http_server server_;

public:
    bool start(uint16_t port) {
        try {
            configure_routes();
            server_.bind(port).with_signals();
            server_.start();                       // 待たない
            return true;
        } catch (const std::exception& e) {
            std::cerr << "Failed to start server: " << e.what() << std::endl;
            return false;
        }
    }

    void wait_for_shutdown() { server_.wait_for_signal(); }
    void stop() { server_.stop(); }

private:
    void configure_routes() {
        server_.get("/health", [](const glz::request&, glz::response& res) {
            res.json({{"status", "healthy"}});
        });
    }
};
```

### 穏やかな停止（graceful shutdown） {#lifecycle-stop}

組み込みのシグナル処理（`with_signals()`）が推奨です。SIGINT と SIGTERM を扱い `wait_for_signal()` が止まるまで待ちます。

```cpp
int main() {
    glz::http_server server;
    setup_routes(server);

    server.bind(8080).with_signals();

    std::cout << "Server running on http://localhost:8080" << std::endl;
    std::cout << "Press Ctrl+C to gracefully shut down the server" << std::endl;

    server.start();
    server.wait_for_signal();     // 止まるまで待つ

    std::cout << "Server shut down successfully" << std::endl;
    return 0;
}
```

もっと細かく制御したいときは自前のシグナルのハンドラーも書けます。

```cpp
#include <csignal>

std::atomic<bool> running{true};
glz::http_server server;

void signal_handler(int signal) {
    std::cout << "Received signal " << signal << ", shutting down..." << std::endl;
    running = false;
    server.stop();
}

int main() {
    std::signal(SIGINT, signal_handler);      // Ctrl+C
    std::signal(SIGTERM, signal_handler);     // 停止の要求

    setup_routes(server);
    server.bind(8080);

    std::future<void> server_future = std::async(std::launch::async, [&]() {
        server.start();                       // 別スレッドで動かす
    });

    while (running) {                         // 合図が来るまで回る
        std::this_thread::sleep_for(std::chrono::milliseconds(100));
    }

    server_future.wait();
    return 0;
}
```

シグナルのハンドラーの中で多くの関数は呼んではいけません（`std::cout` や `server.stop()` を含む）。上は公式の例の写しです。本番の処理ではハンドラーでは `atomic` の変数を立てるだけにして、停止はメインの側で呼ぶのが安全です（筆者の補足です）。

### 本番の設定 {#production}

スレッドの数は CPU のコア数が目安です。エラーは標準エラーではなくログのファイルやサービスへ出します。

```cpp
server.bind("0.0.0.0", 8080);

int num_threads = std::thread::hardware_concurrency();    // CPU のコア数
server.start(num_threads);

server.on_error([](std::error_code ec, std::source_location loc) {
    if (should_log_error(ec)) {                           // 自分で決めたログの方針
        log_error(ec, loc);
    }
});
```

#### 接続の管理（keep-alive） {#keep-alive}

サーバーは HTTP/1.1 の永続的な接続（keep-alive）に対応します。接続を使い回して速くなります。既定は有効で待機の期限は 60 秒です。

```cpp
// 設定をまとめて渡す
server.connection_settings({
    .keep_alive = true,                 // 永続的な接続を有効にする（既定 true）
    .keep_alive_timeout = 30,           // 待機の期限（秒。既定 60）
    .max_requests_per_connection = 100  // 1 本の接続で受ける要求の上限（既定 0 = 無制限）
});

// 1 つずつ設定する
server.keep_alive(true)
      .keep_alive_timeout(30)
      .max_requests_per_connection(100);
```

特定のクライアントで問題が出るときは、無効にできます。無効にするとサーバーはすべての応答に `Connection: close` を付け 1 往復ごとに接続を閉じます。

```cpp
server.keep_alive(false);
// または
server.connection_settings({ .keep_alive = false });
```

挙動は次のとおりです。HTTP/1.1 のクライアントは keep-alive が既定で有効です。HTTP/1.0 のクライアントは `Connection: keep-alive` を送らない限り無効です。クライアントが `Connection: close` を送れば、サーバーはそれに従います。待機の期限は**最初の要求でも keep-alive の次の要求でも**、ヘッダーが期限までに届かないと接続を閉じます。要求の行とヘッダーが `max_request_header_size`（既定 64 KB）を超えると、`431` で拒否して接続を閉じます。要求数の上限（設定時）に達した接続も閉じます。keep-alive が有効ならサーバーは常に `Connection`（`keep-alive` か `close`）ヘッダーと、期限を知らせる `Keep-Alive` ヘッダーを送ります。

#### ヘルスチェック {#health}

```cpp
server.get("/health", [](const glz::request&, glz::response& res) {
    bool healthy = check_database() && check_external_apis();    // 依存先を確かめる

    if (healthy) {
        res.json({{"status", "healthy"}, {"timestamp", get_timestamp()}, {"version", VERSION}});
    } else {
        res.status(503).json({{"status", "unhealthy"}, {"timestamp", get_timestamp()}});
    }
});

// Kubernetes の readiness 用
server.get("/ready", [](const glz::request&, glz::response& res) {
    if (is_ready_to_serve()) {
        res.json({{"status", "ready"}});
    } else {
        res.status(503).json({{"status", "not ready"}});
    }
});
```

## 本体の大きさの上限 {#limits}

HTTP のサーバーとクライアントには、本体の大きさの上限を設定できます。大きすぎるまたは悪意のある本体で、メモリを使い切られるのを防ぎます。本体の上限はサーバーもクライアントも既定が **100 MB** です。

### max_request_body_size {#max_request_body_size}

サーバーが受ける要求の本体の上限です。`Content-Length` が上限を超える要求は本体を確保も読み込みもする前に**HTTP 413（Payload Too Large）** で拒否されます。

```cpp
glz::http_server server;
server.max_request_body_size(1 * 1024 * 1024);   // 1 MB に制限する

// connection_config から設定する書き方
server.connection_settings({
   .max_request_body_size = 1 * 1024 * 1024
});
```

`0` は無制限です。既定は `glz::http_default_max_body_size`（100 MB）です。この上限は `Content-Length` つきの要求に効きます。サーバーはチャンク形式の要求（`Transfer-Encoding`）に今は対応していません。

### max_request_header_size {#max_request_header_size}

要求の行とヘッダーの大きさの上限です。ヘッダーの区切りが上限までに現れない要求は、**HTTP 431（Request Header Fields Too Large）** で拒否され、接続も閉じます。ヘッダーを終えない相手が読み込みの領域を際限なく広げることはできません。

```cpp
server.max_request_header_size(16 * 1024);   // 16 KB に制限する

server.connection_settings({
   .max_request_header_size = 16 * 1024
});
```

`0` は無制限です。既定は 64 KB です。

### クライアントの max_response_body_size {#max_response_body_size}

クライアント側の上限は [Glaze：HTTP クライアント](glaze-http-client.md#max_response_body_size)にあります。

ゲームの公開サーバーでは受け取る JSON の大きさが分かっているはずです。100 MB のままにせず必要な大きさへ下げておくのが、防御の第一歩です（筆者の補足です）。

## CORS {#cors}

ブラウザーが別のオリジン（ドメイン）の JavaScript から API を呼ぶには、サーバーが **CORS**（Cross-Origin Resource Sharing）のヘッダーで許可する必要があります。

```cpp
#include "glaze/net/http_server.hpp"

glz::http_server server;

server.enable_cors();    // 既定の設定。すべてのオリジンを許す

server.bind(8080).with_signals();
server.start();
server.wait_for_signal();
```

既定は開発に便利ですがすべてのオリジンとメソッドを許します。本番では許すオリジンを絞ります。

```cpp
std::vector<std::string> allowed_origins = {
    "https://myapp.com",
    "https://api.myapp.com",
    "https://admin.myapp.com"
};

server.enable_cors(allowed_origins, true);   // 2 つめの引数は、認証情報（Cookie など）を許すか
```

細かく設定するなら `glz::cors_config` を使います。

```cpp
glz::cors_config config;
config.allowed_origins = {"https://myapp.com", "https://app.myapp.com"};
config.allowed_origins_validator = [](std::string_view origin) {    // 動的な検査（ワイルドカードのドメインなど）
    return origin.ends_with(".partner.myapp.com");
};
config.allowed_methods = {"GET", "POST", "PUT", "DELETE"};
config.allowed_headers = {"Content-Type", "Authorization", "X-API-Key"};
config.exposed_headers = {"X-Total-Count", "X-Page-Info"};         // JavaScript から読める応答ヘッダー
config.allow_credentials = true;
config.max_age = 3600;                // 事前確認（preflight）を 1 時間キャッシュさせる
config.options_success_status = 200;  // 事前確認の成功を 204 ではなく 200 にする（古いクライアント向け）

server.enable_cors(config);
```

CORS のヘッダーは要求の `Origin` に依存します。そのため、ミドルウェアが扱う応答には必ず `Vary: Origin` が付きます。`allowed_headers` を空にして `Access-Control-Request-Headers` をそのまま返す事前確認には、`Vary: Access-Control-Request-Headers` も付きます。共有キャッシュがあるオリジン向けのヘッダーを別のオリジンへ返さずオリジンごとに 1 つの答えを持てるようになります。ハンドラーが `res.header()` で自分の `Vary` を設定すると、これらは**置き換わります**。残したければ `res.add_header("Vary", ...)` を使います。

ミドルウェアを自分で作るときは `create_cors_middleware` を使い `server.use()` に渡します。

```cpp
auto custom_cors = glz::create_cors_middleware({
    .allowed_origins = {"https://trusted-site.com"},
    .allowed_origins_validator = [](std::string_view origin) {
        return origin.ends_with(".trusted-site.com");
    },
    .allowed_methods = {"GET", "POST"},
    .allowed_headers = {"Content-Type", "Authorization"},
    .allow_credentials = true,
    .max_age = 86400   // 24 時間
});

server.use(custom_cors);
```

CORS の動作を確かめるテスト用の経路の例です。

```cpp
server.get("/test-cors", [](const glz::request& req, glz::response& res) {
    res.json({
        {"message", "CORS test endpoint"},
        {"origin", std::string{req.headers.first_value("Origin").value_or("none")}},   // 届いた Origin
        {"method", glz::to_string(req.method)},
        {"timestamp", std::time(nullptr)}
    });
});
```

### 事前確認（preflight）の自動処理 {#preflight}

`OPTIONS` の要求が自前の `OPTIONS` の経路を持たない経路へ届くとサーバーが自分で答えます。`Allow` ヘッダーを動的に作りほかの応答と同じようにミドルウェア（CORS を含む）と応答フックを動かします。オリジンが拒否されると `403`、ブラウザーが実装されていないメソッドを求めると `405`（診断のためミドルウェアは通ります）、それ以外は CORS のミドルウェアが `Access-Control-Allow-*` ヘッダーを埋めます。サーバーの `404` と `405` の応答にも同じミドルウェアが動くので、ブラウザーはオリジンをまたいで、これらの応答を読めます。

動的なオリジンの許可（`allowed_origins_validator`）と事前確認の成功の状態コード（`options_success_status`）の上書きが、拡張の設定の 2 つです。

## TLS（HTTPS） {#tls}

サーバーはテンプレート引数で TLS の有無を決めます。HTTP だけのアプリには TLS のコードもメモリも**一切**加わりません。`http_server<false>`（または `http_server<>`）が HTTP のサーバー、`http_server<true>`（または `https_server`）が TLS つきです。

### ビルド {#tls-build}

OpenSSL の開発用ライブラリ、CMake 3.31 以上、C++23 のコンパイラーが要ります。CMake で `-Dglaze_ENABLE_SSL=ON` を渡すと OpenSSL を探して結び `GLZ_ENABLE_SSL` を定義して、`http_server` の TLS の機能が有効になります。

### 使い方 {#tls-usage}

```cpp
#include "glaze/net/http_server.hpp"

int main() {
    glz::https_server server;                                   // TLS つきのサーバー

    server.load_certificate("path/to/cert.pem", "path/to/private_key.pem");  // 証明書と秘密鍵

    server.get("/", [](const glz::request& req, glz::response& res) {
        res.body("Hello, HTTPS World!");
    });

    server.bind(8443).start();     // 8443 番で受ける
    return 0;
}
```

HTTPS 専用のメソッドが 4 つあります。`load_certificate(cert_file, key_file)` は証明書と秘密鍵のファイル（PEM）を読みます。`set_ssl_verify_mode(mode)` は相手の検証のモードを設定します。開発では `SSL_VERIFY_NONE`、本番では `SSL_VERIFY_PEER`（クライアント証明書を必須にするなら `SSL_VERIFY_PEER | SSL_VERIFY_FAIL_IF_NO_PEER_CERT`）です。

`configure_ssl_context(func)` はサーバーが包んでいない設定のために `asio::ssl::context` を直接触る入口です。ALPN・暗号スイート・プロトコルの版の範囲・セッションチケット、握手ごとの証明書の選択（`SSL_CTX_set_cert_cb`）などです。サーバーを返すのでつなげて書けます。

```cpp
server.configure_ssl_context([](asio::ssl::context& ctx) {
   SSL_CTX_set_alpn_select_cb(ctx.native_handle(), select_alpn, nullptr);
});
```

**`start()` の前に**呼びます。受け付けた接続はすべてこの context を読みサーバーは鍵を取りません。受付が動いてから変更すると進行中の握手と競合します。`http_server<false>` ではこの呼び出しは実行されません。

`ssl_context_unsafe()` は `asio::ssl::context` への直接の参照で関数の形では足りない場合に使います。「`start()` の前」の規則は同じで名前はサーバーが同期をとらないことへの注意です。TLS つきのサーバーでだけ使えます。

```cpp
SSL_CTX_set_min_proto_version(server.ssl_context_unsafe().native_handle(), TLS1_3_VERSION);
```

### プロトコルの版 {#tls-version}

サーバーの context は `asio::ssl::context::tls_server` で作られます。握手は双方が対応する最も高い版に決まります。クライアントが提示すれば TLS 1.3、そうでなければ TLS 1.2 です。RFC 8996 で廃止されたプロトコル（SSLv2・SSLv3・TLS 1.0・TLS 1.1）は、OpenSSL のビルドの既定に任せず**明示的に無効**にされています。

別の範囲に固定するにはたとえば TLS 1.3 を必須にします。

```cpp
server.configure_ssl_context([](asio::ssl::context& ctx) {
   SSL_CTX_set_min_proto_version(ctx.native_handle(), TLS1_3_VERSION);
});
```

OpenSSL のセキュリティレベルを下げても、TLS 1.0 と 1.1 は戻りません。明示的な context のオプションで無効にされているからです。

### 開発用の証明書 {#tls-cert}

開発と試験には自己署名の証明書を作れます。

```bash
# 秘密鍵を作る
openssl genrsa -out key.pem 2048

# 自己署名の証明書を作る
openssl req -new -x509 -key key.pem -out cert.pem -days 365
```

本番では信頼できる認証局（CA）の証明書を使います。

### HTTP と HTTPS を同時に動かす {#tls-both}

```cpp
#include "glaze/net/http_server.hpp"

int main() {
    glz::http_server<> http_server;                       // 公開用の HTTP
    http_server.get("/", [](const glz::request& req, glz::response& res) {
        res.body("Public HTTP content");
    });

    glz::https_server https_server;                       // 安全な内容の HTTPS
    https_server.load_certificate("cert.pem", "key.pem")
                .get("/secure", [](const glz::request& req, glz::response& res) {
                    res.body("Secure HTTPS content");
                });

    std::thread http_thread([&]() { http_server.bind(8080).start(); });    // それぞれ別のスレッドで
    std::thread https_thread([&]() { https_server.bind(8443).start(); });

    http_thread.join();
    https_thread.join();
    return 0;
}
```

HTTP 側から HTTPS へ誘導するには、`301` と `Location` ヘッダーを返す経路を作ります。

```cpp
http_server.get("/redirect", [](const glz::request& req, glz::response& res) {
    res.status(301).header("Location", "https://localhost:8443" + req.target);
});
```

### TLS の設計の利点と困ったとき {#tls-notes}

設計の利点は 3 つです。HTTP のサーバーには TLS 関連のコードもメモリもなく、SSL のヘッダーと context は `EnableTLS = true` のときだけ取り込まれます。テンプレート引数でコンパイル時に区別するので、HTTP と HTTPS の設定を取り違えられません。既存の HTTP のコードはそのまま動きます。

OpenSSL が CMake で見つからないときは、Ubuntu / Debian なら `sudo apt-get install libssl-dev`、macOS なら `brew install openssl` に続けて `export PKG_CONFIG_PATH="/opt/homebrew/lib/pkgconfig"`、Windows なら `vcpkg install openssl` で入れます。証明書の問題は PEM 形式かファイルのパスと権限が合っているかを確かめます。コンパイルエラーが出るときは `GLZ_ENABLE_SSL` の定義と OpenSSL のリンク、C++23 の指定を確かめます。

## REST の registry {#rest}

クラスを登録すると REST の経路を自動で作る機能です。手でルートを 1 つずつ書く手間と C++ のクラスと API のずれをなくせます。メソッドから適切な HTTP の動詞を選び JSON の変換と入力の検証を自動で行い、入れ子のオブジェクトやコレクションも扱えます。公式は REST の registry は形式に依存せず JSON 以外のバイナリ形式でも使えると書いています。

### 基本 {#rest-basic}

サービスのクラスとその型を用意します。

```cpp
#include "glaze/rpc/registry.hpp"
#include "glaze/net/http_server.hpp"

struct User {
    uint64_t id{};
    std::string name{};
    float weight{};
};

struct UserService {
    std::vector<User> getAllUsers() {
        return users;
    }

    User getUserById(size_t id) const {
        return users.at(id);
    }

    User createUser(const User& user) {
        users.push_back(user);
        return users.back();
    }

private:
    std::vector<User> users{};
};

// 公開するメソッドを、メタデータに並べる
template <>
struct glz::meta<UserService> {
    using T = UserService;
    static constexpr auto value = glz::object(
        &T::getAllUsers,
        &T::getUserById,
        &T::createUser
    );
};
```

サーバーに registry の経路を mount します。

```cpp
int main() {
    glz::http_server server;
    UserService userService;

    glz::registry<glz::opts{}, glz::REST> registry;   // REST 用の registry
    registry.on(userService);                         // 登録すると経路が作られる

    server.mount("/api", registry.endpoints);         // 作られた経路を /api の下へ

    server.bind(8080).with_signals();
    server.start();
    server.wait_for_signal();
}
```

これで `GET /api/getAllUsers` → `getAllUsers()`、`POST /api/getUserById` → `getUserById(size_t)`、`POST /api/createUser` → `createUser(const User&)` の経路が自動で作られます。

`registry.on(service)` には Glaze のリフレクションのメタデータ（`glz::meta<T>` かリフレクションできる集成体）が要ります。サービスのメソッドは `glz::meta<Service>::value = glz::object(...)` に並べたものだけが公開されます。

### メソッドの種類 {#rest-methods}

registry は次の形のメソッドを扱えます。

```cpp
struct BookService {
    // 引数なし → GET の経路
    std::vector<Book> getAllBooks() { return books; }

    // 引数 1 つ → JSON の本体を持つ POST
    Book getBookById(int id) { return find_book(id); }

    // オブジェクトの引数 → オブジェクトを本体に持つ POST
    Book createBook(const Book& book) {
        books.push_back(book);
        return book;
    }

    // 更新 → PUT
    Book updateBook(const BookUpdate& update) {
        auto& book = find_book(update.id);
        book.title = update.title;
        book.author = update.author;
        return book;
    }

    // 戻り値なし → POST で 204 No Content を返す
    void deleteBook(int id) { remove_book(id); }

private:
    std::vector<Book> books;
};
```

メソッドは `glz::meta<BookService>::value = glz::object(...)` に並べて公開します。入出力の型は普通の構造体です（`Book`・`BookUpdate`・`BookSearchRequest` など）。

### HTTP の動詞への対応 {#rest-mapping}

メソッドの名前の付け方と引数の有無で、動詞が決まります。

| メソッドの形 | HTTP の動詞 | 用途 |
| --- | --- | --- |
| `get*()`・`find*()`・`list*()` | GET | 読み出し（引数なし） |
| 引数のあるメソッド | POST | 入力データのある操作 |
| `create*()` | POST | 作成 |
| `update*()` | PUT | 更新 |
| `delete*()` | DELETE | 削除 |

引数のあるメソッドは `getUserStats(const StatsRequest&)` や `searchUsers(const SearchQuery&)` のように名前が `get` で始まっていても POST になります。引数のない `getAllActiveUsers()`・`getServerStatus()`・`getVersion()` は GET になります。

### エラーの扱い {#rest-errors}

メソッドが例外を投げると registry は HTTP のエラーに変換します。`std::invalid_argument` は `400 Bad Request`、`std::runtime_error` は `500 Internal Server Error` です。

```cpp
struct SafeUserService {
    User getUserById(int id) {
        if (id <= 0) {
            throw std::invalid_argument("Invalid user ID");   // → 400
        }

        auto it = users.find(id);
        if (it == users.end()) {
            throw std::runtime_error("User not found");       // → 500
        }

        return it->second;
    }

private:
    std::unordered_map<int, User> users;
};
```

見つからない（`404`）を表したいときも `std::runtime_error` は 500 になります。意図した状態コードを返したいなら手で書いた経路のほうが正確に制御できます（筆者の補足です）。

拒否された書き込み（`400` で答えられた `PUT`）は、登録した値を変えません。仕組みと限界は [Glaze：RPC](glaze-rpc.md#rejected-writes) にあります。

### 複数のサービス {#rest-multi}

1 つの registry に複数のサービスを登録できます。各サービスのメンバーのエンドポイントは、mount した先に登録されルートは最後に登録したサービスを映します。

```cpp
int main() {
    glz::http_server server;

    UserService userService;
    ProductService productService;
    OrderService orderService;

    glz::registry<glz::opts{}, glz::REST> registry;

    registry.on(userService);       // それぞれのサービスに glz::meta が要る
    registry.on(productService);
    registry.on(orderService);

    server.mount("/api", registry.endpoints);   // すべて /api の下で使える

    server.bind(8080).with_signals();
    server.start();
    server.wait_for_signal();
}
```

ルート（`GET /api`）を全サービスを合わせた 1 つの見え方にしたいなら `glz::merge` を使います（`auto merged = glz::merge{userService, productService, orderService}; registry.on(merged);`）。

### 設定と経路の一覧 {#rest-custom}

registry の最初のテンプレート引数が、直列化のオプションです。整形した JSON にするには `glz::opts{.prettify = true}` を渡します。

```cpp
constexpr auto pretty_opts = glz::opts{.prettify = true};
glz::registry<pretty_opts, glz::REST> registry;
```

作られた経路の一覧は `registry.endpoints.normal_routes.routes` から取れるので、API を探せるようにする経路を作れます。

```cpp
server.get("/api", [&registry](const glz::request&, glz::response& res) {
    std::vector<std::string> endpoints;

    for (const auto& [path, methods] : registry.endpoints.normal_routes.routes) {   // 経路と、メソッドごとのハンドラー
        for (const auto& [method, handler] : methods) {
            endpoints.push_back(glz::to_string(method) + " " + path);
        }
    }

    res.json({{"endpoints", endpoints}});
});
```

## 使う側の道具 {#extras}

### 前後のフック風のミドルウェア {#extras-middleware}

公式の `advanced-networking.md` には時間計測とセキュリティヘッダーのミドルウェア例があります。計測は `use()` のミドルウェアで開始時刻をヘッダー（`X-Request-Start`）に入れあとのミドルウェアで差を計算する形です。`use()` は前処理だけなので**あとの処理**が要るならこの方法より `wrap()` のほうが素直です（筆者の補足です）。

セキュリティのヘッダーは `use()` に 1 つのミドルウェアとして入れます。

```cpp
auto security_middleware = [](const glz::request& req, glz::response& res) {
    res.header("X-Content-Type-Options", "nosniff");                                    // 型の推測をさせない
    res.header("X-Frame-Options", "DENY");                                              // フレームへの埋め込みを禁止
    res.header("X-XSS-Protection", "1; mode=block");
    res.header("Strict-Transport-Security", "max-age=31536000; includeSubDomains");     // 常に HTTPS を使わせる（1 年）
    res.header("Content-Security-Policy", "default-src 'self'");                        // 同じ生成元以外の読み込みを禁止
};

server.use(security_middleware);
```

### レート制限（鍵と時間窓つき） {#extras-rate}

公式の例は IP ごとの時刻の列を保ち窓の外の時刻を消してから数えます。鍵で守った形です。

```cpp
class RateLimiter {
    std::unordered_map<std::string, std::vector<std::chrono::steady_clock::time_point>> requests_;
    std::mutex mutex_;                              // 複数のスレッドから呼ばれるので鍵が要る
    const int max_requests_ = 100;                  // 窓の中の上限
    const std::chrono::minutes window_{1};          // 窓は 1 分

public:
    glz::handler create_middleware() {
        return [this](const glz::request& req, glz::response& res) {
            std::lock_guard<std::mutex> lock(mutex_);

            auto now = std::chrono::steady_clock::now();
            auto& client_requests = requests_[req.remote_ip];

            client_requests.erase(                  // 窓の外になった古い記録を消す
                std::remove_if(client_requests.begin(), client_requests.end(),
                    [now, this](const auto& time) {
                        return now - time > window_;
                    }),
                client_requests.end());

            if (client_requests.size() >= max_requests_) {    // 上限を超えたら 429
                res.status(429).json({{"error", "Rate limit exceeded"}});
                return;
            }

            client_requests.push_back(now);                   // 今回の要求を記録
        };
    }
};

RateLimiter rate_limiter;
server.use(rate_limiter.create_middleware());
```

### 構造化したエラーの応答 {#extras-errors}

エラーの応答を 1 つの構造体にそろえると、クライアントが扱いやすくなります。

```cpp
struct ErrorResponse {
    std::string error;       // 種類
    std::string message;     // 人間向けの説明
    int code;                // アプリ固有の番号
    std::string timestamp;
};

auto error_handler = [](const std::exception& e, glz::response& res) {
    ErrorResponse error;
    error.timestamp = get_iso_timestamp();

    if (auto validation_error = dynamic_cast<const ValidationException*>(&e)) {
        error.error = "validation_error";
        error.message = validation_error->what();
        error.code = 1001;
        res.status(400);
    } else if (auto not_found = dynamic_cast<const NotFoundException*>(&e)) {
        error.error = "not_found";
        error.message = not_found->what();
        error.code = 1002;
        res.status(404);
    } else {
        error.error = "internal_error";
        error.message = "An unexpected error occurred";   // 内部の詳細は返さない
        error.code = 1000;
        res.status(500);
    }

    res.json(error);   // 構造体をそのまま JSON にする
};
```

### 重い処理を非同期にする {#extras-async}

重い計算をハンドラーの中で長く続けると、そのスレッドがふさがります。`get_async` で `std::future<void>` を返す形が使えます。公式の例には `std::async` で重い処理を別スレッドへ出して `future.wait()` で待つ書き方もあります（これだと呼び出したスレッドは待つだけです）。

## 例 {#examples}

公式の `http-examples.md` には 5 つの例があります（一部のみ読みました。参考資料を見てください）。

### CRUD の REST サーバー {#example-crud}

ユーザーの作成・取得・更新・削除ができるサーバーです。ここでは、骨組みだけを示します。

```cpp
struct User {
    int id{};
    std::string name{};
    std::string email{};
    std::string created_at{};
};

struct CreateUserRequest {      // 作成の要求の形
    std::string name{};
    std::string email{};
};

struct ErrorResponse {          // エラーの応答の形
    std::string error{};
    std::string message{};
};

class UserAPI {
    std::unordered_map<int, User> users_;
    int next_id_ = 1;

public:
    void setup_routes(glz::http_server& server) {
        // 一覧
        server.get("/api/users", [this](const glz::request& req, glz::response& res) {
            std::vector<User> user_list;
            for (const auto& [id, user] : users_) user_list.push_back(user);
            res.json(user_list);
        });

        // 作成。JSON を構造体へ読み、検査してから作る
        server.post("/api/users", [this](const glz::request& req, glz::response& res) {
            CreateUserRequest create_req;
            auto ec = glz::read_json(create_req, req.body);
            if (ec) {
                res.status(400).json(ErrorResponse{"invalid_json", "Invalid request body"});
                return;
            }
            if (create_req.name.empty() || create_req.email.empty()) {
                res.status(400).json(ErrorResponse{"validation_error", "Name and email are required"});
                return;
            }

            User new_user;
            new_user.id = next_id_++;
            new_user.name = create_req.name;
            new_user.email = create_req.email;
            users_[new_user.id] = new_user;
            res.status(201).json(new_user);       // 作成したので 201
        });

        // 削除。成功は 204、ないものは 404
        server.del("/api/users/:id", [this](const glz::request& req, glz::response& res) {
            try {
                int id = std::stoi(req.params.at("id"));
                auto it = users_.find(id);
                if (it != users_.end()) {
                    users_.erase(it);
                    res.status(204);
                } else {
                    res.status(404).json(ErrorResponse{"not_found", "User not found"});
                }
            } catch (const std::exception&) {
                res.status(400).json(ErrorResponse{"invalid_id", "Invalid user ID"});
            }
        });
        // 取得（GET /api/users/:id）と更新（PUT /api/users/:id）も同じ形で書く
    }
};

int main() {
    glz::http_server server;
    UserAPI user_api;

    server.enable_cors();                 // フロントエンドの開発用
    user_api.setup_routes(server);

    server.get("/health", [](const glz::request&, glz::response& res) {
        res.json({{"status", "healthy"}, {"timestamp", std::time(nullptr)}});
    });

    server.bind(8080).with_signals();
    server.start();
    server.wait_for_signal();
}
```

公式の完全な例は更新と取得の経路・`get_current_timestamp` も含みます。

### registry で作る REST の API {#example-registry}

タスクの管理をクラスのメソッドを書くだけで公開する例です。

```cpp
class TaskService {
    std::vector<Task> tasks_;
    int next_id_ = 1;
public:
    std::vector<Task> getAllTasks() { return tasks_; }                 // GET /api/getAllTasks

    Task getTaskById(int id) {                                         // POST /api/getTaskById  本体: {"id": 123}
        auto it = std::find_if(tasks_.begin(), tasks_.end(),
            [id](const Task& task) { return task.id == id; });
        if (it != tasks_.end()) return *it;
        throw std::runtime_error("Task not found");                    // 例外は HTTP のエラーになる
    }

    Task createTask(const CreateTaskRequest& request) {                // POST /api/createTask
        if (request.title.empty()) throw std::invalid_argument("Task title is required");   // → 400
        Task task;
        task.id = next_id_++;
        task.title = request.title;
        tasks_.push_back(task);
        return task;
    }

    void deleteTask(int id);                                            // POST /api/deleteTask
    std::vector<Task> searchTasks(const TaskSearchRequest& request);    // POST /api/searchTasks
};
```

公式の例は `updateTask` や `searchTasks` の本体も書いています。メタデータに公開するメソッドを並べ `registry.on(service)` と `server.mount("/api", registry.endpoints)` で公開します。

### WebSocket のチャットサーバー {#example-chat}

`std::set<std::shared_ptr<glz::websocket_connection>>` と `std::mutex` で接続を管理し `conn->set_user_data` に名前を持たせ履歴を最新 100 件だけ持つ例が公式にあります。骨組みは [Glaze：WebSocket](glaze-websocket.md#chat) にあります。

### 簡単な認証のサーバー {#example-auth}

ログインでトークンを発行し `use()` のミドルウェアでトークンを検査する例です。公式の例ではトークンを `std::random_device` と `std::mt19937` で作り `active_tokens_` の表に入れています。例ではパスワードを文字列の比較で確かめていますが、公式自身が「本番では適切にハッシュを使う」と書いています。

乱数のトークンは `std::mt19937` では予測される恐れがあります。本番では OS の安全な乱数と期限つきのセッションを使います（筆者の補足です）。

### マイクロサービスの雛形 {#example-microservice}

ヘルスチェック・メトリクス・設定の読み込み（環境変数 `PORT`・`LOG_LEVEL`・`DATABASE_URL`）・registry で作る API を 1 つにした雛形が、公式にあります。計測の結果は `HealthStatus`（状態・版・稼働秒数・依存先の状態・メトリクス）の構造体にまとめ、`/health` へ JSON で返しています。エラー率が 5% を超えるかデータベースか外部 API の確認が失敗すれば `unhealthy` にします。この例の全体は `main` の後半を読めていません。

## よくあるミス

??? failure "プログラムがすぐ終わる"
    **原因**: `start()` は待たずに戻る。`main` がそのまま終わる。
    **対処**: `with_signals()` を付けて、`start()` のあとで `wait_for_signal()` を呼ぶ。

??? failure "ほかの PC からつながらない"
    **原因**: `bind("127.0.0.1", ...)` は自分の PC だけで受ける。
    **対処**: 公開したいなら `0.0.0.0` にする。ただしファイアウォールと上限の設定も見直す。

??? failure "wrap の中で next() を別スレッドから呼びたい"
    **原因**: `next` はコピーも移動もできない。非同期の呼び出しを防ぐため。
    **対処**: 非同期の処理は `next()` の前か後に終わらせ `next()` は同期で呼ぶ。

??? failure "ミドルウェアで拒否したのに、ハンドラーが動いた気がする"
    **原因**: 拒否は 400 以上の状態を設定して行う。状態を入れ忘れると拒否にならない。
    **対処**: `res.status(401)` などを設定する。残りの `use()` のミドルウェアは拒否の後も全部動く。

??? failure "ヘッダーが見つからない"
    **原因**: 容器を自分でたどって `==` で名前を比べた。ヘッダー名は届いたとおりの大文字小文字で保たれる。
    **対処**: `find`・`contains`・`first_value` を使う。自前の比較なら `glz::striequal` を使う。

??? failure "Set-Cookie が 1 つしか残らない"
    **原因**: `set()` は同じ名前の他のヘッダーを全部消す。
    **対処**: 繰り返せるヘッダーには、`add()`（応答なら `add_header()`）を使う。

??? failure "ストリームの経路を足したら、通常の経路が効かなくなった"
    **原因**: 同じパスとメソッドで、ストリームの経路が先に一致する。
    **対処**: 同じパスに両方を登録しない。

??? failure "古い要求の本体で 413 や 431 が返る"
    **原因**: 本体が `max_request_body_size`、ヘッダーが `max_request_header_size` を超えた。
    **対処**: 正当な大きさなら上限を上げる。そうでなければ拒否は正しい動作。

## これだけ覚える

- ASIO が必要。`glaze_setup_asio()` と `glaze::asio` に結ぶのが推奨。TLS は `GLZ_ENABLE_SSL` と OpenSSL。
- `bind(...).with_signals()` → `start()` → `wait_for_signal()`。外部の `io_context` なら `start(0)`。
- 経路は `:param`・`*wildcard`。パラメーターはデコード済みで、`..` や先頭の `/` は一致しない。
- `use()` は全部走る前処理。`wrap()` は前後を包み `next()` は同期で呼ぶ。
- HEAD・1xx・204・304 の応答には本体がない。
- 本体とヘッダーの上限を設定する。公開サーバーでは小さくする。
- クラスを REST にするなら `glz::registry<glz::opts{}, glz::REST>` と `server.mount`。

## 関連ページ

- [Glaze](glaze.md)
- [Glaze：RPC・HTTP・性能](glaze-network.md)
- [Glaze：HTTP クライアント](glaze-http-client.md)
- [Glaze：WebSocket](glaze-websocket.md)
- [Glaze：RPC（REPE・JSON-RPC）](glaze-rpc.md)
- [Glaze：JSON の詳細](glaze-json.md)

## 参考資料

Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>、v9.1.0 の時点）の次の文書を読んで書きました。

- `docs/networking/http-server.md`、`docs/networking/http-router.md`
- `docs/networking/http-rest-support.md`、`docs/networking/rest-registry.md`
- `docs/networking/advanced-networking.md`（CORS・TLS・ミドルウェア・性能の部分）
- `docs/networking/asio-setup.md`、`docs/networking/tls-support.md`、`docs/networking/body-size-limits.md`
- `docs/networking/http-examples.md`（先頭の約 4 割だけ。CRUD の API・registry の API・チャットサーバー・認証サーバー・マイクロサービスの冒頭を読みました。それぞれの後半は読んでいません）

読んでいない範囲（解説していません）: `http-examples.md` の例の後半部分、`glz::http_router` や `glz::streaming_response` の API の全メソッド、OpenAPI の自動生成の使い方（`description` が使われるとあるだけです）。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。「筆者の補足」と書いた段落は公式にない私見です。
