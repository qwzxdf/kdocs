---
title: nlohmann/json（JSON・定番）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# nlohmann/json（JSON・定番）

<div class="page-badges" markdown>
<span class="rank rank-must">必須</span>
<span class="perf perf-2">△ やや重い</span>
<span class="ver ver-11">C++11〜</span>
`#include <nlohmann/json.hpp>`
</div>

**nlohmann/json** は、C++ で JSON を扱うライブラリの中で一番有名で、一番書きやすいライブラリです。`json j; j["hp"] = 100;` のように、まるで Python や JavaScript の辞書のように JSON を読み書きできます。ヘッダ 1 つで使えて、`std::vector` や `std::map` などの STL の型をそのまま JSON にでき、自作の構造体もマクロ 1 行で JSON と相互変換できます。速さは JSON ライブラリの中では遅い方ですが、ゲームの設定ファイル・セーブデータ・ステージデータ程度なら全く問題になりません。「C++ で JSON を使うなら、まずこれ」という定番です。

!!! tip "ポイント"
    - <strong>JSON はまずこれ。</strong> 読み書き両方でき、STL の型と自作の構造体をほぼ自動で変換できる。
    - 自作の構造体は **`NLOHMANN_DEFINE_TYPE_NON_INTRUSIVE_WITH_DEFAULT`** マクロ 1 行で対応させる（キーが無くても落ちない）。
    - 読み込みは `json::parse`、書き出しは `dump(2)`（2 は字下げの幅）。
    - 値を取るときは、無いかもしれないキーには `value("key", デフォルト)`、必ずあるキーには `at("key")`。`[]` で読むのは危ない。
    - エラーは例外で来る。ファイルを読む処理は `try` / `catch (const json::exception&)` で囲む。
    - 大量の JSON を速く読みたいときだけ [simdjson](simdjson.md) を検討する。

!!! info "このページを読む前に"
    [シリアライズの概要](../../engine/serialization/index.md) を先に読むと、なぜ JSON を使うのかが分かります。例外については [標準の例外](../../stl/support/exceptions.md)、STL の型は [vector](../../stl/containers/vector.md) と [map](../../stl/containers/map.md) を見てください。

## 導入

### Visual Studio で導入する（最初に読む）

Visual Studio を使っているなら、ここから読みます。ライブラリを入れる基本の手順は [Visual Studio：外部ライブラリの入れ方](../../vs/libraries.md) にまとめています。ここでは nlohmann/json だけの部分を書きます。

=== "ファイルを置く"

    1. [リリースページ](https://github.com/nlohmann/json/releases) から **`json.hpp`**（1 ファイル）をダウンロードして、`third_party/nlohmann/json.hpp` に置く
    2. プロジェクトのプロパティを開き（[画面つきの手順](../../vs/include-dirs.md#additional)）、構成を すべての構成、プラットフォームを x64 にする
    3. C/C++ → 全般 → 追加のインクルード ディレクトリ に、`$(SolutionDir)third_party` を追加する
    4. `#include <nlohmann/json.hpp>` と書いてビルドする

=== "vcpkg"

    1. 初回だけ、Developer PowerShell で `vcpkg integrate install` を実行する（[準備](../../vs/libraries.md#vcpkg)）
    2. ライブラリを入れる

        ```powershell
        vcpkg install nlohmann-json:x64-windows
        ```

        （マニフェスト モードなら、`vcpkg.json` の `dependencies` に `"nlohmann-json"` を足す）
    3. プロジェクトには何も設定せずに、`#include <nlohmann/json.hpp>` と書けば使える

!!! note "C++ の設定"
    C++11 以上で動きます（このサイトの設定の C++23 で問題ありません）。

### そのほかの方法（CMake など）

ヘッダオンリー（`.hpp` を include するだけ）なので、ビルドの設定はとても簡単です。どれか 1 つの方法で入れます。

=== "vcpkg"

    ```text
    vcpkg install nlohmann-json
    ```

    ```cmake
    find_package(nlohmann_json CONFIG REQUIRED)
    target_link_libraries(my_game PRIVATE nlohmann_json::nlohmann_json)
    ```

=== "CMake FetchContent"

    ```cmake
    include(FetchContent)
    FetchContent_Declare(
      json
      URL https://github.com/nlohmann/json/releases/download/v3.12.0/json.tar.xz)
    FetchContent_MakeAvailable(json)
    target_link_libraries(my_game PRIVATE nlohmann_json::nlohmann_json)
    ```

=== "ヘッダを直接置く"

    [リリースページ](https://github.com/nlohmann/json/releases) から `json.hpp` を 1 つダウンロードして、プロジェクトの `include/nlohmann/json.hpp` に置きます。Visual Studio のプロジェクトでも、インクルードディレクトリを追加するだけで使えます。

!!! note "コンパイル時間に注意"
    `json.hpp` はとても大きい（約 2 万 5 千行）ので、たくさんの `.cpp` で include するとビルドが遅くなります。ヘッダ（`.h`）では `#include <nlohmann/json_fwd.hpp>`（前方宣言だけの軽いヘッダ）を使い、`.cpp` でだけ本体を include すると速くなります。

### ヘッダーの構成と CMake の詳しい設定（公式の Integration）

公式の Integration のページを読んで、上の導入で触れなかった所を足します。まず、ヘッダーの扱いです。必須なのは `json.hpp` の 1 ファイルだけです。リリースページの `json.hpp` は 1 ファイルにまとめた（amalgamated）版で、`#include <nlohmann/json.hpp>` と書けるように、`nlohmann` という名前のフォルダーの中に置きます。たとえば `third_party/nlohmann/json.hpp` に置いて、インクルード パスに `third_party` を指定します。フォルダー名を変えると include の行が通らなくなります。

同じ `nlohmann` フォルダーに置いておくと便利な、省略可能なヘッダーが 3 つあります。

- `json_fwd.hpp` は前方宣言だけのヘッダーで、自分のヘッダーに `json` の型名だけ出したいときに使います。本体を include せずに済むので、コンパイル時間が縮みます
- `json_literals.hpp` は `_json` リテラルを定義します。`JSON_NO_AUTOMATIC_UDLS` を定義してリテラルの自動読み込みを切ったときに、必要な所だけで include します
- `json_view.hpp` は、読み取り専用で所有しない文書と参照の型（後述）を定義します

リポジトリの `include/` の中から一部のファイルだけをコピーするのはやめてください。ヘッダー同士が互いに include しているので、途中のファイルが欠けると、ビルドが通りません。

コンパイラは通るのに IDE だけが「ファイルが開けない」と赤線を出すことがあります。これはビルドのインクルード パスと、IDE（または言語サーバー）が見ているパスが別だからです。ビルドには影響しないので、同じフォルダーを IDE 側にも登録すれば消えます。Visual Studio なら、プロジェクトの「追加のインクルード ディレクトリ」を直せば両方に効きます。

#### CMake で使う

どの方法でも、最後にできるのは `nlohmann_json::nlohmann_json` という INTERFACE ターゲット 1 つです。これにリンクすると、インクルード パスと C++11 の要求が付きます。

すでに入っているライブラリを使うなら、`find_package` です。`3.12.0` のようにバージョンを書くと、それ以上の版を探します。

```cmake
cmake_minimum_required(VERSION 3.5)
project(ExampleProject LANGUAGES CXX)

# 入っている nlohmann_json を探す。無ければ configure の時点でエラーにする（REQUIRED）
find_package(nlohmann_json 3.12.0 REQUIRED)

add_executable(example example.cpp)
# ヘッダーだけなので PRIVATE でよい（公開ヘッダーに json を出すなら PUBLIC）
target_link_libraries(example PRIVATE nlohmann_json::nlohmann_json)
```

ソースの一式をプロジェクトの中に置くなら、`add_subdirectory` です。自分のプロジェクトの中だけで使い、他へインストールしない場合は、`JSON_Install` を `OFF` にしておくと、余計なインストール規則が増えません。

```cmake
set(JSON_Install OFF CACHE INTERNAL "")  # 組み込みで使うだけなので install 規則は要らない
add_subdirectory(nlohmann_json)          # 一式のコピーが置いてあるフォルダー
target_link_libraries(example PRIVATE nlohmann_json::nlohmann_json)
```

`include(nlohmann_json/CMakeLists.txt)` と書くのはやめます。他のプロジェクトの CMakeLists を `include` で取り込むと、変数や相対パスが混ざって、ビルドが壊れるからです。

ダウンロードを configure の時点にまかせるなら、CMake 3.14 以降の `FetchContent` です。公式はリリースの `json.tar.xz` を URL で指定する形を勧めています（Git リポジトリごと取ると大きいため）。`json.tar.xz` には `tests` フォルダーが入っていないので、テストのビルドは自動で切れます。

外部のインストールと組み込みを切り替えたい場合は、`option(EXAMPLE_USE_EXTERNAL_JSON ... OFF)` のようなオプションを 1 つ用意して、`find_package` と `add_subdirectory` を `if` で切り替えます。どちらの場合も同じ `nlohmann_json::nlohmann_json` ができるので、使う側の `target_link_libraries` は変えなくて済みます。

`add_subdirectory` と `FetchContent` のときだけ効く CMake オプションを、効果ごとに説明します。インストール済みのパッケージでは、オプションの値がインストール時に固定されています。

- `JSON_MultipleHeaders`（既定 ON）は、1 ファイルにまとめた版ではなく、分割されたヘッダーを使います。
- `JSON_ImplicitConversions`（既定 ON）は `JSON_USE_IMPLICIT_CONVERSIONS` に対応します。OFF にすると `int x = j;` のような暗黙の変換が通らなくなり、`get<T>()` を書く必要があります。公式は、次のメジャー版でこれを既定で OFF にする予定です。
- `JSON_Diagnostics` と `JSON_Diagnostic_Positions` は、例外のメッセージにパスや位置を足す診断を有効にします。
- `JSON_DisableEnumSerialization` は、enum を整数として自動で JSON にする挙動を切ります。enum は文字列で保存したいので、自分の変換だけを使いたいときに有効です。
- `JSON_StrictBinaryUTF8` は、CBOR・UBJSON・BJData・BSON の書き出しで UTF-8 を検証します。
- `JSON_StrictNulHandling` は、入力に NUL バイトがあったとき、そこで入力が終わったことにせず、エラーにします（後述の FAQ）。
- `JSON_SystemInclude` は、インクルード ディレクトリに `SYSTEM` を付けます。Clang-Tidy などが、ライブラリの中の警告を出さなくなります。
- `JSON_Install` は、上のとおりです。トップのプロジェクトのときだけ既定 ON で、CMake のターゲットと pkg-config のファイルを入れます。
- `JSON_BuildTests` はユニット テストを作ります。自分のゲームに組み込むだけなら関係ありません。

ただし `JSON_Diagnostics` は、Homebrew や vcpkg で入れた既製のパッケージには効きません。値がエクスポートされたターゲット ファイルに固定されるからです。診断を付けたいときは、`find_package` のあとで、インポートしたターゲットの定義を上書きします。

```cmake
find_package(nlohmann_json REQUIRED)
# 既製のパッケージには JSON_Diagnostics が効かないので、ターゲットの定義を直接上書きする
set_target_properties(nlohmann_json::nlohmann_json PROPERTIES
    INTERFACE_COMPILE_DEFINITIONS "JSON_DIAGNOSTICS=1")
```

この方法は、そのターゲットを使うのが自分のプロジェクトだけのときに限ります。依存関係のあちこちが違う値を設定していると、`"JSON_DIAGNOSTICS" redefined` というコンパイル エラーになります。

C++20 のモジュールとして使う実験的な機能もあります（`NLOHMANN_JSON_BUILD_MODULES`、CMake 3.28 以降）。このとき、リンクするのは `nlohmann_json_modules` で、同じ名前のマクロも定義します。この本編では扱いません。

#### そのほかのパッケージ マネージャー

公式のページには、vcpkg と Conan のほかにもたくさん載っています。このサイトの対象は Windows と Visual Studio なので、よく使うものだけ書きます。

vcpkg は、`vcpkg install nlohmann-json` で入れて、CMake では `find_package(nlohmann_json CONFIG REQUIRED)` と書きます。ビルドのときは `-DCMAKE_TOOLCHAIN_FILE=$VCPKG_ROOT/scripts/buildsystems/vcpkg.cmake` を渡します。Visual Studio の統合を使うなら、これは要りません。

Conan は、`conanfile.txt` の `[requires]` に `nlohmann_json/3.12.0` を、`[generators]` に `CMakeToolchain` と `CMakeDeps` を書きます。そのあと `conan install . --output-folder=build --build=missing` を実行すると、ツールチェーン ファイルができるので、CMake の configure でそのファイルを `CMAKE_TOOLCHAIN_FILE` に渡します。公式のページは `conan_toolchain.cmake` を `build/` なしで書いていますが、`--output-folder=build` を付けた場合は `build/` の中にできるので、実際にできた場所を確かめてください。

ほかに、公式には次のものが載っています。使う機会があれば、公式の Package Managers のページを見てください。Homebrew（`brew install nlohmann-json`）、MSYS2（`pacman -S mingw-w64-x86_64-nlohmann-json`）、NuGet（`dotnet add package nlohmann.json`、Visual Studio の「NuGet パッケージの管理」からも入れられる）、Conda（`conda install -c conda-forge nlohmann_json`）、Meson、Bazel、Spack、Hunter、cget、Swift Package Manager、MacPorts、build2、CPM.cmake（`CPMAddPackage("gh:nlohmann/json@3.12.0")`）、xmake、Nix。Buckaroo と CocoaPods の項目は、公式が古いと書いています。

Makefile だけで作っている場合は、pkg-config で、インストール済みのライブラリのインクルード フラグを取れます。公式の Integration のページは、この方法を CMake・パッケージ マネージャーと並べて挙げています（コマンドの詳細は pkg-config のページに分かれていて、ここでは読んでいません）。

#### ビルドと配布で気をつけること

実行時の検証に使われる `assert` は、`__FILE__`（ソースのパス）を実行ファイルに埋め込みます。同じソースから同じバイナリを作りたい（再現可能なビルド）場合、パスがビルドする環境で変わるのが問題になります。リリース ビルドは `NDEBUG` を定義して `assert` を消すので問題ありません。`assert` を残したままパスの影響を避けたいときは、GCC 8 以降か Clang 10 以降の `-ffile-prefix-map=<元>=<先>` が使えます。

ヘッダーオンリーなので、`json` を使うコードは、使う側の翻訳単位に毎回コンパイルされます。デバッグ ビルドで遅くなって困るときは、`json` を使うコードだけを専用の `.cpp` にまとめ、そのファイルにだけ最適化の設定を付けるのが公式の勧めです。`basic_json` のインスタンス化を 1 回にする方法は、公式の Compile Times のページに分かれています。

Visual Studio のデバッガーには、Natvis ファイルを使うと `json` の中身を見やすく表示できます。Visual Studio Code の `cppvsdbg` でも使えますが、LLDB を包んだデバッガー（`codelldb` など）では使えません。

### 文書と参照だけを持つ json_view（3.13.0 の予定機能） {#json_view}

公式の API リファレンスには、`basic_json` とは別に、`basic_json_document` と `basic_json_view` が載っています。ヘッダーは `<nlohmann/json_view.hpp>` で、公式のページに「3.13.0（未リリース）」と書かれているので、**現時点の安定版には入っていません**（このページのサンプルは 3.12.0 を前提にしています）。内容だけ紹介します。

通常の `json` は、読み込むと、値ごとにノードを持つ木を作ります。これに対して `basic_json_document` は、読み込んだ JSON の文字列を、平らな索引にして持ちます。索引は 1 つの値に 16 バイトです。文字列と小数は元のテキストの中に残したままにして、整数だけを読み込み時に変換します。エスケープを含む文字列は、文書が持つ 1 つのバッファーに展開します。

値 1 つを指す読み取り専用の取っ手が `basic_json_view` で、必要になった部分木だけ、`materialize()` で普通の `json` に変換できます。ゲームのマスター データのように、大きな JSON の一部しか使わない場面で、メモリと読み込み時間を減らすための仕組みです。

`json_document` と `ordered_json_document` が読み取り専用で、`json_editable_document` などが編集できる版です。文書は、コピーできず、ムーブだけができます。元のテキストを借りて持つ場合は、呼び出し側のバッファーが文書より長く生きている必要があります。借りずに所有する場合は、コピーを持つか、右辺値の `std::string` をムーブして持ちます。

`save()` で、解析済みの索引を「イメージ」として書き出して、`load()` で、解析せずに読み戻す機能もあります。読み戻すときの検証の強さは `image_check`（`full`・`bounds`・`none`）で選びます。これらの使い方の詳細は、公式の Zero-copy JSON views の解説に分かれていて、ここでは読めていません。

## 関数一覧

| 関数 | 重要度 | 何をする |
| --- | --- | --- |
| [`json::parse`](#parse) | <span class="rank rank-must">必須</span> | 文字列・ファイルから JSON を読む |
| [`dump`](#dump) | <span class="rank rank-must">必須</span> | JSON を文字列にする |
| [`get`](#get) | <span class="rank rank-must">必須</span> | JSON を C++ の型に変換する |
| [`value`](#value) | <span class="rank rank-must">必須</span> | キーが無ければデフォルト値を返す |
| [`at`](#at) | <span class="rank rank-must">必須</span> | キー・番号で取る（無ければ例外） |
| [`operator[]`](#operator_brackets) | <span class="rank rank-must">必須</span> | キー・番号で取る・作る |
| [`contains`](#contains) | <span class="rank rank-often">よく使う</span> | キーがあるか調べる |
| [`get_to`](#get_to) | <span class="rank rank-often">よく使う</span> | 既存の変数に変換して入れる |
| [`is_object`](#is_object) | <span class="rank rank-often">よく使う</span> | オブジェクト（`{...}`）か調べる |
| [`is_array`](#is_array) | <span class="rank rank-often">よく使う</span> | 配列（`[...]`）か調べる |
| [`is_string`](#is_string) | <span class="rank rank-often">よく使う</span> | 文字列か調べる |
| [`is_number`](#is_number) | <span class="rank rank-often">よく使う</span> | 数値か（整数・小数どちらでも）調べる |
| [`is_number_integer`](#is_number_integer) | <span class="rank rank-sometimes">たまに</span> | 整数か（符号あり・なしどちらでも）調べる |
| [`is_number_float`](#is_number_float) | <span class="rank rank-sometimes">たまに</span> | 小数か調べる |
| [`is_boolean`](#is_boolean) | <span class="rank rank-sometimes">たまに</span> | true / false か調べる |
| [`is_null`](#is_null) | <span class="rank rank-sometimes">たまに</span> | null か調べる |
| [`is_discarded`](#is_discarded) | <span class="rank rank-sometimes">たまに</span> | parse に失敗した値か（allow_exceptions=false のとき）調べる |
| [`items`](#items) | <span class="rank rank-often">よく使う</span> | オブジェクトのキーと値を両方回す |
| [`push_back`](#push_back) | <span class="rank rank-often">よく使う</span> | 配列の最後に追加する |
| [`emplace_back`](#emplace_back) | <span class="rank rank-sometimes">たまに</span> | 配列の最後にその場で作って追加する |
| [`size`](#size) | <span class="rank rank-often">よく使う</span> | 要素の数 |
| [`empty`](#empty) | <span class="rank rank-sometimes">たまに</span> | 空かどうか |
| [`erase`](#erase) | <span class="rank rank-sometimes">たまに</span> | キー・要素を消す |
| [`find`](#find) | <span class="rank rank-sometimes">たまに</span> | キーを探してイテレータを返す |
| [`json::array`](#json_array) | <span class="rank rank-sometimes">たまに</span> | 空の配列を作る |
| [`json::object`](#json_object) | <span class="rank rank-sometimes">たまに</span> | 空のオブジェクトを作る |
| [`json::accept`](#accept) | <span class="rank rank-sometimes">たまに</span> | 正しい JSON か調べるだけ |
| [`type_name`](#type_name) | <span class="rank rank-sometimes">たまに</span> | 値の種類の名前（エラー表示用） |
| [`json_pointer`](#json_pointer) | <span class="rank rank-rare">知ってるだけ</span> | `"/a/b/0"` のようなパスで深い場所を取る |
| [`json::to_cbor`](#to_cbor) | <span class="rank rank-rare">知ってるだけ</span> | バイナリ形式（CBOR）に変換する |
| [`json::from_cbor`](#from_cbor) | <span class="rank rank-rare">知ってるだけ</span> | CBOR から読む |
| [`json::to_msgpack`](#to_msgpack) | <span class="rank rank-rare">知ってるだけ</span> | バイナリ形式（MessagePack）に変換する |
| [`merge_patch`](#merge_patch) | <span class="rank rank-rare">知ってるだけ</span> | 別の JSON で上書きする（設定の差分適用） |
| [`insert`](#insert) | <span class="rank rank-sometimes">たまに</span> | 配列の途中に差し込む・オブジェクトに足す |
| [`update`](#update) | <span class="rank rank-sometimes">たまに</span> | 別のオブジェクトで上書き（設定の重ね合わせ） |
| [`swap`](#swap) | <span class="rank rank-sometimes">たまに</span> | 2 つの値（や中身）を交換する |
| [`get_ptr / get_ref`](#get_ptr) | <span class="rank rank-sometimes">たまに</span> | コピーせずに中身のポインター・参照を取る |
| [`meta`](#meta) | <span class="rank rank-sometimes">たまに</span> | ライブラリの版・コンパイラの情報 |

## よくある使い方

ほとんどの場面は「構造体にマクロを付けて、`json` と変換して、ファイルに読み書きする」だけです。

```cpp
#include <print>
#include <string>
#include <vector>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

struct Player {
  std::string name;
  int level = 1;
  std::vector<int> items;
};
// この 1 行で Player <-> json の変換が自動で作られる
NLOHMANN_DEFINE_TYPE_NON_INTRUSIVE_WITH_DEFAULT(Player, name, level, items)

int main() {
  Player player{"Alice", 12, {101, 205}};

  json j = player;                  // 構造体 -> json
  std::println("{}", j.dump());     // json -> 文字列（1 行）

  Player loaded = j.get<Player>();  // json -> 構造体
  std::println("{} Lv.{} アイテム {} 個", loaded.name, loaded.level,
               loaded.items.size());
}
```

```text title="実行結果"
{"items":[101,205],"level":12,"name":"Alice"}
Alice Lv.12 アイテム 2 個
```

出力のキーが `items`、`level`、`name` の**アルファベット順**になっていることに注意してください（[オブジェクトのキーの順番](#key_order)）。

ファイルに保存・読み込みするときは、`std::ofstream` / `std::ifstream` とそのまま組み合わせられます。

```cpp
#include <fstream>
#include <print>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

bool SaveSettings(const json& settings, const char* path) {
  std::ofstream file(path);
  if (!file) {
    return false;
  }
  file << settings.dump(2);  // 2 文字ずつ字下げして、人が読みやすくする
  return static_cast<bool>(file);
}

json LoadSettings(const char* path) {
  std::ifstream file(path);
  if (!file) {
    return json::object();  // ファイルが無いときは空の設定
  }
  try {
    return json::parse(file);
  } catch (const json::parse_error& e) {
    std::println("設定ファイルが壊れています: {}", e.what());
    return json::object();
  }
}
```

## JSON と C++ の型の対応

nlohmann/json は、次の型を**何も書かずに**変換できます。

- `null`: `nullptr`、空の `std::optional`（後述）
- `true` / `false`: `bool`
- 数値（整数）: `int`、`std::int64_t`、`unsigned` など全ての整数型
- 数値（小数）: `float`、`double`
- 文字列: `std::string`、`const char*`（書くときだけ）、`std::string_view`（書くときだけ）
- 配列: `std::vector`、`std::array`、`std::list`、`std::deque`、`std::set`、`std::pair`、`std::tuple` など
- オブジェクト: `std::map<std::string, T>`、`std::unordered_map<std::string, T>`
- 文字列（enum）: `NLOHMANN_JSON_SERIALIZE_ENUM` を書いた enum

!!! note "std::optional"
    `std::optional` は最近のバージョンでは標準で対応していて、値が無いときは `null` になります。古い版でコンパイルエラーになる場合は、`nlohmann::adl_serializer<std::optional<T>>` を特殊化して変換方法を自分で書きます。

内部では、1 つの `json` オブジェクトが「今どの種類の値を持っているか」を覚えていて（`std::variant` に近い仕組み）、種類は次の 8 つです。

- `null`: なし
- `object`: `std::map<std::string, json>`
- `array`: `std::vector<json>`
- `string`: `std::string`
- `boolean`: `bool`
- `number_integer`: `std::int64_t`
- `number_unsigned`: `std::uint64_t`
- `number_float`: `double`

### オブジェクトのキーの順番 {#key_order}

`nlohmann::json` のオブジェクトは内部が `std::map` なので、キーは自動でアルファベット順（辞書順）に並び替えられます。書いた順番を保ちたいときは、代わりに `nlohmann::ordered_json` を使います。

```cpp
#include <print>

#include <nlohmann/json.hpp>

int main() {
  nlohmann::json sorted;
  sorted["name"] = "Alice";
  sorted["hp"] = 100;

  nlohmann::ordered_json ordered;  // 入れた順番を覚えている
  ordered["name"] = "Alice";
  ordered["hp"] = 100;

  std::println("{}", sorted.dump());
  std::println("{}", ordered.dump());
}
```

```text title="実行結果"
{"hp":100,"name":"Alice"}
{"name":"Alice","hp":100}
```

人が手で編集する設定ファイルは、`ordered_json` の方が「書いた順のまま保存される」ので読みやすくなります。ただし `ordered_json` はキーを探すのが線形探索（O(n)）なので、キーがとても多いオブジェクトでは少し遅くなります。

## 自作の型を JSON にする

### マクロで書く（一番よく使う）

構造体のメンバがそのまま JSON のキーになってよいなら、マクロを 1 行書くだけです。マクロは**構造体の外**（同じ名前空間の中）に書きます。

| マクロ | 書く場所 | キーが無いとき | private メンバ |
| --- | --- | --- | --- |
| `NLOHMANN_DEFINE_TYPE_NON_INTRUSIVE_WITH_DEFAULT` | 構造体の外 | デフォルト値のまま | 使えない |
| `NLOHMANN_DEFINE_TYPE_NON_INTRUSIVE` | 構造体の外 | 例外（out_of_range） | 使えない |
| `NLOHMANN_DEFINE_TYPE_INTRUSIVE_WITH_DEFAULT` | クラスの中 | デフォルト値のまま | 使える |
| `NLOHMANN_DEFINE_TYPE_INTRUSIVE` | クラスの中 | 例外（out_of_range） | 使える |
| `NLOHMANN_DEFINE_TYPE_NON_INTRUSIVE_ONLY_SERIALIZE` | 構造体の外 | （書き出しだけ） | 使えない |

ゲームでは後からメンバを足すことが多いので、`_WITH_DEFAULT` 付きを使うのがおすすめです。古いセーブファイルに新しいキーが無くても、そのメンバは構造体のデフォルト値のまま読み込めます（[バージョン管理](#versioning)）。

`_WITH_DEFAULT` を使うには、構造体がデフォルトコンストラクタを持ち、メンバにデフォルト値（`int level = 1;` など）を書いておく必要があります。

```cpp
class Enemy {
 public:
  Enemy() = default;
  Enemy(std::string name, int hp) : name_(std::move(name)), hp_(hp) {}

 private:
  std::string name_;
  int hp_ = 10;

  // クラスの中に書くと private メンバも変換できる
  NLOHMANN_DEFINE_TYPE_INTRUSIVE_WITH_DEFAULT(Enemy, name_, hp_)
};
```

この場合、JSON のキーは `"name_"`、`"hp_"` のようにメンバ名そのままになります。キーの名前を変えたいときは、次の「自分で関数を書く」方法を使います。

### 自分で to_json / from_json を書く

キーの名前を変えたい、計算した値を保存したい、古い形式にも対応したい、というときは、同じ名前空間に `to_json` と `from_json` という名前の関数を書きます。nlohmann/json がこの名前の関数を自動で探して使います（ADL という仕組み）。

```cpp
#include <print>
#include <string>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

namespace game {

struct Vec2 {
  float x = 0.0f;
  float y = 0.0f;
};

// Vec2 -> json。[x, y] の配列として短く保存する
void to_json(json& j, const Vec2& v) { j = json::array({v.x, v.y}); }

// json -> Vec2
void from_json(const json& j, Vec2& v) {
  j.at(0).get_to(v.x);
  j.at(1).get_to(v.y);
}

struct Spawn {
  std::string enemy_id;
  Vec2 position;
};

void to_json(json& j, const Spawn& s) {
  j = json{{"enemy", s.enemy_id}, {"pos", s.position}};  // キーの名前を変える
}

void from_json(const json& j, Spawn& s) {
  j.at("enemy").get_to(s.enemy_id);
  s.position = j.value("pos", Vec2{});  // 無ければ (0, 0)
}

}  // namespace game

int main() {
  game::Spawn spawn{"slime", {3.5f, -2.0f}};
  json j = spawn;
  std::println("{}", j.dump());

  auto back = j.get<game::Spawn>();
  std::println("{} ({}, {})", back.enemy_id, back.position.x, back.position.y);
}
```

```text title="実行結果"
{"enemy":"slime","pos":[3.5,-2.0]}
slime (3.5, -2)
```

!!! warning "関数名は小文字のスネークケース固定"
    Google C++ Style では関数名は `ToJson` のように書きますが、この 2 つの関数はライブラリが名前で探すので、必ず `to_json` / `from_json` と書きます。また、変換したい型と同じ名前空間に書かないと見つけてもらえません。

### enum を文字列で保存する

enum をそのまま保存すると数値（`0`、`1`…）になります。enum の順番を入れ替えたり途中に追加したりすると、古いデータの意味が変わってしまうので、文字列で保存するのがおすすめです。

```cpp
#include <print>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

enum class Element { kNone, kFire, kIce };

// 対応表を書く。最初の行は「知らない文字列が来たとき」の値になる
NLOHMANN_JSON_SERIALIZE_ENUM(Element, {
    {Element::kNone, nullptr},
    {Element::kFire, "fire"},
    {Element::kIce, "ice"},
})

int main() {
  json j = Element::kIce;
  std::println("{}", j.dump());

  auto e = json("thunder").get<Element>();  // 表に無い文字列
  std::println("{}", e == Element::kNone);
}
```

```text title="実行結果"
"ice"
true
```

表に無い文字列を読むと、例外にはならず表の最初の値になります。最初の行に「なし」や「不明」を置いておくと安全です。

## エラー処理

nlohmann/json はエラーを**例外**で知らせます。すべて `nlohmann::json::exception`（`std::exception` の子）を継承していて、`id` で種類が分かります。

| 例外の型 | よくある id | 起きる場面 |
| --- | --- | --- |
| `json::parse_error` | 101 | JSON の文法が間違っている（カンマ忘れ、閉じ括弧忘れ） |
| `json::type_error` | 302 | 型が違う（文字列を `get<int>()` した） |
| `json::type_error` | 316 | `dump` で UTF-8 として不正な文字列が入っていた |
| `json::out_of_range` | 403 | `at("key")` でキーが無い |
| `json::out_of_range` | 401 | `at(10)` で配列の範囲外 |
| `json::invalid_iterator` | 2xx | イテレータの使い方が間違っている |
| `json::other_error` | 5xx | JSON Patch の失敗など |

```cpp
#include <print>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  try {
    json j = json::parse(R"({"hp": "100"})");  // hp が文字列になっている
    int hp = j.at("hp").get<int>();
    std::println("{}", hp);
  } catch (const json::exception& e) {
    std::println("id={} {}", e.id, e.what());
  }
}
```

```text title="実行結果"
id=302 [json.exception.type_error.302] type must be number, but is string
```

### 例外を使わずに読む

プロジェクトで例外を使わない方針のときは、`parse` の第 3 引数に `false` を渡します。失敗すると例外の代わりに discarded（捨てられた）という特別な値が返るので、`is_discarded()` で調べます。

```cpp
json j = json::parse(text, nullptr, false);
if (j.is_discarded()) {
  // 文法エラー
}
```

ただし、これで防げるのは `parse` の文法エラーだけです。`at` や `get` の型違いは例外のままなので、`contains` と `is_xxx` で先に確認してから読みます。

!!! note "例外を完全に切る"
    コンパイラの設定で例外を無効にしている（`-fno-exceptions`）場合、nlohmann/json は例外を投げる代わりに `abort()` します。その場合は `JSON_NOEXCEPTION` を定義し、読む前に必ず型を確認するコードを書きます。

## バージョン管理と互換性 {#versioning}

ゲームの開発中、セーブデータや設定の形は何度も変わります。JSON は**キーの名前**でデータを探すので、バイナリと比べて互換性を保つのがとても簡単です。

| 変更 | 古いデータを読むと | 対策 |
| --- | --- | --- |
| メンバを追加した | キーが無い | `_WITH_DEFAULT` マクロ、または `value()` でデフォルトにする |
| メンバを削除した | 余計なキーがある | 何もしなくてよい（知らないキーは無視される） |
| メンバの名前を変えた | 新しいキーが無い | `from_json` で古い名前も見る |
| 型を変えた（int → float） | 数値どうしなら変換される | 文字列 ↔ 数値などは `from_json` で分岐 |
| 意味を変えた | 読めるが値がおかしい | `version` キーを見て変換する |

```cpp
void from_json(const json& j, SaveData& s) {
  int version = j.value("version", 1);
  s.player_name = j.at("player_name").get<std::string>();
  if (version >= 2) {
    s.gold = j.at("gold").get<int>();
  } else {
    s.gold = j.value("money", 0);  // v1 では money という名前だった
  }
}
```

最初から `"version": 1` のようなキーを入れておくと、あとで困りません。

## 速さとメモリの特徴

nlohmann/json は**書きやすさを最優先**にしたライブラリなので、速さは JSON ライブラリの中で遅い方です。

- `json` の値 1 つ 1 つが、オブジェクトなら `std::map`、文字列なら `std::string` をヒープに確保します。小さい値がたくさんある JSON では、メモリ確保が多くなります。
- 読み込みの速さは、[simdjson](simdjson.md) と比べると十倍以上遅いことも珍しくありません。
- メモリも、元の JSON テキストより数倍大きくなることがあります。

とはいえ、数 MB までの JSON なら一瞬で読めます。ゲームで問題になるのは、次のような場合だけです。

- 数十 MB 以上の JSON を読む: 読み込みだけ [simdjson](simdjson.md) にする
- 毎フレーム JSON を作る・読む: JSON はロード時だけにして、実行中は普通の構造体を使う
- 製品版のロード時間を短くしたい: 開発中は JSON、製品版はビルド時にバイナリ（[zpp_bits](zpp-bits.md) など）に変換
- サイズを小さくしたい: `to_cbor` / `to_msgpack` でバイナリにする（読み書きのコードは同じ）

## 関数の詳しい説明

### json::parse {#parse}

```cpp
template <typename InputType>
static basic_json parse(InputType&& i,
                        const parser_callback_t cb = nullptr,
                        const bool allow_exceptions = true,
                        const bool ignore_comments = false,
                        const bool ignore_trailing_commas = false);

template <typename IteratorType>
static basic_json parse(IteratorType first, IteratorType last, /* 同じ引数 */);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `i` | `const char*` | 読む元。`std::string`、`std::string_view`、 、`std::istream`（`std::ifstream` など）、`std::vector<std::uint8_t>` など |
| `cb` | `const parser_callback_t` | 読んでいる途中に呼ばれる関数。特定の要素を読み捨てるときに使う（ほぼ使わない） |
| `allow_exceptions` | `const bool` | `false` にすると、失敗時に例外ではなく discarded の値を返す |
| `ignore_comments` | `const bool` | `true` にすると `//` と `/* */` のコメントを許す |
| `ignore_trailing_commas` | `bool` | `true` にすると `[1, 2,]` のような最後のカンマを許す（3.12〜） |

- **戻り値:** 読み込んだ `json`
- 計算量: 入力の長さに比例 O(n)
- 例外: 文法エラーで `json::parse_error`

```cpp
#include <print>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  // 人が書く設定ファイルではコメントを許すと便利
  const char* text = R"({
    // 音量は 0〜100
    "volume": 80,
    "fullscreen": true
  })";
  json config = json::parse(text, nullptr, true, true);
  std::println("{} {}", config["volume"].get<int>(), config["fullscreen"].get<bool>());
}
```

```text title="実行結果"
80 true
```

!!! tip "文字列リテラルから作る"
    `using namespace nlohmann::literals;` を書くと、`R"({"a": 1})"_json` のように文字列の後ろに `_json` を付けて JSON を作れます。テストコードで便利です。

### dump {#dump}

```cpp
string_t dump(const int indent = -1,
              const char indent_char = ' ',
              const bool ensure_ascii = false,
              const error_handler_t error_handler = error_handler_t::strict) const;
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `indent` | `const int` | 字下げの幅。`-1`（デフォルト）は改行なしの 1 行。`0` は改行だけ。`2` や `4` で読みやすくなる |
| `indent_char` | `const char` | 字下げに使う文字。`'\t'` でタブにできる |
| `ensure_ascii` | `const bool` | `true` にすると日本語などを `あ` のようにエスケープして ASCII だけにする |
| `error_handler` | `error_handler_t` | 不正な UTF-8 があったときの動き（[フラグ](#flags)） |

- 戻り値: JSON の文字列（`std::string`）
- 計算量: 中身の大きさに比例 O(n)

```cpp
#include <print>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  json j = {{"name", "勇者"}, {"items", {1, 2}}};
  std::println("{}", j.dump());
  std::println("{}", j.dump(2));
  std::println("{}", j.dump(-1, ' ', true));
}
```

```text title="実行結果"
{"items":[1,2],"name":"勇者"}
{
  "items": [
    1,
    2
  ],
  "name": "勇者"
}
{"items":[1,2],"name":"勇者"}
```

- ファイルに保存するときは `dump(2)` か `dump(4)` が定番です。差分（Git）でも見やすくなります。
- 通信やログで小さくしたいときは `dump()`（1 行）。
- `std::cout << j` でも出力できます。`std::cout << std::setw(2) << j` とすると `dump(2)` と同じになります。

### get {#get}

```cpp
template <typename ValueType>
ValueType get() const;
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `ValueType`（テンプレート引数） | 型引数 | 変換したい C++ の型 |

- 戻り値: 変換した値（コピー）
- 例外: 型が合わないと `json::type_error`（302 など）

```cpp
json j = json::parse(R"({"hp": 100, "name": "Alice", "pos": [1.5, 2.0]})");
int hp = j["hp"].get<int>();
auto name = j["name"].get<std::string>();
auto pos = j["pos"].get<std::vector<float>>();
```

- 数値どうしは勝手に変換されます。`3.7` を `get<int>()` すると `3` になり、エラーにはなりません。
- `int x = j["hp"];` のように暗黙の変換でも取れますが、型が分かりにくくなり、思わぬオーバーロードが選ばれることがあるので、`get<T>()` と書くのがおすすめです（`JSON_USE_IMPLICIT_CONVERSIONS=0` で禁止できます）。

### value {#value}

```cpp
template <typename ValueType>
ValueType value(const typename object_t::key_type& key,
                const ValueType& default_value) const;

template <typename ValueType>
ValueType value(const json_pointer& ptr, const ValueType& default_value) const;
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `key` | `const std::string&` | 探すキー |
| `ptr` | `json::json_pointer` | `"/a/b"` のような JSON Pointer（深い場所を一度に探す） |
| `default_value` | `ValueType` | キーが無いときに返す値。この型が戻り値の型になる |

- 戻り値: キーがあればその値（`default_value` の型に変換）、無ければ `default_value`
- 例外: キーはあるが型が違うと `json::type_error`。オブジェクトでない値に使うと `json::type_error`（306）

```cpp
#include <print>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  json config = json::parse(R"({"volume": 80})");
  int volume = config.value("volume", 100);              // ある
  bool vsync = config.value("vsync", true);              // 無い -> true
  std::string lang = config.value("language", "ja");     // 無い -> "ja"
  std::println("{} {} {}", volume, vsync, lang);
}
```

```text title="実行結果"
80 true ja
```

- 設定ファイルの読み込みはほぼ全部 `value` で書けます。 項目が増えても古い設定ファイルで落ちません。
- `value("language", "ja")` のように文字列リテラルを渡すと、戻り値は `std::string` になります。
- 「キーは無くてもいいが、あるなら型は正しくないとダメ」という動きなので、`"volume": "大"` のような間違いは例外になります。

### at {#at}

```cpp
reference at(const typename object_t::key_type& key);
const_reference at(const typename object_t::key_type& key) const;
reference at(size_type idx);
const_reference at(size_type idx) const;
reference at(const json_pointer& ptr);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `key` | `const std::string&` | オブジェクトのキー |
| `idx` | `size_type` | 配列の番号（0 から） |
| `ptr` | `json::json_pointer` | JSON Pointer |

- 戻り値: 要素への参照
- 計算量: キーは O(log n)、番号は O(1)
- 例外: 無ければ `json::out_of_range`（403 / 401）、種類が違えば `json::type_error`

必ずあるはずのキーは `at` で取ります。無かったときに例外で分かるので、データの間違いにすぐ気づけます。

### operator[] {#operator_brackets}

```cpp
reference operator[](const typename object_t::key_type& key);
const_reference operator[](const typename object_t::key_type& key) const;
reference operator[](size_type idx);
const_reference operator[](size_type idx) const;
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `key` | `const std::string&` | オブジェクトのキー |
| `idx` | `size_type` | 配列の番号 |

- 戻り値: 要素への参照
- 書くときは `[]`、読むときは `at` / `value` と覚えます。

`[]` は `std::map` の `[]` と同じで、キーが無ければ null の要素を作ってしまいます。

```cpp
json j;
j["player"]["name"] = "Alice";  // 書くとき: 途中のオブジェクトも自動で作られて便利
j["items"][2] = 10;             // 配列も自動で広がる: [null, null, 10]

int hp = j["hp"];               // 読むとき: "hp": null が作られ、null を int にして例外
```

さらに、`const json` に存在しないキーで `[]` を使うと未定義動作です（デバッグビルドでは assert で止まります）。関数の引数で `const json&` を受け取ったときは、特に `[]` で読まないようにします。

### contains {#contains}

```cpp
bool contains(const typename object_t::key_type& key) const;
bool contains(const json_pointer& ptr) const;
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `key` | `const std::string&` | 調べるキー |
| `ptr` | `json::json_pointer` | JSON Pointer（深い場所があるか） |

- 戻り値: キーがあれば `true`。オブジェクトでない値に使うと常に `false`
- 計算量: O(log n)

```cpp
if (j.contains("boss") && j["boss"].is_object()) {
  LoadBoss(j["boss"]);
}
```

### get_to {#get_to}

```cpp
template <typename ValueType>
ValueType& get_to(ValueType& v) const;
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `v` | `ValueType&` | 値を入れる先の変数 |

- 戻り値: `v` への参照
- 例外: `get` と同じ

`from_json` の中で、メンバに直接入れるときに使います。型を書かなくてよいので、メンバの型を変えたときに直す場所が減ります。

```cpp
void from_json(const json& j, Player& p) {
  j.at("name").get_to(p.name);    // p.name の型（std::string）に合わせて変換
  j.at("level").get_to(p.level);
}
```

### is_object {#is_object}

```cpp
bool is_object() const noexcept;
```

- 戻り値: オブジェクト（`{...}`）なら `true`
- 外から来たデータ（MOD、ユーザーが書いた設定）を読むときは、`get` の前に種類を確認すると、例外を使わずに安全に読めます。

```cpp
if (!j.is_object()) {
  std::println("一番外側は {{ }} のはずですが {} でした", j.type_name());
  return;
}
```

### is_array {#is_array}

```cpp
bool is_array() const noexcept;
```

- 戻り値: 配列（`[...]`）なら `true`
- 「1 つでも配列でも書ける」設定（`"drops": "potion"` と `"drops": ["potion", "gel"]`）を両方受け付けるときに使います。

### is_string {#is_string}

```cpp
bool is_string() const noexcept;
```

- 戻り値: 文字列なら `true`

### is_number {#is_number}

```cpp
bool is_number() const noexcept;
```

- 戻り値: 数値なら `true`（整数・小数どちらでも）
- `get<int>()` も `get<float>()` も、数値ならどちらでも読めます（勝手に変換されます）。

### is_number_integer {#is_number_integer}

```cpp
bool is_number_integer() const noexcept;
```

- 戻り値: 整数なら `true`（符号あり・なしどちらでも）
- `3` は `true`、`3.0` は `false` です。「整数で書かないとダメ」なデータの確認に使います。
- `is_number_unsigned()` は、0 以上の整数で `true` です。

### is_number_float {#is_number_float}

```cpp
bool is_number_float() const noexcept;
```

- 戻り値: 小数なら `true`
- `3.0` や `1e5` のように、小数点か指数があると `true` です。

### is_boolean {#is_boolean}

```cpp
bool is_boolean() const noexcept;
```

- 戻り値: true / false なら `true`
- `"true"`（文字列）や `1` は `false` です。

### is_null {#is_null}

```cpp
bool is_null() const noexcept;
```

- 戻り値: null なら `true`
- 空の `json`（`json j;`）や、`[]` で作られただけの要素も null です。

### is_discarded {#is_discarded}

```cpp
bool is_discarded() const noexcept;
```

- 戻り値: parse に失敗した値なら `true`（allow_exceptions=false のとき）
- `json::parse(text, nullptr, false)` が失敗したときだけ `true` になります（[例外を使わずに読む](#例外を使わずに読む)）。

### items {#items}

```cpp
iteration_proxy<iterator> items() noexcept;
iteration_proxy<const_iterator> items() const noexcept;
```

- 戻り値: 範囲 for で回せるもの。各要素で `key()` と `value()` が使える

```cpp
#include <print>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  json prices = json::parse(R"({"potion": 50, "ether": 120})");
  for (const auto& [name, price] : prices.items()) {  // 構造化束縛も使える
    std::println("{}: {}G", name, price.get<int>());
  }
}
```

```text title="実行結果"
ether: 120G
potion: 50G
```

- 普通の範囲 for（`for (auto& v : j)`）だと、オブジェクトの値だけが回ります。キーも欲しいときは `items()` を使います。
- 配列に使うと、キーは `"0"`、`"1"` という文字列になります。

### push_back {#push_back}

```cpp
void push_back(basic_json&& val);
void push_back(const basic_json& val);
void push_back(const typename object_t::value_type& val);  // オブジェクトに {キー, 値} を追加
void push_back(initializer_list_t init);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `val` | `const json&` | 追加する値 |

- 計算量: 償却 O(1)（配列のとき）
- null の値に使うと、自動で配列になります。
- `+=` 演算子でも同じことができます（`j["log"] += "start";`）。

### emplace_back {#emplace_back}

```cpp
template <class... Args>
reference emplace_back(Args&&... args);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `args` | `Args&&...` | 要素の `json` を作るための引数 |

- 戻り値: 追加した要素への参照（3.7〜）
- 戻り値の参照にそのまま書き込めるので、「配列に空のオブジェクトを足して中身を埋める」ときに便利です。

```cpp
json& enemy = stage["enemies"].emplace_back(json::object());
enemy["id"] = "slime";
enemy["x"] = 10;
```

### size {#size}

```cpp
size_type size() const noexcept;
```

- 戻り値: 配列・オブジェクトなら要素の数、`null` なら 0、それ以外（数値・文字列など）は 1
- 文字列の長さではないことに注意（`json("abc").size()` は 1）。文字列の長さは `get<std::string>().size()` で取ります。

### empty {#empty}

```cpp
bool empty() const noexcept;
```

- 戻り値: 要素が無ければ `true`。`null` は `true`、数値・文字列は常に `false`

### erase {#erase}

```cpp
size_type erase(const typename object_t::key_type& key);
void erase(const size_type idx);
IteratorType erase(IteratorType pos);
IteratorType erase(IteratorType first, IteratorType last);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `key` | `const std::string&` | 消すキー（オブジェクト） |
| `idx` | `const size_type` | 消す番号（配列） |
| `pos` / `first`, `last` | `IteratorType` | 消す位置・範囲 |

- 戻り値: キー版は消した数（0 か 1）
- 例外: 種類が違うと `json::type_error`、配列の範囲外は `json::out_of_range`
- 保存する前にデバッグ用のキーを消す、といった使い方をします。

### find {#find}

```cpp
iterator find(const typename object_t::key_type& key);
const_iterator find(const typename object_t::key_type& key) const;
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `key` | `const std::string&` | 探すキー |

- 戻り値: 見つかればその要素のイテレータ、無ければ `end()`
- `contains` + `at` で 2 回探すのを 1 回にできます。

```cpp
if (auto it = j.find("boss"); it != j.end()) {
  LoadBoss(*it);
}
```

### json::array {#json_array}

```cpp
static basic_json array(initializer_list_t init = {});
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `init` | `initializer_list_t` | 最初に入れる要素 |

`json j = {1, 2};` のような書き方は、中身によって配列になったりオブジェクトになったりして分かりにくいことがあります（[よくあるミス](#mistakes)）。確実に配列にしたいときに使います。`json::array()` で空の配列 `[]` が作れます。

### json::object {#json_object}

```cpp
static basic_json object(initializer_list_t init = {});
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `init` | `initializer_list_t` | `{キー, 値}` のペアの並び |

空の `json` は `null` です。`dump` したときに `{}` と出したいなら `json::object()` で作ります。

### json::accept {#accept}

```cpp
template <typename InputType>
static bool accept(InputType&& i, const bool ignore_comments = false,
                   const bool ignore_trailing_commas = false);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `i` | `InputType&&` | 調べる入力 |
| `ignore_comments` | `const bool` | コメントを許すか |
| `ignore_trailing_commas` | `bool` | 最後のカンマを許すか（3.12〜） |

- 戻り値: 正しい JSON なら `true`。値は作らないので `parse` より軽い

### type_name {#type_name}

```cpp
const char* type_name() const noexcept;
```

- 戻り値: `"null"`、`"object"`、`"array"`、`"string"`、`"boolean"`、`"number"` など
- エラーメッセージを作るときに使います。

```cpp
if (!j["hp"].is_number()) {
  std::println("hp は数値のはずですが {} でした", j["hp"].type_name());
}
```

### json_pointer {#json_pointer}

```cpp
explicit json_pointer(const string_t& s = "");
// 使う側: at(ptr)、value(ptr, default)、contains(ptr)、operator[](ptr)
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `s` | `const std::string&` | `"/stages/0/name"` のような、`/` 区切りのパス。配列は番号で書く |

深い場所を 1 回で取るときに使います。`"/stages/0/name"_json_pointer` と書くこともできます（`nlohmann::literals` が必要）。

```cpp
auto name = j.at(json::json_pointer("/stages/0/name")).get<std::string>();
```

### json::to_cbor {#to_cbor}

```cpp
static std::vector<std::uint8_t> to_cbor(const basic_json& j);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `j` | `const json&` | 変換する JSON |

- 戻り値: CBOR（JSON と同じ構造を持つバイナリ形式）のバイト列
- 同じ仲間に `to_msgpack`、`to_bson`、`to_ubjson`、`to_bjdata` があります。
- テキストの JSON より小さく、数値を文字に変換しないので読むのも少し速くなります。読み書きのコード（`to_json` / `from_json`）はそのまま使えるのが利点です。

### json::from_cbor {#from_cbor}

```cpp
template <typename InputType>
static basic_json from_cbor(InputType&& i, const bool strict = true,
                            const bool allow_exceptions = true);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `i` | `InputType&&` | CBOR のバイト列 |
| `strict` | `const bool` | `true` なら、データの後ろに余計なバイトがあるとエラー |
| `allow_exceptions` | `bool` | `false` なら失敗時に discarded を返す |

### json::to_msgpack {#to_msgpack}

```cpp
static std::vector<std::uint8_t> to_msgpack(const basic_json& j);
```

- 戻り値: MessagePack 形式のバイト列。読むのは `json::from_msgpack`
- MessagePack は他の言語（C#、Python、JavaScript）にもライブラリが多いので、サーバーとの通信に使いやすい形式です。

### merge_patch {#merge_patch}

```cpp
void merge_patch(const basic_json& apply_patch);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `apply_patch` | `const json&` | 上書きする内容。値が `null` のキーは削除される |

「デフォルト設定」に「ユーザーの設定」を上書きする、という処理が 1 行で書けます。

```cpp
#include <print>

#include <nlohmann/json.hpp>

using json = nlohmann::json;

int main() {
  json config = json::parse(R"({"volume": 100, "lang": "ja", "debug": true})");
  json user = json::parse(R"({"volume": 30, "debug": null})");
  config.merge_patch(user);  // volume を上書き、debug を削除
  std::println("{}", config.dump());
}
```

```text title="実行結果"
{"lang":"ja","volume":30}
```

### insert {#insert}

`insert` は、配列の途中に要素を差し込むときと、別のオブジェクトの中身をまとめて足すときに使います。`push_back` が末尾だけなのに対して、位置を指定できるのが違いです。配列用には 4 つの形があります。

```cpp
#include <print>

#include <nlohmann/json.hpp>

using nlohmann::json;

int main() {
  json v = {1, 2, 3, 4};

  // (1) 1 つ差し込む。pos の「前」に入る。戻り値は差し込んだ要素を指すイテレータ
  auto it = v.insert(v.begin() + 2, 10);  // [1,2,10,3,4]
  std::println("{} / {}", it->dump(), v.dump());

  // (2) 同じ値を cnt 個差し込む。cnt が 0 なら pos がそのまま返る
  v.insert(v.begin(), 2, 0);  // [0,0,1,2,10,3,4]

  // (3) 別の配列の範囲 [first, last) を差し込む。自分自身の範囲は渡せない
  json w = {"a", "b"};
  v.insert(v.end(), w.begin(), w.end());  // 末尾に文字列が足される

  // (4) 初期化子リスト
  v.insert(v.end(), {7, 8, 9});

  std::println("{}", v.dump());
}
```

位置は `begin()` から数える整数ではなく、イテレータで渡します。`end()` も渡せて、その場合は `push_back` と同じ結果です。差し込んだ位置より後ろの要素は 1 つずつ後ろにずれるので、計算量は挿入位置から末尾までの距離に比例します。毎フレーム先頭に差し込む使い方は避けます。

配列に差し込むと、再確保が起きたときにすべてのイテレータと参照が無効になります。再確保がなくても `end()` は無効になり、挿入位置以降の参照は、同じ添字のまま別の値を指します。差し込んだあとは、`insert` が返したイテレータだけを使い、それ以前に取ったイテレータは捨てるのが安全です。

間違った型に呼ぶと、配列用は `type_error.309`（`cannot use insert() with string` など）を投げます。ほかに、`pos` がその配列のものでなければ `invalid_iterator.202`、(3) の範囲が別々の値のものなら `invalid_iterator.210`、自分自身の範囲を渡すと `invalid_iterator.211` です。公式によると、(1) は強い例外保証（失敗しても元のまま）で、(2)〜(4) は基本保証（配列としては有効だが、途中まで変わっていることがある）です。

オブジェクト用の形は、イテレータの範囲を渡すものだけです。

```cpp
json j1 = {{"one", "eins"}, {"two", "zwei"}};
json j2 = {{"eleven", "elf"}, {"seventeen", "siebzehn"}};

// 範囲のメンバーをすべて足す。戻り値は無い（void）。同じキーがあれば、既存の値が残る
j1.insert(j2.begin(), j2.end());
// {"eleven":"elf","one":"eins","seventeen":"siebzehn","two":"zwei"}
```

同じキーがあったとき、`insert` は既存の値を残します（`std::map::insert` と同じ）。上書きしたいときは、次の `update` を使います。計算量は、足す数を N として O(N·log(size() + N)) です。なお、公式によると 3.13.0 で、初期化子リストの要素が同じ配列の要素を指しているとき、移動や再配置の前に値をコピーするよう直りました。それ以前の版で、同じ配列の要素を `insert` の初期化子リストに入れるのは避けてください。

### update {#update}

`update` は、別のオブジェクトの中身を取り込んで、同じキーは上書きします。「既定の設定に、ユーザーの設定を重ねる」用途にぴったりです。Python の `dict.update` と同じ考え方です。

```cpp
#include <print>

#include <nlohmann/json.hpp>

using nlohmann::json;
using namespace nlohmann::literals;  // _json リテラルのため

int main() {
  json defaults = R"({"color":"red","price":17.99,"names":{"de":"Flugzeug"}})"_json;
  json user     = R"({"color":"blue","speed":100,"names":{"en":"plane"}})"_json;

  json a = defaults;
  a.update(user);        // 第 2 引数は省略（false）: names は丸ごと置き換わる
  json b = defaults;
  b.update(user, true);  // true: 同じキーの中のオブジェクトは再帰的に混ぜる

  std::println("{}", a.dump());  // {"color":"blue","names":{"en":"plane"},"price":17.99,"speed":100}
  std::println("{}", b.dump());  // {"color":"blue","names":{"de":"Flugzeug","en":"plane"},"price":17.99,"speed":100}
}
```

第 2 引数の `merge_objects` が、この関数の一番の注意点です。省略すると `names` のような入れ子のオブジェクトは丸ごと置き換わり、既定値だけにあった `de` が消えます。`true` にすると、入れ子の中まで混ぜるので、`de` も残ります。`merge_objects` は 3.10.5 で足されました。

`null` を持つ値は、空のオブジェクトとして扱われます。オブジェクトでない値に呼ぶと `type_error.312` です。範囲を渡す形（`update(first, last, merge_objects)`）もあって、そのときに範囲の両端が別の値のものなら `invalid_iterator.210` です。例外保証は基本保証なので、途中で投げると、一部だけ更新された状態になることがあります。

`update` は JSON Merge Patch（[`merge_patch`](#merge_patch)）と似ていますが、同じではありません。`merge_patch` は、パッチの中の `null` が「そのキーを消す」の意味になります。`update` は、`null` もただの値として上書きします。設定の「消す」を表現したいなら `merge_patch` を選びます。

### swap {#swap}

`swap` は、2 つの JSON 値の中身を交換します。計算量は定数で、`noexcept` です。`j1.swap(j2)` のほかに、ADL で見つかるフレンド関数の `swap(j1, j2)` も使えます。

```cpp
json j1 = {1, 2, 3, 4, 5};
json j2 = {{"pi", 3.141592653589793}, {"e", 2.718281828459045}};
j1.swap(j2);  // 型が違う値どうしでも交換できる。j1 はオブジェクト、j2 は配列になる
```

もう 1 つの使い方は、中身の `std::vector` や `std::string` を、`json` を経由せずに出し入れすることです。`array_t`・`object_t`・`string_t`・`binary_t` を受け取る形があり、コピーを避けて中身をそのまま入れ替えます。

```cpp
json value = {{"array", {1, 2, 3, 4}}};
json::array_t array = {"Snap", "Crackle", "Pop"};

// 配列の中身を丸ごと交換する。要素 1 つずつのムーブやコピーは起きない
value["array"].swap(array);
// value = {"array":["Snap","Crackle","Pop"]}  array = [1,2,3,4]
```

型が合わない値に呼ぶと `type_error.310`（`cannot use swap(array_t&) with boolean` など）です。こちらは強い例外保証なので、失敗しても元のままです。どの形でも、イテレータと参照は有効なままで、`end()` だけが無効になります。

### get_ptr と get_ref {#get_ptr}

`get<T>()` は値をコピーして返します。巨大な文字列や配列を読むだけなら、そのコピーが無駄です。内部に持っている値への、ポインターか参照が欲しいときに使うのが、`get_ptr` と `get_ref` です。`T` に書けるのは、`array_t`・`object_t`・`string_t`・`boolean_t`・`number_integer_t`・`number_unsigned_t`・`number_float_t`・`binary_t` の 8 つへのポインター（参照）だけで、それ以外はコンパイル エラーです。

```cpp
json j = {{"name", "slime"}, {"hp", 30}};

// 文字列の内部への const 参照。コピーが起きない。型が違えば type_error.303 が飛ぶ
const std::string& name = j["name"].get_ref<const std::string&>();

// ポインター版は型が合わないと nullptr を返す（例外にならない）
auto* hp  = j["hp"].get_ptr<json::number_integer_t*>();    // 30 を指す
auto* bad = j["hp"].get_ptr<json::number_float_t*>();      // nullptr: 整数を小数としては読まない
```

2 つの違いは、型が合わないときの動きです。`get_ptr` は `noexcept` で `nullptr` を返します。`get_ref` は `type_error.303`（`incompatible ReferenceType for get_ref, actual type is number` など）を投げます。どちらも型の変換はしません。整数を持つ値に `number_float_t*` を要求すると、`nullptr` です。

どちらも、中の値が変わったあとは未定義動作になります。`j.push_back(...)` で内部の `std::vector` が再確保されると、前に取ったポインターは古い場所を指します。公式の例でも、`push_back` の前後で、同じ要素のアドレスが変わります。取った参照は、その場で使い切って、保存しないようにします。

### front・back・count・clear・max_size {#container_misc}

`front()` と `back()` は、配列の先頭と末尾の要素への参照を返します。オブジェクトに呼ぶと最初（最後）のメンバーの値です。空の値に呼ぶのは未定義動作なので、`empty()` で先に確かめます。`count(key)` は、オブジェクトにキーがあるかを `0` か `1` で返します（`contains` と同じ判定で、数が欲しいときだけ使います）。

`clear()` は、中身を空にします。配列は `[]`、オブジェクトは `{}`、文字列は `""`、数値は `0`、真偽値は `false` になり、型は変わりません。`null` はそのままです。なお、配列のキャパシティ（`std::vector` の確保済みの領域）は残るので、メモリを返したい場合は、`json().swap(j)` のように、空の値と交換します。`max_size()` は、入れられる要素の最大数で、実際には使いません。

### 比較と std::hash {#compare}

`==`・`!=`・`<`・`>`・`<=`・`>=` と、C++20 の `<=>` が使えます（公式のメンバー一覧による。順序の細かい規則は、このページでは読んでいません）。違う型の値どうしを大小比較する順序には頼らず、同じ型のものだけ比べるのが無難です。破棄された値（`is_discarded`）の比較には、古い仕様を戻す `JSON_USE_LEGACY_DISCARDED_VALUE_COMPARISON` があります。

`std::hash<json>` が用意されているので、`json` の値を `std::unordered_map` のキーに使えます。ただし、重い計算なので、大きな JSON をキーにするより、`dump()` を避けたいときのキャッシュ用として使います。

### meta {#meta}

`json::meta()` は、ライブラリ自体の情報をオブジェクトで返します。`version` に `major`・`minor`・`patch` と `string` があり、`compiler` に、C++ の規格・コンパイラの種類・バージョンが入ります。ほかに `name`・`url`・`copyright`・`platform` があります。バグ報告の添付や、起動ログに版を残すときに使います。

```cpp
// 例: {"version":{"major":3,"minor":12,"patch":0,"string":"3.12.0"}, "compiler":{...}, ...}
std::println("{}", json::meta().dump(2));
```

### operator<<・operator>> と _json リテラル {#stream_ops}

`std::cout << j` は、改行のない 1 行で出します。`std::setw(2)` を挟むと、`dump(2)` と同じ整形になります。`std::cin >> j` や `ifs >> j` は、ストリームから 1 つの値を読みます。`"..."_json` は、文字列リテラルから値を作ります。`using namespace nlohmann::literals;` を書いて使います（`JSON_USE_GLOBAL_UDLS` が 1 のときは、グローバルにも置かれています）。

```cpp
#include <iomanip>   // std::setw
#include <iostream>

#include <nlohmann/json.hpp>

using namespace nlohmann::literals;

int main() {
  auto j = R"({"hp": 100, "name": "slime"})"_json;  // 生文字列リテラルと組み合わせると、引用符の \ が要らない
  std::cout << j << '\n';                            // {"hp":100,"name":"slime"}
  std::cout << std::setw(2) << j << '\n';            // 2 つ字下げで整形される
}
```

公式は、`std::format`（`JSON_HAS_STD_FORMAT`）の対応を 3.13.0 の予定として載せています。`"{:#}"` で整形、`"{:2}"` で字下げの幅を指定できます。3.12.0 では使えないので、`j.dump()` を渡してください。

## フラグ・オプション {#flags}

### dump の error_handler

- `json::error_handler_t::strict`（デフォルト）: `json::type_error`（316）を投げる
- `json::error_handler_t::replace`: 不正なバイトを `U+FFFD`（�）に置き換える
- `json::error_handler_t::ignore`: 不正なバイトを捨てる

Windows で Shift_JIS（CP932）の文字列をそのまま入れると、UTF-8 として不正なので `dump` が例外を投げます。ソースファイルを UTF-8 で保存し、MSVC では `/utf-8` オプションを付けます。

### 設定マクロ（include の前に定義する）

- `JSON_USE_IMPLICIT_CONVERSIONS=0`: `int x = j;` のような暗黙の変換を禁止し、`get<T>()` を強制する
- `JSON_DIAGNOSTICS=1`: 例外のメッセージにエラーが起きた場所のパス（`/stages/0/hp` など）を付ける。デバッグに便利だが少し重い
- `JSON_NOEXCEPTION`: 例外を使わない（エラー時は `abort`）
- `JSON_USE_GLOBAL_UDLS=0`: `_json` リテラルをグローバルに置かない

### 型の別名

| 型 | 違い |
| --- | --- |
| `nlohmann::json` | 普通。オブジェクトのキーはアルファベット順 |
| `nlohmann::ordered_json` | 入れた順番を保つ |
| `nlohmann::basic_json<...>` | 中で使う型（map、string、数値型）を自分で指定できる。上の 2 つはこれの別名 |

## 公式 FAQ の要点 {#faq}

公式の FAQ を読んで、このページの他の節で触れていない所をまとめます。

### 波括弧の初期化は配列になる（既知の不具合）

`json j{true};` は `true` ではなく `[true]` という配列になります。丸括弧の `json j(true);` なら `true` です。GCC と Clang で挙動が違うこともあります。原因は、`{1, 2, 3}` を配列に、`{{"one", 1}}` をオブジェクトにするための初期化子リストのコンストラクターがあるからです。公式の勧めは、`basic_json`・`json`・`ordered_json` で、波括弧の初期化を避けることです。1 要素の配列がほしいなら `json::array({true})` と書きます。

3.13.0（未リリース）には、`JSON_BRACE_INIT_COPY_SEMANTICS` を `1` にすると、1 要素の波括弧初期化がコピーかムーブになるオプトインが入る予定です。たとえば、`json j{obj};` が `obj` のコピーになります。

### ファイルを読んだら「unexpected end of input」

`parse_error.101`（行 1・列 1）で、ファイルを読んだ直後に起きるなら、ほぼ確実に**ファイルが開けていません**。相対パスは、プログラムの作業ディレクトリから解決されます。Visual Studio から実行すると、これはソースのフォルダーとは別の場所（プロジェクト フォルダーなど）です。`is_open()` で確かめて、絶対パスで試してください。ほかの原因は、空のファイルと、すでに読み切ったストリームです。

### データが分割されて届くとき・複数の値が並ぶとき・巨大なファイル

パーサーは、途中で止めて再開することができません。分割されて届く入力（ネットワークなど）は、1 メッセージを 1 行にするか、長さを前に付けるかして、1 つの値が全部そろってから `parse` に渡します。バッファーの終わりで `parse_error` が出たら、入力が途中で終わっています。

1 行に 1 つの値が並ぶ JSON Lines は、行ごとに読みます。値が連続して並ぶ入力は、`operator>>` で 1 つずつ読み、読む前にストリームの終わりを調べます。メモリに載らないほど大きなファイルには、パーサー コールバックで不要な要素を捨てるか、SAX で途中で止めるか、先の `json_document`（3.13.0 予定）で一部だけ読みます。詳しくは [読み込みの詳細](nlohmann-json-parsing.md) にあります。

### 文字コードと NUL バイト

文字列は UTF-8 で持ちます。`std::u16string`・`std::u32string`・`std::wstring` からは `parse` できますが、`FILE*` や `std::istream` は、バイトしか運ばないので、これらは読めません。不正な UTF-16 / UTF-32（対にならないサロゲート、`U+10FFFF` を超えるコード ポイント）は拒否されます。Latin-1 や Shift_JIS のような UTF-8 以外の符号化は、サポート外で、パース エラーか、シリアライズ エラーになります。Windows の入力で起きやすい問題です。保持する文字列は UTF-8 なので、`size()` はバイト数で、文字数ではありません。

`wchar_t` の文字列を `json` に入れると、数値の配列として出ます。UTF-8 の `std::string` に変換してから入れてください。

入力の途中にある **NUL バイトは、入力の終わり**として扱われます。そのあとに正しい JSON が続いても、静かに無視されます。たとえば、`"123"` のあとに NUL と `"true"` が続く入力は、`123` として読めて、エラーになりません。一方、`"123x"` は `parse_error.101` です。C の文字列が NUL で終わるという約束に沿った動作で、`json::parse(const char*)` が `strlen()` を使うのと同じ理由です。回避は、`s.resize(s.find('\0'));` のように、読む前に切り詰めます。3.13.0（予定）に、NUL を `parse_error.101` として拒否する `JSON_STRICT_NUL_HANDLING` があります。既定は 0 ですが、4.0.0 で 1 にする予定です。

### 数値の精度

小数は、読み戻して同じ値になる最短の形で書き出されます。有効桁数は最大 `max_digits10`（`double` なら 17 桁）です。文字列から値、値から文字列と往復して元に戻ることが保証されるのは、有効桁数が `digits10`（`double` なら 15 桁）以下の数だけです。16 桁以上の数字を扱うデータでは、文字列として持つのが無難です。

### 不正な UTF-8 を dump すると例外

`dump()` は、既定の厳格なモードでは、不正な UTF-8 に `type_error.316` を投げます。外から来た文字列を検証せずに入れたまま、例外を捕まえずに `dump` すると、プログラムが落ちます（CVE-2024-34363 の例です。公式はライブラリの脆弱性ではなく、使い方の問題と位置づけています）。対策は、エラー ハンドラーを緩めるか、例外を捕まえるかです。

```cpp
// indent=-1（整形しない）、indent_char=' '、ensure_ascii=false、不正なバイトは U+FFFD に置き換える
const auto s = j.dump(-1, ' ', false, json::error_handler_t::replace);
```

### 使い方の注意

スレッド安全ではありません。複数のスレッドが、同じ値を同時に読むのは安全で、別々の値を扱うのも安全です。同じ値への書き込み、または書き込みと読み取りの同時実行には、`std::mutex` などの外部同期が必要です。

スキーマ検証は、本体にありません。別プロジェクトの json-schema-validator が JSON Schema（draft 7）を実装しています。

メモリは、値を破棄すると中身が解放されますが、アロケーターが OS に返さずに保持することがあります。コピーはいつも深いコピーで、配列の `clear()` はキャパシティを残します。リークかどうかは、Valgrind やサニタイザーで見分けます。

例外にキーの名前を入れたいときは、`JSON_DIAGNOSTICS` を定義します。デバッグ ビルドが遅いときの対処は、先の「ビルドと配布で気をつけること」を参照してください。

### to_json が見つからないとき

自作の型の変換が見つからないときの原因は、3 つです。標準の型の別名（`using` で作った名前）に対して変換を書いている、変換関数が型と違う名前空間にある、宣言が使う場所より後ろにある、のどれかです。`std::shared_ptr`・`std::variant`・`std::chrono`・基底クラスのポインターは、JSON での表し方が 1 つに決まらないので、ライブラリは勝手に決めません。公式の Recipes（よく使う型の変換例）が、型ごとに 1 つの例を示しています。

GCC 11 より前で、C++11 / 14 のとき、`optional<Dummy>` を持つクラスに対して `to_json` を、`Dummy` の名前空間に自由関数で書くと、`incomplete type 'detector'` のエラーになります。回避は、`to_json` と `from_json` をクラスの中の隠れたフレンド関数として書くことです。`NLOHMANN_DEFINE_TYPE_INTRUSIVE` 系のマクロは、すでにその形です。

### Android とエラー `'to_string' is not a member of 'std'`

古い Android NDK（r18 より前）が使っていた GCC と gnustl は、`std::to_string` を持っていません。ライブラリのエラーではなく、ツールチェーンの問題です。NDK を更新します。r18 以降は、Clang と libc++ に変わっていて、追加設定なしで動きます。

## ゲームでの使いどころ

- 設定ファイル（音量・画面・キー設定）: `ordered_json` + `value()` で、無い項目はデフォルト
- セーブデータ: 構造体にマクロ、`version` キーを入れる
- ステージ・敵の配置（エディタ出力）: `from_json` で読み、ゲームの構造体に変換
- マスターデータ（アイテム・敵の表）: 開発中は JSON。量が増えたら製品版はバイナリに変換
- デバッグ表示・ログ: 状態を `dump(2)` で書き出して確認
- ImGui のエディタの保存: 構造体ごと JSON に

## よくあるミス {#mistakes}

??? failure "`[]` で読んでキーが増える・落ちる"
    `int hp = j["hp"];` は、キーが無いと `null` の要素を**作ってから**変換に失敗します。`const json&` だと未定義動作です。読むときは `at` か `value` を使います。

??? failure "キーの順番が変わって差分が読みにくい"
    `json` はキーをアルファベット順に並べます。設定ファイルを書いた順で保存したいなら `ordered_json` を使います。

??? failure "波括弧の初期化で配列とオブジェクトを間違える"
    `json j = {{"a", 1}, {"b", 2}};` はオブジェクト `{"a":1,"b":2}` になりますが、`json j = {{"a", 1}, {"b", 2, 3}};` は配列 `[["a",1],["b",2,3]]` になります。「すべての要素が `{文字列, 値}` の 2 つ組」のときだけオブジェクトになるからです。確実にしたいときは `json::array()` / `json::object()` を使います。

??? failure "float を保存すると桁が増える"
    `j["speed"] = 0.1f;` を `dump` すると `0.10000000149011612` になります。`float` を `double` に広げてから、`double` として正確に書き出すためです。読み戻せば同じ `0.1f` になるので壊れてはいませんが、見た目が気になるなら最初から `double` で持つか、整数（ミリ単位など）で保存します。

??? failure "マクロを名前空間の外に書く"
    `NON_INTRUSIVE` 系のマクロや `to_json` / `from_json` は、型と同じ名前空間に書く必要があります。`namespace game { struct Player ... }` に対してグローバルにマクロを書くと、「変換方法が見つからない」という長いコンパイルエラーになります。

??? failure "Shift_JIS の文字列を dump して例外"
    MSVC でソースが UTF-8 でないと、日本語の文字列リテラルが Shift_JIS になり、`dump` で `type_error.316` になります。ソースを UTF-8 で保存し、`/utf-8` を付けます。

??? failure "数値の型の変換に気づかない"
    `3.7` を `get<int>()` すると黙って `3` になります。`-1` を `get<unsigned>()` すると大きな値になります。外から来るデータは `is_number_integer()` などで確認します。

## 類似ライブラリ

| ライブラリ | 違い |
| --- | --- |
| [simdjson](simdjson.md) | 読み込みが速い。読み込み専用で、書き方が少し難しい |
| [rapidyaml](rapidyaml.md) | YAML（と JSON）を速く読み書きする。人が書く設定ファイル向け |
| RapidJSON | 速い JSON ライブラリ。書き方が冗長で古いスタイル |
| Glaze | 構造体を自動で JSON にする、とても速い新しいライブラリ（C++23 が必要） |
| [cereal](cereal.md) | 主にバイナリ。JSON アーカイブもあるが、出力の形は自由に決められない |

## これだけ覚える

!!! abstract "まとめ"
    - [x] 構造体は `NLOHMANN_DEFINE_TYPE_NON_INTRUSIVE_WITH_DEFAULT` で 1 行
    - [x] 読み込みは `json::parse`、保存は `dump(2)`
    - [x] 読むときは `value`（無くてもいい）か `at`（必ずある）。`[]` は書くときだけ
    - [x] エラーは `json::exception` で受ける
    - [x] 順番を保ちたいなら `ordered_json`
    - [x] `version` キーを最初から入れる

## 関連ページ

- [シリアライズの概要](../../engine/serialization/index.md)
- [simdjson（JSON・速さ重視）](simdjson.md)
- [rapidyaml（YAML）](rapidyaml.md)
- [ファイル入出力](../../basics/file-io.md)
- [nlohmann/json（GitHub）](https://github.com/nlohmann/json)
- [nlohmann/json 公式ドキュメント](https://json.nlohmann.me/)
