---
title: pybind11（C++ と Python の連携）
tags:
  - 外部ライブラリ
---

# pybind11（C++ と Python の連携）

ゲームを作っていると周辺のツール（アセットの変換、データの集計、バランス調整のグラフ）は Python で書くほうが圧倒的に楽です。ところが、ゲーム本体は C++ なので「Python のツールからゲームのクラスや関数を呼びたい」「C++ のゲームの中から、Python のスクリプトを呼びたい」という場面が出てきます。Python の C API を直接使うと参照カウントの手作業と型変換の定型文の山になります。

**pybind11** は C++ の関数やクラスを Python から使える形にし、逆に C++ から Python を呼ぶためのヘッダーのみのライブラリです。Boost.Python に似た書き方でテンプレートのメタプログラミングによって、関数の引数と戻り値の型を自動で読み取ります。手で書くのは「どの名前で見せるか」だけです。

このシリーズは公式ドキュメント（pybind11.readthedocs.io、stable 版）の各章を日本語で順に解説します。サンプルコードは公式の例の趣旨に沿って書き直したもので**コンパイルして確かめてはいません**。公式は v3 で `py::smart_holder` と `py::native_enum` を推奨しています。このシリーズもその方向で書きます。

!!! tip "ポイント"
    方向は 2 つあります。C++ を Python のモジュールにする拡張モジュールと C++ の中で Python を動かす埋め込みです。拡張モジュールは DLL（拡張子 `.pyd`）として作り `PYBIND11_MODULE` マクロの中に見せたい関数とクラスを並べます。型変換は自動ですが STL のコンテナの変換は**コピー**を伴います。Python のバージョンとビルドの設定（x64、Debug と Release）をそろえます。

## ページ一覧

公式ドキュメントの章立てに沿って次のページに分けています。上から順に読むと The Basics から Advanced Topics へ進みます。

| ページ | 内容 |
| --- | --- |
| [ビルドと導入](build.md) | 導入の方法、CMake・setuptools・手動ビルド、よくあるビルドの問題 |
| [最初の一歩](basics.md) | `PYBIND11_MODULE`、`def`、キーワード引数、既定の引数、変数の公開 |
| [関数の詳細](functions.md) | 戻り値のポリシー、`keep_alive`、`*args`、`kw_only`、`noconvert`、オーバーロード |
| [クラス](classes.md) | `py::class_`、フィールド、継承、オーバーロード、列挙型、演算子、pickle、多重継承 |
| [仮想関数とコンストラクター](virtual.md) | トランポリン、独自のコンストラクター、デストラクター |
| [スマートポインター](smart-pointers.md) | `py::smart_holder`、`unique_ptr`、`shared_ptr`、独自のスマートポインター |
| [型変換](type-conversion.md) | 文字列、STL、opaque 型、`std::function`、chrono、カスタムキャスター |
| [NumPy と Eigen](numpy-eigen.md) | バッファープロトコル、`array_t`、ベクトル化、Eigen の受け渡し |
| [Python のオブジェクトと便利機能](python-objects.md) | `py::object` 系、Python の関数を呼ぶ `print`、出力のリダイレクト、`eval` |
| [例外](exceptions.md) | 例外の対応表、独自の翻訳、`error_already_set`、警告、`raise_from` |
| [インタープリターの埋め込み](embedding.md) | `scoped_interpreter`、埋め込みモジュール、サブインタープリター |
| [GIL・スレッド・その他](gil-misc.md) | GIL、free-threading、複数のモジュール、FAQ、制限 |
| [CMake のコマンドとターゲット](cmake-helpers.md) | `pybind11_add_module` のオプション・ターゲット・モード |
| [安定 ABI](stable-abi.md) | abi3・abi3t |
| [変更・アップグレード・非推奨](changes-deprecations.md) | v3 の変更・移行・旧 API の置き換え |

## 導入 {#setup}

=== "Visual Studio"

    pybind11 はヘッダーのみのライブラリです。GitHub のリポジトリを取得して（サブモジュールにする方法は[ビルドと導入](build.md#installing)）、その `include` フォルダーを追加のインクルード ディレクトリに加えます。

    Python の開発用ファイル（ヘッダーと `.lib`）も必要です。Python のインストーラーで開発用のファイルとデバッグ用のバイナリーを含めておきます。そのインクルードとライブラリのパスも、プロジェクトの設定に追加します。

=== "vcpkg"

    ```json
    {
      "dependencies": ["pybind11"]
    }
    ```

    Python の開発用ファイル（ヘッダーと `.lib`）は、vcpkg の `python3` で入れることもできます。インクルードとライブラリのパスはプロジェクトの設定に追加します。

=== "CMake"

    `find_package(pybind11 CONFIG REQUIRED)` と `pybind11_add_module` を使います。書き方は[ビルドと導入](build.md#cmake)で扱います。

そのほかの方法（PyPI・conda-forge・Homebrew など）も[ビルドと導入](build.md)で扱います。

## 最小の例 {#minimal}

```cpp
#include <pybind11/pybind11.h>                    // Python.h を含む。最初に読み込む

namespace py = pybind11;                          // 慣習の別名

int Add(int a, int b) { return a + b; }           // 見せたい関数

// モジュール名は gamecore（引用符なし）。Python から import gamecore で使える
PYBIND11_MODULE(gamecore, m) {
  m.doc() = "ゲームの C++ 機能";                  // モジュールの docstring
  m.def("add", &Add, "2 つの整数を足す");         // 関数を公開する。第 3 引数は docstring
}
```

```python
import gamecore

print(gamecore.add(2, 3))     # 5
```

プロジェクトは DLL として作り出力のファイル名の拡張子を `.pyd` にします。ファイル名はモジュール名（`gamecore.pyd`）と合わせます。これを Python が探せる場所（スクリプトと同じフォルダー）に置くと、`import` で読み込めます。

`pybind11/pybind11.h` は `Python.h` を含みます。`Python.h` の都合と同じ理由で**どのファイルでも最初に**取り込みます。

## 型の変換はコピーを伴う {#types}

基本の型は自動で変換されます。`std::vector` や `std::map` を変換するには `pybind11/stl.h` を追加で取り込みます。

```cpp
#include <pybind11/stl.h>                         // std::vector、std::map などの変換

std::vector<int> Double(const std::vector<int>& v) {
  std::vector<int> out;
  for (int x : v) out.push_back(x * 2);
  return out;                                     // Python の list に、コピーして返る
}
```

変換はデータを**コピー**します。大きな配列（頂点データなど）を毎回コピーすると遅いので NumPy の配列とメモリを共有する `py::array_t` を使います（[NumPy と Eigen](numpy-eigen.md)）。

## ゲームでの使いどころ {#use}

ゲームの周辺ツールを Python で書く場合に便利です。アセットの変換や一括処理のツールからゲームの形式の読み書きを呼びます。バランス調整の計算をゲームの本物のコードで実行して Python でグラフにします。自動テストを Python で書きます。

ゲーム本体の中の組み込みスクリプトには、Python は大きすぎます。Lua のような軽いものが向きます（[sol2](../sol2/index.md)）。

## 公式が挙げる制限 {#limits}

pybind11 は意図して単純さを優先しています。`const` は Python に対応する概念がないので引数と戻り値から取り除かれます。C++ の型検査なら見つかるバグを自分で気をつけて避けます。NumPy の対応は限定的で `py::array` は数値データを扱いやすくするものにとどまります。Eigen は `pybind11/eigen.h` で直接対応します。大きな機能は拡張として作る方針です（例: pybind11_json）。

既知の問題として型キャスターが再帰的に生存を保証しないため `char *` のコンテナには対応していません。Python 3.9.0 と pybind11 2.6.0 より前の組み合わせは、未定義の動作です（2.6.0 以降には回避策が入っています）。

## よくあるミス {#mistakes}

??? failure "`import` するとモジュールが見つからない／ DLL の読み込みに失敗する"
    Python のバージョン、x64 と x86、Debug と Release が合っていません。Debug ビルドの Python 用ライブラリ（`python3x_d.lib`）が要ることもあります。

??? failure "リストを渡すたびに重くなる"
    `std::vector` の変換はコピーです。大きなデータは NumPy の配列で共有するか opaque 型にします。

??? failure "Python のオブジェクトをインタープリターの終了後に触って落ちる"
    `scoped_interpreter` のスコープの外で Python のオブジェクトを解放しています。オブジェクトはスコープの中で破棄します。

## これだけ覚える {#summary}

- 拡張モジュール（C++ を Python から）と埋め込み（C++ から Python を）の 2 方向
- `PYBIND11_MODULE` に見せたい関数とクラスを並べる。出力は `.pyd`
- Python のバージョンとビルド設定をそろえる。大きなデータのコピーに注意する

## 関連ページ

- [外部ライブラリ](../index.md)
- [sol2（Lua の組み込み）](../sol2/index.md)
- [よくあるエラー](../../vs/errors.md)
