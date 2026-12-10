---
title: Glaze（JSON・バイナリ・リフレクション）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze（JSON・バイナリ・リフレクション）

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/glaze.hpp>`
</div>

セーブデータ・ステージの設定・サーバーとのやり取りを C++ の構造体で持っているとします。これを JSON に書き出し、読み戻す処理をメンバーが増えるたびに手で直すのは面倒です。[nlohmann/json](nlohmann-json.md) なら `NLOHMANN_DEFINE_TYPE_INTRUSIVE` のようなマクロでメンバーを並べますし、[cereal](cereal.md) なら `serialize` 関数に同じ並びを書きます。メンバーの名前を 2 度書く手間が残ります。

**Glaze**（stephenberry/glaze）は、C++ の構造体をそのまま読み書きするライブラリです。コンパイル時のリフレクション（型の中身をコンパイル中に調べる仕組み）で、メンバーの名前と型を自動で取り出します。構造体の横にマクロもメタデータも書かずに `glz::write_json(obj)` と呼ぶだけで JSON になります。しかも速く公式の計測では nlohmann/json の十数倍です。JSON だけでなくバイナリの BEVE、CBOR、MessagePack、CSV、TOML、YAML など多くの形式を同じ書き方で扱えます。

このページは Glaze の入口です。導入、基本の読み書きリフレクションとメタデータ、エラー処理、型の対応を扱います。JSON の細かい機能は [Glaze：JSON の詳細](glaze-json.md)、メタデータとラッパーは [Glaze：リフレクションとラッパー](glaze-reflection.md)、JSON 以外の形式は [Glaze：ほかの形式](glaze-formats.md)、ネットワークと性能は [Glaze：RPC・HTTP・性能](glaze-network.md) に分けています。

!!! tip "ポイント"
    - 構造体（集成体）は何も書かなくても読み書きできる。名前はメンバー名から自動で取る。
    - 書き出しは `glz::write_json(obj)`、読み込みは `glz::read_json(obj, text)`。戻り値のエラーを必ず調べる。
    - キー名を変える・private を読み書きする・非集成体を扱うときだけ、`glz::meta<T>` を書く。
    - 読み込みは JSON に書かれていないメンバーを変えない。既存のオブジェクトへの部分更新に使える。
    - 既定では JSON にあって C++ に無いキーはエラーになる（`error_on_unknown_keys`）。
    - 入力は末尾が `'\0'` の `std::string` が一番速い。

!!! info "このページを読む前に"
    [nlohmann/json](nlohmann-json.md) で JSON の読み書きに慣れておくと、違いが分かりやすくなります。シリアライズの全体像は [シリアライズ（概要）](../../engine/serialization/index.md) にあります。

## 導入

### Visual Studio で導入する（最初に読む）

Visual Studio を使っているならここから読みます。ライブラリを入れる基本の手順は [Visual Studio：外部ライブラリの入れ方](../../vs/libraries.md) にまとめています。ここでは Glaze だけの部分を書きます。

Glaze は**ヘッダーだけのライブラリ**です。`.cpp` をビルドに足す必要も `.lib` をリンクする必要もありません。要件は C++23 です。公式の説明では MSVC は Visual Studio 2026（MSVC Build Tools 14.50 以降）で試験していて、Clang は 19 以降、GCC は 13 以降です。古い Visual Studio では動かない可能性があります。

=== "vcpkg"

    1. 初回だけ Developer PowerShell で `vcpkg integrate install` を実行する（[準備](../../vs/libraries.md#vcpkg)）
    2. ライブラリを入れる

        ```powershell
        vcpkg install glaze:x64-windows
        ```

        （マニフェスト モードなら `vcpkg.json` の `dependencies` に `"glaze"` を足す）
    3. プロジェクトのプロパティで、C/C++ → 言語 → C++ 言語標準を「ISO C++23 標準 (/std:c++23preview)」か、それ以降の選択肢にする
    4. C/C++ → コマンド ライン の「追加のオプション」に `/Zc:preprocessor` を足す
    5. `#include <glaze/glaze.hpp>` と書けば使える

=== "ファイルを置く"

    1. [リリースページ](https://github.com/stephenberry/glaze/releases) から zip を取り中の `include/glaze/` フォルダーを `third_party/glaze/` に置く（`third_party/glaze/glaze/glaze.hpp` の形になる）
    2. プロジェクトのプロパティを開き（[画面つきの手順](../../vs/include-dirs.md#additional)）、構成を すべての構成、プラットフォームを x64 にする
    3. C/C++ → 全般 → 追加のインクルード ディレクトリ に、`$(SolutionDir)third_party\glaze` を追加する
    4. C++ 言語標準を C++23 以降にして、追加のオプションに `/Zc:preprocessor` を足す
    5. `#include <glaze/glaze.hpp>` と書いてビルドする

!!! warning "/Zc:preprocessor を忘れない"
    公式は MSVC では標準に準拠したプリプロセッサーが必要だと書いています。フラグは `/Zc:preprocessor` です。付けないと Glaze のヘッダーの中のマクロがコンパイルエラーになります。Visual Studio ではプロジェクトのプロパティ → C/C++ → プリプロセッサ →「準拠したプリプロセッサを使用する」を「はい」にしても同じです。

vcpkg でどの版が入るかは vcpkg のポートの更新に依存します。この文書は公式リポジトリの最新版（v9.1.0 のドキュメント）を読んで書いていて、vcpkg で入る版とは違うことがあります。違う版のときは機能の一部が無い可能性があります。

### そのほかの方法（CMake など）

CMake なら FetchContent が公式の推奨です。本番では `GIT_TAG` にリリースのタグを固定します。

```cmake
include(FetchContent)

FetchContent_Declare(
  glaze
  GIT_REPOSITORY https://github.com/stephenberry/glaze.git
  GIT_TAG v9.1.0   # 公式は main も使うが、固定した版を勧める。最新版は Releases で確認する
  GIT_SHALLOW TRUE)
FetchContent_MakeAvailable(glaze)

target_link_libraries(my_game PRIVATE glaze::glaze)
if(MSVC)
  target_compile_options(my_game PRIVATE /Zc:preprocessor)  # MSVC では必須
endif()
```

Conan（`glaze/[>=5.0.0]` のように依存を書き `find_package(glaze REQUIRED)`）、build2（`depends: libglaze ^5.0.0`）、Arch Linux の `pacman -S glaze`、手動でのコピー（`include/` をインクルード パスに足す）でも使えます。公式は新規プロジェクトの雛形として [glaze_example](https://github.com/stephenberry/glaze_example) も案内しています。

CMake にはビルドの性質を変えるスイッチがあります。`FetchContent_MakeAvailable` の前に設定します。

- `glaze_DISABLE_SIMD_WHEN_SUPPORTED`: SIMD 命令を使う最適化を全部切ります。内部では `GLZ_DISABLE_SIMD` が定義されます。CMake を使わないなら Glaze のヘッダーより前に自分で `#define GLZ_DISABLE_SIMD` と書きます。
- `glaze_DISABLE_ALWAYS_INLINE`: 速さのために強制していたインライン化をやめます。主に**コンパイル時間**が短くなります。バイナリの大きさはあまり変わりません。小さくしたいときは `linear_search` や最適化レベルを使います（[Glaze：RPC・HTTP・性能](glaze-network.md)）。
- `glaze_ENABLE_REFLECTION26`: C++26 の P2996 リフレクションを使います（[Glaze：リフレクションとラッパー](glaze-reflection.md#p2996)）。

Glaze はコンパイラが定義するマクロでビルド先の CPU を調べて、SSE2 から AVX-512BW（x86-64）、NEON（ARM）、SIMD128（WebAssembly）までの最適化を自動で選びます。クロス コンパイルでもビルド先に合わせて選ばれます。実際に何を選んだかは `glz::simd_info` を JSON で書き出すと分かります。

```cpp
std::string report{};
std::ignore = glz::write_json(glz::simd_info, report);
// {"detected":"AVX512BW","utf8_validation":"AVX512BW","string_escape":"AVX2",
//  "float_write":"SSE4.1","structural_skip":"AVX512BW"}  ← 公式ドキュメントの出力例
```

### 動作環境

公式の説明では 64 ビットと 32 ビットの両方、リトル エンディアンとビッグ エンディアンの両方で試験されています。OS は Windows・Linux・macOS です。ライセンスは MIT で実行ファイルに埋め込まれた形での再配布には、著作権表示を付けなくてよいという例外が付いています。

## 全体像

Glaze が構造体を JSON にするまでの流れを図にします。名前を自動で取り出す所がほかのライブラリと違う点です。

<svg class="fig flow" viewBox="0 0 720 230" role="img" aria-label="構造体からコンパイル時リフレクションでメンバー名と型を取り出し、JSON やバイナリを書く流れ"><defs><marker id="glA" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">構造体 → リフレクション → 形式</text><rect x="16" y="52" width="150" height="56" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="91" y="72" text-anchor="middle" style="font-size:13px;font-weight:600">自分の構造体</text><text x="91" y="92" text-anchor="middle" style="font-size:11px">int hp; string name;</text><rect x="226" y="52" width="180" height="56" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="316" y="72" text-anchor="middle" style="font-size:13px;font-weight:600">コンパイル時リフレクション</text><text x="316" y="92" text-anchor="middle" style="font-size:11px">名前 "hp" と型 int を取り出す</text><rect x="466" y="40" width="110" height="34" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="521" y="60" text-anchor="middle" style="font-size:12px;font-weight:600">JSON</text><rect x="466" y="84" width="110" height="34" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="521" y="104" text-anchor="middle" style="font-size:12px;font-weight:600">BEVE（バイナリ）</text><rect x="596" y="40" width="110" height="34" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="651" y="60" text-anchor="middle" style="font-size:12px;font-weight:600">TOML / YAML</text><rect x="596" y="84" width="110" height="34" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="651" y="104" text-anchor="middle" style="font-size:12px;font-weight:600">CBOR / CSV ほか</text><line x1="166" y1="80" x2="226" y2="80" stroke="currentColor" stroke-width="2" marker-end="url(#glA)"/><line x1="406" y1="80" x2="466" y2="62" stroke="currentColor" stroke-width="2" marker-end="url(#glA)"/><line x1="406" y1="80" x2="466" y2="100" stroke="currentColor" stroke-width="2" marker-end="url(#glA)"/><text x="360" y="160" text-anchor="middle" style="font-size:12px">名前の取り出しはコンパイル中に終わる。実行時には、メモリ上のメンバーを直接読み書きするだけ。</text><text x="360" y="180" text-anchor="middle" style="font-size:12px">木（DOM）を作らないので、速く、メモリの確保も少ない。</text><text x="360" y="204" text-anchor="middle" style="font-size:12px">名前を変えたいときだけ glz::meta で指定する。</text></svg>

「直接読み書きする」の意味が、速さの理由です。nlohmann/json はいったん `json` という木を作ってから構造体へ移します。Glaze は文字を読みながら、そのままメンバーのメモリへ書き込みます。途中の木がないのでコピーとメモリ確保が減ります。

## 関数一覧

最初に使うものを呼ぶ順に並べます。詳しい説明は次の節にあります。

| 関数 | 何をする |
| --- | --- |
| [`glz::write_json`](#write_json) | 構造体を JSON にする |
| [`glz::read_json`](#read_json) | JSON を構造体に読む |
| [`glz::format_error`](#format_error) | エラーを位置つきの文章にする |
| [`glz::write_file_json`](#write_file_json) | JSON をファイルへ書く |
| [`glz::read_file_json`](#read_file_json) | ファイルから JSON を読む |
| [`glz::write`](#write_read_opts) | オプションを指定して書く |
| [`glz::read`](#write_read_opts) | オプションを指定して読む |
| [`glz::meta`](#meta) | 名前や型の扱いを指定する |
| [`glz::reflect`](#reflect) | コンパイル時にメンバーの数と名前を調べる |

## 最初の一歩

最初に書き出しと読み込みが 1 つのプログラムでつながった形を見ます。

```cpp
#include <iostream>
#include <string>
#include <vector>

#include <glaze/glaze.hpp>

// 何のメタデータも付けない、ただの構造体（集成体）
struct Player {
  std::string name = "no name";
  int level = 1;
  double hp = 100.0;
  std::vector<std::string> items{};
};

int main() {
  Player p{.name = "Alice", .level = 12, .hp = 87.5, .items = {"sword", "potion"}};

  // 書き出し。戻り値は std::expected<std::string, glz::error_ctx>
  // 失敗しないはずの書き出しなので、value_or で文字列だけ取り出す
  std::string json = glz::write_json(p).value_or("error");
  std::cout << json << '\n';

  // 読み込み。戻り値の error_ctx は、成功なら偽
  Player q{};
  glz::error_ctx ec = glz::read_json(q, json);
  if (ec) {
    // エラーが起きた場所を、元の文字列つきで説明する
    std::cout << glz::format_error(ec, json) << '\n';
    return 1;
  }
  std::cout << q.name << " Lv" << q.level << '\n';
}
```

```text title="出力（想定。コンパイルしていない）"
{"name":"Alice","level":12,"hp":87.5,"items":["sword","potion"]}
Alice Lv12
```

このコードは公式の例を元に書いたもので、このサイトでは**コンパイルしていません**。

構造体 `Player` には Glaze 向けの記述が 1 行もありません。それでも `name`・`level`・`hp`・`items` の 4 つのキーで書き出されます。コンパイラが構造体のメンバーの名前を教えてくれるからです。次の節で 1 つずつの関数を見ます。

## 関数の詳しい説明

### write_json {#write_json}

```cpp
// 1. 文字列を返す版（戻り値は std::expected）
auto glz::write_json(const T& value) -> glz::expected<std::string, glz::error_ctx>;

// 2. 自分のバッファへ書く版（戻り値はエラー情報）
glz::error_ctx glz::write_json(const T& value, auto& buffer);
```

構造体を JSON の文字列にします。2 つの形があります。公式は「バッファへ書く版が基本」と説明しています。

`value` は書き出したい値です。構造体だけでなく `std::vector<int>` や `std::map<std::string, int>` のような標準の入れ物もそのまま渡せます。`buffer` は書き込む先で普通は `std::string` です。`std::string` は足りなければ Glaze が自動で大きくします。

戻り値の `glz::error_ctx` は `if (ec)` で「エラーがあるか」を調べられる型です。`std::error_code` と同じ向きで**エラーがあれば真**です。書き出しの失敗はバッファが固定長で足りなかったときやユーザーが書いた変換関数が失敗したときなどに起きます。通常の `std::string` への書き出しではまず失敗しません。

```cpp
Player p{};
std::string buffer{};
if (auto ec = glz::write_json(p, buffer)) {
  // エラーの処理。ここに来るのは、まれ
}
// buffer に JSON が入っている
```

文字列を返す版は `value_or("error")` で取り出すと 1 行で書けます。失敗したときは `"error"` という文字列が返るので、本物の JSON と区別したいなら `has_value()` を調べます。

バッファを使い回す書き方が速さの面では有利です。毎フレーム JSON を書くようなとき（デバッグ表示など）は、`std::string` を変数として持っておいて、`clear()` してから書きます。メモリの確保が毎回は起きなくなります。

!!! note "書き出したバイト数"
    `std::string` のように大きさを変えられるバッファでは、書き終えたあとの `buffer.size()` が `ec.count`（書いたバイト数）と一致します。`std::array` のような固定長のバッファには書く前の中身を消す処理がなく、`ec.count` までが今回の出力です。その先の中身は公式は「不定」と書いています。

### read_json {#read_json}

```cpp
// 1. 既存のオブジェクトへ読む版
glz::error_ctx glz::read_json(T& value, const auto& buffer);

// 2. 新しい値を返す版
auto glz::read_json<T>(const auto& buffer) -> glz::expected<T, glz::error_ctx>;
```

JSON の文字列から構造体へ読み込みます。

1 つ目は既にある `value` へ書き込みます。**JSON に書かれていないメンバーは、書き換えません。** これが部分更新に使える性質です。たとえば、既定値を入れた設定の構造体にユーザーの設定ファイルを読み込むと書かれた項目だけが上書きされます。

```cpp
Player p{.name = "Default", .level = 0, .hp = 100.0};
glz::read_json(p, R"({"level": 25})");
// p.name は "Default" のまま。p.level だけが 25 になる
```

2 つ目は読み込んだ結果を `std::expected` に入れて返します。型を指定して呼びます。成功なら `result.value()` が値、失敗なら `result.error()` が `error_ctx` です。

```cpp
auto result = glz::read_json<Player>(text);
if (result) {
  const Player& p = result.value();
  // p を使う
} else {
  std::cout << glz::format_error(result, text) << '\n';
}
```

どちらを使うかは好みです。新しく作るなら 2 つ目が書きやすく、既存の構造体を更新するなら 1 つ目です。

読み込みは既定で**厳しめ**です。JSON にあって C++ の構造体に無いキーは、エラーになります（`error_on_unknown_keys` が真）。誤字を見つけやすい反面、サーバーが新しい項目を足すと古いクライアントが読めなくなります。無視したいときは `glz::read<glz::opts{.error_on_unknown_keys = false}>(...)` を使います（[オプション](#write_read_opts)）。

### format_error {#format_error}

```cpp
std::string glz::format_error(const glz::error_ctx& ec, const auto& buffer);
```

`error_ctx` を読む人向けの文章にします。第 2 引数に読んだ元の文字列を渡すとエラーの位置を示してくれます。たとえば、`{"Hello":"World"x, "color": "red"}` を読むと次のように出ます（公式の例）。

```text
1:17: expected_comma
   {"Hello":"World"x, "color": "red"}
                   ^
```

「1:17」は 1 行目の 17 文字目です。`expected_comma` がエラーの種類を表す `glz::error_code` の名前です。`^` の位置に不正な文字 `x` があります。元の文字列を渡さないと位置の表示がなくなります。

`read_json<T>` の戻り値（`expected`）をそのまま渡せる版もあります。また、書き出しの `error_ctx` も同じ関数で文章にできます。

### write_file_json / read_file_json {#write_file_json}

```cpp
auto ec = glz::write_file_json(obj, "./save.json", std::string{});
```

構造体をファイルへ書きます。第 3 引数の `std::string{}` は作業用のバッファです。Glaze はここへ JSON を書いてからファイルに書き出します。関数を何度も呼ぶなら同じ文字列変数を渡し続けると、確保を減らせます。

!!! warning "ファイル名は null 終端"
    公式はファイル名（第 2 引数）が null 終端でなければならないと注記しています。`const char*` や `std::string` を渡すなら問題ありませんが、`std::string_view` の切り出しを渡すと危険です。

### read_file_json {#read_file_json}

```cpp
auto ec = glz::read_file_json(obj, "./save.json", std::string{});
if (ec) {
  // ファイルが無い・読めない・JSON が壊れている、のどれか
}
```

ファイルを読み込んで構造体へ入れます。第 3 引数はファイルの中身を一時的に置く作業用のバッファです。ファイルが開けないときは `ec` に `file_open_failure` などのエラーが入ります。

ファイルのパスの文字コードは Windows で日本語を含むときに注意が要ります。Glaze のドキュメントではこれは取り上げられていません。UTF-8 を前提にした書き方は[文字コード](../../encoding/index.md) を見てください。

### write / read（オプションの指定） {#write_read_opts}

```cpp
glz::write<glz::opts{.prettify = true}>(obj, buffer);
glz::read <glz::opts{.error_on_unknown_keys = false}>(obj, buffer);
```

`write_json` や `read_json` は `glz::write<glz::opts{}>` と `glz::read<glz::opts{}>` に形式（JSON）を決めた簡易版です。オプションを変えたいときは `write` と `read` を直接呼びます。オプションは**コンパイル時の定数**として、テンプレート引数で渡します。`glz::opts` の中身（`.prettify = true` のような指定）で、動作が決まります。

よく使うオプションをまとめます（全部の一覧は [Glaze：JSON の詳細](glaze-json.md#options) にあります）。

- `error_on_unknown_keys`（既定は真）: JSON に C++ に無いキーがあると、エラーにします。偽にすると読み飛ばします。
- `error_on_missing_keys`（既定は偽）: C++ のメンバーのうち JSON に無いものがあるとエラーにします。必須の項目を調べたいときに使います。
- `skip_null_members`（既定は真）: `std::optional` などが空のときキーごと書き出しません。
- `prettify`（既定は偽）: 人が読みやすい形（改行と字下げ）で書きます。
- `minified`（既定は偽）: 入力に余分な空白が無いと保証して、読み込みを少し速くします。空白のある入力は失敗します。
- `comments`（既定は偽）: `//` と `/* */` のコメントを読み飛ばします（JSONC）。
- `null_terminated`（既定は真）: 入力が `'\0'` で終わっていると仮定します。
- `partial_read`（既定は偽）: 一番深い構造のオブジェクトを読み終えたら、残りを読まずに終わります。

`glz::opts` に無い設定（字下げの幅など）は `glz::opts` を継承した自分の構造体に足して使います。

```cpp
struct indent2 : glz::opts {
  uint8_t indentation_width = 2;  // 字下げを 2 文字にする（既定は 3）
};
glz::write<indent2{.prettify = true}>(obj, buffer);
```

継承した構造体の変数は `constexpr` で使えるようにリテラル型にします。メンバーに `std::string` などを持たせないでください。

## リフレクションとメタデータ

### 何も書かないで済む範囲

メンバーの名前と型が分かれば読み書きできるので、**集成体（aggregate）**の構造体は、何も書かずに扱えます。集成体とはコンストラクターを自分で書いておらずすべてのメンバーが public で、基底クラスや仮想関数がない構造体です。ゲームのデータ（`struct Item { int id; std::string name; }` のようなもの）は、ほとんどが当てはまります。

入れ子になった構造体も標準の入れ物（`std::vector`・`std::map`・`std::array`・`std::optional` など）もそのまま使えます。

```cpp
struct Address {
  std::string street;
  std::string city;
  int zip_code;
};

struct Employee {
  std::string name;
  int employee_id;
  Address address;                          // 入れ子の構造体
  std::optional<std::string> department;    // 空なら、キーごと書かれない
  std::map<std::string, int> skills_rating; // JSON のオブジェクトになる
};
// 追加のコードは要らない
```

### glz::meta でキー名を変える {#meta}

JSON のキー名を C++ のメンバー名と変えたいときがあります。たとえば、サーバーの仕様が `product_name` のように下線区切りで、C++ のコードは別の流儀のときです。`glz::meta` をその型に対して特殊化します。

```cpp
struct Product {
  int id;
  std::string name;
  double price;
};

template <>
struct glz::meta<Product> {
  using T = Product;  // 以降の &T::id を短く書くための別名
  static constexpr auto value = glz::object(
      "product_id", &T::id,        // キー名, メンバーへのポインター の組を並べる
      "product_name", &T::name,
      "unit_price", &T::price);
};
// {"product_id":123,"product_name":"Widget","unit_price":9.99}
```

`glz::meta<T>` は構造体の**外**に書く特殊化です。`value` という名前の `static constexpr` 変数に `glz::object(...)` の結果を入れます。キー名の文字列は**省略できます**。省略した項目にはメンバーの名前が自動で使われます。

```cpp
static constexpr auto value = glz::object(
    &T::id,                    // キー名は "id" になる
    "product_name", &T::name,  // 指定した名前が使われる
    &T::price);
```

名前の指定が必須なのは次の 3 つです。メンバーに名前が付けられないため、自動では決まりません。

- `static constexpr` のメンバー変数
- ラッパー（`glz::custom`・`glz::hide` など。[Glaze：リフレクションとラッパー](glaze-reflection.md#wrappers)）
- ラムダ式

`glz::meta` はクラスの内側に `struct glaze { ... }` として書く方法もあります。クラスを変更できるときはメタデータが型のすぐ近くにあって、見失いません。

```cpp
struct Product {
  int id = 0;
  std::string name{};
  double price = 0.0;

  struct glaze {                       // 名前は glaze と決まっている
    using T = Product;
    static constexpr auto value = glz::object(&T::id, &T::name, &T::price);
  };
};
```

`glz::meta` を書いた型は**その `value` に並べたメンバーだけ**が読み書きの対象になります。つまり、並べなかったメンバーは出力されず入力にも現れないものとして扱われます。そのため、メンバーを後から足したときにメタデータにも足し忘れると、そのメンバーは静かに無視されます。足し忘れを避けたいなら一部だけ追加する `glz::meta<T>::modify`（[Glaze：リフレクションとラッパー](glaze-reflection.md#modify)）が向いています。

### 非集成体と private メンバー

コンストラクターを持つクラスや private のメンバーは、自動の取り出しができません。`glz::meta` に `value` を書きます。private のメンバーには `glz::meta<T>` を `friend` にして、アクセスを許します。

```cpp
class Wallet {
 private:
  double cash_ = 22.0;
  std::string currency_ = "$";

  friend struct glz::meta<Wallet>;  // meta が private に触れるようにする
};

template <>
struct glz::meta<Wallet> {
  using T = Wallet;
  // private のメンバーへのポインターは、friend の中でだけ書ける
  static constexpr auto value = glz::object("cash", &T::cash_, "currency", &T::currency_);
};
// 公式の例では {"cash":22,"currency":"$"} のように書き出される
```

この例では名前を指定しました。名前を省略するとメンバー名の `cash_`（末尾の下線つき）がそのままキーになります。

### glz::reflect と for_each_field {#reflect}

リフレクションの結果は自分のコードからも調べられます。公式は `glz::reflect<T>` の次の 2 つが仕様として固まっていて、変わりにくいと書いています。

```cpp
struct my_struct { int i = 287; double d = 3.14; std::string hello = "Hello World"; };

static_assert(glz::reflect<my_struct>::size == 3);       // メンバーの数
static_assert(glz::reflect<my_struct>::keys[0] == "i");  // 0 番目のキー名
```

`glz::for_each_field` は構造体の全メンバーに順番に関数を適用します。メンバーの型が違ってもジェネリック ラムダで受けられます。

```cpp
struct test_type {
  int32_t int1{};
  int64_t int2{};
};

test_type var{42, 43};
glz::for_each_field(var, [](auto& field) {
  field += 1;  // 各メンバーを 1 ずつ増やす。型が違っても同じ式で書ける
});
// var.int1 == 43, var.int2 == 44
```

デバッグ表示、全メンバーの初期化、エディターの自動生成などに使えます。

## 型の対応

JSON の配列として扱われる型は次のとおりです。標準のインターフェース（`begin`・`end`・`push_back` など）を満たす自作の入れ物も対応します。

- `glz::array`（コンパイル時の型が混ざった配列）、`std::tuple`
- `std::array`、`std::vector`、`std::deque`、`std::list`、`std::forward_list`
- `std::span`、`std::set`、`std::unordered_set`

JSON のオブジェクトとして扱われる型は、`glz::object`（コンパイル時のオブジェクト）、`std::map`、`std::unordered_map`、`std::pair` です。Glaze は JSON のオブジェクトを順序のない対応表として扱います。そのため、JSON のキーの並びは C++ のメンバーの宣言順と一致していなくても読めます。

`std::pair` はキーと値が 1 組のオブジェクトとして書かれます。`std::vector<std::pair<K, V>>` のように pair の配列を書くと 1 つのオブジェクトにまとめて書かれます。これが不要ならオプションの `concatenate = false` を指定します。

null になり得る型（`std::unique_ptr`・`std::shared_ptr`・`std::optional`）は、JSON の `null` に対応します。書き出しでは空のものは既定でキーごと省かれます。読み込みでは `null` なら空にし値があれば確保して入れます。

```cpp
std::unique_ptr<int> ptr{};
std::string buffer{};
glz::write_json(ptr, buffer);      // "null"
glz::read_json(ptr, "5");          // ptr が確保されて *ptr == 5
glz::read_json(ptr, "null");       // ptr が空に戻る
```

列挙型は既定では**整数**で書かれます。文字列にしたいときは `glz::meta` に `glz::enumerate` を書きます。

```cpp
enum class Color { Red, Green, Blue };

template <>
struct glz::meta<Color> {
  using enum Color;  // 以降、Red と書くだけで Color::Red になる
  static constexpr auto value = glz::enumerate(Red, Green, Blue);
};

std::string s = glz::write_json(Color::Red).value_or("error");  // "\"Red\""
```

列挙型の名前を自動で出すには magic_enum などを使う方法があります（[Glaze：リフレクションとラッパー](glaze-reflection.md#enum)）。名前のない整数値（`static_cast<Status>(7)` など）を `glz::enumerate` を登録した列挙型として書こうとすると、`unexpected_enum` のエラーになります。読み込みは登録された名前しか受け付けないからです。

`std::variant` は中身の型を見分けて読み書きします。見分け方（`"type"` のようなタグのキーを使う方法など）は、[Glaze：リフレクションとラッパー](glaze-reflection.md#variant) で扱います。

## エラー処理

Glaze は**例外を使いません**（`-fno-exceptions` でもコンパイルできます）。失敗は戻り値のエラーコードで返ります。公式は信頼できない入力（ネットワークから来たメッセージなど）でも安全に使えるように作られていると述べています。エラーが起きるとすぐに読み込みを打ち切って戻ります。

### error_ctx の中身

読み込みと書き出しの戻り値は `glz::error_ctx` です。

- `if (ec)` はエラーがあれば真。
- `ec.ec` は `glz::error_code`（`expected_comma`・`unknown_key`・`file_open_failure` など）。
- `ec.count` は処理したバイト数。エラーのときはエラーが起きた位置を指します。
- `glz::format_error(ec, buffer)` で位置つきの文章にできる。

読み込みが成功したとき `ec.count` は「読み終えたバイト数」になります。バッファに複数の JSON が並んでいるとき残りを続けて読むのに使えます。

```cpp
std::string buffer = R"({"name":"Alice","level":30})";
Player p{};
auto ec = glz::read_json(p, buffer);
if (!ec) {
  size_t consumed = ec.count;  // 読んだバイト数（この例では 27）
  std::string_view rest = std::string_view(buffer).substr(consumed);  // 残りの部分
}
```

JSON の書式が正しくても、**値の型が違う**ときはエラーになります。`{"name":"test","level":"not_a_number"}` のように数値の所に文字列が来ると、読み込みは失敗して `format_error` が位置を指します。

### 例外を使いたいとき

例外のほうが書きやすい場面（テストコードや起動時の設定の読み込みなど）のために、`glaze_exceptions.hpp` というヘッダーが用意されています。失敗したら例外を投げる版の関数が、名前空間 `glz::ex` に入っています。`-fno-exceptions` を指定するとこのヘッダーは無効になります。

```cpp
std::string buffer = R"({"name":"Alice","level":30})";
Player p{};
glz::ex::read_json(p, buffer);  // 読み込みに失敗すると例外が投げられる（戻り値は調べなくてよい）
```

## 入力バッファと null 終端

JSON の読み込みで速さと正しさに関係するのが、**入力の末尾が `'\0'` かどうか**です。オプションの `null_terminated` は既定で真です。このとき Glaze は入力の終わりの 1 バイト先（`data()[size()]`）が `'\0'` であることを当てにして、終わりのチェックを省きます。

`std::string` はこの条件を満たします。`const std::string&` や `std::string` 全体を指す `std::string_view` も同じ速さです。**注意が要るのは `std::string_view` が別の長い文字列の一部分だけを指しているとき**です。見かけ上の終わりの先が `'\0'` ではなく、続きの文字になっています。Glaze はその続きを読んでしまい**エラーを出さずに誤った値を返す**ことがあります。

```cpp
std::string all = R"({"x":1} {"x":2})";
std::string_view first = std::string_view(all).substr(0, 7);  // 前半だけ見せる。終端ではない

// 終端がないバッファは、null_terminated を偽にして読む（少し遅くなる）
constexpr glz::opts options{.null_terminated = false};
auto ec = glz::read<options>(value, first);
```

`std::vector<char>` のように自分で終端を持たない入れ物は、Glaze が自動で境界のチェックありで読みます（少し遅くなります）。BEVE・CBOR・CSV は終端が不要で、速さも変わりません。

`glz::read` には `is_padded` というオプションもあります。入力の後ろに `glz::padding_bytes`（16 バイト）の読めるメモリが続くことを約束して、境界のチェックをさらに省きます。約束が守られないと**未定義動作**になります。自分で確保したバッファにだけ使います（[Glaze：RPC・HTTP・性能](glaze-network.md)）。

## 固定長のバッファへ書く

`std::array<char, N>` のような大きくならないバッファにも書けます。足りなければ `buffer_overflow` のエラーになります。そのとき `ec.count` は失敗するまでに書いたバイト数で、必要な大きさの下限です。途中で切れた出力は JSON として正しくないので、送信も読み戻しもしないでください。必要な大きさを知りたいなら文字列を返す版（`write_json(obj)`）で書いて、`size()` を見ます。

```cpp
std::array<char, 1024> buffer;
auto ec = glz::write_json(my_obj, buffer);
if (ec) {
  if (ec.ec == glz::error_code::buffer_overflow) {
    // バッファが小さすぎた。ec.count は、そこまでに書いたバイト数
  }
  return;
}
// 成功。ec.count が書いたバイト数
std::string_view json(buffer.data(), ec.count);
```

固定長のバッファ（`char[N]`・`std::array`・`std::span`）は**512 バイト以上**にするよう公式は求めています。書き込みの途中で内部の余白を使うため、それより小さいと出力が収まるはずでも `buffer_overflow` になることがあります。非常に小さい出力だけが要る場面では `std::string` に書いてから複製します。`char*`（生のポインター）に渡すと境界のチェックなしで書きます。呼ぶ側が十分な大きさを保証します（DMA のバッファなどが例です）。

書き出しの `error_ctx` は成功でも `count` に**書いたバイト数**が入ります。固定長のバッファではこれが JSON の長さです。十分な大きさがあると分かっているなら `assume_sufficient_buffer` というオプションで、境界のチェックを省けます（呼ぶ側が保証する責任を持ちます）。

## ゲームでの使いどころ

**セーブデータ**: 進行状況の構造体をそのまま JSON で保存できます。読み込みは「書かれた項目だけを更新する」ので、新しい版で項目が増えたゲームが、古いセーブを読んでも足りない項目は既定値のままになります。逆に、古い版のゲームが新しいセーブを読むと未知のキーでエラーになるので、`error_on_unknown_keys = false` にしておくのが無難です。

**設定ファイルとデータ駆動**: 敵のパラメーターやステージの配置は、人が JSON で編集できる形が便利です。`glz::read_jsonc`（コメントつき）で読むと設定の意味をファイルの中に書けます。

**ネットワーク**: サーバーとのやり取りが JSON なら構造体 1 つで送受信できます。信頼できない入力でも安全に読める設計ですが、巨大な文字列や配列でメモリを使い切られないようにサイズの上限を決めておきます（[Glaze：RPC・HTTP・性能](glaze-network.md#security)）。

**速さが要る所**: 毎フレーム大量のデータを出し入れするなら JSON ではなくバイナリの BEVE を使います（[Glaze：ほかの形式](glaze-formats.md#beve)）。同じ書き方のまま形式だけ変えられます。

## よくあるミス

??? failure "コンパイルが通らない（MSVC）"
    **原因**: `/Zc:preprocessor` が付いていない。または、C++ の標準が C++20 以前になっている。
    **対処**: プロジェクトのプロパティで、C++ 言語標準を C++23 以降にして、`/Zc:preprocessor` を足します。

??? failure "unknown_key のエラーで読めない"
    **原因**: JSON にあって、C++ の構造体に無いキーがある。既定はこれをエラーにする。
    **対処**: 構造体にメンバーを足すか `error_on_unknown_keys = false` で読む。キーだけ受けて捨てたいなら `glz::skip`（[Glaze：JSON の詳細](glaze-json.md#skip)）を使います。

??? failure "メンバーが出力されない・読まれない"
    **原因**: `glz::meta` の `value` に並べ忘れたメンバーがある。または、`std::optional` が空で `skip_null_members` が既定の真になっている。
    **対処**: メタデータの並びを見直す。空でもキーを出したいなら `skip_null_members = false` で書く。

??? failure "std::string_view から読むと変な値になる"
    **原因**: 終端がない `std::string_view`（長い文字列の一部分）を `null_terminated` が既定の真のまま読んだ。
    **対処**: `null_terminated = false` で読む。または、`std::string` に入れてから読む。

??? failure "書いた JSON が、読み戻せない"
    **原因**: `std::string` に UTF-8 として正しくないバイトが入っていた。Glaze は書き出し時には検査しないが、読み込み時には UTF-8 を検査する（`invalid_utf8`）。
    **対処**: 文字列を UTF-8 に統一する（[文字コード](../../encoding/index.md)）。

??? failure "private のメンバーが読み書きされない"
    **原因**: 自動のリフレクションは、private のメンバーに触れない。
    **対処**: クラスに `friend struct glz::meta<T>;` を足し、`glz::meta<T>` に `value` を書く。

## 類似ライブラリとの使い分け

[nlohmann/json](nlohmann-json.md) は JSON を木として操作する書き方が得意です。構造が決まっていないデータをその場で組み立てるときに向いています。Glaze は構造体が先にあるときに強く、書き出しと読み込みの速さが違います。構造のない JSON も `glz::generic`（[Glaze：JSON の詳細](glaze-json.md#generic)）で扱えます。

[simdjson](simdjson.md) は読み込みだけに特化しています。Glaze の公式の計測ではキーが期待した順序で並んでいる JSON では同程度の速さですが、キーの順序が違うと simdjson は大きく遅くなり Glaze は影響を受けにくいとされています（README の ABC テスト）。数字は公式のものを参考にします。自分のデータで測ってください。

[cereal](cereal.md) と [zpp_bits](zpp-bits.md) は、バイナリが中心です。Glaze は JSON も BEVE（バイナリ）も同じ API で扱え形式を切り替えやすいのが特徴です。

## これだけ覚える

- 集成体の構造体は何も書かずに `glz::write_json` と `glz::read_json` で読み書きできる。
- 戻り値の `error_ctx` を必ず調べて、失敗したら `format_error` で位置を表示する。
- キー名の変更・private・非集成体は、`glz::meta<T>` の `value` に `glz::object(...)` を書く。
- 読み込みは JSON に無いメンバーを変えない。未知のキーは既定でエラー。
- 入力は `std::string`（終端あり）。終端がない所は `null_terminated = false`。
- MSVC は C++23 と `/Zc:preprocessor` が必要。

## 関連ページ

- [Glaze：JSON の詳細](glaze-json.md)
- [Glaze：リフレクションとラッパー](glaze-reflection.md)
- [Glaze：ほかの形式](glaze-formats.md)
- [Glaze：RPC・HTTP・性能](glaze-network.md)
- [nlohmann/json](nlohmann-json.md)
- [simdjson](simdjson.md)
- [cereal](cereal.md)

## 参考資料

このページは Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>、v9.1.0 の時点）の次の文書を読んで書きました。

- `README.md`: 全体、性能表、導入、メタデータ、エラー処理、null 終端、型の対応
- `docs/installation.md`: 動作環境、CMake のオプション、導入の方法
- `docs/quick-start.md`、`docs/json.md`、`docs/options.md`: 基本の使い方、JSON、オプション

公式の `docs/exceptions.md`・`docs/FAQ.md`・`docs/writing.md` も読みました。`docs/building-shared-libraries.md` はこのページでは解説していません。サンプルコードは公式の例を参考に書いたもので、**このサイトではコンパイルしていません**。vcpkg でインストールされる版は、公式の最新版と違うことがあります。性能の数字は公式 README の値で、手元で測ったものではありません。
