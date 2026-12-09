---
title: pybind11：インタープリターの埋め込み
tags:
  - 外部ライブラリ
---

# pybind11：インタープリターの埋め込み

ゲームの設定や AI のロジックを Python で書きたい。ゲームの実行ファイルの中に Python のインタープリターを埋め込めば、C++ から Python のコードを実行し、C++ のクラスを Python のモジュールとして見せられます。ここまでのページは C++ を Python のモジュールにする方向でした。このページはその逆向きです。

このページは公式ドキュメントの「Embedding the interpreter」を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [Python のオブジェクトと便利機能](python-objects.md)（`eval`・`exec`・`py::module_::import`）
    - [ビルドと導入](build.md)（`pybind11::embed`）

## 始め方 {#start}

CMake で `find_package(pybind11)` を呼び実行ファイルを `pybind11::embed` にリンクします。

```cmake
find_package(pybind11 CONFIG REQUIRED)
add_executable(game main.cpp)
target_link_libraries(game PRIVATE pybind11::embed)
```

```cpp
#include <pybind11/embed.h>
namespace py = pybind11;

int main() {
  py::scoped_interpreter guard{};                    // インタープリターを起動する。破棄で終了
  py::print("Hello, World!");                        // 起動後でないと、pybind11 の API は使えない
}
```

`py::scoped_interpreter` が生きている間だけインタープリターが動きます。pybind11 の API はどれもその後でなければ使えません（`py::print` を含む）。ガードが破棄されるとインタープリターが終了し、Python の関数は呼べなくなります。

## Python のコードを実行する {#exec}

方法は 3 つあります。

```cpp
// 1. 生の文字列を exec（eval・exec・eval_file の詳細は「Python のオブジェクトと便利機能」）
py::exec("print('hello')");

// 2. pybind11 の API だけで書く
auto kwargs = py::dict("name"_a = "World", "number"_a = 42);
py::str message = "Hello, {name}! The answer is {number}"_s.format(**kwargs);
py::print(message);

// 3. 組み合わせる。ローカルの辞書を渡して、実行後に値を読み戻す
auto locals = py::dict("name"_a = "World", "number"_a = 42);
py::exec(R"(
    message = "Hello, {name}! The answer is {number}".format(**locals())
)", py::globals(), locals);
auto message2 = locals["message"].cast<std::string>();          // C++ の型に戻す
```

`_a` と `_s` のリテラルには `using namespace pybind11::literals;` が要ります。

## モジュールをインポートする {#import}

`py::module_::import("名前")` で `sys` などをインポートします。カレントディレクトリーは `sys.path` に入っているので、手元の `calc.py` も読め関数を `attr()` で取り出して呼び結果を C++ の型にします。

```cpp
auto calc = py::module_::import("calc");                          // calc.py を読み込む
int result = calc.attr("add")(1, 2).cast<int>();                  // calc.add(1, 2) の結果
calc.reload();                                                    // 変更したファイルを読み直す（依存先は読み直さない）
```

`module_::reload()` は変更したモジュールを読み直しますが、そのモジュールが依存するものは読み直しません。ゲームを動かしたまま Python のスクリプトを差し替える用途に役立ちますが、依存のモジュールは別に読み直します。

## 埋め込みモジュールを作る {#embedded-module}

`PYBIND11_EMBEDDED_MODULE(名前, m)` は C++ の中でモジュールを定義します。グローバルのスコープに書き名前が一意ならいくつでも作れます。

```cpp
PYBIND11_EMBEDDED_MODULE(fast_calc, m) {                         // Python から import fast_calc できる
  m.def("add", [](int i, int j) { return i + j; });
}

int main() {
  py::scoped_interpreter guard{};
  auto fast_calc = py::module_::import("fast_calc");
  int r = fast_calc.attr("add")(1, 2).cast<int>();               // 3
}
```

埋め込みモジュールは Python の組み込みのモジュールの一覧に入るので、純粋な Python のスクリプトからも `import` できます。公式の例はモジュールに属性を設定し、それを使う Python のファイルを `import` して、そのファイルの名前空間から結果を C++ に読み戻します。このマクロは GIL に関する印（`mod_gil_not_used()`・`per_interpreter_gil()`・`shared_gil()`）も受けます。

## インタープリターの寿命 {#lifetime}

古い `scoped_interpreter` を破棄した後で新しく作れば、インタープリターは再起動します。手動で制御するなら `py::initialize_interpreter()` と `py::finalize_interpreter()` です。pybind11 のモジュールは再初期化しても安全です。しかしサードパーティの拡張モジュールは、CPython が完全にはアンロードできないので、安全とは限りません。

2 つの `scoped_interpreter` を同時に作ったり初期化を二重に行ったりすると、致命的なエラーです。2 つ目のインタープリターが要るなら `py::scoped_subinterpreter` を使います。生の `Py_Initialize` と `Py_Finalize` は呼ばないでください。

## サブインタープリター {#subinterpreter}

サブインタープリターは同じプロセスの中の隔離されたインタープリターです。`pybind11/subinterpreter.h` に入っています。Python 3.12 以降ではそれぞれが独自の GIL を持つので、スレッドの間で本当に並行して動きます。メインのインタープリターを先に初期化し、全サブインタープリターより長く生かします。

`subinterpreter` はムーブできますがコピーできません。既定で構築したものは空のホルダーで、`subinterpreter::create()` が実体を作ります。作成と破棄の間はメインの GIL を一時的に取得します。どのスレッドでも有効でない状態で破棄します。`multiple_interpreters` の印を持つ埋め込みモジュールだけが、各サブインタープリターに自分のコピーを持ちます。印のないモジュールはサブインタープリターで `import` すると `ImportError` です。

```cpp
#include <pybind11/subinterpreter.h>
py::scoped_interpreter main_guard{};
{
  py::scoped_subinterpreter sub;                     // 作成と同時に有効になり、スコープを抜けると破棄される
  py::exec("print('in sub')");
}
```

`py::subinterpreter_scoped_activate` はスレッドが持つ GIL を放して、サブインタープリターの GIL を取得し、それを有効にします。スコープを抜けるとその GIL を放し、前のインタープリターと GIL があれば戻します。入れ子にできます。通常、活性化のたびに `PyThreadState` が作られて破棄されます。`subinterpreter_thread_state` は 1 つの状態を持つので、同じサブインタープリターに繰り返し入るスレッドが、状態を保てます。複数を交互に使うならサブインタープリターごとに 1 つ持ちます。作成・活性化・破棄を同じ OS スレッドで行い活性化が生きている間は破棄してはいけません。

`gil_scoped_acquire` と `gil_scoped_release` は現在有効なインタープリターに作用します。有効なものがない新しいスレッドでは `gil_scoped_acquire` がメインのインタープリターを有効にします。Python 3.12 ではサブインタープリターを作ったスレッドで破棄しなければなりません。3.13 以降は不要です。

### サブインタープリターを安全に使う {#sub-safe}

Python のオブジェクトをインタープリター間で共有しません。Python の例外を `subinterpreter_scoped_activate` のスコープの外へ漏らさず内側で捕まえます。状態はグローバルや static ではなく、各インタープリターの中（状態の辞書など）に持ちます。Python のオブジェクトを C++ の変数にキャッシュして、呼び出しをまたいで使うのもやめます。GIL とインタープリターの寿命の RAII オブジェクトを動かしたり無効化したりしません。複数の GIL と自分のロックの間のデッドロックに注意し、独立したインタープリターが同時に呼ぶ C++ のコードをスレッドセーフにします。free-threaded のビルドでは、サブインタープリターの作成と破棄が、stop-the-world を起こすことがあるので、長く動く C++ のスレッドは Python のスレッド状態から切り離します（[GIL・スレッド・その他](gil-misc.md)）。

## よくあるミス {#mistakes}

??? failure "インタープリターを起動する前に `py::print` を呼んで落ちる"
    `scoped_interpreter` を最初に作ります。

??? failure "`scoped_interpreter` のスコープの外で Python のオブジェクトを解放して落ちる"
    ガードより先に `py::object` などを破棄します。グローバルや static に持たせません。

??? failure "サードパーティの拡張をインタープリターの再起動の後で使って不安定になる"
    CPython は拡張を完全にアンロードできません。再起動を前提にしない設計にします。

## これだけ覚える {#summary}

- 実行ファイルを `pybind11::embed` にリンクし、`py::scoped_interpreter` で起動する
- `exec`・`eval`・`module_::import` で Python を呼び `PYBIND11_EMBEDDED_MODULE` で C++ を見せる
- インタープリターは 1 つ。二重起動は致命的。サブインタープリターは別の API

## 関連ページ

- [Python のオブジェクトと便利機能](python-objects.md)
- [GIL・スレッド・その他](gil-misc.md)
- [ビルドと導入](build.md)
