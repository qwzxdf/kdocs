---
title: pybind11：NumPy と Eigen
tags:
  - 外部ライブラリ
---

# pybind11：NumPy と Eigen

頂点バッファーやハイトマップのような大きな数値データを、Python のツールと C++ のゲームの間で受け渡すとき、リストへ変換して全要素をコピーするのは遅すぎます。NumPy の配列は、メモリの塊に形（shape）と歩幅（strides）を添えたものなので、C++ とメモリを共有できます。

このページは、公式ドキュメントの「Python C++ interface: NumPy」と、「Type conversions: Eigen」を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [型変換](type-conversion.md)（コピーが起きる理由）
    - [関数の詳細](functions.md)（`noconvert`）

## バッファープロトコル {#buffer}

Python のバッファープロトコルは、メモリの塊を、コピーせずに共有するための仕組みです。C++ のクラスを、NumPy から見えるようにするには、`py::buffer_protocol()` を `py::class_` に渡し、`def_buffer()` に `py::buffer_info` を返すラムダを渡します。

```cpp
class Matrix {
 public:
  Matrix(size_t rows, size_t cols) : rows_(rows), cols_(cols), data_(rows * cols) {}
  float* data() { return data_.data(); }
  size_t rows() const { return rows_; }
  size_t cols() const { return cols_; }
 private:
  size_t rows_, cols_;
  std::vector<float> data_;
};

py::class_<Matrix>(m, "Matrix", py::buffer_protocol())
    .def(py::init<size_t, size_t>())
    .def_buffer([](Matrix& m) -> py::buffer_info {
      return py::buffer_info(
          m.data(),                                         // データへのポインター
          sizeof(float),                                    // 1 要素のバイト数
          py::format_descriptor<float>::format(),           // 要素の型を表す文字列
          2,                                                // 次元の数
          {m.rows(), m.cols()},                             // 各次元の大きさ
          {sizeof(float) * m.cols(), sizeof(float)});       // 各次元の歩幅（バイト）。行優先
    });
```

```python
import numpy as np
a = np.array(m, copy=False)            # コピーせず、C++ のメモリを共有して見る
```

逆に、バッファーを受け取る関数は、`py::buffer` を引数にして `request()` で記述子を得ます。使う前に、要素の型（`item_type_is_equivalent_to`）・次元の数・歩幅を検査します。公式の Eigen の例は、バッファーを受けるコンストラクターで、検査したあと、`Eigen::Map` を歩幅付きで作り、そこから `Matrix` を作ります（コピーが起きます）。

## 配列（py::array_t） {#array}

`py::array_t<double>` は、その dtype の NumPy の配列だけを受けます。整数のリストなど他の入力は、要求された型にキャストされます。

```cpp
m.def("scale", [](py::array_t<double, py::array::c_style | py::array::forcecast> a, double k) {
  py::buffer_info info = a.request();                       // 形と歩幅とポインターを得る
  auto out = py::array_t<double>(info.size);                // 出力は NumPy が確保して所有する
  const double* src = static_cast<double*>(info.ptr);
  double* dst = out.mutable_data();
  for (py::ssize_t i = 0; i < info.size; ++i) dst[i] = src[i] * k;
  out.resize(info.shape);                                   // 入力と同じ形に直す
  return out;
});
```

`py::array::c_style`（行優先）と `f_style`（列優先）は、密な配列を要求します。`forcecast` は既定で、一致しない入力は拒否せずに変換します。メソッドには、`dtype()`・`strides()`・`flags()`・`writable()`・`owndata()`・`offset_at()`・`squeeze()`・`view(dtype)`・`reshape()`・`resize()`・`index_at()` があります。ポインターを渡さずに作った配列は、NumPy が確保して所有します。

## 構造化された型 {#structured}

`PYBIND11_NUMPY_DTYPE(Type, field1, field2, ...)` を、モジュールの定義で呼ぶと、構造体のメモリの配置が NumPy の構造化 dtype として登録されます。入れ子の構造体も登録します。使えるフィールドは、算術型・`std::complex`・登録済みの部分構造体、それらの C 配列か `std::array` です。静的アサーションで多くの不正は見つかりますが、型が「素直」でメモリとして扱えるかは、自分で保証します。

```cpp
struct Vertex { float pos[3]; float uv[2]; };
PYBIND11_NUMPY_DTYPE(Vertex, pos, uv);                       // 頂点バッファーを NumPy から見られる
```

## スカラー型 {#scalar}

`py::numpy_scalar<T>` は、Python の `float` ではなく、`np.float32` のような NumPy のスカラーを受け、返します。戻り値は `py::make_scalar` で作るので、`float` と `double` のオーバーロードを区別できます。厳密で、`numpy_scalar<int64_t>` は `np.int64(123)` を受けますが、素の Python の `int` は拒否します。対応は、bool・int8〜int64・uint8〜uint64・float32・float64・complex64・complex128 です。C のネイティブ型は NumPy の型への対応がプラットフォーム依存なので、`<cstdint>` の固定幅の型を勧めます。

## 関数のベクトル化 {#vectorize}

`py::vectorize(func)` は、スカラーの関数を、NumPy の配列に要素ごとに適用する関数にします。ループは C++ で走り、スカラーの引数は配列に合わせて複製されます。

```cpp
double Mad(int i, double j) { return i * j + 1.0; }
m.def("vectorized_mad", py::vectorize(Mad));       // 配列にも、スカラーにも使える
```

2×2 の整数配列とスカラーを渡すと、関数が 4 回呼ばれ、float64 の配列が返ります。入力は、関数の引数の型にキャストされます。ベクトル化されるのは、値渡しか `const &` の、算術型・複素数・POD の引数で、他の引数はそのまま通ります。右辺値参照の引数はベクトル化できません。複雑なロジックは、`request()` で `ndim` と `size` を確かめ、`py::array_t<double>(size)` で出力を確保し、生ポインターでループする、手動の方法もあります。ブロードキャストは、公式のこのページでは、スカラーの複製以外の規則を説明していません。

## 直接のアクセス {#unchecked}

`unchecked<N>()` は、要素ごとの境界検査なしの、読み取り専用の添字アクセスを与えます。`mutable_unchecked<N>()` は書き込みもでき、書き込めない配列や次元数の違いでは例外です。

```cpp
m.def("sum_3d", [](py::array_t<double> x) {
  auto r = x.unchecked<3>();                                  // 3 次元と固定する（速い）
  double sum = 0;
  for (py::ssize_t i = 0; i < r.shape(0); ++i)
    for (py::ssize_t j = 0; j < r.shape(1); ++j)
      for (py::ssize_t k = 0; k < r.shape(2); ++k) sum += r(i, j, k);
  return sum;
});
m.def("increment_3d", [](py::array_t<double> x) {
  auto r = x.mutable_unchecked<3>();                          // 書き込める
  for (py::ssize_t i = 0; i < r.shape(0); ++i)
    for (py::ssize_t j = 0; j < r.shape(1); ++j)
      for (py::ssize_t k = 0; k < r.shape(2); ++k) r(i, j, k) += 1.0;
}, py::arg().noconvert());                                    // コピーされると書き込みが届かない
```

`N` を省くと動的な次元数になりますが、狭いループでは遅くなります。プロキシには、`ndim()`・`data()`・`mutable_data()`・`itemsize()`・`shape(n)`・`size()`・`nbytes()` があります。プロキシは配列のデータを直接指し、形と歩幅と書き込みフラグを、作った時点でしか読みません。使っている間は、配列を破棄したり形を変えたりしてはいけません。

## Ellipsis とメモリビュー {#ellipsis}

`py::ellipsis()` は、Python の `...` を C++ で書きます。`a[py::make_tuple(0, py::ellipsis(), 0)]` が、Python の `a[0, ..., 0]` に相当します。

`py::memoryview::from_buffer` は、C/C++ のバッファーを、明示的な形とバイト歩幅で包みます（2×4 の `uint8_t` 配列など）。`py::memoryview::from_memory`（2.6 以降）は、1 次元の連続バッファーをバイトサイズで包みます。バッファーは Python が管理しないので、生かし続けるのは使う側の責任です。C++ のバッファーを消した後で memoryview を使うと、未定義の動作です。

## Eigen {#eigen}

Eigen は、密と疎の線形代数のヘッダーのライブラリです。`pybind11/eigen.h` で、NumPy と SciPy の型との変換と、限定的なマッピングが使えます。

**値渡し**: `Eigen::MatrixXd` などの密な引数は、次元が合う NumPy の配列か、それに変換できるものを受けます。値は一時的な Eigen のオブジェクトにコピーされます。疎行列は `scipy.sparse` の CSR と CSC との間でコピーされます。

**参照渡し**: `Eigen::Ref<const T>` は、dtype が合い、記憶の並びが互換なら、コピーしません。そうでなければ一時的なコピーが渡ります。`Eigen::Ref<T>`（非 const）は、マップでき、書き込める配列が必要で、C++ での変更が NumPy の配列に直接反映されます。疎行列には、参照渡しはありません。

```cpp
void ScaleBy2(Eigen::Ref<Eigen::VectorXd> v) { v *= 2; }     // NumPy の配列を直接 2 倍にする
m.def("scale_by_2", &ScaleBy2);
```

**戻り値**: 密な行列は、Eigen のデータを参照する NumPy の配列としてコピーなしで返ります（`owndata` は False）。const の戻り値なら、配列は書き込み不可です。左辺値参照は既定でコピーされます。コピーを避けるなら `return_value_policy::reference_internal` です。`Ref`・`Map`・ブロックの戻り値は、データを参照するので、`copy`・`reference_internal`・`keep_alive` で寿命を管理します（読み取り専用の状態は保たれます）。疎行列は、常にコピーです。ポインターは、通常のポリシーの規則に従います。

**記憶の並び**: Eigen は既定で列優先、NumPy は既定で行優先です。この不一致が、NumPy の配列の参照渡しを妨げます。回避策は 3 つです。完全に動的な歩幅の `py::EigenDRef<MatrixType>` を使う（スライスにも使えますが、ベクトル化の効率が落ちます）。`Eigen::RowMajor` の型（`RowMatrixXd` の別名など）を使う。配列を `order='F'` で作る（`transpose()` で並びが変わりうる点と、スライスには使えない点に注意）。戻り値は、特別な扱いが要りません。ベクトルや 1 行・1 列の行列には、この問題はありません。

**コピーではなく失敗にする**: 既定では、const の `Eigen::Ref` の引数は、必要ならコピーされます。`py::arg().noconvert()` か `"name"_a.noconvert()` で、`RuntimeError` にできます。可変の参照は、一時的なコピーでは呼ばれません。

**ベクトルと、列・行の行列**: 2 次元の配列は、Eigen の型の次元と厳密に合う必要があります（1×N か N×1）。長さ N の 1 次元の配列は、型が許せば列ベクトルに、そうでなければ行ベクトルにマップされます。`MatrixXd` では列が優先です。返すとき、コンパイル時にベクトルと分かる型は 1 次元の NumPy の配列になり、実行時にしか分からない型（`MatrixXd`）は 2 次元になります。`reshape` で変えます。

## よくあるミス {#mistakes}

??? failure "`mutable_unchecked` を使った関数が、書き込んだのに NumPy の配列が変わらない"
    dtype が違う入力は、コピーされます。`py::arg().noconvert()` を付けて、コピーなら例外にします。

??? failure "プロキシを使っている最中に配列を `resize` して、クラッシュする"
    `unchecked` のプロキシは、形と歩幅を作った時点でしか読みません。使う間は、配列を変えません。

??? failure "Eigen の `Ref` に NumPy の配列を渡したら、コピーされて書き込みが戻らない"
    列優先と行優先の不一致です。`py::EigenDRef` か `RowMajor` の型を使います。

## これだけ覚える {#summary}

- 大きなデータは、バッファープロトコル・`array_t`・`unchecked` でコピーを避ける
- 構造体の配列は `PYBIND11_NUMPY_DTYPE`。ベクトル化は `py::vectorize`
- Eigen は `eigen.h`。参照渡しは並び（列優先と行優先）に注意する

## 関連ページ

- [型変換](type-conversion.md)
- [関数の詳細](functions.md)
- [Python のオブジェクトと便利機能](python-objects.md)
