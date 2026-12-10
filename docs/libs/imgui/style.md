---
title: スタイルとテーマ
tags:
  - 外部ライブラリ
  - GUI
---

# ImGui のスタイルとテーマ

ImGui の標準の見た目は無骨なダーク テーマです。デバッグ画面ならそれで足りますが、ツールとして人に見せるなら角を丸くしたい余白を広げたいボタンの色を変えたい、と思うはずです。ImGui はそのための設定を `ImGuiStyle` という 1 つの構造体にまとめています。大きさや余白などの数値と色の配列（`ImGuiCol_` の数だけある）が入っていて、`ImGui::GetStyle()` で取れます。

このページは `imgui.h` の `ImGuiStyle`・`ImGuiCol_`・`ImGuiStyleVar_` にあるメンバーをすべて説明します。一時的に変える Push / Pop、自作テーマの作り方、高 DPI への対応も扱います。基準は **Dear ImGui 1.92 以降**（`imgui.h` の版は 1.93.2 WIP）です。

!!! tip "ポイント"
    スタイルは最初に 1 回、全体を決めます。標準の 3 種類のテーマから 1 つを選び（`StyleColorsDark` など）、その後で個別の値を上書きします。順番が逆だとテーマの関数が上書きの結果を消します。一部の部品だけ変えたいときは `PushStyleColor` / `PushStyleVar` で積み `Pop` で必ず戻します。見た目を探るときは `ImGui::ShowStyleEditor()` を開くと実行中に全項目を動かせます。

!!! info "このページを読む前に"
    - [Dear ImGui](index.md)（このセクション全体の地図と読む順番）
    - [Dear ImGui の導入（Visual Studio）](install.md)（ImGui の入れ方）
    - [仕組みと最小のコード](basics.md)（`CreateContext` と 1 フレームの流れ）

## 標準のテーマ {#themes}

ImGui には 3 つの標準テーマがあります。どれも `ImGuiStyle` の色を一括で設定する関数です。

```cpp
ImGui::CreateContext();               // コンテキストを作った後に呼ぶ（スタイルはコンテキストが持っている）
ImGui::StyleColorsDark();             // 推奨の既定。暗い背景
// ImGui::StyleColorsLight();         // 明るい背景。枠線（WindowBorderSize など）と、太めのフォントのほうが読みやすい
// ImGui::StyleColorsClassic();       // 昔の ImGui の見た目（紺色寄り）
```

`imgui.h` のコメントでは Dark が「推奨の既定」、Light は「枠線と太めのフォントで最もよく見える」と書かれています。各関数は引数に `ImGuiStyle*` を取れます（既定は `nullptr`＝現在のスタイル）。別の `ImGuiStyle` に色を入れたいときは引数でその構造体を渡します。

テーマ関数が書き換えるのは主に色の配列（`Colors`）です。大きさの値（`WindowRounding` など）は一部を除いて、テーマでは変わりません。

実行中にテーマを切り替えたい場合は `ImGui::ShowStyleSelector("テーマ")` が便利です。Dark / Light / Classic を選ぶコンボを出し、選択が変わったときに `true` を返します。フォントを選ぶ `ImGui::ShowFontSelector("フォント")` もあります。

<svg class="fig imgui" data-fig="imgui-style-colors" viewBox="0 0 780 260" role="img" aria-label="色の項目と画面上の場所"><rect x="0" y="0" width="780" height="260" fill="#1b1b1f" rx="6"/><rect x="20.0" y="20.0" width="340.0" height="210.0" rx="0" fill="#0f0f0f" stroke="#4b4b57" stroke-width="1" /><rect x="20.0" y="20.0" width="340.0" height="19.0" rx="0" fill="#294a7a" /><path d="M27,26 l5,0 l-2.5,7 z" fill="#ffffff"/><text x="40.0" y="34.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Style</text><text x="28.0" y="61.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Text  (ImGuiCol_Text)</text><rect x="28.0" y="70.0" width="64.0" height="19.0" rx="3" fill="#23456d" /><text x="36.0" y="84.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Button</text><rect x="28.0" y="93.0" width="17.0" height="17.0" rx="3" fill="#1d2f49" /><path d="M32,102 l4,4 l7,-8" fill="none" stroke="#4296fa" stroke-width="2.2"/><text x="49.0" y="107.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >CheckMark</text><rect x="28.0" y="116.0" width="200.0" height="19.0" rx="3" fill="#1d2f49" /><rect x="105.0" y="118.0" width="10.0" height="15.0" rx="2" fill="#3d85e0" /><text x="116.0" y="130.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >4.0</text><text x="236.0" y="130.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >SliderGrab</text><rect x="28.0" y="139.0" width="200.0" height="19.0" rx="3" fill="#1d2f49" /><text x="32.0" y="153.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >abc</text><text x="236.0" y="153.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >FrameBg</text><rect x="22.0" y="162.0" width="336.0" height="19.0" rx="0" fill="#24435f" /><path d="M30,168 l10,0 l-5,9 z" fill="#ffffff"/><text x="46.0" y="176.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Header</text><text x="390.0" y="40.0" style="fill:#9ec5ff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >ImGuiCol_WindowBg … ウィンドウの背景</text><text x="390.0" y="62.0" style="fill:#9ec5ff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >ImGuiCol_TitleBgActive … タイトル バー</text><text x="390.0" y="84.0" style="fill:#9ec5ff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >ImGuiCol_Button / ButtonHovered / ButtonActive</text><text x="390.0" y="106.0" style="fill:#9ec5ff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >ImGuiCol_CheckMark … チェックの色</text><text x="390.0" y="128.0" style="fill:#9ec5ff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >ImGuiCol_SliderGrab … つまみ</text><text x="390.0" y="150.0" style="fill:#9ec5ff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >ImGuiCol_FrameBg … 入力欄・スライダーの下地</text><text x="390.0" y="172.0" style="fill:#9ec5ff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >ImGuiCol_Header … 折りたたみ・選択行</text><text x="390.0" y="194.0" style="fill:#9ec5ff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >ImGuiCol_Border … 枠線</text></svg>

色の名前が画面のどこに対応するかの見取り図です。一覧は[フラグ早見表](reference/flags.md)の「色の名前」を参照してください。

## ImGuiStyle の全項目 {#style}

```cpp
ImGuiStyle& style = ImGui::GetStyle();   // 現在のコンテキストのスタイル（参照）
style.WindowRounding = 6.0f;             // ウィンドウの角の丸み（ピクセル）
style.FrameRounding = 4.0f;              // ボタン・入力欄の角の丸み
style.FramePadding = ImVec2(8, 5);       // 部品の内側の余白（横, 縦）
style.ItemSpacing = ImVec2(8, 6);        // 部品と部品の間隔（横, 縦）
```

`ImGuiStyle` はふつうの構造体です。メンバーを直接書き換えると次の `NewFrame()` から反映されます。以降、メンバーを役割ごとに説明します。単位は特に書かない限りピクセルです。

### フォントの大きさ

`FontSizeBase` は倍率をかける前の基準のフォントの大きさです。`PushFont(nullptr, size)` で一時的に変わります。`FontScaleMain` はアプリ全体の倍率でユーザーが選べる「文字の大きさ」のような用途です。`FontScaleDpi` はモニターの DPI による追加の倍率です。実際の描画の大きさはこの 3 つの積です。1.92.0 で旧版の `io.FontGlobalScale` は `FontScaleMain` に移りました。詳しくは[フォントの大きさ](fonts.md#size)にあります。

### 全体の透明度

`Alpha` は ImGui のすべての出力にかかる全体のアルファ値です。0.0〜1.0 で 1.0 が不透明です。フェードイン・フェードアウトの演出に使えます。ただし 0.0 付近まで下げても、見えなくなるだけでウィンドウは存在し続けるので、操作は残ります。`DisabledAlpha` は `BeginDisabled()` で囲んだ部品にさらにかかるアルファです。無効な部品がその分だけ薄く見えます。

### ウィンドウ

`WindowPadding` はウィンドウの内側の余白（横, 縦）です。`WindowRounding` は角の丸みで 0 なら四角です。`WindowBorderSize` は枠線の太さで 0 で枠なし、1 で 1 ピクセルの枠線です。`WindowBorderHoverPadding` は枠線をつかんで大きさを変えるときの当たり判定の広さです。細い枠線を探すのが大変なとき広げると楽になります。

`WindowMinSize` はウィンドウの最小の大きさです。これより小さくはできません。`WindowTitleAlign` はタイトルの揃えで `ImVec2(0.0f, 0.5f)` が左寄せ `ImVec2(0.5f, 0.5f)` が中央です。`WindowMenuButtonPosition` は折りたたみ（ドッキングなら関連するボタン）の位置を `ImGuiDir_Left` か `ImGuiDir_Right` か `ImGuiDir_None`（なし）で指定します。

### 子ウィンドウ・ポップアップ

`ChildRounding` と `ChildBorderSize` は `BeginChild` の領域の角丸と枠線です。`PopupRounding` と `PopupBorderSize` はポップアップとメニューの角丸と枠線です。なお、ツールチップの角丸には `PopupRounding` ではなく、`WindowRounding` が使われます。

### 部品の枠（フレーム）

`FramePadding` はボタン・入力欄・スライダー・チェックボックスなど枠のある部品の内側の余白です。ボタンの大きさを変えたいとき最もよく触る値です。`FrameRounding` はその角丸です。`FrameBorderSize` は枠線の太さです。ImGui は既定で 0 にしています。

### 余白と間隔

`ItemSpacing` は部品と部品の間隔（横, 縦）です。`SameLine()` の既定の間隔にもこの横の値が使われます。`ItemInnerSpacing` はラベルと入力欄のように 1 つの部品の中の要素どうしの間隔です。`CellPadding` はテーブルのセルの内側の余白です。横の値はテーブルごとに固定されます。`TouchExtraPadding` はタッチ操作のために当たり判定を広げる量です。見た目は変わりません。`IndentSpacing` は字下げの幅（ツリーの 1 段）です。`ColumnsMinSpacing` は旧式の `Columns` API の列の最小の間隔です。

### スクロールバー・つまみ

`ScrollbarSize` は縦のスクロールバーの幅（横のスクロールバーの高さ）です。`ScrollbarRounding` はつまみの角丸、`ScrollbarPadding` はスクロールバーの枠の中のつまみの余白です。`GrabMinSize` はスライダーやスクロールバーのつまみの最小の大きさ `GrabRounding` は、その角丸です。`LogSliderDeadzone` は 0 をまたぐ対数スライダーで、0 の近くに設ける反応しない範囲です。

### 画像

`ImageRounding` と `ImageBorderSize` は `Image()` の角丸と枠線です。1.92 で `Image` の引数にあった枠線の指定がここに移りました（[テクスチャと画像](textures.md)）。

### タブ

`TabRounding` はタブの上側の角の丸みです。`TabBorderSize` はタブの枠線です。`TabMinWidthBase` はタブの最小の幅です。`TabMinWidthShrink` は混合のフィット方式（`ImGuiTabBarFlags_FittingPolicyMixed`）で、縮むときの最小の幅です。`TabCloseButtonMinWidthSelected` と `TabCloseButtonMinWidthUnselected` は閉じるボタンをいつ見せるかの条件で、選択中のタブと選択外のタブで別々に決めます。`TabBarBorderSize` はタブ バーと中身の区切り線の太さ `TabBarOverlineSize` は、タブ バーの上線の太さです。

### テーブルの斜めのヘッダー

`TableAngledHeadersAngle` は `TableAngledHeadersRow()` が出す斜めのヘッダーの角度（ラジアン）です。`TableAngledHeadersTextAlign` は斜めのヘッダーの文字をセルのどこに寄せるかです。

### ツリーの線

`TreeLinesFlags` はツリー ノードを結ぶ線の既定の種類です（`ImGuiTreeNodeFlags_DrawLinesNone` / `DrawLinesFull` / `DrawLinesToNodes`）。`TreeLinesSize` はその線の太さ `TreeLinesRounding` は縦線につながる角の丸みです。

### 選択可能項目・メニュー・ドラッグ アンド ドロップ

`MenuItemRounding` は `MenuItem` と `BeginMenu` の角丸です。`SelectableRounding` は `Selectable` の角丸ですが変更は推奨されていません。`DragDropTargetRounding` はドロップ先の枠の角丸で、負の値なら `FrameRounding` を使います。`DragDropTargetBorderSize` はその枠線の太さです。`DragDropTargetPadding` はドロップ先の表示を部品より外に広げる量です。

### 色のマーカーと入力

`ColorMarkerSize` は色の部品とスライダー（`ImGuiSliderFlags_ColorMarkers`）に出る R / G / B / A の印の大きさです。`ColorButtonPosition` は `ColorEdit4` の色ボタンを左右どちらに置くかです。`ButtonTextAlign` はボタンの文字の揃えでボタンが文字より大きいときに効きます。`SelectableTextAlign` は `Selectable` の文字の揃えです。`InputTextCursorSize` は `InputText` のカーソルの太さです。

### 区切り線

`SeparatorSize` は `Separator()` の線の太さで 1.0 以上です。`SeparatorTextBorderSize` は `SeparatorText` の線の太さです。`SeparatorTextAlign` は文字の揃え `SeparatorTextPadding` は文字と線の余白です。

### 画面の端の安全領域

`DisplayWindowPadding` は通常のウィンドウを画面内に保つための余白です。ウィンドウを画面の外に引きずっても、この分だけは見えて残ります。`DisplaySafeAreaPadding` はすべてのウィンドウ・メニュー・ポップアップが、内容を置かない端の余白です。テレビのように画面の端が切れる環境のために使います。

### マウス カーソルと矢印

`MouseCursorScale` は ImGui が描くソフトウェア カーソル（`io.MouseDrawCursor`）の倍率です。`SymbolArrowSizeFactor` は矢印の記号の幅と高さの係数（0.0〜1.0）です。`SymbolArrowThicknessFactor` は矢印の線の太さの係数で、0 なら塗りつぶします。

### アンチエイリアスと分割の精度

`AntiAliasedLines` は線と枠線のアンチエイリアスです。`AntiAliasedLineEnds` は線の端のアンチエイリアスです。`AntiAliasedFill` は塗りつぶし図形の縁のアンチエイリアスです。いずれも既定は有効で無効にすると少し速くなりますが、縁がぎざぎざになります。`CurveTessellationMaxError` はベジェ曲線を折れ線に分割するときの許容する誤差（ピクセル）で、小さいほど滑らかで頂点が増えます。`CircleTessellationMaxError` は円と角丸の分割の許容誤差です。

### ホバーの待ち時間

`HoverStationaryDelay` はマウスが「止まった」とみなすまでの時間（秒）です。`HoverDelayShort` と `HoverDelayNormal` は `IsItemHovered(ImGuiHoveredFlags_DelayShort)` と `DelayNormal` が真になるまでの時間です。既定値は `HoverStationaryDelay` が 0.15 秒、`HoverDelayShort` が 0.15 秒、`HoverDelayNormal` が 0.40 秒です（`imgui.cpp` の `ImGuiStyle` のコンストラクターによる）。`HoverFlagsForTooltipMouse` と `HoverFlagsForTooltipNav` は `ImGuiHoveredFlags_ForTooltip` が指す既定のホバー条件です。マウス用とキーボード・ゲームパッド用で、別々に持ちます。既定では、マウス用は `Stationary | DelayShort | AllowWhenDisabled`（マウスが止まって 0.15 秒たったら出す）、キーボードとゲームパッド用は `NoSharedDelay | DelayNormal | AllowWhenDisabled`（0.40 秒待つ。ほかの部品で待った時間を共有しない）です。

### 色の配列

`Colors` は `ImVec4`（R, G, B, A の順で 0.0〜1.0）の配列です。要素数は `ImGuiCol_COUNT` で `ImGuiCol_` の値が添字になります。次の節で全部を説明します。

### 既定値の一覧 {#defaults}

`ImGuiStyle` のコンストラクター（`imgui.cpp`）が設定する既定の値です。ピクセルの値は、フォントの大きさや高 DPI の倍率を掛ける前の値です。`ScaleAllSizes()` で拡大すると、各値の小数点以下は切り捨てられます（`imgui.cpp` が `ImTrunc` を使っています）。標準のテーマは、そのあとに `StyleColorsDark()` が `Colors` へ書き込みます。

| 項目 | 既定値 | 項目 | 既定値 |
| --- | --- | --- | --- |
| `FontSizeBase` | 0（最初のフレームで、先頭のフォントの大きさになる） | `FontScaleMain` / `FontScaleDpi` | 1.0 / 1.0 |
| `Alpha` | 1.0 | `DisabledAlpha` | 0.60 |
| `WindowPadding` | (8, 8) | `WindowRounding` | 0.0 |
| `WindowBorderSize` | 1.0 | `WindowBorderHoverPadding` | 4.0 |
| `WindowMinSize` | (32, 32) | `WindowTitleAlign` | (0.0, 0.5) |
| `WindowMenuButtonPosition` | `ImGuiDir_Left` | `ChildRounding` / `ChildBorderSize` | 0.0 / 1.0 |
| `PopupRounding` / `PopupBorderSize` | 0.0 / 1.0 | `FramePadding` | (4, 3) |
| `FrameRounding` / `FrameBorderSize` | 0.0 / 0.0 | `ItemSpacing` | (8, 4) |
| `ItemInnerSpacing` | (4, 4) | `CellPadding` | (4, 2) |
| `TouchExtraPadding` | (0, 0) | `IndentSpacing` | 21.0 |
| `ColumnsMinSpacing` | 6.0 | `ScrollbarSize` | 14.0 |
| `ScrollbarRounding` | 9.0 | `ScrollbarPadding` | 2.0 |
| `GrabMinSize` | 12.0 | `GrabRounding` | 0.0 |
| `LogSliderDeadzone` | 4.0 | `ImageRounding` / `ImageBorderSize` | 0.0 / 0.0 |
| `TabRounding` | 5.0 | `TabBorderSize` | 0.0 |
| `TabMinWidthBase` | 1.0 | `TabMinWidthShrink` | 80.0 |
| `TabCloseButtonMinWidthSelected` | -1.0（常に見せる） | `TabCloseButtonMinWidthUnselected` | 0.0（ホバー時） |
| `TabBarBorderSize` / `TabBarOverlineSize` | 1.0 / 1.0 | `TableAngledHeadersAngle` | 35 度（ラジアンで保持） |
| `TableAngledHeadersTextAlign` | (0.5, 0.0) | `TreeLinesFlags` | `DrawLinesNone` |
| `TreeLinesSize` / `TreeLinesRounding` | 1.0 / 0.0 | `MenuItemRounding` | 0.0 |
| `SelectableRounding` | 0.0 | `DragDropTargetRounding` | 0.0 |
| `DragDropTargetBorderSize` | 2.0 | `DragDropTargetPadding` | 3.0 |
| `ColorMarkerSize` | 3.0 | `ColorButtonPosition` | `ImGuiDir_Right` |
| `ButtonTextAlign` | (0.5, 0.5) | `SelectableTextAlign` | (0.0, 0.0) |
| `InputTextCursorSize` | 1.0 | `SeparatorSize` | 1.0 |
| `SeparatorTextBorderSize` | 3.0 | `SeparatorTextAlign` | (0.0, 0.5) |
| `SeparatorTextPadding` | (20, 3) | `DisplayWindowPadding` | (19, 19) |
| `DisplaySafeAreaPadding` | (3, 3) | `MouseCursorScale` | 1.0 |
| `SymbolArrowSizeFactor` | (0.72, 0.40) | `SymbolArrowThicknessFactor` | 0.30 |
| `AntiAliasedLines` | `true` | `AntiAliasedLineEnds` | `false` |
| `AntiAliasedFill` | `true` | `CurveTessellationMaxError` | 1.12 |
| `CircleTessellationMaxError` | 0.30 | `HoverStationaryDelay` | 0.15 秒 |
| `HoverDelayShort` | 0.15 秒 | `HoverDelayNormal` | 0.40 秒 |

数字から、いくつか分かることがあります。`SymbolArrowSizeFactor` と `SymbolArrowThicknessFactor` の既定値は、1.92 以降の新しい矢印の形で、コメントによると、昔の矢印は (0.60, 0.70) と太さ 0.0（塗りつぶし）でした。`DragDropTargetRounding` の既定は 0.0 ですが、ヘッダーは「負なら `FrameRounding` を使う」と書いています。`SeparatorTextBorderSize` は 3.0 で、`SeparatorSize`（1.0）とは別の設定です。`IndentSpacing` の 21 は、フォントの大きさ 13 に `FramePadding.x` の 4 の 2 倍を足した値で、ヘッダーのコメントの式 `FontSize + FramePadding.x * 2` と一致します。

## 色の一覧：ImGuiCol_ {#colors}

色は `style.Colors[ImGuiCol_Xxx]` に入っています。変えるときは `ImVec4(r, g, b, a)` を代入します。

```cpp
ImVec4* colors = ImGui::GetStyle().Colors;                          // 配列の先頭
colors[ImGuiCol_WindowBg] = ImVec4(0.10f, 0.10f, 0.12f, 1.00f);     // 暗い青灰色（アルファ 1.0 ＝ 不透明）
colors[ImGuiCol_Button] = ImVec4(0.20f, 0.40f, 0.70f, 1.00f);       // 通常
colors[ImGuiCol_ButtonHovered] = ImVec4(0.30f, 0.50f, 0.80f, 1.00f);// マウスが乗ったとき: 少し明るく
colors[ImGuiCol_ButtonActive] = ImVec4(0.15f, 0.35f, 0.65f, 1.00f); // 押している間: 少し暗く
```

`imgui.h` の `ImGuiCol_` にある項目を場所ごとに説明します。

**文字。** `Text` は通常の文字、`TextDisabled` は無効な文字、`TextLink` は `TextLink()` のハイパーリンク、`TextSelectedBg` は `InputText` で選択した範囲の背景です。

**背景。** `WindowBg` は通常のウィンドウ、`ChildBg` は子ウィンドウ、`PopupBg` はポップアップ・メニュー・ツールチップの背景です。`MenuBarBg` はメニュー バーの背景です。`ModalWindowDimBg` はモーダルの後ろの画面を暗くする色、`NavWindowingDimBg` は Ctrl+Tab でのウィンドウ切り替え中に画面を暗くする色です。

**枠線。** `Border` はウィンドウや部品の枠線、`BorderShadow` は枠線の影です（既定は透明）。

**枠のある部品の背景。** `FrameBg` はチェックボックス・ラジオ ボタン・プロット・スライダー・入力欄の背景です。`FrameBgHovered` と `FrameBgActive` はマウスが乗ったときと操作中の色です。

**タイトル バー。** `TitleBg` は通常、`TitleBgActive` はフォーカスのあるウィンドウ、`TitleBgCollapsed` は折りたたんだときです。

**スクロールバー。** `ScrollbarBg` は溝の色、`ScrollbarGrab` はつまみで `ScrollbarGrabHovered` と `ScrollbarGrabActive` が、マウスが乗ったときとつかんでいるときの色です。

**チェックとスライダー。** `CheckMark` はチェックボックスのチェックとラジオ ボタンの丸で `CheckboxSelectedBg` は、選択されたチェックボックスの背景です。`SliderGrab` と `SliderGrabActive` はスライダーのつまみの通常と操作中です。

**ボタンとヘッダー。** `Button` は通常の `ButtonHovered` と `ButtonActive` はホバーと押下のボタンです。`Header` は `CollapsingHeader`・`TreeNode`・`Selectable`・`MenuItem` の背景で、`HeaderHovered` と `HeaderActive` がその状態です。ツリーや選択項目の色を変えたいときは、ボタンではなく `Header` を見ます。

**区切りと大きさ変更。** `Separator` は区切り線で `SeparatorHovered` と `SeparatorActive` が、マウスが乗ったときとドラッグ中です（大きさを変えられる区切りのとき）。`ResizeGrip` はウィンドウの右下の大きさ変更の取っ手で、`ResizeGripHovered` と `ResizeGripActive` がその状態です。

**入力。** `InputTextCursor` は `InputText` のカーソルです。

**タブ。** `Tab` は選択されていないタブ、`TabHovered` はマウスが乗ったタブ、`TabSelected` は選択中のタブ、`TabSelectedOverline` は選択中のタブの上の線です。`TabDimmed`・`TabDimmedSelected`・`TabDimmedSelectedOverline` は同じ 3 つをフォーカスのないタブ バー用にした色です。旧版の名前（`TabActive`、`TabUnfocused`、`TabUnfocusedActive`）は新しい名前に置き換わりました。

**グラフ。** `PlotLines` と `PlotLinesHovered` は折れ線グラフとそのホバー、`PlotHistogram` と `PlotHistogramHovered` はヒストグラムとそのホバーです。

**テーブル。** `TableHeaderBg` はヘッダー行の背景です。`TableBorderStrong` は外枠とヘッダーの境界線、`TableBorderLight` は内側の線です。`TableRowBg` と `TableRowBgAlt` は偶数行と奇数行の背景で、`ImGuiTableFlags_RowBg` を立てたときに使われます。

**ツリー・ドラッグ アンド ドロップ・その他。** `TreeLines` はツリーの階層を結ぶ線です。`DragDropTarget` はドロップ先の枠、`DragDropTargetBg` はその背景です。`UnsavedMarker` は未保存の文書の印です。`NavCursor` はキーボードとゲームパッドの操作で、今どこにいるかを示す枠で `NavWindowingHighlight` は Ctrl+Tab のときの強調です。旧名 `NavHighlight` は `NavCursor` の別名です。

色のアルファが 1 より小さいと透けます。ウィンドウの背景を半透明にしたいときは、`WindowBg` のアルファ（4 つ目）を 0.8 などにします。

### ボタンは 3 色セットで決める

ボタンのように通常・ホバー・押下の 3 つの状態がある部品は、3 色を同時に決めます。通常を基準に、ホバーは少し明るく押下は少し暗くします。1 色だけ変えると操作したときに色が元に戻ったように見え違和感があります。

色の調整には HSV が便利です。`ImGui::ColorConvertRGBtoHSV` と `ColorConvertHSVtoRGB` で色相を保ったまま明度だけを動かせます。`ImVec4` の色を `ImU32`（`IM_COL32(r, g, b, a)` の 0〜255）に変えるのは `ImGui::ColorConvertFloat4ToU32` と `GetColorU32` です。`GetColorU32(ImGuiCol_Button)` はスタイルの色に全体のアルファ（`style.Alpha`）をかけたパック済みの色を返します。描画リストに直接描くときこの関数を通すとスタイルのアルファが反映されます。

## 一時的な変更：Push と Pop {#push}

一部の部品だけ色や大きさを変えたいときは、`Push` で積み `Pop` で戻します。

```cpp
// 削除ボタンだけ、赤くする
ImGui::PushStyleColor(ImGuiCol_Button, ImVec4(0.7f, 0.2f, 0.2f, 1.0f));         // 通常: 暗い赤
ImGui::PushStyleColor(ImGuiCol_ButtonHovered, ImVec4(0.8f, 0.3f, 0.3f, 1.0f));  // ホバー: 少し明るく
ImGui::PushStyleColor(ImGuiCol_ButtonActive, ImVec4(0.6f, 0.15f, 0.15f, 1.0f)); // 押下: 少し暗く
if (ImGui::Button("削除")) {
  Delete();
}
ImGui::PopStyleColor(3);   // 3 回 Push したので 3 つ戻す。数を間違えると、以降の見た目が壊れる

// 角を丸くしたボタン
ImGui::PushStyleVar(ImGuiStyleVar_FrameRounding, 12.0f);   // float の値
ImGui::Button("丸いボタン");
ImGui::PopStyleVar();
```

`PushStyleColor(idx, color)` の `color` は `ImVec4` か `ImU32`（`IM_COL32(...)`）が渡せます。`PopStyleColor(count)` は `count` 個をまとめて戻します（既定は 1）。`PushStyleVar(idx, val)` は `float` と `ImVec2` の 2 種類があり `ImGuiStyleVar_` の値によって、どちらを使うかが決まっています。型を間違えるとアサートします。

1.92 では `ImVec2` の片方の成分だけを変える `PushStyleVarX(idx, val_x)` と `PushStyleVarY(idx, val_y)` が加わりました。たとえば、ボタンの縦の余白だけを広げたいときに横の余白を触らずに済みます。

### ImGuiStyleVar_ の全項目 {#stylevar}

`PushStyleVar` で変えられるものは `ImGuiStyle` のメンバーのうち次のものです。`float` の項目と `ImVec2` の項目が混ざっているので注意してください。

- **`float`**: `Alpha`、`DisabledAlpha`、`WindowRounding`、`WindowBorderSize`、`ChildRounding`、`ChildBorderSize`、`PopupRounding`、`PopupBorderSize`、`FrameRounding`、`FrameBorderSize`、`IndentSpacing`、`ScrollbarSize`、`ScrollbarRounding`、`ScrollbarPadding`、`GrabMinSize`、`GrabRounding`、`ImageRounding`、`ImageBorderSize`、`TabRounding`、`TabBorderSize`、`TabMinWidthBase`、`TabMinWidthShrink`、`TabBarBorderSize`、`TabBarOverlineSize`、`TableAngledHeadersAngle`、`TreeLinesSize`、`TreeLinesRounding`、`MenuItemRounding`、`SelectableRounding`、`DragDropTargetRounding`、`SeparatorSize`、`SeparatorTextBorderSize`
- **`ImVec2`**: `WindowPadding`、`WindowMinSize`、`WindowTitleAlign`、`FramePadding`、`ItemSpacing`、`ItemInnerSpacing`、`CellPadding`、`TableAngledHeadersTextAlign`、`ButtonTextAlign`、`SelectableTextAlign`、`SeparatorTextAlign`、`SeparatorTextPadding`

`ImGuiStyleVar_` に名前があってもすべての `ImGuiStyle` のメンバーが Push できるわけではありません。たとえば `FontSizeBase` は `PushFont(nullptr, size)` で `Colors` は `PushStyleColor` で変えます。

### 戻し忘れとアサート

`Push` と `Pop` の数が合わないままフレームが終わる（または `End()` が呼ばれる）と、ImGui はアサートします。ウィンドウごと ID ごとのスタックと同じで、`Begin` と `End` の間に収まらなければなりません。`PopStyleColor(3)` のように数を渡してまとめて戻せます。早期の `return` で `Pop` を飛ばしやすいので、C++ ではデストラクターで `Pop` する小さなクラスを作ると安全です。

```cpp
// RAII: スコープを抜けると、必ず PopStyleColor が呼ばれる
class ScopedStyleColor {
 public:
  ScopedStyleColor(ImGuiCol idx, const ImVec4& col) { ImGui::PushStyleColor(idx, col); }
  ~ScopedStyleColor() { ImGui::PopStyleColor(); }
  ScopedStyleColor(const ScopedStyleColor&) = delete;             // コピーすると Pop が 2 回になる
  ScopedStyleColor& operator=(const ScopedStyleColor&) = delete;
};

void DrawDangerButton() {
  ScopedStyleColor c(ImGuiCol_Button, ImVec4(0.7f, 0.2f, 0.2f, 1.0f));  // この関数の中だけ赤い
  if (ImGui::Button("削除")) {
    Delete();   // 途中で return しても、c のデストラクターが後始末する
  }
}
```

### 無効な部品の見た目 {#disabled}

操作できない部品を薄く見せたいときは、`BeginDisabled` を使います。色を Push するより簡単です。

```cpp
ImGui::BeginDisabled(!can_attack);   // 引数が true の間、囲んだ部品が薄くなり、操作できなくなる
ImGui::Button("攻撃");               // can_attack が false なら、押せない
ImGui::EndDisabled();                // Begin と必ず対にする
```

`BeginDisabled` は入れ子にできます。薄さは `style.DisabledAlpha` で決まります。ツールチップは無効な範囲にあっても影響を受けません。

### 共通の項目フラグ：PushItemFlag {#itemflag}

スタイルとは別に `PushItemFlag(ImGuiItemFlags, bool)` で囲んだ部品の振る舞いを変えられます。`ImGuiItemFlags_NoTabStop` は Tab キーで止まらないようにし、`NoNav` はキーボードとゲームパッドの操作の対象から外します。`ButtonRepeat` はボタンを押し続けている間、連続して `true` を返します。`AutoClosePopups` はメニュー項目などが押されたとき親のポップアップを自動で閉じるかを決めます。`AllowDuplicateId` は ID が重なっても警告しません。`NoNavDefaultFocus` は、その部品を「最初にフォーカスされる部品」の候補から外します（タイトルバーの部品に使われています）。`Disabled` は `BeginDisabled` と同じ効果ですが内部用で、`GetItemFlags()` で読み戻すためにだけ公開されています。`MixedValue`（beta）は、複数の選択で値が一致していない「混在」の状態を表します。値の表示が `-` になり、Enter で確定すると、値が同じでも `true` を返して、全部の対象に適用できます。チェックボックス・ラジオボタン・スライダー・ドラッグ・入力・コンボが対応しています。

`LiveEditOnInputText`（既定 `true`）と `LiveEditOnInputScalar`（既定 `false`）は、キーボードで値を打っている**途中**を、元の変数へ反映するかを決めます（`LiveEditOnInput` は両方）。`InputText` は、「123」と打つと 1、12、123 と順に変数が変わります。`DragFloat`・`SliderInt`・`InputScalar` などは、1.92.9（2026 年 7 月）から、確定したとき（Enter、Tab、フォーカスが外れたとき）にだけ反映されます。それ以前は、すべて即時反映でした。

## 自作のテーマを作る {#theme}

よく使う設定は 1 つの関数にまとめると使い回せます。

```cpp
void ApplyMyTheme() {
  ImGui::StyleColorsDark();                  // 土台: 先に標準テーマで色を全部そろえる。順番が逆だと、上書きが消える
  ImGuiStyle& style = ImGui::GetStyle();

  // --- 大きさ ---
  style.WindowRounding = 6.0f;               // ウィンドウの角（ピクセル）
  style.FrameRounding = 4.0f;                // ボタン・入力欄の角
  style.GrabRounding = 4.0f;                 // スライダーのつまみの角
  style.ScrollbarRounding = 6.0f;            // スクロールバーのつまみの角
  style.WindowBorderSize = 0.0f;             // 枠線なし（スッキリ見せる）
  style.FrameBorderSize = 0.0f;
  style.WindowPadding = ImVec2(10, 10);      // ウィンドウの余白: 広めに
  style.FramePadding = ImVec2(8, 5);         // ボタンの余白: 横を縦より広くすると見た目が良い
  style.ItemSpacing = ImVec2(8, 6);          // 部品どうしの間隔

  // --- 色 ---
  ImVec4* c = style.Colors;
  c[ImGuiCol_WindowBg] = ImVec4(0.09f, 0.10f, 0.12f, 1.00f);       // 背景: ほとんど黒に近い青灰色
  c[ImGuiCol_FrameBg] = ImVec4(0.16f, 0.17f, 0.20f, 1.00f);        // 入力欄: 背景より少し明るく
  c[ImGuiCol_Button] = ImVec4(0.20f, 0.45f, 0.75f, 1.00f);         // 基準の色（青）
  c[ImGuiCol_ButtonHovered] = ImVec4(0.28f, 0.55f, 0.85f, 1.00f);  // 基準より明るく
  c[ImGuiCol_ButtonActive] = ImVec4(0.16f, 0.38f, 0.65f, 1.00f);   // 基準より暗く
  c[ImGuiCol_Header] = ImVec4(0.20f, 0.45f, 0.75f, 0.55f);         // 選択項目: 基準色を半透明に
  c[ImGuiCol_HeaderHovered] = ImVec4(0.28f, 0.55f, 0.85f, 0.80f);
  c[ImGuiCol_HeaderActive] = ImVec4(0.20f, 0.45f, 0.75f, 1.00f);
}
```

色の調整のコツは基準の色を 1 つ決めて、ボタン・ヘッダー・つまみをその色の明るさ違いにすることです。ホバーは少し明るく押下は少し暗くします。文字と背景のコントラストは読めることが何より優先です。

スタイル エディタ `ImGui::ShowStyleEditor()` はウィンドウの中に出す部品（ウィンドウではなくブロック）で、全項目を実行中に動かせます。`ImGui::Begin("スタイル"); ImGui::ShowStyleEditor(); ImGui::End();` のように自分のウィンドウに入れます。引数に基準にしたい `ImGuiStyle*` を渡すと変更前との比較ができます。「Export」の機能で色の配列を C++ のコードとして取り出せるので、エディタで決めた色をそのままテーマ関数に貼れます。

見た目を確かめる別の道具として、`ImGui::ShowDemoWindow()` を開いておくとほぼすべての部品が、今のスタイルで表示されます。スタイルを変えながら全体への影響を見られます。

### 保存と読み込み

スタイルを保存する方法は 3 つあります。コードに書く方法（上のテーマ関数）が最も簡単です。再ビルドなしで調整したいときは色と大きさを JSON などのファイルに書き出し、起動時に読み込みます（[nlohmann/json](../serialization/nlohmann-json.md)）。スタイル エディタの「Export」は、クリップボードにコードを出力します。

`ImGuiStyle` は普通のコピーできる構造体なので、`ImGuiStyle saved = ImGui::GetStyle();` と丸ごと保存でき `ImGui::GetStyle() = saved;` で戻せます。昼と夜のテーマの切り替えなどに使えます。

## 高 DPI への対応 {#dpi}

高解像度のディスプレイではピクセル単位で決まっている ImGui の部品が、小さく見えます。たとえば 4K で 150% 表示のとき 18 ピクセルのフォントは、見かけが細かくなります。対応は 2 つあります。フォントを大きくすることと余白や角丸などフォント以外の大きさも倍率にそろえることです。

1.92 以降はフォントの倍率を `style.FontScaleDpi` に入れるだけです。

```cpp
float dpi_scale = GetDpiScaleForWindow(hwnd);   // 自前の関数: ウィンドウの DPI から 1.0 / 1.25 / 1.5 などを返す

ImGuiStyle& style = ImGui::GetStyle();
style.FontScaleDpi = dpi_scale;        // フォントの描画サイズに倍率がかかる（焼き直されるので、ぼやけない）
style.ScaleAllSizes(dpi_scale);        // 余白・角丸・スクロールバーなど、フォント以外の大きさを倍率で掛ける
```

`ScaleAllSizes(scale)` は `ImGuiStyle` の大きさに関わるメンバー（余白、角丸、枠線の太さスクロールバーの幅など）に `scale` を掛けます。色には触りません。**今の値に掛け算する**ので、2 回呼ぶと倍率が 2 乗になります。毎フレーム呼ぶと大きさが爆発します。

DPI が変わる場合（ウィンドウを別のモニターに動かしたなど）は、元のスタイルを保存しておいて、そこから計算し直します。

```cpp
static ImGuiStyle g_base_style;   // 倍率をかける前の元のスタイル。テーマを作った直後に保存する

void SaveBaseStyle() {
  g_base_style = ImGui::GetStyle();   // ApplyMyTheme() の直後に 1 回呼ぶ
}

void OnDpiChanged(float scale) {
  ImGuiStyle& style = ImGui::GetStyle();
  style = g_base_style;               // 元に戻してから掛ける（積み重なるのを防ぐ）
  style.ScaleAllSizes(scale);
  style.FontScaleDpi = scale;         // フォントの倍率は別のメンバーなので、自分で入れる
}
```

旧版（〜1.91）ではフォントの大きさを `18.0f * dpi_scale` で読み込み直す必要がありました。`io.FontGlobalScale` で拡大するとぼやけるためです。1.92 の動的フォントでは `FontScaleDpi` で済みます。docking ブランチには DPI を自動で追うオプション（`ConfigDpiScaleFonts` など）があります（[ドッキングとビューポート](docking.md)）。

## 参考資料

- Dear ImGui `imgui.h`（`ImGuiStyle`、`ImGuiCol_`、`ImGuiStyleVar_`、`ImGuiItemFlags_`、`ImGuiHoveredFlags_` の節とスタイル関連の関数の宣言）。版は 1.93.2 WIP でした。各メンバーの説明はヘッダーのコメントによります。
- 読んでいないもの: `imgui.cpp` の `ImGuiStyle::ImGuiStyle()`（既定値の完全な表）、`StyleColorsDark` などの色の値。このページに既定値の数値が少ないのは、そのためです。
- このページのコードは**コンパイルして確かめていません**。

## よくあるミス

??? failure "`Push` と `Pop` の数が合わずアサートで止まる"
    積んだ数だけ戻します。`PopStyleColor(3)` のように数を渡してまとめて戻せます。早期の `return` で `Pop` を飛ばしやすいので、RAII のクラスで包むと安全です。

??? failure "テーマの関数を色を変えた後に呼んでいる"
    `StyleColorsDark()` などは色の全体を書き換えます。個別の変更は必ずテーマの関数の後に書きます。

??? failure "`ScaleAllSizes` を毎フレーム呼ぶ"
    今の値に掛けるので大きさが倍々に増えます。初期化のときと DPI が変わったときだけです。変わったときも元のスタイルを戻してから呼びます。

??? failure "`io.FontGlobalScale` で拡大して、文字がぼやける"
    旧版の話です。1.92 以降は `style.FontScaleMain` / `FontScaleDpi` を使います。

??? failure "背景が透けて見える"
    `ImGuiCol_WindowBg` のアルファ（4 つ目）が 1 未満です。または、`style.Alpha` を下げています。

??? failure "色の値を 0〜255 で書いている"
    `ImVec4` は 0.0〜1.0 の `float` です。`IM_COL32(r, g, b, a)` は 0〜255 の整数（`ImU32`）で、別の用途（描画リストなど）です。`PushStyleColor` はどちらも受け取りますが、書き方を混ぜると意図しない色になります。

??? failure "`PushStyleVar` の型を間違えてアサートする"
    `ImGuiStyleVar_FrameRounding` は `float` ですが `ImGuiStyleVar_FramePadding` は `ImVec2` です。一覧を見て型をそろえます。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 標準テーマは `StyleColorsDark` / `Light` / `Classic`。最初に 1 回呼びその後で個別に変える
    - [x] `ImGui::GetStyle()` で大きさ（`WindowRounding` など）と色（`Colors[ImGuiCol_*]`）を変える
    - [x] 一時的な変更は `PushStyleColor` / `PushStyleVar`。個数をそろえて `Pop` する
    - [x] ボタンは「通常・ホバー・押下」の 3 色セットで決める。ツリーや選択項目は `Header` の 3 色
    - [x] `ShowStyleEditor()` で見た目を探り値をコードに写す
    - [x] 高 DPI は `FontScaleDpi` と `ScaleAllSizes`（1 回だけ。元のスタイルから計算し直す）

## 関連ページ

- [Dear ImGui](index.md)
- [日本語フォントとアイコン](fonts.md)
- [レイアウトとウィンドウ](layout.md)
- [ウィジェット一覧](widgets.md)
- [ドッキングとビューポート](docking.md)
- [FAQ（つまずきの解決）](faq.md)
