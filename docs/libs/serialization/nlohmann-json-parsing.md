---
title: nlohmann/json 読み込みの詳細（SAX・コールバック・エラー位置）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# nlohmann/json 読み込みの詳細（SAX・コールバック・エラー位置）

<div class="page-badges" markdown>
<span class="ver ver-11">C++11〜</span>
`#include <nlohmann/json.hpp>`
</div>

`json::parse(text)` の 1 行で済むうちは読み込みについて悩むことはありません。ところが、ゲームでツールの出力やユーザーが書き換えられる設定ファイルを読むようになると、困りごとが出てきます。ファイルが壊れていたとき「何行目の何がおかしいのか」を知りたい。コメントを書けるようにしたい。数百 MB の配列を全部メモリに載せずに 1 要素ずつ処理したい。外から来るデータでメモリを食いつぶされたくない。

このページは nlohmann/json の公式ドキュメント（json.nlohmann.me）の「Parsing」の節にある、これらの解決手段をまとめたものです。`parse` の引数、入力の種類、コメントと末尾カンマの許可、エラーの位置の調べ方、パーサーコールバックと SAX インターフェイス、JSON Lines、信頼できない入力の扱いを順に説明します。基本の使い方は[本編のページ](nlohmann-json.md)にあります。

!!! tip "ポイント"
    文法エラーの位置は `parse_error::byte`（1 始まりのバイト位置）で分かります。DOM を作らずに処理したいなら SAX、要素を捨てたり検査したりしたいならコールバックを使います。ライブラリは入力の大きさも深さも制限しないので、外から来るデータは自分で制限します。

!!! info "このページを読む前に"
    [nlohmann/json](nlohmann-json.md)（`parse`・`dump`・例外の基本）を先に読んでください。以下のコードは公式ドキュメントのサンプルを参考に書いたもので、このサイトではコンパイルして確かめていません。

## 読み込みの 3 つの入口

読み込みの入口は 3 つあります。`parse` は値の木（DOM）を作って返します。コールバックを渡すと途中で要素を捨てられます。`sax_parse` は値を作らずトークンごとにイベントを自分のクラスへ送ります。`accept` は文法が正しいかどうかだけを `bool` で返し、値は作りません。

入力にできるのは `std::string` などの文字列、`std::istream`（`std::ifstream` を含む）、`FILE*`、イテレーターの対、連続したメモリのコンテナです。ワイド文字列（UTF-16 や UTF-32）も読めて、内部で UTF-8 に変換されます。ただし、入力の文字コードは UTF-8 だけをサポートしています。Shift_JIS のファイルをそのまま渡すという使い方はできません。

1 つの入力に入れてよい JSON の値は 1 つです。`parse` は入力を最後まで読み切ることを要求するので、値のあとに空白以外の文字が続いていると文法エラーになります。複数の値を並べたデータはあとの「JSON Lines」の節で説明します。

### 入力の種類と速さ

連続したメモリ（文字列・`std::vector<char>`・ポインターの範囲）は、まとめて走査されるので一番速くなります。ストリームもストリームバッファからまとめて走査されます。公式ドキュメントによると `std::ifstream` から読むのは、ファイルを文字列にコピーしてから読むより 1.15 倍から 1.45 倍の時間がかかる程度です。その代わりにファイル全体のコピーをメモリに持たなくて済みます。

`FILE*` がまとめて走査されるのは、glibc と Apple の C ライブラリだけです。それ以外のイテレーターの範囲とワイド文字列は、1 文字ずつ読みます。ストリームの一括走査は `JSON_DISABLE_STREAM_BULK_SCAN`、`FILE*` のロックなしの読み込みは `JSON_DISABLE_UNLOCKED_FILE_IO`、SIMD は `JSON_NO_SIMD` で切れます。どれも結果は変わらず速さだけが変わります。これらは標準でない独自のストリームバッファで問題が出たときの逃げ道として用意されています。

### parse に渡せる引数

```cpp
// 公式ドキュメントに沿った、parse の呼び方（コンパイルしていない）
json j = json::parse(
    text,       // 入力（文字列・ストリーム・イテレーターなど）
    nullptr,    // パーサーコールバック。使わないときは nullptr
    true,       // allow_exceptions: false にすると例外の代わりに discarded を返す
    false,      // ignore_comments: true にすると // と /* */ を空白として読み飛ばす
    false);     // ignore_trailing_commas: true にすると配列や {} の最後のカンマを許す
```

第 2 引数のコールバックはあとの節で説明します。第 3 引数の `allow_exceptions` を `false` にすると、文法エラーでも例外を投げず `is_discarded()` が `true` になる特別な値が返ります。ただし、どこが悪いかの情報は一切ありません。第 4 引数と第 5 引数は次の節で説明します。

## コメントと末尾カンマを許す

標準の JSON（RFC 8259）には、コメントがありません。nlohmann/json も既定ではコメントを受け付けず `//` や `/* */` を見つけると `parse_error.101` を投げます。これは意図的な仕様です。公式ドキュメントによると JSON を作った Douglas Crockford が、コメントを構文解析の指示に使う人が出て互換性が壊れたためにわざと外したからです。あるライブラリはコメントを読めて別のライブラリは読めない、という状況を避けたいという考え方です。

それでも人が手で書く設定ファイルにはコメントがほしくなります。`ignore_comments` を `true` にするとパーサーは `//` から行末までと `/* ... */` を空白と同じように読み飛ばします。

```cpp
#include <print>
#include <string>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  const std::string text = R"({
    "volume": 0.8,      // 0.0 〜 1.0
    /* 画面の設定 */
    "fullscreen": true,
  })";
  // 末尾に余計なカンマがあるので、コメントと一緒に許可する
  json j = json::parse(text, nullptr, true, true, true);
  std::println("{}", j.dump());
}
```

```text title="実行結果（期待される出力）"
{"fullscreen":true,"volume":0.8}
```

第 4 引数がコメント、第 5 引数が末尾カンマです。両方を許すと Visual Studio Code の設定ファイルなどで使われる JSONC と同じ程度の書き方になります。JSONC はコメントと末尾カンマだけを足した小さな拡張です。引用符なしのキーや単一引用符の文字列まで許す JSON5 は、nlohmann/json ではサポートされません。

注意点が 2 つあります。コメントの許可は読み込みだけの機能で、`dump` した結果にコメントは残りません。ツールが書いた設定ファイルを読み込んで保存し直すと人が書いたコメントは消えます。また、コメントつきの JSON は他の JSON パーサー（simdjson など）が読めなくなる可能性があります。外部のツールと共有するファイルでは使わない方が安全です。

## エラーの場所を調べる

### 文法エラーの位置

文法エラーは `json::parse_error` で `what()` のメッセージに行と列が入ります。

```text
[json.exception.parse_error.101] parse error at line 3, column 8: syntax error while parsing value - unexpected ']'; expected '[', '{', or a literal
```

例外オブジェクトが持っているのは、メッセージの文字列のほかに `id`（101）と `byte` です。`byte` は最後に読んだ文字のバイト位置で、**1 から数えます**。`"[1,2,3,]"` で起きたエラーは 8 バイト目（最後の `]`）を指して `byte == 8` になります。入力が n バイトのとき n + 1 は終端（ファイルの終わり）を指します。

行と列を自分で出したいときは `byte` から数え直します。

```cpp
#include <print>
#include <string>
#include <utility>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

// 1 始まりのバイト位置 byte から、1 始まりの (行, 列) を求める
std::pair<std::size_t, std::size_t> LineColumn(const std::string& input,
                                               std::size_t byte) {
  std::size_t line = 1;    // 行は 1 から数える
  std::size_t column = 1;  // 列も 1 から数える
  // byte は 1 始まりなので、byte - 1 個の文字を読み進めた位置が目的の文字
  for (std::size_t i = 0; i + 1 < byte && i < input.size(); ++i) {
    if (input[i] == '\n') {
      ++line;       // 改行を読んだら次の行へ
      column = 1;   // 列は先頭に戻る
    } else {
      ++column;     // 通常の文字は列を 1 進める
    }
  }
  return {line, column};
}

int main() {
  const std::string input = "{\n  \"a\": 1,\n  \"b\": ]\n}";
  try {
    json j = json::parse(input);
  } catch (const json::parse_error& e) {
    auto [line, column] = LineColumn(input, e.byte);
    std::println("{}", e.what());
    std::println("byte {} = line {}, column {}", e.byte, line, column);
  }
}
```

```text title="実行結果（公式ドキュメントの出力）"
[json.exception.parse_error.101] parse error at line 3, column 8: syntax error while parsing value - unexpected ']'; expected '[', '{', or a literal
byte 20 = line 3, column 8
```

列は文字ではなく**バイト**で数えます。同じ行の前の方に日本語（UTF-8 で 3 バイト）があると、エディターの列番号より大きくなります。バイナリ形式（CBOR など）には行も列もないので、`byte` がそのままデータ上の位置です。

### 構文が正しいのに型が違うとき

構文は合っていて読んだ値の型が違う（`type_error.302`）場合やキーが無い（`out_of_range.403`）場合は、メッセージに入力上の位置がありません。ゲームのマスターデータで「3 万行のうちどの行の値がおかしいのか」を知りたいとき、これは困ります。

`JSON_DIAGNOSTIC_POSITIONS` を `1` にして include すると（版 3.12.0 以降）、メッセージにバイトの範囲が入りどの値からでも `start_pos()` と `end_pos()` で入力上の位置を調べられます。

```cpp
#define JSON_DIAGNOSTIC_POSITIONS 1  // include より前に定義する（全ファイルでそろえる）
#include <nlohmann/json.hpp>
```

位置が分かるのは `parse` で作った値だけで、値を書き換えても更新されません。`start_pos()` は 0 始まりで `parse_error::byte` は 1 始まりです。64 ビット環境では値 1 つにつき 16 バイト増えるので、設定ファイルのような小さいデータで使い巨大なデータには向きません。公式ドキュメントによるとこの定義を有効にすると、`parse` の速い読み込みの経路も使われなくなります。

### 例外に出どころのパスを付ける

`JSON_DIAGNOSTICS` を `1` にすると値が親へのポインターを持つようになり例外のメッセージに `(/address/housenumber)` のような JSON Pointer が付きます。ステージのデータのような入れ子の深い JSON で、どの階層の値が悪いのかをすぐ見分けられます。値 1 つにつきポインター 1 つ分のメモリと少しの実行時間が余計にかかるため、既定では無効です。デバッグビルドだけで有効にするのがよい使い方です。

## 例外を使わない読み込みの 4 つの方法

`parse(input)` は失敗すると `parse_error` を投げます。得られる情報は `byte`・メッセージ・最後に読んだトークンです。`parse(input, nullptr, false)` は例外を投げず `is_discarded()` で成否を確認しますが、原因の情報はありません。`accept(input)` も例外を投げず `bool` を返すだけで原因は分かりません。SAX の `parse_error` は例外を投げるかどうかを自分で決められて、位置・メッセージ・最後のトークンを受け取れます。

2 つ目と 3 つ目は「読めたかどうか」しか分かりません。理由を知りたいけれど例外は使えない、という場合に SAX の `parse_error` を使います。その仕組みは次の節で説明します。

## SAX インターフェイス

`parse` は JSON 全体を値の木としてメモリに作ります。数百 MB の配列から条件に合う要素の `id` だけを数えたいという場面では、木を作ること自体が無駄です。SAX（Simple API for XML に由来する名前）は、パーサーがトークンを 1 つ読むたびに自分のクラスの関数を 1 回呼ぶ方式です。木は作られずメモリを使うのは、自分が保持すると決めた値だけです。

イベントを受け取るクラスには次の関数が必要です。すべて `bool` を返し `false` を返すとパースがそこで止まります。`json::json_sax_t` を継承するか同じ関数を持つクラスを作ります。

- `null()`: `null` を読んだ。
- `boolean(bool val)`: 真偽値を読んだ。
- `number_integer(val)`、`number_unsigned(val)`: 符号つき・符号なしの整数を読んだ。
- `number_float(val, const string_t& s)`: 浮動小数点数を読んだ。元の文字列 `s` も渡される。
- `string(string_t& val)`: 文字列を読んだ。`val` は安全にムーブして持ち去れる。
- `binary(binary_t& val)`: バイナリ値を読んだ（バイナリ形式の読み込みのときだけ）。
- `start_object(std::size_t elements)`、`end_object()`: オブジェクトの始まりと終わり。要素数が事前に分からないとき（JSON テキスト）は `-1`（`size_t` の最大値）が渡される。
- `start_array(std::size_t elements)`、`end_array()`: 配列の始まりと終わり。
- `key(string_t& val)`: オブジェクトのキーを読んだ。エスケープは解決済みの文字列で渡される。
- `parse_error(std::size_t position, const std::string& last_token, const json::exception& ex)`: 文法エラー。例外は投げられずこの関数が呼ばれる。

`{"a":[1,true],"b":"x"}` を渡すとイベントは `start_object(-1)`、`key("a")`、`start_array(-1)`、`number_unsigned(1)`、`boolean(true)`、`end_array()`、`key("b")`、`string("x")`、`end_object()` の順に呼ばれます。要素数が `-1` なのは JSON テキストでは中身を読むまで個数が分からないからです。

```cpp
#include <print>
#include <string>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

// "id" というキーの個数だけを数える SAX ハンドラー。木は作らない
struct IdCounter : public nlohmann::json_sax<json> {
  int count = 0;  // 見つけた "id" キーの数

  bool key(std::string& val) override {
    if (val == "id") ++count;  // キーは読んだ時点で数える
    return true;               // true を返すと続行する
  }

  // 使わないイベントは、すべて true を返して無視する。
  // 純粋仮想関数なので、書かないとコンパイルが通らない
  bool null() override { return true; }
  bool boolean(bool) override { return true; }
  bool number_integer(std::int64_t) override { return true; }
  bool number_unsigned(std::uint64_t) override { return true; }
  bool number_float(double, const std::string&) override { return true; }
  bool string(std::string&) override { return true; }
  bool binary(json::binary_t&) override { return true; }
  bool start_object(std::size_t) override { return true; }
  bool end_object() override { return true; }
  bool start_array(std::size_t) override { return true; }
  bool end_array() override { return true; }
  bool parse_error(std::size_t position, const std::string& last_token,
                   const json::exception& ex) override {
    // 例外は投げられない。ここでログを出して false で止める
    std::println("error at byte {}: {} (last: {})", position, ex.what(),
                 last_token);
    return false;
  }
};

int main() {
  const std::string text = R"([{"id":1},{"id":2,"sub":{"id":3}}])";
  IdCounter handler;
  bool ok = json::sax_parse(text, &handler);  // 戻り値は最後のイベントの結果
  std::println("ok={} count={}", ok, handler.count);
}
```

```text title="実行結果（期待される出力。コンパイルしていない）"
ok=true count=3
```

`sax_parse` の戻り値は `bool` 1 つで、`json` の値は返しません。最後に実行されたイベントの戻り値がそのまま返ります。ハンドラーが `false` で止めた場合は `false` が返ります。

ライブラリ自身も DOM を作る `parse` を SAX の実装（`json_sax_dom_parser`）で実現しています。これは `nlohmann::detail` の中の実装の詳細なので、継承して使うのは版が変わると壊れるおそれがありおすすめしません。

SAX にも位置の情報は渡されません。`key` や `number_integer` には位置の引数が無く、バイト位置を受け取れるのは `parse_error` だけです。値ごとの位置が必要なら前の節の `JSON_DIAGNOSTIC_POSITIONS` を使います。

## パーサーコールバック

SAX ほど大がかりにせず「読み込みながら一部の要素を捨てたい」だけなら、パーサーコールバックが手軽です。`parse` の第 2 引数に `bool(int depth, json::parse_event_t event, json& parsed)` の形の関数を渡します。パーサーは次の 6 種類のイベントでこの関数を呼び `true` を返すとその要素を残し、`false` を返すと捨てます。

- `object_start`: `{` を読んだ。`depth` はそのオブジェクトの親の深さ。`parsed` は discarded。
- `key`: キーを読んだ。`depth` はそれを含むオブジェクトの深さ。`parsed` はキーの文字列。
- `object_end`: `}` を読んだ。`parsed` は完成したオブジェクト。
- `array_start`: `[` を読んだ。`parsed` は discarded。
- `array_end`: `]` を読んだ。`parsed` は完成した配列。
- `value`: 値を 1 つ読み終えた。`depth` はその値の深さ。

`{"name":"Berlin","location":[52.5,13.4]}` ならイベントは `object_start`（深さ 0）、`key`（深さ 1）、`value`（深さ 1）、`key`（深さ 1）、`array_start`（深さ 1）、`value`（深さ 2）が 2 回、`array_end`（深さ 1）、`object_end`（深さ 0）の順です。

`false` を返したときの扱いは場所で変わります。オブジェクトや配列の中ならその要素は最初から無かったことになります。入れ子の外（トップレベル）なら捨てた値は `null` になります。

```cpp
#include <print>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  const char* text = R"({
    "Image": {
      "Width": 800,
      "Title": "View",
      "Thumbnail": {"Url": "http://example.com/1", "Width": 100}
    }
  })";

  // "Thumbnail" というキーを持つ要素を、読み込みの途中で捨てる
  json::parser_callback_t cb = [](int /*depth*/, json::parse_event_t event,
                                  json& parsed) {
    // key イベントでは parsed にキーの文字列が入っている
    if (event == json::parse_event_t::key && parsed == json("Thumbnail")) {
      return false;  // キーを捨てると、対応する値ごと捨てられる
    }
    return true;     // それ以外は残す
  };

  json filtered = json::parse(text, cb);
  std::println("{}", filtered.dump());
}
```

```text title="実行結果（期待される出力。コンパイルしていない）"
{"Image":{"Title":"View","Width":800}}
```

### 巨大な配列を 1 要素ずつ処理する

トップレベルが巨大な配列のとき要素を処理してすぐに捨てれば、メモリの使用量が 1 要素分で済みます。配列の `array_start` と `array_end` は深さ 0、要素は深さ 1 です。

```cpp
std::ifstream input("large_array.json");

auto callback = [](int depth, json::parse_event_t event, json& parsed) -> bool {
  // 深さ 1 のオブジェクトが閉じた = 配列の要素が 1 つ完成した
  if (depth == 1 && event == json::parse_event_t::object_end) {
    HandleElement(parsed);  // 自分の関数。要素を使う（別のファイルに書くなど）
    return false;           // 捨てる。次の要素を読む前にメモリが解放される
  }
  return true;              // それ以外（トップレベルの配列自身）は残す
};

json::parse(input, callback);
```

要素が数値や文字列のときは `value` イベント（深さ 1）で同じことをします。

### 深さと重複キーの制限

ライブラリは入力の入れ子の深さを制限しません。コールバックは読み終わった内容を捨てることはできても、読んでいる途中で止めることはできません。ただし、例外を投げれば `parse` の外まで伝わるので、深さの上限はこう書けます。

```cpp
constexpr int kMaxDepth = 32;  // 一例。アプリの用途に合わせる

auto callback = [](int depth, json::parse_event_t /*event*/, json& /*parsed*/) {
  if (depth > kMaxDepth) {
    throw std::runtime_error("nesting too deep");  // parse の呼び出し元で catch する
  }
  return true;
};
```

重複したキーもコールバックで検出できます。JSON の仕様は重複キーの扱いを実装に任せていて、nlohmann/json ではパース後には 1 つのキーに 1 つの値しか残りません。そのため、`key` イベントで深さごとの「見たキー」の集合を持ちすでにあれば例外を投げます。公式ドキュメントのレシピでは `object_start`（親の深さ `depth` で呼ばれる）で `depth + 1` の集合を空にし、`key`（`depth + 1` で呼ばれる）で挿入に失敗したら例外にしています。深さが 1 ずれるのを間違えやすい所です。例外のメッセージには位置を入れられません（パーサーの内部だけが位置を持つため）。

## JSON Lines と複数の値が並んだ入力

ログや大量のレコードは 1 行に 1 つの JSON を書く **JSON Lines**（NDJSON とも）形式で保存されることがあります。この形式は UTF-8 で 1 行に 1 つの完全な値が入り改行（`\n`）で区切ります。`\r` は無視されるので `\r\n` でも読めます。

`parse` は 1 つの値しか受け付けないので、そのまま渡すとエラーになります。1 行ずつ `std::getline` で読んで行ごとに `parse` します。

```cpp
#include <fstream>
#include <print>
#include <string>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  std::ifstream input("log.jsonl");  // 1 行 1 レコードのファイル
  std::string line;
  while (std::getline(input, line)) {          // 末尾の改行は取り除かれる
    if (line.empty()) continue;                // 空行は読み飛ばす（足した処理）
    json record = json::parse(line);           // 1 行 = 1 つの完全な JSON
    std::println("{}", record.value("name", "?"));
  }
}
```

`operator>>` で `input >> j` と読むこともできます。この演算子は値を 1 つ読んで、その直後でストリームを止めます。後ろに別のデータがあっても文法エラーにはなりません。ただし、最後の値を読んだあとにもう一度読もうとして、読むものが無く `parse_error.101` になります。ループは空白を読み飛ばしてから、終端かどうかを調べて回します。

```cpp
json j;
// 先に空白を飛ばし、ストリームの終端なら抜ける
while (input >> std::ws && input.peek() != std::char_traits<char>::eof()) {
  input >> j;  // 値を 1 つ読む
  Use(j);
}
```

数値だけを `operator>>` で読むときは数値の直後に空白が必要です（数値はどこで終わるか分からないため）。`JSON_PRECISE_STREAM_POSITION` を `1` にするとこの制限がなくなって、ストリームも値の直後で止まるようになります（公式ドキュメントによると、4.0.0 で既定になる予定）。

## 信頼できない入力を読むとき

外部のサーバーから来た JSON やユーザーが自由に改造できるファイルを読むときの注意点を、公式ドキュメントの「Parsing untrusted input」から抜き出します。

1. **大きさは自分で制限する。** ライブラリは入力全体の大きさを制限しません。`parse` に渡す前にバイト数を確認します。
2. **深さも制限する。** パーサーは繰り返しで書かれていて、深い入力でもスタックは溢れません。しかしメモリは使い続けるので、深さのコールバック（前の節）で上限を決めます。`JSON_RECURSION_DEPTH_LIMIT`（既定 128）は `dump` などが再帰する深さに効くだけで、`parse` が受け付ける深さを制限するものではありません。小さいスタックのスレッドで使うときに下げる（最小 0）ためのものです。全翻訳単位で値をそろえます。
3. **インデントつきの出力は膨らむ。** `dump(2)` や `flatten()` のキーは深さに比例して長くなります。深い入力をログに整形して出すとログが巨大になります。
4. **UTF-8 の方針を決める。** 不正な UTF-8 は読み込み時に拒否されます。ただし、不正なバイト列を持つ `std::string` を自分で値に入れると、`dump` が `type_error.316` を投げます。`j.dump(-1, ' ', false, json::error_handler_t::replace)` のように不正なバイトの扱いを指定して書き出します。
5. **NUL バイトの扱い。** 既定では文字列の外にある NUL バイトが入力の終わりとして扱われ、その後ろが黙って無視されます。`JSON_STRICT_NUL_HANDLING` を `1` にすると `parse_error.101` で拒否します。
6. **重複キー。** 重複したキーはどちらの値が残るか決まっていません。エラーにしたいなら前の節のコールバックで検出します。
7. **数値。** `double` に収まらない `1E1000` は `out_of_range.406` で拒否されます。64 ビット整数に収まらない整数は `double` として保持され精度が落ちます。
8. **コメントと末尾カンマは既定のまま拒否しておく。** 厳密な JSON を要求できない事情があるときだけ許可します。
9. **JSON Pointer の添字を確かめる。** `const` でない `operator[]` と `unflatten()` は `/items/10000000` のような大きい添字に対して、その手前を `null` で埋めます。外から来た添字で書き込むとメモリを使い切られます。`contains` で確認してから `at` で読みます。

バイナリ形式（CBOR など）の読み込みにも注意があります。データが宣言する長さは信用されず読みながら少しずつ確保されます。`error_handler_t::strict` を `from_*` に渡すと不正な UTF-8 の文字列を拒否します。UBJSON の値を持たない型（`Z`・`T`・`F`）の配列は、`JSON_UBJSON_VALUELESS_ELEMENTS_PER_BYTE`（既定 4）で個数が制限されます。`ordered_json` へのバイナリ形式の読み込みはキーの数の 2 乗の時間がかかるので、信頼できない入力では `json` に読むか SAX で大きなオブジェクトを拒否します。

## 注意点（よくあるミス）

??? failure "コメントを許可して読んだのに、書き出すとコメントが消える"
    `ignore_comments` は読み込みだけの機能です。コメントは値として保持されないので、読み込んで `dump` し直すと人が書いたコメントは全部消えます。設定ファイルをアプリが書き換えて保存する設計のときは、コメントが消えることを利用者に伝えるかコメントを使わない形式にします。

??? failure "SAX のハンドラーが純粋仮想関数の未実装でコンパイルできない"
    `null()`・`boolean()` などのイベントの関数は、使わなくてもすべて実装する必要があります。使わない関数は `return true;` だけを書きます。`false` を返すとそこでパースが止まるので、返し忘れや `false` の書き間違いにも気をつけます。

??? failure "byte を 0 始まりだと思ってエラー位置がずれる"
    `parse_error::byte` は 1 始まりです。0 始まりの `start_pos()` と混ぜると、1 つずれます。また、列はバイトの数なので日本語を含む行では、エディターの表示と合いません。

## 関連ページ

- [nlohmann/json](nlohmann-json.md)
- [nlohmann/json の機能詳細（JSON Pointer・JSON Patch・バイナリ・自作型）](nlohmann-json-features.md)
- [simdjson](simdjson.md)（巨大な JSON を速く読む）
- [nlohmann/json 公式ドキュメント：Parsing](https://json.nlohmann.me/features/parsing/)
