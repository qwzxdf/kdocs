---
title: FlatBuffers C++ ガイド（Builder・読み出し・Verifier・変更・JSON・gRPC）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# FlatBuffers C++ ガイド（Builder・読み出し・Verifier・変更・JSON・gRPC）

<div class="page-badges" markdown>
<span class="ver ver-11">C++11〜</span>
`#include "flatbuffers/flatbuffers.h"`
</div>

本編ではモンスターを 1 体作って読むところまでを通しました。実際のゲームではその先で困ります。文字列を何度も使うとデータが膨らむ。ベクターを作る方法がいくつもあって、どれを使えばよいか分からない。保存したバッファの数値をその場で少し書き換えたい。ネットワークから来たバッファが安全か確かめたい。JSON のデータを実行中に読み込みたい。

このページは公式の C++ ガイドの全体と `FlatBufferBuilder`・`Verifier`・`Vector`・`Table` のヘッダー、サンプルコードを読んで C++ の使い方の細部をまとめたものです。生成コードの例は公式サンプルの `monster.fbs` から作った `monster_generated.h`（25.12.19）で確かめました。ヘッダーを読んで書いたコードはコンパイルして確かめていません。本編の内容は[FlatBuffers（バイナリ・ゼロコピー）](flatbuffers.md)にあります。

!!! tip "ポイント"
    - **書くのは `FlatBufferBuilder`、読むのは生成されたアクセサー。** 書き込みは葉から根の順。読み込みはコピーなし。
    - **`Create…Direct` は `std::vector` や `const char*` を直接受け取る。** 手で文字列やベクターを作る手間が減る。
    - **文字列を何度も使うなら `CreateSharedString`。** 同じ文字列を 1 つにまとめる。
    - **外から来たバッファは、`Verifier` を通す。** 通らないバッファは読まない。
    - **読み込みはスレッドセーフ。** 書き込みの `FlatBufferBuilder` はスレッドで共有しない。
    - **バッファの最大サイズは 2 GB 弱。** それ以上は 64 ビットのオフセットを使う別の仕組みが要る。

## ライブラリの場所とテスト

C++ のライブラリはリポジトリーの `flatbuffers/include/flatbuffers` にあります。テストのコードは `flatbuffers/tests` にあり本体は `test.cpp` です。このテストは `flatc` と一緒にビルドされます。`flatbuffers/` のルートで `flattests` を実行すると動きます（Linux なら `./flattests`）。

## ヘッダーの使い方の基本

たとえば、スキーマを `mygame.fbs` として `flatc --cpp mygame.fbs` で `mygame_generated.h` を作ったとします。`flatbuffers/flatbuffers.h` にインクルードパスが通っていれば、次のようにそのまま使えます。

```cpp
#include <fstream>
#include <iostream>

#include "flatbuffers/flatbuffers.h"
#include "monster_test_generated.h"   // 公式のテスト用スキーマから作ったヘッダー

// ファイルを全部読む（公式ガイドの例を、書き直したもの）
std::ifstream infile("monsterdata_test.mon", std::ios::binary | std::ios::in);
infile.seekg(0, std::ios::end);
int length = static_cast<int>(infile.tellg());   // ファイルの大きさ（バイト）
infile.seekg(0, std::ios::beg);
char* data = new char[length];                   // バッファ。使い終わるまで生かしておく
infile.read(data, length);

auto monster = GetMonster(data);                 // バッファの中のルートを指すポインター
```

公式のガイドは `monster` は `Monster*` で、バッファの**内側のどこか**を指していると、注意しています。ルートのオブジェクトのポインターはバッファの先頭のポインターとは違います。生成ヘッダーには `hp()`、`mana()` のようなアクセサーがあります。

```cpp
std::cout << "hp : " << monster->hp() << std::endl;                // 80
std::cout << "mana : " << monster->mana() << std::endl;            // 150。書かれていないので、デフォルト値
std::cout << "name : " << monster->name()->c_str() << std::endl;   // "MyMonster"
```

## FlatBufferBuilder

書き込みはすべて `flatbuffers::FlatBufferBuilder` が受け持ちます。生成コードの `Create…` 関数は中で `StartTable`、`AddElement`、`EndTable` のような下位の関数を呼ぶ便利関数です。ヘッダーのコメントは `Create` 関数群が、深さ優先の順に木を作って `Finish()` でバッファを仕上げると説明しています。

<svg class="fig flow" viewBox="0 0 660 190" role="img" aria-label="書き込みの順番：葉から根へ。バッファは末尾から先頭へ伸びる">
<defs><marker id="fbcpp1" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">書く順番は、葉から根へ（バッファは、後ろから前へ伸びる）</text>
<rect x="14" y="60" width="632" height="46" rx="6" fill="none" stroke="currentColor" stroke-width="1.5" stroke-dasharray="4 3"/>
<rect x="16" y="62" width="130" height="42" rx="5" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="81" y="83" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ルートのオフセット</text>
<rect x="148" y="62" width="130" height="42" rx="5" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="213" y="83" text-anchor="middle" dominant-baseline="central" style="font-weight:600">Monster</text>
<rect x="280" y="62" width="120" height="42" rx="5" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="340" y="83" text-anchor="middle" dominant-baseline="central" style="font-weight:600">weapons[]</text>
<rect x="402" y="62" width="120" height="42" rx="5" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="462" y="83" text-anchor="middle" dominant-baseline="central" style="font-weight:600">Weapon ×2</text>
<rect x="524" y="62" width="120" height="42" rx="5" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="584" y="83" text-anchor="middle" dominant-baseline="central" style="font-weight:600">"Sword" "Axe"</text>
<line x1="584" y1="136" x2="150" y2="136" stroke="currentColor" stroke-width="2" marker-end="url(#fbcpp1)"/>
<text x="360" y="128" text-anchor="middle" style="font-size:12px">作る順: 文字列 → Weapon → ベクター → Monster → Finish</text>
<text x="360" y="160" text-anchor="middle" style="font-size:12px">先に作ったものが、バッファの後ろに置かれ、親が前に置かれる（先頭に、ルートへの距離）</text>
</svg>

### 作る

```cpp
// 初期サイズ 1024 バイト。小さくても、足りなければ広がる
flatbuffers::FlatBufferBuilder builder(1024);
```

コンストラクターの引数は 4 つで、すべて省略できます（ヘッダーで確かめた）。

- `initial_size`（既定 1024）: 最初に確保するバイト数
- `allocator`（既定 `nullptr`）: 使うアロケーター。`nullptr` なら `DefaultAllocator`
- `own_allocator`（既定 `false`）: アロケーターを builder のものとして、一緒に解放するか
- `buffer_minalign`（既定は最大のスカラーの配置）: 再確保のときにバッファをこの境界に揃える。特別な配置の型を保存してしかも作った直後にバッファをそのまま読むときだけ要る

builder はコピーできません（コピー用の関数は `protected` で、定義がありません）。ムーブはできます。関数に渡すときは参照かポインターにします。

### 使い回す

```cpp
builder.Clear();   // 状態を初期化して、次のバッファを作れるようにする。確保した領域は残る
builder.Reset();   // Clear に加えて、バッファの領域を解放する
```

フレームごとにメッセージを作るような場面では、builder を 1 つ作っておいて、`Clear()` で使い回します。確保した領域が再利用されてメモリ確保の回数が減ります。builder を捨てるまでバッファの領域を保ちたくないときは、`Reset()` にします。

### バッファを取り出す

`Finish()` の後で次の関数が使えます（`Finish` の前に呼ぶと assert で止まります）。

```cpp
uint8_t* ptr = builder.GetBufferPointer();                   // バッファの先頭
flatbuffers::uoffset_t size = builder.GetSize();             // バイト数
flatbuffers::span<uint8_t> view = builder.GetBufferSpan();   // 先頭と長さを、1 つにした表示
size_t align = builder.GetBufferMinAlignment();              // 読むのに必要な、最小の配置
```

`GetBufferMinAlignment` は別のバッファの中に FlatBuffer を埋め込むときに使います。コピーせずにそのまま読めるように埋め込む位置をこの境界に揃えます（ヘッダーのコメント）。

builder の外にバッファの持ち主を移したいときは、`Release()` を使います。

```cpp
flatbuffers::DetachedBuffer buf = builder.Release();   // 領域の持ち主が、DetachedBuffer に移る
// buf.data() と buf.size() で中身を使える。builder は Clear された状態に戻る
```

`Release()` はバッファとアロケーターを持つ `DetachedBuffer` を返します。builder は自動で `Clear()` されて、使い回せます。コピーせずにバッファを別のスレッドや別のオブジェクトに渡したいときに便利です。`ReleaseRaw(size, offset)` は生のポインターで返す版です。確保した領域全体のサイズとその中で FlatBuffer が始まる位置を、引数で受け取ります。

### 書き込みの設定

```cpp
builder.ForceDefaults(true);   // デフォルト値と同じ値も、バッファに書く
builder.DedupVtables(false);   // 同じ形の vtable を、1 つにまとめない（既定は、まとめる）
```

`ForceDefaults(true)` にするとデフォルト値と同じ値も書かれるようになります。そうすれば `IsFieldPresent` で書かれたかどうかを調べられます。ただし、`= null` のオプションのスカラーは明示的に設定しない限り書かれません。バッファは大きくなります。

`DedupVtables` は同じ形の vtable を共有するかどうかです。既定は共有（`true`）でバッファが小さくなります。切る理由は普通はありません。

### サイズ付きのバッファ

```cpp
builder.FinishSizePrefixed(orc);   // 先頭に、残りのバイト数（4 バイト）が付く
```

`Finish` のかわりに `FinishSizePrefixed` を使うとバッファの先頭にサイズが付きます。ストリームに FlatBuffer を連続して流すときに区切りを分かりやすくします。このバッファは標準のバッファとは互換性がありません。`GetRoot` ではなく `GetSizePrefixedRoot` で読みます。サイズより後ろの値は全体が配置されていれば、境界に揃います。

```cpp
const Monster* m = GetSizePrefixedMonster(ptr);                      // 生成ヘッダーの関数
auto prefixed = flatbuffers::GetPrefixedSize<flatbuffers::uoffset_t>(ptr);        // サイズの値だけ
auto total = flatbuffers::GetSizePrefixedBufferLength<flatbuffers::uoffset_t>(ptr);   // 先頭の分を含めた全長
```

`GetPrefixedSize` は先頭の「残りのバイト数」だけを読みます。`GetSizePrefixedBufferLength` はそれに先頭の 4 バイトを足した全体のバイト数を返します。ストリームから 1 つ切り出すときは、後者の長さで切ります。

### ファイル識別子

```cpp
builder.Finish(orc, "MYFI");   // 4 文字の識別子を付ける。4 文字でないと assert
```

スキーマで `file_identifier` を宣言していれば `FinishMonsterBuffer` が、識別子を自動で付けます。読む側は `MonsterBufferHasIdentifier(buf)` のような関数で確かめます。汎用の `flatbuffers::BufferHasIdentifier(buf, "MYFI")` もあります。識別子はバッファのオフセット 4 から 7 に入ります。

## 文字列の作り方

`CreateString` にはいくつもの形があります。

```cpp
auto a = builder.CreateString("Sword");                  // const char*（ゼロ終端）
auto b = builder.CreateString("Sword", 5);               // ポインターと長さ（途中に 0 を含められる）
auto c = builder.CreateString(std::string("Sword"));     // std::string
auto d = builder.CreateString(std::string_view("Sword"));   // string_view（flatbuffers::string_view）
auto e = builder.CreateString(existing_fb_string);       // 別のバッファの String* をコピー
```

どの形も文字列をバッファにコピーして、`Offset<String>` を返します。同じ文字列を何度も `CreateString` で作ると、そのたびにコピーが増えます。

### CreateSharedString

```cpp
// 同じ内容の文字列は、バッファの中に 1 つしか作らない
auto n1 = builder.CreateSharedString("goblin");
auto n2 = builder.CreateSharedString("goblin");   // n1 と同じオフセットが返る
```

ヘッダーを読むと `CreateSharedString` は builder の中に文字列のプール（集合）を持ち、すでに同じ内容があればそのオフセットを返します。たくさんのモンスターが同じ種類名を持つようなデータで効きます。プールは `Clear()` でも消えます。

スキーマで文字列のフィールドに `shared` 属性を付けると、`CreateXxxDirect` と Object API の `Pack` が、`CreateSharedString` を使うようになります。

### CreateVectorOfStrings

```cpp
std::vector<std::string> names = {"A", "B", "C"};
auto v = builder.CreateVectorOfStrings(names);   // 文字列それぞれを作って、オフセットのベクターにする
```

## ベクターの作り方

### 数値のベクター

```cpp
uint8_t inv_data[] = {0, 1, 2, 3};
auto a = builder.CreateVector(inv_data, 4);             // 配列と要素数
auto b = builder.CreateVector(std::vector<int>{1, 2});  // std::vector
auto c = builder.CreateVector<int>({1, 2, 3});          // initializer_list
```

どれも中身がバッファにコピーされます。`std::vector<bool>` には専用の版があって `Vector<uint8_t>` を作ります。

### 生成関数から作る

```cpp
// i 番目の要素を返す関数から作る（i は 0 から size-1）
auto squares = builder.CreateVector<int>(5, [](size_t i) { return static_cast<int>(i * i); });
```

要素数と i から値を返す関数を渡すと中で一度 `std::vector` に集めてから書きます。関数に状態を渡す版（`CreateVector<T>(size, f, state)`）もあります。どちらも、途中の `std::vector` をヒープに確保します（ヘッダーに `FLATBUFFERS_GENERAL_HEAP_ALLOC_OK` の assert があります）。

### テーブルのベクター

```cpp
std::vector<flatbuffers::Offset<Weapon>> offsets;   // 先に作ったテーブルのオフセットを並べる
auto weapons = builder.CreateVector(offsets);       // 戻り値は Vector<Offset<Weapon>> のオフセット
```

### 構造体のベクター

```cpp
Vec3 points[] = {Vec3(1, 2, 3), Vec3(4, 5, 6)};
auto path1 = builder.CreateVectorOfStructs(points, 2);   // 配列と要素数

std::vector<Vec3> list = {Vec3(1, 2, 3)};
auto path2 = builder.CreateVectorOfStructs(list);        // std::vector
```

構造体の値がそのまま並んで書き込まれます。生成したくない構造体（`native_type`）を使っているときは `CreateVectorOfNativeStructs` が、変換しながら書きます。

### 中身を後で書くベクター

```cpp
uint8_t* out = nullptr;
auto v = builder.CreateUninitializedVector(1000, &out);   // 1000 要素の領域だけを確保する
std::memcpy(out, source, 1000);                           // 後から、好きなタイミングで中身を書く
```

`CreateUninitializedVector` はコピーを避けたいときに使います。ヘッダーのコメントは「返されたバッファのポインターに後でデータを書き込める」と説明します。確保した領域は書かないとゴミです。構造体用に `CreateUninitializedVectorOfStructs` もあります。

### ソート済みのベクター

```cpp
// key 属性つきのフィールドで並べ替えてから書く
auto sorted = builder.CreateVectorOfSortedTables(&offsets);
```

`CreateVectorOfSortedTables`（テーブル用）と `CreateVectorOfSortedStructs`（構造体用）は並べ替えてから書きます。あとで二分探索ができます。詳しくは後述の「マップのように使う」にあります。

### 型の変換つきのベクター

`CreateVectorScalarCast<T>(const U* v, size_t len)` は `U` の配列を `T` の要素のベクターに変換しながら書きます。たとえば、`int` の配列を `uint8_t` のベクターにするときです。

### 64 ビットのベクター

ヘッダーには `CreateVector64` と `CreateVectorOfStructs64` もあります。4 GB を超える大きなベクターのためのもので、64 ビットのオフセットを使います。公式のドキュメントはこの機能を解説していません。ここでも使い方の解説はしていません。

## テーブルを手で作る

生成された `Create…` 関数を使わずに `…Builder` を直接使うこともできます。フィールドを好きな順番で足せます。

```cpp
// 先に、子を作る（テーブルを開いた後には、文字列やベクターを作れない）
auto name = builder.CreateString("Orc");

MonsterBuilder mb(builder);   // StartTable が呼ばれる
mb.add_name(name);            // 好きな順で足してよい。デフォルト値と同じ値は、書かれない
mb.add_hp(300);
mb.add_color(Color_Red);
flatbuffers::Offset<Monster> orc = mb.Finish();   // EndTable で閉じて、vtable を作る

builder.Finish(orc);
```

`MonsterBuilder` のコンストラクターが `StartTable()` を呼び `Finish()` が `EndTable()` を呼んで、vtable を作ります。順番は足した順ではなくフィールドごとに vtable に入ります。生成された `CreateMonster` はこれらをすべて呼ぶ関数です。サンプルの生成ヘッダーで確かめると `CreateMonster` は、大きいフィールドから順に `add_` を呼んでいました（パディングを減らすためと考えられます）。引数にデフォルト値を渡せば書かれません。ほとんどの場合、`CreateMonster` で足ります。

`Required(table, field)` は必須のフィールドが書かれていることを書き込みの終わりに確かめる関数です。`required` 属性を付けたフィールドがあるテーブルでは、生成された `Finish` がこれを呼ぶと考えられます（サンプルの `monster.fbs` に `required` は無いので、生成コードでは確かめていません）。

## 読み出し

### ルートの取得

```cpp
const Monster* m1 = GetMonster(buf);          // 生成関数。ルートを const で取り出す
Monster* m2 = GetMutableMonster(buf);         // 変更できるポインター（サンプルの生成ヘッダーにある）
const Monster* m3 = flatbuffers::GetRoot<Monster>(buf);            // 汎用版
Monster* m4 = flatbuffers::GetMutableRoot<Monster>(buf);           // 汎用の変更版
```

どれもバッファの先頭の 4 バイト（ルートへのオフセット）を読んで、ポインターを計算するだけです。バッファの大きさを確認しません。そのため、信用できないバッファには先に `Verifier` を通します。

`GetBufferStartFromRootPointer(root)` は逆の変換でルートのポインターから、バッファの先頭を求めます。受け取った側がバッファを `delete` したいときに便利です。ヘッダーのコメントによるとルートの前の数個の 4 バイトの値を調べて、ルートを指す値を探します（識別子は ASCII 4 文字で、パディングは 0 なので見分けられます）。ルートでないポインターを渡すと assert で止まります。

### String

`flatbuffers::String` は `Vector<char>` の派生クラスです。

```cpp
const flatbuffers::String* s = monster->name();
const char* p = s->c_str();                    // ゼロ終端のポインター
std::string copy = s->str();                   // std::string にコピー
auto view = s->string_view();                  // コピーなしの参照（flatbuffers::string_view）
size_t len = s->size();                        // 文字数（バイト）。ゼロ終端は含まない
bool less = *s < *other;                       // 辞書順の比較
```

`name()` は書かれていなければ `nullptr` です。`c_str()` も `str()` も `nullptr` では使えません。ヘッダーには `nullptr` のときに空の文字列を返す便利関数もあります（`GetStringView` のような名前で、`string.h` の末尾にあります）。ここでは、関数名を確かめていません。

### Vector

```cpp
const auto* v = monster->weapons();
v->size();            // 要素数。empty() もある
v->Get(i);            // i 番目。範囲外は assert（Release では未定義）
(*v)[i];              // Get(i) と同じ（operator[]）
v->begin();           // イテレーター。範囲 for も使える
v->data();            // スカラーの先頭へのポインター（スカラーのときだけ）
v->GetEnum<Color>(i); // 列挙のベクターの要素を、列挙型で取り出す
v->GetAs<Weapon>(i);  // 共用体のベクターの要素を、型を指定して取り出す（型の検査なし）
v->GetAsString(i);    // 共用体のベクターの要素を、String として取り出す（型の検査なし）
```

`flatbuffers::make_span(*v)` でスカラーのベクターを `span` として扱えます（要素が、バッファの中で連続していて読める形の場合に限ります）。範囲外の添え字は assert で止まります。Release ビルドでは assert が消えるので、必ず自分で `i < v->size()` を確かめます。

### 値が書かれたかを調べる

```cpp
bool present = flatbuffers::IsFieldPresent(monster, Monster::VT_HP);   // 書かれているか
```

生成コードの `VT_HP` のような列挙値を渡します。デフォルト値と同じ値は書かれていないので、`false` になります（`ForceDefaults(true)` で作った場合を除く）。

### 列挙の名前

```cpp
const char* name = EnumNameColor(Color_Red);    // "Red"。範囲外の値には、"" が返る
const Color (&values)[3] = EnumValuesColor();   // すべての値の配列
const char* const* names = EnumNamesColor();    // 名前の配列（最後は nullptr）
int idx = flatbuffers::LookupEnum(names_array, "Red");   // 名前から値を探す。なければ -1
```

## 変更（--gen-mutable と mutate）

バッファの中の値をその場で書き換えられます。`--gen-mutable` で作った `mutate_` と `mutable_` の関数を使います。

```cpp
Monster* m = GetMutableMonster(buf);   // 変更できるルート

bool ok = m->mutate_hp(500);           // スカラーを書き換える。戻り値は、成功したか
m->mutable_pos()->mutate_x(10.0f);     // 構造体のフィールドを書き換える
m->mutable_inventory()->Mutate(0, 42); // ベクターの要素を書き換える
```

サンプルの生成ヘッダーを見ると、`mutate_hp` の本体は `SetField<int16_t>(VT_HP, _hp, 100)` です。ヘッダー（`table.h`）では次のように動いています。

- フィールドがバッファに書かれていれば、その場所に値を書いて `true` を返す
- 書かれていないとき（デフォルト値と同じ値で保存された場合）は、書き込む場所がない。このときは、新しい値がデフォルト値と同じなら `true`、違うなら `false` を返す

つまり、`false` は「書き込めなかった」の意味です。デフォルト値のまま保存されたフィールドに別の値は書き込めません。確実に書き換えたいフィールドはビルドのときに `ForceDefaults(true)` で作っておくかデフォルト値と違う値を書いておきます。

文字列とベクターの**長さ**はこの方法では変えられません。`Vector::Mutate` や `mutable_name()` が書き換えられるのは、中身だけです。サイズを変えるには後述のリフレクションのリサイズ（[Object API とリフレクション](flatbuffers-object-api.md)）か、バッファを作り直します。

## マップのように使う

FlatBuffers にマップ（辞書）はありません。ただ、ベクターと二分探索で同じ動きを実現できます。マップに入れ直さずにバッファから直接、速く検索できます。

1. テーブルのフィールドの 1 つに `key` 属性を付ける。例: `name:string (key);`。付けられるのは 1 つだけで、文字列かスカラーに限る
2. テーブルを普通に書き込んで、オフセットを配列かベクターに集める
3. `CreateVector` のかわりに `CreateVectorOfSortedTables` を呼ぶ。キーで並べ替えてから書き込む
4. 読むときは `Vector::Get` のかわりに `Vector::LookupByKey` を使う

```cpp
// スキーマ: table Monster { name:string (key); hp:short; }
std::vector<flatbuffers::Offset<Monster>> list;
list.push_back(CreateMonsterDirect(builder, "Fred", 100));
list.push_back(CreateMonsterDirect(builder, "Anna", 200));
auto sorted = builder.CreateVectorOfSortedTables(&list);   // name で並べ替えてから書く

// 読む側
const auto* v = root->monsters();             // Vector<Offset<Monster>>
const Monster* fred = v->LookupByKey("Fred"); // 二分探索。なければ nullptr
```

`LookupByKey` は二分探索です。速さは `std::map` に近くキャッシュの効き方で、より速いこともあります（公式の記述）。**並べ替えていないベクターでは見つかりません。** 並べ替えは書き込み側の責任です。`CreateVectorOfSortedTables` を使わずに手で作ったベクターに `LookupByKey` を使うと要素が見つからなくなります。ヘッダーを読むと並べ替えは `std::stable_sort` です。

## 構造体に直接アクセスする

読み出しは生成されたアクセサーを通ります。理由は 2 つです。バッファの中の数値はすべてのプラットフォームでリトルエンディアンです（ビッグエンディアンの機械では、アクセサーが入れ替えをします）。そして、バッファの中の配置が普通は分からないからです。

構造体は例外です。配置が決まっていてプラットフォームによって変わりません（スカラーは自分のサイズに、構造体は一番大きなメンバーに揃います）。そのため、構造体の配列のメモリを直接扱えます。`sizeof()` と `memcpy` が使えます。

```cpp
// 構造体のベクターを、そのまま描画 API に渡す（頂点バッファの例）
const auto* path = monster->path();   // Vector<const Vec3*>
const Vec3* first = path->Get(0);
size_t bytes = path->size() * sizeof(Vec3);   // 12 バイト × 要素数
// upload_to_gpu(first, bytes);   // 頂点バッファに、そのままコピーできる
```

構造体のメンバーのオフセットを求めたいときは、メンバーが構造体ならポインターの差で求められます。ハードコードしなくて済みます。OpenGL の `glVertexAttribPointer` のような API に構造体の配列をそのまま渡すときに便利です。

注意が 1 つあります。構造体はどのマシンでもリトルエンディアンのままです。このテクニックはビッグエンディアンの機械に出荷しないと確信できるときだけ使います。`assert(FLATBUFFERS_LITTLEENDIAN)` を入れておくのが無難です。

## 信用できないバッファを読む

生成されたアクセサーはオフセットを検査しません。そのぶん速いのですが壊れたバッファを読むと関係のないメモリを読んで、クラッシュします。自分が作ったファイルならこれで構いません。ネットワークで書き換えられている可能性のあるデータには、読む前に検証が要ります。

### Verifier

```cpp
flatbuffers::Verifier verifier(buf, len);        // 先頭と、バイト数
bool ok = VerifyMonsterBuffer(verifier);         // 生成関数。ルートの型ごとに作られる
```

`ok` が `true` ならバッファは安全に読めます。`Verifier` はすべてのオフセットとフィールドのサイズ、文字列のゼロ終端を調べて読み込みがバッファの内側に収まることを保証します。

自分で作ったデータでもデバッグビルドで検査を入れておくと途中で壊れた場合の保険になります。検証は無料ではありませんが全体を走査するより速いです（スカラーの中身に触れないため）。また、バッファがキャッシュに乗るので、実際の負荷は見積もりより小さいことがあります（公式の記述）。

### Options

サービス拒否攻撃（わざと深い入れ子や巨大な数のテーブルを作ったバッファ）の対策に、制限を指定できます。

```cpp
flatbuffers::Verifier::Options opts;
opts.max_depth = 32;              // 入れ子の最大の深さ（既定 64）
opts.max_tables = 100000;         // 検証するテーブルの最大数（既定 1000000）
opts.check_alignment = true;      // 配置を検査する（既定 true）
opts.check_nested_flatbuffers = true;   // 入れ子の FlatBuffer も検証する（既定 true）
opts.max_size = FLATBUFFERS_MAX_BUFFER_SIZE;   // バッファの最大サイズ
opts.assert = false;              // true なら、失敗した箇所で assert（デバッグ用）
flatbuffers::Verifier verifier(buf, len, opts);
```

以前の書き方（`Verifier(buf, len, 64, 1000000)`）も使えますが、ヘッダーが「非推奨。`Options` を使ってください」と書いています。公式のガイドは既定値（深さ 64、テーブル 1000000）はほとんどの用途で十分だと書いています。`opts.assert` とヘッダーの `FLATBUFFERS_DEBUG_VERIFICATION_FAILURE` の定義を併用すると、どこで検証が失敗したかをデバッガーで追えます。

サイズ付きのバッファは `VerifySizePrefixedMonsterBuffer` で検証します。ファイル識別子を調べるなら `verifier.VerifyBuffer<Monster>("MYFI")` のように識別子を渡します。

## テキスト（JSON）とスキーマの読み込み

生成ヘッダーを使うバイナリはオーバーヘッドがほとんどありません。それでもテキストを使いたい場面があります。ソース管理で差分を見たい。ユーザーにデータを簡単に触らせたい。すでに JSON のデータやツールがある、などです。スキーマを書けばそのデータをそのまま使えます（JSON の書き方は、[スキーマ言語（`.fbs`）](flatbuffers-schema.md)にあります）。JSON のデータもスキーマが互換のまま進化するなら前方・後方の互換性があります。

テキストを使う方法は 2 つあります。

### コンパイラーで変換する

こちらが公式のおすすめです。プログラムに新しいコードを足す必要がなく、バイナリで出荷できるので一番効率が良いです。短所は利用者に変換のひと手間が増えることです。自動化できることもあります。

```sh
flatc -b myschema.fbs mydata.json
```

`mydata_wire.bin` ができて前と同じように読み込めます。

### プログラムの中で読み込む

一番柔軟です。たとえば、テキストとバイナリの両方を探して、バイナリがなければテキストから作り直すといったこともできます。この方法は C++ か JNI 経由の Java だけが使えます。`flatbuffers/idl.h` をインクルードして `idl_parser.cpp` などをリンクします（前のページのビルドの説明）。

```cpp
#include "flatbuffers/idl.h"
#include "flatbuffers/util.h"
#include "monster_generated.h"

// 公式の samples/sample_text.cpp に沿って書いた（コンパイルしていない）
std::string schemafile, jsonfile;
bool ok = flatbuffers::LoadFile("samples/monster.fbs", false, &schemafile) &&   // false: テキストモード
          flatbuffers::LoadFile("samples/monsterdata.json", false, &jsonfile);
if (!ok) { /* 読み込み失敗 */ }

flatbuffers::Parser parser;
const char* include_directories[] = {"samples", nullptr};   // include の探すパス（nullptr で終わる）

// スキーマを先に読む。続けて、同じパーサーで JSON を読む
ok = parser.Parse(schemafile.c_str(), include_directories) &&
     parser.Parse(jsonfile.c_str(), include_directories);
// ここで、parser.builder_ の中に、JSON から作ったバイナリが入っている

std::string text;
if (GenText(parser, parser.builder_.GetBufferPointer(), &text)) {
  // 変換に失敗した（公式のサンプルは、true が失敗の戻り値として扱っている）
}
```

`LoadFile()` は `flatbuffers/util.h` の便利関数です。`Parser` は複数のファイルを順に読めます。後のファイルは前のファイルの定義を参照できます。普通は、先にスキーマを次に 1 つ以上の JSON を読みます。`Parse` の第 2 引数にヌル終端のインクルードパスの配列を渡せます。指定しないと `include` 文はカレントフォルダーから探します。

エラーがあると `Parse` は `false` を返し `Parser::error_` に行番号つきの読みやすいエラーが入ります。ファイルの作り手に見せるメッセージです。

JSON を読むたびに `Parser::builder_`（`FlatBufferBuilder`）にそのファイルのバイナリができます。前に説明したとおりの方法で読みます。公式のサンプルは `samples/sample_text.cpp` です。

## スレッド

バッファを読むのはスレッドセーフです。元のバッファの外のメモリには触れずすべてが読み取り専用（const）だからです。ロックは要りません。

バッファを作るのはスレッドセーフではありません。作成に関する状態はすべて `FlatBufferBuilder` の中にありその外のメモリには触れません。スレッドごとに別の builder を使うのが、推奨です。共有する場合は自分でロックで包みます。1 つのバッファを複数スレッドで作る場面はまれで、ロックのコストが大きいと考えて、自動の仕組みを用意していません（公式の記述）。

## 共用体の発展的な機能

C++ の実装は共用体のベクターに対応しています。`[T]` の `T` がテーブルではなく、共用体の型です。また、共用体にテーブルのほかに構造体と文字列を入れられます。例は `tests/union_vector` と `test.cpp` の `UnionVectorTest` にあります。

スカラーを入れたいときは構造体で包みます。これらの機能はほかの言語に移植されていないので使うとほかの言語でバッファを読めなくなります。`flatc` がこのスキーマのコード生成を拒否します。「テーブルで包む」手間を減らせる機能です。

## 解析の深さの制限

スキーマや JSON のパーサーは再帰で動くので、スタックオーバーフローを防ぐための深さの制限があります。入れ子の宣言と入れ子の JSON のオブジェクトの数が、上限を超えるとエラーです。既定は 64 です。`FLATBUFFERS_MAX_PARSING_DEPTH` で変えられます（CMake の設定は、[`flatc` と生成コード](flatbuffers-flatc.md)）。

## C ロケールとの関係

スキーマの文法は識別子や数値、予約語に ASCII の文字だけを使います。実装の中には C ロケールに依存する関数（`strtod()` や `strtof()` など）があります。ライブラリは小数点の記号が `.` であることを前提にしています。ほかの記号（たとえば `,`）にすると、互換性が壊れてスキーマや JSON のパースでエラーになることがあります。

C のロケールはアプリケーション全体で 1 つのグローバルな資源です。最近のコンパイラーとプラットフォームには、ロケールに依存しない関数（`strtof_l`、`strtod_l`、`strtoll_l`、`strtoull_l`）があります。これらはグローバルなロケールのかわりに指定したロケールを使います。POSIX-2008 の関数ですが、C / C++ の標準ライブラリではないので、ない環境もあります。FlatBuffers は設定とコンパイルのときにこれらの関数を探します。

- CMake の `CMakeLists.txt`: `<stdlib.h>` に `strtol_l` と `strtod_l` があるかを調べる
- コンパイル時の `include/base.h`: MSVC なら `_MSC_VER >= 1900`（MSVC2012 以上）、GCC / Clang なら `_XOPEN_SOURCE>=700`（POSIX-2008）を確かめる

見つかると `FLATBUFFERS_LOCALE_INDEPENDENT` が `0` か `1` に設定されます。この検出を止めたいなら CMake に `-DFLATBUFFERS_LOCALE_INDEPENDENT={0|1}` を渡すかマクロを先に定義します。特定のロケールとの互換性は環境変数 `FLATBUFFERS_TEST_LOCALE` を付けて、テストを動かして確かめられます。

```sh
FLATBUFFERS_TEST_LOCALE="" ./flattests
FLATBUFFERS_TEST_LOCALE="ru_RU.CP1251" ./flattests
```

## 浮動小数点数の扱い

ライブラリは C++ のコンパイラーと CPU が、`IEEE-754` の浮動小数点数に互換だと仮定します。`fast-math` や `/fp:fast` が有効だとスキーマと JSON のパーサーが、失敗することがあります。

### 16 進と特殊な値

スキーマと JSON には 16 進の浮動小数点数や特殊な値（`NaN`、`Inf`）を書けます。パーサーは `strtof` と `strtod` を使って読みます。コンパイラーがこれらのリテラルに対応しているかをコードで検出して、条件が整うと `FLATBUFFERS_HAS_NEW_STRTOD` を `1` にします。1 未満だと 16 進や特殊な値のリテラルを使ったスキーマは使えません。

### NaN の比較

`NaN` は未定義か表せない値を表す特殊な値です。`IEEE-754` には quiet NaN と signaling NaN があります。規格では `NaN` との比較は自分自身と比べても、常に「順序がない」結果になります。そのため、`NaN` を含むオブジェクトは自分自身とも等しくなりません。

FlatBuffers のスカラーは、デフォルト値のときバッファに保存されずコードで生成されます。デフォルト値が `NaN` のスカラーはこの動きと相性が悪いです。`NaN` のデフォルト値が多いスキーマでは、順序のある比較（`NaN == NaN` が `true`）に置き換えられます。有効にするにはプログラムのコンパイルのときに `FLATBUFFERS_NAN_DEFAULTS` を定義します。この計算は GCC か Clang ならとても安いです。コンパイル時に `isnan` を調べられるからです。MSVC にはその実装がありません。

## gRPC

FlatBuffers の gRPC の使い方を理解するには、FlatBuffers（シリアライズ形式として）と gRPC の使い方にあらかじめ慣れておく必要があります。例は `grpc/samples/greeter` にあります。

### スキーマ

```c title="grpc/samples/greeter/greeter.fbs"
table HelloReply {
  message:string;
}

table HelloRequest {
  name:string;
}

table ManyHellosRequest {
  name:string;
  num_greetings:int;
}

rpc_service Greeter {
  SayHello(HelloRequest):HelloReply;
  SayManyHellos(ManyHellosRequest):HelloReply (streaming: "server");
}
```

`flatc` を `--grpc` つきで動かすと `greeter_generated.h` のほかに `greeter.grpc.fb.h` と `greeter.grpc.fb.cc` が作られます。`SayManyHellos` の `(streaming: "server")` はサーバーが複数の応答を返すストリームです。

### サーバー

サーバーのコードは公式のサンプルを短くして載せます。

```cpp
class GreeterServiceImpl final : public Greeter::Service {
  virtual grpc::Status SayHello(
      grpc::ServerContext* context,
      const flatbuffers::grpc::Message<HelloRequest>* request_msg,
      flatbuffers::grpc::Message<HelloReply>* response_msg) override {
    flatbuffers::grpc::MessageBuilder mb_;

    // GetRoot で、メッセージを「パース」する（検証は、既定で済んでいる）
    const HelloRequest* request = request_msg->GetRoot();

    // フィールドは、普通の FlatBuffers と同じように読む
    const std::string& name = request->name()->str();

    // MessageBuilder は、gRPC へのバッファの受け渡しに効率の良い、
    // 専用のアロケーターを持つ FlatBufferBuilder。使い方は、普通と同じ
    auto msg_offset = mb_.CreateString("Hello, " + name);
    auto hello_offset = CreateHelloReply(mb_, msg_offset);
    mb_.Finish(hello_offset);

    // ReleaseMessage で、メッセージを builder から切り離し、gRPC に渡す
    *response_msg = mb_.ReleaseMessage<HelloReply>();
    assert(response_msg->Verify());

    return grpc::Status::OK;
  }
  // ...（SayManyHellos は省略）
  flatbuffers::grpc::MessageBuilder mb_;
};
```

メッセージの型は `flatbuffers::grpc::Message<T>` です。サーバーは `GetRoot()` でルートを取り出します。コメントによれば検証は既定で行われます。応答は `flatbuffers::grpc::MessageBuilder` で作ります。`ReleaseMessage<T>()` が builder のバッファを gRPC に切り離して渡します。

### クライアント

```cpp
class GreeterClient {
 public:
  GreeterClient(std::shared_ptr<grpc::Channel> channel)
      : stub_(Greeter::NewStub(channel)) {}   // チャンネルから、スタブを作る

  std::string SayHello(const std::string& name) {
    flatbuffers::grpc::MessageBuilder mb;               // 要求を作る
    auto name_offset = mb.CreateString(name);
    auto request_offset = CreateHelloRequest(mb, name_offset);
    mb.Finish(request_offset);
    auto request_msg = mb.ReleaseMessage<HelloRequest>();   // gRPC に渡せる形にする

    flatbuffers::grpc::Message<HelloReply> response_msg;    // 応答の受け皿
    grpc::ClientContext context;

    auto status = stub_->SayHello(&context, request_msg, &response_msg);
    if (status.ok()) {
      const HelloReply* response = response_msg.GetRoot();
      return response->message()->str();                    // 応答を読む
    } else {
      return "RPC failed";
    }
  }
  // ...（ストリームの SayManyHellos は省略）
 private:
  std::unique_ptr<Greeter::Stub> stub_;
};
```

ストリームを読む場合はスタブの `SayManyHellos` が返すストリームから、`Read(&response_msg)` を繰り返し呼び最後に `Finish()` で状態を得ます（公式のクライアントのコードで確かめました）。gRPC 自体の準備（インストール、`grpcpp` のリンク）は解説していません。

## ゲームでの使いどころ

**ロード時間の短縮。** ステージのデータをファイルから `GetMonster` で読むだけなので、ロード画面で CPU を使うのは、ファイル I/O と Verifier です。Verifier はデバッグビルドやユーザーが触れるファイルだけに使います。

**頂点データのような配列。** 構造体のベクターはそのまま GPU のバッファにコピーできます。メッシュの頂点やパーティクルの初期値を FlatBuffers に入れる使い方です。

**辞書の代わりに `key`。** アイテムの ID から検索したいデータは、ソート済みのベクターにして `LookupByKey` で引きます。読み込みのときに `std::map` を作らなくて済みます。

**ツールでの JSON。** エディターでは `Parser` で JSON を直接読んで、すぐに試せるようにします。製品版にはバイナリだけを入れます。

## よくあるミス

??? failure "`CreateString` や `CreateVector` をテーブルを開いたまま呼ぶ"
    `MonsterBuilder` を作った後に `builder.CreateString` を呼ぶと `NotNested()` の assert で止まります。子は親の `MonsterBuilder` を作る前に全部作っておきます。

??? failure "`LookupByKey` が見つからない"
    ベクターがキーで並べ替えられていません。`CreateVectorOfSortedTables` を使うか自分で並べてから書きます。並べ替えていないベクターでは `LookupByKey` は見つかるはずの要素を見落とします。

??? failure "`mutate_` が `false` を返して、値が変わらない"
    デフォルト値と同じ値で保存されていたフィールドには、書き込む場所がありません。デフォルト値と違う値を書こうとすると、`false` になります。`ForceDefaults(true)` で作っておくかスキーマの設計を変えます。

??? failure "Verifier を通したのに、`name()` がクラッシュする"
    `Verifier` はバッファが壊れていないことを保証しますが、必須でないフィールドが書かれていることは保証しません。`nullptr` の検査は必要です。書かれているべきフィールドには `required` 属性を付けます。

??? failure "サイズ付きのバッファを `GetRoot` で読む"
    先頭の 4 バイトをルートへのオフセットとして読んでしまいます。サイズ付きのバッファは `GetSizePrefixedRoot` と `VerifySizePrefixedBuffer` を使います。

??? failure "`builder` を複数のスレッドで同時に使う"
    書き込みはスレッドセーフではありません。スレッドごとに builder を 1 つずつ持ちます。

??? failure "`CreateSharedString` した後に `Clear()` を呼ばずに別のバッファを作る"
    文字列のプールが前のバッファのオフセットを持ったままです。バッファを作り直すときは `Clear()` か新しい builder を使います（`Clear()` は、プールも消します）。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 書くのは `FlatBufferBuilder`。葉から根へ。`Clear()` で使い回す
    - [x] 文字列を繰り返すなら `CreateSharedString`。`Create…Direct` で手間を減らす
    - [x] `LookupByKey` は `CreateVectorOfSortedTables` で並べたベクターだけで使える
    - [x] 信用できないバッファは、`Verifier`（`Options` で深さと数を制限）に通す
    - [x] `mutate_` は書かれているフィールドにだけ効く。長さは変えられない
    - [x] JSON は `flatc` で変換するのが基本。実行時に読むなら `Parser`
    - [x] 読むのはスレッドセーフ。builder は共有しない

## 参考資料

読んだ範囲は公式の C++ ガイド（`docs/source/languages/cpp.md`）の全体と `include/flatbuffers` の `flatbuffer_builder.h`、`verifier.h`、`vector.h`、`string.h`、`table.h`、`flatbuffers.h`、`base.h`、`samples/sample_text.cpp`、`samples/monster_generated.h`、gRPC の `greeter.fbs`、`server.cpp`、`client.cpp` です。`util.h` と `idl.h` は関数名の確認にとどめました。`string.h` の `nullptr` のときに空の文字列を返す便利関数の名前、ヘッダーの `Offset64` と `Vector64` の仕組みは解説していません。`grpc` の導入手順も解説していません。コードはすべてコンパイルしていません。

- Google, "C++ Guide", <https://flatbuffers.dev/languages/cpp/>
- Google, "FlatBuffers C++ library", <https://github.com/google/flatbuffers/tree/master/include/flatbuffers>
- Google, "gRPC greeter sample", <https://github.com/google/flatbuffers/tree/master/grpc/samples/greeter>

## 関連ページ

- [FlatBuffers（バイナリ・ゼロコピー）](flatbuffers.md)
- [スキーマ言語（`.fbs`）](flatbuffers-schema.md)
- [`flatc` と生成コード](flatbuffers-flatc.md)
- [Object API とリフレクション](flatbuffers-object-api.md)
- [スキーマの進化とバイナリ形式](flatbuffers-evolution.md)
- [FlexBuffers](flexbuffers.md)
