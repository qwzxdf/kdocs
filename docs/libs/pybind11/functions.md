---
title: pybind11：関数の詳細
tags:
  - 外部ライブラリ
---

# pybind11：関数の詳細

C++ の関数がポインターを返したとき、そのオブジェクトを後始末するのは C++ なのか Python なのか。Python と C++ はオブジェクトの寿命の管理が違うので、ここを曖昧にすると、二重解放やぶら下がりのクラッシュになります。pybind11 は、戻り値のポリシーと呼び出しのポリシーで、この責任を指定させます。

このページは、公式ドキュメントの「Advanced topics: Functions」を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [最初の一歩](basics.md)（`def`、`py::arg`）

## 戻り値のポリシー {#return-policy}

`def()` に渡す `py::return_value_policy` で、戻り値の扱いを決めます。既定は `automatic` です。

```cpp
static Data data;                                  // グローバルな実体
Data* get_data() { return &data; }                 // ポインターを返す

// 既定の automatic だと、ポインターは take_ownership 扱い。Python が data を delete しようとして落ちる
m.def("get_data", &get_data, py::return_value_policy::reference);   // 参照として渡す
```

ポリシーは、次のとおりです。

`take_ownership` は、Python が所有し、参照カウントが 0 になったら削除します。C++ も削除したり、ヒープに確保されていなかったりすると、未定義の動作です。`copy` は、Python がコピーを持つので、両者の寿命が切り離されます。比較的安全です。`move` は、中身を Python が所有する新しいインスタンスへムーブします。寿命は切り離されます。

`reference` は、所有せずに参照します。寿命は C++ が管理し、参照されたまま削除すると未定義の動作です。`reference_internal` は、左辺値の参照かポインターの戻り値に対して、親（`self`）を、戻り値が生きている間は生かし続けます。そうでなければ `move` になります。プロパティの getter の既定です。

`automatic` は、ポインターなら `take_ownership`、右辺値参照なら `move`、左辺値参照なら `copy` になります。`py::class_` の型の既定です。`automatic_reference` は、ポインターが `reference` になる以外は `automatic` と同じです。C++ から Python を呼ぶときと、`pybind11/stl.h` のキャスターの既定です。

プロパティにも付けられます。`def_property` で、getter と setter の両方に指定するか、`cpp_function` で関数ごとに指定します。setter は戻り値のポリシーをほとんど使わないので、両方に書く略記が便利です。

無効なポリシーは、初期化されていないメモリへのアクセスや、二重解放を起こし、再現しないバグやセグメンテーション違反になります。ポリシーは、pybind11 がまだ見ていないインスタンスにだけ適用されます。型とアドレスがすでに知られていれば、既存の Python のラッパーが返ります。スマートポインターなら、C++ と Python の両方の参照を数えられるので、多くの問題を避けられ、ポリシーは要りません。

## 追加の呼び出しのポリシー {#call-policy}

呼び出しのポリシーは、引数と戻り値の関係を表します。戻り値のポリシーと組み合わせられます。

### keep_alive {#keep-alive}

`py::keep_alive<Nurse, Patient>()` は、`Nurse` がガベージコレクションされるまで、`Patient` を生かします。番号は 1 始まりで、0 が戻り値を表します。メソッドでは 1 が `this` で、通常の引数は 2 から始まります。

```cpp
py::class_<List>(m, "List")
    .def("append", &List::append,
         py::keep_alive<1, 2>());                  // 引数 2 を、this（リスト）が生きている間は生かす
```

`Nurse` が `None` なら何もしません。pybind11 の型でない場合は、弱参照をサポートしている必要があり、そうでなければ例外が出ます。番号を間違えると `RuntimeError: Could not activate keep_alive!` が出ます。コンストラクターでも同じ番号づけで、0 は `void` として扱います。Boost.Python の custodian と ward に相当します。

### call_guard {#call-guard}

`py::call_guard<T>()` は、呼び出しの前後を守るスコープガードを置きます。`T` は既定で構築できる型です。よく `py::gil_scoped_release` と組み合わせます。複数あれば、左から順に作られ、逆順に破棄されます。

```cpp
m.def("long_job", &LongJob, py::call_guard<py::gil_scoped_release>());   // 実行中は GIL を手放す
```

## Python のオブジェクトを引数にする {#objects}

`py::dict` などのラッパー型を、そのまま引数にできます。C++ から、ネイティブの Python のオブジェクトを走査したり調べたりできます。

```cpp
void PrintDict(const py::dict& d) {
  for (auto item : d)                              // キーと値の組を走査する
    std::cout << "key=" << std::string(py::str(item.first))
              << ", value=" << std::string(py::str(item.second)) << "\n";
}
```

## `*args` と `**kwargs` {#args-kwargs}

`py::args` と `py::kwargs` が、可変長の位置引数とキーワード引数を受けます。`py::args` は `py::tuple` を、`py::kwargs` は `py::dict` を継承しています。

```cpp
void Generic(py::args args, const py::kwargs& kwargs) {   // kwargs は最後に置く
  for (auto a : args) std::cout << std::string(py::str(a)) << " ";
  if (kwargs) for (auto kv : kwargs) { /* キーと値 */ }
}
m.def("generic", &Generic);                        // args と kwargs には py::arg を付けない
```

`py::kwargs` は最後の引数でなければなりません。`py::args` の後ろの引数は、キーワード専用になります。

## 既定の引数、再訪 {#defaults}

既定値は、宣言の時点で Python のオブジェクトに変換されます。そのため、型がすでにバインドされていなければ、例外が出ます。シグネチャの表示には `__repr__` が使われるので、定義しておくと見やすくなります。または `py::arg_v` で、表示用の文字列を自分で決めます。ヌルポインターの既定値は、`nullptr` を目的のポインター型にキャストして渡します。

```cpp
.def("set_owner", &Pet::SetOwner,
     py::arg("owner") = static_cast<Owner*>(nullptr))   // nullptr の既定値は型を付けて書く
```

## キーワード専用の引数 {#kw-only}

Python の裸の `*` に相当するのが `py::kw_only()` です（2.6 以降）。その後ろの引数は、キーワード専用になります。

```cpp
m.def("f", &F, py::arg("a"), py::kw_only(), py::arg("b"));   // f(a, *, b)
```

`py::args` の後ろの引数は、暗黙にキーワード専用になります。2.9 以降は、`py::args` と組み合わせられます。

## 位置専用の引数 {#pos-only}

`py::pos_only()` は、Python 3.8 の `/` と同じ位置専用の引数を、どの版でも作れます（2.6 以降）。キーワード専用とも組み合わせられます。

```cpp
m.def("g", &G, py::arg("x"), py::pos_only(), py::arg("y"));   // g(x, /, y)
```

## 変換しない引数 {#noconvert}

引数は、`__float__` や `__index__`、暗黙の変換、Eigen や NumPy のキャストなどで、暗黙に変換されることがあります。`.noconvert()` で、それを止めます。

```cpp
m.def("floats_only", [](double f) { return 0.5 * f; }, py::arg("f").noconvert());
```

`float` と `double` は、`noconvert` でも、`float` か `int` を受けます（PEP 484 に合わせた動作）。`std::complex<float>` は、`complex`・`float`・`int` を受けます。`noconvert` が 1 つでもあるなら、全引数に `py::arg` を付けて数を合わせます。`__float__` を持つオブジェクトは、変換する版なら通りますが、変換しない版は `TypeError` で拒否されます。

## None の許可と禁止 {#none}

独自型とホルダー型のポインター引数は、既定で `None` を受け、`nullptr` として渡します。`.none(true)` か `.none(false)` で、明示します。

```cpp
m.def("process", &Process, py::arg("pet").none(false));   // None を渡すと TypeError
```

`.none(true)` でも、`None` が `nullptr` になるのは、独自型と opaque 型だけです。組み込みや STL の型へのポインターはコピーされ、`None` を拒否します。省略できる値には、`std::optional<T>` を使います。

## オーバーロードの解決順序 {#overload}

pybind11 は、2 回の走査をします。まず各オーバーロードを、変換なしで試します。どれも合わなければ、変換ありで試します（`noconvert` の引数を除く）。どちらも失敗すると、`TypeError` です。各回の中では、登録した順に試します。`py::prepend()`（2.6 以降）は、オーバーロードを先頭に移します。

```cpp
m.def("f", [](int x) { return x; });
m.def("f", [](double x) { return x * 2; }, py::prepend());   // 先に試される
```

pybind11 は、必要な変換の数でオーバーロードを順位づけしません。変換なしで合うものと、変換が要るものを分けるだけです。

## テンプレート関数 {#template}

実体化していないテンプレートはバインドできません。`m.def("set", &set)` はコンパイルが通りません。実体化ごとに、同じ名前（オーバーロードとして扱われます）か、別の名前でバインドします。

```cpp
template <typename T> void Set(T v);
m.def("set", &Set<int>);                           // 同じ名前でオーバーロードにする
m.def("set", &Set<std::string>);
m.def("set_int", &Set<int>);                       // 別の名前にする方法もある
```

## よくあるミス {#mistakes}

??? failure "ポインターを返す関数が、プログラムの終了時に落ちる"
    既定の `automatic` は、ポインターを `take_ownership` にして、Python が `delete` します。静的な実体なら `reference`、親が持つなら `reference_internal` を指定します。

??? failure "リストに要素を足したのに、要素が先に消える"
    `keep_alive<1, 2>` で、要素の寿命を、コンテナに結び付けます。

??? failure "`py::kwargs` の後ろに引数を書いて、コンパイルエラー"
    `py::kwargs` は最後に置きます。

## これだけ覚える {#summary}

- 戻り値のポリシーで、誰が後始末するかを決める。ポインターの既定は `take_ownership`
- 寿命の依存は `keep_alive`、前後の処理は `call_guard`
- 引数は `kw_only`・`pos_only`・`noconvert`・`none(false)` で細かく制御できる

## 関連ページ

- [最初の一歩](basics.md)
- [クラス](classes.md)
- [GIL・スレッド・その他](gil-misc.md)
