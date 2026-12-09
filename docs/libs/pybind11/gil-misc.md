---
title: pybind11：GIL・スレッド・その他
tags:
  - 外部ライブラリ
---

# pybind11：GIL・スレッド・その他

重い計算を C++ で走らせている間、Python の他のスレッドも動かしたい。ところが Python には **GIL**（グローバルインタープリターロック）があり、Python のオブジェクトに触れるスレッドは同時に 1 つだけです。GIL の扱いを間違えるとデッドロックか参照カウントの破壊によるクラッシュになります。

このページは公式ドキュメントの「Advanced topics: Miscellaneous」と、FAQ のうちビルド以外の項目と非推奨の節を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [関数の詳細](functions.md)（`call_guard`）
    - [仮想関数とコンストラクター](virtual.md)（トランポリン）

## 便利マクロの注意 {#macros}

`PYBIND11_OVERRIDE_*` などのマクロはプリプロセッサーが処理し、型を理解しません。`MyReturnType<T1, T2>` のようにカンマを含むテンプレート引数は、マクロの引数を誤って分けます。型の別名を作るか `PYBIND11_TYPE(...)` で包んで避けます。`PYBIND11_MAKE_OPAQUE` にはどちらの回避策も要りません。

## GIL {#gil}

Python から pybind11 経由で C++ に入った時点で、GIL はすでに保持されています。pybind11 が暗黙に手放すことは、ありません。`std::function` のコールバックと `PYBIND11_OVERRIDE` のマクロは、Python を呼ぶ前に GIL を取得します。他の C++ のコードが Python の状態に触れるときは、自分で取得と解放をします。

```cpp
class PyAnimal : public Animal {
 public:
  using Animal::Animal;
  std::string go(int n) override { PYBIND11_OVERRIDE_PURE(std::string, Animal, go, n); }
};

void CallGo(Animal* a) {
  py::gil_scoped_release release;                    // 長い C++ の処理の間、GIL を手放す
  for (int i = 0; i < 3; ++i) a->go(3);              // 内部で OVERRIDE が GIL を取り直す
}
// 同じことを、バインディング側で宣言する簡単な書き方
m.def("call_go", &CallGo2, py::call_guard<py::gil_scoped_release>());
```

`py::gil_scoped_release` を作るとスコープの間 GIL を解放し、`py::gil_scoped_acquire` は取得します。長い計算の間に GIL を放さないと他の Python のスレッドが止まります。放している間は Python のオブジェクトに触ってはいけません。

### GIL の典型的な間違い {#gil-errors}

次の点を確かめます。pybind11 のオブジェクトを**グローバル変数**にしたりそのコンストラクターやデストラクターで pybind11 を呼んだりしていないか。遅延初期化にしてプログラムの終了で意図的にリークさせます。pybind11 のオブジェクトを C++ の構造体のメンバーにしていないか。構造体をコピーすると参照カウントが増え GIL が要ります。デストラクターが Python を呼んでいないか。例外処理の最中に予想しない所で走ることがあります。ブロックスコープの static の初期化子が Python を呼んでいないか。デッドロックしえます。デバッグビルドでは参照カウントの誤りに対する追加の assert が有効になります。

## free-threading {#free-threading}

pybind11 は実験的な free-threaded Python 3.13 以降に対応します。`PYBIND11_MODULE` の第 3 引数に `py::mod_gil_not_used()` を渡すとそのモジュールが参加します。「コードはスレッドセーフである」という約束の印で、モジュール自体は free-threaded のブランチ向けにビルドします。この印は通常のビルドを壊しません。

## サブインタープリターの対応 {#subinterp}

Python 3.12 以降でサブインタープリターは安定しています。`py::multiple_interpreters::per_interpreter_gil()` を第 3 引数以降に渡すと対応を宣言します。初期化関数はモジュールを `import` する各インタープリターで 1 回ずつ走ります。Python のオブジェクトをインタープリター間で共有しません。グローバルや static の状態を避け状態はインスタンス・`globals()`・インタープリターの状態の辞書に持ちます。Python のオブジェクトを C++ の変数にキャッシュしません。各インタープリターは独自の GIL を持ち複数が同時に動けるので、スレッドセーフも要ります。ほかの印は従来の単一 GIL の `multiple_interpreters::shared_gil()` と既定の `multiple_interpreters::not_supported()` です。

## 並行性と並列性 {#concurrency}

サブインタープリターの安全と free-threading の安全は、独立です。前の値を返しつつ更新する `calc_next()` を 4 通りに書いた例が、公式にあります。

1. static の `size_t` の種: どちらでも安全ではありません。
2. `std::atomic` と compare-exchange のループ、`mod_gil_not_used()`: free-threading では安全ですが、状態が共有されるのでサブインタープリターでは安全ではありません。
3. 状態を `py::globals()` に置き `per_interpreter_gil()`: サブインタープリターでは安全ですが、同期がないので free-threading では安全ではありません。
4. `py::scoped_critical_section` を globals の辞書にかけ両方の印: 両方で安全です。

警告があります。クリティカルセクションを入れ子にしたり `std::mutex` などの他のロックと組み合わせたりしません。Python 3.13 では同じロックをもう一度取ると、いったん放して取り直すので辞書のアクセスには `std::mutex` を使います。3.14 で直っています。

## シーケンス・イテレーター・スライスのバインディング {#sequences}

シーケンス型をバインドして `__len__`・`__iter__`・スライスなどを持たせる方法の例は、リポジトリの `tests/test_sequences_and_iterators.cpp` にあります。公式のこのページはコードを載せずそこを指しています。

## 複数の拡張モジュールにまたがる {#multi-module}

`basic` モジュールの `Pet` を別のモジュールで継承する `Dog` を作るとします。基底を `py::module_::import("basic").attr("Pet")` から `py::object` で取り `py::class_<Dog>` に渡す方法と先に `basic` を `import` しておいて `py::class_<Dog, Pet>` と書く方法があります。どちらも、循環した依存では失敗します。可視性を隠した（`-fvisibility=hidden`）ビルドではモジュールをまたぐ型を `PYBIND11_EXPORT` で公開します。任意のデータを文字列のキーで `py::set_shared_data` と `py::get_shared_data` を使って共有もできます。ただし、同じ版の pybind11 でビルドしたモジュールの間だけです。

## モジュールのデストラクター {#module-destructor}

pybind11 はモジュールの終了フックを持ちません。回避策が 4 つあります。モジュールの属性 `_cleanup` に後始末のコールバック付きのカプセルを置く方法は、インスタンスがまだあるうちに走る可能性があり属性を呼ばれる心配もあります。型のオブジェクトにカプセルを付ける方法は、その型のインスタンスが全部回収された後にだけ走ります。後始末のコールバック付きの弱参照を意図的にリークさせて、コールバックを登録したままにする方法もあります。`atexit` への登録は PyPy でも動きます（PyPy は終了時にオブジェクトを回収しません）。

## ドキュメントの生成 {#sphinx}

Sphinx は pybind11 のシグネチャと docstring を読んで、ドキュメントを作れます。参考になるのは `python_example` のリポジトリです。docstring にタブ文字を使いません。複数行の docstring には生の文字列リテラルを使い字下げをそろえます。`py::options` でシグネチャの生成を制御できます（`disable_function_signatures()`・`disable_enum_members_docstring()`・`disable_user_defined_docstrings()`）。この設定は options のオブジェクトが生きている間に作られたバインディングだけに適用され、初期化関数の終わりで元に戻ります。

### docstring に C++ の型が出る {#docstring}

docstring は `.def()` を呼んだ時点で作られます。まだ登録されていない型は `ns::Bar` のように C++ の名前で出ます。関数が引数や戻り値で使う前に `py::class_` で型を登録します。

```cpp
py::class_<Foo>(m, "Foo");                           // 先にクラスを全部登録する
py::class_<Bar>(m, "Bar");
// そのあとで、コンストラクターや関数を結び付ける
```

### 内側の型ヒント {#typing}

`pybind11/typing.h` の型付きラッパーは docstring に要素の型を出します。`py::typing::List<py::str>` は `list[str]` になります。使える型は `Tuple<Args...>`・`Dict<K, V>`・`List<V>`・`Set<V>`・`Callable<Signature>` です。ヒントだけでコンパイル時にも実行時にも強制されません。

## 非推奨：py::enum_ {#enum}

`py::enum_` は PEP 435 互換でないので、非推奨です。新しいバインディングは `py::native_enum`（v3）を使います。使い方は[クラス](classes.md#enums)にまとめました。

## FAQ {#faq}

ビルド以外の項目です。

**参照や可変のポインターで値を変える関数**: `int`・`str`・`float` は不変なので、バインドした関数で呼び出し元の値は変わりません。回避策は 2 つです。値を独自の可変の型で包む。または、出力をタプルで返すラムダをバインドする（たとえば、`int&` を増やして 123 を返す関数を戻り値と更新後の整数の組を返すラムダに直す）。

**長い処理で Ctrl-C を効かせる**: Python は、GIL が放されるまで割り込みを延ばします。長い C++ の関数はループの中で `PyErr_CheckSignals()` を定期的に呼び非 0 なら `py::error_already_set` を投げて `KeyboardInterrupt` を伝えます。エラーを消すのは普通は望む動作ではありません。

**メモリリークを探す**: 疑わしいコードを無限ループに入れ `top` で常駐メモリ（`RES`）を見ます。数秒で安定すればリークなし増え続ければリークです。マシンがスワップを始める前に止めます。

**引用の仕方**: 公式の FAQ は、Wenzel Jakob・Jason Rhinelander・Dean Moldovan の 3 名を著者とする 2017 年の BibTeX を載せています。

## 解説していない公式の章 {#not-covered}

このシリーズでは変更履歴（Changelog）・アップグレードガイド（Upgrade guide）・ベンチマーク（Benchmark）・リファレンス（Reference）・CMake の補助（CMake helpers）の各ページは、読んでいないので解説していません。公式のサイトを参照してください。

## よくあるミス {#mistakes}

??? failure "GIL を放したまま Python のオブジェクトに触って、まれにクラッシュする"
    `gil_scoped_release` の間は Python のオブジェクトの参照カウントも触れません。触る前に `gil_scoped_acquire` を作ります。

??? failure "グローバルの `py::object` が、終了時にクラッシュする"
    終了のときにはインタープリターがすでに破棄されています。遅延初期化にして意図的にリークさせます。

??? failure "長い C++ の処理の間、Python の別のスレッドが固まる"
    `py::call_guard<py::gil_scoped_release>()` を付けて計算の間 GIL を放します。

## これだけ覚える {#summary}

- Python から入った C++ は GIL を持っている。長い処理は `gil_scoped_release` か `call_guard` で放す
- グローバルの pybind11 のオブジェクトと Python を呼ぶデストラクターは避ける
- free-threading とサブインタープリターは、別々の印と別々の安全性

## 関連ページ

- [pybind11（C++ と Python の連携）](index.md)
- [インタープリターの埋め込み](embedding.md)
- [例外](exceptions.md)
