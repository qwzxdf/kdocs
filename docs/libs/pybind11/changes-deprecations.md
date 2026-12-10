---
title: pybind11：バージョンごとの変更・アップグレード・非推奨
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# pybind11：バージョンごとの変更・アップグレード・非推奨

数年前に書いたバインディングを新しい pybind11 に上げると、「ビルドは通るのに警告が大量に出る」「CMake が突然 Python を見つけられない」「別のモジュールと型が共有できない」といったことが起こります。原因は非推奨になった API、CMake の既定の変更、ABI の更新のどれかであることがほとんどです。

このページは公式の Changelog、Upgrade guide、Deprecated の 3 つから、移行で引っかかりやすい所を拾って説明します。全部の変更を翻訳するものではありません。

!!! tip "ポイント"
    v3.0 は ABI が変わったので、pybind11 を使う拡張モジュールは全部再ビルドします。CMake の既定は FindPython モードになりました。v2 の警告が出ていたものは、3.x のうちに消える可能性があります。`py::enum_` は `py::native_enum` へ `PYBIND11_OVERLOAD*` は `PYBIND11_OVERRIDE*` へ移します。

!!! info "このページを読む前に"
    - [ビルドとパッケージ](build.md)
    - [クラスの束縛](classes.md)（`py::enum_` と `py::native_enum`）

## v3.0 で変わったこと

v3.0（2025 年 7 月）は ABI を更新した最初の大きな版です。Unix ではほぼ何年かぶりの必須の更新で、v2.13 でビルドした拡張と ABI の互換がありません。pybind11 を使うモジュール同士で型を共有するならすべて v3.0 で再ビルドします。

主な新機能は 4 つです。`py::smart_holder`（`std::unique_ptr` と `std::shared_ptr` の双方向の変換。`py::classh<T>` は `py::class_<T, py::smart_holder>` の略記）、`PYBIND11_MODULE` のマルチフェーズ初期化（PEP 489）とサブインタープリター対応、`py::native_enum`（C++ の列挙体を標準の `enum.Enum` として公開する。使うには `<pybind11/native_enum.h>` を明示的に含める）、`py::warnings`（Python の警告）です。ほかに束縛した関数が pickle できるようになりました（`multiprocessing` などで使えます）。サポートの面では Python 3.14 と 3.14t、GraalPy、PyPy 3.11 が加わり Python 3.7、PyPy 3.8 と 3.9、CMake 3.15 未満が外れました。

### 移行の勧め

公式はまずバージョンだけを上げて、バインディングのコードは最小限しか変えないことを勧めています。多くのプロジェクトはそれで動きます。しばらく安定を見てから新機能を少しずつ取り入れます。`py::class_` を `py::classh` に一括で置き換えるのは、`smart_holder` を試す第一歩として有効です。ビルドの失敗で `std::shared_ptr` ホルダーを外すべき場所が分かり実行時の失敗で、基底と派生が絡む場所の協調した修正が必要な所が分かります。`py::bind_vector` と `py::bind_map` の `holder_type` は既定が `std::unique_ptr` なので、`smart_holder` を使うには `py::bind_vector<VecType, py::smart_holder>` のように指定します。`py::enum_` から `py::native_enum` への移行も急がず少しずつ進めます。

CMake を使っているなら `PYTHON_*` の変数を `Python_*` に直します。`set(PYBIND11_FINDPYTHON ON)` が使えるか確かめてください（何年も前から対応していて、互換用の変数と警告を避けられます）。v3.0 以降、`PYTHON_*` 変数を設定してもビルドには影響しません。

### つまずきやすい所

めったに起きませんが次の 2 つが公式に挙げられています。

1 つ目は C++ の列挙体を独自の型キャスターで Python に渡している場合です。キャスターがテンプレートのとき `py::native_enum` との衝突を避けるために `type_caster_enum_type_enabled` を `std::false_type` に特殊化します。`PYBIND11_HAS_NATIVE_ENUM` のガードは v2 との互換が要るときだけ付けます。

2 つ目は `std::shared_ptr` や `std::unique_ptr` の変換のために `copyable_holder_caster` または `move_only_holder_caster` を自作している場合です。同様に `copyable_holder_caster_shared_ptr_with_smart_holder_support_enabled` と `move_only_holder_caster_unique_ptr_with_smart_holder_support_enabled` を `std::false_type` に特殊化します（ガードは `PYBIND11_HAS_INTERNALS_WITH_SMART_HOLDER_SUPPORT`）。この 2 つのキャスターは文書にはありませんが 2017 年から存在します。

## v3.0 より後の版

v3.1.0（2026 年 8 月）では、Python 3.8 と MSVC 2017 のサポートが終わり最低版が Python 3.9 になりました。厳密モードの数値変換が PEP 484 に合わせて変わり `float` が `int` を受け付け、`complex` が `int` と `float` を受け付けます。サブインタープリター向けに `subinterpreter_thread_state`（サブインタープリターの `PyThreadState` を再利用できる RAII ラッパー）が加わりました。`py::mod_gil_used()` が `py::mod_gil_not_used(false)` の置き換えの書き方として入りました。

修正された不具合には `py::print` が `sys.stdout = None` のときに落ちる問題、`std::string_view` の寿命の問題（一時的な供給元から読んだときだけ生かす）、`gil_safe_call_once_and_store` のデータ競合、`py::subinterpreter::create()` が現在のスレッド状態なしで呼ばれたときの落ちる問題、負のステップのスライスでの `__delitem__` などがあります。v3.0.4（2026 年 4 月）には、Eigen 5 のあるテスト ビルド、`scoped_ostream_redirect` のムーブ、Python 3.13 以降の `py::dynamic_attr()` の走査の修正があります。v3.2.0 は読んだ時点で開発中です。

## v2.x の移行メモ

Upgrade guide の v2 の項目から、今でも引っかかりやすいものを選びます。

v2.12 では NumPy 2.x に対応しました。`dtype.flags()` が `uint64`、`dtype.alignment()` が `ssize_t` になり `PyArray_GetArrayParamsFromObject` が使えなくなりました。NumPy 2 では既定の整数型 `"int_"`（と `"uint"`）が `ssize_t` になる（64 ビット Windows では `long` と別物）点にも注意します。NumPy 1.x だけを当面サポートしたいなら `PYBIND11_NUMPY_1_ONLY` をすべての翻訳単位で一貫して定義します（将来は削除される予定です）。

v2.9 では `py::make_simple_namespace` を `py::module_::import("types").attr("SimpleNamespace")` に置き換えるよう案内されました。型キャスターの `_(...)` は `const_name(...)` が読みやすいとされています。

v2.7 より前は `py::str` が `PyUnicodeObject` も `PyBytesObject` も持て、`py::isinstance<str>()` が `py::bytes` でも `true` でした。v2.7 以降は `py::str` が Unicode だけで、`py::isinstance<str>()` は `py::str` でだけ `true` です。移行の途中の逃げ道として `PYBIND11_STR_LEGACY_PERMISSIVE` がありますが、将来は消えます。直す場所は `py::bytes` のつもりで `py::str` を使っていた所と `py::bytes` が `str` として判定されることに頼っていた所（`|| py::isinstance<bytes>(obj)` を足す）です。

v2.6 では `PYBIND11_OVERLOAD*` と `get_overload` を `PYBIND11_OVERRIDE*` と `get_override` に置き換えます。`py::module` は `py::module_` に改名されました（古い名前は typedef で残っています）。`py::module_` の公開コンストラクターは非推奨で、`PYBIND11_MODULE` か `module_::create_extension_module` を使います。サブクラスで `__init__` の呼び出しを忘れると、エラーが投げられます。`py::bytes` などへ無効なキャストをすると `py::type_error` です。`h.get_type()` は `py::type::of(h)` になりました。`enum` に `__str__` が最初から定義されたので、上書きするなら `py::prepend()` を付けます。`__eq__` だけを定義して `__hash__` を定義しないと `__hash__` が `None` になります（`py::hash` で定義できます）。`py::array` のコンストラクターは符号つき整数をとるので、`py::ssize_t` にキャストします。

CMake 側の v2.6 の変更は、`PYBIND11_CPP_STANDARD` が非推奨で `CMAKE_CXX_STANDARD` を使う標準を指定しないときはコンパイラの既定（ただし C++11 未満にはしない）、`pybind11::module` を直接使うときは `CMAKE_CXX_VISIBILITY_PRESET hidden` 以上を設定する、`pybind11_add_module` の `SYSTEM` は何もしない `PYTHON_EXECUTABLE` がないとき仮想環境（`venv`・`virtualenv`・`conda`）を優先するです。v2.11 では CMake の最低版が 3.5 になり 3.27 以降を最小か最大にすると `FindPythonInterp` がなくなるので、FindPython の使用か `PYBIND11_FINDPYTHON` の設定が勧められました。

## 非推奨一覧

Deprecated の文書にある、3.0 より前に非推奨になった機能です。3.x の間にマイナー リリースで削除される可能性があります。3.x で警告が始まったものは、少なくとも 4.0 まで残ります。旧→新の対応を引く表です。

| 古い書き方 | 置き換え | 警告 |
| --- | --- | --- |
| `handle::call(...)` | `operator()(...)` | コンパイラ |
| `py::base<T>()` | `py::class_<T, Base>` | コンパイラ |
| `handle::check()` | `handle::operator bool()` | コンパイラ |
| `Name::check()` | `py::isinstance<Name>(obj)` | コンパイラ |
| `object(handle, bool)` | `py::reinterpret_borrow` / `reinterpret_steal` | コンパイラ |
| `array_t<T>(handle, bool)` | `array_t<T>::ensure()` | コンパイラ |
| `obj.attr(...)` を `bool` に | `py::hasattr(obj, ...)` | コンパイラ |
| `obj[key]` を `bool` に | `obj.contains(key)` | コンパイラ |
| `obj.str()` | `py::str(obj)` | コンパイラ |
| `handle::operator==` | `obj1.is(obj2)` | コンパイラ |
| `PYBIND11_PLUGIN` | `PYBIND11_MODULE` | コンパイラ |
| `py::module_(name, doc)` | `PYBIND11_MODULE` など | コンパイラ |
| `obj.get_type()` | `py::type::handle_of(obj)` | コンパイラ（3.0〜） |
| `PYBIND11_OVERLOAD*` | `PYBIND11_OVERRIDE*` | コンパイラ（3.2〜） |
| `py::exception<T>::operator()(msg)` | `py::set_error(exc, msg)` | コンパイラ |
| `py::arg_t<T>` | `py::arg_v` | コンパイラ（3.2〜） |
| `py::detail::_(...)` | `py::detail::const_name(...)` | コンパイラ（3.2〜） |

ほかに `py::metaclass()`（引数なし）は 2.1 から既定なので書かなくてよく、`error_already_set::clear()` は何もしないので消し `#include <pybind11/common.h>` は `<pybind11/pybind11.h>` にします。古い placement-new の `__init__` と `__setstate__` は、`py::init(...)` と `py::pickle(...)` に直します（デバッグ ビルドの実行時にだけ警告されます）。`py::capsule(value, destructor)` のうち `PyCapsule_Destructor`（`void (*)(PyObject *)`）をとる版は `py::capsule(value, name, destructor)` に置き換えます（`void (*)(void *)` の版は非推奨ではありません）。`get_type_overload` は型つきポインターをとる `get_override(const T *, name)` に置き換えます。CMake では `PYBIND11_CPP_STANDARD` と `PYTHON_VERSION` の入力（`PYBIND11_PYTHON_VERSION` が後継）が警告の対象です。

3.0 以降に非推奨になったものは次のとおりです。FindPythonLibs モード（`PYBIND11_FINDPYTHON=ON` の FindPython モードに移る。警告はまだありません）、`py::enum_`（`py::native_enum` に移る）、`py::module_::module_def`（`PyModuleDef` に移る。3.2 からコンパイラの警告）、`py::mod_gil_not_used(bool)`（`py::mod_gil_not_used()` か `py::mod_gil_used()` に移る。3.1 から）です。C++11 のサポートも非推奨で、少なくとも C++14 を使うよう案内されています。FindPythonLibs も将来削除され既定のモードが `"compat"` から `"new"` に変わります。

### py::enum_ と py::native_enum の違い

`py::enum_` が非推奨なのは PEP 435 と互換でないためです。値は `==` で比べます（Python の習慣の `is` では比べません）。`.name` が値の名前を返し `str(enum)` は `'Pet.Cat'` のように所属も含みます。`py::arithmetic()` を付けると比較とビット演算ができる列挙体になります。新しく書くなら `py::native_enum` を選びます（[クラスの束縛](classes.md)）。

## 読んでいない範囲

Changelog の v3.0.0 の項は主要な新機能だけを読みました。v3.0.1 から v3.0.3、v2.13 以前の項目の個別の修正は読んでいません。Upgrade guide の v2.2 以前（`PYBIND11_PLUGIN` から `PYBIND11_MODULE` への移行の詳細、古い placement-new の書き換え）は、表の要点しか載せていません。このページのコードはありません。

## 関連ページ

- [pybind11（目次）](index.md)
- [ビルドとパッケージ](build.md)
- [クラスの束縛](classes.md)
- [GIL とそのほか](gil-misc.md)
- [CMake のコマンドとターゲット](cmake-helpers.md)

## 参考資料

- pybind11 公式ドキュメント「Changelog」「Upgrade guide」「Deprecated」（`docs/changelog.md`、`docs/upgrade.rst`、`docs/advanced/deprecated.rst`。master ブランチ）: <https://pybind11.readthedocs.io/en/stable/changelog.html>、<https://pybind11.readthedocs.io/en/stable/upgrade.html>、<https://pybind11.readthedocs.io/en/stable/advanced/deprecated.html>
