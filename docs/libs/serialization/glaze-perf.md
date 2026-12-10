---
title: Glaze：性能・サイズ・補助の道具
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze：性能・サイズ・補助の道具

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/glaze.hpp>`
</div>

[Glaze](glaze.md) は何も設定しなくても速いライブラリです。それでもゲームには 2 つの方向の悩みが出ます。1 つは「もっと速くしたい」です。毎フレーム何千もの値を読み書きするなら確保と検査の 1 つ 1 つが効きます。もう 1 つは「小さくしたい」です。携帯機・Web（WebAssembly）・組み込みでは、バイナリの大きさの上限が先に来ます。ビルドが遅いのも地味につらい悩みです。

このページはその調整のつまみを集めています。コンパイラーの設定・SIMD・最適化レベル（速さと大きさの選択）・確保を減らす書き方・バッファとコンテキストの使い回し・`std::string_view` のフィールドを扱います。後半には公式ドキュメントにある補助の道具（スレッドプール・データの記録・コマンドラインのメニュー・時間の計測）も載せます。

公式ドキュメントの `optimizing-performance.md`・`optimization-levels.md`・`thread-pool.md`・`recorder.md`・`cli-menu.md`・`time-trace.md` を全部読んで書いています。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。数字（バイト数や倍率）は公式の記述をそのまま写したもので、手元で測ったものではありません。

!!! tip "ポイント"
    - まず最適化つきでビルドする（`-O2` か `-O3`。MSVC なら Release）。これが一番効く。
    - SIMD の選択はコンパイル時に決まる。実行時の切り替えはないので動かす機械より新しい命令を指定すると落ちる。
    - 小さくしたいなら `glz::opts_size{}` か CMake の `glaze_DEFAULT_OPTIMIZATION_SIZE`。
    - 呼び出しのたびに確保するのは `write_json(value)` の形。繰り返すならバッファを渡す形を使う。
    - 入力は `std::string` が一番速い。`is_padded` は測ってから条件を守れるときだけ。
    - 構造体は JSON の形に合わせる。`glz::generic` は中身が分からないときだけ。

## 全体像 {#overview}

整数と浮動小数点の文字列への変換には、速くするための表があります。表の大きさが最適化レベル `normal` と `size` の主な違いです。

<svg class="fig flow" viewBox="0 0 720 230" role="img" aria-label="最適化レベルによる表の大きさ"><defs><marker id="gnG" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">normal と size の表の大きさ</text><text x="14" y="52" text-anchor="start" style="font-size:12px;font-weight:600">整数 → 文字列の表</text><rect x="16" y="60" width="400" height="26" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="216.0" y="77.0" text-anchor="middle" style="font-size:13px;font-weight:600">normal：約 40 KB</text><rect x="16" y="92" width="10" height="26" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="21.0" y="109.0" text-anchor="middle" style="font-size:13px;font-weight:600"></text><text x="34" y="110" text-anchor="start" style="font-size:12px">size：約 400 バイト</text><text x="14" y="148" text-anchor="start" style="font-size:12px;font-weight:600">浮動小数点の 10 のべき乗の表</text><rect x="16" y="156" width="170" height="26" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="101.0" y="173.0" text-anchor="middle" style="font-size:13px;font-weight:600">normal：約 17 KB</text><rect x="16" y="188" width="10" height="26" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="21.0" y="205.0" text-anchor="middle" style="font-size:13px;font-weight:600"></text><text x="34" y="206" text-anchor="start" style="font-size:12px">size：作り直して約 1.4 KB</text><text x="560" y="100" text-anchor="middle" style="font-size:12px">キー検索：ハッシュ表 → 線形探索</text><text x="560" y="120" text-anchor="middle" style="font-size:12px">（size は表そのものを持たない）</text></svg>

`normal` は約 40 KB の整数の表と約 17 KB の浮動小数点の表を持つ代わりに速くなります。`size` は小さな表（約 400 バイト）と必要な値を作り直す方式（約 1.4 KB）にして、キーの検索をハッシュ表から線形探索に変えます。合計で 55 KB ほど小さくなります。

## コンパイラーの設定 {#compiler}

最適化つきのビルドが性能にとって最も重要です。`-O2` か `-O3` を使います。ビルドした機械でそのまま動かすなら `-march=native` も使えます。MSVC では Release の構成にします。デバッグのビルドでは Glaze の強制インライン化も自動で切れます（`NDEBUG` が定義されていないとき）。

### SIMD の自動選択 {#simd-flags}

Glaze はコンパイラーが定義するマクロでビルド先の CPU を調べ SIMD の旗を自動で定義します。x86 の旗はすべて x86-64 の分岐（`__x86_64__` か `_M_X64`）の中だけで有効で、`GLZ_DISABLE_SIMD` ですべて抑えられます。32 ビットの x86 のビルドは `-mavx2` を付けても、どの旗も定義しません。

| 旗 | 定義される条件 | 意味 |
| --- | --- | --- |
| `GLZ_USE_SSE2` | x86-64 なら常に | SSE2 |
| `GLZ_USE_SSSE3` | `__SSSE3__`（MSVC は `__AVX__` で） | バイト単位のシャッフル |
| `GLZ_USE_AVX2` | `__AVX2__` | AVX2 |
| `GLZ_USE_AVX512BW` | `__AVX512BW__`（MSVC は `__AVX512F__` で） | AVX-512BW |
| `GLZ_USE_NEON` | `__aarch64__`・`_M_ARM64`・`__ARM_NEON` | ARM の NEON |
| `GLZ_USE_NEON64` | `__aarch64__`・`_M_ARM64` | AArch64（16 バイトの表引きが全部ある） |
| `GLZ_USE_WASM_SIMD128` | `__wasm_simd128__` | WebAssembly |

これらはコンパイラーが目的の構造に合わせて設定するマクロなので、クロスコンパイルでも正しく動きます（x86 の機械で ARM 向けにビルドしたら `__x86_64__` は定義されません）。

旗は**排他ではなく累積**します。AVX2 が使えるときは `GLZ_USE_SSE2` と `GLZ_USE_AVX2` が両方定義され文字列のエスケープは両方を組み合わせます。AVX2 の経路が 32 バイトずつを処理し、余りの 16 バイトを SSE2 の経路が処理します。

### 選ばれた経路を調べる {#simd_info}

`glz::simd_info` は速くした各部分がどの SIMD の経路へコンパイルされたかを報告します。リフレクションできるのでベンチマークの道具へ丸ごと出力できます。

```cpp
std::string report;
std::ignore = glz::write_json(glz::simd_info, report);   // 構造体をそのまま JSON にする
// {"detected":"AVX512BW","utf8_validation":"AVX512BW","string_escape":"AVX2",
//  "float_write":"SSE4.1","structural_skip":"AVX512BW"}      ← 公式ドキュメントの出力例
```

各欄は `std::string_view` なので値で比べられ `constexpr` の文脈でも使えます。欄の意味と値は次のとおりです。

| 欄 | 意味 | 取りうる値 |
| --- | --- | --- |
| `detected` | 旗が有効にした最も広い命令セット | `AVX512BW`・`AVX2`・`SSSE3`・`SSE2`・`NEON64`・`NEON`・`WASM_SIMD128`・`scalar` |
| `utf8_validation` | UTF-8 の検証 | `AVX512BW`・`AVX2`・`SSSE3`・`NEON64`・`WASM_SIMD128`・`scalar` |
| `string_escape` | 文字列のエスケープ | `AVX2`・`SSE2`・`NEON`・`SWAR` |
| `float_write` | 浮動小数点の書き出し（zmij） | `NEON`・`SSE4.1`・`SSE2`・`scalar` |
| `structural_skip` | 構造に入れない値の読み飛ばし | `AVX512BW`・`AVX2`・`SSE2`・`NEON64`・`WASM_SIMD128`・`SWAR` |

`SWAR` は SIMD Within A Register の略で、`uint64_t` に 8 バイトを詰めて同時に処理する方法です。組み込み関数（intrinsics）が要らず Glaze はどこでもこれに戻ります。そのため、ほかの欄の `scalar` は 1 バイトずつ処理する意味ではありません。

`float_write` は既定の浮動小数点の経路だけを示します。`float_format` オプションを設定すると浮動小数点は `std::format` を通りどの欄にも出ません。

**欄どうしは食い違います。** だから、1 つの名前ではなく構造体にしてあります。`detected` は上限でそれだけだと多くのビルドを誤って表します。たとえば、文字列のエスケープには AVX-512 の補助も WASM の補助もなく、AVX-512 のビルドでも AVX2 で、WASM のビルドは SWAR でエスケープします。UTF-8 の検証にはバイト単位のシャッフルが要り素の SSE2 と 32 ビット NEON にはないので、ほかの部分がベクトル化されていても、スカラー版で検証します。浮動小数点の書き出しは Glaze の `GLZ_USE_*` ではなく自前の検出（`__SSE2__` と `__ARM_NEON`）で動き、`GLZ_DISABLE_SIMD` だけに従います。`detected` が上限にさえなりません。SSE2 のある 32 ビット x86 のビルドは、`detected == "scalar"` で `float_write == "SSE2"` です。読み飛ばしは他より要求が低く（バイトの比較とバイトごとのビットを集める方法だけ）、32 ビット NEON だけが、ペアごとに集める命令を持たないので SWAR で読み飛ばし、文字列のエスケープは NEON で行います。気にする欄をその欄で直接確かめます。`detected` から推測しません。

選択はプリプロセッサーの中だけで決まり**実行時の切り替えはありません**。この報告は動いている機械ではなく、**翻訳単位**を表します。`"AVX2"` と報告するビルドは AVX-512 も対応する機械では AVX2 で動き、どちらも対応しない機械では落ちます。`glz::simd_info` は内部リンケージなので翻訳単位ごとに自分のコピーを持ちます。ファイルによって `-mavx2` の有無が違うプロジェクトでもそれぞれが正確な値を持ち、読んだファイルの値を読めます。

`utf8_validation` には `generic16`・`generic32`・`generic64` の値もあります。`GLZ_UTF8_GENERIC_WIDTH` が普通の C++ で書いた幅に依存しない検証器を選んだという意味で、実機で動かせない幅のアルゴリズムを試すための道具です。普通のビルドでは選ばれません。

コンパイル時に分岐するなら `GLZ_USE_*` のマクロを使います。文字列への `static_assert` は綴りが完全に一致したときだけ等しいので、打ち間違えるとエラーにならず**常に成り立つ**表明になります。

### SIMD を切る {#disable-simd}

SIMD の組み込み関数を全部切るには、CMake で次のようにします。

```cmake
set(glaze_DISABLE_SIMD_WHEN_SUPPORTED ON)
```

これは `GLZ_DISABLE_SIMD` を INTERFACE の定義にするので、`glaze::glaze` に結ぶターゲット全部へ伝わります。CMake を使わないなら Glaze のヘッダーの前に `GLZ_DISABLE_SIMD` を定義します。

Glaze の最適化の多くは SWAR（SIMD Within A Register）で、どの環境でも動き組み込み関数も特別なコンパイラーの設定も要りません。組み込み関数は JSON の文字列エスケープなど特定の速い経路にだけ使われるので、切っても全体の性能への影響は小さいのが普通です。

## ビルドの時間を縮める {#compile-time}

Glaze は最高の実行時性能のために強制インライン化（`GLZ_ALWAYS_INLINE`）を多用します。性能の頂点より**コンパイル時間**を重視するなら強制インライン化を切れます。

```cmake
set(glaze_DISABLE_ALWAYS_INLINE ON)
```

または、Glaze のヘッダーの前に `GLZ_DISABLE_ALWAYS_INLINE` を定義します。`GLZ_ALWAYS_INLINE` と `GLZ_FLATTEN` が普通の `inline` のヒントに戻り何をインライン化するかはコンパイラーが決めます。

この設定が減らすのは主にコンパイル時間で、バイナリの大きさではありません。最近のコンパイラーは自分の判断で熱い経路をインライン化するので、大きさの縮みは小さいことが多いです。デバッグのビルドでは `NDEBUG` が定義されていないとき強制インライン化は自動で切れます。

## バイナリを小さくする {#binary-size}

### 最適化レベル {#optimization-levels}

`optimization_level` オプションがバイナリの大きさと実行時性能の取引を制御します。組み込み機器・WebAssembly・モバイルのように大きさが効く環境のための設定です。

```cpp
// 既定（normal）：最高の性能
auto json = glz::write_json(obj);

// 大きさを優先する
auto json2 = glz::write<glz::opts_size{}>(obj);
auto ec = glz::read<glz::opts_size{}>(value, buffer);
```

2 つのレベルの違いは 4 つの観点にあります。整数の文字列化は `normal` が `to_chars_40kb`（40 KB の表）、`size` が `to_chars`（400 バイトの表）です。浮動小数点の文字列化は `normal` が zmij（約 17 KB の 10 のべき乗の表）、`size` が zmij の `OptSize=true`（表を捨てて作り直す。約 1.4 KB）です。キーの検索は `normal` がハッシュ表、`size` が線形探索です。つまり `size` は**小さな表と作り直しの計算**と引き換えに速さを少し手放します。

#### normal（既定） {#level-normal}

最高の実行時性能のための既定のレベルです。次の 2 つの書き方は同じです。

```cpp
glz::write_json(obj, buffer);
glz::write<glz::opts{}>(obj, buffer);
```

特徴は整数から文字列への変換に 40 KB の数字の表を使って速くすること、浮動小数点の変換に約 17 KB の 10 のべき乗の表を持つ zmij を使うこと、キー検索にコンパイル時に作ったハッシュ表を使って O(1) にすること大量の JSON を処理するときに最良の処理量を出すことです。

#### size {#level-size}

組み込み機器向けにバイナリの大きさを最小にします。

```cpp
glz::write<glz::opts_size{}>(obj, buffer);
glz::read<glz::opts_size{}>(obj, buffer);
```

整数には `glz::to_chars` を使います（400 バイトの表で、`std::to_chars` の 1.6 倍速いと公式は書いています）。浮動小数点には `glz::to_chars<T, OptSize=true>` を使います（zmij の 10 のべき乗の表を捨てて、その場で作り直します）。キーの一致は既定で線形探索で行いハッシュ表を作りません。バイナリはかなり小さくなります。

おおよその縮みは整数の表が 400 バイトと 40 KB の差で約 39 KB、zmij の表を捨てて約 15.8 KB、ハッシュ表をなくすぶんが構造体次第でです。

#### ビルド全体の既定を size にする {#default-size}

`glz::opts_size{}` を呼び出しごとに渡す方法は 1 つでも渡し忘れて、既定のオプションのまま呼ぶ（たとえば `glz::write_json(obj, buffer)` や推移的に呼ばれる `glz::format_error`）と大きな表が静かにリンクし直されます。フラッシュが限られた対象では「呼び出しごとに選ぶ」のではなく、`size` を**全体の既定**にしたくなります。

CMake のオプションを有効にします。

```cmake
set(glaze_DEFAULT_OPTIMIZATION_SIZE ON)
# または cmake -Dglaze_DEFAULT_OPTIMIZATION_SIZE=ON ...
```

これは `GLZ_DEFAULT_OPTIMIZATION_SIZE` を INTERFACE のコンパイル定義として足し、レベルを指定しない任意のオプション型（素の `glz::opts{}` など）の既定を切り替えます。整数・浮動小数点・構造体ごとのハッシュ表の省略が、すべて一緒に切り替わります（`opts_size` と同じ仕組みです）。

CMake を使わないなら Glaze を読み込む前にマクロを直接定義します。ビルド全体で同じ定義にしなければなりません。

```cpp
#define GLZ_DEFAULT_OPTIMIZATION_SIZE
#include "glaze/glaze.hpp"
```

押さえておく点が 3 つあります。**呼び出しごとの指定が優先**されます。`optimization_level::normal` を明示すれば size が既定のビルドでも速い表が使われます。熱い経路だけを速さへ戻せます。大きな表へ戻る唯一の道が明示的で検索できる `normal` なので、うっかり入る事故がなくなります。**保証は確かめられます。** size が既定で `normal` を明示しなければ、どこも `glz::to_chars_40kb` を ODR で使わないので、40 KB の `digit_quads` の表は `-Wl,--gc-sections` がなくても出力されません。`nm -C <バイナリ> | grep digit_quads` で出力がないことを確かめられます。細かく制御したいなら `GLZ_DEFAULT_OPTIMIZATION_LEVEL` を `glz::optimization_level` の値に直接定義します。

#### 独自のオプション構造体 {#level-custom}

最適化レベルはオプション構造体のメンバーとして持てます。ほかのオプションとも組み合わせられます。

```cpp
struct my_opts : glz::opts
{
   glz::optimization_level optimization_level = glz::optimization_level::size;
   bool prettify = true;                               // ほかのオプションも足せる
};

glz::write<my_opts{}>(obj, buffer);

struct embedded_opts : glz::opts
{
   glz::optimization_level optimization_level = glz::optimization_level::size;
   bool minified = true;                  // 空白の解析も省いて、コードを小さくする
   bool error_on_unknown_keys = false;    // 寛容な読み込み
};
```

#### プラットフォームの注意と選び方 {#level-platform}

どちらのレベルも浮動小数点に `glz::to_chars`（zmij）を使います。違いは 10 のべき乗の表をリンクする（`normal`）かその場で作り直す（`size`）かだけです。どちらのバリエーションもベアメタルや古い Apple のターゲットを含む、すべてのプラットフォームで動きます。

選び方はサーバー側の JSON の処理とデスクトップのアプリが `normal`、組み込み機器が `size` です。ゲームのうち携帯機や Web の版では `size` を試す価値があります。

### 線形探索のオプション {#linear_search}

きめ細かく制御するなら線形探索だけを単独で有効にできます。

```cpp
struct small_binary_opts : glz::opts {
   bool linear_search = true;     // ハッシュ表の代わりに、線形探索でキーを探す
};

auto ec = glz::read<small_binary_opts{}>(value, buffer);
```

バイナリが普通は既定より **40〜50% 小さく**なります。ジャンプ表ではなく fold 式による分岐を使うこと構造体ごとのハッシュ表の生成をなくすこと、テンプレートの展開の肥大を減らすことの 3 つの効果です。代わりにフィールドの多いオブジェクトの解析は少し遅くなりますが、ほかの JSON ライブラリと並ぶ水準は保たれます。フィールドが 10 未満のオブジェクトでは、差はわずかです。

## 最適なデータ構造と配置 {#layout}

JSON と C++ のオブジェクトの配置は、**そろえる**のが一番です。C++ の構造体は JSON のオブジェクトに似せその逆も同じです。

コンパイル時に分かっていることは C++ の型で表します。名前がコンパイル時に分かっているなら `struct` にします。配列の大きさが固定でスタックに置けるなら `std::array` にします。普通の C++ の性能の助言はそのまま当てはまります。Glaze はあなたのデータ構造の上の薄いインターフェースの層にすぎないからです。順序が要らないなら `std::map` より `std::unordered_map` を選びます。

`glz::generic` は読み込む JSON について**何も分からない**ときだけ使います。

フィールドの数が多い構造体はより複雑なハッシュのアルゴリズムが要ることが多いので、構造体のフィールドを減らせれば、普通はハッシュの性能がよくなります。

### 構造体のメンバーの順序 {#member-order}

メンバーの順序は性能に関係しません。Glaze は C++ の構造体にコンパイル時に作ったハッシュ表を使うので、順序を変えて読んでも性能への影響はほとんどありません。

## 確保を減らす {#allocations}

オブジェクトとバッファを内部で確保しない API を使います。繰り返して直列化や解析をするなら前のバッファとオブジェクトを使い回します。

書き出しでは次の差があります。

```cpp
auto ec = glz::write_json(value, buffer);   // 呼び出しが 2 回以上あるなら、こちらを使う
auto result = glz::write_json(value);       // 呼び出しの中でバッファを確保する
```

読み込みも同じです。

```cpp
auto ec = glz::read_json(value, buffer);       // 呼び出しが 2 回以上あるなら、こちらを使う
auto result = glz::read_json<Value>(buffer);   // 呼び出しの中で Value を作る
```

### コンテキストを使い回す {#context}

Glaze は解析と直列化のあいだ内部で `glz::context` を使います。中に**スクラッチバッファ**があり特定の場面で一時の置き場になります。エスケープを外す必要があるオブジェクトのキーの解析、`quoted` で包んだ値の読み込み `escape_bytes` の復号、ファイルシステムのパスの読み込みなどです。ほとんどの解析と直列化はスクラッチバッファを使いません。そのため、文字列や数値だけの単純な構造体ではコンテキストを使い回しても得が少ないです。既定では呼び出しごとに新しいコンテキストを作ります。

```cpp
// 呼び出しごとにコンテキストが作られて壊される（スクラッチバッファも）
for (auto& item : items) {
   auto ec = glz::read_json(item, buffers[i]);
}
```

熱いループではコンテキストを 1 つ作って、全部の呼び出しへ渡せます。スクラッチバッファは必要に応じて伸び呼び出しをまたいで使い回されるので、確保の繰り返しを避けられます。

```cpp
glz::context ctx{};                                      // 1 回だけ作る
for (auto& item : items) {
   auto ec = glz::read<glz::opts{}>(item, buffers[i], ctx);   // 同じ ctx を渡す
}
```

これが最も効くのはスクラッチバッファを使うデータ（エスケープされたキーのあるオブジェクト・`quoted` のフィールド・ファイルシステムのパス）を、狭いループで解析するときです。

コンテキストには最後の呼び出しのエラーが残るので、呼び出しごとに結果を確かめます。すべての読み書きはきれいな状態から始まります。エラー・独自のエラーメッセージ・前の呼び出し（失敗したものも含む）が残した入れ子の深さは、リセットされるので呼び出しのあいだで消す必要はありません。

`glz::context` から継承した独自のコンテキストもスクラッチバッファの再利用の利点を受けます。

```cpp
struct my_context : glz::context {
   size_t max_string_length = 1024;
};

my_context ctx{};
for (auto& msg : messages) {
   auto ec = glz::read<glz::opts{}>(msg.value, msg.buffer, ctx);
   if (ec) { /* エラーを処理する */ }
}
```

## バッファ {#buffers}

入力と出力のバッファには `std::string` を使うことが勧められます。既定の `null_terminated` が期待する終端の `'\0'` を持っているからです。

Glaze は渡されたバッファを読み**変更しません**。`const std::string&` や文字列の全体を指す `std::string_view` でも同じ速さです。文字列の一部だけを指すビューはビューの後ろの 1 バイトが終端ではないので、`null_terminated = false` が必要です。自分で終端を持たないバッファ（`std::vector<char>` や `QByteArray` に似た入れ物）は、境界つきで読まれオブジェクトと数値が中心の文書で、約 20% 遅くなります。

以前の Glaze は `std::string` を読むあいだ非 const のものに数バイトだけ足して、あとで縮めました。固定幅のロードが文書の終わりを越えて、そのとき読めるようにしたバイトを読めるようにするためでした。今は行いません。そうしたロードはすべてバッファの終わりに対して自分で範囲を確かめ呼び出し側のバッファには手を加えません。その増加に頼っていたなら次の `is_padded` を見ます。

### is_padded {#is_padded}

`is_padded` はすでに持っているバッファについて、**自分が**約束する任意の取り決めです。終端の `end` の後ろに `glz::padding_bytes`（16）バイトの読めるメモリが続いているという約束です。範囲を確かめない読み込みを取り戻せます。各バッファの最後の塊に少し効きほかの場所には効きません。

```cpp
std::string buffer = get_json();
const size_t size = buffer.size();
buffer.resize(size + glz::padding_bytes);      // 約束する余白を作る
buffer.resize(size);                            // 容量は残る。size は文書の大きさ

// 文書のビュー。その終わりの後ろに、読めるバイトがある
constexpr auto opts = glz::is_padded_on<glz::opts{}>();
auto ec = glz::read<opts>(value, std::string_view{buffer.data(), size});
```

これは読み込みの側が**そのまま信じる**約束です。確かめませんし確かめることもできません。その余白のないバッファは範囲外を読むので、**未定義動作**になります。クラッシュするかその後ろに何があるかで、静かに間違った値になります。

Address Sanitizer は、範囲外の読み出しを見つけますが、確保が文書の終わりでちょうど終わっているときだけです。`std::string` は普通 `size()` の後ろに余った容量を持つので、約束が破られていても試験では問題なく見えることがあります。ぴったりの大きさの確保で確かめます。

`is_padded` を切っておくのは常に正しいので、測って必要を確かめバッファの確保を自分が管理しているときでなければ、使わないでください。終端の `'\0'` については何も言いません。それは `null_terminated` が行う別の約束です。

## コンパイル時のオプション {#compile-options}

Glaze にはコンパイル時に処理されて、生成されるアセンブリへ直接影響するオプションがあります。既定は性能を優先する値になっています。必要でない限り既定から変えないでください。

- `null_terminated = true`: 終端のあるバッファを使うとコードは終端の検査が減り分岐が減ります。
- `error_on_unknown_keys = true`: 未知のキーでエラーにすると、ハッシュが効率的になります。未知のキーを全部拒否でき追加の処理が要らないからです。
- `error_on_missing_keys = false`: キーの欠落でエラーにするには、全部のキーが読まれたかをビットマップで確かめる必要があり費用が増えます。

## std::string_view のフィールド {#string_view}

データをコピーしたくないまたは新しくメモリを確保したくないなら JSON のフィールドに `std::string_view` を使えます。

`std::string_view` は元の入力バッファの中の JSON 文字列を指します。その値を読んでいるあいだ入力バッファを**必ず**生かしておきます。

`std::string_view` へ解析するとき Glaze はエスケープのある JSON 文字列（たとえばエスケープされた Unicode）を**復元しません**。エスケープされたままの形で残り確保も起きません（元のバッファは生かしておきます）。復元したいなら `std::string_view` を `std::string` へ読み直せます。普通は `std::string` を使います。Glaze はとても効率よくエスケープを外し、必要なだけメモリを増やすからです。ただし、最高の性能が要り `std::string_view` を使っているあいだバッファが生きていると分かっているとき、またはヒープの確保を避けたいときに `std::string_view` の選択肢があります。ストリームから読むときは使えません（[Glaze：RPC・HTTP・性能](glaze-network.md#streaming)）。

## スレッドプール（glz::pool） {#thread-pool}

Glaze には JSON の研究コード（複数のパラメーターを並列に調べる仕組み）を効率よく動かすための、スレッドプールがあります。ただし、汎用なのでいろいろな用途に使えます。スレッドへ渡すデータのコピーを最小にするよう作られています。

```cpp
glz::pool pool(4);                 // 4 本のスレッドで動くプールを作る
std::atomic<int> x = 0;
auto f = [&] { ++x; };             // 作業の関数

for (auto i = 0; i < 1000; ++i) {
  pool.emplace_back(f);            // ジョブを並列で動かす
}
pool.wait();                       // すべてのジョブが終わるまで待つ
expect(x == 1000);
```

プールはジョブの待ち行列を持ちコンストラクターに指定したスレッド数を上限として並列に実行します。スレッド数を指定しなければ使えるスレッドをすべて使います。

作業の関数が値を返すなら `std::future` で受け取れます。

```cpp
glz::pool pool;                                          // 使えるスレッドを全部使う
auto f = [] {
  std::mt19937_64 generator{};
  std::uniform_int_distribution<size_t> dist{ 0, 100 };
  return dist(generator);                                // 値を返す
};

std::vector<std::future<size_t>> numbers;
for (auto i = 0; i < 1000; ++i) {
  numbers.emplace_back(pool.emplace_back(f));            // emplace_back が future を返す
}
```

## データの記録（glz::recorder） {#recorder}

`record/recorder.hpp` は型が混ざったデータを効率よく記録する道具です。テンプレート引数に対応する型をすべて並べます。記録はそれらの型の `std::deque` を要素にした variant として持ちます。`std::vector` の再確保を避けるために `std::deque` を使っていて、長さが分からない場面で記録を使うのが一般的です。

`glaze/glaze.hpp` はこれを取り込みません。使うには `glaze/record/recorder.hpp` を直接取り込みます。

```cpp
#include "glaze/record/recorder.hpp"

glz::recorder<double, float> rec;     // double と float を記録できる

double x = 0.0;
float y = 0.f;

rec["x"] = x;                         // 名前をつけて、変数を登録する
rec["y"] = y;

for (int i = 0; i < 100; ++i) {
   x += 1.5;
   y += static_cast<float>(i);
   rec.update();                      // x と y の今の状態を記録する
}

glz::write_file_json(rec, "recorder_out.json", std::string{});   // JSON のファイルへ書き出す
```

ゲームではシミュレーションの値の時系列をファイルに残して、あとでグラフにする使い方が考えられます（これは筆者の例です）。

## コマンドラインのメニュー {#cli-menu}

Glaze は入れ子の構造体から、コマンドラインのメニューを作れます。呼び出せる値を持つ構造体を作って組み合わせメニューの階層を作ります。コマンドの名前は関数の名前から取るか `glz::meta` で自分で指定します。

画面を片付けたいときは `cls` か `clear` を入力して ENTER を押します。

```cpp
struct my_functions
{
   std::function<void()> hello = [] { std::printf("Hello\n"); };
   std::function<void()> world = [] { std::printf("World\n"); };
};

// この glz::meta は、メニューの名前を変えたいときだけ要る
template <>
struct glz::meta<my_functions>
{
   using T = my_functions;
   static constexpr auto value = object("hi", &T::hello, &T::world);   // hello の名前を hi にする
};

struct four_t
{
   four_t(glz::make_reflectable) {}   // メンバーのない構造体は、リフレクションのために要る

   std::pair<std::string, int> operator()() { return {"four", 4}; }   // 呼ばれる関数
};

struct more_functions
{
   std::function<std::string()> one = [] { return "one"; };
   std::function<int()> two = [] { return 2; };
   std::function<std::string_view()> three = [] { return "three"; };
   four_t four{};
};

struct a_special_function
{
   a_special_function(glz::make_reflectable) {}

   glz::raw_json operator()(const std::tuple<int, bool>& in)         // 引数を JSON の配列で受ける
   {
      return std::to_string(std::get<0>(in)) + " | " + std::to_string(std::get<1>(in));
   }
};

struct my_nested_menu
{
   my_functions first_menu{};                                         // 入れ子の構造体がサブメニューになる
   more_functions second_menu{};
   std::function<int(int)> user_number = [](int x) { return x; };
   std::function<std::string(const std::string&)> user_string = [](const auto& str) { return str; };
   a_special_function special{};
};

void nested_menu()
{
   my_nested_menu menu{};
   glz::run_cli_menu(menu);   // コマンドラインのメニューを表示して、入力を待つ
}
```

最上位のメニューはコンソールに次のように出ます。

```text
================================
  1   first_menu
  2   second_menu
  3   user_number
  4   user_string
  5   special
  6   Exit Menu
--------------------------------
cmd> 
```

ゲームの開発ではデバッグ用のコマンド（敵を出す・ステージを飛ぶ）をこの形で並べる、といった使い方が考えられます（筆者の例です）。公式にはゲームでの使い方の記述はありません。

## 時間の計測（glz::trace） {#time-trace}

Google の [Perfetto](https://ui.perfetto.dev/) で時間の軌跡を可視化できるように、Glaze は Google の [Trace Event Format](https://docs.google.com/document/d/1CvAClvFfyA5R-PhYUmn5OOQtYMH4h6I0nSsKchNAySU/preview) に沿った JSON を書き出します。C++ の簡単なプロファイリングに使えます。`glz::trace` クラスはスレッド安全です。

期間の記録には `begin` と `end`、非同期の記録には `async_begin` と `async_end` があります。

```cpp
#include "glaze/trace/trace.hpp"

glz::trace trace{};                     // 軌跡を持つ構造体

trace.begin("my event name");           // 計測を始める
// ここで何かを計算する
trace.end("my event name");             // 終える

auto ec = glz::write_file_json(trace, "trace.json", std::string{});   // Perfetto で開ける JSON
```

非同期のイベントは次のように書きます。

```cpp
glz::trace trace{};

trace.async_begin("my event name");
// ここで何かを計算する
trace.async_end("my event name");
```

### 引数（メタデータ） {#trace-args}

`begin` と `end` に追加の引数として `args` を渡すと Perfetto に付加情報として出ます。引数は JSON に直列化できる型なら何でもかまいません。

```cpp
trace.begin("my event name", arguments);           // 任意の型
// 処理
trace.end("my event name");

trace.begin("my event name", "My event description");   // 文字列の例
// 処理
trace.end("my event name");
```

### 切る {#trace-disable}

実行時に切るには `disabled` を立てます。データは集められません。

```cpp
trace.disabled = true;
```

コンパイル時に切るにはテンプレート引数 `Enabled`（既定は `true`）を `false` にします。コンパイル時に切れば計測のコードがバイナリから消えます。切ったときに `glz::trace` を JSON に書くと空のオブジェクト `{}` になります。

```cpp
glz::trace<false> trace{};
```

### スコープで終える {#trace-scope}

スコープを出たとき自動でイベントを終えます。

```cpp
{
  auto scoper = trace.scope("event name");    // trace.begin("event name") が呼ばれる
  // 処理
}
// スコープを出るとき、end("event name") が自動で呼ばれる
```

非同期のイベントの版もあります。

```cpp
{
  auto scoper = trace.async_scope("event name");   // trace.async_begin("event name") が呼ばれる
  // 処理
}
// trace.async_end("event name") が自動で呼ばれる
```

### グローバルな軌跡 {#trace-global}

`glz::trace` のインスタンスをあちこちに渡すのは面倒なので、グローバルなインスタンスも作れます。

```cpp
inline glz::trace global_trace{};
```

## よくあるミス

??? failure "Release のつもりが、速くならない"
    **原因**: 最適化なしのビルド。デバッグのビルドでは強制インライン化も切れる。
    **対処**: `-O2` か `-O3`（MSVC は Release）で測る。

??? failure "別の PC で動かしたら、不正な命令で落ちる"
    **原因**: `-march=native` や `/arch:AVX2` が、動かす機械より新しい命令を許した。SIMD の選択は実行時ではなく、コンパイル時に決まる。
    **対処**: 配布するバイナリは、動かす最低の機械に合わせる。必要なら `GLZ_DISABLE_SIMD`。

??? failure "is_padded にしたら、たまに壊れる"
    **原因**: 約束した余白がない。`std::string` の余った容量で試験では隠れていた。
    **対処**: ぴったりの大きさの確保で試す。測って必要が確かめられないなら使わない。

??? failure "string_view のフィールドの中身が壊れる"
    **原因**: 読み込んだあとで、入力のバッファを捨てた（またはストリームから読んだ）。`std::string_view` は入力の中を指す。
    **対処**: 入力のバッファを値を使い終わるまで生かす。ストリームから読むなら `std::string`。

??? failure "size の指定が効いていないように見える"
    **原因**: 呼び出しの一部が、既定の `glz::opts{}` のまま。そこで大きな表がリンクされる。
    **対処**: `glaze_DEFAULT_OPTIMIZATION_SIZE` で全体の既定を size にする。`nm -C <バイナリ> | grep digit_quads` で確かめる。

## これだけ覚える

- 最適化つきのビルドが第一。SIMD の選択はコンパイル時で、実行時の切り替えはない。
- 小さくするなら `opts_size`・`glaze_DEFAULT_OPTIMIZATION_SIZE`・`linear_search`。
- 繰り返す呼び出しはバッファを渡す形にする。熱いループでは `glz::context` を使い回す。
- 入力は `std::string`。`is_padded` と `string_view` は条件を守れるときだけ。
- 構造体を JSON の形に合わせる。メンバーの順序は性能に関係しない。
- 補助の道具は `glz::pool`・`glz::recorder`・`glz::run_cli_menu`・`glz::trace`。

## 関連ページ

- [Glaze](glaze.md)
- [Glaze：RPC・HTTP・性能](glaze-network.md)
- [Glaze：JSON の詳細](glaze-json.md)
- [Glaze：ほかの形式](glaze-formats.md)
- [Glaze：共有ライブラリのインターフェース](glaze-interfaces.md)

## 参考資料

Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>、v9.1.0 の時点）の次の文書を全部読んで書きました。

- `docs/optimizing-performance.md`、`docs/optimization-levels.md`
- `docs/thread-pool.md`、`docs/recorder.md`、`docs/cli-menu.md`、`docs/time-trace.md`

`docs/options.md` の `linear_search` の節と `docs/optimization-levels.md` から参照される詳細は読んでいません。zmij（浮動小数点の変換）と `to_chars_40kb` の中身は解説していません。サイズの数字（約 39 KB・15.8 KB・55 KB・40〜50%）と速度の数字（1.6 倍・約 20%）は、公式の記述のままでこのサイトでは測っていません。サンプルコードは公式の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。「ゲームでの使い方」と書いた例は公式にない筆者の想像です。
