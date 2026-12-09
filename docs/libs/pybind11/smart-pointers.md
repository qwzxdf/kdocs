---
title: pybind11：スマートポインター
tags:
  - 外部ライブラリ
---

# pybind11：スマートポインター

C++ では `std::unique_ptr` や `std::shared_ptr` で所有権を表します。これらを Python との間で受け渡すと、「Python が持つ参照」と「C++ が持つ所有権」の 2 つが絡み、かなり複雑になります。pybind11 は、`py::class_` の**ホルダー型**で、この扱いを選ばせます。

このページは、公式ドキュメントの「Smart pointers & py::class_」を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [クラス](classes.md)
    - [関数の詳細](functions.md)（戻り値のポリシー）

## ホルダー型とは {#holder}

`py::class_` は、省略可能なテンプレート引数として、ホルダー型を受けます。省略すると、型 `T` のホルダーは `std::unique_ptr<T>` です。注意点は、ある C++ の型 `T` と、その派生型の全部が、**同じホルダー型**を使わなければならないことです。

## py::smart_holder {#smart-holder}

v3 で入った、pybind11 内蔵のホルダーです。公式は、ほとんどの場面で勧められるとしています。ただし既定にはならず、既定にする予定もないとされています。

```cpp
py::class_<Example, py::smart_holder>(m, "Example");     // こう書くか
py::classh<Example>(m, "Example");                        // 短縮形（文字数が同じで差分がきれい）
```

特徴は、次のとおりです。同じ型の `std::unique_ptr<T>` と `std::shared_ptr<T>` の双方向の変換ができます。Python のオブジェクトを `std::unique_ptr<T>` として C++ へ渡すと、安全に所有を手放します。トランポリン（C++ の仮想関数を上書きする Python のサブクラス）のオブジェクトを、どちらのスマートポインターで渡しても、スマートポインターが生きている間は、関連する Python のオブジェクトも生き続けます。`std::enable_shared_from_this` に完全に対応します。

## std::unique_ptr {#unique}

既定のホルダーで、たいていの場面で動きます。

```cpp
std::unique_ptr<Example> CreateExample() { return std::make_unique<Example>(); }
m.def("create_example", &CreateExample);             // 既定のホルダーで動く
```

注意点が 2 つあります。基底と派生の扱いに `reinterpret_cast` を使うので、厳密には未定義の動作です。また、`std::unique_ptr` を C++ から Python へ渡す方向しかサポートしません。逆に、`std::unique_ptr<Example>` を引数に取る関数は、既定のホルダーでは失敗します。`py::class_<Example, py::smart_holder>` なら動きます。同じ `reinterpret_cast` は `smart_holder` にもありますが、`smart_holder` がテンプレートでないので、安全とされています。

## std::shared_ptr {#shared}

ホルダー型として渡します。

```cpp
py::class_<Example, std::shared_ptr<Example>>(m, "Example");
```

`smart_holder` と比べた欠点があります。ホルダー型は 1 クラスに 1 つなので、`std::unique_ptr<T>` を C++ から Python に返せません。この誤りは実行時にしか現れず、たいていセグメンテーション違反になります。基底と派生の `reinterpret_cast` の問題も同じで、普通は動きますが厳密には定義されていません。

## 独自のスマートポインター {#custom}

PyTorch の `c10::intrusive_ptr` のような、参照カウントの型を使うときの方法です。名前空間のスコープで、バインディングのコードより前に、`PYBIND11_DECLARE_HOLDER_TYPE` を置きます。

```cpp
PYBIND11_DECLARE_HOLDER_TYPE(T, SmartPtr<T>);          // T は仮の名前。両側で同じ綴りにする
// 生ポインターから安全に作れる（侵入型の参照カウント）なら、第 3 引数に true を渡す
PYBIND11_DECLARE_HOLDER_TYPE(T, IntrusivePtr<T>, true);
```

第 3 引数の `true` は、`SmartPtr<T>` が、生の `T*` からいつでも安全に作れるとの宣言です。既定は `false` です。使う前に、公式の「convenience macros の注意」（[GIL・スレッド・その他](gil-misc.md)）を読みます。

pybind11 は、既定で生ポインターを返す `.get()` を探します。名前が違うなら、`detail::holder_helper<SmartPtr<T>>` を特殊化して、自分のメソッド（たとえば `getPointer()`）を呼ぶ `get()` を書きます。`shared_ptr` の欠点は、独自のホルダーにも当てはまり、確立された安全な代替はありません。

## よくあるミス {#mistakes}

??? failure "`unique_ptr` を引数に取る関数が、Python から呼べない"
    既定のホルダーは、C++ から Python への方向だけです。`py::smart_holder` に変えます。

??? failure "`shared_ptr` ホルダーの型で、`unique_ptr` を返してクラッシュする"
    1 クラスのホルダーは 1 つです。`smart_holder` にするか、返す型を `shared_ptr` にそろえます。

## これだけ覚える {#summary}

- 迷ったら `py::smart_holder`（`py::classh<T>`）
- 同じ型と派生は、同じホルダーでそろえる
- 独自のポインターは `PYBIND11_DECLARE_HOLDER_TYPE`

## 関連ページ

- [クラス](classes.md)
- [仮想関数とコンストラクター](virtual.md)
- [型変換](type-conversion.md)
