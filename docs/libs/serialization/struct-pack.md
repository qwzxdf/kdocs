---
title: yalantinglibs（struct_pack・バイナリ・速さ重視）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# yalantinglibs（struct_pack・バイナリ・速さ重視）

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-20">C++20 推奨（C++17〜）</span>
`#include <ylt/struct_pack.hpp>`
</div>

**yalantinglibs**（ヤランティンリブス）は、Alibaba が公開している C++ のライブラリ集で、その中の struct_pack がとても速いバイナリシリアライザです。[zpp_bits](zpp-bits.md) と同じく、構造体なら何も書かなくても `struct_pack::serialize(obj)` の 1 行で保存でき、速さも同じくらいのトップクラスです。zpp_bits との一番の違いは、データの先頭に型の形から計算したハッシュ値を入れることです。これにより、「違う形の構造体で読もうとした」ことを読み込みのときに検出できます。また、`compatible` という互換フィールドを使うと、構造体の最後にメンバを足しても古いデータを読めるようになります。速さと安全性のバランスがよく、セーブデータにも通信にも使いやすいライブラリです。

!!! tip "ポイント"
    - <strong>保存は `struct_pack::serialize(obj)`、読み込みは `struct_pack::deserialize<T>(buffer)`。</strong> 構造体なら何も書かなくてよい。
    - 読み込みの結果は **`expected`**（値かエラー）で返る。例外は投げない。
    - データに型のハッシュが入るので、形が違う構造体で読むとエラーで分かる。
    - 後からメンバを足すなら、最後に `struct_pack::compatible<T, バージョン>` で足す。
    - private メンバがあるクラスは `YLT_REFL(型, メンバ...)` で対応させる。
    - `std::string_view` / `std::span` のメンバは、読み込むとバッファを指す（コピーしない）ので、バッファの寿命に注意。

!!! info "このページを読む前に"
    [シリアライズの概要](../../engine/serialization/index.md) と [zpp_bits](zpp-bits.md) を先に読むと、違いが分かりやすいです。読み込みの結果は [std::expected](../../stl/utilities/expected.md) とほぼ同じ使い方です。

## 導入

### Visual Studio で導入する（最初に読む）

Visual Studio を使っているなら、ここから読みます。ライブラリを入れる基本の手順は [Visual Studio：外部ライブラリの入れ方](../../vs/libraries.md) にまとめています。ここでは yalantinglibs（struct_pack） だけの部分を書きます。

=== "ファイルを置く"

    1. [GitHub](https://github.com/alibaba/yalantinglibs) の **`include` フォルダー**（`ylt/struct_pack.hpp` など）を `third_party/yalantinglibs/include/` に置く
    2. プロジェクトのプロパティを開き（[画面つきの手順](../../vs/include-dirs.md#additional)）、構成を すべての構成、プラットフォームを x64 にする
    3. C/C++ → 全般 → 追加のインクルード ディレクトリ に、`$(SolutionDir)third_party\yalantinglibs\include` を追加する
    4. `#include <ylt/struct_pack.hpp>` と書いてビルドする

=== "vcpkg"

    1. 初回だけ、Developer PowerShell で `vcpkg integrate install` を実行する（[準備](../../vs/libraries.md#vcpkg)）
    2. ライブラリを入れる

        ```powershell
        vcpkg install yalantinglibs:x64-windows
        ```

        （マニフェスト モードなら、`vcpkg.json` の `dependencies` に `"yalantinglibs"` を足す）
    3. プロジェクトには何も設定せずに、`#include <ylt/struct_pack.hpp>` と書けば使える

!!! note "C++ の設定"
    C++20 を推奨します（C++17 でも動く機能がありますが、一部は C++20 が必要です）。C++ 言語標準を `/std:c++latest` にします（[設定](../../vs/settings.md)）。

### そのほかの方法（CMake など）

struct_pack はヘッダオンリーです。yalantinglibs の他の部分（RPC、HTTP など）は使わなくてもかまいません。

=== "vcpkg"

    ```text
    vcpkg install yalantinglibs
    ```

    ```cmake
    find_package(yalantinglibs CONFIG REQUIRED)
    target_link_libraries(my_game PRIVATE yalantinglibs::yalantinglibs)
    target_compile_features(my_game PRIVATE cxx_std_20)
    ```

=== "CMake FetchContent"

    ```cmake
    include(FetchContent)
    FetchContent_Declare(
      yalantinglibs
      GIT_REPOSITORY https://github.com/alibaba/yalantinglibs.git
      GIT_TAG main  # 本番ではタグを固定する
      GIT_SHALLOW TRUE)
    set(BUILD_EXAMPLES OFF)
    set(BUILD_BENCHMARK OFF)
    set(BUILD_UNIT_TESTS OFF)
    FetchContent_MakeAvailable(yalantinglibs)
    target_link_libraries(my_game PRIVATE yalantinglibs::yalantinglibs)
    ```

=== "フォルダを直接置く"

    リポジトリの `include` フォルダの中身（`ylt/` など）をプロジェクトにコピーして、インクルードディレクトリに追加します。

!!! note "yalantinglibs に入っているもの"
    | ライブラリ | 何をする |
    | --- | --- |
    | struct_pack | バイナリのシリアライズ（このページ） |
    | struct_json / struct_yaml / struct_xml | 構造体を JSON / YAML / XML と自動で変換 |
    | struct_pb | Protocol Buffers 形式 |
    | coro_rpc / coro_http | C++20 コルーチンを使った通信 |

    同じ「リフレクション」（`YLT_REFL`）の仕組みを使うので、struct_pack と struct_json を同じ構造体で使い分けることもできます。

## 関数一覧

| 関数・型 | 重要度 | 何をする |
| --- | --- | --- |
| [`serialize`](#serialize) | <span class="rank rank-must">必須</span> | オブジェクトをバイト列にする |
| [`deserialize`](#deserialize) | <span class="rank rank-must">必須</span> | バイト列からオブジェクトを作る（expected で返す） |
| [`deserialize_to`](#deserialize_to) | <span class="rank rank-often">よく使う</span> | 既存のオブジェクトに読み込む |
| [`serialize_to`](#serialize_to) | <span class="rank rank-often">よく使う</span> | 既存のバッファ・ファイルに書き足す |
| [`compatible`](#compatible) | <span class="rank rank-often">よく使う</span> | 後から足しても古いデータを読めるメンバ |
| [`YLT_REFL`](#ylt_refl) | <span class="rank rank-often">よく使う</span> | クラスのメンバを教える（private メンバ用） |
| [`get_needed_size`](#get_needed_size) | <span class="rank rank-sometimes">たまに</span> | 保存に必要なバイト数を計算する |
| [`get_field`](#get_field) | <span class="rank rank-rare">知ってるだけ</span> | 全部読まずに、1 つのメンバだけ読む |
| [`var_int32_t`](#var_int32_t) | <span class="rank rank-sometimes">たまに</span> | 小さい数を少ないバイトで書く整数型 |
| [`trivial_view`](#trivial_view) | <span class="rank rank-rare">知ってるだけ</span> | 読み込みでコピーせずにバッファを指す |
| [`sp_config`](#sp_config) | <span class="rank rank-rare">知ってるだけ</span> | 型の情報を入れるかなどの設定 |

## よくある使い方

```cpp
#include <print>
#include <string>
#include <vector>

#include <ylt/struct_pack.hpp>

struct Player {
  std::string name;
  int level = 1;
  std::vector<int> items;
};  // 何も書かなくてよい

int main() {
  Player player{"Alice", 12, {101, 205, 330}};

  // 保存：std::vector<char> が返る
  std::vector<char> buffer = struct_pack::serialize(player);

  // 読み込み：値かエラーのどちらかが返る
  auto result = struct_pack::deserialize<Player>(buffer);
  if (!result.has_value()) {
    std::println("読み込みに失敗しました");
    return 1;
  }
  const Player& loaded = result.value();
  std::println("{} Lv.{} {}", loaded.name, loaded.level, loaded.items);
}
```

```text title="実行結果"
Alice Lv.12 [101, 205, 330]
```

### ファイルに保存する

`serialize_to` と `deserialize` は、`std::ofstream` / `std::ifstream` にも直接使えます。

```cpp
#include <fstream>

#include <ylt/struct_pack.hpp>

bool SaveGame(const SaveData& save, const char* path) {
  std::ofstream file(path, std::ios::binary);
  if (!file) {
    return false;
  }
  struct_pack::serialize_to(file, save);
  return static_cast<bool>(file);
}

bool LoadGame(SaveData& save, const char* path) {
  std::ifstream file(path, std::ios::binary);
  if (!file) {
    return false;
  }
  auto error = struct_pack::deserialize_to(save, file);
  return !error;  // エラーが無ければ成功
}
```

## 型のハッシュ：形が違うデータを見分ける

struct_pack は、保存するときに<strong>データの先頭に 4 バイトの「型のハッシュ値」</strong> を書きます。ハッシュ値は、構造体のメンバの型と順番からコンパイル時に計算されます。

| 型のハッシュ（4 バイト） | （必要なら）追加の情報 | name | level | items | … |
| --- | --- | --- | --- | --- | --- |
| Player の形（`string`, `int`, `vector<int>`）から計算した値 | 型の情報 | データ | データ | データ | |

読み込むときに、読もうとしている型のハッシュ値と比べて、違っていればエラーにします。

```cpp
#include <print>
#include <string>
#include <vector>

#include <ylt/struct_pack.hpp>

struct Player {
  std::string name;
  int level = 1;
  std::vector<int> items;
};

struct Enemy {
  std::string name;
  float hp = 0.0f;  // int ではなく float
};

int main() {
  auto buffer = struct_pack::serialize(Player{"Alice", 12, {101}});

  auto as_player = struct_pack::deserialize<Player>(buffer);
  auto as_enemy = struct_pack::deserialize<Enemy>(buffer);  // 形が違う

  std::println("Player として: {}", as_player.has_value());
  std::println("Enemy として: {}", as_enemy.has_value());
}
```

```text title="実行結果"
Player として: true
Enemy として: false
```

- ハッシュはメンバの名前ではなく型と順番から作られます。メンバの名前を変えても、同じデータを読めます。
- 逆に、`int` を `float` に変える、メンバを並べ替える、間にメンバを足す、といった変更をすると、古いデータはエラーとして読めなくなります（でたらめな値にならないのが [zpp_bits](zpp-bits.md) との違いです）。
- 4 バイトのハッシュなので、ごくまれに違う型でも同じ値になることはあり得ます。完全な検証ではなく、「間違いに気づくための仕組み」と考えます。

## バージョン管理：compatible

ハッシュのおかげで間違いには気づけますが、「メンバを足したら古いセーブが全部読めない」のでは困ります。そこで、**後から足すメンバは `struct_pack::compatible<T, バージョン番号>`<strong> という型にして、</strong>構造体の最後に**足します。

```cpp
#include <print>
#include <string>

#include <ylt/struct_pack.hpp>

// リリースしたときの形
struct SaveV1 {
  std::string name;
  int level = 1;
};

// 後から gold を足した形
struct SaveV2 {
  std::string name;
  int level = 1;
  struct_pack::compatible<int, 20260401> gold;  // 最後に足す。番号は日付など増えていく値
};

int main() {
  // 古い形で保存したデータを新しい形で読む
  auto old_data = struct_pack::serialize(SaveV1{"Alice", 12});
  auto loaded = struct_pack::deserialize<SaveV2>(old_data);
  if (loaded.has_value()) {
    const SaveV2& save = loaded.value();
    std::println("{} Lv.{} gold あり: {}", save.name, save.level, save.gold.has_value());
    std::println("gold = {}", save.gold.value_or(0));
  }
}
```

```text title="実行結果"
Alice Lv.12 gold あり: false
gold = 0
```

- `compatible` は `std::optional` と同じように使えます（`has_value()`、`value()`、`value_or()`、`*` など）。古いデータには値が無いので、空になります。
- `compatible` のメンバはハッシュの計算に入りません。 そのため、足しても古いデータとハッシュが一致します。
- バージョン番号は、足すたびに大きくなる数にします（`20260401` のような日付がおすすめ）。同じ番号のものはまとめて扱われます。
- 新しいデータを古いプログラムで読むこともできます（知らない `compatible` の部分は読み飛ばされます）。

!!! warning "compatible でできないこと"
    - 最後以外の場所に足すことはできません（必ず最後に足していきます）。
    - 普通のメンバの削除・型の変更・並べ替えはできません。その場合は、古い形の構造体を残しておいて、[zpp_bits のページ](zpp-bits.md#バージョン管理) と同じように変換します。

## 自作のクラスを対応させる

- 何も書かない: 集成体（`struct` で全部 public、コンストラクタなし）
- `YLT_REFL(型, メンバ...)`: コンストラクタがある、private メンバがある、保存するメンバを選びたい

```cpp
class Enemy {
 public:
  Enemy() = default;
  Enemy(std::string name, int hp) : name_(std::move(name)), hp_(hp) {}

 private:
  std::string name_;
  int hp_ = 10;
  float cache_ = 0.0f;  // 保存しない

  // 保存するメンバを並べる（クラスの中に書くと private も使える）
  YLT_REFL(Enemy, name_, hp_);
};
```

!!! note "古い名前のマクロ"
    古いバージョンでは `STRUCT_PACK_REFL` という名前のマクロでした。インターネットの古い記事ではこちらが使われていることがあります。

## 対応している型

| 型 | 備考 |
| --- | --- |
| 数値、`bool`、enum | そのまま |
| `std::string`、`std::vector`、`std::list`、`std::deque` | 要素数 + 中身 |
| `std::map`、`std::set`、`std::unordered_map` など | 要素数 + 中身 |
| `std::array`、C 配列 | 中身だけ |
| `std::optional`、`std::variant`、`std::expected` | 有無・種類の番号 + 値 |
| `std::unique_ptr` | 有無 + 中身 |
| `std::pair`、`std::tuple` | 中身を順番に |
| `std::string_view`、`std::span` | 読み込むと**バッファを指す**（コピーしない） |
| 構造体（ネストしたものも） | メンバを順番に |

普通のポインタ（`T*`）と `std::shared_ptr` は保存できません。

## エラー処理

struct_pack は**例外を投げません**。エラーは戻り値で返ります。

| 関数 | 戻り値 |
| --- | --- |
| `deserialize<T>(...)` | `expected<T, エラーコード>`。`has_value()` で成功か分かる |
| `deserialize_to(obj, ...)` | エラーコード。`if (error)` で失敗が分かる |

- `struct_pack::errc::no_buffer_space`: データが途中で切れている
- `struct_pack::errc::invalid_buffer`: データが壊れている（ありえない値、要素数など）
- `struct_pack::errc::hash_conflict`: 型のハッシュが一致しない（違う形の型で読んだ）

エラーコードの型や細かい名前はバージョンによって少し違うので、まずは「成功か失敗か」で分岐するのが簡単です。

## 速さとサイズの特徴

- 速さ: 速い。数値だけの配列は memcpy でまとめてコピー
- サイズ: 型のハッシュ（4 バイト）が増えるが、要素数は中身に合わせて小さく書かれる
- 安全性: 型のハッシュで、形の違うデータを読み込み時に検出できる
- ゼロコピー: `std::string_view` / `std::span` / `trivial_view` のメンバは、読み込みでコピーしない
- コンパイル時間: テンプレートを多く使うので長め

## 型システムの全体（公式 Type System） {#type_system}

上の「対応している型」は、よく使う型を並べた早見表です。ここでは、公式の Type System のページを読んで、型の分類を、1 つずつ書きます。struct_pack は、**型の名前ではなく、型が満たす条件で分類**します。`std` の型でも、サードパーティの型でも、条件を満たせば、同じ扱いで保存できます。たとえば、`folly::flat_vector` のような独自のコンテナーが、そのままシーケンス コンテナーとして扱われます。

### 基本の型 {#basic_types}

基本の型は、幅が決まった整数・浮動小数点数・文字・`bool`・enum・空の型です。符号つきの整数は 2 の補数、符号なしは元の値で書かれます。`int8_t` から `int64_t` と、`uint8_t` から `uint64_t` に加えて、GCC と Clang では `int128_t` と `uint128_t` も使えます（MSVC では使えません）。浮動小数点数は、`float` が IEEE-754 の単精度、`double` が倍精度です。文字は `char8_t`・`char16_t`・`char32_t` と、環境によって幅が変わる `wchar_t` で、元の値のままです。`enum` と `enum class` は、土台の整数型と同じ書き方になります。`std::monostate` は空の型で、大きさが 0 です。

可変長の整数は、別の型として用意されています。`struct_pack::var_uint32_t` と `var_uint64_t` は varint で、`var_int32_t` と `var_int64_t` は zigzag を重ねた varint です。小さい値が多いデータでは、4 バイトや 8 バイトを、1 バイトに近づけられます。

### 条件で決まる型 {#constrained_types}

公式は、次の分類を挙げています。それぞれ、必要なメンバーと、その型の扱いがあります。

シーケンス コンテナー（container）は、`std::vector`・`std::list`・`std::deque` などです。`value_type`・`size()`・`begin()`・`end()` を持ち、set・map・文字列の条件には当てはまらず、`value_type` が、保存できる型であることが条件です。メモリが連続しているなら、要素を 1 つずつではなく、memcpy でまとめて書きます。

set（`std::set`・`std::unordered_set`・`std::multiset`・`boost::container::flat_set` など）は、`value_type` と `key_type` を持つものです。map（`std::map`・`std::unordered_map`・`std::multimap`・`boost::container::flat_map` など）は、`value_type` と `mapped_type` を持ち、両方が保存できる型でなければなりません。

文字列は、`std::string`・`std::string_view`・`folly::string`・`boost::container::string` と、ワイド文字や UTF 文字の文字列です。文字の `value_type` と、`size()`・`begin()`・`end()`・`length()`・`data()` が必要です。連続したメモリなら、memcpy で書きます。**`std::string_view` に読み込むと、コピーのない参照になります**（バッファが消えたあと使えない点に注意します）。

配列は、C の配列と、`size()` を持って `std::tuple_size` を特殊化した型（`std::array` など）です。要素数は型に含まれているので、書かれません。`optional` は `std::optional` と `boost::optional` です。**空の `optional` は、小さく圧縮されて書かれます**。`variant` は `std::variant` だけで、候補の型がすべて保存できる型であることが条件です。

`expected` は、`std::expected` と `tl::expected` です。`value_type`・`error_type`・`unexpected_type` と、`has_value()`・`error()`・`value()` を持ちます（`value_type` が `void` のときは `value()` は不要）。書かれる大きさは、`value_type` と `error_type` の大きい方に依存します。`unique_ptr` は `std::unique_ptr` で、`operator*` と `element_type` を持ち、コピー代入できないことが条件です。**null の `unique_ptr` は、圧縮されて書かれます**。`bitset` は、`flip()`・`set()`・`reset()`・`count()` と、`constexpr` の `size()` を持つ型で、8 ビットを 1 バイトに詰めた、つぎはぎのない配置が条件です。公式の概要の表には載っていませんが、本文には書かれています。

### 構造体の型 {#struct_types}

`struct`・`class`・`std::tuple`・`tuplet::tuple`・`std::pair` が、構造体として扱えます。メンバーは **256 個まで**で、広げる方法は、公式の別のページ（struct pack tips）にあるとされていますが、そのページは読んでいません。入れ子の構造体も使え、すべてのメンバーが保存できる型であることが条件です。

**トリビアルな構造体**は、すべてのメンバーがトリビアルで、`YLT_REFL` に登録されていない構造体です。トリビアルな型は、基本の型・トリビアルな型の配列・`trivial_view<T>`・トリビアルな構造体です。トリビアルな構造体は、型の情報にメモリのアライメントも含まれます。**アライメントが違えば、並びが同じでも別の型として扱われ、読むときに検出されます**。たとえば、`#pragma pack(1)` を付けた構造体は、既定のアライメントの同じ構造体とは、一致しません。`YLT_REFL` で登録した型と、`std::tuple` は、トリビアルな構造体ではありません。並びが同じでも、型の符号が別になることがあります。

### 型の情報とハッシュ {#type_hash}

型の確認は、静的リフレクションで型の木を作り、コンパイル時に型を表す文字列にして、その文字列の 32 ビットの MD5 を取って行います。ハッシュは、書き出しの先頭に保存され、読むときに比べられます。整数 1 つの比較なので、読み込みの費用はほとんどかかりません。違っていたら `struct_pack::errc::invalid_argument` が返ります。`compatible<T>` を根にする部分木は、型を表す文字列から外されるので、互換用のフィールドを足しても、ハッシュは変わりません。

**ハッシュの衝突は、起こりえます**。まったく違う型どうしで、およそ 2^(-31) の確率です。衝突すると、未定義動作です。デバッグ モードでは、struct_pack が、型を表す文字列全体と、全体のチェックサムも保存するので、テストの段階で間違いに気づけます。このため、**デバッグ ビルドの出力は、リリース ビルドの出力と、レイアウトが違います**（次の節）。

## バイト レイアウト（公式 Layout） {#layout}

保存されるバイト列の中身を、公式の Layout のページに沿って書きます。**公式のバイト図は画像で、テキストとして取得できなかったので、図は再現していません**。

### 全体の形 {#layout_overall}

既定の形は、先頭の 4 バイトの型ハッシュと、そのあとに続くデータ本体です。この形になるのは、互換用のフィールド（`compatible`）が無く、型の情報を全部は付けず、コンテナーの最大の長さが 256 未満のときです。それ以外のときは、型ハッシュの後ろに、メタ情報が入ります。

型ハッシュは、上位の 31 ビットが、型の情報の MD5 の上位で、**一番下の 1 ビットが、メタ情報があるかどうかの旗**です。この旗のおかげで、読む側は、メタ情報の有無を、データを見ずに判断できます。

メタ情報は、1 バイトのヘッダーと、必要なら続くフィールドです。ヘッダーの `DATA_SIZE`（2 ビット）は、全体のデータ長のフィールドの有無と幅です。`ADD_TYPE_INFO`（1 ビット）は、型の情報を全部付けるかどうかで、リリースでは 0、デバッグでは 1 で、利用者も設定できます。`LEN_SIZE`（2 ビット）は、コンテナーの要素数のフィールドの幅（1・2・4・8 バイト）です。`RESERVED`（3 ビット）は予約です。ヘッダーの後ろには、全体のデータ長（幅は `DATA_SIZE` で決まる）と、型の情報の全文（`'\0'` で終わる文字列で、その MD5 が型ハッシュの上位 31 ビットの元）が続きます。

つまり、デバッグ ビルドの出力は、型の情報が付くぶん大きく、リリースの出力とは違います。同じバイナリで書いて読む分には問題になりませんが、デバッグ版とリリース版が、互いにデータをやり取りする場面は、レイアウトの違いを知っておくと混乱しません。読む側は、メタ情報を見て自分で判断するので、読むこと自体はどちらの版でもできる、と公式の記述（旗とメタ情報で自己記述的）から読み取れますが、公式が明言しているわけではありません。

### 基本の型の書き方 {#layout_basic}

符号なし整数（`uint8_t` から `uint64_t`）は、1・2・4・8 バイトで元の値のまま、符号つき整数は同じ幅で 2 の補数です。`var_uint32_t` と `var_uint64_t` は、varint で 1〜5 バイトと 1〜10 バイト、`var_int32_t` と `var_int64_t` は zigzag を重ねた varint で、幅は同じです。`float` は 4 バイト、`double` は 8 バイトで、IEEE 754 です。`char8_t`・`char16_t`・`char32_t` は、1・2・4 バイトで、`wchar_t` は環境によります。enum は土台の整数と同じ、`bool` は 1 バイトで、すべてのビットが 0 なら偽、それ以外は真です。

### 構造体の書き方 {#layout_struct}

トリビアルでない構造体（トリビアルでないメンバーを持つものや、`std::tuple`）は、メンバーを順番に書きます。トリビアルな構造体（すべてのメンバーがトリビアルで、タプルでない）は、**C の構造体と同じメモリ配置**です。そのため、パディングも含まれます。たとえば、`struct { std::uint8_t a; std::uint32_t b; }` なら、既定のアライメントでは、本体が 8 バイトになり、型ハッシュを足して合計 12 バイトになります（これは、公式の「C の構造体と同じ配置」の記述から計算した値で、公式の例ではありません）。アライメントは、`alignas` と `#pragma pack` で変えられるほか、`struct_pack::alignment<T>` と `struct_pack::pack_alignment<T>` の特殊化でも指定できます。パディングの無駄を減らしたいなら、メンバーを大きい順に並べるか、`pack` を指定します。

### コンテナーほかの書き方 {#layout_containers}

固定長の配列（C の配列・`std::array`・`std::span<T, N>`）は、長さを書かず、要素を順番に書くだけです。シーケンス コンテナー（`vector`・`deque`・`list`・`string`・`string_view`・`span<T>`）は、`size_type` で要素数を書いてから、要素を並べます。set は要素数とキー、map は要素数とキーと値の組です。`optional<T>` は、真偽値の有無の旗のあと、値があれば値が続きます。`variant` は、1 バイトの添字のあとに、その型の中身です。`expected<T, E>` は真偽値で、真なら `T`、偽ならエラーが続きます。`monostate` は長さ 0 です。`bitset` の書き方は、そのページには書かれていませんでした。

### 互換用の `compatible` の書き方 {#layout_compatible}

`compatible<T>` で足したフィールドは、オブジェクトの**末尾**に置かれます。これがあるときは、全体のデータ長が、メタ情報に保存されます。並び順は、バージョン番号の小さい順で、同じ番号なら宣言した順です。それぞれ `optional<T>` のように書かれます。読むとき、自分の知らない新しいフィールドは、全体のデータ長を使って**読み飛ばされ**、書かれていない古いデータの分は、空の値として読まれます。

互換性の規則（足すだけ・変えない・消さない）と使い方は、上の「バージョン管理：compatible」の節にあります。

### 読めなかった範囲 {#struct_pack_unread}

公式の Type System・Layout・Introduction は読みました。要件（コンパイラーの版と C++ の規格）と、ベンチマークの数値は、Introduction のページに書かれておらず、グラフだけでした。struct pack tips のページ（フィールド数 256 の拡張など）は、読んでいません。

## 関数の詳しい説明

### serialize {#serialize}

```cpp
template <typename Buffer = std::vector<char>, typename... Args>
Buffer serialize(const Args&... args);

template <uint64_t conf, typename Buffer = std::vector<char>, typename... Args>
Buffer serialize(const Args&... args);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `Buffer` | 型引数 | 結果を入れるコンテナの型。`std::vector<char>`（デフォルト）、`std::string`、`std::vector<std::byte>` など |
| `conf` | 型引数 | 設定（[sp_config](#sp_config)） |
| `args` | `const Args&...` | 保存するオブジェクト。複数渡すと `std::tuple` として保存される |

- **戻り値:** 保存したバイト列
- 複数渡したときは、読み込みも `deserialize<A, B>(buffer)` のように同じ型の並びで読みます。

### deserialize {#deserialize}

```cpp
template <typename T, typename... Args, typename View>
expected<T, err_code> deserialize(const View& view);

template <typename T, typename... Args>
expected<T, err_code> deserialize(const char* data, size_t size);

template <typename T, typename... Args, typename Reader>
expected<T, err_code> deserialize(Reader& reader);  // std::ifstream など
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `T` | 型引数 | 読み込む型 |
| `view` | `View` | バイト列（`std::vector<char>`、`std::string`、`std::span` など） |
| `data`, `size` | `const char*`, `size_t` | バイト列の先頭と大きさ |
| `reader` | `Reader&` | 読み込み元のストリーム |

- 戻り値: 成功なら `T` の値、失敗ならエラーコードを持つ `expected`
- `T` を作ってから中身を埋めるので、`T` はデフォルトコンストラクタが必要です。
- `std::string_view` のメンバはバッファを指すので、`view` を消すと壊れます。

### deserialize_to {#deserialize_to}

```cpp
template <typename T, typename View>
err_code deserialize_to(T& t, const View& view);

template <typename T, typename Reader>
err_code deserialize_to(T& t, Reader& reader);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `t` | `T&` | 読み込み先のオブジェクト |
| `view` / `reader` | `View` / `Reader&` | 読み込み元 |

- 戻り値: エラーコード。成功なら `false` として評価される（`if (error)` で失敗）
- 毎フレーム同じオブジェクトに読み込む（通信の受信など）ときに、オブジェクトを作り直さずに済みます。vector などの容量も再利用されます。
- 失敗したとき、`t` は途中まで書き換わっていることがあります。失敗したら `t` を使わないようにします。

### serialize_to {#serialize_to}

```cpp
template <typename Buffer, typename... Args>
void serialize_to(Buffer& buffer, const Args&... args);

template <typename Writer, typename... Args>
void serialize_to(Writer& writer, const Args&... args);  // std::ofstream など
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `buffer` | `Buffer&` | 書き込み先のコンテナ。後ろに書き足される |
| `writer` | `Writer&` | 書き込み先のストリーム |
| `args` | `const Args&...` | 保存するオブジェクト |

- 既存のバッファの後ろに書き足すので、「ヘッダを書いてから本体を書く」ような使い方ができます。
- 同じバッファを使い回すと、メモリの再確保が減ります（`buffer.clear()` してから書く）。

### compatible {#compatible}

```cpp
template <typename T, uint64_t version = 0>
struct compatible : public std::optional<T> { /* ... */ };
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `T` | 型引数 | 中身の型 |
| `version` | `uint64_t` | 足したときのバージョン番号。足すたびに大きくする |

- 後から足したメンバ用の型です。`std::optional` を継承しているので、同じように使えます。
- 構造体の最後に置きます。複数足すときは、バージョン番号が小さい順に並べます。
- ハッシュの計算に入らないので、足しても古いデータを読めます。

### YLT_REFL {#ylt_refl}

```cpp
YLT_REFL(Type, member1, member2, ...);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `Type` | 型 | クラスの名前 |
| `member...` | メンバ変数 | 保存するメンバ（並べた順番に保存される） |

- クラスの中に書くと private メンバも使えます。クラスの外（同じ名前空間）に書くこともできます（その場合は public メンバだけ）。
- 並べたメンバだけが保存されるので、キャッシュなどを保存から外せます。

### get_needed_size {#get_needed_size}

```cpp
template <typename... Args>
serialize_buffer_size get_needed_size(const Args&... args);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `args` | `const Args&...` | 保存するオブジェクト |

- 戻り値: 保存に必要なバイト数（`.size()` で取る）
- 固定の大きさのバッファに収まるか、事前に確かめるときに使います。

### get_field {#get_field}

```cpp
template <typename T, size_t I, typename View>
expected<field_type, err_code> get_field(const View& view);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `T` | 型引数 | 保存されている型 |
| `I` | `size_t` | 取り出したいメンバの番号（0 から） |
| `view` | `View` | バイト列 |

- 戻り値: その番号のメンバだけを読んだ値
- 大きなデータの中から 1 つのメンバだけ欲しいとき（セーブ一覧の画面で、プレイヤー名だけ表示する、など）に使います。

```cpp
// Player の 0 番目のメンバ（name）だけ読む
auto name = struct_pack::get_field<Player, 0>(buffer);
```

### var_int32_t {#var_int32_t}

```cpp
using var_int32_t = /* 可変長の int32_t */;
using var_uint32_t = /* 可変長の uint32_t */;
using var_int64_t = /* 可変長の int64_t */;
using var_uint64_t = /* 可変長の uint64_t */;
```

- 値が小さいほど少ないバイトで保存される整数型です（Protocol Buffers の varint と同じ）。
- メンバの型をこれにすると、そのメンバだけ可変長になります。ID や個数など、小さい数が多いときにサイズを減らせます。
- 符号付きの型は、負の数も小さくなる ZigZag という方式で保存されます。

### trivial_view {#trivial_view}

```cpp
template <typename T>
struct trivial_view;
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `T` | 型引数 | 数値だけでできた型（memcpy でコピーできる型） |

- 読み込むとき、`T` をコピーせずにバッファの中を直接指すようにします。巨大な配列をコピーせずに読みたいときに使います。
- バッファが消えると使えなくなります。

### sp_config {#sp_config}

```cpp
enum sp_config : uint64_t {
  DEFAULT = 0,
  DISABLE_TYPE_INFO = 0b1,
  ENABLE_TYPE_INFO = 0b10,
  DISABLE_ALL_META_INFO = 0b11,
};
```

- `DEFAULT`: デバッグビルドでは詳しい型情報も入れ、リリースビルドではハッシュだけ
- `DISABLE_TYPE_INFO`: 詳しい型情報を入れない（ハッシュは入る）
- `ENABLE_TYPE_INFO`: 詳しい型情報を必ず入れる（ハッシュが一致しない原因を調べられる）
- `DISABLE_ALL_META_INFO`: ハッシュも入れない。一番小さいが、型のチェックも `compatible` も使えない

```cpp
auto buffer = struct_pack::serialize<struct_pack::sp_config::DISABLE_ALL_META_INFO>(packet);
```

- 書くときと読むときで同じ設定を使います。
- 構造体の中に `static constexpr auto struct_pack_config = struct_pack::sp_config::DISABLE_ALL_META_INFO;` のように書いて、型ごとに設定することもできます（書き方はバージョンによって違います）。

## フラグ・オプション

| 設定 | 書く場所 | 意味 |
| --- | --- | --- |
| `sp_config`（上の表） | `serialize<設定>` / `deserialize<設定, T>` | 型情報・ハッシュを入れるか |
| `compatible<T, version>` | メンバの型 | 後から足したメンバ |
| `var_int32_t` など | メンバの型 | 可変長の整数 |
| `trivial_view<T>` | メンバの型 | 読み込みでコピーしない |
| `std::string_view` / `std::span` | メンバの型 | 読み込みでコピーしない（バッファを指す） |

## ゲームでの使いどころ

- セーブデータ: 構造体のまま保存。後から足すメンバは `compatible`
- オンラインの通信: `deserialize_to` で受信用の構造体を使い回す。サーバーと型の形がずれると検出できる
- 製品版のマスターデータ: 開発中の JSON / YAML を変換して保存
- ツールとゲームの間のデータ: 型のハッシュで、ツールとゲームのバージョン違いに気づける
- セーブの一覧画面: `get_field` でプレイヤー名だけ読む

## よくあるミス

??? failure "メンバの型を変えて古いデータが読めなくなる"
    `int hp` を `float hp` に変えると、型のハッシュが変わって古いデータはすべてエラーになります。リリース後に形を変えるときは、`compatible` で足すか、古い形の構造体を残して変換します。

??? failure "compatible を途中に入れる"
    `compatible` のメンバは必ず構造体の最後に置きます。途中に入れると、正しく読めません。

??? failure "string_view のメンバでバッファを先に消す"
    `std::string_view` のメンバは、読み込むとバッファの中を指します。バッファを消すと壊れた文字列になります。保存するデータには `std::string` を使い、`string_view` は「読み込み直後にすぐ使う」場合だけにします。

??? failure "エラーを確認せずに value() を呼ぶ"
    `deserialize<T>(buffer).value()` は、失敗していると例外（またはプログラムの停止）になります。必ず `has_value()` で確認します。

??? failure "DISABLE_ALL_META_INFO で保存して compatible を使う"
    メタ情報を全部消すと、型のチェックも互換フィールドも使えません。通信のような「両側のプログラムが必ず同じ」場合だけにします。

## 類似ライブラリ

| ライブラリ | 違い |
| --- | --- |
| [zpp_bits](zpp-bits.md) | 同じくらい速い。型の情報を入れないぶん小さい。バージョン管理は自分で |
| [cereal](cereal.md) | クラスごとのバージョン番号と継承に対応。速さは劣る |
| [cista](cista.md) | 読み込みでコピーしない。専用の型を使う |
| FlatBuffers | スキーマファイルを書いてコードを生成。ゼロコピーで読め、他の言語とも使える |

## これだけ覚える

!!! abstract "まとめ"
    - [x] `struct_pack::serialize(obj)` で保存、`struct_pack::deserialize<T>(buffer)` で読み込み
    - [x] 読み込みは `expected`。`has_value()` を確認する
    - [x] 型のハッシュで、形の違うデータに気づける（名前は関係ない）
    - [x] 後から足すメンバは最後に `compatible<T, 番号>`
    - [x] private メンバは `YLT_REFL`
    - [x] `string_view` のメンバはバッファを指す

## 関連ページ

- [シリアライズの概要](../../engine/serialization/index.md)
- [zpp_bits（バイナリ・速さ重視）](zpp-bits.md)
- [cista（バイナリ・ゼロコピー）](cista.md)
- [std::expected](../../stl/utilities/expected.md)
- [yalantinglibs（GitHub）](https://github.com/alibaba/yalantinglibs)
- [struct_pack の説明（yalantinglibs ドキュメント）](https://alibaba.github.io/yalantinglibs/en/struct_pack/struct_pack_intro.html)
