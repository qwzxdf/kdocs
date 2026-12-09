---
title: simdjson 詳細（検索・検証・数値・NDJSON・書き出し・DOM）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# simdjson 詳細（検索・検証・数値・NDJSON・書き出し・DOM）

<div class="page-badges" markdown>
<span class="ver ver-11">C++11〜</span>
`#include <simdjson.h>`
</div>

simdjson の On-Demand API は、最初の数行を覚えれば動きます。ところが、実際のデータに使い始めるとすぐ次の疑問が出てきます。ネストの深い値をパスで直接取れないか。数値が整数か小数かを読む前に知りたい。壊れたファイルのどの位置でエラーになったのか。100 万行のログ（1 行 1 JSON）をメモリに全部載せずに読みたい。そもそも書き出しもできないのか。

このページは simdjson 公式の `doc/basics.md`・`doc/dom.md`・`doc/builder.md`・`doc/performance.md` を読んで、本編のページ（[simdjson](simdjson.md)）に無い項目をまとめたものです。コードは公式ドキュメントのサンプルを参考に書いたもので、このサイトではコンパイルして確かめていません。C++20 や C++26 が前提の機能は、そう書いてあります。公式ドキュメントのうち C++26 の静的リフレクションと実験的なアノテーションの細部は、新しく変わりやすいため概要だけにとどめています。

!!! tip "ポイント"
    値は 1 度しか読めず前から順に読むのが基本です。位置が必要なら `current_location()`、全体の検証は `validate()`、巨大な 1 行 1 JSON は `iterate_many`、書き出しは `string_builder` を使います。エラーは「続けられるもの」と「致命的なもの」に分かれます。

!!! info "このページを読む前に"
    [simdjson](simdjson.md)（On-Demand の 5 つのルール・padding・エラー処理の基本）を先に読んでください。

## 読み込みの入口と余白（padding）

On-Demand は入力の後ろに `SIMDJSON_PADDING` バイト（64）の余白を要求します。SIMD 命令が入力の末尾を越えて読むことがあるためです。余白を用意する方法は公式ドキュメントによると、次のとおりです。

`padded_string::load("file.json")` はファイルを読んで余白つきの文字列にします。`"...json..."_padded` は文字列リテラルから作ります。`std::string` を渡すとライブラリが余白を確保できる場合があります。`simdjson::pad(std::string&)` を呼ぶと先に余白を足して、サニタイザーの警告を避けられます。自分で確保したバッファが `長さ + SIMDJSON_PADDING` バイトあるなら `iterate(ptr, len, capacity)` か `padded_string_view` で渡せます。

C++17 以降なら `simdjson::padded_input` が使えます。余白が足りるときはコピーせず足りないときだけコピーします。ただし、ページの大きさが 4096 バイト以上であることが前提で、サニタイザーや valgrind が無害な読み込みを報告することがあります。ファイルは `simdjson::padded_memory_map` でメモリマップして読めます。POSIX では常に使え Windows では `SIMDJSON_ENABLE_MEMORY_FILE_MAPPING_ON_WINDOWS` を定義して明示的に有効にします（Windows 10 の 1803 以降と `onecore.lib` が必要）。

どうしても余白をつけられない入力は DOM API の `parse_unpadded` を使います。少し遅くなります。入力は UTF-8 であることが必要です。

### string_view の寿命

文字列は `std::string_view` で返ります。指す先は入力のバッファかパーサーが持つ内部のバッファです。パーサーが次のドキュメントを読むか破棄されると無効になります。長く持つ文字列は `std::string` に入れます。なお、`std::string` に直接書き込む形（`get_string(std::string&)`）もありこれは `std::optional<std::string>` にも使えます。書き込まれた文字列はパーサーと切り離されています。

C++20 では `std::u8string_view` と `std::u8string` も使えます（`get_u8string()` など）。寿命の規則は `string_view` と同じで `std::cout` に直接は出せません。

## 値を取り出す関数の詳細

数値の取り出しは型ごとに関数が分かれています。`get_double()`・`get_float()`・`get_uint64()`・`get_int64()`・`get_uint32()` から `get_int8()` まで `get_bool()`、`get_string()`、`get_object()`、`get_array()` です。型が違うと `INCORRECT_TYPE`、整数が範囲を超えると `NUMBER_OUT_OF_RANGE`、浮動小数点が大きすぎると `NUMBER_ERROR` が返ります。

`get_float()` は `double` を経由せず直接 `float` に丸めます。二重の丸めによる誤差を避けるためです。`get_string(true)` は対になっていないサロゲートを置換文字に置き換えます。`get_wobbly_string()` は同じ入力を WTF-8 で返します。RFC 8259 の規則どおり `+1` のような先頭に `+` の付いた数値は、エラーです。

`type()` は先頭の文字から型を推測するだけで、値の検証はしません。返る `json_type` は `array`・`object`・`number`・`string`・`boolean`・`null` と `unknown` です。4.0 以降は厳格モードの `NaN` のような不正なトークンに `unknown` を返します。

### 配列とオブジェクトの走査

配列は `for (auto v : array)`、オブジェクトは `for (auto field : object)` で走査します。1 つの段階でイテレーターを間接参照できるのは 1 回です。オブジェクトのフィールドでは `field.unescaped_key()` がエスケープを解いたキーを返し（`true` を渡すと不正な並びを置換文字にする）、`field.escaped_key()` は解かずに生のキーを返します。**後者の方が速い**のでキーを比べるだけなら `escaped_key()` や `field.key()` が返す `raw_json_string`（比較専用）を使います。`unescaped_key().get(std::string)` はフィールドごとに文字列を確保するので、重くなります。

### フィールドを探す

`object["foo"]` はキーで探します。順序を気にしなくてよくキーが無いと `NO_SUCH_FIELD` が返ります。キーは生のテキストで比べるので、エスケープされた書き方（`foo`）は一致しません。同じオブジェクトを繰り返し探すたびに走査し直すので、複数のキーが要るなら 1 回の走査の中でキーごとに分岐するのが速くなります。

`find_field("foo")` は現在の位置から前方だけを探します。そのキーがすでに読み過ぎた位置にあると見つかりません。探して無かったときに元に戻したいなら `get_current_position()` で位置を覚えておき `revert_position()` で戻します。`rewind()` や新しい `iterate()` のあとで覚えた位置を使うと未定義動作です。`default_if_missing(値)` は `NO_SUCH_FIELD` のときだけ代わりの値を返します。他のエラーはそのまま報告されます。

```cpp
// 書き方の形だけを示す。公式ドキュメントでは default_if_missing の正確な書式を
// 確かめられていないので、実際の宣言はヘッダーを見ること（コンパイルしていない）
int64_t hp = 0;
// "hp" が無いときだけ 100 にする。型が違うなどの他のエラーはそのまま返る
auto error = obj["hp"].get_int64().default_if_missing(100).get(hp);
```

`array[1]` のような添字アクセスは 1 回だけなら使えます。ただし、ランダムアクセスではなく前から数えます。`count_elements()` と `count_fields()` は全体を走査して数えるので、ドキュメントを 2 回走査することがあります。最後の手段として使います。

### 木をたどる処理

ドキュメントを再帰的にたどる関数は `json_type` の `switch` で型ごとに分けて書きます。たどっている間、`document` はスコープ内に置いておきます。値を JSON のテキストに戻したいときは、`to_json_string(element)` が使えます。メモリ確保はありませんがその要素を使い切ります。`doc["a"]["b"].get(x)` のような連鎖は短く書けますが、どこで失敗したか分かりにくくなります。

## パスで値を取る（JSON Pointer と JSONPath）

`doc.at_pointer("/0/tire_pressure/1")` は RFC 6901 の JSON Pointer で値を取ります。DOM と On-Demand のどちらにもあります。配列の添字は 0 から数えキーの `/` は `~1`、`~` は `~0` と書きます。空のポインターはドキュメント全体です。キーはバイト単位で一致させるので、`é` と `é` は一致しません。

On-Demand の `at_pointer` は呼ぶたびに `rewind()` し、前に取った値・オブジェクト・配列をすべて無効にします。結果は次の呼び出しの前に使い切ります。また、スカラーのドキュメントに空のポインターを使うと `SCALAR_DOCUMENT_AS_VALUE` が返るので、先に `scalar()` で確かめます。

`at_path("$.c.foo.a[1]")` は JSONPath（RFC 9535）の一部を使えます。`.key`・`['key']`・`[添字]` と先頭の `$` に対応します。内部で JSON Pointer に変換して `at_pointer` を呼ぶので、巻き戻しの性質は同じです。書式が正しくないと `INVALID_JSON_POINTER`、キーが無いと `NO_SUCH_FIELD` です。

On-Demand にはワイルドカード対応の `for_each_at_path_with_wildcard("$.address.*", コールバック)` もあります。`*`・配列の添字・`$.matrix.0.1` のようなドット形式の添字に対応し、一致した値ごとにコールバック（`ondemand::value` を受け取る）を呼びます。一致が 0 件でも `SUCCESS` です。ドキュメント自体の誤り（`TAPE_ERROR`・`DEPTH_ERROR`）と解釈できないパスの `INVALID_JSON_POINTER` は、返されます。

## 数値の細かい扱い

JSON の数値が整数か小数かを読む前に知りたいことがあります。`value.is_integer()` と `value.is_negative()` で調べられます。`is_integer()` は数値のテキストを走査するので、繰り返し呼ぶのは避けます。`1e1` は浮動小数点として扱われます。もっと詳しくは `value.get_number()` が `ondemand::number` を返し、`get_number_type()` が `signed_integer`・`unsigned_integer`・`floating_point_number`・`big_integer` のどれかを教えてくれます。この型を確かめてから対応する `get_int64()`・`get_uint64()`・`get_double()` を呼びます。型の合わない関数を呼ぶのは安全ではありません。

64 ビットに収まらない整数（`big_integer`）は、`get_number()` が `BIGINT_ERROR` を返します。`raw_json_token()` で元の文字列を取り出して、自分で扱うか `get_double()` で近似します。`-0` は既定では整数の 0 になります。`SIMDJSON_MINUS_ZERO_AS_FLOAT=1` でビルドすると `-0.0` になります。

文字列の中に数値が入っている（`"1.5"`）データには、`get_double_in_string()`・`get_float_in_string()`・`get_int64_in_string()`・`get_uint64_in_string()` を使います。JSON の数値として正しい文字列だけを受け付け空白・`nan`・`1e`・`infinity` はエラーです。

標準の JSON に無い `Infinity` と `NaN` は、既定で拒否されます。`SIMDJSON_ENABLE_NAN_INF` を有効にすると大文字小文字を区別せずに `Infinity`・`-Infinity`・`Inf`・`-Inf`・`NaN` を読めます。末尾のカンマ（`[1,2,]`）は `SIMDJSON_ALLOW_TRAILING_COMMAS=1` で許可できます。`iterate()` と `iterate_many()` に効き DOM は厳格なままです。許されるのは値の後ろのカンマだけで、`[,]` や `[1,,]` はエラーのままです。

## 生の文字列と生の JSON

`value.raw_json_token()` は元のテキストを文字列なら引用符まで含めて、メモリ確保なしで返します。どの値にも使えるので大きな整数を自分で解析したいときや `NaN` を別の扱いにしたいときに便利です。`obj.raw_json()` と `arr.raw_json()` はオブジェクトや配列全体の元のテキストを返しますが、その対象は使い切られます。続けて読むなら `reset()` を呼びます。返る `string_view` は元のバイト列が残っている間は有効です。

## エラー処理を詳しく

simdjson は例外が既定で有効です。失敗すると `simdjson_error` が投げられ `e.error()` で `error_code` が分かります。例外を使わないなら `SIMDJSON_EXCEPTIONS=OFF` でビルドします。このとき、失敗しうる関数は `simdjson_result<T>` を返すので、`.get(値)` で取り出し戻り値の `error_code` を調べます。`SUCCESS` は偽として扱われます。エラーを確かめる前に結果を使うと未定義動作です。エラーコードの値は版で変わるので、数字そのものに頼らないでください。

エラーには**続けられるもの**と**致命的なもの**があります。`INCORRECT_TYPE` や `NO_SUCH_FIELD` はそのまま読み続けられます。`INCOMPLETE_ARRAY_OR_OBJECT` と `TAPE_ERROR` は致命的で以降 `doc.is_alive()` が偽になりそのドキュメントは使えません。`is_fatal(error)` で判別できます。

### エラーの位置

`doc.current_location()` は現在の位置の `const char*` を返します（`simdjson_result` で包まれています）。致命的なエラーのあとでも使えます。入力の先頭の `json.data()` を引くとバイト位置になります。ドキュメントの終わりでは `OUT_OF_BOUNDS` です。ただし、`iterate()` 自体が返すエラー（`EMPTY`・`UTF8_ERROR`・`UNESCAPED_CHARS`・`UNCLOSED_STRING`）には位置がありません。

```cpp
// エラーの位置をバイトの位置で出す（公式ドキュメントに沿った書き方。コンパイルしていない）
const char* where = nullptr;
if (doc.current_location().get(where) == simdjson::SUCCESS) {
  std::println("error near byte {}", where - json.data());
}
```

### 末尾のデータ

`doc.at_end()` は読み残しがあると偽です。`parse` と違って On-Demand は読む必要のある所まで読んだら終わりにします。値のあとに余計な文字があっても、そのままでは気づきません。「余計なデータは許さない」ときは `at_end()` で確かめます。

### rewind と reset

`doc.rewind()` は再走査せずにドキュメントの先頭に戻ります。それまでに取った値・オブジェクト・配列・エスケープ解除ずみの文字列は、すべて無効になります。オブジェクトや配列の `reset()` はそのコンテナーだけを最初に戻します。反復の最中には呼べません。On-Demand は数値を最初に解析しないので、2 回読むと重くなります。1 回目で構造だけを調べるような使い方に向いています。

## 検証・訪問・縮小

### validate（全体を検証する）

On-Demand はアクセスした値しか検証しません。ドキュメント全体が正しいか知りたいときは、`doc.validate()` を呼びます。構造・文字列（エスケープを含む）・数値・リテラル・末尾の余計なデータを検査し、最初のエラー（`TAPE_ERROR`・`STRING_ERROR`・`NUMBER_ERROR`・`TRAILING_CONTENT`・`DEPTH_ERROR`）を返します。前後で巻き戻されるので続けて読めます。64 ビットを超える整数は通ります（DOM は `BIGINT_ERROR` を返す点が違います）。

### visit（全部を順に訪れる）

`doc.visit(訪問者)` はすべての値を順に訪れます。訪問者は `on_object_start`・`on_key`・`on_string`・`on_int64(値, 生の文字列)`・`on_uint64`・`on_double`・`on_bool`・`on_null` などの関数を持ちすべて `error_code` を返します。`SUCCESS` 以外を返すとそこで止まります。入れ子の 1 つの値だけを訪れたいなら `value.visit(訪問者)` です。その値はまだ読んでいないものに限られます。

### minify と validate_utf8

`simdjson::minify(入力, 長さ, 出力, 新しい長さ)` は JSON を解析せず空白を削って縮めます。検証はしないので閉じられていない文字列しか検出しません。再整形する方法よりずっと速くなります。出力バッファは入力と同じ長さ以上にします。`simdjson::validate_utf8(文字列, 長さ)` は任意の文字列が UTF-8 として正しいか返します。余白は不要でメモリ確保も例外もありません。

## 1 行 1 JSON のログを読む（iterate_many）

ログのように 1 行に 1 つの JSON を書いたファイル（NDJSON、JSON Lines）や複数のドキュメントを連ねたデータは、`parser.iterate_many(json, バッチサイズ)` で読みます。`document_stream` が返り `for` で 1 つずつドキュメントを受け取れます。パースは必要になるまで進みません。

```cpp
#include <print>

#include <simdjson.h>

int main() {
  using namespace simdjson;
  ondemand::parser parser;
  // 1 行 1 JSON のファイルを、まるごと余白つきで読む
  padded_string json = padded_string::load("log.ndjson");

  // バッチサイズの既定は 1,000,000 バイト。1 つのドキュメントはこれより小さくする
  ondemand::document_stream stream = parser.iterate_many(json);
  for (auto doc : stream) {                    // 1 ドキュメントずつ読む
    int64_t level = 0;
    if (doc["level"].get(level) == SUCCESS) {  // 無いドキュメントは飛ばす
      std::println("level={}", level);
    }
  }
}
```

ドキュメントの間は ASCII の空白だけにします。合計の大きさに制限はありませんが、1 つのドキュメントは 4 GB 未満である必要があります。1 つのドキュメントがバッチサイズより大きいと `CAPACITY` が返ります。バッチを小さくしすぎる（100 kB を大きく下回る）と速度が落ちます。一時オブジェクトを渡すことはできずコンパイルが通りません。容量エラーのあとの未処理のバイト数は `stream.truncated_bytes()` で分かります。巨大な 1 ドキュメントなら `iterate_many` ではなく `iterate` を使います。

## 自作の型を読む

本編では型ごとに自分で関数を書く方法を紹介しました。公式ドキュメントには 3 つの方法があります。

C++20 では `tag_invoke` を定義する方法が推奨されています。`simdjson` 名前空間の中に `tag_invoke(deserialize_tag, simdjson_value& val, Car& out)` を定義すると、`val.get<Car>()` で読めるようになります。標準のコンテナー（`std::vector`・`std::map` など）、`std::optional`、`std::unique_ptr`、`std::shared_ptr` は最初から対応しています。例外を投げない関数には `noexcept` を付けると、`get<T>()` も `noexcept` のままになります。失敗したとき途中まで満たしたコンテナーには、それまで読んだ要素が残ります。

C++17 以前では `ondemand::value::get<T>()` を特殊化します。ただし、C++26 のリフレクションとは両立しません。

C++26（`-std=c++26 -freflection`）では静的リフレクションで公開メンバーが自動的に対応づけられ、`doc.get<Car>()` と書くだけで読めます。キーが無いと `NO_SUCH_FIELD` です（`std::optional` のメンバーは除きます）。選んだメンバーだけを読む `extract_into<"make","model">(obj)` もあります。この機能は対応するコンパイラーがまだ少ないため、学生のうちは前の 2 つで十分です。公式ドキュメントには Rust の serde に似た注釈（`rename`・`alias`・`skip`・`default_value`・`flatten`・`deny_unknown_fields` など）の説明もありますが、実験的な機能で構文が変わる可能性があると書かれています。このページでは詳しく扱いません。

## JSON を書き出す（builder）

本編では「書き出しは nlohmann/json で」と書きましたが、最近の simdjson は書き出しの `string_builder` を持っています。公式ドキュメントによるとこれは速さを優先した低レベルのバッファで、数値・真偽値・文字列・`null` を追記できます。配列やオブジェクトの構造は自分で組み立てます。

`start_object()`・`end_object()`・`start_array()`・`end_array()` で括弧を `append_comma()` と `append_colon()` で区切りを書きます。`append()` は数値と真偽値を追記し浮動小数点は、読み戻せる最短の表現で書かれます。`escape_and_append_with_quotes()` は文字列をエスケープして引用符で囲みます。`append_raw()` はエスケープなしで書きます。`append_key_value()` は `"key":value` の組を書きます。結果は `view()` で `std::string_view` として取り出すか `move_to()` で `std::string` に移します。

```cpp
// string_builder で {"name":"slime","hp":30} を作る（公式ドキュメントに沿った書き方。コンパイルしていない）
simdjson::builder::string_builder sb;   // 必要な大きさが分かるなら、コンストラクターに渡す
sb.start_object();                      // {
sb.append_key_value("name", "slime");   // "name":"slime"
sb.append_comma();                      // ,
sb.append_key_value("hp", 30);          // "hp":30
sb.end_object();                        // }
std::string_view out;
if (sb.view().get(out) == simdjson::SUCCESS) {
  Write(out);                           // out は sb が生きている間だけ有効
}
```

出力は UTF-8 です。ただし、入力の文字列が UTF-8 として正しいかは、自動では検査されません。壊れた文字列が混ざりうるときは結果を取り出す前に `validate_unicode()` を呼びます。`clear()` は確保した容量を残して中身を空にするので、使い回せます。

C++20 以降は `std::vector` や `std::map` をそのまま追記でき `simdjson::to_json(値)` で `std::string` を作る簡単な書き方もあります。C++26 のリフレクションがあれば、`to_json` が構造体を自動で書き出します。特定のフィールドだけを出す `extract_from<"field1","field2">(obj)` もあります。人が読みやすい整形の出力には `simdjson::to_fractured_json_string()` があり `fractured_json_options` で行の長さやテーブル風の整形を調整できます。

使い方のコツは `string_builder` を作り直さずに使い回すこと大きさが分かるなら最初に伝えること、出力を長く持つなら `move_to()` で移すことです。

## DOM API

DOM は最初に全体を解析し、検証してメモリ上に木として持ちます。On-Demand は必要なものだけを自分の構造体に読みます。同じ値を何度も好きな順番で読みたいなら DOM が向いています。

```cpp
#include <print>

#include <simdjson.h>

int main() {
  simdjson::dom::parser parser;                    // 使い回す
  simdjson::dom::element doc = parser.load("stage.json");  // 例外が有効なら失敗時に投げる
  int64_t hp = doc["enemies"].at(0)["hp"];         // at(i) で配列の i 番目。木なので何度でも読める
  std::println("{}", hp);
}
```

配列は `at(index)` で読みます（`operator[]` は提供されず `at` は先頭からたどる線形時間です）。逆順は `rbegin()` と `rend()` で全体で線形時間です。オブジェクトのフィールドは C++17 以降の構造化束縛で受けられます。値は `element.to_string()`（最小）か `prettify`（整形）で、文字列に戻せます。

数値は `int64`・`uint64`・`double` で持ちます。`-0` は 0 になります。大きな整数は `number_as_string(true)` を指定すると、`BIGINT` 型の値として文字列で読めます（`get_bigint()`）。

`dom::parser` は取り出したドキュメントより長生きさせます。1 つのパーサーで同時に 1 つのドキュメントしか使えません。パーサーはムーブできますがコピーはできません。ムーブすると既存の要素が無効になることがあるので、`std::unique_ptr` で包んで持ちます。`dom::element` や `string_view` はパーサーのバッファを**借りているだけ**です。長く持ちたい値は自分の型にコピーします。

サーバーのように外から来る入力を読むなら `set_max_capacity` で、パーサーが確保する大きさの上限を決めます。`allocate()` に容量 0 を渡すと容量が固定になります。入れ子の深さは `max_depth`（既定 1024）で制限され超えると `DEPTH_ERROR` です。`parse_many` と `load_many` は DOM 版の複数ドキュメントの読み込みです。

## スレッドと深さの制限

simdjson は `iterate_many` と `parse_many` を除いて、シングルスレッドです。スレッドごとに別のパーサーを使います。On-Demand の `document` はイテレーターのように働くので、スレッド間で共有できません。CPU の検出自体はスレッドセーフですが、メイン スレッドの終了時の後始末で問題が起きることがありそのときは `std::quick_exit` が助けになる場合があります。デバッグビルドはスタックを多く使うので、最適化するかスタックを増やします。

パースは繰り返しで書かれていて、再帰しません。深い入力でもパーサーでスタックは溢れません。ただし、**自分で書いた再帰関数**は深い入力でスタックを溢れさせることがあります。`parser.allocate(容量, 最大の深さ)` で深さの上限を決められます。第 1 引数は予約で制限ではありません。再帰する関数の中で `current_depth()` を調べると、制限できます。

## 標準への準拠

simdjson は RFC 8259 に従い空白・数値・UTF-8 の規則を厳しく守ります。BOM（バイトオーダーマーク）と文字列の中の制御文字をそのまま入れたものは、拒否します。整数は 64 ビットの符号つきか符号なしで、浮動小数点は正確に解析されます。ドキュメントの大きさは 4 GiB までです。重複したキーはすべて報告されます。走査で見つけたとおりに全部を渡すので、重複を禁止したいときは自分で検出します。

互換性についてはサポートされているのは `simdjson.h` だけで、`document.h` などの古いヘッダーは将来削除されるかもしれないと書かれています。

## 速くするコツ（公式ドキュメントから）

リリースビルドでは `NDEBUG` を定義します。CMake のリリース構成では自動で定義されます。パーサーは使い回します。大量の文字列や `padded_string` を作らず書き込み用のバッファを 1 つ用意して `padded_string_view(json, 長さ, 容量)` で渡す方法もあります。サーバーのループでは `ondemand::parser parser(最大容量)` で上限を決め超えたドキュメントは `CAPACITY` で拒否します（HTTP の 413 などで返せます）。

大きなファイルの最初の 1 回はメモリの確保とゼロ埋めのせいで遅くなります。Linux では透過的な huge page（`/sys/kernel/mm/transparent_hugepage/enabled`）を有効にすると改善します。数値は小数点の無い整数の方が速く、浮動小数点は 17 桁を超える有効数字で書かないようにします。Visual Studio では 64 ビット・`/Ob2 /O2` 以上でビルドし、`/arch:AVX2` は付けません（simdjson が実行時に CPU を判定するため）。clang-cl の方が速いことが多いと書かれています。AVX-512 を使わないようにするには、CMake の `SIMDJSON_AVX512_ALLOWED=OFF` を指定します。

構造の走査は 1 回で済ませ `rewind`・`reset`・`count_elements` を避けます。キーは 1 回だけ探して取り出した値を使い回します。複数のキーが必要ならフィールドを順に走査して、キーで分岐します。キーは JSON に書かれた順に読みます。ドキュメントの流れは `iterate_many` で処理します。`SIMDJSON_VERBOSE_LOGGING` を定義するとログが出ます（定義しなければ、実行時の負荷はありません）。

## 注意点（よくあるミス）

??? failure "at_pointer を続けて呼んで、前の値が壊れる"
    On-Demand の `at_pointer` は、呼ぶたびに巻き戻して前の値をすべて無効にします。取った値は次の `at_pointer` の前に使い切ります。複数の値が要るときは先頭から 1 回だけ走査する書き方に変えます。

??? failure "iterate_many にバッチより大きい 1 行を渡して CAPACITY"
    1 つのドキュメントが `batch_size`（既定 1,000,000 バイト）より大きいと、`CAPACITY` で止まります。バッチを大きくするかそのファイルは `iterate` で読みます。

??? failure "検証したつもりが、読まなかった部分は壊れたままだった"
    On-Demand が検証するのは、読んだ値だけです。ファイル全体が正しいことを保証したいときは、`doc.validate()` を呼びます。余計な末尾のデータは `at_end()` で確かめます。

## 関連ページ

- [simdjson](simdjson.md)
- [nlohmann/json](nlohmann-json.md)（書きやすさ重視）
- [simdjson 公式ドキュメント（GitHub）](https://github.com/simdjson/simdjson/tree/master/doc)
