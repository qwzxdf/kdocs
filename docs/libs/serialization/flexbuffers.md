---
title: FlexBuffers（スキーマなしの FlatBuffers）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# FlexBuffers（スキーマなしの FlatBuffers）

<div class="page-badges" markdown>
<span class="ver ver-11">C++11〜</span>
`#include "flatbuffers/flexbuffers.h"`
</div>

FlatBuffers はスキーマがあるから速くて小さくなります。ところが、スキーマを決められないデータもあります。プレイヤーが作ったアイテムの追加情報、Mod が自由に足す設定、エディターのプラグインが勝手に持つ値、サーバーから来る型が決まっていない JSON のようなデータです。こういうデータに毎回スキーマを書くのは現実的ではありません。

**FlexBuffers**（フレックスバッファーズ）は、そのための**スキーマなし**の兄弟の形式です。JSON のようにマップ、ベクター、文字列、数値、真偽値、`null` を型を混ぜて入れられます。それでも FlatBuffers と同じく、コピーも解析もなしでバッファのまま読めます。大量の自由形式のデータをメモリマップで開くような使い方ができます。

このページは公式ドキュメントの FlexBuffers のページと Internals のページの FlexBuffers の節、`flexbuffers.h` のヘッダーを読んでまとめたものです。コードはコンパイルして確かめていません。

!!! tip "ポイント"
    - **どんな値もルートにできる。** FlatBuffers はルートがテーブルだが、FlexBuffers は整数 1 つでもルートになる。
    - **ルートを作ったら `Finish`。** 作った後は `GetBuffer()` で `std::vector<uint8_t>` を受け取る。
    - **整数は必要な幅（8 / 16 / 32 / 64 ビット）だけ使う。** 読むときは `AsInt64()` で大きさを気にせず読める。
    - **読むときに型が違っても、可能なら変換してくれる。** 文字列の数字を数値として読める。変換できなければ 0。
    - **普通の FlatBuffers より遅い。** 公式は必要なときだけ使うことを勧めている。
    - **スキーマのフィールドに FlexBuffer を入れられる。** `(flexbuffer)` 属性を使う。

## FlatBuffers との違い

FlatBuffers は最大の性能とデータの一貫性のためにスキーマで強く型付けしています。FlexBuffers は強い型付けを捨てるかわりに FlatBuffers の最大の長所を残しています。解析、コピー、オブジェクトの確保なしでアクセスできます。公式は「これは効率とメモリへの優しさで大きな利点で、大量の自由形式のデータを `mmap` するといった、独特な使い方もできる」と書いています。

設計と実装はとても小さくなるように作られています。文字列の自動のプール（同じ文字列を 1 つにまとめる）と入れ物の大きさの自動調整（8 / 16 / 32 / 64 ビット）を組み合わせます。多くの値とオフセットが 8 ビットで足ります。スキーマなしの表現は自己記述が必要なので、普通は大きくなります。それでも多くの場合、普通の FlatBuffers より小さいバイナリができます。ただし、速さでは FlatBuffers の方が上です。

## 書く

`flexbuffers.h` をインクルードします。このヘッダーは `flatbuffers.h` と `util.h` を使います。

### 値を 1 つ書く

```cpp
#include "flatbuffers/flexbuffers.h"

flexbuffers::Builder fbb;
fbb.Int(13);     // ルートの値として、整数 13 を作る
fbb.Finish();    // 値を作ったら、必ず Finish を呼ぶ
```

好きな値を作ってから `Finish` を呼びます。FlatBuffers はルートがテーブルでなければなりませんが、ここでは**どんな値もルートにできます**。孤独な整数でも構いません。

```cpp
const std::vector<uint8_t>& buf = fbb.GetBuffer();   // 符号化された値
size_t size = fbb.GetSize();                         // バイト数
```

`GetBuffer()` は符号化されたバイト列を持つ `std::vector<uint8_t>` を返します。ファイルに書いたり送ったり親の FlatBuffer に入れたりできます。この例ではバッファは 3 バイトです（後で数えます）。

### マップとベクターを書く

```cpp
fbb.Map([&]() {                      // マップを始める。中身は、ラムダ式で書く
  fbb.Vector("vec", [&]() {          // キー "vec" の値として、ベクターを作る
    fbb.Int(-100);                   // 1 つ目: 整数
    fbb.String("Fred");              // 2 つ目: 文字列
    fbb.IndirectFloat(4.0f);         // 3 つ目: float（オフセットで保存する）
  });
  fbb.UInt("foo", 100);              // キー "foo" の値として、符号なし整数 100
});
fbb.Finish();
```

これは JSON の `{ vec: [ -100, "Fred", 4.0 ], foo: 100 }` と同じものを保存します。ルートは `vec` と `foo` の 2 つのキーと値を持つ辞書です。FlatBuffers と違ってキーもバッファの中に保存します（複数のオブジェクトで同じキーなら、プールして 1 回だけ保存します）。そのかわり使うキー（フィールド）に制限がありません。

マップのコンストラクターは C++11 のラムダ式で、子をまとめています。普通の開始と終了の呼び出しでも書けます。

```cpp
size_t map_start = fbb.StartMap();
  size_t vec_start = fbb.StartVector("vec");   // キーつきで始める
    fbb.Int(-100);
    fbb.String("Fred");
    fbb.IndirectFloat(4.0f);
  fbb.EndVector(vec_start, /*typed=*/false, /*fixed=*/false);   // 型の混じったベクター
  fbb.UInt("foo", 100);
fbb.EndMap(map_start);
fbb.Finish();
```

`Start…` はその時点でのスタックの深さを返します。同じ値を対応する `End…` に渡します。

マップの最初の値がベクターです。FlatBuffers と違って、**型を混ぜられます**。単一の型だけを許す `TypedVector` もあります。メモリがもう少し少なくて済みます。

`IndirectFloat` は値をインラインでなくオフセットで保存する機能です。見た目は変わりませんが大きな値（特に `double` や 64 ビット整数）が何度も出てくるとき、共有できます（`ReuseValue` を参照）。もう 1 つの用途はベクターの中です。ベクターは一番大きい要素が全要素の幅になります（たとえば、`double` が 1 つあると全部の要素が 64 ビットになる）。小さい整数の中に `double` を 1 つ混ぜるときは、`double` を間接にすると効率が良くなります。

### Builder の API（ヘッダーで確かめた）

値を足す関数はキーなしとキーつきの 2 通りがあります。キーつきはマップの中で使います。

- `Null()` / `Null(key)`: `null`
- `Int(i)`: 符号つき整数。`UInt(u)`: 符号なし整数
- `Float(f)`、`Double(d)`: 浮動小数
- `Bool(b)`: 真偽値
- `IndirectInt`、`IndirectUInt`、`IndirectFloat`、`IndirectDouble`: オフセットで保存する版
- `String(str)`: 文字列。UTF-8 でなければならない。`size_t`（オフセット）を返す
- `Key(str)`: マップのキーとして使う文字列（長さを持たない）。これも `size_t` を返す
- `Blob(data, len)`: バイト列。要素が常に `uint8_t`
- `AlignedBlob(data, len, alignment)`: 配置を指定した版のバイト列
- `Vector(f)`、`Vector(key, f)`: 型の混じったベクター（ラムダ式版）
- `Vector(ptr, len)`、`Vector(std::vector<T>)`: 配列から 1 回の呼び出しで作る版
- `TypedVector(f)`: 型が 1 種類のベクター（型の欄が不要で、小さい）
- `FixedTypedVector(ptr, len)`: 長さが 2、3、4 の固定長の型つきベクター（サイズも書かない）
- `Map(f)`、`Map(key, f)`: マップ。`Map(std::map<std::string, T>)` の版もある
- `Add(...)`: 型に応じて上の関数を呼ぶ汎用版。`operator+=` もある
- `ReuseValue(v)`: 作った値をもう一度使う（共有）
- `Undo()`: 最後に足した値を取り消す
- `ForceMinimumBitWidth(bw)`: 要素の最小の幅を強制する。後で `Mutate` したいときに更新で失敗しないようにする
- `Clear()`: 状態を消して再利用する
- `HasDuplicateKeys()`: マップでキーが重なったかを調べる

### プールの設定（BuilderFlag）

`Builder` のコンストラクターは `Builder(size_t initial_size = 256, BuilderFlag flags = BUILDER_FLAG_SHARE_KEYS)` です。フラグは重複を 1 つにまとめる（プールする）範囲を決めます。

- `BUILDER_FLAG_NONE`: プールしない
- `BUILDER_FLAG_SHARE_KEYS`（既定）: マップのキーを共有する
- `BUILDER_FLAG_SHARE_STRINGS`: 文字列の値を共有する
- `BUILDER_FLAG_SHARE_KEYS_AND_STRINGS`: キーと文字列の両方
- `BUILDER_FLAG_SHARE_KEY_VECTORS`: 同じキーの並びを持つマップで、キーのベクターを共有する
- `BUILDER_FLAG_SHARE_ALL`: 全部

ヘッダーのコメントによるとプールは同じ種類のマップが複数あるときにサイズを減らします。そのかわり書くのが少し遅くなり（探す手間）、メモリも増えます（`std::set`）。既定はキーだけが ON です。マップが 1 つしかないならキーのプールを切ります。同じ文字列の値がたくさん出るなら文字列を ON にします。同じ項目を持つマップが多いならキーのベクターの共有も効きます。

## 読む

### ルートを読む

```cpp
auto root = flexbuffers::GetRoot(my_buffer);   // std::vector<uint8_t>、または (ptr, size)
int64_t i = root.AsInt64();                    // 整数として読む
```

`GetRoot` はバッファの**最後**から読みます（ルートは、バッファの終わりから始まります）。FlexBuffers は整数を必要な大きさだけで保存するので、整数の大きさを区別しません。何を入れたかにかかわらず 64 ビットで読めます。

型が違っても変換して返します。ルートを整数として読もうとして、実際には `float` や数字の入った文字列が入っていれば、その場で変換します。変換できなければ 0 を返します。何が入っているかを先に知りたいなら `root.GetType()` か `root.IsInt()` のような関数を呼びます。

### マップとベクターを読む

先ほどの例を次のように読みます（公式のコードです）。

```cpp
auto map = flexbuffers::GetRoot(my_buffer).AsMap();
map.size();                          // 2
auto vec = map["vec"].AsVector();    // マップは、キーで引ける
vec.size();                          // 3
vec[0].AsInt64();                    // -100
vec[1].AsString().c_str();           // "Fred"
vec[1].AsInt64();                    // 0（文字列の数値化に失敗した）
vec[2].AsDouble();                   // 4.0
vec[2].AsString().IsTheEmptyString();   // true（型が違う）
vec[2].AsString().c_str();           // ""（それでも、動く）
vec[2].ToString().c_str();           // "4"（変換して文字列にする）
map["foo"].AsUInt8();                // 100
map["unknown"].IsNull();             // true（存在しないキーは、null として扱う）
```

間違った型で読んでもクラッシュしません。空の値か 0 が返ります。ありえない型で読んだかを確かめたいなら `IsInt()` のような関数と `GetType()` を使います。`ToString()` は型を問わずその値を文字列に直します。

### Reference の API（ヘッダーで確かめた）

読み出しの中心は `flexbuffers::Reference` です。バッファの中の 1 つの値を指します。

- 型の判定: `IsNull`、`IsBool`、`IsInt`、`IsUInt`、`IsIntOrUint`、`IsFloat`、`IsNumeric`、`IsString`、`IsKey`、`IsVector`、`IsUntypedVector`、`IsTypedVector`、`IsFixedTypedVector`、`IsAnyVector`、`IsMap`、`IsBlob`、`GetType()`
- 数値として読む: `AsBool`、`AsInt8/16/32/64`、`AsUInt8/16/32/64`、`AsFloat`、`AsDouble`
- 入れ物として読む: `AsString`、`AsBlob`、`AsVector`、`AsTypedVector`、`AsFixedTypedVector`、`AsMap`
- 型を指定して読む: `As<T>()`（`int`、`double`、`std::string` などに対応）
- 文字列にする: `ToString(strings_quoted, keys_quoted, s)`。JSON のような出力
- 変更する: `MutateInt`、`MutateUInt`、`MutateFloat`、`MutateBool`、`MutateString`

`Map` は `Vector` の派生で `operator[]`（`const char*` か `std::string`）でキーから引きます。`Keys()` と `Values()` でキーと値を別々に走査できます。`Vector` と `TypedVector`、`FixedTypedVector` は添え字（`operator[]`）で要素を引きます。

### 値を後から変える

`Mutate…` はバッファの中の値をその場で書き換えます。新しい値が**古い値の幅に収まる場合だけ**、成功して `true` を返します。幅が足りないと失敗します。そのため、後で書き換えたい値を持つバッファは作るときに `ForceMinimumBitWidth` で、要素の幅を十分に大きく指定しておきます（呼ぶ引数なしでリセットできます）。`MutateString` は新しい文字列が元の長さ以下のときだけ成功する、と考えられます（ヘッダーの詳細は読んでいません）。

### 検証

信用できないバッファは読む前に検証します。

```cpp
bool ok = flexbuffers::VerifyBuffer(buf, buf_len);   // 検証のユーティリティ関数
```

ヘッダーに `Verifier` クラスと `VerifyBuffer` の関数があります。内部ではオフセットの範囲、配置、キーのゼロ終端、ベクターの型の整合などを検査します（ヘッダーの関数名で確認しました）。引数の `reuse_tracker` は同じ値を何度も検証して、時間を浪費しないようにするための追加の引数です（詳細は、読んでいません）。

### Java の例

公式のページには Java の実装もあります。C++ と近い API です。この例は同じ JSON を作って読んでいます（Java は、このサイトの主題ではないので、動かしていません）。

```java
FlexBuffersBuilder builder = new FlexBuffersBuilder(ByteBuffer.allocate(512),
    FlexBuffersBuilder.BUILDER_FLAG_SHARE_KEYS_AND_STRINGS);
int smap = builder.startMap();
int svec = builder.startVector();
builder.putInt(-100);
builder.putString("Fred");
builder.putFloat(4.0);
builder.endVector("vec", svec, false, false);
builder.putInt("foo", 100);
builder.endMap(null, smap);
ByteBuffer bb = builder.finish();
```

読むときは `FlexBuffers.getRoot(bb).asMap()` から始めて `map.get("vec").asVector()` のように進みます。型違いの読み出しは C++ と同じで、数値の変換に失敗すると 0 や空文字列が返ります。

## FlatBuffers の中に入れる

スキーマのフィールドに FlexBuffer を入れられます。

```c
table Config {
  extra:[ubyte] (flexbuffer);   // このバイト列の中に、FlexBuffers が入っている
}
```

特別なアクセサーが作られます。ルートの値に直接アクセスできます。

```cpp
int64_t v = config->extra_flexbuffer_root().AsInt64();   // 公式の例では a_flexbuffer_root().AsInt64()
```

固定のデータは FlatBuffers のスキーマで強く型付けして、自由な追加情報だけを FlexBuffers にするといった、組み合わせができます。

## JSON との変換

`flatc` の `--flexbuffers` オプションを `--binary` や `--json` と一緒に使うとスキーマなしの FlexBuffers で、データを作ります（公式のオプションの説明で確かめました。使用例は読んでいません）。

```sh
flatc --binary --flexbuffers data.json    # JSON から FlexBuffers のバイナリを作る（使い方の推定）
```

上のコマンドの形はオプションの説明から、筆者が推定したものです。実際の動きは確かめていません。

## バイナリ形式

FlexBuffers は独自の符号化を持ちます。FlatBuffers と多くの性質を共有します。すべてのデータがオフセットでアクセスされる。すべてのスカラーが自分のサイズに揃う。すべてのデータがリトルエンディアンで保存される。

### FlatBuffers との違い

1. **前から後ろへ作る。** 子が親より先に保存されルートは、**最後のバイト**から始まる（FlatBuffers は、後ろから前へ作る）
2. **スカラーのビット幅が可変**（8 / 16 / 32 / 64 ビット）。その幅は**親**が決める。つまり、スカラーがベクターの中にあれば、そのベクターが全部の要素の幅を一度に決める。最小の幅の選択はエンコーダーが自動で行うので、普通は気にしなくてよい。ただし、**`double` を小さい要素のベクターに混ぜない**と効率が良くなる
3. **オフセットは 1 種類だけ。** 符号なしの整数で自分が保存されている場所から、**負の方向**に何バイト戻るかを表す

### ベクター

ベクターの表現は FlexBuffers の中心です（マップは、2 つのベクターの組み合わせだからです）。ベクターは親から渡された**1 つのビット幅**で決まります。サイズの欄もこの幅です。たとえば、整数の `1, 2, 3` を持つベクターは次のように符号化されます。

```text
uint8_t 3, 1, 2, 3, 4, 4, 4
```

最初の `3` がサイズの欄でベクターの**前**に置かれます。親からベクターへのオフセットは最初の要素を指すので、サイズの欄は添え字が -1 の位置にあることになります。続く `1, 2, 3` が要素です。これは型のない（untyped）ベクター `FBT_VECTOR` なので、要素ごとの型のバイトがベクターの後ろに付きます。この例では `4, 4, 4` の 3 つです。要素が大きいスカラーでも型のバイトは、常に `uint8_t` です。

<svg class="fig flow" viewBox="0 0 640 170" role="img" aria-label="FlexBuffers のベクター {1, 2, 3} のバイト配置">
<defs><marker id="fbfx1" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">ベクター {1, 2, 3}（8 ビット幅）のバイト列</text>
<rect x="20" y="60" width="60" height="40" rx="4" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="50" y="80" text-anchor="middle" dominant-baseline="central">3</text>
<rect x="80" y="60" width="60" height="40" rx="4" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="110" y="80" text-anchor="middle" dominant-baseline="central">1</text>
<rect x="140" y="60" width="60" height="40" rx="4" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="170" y="80" text-anchor="middle" dominant-baseline="central">2</text>
<rect x="200" y="60" width="60" height="40" rx="4" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="230" y="80" text-anchor="middle" dominant-baseline="central">3</text>
<rect x="260" y="60" width="60" height="40" rx="4" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="290" y="80" text-anchor="middle" dominant-baseline="central">4</text>
<rect x="320" y="60" width="60" height="40" rx="4" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="350" y="80" text-anchor="middle" dominant-baseline="central">4</text>
<rect x="380" y="60" width="60" height="40" rx="4" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="410" y="80" text-anchor="middle" dominant-baseline="central">4</text>
<text x="50" y="124" text-anchor="middle" style="font-size:12px">サイズ</text>
<text x="170" y="124" text-anchor="middle" style="font-size:12px">要素（親のオフセットが、ここを指す）</text>
<text x="350" y="124" text-anchor="middle" style="font-size:12px">型のバイト（要素ごと）</text>
<line x1="110" y1="140" x2="110" y2="104" stroke="currentColor" stroke-width="1.6" marker-end="url(#fbfx1)"/>
<text x="470" y="84" style="font-size:12px">4 = 8 ビット幅 (0) と</text>
<text x="470" y="102" style="font-size:12px">型 FBT_INT (1) をまとめた値</text>
</svg>

### 型のバイト

型のバイトは 2 つの部分でできています（正確な値は、`flexbuffers.h` にあります）。

- 下位 2 ビット: 子のビット幅（8、16、32、64）。子がオフセット経由でアクセスされるとき（子のベクターなど）にだけ使いインラインの型では無視される
- 上位 6 ビット: 実際の型

上の例の `4` は「8 ビットの子（値 0。インラインなので使われない）と型 `FBT_INT`（値 1）」を意味します。計算は `(1 << 2) | 0 = 4` です。

ヘッダーに型の一覧があります。`FBT_NULL` (0)、`FBT_INT` (1)、`FBT_UINT` (2)、`FBT_FLOAT` (3) はインラインに保存されます。`FBT_KEY` (4)、`FBT_STRING` (5)、`FBT_INDIRECT_INT` (6)、`FBT_INDIRECT_UINT` (7)、`FBT_INDIRECT_FLOAT` (8)、`FBT_MAP` (9)、`FBT_VECTOR` (10) はオフセットで保存されます。型つきのベクターは `FBT_VECTOR_INT` (11)、`FBT_VECTOR_UINT` (12)、`FBT_VECTOR_FLOAT` (13)、`FBT_VECTOR_KEY` (14) です。固定長（2、3、4 個）の型つきのベクターには `FBT_VECTOR_INT2` (16) から `FBT_VECTOR_FLOAT4` (24) があります。ほかに `FBT_BLOB` (25)、`FBT_BOOL` (26)、`FBT_VECTOR_BOOL` (36) があります。`FBT_VECTOR_STRING_DEPRECATED` (15) は非推奨で `FBT_VECTOR` か `FBT_VECTOR_KEY` を使うようにと書かれています。

### 型つきのベクター

上のベクターと同じですが**型のバイトを持ちません**。型は親が与えるベクターの型で決まります。サイズの節約になる一部の型だけが対応しています。インラインの符号つき・符号なし整数（`FBT_VECTOR_INT` と `FBT_VECTOR_UINT`）、浮動小数（`FBT_VECTOR_FLOAT`）、キー（`FBT_VECTOR_KEY`）です。

スカラーには長さが 2、3、4 の固定長のベクターもあります（`FBT_VECTOR_INT2` など）。サイズを保存しないので座標や色のようなよくあるデータで、さらに小さくなります。

### スカラー

FlexBuffers は整数（`FBT_INT` と `FBT_UINT`）と浮動小数（`FBT_FLOAT`）を持ちます。上で述べたビット幅で使えます。インラインでもオフセット経由（`FBT_INDIRECT_*`）でも保存できます。

オフセット経由の版は高価な 64 ビット（や 32 ビット）の値を小さな幅のベクターやマップの中に入れるのに便利です。同じ値を何度も共有することにも使えます。

### 真偽値と null

真偽値（`FBT_BOOL`）と `null`（`FBT_NULL`）はインラインの符号なし整数として保存されます。

### Blob、文字列、キー

- **Blob**（`FBT_BLOB`）: ベクターに似ていますが、要素が常に `uint8_t` です。親のビット幅はサイズの欄の幅だけを決めます。そのため、大きな Blob でも要素は大きくなりません
- **文字列**（`FBT_STRING`）: Blob に似ていますが、ゼロ終端の 1 バイトが付きます。**必ず UTF-8** です。UTF-8 を指すポインターをサポートしない言語の実装が、ネイティブの文字列型に変換する場合があるからです
- **キー**（`FBT_KEY`）: 文字列に似ていますが、**サイズの欄を持ちません**。マップで使うためにこう呼ばれます。マップはサイズを必要としないので、もっと小さくできます。文字列と違ってキーはデータの中にバイト値 0 を含められません（サイズを `strlen` で決めるため）。マップの外でも使えますが文字列の方が、普通は良いです

### マップ

マップ（`FBT_MAP`）は型のないベクターに似ていますが、サイズの欄の前に 2 つの接頭辞が付きます。

- 位置 -3: キーのベクターへのオフセット（複数のテーブルで共有できる）
- 位置 -2: キーのベクターのバイト幅
- 位置 -1: サイズ（ここから先は、`FBT_VECTOR` と互換）
- 位置 0 から: 要素
- 要素の後ろ: 型のバイト

マップはベクターと同じ形なので、ベクターとして走査できます（キーで引くよりたいてい速い）。キーのベクターはキーの型つきのベクターです。**キーと対応する値は `strcmp` の順に並べて保存しなければなりません。** そうすれば二分探索で検索できます。キーのベクターが値のベクターと別の構造なのは、複数の値のベクターで共有できるようにするためとそれ自体を単独のベクターとして扱えるようにするためです。

`{ foo: 13, bar: 14 }` のマップは次のように符号化されます。

```text
0 : uint8_t 'b', 'a', 'r', 0
4 : uint8_t 'f', 'o', 'o', 0
8 : uint8_t 2      // サイズ 2 のキーのベクター
// キーのベクターへのオフセットは、ここを指す
9 : uint8_t 9, 6   // bar のキーと foo のキーへのオフセット
11: uint8_t 2, 1   // キーのベクターへのオフセットと、その幅
13: uint8_t 2      // 値のベクターのサイズ
// 値のベクターへのオフセットは、ここを指す
14: uint8_t 14, 13 // 値（bar が 14、foo が 13）
16: uint8_t 4, 4   // 型（どちらも 8 ビット幅の整数）
```

キーは `bar`、`foo` の順（`strcmp` の順）で並ぶので値も `bar` の 14、`foo` の 13 の順です。キーのベクターの中の「9, 6」はそのバイトの位置から、`bar`（位置 0）、`foo`（位置 4）までの戻る距離です（位置 9 − 9 = 0、位置 10 − 6 = 4）。

### ルート

ルートは**バッファの最後**から始まります。最後の `uint8_t` はルートの幅（バイト）です（通常は、親が幅を決めますがルートには親がありません）。その前の `uint8_t` はルートの型で、そのさらに前にルートの値が指定した幅のバイト数で入っています。

たとえば、整数 `13` をルートにすると次の 3 バイトです。

```text
uint8_t 13, 4, 1    // 値、型、ルートのバイト幅
```

`4` は先ほどと同じ型のバイト（8 ビット幅の `FBT_INT`）で `1` は、ルートの幅が 1 バイトという意味です。これが最初の例の「バッファは 3 バイト」の理由です。`GetRoot` はまさにこの順でバッファの最後から読みます（ヘッダーで確かめた）。

## 効率のヒント

公式が挙げているヒントを理由と一緒にまとめます。

- **小さなオブジェクトにはマップよりベクター。** ベクターの方がずっと効率が良いからです。キー `x`、`y`、`z` のマップよりベクター、もっと良いのは型つきベクター、さらに良いのは固定長の型つきベクターです
- **マップをベクターとして走査する。** マップはベクターと互換です。値だけを走査するなら `map.Values()`、キーも並べるなら `map.Keys()` を並行して使います。大半か全部の要素にアクセスするならキーごとに二分探索するより速くなります
- **幅の大きい値（`double` など）を小さな値の大きなベクターに混ぜない。** 全要素がその幅になるからです。混ぜるなら `IndirectDouble` を使います。整数は自動で最小の幅になります。小さい値の `int64_t` は小さい幅で保存されます。`double` は損失なく `float` で表せるときは `float` になりますが、それが可能な値は限られます。入れ子のベクターとマップはオフセット経由で保存されるので普通は、ベクターの幅に影響しません
- **大きなバイト列には Blob。** 型つきベクターを使うとサイズの欄のビット幅のせいで、思ったより大きくなることがあります。`memcpy` との相性も悪いです。要素が 64K 個を超えうる `uint16_t` の配列もバイナリの Blob の方が良い場合があります。作り方と使い方は文字列に似ています

## ゲームでの使いどころ

**Mod や拡張のデータ。** ゲーム本体が知らないフィールドを Mod が自由に足せます。本体はキーで引いて見つからなければ `null` として扱えます。

**FlatBuffers の一部として。** セーブデータの主要な部分はスキーマつきの FlatBuffers にして、プレイヤー設定のような自由な部分だけを `(flexbuffer)` のフィールドにします。

**サーバーとの柔軟なメッセージ。** 型の決まっていないメッセージは、`flexbuffers::Builder` で作って送り受け取った側は `GetRoot` で、そのまま読みます。信用できない相手なら `VerifyBuffer` を通します。

**プロトタイプ。** スキーマを決める前の試作では FlexBuffers にしておいて、形が固まったら FlatBuffers に移します。

## よくあるミス

??? failure "`Finish` を呼ばずに `GetBuffer` を使う"
    `Finished()` の assert で止まります。また、`Finish` の時点でスタックにルートが 1 つだけ残っていなければなりません。`Start…` と `End…` の対応がずれていたり親に入れていない値が残っていたりすると、assert（`stack_.size() == 1`）で止まります。

??? failure "マップのキーが、重複する"
    キーが重なると検索が正しく動きません。`HasDuplicateKeys()` で調べられます。

??? failure "`double` を小さい整数のベクターに混ぜる"
    全部の要素が 64 ビットになりバッファが何倍にも大きくなります。`IndirectDouble` を使います。

??? failure "間違った型で読んで、0 が返るのに気づかない"
    FlexBuffers は型が違っても、クラッシュせず 0 か空の値を返します。エラーに気づきません。重要な値は `IsInt()` などで型を確かめてから読みます。

??? failure "`Mutate` が失敗する"
    新しい値が元の幅に収まらないと失敗します。後で書き換える値は `ForceMinimumBitWidth` で広めの幅にしておきます。

??? failure "FlexBuffers を速さが要る場所に使う"
    公式は FlexBuffers は、FlatBuffers より遅いと書いています。毎フレーム読むデータはスキーマつきの FlatBuffers にします。

## これだけ覚える

!!! abstract "まとめ"
    - [x] FlexBuffers は、スキーマなしで型を混ぜられる。読み込みはコピーも解析も不要
    - [x] `flexbuffers::Builder` で作って、`Finish` する。どんな値もルートにできる
    - [x] 読むのは `GetRoot(buf).AsMap()` / `AsVector()` / `AsInt64()`。型違いは変換か 0
    - [x] 小さいオブジェクトは、マップでなくベクターにする
    - [x] `double` を小さな値のベクターに混ぜない（`IndirectDouble`）
    - [x] スキーマのフィールドに `(flexbuffer)` で入れられる
    - [x] 信用できないバッファは `VerifyBuffer`

## 参考資料

読んだ範囲は公式ドキュメントのソース（`docs/source`）の `flexbuffers.md` の全体と `internals.md` の FlexBuffers の節、`schema.md` の `flexbuffer` 属性、`flatc.md` の `--flexbuffers`、`include/flatbuffers/flexbuffers.h` の主要な宣言（型の列挙、`Reference`、`Builder`、`GetRoot`、`VerifyBuffer`）です。`Verifier` の内部、`MutateString` の詳しい条件、`Reference::ToString` の細かいオプション、ほかの言語（Rust、Swift など）の FlexBuffers は、読んでいないので解説していません。コードはすべてコンパイルしていません。

- Google, "FlexBuffers", <https://flatbuffers.dev/flexbuffers/>
- Google, "FlatBuffer Internals"（FlexBuffers の節）, <https://flatbuffers.dev/internals/>
- Google, `include/flatbuffers/flexbuffers.h`, <https://github.com/google/flatbuffers/blob/master/include/flatbuffers/flexbuffers.h>

## 関連ページ

- [FlatBuffers（バイナリ・ゼロコピー）](flatbuffers.md)
- [スキーマ言語（`.fbs`）](flatbuffers-schema.md)
- [`flatc` と生成コード](flatbuffers-flatc.md)
- [C++ ガイド](flatbuffers-cpp.md)
- [スキーマの進化とバイナリ形式](flatbuffers-evolution.md)
- [nlohmann/json](nlohmann-json.md)
