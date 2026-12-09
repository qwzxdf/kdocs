---
title: pybind11：最初の一歩
tags:
  - 外部ライブラリ
---

# pybind11：最初の一歩

C++ の関数を 1 つ Python から呼べるようにする。pybind11 の入口はそれだけで、残りの機能（クラス、継承、NumPy）は、すべてこの延長です。関数に名前を付け、引数に名前と既定値を付け、変数を見せる。ここまでの書き方を押さえれば、以降のページが読みやすくなります。

このページは、公式ドキュメントの「First steps」を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [pybind11（C++ と Python の連携）](index.md)
    - [ビルドと導入](build.md)

## ヘッダーと名前空間 {#header}

例では、2 行を前提にします。

```cpp
#include <pybind11/pybind11.h>   // Python.h を含むので、どのファイルでも最初に取り込む
namespace py = pybind11;         // 慣習の別名
```

機能によっては追加のヘッダーが要ります（`stl.h`・`functional.h`・`chrono.h`・`eigen.h` など）。必要なページで示します。

## 単純な関数のバインディング {#function}

```cpp
int Add(int i, int j) { return i + j; }           // 実装

PYBIND11_MODULE(example, m) {                     // モジュール名は引用符なし
  m.doc() = "pybind11 example plugin";            // モジュールの説明
  m.def("add", &Add, "A function that adds two numbers");   // 公開名、関数、説明
}
```

`PYBIND11_MODULE` は、Python が `import` したときに走る初期化関数を定義するマクロです。第 1 引数がモジュール名、第 2 引数が `py::module_` 型の変数で、ここにバインディングを作ります。`module_::def` は、関数を Python に見せます。

引数の型と戻り値の型は、テンプレートのメタプログラミングで推論されます。宣言を手で繰り返す必要はありません。構文は Boost.Python の借用ですが、実装は別物です。ヘッダーのみで、特別なライブラリへのリンクも、中間の変換の手順もありません。実際のプロジェクトでは、実装とバインディングのコードを別のファイルに置くのが普通です。

```python
>>> import example
>>> example.add(1, 2)
3
```

## キーワード引数 {#kwargs}

関数が多くの引数を持つなら、Python では名前で渡したくなります。`py::arg` で引数に名前を付けます。

```cpp
m.def("add", &Add, "A function which adds two numbers",
      py::arg("i"), py::arg("j"));                // i と j という名前を付ける
```

名前は、生成される docstring とシグネチャにも出ます。`example.add(i=1, j=2)` と書けるようになります。短縮形の `_a` リテラルもあります。`using namespace pybind11::literals;` を書くと、`"i"_a` が使えます（リテラルだけが取り込まれ、他の名前は持ち込まれません）。

```cpp
using namespace pybind11::literals;
m.def("add", &Add, "i"_a, "j"_a);
```

## 既定の引数 {#defaults}

pybind11 は、C++ の既定の引数の値を、関数の型情報から読み取れません。そのため `py::arg("名前") = 値` で、明示します。

```cpp
m.def("add", &Add, "A function which adds two numbers",
      py::arg("i") = 1, py::arg("j") = 2);        // add() は 3 を返す
// "j"_a = 2 のように、_a の形にも、既定値が付けられる
```

宣言した既定値は、ドキュメントのシグネチャにも出ます。

## 変数の公開 {#variables}

`m.attr(...)` で値を公開します。組み込みの型と一般のオブジェクトは、代入のときに自動で変換されます。明示的に変換したいときは `py::cast` を使います。

```cpp
m.attr("the_answer") = 42;                        // int は自動で Python の int になる
py::object world = py::cast("World");             // 明示的な変換
m.attr("what") = world;                           // Python からは example.what
```

```python
>>> import example
>>> example.the_answer
42
>>> example.what
'World'
```

## 対応するデータ型 {#types}

多くの型は、そのまま引数・戻り値・`py::cast` の引数に使えます。一覧は[型変換](type-conversion.md)にあります。

## 公式の例の試験 {#tests}

公式は、リポジトリのテストを、動く例として読むことを勧めています。コンパイルして動かすには、Linux では Python の開発ヘッダー（`python3-dev`）と CMake を入れ、`build` ディレクトリーで `cmake ..` と `make check -j 4` を実行します。Windows は Visual Studio 2019 以降のみが対象で、`cmake ..` のあと `cmake --build . --config Release --target check` を実行します。すべてのテストが失敗するなら、Python とテストのプロセッサーの種類とビット数（x86 か x86_64）が合っていません。Windows で x86_64 を狙うには `cmake -A x64 ..` です。

## よくあるミス {#mistakes}

??? failure "`PYBIND11_MODULE` の名前と、出力のファイル名が違う"
    `import` で「dynamic module does not define init function」が出ます。接尾辞を除いたファイル名を、モジュール名と合わせます。

??? failure "既定の引数を C++ に書いたのに、Python で引数が必須になる"
    pybind11 は、C++ の既定値を読み取れません。`py::arg("j") = 2` で明示します。

## これだけ覚える {#summary}

- `PYBIND11_MODULE(名前, m)` の中で `m.def("名前", &関数)` と書く
- 引数の名前は `py::arg("i")`、既定値は `= 値` で、明示する
- 変数は `m.attr("名前") = 値` で見せる

## 関連ページ

- [pybind11（C++ と Python の連携）](index.md)
- [関数の詳細](functions.md)
- [クラス](classes.md)
