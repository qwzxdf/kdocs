---
title: 導入と組み込み
tags:
  - 外部ライブラリ
  - AI
---

# 導入と組み込み

Recast & Detour を自分のプロジェクトで使うとき最初に迷うのは「どのフォルダのどのファイルを入れればよいのか」です。この 2 つは DLL として配るためのライブラリではなく、ソースを直接プロジェクトに取り込む前提で設計されています。ビルド システムの設定に悩む場面が少ないかわりに取り込み方を自分で決める必要があります。

このページでは公式の `Docs/_2_BuildingAndIntegrating.md` と `Docs/_3_FAQ.md` に沿って、ソース組み込み・vcpkg・プリプロセッサの定義・メモリ確保とログの差し替え・RecastDemo のビルドを説明します。

!!! tip "ポイント"
    取り込み方はソースを直接プロジェクトに入れるのがいちばん一般的です。ビルド側（ツール）は `Recast`・`Detour`・`DebugUtils` をゲーム本体は `Detour` だけを入れるように分けられます。メモリ確保は `rcAllocSetCustom` と `dtAllocSetCustom` で差し替えられます。ログとタイマーは `rcContext` を継承して受け取ります。公式は DLL として公開するための安定した C API をまだ提供していません。

!!! info "このページを読む前に"
    - [ナビメッシュとは](overview.md)（Recast・Detour・DetourCrowd・DetourTileCache の役割）
    - [Visual Studio：外部ライブラリの入れ方](../../vs/libraries.md)（vcpkg とソース取り込みの一般的な手順）

## ソースを直接取り込む

公式がいちばん推奨する方法です。ライブラリとしてではなく `DebugUtils`・`Detour`・`DetourCrowd`・`DetourTileCache`・`Recast` のソース ディレクトリを必要な分だけプロジェクトに追加します。それぞれの役目は次のとおりです。

`Recast` はナビメッシュを作る中心のシステムです。`Detour` は実行時にナビメッシュを扱う窓口と問い合わせのシステムです。`DetourCrowd` は実行時の移動・障害物の回避・群衆シミュレーションを担当します。`DetourTileCache` は実行時に動的な障害物を扱ったりタイルを作り直したりします。`DebugUtils` はナビメッシュの描画などのデバッグ用の補助です。

ビルドの工程を別のツールに分けるならたとえばレベルのビルド ツールには `DebugUtils`・`Recast`・`Detour` を入れ、ゲームの実行ファイルには `Detour` だけを入れます。それぞれのフォルダの `Include/` をインクルード パスに加え `Source/` の `.cpp` をプロジェクトに追加するだけです。

Visual Studio では次の手順になります。

1. リポジトリを取得して使うフォルダを自分のプロジェクトの下にコピーします（Git のサブモジュールにする方法もあります）。
2. ソリューション エクスプローラーで、`Source/*.cpp` を追加します。`DebugUtils` は描画用の `duDebugDraw` を自分で実装するときだけ入れます。
3. プロジェクトのプロパティで、追加のインクルード ディレクトリに各フォルダの `Include` を足します。
4. ソース側では使うヘッダーを `#include` します。

```cpp
// Recast（ナビメッシュを作る側。ビルド ツール）
#include "Recast.h"

// Detour（実行時のナビメッシュと問い合わせ）
#include "DetourNavMesh.h"
#include "DetourNavMeshBuilder.h"   // Recast の結果から、タイル データを作る
#include "DetourNavMeshQuery.h"     // 経路探索などの問い合わせ

// 群衆と動的な障害物（必要なときだけ）
#include "DetourCrowd.h"
#include "DetourTileCache.h"
#include "DetourTileCacheBuilder.h"
```

ヘッダーがプロジェクトのほかのコードと干渉するときは、フォルダごとに `Include` を分けて入れてください。たとえば `DetourCrowd` の中で `DetourNavMeshQuery.h` が読まれるので、`Detour/Include` も必ずインクルード パスに必要です。

### vcpkg で入れる

依存関係マネージャーの vcpkg を使っているなら公式のドキュメントは次のコマンドを案内しています。

```text
vcpkg install recast
```

公式の記述は `recast` ですがポートの名前は版によって変わることがあります。確かめるには `vcpkg search recast` を実行してください。入る内容は公式の記述ではビルド・インストールまでで、どのモジュールが入るかまでは書かれていません。

### CMake と premake

公式のリポジトリには RecastDemo とライブラリ開発用に[premake5](http://premake.github.io/) と [CMake](https://cmake.org/) のビルド スクリプトが付いています。公式は CMake に慣れていなければ premake5 を勧めています。自分のプロジェクトを CMake で作っているならリポジトリのフォルダをサブディレクトリとして追加する使い方が考えられますが、この点は公式のドキュメントに書かれていません。使う前にリポジトリの `CMakeLists.txt` を自分で確認してください。

## プリプロセッサの定義

ビルドのときに定義できるシンボルが 3 つあります。

| シンボル | 用途 |
| --- | --- |
| `RC_DISABLE_ASSERTS` | アサートのマクロを無効にする |
| `DT_POLYREF64` | ポリゴン参照を 64 ビットにする |
| `DT_VIRTUAL_QUERYFILTER` | `dtQueryFilter` を継承できるようにする |

`RC_DISABLE_ASSERTS` はアサートのマクロを無効にします。性能を最大にしたいリリース ビルドで便利です。アサートの動作は自分のハンドラーで差し替えることもできます（`RecastAssert.h` と `DetourAssert.h`）。つまり、デバッグ ビルドでは範囲外の呼び出しがアサートで検出されます。それを残すか外すかはこのシンボルで決まります。

`DT_POLYREF64` はポリゴンの ID（`dtPolyRef`）を 32 ビットではなく 64 ビットにします。一般には必要ありませんが非常に大きな世界で役に立つことがあります。ヘッダーのコメントには 32 ビットの参照で作ったタイルは 64 ビットの参照とは互換性がない、とあります。つまり、保存済みのナビメッシュはこのシンボルを切り替えると読み込めません。切り替えるならナビメッシュの作り直しが前提です。

`DT_VIRTUAL_QUERYFILTER` は `dtQueryFilter` を継承して自分の経路コストを書くときに定義します。有効にすると `dtQueryFilter` のデストラクターと `passFilter`・`getCost` が仮想関数になります。ヘッダーのコメントによるとプラットフォームによっては間接呼び出しや仮想関数呼び出しが高価なので、既定では仮想にせず実装をインライン化しています。継承しないなら定義しないほうが速くなります（[フィルター](query.md#filter)）。

## メモリ確保を差し替える

Recast と Detour はヒープの確保をできるだけ避けています。確保が必要なときはすべて専用の確保関数を経由し、既定ではその中身は `malloc` と `free` を包んだだけです。

自分のアロケーターを使うなら Recast 側は `rcAllocSetCustom`、Detour 側は `dtAllocSetCustom` で関数を差し替えます。

```cpp
#include <cstdlib>

#include "DetourAlloc.h"
#include "RecastAlloc.h"

// Recast 用の確保関数。size はバイト数、hint は寿命の目安
void* MyRcAlloc(size_t size, rcAllocHint hint) {
  (void)hint;  // RC_ALLOC_PERM（関数の後も残る）か RC_ALLOC_TEMP（関数内だけ）。
               // 専用のプールに振り分けるなら、ここで見る
  return std::malloc(size);
}
void MyRcFree(void* ptr) { std::free(ptr); }  // nullptr を渡されても何もしない作りにする

// Detour 用（引数の列挙型だけが dtAllocHint に変わる）
void* MyDtAlloc(size_t size, dtAllocHint hint) {
  (void)hint;  // DT_ALLOC_PERM / DT_ALLOC_TEMP
  return std::malloc(size);
}
void MyDtFree(void* ptr) { std::free(ptr); }

void InstallAllocators() {
  // 最初の確保よりも前に呼ぶ。後から差し替えると、
  // 古い関数で確保した領域を新しい関数で解放してしまい、クラッシュする
  rcAllocSetCustom(MyRcAlloc, MyRcFree);
  dtAllocSetCustom(MyDtAlloc, MyDtFree);
}
```

`hint` は確保した領域の寿命の目安です。`RC_ALLOC_PERM` は関数の呼び出しのあとも残るメモリ、`RC_ALLOC_TEMP` は関数の中だけで使う一時的なメモリです。たとえば、一時用は 1 つのアリーナから確保して、まとめて捨てるといった使い分けができます。

注意点は確保と解放の関数を必ず組で差し替えることです。`rcAlloc` で確保した物を `rcFree` 以外で解放してはいけません。`rcFree` は `nullptr` を渡されても何もせず解放後に渡したポインターを `nullptr` にもしません（ヘッダーの警告）。

ヘッダーのとおり Recast が内部で使う可変長配列の `rcVectorBase`（`std::vector` の代わりのクラス）も、`rcAlloc` と `rcFree` を通ります。タイル キャッシュの確保は別に `dtTileCacheAlloc` を継承して差し替えます（[タイル キャッシュ](tilecache.md)）。

## ログとタイマー（rcContext）

Recast はビルドの途中の様子を `rcContext` で受け取れます。FAQ のとおりログ機能は「あるといえばある」という作りです。`rcContext` はログ（進捗・警告・エラーの 3 段階）とパフォーマンス タイマーの口を用意しますが、中身は空です。ほとんどの Recast の関数は第 1 引数で `rcContext*` を受け取ります。

```cpp
#include <cstdio>

#include "Recast.h"

// 標準出力に書くだけの、最小の rcContext
class ConsoleContext : public rcContext {
 protected:
  // Recast の内部から rcContext::log が呼ばれると、この関数に届く
  void doLog(const rcLogCategory category, const char* msg,
             const int len) override {
    (void)len;  // 整形後の長さ。ここでは使わない
    const char* tag = category == RC_LOG_ERROR     ? "[error] "
                      : category == RC_LOG_WARNING ? "[warn ] "
                                                   : "[info ] ";
    std::printf("%s%s\n", tag, msg);
  }
};
```

`rcContext` のコンストラクターの引数 `state` は、ログとタイマーを有効にするかどうかで、既定は `true` です。ログもタイマーも要らなければ、何も継承していない `rcContext` のインスタンスをそのまま渡せば足ります。`log` は `printf` のように書式を取ります。

タイマーは `RC_TIMER_RASTERIZE_TRIANGLES`（三角形のラスタライズ）や `RC_TIMER_BUILD_REGIONS`（領域の構築）のような工程ごとの種類があります。`doStartTimer`・`doStopTimer`・`doGetAccumulatedTime` を実装すると工程ごとの時間が測れます。`getAccumulatedTime` はタイマーが無効のときあるいは一度も開始されていないときに `-1` を返します。自分の工程にも使えるように `RC_TIMER_TOTAL`（ビルド全体の合計）と `RC_TIMER_TEMP`（自由に使える一時用）が用意されています。スコープを抜けるときに自動で止める `rcScopedTimer` というヘルパーもあります。

## スレッドと C API

公式のロードマップによると Recast には、スレッド用の機能が今のところありません。ただ、ナビメッシュの生成の多く（特にタイルごとの生成）は簡単に並列化できますし、Detour の一部（経路探索を別スレッドで行うなど）も可能と書かれています。タイルごとの生成はお互いに独立しているので、タイルを複数のスレッドに振り分けるのが素直な方法です。ただし、1 つの `rcContext` や 1 つの `dtNavMeshQuery` を複数のスレッドで同時に使えるかどうかは、公式が保証していません。`dtNavMeshQuery` は内部に探索の状態（ノード プールとオープン リスト）を持つので、スレッドごとに 1 つずつ作るのが安全です（ヘッダーから読み取れる範囲の話で、公式の文章が保証しているわけではありません）。

安定した C API はまだありません。公式の文書は Recast の設計が C++ 固有の機能に依存していて、大きな変更なしには安定した API を作りにくいと説明しています。非公式の各言語バインディングは多数ありますが、公式の C API は開発ロードマップの上にあります。そのため、Recast を DLL にして別の言語から使いたいときは、自分で C 向けのラッパーを書くことになります。

## C++ のバージョンと機能

FAQ によると Recast と Detour のコードは、C++98・STL なし・例外なし・RTTI なし・継承は最小限・テンプレートも最小限、という方針を厳密に守っています。このサイトのサンプルは C++23 で書いていますが、取り込む側のコードもライブラリの関数は C++98 の作法（生ポインターと戻り値のステータス）で呼ぶことになります。

## RecastDemo をビルドする

Recast と Detour の本体は依存するライブラリを持ちませんが、**RecastDemo** は SDL（リポジトリには含まれません）を必要とし、単体テストは Catch2（リポジトリに含まれます）を使います。FAQ によればデモの依存は SDL 2・OpenGL・GLU です。公式のドキュメントは premake5 を使う手順を示しています。あらかじめ [premake5](https://github.com/premake/premake-core/releases) をインストールして、実行ファイルのある場所をパスに通しておいてください。

Windows では次の手順になります。

1. SDL2 の最新の開発用ライブラリを [SDL のリポジトリ](https://github.com/libsdl-org/SDL) から取得して、`RecastDemo/Contrib` に展開します。フォルダーの名前を `RecastDemo/Contrib/SDL/lib/x86` というパスが成り立つように変えます。
2. `RecastDemo` フォルダーに移動して、`premake5 vs2022` を実行します。
3. `Build/vs2022/recastnavigation.sln` を Visual Studio 2022 か JetBrains Rider で開きます。
4. `RecastDemo` を起動プロジェクトにして、ビルドして実行します。

macOS では SDL2 の dmg から `SDL2.framework` を取り出して `RecastDemo/Bin` に置き、`premake5 xcode4` を実行して `Build/xcode4/recastnavigation.xcworkspace` を Xcode で開きます。Linux ではディストリビューションの案内に従って SDL2 を入れ `premake5 gmake` を実行したあと、`RecastDemo/Build/gmake` で `make`、`RecastDemo/Bin` で `./RecastDemo` を実行します。プラットフォームとツールチェーンの組み合わせごとの例は、リポジトリの `.github/Build.yaml`（GitHub Actions のスクリプト）にあります。

単体テストは上の手順で premake が「Tests」というビルド ターゲットも生成します。それをビルドすると `RecastDemo/Bin/` に `Tests` という実行ファイルができます。実行するとすべてのテストを走らせて、失敗したものと成功した数を表示します。追加のコマンド ライン オプションは、Catch2 のドキュメントを見てください。

RecastDemo の使い方は [RecastDemo の読み方](demo.md) で説明します。

## ゲームでの使いどころ

ゲームの実行ファイルに `Detour` だけを入れる分け方は、実行ファイルの大きさとビルド時間を抑えられるので有効です。ナビメッシュはレベルをビルドするときに作ってファイルに保存し、ゲームではファイルを読み込んで使います（[保存と読み込み](navmesh.md#save-load)）。

## よくあるミス

??? failure "ビルドとゲームで、`DT_POLYREF64` の定義が食い違う"
    片方だけ 64 ビット参照にすると、`dtPolyRef` の大きさが変わり構造体の配置がずれます。結果は読み込みの失敗や壊れたデータの参照です。ビルドとゲームの両方に同じ定義を付けてください。保存済みのナビメッシュも作り直しが必要です。

??? failure "アロケーターを差し替えたあとで、別の方法で解放する"
    `rcAllocSetCustom` で確保関数を差し替えたのに、`rcAlloc` で確保した領域を `free` で解放するとクラッシュします。解放は `rcFree`（Detour なら `dtFree`）を使います。最初の確保よりも前に差し替えるのも大切です。

??? failure "RecastDemo が起動しない"
    SDL を `RecastDemo/Contrib` に置いていない、またはフォルダーの名前が違うのが典型的な原因です。パス `RecastDemo/Contrib/SDL/lib/x86` が成り立つか確かめてください。

## これだけ覚える

!!! abstract "まとめ"
    - [x] ソースを直接プロジェクトに入れる。ツールは Recast・Detour・DebugUtils、ゲームは Detour だけ
    - [x] メモリは `rcAllocSetCustom` / `dtAllocSetCustom`。ログは `rcContext` を継承する
    - [x] `DT_POLYREF64` はビルドとゲームの両方でそろえる
    - [x] 公式の C API はまだない。C++98 の方針で書かれている

## 関連ページ

- [Recast & Detour](index.md)
- [ナビメッシュとは](overview.md)
- [RecastDemo の読み方](demo.md)
- [Visual Studio：外部ライブラリの入れ方](../../vs/libraries.md)
