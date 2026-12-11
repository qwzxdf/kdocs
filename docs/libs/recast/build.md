---
title: Recast：ナビメッシュを作る
tags:
  - 外部ライブラリ
  - AI
---

# Recast：ナビメッシュを作る

Recast はワールドの三角形メッシュから、歩ける場所を自動で見つけてナビメッシュにするライブラリです。工程は多いのですがやっていることは 3 行で言えます。空間を細かい箱（ボクセル）に分け歩ける箱だけを残し、それを大きなポリゴンにまとめます。

このページでは工程の全体像と 1 枚のナビメッシュを作るまでの完全な流れを、コードで追います。各工程の関数の詳しい引数は [ボクセル化とフィルター](voxelize.md) と [領域・輪郭・ポリゴン](polygonize.md) に、設定値は [rcConfig の全パラメータ](config.md) に分けました。

!!! tip "ポイント"
    工程はボクセル化 → フィルター → コンパクト化 → 領域分割 → 輪郭 → ポリゴン → 詳細メッシュ → Detour 用データの順です。設定値（`rcConfig`）はキャラクターの大きさとボクセルの細かさで決まります。ボクセルが細かいほど正確ですが、時間もメモリも急に増えます。どのオブジェクトも確保 → 初期化 → 更新 → 利用 → 解放の順で扱います。

## 工程の全体

<svg class="fig flow" viewBox="0 0 1390 112" role="img" aria-label="Recast のビルド工程"><defs><marker id="fl7210" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">Recast のビルド工程</text><line x1="155.0" y1="64.0" x2="213.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl7210)"/><line x1="315.0" y1="64.0" x2="373.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl7210)"/><line x1="461.0" y1="64.0" x2="519.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl7210)"/><line x1="741.0" y1="64.0" x2="799.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl7210)"/><line x1="887.0" y1="64.0" x2="945.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl7210)"/><line x1="1027.0" y1="64.0" x2="1085.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl7210)"/><line x1="1173.0" y1="64.0" x2="1231.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl7210)"/><rect x="28.0" y="44.0" width="124" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="90.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">三角形メッシュ</text><rect x="216.0" y="44.0" width="96" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="264.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ボクセル化</text><rect x="376.0" y="44.0" width="82" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="417.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">フィルタ</text><rect x="522.0" y="44.0" width="216" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="630.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">コンパクト ハイトフィールド</text><rect x="802.0" y="44.0" width="82" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="843.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">領域分割</text><rect x="948.0" y="44.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="986.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">輪郭</text><rect x="1088.0" y="44.0" width="82" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="1129.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ポリゴン</text><rect x="1234.0" y="44.0" width="128" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="1298.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">Detour用データ</text></svg>

公式の Introduction は、ラスタライズ型の工程を 4 つのまとまりで説明しています。まず入力の三角形を**ボクセル化**し、次に**フィルター**で歩けない所を除きます。それからボクセルのデータをコンパクトな形にして**領域**に分け最後に領域を**三角形化**してナビメッシュにします。実際の関数に分けると次のようになります。

| 工程 | 主な関数 | 詳しい説明 |
| --- | --- | --- |
| ボクセル化 | `rcCalcGridSize`・`rcCreateHeightfield`・`rcMarkWalkableTriangles`・`rcRasterizeTriangles` | [ボクセル化](voxelize.md#rasterize) |
| フィルター | `rcFilterLowHangingWalkableObstacles`・`rcFilterLedgeSpans`・`rcFilterWalkableLowHeightSpans` | [フィルター](voxelize.md#filters) |
| コンパクト化と縮小 | `rcBuildCompactHeightfield`・`rcErodeWalkableArea` | [コンパクト化](voxelize.md#compact) |
| エリアの印付け | `rcMarkBoxArea`・`rcMarkConvexPolyArea`・`rcMarkCylinderArea` | [エリア](voxelize.md#areas) |
| 領域分割 | `rcBuildDistanceField`・`rcBuildRegions`・`rcBuildRegionsMonotone`・`rcBuildLayerRegions` | [領域](polygonize.md#regions) |
| 輪郭 | `rcBuildContours` | [輪郭](polygonize.md#contours) |
| ポリゴン | `rcBuildPolyMesh` | [ポリゴン](polygonize.md#polymesh) |
| 詳細メッシュ | `rcBuildPolyMeshDetail` | [詳細メッシュ](polygonize.md#detail) |
| Detour 用データ | `dtCreateNavMeshData` | [Detour のナビメッシュ](navmesh.md#create-data) |

## オブジェクトの寿命

Recast の主要なオブジェクト（`rcHeightfield`・`rcCompactHeightfield`・`rcContourSet`・`rcPolyMesh`・`rcPolyMeshDetail`・`rcHeightfieldLayerSet`）は、すべて同じ寿命の決まりに従います。公式のドキュメントでは次の 5 段階です。

1. Recast のアロケーターで確保する（`rcAllocHeightfield` など）
2. 初期化するあるいは構築する（`rcCreateHeightfield` など）
3. 必要に応じて更新する（`rcRasterizeTriangles` など）
4. パイプラインの一部として使う
5. Recast のアロケーターで解放する（`rcFreeHeightField` など）

「確保」と「構築」が別の関数に分かれているのが、慣れないところです。`rcAllocCompactHeightfield` は空のオブジェクトを返すだけです。中身を作るのは `rcBuildCompactHeightfield` で渡したオブジェクトは「確保済み」でなければなりません。コピー コンストラクターは削除されているので、値渡しはできません。ポインターで持ちます。

どの関数も失敗すると `false`（確保関数では `nullptr`）を返します。第 1 引数の `rcContext*` に `RC_LOG_ERROR` のログが残るので、失敗の原因はそこを見ます（[ログとタイマー](integration.md)）。

## 1 枚のナビメッシュを作る

ここからは公式の `Sample_SoloMesh.cpp`（RecastDemo）の流れを読みやすく書き直したコードで追います。公式のサンプルは GUI の設定値を直接使っていますが、ここでは構造体にまとめました。この書き直したコードは**コンパイルしていません**。関数の名前と引数は Recast のヘッダー（`Recast.h`）と公式のサンプルで確かめています。

### 入力と設定

まず、入力と設定の構造体を決めます。

```cpp
#include <cmath>
#include <cstring>

#include "DetourNavMesh.h"
#include "DetourNavMeshBuilder.h"
#include "Recast.h"

// 入力は、ワールドの三角形メッシュ。単位はワールドの単位 (wu)。
struct NavInput {
  const float* verts;  // (x, y, z) * numVerts。右手系・Y 上を想定した並び
  int numVerts;
  const int* tris;     // (頂点 a, b, c) * numTris。向きは (v1-v0)x(v2-v0) が +Y なら床
  int numTris;
};

// エージェントの大きさ。ナビメッシュは、この 1 種類のエージェントに合わせて作る。
struct AgentSettings {
  float radius = 0.6f;      // 半径 [wu]。大きいほど壁から離れた所を通る
  float height = 2.0f;      // 高さ [wu]。これより低い天井の下は通れない
  float max_climb = 0.9f;   // 登れる段差 [wu]。縁石や階段の 1 段の高さ
  float max_slope = 45.0f;  // 歩ける最大の傾斜 [度]。0 以上 90 未満
};

// 品質と速度を決めるボクセルの大きさなど。値は RecastDemo の既定。
struct BuildSettings {
  float cell_size = 0.3f;     // ボクセルの水平の大きさ cs [wu]。半径 r の 1/2〜1/3 から始める
  float cell_height = 0.2f;   // ボクセルの高さ ch [wu]。cs の半分くらいから始める
  float edge_max_len = 12.0f; // 輪郭の辺の最大の長さ [wu]。0 で無効
  float edge_max_error = 1.3f;     // 輪郭を簡略化するときの許す誤差 [ボクセル]
  int region_min_size = 8;    // これ未満の孤立した領域は捨てる（面積は 2 乗）
  int region_merge_size = 20; // これ未満の領域は、できれば隣と合わせる（面積は 2 乗）
  int verts_per_poly = 6;     // ポリゴンの頂点の最大数。Detour に渡すなら 6 以下
  float detail_sample_dist = 6.0f;      // 詳細メッシュの標本間隔 [cs の倍数]
  float detail_sample_max_error = 1.0f; // 詳細メッシュの許す高さ誤差 [ch の倍数]
};
```

`NavInput` の `verts` と `tris` はゲームの描画メッシュではなく、「歩ける場所を決めるメッシュ」にします。たとえば、見た目だけの草や小物は入れないほうがナビメッシュがきれいになります。物理用のコライダーのメッシュは候補になります。

`AgentSettings` の値は `rcConfig` の値に直すときボクセルの個数に変換します。たとえば、`radius` が 0.6 で `cell_size` が 0.3 なら `walkableRadius` は `ceil(0.6 / 0.3)` で 2 ボクセルです。変換の理由は [rcConfig の全パラメータ](config.md) で詳しく説明します。

次に、`rcConfig` を埋めます。

```cpp
// 設定を rcConfig に直す。ここで、ワールドの単位をボクセルの個数に変える。
rcConfig MakeConfig(const NavInput& in, const AgentSettings& agent,
                    const BuildSettings& s) {
  rcConfig cfg;
  std::memset(&cfg, 0, sizeof(cfg));  // 使わない項目 (tileSize, borderSize) を 0 にする

  cfg.cs = s.cell_size;
  cfg.ch = s.cell_height;
  cfg.walkableSlopeAngle = agent.max_slope;  // 度のまま渡す

  // 高さは ch で割る。床の上にどれだけ空間が要るかの個数 (切り上げ: 余裕を持たせる)
  cfg.walkableHeight = static_cast<int>(std::ceil(agent.height / cfg.ch));
  // 段差も ch で割る。こちらは切り捨て (登れると言いすぎない)
  cfg.walkableClimb = static_cast<int>(std::floor(agent.max_climb / cfg.ch));
  // 半径は水平方向なので cs で割る。切り上げ (壁に寄りすぎない)
  cfg.walkableRadius = static_cast<int>(std::ceil(agent.radius / cfg.cs));

  cfg.maxEdgeLen = static_cast<int>(s.edge_max_len / s.cell_size);  // ボクセル数にする
  cfg.maxSimplificationError = s.edge_max_error;  // ボクセル単位のまま
  // 面積はボクセル数。「辺の長さ」で指定して 2 乗する
  cfg.minRegionArea = s.region_min_size * s.region_min_size;
  cfg.mergeRegionArea = s.region_merge_size * s.region_merge_size;
  cfg.maxVertsPerPoly = s.verts_per_poly;
  // 詳細メッシュ: 0.9 未満は無効 (0) にする。有効なら cs / ch の倍数をワールドの長さにする
  cfg.detailSampleDist =
      s.detail_sample_dist < 0.9f ? 0.0f : s.cell_size * s.detail_sample_dist;
  cfg.detailSampleMaxError = s.cell_height * s.detail_sample_max_error;

  // 範囲は、入力メッシュの AABB。ユーザーが指定した箱にしてもよい
  rcCalcBounds(in.verts, in.numVerts, cfg.bmin, cfg.bmax);
  // 範囲とボクセルの大きさから、格子の大きさ (width × height) を求める
  rcCalcGridSize(cfg.bmin, cfg.bmax, cfg.cs, &cfg.width, &cfg.height);
  return cfg;
}
```

`rcConfig` を先に `memset` で 0 にしているのは、使わない項目（タイル用の `tileSize` と `borderSize`）にごみが入らないようにするためです。1 枚のナビメッシュでは両方とも 0 のままです。`walkableHeight` の切り上げと `walkableClimb` の切り捨てが逆なのは、意図的です。高さは「足りないと頭をぶつける」ので多めに見積もり段差は「高すぎると登れない」ので少なめに見積もります。

最後の 2 行が格子の大きさを決めます。`rcCalcGridSize` は範囲をボクセルの水平の大きさで割って、四捨五入した個数を返します（ソースを読んで確認）。たとえば、100 m × 100 m の範囲を `cs = 0.3` で分けると、$100 \div 0.3 \approx 333$ なので、およそ 333 × 333 の格子です。つまり、柱（列）が約 11 万本できます。

$$
N_{\text{柱}} = n_x \, n_z \approx \frac{W \, D}{c_s^2}
$$

$N_{\text{柱}}$ は柱の本数、$n_x$ と $n_z$ は幅と奥行きの個数、$W$ と $D$ は範囲の幅と奥行き（m）、$c_s$ は `cs` です。$c_s$ が分母で 2 乗になるので、$c_s$ を半分の 0.15 にすると、柱の数は 4 倍の約 44 万本（$667 \times 667$）になります。ボクセルの水平の大きさを小さくすると、生成時間が急に増える理由はこの 2 乗にあります。

### ボクセル化

準備ができたらまず高さフィールドを作って、三角形を書き込みます。

```cpp
bool BuildSoloNavMesh(rcContext* ctx, const NavInput& in,
                      const AgentSettings& agent, const BuildSettings& s,
                      unsigned char** out_data, int* out_size) {
  const rcConfig cfg = MakeConfig(in, agent, s);

  // 高さフィールド: 「障害物がある空間」をボクセルの柱で持つ入れ物
  rcHeightfield* solid = rcAllocHeightfield();           // 確保（空の状態）
  if (!solid) return false;
  if (!rcCreateHeightfield(ctx, *solid, cfg.width, cfg.height, cfg.bmin,
                           cfg.bmax, cfg.cs, cfg.ch)) {  // 初期化（柱の数を確保）
    rcFreeHeightField(solid);
    return false;
  }

  // 三角形ごとの「エリア ID」の配列。最初は全部 0 (RC_NULL_AREA: 歩けない)
  unsigned char* tri_areas = new unsigned char[in.numTris];
  std::memset(tri_areas, 0, in.numTris);

  // 傾斜が cfg.walkableSlopeAngle より緩い三角形に、RC_WALKABLE_AREA (63) を付ける
  rcMarkWalkableTriangles(ctx, cfg.walkableSlopeAngle, in.verts, in.numVerts,
                          in.tris, in.numTris, tri_areas);

  // 三角形を、ボクセルの柱に書き込む。最後の引数は flagMergeThreshold。
  // 公式のサンプルは walkableClimb を渡している（歩ける印を、段差の分だけ優先する）
  if (!rcRasterizeTriangles(ctx, in.verts, in.numVerts, in.tris, tri_areas,
                            in.numTris, *solid, cfg.walkableClimb)) {
    delete[] tri_areas;
    rcFreeHeightField(solid);
    return false;
  }
  delete[] tri_areas;  // ボクセルに書き込み済みなので、もう要らない
```

`rcMarkWalkableTriangles` は三角形の法線を求めて法線の Y 成分が `cos(傾斜)` より大きい三角形に歩ける印を付けます。傾斜が 45 度なら `cos(45°)` ≒ 0.707 なので、法線が 0.707 より上を向く三角形（傾斜が 45 度より緩い面）だけが歩けます。逆に、壁や天井の三角形には印が付かないので、ボクセルにはなりますが足場にはなりません。

`rcRasterizeTriangles` は三角形をボクセルの柱にする中心の関数です。複数のメッシュを渡したい場合はメッシュごとに変換して、エリアの種類を決めてこの関数を繰り返し呼びます（公式のサンプルのコメント）。第 6 引数の `*solid` は出力で、渡した高さフィールドに「スパン」が足されます。

### フィルター

ラスタライズの直後の高さフィールドには、歩けない場所が混ざっています。3 つのフィルターで整えます。

```cpp
  // 1) 縁石のような低い障害物は、乗り越えられるので歩ける扱いに戻す
  rcFilterLowHangingWalkableObstacles(ctx, cfg.walkableClimb, *solid);
  // 2) 崖の縁（隣との段差が大きい所）は、歩けなくする
  //    ※ 1) の効果を上書きするので、必ず 1) の後で呼ぶ
  rcFilterLedgeSpans(ctx, cfg.walkableHeight, cfg.walkableClimb, *solid);
  // 3) 頭上の空間が低すぎる所（机の下など）は、歩けなくする
  rcFilterWalkableLowHeightSpans(ctx, cfg.walkableHeight, *solid);
```

3 つのフィルターは独立してオンとオフを切り替えられます。順序が決まっているのは `rcFilterLedgeSpans` で、公式の警告があります。`rcFilterLowHangingWalkableObstacles` の効果を上書きしてしまうので、両方使うなら `rcFilterLedgeSpans` を後に呼びます。各フィルターが何を判定するのかは[フィルター](voxelize.md#filters) で説明します。

### コンパクト化と縮小

次に、書き換えやすい高さフィールドから、読み取りに特化したコンパクトな形に作り替えます。

```cpp
  // コンパクト化: 「障害物の空間」から「空いている空間」の表現に変える。
  // 隣の柱との行き来 (つながり) の情報も、ここで作られる
  rcCompactHeightfield* chf = rcAllocCompactHeightfield();
  if (!chf ||
      !rcBuildCompactHeightfield(ctx, cfg.walkableHeight, cfg.walkableClimb,
                                 *solid, *chf)) {
    rcFreeCompactHeightfield(chf);
    rcFreeHeightField(solid);
    return false;
  }
  rcFreeHeightField(solid);  // chf ができたら、元の高さフィールドは不要（メモリを返す）

  // エージェントの半径の分だけ、歩ける範囲を壁や障害物から遠ざける。
  // これで「エージェントを 1 点として」経路を探せるようになる
  if (!rcErodeWalkableArea(ctx, cfg.walkableRadius, *chf)) {
    rcFreeCompactHeightfield(chf);
    return false;
  }
```

`rcErodeWalkableArea` がエージェントの半径をナビメッシュに焼き込む処理です。壁から半径ぶんより近いボクセルは歩けなくなります。そのため、実行時は「エージェントの中心がナビメッシュの上にあるか」を調べるだけで、壁との衝突を考えずに済みます。この縮小を 0 にするとナビメッシュの縁まで歩けるように見えますが、エージェントの体は壁にめり込みます（[rcConfig](config.md#walkableradius)）。

### 領域分割

歩ける面をつながった領域に分けます。ここがナビメッシュの出来を決めます。

```cpp
  // 距離フィールド: 各ボクセルが「壁からどれだけ離れているか」を計算する。
  // 水に見立てると、深い所（壁から遠い所）が谷底になる
  if (!rcBuildDistanceField(ctx, *chf)) {
    rcFreeCompactHeightfield(chf);
    return false;
  }
  // 領域分割（ウォーターシェッド）: 谷底から水位を上げて、領域を育てる。
  // borderSize は 0（1 枚のメッシュなので外周の余白は要らない）
  if (!rcBuildRegions(ctx, *chf, 0, cfg.minRegionArea, cfg.mergeRegionArea)) {
    rcFreeCompactHeightfield(chf);
    return false;
  }
```

分け方は 3 通りあります（ウォーターシェッド・モノトーン・レイヤー）。ここではいちばん質の高いウォーターシェッドを使いました。違いは [領域](polygonize.md#regions) で比べます。ウォーターシェッドだけが距離フィールドを必要とするので、モノトーンとレイヤーのときは `rcBuildDistanceField` を呼びません。

### 輪郭とポリゴン

領域の外周を線にして簡略化し、ポリゴンに分けます。

```cpp
  // 輪郭: 各領域の外周をたどって、頂点の列にし、簡略化する
  rcContourSet* cset = rcAllocContourSet();
  if (!cset || !rcBuildContours(ctx, *chf, cfg.maxSimplificationError,
                                cfg.maxEdgeLen, *cset)) {
    rcFreeContourSet(cset);
    rcFreeCompactHeightfield(chf);
    return false;
  }

  // ポリゴンメッシュ: 輪郭を、頂点が maxVertsPerPoly 以下の凸ポリゴンに分ける
  rcPolyMesh* pmesh = rcAllocPolyMesh();
  if (!pmesh || !rcBuildPolyMesh(ctx, *cset, cfg.maxVertsPerPoly, *pmesh)) {
    rcFreePolyMesh(pmesh);
    rcFreeContourSet(cset);
    rcFreeCompactHeightfield(chf);
    return false;
  }
```

`rcBuildContours` の `maxError`（`maxSimplificationError`）が大きいほど輪郭の頂点が減りポリゴンも減ります。そのかわり角を切り落とした形になります。公式の推奨値は 1.1〜1.5 で、1.3 が出発点です（[rcConfig](config.md#maxsimplificationerror)）。

### 詳細メッシュ

ポリゴンメッシュは水平の形だけを持ち高さの情報は粗い（頂点の高さだけ）ままです。坂や階段のなめらかさを出すために詳細メッシュを足します。

```cpp
  // 詳細メッシュ: 各ポリゴンの中を細かい三角形に分けて、高さの起伏を持たせる
  rcPolyMeshDetail* dmesh = rcAllocPolyMeshDetail();
  if (!dmesh ||
      !rcBuildPolyMeshDetail(ctx, *pmesh, *chf, cfg.detailSampleDist,
                             cfg.detailSampleMaxError, *dmesh)) {
    rcFreePolyMeshDetail(dmesh);
    rcFreePolyMesh(pmesh);
    rcFreeContourSet(cset);
    rcFreeCompactHeightfield(chf);
    return false;
  }
  // ここまでで chf と cset は不要。解放してメモリを返す
  rcFreeCompactHeightfield(chf);
  rcFreeContourSet(cset);
```

`detailSampleDist` を 0 にするとソースでは辺と内部の標本取りがどちらも省かれポリゴンの頂点だけを使った粗い詳細メッシュになります。そのぶん速く小さくなりますが、坂の中ほどで足の高さが実際の地面からずれることがあります。

### Detour のデータにする

最後に、`rcPolyMesh` と `rcPolyMeshDetail` を Detour のタイル データに変換します。

```cpp
  // 歩ける印を、Detour の「エリア」と「フラグ」に割り当てる。
  // フラグが 0 のポリゴンは、既定のフィルターで除外されるので、必ず何かを立てる
  enum { AREA_GROUND = 0 };      // エリア ID（0〜63）。通行コストの区分に使う
  enum { FLAG_WALK = 1 << 0 };   // フラグ（16 ビット）。通れるか通れないかの区分に使う
  for (int i = 0; i < pmesh->npolys; ++i) {
    if (pmesh->areas[i] == RC_WALKABLE_AREA) {  // 63: 既定の「歩ける」印
      pmesh->areas[i] = AREA_GROUND;
      pmesh->flags[i] = FLAG_WALK;
    }
  }

  dtNavMeshCreateParams params;
  std::memset(&params, 0, sizeof(params));  // オフメッシュ接続などの任意項目を 0 にする
  params.verts = pmesh->verts;              // ポリゴンメッシュ（ボクセル単位）
  params.vertCount = pmesh->nverts;
  params.polys = pmesh->polys;
  params.polyAreas = pmesh->areas;
  params.polyFlags = pmesh->flags;
  params.polyCount = pmesh->npolys;
  params.nvp = pmesh->nvp;
  params.detailMeshes = dmesh->meshes;      // 詳細メッシュ（省略可）
  params.detailVerts = dmesh->verts;
  params.detailVertsCount = dmesh->nverts;
  params.detailTris = dmesh->tris;
  params.detailTriCount = dmesh->ntris;
  params.walkableHeight = agent.height;     // エージェントは、ワールドの単位で渡す
  params.walkableRadius = agent.radius;
  params.walkableClimb = agent.max_climb;
  rcVcopy(params.bmin, pmesh->bmin);
  rcVcopy(params.bmax, pmesh->bmax);
  params.cs = cfg.cs;
  params.ch = cfg.ch;
  params.buildBvTree = true;  // 近くのポリゴンを速く探すための木を作る

  // 実行時のナビメッシュ用のバイト列を作る。*out_data は dtFree で解放する
  const bool ok = dtCreateNavMeshData(&params, out_data, out_size);
  rcFreePolyMeshDetail(dmesh);
  rcFreePolyMesh(pmesh);
  return ok;
}
```

注意点は 2 つあります。1 つ目はポリゴンのフラグです。Recast は歩けるポリゴンに `RC_WALKABLE_AREA`（63）を付けますが、フラグ（`pmesh->flags`）は 0 のままです。Detour の既定のフィルターは「フラグのどれかが一致するポリゴンだけ」を通すので、フラグが 0 のポリゴンは経路探索から除外されます。症状は「ナビメッシュは描けるのに、どこへ経路を探しても失敗する」です。2 つ目は `walkableHeight` などをここではボクセルではなく**ワールドの単位**で渡すことです。`rcConfig` の値（ボクセル単位）と混同しないでください。

できた `*out_data` はタイルのデータ 1 枚ぶんです。1 枚のナビメッシュなら[dtNavMesh](navmesh.md) の `init` に渡してそのまま使えます。ファイルに保存すれば実行時はビルドを省けます（[保存と読み込み](navmesh.md#save-load)）。

## 処理時間の目安と軽くするには

公式のドキュメントは生成時間について、定量的な数字を示していません。ただ、`cs` の説明に小さくすると「生成時間が指数的に増える」とあります。格子の柱の数が `cs` の 2 乗に反比例するので（上の 100 m 四方の例では、`cs` を半分にすると約 4 倍）、感覚的にもこれは納得できます。

軽くする方法は 3 つあります。1 つ目は `cs` をなるべく大きくすることです。公式は「許す限り大きな値を使う」ことを勧めています。屋外は `r/2` で十分なことが多く、屋内の狭い場所だけ `r/3` 以下にします。2 つ目は領域分割をモノトーンやレイヤーに変えることです。3 つ目はタイルに分けて変更のあった部分だけを作り直すことです（[タイルメッシュ](tiled.md)）。

## ゲームでの使いどころ

エディターのビルド コマンドやアセットのビルド パイプラインに組み込んで、レベルごとに 1 回だけ作ります。ビルドの結果はタイルのデータ（バイト列）としてファイルに保存して、ゲームの起動時に読み込みます。マップの形がゲームの途中で変わらないならこれで十分です。

## よくあるミス

??? failure "「確保」だけして、「構築」を忘れる"
    `rcAllocCompactHeightfield` を呼んだだけでは空のオブジェクトです。次の `rcBuildCompactHeightfield` を呼ばずに使うと中身がなく、後続の工程が失敗するか何も作られません。確保 → 構築 → 利用 → 解放を必ず 1 組で書きます。

??? failure "途中で失敗したとき解放がもれる"
    各工程は失敗すると `false` を返します。その場で `return` するとそれまでに確保したオブジェクトがリークします。サンプルのように失敗の分岐ごとに解放するかデストラクターで解放する小さな構造体にまとめます。

??? failure "ボクセル単位とワールドの単位を取り違える"
    `rcConfig` の `walkableHeight`・`walkableClimb`・`walkableRadius`・`maxEdgeLen`・`minRegionArea` は、ボクセルの個数です。`dtNavMeshCreateParams` の `walkableHeight`・`walkableRadius`・`walkableClimb` はワールドの単位です。同じ名前で単位が違うので変換を忘れると、段差が 5 倍になるなどの症状が出ます。

??? failure "どこにも経路が見つからない"
    ポリゴンのフラグが 0 のままだと既定のフィルターがすべてのポリゴンを除外します（上の「Detour のデータにする」）。

??? failure "メッシュが鏡像になる床が 1 枚もない"
    三角形の向き（外積が +Y を向く並び順）を確かめます（[ナビメッシュとは](overview.md)）。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 工程はボクセル化 → フィルター → コンパクト化 → 領域 → 輪郭 → ポリゴン → 詳細 → Detour データ
    - [x] オブジェクトは確保 → 構築 → 利用 → 解放の順。失敗時の解放を忘れない
    - [x] `rcConfig` はボクセルの個数、`dtNavMeshCreateParams` はワールドの単位
    - [x] ポリゴンのフラグを 0 のままにしない
    - [x] 生成が重いなら `cs` を大きくする。ビルド時に作って保存する

## 関連ページ

- [Recast & Detour](index.md)
- [rcConfig の全パラメータ](config.md)
- [ボクセル化とフィルター](voxelize.md)
- [領域・輪郭・ポリゴン](polygonize.md)
- [Recast のデータ構造](data-structures.md)
- [タイルメッシュ](tiled.md)
- [Detour：ナビメッシュと経路探索](navmesh.md)
