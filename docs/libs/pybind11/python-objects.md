---
title: pybind11：Python のオブジェクトと便利機能
tags:
  - 外部ライブラリ
---

# pybind11：Python のオブジェクトと便利機能

C++ のコードから Python のモジュールを `import` して関数を呼びたい。引数に Python の `dict` をそのまま受けたい。C++ から `print` を呼んだとき Python の出力と順序がずれないようにしたい。こうした場面のために pybind11 には、Python の型を包むラッパーと便利な補助があります。

このページは公式ドキュメントの「Python C++ interface」の Python types と Utilities を日本語で解説します（NumPy は[NumPy と Eigen](numpy-eigen.md)）。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [型変換](type-conversion.md)
- [GIL・スレッド・その他](gil-misc.md)
    - [例外](exceptions.md)（`error_already_set`）

## ラッパー型 {#wrappers}

`handle`・`object`・`str`・`dict`・`list`・`tuple`・`function`・`buffer`・`array_t` などの Python の型が、C++ の薄いラッパーとして使えます。関数の引数にもできます。後述の「落とし穴」を先に読むことを公式は勧めています。

### 複合型を C++ から作る {#create}

```cpp
using namespace pybind11::literals;
py::dict d("spam"_a = py::none(), "eggs"_a = 42);          // _a でキーワード風に dict を作る
py::tuple t = py::make_tuple(42, "hello", 3.5);             // tuple
py::object types = py::module_::import("types");
py::object ns = types.attr("SimpleNamespace")("a"_a = 1);   // SimpleNamespace
py::setattr(ns, "b", py::int_(2));                          // getattr / setattr / delattr もある
```

### C++ と Python の型の間のキャスト {#cast}

`py::cast()` は C++ の値を Python のオブジェクトに `.cast<T>()` は、逆に C++ の値にします。どちらも、失敗すると `cast_error` を投げます。`std::string_view` のような所有しない型では元の Python のオブジェクトを生かし続ける必要がある場合があります（[型変換](type-conversion.md#string-view)）。

```cpp
py::object o = py::cast(std::vector<int>{1, 2, 3});          // list になる（stl.h が必要）
int n = py::int_(5).cast<int>();
```

## Python のライブラリを使う {#libs}

`py::module_::import()` で標準ライブラリや導入済みのモジュール（`decimal`・`scipy` など）を読み込み `.attr()` で中身を取ります。

```cpp
py::module_ decimal = py::module_::import("decimal");
py::object Decimal = decimal.attr("Decimal");               // クラスを取り出す
py::object x = Decimal("3.14");                              // クラスを呼んでインスタンスを作る
```

## Python の関数とメソッドを呼ぶ {#call}

ラッパーは `operator()` を持つのでクラス・関数・メソッドをそのまま呼べます。結果は `.cast<T>()` で C++ の型にできます。

```cpp
py::object result = py::module_::import("math").attr("sqrt")(16.0);
double r = result.cast<double>();                            // 4.0
```

`.attr("名前")` はインスタンスに結び付いたメソッドを返します。クラスに対して呼ぶと結び付かないメソッドで、最初の引数に `self` を明示して渡します。キーワード引数は `_a` リテラルで名前を付けます（`f("x"_a = 1)`）。`*args` と `**kwargs` の展開も位置引数やキーワード引数と混ぜて使えます（PEP 448 の一般化された展開に対応）。

```cpp
py::tuple args = py::make_tuple(1, 2);
py::dict kwargs("scale"_a = 2);
f(*args, **kwargs);                                           // f(1, 2, scale=2) と同じ
```

## 暗黙のキャスト {#implicit}

`object` として返された値や `operator[]` と `.attr()` のプロキシは、`dict` や `array_t` のようなサブタイプに暗黙に変換できます。自明な変換ができないときは「リッチな」変換が試されます。たとえば `os.environ` から作った `py::list` には辞書のキーが入ります。

## Python の例外 {#exceptions}

ラッパーを通じて Python の例外が起きると、`py::error_already_set` として現れます（[例外](exceptions.md)）。

## 落とし穴 {#gotchas}

既定で作ったラッパーは `py::none()` ではありません。ヌルの `PyObject*` を持つ無効な状態です。有効かどうかは `static_cast<bool>(wrapper)` で確かめます。

`py::none()` を `py::str` や `py::dict` の既定値として代入すると、実行時に失敗するか値が黙って壊れます。たとえば `py::str(py::none())` は文字列 `"None"` になります。

## print を使う {#print}

`std::cout` と Python の `print` は別のバッファーを使うので、出力の順序がずれることがあります。`py::print()` は Python の組み込みの `print` を経由し、`sep`・`end`・`file`・`flush` を受けます。

```cpp
py::print(1, 2.0, "three");                                   // 1 2.0 three
py::print(1, 2.0, "three", "sep"_a = "-");                    // 1-2.0-three
py::print(*py::make_tuple(1, 2), "end"_a = "<-");             // 1 2<-（タプルを展開して渡す）
```

`file` を省くか `py::none()` にすると現在の `sys.stdout` に出ます。

## ostream の出力を捕まえる {#redirect}

`std::cout` や `std::cerr` に出すライブラリは Python の `sys.stdout` や `sys.stderr` のリダイレクトを素通りします。次のガードで C++ のストリームを Python のストリームに向けます。

```cpp
#include <pybind11/iostream.h>

m.def("noisy", []() { std::cout << "hello\n"; },
      py::call_guard<py::scoped_ostream_redirect>());         // 呼んでいる間、cout を sys.stdout へ
// cerr と組み合わせる
m.def("noisier", &Noisier,
      py::call_guard<py::scoped_ostream_redirect, py::scoped_estream_redirect>());
py::add_ostream_redirect(m, "ostream_redirect");              // Python のコンテキストマネージャーを作る
```

`py::scoped_ostream_redirect` は有効な間だけ C++ のストリームを Python に向けるガードで、破棄時に flush します。Jupyter ノートのようにリアルタイムで出力を流せます。`py::scoped_estream_redirect` は既定が `std::cerr` と `sys.stderr` の版です。`py::add_ostream_redirect` は Python のコンテキストマネージャー（既定名は `ostream_redirect`）を作り stdout・stderr・両方をリダイレクトできます。

2 つの制限があります。`iostream.h` の実装は**スレッドセーフではない**ので、複数のスレッドからのリダイレクトした書き込みは、mutex で守ります。`fprintf` のような C レベルの出力は捕まりません。ファイル記述子のリダイレクト（`os.dup2` など）が要ります。

## 文字列とファイルの評価 {#eval}

`py::eval`・`py::exec`・`py::eval_file` が文字列やファイルの Python のコードを指定したスコープ（通常は `__main__` の `__dict__`）で実行します。

```cpp
py::object scope = py::module_::import("__main__").attr("__dict__");
scope["my_variable"] = 32;
int v = py::eval("my_variable + 10", scope).cast<int>();      // 式を評価して 42
py::exec(R"(
    x = my_variable * 2
    print(x)
)", scope);                                                    // 文の並びを実行する
py::eval_file("script.py", scope);                             // ファイルを実行する
```

複数行のコードには C++11 の生の文字列リテラル（`R"( ... )"`）が向きます。最初の文は開きの区切りの後の新しい行から始め各行の字下げをそろえます。

テンプレートの引数が解釈を決めます。`eval_expr`（`eval` の既定）・`eval_single_statement`・`eval_statements`（`eval_file` の既定）です。`exec` は `eval<eval_statements>` の略記です。文のモードは常に `none` を返します。

## 参照カウントと capsule・weakref・モジュールの後片付け {#refcount}

`py::handle` は、参照カウントを管理しない薄いラッパーです。`py::object` は、持っている間のカウントを自動で増減します。`handle` の `inc_ref()` と `dec_ref()` は、手動でカウントを増減する関数で、自分で釣り合わせる責任を負います。`object` の `release()` は、カウントを減らさずに、所有権を手放して `handle` を返します。ほかの所有者に所有権を渡すとき（C API に渡すなど）に使います。借りた参照から `object` を作るには `py::reinterpret_borrow<py::object>(h)`（カウントを増やす）、盗んだ参照から作るには `py::reinterpret_steal<py::object>(h)`（増やさない）です。ここを取り違えると、カウントがずれてリークか二重解放になります。

`py::capsule` は、任意の C++ のポインターを Python のオブジェクトとして持つ型です。第 2 引数に、破棄時に呼ばれる関数を渡せます。公式は、モジュールの終了処理が必要なときの、3 つの方法を挙げています（pybind11 はモジュールの破棄時に呼ぶ仕組みを持たないため）。

```cpp
// 方法 1: モジュールの属性に capsule を置く。モジュールが破棄されるとき呼ばれる。
// クラスのインスタンスがまだ生きているうちに呼ばれることがある。
auto cleanup_callback = []() { /* ここで後片付け。GIL を持った状態で呼ばれる */ };
m.add_object("_cleanup", py::capsule(cleanup_callback));

// 方法 2: クラスに置く。そのクラスのインスタンスがすべて回収されてから呼ばれる。
m.attr("BaseClass").attr("_cleanup") = py::capsule(cleanup_callback);

// 方法 3: 弱参照（_cleanup 属性を公開したくないとき）。
py::cpp_function cb([](py::handle weakref) {
  /* ここで後片付け */
  weakref.dec_ref();                         // 弱参照自体を解放する
});
(void)py::weakref(m.attr("BaseClass"), cb).release();   // 意図的にリークさせて、生かしておく
```

方法 1 と 2 は、`_cleanup` という属性を Python に公開してしまい、Python から早く呼ばれると未定義の動作になりえます。方法 3 はそれを避けられます。PyPy は終了時にオブジェクトを回収しないので、別の工夫が要ると公式は注記しています。

複数のモジュールの間で C++ のオブジェクトを共有するには `py::set_shared_data` と `py::get_shared_data` を使います（内部で capsule を使います。同じ pybind11 のバージョンでビルドしたモジュールだけが互いに見えます）。

```cpp
auto data = reinterpret_cast<MyData*>(py::get_shared_data("mydata"));
if (!data) data = static_cast<MyData*>(py::set_shared_data("mydata", new MyData(42)));
```

最初に読み込まれたモジュールが `MyData` を作り、あとのモジュールは同じポインターを得ます。

## よくあるミス {#mistakes}

??? failure "既定構築した `py::object` を使って、クラッシュする"
    既定で作ったラッパーはヌルのポインターを持つ無効な状態です。`static_cast<bool>` で確かめるか `py::none()` で初期化します。ただし `py::str` や `py::dict` には `py::none()` を入れません。

??? failure "`std::cout` と `print` の順序が入れ替わる"
    `py::print` を使うか `scoped_ostream_redirect` で `cout` を Python に向けます。

??? failure "`eval` の複数行のコードが、字下げのエラーになる"
    生の文字列リテラルの最初の文を新しい行から始め各行の字下げをそろえます。

## これだけ覚える {#summary}

- `py::object` 系は Python のオブジェクトの薄いラッパー。`.attr()` と `operator()` で Python のコードを呼ぶ
- `py::cast` と `.cast<T>()` で変換する。失敗は `cast_error`
- `py::print`・`scoped_ostream_redirect`・`py::eval`・`py::exec` が便利

## 関連ページ

- [型変換](type-conversion.md)
- [例外](exceptions.md)
- [インタープリターの埋め込み](embedding.md)
