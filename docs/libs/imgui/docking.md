---
title: ドッキングとビューポート
tags:
  - 外部ライブラリ
  - GUI
---

# ImGui のドッキングとビューポート

エディタを作っているとパネルを好きな場所に並べ替えたくなります。階層を左に置きインスペクターを右に置きログを下に置く。Unity や Unreal のエディタがやっているあの動きです。ImGui の**ドッキング**はウィンドウのタイトルバーをドラッグして、ほかのウィンドウの縁や中にくっつける機能です。くっつけた結果は `imgui.ini` に保存されるので、次に起動したときも同じ並びで始まります。

もう 1 つ**マルチビューポート**という機能があります。こちらは ImGui のウィンドウをアプリのウィンドウの外へ引っ張り出して、OS から見て独立したウィンドウにします。パネルだけをサブモニターへ逃がす使い方ができます。

どちらも、正式版（`master`）ではなく `docking` ブランチの機能です。このページではブランチの入れ方から始めて、ドッキングの用語・操作・API・`ImGuiDockNodeFlags` の各フラグ・`imgui.ini` に書かれる中身・`DockBuilder` による初期レイアウトを順に解説します。後半はマルチビューポートで `ImGuiViewport`・`ImGuiPlatformIO` のコールバック・座標系の変化・設定項目を扱います。

!!! tip "ポイント"
    - ドッキングは <strong>`docking` ブランチ</strong>の機能。通常のリリースには含まれない。vcpkg なら `imgui[docking-experimental]`。
    - 有効化は `io.ConfigFlags |= ImGuiConfigFlags_DockingEnable`。ドッキングの操作の大半はこれだけで使える。
    - 画面全体をドッキング領域にするのは `DockSpaceOverViewport`。ドックスペースは中に入れるウィンドウより先に出す。
    - レイアウトは `imgui.ini` に自動で保存・復元される。初期レイアウトを決めるなら `DockBuilder`（`imgui_internal.h`）を使う。
    - マルチビューポートは `ImGuiConfigFlags_ViewportsEnable`。有効にすると ImGui の座標が OS のデスクトップ座標に変わる。
    - ゲームの画面はレンダー ターゲットに描いて、ウィンドウの中の画像として出す（[テクスチャ](textures.md)）。

!!! info "このページを読む前に"
    - [Dear ImGui](index.md)（このセクション全体の地図と読む順番）
    - [Dear ImGui の導入（Visual Studio）](install.md)（ImGui の入れ方）
    - [バックエンドと例](backends.md)（マルチビューポートはバックエンドの対応が要る）

!!! note "このページの資料"
    次の資料を読んで書きました。`imgui.h`・`imgui_internal.h`・`imgui.cpp`・`imgui_demo.cpp` はいずれも `docking` ブランチで、版の表記は `1.93.2 WIP` でした。GitHub の wiki にある「Docking」「Multi-Viewports」「Glossary」の 3 ページも読みました。ドッキングのコードは公式が「WIP（開発中）」と呼ぶ領域なので、版が上がると名前や引数が変わることがあります。このページのコードはコンパイルして確かめていません。

<svg class="fig imgui motion" data-fig="imgui-docking-layout" viewBox="0 0 780 420" role="img" aria-label="ドッキング レイアウトの例"><rect x="0" y="0" width="780" height="420" fill="#1b1b1f" rx="6"/><rect x="10.0" y="10.0" width="760.0" height="400.0" rx="4" fill="#0c0c10" stroke="#4b4b57" stroke-width="1" /><rect x="10.0" y="10.0" width="760.0" height="19.0" rx="0" fill="#232329" /><text x="20.0" y="24.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >File</text><text x="66.0" y="24.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Edit</text><text x="112.0" y="24.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >View</text><text x="158.0" y="24.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Help</text><rect x="14.0" y="31.0" width="180.0" height="361.0" rx="0" fill="#0f0f0f" stroke="#4b4b57" stroke-width="1" /><rect x="14.0" y="31.0" width="180.0" height="19.0" rx="0" fill="#294a7a" /><path d="M21,37 l5,0 l-2.5,7 z" fill="#ffffff"/><text x="34.0" y="45.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Hierarchy</text><path d="M24,64 l10,0 l-5,9 z" fill="#ffffff"/><text x="40.0" y="72.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Scene</text><rect x="16.0" y="81.0" width="176.0" height="19.0" rx="0" fill="#24435f" /><path d="M41,85 l0,10 l9,-5 z" fill="#ffffff"/><text x="56.0" y="95.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Player</text><path d="M41,108 l0,10 l9,-5 z" fill="#ffffff"/><text x="56.0" y="118.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Enemy</text><path d="M41,131 l0,10 l9,-5 z" fill="#ffffff"/><text x="56.0" y="141.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Light</text><rect x="198.0" y="31.0" width="380.0" height="250.0" rx="0" fill="#101018" stroke="#4b4b57" stroke-width="1" /><rect x="198.0" y="31.0" width="380.0" height="19.0" rx="0" fill="#294a7a" /><text x="218.0" y="45.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Scene View</text><path d="M205,58 l5,0 l-2.5,7 z" fill="#fff"/><line x1="198" y1="50" x2="198" y2="281" stroke="#222" /><line x1="236" y1="50" x2="236" y2="281" stroke="#222" /><line x1="274" y1="50" x2="274" y2="281" stroke="#222" /><line x1="312" y1="50" x2="312" y2="281" stroke="#222" /><line x1="350" y1="50" x2="350" y2="281" stroke="#222" /><line x1="388" y1="50" x2="388" y2="281" stroke="#222" /><line x1="426" y1="50" x2="426" y2="281" stroke="#222" /><line x1="464" y1="50" x2="464" y2="281" stroke="#222" /><line x1="502" y1="50" x2="502" y2="281" stroke="#222" /><line x1="540" y1="50" x2="540" y2="281" stroke="#222" /><line x1="198" y1="50" x2="578" y2="50" stroke="#222" /><line x1="198" y1="88" x2="578" y2="88" stroke="#222" /><line x1="198" y1="126" x2="578" y2="126" stroke="#222" /><line x1="198" y1="164" x2="578" y2="164" stroke="#222" /><line x1="198" y1="202" x2="578" y2="202" stroke="#222" /><line x1="198" y1="240" x2="578" y2="240" stroke="#222" /><line x1="198" y1="278" x2="578" y2="278" stroke="#222" /><rect x="330.0" y="121.0" width="70.0" height="70.0" rx="3" fill="#3a6ea5" /><circle cx="460" cy="151" r="26" fill="#a5543a"/><text x="206.0" y="71.0" style="fill:#a0e0a0;font-family:Consolas,'Courier New',monospace;font-size:13px;" >FPS 60</text><rect x="198.0" y="285.0" width="380.0" height="107.0" rx="0" fill="#0f0f0f" stroke="#4b4b57" stroke-width="1" /><rect x="198.0" y="285.0" width="380.0" height="19.0" rx="0" fill="#0a0a0a" /><path d="M205,291 l5,0 l-2.5,7 z" fill="#ffffff"/><text x="218.0" y="299.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Console</text><text x="206.0" y="326.0" style="fill:#9fe0a0;font-family:Consolas,'Courier New',monospace;font-size:13px;" >[info] Scene loaded</text><text x="206.0" y="349.0" style="fill:#e8c060;font-family:Consolas,'Courier New',monospace;font-size:13px;" >[warn] Texture missing: wall.png</text><text x="206.0" y="372.0" style="fill:#f07070;font-family:Consolas,'Courier New',monospace;font-size:13px;" >[error] Shader compile failed</text><rect x="582.0" y="31.0" width="184.0" height="361.0" rx="0" fill="#0f0f0f" stroke="#4b4b57" stroke-width="1" /><rect x="582.0" y="31.0" width="184.0" height="19.0" rx="0" fill="#0a0a0a" /><path d="M589,37 l5,0 l-2.5,7 z" fill="#ffffff"/><text x="602.0" y="45.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Inspector</text><text x="590.0" y="72.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Player</text><rect x="583.0" y="83.0" width="182.0" height="1.0" rx="0" fill="#5c5c6e" /><rect x="584.0" y="89.0" width="180.0" height="19.0" rx="0" fill="#24435f" /><path d="M592,95 l10,0 l-5,9 z" fill="#ffffff"/><text x="608.0" y="103.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Transform</text><rect x="590.0" y="112.0" width="104.0" height="19.0" rx="3" fill="#1d2f49" /><text x="626.0" y="126.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >0.00</text><text x="702.0" y="126.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >x</text><rect x="590.0" y="135.0" width="104.0" height="19.0" rx="3" fill="#1d2f49" /><text x="626.0" y="149.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >1.50</text><text x="702.0" y="149.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >y</text><rect x="584.0" y="158.0" width="180.0" height="19.0" rx="0" fill="#24435f" /><path d="M592,164 l10,0 l-5,9 z" fill="#ffffff"/><text x="608.0" y="172.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Rigidbody</text><rect x="590.0" y="181.0" width="17.0" height="17.0" rx="3" fill="#1d2f49" /><path d="M594,190 l4,4 l7,-8" fill="none" stroke="#4296fa" stroke-width="2.2"/><text x="611.0" y="195.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Gravity</text><rect x="198" y="31" width="380" height="250" fill="none" stroke="#4296fa" stroke-width="2" stroke-dasharray="6 4" opacity="0"><animate attributeName="opacity" dur="4s" repeatCount="indefinite" values="0;0;0.9;0;0"/></rect></svg>

ドッキングするとウィンドウが 1 つの画面にまとまります（Scene・Hierarchy・Inspector・Console）。点線の枠はウィンドウをドラッグしたときに出るドロップ先の目印のイメージです。

## ドッキングを有効にする

### docking ブランチを手に入れる

ドッキングは `docking` ブランチに入っています。公式の wiki によるとこのブランチはよく保守されていて、大きなチームでも長く使われています。使って問題ないというのが公式の見解です。2023 年 7 月からはリリースごとに docking 版のタグも打たれます（`v1.92.0` に対して `v1.92.0-docking`）。

入れ方は 2 通りあります。

- ソース: `git clone -b docking https://github.com/ocornut/imgui`。ファイルをプロジェクトに置く方法（[導入](install.md)）で使う
- vcpkg: `vcpkg install imgui[docking-experimental,dx12-binding,win32-binding]:x64-windows`。機能名は版で変わることがあるので、`vcpkg search imgui` で確かめる

!!! note "vcpkg の機能名"
    vcpkg の `imgui` ポートは、`docking-experimental`（ドッキングとマルチビューポート）、`dx11-binding`、`dx12-binding`、`win32-binding` などの機能（feature）を持ちます。

### なぜ master に入らないのか

「いつ master に入るのか」は、公式がいちばん多く受ける質問だと wiki に書かれています。答えは作者がいまのコードの出来に満足していないからです。公式は次の理由を挙げています。

- 最初の版は公開されなかった。いまのコードは書き直しの 2 回目で、3 回目を書き直したい
- DockBuilder の API は出来が良くないので、`imgui_internal.h` に置いたままにしている
- 簡単には直せない既知の問題が多く、コードが複雑すぎるか壊れやすい
- 一部の中心的な考え方を作り直す必要がある
- 書き直しに備えて `imgui_test_suite` に自動テストを足している

ただし、使う側が困る話ではないとも書かれています。ドッキングの操作の大半は利用者の側の操作で、API を呼ばなくても動きます。設定のフラグを立てて少数の関数を呼ぶだけで、機能の 9 割が使えます。変更されやすい API は `imgui_internal.h` に隔離されているので、書き直しが入っても影響を受ける人は少ないはずです。

### 有効化

```cpp
ImGuiIO& io = ImGui::GetIO();  // ImGui::CreateContext() のあとで取る
io.ConfigFlags |= ImGuiConfigFlags_NavEnableKeyboard;  // キーボード操作（ドッキングには必須でない。エディタでは便利）
io.ConfigFlags |= ImGuiConfigFlags_DockingEnable;      // ドッキングを有効にする（これを忘れると何も起きない）
```

`ConfigFlags` には `|=` でフラグを足します。`=` で代入するとすでに立てた別のフラグ（ゲームパッド操作など）を消してしまいます。`DockingEnable` を立てるとすべてのウィンドウのタイトルバーをドラッグして、ほかのウィンドウの縁やタブにドッキングできるようになります。立てないと `DockSpace` などの関数を呼んでも何も表示されません。

## ドッキングの用語

公式の Glossary に沿って、用語を整理します。この後の API の名前はほぼこの用語がそのまま使われています。

**ドックノード（Dock Node）** は、タブバーを持ち中に 0 個以上のウィンドウか子のドックノードを持つ単位です。ウィンドウを横に並べるとき ImGui は内部で、ドックノードの木を組んでいます。ノードの木のいちばん上（親を持たないもの）が**ルート ノード**で、いちばん下（子を持たないもの）が**リーフ ノード**です。

ドックノードには 2 種類あります。**フローティング ノード**はドッキング機能が自動で作るホスト ウィンドウに乗っていて、自由に動かせるものです。**ドックスペース**は利用者のコードが作ったウィンドウの中に置かれるノードで、位置と大きさも寿命もドッキング機能ではなく利用者が決めます。エディタの「画面全体を埋める領域」は、ドックスペースです。

**ホスト ウィンドウ**はタブバーや閉じるボタン、リサイズ用のセパレーターといった、ドッキングの飾りを描くウィンドウです。ドックスペースでは `DockSpace` を呼んだウィンドウがホストです。

**中央ノード（Central Node）** は、ドックスペースの中の特別なノードです。空でも消えずに残り隣のノードが取った残りの領域だけを使い `PassthruCentralNode` で透明にできます。「ウィンドウを全部閉じたあとにぽっかり空いている領域」として見ているのが、これです。公式は `DockSpace` を作ると必ず中央ノードも作られる点を中心になるビューポートを持たないツールには不便な仕様だと書いています。

**ドッキングする** には 2 つの形があります。**分割（Split）** は置き先を 2 つに割って、その片方に入れます。**結合（Merge）** は既にあるノードのタブバーにウィンドウを 1 枚足します。

## 利用者の操作

API を呼ばなくても使える操作は `imgui.h` のコメントと wiki にまとまっています。

- ウィンドウのタイトルバーかタブをドラッグすると、ドッキングやドッキング解除ができる。ドラッグ中に出る小さな四角の上で離すとその方向に分割か結合する
- Shift キーを押しながらドラッグすると、ドッキングを無効にしてただ動かせる（`io.ConfigDockingWithShift` が `true` のときは逆で、Shift を押したときだけドッキングする）
- ウィンドウの左上のメニュー ボタンからドラッグすると、ノード全体（中のウィンドウすべて）をまとめて外せる
- ウィンドウが 1 枚だけのノードは、タブバーを隠せる。隠したタブバーは隅の小さな三角で呼び戻せる

ドッキング先の候補はドラッグしている間、ImGui が自動で描きます。この色は `ImGuiCol_DockingPreview` で空のノードの背景色は `ImGuiCol_DockingEmptyBg` です。タブの色はフォーカスのあるなしで変わり `ImGuiCol_TabDimmed` と `ImGuiCol_TabDimmedSelected` が、フォーカスのないタブバーの色です（[スタイル](style.md)）。

## 設定項目（ConfigDocking*）

ドッキングの動きを変える項目が、`ImGuiIO` に 5 つあります。どれも `ImGuiConfigFlags_DockingEnable` を立てたときだけ効きます。

`ConfigDockingNoSplit`（既定 `false`）を `true` にすると、分割を禁止します。ウィンドウのドッキングはタブバーへの結合だけになります。「パネルを並べる」のではなく「タブにまとめる」だけで足りるツールの簡易モードです。

`ConfigDockingNoDockingOver`（既定 `false`）は逆で結合を禁止します。ドッキングは分割だけになり 1 つのタブバーに複数のウィンドウが入ることがなくなります。

`ConfigDockingWithShift`（既定 `false`）は前の節のとおり Shift の意味を逆にします。ドッキングが目的でない普通のウィンドウ移動の途中で、誤って別ウィンドウの上にドロップしてしまうのを避けたいときに使います。ドロップ先の判定が広くなるので、ドッキングの意図が明確なときだけ反応する、という性格になります。

`ConfigDockingAlwaysTabBar`（既定 `false`、ベータ）は浮いているウィンドウをすべて、ドックノードの中に入れます。ウィンドウ 1 枚でも必ずタブバーを持つことになります。ヘッダーのコメントに自動サイズ調整との間に問題があり全体の負荷も増えるという注記があります。個別のウィンドウには `ImGuiWindowClass::DockingAlwaysTabBar` で同じことができます。

`ConfigDockingTransparentPayload`（既定 `false`、ベータ）はウィンドウをドラッグしている間、ウィンドウかビューポートを透明にして、ドロップ先の四角だけを目立たせます。複数のビューポートの描画をそろえて同期できないときに有効です。`ConfigViewportsNoAutoMerge` と組み合わせるのがよいと書かれています。

## メインウィンドウ全体をドッキング領域にする

ここからは API です。もっとも使うのは `DockSpaceOverViewport` で 1 行でエディタの下地ができます。

```cpp
// NewFrame() のあと、ほかのウィンドウを作る前に呼ぶ
ImGuiID dockspace_id = ImGui::DockSpaceOverViewport(
    0,                       // dockspace_id: 0 で自動（ビューポートの ID から決まる）
    ImGui::GetMainViewport(),// viewport: nullptr でもメイン ビューポートが使われる
    ImGuiDockNodeFlags_None, // flags: ドックスペースの動きを変える（次の節）
    nullptr);                // window_class: 特別な用途だけ（あとの節）
```

宣言は次のとおりです。

```cpp
IMGUI_API ImGuiID DockSpaceOverViewport(ImGuiID dockspace_id = 0,
    const ImGuiViewport* viewport = NULL, ImGuiDockNodeFlags flags = 0,
    const ImGuiWindowClass* window_class = NULL);
```

この関数がやることは wiki の説明で 2 つです。1 つ目はビューポート全体を覆う見えないウィンドウを作ること。2 つ目はそのウィンドウの中に `DockSpace()` を出すこと。見えないウィンドウはメインメニューバーなどを除いた作業領域（`WorkPos` と `WorkSize`）に合わせて作られます。ほとんどのアプリはこれを 1 回呼ぶだけで足ります。

ソースを読むとこの見えないウィンドウは `WindowOverViewport_<ビューポート ID>` という名前で、タイトルバー・折りたたみ・リサイズ・移動・ドッキングがなく、角丸・枠・余白もすべて 0 です。`flags` に `PassthruCentralNode` があれば背景も描きません。`dockspace_id` が 0 のときはこのウィンドウの中で `GetID("DockSpace")` を計算した値が使われます。`KeepAliveOnly` を渡したときはウィンドウがマウス入力を受けないようになります。つまり、次の節で自作する手順の決まった形をまとめたものです。

戻り値は作ったドックスペースの ID です。`DockBuilder` で初期レイアウトを組むときにこの ID が要ります。

呼ぶ場所には制約があります。**ドックスペースはその中に入れるウィンドウより先に出さなければなりません。** `NewFrame()` の直後に呼びます。wiki にはこの制約から出る注意が 1 つあります。`NewFrame()` の中で作られる暗黙の「Debug」ウィンドウは、ドックスペースより先に作られるので、明示したドックスペースには入れられません。対処はドックスペースを出したあとに自分で `Begin("Debug##2")` を呼ぶことです。

もう 1 つ**ドックスペースは隠れている間も毎フレーム出し続けなければなりません。** 出さなかったフレームがあると、そのドックスペースに入っていたウィンドウは、ドッキングが外れてしまいます。タブの中にそれぞれドックスペースを持つ作りのとき見えていないタブの分は、`ImGuiDockNodeFlags_KeepAliveOnly` で出します。

### ImGuiDockNodeFlags

ドックスペースの動きを変えるフラグです。`DockSpace` と `DockSpaceOverViewport` の `flags` に渡します。このうち公開されているものは次の 7 つです。

`ImGuiDockNodeFlags_KeepAliveOnly` はドックスペースを表示せず生かしておくだけにします。タブで切り替える画面のいま見えていない側のドックスペースに使います。入っているウィンドウはドッキングが外れません。

`ImGuiDockNodeFlags_NoDockingOverCentralNode` は中央ノードの上にドッキングできなくします。中央ノードは常に空のままになるので、中央にゲームの画面を見せる構成で、そこにパネルが入り込まないようにできます。古い名前は `NoDockingInCentralNode` で 1.90 で改名されています。

`ImGuiDockNodeFlags_PassthruCentralNode` は中央ノードを素通しにします。ヘッダーのコメントでは 2 つの効果があります。ドックスペースが `ImGuiCol_WindowBg` の背景を中央ノード以外の全面に描くこと。そして中央ノードが空のとき入力を後ろへ通し、`DockingEmptyBg` の背景も描かないこと。`DockSpace` を自作するときはホストのウィンドウに `SetNextWindowBgAlpha(0.0f)` を呼ぶか `ImGuiWindowFlags_NoBackground` を付けます。`DockSpaceOverViewport` はこのフラグを内部で付けてくれます。ゲームの画面を背景にして周りにパネルを並べる構成にこれを使います。

`ImGuiDockNodeFlags_NoDockingSplit` はこのノードをほかのウィンドウが分割するのを禁止します。ノードの中には結合だけできます。古い名前は `NoSplit`（1.90 で改名）です。

`ImGuiDockNodeFlags_NoResize` はセパレーターをドラッグしたサイズ変更を禁止します。コードで固定のレイアウトを組むときに使います。このフラグは `imgui.ini` に保存されます。

`ImGuiDockNodeFlags_AutoHideTabBar` はノードにウィンドウが 1 つだけのときタブバーを自動で隠します。ウィンドウが 2 枚になると、タブバーが現れます。

`ImGuiDockNodeFlags_NoUndocking` はこのノードを外すこと（ドッキング解除）を禁止します。

!!! note "内部のフラグ"
    `imgui_internal.h` には公開されていないフラグもあります。`DockSpace`（ユーザーが作ったノード）、`CentralNode`、`NoTabBar`（タブバーを一切出さない）、`HiddenTabBar`、`NoWindowMenuButton`、`NoCloseButton`、`NoResizeX`、`NoResizeY`、`NoDockingSplitOther`、`NoDockingOverMe`、`NoDockingOverOther`、`NoDockingOverEmpty` などです。保存されるのは `NoResize` 系、`DockSpace`、`CentralNode`、`NoTabBar`、`HiddenTabBar`、`NoWindowMenuButton`、`NoCloseButton` です。

### 中央を透かしてゲームの画面を見せる

```cpp
ImGui::DockSpaceOverViewport(0, ImGui::GetMainViewport(),
                             ImGuiDockNodeFlags_PassthruCentralNode);
```

これで中央ノードは透明になりゲームの描画がその後ろに見えます。ただし、ImGui は透明な領域に何も描かないだけです。**ゲームを先に描いておかないと後ろには何も見えません。** 毎フレームの順番はゲームのシーンを描く、そのあとに ImGui を重ねるです。パネルを動かして中央ノードの大きさが変わるので、ゲームの側は中央ノードの矩形に合わせてビューポートを決める作りにすると、画面が潰れません。中央ノードの位置と大きさは `DockBuilderGetCentralNode`（`imgui_internal.h`）で調べられます。

シーンの絵をウィンドウの中に出したい場合は、レンダー ターゲットに描いて、ImGui のウィンドウに `Image` で出します（最後の節と[テクスチャ](textures.md)）。

## 自分でドックスペースを作る（DockSpace）

メニューバーやツールバーをドックスペースと同じウィンドウに入れたいときは、`DockSpace` を直接呼びます。`DockSpaceOverViewport` の中身にあたる処理です。

```cpp
IMGUI_API ImGuiID DockSpace(ImGuiID dockspace_id, const ImVec2& size = ImVec2(0, 0),
    ImGuiDockNodeFlags flags = 0, const ImGuiWindowClass* window_class = NULL);
```

`dockspace_id` はこのドックスペースの ID です。`ImGui::GetID("MyDockSpace")` のように文字列から作るのが普通です。`size` は大きさで `(0, 0)` ならホスト ウィンドウの残りを全部使います。`flags` と `window_class` は前の節と同じです。

次のコードは公式のデモ（`ShowExampleAppDockSpaceAdvanced`）を日本語のコメントで書き直したものです。全画面のドックスペースをメニューバーつきで作ります。

```cpp
ImGuiViewport* viewport = ImGui::GetMainViewport();
// ホストのウィンドウを、メニューバーなどを除いた作業領域いっぱいに置く
ImGui::SetNextWindowPos(viewport->WorkPos);
ImGui::SetNextWindowSize(viewport->WorkSize);
ImGui::SetNextWindowViewport(viewport->ID);  // マルチビューポートのとき、どのビューポートに出すか
```

`WorkPos` と `WorkSize` はビューポート全体から、メインメニューバーやタスクバーが占める分を除いた領域です。`Pos` と `Size` を使うとメニューバーの下にホストが潜り込みます。`SetNextWindowViewport` はマルチビューポートでホストを必ずメイン ビューポートに置くための指定です。

```cpp
ImGuiWindowFlags flags = ImGuiWindowFlags_MenuBar          // 自前のメニューバーを持つ
    | ImGuiWindowFlags_NoDocking                           // ホスト自身は、別のウィンドウに入らない
    | ImGuiWindowFlags_NoTitleBar | ImGuiWindowFlags_NoCollapse
    | ImGuiWindowFlags_NoResize | ImGuiWindowFlags_NoMove  // 固定の背景として扱う
    | ImGuiWindowFlags_NoBringToFrontOnFocus               // 選んでも前面に出さない（子ウィンドウを隠さないため）
    | ImGuiWindowFlags_NoNavFocus                          // キーボード ナビの対象から外す
    | ImGuiWindowFlags_NoBackground;                       // 背景を描かない（中央ノードを透かしたいとき）
```

`NoDocking` が肝心です。デモのコメントにはドッキング先が 2 つ重なると混乱するので、ホストは入れなくしていると書かれています。`NoBackground` は中央を透かしたいときだけ付けます。透かさないなら外します。

```cpp
// ホストの角丸・枠・余白を 0 にして、ドックスペースが縁まで広がるようにする
ImGui::PushStyleVar(ImGuiStyleVar_WindowRounding, 0.0f);
ImGui::PushStyleVar(ImGuiStyleVar_WindowBorderSize, 0.0f);
ImGui::PushStyleVar(ImGuiStyleVar_WindowPadding, ImVec2(0.0f, 0.0f));
ImGui::Begin("DockSpaceHost", nullptr, flags);  // 戻り値は見ない（次の段落）
ImGui::PopStyleVar(3);                          // Begin の直後に戻す。中のウィジェットに余白を残すため
```

`Begin` の戻り値を見ずに先へ進む点が、公式のデモの重要な注記です。ウィンドウが折りたたまれて `Begin` が `false` を返しても、`DockSpace` は呼び続けなければなりません。呼ばないとドックスペースが非アクティブになり中のウィンドウが全部ドッキングを外されます。

```cpp
ImGuiID dockspace_id = ImGui::GetID("MyDockSpace");   // 文字列から安定した ID を作る
ImGui::DockSpace(dockspace_id, ImVec2(0.0f, 0.0f),
                 ImGuiDockNodeFlags_PassthruCentralNode);

if (ImGui::BeginMenuBar()) {                          // ホストのメニューバー
  if (ImGui::BeginMenu("ファイル")) {
    ImGui::MenuItem("終了");
    ImGui::EndMenu();
  }
  ImGui::EndMenuBar();
}
ImGui::End();                                         // Begin が false でも必ず呼ぶ
```

`PassthruCentralNode` はデモのコードでも全画面モードのときだけ有効にしています。浮いたウィンドウの中に置くドックスペースでは、背景が透けても意味がないからです。

デモは `DockSpace` がウィンドウの「中」に置かれる、という点を理解してもらうためにわざとウィンドウに余白を残したり浮かせたりする選択肢を持っています。「画面の隅だけでなくウィンドウの内側にもドックスペースを置ける」のが `DockSpace` の特徴で、タブ切り替えの画面ごとに別のドックスペースを持たせる設計に向いています。

## ウィンドウの側の API

ドックスペースが「入れ物」だとすると、こちらは「入れられるウィンドウ」の側の API です。

`ImGuiWindowFlags_NoDocking` を `Begin` のフラグに付けると、そのウィンドウはどこにもドッキングできません。ツールバーやゲームの上に重ねる HUD のような動かしたくないウィンドウに付けます。

`SetNextWindowDockID(dock_id, cond)` は次の `Begin` で作るウィンドウを指定のドックノードに入れます。`cond` には `ImGuiCond_FirstUseEver` がよく使われます（初回だけ入れる。利用者が動かした後は尊重する）。公開されたプログラム的なドッキングの API は、実はこれだけです。ノードの ID は `DockBuilder` か `DockSpaceOverViewport` の戻り値から得ます。

`GetWindowDockID()` はいまのウィンドウが入っているドックノードの ID を返します。入っていなければ 0 です。`IsWindowDocked()` はいまのウィンドウがドッキングされているかを返します。ドッキング中だけタイトルバーの表示を変えるなどに使います。

```cpp
if (ImGui::Begin("インスペクター")) {
  if (ImGui::IsWindowDocked()) {
    // ドッキング中は、ウィンドウ全体を使えるので、余白を詰める
  }
}
ImGui::End();
```

### ImGuiWindowClass（クラスで絞る）

「このウィンドウは同じ種類のウィンドウとだけドッキングさせたい」場合に使います。`SetNextWindowClass(const ImGuiWindowClass*)` を `Begin` の前に呼びます。ヘッダーに `[ALPHA]` と書かれ内容は変わる可能性が高いと注記されています。メンバーは次のとおりです。

`ClassId` はクラスの番号です。0 は無指定（既定のクラス）で、**クラスが違うウィンドウ同士はドッキングできません。** ドックスペースにも `window_class` を渡せるので、「このドックスペースはクラス A のウィンドウ専用」と決められます。

`DockingAllowUnclassed`（既定 `true`）が `true` ならこのクラスのウィンドウは、クラス指定のないウィンドウとも結合できます。

`ParentViewportId` はプラットフォーム側への助言で、`-1` なら既定（`ConfigViewportsNoDefaultParent` の設定に従う）、`0` なら親を持たせない 0 以外ならその ID のビューポートを OS ウィンドウの親にするよう頼みます。

`ViewportFlagsOverrideSet` と `ViewportFlagsOverrideClear` はこのクラスのウィンドウがビューポートを持つときに `ImGuiViewportFlags` を立てる・降ろす指定です。特定のパネルだけ OS の飾り（タイトルバー）を付けるタスクバーのアイコンを付ける、といった上書きをするためのものです。

`DockingAlwaysTabBar` はこのクラスの単独ウィンドウが、必ず自分のドックノードに入る（常にタブバーを持つ）ようにします。全体の設定の `ConfigDockingAlwaysTabBar` をクラス単位にしたものです。

そのほかに `FocusRouteParentWindowId`（ショートカットの対象を親ウィンドウにつなぐ）、`TabItemFlagsOverrideSet`（実験的。タブを左端か右端に固定する）、`DockNodeFlagsOverrideSet`（実験的。ホストするノードにフラグを足す）、`PlatformIconData`（実験的）があります。

```cpp
// 例: 「ツール」クラスのウィンドウだけが、互いにドッキングできる
ImGuiWindowClass tool_class;
tool_class.ClassId = ImGui::GetID("ToolWindow");   // 0 以外なら何でもよい
tool_class.DockingAllowUnclassed = false;          // 無指定のウィンドウとは結合しない

ImGui::SetNextWindowClass(&tool_class);            // 次の Begin に適用される
ImGui::Begin("ツール A");
ImGui::End();
```

## レイアウトの保存と imgui.ini

ドッキングの状態はウィンドウの位置と大きさといっしょに `imgui.ini` に書かれます。何が書かれるのかを知っておくと「レイアウトが戻らない」ときの原因が追えます。

### ini の仕組み

ImGui は起動時の最初の `NewFrame` で `io.IniFilename`（既定は `"imgui.ini"`）を読み込み利用者が動かすなどして変更があった数秒後に、自動で書き戻します（`IniSavingRate`、既定 5 秒）。**既定のパスは作業ディレクトリからの相対です。** Visual Studio でデバッグ実行すると、作業ディレクトリがプロジェクトのフォルダーになるので、実行ファイルの隣には書かれません。

保存先を変えるには次のようにします。

```cpp
io.IniFilename = "layout/editor.ini";  // 別の場所。フォルダーは先に作っておく（ImGui は作らない）
io.IniFilename = nullptr;              // 自動の読み書きをやめる（自分で管理するとき）
```

自分で管理するときは読み書きの関数を使います。

- `LoadIniSettingsFromDisk(path)` はファイルから読み込む。`CreateContext()` のあと最初の `NewFrame()` の前に呼ぶ（`NewFrame()` は、自動で `io.IniFilename` から読み込むので、それを使うなら不要）
- `LoadIniSettingsFromMemory(data, size)` は文字列から読み込む。自分の保存データの中に入れて持ち歩くときに使う
- `SaveIniSettingsToDisk(path)` はファイルに書く。`io.IniFilename` があれば自動で呼ばれる
- `SaveIniSettingsToMemory(&size)` はゼロ終端の文字列を返す。`io.WantSaveIniSettings` が立ったときに呼んで自分で保存し、**保存し終えたら `io.WantSaveIniSettings` を自分で降ろす**（降ろさないと毎フレーム立ちっぱなしになる）

```cpp
// 自動保存を切って、独自のセーブ データの中に ini を持つ例
io.IniFilename = nullptr;
// ... 起動時: 保存済みの文字列 saved があれば読み込む
ImGui::LoadIniSettingsFromMemory(saved.c_str(), saved.size());

// ... 毎フレーム: ImGui が「保存してほしい」と言っているときだけ
if (io.WantSaveIniSettings) {
  size_t size = 0;
  const char* ini = ImGui::SaveIniSettingsToMemory(&size);  // 内部のバッファ。次の呼び出しまで有効
  saved.assign(ini, size);                                   // 自分の持ち物へコピーする
  io.WantSaveIniSettings = false;                            // 降ろさないと、毎フレーム保存要求が出る
}
```

複数のレイアウトを切り替える機能は `LoadIniSettingsFromDisk` に別のファイルを渡すだけで作れます。

```cpp
if (ImGui::MenuItem("レイアウトを保存")) ImGui::SaveIniSettingsToDisk("layouts/my_layout.ini");
if (ImGui::MenuItem("レイアウトを読み込み")) ImGui::LoadIniSettingsFromDisk("layouts/my_layout.ini");
```

### ini の中身（ドッキング）

ドッキングは `[Docking][Data]` という節に 1 ノード 1 行で書かれます。次の例はソースの書き出し処理（`DockSettingsHandler_WriteAll`）と読み込み処理（`DockSettingsHandler_ReadLine`）から、書式に合わせて作った例です。ID の値は説明用の架空のものです。

```ini
[Window][シーン]
Pos=0,19
Size=1280,701
Collapsed=0
DockId=0x00000003,0

[Docking][Data]
DockSpace   ID=0xAAAA0001 Window=0xBBBB0002 Pos=0,19 Size=1280,701 Split=X
  DockNode  ID=0x00000001 Parent=0xAAAA0001 SizeRef=250,701 Selected=0xCCCC0003
  DockNode  ID=0x00000003 Parent=0xAAAA0001 SizeRef=1030,701 CentralNode=1
```

`DockSpace` と `DockNode` の違いは先頭の語で分かります。ユーザーが作ったドックスペースには `DockSpace`、自動で作られたノードには `DockNode` が付き行頭の字下げは、木の深さに対応します。

各行の項目は次のとおりです。

- `ID`: ノードの ID（16 進）
- `Parent`: 親ノードの ID。ルートでは書かれない
- `Window`: ルートが乗るホスト ウィンドウの ID。ドックスペースのときに書かれる
- `Pos`, `Size`: ルート ノードだけに書かれる。位置と大きさ
- `SizeRef`: 親があるノードの基準にする大きさ。分割の割合はここから決まる
- `Split`: 子を並べる向き。`X` は左右に `Y` は上下に並べる
- `Selected`: タブバーで選ばれているタブの ID
- `NoResize=1`、`CentralNode=1`、`NoTabBar=1`、`HiddenTabBar=1`、`NoWindowMenuButton=1`、`NoCloseButton=1`: 保存される前の節の内部フラグ

ソースのコメントには読み込みの処理が、これらの項目を**固定の順番**で読むとあります。手で ini を書き換えるときは順番を変えてはいけません。

ウィンドウの側には `[Window][名前]` の節があり `DockId=0x…,順番` で、入っているノードの ID とタブの順番を書きます。`ClassId` があればクラスも書かれます。ビューポートを持つウィンドウには `ViewportId` と `ViewportPos` が付きこれでマルチビューポートの位置が戻ります。`ImGuiWindowFlags_NoSavedSettings` を付けたウィンドウは保存されません。

`io.ConfigDebugIniSettings` を `true` にすると各行の後ろにデバッグ用のコメントが付きます（ドッキングで特に便利で、保存は遅くなります）。

### 古いレイアウトが邪魔をするとき

ここまでの仕組みから開発中によく起きる 2 つの現象が説明できます。

1 つ目はウィンドウの名前（`Begin` の文字列）を変えたとき古い名前の設定が残り、新しい名前は未保存の状態で出てくる現象です。ウィンドウの設定は名前のハッシュ（ID）に結びついているからです。名前を変えずに表示だけ変えたいときは、`"表示名###固定の名前"` と書きます。`###` 以降だけが ID になります。

2 つ目は `DockBuilder` で初期レイアウトを組んだのに、反映されない現象です。`imgui.ini` に前回のノードが残っていると、ノードがもう存在するので組む処理が飛ばされます。`imgui.ini` を消して再起動すると確かめられます。

## 初期レイアウトをコードで作る（DockBuilder）

初回起動のときだけ「左に階層、右にインスペクター、下にログ、中央にシーン」という配置にしたい場合は、`DockBuilder` を使います。wiki にはこの API について、出来が良くなく未完成でドキュメントも少ないと作者自身の言葉で書かれています。`imgui_internal.h` の中にあり将来、公開 API になる前に作り直される予定です。

ヘッダーのコメントが示す約束事は 3 つです。ドックスペースのノードを作るときは `DockBuilderAddNode` に `ImGuiDockNodeFlags_DockSpace` を渡す。`DockBuilderSplitNode` でノードを分割する前に `DockBuilderSetNodeSize` を呼ぶ（呼ばないと分割後の大きさが当てにならない）。作り終えたら `DockBuilderFinish` を呼ぶ。

主な関数は次のとおりです。

- `DockBuilderGetNode(node_id)`: ノードを探す。なければ `nullptr`。「初回かどうか」の判定に使う
- `DockBuilderAddNode(node_id, flags)`: ノードを作る。`node_id` が 0 なら ID を自動で振る
- `DockBuilderRemoveNode(node_id)`: ノードと子を全部消し、中のウィンドウをドッキング解除する
- `DockBuilderRemoveNodeDockedWindows(node_id, clear_settings_refs)`: ノードの中のウィンドウだけをドッキング解除する
- `DockBuilderRemoveNodeChildNodes(node_id)`: 分割の木を全部消し、残ったウィンドウを `node_id` のノードに入れ直す
- `DockBuilderSetNodePos` と `DockBuilderSetNodeSize`: ノードの位置と大きさを決める
- `DockBuilderSplitNode(node_id, split_dir, ratio, out_id_at_dir, out_id_at_opposite_dir)`: ノードを 2 つに割る。`split_dir` の側のノードの大きさは `ratio`（0 から 1）。それぞれの ID は出力の引数と戻り値（`split_dir` の側）で得る
- `DockBuilderDockWindow(window_name, node_id)`: ウィンドウの名前を指定して、ノードに入れる。**ウィンドウはまだ作られていなくてよい**（名前だけで予約できる）
- `DockBuilderCopyDockSpace`, `DockBuilderCopyNode`, `DockBuilderCopyWindowSettings`: ノードの木やウィンドウの設定を複製する
- `DockBuilderFinish(node_id)`: 組み立てを終える

次のコードは wiki のコードをもとに日本語のコメントをつけたものです。

```cpp
#include "imgui_internal.h"  // DockBuilder は内部 API なので、このヘッダーが要る

ImGuiID dockspace_id = ImGui::GetID("MyDockSpace");
ImGuiViewport* viewport = ImGui::GetMainViewport();

// 1. ノードがまだ無いときだけ組む（ini が前回の配置を持っていれば、飛ばす）
if (ImGui::DockBuilderGetNode(dockspace_id) == nullptr) {
  ImGui::DockBuilderAddNode(dockspace_id, ImGuiDockNodeFlags_DockSpace);  // DockSpace フラグが要る
  ImGui::DockBuilderSetNodeSize(dockspace_id, viewport->Size);            // 分割より前に大きさを決める
```

`GetNode` の判定が「初回だけ」の仕組みです。`imgui.ini` に前回の配置が残っていれば、ノードは読み込み時に作られているので、`nullptr` にならず組む処理は走りません。利用者が動かした配置を尊重できます。`SetNodeSize` を分割の前に呼ぶ理由は前の節のとおりです。

```cpp
  ImGuiID main_id = dockspace_id;  // 分割するたびに、残りの領域の ID を持ち回る
  ImGuiID left_id   = ImGui::DockBuilderSplitNode(main_id, ImGuiDir_Left,  0.20f, nullptr, &main_id);
  ImGuiID right_id  = ImGui::DockBuilderSplitNode(main_id, ImGuiDir_Right, 0.25f, nullptr, &main_id);
  ImGuiID bottom_id = ImGui::DockBuilderSplitNode(main_id, ImGuiDir_Down,  0.25f, nullptr, &main_id);
```

`main_id` を引数の「反対側」の出力に渡して、上書きしていくのがコツです。左を 20 % で切り出すと `main_id` は残りの 80 % のノードに変わります。次の呼び出しはその残りから右を切り出します。比率はそのときの「残り」に対する割合です。結果の左・右・下の 3 つの ID は、戻り値から受け取っています。

```cpp
  ImGui::DockBuilderDockWindow("階層",       left_id);    // Begin("階層") が呼ばれたとき、ここに入る
  ImGui::DockBuilderDockWindow("インスペクター", right_id);
  ImGui::DockBuilderDockWindow("ログ",       bottom_id);
  ImGui::DockBuilderDockWindow("シーン",     main_id);    // 残った中央
  ImGui::DockBuilderFinish(dockspace_id);                 // 確定する。呼ばないと反映が不完全になることがある
}

// 2. 組み立てのあとで、ドックスペースを出す
ImGui::DockSpaceOverViewport(dockspace_id, viewport, ImGuiDockNodeFlags_PassthruCentralNode);
```

ウィンドウの名前（`"階層"` など）が、`Begin` に渡す文字列と一致していることが条件です。1 文字違うと別のウィンドウとして扱われ入りません。最後に、`DockSpaceOverViewport` に同じ `dockspace_id` を渡します。そうしないと組んだノードとは別のドックスペースが作られます。

「レイアウトをリセット」のメニューを作るときは、`DockBuilderRemoveNode(dockspace_id)` で消してから上の組み立てをやり直します。

wiki には `DockBuilder` の代わりに使える方法がもう 1 つ書かれています。手作業で好きな配置を作り `SaveIniSettingsToMemory` で書き出し、必要な部分だけを切り出して `LoadIniSettingsFromMemory` で読み込む方法です。コードに配置の組み立てを書くより見た目で作れるので、楽なことがあります。

## マルチビューポート

エディタを使っていると「パネルをサブモニターに出したい」と思います。通常の ImGui はアプリのウィンドウの中にしか描けません。ImGui が自分で OS のウィンドウを作ってよいことにする機能が、**マルチビューポート**です。ImGui のウィンドウをアプリのメイン ウィンドウの枠の外に出すとそのウィンドウのために、新しい OS ウィンドウと描画の資源（スワップチェーンなど）が、実行中に作られます。

### 仕組みの概要

wiki の説明では ImGui は `ImGuiPlatformIO` 構造体の中のフラグと関数のコールバックを使って、バックエンドと連携します。`backends/` にある公式のバックエンドはほとんどが対応済みです。ImGui のコアが「OS ウィンドウを作って」「サイズを変えて」と頼み、バックエンドが実際に作るという分担です。

使う側のコードはフラグを立てることと描画のあとに 2 つの関数を呼ぶことだけです。

```cpp
io.ConfigFlags |= ImGuiConfigFlags_ViewportsEnable;  // 初期化のとき
```

```cpp
// 毎フレーム、メインの描画（Render と、メインの RenderDrawData）のあとに呼ぶ
if (io.ConfigFlags & ImGuiConfigFlags_ViewportsEnable) {
  ImGui::UpdatePlatformWindows();       // 追加の OS ウィンドウの作成・移動・サイズ変更・破棄をする
  ImGui::RenderPlatformWindowsDefault();// 追加の OS ウィンドウに描いて、Present する
}
```

ヘッダーのコメントでは `UpdatePlatformWindows` と `RenderPlatformWindowsDefault` は、`EndFrame()` か `Render()` の後に呼ぶ関数です。`UpdatePlatformWindows` は 2 次ビューポートごとに作成・サイズ変更などのプラットフォーム関数を呼び、不要になったビューポートに破棄を呼びます。`RenderPlatformWindowsDefault(platform_render_arg, renderer_render_arg)` は最小化されていない 2 次ビューポートごとに描画とバッファの入れ替えを呼びます。引数の 2 つはバックエンドの描画関数にそのまま渡される任意のポインターです。

OpenGL では追加のウィンドウの描画で、現在のコンテキストが切り替わるので、呼んだあとに元に戻す必要があります。DirectX では不要です。DirectX 12 バックエンドの具体的な呼び方は、[DirectX 12 での初期化](dx12.md)にあります。

### 座標系が変わる

**マルチビューポートを有効にすると、ImGui の座標は OS のデスクトップ座標と同じになります。** `(0, 0)` がプライマリ モニターの左上になります。したがって `SetNextWindowPos(ImVec2(0, 0))` と書いたウィンドウはアプリのウィンドウではなく、モニターの左上に出ます。既存のコードで絶対座標を使っている所は、メイン ビューポートの位置（`GetMainViewport()->Pos`）を足すかウィンドウやモニターからの相対にする必要があります。

```cpp
// メイン ビューポートの左上から (20, 20) の位置に、ウィンドウを置く
const ImVec2 base = ImGui::GetMainViewport()->Pos;      // マルチビューポートのときは (0,0) ではない
ImGui::SetNextWindowPos(ImVec2(base.x + 20.0f, base.y + 20.0f), ImGuiCond_FirstUseEver);
```

マウス位置も絶対座標です。`io.MousePos` を自分で読む処理があれば、同じ点に注意します。

### 設定項目（ConfigViewports*）

`ConfigViewportsNoAutoMerge`（既定 `false`）が `false` のとき浮いている ImGui のウィンドウは、メイン ビューポートに重なっている間は、メイン ウィンドウの一部として描かれはみ出した時点で、独立した OS ウィンドウになります。`true` にすると浮いたウィンドウは常に自分の OS ウィンドウを持ちます。ドラッグ中の見た目の遅れを減らしたいとき `ConfigDockingTransparentPayload` と組み合わせます。ビューポートごとの設定は `ImGuiViewportFlags_NoAutoMerge` です（`ImGuiWindowClass` の上書きで指定する）。

`ConfigViewportsNoTaskBarIcon`（既定 `false`）は 2 次ビューポートにタスクバーのアイコンを付けない設定です。

`ConfigViewportsNoDecoration`（既定 `true`）は 2 次ビューポートの OS の飾り（タイトルバーと枠）を付けない設定です。ヘッダーには飾りを付けると OS 側で最小サイズの制約などの副作用が出ると注記があります。

`ConfigViewportsNoDefaultParent`（既定 `true`）は 2 次ビューポートの OS ウィンドウの親を既定でメイン ウィンドウにするかどうかです。親を持つ子ウィンドウは常に親の前面に出ます。`false` にするとすべてがメイン ウィンドウの子になります。個別のウィンドウでは `ImGuiWindowClass::ParentViewportId` で決められます。バックエンドが `ImGuiBackendFlags_HasParentViewport` を立てているときだけ有効です。

`ConfigViewportsPlatformFocusSetsImGuiFocus`（既定 `true`）は OS 側で別ウィンドウにフォーカスが移った（Alt+Tab、タイトルバーのクリック）とき ImGui のウィンドウのフォーカスも合わせる設定です。Linux の一部のウィンドウ マネージャーが、マウスを乗せただけでフォーカスを奪う動きをするので、その対策として切れるようになっています。

### 使う側のスタイル調整

OS ウィンドウに出る ImGui のウィンドウは、角丸や半透明が OS ウィンドウの縁と食い違って見えます。公式の `example_win32_directx12` はマルチビューポートが有効なとき次のように調整しています。

```cpp
ImGuiStyle& style = ImGui::GetStyle();
if (io.ConfigFlags & ImGuiConfigFlags_ViewportsEnable) {
  style.WindowRounding = 0.0f;               // OS ウィンドウの角は四角なので、角丸をなくす
  style.Colors[ImGuiCol_WindowBg].w = 1.0f;  // 背景を不透明にする（透けると OS ウィンドウの縁が汚れる）
}
```

### バックエンドが立てるフラグ

バックエンドは `io.BackendFlags` に対応状況を立てます。`ConfigFlags` の `ViewportsEnable` はこのうち `PlatformHasViewports` と `RendererHasViewports` の両方が立っていて、はじめて有効になります。

- `ImGuiBackendFlags_PlatformHasViewports`: プラットフォーム側（Win32 など）が、複数ウィンドウに対応している
- `ImGuiBackendFlags_RendererHasViewports`: 描画側（DirectX 12 など）が、複数のビューポートへの描画に対応している
- `ImGuiBackendFlags_HasMouseHoveredViewport`: マウスの下にあるビューポートを `io.AddMouseViewportEvent()` で伝えられる。可能なら `ImGuiViewportFlags_NoInputs` のビューポートを無視するのが望ましい（Win32 と GLFW 3.30 以降は可能で、SDL は不可）。伝えられないときは ImGui が、矩形と最後にフォーカスした時刻から推測する
- `ImGuiBackendFlags_HasParentViewport`: `ParentViewportId` に従って OS ウィンドウの親子関係を作れる

### ImGuiViewport

1 つの OS ウィンドウに対応するのが、`ImGuiViewport` です。マルチビューポートを使わなくても、メイン ビューポート（`GetMainViewport()`、決して `NULL` にならない）が 1 つだけ常にあります。メンバーは次のとおりです。

`ID` はビューポートの一意な識別子で `Flags` は、次の節の `ImGuiViewportFlags` です。`Pos` と `Size` はビューポート全体（メインエリア）の位置と大きさで、座標は OS のデスクトップ座標と同じです。`WorkPos` と `WorkSize` はそこからメインメニューバー・タスクバー・ステータスバーなどを除いた作業領域です。ウィンドウは基本的にホストのビューポートの作業領域に収まろうとします。

`FramebufferScale` は Retina のような高密度の画面の倍率で、Windows では常に `(1, 1)` です。`DpiScale` は DPI の倍率で `1.0` が 96 DPI（追加の拡大なし）です。`ParentViewportId` と `ParentViewport` は親子関係（上級者向け）です。

`DrawData` はこのビューポートの `ImDrawData` で、`Render()` のあと次の `NewFrame()` までの間だけ有効です。レンダラーはビューポートごとにこの `DrawData` を描きます。

残りはバックエンドが使う記憶領域です。`RendererUserData`（スワップチェーンやフレームバッファなど描画側が自由に使う）、`PlatformUserData`（OS 側の情報）、`PlatformHandle`（上位のウィンドウ ハンドル。Win32 では HWND）、`PlatformHandleRaw`（下位のハンドル。Win32 では常に HWND）、`PlatformIconData` です。ImGui のコアはこれらを使いません。

`PlatformWindowCreated` は OS ウィンドウが作られたかを示します（作られた最初のフレームの間は `false`）。`PlatformRequestMove`、`PlatformRequestResize`、`PlatformRequestClose` は OS 側からの要求の通知です。OS のウィンドウをユーザーが動かしたときその位置が、正になります。Alt+F4 などの閉じる操作もここから ImGui に伝わります。

ヘルパーとして `GetCenter()` と `GetWorkCenter()` がありウィンドウを中央に置くときに便利です。

```cpp
// ウィンドウを、いまのメイン ビューポートの中央に置く
const ImGuiViewport* vp = ImGui::GetMainViewport();
ImGui::SetNextWindowPos(vp->GetCenter(), ImGuiCond_Appearing, ImVec2(0.5f, 0.5f));  // pivot 0.5 で中心合わせ
```

ビューポートを探す関数が 3 つあります。`ImGui::GetWindowViewport()` は、現在のウィンドウが属しているビューポートを返します。マルチビューポートでは、ウィンドウがどのビューポートにあるかは、ユーザーの操作で変わります。ウィンドウの位置を画面の座標で扱うコードは、`GetMainViewport()` で済ませず、この関数を使います。`FindViewportByID(id)` は `ImGuiViewport::ID` から、`FindViewportByPlatformHandle(handle)` は OS のウィンドウのハンドル（Win32 なら `HWND`）から、ビューポートを探します。この 2 つは、ヘッダーのコメントによるとバックエンド向けの補助関数で、アプリが使う場面はまれです。`PlatformHandle` に、OS のハンドルが入っています。

DPI の設定は、1.92.0 で `ImGuiConfigFlags` のフラグ（`DpiEnableScaleFonts`・`DpiEnableScaleViewports`）から、`io.ConfigDpiScaleFonts` と `io.ConfigDpiScaleViewports` という `bool` に変わりました（どちらも既定 `false`、実験的）。`ConfigDpiScaleFonts` は、モニターの DPI が変わったときに `style.FontScaleDpi` を自動で書き換えて、フォントを拡大します。**余白や太さは拡大されません**。`ConfigDpiScaleViewports` は、ImGui とプラットフォームのウィンドウの両方を、DPI の変化に合わせて拡大します。

### ImGuiViewportFlags

ビューポートの性質を表すフラグです。バックエンドが OS ウィンドウを作るときに参照します。

- `IsPlatformWindow`: OS のウィンドウを表す
- `IsPlatformMonitor`: モニターを表す（まだ未使用）
- `OwnedByApp`: バックエンドでなく、アプリが作って管理している OS ウィンドウ
- `NoDecoration`: タイトルバーや枠を付けない。既定では 2 次ビューポートすべてに付く（`ConfigViewportsNoDecoration`）
- `NoTaskBarIcon`: タスクバーのアイコンを付けない。ポップアップやツールチップには既定で付く
- `NoFocusOnAppearing`: 作られたときにフォーカスを取らない
- `NoFocusOnClick`: クリックされてもフォーカスを取らない
- `NoInputs`: マウスを素通しにする。ウィンドウをドラッグ中に背後を覗くためのもの
- `NoRendererClear`: 描画前にフレームバッファをクリアしなくてよい（全面を塗るので）
- `NoAutoMerge`: ほかのホスト ウィンドウへの自動の結合を避ける。ビューポートを作る前に分かっている必要があるので、`ImGuiWindowClass` の上書きでのみ指定できる
- `TopMost`: 最前面に出す（ツールチップ用）
- `CanHostOtherWindows`: 複数の ImGui ウィンドウを載せられる（メイン ビューポートだけ）
- `IsMinimized`: 最小化されている。描画を省ける
- `IsFocused`: フォーカスがある

### ImGuiPlatformIO（カスタム バックエンドを書くとき）

公式のバックエンドを使うならこのコールバックを自分で触ることはありません。ここは自作のエンジンにマルチビューポートを載せるときの話です。ヘッダーには「これは簡単ではなく、ここに書かれていない細かい注意が多い。実験的な機能で要件は変わる可能性がある。可能なら既定のバックエンドを使う」とあります。

必要な手順はヘッダーのコメントによると、次のとおりです。`ViewportsEnable` を立てる。`ImGuiPlatformIO` の `Platform_*` と `Renderer_*` のコールバックを登録する。`io.BackendFlags` に `PlatformHasViewports` を立てる（コメントには同じ行が 2 度書かれているが、描画側の `RendererHasViewports` も要る）。`ImGuiPlatformIO` のモニター一覧（`Monitors`）を毎フレーム更新する。`MousePos` を絶対座標で毎フレーム更新する。アプリは描画後に `UpdatePlatformWindows()` と `RenderPlatformWindowsDefault()` を呼ぶ。

コールバックは呼ばれる時点で分かれています。`NewFrame()` の最初（OS の状態を読む）、`Begin()` と `EndFrame()` の途中、`UpdatePlatformWindows()`（OS のウィンドウを作って更新する）、`RenderPlatformWindowsDefault()`（描画する）、`DestroyPlatformWindows()`（終了時）です。基本は NewFrame で OS の状態を読み `UpdatePlatformWindows` で OS に書き込むという流れです。

プラットフォーム側（Win32、GLFW、SDL）の関数は次のとおりです。

- `Platform_CreateWindow(vp)`: ビューポート用の OS ウィンドウを作る
- `Platform_DestroyWindow(vp)`: 破棄する
- `Platform_ShowWindow(vp)`: 表示する。作った直後のウィンドウは位置・大きさ・題名を決めてから表示するため、最初は隠れている
- `Platform_SetWindowPos(vp, pos)` / `Platform_GetWindowPos(vp)`: 位置の設定と取得（クライアント領域の左上）
- `Platform_SetWindowSize(vp, size)` / `Platform_GetWindowSize(vp)`: クライアント領域の大きさ（OS の飾りは除く）
- `Platform_GetWindowFramebufferScale(vp)`: 密度。整数値でなければならない
- `Platform_SetWindowFocus(vp)` / `Platform_GetWindowFocus(vp)`: 最前面に出してフォーカスを与える・フォーカスの有無
- `Platform_GetWindowMinimized(vp)`: 最小化の状態
- `Platform_SetWindowTitle(vp, str)`: 題名（UTF-8）
- `Platform_SetWindowAlpha(vp, alpha)`: （省略可）全体の透明度
- `Platform_UpdateWindow(vp)`: （省略可）毎フレームの雑務
- `Platform_RenderWindow(vp, render_arg)` / `Platform_SwapBuffers(vp, render_arg)`: （省略可）プラットフォーム側の描画・Present。使われないことが多い
- `Platform_GetWindowDpiScale(vp)`、`Platform_OnChangedViewport(vp)`、`Platform_GetWindowWorkAreaInsets(vp)`: （省略可・ベータ）DPI と作業領域の余白
- `Platform_CreateVkSurface(...)`: （省略可）Vulkan のサーフェイス作成

描画側（DirectX、OpenGL、Vulkan）の関数は `Renderer_CreateWindow(vp)`（スワップチェーンとフレームバッファを作る。プラットフォームの作成の後に呼ばれる）、`Renderer_DestroyWindow(vp)`（破棄。プラットフォームの破棄の前に呼ばれる）、`Renderer_SetWindowSize(vp, size)`（スワップチェーンのリサイズ）、`Renderer_RenderWindow(vp, render_arg)`（クリアして `vp->DrawData` を描く）、`Renderer_SwapBuffers(vp, render_arg)`（Present）です。

`RenderPlatformWindowsDefault` は最小化されていない 2 次ビューポートごとに `Platform_RenderWindow`、`Renderer_RenderWindow`、`Platform_SwapBuffers`、`Renderer_SwapBuffers` の 4 つをこの順で呼ぶごく単純な関数です。複数のスワップチェーンを同時に flip したいなど特殊な事情があれば、この関数を使わずに自分で書いてかまいません。公式はこれらのポインターは「便利のため」であり必須の窓口ではない、としています。

モニターの一覧は `ImGuiPlatformIO::Monitors` に `ImGuiPlatformMonitor`（`MainPos`、`MainSize`、`WorkPos`、`WorkSize`、`DpiScale`、`PlatformHandle`）を入れます。毎フレーム更新してモニターや DPI の変化に追従します。ImGui は DPI の情報を得るためまたポップアップやツールチップが、モニターをまたがないようにこの一覧を使います。

### 制限と注意

wiki は Linux（X11）では、多くのウィンドウ マネージャーで壊れやすいことをはっきり書いています。Wayland はアプリがウィンドウの位置を読み書きできないので、動きません。Windows の DirectX では、問題が少ない部類です。DPI がモニターごとに違う環境の扱いは、FAQ の DPI の項目に別にまとまっています（[FAQ](faq.md)）。

## ゲームの画面をドッキングできるウィンドウにする

エディタ風にゲームの画面を 1 つのウィンドウとして出すには、シーンをレンダー ターゲットに描き `ImGui::Image` で表示します（[テクスチャ](textures.md#sceneview)）。

```cpp
ImGui::PushStyleVar(ImGuiStyleVar_WindowPadding, ImVec2(0, 0));  // 余白を消して、画像をウィンドウいっぱいに出す
if (ImGui::Begin("シーン")) {
  ImVec2 size = ImGui::GetContentRegionAvail();  // ウィンドウの内側の、使える大きさ（ピクセル）
  ResizeSceneIfNeeded(size);                      // 大きさが変わったら、レンダー ターゲットを作り直す
  ImGui::Image((ImTextureID)(intptr_t)scene_srv, size);  // DX12 では GPU ディスクリプター ハンドルを渡す
}
ImGui::End();
ImGui::PopStyleVar();                             // Begin の外で戻す（End のあとでよい）
```

ウィンドウの大きさに合わせて、レンダー ターゲットを作り直すのが、ポイントです。作り直さないと画像がウィンドウの大きさに引き伸ばされて、ぼやけたり縦横比が崩れたりします。ドッキングで大きさが頻繁に変わるときは、ドラッグ中に毎フレーム作り直すと重くなる場合は、大きさが止まってから作り直す手があります（資料にはない、実装上の工夫です）。

## よくあるミス

??? failure "ドッキングできない"
    **`docking` ブランチを使っていない**、または `ImGuiConfigFlags_DockingEnable` を立てていません。vcpkg なら `docking-experimental` の機能を入れ忘れていないか確かめます。

??? failure "ドックスペースが効かない・ウィンドウが入らない"
    ドックスペースの前にウィンドウを作っています。ドックスペースはその中に入れるウィンドウより先に出します。`NewFrame` の直後に `DockSpaceOverViewport` を呼びます。暗黙の「Debug」ウィンドウはこれに間に合わないので、`Begin("Debug##2")` を自分で作ります。

??? failure "タブを切り替えたら、ドッキングが外れた"
    見えていない側のドックスペースをそのフレームに出していません。出さなかったドックスペースの中のウィンドウは、ドッキングが外れます。隠れている間は `ImGuiDockNodeFlags_KeepAliveOnly` で出し続けます。

??? failure "`DockSpace` の `Begin` が `false` のとき呼ばずに戻っている"
    ウィンドウが折りたたまれていても、`DockSpace` は呼び続けます。`Begin` が `false` を返す場合でも処理を進め `End` も必ず呼びます。

??? failure "`DockBuilder` で組んだ配置が反映されない"
    `imgui.ini` に前回のノードが残っていて、`DockBuilderGetNode` が `nullptr` を返さないので組む処理が走っていません。`imgui.ini` を消して再起動します。それでも出ないときは `DockBuilderDockWindow` の名前が、`Begin` の文字列と 1 文字違っていないか確かめます。

??? failure "分割しても、大きさが思った割合にならない"
    `DockBuilderSplitNode` の前に `DockBuilderSetNodeSize` を呼んでいません。ヘッダーに先に大きさを決めないと分割後の大きさが当てにならない、とあります。

??? failure "マルチビューポートで、ウィンドウが真っ黒・描画が崩れる"
    `RenderPlatformWindowsDefault()` を呼んでいないまたは `UpdatePlatformWindows()` が先でない、のが典型です。`Render()` とメインの `RenderDrawData` のあとにこの 2 つを呼びます。

??? failure "マルチビューポートにしたら、ウィンドウがモニターの左上に飛んだ"
    座標がデスクトップの絶対座標に変わったためです。`SetNextWindowPos(ImVec2(x, y))` に `GetMainViewport()->Pos` を足します。

??? failure "シーンビューがぼやける・伸びる"
    ウィンドウの大きさに合わせて、レンダー ターゲットの大きさを変えていません。拡大縮小で伸びています。

## これだけ覚える

!!! abstract "まとめ"
    - [x] ドッキングは<strong>`docking` ブランチ</strong>（vcpkg は `docking-experimental`）。`ImGuiConfigFlags_DockingEnable` で有効にする
    - [x] `DockSpaceOverViewport` で画面全体をドッキング領域に。`PassthruCentralNode` で中央を透かす。ドックスペースは中のウィンドウより先に毎フレーム出す
    - [x] 自分でウィンドウを作るなら `DockSpace`。`Begin` が `false` でも呼び続ける
    - [x] レイアウトは `imgui.ini` に自動保存（`[Docking][Data]` と各ウィンドウの `DockId`）。初期レイアウトは `DockBuilder`（`imgui_internal.h`）
    - [x] マルチビューポートは `ViewportsEnable` ＋ 描画後に `UpdatePlatformWindows` と `RenderPlatformWindowsDefault`。座標は OS のデスクトップ座標になる
    - [x] シーン ビューは、レンダー ターゲット ＋ `ImGui::Image`

## 関連ページ

- [Dear ImGui](index.md)
- [DirectX 12 での初期化](dx12.md)（マルチビューポートのバックエンドの呼び方）
- [バックエンドと例](backends.md)
- [レイアウトとウィンドウ](layout.md)
- [テクスチャと画像](textures.md)
- [スタイルとテーマ](style.md)
- [ゲームでのデバッグ画面](debug-ui.md)（ドッキングのイベントを Debug Log で見る）
- [ImGuizmo](imguizmo.md)
