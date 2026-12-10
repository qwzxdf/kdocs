---
title: sol2（Lua の組み込み）
tags:
  - 外部ライブラリ
---

# sol2（Lua の組み込み）

敵の動きや会話のイベントを C++ のコードに直接書くと一行直すたびにビルドし直しです。ビルドに数十秒かかるとパラメーターの調整やちょっとした挙動の変更に何十回も待つことになります。

ゲームの中に<strong>スクリプト言語を組み込む</strong>とゲームを起動したままファイルを書き換えるだけで挙動を変えられます。Lua は小さくて速くゲーム用のスクリプト言語として長い実績があります。ただし Lua 本体が用意しているのは C 言語の API で、スタックに値を積んで関数を呼ぶ低レベルな書き方を強いられます。

**sol2** はこの C API を C++ らしい書き方で包むヘッダーのみのライブラリです。`lua["score"] = 100;` のように Lua の変数へ代入したり C++ のクラスを数行で Lua に見せたりできます。公式のドキュメントはライブラリ名を sol3 と書いています（リポジトリの名前は sol2 のままで、vcpkg の名前も `sol2` です）。このシリーズでも sol2 と呼びます。

このシリーズは公式ドキュメント（sol2.readthedocs.io、3.2.3 版）の各章を日本語で順に解説します。サンプルコードは公式の例の趣旨に沿って書き直したもので、**コンパイルして確かめてはいません**。

!!! tip "ポイント"
    Lua の世界は `sol::state`、Lua の値は `sol::object` や `sol::table`、Lua の関数は `sol::function` で扱います。C++ のクラスを見せるのは `new_usertype` です。スクリプトの実行は失敗する前提で書き `sol::protected_function` と `safe_script` でエラーを受けます。毎フレーム大量に境界を越える使い方は遅くなるので、スクリプトに任せるのは頻度が低く変更の多い部分に絞ります。

!!! info "このページを読む前に"
    - [外部ライブラリの入れ方](../../vs/libraries.md)（vcpkg）
    - [リソース管理](../../engine/resource.md)（スクリプトもリソースの 1 つ）

## ページ一覧

公式ドキュメントの章立てに沿って、次のページに分けています。上から順に読むと tutorial の流れになります。

| ページ | 内容 |
| --- | --- |
| [Lua の世界と実行](state.md) | `sol::state`、標準ライブラリ、スクリプトの実行と読み込み環境、バイトコード |
| [変数とテーブル](tables.md) | 読み書き `optional`、`get_or`、テーブルの作成と走査、名前空間、`sol::object` |
| [関数](functions.md) | C++ の関数を Lua へ Lua の関数を C++ へ、複数の戻り値、オーバーロード、ポリシー |
| [ユーザー型（usertype）](usertypes.md) | クラスを Lua に見せるコンストラクター、メタ関数、継承、メモリの配置 |
| [コンテナ](containers.md) | `std::vector` や `std::map` を Lua に渡す `as_table`、`nested` |
| [コルーチンとスレッド](coroutines-threads.md) | `sol::coroutine`、`sol::thread`、`yielding`、スレッドの安全性 |
| [エラーと安全性](errors-safety.md) | エラー処理、例外、安全性のマクロ、パニック、コンパイルの注意 |
| [所有権とカスタマイズ](ownership-customization.md) | オブジェクトの寿命、`stack` の拡張点、`unique_usertype_traits` |
| [基本型・参照型・走査キー](core-types.md) | `sol::type`、`reference`、`stack_reference`、`lua_value`、`create_if_nil` |

## 導入（Visual Studio） {#setup}

vcpkg で sol2 と Lua を入れます。

```json
{
  "dependencies": ["sol2", "lua"]
}
```

sol2 はヘッダーのみのライブラリで、Lua 本体は別のライブラリです。どちらも `vcpkg.json` に書けば Visual Studio が自動で入れます。公式のドキュメントでは Lua は「素の Lua」と「LuaJIT」のどちらでもよいとされています。公式は初心者に素の Lua を勧めています。LuaJIT は速い代わりに Lua 5.1 相当で、いくつか注意点があります。sol2 の書き方はどちらでも変わりません。

そのほかの方法は 2 つあります。1 つは GitHub のリリースにある単一ヘッダー（`sol.hpp`）をダウンロードして、インクルードパスに置く方法です。バージョン管理に入れて持ち運びやすいので、公式はこちらを勧めています。もう 1 つはリポジトリを clone して `single/sol/sol.hpp` か `sol.hpp` を指す方法です。どちらでも Lua のヘッダーとライブラリは別に用意します。Visual Studio で Lua を自分でビルドするなら Lua のソースをプロジェクトに入れて静的ライブラリとして作ります。DLL にした場合はプリプロセッサに `LUA_BUILD_AS_DLL=1` を定義します。

C++ の標準は C++14 以上が要ります。`auto` に関する大量のエラーが出たら、C++ の標準の指定を疑ってください。g++ と clang++ は `--std=c++17` のようなオプションが必要です。Visual C++ は既定で有効です。

## 最小の例 {#minimal}

```cpp
#define SOL_ALL_SAFETIES_ON 1                  // 安全確認を全部有効にする（開発中は付ける）
#include <sol/sol.hpp>

int main() {
  sol::state lua;                              // Lua の世界を 1 つ作る
  lua.open_libraries(sol::lib::base);          // print などの基本ライブラリを開く
  lua.script("print('bark bark bark!')");      // 文字列を Lua のコードとして実行する
}
```

`SOL_ALL_SAFETIES_ON` は型の確認や引数の検査を全部有効にするマクロです。有効にしないと型の間違いが検査されずにクラッシュや不正な値になります。開発中は付けておき速度が問題になってから外せるかを計測します。詳しくは[エラーと安全性](errors-safety.md)で説明します。

`sol::state` は 1 つの Lua の世界（`lua_State`）を作って持ちます。スコープを抜けると片付けられます。`open_libraries` はスクリプトから使える標準ライブラリを選んで開きます。何も開かなければ `print` すら使えません。

`lua.script` は文字列をそのまま Lua として実行します。Lua から C++ へ値を戻す例もすぐ書けます。

```cpp
  lua["score"] = 100;                          // C++ から、Lua のグローバル変数 score に代入
  lua.script("score = score + 50");            // Lua 側で変更する
  int score = lua["score"];                    // 読み戻すと 150（暗黙変換で int になる）
```

`lua["score"]` はグローバル変数への参照のように振る舞います。代入すれば書き込みになり変数や引数に代入すれば読み込みになります。右辺が `int` なので値は C++ の `int` に変換されます。Lua 側で `score` が数でなかったときは、安全確認を有効にしていればエラーになります。無効だと不正な値が返ります。

## sol2 でできること {#features}

公式の feature 一覧にある機能をこの解説のどこで扱うかを先に並べます。

テーブルは `table["a"]["b"]["c"] = 24;` のように入れ子のまま書き込めます。途中の評価は遅延されるので読み書きの瞬間にまとめて行われます。`sol::optional` を使えば存在しないキーを調べても落ちずに空の結果が得られます（[変数とテーブル](tables.md)）。

関数は C++ の関数・ラムダ・メンバー関数を Lua に渡せます。Lua の関数も `sol::function` で取り出せます。`sol::protected_function` はエラーを受け取れます。オーバーロードは `sol::overload` で 1 つの名前に複数の C++ 関数を割り当てます（[関数](functions.md)）。

C++ のクラスは usertype として見せます。メンバー関数・メンバー変数・getter と setter の対・自由関数・ファクトリー関数を持てます。ポインターや参照は Lua とメモリを共有し、値で取り出すとコピーされます（[ユーザー型](usertypes.md)）。

コルーチンは通常の関数のように呼べます。別の Lua スレッドの上でも動かせます（[コルーチンとスレッド](coroutines-threads.md)）。`sol::stack` の `getter`・`pusher`・`checker` を特殊化すれば、自作の型を Lua の値に結び付けられます（[所有権とカスタマイズ](ownership-customization.md)）。

対応する Lua は 5.1・5.2・5.3 以降と LuaJIT 2.0.4 以降（2.1.x-beta3 以降を含む）です。バージョンの違いは互換ヘッダーが吸収します。RTTI を使わず例外を無効にしたビルドにも対応します。公式のページは他のバインディング・ライブラリ（kaguya、Selene、luawrapper、SWIG、luabind など）と機能を比べていますが、比較は作者自身のもので速さの数字も自己申告です。ここでは取り上げません。

## ゲームでの使いどころ {#use}

ゲームの中で Lua に任せやすいのは、敵や NPC の振る舞い会話やイベントの進行、アイテムや技のパラメーターの定義です。これらは変更の回数が多く 1 フレームに何千回も呼ぶものではありません。

C++ に残すのは物理や描画や経路探索のような重い処理です。方針は **重い処理は C++、決め事や流れはスクリプト**です。C++ と Lua の境界を越える呼び出しにはコストがかかります。公式の[性能](errors-safety.md#performance)の節は 1 回の C++ 呼び出しで 5〜11 ナノ秒程度（2015 年ごろのマシンでの最後の測定）としています。1 フレームに数千回越えても数十マイクロ秒ですが、境界を越える回数を減らす設計のほうが効きます。

## スクリプトの読み込み直し {#reload}

ファイルの更新時刻を毎秒チェックし、変わっていたら `script_file` を再実行します。関数が上書きされるだけなので、ゲームを止めずに挙動を変えられます。状態をスクリプトのグローバル変数に持たせていると読み込み直しで失われるので、残したい状態は C++ 側のオブジェクトに持たせます。

## よくあるミス {#mistakes}

??? failure "スクリプトの書き間違いで、ゲームが落ちる"
    既定の `sol::function` や `script` は成功を前提にしています。失敗するとパニックになり既定では例外が飛びます。`sol::protected_function` や `safe_script` を使いエラーはログに出して続行します。

??? failure "`io` や `os` が使えて危険"
    `open_libraries` で必要なものだけを開きます。ファイル操作や OS の呼び出しをスクリプトに許さない設計にできます。環境（`sol::environment`）で隠す方法もあります。

??? failure "Lua が持つオブジェクトが C++ 側で消えて、クラッシュする"
    ポインターを直接渡さず[ハンドル](../../engine/handle.md)や ID で渡します。`sol::object` などの参照型は `sol::state` より先に破棄します。

## これだけ覚える {#summary}

- sol2 は Lua の C API を C++ らしく包む。`sol::state` と `lua["名前"]` が基本
- 失敗する前提で書く。`protected_function`・`safe_script`・`optional` でエラーを受ける
- 重い処理は C++、決め事はスクリプト。オブジェクトの寿命に注意する

## 関連ページ

- [外部ライブラリ](../index.md)
- [リソース管理](../../engine/resource.md)
- [ハンドルと世代 ID](../../engine/handle.md)
- [pybind11（Python との連携）](../pybind11/index.md)
