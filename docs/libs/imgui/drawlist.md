---
title: ImDrawList と ImDrawData（独自の描画）
tags:
  - 外部ライブラリ
  - GUI
---

# ImDrawList と ImDrawData（独自の描画）

ImGui の標準の部品にはゲームのデバッグ画面で欲しいものが全部は揃っていません。ノブ、レーダー、HP バー、フレーム時間の折れ線、ミニマップ、ノードをつなぐ曲線などは自分で描くことになります。その描き手が `ImDrawList` です。ボタンもスライダーもウィンドウの枠も最後は `ImDrawList` に三角形として積まれフレームの終わりにバックエンドがまとめて GPU へ送ります。つまり `ImDrawList` は ImGui の描画の一番下にある層であり自分のコードから直接使える層でもあります。

このページは `ImDrawList` の関数を 1 つずつ説明して、描画の結果が `ImDrawData` と `ImDrawCmd` の形でバックエンドに渡る仕組みも説明します。

!!! tip "ポイント"
    描く先は 3 つあります。ウィンドウの中なら `GetWindowDrawList()`、全ウィンドウの背面なら `GetBackgroundDrawList()`、最前面なら `GetForegroundDrawList()` です。描いただけでは場所は確保されないので、レイアウトの中に置くときは `Dummy` か `InvisibleButton` で大きさを教えます。1.93 で線の位置の決め方が変わったので、古い記事のコードは見た目がずれることがあります。

!!! info "このページを読む前に"
    - [仕組みと最小のコード](basics.md)（1 フレームの流れ。`Render()` が描画データを作ります）
    - [レイアウトとウィンドウ](layout.md)（`GetCursorScreenPos` と `Dummy`）

基準は **Dear ImGui 1.93 以降**です。読んだのは `imgui.h`（版の表記は `1.93.2 WIP`）の `ImDrawList`・`ImDrawFlags_`・`ImDrawCmd`・`ImDrawVert`・`ImDrawData`・`ImDrawListSplitter` の宣言とコメント、`imgui_draw.cpp` の `AddText` と `PushClipRect` と `AddCallback`、公式 Wiki の「ImDrawList Vector Rendering Reference」と「Pixel Perfect Anti-aliased Rendering」です。Wiki の説明は 1.93.0 向けと書かれています。ここのコードはコンパイルして確かめていません。短い図形の見た目（ピクセル単位の違い）は、実際に動かしていないので公式の説明に従って書いています。Wiki にある別ページ「How Anti-aliased Polyline Rendering is Implemented」は読んでいません。

## 3 つの描画リストと座標 {#lists}

`ImDrawList` は 1 つの「描くものの束」です。ImGui はウィンドウごとに 1 つ持っていて、さらに全体の背面用と最前面用を持っています。

- `ImGui::GetWindowDrawList()`: 現在のウィンドウのリスト。ウィンドウと一緒にクリップされウィンドウの重なり順にも従います。ウィンドウの中にグラフやゲージを描くときの基本です。
- `ImGui::GetBackgroundDrawList()`: 最初に描かれるリスト。ImGui のすべてのウィンドウの奥に出ます。ゲームの画面の上に ImGui のウィンドウの下に何かを描きたいときに使います。
- `ImGui::GetForegroundDrawList()`: 最後に描かれるリスト。すべてのウィンドウの手前に出ます。クリックの位置のマーカーや 3D の物体の名前表示（ワールドからスクリーンに投影した位置に文字を出す）などのオーバーレイに使います。

座標はすべて**画面の座標（ピクセル）**で、左上が原点です。シングル ビューポートなら左上は `GetMainViewport()->Pos`（たいてい (0, 0)）、右下はその位置に `Size` を足した位置（たいてい `io.DisplaySize`）です。ウィンドウの中のカーソル位置を画面の座標で得る関数は `ImGui::GetCursorScreenPos()` で、ウィンドウ内の相対座標を返す `GetCursorPos()` とは別物です。描画リストに渡すのは必ず前者です。

また ImGui は描画リストに足したものを**間引きません**。画面の外の図形もすべて頂点として積まれます。ヘッダーのコメントも大量に描くなら自分で粗いカリング（画面に入るかどうかの判定）をするように書いています。10 万個のマーカーを無条件に `AddCircleFilled` すると、画面に見えない分まで頂点を作るので、フレーム時間が伸びます。

## 描いたら場所を確保する {#reserve}

描画リストに足したものは ImGui のレイアウトには何も影響しません。

```cpp
ImDrawList* dl = ImGui::GetWindowDrawList();             // 現在のウィンドウのリスト
ImVec2 p = ImGui::GetCursorScreenPos();                  // 次の部品が置かれる位置（画面座標）
dl->AddRectFilled(p, ImVec2(p.x + 120, p.y + 24),        // 青い帯
                  IM_COL32(60, 120, 200, 255), 4.0f);    // 4.0f は角の丸み（ピクセル）
dl->AddText(ImVec2(p.x + 6, p.y + 4), IM_COL32_WHITE, "HP 80/100");
ImGui::Dummy(ImVec2(120, 24));                           // 大きさ 120x24 の場所を確保して、カーソルを進める
```

最後の `Dummy` がないとカーソルは進まず次の部品は同じ場所に重なって出ます。ホバーやクリックを受け付けたいときは、`Dummy` の代わりに `InvisibleButton("##id", size)` で当たり判定を取り見た目だけを `ImDrawList` で描きます。

## 色：ImU32 {#color}

描画リストの色は `ImU32`（32 ビットの整数）です。`IM_COL32(R, G, B, A)` マクロが各 0 から 255 の値から作ります。`IM_COL32_WHITE` は不透明な白（`0xFFFFFFFF`）、`IM_COL32_BLACK` は不透明な黒、`IM_COL32_BLACK_TRANS` は透明な黒（`0x00000000`）です。値のビットの並びは既定では `0xAABBGGRR`（R が最下位）です。`0xFF8040` のように 16 進で色を書くと R と B が逆になるので、`IM_COL32` を使うか `ImColor` を経由します。

スタイルの色は `ImGui::GetColorU32(ImGuiCol_Text)` で `ImU32` にできます。0 から 1 の浮動小数の色は `ImGui::GetColorU32(ImVec4(r, g, b, a))` か `ColorConvertFloat4ToU32` で変換します。アルファが 0 の色は `AddText` などで描画自体が省かれます。

## 描画フラグ ImDrawFlags {#flags}

1.93 で描画リストの設定（`ImDrawListFlags`）と図形ごとのフラグ（`ImDrawFlags`）が、`ImDrawFlags` に 1 つにまとまりました。フラグは図形の関数の最後の引数に渡すものと `PushDrawFlag` でスコープごとに切り替えるもの（beta）があります。

### 角の丸み

`AddRect`・`AddRectFilled`・`PathRect`・`AddImageRounded` で使います。`rounding` が 0 より大きいときフラグを何も指定しなければ**全部の角**が丸くなります。一部の角だけにしたいときに次を使います。

- `ImDrawFlags_RoundTopLeft`・`RoundTopRight`・`RoundBottomLeft`・`RoundBottomRight`: その 1 つの角だけ。OR で組み合わせられます。
- `ImDrawFlags_RoundTop`・`RoundBottom`・`RoundLeft`・`RoundRight`: 2 つの角の組み合わせ。
- `ImDrawFlags_RoundAll`: 4 つの角。`rounding > 0` のときの既定です。
- `ImDrawFlags_RoundNone`: `rounding > 0` でも丸めません。**値は 0 ではありません**。何も指定しないことと同じではない点に注意します。

1.93.0 で名前が `RoundCornersXxx` から `RoundXxx` に変わりました（古い名前は `IMGUI_DISABLE_OBSOLETE_FUNCTIONS` を定義しない限り使えます）。丸みの値は矩形の大きさに収まるよう自動で制限されます。

```cpp
// 上の 2 つの角だけを丸める（タブのような形）
dl->AddRectFilled(min, max, col, 6.0f, ImDrawFlags_RoundTop);
```

### 線の位置：StrokeXxx {#stroke-position}

1.93.0 での最大の変更点です。線（ストローク）を図形の輪郭に対して**どちら側に太らせるか**を決めます。Wiki の言葉では「内側は経路の進行方向の右側」です。時計回りに描いた閉じた図形なら右側が図形の内側になります。

- `ImDrawFlags_StrokeInside`: 輪郭の内側に太らせる。閉じた図形（`AddRect`・`AddCircle`・`AddTriangle` など）と `AddLineH`・`AddLineV` の既定です。
- `ImDrawFlags_StrokeCenter`: 輪郭の中央に両側へ均等に太らせる。経路（`AddLine`・`AddPolyline`・`PathStroke`・ベジェ曲線）の既定です。
- `ImDrawFlags_StrokeCenterBiased`: 両側に太らせるが太さの半分（切り捨て）が外側、残りが内側になる。軸に沿った図形（`AddLineH`・`AddLineV`・`AddRect`）で、奇数の太さの線もくっきり出したいときに使います。ヘッダーは「アニメーションには向かない」と書いています。
- `ImDrawFlags_StrokeOutside`: 輪郭の外側に太らせる。
- `ImDrawFlags_StrokeLegacy`: 1.93.0 より前の位置の決め方に戻す。`JoinMiter` を有効にして `AALineEnds` を無効にします（全部のビットが立っている必要があります）。

内側に太らせると座標をピクセルの整数にそろえて、太さも整数にしたとき**どんな太さでもくっきり**します。矩形の枠が隣の部品にはみ出さないので、UI の部品を並べるときにも都合が良いと Wiki は説明しています。

### 線の端と角

- `ImDrawFlags_Closed`: `AddPolyline` と `PathStroke` で最後の点と最初の点をつないで閉じる。閉じたときはつなぎ目の角も正しく処理されます。1.92.8 より前は `Closed` の値が 1 に固定されていて、`true` を渡す書き方が通りましたが、今は値が違うので `true` や `1` を渡してはいけません。
- `ImDrawFlags_JoinMiter`: 角の処理を先の尖った角（マイター）だけにして速くする。90 度より鋭い角がない形（矩形や丸い角）に使います。鋭い角を斜めに削る安全処理が省かれるので、鋭い角では長いトゲが出ます。
- `ImDrawFlags_CapSquare`: 開いた線の両端を太さの半分だけ延ばす。ウィジェットを様々な大きさで描くときに役立ちます。

### アンチエイリアス

- `ImDrawFlags_AAFill`: 塗りつぶし図形の縁のアンチエイリアス。
- `ImDrawFlags_AALines`: 線と枠のアンチエイリアス。
- `ImDrawFlags_AALineEnds`: 線の**端**のアンチエイリアス。`AALines` も必要です。太い線や複数の線が続くときの継ぎ目に有効です。やや重くなります。

これらは `ImGuiStyle` の `AntiAliasedFill`・`AntiAliasedLines`・`AntiAliasedLineEnds` の設定が、フレームの始めに全部のリストに反映されたものです。個別の図形の関数に直接指定する機会はまれです。「スタイルで無効にしてあるが、この 1 つだけ有効にしたい」ときくらいです。

### その他

- `ImDrawFlags_TextNoPixelSnap`: `AddText` の位置をピクセルの境界にそろえる処理を止める。文字をなめらかに動かしたいときに使います（既定は止めない）。
- `ImDrawFlags_UseTexForRoundCorners`: 丸い角や円を線ではなく**テクスチャで**描く（速い）。フォントのアトラスに `ImFontAtlasFlags_NoBakedRoundCorners` が指定されていない限り既定で有効です。
- `ImDrawFlags_UseVtxOffset`: 1 つのメッシュが 6 万 5 千頂点を超えても、16 ビットのインデックスのまま済ませるために `VtxOffset` を使う。バックエンドが `ImGuiBackendFlags_RendererHasVtxOffset` を立てていれば既定で有効です。

### 旧 ImDrawListFlags との対応

1.93.0 より前のコードは次のように読み替えます。古い名前は `ImDrawListFlags_` として残っています。`ImDrawListFlags_AntiAliasedLines` は `ImDrawFlags_AALines`、`AntiAliasedFill` は `AAFill`、`AllowVtxOffset` は `UseVtxOffset`、`TextNoPixelSnap` は同じ名前です。`AntiAliasedLinesUseTex` は 1.93 以降は常にテクスチャを使うので、効果がありません。

## 図形を描く関数 {#shapes}

この節の関数はすべて `ImDrawList` のメンバーです。`p_min` と `p_max` は矩形の左上と右下です。塗りつぶす図形は**時計回り**の頂点順で描きます。アンチエイリアスの縁取りがその向きを前提にしているからです。反時計回りだと縁が内側にできます（ヘッダーのコメント）。

### 線 {#lines}

```cpp
void AddLine (const ImVec2& p1, const ImVec2& p2, ImU32 col, float thickness = 1.0f, ImDrawFlags flags = 0);
void AddLineH(float min_x, float max_x, float y, ImU32 col, float thickness = 1.0f, ImDrawFlags flags = 0);
void AddLineV(float x, float min_y, float max_y, ImU32 col, float thickness = 1.0f, ImDrawFlags flags = 0);
```

`AddLine` は 2 点を結ぶ線です。1.93.0 の前は端点に 0.5 ピクセルのずらしが入っていて、ピクセルの中心を指定したように見えました。今は**ずらしがなく**、線は座標を中心に太ります。そのため、整数の座標に太さ 1 の線を引くと半ピクセルずつ 2 つのピクセルにまたがって、ぼやけます。

水平線と垂直線には `AddLineH` と `AddLineV` を使います。既定の線の位置が `StrokeInside` なので、`AddLineH(x1, x2, y, col)` の線は y を上の辺として、その下に太ります。座標と太さが整数のときは頂点を最小限にする速い経路が使われます。古い `AddLine({x1, y}, {x2, y}, col)` は `AddLineH(x1, x2, y, col)` に書き換えるのが、Wiki の勧める移行です。

つながった線を複数の `AddLine` で描くと角の継ぎ目に隙間や重なりができます。半透明の色では重なりが濃く見えます。つながった線は次の `AddPolyline` か `PathStroke` で 1 本の経路として描きます。

### 四角 {#rects}

```cpp
void AddRect(const ImVec2& p_min, const ImVec2& p_max, ImU32 col, float rounding = 0.0f, float thickness = 1.0f, ImDrawFlags flags = 0);
void AddRectFilled(const ImVec2& p_min, const ImVec2& p_max, ImU32 col, float rounding = 0.0f, ImDrawFlags flags = 0);
void AddRectFilledMultiColor(const ImVec2& p_min, const ImVec2& p_max,
                             ImU32 col_upr_left, ImU32 col_upr_right, ImU32 col_bot_right, ImU32 col_bot_left);
```

`AddRect` は枠だけ `AddRectFilled` は塗りつぶしです。`AddRectFilledMultiColor` は 4 つの角に別々の色を指定する矩形で、色の間は線形に補間されるので、グラデーションに使えます。丸みとアンチエイリアスは付きません。

**1.92.8 で `AddRect` の最後の 2 つの引数の順が変わりました。** 以前は `(…, rounding, flags, thickness)`、今は `(…, rounding, thickness, flags)` です。古い書き方 `AddRect(a, b, col, 4.0f, ImDrawFlags_None, 2.0f)` は `IMGUI_DISABLE_OBSOLETE_FUNCTIONS` を定義しないとコンパイルが通り読み替えられます。定義すると削除された関数になってエラーになります。`AddPolyline` と `PathStroke` も同じ入れ替えで、それぞれ `(…, thickness, flags)` です。最後が `flags` の関数に整数の太さを渡すと値を取り違えるので、バインディングなどの型の検査がない言語では、実行時の assert で知らされます。

`AddRect` の既定の線の位置は `StrokeInside` です。太さが矩形の内側を全部覆うほど大きいときは、塗りつぶしにして描かれます。丸みは矩形に収まるよう自動で制限されます。座標と太さが整数で丸みが小さな整数なら速い経路が使われます。

`AddRectFilled` は 1.93.0 の前は角が丸くない矩形をアンチエイリアスなしで描いていました。今は整数でない座標の矩形はアンチエイリアスがかかります。整数の座標ならこれまでと同じ見た目の速い経路です。

### 円・楕円・正多角形 {#circles}

```cpp
void AddCircle(const ImVec2& center, float radius, ImU32 col, int num_segments = 0, float thickness = 1.0f, ImDrawFlags flags = 0);
void AddCircleFilled(const ImVec2& center, float radius, ImU32 col, int num_segments = 0);
void AddEllipse(const ImVec2& center, const ImVec2& radius, ImU32 col, float rot = 0.0f, int num_segments = 0, float thickness = 1.0f, ImDrawFlags flags = 0);
void AddEllipseFilled(const ImVec2& center, const ImVec2& radius, ImU32 col, float rot = 0.0f, int num_segments = 0);
void AddNgon(const ImVec2& center, float radius, ImU32 col, int num_segments, float thickness = 1.0f, ImDrawFlags flags = 0);
void AddNgonFilled(const ImVec2& center, float radius, ImU32 col, int num_segments);
```

円の分割数 `num_segments` は 0 にすると、半径から自動で決まります（ヘッダーは自動を推奨し、1.77 より前は既定が 12 だったと書いています）。自動の細かさを決めるのは `ImGuiStyle::CircleTessellationMaxError`（ピクセル単位の許容誤差）です。小さくすると円がなめらかになり頂点が増えます。ただし 1.93 では角丸の矩形や円は、既定でテクスチャを使って描くので（`UseTexForRoundCorners`）、誤差の設定の効く場面は限られます。

**正確な辺の数が欲しいときは `AddNgon` と `AddNgonFilled`** を使います。六角形なら `num_segments` を 6 にします。`radius` は外接円の半径です。`AddNgon` の `num_segments` には既定値がありません。

`AddEllipse` の `radius` は x と y の半径を持つ `ImVec2` で、`rot` は回転（ラジアン）です。1.90.5 より前の「x の半径、y の半径を別の引数にする」書き方は、廃止されました。1.93.0 で楕円の枠の既定の位置が中央から内側に変わりました。これは他の閉じた図形と合わせるためで、細い楕円では見た目が小さくなることがあります。昔の見た目にするには `ImDrawFlags_StrokeCenter` を渡します。楕円の枠は太さが楕円の大きさに近いような変な入力に他の図形ほど強くありません。

### 三角形と四角形 {#polys}

```cpp
void AddTriangle(const ImVec2& p1, const ImVec2& p2, const ImVec2& p3, ImU32 col, float thickness = 1.0f, ImDrawFlags flags = 0);
void AddTriangleFilled(const ImVec2& p1, const ImVec2& p2, const ImVec2& p3, ImU32 col);
void AddQuad(const ImVec2& p1, const ImVec2& p2, const ImVec2& p3, const ImVec2& p4, ImU32 col, float thickness = 1.0f, ImDrawFlags flags = 0);
void AddQuadFilled(const ImVec2& p1, const ImVec2& p2, const ImVec2& p3, const ImVec2& p4, ImU32 col);
```

任意の 3 点・4 点の図形です。枠の既定は `StrokeInside` です。四角形は自己交差してはいけません。内部では枠は `AddPolyline`、塗りは `AddConvexPolyFilled` を呼びます。したがって**凸**でない四角形の塗りは正しく描けません。

### 多角形 {#polyline}

```cpp
void AddPolyline(const ImVec2* points, int num_points, ImU32 col, float thickness, ImDrawFlags flags = 0);
void AddConvexPolyFilled(const ImVec2* points, int num_points, ImU32 col, ImDrawFlags flags = 0);
void AddConcavePolyFilled(const ImVec2* points, int num_points, ImU32 col);
```

`AddPolyline` は折れ線です。グラフの波形や手描きの軌跡に向いています。`flags` に `ImDrawFlags_Closed` を渡すと閉じた多角形になります。既定の線の位置は `StrokeCenter` です。角では先を尖らせたマイターで太さを一定に保ち角が鋭すぎるときは斜めに削って、長いトゲを防ぎます。1.93.0 の前は頂点ごとの法線に沿って太らせていたので、鋭い角で線が細く見えていました。今は一定です。線の太さの上限は 32（`IM_DRAWLIST_TEX_LINES_WIDTH_MAX`）で、それを超えるとぼやけ始めます。

`AddConvexPolyFilled` は凸多角形を塗ります。頂点は**時計回り**で自己交差がないことが条件です。縁に 1 ピクセル幅のぼかしの帯を足すので、1 ピクセルより細い長細い多角形はうまく描けません。

`AddConcavePolyFilled` は凹んだ多角形も塗れますが、計算量が `O(N^2)` です。ヘッダーは「便宜のために用意したもので、ライブラリ本体は使っていない」と書いています。穴のある多角形や自己交差のある多角形は扱えません（単純な多角形のみ）。

### ベジェ曲線 {#bezier}

```cpp
void AddBezierCubic(const ImVec2& p1, const ImVec2& p2, const ImVec2& p3, const ImVec2& p4, ImU32 col, float thickness, int num_segments = 0, ImDrawFlags flags = 0);
void AddBezierQuadratic(const ImVec2& p1, const ImVec2& p2, const ImVec2& p3, ImU32 col, float thickness, int num_segments = 0, ImDrawFlags flags = 0);
```

3 次ベジェ（制御点 4 つ）と 2 次ベジェ（制御点 3 つ）です。`num_segments` が 0 のときは `ImGuiStyle::CurveTessellationMaxError`（ピクセルの許容誤差）から、曲がり具合に応じて分割数が決まります。`thickness` には既定値がなく必ず渡します。ノード エディターの配線のように 2 つのピンを結ぶ曲線に使えます。既定の線の位置は `StrokeCenter` です。

### 画像 {#images}

```cpp
void AddImage(ImTextureRef tex_ref, const ImVec2& p_min, const ImVec2& p_max,
              const ImVec2& uv_min = ImVec2(0, 0), const ImVec2& uv_max = ImVec2(1, 1), ImU32 col = IM_COL32_WHITE);
void AddImageQuad(ImTextureRef tex_ref, const ImVec2& p1, const ImVec2& p2, const ImVec2& p3, const ImVec2& p4,
                  const ImVec2& uv1 = ImVec2(0, 0), const ImVec2& uv2 = ImVec2(1, 0),
                  const ImVec2& uv3 = ImVec2(1, 1), const ImVec2& uv4 = ImVec2(0, 1), ImU32 col = IM_COL32_WHITE);
void AddImageRounded(ImTextureRef tex_ref, const ImVec2& p_min, const ImVec2& p_max,
                     const ImVec2& uv_min, const ImVec2& uv_max, ImU32 col, float rounding, ImDrawFlags flags = 0);
```

テクスチャを貼った矩形（`AddImage`）、任意の四角形（`AddImageQuad`）、角丸の矩形（`AddImageRounded`）です。`ImTextureRef` の意味とレンダー ターゲットを渡す方法は [テクスチャと画像](textures.md) に書いています。`uv_min` と `uv_max` は 0 から 1 の正規化したテクスチャ座標で、(0, 0) から (1, 1) なら画像全体になります。`col` は画像に掛けられる色で白なら元の色のままです。`AddImage` と `AddImageQuad` はアンチエイリアスなしで描きます。`AddImageQuad` の点は反時計回りで自己交差がないことが条件です（Wiki）。

### 文字 {#text}

```cpp
void AddText(const ImVec2& pos, ImU32 col, const char* text_begin, const char* text_end = nullptr);
void AddText(ImFont* font, float font_size, const ImVec2& pos, ImU32 col,
             const char* text_begin, const char* text_end = nullptr,
             float wrap_width = 0.0f, const ImVec4* cpu_fine_clip_rect = nullptr);
```

`pos` は文字列の**左上**です。1 つ目は現在のフォントと大きさで描きます。2 つ目はフォントと大きさを指定できます。`imgui_draw.cpp` の実装では `font` が `nullptr` なら現在のフォント、`font_size` が 0 なら現在の大きさを使います。`text_end` を渡すと NUL で終わっていない文字列の一部だけを描けます。`wrap_width` を正にするとその幅で折り返します。`cpu_fine_clip_rect` は描画リストのクリップ矩形より細かいクリップ矩形を CPU 側で適用します。

文字の色のアルファが 0 だと何もせずに戻ります。位置は既定でピクセルの境界にそろえられます。`ImDrawFlags_TextNoPixelSnap` を使うと外せます。書式つきの文字列が欲しいときは自分で `std::format` や `snprintf` で作った文字列を渡します（`AddText` には `printf` 形式の版がありません）。文字列の幅や高さは `ImGui::CalcTextSize(text)` で調べます。

## 経路（パス）の API {#path}

線を 1 本ずつ足すより**点を足していき最後に 1 回描く**ほうが、角の継ぎ目が正しくなります。それが経路の API です。

```cpp
void PathClear();                                                            // 経路を空にする
void PathLineTo(const ImVec2& pos);                                          // 点を足す
void PathLineToMergeDuplicate(const ImVec2& pos);                            // 直前と同じ点なら足さない
void PathArcTo(const ImVec2& center, float radius, float a_min, float a_max, int num_segments = 0);
void PathArcToFast(const ImVec2& center, float radius, int a_min_of_12, int a_max_of_12);
void PathEllipticalArcTo(const ImVec2& center, const ImVec2& radius, float rot, float a_min, float a_max, int num_segments = 0);
void PathBezierCubicCurveTo(const ImVec2& p2, const ImVec2& p3, const ImVec2& p4, int num_segments = 0);
void PathBezierQuadraticCurveTo(const ImVec2& p2, const ImVec2& p3, int num_segments = 0);
void PathRect(const ImVec2& rect_min, const ImVec2& rect_max, float rounding = 0.0f, ImDrawFlags flags = 0);
void PathStroke(ImU32 col, float thickness = 1.0f, ImDrawFlags flags = 0);   // 線として描いて、経路を空にする
void PathFillConvex(ImU32 col, ImDrawFlags flags = 0);                        // 凸の塗りとして描いて、経路を空にする
void PathFillConcave(ImU32 col);                                              // 凹の塗りとして描いて、経路を空にする
```

円弧は `PathArcTo` です。角度の単位は**ラジアン**で、0 は 3 時の方向、正の向きは時計回り（画面の下向きが y の正だからです）です。`PathArcToFast` は事前に計算した 12 分割の角度（30 度刻み。`a_min_of_12` と `a_max_of_12` は 0 から 12 の整数）を使う高速版で、`sin` と `cos` を呼びません。分割数は半径から自動で決まります。

ベジェの 2 つの関数は**経路の最後の点**を始点に使います。`PathLineTo` で始点を置いてから呼びます。`PathRect` は丸みつきの矩形の経路を作ります。

`PathStroke`・`PathFillConvex`・`PathFillConcave` を呼ぶと経路が描かれて、**空になります**。呼ばないまま次の経路を作り始めると、前の点が残っておかしな図形になります。

塗りつぶしの経路では**時計回り**にします。ヘッダーの例は `PathArcTo(center, radius, PI * -0.5f, PI)` は正しく `PathArcTo(center, radius, PI, PI * -0.5f)` はアンチエイリアスの縁が内側にできて、後ろに `PathFillConvex` を続けるとおかしくなるというものです。

```cpp
// 角丸の矩形を、経路で描いて閉じる（PathRect の例）
dl->PathClear();
dl->PathRect(min, max, 6.0f);                         // 角丸の矩形
dl->PathStroke(IM_COL32(255, 255, 255, 255), 2.0f, ImDrawFlags_Closed);
```

```cpp
// 扇形（HP のリング、ミニマップの視界など）を塗る
const float kPi = 3.14159265f;
dl->PathClear();
dl->PathLineTo(center);                                          // 扇の要
dl->PathArcTo(center, radius, -kPi * 0.25f, kPi * 0.25f);       // -45 度から +45 度（3 時が 0、時計回りが正）
dl->PathFillConvex(IM_COL32(80, 200, 120, 160));                // 凸の扇なので Convex でよい（180 度を超えると凹になる）
```

## クリップ {#clip}

```cpp
void PushClipRect(const ImVec2& clip_rect_min, const ImVec2& clip_rect_max, bool intersect_with_current_clip_rect = false);
void PushClipRectFullScreen();
void PopClipRect();
ImVec2 GetClipRectMin() const;
ImVec2 GetClipRectMax() const;
```

描画リストのクリップは GPU のシザー矩形に使う描画の範囲の制限です。`ImDrawList::PushClipRect` は**描画だけ**を制限します。部品のホバー判定やレイアウトには影響しません。ヘッダーのコメントも判定まで含めて制限したいときは、高水準の `ImGui::PushClipRect()` を使うよう書いています。`intersect_with_current_clip_rect` が `true` ならいまのクリップ矩形との共通部分を使い `false`（既定）なら指定した矩形をそのまま使います。現在の範囲より外に出したい矩形を指定するときは、`false` を使います。

```cpp
dl->PushClipRect(p, ImVec2(p.x + 100, p.y + 20), true);        // この範囲の外は描かれない。true で現在の範囲との共通部分
dl->AddText(p, IM_COL32_WHITE, "とても長くて枠に収まらない文字列");
dl->PopClipRect();                                               // Push と必ず対にする
```

## テクスチャのスタック {#texture-stack}

`PushTexture(ImTextureRef)` と `PopTexture()` はこれから描く図形の既定のテクスチャを切り替えます。1.92 で `PushTextureID` と `PopTextureID` から改名されました（古い名前は、互換のために残っています）。通常は、`AddImage` に直接渡すほうが簡単でこれを使うのは、自作の頂点の列（`PrimWriteVtx` など）を特定のテクスチャで描くときです。

## コールバックと描画コマンドの分割 {#callback}

```cpp
void AddCallback(ImDrawCallback callback, void* userdata = nullptr, size_t userdata_size = 0);
void AddDrawCmd();
```

`AddCallback` は描画の途中に**バックエンドが呼ぶ関数**を差し込みます。サンプラーの切り替えやブレンドの変更、独自のシェーダーでの描画に使います。コールバックの型は `void (*)(const ImDrawList* parent_list, const ImDrawCmd* cmd)` です。

`userdata_size` の値で `userdata` の扱いが変わります。ヘッダーが強調している点です。

- `userdata_size == 0`: `userdata` のポインターを**そのまま**保存します。描画時に `cmd->UserCallbackData` でそのままのポインターが得られます。自分の構造体を指していれば描画のときまでそれが生きている必要があります。
- `userdata_size > 0`: `userdata` が指す `userdata_size` バイトを描画リストの内部のバッファに**コピー**します。`cmd->UserCallbackData` はそのコピーを指します。`UserCallbackDataSize` で大きさが分かります。この形式は 1.91.4（2024 年 10 月）で追加されました。一時変数の値を渡すときに安全です。

ImGui は標準のコールバックを `ImGui::GetPlatformIO()` に用意しています。バックエンドが対応しているものだけが設定されます。

- `DrawCallback_ResetRenderState`: 描画状態を ImGui の既定に戻す。自作のコールバックで状態を変えたあとに続けて足します。
- `DrawCallback_SetSamplerLinear`: サンプラーを線形補間にする。
- `DrawCallback_SetSamplerNearest`: サンプラーを最近傍にする。ドット絵をくっきり出したいときに使います。
- `DrawCallback_SetSamplerFromTex`: テクスチャに結びついたサンプラーを使う。OpenGL と SDL のレンダラーなど一部のバックエンドだけの機能です。

古い `ImDrawCallback_ResetRenderState`（値が -8 のマクロ）は 1.92.8 で廃止予定になりました。新しいコードでは `GetPlatformIO().DrawCallback_ResetRenderState` を使います。バックエンドの描画関数の中ではコールバックの比較にもその値を使います（[バックエンドと例](backends.md#render-draw-data)）。

`AddDrawCmd` は**新しい描画コマンドを強制的に作ります**。ImGui は同じクリップ矩形・同じテクスチャの図形を 1 回の描画呼び出しにまとめます。前後の描画に順序の依存（ブレンドなど）があって、まとめられては困るときに使います。普通は使いません。

## チャンネル：描く順番を入れ替える {#channels}

```cpp
void ChannelsSplit(int count);
void ChannelsSetCurrent(int n);
void ChannelsMerge();
```

描画リストを複数の**層**に分けて、あとから描いた層を手前や奥に出せるようにします。たとえば、ノードの背景を先に描く前に内容を先に描きたいが、背景を奥にしたいときです。`ChannelsSplit(2)` で 2 層にして `ChannelsSetCurrent(1)` で前景を描き `ChannelsSetCurrent(0)` で背景を描き `ChannelsMerge()` で 1 つにつなぎます。層を使うとクリップ矩形が頻繁に変わる描画も層ごとにまとめて描けるので、描画呼び出しを減らせます。ImGui 自身もテーブルと列で使っています。

ヘッダーはこの API を「`ImDrawList` に置くべきでなかった」と書いて、**自分の `ImDrawListSplitter` を持つ**ほうを勧めています。`ChannelsXxx` では分割の上に別の分割を重ねられない（入れ子にできない）からです。`ImDrawListSplitter` は `Split(draw_list, count)`・`SetCurrentChannel(draw_list, idx)`・`Merge(draw_list)`・`Clear()`・`ClearFreeMemory()` を持つ構造体で、自分のクラスのメンバーとして保持すれば、毎フレームの確保を避けられます。

```cpp
ImDrawListSplitter splitter;                       // 自分のクラスのメンバーにして持ち続ける（毎フレーム作らない）

splitter.Split(dl, 2);                             // 層 0 と層 1 に分ける
splitter.SetCurrentChannel(dl, 1);                 // 層 1（手前）に、内容を描く
dl->AddText(p, IM_COL32_WHITE, "ノードの中身");
splitter.SetCurrentChannel(dl, 0);                 // 層 0（奥）に、背景を描く
dl->AddRectFilled(p, q, IM_COL32(40, 40, 40, 255), 4.0f);
splitter.Merge(dl);                                // 1 つにつなぐ。必ず呼ぶ
```

## 低レベルの頂点の書き込み {#prim}

`ImDrawList` に用意された図形を使わず三角形を自分で積むこともできます。

```cpp
void PrimReserve(int idx_count, int vtx_count);   // あとで書く分のインデックス数と頂点数を、先に確保する
void PrimUnreserve(int idx_count, int vtx_count); // 確保しすぎた分を返す
void PrimRect(const ImVec2& a, const ImVec2& b, ImU32 col);                    // 軸に沿った矩形（三角形 2 つ）
void PrimRectUV(const ImVec2& a, const ImVec2& b, const ImVec2& uv_a, const ImVec2& uv_b, ImU32 col);
void PrimQuadUV(a, b, c, d, uv_a, uv_b, uv_c, uv_d, ImU32 col);
void PrimWriteVtx(const ImVec2& pos, const ImVec2& uv, ImU32 col);             // 頂点を 1 つ書く
void PrimWriteIdx(ImDrawIdx idx);                                              // インデックスを 1 つ書く
void PrimVtx(const ImVec2& pos, const ImVec2& uv, ImU32 col);                  // インデックスつきで頂点を書く
```

使う前に必ず `PrimReserve` で書き込む数を確保します。確保なしに `PrimWriteVtx` を呼ぶと確保していない領域へ書いて壊れます。頂点を書くときの `uv` は単色で塗りたいならアトラスの白い 1 ピクセルの座標を使います（`PrimRect` は内部で、描画リストの共有データが持つ `TexUvWhitePixel` をその座標に使っています）。実際にここを使う機会は少なく、独自の形のメッシュ（円グラフの 1 枚ずつ色を変える扇など）を図形の関数よりも少ない頂点で描くときに限られます。

## ImDrawData：1 フレームの全部の描画 {#drawdata}

`ImGui::Render()` の結果は `ImGui::GetDrawData()` で得られる `ImDrawData` に入ります。バックエンドはこれを受け取って描きます。自分でバックエンドを書くときと描画のあとにフックしたいときに読みます。

- `Valid`: `Render()` のあとから次の `NewFrame()` まで有効です。
- `CmdLists`: 描く `ImDrawList*` の配列（`ImVector`）。リストの持ち主は ImGui のコンテキストで、ここは指しているだけです。1.92.9 で `CmdListsCount` が廃止され `CmdLists.Size` を使います。
- `TotalVtxCount` と `TotalIdxCount`: 全リストの頂点数とインデックス数の合計。描画のバッファを用意するときの大きさの目安になります。
- `DisplayPos` と `DisplaySize`: 描く範囲の左上と大きさ。正射影の行列の範囲になります。メイン ビューポートでは `GetMainViewport()` の `Pos` と `Size` と同じで、`io.DisplaySize` と一致します。マルチビューポートではウィンドウごとに違う値になります。
- `FramebufferScale`: `DisplaySize` の 1 単位が、何ピクセルか。普通の画面では (1, 1)、macOS の Retina では (2, 2) です。
- `OwnerViewport`: この描画データを持つビューポート。
- `Textures`: 更新すべきテクスチャの一覧（1.92 以降）。大抵は全部の `ImDrawData` で共有された 1 つのテクスチャだけの配列で、更新が要らなければなにもしません。自分でテクスチャを更新したいときは `nullptr` にもできます。
- `FrameCount`: 描画データを作ったコンテキストのフレーム数。主にデバッグ用です。

3 つの補助関数があります。`Clear()` は空にします。`AddDrawList(ImDrawList*)` は外部で作った描画リストを `ImDrawData` に足します。`ScaleClipRects(fb_scale)` は各コマンドのクリップ矩形を `fb_scale` で拡大します。最終的な出力のバッファが ImGui の想定と違う倍率のときに使います。`DeIndexAllBuffers()` は全バッファをインデックスなしの形（三角形のリスト）に変換します。インデックスつきの描画ができない環境のための関数で、遅いのでインデックスの描画ができるなら使いません。

## ImDrawList の中身：ImDrawCmd と ImDrawVert {#cmd}

1 つの `ImDrawList` の中身は 3 つの配列です。`VtxBuffer`（頂点）、`IdxBuffer`（インデックス。型 `ImDrawIdx` は既定で 16 ビット）、`CmdBuffer`（描画コマンド）です。

`ImDrawVert` は 1 頂点で `pos`（`ImVec2`。画面の座標）、`uv`（`ImVec2`。テクスチャ座標）、`col`（`ImU32`。色）の 20 バイトです。頂点の並びを自分のエンジンに合わせたいときは、`imconfig.h` で `IMGUI_OVERRIDE_DRAWVERT_STRUCT_LAYOUT` を定義して構造体を置き換えます。ただし ImGui は追加したフィールドを初期化しないので、描画のときに自分で消すか無視する必要があります。

`ImDrawCmd` は 1 つの描画コマンドで、たいてい GPU の描画呼び出し 1 回に当たります（コールバックを除く）。

- `ClipRect`（`ImVec4`）: クリップ矩形 `(x1, y1, x2, y2)`。`ImDrawData::DisplayPos` を引くとビューポート内の座標になります。
- `TexRef`（`ImTextureRef`）: 使うテクスチャ。実際の `ImTextureID` は `GetTexID()` で得ます。1.92 で `TextureId` というフィールドは消えたので、**`GetTexID()` を呼ぶ形**に直します。
- `VtxOffset`: 頂点バッファの読み始めの位置。`ImGuiBackendFlags_RendererHasVtxOffset` が立っていれば常に 0、立っていなければ 16 ビットのインデックスで大きなメッシュを描くために 0 でない値が入ります。
- `IdxOffset`: インデックスバッファの読み始めの位置。
- `ElemCount`: インデックスの数（3 の倍数）。三角形の描画の要素数です。
- `UserCallback`・`UserCallbackData`・`UserCallbackDataSize`: コールバックの関数と引数。`UserCallback` が `nullptr` でないときは三角形を描かずに関数を呼びます。

バックエンドの描画ループはこの順に処理します。コマンドごとに `UserCallback` があれば呼びなければクリップ矩形をシザーに設定して、`ElemCount` 個のインデックスを `IdxOffset` と `VtxOffset` から描きます。詳しい手順と全体の流れは[バックエンドと例](backends.md#render-draw-data) と [DirectX 12 のバックエンド](dx12.md) にあります。

## 見た目を決めるスタイルの設定 {#style}

線の質は `ImGuiStyle` の次の項目で決まります（[スタイルとテーマ](style.md)）。`AntiAliasedLines`・`AntiAliasedLineEnds`・`AntiAliasedFill` はアンチエイリアスの有無で、フレームの始めに全リストのフラグへ反映されます。`CurveTessellationMaxError` と `CircleTessellationMaxError` は曲線と円の分割の許容誤差（ピクセル）です。1.93.0 で古い `CurveTessellationTol`（許容誤差の 2 乗）は、`CurveTessellationMaxError` に変わりました。`AntiAliasedLinesUseTex` は廃止されています。

見た目が 1.93 の前後で違って見える原因を切り分けたいときは、`io.ConfigDebugDrawListDefaultsToStrokeLegacy = true` を設定するとすべての描画リストが、1.93.0 より前の線の位置の決め方になります（[ImGui 自身のデバッグ ツール](debug-tools.md)）。

## 完成形：自作のゲージとノブ {#full-example}

ここまでの関数を組み合わせた例です。`InvisibleButton` で当たり判定を取り見た目だけを `ImDrawList` で描きます。コンパイルして確かめていません。

```cpp
#include <algorithm>
#include <cmath>

#include <imgui.h>

// 値を上下ドラッグで変えるノブ。戻り値は、このフレームに値が変わったか。
bool Knob(const char* label, float* value, float min_v, float max_v) {
  ImGui::PushID(label);                                     // 同じ見た目の部品を並べても ID が衝突しない

  const float radius = 22.0f;                               // ノブの半径（ピクセル）
  ImVec2 pos = ImGui::GetCursorScreenPos();                 // 左上（画面座標）
  ImGui::InvisibleButton("##knob", ImVec2(radius * 2, radius * 2));  // 当たり判定とレイアウトの場所の確保を兼ねる

  bool changed = false;
  if (ImGui::IsItemActive()) {                              // ドラッグ中
    // 上に動かすと増える。マウスの 1 ピクセルあたり、範囲の 1% だけ動かす（感度の一例）
    float delta = -ImGui::GetIO().MouseDelta.y * (max_v - min_v) * 0.01f;
    *value = std::clamp(*value + delta, min_v, max_v);      // 範囲の外へ出さない
    changed = true;
  }

  float t = (*value - min_v) / (max_v - min_v);             // 0 から 1 に正規化
  // 針の角度（ラジアン）。3 時を 0、時計回りが正。-225 度から +45 度まで 270 度の範囲を振る
  const float kPi = 3.14159265f;
  float angle = (-225.0f + t * 270.0f) * kPi / 180.0f;

  ImDrawList* dl = ImGui::GetWindowDrawList();
  ImVec2 center(pos.x + radius, pos.y + radius);
  ImU32 frame = ImGui::GetColorU32(ImGui::IsItemHovered() ? ImGuiCol_FrameBgHovered : ImGuiCol_FrameBg);

  dl->AddCircleFilled(center, radius, frame);                // 台座。分割数は自動（0）
  dl->AddCircle(center, radius, ImGui::GetColorU32(ImGuiCol_Border), 0, 1.0f);  // 縁。既定で内側に 1 ピクセル
  // 値の範囲を示す円弧。経路の API で描く（開いた線なので、PathStroke に Closed は付けない）
  dl->PathArcTo(center, radius * 0.8f, -225.0f * kPi / 180.0f, angle);
  dl->PathStroke(ImGui::GetColorU32(ImGuiCol_SliderGrab), 3.0f);
  // 針。中心から、半径の 0.7 倍の位置まで
  ImVec2 tip(center.x + std::cos(angle) * radius * 0.7f, center.y + std::sin(angle) * radius * 0.7f);
  dl->AddLine(center, tip, ImGui::GetColorU32(ImGuiCol_Text), 2.0f);

  ImGui::PopID();
  return changed;
}
```

円弧を `PathArcTo` で描くとき始まりの角度より終わりの角度が小さいと弧が描かれません（`a_min` から `a_max` へ、時計回りに進む向きです）。`t` が 0 のときは始点と終点が同じで、点だけが残ります。

## 画面の上に重ねる：ワールドの名前表示 {#overlay}

敵の頭上に名前を出すように 3D の位置をスクリーンへ投影して、最前面の描画リストに文字を描く例です。投影は自分のカメラの行列で行います（ここでは `WorldToScreen` というダミーの関数にしています）。

```cpp
// world を画面のピクセル座標に変換する。カメラの後ろにあるときは false を返す（自分で実装する関数）
bool WorldToScreen(const Vec3& world, ImVec2* out_screen);

void DrawEnemyLabels(const std::vector<Enemy>& enemies) {
  ImDrawList* dl = ImGui::GetForegroundDrawList();            // すべてのウィンドウの手前
  for (const Enemy& e : enemies) {
    ImVec2 s;
    if (!WorldToScreen(e.position + Vec3(0, 2.0f, 0), &s)) {  // 頭の上 2m。カメラの後ろは描かない
      continue;
    }
    ImVec2 size = ImGui::CalcTextSize(e.name.c_str());        // 文字列の幅と高さ
    ImVec2 min(s.x - size.x * 0.5f - 4, s.y - size.y - 4);     // 文字の下の中央に位置を合わせる
    ImVec2 max(s.x + size.x * 0.5f + 4, s.y);
    dl->AddRectFilled(min, max, IM_COL32(0, 0, 0, 160), 3.0f);                         // 半透明の黒い下地
    dl->AddText(ImVec2(min.x + 4, min.y + 2), IM_COL32_WHITE, e.name.c_str());         // 名前
  }
}
```

投影の結果が画面の外なら描かずに省くようにします（ImGui は描画リストの図形を間引かないからです）。カメラの後ろの点を投影すると、画面の反対側に像が出るので `WorldToScreen` は w の符号か奥行きを調べて、`false` を返すようにします。

!!! failure "よくあるミス"
    - **描いたのに次の部品が重なる。** `Dummy` か `InvisibleButton` を呼んでいません。描画リストはカーソルを動かしません。
    - **`GetCursorPos()` を渡して、図形が左上に寄る。** `GetCursorPos()` はウィンドウ内の座標です。描画リストには `GetCursorScreenPos()` の画面座標を渡します。
    - **1.93 に上げたら、線がぼやけた。** `AddLine` の 0.5 ピクセルのずらしがなくなりました。水平線と垂直線は `AddLineH` と `AddLineV` に枠は `AddRect` に直します。一時的に昔の見た目へ戻すには `ImDrawFlags_StrokeLegacy` を渡します。
    - **`AddRect(…, 4.0f, 0, 2.0f)` がコンパイルできない、または太さが 0 になる。** 1.92.8 で `thickness` と `flags` の順が逆になりました。`(…, rounding, thickness, flags)` の順に書きます。
    - **塗りつぶした図形の縁が、内側に崩れる。** 頂点が反時計回りです。塗りつぶす経路は時計回りで足します。
    - **`ImDrawFlags_Closed` が効かない、または `true` を渡して別の動きになる。** フラグの値は 1 ではなくなりました。`true` の代わりに `ImDrawFlags_Closed` と書きます。
    - **`PushClipRect` を呼んだままにして、以降の描画が消える。** `PopClipRect` を忘れています。`Push` と `Pop` は必ず対にします。
    - **画面の外の図形が、フレーム時間を食う。** 描画リストは何も間引きません。数が多いときは自分で範囲の判定をして、画面の外を描きません。
    - **`ChannelsSplit` のあと `ChannelsMerge` を呼ばない。** 描画の順番が壊れ層の中身が出ないことがあります。必ず対で呼びます。
    - **コールバックで `userdata` に一時変数のアドレスを渡して、描画時にゴミを読む。** `userdata_size` を 0 にするとポインターを保存するだけです。描画は `Render()` の後で行われるので、変数が消えていると不正な値を読みます。`userdata_size` に大きさを渡して内容をコピーさせます。

## これだけ覚える

- 描く先は 3 つ。ウィンドウの中（`GetWindowDrawList`）、背面（`GetBackgroundDrawList`）、最前面（`GetForegroundDrawList`）。座標は画面座標で `GetCursorScreenPos` から出す
- 描いたら `Dummy` か `InvisibleButton` で場所を確保する。ImGui は描画リストの図形を間引かない
- 1.93 から線の位置は `StrokeInside`（図形・`AddLineH`・`AddLineV`）か `StrokeCenter`（`AddLine`・経路）が既定。`AddRect` の最後の 2 つの引数は `thickness`、`flags` の順
- つながった線は `PathLineTo` で点を足して、`PathStroke` で 1 回描く。塗りは時計回り
- 描画のあとは `ImDrawData` が頂点・インデックス・コマンドの 3 つの配列とクリップ矩形でバックエンドに渡される

## 関連ページ

- [テクスチャと画像](textures.md)（`AddImage` に渡す `ImTextureRef`）
- [バックエンドと例](backends.md)（`RenderDrawData` の流れ）
- [DirectX 12 のバックエンド](dx12.md)（描画コールバックとサンプラー）
- [スタイルとテーマ](style.md)（アンチエイリアスと許容誤差の設定）
- [描画の早見表（ImDrawList）](reference/draw.md)
- [ImDrawList Vector Rendering Reference（公式 Wiki）](https://github.com/ocornut/imgui/wiki/Draw-List)
- [Pixel Perfect Anti-aliased Rendering（公式 Wiki）](https://github.com/ocornut/imgui/wiki/Pixel-Perfect-Rendering)
