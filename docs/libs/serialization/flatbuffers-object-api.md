---
title: FlatBuffers Object API とリフレクション（native 型・Reflection・Mini Reflection）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# FlatBuffers Object API とリフレクション（native 型・Reflection・Mini Reflection）

<div class="page-badges" markdown>
<span class="ver ver-11">C++11〜</span>
`flatc --gen-object-api --reflect-names`
</div>

FlatBuffers の基本の API は、メモリを使わないことを最優先にしています。そのかわり書くときは葉から根の順にすべてを作らなければなりません。読み出したデータは読み取り専用で、変更もしにくくなります。エディターのツールや起動時に 1 回だけ読む設定のように速さより使いやすさが大事な場面では、普通の C++ のオブジェクトとして、データをいじりたくなります。

そこで用意されているのが**Object API** です。バッファを `std::string` や `std::vector` を持つ C++ のオブジェクトに展開して（unpack）、書き換えてからバッファに詰め直します（pack）。もう 1 つは**リフレクション**です。スキーマの形を実行時に読んで、型を知らないバッファでもフィールドを調べたり書き換えたりできます。

このページは公式の C++ ガイドの Object API とリフレクションの節に、`native_*` 属性、中間表現のページ、リフレクションのヘッダーとスキーマ、サンプルの生成ヘッダーを足して、まとめたものです。Object API の生成コードの形は、`samples/monster_generated.h`（25.12.19）で確かめました。コードはコンパイルして確かめていません。

!!! tip "ポイント"
    - **Object API は、ツールや設定のための API。** 展開のたびにメモリ確保が起きるので、毎フレーム使う用途には基本の API を使う。
    - **`--gen-object-api` を付けて生成する。** テーブルごとに `MonsterT` のようなクラスができる。
    - **展開は `UnPack`、詰め直しは `Pack`。** どちらも生成コードにある。
    - **`native_type` で自分の型を使える。** `Vec3` のかわりに自分の `Vector3` クラスを使うといった置き換えができる。
    - **リフレクションは実行時にスキーマ（`.bfbs`）を読む。** 型を知らないバッファを調べるときや変更するときに使う。
    - **Mini Reflection は、生成コードに型の表を埋め込む。** バッファを JSON 風の文字列にするだけならこちらが軽い。

## Object API

### 生成と基本の使い方

`flatc` に `--gen-object-api` を付けて生成します。

```sh
flatc --cpp --gen-object-api monster.fbs
```

テーブルごとに `Monster` に対して `MonsterT` というクラスが作られます。サンプルの生成ヘッダーでは次の形です。

```cpp
// 生成されたクラス（samples/monster_generated.h から抜粋）
struct MonsterT : public ::flatbuffers::NativeTable {
  typedef Monster TableType;
  std::unique_ptr<MyGame::Sample::Vec3> pos{};        // 構造体は、null があるので unique_ptr
  int16_t mana = 150;                                 // デフォルト値が、初期値に入る
  int16_t hp = 100;
  std::string name{};                                 // 文字列は std::string
  std::vector<uint8_t> inventory{};                   // ベクターは std::vector
  MyGame::Sample::Color color = MyGame::Sample::Color_Blue;
  std::vector<std::unique_ptr<MyGame::Sample::WeaponT>> weapons{};   // テーブルは unique_ptr
  MyGame::Sample::EquipmentUnion equipped{};          // 共用体は、専用のクラス
  std::vector<MyGame::Sample::Vec3> path{};           // 構造体のベクターは、そのまま
  // ... コピーとムーブのコンストラクター
};
```

使い方は次のとおりです（公式のガイドの例を書き直しました）。

```cpp
MonsterT monsterobj;   // 生成されたクラス

// バッファから、オブジェクトに展開する
GetMonster(flatbuffer)->UnPackTo(&monsterobj);

// C++ のクラスのように、直接読み書きできる
std::cout << monsterobj.name;   // これは、std::string
monsterobj.name = "Bob";        // 名前を変える

// 新しいバッファに、詰め直す
flatbuffers::FlatBufferBuilder fbb;
fbb.Finish(Monster::Pack(fbb, &monsterobj));
```

`UnPackTo(&obj)` は既存のオブジェクトに展開します。新しいオブジェクトを `new` で作って返す `UnPack()` もあります。生成ヘッダーには `unique_ptr` を返す `UnPackMonster(buf)` のような関数もあります。

```cpp
std::unique_ptr<MonsterT> obj = UnPackMonster(buf);      // バッファから、直接展開
MonsterT* raw = GetMonster(buf)->UnPack();               // new で作って返す（持ち主は呼び出し側）
```

`Monster::Pack(fbb, &obj)` は静的関数でオブジェクトからバッファのテーブルを書いて、`Offset<Monster>` を返します。さらに、`CreateMonster(fbb, &obj)` というオブジェクトを受け取るオーバーロードも作られます。

### ほかのオプション

Object API に関する、`flatc` のオプションがあります（全部の一覧は、[`flatc` と生成コード](flatbuffers-flatc.md)にあります）。

- `--gen-compare`: Object API の型に `operator==` を作る。2 つのオブジェクトが同じ中身かを比較できる
- `--no-cpp-direct-copy`: 直接コピーのメソッドを作らない
- `--object-prefix` / `--object-suffix`: クラス名の接頭辞・接尾辞を変える。既定は接尾辞の `T`
- `--force-empty`: 書き込むとき文字列とベクターを `null` ではなく、空にする
- `--force-empty-vectors`: ベクターだけを `null` ではなく空にする

### 共用体を扱う

共用体は生成されたクラス（サンプルの `EquipmentUnion`）で扱います。クラスは型の列挙と値のポインターを持ちます。

```cpp
MonsterT monster;

WeaponT sword;
sword.name = "Sword";
sword.damage = 3;

monster.equipped.Set(std::move(sword));   // 型を自動で判定して、値を持つ。型は Equipment_Weapon になる

if (WeaponT* w = monster.equipped.AsWeapon()) {   // 型が違えば nullptr
  w->damage = 5;
}
monster.equipped.Reset();   // 持っている値を消して、NONE に戻す
```

`Set` はテンプレートで値の型から列挙値を決めて、ヒープに値を作ります。`Reset` は型の列挙に応じて値を `delete` します。デストラクターが `Reset` を呼ぶので、リークしません（生成コードの `~EquipmentUnion() { Reset(); }`）。

### ポインターの型を選ぶ

Object API は既定では `std::unique_ptr` で、オブジェクトの木を作ります。これはグローバルにもフィールドごとにも変えられます。

- グローバル: `flatc --cpp-ptr-type T`
- フィールドごと: スキーマの `cpp_ptr_type` 属性

`T` には任意のスマートポインター（`my_ptr<T>` の形）か `naked`（`T*` の生のポインター）を指定できます。生のポインターはメモリを管理してくれないので、寿命の管理を自分でする必要があります。`--cpp-ptr-type` で指定した型をフィールドの属性から参照するには、`cpp_ptr_type: "default_ptr_type"` と書きます。

```c
table Level {
  boss:Monster (cpp_ptr_type: "std::shared_ptr");   // このフィールドだけ shared_ptr
}
```

### 文字列の型を選ぶ

文字列は既定で `std::string` になります。変更はグローバルな `--cpp-str-type`、またはフィールドごとの `cpp_str_type` 属性で行います。

型には `T::c_str()`、`T::length()`、`T::empty()` が要ります。さらに、`std::string` から作れなければなりません。既定の動きは `std::string` を 1 つ作って、それで独自の文字列型を初期化します。そのため、ゼロコピーや効率の良い作成の邪魔になります。`--cpp-str-flex-ctor`（またはフィールドの `cpp_str_flex_ctor` 属性）を使うと動きが変わります。独自の文字列型を FlatBuffers の文字列のポインターと長さから、直接作ります。

```cpp
// cpp_str_flex_ctor を使うときに、独自の文字列クラスに要るコンストラクター
class custom_str_class {
 public:
  custom_str_class(const char* data, size_t size);   // ヌル終端は、保証されていない
  const char* c_str() const;
  size_t length() const;
  bool empty() const;
};
```

公式は文字の配列がヌル終端であることを保証しないと注意しています。必ず渡された長さで文字列の終わりを決めます。

### `native_*` の属性

Object API のためにいくつかの属性があります。

#### `native_inline`（フィールド）

FlatBuffers のテーブルと構造体は、バッファの中にあるかないかどちらもあり得ます。そのため、Object API のクラスではポインター（`std::unique_ptr`）で表すのが基本です（`null` を表せるため）。この属性を付けるとメンバーが、ポインターで包まず型そのものになります。

#### `native_default("値")`（フィールド）

`native_inline` を付けたメンバーでコンストラクターの初期化リストにそのまま書かれる値を指定します。

#### `native_custom_alloc("アロケーター")`（テーブル・構造体）

Object API でバッファを展開するときに作られる、ネイティブなテーブル（`MonsterT` など）を独自のアロケーターで確保します。そのテーブルの中の `std::vector` も同じアロケーターを使います。プールから確保するなどで展開を速くできます。

```c
table mytable (native_custom_alloc: "custom_allocator") {
  // ...
}
```

アロケーターは `flatbuffers.h` をインクルードする前に定義しておきます。公式の例です。

```cpp
template <typename T> struct custom_allocator : public std::allocator<T> {
  typedef T* pointer;

  template <class U>
  struct rebind {
    typedef custom_allocator<U> other;     // 別の型の要素用に、再束縛する
  };

  pointer allocate(const std::size_t n) {
    return std::allocator<T>::allocate(n);         // ここに、独自の確保を書く
  }

  void deallocate(T* ptr, std::size_t n) {
    return std::allocator<T>::deallocate(ptr, n);  // 確保と対になる解放
  }

  custom_allocator() throw() {}

  template <class U>
  custom_allocator(const custom_allocator<U>&) throw() {}
};
```

#### `native_type("型")`（構造体）

ある構造体により都合の良い C++ の型があるときに使います。たとえば、次のスキーマです。

```c
struct Vec2 {
  x: float;
  y: float;
}
```

Object API は既定では次のクラスを作ります。

```cpp
struct Vec2T : flatbuffers::NativeTable {
  float x;
  float y;
};
```

けれど足し算や長さを持つ自分のクラスを使いたいことがあります。

```cpp
struct vector2 {
  float x = 0, y = 0;
  vector2 operator+(vector2 rhs) const { /* ... */ }
  vector2 operator-(vector2 rhs) const { /* ... */ }
  float length() const { /* ... */ }
};
```

スキーマで `struct Vec2 (native_type: "vector2") { ... }` と書くと生成コードは、Object API のすべての場所で、`Vec2T` のかわりに `vector2` を使います。FlatBuffers は `vector2` を知らないので、変換する関数を利用者が用意します。

```cpp
namespace flatbuffers {
  Vec2 Pack(const vector2& obj);     // 自分の型から、生成された構造体へ
  vector2 UnPack(const Vec2& obj);   // 生成された構造体から、自分の型へ
}
```

#### `native_type_pack_name("名前")`（`native_type` を付けた構造体）

同じ `native_type` を複数の構造体で使いたいとき（たとえば、精度が違うもの）は `Pack` と `UnPack` の関数名が重なって、コンパイルエラーになります。この属性は名前を足して関数名を一意にします。`native_type_pack_name("Vec2")` なら次の関数が必要です。

```cpp
namespace flatbuffers {
  Vec2 PackVec2(const vector2& obj);
  vector2 UnPackVec2(const Vec2& obj);
}
```

#### `native_type("型")`（テーブル）

テーブルもネイティブな型で表せます。

```c
table Matrix (native_type: "NativeMatrix") {
  rows: int32;
  columns: int32;
  values: [float];
}
```

対応する C++ のクラスを利用者が用意します（`class NativeMatrix { ... };`）。このとき、コンパイラーは次の宣言を作ります。対応する定義は利用者が書いて、リンクします。

```cpp
struct Matrix FLATBUFFERS_FINAL_CLASS : private ::flatbuffers::Table {
  // ...
  static ::flatbuffers::Offset<Matrix> Pack(
      ::flatbuffers::FlatBufferBuilder& _fbb,
      const NativeMatrix* _o,
      const ::flatbuffers::rehasher_function_t* _rehasher = nullptr);

  void UnPackTo(
      NativeMatrix* _o,
      const ::flatbuffers::resolver_function_t* _resolver = nullptr) const;
};
```

#### `native_include("パス")`（ファイル全体）

`native_type` は FlatBuffers が知らない型を持ち込みます。そのため、生成コードに外部のヘッダーの `include` を足す必要が出てきます。この属性は生成コードの先頭に指定したパスを直接 `#include` する行を足します。

#### `force_align`

この属性は Object API では、効かないことがあります。`new` で使うアロケーターの配置に依存するからです（スキーマ側の説明は、[スキーマ言語（`.fbs`）](flatbuffers-schema.md)にあります）。

### 外部参照

Object API には複数の独立した FlatBuffers を読み込んで、お互いのオブジェクトをハッシュで参照させる機能があります。ハッシュは Object API では、型つきのポインターに変わります。

設定の手順は次のとおりです。

1. 参照される側のオブジェクトに文字列ハッシュのフィールドを持たせる（スキーマの `hash` 属性）
2. 参照する側に同じハッシュのフィールドを置く。さらに、指す先の C++ の型を `cpp_type` 属性で書く（任意の C++ の型でよく、`*` が付いたポインターになる）
3. JSON などバッファを作る方法で、同じ文字列（かハッシュ）を書く
4. `UnPack`（または `Create`）を呼ぶときハッシュからオブジェクトを引く関数を渡す

```cpp
// ヘッダーの定義（flatbuffers.h）
typedef uint64_t hash_value_t;
typedef std::function<void(void** pointer_adr, hash_value_t hash)> resolver_function_t;   // ハッシュ → ポインター
typedef std::function<hash_value_t(void* pointer)> rehasher_function_t;                   // ポインター → ハッシュ
```

`resolver_function_t` が受け取る `pointer_adr` は `cpp_type` で指定した型のフィールドのアドレスです。値は最初は `null` です。必要になるまで解決を遅らせる遅延束縛の実装もできます。書き戻すときは逆の `rehasher_function_t` がポインターからハッシュを作ります。この機能は公式のガイドの記述を読んだだけで、動かしていません。

## リフレクション

### 仕組み

FlatBuffers のリフレクションは、実験的な機能だと公式が書いています。バッファの形を知らなくてもデータを読んだり書いたりできます。文字列やベクターのサイズをその場で変えることもできます。

仕組みはよくできています。スキーマを表すための FlatBuffers のスキーマが、`reflection/reflection.fbs` にあります。`flatc` はパースしたスキーマをそのスキーマに従うバイナリとして書き出せます（`.bfbs`）。実行時にこのバイナリを読み込めば、対応する任意のバッファを形を知らなくても、たどれます。どんなフィールドがあるかを調べて、読み書きできます。

```sh
flatc -b --schema monster.fbs   # monster.bfbs ができる
```

### reflection.fbs の中身

`reflection.fbs` のテーブルを使う順に説明します。

- **Schema**: ルートのテーブル。`objects`（テーブルと構造体） / `enums`（列挙と共用体） / `root_table`（ルートの型） / `file_ident` / `file_ext` / `services` / `advanced_features` を持つ。ファイル識別子は `"BFBS"` / 拡張子は `bfbs`
- **Object**: テーブルか構造体を表す。名前 / `fields` / `is_struct` / `minalign` / `bytesize`（構造体のサイズ） / `attributes` / `documentation` を持つ
- **Field**: フィールドを表す。名前 / `type` / `id` / `offset`（テーブルでは vtable の位置 / 構造体では構造体の中の位置） / `default_integer` / `default_real` / `deprecated` / `required` / `key` / `optional` / `padding`（構造体の後ろに足されるパディング） / `offset64` を持つ
- **Type**: `base_type`（`Bool` / `Int` / `String` / `Vector` / `Obj` / `Union` などの列挙） / `element`（ベクターか配列の要素の型） / `index`（`Obj` のとき `objects` の位置 / 列挙のときは `enums` の位置） / `fixed_length`（配列の長さ） / `base_size` / `element_size`
- **Enum / EnumVal**: 列挙とその値。`is_union`、`underlying_type`、値ごとの `name` と `value`
- **Service / RPCCall**: RPC の宣言
- **KeyValue**: 属性のキーと値の組

`AdvancedFeatures` は新しいスキーマの機能を古いコード生成が扱えないときの目印です。値は `AdvancedArrayFeatures` `AdvancedUnionFeatures` `OptionalScalars` `DefaultVectorsAndStrings` の 4 つで `Schema.advanced_features` に入ります。コード生成のツールは知らない値があれば、エラーにしなければなりません。

### 読み込みの流れ

```cpp
#include "flatbuffers/reflection.h"
#include "flatbuffers/util.h"

// 公式の reflection.h を読んで書いた例（コンパイルしていない）
std::string bfbs;
flatbuffers::LoadFile("monster.bfbs", true, &bfbs);   // true: バイナリで読む

// bfbs が壊れていないかを調べる（reflection_generated.h の関数）
flatbuffers::Verifier schema_verifier(
    reinterpret_cast<const uint8_t*>(bfbs.data()), bfbs.size());
if (!reflection::VerifySchemaBuffer(schema_verifier)) { /* 不正な .bfbs */ }

const reflection::Schema& schema = *reflection::GetSchema(bfbs.data());   // スキーマの本体
const reflection::Object& root_def = *schema.root_table();                // ルートの型の定義
```

`reflection::GetSchema` と `VerifySchemaBuffer` は `reflection.fbs` を `flatc` で生成したコードの関数です（`root_type Schema` なので、`GetMonster` と同じ命名規則で作られます）。この 2 つの関数名は規則からの推定で、ヘッダーでは確かめていません。

### 読む

```cpp
// モンスターのバッファ（型は、コンパイル時には使わない）
const flatbuffers::Table* root = flatbuffers::GetAnyRoot(buf);   // 型なしのルート

// フィールドの定義を、名前で探す
const reflection::Field* hp_field = root_def.fields()->LookupByKey("hp");   // key 属性つきなので、二分探索できる

// 型が分かっているなら、決まった型で読む
int16_t hp = flatbuffers::GetFieldI<int16_t>(*root, *hp_field);
const flatbuffers::String* name =
    flatbuffers::GetFieldS(*root, *root_def.fields()->LookupByKey("name"));

// 型を気にせずに、整数・実数・文字列として読む
int64_t as_int = flatbuffers::GetAnyFieldI(*root, *hp_field);        // どの型でも、int64 に変換
double as_real = flatbuffers::GetAnyFieldF(*root, *hp_field);        // どの型でも、double に変換
std::string as_str = flatbuffers::GetAnyFieldS(*root, *hp_field, &schema);   // どの型でも、文字列に変換
```

`reflection.h` には読むための関数がそろっています。ヘッダーで確かめた関数は次のとおりです。

- ルートの取得: `GetAnyRoot`（型なしのルート）、`GetAnySizePrefixedRoot`
- デフォルト値: `GetFieldDefaultI<T>`、`GetFieldDefaultF<T>`
- 型が分かっているときの読み出し: `GetFieldI<T>`（整数） / `GetFieldF<T>`（実数） / `GetFieldS`（文字列） / `GetFieldV<T>`（ベクター） / `GetFieldAnyV`（型なしのベクター） / `GetFieldT`（テーブル） / `GetFieldStruct`（構造体）
- 型を問わない読み出し: `GetAnyFieldI` / `GetAnyFieldF` / `GetAnyFieldS`（テーブルと構造体の両方） / `GetAnyVectorElemI` / `GetAnyVectorElemF` / `GetAnyVectorElemS`（ベクターの要素）
- 共用体: `GetUnionType`（共用体の型の欄から、`reflection::Object` を引く）

`GetAnyFieldS` はスキーマのポインターに `nullptr` を渡すことができます。ただし、テーブル型のフィールドが見やすい形で出なくなります。フィールドが書かれていないと `GetAnyFieldI` と `GetAnyFieldF` は、スキーマのデフォルト値を返し `GetAnyFieldS` は空の文字列を返します。

### 書き換える

```cpp
// スカラーを、型を問わずに書き換える（バッファの中身を直接書き換える）
flatbuffers::Table* mroot = flatbuffers::GetAnyRoot(mutable_buf);
bool ok = flatbuffers::SetAnyFieldI(mroot, *hp_field, 500);   // 書き込み先がなく、デフォルト値とも違えば false
flatbuffers::SetAnyFieldF(mroot, *some_float_field, 1.5);
flatbuffers::SetAnyFieldS(mroot, *hp_field, "500");           // 文字列を、数値に変換して書く
```

型を問わない書き込みの関数（`SetAnyFieldI`、`SetAnyFieldF`、`SetAnyFieldS`）はテーブル用と構造体用の両方があります。ベクターの要素用には `SetAnyVectorElemI`、`SetAnyVectorElemF`、`SetAnyVectorElemS` があります。テーブルのフィールドがバッファに書かれていないときは、書き込み先がありません。`SetAnyFieldI` と `SetAnyFieldF` は渡した値がデフォルト値と同じなら `true`、違えば `false` を返します。`SetAnyFieldS` は常に `false` です（ヘッダーで確かめた。基本の API の `mutate_` と同じ事情です）。

### サイズを変える

文字列とベクターの長さは基本の API では変えられません。リフレクションには変える関数があります。条件はバッファが `std::vector<uint8_t>` に入っていることです。サイズを変えるので必要ならバッファを広げます。

```cpp
std::vector<uint8_t> flatbuf = /* バッファ全体 */;
const flatbuffers::String* s = /* 変えたい文字列（flatbuf の中を指す） */;

// 文字列の中身を、別の文字列に変える（長さが変わっても動く）
flatbuffers::SetString(schema, "new string", s, &flatbuf, &root_def);

// ベクターを、新しい長さにする。増えた分は、val で埋める
flatbuffers::ResizeVector<int>(schema, 20, 0, int_vec, &flatbuf, &root_def);
```

`SetString` と `ResizeVector` はヘッダーのコメントによると、次の約束があります。渡すポインター（`str` や `vec`）は `flatbuf` の内側を指していなければなりません。呼び出しの後にそのポインターは無効になる場合があります（バッファが再確保されるため）。ルートのテーブルがスキーマのルートの型と違うときは `root_table` にその型の定義を渡します。長さを縮めるとバッファの中に使われないゴミが残ります。

さらに、既存のバッファに新しいデータ（新しい FlatBuffer）を足す関数もあります。

```cpp
// 新しいテーブルを、別のバッファで作って、既存のバッファの末尾に足す
const uint8_t* added = flatbuffers::AddFlatBuffer(flatbuf, newbuf, newlen);
// 戻り値を、Vector::MutateOffset か SetFieldT で、フィールドに設定する
```

ヘッダーのコメントは「ほかの方法で足りない場合、特に新しいテーブルと新しいフィールドを足したいとき」に使うと言います。新しいバッファは既存のバッファと vtable を共有しないので、一度に作ったバッファより少し効率が落ちます。

### 検証とコピー

```cpp
// スキーマを使って、バッファを検証する（生成コードがなくても使える）
bool ok = flatbuffers::Verify(schema, root_def, buf, len);          // max_depth=64, max_tables=1000000
bool ok2 = flatbuffers::VerifySizePrefixed(schema, root_def, buf, len);

// スキーマを使って、テーブルを別の builder にコピーする
flatbuffers::FlatBufferBuilder out;
auto copy = flatbuffers::CopyTable(out, schema, root_def, *root, /*use_string_pooling=*/true);
```

`CopyTable` はバッファの一部を選んで、別のバッファに詰め直すときに使います。サイズを変えてバッファにゴミが残った後にきれいなバッファを作り直すのにも使えます。ヘッダーのコメントによると DAG（同じものを複数の親が指す構造）は正しく扱えません。コピーは重複を持つ木になります。文字列だけは `use_string_pooling` に `true` を渡せば、共有できます。

リフレクションの使用例は公式のガイドによると、`test.cpp` の `ReflectionTest()` にあります。この関数は解説していません。

## Mini Reflection

リフレクションより限られた形のリフレクションを生成コードに直接埋め込めます。スキーマのバイナリを一切読みません。実行ファイルへの負担はフィールド 1 つあたり 2〜6 バイト程度に抑えるよう設計されています（公式の記述）。そのかわりバイナリのスキーマが持つ情報のすべては持ちません。

生成コードに入れるには `flatc` に `--reflect-types` を付けます。フィールド名と列挙名も要るなら `--reflect-names` を付けます。

```sh
flatc --cpp --reflect-names monster.fbs
```

サンプルの生成ヘッダーを読むと各型に `XxxTypeTable()` という関数が作られます。たとえば、`MonsterTypeTable()` は次のような表を返します。

```cpp
// 生成されたコード（samples/monster_generated.h から抜粋）
inline const ::flatbuffers::TypeTable *MonsterTypeTable() {
  static const ::flatbuffers::TypeCode type_codes[] = {   // フィールドごとの型
    { ::flatbuffers::ET_SEQUENCE, 0, 0 },   // pos（構造体 Vec3）
    { ::flatbuffers::ET_SHORT, 0, -1 },     // mana
    { ::flatbuffers::ET_SHORT, 0, -1 },     // hp
    { ::flatbuffers::ET_STRING, 0, -1 },    // name
    /* ... */
  };
  static const ::flatbuffers::TypeFunction type_refs[] = {   // 子の型の表を返す関数
    MyGame::Sample::Vec3TypeTable, /* ... */
  };
  static const char * const names[] = { "pos", "mana", "hp", "name", /* ... */ };
  static const ::flatbuffers::TypeTable tt = {
    ::flatbuffers::ST_TABLE, 11, type_codes, type_refs, nullptr, nullptr, names
  };
  return &tt;
}
```

表には種類（`ST_TABLE` `ST_STRUCT` `ST_ENUM` `ST_UNION`）、フィールドの数、型のコード、子の表の参照、名前が入っています。`--reflect-types` だけのときは名前の配列が入らない、と考えられます（公式は「型だけ」と書いています。この点は確かめていません）。

### 文字列にする

```cpp
#include "flatbuffers/minireflect.h"

// バッファを、JSON に近い文字列にする
std::string s = flatbuffers::FlatBufferToString(buf, MonsterTypeTable());
```

`FlatBufferToString` の引数は次のとおりです（ヘッダーで確かめた）。

- `buffer`: バッファの先頭
- `type_table`: ルートの型の表（`MonsterTypeTable()`）
- `multi_line`（既定 `false`）: `true` にすると、改行で区切る。`false` は 1 行に空白で区切る
- `vector_delimited`（既定 `true`）: ベクターの要素も区切り文字で区切る
- `indent`（既定 `""`）: インデントの文字列
- `quotes`（既定 `false`）: フィールド名を引用符で囲む

出力は `Parser` ベースのテキスト生成が出す JSON にとても近い形になります。`minireflect.h` が要ります。

### 自作の出力（IterationVisitor）

`minireflect.h` には表をたどる汎用のイテレーターがあります。`IterationVisitor` を継承して自分の関数を書けば、FlatBuffers やリフレクションのエンコードの知識がなくても、自作の出力や処理を書けます。

```cpp
struct MyVisitor : flatbuffers::IterationVisitor {
  void StartSequence() override { /* テーブルか構造体の始まり */ }
  void EndSequence() override { /* 終わり */ }
  void Field(size_t field_idx, size_t set_idx, flatbuffers::ElementaryType type,
             bool is_vector, const flatbuffers::TypeTable* type_table,
             const char* name, const uint8_t* val) override {
    // フィールドごとに呼ばれる。書かれていなければ val == nullptr
  }
  void Short(int16_t v, const char* enum_name) override { /* short の値 */ }
  void Float(float v) override { /* float の値 */ }
  // Bool、Char、UChar、UShort、Int、UInt、Long、ULong、Double、String なども同様
};

MyVisitor visitor;
flatbuffers::IterateFlatBuffer(buf, MonsterTypeTable(), &visitor);   // 全体をたどる
```

`Field` はフィールドが書かれているかどうかにかかわらずすべてのフィールドで呼ばれます。書かれていないときは `val` が `nullptr` です。`set_idx` は書かれたフィールドだけの連番です。値が書かれていれば `Field` の後に型に応じた `Short`、`Float` などが呼ばれます。列挙の値には列挙名のポインター（`--reflect-names` があるとき）も渡されます。ほかに `UType`、`String`、`Element`、`StartVector`、`EndVector` などの関数もあります（ヘッダーで確かめたのは、引用した範囲です）。

## ゲームでの使いどころ

**エディターのツール。** レベルエディターは読み込んだレベルを Object API で `LevelT` に展開して、ユーザーの操作で書き換え `Pack` で保存します。毎フレームの描画には使いません。

**デバッグの表示。** Mini Reflection の `FlatBufferToString` で、受信したメッセージをそのままログに出せます。`--reflect-names` を付けておけばフィールド名つきで読めます。メッセージの型ごとにログ出力のコードを書く必要がありません。

**汎用のツール。** リフレクションを使うとスキーマを知らなくても動く、ツールを作れます。バッファの中身を表やツリーで見せるビューアーやデータのマイグレーションのツールです。

**ゲームの起動時の設定。** 設定ファイルを Object API で読んで、`const` なオブジェクトにして使います。起動時の 1 回だけなのでメモリ確保のコストは問題になりません。

## よくあるミス

??? failure "毎フレーム、Object API で展開する"
    展開はフィールドごとにメモリ確保が起きます。毎フレーム、数千のオブジェクトを展開すると、基本の API の利点が失われます。読むだけなら基本の API（`GetMonster`）で十分です。

??? failure "`naked` のポインターを `delete` し忘れる"
    `--cpp-ptr-type naked` は生のポインターで、オブジェクトを持ちます。寿命の管理は自分です。リークを避けたいなら `std::unique_ptr` のままにします。

??? failure "`native_type` の `Pack` と `UnPack` を定義し忘れる"
    リンクエラーになります。`Pack` と `UnPack` は利用者が書きます。同じ型を複数の構造体で使うときは `native_type_pack_name` で、関数名を分けます。

??? failure "リフレクションで、バッファの外を指すポインターを渡す"
    `SetString` や `ResizeVector` の `str` や `vec` は、`flatbuf` の内側を指していなければなりません。呼んだ後、ポインターは無効になるので使い続けないようにします。

??? failure "検証なしのバッファにリフレクションを使う"
    リフレクションもオフセットを検査しません。信用できないバッファには `flatbuffers::Verify(schema, root, buf, len)` を先に呼びます。

## これだけ覚える

!!! abstract "まとめ"
    - [x] Object API は `--gen-object-api`。`UnPack` で展開して `Pack` で詰め直す
    - [x] ツールや設定向け。毎フレームの用途には基本の API
    - [x] `native_type` で自分の型を使える。`Pack` と `UnPack` を自分で書く
    - [x] ポインターと文字列の型は、`--cpp-ptr-type` と `--cpp-str-type` で変えられる
    - [x] リフレクションは、`flatc -b --schema` で作った `.bfbs` を実行時に読む
    - [x] サイズ変更や型を問わない読み書きは `reflection.h`
    - [x] 軽く文字列にしたいだけなら `--reflect-names` と `FlatBufferToString`

## 参考資料

読んだ範囲は公式の C++ ガイド（`docs/source/languages/cpp.md`）の Object API からリフレクションまでの節と、`schema.md` の属性の節、`intermediate_representation.md` です。ヘッダーは `reflection.h` と `minireflect.h`、スキーマは `reflection.fbs`、生成コードは `samples/monster_generated.h` を読みました。読んでいないのは `test.cpp` の `ReflectionTest()` と `UnionVectorTest`、`reflection_generated.h` は読んでいません。`reflection::GetSchema` と `VerifySchemaBuffer` の名前は生成の規則からの推定です。外部参照の機能は動かしていません。コードはすべてコンパイルしていません。

- Google, "C++ Guide", <https://flatbuffers.dev/languages/cpp/>
- Google, `include/flatbuffers/reflection.h`, <https://github.com/google/flatbuffers/blob/master/include/flatbuffers/reflection.h>
- Google, `include/flatbuffers/minireflect.h`, <https://github.com/google/flatbuffers/blob/master/include/flatbuffers/minireflect.h>
- Google, `reflection/reflection.fbs`, <https://github.com/google/flatbuffers/blob/master/reflection/reflection.fbs>

## 関連ページ

- [FlatBuffers（バイナリ・ゼロコピー）](flatbuffers.md)
- [スキーマ言語（`.fbs`）](flatbuffers-schema.md)
- [`flatc` と生成コード](flatbuffers-flatc.md)
- [C++ ガイド](flatbuffers-cpp.md)
- [スキーマの進化とバイナリ形式](flatbuffers-evolution.md)
- [FlexBuffers](flexbuffers.md)
