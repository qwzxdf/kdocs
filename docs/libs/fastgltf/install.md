---
title: fastgltf の導入（Visual Studio）
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# fastgltf の導入（Visual Studio）

fastgltf はヘッダーだけでは使えずビルドが必要なライブラリ（`.cpp` を含む）です。JSON の解析に simdjson、文字列の変換に simdutf（1.0 以降）を使います。公式の概要ページによると CMake 3.13 のスクリプトが simdjson を自動で取得します。CI は GCC 12 と 15、Clang 16 と 22、MSVC（x86 と arm64）で回っています。Visual Studio で入れるなら vcpkg が簡単です（導入の基本は [外部ライブラリの入れ方](../../vs/libraries.md)）。

導入のしかたは、次の 4 つから選びます。Visual Studio だけで済ませるなら手動で追加するか vcpkg、CMake でプロジェクトを作っているなら CMake、Conan を使っているなら Conan のタブを見てください。

!!! abstract install-card "導入のしかた"

    === "Visual Studio"

        1. [GitHub の fastgltf](https://github.com/spnda/fastgltf) を取得し、`third_party/fastgltf/` に置く
        2. `src/` の `.cpp`（`fastgltf.cpp`・`base64_decode.cpp` など）と simdjson（`simdjson.cpp`）をプロジェクトに追加する
        3. 「C/C++」→「全般」の「追加のインクルード ディレクトリ」に `include` を追加する

        依存が多いので、手間を減らしたいなら vcpkg か CMake がおすすめです。

    === "vcpkg"

        1. 初回だけ Developer PowerShell で `vcpkg integrate install` を実行する（[準備](../../vs/libraries.md#vcpkg)）
        2. ライブラリを入れる

            ```powershell
            vcpkg install fastgltf:x64-windows
            ```

            （マニフェスト モードなら `vcpkg.json` の `dependencies` に `"fastgltf"` を足す）
        3. `#include <fastgltf/core.hpp>` と書けば使える（simdjson も自動で入る）

    === "CMake"

        ```cmake
        include(FetchContent)
        FetchContent_Declare(
          fastgltf
          GIT_REPOSITORY https://github.com/spnda/fastgltf.git
          GIT_TAG v1.0.1)
        FetchContent_MakeAvailable(fastgltf)
        target_link_libraries(my_game PRIVATE fastgltf::fastgltf)
        ```

        タグは最新を確認して指定します（上の `v1.0.1` は、公式の変更履歴にある版の例です。1.0 以降は C++20 が必須です）。simdjson と simdutf は fastgltf が取得します（`FASTGLTF_DOWNLOAD_SIMDJSON` と `FASTGLTF_DOWNLOAD_SIMDUTF` で、取得するかどうかを切り替えられます）。

    === "Conan"

        公式のインストール ページには Conan（ConanCenter）での入れ方が載っています。Conan のレシピは Conan のメンテナーとコミュニティが管理していて、fastgltf のプロジェクトのものではありません。古い版のときは ConanCenterIndex に報告します。

        ```powershell
        conan install --requires="fastgltf/[*]" --build=missing -s compiler.cppstd=20
        ```

        `fastgltf/[*]` は最新の版を表し、`--build=missing` はビルド済みのバイナリがないときにソースからビルドします。`compiler.cppstd` は `20` 以上にします。古い標準だとビルドできません。

        CMake から使うには、`conanfile.txt` の `[requires]` に `fastgltf/[*]`、`[generators]` に `CMakeDeps` と `CMakeToolchain` を書き、次のようにします。

        ```cmake
        find_package(fastgltf REQUIRED)
        target_link_libraries(my_app PRIVATE fastgltf::fastgltf)
        ```

        ```powershell
        conan install . --output-folder=build --build=missing -s compiler.cppstd=20
        cmake -S . -B build -DCMAKE_TOOLCHAIN_FILE=build/conan_toolchain.cmake -DCMAKE_BUILD_TYPE=Release
        cmake --build build
        ```

        Conan のパッケージは、Conan 側の simdjson と simdutf を使います。

## C++ の設定

- **C++20 以上**（1.0 以降）: このサイトの設定の C++23 で問題ありません。C++17 しか使えない環境では v0.9.x を使います
- `NOMINMAX`: Windows では定義する（[プリプロセッサマクロ](../../vs/preprocessor.md)）
- ランタイム: vcpkg は `/MD`。自分のプロジェクトとそろえる（[ランタイム ライブラリ](../../vs/errors.md#runtime_library)）

## C++ モジュールと CMake のオプション {#cmake-options}

fastgltf は C++20 の名前付きモジュールとしても使えます。CMake のオプションに `FASTGLTF_ENABLE_CPP_MODULES` を `YES` にすると、対応する環境で `fastgltf::module` ターゲットが使えます。`FASTGLTF_USE_STD_MODULE` と `double` を使う `FASTGLTF_USE_64BIT_FLOAT` なども含めたオプションの一覧は、[オプションと拡張](options.md#cmake-options)にあります。

## 画像のデコード

**fastgltf は画像（PNG・JPG）をデコードしません**。ファイルの場所・バイト列を返すだけです。`stb_image`（[ImGui のテクスチャ](../imgui/textures.md)で紹介）などで、自分で展開します。

## よくあるミス

??? failure "`fastgltf/core.hpp` が見つからない（古い版のヘッダ名で書いている）"
    **バージョンでヘッダの構成が変わります**（`fastgltf/parser.hpp` → `fastgltf/core.hpp`）。使っている版のサンプルを確認します。

??? failure "simdjson のリンクエラー"
    simdjson が、リンクされていません。vcpkg や CMake なら自動です。

## 動作確認のチェックリスト

fastgltf はバージョンで、API が変わるので動作確認のコードは、[特徴と最小の読み込み](quickstart.md)のコード（1.0 以降の API）を使います。導入の段階では次の 5 つを確かめます。

- ① C++ 標準: プロジェクトの C++ 言語標準が `/std:c++20` 以上
- ② ヘッダーが見える: `#include <fastgltf/core.hpp>` が通る
- ③ ライブラリがリンクされる: `fastgltf.lib`（と simdjson）がリンクに含まれる。vcpkg か CMake なら自動
- ④ ランタイムがそろう: fastgltf のビルドと自分のプロジェクトで、`/MD` か `/MT` が同じ
- ⑤ 1 つのファイルを読める: `.glb` を 1 つ読んで、メッシュの数を表示（クイックスタート）

## よくあるエラー（導入編）

| エラー | 原因 | 直し方 |
| --- | --- | --- |
| `LNK2019`（`fastgltf::…` が未解決） | ライブラリをリンクしていない | CMake なら `target_link_libraries(… fastgltf::fastgltf)`、手動なら `fastgltf.lib` と `simdjson.lib` |
| `C1083`（`fastgltf/core.hpp` を開けない） | インクルード ディレクトリの設定が違う | `include` フォルダーのパスを追加 |
| C++ の構文エラーが大量に出る | C++ の標準が古い | `/std:c++20` 以上に |
| `LNK2038`（ランタイムの不一致） | `/MD` と `/MT` の取り違え | そろえる（[ランタイム ライブラリ](../../vs/errors.md#runtime_library)） |
| 古い記事のコードが動かない | fastgltf の API が、バージョンで変わった | 導入したバージョンのドキュメントとサンプルを見る |

## バージョンを固定する

fastgltf は更新が活発で、<strong>API が予告なく変わる</strong>ことがあります。タグ（またはコミット）を固定します。

- vcpkg（マニフェスト）: `vcpkg.json` の `builtin-baseline` で固定
- FetchContent: `GIT_TAG` にタグを書く
- ソースを入れる: リポジトリにコミットする

## 関連ページ

- [fastgltf（目次）](index.md)
- [特徴と最小の読み込み](quickstart.md)
- [外部ライブラリの入れ方](../../vs/libraries.md)
