---
title: FlatBuffers flatc とビルド（コンパイラーのオプション・生成コード）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# FlatBuffers flatc とビルド（コンパイラーのオプション・生成コード）

<div class="page-badges" markdown>
<span class="ver ver-11">C++11〜</span>
`flatc [オプション] ファイル...`
</div>

FlatBuffers の作業の中心にあるのが、コンパイラーの `flatc` です。スキーマ（`.fbs`）から各言語のコードを作るのが一番の仕事ですが、それだけではありません。JSON をバイナリに変換する、バイナリを JSON に戻すスキーマの進化が正しいかを検査する、バイナリを 1 バイトずつ注釈つきで見るといった、データを扱う道具としての機能も持っています。ゲームの開発ではエディターで作った JSON をビルドのときにバイナリにして、ゲームに入れる使い方をよくします。

このページは公式ドキュメントの `flatc`（Compiler）、Building、Annotating FlatBuffers、Intermediate Representation の 4 ページに沿って、オプションを 1 つずつ説明します。スキーマの書き方は[スキーマ言語（`.fbs`）](flatbuffers-schema.md)にあります。導入の最初の手順は[FlatBuffers（バイナリ・ゼロコピー）](flatbuffers.md)にまとめました。

!!! tip "ポイント"
    - **`flatc` の仕事は 4 つ。** スキーマからコードを作る。JSON からバイナリを作る。バイナリから JSON を作る。スキーマをバイナリ（`.bfbs`）にする。
    - **オプションは長い形（`--cpp`）を使う。** 公式は短い形（`-c` など）を非推奨としている。
    - **C++ で生成するときの基本は `--cpp`。** 必要に応じて `--gen-object-api`、`--gen-mutable`、`--scoped-enums`、`--reflect-names` などを足す。
    - **スキーマを直したら `--conform` で確かめる。** フィールドの追加位置が正しいかを機械で検査できる。
    - **生成ヘッダーと `flatbuffers.h` の版は、そろえる。** 生成ヘッダーに `static_assert` がありずれるとビルドが止まる。

## flatc の使い方

`flatc` は次の形で使います。

```text
flatc [ GENERATOR_OPTIONS ] [ -o PATH ] [ -I PATH ]
  FILES...
  [ -- BINARY_FILES... ]
```

- `GENERATOR_OPTIONS`: コードを作る言語と機能の ON / OFF を指定する
- `-o PATH`: 生成したファイルを置くパス。省略するとカレントフォルダー
- `-I PATH`: `include` 文で取り込むファイルを探すパス。省略するとカレントフォルダー
- `FILES...`: 処理するスキーマファイルかデータファイル。並べた順に処理される

`--` の後ろに並べるのはバイナリファイルです（バイナリを JSON にするときに使います）。

<svg class="fig flow" viewBox="0 0 660 260" role="img" aria-label="flatc の入力と出力">
<defs><marker id="fbc1" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">flatc がすること（4 つ）</text>
<rect x="250" y="100" width="120" height="50" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="310" y="125" text-anchor="middle" dominant-baseline="central" style="font-weight:600">flatc</text>
<rect x="14" y="40" width="130" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="79" y="59" text-anchor="middle" dominant-baseline="central" style="font-weight:600">.fbs</text>
<line x1="144" y1="59" x2="248" y2="110" stroke="currentColor" stroke-width="2" marker-end="url(#fbc1)"/>
<rect x="470" y="40" width="176" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="558" y="59" text-anchor="middle" dominant-baseline="central" style="font-weight:600">xxx_generated.h など</text>
<line x1="372" y1="110" x2="468" y2="64" stroke="currentColor" stroke-width="2" marker-end="url(#fbc1)"/>
<text x="420" y="74" text-anchor="middle" style="font-size:12px">--cpp など</text>
<rect x="14" y="110" width="130" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="79" y="129" text-anchor="middle" dominant-baseline="central" style="font-weight:600">.fbs + .json</text>
<line x1="144" y1="129" x2="248" y2="125" stroke="currentColor" stroke-width="2" marker-end="url(#fbc1)"/>
<rect x="470" y="110" width="176" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="558" y="129" text-anchor="middle" dominant-baseline="central" style="font-weight:600">xxx_wire.bin</text>
<line x1="372" y1="125" x2="468" y2="129" stroke="currentColor" stroke-width="2" marker-end="url(#fbc1)"/>
<text x="420" y="112" text-anchor="middle" style="font-size:12px">--binary</text>
<rect x="14" y="180" width="130" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="79" y="199" text-anchor="middle" dominant-baseline="central" style="font-weight:600">.fbs -- .bin</text>
<line x1="144" y1="199" x2="248" y2="140" stroke="currentColor" stroke-width="2" marker-end="url(#fbc1)"/>
<rect x="470" y="180" width="176" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="558" y="199" text-anchor="middle" dominant-baseline="central" style="font-weight:600">xxx.json</text>
<line x1="372" y1="140" x2="468" y2="194" stroke="currentColor" stroke-width="2" marker-end="url(#fbc1)"/>
<text x="428" y="176" text-anchor="middle" style="font-size:12px">--json</text>
</svg>

## 入力ファイル

### スキーマファイル

スキーマファイルを渡すと言語の指定に応じて、その言語のコードが作られます。言語の指定は次のとおりです。

- `--cpp`: C++
- `--java`: Java
- `--kotlin`: Kotlin
- `--csharp`: C#
- `--go`: Go
- `--python`: Python
- `--js`: JavaScript
- `--ts`: TypeScript
- `--php`: PHP
- `--dart`: Dart
- `--lua`: Lua
- `--lobster`: Lobster
- `--rust`: Rust
- `--swift`: Swift
- `--nim`: Nim

`--grpc` を足すと gRPC のスタブコードも作られます（言語によっては使えません）。複数の言語を同時に指定できます。`flatc --cpp --rust monster.fbs` は `monster_generated.h` と `monster_generated.rs` を作ります。

### データファイル

渡したファイルがデータならバイナリか JSON に変換できます。

- `--binary`、`-b`: JSON から FlatBuffer のバイナリを作る
- `--json`、`-j`: バイナリから JSON を作る

どちらも、対応するスキーマファイルを `FILES...` の最初に並べる必要があります。

JSON をバイナリにするには次のようにします。

```sh
flatc --binary myschema.fbs mydata.json
```

`mydata_wire.bin` ができます。スキーマに `root_type` が要ります（ない場合は `--root-type` で指定します）。`file_identifier` を宣言していれば識別子も入ります。

バイナリを JSON にするには次のようにします。

```sh
flatc --json myschema.fbs -- mydata.bin
```

`mydata.json` ができます。`--` の後ろにバイナリを置きます。スキーマに `file_identifier` が無いときは `--raw-binary` が必要です。

## 追加のオプション

公式のオプションを目的ごとに分けて説明します。いくつかは `flatc` を C++ で使うときには関係しません。それも含めて公式のページに書かれているものをすべて載せます。

### 出力先と探し方

- `-o PATH`: 生成するファイルを全部このパスに出す。絶対パスでもカレントからの相対パスでもよい。省略するとカレントフォルダー。パスの末尾にはシステムの区切り文字（`/` か `\`）を付けると公式は書いている
- `-I PATH`: `include` で取り込むファイルをこのパスから探す。複数指定でき指定した順に試す。全部失敗した（または指定がない）ときは、読み込み中のスキーマファイルのパスからの相対で探す
- `-M`: 生成するファイルの make のルールを出力する。ビルドシステムに依存関係を教えるのに使える
- `--file-names-only`: 生成するファイルの名前だけを 1 行に 1 つ `stdout` に出す。実際にはファイルを作らない。CI の検査に便利
- `--filename-suffix SUFFIX`: 生成するファイル名に付ける接尾辞。既定は `_generated`
- `--filename-ext EXTENSION`: 生成するファイル名の拡張子。既定は言語ごとに決まる（C++ なら `h`）。複数の言語を同時に指定するときは使わない
- `--include-prefix PATH`: 生成する `include` 文にこのパスを前に付ける
- `--keep-prefix`: スキーマの `include` 文に書かれた元のプレフィックスを残す
- `--gen-onefile`: C#、Go、Java、Kotlin、Python で出力を 1 つのファイルにまとめる
- `--no-includes`: 取り込んだスキーマへの `include` 文を生成コードに作らない（C++ と Python）。以前の動きに戻したいときに使う
- `--gen-includes`: 非推奨。これが既定の動き。以前の動き（`include` 文を作らない）が必要なら `--no-includes`

### 生成コード（共通の機能）

- `--gen-mutable`: 生成コードにバッファの中身をその場で書き換えるための非 const のアクセサー（`mutate_hp` など）を足す
- `--gen-object-api`: Object API を足す。バッファを C++ のオブジェクトへ展開して、また書き戻せる。基本の API よりオブジェクトの作成や変更が楽になるが、オブジェクトのメモリ確保のぶん効率が下がる。公式は「ほかの方法で足りないときだけ使うのをおすすめする」と書いている（[Object API とリフレクション](flatbuffers-object-api.md)）
- `--gen-compare`: Object API の型に `operator==` を作る
- `--gen-all`: 現在のスキーマだけでなく、取り込んだスキーマも含めて全部のコードを作る。1 つのファイルに出力する言語（C++ と JS が既定）では、全部が 1 つのファイルに入る
- `--gen-name-strings`: C++ で型の名前を返す関数を作る
- `--root-type T`: 既定の `root_type` を選ぶか上書きする
- `--require-explicit-ids`: スキーマを読むとき明示的な `id`（`id: x`）を必須にする
- `--reflect-types`: 最小限の型のリフレクション（Mini Reflection）を、生成コードに足す
- `--reflect-names`: 型とフィールド名・列挙名のリフレクションを足す
- `--no-warnings`: 警告を全部出さない

`--gen-object-api`、`--gen-mutable`、`--reflect-names` は[C++ ガイド](flatbuffers-cpp.md)と [Object API とリフレクション](flatbuffers-object-api.md)で使います。

### C++ の生成コード

- `--no-prefix`: C++ で列挙の値の前に列挙型の名前を付けない（`Color_Red` ではなく `Red`）
- `--scoped-enums`: C++11 のスコープつきの強い型の列挙（`enum class`）を作る。`--no-prefix` も意味する
- `--no-emit-min-max-enum-values`: スコープつきの列挙とプレフィックスつきの列挙から、MIN と MAX の値を作らない
- `--cpp-include`: 生成するファイルに `#include` を足す
- `--cpp-std CPP_STD`: 選んだ C++ の標準の機能を使うコードを作る。`c++0x`（古いコンパイラー向け。VS2010 など）、`c++11`（既定）、`c++17`（実験的）から選ぶ
- `--gen-nullable`: C++ のポインターに Clang の `_Nullable` を付ける（Java では `@Nullable`）
- `--cpp-ptr-type T`: Object API が使うポインターの型を決める。既定は `std::unique_ptr`
- `--cpp-str-type T`: Object API が使う文字列の型を決める。既定は `std::string`。型は `T::c_str()`、`T::length()`、`T::empty()` を持つ必要がある。また、`std::string` から作れる必要がある（動きを変えるのが `--cpp-str-flex-ctor`）
- `--cpp-str-flex-ctor`: 独自の文字列型を `std::string` からではなく、ポインターと長さ（`char*` と長さ）から作る。ゼロコピーで作れる場合もあり効率が良い
- `--no-cpp-direct-copy`: Object API で、直接コピーのメソッドを作らない
- `--object-prefix`: C++ の Object API のクラスの接頭辞を変える
- `--object-suffix`: C++ の Object API のクラスの接尾辞を変える（既定の `T` の部分）

### JSON の読み書き

- `--strict-json`: 厳密な JSON を読み書きする。フィールド名を引用符で囲みテーブルやベクターの末尾にコンマを付けない。既定は引用符は不要で末尾のコンマも許す
- `--allow-non-utf8`: UTF-8 でない入力を通して、JSON に非標準の `\x` エスケープで出力する。既定は UTF-8 でない入力をパースエラーにする
- `--natural-utf8`: UTF-8 の文字を読める文字列で出力する。既定は `\uXXXX` のエスケープにする
- `--defaults-json`: JSON を書くときにデフォルト値と同じ値のフィールドも出力する
- `--force-defaults`: JSON からバイナリを作るときにデフォルト値を出力する
- `--json-nested-bytes`: `nested_flatbuffer` のフィールドを JSON では、バイトのベクターとして読めるようにする。後から Verifier で確かめないと安全ではない

### バイナリの読み込み

- `--raw-binary`: `file_identifier` のないバイナリも読む。スキーマが一致しないと `flatc` がクラッシュする場合がある
- `--size-prefixed`: 入力のバイナリがサイズ付きのバッファ（`FinishSizePrefixed` で作ったもの）として読む
- `--flexbuffers`: 「binary」「json」のオプションと一緒に使いスキーマなしの FlexBuffers で、データを作る（[FlexBuffers](flexbuffers.md)）
- `--force-empty`: Object API の表現から書くとき文字列とベクターを `null` ではなく空にする
- `--force-empty-vectors`: Object API の表現から書くときベクターだけを `null` ではなく空にする

### スキーマの変換・検査

- `--schema`: JSON のかわりにスキーマをシリアライズする（`-b` と一緒に使う）。`reflection/reflection.fbs` に対応するバイナリのスキーマ（`.bfbs`）が出る。実行時のリフレクションの基礎になる
- `--bfbs-comments`: バイナリのスキーマにドキュメントコメントを足す
- `--conform FILE`: ここで指定したスキーマの進化（互換性のある変更）になっているかを検査する。違反ならエラーを出す。スキーマを変えたときの検査に使う（次の節）
- `--conform-includes PATH`: `--conform` で指定したスキーマの `include` の探すパス
- `--proto`: 入力が `.proto`（Protocol Buffers）ファイルだと見て、対応する `.fbs` を出力する。対応するのは `package`、`message`、`enum`、入れ子の宣言、`import`（`-I` でパス指定）、`extend`、`oneof`、`group`。`option`、`service`、`extensions` などはエラーにせず読み飛ばす
- `--oneof-union`: `.proto` の `oneof` を共用体に変換する

### 他の言語向けのオプション

C++ 以外のオプションも公式のページにあります。このサイトでは C++ のゲーム開発が中心なので、効果を確かめていません。名前と公式の説明だけを書きます。

- `--go-namespace`: Go で名前空間を上書きして出力する
- `--go-import`: Go で flatbuffers のインポートを上書きする。既定は `github.com/google/flatbuffers/go`
- `--gen-generated`: Java に `@Generated` の注釈を付ける
- `--gen-jvmstatic`: Kotlin のコンパニオンオブジェクトのメソッドに `@JvmStatic` を付けて、Java からの呼び出しを楽にする
- `--cs-global-alias`: C# のクラスと構造体の前に `global::` を付ける
- `--python-no-type-prefix-suffix`: 型名の接頭辞・接尾辞が付いた Python の関数を作らない
- `--python-typing`: Python の型注釈を作る
- `--python-decode-obj-api-strings`: Python でバイト列を UTF-8 として自動でデコードする

### gRPC のオプション

- `--grpc`: 指定した言語に gRPC のインターフェースを作る
- `--grpc-filename-suffix`: （C++）gRPC のファイル名の接尾辞。`--grpc-filename-suffix=.fbs` なら `{name}.fbs.h` と `{name}.fbs.cc` ができる
- `--grpc-additional-header`: （C++）生成するファイルに追加のヘッダーを `include` する
- `--grpc-search-path`: （C++）gRPC のランタイムのパスの接頭辞。`some/path` を指定すると `#include "some/path/grpcpp/impl/codegen/async_stream.h"` のような `include` が作られる
- `--grpc-use-system-headers`: （C++）`#include "header.h"` のかわりに `#include <header>` を作る。`--no-grpc-use-system-headers` で打ち消せる
- `--grpc-python-typed-handlers`: （Python）バイト列のかわりに生成した Python のクラスを使う、型つきのハンドラーを作る

### 短い形について

公式は「生成の言語を指定する短い形のオプションは非推奨です。できるだけ長い形を使ってください」と書いています。`-c` のかわりに `--cpp`、`-b` のかわりに `--binary`、と書きます。この解説は長い形に統一しました。

## スキーマの進化を検査する（--conform）

スキーマを変えたとき変更が正しい進化になっているかを `--conform` で確かめられます。

```sh
flatc --conform schema_v1.fbs schema_v2.fbs
```

`--conform` に渡すのは元になるスキーマです。その後ろの入力スキーマが元のスキーマから、正しく進化していなければなりません。正しければ終了コード 0 を返し、そうでなければ 0 でない値と進化していない理由のエラーを返します。たとえば、フィールドを途中に挿入したスキーマを渡すとエラーになります。ビルドの CI に入れておくと互換性を壊すスキーマの変更をその場で止められます。進化の規則は[スキーマの進化とバイナリ形式](flatbuffers-evolution.md)で説明します。

## バイナリを 1 バイトずつ見る（--annotate）

スキーマとそのスキーマで作ったバイナリを渡すとバイナリを 1 バイトずつ、スキーマの意味の注釈つきで見られます。形式の勉強にも壊れたデータの調査にも使えます。

```sh
flatc --annotate SCHEMA -- BINARY_FILES...
```

スキーマはテキスト（`.fbs`）でもバイナリ（`.bfbs`）でも構いません。入力のバイナリごとに注釈つきの `.afb`（Annotated FlatBuffer）ファイルが作られます。公式のサンプルは `tests/annotated_binary` にあります。

```sh
cd tests/annotated_binary
../../flatc --annotate annotated_binary.fbs -- annotated_binary.bin
```

この例ではカレントフォルダーに `annotated_binary.afb` ができます。`annotated_binary.bin` は `annotated_binary.json` を `flatc -b annotated_binary.fbs annotated_binary.json` で変換して作ったものです。

### .afb の読み方

`.afb` はテキストの表です。バイナリの先頭（オフセット 0）から、固定の列で並びます。列は次の 5 つです。

1. バイナリの先頭からの位置（16 進数）。`+0x003c` のように `+` が付く。ほかの数字と区別して検索しやすくするため
2. 生のバイト列（16 進数）。バッファの内部のリトルエンディアンのまま。普通のバイナリビューアーで見えるものと同じ
3. データの型。スキーマの型か内部の型。内部の型は `VOffset16`（vtable のオフセット。テーブルの位置からの相対）、`UOffset32`（符号なしのオフセット。現在の位置からの相対）、`SOffset32`（符号つきのオフセット。現在の位置からの相対）
4. データの値。人が読みやすいビッグエンディアンの形（`0x0013`）と括弧の中の 10 進数（`19`）。文字列なら文字列そのものが出る
5. データへの注記。内部の仕組みの意味かスキーマの意味

バイナリは「セクション」と「リージョン」に分かれます。セクションは論理的にまとまった、連続するリージョンの集まりです。たとえば、テーブル 1 つ分や vtable 1 つ分です。セクションにはスキーマのテーブル名が付くことがあります。

```text
vtable (AnnotatedBinary.Bar):
  +0x00A0 | 08 00      | uint16_t   | 0x0008 (8)   | size of this vtable
  +0x00A2 | 13 00      | uint16_t   | 0x0013 (19)  | size of referring table
  +0x00A4 | 08 00      | VOffset16  | 0x0008 (8)   | offset to field `a` (id: 0)
  +0x00A6 | 04 00      | VOffset16  | 0x0004 (4)   | offset to field `b` (id: 1)
```

これは `AnnotatedBinary.Bar` テーブルの vtable のセクションです。1 行が 1 つのリージョンです。リージョンはスカラーやスカラーの配列のような 1 つの値になる連続したバイトの範囲です。大きいリージョンは複数の行に分かれることがあります。この注釈はあくまで説明のためです。バッファ自体にこの区切りの情報はありません。

型が絶対的なオフセット（`SOffset32` と `UOffset32`）のときは、4 列目に `Loc: +0x025A` のような値も出ます。このオフセットが指すファイルの先頭からの絶対位置です。生の値（4 列目）からこの位置を計算する方法は、文脈によります。

## バイナリのスキーマ（.bfbs）

`flatc` は `.fbs` を読んでエラーを検査し、結果を中間表現（IR）に入れて、`.bfbs` として出力します。IR は `reflection/reflection.fbs` というスキーマで決まっている、FlatBuffer そのものです。実行時に読み込めばリフレクション（[Object API とリフレクション](flatbuffers-object-api.md)）に使えます。

```sh
flatc -b --schema ${your_fbs_files}
```

`.bfbs`（binary flatbuffer schema）ができます。知っておく点があります。

- テーブルと構造体は `Object` として保存される
- 共用体と列挙は `Enum` として保存される
- 新しい後方互換でないスキーマの機能の有無は、`Schema` の `advanced_features` に記録される。コード生成ツールはこの欄を確認する責任がある。知らない機能があるスキーマにはエラーを出さなければならない
- ファイル名は `//` で表すプロジェクトのルートからの相対パスで入る。`--bfbs-filenames=$PROJECT_ROOT` で指定できる。指定しなければ最初のスキーマファイルのあるフォルダーが、ルートと見なされる

既定では一部の情報は含まれません。コード生成ツールが必要とするものに、`--bfbs-filenames` と `--bfbs-comments` があります。コメントは生成コードにドキュメントを付けるのに使えます。公式のページには「`.bfbs` を FlexBuffers や JSON で出力するオプション」と「`flatc` のプラグインを作るチュートリアル」が、TODO として残っています。このページではそれらは解説していません。

## ビルド

### CMake でビルドする

公式のビルドの基本は CMake です。どの環境でも同じ方法でプロジェクトファイルを作れます。

Unix では Make 用のプロジェクトを作って、ビルドします。

```sh
cmake -G "Unix Makefiles" -DCMAKE_BUILD_TYPE=Release
make -j
```

`clang` を使いたいときは環境変数で指定します（`CC=/usr/bin/clang CXX=/usr/bin/clang++ cmake -G "Unix Makefiles"`）。

Windows ではジェネレーターに Visual Studio を選んで、MSBuild でビルドします。

```sh
cmake -G "Visual Studio 17 2022" -DCMAKE_BUILD_TYPE=Release
msbuild.exe FlatBuffers.sln
```

macOS では Xcode のプロジェクトを作ります（`cmake -G "Xcode" ...`、ビルドは `xcodebuild -toolchain clang -configuration Release`）。

!!! note "厳格モード"
    既定では CMake は厳しい警告（`-Werror` や `/WX`）なしでビルドします。公式の CI は厳格モードでのビルドを要求するので、コードを提案するときは `-DFLATBUFFERS_STRICT_MODE=ON` で確かめておく必要があります。自分のプロジェクトで使うだけなら通常は要りません。

### 自分のプロジェクトで使う

C++ では通常、コンパイルするランタイムはありません。コードは `include/flatbuffers/flatbuffers.h` の 1 つのヘッダー（とそれが読み込む仲間のヘッダー）に入っています。`include` フォルダーをインクルードパスに加えるだけです。

実行時にスキーマを読み込んだりテキストをバイナリにしたりしたいときは、`include/flatbuffers` のほかのヘッダーも使います。さらに、`src/idl_parser.cpp` をコンパイルしてリンクする必要があります。バイナリからテキストへの変換（`GenText`）もしたいなら `src/idl_gen_text.cpp` も要ります。

### CMake のプロジェクトに取り込む

自分のプロジェクトが CMake を使っているなら FlatBuffers のソースを、ビルドに直接取り込む方法がより頑丈で柔軟です。コンパイラーとリンカーの設定が、自分のプロジェクトとそろうので、Debug と Release の混在のような問題を避けられます。特に Windows で便利です。

```cmake
# FlatBuffers を、ビルドに直接取り込む。flatbuffers のターゲットができる
add_subdirectory(${FLATBUFFERS_SRC_DIR}
                 ${CMAKE_CURRENT_BINARY_DIR}/flatbuffers-build
                 EXCLUDE_FROM_ALL)

# 自分のターゲットにリンクする（CMake 2.8.11 より新しければ、インクルードパスも自動で付く）
target_link_libraries(own_project_target PRIVATE flatbuffers)
```

プロジェクトをビルドすると `flatbuffers` ライブラリもビルドされて、ターゲットにリンクされます。

### 再帰の深さの上限を変える

スキーマや JSON を読むパーサーは、再帰で動きます。スタックオーバーフローを防ぐために再帰の深さに上限があります（既定は 64）。入れ子の宣言（スキーマ）や入れ子の JSON のオブジェクトが、この深さを超えるとエラーです。上限は `FLATBUFFERS_MAX_PARSING_DEPTH` で変えられます。テストや組み込みの用途で役に立ちます。CMake では `add_subdirectory` の前に次の行を書きます。

```cmake
set(FLATBUFFERS_MAX_PARSING_DEPTH 16)
```

### Bazel

Bazel を使うなら環境の管理に Bazelisk を使います。Swift の対応には Clang と Swift SDK が要ります。公式の例をそのまま載せます。

```sh
curl -sL --fail https://github.com/bazelbuild/bazelisk/releases/download/v1.25.0/bazelisk-linux-amd64 -o bazelisk && chmod +x bazelisk
sudo apt install -y clang
SWIFT_VERSION="6.0.3"
curl -L https://download.swift.org/swift-${SWIFT_VERSION}-release/debian12/swift-${SWIFT_VERSION}-RELEASE/swift-${SWIFT_VERSION}-RELEASE-debian12.tar.gz | tar xz
CC=clang PATH=$PATH:$(pwd)/swift-${SWIFT_VERSION}-RELEASE-debian12/usr/bin bazel build //...
CC=clang PATH=$PATH:$(pwd)/swift-${SWIFT_VERSION}-RELEASE-debian12/usr/bin bazel test //...
```

どのバージョンを使うか迷ったら、公式の CI の設定（`.bazelci/presubmit.yml`）を見ます。

### Conan と vcpkg

Conan では次のコマンドで取り込めます。

```sh
conan install --requires="flatbuffers/[*]" --build=missing
```

Conan Center の flatbuffers パッケージは、ConanCenterIndex のコミュニティーが管理しています。古いまたは動かないときは Conan Center Index のリポジトリーに、issue か pull request を出します。

vcpkg では次のようにします。

```sh
git clone https://github.com/Microsoft/vcpkg.git
cd vcpkg
./bootstrap-vcpkg.sh
./vcpkg integrate install
./vcpkg install flatbuffers
```

vcpkg のポートは Microsoft のメンバーとコミュニティーが更新しています。Windows の Visual Studio での使い方は、[FlatBuffers（バイナリ・ゼロコピー）](flatbuffers.md)に書きました。

### Android

`flatbuffers/android` フォルダーにテスト用の実行ファイルをビルドするのに必要なものがそろっています（`build_apk.sh` を使うか、`ndk_build` と `adb` を使う）。実行するとテストの成否がログに出ます。`flatbuffers/samples` の中のサンプルを `android_sample.sh` で動かすこともできます。`samples/android` で `build_apk.sh` か `ndk_build` と `adb` で、サンプルをビルドする方法もあります。

### ビルド済みバイナリのダウンロードと検証

GitHub のリリースページにビルド済みのバイナリがあります。公式は OpenSSF の `slsa-framework/slsa-github-generator` で、SLSA3 の署名を作っています。検証は次の手順です。

1. `slsa-verifier` をインストールする（`slsa-framework/slsa-verifier` の手順）
2. リリースから `attestation.intoto.jsonl` をダウンロードする
3. 次のコマンドを実行する

```sh
slsa-verifier -artifact-path <downloaded.zip> -provenance attestation.intoto.jsonl -source github.com/google/flatbuffers -tag <version>
```

`PASSED: Verified SLSA provenance` と出れば検証が成功しています。

## ゲームでの使いどころ

**ビルド時の変換。** データを JSON で作って、ビルドの手順で `flatc --binary` にかけできた `_wire.bin` だけをゲームに入れます。実行時の JSON パーサーが不要になって、読み込みが速くなります。バイナリの名前を変えるにはスキーマの `file_extension` が使えます。

**スキーマの検査を CI に入れる。** プルリクエストごとに `flatc --conform` で、現在のスキーマが最後のリリースのスキーマから、正しく進化しているかを検査します。

**壊れたバイナリの調査。** `--annotate` でどのバイトの意味が、どこで食い違っているかを見ます。`Verifier` が失敗した理由を探すのに使えます。

## よくあるミス

??? failure "生成ヘッダーと `flatbuffers.h` の版が違う"
    生成ヘッダーには作った `flatc` の版を確かめる `static_assert` が入っています。ヘッダーを作り直さずにライブラリだけを更新すると、"Non-compatible flatbuffers version included" でビルドが止まります。`flatc` とライブラリは同じ版を使いヘッダーを作り直します。

??? failure "`--json` で、バイナリが読めない"
    `file_identifier` が無いスキーマのバイナリは、`--raw-binary` が必要です。ただし、スキーマが合っていないバイナリに使うと `flatc` がクラッシュすることがあります。

??? failure "`-b` の `_wire.bin` を探して見つからない"
    `--binary` の出力は元の JSON のファイル名に `_wire` が付きます。`mydata.json` なら `mydata_wire.bin` です。

??? failure "取り込んだスキーマの型が、生成コードに無い"
    `flatc` は既定では渡したファイルの定義だけを出力します。取り込んだスキーマも別に `flatc` にかけるか `--gen-all` で一緒に出力します。

??? failure "短い形のオプションを使い続ける"
    公式のページが短い形を非推奨としています。長い形に統一します。

## これだけ覚える

!!! abstract "まとめ"
    - [x] `flatc --cpp schema.fbs` でヘッダーを作る。長い形のオプションを使う
    - [x] JSON を `--binary`、バイナリを `--json`（`--` の後ろに置く）で変換できる
    - [x] `--gen-object-api`、`--gen-mutable`、`--scoped-enums`、`--reflect-names` はよく使う C++ のオプション
    - [x] `--conform` でスキーマの進化を検査する
    - [x] `--annotate` でバイナリを 1 バイトずつ見る
    - [x] `--schema -b` で実行時のリフレクション用の `.bfbs` を作る
    - [x] 生成ヘッダーと `flatbuffers.h` の版は、そろえる

## 参考資料

読んだ範囲は公式ドキュメントのソース（`docs/source`）にある、`flatc.md`（Compiler）、`building.md`、`annotation.md`、`intermediate_representation.md` の全体です。ビルド済みのバイナリの検証は手順を書き写しただけで、実際に動かしていません。`flatc` のオプションは実際に動かして確かめていません。公式の記述のまま載せています。短いオプション（`-c` など）の一覧と `flatc` の `--help` の出力は、読んでいません。コードとコマンドはすべて動かしていません。

- Google, "Compiler (flatc)", <https://flatbuffers.dev/flatc/>
- Google, "Building", <https://flatbuffers.dev/building/>
- Google, "Annotating FlatBuffers", <https://flatbuffers.dev/annotation/>
- Google, "Intermediate Representation", <https://flatbuffers.dev/intermediate_representation/>

## 関連ページ

- [FlatBuffers（バイナリ・ゼロコピー）](flatbuffers.md)
- [スキーマ言語（`.fbs`）](flatbuffers-schema.md)
- [C++ ガイド](flatbuffers-cpp.md)
- [Object API とリフレクション](flatbuffers-object-api.md)
- [スキーマの進化とバイナリ形式](flatbuffers-evolution.md)
- [FlexBuffers](flexbuffers.md)
