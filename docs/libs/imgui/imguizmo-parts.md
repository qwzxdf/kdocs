---
title: ImGuizmo 付属の部品（ImGradient・GraphEditor・ImLightRig・ImVectorEditor）
tags:
  - 外部ライブラリ
  - GUI
---

# ImGuizmo 付属の部品（ImGradient・GraphEditor・ImLightRig・ImVectorEditor）

ImGuizmo のリポジトリにはギズモ以外にも小さな編集用の部品が入っています。グラデーションの色の帯を編集する `ImGradient`、簡易なノード エディターの `GraphEditor`、ライトの向きと色を円の上で動かす `ImLightRig`、ベジェのパスを編集する `ImVectorEditor` です。どれも ImGui の描画 API だけで作られた数百行以下の部品で、`src/` のファイルをプロジェクトに足せば使えます。ImSequencer と `ImCurveEdit` は [ImSequencer](imsequencer.md) に書いています。

!!! tip "ポイント"
    ImGradient と GraphEditor は、データを持たず**`Delegate` を継承した自分のクラス**を渡して使います。部品はクリックやドラッグを読み取って、`Delegate` の関数を呼ぶだけです。データの持ち方は自由です。ImLightRig は自分の配列を直接書き換えます。

!!! info "このページを読む前に"
    - [ImGuizmo](imguizmo.md)（ライブラリの入れ方と全体の構成）
    - [ImDrawList と ImDrawData](drawlist.md)（これらの部品は描画リストに直接描いています）

読んだのは `src/` の `ImGradient.h`・`ImGradient.cpp`・`GraphEditor.h`・`ImLightRig.h`・`ImVectorEditor.h` です（ImGuizmo の `master`、ソースの版の表記は `v1.92.5 WIP`）。`GraphEditor.cpp` と `ImVectorEditor.cpp` の実装は読んでいません。そのため、これらの動作はヘッダーのコメントと宣言の範囲で書いています。コードはコンパイルして確かめていません。

## ImGradient：グラデーションの編集 {#imgradient}

色の帯の上に「色の点」を置いて、位置と色を決める部品です。使うにはまず `ImGradient::Delegate` を継承して、5 つの関数を実装します。

- `GetPointCount()`: 点の数。
- `GetPoints()`: 点の配列（`ImVec4*`）。
- `EditPoint(pointIndex, value)`: 点を書き換える。部品が点をドラッグしたときに呼ばれ戻り値は `int` です。
- `GetPoint(t)`: 位置 `t`（0 から 1）の色を返す。補間は自分で書きます。
- `AddPoint(value)`: 点を足す。

各点は `ImVec4` で**`x`・`y`・`z` が色（R・G・B）、`w` が帯の上の位置（0 から 1）**です。`ImGradient.cpp` の実装で `color.w` を位置として使い描くときに `w` を 1 にして不透明の色として塗っているので、このとおりに読めます。

```cpp
#include <algorithm>
#include <vector>

#include <imgui.h>
#include "ImGradient.h"

// 点を位置（w）の順に並べて持つ、最小のグラデーション
struct MyGradient : ImGradient::Delegate {
  std::vector<ImVec4> pts = { ImVec4(1, 0, 0, 0.0f), ImVec4(0, 0, 1, 1.0f) };   // 赤から青

  size_t GetPointCount() override { return pts.size(); }
  ImVec4* GetPoints() override { return pts.data(); }

  int EditPoint(int i, ImVec4 value) override {
    pts[i] = value;                                           // 部品が計算した新しい値を、そのまま保存する
    std::sort(pts.begin(), pts.end(), [](const ImVec4& a, const ImVec4& b) { return a.w < b.w; });
    return i;                                                 // 戻り値の意味は、実装（ImGradient.cpp）が値を使っていないため確かめていない。ここでは添字を返す
  }

  ImVec4 GetPoint(float t) override {                         // 位置 t の色を 2 点の線形補間で求める
    if (t <= pts.front().w) return pts.front();
    for (size_t k = 1; k < pts.size(); ++k) {
      if (t <= pts[k].w) {
        float u = (t - pts[k - 1].w) / (pts[k].w - pts[k - 1].w);
        return ImVec4(pts[k-1].x + (pts[k].x - pts[k-1].x) * u,
                      pts[k-1].y + (pts[k].y - pts[k-1].y) * u,
                      pts[k-1].z + (pts[k].z - pts[k-1].z) * u, t);
      }
    }
    return pts.back();
  }

  void AddPoint(ImVec4 value) override {
    pts.push_back(value);
    std::sort(pts.begin(), pts.end(), [](const ImVec4& a, const ImVec4& b) { return a.w < b.w; });
  }
};

MyGradient grad;
int selected = -1;
if (ImGradient::Edit(grad, ImVec2(300, 40), selected)) {      // 変更があれば true
  // grad.pts が書き換わった。ゲーム側へ反映する
}
if (selected >= 0) ImGui::ColorEdit3("色", &grad.pts[selected].x);   // 選んだ点の色を、別の部品で編集する
```

`Edit(delegate, size, selection)` は帯の大きさと選択中の点の番号（選択なしは -1）を受け渡します。実装から読み取れる動きは次のとおりです。点をクリックすると選択され点の上でマウスを押したままにすると、横方向のドラッグで位置（`w`）が動きます（0 から 1 に制限されます）。**帯の上でダブルクリック**すると、その位置の色（`GetPoint(t)`）で点が追加されます。点の色を変えるボタンはないので、上の例のように選択番号を使って別の色の部品で編集します。実装は内部で `static` の選択状態を持つ（`BeginChild(137, …)` を使う）ため、**画面に同時に 2 つは置けません**。

## GraphEditor：簡易ノード エディター {#grapheditor}

ノードとリンクを描いて選択・移動・リンクの接続ができる部品です。本格的なものは [imgui-node-editor](node-editor.md) ですが、こちらは `GraphEditor.h` の 1 ファイルとソース 1 つで済みます。データ（テンプレート・ノード・リンク）は `Delegate` から読み出す形で、部品は何も保存しません。

`Delegate` の純粋仮想関数は次のとおりです。

- `AllowedLink(from, to)`: ノード同士をつないでよいか（循環の禁止などに使う）。
- `SelectNode(index, selected)`、`MoveSelectedNodes(delta)`: 選択と移動。
- `AddLink(...)`、`DelLink(linkIndex)`: リンクの追加と削除。
- `CustomDraw(drawList, rect, nodeIndex)`: ノードの中身を自分で描く（クリップは自分で行う）。
- `RightClick(nodeIndex, slotIndexInput, slotIndexOutput)`: 右クリック。`nodeIndex` が -1 でない場合はそのノードの上です。コンテキスト メニューを開くのに使います。
- `GetTemplateCount()`・`GetTemplate(i)`、`GetNodeCount()`・`GetNode(i)`、`GetLinkCount()`・`GetLink(i)`: データを返す。

`Template` はノードの種類です。ヘッダーの色（`mHeaderColor`）、背景色（`mBackgroundColor`、ホバー時の `mBackgroundColorOver`）、入力と出力の数・名前・色を持ちます。名前や色の配列は `nullptr` にでき名前なしと既定のスロットの色になります。`Node` は名前・テンプレートの番号・矩形・選択状態、`Link` は「どのノードのどのスロットから、どのノードのどのスロットへ」の 4 つの番号です。

描画は `GraphEditor::Show(delegate, options, viewState, enabled, fit)` を毎フレーム呼びます。`ViewState` はスクロール位置とズームの倍率で、自分で持ち続けます。`fit` に `Fit_AllNodes` か `Fit_SelectedNodes` を渡すとその 1 回だけノードが収まるように表示が調整され、値は `Fit_None` に戻されます。`GraphEditorClear()` は内部の状態をクリアします。`EditOptions(options)` は `Options` を編集する ImGui の画面を出す補助関数で、色や太さを実際に動かして決めるのに使えます。

`Options` の主な既定値はミニマップが画面の右下（比率 0.75 から 0.99 と 0.8 から 0.99）、リンクの太さ 5 ピクセル、格子の間隔 64 ピクセル、角の丸み 3、スロットの半径 8、ズームは 0.2 から 1.1、リンクは曲線（`mDisplayLinksAsCurves`、`false` で直線と 45 度の折れ線）、四角形の範囲選択が有効（`mAllowQuadSelection`）、格子の表示（`mRenderGrid`）、スロット名はホバーしたときだけ表示（`mDrawIONameOnHover`）です。ミニマップのほか色の各項目（`mBackgroundColor`・`mGridColor`・`mSelectedNodeBorderColor` など）も `Options` で変えられます。

## ImLightRig：ライトの向きと色 {#imlightrig}

円の上に点を置いてライトの向きを決める部品です。`ImLightRig.h` だけでヘッダーに全部の実装が入っています。

```cpp
ImLightRig::Light lights[2] = {
  { 1.0f, 0.9f, 0.8f, 1.0f,  0.5f, -0.5f },   // r, g, b, intensity, x, y
  { 0.2f, 0.4f, 1.0f, 0.5f, -0.6f,  0.3f },
};
static int selected = -1;
selected = ImLightRig::Edit(lights, 2, selected, ImVec2(200, 200));   // 戻り値は選択中のライトの番号
```

`Light` は色の `r`・`g`・`b`、明るさ `intensity`、円の上の位置 `x`・`y` を持ちます。位置は円の中心を (0, 0)、円の縁を長さ 1 とした座標で、実装ではドラッグで動かした結果が長さ 1 を超えると、長さ 1 に縮めます。点はライトの色で塗られ明るさ（グレーの濃さ）の輪郭が付き中心への線でつながります。`Edit(lights, lightCount, selected = -1, size)` の `size` が 0 の軸は使える領域の短いほうの辺に合わせた正方形になります。点をクリックすると選択され（戻り値が変わる）、ドラッグで `x` と `y` が直接書き換えられます。`Light` の値をシェーダーに渡す変換（`x`・`y` を 3 次元の方向にする計算）は、部品の外で自分で決めます。この部品はそれを決めません。

## ImVectorEditor：ベジェのパスの編集 {#imvectoreditor}

ペンツールでアンカー（点）とハンドル（接線）を置いて、ベジェのパスを編集する部品です。`ImVectorEditor.h` の宣言から構成を読みます。

- `Path` は `anchors`（`Anchor` の配列）と `closed`（閉じているか）です。`Anchor` は位置 `position`、入側と出側のハンドル（`handleIn`・`handleOut`）、その有無（`hasHandleIn`・`hasHandleOut`）、ハンドルの動かし方 `handleMode` を持ちます。
- `HandleMode` は `Corner`（左右が独立）、`Mirrored`（左右が対称）、`Aligned`（同じ直線上で長さは独立）、`Free` です。補助関数の `MakeCorner`・`MakeAligned`・`MakeMirrored`・`AddHandles(anchor, length = 50)`・`DeleteHandles`・`ReversePath` が用意されています。
- `Tool` は `Select`（選択）と `Pen`（描画）の 2 つです。
- `Config` はキャンバスの大きさ（既定は幅が可変で高さ 360）、道具、`Transform`、`Style`（色・太さ・アンカーとハンドルの形と半径・当たり判定の半径 9・格子の間隔 32）、`Delegate`、格子の表示、キーボードのショートカットの許可、読み取り専用かを持ちます。`Transform` はパンとズームに加えてオブジェクトの回転・移動・拡大のピボットを持ちます。点はパスの**ローカル座標**で保存されオブジェクトの変換のあとにキャンバスのパンとズームが掛かる、とヘッダーに書かれています。
- `Editor::Draw(id, path, config)` を毎フレーム呼ぶと編集の結果が `Result` で返ります。`changed`（変化した）、`committed`（確定した）、`canceled`、`pathClosed`、`hovered`、`active` と `wantsMouseCapture` と `wantsKeyboardCapture`（ゲーム側へ入力を渡さないための印）、ホイールによるパンとズームの要求（`viewPanDelta`・`viewZoomCenterCanvas`・`viewZoomFactor`）です。パンとズームは**部品が要求するだけで、`Transform` の更新は呼び出し側の仕事**です。
- `Delegate` は `BeginEdit(kind, anchorIndex)` と `EndEdit()` を（空の既定の実装つきで）持ちます。`EditKind` は `MoveAnchor`・`MoveHandle`・`AddAnchor`・`DeleteAnchor`・`AddHandle`・`DeleteHandle`・`ChangePointMode`・`PathOperation` です。元に戻す機能（undo）を作るとき編集の前後で呼ばれるので、そこで履歴に積みます。

`Editor` は選択の状態を内部に持つので、パスごとに 1 つ保持します。`GetSelectedAnchor()`・`GetSelectedAnchorCount()`・`GetSelectedPart()`・`ClearSelection()` で選択を読み書きできます。`ImVectorEditor.cpp` の実装は読んでいないので、キーボードのショートカットの割り当てなど動作の細部は確かめていません。

## 関連ページ

- [ImGuizmo](imguizmo.md)
- [ImSequencer（ImCurveEdit・ImZoomSlider を含む）](imsequencer.md)
- [imgui-node-editor](node-editor.md)
- [ImGuizmo（公式リポジトリ）](https://github.com/CedricGuillemet/ImGuizmo)
