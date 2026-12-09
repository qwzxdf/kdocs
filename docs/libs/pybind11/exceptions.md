---
title: pybind11：例外
tags:
  - 外部ライブラリ
---

# pybind11：例外

C++ の関数が `std::out_of_range` を投げたとき Python 側でどんな例外になるのか。Python のコールバックが例外を出したとき C++ のコードはそれをどう受けるのか。2 つの言語の例外は別の仕組みなので、境界で翻訳が必要です。pybind11 は既定の対応表と独自の翻訳を足す方法を用意しています。

このページは公式ドキュメントの「Advanced topics: Exceptions」を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [Python のオブジェクトと便利機能](python-objects.md)
    - [関数の詳細](functions.md)

## C++ から Python への例外の翻訳 {#builtin}

pybind11 は Python からの呼び出しの間に起きた C++ の例外を捕まえ、Python の例外にして投げ直すハンドラーを入れています。

主な対応は次のとおりです。`std::exception` とその他すべての例外は `RuntimeError`。`std::bad_alloc` は `MemoryError`。`std::domain_error`・`std::invalid_argument`・`std::length_error`・`std::range_error` は `ValueError`。`std::out_of_range` は `IndexError`。`std::overflow_error` は `OverflowError`。

pybind11 独自の型もあります。`py::stop_iteration` は `StopIteration`（独自のイテレーター用）、`py::index_error` は `IndexError`（`__getitem__` や `__setitem__` の範囲外）、`py::key_error` は `KeyError`、`py::value_error` は `ValueError`、`py::type_error` は `TypeError`、`py::buffer_error` は `BufferError`、`py::import_error` は `ImportError`、`py::attribute_error` は `AttributeError` です。

この翻訳は一方向です。上の C++ の型を捕まえても、Python のコードが起こした例外は捕まりません。それには `py::error_already_set` を捕まえます。`cast_error` は `handle::call()` が引数を Python のオブジェクトに変換できなかったときに投げます。

## 独自の翻訳を登録する {#custom}

簡単な方法は `py::register_exception` です。

```cpp
class MyError : public std::exception { /* ... */ };

py::register_exception<MyError>(m, "MyPyError");                       // 基底は Exception
py::register_exception<MyError>(m, "MyPyError", PyExc_RuntimeError);   // RuntimeError としても捕まえられる
py::register_local_exception<MyError>(m, "MyPyError");                 // モジュールローカル版
```

Python の例外クラス `MyPyError` をモジュールに作り `MyError` を対応づけます。メッセージは C++ の `what()` です。第 3 引数で Python の基底を指定すると、`MyPyError` でも `RuntimeError` でも捕まえられます。既定の基底は `PyExc_Exception` です。

任意の処理が要るなら `py::register_exception_translator(fn)`（局所は `register_local_exception_translator`）を使います。ステートレスな `void(std::exception_ptr)` の関数を渡します。

```cpp
static py::exception<MyCustomException> exc(m, "MyCustomError");      // static にする（ラムダがキャプチャしないため）
py::register_exception_translator([](std::exception_ptr p) {
  try {
    if (p) std::rethrow_exception(p);                                  // 保存された例外を投げ直して型で分ける
  } catch (const MyCustomException& e) {
    py::set_error(exc, e.what());                                      // 対応する Python の例外を設定する
  } catch (const OtherException& e) {
    py::set_error(PyExc_RuntimeError, e.what());
  }
});
```

翻訳は登録の逆順に試されます。最後に登録したものが最初です。局所の翻訳はグローバルより先に試されます。扱わない例外はそのまま投げ直され前の翻訳へ最後は既定の変換へ進みます。

守るべき点があります。捕まえた例外ごとに `py::set_error()` を呼びます。忘れると Python が「エラーを返したのに例外が設定されていない」という `SystemError` でクラッシュします。扱わない例外は投げ直して前の翻訳に任せます。macOS では `-fvisibility=hidden` のとき `libc++` と `libstdc++` の挙動が違います。ABI の境界を越える例外は明示的に export します。

### ローカルとグローバルの翻訳 {#local}

グローバルの翻訳は全モジュールに適用されます。最後に読み込んだモジュールが勝つので、`import` の順序が結果を変えます。2 つのモジュールが `std::invalid_argument` に別のメッセージを付けるグローバルの翻訳を登録すると、後から読んだほうになります。例外の型を共有するモジュール同士で、一貫した挙動が要るならローカルの翻訳を使いモジュールごとに処理させます。

## Python から C++ への例外 {#from-python}

C++ から Python を呼んで（コールバックやオブジェクトの操作）、Python が例外を起こすと pybind11 は `py::error_already_set` を投げます。文字による概要と元の Python の例外を持ち Python へ伝播させるか、C++ で処理します。

```cpp
try {
  py::object f = py::module_::import("io").attr("open")("missing.txt");
  f.attr("read")();
} catch (py::error_already_set& e) {
  if (e.matches(PyExc_FileNotFoundError)) std::cerr << "not found\n";
  else if (e.matches(PyExc_PermissionError)) std::cerr << "permission\n";
  else throw;                                                    // 扱わないものは投げ直す
}
```

`e.matches(...)` で Python の例外の種類を調べます。`eval` が起こした `ValueError` は `py::value_error` ではなく `error_already_set` で捕まります。逆に C++ で `py::value_error` を投げれば、`py::value_error` のハンドラーで捕まえてメッセージを出して投げ直せます。その場合は pybind11 が Python の `ValueError` にします。**Python のエラーはいつも `error_already_set` として届く**ので、C++ から Python への対応表は、これには適用されません。

## Python の C API のエラー {#c-api}

生の C API より pybind11 のラッパーを使います。生の呼び出しは参照カウントの手作業と pybind11 のエラーの約束が要ります。C API の呼び出しがエラーを示したら、`throw py::error_already_set();` します。`py::set_error()` の後も同じです。`py::type_error` のような pybind11 の型を投げるほうが簡単です。エラーを無視するなら `PyErr_Clear` を呼びます。Python のエラーは**必ず投げるか消す**かします。そうしないとインタープリターが無効な状態になります。

## 警告 {#warnings}

`pybind11/warnings.h` は明示的に取り込みます（`pybind11.h` は含みません）。

```cpp
#include <pybind11/warnings.h>
py::warnings::warn("deprecated", PyExc_DeprecationWarning);              // 第 3 引数に stack_level も渡せる
py::object my_warn = py::warnings::new_warning_type(m, "MyWarning", PyExc_UserWarning);
```

`py::warnings::warn(message, category[, stack_level])` で警告を出し `py::warnings::new_warning_type(m, name, base)` でモジュールに独自の警告のカテゴリーを登録します。

## raise from {#raise-from}

Python の `raise ... from` に相当するのが `py::raise_from` です（2.8 以降）。エラーの状態を設定するので続けて `throw py::error_already_set()` で伝播させます。

```cpp
try {
  py::eval("raise ValueError('inner')");
} catch (py::error_already_set& e) {
  py::raise_from(e, PyExc_RuntimeError, "outer message");               // 原因を RuntimeError に連鎖させる
  throw py::error_already_set();
}
```

公式のコード例は `eval` の呼び出しの閉じ括弧が足りませんでした。写すときは直します。

## 捕まえられない例外 {#unraisable}

デストラクターや `noexcept` の関数からは例外を外へ出せません。出ると `std::terminate()` が呼ばれます。Python でも `__del__` の例外は伝播せず `sys.unraisablehook` が働き監査イベントが記録されます。

`noexcept` の関数は try と catch で包み `error_already_set` は `discard_as_unraisable(__func__)` で Python の unraisable フックに渡し、`std::exception` は記録するか捨てます（2.6 以降）。`py::value_error` のような pybind11 の例外は、C++ の型であって Python の例外ではないので、これも捕まえて Python の例外に変換してから unraisable として捨てます。

## よくあるミス {#mistakes}

??? failure "独自の翻訳で `py::set_error` を呼び忘れて、`SystemError` で落ちる"
    捕まえた例外ごとに必ず Python のエラーを設定します。

??? failure "Python のコールバックの例外を `catch (const std::exception&)` で捕まえられない"
    Python のエラーは `py::error_already_set` で届きます。`std::exception` を継承していません。

??? failure "デストラクターの中で Python を呼んで、例外で `std::terminate`"
    `error_already_set` を捕まえて `discard_as_unraisable()` を呼びます。

## これだけ覚える {#summary}

- C++ の例外は対応表で Python の例外になる。独自の型は `register_exception` か翻訳関数
- Python の例外は `py::error_already_set` で C++ に届く。`matches()` で種類を調べる
- Python のエラーは投げるか消すか。デストラクターからは漏らさない

## 関連ページ

- [Python のオブジェクトと便利機能](python-objects.md)
- [仮想関数とコンストラクター](virtual.md)
- [GIL・スレッド・その他](gil-misc.md)
