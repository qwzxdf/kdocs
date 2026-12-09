---
title: pybind11：仮想関数とコンストラクター
tags:
  - 外部ライブラリ
---

# pybind11：仮想関数とコンストラクター

ゲームの AI の基底クラス（`Behavior` など）を C++ で用意し、その派生を Python で書いて試したい。C++ のコードから基底のポインターで呼んだとき、Python 側で上書きしたメソッドが呼ばれてほしい。この橋渡しをするのが、**トランポリンクラス**です。

このページは、公式ドキュメントの「Advanced topics: Classes」のうち、仮想関数の上書き、トランポリン、独自のコンストラクター、デストラクターに関する節を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [クラス](classes.md)
    - [スマートポインター](smart-pointers.md)（`py::smart_holder`）

## Python で仮想関数を上書きする {#override}

```cpp
class Animal {
 public:
  virtual ~Animal() = default;
  virtual std::string go(int n_times) = 0;           // 純粋仮想関数
};

// トランポリン: 各仮想関数を Python の上書きに転送する
class PyAnimal : public Animal, public py::trampoline_self_life_support {
 public:
  using Animal::Animal;                              // コンストラクターを継承する
  std::string go(int n_times) override {
    PYBIND11_OVERRIDE_PURE(
        std::string,                                 // 戻り値の型
        Animal,                                      // 親クラス
        go,                                          // 関数名
        n_times);                                    // 引数（無ければ省く）
  }
};

PYBIND11_MODULE(example, m) {
  py::classh<Animal, PyAnimal>(m, "Animal")          // classh は class_<T, smart_holder> の短縮
      .def(py::init<>())
      .def("go", &Animal::go);                       // バインドするのは本物の基底（PyAnimal ではない）
}
```

トランポリンは、基底クラスを継承して、各仮想関数を `PYBIND11_OVERRIDE_PURE`（純粋仮想）か `PYBIND11_OVERRIDE`（既定の実装がある）で上書きするクラスです。`py::trampoline_self_life_support` を継承するのは、公式の `smart_holder` 向けの書き方です。トランポリンは、`py::class_` の追加のテンプレート引数として渡します。バインドする関数は、トランポリンではなく本物の基底のものです。公式は、他のホルダーには落とし穴があるので、`py::smart_holder` の使用を勧めています。

`PYBIND11_OVERRIDE` の系は、Python でその名前のメソッドが上書きされていれば、それを呼び、なければ C++ の実装を呼びます（純粋仮想では、なければエラーです）。

```python
class Dog(example.Animal):
    def __init__(self):
        example.Animal.__init__(self)        # C++ 側の初期化を必ず呼ぶ
    def go(self, n_times):
        return "woof! " * n_times
```

Python のサブクラスは、バインドされた C++ の `__init__` を明示的に呼ばなければいけません。呼ばないと、C++ の部分が初期化されません。新しい版の pybind11 では、その場合に `TypeError` を出します。

制約もあります。上書きした関数が、組み込み型に変換された値の参照やポインターを返すとき、値は全インスタンスで共有される静的なキャッシュに入ります。非 const の参照を変更しても、Python 側には反映されません。

## 仮想関数と継承の組み合わせ {#combine}

Python から上書きさせたい派生クラスは、それぞれ自分のトランポリンが要ります。派生クラスが、継承した仮想関数を自分では上書きしていなくても、Python から上書きさせたいなら、その関数のトランポリンを書きます。重複は、テンプレートのトランポリンで減らせます。引数のない上書きのマクロで、末尾のカンマの扱いが話題になるのも、この節です。

プリプロセッサーは型を理解しないので、`MyReturnType<T1, T2>` のようなカンマ入りの型は、マクロの引数を誤って分けます。型の別名を使うか、`PYBIND11_TYPE(...)` で包みます（[GIL・スレッド・その他](gil-misc.md)）。

## トランポリンの拡張機能 {#extended}

### 初期化を強制する {#init-alias}

既定では、トランポリンは必要なときだけ作られます（性能のため）。常にトランポリン経由で作るには、`py::init_alias<...>()` を使います。追加の準備・後始末・メンバーの追加に便利です。

### 署名の違いを吸収する {#get-override}

トランポリンの中で `get_override()` を使うと、C++ の署名（出力用の参照引数など）と、Python の戻り値の間を変換できます。たとえば `None` か `int` を受け付けます。

### スライシングと weak_ptr {#slicing}

普通の `std::shared_ptr` のホルダーでは、Python の派生オブジェクトがスライスされることがあります。`py::smart_holder` なら、変換された `shared_ptr` はスライスされませんが、独立した制御ブロックを持つので、`std::weak_ptr` を使う側が驚くことがあります。`py::potentially_slicing_weak_ptr` は制御ブロックを共有しますが、スライスの危険があります。寿命の追跡には、Python 側の `weakref` が最も確実です。

## 独自のコンストラクター {#custom-init}

`py::init(...)` に、ファクトリー関数を渡せます。static の `create` メソッドやラムダが、コンストラクターの役を務めます。値・ホルダー・生ポインターのどれを返してもかまいません。

```cpp
py::class_<Example>(m, "Example")
    .def(py::init([](int a, int b) { return Example(a + b); }))       // ラムダのファクトリー
    .def(py::init(&Example::create));                                  // static のファクトリー
```

トランポリンとの組み合わせでは、エイリアス型に右辺値参照のコンストラクターを足す、非エイリアスの用とエイリアスの用の 2 つのファクトリーを渡す、常にエイリアスを返す、の方法があります。

`py::init<>` は波括弧の初期化を使うので、暗黙のコンストラクターや集成体もバインドできます。ただし、初期化子リストのオーバーロードが思わぬ優先をされることがあります。その場合は、`py::init` にラムダを渡して避けます。

## 非公開のデストラクター {#nodelete}

private か protected のデストラクターは、既定の `std::unique_ptr` ホルダーを壊します。`py::nodelete` をホルダーにします。そのとき、解放は C++ 側が行うので、リークに注意します。

```cpp
py::class_<Singleton, std::unique_ptr<Singleton, py::nodelete>>(m, "Singleton");
```

## Python を呼ぶデストラクター {#destructor}

デストラクターの中の Python の呼び出しは、`error_already_set` を投げることがあります。捕まえて `discard_as_unraisable()` を呼びます。デストラクターから例外が出ると、プロセスが終了します。Python の関数は、どれも例外を出しうると考えます。pybind11 は、`noexcept(false)` のデストラクターには対応しません。

```cpp
~Owner() {
  try { callback_(); }
  catch (py::error_already_set& e) { e.discard_as_unraisable(__func__); }
}
```

## よくあるミス {#mistakes}

??? failure "Python の派生クラスの `__init__` で、基底の `__init__` を呼び忘れる"
    C++ 側が初期化されず、新しい版では `TypeError` になります。`Base.__init__(self)` を呼びます。

??? failure "C++ から呼んでも、Python の上書きが呼ばれない"
    そのクラスのトランポリンがないか、`py::class_` に渡していません。継承した仮想関数も、Python から上書きさせるなら、トランポリンで書き直します。

??? failure "非公開のデストラクターで `import` 時にコンパイルエラー"
    `py::nodelete` のホルダーを使います。

## これだけ覚える {#summary}

- 仮想関数の上書きは、トランポリン（`PYBIND11_OVERRIDE*`）を作り、`py::class_` の追加の引数に渡す
- ホルダーは `py::smart_holder`。Python の派生は基底の `__init__` を呼ぶ
- デストラクターから Python の例外を漏らさない。`discard_as_unraisable()` で捨てる

## 関連ページ

- [クラス](classes.md)
- [スマートポインター](smart-pointers.md)
- [例外](exceptions.md)
