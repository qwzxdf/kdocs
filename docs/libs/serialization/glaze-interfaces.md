---
title: Glaze：共有ライブラリのインターフェース
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze：共有ライブラリのインターフェース

<div class="page-badges" markdown>
<span class="rank rank-rare">知ってるだけ</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/api/lib.hpp>`
</div>

ゲームの一部を DLL（共有ライブラリ）に分けると、ゲーム本体を作り直さずに機能を差し替えられます。プラグインや再ビルドなしで読み込み直せる開発中のコードがその例です。ところが DLL の境界をまたぐ型は、コンパイラーや版が少し違うだけで配置が食い違い静かに壊れます。C 言語の関数を 1 つずつ `extern "C"` で書き出す手間も構造体が増えるほど重くなります。

Glaze の API の仕組みはこの境界を **JSON ポインター**（`/x`・`/db/max_connections` のようなパス）での、メモリへのアクセスにします。DLL から書き出す関数は `glz_iface` の 1 つだけです。データのメンバー・メンバー関数・`std::function` を型のハッシュで確かめながら、パスで取り出して呼べます。C++ のクラスをそのまま境界の向こうへ見せられるので、「インターフェースはただの Glaze のオブジェクト型」と公式は書いています。

公式ドキュメントの `glaze-interfaces.md`・`building-shared-libraries.md`・`advanced-api-usage.md` を全部読んで書いています。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。

!!! tip "ポイント"
    - 共有する 1 つのヘッダー（型の定義と `glz::meta`）を DLL と呼び出し側の両方が取り込む。
    - DLL 側は `glz::iface_fn glz_iface() noexcept { return glz::make_iface<my_api>(); }` だけを書く。
    - 呼び出し側は `glz::lib_loader` で読み込み `lib["my_api"]()` で `std::shared_ptr<glz::api>` を得る。
    - データは `get<T>("/パス")`、関数は `call<戻り値>("/パス", 引数...)`。失敗は `nullptr` か `expected` で返る。
    - 型のハッシュ（128 ビット）が食い違うとアクセスが拒否される。`std::any_cast` と違い別々のコンパイルをまたいで確かめる。
    - 型には `name` と `version` を必ず付ける。互換を壊す変更のときは `version` を上げる。

## 全体像 {#overview}

呼び出し側が `lib_loader` で DLL を開き名前で API のオブジェクトを得て、パスでデータや関数へ届く流れです。

<svg class="fig flow" viewBox="0 0 720 250" role="img" aria-label="共有ライブラリを glz_iface 1 つで公開して JSON ポインターで触る"><defs><marker id="gnH" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">共有ライブラリ：glz_iface と JSON ポインター</text><rect x="16" y="60" width="150" height="60" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="91.0" y="87.0" text-anchor="middle" style="font-size:13px;font-weight:600">実行ファイル</text><text x="91.0" y="104.0" text-anchor="middle" style="font-size:11px">lib_loader</text><rect x="260" y="60" width="190" height="60" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="355.0" y="87.0" text-anchor="middle" style="font-size:13px;font-weight:600">DLL / .so</text><text x="355.0" y="104.0" text-anchor="middle" style="font-size:11px">glz_iface() だけを export</text><rect x="530" y="60" width="174" height="60" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="617.0" y="87.0" text-anchor="middle" style="font-size:13px;font-weight:600">glz::api</text><text x="617.0" y="104.0" text-anchor="middle" style="font-size:11px">型ハッシュで照合</text><line x1="166" y1="90" x2="260" y2="90" stroke="currentColor" stroke-width="2" marker-end="url(#gnH)"/><line x1="450" y1="90" x2="530" y2="90" stroke="currentColor" stroke-width="2" marker-end="url(#gnH)"/><text x="360" y="160" text-anchor="middle" style="font-size:12px">io-&gt;get&lt;int&gt;(&quot;/x&quot;)  → メンバーのポインター</text><text x="360" y="180" text-anchor="middle" style="font-size:12px">io-&gt;call&lt;double&gt;(&quot;/sum&quot;, 7.0, 2.0)  → 関数の呼び出し</text><text x="360" y="200" text-anchor="middle" style="font-size:12px">io-&gt;write(glz::JSON, &quot;&quot;, buf)  → 全体を JSON か BEVE で書き出す</text><text x="360" y="228" text-anchor="middle" style="font-size:12px">型の名前・版・サイズ・メンバー名・コンパイラーのハッシュが違えば、nullptr かエラーになる。</text></svg>

提供するのは次の機能です。コンパイル時の型の検査つきで、共有ライブラリの境界をまたいだデータ構造と関数にアクセスできること。1 つの API ヘッダー（`glaze/api/api.hpp`）がすべての共有ライブラリで使えること。JSON か BEVE（Glaze のバイナリ形式）による読み書き。JSON ポインターによる入れ子の探索。境界をまたいだメンバー関数の呼び出し。`std::unique_ptr`・`std::shared_ptr`・生ポインターの自動の展開です。

## API の形 {#api}

核になるのは `glz::api` の仮想クラスです。ほとんどの C++ のクラスを JSON かバイナリで、あるいはクラスそのものを渡して向こう側で安全にキャストする形で、操作できます。

```cpp
namespace glz {
  struct api {
    api() noexcept = default;
    api(const api&) noexcept = default;
    api(api&&) noexcept = default;
    api& operator=(const api&) noexcept = default;
    api& operator=(api&&) noexcept = default;
    virtual ~api() noexcept {}

    // JSON ポインターのパスにある値への、型つきポインターを得る
    template <class T>
    [[nodiscard]] T* get(const sv path) noexcept;

    // メンバー関数か std::function を、std::function として得る
    template <class T>
    [[nodiscard]] expected<T, error_code> get_fn(const sv path) noexcept;

    // 境界をまたいでメンバー関数を呼ぶ
    template <class Ret, class... Args>
    expected<func_return_t<Ret>, error_code> call(const sv path, Args&&... args) noexcept;

    // パスが存在するか
    [[nodiscard]] virtual bool contains(const sv path) noexcept = 0;

    // JSON か BEVE から、API のオブジェクトへ読む
    virtual bool read(const uint32_t format, const sv path, const sv data) noexcept = 0;

    // API のオブジェクトから JSON か BEVE へ書く
    virtual bool write(const uint32_t format, const sv path, std::string& data) noexcept = 0;

    // 直近のエラーメッセージ
    [[nodiscard]] virtual const sv last_error() const noexcept { return error; }

    // 低レベルの void* アクセス（型つきの get を勧める）
    [[nodiscard]] virtual std::pair<void*, glz::hash_t> get(const sv path) noexcept = 0;

   protected:
    virtual bool caller(const sv path, const glz::hash_t type_hash, void*& ret,
                        std::span<void*> args) noexcept = 0;

    virtual std::unique_ptr<void, void (*)(void*)> get_fn(const sv path,
                                                          const glz::hash_t type_hash) noexcept = 0;

    std::string error{};
  };

  // API 名から、API を作る関数への対応表
  using iface = std::map<std::string, std::function<std::shared_ptr<api>()>, std::less<>>;

  // glz_iface の入口の関数の型
  using iface_fn = std::shared_ptr<glz::iface> (*)();
}
```

`get`・`get_fn`・`call` は型のハッシュを確かめてから動くテンプレートで、仮想関数は境界をまたぐための最小限だけです。`iface` は「名前 → 作る関数」の対応表で、DLL 1 つが複数の API を持てます。

## 最初の動かし方 {#quick-start}

共有ライブラリを作って使うまでを 5 段階で見ます。

### 手順 1 API の定義 {#step-interface}

ライブラリと呼び出し側がどちらも取り込むヘッダーを作ります。

```cpp
// interface.hpp
#pragma once

#include "glaze/api/impl.hpp"

struct my_api {
  int x = 7;
  double y = 5.5;
  std::vector<double> z = {1.0, 2.0};

  std::function<double(const int&, const double&)> multiply =
    [](const auto& i, const auto& d) { return i * d; };       // std::function も公開できる
};

template <>
struct glz::meta<my_api> {
  using T = my_api;
  static constexpr auto value = glz::object(
    &T::x,                  // 名前を省くと、メンバー名がそのままキーになる
    &T::y,
    &T::z,
    &T::multiply
  );

  static constexpr std::string_view name = "my_api";         // 境界をまたぐ名前。型の検査に使われる
  static constexpr glz::version_t version{0, 0, 1};          // 互換を壊すときに上げる
};
```

`glz::meta` の `value` は公開するメンバーの一覧です。公開しないメンバーはここに書きません。

### 手順 2 ライブラリ側 {#step-library}

書き出す関数は 1 つだけです。

```cpp
// my_library.cpp
#include "interface.hpp"

// ライブラリから書き出す唯一の関数
glz::iface_fn glz_iface() noexcept {
  return glz::make_iface<my_api>();
}
```

`glz_iface()` はプラットフォームに合った形で自動的に書き出されます。

### 手順 3 ライブラリのビルド {#step-cmake-lib}

```cmake
project(my_library)

add_library(${PROJECT_NAME} SHARED my_library.cpp)

# デバッグのビルドに接尾辞を付ける（任意だが勧められる）
set_target_properties(${PROJECT_NAME} PROPERTIES DEBUG_POSTFIX "_d")

target_link_libraries(${PROJECT_NAME} PRIVATE glaze::glaze)

# 出力先を決める
set_target_properties(${PROJECT_NAME}
    PROPERTIES
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bin"
    RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bin"
    ARCHIVE_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bin"
)
```

### 手順 4 呼び出し側 {#step-client}

```cpp
// client.cpp
#include "glaze/api/lib.hpp"
#include "interface.hpp"
#include <iostream>

int main() {
  glz::lib_loader lib("./bin");                      // ディレクトリの共有ライブラリを全部読み込む

  auto io = lib["my_api"]();                         // 名前で API を得る

  auto* x = io->get<int>("/x");                      // データのメンバーへのポインター
  std::cout << "x = " << *x << "\n";                 // x = 7

  auto* multiply = io->get<std::function<double(const int&, const double&)>>("/multiply");
  std::cout << "multiply(3, 4.5) = " << (*multiply)(3, 4.5) << "\n";   // 13.5

  *x = 42;                                           // ポインターなので、直接書き換えられる
  std::cout << "x = " << *x << "\n";                 // x = 42

  return 0;
}
```

`get` が返すのは DLL の中にある値そのものへのポインターです。書き換えれば DLL の中の値が変わります。

### 手順 5 呼び出し側のビルド {#step-cmake-client}

```cmake
project(client)

add_executable(${PROJECT_NAME} client.cpp)

target_link_libraries(${PROJECT_NAME} PRIVATE glaze::glaze)

# ライブラリが先にビルドされるようにする
add_dependencies(${PROJECT_NAME} my_library)
```

## データを読み書きする {#read-write}

オブジェクト全体かパスで指した一部を JSON か BEVE で読み書きできます。

```cpp
// オブジェクト全体を JSON に書く
std::string json_buffer;
io->write(glz::JSON, "", json_buffer);

// 特定のパスだけを JSON に書く
std::string x_json;
io->write(glz::JSON, "/x", x_json);

// JSON から API のオブジェクトへ読む
std::string input_json = R"({"x": 42, "y": 3.14})";
io->read(glz::JSON, "", input_json);

// 特定のパスへ読む
io->read(glz::JSON, "/x", "100");

// BEVE（バイナリ）なら速い
std::string beve_buffer;
io->write(glz::BEVE, "", beve_buffer);
io->read(glz::BEVE, "", beve_buffer);
```

パスの空文字列 `""` がオブジェクトの全体を指します。ポインターで直接書き換えるより遅いので、設定の保存と読み込みのようなまとまった入出力に向きます。

## メンバー関数 {#member-functions}

メンバー関数を `glz::meta` に登録すると、境界をまたいで呼べます。

```cpp
struct my_api {
  int x = 7;
  double y = 5.5;

  int func() { return 5; }
  double sum(double a, double b) { return a + b; }
  void increment(int& value) { ++value; }
};

template <>
struct glz::meta<my_api> {
  using T = my_api;
  static constexpr auto value = object(
    "x", &T::x,
    "y", &T::y,
    "func", &T::func,
    "sum", &T::sum,
    "increment", &T::increment
  );
  static constexpr std::string_view name = "my_api";
};
```

### call {#call}

`call` は `expected<T, error_code>` を返すので失敗をそのまま扱えます。

```cpp
std::shared_ptr<glz::iface> iface{ glz_iface()() };
auto io = (*iface)["my_api"]();

// 引数なし
auto result = io->call<int>("/func");
if (result) {
  std::cout << "func returned: " << result.value() << "\n";
}

// 引数あり
auto sum_result = io->call<double>("/sum", 7.0, 2.0);
if (sum_result) {
  std::cout << "sum = " << sum_result.value() << "\n";   // 9.0
}

// 参照の引数
int value = 10;
auto inc_result = io->call<void>("/increment", value);
// value は 11 になる
```

### get_fn {#get_fn}

同じ関数を何度も呼ぶなら `std::function` として 1 回だけ取り出す `get_fn` が効率的です。

```cpp
// 引数なしの関数
auto func = io->get_fn<std::function<int()>>("/func");
if (func) {
  int result = func.value()();
  std::cout << "result = " << result << "\n";
}

// 複数の引数
auto sum_fn = io->get_fn<std::function<double(double, double)>>("/sum");
if (sum_fn) {
  double result = sum_fn.value()(7.0, 2.0);
  std::cout << "sum = " << result << "\n";
}

// 参照の引数
auto inc_fn = io->get_fn<std::function<void(int&)>>("/increment");
if (inc_fn) {
  int val = 5;
  inc_fn.value()(val);
  // val は 6 になる
}
```

## std::function をメンバーにする {#std-function}

`std::function` をメンバーに持たせるとラムダなどの呼び出せる物を境界の向こうへ見せられます。

```cpp
struct my_api {
  int x = 7;
  double y = 5.5;

  std::function<double(const int&, const double&)> f =
    [](const auto& i, const auto& d) { return i * d; };

  std::function<void()> init = [] {
    std::cout << "Initialization complete!\n";
  };
};

template <>
struct glz::meta<my_api> {
  using T = my_api;
  static constexpr auto value = object(
    "x", &T::x,
    "y", &T::y,
    "f", &T::f,
    "init", &T::init
  );
  static constexpr std::string_view name = "my_api";
};
```

取り出して呼びます。

```cpp
auto* f = io->get<std::function<double(const int&, const double&)>>("/f");
if (f) {
  int x = 7;
  double y = 5.5;
  double result = (*f)(x, y);       // 38.5
}

auto* init = io->get<std::function<void()>>("/init");
if (init) {
  (*init)();                        // "Initialization complete!" と出る
}
```

## 型の安全性 {#type-safety}

境界をまたぐときに最も怖いのは、2 つのコンパイルで型の配置が食い違うことです。Glaze は型の特徴をコンパイル時にハッシュにし、アクセスのたびに照合します。`std::any_cast` のような働きを**別々のコンパイルをまたいで**行う仕組みです。`std::any_cast` は別々にコンパイルされたコードのあいだの安全を保証しません。

ハッシュは 128 ビットで、複数の特徴から作ります。`get<T>()` や `call<Ret>()` はハッシュが一致するまでアクセスを許さず食い違うと `nullptr` かエラーを返します。

衝突の確率は登録した型が 1 万個のときで約 1.47 × 10⁻³¹ と、公式は計算しています。マンモス級の宝くじ（約 3.3 × 10⁻⁹）より桁違いに小さい値です。実用上は十分とされています。

### 何がハッシュに入るか {#hash-contents}

ハッシュには型の同一性として、`glz::meta` の `name`、`version`、`sizeof` の値、オブジェクト型ではすべてのメンバー名が入ります。コンパイラーの種類（clang・gcc・msvc）も入ります。ABI が違うかもしれないからです。さらに、標準の型特性が入ります。

- 自明さと配置: `is_trivial`・`is_standard_layout`
- 構築: `is_default_constructible`・`is_trivially_default_constructible`・`is_nothrow_default_constructible`
- コピーとムーブ: `is_trivially_copyable`・`is_move_constructible`・`is_trivially_move_constructible`・`is_nothrow_move_constructible`
- 破棄: `is_destructible`・`is_trivially_destructible`・`is_nothrow_destructible`
- そのほか: `has_unique_object_representations`・`is_polymorphic`・`has_virtual_destructor`・`is_aggregate`

どれか 1 つでもライブラリと呼び出し側で違えば、ハッシュが食い違って危険なアクセスを防ぎます。

### 名前 {#name}

型の名前は既定では `"Unnamed"` です。C++ での名前（少なくとも局所の名前空間まで）と同じにするのが勧められます。`const`・ポインター・参照の版の名前を作る仕組みもあり標準のコンテナの多くに対応しています。

```cpp
expect(glz::name_v<std::vector<float>> == "std::vector<float>");
```

名前を付けるには `glz::meta` に書きます。

```cpp
template <>
struct glz::meta<my_api> {
  static constexpr std::string_view name = "my_api";
};
```

クラスの中に局所の `glaze` 構造体を置く書き方もできます。

```cpp
struct my_api {
  struct glaze {
    static constexpr std::string_view name = "my_api";
  };
};
```

### 版 {#version}

型の版は既定ですべて `0.0.1` です。コンパイル時の検査では捉えられない変更をしたとき互換を**意図して壊す**ための印です。

```cpp
template <>
struct glz::meta<my_api> {
  static constexpr glz::version_t version{ 0, 0, 2 };
};
```

`name` や `value` と同じく局所の形でも書けます。ライブラリの管理では公式は次の使い方を勧めています。互換を壊す変更（構造の配置を変える・メンバーを消す）は major、後方互換の追加（新しいメンバー）は minor、不具合の修正（API の変更なし）は patch を上げます。

### 型名の例 {#name-examples}

型名の作られ方の例です。デバッグで食い違いを調べるときにこの形を知っておくと役立ちます。

```cpp
glz::name_v<int>           // "int32_t"
glz::name_v<double>        // "double"
glz::name_v<bool>          // "bool"

glz::name_v<const int>     // "const int32_t"
glz::name_v<int&>          // "int32_t&"
glz::name_v<const int&>    // "const int32_t&"
glz::name_v<int&&>         // "int32_t&&"

glz::name_v<int*>          // "int32_t*"
glz::name_v<const int*>    // "const int32_t*"

glz::name_v<std::vector<int>>                           // "std::vector<int32_t>"
glz::name_v<std::map<std::string, int>>                 // "std::map<std::string,int32_t>"
glz::name_v<std::unordered_map<uint64_t, std::string>>  // "std::unordered_map<uint64_t,std::string>"

glz::name_v<std::function<int(double)>>                 // "std::function<int32_t(double)>"
glz::name_v<std::function<void()>>                      // "std::function<void()>"
glz::name_v<std::function<double(const int&, const double&)>>
  // "std::function<double(const int32_t&,const double&)>"
```

### 食い違いを調べる {#debug-mismatch}

型が合わないと言われたら順に確かめます。1 つめは `glz::meta` の名前が両側で同じか。2 つめは版が同じか。3 つめはメンバーの名前がすべて同じか。4 つめは同じコンパイラーの種類か。5 つめは型の特性に影響する変更をしていないかです。

```cpp
// 調べるために、型の情報を出す
std::cout << "Type name: " << glz::name_v<my_api> << "\n";
std::cout << "Version: " << glz::version_v<my_api>.major << "."
          << glz::version_v<my_api>.minor << "."
          << glz::version_v<my_api>.patch << "\n";
std::cout << "Size: " << sizeof(my_api) << "\n";

// 実際のハッシュ
auto hash = glz::hash<my_api>();
std::cout << "Hash: " << std::hex << hash[0] << hash[1] << std::dec << "\n";
```

### 互換が壊れる変更 {#breaking}

コンパイラーの種類はハッシュに入るので、GCC で作った DLL を Clang の呼び出し側が使うと食い違いのエラーになります。これは**安全のための機能**です。コンパイラーが違うと同じ型でも ABI が違うかもしれないからです。同じ種類のコンパイラーで版が違うだけなら ABI が変わっておらず型の特性がすべて同じで、配置が同一ならたいてい動きます。

必ず互換が壊れる変更は `glz::meta` の型名の変更、major の版の増加、`sizeof(T)` の変更、メンバーの追加・削除・改名、メンバーの型の変更、非ポリモーフィックとポリモーフィックの切り替えです。壊れるかもしれない変更はメンバーの順序の変更（配置が変わる）、アラインメントの要求の変更、仮想関数の追加（型の特性が変わる）です。安全な変更は関数の実装だけの変更（シグネチャが同じ）と `glz::meta` にない private なメンバーの変更です。

## ポインターの自動の展開 {#unwrap}

メンバーがポインターのとき Glaze は指された先の値を直接得られるよう、自動で展開します。

```cpp
struct my_api {
  int x = 7;
  int* x_ptr = &x;
  std::unique_ptr<double> uptr = std::make_unique<double>(5.5);
  std::shared_ptr<std::string> sptr = std::make_shared<std::string>("hello");
};

template <>
struct glz::meta<my_api> {
  using T = my_api;
  static constexpr auto value = object(
    "x", &T::x,
    "x_ptr", &T::x_ptr,
    "uptr", &T::uptr,
    "sptr", &T::sptr
  );
  static constexpr std::string_view name = "my_api";
};
```

```cpp
auto io = (*iface)["my_api"]();

// 生ポインター: ポインターのポインターではなく、int へのポインターが返る
auto* x = io->get<int>("/x_ptr");
if (x) { std::cout << *x << "\n"; }          // 7

// unique_ptr: double へのポインターが返る
auto* y = io->get<double>("/uptr");
if (y) { std::cout << *y << "\n"; }          // 5.5

// shared_ptr: std::string へのポインターが返る
auto* s = io->get<std::string>("/sptr");
if (s) { std::cout << *s << "\n"; }          // "hello"
```

展開は再帰的です。`std::unique_ptr<std::shared_ptr<T>>` も `T` まで展開されます。

## 対応する標準の型 {#supported-types}

名前とハッシュに対応する標準の型は次のとおりです。コンテナは `std::vector`・`std::array`・`std::deque`・`std::list`、連想コンテナは `std::map`・`std::unordered_map`、スマートポインターは `std::unique_ptr`・`std::shared_ptr`、ほかに `std::optional`・`std::variant`・`std::tuple`・`std::span`・`std::function`・`std::string`・`std::string_view` です。

## 高度な使い方 {#advanced}

### JSON ポインターの経路 {#json-pointer}

パスは [JSON Pointer（RFC 6901）](https://tools.ietf.org/html/rfc6901) です。基本のパス、入れ子、配列の添字の例です。

```cpp
struct config {
  int port = 8080;
  std::string host = "localhost";
  std::vector<std::string> endpoints = {"api", "health", "metrics"};
};

auto* port = api->get<int>("/port");
auto* host = api->get<std::string>("/host");
```

入れ子のオブジェクトは `/` でつなぎます。

```cpp
struct database {
  std::string connection_string;
  int max_connections = 10;
};

struct app_config {
  database db;
  int port = 8080;
};

template <>
struct glz::meta<database> {
  using T = database;
  static constexpr auto value = glz::object(&T::connection_string, &T::max_connections);
  static constexpr std::string_view name = "database";
};

template <>
struct glz::meta<app_config> {
  using T = app_config;
  static constexpr auto value = glz::object(&T::db, &T::port);
  static constexpr std::string_view name = "app_config";
};

auto* conn_str = api->get<std::string>("/db/connection_string");   // 入れ子のメンバーへ
auto* max_conn = api->get<int>("/db/max_connections");
```

配列の要素は添字で指します。

```cpp
struct config {
  std::vector<int> ports = {8080, 8081, 8082};
};

auto* first_port = api->get<int>("/ports/0");
auto* second_port = api->get<int>("/ports/1");
```

キーに `/` や `~` が入るときはエスケープします。`~0` が `~`、`~1` が `/` を表します。`a/b` というキーは `/a~1b`、`m~n` は `/m~0n` で指します。

### 複雑な型 {#complex-types}

入れ子のスマートポインターは自動で展開されます。

```cpp
struct data {
  std::unique_ptr<std::shared_ptr<int>> value =
    std::make_unique<std::shared_ptr<int>>(std::make_shared<int>(42));
};

auto* val = api->get<int>("/value");   // unique_ptr<shared_ptr<int>>* ではなく、int* が返る
```

`std::optional` は値があれば中身へのポインター、なければ `nullptr` です。

```cpp
struct config {
  std::optional<std::string> api_key;
  std::optional<int> timeout;
};

template <>
struct glz::meta<config> {
  using T = config;
  static constexpr auto value = glz::object(&T::api_key, &T::timeout);
  static constexpr std::string_view name = "config";
};

auto* api_key = api->get<std::string>("/api_key");
if (api_key) {
  std::cout << "API Key: " << *api_key << "\n";
} else {
  std::cout << "API key not set\n";           // 値がないとき
}
```

`std::variant` は今入っている型を自分が知っている必要があります。違う型で `get` すれば `nullptr` です。

```cpp
struct config {
  std::variant<int, std::string, double> value = 42;
};

template <>
struct glz::meta<config> {
  using T = config;
  static constexpr auto value = glz::object(&T::value);
  static constexpr std::string_view name = "config";
};

auto* int_val = api->get<int>("/value");      // 今 int が入っていれば成功
if (int_val) { std::cout << "Value is int: " << *int_val << "\n"; }

auto* str_val = api->get<std::string>("/value");
if (str_val) { std::cout << "Value is string: " << *str_val << "\n"; }
```

`std::span` はベクターなどへのビューをそのまま取れます。

```cpp
struct data {
  std::vector<double> values = {1.0, 2.0, 3.0, 4.0, 5.0};
  std::span<double> view;

  data() : view(values) {}
};

template <>
struct glz::meta<data> {
  using T = data;
  static constexpr auto value = glz::object("values", &T::values, "view", &T::view);
  static constexpr std::string_view name = "data";
};

auto* span = api->get<std::span<double>>("/view");
if (span) {
  for (auto val : *span) { std::cout << val << " "; }
}
```

### 引数と戻り値の形 {#signatures}

メンバー関数の引数は値・左辺値参照・const 左辺値参照・右辺値参照のどれでもかまいません。

```cpp
struct api_type {
  void by_value(int x) { /* ... */ }
  void by_lvalue_ref(int& x) { ++x; }
  void by_const_lvalue_ref(const int& x) { /* ... */ }
  void by_rvalue_ref(int&& x) { /* ... */ }

  double sum_const_refs(const double& a, const double& b) { return a + b; }
  double sum_rvalue_refs(double&& a, double&& b) { return a + b; }
};

template <>
struct glz::meta<api_type> {
  using T = api_type;
  static constexpr auto value = glz::object(
    &T::by_value, &T::by_lvalue_ref, &T::by_const_lvalue_ref,
    &T::by_rvalue_ref, &T::sum_const_refs, &T::sum_rvalue_refs
  );
  static constexpr std::string_view name = "api_type";
};

int val = 10;
api->call<void>("/by_lvalue_ref", val);                 // val は 11 になる

auto result1 = api->call<double>("/sum_const_refs", 3.0, 4.0);
auto result2 = api->call<double>("/sum_rvalue_refs", 3.0, 4.0);
```

戻り値は値・参照・const 参照・ポインターのどれでもかまいません。参照の戻り値は `std::reference_wrapper` に包まれて返ります。

```cpp
struct api_type {
  int x = 42;

  int by_value() { return x; }
  int& by_reference() { return x; }
  const int& by_const_reference() { return x; }
  int* by_pointer() { return &x; }
};

auto val = api->call<int>("/by_value");
auto ref = api->call<int&>("/by_reference");
auto const_ref = api->call<const int&>("/by_const_reference");
auto ptr = api->call<int*>("/by_pointer");

if (ref) {
  std::cout << "Reference value: " << ref.value().get() << "\n";    // reference_wrapper の get()
}
```

自作の型も引数にできます。

```cpp
struct point {
  double x, y;
};

template <>
struct glz::meta<point> {
  using T = point;
  static constexpr auto value = glz::object("x", &T::x, "y", &T::y);
  static constexpr std::string_view name = "point";
};

struct geometry_api {
  double distance(const point& p1, const point& p2) {
    double dx = p2.x - p1.x;
    double dy = p2.y - p1.y;
    return std::sqrt(dx * dx + dy * dy);
  }
};

template <>
struct glz::meta<geometry_api> {
  using T = geometry_api;
  static constexpr auto value = glz::object("distance", &T::distance);
  static constexpr std::string_view name = "geometry_api";
};

point p1{0, 0};
point p2{3, 4};
auto dist = api->call<double>("/distance", p1, p2);   // 5.0
```

### 自前の API の実装 {#custom-api}

標準の実装は `glz::impl<T>` です。`glz::api` を継承して自分の実装も作れます（公式の例です）。

```cpp
#include "glaze/api/api.hpp"

struct custom_api : glz::api {
  std::map<std::string, int> data;

  std::pair<void*, glz::hash_t> get(const sv path) noexcept override {
    if (path == "/count") {
      static constexpr auto hash = glz::hash<int>();
      return {&data["count"], hash};          // ポインターと、その型のハッシュを返す
    }
    return {nullptr, {}};
  }

  bool contains(const sv path) noexcept override { return path == "/count"; }

  bool read(const uint32_t format, const sv path, const sv data) noexcept override {
    return true;                              // 独自の読み込み
  }

  bool write(const uint32_t format, const sv path, std::string& data) noexcept override {
    return true;                              // 独自の書き出し
  }

protected:
  bool caller(const sv path, const glz::hash_t type_hash, void*& ret,
              std::span<void*> args) noexcept override {
    return false;                             // 独自の関数呼び出し
  }

  std::unique_ptr<void, void (*)(void*)> get_fn(const sv path,
                                                 const glz::hash_t type_hash) noexcept override {
    return {nullptr, nullptr};                // 独自の関数の取得
  }
};
```

### 性能の工夫 {#api-perf}

同じ関数を何度も呼ぶなら毎回パスを引く `call` より `get_fn` で `std::function` を 1 回だけ取り出して使い回します。

```cpp
// 遅い: 呼ぶたびに std::function を作る
for (int i = 0; i < 1000; ++i) {
  auto result = api->call<int>("/compute", i);
}

// 速い: 1 回取り出して、何度も呼ぶ
auto compute_fn = api->get_fn<std::function<int(int)>>("/compute");
if (compute_fn) {
  for (int i = 0; i < 1000; ++i) {
    int result = compute_fn.value()(i);
  }
}
```

データのポインターも 1 回だけ引いて使い回します。

```cpp
// 遅い: 毎回パスを引く
for (int i = 0; i < 1000; ++i) {
  auto* value = api->get<int>("/counter");
  (*value)++;
}

// 速い: 1 回引いて使う
auto* counter = api->get<int>("/counter");
if (counter) {
  for (int i = 0; i < 1000; ++i) { (*counter)++; }
}
```

性能が要る直列化は JSON より BEVE です（公式は、JSON より速く出力も小さいと書いています）。書き出しは細かく何回も呼ぶよりルートで 1 回にまとめるほうが効率的です。

```cpp
std::string buffer;
api->write(glz::BEVE, "", buffer);     // 全体を 1 回で
api->read(glz::BEVE, "", buffer);
```

## 共有ライブラリの作り方 {#building}

### プラットフォームごとの違い {#platform}

書き出しのマクロは Glaze が自動で定義します。

```cpp
// glaze/api/api.hpp より
#if defined(_WIN32) || defined(__CYGWIN__)
#define DLL_EXPORT __declspec(dllexport)
#else
#define DLL_EXPORT
#endif

extern "C" DLL_EXPORT glz::iface_fn glz_iface() noexcept;
```

拡張子も自動です。Windows は `.dll`、macOS は `.dylib`、Linux は `.so` です。名前の付け方は Windows が `my_library.dll`（デバッグは `my_library_d.dll`）、macOS と Linux が `libmy_library.dylib/so`（デバッグは `libmy_library_d.dylib/so`）です。拡張子なしの名前で読み込むと接頭辞と拡張子が自動で付きます。

```cpp
// macOS では "libmy_library.dylib"、Windows では "my_library.dll" を読み込む
lib_loader.load("my_library");
```

### 読み込み方 {#loading}

3 通りあります。ディレクトリの全部を読み込む方法、1 つのファイルを読み込む方法、名前で読み込む方法です。

```cpp
// ディレクトリの全部
glz::lib_loader lib("/path/to/libraries");
auto api1 = lib["my_api"]();
auto api2 = lib["another_api"]();

// 1 つのファイル
glz::lib_loader lib2;
lib2.load("/path/to/my_library.dylib");
auto api = lib2["my_api"]();

// 名前で（接頭辞と拡張子は Glaze が付ける）
glz::lib_loader lib3;
lib3.load("my_library");
auto api3 = lib3["my_api"]();
```

### 1 つのライブラリに複数の API {#multi-api}

1 つの DLL から複数の API 型を書き出せます。

```cpp
// library.cpp
#include "glaze/api/impl.hpp"

struct math_api {
  double add(double a, double b) { return a + b; }
  double multiply(double a, double b) { return a * b; }
};

template <>
struct glz::meta<math_api> {
  using T = math_api;
  static constexpr auto value = glz::object(&T::add, &T::multiply);
  static constexpr std::string_view name = "math_api";
};

struct string_api {
  std::string concat(const std::string& a, const std::string& b) { return a + b; }
};

template <>
struct glz::meta<string_api> {
  using T = string_api;
  static constexpr auto value = glz::object(&T::concat);
  static constexpr std::string_view name = "string_api";
};

// 両方を書き出す
glz::iface_fn glz_iface() noexcept {
  return glz::make_iface<math_api, string_api>();
}
```

```cpp
glz::lib_loader lib("./bin");

auto math = lib["math_api"]();
auto str = lib["string_api"]();

auto result1 = math->call<double>("/add", 3.0, 4.0);
auto result2 = str->call<std::string>("/concat", "Hello", "World");
```

### 生存期間 {#lifetime}

`lib_loader` は読み込んだライブラリの生存期間を管理します。破棄されるとライブラリが外されます。

```cpp
{
  glz::lib_loader lib("/path/to/libs");
  auto api = lib["my_api"]();
  // API を使う...
} // lib_loader が壊れるとき、ライブラリも外される
```

手動で読み込むときも `lib_loader` が壊れるまで開いたままです。

```cpp
glz::lib_loader lib;
lib.load("library1");
lib.load("library2");
auto api1 = lib["api1"]();
auto api2 = lib["api2"]();
// lib_loader が壊れるまで、ライブラリは読み込まれたまま
```

`lib_loader` を壊したあとでそこから得た API のオブジェクトを使うと外された DLL のコードを呼びます。API を持ち回すときは `lib_loader` を先に壊さないようにします（公式の文書に明示はなく、DLL を外すという仕組みから筆者が補足しました）。

### デバッグとリリース {#debug-release}

`lib_loader` は `NDEBUG` マクロでデバッグ用の名前（`_d`）を使うかを決めます。

```cpp
// glaze/api/lib.hpp より
#ifdef NDEBUG
static std::string suffix = "";
#else
static std::string suffix = "_d";
#endif
```

デバッグでは `library_d.dll` / `liblibrary_d.dylib` をリリースでは `library.dll` / `liblibrary.dylib` を探します。CMake の `DEBUG_POSTFIX "_d"` と対応させます。

### エラー処理 {#api-errors}

読み込みのエラーは API が得られたかで確かめます。

```cpp
glz::lib_loader lib;
lib.load("/path/to/library.dylib");

if (lib["my_api"]) {
  auto api = lib["my_api"]();
} else {
  std::cerr << "Failed to load my_api\n";
}
```

実行時のエラーは戻り値で気づき `last_error()` で詳細を読みます。

```cpp
auto* x = api->get<int>("/x");
if (!x) {
  std::cerr << "Error: " << api->last_error() << "\n";
}

auto result = api->call<int>("/func");
if (!result) {
  std::cerr << "Error: " << api->last_error() << "\n";
}

// パスが存在するかを先に確かめられる
if (api->contains("/x")) {
  auto* x2 = api->get<int>("/x");
}
```

`get` は失敗で `nullptr`、`get_fn` と `call` は `expected<T, error_code>` を返します。

### 設計の心得 {#practices}

公式が挙げる心得を理由つきで書きます。

**ヘッダーを共有します。** 型の定義が両側で一致し、コンパイル時の検査が効きます。**版を付けます。** 互換を壊す変更のとき上げる印になります。**名前は目的が分かるものにします**（`database_api` など）。**関連する機能ごとに API を分けます。**

```cpp
// 良い: サブシステムごとに分ける
glz::make_iface<rendering_api, physics_api, audio_api>()

// 悪い: 何もかも 1 つの API に入れる
glz::make_iface<game_engine_api>()
```

`get()` の戻り値は必ず確かめます。`call()` と `get_fn()` の `expected` を活かして、エラーを扱います。固定幅の型を環境依存の型より選びます。API は進化するので前方・後方の互換を最初から考えます。実際に使う境界をまたいで試験します。

### 完全な例 {#full-example}

公式の「ユーザー管理」の例です。データ・スマートポインター・`std::function`・メンバー関数をすべて含みます。

```cpp
#include "glaze/api/impl.hpp"

struct user {
  std::string name;
  int age;
};

template <>
struct glz::meta<user> {
  using T = user;
  static constexpr auto value = glz::object("name", &T::name, "age", &T::age);
  static constexpr std::string_view name = "user";
};

struct user_management_api {
  std::vector<user> users;
  int user_count = 0;
  std::map<std::string, int> user_ids;

  std::unique_ptr<std::string> api_key = std::make_unique<std::string>("secret");   // 例の値

  std::function<bool(const user&)> validate_user = [](const user& u) {
    return !u.name.empty() && u.age > 0;
  };

  void add_user(const user& u) {
    users.push_back(u);
    user_count++;
  }

  user& get_user(int index) { return users.at(index); }

  int count_users() const { return user_count; }

  std::vector<std::string> get_user_names() const {
    std::vector<std::string> names;
    for (const auto& u : users) { names.push_back(u.name); }
    return names;
  }
};

template <>
struct glz::meta<user_management_api> {
  using T = user_management_api;
  static constexpr auto value = glz::object(
    "users", &T::users,
    "user_count", &T::user_count,
    "user_ids", &T::user_ids,
    "api_key", &T::api_key,
    "validate_user", &T::validate_user,
    "add_user", &T::add_user,
    "get_user", &T::get_user,
    "count_users", &T::count_users,
    "get_user_names", &T::get_user_names
  );

  static constexpr std::string_view name = "user_management_api";
  static constexpr glz::version_t version{1, 0, 0};
};

glz::iface_fn glz_iface() noexcept {
  return glz::make_iface<user_management_api>();
}
```

呼び出し側です。

```cpp
#include "glaze/api/lib.hpp"

int main() {
  glz::lib_loader lib("./libs");
  auto api = lib["user_management_api"]();

  user new_user{"Alice", 30};
  auto result = api->call<void>("/add_user", new_user);        // メンバー関数

  auto count = api->call<int>("/count_users");
  std::cout << "User count: " << count.value() << "\n";

  auto* users = api->get<std::vector<user>>("/users");         // データへ直接
  for (const auto& u : *users) {
    std::cout << u.name << " (" << u.age << ")\n";
  }

  auto* validator = api->get<std::function<bool(const user&)>>("/validate_user");
  user test_user{"Bob", 25};
  if ((*validator)(test_user)) { std::cout << "User is valid\n"; }

  std::string json;
  api->write(glz::JSON, "", json);                             // 状態の全体を JSON に
  std::cout << "API state:\n" << json << "\n";

  api->read(glz::JSON, "", R"({"user_count": 10})");           // 一部を書き換える
  auto* new_count = api->get<int>("/user_count");
  std::cout << "New count: " << *new_count << "\n";

  return 0;
}
```

公式は完全な動く例としてリポジトリの `tests/lib_test` を挙げています（クライアントの `lib_test.cpp`・共有の `interface.hpp`・ライブラリの `test_lib/test_lib.cpp` と、それぞれの `CMakeLists.txt`）。読んでいません。

## ゲームでの使いどころ {#game}

この仕組みはゲームでは次のような場面が考えられます（公式にゲームの記述はなく、筆者の想像です）。遊びに関わる部分（敵の挙動・アイテムの定義）を DLL に分けて、エディターから再ビルドして読み込み直す。設定の構造体をそのまま JSON で保存・復元する。デバッグ用のコンソールから `/player/hp` のようなパスで値を見る・書く。

注意点が 2 つあります。コンパイラーの種類がハッシュに入るので、本体と DLL を**同じ種類のコンパイラー**でビルドする必要があります。DLL を差し替えるたびに取り出したポインターや `std::function` は、古い DLL を指したままになるので、取り直します。

## よくあるミス

??? failure "get が nullptr を返す"
    **原因**: パスの綴りの誤り・型のハッシュの食い違い（名前・版・メンバー名・コンパイラー・型の特性）・`std::variant` で今入っていない型を指定した。
    **対処**: `last_error()` を読む。`contains()` でパスの有無を先に確かめる。「食い違いを調べる」の順で確かめる。

??? failure "DLL を作り直したら、呼び出し側が落ちる"
    **原因**: 構造体を変更したのに、名前と版が同じ。検査をすり抜ける変更（`glz::meta` にないメンバーの変更など）をした。
    **対処**: 互換を壊す変更のときは `version` を上げる。両側を同じヘッダーでビルドし直す。

??? failure "GCC の DLL を Clang の本体が読めない"
    **原因**: コンパイラーの種類もハッシュに入る。ABI が違うかもしれないので、拒否される。
    **対処**: 同じコンパイラーの種類で作る。

??? failure "デバッグのビルドで DLL が見つからない"
    **原因**: `NDEBUG` がないと `_d` の接尾辞のついた名前を探す。
    **対処**: CMake で `DEBUG_POSTFIX "_d"` を設定する。

## これだけ覚える

- 共有ヘッダーに型と `glz::meta`（`name`・`version`）を書く。DLL は `glz_iface()` だけ書き出す。
- 呼び出し側は `lib_loader` → `lib["名前"]()` → `get<T>("/パス")`・`call<R>("/パス", ...)`。
- 型のハッシュ（128 ビット）が、別のコンパイルをまたいだ安全を守る。互換を壊したら `version` を上げる。
- 同じ関数・値は `get_fn`・`get` で 1 回だけ取り出して使い回す。大きな入出力は BEVE。
- 本体と DLL は同じ種類のコンパイラーで作る。

## 関連ページ

- [Glaze](glaze.md)
- [Glaze：RPC・HTTP・性能](glaze-network.md)
- [Glaze：性能・サイズ・補助の道具](glaze-perf.md)
- [Glaze：JSON の詳細](glaze-json.md)
- [Glaze：ほかの形式](glaze-formats.md)

## 参考資料

Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>、v9.1.0 の時点）の次の文書を全部読んで書きました。

- `docs/glaze-interfaces.md`
- `docs/building-shared-libraries.md`
- `docs/advanced-api-usage.md`

読んでいない範囲（解説していません）: `tests/lib_test` の実際のソースと CMake、`glz::impl<T>` と `make_iface` の実装、ハッシュの計算の詳細、`lib_loader` の内部（`dlopen` などの呼び出し）。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。「ゲームでの使いどころ」と `lib_loader` の生存期間についての注意は、公式にない筆者の補足です。
