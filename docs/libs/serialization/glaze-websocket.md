---
title: Glaze：WebSocket
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze：WebSocket

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/net/websocket_client.hpp>`
</div>

HTTP は「聞かれたら答える」通信です。チャット・マッチングの通知・対戦の状態の同期のようにサーバーから好きなときにデータを送りたい場面では、クライアントが何度も問い合わせる（ポーリングする）しかなく、遅れと無駄が出ます。

**WebSocket** は最初に HTTP で握手したあと同じ接続のままで双方向にメッセージを送り合える仕組みです。Glaze はサーバー（`glz::websocket_server`。HTTP サーバーの経路に載せる）とクライアント（`glz::websocket_client`）の両方を持っています。メッセージの本体は文字列なので、JSON の構造体と組み合わせるのが定番です。

公式ドキュメントの `networking/websocket-client.md` と `networking/advanced-networking.md` の WebSocket の節を全部読んで書いています。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。ASIO が必要です（[Glaze：HTTP サーバー](glaze-http.md#asio-setup)）。`wss://` には OpenSSL も要ります。

!!! tip "ポイント"
    - サーバーは `std::make_shared<glz::websocket_server>()` を作り `on_open`・`on_message`・`on_close`・`on_error` を設定して、`server.websocket("/ws", ws_server)` で経路に載せる。
    - 握手の前に検査したいなら `on_validate`。認証のトークンの確認に使う。
    - クライアントはハンドラーを設定して `connect(url)` を呼び `run()` で入出力のループを回す。`run()` は閉じるまで戻らない。
    - `send()` と `close()` はスレッド安全。ハンドラーは入出力のスレッドで動く。
    - メッセージの大きさの上限は、クライアントの既定が 16 MB。用途に合わせて小さくする。
    - `on_error` は必ず設定する。接続の失敗もここに届く。

## 全体像 {#overview}

接続の流れを図にします。クライアントが HTTP の `GET` で、アップグレードを求めます。サーバーが `on_validate` で通せば `101 Switching Protocols` を返し、そのあとは同じ接続で双方向にメッセージを送ります。

<svg class="fig flow" viewBox="0 0 720 250" role="img" aria-label="WebSocket の接続の流れ"><defs><marker id="gnF" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">WebSocket：HTTP から切り替わる流れ</text><rect x="50" y="40" width="160" height="30" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="130.0" y="59.0" text-anchor="middle" style="font-size:13px;font-weight:600">クライアント</text><line x1="130" y1="70" x2="130" y2="240" stroke="#94a3b8" stroke-width="1.5" stroke-dasharray="4 4"/><rect x="510" y="40" width="160" height="30" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="590.0" y="59.0" text-anchor="middle" style="font-size:13px;font-weight:600">サーバー（http_server）</text><line x1="590" y1="70" x2="590" y2="240" stroke="#94a3b8" stroke-width="1.5" stroke-dasharray="4 4"/><line x1="130" y1="95" x2="590" y2="95" stroke="currentColor" stroke-width="2" marker-end="url(#gnF)"/><text x="360" y="89" text-anchor="middle" style="font-size:11px">GET /ws  Upgrade: websocket</text><line x1="590" y1="120" x2="130" y2="120" stroke="currentColor" stroke-width="2" stroke-dasharray="5 4" marker-end="url(#gnF)"/><text x="360" y="114" text-anchor="middle" style="font-size:11px">101 Switching Protocols（on_validate が通った場合）</text><line x1="130" y1="150" x2="590" y2="150" stroke="currentColor" stroke-width="2" marker-end="url(#gnF)"/><text x="360" y="144" text-anchor="middle" style="font-size:11px">メッセージ（クライアント側でマスクされる）</text><line x1="590" y1="175" x2="130" y2="175" stroke="currentColor" stroke-width="2" stroke-dasharray="5 4" marker-end="url(#gnF)"/><text x="360" y="169" text-anchor="middle" style="font-size:11px">メッセージ（on_message → send_text）</text><line x1="130" y1="210" x2="590" y2="210" stroke="currentColor" stroke-width="2" marker-end="url(#gnF)"/><text x="360" y="204" text-anchor="middle" style="font-size:11px">close → on_close が両側で呼ばれる</text></svg>

クライアントから送るメッセージはプロトコルの規則（RFC 6455）で**マスク**されます。クライアントの側が自動で行います。サーバーから送るメッセージはマスクされません。

## サーバー {#server}

### 基本の WebSocket サーバー {#server-basic}

```cpp
#include "glaze/net/websocket_connection.hpp"

// WebSocket サーバーを作る
auto ws_server = std::make_shared<glz::websocket_server>();

// 新しい接続
ws_server->on_open([](std::shared_ptr<glz::websocket_connection> conn, const glz::request& req) {
    std::cout << "WebSocket connection opened from " << conn->remote_address() << std::endl;
    conn->send_text("Welcome to the WebSocket server!");     // 接続した相手へ最初のメッセージ
});

// メッセージを受け取った
ws_server->on_message([](std::shared_ptr<glz::websocket_connection> conn, std::string_view message, glz::ws_opcode opcode) {
    if (opcode == glz::ws_opcode::text) {                    // 文字列のメッセージだけ扱う
        std::cout << "Received: " << message << std::endl;
        conn->send_text("Echo: " + std::string(message));    // そのまま返す（エコー）
    }
});

// 接続が閉じた
ws_server->on_close([](std::shared_ptr<glz::websocket_connection> conn) {
    std::cout << "WebSocket connection closed" << std::endl;
});

// エラーが起きた
ws_server->on_error([](std::shared_ptr<glz::websocket_connection> conn, std::error_code ec) {
    std::cerr << "WebSocket error: " << ec.message() << std::endl;
});

// HTTP サーバーの経路に載せる
glz::http_server server;
server.websocket("/ws", ws_server);

server.bind(8080).with_signals();
server.start();
server.wait_for_signal();
```

`on_open` の第 2 引数は握手のときの HTTP の要求（`glz::request`）です。ヘッダーや経路の `:param` の値を読めます。`on_message` の `opcode` は `text`（文字列）か `binary`（バイト列）です。接続は `std::shared_ptr<glz::websocket_connection>` で渡されます。保存してあとから `send_text` で送れます。

WebSocket の経路は `:param` を持てて、`http_router` に登録して mount もできます（例 `router.websocket("/rooms/:room/ws", ws_server)`）。取り出した値は `on_open` の `request.params` から読めます。詳しくは [Glaze：HTTP サーバー](glaze-http.md#router-websocket)にあります。

### チャットルーム {#chat}

接続を集めて全員へ送る形です。接続の集合は複数のスレッドから触られるので、`std::mutex` で守ります。

```cpp
class ChatRoom {
    std::set<std::shared_ptr<glz::websocket_connection>> connections_;   // 参加中の接続
    std::mutex connections_mutex_;                                       // 集合を守る鍵

public:
    void add_connection(std::shared_ptr<glz::websocket_connection> conn) {
        std::lock_guard<std::mutex> lock(connections_mutex_);
        connections_.insert(conn);
    }

    void remove_connection(std::shared_ptr<glz::websocket_connection> conn) {
        std::lock_guard<std::mutex> lock(connections_mutex_);
        connections_.erase(conn);
    }

    void broadcast_message(const std::string& message) {
        std::lock_guard<std::mutex> lock(connections_mutex_);

        auto it = connections_.begin();
        while (it != connections_.end()) {
            auto conn = *it;
            try {
                conn->send_text(message);       // 全員へ送る
                ++it;
            } catch (...) {
                it = connections_.erase(it);    // 壊れた接続は外す
            }
        }
    }
};
```

ルームを WebSocket のハンドラーにつなぎます。

```cpp
ChatRoom chat_room;
auto chat_server = std::make_shared<glz::websocket_server>();

chat_server->on_open([&chat_room](auto conn, const glz::request& req) {
    chat_room.add_connection(conn);
    chat_room.broadcast_message("User joined the chat");     // 入室を全員へ知らせる
});

chat_server->on_message([&chat_room](auto conn, std::string_view message, glz::ws_opcode opcode) {
    if (opcode == glz::ws_opcode::text) {
        chat_room.broadcast_message(std::string(message));   // 受け取った発言を全員へ
    }
});

chat_server->on_close([&chat_room](auto conn) {
    chat_room.remove_connection(conn);
    chat_room.broadcast_message("User left the chat");       // 退室を知らせる
});

server.websocket("/chat", chat_server);
```

公式の `http-examples.md` にはこれを広げた「チャットサーバー」の例があります。`conn->set_user_data(std::make_shared<std::string>(username))` で接続に名前を持たせ `get_user_data()` で取り出し、`ChatMessage`（名前・本文・時刻・種類）を `glz::write_json` で JSON にして送り参加者へ最新 100 件の履歴を送る作りです（例の前半だけ読みました）。

### 認証 {#server-auth}

握手の前に接続を検査するのが `on_validate` です。`false` を返すとアップグレードは拒否されます。トークンの確認に向きます。

```cpp
auto secure_ws = std::make_shared<glz::websocket_server>();

// アップグレードの前に検査する
secure_ws->on_validate([](const glz::request& req) -> bool {
    auto auth_header = req.headers.first_value("Authorization");
    if (!auth_header) {
        return false;                           // トークンがなければ拒否
    }
    return validate_jwt_token(*auth_header);    // 自前のトークンの検査
});

secure_ws->on_open([](auto conn, const glz::request& req) {
    // 検査済みのトークンから、利用者の情報を取り出して接続に持たせる
    auto user_data = extract_user_from_token(*req.headers.first_value("Authorization"));
    conn->set_user_data(std::make_shared<UserData>(user_data));

    conn->send_text("Authenticated successfully");
});

server.websocket("/secure-ws", secure_ws);
```

ミドルウェア（`use()`）も WebSocket の経路で動きます。拒否されたアップグレードはミドルウェアの応答を受け取り接続も閉じられます（[Glaze：HTTP サーバー](glaze-http.md#middleware-use)）。ブラウザーの WebSocket は独自のヘッダーを付けられない場合があります。その場合の認証の方法は公式の文書には書かれておらず解説していません。

## クライアント {#client}

### 最初の例 {#client-basic}

```cpp
#include "glaze/net/websocket_client.hpp"

int main() {
    glz::websocket_client client;

    // 接続が成功したとき
    client.on_open([]() {
        std::cout << "Connected to WebSocket server!" << std::endl;
    });

    // メッセージを受け取ったとき
    client.on_message([](std::string_view message, glz::ws_opcode opcode) {
        if (opcode == glz::ws_opcode::text) {
            std::cout << "Received: " << message << std::endl;
        }
    });

    // 接続が閉じたとき
    client.on_close([](glz::ws_close_code code, std::string_view reason) {
        std::cout << "Connection closed with code: " << static_cast<int>(code);
        if (!reason.empty()) {
            std::cout << ", reason: " << reason;
        }
        std::cout << std::endl;
    });

    // エラーが起きたとき
    client.on_error([](std::error_code ec) {
        std::cerr << "Error: " << ec.message() << std::endl;
    });

    client.connect("ws://localhost:8080/ws");   // 接続を始める

    client.run();                               // 入出力のループを回す。閉じるまで戻らない

    return 0;
}
```

### 特徴 {#client-features}

`ws://`（WebSocket）と `wss://`（安全な WebSocket）の両方に対応します。開く・メッセージ・閉じる・エラーのイベントをコールバックで受け取ります。アップグレードの握手は自動です。クライアントから出るメッセージは RFC 6455 に従って自動でマスクされます。SSL/TLS は組み込みです。メッセージの最大の大きさなどを設定できます。`Authorization` のようなヘッダーを握手に足せます。ASIO の `io_context` をほかの通信と共有できます。

### コンストラクター {#client-ctor}

```cpp
glz::websocket_client client;                                     // 既定の io_context

auto io_ctx = std::make_shared<asio::io_context>();
glz::websocket_client client2(io_ctx);                            // 共有する io_context
```

共有の `io_context` を渡すとほかの ASIO の処理と組み合わせて、実行の仕方を自分で決められます。

### connect {#connect}

WebSocket のサーバーへの接続を始めます。

```cpp
void connect(std::string_view url);
```

URL の形は安全でない接続が `ws://host:port/path`、SSL/TLS つきの接続が `wss://host:port/path` です。

```cpp
client.connect("ws://example.com:8080/chat");
client.connect("wss://secure-api.example.com/stream");
```

### send {#send}

文字列のメッセージを送ります。

```cpp
void send(std::string_view message);

client.send("Hello, server!");
client.send("{\"type\": \"message\", \"content\": \"Hello\"}");   // JSON の文字列も送れる
```

### send_binary {#send_binary}

バイト列のメッセージを送ります。

```cpp
void send_binary(std::string_view message);

std::vector<uint8_t> data = {0x01, 0x02, 0x03, 0xFF};
std::string binary_msg(reinterpret_cast<const char*>(data.data()), data.size());   // バイト列を文字列の入れ物に包む
client.send_binary(binary_msg);
```

### close {#close}

接続を穏やかに閉じます。

```cpp
void close();

client.on_message([&client](std::string_view message, glz::ws_opcode opcode) {
    if (message == "goodbye") {
        client.close();               // 合図が来たら閉じる
    }
});
```

### run {#run}

内部の `io_context` を回し止まるまで戻りません。`context()->run()` を呼ぶだけの簡便な関数です。共有の `io_context` を使うなら自分で回すほうがよいでしょう。

```cpp
void run();
```

### context {#context}

内部の `io_context` への参照を返します。

```cpp
std::shared_ptr<asio::io_context>& context();

client.context()->stop();                      // 止める
if (client.context()->stopped()) {             // 止まっているか
    std::cout << "io_context has stopped" << std::endl;
}
```

### set_max_message_size {#set_max_message_size}

受け取るメッセージの最大の大きさをバイトで指定します。既定は 16 MB（16 × 1024 × 1024 バイト）です。

```cpp
void set_max_message_size(size_t size);

client.set_max_message_size(1024 * 1024 * 32);    // 32 MB
```

小さな制御のメッセージだけなら 64 KB のように小さくします。大きなデータの転送が要るなら大きくします。相手から届く大きさを抑えておくのは、メモリを守る防御にもなります。

### set_header {#set_header}

握手の HTTP に追加のヘッダーを足します。

```cpp
bool set_header(std::string_view name, std::string_view value);
```

名前と値は不正な握手を作らないように検査されます。名前は有効な HTTP のトークンでなければなりません。値に CR や LF のような制御文字は入れられません。握手に予約されたヘッダーは拒否され上書きできません（`Host`・`Upgrade`・`Connection`・`Sec-WebSocket-*`）。同じ名前（大文字小文字を区別しない）を再び設定すると、前の値が置き換わります。受け入れて保存したら `true`、検査に失敗したら `false` を返し、そのときは何も変わりません。

```cpp
if (!client.set_header("Authorization", "Bearer your-token")) {
    std::cerr << "Invalid Authorization header" << std::endl;
}
client.set_header("X-API-Key", "your-key");
```

### last_header_error {#last_header_error}

直近の `set_header()` の検査の結果を返します。

```cpp
websocket_client::header_validation_error last_header_error() const;
```

値は `none`・`empty_name`・`reserved_name`・`invalid_name`・`invalid_value` です。

```cpp
if (!client.set_header("Sec-WebSocket-Key", "bad")) {
    if (client.last_header_error() == glz::websocket_client::header_validation_error::reserved_name) {
        std::cerr << "Reserved handshake header cannot be overridden" << std::endl;
    }
}
```

### clear_headers {#clear_headers}

`set_header()` で足した追加のヘッダーを全部消します。ヘッダーは消すまで `connect()` をまたいで残ります。`last_header_error()` は変わりません（直近の `set_header()` の結果だけを映すからです）。

```cpp
void clear_headers();
```

### configure_ssl_context {#ws-ssl-context}

クライアントが包んでいない TLS の設定（プロトコルの版の範囲・暗号スイート・ALPN・クライアント証明書）のために、TLS の context へスレッド安全に触れます。`GLZ_ENABLE_SSL` つきでビルドしたときに使えます。

```cpp
template <typename Func>
void configure_ssl_context(Func&& func);
```

関数は `connect()` が使う `asio::ssl::context&` を受け取ります。context は初回の使用で作られプラットフォームの信頼の起点が読み込まれます。クライアントの TLS の鍵を持ったまま動くので、**クライアントの中へ呼び戻してはいけません**。

`connect()` の前に呼びます。OpenSSL は握手のあいだ鍵なしで context を読むからです。`connect()` は `set_ssl_verify_mode()` で設定したモードを再適用します。検証のモードは context ではなくそちらで設定します。

```cpp
// TLS 1.3 を必須にする（クライアントは 1.3 を好むが、必須にはしない）
client.configure_ssl_context([](asio::ssl::context& ctx) {
    SSL_CTX_set_min_proto_version(ctx.native_handle(), TLS1_3_VERSION);
});
```

## イベントのハンドラー {#handlers}

イベントのハンドラーはイベントが起きると呼ばれるコールバックです。

### on_open {#on_open}

接続が成功したときに呼ばれます。

```cpp
void on_open(std::function<void()> handler);

client.on_open([&client]() {
    std::cout << "Connection opened!" << std::endl;
    client.send("Hello from client!");              // 開いたらすぐ送れる
});
```

### on_message {#on_message}

サーバーからメッセージを受け取ったときに呼ばれます。

```cpp
void on_message(std::function<void(std::string_view, ws_opcode)> handler);
```

`ws_opcode` はメッセージの種類で `glz::ws_opcode::text`（文字列）か `glz::ws_opcode::binary`（バイト列）です。`std::string_view` はそのコールバックの中でだけ有効と考えて、残したいならコピーします（公式の文書に有効期間の記述はなく、一般的な注意です）。

```cpp
client.on_message([](std::string_view message, glz::ws_opcode opcode) {
    if (opcode == glz::ws_opcode::text) {
        std::cout << "Text message: " << message << std::endl;
    } else if (opcode == glz::ws_opcode::binary) {
        std::cout << "Binary message (" << message.size() << " bytes)" << std::endl;
    }
});
```

### on_close {#on_close}

接続が閉じたときに呼ばれます。

```cpp
void on_close(std::function<void(ws_close_code, std::string_view)> handler);
```

受け取るのは閉じた理由の番号（`ws_close_code`。正常な終了・プロトコルのエラーなど）と理由の文字列（任意）です。

```cpp
client.on_close([](glz::ws_close_code code, std::string_view reason) {
    std::cout << "Connection closed with code " << static_cast<int>(code);
    if (!reason.empty()) {
        std::cout << " (" << reason << ")";
    }
    std::cout << std::endl;
});
```

### on_error {#on_error}

接続や通信でエラーが起きたときに呼ばれます。

```cpp
void on_error(std::function<void(std::error_code)> handler);

client.on_error([](std::error_code ec) {
    std::cerr << "WebSocket error: " << ec.message() << std::endl;
});
```

## クライアントの例 {#client-examples}

### エコーのクライアント {#ex-echo}

送って返ってきたら閉じます。

```cpp
#include "glaze/net/websocket_client.hpp"
#include <iostream>
#include <thread>

int main() {
    glz::websocket_client client;

    client.on_open([&client]() {
        std::cout << "Connected! Sending message..." << std::endl;
        client.send("Hello, WebSocket!");                      // 開いたら送る
    });

    client.on_message([&client](std::string_view message, glz::ws_opcode opcode) {
        if (opcode == glz::ws_opcode::text) {
            std::cout << "Echo received: " << message << std::endl;
            client.close();                                    // 返事が来たので閉じる
        }
    });

    client.on_close([&client](glz::ws_close_code code, std::string_view reason) {
        std::cout << "Connection closed" << std::endl;
        client.context()->stop();                              // 入出力のループを止めて、run() を戻す
    });

    client.on_error([](std::error_code ec) {
        std::cerr << "Error: " << ec.message() << std::endl;
    });

    client.connect("ws://localhost:8080/ws");
    client.run();
    return 0;
}
```

### チャットのクライアント {#ex-chat}

入出力のループを別のスレッドで回し、メインスレッドで入力を送ります。

```cpp
#include "glaze/net/websocket_client.hpp"
#include <iostream>
#include <thread>
#include <atomic>
#include <string>

int main() {
    glz::websocket_client client;
    std::atomic<bool> connected{false};      // 接続できたか（スレッドをまたぐのでアトミック）

    client.on_open([&connected]() {
        std::cout << "Connected to chat server!" << std::endl;
        connected = true;
    });

    client.on_message([](std::string_view message, glz::ws_opcode opcode) {
        if (opcode == glz::ws_opcode::text) {
            std::cout << "Chat: " << message << std::endl;
        }
    });

    client.on_close([&client](glz::ws_close_code code, std::string_view reason) {
        std::cout << "Disconnected from chat" << std::endl;
        client.context()->stop();
    });

    client.on_error([](std::error_code ec) {
        std::cerr << "Error: " << ec.message() << std::endl;
    });

    client.connect("ws://chat.example.com:8080/chat");

    std::thread io_thread([&client]() { client.run(); });      // ループは別のスレッドで

    while (!connected) {                                       // 接続できるまで待つ
        std::this_thread::sleep_for(std::chrono::milliseconds(100));
    }

    std::string input;
    while (std::getline(std::cin, input)) {                    // メインスレッドで入力を送る
        if (input == "/quit") {
            client.close();
            break;
        }
        client.send(input);
    }

    io_thread.join();
    return 0;
}
```

### 安全な接続（wss） {#ex-wss}

`wss://` を使うだけです。

```cpp
glz::websocket_client client;

client.on_open([&client]() {
    std::cout << "Secure connection established!" << std::endl;
    client.send("Sending data over secure connection");
});

client.on_message([](std::string_view message, glz::ws_opcode opcode) {
    if (opcode == glz::ws_opcode::text) {
        std::cout << "Secure message: " << message << std::endl;
    }
});

client.on_error([](std::error_code ec) {
    std::cerr << "Error: " << ec.message() << std::endl;
});

client.connect("wss://secure-api.example.com/data-stream");     // 接続が wss なので TLS になる
client.run();
```

### 認証つき {#ex-auth}

握手のヘッダーにトークンを足します。

```cpp
glz::websocket_client client;

client.set_header("Authorization", "Bearer your-token");     // 握手の前に設定する

client.on_open([]() {
    std::cout << "Authenticated websocket connected" << std::endl;
});

client.on_error([](std::error_code ec) {
    std::cerr << "Error: " << ec.message() << std::endl;
});

client.connect("wss://api.example.com/ws");
client.run();
```

### JSON のメッセージ {#ex-json}

構造体を JSON にして送り受け取った JSON を構造体へ読みます。

```cpp
#include "glaze/net/websocket_client.hpp"
#include "glaze/glaze.hpp"
#include <iostream>

struct Message {
    std::string type;
    std::string content;
    int64_t timestamp;
};

template <>
struct glz::meta<Message> {
    using T = Message;
    static constexpr auto value = object(
        "type", &T::type,
        "content", &T::content,
        "timestamp", &T::timestamp
    );
};

int main() {
    glz::websocket_client client;

    client.on_open([&client]() {
        Message msg{"greeting", "Hello from Glaze!", std::time(nullptr)};
        std::string json = glz::write_json(msg).value_or("");      // 構造体を JSON に
        client.send(json);
    });

    client.on_message([](std::string_view message, glz::ws_opcode opcode) {
        if (opcode == glz::ws_opcode::text) {
            auto msg = glz::read_json<Message>(message);           // JSON を構造体へ
            if (msg) {
                std::cout << "Message type: " << msg->type << std::endl;
                std::cout << "Content: " << msg->content << std::endl;
                std::cout << "Timestamp: " << msg->timestamp << std::endl;
            }
        }
    });

    client.on_error([](std::error_code ec) {
        std::cerr << "Error: " << ec.message() << std::endl;
    });

    client.connect("ws://api.example.com/messages");
    client.run();
    return 0;
}
```

### バイナリのメッセージ {#ex-binary}

```cpp
glz::websocket_client client;

client.on_open([&client]() {
    std::vector<uint8_t> binary_data = {0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A};   // PNG の先頭の例
    std::string binary_msg(reinterpret_cast<const char*>(binary_data.data()),
                           binary_data.size());
    client.send_binary(binary_msg);                                            // バイト列として送る
});

client.on_message([&client](std::string_view message, glz::ws_opcode opcode) {
    if (opcode == glz::ws_opcode::binary) {
        std::cout << "Received binary message (" << message.size() << " bytes)" << std::endl;

        const uint8_t* data = reinterpret_cast<const uint8_t*>(message.data());
        for (size_t i = 0; i < std::min(size_t(16), message.size()); ++i) {    // 先頭の 16 バイトまで
            printf("%02X ", data[i]);
        }
        std::cout << std::endl;

        client.close();
    }
});

client.on_close([&client](glz::ws_close_code code, std::string_view reason) {
    client.context()->stop();
});

client.on_error([](std::error_code ec) {
    std::cerr << "Error: " << ec.message() << std::endl;
});

client.connect("ws://localhost:8080/ws");
client.run();
```

### io_context を共有する複数のクライアント {#ex-shared}

```cpp
auto io_ctx = std::make_shared<asio::io_context>();     // 共有する io_context

// 複数のクライアントを共有の io_context で動かす
// 要素の再確保でクライアントが動かないよう、unique_ptr で持つ
std::vector<std::unique_ptr<glz::websocket_client>> clients;

for (int i = 0; i < 5; ++i) {
    clients.push_back(std::make_unique<glz::websocket_client>(io_ctx));

    auto* client_ptr = clients.back().get();             // 要素への参照ではなく、生のポインターを取り込む
    int client_id = i;

    client_ptr->on_open([client_ptr, client_id]() {
        std::cout << "Client " << client_id << " connected" << std::endl;
        client_ptr->send("Hello from client " + std::to_string(client_id));
    });

    client_ptr->on_message([client_id](std::string_view message, glz::ws_opcode opcode) {
        std::cout << "Client " << client_id << " received: " << message << std::endl;
    });

    client_ptr->on_error([client_id](std::error_code ec) {
        std::cerr << "Client " << client_id << " error: " << ec.message() << std::endl;
    });

    client_ptr->connect("ws://localhost:8080/ws");
}

std::vector<std::thread> threads;                         // 共有の io_context を複数のスレッドで回す
for (size_t i = 0; i < std::thread::hardware_concurrency(); ++i) {
    threads.emplace_back([io_ctx]() { io_ctx->run(); });
}
for (auto& thread : threads) thread.join();
```

## SSL/TLS（wss） {#tls}

`wss://` を使うには `GLZ_ENABLE_SSL` つきで Glaze をビルドします（OpenSSL か互換の SSL ライブラリが要ります）。使い方は URL に `wss://` を書くだけです。

```cpp
client.connect("wss://secure-server.com/socket");
```

クライアントは次を自動で行います。TLS 1.2 のクライアントの設定で SSL の context を作ります。プラットフォームの信頼の起点を読み込みます（OpenSSL の既定の検証パスと、Windows では `ROOT` 証明書ストア）。サーバーの証明書を検証します（既定は `verify_peer`）。接続先のホストに合わせて SNI を設定します。WebSocket のアップグレードの前に SSL/TLS の握手を行います。

### CA 証明書を足す {#ws-add-ca}

プラットフォームが知らない証明書（社内の認証局・自己署名の開発サーバー）を信頼するには、`connect()` の前に足します。いずれも追加なのでプラットフォームの起点は残ります。

```cpp
glz::websocket_client client;

// PEM の束のファイルから
if (auto result = client.add_ca_certificate_file("cacert.pem"); !result) {
    std::cerr << "Failed to add CA: " << result.error().message() << std::endl;
}

// メモリ上の PEM の束から（複数の証明書をつないだものでもよい）
client.add_ca_certificates_pem(embedded_cacert_pem);

// OpenSSL のハッシュ化したディレクトリから（openssl rehash で索引を作っておく）
client.add_ca_certificate_directory("/etc/ssl/certs");

client.connect("wss://secure-server.com/socket");
```

`set_ssl_verify_mode(asio::ssl::verify_none)` よりこちらを使います。検証を切ると証明書の確認が全部なくなって、中間者攻撃を受けます。公開のサーバーで `certificate verify failed` になったら、サーバーではなく信頼の起点が空である可能性が高く、原因と対処は [Glaze：HTTP クライアント](glaze-http-client.md#verify-failed)と同じです（`add_os_ca_certificates()` と `GLZ_DISABLE_WINDOWS_CERT_STORE` も同じです）。

`set_ssl_verify_mode()` は検証のモードを調整し起点を先に足したかどうかにかかわらず `connect()` のときに効きます。

## エラー処理 {#errors}

エラーは `on_error` のコールバックで届きます。よくあるのは接続のエラーとプロトコルのエラーです。

```cpp
client.on_error([](std::error_code ec) {
    if (ec == std::errc::connection_refused) {
        std::cerr << "Server is not running or refusing connections" << std::endl;   // サーバーが動いていない
    } else if (ec == std::errc::timed_out) {
        std::cerr << "Connection timed out" << std::endl;
    } else if (ec == std::errc::address_not_available) {
        std::cerr << "Invalid server address" << std::endl;
    } else if (ec == std::errc::protocol_error) {
        std::cerr << "WebSocket protocol error (handshake failed)" << std::endl;     // 握手に失敗
    } else if (ec == std::errc::protocol_not_supported) {
        std::cerr << "WSS not supported (build without SSL)" << std::endl;           // SSL なしのビルドで wss
    } else {
        std::cerr << "Connection error: " << ec.message() << std::endl;
    }
});
```

## クライアントの生存期間 {#lifetime}

`websocket_client` はコールバックの生存期間について安全な作りです。クライアントを破棄すると待っていた非同期のコールバックは、エラーつきで呼ばれず**黙って終わります**。コールバックが取り込んだ局所変数を参照している場合の解放後の使用を防ぎます。複数のクライアントが 1 つの `io_context` を共有していても、1 つを壊しても共有の context は止まりません。止まるのは壊したクライアントがその context の唯一の持ち主だったときだけです。

```cpp
void safe_example() {
    std::string local_data = "important";
    glz::websocket_client client;

    client.on_message([&local_data](auto msg, auto) {
        std::cout << local_data;     // 安全。関数から戻ったあとにコールバックは呼ばれない
    });

    client.connect("ws://...");
    // 関数が戻って client が壊れると、コールバックは黙って終わる。ぶら下がった参照は使われない
}
```

操作が完了したことを知りたいなら壊す前に待ちます。

```cpp
std::atomic<bool> closed{false};
client.on_close([&](auto, auto) { closed = true; });
client.close();
while (!closed) { std::this_thread::sleep_for(std::chrono::milliseconds(10)); }
// これで、client をスコープの外へ出しても安全
```

## 実運用の心得 {#practices}

公式が挙げる心得を理由つきで書きます。

**エラーのハンドラーは必ず設定します。** 接続とプロトコルのエラーはここにしか届かないからです。

**接続の生存期間をすべてのハンドラーで管理します。** 接続できているかを `std::atomic<bool>` で持ち `on_open` で立て、`on_close` で降ろして `client.context()->stop()` を呼びます。

**スレッド安全。** `send()` と `close()` は内部の鍵で守られているので、別々のスレッドから呼べます。たとえば、1 つのスレッドが受け取りのハンドラーを動かし、別のスレッドが定期的に `client.send(get_next_message())` を呼ぶ形です。

**メッセージの大きさの上限を用途に合わせます。** 小さな制御メッセージだけなら 64 KB、大きなデータの転送なら 100 MB のように設定します。

**終了の前に穏やかに閉じます。** シグナルで終了の旗を立て、その旗を見て `client.close()` を呼びます。

性能の面ではクライアントは非同期の入出力に ASIO を使い送るメッセージのマスクの費用は小さく、WebSocket は持続的な接続なので接続のプールは当てはまりません。最大の処理量が要るなら共有の `io_context` を複数の作業スレッドで回します。既定の 16 MB は多くの用途でよい性能を出します。

### クライアントとサーバーの違い {#compare}

クライアントは `ws://` か `wss://` で**接続を始める**側です。メッセージのマスクは必須（自動）で、1 つのインスタンスが 1 本の接続を持ち握手ではアップグレードを求めます。サーバーは HTTP サーバーに載り**接続を受ける**側です。メッセージのマスクはせず 1 つのサーバーが複数の接続を持ち握手ではアップグレードに応答します。

## よくあるミス

??? failure "run() が戻らずそのあとの処理が動かない"
    **原因**: `run()` は入出力のループで、接続が閉じるまで戻らない。
    **対処**: ループを別のスレッドで回す。`on_close` で `client.context()->stop()` を呼ぶ。

??? failure "プログラムが接続の前に終わる"
    **原因**: `connect()` は非同期で、すぐ戻る。`run()` を呼ばないと何も動かない。
    **対処**: `connect()` のあとで `run()` を呼ぶ。

??? failure "set_header が false を返す"
    **原因**: 名前が不正か値に制御文字があるか予約された名前（`Host`・`Upgrade`・`Connection`・`Sec-WebSocket-*`）を指定した。
    **対処**: `last_header_error()` で原因を調べる。予約された名前は上書きできない。

??? failure "wss で protocol_not_supported になる"
    **原因**: SSL なしでビルドしている。
    **対処**: `GLZ_ENABLE_SSL` と OpenSSL つきでビルドする。

??? failure "チャットの全員への送信中に鍵が長く取られる"
    **原因**: `broadcast_message` が鍵を取ったまま全員へ順に送っている。参加者が多いとその間 `add_connection` などが待たされる。
    **対処**: 鍵の中で接続の一覧をコピーしておき鍵を放してから送る形も考える（公式の例にはない筆者の案です）。

## これだけ覚える

- サーバーは `websocket_server`（4 つのハンドラー + `on_validate`）を `server.websocket(path, ws_server)` で載せる。
- クライアントはハンドラー → `connect(url)` → `run()`。`send`・`send_binary`・`close`。
- 握手のヘッダーは `set_header`（予約された名前は不可）。信頼する証明書は足し検証は切らない。
- `on_error` を必ず設定する。メッセージの上限（既定 16 MB）を決める。
- クライアントを壊すと待ちのコールバックは黙って終わる。

## 関連ページ

- [Glaze](glaze.md)
- [Glaze：RPC・HTTP・性能](glaze-network.md)
- [Glaze：HTTP サーバー](glaze-http.md)
- [Glaze：HTTP クライアント](glaze-http-client.md)
- [Glaze：JSON の詳細](glaze-json.md)

## 参考資料

Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>、v9.1.0 の時点）の次の文書を読んで書きました。

- `docs/networking/websocket-client.md`（全部）
- `docs/networking/advanced-networking.md` の WebSocket の節（基本のサーバー・チャットルーム・認証）
- `docs/networking/http-examples.md` の WebSocket チャットサーバーの例（冒頭の約 130 行だけ）

読めていない範囲（解説していません）: `glz::websocket_server` と `glz::websocket_connection` の全メソッドの一覧（公式にまとまった説明がありません）、ping・pong のフレームの扱いサーバー側のメッセージの大きさの上限の設定。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。「よくあるミス」の最後の項目と `std::string_view` の有効期間の注意は、公式にない筆者の補足です。
