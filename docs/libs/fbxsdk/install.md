---
title: FBX SDK の導入（Visual Studio）
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX SDK の導入（Visual Studio）

FBX SDK は**Autodesk のサイトからインストーラーをダウンロード**して入れます（vcpkg などのパッケージ管理には、標準ではありません）。手動の設定（インクルード・ライブラリ・DLL）が必要です（導入の基本は [外部ライブラリの入れ方](../../vs/libraries.md#lib_dll)）。

## 導入 {#install}

=== "Visual Studio"

    1. ダウンロード: Autodesk の「FBX SDK」のページから、Visual Studio のバージョンに合う Windows 用のインストーラーを取得（Autodesk のアカウント・ライセンスへの同意が必要な場合がある）
    2. インストール: インストーラーを実行。既定では `C:\Program Files\Autodesk\FBX\FBX SDK\<バージョン>\` に入る
    3. 中身を確認: `include\`（ヘッダ）、`lib\`（ライブラリ）、`samples\`（サンプル）
    4. プロジェクトのプロパティを開き（[画面つきの手順](../../vs/include-dirs.md#additional)）構成を **Debug**（または Release）、プラットフォームを x64 にする
    5. C/C++ → 全般 → 追加のインクルード ディレクトリ に SDK の `include` を追加する

        ```text
        C:\Program Files\Autodesk\FBX\FBX SDK\2020.3.7\include
        ```

    6. リンカー → 全般 → 追加のライブラリ ディレクトリ に構成とランタイムに合う `lib` フォルダーを追加する

        ```text
        C:\Program Files\Autodesk\FBX\FBX SDK\2020.3.7\lib\vs2022\x64\debug
        ```

    7. リンカー → 入力 → 追加の依存ファイル に`libfbxsdk-md.lib`（または `-mt`）などを追加する
    8. 実行ファイルの横に `libfbxsdk.dll` をコピーする（DLL 版を使う場合）

    !!! warning "Autodesk のライセンスを確認する"
        FBX SDK は Autodesk のライセンス（製品に組み込んで、再配布する条件）に従います。ゲームの配布（DLL の同梱）が許される条件・表示すべき著作権を必ず確認します。商用では特に重要です。ライセンスが厳しい・不安な場合は[ufbx](../ufbx/index.md)（MIT）やglTF への変換を検討します。

    vcpkg・Conan など、パッケージ管理での入れ方はありません（標準では用意されていない）。CMake で使う場合も、上のインストーラーで入れた `include` と `lib` を、自分で指定します。

### ライブラリの種類（ランタイムに合わせる）

| ファイル | 意味 | 合うランタイム |
| --- | --- | --- |
| `libfbxsdk.lib` + `libfbxsdk.dll` | DLL 版（動的リンク） | `/MD` |
| `libfbxsdk-md.lib` | 静的ライブラリ（DLL なし） | `/MD` |
| `libfbxsdk-mt.lib` | 静的ライブラリ | `/MT` |

!!! warning "ランタイム ライブラリをそろえる"
    `/MD` のプロジェクトに `-mt` のライブラリをリンクすると、`LNK2038`（不一致）や実行時のクラッシュになります。ライブラリのビルド（`debug` / `release` のフォルダー）も構成に合わせます（[ランタイム ライブラリ](../../vs/errors.md#runtime_library)）。

### プリプロセッサの定義

- `FBXSDK_SHARED`: DLL 版を使うときに定義（`libfbxsdk.lib` + DLL）
- `NOMINMAX`: Windows の `min` / `max` マクロの衝突を避ける（[プリプロセッサマクロ](../../vs/preprocessor.md)）

## 公式のドキュメントにある補足

インストーラーはレジストリやスタート メニューを変更しません。複数の版を入れたいときは版ごとに別のフォルダーに入れます。アンインストールは SDK のフォルダーにある `uninstall.exe` です。インストール先はどのプラットフォームでも同じ構成でルートに readme とライセンスの文章、`samples\`（サンプルごとのフォルダーに CMake のファイルとソース）、`include\`（ヘッダー）、`lib\`（ライブラリ）があります。`lib` は `lib\<コンパイラの版>\<プロセッサ>\<ビルドの種類>`（たとえば `lib\vs2015\x64\release`）に分かれています。

ライブラリの種類はランタイムと結びつけて決まります。`libfbxsdk.lib` は動的リンクでランタイムの指定はなく `FBXSDK_SHARED` を定義します。`libfbxsdk-md.lib` は静的リンクで `/MD`、`libfbxsdk-mt.lib` は静的リンクで `/MT` です。DLL 版の `.lib` は対応する `.dll` を実行ファイルと一緒に配ります。

デバッグ用の静的ライブラリを使うときは、公式の手順に「無視する既定のライブラリ」に `LIBCMT` を足し「追加の依存ファイル」に `wininet.lib` を足すという項目があります。公式の手順は Visual Studio 2010 を例にしているので、画面の項目名は新しい版と少し違います。

FBX SDK のコードはスレッドセーフであることが保証されていません。C ライブラリがマルチスレッド版でリンクできることと SDK がスレッドセーフであることは別の話です（[オブジェクトの仕組み](object-model.md)）。

動作環境は公式のドキュメント（2020 版）によると Windows 7・8・8.1・10（32 ビットと 64 ビット）、Linux（GCC 9.3 以降）、macOS 10.8 以降（Intel の 64 ビットと Apple M1）、iOS 7.0 などです。FBX SDK はソースが公開されておらず GPL でもありません。再配布には Autodesk の許可が要ります。オープンソースのプロジェクトで使う場合は、利用者が必要な版の SDK を入れられるように Autodesk の FBX のサイトへのリンクを載せる決まりです。

## 最小の確認

```cpp
#include <fbxsdk.h>

int main() {
  FbxManager* manager = FbxManager::Create();
  std::println("FBX SDK のバージョン: {}", FbxManager::GetVersion());
  manager->Destroy();
}
```

**これがビルド・実行できれば導入は成功**です（DLL 版なら `libfbxsdk.dll` が、実行ファイルの横に必要）。

## よくあるミス

??? failure "`libfbxsdk.dll が見つかりません` で起動できない"
    **DLL 版**では`libfbxsdk.dll` を実行ファイルの横にコピーします。

??? failure "`LNK2038`（ランタイムの不一致）"
    `/MD` と `/MT`、Debug と Release をそろえます。

??? failure "古い Visual Studio 用の SDK を使って、リンクできない"
    Visual Studio のバージョンに合う `lib\vsXXXX` を選びます。新しい VS にまだ対応していない場合もあります。

??? failure "`fbxsdk.h` が見つからない"
    追加のインクルード ディレクトリに`include` フォルダーを指定します。

## 関連ページ

- [FBX SDK（目次）](index.md)
- [FBX SDK の基本](quickstart.md)
- [外部ライブラリの入れ方](../../vs/libraries.md)
- [プリプロセッサマクロ](../../vs/preprocessor.md)
