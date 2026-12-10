---
title: FlatBuffers スキーマ言語（.fbs）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# FlatBuffers スキーマ言語（.fbs）

<div class="page-badges" markdown>
<span class="ver ver-11">C++11〜</span>
`*.fbs` を `flatc` に渡す
</div>

FlatBuffers ではデータの形をスキーマファイル（`.fbs`）で決めます。JSON のように「書いてみたら形が決まる」のではなく、先に型を宣言します。この手間のかわりに `flatc` が型安全な読み書きのコードを作ってくれて、データの互換性も機械で検査できます。ゲームではステージの設定、キャラクターのパラメーター、セーブデータなどの「形」をこのスキーマに書くことになります。

スキーマの書き方は C 系の言語に慣れた人なら読めます。このページは公式ドキュメントの Schema と Grammar のページを軸に、C++ のガイドに書かれた属性もあわせて、スキーマで書けることを 1 つずつ説明します。

!!! tip "ポイント"
    - **テーブルは進化できて、構造体は進化できない。** 迷ったらテーブルにする。構造体は座標や色のような「ずっと変わらない小さな塊」だけにする。
    - **デフォルト値と同じ値はバッファに書かれない。** デフォルト値を後から変えると、古いデータの意味が変わる。
    - **共用体は 2 つのフィールドになる。** 型の欄（`xxx_type`）と値の欄がある。共用体はルートにできない。
    - **スキーマの識別子はどの言語でも使えるように決まった命名にする。** 型は UpperCamelCase、フィールドは snake_case。
    - **`id` 属性は全フィールドに付けるか 1 つも付けないか。** 付けるとフィールドの順番を入れ替えられる。

!!! info "このページを読む前に"
    [FlatBuffers（バイナリ・ゼロコピー）](flatbuffers.md)の「スキーマを書く」までを先に読んでください。生成コードの使い方は[C++ ガイド](flatbuffers-cpp.md)で説明します。

## スキーマの全体像

公式ドキュメントのサンプルです。この 1 つのファイルにスキーマの要素がひと通り入っています。

```c title="monster.fbs"
// example IDL file

namespace MyGame;                  // 名前空間（C++ の namespace、Java の package）

attribute "priority";              // 独自の属性の宣言

enum Color : byte { Red = 1, Green, Blue }   // 8 ビットの列挙

union Any { Monster, Weapon, Pickup }        // 共用体

struct Vec3 {                      // 構造体（固定サイズ・変更不可）
  x:float;
  y:float;
  z:float;
}

table Monster {                    // テーブル（フィールドを足せる）
  pos:Vec3;
  mana:short = 150;                // デフォルト値つき
  hp:short = 100;
  name:string;
  friendly:bool = false (deprecated, priority: 1);   // 属性は括弧で付ける
  inventory:[ubyte];               // ベクター
  color:Color = Blue;              // 列挙のデフォルト値
  test:Any;                        // 共用体のフィールド
}

table Weapon {}
table Pickup {}

root_type Monster;                 // ルートのテーブル
```

宣言は次の種類です。`namespace`（名前空間）、`include`（他のスキーマ）、`attribute`（独自の属性）、`table`、`struct`、`enum`、`union`、`root_type`、`file_identifier`、`file_extension`、`rpc_service`。これらを順に説明します。

## テーブル

テーブルは FlatBuffers でオブジェクトを表す一番の方法です。名前とフィールドの並びでできています。

```c
table Monster {
  pos:Vec3;
  mana:short = 150;
  hp:short = 100;
  name:string;
  friendly:bool = false (deprecated, priority: 1);
  inventory:[ubyte];
  color:Color = Blue;
  test:Any;
}
```

フィールドを後ろに足したり廃止したりしても、互換性を保てます。フィールドを足すときの規則は[スキーマの進化とバイナリ形式](flatbuffers-evolution.md)にまとめています。

### フィールドの書き方

フィールドは名前、`:`、型、省略できるデフォルト値、省略できる属性、`;` の順です。文法では次の 1 行です。

```text
field_decl = ident `:` type [ `=` scalar ] metadata `;`
```

フィールドはバッファの中に書かれていなくても構いません。作るときに省略すればデータは増えません。フィールドをたくさん足しても、使われていない分はデータを膨らませません。これが互換性を支える仕組みでもあります。

テーブルのフィールドが「書かれていなかった」ときの扱いは、3 通りから選びます。同時に選べるのは 1 つだけです。

<svg class="fig flow" viewBox="0 0 640 200" role="img" aria-label="フィールドが書かれていないときの 3 通りの扱い">
<defs><marker id="fbs1" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">フィールドが書かれていないときの扱い</text>
<rect x="14" y="80" width="130" height="44" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="79" y="102" text-anchor="middle" dominant-baseline="central" style="font-weight:600">書かれていない</text>
<line x1="144" y1="94" x2="258" y2="52" stroke="currentColor" stroke-width="2" marker-end="url(#fbs1)"/>
<line x1="144" y1="102" x2="258" y2="102" stroke="currentColor" stroke-width="2" marker-end="url(#fbs1)"/>
<line x1="144" y1="110" x2="258" y2="152" stroke="currentColor" stroke-width="2" marker-end="url(#fbs1)"/>
<rect x="260" y="30" width="150" height="44" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="335" y="52" text-anchor="middle" dominant-baseline="central" style="font-weight:600">デフォルト（普通）</text>
<rect x="260" y="80" width="150" height="44" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="335" y="102" text-anchor="middle" dominant-baseline="central" style="font-weight:600">オプション (= null)</text>
<rect x="260" y="130" width="150" height="44" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="335" y="152" text-anchor="middle" dominant-baseline="central" style="font-weight:600">必須 (required)</text>
<text x="426" y="56" style="font-size:12px">デフォルト値を返す（なければ 0 か null）</text>
<text x="426" y="106" style="font-size:12px">null（std::optional が空）</text>
<text x="426" y="156" style="font-size:12px">書き込みは assert、Verifier は不正</text>
</svg>

#### 1. デフォルト（普通の扱い）

デフォルト値を決めていればその値を返します。決めていなければスカラー型は `0`、それ以外の型は `null` です。

```c
mana:short = 150;
hp:short;
inventory:[ubyte];
```

ここでは、`mana` は 150、`hp` は 0、`inventory` は `null` になります。明示的なデフォルト値を書けるのは、スカラー型だけです。文字列・ベクター・テーブルは書かれていなければ `null` です。

この扱いはフィールドの標準の動きです。注意点が 1 つあります。**デフォルト値と同じ値はバッファに書かれません。** 値が 150 の `mana` を書き込んでもバッファは変わりません。読むときに「フィールドが無いので 150」と返しているからです。

!!! danger "デフォルト値を変えない"
    デフォルト値と同じ値はバッファに保存されません。旧バージョンのコードが「150 だから書かなかった」と作ったデータを新バージョンのコード（デフォルト値を 100 に変えたもの）で読むと、100 に化けます。ここでオプションのスカラーをデフォルト値つきのスカラーに変えるのは、まだましです。「書かれていない」という状態が、以前のデフォルト値の意味と重ならないからです。全部のコードを同時に作り直せる場合など変えてよいときもあります。

#### 2. オプション

オプションのスカラーは `null` になります。スキーマではデフォルト値を `null` にします。

```c
hp:short = null;
```

C++ ではアクセサーが `std::optional<int16_t>` を返します。書き込む側が明示的に値を設定しない限り `null` のままです。書き込んだ値が 0 でも `null` の外にある値なので、必ず書き込まれます。

公式は「すべての言語がオプションのスカラーに対応しているわけではない」と書いています（対応表の C++ は Yes です）。

#### 3. 必須（`required`）

`required` 属性を付けたフィールドは書かれていないとエラーになります。`Verifier` は必須のフィールドが欠けたバッファを不正なバッファとして扱います。

```c
name:string (required);   // 書かれていないと、書き込み側が assert で止まり、Verifier も拒否する
```

`required` はスカラー以外のフィールド（文字列・ベクター・テーブル・共用体）に付ける属性です。公式のドキュメントには `hp:short (required)` という例も載っていますが、同じページの属性の説明が「非スカラーのフィールド」と書いているので、このページでは説明の方に従いました。デフォルト値を同時に書くことはできずコンパイルエラーになります。

## 構造体

構造体はテーブルに似ていますが、全部のフィールドが必須です。デフォルト値は書けません。フィールドの追加も廃止もできません。

```c
struct Vec3 {
  x:float;
  y:float;
  z:float;
}
```

構造体に入れられるのはスカラーと別の構造体だけです。文字列やベクターは入れられません。「間違いなく変わらない」単純なデータに使います。テーブルより小さくアクセスも速いです。常に親の中に直接置かれて vtable も持たないからです。

後から変更できないので座標、色（RGBA）、範囲のような塊に限ります。パラメーターが増えそうなデータをうっかり構造体にすると、後で形式を作り直すことになります。

### 配列

構造体の中には固定長の配列を書けます。要素数が決まった並びを書く短縮形で、バイナリは同じです。

```c
// 通常の書き方
struct Vec3 {
  x:float;
  y:float;
  z:float;
}

// 配列を使った書き方（バイナリは同じ）
struct Vec3 {
  v:[float:3];
}
```

配列は構造体の中でしか使えません（公式の記述）。

## 型

使える組み込みの型は次のとおりです。

### スカラー

固定サイズの標準的な型がそろっています。可変長の整数（varint）はありません。

| サイズ | 符号あり | 符号なし | 浮動小数 |
| --- | --- | --- | --- |
| 8 ビット | `byte`、`bool` | `ubyte`（`uint8`） | |
| 16 ビット | `short`（`int16`） | `ushort`（`uint16`） | |
| 32 ビット | `int`（`int32`） | `uint`（`uint32`） | `float`（`float32`） |
| 64 ビット | `long`（`int64`） | `ulong`（`uint64`） | `double`（`float64`） |

括弧の中は別名です。`uint8` と `ubyte`、`int32` と `int` は生成されるコードに違いがありません。文法には `int8` もあります。

フィールドの型は使う範囲で一番小さいものを選びます。「とりあえず `int`」にすると構造体のベクターのような大量のデータで、サイズが大きく変わります。

### ベクター

ほかの型の並びは `[型]` と書きます。

```c
inventory:[ubyte];
```

ベクターの入れ子（`[[int]]`）は使えません。内側のベクターをテーブルで包みます。

```c
table nest {
  a:[ubyte];
}

table monster {
  a:[nest];
}
```

### 文字列

`string` は長さが先頭に付いたゼロ終端の文字列です。入れられるのは UTF-8 か 7 ビットの ASCII だけです。ほかの文字コードや一般のバイナリは `[byte]` か `[ubyte]` のベクターにします。

```c
name:string;
```

文字列は必ずテーブルの外に置かれて、オフセットで参照されます。同じ文字列を共有したいときは書き込みの `CreateSharedString`（[C++ ガイド](flatbuffers-cpp.md)）を使います。

## 列挙

列挙は名前つきの定数の並びです。値を省くと前の値に 1 を足したものになります。最初の既定値は 0 です。型を `:` の後ろに書きます（下の例では `byte`）。この型が列挙を使うフィールドの型になります。

```c
enum Color : byte { Red = 1, Green, Blue }   // Red=1, Green=2, Blue=3
```

使える型は整数だけです。`byte`、`ubyte`、`short`、`ushort`、`int`、`uint`、`long`、`ulong` です。

列挙には廃止（`deprecated`）の仕組みがありません。**値は足すだけにします。消しません。** そのため読む側のコードは知らない値が来る場合を自分で処理します（前のバージョンのコードが、新しい値のデータを読むからです）。

### ビットフラグ

符号なし整数の列挙に `bit_flags` 属性を付けると、値がビット位置になります。

```c
enum Capability : ubyte (bit_flags) { Walk, Swim, Fly }   // 1, 2, 4
```

スキーマに書いた数 N は `1 << N` になります。値を書かなければ 1、2、4、8、…の並びになります（公式の記述）。JSON で複数を選ぶときは空白で区切った文字列（`"Walk Fly"`）にします。

## 共用体

共用体は列挙に似ていますが定数ではなくテーブルの名前を並べます。共用体のフィールドを宣言すると、そのフィールドと型を表す `_type` の接尾辞の付いたフィールドが、組で作られます。読むときは型の欄を見てどのテーブルかを知ります。

```c
union Any { Monster, Weapon, Pickup }

table Monster {
  test:Any;      // test_type（型）と test（値）の 2 つのフィールドになる
}
```

<svg class="fig flow" viewBox="0 0 640 170" role="img" aria-label="共用体のフィールドは、型の欄と値の欄の 2 つになる">
<defs><marker id="fbs2" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">共用体 test:Any は、2 つのフィールドになる</text>
<rect x="14" y="56" width="180" height="70" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="104" y="78" text-anchor="middle" style="font-weight:600">Monster テーブル</text>
<text x="104" y="98" text-anchor="middle" style="font-size:12px">test_type: Any_Weapon（1 バイト）</text>
<text x="104" y="116" text-anchor="middle" style="font-size:12px">test: オフセット</text>
<line x1="194" y1="112" x2="330" y2="112" stroke="currentColor" stroke-width="2" marker-end="url(#fbs2)"/>
<rect x="332" y="86" width="150" height="50" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="407" y="106" text-anchor="middle" style="font-weight:600">Weapon テーブル</text>
<text x="407" y="124" text-anchor="middle" style="font-size:12px">型の欄で、どの型か分かる</text>
<text x="506" y="108" style="font-size:12px">NONE = 0 は</text>
<text x="506" y="126" style="font-size:12px">「入っていない」</text>
</svg>

別名を付けることもできます。同じテーブルを名前を変えて別の意味で使えます。

```c
table PointPosition { x:uint; y:uint; }
table MarkerPosition {}
union Position {
  Start:MarkerPosition,
  Point:PointPosition,
  Finish:MarkerPosition
}
```

共用体には特別な `NONE` があり値が入っていないことを表します（0 としてエンコードされます）。`NONE` を別名には使えません。

共用体は複数の種類のメッセージを 1 つの FlatBuffer で送る良い方法です。実体は 2 つのフィールドなので、必ずテーブルの中に置きます。共用体だけをルートにはできません。

ファイルのようにもっと自由にバッファの種類を見分けたいときは、後述のファイル識別（`file_identifier`）を使います。

C++ には実験的な機能があります。共用体のベクター（`[Any]`）とテーブル以外の型（構造体、文字列）を共用体に入れる機能です。スカラーは直接入れられませんが、構造体で包めばサイズを増やさずに入れられます。ほかの言語には移植されていないので、この機能を使うとそのバッファをほかの言語で読めません（`flatc` は、そのスキーマのコード生成を拒否します）。

共用体のメンバーに明示的な値（`A = 1`）を付けられます。この使い方はスキーマの進化のところで説明します。

## 名前空間

`namespace` は生成するヘッダーの C++ の名前空間と Java のパッケージになります。`.` で入れ子にできます。

```c
namespace MyGame.Sample;
```

## インクルード

別のスキーマファイルを取り込めます。

```c
include "mydefinitions.fbs";
```

取り込んだファイルの型名を使えるようになります。同じファイルを複数回インクルードしても、`include` が 1 度しか読まないようにします。

`flatc` でコードを作るときは現在のファイルの定義しか生成されません。取り込んだファイルの定義は別に生成します。まとめて 1 つのヘッダーに出力するには、`--gen-all` を使います（[`flatc` と生成コード](flatbuffers-flatc.md)）。探すパスは `-I` で指定します。

## ルートの型

`root_type` はバッファの入口になるテーブルを宣言します。バイナリの読み書きだけなら `Finish` と `GetMonster` で決まるので必須ではありませんが、JSON を読み込むときには欠かせません。JSON にはオブジェクトの型の情報が無いからです。`flatc` の `--root-type` オプションで上書きもできます。

## ファイルの識別と拡張子

FlatBuffer は普通は自己記述的ではありません。スキーマを知らないと読めません。ファイル形式として使うなら多くのファイル形式のように「マジックナンバー」があると、読み込む前に種類を確かめられます。

自分でファイルの先頭に独自のヘッダーを付けることもできますが、FlatBuffers にはほとんど領域を使わず識別子のないバッファとの互換性も保つ、標準の方法があります。

```c
file_identifier "MYFI";
```

識別子は**必ず 4 文字**です。この 4 文字はバッファのオフセット 4 から 7 のバイトに入ります。識別子を宣言したスキーマでは `flatc -b` で作るバイナリに識別子が自動で付きます。生成された `FinishMonsterBuffer` のような関数も識別子を付けます。識別子を付けずに書きたいときは `FlatBufferBuilder::Finish` を直接呼びます。読み込んだ後は `MonsterBufferHasIdentifier` のような関数で、識別子の有無を確かめられます。

この機能はファイルのような種類が決まっていない使い方に向きます。ネットワークでいくつかのメッセージのどれかを送るなら共用体の方が向いています。

出力されるバイナリの拡張子は既定で `.bin` です。スキーマで変えられます。

```c
file_extension "ext";
```

## RPC のインターフェース宣言

スキーマには RPC の呼び出しも宣言できます。FlatBuffer を引数（リクエスト）に取り FlatBuffer を返す（レスポンス）関数の集まりです。引数と戻り値はどちらもテーブルです。

```c
rpc_service MonsterStorage {
  Store(Monster):StoreResponse;
  Retrieve(MonsterId):Monster;
}
```

どんなコードができるかは言語と RPC の仕組みによります。gRPC には `--grpc` オプションで仮の対応があります（[C++ ガイド](flatbuffers-cpp.md)で、公式の gRPC サンプルを読みます）。メソッドには `(streaming: "server")` のような属性も付けられます。公式の gRPC のサンプル（`greeter.fbs`）で確かめました。

## コメントとドキュメント

コメントは C 系の言語と同じ書き方です。さらに、行の先頭の `///` は次の行の宣言（テーブル、構造体、フィールド、列挙、共用体、要素）へのドキュメントコメントになり生成される C++ のコードにコメントとして出力されます。1 つの宣言に複数行を付けられます。

```c
/// 敵キャラクターを表す。
/// 倒すと、持ち物を落とす。
table Monster {
  /// 現在の体力。0 になると倒れる。
  hp:short = 100;
}
```

## 属性

属性は宣言の後ろ（フィールドなら末尾、`table`・`struct`・`enum`・`union` なら名前の後ろ）に括弧で書きます。値を持つものと持たないものがあります。`friendly:bool = false (deprecated, priority: 1);` のようにコンマで区切って並べます。`deprecated` のようにコンパイラーが意味を知っている属性と `attribute "priority";` のようにスキーマで宣言する自作の属性があります。自作の属性は実行時にスキーマを読み込んだときに調べられます。自作のコード生成ツールやエディターが、ヘルプの文章などを足すのに使えます。

### `id: n`（テーブルのフィールド）

フィールドの番号を手で決めます。使うならそのテーブルの**全部のフィールド**に付けて、0 から始まる連続した数にします。共用体は型の欄と値の欄の 2 つの番号を使うので、値の欄の番号を書きます（型の欄はその 1 つ前の番号が自動で付きます）。たとえば、共用体の前のフィールドが 6 なら共用体は 8 とし、型の欄が 7 になります。

`id` を使うとフィールドを好きな順で並べられます。新しいフィールドを足すときは次の空いた番号を使います。順番に依存しないのでスキーマを複数人で編集するときの衝突をはっきり検出できます。

```c
table T {
  c:int (id: 2);
  a:int (id: 0);
  b:int (id: 1);
}
```

### `deprecated`（フィールド）

そのフィールドのアクセサーを作らなくなります。コードはもうそのデータを使わないことになります。古いデータにフィールドが残っていても、新しいコードからは読めません。以前に `required` だったフィールドを廃止すると、古いコードが新しいデータを検査（`Verifier`）で拒否する場合があります。

### `required`（スカラー以外のフィールド）

そのフィールドは必ず書かれているものとして扱われます。読むコードは `null` を検査せずにアクセスできます。書く側が書き忘れると assert で止まり `Verifier` もフィールドが欠けたバッファを不正にします。この属性の追加と削除はどちらも前方・後方の互換性を壊す可能性があります。古いデータや新しいデータを読み手が読めなくなる場合があるからです。

### `force_align: size`（構造体・ベクター）

構造体に付けると自然な配置より大きい境界に揃えます。バッファがその配置で確保されているときだけ効きます（`FlatBufferBuilder` の内部のバッファは、そうとは限りません）。Object API を使うときは効くとは限りません。ベクターに付けると要素のサイズから決まる配置を別の値に変えます。この指定は C++ の生成コードでだけ動きます（公式の記述）。

### `bit_flags`（符号なし整数の列挙）

前に説明したとおり値をビット位置として扱います。

### `nested_flatbuffer: "テーブル名"`（フィールド）

そのフィールド（`[ubyte]`）の中に別の FlatBuffer が入っていることを表します。ルートの型をテーブル名で指定します。生成コードに入れ子のバッファへの便利なアクセサーが作られます。

```c
table Outer {
  inner:[ubyte] (nested_flatbuffer: "Monster");
}
```

### `flexbuffer`（フィールド）

そのフィールド（`[ubyte]`）が FlexBuffer のデータを持つことを表します。ルートへのアクセサーが作られます。[FlexBuffers](flexbuffers.md)で使い方を説明します。

### `key`（フィールド）

そのテーブルのベクターを並べ替えるときのキーになるフィールドです。ソート済みのベクターでその場での二分探索ができます（`LookupByKey`）。1 つのテーブルに付けられるのは 1 つで、文字列かスカラーのフィールドに限ります。

### `hash`（32 / 64 ビットの整数フィールド）

JSON を読み込むときに整数の欄に文字列を書けるようにします。文字列はハッシュ値として保存されます。値は使うアルゴリズムの名前です。`fnv1_32`、`fnv1_64`、`fnv1a_32`、`fnv1a_64` から選びます。C++ の Object API の外部参照で使います（[Object API とリフレクション](flatbuffers-object-api.md)）。

### `original_order`（テーブル）

テーブルの中のフィールドは並びの決まりがないので、サイズの大きい順などに詰めて小さくします。この属性はその並べ替えを止めます。理由があるとき以外は使わない方がよいとされています。

### `native_*`（Object API 用）

Object API のための属性は、`native_` で始まります。`native_type`、`native_inline`、`native_default`、`native_custom_alloc` などです。詳しくは[Object API とリフレクション](flatbuffers-object-api.md)で説明します。

### `shared`、`cpp_type`、`cpp_ptr_type`、`cpp_str_type`、`cpp_str_flex_ctor`（C++）

C++ のガイドに書かれている属性です。`shared` は文字列のフィールドで文字列プール（`CreateSharedString`）を既定の動きにします。`CreateXxxDirect` と Object API の `Pack` が、`CreateSharedString` で文字列を作るようになります。ほかの属性は Object API で使います。

### `offset64`、`vector64`（スキーマのソースで確かめた属性）

公式のドキュメント（今回読んだページ）には説明がありませんが、パーサーのソース（`idl_parser.cpp`）に `offset64` と `vector64` の処理があります。ソースから読み取れたことだけを書きます。この 2 つは 4 GB を超えるような大きなバッファのための 64 ビットのオフセットを使う属性です。`vector64` はベクターのフィールドにだけ付けられます。`offset64` は文字列とベクターにだけ付けられます。ベクターの場合は要素が（列挙でない）スカラーか構造体のものだけが許されます。`vector64` は `offset64` を含みます。公式の説明を読んでいないので、使い方はここでは解説しません。

## JSON の読み込み

スキーマを読むパーサーは同じスキーマに従った JSON も読めます。普通の JSON のパーサーと違って、**型が厳密**で直接 FlatBuffer のバイナリにします（コマンドラインでの手順は、[`flatc` と生成コード](flatbuffers-flatc.md)にあります）。JSON との違いは次のとおりです。

- フィールド名に引用符を付けても付けなくてもよい。出力は引用符なしが標準で `strict_json` を指定すると付く
- 列挙型のフィールドには数字ではなく名前（`field: EnumVal`、引用符は任意）を書ける。整数型のフィールドでも名前を使えるが、型の名前を前に付けて引用符で囲む（`field: "Enum.EnumVal"`）。ビットフラグの列挙は複数の名前を空白で区切って 1 つの文字列にして、OR を取る（`field: "EnumVal1 EnumVal2"`）
- 共用体はコードで書くときと同じく 2 つのフィールドで書く。フィールド `foo` なら直前に `foo_type: FooOne` を書く
- `field: null` はそのフィールドのデフォルト値を意味する。フィールドを書かないのと同じ
- `rad(180)` のような変換関数が使える。`rad`、`deg`、`cos`、`sin`、`tan`、`acos`、`asin`、`atan` に対応している

### エスケープ

文字列の中の次のエスケープを読み込みの時に認識します。

- `\n`: 改行
- `\t`: タブ
- `\r`: 復帰
- `\b`: バックスペース
- `\f`: 改ページ
- `\"`: 二重引用符
- `\\`: バックスラッシュ
- `\/`: スラッシュ
- `\uXXXX`: 16 ビットの Unicode のコードポイント（UTF-8 に変換される）
- `\xXX`: 16 進数の 8 ビット値

`\xXX` だけは JSON の仕様にありません。任意のバイナリを情報を失わずにテキストへまたテキストからバイナリへ変換するために足されています。たとえば、バイト `0xFF` は標準の JSON では書けません。バイナリから JSON を作るときは、これらのエスケープを出力します。

### 数値の書き方

数値は JSON より柔軟に読み込まれます。形式は C / C++ に近いです。

- 整数は先頭に 0 がいくつあってもよい。C / C++ と違い先頭の 0 は 8 進数の開始と見なされない。`081` と `-00094` は 81 と -94 になる
- 符号つき・符号なしの 16 進数が書ける。`0x123`、`+0x45`、`-0x67` は 291、69、-103 になる
- 浮動小数点数は C / C++ の形式と互換。新しい C++ コンパイラーなら 16 進の浮動小数点数や特殊な値も使える。`-1.0`、`2.`、`.3e0`、`3.e4`、`0x21.34p-5`、`-inf`、`nan` が例
    - 16 進の浮動小数点数の指数部は、省略できない
    - 読んだ `NaN` は符号なしの IEEE-754 の quiet NaN に変換される
    - 拡張した浮動小数点数の対応は、x64 の Windows（MSVC2015 以上）と x64 の Linux（LLVM 6.0、GCC 4.9 以上）で試されている
- JSON の lint ツールと互換にするため、スカラーのフィールドの数値はすべて引用符で囲んだ文字列にもできる。`"1"`、`"2.0"`、`"0x48A"`、`"0x0C.0Ep-1"`、`"-inf"`、`"true"` が例

## 設計の指針

### 効率

FlatBuffers の売りは効率ですが、それを引き出すには効率の良いスキーマが必要です。同じ内容でも表し方によってサイズが大きく変わります。

今はデータを辞書（JSON のようなキーと値）で表すことがよくあります。柔軟で拡張しやすいからです。FlatBuffers でもキーと値のテーブルのベクターで真似できますが、型の厳しい FlatBuffers には向かずバイナリが大きくなります。FlatBuffers のテーブルは、多くの言語のクラスや構造体より柔軟です。たくさんのフィールドがあっても、一部しか使わなければ効率が良いままです。辞書を使いたくなるところにはできるだけテーブルを使います。

文字列を値として使うのは本当に自由な文字列のときだけにします。決まった選択肢なら列挙にします。

継承は無いので関連するデータ構造の集まりは、共用体で表します。ただし、共用体にはコストがあります。構造が似ていてフィールドを共有できるなら全部の構造体のフィールドを持つ 1 つのテーブルにする方法もあります。使われないフィールドは安いので、こちらも効率的です。

整数は必要な最小のサイズを選びます。`int` や `long` を既定にしません。

バッファの中で同じ文字列やテーブルを共有（同じものを指す）できます。繰り返すデータを別のデータ構造にくくり出す価値があるかを考えます。

### スタイルガイド

スキーマの識別子は多くの言語に翻訳されます。そのため、主に使う言語のスタイルを持ち込むのは、良くありません。言語ごとのコード生成は可能な限り各言語のスタイルに合わせた名前を作ります。そのため、スキーマの書き方は次のようにそろえます。

- テーブル、構造体、列挙、rpc の名前（型）: UpperCamelCase
- テーブルと構造体のフィールド名: snake_case。Java などでは自動で lowerCamelCase になる
- 列挙の値: UpperCamelCase
- 名前空間: UpperCamelCase

書式（こちらは重要度が低い）も決まっています。開き括弧は宣言と同じ行に置きます。インデントは 2 スペースです。型の `:` の前後に空白は入れず `=` の両側には空白を入れます。この文書の例はすべてこの書式です。

## 落とし穴

### フィールドが書かれているかを調べる

JSON や Protocol Buffers など多くの形式では、フィールドが「ある」か「ない」かをはっきり形式に表します。その情報を追加の意味として使えます。

FlatBuffers はデフォルト値と同じフィールドを書きません。そのため、スペースを大きく節約できる場合があります。ただし、「デフォルト値を書いた」のか「書かなかった」のかを区別できません。これはデフォルト値を持てるスカラーのフィールドだけの話です。デフォルト値を決めなければ 0 です。

スカラーの有無が大事なら次のどれかにします。

1. **オプションのスカラー**（`hp:short = null;`）。`null` はすべての型の外にある値なので、`add_field` を呼べば必ず書かれる。アクセサーはその言語の標準のオプション型を返す
2. `FlatBufferBuilder` の `ForceDefaults(true)`。デフォルト値も書かせて `IsFieldPresent` で有無を調べる（公式は、この設定が一部の実装にあると書いている。C++ のヘッダーには `ForceDefaults` がある）
3. スカラーを構造体で包む。どの言語でも使える。構造体はそのスカラーと同じサイズなので、サイズは増えない。構造体は書かれていなければ `null` を返す。使いやすさは少し落ちる

## 文法

次は公式ドキュメントの EBNF です。記号の読み方を補います。`commasep(x)` は `x` のコンマ区切りの並び（0 個以上）です。`ident` は英数字と下線の識別子です。`metadata` は括弧で囲んだ属性の並びです。

```ebnf
schema = include* ( namespace_decl | type_decl | enum_decl | root_decl |
           file_extension_decl | file_identifier_decl |
           attribute_decl | rpc_decl | object )*

include = `include` string_constant `;`

namespace_decl = `namespace` ident ( `.` ident )* `;`

attribute_decl = `attribute` ident | `"` ident `"` `;`

type_decl = ( `table` | `struct` ) ident metadata `{` field_decl+ `}`

enum_decl = ( `enum` ident `:` type | `union` ident )  metadata `{`
commasep( enumval_decl ) `}`

root_decl = `root_type` ident `;`

field_decl = ident `:` type [ `=` scalar ] metadata `;`

rpc_decl = `rpc_service` ident `{` rpc_method+ `}`

rpc_method = ident `(` ident `)` `:` ident metadata `;`

type = `bool` | `byte` | `ubyte` | `short` | `ushort` | `int` | `uint` |
       `float` | `long` | `ulong` | `double` | `int8` | `uint8` | `int16` |
       `uint16` | `int32` | `uint32`| `int64` | `uint64` | `float32` |
       `float64` | `string` | `[` type `]` | ident

enumval_decl = ident [ `=` integer_constant ] metadata

metadata = [ `(` commasep( ident [ `:` single_value ] ) `)` ]

scalar = boolean_constant | integer_constant | float_constant

object = `{` commasep( ident `:` value ) `}`

single_value = scalar | string_constant

value = single_value | object | `[` commasep( value ) `]`

commasep(x) = [ x ( `,` x )* ]

file_extension_decl = `file_extension` string_constant `;`

file_identifier_decl = `file_identifier` string_constant `;`

string_constant = `\".*?\"`

ident = `[a-zA-Z_][a-zA-Z0-9_]*`
```

数値の定数の文法も公式にあります。`dec_integer_constant` は `[-+]?[:digit:]+`、`hex_integer_constant` は `[-+]?0[xX][:xdigit:]+` です。浮動小数点数は 10 進（`dec_float_constant`）、16 進（`hex_float_constant`）、特殊な値（`special_float_constant`：`nan`、`inf`、`infinity`）の 3 つです。真偽値は `true` と `false` です。

文法の `type_decl` の `field_decl+` を見ると、テーブルや構造体にはフィールドが 1 つ以上要るように読めます。一方で、前に出てきた `table Weapon {}` のように空のテーブルを書いた例が、スキーマのドキュメントにあります。この食い違いは文法の記述が簡略化されているものと考えられます。

## よくあるミス

??? failure "構造体にあとからフィールドを足す"
    構造体はフィールドの追加も廃止もできません。バイナリの配置が変わって古いデータを読むと値がずれます。変わる可能性があるなら最初からテーブルにします。

??? failure "共用体をルートにする"
    共用体は型と値の 2 つのフィールドなので、テーブルの中にしか置けません。共用体のメッセージを送るなら共用体のフィールドを 1 つだけ持つテーブルを作って、それをルートにします。

??? failure "`id` を一部のフィールドにだけ付ける"
    付けるなら全部のフィールドに付けます。しかも 0 から始まる連続した数でなければなりません。共用体は型の欄の分、番号を 1 つ飛ばします。

??? failure "識別子の長さが 4 文字でない"
    `file_identifier` はちょうど 4 文字です。短い・長い識別子はエラーになります。

??? failure "デフォルト値を変えて、古いデータが化ける"
    デフォルト値と同じ値はバッファに書かれないので、古いデータの意味が変わります。変えるのは全部のコードを一度に更新できる場合だけにします。

## これだけ覚える

!!! abstract "まとめ"
    - [x] `table` は進化できる。`struct` は固定。迷ったら `table`
    - [x] デフォルト値と同じ値は書かれない。変えない。有無が要るなら `= null`
    - [x] 共用体は型と値の 2 フィールド。テーブルの中に置く
    - [x] 列挙の値は足すだけ。ビットフラグは `bit_flags`
    - [x] `file_identifier` は 4 文字。ファイル形式に使う
    - [x] `id` は全部のフィールドに付けるか付けない
    - [x] `key` を付けると、二分探索できるベクターを作れる

## 参考資料

読んだ範囲は公式ドキュメントの Schema（`schema.md`）と Grammar（`grammar.md`）の全体と、C++ ガイドの属性の部分です。進化の規則は[スキーマの進化とバイナリ形式](flatbuffers-evolution.md)で扱います。`offset64`・`vector64` は `idl_parser.cpp` を読んだ範囲だけを書きました。`private` などのここで触れていない属性は解説していません。コードはすべてコンパイルしていません。

- Google, "Schema", <https://flatbuffers.dev/schema/>
- Google, "Grammar", <https://flatbuffers.dev/grammar/>
- Google, "C++ Guide", <https://flatbuffers.dev/languages/cpp/>
- Google, `src/idl_parser.cpp`, <https://github.com/google/flatbuffers/blob/master/src/idl_parser.cpp>

## 関連ページ

- [FlatBuffers（バイナリ・ゼロコピー）](flatbuffers.md)
- [`flatc` と生成コード](flatbuffers-flatc.md)
- [C++ ガイド](flatbuffers-cpp.md)
- [Object API とリフレクション](flatbuffers-object-api.md)
- [スキーマの進化とバイナリ形式](flatbuffers-evolution.md)
- [FlexBuffers](flexbuffers.md)
