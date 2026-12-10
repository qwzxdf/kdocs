---
title: ImGui のデバッグ ツール
tags:
  - 外部ライブラリ
  - GUI
---

# ImGui 自身のデバッグ ツール（Metrics・Debug Log・ID Stack Tool）

ImGui で画面を作っていると、ボタンを押しても反応しないウィンドウが勝手にドッキングを外れる、ポップアップがすぐ閉じるといった困りごとに出会います。原因は ImGui の内部の状態にあることが多く、自分のコードを眺めても見つかりません。ImGui はその内部を覗くためのツールをライブラリ自身に持っています。自分のコードを 1 行も書かなくても、デモ ウィンドウのメニューから開けます。

[ゲームでのデバッグ画面](debug-ui.md)はゲームの値を調整する画面を作る話でした。このページは逆に ImGui の画面そのもののバグを調べるための道具を扱います。Metrics/Debugger ウィンドウ、Debug Log、ID Stack Tool、Item Picker、ID の衝突の検出、エラーからの復帰、デバッグ用の設定項目、文字コードの確認の順に解説します。

!!! tip "ポイント"
    - 入口は `ShowDemoWindow()` の `Tools` メニュー。自分のコードからは `ShowMetricsWindow()` などを呼べる。
    - 「押しても反応しない」「ID が重なっている」は ID Stack Tool と ID の衝突の検出で見つかる。
    - 「ウィンドウが勝手に閉じる・ドッキングが外れる・フォーカスが奪われる」は Debug Log で、出来事を時系列で見る。
    - 「この UI はどのコードが出している」は Item Picker で、デバッガーを呼び出し位置に止める。
    - 開発の席ではアサートかエラー ツールチップを必ず有効にしておく。

!!! info "このページを読む前に"
    - [Dear ImGui](index.md)（このセクション全体の地図と読む順番）
    - [基本](basics.md)（`NewFrame` から `Render` までの流れと ID の考え方）
    - [ゲームでのデバッグ画面](debug-ui.md)（ゲーム側の調整画面）

!!! note "このページの資料"
    GitHub の wiki「Debug Tools」「Error Handling」、`docs/FAQ.md` の ID Stack の節、`imgui.h`・`imgui.cpp` の `ShowMetricsWindow` と `ShowDebugLogWindow` と `ShowIDStackToolWindow` の実装（いずれも `docking` ブランチ、版の表記 `1.93.2 WIP`）を読みました。Metrics ウィンドウの各項目は、`ShowMetricsWindow` の実装（`imgui.cpp` の 22856 行付近から 23500 行付近まで）を上から全部読んで書いています。画面は実際には見ていません。コードはコンパイルして確かめていません。

## 開き方

もっとも簡単な入口はデモ ウィンドウです。`ShowDemoWindow()` を呼んでいればその `Tools` メニューに Metrics/Debugger、Debug Log、ID Stack Tool、Item Picker、Style Editor、About などが並びます。

自分のコードから直接開くなら関数を呼びます。どれも `bool* p_open` を取り閉じるボタンの状態をアプリ側の変数に持たせられます。

```cpp
static bool show_metrics = false;   // 各ツールの表示状態。閉じるボタンで false に戻る
static bool show_log     = false;
static bool show_idstack = false;

if (ImGui::BeginMainMenuBar()) {
  if (ImGui::BeginMenu("デバッグ")) {
    ImGui::MenuItem("Metrics / Debugger", nullptr, &show_metrics);  // ImGui の内部状態
    ImGui::MenuItem("Debug Log", nullptr, &show_log);               // 出来事のログ
    ImGui::MenuItem("ID Stack Tool", nullptr, &show_idstack);       // ID の組み立ての表示
    if (ImGui::MenuItem("Item Picker")) ImGui::DebugStartItemPicker();  // クリックで UI の出所を探す
    ImGui::EndMenu();
  }
  ImGui::EndMainMenuBar();
}
if (show_metrics) ImGui::ShowMetricsWindow(&show_metrics);        // 毎フレーム呼ぶ（NewFrame と Render の間）
if (show_log)     ImGui::ShowDebugLogWindow(&show_log);
if (show_idstack) ImGui::ShowIDStackToolWindow(&show_idstack);
```

`ShowMetricsWindow` と `ShowDebugLogWindow` と `ShowIDStackToolWindow` は `NewFrame()` と `Render()` の間に毎フレーム呼びます。1 回呼んだだけでは次のフレームで消えます。ウィンドウの名前はそれぞれ `Dear ImGui Metrics/Debugger`、`Dear ImGui Debug Log`、`Dear ImGui ID Stack Tool` です。

`imconfig.h` で `IMGUI_DISABLE_DEBUG_TOOLS` を定義するとこれらは空の関数に置き換わりコードも消えます。製品版からの除外は[ゲームでのデバッグ画面](debug-ui.md)と [imconfig.h の設定](config.md)にも書かれています。この定義は 1.88 で旧名の `IMGUI_DISABLE_METRICS_WINDOW` から改名されました。デモ ウィンドウのメニューの項目もこの定義があると灰色になります。

## Metrics/Debugger ウィンドウ

`ShowMetricsWindow()` は ImGui の内部状態を一覧する窓です。名前は紛らわしいのですがパフォーマンスの計測窓ではなく、ライブラリ全体のデバッガーです。公式の Glossary もこの名前を「紛らわしい」と書いています。

先頭には基本の情報が並びます。ImGui の版（`IMGUI_VERSION` と `IMGUI_VERSION_NUM`）、コンテキスト名（設定していれば）、1 フレームの平均時間と FPS（`1000 / io.Framerate` ミリ秒）、描画した頂点数・インデックス数・三角形数（インデックス数を 3 で割った値）、表示しているウィンドウ数、現在のメモリ確保の数（確保の総数から解放の総数を引いた値）です。頂点数とインデックス数は `io.MetricsRenderVertices` と `io.MetricsRenderIndices` の値で、自分のコードからも読めます。ImGui の描画が重いのかどうかを最初に見る場所です。

その下にツリー状の節が続きます。`imgui.cpp` の `ShowMetricsWindow` を上から順に読んで書き出します。

### Tools {#metrics-tools}

3 つの小見出しに分かれています。

**Debug breaks** には、Item Picker のチェックボックスと `io.ConfigDebugIsDebuggerPresent` のチェックボックスがあります。Item Picker をオンにすると、画面の部品をクリックするだけで、その部品を作った `ImGui::` の呼び出しの場所でデバッガーが止まります（後の節）。「Debug Break のボタンを他の節に出す」チェックボックスは、他の節の項目の横に `**DebugBreak**` ボタンを出します。デバッガーを付けずに押すとクラッシュするおそれがあると、画面のヘルプに書かれています。

**Visualize** は画面に重ねて見るための切り替えです。

- Show Debug Log、Show ID Stack Tool: それぞれ別ウィンドウを開きます。自分のコードから `ShowDebugLogWindow()` と `ShowIDStackToolWindow()` を呼んでも開けます。
- Show windows begin order: ウィンドウの左上に、`Begin` された順の番号を四角で重ねます（子ウィンドウは除く）。
- Show windows rectangles: 右のコンボボックスで選んだ種類の矩形を、全部のウィンドウに赤紫の枠で描きます。選べる種類は `OuterRect`・`OuterRectClipped`・`InnerRect`・`InnerClipRect`・`WorkRect`・`Content`・`ContentIdeal`・`ContentRegionRect` の 8 つです。いまナビゲーションの対象になっているウィンドウは、8 種類すべての座標と大きさが、数字の一覧として出ます。余白が思ったより広いクリップされて切れる、といったレイアウトの疑問はここで見ると一目で分かります。
- Show tables rectangles: テーブルの矩形を同じように描きます。種類は `OuterRect`・`InnerRect`・`WorkRect`・`HostClipRect`・`InnerClipRect`・`BackgroundClipRect`・`ColumnsRect`・`ColumnsWorkRect`・`ColumnsClipRect`・`ColumnsContentHeadersUsed`・`ColumnsContentHeadersIdeal`・`ColumnsContentFrozen`・`ColumnsContentUnfrozen` の 13 個です。ウィンドウの一覧の行にカーソルを重ねると、その矩形が黄色い太い枠で強調されます。列ごとの矩形ではマウスの下にある列が太く黄色で出ます。
- Show groups rectangles: `BeginGroup` と `EndGroup` で作ったグループの矩形を描きます。

**Validate** はコードの間違いを見つける道具です。「Debug Begin/BeginChild return value」は `io.ConfigDebugBeginReturnValueLoop` で、一部の `Begin` と `BeginChild` が `false` を返すようにして、ウィンドウの深さを順に回します。ウィンドウがちらつくので `false` のときの `End` を忘れていないかを調べられます。「UTF-8 Encoding viewer」は文字コードの確認（あとの節の `DebugTextEncoding`）です。

### Windows {#metrics-windows}

`Windows (数)` の節です。中は 3 つに分かれます。「By display order」は画面の重なり順、「By focus order (root windows)」はフォーカスされた順（ルートのウィンドウだけ）、「By submission order (begin stack)」は `Begin` された順の入れ子です。ただし、この最後の入れ子は親子の関係を表すものではありません（ソースのコメント）。ウィンドウを選ぶと位置・大きさ・スクロール・フラグ・ドッキングの状態などの詳細が見られ、ウィンドウの上へカーソルを重ねると、そのウィンドウが画面の上で強調されます。

### DrawLists {#metrics-drawlists}

`DrawLists (数)` の節です。「Show ImDrawCmd mesh when hovering」と「Show ImDrawCmd bounding boxes when hovering」の 2 つのチェックボックスがあり、描画リストの中の `ImDrawCmd` にカーソルを重ねたときその命令が描くメッシュと外接矩形を、画面に重ねます。下にはビューポートごとに「Active DrawLists in Viewport」として、描画リストの一覧が並びます。描画リストの意味は [ImDrawList と ImDrawData](drawlist.md) にあります。見た目がおかしい部品の頂点数を調べたり「この矩形はどのコマンドか」を探すのに使います。

### Viewports {#metrics-viewports}

`Viewports (数)` の節です。マルチビューポートを使っていなくても、メインのビューポートが 1 つ出ます。

- Monitors: OS から渡されたモニターの一覧とフォールバック（モニター情報がないときに使う仮のモニター）。ImGui はモニターの情報を「モニターごとの DPI を調べる」ことと「ポップアップとツールチップがモニターをまたがないように置く」ことに使います。項目にカーソルを重ねるとそのモニターが画面で強調されます。
- Windows Minimap: ビューポートの配置の縮小図。
- MouseViewport: マウスの下にあるビューポートの ID（ユーザーが渡した値と、最後にホバーされたもの）。
- Inferred Z order (front-to-back): ビューポートの前後関係の推定。最後にフォーカスされた順で並べます。
- ビューポートごとの詳細（ID・位置・大きさ・フラグ・描画データなど）。

### Fonts と Textures {#metrics-fonts}

`Fonts (数), Textures (数)` の節です。フォントのアトラスの内容を見られます（`ShowFontAtlas` が描きます）。この関数の中身は読んでいないので、項目の細かい名前は書きません。文字が出ないテクスチャが大きすぎるといったときに開く節です。

### Popups・Tab Bars・Tables {#metrics-widgets}

`Popups (数)` は開いているポップアップのスタックをポップアップの ID・ウィンドウ名・親ウィンドウと一緒に、そのまま一覧にします（ツリー操作がポップアップを閉じてしまうため、すべて展開した形で出ます）。`Tab Bars (数)` はタブバー、`Tables (数)` はテーブルの一覧で選ぶと内部状態が見られます。

### InputText・TypingSelect・MultiSelect {#metrics-input-state}

`InputText` はいま編集中の入力欄の内部状態（カーソル、選択、undo の履歴など）です。`TypingSelect` はリストで文字をタイプして項目を選ぶ機能（`ImGuiTypingSelectFlags`）の検索中の文字列です。`MultiSelect` は `BeginMultiSelect` の複数選択の状態とボックス選択（`BoxSelect`）の開始・実行中の状態です。

### Docking {#metrics-docking}

ドッキングが有効なビルドでだけ出ます。

- List root nodes: ルートのノードだけを一覧にするかどうか（既定はオン）。
- Ctrl shows window dock info: オンにして Ctrl を押すと、マウスの下のドック ノードの ID とそのノードの `WindowClass` の ID、中央ノードかどうかなどが画面に重ねて表示されます。
- Clear nodes: すべてのドック ノードを消します。
- Rebuild all: ドックの全体を再構築します。

下にはノードの木が並びます。ドッキングの配置が思ったとおりにならないときこのノードの木を `imgui.ini` の `[Docking]` の節と見比べると、原因が分かります（[ドッキングとビューポート](docking.md)）。

### Settings {#metrics-settings}

設定ファイルの中身を見る節です。ボタンが 3 つあります。Clear は読み込んだ設定を消す Save to memory は設定をメモリに書き出す、Save to disk は `io.IniFilename` のファイルへ書き出すです。そのほか `SettingsDirtyTimer`（次の保存までの時間）、`SessionDate`（`platform_io.Platform_SessionDate`。0 なら未設定）、「Highlight Entries Older Than」（指定した月数より古い項目を赤く強調し、Discard ボタンで捨てられる。`Platform_SessionDate` が必要）、`io.ConfigDebugIniSettings` のチェックボックスがあります。

その下に 4 つのツリーがあります。登録された設定ハンドラー（`Window`・`Table`・`Docking` など）の名前の一覧、ウィンドウの設定のパック済みデータ（バイト数つき）、テーブルの設定のパック済みデータ、ドッキングの設定のパック済みデータ（ウィンドウがどの `DockId` に属しているかと、ノードの親子関係）、そして `.ini` の展開前の全文です。全文は読み取り専用のテキスト欄で見られます。

### Memory allocations {#metrics-memory}

現在のメモリ確保の数、`io.ConfigMemoryCompactTimer`（使っていないバッファを解放するまでの秒数）、「GC now」ボタン（すぐに解放する）、直近のフレームごとの確保と解放の数が出ます。毎フレームのように確保が起きていれば、`ImGui` の使い方かバッファを毎回作る部品がないかを疑います。

### Inputs {#metrics-inputs}

入力の状態をまとめて見る節です。キーボード・ゲームパッド・マウスのキーの押している状態と押された瞬間と離された瞬間、修飾キー、文字入力のキュー、キーボードの絵（押しているキーが光る）、マウスの位置と移動量・ボタンの押下時間・クリックの回数・ホイール・マウスの入力元、そして**キーの持ち主（Key owners）**と**ショートカットのルーティング（Shortcut routing）**の一覧があります。後ろの 2 つは[キー・マウス・ショートカットの入力](input.md) の `Shortcut` と `SetItemKeyOwner` の結果を、実際に見る場所です。「Ctrl+S が効かない」と思ったら、ここを見るとそのキーの組み合わせが誰に割り当てられているかが分かります。一覧の項目にカーソルを重ねると、その部品が画面で強調されます。

### Internal state {#metrics-internal}

ImGui の内部のポインターと ID をそのまま出す節です。WINDOWING（ホバーされているウィンドウ・ドック ノード、移動中のウィンドウ、マウスのビューポート）、ITEMS（操作中の部品の ID と継続時間、ホバー中の ID、ドラッグ アンド ドロップのペイロード）、NAV,FOCUS（ナビゲーションの対象のウィンドウと ID、操作の元、フォーカスの経路）に分かれています。「ボタンを押しているのに反応しない」ときの `ActiveId` と `HoveredId` の確認に使えます。ID の見方は後の節の ID Stack Tool で説明します。

### 自分で呼ぶときの注意

Metrics 自身も ImGui のウィンドウなので、その分の頂点やウィンドウが数字に含まれると考えられます（資料には書かれていない、筆者の推測です）。厳密に測るなら閉じた状態の値と比べます。

## Debug Log

`ShowDebugLogWindow()` は ImGui が内部で起こした出来事を種類ごとに分類して記録する窓です。次のような問題の調査に向きます。

- フォーカスやアクティブな ID が、勝手に奪われる
- ポップアップが閉じてしまう
- ウィンドウのドッキングが外れる
- 入力イベントがどう届いているかを見たい
- クリッパーが何行を処理したかを見たい

窓の上部のチェックボックスで、記録する種類を選びます。ソースにある種類は次のとおりです。`Errors`（エラー。過去に飛ばしたエラーの数がツールチップに出る）、`ActiveId`（アクティブな ID の変化）、`Clipper`、`Docking`、`Focus`、`IO`、`Font`、`Nav`、`Popup`、`Selection`、`Table`、`Viewport`、`InputRouting` です。先頭の `All` は `InputRouting` 以外のすべてをまとめて切り替えます。`InputRouting` は出力が多すぎるので `All` には含まれません。

大量に出る種類は**Shift を押しながらチェックを入れると、2 フレームだけ記録**します。ログが流れ過ぎないので「いまの操作の直後だけ見たい」ときに便利です。

「Clear」でログを消し「Copy」でクリップボードに全文を送れます。「Configure Outputs」では、ログの出力先を tty（コンソール）、デバッガーの出力（Visual Studio の出力ウィンドウ）、テスト エンジンの 3 つから選べます。デバッガーの出力に流しておくとログが Visual Studio の「出力」にも残るので、あとから探せます。

ログの中に `0xXXXXXXXX` の形の ID があれば、その上にカーソルを乗せると対応する UI が画面で強調されます（その UI が、まだ存在する場合）。`io.ConfigDebugIsDebuggerPresent` が有効ならしばらく乗せていると、追加のツールチップが出てキーボードの Pause/Break を押すとその ID の項目を作った `ItemAdd` でデバッガーを止められます。

自分のコードから記録を足したいときは、`IMGUI_DEBUG_LOG("…%d", x)` を使います。種類による絞り込みはなく常に記録されます。公式はログのノイズでコードが埋まらないよう使うのは慎重にと書いています。`IMGUI_DISABLE_DEBUG_TOOLS` のときは呼び出しごと消えるようにマクロで包まれています。

```cpp
// 例: 自作ウィジェットで、選択の変化を Debug Log に流す
if (selected_index != prev_index) {
  IMGUI_DEBUG_LOG("MyList: selection %d -> %d\n", prev_index, selected_index);  // 種類の絞り込みはない
  prev_index = selected_index;
}
```

## ID Stack Tool

押しても反応しないボタン、ほかのボタンと同時に動いてしまうボタンの原因は、ID の衝突であることがほとんどです。`ShowIDStackToolWindow()` はある項目の ID がどう組み立てられたかを見せます。

### ID の仕組み

ID がウィンドウ名・`PushID`・ラベルの連結から作られること `##` と `###`、ループでの `PushID` の使い方は[FAQ の ID スタックの節](faq.md#id-stack)にまとまっています。ここでは、ツールで見るときの要点だけを書きます。

同じ場所に同じラベルのボタンを 2 つ置くと ID が衝突して、どちらを押しても 1 つ目が反応します。空のラベルのボタンは親のウィンドウと同じ ID になります。直す方法はラベルに `##` で見えない部分を足すかループで `PushID` を使うかのどちらかです。ツールはその直しが効いたかを確かめるために使います。

### ツールの見方

`ShowIDStackToolWindow()` を開き調べたい項目にマウスを乗せると、窓にその項目の ID が出ます。ソースを読むと窓の中身は 3 列の表です。

- Seed: その段階に入る前の ID の値（最上段は 0）
- PushID: その段階で積まれたもの。ウィンドウ名、`PushID` の引数、ラベルなど
- Result: その段階を足した後の ID の値

最後の行が項目の最終的な ID で、色が付きます。窓の上部に最終 ID と道筋を `/` でつないだ文字列（Path）が出ます。ソースでは先頭が `//`、以降の段が `/` で区切られラベルの中の `/` は `\` を付けて区別されます。「Ctrl+C: copy path」を有効にすると、Ctrl+C でその道筋をクリップボードに送れます。「Hex-encode non-ASCII」は、日本語など ASCII でない文字を 16 進で表示する設定です。

衝突を探すときの使い方は問題のボタンの上にマウスを乗せ道筋が、ほかの項目と同じになっていないかを見るのが基本です。ループの中の項目で `PushID` を入れ忘れていると、すべての行で道筋が同じになっているのが分かります。

## ID の衝突を自動で見つける

ID の衝突は ID Stack Tool を開かなくても、ImGui が自動で見つけて警告します。`io.ConfigDebugHighlightIdConflicts`（既定 `true`）が有効なとき同じ ID の項目が複数見つかると、エラー メッセージのポップアップを表示し、衝突している項目を強調します。デモの `Tools` から `Highlight ID Conflicts` で切り替えられます。

警告は**衝突している項目にマウスを乗せたときだけ**出ます。技術的な理由と負荷の都合による仕様だと wiki に書かれています。ポップアップには Item Picker のボタンも付いています（`ConfigDebugHighlightIdConflictsShowItemPicker`、既定 `true`）。

コンパイル時に `IMGUI_DEBUG_HIGHLIGHT_ALL_ID_CONFLICTS` を定義すると、乗せる前からすべての衝突を強調します。ただし、ImGui 全体が遅くなるので、一時的に使うものです。このマクロを有効にしていると、起動時にログとメトリクス窓に「使い終わったら無効にしろ」という警告が出る作りになっています。

意図的に同じ ID を 2 度使いたい項目には `ImGuiItemFlags_AllowDuplicateId` を `PushItemFlag` で付けると、警告が出ません。

## Item Picker

大きなコードベースで「画面のこの項目は、どのコードが出しているのか」を探すのは、案外つらい作業です。Item Picker は画面上の項目をクリックすると、その項目を作った呼び出しの場所で、デバッガーを止めます。

入口は `Demo → Tools → Item Picker`、`Metrics → Tools → Item Picker`、または自分の UI から `ImGui::DebugStartItemPicker()` を呼ぶ方法です。

デモのメニューのショートカットは `io.ConfigDebugIsDebuggerPresent = true` を設定するまで、無効です。デバッガーのないユーザーが誤って使うのを防ぐためです。Metrics 窓の中のものは、この設定に関係なくいつでも使えます。

```cpp
// Windows: Visual Studio などのデバッガーが付いているときだけ、デバッグ ブレークの機能を有効にする
#include <windows.h>
io.ConfigDebugIsDebuggerPresent = ::IsDebuggerPresent() != FALSE;
```

デバッガーが付いていない状態で、デバッグ ブレークのボタンを押すと `IM_DEBUG_BREAK()` が、アプリを落とします。このマクロは MSVC では `__debugbreak()` です。上のコードのようにデバッガーの有無を調べて設定するのが、公式が示している使い方です。

### デバッグ ブレークのボタン

`ConfigDebugIsDebuggerPresent` が有効だとデバッグ ツールに `DebugBreak` のボタンが現れます。押すと次の呼び出しでデバッガーに止まります。

- `Begin()` の呼び出し（ウィンドウの作成の位置）
- `ItemAdd()` の呼び出し（Debug Log で、ID の上にカーソルを乗せて、Pause/Break キーを押す）
- `BeginTable()` の呼び出し
- `SetShortcutRouting()` / `Shortcut()` の呼び出し（内部 API）

止まったあとデバッガーのコール スタックを見れば、どの関数がその UI を作ったかが分かります。

## エラーからの復帰

`Begin` と `End` の対応が崩れる `PushStyleColor` に対する `PopStyleColor` を忘れる、`PopID` が足りない。こうしたプログラム上のミスは ImGui のスタックを壊します。1.91.3 から ImGui は一部のミスについて、**復帰**を試みます。ただし、公式はこれを開発を楽にする機能と位置づけています。完璧でも保証でもなく通常の実行で、頼ってはいけません。

設定は `ImGuiIO` に 4 つあります。

- `ConfigErrorRecovery`（既定 `true`）: エラー復帰の機能全体。無効にすると一部のミスは検出されず直接クラッシュする
- `ConfigErrorRecoveryEnableAssert`（既定 `true`）: 復帰できるエラーのとき `IM_ASSERT()` を呼ぶ。アサートの停止を再開（無視）できれば、そこから復帰する
- `ConfigErrorRecoveryEnableDebugLog`（既定 `true`）: Debug Log に出す
- `ConfigErrorRecoveryEnableTooltip`（既定 `true`）: エラー ツールチップを出す。アサートを無効にしていてもここから、有効に戻せる

**設計上、エラー復帰を完全に無音にすることはできません。** 3 つの出力のうち 1 つは有効にしておかなければなりません。開発者の席では少なくともアサートかツールチップを有効にします。そうしないとミスが見えなくなり直せません。

公式が挙げる 5 つの典型的な場面は次のとおりです。

1. プログラマーの席（既定）: アサートが有効。アサートを無視して続行すれば、復帰してエラー ツールチップが出る
2. プログラマーの席（実験的）: `ConfigErrorRecoveryEnableAssert = false` にして、ツールチップだけ見る。ツールチップからアサートを有効に戻せる。復帰が働くことが前提なのでごく一部で、クラッシュやアサートが残る可能性がある。うまく働くなら将来の既定にするかもしれない
3. プログラマーでない人の席: アサートを切る。ただし、ログが誰かに見えるようにしておく。エラーがプログラマーに戻らないとミスが残り続ける
4. スクリプト言語から ImGui を呼べる作りの場合: 実行の前に `ErrorRecoveryStoreState()` で、スタックの大きさを記録する。スクリプトの実行中だけアサートを切る。ツールチップは有効のままにする
5. 例外のあとの再開: `try` の前に状態を記録する。`catch` で復帰を呼ぶ

```cpp
// 例外のあとで、ImGui のスタックを、記録した時点に戻す（資料のコードを、日本語のコメントで書き直した）
ImGuiErrorRecoveryState state;
ImGui::ErrorRecoveryStoreState(&state);   // 窓・ID・スタイルなどのスタックの大きさを記録する
try {
  DrawMyWindows();                        // 途中で例外が出ると、End などが呼ばれないまま抜ける
} catch (...) {
  ImGui::ErrorRecoveryTryToRecoverState(&state);  // 記録した大きさに合うまで、Pop と End を補う
}
```

`ErrorRecoveryStoreState` と `ErrorRecoveryTryToRecoverState` は `imgui_internal.h` の関数です（`imgui_internal.h` を include します）。

!!! warning "復帰を前提にしない"
    復帰が働くからといって、ミスを放置してはいけません。エラー ツールチップが出たら、そのコードを直します。

## デバッグ用の設定項目

`ImGuiIO` にはほかにもデバッグ向けの設定があります。デモの `Configuration` にチェックボックスがあります。

`ConfigDebugIsDebuggerPresent`（既定 `false`）はデバッグ ブレークの機能を有効にします。前の節のとおりデバッガーが付いているときだけ立てます。

`ConfigDebugBeginReturnValueOnce`（既定 `false`）は `Begin()` と `BeginChild()` の最初の 1 回の呼び出しが、`false` を返すようにします。**アプリの起動時に設定しないと最初の呼び出しを取り逃がします。** ImGui の `Begin()`/`End()` は戻り値に関係なく、必ず対にして呼ぶ決まりです。ほかの `BeginXXX` は `true` のときだけ `EndXXX` を呼ぶので、混乱しやすい仕様で公式もいつか直したいと書いています。そのミスを検査するための道具です。

`ConfigDebugBeginReturnValueLoop`（既定 `false`）は一部の `Begin()` が、`false` を返すようにして深さを変えながら、繰り返します。使い方の例はメインのループで、Shift キーの状態をこの項目に代入し（`io.ConfigDebugBeginReturnValueLoop = io.KeyShift`）、ときどき Shift を押すことです。コードが正しければ窓がちらつくだけで、壊れません。

`ConfigDebugIgnoreFocusLoss`（既定 `false`）はアプリがフォーカスを失ったときの入力のクリアを止めます。デバッガーで止めたときに押していたキーの状態を消したくない場合に使います。

`ConfigDebugIniSettings`（既定 `false`）は `imgui.ini` にデバッグ用のコメントを足して保存します。ドッキングのデバッグに特に便利です。保存は遅くなります（[ドッキングとビューポート](docking.md)）。

`ConfigDebugDrawListDefaultsToStrokeLegacy`（既定 `false`）はすべての描画リストを 1.93.0 より前の線の描き方に戻します。見た目が変わった原因がこの変更かどうかの切り分けに使います。例として Shift キーに割り当てて、押している間だけ切り替える方法が、ヘッダーに書かれています。

## そのほかの道具

### 文字コードの確認（DebugTextEncoding）

日本語の文字が `?` や化けた文字に見えるときは、ソース ファイルの文字コードとコンパイラの設定の食い違いが疑われます。`ImGui::DebugTextEncoding(text)` は渡した文字列の各文字の UTF-8 のバイトを画面に表示します。正しく UTF-8 になっているかを確認できます。

```cpp
ImGui::SeparatorText("CORRECT");
ImGui::DebugTextEncoding(u8"こんにちは");   // UTF-8 であることを明示した文字列（C++20 以降は char8_t になる点に注意）
ImGui::SeparatorText("INCORRECT");
ImGui::DebugTextEncoding("こんにちは");     // ソースが Shift_JIS のまま、または /utf-8 を付けていないと、化けたバイトが並ぶ
```

Metrics 窓の `Tools` にも「UTF-8 Encoding viewer」の項目があります。Visual Studio ではソースを UTF-8 にして、コンパイル オプションに `/utf-8` を付けるのが、基本の対処です（[文字コード](../../encoding/index.md)、[フォント](fonts.md)）。

### 色の確認（DebugFlashStyleColor）

`ImGui::DebugFlashStyleColor(ImGuiCol_xxx)` は指定したスタイル色を短い間、点滅させます。デモのスタイル エディターは色の項目ごとに「?」ボタンを置き押すとこの関数を呼びます（ツールチップは「使われている場所を見つけるために点滅させる」）。画面のどの部分にどの `ImGuiCol_` が使われているかを探すときに便利です（[スタイル](style.md)）。

### 版とデータ構造の一致の確認（IMGUI_CHECKVERSION）

`IMGUI_CHECKVERSION()` は `CreateContext()` の前に呼ぶマクロです。コンパイルされた `imgui.cpp` と呼び出す側のヘッダーで版と `ImGuiIO`・`ImGuiStyle`・`ImVec2`・`ImDrawVert`・`ImDrawIdx` などの、構造体の大きさが一致するかを確かめます。食い違うとアサートに落ちます。DLL にしたときや `imconfig.h` の設定が、ライブラリ側と利用側で違うときの事故を早く見つけられます。

```cpp
IMGUI_CHECKVERSION();                    // 版と、構造体の大きさの一致を検査する（不一致ならアサート）
ImGui::CreateContext();
```

### スタイル エディターや About

`ShowStyleEditor()` はスタイルの色や数値を実行中に編集する部品です（窓ではなく部品。自分の窓の中に置く）。`ShowAboutWindow()` は版・クレジット・ビルド情報を出します。`GetVersion()` でコンパイルされている版の文字列も取れます。詳しくは[スタイル](style.md)を参照してください。

## よくあるミス

??? failure "ID Stack Tool に何も出ない"
    マウスを乗せている項目が、ID を持たない項目（`Text` など）です。ボタンやチェックボックスなどクリックできる項目に乗せます。

??? failure "ID の衝突の警告が、出ない"
    警告は衝突している項目にマウスを乗せたときだけ出ます。また、`ConfigDebugHighlightIdConflicts` を無効にしていないかも見ます。

??? failure "デバッグ ブレークのボタンを押したら、アプリが落ちた"
    デバッガーが付いていません。`IM_DEBUG_BREAK()` はデバッガーがないと例外で落ちます。`IsDebuggerPresent()` で付いているときだけ `ConfigDebugIsDebuggerPresent` を立てます。

??? failure "Metrics 窓が、1 フレームで消える"
    `ShowMetricsWindow` を 1 回しか呼んでいません。`bool` を持ち開いている間は毎フレーム呼びます。

??? failure "エラーを無視していたら、ImGui の動きがおかしくなった"
    エラー復帰は完璧ではありません。エラー ツールチップが出たら、`Begin` と `End`、`Push` と `Pop` の対応を直します。

??? failure "デバッグ ツールを製品版に残した"
    Metrics や Item Picker は、内部の情報を見せます。製品版では `IMGUI_DISABLE_DEBUG_TOOLS` を定義してコードごと消します。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 入口はデモの `Tools` メニュー。または、`ShowMetricsWindow` / `ShowDebugLogWindow` / `ShowIDStackToolWindow` を毎フレーム呼ぶ
    - [x] 反応しないボタンは、ID の衝突を疑う。ID Stack Tool で道筋を見る。ループは `PushID`、同じラベルは `##`
    - [x] ID の衝突は `ConfigDebugHighlightIdConflicts` が、自動で警告する（項目にマウスを乗せたとき）
    - [x] 出来事は Debug Log。Shift を押しながらチェックで、2 フレームだけ記録できる
    - [x] 「このUIはどこのコードか」は Item Picker。デバッガーが付いているときだけ `ConfigDebugIsDebuggerPresent` を立てる
    - [x] エラー復帰は開発の助け。アサートかツールチップを必ず有効にする
    - [x] 製品版は `IMGUI_DISABLE_DEBUG_TOOLS` で消す

## 関連ページ

- [Dear ImGui](index.md)
- [ゲームでのデバッグ画面](debug-ui.md)
- [基本](basics.md)
- [ドッキングとビューポート](docking.md)（Debug Log の Docking・Viewport、Metrics の Docking）
- [FAQ](faq.md)
- [imconfig.h の設定](config.md)
