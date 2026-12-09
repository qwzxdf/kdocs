---
title: pybind11：型変換
tags:
  - 外部ライブラリ
---

# pybind11：型変換

Python の `list` を C++ の `std::vector<int>` で受け、`str` を `std::string` で受ける。この変換が自動で行われるおかげで、バインディングは短く書けます。ただし変換は**コピー**で、文字コードの約束事もあります。何がコピーされ、何が参照になるのかを知らないと、遅くなったり、書き込みが反映されなかったりします。

このページは、公式ドキュメントの「Type conversions」の全章（概要・文字列・STL・関数・chrono・カスタムキャスター。Eigen は[NumPy と Eigen](numpy-eigen.md)）を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [最初の一歩](basics.md)
    - [クラス](classes.md)

## 受け渡しの 3 つの形 {#overview}

C++ と Python の間でデータを渡す方法は、3 つに分かれます。

1. **C++ のネイティブ型を Python のラッパーで包む**: `py::class_` で公開したクラスです。データは C++ のままで、pybind11 が Python のラッパーを付けます。C++ に戻すとラッパーが外れます。
2. **Python のネイティブ型を C++ のラッパーで包む**: `list` や `tuple` を、`py::list` など `py::object` の仲間で受けます。変換されず、Python のリストを直接走査します。`py::list` のコピーは、Python の参照カウントに従います。
3. **両側でネイティブ型にして変換する**: `const std::vector<int>&` を引数にすると、Python のリストから新しい `vector` が作られ（コピー）、戻り値も新しい Python のリストにコピーされます。

3 番目は、小さな不変の値には十分ですが、大きな構造ではコストが高くなります。コピーを避けるには、1 番目の形（opaque 型）で、自動変換を上書きします。

### 組み込みの変換の一覧 {#list}

追加のヘッダーが要る型があります。

`pybind11/pybind11.h` だけで使えるのは、固定幅の整数・`size_t`・`float`・`double`・`bool`・文字型・C の文字列リテラル・`std::string` とその UTF-16、UTF-32、ワイド版・C++17 の文字列ビュー・`std::pair`・`std::tuple`・`std::reference_wrapper` です。

`pybind11/complex.h` は `std::complex<T>` です。`pybind11/stl.h` は、`std::array`・`vector`・`deque`・`valarray`・`list`・`map`・`unordered_map`・`set`・`unordered_set`・`optional`・`variant` です。`pybind11/stl/filesystem.h` は `std::filesystem::path` で、Python の `pathlib.Path` に変換され、入力では `os.PathLike`・`str`・`bytes` を受けます。`pybind11/functional.h` は `std::function`、`pybind11/chrono.h` は `std::chrono` の `duration` と `time_point`、`pybind11/eigen.h` は Eigen の `Matrix`・`Map`・`SparseMatrix` です。

## 文字列・バイト列・Unicode {#strings}

### Python から C++ へ {#str-in}

Python の `str` を `std::string` か `char*` の引数に渡すと、UTF-8 にエンコードされます。どの `str` も UTF-8 にできるので、失敗しません。C++ は文字コードを追跡しないので、プログラマーが管理します。公式は、UTF-8 に統一することを勧めています。値渡しか参照か、`const` かどうかで、挙動は変わりません。ターミナルが UTF-8 や絵文字を表示できず、変換は正しいのに見た目がおかしいこともあります。

`bytes` は、`std::string` や `char*` の引数に、変換なしで届きます。`str` を拒否して `bytes` だけを受けるには、引数を `py::bytes` にします。

### C++ から Python へ {#str-out}

返された `std::string` や `char*` は、有効な UTF-8 と仮定されて `str` にデコードされます（`bytes.decode('utf-8')` と同じ）。不正なデータなら `UnicodeDecodeError` です。ASCII は常に安全で、それ以外は有効な UTF-8 でなければなりません。`char*` は、ヌル終端でなければ、バッファーオーバーランです。

明示的な変換もできます。

```cpp
m.def("str_output", [](const std::string& latin1) {
  PyObject* p = PyUnicode_DecodeLatin1(latin1.data(), latin1.size(), nullptr);   // 新しい参照
  if (!p) throw py::error_already_set();           // 失敗したら例外にする
  return py::reinterpret_steal<py::str>(p);        // 所有権を取って py::str にする
});
m.def("return_bytes", []() { return py::bytes("\xba\xd0\xba\xd0"); });   // UTF-8 でない並びを bytes で返す
```

明示的な変換も、暗黙と同じオーバーヘッドです。Python の組み込みのコーデックは、新しい参照を返すので、`reinterpret_steal` が要ります。libiconv のようなライブラリで UTF-8 に直す方法もあります。

非対称な点に注意します。`bytes` は変換なしで `std::string` になりますが、`std::string` は `bytes` ではなく `str` に戻ります。UTF-8 でないバイト列は `UnicodeDecodeError` です。

### ワイド文字列 {#wide}

`std::wstring`・`wchar_t*`・`std::u16string`・`std::u32string` は、コンパイラーの型の大きさに応じて UTF-16 か UTF-32（ネイティブのエンディアン）で受けます。Windows の API を呼ぶときに便利です。

```cpp
m.def("set_window_text", [](HWND hwnd, std::wstring s) {
  ::SetWindowTextW(hwnd, s.c_str());               // UTF-16 のまま Windows の API に渡せる
});
```

Shift-JIS のようなマルチバイトの符号は、Python へ返す前に UTF-8・UTF-16・UTF-32 に直す必要があります。

### 文字（char）のリテラル {#char}

`char` や `wchar_t` の引数は、`str` の最初の 1 文字だけを受け、残りは無視します。戻り値の `char` は、1 文字の `str` になります。Python の整数は、文字に暗黙に変換されません。`pass_char(0x65)` は `TypeError` で、`pass_char(chr(0x65))` は動きます。8 ビットの整数が欲しければ、`int8_t` か `uint8_t` の引数にします。

見た目の 1 文字が複数のコードポイントのこともあります。合成済みの `é`（U+00E9）はそのまま渡りますが、`e` と結合アクセントに分解された並びは、`'e'` だけが渡り、結合文字が失われます。`unicodedata.normalize("NFC", ...)` で直せる場合もあります。タイ語のように、1 つのコードポイントに収まらない書記素もあり、C++ の 1 つの文字型では表せません。

### C++17 の文字列ビュー {#string-view}

C++17 では、`std::string_view` などが使えます。エンコードの規則は、対応する文字列型と同じです（`std::u16string_view` は UTF-16 を受けます）。ビューは所有しないので、寿命に気をつけます。

バインドした関数の呼び出しの間は、pybind11 が元の Python のオブジェクトを生かし続けます。自動変換される STL のコンテナの中のビューも同じです。関数から戻った後にビューを持ち続けてはいけません。ただし、生かすだけでは足りません。C++ が GIL を解放したり、Python に戻ったりすると、`bytearray` のサイズ変更などで中身が変わりえます。

呼び出しの外で直接 `py::cast()` する場合は、寿命の支えがありません。呼び出し側が、元のオブジェクトを生かして変えないようにします。ビューのコンテナでも、全要素に同じ規則です。一時的な要素を作る反復可能なオブジェクトを `cast` してはいけません。エンコードのように一時的な保管が要る変換は、ぶら下がるビューを返さず、呼び出しの外では `cast_error` を出します。

## STL のコンテナ {#stl}

`pybind11/stl.h` を取り込むと、`vector`・`deque`・`list`・`array`・`valarray`・`set`・`unordered_set`・`map`・`unordered_map` が、Python の `list`・`set`・`dict` と自動で変換されます。`std::pair` と `std::tuple` は、コアのヘッダーだけで動きます。

```cpp
#include <pybind11/stl.h>
void Scale(std::vector<double>& v, double k) { for (auto& x : v) x *= k; }
m.def("scale", &Scale);                             // Python のリストは変わらない（コピーが書き換わる）
```

Python と C++ の境界を越えるたびにコンテナがコピーされ、意味と性能に影響します。コピーしても、所有しない要素型（文字列ビューなど）に、データの所有権は付きません。入れ子の深さに制限はありません。

### C++17 のライブラリ型 {#cxx17}

`stl.h` は `std::optional` と `std::variant` も扱います（C++17）。C++14 では、使えれば `std::experimental::optional` です。C++11 の `boost::optional` などは、`optional_caster` を継承して `type_caster` を特殊化します。このコードは、変換が必要な全翻訳単位が読むヘッダーに置きます。`boost::variant` は、`variant_caster` で特殊化し、`apply_visitor` を呼ぶ `visit_helper` も特殊化します。対応するのは、Boost 1.56 以降の新しい実装です。

`variant` の変換は、オーバーロードの解決と同じ規則に従うので、並べる順番が重要です。`variant<int, bool>` では、Python の `bool` がどれも `int` に変換できるので、`bool` は選ばれません。`variant<bool, int>` にします。

## opaque 型 {#opaque}

テンプレートによる変換はデータをコピーするので、参照渡しの意味が失われます。`std::vector<int>&` に追加する関数を呼んでも、Python のリストは変わりません。`def_readwrite` で公開したコンテナのメンバーも、全体の代入は動きますが、Python 側の属性に `append` しても反映されません。巨大なリストのコピーは、高くつきます。

`PYBIND11_MAKE_OPAQUE(T)` は、その型の変換の仕組みを止め、中身をコピーせずに参照で渡せるようにします。グローバルのスコープ（名前空間の外）で、バインディングのコードより前に書きます。複数のファイルなら、全翻訳単位に、共通ヘッダー経由で入れます。

```cpp
PYBIND11_MAKE_OPAQUE(std::vector<int>);             // 全翻訳単位で、同じ宣言を共有する

py::class_<std::vector<int>>(m, "IntVector")        // Python から使える操作を、自分で定義する
    .def(py::init<>())
    .def("clear", &std::vector<int>::clear)
    .def("pop_back", &std::vector<int>::pop_back)
    .def("__len__", [](const std::vector<int>& v) { return v.size(); })
    .def("__iter__", [](std::vector<int>& v) { return py::make_iterator(v.begin(), v.end()); },
         py::keep_alive<0, 1>());                   // 反復の間、vector を生かす
```

opaque 型にしても、操作を定義する `py::class_` のバインディングが要ります。

### STL のコンテナを Python 風に公開する {#bind-vector}

`pybind11/stl_bind.h` の `py::bind_vector` と `py::bind_map` は、Python のコンテナにできるだけ近い振る舞いで公開します。先に `PYBIND11_MAKE_OPAQUE` で型を宣言します。

```cpp
#include <pybind11/stl_bind.h>
PYBIND11_MAKE_OPAQUE(std::vector<int>);
PYBIND11_MAKE_OPAQUE(std::map<std::string, double>);

py::bind_vector<std::vector<int>>(m, "IntVector");
py::bind_map<std::map<std::string, double>>(m, "StringDoubleMap");
```

バインディングは、要素の型が、`module_local` なしでバインド済みの独自の型でない限り、モジュールローカルになります。数値型・文字列・Eigen の型・まだバインドしていない型は、どれもローカルです。2 つのモジュールが同じ `std::vector<int>` を公開してぶつかるのを防ぐためです。`py::module_local()` で強制し、`py::module_local(false)` でグローバルにできます。グローバルにすると、同じコンテナ型を公開する別の pybind11 モジュールと、同時に読み込めません。

## std::function {#functional}

`pybind11/functional.h` で、`std::function` と Python の関数が行き来できます。

```cpp
#include <pybind11/functional.h>

int FuncArg(const std::function<int(int)>& f) { return f(10); }          // Python の関数を受ける
std::function<int(int)> FuncRet(const std::function<int(int)>& f) {
  return [f](int i) { return f(i) + 1; };                                  // 状態を持つラムダを返す
}
py::cpp_function FuncCpp() {
  return py::cpp_function([](int i) { return i + 1; }, py::arg("number"));  // 引数名を付けるには cpp_function
}

m.def("func_arg", &FuncArg);
m.def("func_ret", &FuncRet);
m.def("func_cpp", &FuncCpp);
```

Python では、`func_arg(lambda i: i * i)` が 100、`func_ret(square)(4)` が 17、`func_cpp()(number=43)` が 44 を返します。

関数を C++ と Python の間で渡すたびに、呼び出しを変換するラッパーが作られ、呼び出しごとに費用がかかります。C++ → Python → C++ と繰り返すと、ラッパーが積み重なり、性能が大きく落ちえます。ただし、状態を持たない関数（関数ポインターやキャプチャなしのラムダ）を、公開した別の C++ の関数に渡すときは、元の C++ のポインターが取り出されるので、往復のオーバーヘッドがありません。GUI や非同期ネットワークのライブラリのコールバックを結び付けるのに役立ちます。

## chrono {#chrono}

`pybind11/chrono.h` で、C++11 の chrono の型と Python の datetime が変換されます。Python の `float`（`time.monotonic()` の値など）も、duration として使えます。

C++11 のクロックは 3 種類です。`system_clock` は現在の日時で、OS の時計が調整されると変わるので、壁時計向きです。`steady_clock` は一定の速さで進み、調整されません。時間の計測向きで、値は暦の日付に対応せず、起動からの時間のことがよくあります。`high_resolution_clock` は最高の分解能で、system か steady の別名なので、得られる Python の型は環境で変わります。

C++ から Python へ: `system_clock::time_point` は `datetime.datetime`（ローカル時刻でタイムゾーンなし）。`duration` は `datetime.timedelta`（マイクロ秒より細かい精度は、0 に向かって丸められ失われる）。他のクロックの `time_point` は、クロックの起点からの経過の `timedelta` です。

Python から C++ へ: `datetime.datetime`・`date`・`time` は `system_clock::time_point`（タイムゾーンは無視されナイーブ扱い）。`timedelta` は `duration`（マイクロ秒の精度）か、他のクロックの `time_point`（起点からの経過）。`float` は `duration`（秒として `duration_cast`）か、他のクロックの `time_point`（起点からの秒）です。

## カスタムの型キャスター {#custom}

組み込みにない型を、変換できるようにします。例として、2 つの `double` を持つ `Point2D` を、2 つの浮動小数点の `Sequence` から受け、`tuple[float, float]` で返します。

```cpp
struct Point2D { double x, y; };

namespace pybind11::detail {
template <> struct type_caster<Point2D> {
  // value メンバーなどを作るマクロ。io_name は入力と出力の型ヒント
  PYBIND11_TYPE_CASTER(Point2D, io_name("Sequence[float]", "tuple[float, float]"));

  // Python → C++。成功なら true
  bool load(handle src, bool /*convert*/) {
    if (!py::isinstance<py::sequence>(src)) return false;     // シーケンスでなければ失敗
    auto s = py::reinterpret_borrow<py::sequence>(src);
    if (s.size() != 2) return false;                           // 長さが 2 でなければ失敗
    value.x = s[0].cast<double>();                             // 要素を double にする（数でなければ例外）
    value.y = s[1].cast<double>();
    return true;
  }

  // C++ → Python。ポリシーと親は、この例では使わない
  static handle cast(const Point2D& p, return_value_policy, handle) {
    return py::make_tuple(p.x, p.y).release();                 // 所有権を手放して返す
  }
};
}

m.def("negate", [](Point2D p) { return Point2D{-p.x, -p.y}; });   // negate([1.0, -1.0]) は (-1.0, 1.0)
```

`type_caster<T>` の特殊化は実装の詳細ですが、公式が明示的に許しています。`PYBIND11_TYPE_CASTER` は、`T` 型の `value` メンバーなどを作るマクロです。`io_name` の最初の文字列が入力の型ヒント、2 番目が戻り値の型ヒントです。上のコードは、公式の例の趣旨に沿って、確かめずに書き直したもので、`load` の検査の細部は公式と異なります。

守るべき点があります。`PYBIND11_TYPE_CASTER` を使う型は、既定で構築できなければなりません（`load()` の前に `value` が既定構築されるため）。`load()` が Python のオブジェクトを指す所有しないビューを作るなら、`loader_life_support::try_add_patient(owner)` で、呼び出しの間オーナーを生かせます（呼び出しの外では false）。一時的なオーナーを作るなら、厳密な `add_patient(owner)` を使い、呼び出しの外では `cast_error` になります。どちらも、呼び出しの後までビューを持たせる仕組みではありません。これらは `detail` の補助で、キャスターの実装者向けです。

拡張モジュールの全翻訳単位が、同じカスタムキャスターを宣言しなければなりません。違うと ODR 違反で、未定義の動作です。`Sequence[float]` は、長さの情報を失います。公式は `Annotated[Sequence[float], 2]` を提案しています。

## よくあるミス {#mistakes}

??? failure "C++ の関数で `std::vector&` に追加したのに、Python のリストが変わらない"
    自動変換はコピーです。`PYBIND11_MAKE_OPAQUE` と `bind_vector` で参照渡しにします。

??? failure "`variant<int, bool>` で、`True` を渡すと `int` になる"
    変換はオーバーロードと同じ順序で試されます。`variant<bool, int>` に並べ替えます。

??? failure "`PYBIND11_MAKE_OPAQUE` を書いたファイルと書かなかったファイルが混在して、動作がファイルで変わる"
    全翻訳単位に同じ宣言を入れます。共通ヘッダーにまとめます。

??? failure "Python から `bytes` を渡したのに、戻りが `str` で、`UnicodeDecodeError`"
    `std::string` は `str` に戻ります。`bytes` で返したいなら `py::bytes` を返します。

## これだけ覚える {#summary}

- 自動変換はコピー。大きなデータは opaque 型・`bind_vector`・NumPy で参照にする
- 文字列は UTF-8 が基本。`bytes` と `str` の往復は非対称
- 独自の型は `type_caster` の特殊化。全翻訳単位で同じ宣言にする

## 関連ページ

- [NumPy と Eigen](numpy-eigen.md)
- [クラス](classes.md)
- [Python のオブジェクトと便利機能](python-objects.md)
