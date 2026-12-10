---
title: Glaze：JSON の詳細
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze：JSON の詳細

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/glaze.hpp>`
</div>

[Glaze](glaze.md) の基本は `write_json` と `read_json` の 2 つで終わります。ところが実際のゲームのデータではすぐ困りごとが出てきます。人が編集する設定ファイルにコメントを書きたい。サーバーが送ってきた JSON にこちらの構造体に無いキーが混ざる。構造が決まっていない JSON をとりあえず木として読みたい。巨大なファイルの先頭の数項目だけを読みたい。パスで 1 か所だけを書き換えたい。

このページは Glaze の JSON まわりの機能を困りごとごとに説明します。公式ドキュメントの `json.md`・`options.md`・`generic-json.md`・`unknown-keys.md`・`skip-keys.md`・`field-validation.md`・`partial-read.md`・`partial-write.md`・`json-pointer-syntax.md`・`json-schema.md` などを読んで書いています。

!!! tip "ポイント"
    - 設定ファイルのコメントは `read_jsonc`、見た目は `prettify`、容量は `minify_json`。
    - 構造が決まらない JSON は `glz::generic`。ただし遅いので決まった部分だけでも構造体に寄せる。
    - 未知のキーは捨てる（`error_on_unknown_keys = false`）か取っておく（`unknown_read`）か選べる。
    - 先頭の数項目だけなら `partial_read`。書き出しも `write_json_partial` で一部だけにできる。
    - 実行時のパスで値を触るなら JSON ポインター（`glz::get`・`glz::set`）。
    - オプションはコンパイル時の定数。`glz::opts` を継承して足りない項目を足す。

!!! info "このページを読む前に"
    [Glaze](glaze.md)（導入・`write_json`・`read_json`・`glz::meta`）を先に読んでください。

## オプションの一覧 {#options}

読み書きの動作は**コンパイル時のオプション**で決まります。`glz::opts` に入っている項目（核になる項目）と自分の構造体に足して使う項目（継承できる項目）があります。名前から引く索引としてまとめます。各項目の意味はこの表のあとに文章で書きます。

| オプション | 既定 | 種類 |
| --- | --- | --- |
| `format` | `JSON` | 核 |
| `null_terminated` | `true` | 核 |
| `comments` | `false` | 核 |
| `error_on_unknown_keys` | `true` | 核 |
| `skip_null_members` | `true` | 核 |
| `prettify` | `false` | 核 |
| `minified` | `false` | 核 |
| `error_on_missing_keys` | `false` | 核 |
| `partial_read` | `false` | 核 |
| `validate_skipped` | `false` | 継承 |
| `validate_trailing_whitespace` | `false` | 継承 |
| `validate_utf8` | `true` | 継承 |
| `skip_default_members` | `false` | 継承 |
| `indentation_char` / `indentation_width` | 空白 / 3 | 継承 |
| `new_lines_in_arrays` | `true` | 継承 |
| `append_arrays` | `false` | 継承 |
| `shrink_to_fit` | `false` | 継承 |
| `quoted_num` | `false` | 継承 |
| `structs_as_arrays` | `false` | 継承 |
| `bools_as_numbers` | `false` | 継承 |
| `escape_control_characters` | `false` | 継承 |
| `float_format` | なし | 継承 |
| `linear_search` | `false` | 継承 |

### 継承できる項目の使い方

`glz::opts` に入っていない項目は `glz::opts` を継承した自分の構造体に足します。Glaze は C++20 のコンセプトで、項目があるかを調べます。足していない項目は既定値のままです。

```cpp
// 設定の例。足したい項目だけを書く
struct my_opts : glz::opts {
  bool validate_trailing_whitespace = true;  // 読み終えたあとの余白も検査する
  bool skip_default_members = true;          // 既定値のメンバーは書かない
};

constexpr my_opts opts{};
auto ec = glz::read<opts>(obj, buffer);

// 基底の項目（prettify）と、継承した項目を、同時に指定する
struct my_write_opts : glz::opts {
  bool escape_control_characters = true;
};
glz::write<my_write_opts{.prettify = true, .escape_control_characters = true}>(obj, buffer);
```

核の項目は `glz::opts` から継承すると、全部そろいます。継承しない構造体は使う形式が読む核の項目を全部持っていないとコンパイルに失敗することがあります。基本は継承します。

### 検査に関する項目

`error_on_unknown_keys` は JSON に構造体にないキーがあるとエラーにします。偽にすると静かに読み飛ばします。

`error_on_missing_keys` は構造体にあって JSON に無いキーをエラーにします。ただし、必須とされるのは `std::optional` やポインターのような「null になれない型」だけです。必須かどうかは `requires_key` で細かく決められます（[必須のキー](#required)）。

`validate_skipped` は読み飛ばした値も JSON として厳密に調べます。既定では読み飛ばす値は大きな構造の誤りだけを調べて、速く飛ばします。たとえば先頭にゼロがある数値（`007`）は、読み飛ばすときには見逃されます。実際に使う値はいつも厳密に調べます。

`validate_trailing_whitespace` は読み終えたあとの文字を調べます。Glaze は必要な値を読み終えると、そこで止まります。後ろに余計な文字があっても気づきません。「ファイル全体が JSON として正しいこと」を確かめたいときに有効にします。

`validate_utf8` は既定で真です。文字列が正しい UTF-8 でなければ `invalid_utf8` のエラーになります（[UTF-8](#utf8)）。

`error_on_missing_array_elements` は `std::tuple` などの固定長の配列が、足りない要素を許さないようにします。既定では足りない要素は既定値のままです。多すぎる要素はいつもエラーです。

`error_on_const_read` は `const` の値へ読み込もうとするとエラーにします。既定では `const` の値は黙って読み飛ばされます。

### 出力に関する項目

`skip_null_members` は `std::optional` やポインターが空のときキーごと書きません。偽にすると `null` を書きます。

`skip_default_members` は既定値のメンバーを書きません。文字列なら空、数値なら 0、真偽値なら偽、入れ物なら空が既定値の扱いです。保存するデータを小さくしたいときに便利です。

```cpp
struct my_opts : glz::opts { bool skip_default_members = true; };

struct Player {
  std::string name{};
  int score{};
  std::vector<std::string> achievements{};
  bool premium{};
};

Player p{.name = "Alice"};  // 残りは既定値
auto json = glz::write<my_opts{}>(p).value_or("error");
// {"name":"Alice"}
```

`prettify` は字下げと改行つきで書きます。`indentation_char` と `indentation_width` で字下げを変えます。既定は空白 3 つです。

```cpp
struct tab_opts : glz::opts {
  char indentation_char = '\t';   // タブで字下げする
  uint8_t indentation_width = 1;  // 1 段につきタブ 1 つ
};
glz::write<tab_opts{.prettify = true}>(obj, json);
```

`new_lines_in_arrays` を偽にすると整形したときも配列の要素を 1 行に並べます。数値が並ぶだけの配列はこちらのほうが短く見えます。

`escape_control_characters` は制御文字（`0x00` から `0x1F`）を `\u00XX` に直して書きます。既定ではそのまま書きます。これは性能と `\0` を含んだ文字列を C の API へ渡す事故を避けるためです。ただし、読み込みは制御文字がそのまま入った文字列を受け付けません。**書いたものを読み戻したいならこのオプションを有効にします。**

`float_format` は浮動小数点を `std::format` の書式で書きます。

```cpp
struct format_opts : glz::opts {
  static constexpr std::string_view float_format = "{:.2f}";  // 小数点以下 2 桁
};

std::vector<double> values{3.14159, 2.71828, 1.41421};
std::string json = glz::write<format_opts{}>(values).value_or("error");
// [3.14,2.72,1.41]
```

書式はコンパイル時に調べられます。誤った書式はコンパイルエラーになります。`float_max_write_precision` は浮動小数点の精度の上限を `float32`・`float64`・`float128` のどれかに制限します。メンバー 1 つずつの書式はラッパーの `glz::float_format`（[Glaze：リフレクションとラッパー](glaze-reflection.md#wrappers)）が受け持ちます。

### 型の扱いを変える項目

`quoted_num` は数値を文字列（`"123"`）として扱います。`string_as_number` は文字列を引用符なしの数値として扱います。`unquoted` は文字列を引用符なしで書きます。`raw_string` は文字列のエスケープ処理を省きます。`bools_as_numbers` は真偽値を `1` と `0` で書きます。`structs_as_arrays` は構造体をキーなしの配列（宣言順）で書きます。

`concatenate`（既定は真）は `std::pair` の配列を 1 つのオブジェクトにまとめます。`write_type_info`（既定は真）は variant の型の識別子を書きます。`write_function_pointers`（既定は偽）は `glz::meta` に並べた関数ポインターを型の名前として書きます。既定では関数ポインターは書かれません。意味のない値が出るのを避けるためです。

`append_arrays` は配列へ読み込むとき既存の中身を置き換えず後ろへ足します。`shrink_to_fit` は読み込んだ後で入れ物の余分な容量を返します。`shrink_to_fit()` は標準では「お願い」にすぎないので、実際に小さくなるかは保証されません。

`partial_read`・`linear_search`・`is_padded`・`assume_sufficient_buffer` は速さと大きさの項目です（[Glaze：RPC・HTTP・性能](glaze-network.md)）。

`max_string_length`・`max_array_size`・`max_map_size`・`allocate_raw_pointers` は安全のための項目です（同じページの[安全性](glaze-network.md#security)）。

## コメントつきの JSON（JSONC）

人が編集する設定ファイルにはコメントを書きたくなります。標準の JSON にはコメントがありません。Glaze は JSONC の形（`//` の 1 行と `/* */` の複数行）を読み込みでだけ受け付けます。

```cpp
std::string jsonc = R"({
  "name": "John", // プレイヤーの名前
  /* 年齢についての
     複数行のコメント */
  "age": 30
})";

Person person{};
auto ec = glz::read_jsonc(person, jsonc);
// glz::read<glz::opts{.comments = true}>(person, jsonc) と同じ
```

コメントの中身は検査されません。コメントは JSON の規格の一部ではなく、コメントのバイトはプログラムへ届かないためです。

コメントを含んだ文書の整形には専用の関数を使います。`glz::minify_json` と `glz::prettify_json` はコメントを見つけると、整形せずにエラーにします。

```cpp
std::string jsonc = R"({"name":"John", // プレイヤーの名前
"age":30})";

std::string minified = glz::minify_jsonc(jsonc);  // {"name":"John","age":30}
```

`minify_jsonc` はブロックコメントを残し、行コメントを削ります。行コメントは改行で終わります。改行を取ってしまうと後ろの内容がコメントに巻き込まれるからです。`prettify_jsonc` は両方を残し行コメントの後ろにある内容を新しい行へ送ります。

バッファへ書く版は `error_ctx` を返します。コメントや文字列が閉じていないなど壊れた入力は、これでわかります。

```cpp
std::string out{};
if (const auto ec = glz::minify_jsonc(jsonc, out)) {
  // たとえば ec == glz::error_code::expected_end_comment
}
```

文字列を返す版にはエラーを入れる場所がありません。失敗すると途中までの出力ではなく、**空の文字列**を返します。この関数は文書の構造を検査しません。たとえば `[1 2]` は `[12]` になります。構造まで確かめるなら `glz::validate_json` か `glz::validate_jsonc` を使います。この 2 つは `validate_skipped` と `validate_trailing_whitespace` の両方を有効にした検査で、通れば規格どおりの JSON です。

## 整形と圧縮

書き出しは既定で圧縮された形（空白なし）です。人が読む形にするには 2 つの方法があります。

```cpp
// 1. 書くときに整形する
auto ec = glz::write<glz::opts{.prettify = true}>(obj, buffer);

// 2. 既存の JSON の文字列を整形する
std::string pretty = glz::prettify_json(R"({"i":287,"d":3.14,"arr":[1,2,3]})");

// 逆に、空白を取る
std::string minified = glz::minify_json(pretty);
```

整形した結果は次のようになります。字下げは既定で空白 3 つです。

```json
{
   "i": 287,
   "d": 3.14,
   "arr": [
      1,
      2,
      3
   ]
}
```

入力が空白のない形だと分かっているなら `minified = true` で読むと空白を調べる処理がなくなり、少し速くなります。空白がある入力は失敗します。

```cpp
auto ec = glz::read<glz::opts{.minified = true}>(obj, buffer);
```

## 構造のない JSON（glz::generic） {#generic}

構造体を決めずに JSON をそのまま木として読みたいことがあります。外部のサービスが返す形が変わりやすいときエディターで読み込んだファイルの中身を見たいときなどです。そのための型が `glz::generic` です。動的にメモリを確保するため構造体に読むより遅くなります。以前の名前の `glz::json_t` も別名として残っています。

`glz::generic` は JSON のキーを**挿入した順に**保ちます。読んだ JSON を書き出すとキーの並びが元と同じになります。辞書順にしたいときは `glz::generic_sorted` を使います。

数値の保存のしかたが違う型が、6 つあります。

- `glz::generic`: 数値をすべて `double` で持ちます。一番速く JavaScript と同じ意味です。2 の 53 乗より大きな整数は精度を失います。
- `glz::generic_i64`: 整数は `int64_t`、小数は `double` です。符号つきの 64 ビットの ID や時刻に向きます。
- `glz::generic_u64`: 正の整数は `uint64_t`、負の整数は `int64_t`、小数は `double` です。データベースの ID など符号なしの 64 ビットの値に向きます。
- `glz::generic_sorted`・`glz::generic_sorted_i64`・`glz::generic_sorted_u64`: それぞれキーが辞書順になります。

基本の使い方です。

```cpp
glz::generic json{};
std::string buffer = R"([5,"Hello World",{"pi":3.14}])";
glz::read_json(json, buffer);

double a = json[0].get<double>();                     // 5.0。型が違うと例外が飛ぶ
std::string s = json[1].get<std::string>();           // "Hello World"
double pi = json[2]["pi"].get<double>();              // 3.14
int pi_int = json[2]["pi"].as<int>();                 // 3。as は型の変換をする
```

`get<T>()` は `std::get` のように型が合わなければ失敗します。`as<T>()` は変換を試みます。`double` を `int` にすると小数が切り捨てられます。型が合わないときは `glz::bad_generic_access`（`std::bad_variant_access` の派生）が投げられます。`at()` で存在しないキーを探すと例外が飛びます。

`generic` は波括弧で直接組み立てられます。

```cpp
glz::generic json = {
    {"pi", 3.141},
    {"happy", true},
    {"name", "Stephen"},
    {"nothing", nullptr},
    {"list", {1.0, 0.0, 2.0}},
    {"object", {{"currency", "USD"}, {"value", 42.99}}}};
std::string buffer{};
glz::write_json(json, buffer);
```

!!! warning "波括弧は要素が 1 つでも配列になる"
    `glz::generic{"bar"}` は `["bar"]`（要素 1 つの配列）になります。文字列の `"bar"` を作るなら `glz::generic("bar")` と丸括弧で書きます。これは `std::vector<int>{3}` が `[3]`、`std::vector<int>(3)` が `[0,0,0]` になるのと同じ理由です。コピーも注意が要ります。`glz::generic wrapped{other};` はコピーではなく `other` を 1 要素として持つ配列になります。

型の確認には `is_object()`・`is_array()`・`is_string()`・`is_number()`・`is_boolean()`・`is_null()` を使います。整数を持つ型には `is_int64()`・`is_double()`・`is_uint64()` と `as_number()` もあります。`empty()` は空のオブジェクト・配列・文字列、または `null` のとき真です。`size()` は要素の数または文字列の長さです。`dump()` は `write_json` と同じことをします。

### generic から構造体へ

読んだ `generic` をバッファの代わりに渡して、構造体へ読み込めます。

```cpp
auto json = glz::read_json<glz::generic>(R"({"foo":"bar"})");
auto obj = glz::read_json<std::map<std::string, std::string>>(json.value());
```

数値や入れ物（`std::vector` や `std::map` など）への読み込みは、いったん JSON の文字列に直さず直接たどる速い経路が使われます。ユーザー定義の構造体はリフレクションの情報が要るので、JSON を経由します。

`glz::get<T>(json, "/名前")` で JSON ポインターで部分を取り出せます。文字列や数値は参照を入れ物は複製を返します。`generic` は配列を `std::vector<glz::generic>` でオブジェクトを `glz::ordered_small_map<glz::generic>` で持っています。

### raw_json

`glz::raw_json` は JSON の断片を中身を解釈せずに文字列として持つ型です。読むときは値をそのまま取っておき書くときは、そのまま書き出します。あとで解釈したい部分をいったん保存するのに使います。

```cpp
std::vector<glz::raw_json> v{"0", "1", "2"};
std::string s;
glz::write_json(v, s);  // [0,1,2]（引用符が付かず、JSON の断片としてそのまま出る）
```

### コンパイルを速くするヘッダー

`glaze/json/generic.hpp` は読み書きの仕組みの全部を取り込むので、コンパイルが重くなります。`generic` を関数の引数やメンバーとして宣言するだけの多くの場所から読み込まれるヘッダーには、軽い `glaze/json/generic_fwd.hpp` を使います。型と基本的な操作（`get`・`operator[]`・`is_*` など）が入っています。`dump()` や `generic` を読む `read_json` は本体のヘッダーが必要です。実際に読み書きする `.cpp` だけで、`generic.hpp` を読み込みます。

### バイナリ形式との関係

`glz::generic` は JSON だけのものではありません。BEVE・CBOR・MessagePack・JSONB へそれぞれの形式にとって自然な値として書き出せます。読み戻すときは数値は保存できる一番広い型を選びます。ただし、CBOR のバイト列のように `generic` に対応するものがない値は、拒否されます。

## スタックだけで JSON を作る（glz::obj と glz::arr）

ログや API の応答のような一時的な JSON は、構造体を作るまでもありません。`glz::obj` と `glz::arr` はコンパイル時に型が決まるスタックだけで作られる JSON の組み立て用の型です。動的なメモリを使わず速く書き出せます。

```cpp
// オブジェクトは「キー, 値, キー, 値 …」の順に並べる
auto obj = glz::obj{"name", "Alice", "age", 30, "active", true};
std::string buffer{};
glz::write_json(obj, buffer);  // {"name":"Alice","age":30,"active":true}

// 入れ子、配列、変数の参照を混ぜられる
std::string name = "Charlie";
int score = 100;
auto nested = glz::obj{
    "user", glz::obj{"id", 123, "name", name},   // name は参照として持つ
    "scores", glz::arr{95, 87, 92},
    "score", score};                               // score も参照
```

`glz::obj` は変数を**参照**として持ちます。書き出すときの変数の値が出力に反映されます。作った時点の値を固定したいなら**コピー**の版の `glz::obj_copy`・`glz::arr_copy` を使います。

```cpp
int x = 5;
auto obj_ref = glz::obj{"x", x};        // 参照
auto obj_val = glz::obj_copy{"x", x};   // 値のコピー
x = 10;
// obj_ref は {"x":10}、obj_val は {"x":5}
```

!!! warning "参照のまま変数より長く生かさない"
    参照の版を元の変数より長く持つとぶら下がった参照になります。関数から返す JSON にはコピーの版を使います。これは参照の性質から導いた注意で、公式の説明にあったものではありません。

### オブジェクトの結合（glz::merge）

`glz::merge` は複数のオブジェクトを 1 つにまとめます。型が違っても構いません。同じキーがあれば**あとのほうの値が勝ちます**。

```cpp
glz::obj metadata{"version", "1.0", "author", "John"};
std::map<std::string, int> scores = {{"test1", 95}, {"test2", 87}};
auto merged = glz::merge{metadata, scores};
// {"version":"1.0","author":"John","test1":95,"test2":87}
```

`glz::merge` は `glz::meta` の中でも使えます。これは「部品を組み合わせて作った型をフラットな JSON にしたい」ときの道具です。読み込みと書き出しの両方で働きます。

```cpp
struct Species    { std::string name{}; int legs{}; };
struct Appearance { double weight{}; std::string color{}; };
struct BearRecord { Species species{}; Appearance appearance{}; };

template <>
struct glz::meta<BearRecord> {
  using T = BearRecord;
  static constexpr auto value = glz::merge{&T::species, &T::appearance};
};
// {"name":"Grizzly","legs":4,"weight":300.5,"color":"brown"}
// merge を使わなければ {"species":{...},"appearance":{...}} と入れ子になる
```

いくつでも部品を結合できます。部品が自分の `glz::meta` でキー名を決めているときは、そのキー名が使われます。この結合は反映の層で働くので、JSON だけでなく BEVE や YAML や CBOR でも同じに働きます。

### 非文字列のキーを持つマップ

`std::unordered_map<std::pair<int, int>, std::string>` のようにキーが文字列でないマップは、JSON のオブジェクトにできません。`glaze/json/flatten_map.hpp` の `glz::flatten_map` はこれを `[キーの要素…, 値, キーの要素…, 値]` と平らな配列にします。キーは `std::pair`・タプル・`glz::array`・`std::array` のような固定長のものに限られます。

```cpp
#include <glaze/json/flatten_map.hpp>

struct payload {
  std::unordered_map<std::pair<int, int>, std::string, pair_hash> map{};
};

template <>
struct glz::meta<payload> {
  using T = payload;
  static constexpr auto value = glz::object("map", glz::flatten_map<&T::map>);
};
// {"map":[1,2,"example",3,4,"another"]}（順序は、入れ物に依存する）
```

`pair_hash` のハッシュ関数は利用者が用意します（公式の例では、2 つの値のハッシュを XOR で合成していました）。

## UTF-8 と JSON の準拠 {#utf8}

Glaze は RFC 8259 に準拠していて、既定では次の 2 点だけが速さのために緩められています。`validate_skipped` と `validate_trailing_whitespace` です。前の節で説明したとおりです。

UTF-8 の検査は既定で有効です。JSON の規格が UTF-8 を求めているからです。読み込みの入力は他人のデータなので、不正な符号化を黙って受け入れると、プログラムの中へ広がってしまいます。

```cpp
std::vector<std::string> v{};
auto ec = glz::read_json(v, "[\"a\xFF\"]");  // ec == glz::error_code::invalid_utf8
```

拒否されるのは孤立した継続バイト、冗長な符号化、途中で切れた並びサロゲートの片方、U+10FFFF より大きな値です。エスケープの `\ud800` のように組になる下位のサロゲートがないものも拒否されます。

検査は Glaze が実体化する文字列すべてに働きます。マップのキー、構造体に合致しない未知のキー、読み飛ばす値、`glz::skip` や `glz::raw_json` を通る値も含まれます。**使わない項目に混ざった不正なバイトでも読み込みは失敗します。**これは以前のバージョンで通っていた入力が、通らなくなる変更です。例外は構造体のメンバー名と合致するキーです。合致する時点でプログラムの文字列と同じ中身だと分かっているからです。

検査は Lemire と Keiser の SIMD のアルゴリズムで、AVX-512BW・AVX2・SSSE3・NEON・WebAssembly SIMD128 に対応しています。ASCII だけの文字列は検査を省略できます。公式の計測では `twitter.json`（非 ASCII が 22%）で、構造体への読み込みが約 5% 遅くなりました。ASCII だけの文書は誤差の範囲です。

**書き出しは検査しません。**自分のデータは確かめない前提です。そのため、UTF-8 でないバイトの入った `std::string` は、書き出せるのに読み戻せなくなります。入力の符号化が前の段階で保証されているなら `validate_utf8 = false` で、検査を切れます。

```cpp
struct unchecked_opts : glz::opts { bool validate_utf8 = false; };
auto ec = glz::read<unchecked_opts{}>(v, "[\"a\xFF\"]");  // エラーなし。v[0] は生のバイト
```

## 未知のキーの扱い {#unknown-keys}

既定では構造体にないキーはエラーです。2 つの方針があります。

**捨てる**: `error_on_unknown_keys = false` で静かに読み飛ばします。サーバーが新しい項目を足しても、古いクライアントが読めるようになります。

**取っておく**: `glz::meta` に `unknown_read` と `unknown_write` を書くと未知のキーを自分の入れ物へ入れておき、書き出すときに戻せます。ツールが自分の知らない項目を壊さずに保存し直すときに役立ちます。

```cpp
struct my_struct {
  std::string hello;
  std::string zzz;
  std::map<glz::sv, glz::raw_json> extra;  // 未知のキーと、その生の値を入れる
};

template <>
struct glz::meta<my_struct> {
  using T = my_struct;
  static constexpr auto value = glz::object("hello", &T::hello, "zzz", &T::zzz);

  static constexpr auto unknown_write{&T::extra};  // 書き出しで、extra を末尾へ足す
  static constexpr auto unknown_read{&T::extra};   // 読み込みで、未知のキーを extra へ入れる
};

std::string buffer = R"({"hello":"Hello World!","lang":"en","zzz":"zzz"})";
my_struct s{};
glz::context ctx{};
glz::read<glz::opts{.error_on_unknown_keys = false}>(s, buffer, ctx);
s.hello = "Hi !";

std::string out{};
glz::write_json(s, out);
// {"hello":"Hi !","zzz":"zzz","lang":"en"}（lang が末尾に保たれる）
```

`unknown_write` は内部で `glz::merge` を使うので、未知のキーはオブジェクトの末尾に書かれます。メンバーへのポインターの代わりにメンバー関数へのポインターも指定できます。入れ物の値の型が決まっているときは `std::map<glz::sv, int>` のように具体的な型を使えます。そのとき、値の型が合わない未知のキーはエラーになります（具体的な動作は、公式の例で「キーの型が分かっていれば動く」と書かれている範囲です）。

## 読み飛ばし（skip） {#skip}

「このキーは存在を認めるが値は要らない」という場合に `glz::skip` を使います。

```cpp
struct S { int i{}; };

template <>
struct glz::meta<S> {
  static constexpr auto value = glz::object("key_to_skip", glz::skip{}, &S::i);
};

S s{};
glz::read_json(s, R"({"key_to_skip": [1,2,3], "i": 7})");  // [1,2,3] は捨てられ、s.i が 7 になる
```

`glz::hide` は JSON の出力から値を隠しつつ JSON ポインターと API からは触れるようにします。

```cpp
static constexpr auto value = glz::object(&T::i, &T::d, "hello", glz::hide{&T::hello});
// {"i":287,"d":3.14}（hello は出ない）
```

### コンパイル時に決める skip

メンバーごとにではなくキー名の規則で除外したいときは、`glz::meta` に `skip` という関数を書きます。**読み込みと書き出しで別の判断**もできます。

```cpp
struct versioned_data_t {
  std::string name{};
  int version{};
  std::string computed_field{};     // 書くだけ。読まない
  std::string input_only_field{};   // 読むだけ。書かない
};

template <>
struct glz::meta<versioned_data_t> {
  static constexpr bool skip(const std::string_view key, const meta_context& ctx) {
    // 読み込みのとき（parse）は、computed_field を読み飛ばす
    if (key == "computed_field" && ctx.op == glz::operation::parse) return true;
    // 書き出しのとき（serialize）は、input_only_field を書かない
    if (key == "input_only_field" && ctx.op == glz::operation::serialize) return true;
    return false;
  }
};
```

`skip` が真を返すキーはリーダーもライターも**インスタンス化されません**。そのため、その方向では扱えない型のメンバー（たとえば、ストリーム読み込みで拒否される `std::string_view`）も除外すれば、コンパイルが通ります。この関数が使われる形式は JSON・YAML・TOML・BEVE・CBOR・MessagePack・BSON・JSONB です。キーのない並び方（`structs_as_arrays`）では飛ばされません。

値によって除外する `skip_if` もあります。公式の文書の最初の部分だけを読んだので、書き方は解説していません。

## 必須のキー {#required}

`error_on_missing_keys = true` で読むと JSON に無いキーがあると、`missing_key` のエラーになります。必須かどうかは型で決まります。`int` や `std::string` のようなものは必須、`std::optional`・`std::unique_ptr`・`std::shared_ptr`・`T*` のような null になれる型は任意です。

型のとおりでは困るとき `glz::meta` に `requires_key` を書いて、キーごとに決められます。

```cpp
struct api_request {
  std::string endpoint;
  std::string api_key;
  int timeout;            // 型は int だが、任意にしたい
  std::string _internal;  // 内部用。要求しない
};

template <>
struct glz::meta<api_request> {
  // key はキー名。is_nullable は、その型が null になれるか
  static constexpr bool requires_key(std::string_view key, bool is_nullable) {
    if (key == "timeout") return false;           // timeout は任意
    if (key.starts_with("_")) return false;       // 下線で始まるキーは要求しない
    return !is_nullable;                          // 既定の規則
  }
};

auto ec = glz::read<glz::opts{.error_on_missing_keys = true}>(req, R"({"endpoint":"/users","api_key":"secret"})");
// 成功。timeout は既定値（0）のまま
```

`requires_key` が決めるのは**どのキーが必須か**だけです。「メールか電話のどちらか 1 つは必須」のような複数のキーにまたがる条件は、書けません。そういう条件は読み込んだ後に自分のコードで確かめます。`skip_null_members = false` も一緒に使うと null になれるメンバーも必須に数えられます。

## 部分的に読む・書く

### 先頭の項目だけ読む（partial_read）

大きな JSON でも先頭の見出しの部分だけが要るときがあります（メッセージの種類を見てから、残りの読み方を決めるなど）。`partial_read` は構造体に存在する項目を読んだ時点で、残りを読まずに止まります。

```cpp
struct Header { std::string id{}; std::string type{}; };

std::string buf = R"({"id":"51e2affb","type":"message_type","unknown key":"value"})";
Header h{};
auto ec = glz::read<glz::opts{.partial_read = true}>(h, buf);
// h.id と h.type が入る。"unknown key" 以降は読まない
```

配列では先頭から渡した入れ物の大きさ分だけを読みます。`std::vector<int> v(2)` へ `[1,2,3,4,5]` を読むと先頭の 2 つだけが入ります。`std::map` ではあらかじめ入れておいたキーだけが読まれます。

いくつか注意があります。

- 読み終えた時点で止まるので、**後ろが壊れていても気づきません**。
- 項目が構造体の宣言と違う順に並んでいて、構造体にないキーを先に読むと `error_on_unknown_keys` が真のままでは、`unknown_key` のエラーになります。そのとき、その先の項目は読まれません。
- 構造体の項目が JSON に無くても、`missing_key` のエラーにはなりません。
- 入れ子の構造体は内側を読み終えた時点で、全体が止まります。外側のあとの項目は読まれません。公式のテストでは `method`・`header`・`number` の順で並ぶ構造体で、`header` を読んだ後の `number` は読まれていませんでした。

より柔軟な部分読みには JMESPath（クエリで取り出す機能）や遅延読み込みの `glz::lazy_json` もあります。

### 一部だけ書く（partial write）

書き出しにも一部だけにする方法が 3 つあります。

**コンパイル時**は JSON ポインターをテンプレートの引数に渡します。実行時の負荷はありません。入れ子のパスも書けます。

```cpp
static constexpr auto partial = glz::json_ptrs("/name", "/animals/tiger");
zoo_t obj{};
std::string s{};
const auto ec = glz::write_json<partial>(obj, s);
// {"animals":{"tiger":"Tiger"},"name":"My Awesome Zoo"}
```

**実行時の白名簿**は `glz::write_json_partial` に書きたいキーの並びを渡します。出力の順番は渡した並びの順です。

```cpp
my_struct obj{};
std::string buffer;
std::vector<std::string> keys = {"name", "x"};
auto ec = glz::write_json_partial(obj, keys, buffer);  // {"name":"example","x":10}
```

構造体に無いキーを渡すと `unknown_key` のエラーです。空の並びを渡すと `{}` になります。同じキーを 2 度渡すと 2 度書かれます。`prettify` などのオプションもテンプレート引数で渡せます。返す形はバッファへ書く版、生のポインターへ書く版、文字列を返す版の 3 つです。`glz::meta` の無いただの構造体にも使えます。

**実行時の黒名簿**は `glz::write_json_exclude` に除きたいキーを渡します。出力の順番は構造体の宣言順です。パスワードなど外へ出したくない項目を省くのに使います。

```cpp
std::vector<std::string> exclude = {"password"};
auto ec = glz::write_json_exclude(obj, exclude, buffer);
// {"x":10,"name":"example","value":3.14,"active":true}
```

## JSON ポインター {#pointer}

JSON ポインターは `/animals/tiger` のような文字列で、JSON の中の位置を指す書き方です。Glaze はこれを C++ のオブジェクトの位置へ当てはめられます。型を知らないまま入れ子の値をパスで読み書きするのに役立ちます。エディターのプロパティ画面やスクリプトからの設定の変更などです。

```cpp
my_struct s{};
auto d = glz::get<double>(s, "/d");   // d.value() は s.d への std::reference_wrapper
glz::set(s, "/d", 42.0);              // s.d が 42.0 になる

auto tuple = std::make_tuple(3, 2.7, std::string("curry"));
glz::set(tuple, "/0", 5);             // タプルも、添字で指せる
```

JSON の文字列に対する操作もいくつかあります。

- `glz::read_as_json(thing, "/vec3", "[7.6, 1292.1, 0.333]")`: ポインターの位置へ JSON の文字列を読み込みます。
- `glz::get_as_json<double, "/obj/x">(s)`: JSON の文字列から、位置の値を指定した型で取り出します。目的の値まで読むと止まるので、**それより後ろは検査されません**。
- `glz::get_sv_json<"/obj/x">(s)`: 位置の値の生の文字列（`std::string_view`）を取り出します。値を作るより速いので読み方を選ぶ前の確認に向きます。
- `glz::write_at<"/action">(R"("GO!")", buffer)`: 文字列の JSON の位置の値を生のテキストで置き換えます。実行時のパス（`std::string`）を先頭の引数として渡す版もあります。
- `glz::get_view_json("/data/x", buffer)`: 位置の値のバイト列を `std::span` で返します。パスが無ければ `key_not_found` のエラーが返ります。

キーに `/` や `~` が入るときは RFC 6901 のエスケープを使います。`~0` が `~`、`~1` が `/` です。

## JSON スキーマ

`glz::write_json_schema<my_struct>()` は型の定義から JSON Schema を自動で作ります。VS Code などのエディターが、スキーマに従って設定ファイルの補完や検査をしてくれます。人が編集する設定ファイルに便利です。

```cpp
auto schema = glz::write_json_schema<my_struct>().value();  // JSON Schema の文字列
```

項目の説明や最小値などを加えるには `glz::json_schema<T>` を特殊化します。構造体の内側に `glaze_json_schema` を置いても、同じです。

```cpp
struct meta_schema_t {
  int x{};
  std::string file_name{};
  bool is_valid{};
};

template <>
struct glz::json_schema<meta_schema_t> {
  schema x{.description = "x is a special integer", .minimum = 1};
  schema file_name{.description = "provide a file name to load"};
  schema is_valid{.description = "for validation"};
};
```

必須のキー（`"required"`）は `error_on_missing_keys` を使ってスキーマを作ると、必須のものだけが並びます。スキーマに並ぶキーは同じオプションで読んだときに必須になるキーと一致します。`requires_key` を書くとスキーマと読み込みの両方に反映されます。

```cpp
auto schema = glz::write_json_schema<user_config, glz::opts{.error_on_missing_keys = true}>();
```

## NDJSON

1 行に 1 つの JSON を並べる形（JSON Lines、NDJSON）を配列のような型（`std::vector`・`std::tuple`）で、読み書きできます。ログや大量のレコードに向きます。

```cpp
std::vector<std::string> x = {"Hello", "World", "Ice", "Cream"};
std::string s = glz::write_ndjson(x).value_or("error");
auto ec = glz::read_ndjson(x, s);
```

巨大なファイルを少しずつ読むにはストリームを使います（[Glaze：RPC・HTTP・性能](glaze-network.md#streaming)）。

## 真偽値のフラグ、引用符つきの数値

真偽値のメンバーを文字列の配列にまとめる書き方があります。真のものだけが並びます。

```cpp
struct flags_t { bool x{true}; bool y{}; bool z{true}; };

template <>
struct glz::meta<flags_t> {
  using T = flags_t;
  static constexpr auto value = glz::flags("x", &T::x, "y", &T::y, "z", &T::z);
};
// ["x","z"]
```

BEVE へ書くときは 1 つの真偽値が 1 ビット（バイトの境界に合わせて）になります。

数値を引用符で囲んだ JSON（`"3.14"`）を直接数値へ読みたいときは、`glz::quoted_num` を使います。入れ子の配列にも効きます。

```cpp
struct A { double x; std::vector<uint32_t> y; };

template <>
struct glz::meta<A> {
  static constexpr auto value = glz::object("x", glz::quoted_num<&A::x>, "y", glz::quoted_num<&A::y>);
};
// 読める入力: {"x":"3.14","y":["1","2","3"]}
```

## ゲームでの使いどころ

**設定ファイルとデータ駆動**: 人が編集するファイルには、`read_jsonc`（コメントつき）を使います。構造の間違いは `error_on_unknown_keys` が教えてくれます。VS Code で補完させたいなら `write_json_schema` で作ったスキーマを設定ファイルと並べて置きます。

**保存データの前方互換**: 新しいゲームが、項目を足します。古いデータは項目が足りないだけで読めます（読み込みは、書かれていない項目を変えません）。古いゲームが新しいデータを読むなら `error_on_unknown_keys = false` か `unknown_read` で受けます。

**エディターのプロパティ画面**: JSON ポインターで、実行時のパスから値を読み書きします。入力の型の変換は `glz::set` が受け持ちます。

**サーバーの応答の確認**: 先頭の `type` のような項目で、残りの読み方を決めるなら `partial_read` か `get_as_json` で、先頭だけを読みます。

## よくあるミス

??? failure "コメントつきの JSON が読めない"
    **原因**: `read_json` はコメントを受け付けない。
    **対処**: `glz::read_jsonc` を使うか `comments = true` で読む。`minify_json` に渡したコメントも拒否される。`minify_jsonc` を使う。

??? failure "書いた JSON を読み戻せない"
    **原因**: 文字列に制御文字（`\n` 以外にも `0x00` から `0x1F`）が、そのまま入っている。書き出しは既定でエスケープしない。読み込みはそのまま入った制御文字を拒否する。または、UTF-8 でないバイトが入っている。
    **対処**: `escape_control_characters = true` で書く。符号化は UTF-8 にそろえる。

??? failure "partial_read のあとの項目が、空のまま"
    **原因**: `partial_read` は読み終えた時点で止まる。とくに、入れ子の構造体の内側を読み終えると、外側の項目は読まれない。
    **対処**: 全体が必要なら `partial_read` を使わない。

??? failure "generic{\"bar\"} が配列になる"
    **原因**: 波括弧の初期化は、要素が 1 つでも配列の初期化子リストを優先する。
    **対処**: 丸括弧（`glz::generic("bar")`）か代入で作る。

??? failure "get が例外を投げる"
    **原因**: `glz::generic::get<T>()` は型が違うと投げる。
    **対処**: 先に `is_number()` などで確かめるか変換を許す `as<T>()` を使う。

## これだけ覚える

- コメントつきなら `read_jsonc`、人が読む形は `prettify`。
- 未知のキーは `error_on_unknown_keys = false` で捨てるか `unknown_read` で取っておく。
- 必須の項目は `error_on_missing_keys` と `requires_key`。
- 構造のない JSON は `glz::generic`。数値の精度は型の種類で選ぶ。
- 一部だけ読むなら `partial_read`、一部だけ書くなら `write_json_partial`。
- 実行時のパスは JSON ポインター（`glz::get`・`glz::set`）。

## 関連ページ

- [Glaze](glaze.md)
- [Glaze：リフレクションとラッパー](glaze-reflection.md)
- [Glaze：ほかの形式](glaze-formats.md)
- [Glaze：RPC・HTTP・性能](glaze-network.md)
- [nlohmann/json](nlohmann-json.md)

## 参考資料

Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>、v9.1.0 の時点）の次の文書を読んで書きました。

- `docs/json.md`、`docs/options.md`、`docs/generic-json.md`
- `docs/unknown-keys.md`、`docs/skip-keys.md`（先頭の約 5500 文字。`skip_if` の部分は読んでいません）
- `docs/field-validation.md`、`docs/partial-read.md`、`docs/partial-write.md`
- `docs/json-pointer-syntax.md`（先頭の約 5500 文字）、`docs/json-schema.md`
- `README.md` の NDJSON・フラグ・`quoted_num`・`hide` の節

読んでいない文書（このページでは解説していません）: `docs/JMESPath.md`、`docs/lazy-json.md`、`docs/json-patch.md`、`docs/json-merge-patch.md`、`docs/json-include.md`、`docs/rename-keys.md`、`docs/ordered-maps.md`、`docs/chrono.md`、`docs/max-float-precision.md`、`docs/json-pointer-syntax.md` の後半、`docs/volatile-support.md`、`docs/ranges.md`。サンプルコードは公式の例を参考に書いたもので、**このサイトではコンパイルしていません**。
