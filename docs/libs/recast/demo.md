---
title: RecastDemo で試す
tags:
  - 外部ライブラリ
  - AI
---

# RecastDemo で試す

パラメーターは数字を読んでも実感が湧きません。`cs` を 0.1 変えたとき `walkableClimb` を足したときナビメッシュのどこが変わるのか。それをスライダーを動かして確かめられるのが、リポジトリに入っている **RecastDemo** です。

このページは RecastDemo のソース（`RecastDemo/Source` と `RecastDemo/Include`）を読んで、画面の構成と操作、3 つのサンプル、各ツールで確かめられることを説明します。ライブラリを自分のゲームに組み込むときの実装の手本としても、ソースが読めます。特に、画面のスライダーの値が `rcConfig` の値へどう換算されるかは、ゲームに値を移すときにそのまま使えます。

!!! tip "ポイント"
    - RecastDemo にはナビメッシュの作り方が違う 3 つのサンプル（Solo Mesh・Tile Mesh・Temp Obstacles）と、サンプルごとに選べるツールがあります。
    - 画面のスライダーは**ワールドの単位**（メートルなど）です。`rcConfig` はボクセルの個数なのでソースの `Sample_SoloMesh.cpp` にある換算式をゲームでも同じにします。
    - `Verts Per Poly` を 6 より大きくすると、Recast のデータだけが作られ Detour のナビメッシュは作られません。ツールが何も動かなくなるので、最初は 6 のままにします。
    - 経路探索（`dtNavMeshQuery`）と群衆（`dtCrowd`）の動きを画面で確かめられるので、パラメーターを決める前の実験場に向きます。

!!! info "このページを読む前に"
    - [導入と組み込み](integration.md)（RecastDemo のビルド）
    - [rcConfig の全パラメータ](config.md)（スライダーに対応する値）

## 画面の構成と操作 {#ui}

起動すると右側に **Properties** のパネル、左側に **Tools** のパネルが出ます。画面の中央が 3D のビューで、読み込んだ三角形のメッシュと作ったナビメッシュが描かれます。

Properties のパネルは上から順に次の内容です。

1. `Build Log` と `Tools Panel` のチェックで、ログのウィンドウとツールのパネルの表示を切り替えます。
2. `Sample` のコンボボックスで、Solo Mesh・Tile Mesh・Temp Obstacles のどれかを選びます。
3. `Input Mesh` のコンボボックスで、読み込むジオメトリのファイルを選びます。`Meshes` フォルダーの `.obj` と `.gset` が並びます。選ぶと頂点数と三角形数（`Verts: 1.2k  Tris: 0.8k` のような表示）が出ます。
4. サンプルごとの設定の欄と `Build` ボタンです。ジオメトリを選ばないとこの欄は出ません。
5. 最後が `Debug Settings` で `Draw` のコンボボックスで描く内容を切り替えます。

Tools のパネルにはサンプルごとに使えるツールのラジオボタンが並び選んだツールの設定が続きます。ビューの上のほうには選んだツールの操作の説明（`LMB: ...` のような文）が白い文字で出ます。

マウスとキーの操作は `main.cpp` に書かれています。

- **右ボタンのドラッグ**でカメラを回し、**WASD**（または矢印キー）で前後左右、**Q と E**（または PageUp と PageDown）で上下に動きます。ホイールでズームします。
- **左クリック**はツールの操作です。`Shift` を押しながらのクリックはツールごとに「消す」や「始点を置く」に変わります。右ボタンをドラッグせずにクリックすると、`Shift` 付きの左クリックと同じ扱いになります。
- **Space** はツールの「トグル」です（Test Navmesh の Pathfind Follow は 1 歩ずつ進み、Crowd はシミュレーションの実行と停止を切り替えます）。**1** は Crowd のシミュレーションを 1 ステップ進めます。
- **9** はいま読み込んでいるジオメトリと設定を `.gset` に保存します（後で説明します）。
- **Tab** はパネルの表示と非表示、**T** はテスト ケースのウィンドウを開きます。**Esc** で終了します。

## 3 つのサンプル {#samples}

サンプルが違うとナビメッシュの作り方と使えるツールが変わります。3 つとも画面の上半分（`Rasterization` から `Detail Mesh` まで）は共通の設定です（次の節で説明します）。

### Solo Mesh {#solo}

1 枚のナビメッシュを一括で作ります。[Recast：ナビメッシュを作る](build.md) で説明した基本の工程が、そのまま入っています（`Sample_SoloMesh.cpp` の `build()`）。`Build` を押すと次の順で処理します。

1. 画面の値から `rcConfig` を作ります。
2. ジオメトリの境界をボクセルの格子に分け三角形を傾きで「歩ける」「歩けない」に印付けして、ヘイトフィールドにラスタライズします。
3. 3 つのフィルター（`Low Hanging Obstacles`・`Ledge Spans`・`Walkable Low Height Spans`。画面のチェックで 1 つずつ切り替えられます）をヘイトフィールドに掛けます。
4. コンパクト ハイトフィールドにして、エージェントの半径ぶん歩ける領域を削り（`rcErodeWalkableArea`）、`Create Convex Volumes` で描いた凸領域のエリアを印付けします。
5. 領域に分割します。`Partitioning` のラジオボタンで Watershed・Monotone・Layers から選びます。
6. 輪郭を作りポリゴンのメッシュ、詳細メッシュを作ります。
7. 最後に Detour のナビメッシュ（`dtCreateNavMeshData`）を作ります。

ソースの `build()` には 3 つの分割方法の特徴がコメントで書かれています。Watershed は細部がきれいな分割になりますが、いちばん遅く小さな障害物が大きな空間のそばにあるときに穴ができたり螺旋階段のような狭い螺旋の通路で領域が重なって三角形分割に失敗したりすることがあります。事前にナビメッシュを作る（実行時に作らない）なら基本の選択です。Monotone はいちばん速く、穴も重なりも出ませんが細長いポリゴンができやすく、経路が回り道になることがあります。Layers は速く Monotone よりきれいな三角形になりますが、大きな空間に小さな障害物が点在すると遅く、少し不格好になります。小〜中のタイルで分けるタイル型のナビメッシュに向きます。

`Build` のあとは `Save` と `Load` のボタンで、ナビメッシュを `solo_navmesh.bin` に書き出したり読み込んだりできます（`Sample::saveAll` と `loadAll`。形式は [ナビメッシュ](navmesh.md#save-load) で説明しています）。`Build Time` にかかった時間（ミリ秒）が出ます。最初に選ばれているツールは Test Navmesh です。

### Tile Mesh {#tile}

タイルに分けて作ります。[タイルメッシュ](tiled.md) の `buildTile` と `buildAllTiles` の元のコードが入っています（`Sample_TileMesh.cpp`）。共通の設定のあとに次の欄が足されます。

`Build All Tiles`（既定でオン）は `Build` を押したときにすべてのタイルをその場で作るかどうかを決めます。オフにすると空のナビメッシュだけ作りタイルは Create Tiles ツールで 1 つずつ作ります。`TileSize` は 1 タイルの一辺のボクセル数で、16 から 1024 まで 16 の倍数に丸められます（既定は 32）。タイルの世界での大きさは `tileSize × cs` です。

設定の下には `Tiles  W x H`（タイルの数）と `Max Tiles`・`Max Polys` が表示されます。Detour はポリゴンの参照（`dtPolyRef`）にタイルの番号とタイルの中のポリゴン番号を、あわせて 22 ビットで詰めます（ソースのコメントに「22 ビット使える」と書かれています）。デモはタイルの数を 2 の累乗に切り上げたときのビット数を `tileBits`（上限は 14）にして、残りを 1 タイルあたりのポリゴンのビット数（`22 − tileBits`）にします。`Max Tiles = 1 << tileBits`、`Max Polys = 1 << (22 − tileBits)` です。タイルを細かくするとタイル数が増え 1 タイルに持てるポリゴン数が減ることが、数字で分かります。

各タイルは周囲に `walkableRadius + 3` ボクセルの余白（`borderSize`）を付けて作られます。隣のタイルとの境目でエージェントの半径ぶんの削りがきちんと効くようにするためです（`config.borderSize = config.walkableRadius + 3`）。領域の分割（`rcBuildRegions`）にも `borderSize` が引数として渡され余白の部分はタイルの外側として扱われます。

### Temp Obstacles {#temp}

タイル キャッシュを使った動的な障害物のサンプルです（`Sample_TempObstacles.cpp`）。各タイルを層（レイヤー）に分けて、FastLZ で圧縮して預けます。障害物を置くたびにそのタイルだけを作り直すので、ナビメッシュの全体を作り直さずに済みます。

設定には `Keep Itermediate Results`（画面の表記のまま）、`TileSize`（16〜128、8 の倍数）、`Tile Cache` の統計が出ます。統計は層の数（`Layers` と 1 タイルあたりの数）、圧縮後と圧縮前のメモリ（`Memory  12.3 kB / 45.6 kB (27.0%)` のような形）、ナビメッシュの構築時間（`Navmesh Build Time`）、構築中のメモリのピーク（`Build Peak Mem Usage`）です。タイルの上限は「タイル数 × 4」（1 タイルあたり 4 層を見込む定数 `EXPECTED_LAYERS_PER_TILE`）から決まります。

障害物の登録はタイル キャッシュの `maxObstacles` が 128 です。クリックで置く障害物は半径 1.0・高さ 2.0 の円柱（`addObstacle(p, 1.0f, 2.0f, 0)`。置く位置はクリックした点より 0.5 低くします）です。毎フレーム `tileCache->update(dt, navMesh)` が呼ばれ追加と削除の要求が数フレームかけて反映されます。[タイル キャッシュ](tilecache.md) の `update` の動きが、目で確かめられます。

ここでの注意はタイル キャッシュには、エージェントの高さ・半径・登れる段差が**ワールドの単位のまま**渡される点です（`tcparams.walkableHeight = agentHeight` など）。Solo や Tile のようにボクセルの個数に直して `rcConfig` へ入れるのとは違います。

## スライダーと rcConfig の対応 {#config}

3 つのサンプルに共通の設定は `Sample.cpp` の `drawCommonSettingsUI` と `resetCommonSettings` に書かれています。既定値とスライダーの範囲を挙げます。

- `Rasterization`: `Cell Size`（`cs`。既定 0.3、範囲 0.1〜1.0）と `Cell Height`（`ch`。既定 0.2、範囲 0.1〜1.0）です。ジオメトリを読み込むとその下に `Voxels  W x H`（`rcCalcGridSize` が返す格子の大きさ）が出ます。`cs` を小さくするとこの数字が急に増えるのが分かります。
- `Agent`: `Height`（既定 2.0）、`Radius`（既定 0.6。下限 0.001）、`Max Climb`（既定 0.9）、`Max Slope`（既定 45 度。範囲 0〜90）です。
- `Region`: `Min Region Size`（既定 8）と `Merged Region Size`（既定 20）です。範囲は 0〜150 です。
- `Partitioning`: Watershed（既定）・Monotone・Layers です。
- `Filtering`: `Low Hanging Obstacles`・`Ledge Spans`・`Walkable Low Height Spans` のチェックです。
- `Polygonization`: `Max Edge Length`（既定 12。範囲 0〜50）、`Max Edge Error`（既定 1.3。範囲 0.1〜3）、`Verts Per Poly`（既定 6。範囲 3〜12）です。
- `Detail Mesh`: `Sample Distance`（既定 6）、`Max Sample Error`（既定 1）です。範囲は 0〜16 です。

「ワールドの単位」で並んでいるスライダーを `rcConfig` の「ボクセルの個数」へ直す式は、`Sample_SoloMesh.cpp` の `build()` の冒頭にあります。ゲームに値を移すときはこの式をそのまま使います。

```cpp
// Sample_SoloMesh.cpp の build() の冒頭から、換算の部分を抜き出したもの（変数名は元のまま）
memset(&config, 0, sizeof(config));                         // rcConfig をゼロで初期化する
config.cs = cellSize;                                       // 水平のセルの大きさ。画面の値をそのまま使う
config.ch = cellHeight;                                     // 垂直のセルの大きさ。同じくそのまま
config.walkableSlopeAngle = agentMaxSlope;                  // 登れる傾斜。度のまま
config.walkableHeight = (int)ceilf(agentHeight / config.ch);   // 高さは ch で割って、切り上げる（天井に頭が当たらないように安全側）
config.walkableClimb = (int)floorf(agentMaxClimb / config.ch); // 段差は ch で割って、切り捨てる（登れない段差を登れると誤認しないように）
config.walkableRadius = (int)ceilf(agentRadius / config.cs);   // 半径は cs で割って、切り上げる
config.maxEdgeLen = (int)(edgeMaxLen / cellSize);           // 輪郭の辺の最大の長さは、cs で割ってボクセルの数に
config.maxSimplificationError = edgeMaxError;               // 輪郭の簡略化の許容誤差。ボクセルの単位のまま
config.minRegionArea = (int)rcSqr(regionMinSize);           // 画面の値は一辺。面積にするので 2 乗する
config.mergeRegionArea = (int)rcSqr(regionMergeSize);       // 同じく 2 乗する
config.maxVertsPerPoly = vertsPerPoly;                      // 1 ポリゴンの頂点数の上限
config.detailSampleDist = detailSampleDist < 0.9f ? 0 : cellSize * detailSampleDist;  // 0.9 未満なら詳細メッシュのサンプリングをしない
config.detailSampleMaxError = cellHeight * detailSampleMaxError;                       // 許容誤差は ch の倍数で指定する
```

換算には丸め方向の考え方があります。高さと半径は切り上げ段差は切り捨てです。切り上げは頭が天井に当たるような狭い所を「通れる」と誤認しない安全側、切り捨ては段差を実際より大きく見積もらない安全側です。`minRegionArea` と `mergeRegionArea` は画面の値（一辺の長さ）を 2 乗して、面積（セルの個数）にします。たとえば `Min Region Size` が 8 なら 64 セルより小さい領域は取り除かれます。`Sample Distance` が 0.9 より小さいと詳細メッシュの高さのサンプリングを行いません（0 を渡します）。この値の範囲外に注意が要ります。

画面の `Verts Per Poly` は 12 まで上げられますが、Detour の `DT_VERTS_PER_POLYGON` は 6 です。ソースは「GUI は Detour が扱える数より大きな値を許すので、上限を超えないときだけ Detour のナビメッシュを作る」と書いています（`if (config.maxVertsPerPoly <= DT_VERTS_PER_POLYGON)`）。7 以上にして `Build` を押すと Recast のメッシュ（`Poly Mesh` の表示）は作られても、`Navmesh` の表示もツールも使えません。

### エリアとフラグの割り当て

ビルドの最後にデモはポリゴンのエリア（`polyMesh->areas`）から、ポリゴンのフラグ（`polyMesh->flags`）を決めます。エリアは `SamplePolyAreas` の 6 種類で、フラグは `SamplePolyFlags` です。ゲームで自分のエリアとフラグを決めるときの手本になります。

```cpp
// Sample.h の定義（抜粋）
enum SamplePolyAreas { SAMPLE_POLYAREA_GROUND, SAMPLE_POLYAREA_WATER, SAMPLE_POLYAREA_ROAD,
                       SAMPLE_POLYAREA_DOOR, SAMPLE_POLYAREA_GRASS, SAMPLE_POLYAREA_JUMP };
enum SamplePolyFlags {
  SAMPLE_POLYFLAGS_WALK     = 1 << 0,   // 歩ける（地面・草・道）
  SAMPLE_POLYFLAGS_SWIM     = 1 << 1,   // 泳げる（水）
  SAMPLE_POLYFLAGS_DOOR     = 1 << 2,   // ドアを通れる
  SAMPLE_POLYFLAGS_JUMP     = 1 << 3,   // ジャンプできる
  SAMPLE_POLYFLAGS_DISABLED = 1 << 4,   // 無効にしたポリゴン（Prune Navmesh が使う）
  SAMPLE_POLYFLAGS_ALL      = ~0        // すべて
};
```

地面（`GROUND`）・草（`GRASS`）・道（`ROAD`）のポリゴンには `WALK`、水（`WATER`）には `SWIM`、ドア（`DOOR`）には `WALK | DOOR` が付きます。`Recast` が付けた既定のエリア `RC_WALKABLE_AREA` は `GROUND` に置き換えられます。ジャンプ（`JUMP`）のエリアはオフメッシュ接続にだけ付きポリゴンのフラグは設定しません。

## 描く内容を切り替える（Debug Settings） {#draw-modes}

Properties のパネルの下にある `Draw` のコンボボックスは、ビルドの途中の結果を 1 つずつ見られるようにします。Solo Mesh では次のモードがありまだ作られていないデータのモードは選べません（灰色になります）。ナビメッシュを作る工程の順に見ていくと中身が分かります。

- `Input Mesh`: 読み込んだ三角形のメッシュです。傾きが `Max Slope` を超えた面が歩けない色で塗られます。
- `Voxels` と `Walkable Voxels`: ラスタライズした直後のヘイトフィールドのボクセルです。`cs` と `ch` の粗さがそのまま見えます。
- `Compact`・`Compact Distance`・`Compact Regions`: コンパクト ハイトフィールドです。距離フィールド（壁からの距離）と分割した領域の色を見られます。分割方法を Watershed と Monotone で切り替えて、領域の形の違いを比べられます。
- `Region Connections`: 領域同士のつながりを線で描きます。
- `Raw Contours`・`Both Contours`・`Contours`: 輪郭です。簡略化の前と後を重ねて見られます。`Max Edge Error` を変えると簡略化の度合いが変わります。
- `Poly Mesh` と `Poly Mesh Detail`: ポリゴンのメッシュと詳細メッシュです。
- `Navmesh`・`Navmesh Invis`・`Navmesh Trans`・`Navmesh BVTree`・`Navmesh Nodes`: Detour のナビメッシュです。`Invis` はジオメトリを隠したナビメッシュだけ `Trans` は半透明、`BVTree` はタイルの中の BV ツリー（ポリゴンの範囲を絞る木）、`Nodes` は経路探索のノードを描きます。

Tile Mesh ではこれに `Navmesh Portals`（タイルの境目のつながり）が加わります。Temp Obstacles は `Navmesh` 系の 6 つ（`Portals` を含む）と `Input Mesh`、`Cache Bounds`（キャッシュしたタイルの範囲）のラジオボタンです。

## ツール {#tools}

選べるツールはサンプルによって違います。Tools のパネルのラジオボタンに並ぶ名前は、次のとおりです。

- Solo Mesh: `Test Navmesh`・`Prune Navmesh`・`Create Off-Mesh Connections`・`Create Convex Volumes`・`Create Crowds`
- Tile Mesh: 上の 5 つに `Create Tiles` が加わります
- Temp Obstacles: `Test Navmesh`・`Highlight Tile Cache`・`Create Temp Obstacles`・`Create Off-Mesh Connections`・`Create Convex Volumes`・`Create Crowds`（`Prune Navmesh` は選べません）

### Create Convex Volumes（`Tool_ConvexVolume.cpp`） {#tool-convex}

マップに凸多角形の領域を描いて、そこに含まれるボクセルへエリアを割り当てます。操作は点を順にクリックして最後に赤い点（最後に置いた点）をもう一度クリックして確定する形です。置いた点の凸包（外側を囲む最小の凸多角形）が領域になります。`Shift` を押しながら描いた領域の内側をクリックすると、その領域を消します。

領域の高さは置いた点の最も低い高さから `Shape Descent`（下に下げる量）を引いたところを下端にして、そこから `Shape Height`（領域の高さ）を足した高さです。`Poly Offset` を 0.01 より大きくすると、多角形を外側へ広げた形（`rcOffsetPoly`）で登録されます。領域のエリアは `Ground`・`Water`・`Road`・`Door`・`Grass`・`Jump` から選びます。`Clear Shape` で描きかけの点を消します。

描いた領域はビルドのとき `rcMarkConvexPolyArea` でコンパクト ハイトフィールドに印付けされます。[ボクセル化とフィルター](voxelize.md#areas) の印付けの実験になります。ビルドを押し直すまでナビメッシュには反映されません。

### Create Off-Mesh Connections（`Tool_OffMeshConnection.cpp`） {#tool-offmesh}

2 点をクリックしてオフメッシュ接続を足します。1 回目のクリックが始点、2 回目が終点です。`Bidirectional` のチェックで双方向か一方通行かを選べます。接続の半径は画面の `Radius`（エージェントの半径）です。エリアとフラグは `JUMP` が付きます。`Shift` を押しながら端点の近く（エージェントの半径以内）をクリックすると、その接続を消します。[ナビメッシュ](navmesh.md#offmesh) のオフメッシュ接続の実験です。ビルドのときに接続の情報が `dtNavMeshCreateParams` に渡されます。

### Test Navmesh（`Tool_NavMeshTester.cpp`） {#tool-tester}

ナビメッシュに問い合わせをして、結果を描画します。始点と終点はマップ上のクリックで置きます。**左クリックが終点、`Shift` を押しながらの左クリックが始点**です（画面上部の説明は `LMB+SHIFT: Set start location  LMB: Set end location` です）。

`Set Start` と `Set End` のボタンは見た目に反して「ランダムな点を置く」ボタンです（`findRandomPoint`）。`Random Points` はランダムな点を 64 個（`MAX_RAND_POINTS`）まとめて描き `Random Points Around Path Start` は、始点を中心にした円の中のランダムな点（`findRandomPointAroundCircle`。半径はエージェントの半径の 30 倍）を描きます。

モードは次のとおりです。それぞれが[問い合わせ](query.md)の関数に対応します。

- `Pathfind Follow`: `findPath` で廊下を求めその上を 0.5 ずつ歩いて追従する（ステアリングの目標の取得と `moveAlongSurface` を繰り返します）。Space を押すたびに 1 歩ずつ進みます
- `Pathfind Straight`: `findStraightPath`。`Vertices at crossings`（交差する点の頂点）として、`None`・`Area`・`All` を選べます（`DT_STRAIGHTPATH_AREA_CROSSINGS`・`DT_STRAIGHTPATH_ALL_CROSSINGS`）
- `Pathfind Sliced`: スライスの経路探索（`initSlicedFindPath` など）
- `Distance to Wall`: `findDistanceToWall`
- `Raycast`: `raycast`
- `Find Polys in Circle`: `findPolysAroundCircle`
- `Find Polys in Shape`: `findPolysAroundShape`
- `Find Local Neighborhood`: `findLocalNeighbourhood`（半径はエージェントの半径の 20 倍）

フィルターの設定は `Include Flags` と `Exclude Flags` のチェック（Walk・Swim・Door・Jump）で、`dtQueryFilter` の `includeFlags` と `excludeFlags` にそのまま対応します。既定は全部を含めて `DISABLED` だけを外し、除外は何も指定しません。エリアのコストはコンストラクターではなく `init` で登録され `Ground` が 1.0、`Water` が 10.0、`Road` が 1.0、`Door` が 1.0、`Grass` が 2.0、`Jump` が 1.5 です。水を避けて草を嫌う経路になるので、`Swim` を除外したりコストを変えたりして、経路の変わり方を見るとフィルターの理解が深まります。

これらのコストはゲームで自分のエリアを決めるときの出発点にできます。ただし、コストは `dtQueryFilter` 側の設定でナビメッシュのデータには入りません。ゲームでもキャラクターの種類ごとにフィルターを用意します。

### Prune Navmesh（`Tool_NavMeshPrune.cpp`） {#tool-prune}

マップ上でクリックした地点から、つながっているポリゴンをスタックを使った探索（`floodNavmesh`）でたどって選びます。`Prune Unselected` を押すと選ばれなかったポリゴンに `SAMPLE_POLYFLAGS_DISABLED` が付き無効になります（`disableUnvisitedPolys`。内部で `dtNavMesh::setPolyFlags` を呼びます）。ポリゴンを消すのではなくフラグを無効にする方式です。到達できない島（マップの外の小さな足場など）を取り除く用途です。`Clear Selection` で選択を解除します。ゲームではビルドのあとの後処理として、ここで見たような「島の除去」を自分で書くことになります。

### Create Tiles（Tile Mesh のみ） {#tool-tiles}

`Create All` と `Remove All` のボタンで全タイルの作成と削除をします。マップ上の左クリックでそのタイルだけを作り直し、`Shift` を押しながらクリックすると、そのタイルを削除します。タイルの座標は `(2,3)` のような表示が地面の上に出ます。タイルの境目の処理を見て確かめるのに向きます。

### Highlight Tile Cache と Create Temp Obstacles（Temp Obstacles のみ） {#tool-temp}

`Highlight Tile Cache` はクリックしたタイルのキャッシュを `Draw Areas`・`Draw Regions`・`Draw Contours`・`Draw Mesh` のどれかで描きます。層ごとの内部データを調べるのに使えます。`Create Temp Obstacles` は左クリックで円柱の障害物を置き `Shift` を押しながらクリックして消します。`Remove All` で全部消します。

### Create Crowds（`Tool_Crowd.cpp`） {#tool-crowd}

[DetourCrowd](crowd.md) の実験場です。モードはエージェントを作る・消す（`Create Agents`。左クリックで作り `Shift` を押して消します）、目的地を動かす（`Move Target`。`Shift` を押しながらだと速度を直接指定します。この指定は経路探索を通りません）、エージェントを選ぶ（`Select Agent`）、ポリゴンの通行を切り替える（`Toggle Polys`）の 4 つです。Space でシミュレーションの実行と停止、1 で 1 ステップ進めます（起動時は実行中です）。

エージェントの最大数は 128 体です。作られるエージェントは半径と高さが画面の `Radius` と `Height`、最大の加速度 8.0、最大の速さ 3.5、衝突を調べる範囲は半径の 12 倍、経路を最適化する範囲は半径の 30 倍です。`Options` の欄のチェックは `updateFlags` に対応します（`Optimize Visibility`・`Optimize Topology`・`Anticipate Turns`・`Obstacle Avoidance`・`Separation`）。既定は `Separation` 以外がオンです。`Avoidance Quality`（0〜3。既定 1）が回避の設定の番号に対応し、`Separation Weight` の既定は 2.0 です。

ソースを読むとデモは回避の設定を 4 種類、次の値で登録しています。いずれも `velBias` は 0.5 で、ほかの重みは群衆の既定のままです。

| 番号 | `adaptiveDivs` | `adaptiveRings` | `adaptiveDepth` |
| --- | --- | --- | --- |
| 0（低） | 5 | 2 | 1 |
| 1 | 5 | 2 | 2 |
| 2 | 7 | 2 | 3 |
| 3（高） | 7 | 3 | 3 |

デバッグの描画は選んだエージェントのための欄（`Show Corners`・`Show Collision Segments`・`Show Path`・`Show VO`・`Show Path Optimization`・`Show Neighbors`）と、全体のための欄（`Show Labels`・`Show Prox Grid`・`Show Nodes`・`Show Perf Graph`・`Show Detail All`）に分かれます。回避の動きを理解するには 1 体を選んで `Show VO`（速度の候補とペナルティ）を見るのが近道です。

## 入力のジオメトリと設定ファイル {#input}

デモは `.obj` 形式の三角形メッシュを読み込みます（`InputGeom.cpp`）。サンプルのメッシュが `RecastDemo/Bin/Meshes` に入っています（`dungeon.obj`・`nav_test.obj`・`undulating.obj`）。自分のゲームのレベルを `.obj` に書き出して、同じフォルダーに置けば実際のジオメトリでパラメーターを試せます。`.obj` のうち読むのは頂点（`v`）と面（`f`）だけです。

`.gset` はメッシュの名前・ビルドの設定・オフメッシュ接続・凸多角形の領域を書いた、テキストの設定ファイルです。拡張子で `.obj` と見分けます。行の頭の文字が種類を示します。`f` はメッシュのファイル名、`s` はビルドの設定（セルの大きさから始まる 21 個の値）、`c` はオフメッシュ接続（始点・終点・半径・双方向か・エリア・フラグ）、`v` は凸多角形の領域（頂点数・エリア・高さの範囲、続けて頂点の座標）です。ツールで作ったオフメッシュ接続や凸領域は、**9 キー**で `.gset` に保存できます。ゲームのレベルごとにビルドの設定とエリアの指定を設定ファイルにまとめておく使い方です。

ナビメッシュの保存は `Sample::saveAll` と `loadAll` が行います。Solo は `solo_navmesh.bin`、Tile は `all_tiles_navmesh.bin`、Temp Obstacles は `all_tiles_tilecache.bin` に書き形式は [ナビメッシュ](navmesh.md#save-load) で説明したとおりです。

## ゲームでの使いどころ {#use}

パラメーターの決定に使います。自分のゲームのレベルの `.obj` を読み込みエージェントの寸法をゲームの値に合わせて、`cs` を粗くしてポリゴンの数とビルドの時間を確かめます。`Draw` を `Voxels` → `Compact Regions` → `Contours` → `Poly Mesh` の順に切り替えて、細い通路や段差がどの工程で消えているかを探します。ナビメッシュの見た目（崖の縁・階段・狭い通路）を確認してから、その値をゲームのビルドの設定にします。ライブラリの組み込みで迷ったら、デモのソースの対応する関数を手本として読めます。

## テスト ケース {#test-cases}

**T** キーでテスト ケースのウィンドウが開きます（`TestCase.cpp`）。`RecastDemo/Bin/TestCases` に `nav_mesh_test.txt`・`movement_test.txt`・`raycast_test.txt` が入っています。テキストの行は `s`（サンプルの名前）、`f`（メッシュのファイル名）、`pf`（経路探索のテスト）、`rc`（レイキャストのテスト）で、ナビメッシュに問い合わせた結果の速さを測るために使われます。このサイトではテスト ケースの中身までは読んでいません。

## 解説しなかったもの {#skipped}

RecastDemo の描画の基盤（`DebugUtils`。[デバッグ描画](debugutils.md)で別に説明しています）、画面の GUI の細かい実装（`SampleInterfaces.cpp`・`imguiHelpers`・`main.cpp` の描画の部分）、`PartitionedMesh`（チャンク分割した三角形の空間分割。1 チャンクに最大 256 個の三角形を入れて、レイキャストなどを速くします）、`ValueHistory`（性能のグラフ）はこのサイトでは読んでいません。公式のリポジトリのソースを直接ご覧ください。また、ここで説明した画面の項目は読んだ時点のソース（`RecastDemo` の `main` ブランチ）に基づきます。バージョンによって名前や並びが変わることがあります。

## よくあるミス {#mistakes}

??? failure "デモで良い結果になった値をそのままゲームに移すと、結果が違う"
    デモの画面の値は `rcConfig` の値ではなく、ワールドの単位（`cs` やエージェントの高さ）です。ボクセルの単位に換算する式（高さと段差は `ch` で割る半径は `cs` で割る。丸め方向も決まっている）をゲーム側でも同じにします。前の節の `config` の換算がそのまま使えます。

??? failure "Verts Per Poly を上げたら、ツールが動かなくなった"
    `Verts Per Poly` が 6 を超えると、Detour のナビメッシュは作られません（`DT_VERTS_PER_POLYGON` が 6 のため）。`Poly Mesh` は描けても `Navmesh` の表示もツールも使えなくなります。6 以下に戻して `Build` を押し直します。

??? failure "凸領域やオフメッシュ接続を描いたのに、ナビメッシュに反映されない"
    これらはビルドのときに読み込まれます。描いたあとで `Build` を押し直します。Tile Mesh では `Build All Tiles` がオフだとそのタイルを作り直すまで反映されません。

??? failure "ゲームの座標系で、デモのメッシュと向きが合わない"
    デモは右手系・Y が上・時計回りが表（公式の FAQ の記述）の前提です。左手系のゲームで使うときの扱いは[ナビメッシュとは](overview.md) の注記を参照してください。

## これだけ覚える

!!! abstract "まとめ"
    - [x] RecastDemo は、パラメーターと問い合わせと群衆の動きを画面で確かめる実験場
    - [x] サンプルは 3 つ。ツールはサンプルごとに違い共通は Test Navmesh・Off-Mesh・Convex Volumes・Crowds など
    - [x] 画面の値はワールドの単位。`rcConfig` への換算式（`ch` と `cs` で割る面積は 2 乗）がソースにある
    - [x] `Draw` のコンボボックスで、ボクセルから輪郭、ポリゴンまで工程ごとに見られる
    - [x] 自分のレベルを `.obj` で読み込んで、パラメーターを決めてからゲームに移す
    - [x] 実装の手本としても、ソースが読める

## 関連ページ

- [Recast & Detour](index.md)
- [導入と組み込み](integration.md)
- [rcConfig の全パラメータ](config.md)
- [Recast：ナビメッシュを作る](build.md)
- [DetourCrowd：群衆と回避](crowd.md)
- [デバッグ描画](debugutils.md)

## 参考資料

- RecastDemo のソース（<https://github.com/recastnavigation/recastnavigation> の `RecastDemo/Source` と `RecastDemo/Include`）。読んだ範囲は `main.cpp`（操作とパネル）、`Sample.cpp`（共通の設定・保存と読み込み）、`Sample_SoloMesh.cpp`（ビルドの工程）、`Sample_TileMesh.cpp` と `Sample_TempObstacles.cpp`（設定欄とツール）、`Tool_*.cpp` の 5 つ（ConvexVolume・OffMeshConnection・NavMeshTester・NavMeshPrune・Crowd）、`InputGeom.cpp`（`.obj` と `.gset`）です。
- 読んでいない範囲: `TileMesh` と `TempObstacles` のビルドの内部（`buildTile` の全工程と `dtTileCache` の構築）、`TestCase.cpp` の実行の中身、`SampleInterfaces.cpp`、`PartitionedMesh.cpp`、`ValueHistory.cpp`、`imguiHelpers.h`。
