---
title: Glaze：RPC・HTTP・性能
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze：RPC・HTTP・性能

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/glaze.hpp>`
</div>

[Glaze](glaze.md) は JSON や BEVE を読み書きするだけのライブラリではありません。同じ構造体の定義のままネットワークの向こうの関数を呼ぶ（RPC）、HTTP のサーバーとクライアントを作る WebSocket で双方向に話す、DLL の境界をまたいでデータにアクセスする、といった範囲まで広がっています。

ネットワークへ出ると悩みが 2 つ増えます。1 つは**信頼できない入力**です。相手が送ってくるバイト列が壊れているか悪意を持っているかもしれません。もう 1 つは**大きなデータ**です。ファイルが巨大で全部をメモリへ載せられない場面があります。このページではその 2 つ（安全性とストリーム）を扱い残りの話題は、専用のページへ案内します。

公式ドキュメントの `security.md` と `streaming.md` を全部読んで書いています。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。

!!! tip "ポイント"
    - 信頼できない入力にはまず**入力の大きさをネットワークの層で制限する**。Glaze に渡す前に弾く。
    - BEVE などのバイナリ形式では、長さの宣言をメモリの確保の**前に**、残りのバッファの大きさと照合する。嘘の宣言は `invalid_length`。
    - さらに厳しくするなら `max_string_length`・`max_array_size`・`max_map_size`、または `glz::max_length<>`。
    - 生ポインターの確保は既定で禁止。`allocate_raw_pointers` は必要なときだけ。
    - 大きなファイルは `istream_buffer` / `ostream_buffer` で、窓（既定 64 KB）ごとに読み書きする。
    - ストリームの窓は**文書ではなく、最大の 1 つの値**が入る大きさが要る。

## このシリーズのページ {#pages}

Glaze のネットワークまわりは量が多いので、ページを分けています。

| ページ | 内容 |
| --- | --- |
| [Glaze：RPC（REPE・JSON-RPC）](glaze-rpc.md) | 関数を呼び合う仕組み。REPE と JSON-RPC、プラグイン |
| [Glaze：HTTP サーバー](glaze-http.md) | ルーター、ミドルウェア、TLS、REST |
| [Glaze：HTTP クライアント](glaze-http-client.md) | 接続プール、再試行、URL の道具 |
| [Glaze：WebSocket](glaze-websocket.md) | サーバーとクライアント |
| [Glaze：性能・サイズ・補助の道具](glaze-perf.md) | SIMD、最適化レベル、スレッドプール、記録、計測 |
| [Glaze：共有ライブラリのインターフェース](glaze-interfaces.md) | DLL の境界をまたぐアクセス |
| [Glaze：JSON Patch と Merge Patch](glaze-patch.md) | JSON の差分 |

全体の位置づけを図にします。下の層（安全性とストリーム）はどの通信の方式でも共通で効きます。

<svg class="fig flow" viewBox="0 0 720 250" role="img" aria-label="自分のクラスを registry に登録し REPE・JSON-RPC・REST の 3 つの入口で公開する構造"><defs><marker id="gnA" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">クラスを registry に登録して 3 つの入口で公開する</text><rect x="16" y="70" width="170" height="70" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="101.0" y="102.0" text-anchor="middle" style="font-size:13px;font-weight:600">自分のクラス</text><text x="101.0" y="119.0" text-anchor="middle" style="font-size:11px">メンバー変数・関数</text><rect x="250" y="70" width="170" height="70" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="335.0" y="102.0" text-anchor="middle" style="font-size:13px;font-weight:600">glz::registry</text><text x="335.0" y="119.0" text-anchor="middle" style="font-size:11px">名前（パス）→ 呼び出し</text><line x1="186" y1="105" x2="250" y2="105" stroke="currentColor" stroke-width="2" marker-end="url(#gnA)"/><rect x="490" y="40" width="214" height="48" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="597.0" y="61.0" text-anchor="middle" style="font-size:13px;font-weight:600">REPE</text><text x="597.0" y="78.0" text-anchor="middle" style="font-size:11px">asio_server（TCP）</text><line x1="420" y1="105" x2="490" y2="64" stroke="currentColor" stroke-width="2" marker-end="url(#gnA)"/><rect x="490" y="100" width="214" height="48" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="597.0" y="121.0" text-anchor="middle" style="font-size:13px;font-weight:600">JSON-RPC 2.0</text><text x="597.0" y="138.0" text-anchor="middle" style="font-size:11px">文字列を渡すと文字列が返る</text><line x1="420" y1="105" x2="490" y2="124" stroke="currentColor" stroke-width="2" marker-end="url(#gnA)"/><rect x="490" y="160" width="214" height="48" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="597.0" y="181.0" text-anchor="middle" style="font-size:13px;font-weight:600">REST</text><text x="597.0" y="198.0" text-anchor="middle" style="font-size:11px">http_server に mount</text><line x1="420" y1="105" x2="490" y2="184" stroke="currentColor" stroke-width="2" marker-end="url(#gnA)"/><text x="360" y="220" text-anchor="middle" style="font-size:12px">同じクラスを、使う側の都合に合わせた 3 つの入口で公開できる。</text><text x="360" y="238" text-anchor="middle" style="font-size:12px">registry 自身は鍵を持たない。複数スレッドから触るならメンバー側で守る。</text></svg>

線形探索（`linear_search`）・`is_padded`・最適化レベル（`opts_size`）など速さと大きさの調整は、[性能・サイズ・補助の道具](glaze-perf.md)にまとめています。

## 安全性 {#security}

ネットワークから届いたデータは壊れているか悪意を持って作られているかもしれません。Glaze は信頼できないデータを読むことを前提に作られています。このページはその防御の仕組みと設定の勧めをまとめたものです。扱うのは**防御の側**で攻撃のやり方は扱いません。

### バイナリ形式の防御（BEVE・MessagePack・CBOR） {#security-binary}

#### メモリ爆弾（DoS）への備え {#memory-bomb}

BEVE のようなバイナリ形式は「このあとに何個の要素（何バイト）が続く」という**長さのヘッダー**を持ちます。悪意のある送り手はヘッダーに「10 億個」と書き実際のデータはほとんど付けずに送れます。防御がなければパーサーはその大きさで `resize()` を呼び使えるメモリを使い果たします。結果は 3 つです。メモリの枯渇、OS の OOM キラーによるプロセスの強制終了、サーバーが応答しなくなる DoS です。

Glaze は長さのヘッダーを**メモリを確保する前に**、残りのバッファの大きさと照合します。ヘッダーがバッファにある量より多くを主張していれば、その場で `error_code::invalid_length` で失敗します。

```cpp
// 例: 10 億個の文字列を主張する、悪意のあるバッファ
std::vector<std::string> result;
auto ec = glz::read_beve(result, malicious_buffer);
// ec.ec == glz::error_code::invalid_length
// 主張された 10 億個の文字列のためのメモリは、確保されない
```

照合の対象は 4 つです。文字列は長さが残りのバッファのバイト数を超えないこと。型つきの配列（数値・bool・文字列・複素数）は、要素数がバッファの大きさと照合されること。汎用の配列も同じです。マップとオブジェクトはエントリー数が照合されます。

保証の中身を型ごとに引く一覧にします。

| 型 | 検証 |
| --- | --- |
| `std::string` | 長さ ≤ 残りのバイト数 |
| `std::vector<T>`（数値） | 個数 × sizeof(T) ≤ 残りのバイト数 |
| `std::vector<bool>` | (個数 + 7) / 8 ≤ 残りのバイト数 |
| `std::vector<std::string>` | 個数 ≤ 残りのバイト数 |
| 汎用の配列 | 個数 ≤ 残りのバイト数 |

文字列の配列と汎用の配列は 1 つの要素が最低でも 1 バイトのヘッダーを持つので、個数が残りのバイト数を超えれば、必ず嘘だと分かります。

32 ビットのシステムでは 8 バイトの長さの符号化（2³⁰ を超える値）は `invalid_length` で拒否されます。32 ビットのメモリ空間では指せない大きさだからです。

#### 確保の上限を自分で決める {#alloc-limits}

バッファとの照合は「バッファにある以上は主張できない」というだけで、**本物の大きなデータ**には効きません。1 GB の正直な配列は通ります。もっと厳しく抑えたいなら読み込み中の文字列と配列の最大の大きさをコンパイル時のオプションで制限できます。

##### オプション全体に上限をかける {#limits-opts}

読み込みの全部の文字列と配列に上限をかけます。

```cpp
// 確保の上限を持つオプションを定義する
struct secure_opts : glz::opts
{
   uint32_t format = glz::BEVE;
   size_t max_string_length = 1024;    // 文字列は 1 KB まで
   size_t max_array_size = 10000;      // 配列は 10,000 要素まで
};

std::vector<std::string> data;
auto ec = glz::read<secure_opts{}>(data, buffer);
if (ec.ec == glz::error_code::invalid_length) {
    // 文字列か配列が、設定した上限を超えた
}
```

##### フィールドごとに上限をかける {#limits-field}

特定のフィールドだけには `glz::max_length` のラッパーを使います。

```cpp
struct UserInput
{
   std::string username;       // 制限したい
   std::string bio;            // 長くてもよい
   std::vector<int> scores;    // 制限したい
};

template <>
struct glz::meta<UserInput>
{
   using T = UserInput;
   static constexpr auto value = object(
      "username", glz::max_length<&T::username, 64>,   // 64 文字まで
      "bio", &T::bio,                                   // 制限なし
      "scores", glz::max_length<&T::scores, 100>       // 100 要素まで
   );
};
```

2 つの仕組みは一緒に働きます。1 つめは**バッファとの照合**で、バッファの大きさを超える主張を弾き常に有効です。2 つめは**確保の上限**で、自分が決めた上限を超える確保を弾き任意です。これで正当な大きなデータは受け入れつつ過剰なメモリの使用を防げます。

##### 実行時に上限を変える {#limits-context}

上限を実行時（利用者の権限や要求の種類）で変えたいなら `glz::context` を継承して、制約のフィールドを足します。

```cpp
struct secure_context : glz::context
{
   size_t max_string_length = 0;  // 0 は制限なし
   size_t max_array_size = 0;
   size_t max_map_size = 0;
};

// 利用者の種別で上限を変える
secure_context ctx;
if (user.is_premium()) {
   ctx.max_array_size = 100000;
} else {
   ctx.max_array_size = 1000;
}

std::vector<Item> items;
auto ec = glz::read<glz::opts{.format = glz::BEVE}>(items, buffer, ctx);
if (ec.ec == glz::error_code::invalid_length) {
   // 上限を超えた
}
```

実行時の制約は `if constexpr` で制約のフィールドの有無を見分けるので、基本の `glz::context` を使うときは**バイナリの追加の費用がありません**。

使い分けは決まった型の上限・`glz::meta` でのフィールドごとの上限ならコンパイル時（opts）、利用者・要求の種類・設定で変わる上限なら実行時（context）です。両方を併用できどちらかが上限を超えた値を弾きます。

#### ネットワークのアプリでの心得 {#network-practices}

1 つめは**入力の大きさを制限する**ことです。受け入れるメッセージの最大の大きさを Glaze へ渡す前のネットワークの層で決めます。

```cpp
constexpr size_t MAX_MESSAGE_SIZE = 1024 * 1024; // 1 MB の上限

void handle_message(const std::span<const std::byte> data) {
    if (data.size() > MAX_MESSAGE_SIZE) {
        // 大きすぎるメッセージは、解析の前に拒否する
        return;
    }

    MyStruct obj;
    auto ec = glz::read_beve(obj, data);
    if (ec) {
        // 解析のエラーを処理する
    }
}
```

2 つめは最大の大きさがコンパイル時に分かるなら `std::array` のような固定の大きさのコンテナを選ぶことです。3 つめは解析が成功したあとの業務上の検証に `glz::read_constraint` を使うことです。

```cpp
template <>
struct glz::meta<UserInput> {
    using T = UserInput;
    static constexpr auto value = object(
        "username", glz::read_constraint<&T::username, [](const auto& s) {
            return s.size() <= 64;                   // 64 文字以下だけ受け入れる
        }>
    );
};
```

HTTP サーバーの要求の本体・ヘッダー・WebSocket のメッセージの大きさの上限は、それぞれのページにあります（[HTTP サーバー](glaze-http.md#limits)、[HTTP クライアント](glaze-http-client.md#max_response_body_size)、[WebSocket](glaze-websocket.md#set_max_message_size)）。

#### 生ポインターの確保の安全 {#raw-pointer}

既定では Glaze は読み込み中に `nullptr` の生ポインターへメモリを確保しません。パーサーが `new` を呼んでもあとで解放する手段がなく、メモリリークになる種類の問題を防ぐためです。

```cpp
struct example { int x, y, z; };

std::vector<example*> vec;
auto ec = glz::read_beve(vec, buffer);
// ec.ec == glz::error_code::invalid_nullable_read（安全な既定）
```

生ポインターの確保が要るアプリは `allocate_raw_pointers = true` で有効にできます。

```cpp
struct alloc_opts : glz::opts {
   bool allocate_raw_pointers = true;
};

std::vector<example*> vec;
auto ec = glz::read<alloc_opts{}>(vec, buffer);
// 動くが、確保されたポインターを、自分で必ず delete する
for (auto* p : vec) delete p;
```

有効にしたら確保されたメモリの追跡と解放は、アプリの責任です。`std::unique_ptr` や `std::shared_ptr` なら Glaze が自動で安全に扱うので、そちらを勧めます。

実行時に切り替えたいときは（たとえば、データの出所を信頼できるかで）、独自のコンテキストを使います。

```cpp
struct secure_context : glz::context
{
   bool allocate_raw_pointers = false;
};

template <typename T>
T my_deserializer(const std::vector<std::byte>& buffer, bool is_trusted_source)
{
   T obj{};
   secure_context ctx;
   ctx.allocate_raw_pointers = is_trusted_source;   // 信頼できる出所のときだけ許す

   auto ec = glz::read<glz::opts{.format = glz::BEVE}>(obj, buffer, ctx);
   if (ec) {
      // エラーを処理する
   }
   return obj;
}
```

信頼のレベルに応じて安全の水準を変える読み込みを 1 つにまとめられます。ローカルのセーブファイルでは生ポインターの確保を許し、ネットワークのパケットでは禁止する、といった使い方です。

### 信頼できないバイナリを JSON に変換する {#security-convert}

`glz::beve_to_json`・`glz::cbor_to_json`・`glz::bson_to_json`・`glz::eetf_to_json`・`glz::jsonb_to_json` は受け取った文書を JSON のテキストへ変換します。

#### 文字列の中の制御文字 {#control-chars}

BEVE・CBOR・BSON・EETF は、文字列の中に制御文字（0x00〜1F）を持てます。JSON は持てません。悪意のあるまたは壊れたデータには JSON で表せないバイトが含まれうるので、そのまま書くと厳格なパーサーが拒否する文書ができます。

`\uXXXX` でエスケープすれば有効な JSON になりますが、別の問題が出ます。どのパーサーもその結果を受け入れるので、データの中の NUL が JSON を使う側へ素通しで届きます。埋め込まれた NUL は C の文字列を切り詰めログの行を分け 2 つのシステムが値の終わりの位置で食い違う原因になります。

Glaze は**変換を失敗させる**ことで防ぎます。短いエスケープのない制御文字は `error_code::invalid_control_character` を返します。壊れた文書も NUL を黙って先へ運ぶ文書も作られません。

```cpp
// 0x01 のバイトを含む BEVE の文字列
std::string json{};
auto ec = glz::beve_to_json(beve, json);
// ec.ec == glz::error_code::invalid_control_character
```

データが正当に制御のバイトを含むなら `escape_control_characters` で自分から選びます。Erlang のバイナリには生のバイトを JSON の文字列に出さない `binary_as_base64` が勧められます。詳しくは公式の `binary.md` の「String Escaping」の節にあります（読んでいません）。

#### 変換のそのほかの既定 {#convert-defaults}

`raw_string` と `unquoted` は無視されます。どちらも、JSON でない出力になるからです。UTF-8 は変換の途中では確かめません（`glz::jsonb_to_json` だけは確かめます）。JSON を読むときに確かめられそこでは `validate_utf8` が既定で有効です。

### JSON の安全 {#security-json}

JSON の読み込みの既定は 3 つの面で安全です。すべての解析がデータへアクセスする前に境界を確かめるので、バッファを超えて読みません。null の検査が必要な所で行われます。数値の解析はオーバーフローを扱います。

信頼できない出所から JSON を読むときの心得は、3 つあります。

1 つめは**再帰の深さが制限される**ことです。読み込み・読み飛ばし・形式の変換は入れ子を `max_recursive_depth_limit`（256 段）で打ち切り `error_code::exceeded_max_recursive_depth` を返します。深く入れ子にした入力でスタックがあふれることはありません。オブジェクトと配列はそれぞれ 1 段に数えます。たとえば、自分自身のベクターを持つ構造体は構造体の 128 段で上限に届きます。YAML の上限はもっと低く、`glz::yaml::max_yaml_recursive_depth`（64 段）です。YAML の 1 段は variant の読み込みの推測的なマップの探索を通るので、JSON の 1 段より数倍のスタックを使い同じスタックの内側に収めるには、早く止める必要があるからです。YAML でもシーケンスとマッピングが 1 段に数えられ底にあるスカラーは数えられません。正当にこれを超える構造はデータ構造を平らにします。

2 つめは**文字列の大きさを制限する**ことです。非常に大きな文字列は過剰なメモリを使うので、入力のバッファの大きさの制限で抑えます。

3 つめは**未知のキーの扱い**を決めることです。`error_on_unknown_keys = false` なら予期しないフィールドを無視します。`true`（既定）なら知らない構造のメッセージを拒否します。

```cpp
// 未知のキーを持つメッセージを拒否する（既定の挙動）
constexpr glz::opts strict_opts{.error_on_unknown_keys = true};

// 未知のキーを無視する
constexpr glz::opts lenient_opts{.error_on_unknown_keys = false};
```

### エラーの扱い {#security-errors}

信頼できないデータを解析したら、戻り値を**必ず**確かめます。失敗したらそのオブジェクトを使いません。

```cpp
auto ec = glz::read_beve(obj, buffer);
if (ec) {
    // 解析に失敗した。obj は使わない
    std::cerr << glz::format_error(ec, buffer) << '\n';
    return;
}
// ここから obj を安全に使える
```

悪意のある入力を示す可能性があるエラーコードは、4 つあります。`invalid_length` は長さが上限（バッファの大きさか設定した最大）を超えたこと。`unexpected_end` は解析の途中でバッファが切れたこと。`syntax_error` は不正なデータ構造か型の不一致。`parse_error` は期待する形式に合わない壊れたデータです。

### 脆弱性の報告 {#security-report}

Glaze の脆弱性を見つけたら、<https://github.com/stephenberry/glaze/issues> に issue を開いて、責任を持って報告するよう公式は求めています。

## ストリーム {#streaming}

大きなファイル（ゲームなら長いログ・大量のイベントの記録・大きなセーブデータ）を、全部メモリへ載せてから読む必要はありません。Glaze は一定のメモリで、任意の大きさのデータを読み書きする**ストリーム入出力**を持っています。

<svg class="fig flow" viewBox="0 0 720 230" role="img" aria-label="大きなファイルを 64 KB の窓で少しずつ読む流れ"><defs><marker id="gnB" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">ストリーム：窓を値と値の間で補充する</text><rect x="16" y="60" width="130" height="60" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="81.0" y="87.0" text-anchor="middle" style="font-size:13px;font-weight:600">ファイル</text><text x="81.0" y="104.0" text-anchor="middle" style="font-size:11px">何 GB でもよい</text><rect x="200" y="60" width="170" height="60" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="285.0" y="87.0" text-anchor="middle" style="font-size:13px;font-weight:600">istream_buffer</text><text x="285.0" y="104.0" text-anchor="middle" style="font-size:11px">窓（既定 64 KB）</text><rect x="424" y="60" width="130" height="60" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="489.0" y="87.0" text-anchor="middle" style="font-size:13px;font-weight:600">read_json</text><text x="489.0" y="104.0" text-anchor="middle" style="font-size:11px">1 値ずつ解析</text><rect x="590" y="60" width="114" height="60" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="647.0" y="87.0" text-anchor="middle" style="font-size:13px;font-weight:600">構造体</text><text x="647.0" y="104.0" text-anchor="middle" style="font-size:11px">Event など</text><line x1="146" y1="90" x2="200" y2="90" stroke="currentColor" stroke-width="2" marker-end="url(#gnB)"/><line x1="370" y1="90" x2="424" y2="90" stroke="currentColor" stroke-width="2" marker-end="url(#gnB)"/><line x1="554" y1="90" x2="590" y2="90" stroke="currentColor" stroke-width="2" marker-end="url(#gnB)"/><line x1="285" y1="60" x2="285" y2="40" stroke="currentColor" stroke-width="2" marker-end="url(#gnB)"/><text x="285" y="36" text-anchor="middle" style="font-size:11px">値と値の間で補充</text><text x="360" y="160" text-anchor="middle" style="font-size:12px">窓に入りきらない 1 つの文字列・数値があると streaming_unsupported になる。</text><text x="360" y="180" text-anchor="middle" style="font-size:12px">窓の大きさは「文書の大きさ」ではなく「一番大きい 1 つの値」に合わせる。</text><text x="360" y="204" text-anchor="middle" style="font-size:12px">string_view など、窓を指す型へは読めない（補充で指す先が動くため）。</text></svg>

図のように窓（バッファ）はファイルの上をすべっていきます。値と値の**あいだ**で使い終えた部分を捨て、続きを補充します。そのため、窓は文書の全体ではなく最も大きな 1 つの値が収まる大きさがあれば足ります。

### 出力のストリーム（basic_ostream_buffer） {#ostream-buffer}

ファイルや出力ストリームへ少しずつ吐き出しながら書きます。

```cpp
#include "glaze/core/ostream_buffer.hpp"

// 具体的な型でファイルへ書く（仮想呼び出しを避けられる）
std::ofstream file("output.json");
glz::basic_ostream_buffer<std::ofstream> buffer(file);
auto ec = glz::write_json(obj, buffer);
if (ec || !file.good()) {
    // エラーを処理する
}

// どんな std::ostream にも書く（多態）
glz::ostream_buffer<> buffer2(any_ostream);  // basic_ostream_buffer<std::ostream> の別名
glz::write_json(obj, buffer2);
```

テンプレート引数は `basic_ostream_buffer<Stream, Capacity>` です。`Stream` は出力ストリームの型（`byte_output_stream` の概念を満たすもの）、`Capacity` は初期のバッファの大きさ（既定は 64 KB）です。

```cpp
glz::basic_ostream_buffer<std::ofstream> buf1(file);           // 具体的な型
glz::basic_ostream_buffer<std::ofstream, 4096> buf2(file);     // 4 KB のバッファ
glz::ostream_buffer<> buf3(any_ostream);                       // 多態、64 KB
glz::ostream_buffer<4096> buf4(any_ostream);                   // 多態、4 KB
```

#### 窓に収まる必要があるもの {#ostream-window}

吐き出す位置は値と値の**あいだ**（配列の要素のあいだ・オブジェクトのメンバーのあいだ・NDJSON のレコードのあいだ）で、値の途中ではありません。値は 1 つの塊として書かれるので窓は、文書ではなく最大の 1 つの値を覆う必要があります。

窓を超えても読み込みのときのようなエラーにはなりません。窓が値を収めるために**広がり**、そのあとの書き込み中はその最大の大きさのままです。1 つの大きすぎる値の費用を文書の全体で払うことになります。実際に保持した大きさは `buffer_capacity()` で確かめられます。

```cpp
std::ofstream file("output.json");
glz::basic_ostream_buffer<std::ofstream, 4096> buffer(file);
auto ec = glz::write_json(obj, buffer);
buffer.buffer_capacity();  // 実際に持ったバイト数。値が超えない限り、設定した大きさの近く
```

知っておくべき場合が 2 つあります。

1 つめは**窓より大きい文字列**です。書き手は文字列が実際にどうエスケープされるかを知る前に全部の文字がエスケープを要する最悪の場合の領域を確保します。窓がすでに収められない文字列は窓を文字列の長さの約 2 倍に広げます。

2 つめは**数値の配列**です。数値の速い経路は要素を書く前に配列全体の最悪の領域を確保します。窓は配列の 1 要素ではなく、配列全体を覆います。`std::vector<double>` は設定した大きさにかかわらず 1 要素につき約 39 バイトを確保します。

それ以外は文書の大きさに関係なく、設定した大きさの近くに収まります。

### 入力のストリーム（basic_istream_buffer） {#istream-buffer}

ファイルや入力ストリームから、自動で補充しながら読みます。

```cpp
#include "glaze/core/istream_buffer.hpp"

// 具体的な型でファイルから読む
std::ifstream file("input.json");
glz::basic_istream_buffer<std::ifstream> buffer(file);
my_struct obj;
auto ec = glz::read_json(obj, buffer);
if (ec) {
    // エラーを処理する
}

// どんな std::istream からも読む（多態）
glz::istream_buffer<> buffer2(any_istream);  // basic_istream_buffer<std::istream> の別名
glz::read_json(obj, buffer2);
```

テンプレート引数は出力と同じ形（`basic_istream_buffer<Stream, Capacity>`）です。`Stream` は入力ストリームの型（`byte_input_stream` の概念を満たすもの）、`Capacity` はバッファの大きさ（既定 64 KB）です。

```cpp
glz::basic_istream_buffer<std::ifstream> buf1(file);           // 具体的な型
glz::basic_istream_buffer<std::ifstream, 4096> buf2(file);     // 4 KB のバッファ
glz::istream_buffer<> buf3(any_istream);                       // 多態、64 KB
glz::istream_buffer<4096> buf4(any_istream);                   // 多態、4 KB
```

### JSON と NDJSON のストリーム（json_stream_reader） {#json-stream}

JSON のオブジェクトの連なり（NDJSON や続けて並ぶ複数の JSON の値）を、1 つずつ処理します。ゲームなら 1 行に 1 イベントの記録（リプレイや行動のログ）を読む場面に向きます（これは筆者の例です）。

```cpp
#include "glaze/json/json_stream.hpp"

struct Event {
    int id;
    std::string type;
};

// 手で繰り返す
std::ifstream file("events.ndjson");
glz::json_stream_reader<Event> reader(file);
Event event;
while (!reader.read_next(event)) {    // 成功のあいだ 0（エラーなし）が返る
    process(event);
}

// 範囲 for で
for (auto&& event : glz::json_stream_reader<Event>(file)) {
    process(event);
}

// 全部を読む補助の関数
std::vector<Event> events;
auto ec = glz::read_json_stream(events, file);
```

特徴は 4 つです。1 回に 1 つの完全な値を処理するので、メモリが一定です。NDJSON（改行区切り）と続けて並ぶ JSON の値の両方に対応します。範囲 for のためのイテレーターを持ちます。値のあいだの空白と改行は自動で読み飛ばされます。

### ストリームの概念 {#stream-concepts}

バイト指向のストリームだけが対応です。ワイド文字のストリームはコンパイル時に拒否されます（JSON は UTF-8 だからです）。

```cpp
// 対応するバイトのストリーム
static_assert(glz::byte_output_stream<std::ostream>);
static_assert(glz::byte_output_stream<std::ofstream>);
static_assert(glz::byte_input_stream<std::istream>);
static_assert(glz::byte_input_stream<std::ifstream>);

// コンパイルエラー: ワイドストリームは対応しない
// glz::basic_ostream_buffer<std::wostream> bad(wstream);  // エラー
// glz::basic_istream_buffer<std::wistream> bad(wstream);  // エラー
```

### 参照だけの型はストリームできない {#non-owning}

補充は窓を動かすので窓の中を指すものは、ぶら下がります。`std::string_view`・`glz::raw_json_view`・`glz::text_view`・`std::span<const T>` をストリームから埋めることは、そのビューが読み込み先の型のどこにあっても、コンパイル時に拒否されます。

```cpp
std::vector<std::string_view> views{};
glz::read_json(views, buffer);  // コンパイルエラー: 参照だけのビューを埋める
```

ストリームを読むときは所有する版（`std::string`・`glz::raw_json`・`glz::text`）へ読みます。バッファの大きさを増やして回避することは**できません**。ビューが残るかは補充が起きる位置しだいで、ぶら下がったビューを作る読み込みも成功を報告するので、実行時に確かめる手段がないからです。

この検査はバッファの中を指す**読み手**に対するもので、読み込み先の形に対するものではありません。そのため、コンテナ・`std::tuple`・マップのキー・`glz::custom` のセッターの先にあるビューにも同じように効きます。自分の領域を指す `std::span` は影響を受けません。入力を指す可能性があるのは `std::span<const T>` だけです。

対象になるのは**呼び出し側が持ち続ける**ビューです。読み手がいま解析した文字列のビューを借りて、戻る前に値へ変える場合（`std::chrono::system_clock::time_point`・`std::chrono::year_month_day`・`glz::date_format` のフィールドの読み方、タグつきの variant が識別子を選択肢の番号に変える読み方）は、補充をまたいで保持しないので、これらの型は普通にストリームできます。

バッファからの読み込みは影響を受けません。バッファは呼び出しのあいだ文書の全体を保持するので、その中のビューは有効なままで、ゼロコピーの書き方として使えます。

### 形式ごとの対応 {#streaming-formats}

窓より大きい文書を読むには形式の読み手が、解析の途中で補充できる必要があります。どの読み手もできるわけではなく、`glz::format_supports_streaming<Format>` がそれを教えます。

| 形式 | 出力のストリーム | 窓を超えて読めるか |
| --- | --- | --- |
| JSON | `ostream_buffer` | 可。配列の要素とメンバーのあいだで補充 |
| NDJSON | `ostream_buffer` | 可。レコードのあいだで補充 |
| BEVE | `ostream_buffer` | 不可 |
| そのほか | `ostream_buffer` | 不可 |

`istream_buffer` をどの形式に渡しても安全です。読み込みはどちらの場合も窓で制限されます。補充できない形式の読み手は最初の窓だけを見て、それを超える文書は収まった部分だけを黙って返すのではなく、`error_code::streaming_unsupported` で失敗します。

### 入力の窓に収まる必要があるもの {#istream-window}

補充の位置は値と値の**あいだ**で、値の途中ではありません。1 つの JSON の文字列や数値は、1 つの塊として読まれるので、窓に収まる必要があります。容量は文書ではなく**1 つのトークン**の上限です。NDJSON の単位はレコードで、レコードとその改行が収まる必要があります。収まるのは前のレコードの残りではなく、窓に対してです。窓を超えると `error_code::streaming_unsupported` が返ります。このエラーは文書ではなくバッファのせいだと分かる名前です。ぶつかったら容量を増やします。

```cpp
glz::basic_istream_buffer<std::ifstream, 1 << 20> buffer(file);  // 1 MB の窓
```

先頭の空白も補充なしで読まれるので、窓より広い空白はその後ろの値に届く前に読み込みを止めます。

オブジェクトの `std::variant` はもう 1 つ別の場合を加えます。選択肢がオブジェクトの形か最初のキーでないタグで決まるとき読み手は、オブジェクトを一度走査してどの選択肢かを調べ開き括弧からもう一度読みます。隣接タグ（`tag` と `content`）はキーの順序にかかわらず常に 2 回読みます。

2 回めの読み込みには開き括弧がまだ窓にあることが必要です。補充は解析が通り過ぎた部分を手放すので、オブジェクトはそれが始まる**時点で窓に残っている余白**に収まる必要があります（窓の全容量ではありません。読み手は 1 バイトごとではなく、要素のあいだで窓を補うからです）。収まらないとき読み込みは動かされたバイトを読み直さずに `error_code::streaming_unsupported` で止まります。対処は最大のオブジェクトの数倍の窓にするか**内部のタグを先頭に置く**ことです。後者は 2 回めの読み込みを省きどんな大きさでもストリームできます。

```jsonc
{"type":"circle","points":[ ... 1 MB 分の点 ... ]}  // 64 KB の窓でストリームできる
{"points":[ ... 1 MB 分の点 ... ],"type":"circle"}  // オブジェクト全体の余白が要る
```

## よくあるミス

??? failure "巨大なデータを受け取ったら、メモリが足りなくなった"
    **原因**: 入力の大きさを解析の前に制限していない。正直な大きなデータはバッファとの照合を通ってしまう。
    **対処**: ネットワークの層で大きさを制限する。`max_string_length`・`max_array_size` と `glz::max_length<>` で確保も抑える。

??? failure "解析が失敗したのに、オブジェクトを使ってしまった"
    **原因**: 戻り値の `ec` を確かめていない。失敗したオブジェクトは一部だけ埋まっていることがある。
    **対処**: 信頼できない入力では、`if (ec)` を必ず書き失敗したらオブジェクトを捨てる。

??? failure "生ポインターのコンテナの読み込みが invalid_nullable_read になる"
    **原因**: 生ポインターへの確保は、既定で禁止（安全のため）。
    **対処**: `std::unique_ptr` か `std::shared_ptr` にする。生ポインターが必要なら `allocate_raw_pointers = true` にして、自分で `delete` する。

??? failure "ストリームの読み込みが streaming_unsupported で止まる"
    **原因**: 1 つの値（文字列・数値・NDJSON の 1 行）が、窓より大きい。または、形式がストリームの補充に対応しない（BEVE など）。または、variant のオブジェクトが、残りの窓に収まらない。
    **対処**: 容量を増やす。タグを先頭に置く。BEVE などはバッファで全体を読む。

??? failure "ストリームから string_view を読もうとしてコンパイルできない"
    **原因**: 補充で窓が動くとビューがぶら下がる。だから、コンパイル時に拒否されている。
    **対処**: `std::string` など所有する型へ読む。バッファからの読み込みならビューも使える。

## これだけ覚える

- 信頼できない入力は①ネットワークの層で大きさを制限、②`ec` を必ず確かめる③上限（`max_*`・`glz::max_length`）を設定、の順で守る。
- バイナリの長さの宣言はメモリの確保の前に残りのバッファと照合される。
- 生ポインターの確保は既定で禁止。再帰の深さは 256 段（YAML は 64 段）で打ち切られる。
- 大きなファイルは `istream_buffer` / `ostream_buffer`。窓は最大の 1 つの値より大きく。
- NDJSON は `json_stream_reader`。ストリームに対応する読み込みは JSON と NDJSON だけ。
- 参照だけの型（`string_view` など）はストリームから読めない。

## 関連ページ

- [Glaze](glaze.md)
- [Glaze：JSON の詳細](glaze-json.md)
- [Glaze：ほかの形式](glaze-formats.md)
- [Glaze：性能・サイズ・補助の道具](glaze-perf.md)
- [Glaze：RPC（REPE・JSON-RPC）](glaze-rpc.md)
- [Glaze：HTTP サーバー](glaze-http.md)

## 参考資料

Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>、v9.1.0 の時点）の次の文書を全部読んで書きました。

- `docs/security.md`
- `docs/streaming.md`

公式の `binary.md`（文字列のエスケープ）・`writing.md`・`reading.md` は、読んでいません（解説していません）。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。「ゲームでの使い方」と書いた例は公式にない筆者の想像です。
