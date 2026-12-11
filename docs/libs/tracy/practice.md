---
title: Tracy のゲームでの使い方（フレーム予算・粒度・自動キャプチャ）
tags:
  - 外部ライブラリ
  - 最適化
---

# Tracy のゲームでの使い方（フレーム予算・粒度・自動キャプチャ）

<div class="page-badges" markdown>
<span class="rank rank-often">よく使う</span>
<span class="ver ver-11">C++11〜</span>
</div>

マクロの使い方が分かっても実際のゲームでは迷うことが残ります。どこにゾーンを置くのか。計測そのものでゲームが遅くならないか。出荷するビルドからはどう外すのか。集めた記録をどう見て何を直すのか。このページではそうした「使い方の判断」を公式のマニュアルの記述と一般的な考え方に分けて説明します。マクロの意味は[計測の入れ方](zones.md)にあります。

## フレーム予算で見る {#budget}

60 FPS のゲームは 1 フレームを 1000 ms ÷ 60 ≒ 16.67 ms で終えなければなりません。マニュアルも 60 FPS のゲームは更新と描画の全部に 16 ms ほどしかないと書いています。この 16.67 ms が**予算**で、Tracy の画面は予算を超えたフレームを探すためにあります。

$$
\text{予算}[\text{ms}] = \frac{1000}{\text{目標 FPS}}
$$

$\text{FPS}$ は 1 秒あたりのフレーム数です。30 FPS なら $1000/30 \approx 33.3$ ms、120 FPS なら $1000/120 \approx 8.33$ ms です。目標を上げると予算は反比例して縮みます。

予算の中身をシステムごとに割り振っておくと記録を見るときの基準になります。次の配分は見方の例です（このゲームに合わせた架空の数字です）。

<svg class="fig flow" viewBox="0 0 720 200" role="img" aria-label="16.67 ms の予算を、更新 4 ms、物理 3 ms、描画 8 ms、余裕 1.67 ms に分けた帯。実測は描画が 12 ms で、予算を超えた">
<text x="14" y="22" class="fig-title">16.67 ms の予算と、ある重いフレーム</text>
<rect x="20" y="40" width="96" height="34" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.5"/>
<text x="68" y="57" text-anchor="middle" dominant-baseline="central" style="font-size:12px">更新 4</text>
<rect x="116" y="40" width="72" height="34" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.5"/>
<text x="152" y="57" text-anchor="middle" dominant-baseline="central" style="font-size:12px">物理 3</text>
<rect x="188" y="40" width="192" height="34" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.5"/>
<text x="284" y="57" text-anchor="middle" dominant-baseline="central" style="font-size:12px">描画 8</text>
<rect x="380" y="40" width="40" height="34" fill="none" stroke="currentColor" stroke-width="1.5" stroke-dasharray="4 3"/>
<text x="400" y="57" text-anchor="middle" dominant-baseline="central" style="font-size:12px">余裕</text>
<text x="20" y="96" style="font-size:12px">予算（16.67 ms）。1 ms = 24 px</text>
<rect x="20" y="118" width="96" height="34" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.5"/>
<text x="68" y="135" text-anchor="middle" dominant-baseline="central" style="font-size:12px">更新 4</text>
<rect x="116" y="118" width="72" height="34" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.5"/>
<text x="152" y="135" text-anchor="middle" dominant-baseline="central" style="font-size:12px">物理 3</text>
<rect x="188" y="118" width="288" height="34" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.5"/>
<text x="332" y="135" text-anchor="middle" dominant-baseline="central" style="font-size:12px;font-weight:600">描画 12（4 ms 超過）</text>
<line x1="420" y1="108" x2="420" y2="162" stroke="#e5aa28" stroke-width="2"/>
<text x="426" y="172" style="font-size:12px">予算の終わり</text>
<text x="20" y="190" style="font-size:12px">合計 19 ms は、約 52.6 FPS。60 FPS のフレームが 1 つ飛ぶ</text>
</svg>

図の 2 段目の合計は $4 + 3 + 12 = 19$ ms で、$1000/19 \approx 52.6$ FPS に相当します。ただし 1 フレームだけの話なので、平均の FPS にはほとんど出ません。ここが「平均では見えない」問題です。ビューアーの一番上のフレームのグラフで、予算を超えた棒を探してそれをクリックします。そのフレームの時間軸が見えるので、どのゾーンが幅を取ったかが分かります。

予算を決めておく利点は「速いか遅いか」の議論が、数字になることです。たとえば描画に 8 ms と決めたなら記録で 12 ms と出たとき 4 ms 削る目標が立ちます。詳しい考え方は[フレーム予算](../../optimize/frame-budget.md)で説明しています。

### フレームの区切りの置き方 {#frame-mark}

`FrameMark` はマニュアルによると描画を終えた直後（バッファのスワップの直後）に置きます。ゲームでは `Present` の呼び出しの直後です。置き場所によって「1 フレームの幅」が変わります。`Present` の前に置くと `Present` が垂直同期を待つ時間が、次のフレームの先頭に入ります。どちらでもフレームの幅は同じ周期で並びますが、ゾーンの見え方が変わるのでプロジェクトで 1 つに決めておきます。

固定ステップの物理や別のスレッドで動く音は、メインのフレームとは周期が違います。これらは `FrameMarkNamed` か `FrameMarkStart`・`FrameMarkEnd` で別の組にして、物理の 1 ステップが予算内かどうかを見ます。

## どこにゾーンを置くか {#granularity}

置きすぎると記録が読めなくなります。置かなすぎると原因に届きません。マニュアルは**まずメインループとそこから呼ばれる関数に印を入れそこから深い関数へ進む**方法を勧めています。サンプリング（呼び出し履歴の自動収集）で、気になる場所を見つけてからゾーンを足す方法も挙げています。

次の順で入れていくと迷いません。

1. **メインループ全体と各システムの入口**（更新・物理・描画・音・入力）に `ZoneScoped`。最初はここだけでよい
2. 重いフレームで幅の広かったシステムの**中の大きなまとまり**（描画のパスごと、AI の種類ごと）に足す
3. 「同じ関数が 1 フレームに何千回も呼ばれる」ような所は、ゾーンを**ループの外側**に置く。ループの中の 1 回ごとには置かない

3 つ目の理由を数で見積もります。1 区間のコストはマニュアルの測定で約 2.25 ns でした。1 フレームに 10 万個のゾーンを置くと$100{,}000 \times 2.25\ \text{ns} = 0.225$ ms です。予算の 1.4% で許せる大きさです。ところが、1 回の処理が 20 ns しかないのに、そこに 2.25 ns のゾーンを付けると、計っている処理の 1 割以上が、計測の分になります。しかもビューアーの時間軸に 10 万個の細かい積み木が並んで、読めなくなります。

ゾーンを 1 つ置くかどうかの目安は、**その処理が数マイクロ秒以上かかるか**です（これは、マニュアルにある基準ではなく、上の見積もりからの目安です）。それより短い処理はまとめて 1 つのゾーンにします。

```cpp
void UpdateEnemies(std::vector<Enemy>& enemies) {
  ZoneScopedN("UpdateEnemies");              // 全体で 1 つ。ここが基本の粒度
  ZoneValue(static_cast<uint64_t>(enemies.size()));  // 数を添える。時間と比べられる
  for (Enemy& e : enemies) {
    e.Update();                              // 1 体ごとにゾーンは置かない
  }
}
```

数を `ZoneValue` で添えておくと「敵の数が増えたときだけ遅い」という関係が、記録から読めます。

### 条件つきでゾーンを置く {#active}

細かいゾーンを普段は外しておき調べるときだけ有効にしたいことがあります。`ZoneNamed` の第 3 引数がそのための仕掛けです（[ZoneNamed](zones.md#zonenamed)）。

```cpp
// ビルドの定義で決める。false が定数なら、コードごとなくなる
#ifdef DETAILED_PROFILE
constexpr bool kDetail = true;
#else
constexpr bool kDetail = false;
#endif

void DrawMeshes() {
  ZoneNamedN(detail, "DrawMeshesDetail", kDetail);  // 定数 false なら、コストはゼロ
  // ...
}
```

マニュアルは条件が定数なら分岐のないコードになり `false` ならゾーンのコードそのものが存在しなくなると説明しています。実行時の変数も渡せますがその場合は分岐が 1 つ残ります。

## 名前の付け方 {#naming}

ビューアーは同じゾーンを**静的な名前**でまとめます（統計や検索で）。名前の付け方で読みやすさが大きく変わります。

関数名のままでも動きますが `namespace::Class::Method` の長い名前は、時間軸の積み木の上に収まらず読めません。`ZoneScopedN` で短い名前を付けます。名前は**システム名**（`Update`、`Physics`、`Render`）と**中の段階**（`Shadow`、`Main`）に分けて階層で読めるようにします。

同じ処理を複数の場所から呼ぶなら同じ名前に統一します。ビューアーは名前（と場所）ごとに合計と回数を集計するので、同じ名前なら「全体で何 ms 使ったか」が 1 行で見られます。逆に、`ZoneName` で動的に付けた名前は統計のまとめには使われません（マニュアルの記述）。呼び出しごとの違い（ファイル名・敵の ID）は、名前でなく `ZoneText` や `ZoneValue` で添えるのが、素直な使い方です。

色はシステムごとに決めます。`ZoneScopedNC("Physics", 0x00AA55)` のようにして物理は緑、描画は青、と固定すれば時間軸を遠くから見ても、どのシステムが幅を取っているか分かります。

スレッドには必ず名前を付けます（`tracy::SetThreadName`）。名前のないスレッドは ID の数字で並ぶので、ジョブ システムのどのワーカーか分かりません。

## オーバーヘッドを確かめる {#overhead}

マニュアルの数字は 2.25 ns/ゾーンでした（[仕組み](index.md#overhead)）。ただし、これは 1 つの測定環境の値です。ゲームごとに自分で確かめます。

1. 計測ありの構成（`TRACY_ENABLE` を定義）と計測なしの構成で、**同じシーン**の 1 フレームの平均時間を比べる
2. その差を 1 フレームのゾーンの数で割る。ゾーンの数はビューアーの統計で分かる

たとえば、計測ありが 10.40 ms、計測なしが 10.20 ms で、1 フレームのゾーンが 50,000 個なら$0.20\ \text{ms} / 50{,}000 = 4\ \text{ns}$ です（この数字は計算例です）。これがマニュアルの 2.25 ns よりずっと大きいならゾーンが多すぎるか、`ON_DEMAND` やコールスタックつきのゾーンなど重い設定を使っています。

コストが上がる設定がマニュアルにいくつかあります。

- **`TRACY_ON_DEMAND`**: 接続の状態を整えるため、計測 1 回ごとに時間が少し増える（マニュアルの注意書き）
- **呼び出し履歴つきのゾーン（`ZoneScopedS` など）**: x64 で、深さ 1 でも約 98 ns、深さ 10 で約 306 ns
- **`TRACY_FIBERS`**: ゾーンの記録に余分な処理が入る
- **ロックの記録**（`TracyLockable`）や**メモリの記録**（`TracyAlloc`）: 発生する回数が多いので、全体への影響が出やすい

計測をつけた状態でも 60 FPS を保てなければ、計測のせいで挙動が変わってしまいます。重いゾーンの置き方を見直すか見たい範囲だけに絞ります。

### 計測の影響を下げる環境 {#env}

マニュアルは**測る環境**にもかなりの紙面を割いています。ゲームで特に関係するものを挙げます。

- **ほかのアプリを閉じる**。ブラウザーやチャット、ゲームランチャーが CPU を取り合う
- **デバッガーを付けない**。Visual Studio では「デバッグなしで開始」（Ctrl + F5）
- **ターボ ブーストや省電力**で、周波数が変動して同じコードの所要時間がばらつく。マニュアルは無効にして基本周波数で測るのが、結果を安定させると書いている。ただし、実機のゲームはターボ付きで動くので、どちらで測るかは目的で決める
- **仮想マシン・クラウド**はタイムスタンプの精度が落ちる。実機で測る

計測する時間は**同じ場面を複数回**測って、ばらつきを見ます。1 回の記録でばらつきと本当の違いを区別することはできません。

## リリース ビルドで外す {#strip}

出荷するゲームには Tracy を入れません。`TRACY_ENABLE` を定義しなければマクロが空になって、計測のコードは消えます（[TRACY_ENABLE](install.md#enable)）。マニュアルによると Tracy は既定で無効です。

構成を次のように分けるのが基本です。

| 構成 | 最適化 | TRACY_ENABLE | 用途 |
| --- | --- | --- | --- |
| Debug | なし | なし | 開発中のデバッグ |
| Profile | あり | あり | 計測用 |
| Release | あり | なし | 出荷 |

Profile と Release は、`TRACY_ENABLE` の有無だけが違うようにします。ほかの設定が違うと Profile で測った結果が、Release に当てはまりません。

出荷するビルドから Tracy を確実に外す方法を 2 つ挙げます。

1. **`TRACY_ENABLE` を定義する構成を 1 つの構成だけにする**。ほかの構成には定義しない。プロジェクトの定義を調べて `TRACY_ENABLE` が Release に混ざっていないことを確かめる
2. **ソースに `#include <tracy/Tracy.hpp>` を書いたままでよい**。定義がなければマクロが空になるだけです。`#ifdef` で囲む必要はありません

出荷用の実行ファイルに `TracyClient.cpp` をリンクしたままでも `TRACY_ENABLE` がなければ、何も動きません。ただ、リンクするものが増えるので Release の構成から外す人もいます。複数の DLL がある場合は定義の組をそろえます（[複数の DLL](install.md#multi-dll)）。1 つだけ定義が違うとリンクエラーになるか見えない所で Tracy が動き出します。

もう 1 つ安全面の話です。計測ありのビルドは既定で**ネットワークのポートを開いて**待ち受けます（TCP の 8086）。さらに、計測は実行コードの一部をビューアーに送ります（`TRACY_NO_CODE_TRANSFER` で止められます）。公開するビルドや社外に渡すビルドには、`TRACY_ENABLE` を付けません。社内の PC でも `TRACY_ONLY_LOCALHOST` で同じ PC からしかつなげないようにする手があります。

## ON_DEMAND で、普段は何も溜めない {#ondemand}

既定の Tracy は起動した直後から記録して、ビューアーがつながるまでメモリに溜め続けます。マニュアルによると量によっては数 GB になります。QA の人や開発中のビルドで、常にゲームが重くなるのは困ります。

`TRACY_ON_DEMAND` を定義すると**ビューアーがつながっているあいだだけ**記録します。普段はほとんど何もしません。必要なときにビューアーをつなげ見終わったら切ります。つなぎ直すたびに別の記録として扱われます。

代償もあります。接続の状態に合わせる処理が入るため、計測 1 回ごとのコストが少し増えます。また、つなぐ前から実行中だったゾーンは記録に入りません。ゲームの起動時のロードなど最初の数秒を見たいときは、`ON_DEMAND` を使わず既定のモードで起動してすぐ記録します。

```cpp
// CMake の例。プロファイル用の構成だけに定義する
// target_compile_definitions(my_game PRIVATE
//   $<$<CONFIG:Profile>:TRACY_ENABLE;TRACY_ON_DEMAND>)
```

上は構成ごとに定義を足す CMake の書き方の一例です（ジェネレーター式は、CMake の標準の機能で Tracy のマニュアルにはありません）。`TracyIsConnected` のマクロでいま接続中かどうかを調べられます。接続している間だけ重い情報を作るのに使えます。

```cpp
if (TracyIsConnected) {            // ビューアーがつながっているときだけ
  TracyMessageL("debug overlay on");
}
```

## 自動でキャプチャする {#capture}

ビューアーを開いて操作するのは、手作業です。毎晩のビルドで同じシーンを動かして、フレーム時間を記録しておきたいときは、画面のないコマンド **`tracy-capture`** を使います。`capture` ディレクトリにソースがあります（[導入](install.md#viewer)）。

次の引数を使います。

- `-o output.tracy`: 保存するファイル名（必須）
- `-a address`: ゲームの IP アドレス。省略すると `localhost`
- `-p port`: ポート
- `-f`: 同名のファイルがあっても上書きする
- `-s seconds`: 指定した秒数だけ記録して、自動で切る
- `-m memlimit`: 記録のメモリの上限をシステムのメモリの割合で指定する。超えると接続を切る

ゲームを起動してから `tracy-capture` を走らせます。ゲームが起動していなければつながるまで待ちます。

```powershell
# 1. ゲームを、プロファイル用の構成で、自動のデモ シーンで起動する
Start-Process .\my_game_profile.exe -ArgumentList "--demo","--exit-after","60"

# 2. 60 秒だけ記録して、ファイルに保存する
.\tracy-capture.exe -o nightly\run.tracy -f -s 60 -m 50
```

`-s 60` で 60 秒で止まり `-m 50` でメモリが 50% を超えたら切ります。保存した `.tracy` ファイルはビューアーで開けます。ゲームの引数（`--demo` など）はこのゲーム固有のダミーです（Tracy の機能ではありません）。

毎晩のビルドで前の日の記録と比べたいときは、ビューアーの比較機能（Compare traces）が使えます。ただし、このページではその使い方をマニュアルの該当の章を読んでいないので、説明しません。ビューアーの機能は[ビューアーの使い方](viewer.md)を見てください。

### 短いゲームやすぐ終わるテスト {#noexit}

起動して数秒で終わるテストは `tracy-capture` がつなぐ前に終わります。環境変数 `TRACY_NO_EXIT` を `1` にすると、接続が来るまでプロセスが終了しません。

### 複数のプロセスを同時に記録する {#daemon}

サーバーとクライアントが別プロセスのゲームなどでは、`tracy-capture-daemon` が使えます。ネットワークに届く UDP の放送を聞いて、見つけたクライアントを自動で記録します。保存先のディレクトリを `-o` で指定します。ファイルは `<プログラム名>_<IP>_<ポート>.tracy` でクライアントごとに分かれます。`--filter-name` と `--filter-port` で記録する相手を絞れます。複数の記録は `tracy-merge` で 1 つにまとめられます。ただし、まとめるときに失われるデータ（GPU・メモリ・呼び出し履歴・ロック・コンテキストスイッチ・フレーム画像）があります。

## 手元で 1 から回す手順 {#workflow}

初めて使うときのおすすめの順です。

1. **Profile 構成を作る**。最適化あり・デバッグ情報あり・`TRACY_ENABLE` あり。`TRACY_ON_DEMAND` も付ける
2. **メインループに `FrameMark`、各システムの入口に `ZoneScoped`**（`ZoneScopedN` で短い名前）を入れる
3. ゲームを **Ctrl + F5** で起動して、ビューアーを開いて **Connect**
4. 実際に遊んで**重いフレームを探す**。フレームの棒グラフで予算を超えたものを選ぶ
5. そのフレームで**幅の広いゾーンをたどる**。足りなければその中にゾーンを足して、もう一度測る
6. 直したら**同じシーンで測り直す**。ゾーンの合計時間が減ったかを数字で確かめる

6 番を省略すると「速くなった気がする」で終わります。数字で比べることが計測の意味です。

## 完成形：プロファイル構成に切り替わる計測用ヘッダー {#complete}

ゲーム全体で使うマクロを 1 つのヘッダーにまとめておくとあとで差し替えられます。次の例はゲーム側の名前（`PROFILE_*`）で包み Tracy を使う構成と使わない構成を切り替えます。マクロはマニュアルにあるものだけを使っています。このコードはコンパイルしていません。

```cpp
// profile.h : ゲーム全体の計測マクロ。Tracy への依存を、ここに閉じ込める
#pragma once

#if defined(TRACY_ENABLE)
#include <tracy/Tracy.hpp>

// システムごとの色（0xRRGGBB）。黒は 0x000001 を使う
constexpr unsigned kColorUpdate = 0x4C8BF5;
constexpr unsigned kColorPhysics = 0x00AA55;
constexpr unsigned kColorRender = 0xE5AA28;

#define PROFILE_FRAME()          FrameMark
#define PROFILE_SCOPE(name)      ZoneScopedN(name)
#define PROFILE_SYSTEM(name, c)  ZoneScopedNC(name, c)
#define PROFILE_VALUE(v)         ZoneValue(static_cast<uint64_t>(v))
#define PROFILE_PLOT(name, v)    TracyPlot(name, static_cast<int64_t>(v))
#define PROFILE_MESSAGE(text)    TracyMessageL(text)
#else
// Tracy がない構成では、すべて空にする。呼び出し側の #ifdef は不要
#define PROFILE_FRAME()
#define PROFILE_SCOPE(name)
#define PROFILE_SYSTEM(name, c)
#define PROFILE_VALUE(v)
#define PROFILE_PLOT(name, v)
#define PROFILE_MESSAGE(text)
#endif
```

`PROFILE_FRAME()` などは Tracy のマクロを 1 つずつ包むだけです。包む理由は計測の道具を別のものに替えたくなったときにゲームのコードを書き換えずに済むようにするためです。逆に、`ZoneScoped` を直接使う書き方のほうが、マクロの種類が増えたときに素直です。この包みが必要かはプロジェクトの判断です。

```cpp
// game.cpp
#include <vector>

#include "profile.h"

void UpdateEnemies(std::vector<int>& enemies) {
  PROFILE_SYSTEM("UpdateEnemies", kColorUpdate);
  PROFILE_VALUE(enemies.size());      // 敵の数。時間との関係を見る
  for (int& e : enemies) { ++e; }
}

void RunFrame(std::vector<int>& enemies) {
  {
    PROFILE_SCOPE("Update");
    UpdateEnemies(enemies);
  }
  PROFILE_PLOT("Enemies", enemies.size());
}

int main() {
  std::vector<int> enemies(1000);
  for (int frame = 0; frame < 600; ++frame) {
    RunFrame(enemies);
    PROFILE_FRAME();  // 毎フレームの最後に
  }
}
```

`#ifdef` を呼び出し側に書かなくて済むので、Release 構成では `PROFILE_*` が全部空になり実行コードに何も残りません。ただし、`ZoneScopedN(name)` は `name` を文字列リテラルとして受けるので、`PROFILE_SCOPE` にもリテラルを渡します。

## よくあるミス {#mistakes}

??? failure "デバッグ ビルドで測って、結論を間違える"
    最適化がなく検査コードも入るので、速さが実機と別物です。計測は最適化ありの構成で行います。マニュアルもデバッグ ビルドの計測は意味が薄いと書いています。

??? failure "F5 で起動して、結果がばらつく"
    デバッガーが付いていると、時間に影響します。「デバッグなしで開始」（Ctrl + F5）で動かします。

??? failure "細かいゾーンを全部の関数に付けて、記録が読めない"
    1 つあたりは 2 ns 台でも数が増えると時間軸が積み木だらけになり、計測の分も目立ちます。ゲームの 1 フレームに数万個を超えるなら細かい所は外して、システムと大きなまとまりに絞ります。

??? failure "ビューアーをつなぐとゲームが数 GB のメモリを使う"
    既定のモードは接続するまでの記録をメモリに溜めます。`TRACY_ON_DEMAND` を定義すればつなぐまで記録しません。

??? failure "ビューアーから、いったん切ったらつなぎ直せない"
    ON_DEMAND でないと最初の接続のあとは、再接続できません。つなぎ直したいなら `TRACY_ON_DEMAND` にします。

??? failure "出荷するビルドに TRACY_ENABLE が残っている"
    ポートが開き計測のコストも入ります。Release の構成の定義を調べて、定義を消します。ビルド後の自動テストで `TRACY_ENABLE` が定義されていないことを確かめるのも手です。

??? failure "1 回の記録で、速くなった・遅くなったと決める"
    CPU の周波数の変動やほかのアプリの影響で、時間はばらつきます。同じ場面を複数回測ってゾーンの合計時間を比べます。

??? failure "CI で、tracy-capture が何も保存せずに終わる"
    ゲームの起動が遅れて、`tracy-capture` が先に動くとつながるまで待ち続けます。逆に、ゲームが先に終わってしまうと記録できません。`TRACY_NO_EXIT` を `1` にして終了を待たせます。ゲームがクラッシュするとそこまでの記録しか残りません（マニュアルには、クラッシュ時の取り扱いの節があります。読んでいません）。

## これだけ覚える

- 予算は 1000 ÷ FPS ms。重いフレームを棒グラフから探す
- ゾーンはシステムの入口と大きなまとまりに置く。細かいループの中には置かない
- コストは自分の環境で確かめる（マニュアルの値は、約 2.25 ns/ゾーン）
- 出荷では `TRACY_ENABLE` を定義しない。普段は `TRACY_ON_DEMAND`
- 自動化は `tracy-capture -s 秒 -o ファイル`

## 関連ページ

- [Tracy（目次）](index.md)
- [導入](install.md)
- [計測の入れ方](zones.md)
- [フレーム予算](../../optimize/frame-budget.md)
- [計測の進め方](../../optimize/measure.md)
- [Tracy の短い紹介](../../vs/tracy.md)

## 参考資料

- Tracy Profiler の公式マニュアル（`manual/tracy.tex`、`master`。最新のリリースは v0.15.0）の「A quick look at Tracy Profiler」（Performance impact）、「First steps」（On-demand profiling、Check your environment）、「Client markup」、「Capturing the data」（Command line、Multi-client capture daemon、Merging trace files）。読んだ
- 読んでいない範囲: Compare traces（記録の比較）、Crash handling、ビューアーの各画面。ここで書いた粒度の判断（数マイクロ秒の目安）、構成の分け方、CI の例はマニュアルの記述ではなく、一般的な考え方と見積もりにもとづく
- 数字の例（19 ms、0.2 ms、50,000 個など）は計算の説明用の架空の値で、コードはコンパイルしていない
