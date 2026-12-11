---
title: Tracy（フレームごとに見るプロファイラ）
tags:
  - 外部ライブラリ
  - 最適化
---

# Tracy（フレームごとに見るプロファイラ）

<div class="page-badges" markdown>
<span class="rank rank-often">よく使う</span>
<span class="ver ver-11">C++11〜</span>
</div>

ゲームが「たまにカクつく」と言われて、プロファイラを開いたとします。集計表には `Update` が 4%、`Render` が 30% と出ますがカクつきの理由は分かりません。原因は 3 秒に 1 回だけ走るアセットの読み込みや特定のフレームで起きるメモリの確保かもしれません。平均の中ではそのフレームは 1 万フレームのうちの 1 つにすぎず埋もれてしまいます。

**Tracy**（トレーシー）はこの問題のために作られたプロファイラです。ゲームの中に計測用のマクロを置くとどの処理がいつ始まりどれだけかかったかを、**フレームごとの時間軸**で見られます。重かったフレームを選んでその内訳をスレッドごとに眺められます。公式のマニュアルは平均を出す統計的なプロファイラでは、数秒に 1 回起きる不規則なカクつきの原因は突き止められないと説明しています。Tracy は毎フレームの実行を 1 つずつ調べられるようにして、この穴を埋めます。

このセクションは Tracy を自分のゲームに入れて使いこなすまでを 7 ページで説明します。このページでは Tracy の仕組みと考え方、ほかのプロファイラとの使い分けを見ます。

## 仕組み {#architecture}

Tracy は**クライアント**と**サーバー**に分かれています。名前の付け方が少し紛らわしいので、最初に整理します。

- **クライアント**は計測されるゲームのほうです。ゲームのプロセスの中に `TracyClient.cpp` というソースと計測のマクロが入ります。クライアントの仕事はイベントを集めて送ることだけです
- **サーバー**はデータを受け取って保存して表示する側です。GUI のビューアー（`tracy-profiler`）も画面のないキャプチャ用のコマンド（`tracy-capture`）もサーバーです

公式のマニュアルはクライアントが「薄い層」だから、こう名付けたと説明しています。それでも通信を始めるのはサーバーのほうです。ゲームは待ち受けていてビューアーが「Connect」で接続しにいきます。

<svg class="fig flow" viewBox="0 0 720 250" role="img" aria-label="ゲームのスレッドからクライアント、ネットワークを通ってサーバーへ。サーバーは表示とファイル保存を行う">
<defs><marker id="tcA" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">クライアント（ゲーム）とサーバー（ビューアー）</text>
<rect x="16" y="46" width="120" height="34" rx="8" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="76" y="63" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">メイン スレッド</text>
<rect x="16" y="94" width="120" height="34" rx="8" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="76" y="111" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">ワーカー</text>
<rect x="16" y="142" width="120" height="34" rx="8" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="76" y="159" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">音のスレッド</text>
<rect x="196" y="76" width="140" height="62" rx="10" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="266" y="98" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">Tracy クライアント</text>
<text x="266" y="120" text-anchor="middle" dominant-baseline="central" style="font-size:12px">イベントを溜めて送る</text>
<rect x="396" y="76" width="100" height="62" rx="31" fill="none" stroke="currentColor" stroke-width="2" stroke-dasharray="5 4"/>
<text x="446" y="98" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">ネットワーク</text>
<text x="446" y="120" text-anchor="middle" dominant-baseline="central" style="font-size:12px">TCP 8086</text>
<rect x="556" y="76" width="148" height="62" rx="10" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="630" y="98" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">Tracy サーバー</text>
<text x="630" y="120" text-anchor="middle" dominant-baseline="central" style="font-size:12px">受け取って分析する</text>
<rect x="540" y="176" width="80" height="34" rx="8" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="580" y="193" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">表示</text>
<rect x="636" y="176" width="68" height="34" rx="8" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="670" y="193" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">.tracy</text>
<line x1="136" y1="63" x2="196" y2="95" stroke="currentColor" stroke-width="2" marker-end="url(#tcA)"/>
<line x1="136" y1="111" x2="196" y2="107" stroke="currentColor" stroke-width="2" marker-end="url(#tcA)"/>
<line x1="136" y1="159" x2="196" y2="120" stroke="currentColor" stroke-width="2" marker-end="url(#tcA)"/>
<line x1="336" y1="107" x2="396" y2="107" stroke="currentColor" stroke-width="2" marker-end="url(#tcA)"/>
<line x1="496" y1="107" x2="556" y2="107" stroke="currentColor" stroke-width="2" marker-end="url(#tcA)"/>
<line x1="600" y1="138" x2="582" y2="176" stroke="currentColor" stroke-width="2" marker-end="url(#tcA)"/>
<line x1="650" y1="138" x2="666" y2="176" stroke="currentColor" stroke-width="2" marker-end="url(#tcA)"/>
<text x="360" y="236" text-anchor="middle" style="font-size:12px">ゲームの重い処理は、イベントを積むだけ。分析と描画は、別のプロセスが引き受ける。</text>
</svg>

この分け方の利点はゲームの負荷を小さくできることです。ゲームは「ここで区間が始まった」という小さなイベントをその時刻と一緒にメモリに積むだけです。集計も描画も別のプロセスが引き受けます。サーバーは同じ PC でも別の PC でも構いません。公式のマニュアルは手元の PC で動くビューアーから、ワイヤレス接続のスマートフォンのゲームを計測する例を挙げています。

### オーバーヘッドの考え方 {#overhead}

計測を入れるとゲームは少し遅くなります。Tracy はこの遅くなる分を区間 1 つあたり **2.25 ns**（ナノ秒）まで小さくしたと、マニュアルが述べています。この数字は etcpak という画像圧縮ツールを使った測定です。1 つの画像の圧縮で 16,777,216 個の区間を記録して、12 スレッドで動かしたときの実行時間の差（37.7 ms）を区間の数で割ったものです。式にすると次のとおりです。

$$
\text{1 区間のコスト} = \frac{\text{計測ありの時間} - \text{計測なしの時間}}{\text{区間の数}} = \frac{37.7\ \text{ms}}{16{,}777{,}216} \approx 2.25\ \text{ns}
$$

$2.25\ \text{ns}$ は、区間の開始と終了の 2 つのイベントを合わせた値です。たとえば 1 フレームに 1,000 個の区間を置いても、$1000 \times 2.25\ \text{ns} = 2.25\ \mu\text{s}$ で、フレーム予算 16.67 ms の 0.02% にもなりません。ここで大事なのはこれが**マニュアルの測定環境での値**だということです。CPU の種類やスレッドの数が違えば値は変わります。さらに Apple の OS では計測の負荷が他のプラットフォームより高いとマニュアルは書いています。自分の環境で計測をつけたとき・外したときの時間を比べる習慣を付けてください（[ゲームでの使い方](practice.md)で手順を見ます）。

こんなに小さくできる理由をマニュアルはアセンブリで示しています。区間の開始ではスレッドごとのキューの末尾に 32 バイトの項目を 1 つ書くだけです。その中身は種類・CPU のタイムスタンプカウンター（`rdtsc` 命令で読む時刻）・区間の静的な情報へのポインターです。システムコールもロックも文字列のコピーもありません。区間の名前やファイルの場所はコンパイル時に決まる静的な構造体に入っていて、ポインターだけを送ります。

ここから使う側が守るべき約束が出てきます。文字列のポインターをそのまま送るので、`ZoneScopedN` などに渡す名前はプログラムが終わるまで消えない文字列（文字列リテラル）でなければなりません（詳しくは[計測の入れ方](zones.md#strings)）。

### 時刻の精度 {#timer}

Tracy が使う時刻は x86 では `rdtsc` 命令で読む CPU のカウンター（Sandy Bridge 以降が必要）で、数ナノ秒の精度です。マニュアルによると OS が提供するタイマーの精度は約 300 ns から 1 µs です。精度が高い必要があるのは小さな関数の改善が、積み重なると効くからです。マニュアルは実際の例として関数が 535 ns から 430 ns に速くなった（差は 105 ns）とき、18,000 回呼ぶと 14 ms の節約になると書いています。60 FPS のゲームの 1 フレームの予算が 16.67 ms なので、これはフレーム 1 つ分に近い大きさです。

## どんなデータが取れるか {#features}

マニュアルは Tracy を「ハイブリッドのフレームとサンプリングのプロファイラ」と呼んでいます。**手で入れた計測**（区間）と**自動の標本抽出**（サンプリング）の 2 つを併用できます。

区間（ゾーン）の計測はこのセクションの中心で、[計測の入れ方](zones.md)で説明します。関数の入口に `ZoneScoped` と 1 行書くだけで、その関数が 1 つの区間として時間軸に並びます。

呼び出し履歴（コールスタック）のサンプリングは、計測を 1 行も書かなくても、一定の間隔で「いま何を実行しているか」を記録する機能です。マニュアルによると標準の頻度は Windows で 8 kHz、Linux と Android で 10 kHz です。Windows では管理者権限が必要です。手で入れた区間が届かない OS やドライバーの中も見られるので、どこに区間を入れるかを決める手がかりになります。このセクションでは仕組みの紹介にとどめます。

そのほかに次のようなデータも取れます。それぞれ専用のページで説明します。

- メモリの確保と解放、呼び出し履歴の収集（[メモリと呼び出し履歴](memory-callstack.md)）
- GPU の区間（DirectX 11 / 12 を含む主要な API）（[GPU の計測](gpu.md)）
- ロックの待ち時間、コンテキストスイッチ、ファイバー（[計測の入れ方](zones.md)）
- 画面のスクリーンショットをフレームに添付する機能（`FrameImage`）

## このセクションの読み方 {#pages}

| ページ | 主な話題 |
| --- | --- |
| [導入](install.md) | 入れ方、`TRACY_ENABLE`、ビューアーの入手、版を合わせる |
| [計測の入れ方](zones.md) | ゾーン・フレーム・プロット・メッセージ・ロック・ファイバー |
| [ゲームでの使い方](practice.md) | フレーム予算、粒度、オーバーヘッド、リリースで外す、CI での自動キャプチャ |
| [メモリと呼び出し履歴](memory-callstack.md) | メモリの確保・解放の記録、スタックの収集 |
| [GPU の計測](gpu.md) | GPU の区間を CPU と同じ時間軸に並べる |
| [ビューアーの使い方](viewer.md) | タイムライン、統計、ゾーンの検索、2 つの記録の比較 |

初めてなら「導入」→「計測の入れ方」→「ゲームでの使い方」の順に上から読みます。ここまでで自分のゲームの 1 フレームが、時間軸に見えるところまで届きます。そのあと気になったものからメモリ、GPU、ビューアーのページに進みます。ビューアーの画面の見方は先に[ビューアーの使い方](viewer.md)を開くのも手です。

すでに[Tracy の短い紹介](../../vs/tracy.md)を読んだ人は、このセクションがその内容を各ページで掘り下げたものだと考えてください。

## ほかのプロファイラとの違い {#compare}

プロファイラには向いている問いがそれぞれあります。「どれが一番よいか」ではなく、「いまの疑問にどれが答えやすいか」で選びます。

Visual Studio の診断ツールは、IDE から F5 で動かしながら見られて、導入がいりません。CPU 使用率のサンプリングで、関数ごとの合計の時間が分かります。弱いのはフレームという考え方がなく、「この 1 フレームだけ重い」を追いにくいことです。最初に全体で重い関数を探すときに向いています。

PIX と RenderDoc は GPU の側を詳しく調べる道具です。PIX は Microsoft の道具で、DirectX 12 の調査によく使われます。RenderDoc は 1 フレームを切り出して、描画命令とリソースの中身を 1 つずつ見ます。Tracy も GPU の区間は取れますが、それは「時間」の記録です。1 つのドローコールで何が描かれたかを調べたいなら RenderDoc や PIX のほうが向いています（[GPU デバッグの流れ](../../vs/gpu-debug.md)）。

Superluminal は、ゲーム開発でよく名前が挙がる CPU プロファイラです。**ここでは、Superluminal や PIX の機能の詳細は取り上げません。** 今回読んだのは Tracy の公式マニュアルだけで、ほかの製品の仕様は確認していないためです。ここで書いた使い分けは Tracy のマニュアルの記述と各製品の一般的な位置づけにもとづく目安です。

マニュアルは Tracy を選ぶ理由として、次の点を挙げています。

- オープンソース（BSD ライセンス）で無料
- CPU・GPU・ロック・メモリ・コンテキストスイッチを 1 つの道具で見られる
- 数百万のフレームや区間を扱える（他の道具は短い記録が前提のことが多いと、マニュアルは書いています）
- 手で計測を入れなくてもサンプリングで始めて、必要になってから区間を足せる
- Windows・Linux・macOS で動く

Tracy が苦手なこともマニュアルから読み取れます。仮想マシンやクラウドの上ではタイムスタンプの精度が落ちるなど結果が乱れるので、実機で測るのがよいとされています（[ゲームでの使い方](practice.md#env)）。また、コードに計測を足すという作業が必要です。コードを書き換えたくない場合はサンプリングだけを使うか他の道具を使うことになります。

## 前提と制限 {#limits}

マニュアルが挙げる使うときの制限のうちゲームで関係しそうなものを書きます。

- 区間の「場所」（ファイル名と行番号の組）は、65,534 個までです。そのうち半分がネイティブのコード用で、残りの半分は Lua のような動的な場所用です
- 再帰している区間は同じ場所が 255 回までです
- 記録できるのは 1.6 日（$2^{47}$ ns）までです
- 1 つの文字列は 64 KB までです
- リトルエンディアンの CPU が前提です

対応しているコンパイラは MSVC・GCC・Clang です。C++11 が使えればクライアントを組み込めます。

## 読んだ資料 {#sources}

- Tracy Profiler の公式マニュアル（`manual/tracy.tex`、GitHub の `master` ブランチ。最新のリリースは v0.15.0）。第 1 章（概要・オーバーヘッド）、第 2 章（導入とビルド）、第 3 章（計測のマクロ）、第 4 章（キャプチャ）を読んだ
- 読まなかった範囲: 第 5 章（ビューアーの画面の詳細）、Tracy Assist（AI アシスタント）、CSV の書き出し、他のプロファイラのデータの取り込み、Lua・Python・Fortran の連携
- 他のプロファイラ（Visual Studio、PIX、RenderDoc、Superluminal）の仕様は公式の資料を読んでいない

## 関連ページ

- [Tracy の短い紹介](../../vs/tracy.md)
- [フレーム予算](../../optimize/frame-budget.md)
- [導入](install.md)
- [計測の入れ方](zones.md)
- [ゲームでの使い方](practice.md)
