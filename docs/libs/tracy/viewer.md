---
title: Tracy ビューアーの見方
tags:
  - 外部ライブラリ
  - プロファイラ
---

# Tracy ビューアーの見方

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="ver ver-11">C++11〜</span>
`tracy-profiler`
</div>

計測のコードを入れてビューアーを開くと色とりどりの帯がずらっと並んだ画面が出ます。初めて見るとどこを見ればいいのか分かりません。マウスを動かすたびにツールチップが出ます。ボタンは十数個あります。そして、せっかく取ったデータの中から「たまに起きる 40 ms のフレーム」を探し出さなければなりません。

ビューアーは情報を<strong>広い所から狭い所へ</strong>たどるように作られています。まずフレーム時間のグラフで重いフレームを見つけます。次にタイムラインでそのフレームを拡大してどのスレッドのどのゾーンが長いかを見ます。そのゾーンの 1 つを選んで統計とヒストグラムで「いつもそうなのかそのときだけか」を確かめます。直したあとは前のトレースと重ねて効いたかどうかを確かめます。このページはその順番で画面の見方を説明します。

!!! tip "ポイント"
    - 画面は上からコントロール メニュー、フレーム時間グラフ、タイムラインの 3 段。見る順番はグラフで重いフレームを選びタイムラインで拡大し、ゾーンをクリックして詳しく見る
    - 平均ではなく <strong>分布</strong>を見る。Find zone のヒストグラムがそのための窓
    - 範囲を絞る（Ctrl を押しながらドラッグ）と統計やメモリなどの窓が、その範囲だけで計算し直される
    - 直す前と後は Compare で同じ軸に重ねる
    - 保存したトレースは `tracy-capture`（見ずに取る）、`tracy-update`（版の更新と圧縮）、`tracy-csvexport`（CSV）で扱える

このページの内容は公式マニュアルの「Analyzing captured data」と「Capturing the data」、「Exporting statistics to CSV」の各節に沿っています。画面の絵はスクリーンショットではなく筆者が描いた模式図です。実際の画面とは色や配置が違います。キー操作や項目の名前はマニュアルに書かれたものだけを使っています。

## 画面の全体像 {#overview}

<svg class="fig flow" viewBox="0 0 720 360" role="img" aria-label="ビューアーのメイン画面の模式図"><defs><marker id="tvA" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">メイン画面は、3 つの段でできている</text><rect x="14" y="36" width="692" height="44" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="360.0" y="51.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:400">① コントロール メニュー（Options / Messages / Find / Statistics / Flame / Memory / Compare / Info / Tools）</text><text x="360.0" y="65.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:400">    フレーム番号の ◀ ▶、表示範囲、全体の長さ、メモリ使用量</text><rect x="14" y="88" width="692" height="56" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="24" y="124" width="18" height="14" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="52" y="122" width="18" height="16" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="80" y="123" width="18" height="15" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="108" y="124" width="18" height="14" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="136" y="86" width="18" height="52" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="164" y="123" width="18" height="15" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="192" y="122" width="18" height="16" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="220" y="124" width="18" height="14" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="248" y="123" width="18" height="15" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="276" y="98" width="18" height="40" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="304" y="124" width="18" height="14" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="332" y="123" width="18" height="15" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="360" y="122" width="18" height="16" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="388" y="123" width="18" height="15" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="416" y="124" width="18" height="14" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="444" y="123" width="18" height="15" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="472" y="123" width="18" height="15" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="500" y="122" width="18" height="16" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="528" y="124" width="18" height="14" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="556" y="123" width="18" height="15" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="584" y="110" width="18" height="28" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="612" y="123" width="18" height="15" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="640" y="124" width="18" height="14" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="668" y="123" width="18" height="15" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><text x="360" y="160" text-anchor="middle" style="font-size:11px;font-weight:400">② フレーム時間グラフ（背の高い棒 = 重かったフレーム。赤は目標を超えた）</text><rect x="14" y="168" width="692" height="24" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="360.0" y="180.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:400">③ タイムライン：時間の目盛り</text><rect x="14" y="196" width="692" height="20" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><text x="360.0" y="206.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:400">フレームの帯  Frame 312  Frame 313  Frame 314</text><rect x="14" y="220" width="120" height="28" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="74.0" y="234.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Main thread</text><rect x="140" y="220" width="566" height="28" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="423.0" y="234.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Update</text><rect x="140" y="250" width="300" height="24" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="290.0" y="262.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Physics</text><rect x="450" y="250" width="250" height="24" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="575.0" y="262.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Render</text><rect x="14" y="282" width="120" height="24" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="74.0" y="294.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Job thread 1</text><rect x="200" y="282" width="180" height="24" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="290.0" y="294.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Skinning</text><rect x="14" y="310" width="120" height="24" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="74.0" y="322.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">GPU（D3D12）</text><rect x="460" y="310" width="200" height="24" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><text x="560.0" y="322.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Shadow</text><text x="14" y="352" text-anchor="start" style="font-size:11px;font-weight:400">左の見出しがスレッド・GPU・ロック・プロット。右が時間。上の帯と同じ時間の位置が、縦に揃う。</text></svg>

メイン画面は 3 つの段に分かれています（マニュアルの図「Main profiler window」）。

1. <strong>コントロール メニュー</strong>。上の段のボタン列です。各窓を開くボタンが並びます。
2. <strong>フレーム時間グラフ</strong>。フレームの数だけ棒が並びます。
3. <strong>タイムライン</strong>。時間の流れに沿ってゾーン、ロック、プロットが並びます。

### 接続と読み込み {#connect}

最初に出る画面（ウェルカム ダイアログ）では、実行中のゲームに接続するか保存したトレースを開きます。接続先のアドレスを入力して「Connect」を押すと接続します。別のポートを使うときは `127.0.0.1:1234` のようにポートまで書きます。同じネットワークにいるクライアントは、「発見されたクライアント」の一覧に出ます。ビューアーとクライアントの版が合わないと一覧に灰色で出て、接続できません。

コマンドラインからファイル名を渡してトレースを直接開くこともできます。`-a アドレス` で自動的に接続し `-p ポート` でポートを指定できます（マニュアルの「Automatic loading or connecting」）。

```powershell
# 保存したトレースを、ウェルカム画面を飛ばして開く
tracy-profiler.exe .\boss-fight.tracy

# 実行中のゲームに、自動で接続する（-a でアドレス、-p でポート）
tracy-profiler.exe -a 127.0.0.1 -p 8086
```

実行ファイルの名前はダウンロードした版で違うことがあります。ここでは、マニュアルの呼び方に合わせました。

### 接続中の操作 {#live}

計測中はコントロール メニューの先頭に「Pause」「Resume」「Stopped」のボタンが出ます。

「Pause」はビューアーの表示の自動更新を止めます。計測そのものは続いています。タイムラインを自分で動かすと（ズーム以外）、自動で止まります。「Resume」は最新のイベントを追う表示に戻ります。選択肢は「最新の 3 フレーム」か「今のズーム レベルのまま」です。「Stopped」はゲームが終了したことを示す表示です。

「Connection」ボタンは接続の情報を出します。通信速度のグラフ、圧縮率、転送したデータ量、問い合わせの待ち行列、ゲームの FPS とフレーム時間、サムネイル（フレーム画像を送っていれば）などです。ここで「Save trace」で保存し「Stop」で切断し「Discard」で捨てます。保存は文字通りに受け取ってください。計測中に保存するとまだ届いていないデータは、保存されません（マニュアルの脚注）。

### トレースの保存と読み込み {#save}

保存したトレースは書き換えられません。ただし、ビューアーで付けたメモなどトレースごとの設定は、別のファイル（サイドカー）に保存されます。注釈（アノテーション）や最後に見ていた表示位置です。サイドカーは設定フォルダー（Windows では `%APPDATA%/tracy`）の下の `sidecar/プログラム名/日付.json` に入ります。トレースと一緒に持ち歩きたいときは「Info」窓の「Public sidecar」を選びます。トレースの隣に同じ名前の `.json` ができます。

計測データは保存するまでメモリに置かれます。長く計測するとメモリを食い尽くします。マニュアルは「計装を控えめにして計測の時間も必要な分だけに限る」ことを勧めています。長くしたいなら大きなスワップを速いディスクに作る方法があります。設定の「Memory limit」を使うとメモリの使用量が、システムの全メモリの何 % を超えたら記録を止めるという上限も決められます。

## フレーム時間グラフ {#frame-graph}

フレーム時間グラフは現在選んでいるフレーム群（フレーム セット）のフレームごとの時間を、棒にしたものです。横が時間の進みで棒の高さがそのフレームにかかった時間です。

棒の色は目標 FPS で決まります。

- 青: 「目標 FPS の 2 倍」の時間以内（最良）
- 緑: 目標 FPS の時間以内（良い）
- 黄: 目標の半分の FPS の時間以内（悪い）
- 赤: どれにも収まらない

目標の FPS は Options の「Target FPS」で決めます。60 FPS が目標なら緑の線が 16.6 ms の高さになります。棒が赤く背が高い所が重かったフレームです。表示している範囲は紫の枠で囲まれます。

使い方は 3 つです。グラフの上をクリックまたはドラッグするとタイムラインがそのフレームに移ります。右ボタンでドラッグするとグラフが左右に動きます。マウス ホイールで拡大と縮小ができます。縮小して複数のフレームが 1 本の棒にまとまったときは、そのうちで最も長い時間が棒の高さになります。つまり、グラフを縮めても重かったフレームは隠れません。

棒にマウスを重ねるとフレームの番号と時間、フレーム画像（あれば）がツールチップに出ます。

### フレームの帯 {#frame-sets}

タイムラインの上の時間の目盛りのすぐ下にフレームの帯が出ます。「Frame 312 (6.99 ms)」のように名前と番号と時間が書かれます。小さくて文字が入らないフレームは時間だけになりもっと小さいと何も書かれません。たくさんのフレームがまとまるとギザギザの模様になります。ギザギザの模様は「ズームすればもっと見える」の印です。

`FrameMarkNamed` で 2 つ目のフレーム セットを作ると帯が増えます。選んでいる帯は明るくほかは暗くなります。物理の刻みや音声のコールバックのような別のリズムで動くものを別の帯で見られます。帯をクリックするとグラフがその帯に切り替わります。帯を中ボタンでクリックするとそのフレームの範囲にズームします。

## タイムライン {#timeline}

タイムラインはビューアーの中心です。取得したデータがすべてここに時間順で並びます。計測していない所は暗くなります。

### 移動とズーム {#navigation}

- ホイール: ズームの拡大と縮小。Ctrl で細かく Shift で速く
- 右ボタンのドラッグ: 上下左右に動かす
- 左ボタンのドラッグ: 範囲の長さを測る（選んだ範囲の時間が出る）
- 中ボタンのドラッグ: その範囲にズームする。Ctrl を押しながらだとズームアウト
- キーボード: `A` と `D` で左右、`W` と `S` でズーム
- マウスを置くと縦の線が出る。複数のスレッドで同じ時間の位置を揃えて見るのに使う

ズームの基本は「全体を見て重い所を見つけてそこへ寄る」です。1 フレームが 16.6 ms で 1 つのゾーンが 50 µs ならフレーム全体を画面に入れると、ゾーンは細すぎて見えません。見えないゾーンは数が書かれたギザギザの帯にまとまっています。寄っていくと解けて名前が出ます。

クリックでゾーンの詳細が開きます。中ボタンのクリックはそのゾーン（またはフレームやスレッドの名前）の範囲にズームします。Ctrl を押しながらゾーンをクリックするとそのゾーンの統計が Find zone に開きます。

### スレッドとゾーンの階層 {#threads}

左側の見出し（インデックス領域）にラベルが並びます。色で種類が分かります。

- 水色: GPU のコンテキスト
- ピンク: CPU のデータのグラフ
- 白: CPU のスレッド
- 緑: ファイバー（コルーチンなどの協調的なスレッド）
- 薄い赤: ロック
- 黄: プロット

ラベルの右クリックで「Hide」（見出しごと隠す）と「Pin」（縦にスクロールしても、画面の上に残す）が選べます。ラベルの下にある小さな丸でゾーンの深さを制限できます。丸の上で中ボタンを押すとその深さで切ってそれより深い子のゾーンを隠します。細かい子のゾーンが多すぎて見づらいときに使います。

スレッドの中のゾーンは入れ子になって積み上がります。親のゾーンの下に子のゾーンが 1 段ずつ下に並びます。マウスを重ねたゾーンと同じ場所のゾーンは、白い枠で光ります。スレッドの名前をクリックするとそのスレッドのゾーンが一時的に消えます。

親子の入れ子は「親の時間の内訳」を表します。親が 3 ms で子の合計が 2.5 ms なら残りの 0.5 ms は、親自身の仕事（またはゾーンを置いていない子の呼び出し）です。後で見る統計ではこの差を「Self only」で見られます。

### スレッドの中身を重ねて見る {#thread-detail}

1 つのスレッドの中にはゾーン以外にもいくつかの情報が重なります。

<svg class="fig flow" viewBox="0 0 720 330" role="img" aria-label="タイムラインの 1 つのスレッドを拡大したところ"><defs><marker id="tvB" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">スレッド 1 本の中に、重なって見える情報</text><text x="14" y="54" text-anchor="start" style="font-size:12px;font-weight:600">Main thread</text><rect x="110" y="62" width="590" height="28" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="405.0" y="76.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Update</text><rect x="110" y="92" width="330" height="26" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="275.0" y="105.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Physics</text><rect x="110" y="120" width="120" height="24" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="170.0" y="132.0" text-anchor="middle" dominant-baseline="central" style="font-size:10px;font-weight:600">Broadphase</text><rect x="450" y="92" width="250" height="26" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="575.0" y="105.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Render</text><text x="14" y="176" text-anchor="start" style="font-size:11px;font-weight:400">サンプル</text><circle cx="116" cy="172" r="3" fill="#4c8bf5"/><circle cx="140" cy="172" r="3" fill="#3caa64"/><circle cx="164" cy="172" r="3" fill="#3caa64"/><circle cx="188" cy="172" r="3" fill="#3caa64"/><circle cx="212" cy="172" r="3" fill="#3caa64"/><circle cx="236" cy="172" r="3" fill="#3caa64"/><circle cx="260" cy="172" r="3" fill="#4c8bf5"/><circle cx="284" cy="172" r="3" fill="#3caa64"/><circle cx="308" cy="172" r="3" fill="#3caa64"/><circle cx="332" cy="172" r="3" fill="#3caa64"/><circle cx="356" cy="172" r="3" fill="#3caa64"/><circle cx="380" cy="172" r="3" fill="#3caa64"/><circle cx="404" cy="172" r="3" fill="#4c8bf5"/><circle cx="428" cy="172" r="3" fill="#3caa64"/><circle cx="452" cy="172" r="3" fill="#3caa64"/><circle cx="476" cy="172" r="3" fill="#3caa64"/><circle cx="500" cy="172" r="3" fill="#3caa64"/><circle cx="524" cy="172" r="3" fill="#3caa64"/><circle cx="548" cy="172" r="3" fill="#4c8bf5"/><circle cx="572" cy="172" r="3" fill="#3caa64"/><circle cx="596" cy="172" r="3" fill="#3caa64"/><circle cx="620" cy="172" r="3" fill="#3caa64"/><circle cx="644" cy="172" r="3" fill="#3caa64"/><circle cx="668" cy="172" r="3" fill="#3caa64"/><circle cx="692" cy="172" r="3" fill="#4c8bf5"/><text x="14" y="204" text-anchor="start" style="font-size:11px;font-weight:400">コンテキスト</text><text x="14" y="218" text-anchor="start" style="font-size:11px;font-weight:400">スイッチ</text><rect x="110" y="196" width="190" height="18" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="300" y="196" width="70" height="18" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><text x="335.0" y="205.0" text-anchor="middle" dominant-baseline="central" style="font-size:10px;font-weight:400">待ち</text><rect x="370" y="196" width="200" height="18" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="570" y="196" width="40" height="18" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="610" y="196" width="90" height="18" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><text x="14" y="256" text-anchor="start" style="font-size:11px;font-weight:400">ロック</text><rect x="110" y="246" width="120" height="16" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><rect x="230" y="246" width="60" height="16" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><text x="260.0" y="254.0" text-anchor="middle" dominant-baseline="central" style="font-size:9px;font-weight:400">待たされている</text><rect x="290" y="246" width="100" height="16" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><text x="14" y="290" text-anchor="start" style="font-size:11px;font-weight:400">上から、手で置いたゾーン、サンプル、コンテキスト スイッチ（緑 = 実行中、赤 = OS に待たされている）、ロック。</text><text x="14" y="310" text-anchor="start" style="font-size:11px;font-weight:400">「Physics が遅い」の理由が、自分の処理か、待たされたのか（赤い帯がゾーンの下にあるか）を、一目で見分けられる。</text></svg>

- <strong>サンプルの点</strong>。スレッド名の下の点の列です。緑はアプリ、青は外部ライブラリ、赤はカーネルで取れたコールスタックです。重ねると短い要約が出てクリックするとコールスタックの窓が開きます。
- <strong>コンテキスト スイッチ</strong>。太い線です。緑は実行中、赤は OS に待たされていて青は別の CPU コアへの移動中、銅色は再開の直前です。「Physics ゾーンの中に赤い帯がある」ならその時間は、自分のコードではなく待ちです。
- <strong>ロック</strong>。緑は 1 つのスレッドだけが持っていて競合がない状態（既定では非表示）。黄は自分が持っていて他のスレッドも欲しがっている状態です。赤は自分が取りたいのに他に取られている状態です。

サンプルとコンテキスト スイッチは権限の条件があります（[メモリ・コールスタック・サンプリング](memory-callstack.md)）。

### CPU データ {#cpu-data}

コンテキスト スイッチを取っていると「CPU data」のラベルが出ます。上半分は CPU 負荷のグラフで緑がゲームのスレッド、灰色がその他のプログラムです。下半分は論理 CPU ごとの行でどのスレッドがどのコアで動いていたかを示します。

コアの行やスレッドの名前にマウスを重ねるとそのスレッドがコアを移った様子が、線でつながります。起こされた原因（ほかのスレッドがロックを手放したなど）も線で見えます。グラフにある灰色が目立つ時間があれば他のプログラムが CPU を奪っていた証拠です。

### プロットとメッセージ {#plots-messages}

`TracyPlot` で出した数値はゾーンの下に折れ線として並びます。見出しは黄色です。画面には表示範囲の最小値と最大値、縦軸の範囲、点の数が出ます。丸い小さい四角が実際の点で塗りつぶしは複数の点が重なっています。Options でプロットごとに表示を切り替えたり高さを変えたりできます。名前をスラッシュで区切ると（`GPU/Counters/Draws`）、一覧が木の形で出ます。

メモリを計測していると「Memory usage」のプロットが、自動で出ます。ほかにもシステム全体の「CPU usage」が出ます。

`TracyMessage` で出したメッセージはスレッドの境目に三角形の印として出ます。「Messages」窓は時間、スレッド、メッセージ、コールスタックの 4 列の一覧で一覧にマウスを重ねるとタイムラインで光りクリックすると、そこへ移動します。絞り込みはスレッド、文字列（カンマで複数、`-` で除外）、出どころ（ユーザーと Tracy の内部）、重大度（Trace、Debug、Info、Warning、Error、Fatal）でできます。計測中は一覧が最新まで自動でスクロールします。上へスクロールすると止まります。

## 範囲を絞る {#ranges}

統計や Find zone などの窓は、既定ではトレース全体で計算します。Ctrl を押しながらタイムラインでドラッグすると、範囲を選べます。離すと青い縞の模様がつきメニューが出ます。「Set time range for」で窓を選びます（Find zone、Statistics、Flame graph、Wait stacks、Memory、Frame statistics）。ゾーンやフレームを右クリックしてもその範囲が選べます。

窓ごとに「Limit range」のスイッチがあり範囲を使うかどうかが選べます。「Tools」の「Limits」で範囲の一覧が出て「Limit to view」（今の表示を範囲にする）や、別の窓からのコピーができます。範囲に完全に収まったゾーンだけが数えられます。はみ出したゾーンは数えられません。

ステージの読み込み中に起きる重いフレームを統計に混ぜたくないときは、読み込み後の範囲だけを選びます。逆に、読み込みだけを調べたいときはその範囲だけを選びます。

同じ操作で「Add annotation」が選べます。トレースにメモを残す機能で「このときウィンドウがフォーカスを失っていた」のような印を付けられます。注釈はトレース本体ではなくサイドカーに保存されます。

## 統計（Statistics） {#statistics}

タイムラインはある瞬間の細部には強いのですが全体の傾向は分かりません。「プログラム全体でいちばん時間を食っているのはどれか」には、Statistics 窓を使います。

### 計装モード {#statistics-instrumentation}

置いたゾーンごとに名前、場所、合計時間（Total time）、回数（Count）、1 回あたりの平均（MPTC）、現れたスレッドの数が出ます。名前または 4 つの値で並べ替えられます。

時間の数え方は「Timing」のメニューで選びます。

- <strong>With children</strong>: 子のゾーンを含む時間（包含時間）。親が子の時間も数えます。
- <strong>Self only</strong>: 子の時間を引いたそのゾーン自身の時間（自己時間）。
- <strong>Non-reentrant</strong>: 包含時間ですが、同じゾーンが再帰して現れたとき最初の 1 回だけを数えます。

どれを選ぶかで順位が変わります。親の `Update` は With children では、いつも上位に来ます。本当の原因を探すなら Self only で並べると、自分で時間を使っているゾーンが上に来ます。

「Filter zones」の入力欄で名前を絞り込めます。コンマで複数の語を指定できます。

### サンプリング モード {#statistics-sampling}

サンプルを取っているときは「Sampling」モードが出ます。ここはサンプルの数から作った統計です。時間はサンプル数にサンプルの平均間隔を掛けた見積もりで、正確ではありません。表に出るのは関数ではなく <strong>シンボル</strong>です。1 つのシンボルがインライン展開された複数の関数を含むことがあります。

関数名をクリックするとシンボルの窓（逆アセンブル）かそのシンボルに至るまでの経路を集めた窓（Sample entry stacks）が選べます。「Aggregate」「Top inline」「Inlines」「Hide unknown」「External」「Kernel」など、多くのスイッチがあります。外部ライブラリのシンボルは既定では隠れていて「External」で出ます。

画面の「GPU」モードは GPU のゾーンの統計です。一覧は CSV の形でクリップボードにコピーできます（名前、ファイル、行、合計 ns、回数の列）。

## Find zone: 1 つのゾーンを深く調べる {#findzone}

1 回のゾーンの時間は CPU のキャッシュ、ディスクのキャッシュ、スレッドの切り替えなどさまざまな事情で変わります。1 回だけ見て「このゾーンは 0.4 ms」と言っても、意味がありません。Find zone はそのゾーンの<strong>全部の実行</strong>を集めて、分布を見せる窓です。

使い方はまず検索欄にゾーンの名前を入れます（`Ctrl + F` で窓が開いて、入力欄に移ります）。候補が「matched source locations」に出ます。1 つ選ぶとヒストグラムが描かれタイムラインで該当するゾーンが光ります。

### ヒストグラム {#histogram}

<svg class="fig flow" viewBox="0 0 720 300" role="img" aria-label="Find zone のヒストグラムの模式図"><defs><marker id="tvC" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">同じゾーンの 1 回ごとの時間を、棒グラフにする</text><line x1="60" y1="220" x2="690" y2="220" stroke="currentColor" stroke-width="1" opacity="1"/><line x1="60" y1="50" x2="60" y2="220" stroke="currentColor" stroke-width="1" opacity="1"/><rect x="70" y="216.4" width="16" height="3.6" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="90" y="211.0" width="16" height="9.0" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="110" y="173.2" width="16" height="46.800000000000004" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="130" y="103.0" width="16" height="117.0" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="150" y="85.0" width="16" height="135.0" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="170" y="139.0" width="16" height="81.0" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="190" y="184.0" width="16" height="36.0" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="210" y="207.4" width="16" height="12.6" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="230" y="214.6" width="16" height="5.4" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="250" y="217.3" width="16" height="2.7" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="270" y="218.2" width="16" height="1.8" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="290" y="220.0" width="16" height="0.1" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="310" y="219.1" width="16" height="0.9" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="330" y="220.0" width="16" height="0.1" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="350" y="220.0" width="16" height="0.1" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="370" y="220.0" width="16" height="0.1" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="390" y="218.2" width="16" height="1.8" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="410" y="220.0" width="16" height="0.1" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="430" y="217.3" width="16" height="2.7" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="450" y="214.6" width="16" height="5.4" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="470" y="211.9" width="16" height="8.1" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="490" y="215.5" width="16" height="4.5" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="510" y="218.2" width="16" height="1.8" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="530" y="220.0" width="16" height="0.1" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="550" y="220.0" width="16" height="0.1" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="570" y="219.1" width="16" height="0.9" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="590" y="220.0" width="16" height="0.1" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="610" y="220.0" width="16" height="0.1" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="630" y="220.0" width="16" height="0.1" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><rect x="650" y="219.1" width="16" height="0.9" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><line x1="158" y1="50" x2="158" y2="220" stroke="#4c8bf5" stroke-width="2" stroke-dasharray="4 3" opacity="1"/><line x1="198" y1="50" x2="198" y2="220" stroke="#dc4646" stroke-width="2" stroke-dasharray="4 3" opacity="1"/><text x="158" y="44" text-anchor="end" style="font-size:11px;font-weight:600">中央値</text><text x="198" y="44" text-anchor="start" style="font-size:11px;font-weight:600">平均</text><text x="190" y="240" text-anchor="middle" style="font-size:11px;font-weight:400">0.3 ms</text><text x="560" y="240" text-anchor="middle" style="font-size:11px;font-weight:400">1.5 ms</text><text x="420" y="90" text-anchor="middle" style="font-size:11px;font-weight:400">← ふだんの山</text><text x="580" y="190" text-anchor="middle" style="font-size:11px;font-weight:400">もう 1 つの山</text><text x="14" y="270" text-anchor="start" style="font-size:12px;font-weight:400">平均だけでは、山が 2 つあることも、外れ値があることも分からない。形を見て、原因を探す。</text><text x="14" y="290" text-anchor="start" style="font-size:11px;font-weight:400">数値は図のための仮のもの。</text></svg>

ヒストグラムは横軸が時間（実行にかかった長さ）で縦軸が、その長さに入った回数です。図のように山が 2 つ見えることがあります。左の高い山が「ふだんの動き」で右の小さな山が「たまに起きる遅い動き」です。平均の線（赤）はその 2 つの間のどちらでもない場所を指します。平均だけを見ているとこの 2 つ目の山には、気づけません。

窓の上の 4 つのスイッチで見え方が変わります。

- <strong>Log values</strong>: 縦軸（回数）を対数にする。少ない回数の山も見える
- <strong>Log time</strong>: 横軸（時間）を対数にする。桁の違う時間を 1 枚に収められる
- <strong>Cumulate time</strong>: 縦軸を「回数」から「使った合計時間」に変える。回数では少ない外れ値が時間では大きいという場合に気づける
- <strong>Self time</strong>: 子の時間を引く
- <strong>Running time</strong>: OS に止められていた時間を引く（コンテキスト スイッチを取っているときだけ）。Self time とは同時に選べない

ヒストグラムを左ボタンでドラッグすると時間の範囲を選べます。範囲に入るゾーンだけが下の一覧に出ます。外れ値の山を選んでそれがどこで起きたのかを調べられます。マニュアルの脚注に「たいていはアプリの起動直後かまだ冷たいファイルへのアクセスで、できることは少ない」とあります。右ボタンのクリックで選択を解除します。

統計の値も出ます。平均（mean）、中央値（median）、最頻値（mode）、標準偏差（σ）、変動係数（σ と平均の関係）、P75、P90、P99、P99.9 です。ゲームでは P99 や P99.9 が「ごくたまに起きる遅いフレーム」の長さを表すので役立ちます。平均は赤、中央値は青の縦線でヒストグラムに出ます。

### グループ分け {#group}

「Found zones」は見つかったゾーンを次の基準で分けて並べます。

- Thread: どのスレッドで動いたか
- User text: ゾーンに付けたテキストで分ける
- Zone name: 呼び出しごとに付けた名前で分ける
- Call stacks: コールスタックで分ける
- Parent: 親のゾーンで分ける（階層で見る。コールスタックではない）
- No grouping: 分けない。時間順に並ぶ

グループの名前をクリックするとそのグループの時間がヒストグラムの上で光ります。「スレッド A のときだけ遅い」「このパラメーターのときだけ遅い」を見つけるのに、便利です。

### フレーム グラフとの連動 {#findzone-frames}

「Show zone time in frames」を選ぶとフレーム時間グラフが、変わります。棒が灰色になりその中の白い部分がそのゾーンに使った時間です。複数のスレッドが同じゾーンを実行するとゾーンの合計時間がフレームの時間を超えはみ出た分が赤で出ます。グラフを見るだけで「重いフレームでは、そのゾーンが重くなっているか」が分かります。

### 間違えやすい所 {#findzone-caveat}

- ヒストグラムの読み方にはハードウェアの癖が影響します。ターボ ブーストや省電力で CPU の周波数が動くと同じ処理でも山が複数に割れます（[メモリ・コールスタック・サンプリング](memory-callstack.md#environment)）。マニュアルは分岐のない処理で 2 つの山が出た例を挙げてこれはコードの経路ではなく、CPU の周波数の 2 つの状態だったと説明しています。
- 1 回が短いゾーンにはサンプルがほとんど当たりません。Find zone の「Samples」の欄は、短いゾーンでは空になりがちです。
- 範囲を使うと（Limit range）、範囲に完全に入ったゾーンだけが数えられます。

## Compare traces: 直す前と後を重ねる {#compare}

最適化の効果を確かめるのは案外、難しいことです。マイクロ ベンチマークはアプリ全体の環境を失います。ゲームで関数が速くなってもフレームの時間には、現れないこともあります。

Compare は別々に取った 2 つのトレースを重ねる窓です。手順は次の通りです。

1. 直す前に普段の動きを 1 つ計測して保存する（基準のトレース）。
2. 直したあとに同じ操作をしてもう 1 つ計測する。
3. 直したあとのトレースを開いて Compare 窓の「Open second trace」で、基準のトレースを読み込む。

<svg class="fig flow" viewBox="0 0 720 280" role="img" aria-label="Compare traces：直す前と直した後を重ねる"><defs><marker id="tvD" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">2 つのトレースを同じ軸に重ねる</text><line x1="60" y1="200" x2="690" y2="200" stroke="currentColor" stroke-width="1" opacity="1"/><line x1="60" y1="50" x2="60" y2="200" stroke="currentColor" stroke-width="1" opacity="1"/><rect x="80" y="200.0" width="20" height="0.1" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="102" y="200.0" width="20" height="0.1" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="130" y="194.6" width="20" height="5.4" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="152" y="185.6" width="20" height="14.4" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="180" y="182.0" width="20" height="18.0" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="202" y="110.0" width="20" height="90.0" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="230" y="137.0" width="20" height="63.0" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="252" y="65.0" width="20" height="135.0" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="280" y="83.0" width="20" height="117.0" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="302" y="146.0" width="20" height="54.0" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="330" y="119.0" width="20" height="81.0" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="352" y="187.4" width="20" height="12.6" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="380" y="164.0" width="20" height="36.0" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="402" y="196.4" width="20" height="3.6" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="430" y="185.6" width="20" height="14.4" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="452" y="199.1" width="20" height="0.9" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="480" y="194.6" width="20" height="5.4" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="502" y="200.0" width="20" height="0.1" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="530" y="197.3" width="20" height="2.7" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="552" y="200.0" width="20" height="0.1" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="580" y="200.0" width="20" height="0.1" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="602" y="200.0" width="20" height="0.1" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="630" y="200.0" width="20" height="0.1" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><rect x="652" y="200.0" width="20" height="0.1" rx="6" fill="rgba(220,70,70,0.25)" stroke="#dc4646" stroke-width="1.6"/><rect x="470" y="52" width="220" height="56" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="580.0" y="73.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:400">黄 = 現在のトレース</text><text x="580.0" y="87.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:400">赤 = 比べる相手のトレース</text><text x="14" y="236" text-anchor="start" style="font-size:12px;font-weight:400">山が左へ動いていれば、速くなった。山の幅が狭ければ、ばらつきが減った。</text><text x="14" y="258" text-anchor="start" style="font-size:11px;font-weight:400">回数が違うトレース同士は、Normalize values で、ゾーンの数をそろえて比べる。（色や記号は模式図。画面の表示とは違う。）</text></svg>

窓には 3 つのタブがあります。「Zones」は Find zone に似ていて、ゾーンの検索、候補の選択、ヒストグラムと続きます。「Frames」はフレーム セットの時間を比べます。「Source diff」はソース コードの差を表示します。

2 つのトレースは色と記号で区別されます。現在のトレースが黄色のレモン、比べる相手が赤の宝石です。統計の値は両方について出て差の絶対値と相対値も出ます。「less」と「more」の言葉は差が大きいほど緑か赤の色が濃くなり差が小さいと、灰色です。

注意が 2 つあります。1 つは候補が複数のとき（`Draw` で検索すると `DrawCircle` と `DrawRectangle` が出るなど）、無関係なゾーンを比べないよう「link selection」で、片方で選ぶともう片方も選ばれるようにすることです。オーバーロードされた関数ではずれることがあるので、そのときは手で選び直します。もう 1 つは 2 つのトレースでゾーンの回数が違うことです。完全に同じ操作はほぼ不可能です。そのときは「Normalize values」で、回数が同じであるかのように値を直して比べます。

2 つのトレースの区別には「Info」窓でトレースに説明（description）を付けておくと便利です。付けないとプログラム名と取得時間が出ます。

## ほかの窓 {#other-windows}

### Flame graph {#flame}

フレーム全体を 1 枚の図にしたものです。ゾーンを呼び出しの木にまとめて横幅が時間を表します。図のように 1 番上の行は `Init` と `Game loop` のような根のゾーンです。その下の行は子のゾーンです。`Game loop` が何百回呼んでも `Logic update` は集約された 1 つだけが出ます。同じ名前でも呼び出しの経路が違えば別の箱です（2 つの `Raycast`）。

並びはおおよその呼び出し順です。「Sort by time」を選ぶと時間の長いものが、左に来ます。計装モードとサンプリング モードがありサンプリングでは、システム ライブラリの細かな内部（スレッドの開始など）は、既定で隠れます。

### Memory {#memory-window}

メモリ ウィンドウは[メモリのページ](memory-callstack.md#memory-viewer)で説明しています。確保の一覧、生きている確保（リーク）、メモリ マップ、呼び出し経路の木があります。

### Zone information {#zoneinfo}

ゾーンをクリックすると開く窓です。同時に 1 つだけ開き開いている間、そのゾーンは緑の枠で光ります。内容は関数名、ファイルの位置、スレッド、時間、止められていた区間の一覧（コンテキスト スイッチ）、メモリのイベント、メッセージ、親のゾーンの一覧、子のゾーンの一覧、そして「時間の内訳」（孫まで含めて本当に仕事をしたゾーンの統計）です。

子のゾーンの一覧は「親の 3 ms のうち何に使ったか」を答えます。「Time distribution in child zones」は、孫以下も全部たどって実際に時間を使ったゾーンを出します。

コールスタックを付けていなくてもサンプリングが有効でそのゾーンの時間の中にサンプルが 1 つ以上あれば、Tracy はコールスタックを推測して出します。魔法の杖のアイコンが付きます。推測なので間違うこともあります。

### Trace information {#info}

「Info」窓にはプログラム名、取得日時、ビューアーの版、トレースの説明、統計（タイマーの分解能、ゾーンの数、メモリのイベントの数）、CPU のトポロジー、ソースの場所の置き換えクラッシュの情報が出ます。

ソースの場所の置き換えは役立つ機能です。別のマシンや別のフォルダーで取ったトレースのパスを正規表現で、手元のパスに直せます。たとえば、Windows の `C:\Users\user\Desktop\...` を手元の場所に直してソース表示を使えるようにします。

### Frame statistics {#frame-stats}

選んだフレーム セットの統計とヒストグラムです。Find zone と同じ値（平均、中央値、P99 など）がフレームについて出ます。「Limit to view」で画面に見えている範囲だけを対象にできます。フレーム時間のばらつきを数字で見たいときに使います。

### その他 {#other}

マニュアルにはほかにソース ビュー（ソースと逆アセンブルの表示）、デッドロック検出、ロックの情報、フレーム画像の再生、CPU データ、注釈の一覧、Tracy Assist（言語モデルによる補助）の窓がありますが、このページでは扱いません。

## 保存したトレースの道具 {#tools}

<svg class="fig flow" viewBox="0 0 720 250" role="img" aria-label="トレースの流れと、道具"><defs><marker id="tvE" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">計測から分析まで、どの道具を使うか</text><rect x="14" y="90" width="120" height="60" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><text x="74.0" y="112.5" text-anchor="middle" dominant-baseline="central" style="font-size:12px;font-weight:600">ゲーム</text><text x="74.0" y="127.5" text-anchor="middle" dominant-baseline="central" style="font-size:12px;font-weight:600">（クライアント）</text><rect x="220" y="40" width="150" height="50" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="295.0" y="58.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">tracy-profiler</text><text x="295.0" y="72.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">見ながら保存</text><rect x="220" y="150" width="150" height="50" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="295.0" y="168.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">tracy-capture</text><text x="295.0" y="182.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">見ずに保存</text><line x1="134" y1="112" x2="220" y2="70" stroke="currentColor" stroke-width="1.8" marker-end="url(#tvE)"/><line x1="134" y1="128" x2="220" y2="172" stroke="currentColor" stroke-width="1.8" marker-end="url(#tvE)"/><rect x="450" y="90" width="110" height="60" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="505.0" y="112.5" text-anchor="middle" dominant-baseline="central" style="font-size:12px;font-weight:600">.tracy</text><text x="505.0" y="127.5" text-anchor="middle" dominant-baseline="central" style="font-size:12px;font-weight:600">ファイル</text><line x1="370" y1="65" x2="450" y2="108" stroke="currentColor" stroke-width="1.8" marker-end="url(#tvE)"/><line x1="370" y1="175" x2="450" y2="132" stroke="currentColor" stroke-width="1.8" marker-end="url(#tvE)"/><rect x="600" y="20" width="106" height="44" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="653.0" y="35.5" text-anchor="middle" dominant-baseline="central" style="font-size:10px;font-weight:600">tracy-profiler</text><text x="653.0" y="48.5" text-anchor="middle" dominant-baseline="central" style="font-size:10px;font-weight:600">（開く）</text><rect x="600" y="80" width="106" height="44" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><text x="653.0" y="95.5" text-anchor="middle" dominant-baseline="central" style="font-size:10px;font-weight:600">tracy-update</text><text x="653.0" y="108.5" text-anchor="middle" dominant-baseline="central" style="font-size:10px;font-weight:600">（変換）</text><rect x="600" y="140" width="106" height="44" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><text x="653.0" y="155.5" text-anchor="middle" dominant-baseline="central" style="font-size:10px;font-weight:600">tracy-csvexport</text><text x="653.0" y="168.5" text-anchor="middle" dominant-baseline="central" style="font-size:10px;font-weight:600">（CSV）</text><line x1="560" y1="110" x2="600" y2="42" stroke="currentColor" stroke-width="1.8" marker-end="url(#tvE)"/><line x1="560" y1="120" x2="600" y2="102" stroke="currentColor" stroke-width="1.8" marker-end="url(#tvE)"/><line x1="560" y1="130" x2="600" y2="162" stroke="currentColor" stroke-width="1.8" marker-end="url(#tvE)"/><text x="14" y="232" text-anchor="start" style="font-size:11px;font-weight:400">実行ファイルの名前はビルドの結果による。ここでは、マニュアルの呼び方に合わせた。</text></svg>

### tracy-capture {#capture}

ビューアーを開かずにコマンドラインで取るだけの道具です。

```powershell
# 計測を保存する。-o は出力ファイル名（必須）。ゲームを起動してから、または起動の前に実行する
tracy-capture.exe -a 127.0.0.1 -o boss-fight.tracy

# 30 秒だけ取って、自動で切断する。-f で、既存のファイルを上書きする
tracy-capture.exe -a 127.0.0.1 -o boss-fight.tracy -s 30 -f
```

オプションは次の通りです。`-o` は出力のファイル名（必須）、`-a` はクライアントのアドレス（なければ `localhost`）、`-p` はポート、`-f` は上書き `-s` は自動で切断するまでの秒数、`-m` はメモリの上限です（システムの全メモリに対する割合で、100 % を超えられる）。クライアントがまだ動いていなければ動くまで待ちます。

実行中は通信速度、圧縮率、転送量、メモリ使用量、取った時間が表示されます。`Ctrl + C` で切断して保存します。ビューアーが重い環境や自動テストの中で取りたいときに便利です。ゲームを CI やテストの自動化で走らせてトレースを保存し後で見るという使い方ができます（筆者の例です）。

### tracy-csvexport {#csvexport}

保存したトレースからゾーンやフレームの統計を CSV で書き出します。引数は 1 つの `.tracy` ファイルで結果は標準出力に出ます。

```powershell
# 全ゾーンの統計を CSV にする（リダイレクトでファイルへ）
tracy-csvexport.exe boss-fight.tracy > zones.csv

# 名前に "Physics" を含むゾーンだけ。自己時間（子を引いた時間）で
tracy-csvexport.exe -f Physics -e boss-fight.tracy > physics-self.csv

# フレームの統計（1 フレーム セットにつき 1 行）
tracy-csvexport.exe -F boss-fight.tracy > frames.csv

# 1 回ごとの記録（時刻と長さ）を全部出す
tracy-csvexport.exe -u boss-fight.tracy > zones-each.csv
```

既定で出る列は `name`、`src_file`、`src_line`、`total_ns`、`total_perc`、`counts`、`mean_ns`、`min_ns`、`max_ns`、`std_ns` です。主なオプションは次の通りです。

- `-f 名前`: ゾーン名で絞る。`-c` で大文字と小文字を区別する
- `-e`: 自己時間を使う（ビューアーの Self time と同じ）
- `-u`: ゾーンを 1 つずつ出す。統計の列は消え時刻と長さの列になる
- `-g`: GPU のゾーンを出す
- `-m`: メッセージだけを出す
- `-p`: プロットのデータを出す（`-u` と一緒に使う）
- `-F`: フレームの統計を出す（1 フレーム セットにつき 1 行）。`-S` でセクションごとの統計も足す
- `-s 区切り`: 区切り文字を変える（既定は `,`）
- `-t [パーセンタイル]`: 切り詰め平均（既定は 90）

`-F` で出る列は `frame_set`、`continuous`、`frames`、`counts`、`total_ns`、`span_perc`、`min_ns`、`max_ns`、`mean_ns`、`median_ns`、`std_ns`、`cv_perc`、`p75_ns`、`p90_ns`、`p99_ns`、`p99_9_ns` です。毎日のビルドで P99 のフレーム時間を CSV に記録していくと「いつから遅くなったか」の履歴が取れます（筆者の使い方です）。

### tracy-update {#update}

Tracy の新しい版は毎回、トレース ファイルの内部形式を変えます。古い形式を読む仕組みは永遠には残りません。古いトレースは `update` で新しい形式に変換します。

```powershell
tracy-update.exe old.tracy new.tracy
```

実行すると版、元のサイズ、新しいサイズと圧縮率が出ます。トレース全体をメモリに読み込むので大きなトレースではメモリが要ります。

`update` にはほかに 3 つの役割があります。

- <strong>圧縮の方式</strong>: `-4`（LZ4）、`-h`（LZ4 HC）、`-e`（LZ4 extreme）、`-z レベル`（Zstandard）。マニュアルの例（ある 1 つのトレースを各方式で保存した結果）では、LZ4 が 162.48 MB で保存が 1.91 秒、zstd の 22 が 45.52 MB で 15 分 11 秒、zstd の 1 が 63.17 MB で 2.27 秒でした。保存して長く残すなら zstd が向き速く読み書きしたいなら LZ4 です。並列化は `-j 数` です
- <strong>データの削除</strong>: `-s フラグ`。`l`（ロック）、`m`（メッセージ）、`p`（プロット）、`M`（メモリ）、`i`（フレーム画像）、`c`（コンテキスト スイッチ）、`s`（サンプル）、`C`（シンボルのコード）、`S`（ソースのキャッシュ）を並べて指定します。たとえば `-s CSi` です。他人にトレースを渡すときソース コードを含めたくない場合に使います
- <strong>オフラインのシンボル解決</strong>: `-r`（[前のページ](memory-callstack.md#offline)）

この数字は Ryzen 9 3900X で測ったマニュアルの値で、手元の PC では変わります。

## 設定（色・表示） {#settings}

### Options {#options}

Options 窓はトレースごとの表示の設定です。タイムラインが込み合ったとき必要のない要素を消して、見やすくします。ビューアーが重くなったときも表示を減らすのが効果的です（マニュアルが勧めています）。

- <strong>Draw empty labels</strong>: 中身のないスレッドも出す（既定では隠れる）
- <strong>Draw frame targets</strong>: 目標を超えたフレームの時間を、赤い背景にする。<strong>Target FPS</strong> はこの判定とフレーム時間グラフの色の基準
- <strong>Draw context switches</strong>、<strong>Draw CPU data</strong>、<strong>Draw stack samples</strong>、<strong>Draw GPU zones</strong>、<strong>Draw CPU zones</strong>、<strong>Draw locks</strong>、<strong>Draw plots</strong>: 各要素の表示のオン、オフ
- <strong>Visible threads</strong>: 表示するスレッドの選択。ラベルをドラッグして順番を変えられる
- <strong>Visible frame sets</strong>: フレームの帯の表示

「Draw CPU zones」の下に色と名前の設定があります。

<strong>Zone colors</strong> はユーザーが色を決めていないゾーンの色分けの方式です。「Disabled」は一定の青です。「Thread dynamic」はスレッド（の番号）と深さで決まります。「Source location dynamic」は、関数名と深さで決まります。同じ関数のゾーンが同じ色になるのでゲームではこれが見分けやすいことが多いです。「Ignore custom」はコードで付けた色を無視します。「Inherit parent colors」は、コードで色を付けたゾーンの色を子へ（少し暗くして）伝えます。

<strong>Zone name shortening</strong> は、ゾーンの箱に入りきらない長い名前の短縮方式です。`bool ns::container<float>::add(const float&)` のような名前が「Minimal length」では `add()`、「Only normalize」では `ns::container<>::add()`、「As needed」では `container<>::add()` のように縮みます。C++ のテンプレートが多いと名前が長くなり帯の中で読めなくなります。「As needed」が読みやすいことが多いです。

Options の既定値を保存するには、窓の下の「Save current options as defaults」を押します。

### 全体設定（About） {#global}

ウィンドウ上部のレンチのボタンで About 窓が開き「Global settings」があります。主な項目は「Threaded rendering」（マルチスレッドで描画。メモリ アクセスの待ちが減る代わりに CPU を食う。同じ PC でゲームを動かして計測しているならゲームの邪魔になりうる）、「Reduce render rate when focus is lost」（フォーカスがないとき、20 FPS に落とす）、「Target FPS」と「Zone colors」と「Zone name shortening」の既定値、「Scroll multipliers」（スクロールの感度）、「Memory limit」（記録を止めるメモリ使用量の上限）、「Save UI scale」（画面の拡大率を保存）です。

画面の拡大は `Ctrl + +`、`Ctrl + -`、`Ctrl + 0`（100 %）でも変えられます。

設定のファイルは Windows では `%APPDATA%/tracy` にキャッシュは `%LOCALAPPDATA%/tracy` に置かれます。バックアップや別のマシンへの移動に使えます。キャッシュは消してかまいません。

## よくあるミス {#mistakes}

??? failure "平均の時間だけを見て遅いフレームの原因が分からない"
    平均はたまに起きる遅い実行を薄めてしまいます。Find zone でヒストグラムを見て山が複数ないか外れ値がないかを確認します。P99 と P99.9 の値が平均より桁で大きければたまに起きる遅さが原因です。

??? failure "統計に読み込み中の遅い処理が混ざっていて、順位が当てにならない"
    範囲を絞っていません。Ctrl + ドラッグで調べたい区間だけを選び Statistics の「Limit range」を有効にします。

??? failure "Self only にせず親のゾーンばかり上位に出る"
    With children は、子の時間も含みます。`Update` や `Render` のような大きな親が常に上位に来ます。Self only に切り替えて自分で時間を使っているゾーンを探します。

??? failure "2 つのトレースを比べたら、回数の違いで結果がおかしい"
    同じ操作を完全に同じ回数で行うのは、難しいことです。Compare の「Normalize values」を使います。ゾーンの選び間違いにも注意して「link selection」の対応を目で確かめます。

??? failure "長く計測したらビューアーがメモリを食い尽くした"
    トレースは保存するまでメモリに置かれます。計測を短く区切るか `tracy-capture` に `-m` で上限を付けるかオンデマンド モードで、必要な場面だけを取ります。

??? failure "古いトレースを新しいビューアーで開けない"
    トレースの形式は版ごとに変わります。古い版のビューアーを使うか `tracy-update` で新しい形式に変換します。新しい版に上げる前に古いトレースを `update` で変換しておく習慣を付けます。

??? failure "ビューアーを開いたままゲームを計測したら、ゲームが重くなった"
    ビューアーの「Threaded rendering」は、CPU を多く使います。同じ PC でゲームを動かすときは切るかビューアーを別の PC で動かします。

## これだけ覚える {#summary}

!!! abstract "まとめ"
    - [x] 見る順番はフレーム時間グラフ → タイムライン → ゾーンの詳細 → 統計
    - [x] Ctrl + ドラッグで範囲を選ぶと統計や Find zone が、その範囲で計算される
    - [x] 平均ではなく分布。Find zone のヒストグラムと P99 を見る
    - [x] 統計は With children と Self only を使い分ける
    - [x] 直す前と後は Compare で重ねる。回数が違うなら Normalize values
    - [x] `tracy-capture` で取り `tracy-csvexport` で CSV にして、`tracy-update` で更新する
    - [x] 表示が重いときは、Options で要素を減らす

## 参考資料 {#references}

- Bartosz Taudul, "Tracy Profiler: The user manual"（[wolfpld/tracy の manual/tracy.tex](https://github.com/wolfpld/tracy/blob/master/manual/tracy.tex)）。master ブランチを 2026-12-11 に取得して読んだ。版番号は文書の中に書かれていない。最新のリリースは v0.15.0 だった。読んだ節は「Interactive profiling」「Connection information pop-up」「Automatic loading or connecting」「Memory usage」「Trace versioning」（圧縮、データの削除）、「Command line」、「Analyzing captured data」の Time display、Main profiler window、Time ranges、Options menu、Messages window、Statistics window、Find zone window、Compare traces window、Flame graph、Memory window、Trace information window、Frame statistics window、Zone information window、Call stack window、Stacks windows、Time range limits、「Exporting statistics to CSV」、「Configuration files」。About 窓の項目は「Source view window」の節の直前にある記述を読んだ
- 読めなかった範囲、書かなかった範囲: ソース ビューと逆アセンブル、Tracy Assist、フレーム画像の再生、デッドロック検出、ロックの情報窓、CPU データ窓、注釈の一覧、`tracy-capture-daemon`、`tracy-merge`、`tracy-monitor`、外部データの取り込み。図は模式図で実際の画面とは違う

## 関連ページ

- [Tracy の導入](install.md)
- [Tracy のゾーン](zones.md)
- [Tracy を使いこなす](practice.md)
- [Tracy メモリ・コールスタック・サンプリング](memory-callstack.md)
- [Tracy GPU 計測](gpu.md)
- [Tracy（紹介）](../../vs/tracy.md)
- [フレーム予算](../../optimize/frame-budget.md)
- [計測（プロファイリング）](../../optimize/measure.md)
