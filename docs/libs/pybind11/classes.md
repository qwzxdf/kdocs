---
title: pybind11：クラス
tags:
  - 外部ライブラリ
---

# pybind11：クラス

ゲームのクラス（プレイヤー、敵、アイテム）を Python から作り、メソッドを呼び、フィールドを読み書きしたい。ツールや自動テストでは、これが最もよく使う機能です。`py::class_` が、C++ のクラスを Python のクラスにします。

このページは、公式ドキュメントの「Object-oriented code」と、「Advanced topics: Classes」のうち仮想関数以外（仮想関数は[仮想関数とコンストラクター](virtual.md)）を、日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [最初の一歩](basics.md)
    - [関数の詳細](functions.md)（戻り値のポリシー）

## カスタム型のバインディング {#class}

```cpp
struct Pet {
  Pet(const std::string& name) : name(name) {}
  void setName(const std::string& n) { name = n; }
  const std::string& getName() const { return name; }
  std::string name;
};

PYBIND11_MODULE(example, m) {
  py::class_<Pet>(m, "Pet")                         // モジュール m に Pet という名前で作る
      .def(py::init<const std::string&>())          // コンストラクター。引数の型を並べる
      .def("setName", &Pet::setName)
      .def("getName", &Pet::getName);
}
```

`py::class_` が、C++ のクラスか構造体を包みます。`init()` には、コンストラクターの引数の型をテンプレート引数で渡します。static メンバーは `def_static()` で同じように結び付けます。v3 では、ほとんどの場合 `py::smart_holder` が勧められます（[スマートポインター](smart-pointers.md)）。

名前のない名前空間の型のバインディングは、多くのプラットフォームでは動きますが、すべてではありません。移植性を気にするなら、一意な名前空間名を選びます。

### ラムダでバインドする {#lambda}

`print(p)` で出る既定の表示は味気ないものです。クラスを変えず、ラムダを `__repr__` に結び付けます。

```cpp
.def("__repr__", [](const Pet& a) { return "<example.Pet named '" + a.name + "'>"; })
```

状態を持たないラムダ（キャプチャが空）も、状態を持つクロージャーも、使えます。

## インスタンスと static のフィールド {#fields}

公開フィールドは `def_readwrite()` で、`const` のフィールドは `def_readonly()` で見せます。

```cpp
.def_readwrite("name", &Pet::name)                  // pet.name で読み書きできる
```

非公開のフィールドで getter と setter を使うなら、`def_property()` を使うと、フィールドのように見えます。読み取り専用は `def_property_readonly()` です。read 関数に `nullptr` を渡すと、書き込み専用になります。

```cpp
.def_property("name", &Pet::getName, &Pet::setName)  // pet.name が getter と setter を呼ぶ
```

static の版は、`def_readwrite_static()`・`def_readonly_static()`・`def_property_static()`・`def_property_readonly_static()` です。第 1 引数が Python の型オブジェクトになる点が違います（多くは無視します）。

## 動的な属性 {#dynamic}

C++ のクラスは、宣言した属性しか持てません。それ以外を設定すると、`AttributeError` です。`py::dynamic_attr()` を `py::class_` のコンストラクターに渡すと、実行時に任意の属性を足せます。

```cpp
py::class_<Pet>(m, "Pet", py::dynamic_attr())
```

`__dict__` が付き、ガベージコレクションの追跡も重くなります。Python 自身のクラスはすでにこの費用を払っていて、pybind11 のクラスは既定でより軽く、この指定で同じになるだけです。

## 継承と自動ダウンキャスト {#inheritance}

基底クラスの宣言は、2 通りあります。基底の C++ の型を `py::class_` のテンプレート引数に渡す方法と、Python の親の `class_` オブジェクトを子のコンストラクターに渡す方法です。

```cpp
py::class_<Pet>(m, "Pet").def(py::init<const std::string&>());
py::class_<Dog, Pet>(m, "Dog")                       // Dog は Pet を継承する
    .def(py::init<const std::string&>())
    .def("bark", &Dog::bark);
// py::class_<Dog>(m, "Dog", pet) のように、親の class_ オブジェクトを渡す書き方も同じ
```

多態でない型（仮想関数を持たない）では、基底のポインターを返す関数が、Python には基底の型だけを見せます。派生のメソッドは使えません。多態な型（仮想関数を 1 つでも持つ）なら、pybind11 が自動で、基底のポインターを実際の派生型にダウンキャストして、基底が知らないメソッドと属性も見せます。

## オーバーロードされたメソッド {#overload}

C++ のオーバーロードを直接バインドすると、コンパイラーが署名を選べずに失敗します。`static_cast` でメンバー関数ポインターの型を指定するか、C++14 の `py::overload_cast` を使います。

```cpp
.def("set", static_cast<void (Pet::*)(int)>(&Pet::set), "Set the pet's age")
.def("set", static_cast<void (Pet::*)(const std::string&)>(&Pet::set), "Set the pet's name")

// C++14: 引数の型だけで済む
.def("set", py::overload_cast<int>(&Pet::set), "Set the pet's age")
.def("set", py::overload_cast<const std::string&>(&Pet::set), "Set the pet's name")
// const だけが違うオーバーロードは、py::const_ を使う
.def("get", py::overload_cast<int>(&Pet::get, py::const_))
```

同じ Python 名で `.def` を繰り返すと、順に試される連鎖になります。docstring にも各署名が載ります。コンストラクターも、`.def(py::init<...>())` を繰り返します。C++11 だけの環境では、`py::detail::overload_cast_impl` を、括弧を 1 組足して使えます。

## 生ポインターと共有所有権の落とし穴 {#pitfalls}

`Parent` が `std::shared_ptr<Child>` を持ち、`get_child()` が生の `Child*` を返すとします。pybind11 は既定で `take_ownership` を使い、2 つ目の独立した `shared_ptr` を作ります。結果は、解放後の使用や二重解放、セグメンテーション違反です。

直し方は、`Child` に `std::enable_shared_from_this<Child>` を継承させる、`std::shared_ptr<Child>` を返すメンバーを足す、どちらも難しければ `return_value_policy::reference_internal` を使う、のどれかです。一般的な勧めは、生ポインターより `std::shared_ptr` か `std::unique_ptr` を使うことです。

## 列挙型と内部の型 {#enums}

親クラスの `py::class_` を、内部の型のコンストラクターに渡すと、その型が親のスコープの下に入ります。列挙型には、v3 から `py::native_enum` が勧められます。標準ライブラリの Python の列挙型（PEP 435 互換）に結び付きます。

```cpp
py::class_<Pet> pet(m, "Pet");
pet.def(py::init<const std::string&, Pet::Kind>())
   .def_readwrite("type", &Pet::type);

py::native_enum<Pet::Kind>(pet, "Kind", "enum.Enum")   // 第 3 引数は Python の基底（IntEnum なども可）
    .value("Dog", Pet::Kind::Dog)
    .value("Cat", Pet::Kind::Cat)
    .export_values()                                 // 親のスコープに値を出す（任意）
    .finalize();                                     // 必須。名前と値を一度に確定する
```

Python の列挙型は、名前と値の組を全部そろえてから作る必要があるので、`native_enum` は組を溜めておいて、`finalize()` で確定します。第 4 引数でクラスの docstring を渡せます。使える基底は、Python 3.13 時点で `Enum`・`IntEnum`・`Flag`・`IntFlag` です。条件は、関数形式のコンストラクターを受け、C++ の基底値から列挙のメンバーを作れ、`.value` を持つことです。

旧来の `py::enum_` は PEP 435 互換ではなく、非推奨ですが、使えます。`.value("Dog", Pet::Dog)` で値を登録し、`export_values()` で親へ出し（強い型の `enum class` には使いません）、`py::arithmetic()` で比較・ビット演算・否定を付けます（既定では省いています）。`.name` は素の名前、`str()` は `Pet.Cat` のような修飾名です。値は `==` で比べます（`is` は不可）。

## 演算子のオーバーロード {#operators}

`pybind11/operators.h` を取り込み、`py::self` の式で書きます。

```cpp
#include <pybind11/operators.h>

py::class_<Vector2>(m, "Vector2")
    .def(py::init<float, float>())
    .def(py::self + py::self)                       // __add__
    .def(py::self * float())                        // __mul__（スカラー）
    .def(-py::self)                                 // __neg__
    .def(py::self += py::self);                     // __iadd__
```

手で結び付けるなら、`py::is_operator()` を付けます。互換性のない引数のとき、型エラーではなく `NotImplemented` を返すようになり、Python が反対側の演算を試せます。

```cpp
.def("__add__", [](const Vector2& a, const Vector2& b) { return a + b; }, py::is_operator())
```

## 暗黙の変換 {#implicit}

`py::implicitly_convertible<A, B>()` は、`B` が `A` から変換できるコンストラクターを持つときに、`B` を要求する関数へ `A` を渡せるようにします。変換は再入しません。pybind11 で公開した独自の型にだけ使えます。

## static のプロパティ {#static-props}

`def_property_readonly_static` などで、クラスレベルの getter と setter を公開します。第 1 引数が型オブジェクトで、無視されることが多いです。

## pickle の対応 {#pickle}

`py::pickle()` に、状態のタプルを返す getter と、そこからオブジェクトを再構築する setter を渡します。

```cpp
.def(py::pickle(
    [](const Pet& p) { return py::make_tuple(p.name); },          // 状態を取り出す
    [](py::tuple t) { return Pet(t[0].cast<std::string>()); }))   // 状態から復元する
```

`dumps` に渡すプロトコルの版は **2 以上**でなければなりません。低いと、復元の際に pybind11 のメモリ確保の経路が飛ばされ、メモリを壊しえます。

## deepcopy の対応 {#deepcopy}

pickle に対応すれば、クラスはコピーもできます。性能を上げるなら、`__copy__` と `__deepcopy__` を足します。公式の例では、動的な属性はコピーされません。

```cpp
.def("__copy__", [](const Pet& self) { return Pet(self); })
.def("__deepcopy__", [](const Pet& self, py::dict) { return Pet(self); }, py::arg("memo"))
```

## 多重継承 {#multiple}

すべての基底の型を、`py::class_` のテンプレート引数に並べます（エイリアス型やホルダー型との順序は自由です）。C++ の型が複数の基底を持つのに 1 つしか並べないなら、未定義の動作を避けるため、`py::multiple_inheritance()` を渡します。Python のコードが、公開した複数のクラスを継承することもできます。

## モジュールローカルなバインディング {#module-local}

既定では、1 つのモジュールでバインドした型は、全モジュールで共有されます。`py::module_local()` を渡すと、そのモジュールだけで有効になります。2 つのモジュールが、外部の同じ型をバインドしても、ぶつかりません。代わりに、2 つの Python のクラスは別物になります。影響は、C++ から Python へ返す方向だけです。STL のバインディングは、場合によって自動でローカルになります。

## protected メンバーと final {#protected}

protected のメンバーは、「publicist」の補助クラスで公開します。

```cpp
class Publicist : public Pet {
 public:
  using Pet::Secret;                                 // protected を public に引き上げる
};
py::class_<Pet>(m, "Pet").def("secret", &Publicist::Secret);
```

関数の同一性は変わりません。Python から上書きしたい protected の仮想関数は、トランポリンと組み合わせ、トランポリンのメソッドではなく publicist のメソッドをバインドします。

`py::is_final()` は、Python からの継承を禁止します。C++ の型が `final` である必要はなく、PyPy では無視されます。

## テンプレートのクラス {#template}

実体化したものごとにバインドします。テンプレートのメンバー関数にも、使う実体化ごとに明示的なバインドが要ります。

```cpp
template <typename T> void Bind(py::module_& m, const char* name) {
  py::class_<Grid<T>>(m, name).def(py::init<int, int>()).def("at", &Grid<T>::at);
}
Bind<float>(m, "GridF");
Bind<int>(m, "GridI");
```

## 独自のダウンキャスト {#downcast}

標準の多態を使わない階層は、`pybind11::polymorphic_type_hook` を特殊化します。`get()` が、最も派生したポインターを返し、`type` を設定します。ポインターと `type` は一致させます。pybind11 の標準の多態のダウンキャストも、同じフックで動いています。

## 型オブジェクトへのアクセスと独自の型設定 {#type-object}

`py::type::of<T>()` は、登録した C++ のクラスの Python の型を返し、`py::type::of(ob)` は、任意の Python のオブジェクトの型を返します（2.6 以降）。`int` のような組み込みの型には使えません。

`py::custom_type_setup` は、`PyHeapTypeObject` に直接触れます。たとえば `Py_TPFLAGS_HAVE_GC`・`tp_traverse`・`tp_clear` を設定して、ガベージコレクションに対応します。公式の例は、Python のオブジェクトを C++ のコンテナに入れて持つ型です（2.8 以降）。

## よくあるミス {#mistakes}

??? failure "基底のポインターで返したのに、派生のメソッドが使えない"
    基底が多態（仮想関数を持つ）でないと、自動ダウンキャストされません。仮想関数を足すか、`polymorphic_type_hook` を書きます。

??? failure "`pickle` の復元でメモリが壊れる"
    `pickle.dumps` のプロトコルを 2 以上にします。

??? failure "同じ外部の型を 2 つのモジュールでバインドして、`import` が失敗する"
    片方か両方を `py::module_local()` にします。

## これだけ覚える {#summary}

- `py::class_<T>(m, "名前").def(py::init<...>()).def(...)` が基本。フィールドは `def_readwrite`、プロパティは `def_property`
- 継承は `class_<Derived, Base>`。多態な型だけ、自動でダウンキャストされる
- オーバーロードは `py::overload_cast`、列挙は `py::native_enum`（`finalize()` を忘れない）

## 関連ページ

- [仮想関数とコンストラクター](virtual.md)
- [スマートポインター](smart-pointers.md)
- [関数の詳細](functions.md)
