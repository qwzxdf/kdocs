---
title: Tracy の導入（Visual Studio）
tags:
  - 外部ライブラリ
  - 最適化
---

# Tracy の導入（Visual Studio）

Tracy は 2 つの部品に分かれています。ゲームに組み込む**クライアント**と記録を見る**ビューアー**（サーバー）です（[仕組み](index.md#architecture)）。入れる作業はゲームのプロジェクトにクライアントのソースを足すこと、計測を有効にする定義を 1 つ足すこと、そして同じ版のビューアーを用意することの 3 つです。公式のマニュアルによると Tracy は MSVC・GCC・Clang で使えて、C++11 が使えれば足ります。このページはクライアントの入れ方を中心に説明して、最後にビューアーの入手方法を書きます。

## 導入 {#install}

=== "Visual Studio"

    1. [GitHub の wolfpld/tracy](https://github.com/wolfpld/tracy) から、リリースのソース（本稿では v0.15.0）を取得して、`third_party/tracy/` に置く（マニュアルは `git submodule` で入れるのを勧めています）
    2. `third_party/tracy/public/TracyClient.cpp` をプロジェクトに追加する
    3. 「C/C++」→「全般」の「追加のインクルード ディレクトリ」に `third_party/tracy/public` を追加する（これで `#include <tracy/Tracy.hpp>` が通る）
    4. 計測する構成（たとえば Release）の「C/C++」→「プリプロセッサ」の「プリプロセッサの定義」に `TRACY_ENABLE` を追加する。**プロジェクト全体**に付ける
    5. 「C/C++」→「全般」の「デバッグ情報の形式」が「編集して続行のプログラム データベース（/ZI）」になっていたら、「プログラム データベース（/Zi）」に変える

    `TracyClient.cpp` を足すだけでクライアントがゲームに入ります。定義の `TRACY_ENABLE` を付けない構成では計測のマクロが空になります。

=== "vcpkg"

    1. 初回だけ Developer PowerShell で `vcpkg integrate install` を実行する（[準備](../../vs/libraries.md#vcpkg)）
    2. ライブラリを入れる

        ```powershell
        vcpkg install tracy:x64-windows
        ```

        （マニフェスト モードなら `vcpkg.json` の `dependencies` に `"tracy"` を足す）
    3. `#include <tracy/Tracy.hpp>` と書けば使える。計測を有効にする構成に `TRACY_ENABLE` を定義する

    この手順は vcpkg の `tracy` のポートが存在することを前提にしています。公式のマニュアルには vcpkg の説明がありません。ポートの版と定義やリンクの扱いは確かめていません。ビューアーの版と合わなくなりやすいので、入れた版を `vcpkg list` で確かめて同じ版のビューアーを用意します。

=== "CMake"

    ```cmake
    # Tracy のオプションは、add_subdirectory（FetchContent）の「前」に決める
    option(TRACY_ENABLE "" ON)
    option(TRACY_ON_DEMAND "" ON)

    include(FetchContent)
    FetchContent_Declare(
      tracy
      GIT_REPOSITORY https://github.com/wolfpld/tracy.git
      GIT_TAG        v0.15.0
      GIT_SHALLOW    TRUE
      GIT_PROGRESS   TRUE)
    FetchContent_MakeAvailable(tracy)

    target_link_libraries(my_game PUBLIC Tracy::TracyClient)
    ```

    マニュアルの例は `GIT_TAG master` です。ここでは、ビューアーの版をそろえやすいようにタグを書きました。`TRACY_ENABLE` の既定値は `OFF` なので `ON` にしないと計測は有効になりません。`Tracy::TracyClient` を計測するターゲットにリンクします。FetchContent の例では `TracyClient` と書くとも説明されています（`Tracy::TracyClient` は別名です）。

    リンク時の最適化（LTO）が使えないプロジェクトでは、Tracy だけに LTO をかける `TRACY_LTO` のオプションがあります。

=== "Meson"

    マニュアルには Meson のラップ（`subprojects/tracy.wrap`）を使う方法があります。`tracy_enable` というオプションを定義して、`dependency('tracy', static: true)` を書くと `TRACY_ENABLE` などの定義が自動で付きます。ビルドの種類は `debugoptimized` にします（デバッグ情報を持ちながら最適化もされるため）。詳しくは公式のマニュアルを見てください。

## 動作確認 {#check}

入れたら一番小さいプログラムで、ビューアーにつなげるところまで確かめます。

```cpp
#include <chrono>
#include <thread>

#include <tracy/Tracy.hpp>

int main() {
  // フレームを 1 つ回すたびに、1 コマが記録される。
  for (int frame = 0; frame < 600; ++frame) {
    {
      ZoneScopedN("Update");  // この波括弧の中が 1 つの区間になる
      std::this_thread::sleep_for(std::chrono::milliseconds(5));
    }
    {
      ZoneScopedN("Render");
      std::this_thread::sleep_for(std::chrono::milliseconds(8));
    }
    FrameMark;  // ここでフレームが終わる
  }
}
```

実行してビューアーを開きプログラム名が出るのを待ちます。「Connect」を押すと約 13 ms ごとのフレームと `Update`（5 ms）・`Render`（8 ms）の 2 つの区間が見えるはずです。見えたら導入は成功です。このコードはコンパイルしていません。マクロの名前はマニュアルにあるものだけを使っています。

## TRACY_ENABLE と計測の有効・無効 {#enable}

<svg class="fig flow" viewBox="0 0 720 150" role="img" aria-label="TRACY_ENABLE の有無でマクロが中身を持つかどうかが決まる">
<defs><marker id="tiA" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">TRACY_ENABLE の有無で、同じソースが変わる</text>
<rect x="16" y="56" width="170" height="44" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="101" y="78" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">ZoneScoped; と書く</text>
<rect x="296" y="36" width="190" height="34" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="391" y="53" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">定義あり：区間を記録する</text>
<rect x="296" y="88" width="190" height="34" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="391" y="105" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">定義なし：何も残らない</text>
<line x1="186" y1="70" x2="296" y2="53" stroke="currentColor" stroke-width="2" marker-end="url(#tiA)"/>
<line x1="186" y1="86" x2="296" y2="105" stroke="currentColor" stroke-width="2" marker-end="url(#tiA)"/>
<text x="560" y="53" style="font-size:12px">プロファイル用の構成</text>
<text x="560" y="105" style="font-size:12px">出荷用の構成</text>
</svg>

Tracy は**既定では何もしません**。公式のマニュアルによると、出荷用のビルドがうっかりプロファイルを取らないようにするためです。`TRACY_ENABLE` を定義したときだけ計測のマクロが中身を持ちます。

マニュアルは定義の仕方について 2 つ注意しています。1 つめは**名前の綴り**です。`TRACY_ENABLE` の後ろに `D` を付けた綴りを書く間違いが起きやすいと書いています。2 つめは**プロジェクト全体で定義する**ことです。一部のソースファイルの先頭で `#define` しても、他のファイルでは有効になりません。コンパイラーのオプション（`/D` や `CFLAGS`）かプロジェクトのプリプロセッサの定義に書きます。

さらに、Tracy は定義されているかどうかだけを見ます。`TRACY_ENABLE=0` と書いても「定義されている」ので有効になります。外したいときは定義そのものを消します。

CMake ではマクロを定義する代わりに `TRACY_ENABLE` のオプションを `ON` にします。同じ名前のマクロがプログラムに渡ります。

## Debug と Release {#config}

マニュアルは計測する対象のゲームを**最適化を有効にしたビルド（Release）**にするよう勧めています。デバッグ ビルドは最適化がなく、アサートなどの検査も入るので、プログラムの動きが別物になり計測する意味が薄いからです。

おすすめは Release に近い「プロファイル用の構成」を 1 つ足して、そこだけに `TRACY_ENABLE` を付けることです。デバッグ情報（`/Zi`）は付けたままにします。Meson の例で `debugoptimized` を勧めているのも関数名を見るためにデバッグ情報が要るためです。

CPU の命令セットにも注意が要ります。マニュアルは `-march=native` のような手元の CPU の命令を使う設定を勧めています。MSVC なら `/arch:AVX2` が近い設定ですが、これはマニュアルの記述ではなく、一般的な知識です。

### デバッガーを付けない {#no-debugger}

Visual Studio の「デバッグの開始」（F5）は、デバッガーが付いた状態になり時間の測定に影響します。マニュアルは**「デバッグなしで開始」（Ctrl + F5）**で動かすよう書いています。

## ビューアーを用意する {#viewer}

ビューアーの入手方法は 2 つあります。

### ビルド済みを使う

GitHub の [Releases](https://github.com/wolfpld/tracy/releases) にビルド済みのビューアーとユーザーマニュアルの PDF が置いてあります。Windows では最新の Visual C++ 再頒布可能パッケージが要ると、マニュアルは書いています。

### 自分でビルドする

マニュアルによるとビルドには CMake を使います。ルートの `CMakeLists.txt` はクライアントの組み込み用です。ビューアーの定義は `profiler` ディレクトリにあります。

```powershell
cmake -B profiler/build -S profiler -DCMAKE_BUILD_TYPE=Release
cmake --build profiler/build --config Release --parallel
```

1 行目は `profiler` のビルドの設定を `profiler/build` に作ります。2 行目が実際のビルドです。ビルドの設定を作るときはネットワークと `git` が必要で、使うライブラリをダウンロードします。毎回ダウンロードを避けるには環境変数 `CPM_SOURCE_CACHE` にキャッシュのフォルダーを設定します。

ビューアーは**64 ビット**の環境で使います。32 ビットでもビルドできますが、サポートされません（メモリの量が足りなくなるため）。

画面のない環境で記録だけ取るコマンドは、`capture` ディレクトリの `tracy-capture` です（[ゲームでの使い方](practice.md#capture)）。

### 版をそろえる {#version}

**クライアントとビューアーは同じ版にそろえます。** マニュアルは「ネットワークのプロトコルが版のあいだで変わることがあり、そのときは接続できない」と書いています。タグを付けた版（`v0.15.0` のように）にそろえておけば、変更が入って困ることがありません。`master` の最新を使うと新しい機能は手に入りますが、マニュアルは `master` は壊れないことを保証していないとはっきり書いています。

## 実行時の設定 {#runtime}

### 計測を始めるタイミング（ON_DEMAND）

既定では Tracy は `main` に入る前から記録を始めます。ビューアーがつながるまでは記録をメモリに溜め続けます。マニュアルによると量によっては数 GB になります。そのうえ、一度つなぐとあとからもう一度つなぐことはできません。

`TRACY_ON_DEMAND` を定義すると**ビューアーがつながっているあいだだけ**記録します。つなぎ直すたびに別の記録になります。注意点は 2 つです。1 つめはつなぐ前から実行中だった区間が、記録に入らないことです。区間は開始と終了の両方が接続中にあるときだけ記録されます。2 つめはそのぶんだけ計測のコストが増えることです。

ゲームではビューアーを付けたり外したりして使うのが普通なので、ON_DEMAND の場合が多くなります（[ゲームでの使い方](practice.md#ondemand)）。

### 短いプログラム

数秒で終わるプログラムはビューアーがつなぐ前に終了してしまいます。環境変数 `TRACY_NO_EXIT` を `1` にすると、接続が来るまで終了しません。環境変数が使いにくい環境では同じ名前の定義を足します。Apple のプラットフォームでは使えません。

### ポート {#port}

クライアントとビューアーは TCP の **8086 番ポート**で通信します。クライアントの存在を知らせる放送（ブロードキャスト）は、UDP です。ポートを変えるマクロは 3 つあります。

- `TRACY_DATA_PORT`: データの通信用
- `TRACY_BROADCAST_PORT`: 放送用
- `TRACY_PORT`: 上の 2 つを同時に変える（個別のマクロのほうが優先される）

環境変数 `TRACY_PORT` でもデータの通信用ポートを変えられます（再コンパイル不要）。何も指定しなくて 8086 が使用中なら別のポートを自動で探します。実際に使われているポートは `TracyPort` のマクロで調べられます。

ファイアウォールやウイルス対策ソフトが通信を止めていると、接続できません。

### ネットワークの公開範囲 {#network}

既定ではクライアントはすべてのネットワーク インターフェースで待ち受けて、IPv6 を優先します。範囲を絞るためのものがあります。

- `TRACY_ONLY_LOCALHOST`: localhost だけで待ち受ける（定義か環境変数）
- `TRACY_NO_BROADCAST`: ネットワーク上に存在を知らせない。手動で IP を指定すればつなげる
- `TRACY_ONLY_IPV4`: IPv4 だけにする

自分の PC の中だけで使うなら `TRACY_ONLY_LOCALHOST` が安全です。

## 複数の DLL がある場合 {#multi-dll}

ゲームが複数の DLL に分かれている場合は、`TracyClient.cpp` を全部の DLL に入れてはいけません。プロセスの中に Tracy のオブジェクトが複数できてしまうからです。**プロファイラ用の DLL を 1 つ**作って（`TracyClient.cpp` を入れる）、実行ファイルとほかの DLL はそれにリンクします。Windows の MSVC では実行ファイル側に `TRACY_IMPORTS` を定義します。DLL を実行中に読み込んだり外したりするとクラッシュする場合は、`TRACY_MANUAL_LIFETIME` を使います。

どの DLL も**同じ定義の組**でビルドしてください。違うと Tracy はリンクの段階で気づいて、`GetProfiler_CFG_E1_OD1_...` のような長い名前のリンクエラーを出します。後ろの記号が定義の組を表します（`TracyMangle.hpp` に一覧があります）。見分けにくい例が 1 つあって、自分のコードに `TRACY_ENABLE` がなくライブラリのほうにある場合は、リンクが通るのに起動すると Tracy が動き出してしまいます。

## 管理者権限 {#admin}

計測の区間には管理者権限はいりません。権限がいるのはシステムの情報（コンテキストスイッチ、サンプリングなど）を取るときです。マニュアルは**権限を与えるのは、ゲーム（クライアント）のほう**だと強調しています。ビューアーに与えても意味がありません（ビューアーは別の PC にあるかもしれないからです）。Visual Studio から実行するなら Visual Studio を管理者として起動すれば、その権限が引き継がれます。

使いたくないときは `TRACY_NO_SYSTEM_TRACING` を定義します（環境変数で実行時に止めることもできます）。

## よくあるミス {#mistakes}

??? failure "計測マクロがあるのに、何も記録されない"
    `TRACY_ENABLE` が一部のファイルにしか定義されていません。または、`TRACY_ENABLE=0` と書いています（値は見られません）。プロジェクト全体の定義にして、`0` ではなく定義そのものを消す書き方にします。

??? failure "error C2131: expression did not evaluate to a constant"
    「編集して続行」（`/ZI`）が有効です。このオプションでコンパイラーが C++ の規則の一部に従わなくなります。デバッグ情報の形式を `/Zi` に変えます。

??? failure "ビューアーにゲームが出てこない"
    ファイアウォールが 8086 番（TCP）または放送の UDP を止めているか、別の PC のあいだで放送が届いていません。同じ PC なら「アドレス」に `127.0.0.1` を入れて接続します。`TRACY_NO_BROADCAST` を付けた場合も一覧には出ません。

??? failure "接続できるが、すぐ切れるまたは表示がおかしい"
    クライアントとビューアーの版が違います。タグをそろえて両方をビルドし直します。

??? failure "仮想マシンで、時刻の精度が悪い"
    マニュアルは仮想環境やクラウドでは、タイムスタンプの精度が落ちたり `CPU doesn't support invariant TSC` のようなエラーが出たりすると書いています。回避策は `TRACY_TIMER_FALLBACK` を定義して低い精度のタイマーを使うことです。可能なら実機で測ります。

## これだけ覚える

- クライアントは `TracyClient.cpp` を足して `TRACY_ENABLE` を**プロジェクト全体**に定義する
- ビューアーはクライアントと**同じ版**にそろえる。ポートは TCP の 8086
- 計測は最適化のあるビルドで、デバッガーなし（Ctrl + F5）で動かす

## 関連ページ

- [Tracy（目次）](index.md)
- [計測の入れ方](zones.md)
- [ゲームでの使い方](practice.md)
- [外部ライブラリの入れ方](../../vs/libraries.md)

## 参考資料

- Tracy Profiler の公式マニュアル（`manual/tracy.tex`、`master`。最新のリリースは v0.15.0）の「First steps」（Initial client setup、Build options、On-demand profiling、Setup for multi-DLL projects、Changing network port、Limitations、Check your environment、Building the server）。読んだ
- 読んでいない範囲: Unix・Android・Docker などの個別のプラットフォームの詳細、Meson と vcpkg の具体的な手順。vcpkg の記述はマニュアルにない
- コードはコンパイルしていない
