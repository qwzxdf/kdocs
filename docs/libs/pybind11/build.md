---
title: pybind11：ビルドと導入
tags:
  - 外部ライブラリ
---

# pybind11：ビルドと導入

pybind11 のコードを書いても、Python が読める形の DLL に作れなければ使えません。Python 拡張のビルドには拡張子（`.pyd` や `.so`）、リンクする Python のライブラリ、コンパイラーのフラグなど独特の約束があります。pybind11 はこれらを助ける仕組みを一通り持っています。

このページは公式ドキュメントの「Installing the library」「Build systems」と、FAQ のビルドに関する項目を日本語で解説します。コマンドや CMake のコードは公式の説明に沿って書き直したもので、**実行して確かめてはいません**。

## 導入 {#installing}

=== "Visual Studio"

    pybind11 はヘッダーのみのライブラリです。Git を使うプロジェクトではサブモジュールにするのが公式の勧めです。

    ```text
    git submodule add -b stable ../../pybind/pybind11 extern/pybind11
    git submodule update --init
    ```

    `extern/` の下に置いて `extern/pybind11/include` をインクルードパスに加えるかビルドシステムの連携を使います。相対 URL は GitHub を前提にしています。他のサーバーでは完全な HTTPS か SSH の URL を使います。

=== "vcpkg"

    Microsoft の依存関係の管理ツールです。公式の説明は vcpkg を clone して `bootstrap-vcpkg` を実行し、`vcpkg integrate install` のあと `vcpkg install pybind11` とする手順です。ポートは Microsoft のスタッフとコミュニティが維持しています。古いときは vcpkg のリポジトリに issue か pull request を出します。Visual Studio のマニフェスト方式（`vcpkg.json`）は、[外部ライブラリの入れ方](../../vs/libraries.md)にあります。

=== "CMake"

    CMake からは、下の[CMake の節](#cmake)の `find_package` か `add_subdirectory` で使います。

=== "PyPI"

    `pip install pybind11` で普通の Python のパッケージとして入ります。全体への導入には `pip install "pybind11[global]"` を使いますが、システムの Python では勧められません（`/usr/local/include/pybind11` と `/usr/local/share/cmake/pybind11` にファイルを書き込むため）。仮想環境か `pyproject.toml` の中で使います。

=== "conda-forge"

    `conda install -c conda-forge pybind11` で入ります。

=== "Homebrew"

    `brew install pybind11` が使えます（macOS の Homebrew と Linux の Linuxbrew）。他のパッケージ管理ツールやコミュニティの配布は、repology.org に一覧があります。

## CMake（`pybind11_add_module`） {#cmake}

CMake を使うのが最も一般的です。`CMakeLists.txt` で最低の CMake のバージョン・プロジェクト・pybind11 の検索を書き、`pybind11_add_module` でソースを指定します。

```cmake
cmake_minimum_required(VERSION 3.15)
project(gamecore LANGUAGES CXX)

# 導入済みの pybind11 を使う場合
find_package(pybind11 CONFIG REQUIRED)
# サブモジュールで持つ場合は、代わりに次の 1 行
# add_subdirectory(extern/pybind11)

pybind11_add_module(gamecore src/module.cpp src/player.cpp)   # Python 用の拡張を作る
```

`pybind11_add_module` は `add_library` を包んだ関数で Python 用のフラグと正しい拡張子を設定します。既定では `MODULE` として作られます。`SHARED` を指定すれば他のコードがリンクできる動的ライブラリになります。LTO（リンク時最適化）は既定で有効です。`THIN_LTO` を付けると使えるときに ThinLTO を優先します。`OPT_SIZE` はそのターゲットのバイナリーサイズを減らします。`NO_EXTRAS` は最適化を外しますが一般には勧められません。

### find_package と add_subdirectory {#find}

`find_package(pybind11 CONFIG REQUIRED)` は導入済みのコピーを使います。先に CMake でビルドとインストールを行っておきます。`add_subdirectory` はプロジェクトのツリーに pybind11 を埋め込みます。

Python の検出には FindPython のモードがあります。pybind11 より前に `find_package(Python ... COMPONENTS Interpreter Development)` を呼びます。`PYBIND11_FINDPYTHON` を設定すれば pybind11 がその呼び出しをします。`libpython` がない manylinux 風のイメージでは、`Development.Module`（CMake 3.18 以降）を使います。

C++ の標準は `CMAKE_CXX_STANDARD` で Python のバージョンは `PYBIND11_PYTHON_VERSION` で、厳密なインタープリターは `PYTHON_EXECUTABLE` で選べます。コマンドラインでは `-D` で渡します。

### インターフェースのターゲット {#targets}

使えるターゲットは `pybind11::headers`、拡張モジュール用の `pybind11::module`、埋め込み用の `pybind11::embed`、`pybind11::lto`、`pybind11::thin_lto`、`pybind11::windows_extras`、`pybind11::opt_size` です。補助関数の `pybind11_extension()` は正しい拡張子を設定し、`pybind11_strip()` はシンボルを取り除きます。`PYBIND11_NOPYTHON` を設定すると Python との連携をすべて無効にします（scikit-build の `PythonExtensions` の中などで使います）。

埋め込み（実行ファイルから Python を使う）では、実行ファイルを `pybind11::embed` にリンクします。Python のヘッダーとライブラリが、追加の設定なしで付いてきます（[インタープリターの埋め込み](embedding.md)）。

## pip でビルドする（scikit-build-core） {#skbuild}

`pyproject.toml` にビルドの要件として `scikit-build-core` と `pybind11` を書きバックエンドを scikit-build-core にします。`[project]` に名前と版を書き PyPI に公開するならメタデータをさらに足します。`pip`、`build`、cibuildwheel、uv から同じように使えます。

## meson-python {#meson}

`meson.build` でプロジェクトの宣言・Python の導入の取り込み・pybind11 の依存の検索・`extension_module` の呼び出しを書きます。`pyproject.toml` では `meson-python` と `pybind11` を要件にし、バックエンドを `mesonpy` にします。プロジェクトは git か mercurial の管理下に置く必要があります。Meson は pkg-config の対応を通じて pybind11 を依存として使えます。

## setuptools {#setuptools}

`setup.py` で `Pybind11Extension` を使います。`build_ext` のコマンドを上書きして対応する最も高い C++ の標準を探させます。pybind11 をビルドに取り込む方法は、`pyproject.toml` のビルド要件（推奨）・`setup_requires`（非推奨）・`setup_helpers.py` の手動コピーです。

`ParallelCompile` はビルドを並列にして速くします。`naive_recompile` は変更のないファイルを再ビルドしませんが、ヘッダーの変更は見ません。`intree_extensions` はソースツリーの中の単一ファイルのモジュールの拡張を自動で作ります。ソース配布には `MANIFEST.in` が要ります。

## cppimport {#cppimport}

インポートのフックで `import` した名前に対応する C++ のソースをその場で拡張モジュールにコンパイルして、ソースの隣に置きます。試作に便利です。

## 手動でビルドする {#manual}

pybind11 はヘッダーのみなので、インクルードパスとコンパイラーのフラグがあれば足ります。Linux では `-shared -fPIC` を付け `python3 -m pybind11 --includes` が出すインクルードのフラグを使います。拡張子は `python3 -m pybind11 --extension-suffix` で分かります。macOS では動的検索のリンカーフラグも付けます。`--cflags`・`--ldflags`・`--file` の補助は GCC や Clang の簡単な試験向けです。

Linux と macOS では `libpython` にリンクしません。シンボルはモジュールの読み込み時に解決されます。Windows では Python の `.lib` にリンクします。

## Bazel とバインディングの自動生成 {#others}

Bazel では別のリポジトリの `pybind11_bazel` を使います。バインディングを自動で作る外部のツールもあります。Binder は LLVM と Clang で C++ を解析して作ります。AutoWIG も Clang で解析し、Mako のテンプレートでラッパーを作ります。semiwrap はラップ作業の多くを自動化し、Meson のビルドファイルや Python からの継承のためのトランポリンも作れます。litgen はヘッダーのドキュメントを引き継ぐバインディングを作ります（公開する API が C++14 互換であること）。

## ビルドの FAQ {#faq-build}

公式の FAQ のうちビルドに関する項目を挙げます。

- **ビルド時間を減らしたい**: バインディングのコードを複数のソースファイルに分けます。各ファイルが初期化関数を公開し、メインの `PYBIND11_MODULE` から呼びます。1 つの翻訳単位のメモリが減り並列にビルドでき 1 つのクラスを変えたときの再ビルドが短くなります。
- **「Recursive template instantiation exceeded maximum depth of 256」**: コンパイラーのフラグでテンプレートの深さを上げます（GCC と Clang なら `-ftemplate-depth=1024`）。C++14 のテンプレートのメタプログラミングで、関数の署名を作るためです。
- **可視性の警告（`-Wattributes`）**: たいてい `-fvisibility=hidden` が足りません。pybind11 は内部のコードを隠しますが、`py::object` のような型を公開するコードで、この警告が出ることがあります。このフラグは異なる版の pybind11 でビルドしたモジュールの間でシンボルがぶつかるのも防ぎ、バイナリーを小さくします。
- **バイナリーを小さくしたい**: テンプレートのメタプログラミングが非常に長い名前を作り、コード本体より大きくなることがあります。GCC と Clang では `-fvisibility=hidden` で、外から要らないシンボルを隠します。MSVC は既定で隠します。
- **CMake が違う Python を検出する**: `CMakeCache.txt` を消し `-DPYTHON_EXECUTABLE` で、使うインタープリターを指します。CMake 3.18.2 以降では `-DPYBIND11_FINDPYTHON=ON` で新しい FindPython の対応を使うのが勧められます。
- **CMake と pybind11 で Python の検出が食い違う**: pybind11 が CMake の `FindPythonInterp` と `FindPythonLibs` を置き換えるため、両方を使うとぶつかります。CMake の Python のモジュールをやめて pybind11 の検出に任せるか、先に CMake の検出を呼びます。あるいは `PYBIND11_FINDPYTHON` を有効にします。`PYBIND11_NOPYTHON` を TRUE にすれば検索を飛ばしますが、`pybind11_add_module` のような補助が使えずターゲットは自分で作ります。
- **`import` でインタープリターが落ちる／「dynamic module does not define init function」**: `PYBIND11_MODULE` の名前が、拡張のファイル名（接尾辞を除く）と合っているか確かめます。それでも直らなければコンパイルしたのとは別の Python のバージョンで `import` しています。「Symbol not found: `__Py_ZeroStruct`」や「SystemError: dynamic module not initialized properly」も、同じ原因です。

## よくあるミス {#mistakes}

??? failure "`.pyd` を作ったのに `import` できない"
    ファイル名とモジュール名が違うか Python が探すパスにありません。`PYBIND11_MODULE(gamecore, m)` なら `gamecore.pyd` にします。

??? failure "Release の Python に Debug の拡張を読ませて落ちる"
    ビルド構成（Debug か Release）と x64 か x86 を、Python のものと合わせます。

## これだけ覚える {#summary}

- 導入はサブモジュール・pip・conda・vcpkg。ビルドは CMake の `pybind11_add_module` が基本
- 拡張モジュール名とファイル名を合わせる。Python のバージョンと構成をそろえる
- ビルドが遅いならバインディングを複数のファイルに分け `-fvisibility=hidden` を付ける

## 関連ページ

- [pybind11（C++ と Python の連携）](index.md)
- [最初の一歩](basics.md)
- [インタープリターの埋め込み](embedding.md)
