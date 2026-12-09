---
title: ufbx のビルドの設定
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx のビルドの設定

ufbx は単一ソースのライブラリなので、設定のほとんどが**プリプロセッサのマクロ**です。使わない機能を外して小さくする、独自のメモリ確保に差し替える実数を `float` にする、といったことをビルド時に決めます。ふつうのゲーム用途では何も定義しなくても動くので、必要になったときだけ読んでください。

!!! tip "ポイント"
    マクロはコンパイラの引数で定義するか `UFBX_CONFIG_HEADER` と `UFBX_CONFIG_SOURCE` で、自分の設定ファイルを指定します。型や inline 関数に影響するもの（`ufbx_assert`、`UFBX_REAL_IS_FLOAT`）は `ufbx.h` を読む側にも同じ定義が必要です。機能を外した場合にその機能を呼ぶと `UFBX_ERROR_FEATURE_DISABLED` になります。

!!! info "このページを読む前に"
    - [ufbx の導入（Visual Studio）](install.md)（ファイルを置いてビルドする手順）

## マクロを渡す

マクロは `ufbx.h` や `ufbx.c` をインクルードする前に定義します。Visual Studio ならプロジェクトの「C/C++ → プリプロセッサ → プリプロセッサの定義」に書くのが簡単です。`ufbx.c` と `ufbx.h` を使う側の両方に効かせる必要があるものは、プロジェクト全体に書きます。

設定が多いときは `UFBX_CONFIG_HEADER`（ヘッダーに効く）と `UFBX_CONFIG_SOURCE`（ソースに効く）に自分のファイルを指定すると、まとめて管理できます。

## ヘッダーに効くもの

`ufbx_assert` を定義すると内部の `assert` を自分のものに差し替えられます。`UFBX_REAL_IS_FLOAT` を定義すると `ufbx_real`（座標や行列の要素の型）が `double` ではなく `float` になります。メモリと速度は少し有利になりますが、精度は下がります。これを定義したら `ufbx.h` を使うすべてのコードに同じ定義が必要です。

## 機能を外す

使わない機能はビルドから外して、コードのサイズを減らせます。外せるのは細分割（subdivision）、NURBS の分割、ジオメトリ キャッシュ、シーンの評価、スキニングの評価、アニメーションのベイク、三角形化、インデックスの生成、OBJ 形式のサポートです。

ゲームで使う機能（三角形化、インデックスの生成、ベイク）を外すと呼んだときにエラーになります。外すマクロの正確な名前は使う版の `ufbx.c` の冒頭のコメントで確認してください。

## メモリ確保

既定では `malloc` を使います。`ufbx_malloc`・`ufbx_realloc`・`ufbx_free` のマクロで差し替えられます。`UFBX_EXTERNAL_MALLOC` を定義してその関数を自分で用意する方法もあります（C++ では C のリンケージにします）。`UFBX_NO_MALLOC` を定義すると確保が必要な呼び出しは、独自のアロケーターを渡さない限り失敗します（[メモリとスレッド](errors-memory.md)）。

## ファイル入出力

`ufbx_load_file` は既定では C の `FILE` を使います。`UFBX_EXTERNAL_STDIO` を定義して開く・読む・スキップ・サイズ・閉じるの関数を自分で用意できます。`UFBX_NO_STDIO` を定義するとファイルの読み込みが無効になり `open_file_cb` を渡したときだけ読めます。

## 数学関数

`UFBX_EXTERNAL_MATH` を定義して必要な数学関数を自分で用意できます。プラットフォームが違っても結果をビット単位で一致させたいときに使います。リポジトリの `extra` フォルダーの `ufbx_math.c` が、実装の例です。

## C 標準ライブラリを使わない

`UFBX_NO_LIBC` はメモリ・入出力・数学の外部化をまとめて有効にします。そのうえで、`<string.h>` の関数の代わりを用意するか `ufbx_libc.c` を使います。`stdint.h`・`stddef.h`・`stdbool.h`・`stdarg.h` は必要です。それも使えない環境では `UFBX_NO_LIBC_TYPES` を定義して、自分で補います。組み込み機器や独自のカーネルのような特殊な環境の話です。

## エラー スタック

`UFBX_ENABLE_ERROR_STACK` を定義すると `ufbx_error::stack` に失敗した内部の関数の記録が入ります。開発中のデバッグに使えます（[FBX と ufbx の基本](quickstart.md)）。

## よくあるミス

??? failure "`UFBX_REAL_IS_FLOAT` を `ufbx.c` にだけ定義して、使う側で構造体の大きさがずれる"
    型に影響するマクロは `ufbx.h` を使うすべての翻訳単位に同じ定義が要ります。プロジェクト全体の定義にします。

## 関連ページ

- [ufbx（目次）](index.md)
- [ufbx の導入（Visual Studio）](install.md)
- [メモリとスレッド](errors-memory.md)

## 参考資料

- ufbx 公式ドキュメント「Build Options」: <https://ufbx.github.io/advanced/build-options/>

公式ドキュメントのこのページを要約を通して読んで書きました。機能を外す個々のマクロの名前と `UFBX_ENABLE_ERROR_STACK` 以外の細かいマクロは確認できておらず解説していません。
