---
title: zpp_bits（バイナリ・速さ重視）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# zpp_bits（バイナリ・速さ重視）

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-20">C++20〜</span>
`#include <zpp_bits.h>`
</div>

**zpp_bits** は、とても速いバイナリシリアライザです。ヘッダ 1 ファイルだけで使え、構造体（集成体）なら何も書かなくてもそのまま保存・読み込みできます。C++20 の機能（コンセプト、構造化束縛の仕組み、`constexpr` の強化）をフルに使って、保存・読み込みの処理をコンパイル時にほぼ全部組み立てるので、実行時の無駄がほとんどありません。ベンチマークでは、[cereal](cereal.md) より何倍も速く、手で `memcpy` を書いたのと近い速さになることもあります。その代わり、データに型の情報やバージョン番号は入らない（自分で入れる）ので、「何を書いたか」を自分で管理します。通信・リプレイ・製品版のマスターデータなど、「形が決まっていて、とにかく速く・小さく」したいときに向いています。

!!! tip "ポイント"
    - <strong>構造体なら何も書かずに保存できる。</strong> `auto [data, in, out] = zpp::bits::data_in_out();` → `out(obj)` → `in(obj)`。
    - 結果は**エラーコード**で返る。`.or_throw()` を付けると失敗時に例外になる。
    - 文字列・vector の要素数はデフォルトで 4 バイト。オプションで 1・2・8 バイトや可変長にもできる。
    - バージョン管理の仕組みは無い。 先頭にバージョン番号を自分で書く。
    - private メンバがあるクラスは `using serialize = zpp::bits::members<N>;` か `serialize` 関数で対応させる。
    - 信用できないデータを読むときは `alloc_limit` で確保するメモリの上限を決める。

!!! info "このページを読む前に"
    [シリアライズの概要](../../engine/serialization/index.md) と [cereal](cereal.md) を先に読むと、バイナリシリアライザの考え方（書いた順番に読む）が分かります。[テンプレート](../../basics/template.md) の concepts と、[std::expected](../../stl/utilities/expected.md) のような「エラーを戻り値で返す」書き方も関係します。

## 導入

### Visual Studio で導入する（最初に読む）

Visual Studio を使っているなら、ここから読みます。ライブラリを入れる基本の手順は [Visual Studio：外部ライブラリの入れ方](../../vs/libraries.md) にまとめています。ここでは zpp_bits だけの部分を書きます。

=== "ファイルを置く"

    1. [GitHub](https://github.com/eyalz800/zpp_bits) から **`zpp_bits.h`**（1 ファイル）をダウンロードして、`third_party/zpp_bits/` に置く
    2. プロジェクトのプロパティを開き（[画面つきの手順](../../vs/include-dirs.md#additional)）、構成を すべての構成、プラットフォームを x64 にする
    3. C/C++ → 全般 → 追加のインクルード ディレクトリ に、`$(SolutionDir)third_party\zpp_bits` を追加する
    4. `#include <zpp_bits.h>` と書いてビルドする

=== "vcpkg"

    1. 初回だけ、Developer PowerShell で `vcpkg integrate install` を実行する（[準備](../../vs/libraries.md#vcpkg)）
    2. ライブラリを入れる

        ```powershell
        vcpkg install zpp-bits:x64-windows
        ```

        （マニフェスト モードなら、`vcpkg.json` の `dependencies` に `"zpp-bits"` を足す）
    3. プロジェクトには何も設定せずに、`#include <zpp_bits.h>` と書けば使える

!!! note "C++ の設定"
    C++20 が必要です。C++ 言語標準を `/std:c++latest`（または C++20 以上）にします（[設定](../../vs/settings.md)）。MSVC での対応状況は、README で確認してください。

### そのほかの方法（CMake など）

ヘッダ 1 ファイル（`zpp_bits.h`）だけです。C++20 が必要です（GCC 11 以降、Clang 12 以降、Visual Studio 2026）。

=== "ヘッダを直接置く"

    [GitHub](https://github.com/eyalz800/zpp_bits) から `zpp_bits.h` をダウンロードして、プロジェクトのインクルードディレクトリに置きます。一番簡単です。

=== "CMake FetchContent"

    ```cmake
    include(FetchContent)
    FetchContent_Declare(
      zpp_bits
      GIT_REPOSITORY https://github.com/eyalz800/zpp_bits.git
      GIT_TAG main  # 本番ではコミットやタグを固定する
      GIT_SHALLOW TRUE)
    FetchContent_MakeAvailable(zpp_bits)
    target_include_directories(my_game PRIVATE ${zpp_bits_SOURCE_DIR})
    target_compile_features(my_game PRIVATE cxx_std_20)
    ```

=== "vcpkg"

    ```text
    vcpkg install zpp-bits
    ```

    ポートの名前やターゲット名は vcpkg のバージョンで変わることがあるので、`vcpkg search zpp` で確認します。ヘッダ 1 つなので、直接置く方法でも十分です。

## 仕組み：構造体を自動で分解する

zpp_bits は、構造体を**構造化束縛**（`auto [a, b, c] = obj;`）と同じ仕組みでメンバに分解して、前から順番に書きます。そのため、構造体に何も書かなくても動きます。

```cpp
struct Player { std::string name; int level; std::vector<int> items; };
```

| `name` の長さ | `name` の中身 | `level` | `items` の要素数 | 要素 1 | 要素 2 | 要素 3 |
| --- | --- | --- | --- | --- | --- | --- |
| `05 00 00 00` | `A l i c e` | `0C 00 00 00` | `03 00 00 00` | 101 | 205 | 330 |
| 4 バイト | 5 バイト | int（4 バイト） | 4 バイト | int | int | int |

| 型 | 書き方 |
| --- | --- |
| `int`、`float`、`bool` などの数値 | メモリ上のバイトそのまま（リトルエンディアン） |
| `std::string`、`std::vector` など | 要素数（デフォルト 4 バイト）+ 中身 |
| 数値だけの配列（`std::vector<int>` など） | 中身をまとめて 1 回の memcpy でコピー（速い） |
| 構造体 | メンバを前から順番に |
| `std::optional` | 値があるか（1 バイト）+ 値 |
| `std::variant` | どの型か（番号）+ 値 |
| `std::unique_ptr` | `std::optional` と同じ |

数値や「数値だけの構造体」が並んだ vector は、1 つずつではなくまとめて memcpyされるので、大きな配列ほど速さの差が出ます。

## 関数一覧

| 関数・型 | 重要度 | 何をする |
| --- | --- | --- |
| [`data_in_out`](#data_in_out) | <span class="rank rank-must">必須</span> | バッファと in / out をまとめて作る |
| [`out`](#out) | <span class="rank rank-must">必須</span> | 書き込み用のアーカイブ |
| [`in`](#in) | <span class="rank rank-must">必須</span> | 読み込み用のアーカイブ |
| [`アーカイブの operator()`](#archive_call) | <span class="rank rank-must">必須</span> | 値を書く・読む |
| [`or_throw`](#or_throw) | <span class="rank rank-must">必須</span> | 失敗したら例外を投げる |
| [`failure`](#failure) | <span class="rank rank-often">よく使う</span> | 結果が失敗か調べる |
| [`members`](#members) | <span class="rank rank-often">よく使う</span> | メンバの数を教えて自動で対応させる |
| [`serialize` 関数](#serialize_function) | <span class="rank rank-often">よく使う</span> | 保存するメンバと順番を自分で決める |
| [`access`](#access) | <span class="rank rank-sometimes">たまに</span> | private メンバを保存できるようにする |
| [`position`](#position) | <span class="rank rank-sometimes">たまに</span> | 今何バイト目にいるか |
| [`alloc_limit`](#alloc_limit) | <span class="rank rank-sometimes">たまに</span> | 読み込みで確保するメモリの上限 |
| [`size1b`](#size1b) | <span class="rank rank-sometimes">たまに</span> | 要素数を 1 バイトで書く |
| [`size2b`](#size2b) | <span class="rank rank-sometimes">たまに</span> | 要素数を 2 バイトで書く |
| [`size8b`](#size8b) | <span class="rank rank-rare">知ってるだけ</span> | 要素数を 8 バイトで書く |
| [`size_varint`](#size_varint) | <span class="rank rank-sometimes">たまに</span> | 要素数を可変長で書く |
| [`varint`](#varint) | <span class="rank rank-sometimes">たまに</span> | 小さい数を少ないバイトで書く整数型 |
| [`endian::big`](#endian_big) | <span class="rank rank-rare">知ってるだけ</span> | ビッグエンディアンで書く |
| [`in_out`](#in_out) | <span class="rank rank-sometimes">たまに</span> | 自分で用意したバッファに in / out を作る |
| [`to_bytes`](#to_bytes) | <span class="rank rank-rare">知ってるだけ</span> | コンパイル時にバイト列にする |
| [`from_bytes`](#from_bytes) | <span class="rank rank-rare">知ってるだけ</span> | コンパイル時にバイト列から作る |

## よくある使い方

```cpp
#include <print>
#include <string>
#include <vector>

#include <zpp_bits.h>

struct Player {
  std::string name;
  int level = 1;
  std::vector<int> items;
};  // 何も書かなくてよい

int main() {
  // data: std::vector<std::byte>、in / out: data を使うアーカイブ
  auto [data, in, out] = zpp::bits::data_in_out();

  out(Player{"Alice", 12, {101, 205, 330}}).or_throw();  // 書く
  std::println("{} バイト", data.size());

  Player loaded;
  in(loaded).or_throw();  // 読む
  std::println("{} Lv.{} {}", loaded.name, loaded.level, loaded.items);
}
```

```text title="実行結果"
29 バイト
Alice Lv.12 [101, 205, 330]
```

29 バイトの内訳は、`name`（長さ 4 + 中身 5）、`level`（4）、`items`（要素数 4 + 中身 12）です。[cereal](cereal.md) は要素数を 8 バイトで書くので 37 バイトでしたが、zpp_bits は 4 バイトなので少し小さくなります。

### ファイルに保存する

zpp_bits はメモリ上のバッファに書くライブラリなので、ファイルには**バッファをまとめて書き込み**ます。

```cpp
#include <cstddef>
#include <fstream>
#include <vector>

#include <zpp_bits.h>

bool SaveGame(const SaveData& save, const char* path) {
  std::vector<std::byte> data;
  zpp::bits::out out(data);
  if (zpp::bits::failure(out(save))) {
    return false;
  }
  std::ofstream file(path, std::ios::binary);
  file.write(reinterpret_cast<const char*>(data.data()),
             static_cast<std::streamsize>(data.size()));
  return static_cast<bool>(file);
}

bool LoadGame(SaveData& save, const char* path) {
  std::ifstream file(path, std::ios::binary | std::ios::ate);  // 最後から開いて大きさを知る
  if (!file) {
    return false;
  }
  std::vector<std::byte> data(static_cast<std::size_t>(file.tellg()));
  file.seekg(0);
  file.read(reinterpret_cast<char*>(data.data()),
            static_cast<std::streamsize>(data.size()));
  zpp::bits::in in(data);
  return !zpp::bits::failure(in(save));
}
```

## バージョン管理

zpp_bits のデータには、**型の名前もバージョン番号も入りません**。書いた順番どおりのバイトが並ぶだけです。後から構造体の形を変えると、古いデータは正しく読めません。そのため、バージョン番号を自分で先頭に書くのが基本です。

```cpp
#include <cstdint>
#include <print>
#include <string>

#include <zpp_bits.h>

// 古い形は消さずに残しておく
struct SaveV1 {
  std::string name;
  int level = 1;
};

struct SaveV2 {
  std::string name;
  int level = 1;
  int gold = 0;  // バージョン 2 で追加
};

using SaveData = SaveV2;  // 今の形
constexpr std::uint32_t kSaveVersion = 2;

SaveData Upgrade(const SaveV1& v1) { return {v1.name, v1.level, 0}; }

int main() {
  // 古いバージョン（1）で保存されたデータを作る
  auto [data, in, out] = zpp::bits::data_in_out();
  out(std::uint32_t{1}, SaveV1{"Alice", 12}).or_throw();

  // 読み込み：まずバージョンを読んで、形を選ぶ
  std::uint32_t version = 0;
  in(version).or_throw();
  SaveData save;
  if (version == 1) {
    SaveV1 old;
    in(old).or_throw();
    save = Upgrade(old);  // 新しい形に変換
  } else if (version == kSaveVersion) {
    in(save).or_throw();
  }
  std::println("v{} -> {} Lv.{} {}G", version, save.name, save.level, save.gold);
}
```

```text title="実行結果"
v1 -> Alice Lv.12 0G
```

- 古い形の構造体は消さずに残しておき、読んだ後で新しい形に変換します。
- 「最後に追加したメンバだけ」なら、読み込みでデータが足りなくなったところで止める、という方法もありますが、分かりにくいのでおすすめしません。
- 形が頻繁に変わるデータ（開発中のセーブなど）は、JSON（[nlohmann/json](nlohmann-json.md)）にしておき、形が固まったら zpp_bits にする、という使い分けもよくあります。

## エラー処理

zpp_bits は、**結果を戻り値で返します**（例外を投げません）。`out(...)` / `in(...)` は `zpp::bits::errc` という結果を返します。

- `out(x).or_throw();`: 例外を投げる
- `if (zpp::bits::failure(in(x))) { ... }`: `if` の中に入る
- `auto result = in(x);` と書いて後で調べる: 中のエラーコード（`std::errc`）で原因が分かる

- データが足りない: 途中で切れたファイル、読む型の間違い。`std::errc::result_out_of_range`
- バッファが足りない: 固定の大きさのバッファ（`std::array`）に書いて、入りきらなかった
- 確保の上限を超えた: `alloc_limit` で決めた上限より大きい要素数を読んだ
- `variant` の番号が範囲外: 壊れたデータ

!!! danger "壊れたデータ・信用できないデータ"
    zpp_bits は、データの「要素数」を読んで、その数だけメモリを確保します。壊れたデータや悪意のあるデータで要素数が 40 億になっていると、巨大なメモリを確保しようとします。ネットワークから来るデータなど、信用できないデータを読むときは、必ず [alloc_limit](#alloc_limit) を付けます。セーブデータにも、マジックナンバーとチェックサムを付けておくと安全です。

## 自作のクラスを対応させる

構造体（集成体：すべて public で、コンストラクタを自分で書いていないもの）は、メンバが 50 個までなら**何も書かなくても**自動で対応します。それ以外のクラスは、次のどれかで対応させます。

- 何も書かない: 集成体（`struct` で全部 public）
- `using serialize = zpp::bits::members<N>;`: コンストラクタがあるクラス。全メンバをそのまま保存してよい
- `friend zpp::bits::access;` + 上のどちらか: private メンバがある
- `serialize` 関数を書く: 保存するメンバや順番を選びたい

```cpp
class Enemy {
 public:
  Enemy() = default;
  Enemy(std::string name, int hp) : name_(std::move(name)), hp_(hp) {}

  // メンバが 3 つあることを教える
  using serialize = zpp::bits::members<3>;

 private:
  friend zpp::bits::access;  // private メンバを読み書きできるようにする

  std::string name_;
  int hp_ = 10;
  float speed_ = 1.0f;
};
```

## 速さとサイズの特徴

- 速さ: 速い。保存・読み込みの処理がコンパイル時に組み立てられ、数値の配列は memcpy になる
- サイズ: 型情報やキー名が無いので小さい。`size_varint` や `varint` でさらに小さくできる
- コンパイル時間: テンプレートを多く使うので、少し長くなる
- バッファ: メモリ上の `std::vector<std::byte>` などに書く。ストリームは使わない

## 公式 README に沿った詳しい解説 {#readme}

ここから先は、公式 README（github.com/eyalz800/zpp_bits）を、項目ごとに読んで書いた解説です。README は「C++20 のバイナリ シリアライズと RPC のライブラリで、ヘッダー 1 つだけ」と自己紹介し、前身の zpp::serializer の後継として、API を簡単にし、`constexpr` の対応を増やし、フリースタンディング環境に向くようにした、と書いています。目標は、つぎはぎのないバイナリ シリアライズ、軽量な RPC、そして速さです。**このページのコードは、README の例に沿って書いたもので、コンパイルして確かめていません**（C++20 が必要で、このサイトの C++23 の設定で動く想定です）。RPC と Protobuf は、[zpp_bits の詳細](zpp-bits-advanced.md) にあります。

### エラーの扱い {#readme_errors}

結果の確認の仕方は、3 通りです。1 つ目は戻り値で、結果は `std::errc` に暗黙に変換でき、`failure()` で失敗かどうかを調べます。2 つ目は例外で、`.or_throw()` を付けると、失敗のときに例外を投げます。3 つ目は、別ライブラリの `zpp::throwing` で、コルーチンの中から `co_await` します。

```cpp
// 1) 戻り値で調べる。result は std::errc に変換できる
auto result = out(person{"Person1", 25}, person{"Person2", 35});
if (failure(result)) {
  // ここで失敗を処理する（return して呼び出し側へ返す、など）
}

// 2) 例外にする。ゲームでは、読み込みの入口でまとめて try/catch するときに便利
out(person{"Person1", 25}, person{"Person2", 35}).or_throw();
in(p1, p2).or_throw();  // 失敗すると例外が飛ぶ。握りつぶすと壊れた p1 のまま進んでしまう
```

README が挙げるエラーは 8 つで、すべて `std::errc` の値です。専用のエラー名は定義されません。

- `result_out_of_range` は、読み書きに必要なバイト数が、短いバッファより多いときです。読むデータが足りない（切れたファイル）ときや、固定長のバッファに書き込みきれないときに出ます
- `no_buffer_space` は、バッファを伸ばすと、確保の上限やオーバーフローに触れるときです
- `value_too_large` は、可変長整数が表せる範囲を超えたときと、入れ子の深さが利用者の決めた上限を超えたときです
- `message_size` は、メッセージの大きさが、利用者の決めた確保の上限を超えたときです
- `not_supported` は、RPC で、対応していない呼び出しが来たときです
- `bad_message` は、variant に入っていた型が、知らない型だったときです。壊れたデータや、版の違うデータで起きます
- `invalid_argument` は、null のポインターか、値を持たない variant を書こうとしたときです
- `protocol_error` は、読み込んだプロトコル メッセージが、不正だったときです

どの方法でも、戻り値と比べれば原因が分かります。例外なら `std::system_error` からコードを取り、`zpp::throwing` なら、そのエラー オブジェクトから取ります。

### 集成体でない型と private なメンバー {#readme_members}

C++26 より前は、配列でないメンバーだけを持つ集成体（aggregate）は、構造化束縛の仕組みで、自動的にメンバーに分解されます。コンストラクターを持つ型のように、集成体でない型は、メンバーの数を教える必要があります。クラスの中に `using serialize = zpp::bits::members<N>;` と書きます。配列のメンバーを持つ型も、同じ指定が要ります。

```cpp
struct person {
  using serialize = zpp::bits::members<2>;  // 保存するメンバーは 2 つ（name と age）。数を間違えると読み出しがずれる
  person(auto&&...) { /* 何かの初期化 */ }  // コンストラクターがあるので集成体ではない
  std::string name;
  int age{};
};
```

ソースを直せない型には、同じ名前空間に、`serialize` という名前の関数を宣言します。シリアライズが起きる前の場所に置きます。

```cpp
// person を直さずに、メンバー数だけ外から教える（ADL で見つかる）
auto serialize(const person& person) -> zpp::bits::members<2>;
```

private のメンバーや private のコンストラクターは、`zpp::bits::access` を friend にして、使えるようにします。

```cpp
struct private_person {
  friend zpp::bits::access;                // zpp_bits に private への入口を渡す
  using serialize = zpp::bits::members<2>;
 private:
  std::string name;
  int age{};
};
```

README によると、C++26 では、構造化束縛がパックを導入できるようになるので（P1061）、メンバー数の指定が不要になります。以前は `ZPP_BITS_AUTODETECT_MEMBERS_MODE=1` を定義すると、SFINAE でメンバー数を自動検出できました。Clang 13 は受け入れ、GCC はハード エラーでした。標準が、この種の SFINAE を許す意図ではないことと、最近の Clang が対応をやめたことから、このマクロは非推奨で、既定では切られています。

### 明示的な serialize 関数 {#readme_explicit}

メンバー数ではなく、保存する中身を自分で決めたいときは、静的な `serialize(archive, self)` を書きます。構造化束縛に対応した型かどうかに関係なく使えます。

```cpp
struct person {
  std::string name;
  int age{};
  // static の serialize。self に対してメンバーを archive に渡す。戻り値はそのまま返す（エラーを伝えるため）
  constexpr static auto serialize(auto& archive, auto& self) {
    return archive(self.name, self.age);
  }
};
```

ソースを直せない型には、同じ名前空間に、`serialize(auto& archive, person& person)` と、その const の版を書きます。**この書き方の型は、バイトの塊としてまとめてコピーする最適化が、既定で切れます**。トリビアルにコピーできる型で、速くしたいなら、`as_bytes` で明示的に有効にします。

```cpp
constexpr static auto serialize(auto& archive, auto& self) {
  // 型全体を 1 つのバイト列として書く。メンバーを 1 つずつ書いた結果と同じ出力で、速い
  return archive(zpp::bits::as_bytes(self));
}
```

トリビアルにコピーできる要素の `std::vector` や `std::span` には、`zpp::bits::bytes(points)` があります。要素のデータだけを書き、**要素数は書きません**。要素数も書きたいなら、`std::span<std::byte>` にキャストして渡す、と README は書いています。

### アーカイブの作り方とオプション {#readme_archives}

作り方は 3 つです。1 つ目は、データのバッファごと作る方法で、`data_in_out()`・`data_in()`・`data_out()` が、`std::vector<std::byte>` と、入出力のアーカイブの組を返します。2 つ目は、すでにあるバッファに被せる方法で、`in_out(data)` です。3 つ目は、`zpp::bits::in in(data);` と `zpp::bits::out out(data);` のように、別々に作る方法です。

```cpp
auto [data, in, out] = zpp::bits::data_in_out();  // バッファごと作る（in と out は同じバッファを共有する）

std::vector<std::byte> buf;
auto [in2, out2] = zpp::bits::in_out(buf);        // 手持ちのバッファに被せる

zpp::bits::in in3(buf);                           // 入力だけ
zpp::bits::out out3(buf);                         // 出力だけ
```

バッファに使える型は、2 種類です。**伸びる**のは、`std::byte`・`char`・`unsigned char` の `std::vector` と、`std::string` です。**伸びない**のは、同じ要素型の配列・`std::array`・`std::span` で、容量が足りるように自分で確保します。固定長に書きすぎると、`result_out_of_range` で失敗します。

オプションは、作成関数の引数の後ろに、順不同で並べます。

エンディアンは `zpp::bits::endian::` の `big`・`network`（big と同じ）・`little`・`swapped`（今の機械の逆）・`native`（既定）から選びます。可変長のものの要素数の型は、`size1b`・`size2b`・`size4b`（既定）・`size8b`・`size_native`・`no_size`・`size_varint` です。README は、`no_size` を、制限が大きく、特別な場合にだけ使うもの、としています。

`append{}` は、出力アーカイブを、既存のデータの末尾から書き始めさせます。入力には効きません。`alloc_limit<L>{}` は、読む 1 つのコンテナーの要素数の上限と、書くときに伸びる量の上限です。Protobuf の長さつきフィールドも含みます。**メッセージ全体の予算ではなく、コンテナー 1 つごとの上限**です。`nesting_limit<N>{}` は、自分自身を参照する型や、入れ子の Protobuf メッセージが、N 段を超えたとき `value_too_large` で失敗させます。単に入れ子になったコンテナーは数えず、既定は無制限です。

`no_fit_size{}` は、伸びる出力バッファで、最後に書いた大きさへ詰める処理（既定）を省きます。使うときは、`position()` で本当の終わりを調べます。伸び方は、`enlarger<Mul, Div = 1>`（既定は `enlarger<3, 2>`、約 1.5 倍）、`exact_enlarger{}`（そのつど、必要な大きさだけ）で変えられます。`no_enlarge_overflow{}` は、伸ばす前のオーバーフロー検査を外します。64 ビットでは、この検査はほぼ不要だと README は書いています。

```cpp
zpp::bits::out out(data, zpp::bits::append{}, zpp::bits::endian::big{});  // 末尾に追記・ビッグエンディアン
auto [d, in, o] = zpp::bits::data_in_out(zpp::bits::alloc_limit<0x10000>{});  // 1 コンテナーの要素数を 65536 まで
zpp::bits::in in2(data, zpp::bits::nesting_limit<128>{});                  // 入れ子の深さを 128 まで
zpp::bits::out out2(data, zpp::bits::enlarger<2>{});                        // バッファを 2 倍ずつ伸ばす
```

アーカイブの中で、入力か出力かを調べたいときは、`archive.kind()` を `if constexpr` で `kind::in` / `kind::out` と比べます。

### 実行時の位置 {#readme_position}

`position()` は、入力では読んだバイト数を、出力では書いたバイト数を返します。値を書き換えて、読み書きの位置を動かすこともできます。README は、位置を動かすときは「細心の注意を」と書いています。

```cpp
std::size_t read    = in.position();   // ここまで読んだ
std::size_t written = out.position();  // ここまで書いた

in.reset();                            // 先頭に戻す
in.reset(position);                    // 指定した位置に戻す
in.position() -= sizeof(int);          // int 1 つ分だけ戻る（型の大きさを間違えると、以後がずれる）
in.position() += sizeof(int);          // 1 つ分、読み飛ばす
```

### コンパイル時のシリアライズ {#readme_constexpr}

ほとんどの機能が `constexpr` なので、`std::array` を相手にして、定数式の中で書いて読めます。結果は `static_assert` で確かめられます。

```cpp
constexpr auto tuple_integers() {
  std::array<std::byte, 0x1000> data{};          // 定数式で使えるように std::array
  auto [in, out] = zpp::bits::in_out(data);
  out(std::tuple{1, 2, 3, 4, 5}).or_throw();     // コンパイル時に書く

  std::tuple t{0, 0, 0, 0, 0};
  in(t).or_throw();                              // コンパイル時に読む
  return t;
}
static_assert(tuple_integers() == std::tuple{1, 2, 3, 4, 5});  // コンパイルが通れば往復が成功している
```

さらに、`to_bytes` と `from_bytes` が、コンパイル時に使えます。`to_bytes` は書いた結果をバイトの配列として返し、`from_bytes` は、バイト列を、指定した型のタプルに戻します。文字列リテラル用に `_s`、バイナリ用に `_b`、ハッシュ用に `_sha1` と `_sha256`、ハッシュの先頭を整数にする `_sha1_int` と `_sha256_int`、16 進の文字列をバイト列にする `_decode_hex` が使えます。

```cpp
using namespace zpp::bits::literals;

constexpr std::array data = zpp::bits::to_bytes<"Hello World!"_s, 1337>();

static_assert(zpp::bits::from_bytes<data, zpp::bits::string_literal<char, 12>, int>()
              == std::tuple{"Hello World!"_s, 1337});
```

### 標準ライブラリの型とサイズの型 {#readme_size}

可変長の型（`std::vector`・`std::string` と、`std::span`・`std::string_view` のようなビュー）は、要素数を先頭に書きます。既定は 4 バイトの `std::uint32_t` で、アーキテクチャーをまたいで同じ大きさにするためと、要素数が 2^32 を超えるコンテナーが稀なためです。固定長の型（配列・`std::array`・タプル）は、要素以外に何も付きません。

型ごとに要素数の型を変えるなら、`sized<型>(値)` を呼ぶか、`sized_t<型, 要素数の型>` で宣言します。要素数の型が小さすぎると、符号なし整数の変換の規則に従って、**少ない数しか書かれません**。たとえば 1 バイトにして 256 要素を書くと、0 要素になります。

```cpp
std::vector<int> v = {1, 2, 3, 4};
out(zpp::bits::sized<std::uint16_t>(v));  // 要素数を 2 バイトで書く
in(zpp::bits::sized<std::uint16_t>(v));   // 読むときも同じ 2 バイトにそろえる

zpp::bits::sized_t<std::vector<int>, std::uint16_t> v2 = {1, 2, 3, 4};  // 型として宣言する方法
out(v2);
in(v2);
```

要素数を書かないなら、`unsized(v)` か `unsized_t<型>` です。読むときも、要素数が別の方法で分かっているデータに使います。別名として、`vector1b`・`vector2b`・`vector4b`・`vector8b`・`static_vector`（要素数なし）・`native_vector`、と同じ形の `span*` の版があります。`string` と `string_view` も、同じ流儀です。アーカイブ全体の要素数の型は、作成のときのオプション（前の節）で決めます。

### variant・ID・バージョン {#readme_variant}

`std::variant` は、型のバージョン管理にも、ポリモーフィズムの代わりにも使えます。既定では、`variant` の添字を `std::byte` で先に書き、そのあとに中身を書きます。

```cpp
std::variant<v1::person, v2::person> v;
out(std::variant<v1::person, v2::person>(v1::person{"Person1", 25})).or_throw();  // 添字 0 と中身
in(v).or_throw();                                                                  // 添字を見て、v1 か v2 で読む
```

添字を、型の名前から決まる ID に置き換えられます。クラスの中に `using serialize_id = zpp::bits::id<"v1::person"_s>;` と書くか、クラスの外に `auto serialize_id(const person&) -> zpp::bits::id<"v1::person"_s>;` を置きます。ID には、文字列・任意のバイト列・整数・リテラル型が使えます。ハッシュにするなら `"v1::person"_sha1` か `"v1::person"_sha256` で、`id<"v1::person"_sha256, 4>` のように、先頭の 4 バイトに切り詰められます。`_sha256_int` なら、先頭の `sizeof(int)` バイトです。ID は、コンパイル時に `out` でバイトにされます。1・2・4・8 バイトのときの中身の型は、`std::byte`・`std::uint16_t`・`std::uint32_t`・`std::uint64_t` です。

**注意するのは、同じ variant の ID の長さを、そろえることです**。そろえていないと、コンパイルが通りません。ハッシュで ID を作るなら、切り詰めの長さを全部同じにします。

ID が前もって分かっているなら、`known_id` で、ID を書かせずに済みます。読む側へ実行時に渡すなら、`id_v` を使います。

```cpp
out(zpp::bits::known_id<"v2::person"_sha256_int>(v));  // ID を書かずに、中身だけを書く
in(zpp::bits::known_id<"v2::person"_sha256_int>(v));   // 読む側も ID は知っている

// ID を実行時の値として渡す。id_v<...> が ID の値
in(zpp::bits::known_id(zpp::bits::id_v<"v2::person"_sha256_int>, v));
```

### バイト順・ビュー・optional_ptr・リフレクション {#readme_misc}

バイト順は、アーカイブを作るときに決めます。`zpp::bits::in in(data, zpp::bits::endian::big{});` と書き、`network` は、big と同じ意味の別名です。

入力アーカイブは、`std::span<const std::byte>` に、コピーなしで読めます。バッファの中を指すだけのビューになります。

```cpp
std::span<const std::byte> s;
in(s).or_throw();  // コピーなし。元のバッファが消えると s はぶら下がる（解放後の参照）ので、最適化が要るときだけ使う
```

`unsized(s)` は、アーカイブの残りをすべて取ります。先頭に決まったヘッダーがあって、残りが任意のデータ、という形に向きます。

README は、null のポインターを保存できないと明記しています。所有するポインターが空でありうる場合は、`zpp::bits::optional_ptr<T>` を使います。別の bool を持たず、null で「無い」を表します。保存の形は `std::optional<T>` と同じで、null なら 0 のバイト 1 つ、null でなければ 1 のバイトと、そのあとにオブジェクトです。

リフレクションの道具もあります。`number_of_members<T>()` がメンバーの数で、`visit_members(obj, f)` が各メンバーを `f` に渡します。`visit_members_types<T>(f)` は、メンバーの型だけを渡します。メンバー数の数え方は、コンパイラーの機能に依存するので、移植性が高くないと README は注意しています。

```cpp
auto serialize(point) -> zpp::bits::members<2>;  // メンバー数を教える（自動検出が切れているため）

static_assert(zpp::bits::number_of_members<point>() == 2);

constexpr auto sum = zpp::bits::visit_members(point{1, 2}, [](auto x, auto y) { return x + y; });
static_assert(sum == 3);  // 各メンバーが引数に展開されて渡される
```

### 可変長整数（varint） {#readme_varint}

`varint{150}` のように包むと、可変長の符号化で書きます。小さい値ほど短いバイト数になります。`varint<T, E>` の `T` は整数か列挙型で、`E` は `varint_encoding::normal`（既定）か `zig_zag` です。負の数が来るなら、zig-zag にします。別名は `vint32_t`・`vint64_t`・`vuint32_t`・`vuint64_t`・`vsint32_t`・`vsint64_t`（この 2 つは zig-zag）・`vsize_t` です。

```cpp
out(zpp::bits::varint{150}).or_throw();   // 150 を可変長で書く（2 バイト: 0x96 0x01）
zpp::bits::varint i{0};
in(i).or_throw();                         // i == 150

// コンパイル時に確かめる（150 は 96 01 の 2 バイトになる）
static_assert(zpp::bits::to_bytes<zpp::bits::varint{150}>() == "9601"_decode_hex);
```

可変長のものの要素数を varint にするには、`size_varint{}` をアーカイブのオプションに渡します。`auto [data, in, out] = data_in_out(zpp::bits::size_varint{});` です。要素数が小さいことが多いデータで、サイズを減らせます。

### 制限 {#readme_limits}

README は 2 つの制限を挙げます。所有しないポインターと生のポインターは、単純さと安全のために、サポートしません。null のポインターも、null かどうかを示すフラグの分の負荷を避けるために、サポートしません。「無い」を表すなら、`std::optional` か `optional_ptr` を使います。

## 関数の詳しい説明

### data_in_out {#data_in_out}

```cpp
template <typename ByteType = std::byte, typename... Options>
constexpr auto data_in_out(Options&&... options);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `ByteType` | 型引数 | バッファの要素の型（`std::byte`、`char`、`unsigned char`） |
| `options` | オプション型 | `in` / `out` に渡すオプション（[フラグ](#flags)） |

- **戻り値:** `std::vector<ByteType>` のバッファと、それを使う `in`、`out` の 3 つ組。構造化束縛で受け取る
- `in` と `out` はバッファを参照しているので、バッファより長く使ってはいけません。
- 書いてすぐ読む（テスト、ネットワーク）ときに便利です。保存と読み込みが別の場所なら、[out](#out) と [in](#in) を別々に作ります。

### out {#out}

```cpp
template <typename ByteView, typename... Options>
class out {
 public:
  constexpr explicit out(ByteView&& view, Options&&... options);
};
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `view` | `ByteView&` | 書き込み先のバッファ。`std::vector<std::byte>` なら自動で大きくなる。`std::array` や `std::span` なら大きさは固定 |
| `options` | オプション型 | 要素数の大きさ・エンディアンなどのオプション |

- バッファの今の位置から書き足していきます。同じ `out` で何回も呼ぶと、後ろにつながっていきます。
- 固定の大きさのバッファ（`std::array<std::byte, 256>` など）に書くと、メモリ確保が一切起きません。通信のパケットに便利です。

### in {#in}

```cpp
template <typename ByteView, typename... Options>
class in {
 public:
  constexpr explicit in(ByteView&& view, Options&&... options);
};
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `view` | `ByteView&` | 読み込み元のバッファ |
| `options` | オプション型 | 書いたときと同じオプションを渡す |

- 前から順番に読みます。書いたときと同じ型・同じ順番・同じオプションで読まないと、正しく読めません。

### アーカイブの operator() {#archive_call}

```cpp
template <typename... Args>
constexpr auto operator()(Args&&... args);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `args` | `Args&...` | 書く・読む値。何個でも並べられる |

- 戻り値: `zpp::bits::errc`（成功か失敗か）
- `out(a, b, c)` は `a`、`b`、`c` を順番に書きます。`in(a, b, c)` は同じ順番で読みます。
- 戻り値は `[[nodiscard]]` なので、無視すると警告が出ます。必ず `or_throw()` か `failure()` で確認します。

### or_throw {#or_throw}

```cpp
constexpr void or_throw() const;  // errc のメンバ
```

- 結果が失敗なら、例外（`std::system_error`）を投げます。成功なら何もしません。
- 例外を使ってよいプロジェクトなら、全部の `in` / `out` にこれを付けるのが一番簡単です。

### failure {#failure}

```cpp
constexpr bool failure(errc code);
constexpr bool success(errc code);  // 反対
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `code` | `errc` | `in` / `out` の結果 |

- 戻り値: 失敗なら `true`
- 例外を使わないプロジェクトでは、これで確認します。

```cpp
if (auto result = in(save); zpp::bits::failure(result)) {
  std::println("セーブデータが壊れています");
  return false;
}
```

### members {#members}

```cpp
template <std::size_t Count>
struct members;

// クラスの中で使う
using serialize = zpp::bits::members<3>;
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `Count` | `size_t`（定数） | クラスのメンバ変数の数 |

- 集成体でないクラス（コンストラクタがある、など）でも、メンバを宣言順に自動で保存できるようになります。
- メンバの数が合っていないとコンパイルエラーになります。メンバを足したら数も変えます。
- クラスを変更できないときは、クラスの外に `auto serialize(const Enemy&) -> zpp::bits::members<3>;` と宣言だけ書く方法もあります。

### serialize 関数 {#serialize_function}

```cpp
constexpr static auto serialize(auto& archive, auto& self) {
  return archive(self.member1, self.member2);
}
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `archive` | `Archive&` | `in` か `out` |
| `self` | `T&` | 保存・読み込みするオブジェクト（保存のときは `const`） |

- 戻り値: `archive(...)` の結果をそのまま返す
- 保存するメンバや順番を自分で決めたいときに書きます。キャッシュなどのメンバを保存から外せます。
- `static` 関数で、`self` を受け取る形なのが他のライブラリと違うところです（1 つの関数で `const` と非 `const` の両方に対応するため）。

```cpp
struct Tilemap {
  std::vector<std::uint16_t> tiles;
  std::vector<bool> collision_cache;  // 保存しない

  constexpr static auto serialize(auto& archive, auto& self) {
    return archive(self.tiles);
  }
};
```

### access {#access}

```cpp
friend zpp::bits::access;
```

- クラスの中に書くと、zpp_bits が private メンバや private な `serialize` 関数を使えるようになります。

### position {#position}

```cpp
constexpr std::size_t& position();
constexpr std::size_t position() const;
```

- 戻り値: 今何バイト目まで書いた・読んだか
- 読み込みが終わった後に `in.position() == data.size()` を確かめると、「データの後ろに余計なものがある（形が違うかもしれない）」ことに気づけます。

### alloc_limit {#alloc_limit}

```cpp
template <std::size_t Limit>
struct alloc_limit;

zpp::bits::in in(data, zpp::bits::alloc_limit<1024 * 1024>{});
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `Limit` | `size_t`（定数） | 1 つのコンテナで確保してよい最大のバイト数 |

- 壊れたデータで巨大な要素数を読んでも、上限を超えたらエラーにして止めます。
- ネットワークから受け取るデータには必ず付けます。

### size1b {#size1b}

```cpp
zpp::bits::out out(data, zpp::bits::size1b{});
zpp::bits::in in(data, zpp::bits::size1b{});
```

- 文字列・コンテナの要素数を 1 バイト（最大 255）で書きます。
- 短い名前やタグしか無いデータで、サイズを小さくできます。255 を超えると失敗します。
- 書くときと読むときで、同じオプションを渡します。

### size2b {#size2b}

```cpp
zpp::bits::out out(data, zpp::bits::size2b{});
```

- 要素数を 2 バイト（最大 65535）で書きます。通信のパケットなどでよく使います。

### size8b {#size8b}

```cpp
zpp::bits::out out(data, zpp::bits::size8b{});
```

- 要素数を 8 バイトで書きます。40 億を超える要素数があり得るときだけ使います。

### size_varint {#size_varint}

```cpp
zpp::bits::out out(data, zpp::bits::size_varint{});
```

- 要素数を可変長（小さい数は 1 バイト、大きくなると増える）で書きます。
- ほとんどのコンテナは要素数が小さいので、サイズが小さくなります。少しだけ遅くなります。

### varint {#varint}

```cpp
template <std::integral Type, varint_encoding Encoding = varint_encoding::normal>
struct varint;

using vint32_t = varint<std::int32_t>;
using vuint32_t = varint<std::uint32_t>;
using vint64_t = varint<std::int64_t>;
using vsint32_t = varint<std::int32_t, varint_encoding::zig_zag>;  // 負の数も小さく
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `Type` | 型引数 | 中身の整数型 |
| `Encoding` | `varint_encoding` | `normal`（普通）か `zig_zag`（負の数も小さくなる） |

- 値が小さいほど少ないバイトで書く整数型です（0〜127 なら 1 バイト）。
- メンバの型を `zpp::bits::vuint32_t` にすると、そのメンバだけ可変長で保存されます。ID や個数など、小さい数が多いデータで便利です。

### endian::big {#endian_big}

```cpp
zpp::bits::out out(data, zpp::bits::endian::big{});
```

- 数値をビッグエンディアン（大きい桁が先）で書きます。`endian::network{}` も同じ意味です。
- ネットワークのプロトコルで決められているときや、他のプログラムと形式を合わせるときに使います。普通はデフォルト（リトルエンディアン）のままで大丈夫です。

### in_out {#in_out}

```cpp
template <typename ByteView, typename... Options>
constexpr auto in_out(ByteView&& view, Options&&... options);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `view` | `ByteView&` | 自分で用意したバッファ |
| `options` | オプション型 | オプション |

- 戻り値: そのバッファを使う `in` と `out` の組
- `data_in_out` と違って、バッファを自分で用意します（`std::array` など）。

```cpp
std::array<std::byte, 128> packet{};
auto [in, out] = zpp::bits::in_out(packet);
```

### to_bytes {#to_bytes}

```cpp
template <auto Object, typename... Options>
constexpr auto to_bytes();
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `Object` | 型引数 | バイト列にする値（コンパイル時の定数） |

- 戻り値: `std::array<std::byte, N>`。コンパイル時に計算される
- テストで「この構造体はこのバイト列になる」と確かめるときなどに使います。学生のゲームではほぼ使いません。

### from_bytes {#from_bytes}

```cpp
template <auto Data, typename Type, typename... Options>
constexpr auto from_bytes();
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `Data` | 型引数 | バイト列（コンパイル時の定数） |
| `Type` | 型引数 | 作る型 |

- 戻り値: `Type` の値。コンパイル時に計算される

## フラグ・オプション {#flags}

`in` / `out` / `data_in_out` の後ろの引数に渡します。**書くときと読むときで同じものを渡す**必要があります。

- `zpp::bits::size1b{}`: 要素数を 1 バイトで
- `zpp::bits::size2b{}`: 要素数を 2 バイトで
- `zpp::bits::size4b{}`: 要素数を 4 バイトで（デフォルト）
- `zpp::bits::size8b{}`: 要素数を 8 バイトで
- `zpp::bits::size_native{}`: 要素数を `std::size_t` の大きさで
- `zpp::bits::size_varint{}`: 要素数を可変長で
- `zpp::bits::no_size{}`: 要素数を書かない（読む側が数を知っているとき）
- `zpp::bits::endian::big{}`: ビッグエンディアン
- `zpp::bits::endian::little{}`: リトルエンディアン
- `zpp::bits::endian::network{}`: ネットワークの順番（ビッグエンディアン）
- `zpp::bits::endian::swapped{}`: 今の CPU と逆の順番
- `zpp::bits::alloc_limit<N>{}`: 読み込みで確保する上限（バイト）
- `zpp::bits::append{}`: `out` で、バッファの最後から書き足す

## ゲームでの使いどころ

- オンラインの通信: 固定バッファ + `size2b` + `alloc_limit`。パケットの種類は `std::variant` で
- リプレイ: 毎フレームの入力の構造体を vector に溜めて、まとめて保存
- 製品版のマスターデータ: 開発中の JSON / YAML をビルド時に zpp_bits のバイナリに変換
- セーブデータ: 先頭にマジックナンバーとバージョン番号を書く
- ゲームの状態のスナップショット: ロールバック（巻き戻し）のために毎フレーム状態を保存

!!! note "RPC と Protocol Buffers 互換"
    zpp_bits には、関数呼び出しをシリアライズする **RPC** の仕組みと、Google の Protocol Buffers 互換の形式（`zpp::bits::pb`）で読み書きする機能も入っています。サーバーと通信するときに便利ですが、まずは普通の使い方に慣れてからにします。

## よくあるミス

??? failure "結果を確認しない"
    `in(save);` だけ書くと、失敗しても気づきません（`[[nodiscard]]` の警告が出ます）。`.or_throw()` か `failure()` で必ず確認します。

??? failure "構造体の形を変えて古いデータを読む"
    メンバを追加・削除・並べ替えると、古いデータは読めません。エラーにならずにでたらめな値になることもあります。先頭にバージョン番号を書き、古い形の構造体を残しておきます。

??? failure "書くときと読むときでオプションが違う"
    `out(data, zpp::bits::size2b{})` で書いたものをオプションなしの `in(data)` で読むと、要素数を 4 バイトとして読んでしまい、ずれます。

??? failure "int のつもりで long を使う"
    `long` は Windows では 4 バイト、Linux では 8 バイトです。他の環境とデータをやり取りするなら、`std::int32_t` など大きさの決まった型を使います。

??? failure "ポインタを保存しようとする"
    普通のポインタはコンパイルエラーです。所有しているなら `std::unique_ptr`、参照しているだけなら ID で保存します。

??? failure "in / out をバッファより長く使う"
    `data_in_out` の `in` と `out` は `data` を参照しています。`data` をムーブしたり消したりした後に使うと未定義動作です。

## 類似ライブラリ

| ライブラリ | 違い |
| --- | --- |
| [struct_pack](struct-pack.md) | 同じくらい速い。型のハッシュでデータの形をチェックでき、互換フィールドでメンバを足せる |
| [cereal](cereal.md) | バージョン管理と継承に対応。速さは劣る |
| [cista](cista.md) | 読み込みでコピーしない。専用の型を使う |
| bitsery | ゲーム・通信向け。ビット単位で詰められる。C++11 から使える |
| alpaca | zpp_bits に似た、構造体を自動で保存するライブラリ。バージョンのチェック機能がある |

## これだけ覚える

!!! abstract "まとめ"
    - [x] `auto [data, in, out] = zpp::bits::data_in_out();` → `out(x).or_throw()` → `in(x).or_throw()`
    - [x] 構造体なら何も書かなくてよい。クラスは `members<N>` か `serialize` 関数
    - [x] 結果は必ず確認する（`or_throw` / `failure`）
    - [x] バージョン番号は自分で先頭に書く。古い形の構造体は残す
    - [x] 書くときと読むときで同じオプション
    - [x] 信用できないデータには `alloc_limit`

## 関連ページ

- [シリアライズの概要](../../engine/serialization/index.md)
- [yalantinglibs（struct_pack）](struct-pack.md)
- [cereal（バイナリ・定番）](cereal.md)
- [cista（バイナリ・ゼロコピー）](cista.md)
- [zpp_bits（GitHub）](https://github.com/eyalz800/zpp_bits)
