---
title: pybind11：CMake のコマンドとターゲット
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# pybind11：CMake のコマンドとターゲット

`pybind11_add_module` だけを呼べばたいていのモジュールはビルドできます。ところが、ビルドが遅いモジュールが大きい Python の検出を自分で制御したいといった事情が出てくると、「この関数が内部で何をしているか」「ほかにどんなターゲットがあるか」を知らないと手が出せません。

このページは pybind11 の CMake 設定ファイル（`pybind11Config.cmake`）に書かれたコマンド、ターゲット、変数、モードを説明します。基本の使い方は[ビルドとパッケージ](build.md)にあります。ここはその補足にあたりそちらで触れていない項目を中心にしています。

!!! tip "ポイント"
    ターゲットは `pybind11::module`（拡張モジュール用）、`pybind11::embed`（埋め込み用）、`pybind11::headers`（ヘッダーだけ）の 3 つを覚えます。コマンドは `pybind11_add_module` が本体で中で `pybind11_extension`（拡張子の設定）と `pybind11_strip`（シンボルの削除）を呼びます。ビルドの時間を縮めたいなら `PRECOMPILE` を試します。

!!! info "このページを読む前に"
    - [ビルドとパッケージ](build.md)（`find_package(pybind11)` と `pybind11_add_module`）

## 読み込み方と変数

pybind11 は `add_subdirectory(extern/pybind11)` かインストール済みのものを `find_package(pybind11 CONFIG)` で使います。どちらも機能は同じです。`find_package(pybind11 2.9 EXACT CONFIG REQUIRED)` のような版指定はリリース版以外では勧められていません。

見つかったときに設定される変数は次のとおりです。`pybind11_FOUND` は pybind11 と必要な要素がすべて見つかったかどうかです。`pybind11_VERSION` は `メジャー.マイナー.リリース` の形で `pybind11_VERSION_TYPE` は開発版なら `dev*`、リリースなら空です。`pybind11_INCLUDE_DIRS` は pybind11 と Python のヘッダーのディレクトリで、`pybind11_INCLUDE_DIR` は pybind11 のヘッダーだけです。`pybind11_SRC_DIR` は事前コンパイル（後述）のためのライブラリ ソースの場所です。`pybind11_DEFINITIONS` は `USING_pybind11`、`pybind11_LIBRARIES` は必要なコンパイル フラグと Python ライブラリです。`pybind11_LIBRARY` は空です。コンポーネントはありません。

探す場所の手がかりを渡す変数は `pybind11_DIR`（`pybind11Config.cmake` のあるディレクトリ）、`CMAKE_PREFIX_PATH`、環境変数 `PATH` です。`CMAKE_DISABLE_FIND_PACKAGE_pybind11` を設定すると `REQUIRED` でない `find_package(pybind11)` を無効にします。システムの pybind11 を使わずに内部のコピーを強制したいときに使えます。

## ターゲット

見つかると `IMPORTED` なインターフェース ライブラリが定義されます。

`pybind11::module` は拡張モジュール用で `pybind11::embed` は Python インタープリターを実行ファイルへ埋め込む用です。どちらも、Python のヘッダー、必要ならライブラリ、C++ の標準の指定を付けます。

上級者向けには次のターゲットがあります（どのモードでも使えます）。`pybind11::headers` は pybind11 のヘッダーと必要最小限のコンパイル要件だけです。`pybind11::pybind11` はそれに Python のヘッダーも加えます。`pybind11::python_link_helper` は `pybind11::module` のリンク部分だけで、CMake 3.15 未満向けです。`pybind11::thin_lto` と `pybind11::lto` は `INTERPROCEDURAL_OPTIMIZATION` の代わりです（`lto` は、Clang で thin LTO を避けます）。`pybind11::windows_extras` は MSVC に `bigobj` と `mp` を足します。

## 2 つのモード

Python の検出には 2 つのモードがあります。クラシック モードは CMake の古い検出パッケージ（`FindPythonInterp` と `FindPythonLibs`）を土台にします。FindPython モードは CMake 3.12 以降の `FindPython` を使います（3.15 以降を強く推奨）。CMake の最小または最大の版を 3.27 以降にすると、`FindPythonInterp` と `FindPythonLibs` がポリシー CMP0148 で削除されているので、FindPython が既定です。

pybind11 3.0 から、新しいモード（FindPython）が既定になりました。ただし、後方互換のために古い名前（`PYTHON_*`）と新しい名前（`Python_*`）の両方を用意しています。互換用の定義を避けるにはモードを明示します。`PYBIND11_FINDPYTHON` を `COMPAT` にして互換モードを明示することもできますが、CMakeLists を直すなら `ON` にするのが勧められています。将来は `ON` が既定になる可能性があります。

FindPython モードを有効にするには、pybind11 を探す前に `find_package(Python COMPONENTS Interpreter Development)` を呼ぶか `PYBIND11_FINDPYTHON` を `ON` にします。このモードでは基本のターゲットを使うか FindPython の道具を使えます。

```cmake
find_package(Python COMPONENTS Interpreter Development)
find_package(pybind11 CONFIG)

# pybind11 の方法
pybind11_add_module(MyModule1 src1.cpp)

# Python の方法（FindPython の関数）
Python_add_library(MyModule2 src2.cpp)
target_link_libraries(MyModule2 PUBLIC pybind11::headers)
set_target_properties(MyModule2 PROPERTIES
                                INTERPROCEDURAL_OPTIMIZATION ON
                                CXX_VISIBILITY_PRESET hidden
                                VISIBILITY_INLINES_HIDDEN ON)
```

自分でターゲットを作る場合、出力のシンボルを削除して小さくしたいときは `pybind11_strip` を使います。これがヘルパー関数を使わないと失うほぼ唯一の機能だと公式は述べています。クラシック モードでは `PythonLibsNew` の変数で Python の検出を `CMAKE_CXX_STANDARD` で標準の指定を操作します。拡張モジュールは `target_link_libraries(mylib PUBLIC pybind11::module)`、埋め込みは `target_link_libraries(myexe PUBLIC pybind11::embed)` です。

## pybind11_add_module のオプション

```cmake
pybind11_add_module(<target>
  [STATIC|SHARED|MODULE]
  [THIN_LTO] [OPT_SIZE] [NO_EXTRAS] [WITHOUT_SOABI]
  [PRECOMPILE|NO_PRECOMPILE]
  <files>...)
```

ライブラリの種類は `STATIC`・`SHARED`・`MODULE` から選べます。既定は `MODULE` です。

`OPT_SIZE` は `CMAKE_BUILD_TYPE` が `MinSizeRel` でなくても、サイズ優先で最適化します。モジュールのサイズが気になる配布物で使います。`THIN_LTO` は選択肢があるときに通常の LTO ではなく thin LTO を使います。`CMAKE_INTERPROCEDURAL_OPTIMIZATIONS` が設定されていると pybind11 の選択は無効になります。

`WITHOUT_SOABI` は SOABI（`cpython-312-x86_64-linux-gnu` のようなファイル名の部分）を無効にします。FindPython モードだけで使えます。`NO_EXTRAS` はすべての追加機能（LTO、シンボルの削除など）を無効にして、モジュールを作ったらすぐに終わります。

`PRECOMPILE` は `pybind11::precompiled` という静的ライブラリ（初回に作られます）にリンクします。pybind11 の内部の大きな部分を事前にコンパイルしておくので、モジュールが多いプロジェクトで、各モジュールのコンパイル時間を減らせます。`PYBIND11_PRECOMPILE` 変数で全体に有効にしたとき `NO_PRECOMPILE` で個別のターゲットだけ外せます。`STABLE_ABI` との併用は[安定 ABI](stable-abi.md)を見てください。

## そのほかのコマンド

`pybind11_precompile()` は同梱のソースから `pybind11::precompiled` 静的ライブラリを作ります（ビルド ツリーごとに 1 回）。`pybind11_add_module(... PRECOMPILE)` が呼んでくれるので自分のターゲットに `pybind11::precompiled` を直接リンクしたいときだけ、自分で呼びます。

`pybind11_strip(<target>)` はビルドしたあとにターゲットのシンボルを削除します（Linux と macOS）。`pybind11_add_module` が呼びます。`pybind11_extension(<target>)` はプラットフォームに合った Python の拡張モジュールの名前（拡張子）を設定します。これも `pybind11_add_module` が呼びます。

`pybind11_find_import(<module> [VERSION <number>] [REQUIRED] [QUIET])` は Python のモジュールがインストールされているかを調べます。PyPI に登録された名前を使います。`VERSION` で版を指定でき `REQUIRED` と `QUIET` も使えます。`NOPYTHON` モードが無効のときだけ使えます。結果として `module_VERSION` と `module_FOUND` が設定され有効なインストールが見つかると、結果をキャッシュします。ビルド時に NumPy が入っているかを確かめるような場面で使います。

```cmake
pybind11_find_import(numpy VERSION 1.26 REQUIRED)
message(STATUS "numpy ${numpy_VERSION}")
```

## 読んでいない範囲

内容は `tools/pybind11Config.cmake.in` の冒頭の文書コメントから整理しました。`pybind11Common.cmake` と `pybind11Tools.cmake` の中身（`PYBIND11_USE_CROSSCOMPILING` など内部の変数）は読んでいません。`pybind11_find_import` のコードは公式の書式の例をもとにした例で、実際には動かしていません。

## 関連ページ

- [pybind11（目次）](index.md)
- [ビルドとパッケージ](build.md)
- [安定 ABI](stable-abi.md)

## 参考資料

- pybind11 `tools/pybind11Config.cmake.in`（文書コメント）: <https://github.com/pybind/pybind11/blob/master/tools/pybind11Config.cmake.in>
- pybind11 公式ドキュメント「CMake helpers」: <https://pybind11.readthedocs.io/en/stable/cmake/index.html>
