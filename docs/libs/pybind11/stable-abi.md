---
title: pybind11：安定 ABI（abi3・abi3t）
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# pybind11：安定 ABI（abi3・abi3t）

Python の拡張モジュールはふつう Python のバージョンごとに別のファイルを作って配ります。3.11 用、3.12 用、3.13 用と対応する版が増えるたびにビルドと配布物が増えます。ゲームのツール（Blender のアドオン、パイプラインのスクリプト）を同僚に配るとき相手の Python のバージョンが違うだけで動かない、という事態が起こります。

CPython には「安定 ABI」（stable ABI）という仕組みがあります。ある版の Python 向けに作った拡張モジュールが、それ以降のすべての CPython で、再ビルドなしに読み込める約束です。pybind11 は CPython 3.12 以降で、これに対応しています。このページは公式ドキュメントの「Python stable ABI (abi3, abi3t)」の内容を整理します。

!!! tip "ポイント"
    `Py_LIMITED_API` を `0x030C0000`（3.12）以上にしてビルドすると、1 つの `*.abi3.so`（Windows は `*.pyd`）が複数の CPython で動きます。CMake なら `pybind11_add_module(example STABLE_ABI example.cpp)` です。ただし、埋め込み（`pybind11/embed.h`）とサブインタープリター（`pybind11/subinterpreter.h`）、`py::custom_type_setup` は使えません。

!!! info "このページを読む前に"
    - [ビルドとパッケージ](build.md)（`pybind11_add_module` と setuptools）
    - [GIL とそのほか](gil-misc.md)（フリー スレッド）

## 2 つの安定 ABI

`abi3` は CPython 3.12 以降向けの従来からある安定 ABI です。`Py_LIMITED_API` を `0x030C0000` かそれより新しい値に定義して作りプラットフォームごとに 1 つの `*.abi3.so` を配ります。

`abi3t` は CPython 3.15 で追加された 2 つ目の安定 ABI です（PEP 803）。フリー スレッド版と GIL 有効版の両方の CPython 3.15 以降で読み込める、1 つの `*.abi3t.so` を作れます。`Py_TARGET_ABI3T` を `0x030F0000`（3.15）以上に定義します。フリー スレッド版のヘッダーを使うときは、`Py_LIMITED_API` を指定するだけでも `abi3t` になります。フリー スレッド版の CPython には `abi3` がないためです。

PyPy、GraalPy、3.15 より前のフリー スレッド CPython には安定 ABI がなく、pybind11 はこの組み合わせをコンパイル時に拒否します。

## 有効にする

### CMake

`pybind11_add_module` に `STABLE_ABI` を付けます（CMake 3.26 以降と FindPython モードが必要です）。

```cmake
pybind11_add_module(example STABLE_ABI example.cpp)
```

ビルド ツリー全体の既定にしたいときは、`PYBIND11_STABLE_ABI` を設定します。対象の版は `PYBIND11_STABLE_ABI_VERSION` で選びます（既定は 3.12、`abi3t` のときは 3.15 に上がります）。フリー スレッド版の Python では、モジュールは常に `abi3t` になります。GIL 有効版の Python でも `abi3t` を作りたいときは `PYBIND11_ABI3T` を `ON` にします（素の CMake の場合だけです。ホイールのビルド ツールはビルドに使った Python からタグを決めます）。

```bash
cmake -S . -B build -DPYBIND11_STABLE_ABI=ON -DPYBIND11_ABI3T=ON
```

自分のプロジェクトで `find_package(Python)` を呼んでいるなら `Development.SABIModule` のコンポーネントを足します（pybind11 が Python を自分で探すときにだけ、自動で足されます）。`PRECOMPILE` は `STABLE_ABI` と併用できますが、1 つのビルド ツリーに安定 ABI の事前コンパイル モジュールと通常のものを混ぜることはできません。

### scikit-build-core

`pyproject.toml` に `wheel.py-api = "cp312"` を書きます（`abi3t` のホイールも欲しいときは `"cp312.cp315t"`）。これはホイールのタグを決めるだけです。ビルドに使う Python が古いあるいは CPython でないときは無視されます。そのため、`find_package(pybind11)` の前に CMake 側で `SKBUILD_SABI_COMPONENT` を見て `PYBIND11_STABLE_ABI` を ON にします。

```cmake
if(SKBUILD_SABI_COMPONENT)
  set(PYBIND11_STABLE_ABI ON)
  set(PYBIND11_STABLE_ABI_VERSION "${SKBUILD_SABI_VERSION}" CACHE STRING "")
endif()
find_package(Python REQUIRED COMPONENTS Interpreter Development.Module
             ${SKBUILD_SABI_COMPONENT})
```

`SKBUILD_SABI_VERSION` は scikit-build-core 0.11 以降が設定します。古い版では空で pybind11 の既定が使われます。

### setuptools

`Pybind11Extension` に `py_limited_api=True`（または `"3.13"` のような版）を渡します。モジュールは `*.abi3.so` になり `Py_LIMITED_API` が自動で定義されます。`abi3t` には `"3.15t"` のように `t` を付けます。このときは `Py_TARGET_ABI3T` が定義されモジュール名は `*.abi3t*.so` です。ホイールのタグは `setup()` の `options={"bdist_wheel": {"py_limited_api": "cp312"}}` で決めます。`bdist_wheel` は `"cp315t"` を拒否するので `"cp315"` を渡し、フリー スレッド版の Python でビルドして `abi3.abi3t` のタグを得ます。

### meson-python

`pyproject.toml` の `[tool.meson-python]` に `limited-api = true` を書き `py.extension_module()` に `limited_api: '3.12'` を渡します。Meson がその値から `Py_LIMITED_API` を定義します。ビルドに使う Python がフリー スレッドなら `'3.15'` にします。

### そのほかのビルド システム

すべての翻訳単位に `Py_LIMITED_API=0x030C0000` を定義し、バージョン固有の Python ライブラリ（Windows の `python3.lib` 以外）にリンクしないようにして、モジュールを `<name>.abi3.so`（Windows は `<name>.pyd`）と名づけます。`abi3t` では `Py_TARGET_ABI3T=0x030F0000` を定義し Windows では `python3t.lib` にリンクし、`<name>.abi3t.so` と名づけます。CPython 3.15 以降はプラットフォーム名を含む `.abi3-<platform>.so` や `.abi3t-<platform>.so` も読み込みます。3.12 から 3.14 は `.abi3.so` しか読み込みません。

## ホイールを作るときの注意

`abi3` のホイールは対象にする最も古い CPython でビルドします。3.15 以降でビルドすると、setuptools と CMake がモジュールに `.abi3-<platform>.so` という名前をつけるので、3.12 から 3.14 では読み込めなくなります。

`abi3t` のホイールはフリー スレッド版の CPython 3.15 以降でビルドします。GIL 有効版の Python では、scikit-build-core と setuptools が、モジュールが `abi3t` でもホイールに `abi3` のタグを付けるので、インストールはできるのに読み込めないホイールができます。

`setup.py` から CMake を呼ぶときは `-DPython_EXECUTABLE=<sys.executable>` を渡します。FindPython は既定ではフリー スレッド版のインタープリターを飛ばすので、GIL 有効版を見つけて `abi3t` のホイールに `abi3` のモジュールを入れてしまうことがあります。

`abi3` や `abi3t` のホイールの中の拡張モジュールは、すべて安定 ABI で作る必要があります。バージョン固有のモジュールが 1 つ混ざると、ホイールのタグが間違いになります。

## 使えるもの・使えないもの

C++ の API は同じで、違うのは使える機能と内部の実装です。クラス、関数、型変換、STL、NumPy、Eigen、`py::dynamic_attr()`、バッファ プロトコル、`py::gil_scoped_acquire` と `release`、`pybind11/chrono.h` は使えます。

`py::dynamic_attr()` はすべてのインスタンスに `__dict__` のスロット（ポインター 1 つ）を確保する形で動きます。`py::gil_scoped_acquire` と `release` は `PYBIND11_SIMPLE_GIL_MANAGEMENT` が強制され `disarm()` とスレッド状態の切り離しは使えません。`pybind11/chrono.h` は `datetime` の C API が安定 ABI にないので、フィールドを属性として読み `datetime` の型を呼んでオブジェクトを作ります。NumPy 連携（`numpy.h`）は `abi3t` では実行時に NumPy 2.5 以降が必要です。古い NumPy は 3.15 にもインストールされるので、`abi3t` のホイールには `numpy>=2.5` を要求します。

`py::metaclass(handle)` は制限つきです。メタクラスが `__new__` を定義していないこと `pybind11_type` より派生の浅いメタクラスは `pybind11_type` になること、すべての基底クラスのメタクラスが `pybind11_type` かその基底であることが条件です（`PyType_FromMetaclass()` が衝突を拒否するためです）。

次の 4 つは使えません。`py::custom_type_setup` はコールバックが `PyHeapTypeObject *` を受け取りますが、安定 ABI ではそれが不透明型だからです。`pybind11/embed.h`（埋め込み）は制限のない初期化関数を使います。`pybind11/subinterpreter.h` はスレッド状態とインタープリター状態のフィールドを読みます。GIL 保持のアサーション（`PYBIND11_ASSERT_GIL_HELD_INCREF_DECREF`）は `PyGILState_Check()` が安定 ABI にないので使えません。

## abi3t の違い

`abi3t` では `PyObject` と `PyModuleDef` が不完全型で、`PyMutex` と `PyUnstable_TryIncRef()` も使えません。そのため pybind11 はインスタンスごとのデータを PEP 697 のタイプ データ（`PyObject_GetTypeData()`）として持ちます。モジュールは `PyInit_<name>` ではなく PEP 793 の `PyModExport_<name>` で公開します。`PYBIND11_MODULE` の書き方は変わりませんが `py::module_::create_extension_module()`、`py::module_(name, doc)` コンストラクター、非推奨の `PYBIND11_PLUGIN` は使えません。エクスポートするシンボルを制限している場合（リンカーのバージョン スクリプト、`-exported_symbols_list`、`.def` ファイル）は `PyModExport_*` も公開に加えます。

内部の状態の保護には専用のオブジェクトへのクリティカル セクションを使います。インスタンスの登録簿から強い参照を安全に渡せるように登録されたインスタンスごとに弱参照を 1 つ持ちます。この弱参照は Python から見えます。`weakref.getweakrefcount()` が数えますしコールバックなしの `weakref.ref(obj)` はそれと同じオブジェクトを返します。

CPython のヘッダーは `abi3t` のビルドすべてで `Py_GIL_DISABLED` を定義します。そのため、このマクロは「コードがスレッド安全でなければならない」という意味しか持ちません。実行中のインタープリターがフリー スレッドかどうかは、実行時に `sys._is_gil_enabled()` や `sysconfig.get_config_var("Py_GIL_DISABLED")` で確かめます。

## ABI の分離

安定 ABI のモジュールと通常のモジュールは、同じプロセスに読み込めますが、pybind11 の内部状態は共有しません。内部状態の ID に `_abi3` か `_abi3t` のタグが付くからです。それぞれの種類が自分の型とインスタンスを登録するので、片方で束縛した型はもう片方からは不透明です。例外が `pybind11_conduit_v1` プロトコル（`include/pybind11/conduit/README.txt`）で、これが 2 つをつなぎます。C++ の ABI は変わらないので、`PYBIND11_PLATFORM_ABI_ID` は同じです。

## 実装上の違いと性能

CPython の構造体の配置が見えないので、pybind11 は直接フィールドを読んでいたところを公開関数に置き換えます。コストは小さく特定の操作だけに現れます。

型オブジェクトは `PyType_FromMetaclass()` と `PyType_Spec` で作られます。これは CPython 3.12 以降の通常のビルドでも既定です。以前の方法（`PyHeapTypeObject` のフィールドを直接埋める）を使うには、`PYBIND11_TYPE_CREATION_VIA_SPEC=0`（CMake なら `-DPYBIND11_TYPE_CREATION_VIA_SPEC=OFF`）を定義します。インスタンスの確保と解放は `PyType_GetSlot()` で `tp_alloc` と `tp_free` を引きます。束縛したクラスの属性の代入（`Type.static_prop = value`）は `_PyType_Lookup()` を使わず `__mro__` とクラスの辞書をたどります。属性の読み出しは影響を受けません。メソッドは pybind11 が持つ `instancemethod` 型と `types.MethodType` で束縛します。タプルとリストの要素アクセスは検査つきの関数を使います。`py::eval` と `py::exec` は `Py_CompileString()` と `PyEval_EvalCode()` で動き `py::eval_file` はファイルを Python 経由で読みます。

安定 ABI のモジュールはインポート時にインタープリターの版を確かめます。対象の版以降のどの CPython でも受け入れられます。

## 読んでいない範囲

このページの内容はすべて公式ドキュメントの `advanced/stable_abi.rst`（pybind11 の master ブランチ）から整理したものです。実際に abi3 ビルドして動作を確かめてはおらず各ビルド システム（scikit-build-core、meson-python）のバージョンごとの違いも確認していません。このページのコードは公式のスニペットの引用で、コンパイルしていません。

## 関連ページ

- [pybind11（目次）](index.md)
- [ビルドとパッケージ](build.md)
- [CMake のコマンドとターゲット](cmake-helpers.md)
- [GIL とそのほか](gil-misc.md)

## 参考資料

- pybind11 公式ドキュメント「Python stable ABI (abi3, abi3t)」（`docs/advanced/stable_abi.rst`）: <https://github.com/pybind/pybind11/blob/master/docs/advanced/stable_abi.rst>
- CPython「C API Stability」: <https://docs.python.org/3/c-api/stable.html>
