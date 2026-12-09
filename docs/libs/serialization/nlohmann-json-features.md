---
title: nlohmann/json の機能詳細（JSON Pointer・Patch・バイナリ・数値・自作型）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# nlohmann/json の機能詳細（JSON Pointer・Patch・バイナリ・数値・自作型）

<div class="page-badges" markdown>
<span class="ver ver-11">C++11〜</span>
`#include <nlohmann/json.hpp>`
</div>

nlohmann/json を使い込むと `j["hp"]` と `dump` だけでは足りなくなる場面が来ます。ネストの深い値を「/stages/0/enemies/3/hp」のようなパスで直接読みたい。2 つのセーブデータの差分だけを送りたい。通信やファイルを小さくするためにバイナリにしたい。サードパーティの型やコピーできない型を JSON にしたい。数値が `int` なのか `double` なのか小数がなぜ増えるのかを理解したい。

このページは公式ドキュメント（json.nlohmann.me）の「Features」の節にある、これらの機能をまとめたものです。本編のページ（[nlohmann/json](nlohmann-json.md)）で扱っていない項目を中心に、JSON Pointer、JSON Patch と Merge Patch、バイナリ形式、バイナリ値、数値の扱いオブジェクトの順序、自作型の変換（マクロと `adl_serializer`）、列挙型、例外の一覧、設定マクロを解説します。

!!! tip "ポイント"
    ネストした値のパスには JSON Pointer を使い差分と更新には JSON Patch か Merge Patch を使います。バイナリは `to_cbor` などで書き出せます。数値は内部で `int64`・`uint64`・`double` の 3 種類で持ちます。コピーできない型や他人の型は `adl_serializer` を特殊化して変換します。

!!! info "このページを読む前に"
    [nlohmann/json](nlohmann-json.md)（`json` の基本）と[読み込みの詳細](nlohmann-json-parsing.md)を先に読むと分かりやすくなります。コードは公式ドキュメントのサンプルを参考に書いたもので、このサイトではコンパイルして確かめていません。

## JSON Pointer（パスで値を指す）

JSON Pointer（RFC 6901）は、JSON の中の 1 つの値を文字列で指す方法です。`/` で区切った各部分が 1 段ずつ深く入る道筋を表します。次のドキュメントを例にします。

```json
{
  "array": ["A", "B", "C"],
  "nested": { "one": 1, "two": 2, "three": [true, false] }
}
```

ポインター `/array` は `["A","B","C"]`、`/array/0` は `"A"`、`/nested/three/1` は `false` を指します。空の文字列 `""` はドキュメント全体です。`/` はルートではなく「空のキー `""` を持つメンバー」を指す点に注意してください。

### ポインターを作る

```cpp
#include <print>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  json j = json::parse(R"({"array":["A","B","C"],"nested":{"one":1,"three":[true,false]}})");

  // 文字列からポインターを作る
  json::json_pointer p("/nested/one");
  // リテラルでも書ける（_json_pointer）
  auto q = "/array/1"_json_pointer;

  std::println("{}", j[p].dump());                   // operator[] で読む（無いと作られる）
  std::println("{}", j.at(q).dump());                // at は無いと例外を投げる
  std::println("{}", j.value("/nested/four"_json_pointer, 0));  // 無いときは既定値 0
  std::println("{}", j.contains("/nested/three/1"_json_pointer));  // 存在確認
}
```

```text title="実行結果（期待される出力。コンパイルしていない）"
1
"B"
0
true
```

`operator[]`・`at`・`value`・`contains` のどれにもポインターを渡せます。`at` と `contains` は値を追加しないので、外から来たパスには `contains` と `at` を使います。`operator[]` は途中の段が無いと `null` で作ってしまいます。作るときに次の段が数字なら配列、それ以外ならオブジェクトになります。

URI の断片形式（`#/a%20b`）には対応していません。`#` で始めると `parse_error.107` になるので、`#` を外して `%20` などのパーセントエンコードを戻してから渡します。

### エスケープと配列の添字

キーに `/` や `~` が入っているときは、`~` を `~0`、`/` を `~1` に書き換えます。`a/b` というキーは `/a~1b` で指します。書式が崩れていると `parse_error.108`（`~` の後ろが `0` か `1` でない）が起きます。配列の添字は数字で書き先頭が `0` の数字（`01`）は `parse_error.106`、数字でない文字は `parse_error.109` になります。`/` で始まらず空でもない文字列は `parse_error.107` です。ポインターが指す場所が見つからないときは `out_of_range.404`、範囲外の添字は `out_of_range.401` です。

### flatten と unflatten

`flatten()` はネストした値を「ポインター → 値」の 1 段のオブジェクトに平らにします。上の例なら `/array/0` が `"A"`、`/nested/one` が `1`、`/nested/three/1` が `false`、のような形です。値は文字列・真偽値・数値・`null` だけになります。`unflatten()` はその逆で元の構造に戻します。

用途は設定を `ConfigGet("graphics.shadow.quality")` のような 1 段のキー・値の表で扱うときや 2 つの JSON を行単位で比べたいときです。`unflatten()` は `/items/10000000` のような大きな添字があると、その手前を `null` で埋めて配列を作ります。外から来たデータには使わないでください。

## JSON Patch と JSON Merge Patch

### JSON Patch（RFC 6902）

JSON Patch は「この場所に追加せよ」「この場所を消せ」という操作を、JSON の配列で書いたものです。各操作は `op`（操作）と `path`（JSON Pointer）を持ちます。操作は 6 種類です。

- `add`: `path` に値を追加する。配列なら挿入になる。
- `remove`: `path` の値を消す。
- `replace`: `path` にすでにある値を置き換える。
- `move`: `from` の値を `path` へ移す。
- `copy`: `from` の値を `path` へ複製する。
- `test`: `path` の値が指定した値と等しいかを調べる。違うと `other_error.501`。

```cpp
#include <print>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  json doc = {{"baz", "qux"}, {"foo", "bar"}};

  json patch = json::parse(R"([
    { "op": "replace", "path": "/baz", "value": "boo" },
    { "op": "add",     "path": "/hello", "value": ["world"] },
    { "op": "remove",  "path": "/foo" }
  ])");

  json result = doc.patch(patch);  // 元の doc は変わらない。新しい値が返る
  std::println("{}", result.dump());
  // 元の値を直接書き換えたいときは doc.patch_inplace(patch)
}
```

```text title="実行結果（公式ドキュメントの例に沿った出力）"
{"baz":"boo","hello":["world"]}
```

`patch` は結果を新しい値として返し、`patch_inplace` は元の値を書き換えます。コピーが要らないので大きなドキュメントでは速くなりますが、操作が途中で失敗してもそれまでの操作は反映されたままになります（原子的ではありません）。操作の `op` と `path` が揃っていないと `parse_error.104` や `105` です。`remove` や `add` の親がオブジェクトでも配列でもないと `out_of_range.413` や `411` です。`move` の `from` が `path` の前方一致になっている（自分の中へ移す）ときは `out_of_range.414` になります。

### diff（差分を作る）

`json::diff(source, target)` は `source` を `target` に変える JSON Patch を作ります。`source.patch(json::diff(source, target)) == target` が成り立ちます。ただし、例外が公式ドキュメントに書かれています。NaN は自分とも等しくないため、`replace` が出力されます。`1` と `1.0`、`0.0` と `-0.0` のように値が等しい数は操作が出ず `patch` 後も元の側の型と符号を保ちます。バイナリ値は `dump` すると `bytes` と `subtype` のオブジェクトになるので、パッチを文字列にして読み戻すともうバイナリではありません。

セーブデータの差分だけを保存する・サーバーと同期するときの通信量を減らす、といった使い方ができます。

### JSON Merge Patch（RFC 7396）

Merge Patch は「更新後の形」をそのまま書く、もっと簡単な形式です。`target.merge_patch(patch)` と呼びます。ルールは次のとおりです。パッチがオブジェクトなら各メンバーを再帰的に反映します。値が `null` のメンバーは対象からそのキーを**削除**します。パッチがオブジェクトでなければ、対象全体を置き換えます。配列はマージされずに丸ごと置き換わります。パッチに書いていないメンバーはそのまま残ります。

```cpp
json doc = json::parse(R"({"title":"Goodbye!","author":{"givenName":"John","familyName":"Doe"},"tags":["a","b"]})");
json patch = json::parse(R"({"title":"Hello!","author":{"familyName":null},"tags":["example"]})");
doc.merge_patch(patch);
// title が変わり、author.familyName が消え、tags が丸ごと置き換わる
```

Merge Patch では値を `null` にすることや配列の 1 要素だけを消すことはできません。そういう更新には JSON Patch を使います。主に HTTP の `PATCH` で使われる形式です。`merge_patch` は途中で例外が出ると値が一部だけ書き換わった状態で残ります。

## バイナリ形式

JSON は人が読める代わりに通信やファイルでは大きくなります。nlohmann/json は同じ `json` の値をより小さいバイナリ形式に書き出せ、読み戻せます。対応しているのは CBOR、MessagePack、UBJSON、BSON、BJData、BON8 の 6 種類です。読み書きのコードは形式ごとにほぼ同じで、`to_cbor` / `from_cbor`、`to_msgpack` / `from_msgpack`、`to_ubjson` / `from_ubjson`、`to_bson` / `from_bson`、`to_bjdata` / `from_bjdata` という名前の関数です。

```cpp
#include <print>
#include <vector>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  json j = {{"compact", true}, {"schema", 0}};

  std::vector<std::uint8_t> bytes = json::to_cbor(j);  // JSON → CBOR のバイト列
  std::println("{} bytes (json: {} bytes)", bytes.size(), j.dump().size());

  json back = json::from_cbor(bytes);                   // バイト列 → JSON
  std::println("{}", back == j);                        // 往復しても同じ
}
```

```text title="実行結果（期待される出力。コンパイルしていない）"
18 bytes (json: 27 bytes)
true
```

`from_cbor` の第 2 引数以降の意味は次のとおりです。`strict`（既定 `true`）は入力を最後まで読み切ることを要求し、余ったバイトがあると `parse_error.110` にします。`allow_exceptions`（既定 `true`）を `false` にすると、例外の代わりに discarded が返ります。`tag_handler` は CBOR のタグの扱いで、既定の `error` はタグを見つけるとエラーにします。`ignore` は読み飛ばし `store` はサブタイプとして保存します。ほかの形式も同様の引数を持っています。

エラーは入力が途中で終わっていれば `parse_error.110`、不正なバイトや長さなら `112`、文字列でないキーなら `113` です。値が形式で表せないときは `out_of_range.407` や `type_error.317` です。たとえば BSON は最上位がオブジェクトでないと書き出せません（`type_error.317`）。

### 形式ごとの違い

公式ドキュメントによると書き出しが完全なのは BJData・CBOR・MessagePack・UBJSON です。BON8 は `int64` を超える符号なし整数を書けません。BSON はオブジェクトしか書き出せません。読み込みが完全なのは BON8 と UBJSON で、BSON・CBOR・MessagePack も JSON のすべての型を読めますが、それぞれの形式の機能すべてには対応していません。バイナリ値を持てるのは BSON・CBOR・MessagePack です。

サイズは最小の JSON テキストに対する比で比べられていて、BON8 が最小になる傾向で、CBOR と MessagePack は canada.json で BON8 と同じ 50.5% です。BSON は大きくなる傾向があり jeopardy.json では JSON より大きい 106.7% でした。数字はライブラリの公式ドキュメントのグラフに基づくものです。UBJSON と BJData の `use_size` と `use_type` オプションでサイズは変わります。

### UBJSON のサイズと型の注釈

`to_ubjson(j, use_size, use_type)` はコンテナーにサイズや型の注釈を付けるかどうかを選べます。公式ドキュメントの例では配列 `[1,2,...,8]` は、既定で `[i1i2i3i4i5i6i7i8]`、`use_size` で `[#i8i1i2i3i4i5i6i7i8`、`use_size` と `use_type` で `[$i#i812345678` になります。`use_type` は `use_size` が `true` のときだけ有効で、`use_size` なしで空でないコンテナーに `use_type` を付けると `other_error.502` です。

### 不正な UTF-8 とバイナリ

`to_cbor` などの書き出しは既定では文字列の不正な UTF-8 のバイトをそのまま書き出します。`error_handler_t::strict` を渡す（または `JSON_STRICT_BINARY_UTF8` を `1` にする）と `type_error.316` を投げます。読み込み側は `error_handler_t::strict` で不正な UTF-8 の文字列を拒否します。

## バイナリ値

JSON には「バイト列」を入れる型がありません。nlohmann/json は拡張として、バイナリ値（`json::binary_t`）を持てます。パーサーが JSON テキストから作ることはなく、自分で作るかバイナリ形式の読み込みで作られます。`binary_t` は `std::vector<std::uint8_t>` を継承してサブタイプ（任意の整数）を付けられます。

```cpp
json j;
j["data"] = json::binary({0xDE, 0xAD}, 5);   // バイト列とサブタイプ 5
bool has = j["data"].get_binary().has_subtype();   // true
std::uint64_t t = j["data"].get_binary().subtype(); // 5。無ければ uint64(-1)
// j["data"].is_binary() は true。is_primitive() も true になる
```

`dump` すると `{"bytes":[222,173],"subtype":5}` のようなオブジェクトになりますが、これをもう一度 `parse` してもバイナリ値には戻りません。デバッグ用の表示だと考えます。バイナリ形式での扱いは形式で変わります。CBOR はバイト列にしてサブタイプをタグとして前に付け MessagePack は `bin8/16/32` か、サブタイプがあれば `ext` 系の形式で書き BSON はサブタイプを 1 バイトで保存します（255 を超えると `out_of_range.415`）。UBJSON・BON8 には専用の形式がなく、整数の配列として書かれサブタイプは失われます。BJData は Draft 3 のときだけバイト配列として書きます。

## 数値の扱い

`json` の数値は内部で 3 種類のどれかで保存されます。`std::uint64_t`、`std::int64_t`、`double` です。パースするとき小数点か指数があれば必ず `double` です。なければ先頭に `-` があれば `int64`、なければ `uint64` で型に収まらない場合に `double` になります。たとえば `-12345678912345789123456789` は `double` の `-1.2345678912345788e+25` に `1E3` は `double` の `1000.0` になります。

`-0` は `int64` の 0 になり符号が失われて `0` と書き出されます。`-0.0` は `double` の負のゼロなので、`-0.0` のままです。`1E400` のように `double` で表せない大きさは、パース中に `out_of_range.406` を投げます。`1E-400` のように小さすぎる値は符号を保ったままゼロになります。浮動小数点の読み込みはロケールに依存せず最近接偶数丸めで正しく丸められます（3.13.0 より前は `strtod` などを使っていました）。

書き出しでは整数はそのまま（指数表記にならず）、浮動小数点は読み戻して同じ値になる最短の桁数で書かれます。`float` の 0.3 を `double` に広げて保存すると、`0.30000001192092896` と書き出されます。誤差の雑音が見えるだけで壊れてはいません。NaN と無限大は JSON の仕様に無い値です。NaN を代入して `dump` すると、JavaScript の `JSON.stringify` と同じ `null` になります。NaN はどれとも等しくならず自分自身とも等しくありません。

`get<T>()` は C++ の変換規則に従うだけで、範囲を検査しません。`double` の 42.3 を `get<int>()` すると、エラーなしで 42 になります。型が違う（数値でない）と `type_error.302` です。確かめるには `is_number_integer()`、`is_number_unsigned()`、`is_number_float()` で型を見てから範囲を調べて縮小します。外から来る整数を `int` に入れる処理では、この確認を省かないでください。

`basic_json` のテンプレート引数を変えると、数値の型も変えられます。`nlohmann::json::with_float_t<long double>` のように指定できその場合は `json::parse` ではなく、その型の `parse` を使います。そうしないと一度 `double` を通ってしまいます。浮動小数点の型は `double`・`float`・`long double` だけがサポートされています。

## オブジェクトのキーの順番

JSON の仕様ではオブジェクトの順序に意味がありません。`nlohmann::json` はオブジェクトを `std::map` で持つので、書き出すとキーは辞書順になります。入れた順に保ちたいなら `nlohmann::ordered_json` を使います。ファイルから読むときも `ordered_json::parse(stream)` と書けば、ファイルの順番が保たれます。`json::parse` したものを `ordered_json` に代入すると、コンパイルは通りますが順番は辞書順になった後です。

`ordered_json` の中身（`ordered_map`）は検索用の索引を持たない最小限の実装です。キーの検索は先頭からの走査なので、キー n 個のオブジェクトを作る時間は n の 2 乗になります。数千個のキーまでは気になりませんが、それ以上のキーを持つオブジェクトには向きません。公式ドキュメントでは索引を持つ `nlohmann::fifo_map` やアダプターを使ったハッシュマップの利用も紹介されています。`tsl::ordered_map` はイテレーターが値を `const` で返すので使えません。

## 自作の型を変換する（詳細）

本編で `NLOHMANN_DEFINE_TYPE_NON_INTRUSIVE_WITH_DEFAULT` による簡単な方法を紹介しました。ここでは、公式ドキュメントの「Arbitrary types conversions」にある残りの選択肢を説明します。

### マクロの種類

マクロは 12 個あります。選ぶ観点は 5 つです。private メンバーにも触れるならクラスの中に書く `INTRUSIVE`、外に書く `NON_INTRUSIVE` です。基底クラスがあるなら `DERIVED_TYPE` 系を使います。JSON にキーが無いときにメンバーを初期値のままにするなら `WITH_DEFAULT` です。書き出しだけなら `ONLY_SERIALIZE` です。JSON のキー名をメンバー名と違うものにするなら `WITH_NAMES` です。上限は 63 メンバー（`WITH_NAMES` は 31 メンバー）で、メンバーが 0 個の型は `{}` になります。

```cpp
struct Item {
  std::string name;
  int price = 0;
};
// メンバー名がそのままキー名になる。キーが無いと例外（_WITH_DEFAULT なら既定値）
NLOHMANN_DEFINE_TYPE_NON_INTRUSIVE(Item, name, price)
```

### adl_serializer（他人の型・コピーできない型）

自分で書き換えられないサードパーティの型や既定のコンストラクターを持たない型・ムーブ専用の型は、`nlohmann::adl_serializer<T>` を特殊化して変換します。`from_json` が「値を返す」形にできるので、既定コンストラクターが要りません。

```cpp
// 名前空間 nlohmann の中に特殊化を書く。バージョン付きの名前空間は、専用のマクロで開閉する
NLOHMANN_JSON_NAMESPACE_BEGIN
template <>
struct adl_serializer<ThirdParty::Id> {
  // C++ → JSON
  static void to_json(json& j, const ThirdParty::Id& id) { j = id.value(); }
  // JSON → C++。値を返すので、Id が既定構築できなくてもよい
  static ThirdParty::Id from_json(const json& j) {
    return ThirdParty::Id(j.get<int>());
  }
};
NLOHMANN_JSON_NAMESPACE_END
```

3.12.0 以降は C++17 で `std::optional` が標準で変換できます。ただし、変換関数が見つからない原因はよくあります。型が標準型の別名（`using`）である、関数が違う名前空間にある使う箇所より後ろで宣言している、テンプレートを特殊化せずに書いている、などです。`nlohmann::detail` 内の検索には頼らないでください。

### 制限

公式ドキュメントは既知の制限を挙げています。生の `char` 配列は文字列として書き出されますが、読み込み側は配列を期待します。`std::string` か `std::array` を使います。STL のコンテナーに対して `to_json` / `from_json` を再び特殊化すると、オーバーロードが衝突することがあるので、自分の型で包みます。`std::any` は意図的にサポートされていません。キーが文字列でない `std::map` は `[キー, 値]` の配列として書き出されます（`JSON_USE_OBJECTS_FOR_ENUM_KEYED_MAPS` を定義すると、列挙型のキーはオブジェクトになります）。`std::wstring` は UTF-8 を前提とするため、サポートされません。

## 列挙型を文字列にする

何もしないと列挙型は整数として書き出されます。定義の順番を変えたとたんに古いセーブデータが別の値になります。`NLOHMANN_JSON_SERIALIZE_ENUM(型, {{値, "名前"}, ...})` で文字列との対応を決めます。列挙型と同じ名前空間に書きます。

```cpp
enum class Color { unknown, red, green };

// 先頭の組が、対応が見つからないときの値（既定値）になる
NLOHMANN_JSON_SERIALIZE_ENUM(Color, {
    {Color::unknown, nullptr},   // 未知の値の受け皿。null と対応させている
    {Color::red, "red"},         // 書き出すときは、最初に一致した組が使われる
    {Color::red, "rot"},         // 読むときだけ使われる別名
    {Color::green, "green"},
})
```

注意点が 2 つあります。JSON に対応のない値が来ると、エラーにならず**最初の組の値**になります。先頭に「不明」の値を置く理由です。同じ値が複数の組にあるときは上から最初に一致したものが使われるので、書き出しは最初の名前、読み込みは別名も受け付けるという使い分けができます。対応が無いときに例外にしたいなら `NLOHMANN_JSON_SERIALIZE_ENUM_STRICT` を使うと `out_of_range.410` になります。`JSON_DISABLE_ENUM_SERIALIZATION` を定義すると既定の整数への変換が無効になります。

## 例外の一覧

すべての例外は `json::exception`（`std::exception` の子）を継承していて、`[json.exception.<種類>.<id>]` で始まるメッセージを持ちます。種類は `parse_error`（101〜）、`invalid_iterator`（2xx）、`type_error`（3xx）、`out_of_range`（4xx）、`other_error`（5xx）です。

`parse_error` で本編に無いものを挙げます。104 から 109 までは JSON Patch と JSON Pointer の書式の誤りです（104 パッチが配列でない、105 `op` が無効、106 添字が `0` で始まる 107 ポインターが `/` で始まらない、108 `~` の後ろが不正、109 添字が数字でない）。110 はバイナリ入力の途中終了と余剰バイトで、112 は不正なバイトや長さ 113 は不正な文字列（文字列でないキーなど）、114 は未対応の BSON のレコード型、115 は UBJSON の高精度数値の誤りです。

`type_error` は 301（初期化子リストがオブジェクトにできない）、302（型の不一致）、303（`get_ref` の参照型が違う）、304 から 312（`at`・`operator[]`・`value`・`erase`・`push_back`・`insert`・`swap`・`emplace`・`update` の対象の型が合わない）、313 から 315（`unflatten` に渡せない値）、316（不正な UTF-8）、317（形式で表せない値）、318（列挙型をキーにした `map` のキーが同じ文字列に潰れる）などがあります。

`out_of_range` は 401（配列の範囲外）、402（`-` を読み出しに使った）、403（キーが無い）、404（ポインターを解決できない）、405（ルートの削除・移動）、406（数値の桁あふれ）、407（形式の整数に収まらない）、408（サイズが大きすぎる）、409（BSON のキーに U+0000）、410（未定義の列挙値）、411・413・414（JSON Patch の `add`・`remove`・`move` の失敗）、412（長さが BSON や MessagePack の長さフィールドに収まらない）、415（サブタイプが大きすぎる）です。`other_error` は 501（`test` の失敗）と 502（`use_type` に `use_size` が無い）です。

`invalid_iterator`（201 から 214）はイテレーターを別のコンテナーのものと混ぜた・範囲が違う・オブジェクトのイテレーターに添字や加算を使った、などの誤使用で起きます。

## 設定マクロの一覧

`#include <nlohmann/json.hpp>` の前に定義します。すべてのファイルで同じ値にそろえてください。本編で触れたもの以外で使いどころのあるものを挙げます。

- `JSON_BRACE_INIT_COPY_SEMANTICS`: `json j{value};` のように要素が 1 つの波括弧初期化で、配列で包まずコピーまたはムーブにする。
- `JSON_DISABLE_ENUM_SERIALIZATION`: 列挙型の既定の変換を無効にする。
- `JSON_DIAGNOSTIC_POSITIONS`: 値が入力上の位置（`start_pos()`・`end_pos()`）を持つ。
- `JSON_USE_IMPLICIT_CONVERSIONS`: `0` にすると暗黙の変換を禁止する。`int x = j;` が書けなくなり `get<int>()` を強制できる。
- `JSON_STRICT_NUL_HANDLING` と `JSON_STRICT_BINARY_UTF8`: NUL バイトとバイナリ形式の書き出しの不正な UTF-8 を厳しく扱う。いずれも 4.0.0 で既定になる予定とされている。
- `JSON_NO_IO`: 入出力のヘッダーを含めない（SGX などの環境向け）。
- `JSON_NO_AUTOMATIC_UDLS`: `_json` などのリテラルを自動で読み込まない。必要な所で `<nlohmann/json_literals.hpp>` を include する。コンパイル時間を減らせる。
- `JSON_USE_GLOBAL_UDLS`: `0` にするとリテラルが `nlohmann::literals::json_literals` の中に入る。
- `JSON_NOEXCEPTION` と `JSON_THROW_USER`・`JSON_TRY_USER`・`JSON_CATCH_USER`: 例外の使い方を差し替える。
- `JSON_ASSERT`: ライブラリ内の `assert` の動作を差し替える。
- `JSON_SKIP_LIBRARY_VERSION_CHECK`: ヘッダーの版が混ざっているときの警告を止める。
- `NLOHMANN_JSON_VERSION_MAJOR` / `MINOR` / `PATCH`: 版の番号（読み取り専用）。

CMake を使うときは一部に対応するオプション（`JSON_Diagnostic_Positions`・`JSON_StrictNulHandling` など）があります。ここに挙げた内容は公式ドキュメントのマクロの一覧に基づいておりすべてを再現してはいません。残りの `JSON_HAS_CPP_*`・`JSON_HAS_RANGES` などの検出用のマクロは、コンパイラーの判定が合わないときに強制するためのものです。

## 注意点（よくあるミス）

??? failure "unflatten や operator[] で、巨大な添字のメモリを食う"
    JSON Pointer の添字が `/items/10000000` のとき `operator[]` や `unflatten()` は、その手前を `null` で埋めて配列を伸ばします。外から来たポインターは `contains` で確かめてから `at` で読みます。

??? failure "Merge Patch で null を入れたつもりが、キーが消えた"
    Merge Patch の `null` は「削除」の意味です。値を `null` にしたいときは JSON Patch の `replace` を使います。配列の 1 要素だけを変えるのも Merge Patch はできません。配列は丸ごと置き換わります。

??? failure "列挙型の定義順を変えたら、古いセーブデータが別の値になった"
    何もしないと列挙型は整数で保存されます。`NLOHMANN_JSON_SERIALIZE_ENUM` で文字列にしておけば順番を入れ替えても壊れません。

## 関連ページ

- [nlohmann/json](nlohmann-json.md)
- [nlohmann/json 読み込みの詳細](nlohmann-json-parsing.md)
- [cereal](cereal.md)（バイナリのシリアライズ）
- [nlohmann/json 公式ドキュメント：Features](https://json.nlohmann.me/features/)
