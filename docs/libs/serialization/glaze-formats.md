---
title: Glaze：ほかの形式
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze：ほかの形式

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/glaze.hpp>`
</div>

セーブデータをバイナリで小さく速く保存したいプランナーが Excel で作った表を読み込みたい、設定ファイルは人が手で書き換えたいサーバーが MongoDB や Erlang で動いている。ゲームのデータの置き場所は 1 つの形式では済みません。そのたびに別のライブラリを覚えて、構造体を書き直すのは面倒です。[Glaze](glaze.md) は JSON と同じ「構造体をそのまま読み書きする」書き方で、これらの形式にも対応しています。`glz::write_json` を `glz::write_beve` や `glz::write_toml` に変えるだけです。

このページは JSON 以外の形式と JSON まわりの周辺の機能を公式ドキュメントに沿って日本語で再現します。JSON 自体の機能は [Glaze：JSON の詳細](glaze-json.md) にあります。このページの内容は[Glaze](glaze.md) の公式の `docs/` にあるファイルのうち `binary.md`、`cbor.md`、`msgpack.md`、`bson.md`、`jsonb.md`、`csv.md`、`toml.md`、`yaml.md`、`EETF/`、`stencil-mustache.md`、`lazy-json.md`、`lazy-beve.md`、`json-patch.md`、`json-merge-patch.md`、`JMESPath.md`、`chrono.md`、`json-include.md`、`directory-io.md`、`max-float-precision.md` を読んで書いています。

!!! tip "ポイント"
    - ゲーム内やネットワークで小さく速くしたいなら BEVE。ほかの言語や標準と話すなら CBOR か MessagePack。
    - 人が編集する設定は TOML か YAML。表計算ソフトとやり取りする表は CSV。
    - MongoDB なら BSON、SQLite の JSON 列なら JSONB、Erlang なら EETF。
    - 巨大なデータから数個の項目だけが欲しいなら遅延の解析（`lazy_json`、`lazy_beve`）。
    - 変更の差分だけを送るなら JSON Patch か JSON Merge Patch。
    - JSON 以外の形式の多くは、`glaze/glaze.hpp` に含まれない。形式ごとのヘッダーを足して include する。
    - このページのコードは公式の例を日本語に直したもので、**このサイトではコンパイルしていません**。

## 形式の選び方 {#choose}

最初にどれを使うかを用途で考えます。この節は公式の文書の内容から筆者が整理したもので、公式がこう勧めているわけではありません。

ゲームの中で完結するデータ（セーブデータ、ネットワークの内部メッセージ、ツールが吐き出したアセットの中間ファイル）で、**自分の C++ のプログラム同士**でやり取りするなら BEVE が第一候補です。Glaze の持ち物でメッセージが小さく、読み書きが速く書き方は JSON とほぼ同じです。大きな数値配列はアラインした配列を使うと読み込まずにバッファの中を直接見られます。ただし BEVE の仕様は別のプロジェクトにあり（[beve-org/beve](https://github.com/beve-org/beve)）、ほかの言語での実装の状況は読んだ文書には書かれていません。相手が C++ 以外なら先に実装があるかを確かめます。

**ほかの言語やシステムと話す**なら標準化された形式を選びます。CBOR は IETF の標準（RFC 8949）で、型つき配列や日時の標準のタグまで揃っています。MessagePack は多くの言語に実装がある、JSON を小さくした形式です。どちらもバイナリで自己記述的です（キーと値の型が値自身に書いてあります）。サーバーがすでにどちらかを使っているならそれに合わせます。

特定の製品との連携ではその製品の形式を使います。MongoDB のドキュメントなら BSON です。日付やバイナリ、ObjectId のような JSON にない型を持ちます。SQLite の JSON 関数と組み合わせるなら JSONB です。C++ から直接 JSONB を作れば、SQLite の中の変換の手間が省けます。Erlang や Elixir のノードとデータを交換するなら EETF ですが、今のところ Glaze が提供するのは EETF から JSON への変換だけで、有効にするには Erlang のライブラリが要ります。

人が読んで書き換えるならテキストの形式です。設定ファイルには TOML か YAML を使います。TOML はコメントが書け日付が標準で書け構造が単純で、ゲームのウィンドウやキー配置の設定にちょうどよい形式です。YAML はインデントで構造を表し、長い文章の複数行や同じ値を使い回すアンカーを持ちますが、Glaze の YAML は仕様のすべてには対応していません（複数文書のストリーム、マージ キー、カスタムのタグなどが未対応です）。プランナーが Excel で編集する表（敵のパラメーター、アイテムの一覧）には CSV を使います。

サイズと速さの考え方です。バイナリ形式は数値を文字にしないぶん小さく速くなり特に大きな数値配列で差が出ます。BEVE と CBOR と MessagePack には、連続した数値をまとめてコピーする仕組み（BEVE の型つき配列、CBOR の RFC 8746 の型つき配列）があります。一方、BSON は配列の要素ごとに型コードとキーの文字列を持つので（後の「BSON の配列」）、数値の大きな配列ではバイナリの利点が小さくなります。ただし、これは公式が書いた数字ではなく、仕様から言える見積もりです。この文書が読んだ公式のファイルには形式どうしの速度やサイズを比べた計測値は、遅延 JSON の節の数字を除いて、ありませんでした。選ぶときは自分のデータで測ってください。

落とし穴も先に挙げておきます。まず、形式ごとにヘッダーが別です。`glaze/glaze.hpp` が取り込まないものがあります（MessagePack、CBOR、YAML など）。次に、時刻の型は形式によって対応が違い `system_clock::time_point` を BEVE や CSV に書くとコンパイルできません（[`std::chrono` の節](#chrono)）。最後に、バイナリの形式を JSON に変換するとき制御文字が JSON にできないために失敗することがあります（[BEVE の文字列のエスケープ](#beve-escape)）。

<svg class="fig flow" viewBox="0 0 720 330" role="img" aria-label="用途から、使う形式を選ぶ図"><defs><marker id="gfA" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">用途から形式を選ぶ</text><rect x="16" y="40" width="330" height="34" rx="8" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="181" y="62" text-anchor="middle" style="font-size:12px">ゲーム内・自分の C++ 同士（小さく速く）</text><rect x="470" y="40" width="230" height="34" rx="8" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="585" y="62" text-anchor="middle" style="font-size:13px;font-weight:600">BEVE</text><line x1="346" y1="57" x2="470" y2="57" stroke="currentColor" stroke-width="2" marker-end="url(#gfA)"/><rect x="16" y="86" width="330" height="34" rx="8" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="181" y="108" text-anchor="middle" style="font-size:12px">ほかの言語・標準と話す</text><rect x="470" y="86" width="230" height="34" rx="8" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="585" y="108" text-anchor="middle" style="font-size:13px;font-weight:600">CBOR / MessagePack</text><line x1="346" y1="103" x2="470" y2="103" stroke="currentColor" stroke-width="2" marker-end="url(#gfA)"/><rect x="16" y="132" width="330" height="34" rx="8" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="181" y="154" text-anchor="middle" style="font-size:12px">人が手で編集する設定ファイル</text><rect x="470" y="132" width="230" height="34" rx="8" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="585" y="154" text-anchor="middle" style="font-size:13px;font-weight:600">TOML / YAML</text><line x1="346" y1="149" x2="470" y2="149" stroke="currentColor" stroke-width="2" marker-end="url(#gfA)"/><rect x="16" y="178" width="330" height="34" rx="8" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="181" y="200" text-anchor="middle" style="font-size:12px">Excel で作る表（敵・アイテムの一覧）</text><rect x="470" y="178" width="230" height="34" rx="8" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="585" y="200" text-anchor="middle" style="font-size:13px;font-weight:600">CSV</text><line x1="346" y1="195" x2="470" y2="195" stroke="currentColor" stroke-width="2" marker-end="url(#gfA)"/><rect x="16" y="224" width="330" height="34" rx="8" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="181" y="246" text-anchor="middle" style="font-size:12px">MongoDB / SQLite の JSON 列</text><rect x="470" y="224" width="230" height="34" rx="8" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="585" y="246" text-anchor="middle" style="font-size:13px;font-weight:600">BSON / JSONB</text><line x1="346" y1="241" x2="470" y2="241" stroke="currentColor" stroke-width="2" marker-end="url(#gfA)"/><rect x="16" y="270" width="330" height="34" rx="8" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="181" y="292" text-anchor="middle" style="font-size:12px">Erlang / Elixir のノードと交換する</text><rect x="470" y="270" width="230" height="34" rx="8" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="585" y="292" text-anchor="middle" style="font-size:13px;font-weight:600">EETF（JSON への変換のみ）</text><line x1="346" y1="287" x2="470" y2="287" stroke="currentColor" stroke-width="2" marker-end="url(#gfA)"/></svg>

## このページの節 {#index}

形式ごとの節と周辺の機能の節の一覧です。

| 節 | 内容 |
| --- | --- |
| [BEVE](#beve) | Glaze のバイナリ形式。サイズの先読みアラインした配列、区切り |
| [CBOR](#cbor) | IETF 標準のバイナリ形式。型つき配列、日時のタグ |
| [MessagePack](#msgpack) | 多言語対応のバイナリ形式。ext、タイムスタンプ |
| [BSON](#bson) | MongoDB のバイナリ形式。ObjectId、UUID、日時 |
| [JSONB](#jsonb) | SQLite の内部のバイナリ JSON |
| [CSV](#csv) | 表形式。行ごと・列ごと区切りの変更 |
| [TOML](#toml) | 設定ファイル。テーブルの配列、日時 |
| [YAML](#yaml) | 設定ファイル。アンカー、タグ |
| [EETF](#eetf) | Erlang の項から JSON への変換 |
| [Stencil と Mustache](#stencil) | 構造体から文字列を作るテンプレート |
| [遅延 JSON](#lazy-json) | 必要な所だけ解析する JSON |
| [遅延 BEVE](#lazy-beve) | 必要な所だけ解析する BEVE |
| [JSON Patch](#json-patch) | 変更の指示を JSON で書く（RFC 6902） |
| [JSON Merge Patch](#json-merge-patch) | 変更したい所だけの JSON を重ねる（RFC 7386） |
| [JMESPath](#jmespath) | JSON の問い合わせ言語 |
| [JSON のインクルード](#json-include) | 設定ファイルを別ファイルに分ける |
| [ディレクトリの読み書き](#directory-io) | フォルダー全体を map として扱う |
| [浮動小数点数の精度](#float-precision) | JSON の数値を短くする |
| [`std::chrono`](#chrono) | 時間の型を形式ごとに扱う |

## BEVE（バイナリ） {#beve}

JSON は人が読めて便利ですが、数値を文字にするぶんだけ大きく遅くなります。ネットワークで毎フレーム送る位置データや大きな配列を持つセーブデータでは、この差が効いてきます。Glaze には BEVE（ベーブ。Binary Efficient Versatile Encoding）という独自のバイナリ形式があります。JSON と同じ「キーと値の木」を表せて、メッセージが小さく読み書きが速く、書き方は `write_json` と `read_json` をそのまま `write_beve` と `read_beve` に変えるだけです。仕様そのものは別のプロジェクト（[beve-org/beve](https://github.com/beve-org/beve)）にあり Glaze はその C++ 実装です。

### 書く・読む {#beve-basic}

まず基本の呼び方です。バッファは `std::vector<std::byte>` でも `std::string` でも構いません。

```cpp
my_struct s{};                          // 書き出したい構造体
std::vector<std::byte> buffer{};        // バイナリを受けるバッファ（std::string でもよい）
auto ec = glz::write_beve(s, buffer);   // BEVE で書く。戻り値はエラー情報
if (!ec) {
   // 成功。ec.count に、書いたバイト数が入っている
}
```

読み込みも同じ形です。

```cpp
my_struct s{};                          // 読み込み先
auto ec = glz::read_beve(s, buffer);    // buffer から s へ読む
if (!ec) {
   // 成功
}
```

!!! note "バイナリの読み込みは、壊れた入力に対して安全"
    公式は BEVE の読み込みは不正な入力に対して安全で、バッファの終端に `'\0'` を置く必要もないと書いています。JSON は終端を `'\0'` にすると速くなりますが、BEVE にはその条件がありません。ただし「安全」はクラッシュしないという意味であり中身の正しさ（たとえば要素数が常識的か）は別です。次の `beve_peek_header` で事前に確かめる使い方があります。

ネストの深さの上限にも注意します。BEVE はネスト 1 段につき最小 2 バイトしか使わないので、悪意のある小さなバッファでも読み込み側のスタックを溢れさせるほど深い入れ子を作れてしまいます。そこで、読み込み・値の読み飛ばし・`glz::beve_to_json` はすべて `max_recursive_depth_limit`（ワイヤー上で 256 段）で打ち切り、それを超えると `error_code::exceeded_max_recursive_depth` を返します。オブジェクトも配列も 1 段と数えるので、自分自身の `vector` を持つ構造体は構造体の段数としては 128 段で上限に当たります。

### BEVE のサイズを先に求める {#beve-size}

共有メモリへ書きたいときなど**書く前にぴったりのバイト数が知りたい**場面があります。`glz::beve_size` は実際には書かずに書いたときのバイト数を返します。

```cpp
my_struct s{};
size_t size = glz::beve_size(s);   // s をシリアライズしたときの正確なバイト数
```

共有メモリへ直接書く例です。ここは公式の例そのままで `mmap` は POSIX の関数なので Windows ではそのままでは動きません。流れを見る例として読んでください。

```cpp
#include "glaze/beve.hpp"

struct SensorData {
   uint64_t timestamp;              // 計測時刻
   double temperature;              // 温度
   std::vector<double> readings;    // 計測値の列
};

// 確保する前に、必要なサイズを計算する
SensorData data{12345, 98.6, {1.0, 2.0, 3.0}};
size_t size = glz::beve_size(data);

// ぴったりのサイズで共有メモリを確保する（POSIX の mmap）
void* shm = mmap(nullptr, size, PROT_READ | PROT_WRITE,
                 MAP_SHARED | MAP_ANONYMOUS, -1, 0);

// 確保済みの領域へ、直接シリアライズする（span を渡すと、その範囲へ書く）
std::span<char> buffer{static_cast<char*>(shm), size};
glz::write_beve(data, buffer);
```

`glz::beve_size` の第 2 の姿が `glz::beve_size_untagged` です。構造体をキーなしの配列として書く「タグなし」の形（後の節）のサイズを返し、キーを書かないぶん小さくなります。

```cpp
my_struct s{};
size_t tagged_size = glz::beve_size(s);            // キーつき（既定）のサイズ
size_t untagged_size = glz::beve_size_untagged(s); // キーなし。小さくなる
```

BEVE はサイズや個数を可変長の整数（圧縮整数）で持ちます。その整数が何バイトを占めるかを返すのが `glz::compressed_int_size` です。

```cpp
glz::compressed_int_size(0);           // 1 バイト（値が 64 未満）
glz::compressed_int_size(63);          // 1 バイト
glz::compressed_int_size(64);          // 2 バイト（値が 16384 未満）
glz::compressed_int_size(16383);       // 2 バイト
glz::compressed_int_size(16384);       // 4 バイト（値が 1073741824 未満）
glz::compressed_int_size(1073741824);  // 8 バイト

// コンパイル時の版もある
static_assert(glz::compressed_int_size<100>() == 2);
```

この値の切れ目（64、16384、1073741824）は 1 バイト目の下位 2 ビットが「何バイトか」を表し、残りのビットが数値になるという仕組みから来ていると考えられます（たとえば 6 ビットで表せる 0〜63 は 1 バイトで済みます）。これは切れ目の数字から私が補った推測で、ビット配置の仕様そのものは読んでいないので、解説していません。

`glz::beve_size` が扱える型は公式によると次のとおりです。

- 基本の型: `bool`、整数、浮動小数点数、`char`、列挙型
- 文字列: `std::string`、`std::string_view`、`const char*`
- 入れ物: `vector`、`array`、`map`、`set`、`list`、`deque`、`span`
- null になれるもの: `optional`、`shared_ptr`、`unique_ptr`、生ポインター
- 複合の型: `variant`、`tuple`、`pair`、`complex`
- Glaze の型: `glz::meta` を持つ構造体、`glz::obj`、`glz::raw_json`
- 何段でも入れ子にした構造

### ヘッダーだけ先に見る（beve_peek_header） {#beve-peek}

`beve_size` が「書く前にサイズを知る」ものなら `glz::beve_peek_header` は「受け取ったあとで、中身を読まずにサイズと個数を知る」ものです。バッファの先頭にあるヘッダーだけを調べて、型と要素数を返します。全体を読み込む（デシリアライズする）前に呼べます。

使いどころは 4 つあります。

- 事前の確保: `vector` に読む前に要素数が分かるので `reserve()` できる
- バッファの検査: 本格的に解析する前に構造と範囲を確かめる
- 振り分け: 届いたデータの型を見て、処理を振り分ける
- メモリの予算: 確保する前に要素数が上限を超えていないか調べる

```cpp
#include "glaze/beve.hpp"

std::vector<int> data{1, 2, 3, 4, 5};
auto buffer = glz::write_beve(data).value();   // BEVE にしてバッファを得る

// 全体を読まずに、ヘッダーだけ見る
auto result = glz::beve_peek_header(buffer);
if (result) {
   // result->type == glz::tag::typed_array (4)   型の配列
   // result->count == 5                          要素数
   // result->header_size == 2                    ヘッダーが使ったバイト数
}
```

戻り値は `glz::beve_header` です。

```cpp
struct beve_header {
   uint8_t tag{};        // 生のタグ バイト
   uint8_t type{};       // 基本の型（下に一覧）
   uint8_t ext_type{};   // 拡張のとき：サブタイプ（variant、complex など）
   size_t count{};       // 要素数、文字列の長さ、variant の番号など
   size_t header_size{}; // タグと個数の符号化に使ったバイト数
};
```

`type` に入る基本の型は次の 7 つです。`count` が何を意味するかが型ごとに違うので、引く用に表にします。

| `type` の値 | 型 | `count` の意味 |
| --- | --- | --- |
| 0 | null / bool | null なら 0、bool なら 1 |
| 1 | 数値 | 1 |
| 2 | 文字列 | 文字列のバイト数 |
| 3 | オブジェクト | キーと値の組の数 |
| 4 | typed_array | 要素の数 |
| 5 | generic_array | 要素の数 |
| 6 | 拡張 | 下の拡張サブタイプを参照 |

`type` が 6（拡張）のときは `ext_type` にサブタイプが入ります。

| `ext_type` | 名前 | `count` の意味 | `header_size` |
| --- | --- | --- | --- |
| `glz::extension::delimiter`（0） | 区切り | 0 | 1 |
| `glz::extension::variant`（1） | variant（バージョン 1 のみ） | variant の番号 | 1 + 圧縮整数のサイズ |
| `glz::extension::complex`（3） | 複素数 | 2（実部と虚部） | 2 |
| `glz::extension::complex`（3） | 複素数の配列 | 要素数 | 2 + 圧縮整数のサイズ |
| `glz::extension::complex`（3） | アラインした複素数の配列 | 要素数（成分の数の半分） | 4 + 圧縮整数のサイズ + パディング長の 1 バイト |

複素数のサブタイプは複素数ヘッダーの下位 3 ビット（`data[1] & glz::extension::complex_subtype_mask`）にあります。値は `complex_number`（0）、`complex_array`（1）、`complex_aligned_array`（2）でそれ以外は `error_code::syntax_error` で弾かれます。

事前の確保の例です。届いたバッファから要素数を取り出して `reserve` します。`receive_beve_data` は公式の例にある受信を表す仮の関数です。

```cpp
// ネットワークやファイルから BEVE のデータを受け取る（仮の関数）
std::string buffer = receive_beve_data();

// ヘッダーを覗いて、要素数を得る
auto header = glz::beve_peek_header(buffer);
if (!header) {
   handle_error(header.error());   // 壊れたバッファ。ここで中止する
   return;
}

// 要素数ぶんを先に確保しておく
std::vector<double> values;
values.reserve(header->count);

// 読み込む。vector が再確保で伸びることがない
glz::read_beve(values, buffer);
```

検査の例では要素数が多すぎる入力を読む前に断ります。悪意のある入力が巨大な確保を起こさないための対策になります。

```cpp
auto header = glz::beve_peek_header(buffer);
if (!header) {
   return unexpected(header.error());
}

// 要素数の多すぎる配列を弾く（上限は一例）
constexpr size_t max_elements = 10000;
if (header->type == glz::tag::typed_array && header->count > max_elements) {
   return unexpected(error_code::invalid_length);
}

// 問題なければ読み込む
return glz::read_beve<std::vector<int>>(buffer);
```

`variant` を覗くときの挙動は少し変わります。BEVE のバージョン 2 では variant は「自己記述的な普通の値」として書かれる（後の「variant」の節）ので、覗いて返るのは variant 専用のヘッダーではなく、今入っている選択肢のヘッダーです。

```cpp
using MyVariant = std::variant<int, std::string, double>;
std::string buffer = receive_data();

auto header = glz::beve_peek_header(buffer);
if (header && header->type == glz::tag::string) {
   // 今入っているのは文字列で、そのバイト数が count に入っている
   std::cout << "Contains a string of " << header->count << " bytes\n";
}

MyVariant value;
glz::read_beve(value, buffer);   // 実際の読み込み
```

バージョン 2 より前の Glaze が書いたバッファは、先頭が `glz::extension::variant` のヘッダーで `count` が選択肢の番号です。こうしたバッファも今の Glaze でそのまま読めます。

```cpp
auto header = glz::beve_peek_header(buffer);
if (header && header->type == glz::tag::extensions
           && header->ext_type == glz::extension::variant) {
   // バージョン 1 の符号化。header->count が選択肢の番号
}
```

C 風のバッファ（ポインターとサイズ）を受け取る版もあります。

```cpp
const void* data = /* ... */;        // バッファの先頭
size_t size = /* ... */;             // バッファのバイト数

auto result = glz::beve_peek_header(data, size);
```

任意の位置のヘッダーは `glz::beve_peek_header_at` で覗けます。バッファを切り出したりコピーしたりせずオフセットを渡すだけです。使いどころはアプリ独自の先頭ヘッダーを飛ばして BEVE の本体へ行く、メモリ マップド ファイルの途中を見る途中まで読んだところから再開する、連結・区切られたストリームの 1 つずつを読む前に確かめる大きなバイナリの中に埋め込まれた BEVE を読む、特定の位置の要素数を上限と照らすなどです。

```cpp
std::string buffer = /* BEVE のデータ */;
size_t offset = /* 調べたい位置 */;

auto header = glz::beve_peek_header_at(buffer, offset);
if (header) {
   std::cout << "Type: " << (int)header->type             // 型
             << ", Count: " << header->count              // 個数
             << ", Header size: " << header->header_size  // ヘッダーの長さ
             << "\n";
}
```

独自の 8 バイトのヘッダーのあとに BEVE が続く例です。

```cpp
// 先頭の 8 バイトが独自のヘッダー。そのあとに BEVE の本体が続く
std::string buffer = /* custom_header (8 bytes) + BEVE payload */;

auto header = glz::beve_peek_header_at(buffer, 8);  // 独自のヘッダーを飛ばす
if (header) {
   // header->type, header->count, header->header_size
}
```

2 つの値を連結したバッファで、2 つ目を覗く例です。1 つ目のサイズ（`buffer1.size()`）がそのまま 2 つ目のオフセットになります。

```cpp
int32_t val1 = 42;
std::string val2 = "hello";

auto buffer1 = glz::write_beve(val1).value();   // 1 つ目の値
auto buffer2 = glz::write_beve(val2).value();   // 2 つ目の値
std::string combined = buffer1 + buffer2;       // 連結する

// 1 つ目（オフセット 0）
auto header1 = glz::beve_peek_header_at(combined, 0);
// header1->type == glz::tag::number

// 2 つ目（1 つ目の長さ）
auto header2 = glz::beve_peek_header_at(combined, buffer1.size());
// header2->type == glz::tag::string
// header2->count == 5   （"hello" は 5 文字）
```

ポインターとオフセットを渡す版は `glz::beve_peek_header_at(data, size, offset)` です。

エラーは `glz::expected<beve_header, error_ctx>` で返ります。起こりうるのは 2 つです。`error_code::unexpected_end` はバッファがヘッダーを入れるには小さすぎるとき `error_code::syntax_error` はタグのバイトが不正なときです。

### アラインした配列（ゼロコピー） {#beve-aligned}

BEVE の typed array は、数値を隙間なく並べる配列です。`std::vector<double>` のようなものはこの形で書かれます。ここで配列の本体（データ部）の先頭が、要素の型が要求するアラインメント（`double` なら 8 バイト）に合うように前にパディングを入れる形をアラインした typed array と呼びます。こうすると受け取った側はメッセージのバッファの中を直接指す `std::span<const T>` を返せます。コピーも確保も要りません。ゲームでは頂点の列やサンプルの列のような大きな数値配列を読み込まずに「見る」だけで済ませたいときに効きます。

#### アラインして書く {#beve-aligned-write}

`aligned_arrays` というオプションで有効にします。`glz::opts` を継承した構造体にメンバーを足す Glaze のカスタム オプションの書き方です（[Glaze：JSON の詳細](glaze-json.md#options)）。

```cpp
struct aligned_opts : glz::opts
{
   bool aligned_arrays = true;     // 配列のデータ部を、要素のアラインメントに合わせる
};

std::vector<double> data = {1.0, 2.0, 3.0, 4.0};
std::string buffer;
constexpr aligned_opts opts{glz::opts{.format = glz::BEVE}};  // 形式は BEVE
glz::write<opts>(data, buffer);                               // オプションつきの書き出し
```

1 バイトの型（`int8_t`、`uint8_t`）はアラインしても意味がないので、通常の typed array の形のままです。`std::complex<T>` の配列はアラインした複素数配列（複素数のサブタイプ 2）で書かれ実部と虚部が交互に並んだ成分が、アラインした typed array として入ります。成分が 1 バイトの複素数配列は通常の複素数配列の形を保ちます。

#### `std::span<const T>` でゼロコピーに読む {#beve-aligned-read}

`std::span<const T>` へ読むとバッファの中を直接指すビューが得られます。

```cpp
std::span<const double> span;
glz::read<glz::opts{.format = glz::BEVE}>(span, buffer);

// span.data() は buffer の中を直接指している（コピーなし）
// span は、要素の型に合った正しいアラインメントになっている
```

span への読み込みはバッファの中にアラインした typed array があることを必要とします。アラインしていない通常の typed array を `std::span<const T>` に読もうとするとエラーになります。アラインメントを保証できないからです。`std::span<const std::complex<T>>` も同じでアラインした複素数配列をその場で読みます。

```cpp
std::vector<std::complex<double>> iq = {{1.0, 2.0}, {3.0, 4.0}};
std::string buffer;
glz::write<opts>(iq, buffer);        // 上の opts（aligned_arrays あり）で書く

std::span<const std::complex<double>> view;
glz::read<glz::opts{.format = glz::BEVE}>(view, buffer);   // バッファの中を直接見る
```

!!! warning "バッファは span より長く生きること"
    span はバッファのメモリを指しています。バッファを破棄・再確保したあとに span を使うとぶら下がり参照になります。

#### 構造体のメンバーを span にする {#beve-aligned-struct}

構造体の中にも `std::span<const T>` のメンバーを置けます。書く側は所有する入れ物、読む側は span、という 2 つの構造体を使い分けます。

```cpp
// 書く側の構造体（データを所有する）
struct sensor_packet {
   std::string name;
   std::vector<double> readings;
};

// 読む側の構造体（ゼロコピーのビュー）
struct sensor_view {
   std::string name;
   std::span<const double> readings;  // バッファの中を指す
};

// 書く
sensor_packet packet{"sensor_1", {1.0, 2.0, 3.0}};
std::string buffer;
glz::write<opts>(packet, buffer);

// 読む。readings はゼロコピー、name はコピーされる
sensor_view view;
glz::read<glz::opts{.format = glz::BEVE}>(view, buffer);
// view.readings.data() は buffer の中を指す
```

!!! note "リトル エンディアンの環境のみ"
    ゼロコピーの span の読み込みは、リトル エンディアンの環境が前提です（BEVE のワイヤー形式がリトル エンディアンなので）。ビッグ エンディアンの環境ではバイトを入れ替えながらコピーする `std::vector` を使います。

#### ワイヤー上の並び {#beve-aligned-wire}

アラインした typed array の並びは、次のとおりです。

```text
ALIGNED_HEADER | NUMERIC_HEADER | SIZE | PADDING_LENGTH | PADDING | DATA
```

- `ALIGNED_HEADER`: 1 バイト（`0x5C`）。アラインした typed array であることを示す
- `NUMERIC_HEADER`: 1 バイト。要素の型を表す（通常の数値 typed array のヘッダーと同じ）
- `SIZE`: 圧縮した符号なし整数。要素数
- `PADDING_LENGTH`: 1 バイト。続くパディングのバイト数
- `PADDING`: 0 〜 `alignment - 1` バイト。`DATA` の先頭をアラインした位置に合わせるための詰め物
- `DATA`: 生の要素データ。通常の typed array のデータ部と同じ

余分に増えるのは数値ヘッダーとパディング長の 2 バイトと最大で `alignment - 1` バイトのパディングだけです。要素が何千とある配列では無視できる大きさです。

<svg class="fig flow" viewBox="0 0 720 210" role="img" aria-label="アラインした typed array のバイト配置"><text x="14" y="22" class="fig-title">アラインした typed array の並び</text><rect x="16" y="50" width="80" height="60" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="56.0" y="76.0" text-anchor="middle" style="font-size:10px;font-weight:600">ALIGNED_HEADER</text><text x="56.0" y="93.0" text-anchor="middle" style="font-size:10px">0x5C（1B）</text><rect x="100" y="50" width="80" height="60" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="140.0" y="76.0" text-anchor="middle" style="font-size:10px;font-weight:600">NUMERIC_HEADER</text><text x="140.0" y="93.0" text-anchor="middle" style="font-size:10px">要素の型（1B）</text><rect x="184" y="50" width="80" height="60" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="224.0" y="76.0" text-anchor="middle" style="font-size:10px;font-weight:600">SIZE</text><text x="224.0" y="93.0" text-anchor="middle" style="font-size:10px">要素数（圧縮整数）</text><rect x="268" y="50" width="96" height="60" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="316.0" y="76.0" text-anchor="middle" style="font-size:10px;font-weight:600">PADDING_LENGTH</text><text x="316.0" y="93.0" text-anchor="middle" style="font-size:10px">詰め物の長さ（1B）</text><rect x="368" y="50" width="100" height="60" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="418.0" y="76.0" text-anchor="middle" style="font-size:12px;font-weight:600">PADDING</text><text x="418.0" y="93.0" text-anchor="middle" style="font-size:10px">0〜align-1 バイト</text><rect x="472" y="50" width="240" height="60" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="592.0" y="76.0" text-anchor="middle" style="font-size:12px;font-weight:600">DATA</text><text x="592.0" y="93.0" text-anchor="middle" style="font-size:10px">生の要素データ（アラインした位置から）</text><text x="360" y="150" text-anchor="middle" style="font-size:12px">PADDING で、DATA の先頭が要素のアラインメント（double なら 8 の倍数）に揃う。</text><text x="360" y="172" text-anchor="middle" style="font-size:12px">だから span&lt;const double&gt; を、バッファの中へ直接向けられる。余分な負担は 2 バイトと最大 align-1 バイト。</text><text x="360" y="194" text-anchor="middle" style="font-size:12px">通常の typed array（PADDING なし）は、span にはできず、vector へのコピーで読む。</text></svg>

### `std::chrono` の時間 {#beve-chrono}

`std::chrono::duration` は中身の数値（`rep`）だけが書かれます。つまり BEVE の数値とバイト単位で同じ形です。共有するスキーマの中で時間の型と数値の型を入れ替えても、ワイヤー上は変わりません。

```cpp
std::chrono::milliseconds ms{12345};       // 12345 ミリ秒
std::string buffer{};
glz::write_beve(ms, buffer);               // 数値 12345 として書かれる

std::chrono::milliseconds decoded{};
glz::read_beve(decoded, buffer);           // decoded.count() == 12345
```

数値で書かれるので `std::map<std::chrono::seconds, V>` のように BEVE の map や pair の数値キーにも使えます。ほかの形式での扱いは[std::chrono の対応](#chrono)の節にまとめています。

### タグなしのバイナリ {#beve-untagged}

既定では Glaze は構造体をタグつきのオブジェクトとして扱います。キーが書かれ読み込みでもキーを見ます。キーを省いてメンバーを宣言順に並べるだけの形にもできます。それには `structs_as_arrays` オプションか `glz::write_beve_untagged` と `glz::read_beve_untagged` を使います。キーの文字が要らないぶん小さく速くなりますが、書く側と読む側で構造体の定義（メンバーの順番）が完全に一致していることが条件です。メンバーを足す・並べ替えると、古いデータは読めなくなります。

### variant {#beve-variant}

BEVE のバージョン 2 は `std::variant` を自己記述的な普通の値として書きます。どの形になるかは variant のタグづけの表現で決まりこれは `glz::meta` で 1 度だけ宣言して、すべての選択肢に適用されます（規則の全体は公式の `variant-handling.md` にあり私はそのファイルを読んでいません）。

| `glz::meta` の宣言 | 表現 | BEVE での形 |
| --- | --- | --- |
| なし | なし | 選択肢の値そのもの（タグなし） |
| `tag` | 内部タグ | 判別子を最初のメンバーとして混ぜたオブジェクト |
| `tag` と `content` | 隣接タグ | ちょうど 2 つのメンバー `{tag: id, content: value}` を持つオブジェクト |

variant に固有の形はワイヤー上に現れません。そのため、`glz::beve_to_json` で variant を変換した結果は、同じ値を `glz::write_json` で書いた結果とどの表現でも同じ JSON になります。

内部タグはすべての選択肢がオブジェクトの形であることを必要とします。`[1, 2]` や `42` にはキーを混ぜる場所がないからです。スカラー、配列、map、pair の選択肢を持つ variant に `tag` だけを宣言すると、コンパイル エラーになり `content` を使うよう案内されます。隣接タグはどの型の選択肢にも判別子をつけられるので、ワイヤー上の形が同じになる選択肢（`std::variant<std::vector<double>, std::deque<double>>` など）でも往復できます。

BEVE 固有の制限が 2 つあります。どちらも、JSON と静かに食い違うのではなく、コンパイル エラーになります。

- カスタムでシリアライズする選択肢には、内部タグを使えない。 BEVE のオブジェクトは長さを先頭に持つので、他人が書いた `to<BEVE, T>` が作る本体のメンバー数は、事前には分かりません（JSON はオブジェクトの個数を数えないので、そのような本体にも混ぜられます）。`content` を宣言するとカスタムの値を混ぜずに入れ子にできます。
- `glz::beve_size` はカスタムでシリアライズする型のサイズを求められない。 同じ理由で長さを知っているのは自分の `to<BEVE, T>` だけです。同じ場所に `glz::calculate_size<glz::BEVE, T>` を特殊化するか値を書いてみてサイズを調べます。

読み込みでは選択肢は判別子があればそこから、なければオブジェクトのキーの集まりから、それもなければ値自身の型ヘッダーから決められます。隣接タグだけは別で判別子が選択肢を直接指すので、何も推測しません。それ以外の表現について知っておくとよいことが 6 つあります。

1. 選択肢はまず型ヘッダーが完全に一致するものから選ばれます。だから `std::variant<int32_t, int64_t>` は狭められずに往復できます。完全一致がなければ 2 周目で数値の変換を許します。
2. ワイヤー上で見分けがつかない選択肢は、最初の 1 つにまとまります。同じフィールドを持つ 2 つの構造体、空の構造体 2 つエンコードが同じ入れ物（`std::vector<int>` と `std::deque<int>` は、バイト列が同じ）が該当し値は残っても、選択肢の番号は残らないことがあります。区別したいときは判別子を宣言します。構造体 2 つなら `tag` と `ids`、衝突する選択肢にオブジェクトでないものがあれば（入れ物が 2 つなど内部タグでは表せないもの）`tag`、`content`、`ids` です。
3. map や pair の選択肢は、どんなキーの集まりも受け入れるので、同じワイヤーの形をもつ構造体の選択肢と競合します。どの構造体の選択肢も宣言していないキーがオブジェクトにあれば map が勝ち、なければ負けます。つまり、キーがすべてある構造体のフィールド名である map は、その構造体と区別がつかず構造体に解決されます。空の map はその極端な場合です。キーの集まりを公開しないオブジェクトの形の選択肢（入れ子の variant、`std::optional<Struct>`、独自の読み込みを持つ型）にも同じ規則が当てはまります。
4. JSON の読み込みと食い違うところでは、BEVE の方が厳密です。見慣れないキーがあると JSON は構造体を選びたがるのに、BEVE は map を選びます。明示された判別子はそれまでに見たキーと照らし合わせずに決定的なものとして扱います。推測が失敗するとほかの候補を試し直します。上の 2 の「まとまり」の規則は両者で一致します。1 つ知っておくべき結果があります。variant に map や pair の選択肢を足すと未知のキーを含む構造体のデータの読まれ方が変わり、`error_on_unknown_keys = false` にしてもそのデータが構造体として読めなくなります。見慣れないキーが「map が書いた」証拠と見なされるからです。
5. 試し直しは「形が合わない」ことを示す失敗に限られます。`missing_key` の失敗は自分が設定した `error_on_missing_keys` の厳密さが働いたものなので、別の選択肢の試し直しにはせずそのまま報告します。タグつきの空の構造体の選択肢も試し直しでは選ばれません。オブジェクト全体を読み飛ばして読むので、何にでも一致してしまい中身を静かに捨てるからです。
6. キーからの推測は保証ではなく推測です。推測した選択肢の解析に失敗したら、エラーを返す前に残りの選択肢が試されます。明示した判別子は決定的でこのように疑われることはありません。

#### `structs_as_arrays` のときの variant {#beve-variant-array}

位置だけで書く場合（`structs_as_arrays`、`glz::write_beve_untagged`）にはキーがないので判別子を混ぜる先もキーの集まりから推測する手がかりもありません。隣接タグはこの場合 id と値を持つ 2 要素の配列として書かれます。

```cpp
using shape = std::variant<circle, rectangle>;
// meta: tag = "type", content = "value", ids = {"circle", "rectangle"}

glz::write_beve_untagged(shape{rectangle{2.0, 3.0}});
// ["rectangle", [2.0, 3.0]]   id と値の 2 要素の配列
```

これは BEVE の通常の generic array で、非推奨になった型タグ拡張ではありません。id が値の外に並ぶのでスカラーや配列を含むどの選択肢の型でも使えます。ここでは判別子が決定的でどの選択肢も指さない id はエラーです。位置だけのデータには推測する材料がないので、構造の推測へ逃げません。

内部タグはキーがないこのモードでは写す先がありません。`tag` だけを宣言したまま位置だけの書き込み・読み込みをすると、コンパイル エラーになります。上の配列の形を使うには `content` を足します。

判別子のない variant はこれまでどおりそのままの値で書かれます。位置だけの形が見分けられる選択肢は 1 つずつ試して往復できますが、形が同じ選択肢（同じ要素数で、同じ要素の型）は最初の 1 つにまとまり値は残っても、選択肢の番号は残りません。区別が要るなら `tag`、`content`、`ids` を宣言します。

#### バージョン 1 との互換性 {#beve-variant-v1}

バージョン 1 は variant を型タグ拡張（ヘッダー バイト `0x0E`）と、それに続く圧縮した位置の番号で符号化していました。読み込みは先頭のバイトで見分けて両方の符号化を受け入れるので、オプションは不要で既存のバージョン 1 のバッファは読み続けられます。

書き込みはバージョン 2 だけです。バージョン 2 の出力はバージョン 2 より前の Glaze では variant として読めません。そのような古いリリースに固定された相手がいるなら相手側をアップグレードするか、両方が移行するまで自分側を古い Glaze に固定します。

### BEVE から JSON への変換 {#beve-to-json}

`glaze/binary/beve_to_json.hpp` の `glz::beve_to_json` は BEVE のバッファを直接 JSON のバッファへ変換します。構造体を経由しないのでデバッグで「このバイナリには何が入っているか」を見るのに便利です。

空のバッファには値がなく文書ではないので、空の出力へ変換されるのではなく `error_code::unexpected_end` で失敗します。成功したときは戻り値の `error_ctx::count` が書いたバイト数で、固定長の出力バッファのうちどこまでが JSON なのかが、これで分かります。複数の値が入ったバッファは 1 行に 1 つの JSON 文書として変換されます（後の「区切り形式」の節）。

#### 文字列のエスケープ {#beve-escape}

BEVE の文字列は制御文字（0x00〜1F）を含めどんなバイトも持てます。JSON は持てません。`\n`、`\t`、`\b`、`\f`、`\r` は通常どおりにエスケープされますが、それ以外には短いエスケープがなく、既定では解析できない出力を書くのではなく、変換が失敗します。

```cpp
// 0x01 のバイトを含む BEVE の文字列
std::string json{};
auto ec = glz::beve_to_json(beve, json);
// ec.ec == glz::error_code::invalid_control_character   制御文字は変換できない
```

そのバイトを残したいときは `escape_control_characters` をオンにします。バイトは `\uXXXX` で書かれ文書は往復できます。

```cpp
struct escaping : glz::opts {
   bool escape_control_characters = true;   // 制御文字を \uXXXX にする
};

std::string json{};
auto ec = glz::beve_to_json<escaping{}>(beve, json);   // {"k":"a\u0001b"}
```

どれを選ぶかは状況で決めます。

- データに制御文字が本当に含まれる。 `escape_control_characters` を使います。`\0` を含む `std::string` は BEVE で往復でき JSON で運ぶ方法はエスケープだけです。
- バイトが任意の値である（たとえば Erlang の binary）。代わりに `binary_as_base64` を使います。生のバイトが JSON の文字列に入らなくなります。
- 現れたことを知りたい。 既定のままにして `invalid_control_character` を調べます。

エスケープするときに考えておくことが 1 つあります。`\u0000` はどのパーサーも受け付ける正しい JSON です。データの中の NUL がそのまま JSON を読み戻す側に届きます。埋め込まれた NUL は C の文字列を切り詰めたりログの行を分けたりすることがあります。

この扱いは `glz::cbor_to_json`、`glz::bson_to_json`、`glz::eetf_to_json` も同じです。`glz::jsonb_to_json` は JSONB が保存しているのが元から `\uXXXX` を含んでいたかもしれない JSON 文書なので、常にエスケープします。

そのほかの注意です。

- `raw_string` と `unquoted` はこれらの変換では無視されます。どちらも、JSON ではない出力になるからです。
- UTF-8 は `glz::jsonb_to_json` 以外では検査されません。JSON を読むときに検査されそこでは `validate_utf8` が既定でオンです。

#### 関数ポインター {#beve-fn-ptr}

`glz::meta` で公開した関数ポインター（メンバーもメンバーでないものも）は、既定では BEVE の書き込みで飛ばされます。JSON・TOML と同じ振る舞いで、バイナリの中に使えない呼び出し可能なもののプレースホルダーを出さないためです。キーを残したいときは `write_function_pointers = true` を使います。

### カスタムの map キー {#beve-keys}

BEVE はキーの型が Glaze のメタデータで値を公開している map 風の入れ物も、シリアライズできます。「強い ID」のラッパー（`ModuleID` のように `uint64_t` を包んだ自作の型）を保ったまま、ワイヤーには中の数値を書けます。

```cpp
struct ModuleID {
   uint64_t value{};                                       // 中の数値
   auto operator<=>(const ModuleID&) const = default;      // map のキーにするための比較
};

template <>
struct glz::meta<ModuleID> {
   static constexpr auto value = &ModuleID::value;         // 「この型の値は、この数値」と教える
};

std::map<ModuleID, std::string> modules{{ModuleID{42}, "life"}, {ModuleID{9001}, "power"}};

std::string beve{};
glz::write_beve(modules, beve);   // 数値キーの map として書かれる
```

Glaze はメタデータを調べて、中の `uint64_t` を使い数値の BEVE の map ヘッダーを出します。受け取る側からはふつうの数値キーに見えます。同じ振る舞いが `std::unordered_map` と `std::vector<std::pair<ModuleID, T>>` のような連結した範囲にも働きます。メタデータで独自の変換を持たせたいなら `glz::cast` も使えます。

```cpp
template <>
struct glz::meta<ModuleID> {
   // uint64_t へ変換して書く
   static constexpr auto value = glz::cast<&ModuleID::value, uint64_t>;
};
```

#### 文字列でも数値でもないキー {#beve-keys-bad}

BEVE のオブジェクトのキーは文字列か数値に限られます。オブジェクトのヘッダーがすべてのキーに共通の 1 つの型を宣言し、キー自体には型のヘッダーがないからです。数値にも文字列にもならないキーの型（たとえばメンバーが複数ある構造体）は、`static_assert` でコンパイル エラーになります。`std::pair` の最初の型や pair の範囲も同じです。

そのような入れ物を書くには `glz::to` と `glz::from` を自分で特殊化し、ワイヤーの形を自分で決めます。たとえば、map をキーと値の構造体の配列として書きます。

```cpp
struct Coord {
   int x{};
   int y{};
   bool operator==(const Coord&) const = default;   // unordered_map のキーに必要
};

template <>
struct std::hash<Coord> { /* ... */ };              // ハッシュは公式でも省略されている

using CoordMap = std::unordered_map<Coord, std::string>;

// 配列の 1 要素（キーと値の組）
struct CoordEntry {
   Coord key{};
   std::string value{};
};

template <>
struct glz::to<glz::BEVE, CoordMap> {
   template <auto Opts>
   static void op(const CoordMap& value, is_context auto&& ctx, auto&& b, auto& ix) {
      std::vector<CoordEntry> entries{};
      entries.reserve(value.size());                 // 要素数ぶんを先に確保
      for (const auto& [k, v] : value) {
         entries.push_back({k, v});                  // map を配列に直す
      }
      serialize<BEVE>::op<Opts>(entries, ctx, b, ix);  // 配列として書く
   }
};

template <>
struct glz::from<glz::BEVE, CoordMap> {
   template <auto Opts>
   static void op(CoordMap& value, is_context auto&& ctx, auto&& it, auto end) {
      std::vector<CoordEntry> entries{};
      parse<BEVE>::op<Opts>(entries, ctx, it, end);  // まず配列として読む
      if (bool(ctx.error)) {
         return;                                     // 失敗したら、そのまま返る
      }
      value.clear();                                 // 古い中身を捨てる
      for (auto& e : entries) {
         value.emplace(std::move(e.key), std::move(e.value));  // 配列から map へ戻す
      }
   }
};
```

### 一部のメンバーだけ書く {#beve-partial}

オブジェクトの一部だけを書き出したいことがあります。JSON ポインターの配列で、書き出す部分を指定します（[Glaze：JSON の詳細](glaze-json.md#pointer)）。

```cpp
// 書き出すメンバーを、JSON ポインターで列挙する（コンパイル時の定数）
static constexpr auto partial = glz::json_ptrs("/i",
                                               "/d",
                                               "/sub/x",
                                               "/sub/y");
std::vector<std::byte> out;
glz::write_beve<partial>(s, out);   // 4 つだけが書かれる
```

### 区切りつき BEVE（1 つのバッファに複数のオブジェクト） {#beve-delimited}

JSON の NDJSON（1 行に 1 つの JSON を並べる形式）と同じように、BEVE も 1 つのバッファに複数のオブジェクトを区切りを入れて並べられます。BEVE の仕様にはこの目的の拡張として、Data Delimiter（型 6、サブタイプ 0）があります。区切りは `0x06` の 1 バイトです。使いどころは接続の上で複数のメッセージを流すすでにエンコードしたデータを再エンコードせずにバッファへ追記する、複数のシリアライズした項目を持つログ ファイル、レコードをまとめたメッセージ キュー、です。

まず関数の索引です。書く側と読む側に分かれています。

| 書く関数 | 動作 |
| --- | --- |
| `write_beve_delimiter(buffer)` | 区切りの 1 バイト（0x06）だけを書く |
| `write_beve_append(value, buffer)` | 既存のバッファの後ろに値を追記する。`error_ctx` の `count` が書いたバイト数 |
| `write_beve_append_with_delimiter(value, buffer)` | 区切りと値を書く。`count` は区切りを含む |
| `write_beve_delimited(container, buffer)` | 入れ物の全要素を間に区切りを入れて書く |

| 読む関数 | 動作 |
| --- | --- |
| `read_beve_delimited(container, buffer)` | 区切りで分けられた値をすべて入れ物へ読む |
| `read_beve_at(value, buffer, offset)` | オフセットの位置の値を 1 つ読み消費したバイト数を返す。先頭に区切りがあれば飛ばす |

#### 追記して書く {#beve-append}

`write_beve_append` はバッファを空にせずに末尾へ値を足します。2 つ目以降は区切りも一緒に書く `write_beve_append_with_delimiter` を使います。

```cpp
std::string buffer{};

// 1 つ目。区切りは要らない
auto result1 = glz::write_beve_append(my_struct{1, "first"}, buffer);
// result1.count が、書いたバイト数

// 区切りを書いて、2 つ目を追記する
auto result2 = glz::write_beve_append_with_delimiter(my_struct{2, "second"}, buffer);

// 区切りを書いて、3 つ目を追記する
auto result3 = glz::write_beve_append_with_delimiter(my_struct{3, "third"}, buffer);
```

区切りだけを手で書くこともできます。

```cpp
std::string buffer{};
glz::write_beve_append(obj1, buffer);   // 1 つ目
glz::write_beve_delimiter(buffer);      // 0x06 を 1 バイト書く
glz::write_beve_append(obj2, buffer);   // 2 つ目
```

入れ物の全要素を間に区切りを入れて書くには `write_beve_delimited` です。

```cpp
std::vector<my_struct> objects = {
   {1, "first"},
   {2, "second"},
   {3, "third"}
};

std::string buffer{};
auto ec = glz::write_beve_delimited(objects, buffer);   // バッファへ書く

// バッファを直接返す版もある
auto result = glz::write_beve_delimited(objects);
if (result) {
   std::string buffer = std::move(*result);             // 取り出す
}
```

#### 区切りつきを読む {#beve-read-delimited}

`read_beve_delimited` は区切りで分けられた値をすべて読みます。

```cpp
std::string buffer = /* 区切りつきの BEVE */;

std::vector<my_struct> objects{};
auto ec = glz::read_beve_delimited(objects, buffer);   // 既存の入れ物へ

// 入れ物を直接返す版
auto result = glz::read_beve_delimited<std::vector<my_struct>>(buffer);
if (result) {
   for (const auto& obj : *result) {
      // 1 つずつ処理する
   }
}
```

自分で位置を進めたいときは `read_beve_at` です。消費したバイト数が返るので、それを足していけば次の値の位置になります。

```cpp
std::string buffer = /* 区切りつきの BEVE */;
size_t offset = 0;   // 読み始める位置

while (offset < buffer.size()) {
   my_struct obj{};
   auto result = glz::read_beve_at(obj, buffer, offset);   // その位置の値を読む
   if (!result) {
      break;  // エラーか、データの終わり
   }
   offset += *result;  // 消費したバイト数だけ進める

   // obj を処理する...
}
```

!!! note "read_beve_at は区切りを飛ばす"
    オフセットに区切りの 1 バイトがあれば、`read_beve_at` は自動で飛ばします。返るバイト数には飛ばした区切りが含まれるので、`offset += *result` で正しく次の値へ進みます。

通常の `read_beve` も `ec.count` に消費したバイト数を入れます。

```cpp
my_struct obj{};
auto ec = glz::read_beve(obj, buffer);
if (!ec) {
   size_t bytes_consumed = ec.count;   // 読んだバイト数
}
```

エラーのときの `count` は解析エラーの起きた位置を示します。この `count` は `read_beve`、`read_json`、`read_cbor`、`read_jsonb`、`read_msgpack` のすべての読み込みで使えます。

#### 流れの例 {#beve-stream}

送信側がメッセージを追記し受信側がまとめて読む例です。

```cpp
struct Message {
   int id{};
   std::string content{};
};

// 送信側：メッセージをバッファへ追記する
std::string buffer{};
for (int i = 0; i < 100; ++i) {
   Message msg{i, "message " + std::to_string(i)};
   if (i == 0) {
      glz::write_beve_append(msg, buffer);                       // 最初だけ区切りなし
   } else {
      glz::write_beve_append_with_delimiter(msg, buffer);        // 2 つ目から区切りつき
   }
}

// 受信側：すべてのメッセージを読む
std::vector<Message> messages{};
auto ec = glz::read_beve_delimited(messages, buffer);
// messages に 100 個の Message が入る
```

#### 区切りの形式 {#beve-delimiter-format}

BEVE の区切りは `0x06` の 1 バイト（拡張の型 6、サブタイプ 0）です。区切りつきの BEVE を `glz::beve_to_json` で JSON に変換すると、区切りは改行（`\n`）になり NDJSON と互換の出力になります。`glz::read_beve_delimited` は区切りなしで連結した値も受け付けますが、変換ではそれらにも同じ改行が入ります。2 つの JSON 文書が続けて書かれて JSON でなくなるということが起きません。

### 遅延 BEVE {#beve-lazy}

巨大な BEVE 文書から数個のフィールドだけが欲しいときのために `glz::lazy_beve` があります。使った分だけを解析するので、最初の処理がありません。

```cpp
std::vector<std::byte> buffer;
glz::write_beve(large_struct, buffer);          // 大きな構造体を書く

auto result = glz::lazy_beve(buffer);           // 解析せずに包むだけ
if (result) {
    // 触ったところだけが解析される
    auto name = (*result)["user"]["name"].get<std::string_view>();
    auto age = (*result)["user"]["age"].get<int64_t>();

    // 要素を解析せずに、入れ物のサイズだけ調べる
    size_t count = (*result)["items"].size();
}
```

詳しくは後の[遅延 BEVE（lazy_beve）](#lazy-beve)の節にあります。

## CBOR {#cbor}

CBOR（Concise Binary Object Representation）は、IETF が標準化した（RFC 8949）バイナリ形式です。メッセージが小さく拡張しやすく、自己記述的（値の型が値自身に書いてある）なので、ほかの言語やシステムとのやり取りに向いています。BEVE が Glaze 向けに作られた形式なのに対して、CBOR は外の世界との約束事として使う形式です。たとえば、ゲームのサーバーが Python や Go で書かれていて、そこへバイナリでデータを送りたいといった場面です。

Glaze が実装している標準は次の 3 つです。

| 標準 | 内容 |
| --- | --- |
| [RFC 8949](https://www.rfc-editor.org/rfc/rfc8949.html) | CBOR の本体の仕様 |
| [RFC 8746](https://www.rfc-editor.org/rfc/rfc8746.html) | 型つき配列と多次元配列 |
| [IANA CBOR Tags](https://www.iana.org/assignments/cbor-tags/cbor-tags.xhtml) | 登録済みの意味づけタグ |

### 書く・読む {#cbor-basic}

```cpp
#include "glaze/cbor.hpp"           // CBOR は glaze.hpp には含まれない。個別に include する

my_struct s{};
std::string buffer{};
auto ec = glz::write_cbor(s, buffer);   // CBOR で書く
if (!ec) {
   // 成功。ec.count に書いたバイト数が入っている
}
```

```cpp
my_struct s{};
auto ec = glz::read_cbor(s, buffer);    // CBOR から読む
if (!ec) {
   // 成功
}
```

BEVE と同じで CBOR の読み込みは不正な入力に対して安全で、バッファが `'\0'` で終わっている必要もありません。

ネストの深さにも上限があります。CBOR のネスト 1 段は 1 バイトしかかからないので、小さな悪意のあるバッファが読み込み側のスタックを溢れさせるほど深くなれてしまいます。そこで、読み込みと値の読み飛ばしは `max_recursive_depth_limit`（256 段）で打ち切り超えたら `error_code::exceeded_max_recursive_depth` を返します。配列も map も 1 段と数えるので、自分自身の `vector` を持つ構造体は構造体の段数としては 128 段で当たります。

例外で扱いたい人向けには例外版の関数があります。

```cpp
#include "glaze/cbor/cbor_exceptions.hpp"

try {
   my_struct s{};
   auto buffer = glz::ex::write_cbor(s);    // 失敗したら例外を投げる
   glz::ex::read_cbor(s, buffer);
}
catch (const std::runtime_error& e) {
   // エラーの処理
}
```

### variant と `glz::generic` {#cbor-variant}

CBOR の variant は JSON や BEVE と同じように `glz::meta` の宣言どおりの形になります。

| `glz::meta` | 形 |
| --- | --- |
| `tag` だけ | `{ tag : id, ...メンバー }`（判別子を選択肢の map に混ぜる） |
| `tag` と `content` | `{ tag : id, content : value }`（判別子をどんな形の値とも並べる） |
| どちらもなし | 入っている選択肢の値そのもの |

宣言のない variant を読むときは、選択肢を宣言順に試して、メジャー タイプ（CBOR の最上位 3 ビットが表す大分類）が合う最初のものを採ります。ワイヤー上の形が同じ選択肢は区別できないので、区別が要るなら `tag` を宣言します。

!!! warning "ワイヤー形式の変更"
    Glaze 8.3.0 以前は、すべての variant を 2 要素の配列 `[index, value]` で書いていました。コンパクトでしたが型の名前と同じくらいしか自己記述的ではなく、Glaze の約束事を知らない CBOR 実装にとっては意味のないものでした。古い Glaze が書いた variant を含む CBOR は、今の Glaze では読み戻せません。

`glz::generic` は JSON の値の種類だけを持つ variant で、`tag` を宣言していません。そのため、上の規則からそのままの CBOR になります。

```cpp
glz::generic_u64 value;                                                 // 構造を持たない値（符号なし 64 ビット版）
auto ec = glz::read_json(value, R"({"a":[1,2,3],"c":"text"})");         // JSON から読む

std::string buffer;
ec = glz::write_cbor(value, buffer); // map(2)。要素ごとの型情報は付かない
```

`glz::generic` へ読むときは JSON に対応のあるすべての CBOR のメジャー タイプを受け付けます。バイト列、意味づけタグ、`false`・`true`・`null` 以外のシンプル値は受け付けません。日付・bignum・COSE 構造のようなタグつきの項目は、`glz::generic` ではなくそれを表せる型へ読みます。

### CBOR から JSON への変換 {#cbor-to-json}

`glz::cbor_to_json` は CBOR のバッファを直接 JSON のバッファへ変換します。

```cpp
std::string json{};
auto ec = glz::cbor_to_json(cbor, json);
```

CBOR のテキスト文字列には JSON が持てない制御文字（0x00〜1F）が入れられます。短いエスケープのないものがあると、変換は `error_code::invalid_control_character` で失敗します。残したいときは `escape_control_characters` をオンにします（[BEVE の文字列のエスケープ](#beve-escape)）。

成功すると戻り値の `error_ctx::count` が書いたバイト数になります。大きさを変えられるバッファはそれに合わせて伸びますが、固定長のバッファ（`std::array`、`std::span`）はどこまでが JSON なのかを知る方法がほかにありません。`glz::beve_to_json`、`glz::bson_to_json`、`glz::jsonb_to_json`、`glz::eetf_to_json` も同じです。

バッファには CBOR のデータ項目がちょうど 1 つ入っている必要があります。それが CBOR の文書だからです。空のバッファは `error_code::unexpected_end` で最初の項目のあとに余ったバイト（CBOR シーケンス、RFC 8742）は `error_code::syntax_error` で失敗します。複数の項目を続けて JSON パーサーに受け付けられない文字列にしてしまうことを避けるためです。

#### CBOR の型は JSON で何になるか {#cbor-types}

CBOR は JSON より多くのことを言えるので、いくつかの型は翻訳ではなく対応づけになります。

| CBOR | JSON | 備考 |
| --- | --- | --- |
| バイト列 | 16 進の 2 桁を並べた文字列 | 1 バイトにつき小文字 2 桁。バイト列のキーも同様 |
| `undefined` | `null` | JSON の空の値は 1 つで、CBOR は 2 つ。同じものになる |
| 整数のキー | 引用符つきの 10 進の文字列 | JSON のキーは文字列でなければならない。RFC 8949 の 6.1 節が、変換側が文字列の形を選ぶことを認めている |
| `int64_t` を超える負の整数 | その 10 進表記 | メジャー タイプ 1 は -2^64 まで届き、JSON の数値には範囲の制限がないので、そのまま書く。`glz::read_cbor` で `int64_t` に読むと同じ項目は拒否される |
| タグ | タグのついた値 | タグの番号は捨てる。ただし型つき配列（RFC 8746）は JSON の配列になる |
| シンプル値 | その数値 | `false`・`true`・`null`・`undefined` 以外には、JSON の形がない |

IEEE の binary128 の型つき配列（タグ 83 と 87）は、`error_code::feature_not_supported` で失敗します。Glaze が読み書きする C++ の浮動小数点型にこれを表せるものがないからです。半精度の要素（タグ 80 と 84）は double に広げられます。配列・map・浮動小数点数のように JSON の文字列の形をまったく持たないキーは、`error_code::syntax_error` で失敗します。

### 型つき配列（RFC 8746） {#cbor-typed}

Glaze は連続した数値の入れ物に RFC 8746 の型つき配列を自動で使います。要素を 1 つずつ CBOR の整数として書くのではなく、メモリの塊をまとめて書くので（`memcpy`）、大きな配列が速くなります。

```cpp
std::vector<double> values = {1.0, 2.0, 3.0, 4.0, 5.0};
std::string buffer{};
glz::write_cbor(values, buffer);  // 型つき配列で、まとめてコピーされる
```

要素の型ごとに使うタグが決まっていて、リトル エンディアンとビッグ エンディアンで違います。

| 型 | リトル エンディアンのタグ | ビッグ エンディアンのタグ |
| --- | --- | --- |
| `uint8_t` | 64 | 64 |
| `uint16_t` | 69 | 65 |
| `uint32_t` | 70 | 66 |
| `uint64_t` | 71 | 67 |
| `int8_t` | 72 | 72 |
| `int16_t` | 77 | 73 |
| `int32_t` | 78 | 74 |
| `int64_t` | 79 | 75 |
| `float` | 85 | 81 |
| `double` | 86 | 82 |

Glaze は動いているシステムのエンディアンに合わせて正しいタグを選びます。読み込みでは別のエンディアンの環境が書いたデータなら自動でバイトを入れ替えます。

### 多次元配列（RFC 8746） {#cbor-multi}

RFC 8746 の多次元配列は 2 つの意味づけタグで表されます。タグ 40 が行優先（row-major）、タグ 1040 が列優先（column-major）です。

#### Eigen の行列 {#cbor-eigen}

Glaze は Eigen の行列とベクトルを CBOR で直接扱えます。

```cpp
#include "glaze/ext/eigen.hpp"      // Eigen への対応

// 固定サイズの行列
Eigen::Matrix3d m;
m << 1, 2, 3,
     4, 5, 6,
     7, 8, 9;

std::string buffer{};
glz::write_cbor(m, buffer);         // 書く

Eigen::Matrix3d result;
glz::read_cbor(result, buffer);     // 読む
```

```cpp
// 動的なサイズの行列
Eigen::MatrixXd m(3, 4);
// ... 行列を埋める ...

std::string buffer{};
glz::write_cbor(m, buffer);

Eigen::MatrixXd result;
glz::read_cbor(result, buffer);  // 自動でサイズが変わる
```

行列の CBOR の形は次のとおりです。

```text
tag(40 または 1040) [
   [rows, cols],      // 次元の配列
   typed_array(data)  // データは RFC 8746 の型つき配列
]
```

タグ 40 は行優先の行列、タグ 1040 は列優先の行列（Eigen の既定）に使います。この形は自己記述的でほかの CBOR 実装との相互運用ができます。

### 複素数 {#cbor-complex}

複素数は IANA に登録された CBOR のタグで表します。

| タグ | 内容 | 形 |
| --- | --- | --- |
| 43000 | 複素数 1 つ | `[real, imag]` |
| 43001 | 複素数の配列 | 実部と虚部を交互に並べた型つき配列 `[r0, i0, r1, i1, ...]` |

1 つの複素数はタグ 43000 のついた 2 要素の配列です。

```cpp
std::complex<double> c{1.0, 2.0};            // 実部 1、虚部 2
std::string buffer{};
glz::write_cbor(c, buffer);

std::complex<double> result;
glz::read_cbor(result, buffer);
// result.real() == 1.0, result.imag() == 2.0
```

```text
tag(43000) [real, imag]
```

複素数の配列はタグ 43001 と実部と虚部を交互に並べた型つき配列を使い、まとめてコピーされます。`std::complex<T>` が実部と虚部をメモリ上で連続して持つことを利用しています。

```cpp
std::vector<std::complex<double>> values = {
   {1.0, 0.5},
   {2.0, 1.0},
   {3.0, 1.5}
};

std::string buffer{};
glz::write_cbor(values, buffer);  // まとめてコピーされる

std::vector<std::complex<double>> result;
glz::read_cbor(result, buffer);
```

```text
tag(43001) tag(typed_array_tag) bstr([r0, i0, r1, i1, ...])
```

複素数の Eigen 行列も扱えます。

```cpp
Eigen::MatrixXcd m(2, 2);
m << std::complex<double>(1, 1), std::complex<double>(2, 2),
     std::complex<double>(3, 3), std::complex<double>(4, 4);

std::string buffer{};
glz::write_cbor(m, buffer);

Eigen::MatrixXcd result;
glz::read_cbor(result, buffer);
```

### ビット集合 {#cbor-bitset}

`std::bitset` は CBOR のバイト列として書かれます。

```cpp
std::bitset<32> bits = 0b10101010'11110000'00001111'01010101;   // 32 ビット
std::string buffer{};
glz::write_cbor(bits, buffer);

std::bitset<32> result;
glz::read_cbor(result, buffer);
```

### 浮動小数点数の「推奨される符号化」 {#cbor-float}

RFC 8949 の推奨される符号化（preferred serialization）に従って、Glaze は値をちょうど表せる最小の浮動小数点数の形を自動で選びます。半精度（16 ビット）で表せるなら半精度、足りなければ単精度（32 ビット）、それでも足りなければ倍精度（64 ビット）です。値を保ったままメッセージが小さくなります。たとえば `1.5` は `double` 型の変数に入っていても、半精度の 2 バイトの数値部で書けます（これは仕様から言える例で、公式の例ではありません）。

### 日付と時刻（`std::chrono`） {#cbor-chrono}

Glaze は `std::chrono` の型を RFC 8949 が定義する標準の意味づけタグで CBOR にします。共通の考え方は[`std::chrono` の節](#chrono)にありここでは CBOR 固有のワイヤー形式だけを扱います。

| 型 | 符号化 | 出典 |
| --- | --- | --- |
| `std::chrono::duration<Rep, Period>` | 元の単位でのそのままの整数 | なし |
| `std::chrono::system_clock::time_point` | タグ 0 + テキスト文字列（RFC 3339 の日時） | RFC 8949 の 3.4.1 節 |
| `glz::epoch_seconds`（Period が 1 秒以上） | タグ 1 + エポックからの秒の整数 | RFC 8949 の 3.4.2 節 |
| `glz::epoch_millis` / `epoch_micros` / `epoch_nanos` | タグ 1 + エポックからの秒の float64 | RFC 8949 の 3.4.2 節 |
| `std::chrono::steady_clock::time_point` | そのままの整数（タグなし） | なし |

RFC 8949 の 3.4.2 節は、タグ 1 の内容を整数（メジャー タイプ 0 と 1）か浮動小数点数（メジャー タイプ 7、追加情報 25・26・27）に限っています。タグ 4 の十進小数を含む入れ子のタグは、タグ 1 の内容として明確に禁止されているので、1 秒未満の精度は float64 で運びます。

使い方の例です。

```cpp
#include "glaze/cbor.hpp"
#include <chrono>

struct Event {
    std::chrono::system_clock::time_point timestamp;  // タグ 0 + RFC 3339 の文字列
    glz::epoch_millis logged_at;                      // タグ 1 + 秒の float64
    std::chrono::milliseconds duration;               // 整数のみ
};

Event e{};
e.timestamp  = std::chrono::system_clock::now();      // 現在時刻
e.logged_at  = std::chrono::system_clock::now();      // 同じ時刻を、別の符号化で
e.duration   = std::chrono::milliseconds{2500};       // 2500 ミリ秒

std::string buffer;
glz::write_cbor(e, buffer);

Event parsed;
glz::read_cbor(parsed, buffer);
```

RFC 8949 の 3.4.2 節にある標準の例 `2013-03-21T20:04:00Z` を `glz::epoch_seconds` で符号化すると、ちょうど `0xC1 0x1A 0x51 0x4B 0x67 0xB0` になります。

精度は float64 が約 15〜17 桁の有効数字を持つことで決まります。`epoch_millis` は現実の近い年代のどのエポックでもロスなしに往復できます。`epoch_micros` はおおよそ 2255 年までロスなしです。`epoch_nanos` は 1970 年からのナノ秒が 2^53 を超えたあとは仮数部を超えてしまうので、近年の時刻でも往復の誤差が100 ns 程度になります。ナノ秒のワイヤー精度をロスなしで必要とするアプリは、素の整数型を使うか RFC 9581 のタグ 1001 のラッパーを自分で作ります。`system_clock::time_point`（タグ 0 の文字列）は時刻の `Duration` テンプレート引数の精度に合わせて、秒・ミリ秒・マイクロ秒・ナノ秒の小数の桁が書かれます。

読むときの受け入れ範囲です。`system_clock::time_point` が受け入れるのはタグ 0 + テキスト文字列（Glaze が書く正規の形）、タグ 1 + 整数か浮動小数点数の秒（エポックから変換）、タグなしのテキスト文字列（タグ 0 を省く相手のための寛容な読み方）です。裸の数値やそれ以外の形は単位のない数値が暦の時刻としては意味を持たないので、拒否されます。`epoch_time<Duration>` が受け入れるのはタグ 1 + 整数か float16・32・64 の秒（正規）と、タグなしの整数・浮動小数点数（寛容。意味は同じ）です。タグ 1 の中の入れ子のタグは RFC 8949 の 3.4.2 節に従って拒否されます。

`system_clock::time_point` と `epoch_time<Duration>` は互いに読み替えられません。書くときに選ぶワイヤーのタグが違うからです。読み込む型は期待するワイヤーの形に合わせて決め両側でプロトコルに合う型を選びます。

安全面では 4 つの対策があります。タグ 1 の浮動小数点数が NaN と無限大のものは、意味のない時刻として拒否されます。整数と浮動小数点数の秒は `system_clock::duration` が表せる範囲で検査されるので、悪意のあるワイヤーの値が `std::chrono::duration_cast` をあふれさせることはありません。書くときに範囲外の年があると、RFC 3339 が 4 桁の年を要求するため、`[0000, 9999]` の外の時刻は壊れた桁を出す代わりにエラーを返します。うるう秒（`:60`）は JSON のバックエンドと同じく、読み込みで拒否されます。`std::chrono::system_clock` は Unix 時間でうるう秒を表さないからです。

## MessagePack {#msgpack}

MessagePack は JSON を小さくしたようなバイナリ形式で、Python・Ruby・Go・JavaScript など多くの言語に実装があります。Glaze の MessagePack 対応は、JSON・BEVE・TOML と同じリフレクションのメタデータで動くので、追加の定型コードは要りません。ゲームではすでに MessagePack で話しているサーバーやツールとつなぐときに選びます。

`glaze/glaze.hpp` は MessagePack を取り込みません。`glaze/msgpack.hpp` を直接 include します。

### 仕様への準拠 {#msgpack-spec}

Glaze は [MessagePack の仕様](https://github.com/msgpack/msgpack/blob/master/spec.md)（2.0）を実装しています。核になる型（nil、bool、整数、浮動小数点数、文字列、バイナリ、配列、map）、一般の拡張型 `ext` と標準のタイムスタンプ拡張（型 -1。32・64・96 ビットの 3 つの形式すべて）に対応します。ほかの言語の MessagePack 実装と相互運用できます。

```cpp
#include "glaze/msgpack.hpp"

struct point
{
   double x{};
   double y{};
};

template <> struct glz::meta<point>
{
   using T = point;
   static constexpr auto value = object(&T::x, &T::y);   // メンバーを列挙する（省略もできる）
};

point p{.x = 4.2, .y = 1.3};
std::string buffer{};

// MessagePack を std::string へ書く
auto write_error = glz::write_msgpack(p, buffer);
if (write_error) {
   const auto message = glz::format_error(write_error, buffer);
   // シリアライズの失敗を処理する
}

// バッファから読み戻す
point decoded{};
auto read_error = glz::read_msgpack(decoded, std::string_view{buffer});
if (read_error) {
   const auto message = glz::format_error(read_error, buffer);
   // 解析の問題を処理する
}
```

`glz::write_msgpack` と `glz::read_msgpack` は JSON の関数と並びが同じで、次の性質を持ちます。

- 名前を引いた型（リフレクトされた型）、STL の入れ物、カスタムの特殊化のどれでも扱える
- 出力バッファ（`std::string`、`std::vector<std::byte>`、`std::vector<char>` など）を受け取る版がある
- 書き込みは書いたバイト数を `count` に持つ `error_ctx` を返す。読み込みも `error_ctx` を返す
- 成功は `if (!ec)` で調べる（偽なら成功、真ならエラー）

### `glz::msgpack::ext` {#msgpack-ext}

MessagePack の `ext`（拡張）値は、`glz::msgpack::ext` で扱えます。型のコードと生のペイロードのバイトを持つ構造体です。オブジェクトの中に埋め込んでも直接使ってもかまいません。

```cpp
glz::msgpack::ext payload{5, {std::byte{0xCA}, std::byte{0xFE}}};   // 型コード 5、2 バイトのデータ
auto encoded = glz::write_msgpack(payload);

if (encoded) {
   auto decoded = glz::read_msgpack<glz::msgpack::ext>(std::string_view{encoded.value()});
   // decoded->type == 5, decoded->data == {0xCA, 0xFE}
}
```

### タイムスタンプ拡張 {#msgpack-timestamp}

MessagePack の[タイムスタンプ拡張](https://github.com/msgpack/msgpack/blob/master/spec.md#timestamp-extension-type)（型 -1）は、MessagePack で時刻を表す標準の方法です。これに対応しているのでほかの MessagePack 実装と時刻をやり取りできます。

`glz::msgpack::timestamp` は Unix エポックからの秒と省略可能なナノ秒を持つ構造体です。

```cpp
glz::msgpack::timestamp ts{1700000000, 123456789};   // 秒、ナノ秒
std::string buffer;
auto ec = glz::write_msgpack(ts, buffer);

glz::msgpack::timestamp decoded;
ec = glz::read_msgpack(decoded, buffer);
// decoded.seconds == 1700000000
// decoded.nanoseconds == 123456789
```

書き込みでは Glaze がいちばん小さい形式を自動で選びます。

| 形式 | 条件 | ワイヤーのサイズ |
| --- | --- | --- |
| Timestamp 32 | `nsec == 0` で、`sec` が `uint32` に収まる | 6 バイト |
| Timestamp 64 | `sec` が 34 ビットに収まる（0 〜 17179869183） | 10 バイト |
| Timestamp 96 | それ以外（負の秒を含む） | 15 バイト |

読み込みではどう書かれたかに関わらず 3 つの形式のすべてが読めます。

`std::chrono::system_clock::time_point` と MessagePack のタイムスタンプ拡張の変換も自動です。

```cpp
#include <chrono>

// time_point を書く
auto now = std::chrono::system_clock::now();
std::string buffer;
glz::write_msgpack(now, buffer);

// time_point へ読み戻す
std::chrono::system_clock::time_point decoded;
glz::read_msgpack(decoded, buffer);
```

C++ の時刻をナノ秒の精度でそのままシリアライズできます。構造体のメンバーとしても自然に使えます。

```cpp
struct event {
   std::string name;
   glz::msgpack::timestamp time;       // タイムスタンプをメンバーにする
};

event e{"user_login", {1700000000, 0}};
auto encoded = glz::write_msgpack(e);
```

`std::chrono::duration` は中の数値（`rep`）だけが同じ値の整数や浮動小数点数と同じように書かれます。そのため、duration のフィールドはそれを数値として読み戻すスキーマとも相互運用できます。形式をまたぐ詳細は[`std::chrono` の節](#chrono)にあります。

```cpp
std::chrono::milliseconds ms{12345};
std::string buffer;
glz::write_msgpack(ms, buffer);

std::chrono::milliseconds decoded{};
glz::read_msgpack(decoded, buffer); // decoded.count() == 12345
```

### 構造体 {#msgpack-struct}

構造体は JSON・CBOR・BEVE と同じ形で、メンバー名をキーにした map として書かれます。

```cpp
struct point { int x{}; int y{}; };
glz::write_msgpack(point{1, 2}, buffer); // 82 a1 78 01 a1 79 02  ->  {"x":1,"y":2}
```

16 進の読み方です。`82` は 2 要素の map（fixmap）、`a1 78` は 1 文字の文字列 `"x"`、`01` は整数 1、`a1 79` は文字列 `"y"`、`02` は整数 2 です。MessagePack の最初のバイトが型と長さを兼ねているので、短い値は 1 バイトの見出しで済みます。この読み方は公式の 16 進と JSON の対応から私が補ったものです。

`structs_as_arrays` を指定するとキーを省いてメンバーを位置だけで書きます。

!!! warning "ワイヤー形式の変更"
    Glaze 8.3.0 以前は、`glz::meta` のない構造体を位置だけの配列、`glz::meta` のある構造体を map として書いていました。今はどちらも map です。

### variant と `glz::generic` {#msgpack-variant}

variant は JSON や BEVE と同じく、`glz::meta` の宣言どおりの形になります。

| `glz::meta` | 形 |
| --- | --- |
| `tag` だけ | `{ tag : id, ...メンバー }`（判別子を選択肢の map に混ぜる） |
| `tag` と `content` | `{ tag : id, content : value }`（判別子をどんな形の値とも並べる） |
| どちらもなし | 入っている選択肢の値そのもの |

説明していない variant には、何も足されません。

```cpp
std::variant<int, std::string> v{std::string{"x"}};
glz::write_msgpack(v, buffer); // a1 78  ->  "x"。文字列だけを書いたときとバイトが同じ
```

宣言のない variant を読むときは、選択肢を宣言順に試し型のバイトが合う最初のものを採ります。`int32_t` と `int64_t`、同じフィールド名の 2 つの構造体のようにワイヤー上の形が同じ選択肢は区別できないので、区別が要るなら `tag` を宣言します。

!!! warning "ワイヤー形式の変更"
    Glaze 8.3.0 以前は、すべての variant を 2 要素の配列 `[id, value]` で書いていました。`glz::meta::ids` の宣言がなければ `id` は `glz::name_v`（コンパイラ自身が付ける型の綴り）になり MSVC が書いたバッファを GCC のビルドが読めませんでした。古い Glaze が書いた variant を含む MessagePack は、今の Glaze では読み戻せません。

`glz::generic` は JSON の値の種類だけを持つ variant で、`tag` を宣言しないのでどの実装でも読める素の MessagePack になります。

```cpp
glz::generic_u64 value;
auto ec = glz::read_json(value, R"({"a":[1,2,3],"c":"text"})");

std::string buffer;
ec = glz::write_msgpack(value, buffer); // fixmap(2)。要素ごとの型情報は付かない
```

`glz::generic` へ読むときは JSON に対応のある MessagePack の型をすべて受け付けます。`bin`、`ext`（タイムスタンプ拡張を含む）、予約された `0xC1` は受け付けません。これらは `glz::msgpack::ext` のようにそれを表す型へ読みます。

### 再帰の深さ {#msgpack-depth}

`fixarray` と `fixmap` のネスト 1 段は 1 バイトしかかからないので、小さな悪意のあるバッファが読み込み側のスタックを溢れさせるほど深くなれます。読み込みと値の読み飛ばしは `max_recursive_depth_limit`（256 段）で打ち切り超えると `error_code::exceeded_max_recursive_depth` を返します。公式はここで「構造体は配列として書かれるので、自分自身の `vector` を持つ構造体は構造体 1 つにつき 2 段と数え 128 段で上限に当たる」と書いています。ただし同じ文書の上の方では構造体は map で書かれると書いてあり 2 つの記述は食い違っています。段数の数え方の例としてだけ読んでください。

### バイナリのバッファ {#msgpack-bin}

連続したバイトのバッファ（`std::vector<std::byte>`、`std::vector<unsigned char>`、`std::span<std::byte>`）は小さい MessagePack の `bin*` タグで自動的に書かれます。読み込みも同じ道を通るので任意のバイナリのペイロードを変換用のアダプターなしで往復できます。

```cpp
std::vector<std::byte> blob{std::byte{0x00}, std::byte{0x7F}};
auto encoded = glz::write_msgpack(blob);

std::vector<std::byte> restored;
auto ec = glz::read_msgpack(restored, std::string_view{encoded.value()});
```

### 一部だけ書く・一部だけ読む {#msgpack-partial}

Glaze の共通のオプションの仕組みは、MessagePack でも使えます。JSON ポインターで書くフィールドを選べますし `.partial_read` で、読み込みを途中で打ち切れます。

```cpp
struct user {
   std::string name;
   int64_t id{};
   bool active{};
};

template <> struct glz::meta<user>
{
   using T = user;
   static constexpr auto value = object(&T::name, &T::id, &T::active);
};

static constexpr auto partial = glz::json_ptrs("/name");    // name だけを書く

user u{.name = "Bailey", .id = 42, .active = true};
auto encoded = glz::write_msgpack<partial>(u);

user decoded{.id = 99};                                     // id は 99 のまま残る
auto ec = glz::read_msgpack(decoded, std::string_view{encoded.value()});
// decoded.name は埋まり、id は 99 のまま、active は既定のまま
```

部分的な読み込みは `glz::opts` をそのまま使います。

```cpp
auto ec = glz::read<glz::opts{.format = glz::MSGPACK, .partial_read = true}>(decoded, std::string_view{payload});
```

Glaze は MessagePack の map にあるメンバーだけを更新し、追跡しているフィールドをすべて見終えたところで解析をやめます。大きな文書から数個のキーだけが欲しいときに役立ちます。

### ファイルを扱う関数 {#msgpack-file}

ファイルを扱うときは `glz::write_file_msgpack` と `glz::read_file_msgpack` を使います。エラーの報告の道筋は JSON・TOML と同じです。

```cpp
std::vector<std::byte> buffer{};
glz::write_file_msgpack(u, "user.bin", buffer);        // ファイルへ書く

user restored{};
glz::read_file_msgpack(restored, "user.bin", buffer);  // ファイルから読む
```

これらの関数は連続したバッファならなんでも受け取るので、書き込みと読み込みで同じ `std::vector<std::byte>` を使い回して、余計な確保を避けられます。

### 低レベルの API {#msgpack-low}

もっと細かく制御したいときは汎用の `glz::read` / `glz::write` に `.format = glz::MSGPACK` を指定した `opts` を渡します。できることは未知のキーのエラーをやめる（`.error_on_unknown_keys = false`）、構造体を配列にする（`.structs_as_arrays = true`）、前の節の部分的な読み込みなどです。

```cpp
static constexpr glz::opts permissive{.format = glz::MSGPACK, .error_on_unknown_keys = false};
user flexible{};
glz::read<permissive>(flexible, std::string_view{payload});   // 知らないキーがあっても、エラーにしない
```

MessagePack の読み書きは、JSON や BEVE のバックエンドと同じ中核の仕組みにつながっているので、カスタムの読み書きの関数やラッパーのような仕掛けもそのまま使えます。

## BSON {#bson}

BSON（Binary JSON）は、MongoDB が使うバイナリ形式です。JSON に近い「キーと値の文書」ですが、日付・バイナリ・ObjectId のように JSON にない型を持ちます。ゲームでデータベースに MongoDB を使うサーバーを作るならここが出番です。JSON で反映できる型（集成体の構造体、`glz::meta` をつけたクラス、STL の入れ物、`std::optional`、`std::variant`、カスタムの型）は追加のメタデータなしに BSON にも読み書きできます。

### 仕様への準拠 {#bson-spec}

Glaze は [BSON 1.1 の仕様](https://bsonspec.org/spec.html)を実装しています。対応する要素の型は次のとおりです。BSON の要素は 1 バイトの型コードで始まるので、どの C++ の型がどのコードになるかの索引として使ってください。

| コード | 型 | C++ の対応 |
| --- | --- | --- |
| 0x01 | double | `float`、`double`、`long double` |
| 0x02 | UTF-8 文字列 | `std::string`、`std::string_view`、`const char*` |
| 0x03 | 埋め込み文書 | リフレクトされた構造体、`glz::meta` つきのクラス、`std::map<std::string, T>` |
| 0x04 | 配列 | `std::vector`、`std::array`、`std::list`、`writable_array_t` を満たすもの |
| 0x05 | バイナリ | `glz::bson::binary<Bytes>`、`glz::uuid`（サブタイプ 0x04） |
| 0x07 | ObjectId | `glz::bson::object_id` |
| 0x08 | 真偽値 | `bool` |
| 0x09 | UTC の日時 | `glz::bson::datetime`、`std::chrono::system_clock::time_point` |
| 0x0A | null | `std::optional`、`std::nullptr_t`、空のポインター |
| 0x0B | 正規表現 | `glz::bson::regex` |
| 0x0D | JavaScript | `glz::bson::javascript` |
| 0x10 | int32 | 8・16・32 ビットの整数（32 ビット未満なら符号つきも符号なしも） |
| 0x11 | タイムスタンプ | `glz::bson::timestamp` |
| 0x12 | int64 | 64 ビットの整数、`uint32_t`、`uint64_t`（範囲を検査する） |
| 0x13 | decimal128 | `glz::bson::decimal128`（中身を解釈しない 16 バイトのラッパー） |
| 0x7F / 0xFF | MinKey / MaxKey | `glz::bson::max_key` / `glz::bson::min_key` |

廃止された要素の型（0x06 undefined、0x0C DBPointer、0x0E symbol、0x0F code-with-scope）は、読むときは読み飛ばされ、書くことはできません。

### 最初の一歩 {#bson-start}

```cpp
#include "glaze/bson.hpp"

struct point
{
   double x{};
   double y{};
};

point p{.x = 4.2, .y = 1.3};

// std::string へ書く（std::vector<char> や std::vector<std::byte> でもよい）
auto encoded = glz::write_bson(p);
if (!encoded) {
   // glz::format_error(encoded.error()) で、メッセージが得られる
}

// バッファから読み戻す
point decoded{};
auto ec = glz::read_bson(decoded, std::string_view{encoded.value()});
if (ec) {
   const auto message = glz::format_error(ec, encoded.value());
}
```

`glz::write_bson` と `glz::read_bson` は JSON の関数と並びが同じです。リフレクトされた型、STL の入れ物、文字列のキーの map、カスタムの特殊化のどれでも扱えます。出力バッファ（`std::string`、`std::vector<char>`、`std::vector<std::byte>` など）の版があり書き込みは書いたバイト数を `count` に持つ `error_ctx` を読み込みも同じ型を返します。成功は偽の方なので `if (!ec)` で調べます。

!!! warning "最上位はいつも文書"
    BSON の最上位の値は必ず文書です。`int`、`std::string`、`double` のような基本の型は `write_bson` / `read_bson` でも `opts{.format = glz::BSON}` を指定した汎用の `glz::write` / `glz::read` でも、`no matching function` というコンパイル エラーで拒否されます。1 つの値を送りたいときは構造体か map に包みます。

### 整数の符号化 {#bson-int}

BSON には整数の要素の型が 2 つ（int32 と int64）あります。Glaze は実行時の値ではなく、代入先の型の範囲で選びます。そのため、符号化がスキーマだけから決まります。

| C++ の型 | BSON の要素 |
| --- | --- |
| `int8_t`、`int16_t`、`int32_t`、`uint8_t`、`uint16_t` | int32（0x10） |
| `int64_t`、`uint32_t`、`long`、`long long` | int64（0x12） |
| `uint64_t` | 範囲を検査する int64（0x12）。`INT64_MAX` を超える値は書き込みで `error_code::parse_number_failure` で失敗する（読み込みと同じ扱い） |

読み込みでは int32 と int64 のどちらのタグもどの整数の型にも受け入れられ、実行時に範囲が検査されます。サイズが合わなければ `error_code::parse_number_failure` を返します。整数のタグは `float` / `double` への代入にも広げる変換として受け入れられます。

### 文字列 {#bson-string}

BSON の文字列値（要素の型 0x02）は、所有する型にも所有しない型にも読めます。

`std::string` へ読むとワイヤーのバイトが代入先へコピーされます。読んだ値は入力のバッファより長く生きられます。`std::string_view` へ読むと入力のバッファの中を指すビューになります。確保もコピーもありません。入力が長く生きるとき（たとえばメモリ マップド ファイル）には速さの利点ですが、入力のバッファはそこから読んだすべての `std::string_view` より長く生きなければならないという寿命の規則がつきます。バッファを破棄するとビューがぶら下がりそのあとのアクセスは未定義動作です。コピーを避けたくバッファの寿命を保証できるときだけ `string_view` にして、そうでなければ `std::string` を選びます。

```cpp
// 所有する文字列へコピーする。バッファの寿命に関わらず安全
struct record_owned { std::string name{}; };

// 入力のバッファの中を指す。バッファがレコードより長く生きる必要がある
struct record_view { std::string_view name{}; };
```

### `glz::bson::object_id` {#bson-oid}

12 バイトの ObjectId で、中身を解釈しません。Glaze は固定長のかたまりとして扱います。バイトの意味（時刻、乱数、カウンター）は MongoDB が与えるもので、ライブラリはそれを生成しません。

```cpp
struct document
{
   glz::bson::object_id _id{};   // MongoDB の主キー
   std::string name{};
};
```

### `glz::bson::datetime` と `std::chrono::system_clock::time_point` {#bson-datetime}

BSON の UTC の日時は Unix エポックからのミリ秒を持つ符号つき int64 です。C++ の型は 2 つが対応します。`glz::bson::datetime` は `int64_t ms_since_epoch` を包む直接のラッパーで、生の値が欲しいコード向けです。`std::chrono::system_clock::time_point` は読み書きとも自動で対応づけられます。ミリ秒より細かい精度は `duration_cast<milliseconds>` で切り捨てられます。

```cpp
struct event
{
   std::string name{};
   std::chrono::system_clock::time_point when{};   // ミリ秒に切り捨てて書かれる
};

event e{"login", std::chrono::system_clock::now()};
auto encoded = glz::write_bson(e);
```

### `std::chrono::duration` {#bson-duration}

duration は日時ではありません。中の数値（`rep`）だけがその型に合った BSON の数値の要素で書かれます。32 ビット符号つきまでの `rep` は int32（0x10）、それより広いか符号なしの `rep` は int64（0x12）、浮動小数点数の `rep` は double（0x01）です。BSON の最上位は必ず文書なので、duration は単独の最上位の値ではなく、構造体や map のフィールドとして使います。形式をまたぐ扱いは[`std::chrono` の節](#chrono)にあります。

```cpp
struct timings
{
   std::chrono::milliseconds elapsed{};                  // int64 の要素
   std::chrono::duration<int32_t, std::milli> budget{};  // int32 の要素
};

timings t{std::chrono::milliseconds{1500}, std::chrono::duration<int32_t, std::milli>{200}};
auto encoded = glz::write_bson(t);
```

### `glz::bson::timestamp` {#bson-timestamp}

レプリケーションとシャーディングに使う MongoDB 内部のタイムスタンプです。`datetime` とは別物です。ワイヤー形式は uint64 で、下位 32 ビットがカウンター（increment）、上位 32 ビットがエポックからの秒です。

```cpp
glz::bson::timestamp ts{.increment = 7, .seconds = 1700000000};
```

### `glz::bson::regex` と `glz::bson::javascript` {#bson-regex}

```cpp
glz::bson::regex re{.pattern = "^glaze", .options = "i"};    // 大文字小文字を区別しない
glz::bson::javascript js{.code = "function(x) { return x; }"};
```

正規表現のオプションは MongoDB の習慣に従いアルファベット順の 1 文字です。`i` は大文字小文字を区別しない、`l` はロケール依存、`m` は複数行、`s` はドットが改行にも一致、`u` は Unicode、`x` は冗長な書き方、を表します。

### `glz::bson::decimal128` {#bson-decimal}

中身を解釈しない 16 バイトの IEEE 754-2008 の decimal128 です。`std::float128_t` とは同じ符号化ではありません。あちらは binary128（§3.6）で、BSON の decimal128 は §3.5（十進の仮数部と 10 を底とする指数）です。ラッパーは往復して相互運用するために生のバイトを持つだけで、演算や文字列への変換は対象外です。

### `glz::bson::binary` {#bson-binary}

任意のバイナリのデータとサブタイプの 1 バイトです。

```cpp
glz::bson::binary<std::vector<std::byte>> payload{
   .data = {std::byte{0xDE}, std::byte{0xAD}, std::byte{0xBE}, std::byte{0xEF}},
   .subtype = glz::bson::binary_subtype::generic,   // 汎用
};
```

サブタイプの定数（`glz::bson::binary_subtype`）は次のとおりです。

| 定数 | 値 | 意味 |
| --- | --- | --- |
| `generic` | 0x00 | 既定 |
| `function` | 0x01 | 関数のデータ |
| `uuid_old` | 0x03 | 廃止された UUID の符号化 |
| `uuid` | 0x04 | RFC 9562 の UUID（正規のバイト順） |
| `md5` | 0x05 | MD5 のハッシュ |
| `encrypted` | 0x06 | 暗号化された値 |
| `column` | 0x07 | 圧縮された BSON の列 |
| `sensitive` | 0x08 | 機微なデータ |
| `vector` | 0x09 | 密な数値のベクトル |
| `user_defined_min` | 0x80 | ユーザー定義用に予約された最初のコード |

入れ物の型は自由です。`std::vector<std::byte>`、`std::vector<uint8_t>`、`std::string` などが使えます。

### `glz::uuid` {#bson-uuid}

`glz::uuid` は `glaze/util/uuid.hpp` で定義された 16 バイトの UUID（RFC 9562）です。専用のシリアライザーがあるのは、今のところ BSON だけです。書くときはバイナリのサブタイプ 0x04（正規の RFC 9562 のバイト順）で出します。読むときは 0x04 を受け入れ 0x03（`uuid_old`）は `error_code::syntax_error` で拒否します。

0x03 を意図して拒否しているのは、バイトの並びがドライバーによって違うからです（Java、C#、Python が歴史的に同じ UUID を互換性のない順序で並べていました）。元のドライバーを知らずに復号すると、バイトが黙ってかき混ぜられます。古い 0x03 のデータを使いたいなら元の側で 0x04 に再符号化するか、そのフィールドを `glz::bson::binary<...>` として読んで、自分でバイトを並べ替えます。

ほかの Glaze の形式（JSON、BEVE、CBOR、JSONB、MessagePack など）では `glz::uuid` に専用の特殊化がなく、16 バイトの配列に対する集成体のリフレクションに落ちて、`{"bytes":[...]}` として書かれます。往復はできますがワイヤーの形は正規のハイフンつきの文字列ではありません。それらの形式で文字列の形が欲しいなら `std::string` のフィールドの前後で `glz::to_string(uuid)` と `glz::parse_uuid` を使います。

```cpp
#include "glaze/util/uuid.hpp"

glz::uuid id{};
glz::parse_uuid("550e8400-e29b-41d4-a716-446655440000", id);   // 文字列から UUID へ

struct record { glz::uuid id{}; std::string name{}; };
record r{id, "example"};
auto encoded = glz::write_bson(r);                             // サブタイプ 0x04 で書かれる
```

正規の文字列表現はハイフンつきの 8-4-4-4-12 桁の 16 進です。解析は大文字と小文字の 16 進を受け付け `glz::to_string(uuid)` は常に小文字で出します。

### 配列 {#bson-array}

BSON は配列をキーが 10 進の文字列 `"0"`、`"1"`、`"2"`… の順に並ぶ文書として符号化します。キーの生成は Glaze が内部で行うので、ユーザーのコードからは `std::vector<int>` がほかの入れ物と同じように往復します。

```cpp
std::vector<int32_t> xs{1, 2, 3};
auto encoded = glz::write_bson(xs);
// 全体の長さ | 04 '0' 00 <i32> | 04 '1' 00 <i32> | 04 '2' 00 <i32> | 00
```

つまり、配列の各要素は型コード・キーの文字列（`'0'` と終端の 00）・値、の並びでキーの文字列だけ容量を食います。数値の大きな配列を BSON で送ると、BEVE や CBOR の型つき配列よりはるかに大きくなるというのは、この仕様から言えることです（公式の数字ではありません）。

### オプショナルと無いキー {#bson-optional}

空の `std::optional<T>` のフィールドは Glaze の標準の `skip_null_members` に従います。既定（`skip_null_members = true`）ではキーが文書から丸ごと省かれます。明示的に null にする設定（`skip_null_members = false`）では、キーが要素の型 0x0A（null）で書かれます。

読み込みでキーが無ければ代入先のオプショナルは元のままです。ワイヤー上に明示的な `null` があれば、リセットされます。

```cpp
struct profile { std::string name{}; std::optional<int> age{}; };

profile p{"alice", std::nullopt};
auto encoded = glz::write_bson(p);    // "age" は丸ごと省かれる
```

### 未知のキー {#bson-unknown}

既定では Glaze は未知のキーをエラーにします（`error_code::unknown_key`）。より新しい書き手が作った文書を読むときのように余分なフィールドを許したいなら、許容するオプションを渡します。

```cpp
constexpr auto permissive = glz::opts{.error_on_unknown_keys = false};
auto ec = glz::read_bson<permissive>(value, buffer);
```

### variant {#bson-variant}

`std::variant<...>` は読み込みのとき要素の BSON の型バイトから自動で推定されます。ワイヤー形式にラッパーもタグのフィールドも足されません。書くときは入っている選択肢をそのまま書き読むときは、受け取ったタグを一致する BSON の分類の最初の選択肢に対応づけます。

BSON の分類（null、bool、int、float、string、document、array、binary、uuid、object_id、datetime、timestamp、regex、javascript、decimal128、min_key、max_key）には variant の選択肢を多くても 1 つしか入れられません。`static_assert` でコンパイル時に強制されます。

```cpp
struct message
{
   std::variant<int32_t, std::string> payload{};
};

struct maybe
{
   std::variant<std::monostate, int32_t> count{};   // monostate は、ワイヤー上では null
};

struct record
{
   std::variant<double, std::vector<int32_t>> value{};
};
```

注意点は 6 つあります。

- `std::monostate`（と `std::nullptr_t`、`std::nullopt_t`）は null の分類に数えられ書き込みは BSON の `null`（0x0A）を出します。
- variant の中の `std::optional<T>` は null の分類にだけ合い `T` の分類には合いません。「整数か文字列かどちらか」には `std::variant<std::monostate, int, std::string>` が向きます。
- `int` は variant に float の選択肢だけがあるときその選択肢へ広げられます（逆はありません）。
- `glz::uuid` と `glz::bson::binary<Bytes>` は 1 つの variant に同居できますが、読み込みは `binary<Bytes>` を優先します。サブタイプの検査が寛容だからです。
- 同じ分類の選択肢が 2 つあるものは、コンパイルで拒否されます。たとえば `std::variant<int32_t, int64_t>` や `std::variant<struct_a, struct_b>` です。書き手も読み手もワイヤーのタグだけでは区別できません。JSON のようなタグつき variant の約束事は、今後の予定です。
- これらの規則に合わない variant（上で拒否されるものなど）を符号化するには、`glz::to<glz::BSON, V>` と `glz::from<glz::BSON, V>` を特殊化します。`to` の特殊化は書く要素の型のバイトである `static constexpr uint8_t type_code` を定義する必要があります。

### map {#bson-map}

文字列風のキーを持つ map は BSON の文書として往復します。文字列でないキーの型はコンパイルで拒否されます。BSON のキーはワイヤー上では C の文字列で、キーの黙った不可逆な変換は望ましくないからです。

```cpp
std::map<std::string, int32_t> m{{"a", 1}, {"b", 2}};
auto encoded = glz::write_bson(m);
```

### ファイルを扱う関数 {#bson-file}

```cpp
std::vector<std::byte> buffer{};
glz::write_file_bson(value, "payload.bson", buffer);     // ファイルへ書く

decltype(value) restored{};
glz::read_file_bson(restored, "payload.bson", buffer);   // ファイルから読む
```

### 相互運用の例 {#bson-interop}

仕様にある標準の文書 `{"hello": "world"}` は次のバイト列です。

```text
16 00 00 00                       // 全体の長さ = 22（リトル エンディアン）
02 68 65 6C 6C 6F 00              // 文字列の要素。キーは "hello"
06 00 00 00 77 6F 72 6C 64 00     // 文字列の長さ = 6、"world\0"
00                                // 文書の終端
```

Glaze はこれとまったく同じ並びを出します。

```cpp
struct hello_t { std::string hello{}; };
hello_t h{"world"};
auto encoded = glz::write_bson(h);
// *encoded は、上の 22 バイトとバイト単位で一致する
```

<svg class="fig flow" viewBox="0 0 720 230" role="img" aria-label="BSON の hello world の文書のバイト配置"><text x="14" y="22" class="fig-title">BSON：{"hello":"world"} の 22 バイト</text><rect x="30" y="50" width="120" height="50" rx="4" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="90.0" y="80" text-anchor="middle" style="font-size:11px;font-weight:600">16 00 00 00</text><text x="90.0" y="118" text-anchor="middle" style="font-size:10px">全体の長さ＝22</text><rect x="150" y="50" width="30" height="50" rx="4" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="165.0" y="80" text-anchor="middle" style="font-size:10px;font-weight:600">02</text><text x="165.0" y="118" text-anchor="middle" style="font-size:10px">型</text><rect x="180" y="50" width="180" height="50" rx="4" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="270.0" y="80" text-anchor="middle" style="font-size:11px;font-weight:600">68 65 6C 6C 6F 00</text><text x="270.0" y="118" text-anchor="middle" style="font-size:10px">キー "hello"（C 文字列）</text><rect x="360" y="50" width="120" height="50" rx="4" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="420.0" y="80" text-anchor="middle" style="font-size:11px;font-weight:600">06 00 00 00</text><text x="420.0" y="118" text-anchor="middle" style="font-size:10px">長さ＝6</text><rect x="480" y="50" width="180" height="50" rx="4" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="570.0" y="80" text-anchor="middle" style="font-size:11px;font-weight:600">77 6F 72 6C 64 00</text><text x="570.0" y="118" text-anchor="middle" style="font-size:10px">"world" と終端 00</text><rect x="660" y="50" width="30" height="50" rx="4" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="675.0" y="80" text-anchor="middle" style="font-size:10px;font-weight:600">00</text><text x="675.0" y="118" text-anchor="middle" style="font-size:10px">終端</text><text x="360" y="160" text-anchor="middle" style="font-size:12px">先頭の 4 バイトが文書全体の長さ。要素は「型コード・キー・値」の並びで、最後の 00 で終わる。</text><text x="360" y="182" text-anchor="middle" style="font-size:12px">文字列の長さ 6 は、終端の 00 を数えた値（"world" は 5 文字）。</text><text x="360" y="204" text-anchor="middle" style="font-size:12px">配列は、キーが "0" "1" "2"… の文書として、要素ごとに型コードとキーを持つ。</text></svg>

### BSON から JSON への変換 {#bson-to-json}

`glz::bson_to_json` は BSON のバッファを直接 JSON のバッファへ変換します。

```cpp
std::string json{};
auto ec = glz::bson_to_json(bson, json);
```

BSON の文字列には JSON が持てない制御文字（0x00〜1F）が入れられます。短いエスケープのないものがあると、変換は `error_code::invalid_control_character` で失敗します。残したいときは `escape_control_characters` をオンにします（[BEVE の文字列のエスケープ](#beve-escape)）。

### 未対応・今後の予定 {#bson-future}

公式が挙げているまだ対応していないものです。MongoDB の Extended JSON（canonical と relaxed のモード）は、今後の課題で公式のこの文書はバイナリのワイヤー形式だけを扱っています。decimal128 の演算と文字列変換は、`glz::bson::decimal128` が今のところ中身を解釈しないバイト列なので、将来のバージョンでロスのない文字の解析が足されるかもしれません。廃止された要素の型（0x06 undefined、0x0C DBPointer、0x0E symbol、0x0F code-with-scope）は、前方互換のために読むときは読み飛ばされ書くことはできません。

## JSONB（SQLite のバイナリ JSON） {#jsonb}

SQLite には JSON を扱う関数があります。そこへ JSON の文字列を渡すたびに SQLite の内部で JSON から内部表現への変換が走ります。JSONB は SQLite の `jsonb_*` 関数が使うディスク上の内部表現そのものです。C++ から直接 JSONB を作れば、SQLite の中での JSON から JSONB への変換の手間を省けます。ゲームのローカル データベース（SQLite）に構造体を JSON として入れて検索したいとき（セーブデータの検索や、プレイヤーの設定の保存など）に向いています。Glaze は [SQLite の JSONB](https://sqlite.org/jsonb.html) の読み書きに対応しています。

### 書く・読む・JSON に直す {#jsonb-basic}

```cpp
#include "glaze/jsonb.hpp"

my_struct s{};
std::string buffer{};
auto ec = glz::write_jsonb(s, buffer);   // JSONB で書く
if (!ec) {
   // buffer に正しい SQLite の JSONB の blob が入った。そのまま INSERT できる
}
```

```cpp
my_struct s{};
auto ec = glz::read_jsonb(s, buffer);    // JSONB から読む
if (!ec) {
   // 成功
}
```

JSONB を JSON に直すには `glz::jsonb_to_json` です。

```cpp
auto json = glz::jsonb_to_json(buffer);
if (json) {
   // json.value() は JSON のテキストが入った std::string
}
```

### 要素の型 {#jsonb-types}

JSONB はすべての値を1〜9 バイトのヘッダー（型の 4 ビットと、ペイロードのサイズの 4 ビット）とそれに続くペイロードのバイトで符号化します。要素の型は 13 個（コード 0〜12）あります。

| コード | 名前 | Glaze が書く元 | Glaze が読む先 |
| ---: | --- | --- | --- |
| 0 | NULL | `std::nullptr_t`、空のオプショナル | null を受けられる型 |
| 1 | TRUE | `bool{true}` | `bool` |
| 2 | FALSE | `bool{false}` | `bool` |
| 3 | INT | `std::integral` の型 | `std::integral`、`std::floating_point` |
| 4 | INT5 | （出さない） | `std::integral`、`std::floating_point` |
| 5 | FLOAT | 有限の `float`、`double` | `std::floating_point`、`std::integral` |
| 6 | FLOAT5 | `NaN`、`Infinity`、`-Infinity` | `std::floating_point` |
| 7 | TEXT | `std::string`、文字列リテラル、リフレクトされたフィールド名（JSON のエスケープが要らないとき） | `std::string`、`std::string_view` |
| 8 | TEXTJ | （出さない。後述） | `std::string`（JSON のエスケープを復号する） |
| 9 | TEXT5 | （出さない。後述） | `std::string`（JSON5 のエスケープを復号する） |
| 10 | TEXTRAW | `std::string`、文字列リテラル、リフレクトされたフィールド名（0x20 未満のバイト、`"`、`\` があるとき） | `std::string`、`std::string_view` |
| 11 | ARRAY | `std::vector`、タプル、範囲、`std::array`、リフレクトされた `glaze_array` | 同じ |
| 12 | OBJECT | `std::map`、`std::unordered_map`、`std::pair`、リフレクトされた構造体 | 同じ |

コード 13〜15 は仕様で予約されていて、読み込みで現れると `error_code::syntax_error` を返します。

#### 文字列の型の選び方：TEXT と TEXTRAW {#jsonb-text}

書き込みはすべての文字列を先に走査して、仕様に合う中でいちばん締まった型を選びます。

- TEXT（7）: ペイロードが、すでに正しい JSON の文字列の本体になっている。下流の JSON を出す側（SQLite の `json()` や Glaze 自身の `jsonb_to_json`）は、引用符で包んで `memcpy` するだけで済み 1 バイトずつの走査がありません。
- TEXTRAW（10）: ペイロードに JSON のエスケープが要るバイトが 1 つ以上ある（0x20 未満のバイト、エスケープされていない `"`、エスケープされていない `\`）。下流の JSON を出す側は完全なエスケープの書き込みを走らせます。

走査は書き込みのときの 1 回の O(n) で、その後の JSON を出すたびにペイロードを走査する手間が省けます。よくある場合（制御文字も引用符もない、素の ASCII / UTF-8）は、読む側で走査なしで往復できます。

#### TEXTJ と TEXT5 を出さない理由 {#jsonb-textj}

TEXTJ はペイロードが、すでに JSON のバックスラッシュのエスケープ（`\n`、`\"`、`\uXXXX` など）を含んでいることを求めます。Glaze は生の `std::string` のバイトから始めるので、TEXTJ を出すには走査してしかもエスケープを差し込むことになり、TEXTRAW より確実に手間が多く、blob も大きくなります。見返りは JSON を出す側が本体をそのまま `memcpy` できることだけですが、それは Glaze が出す TEXT がエスケープなしですでに満たしています。元が生のバイトなら TEXTJ が TEXT と TEXTRAW の組に勝つことはありません。

TEXT5 は JSON5 だけのエスケープ（`\xNN`、`\'`、行の継続、`\v`、`\0`）を持ちます。元のエスケープを保った JSON5 のパーサーが作ったときにだけ役立ちます。Glaze には JSON5 の入力の仕組みがないので、保つべき JSON5 のエスケープがありません。ただし、読み込みは SQLite や手で作った blob との相互運用のために 4 つの文字列型すべてを扱います。

#### 前方互換：ペイロードのある NULL / TRUE / FALSE {#jsonb-forward}

SQLite の JSONB の仕様では、古い読み手は要素の型 0（NULL）、1（TRUE）、2（FALSE）をペイロードのサイズが 0 でなくても、名目の値として解釈しなければなりません。将来の仕様の拡張がそのペイロードのバイトに情報を持たせたときに古い読み手を壊さないためです。Glaze はペイロードのバイトを読み飛ばして、名目の値を保ちます。そのような要素を不正だとは判断しません。

#### 読み込みの数値の範囲 {#jsonb-range}

SQLite の JSONB の仕様は、INT と INT5 を 64 ビットまで、FLOAT と FLOAT5 を IEEE-754 の binary64 までに制限していません。ペイロードは ASCII のテキストで、桁の大きさは開いたままです。多倍長の数値を持つ言語（Python の `int` や `float` など）の作り手は、これらの幅からあふれるペイロードを正当に出せます。

Glaze の読み込みは INT と INT5 を `int64_t` / `uint64_t` を FLOAT と FLOAT5 を `double` を、中間に使って解析しそのあと代入先の型へ範囲を検査します。中間の型を超えるペイロードは黙って切り詰めたり飽和させたりせず `error_code::parse_number_failure` を返します。実際には、次のとおりです。

- 整数: `[INT64_MIN, UINT64_MAX]` の外の値は失敗します。その範囲の中では代入先の型（`int8_t`、`uint16_t` など）に対して範囲が検査されます。負の INT5 の 16 進では 2 の補数の端の場合 `|min()| == max()+1` が許されるので、`-0x80000000` は `int32_t` にきれいに入ります。
- 浮動小数点数: ASCII の形を fast-float が `double` に変換できない値は失敗します。`double` の範囲を超える有限の値は IEEE-754 に従って `±無限大` に丸められそれが代入先の浮動小数点型へキャストされます。

多倍長の書き手が作った blob を使うときは、先に検証するかそのフィールドを文字列の選択肢にして読みます。

#### DoS 対策 {#jsonb-dos}

入れ物の読み込みと JSONB から JSON への変換は、再帰を `max_recursive_depth_limit`（256）で打ち切りあふれたら `error_code::exceeded_max_recursive_depth` を返します。信頼できない blob が病的なネストでスタックを溢れさせることはできません。

### 入れ物の符号化の方針 {#jsonb-container}

配列とオブジェクトは子の個数ではなく、ペイロードのバイト数を持ちます。このサイズは子を書き終えるまで分からないので、Glaze の書き込みは先に 9 バイトのヘッダーの枠（`u64_follows` の形）を確保し、子を書き最後に実際のサイズでヘッダーを書き直します。

仕様は最小でないヘッダーを許しているので、Glaze が書く blob は仕様に合っていますが、小さな入れ物では最小の符号化より数バイト大きくなることがあります。

!!! note "SQLite の注意"
    `json_valid(blob, 4)` は Glaze の出力（最小でないヘッダーの正しい形の JSONB）を受け入れます。`json_valid(blob, 8)` は正準な最小ヘッダーの形を要求するので、拒否します。そのほかの SQLite の JSON / JSONB の操作（`json()`、`jsonb()`、`json_extract()`、`json_type()`、`json_array_length()`、パスの検索、`WHERE` の絞り込み）は Glaze の blob に対して正しく動きます。公式は検証したケースを `tests/jsonb_sqlite_test/` に置いています。

### 特殊な浮動小数点数 {#jsonb-float}

標準の JSON には `NaN`、`Infinity`、`-Infinity` の表現がありません。JSONB は JSON5 の能力を受け継いで、FLOAT5 の要素の型で表せ Glaze はこれらを自動で FLOAT5 として書きます。`jsonb_to_json` は出力で SQLite の `json()` の習慣に合わせます。

| FLOAT5 のペイロード | `jsonb_to_json` の出力 |
| --- | --- |
| `NaN` | `null` |
| `Infinity`、`+Infinity` | `9e999` |
| `-Infinity` | `-9e999` |

`9e999` は IEEE-754 の binary64 で表せる範囲の外なので、厳密な JSON のパーサーがこれを `double` に読むと `±無限大` になり値が往復します。より広い浮動小数点型（`long double`、環境によっては 128 ビット形式）をねらうパーサーは、10^999 がその範囲に収まるので、`9e999` を有限の数として受け入れてしまうことがありそのときは無限大の意味が失われます。浮動小数点型の幅をまたいで厳密に保ちたいなら値を JSON のテキストの形に通さず、JSONB のまま持ちます。

### variant {#jsonb-variant}

variant は Glaze の JSON の扱いと同じ道筋に従います。入っている選択肢が直接書かれ配列で包んだり番号を前に付けたりしません。読み込みでは JSONB の型コードのバイトから選択肢を推定します。

```cpp
std::variant<int, std::string> v = std::string("hi");
std::string buf;
glz::write_jsonb(v, buf);   // std::string を直接書いたときと同じバイト
```

自動の推定には variant が JSONB の分類（bool、int、float、string、array、object、null）ごとに多くても 1 つの選択肢を持つことが必要です。JSONB には INT と FLOAT の別の型コードがあるので `std::variant<int, double>` は、Glaze の JSON では推定できなくても、JSONB では自動で推定できます。この検査は読み込み側の `static_assert` でコンパイル時に強制されます。

#### タグつき variant {#jsonb-tagged}

variant が（`glz::meta<T>::tag` で）`tag` を宣言すると、書き込みはタグの組を先頭に付けた OBJECT を出します。表現どうしの比較は公式の `variant-handling.md` にありそのファイルは読んでいません。

```cpp
struct put_op { std::string path; int value; };
struct delete_op { std::string path; bool recursive; };

using op = std::variant<put_op, delete_op>;
template <> struct glz::meta<op> {
   static constexpr std::string_view tag = "op";                  // 判別子のキー名
   static constexpr auto ids = std::array{"put", "delete"};       // 選択肢ごとの id
};

op v = put_op{"/users/42", 7};
glz::write_jsonb(v, buf);   // OBJECT { "op": "put", "path": "/users/42", "value": 7 }
```

タグつき variant は自動で推定できるかの検査を緩めます。タグが読み込みで選択肢を選ぶので、オブジェクトの選択肢を複数持てます。id は文字列でも整数でも使えます。

読み込み側の制約があります。タグは OBJECT の最初のキーでなければなりません。Glaze の書き込みはいつも最初に出すので往復できますが、外部の作り手も同じ約束事に従う必要があり従わないと読み込みは `no_matching_variant_type` を返します。

#### 隣接タグつき variant {#jsonb-adjacent}

`tag` の隣に `content` を宣言すると、すべての選択肢が 2 つのメンバーを持つ OBJECT として書かれます。JSON や BEVE と同じ形なので、1 つの `glz::meta` で 3 つの形式をまかなえます。どんな形の選択肢にも使え上の推定では分けられない、同じ JSONB の分類に属する複数の選択肢も扱えます。

```cpp
using value = std::variant<std::vector<double>, std::deque<double>, int>;
template <> struct glz::meta<value> {
   static constexpr std::string_view tag = "type";                   // 判別子のキー名
   static constexpr std::string_view content = "value";              // 中身のキー名
   static constexpr auto ids = std::array{"vec", "deq", "num"};      // 選択肢ごとの id
};

value v = std::deque<double>{1, 2};
glz::write_jsonb(v, buf);   // OBJECT { "type": "deq", "value": [1, 2] }
```

読み込みは 2 つのキーをどちらの順でも受け入れるので、上の「最初のキー」の制約はここでは当てはまりません。それ以外のキーや 2 つのキーの重複は、既定のオプションでは `unknown_key` のエラーです。`error_on_unknown_keys = false` なら読み飛ばされ最初の出現が採用されます。キーが欠けていると `missing_key` のエラーで、これらのどれかの理由で拒否されたオブジェクトでは、代入先は変わりません。

### 構造を持たない値 {#jsonb-generic}

`glz::generic`（と型つきの variant の `glz::generic_json`）は、そのまま往復できます。固定の C++ のスキーマなしに JSONB の読み書きができます。中身の分からない blob を調べるときや値を動的に組み立てるときに役立ちます。

### SQLite との連携 {#jsonb-sqlite}

Glaze の出力はそのまま JSONB の列に保存できます。

```cpp
glz::write_jsonb(my_value, buf);                                          // JSONB を作る
sqlite3_bind_blob(stmt, 1, buf.data(), int(buf.size()), SQLITE_TRANSIENT); // blob として束縛する
// SQLite の列の型：JSONB
```

読み戻すには `SELECT json(col)` を使うか blob を Glaze の `jsonb_to_json` に通して JSON の文字列にします。

### 高水準の API {#jsonb-api}

```cpp
// 書き込み
error_ctx         glz::write_jsonb<T>(T&& value, Buffer& buffer);          // バッファへ書く
expected<string>  glz::write_jsonb<T>(T&& value);                          // 新しい文字列を返す
error_ctx         glz::write_file_jsonb<T>(T&& value, sv filename, Buffer& scratch);  // ファイルへ書く

// 読み込み
error_ctx         glz::read_jsonb<T>(T& value, const Buffer& buffer);      // 既存の値へ読む
expected<T>       glz::read_jsonb<T>(const Buffer& buffer);                // 値を返す
error_ctx         glz::read_file_jsonb<T>(T& value, sv filename, Buffer& scratch);    // ファイルから読む

// 変換
error_ctx         glz::jsonb_to_json(const Buffer& jsonb, std::string& out);   // 出力先を渡す
expected<string>  glz::jsonb_to_json(const Buffer& jsonb);                     // 文字列を返す
```

`JSONB` をほかの `glz::opts` のフィールドと組み合わせるときは、`glz::set_jsonb<Opts>()` を使います。

### 例外のインターフェース {#jsonb-exceptions}

`#include "glaze/exceptions/jsonb_exceptions.hpp"` すると `glz::ex::` 名前空間に例外を投げる版が使えます。

```cpp
glz::ex::write_jsonb(value, buffer);                          // 失敗したら例外
glz::ex::read_jsonb(value, buffer);
glz::ex::write_file_jsonb(value, "file.jsonb", scratch);
glz::ex::read_file_jsonb(value, "file.jsonb", scratch);
auto json = glz::ex::jsonb_to_json(buffer);                   // std::string を返す
```

いずれも失敗すると `std::runtime_error` を投げます。`__cpp_exceptions` が定義されているときだけ使えます。

### 対応するオプション {#jsonb-opts}

次の `glz::opts` のフィールドが JSONB の読み書きに効きます。

| オプション | 既定 | 効果 |
| --- | --- | --- |
| `error_on_unknown_keys` | `true` | 読み込みで、未知のオブジェクトのキーをエラーにするか黙って読み飛ばすか |
| `error_on_missing_keys` | `false` | 読み込みで、必須（null を受けられない）のリフレクトされたフィールドが無いとエラー |
| `skip_null_members` | `true` | オブジェクトを書くとき null の `optional` / `unique_ptr` / `shared_ptr` を省く |
| `error_on_const_read` | （カスタム） | 代入先が const のときエラーにするか黙って読み飛ばすか |
| `skip_default_members` | （カスタム） | 書くときゼロや空の値と等しいフィールドを省く。独自の opts の構造体に足す必要がある |
| `max_string_length` | （カスタム） | 読み込みで、文字列の確保サイズに上限を付ける |
| `write_function_pointers` | （カスタム） | リフレクトされたオブジェクトのメンバー関数のポインターを出すか、飛ばすか |

（カスタム）と書いたオプションは基本の `glz::opts` 構造体にはありません。`glz::opts` を継承した独自の opts 構造体を作って、フィールドを足します。テキスト形式だけに関わるオプション（`prettify`、`minified`、`comments`、`null_terminated`、`indentation_char`、`escape_control_characters`）は JSONB 自体の読み書きには影響しません。

`jsonb_to_json` は JSON のテキストを作るので、テキストのオプションが効きます。ただし 2 つは固定されています。常に制御文字をエスケープします（JSONB の blob が保存しているのは、元から `\uXXXX` を含んでいたかもしれない JSON 文書だからです）。また、`validate_utf8` を切らない限り UTF-8 を検証します。ほかのバイナリから JSON への変換は、どちらも既定ではしません（[BEVE の文字列のエスケープ](#beve-escape)）。

## CSV {#csv}

CSV（Comma Separated Values）は、表計算ソフトとやり取りできるいちばん手軽な表形式のデータです。ゲームでは敵のパラメーター表やアイテムの一覧のようにプランナーが Excel で編集した表を読み込む場面で使います。Glaze は構造体と標準の map の型を CSV として読み書きできます。

既定では Glaze は構造体を行ごと（row-wise）に書き出します。全部のデータがそろっているならこちらの方が効率が良いからです。列ごと（column-wise）の CSV 形式にも対応しています。入れ物の CSV データを揃えたいなら入れ物の長さを同じにしておく必要があります。

### 関数 {#csv-api}

```cpp
glz::read_csv(obj, buffer);                  // 行ごと
glz::read_csv<glz::colwise>(obj, buffer);    // 列ごと

glz::write_csv(obj, buffer);                 // 行ごと
glz::write_csv<glz::colwise>(obj, buffer);   // 列ごと
```

### 列ごとの読み書きの例 {#csv-example}

次の構造体は各メンバーが「1 列」に対応する入れ物です。

```cpp
struct my_struct
{
   std::vector<int> num1{};                   // 1 列目：整数の列
   std::deque<float> num2{};                  // 2 列目：浮動小数点数の列
   std::vector<bool> maybe{};                 // 3 列目：真偽値の列
   std::vector<std::array<int, 3>> v3s{};     // 4〜6 列目：3 要素の配列（v3s[0]、v3s[1]、v3s[2] の 3 列になる）
};
```

列ごとに読み書きする例です。公式のテスト由来のコードで `expect` は公式のテスト用のマクロです。

```cpp
// 列名の行に続けて、データの行を並べた入力
std::string input_col =
       R"(num1,num2,maybe,v3s[0],v3s[1],v3s[2]
11,22,1,1,1,1
33,44,1,2,2,2
55,66,0,3,3,3
77,88,0,4,4,4)";

    my_struct obj{};

    // 列ごとに読む。失敗していないことを確かめる
    expect(!glz::read_csv<glz::colwise>(obj, input_col));

    expect(obj.num1[0] == 11);                        // 1 列目の最初の行
    expect(obj.num2[2] == 66);                        // 2 列目の 3 行目
    expect(obj.maybe[3] == false);                    // 3 列目の 4 行目（0 は偽）
    expect(obj.v3s[0] == std::array{1, 1, 1});        // 1 行目の v3s
    expect(obj.v3s[1] == std::array{2, 2, 2});
    expect(obj.v3s[2] == std::array{3, 3, 3});
    expect(obj.v3s[3] == std::array{4, 4, 4});

    std::string out{};

    // 列ごとに書く。layout に colwise を指定した opts を使う
    expect(!glz::write<glz::opts{.format = glz::csv, .layout = glz::colwise}>(obj, out));
    expect(out ==
           R"(num1,num2,maybe,v3s[0],v3s[1],v3s[2]
11,22,1,1,1,1
33,44,1,2,2,2
55,66,0,3,3,3
77,88,0,4,4,4
)");

    // ファイルにも書ける
    expect(!glz::write_file_csv<glz::colwise>(obj, "csv_test_colwise.csv", std::string{}));
```

入れ物のメンバーが 1 つの列（配列なら複数の列、`v3s[0]` のような名前）になり 1 行が 1 件のレコードに当たります。

### ヘッダーなしの CSV（構造体の vector） {#csv-headerless}

構造体の `vector` を見出しの行なしで読み書きするには、`opts_csv` の `use_headers` を無効にします。

```cpp
struct data_point { int id; float value; std::string name; };

std::vector<data_point> vec = {
  {1, 10.5f, "Point A"},
  {2, 20.3f, "Point B"}
};

std::string out;
glz::write<glz::opts_csv{.use_headers = false}>(vec, out);   // 見出しなしで書く
// out:
// 1,10.5,Point A\n
// 2,20.3,Point B\n

std::vector<data_point> back;
glz::read<glz::opts_csv{.use_headers = false}>(back, out);   // 見出しなしで読む
```

`use_headers = false` のときフィールドは宣言順に並びます。見出しの行がある CSV を読むときは、その行を飛ばせます。

```cpp
glz::read<glz::opts_csv{
  .use_headers = false,         // 見出しでフィールドを探さない
  .skip_header_row = true       // 先頭の 1 行を捨てる
}>(back, headered_csv_string);
```

### 2 次元配列（行列のような CSV） {#csv-2d}

`std::vector<std::vector<T>>` のような 2 次元配列も読み書きできます。行ごと（既定）の例です。

```cpp
std::string csv = "1,2,3\n4,5,6\n";
std::vector<std::vector<int>> m;
glz::read<glz::opts_csv{.use_headers = false}>(m, csv);
// m == {{1,2,3},{4,5,6}}

std::string out2;
glz::write<glz::opts_csv{.use_headers = false}>(m, out2);   // 同じ形の CSV が出る
```

列ごと（入出力のときに転置する）の例です。

```cpp
std::vector<std::vector<int>> cols = {{1,4},{2,5},{3,6}}; // 3 列
std::string out;
glz::write<glz::opts_csv{.layout = glz::colwise, .use_headers = false}>(cols, out);
// out は、行ごとの CSV：1,2,3\n4,5,6\n

std::vector<std::vector<int>> back;
glz::read<glz::opts_csv{.layout = glz::colwise, .use_headers = false}>(back, out);
// back == cols
```

このほかに 2 つのオプションがあります。`skip_header_row` は読むときに最初の行を飛ばします。見出しを使わずに見出しつきの CSV を 2 次元配列へ取り込むときに役立ちます。`validate_rectangular` は読むときにすべての行の列数が同じであることを強制します。違うと `read` が `constraint_violated` を返し `ctx.custom_error_message` にメッセージを入れます。

### 区切り文字を変える {#csv-delimiter}

既定の区切りはカンマ（`,`）です。`opts_csv` の `delimiter` で変えると TSV、縦棒区切りセミコロン区切りのようなほかのよくある形式にも対応できます。使える区切りは `,`、`\t`、`|`、`;` です。

```cpp
// セミコロン区切り（ヨーロッパのロケールでよく使われる）
glz::read<glz::opts_csv{.delimiter = ';'}>(obj, input);
glz::write<glz::opts_csv{.delimiter = ';'}>(obj, output);

// タブ区切り（TSV）
glz::read<glz::opts_csv{.delimiter = '\t'}>(obj, input);

// 縦棒区切り
glz::read<glz::opts_csv{.delimiter = '|'}>(obj, input);
```

区切りのオプションは構造体、map、2 次元配列、構造体の `vector`、引用符、行ごとと列ごとの両方の配置を含むすべての CSV の機能で使えます。

```cpp
// セミコロン区切りで、列ごとの構造体
std::string input =
   R"(num1;num2;maybe
11;22;1
33;44;0)";

my_struct obj{};
glz::read<glz::opts_csv{.layout = glz::colwise, .delimiter = ';'}>(obj, input);

// 縦棒区切りの 2 次元配列
std::string tsv = "1|2|3\n4|5|6";
std::vector<std::vector<int>> matrix;
glz::read<glz::opts_csv{.use_headers = false, .delimiter = '|'}>(matrix, tsv);
```

対応していない区切りの文字を指定すると、コンパイル エラーになります。

```cpp
// コンパイル エラー：CSV delimiter must be one of: ',' '\t' '|' ';'
glz::write<glz::opts_csv{.delimiter = '.'}>(obj, out);
```

### 引用符と特殊な値 {#csv-quote}

文字列と `char` は必要なときに引用符で囲まれ中の引用符は 2 つ重ねてエスケープされます。引用符で囲んだフィールドは区切り引用符、改行（`\n` と `\r\n` の両方）をそのまま保ちます。空のフィールドは既定値として解析されます（数値なら `0`、文字列なら空、真偽値なら `false`）。真偽値は `true` / `false`（大文字小文字を区別しない）と `0` / `1` を受け付け、空の真偽値のフィールドは `false` になります。有限でない浮動小数点数は `inf`、`-inf`、`nan` と書かれそのトークンから読み戻せます（`+inf`、`+nan`、`-nan` も受け付けます）。トークンは大文字小文字を区別します。

```cpp
std::vector<std::string> row = {"Normal", "Has,comma", "Has \"quotes\"", "Multi\nline"};
std::vector<std::vector<std::string>> m = {row};
std::string out;
glz::write<glz::opts_csv{.use_headers = false}>(m, out);
// out には、正しく引用符で囲まれ、エスケープされた CSV が入る

std::vector<std::vector<std::string>> back;
glz::read<glz::opts_csv{.use_headers = false}>(back, out);   // 往復できる
```

### どちらの API を使うか {#csv-opts}

CSV 固有のオプションを使うには `opts_csv` を使うのが公式の勧めです。

```cpp
glz::write<glz::opts_csv{.layout = glz::colwise, .use_headers = false}>(obj, out);
glz::read<glz::opts_csv{.use_headers = false, .skip_header_row = true}>(obj, in);
```

基本的な場合なら補助の関数（`read_csv`、`write_csv`）も使えます。

## TOML {#toml}

TOML（Tom's Obvious, Minimal Language）は、人が書く設定ファイル向けの形式です。JSON と違ってコメントが書け引用符やカンマが少なく、日付も標準で書けます。ゲームのウィンドウの大きさ・キー配置・難易度の設定のようにプレイヤーや開発者が手で編集するファイルに向いています。Glaze はTOML 1.1 の速い読み書きを持っています。JSON で使っているコンパイル時のリフレクションのメタデータがそのまま TOML にも効くので、`glz::meta` の特殊化を追加の定型コードなしに再利用できます。

### 最初の一歩 {#toml-start}

`glaze/toml.hpp` が高水準の補助関数を出しています。次の例は設定の構造体を書き出して読み込みます。

```cpp
#include "glaze/toml.hpp"

struct retry_policy
{
   int attempts = 5;           // 再試行の回数
   int backoff_ms = 250;       // 待つ時間（ミリ秒）
};

template <>
struct glz::meta<retry_policy>
{
   using T = retry_policy;
   static constexpr auto value = object(&T::attempts, &T::backoff_ms);
};

struct app_config
{
   std::string host = "127.0.0.1";                 // 接続先
   int port = 8080;                                // ポート
   retry_policy retry{};                           // 入れ子の構造体
   std::vector<std::string> features{"metrics"};   // 機能の一覧
};

template <>
struct glz::meta<app_config>
{
   using T = app_config;
   static constexpr auto value = object(&T::host, &T::port, &T::retry, &T::features);
};

app_config cfg{};
std::string toml{};
auto write_error = glz::write_toml(cfg, toml);      // TOML へ書く
if (write_error) {
   const auto message = glz::format_error(write_error, toml);
   // エラーのメッセージを処理する
}

app_config loaded{};
auto read_error = glz::read_toml(loaded, toml);     // TOML から読む
if (read_error) {
   const auto message = glz::format_error(read_error, toml);
   // エラーのメッセージを処理する
}
```

`glz::write_toml` と `glz::read_toml` は `error_ctx` を返します。エラーがあったときに真になるので、`glz::format_error` に渡すと人が読める説明が得られます。

### TOML の入力の例 {#toml-input}

上の `app_config` はインライン テーブルとドットつきのキーの両方を受け付けます。次のどちらの書き方でも同じオブジェクトが埋まります。

```toml
host = "0.0.0.0"
port = 9000
features = ["metrics", "debug"]

retry = { attempts = 6, backoff_ms = 500 }
```

```toml
host = "0.0.0.0"
port = 9000
features = ["metrics", "debug"]

retry.attempts = 6
retry.backoff_ms = 500
```

Glaze は標準の TOML の数値の形式（2 進、8 進、16 進）、引用符つきと複数行の文字列、配列、インライン テーブル、コメント（`#`）を理解します。

### テーブルの配列 {#toml-aot}

Glaze はオブジェクトの `std::vector` の読み書きに TOML のテーブルの配列の書き方（`[[配列名]]`）に対応しています。構造のあるデータの配列をすっきり読みやすく書けます。

#### 基本のテーブルの配列 {#toml-aot-basic}

```cpp
struct product
{
   std::string name;      // 商品名
   int sku;               // 品番
};

template <>
struct glz::meta<product>
{
   using T = product;
   static constexpr auto value = object(&T::name, &T::sku);
};

struct catalog
{
   std::string store_name;           // 店名
   std::vector<product> products;    // 商品の配列
};

template <>
struct glz::meta<catalog>
{
   using T = catalog;
   static constexpr auto value = object(&T::store_name, &T::products);
};

catalog c{
   "Hardware Store",
   {{"Hammer", 738594937}, {"Nail", 284758393}}
};

std::string toml{};
glz::write_toml(c, toml);
```

出力は次のようになります。

```toml
store_name = "Hardware Store"
[[products]]
name = "Hammer"
sku = 738594937

[[products]]
name = "Nail"
sku = 284758393
```

#### 入れ子のテーブルの配列 {#toml-aot-nested}

Glaze は入れ子の配列をドットつきのパス（`[[親.子]]`）で、TOML の仕様に合う形に出力します。

```cpp
struct variety
{
   std::string name;
};

struct fruit
{
   std::string name;
   std::vector<variety> varieties;
};

struct fruit_basket
{
   std::vector<fruit> fruits;
};

fruit_basket basket{
   {{"apple", {{"red delicious"}, {"granny smith"}}},
    {"banana", {{"cavendish"}}}}
};

std::string toml{};
glz::write_toml(basket, toml);
```

```toml
[[fruits]]
name = "apple"
[[fruits.varieties]]
name = "red delicious"

[[fruits.varieties]]
name = "granny smith"

[[fruits]]
name = "banana"
[[fruits.varieties]]
name = "cavendish"
```

#### テーブルの配列を読む {#toml-aot-read}

Glaze はテーブルの配列の書き方を次のものを含めて正しく読みます。同じ配列へ追記する複数の `[[name]]` の節、空のテーブルの項目（`[[name]]` のすぐ次に別の `[[name]]` が来る）、`[[親.子]]` のような入れ子のドットつきのパス、要素の部分テーブル（`[name.sub]`、直近の `[[name]]` を埋める）です。

```cpp
std::string input = R"(
[[products]]
name = "Hammer"
sku = 738594937

[[products]]

[[products]]
name = "Nail"
sku = 284758393
)";

catalog c{};
glz::read_toml(c, input);
// c.products.size() == 3（2 つ目の項目は空で、既定値のまま）
```

`[name.sub]` の見出しは TOML v1.0.0 に従い直近の `[[name]]` が開いた要素の部分テーブルを指します。

```toml
[[products]]
name = "Hammer"

[products.origin]     # "Hammer" のもの
country = "US"

[[products]]
name = "Nail"

[products.origin]     # "Nail" のもの
country = "DE"
```

#### 書き込みの順序 {#toml-order}

Glaze は仕様に合う順序で TOML を書きます。値が 1 つのキーと値の組が、テーブルとテーブルの配列の節より前に来ます。これで出力がどの準拠した読み手でも解析できる正しい TOML になります。

#### インライン テーブル {#toml-inline}

既定ではオブジェクトの `std::vector` はテーブルの配列（`[[name]]`）の書き方になります。インライン テーブルの書き方（`[{...}, {...}]`）にする方法は 2 つあります。

全体のオプション `glz::toml_opts`: 標準の `write<>` の窓口に `glz::toml_opts` を渡すとオブジェクトの配列がすべてインラインの書き方になります。

```cpp
struct product
{
   std::string name;
   int sku;
};

struct catalog
{
   std::string store_name;
   std::vector<product> products;
};

catalog c{"My Store", {{"Widget", 100}, {"Gadget", 200}}};
std::string toml{};
glz::write<glz::toml_opts{true}>(c, toml);  // inline_arrays = true
```

```toml
store_name = "My Store"
products = [{name = "Widget", sku = 100}, {name = "Gadget", sku = 200}]
```

`glz::toml_opts` は `glz::opts` を継承していて形式固有のオプションの推奨の形に従っています。何度も使うなら名前のついた定数にします。

```cpp
constexpr glz::toml_opts inline_toml{true};
glz::write<inline_toml>(c, toml);
```

フィールドごとのオプション `glz::inline_table`: きめ細かく制御したいなら `glz::meta` の定義の中で `glz::inline_table` のラッパーを使い、どのフィールドをインラインにするかを指定します。

```cpp
template <>
struct glz::meta<catalog>
{
   using T = catalog;
   // このフィールドだけ、inline_table のラッパーを使う
   static constexpr auto value = object(&T::store_name, "products", glz::inline_table<&T::products>);
};

catalog c{"My Store", {{"Widget", 100}, {"Gadget", 200}}};
std::string toml{};
glz::write_toml(c, toml);  // 普通の write_toml だが、products はインラインの書き方になる
```

もっとコンパクトな表現にしたいとき配列の要素がフィールドの少ない単純なオブジェクトのときに便利です。

### 読み書きのカスタム {#toml-custom}

`glz::custom<Read, Write>` は JSON とまったく同じように TOML でも使えます。キーに読み込みで使うセッターと書き込みで使うゲッターを結びつけるので、メンバーを変換したり検証したりアクセサーの後ろに隠したりできます。

```cpp
struct settings
{
   uint64_t port{};

   void set_port(const std::string& s) { port = std::stoull(s); }   // 読み込み：文字列から変換する
   uint64_t get_port() const { return port; }                       // 書き込み：数値を返す
};

template <>
struct glz::meta<settings>
{
   using T = settings;
   static constexpr auto value = object("port", custom<&T::set_port, &T::get_port>);
};
```

```toml
port = "8080"   # 文字列として読み、uint64_t として保持する
```

メンバー ポインター、メンバー関数、`std::function` のメンバー、ラムダが使えます。`glz::context&` も受け取る 3 引数のラムダの形ならセッターが自分でエラーを報告できます。

```cpp
static constexpr auto read_port = [](settings& s, int port, glz::context& ctx) {
   if (port < 1024) {
      ctx.error = glz::error_code::constraint_violated;      // 制約違反として報告する
      ctx.custom_error_message = "port is reserved";         // 利用者に見せる文
   }
   else {
      s.port = port;
   }
};
```

書くだけで読み戻さないキーには読み込みの処理として `glz::skip{}` を使います。

入れ子のオブジェクトを公開するカスタムのゲッターは、同じ型の普通のフィールドの配置と合わせて、`[table]` として書かれます。オブジェクトの列を公開するカスタムのゲッターは、`[[テーブルの配列]]` ではなくインラインの配列として書かれます。リーダーがテーブルの配列の節をセッターに戻せないからです。

TOML には null がないので、空の `std::optional`（や null のポインター）を返すカスタムのゲッターは、普通の null になれるフィールドと同じく、キーごと省かれます。

### 汎用の API を使う {#toml-generic-api}

便利な関数は汎用の `glz::read` / `glz::write` の仕組みを呼んでいます。JSON で使っているオプションの構造体をそのまま使い形式だけを TOML に切り替えられます。

```cpp
std::string_view config_text = R"(
host = "0.0.0.0"
port = 9000
retry.attempts = 4
retry.backoff_ms = 200
extra.flag = true
)";

app_config cfg{};
auto ec = glz::read<glz::opts{.format = glz::TOML, .error_on_unknown_keys = false}>(cfg, config_text);
if (ec) {
   const auto message = glz::format_error(ec, config_text);
   // 未知のフィールドや解析の問題を処理する
}
```

`.error_on_unknown_keys = false` にするとリフレクトされたメンバーに対応しないドットつきのキーは、きれいに読み飛ばされます。`glz::opts` のほかのオプション（`.skip_null_members` や `.error_on_missing_keys` など）も同じように組み合わせられます。

### 必須のキー {#toml-required}

`.error_on_missing_keys = true` は null になれないすべてのリフレクトされたフィールドが、文書によって代入されることを要求し、代入されなかった最初のものを名指しして `glz::error_code::missing_key` を報告します。

```cpp
struct config
{
   std::string host{};
   uint16_t port{};
   std::string topic{};
};

std::string_view toml = R"(
host = "localhost"
port = 1883
)";

config cfg{};
auto ec = glz::read<glz::opts{.format = glz::TOML, .error_on_missing_keys = true}>(cfg, toml);
// ec.ec == glz::error_code::missing_key, ec.custom_error_message == "topic"
```

どのフィールドが必須になるかは `glz::meta<T>::requires_key` というカスタマイズ ポイントを含めほかのすべての形式と同じ規則に従います（[Glaze：JSON の詳細](glaze-json.md#required)）。

キーは TOML が文書に許すどの方法で届いても、代入されたとみなされます。キーと値の行、ドットつきのキー、`[table]` の見出しインライン テーブルのどれでもです。1 つの構造体が文書の複数の場所から埋められることがあるので検査は、テーブルの本体が終わる場所ではなく、文書全体を読み終えたあとで 1 度だけ行われます。

```toml
[server]
host = "h"
port = 1

[logging]      # [server] の前半と後半の間にある、関係のないテーブル
level = "info"

[server.tls]   # これでも server.tls が埋まる
enabled = true
```

テーブルの配列の要素はそれぞれ別に検査されます。1 つの不完全な `[[items]]` の項目はほかの項目が完全でもエラーです。

書き込み側も同じ仕組みです。

```cpp
std::string toml{};
auto write_ec = glz::write<glz::opts{.format = glz::TOML, .skip_null_members = false}>(cfg, toml);
if (write_ec) {
   const auto message = glz::format_error(write_ec, toml);
   // 書き込みの問題を処理する
}
```

`glz::read` も `glz::write` も `error_ctx` を返すので、実際のコードでは結果を確かめるのを忘れないでください。

### 空の文書 {#toml-empty}

キーのない TOML の文書は正しく、空のバッファもそれに含まれます。構造体はコメントだけの文書のときと同じく、今の値を保ちます。そのため、メンバーがすべて空の `std::optional` の構造体は、書き出した `""` を読み戻せます。`glz::generic` と map の選択肢を持つ variant は、空のテーブルになります。`error_on_missing_keys` で空の文書を読むと構造体に必須のキーがあれば `missing_key` を返します。

`int`、`std::string`、`std::vector` のように文書を保持できない代入先は、空のバッファに対してこれまでどおり `glz::error_code::no_read_input` を返します。

### 重複するキー {#toml-dup}

TOML v1.0.0 が要求するとおりキーは 1 度しか定義できません。繰り返す文書を読むと `glz::error_code::syntax_error` を返し、最初の値が保たれます。繰り返された行、繰り返されたドットつきのキー、繰り返された `[table]` の見出しの下の同じキー、インライン テーブルの中の繰り返されたキー、すでに丸ごと書かれた値を延長する後続の行（`a = { ... }` のあとの `[a]` や `arr = [ ... ]` のあとの `[[arr]]`）が対象です。

```toml
role = "user"
role = "admin"  # syntax_error
```

判断は代入先ではなく文書に対して行われます。読む前に map が持っていたキーは上書きされるので、既定の項目を持つ map のメンバーや同じオブジェクトへの 2 度目の読み込みは、JSON と同じ振る舞いです。map のほかのキーはそのままです。

### ファイルとバッファ {#toml-file}

ファイルを扱う補助の関数もあります。

```cpp
std::string buffer{};
glz::write_file_toml(cfg, "config.toml", buffer); // シリアライズに成功したら、ディスクへ書く

app_config loaded{};
glz::read_file_toml(loaded, "config.toml", buffer);
```

`glz::read_toml` は `std::string`、`std::string_view`、連続した文字のバッファならなんでも受け取ります。

### 日付と時刻 {#toml-datetime}

Glaze は [TOML v1.1.0 の日時の型](https://toml.io/en/v1.1.0#local-date-time)に完全に対応しています。日時は TOML で（引用符つきの文字列ではなく）第一級の値です。これで `std::chrono` の型を TOML のネイティブな日時の形式で自然にシリアライズできます。

#### TOML の日時の型 {#toml-dt-types}

TOML には 4 種類の日時の型がありそれぞれ特定の C++ の chrono の型に対応します。

| TOML の型 | C++ の型 | 形式の例 |
| --- | --- | --- |
| オフセットつきの日時 | `std::chrono::system_clock::time_point` | `2024-06-15T10:30:45Z` |
| ローカルの日時 | `std::chrono::system_clock::time_point` | `2024-06-15T10:30:45` |
| ローカルの日付 | `std::chrono::year_month_day` | `2024-06-15` |
| ローカルの時刻 | `std::chrono::hh_mm_ss<Duration>` | `10:30:45.123` |

#### オフセットつきの日時（`system_clock::time_point`） {#toml-dt-offset}

`std::chrono::system_clock::time_point` は UTC の引用符なしの TOML のオフセットつきの日時として書かれます。

```cpp
#include "glaze/toml.hpp"
#include <chrono>

auto now = std::chrono::system_clock::now();
std::string toml = glz::write_toml(now).value();
// 出力：2024-12-13T15:30:45Z（引用符なし）
```

解析は RFC 3339 の複数の形に対応します。

```cpp
std::chrono::system_clock::time_point tp;

// Z で終わる UTC
glz::read_toml(tp, "2024-12-13T15:30:45Z");

// 小文字の z も許される
glz::read_toml(tp, "2024-12-13T15:30:45z");

// T の代わりに空白で区切る（TOML の仕様どおり）
glz::read_toml(tp, "2024-12-13 15:30:45Z");

// タイムゾーンのオフセットつき
glz::read_toml(tp, "2024-12-13T15:30:45+05:00");
glz::read_toml(tp, "2024-12-13T15:30:45-08:00");

// 小数の秒つき
glz::read_toml(tp, "2024-12-13T15:30:45.123456Z");

// 秒なし（TOML の仕様どおり）
glz::read_toml(tp, "2024-12-13T15:30Z");

// ローカルの日時（タイムゾーンなし。UTC として扱う）
glz::read_toml(tp, "2024-12-13T15:30:45");
```

#### ローカルの日付（`year_month_day`） {#toml-dt-date}

`std::chrono::year_month_day` は引用符なしの TOML のローカルの日付として書かれます。

```cpp
using namespace std::chrono;

year_month_day date{year{2024}, month{6}, day{15}};
std::string toml = glz::write_toml(date).value();
// 出力：2024-06-15（引用符なし）

// 読む
year_month_day parsed;
glz::read_toml(parsed, "2024-12-25");
// parsed.year() == 2024, parsed.month() == December, parsed.day() == 25
```

#### ローカルの時刻（`hh_mm_ss`） {#toml-dt-time}

`std::chrono::hh_mm_ss<Duration>` は引用符なしの TOML のローカルの時刻として書かれます。

```cpp
using namespace std::chrono;

// 秒の精度
hh_mm_ss<seconds> time_sec{hours{10} + minutes{30} + seconds{45}};
std::string toml = glz::write_toml(time_sec).value();
// 出力：10:30:45

// ミリ秒の精度
hh_mm_ss<milliseconds> time_ms{hours{10} + minutes{30} + seconds{45} + milliseconds{123}};
toml = glz::write_toml(time_ms).value();
// 出力：10:30:45.123
```

読むときは小数の秒と省略できる秒に対応します。

```cpp
using namespace std::chrono;

hh_mm_ss<milliseconds> time{milliseconds{0}};

// 標準の形式
glz::read_toml(time, "23:59:59");

// 小数の秒つき
glz::read_toml(time, "12:30:45.500");

// 秒なし（TOML の仕様どおり）
glz::read_toml(time, "14:30");
```

#### 日時のフィールドを持つ構造体 {#toml-dt-struct}

日時の型は構造体の中でも自然に使えます。

```cpp
struct Event {
    std::string name;
    std::chrono::system_clock::time_point timestamp;          // オフセットつきの日時
    std::chrono::year_month_day date;                         // ローカルの日付
    std::chrono::hh_mm_ss<std::chrono::seconds> start_time;   // ローカルの時刻
};

Event event{
    "Meeting",
    std::chrono::system_clock::now(),
    std::chrono::year_month_day{std::chrono::year{2024}, std::chrono::month{6}, std::chrono::day{15}},
    std::chrono::hh_mm_ss<std::chrono::seconds>{std::chrono::hours{14} + std::chrono::minutes{30}}
};

auto toml = glz::write_toml(event).value();
```

```toml
name = "Meeting"
timestamp = 2024-06-15T14:30:00Z
date = 2024-06-15
start_time = 14:30:00
```

#### duration の型 {#toml-dt-duration}

`std::chrono::duration` の型は TOML の日時ではなく、数値の個数として書かれます。

```cpp
std::chrono::seconds sec{3600};
std::string toml = glz::write_toml(sec).value();  // "3600"

std::chrono::milliseconds ms{};
glz::read_toml(ms, "12345");  // ms.count() == 12345
```

独自の周期を含むどの duration の型でも同じです。

```cpp
std::chrono::hours h{24};               // "24"
std::chrono::nanoseconds ns{123456789}; // "123456789"

// 浮動小数点数の rep
std::chrono::duration<double, std::milli> ms{123.456};  // "123.456"
```

#### steady_clock と high_resolution_clock {#toml-dt-steady}

`std::chrono::steady_clock::time_point` と `std::chrono::high_resolution_clock::time_point` はエポックが実装依存なので、数値の個数として書かれます。

```cpp
auto start = std::chrono::steady_clock::now();
std::string toml = glz::write_toml(start).value();  // 数値の個数

std::chrono::steady_clock::time_point parsed;
glz::read_toml(parsed, toml);  // 正確に往復する
```

日時の型の対応のまとめです。

| C++ の型 | TOML の形式 | 出力の例 |
| --- | --- | --- |
| `system_clock::time_point` | オフセットつきの日時 | `2024-06-15T10:30:45Z` |
| `year_month_day` | ローカルの日付 | `2024-06-15` |
| `hh_mm_ss<seconds>` | ローカルの時刻 | `10:30:45` |
| `hh_mm_ss<milliseconds>` | ローカルの時刻 | `10:30:45.123` |
| `duration<Rep, Period>` | 数値 | `3600` |
| `steady_clock::time_point` | 数値 | `123456789012345` |

### variant と汎用の型 {#toml-variant}

Glaze は TOML のシリアライズと逆シリアライズで `std::variant` と汎用の JSON の型（`glz::generic`、`glz::generic_i64`、`glz::generic_u64`）に対応しています。データの構造がコンパイル時に分からない、スキーマなしの解析ができます。

#### `std::variant` {#toml-variant-std}

どの `std::variant` も TOML にできます。書くときは今入っている選択肢が直接書かれます。

```cpp
#include "glaze/toml.hpp"

std::variant<int, double, std::string, bool> value = 42;
std::string toml = glz::write_toml(value).value();
// 出力：42

value = "hello";
toml = glz::write_toml(value).value();
// 出力："hello"

value = true;
toml = glz::write_toml(value).value();
// 出力：true
```

読むときは Glaze が TOML の値の型を自動で見分け合う variant の選択肢を選びます。

```cpp
std::variant<int64_t, double, std::string, bool> value;

glz::read_toml(value, "42");        // int64_t{42} が入る
glz::read_toml(value, "3.14");      // double{3.14} が入る
glz::read_toml(value, "\"text\"");  // std::string{"text"} が入る
glz::read_toml(value, "true");      // bool{true} が入る
```

インライン テーブルは値がオブジェクトだと教えてくれますが、どのオブジェクトの選択肢かは教えません。Glaze は最初のオブジェクトの選択肢で解析し、合わなければ巻き戻して、ほかの選択肢を 1 つずつ試し、きれいに読めた最初のものを採ります。

```cpp
struct point { int x{}; int y{}; };
struct pair { std::string a{}; int b{}; };

struct config
{
   std::variant<point, pair> v{};
};

config cfg{};
glz::read_toml(cfg, R"(v = { a = "s", b = 2 })");  // cfg.v には pair が入る
```

どの選択肢も合わないときに報告されるエラーは、最初のオブジェクトの選択肢のものです。

`error_on_unknown_keys = true` のときは `missing_key` の失敗はそれより先へ試し直されません。それは自分の設定した `error_on_missing_keys` の厳しさが働いたものなので、不完全な `point` を `pair` で答えるのではなく、不完全だと報告します。未知のキーを読み飛ばす設定のときは 2 つの場合は区別できません（間違った選択肢も `missing_key` で失敗するため）。そのため残りの選択肢も試され単に不完全なだけの選択肢は、ほかに合うものがないので自分のエラーを報告します。

試し直しは 1 回の読み込みごとの推測の予算で制限されるので、曖昧な variant の入れ子が、指数関数的な時間にならないようになっています。予算を使い切ったら残りの選択肢は試されず失敗が確定します。

どの選択肢も試される可能性があるので、すべてのオブジェクトの選択肢のリーダーが実体化されます。TOML として読めない選択肢を持つ variant は、どの文書もそれを選ばなくても、コンパイルできません（JSON と同じです）。

#### 汎用の JSON の型 {#toml-generic}

汎用の JSON の型を使うと任意の TOML のデータを手軽に解析できます。

| 型 | 整数の保存先 | 使いどころ |
| --- | --- | --- |
| `glz::generic` | `double` | 汎用。浮動小数点数の精度を保つ |
| `glz::generic_i64` | `int64_t` | 整数を正確に保ちたいとき |
| `glz::generic_u64` | 正なら `uint64_t`、負なら `int64_t` | 大きな正の整数が要るとき |

`glz::generic` の使い方です。

```cpp
#include "glaze/toml.hpp"

glz::generic data;
std::string input = R"(
name = "config"
port = 8080
rate = 0.5
enabled = true
tags = ["web", "api"]
)";

auto ec = glz::read_toml(data, input);

// 解析したデータにアクセスする
auto& obj = std::get<glz::obj>(data);
auto& name = std::get<std::string>(obj["name"]);   // "config"
auto& port = std::get<double>(obj["port"]);        // 8080.0（整数も double になる）
auto& rate = std::get<double>(obj["rate"]);        // 0.5
auto& enabled = std::get<bool>(obj["enabled"]);    // true
auto& tags = std::get<glz::arr>(obj["tags"]);      // ["web", "api"]
```

整数を正確に保ちたいときは `glz::generic_i64` です。

```cpp
glz::generic_i64 data;
glz::read_toml(data, "value = 9007199254740993");  // JavaScript の安全な整数より大きい

auto& obj = std::get<glz::obj_i64>(data);
auto& value = std::get<int64_t>(obj["value"]);  // 正確：9007199254740993
```

大きな符号なしの整数を扱うときは `glz::generic_u64` です。

```cpp
glz::generic_u64 data;
glz::read_toml(data, "big = 18446744073709551615");  // uint64_t の最大値

auto& obj = std::get<glz::obj_u64>(data);
auto& big = std::get<uint64_t>(obj["big"]);  // 18446744073709551615
```

負の整数は u64 のモードでも `int64_t` で保存されます。

```cpp
glz::generic_u64 data;
glz::read_toml(data, "negative = -42");

auto& obj = std::get<glz::obj_u64>(data);
auto& negative = std::get<int64_t>(obj["negative"]);  // -42 が int64_t で入る
```

#### 型の見分け方 {#toml-detect}

variant や汎用の型へ読むときは、次の規則で TOML の値の型を決めます。

| TOML の書き方 | 見分けた型 |
| --- | --- |
| `"..."` または `'...'` | 文字列 |
| `true` または `false` | 真偽値 |
| `[...]` | 配列 |
| `.`、`e`、`E`、`inf`、`nan` を含む数 | 浮動小数点数 |
| それ以外の数 | 整数 |

`glz::generic_u64` のモードでは `-` で始まる数が `int64_t`、正の数が `uint64_t` で保存されます。

汎用の型と map の選択肢を持つ variant は、ルートの TOML の文書全体も受け取れます。`key = value` の行か `[table]` や `[[テーブルの配列]]` の見出しで、文書だと見分けテーブルは map の選択肢へ入ります（テーブルの配列とその部分テーブルも含みます）。`[1, 2, 3]` のような素の配列はこれまでどおり配列として読まれます。

要素が 1 つの配列のテキストは見出しにもなりえます。`[1]`、`["a"]`、`[[1]]` はそれだけなら配列として、あとに何かが続くなら見出しとして読まれます。たとえば、`[1]` だけなら配列で `[1]` のあとに `x = 2` が続くならテーブル `{"1": {"x": 2}}` です。`[server]` のように配列の要素にはなれないキーは、いつも見出しです。

#### 汎用の型を書く {#toml-generic-write}

汎用の型は TOML へ書き戻せます。

```cpp
glz::generic_i64 data;
auto& obj = data.emplace<glz::obj_i64>();   // オブジェクトとして初期化する
obj["name"] = "example";
obj["count"] = int64_t{42};
obj["enabled"] = true;

std::string toml = glz::write_toml(data).value();
```

```toml
name = "example"
count = 42
enabled = true
```

#### 入れ子の配列 {#toml-nested-array}

入れ子の配列は読み込みに対応しています。

```cpp
glz::generic data;
glz::read_toml(data, "[[1, 2], [3, 4], [5, 6]]");

auto& arr = std::get<glz::arr>(data);
auto& inner = std::get<glz::arr>(arr[0]);
auto& val = std::get<double>(inner[0]);  // 1.0
```

#### map の型（`std::map`、`std::unordered_map`） {#toml-map}

TOML の文書を `std::map<std::string, T>` や `std::unordered_map<std::string, T>` のような map の型へ直接読めます。

```cpp
std::map<std::string, int64_t> config;
std::string toml = R"(
port = 8080
timeout = 30
retries = 3
)";

auto ec = glz::read_toml(config, toml);
// config["port"] == 8080
// config["timeout"] == 30
// config["retries"] == 3
```

テーブルの節にも使えます。

```cpp
std::map<std::string, std::map<std::string, std::string>> config;
std::string toml = R"(
[database]
host = "localhost"
user = "admin"

[cache]
driver = "redis"
)";

auto ec = glz::read_toml(config, toml);
// config["database"]["host"] == "localhost"
// config["cache"]["driver"] == "redis"
```

#### 制限 {#toml-limits}

`null` の値については TOML にネイティブの null の型がありません。null を持つ構造体のフィールドや map の項目（空の `std::optional`、null のポインター、null を持つ variant や `glz::generic`）は、キーごと省かれます。配列とタプルの中では variant の null の選択肢（`glz::generic` の null など）は空の文字列 `""` で書かれ、`std::optional<int>` のような型つきの null になれるものが空だと書き込みが `glz::error_code::feature_not_supported` で失敗します。リーダーは null を作りません。値の欠落（`a =`、`{u = }`、`[1, , 2]`）は `syntax_error` です。

型の変換についてはパーサーは型を強制的に変換しません。見分けた型に合う variant の選択肢がなければ、エラーを返します。

map の中のテーブルの配列は `[[テーブルの配列]]` の書き方が、map の型へ読むときには完全には対応していません。このパターンには構造体ベースの型を使います。

### 制御文字 {#toml-control}

TOML v1.0.0 は文字列、キー、コメントから生の制御文字を除外します。1 行の基本文字列とリテラル文字列、コメントには C0 の範囲でタブだけが入れられ複数行の形（`"""` と `'''`）には、さらに改行（LF）と復帰（CR）が入れられます。DEL（`0x7F`）はどれからも除外されます。

読み込みは生の制御バイトを `error_code::invalid_control_character` で拒否します。

```cpp
struct config { std::string note{}; };

config c{};
auto ec = glz::read_toml(c, "note = \"a\x01" "b\"");
// ec == glz::error_code::invalid_control_character
```

制御文字を運ぶ正式な方法はエスケープで、これまでどおり受け付けられます。

```cpp
auto ec = glz::read_toml(c, R"(note = "a\u0001b")");
// ec は空。c.note == "a\x01" "b"
```

書き込みではエスケープはすべての文字列に検査の手間がかかるので、JSON と同じく既定ではオフで、バイトが与えられたまま書かれます。

```cpp
config out{std::string("a\x01" "b")};
std::string buffer{};
(void)glz::write_toml(out, buffer);
// buffer には生の 0x01 が入る。これは正しい TOML ではない
```

`escape_control_characters` をオンにすると `\u00XX` として書かれ文書が往復できます。

```cpp
struct escape_opts : glz::toml_opts {
   bool escape_control_characters = true;     // 制御文字をエスケープする
};

(void)glz::write<escape_opts{}>(out, buffer);
// buffer == R"(note = "a\u0001b")"
```

短いエスケープのある文字（`\t`、`\n`、`\r`、`\"`、`\\`）はそれを使い残りは `\u00XX` になります。

map のキーは別の扱いです。裸のキーでないものは引用符つきの基本文字列として書かれその制御文字は、オプションに関わらず常にエスケープされます。そこに生の制御バイトがあると、不正な TOML として再解析され周りの構造が変わってしまうので、キーの正しさはオプションに任されません。

## YAML {#yaml}

YAML はインデントで構造を表す読みやすい設定ファイルの形式です。TOML と並んで人が手で書き換える設定に使われます。引用符が要らず長い文章（複数行の説明文）を書きやすく、同じ値をあちこちに使い回す仕組み（アンカー）もあります。Glaze は YAML 1.2 の読み書きを持っています。JSON で使うコンパイル時のリフレクションのメタデータがそのまま効くので、`glz::meta` の特殊化を追加の定型コードなしに再利用できます。

!!! note "別に include が必要"
    YAML の対応は `glaze/glaze.hpp` には含まれません。`glaze/yaml.hpp` を別に include します。

### 最初の一歩 {#yaml-start}

```cpp
#include "glaze/yaml.hpp"

struct retry_policy
{
   int attempts = 5;           // 再試行の回数
   int backoff_ms = 250;       // 待つ時間（ミリ秒）
};

template <>
struct glz::meta<retry_policy>
{
   using T = retry_policy;
   static constexpr auto value = object(&T::attempts, &T::backoff_ms);
};

struct app_config
{
   std::string host = "127.0.0.1";                 // 接続先
   int port = 8080;                                // ポート
   retry_policy retry{};                           // 入れ子の構造体
   std::vector<std::string> features{"metrics"};   // 機能の一覧
};

template <>
struct glz::meta<app_config>
{
   using T = app_config;
   static constexpr auto value = object(&T::host, &T::port, &T::retry, &T::features);
};

app_config cfg{};
std::string yaml{};
auto write_error = glz::write_yaml(cfg, yaml);      // YAML へ書く
if (write_error) {
   const auto message = glz::format_error(write_error, yaml);
   // エラーのメッセージを処理する
}

app_config loaded{};
auto read_error = glz::read_yaml(loaded, yaml);     // YAML から読む
if (read_error) {
   const auto message = glz::format_error(read_error, yaml);
   // エラーのメッセージを処理する
}
```

`glz::write_yaml` と `glz::read_yaml` は `error_ctx` を返します。エラーがあったときに真になるので、`glz::format_error` に渡すと人が読める説明が得られます。

### YAML の出力の例 {#yaml-output}

上の `app_config` は次の YAML になります。

```yaml
host: "127.0.0.1"
port: 8080
retry:
  attempts: 5
  backoff_ms: 250
features:
  - metrics
```

### YAML の入力の例 {#yaml-input}

読み込みではブロック スタイル（インデントで表す）とフロー スタイル（コンパクトな書き方）の両方に対応しています。ブロック スタイルです。

```yaml
host: localhost
port: 9000
retry:
  attempts: 6
  backoff_ms: 500
features:
  - metrics
  - debug
```

フロー スタイルです。

```yaml
host: localhost
port: 9000
retry: {attempts: 6, backoff_ms: 500}
features: [metrics, debug]
```

### スカラーの型 {#yaml-scalar}

Glaze の YAML は次のスカラーの表し方に対応しています。

#### 文字列 {#yaml-string}

```yaml
# 素のスカラー（引用符なし）
name: hello world

# 二重引用符。エスケープ シーケンスが使える
message: "Hello\nWorld"

# 一重引用符（文字どおり。'' だけが ' にエスケープされる）
path: 'C:\Users\name'

# リテラル ブロック スカラー（改行を保つ）
description: |
  This is line 1.
  This is line 2.
  This is line 3.

# 折りたたみ ブロック スカラー（改行を空白に折りたたむ）
summary: >
  This is a long
  paragraph that will
  be folded into one line.
```

ブロック スカラーの修飾子は次のとおりです。`|`（リテラル）はすべての改行をそのまま保ちます。`>`（折りたたみ）は改行を空白に変えます（段落のスタイル）。チョンピング（末尾の改行の扱い）は `-` が末尾の改行を取り除き `+` がすべて保ち、既定は 1 つに切り詰めます。インデントの指示子は `|2` や `>4` のようにインデントの深さを明示します。

二重引用符の文字列は YAML のエスケープ シーケンスに対応しています。`\\`、`\"`、`\/`、`\n`、`\r`、`\t`、`\b`、`\f`、`\0`（null）、`\a`（ベル）、`\v`（垂直タブ）、`\e`（エスケープ）、`\xXX`（16 進のバイト）、`\uXXXX` と `\UXXXXXXXX`（Unicode）、`\N`（次の行 U+0085）、`\_`（改行しない空白 U+00A0）、`\L`（行区切り U+2028）、`\P`（段落区切り U+2029）です。

#### 制御文字 {#yaml-control}

YAML の `c-printable` の規則はタブ・改行（LF）・復帰（CR）を除く C0 の制御文字の範囲と、DEL（`0x7F`）を除外します。Glaze は読み込み側でこれを強制します。

```cpp
std::string yaml = "key: a\x01" "b\n";   // 素のスカラーの中の生の 0x01
std::map<std::string, std::string> value{};
auto ec = glz::read_yaml(value, yaml);
// ec == glz::error_code::invalid_control_character
```

読み込みは制御バイトが入りうるすべての位置で生の制御バイトを拒否します。素・一重引用符・二重引用符・ブロックのスカラー、map のキー、コメントです。`\xXX` のエスケープ形式はそのような文字を運ぶ正式な方法で、常に受け付けられます。

書き込みは既定ではこれらの文字をエスケープしません。普通の書き込みの道筋から検査の手間を省くためです。[`escape_control_characters`](glaze-json.md#options) をオンにすると書き込みがエスケープした形を出し、値が往復できるようになります。

```cpp
struct yaml_escape_opts : glz::opts
{
   bool escape_control_characters = true;     // 制御文字をエスケープして書く
};

std::string out{};
auto ec = glz::write<yaml_escape_opts{{.format = glz::YAML}}>(std::string("a\x01" "b"), out);
// out == "\"a\\x01b\""
```

そのようなバイトを持つ値は二重引用符のスタイルに強制されます。素・一重引用符・ブロックのスカラーには、エスケープの仕組みがないからです。タブ・LF・CR はこのオプションの影響を受けずいつも往復できます。

#### 数値 {#yaml-number}

```yaml
integer: 42             # 整数
negative: -17           # 負の整数
float: 3.14             # 浮動小数点数
scientific: 6.022e23    # 指数表記
hex: 0x1A               # 16 進
octal: 0o755            # 8 進
binary: 0b1010          # 2 進
infinity: .inf          # 無限大
neg_infinity: -.inf     # 負の無限大
not_a_number: .nan      # NaN
```

#### 真偽値 {#yaml-bool}

```yaml
enabled: true
disabled: false
```

YAML 1.2 の Core Schema を使うので、`true` / `false`（大文字小文字を区別しない）が真偽値として認識されます。

#### null {#yaml-null}

```yaml
value: null
also_null: ~
```

### コレクション {#yaml-collection}

#### シーケンス（配列） {#yaml-seq}

ブロック スタイルです。

```yaml
items:
  - first
  - second
  - third
```

フロー スタイルです。

```yaml
items: [first, second, third]
```

#### マッピング（オブジェクト） {#yaml-map}

ブロック スタイルです。

```yaml
person:
  name: John
  age: 30
```

フロー スタイルです。

```yaml
person: {name: John, age: 30}
```

#### 空のコレクション {#yaml-empty}

空のマッピングと空のシーケンスにはブロックの書き方がないので、フローのトークンで書かれます。キーだけの `key:` は null で、空のコレクションではありません。

```yaml
mapping: {}
sequence: []
```

オブジェクトも出すものが何も残らないときは `{}` と書かれます。`skip_null_members` や `meta::skip_if` ですべてのメンバーが落とされた構造体も含みます。

### 文書のマーカー {#yaml-marker}

Glaze は YAML の文書のマーカーに対応しています。

```yaml
---
# 文書の開始マーカー（省略できる）
key: value
...
# 文書の終了マーカー（省略できる）
```

`---` は文書の始まりを示し解析で読み飛ばされます。`...` は文書の終わりを示しそのあとの内容は無視されます。

### ファイルを扱う関数 {#yaml-file}

```cpp
std::string buffer{};
glz::write_file_yaml(cfg, "config.yaml"); // ディスクへ書く

app_config loaded{};
glz::read_file_yaml(loaded, "config.yaml");
```

### 汎用の API を使う {#yaml-generic-api}

形式のオプションを設定すると、汎用の `glz::read` / `glz::write` を YAML で使えます。

```cpp
app_config cfg{};
auto ec = glz::read<glz::opts{.format = glz::YAML}>(cfg, yaml_text);
if (ec) {
   const auto message = glz::format_error(ec, yaml_text);
   // エラーの処理
}
```

```cpp
std::string yaml{};
auto ec = glz::write<glz::opts{.format = glz::YAML}>(cfg, yaml);
```

### YAML のオプション {#yaml-opts}

`glz::yaml::yaml_opts` 構造体が YAML 固有のオプションを持ちます。

| オプション | 既定 | 説明 |
| --- | --- | --- |
| `error_on_unknown_keys` | `true` | 未知の YAML のキーをエラーにする |
| `skip_null_members` | `true` | 書くとき null の値を省く |
| `indent_width` | `2` | 書くときのインデント 1 段あたりの空白の数（最小は 2） |
| `flow_style` | `false` | フロー スタイル（コンパクト）で出力する |

シーケンスのダッシュ（`-`）は要素のインデントの最初の桁を使い残りは空白で埋められます。そのため、次の行へ続くマッピングは最初のキーと桁が揃います。

```yaml
# indent_width = 4
items:
    -   a: 1
        b: 2
```

読み込みに合わせるオプションは要りません。YAML のインデントは自己記述的だからです。

フロー スタイルで出力する例です。

```cpp
auto ec = glz::write<glz::yaml::yaml_opts{.flow_style = true}>(cfg, yaml);
// 出力：{host: "127.0.0.1", port: 8080, retry: {attempts: 5, backoff_ms: 250}, features: [metrics]}
```

### 対応する型 {#yaml-types}

YAML の対応は JSON と同じ型の仕組みの上にあります。`glz::read_json` / `glz::write_json` で動く型は YAML でも動きます。算術型（整数、浮動小数点数）、`std::string`（読み書き）と `std::string_view`（書き込みだけ。下で説明）、`std::vector`、`std::array`、`std::deque`、`std::list`、`emplace_back` を持つが `resize` を持たない固定容量のベクター（`std::array` より長いシーケンスは、JSON と同じく読み込みエラーの `exceeded_static_array_size` になります）、`std::map`、`std::unordered_map`、`std::optional`、`std::unique_ptr`、`std::shared_ptr`、`std::variant`、`std::tuple`、`glz::meta` かリフレクションを持つ自作の型、列挙型（整数、または `glz::meta` で文字列）、`std::chrono` の duration と時刻（下で説明）です。

### `std::chrono` の型 {#yaml-chrono}

duration はすべての Glaze の形式が使う表現と同じく、数値の個数として書かれます。

```cpp
std::chrono::milliseconds took{1500};  // took: 1500
```

暦の型は引用符なしの素の ISO 8601 のスカラーとして書かれます。YAML らしい書き方で Glaze の TOML の書き込みがネイティブの日時を出す形とも合っています。

```cpp
struct event
{
   std::string name{};
   std::chrono::sys_time<std::chrono::seconds> at{};     // 秒の精度の時刻
   std::chrono::sys_days day{};                          // 日の精度（日付だけ）
   std::chrono::milliseconds took{};                     // 経過時間
};
```

```yaml
name: build
at: 2024-12-13T15:30:45Z
day: 2024-12-13
took: 1500
```

引用符なしで出して安全なのは、ISO 8601 が数字、`-`、`:`、`T`、`Z` だけを使うからです。引用が必要になる文字もフローの指示子（`,`、`[`、`]`、`{`、`}`）も素のスカラーを終わらせる `: ` や ` #` の並びも含みません。`:` の後ろはいつも数字なので、ブロックでもフローでもマッピングの区切りではなくスカラーとして保たれます。

読み込みはどのスカラーのスタイルでも受け付けるので、タイムスタンプを引用符で囲みがちなほかの生成器が作った YAML も特別な扱いなしに解析できます。

```yaml
at: 2024-12-13T15:30:45Z      # 素
at: '2024-12-13T15:30:45Z'    # 一重引用符
at: "2024-12-13T15:30:45Z"    # 二重引用符
```

タイムゾーンのオフセットは読み込みで適用され UTC に正規化されます。`2024-12-13T10:30:45-05:00` と `2024-12-13T15:30:45Z` は同じ瞬間として解析されます。書き込みの小数の秒の精度は時刻自身の duration に従い `sys_days`（日の精度）は日付だけの `2024-12-13` と書かれます。RFC 3339 は `[0000, 9999]` の外の年を表せないので、そのような年を書くと桁を巻き戻して出す代わりに `constraint_violated` で失敗します。形式をまたぐ振る舞いは[`std::chrono` の節](#chrono)にあります。

#### 文字列の読み込みには所有する代入先が要る {#yaml-owning}

JSON と違い YAML は入力のバッファへのビューを渡せません。二重引用符のスカラーはエスケープ シーケンスを持てますし、素のスカラーは複数行にまたがって折りたたまれることがありますし、ブロック スカラーは行をつなぎます。そのため、復号した値が元の文字列の中で連続して現れないことが多いからです。そこでリーダーは所有するバッファへ復号して、そのバッファを自分の型へ渡します。

読み込みの代入先は所有権を受け取れる必要があります。`std::string_view` ではなく `std::string`（かほかの所有する文字列型）を使います。

```cpp
struct config
{
   std::string name{};       // 読み書きできる
   std::string_view label{}; // 書き込みだけ
};
```

所有しない読み込み先はコンパイル時に拒否され `glz::read_supported<std::string_view, glz::YAML>` は `false` です。書き込みには影響がなくビューは書く元として申し分ないので、`glz::write_supported<std::string_view, glz::YAML>` は `true` のままです。`std::array<char, N>` も同じ理由で書き込み専用です。これは YAML 固有の制限で、JSON は入力のバッファを直接見て、ゼロコピーの `std::string_view` の読み込みを保っています。

### タグの検証 {#yaml-tag}

Glaze は YAML の Core Schema のタグに対応し、解析している C++ の型に対して検証します。型の不一致を解析の時点で見つけられます。

対応するタグは次のとおりです。

| タグ | 完全な形 | 有効な C++ の型 |
| --- | --- | --- |
| `!!str` | `!<tag:yaml.org,2002:str>` | `std::string`（`std::string_view` は書き込みのみ） |
| `!!int` | `!<tag:yaml.org,2002:int>` | `int`、`int64_t`、`uint32_t` など |
| `!!float` | `!<tag:yaml.org,2002:float>` | `float`、`double` |
| `!!bool` | `!<tag:yaml.org,2002:bool>` | `bool` |
| `!!null` | `!<tag:yaml.org,2002:null>` | `std::optional`、`std::unique_ptr`、ポインター |
| `!!seq` | `!<tag:yaml.org,2002:seq>` | `std::vector`、`std::array` など |
| `!!map` | `!<tag:yaml.org,2002:map>` | `std::map`、構造体、オブジェクト |

```yaml
# 正しい：タグが C++ の型に合っている
name: !!str "Alice"
count: !!int 42
rate: !!float 3.14
enabled: !!bool true
items: !!seq [1, 2, 3]
config: !!map {key: value}
```

```cpp
// int へ解析するときに !!str のタグがあると、エラーになる
std::string yaml = "!!str 42";
int value{};
auto ec = glz::read_yaml(value, yaml);
// ec.ec == glz::error_code::syntax_error（タグの不一致！）
```

タグの互換性は次のとおりです。`!!int` は浮動小数点数の型にも有効です（広げる変換を許す）。`!!float` は整数の型には有効ではありません。未知のタグやカスタムのタグ（`!mytag`、`!!custom`）は無視され値は普通に解析されます。壊れたタグ（終わっていない `!<...` や不正なタグのトークン）は `syntax_error` になります。

### アンカーとエイリアス {#yaml-anchor}

Glaze は YAML のアンカー（`&name`）とエイリアス（`*name`）に対応しています。値を 1 度だけ定義して文書のほかの場所から参照できるので、設定ファイルの繰り返しを避けられます。

```yaml
defaults: &defaults
  timeout: 30
  retries: 3

production:
  host: prod.example.com
  <<: *defaults  # 未対応（マージ キー）

# 単純なスカラーのアンカーとエイリアス：
database_host: &db_host db.example.com
primary: *db_host
replica: *db_host
```

スカラーの値にアンカーを付けて、エイリアスで使い回します。

```yaml
first: &name Alice
second: *name
```

これは `{"first": "Alice", "second": "Alice"}` に解析されます。文字列、数値、真偽値、列挙型のどのスカラーでも動きます。

```cpp
std::string yaml = R"(
anchor: &val 42
alias: *val)";
std::map<std::string, int> obj{};
auto ec = glz::read_yaml(obj, yaml);
// obj["anchor"] == 42, obj["alias"] == 42
```

アンカーはフロー スタイルのシーケンスとマッピングにも付けられます。

```yaml
# フローのマッピングのアンカー
defaults: &cfg {x: 1, y: 2}
copy: *cfg

# フローのシーケンスのアンカー
items: &list [a, b, c]
more: *list
```

```cpp
std::string yaml = R"(
items: &s [10, 20, 30]
copy: *s)";
std::map<std::string, std::vector<int>> obj{};
auto ec = glz::read_yaml(obj, yaml);
// obj["items"] == {10, 20, 30}, obj["copy"] == {10, 20, 30}
```

アンカーを再定義すると、保存された値が置き換わります。エイリアスはいつも直近の定義に解決されます。

```yaml
a: &x first
b: *x       # "first"
c: &x second
d: *x       # "second"
```

シーケンスの中でも使えます。

```yaml
- &a hello
- &b world
- *a        # "hello"
- *b        # "world"
```

未定義のアンカーを参照するエイリアスは、`syntax_error` になります。

```cpp
std::string yaml = "value: *undefined";
glz::generic parsed{};
auto ec = glz::read_yaml<glz::opts{.error_on_unknown_keys = false}>(parsed, yaml);
// ec は真：未定義のエイリアス
```

アンカーの今の制限です。マージ キー（`<<: *alias`）は未対応です。空や null のノードへのアンカー（値のない `key: &anchor`）は、エイリアスでまだ解決されません。マッピングのキーとしてのエイリアス（`*alias: value`）は限定的な対応です。ブロック スタイルのコレクション（次の行に続くブロックのマッピングやシーケンス）へのアンカーは限定的な対応で、フロー スタイルのアンカーは完全に対応しています。タグとアンカーの組み合わせ（`!!tag &anchor value`）は一緒には対応していません。

### 制限 {#yaml-limits}

今の YAML の実装には YAML 1.2 の完全な仕様と比べて、いくつかの制限があります。未対応のものはカスタムのタグ（`!mytag`。YAML の Core Schema のタグだけ対応）、複数文書のストリーム（単一の文書だけ対応）、複雑なキー（単純なスカラーのキーだけ対応）、マージ キー（`<<: *alias`）です。

YAML はインデントにタブ文字を使うことを禁じています。タブを使うと `syntax_error` になります。

```yaml
# これはエラーになる：
key:
	value  # タブ文字は使えない！
```

YAML のインデントには必ず空白を使います。

## Erlang External Term Format（EETF） {#eetf}

EETF は Erlang が自分のプロセス間・ノード間でデータをやり取りするためのバイナリ形式です。ゲームのサーバーを Erlang や Elixir で書いている（チャットやマッチメイキングによく使われます）場合に、C++ のクライアントやツールが、その形式のデータを読む場面で出番があります。Glaze は [Erlang External Term Format](https://www.erlang.org/doc/apps/erts/erl_ext_dist.html)（EETF）に、オプションとして対応しています。このページが読んだ公式の文書は短く、EETF から JSON への変換だけを説明していて、構造体との読み書きの説明はありません。

### 有効にする {#eetf-enable}

Glaze の CMake には `glaze_EETF_FORMAT` というオプションがあります。有効にすると必要な Erlang のライブラリをリンクします。公式は長期的には Erlang のライブラリへの依存をなくすことが目標で、今は必要だと書いています。CMake を使わないときは Glaze の EETF のヘッダーを使うために、マクロ `GLZ_ENABLE_EETF` を自分で定義する必要があります。`glaze_EETF_FORMAT` を選ぶとこのマクロも自動で足されます。使い方の例は公式の[単体テスト](https://github.com/stephenberry/glaze/blob/main/tests/eetf_test/eetf_test.cpp)にあります。このページではそのテストは読んでいません。

### EETF から JSON への変換 {#eetf-to-json}

`glz::eetf_to_json` は Erlang の項（term）のバッファを直接 JSON のバッファへ変換します。

```cpp
std::string json{};
auto ec = glz::eetf_to_json(term, json);
```

`binary_as_base64` は既定でオフなので Erlang の binary は JSON の文字列として書かれます。binary は任意のバイトを持てて、その中の制御文字（0x00〜1F）には、短い JSON のエスケープがないので、変換は `error_code::invalid_control_character` で失敗します。

回避する方法は 2 つあります。

```cpp
// binary_as_base64 は eetf_opts のメンバーなので、その場で設定する。
// binary には、たいていこれが正解：生のバイトが JSON の文字列に入らない
glz::eetf_to_json<glz::eetf::eetf_opts{.binary_as_base64 = true}>(term, json);

// escape_control_characters は継承して使うオプションなので、独自の opts の構造体に足す。
// バイトを JSON の文字列の内容として、エスケープして残す
struct escaping : glz::eetf::eetf_opts {
   bool escape_control_characters = true;
};
glz::eetf_to_json<escaping{}>(term, json);
```

エスケープの考え方は[BEVE の文字列のエスケープ](#beve-escape)と同じです。オブジェクトのキーに使えるのは文字列、アトム、binary だけです。JSON のキーは文字列でなければならないからです。アトムの `true` と `false` は素の JSON のリテラルとして書かれます。ただしキーのときは引用符つきのままです。

## Stencil と Mustache（文字列の補間） {#stencil}

ゲームではセリフ「{{name}} は {{damage}} のダメージを受けた」のような、決まった文面に値をはめ込む場面がたくさんあります。ログの文章、チュートリアルの文面、レポートの HTML なども同じです。`std::format` でもできますがテンプレートを文字列の外のファイルに置いて、構造体のメンバー名で引きたいときは、テンプレート言語が便利です。Glaze は Mustache というテンプレート言語に着想を得た `stencil` と `mustache` という 2 つの形式で、C++ の構造体に対する文字列の補間を提供します。あらかじめ用意したテンプレートと C++ の構造体を組み合わせて、動的な出力を作れます。

### 基本の使い方 {#stencil-basic}

```cpp
struct person
{
   std::string first_name{};
   std::string last_name{};
   uint32_t age{};
   bool hungry{};
   bool employed{};
};

// 基本の補間
std::string_view layout = R"({{first_name}} {{last_name}} is {{age}} years old)";
person p{"Henry", "Foster", 34};
auto result = glz::stencil(layout, p);
// 結果："Henry Foster is 34 years old"
```

!!! note "戻り値"
    これらの例の `result` は `std::expected<std::string, glz::error_ctx>` です。Glaze のほかの多くの関数（`glz::write_json` など）と同じように最後の引数に自分の文字列バッファを渡すこともでき、その場合の戻り値は `glz::error_ctx` です。

### テンプレートの文法 {#stencil-syntax}

変数の補間は 2 つあります。`{{key}}` は構造体の指定したフィールドの値に置き換えます。`{{{key}}}` は波括弧 3 つでエスケープなしの出力にします（mustache の形式だけ）。

真偽値のセクションは `{{#boolean_key}} CONTENT {{/boolean_key}}` が真偽値のフィールドが真のとき CONTENT を表示します。`{{^boolean_key}} CONTENT {{/boolean_key}}` は偽のとき CONTENT を表示します（反転したセクション）。

入れ物の繰り返しは `{{#container_key}} TEMPLATE {{/container_key}}` が入れ物の要素を 1 つずつ回して、それぞれに TEMPLATE を適用します。`{{^container_key}} CONTENT {{/container_key}}` は入れ物が空のとき CONTENT を表示します。

コメントは `{{! これはコメント}}` でテンプレートの処理中に無視されます。

### 例 {#stencil-examples}

真偽値のセクションです。

```cpp
std::string_view layout = R"({{first_name}} {{last_name}} {{#employed}}Status: Employed, Age: {{age}}{{/employed}})";
person p{"Carol", "Davis", 30, true, true};          // employed が真
auto result = glz::stencil(layout, p);
// 結果："Carol Davis Status: Employed, Age: 30"
```

反転したセクションです。

```cpp
std::string_view layout = R"({{first_name}} {{last_name}} {{^hungry}}I'm not hungry{{/hungry}})";
person p{"Henry", "Foster", 34, false}; // hungry は偽
auto result = glz::stencil(layout, p);
// 結果："Henry Foster I'm not hungry"
```

入れ物の繰り返しです。

```cpp
struct TodoItem {
   std::string text;
   bool completed;
   std::string priority;
   size_t id;
};

struct TodoList {
   std::string title;
   std::vector<TodoItem> items;
   bool has_items;
};

std::string_view layout = R"({{title}}: {{#items}}{{text}} ({{priority}}) {{/items}})";
TodoList list{
   "My Tasks", 
   {{"Buy milk", false, "normal", 1}, {"Call mom", true, "high", 2}}, 
   true
};
auto result = glz::stencil(layout, list);
// 結果："My Tasks: Buy milk (normal) Call mom (high) "
```

入れ子のセクションです。繰り返しの中で各要素の真偽値のメンバーを使えます。

```cpp
std::string_view layout = R"({{#items}}{{text}} {{#completed}}✓{{/completed}}{{^completed}}○{{/completed}} {{/items}})";
TodoList list{"Mixed Tasks", {{"Task 1", false, "high", 1}, {"Task 2", true, "low", 2}}, true};
auto result = glz::stencil(layout, list);
// 結果："Task 1 ○Task 2 ✓"
```

空の入れ物の扱いです。

```cpp
std::string_view layout = R"({{title}}{{^items}} - No items found{{/items}})";
TodoList empty_list{"Empty List", {}, false};
auto result = glz::stencil(layout, empty_list);
// 結果："Empty List - No items found"
```

### Mustache の形式 {#mustache}

`glz::mustache` は `glz::stencil` と同じ窓口で HTML のエスケープをする点だけが違います。波括弧 2 つの `{{key}}` は HTML をエスケープして出力します（HTML に安全）。波括弧 3 つの `{{{key}}}` はエスケープしない出力です（生の HTML）。

```cpp
struct html_content {
   std::string title;
   std::string raw_html;
};

// 波括弧 2 つは HTML をエスケープする
std::string_view layout = R"(<h1>{{title}}</h1>)";
html_content content{"My <Script> Title", ""};
auto result = glz::mustache(layout, content);
// 結果："<h1>My &lt;Script&gt; Title</h1>"

// 波括弧 3 つは HTML をそのまま残す
std::string_view layout2 = R"(<div>{{{raw_html}}}</div>)";
html_content content2{"", "<strong>Bold text</strong>"};
auto result2 = glz::mustache(layout2, content2);
// 結果："<div><strong>Bold text</strong></div>"
```

mustache の波括弧 2 つの補間では、次の 5 文字がエスケープされます。`<` は `&lt;`、`>` は `&gt;`、`&` は `&amp;`、`"` は `&quot;`、`'` は `&#x27;` になります。

### 複雑なテンプレートの例 {#stencil-complex}

```cpp
std::string_view blog_template = R"(
<!DOCTYPE html>
<html>
<head>
    <title>{{title}}</title>
</head>
<body>
    <h1>{{title}}</h1>
    <p>{{description}}</p>
    <div class="content">
        {{{raw_html}}}
    </div>
    {{#has_items}}
    <ul>
        {{#items}}
        <li class="{{css_class}}">{{text}} {{#completed}}✓{{/completed}}</li>
        {{/items}}
    </ul>
    {{/has_items}}
</body>
</html>)";
```

### エラー処理 {#stencil-error}

stencil と mustache の関数は `std::expected<std::string, glz::error_ctx>` を返します。よくあるエラーは 3 つです。`glz::error_code::unknown_key` は参照したフィールドが構造体にないとき。`glz::error_code::unexpected_end` は閉じタグが合わないか足りないとき。`glz::error_code::syntax_error` はテンプレートの文法が壊れているときです。

!!! tip "format_error には、テンプレートを渡す"
    Glaze のほかの機能と同じく `glz::format_error` で、文脈つきのきれいなエラーを作れます。ただし、フォーマッターに渡すのは出力のバッファではなく、レイアウト（テンプレート）の文字列です。

```cpp
std::string_view layout = R"({{bad_key}} {{last_name}} {{age}})";

person p{"Henry", "Foster", 34};
auto result = glz::stencil(layout, p);
expect(result.error());
auto error_msg = glz::format_error(result, layout);
```

この例の `error_msg` は次のようになります。

```text
1:10: unknown_key
   {{bad_key}} {{last_name}} {{age}}
            ^
```

### StencilCount（自動の番号づけ） {#stencilcount}

文書に自動で番号を振る `glz::stencilcount` もあります。使うにはヘッダーを明示的に include します。

```cpp
#include "glaze/stencil/stencilcount.hpp"
```

使い方の例です。

```cpp
std::string_view layout = R"(# About
## {{+}} {{first_name}} {{last_name}}
{{++}} {{first_name}} is {{age}} years old.

## {{+}} Hobbies
{{++}} Outdoor
{{+++}} Running
{{+++}} Hiking
)";

person p{"Henry", "Foster", 34};
auto result = glz::stencilcount(layout, p);
// 結果：
// # About
// ## 1. Henry Foster
// 1.1 Henry is 34 years old.
// 
// ## 2. Hobbies
// 2.1 Outdoor
// 2.1.1 Running
// 2.1.2 Hiking
```

文法は `{{+}}` が大きな節の番号（1、2、3、…）、`{{++}}` が小節の番号（1.1、1.2、2.1、…）、`{{+++}}` が小小節の番号（1.1.1、1.1.2、…）でさらに深い入れ子の段も同様です。

要件は 3 つです。構造体は（Glaze のリフレクションを使って）リフレクトできるか glaze のオブジェクトである必要があります。真偽値のフィールドがセクションの条件に使われます。テンプレートの中のフィールド名はすべて構造体に存在する必要があります。

## JSON Patch（RFC 6902） {#json-patch}

オンラインゲームのサーバーとクライアントが、大きな状態（プレイヤーの持ち物、ワールドの設定）を共有しているとします。変わったのは数か所だけなのに、毎回全体を送るのは無駄です。「ここをこう書き換える」という変更の指示だけを送れば、通信量が減ります。JSON Patch（[RFC 6902](https://datatracker.ietf.org/doc/html/rfc6902)）は、その指示を JSON で書く標準の形式です。Glaze は完全に対応していて、`glz::generic`（構造を持たない JSON。[Glaze：JSON の詳細](glaze-json.md#generic)）と組み合わせて、実行時に JSON を書き換えます。

配列の要素や明示的な null まで細かく制御する必要がないならより単純な代替として、次の [JSON Merge Patch](#json-merge-patch)があります。

```cpp
#include "glaze/json/patch.hpp"
```

### パッチを当てる {#patch-apply}

`glz::patch()` でパッチの文書を JSON の値に当てます。

```cpp
auto doc = glz::read_json<glz::generic>(R"({"a": 1, "b": 2})");

glz::patch_document ops = {
   {glz::patch_op_type::replace, "/a", glz::generic(10.0), std::nullopt},   // /a を 10 に置き換える
   {glz::patch_op_type::add, "/c", glz::generic(3.0), std::nullopt}         // /c を 3 で追加する
};

auto ec = glz::patch(*doc, ops);
if (!ec) {
   // doc は {"a": 10, "b": 2, "c": 3} になった
}
```

### パッチを作る {#patch-diff}

`glz::diff()` は 1 つの文書を別の文書に変えるパッチを作ります。

```cpp
auto source = glz::read_json<glz::generic>(R"({"a": 1, "b": 2})");
auto target = glz::read_json<glz::generic>(R"({"a": 1, "c": 3})");

auto patch = glz::diff(*source, *target);
if (patch) {
   // patch には次が入る：
   // - "/b" を remove
   // - "/c" を、値 3 で add
}
```

### パッチの操作 {#patch-ops}

JSON Patch には RFC 6902 が定義する 6 つの操作があります。

add は指定したパスに値を追加します。パスが配列の添え字を指すならその位置に値を挿入します。

```cpp
// オブジェクトに追加する
glz::patch_op{glz::patch_op_type::add, "/newkey", glz::generic("value"), std::nullopt}

// 配列の添え字 1 の位置に挿入する
glz::patch_op{glz::patch_op_type::add, "/array/1", glz::generic(42.0), std::nullopt}

// "-" で、配列の末尾に追加する
glz::patch_op{glz::patch_op_type::add, "/array/-", glz::generic(99.0), std::nullopt}
```

remove は指定したパスの値を取り除きます。

```cpp
glz::patch_op{glz::patch_op_type::remove, "/keytoremove", std::nullopt, std::nullopt}
```

replace は指定したパスの値を置き換えます。パスが存在している必要があります。

```cpp
glz::patch_op{glz::patch_op_type::replace, "/existing", glz::generic("newvalue"), std::nullopt}
```

move は値をある場所から別の場所へ移します。remove と add に相当します。

```cpp
// /a の値を /b へ移す
glz::patch_op{glz::patch_op_type::move, "/b", std::nullopt, "/a"}
```

copy は値をある場所から別の場所へ複写します。

```cpp
// /a の値を /b へ複写する
glz::patch_op{glz::patch_op_type::copy, "/b", std::nullopt, "/a"}
```

test は指定したパスの値が、与えた値と等しいかを検査します。検査に失敗するとパッチの適用全体が失敗します。「バージョンが 1 のときだけ書き換える」という条件つきの更新に使えます。

```cpp
// 先に進む前に、/version が 1 に等しいことを確かめる
glz::patch_op{glz::patch_op_type::test, "/version", glz::generic(1.0), std::nullopt}
```

### 便利な関数 {#patch-helpers}

`patched()` は元の文書を変えずにパッチを当てた新しい文書を返します。

```cpp
auto doc = glz::read_json<glz::generic>(R"({"a": 1})");
glz::patch_document ops = {{glz::patch_op_type::add, "/b", glz::generic(2.0), std::nullopt}};

auto result = glz::patched(*doc, ops);
if (result) {
   // *result は {"a": 1, "b": 2}
   // *doc は、まだ {"a": 1}
}
```

`patch_json()` は JSON パッチの文字列を JSON 文書の文字列に当てます。

```cpp
auto result = glz::patch_json(
   R"({"a": 1})",                                    // 元の文書
   R"([{"op": "add", "path": "/b", "value": 2}])"    // パッチ
);
if (result) {
   // *result は JSON の文字列：{"a":1,"b":2}
}
```

`diff()` には JSON の文字列から作る版もあります。

```cpp
auto patch = glz::diff(
   std::string_view{R"({"a": 1})"},
   std::string_view{R"({"a": 2})"}
);
```

### オプション {#patch-opts}

`patch_opts` の中身です。

```cpp
struct patch_opts {
   // 真なら、add の操作で、途中のオブジェクトを作る（mkdir -p のように）
   // 既定：false（RFC 6902 に準拠。親が存在している必要がある）
   bool create_intermediate = false;

   // 真なら、どの操作が失敗しても、すべての変更を巻き戻す
   // 既定：true（原子的な適用）
   // 注意：大きな文書では、バックアップのコピーに O(n) の空間と時間がかかる
   bool atomic = true;
};
```

`create_intermediate` の例です。

```cpp
auto doc = glz::read_json<glz::generic>("{}");

glz::patch_opts opts{.create_intermediate = true};
glz::patch_document ops = {{glz::patch_op_type::add, "/a/b/c", glz::generic(42.0), std::nullopt}};

auto ec = glz::patch(*doc, ops, opts);
// doc は {"a": {"b": {"c": 42}}} になった
```

`diff_opts` は今のところ将来の実装のために予約された項目だけを持ちます。

```cpp
struct diff_opts {
   // 将来の実装のために予約：
   bool detect_moves = false;   // move の操作を検出する
   bool detect_copies = false;  // copy の操作を検出する
   bool array_lcs = false;      // 賢い配列の差分のために LCS を使う
};
```

### エラー処理 {#patch-error}

`glz::patch()` は `error_ctx` を返します。よくあるエラーコードは次のとおりです。

| エラーコード | 説明 |
| --- | --- |
| `nonexistent_json_ptr` | パスが存在しない（remove / replace / test / move / copy） |
| `patch_test_failed` | test の操作で、値が合わなかった |
| `missing_key` | 操作に必要なフィールド（value / from）がない |
| `syntax_error` | 不正な操作、または自分自身の中への move |
| `invalid_json_pointer` | JSON ポインターの文法が壊れている |

```cpp
auto ec = glz::patch(*doc, ops);
if (ec) {
   if (ec.ec == glz::error_code::patch_test_failed) {
      // test の操作が失敗した。値が合わなかった
   }
   else if (ec.ec == glz::error_code::nonexistent_json_ptr) {
      // パスが存在しない
   }
}
```

### 往復の例 {#patch-roundtrip}

よくある使い方は 2 つの文書の差分を求めて、パッチをシリアライズし別の場所で当てる流れです。

```cpp
// パッチを作る
auto source = glz::read_json<glz::generic>(R"({"name": "Alice", "age": 30})");
auto target = glz::read_json<glz::generic>(R"({"name": "Alice", "age": 31, "city": "NYC"})");

auto patch = glz::diff(*source, *target);

// パッチを JSON にシリアライズする
auto patch_json = glz::write_json(*patch);
// [{"op":"replace","path":"/age","value":31},{"op":"add","path":"/city","value":"NYC"}]

// あとで、逆シリアライズして当てる
auto ops = glz::read_json<glz::patch_document>(*patch_json);
auto doc = glz::read_json<glz::generic>(R"({"name": "Alice", "age": 30})");
glz::patch(*doc, *ops);
// doc が target に一致する
```

### JSON のシリアライズ形式 {#patch-format}

パッチの操作は標準の RFC 6902 の形式にシリアライズされます。

```json
[
   {"op": "add", "path": "/foo", "value": "bar"},
   {"op": "remove", "path": "/old"},
   {"op": "replace", "path": "/count", "value": 42},
   {"op": "move", "path": "/new", "from": "/old"},
   {"op": "copy", "path": "/backup", "from": "/data"},
   {"op": "test", "path": "/version", "value": 1}
]
```

## JSON Merge Patch（RFC 7386） {#json-merge-patch}

JSON Merge Patch（[RFC 7386](https://datatracker.ietf.org/doc/html/rfc7386)）は、JSON 文書の変更を書くもっと単純な形式です。「変えたい所だけを含む JSON」をそのままパッチにします。`glz::generic` と組み合わせて実行時に JSON を書き換えるほか C++ の構造体にも直接当てられます。`#include "glaze/json/patch.hpp"` で使えます。

### いつ使うか {#merge-when}

JSON Merge Patch は [JSON Patch（RFC 6902）](#json-patch)より単純ですが、制限があります。単純な値での部分更新、消費者にとって単純な API が欲しいときには、Merge Patch が向いています。明示的な null を設定したい配列の要素を操作したい move や copy の操作が要る、条件つきの更新（test の操作）が要るというときは JSON Patch です。

### 基本の使い方 {#merge-basic}

`glz::merge_patch()` でマージ パッチを JSON の値に当てます。

```cpp
auto target = glz::read_json<glz::generic>(R"({"a": 1, "b": 2})");

auto patch = glz::read_json<glz::generic>(R"({"a": 99, "c": 3})");

auto ec = glz::merge_patch(*target, *patch);
if (!ec) {
   // target は {"a": 99, "b": 2, "c": 3} になった
}
```

パッチの中の `null` は対応するキーを取り除きます。

```cpp
auto target = glz::read_json<glz::generic>(R"({"a": 1, "b": 2, "c": 3})");

auto patch = glz::read_json<glz::generic>(R"({"b": null})");

glz::merge_patch(*target, *patch);
// target は {"a": 1, "c": 3} になった
```

`glz::merge_diff()` は 1 つの文書を別の文書に変えるマージ パッチを作ります。

```cpp
auto source = glz::read_json<glz::generic>(R"({"a": 1, "b": 2})");
auto target = glz::read_json<glz::generic>(R"({"a": 1, "c": 3})");

auto patch = glz::merge_diff(*source, *target);
if (patch) {
   // patch は {"b": null, "c": 3}
   // - "b": null は、キー "b" を取り除くという意味
   // - "c": 3 は、値 3 のキー "c" を追加するという意味
}
```

### C++ の構造体への適用 {#merge-struct}

`glz::generic` だけでなくマージ パッチは C++ の構造体にも直接当てられます。Glaze の自動のリフレクションを使って、型に部分更新を適用します。

!!! note "実装の注記"
    Glaze の `read_json` は構造体に対して、もともとマージ パッチの意味を持っています。JSON にあるフィールドだけを更新し、ほかのフィールドは変えません。構造体用の `merge_patch` はこれをそのまま使うので、途中のシリアライズやデータ構造の変換がなく、とても効率的です。

基本の例です。

```cpp
struct Person {
   std::string name;
   int age;
   std::string city;
};

Person person{.name = "Alice", .age = 30, .city = "NYC"};

// 部分更新を当てる。age だけを変える
auto patch = glz::read_json<glz::generic>(R"({"age": 31})");
auto ec = glz::merge_patch(person, *patch);

if (!ec) {
   // person.name は、まだ "Alice"
   // person.age は、31 になった
   // person.city は、まだ "NYC"
}
```

JSON の文字列から直接パッチを当てることもできます。

```cpp
Person person{.name = "Bob", .age = 25, .city = "LA"};

auto ec = glz::merge_patch(person, R"({"city": "San Francisco"})");
// person.city は "San Francisco" になった
```

元を変えずに新しい構造体を得るには `glz::merge_patched()` です。

```cpp
Person original{.name = "Charlie", .age = 40, .city = "Boston"};

auto result = glz::merge_patched(original, R"({"age": 41})");
if (result) {
   // original.age は、まだ 40
   // result->age は 41
}
```

2 つの構造体の差分は `glz::merge_diff()` で求めます。

```cpp
Person before{.name = "Dave", .age = 35, .city = "Seattle"};
Person after{.name = "Dave", .age = 36, .city = "Portland"};

auto patch = glz::merge_diff(before, after);
if (patch) {
   // patch は {"age": 36, "city": "Portland"}
   // "name" は変わっていないので、パッチに入らない
}

// パッチを JSON の文字列で得る
auto patch_json = glz::merge_diff_json(before, after);
// *patch_json は：{"age":36,"city":"Portland"}
```

パッチを作って当てれば 1 つの構造体を別の構造体に変えられます。

```cpp
struct Config {
   std::string host = "localhost";
   int port = 8080;
   bool enabled = true;
   std::vector<std::string> tags;
};

Config source{.host = "localhost", .port = 8080, .enabled = true, .tags = {"dev"}};
Config target{.host = "production.example.com", .port = 443, .enabled = true, .tags = {"prod"}};

// パッチを作る
auto patch = glz::merge_diff(source, target);

// パッチを当てて、source を target に変える
Config result = source;
glz::merge_patch(result, *patch);

// result は target に一致する：
// result.host == "production.example.com"
// result.port == 443
// result.tags == {"prod"}
```

入れ子の構造体でも動きます。

```cpp
struct Address {
   std::string street;
   std::string city;
};

struct Employee {
   std::string name;
   Address address;
};

Employee emp{
   .name = "Eve",
   .address = {.street = "123 Main St", .city = "Boston"}
};

// 入れ子の address のうち、city だけを更新する
auto ec = glz::merge_patch(emp, R"({"address": {"city": "NYC"}})");

// emp.address.street は、まだ "123 Main St"
// emp.address.city は "NYC" になった
```

入れ子のオブジェクトにパッチを当てるときは、パッチの中の入れ子のオブジェクトが、そのまま対象とマージされます。入れ子のオブジェクトを丸ごと置き換えたいならそのすべてのフィールドをパッチに含めます。

構造体用の関数の一覧です。

```cpp
// 構造体にパッチを当てる（その場で）
template <class T>
[[nodiscard]] error_ctx merge_patch(T& target, const generic& patch);

// JSON の文字列から、構造体にパッチを当てる（その場で）
template <class T>
[[nodiscard]] error_ctx merge_patch(T& target, std::string_view patch_json);

// 構造体にパッチを当てる（元を変えない）
template <class T>
[[nodiscard]] expected<T, error_ctx> merge_patched(const T& target, const generic& patch);

// JSON の文字列から当てる（元を変えない）
template <class T>
[[nodiscard]] expected<T, error_ctx> merge_patched(const T& target, std::string_view patch_json);

// 2 つの構造体の間のパッチを作る
template <class T>
[[nodiscard]] expected<generic, error_ctx> merge_diff(const T& source, const T& target);

// 2 つの構造体の間のパッチを、JSON の文字列で作る
template <class T>
[[nodiscard]] expected<std::string, error_ctx> merge_diff_json(const T& source, const T& target);
```

### キーの意味 {#merge-semantics}

オブジェクトは再帰的にマージされます。 対象とパッチの両方が同じキーに入れ子のオブジェクトを持つとき再帰的にマージされます。

```cpp
auto target = glz::read_json<glz::generic>(R"({
   "user": {"name": "Alice", "age": 30}
})");

auto patch = glz::read_json<glz::generic>(R"({
   "user": {"age": 31, "city": "NYC"}
})");

glz::merge_patch(*target, *patch);
// target は：
// {"user": {"name": "Alice", "age": 31, "city": "NYC"}}
```

配列は丸ごと置き換わります。 JSON Patch と違い Merge Patch は配列の要素を 1 つずつ変更できません。

```cpp
auto target = glz::read_json<glz::generic>(R"({"tags": ["a", "b", "c"]})");

auto patch = glz::read_json<glz::generic>(R"({"tags": ["x"]})");

glz::merge_patch(*target, *patch);
// target は {"tags": ["x"]} になった。完全な置き換え
```

オブジェクトでないパッチは対象を置き換えます。 パッチがオブジェクトでなければ、対象を丸ごと置き換えます。

```cpp
auto target = glz::read_json<glz::generic>(R"({"a": 1, "b": 2})");

auto patch = glz::read_json<glz::generic>(R"(42)");

glz::merge_patch(*target, *patch);
// target は 42 になった
```

### `generic` 向けの API {#merge-api}

`merge_patch` はマージ パッチをその場で当てます。

```cpp
[[nodiscard]] error_ctx merge_patch(
   generic& target,
   const generic& patch
);
```

`merge_patched` は元を変えずに新しい値を返します。

```cpp
[[nodiscard]] expected<generic, error_ctx> merge_patched(
   const generic& target,
   const generic& patch
);
```

`merge_diff` は source を target に変えるマージ パッチを作ります。

```cpp
[[nodiscard]] expected<generic, error_ctx> merge_diff(
   const generic& source,
   const generic& target
);
```

使いやすい多重定義もあります。

```cpp
// JSON の文字列からパッチを当てる
[[nodiscard]] error_ctx merge_patch(
   generic& target,
   std::string_view patch_json
);

// 文字列からパッチを当て、JSON の文字列を返す
[[nodiscard]] expected<std::string, error_ctx> merge_patch_json(
   std::string_view target_json,
   std::string_view patch_json
);

// 文字列からパッチを当て、generic を返す
[[nodiscard]] expected<generic, error_ctx> merge_patched(
   std::string_view target_json,
   std::string_view patch_json
);

// 文字列からパッチを作り、JSON の文字列を返す
[[nodiscard]] expected<std::string, error_ctx> merge_diff_json(
   std::string_view source_json,
   std::string_view target_json
);
```

### 制限 {#merge-limits}

RFC 7386 は `null` を「このキーを取り除く」という意味に使うので、**マージ パッチでは値を `null` にはできません**。RFC に「この設計はマージ パッチの文書が、主にオブジェクトで構造を作り明示的な null を使わない JSON 文書への変更を表すのに適している、という意味」とあります（公式がこの趣旨の引用を載せています）。明示的な null が要るなら[JSON Patch](#json-patch) を使います。

`merge_diff()` でパッチを作るとき明示的な null を含む文書は、完全には再現できません。

```cpp
auto source = glz::read_json<glz::generic>(R"({"a": 1})");
auto target = glz::read_json<glz::generic>(R"({"a": null})");

auto patch = glz::merge_diff(*source, *target);
// patch は {"a": null}

auto result = *source;
glz::merge_patch(result, *patch);
// result は {}。キー "a" は、null になるのではなく、取り除かれた
```

### HTTP と組み合わせる {#merge-http}

JSON Merge Patch を HTTP で使うときの MIME タイプは `application/merge-patch+json` です。

```cpp
// HTTP クライアントでの例
auto response = client.patch(url, patch_json, {
   {"Content-Type", "application/merge-patch+json"}
});
```

### RFC 7386 付録 A の例 {#merge-rfc}

RFC 7386 の例が主な振る舞いをすべて示しています。

```cpp
auto target = glz::read_json<glz::generic>(R"({
   "title": "Goodbye!",
   "author": {
      "givenName": "John",
      "familyName": "Doe"
   },
   "tags": ["example", "sample"],
   "content": "This will be unchanged"
})");

auto patch = glz::read_json<glz::generic>(R"({
   "title": "Hello!",
   "phoneNumber": "+01-123-456-7890",
   "author": {
      "familyName": null
   },
   "tags": ["example"]
})");

glz::merge_patch(*target, *patch);

// 結果：
// {
//    "title": "Hello!",              // 置き換え
//    "author": {
//       "givenName": "John"          // そのまま
//                                    // familyName は取り除かれた
//    },
//    "tags": ["example"],            // 丸ごと置き換え
//    "content": "This will be unchanged",  // そのまま
//    "phoneNumber": "+01-123-456-7890"     // 追加
// }
```

### エラー処理 {#merge-error}

`glz::merge_patch()` は `error_ctx` を返します。起こりうるエラーは 2 つです。`parse_error` は文字列の入力の JSON が不正なとき `exceeded_max_recursive_depth` は、再帰の深さがコンパイル時の上限（256）を超えたときです。JSON Patch と違いマージ パッチの操作は、パスの欠落や型の不一致で失敗しません。どの場合もアルゴリズムが設計上扱うからです。

## JMESPath {#jmespath}

[JMESPath](https://jmespath.org/tutorial.html) は JSON のための問い合わせ言語です。「JSON の `family.father.first_name` だけが欲しい」「配列の最初の 5 つだけ欲しい」のように、場所を式で指定して取り出せます。Glaze の対応は今のところ限定的で、JMESPath を使った部分的な読み込みだけです。広い対応は将来足される予定です。コンパイル時に評価される JMESPath の式は、とても高速です。

JMESPath は明示的に選ぶ機能です。JSON の include に加えて、次のヘッダーを include します。

```cpp
#include "glaze/json/jmespath.hpp"
```

使い方の例です。公式のテスト（`suite` と `expect` は公式のテスト ライブラリのもの）から取っています。

```cpp
struct Person
{
   std::string first_name{};
   std::string last_name{};
   uint16_t age{};
};

struct Family
{
   Person father{};
   Person mother{};
   std::vector<Person> children{};
};

struct Home
{
   Family family{};
   std::string address{};
};

suite jmespath_read_at_tests = [] {
   "compile-time read_jmespath"_test = [] {
      Home home{.family = {.father = {"Gilbert", "Fox", 28},
                           .mother = {"Anne", "Fox", 30},
                           .children = {{"Lilly"}, {"Vincent"}}}};

      std::string buffer{};
      expect(not glz::write_json(home, buffer));       // 先に JSON にしておく

      std::string first_name{};
      // 式をテンプレート引数に渡す（コンパイル時に評価される）
      auto ec = glz::read_jmespath<"family.father.first_name">(first_name, buffer);
      expect(not ec) << glz::format_error(ec, buffer);
      expect(first_name == "Gilbert");

      Person child{};
      expect(not glz::read_jmespath<"family.children[0]">(child, buffer));   // 配列の最初の要素
      expect(child.first_name == "Lilly");
      expect(not glz::read_jmespath<"family.children[1]">(child, buffer));   // 2 つ目の要素
      expect(child.first_name == "Vincent");
   };

   "run-time read_jmespath"_test = [] {
      Home home{.family = {.father = {"Gilbert", "Fox", 28},
                           .mother = {"Anne", "Fox", 30},
                           .children = {{"Lilly"}, {"Vincent"}}}};

      std::string buffer{};
      expect(not glz::write_json(home, buffer));

      std::string first_name{};
      // 式を、普通の引数として渡す（実行時に評価される）
      auto ec = glz::read_jmespath("family.father.first_name", first_name, buffer);
      expect(not ec) << glz::format_error(ec, buffer);
      expect(first_name == "Gilbert");

      Person child{};
      expect(not glz::read_jmespath("family.children[0]", child, buffer));
      expect(child.first_name == "Lilly");
      expect(not glz::read_jmespath("family.children[1]", child, buffer));
      expect(child.first_name == "Vincent");
   };
};
```

### 実行時の式 {#jmespath-runtime}

実行時に式を分解（トークン化）するのは、高くつくことがあります。実行時版の `glz::read_jmespath` は `const glz::jmespath_expression&` を受け取る形もあります。式を前もって計算して再利用・キャッシュできるので、実行時の性能が良くなります。

```cpp
Person child{};
// 実行時の式は、前もって計算して保存しておくと、検索が効率的になる
glz::jmespath_expression expression{"family.children[0]"};
expect(not glz::read_jmespath(expression, child, buffer));
expect(child.first_name == "Lilly");
```

次の書き方もこれまでどおり使えます。

```cpp
expect(not glz::read_jmespath("family.children[0]", child, buffer));
```

### スライス {#jmespath-slice}

`[0:5]` のようなスライスで配列の一部を取り出せます。

```cpp
suite jmespath_slice_tests = [] {
   "slice compile-time"_test = [] {
      std::vector<int> data{0,1,2,3,4,5,6,7,8,9};
      std::string buffer{};
      expect(not glz::write_json(data, buffer));
      
      std::vector<int> slice{};
      expect(not glz::read_jmespath<"[0:5]">(slice, buffer));   // 先頭から 5 つ（添え字 0〜4）
      expect(slice.size() == 5);
      expect(slice[0] == 0);
      expect(slice[1] == 1);
      expect(slice[2] == 2);
      expect(slice[3] == 3);
      expect(slice[4] == 4);
   };
   
   "slice run-time"_test = [] {
      std::vector<int> data{0,1,2,3,4,5,6,7,8,9};
      std::string buffer{};
      expect(not glz::write_json(data, buffer));
      
      std::vector<int> slice{};
      expect(not glz::read_jmespath("[0:5]", slice, buffer));   // 実行時の式でも同じ
      expect(slice.size() == 5);
      expect(slice[0] == 0);
      expect(slice[1] == 1);
      expect(slice[2] == 2);
      expect(slice[3] == 3);
      expect(slice[4] == 4);
   };
   
   "slice compile-time multi-bracket"_test = [] {
      std::vector<std::vector<int>> data{{1,2},{3,4,5},{6,7}};
      std::string buffer{};
      expect(not glz::write_json(data, buffer));
      
      int v{};
      expect(not glz::read_jmespath<"[1][2]">(v, buffer));      // 2 つ目の配列の、3 つ目の要素
      expect(v == 5);
   };
   
   "slice run-time multi-bracket"_test = [] {
      std::vector<std::vector<int>> data{{1,2},{3,4,5},{6,7}};
      std::string buffer{};
      expect(not glz::write_json(data, buffer));
      
      int v{};
      expect(not glz::read_jmespath("[1][2]", v, buffer));
      expect(v == 5);
   };
};
```

## JSON のインクルード {#json-include}

JSON を設定ファイルに使うとオブジェクトの定義を別のファイルに分けたくなります。コピーが減り複数のファイルにまたがって入力を書き換える手間も減ります。ゲームなら敵の設定を `enemies.json` にステージの設定を `stage1.json` に分けて、メインの設定から取り込むといった使い方です。Glaze には `glz::file_include` という型があり構造体（や `glz::meta`）に足せます。キー名は自由でこの例では C++ に倣って `include` を選んでいます。

```cpp
struct includer_struct {
  glz::file_include include{};     // このキーが現れたら、指すファイルを読む
  std::string str = "Hello";
  int i = 55;
};
```

このオブジェクトを解析するときキー `include` に出会うと対応するファイルが、手元のオブジェクトに読み込まれます。

```cpp
includer_struct obj{};
std::string s = R"({"include": "./obj.json", "i": 100})";
glz::read_json(obj, s);
```

これで `./obj.json` が解析の途中で `obj` に読み込まれます。Glaze は順に解析するので、JSON ファイルの中の include が並ぶ順に評価されます。`file_include` は手元のオブジェクトにだけ読み込まれるので、include は深く入れ子にできます。

!!! note "パスは直前に読んだファイルからの相対"
    パスはいつも直前に読み込んだファイルの場所からの相対です。入れ子の include では include を書いたファイルからの相対パスだけを考えれば済みます。

### キーの欠落 {#include-missing}

include されたファイルはそれを名指しするオブジェクトの断片です。オブジェクトのキーの一部は include から来て、残りは include する側の文書から来ます。`error_on_missing_keys` のときの検査は include するオブジェクトが、両方の文書の和集合に対して行います。そのため、上の例はどちらの文書も単独ではすべてのキーを持たなくても、エラーなしで読めます。どちらの文書にもないキーはこれまでどおり報告され include されたファイルの中の入れ子のオブジェクトの欠落キーも報告されます。

### `glz::raw_or_file` {#raw-or-file}

!!! warning "非推奨"
    `glz::raw_or_file` は非推奨で将来のメジャー バージョンで削除されます。既存のファイルを指す文字列の値はそのファイルの中身に置き換えられるので、値が文字列のままかどうかは読み込み時のファイルシステムに依存します。信頼できない入力がプロセスが読めるあらゆるファイルを取り込めてしまいます。代わりに `glz::raw_json` を使いアプリケーションが「この値はパスだ」と決める場所でファイルを読み込みます。

非推奨の理由に沿った代わりの書き方です。

```cpp
struct config
{
   glz::raw_json input{}; // JSON の値、またはファイルを指す文字列
   std::string name{};
};

config cfg{};
if (auto ec = glz::read_json(cfg, buffer)) {
   // エラーの処理
}

// アプリケーションが、ここにある文字列をパスだと決める（どのパスを許すかも決める）
std::string path{};
if (not glz::read_json(path, cfg.input.str)) {
   std::string contents{};
   if (not bool(glz::file_to_buffer(contents, path)) && not glz::validate_json(contents)) {
      cfg.input.str = std::move(contents);     // ファイルの中身で置き換える
   }
}
```

`glz::raw_or_file` は `glz::file_include` に少し似ていますが、シリアライズも扱います。目的は高水準の設定ファイルの中から、JSON ファイルを任意で参照できるようにすることです。読み込まれたあとはファイルが `glz::raw_json` のように振る舞い逆シリアライズするまで形式を理解する必要がありません。この方法は include を 1 段しか許しません。`glz::file_include` のように無限に深い include には対応していません。

`glz::raw_or_file` の振る舞いは次のとおりです。入力が文字列の中の有効なファイルのパスならファイル全体が、`glz::raw_or_file` のメンバーの中の `std::string` に読み込まれます。内部のバッファは `glz::raw_json` と同じように扱われるので、文字をエスケープしません。入力が有効なファイルのパスでない、または文字列でないならその値は `glz::raw_json` のように検証されて保存されるだけです。シリアライズするときは `glz::raw_json` のようにそのまま出力されるので、入力のファイルを上の階層の文書に貼り付けたように見えます。読み込んだファイルはコメントを許して検証されコメントも一緒に書き出されます。これは正しい JSON ではないので、この方法で読むファイルにはコメントを入れないでください。

この方法の利点は 2 つです。`glz::raw_or_file` に読み込むファイルのレイアウトをプログラムが知る必要がありません。正しい JSON でありさえすれば、そのまま渡せます。読み込んだあとのシリアライズの出力は、結合したファイルのように見えるので、ファイルをエスケープした文字列の形より読みやすく整えやすいです。エスケープと逆エスケープも要らず検証だけで済むので、より効率的でもあります。

## ディレクトリの読み書き {#directory-io}

Glaze はディレクトリ全体のファイルを map のようなオブジェクトへ読み書きできます。ステージごとに 1 ファイルを置いたフォルダーをまとめて読み込むといった使い方ができます。`#include "glaze/glaze.hpp"` か個別に次を include します。読み込みには `#include "glaze/file/read_directory.hpp"`、書き込みには `#include "glaze/file/write_directory.hpp"` です。

map のキーは個々のファイルへのパス、値は任意の C++ の型です。次のコードは 2 つのファイルパスと対応する構造体の map を 2 つのファイルへ書き出します。そのあと作ったディレクトリを同じ形の既定の構造へ読み込みます。

```cpp
std::map<std::filesystem::path, my_struct> files{{"./dir/alpha.json", {}}, {"./dir/beta.json", {.i = 0}}};
expect(not glz::write_directory(files, "./dir"));    // ディレクトリへ書き出す

std::map<std::filesystem::path, my_struct> input{};
expect(not glz::read_directory(input, "./dir"));     // ディレクトリから読み込む
expect(input.size() == 2);
expect(input.contains("./dir/alpha.json"));
expect(input.contains("./dir/beta.json"));
expect(input["./dir/beta.json"].i == 0);
```

## 浮動小数点数の書き込み精度の上限 {#float-precision}

JSON の数値は `double` の 17 桁近い精度が要らないことが、よくあります。座標を JSON で送るなら `float` の精度（7 桁ほど）で十分で、短いほど速く小さくなります。Glaze には JSON を書くときの精度を制限する、コンパイル時のオプション（`float_max_write_precision`）があります。高い精度が要らないときの性能が上がります。ラッパー `glz::write_float32` と `glz::write_float64` はこのコンパイル時のオプションを個々の数値、配列、オブジェクトに設定します。ラッパー `glz::write_float_full` は上の階層の浮動小数点数の精度のラッパーのオプションをオフにします。

縮めた型の範囲を超える有限の値（たとえば `float32` に対する `1e100`）は、完全な精度で書かれます。狭めると無限大になってしまうからです。

!!! tip "もっと細かく整形したいとき"
    浮動小数点数の形式を細かく制御したい（小数の桁数、指数表記など）ときは `std::format` の文法を使う `float_format` オプションと `glz::float_format` ラッパーを使います。公式は `options.md` と `wrappers.md` の節を案内していますが、そのファイルは読んでいません。

単体テストの例です。

```cpp
struct float_opts : glz::opts
{
   glz::float_precision float_max_write_precision{};      // 精度の上限を持つオプション
};

struct write_precision_t
{
   double pi = std::numbers::pi_v<double>;
   
   struct glaze
   {
      using T = write_precision_t;
      // pi を、float32 の精度で書くラッパー
      static constexpr auto value = glz::object("pi", glz::write_float32<&T::pi>);
   };
};

suite max_write_precision_tests = [] {
   "max_write_precision"_test = [] {
      double pi = std::numbers::pi_v<double>;
      std::string json_double = glz::write_json(pi).value();                // 通常（double の精度）
      
      constexpr float_opts options{{}, glz::float_precision::float32};      // float32 の精度に制限する
      std::string json_float = glz::write<options>(pi).value();
      expect(json_double != json_float);                                    // 違う桁数になる
      expect(json_float == glz::write_json(std::numbers::pi_v<float>).value());   // float の pi を書いたものと同じ
      expect(!glz::read_json(pi, json_float));                              // 読み戻せる
      
      std::vector<double> double_array{ pi, 2 * pi };
      json_double = glz::write_json(double_array).value();
      json_float = glz::write<options>(double_array).value();
      expect(json_double != json_float);
      expect(json_float == glz::write_json(std::array{std::numbers::pi_v<float>, 2 * std::numbers::pi_v<float>}).value());
      expect(!glz::read_json(double_array, json_float));
   };
   
   "write_precision_t"_test = [] {
      write_precision_t obj{};
      std::string json_float = glz::write_json(obj).value();
      expect(json_float == R"({"pi":3.1415927})") << json_float;     // 7 桁ほどに縮む
   };
};
```

## `std::chrono` の対応 {#chrono}

ゲームは時間だらけです。経過時間、クールダウン、セーブした日時、サーバーのタイムスタンプなどがあります。これらを `std::chrono` の型で持っているときそのままシリアライズできれば、整数に直して戻す変換を書かずに済みます。Glaze は `std::chrono` の型を第一級にサポートし、duration（時間の長さ）と time point（時点）を自然にシリアライズ・逆シリアライズできます。

### 対応する型 {#chrono-types}

#### duration {#chrono-duration}

すべての `std::chrono::duration` が対応していて、数値の個数（`rep`。その duration 自身の周期で数えた値）としてシリアライズされます。この表現は Glaze のすべての形式（JSON、BEVE、CBOR、MessagePack、BSON、TOML、YAML、CSV、JSONB、EETF）で共通なので同じ型が、どの形式の間でも互換に往復できます。

```cpp
std::chrono::milliseconds ms{12345};
std::string json = glz::write_json(ms).value();  // "12345"

std::chrono::milliseconds parsed{};
glz::read_json(parsed, json);  // parsed.count() == 12345

// 同じ値を、バイナリの形式で：BEVE は、duration を元の整数の rep と
// バイト単位で同じ形に符号化する
std::string beve{};
glz::write_beve(ms, beve);
std::chrono::milliseconds from_beve{};
glz::read_beve(from_beve, beve);  // from_beve == ms
```

!!! note "BSON の場合"
    BSON は文書のルートが、素のスカラーではいけません。そのため duration は最上位の値ではなく、構造体や map のフィールドとして対応します（`rep` の BSON のネイティブな数値型で符号化されます）。

独自の周期を持つ duration を含めどの duration の型でも使えます。

```cpp
std::chrono::seconds s{3600};           // "3600"
std::chrono::nanoseconds ns{123456789}; // "123456789"
std::chrono::hours h{24};               // "24"

// 独自の周期（たとえば 60fps のフレーム）
using frames = std::chrono::duration<int64_t, std::ratio<1, 60>>;
frames f{120};  // "120"

// 浮動小数点数の rep
std::chrono::duration<double, std::milli> ms{123.456};  // "123.456"
```

#### system_clock の time point {#chrono-system}

`std::chrono::system_clock::time_point` は UTC の ISO 8601 の文字列としてシリアライズされます。

```cpp
auto now = std::chrono::system_clock::now();
std::string json = glz::write_json(now).value();
// "2024-12-13T15:30:45.123456789Z"
```

小数の秒の精度は time point の duration の型に合わせます。

```cpp
using namespace std::chrono;

sys_time<seconds> tp_sec{...};      // "2024-12-13T15:30:45Z"
sys_time<milliseconds> tp_ms{...};  // "2024-12-13T15:30:45.123Z"
sys_time<microseconds> tp_us{...};  // "2024-12-13T15:30:45.123456Z"
sys_time<nanoseconds> tp_ns{...};   // "2024-12-13T15:30:45.123456789Z"
```

解析は複数の ISO 8601 の形式に対応します。

```cpp
std::chrono::system_clock::time_point tp;

// Z で終わる UTC
glz::read_json(tp, "\"2024-12-13T15:30:45Z\"");

// タイムゾーンのオフセットつき
glz::read_json(tp, "\"2024-12-13T15:30:45+05:00\"");
glz::read_json(tp, "\"2024-12-13T15:30:45-08:00\"");

// 小数の秒つき
glz::read_json(tp, "\"2024-12-13T15:30:45.123456789Z\"");
```

`[0000, 9999]` のどの日付もそれを保持できる time point（`sys_time<seconds>` など）には、正確に読めます。代入先の duration が表せない日付は、巻き戻らずに `error_code::parse_error` で失敗します。64 ビットのナノ秒の個数が表せる範囲は 1677-09-21 から 2262-04-11 まででこれは、時計がナノ秒で刻む環境（libstdc++）の `system_clock::time_point` の範囲でもあります。

#### 日付だけの time point（`sys_days`） {#chrono-sysdays}

!!! warning "破壊的な変更"
    `std::chrono::sys_days` は以前は完全な ISO 8601 の日時 `"YYYY-MM-DDT00:00:00Z"` としてシリアライズされていました。今は日付だけの文字列 `"YYYY-MM-DD"` になります。読み込みは両方の形を受け付けるので、Glaze を更新した読み手側は互換のままです。ただし、新しい形を出す書き手は時刻の部分を厳密に要求する古い読み手を壊します。

duration の周期がちょうど `days` の time point（`std::chrono::sys_days`、つまり `std::chrono::sys_time<std::chrono::days>`）はこの精度では 1 日のうちの時刻がいつもゼロなので、日付だけの文字列としてシリアライズされます。

```cpp
using namespace std::chrono;

sys_days d = year{2024} / month{6} / day{15};
std::string json = glz::write_json(d).value();  // "2024-06-15"

sys_days parsed{};
glz::read_json(parsed, "\"2024-06-15\"");
```

読み込みでは日付だけの形と完全な ISO 8601 の日時のどちらも受け付けます。完全な日時はタイムゾーンのオフセットを UTC に適用したあとで、日の精度に切り下げられます。

```cpp
sys_days parsed{};
glz::read_json(parsed, "\"2024-06-15T15:30:45Z\"");      // parsed == 2024-06-15
glz::read_json(parsed, "\"2024-06-14T20:00:00-08:00\""); // parsed == 2024-06-15（UTC で）
```

落とし穴があります。「カリフォルニアの 6 月 14 日」のつもりで `"2024-06-14T23:00:00-08:00"`（`2024-06-15 07:00:00Z` に等しい）を出す送り手は、`2024-06-14` ではなく `2024-06-15` を受け取ります。日付はその瞬間の UTC の日付であって、オフセットのローカルの日付ではないからです。プロトコルが「ローカルの暦の日付」を意味するならオフセットつきの日時ではなく、素の `"YYYY-MM-DD"` を送ります。読み込みは書き込みの `[0000, 9999]` の範囲と対称にするため、負の年の文字列（`"-0001-01-01"`）と 5 桁以上の年を拒否します。

#### `std::chrono::year_month_day` {#chrono-ymd}

`std::chrono::year_month_day` は `"YYYY-MM-DD"` の JSON 文字列としてシリアライズされます。

```cpp
using namespace std::chrono;

year_month_day ymd{year{2024}, month{6}, day{15}};
std::string json = glz::write_json(ymd).value();  // "2024-06-15"

year_month_day parsed{};
glz::read_json(parsed, json);
```

`sys_days` と違い `year_month_day` は読み込みで日付だけの形しか受け付けません。完全な日時も受け付けたいなら `sys_days` のフィールドにします。年は書き込みで RFC 3339 の 4 桁の範囲 `[0000, 9999]` に入る必要があり、範囲外の値は巻き戻した桁を出す代わりに `error_code::constraint_violated` でシリアライズに失敗します。

#### UTC 時計の time point {#chrono-utc}

`std::chrono::utc_clock` の time point（`utc_time<Duration>`、`utc_seconds`）は同じ瞬間の `system_clock` の time point と同じ ISO 8601 の文字列にシリアライズされます。そのため、2 つの時計はワイヤー上で互いに入れ替えられます。

```cpp
using namespace std::chrono;

utc_seconds t = utc_clock::from_sys(sys_days{2024y / June / 15} + 12h + 34min + 56s);
std::string json = glz::write_json(t).value();  // "2024-06-15T12:34:56Z"
```

`system_clock` と違い `utc_clock` はうるう秒を数えます。うるう秒は RFC 3339 が許すとおり `23:59:60` として書かれ読まれます。

```cpp
utc_seconds leap = utc_clock::from_sys(sys_days{2016y / December / 31} + 86399s) + 1s;
glz::write_json(leap).value();  // "2016-12-31T23:59:60Z"
```

注意点が 5 つあります。

- 読み込みで `:60` が受け付けられるのは、うるう秒が実際に挿入された場所だけです。それ以外の `:60` は `parse_error` です。`system_clock` の代入先はこれまでどおり `:60` を拒否します。
- うるう秒を扱わない読み手は `:60` を拒否することがあります。影響があるのはこれまでに挿入された 27 回のうるう秒だけで、2016 年以降はありません。
- 標準ライブラリが `utc_clock` を提供している環境（`GLZ_HAS_UTC_CLOCK`、つまり `__cpp_lib_chrono >= 201907L`。libstdc++ と MSVC）でだけ使えます。Apple の libc++ は提供していません。
- 1 秒を割り切る duration（`seconds` 以下）だけが使えます。`utc_time<days>` のように粗いものは暦の境界に合わないので、コンパイルできません。日付には `sys_days` か `year_month_day` を使います。
- うるう秒のデータは標準ライブラリのタイムゾーン データベースから来ます。読み込めなければシリアライズは `error_code::feature_not_supported` で失敗します。例外が無効なときは標準ライブラリがプログラムを終了させます。

#### steady_clock の time point {#chrono-steady}

`std::chrono::steady_clock::time_point` は数値の個数（エポックからの時間）としてシリアライズされます。steady clock のエポックは実装依存で、暦の時刻として意味がないからです。

```cpp
auto start = std::chrono::steady_clock::now();
std::string json = glz::write_json(start).value();  // 数値の個数

std::chrono::steady_clock::time_point parsed;
glz::read_json(parsed, json);
// 正確に往復する。精度の損失なし
```

#### high_resolution_clock の time point {#chrono-hrc}

`std::chrono::high_resolution_clock` は主要な標準ライブラリのどれでも独立した時計ではありません。別名でありどの時計の別名かは実装によって違います。

| 標準ライブラリ | `high_resolution_clock` は | `high_resolution_clock::time_point` の振る舞い |
| --- | --- | --- |
| libc++（Clang）、MSVC STL | `steady_clock` | 数値の個数。すべての形式が対応 |
| libstdc++（GCC） | `system_clock` | ISO 8601 の文字列。`system_clock::time_point` に対応する形式だけ |

別名によって 2 つの型が同一になるので、Glaze はこれらに異なる振る舞いを与えられません。実際の影響は、`hrc::time_point` を含む型があるプラットフォームではコンパイルでき別のプラットフォームでは失敗しうることです。libstdc++ では `system_clock::time_point` になり BEVE、CSV、JSONB は対応していません（後の「形式ごとの対応」）。実際に意図する時計の名前を書くようにします。

```cpp
std::chrono::steady_clock::time_point t;  // 移植性あり：どの形式でも数値の個数
std::chrono::system_clock::time_point w;  // 移植性あり：壁時計。形式による対応の差がある
```

### epoch 時間のラッパー {#chrono-epoch}

ISO 8601 の文字列ではなく、Unix のタイムスタンプ（数値のエポック時間）を期待する API のために、Glaze には `epoch_time<Duration>` のラッパーがあります。

```cpp
#include "glaze/glaze.hpp"

// 使いやすい別名
glz::epoch_seconds  // 秒の Unix タイムスタンプ
glz::epoch_millis   // ミリ秒の Unix タイムスタンプ
glz::epoch_micros   // マイクロ秒の Unix タイムスタンプ
glz::epoch_nanos    // ナノ秒の Unix タイムスタンプ
```

使い方です。

```cpp
glz::epoch_seconds ts;
ts.value = std::chrono::system_clock::now();

std::string json = glz::write_json(ts).value();  // "1702481400"

glz::epoch_seconds parsed;
glz::read_json(parsed, json);
```

`epoch_time` のラッパーは `system_clock::time_point` との間で暗黙に変換されます。

```cpp
glz::epoch_millis ts = std::chrono::system_clock::now();
std::chrono::system_clock::time_point tp = ts;
```

API が数値のタイムスタンプを要求するときに構造体の中で使います。

```cpp
struct ApiResponse {
    std::string data;
    glz::epoch_millis created_at;  // 次のようにシリアライズされる：1702481400123
    glz::epoch_millis updated_at;
};

struct Event {
    std::string name;
    std::chrono::system_clock::time_point timestamp;  // ISO 8601 の文字列
    std::chrono::milliseconds duration;               // 数値の個数
};
```

### フィールドごとの形式の指定 {#chrono-per-field}

既定の表現は時計の型だけで決まります（`system_clock` は ISO 8601、`steady_clock` は数値の個数、など）。1 つのフィールドだけ別の形にしたいときは、下のフィールドごとのラッパーが、形式を型から切り離します。`glz::meta<T>` の特殊化の `glz::object(...)` の中で使い `#include "glaze/chrono.hpp"` が必要です。

#### `glz::date_format`：strftime の一部の書き方 {#chrono-date-format}

`glz::date_format(&T::member, "pattern")` は `system_clock` か `utc_clock` の time point（または `year_month_day`）を ISO 8601 の代わりに `strftime` 風のパターンでシリアライズします。

```cpp
#include "glaze/chrono.hpp"

struct Event {
    std::chrono::system_clock::time_point start{};
    std::chrono::sys_days day{};
};

template <>
struct glz::meta<Event> {
    using T = Event;
    static constexpr auto value = glz::object(
        "start", glz::date_format(&T::start, "%Y-%m-%d %H:%M:%S"),  // "2026-06-18 12:34:56"
        "day",   glz::date_format(&T::day,   "%Y/%m/%d"));          // "2026/06/18"
};
```

このラッパーは双方向です。同じパターンで読み込みのときに値を解析し直します。

```cpp
Event e{};
e.start = std::chrono::sys_days{std::chrono::year{2026} / 6 / 18} + std::chrono::hours{12} +
          std::chrono::minutes{34} + std::chrono::seconds{56};

std::string json = glz::write_json(e).value();   // {"start":"2026-06-18 12:34:56","day":"..."}

Event parsed{};
auto ec = glz::read_json(parsed, json);           // parsed.start == e.start
```

メンバー ポインターとパターンは（テンプレート引数ではなく）普通の引数として渡されるので、メンバーの型が同じでも形式が違うフィールドが、それぞれ新しいテンプレートの実体化を増やすことがありません。パターンはやはりコンパイル時のリテラルで、コンパイル時に検証されます。

対応する変換指定子は次のとおりです（ロケールに依存しない設計）。

| 指定子 | 意味 | 指定子 | 意味 |
| --- | --- | --- | --- |
| `%Y` | 年（4 桁） | `%H` | 時（24 時間制、2 桁） |
| `%m` | 月（2 桁） | `%M` | 分（2 桁） |
| `%d` | 日（2 桁） | `%S` | 秒（2 桁） |
| `%F` | `%Y-%m-%d` | `%T` | `%H:%M:%S` |
| `%%` | 文字の `%` | | |

パターンはコンパイル時に検証されます。対応していない指定子（`%A`、`%j`、`%z` など）はハードなコンパイル エラーです。パターンには完全な暦の日付（`%Y %m %d`、または `%F`）が必要です。時刻だけのパターンは絶対的な time point を再構成できないので、拒否されます。`year_month_day` のフィールドは時刻の指定子（`%H %M %S %T`）を拒否します。

公式が「MVP の範囲」と書いている、注意と制限が 4 つあります。

- 時刻は UTC の壁時計として扱われます。 タイムゾーンの指定子はなく、分解されたフィールドは UTC で、ISO 8601 の書き込みと合っています。`utc_clock` のうるう秒は `%S` を `60` として書き読みます。
- 4 桁の年の範囲もそのまま適用されます。 ISO 8601 の書き込みと同じく、`[0000, 9999]` の外の年（や `ok()` でない `year_month_day`）は、巻き戻した桁を出す代わりに `error_code::constraint_violated` でシリアライズに失敗します。
- `%S` は整数の秒だけを書きます。 入力した書式には 1 秒未満を置く場所がないので、書き込みで切り捨てられ秒より細かい値を `%S` のパターンで往復させるのは、設計上ロスがあります。1 秒未満の忠実さが要るなら既定の ISO 8601 表現を使います。幅を明示した小数のトークン（`%3S` / `%6S` / `%9S`）は、予定されている拡張です。
- テキスト・JSON 系のバックエンドだけです。 `date_format` は JSON のシリアライザーを経由するテキストのラッパーなので、JSON 系のテキスト出力（NDJSON、stencil / mustache）でも動きます。独自のネイティブな符号化を持つバックエンド（BEVE、CBOR、MessagePack、BSON、TOML）にこれを使ったフィールドをシリアライズすると、黙って誤符号化するのではなく、コンパイル エラー（`glz::to<Format, …>` が未定義）になります。

#### `glz::epoch_count`：フィールドごとの Unix タイムスタンプ {#chrono-epoch-count}

`glz::epoch_count<Duration>(&T::member)` は `system_clock` か `utc_clock` の time point を `Duration` の単位の数値の Unix タイムスタンプとしてシリアライズします。`glz::epoch_time` という保存用のラッパーのフィールドごとの対になるもので、1 つのフィールドだけを epoch の個数にして、ほかを ISO 8601 のままにできます。

```cpp
#include "glaze/chrono.hpp"

struct Reading {
    std::chrono::system_clock::time_point observed{};   // ISO 8601（既定）
    std::chrono::sys_time<std::chrono::milliseconds> logged{};
};

template <>
struct glz::meta<Reading> {
    using T = Reading;
    static constexpr auto value = glz::object(
        "observed", &T::observed,                                       // "2026-06-18T12:34:56Z"
        "logged",   glz::epoch_count<std::chrono::milliseconds>(&T::logged));  // 1781786096789
};
```

`glz::epoch_time<Duration>`（メンバーをその型で宣言する、保存用の型）と違い `glz::epoch_count` は普通の `system_clock` の time point のメンバーを、その場で包むのでフィールドの元の型を保てます。`date_format` と同じく JSON のシリアライザーを経由する（NDJSON や stencil の出力でも動く）ので、ネイティブな符号化のバックエンド（BEVE、CBOR、MessagePack、BSON、TOML）ではコンパイル エラーです。

Unix 時間はうるう秒を数えないので、`utc_clock` のメンバーは Unix 時間へ変換されうるう秒は、その前の `:59` 秒として書かれます。うるう秒を保つには既定の ISO 8601 の形を使います。個数は JSON の整数として読まれ指数の形（`1e3` は `1000`）は受け付けられますが、小数（`1.5`）と引用符つきの数（`"1500"`）は `error_code::parse_error` で拒否されます。

### 完全な例 {#chrono-complete}

```cpp
#include "glaze/glaze.hpp"
#include <chrono>

struct LogEntry {
    std::string message;                                  // ログの文
    std::chrono::system_clock::time_point timestamp;      // ISO 8601 の文字列になる
    std::chrono::microseconds processing_time;            // 数値の個数になる
};

struct MetricsReport {
    glz::epoch_millis generated_at;                       // Unix ミリ秒の数値
    std::chrono::steady_clock::time_point uptime_start;   // 数値の個数
    std::vector<LogEntry> entries;
};

int main() {
    MetricsReport report;
    report.generated_at = std::chrono::system_clock::now();
    report.uptime_start = std::chrono::steady_clock::now();
    report.entries.push_back({
        "Request processed",
        std::chrono::system_clock::now(),
        std::chrono::microseconds{1234}
    });

    // シリアライズ
    std::string json = glz::write_json(report).value();

    // 逆シリアライズ
    MetricsReport parsed;
    glz::read_json(parsed, json);
}
```

出力は次のようになります。

```json
{
    "generated_at": 1702481400123,
    "uptime_start": 123456789012345,
    "entries": [
        {
            "message": "Request processed",
            "timestamp": "2024-12-13T15:30:45.123456Z",
            "processing_time": 1234
        }
    ]
}
```

### JSON での表現のまとめ {#chrono-summary}

| 型 | JSON の形式 | 例 |
| --- | --- | --- |
| `std::chrono::duration<Rep, Period>` | 数値の個数 | `12345` |
| `std::chrono::system_clock::time_point` | ISO 8601 の文字列 | `"2024-12-13T15:30:45Z"` |
| `std::chrono::sys_days`（`sys_time<days>`） | 日付の文字列 | `"2024-12-13"` |
| `std::chrono::utc_clock::time_point` | ISO 8601 の文字列 | `"2016-12-31T23:59:60Z"` |
| `std::chrono::year_month_day` | 日付の文字列 | `"2024-12-13"` |
| `std::chrono::steady_clock::time_point` | 数値の個数 | `123456789012345` |
| `glz::epoch_seconds` | Unix の秒 | `1702481400` |
| `glz::epoch_millis` | Unix のミリ秒 | `1702481400123` |
| `glz::epoch_micros` | Unix のマイクロ秒 | `1702481400123456` |
| `glz::epoch_nanos` | Unix のナノ秒 | `1702481400123456789` |

### 形式ごとの対応 {#chrono-format}

duration と個数で表す time point は、すべての形式で 1 つの表現を共有するので、自由に入れ替えられます。同じ meta のスキーマで、JSON と BEVE の両方を狙えます。暦の型は形式ごとに違います。壁時計の瞬間にはテキスト形式とバイナリ形式をまたぐ 1 つの自然な符号化がないからです。表の「対応」はその形式で読み書きでき「なし」は使えないという意味です。

| 型 | JSON | BEVE | CBOR | MsgPack | BSON | TOML | YAML | CSV | JSONB |
| --- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `duration<Rep, Period>` | 対応 | 対応 | 対応 | 対応 | 対応 | 対応 | 対応 | 対応 | 対応 |
| `steady_clock::time_point` | 対応 | 対応 | 対応 | 対応 | 対応 | 対応 | 対応 | 対応 | 対応 |
| `system_clock::time_point` | 対応 | なし | 対応 | 対応 | 対応 | 対応 | 対応 | なし | なし |
| `sys_days` | 対応 | なし | 対応 | なし | なし | 対応 | 対応 | なし | なし |
| `utc_clock::time_point` | 対応 | なし | 対応 | なし | なし | 対応 | 対応 | なし | なし |
| `year_month_day` | 対応 | なし | なし | なし | なし | 対応 | 対応 | なし | なし |
| `glz::epoch_time<D>` | 対応 | なし | 対応 | なし | なし | なし | なし | なし | なし |

`high_resolution_clock::time_point` は別名なので表に載せていません。libc++ と MSVC では `steady_clock` の行に libstdc++ では `system_clock` の行に従います。対応しない組み合わせは黙って別の動作に落ちるのではなく、コンパイル時のエラー（`write_supported` / `read_supported` が `false` を報告）になります。壁時計の瞬間を暦に対応しない形式で運びたいなら既知のエポックからの duration（たとえば `std::chrono::milliseconds` のフィールド）として保存します。どの形式も同じように符号化できます。

### 備考 {#chrono-notes}

公式がまとめている注意は 5 つあります。スレッドの安全性として `std::chrono` のシリアライズは、静的なバッファなしで完全にスレッド セーフです。精度として往復のシリアライズは対応するすべての型で完全な精度を保ちます。検証として不正な ISO 8601 の文字列は `glz::error_code::parse_error` を返します。タイムゾーンとして time point は常に UTC との間で変換され、入力のオフセットは正しく適用されます。うるう秒として `std::chrono::system_clock` は Unix 時間を使いうるう秒を数えないので、`23:59:60` は `system_clock` では解析エラーです。`utc_clock` の time point はうるう秒を `23:59:60` として書き読みます。

### TOML と CBOR の日時 {#chrono-toml-cbor}

TOML にはネイティブの日時の型があり（引用符つきの文字列ではありません）、`glz::write_toml` / `glz::read_toml` では chrono の型が TOML のネイティブな日時の形式になります。`system_clock::time_point` は TOML のオフセットつきの日時（`2024-06-15T10:30:45Z`）に `utc_clock::time_point` は、うるう秒を `23:59:60` とした TOML のオフセットつきの日時になります。`year_month_day` は TOML のローカルの日付（`2024-06-15`）に `hh_mm_ss<Duration>` は TOML のローカルの時刻（`10:30:45.123`）になります。duration とそのほかの time point は数値です。フィールドごとの `glz::date_format` / `glz::epoch_count` のラッパーは JSON のテキスト専用で、`glz::write_toml` ではコンパイルできません。ネイティブの（ラッパーのない）chrono のメンバーは、上のとおり TOML の日時としてシリアライズされます。詳しくは[TOML の日付と時刻](#toml-datetime)の節にあります。

CBOR には RFC 8949 が定義する、日付と時刻の標準の意味づけタグがあります。`glz::write_cbor` / `glz::read_cbor` では chrono の型がそれらのタグを使います。`system_clock::time_point` はタグ 0 と RFC 3339 の日時のテキスト文字列、`utc_clock::time_point` はタグ 0 とうるう秒を `23:59:60` とした RFC 3339 のテキスト文字列で、タグ 1 の入力は Unix 時間として読まれます。`epoch_seconds` はタグ 1 とエポックからの整数の秒、`epoch_millis` / `epoch_micros` / `epoch_nanos` はタグ 1 とエポックからの float64 の秒です。`std::chrono::duration` は元の単位の素の整数の個数、`std::chrono::steady_clock::time_point` は素の整数の個数（タグなし）です。詳しい表、読み込みの寛容さの規則、安全性は[CBOR の日付と時刻](#cbor-chrono)の節にあります。

## 遅延 JSON（lazy_json） {#lazy-json}

巨大な JSON ファイル（たとえば何十 MB ものワールドのダンプ）から 2、3 個の項目だけが欲しいことがあります。全体を構造体に読み込むと使わない部分の解析と確保に時間もメモリも使います。Glaze には本当に遅延する JSON パーサー `glz::lazy_json` があります。必要になったときに解析し、事前の処理はまったくありません。大きな JSON の文書から、離れたいくつかの項目だけを取り出すのに向いています。

### いつ使うか {#lazy-json-when}

大きな JSON から 1〜3 個の項目だけを取り出すなら `glz::lazy_json` です。文書の先頭の近くにある項目だけなら `glz::lazy_json` か `partial_read` です。構造体への完全な逆シリアライズなら `glz::read_json` です。すべての要素を 1 回の走査でたどるなら `glz::lazy_json` です。配列に何度もランダムにアクセスするなら `glz::lazy_json` に `.index()` を足します。構造が分からない動的な JSON を持続するメモリで持つなら `glz::generic` です。

### 基本の使い方 {#lazy-json-basic}

```cpp
#include "glaze/json.hpp"

std::string json = R"({"name":"John","age":30,"active":true,"balance":12345.67})";
auto result = glz::lazy_json(json);                    // 解析せず、先頭のバイトだけ見る
if (result) {
    auto& doc = *result;                               // 文書への参照

    // フィールドに遅延してアクセスする。触ったところだけが解析される
    auto name = doc["name"].get<std::string_view>();
    auto age = doc["age"].get<int64_t>();
    auto active = doc["active"].get<bool>();
    auto balance = doc["balance"].get<double>();

    if (name && age && active && balance) {
        std::cout << *name << " is " << *age << " years old\n";
    }
}
```

### なぜ遅延なのか {#lazy-json-why}

`glz::lazy_json` は事前の仕事がゼロです。`lazy_json()` はポインターを保存して最初のバイトを検証するだけで、O(1) です。フィールドへのアクセスはそのフィールドを見つけるのに必要なバイトだけを走査します。

### UTF-8 の検証 {#lazy-json-utf8}

性能を最大にするため `lazy_json` は最初の解析中とフィールドの走査中に検証をしません。検証は文字列の値を取り出すときに行われます。

`get<std::string>()` はエスケープ シーケンス（`\n`、`\uXXXX` など）を処理し UTF-8 の符号化を検証して、不正な入力に `error_code::invalid_utf8` で失敗します。`get<std::string_view>()` は検証も処理もない JSON のバッファの生のビューを返します。

検証した UTF-8 の文字列とエスケープの展開が要るなら `get<std::string>()` を使います。そうでなければ `get<std::string_view>()` の方が速いのですが、返るバイトは未検証です。文書全体を前もって検証するにはバッファに `glz::validate_json` を通します。`get<std::string>()` は文書の `validate_utf8` オプションに従うので、そのオプションを `false` にして開いた `lazy_json` は、エラーの代わりに生のバイトを返します。

!!! note "文書全体は検証しない"
    `glz::lazy_json` はインスタンス化した C++ の値が正しい JSON であることは保証します（`std::string_view` を除く）が、文書全体を検証しません。遅延の解析にはたいていそれが要らないからです。高性能な完全な検証が欲しいなら C++ の構造体を使います。純粋な検証だけなら `glz::validate_json` を使います。

### 入れ子のオブジェクトへのアクセス {#lazy-json-nested}

深く入れ子になったフィールドへ効率よくアクセスできます。

```cpp
std::string json = R"({
   "user": {
      "profile": {
         "name": "Alice",
         "email": "alice@example.com"
      },
      "settings": {
         "theme": "dark"
      }
   }
})";

auto result = glz::lazy_json(json);
if (result) {
    auto& doc = *result;

    // フィールドのアクセスを連ねる。各段が遅延する
    auto email = doc["user"]["profile"]["email"].get<std::string_view>();
    if (email) {
        std::cout << "Email: " << *email << "\n";
    }
}
```

### 配列へのアクセス {#lazy-json-array}

配列の要素は添え字でアクセスします。

```cpp
std::string json = R"({
   "items": [
      {"id": 1, "value": 100},
      {"id": 2, "value": 200},
      {"id": 3, "value": 300}
   ]
})";

auto result = glz::lazy_json(json);
if (result) {
    auto& doc = *result;

    // 特定の配列の要素にアクセスする
    auto first_value = doc["items"][0]["value"].get<int64_t>();
    auto third_id = doc["items"][2]["id"].get<int64_t>();

    if (first_value && third_id) {
        std::cout << "First value: " << *first_value << "\n";
        std::cout << "Third id: " << *third_id << "\n";
    }
}
```

### 反復 {#lazy-json-iterate}

配列とオブジェクトを効率よく反復できます。

```cpp
std::string json = R"({"items": [{"id": 1}, {"id": 2}, {"id": 3}]})";
auto result = glz::lazy_json(json);

if (result) {
    auto& doc = *result;

    // 配列の要素を反復する
    int64_t sum = 0;
    for (auto item : doc["items"]) {
        auto id = item["id"].get<int64_t>();
        if (id) sum += *id;
    }
    std::cout << "Sum of ids: " << sum << "\n";
}
```

オブジェクトではキーと値の両方にアクセスできます。

```cpp
std::string json = R"({"a": 1, "b": 2, "c": 3})";
auto result = glz::lazy_json(json);

if (result) {
    for (auto item : result->root()) {               // ルートのオブジェクトを反復する
        std::cout << item.key() << ": ";             // キー
        auto val = item.get<int64_t>();              // 値
        if (val) std::cout << *val;
        std::cout << "\n";
    }
}
```

#### 壊れた入れ物 {#lazy-json-malformed}

反復はたどる要素の間の区切りを検査します。カンマやコロンが欠けているまたは入れ物が閉じ括弧の前に終わると、最後に返る要素がエラーの要素になります。`has_error()` が真になり `error()` は `expected_comma`、`expected_colon`、`unexpected_end` のどれかで `read_into` と `get` もそのエラーを返します。そのあと反復は終わります。たとえば `[1 2]` は `1` のあとに `expected_comma` のエラーを返し、途切れた `[1,2` は `1`、`2` のあとに `unexpected_end` のエラーを返します。

```cpp
for (auto item : doc["items"]) {
    if (item.has_error()) {
        // 配列は、この時点で壊れている
        break;
    }
    // ...
}
```

整った入力ではこの検査にコストはかかりません。反復が次の要素を見つけるためにすでに各区切りを読んでいるからです。`[1,]` や `[1,,2]` のような空の要素はエラーの要素ではありませんが、`read_into` や `get` で読もうとすると失敗します。値自体は `read_into` や `get` が解析する以上には検証されずほかのアクセサー（`size()`、`index()`、`operator[]`）は区切りを検査しません。文書全体を検証する必要があるときは `glz::validate_json` を使います。

### O(1) アクセスのための索引つきビュー {#lazy-json-index}

何度もランダムにアクセスしたり繰り返し反復したりするときは、索引を作ると要素へ O(1) でアクセスできます。

```cpp
std::string json = R"({"users": [{"id": 0}, {"id": 1}, ..., {"id": 999}]})";
auto result = glz::lazy_json(json);

if (result) {
    // 索引を 1 度だけ作る。O(n) の走査
    auto users = (*result)["users"].index();

    // 以降は O(1) の操作：
    size_t count = users.size();        // O(1)：走査しない
    auto user500 = users[500];          // O(1)：直接アクセス
    auto user999 = users[999];          // O(1)：位置に関わらない

    // 反復の前進も O(1)
    for (auto& user : users) {
        auto id = user["id"].get<int64_t>();  // 入れ子のアクセスは、まだ遅延する
    }
}
```

`.index()` を使うかどうかの目安です。ランダムなアクセスが 1 回だけなら索引なしが O(k)、索引ありが O(n) の構築と O(1) なので、索引は作りません。ランダムなアクセスが 5 回以上なら索引なしが O(5k)、索引ありが O(n) の構築と O(5) なので、索引を使います。複数回の反復なら索引なしが毎回 O(n)、索引ありが O(n) の構築と毎回 O(n) なので、索引を使います。反復の前にサイズが要るなら索引なしが O(n)、索引ありは構築後に O(1) なので、索引を使います。1 回の順次の反復なら索引なしが O(n)、索引ありが O(n) の構築と O(n) なので、索引は作りません。ここで k はそのフィールドに届くまでに読み飛ばすバイト数です。

索引つきビューの API です。

```cpp
auto indexed = doc["items"].index();

// O(1) のサイズの問い合わせ
size_t count = indexed.size();

// O(1) の空の検査
if (!indexed.empty()) { /* ... */ }

// 位置による O(1) のランダム アクセス
auto third = indexed[2];

// 索引つきのオブジェクトでは：O(n) のキーの検索（線形探索）
auto value = indexed["key"];

// オブジェクトがキーを含むかの検査
if (indexed.contains("key")) { /* ... */ }

// 完全なランダム アクセスのイテレーターに対応
auto it = indexed.begin();
it += 50;                    // 50 要素先へ飛ぶ
auto elem = it[10];          // 10 要素先にアクセスする
auto dist = indexed.end() - it;  // 終わりまでの距離
```

索引つきビューから返る要素はやはり `lazy_json_view` のオブジェクトです。入れ子のフィールドへのアクセスは遅延のままです。

```cpp
auto users = doc["users"].index();

// 500 番目のユーザーへは O(1) で届く
auto user = users[500];

// 入れ子のアクセスは、まだ遅延する："email" のフィールドだけを走査する
auto email = user["profile"]["email"].get<std::string_view>();
```

公式の計測では 1000 要素の配列への 10 回のランダム アクセスで、索引なしの `lazy_json` が 232 MB/s（アクセスのたびに先頭から走査）、索引つきが 993 MB/s（索引は 1 度だけ作りアクセスは O(1)）でした。この使い方では索引つきが索引なしより 327% 速いそうです。計測した環境はこの節の文書には書かれていません。

### 性能の最適化：順次のアクセス {#lazy-json-sequential}

`lazy_json` から最大の性能を引き出す鍵は**キーを文書の順にアクセスする**ことです。パーサーは位置のポインターを持ち前に止まったところから走査を続けます。

```cpp
std::string json = R"({"a":1,"b":2,"c":3,"d":4,"e":5})";
auto result = glz::lazy_json(json);

if (result) {
    auto& doc = *result;

    // 速い：順次のアクセス。全体で O(n)
    doc["a"].get<int64_t>();  // 先頭から走査して "a" を見つける
    doc["b"].get<int64_t>();  // "a" の後ろから続けて "b" を見つける
    doc["c"].get<int64_t>();  // "b" の後ろから続けて "c" を見つける
    doc["d"].get<int64_t>();  // "c" の後ろから続けて "d" を見つける
    doc["e"].get<int64_t>();  // "d" の後ろから続けて "e" を見つける
    // 合計：オブジェクトを 1 度走査した
}
```

アクセスの順による計算量の違いです。文書の順（`a`、`b`、`c`、`d`、`e`）なら全体で O(n) です。逆順（`e`、`d`、`c`、`b`、`a`）ならアクセスのたびに O(n) です。ランダムな順（`c`、`a`、`e`、`b`、`d`）もアクセスのたびに O(n) です。

順序が効く理由をキーが 1000 個のオブジェクトの 5 つのキーへのアクセスで見ます。順次のアクセスでは `doc["key_001"]` が 1 つのキーを走査し、`doc["key_002"]` が `key_001` から続けて 1 つ走査し `key_003`、`key_004`、`key_005` も 1 つずつで合計は約 5 個のキーの走査です。逆順のアクセスでは `doc["key_005"]` が先頭から 5 個を走査し、`doc["key_004"]` が巻き戻して 1004 個、`key_003` が 1003 個、`key_002` が 1002 個、`key_001` が 1001 個を走査し、合計は約 5014 個のキーの走査で、**1000 倍遅く**なります。

実際のための指針が 4 つあります。

1. JSON の構造を知っておく。 キーの順序を知っているならその順にアクセスします。

    ```cpp
    // JSON：{"id":1,"name":"...","email":"...","created_at":"..."}
    // 文書の順にアクセスする：
    auto id = doc["id"].get<int64_t>();
    auto name = doc["name"].get<std::string_view>();
    auto email = doc["email"].get<std::string_view>();
    auto created = doc["created_at"].get<std::string_view>();
    ```

2. 順序が分からないときはイテレーターを使う。 すべてのキーが要るが順序を知らないなら反復します。

    ```cpp
    for (auto item : doc.root()) {
       auto key = item.key();
       // キーと値の組を、文書の順に 1 つずつ処理する
    }
    ```

3. 1 つのフィールドだけのアクセスは、いつも速い。 1 つのフィールドへのアクセスは、そのフィールドの位置を k として O(k) で、ペナルティがありません。
4. 入れ子のアクセスは独立している。 入れ子のオブジェクトごとに独自の位置の追跡を持ちます。

    ```cpp
    // 各段が、自分のオブジェクトを、独立に走査する
    doc["user"]["profile"]["email"]  // 速い：3 回の別々の走査
    ```

巻き戻しの振る舞いもあります。文書の前の方にあるキーにアクセスすると、パーサーは巻き戻します。

```cpp
doc["c"].get<int64_t>();  // 位置は "c" の後ろになる
doc["a"].get<int64_t>();  // 巻き戻す："c" から終わりまで、そして先頭から "a" まで走査する
```

これでも正しく動きますが順次のアクセスより遅くなります。先頭から走査し直したいときは位置をリセットします。

```cpp
doc.reset_parse_pos();  // 次のアクセスは、先頭から始まる
```

### ストリーミング カーソル（任意のオプション） {#lazy-json-cursor}

大きな入れ物を反復して各要素を完全に読み込むときイテレーターは、次の要素の始まりを見つけるためにたった今渡した要素を走査し直す必要があります。`read_into` が同じバイトをすでにたどったのだから、この走査は純粋に重複した仕事です。

`lazy_streaming_cursor` オプションがこれをなくします。値を最後まで消費したときそのバイトの範囲が文書に記録され次に進むときに記録された終わりへ直接飛びます。

```cpp
struct stream_opts : glz::opts
{
   bool lazy_streaming_cursor = true;     // カーソルを有効にする
};

inline constexpr stream_opts stream{};

auto doc = glz::lazy_json<stream>(buffer);

for (auto& row : (*doc)["rows"]) {
   Row parsed{};
   if (not row.read_into(parsed)) {
      use(parsed);  // 次の ++ は、この行の再走査を省く
   }
}
```

この最適化は入れ子でも合成されます。閉じ括弧まで走り切った内側のイテレーターは、内側の入れ物全体を記録するので、外側の前進もそれを飛ばします。範囲が使われるのはイテレーターが今いる要素の位置から始まるときだけです。バイトのオフセットはバッファの中のちょうど 1 つの値を特定するので、この検査がイテレーターが交互に動いたり途中で放棄されたりするときに共有された 1 つの枠を安全に保ちます。一致しないものは普通の走査に戻ります。

コストは有効にしたときに `lazy_document` に `size_t` が 2 つ増えるだけで、無効のときは何も増えません。オプトインしない文書は以前とバイト単位で同じです。ビューとイテレーターはどちらの場合も変わりません。

スレッドの安全性として、範囲の記録は `const` のメソッドから文書に書き込みます。同じ `lazy_document` の互いに素な部分ビューに対して、2 つのスレッドが `read_into` を呼ぶとオプションがオフなら競合しませんが、オンなら競合します。スレッドごとに独自の `lazy_document` を持たせる（コピーは安い。バッファではなくポインターと長さを持つだけです）かオプションをオフのままにします。`lazy_document` は `operator[]` がキャッシュしたルートのビューの走査位置を進めるので、キーによるアクセスではそもそもどちらの場合も共有に安全ではありません。

効かない場合が 5 つあります。スカラーの要素は入れ物だけが記録され（後述）、数値、文字列、真偽値、null は軽い経路でもともと読み飛ばされます。`operator[]` でキーごとに消費される要素は前に説明した順次の `parse_pos_` の走査がすでに処理するので、範囲は作られません。読まずに読み飛ばされる要素は何も消費されていないので、記録するものがありません。`partial_read` は対象の既知のキーが埋まった時点でわざとパーサーを止めるので、要素の本当の終わりの手前で止まります。有限の（null 終端でない）バッファの最後の要素は、閉じ括弧ではなく `end_reached` で終わります。

カーソルが信頼するものと検証するものがあります。`read_into` はイテレーターを `parse<JSON>::op` に渡し、そこでイテレーターがどこに止まるかは、`from<JSON, T>` の特殊化次第です。Glaze 自身のリーダーは値の終わりで止まりますが、それは慣習でカーソルがただで検査できるものではありません。`glz::text` はわざとバッファの残りを飲み込みますし、カスタムのリーダーは先頭の一部だけを消費するかもしれません。止まった位置を無条件に信頼すると、整った文書が短い・間違った値の要素のストリームになってしまいどこにもエラーが報告されません。そこで範囲が記録されるのはその要素が入れ物で、解析がその入れ物自身の閉じ括弧でちょうど終わったときだけです。これは高速化する価値のある場合（再走査が高くつく大きな要素）を押さえほかの場所で止まるリーダーを退けます。

残る制限が 1 つあります。完全な内側の入れ物を消費するのに、要素自身の終わりの手前で止まるカスタムのリーダー（たとえば `[[1],2]` を読んで `[1]` のあとで止まる）は、この検査を通り抜けてしまいそれでも間違った範囲になります。そのようなリーダーは続くものを誤って解析するので、入れ子の構造で普通の `glz::read_json` とも元から非互換です。カスタムの `from<JSON, T>` の特殊化を書くならイテレーターを値の終わりに置いておきます。

測定された効果として、3 つのフィールドを持つオブジェクトの 9 MB の配列を行ごとに `read_into` し、Apple M1・clang `-O3` で測ると、カーソルなしが 575 MB/s、カーソルありが 955 MB/s（+66%）でした。`read_into` が各要素のどれだけを消費するかで利得が変わり要素が大きな入れ物ほど省かれる走査が大きいので、得をします。

### 広い数値の読み飛ばし（任意のオプション） {#lazy-json-wide}

入れ物を読み飛ばすときは深さを表す構造の文字（`"` `[` `]` `{` `}`）を探しながらバイトをたどります。その間にあるもの（数値、リテラル、カンマ、空白）はテーブル参照で 1 バイトずつ踏み越えます。

これは正しい既定の動作です。ふつうの JSON の数値は数バイトの長さで、広い SIMD 風の走査は 3 桁の数字では準備のコストを回収できません。しかし、長い数値のセルでできた文書（テレメトリのダンプ、書き出した行列、科学データ）はバイトの大半が数値の連なりの中にありそこでは 1 バイトずつのたどり方が支配的になります。

`lazy_wide_number_skip` はまさにその場合を狙います。短い数値には軽いテーブルのたどり方を使い連なりが 8 バイトを超えて続いたときだけ、8 バイトの SWAR 走査に切り替えます。

```cpp
struct wide_opts : glz::opts
{
   bool null_terminated = false;   // 必須：このオプションは、有限のバッファに適用される
   bool lazy_wide_number_skip = true;
};
```

有効にするときは自分のデータで測ります。これは本物のトレードオフでただの得ではなく、結果は数字の長さだけでなくほかの要素にも依存します。Apple M1、clang `-O3`、有限のバッファ、5 回の最良値を交互に測った、全体の走査の公式の数値です。

| 文書の形 | オプションなし | オプションあり | 差 |
| --- | ---: | ---: | --- |
| 長い数値の連なり（配列のセル） | 904 MB/s | 1231 MB/s | +36% |
| 長い数値（オブジェクトのキーつき） | 521 MB/s | 479 MB/s | -8% |
| 短い数値のセル | 380 MB/s | 380 MB/s | ±0% |
| 小さなオブジェクト（`{"k":"v","w":1}`） | 314 MB/s | 310 MB/s | -1% |
| 長い文字列 | 1877 MB/s | 1884 MB/s | ±0% |
| テレメトリのレコード | 485 MB/s | 478 MB/s | -1% |
| 入れ子の混合（典型的な API のペイロード） | 356 MB/s | 340 MB/s | -4% |

いちばん大事なのは数値の 2 行で、逆の向きを指しています。長い数値が配列のセルなら大きく得をします。 切り替わった走査がカンマと次のセルを 1 回の掃引で越えるので、1 つの数値よりずっと多くを読み飛ばせます。長い数値がオブジェクトの値だと損をしうるのです。 連なりが数バイト後の次のキーの `"` で終わるので、走査が準備のコストを回収できません。別の走査の仕方を使った独立の計測では、この場合が -19% まで悪くなったそうなので、上の -8% ではなく約 -20% を最悪の場合と考えます。配列の形の数値データには有効にし、それ以外はオフのままにします。オプションがオフなら生成されるコードは、このオプションがなかったころとバイト単位で同じなので、既定はまったくコストがありません。

制限が 2 つあります。null 終端でないバッファだけが対象で、null 終端のバッファは自分の番兵で止まり切り離されたビューは終端のポインターを持たないこともあるので、そこではオプションは無視されます。正しさはオプションと無関係で、入れ物の中では構造を表さないバイトはすべて無視できるので早く遅く、またはまったく切り替えなくても、同じ位置に着きます。しきい値は性能のつまみで意味のつまみではありません。

### 型の検査 {#lazy-json-type}

取り出す前に値の型を検査できます。

```cpp
auto& doc = *result;
auto value = doc["field"];

if (value.is_object()) { /* ... */ }
if (value.is_array()) { /* ... */ }
if (value.is_string()) { /* ... */ }
if (value.is_number()) { /* ... */ }
if (value.is_boolean()) { /* ... */ }
if (value.is_null()) { /* ... */ }

// 明示的な bool への変換：null でもエラーでもなければ真
if (value) {
    // 値が存在して、null ではない
}
```

### `get<T>()` が対応する型 {#lazy-json-get}

`get<T>()` が受け取れる型は `bool`（真偽値）、`int32_t` と `int64_t`（符号つきの整数）、`uint32_t` と `uint64_t`（符号なしの整数）、`float` と `double`（浮動小数点数）、`std::string`（エスケープを処理する文字列）、`std::string_view`（エスケープを処理しない生の文字列のビュー）、`std::nullptr_t`（null の値）です。

### エラー処理 {#lazy-json-error}

すべての操作はエラーを調べられる値を返します。

```cpp
auto result = glz::lazy_json(json);
if (!result) {
    // 解析のエラー
    auto error = result.error();
    std::cout << "Error: " << glz::format_error(error, json) << "\n";
    return;
}

auto& doc = *result;
auto value = doc["missing_key"];

if (value.has_error()) {
    // キーが見つからない、または型のエラー
    auto ec = value.error();
    // エラーを処理する...
}

auto num = doc["field"].get<int64_t>();
if (!num) {
    // 取り出しに失敗した（型が違う、解析のエラーなど）
    auto error = num.error();
    // エラーを処理する...
}
```

壊れた入れ物を反復するとエラーの要素が最後に返ります（[壊れた入れ物](#lazy-json-malformed)）。

### 入れ物のメソッド {#lazy-json-container}

```cpp
auto& doc = *result;
auto arr = doc["items"];

// 入れ物が空かの検査
if (arr.empty()) { /* ... */ }

// 要素の数を得る（走査が必要）
size_t count = arr.size();

// オブジェクトがキーを含むかの検査
if (doc.root().contains("name")) { /* ... */ }
```

### 構造体へ逆シリアライズする {#lazy-json-struct}

遅延のビューを直接型つきの構造体へ逆シリアライズするには、`glz::read_json()` を使います。

```cpp
struct User {
   std::string name;
   int age;
   bool active;
};

std::string json = R"({
   "user": {"name": "Alice", "age": 30, "active": true},
   "metadata": {"version": 1, "large_data": "..."}
})";

auto result = glz::lazy_json(json);
if (result) {
    // 遅延して "user" まで移動し、構造体へ逆シリアライズする
    User user{};
    auto ec = glz::read_json(user, (*result)["user"]);

    // user.name == "Alice", user.age == 30, user.active == true
}
```

Glaze が `lazy_json_view` を直接受け取る `read_json` の多重定義を持つので、これが動きます。遅延の移動が "metadata" を完全に飛ばし、逆シリアライズは 1 回の走査で済みます（二重の走査がありません）。この混ぜ方は遅延の移動で要らない部分を飛ばし、必要な部分に Glaze の最適化された構造体の解析を使い実行時のフィールドのアクセスの代わりに、コンパイル時に検査される構造体を得るという 3 つの良さを併せ持ちます。

索引つきビューと組み合わせると、配列の要素をランダムに効率よく逆シリアライズできます。

```cpp
struct Person {
   std::string name;
   Address address;
};

std::string json = R"({"people": [{"name": "Alice", ...}, {"name": "Bob", ...}, ...]})";

auto result = glz::lazy_json(json);
if (result) {
    // O(1) のランダム アクセスのために索引を作る
    auto people = (*result)["people"].index();

    // 500 番目の人だけを逆シリアライズする
    Person person{};
    glz::read_json(person, people[500]);
}
```

メンバー関数の書き方が好みなら `read_into()` が使えます。

```cpp
User user{};
(*result)["user"].read_into(user);  // glz::read_json(user, view) と同じ
```

`glz::read_json(value, view)` も `view.read_into(value)` も古い書き方の `glz::read_json(value, view.raw_json())` より約 49% 速いそうです。`raw_json()` を使う方法は値を 2 回走査する（範囲を見つけるのと解析するのと）必要があるからです。

#### `raw_json()` {#lazy-json-raw}

どの遅延のビューでも生の JSON のバイトの `std::string_view` を返します。JSON のテキスト自体が要るとき（ログ、転送、保存）に使います。

```cpp
auto result = glz::lazy_json(R"({"user": {"name": "Alice"}, "count": 5})");

// 値の種類ごとの生の JSON を得る
(*result).raw_json();                  // {"user": {"name": "Alice"}, "count": 5}
(*result)["user"].raw_json();          // {"name": "Alice"}
(*result)["user"]["name"].raw_json();  // "Alice"
(*result)["count"].raw_json();         // 5
```

逆シリアライズには性能のために `glz::read_json(value, view.raw_json())` ではなく `glz::read_json(value, view)` を使います。

### 遅延のビューを書く {#lazy-json-write}

遅延のビューは JSON へ書き戻せます。

```cpp
auto& doc = *result;
auto user = doc["user"];

std::string output;
auto ec = glz::write_json(user, output);
// output には、"user" のフィールドだけの JSON が入る
```

書かれるバイトは `raw_json()` が返すバイトと同じなので、ビューを書くのは再シリアライズではなく、元のテキストのコピーです。書式、キーの順序、数値の綴りがすべてそのまま保たれます。

書き込みは値の範囲を文書のオプションの下で決めます。つまり、`null_terminated = false` で開いたバッファのビューはそのバッファの中に収まります。値が途切れているとき（閉じ括弧に届かない入れ物、閉じ引用符に届かない文字列）は何も書かずにエラーを報告します。文書の最後のバイトまで続くスカラーは、途切れではなく完全なので普通に書かれます。遅延の API のほかの部分と同じく、書き込みもスカラーを検証せず壊れたリテラルは、`raw_json()` が返すとおりにそのまま写されます。

### オプション {#lazy-json-options}

null 終端でないバッファにはコンパイル時のオプションを使います。

```cpp
// null 終端の文字列用（既定。いちばん速い）
auto result = glz::lazy_json(json);

// null 終端でないバッファ用
constexpr auto opts = glz::opts{.null_terminated = false};
auto result = glz::lazy_json<opts>(buffer);
```

`glz::read` と同じくこのオプションはバッファの型から導かれます。自前の終端を持たない大きさを変えられるバッファ（`std::vector<char>` など）は、オプションに関わらず境界つきで読まれます。`std::string_view` は指す側を信じるので見ているメモリに終端がないときは `null_terminated = false` が要ります。

### メモリの配置 {#lazy-json-layout}

遅延のパーサーはメモリの余分な負担を最小にするように設計されています。`lazy_json_view` は 64 ビットのシステムで 48 バイト、32 ビットで 24 バイトです。

### ベスト プラクティス {#lazy-json-best}

公式のまとめている使い方が 8 つあります。

1. キーを文書の順にアクセスする。 いちばん大事な最適化です。順次のアクセスなら全体で O(n) です。`{"a":1,"b":2,"c":3}` なら `doc["a"]` が走査を始め `doc["b"]` が "a" から続け `doc["c"]` が "b" から続けます。合計でオブジェクトを 1 度走査します。
2. 文書の参照を保存する。 順次の走査の利益を得るために同じ文書のオブジェクトを使います。`auto& doc = *result;` と参照を保存すれば位置が doc に追跡され `doc["b"]` が `"a"` の止まったところから続きます。
3. 順序が分からないときはイテレーターを使う。 キーの順序が分からない、または全部のキーが要るなら `for (auto item : doc.root())` で、いつも効率よく文書の順に反復できます。
4. 何度かランダムにアクセスするなら `.index()` を使う。 多くの要素へ添え字でアクセスする、または何度も反復するなら `auto items = doc["items"].index();` で索引を 1 度作り `items[0]` や `items[items.size()-1]` を O(1) で得ます。
5. JSON のバッファを生かしておく。 遅延のパーサーは元のバッファへのポインターを保存するので、文書が生きている間はバッファが有効でなければなりません。
6. 文字列には `std::string_view` を優先する。 エスケープの処理が要らないなら `get<std::string_view>()` は `get<std::string>()` より速いです。
7. 少ないフィールドへのアクセスが、いちばん速くなる。 遅延の JSON が活きるのは、大きな文書から 1〜5 個のフィールドにアクセスするときです。完全な逆シリアライズなら `glz::read_json` を使います。
8. 構造体への逆シリアライズには `glz::read_json(value, view)` を使う。 `view.raw_json()` を渡すより約 49% 速く、値を 2 回走査しません。

### `partial_read` と遅延 JSON {#lazy-json-vs-partial}

JSON の一部だけを読む方法は Glaze に 2 つあります。フィールドがコンパイル時に分かるかで選びます。

`partial_read` を使うときはフィールドがコンパイル時に分かっていて、必要なフィールドだけの構造体を定義できるときコンパイル時の型検査がほしいとき、フィールドが文書の早い位置に現れるとき（構造体のフィールドがすべて見つかったところで中断します）、そしてハッシュによる検索（Glaze の最適化されたキーの照合）を使いたいときです。

```cpp
// 必要なフィールドだけを持つ構造体を定義する
struct Header {
   std::string id{};
   std::string type{};
};

std::string json = R"({"id":"abc123","type":"request","payload":{...large data...}})";
Header h{};
auto ec = glz::read<glz::opts{.partial_read = true}>(h, json);
// "id" と "type" が見つかったところで解析が止まる："payload" は解析されない
```

`lazy_json` を使うときはアクセスするフィールドが実行時に決まるとき 1 つのフィールドを調べてから、ほかを読むかを決めたいとき（条件つきのアクセス）、入れ子のフィールドをパスでアクセスしたいとき（`doc["user"]["email"]` など）、配列やオブジェクトの要素を反復したいときです。

```cpp
auto result = glz::lazy_json(json);
if (result) {
    auto& doc = *result;

    // どのフィールドにアクセスするかを、実行時に決める
    auto type = doc["type"].get<std::string_view>();
    if (type && *type == "user_event") {
        auto user_id = doc["user"]["id"].get<int64_t>();  // 条件つきでだけアクセスする
    }
}
```

性能の比べ方です。既知のフィールドが先頭の近くなら `partial_read` が非常に速く、`lazy_json` は速いので `partial_read` の勝ちです。既知のフィールドが散らばっているなら `partial_read` は中程度で、`lazy_json` は（順次なら）速いので順序次第です。条件つきのフィールドのアクセスと動的なフィールド名は、`partial_read` には向かず `lazy_json` が勝ちです。型安全な構造体は `partial_read` だけが持ちます。詳しい説明は公式の `partial-read.md` にあり[Glaze：JSON の詳細](glaze-json.md#partial)でもこのサイトの要約を読めます。

### すべての方式の比較 {#lazy-json-compare}

| 項目 | `read_json` | `partial_read` | `lazy_json` | `lazy_json` + `.index()` | `generic` |
| --- | --- | --- | --- | --- | --- |
| 解析の時間 | O(n) | 最悪 O(n) | O(1) | O(1) + 索引で O(n) | O(n) |
| フィールドのアクセス | O(1) | ハッシュ | O(k)* | 索引後 O(1) | O(1) |
| 配列のランダム アクセス | O(1) | なし | O(k)* | 索引後 O(1) | O(1) |
| メモリ使用量 | 構造体のサイズ | 構造体のサイズ | 約 48 バイト | 約 48 + 8n バイト | 動的 |
| 型の安全性 | コンパイル時 | コンパイル時 | 実行時 | 実行時 | 実行時 |
| 短絡 | しない | する | する | する | しない |
| 向いている場面 | 完全な逆シリアライズ | 既知の部分集合 | 少ないアクセス | 多いアクセス | 構造が不明 |

*k はフィールドに届くまでに読み飛ばすバイト数です。

### エスケープを含むキー {#lazy-json-escape}

キーの検索は文書の中の生のバイトと照合します。そのため、エスケープされて保存されたキーはエスケープした形で探す必要があります。`glz::escape_unicode` がコンパイル時にその形を作ります。

```cpp
std::string buffer = R"({"he said \"hi\"":1})";
auto doc = glz::lazy_json(buffer).value();

doc[glz::escape_unicode<R"(he said "hi")">].get<int64_t>();  // 1
doc[R"(he said "hi")"].get<int64_t>();                       // エラー：そのキーはない
```

ASCII でないキーは文書が生の UTF-8 で保存している限り（Glaze が既定で書く形です）、特別な扱いは要りません。

```cpp
std::string buffer = R"({"€uro":2})";
auto doc = glz::lazy_json(buffer).value();
doc["€uro"].get<int64_t>();  // 2
```

文書がそれらをエスケープして保存しているなら `glz::escape_unicode<"€uro">` が、合う `€uro` の形を作ります。

関連する公式の文書は `partial-read.md`、`generic-json.md`、`reading.md`、`json-pointer-syntax.md` です。このページでは読んでいません。

## 遅延 BEVE（lazy_beve） {#lazy-beve}

[遅延 JSON](#lazy-json)の BEVE 版です。`glz::lazy_beve` は本当に遅延する BEVE のパーサーで、事前の処理なしに必要になったときに解析します。大きな BEVE の文書から、離れた数個のフィールドだけを取り出したいときに向いています。使い方の骨組みは遅延 JSON とほぼ同じなので、このページでは違いと BEVE だけの機能を中心に書きます。公式の文書にある内容はすべて取り上げます。

### いつ使うか {#lazy-beve-when}

大きな BEVE から 1〜3 個のフィールドを取り出すなら `glz::lazy_beve` です。先頭近くのフィールドへのアクセスも `glz::lazy_beve` です。構造体への完全な逆シリアライズなら `glz::read_beve` です。全要素を 1 回の走査でたどるなら `glz::lazy_beve` です。配列へ何度もランダムにアクセスするなら `glz::lazy_beve` に `.index()` を足します。構造が不明で動的な BEVE を持続するメモリで持つなら `glz::generic` です。

### 基本の使い方 {#lazy-beve-basic}

```cpp
#include "glaze/beve.hpp"

struct User {
   std::string name{};
   int age{};
   bool active{};
};

User original{"John", 30, true};
std::vector<std::byte> buffer;
glz::write_beve(original, buffer);                  // BEVE にする

auto result = glz::lazy_beve(buffer);               // 解析せず、先頭のバイトだけ見る
if (result) {
    auto& doc = *result;

    // フィールドに遅延してアクセスする。触ったところだけが解析される
    auto name = doc["name"].get<std::string_view>();
    auto age = doc["age"].get<int64_t>();
    auto active = doc["active"].get<bool>();

    if (name && age && active) {
        std::cout << *name << " is " << *age << " years old\n";
    }
}
```

`glz::lazy_beve` は事前の仕事がゼロです。`lazy_beve()` はポインターを保存して最初のバイトを検証するだけで O(1) です。フィールドのアクセスはそのフィールドを見つけるのに必要なバイトだけを走査します。

### 遅延の解析に BEVE が向く理由 {#lazy-beve-adv}

BEVE のバイナリ形式は JSON に比べて、遅延の解析に有利な点がいくつかあります。型の判別は BEVE なら 1 バイトの検査で O(1) ですが、JSON は型を見分けるために走査が要り O(k) です。文字列の長さは BEVE なら長さが前に付いているので O(1) ですが、JSON は閉じ引用符を探すので O(n) です。入れ物のサイズは BEVE なら個数が前に付いているので O(1) ですが、JSON は全要素を走査して O(n) です。値の読み飛ばしは BEVE の固定長の型なら O(1) ですが、JSON は構造を解析する必要があり O(n) です。

### 入れ子のオブジェクトへのアクセス {#lazy-beve-nested}

深く入れ子になったフィールドへ効率よくアクセスできます。

```cpp
struct Address {
   std::string city{};
   std::string country{};
};

struct Profile {
   std::string name{};
   std::string email{};
};

struct UserProfile {
   Profile profile{};
   Address address{};
};

struct Container {
   UserProfile user{};
};

Container original{
   {{"Alice", "alice@example.com"}, {"New York", "USA"}}
};

std::vector<std::byte> buffer;
glz::write_beve(original, buffer);

auto result = glz::lazy_beve(buffer);
if (result) {
    auto& doc = *result;

    // フィールドのアクセスを連ねる。各段が遅延する
    auto email = doc["user"]["profile"]["email"].get<std::string_view>();
    if (email) {
        std::cout << "Email: " << *email << "\n";
    }
}
```

### 配列へのアクセス {#lazy-beve-array}

```cpp
struct Item {
   int id{};
   int value{};
};

struct Container {
   std::vector<Item> items;
};

Container original{{{1, 100}, {2, 200}, {3, 300}}};
std::vector<std::byte> buffer;
glz::write_beve(original, buffer);

auto result = glz::lazy_beve(buffer);
if (result) {
    auto& doc = *result;

    // 特定の配列の要素にアクセスする
    auto first_value = doc["items"][0]["value"].get<int64_t>();
    auto third_id = doc["items"][2]["id"].get<int64_t>();

    if (first_value && third_id) {
        std::cout << "First value: " << *first_value << "\n";
        std::cout << "Third id: " << *third_id << "\n";
    }
}
```

### 反復 {#lazy-beve-iterate}

配列とオブジェクトを効率よく反復できます。

```cpp
std::map<std::string, int> data{{"a", 1}, {"b", 2}, {"c", 3}};
std::vector<std::byte> buffer;
glz::write_beve(data, buffer);

auto result = glz::lazy_beve(buffer);
if (result) {
    // オブジェクトの項目を反復する
    int64_t sum = 0;
    for (auto& item : result->root()) {
        auto val = item.get<int64_t>();
        if (val) sum += *val;
    }
    std::cout << "Sum: " << sum << "\n";  // Sum: 6
}
```

オブジェクトではキーと値の両方にアクセスできます。

```cpp
for (auto& item : result->root()) {
    std::cout << item.key() << ": ";            // キー
    auto val = item.get<int64_t>();             // 値
    if (val) std::cout << *val;
    std::cout << "\n";
}
```

### O(1) アクセスのための索引つきビュー {#lazy-beve-index}

何度もランダムにアクセスしたり繰り返し反復したりするときは、索引を作ると要素へ O(1) でアクセスできます。

```cpp
std::map<std::string, int> data;
for (int i = 0; i < 1000; ++i) {
    data["key" + std::to_string(i)] = i;
}
std::vector<std::byte> buffer;
glz::write_beve(data, buffer);

auto result = glz::lazy_beve(buffer);
if (result) {
    // 索引を 1 度だけ作る。O(n) の走査
    auto indexed = result->root().index();

    // 以降は O(1) の操作：
    size_t count = indexed.size();      // O(1)：走査しない
    auto key500 = indexed["key500"];    // 索引つきのキーの中を線形探索
    auto first = indexed[0];            // O(1)：位置による直接アクセス

    // 反復の前進も O(1)
    for (auto& item : indexed) {
        auto val = item.get<int64_t>();  // 値のアクセスは、まだ遅延する
    }
}
```

`.index()` を使う目安は遅延 JSON と同じです（1 回のランダム アクセスは索引を作らない、5 回以上は使う複数回の反復は使う反復の前にサイズが要るなら使う 1 回の順次の反復は作らない）。索引つきビューの API も同じ形です。

```cpp
auto indexed = doc["items"].index();

// O(1) のサイズの問い合わせ
size_t count = indexed.size();

// O(1) の空の検査
if (!indexed.empty()) { /* ... */ }

// 位置による O(1) のランダム アクセス
auto third = indexed[2];

// 索引つきのオブジェクトでは：O(n) のキーの検索（線形探索）
auto value = indexed["key"];

// オブジェクトがキーを含むかの検査
if (indexed.contains("key")) { /* ... */ }

// 完全なランダム アクセスのイテレーターに対応
auto it = indexed.begin();
it += 50;                    // 50 要素先へ飛ぶ
auto elem = it[10];          // 10 要素先にアクセスする
auto dist = indexed.end() - it;  // 終わりまでの距離
```

### 性能の最適化：順次のアクセス {#lazy-beve-sequential}

`lazy_beve` から最大の性能を引き出す鍵もキーを文書の順にアクセスすることです。パーサーは位置のポインターを持ち前に止まったところから走査を続けます。

```cpp
std::map<std::string, int> data{{"a", 1}, {"b", 2}, {"c", 3}, {"d", 4}, {"e", 5}};
std::vector<std::byte> buffer;
glz::write_beve(data, buffer);

auto result = glz::lazy_beve(buffer);
if (result) {
    auto& doc = *result;

    // 速い：順次のアクセス。全体で O(n)
    doc["a"].get<int64_t>();  // 先頭から走査して "a" を見つける
    doc["b"].get<int64_t>();  // "a" の後ろから続けて "b" を見つける
    doc["c"].get<int64_t>();  // "b" の後ろから続けて "c" を見つける
    doc["d"].get<int64_t>();  // "c" の後ろから続けて "d" を見つける
    doc["e"].get<int64_t>();  // "d" の後ろから続けて "e" を見つける
    // 合計：オブジェクトを 1 度走査した
}
```

アクセスの順による計算量は遅延 JSON と同じです。文書の順なら全体で O(n)、逆順とランダムな順はアクセスのたびに O(n) です。前の方にあるキーへアクセスすると、パーサーは巻き戻します。

```cpp
doc["c"].get<int64_t>();  // 位置は "c" の後ろになる
doc["a"].get<int64_t>();  // 巻き戻す："c" から終わりまで、そして先頭から "a" まで走査する
```

これでも正しく動きますが順次のアクセスより遅くなります。先頭から走査し直したいときは位置をリセットします。

```cpp
doc.reset_parse_pos();  // 次のアクセスは、先頭から始まる
```

### 型の検査 {#lazy-beve-type}

取り出す前に値の型を検査できます。BEVE だけの検査もあります。

```cpp
auto& doc = *result;
auto value = doc["field"];

if (value.is_object()) { /* ... */ }
if (value.is_array()) { /* ... */ }
if (value.is_string()) { /* ... */ }
if (value.is_number()) { /* ... */ }
if (value.is_boolean()) { /* ... */ }
if (value.is_null()) { /* ... */ }

// BEVE だけ：配列の種類を検査する
if (value.is_typed_array()) { /* 要素の型がそろっている（型つき配列） */ }
if (value.is_generic_array()) { /* 要素の型がまちまち（汎用の配列） */ }

// 明示的な bool への変換：null でもエラーでもなければ真
if (value) {
    // 値が存在して、null ではない
}
```

### `get<T>()` が対応する型 {#lazy-beve-get}

`get<T>()` が受け取れる型は `bool`、`int32_t` と `int64_t`、`uint32_t` と `uint64_t`、`float` と `double`、`std::string`（文字列の値）、`std::string_view`（ゼロコピーの文字列のビュー）、`std::nullptr_t`（null の値）です。

数値の変換は `glz::read_beve` に従います。整数の値はどの整数型や浮動小数点型としても読めますが、浮動小数点数の値は整数型へ変換されません。`double` に対する `get<int64_t>()` はスカラーでも型つき配列の要素でも切り詰めた値ではなくエラーを報告します。

### エラー処理 {#lazy-beve-error}

```cpp
auto result = glz::lazy_beve(buffer);
if (!result) {
    // 解析のエラー
    auto error = result.error();
    std::cout << "Error code: " << static_cast<int>(error.ec) << "\n";
    return;
}

auto& doc = *result;
auto value = doc["missing_key"];

if (value.has_error()) {
    // キーが見つからない、または型のエラー
    auto ec = value.error();
    // エラーを処理する...
}

auto num = doc["field"].get<int64_t>();
if (!num) {
    // 取り出しに失敗した（型が違う、解析のエラーなど）
    auto error = num.error();
    // エラーを処理する...
}
```

### 入れ物のメソッド {#lazy-beve-container}

```cpp
auto& doc = *result;
auto arr = doc["items"];

// 入れ物が空かの検査
if (arr.empty()) { /* ... */ }

// 要素の数を得る（BEVE なら O(1)：個数が保存されている）
size_t count = arr.size();

// オブジェクトがキーを含むかの検査
if (doc.root().contains("name")) { /* ... */ }
```

### サイズのアクセサー {#lazy-beve-size}

値を取り出さずに文字列の長さや要素の数を得られます。検証に役立ちます。

```cpp
auto result = glz::lazy_beve(buffer);
if (result) {
    // 取り出す前に、文字列の長さを検証する
    if (result->size["username"] > 50) {
        // ユーザー名が長すぎる：解析せずに拒否する
        return error;
    }

    // 配列のサイズを調べる
    if (result->size["items"] == 0) {
        // 空の items の配列
    }

    // 添え字のアクセスでも動く
    size_t first_name_len = result->size[0];  // 配列用
}
```

`size()` が返すのは文字列なら文字の長さ配列なら要素の数、オブジェクトならキーの数、基本の型なら 0 です。任意のビューに対して直接 `size()` を呼ぶこともできます。

```cpp
auto username = (*result)["username"];
if (username.size() > 50) {
    // 長すぎる
}
```

### 構造体へ逆シリアライズする {#lazy-beve-struct}

遅延のビューを直接型つきの構造体へ逆シリアライズするには、`glz::read_beve()` を使います。

```cpp
struct User {
   std::string name;
   int age;
   bool active;
};

struct Container {
   User user;
   int version;
};

Container original{{"Alice", 30, true}, 1};
std::vector<std::byte> buffer;
glz::write_beve(original, buffer);

auto result = glz::lazy_beve(buffer);
if (result) {
    // 遅延して "user" まで移動し、構造体へ逆シリアライズする
    User user{};
    auto ec = glz::read_beve(user, (*result)["user"]);

    // user.name == "Alice", user.age == 30, user.active == true
}
```

Glaze が `lazy_beve_view` を直接受け取る `read_beve` の多重定義を持つので、これが動きます。遅延の移動がほかのフィールドを完全に飛ばし、逆シリアライズは 1 回の走査で済みます。この混ぜ方は不要な部分を飛ばす遅延の移動、必要な部分に使う Glaze の最適化された構造体の解析、実行時のフィールドのアクセスの代わりにコンパイル時に検査される構造体、という 3 つの良さを併せ持ちます。

索引つきビューと組み合わせると、配列の要素をランダムに効率よく逆シリアライズできます。

```cpp
struct Person {
   std::string name;
   Address address;
};

struct Container {
   std::vector<Person> people;
};

Container original{{{"Alice", {...}}, {"Bob", {...}}, ...}};
std::vector<std::byte> buffer;
glz::write_beve(original, buffer);

auto result = glz::lazy_beve(buffer);
if (result) {
    // O(1) のランダム アクセスのために索引を作る
    auto people = (*result)["people"].index();

    // 500 番目の人だけを逆シリアライズする
    Person person{};
    glz::read_beve(person, people[500]);
}
```

メンバー関数の書き方が好みなら `read_into()` が使えます。

```cpp
User user{};
(*result)["user"].read_into(user);  // glz::read_beve(user, view) と同じ
```

#### `raw_beve()` {#lazy-beve-raw}

どの遅延のビューでも生の BEVE のバイトの `std::string_view` を返します。バイナリのデータ自体が要るとき（転送、保存、別の解析）に使います。

```cpp
auto result = glz::lazy_beve(buffer);

// 値ごとの生の BEVE を得る
auto root_bytes = result->root().raw_beve();
auto user_bytes = (*result)["user"].raw_beve();
```

逆シリアライズには性能のために `glz::read_beve(value, view.raw_beve())` ではなく `glz::read_beve(value, view)` を使います。

### 遅延のビューを書く {#lazy-beve-write}

遅延のビューは BEVE へ書き戻せます。

```cpp
auto result = glz::lazy_beve(buffer);
auto address = (*result)["address"];

std::string output;
auto ec = glz::write_beve(address, output);
// output には、"address" のメンバーだけの BEVE の符号化が入る
```

書かれるバイトは `raw_beve()` が返すバイトと同じなので、ビューを書くのは再符号化ではなく、元の符号化のコピーです。データを持たないビューは BEVE の null（タグの 1 バイト `0`）を書きます。

### ベスト プラクティス {#lazy-beve-best}

遅延 JSON と同じ考え方で、公式がまとめているのは 8 つです。キーを文書の順にアクセスすること（いちばん大事な最適化で、順次のアクセスなら全体で O(n)）。文書の参照を保存して同じ文書のオブジェクトで進行中の走査の恩恵を受けること（`auto& doc = *result;`）。順序が分からないときは `for (auto& item : doc.root())` のようにイテレーターを使うこと。複数回のランダム アクセスには `.index()` を使うこと。BEVE のバッファを生かしておくこと（遅延のパーサーは元のバッファへのポインターを保存します）。コピーが要らないならゼロコピーの `get<std::string_view>()` を使うこと。大きな文書から 1〜5 個のフィールドにアクセスするときが、いちばん速くなること（完全な逆シリアライズは `glz::read_beve`）。構造体への逆シリアライズには `glz::read_beve(value, view)` を使うことです。

### すべての方式の比較 {#lazy-beve-compare}

| 項目 | `read_beve` | `lazy_beve` | `lazy_beve` + `.index()` |
| --- | --- | --- | --- |
| 解析の時間 | O(n) | O(1) | O(1) + 索引で O(n) |
| フィールドのアクセス | O(1) | O(k)* | 索引後 O(1) |
| 配列のランダム アクセス | O(1) | O(k)* | 索引後 O(1) |
| メモリ使用量 | 構造体のサイズ | 約 48 バイト | 約 48 + 8n バイト |
| 型の安全性 | コンパイル時 | 実行時 | 実行時 |
| 向いている場面 | 完全な逆シリアライズ | 少ないアクセス | 多いアクセス |

*k はフィールドに届くまでに読み飛ばすバイト数です。

関連する公式の文書は `binary.md`（BEVE 本体。このページの前半で解説）、`lazy-json.md`（上の節）、`reading.md`（このページでは読んでいません）です。

## よくあるミス {#mistakes}

??? failure "ヘッダーを足し忘れて、関数が見つからない"
    MessagePack（`glaze/msgpack.hpp`）、CBOR（`glaze/cbor.hpp`）、YAML（`glaze/yaml.hpp`）、JSONB（`glaze/jsonb.hpp`）、BSON（`glaze/bson.hpp`）、TOML（`glaze/toml.hpp`）、JMESPath（`glaze/json/jmespath.hpp`）、JSON Patch（`glaze/json/patch.hpp`）は公式の文書が個別の include を求めています。`glaze/glaze.hpp` だけでは `glz::write_msgpack` などが見つからないと言われます。対処はその形式の節に書いたヘッダーを足すことです。

??? failure "BEVE や CBOR の読み込みで、構造体の定義を変えたら古いデータが読めない"
    タグなしの BEVE（`structs_as_arrays`）は、キーを書かずにメンバーを宣言順に並べます。メンバーの追加や並べ替えをすると、古いデータはずれて読まれます。キーつきの既定の形式なら読み込み側の `error_on_unknown_keys` を調整して吸収できます。ワイヤーで互換を保ちたいならタグなしを避けます。

??? failure "時刻の型が、形式によってコンパイルできない"
    `system_clock::time_point` は BEVE、CSV、JSONB では使えずコンパイル時のエラーになります。`high_resolution_clock` も標準ライブラリによって別名の指す先が違うので、ある環境で通って別の環境で通らないことがあります。対処は時計の名前を明示する（`steady_clock` か `system_clock`）か既知のエポックからの `std::chrono::milliseconds` のような duration として保存することです（[形式ごとの対応](#chrono-format)）。

??? failure "バイナリを JSON に変換したら、制御文字で失敗する"
    BEVE・CBOR・BSON の文字列は、制御文字（0x00〜1F）を持てますが、JSON は持てません。`error_code::invalid_control_character` で失敗します。対処はデータが本当に制御文字を含むなら `escape_control_characters`、任意のバイト列なら `binary_as_base64`（EETF など）、現れたことを知りたいなら既定のままにしてエラーを調べることです（[BEVE の文字列のエスケープ](#beve-escape)）。

??? failure "遅延のパーサーで、キーの順序を逆にして遅くなる"
    `lazy_json` と `lazy_beve` はキーを文書の順にアクセスすると、全体で O(n) です。逆順だとアクセスのたびに巻き戻して走査し直すので、キーが 1000 個あれば約 1000 倍遅くなります（[遅延 JSON の順次のアクセス](#lazy-json-sequential)）。対処は文書の順にアクセスするか順序が分からないときはイテレーターを使うか、何度もランダムにアクセスするなら `.index()` で索引を作ることです。

??? failure "遅延のビューを持ったままバッファを破棄してしまう"
    遅延のパーサーも BSON の `std::string_view` への読み込みも BEVE のゼロコピーの span も、入力のバッファの中を指しています。バッファを先に破棄・再確保すると、ぶら下がり参照になり未定義動作です。対処はバッファをビューより長く生かすことまたはコピーが要るなら `std::string` に読むことです。

??? failure "Merge Patch で、値を null にしようとして、キーが消える"
    JSON Merge Patch では、`null` が「このキーを取り除く」という意味です。値を `null` に設定したいなら Merge Patch では書けません。対処は JSON Patch の `replace` や `add` を使うことです（[Merge Patch の制限](#merge-limits)）。

## ゲームでの使いどころ {#usage}

ここまで読んだ範囲から使いどころを考えると、次のようになります。ただし、この節の組み合わせは公式の文書に書かれたものではなく、このページの筆者の考えです。

セーブデータは小さく速く読み書きしたいので BEVE が向きます。構造体のメンバーが増えても読み込めるようキーつき（既定）で保存するのがよいでしょう。オンラインの対戦のメッセージは相手が自分のサーバーなら BEVE、ほかの言語で書かれたサーバーなら CBOR か MessagePack です。毎フレーム送る小さな更新は `beve_size` で先にサイズを求め確保済みのバッファに書くことで、確保を避けられます。プレイヤーが編集するキー配置や画質の設定は、TOML です。数値配列が大きい敵のパラメーターの一覧は、CSV でプランナーに渡せます。サーバーとクライアントの状態の同期は、変更の差分だけを送る JSON Merge Patch を考えられます。

## これだけ覚える {#summary}

- 形式を変えるのは関数の名前だけ。`write_json` を `write_beve`、`write_cbor`、`write_msgpack`、`write_bson`、`write_toml`、`write_yaml`、`write_csv` に変える。
- 小さく速くなら BEVE。ほかの言語と話すなら CBOR か MessagePack。人が編集するなら TOML か YAML。表は CSV。
- MongoDB は BSON、SQLite は JSONB、Erlang は EETF（JSON への変換のみ）。
- 形式ごとに include するヘッダーが違う。`glaze/glaze.hpp` に入っていないものがある。
- 大きなデータの一部だけなら `lazy_json` / `lazy_beve`。キーは文書の順にアクセスする。
- 変更だけを送るなら JSON Patch（細かい操作）か JSON Merge Patch（単純。null を設定できない）。
- 時刻の型は形式によって対応が違う。時計の名前を明示するか duration で持つ。
- 読み込みの入力が壊れていても落ちないが、中身の正しさは別（要素数の上限などを自分で調べる）。

## 関連ページ

- [Glaze](glaze.md)
- [Glaze：JSON の詳細](glaze-json.md)
- [Glaze：リフレクションとラッパー](glaze-reflection.md)
- [Glaze：RPC・HTTP・性能](glaze-network.md)
- [nlohmann/json](nlohmann-json.md)
- [cereal](cereal.md)
- [FlatBuffers](flatbuffers.md)

## 参考資料

Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>）の `docs/` にある、次のファイルを読んで書きました。保存したファイルはバージョン v9.1.0 の時点のものです。

- バイナリ形式: `binary.md`（BEVE）、`cbor.md`、`msgpack.md`、`bson.md`、`jsonb.md`
- テキスト形式: `csv.md`、`toml.md`、`yaml.md`
- Erlang: `EETF/erlang-external-term-format.md`
- テンプレート: `stencil-mustache.md`
- 遅延の解析: `lazy-json.md`、`lazy-beve.md`
- JSON の周辺: `json-patch.md`、`json-merge-patch.md`、`JMESPath.md`、`json-include.md`、`directory-io.md`、`max-float-precision.md`
- 時刻: `chrono.md`

各ファイルは全体を読んで書かれている項目をこのページに対応させました。

読んでいない文書（このページでは解説していません）です。`variant-handling.md`（variant のタグづけの表現。BEVE と JSONB の節が参照しています）、`options.md` と `wrappers.md`（`float_format`、`escape_control_characters` の細かい説明）、`partial-read.md`、`generic-json.md`、`reading.md`、`json-pointer-syntax.md`、`field-validation.md`、およびテストのコード（`tests/` 以下。EETF の単体テストも含む）です。また、BEVE の仕様そのもの（[beve-org/beve](https://github.com/beve-org/beve)）、CBOR の RFC 8949・8746、MessagePack・BSON・SQLite JSONB・TOML・YAML・JSON Patch・Merge Patch の仕様自体は、読んでいません。仕様の内容に触れた箇所は公式の Glaze の文書が書いている範囲だけです。

このページが公式の文書にない内容を補った所は、本文で「私が補った」「このページの筆者の考え」などと断っています。主なものは BEVE の圧縮整数の説明の 1 文、CBOR の半精度の例、MessagePack の 16 進の読み方、BSON の配列のサイズの見積もり形式の選び方の節、「ゲームでの使いどころ」の節です。

サンプルコードは公式の文書の例を日本語のコメントつきに書き直したもので、このサイトではコンパイルしていません。公式のテストから取ったコード（`expect`、`suite`、`"..."_test` を使うもの）は公式のテスト用ライブラリが前提です。また公式の例の中には `...` や `/* ... */` で省略されたものがありそのままでは動きません。
