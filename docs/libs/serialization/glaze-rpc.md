---
title: Glaze：RPC（REPE・JSON-RPC）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze：RPC（REPE・JSON-RPC）

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/rpc/registry.hpp>`
</div>

ゲームのツールを作っていると、動いているゲームの中身を外から触りたくなります。ゲーム側のプレイヤーの体力を書き換える。敵の数を読む。デバッグ用の関数を呼ぶ。これを別のツール（エディターやテスト用のスクリプト）から行うには、通信の取り決めと関数名から実際の関数へ振り分ける表が要ります。メンバーが増えるたびに表を直すのは面倒です。

**RPC**（Remote Procedure Call）は、遠くのプログラムの関数を手元の関数のように呼ぶ仕組みです。Glaze はリフレクションで C++ のクラスの中身を知っているので、クラスを **registry** に渡すだけで、メンバー変数の読み書きと関数の呼び出しを外へ公開できます。入口は 3 つあります。バイナリ向けの **REPE**、JSON を使う **JSON-RPC 2.0**、HTTP に載せる **REST** です。このページでは前の 2 つを説明します。REST は [Glaze：HTTP サーバーとクライアント](glaze-http.md#rest) にあります。

このページは Glaze の公式ドキュメントの `rpc/` フォルダーの 7 つの文書を読んで書いています。結果の例は公式の例のとおりで、**このサイトではコンパイルしていません**。

!!! tip "ポイント"
    - クラスを `registry.on(obj)` で登録すると、メンバー変数の読み書きと関数の呼び出しが、名前（パス）で呼べるようになる。
    - REPE は Glaze 自前のバイナリ向けの RPC。JSON-RPC 2.0 は標準の形式で、registry 版と型付きのクライアント・サーバー版がある。
    - registry は鍵を取らない。複数スレッドから触るなら `std::atomic` や `glz::async_string` で自分で守る。
    - 書き込みは「全部成功か何も変わらないか」。ただし、コピーできない型では途中まで書き換わることがある。
    - 自前の呼び出し処理を書くときは、`read_params` に渡すオプションの `null_terminated` を切る。`registry_read_opts` を使う。
    - REPE まわりの `asio_server`・`asio_client`・`repe::registry` は、公式が「開発中で安定していない」と警告している。

## 全体像 {#overview}

クラスを登録してから要求が届いて応答が返るまでの流れを図にします。上段は REPE のメッセージの形です。先頭の 48 バイトのヘッダーに後ろの query と body の長さが書かれます。

<svg class="fig flow" viewBox="0 0 720 260" role="img" aria-label="REPE メッセージの構成と、registry を通る要求と応答の流れ"><defs><marker id="gnC" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">REPE：メッセージの構成と要求・応答</text><text x="14" y="48" text-anchor="start" style="font-size:12px;font-weight:600">メッセージ（ネットワーク上のバイト列）</text><rect x="16" y="58" width="170" height="44" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="101.0" y="77.0" text-anchor="middle" style="font-size:13px;font-weight:600">ヘッダー</text><text x="101.0" y="94.0" text-anchor="middle" style="font-size:11px">48 バイト・先頭 0x1507</text><rect x="186" y="58" width="170" height="44" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="271.0" y="77.0" text-anchor="middle" style="font-size:13px;font-weight:600">query</text><text x="271.0" y="94.0" text-anchor="middle" style="font-size:11px">/counter など（パス）</text><rect x="356" y="58" width="348" height="44" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="530.0" y="77.0" text-anchor="middle" style="font-size:13px;font-weight:600">body</text><text x="530.0" y="94.0" text-anchor="middle" style="font-size:11px">JSON または BEVE など（長さはヘッダーに書く）</text><rect x="30" y="130" width="120" height="30" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="90.0" y="149.0" text-anchor="middle" style="font-size:13px;font-weight:600">クライアント</text><line x1="90" y1="160" x2="90" y2="250" stroke="#94a3b8" stroke-width="1.5" stroke-dasharray="4 4"/><rect x="300" y="130" width="120" height="30" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="360.0" y="149.0" text-anchor="middle" style="font-size:13px;font-weight:600">asio_server</text><line x1="360" y1="160" x2="360" y2="250" stroke="#94a3b8" stroke-width="1.5" stroke-dasharray="4 4"/><rect x="570" y="130" width="120" height="30" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="630.0" y="149.0" text-anchor="middle" style="font-size:13px;font-weight:600">registry</text><line x1="630" y1="160" x2="630" y2="250" stroke="#94a3b8" stroke-width="1.5" stroke-dasharray="4 4"/><line x1="90" y1="182" x2="360" y2="182" stroke="currentColor" stroke-width="2" marker-end="url(#gnC)"/><text x="225" y="176" text-anchor="middle" style="font-size:11px">要求（query + body）</text><line x1="360" y1="202" x2="630" y2="202" stroke="currentColor" stroke-width="2" marker-end="url(#gnC)"/><text x="495" y="196" text-anchor="middle" style="font-size:11px">registry.call</text><line x1="630" y1="224" x2="360" y2="224" stroke="currentColor" stroke-width="2" stroke-dasharray="5 4" marker-end="url(#gnC)"/><text x="495" y="218" text-anchor="middle" style="font-size:11px">結果を body に</text><line x1="360" y1="244" x2="90" y2="244" stroke="currentColor" stroke-width="2" stroke-dasharray="5 4" marker-end="url(#gnC)"/><text x="225" y="238" text-anchor="middle" style="font-size:11px">応答（同じ id）</text></svg>

query は「どのメンバーか」を指すパスです。JSON ポインターの書き方で、`/counter` や `/inner/value` のように書きます。body は「渡す値」で JSON でも BEVE でも構いません。どの形式かはヘッダーが覚えています。応答には要求と同じ `id` が入るので、複数の要求を並べて送っても対応が取れます。

registry は 3 種類のプロトコルを切り替えられる 1 つのクラステンプレートです。

```cpp
glz::registry<> repe_server{};                              // REPE（既定）
glz::registry<glz::opts{}, glz::REST> rest_server{};        // REST。http_server に mount する
glz::registry<glz::opts{}, glz::JSONRPC> jsonrpc_server{};  // JSON-RPC。文字列を渡すと文字列が返る
```

呼び出しの形は REPE が `call(repe::message&, repe::message&)`、JSON-RPC が `call(std::string_view) -> std::string` です。REST は HTTP のルーターに差し込みます。

## REPE の registry {#repe-registry}

REPE は [REPE の仕様](https://github.com/stephenberry/repe) に沿った RPC の形式です。`glz::repe::registry` はサーバー側で関数を呼んだり変数を読み書きしたりするための窓口になります。クラスのメンバーへは JSON ポインターの書き方でたどります。

公式には registry は「あとから RPC の呼び出しでメソッドを足す」「呼び出しが可能になったあとで足す」ことをサポートしないと書かれています。登録はサーバーを動かし始める前に終わらせます。

### 書き込みは「全部か何もなしか」 {#rejected-writes}

registry の値への書き込みは、REPE の本体つきの呼び出し、REST の `PUT`、データメンバーへの JSON-RPC の呼び出しのどれでも全部成功するか何も変えないかのどちらかです。registry は要求を値の**コピー**へ読み込み読み込みが最後まで成功したときだけ、コピーを元へ戻します。構文エラーも `read_constraint` の不合格も `self_constraint` の拒否も登録した値を変えません。

この仕組みには知っておく点が 4 つあります。

1. 書き込みが成功すると書いたことになるメンバーは**全部新しい記憶域**を持ちます。要求が触れなかったメンバーも同じです。値の中を指すポインター・参照・ビューは、書き込みのあとで使えなくなります。
2. 書き込みのたびに対象の値をコピーします。ルート（`""`）への書き込みは登録したオブジェクト全体のコピーです。
3. コピーできない型（`std::mutex`、`std::atomic`、`std::unique_ptr` の入れ物を持つ型など）はその場で読み込みます。書き込みが拒否されたとき途中まで書き換わっている場合があります。`glz::custom` と `glz::manage` のエンドポイントも同じです。
4. コピーはポインターの先までは届きません。`std::shared_ptr` や生ポインターのメンバーを通した書き込みは、あとで拒否されても共有されている先のオブジェクトに届いています。

### ロックとスレッド安全 {#thread-safety}

registry を使うと C++ のクラスをネットワーク越しの RPC や POST・GET の呼び出しの窓口として直接公開できます。ただし、ほかの registry の実装と同じく、読み書きの際に**鍵を取りません**。スレッド安全は使う側が管理します。こうしておくと使う側が速くて柔軟な窓口を作れます。公式は `std::atomic<int>` のような安全な型を登録するよう勧めています。

Glaze は非同期の窓口に使える高水準のスレッド安全なクラスも用意しています。たとえば `glaze/thread/async_string.hpp` の `glz::async_string` は `std::string` を包んだもので、非同期の呼び出しから安全に読み書きできます。

### asio_server と asio_client {#asio}

`glz::asio_server` と `glz::asio_client` は ASIO（スタンドアロンか Boost.Asio）がないとビルドできません。Glaze の CMake はこの依存を含みません。入れ方は [Glaze：HTTP サーバーとクライアント](glaze-http.md#asio-setup) にあります。なお、公式は `glz::asio_server`・`glz::asio_client`・`glz::repe::registry` が**開発中で、安定したものと考えないように**と警告しています。

`asio_client` の使い方は公式の `rpc/` の文書に例がなく、このページでは解説していません。

#### エラー処理 {#asio-error}

`asio_server` は要求の処理中に投げられた例外を受け取る `error_handler` を持ちます。既定では例外を捕まえてクライアントへエラーの応答を返します。サーバー側でも記録したいときはコールバックを代入します。

```cpp
server.error_handler = [](const std::string& error_msg) {  // 例外の文面が渡される
   std::cerr << "Server error: " << error_msg << '\n';     // ログへ出す。応答はこれとは別に返る
};
```

#### 呼び出しを横取りする（custom call handler） {#custom-call}

`asio_server` には届いた REPE の呼び出しを registry へ渡す前に横取りする、省略可能な `call` メンバーがあります。経路を振り分けたりログや認証を挟んだりプラグインへ転送したりできます。

要求を `span` で受け応答を直接バッファへ書く**ゼロコピー**の形です。先にサーバーを作って registry に登録します。

```cpp
glz::asio_server server{.port = 8080, .concurrency = 4};  // ポート 8080 で、4 スレッドで受ける

my_api api{};      // 公開したい自分のクラス
server.on(api);    // 登録。メンバーが REPE のパスで呼べるようになる
```

続けて `call` を設定します。

```cpp
server.call = [&](std::span<const char> request, std::string& response_buffer) {
   // 要求を解析する。query と body は、request の中を指すだけでコピーしない
   auto result = glz::repe::parse_request(request);
   if (!result) {  // ヘッダーが壊れている・途中で切れているなど
      glz::repe::encode_error_buffer(glz::error_code::parse_error, response_buffer, "Failed to parse request");
      return;      // エラーを書いたので終わり
   }

   const auto& req = result.request;                    // 解析済みの要求（ビュー）
   glz::repe::response_builder resp{response_buffer};   // 応答をバッファへ直接書く道具

   if (req.query.starts_with("/custom/")) {             // 自前で処理するパス
      resp.reset(req);                                  // 要求の id を応答へ写す
      resp.set_body_raw(R"({"handled": "custom"})", glz::repe::body_format::JSON);
   }
   else {
      server.registry.call(request, response_buffer);   // それ以外は registry へ（これもゼロコピー）
   }
};

server.run();  // 受付を始める
```

`call` が設定されているとすべての要求で `registry.call()` の代わりにこちらが呼ばれます。設定しなければ要求は registry がそのまま処理します。使いどころは 4 つです。パスの先頭で処理を分ける経路の振り分け。registry の呼び出しの前後にログ・認証・計測を挟むミドルウェア。要求の情報から別の registry へ回す複数 registry の構成。動的に読み込んだプラグインへ転送するプラグインの仕組みです。

#### ゼロコピーの型 {#zero-copy-types}

ゼロコピーの API には次の型と関数が出てきます。詳しくは「[REPE のバッファ API](#buffer)」にあります。

- `glz::repe::parse_request(span)` は要求をコピーなしで解析します。`request_view` を持つ `parse_result` を返します。
- `glz::repe::request_view` は元のバッファの中を指すビューです。query と body が `std::string_view` です。
- `glz::repe::response_builder` は応答を中間のコピーなしにバッファへ直接書きます。
- `glz::repe::state_view` は `request_view` と `response_builder` を組にしたものです。手続きが読み書きに使います。
- `glz::repe::read_params<Opts>(value, state)` は要求の本体を `value` へ読みます。成功すれば `true` を返します。失敗したときは自分でエラー応答を書きます。ただし通知（notification）は、応答しない決まりなので書きません。

#### read_params で本体を読む {#read-params}

`read_params` は registry 自身のエンドポイントが要求の本体を値にするのに使っているものです。自前の処理から直接呼んでも構いません。`state_view` が要るので解析した要求と書き込む先のビルダーから作ります。

```cpp
server.call = [&](std::span<const char> request, std::string& response_buffer) {
   auto result = glz::repe::parse_request(request);   // まず解析
   if (!result) {
      glz::repe::encode_error_buffer(glz::error_code::parse_error, response_buffer, "Failed to parse request");
      return;
   }

   glz::repe::response_builder resp{response_buffer};      // 応答の書き手
   glz::repe::state_view state{result.request, resp};      // 名前のある変数として持つ（右辺値ではだめ）

   my_params params{};                                     // 本体を読み込む先の構造体
   if (state.has_body()) {                                 // 本体がある要求だけ読む
      if (!glz::repe::read_params<glz::registry_read_opts<glz::opts{}>>(params, state)) {
         return;  // false。エラー応答は書かれた（通知なら黙って捨てた）ので、何もせず戻る
      }
   }
   // ここで params を使い、最後に resp を通して応答を書く
};
```

間違えやすい点が 3 つあります。

**`Opts` は `null_terminated` を切っておきます。** 要求はハンドラーが持ち主ではないバイト列への `span` で、末尾に `'\0'` がありません。`null_terminated` が有効のまま読むと終端の検査が省かれて、バッファの終わりを越えて読みます。`glz::registry_read_opts<Opts>` は registry 自身が使っているオプションの変換で、このフラグを切ってくれます。素の `glz::opts{}` を渡すと本体がバッファの端で終わる要求で**ヒープの範囲外アクセス**になります。

**`state` は名前のある変数にします。** 引数は `state_view&` です。一時オブジェクトを渡すと別のオーバーロードに結びついて、呼び出し側ではなくヘッダーの中でコンパイルエラーになります。

**`false` が「応答を書いた」を意味するとは限りません。** 通知は読み込みが成功しても失敗しても無言で扱います。本体が解析できない通知は `state.out` に何も書かないまま `false` を返します。上の例のように `false` なら即座に戻るのは、どちらの場合でも正しいです。応答バッファを調べたり追記したりする処理は、空のままであることを考えておきます。通知に応答を返すとクライアントは通知への返事を読まないので、次の呼び出しの答えとして受け取ってしまい接続の対応がずれます。

#### read_params の戻り値は bool {#read-params-bool}

v7.9.1 までの `read_params` は読んだバイト数を返し、呼び出し側は 0 かどうかで失敗を見分けていました。今は `bool` です。

```cpp
// 以前
if (glz::repe::read_params<Opts>(params, state) == 0) { return; }

// 今
if (!glz::repe::read_params<Opts>(params, state)) { return; }
```

バイト数で見分ける方法は終端のないバッファでは間違いです。形で選択肢が決まる `std::variant` の読み込みは、バッファの終わりまで進んでから反復子を巻き戻します。そのため、**完了した読み込み**が 0 バイトと報告されます。`42.5` を `std::variant<std::string, amount>` へ読むと成功して値も入るのに、0 と報告されます。

v7.9.1 では registry が終端があるものとして読んでいたため、同じ読み込みが 4 バイトと報告され問題が出ませんでした。registry の読み込みが、終端ではなくバッファの大きさで区切られるようになってから、問題が見える形になりました。そのとき、正しい通常の要求が失敗と見なされて、何も応答しないことになりえました。`bool` はどちらの場合でも正しく、バイト数は他の用途には使われていませんでした。

古い書き方は戻り値が `size_t` だったため、`if (read_params(...) == 0)` は新しい版でもコンパイルが通ります。そして**意味が反対になります**。この書き方をしている自前のハンドラーは、上の「今」の形へ直します。

### 複数のオブジェクトを glz::merge でまとめる {#merge}

`server.on(obj)` で登録するとルートのパス `""` は、そのオブジェクトの JSON を返します。違うオブジェクトで `server.on()` を何度か呼ぶとルートに出るのは最後に登録したものです。各オブジェクトのメンバーのエンドポイントは、全部登録されています。

ルートで全部をまとめた 1 つの見え方にするには `glz::merge` を使います。

```cpp
struct sensors_t {
   double temperature = 25.0;  // センサー側の値
   double humidity = 60.0;
};

struct settings_t {
   int refresh_rate = 100;     // 設定側の値
   std::string mode = "auto";
};

sensors_t sensors{};
settings_t settings{};

auto merged = glz::merge{sensors, settings};  // 2 つを束ねた見え方。参照を持つだけでコピーしない

glz::registry server{};
server.on(merged);                            // 束ねたものを登録
```

こうすると次の問い合わせが使えます。`""` は束ねた全体で `{"temperature":25.0,"humidity":60.0,"refresh_rate":100,"mode":"auto"}` を返します。`/temperature` は `25.0`、`/refresh_rate` は `100` です。個々のメンバーへの書き込みも使えて、`/temperature` に書けば `sensors.temperature` が変わります。

注意点が 2 つあります。

`glz::merge` は参照を持ちコピーしません。元のオブジェクトは registry を使っているあいだ生きている必要があります。元の変更は問い合わせにそのまま映ります。

束ねたルートは**読み出し専用**です。`""` への書き込みはエラーを返します。複数の別々のオブジェクトへ JSON を効率よく読むには、オブジェクトの数 N に比例する解析の繰り返しか中間の表現を作るための追加のメモリか、実行時の振り分けが要ります。どれも Glaze のコンパイル時の最適化を台無しにするので、この制限があります。個々のメンバーのパス（`/temperature` や `/mode`）への書き込みは使えます。

## REPE のバッファ API {#buffer}

`glaze/rpc/repe/buffer.hpp` と `glaze/rpc/repe/repe.hpp` は REPE のメッセージを生のバイト列へ変換する関数を ASIO に依存せずに提供します。これでソケットの直接の入出力以外の場所でも REPE のメッセージを使えます。たとえば、C の ABI をまたぐプラグインの仕組みメッセージキューやブローカー、プロセス内の RPC の経路振り分けテストとデバッグ、WebSocket や HTTP の上の転送層です。

```cpp
#include "glaze/rpc/repe/buffer.hpp"
#include "glaze/rpc/repe/repe.hpp"  // ゼロコピーの型はこちら
```

### repe_magic {#repe_magic}

REPE のメッセージを見分けるための先頭の目印（マジックバイト）です。

```cpp
inline constexpr uint16_t repe_magic = 0x1507;  // 10 進で 5383
```

### finalize_header {#finalize_header}

メッセージの `query` や `body` を変えたら、`finalize_header` でヘッダーの長さの欄を更新します。長さが古いままだと相手が正しく切り出せません。

```cpp
glz::repe::message msg{};
msg.query = "/api/endpoint";           // どのメンバーか
msg.body = R"({"key": "value"})";      // 渡す値（JSON）

glz::repe::finalize_header(msg);       // header の query_length・body_length・length が正しく入る
```

### encode_error {#encode_error}

メッセージにエラーを書き込みます。

```cpp
glz::repe::message response{};

glz::repe::encode_error(glz::error_code::parse_error, response);  // エラー番号だけ（本体は空になる）

// エラー番号に説明文をつける
glz::repe::encode_error(glz::error_code::invalid_header, response, "Custom error description");
```

### decode_error {#decode_error}

エラーのメッセージから整形された文字列を取り出します。

```cpp
glz::repe::message msg{};
// ... エラーつきのメッセージを受け取る ...

if (msg.error()) {                                    // ヘッダーのエラー番号が 0 でなければ true
    std::string error_str = glz::repe::decode_error(msg);
    // "REPE error: <エラー番号> | <エラーの文面>" の形
}
```

### decode_message {#decode_message}

メッセージの本体を C++ の構造体へ読みます。エラーの扱いつきです。

```cpp
struct Response {
    int value;          // 応答の中身
    std::string name;
};

glz::repe::message msg{};
// ... メッセージを受け取る ...

Response result{};
auto error = glz::repe::decode_message(result, msg);  // 本体を result へ読む

if (error) {
    std::cerr << *error << '\n';    // 整形されたエラーの文面が入っている
} else {
    // result が埋まっている
}
```

### to_buffer {#to_buffer}

`repe::message` を通信路に流す形のバイト列にします。

```cpp
glz::repe::message msg{};
msg.query = "/api/call";
msg.body = R"({"param": 42})";
glz::repe::finalize_header(msg);               // 長さを確定させてから

std::string wire_data = glz::repe::to_buffer(msg);   // 新しい文字列を返す

std::string buffer;
glz::repe::to_buffer(msg, buffer);                   // 既存のバッファへ書く（メモリを使い回せる）
```

### from_buffer {#from_buffer}

バイト列を `repe::message` へ戻します。

```cpp
std::string wire_data = /* 受け取ったバイト列 */;

glz::repe::message msg{};
auto ec = glz::repe::from_buffer(wire_data, msg);

if (ec == glz::error_code::none) {
    // msg.header・msg.query・msg.body が埋まっている
}
```

この関数はバッファに完全なヘッダーがあること先頭のマジックが `repe_magic`（0x1507）に一致すること、版に対応していること（今は版 1）、query と body が最後まであることを検査します。戻り値は 4 つです。`error_code::none` が成功。`invalid_header` はバッファが小さすぎるかマジックが違います。`version_mismatch` は対応していない版です。`invalid_body` はバッファが途中で切れています。

オーバーロードは 2 つです。生のポインターと大きさを渡す `from_buffer(const char* data, size_t size, message& msg)` と `std::string_view` を渡す `from_buffer(std::string_view data, message& msg)` です。

### ゼロコピーの API {#zero-copy}

速さが要る場面のために中間のコピーをしない API があります。`repe::message`（query と body の文字列をコピーする）へ読む代わりに元のバッファの中を指すビューを使います。

#### request_view {#request_view}

解析した要求のビューです。query と body は元のバッファを指す `std::string_view` です。

```cpp
struct request_view {
    header hdr;                    // ヘッダー（整列の問題を避けるためコピーを持つ）
    std::string_view query;        // 元のバッファの中を指す
    std::string_view body;         // 元のバッファの中を指す

    [[nodiscard]] uint64_t id() const noexcept;           // 要求の id
    [[nodiscard]] bool is_notify() const noexcept;        // 通知（応答を求めない）か
    [[nodiscard]] error_code error() const noexcept;      // ヘッダーのエラー番号
};
```

#### parse_request {#parse_request}

バッファを `request_view` に解析します。query と body はコピーしません。

```cpp
std::span<const char> buffer = /* 受け取ったバイト列 */;

auto result = glz::repe::parse_request(buffer);
if (!result) {                       // 失敗
    handle_error(result.ec);         // result.ec に理由が入る
    return;
}

const auto& req = result.request;    // 成功。req.query と req.body は buffer の中を指す
process_request(req.query, req.body);
```

ヘッダーだけはメモリの整列の安全のために `memcpy` で 48 バイトをコピーします。query と body はビューのままです。エラーは `none`（成功）・`invalid_header`（小さすぎるかマジックが違う）・`version_mismatch`・`invalid_body`（途中で切れている）です。

#### response_builder {#response_builder}

応答をバッファかメッセージへ直接書く道具です。

```cpp
std::string response_buffer;
glz::repe::response_builder resp{response_buffer};

resp.reset(request_view);  // 要求の id を写して、新しい応答を始める

resp.set_error(glz::error_code::invalid_params, "Missing required field");  // エラー応答

resp.set_body(my_response_object);   // 値を glz::write で本体にする

resp.set_body_raw(R"({"result": 42})", glz::repe::body_format::JSON);  // 書き上がった本体をそのまま入れる
```

`repe::message` へも直接書けます。

```cpp
glz::repe::message response_msg;
glz::repe::response_builder resp{response_msg};
resp.reset(request.id());      // id だけ渡す形もある
resp.set_body(my_object);
// response_msg が送れる状態になる
```

#### state_view {#state_view}

要求と応答のビルダーを組にして、手続きのハンドラーが使うものです。

```cpp
struct state_view {
    const request_view& in;       // 読む側
    response_builder& out;        // 書く側

    [[nodiscard]] bool notify() const noexcept;    // 通知か
    [[nodiscard]] bool has_body() const noexcept;  // 要求に本体があるか
};
```

`glz::registry` が内部でゼロコピーの手続きの呼び出しに使っています。`state_view` は参照だけを持つ集成体なので、解析した要求と書き込むビルダーから作ります。名前のある変数として持ちます。

```cpp
glz::repe::response_builder resp{response_buffer};
glz::repe::state_view state{result.request, resp};
```

#### read_params（バッファ API 側） {#read_params}

要求の本体をリクエストのバッファから直接解析して値に読みます。

```cpp
template <auto Opts, class Value>
bool read_params(Value&& value, state_view& state);
```

成功すれば `true` です。失敗すると自分で `state.out` へエラー応答を書くので、ハンドラーは何も書かずに戻ります。本体が空なのも失敗の 1 つで、`no_read_input` で答えます。例外は通知で成功しても失敗しても黙って扱い `state.out` に触らず `false` を返します。`false` なら即座に戻るのはどちらでも正しいです。

`Opts` は `null_terminated` を切ります。要求の `span` は末尾に `'\0'` がなく、`null_terminated` のままだと範囲の外を読みます。registry が自分のオプションに適用する変換 `glz::registry_read_opts<Opts>` を使います。

```cpp
if (state.has_body()) {
    if (!glz::repe::read_params<glz::registry_read_opts<glz::opts{}>>(params, state)) {
        return;  // エラー応答は書いてある（通知なら応答しない）
    }
}
```

戻り値が `bool` になった事情は上の「[read_params の戻り値は bool](#read-params-bool)」にあります。

#### 例：ゼロコピーのリクエストハンドラー {#zero-copy-handler}

要求のパスで処理を分けるハンドラーです。

```cpp
void handle_request(std::span<const char> request, std::string& response_buffer) {
    auto result = glz::repe::parse_request(request);        // ゼロコピーで解析
    if (!result) {
        glz::repe::encode_error_buffer(
            glz::error_code::parse_error,
            response_buffer,
            "Failed to parse request"
        );
        return;
    }

    const auto& req = result.request;
    glz::repe::response_builder resp{response_buffer};

    if (req.query == "/api/status") {                       // query はビューなので、確保なしで比較できる
        resp.reset(req);                                    // 要求の id を応答へ
        resp.set_body_raw(R"({"status": "ok"})", glz::repe::body_format::JSON);
    }
    else if (req.query == "/api/echo") {
        resp.reset(req);
        resp.set_body_raw(req.body, glz::repe::body_format::JSON);  // 受け取った本体をそのまま返す
    }
    else {
        resp.reset(req);
        resp.set_error(glz::error_code::method_not_found, "Unknown endpoint");  // 知らないパス
    }
}
```

### ヘッダーだけを読む {#header-only}

経路の振り分けのようにメッセージの中身を全部読まずに情報だけ見たい場合の関数が 2 つあります。

`parse_header` は生のバイト列からヘッダーだけを取り出します。

```cpp
std::string wire_data = /* 受け取ったバイト列 */;

glz::repe::header hdr{};
auto ec = glz::repe::parse_header(wire_data, hdr);

if (ec == glz::error_code::none) {
    // hdr.id・hdr.query_length・hdr.body_length などが使える
}
```

`extract_query` は全部を読まずに query の文字列を取り出します。失敗（ヘッダーが不正・途中で切れている）では、空の `string_view` を返します。

```cpp
std::string_view query = glz::repe::extract_query(wire_data);

if (!query.empty()) {
    auto* handler = router.find(query);  // query で経路を決めて
    handler->forward(wire_data);         // メッセージを丸ごと渡す
}
```

#### 例：メッセージの経路振り分け {#router-example}

```cpp
#include "glaze/rpc/repe/buffer.hpp"

void route_message(const char* data, size_t size) {
    auto query = glz::repe::extract_query(data, size);    // 全部を読まずに query だけ見る

    if (query.empty()) {
        return;                                           // 不正なメッセージ
    }

    if (query.starts_with("/users/")) {
        users_service.forward(data, size);                // ユーザーの担当へ
    } else if (query.starts_with("/orders/")) {
        orders_service.forward(data, size);               // 注文の担当へ
    } else {
        // 知らない経路
    }
}
```

#### 例：往復の確認 {#roundtrip}

書き出して読み戻すと元に戻ることを確かめるテストです。

```cpp
#include "glaze/rpc/repe/buffer.hpp"

void test_roundtrip() {
    glz::repe::message original{};
    original.query = "/api/test";
    original.body = R"({"value": 42})";
    original.header.id = 12345;                                  // 要求の id
    original.header.body_format = glz::repe::body_format::JSON;  // 本体は JSON
    glz::repe::finalize_header(original);                        // 長さを確定

    std::string wire_data = glz::repe::to_buffer(original);      // バイト列へ

    glz::repe::message restored{};
    auto ec = glz::repe::from_buffer(wire_data, restored);       // 読み戻す

    assert(ec == glz::error_code::none);
    assert(restored.query == original.query);
    assert(restored.body == original.body);
    assert(restored.header.id == original.header.id);
}
```

## JSON-RPC 2.0 {#jsonrpc}

[JSON-RPC 2.0](https://www.jsonrpc.org/specification) は JSON で関数を呼ぶ標準の形式です。要求は `{"jsonrpc":"2.0","method":"add","params":[1,2],"id":1}` のような JSON で、応答は同じ `id` を持ちます。Glaze には**実装が 2 つ**あります。クラスを丸ごと公開したいときの registry 版とメソッドの名前・引数・結果の型を先に宣言する型つきのクライアント・サーバー版です。

選び方を文章で書きます。既存のクラスをそのまま公開したいなら registry を選びます。メソッドの登録は `server.on(obj)` だけで済みメンバー変数の読み書きもでき入れ子のオブジェクトへパスでたどれます。ただしサーバー側だけです。型の厳密さは実行時の JSON の解析に任せます。

一方、**クライアントが要る**なら型つきの版しかありません（どんな JSON-RPC 2.0 のサーバーとも話せます）。メソッドの型をコンパイル時に縛れて、コールバックで応答を受け取り要求を追跡できます。API の取り決めを明示したい場合にも向きます。ただし、メソッドしか扱えず変数の読み書きはできません。

### registry 版 {#jsonrpc-registry}

#### 基本の使い方 {#jsonrpc-basic}

registry に `glz::JSONRPC` を指定します。クラスの関数をメタデータで公開し、`server.call(文字列)` に要求を渡します。

```cpp
#include "glaze/rpc/registry.hpp"

struct my_api
{
   int counter = 0;                                            // 読み書きできる変数
   std::string greet() { return "Hello, World!"; }             // 引数のない関数
   int add(int value) { counter += value; return counter; }   // 引数が 1 つの関数
   void reset() { counter = 0; }                               // 戻り値のない関数
};

// 関数を公開するにはメタデータが要る
template <>
struct glz::meta<my_api>
{
   using T = my_api;
   static constexpr auto value = glz::object(
      &T::counter,   // 変数
      &T::greet,     // 関数。名前は関数名から取る
      &T::add,
      &T::reset
   );
};
```

呼び出しの側です。

```cpp
int main()
{
   glz::registry<glz::opts{}, glz::JSONRPC> server{};   // JSON-RPC の registry
   my_api api{};
   server.on(api);                                      // 登録

   std::string response;

   // 引数のない関数を呼ぶ
   response = server.call(R"({"jsonrpc":"2.0","method":"greet","id":1})");
   // {"jsonrpc":"2.0","result":"Hello, World!","id":1}

   // 変数を読む（params を省く）
   response = server.call(R"({"jsonrpc":"2.0","method":"counter","id":2})");
   // {"jsonrpc":"2.0","result":0,"id":2}

   // 引数つきの関数を呼ぶ（params に値をそのまま入れる）
   response = server.call(R"({"jsonrpc":"2.0","method":"add","params":10,"id":3})");
   // {"jsonrpc":"2.0","result":10,"id":3}

   // 変数へ書く（params を渡すと書き込みになる）
   response = server.call(R"({"jsonrpc":"2.0","method":"counter","params":100,"id":4})");
   // {"jsonrpc":"2.0","result":null,"id":4}

   // 書いた値を読み直す
   response = server.call(R"({"jsonrpc":"2.0","method":"counter","id":5})");
   // {"jsonrpc":"2.0","result":100,"id":5}
}
```

同じ名前の `counter` が `params` の有無で読みにも書きにもなります。関数を呼ぶときは `params` が関数の引数になります。関数のメタデータがなければメンバー変数だけがリフレクションで見つかりメンバー関数は見つかりません。

#### メソッド名 {#jsonrpc-names}

JSON-RPC のメソッド名は registry のパスに対応します。registry の内部は JSON ポインター風のパスですが、メソッド名の先頭の `/` は省略できます。`"counter"` は `/counter`、`"nested/value"` は `/nested/value` です。空の名前 `""` はルートでオブジェクト全体を返します。

入れ子のオブジェクトへはパスでたどります。

```cpp
struct inner_t
{
   int value = 42;
};

struct outer_t
{
   inner_t inner{};            // 入れ子のオブジェクト
   std::string name = "test";
};

outer_t obj{};
server.on(obj);

server.call(R"({"jsonrpc":"2.0","method":"inner/value","id":1})");
// {"jsonrpc":"2.0","result":42,"id":1}

server.call(R"({"jsonrpc":"2.0","method":"","id":2})");   // ルート。全体が返る
// {"jsonrpc":"2.0","result":{"inner":{"value":42},"name":"test"},"id":2}
```

#### 通知（notification） {#jsonrpc-notify}

`id` がない（または `id: null` の）要求は**通知**です。サーバーは処理しますが応答を返しません。応答を待たずに実行だけさせたいときに使います。

```cpp
// 通知。応答は返らない
std::string response = server.call(R"({"jsonrpc":"2.0","method":"reset","id":null})");
// response は空の文字列

// 関数は実行されている
response = server.call(R"({"jsonrpc":"2.0","method":"counter","id":1})");
// {"jsonrpc":"2.0","result":0,"id":1}
```

#### バッチ要求 {#jsonrpc-batch}

複数の要求を 1 つの JSON の配列で送れます。往復の回数を減らせます。

```cpp
std::string response = server.call(R"([
   {"jsonrpc":"2.0","method":"greet","id":1},
   {"jsonrpc":"2.0","method":"counter","id":2},
   {"jsonrpc":"2.0","method":"add","params":5,"id":3}
])");
// 応答も配列で返る
// [{"jsonrpc":"2.0","result":"Hello, World!","id":1},
//  {"jsonrpc":"2.0","result":0,"id":2},
//  {"jsonrpc":"2.0","result":5,"id":3}]
```

バッチの中の通知は処理されますが、応答の配列には入りません。バッチが全部通知なら空の文字列が返ります。

#### バッチ応答の上限 {#jsonrpc-batch-limit}

バッチは中の要求ぜんぶに答えます。つまり、決まった大きさの要求がどんなに大きな応答でも求められます。100 バイトのバッチでルート読み出しを並べれば、登録したオブジェクトのコピーが 100 個返ります。これを抑えられるのはサーバーだけなので、上限を設定できます。

```cpp
server.max_batch_response_size = 1024 * 1024;  // 1 MiB に下げる。既定は 16 MiB
```

応答が上限を超えるバッチは**途中で打ち切るのではなく、全体をやめます**。クライアントが途中までの配列を完全なものと取り違えないためです。

```json
{"jsonrpc":"2.0","error":{"code":-32000,"message":"Server error","data":"Batch response exceeds max_batch_response_size"},"id":null}
```

すでに処理した要素の効果は残ります。JSON-RPC のバッチはトランザクションではありません。上限を越えさせた要素は検査の時点ですでに作り終わっているので、ピークは上限ちょうどではなく「上限 + 応答 1 つ」です。正当なバッチが大きいサービスでは上限を上げ悪意のあるバッチを安く止めたいなら下げます。

単独の要求には上限がかかりません。1 つの要求は 1 つの応答にしかならないからです。ここで何が抑えられて何が抑えられないかに注意します。1 つの応答の大きさは要求の大きさではなく、登録したデータの大きさで決まります。書き込める変数を登録している場合は呼び出し側がデータそのものを大きくできます。大きく伸びる変数を登録するときはこのことを考えます。

`glz::rpc::server`（後述の型つき版）も同じ設定を持ちますが、違いが 2 つあります。応答が構造のままの段階で上限を判定するので、大きさは合計ではなく見積もりです。エスケープのせいで書き出した応答が上限を少し（定数倍の範囲で）超えることがあります。また、失敗は registry の素のオブジェクトではなく、1 要素の配列 `[{"jsonrpc":"2.0","error":{"code":-32000,...},"id":null}]` で返ります。

#### エラー処理 {#jsonrpc-errors}

registry は JSON-RPC 2.0 の標準のエラーコードを返します。

| コード | メッセージ | 意味 |
| --- | --- | --- |
| -32700 | Parse error | JSON として読めない |
| -32600 | Invalid Request | 要求の形が正しくない |
| -32601 | Method not found | メソッドがない |
| -32602 | Invalid params | 引数が正しくない |
| -32603 | Internal error | 内部のエラー |
| -32000 | Server error | バッチの応答が上限を超えた |

拒否された書き込み（データメンバーへの呼び出しが `-32602 Invalid params` で答えられた場合）は、登録した値を変えません。仕組みと限界は「[書き込みは「全部か何もなしか」](#rejected-writes)」にあります。

例を挙げます。

```cpp
server.call(R"({invalid json)");  // JSON が壊れている
// {"jsonrpc":"2.0","error":{"code":-32700,"message":"Parse error",...},"id":null}

server.call(R"({"jsonrpc":"2.0","method":"nonexistent","id":1})");  // 存在しないメソッド
// {"jsonrpc":"2.0","error":{"code":-32601,"message":"Method not found","data":"nonexistent"},"id":1}

server.call(R"({"jsonrpc":"2.0","method":"counter","params":"not_an_int","id":1})");  // 型が合わない引数
// {"jsonrpc":"2.0","error":{"code":-32602,"message":"Invalid params",...},"id":1}

server.call(R"({"jsonrpc":"1.0","method":"greet","id":1})");  // 版が違う
// {"jsonrpc":"2.0","error":{"code":-32600,"message":"Invalid Request",...},"id":1}

// 必須のメンバーがない。jsonrpc と method は両方必要
// method を省くのと "method":"" は別。後者はルートを指す
server.call(R"({"id":1})");
// {"jsonrpc":"2.0","error":{"code":-32600,"message":"Invalid Request","data":"Missing 'jsonrpc' member"},"id":1}
```

#### ID の型 {#jsonrpc-id}

JSON-RPC 2.0 の `id` は、文字列・整数・null のどれでもよく、応答にそのまま保たれます。

```cpp
server.call(R"({"jsonrpc":"2.0","method":"greet","id":"my-request-123"})");  // 文字列 ID
// {"jsonrpc":"2.0","result":"Hello, World!","id":"my-request-123"}

server.call(R"({"jsonrpc":"2.0","method":"greet","id":42})");                // 整数 ID
// {"jsonrpc":"2.0","result":"Hello, World!","id":42}

server.call(R"({"jsonrpc":"2.0","method":"greet","id":null})");              // null は通知
// ""（空。応答なし）
```

#### メンバー関数 {#jsonrpc-member-fn}

メンバー関数はメタデータに登録しないと公開されません。`glz::object` へ関数ポインターを渡します。

```cpp
struct calculator_t
{
   int value = 0;

   int get_value() { return value; }
   void set_value(int v) { value = v; }
   int add(int x) { return value += x; }
};

template <>
struct glz::meta<calculator_t>
{
   using T = calculator_t;
   static constexpr auto value = glz::object(
      &T::value,
      &T::get_value,
      &T::set_value,
      &T::add
   );
};

calculator_t calc{};
server.on(calc);

server.call(R"({"jsonrpc":"2.0","method":"get_value","id":1})");               // 引数なし
// {"jsonrpc":"2.0","result":0,"id":1}
server.call(R"({"jsonrpc":"2.0","method":"set_value","params":100,"id":2})");  // 引数あり。void は null を返す
// {"jsonrpc":"2.0","result":null,"id":2}
server.call(R"({"jsonrpc":"2.0","method":"add","params":50,"id":3})");
// {"jsonrpc":"2.0","result":150,"id":3}
```

メタデータがないときリフレクションで見つかるのはデータメンバーだけで、メンバー関数は見つかりません。

#### 静的な関数ポインター {#jsonrpc-static}

静的メンバー関数（や普通の関数ポインター）も公開できます。API らしい窓口を作るときに使えます。

```cpp
struct my_api_t
{
   struct Greet
   {
      static constexpr std::string_view name = "greet";            // 公開する名前
      static std::string method() { return "Hello, World!"; }
   };

   struct Add
   {
      static constexpr std::string_view name = "add";
      static int method(int value) { return value + 10; }
   };

   struct glaze  // クラスの中に書くメタデータ
   {
      static constexpr auto value = glz::object(
         Greet::name, &Greet::method,   // 名前と関数ポインターを対にする
         Add::name, &Add::method
      );
   };
};

my_api_t api{};
server.on(api);

server.call(R"({"jsonrpc":"2.0","method":"greet","id":1})");
// {"jsonrpc":"2.0","result":"Hello, World!","id":1}
server.call(R"({"jsonrpc":"2.0","method":"add","params":5,"id":2})");
// {"jsonrpc":"2.0","result":15,"id":2}
```

関数ポインターが扱える形は 3 つです。引数なし（`static std::string method()`）は直接呼びます。引数 1 つ（`static int method(int x)`）は `params` を渡します。戻り値なし（`static void method(int x)`）は応答に `null` を返します。**引数が 2 つ以上の関数ポインターは扱えません。** 複数の値を渡したいときは構造体 1 つにまとめます。

#### サービスの組み合わせ {#jsonrpc-compose}

`on()` を何度も呼べば 1 つの registry に複数のサービスを登録できます。各サービスのメンバーのエンドポイントは全部登録されますが、ルートは最後に登録したサービスを映します。ルートで全部をまとめた見え方にするには、REPE と同じく `glz::merge` を使います。

```cpp
struct sensors_t { double temperature = 25.0; double humidity = 60.0; };
struct settings_t { int refresh_rate = 100; std::string mode = "auto"; };

sensors_t sensors{};
settings_t settings{};

auto merged = glz::merge{sensors, settings};            // 束ねる

glz::registry<glz::opts{}, glz::JSONRPC> server{};
server.on(merged);

server.call(R"({"jsonrpc":"2.0","method":"temperature","id":1})");
// {"jsonrpc":"2.0","result":25.0,"id":1}
server.call(R"({"jsonrpc":"2.0","method":"refresh_rate","id":2})");
// {"jsonrpc":"2.0","result":100,"id":2}
server.call(R"({"jsonrpc":"2.0","method":"","id":3})");  // ルートは全部を束ねた見え方
// {"jsonrpc":"2.0","result":{"temperature":25.0,"humidity":60.0,"refresh_rate":100,"mode":"auto"},"id":3}
```

束ねたルート（`""`）への書き込みはエラーです。個々のメンバーのパスは書き込めます。

#### スレッド安全 {#jsonrpc-thread}

ほかの registry と同じく、JSON-RPC の registry も読み書きで鍵を取りません。スレッド安全は使う側の責任です。`std::atomic<T>` や `glz::async_string` のようなスレッド安全な型を使います。

### 型つきのクライアントとサーバー {#jsonrpc-typed}

コンパイル時にメソッド名・引数の型・結果の型を宣言する版です。サーバーとクライアントの両方を同じ宣言から作れます。公式の完全な例はソースの `examples/json-rpc.cpp` にあります（このサイトでは確認していません）。まず、引数と結果の型を用意します。

```cpp
struct foo_params
{
   int foo_a{};
   std::string foo_b{};
};

struct foo_result
{
   bool foo_c{};
   std::string foo_d{};
   auto operator<=>(const foo_result&) const = default;  // 比較できるようにする（応答の確認で使う）
};

struct bar_params
{
   int bar_a;
   std::string bar_b;
};

struct bar_result
{
   bool bar_c{};
   std::string bar_d{};
   auto operator<=>(const bar_result&) const = default;
};

namespace rpc = glz::rpc;
```

サーバーとクライアントは同じ形のメソッド宣言 `rpc::method<"名前", 引数, 結果>` を並べて作ります。

```cpp
int main() {
    rpc::server<rpc::method<"foo", foo_params, foo_result>,
                rpc::method<"bar", bar_params, bar_result>>
       server;                                  // サーバー側。宣言したメソッドだけ受ける
    rpc::client<rpc::method<"foo", foo_params, foo_result>,
                rpc::method<"bar", bar_params, bar_result>>
       client;                                  // クライアント側。同じ宣言を使う
```

サーバーにはメソッドごとにずっと生きるコールバックを 1 つ登録します。結果かエラーを返します。

```cpp
    server.on<"foo">([](foo_params const& params) -> glz::expected<foo_result, glz::rpc::error> {
        // params.foo_a・params.foo_b で要求の引数を読める
        if( params.foo_a != 0)
           return foo_result{.foo_c = true, .foo_d = "new world"};   // 成功
        else
        // エラーを返すこともできる
           return glz::unexpected{rpc::error{rpc::error_e::server_error_lower, {}, "my error"}};
    });
    server.on<"bar">([](bar_params const& params) {
        return bar_result{.bar_c = true, .bar_d = "new world"};      // エラーを返さない書き方も可
    });
```

クライアントは要求ごとにコールバックを渡します。要求の文字列と登録できたかどうかを返します。

```cpp
    std::string uuid{"42"};   // 要求の id（文字列でも整数でもよい）
    auto [request_str, inserted] = client.request<"foo">(
            uuid,
            foo_params{.foo_a = 1337, .foo_b = "hello world"},
            [](glz::expected<foo_result, rpc::error> value, rpc::id_t id) -> void {
        // value に結果かエラー、id に要求の id が入る
    });
    // request_str は次の文字列
    // {"jsonrpc":"2.0","method":"foo","params":{"foo_a":1337,"foo_b":"hello world"},"id":"42"}
    // これを自分の通信路でサーバーへ送る
```

通信路は Glaze が持ちません。文字列を送る方法は自分で用意します。タイムアウトは自分のイベントループで管理します。要求の管理表から id を消せば、コールバックは呼ばれなくなります。

```cpp
    auto timeout = [uuid, &client]() {
        decltype(auto) map = client.get_request_map<"foo">();  // "foo" の未応答の要求の表
        if (map.contains(uuid))
            map.erase(uuid);                                   // 待つのをやめる
    };
    timeout();
```

サーバー側で要求を処理して応答の文字列を得ます。要求の文字列はバッチを含むことがあるので、応答は文字列で返ります。通知（`id` なし）には応答を作りません。

```cpp
    std::string response = server.call(request_str);   // 要求を処理して応答の文字列を得る
    // 応答を自分で組み立てたいときは、
    // auto response_vector = server.call<decltype(server)::raw_call_return_t>("...");
    // std::string response = glz::write_json(response_vector);

    assert(response ==
         R"({"jsonrpc":"2.0","result":{"foo_c":true,"foo_d":"new world"},"id":"42"})");
```

最後に、応答をクライアントへ渡します。対応する要求のコールバックが呼ばれ登録は自動で消えます。

```cpp
    client.call(response);          // コールバックが呼ばれ、要求の登録が消える
    auto err = client.call(response);  // 同じ応答をもう一度渡すと、id が表にないので内部エラーになる
}
```

この実装は jbbjarnason さんによるものです。

## REPE と JSON-RPC の変換 {#convert}

REPE のメッセージ（本体が JSON のもの）と JSON-RPC 2.0 のメッセージを、行き来して変換する関数があります。REPE のサーバーを JSON-RPC のクライアントから使ったり既存の JSON-RPC の仕組みに組み込んだり、JSON-RPC のツールで REPE の実装を試したりできます。

```cpp
#include "glaze/rpc/repe/repe_to_jsonrpc.hpp"
```

変換する関数は 4 つです（公式のまとめにある表記）。REPE から JSON-RPC へは `to_jsonrpc_request()` と `to_jsonrpc_response()`、JSON-RPC から REPE へは `from_jsonrpc_request()` と `from_jsonrpc_response()` です。エラーコードの対応・ID の扱い・通知の対応を備えエラーコードの対応は一定時間で引けます。

### REPE から JSON-RPC へ {#to-jsonrpc}

`std::string to_jsonrpc_request(const message& msg)` は REPE の要求を JSON-RPC の要求の文字列にします。

```cpp
repe::message msg{};
msg.query = "/add";                                  // メソッド名。先頭の / はあってもなくてもよい
msg.body = R"([1,2,3])";                             // JSON の引数
msg.header.id = 42;                                  // 要求の id
msg.header.body_format = repe::body_format::JSON;    // 本体は JSON でなければならない
msg.header.notify = false;                           // false が要求、true が通知

std::string jsonrpc_request = repe::to_jsonrpc_request(msg);
// {"jsonrpc":"2.0","method":"add","params":[1,2,3],"id":42}
```

`std::string to_jsonrpc_response(const message& msg)` は REPE の応答を JSON-RPC の応答にします。成功とエラーで形が変わります。

```cpp
// 成功の応答
repe::message success_msg{};
success_msg.body = R"({"result":"success"})";
success_msg.header.id = 42;
success_msg.header.body_format = repe::body_format::JSON;
success_msg.header.ec = glz::error_code::none;       // エラーなし

std::string jsonrpc_response = repe::to_jsonrpc_response(success_msg);
// {"jsonrpc":"2.0","result":{"result":"success"},"id":42}

// エラーの応答
repe::message error_msg{};
error_msg.body = "Method not found";                 // 本体はエラーの文面
error_msg.header.id = 42;
error_msg.header.body_format = repe::body_format::UTF8;
error_msg.header.ec = glz::error_code::method_not_found;

std::string jsonrpc_error = repe::to_jsonrpc_response(error_msg);
// {"jsonrpc":"2.0","error":{"code":-32601,"message":"Method not found","data":"Method not found"},"id":42}
```

### JSON-RPC から REPE へ {#from-jsonrpc}

`expected<message, std::string> from_jsonrpc_request(std::string_view json_request)` は JSON-RPC の要求を REPE のメッセージにします。

```cpp
std::string jsonrpc = R"({"jsonrpc":"2.0","method":"add","params":[1,2,3],"id":42})";

auto msg = repe::from_jsonrpc_request(jsonrpc);
if (msg.has_value()) {
    // msg->query == "/add"
    // msg->body == "[1,2,3]"
    // msg->header.id == 42
    // msg->header.body_format == repe::body_format::JSON
}
```

要求は JSON-RPC 2.0 が求める 2 つのメンバーを両方持たなければなりません。`jsonrpc` か `method` がない要求と `2.0` 以外の版を名乗る要求は、変換されずに拒否されます。`{"method":"add","id":1}` は `Missing 'jsonrpc' member`、`{"jsonrpc":"1.0","method":"add","id":1}` は `Unsupported 'jsonrpc' version: "1.0"`、`{"jsonrpc":"2.0","id":1}` は `Missing 'method' member` です。

拒否するのはそうしないと変換が間違った向きに無損失になるからです。`method` が抜けた要求をそのまま query `"/"` にすると、出てきた REPE のメッセージが、クライアントが本当にそう頼んだものと区別できなくなります。エラーになるのは**ないとき**だけで、明示した `"method":""` は query `"/"` に変換されます。

`expected<message, std::string> from_jsonrpc_response(std::string_view json_response)` は JSON-RPC の応答を REPE のメッセージにします。

```cpp
// 成功の応答
std::string jsonrpc_success = R"({"jsonrpc":"2.0","result":{"value":42},"id":10})";

auto success = repe::from_jsonrpc_response(jsonrpc_success);
if (success.has_value()) {
    // success->header.id == 10
    // success->header.ec == glz::error_code::none
    // success->body に {"value":42} が入る
}

// エラーの応答
std::string jsonrpc_error = R"({"jsonrpc":"2.0","error":{"code":-32601,"message":"Method not found","data":"Details"},"id":42})";

auto error = repe::from_jsonrpc_response(jsonrpc_error);
if (error.has_value()) {
    // error->header.id == 42
    // error->header.ec == glz::error_code::method_not_found
    // error->body == "Details"
}
```

### エラーコードの対応 {#convert-errors}

| REPE のエラー | JSON-RPC のエラー | コード |
| --- | --- | --- |
| `error_code::none` | `error_e::no_error` | 0 |
| `parse_error`・`syntax_error` | `error_e::parse_error` | -32700 |
| `invalid_header`・`version_mismatch` | `error_e::invalid_request` | -32600 |
| `method_not_found` | `error_e::method_not_found` | -32601 |
| そのほか | `error_e::internal` | -32603 |

### 通知と ID {#convert-notify}

REPE の通知（`notify = true` のメッセージ）は、JSON-RPC の通知（`id` が null の要求）に変換されます。

```cpp
repe::message notification{};
notification.query = "/notify";
notification.body = R"({"message":"hello"})";
notification.header.notify = true;                  // 応答を求めない

std::string jsonrpc = repe::to_jsonrpc_request(notification);
// {"jsonrpc":"2.0","method":"notify","params":{"message":"hello"},"id":null}
```

REPE の ID は `uint64_t` で、JSON-RPC の ID は文字列・数値・null です。変換の規則は 3 つです。数値の ID はそのまま対応します。数字だけの文字列（`"123"`）は数値として読みます。数字以外の文字列は**ハッシュして** REPE の ID を作ります。

```cpp
// 数字だけの文字列の ID
std::string jsonrpc = R"({"jsonrpc":"2.0","method":"test","params":[],"id":"999"})";
auto msg = repe::from_jsonrpc_request(jsonrpc);
// msg->header.id == 999

// 数字以外の文字列の ID
std::string jsonrpc2 = R"({"jsonrpc":"2.0","method":"test","params":[],"id":"test-123"})";
auto msg2 = repe::from_jsonrpc_request(jsonrpc2);
// msg2->header.id == hash("test-123")
```

ハッシュしたあとの ID から元の文字列は取り戻せません。文字列の ID を使うクライアントを橋渡しするなら応答の側で元の ID に戻す対応表を自分で持ちます（これは公式の文書にはなく、このページの筆者の補足です）。

### 変換の条件 {#convert-requirements}

REPE のメッセージの本体は JSON-RPC の要求へ変換するときは JSON 形式、応答へ変換するときは JSON か UTF8 形式であるべきです。REPE の要求の query はメソッド名として扱われます（先頭の `/` は省略できます）。JSON-RPC の要求は `jsonrpc` と `method` を持つ必要があります。

### 橋渡しの例 {#convert-bridge}

JSON-RPC のクライアントの要求を REPE のサーバーで処理して、応答を JSON-RPC へ戻します。

```cpp
#include "glaze/rpc/repe/repe_to_jsonrpc.hpp"

// JSON-RPC のクライアントから要求を受け取る
std::string jsonrpc_request = R"({"jsonrpc":"2.0","method":"add","params":[1,2,3],"id":42})";

auto repe_request = repe::from_jsonrpc_request(jsonrpc_request);   // REPE へ変換

if (repe_request.has_value()) {
    repe::message repe_response = process(repe_request.value());   // REPE のサーバーで処理（自前の関数）

    std::string jsonrpc_response = repe::to_jsonrpc_response(repe_response);  // JSON-RPC へ戻す
}
```

## REPE のプラグイン {#plugin}

動的に読み込む DLL・共有ライブラリで、`glz::registry` と `glz::asio_server` につながるプラグインを作る仕組みです。プラグインをホストのアプリとは別にコンパイルできます。

プラグインを使った RPC の仕組みには、5 つのことが要ります。コンパイラーやその版が違っても動く **ABI の安定**。C++ の ABI の問題を避けた**単純な C のインターフェース**。既存の REPE の道具である `glz::registry` との連携。サーバーのハンドラーから同時に呼ばれても大丈夫な**スレッド安全**。プラグインの資源を整えて始めきれいに終える**生存期間の管理**です。

```cpp
// C のインターフェース（Glaze に依存しない）
#include "glaze/rpc/repe/plugin.h"

// glz::registry でプラグインを書くための C++ の補助
#include "glaze/rpc/repe/plugin_helper.hpp"
```

### C のインターフェース（plugin.h） {#plugin-c}

C のヘッダーは ABI が変わらないプラグインの約束事を定義します。C++ にも Glaze にも依存しないので、プラグインの実装もホストのアプリも使えます。

版は `#define REPE_PLUGIN_INTERFACE_VERSION 3` です。インターフェースが変わるとこの数字が上がります。プラグインとホストは使う前に互換性を確かめます。版は構造体の中ではなく単独の関数 `repe_plugin_interface_version()` から取ります。ホストが `repe_plugin_data` 構造体の配置を読み解く**前に**、版を確かめるためです。

型は 3 つです。

```c
// 要求・応答のデータを渡す ABI の安定したバッファ
typedef struct repe_buffer {
    const char* data;    // 先頭
    uint64_t size;       // バイト数
} repe_buffer;

// プラグインの操作の結果コード
typedef enum repe_result {
    REPE_OK = 0,
    REPE_ERROR_INIT_FAILED = 1,
    REPE_ERROR_ALREADY_INITIALIZED = 2
} repe_result;

// プラグインの情報
typedef struct repe_plugin_data {
    const char* name;       // プラグイン名（例 "calculator"）
    const char* version;    // 版（例 "1.0.0"）
    const char* root_path;  // RPC のパスの接頭辞（例 "/calculator"）
} repe_plugin_data;
```

プラグインは次の 3 つの記号を **C のリンケージで**エクスポートしなければなりません。

```c
// 互換性の確認用の版（ABI の安全のため単独の関数）
uint32_t repe_plugin_interface_version(void);

// プラグインの情報（静的な構造体へのポインターを返す）
const repe_plugin_data* repe_plugin_info(void);

// 要求の処理
repe_buffer repe_plugin_call(const char* request, uint64_t request_size);
```

`repe_plugin_info()` が返すポインターはプラグインが生きているあいだずっと有効でなければなりません。ファイルスコープの静的な変数を返すのが推奨の形です。

```c
static const repe_plugin_data plugin_info = {
    .name = "calculator",
    .version = "1.0.0",
    .root_path = "/calculator"
};

const repe_plugin_data* repe_plugin_info(void) {
    return &plugin_info;
}
```

次の 2 つは不要なら NULL でも構いません。

```c
repe_result repe_plugin_init(void);   // プラグインの初期化
void repe_plugin_shutdown(void);      // アンロードの前の資源の解放
```

### C++ の補助（plugin_helper.hpp） {#plugin-helper}

`glz::registry` でプラグインを書くための補助です。

スレッドごとの応答バッファ `inline thread_local std::string plugin_response_buffer;` があります。必要に応じて伸びスレッドが生きているあいだは縮みません。

`plugin_error_response` は整形した REPE のエラー応答を作ります。

```cpp
namespace glz::repe {
    void plugin_error_response(
        error_code ec,            // 応答に入れるエラー番号
        std::string_view error_msg,  // 本体に入れる人間向けの文面
        uint64_t id = 0           // 要求の id を返す。既定は 0
    );
}
```

応答は `plugin_response_buffer` に書かれます。内部ではゼロコピーのエラー符号化 `encode_error_buffer` を使います。

`plugin_call` は REPE の要求をゼロコピーの API で registry へ回すテンプレート関数です。

```cpp
namespace glz::repe {
    template <typename Registry>
    repe_buffer plugin_call(
        Registry& registry,         // 呼び出し先の glz::registry<>
        const char* request,        // 生の REPE の要求
        uint64_t request_size       // 要求の大きさ
    );
}
```

戻り値は `plugin_response_buffer` を指す `repe_buffer` です。プラグインの初期化は呼び出しの前に `repe_plugin_init` で済ませます。`plugin_call` の前に初期化されていることはプラグイン自身が保証します。

内部は registry の span 版の呼び出し `registry.call(std::span<const char>{request, request_size}, plugin_response_buffer);` です。要求の query と body は元のバッファを指すビューのままで、応答はプラグインのスレッドごとのバッファへ直接書かれます。エラーの扱いは 3 つで解析の失敗は `error_code::parse_error`、registry の呼び出しの例外は捕まえてエラー応答にします。存在しないエンドポイントは `error_code::method_not_found` です。

### プラグインの実装例 {#plugin-impl}

計算機のプラグインです。公開するクラスとメタデータを用意します。`glz::registry` が扱える関数の引数は 0 個か 1 個です。

```cpp
#include <glaze/rpc/repe/plugin_helper.hpp>
#include <mutex>

struct calculator_api {
    double value = 0.0;
    double get_value() { return value; }
    void set_value(double v) { value = v; }
    double increment() { return ++value; }
};

template <>
struct glz::meta<calculator_api> {
    using T = calculator_api;
    static constexpr auto value = object(
        &T::value, &T::get_value, &T::set_value, &T::increment
    );
};
```

内部の状態と 1 回だけの初期化を無名名前空間に置きます。

```cpp
namespace {
    calculator_api api_instance;       // 公開するオブジェクトの本体
    glz::registry<> internal_registry; // プラグイン内の registry
    std::once_flag init_flag;          // 初期化を 1 回に絞る

    void ensure_initialized() {
        std::call_once(init_flag, []() {
            // "/calculator" の下へ登録する。ホストの root_path と合わせる
            internal_registry.on<glz::root<"/calculator">>(api_instance);
        });
    }
}

// ファイルスコープの静的なプラグイン情報（ロードの時点で初期化される）
static const repe_plugin_data plugin_info = {
    "calculator",   // 名前
    "1.0.0",        // 版
    "/calculator"   // パスの接頭辞
};
```

エクスポートする関数は `extern "C"` で書きます。

```cpp
extern "C" {
    // 必須：ABI の互換性の確認用の版
    uint32_t repe_plugin_interface_version() {
        return REPE_PLUGIN_INTERFACE_VERSION;
    }

    // 必須：プラグインの情報
    const repe_plugin_data* repe_plugin_info() {
        return &plugin_info;
    }

    // 任意：明示的な初期化
    repe_result repe_plugin_init() {
        try {
            ensure_initialized();
            return REPE_OK;
        }
        catch (...) {
            return REPE_ERROR_INIT_FAILED;   // 例外を C の世界へ出さない
        }
    }

    // 任意：アンロードの前の後始末
    void repe_plugin_shutdown() {
        // 持っている資源をここで解放する
    }

    // 必須：要求の処理
    repe_buffer repe_plugin_call(const char* request, uint64_t request_size) {
        ensure_initialized();  // 呼ばれる前に初期化されていることを、プラグイン側で保証する
        return glz::repe::plugin_call(internal_registry, request, request_size);
    }
}
```

### ホスト側の例（POSIX） {#plugin-host}

ホストは共有ライブラリを `dlopen` で開き記号を `dlsym` で引きます。プラグインの情報と関数ポインターを持つ構造体を用意します。

```cpp
#include <glaze/rpc/repe/plugin.h>
#include <dlfcn.h>
#include <optional>
#include <string>

struct loaded_plugin {
    std::string name;
    std::string version;
    std::string root_path;
    void* handle = nullptr;

    // 関数ポインター
    uint32_t (*interface_version_fn)(void) = nullptr;
    const repe_plugin_data* (*info_fn)(void) = nullptr;
    repe_result (*init_fn)(void) = nullptr;
    void (*shutdown_fn)(void) = nullptr;
    repe_buffer (*call_fn)(const char*, uint64_t) = nullptr;

    ~loaded_plugin() {
        if (handle) {
            if (shutdown_fn) shutdown_fn();   // 後始末を呼んでから
            dlclose(handle);                  // アンロードする
        }
    }

    repe_buffer call(const char* req, uint64_t size) const {
        return call_fn(req, size);
    }
};
```

読み込みの関数です。必須の記号が揃っているか版が合うかを情報の構造体に触る**前**に確かめます。

```cpp
std::optional<loaded_plugin> load_plugin(const std::string& path) {
    loaded_plugin plugin;

    plugin.handle = dlopen(path.c_str(), RTLD_NOW | RTLD_LOCAL);   // 開く
    if (!plugin.handle) {
        return std::nullopt;
    }

    // 必須の記号を引く
    plugin.interface_version_fn =
        (uint32_t(*)(void))dlsym(plugin.handle, "repe_plugin_interface_version");
    plugin.info_fn =
        (const repe_plugin_data*(*)(void))dlsym(plugin.handle, "repe_plugin_info");
    plugin.call_fn =
        (repe_buffer(*)(const char*, uint64_t))dlsym(plugin.handle, "repe_plugin_call");

    // 任意の記号（NULL でもよい）
    plugin.init_fn =
        (repe_result(*)(void))dlsym(plugin.handle, "repe_plugin_init");
    plugin.shutdown_fn =
        (void(*)(void))dlsym(plugin.handle, "repe_plugin_shutdown");

    // 必須の記号が揃っているか
    if (!plugin.interface_version_fn || !plugin.info_fn || !plugin.call_fn) {
        return std::nullopt;
    }

    // 構造体に触る前に、版を確かめる
    if (plugin.interface_version_fn() != REPE_PLUGIN_INTERFACE_VERSION) {
        return std::nullopt;
    }

    // ここで初めて、情報の構造体へ安全に触れる
    const repe_plugin_data* info = plugin.info_fn();
    if (!info || !info->name || !info->root_path) {
        return std::nullopt;
    }

    plugin.name = info->name;
    plugin.version = info->version ? info->version : "";
    plugin.root_path = info->root_path;

    // 初期化の関数があれば呼ぶ
    if (plugin.init_fn) {
        if (plugin.init_fn() != REPE_OK) {
            return std::nullopt;
        }
    }

    return plugin;
}
```

### asio_server につなぐ {#plugin-server}

サーバーの `call` ハンドラーをプラグインへの振り分けに使います。

```cpp
#include <glaze/ext/glaze_asio.hpp>
#include <glaze/rpc/repe/plugin.h>

int main() {
    std::vector<loaded_plugin> plugins;

    if (auto plugin = load_plugin("./plugins/libcalculator.so")) {  // プラグインを読み込む
        plugins.push_back(std::move(*plugin));
    }

    glz::asio_server server{};
    server.port = 8080;

    // 自前の call ハンドラーで、プラグインへ回す（ゼロコピーの形）
    server.call = [&](std::span<const char> request, std::string& response_buffer) {
        auto parse_result = glz::repe::parse_request(request);  // 経路のために query を見る
        if (!parse_result) {
            glz::repe::encode_error_buffer(
                glz::error_code::parse_error,
                response_buffer,
                "Failed to parse request"
            );
            return;
        }

        const auto& req = parse_result.request;

        for (const auto& plugin : plugins) {
            if (req.query.starts_with(plugin.root_path)) {          // 接頭辞が合うプラグインへ
                auto result = plugin.call(request.data(), request.size());  // 生の要求を渡す
                response_buffer.assign(result.data, result.size);   // 応答を自分のバッファへ写す
                return;
            }
        }

        glz::repe::response_builder resp{response_buffer};
        resp.reset(req);
        resp.set_error(glz::error_code::method_not_found, "No plugin registered for path");
    };

    server.run();
}
```

### スレッド安全とプラットフォーム {#plugin-thread}

`plugin_response_buffer` は `thread_local` です。スレッドごとに独立したバッファがあるので、別々のスレッドからの同時の呼び出しは安全です。バッファは**同じスレッドでの**次の `plugin_call` か `plugin_error_response` の呼び出しまで有効です。返ってきた `repe_buffer` のポインターをあとで使うために取っておいてはいけません。次の呼び出しで上書きされます。

`glz::registry` 自身は内部で鍵を取りません。プラグインの状態に並行にアクセスできるなら単純な値には `std::atomic`、文字列には `glz::async_string` を使い複雑な状態は自分で同期します。

共有ライブラリは Linux と macOS が `dlopen()`・`dlsym()`・`dlclose()`、Windows が `LoadLibrary()`・`GetProcAddress()`・`FreeLibrary()` で扱います。名前は Linux が `lib<名前>.so`、macOS が `lib<名前>.dylib`、Windows が `<名前>.dll` です。

C のヘッダー `plugin.h` は C99、C++ の補助は C++23（Glaze と同じ）です。プラットフォームは Linux・macOS・Windows です。`plugin.h` に依存はなく `plugin_helper.hpp` は Glaze のヘッダーが要ります。

## よくあるミス

??? failure "自前の call ハンドラーが、バッファの端でクラッシュする"
    **原因**: `read_params` に素の `glz::opts{}` を渡した。`null_terminated` が有効なので末尾に `'\0'` がない要求のバッファの終わりを越えて読む。
    **対処**: `glz::registry_read_opts<glz::opts{}>` を渡す。

??? failure "通知に応答を返して、接続の対応がずれる"
    **原因**: 通知は応答しない決まりなのに、`read_params` が `false` を返したあとでエラー応答を自分で書いた。クライアントは通知の返事を読まないので、次の呼び出しの答えとして受け取る。
    **対処**: `false` なら何も書かずに戻る。応答のバッファを調べる処理は空である場合を考える。

??? failure "古い read_params の判定が、反対の意味になる"
    **原因**: 戻り値がバイト数から `bool` に変わったのに、`== 0` で失敗を見分ける書き方を残した。コンパイルは通る。
    **対処**: `if (!glz::repe::read_params<Opts>(params, state)) { return; }` に直す。

??? failure "書き込みのあとにメンバーへのポインターが壊れる"
    **原因**: 成功した書き込みは、値のコピーを元へ戻すのでメンバー全部が新しい記憶域になる。
    **対処**: ポインターや参照、ビューを書き込みをまたいで持たない。

??? failure "束ねたルートへ書き込めない"
    **原因**: `glz::merge` したルート（`""`）は読み出し専用。
    **対処**: `/temperature` のようにメンバーごとのパスへ書く。

??? failure "複数のスレッドで registry を使うと値が壊れる"
    **原因**: registry は鍵を取らない。
    **対処**: `std::atomic` や `glz::async_string` を登録する。複雑な状態は自分で鍵を取る。

??? failure "バッチが丸ごとエラーになる"
    **原因**: 応答の合計が `max_batch_response_size`（既定 16 MiB）を超えた。途中の配列は返らない。
    **対処**: 正当なバッチなら上限を上げる。悪意のあるバッチを止めたいなら下げる。

## これだけ覚える

- クラスは `registry.on(obj)` で公開。REPE・JSON-RPC・REST は同じ registry の 3 つの入口。
- registry は鍵を取らない。スレッドの安全は自分で守る。書き込みは全部成功か何も変わらない。
- 自前の呼び出し処理では `read_params` に `registry_read_opts` を渡し、`false` なら何も書かずに戻る。
- JSON-RPC はクラスの公開なら registry 版、クライアントが要るなら型つき版。
- バッチの応答には上限がある（`max_batch_response_size`）。
- REPE と JSON-RPC は `repe_to_jsonrpc.hpp` で行き来できる。

## 関連ページ

- [Glaze](glaze.md)
- [Glaze：RPC・HTTP・性能](glaze-network.md)
- [Glaze：HTTP サーバーとクライアント](glaze-http.md)
- [Glaze：JSON の詳細](glaze-json.md)
- [Glaze：ほかの形式](glaze-formats.md)

## 参考資料

Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>、v9.1.0 の時点）の次の文書を全部読んで書きました。

- `docs/rpc/repe-rpc.md`、`docs/rpc/repe-buffer.md`、`docs/rpc/repe-plugin.md`
- `docs/rpc/jsonrpc-registry.md`、`docs/rpc/json-rpc.md`
- `docs/rpc/repe-jsonrpc-conversion.md`、`docs/rpc/repe-jsonrpc-summary.md`
- `docs/networking/asio-setup.md`（ASIO の節だけ参照）

REPE の仕様そのもの（<https://github.com/stephenberry/repe>）と JSON-RPC 2.0 の仕様は読んでいません。ヘッダーの 48 バイトの内訳や `body_format` の全部の値は、このページでは解説していません。`asio_client` の使い方、型つき版の `examples/json-rpc.cpp` の全体、`glz::async_string` の中身も読めていません。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。「ハッシュした ID を元に戻す対応表を持つ」の一文だけは、公式にない筆者の補足です。
