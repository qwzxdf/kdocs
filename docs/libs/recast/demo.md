---
title: RecastDemo で試す
tags:
  - 外部ライブラリ
  - AI
---

# RecastDemo で試す

パラメーターは数字を読んでも実感が湧きません。`cs` を 0.1 変えたとき `walkableClimb` を足したときナビメッシュのどこが変わるのか。それをスライダーを動かして確かめられるのが、リポジトリに入っている **RecastDemo** です。

このページでは RecastDemo の構成と各ツールで確かめられることを説明します。ライブラリを自分のゲームに組み込むときの実装の手本としても、ソースが読めます。

!!! tip "ポイント"
    RecastDemo にはナビメッシュの作り方が違う 3 つのサンプル（Solo Mesh・Tile Mesh・Temp Obstacles）と、5 つのツールがあります。サンプルのスライダーが `rcConfig` の値に対応します。経路探索（`dtNavMeshQuery`）と群衆（`dtCrowd`）の動きを画面で確かめられるので、パラメーターを決める前の実験場に向きます。

!!! info "このページを読む前に"
    - [導入と組み込み](integration.md)（RecastDemo のビルド）
    - [rcConfig の全パラメータ](config.md)（スライダーに対応する値）

## 3 つのサンプル

起動すると左にサンプルを選ぶ欄があります。サンプルが違うとナビメッシュの作り方と使えるツールが変わります。

### Solo Mesh

1 枚のナビメッシュを一括で作ります。[Recast：ナビメッシュを作る](build.md) で説明した基本の工程が、そのまま入っています（`Sample_SoloMesh.cpp`）。ビルドの設定をスライダーで調整し、`Build` を押します。小さなマップや工程の理解に向きます。

設定の欄は `rcConfig` の項目にほぼ 1 対 1 で対応します。ボクセルの大きさ（`cs` と `ch`）、エージェントの高さ・半径・登れる段差・登れる傾斜、領域の最小の大きさ結合する大きさ輪郭の簡略化（辺の長さと許容誤差）、1 ポリゴンの頂点数、詳細メッシュのサンプリング間隔と許容誤差です。領域分割は watershed・monotone・layers から選べます。エージェントの値は欄のほかに標準の高さと半径で、画面に円柱が描かれ大きさの目安になります。

### Tile Mesh

タイルに分けて作ります。[タイルメッシュ](tiled.md) の `buildTile` と `buildAllTiles` の元のコードが入っています（`Sample_TileMesh.cpp`）。`tileSize` の欄がありタイルの数と 1 タイルあたりのポリゴンのビット数（`maxTiles` と `maxPolys`）が、画面に表示されます。マップ上のクリックでそのタイルを作り直し、Shift を押しながらのクリックで、そのタイルを削除します。`Create All` と `Remove All` のボタンもあります。タイルの境目の処理が見て確かめられます。

### Temp Obstacles

タイル キャッシュを使った動的な障害物のサンプルです（`Sample_TempObstacles.cpp`）。層に分けて圧縮したデータを預けクリックで円柱の障害物を置いたり消したりできます。[タイル キャッシュ](tilecache.md) の `update` の動き（数フレームかけての反映）が、目で確かめられます。層の数、圧縮後と圧縮前のメモリ、再構築の時間とピークのメモリも画面に出ます。

## ツール

サンプルを選ぶと左の欄にツールの選択肢が出ます。公式のソースでツールの種類は次の 5 つです。

### Create Convex Volumes（`Tool_ConvexVolume.cpp`）

マップに凸多角形の領域を描いて、そこに含まれる領域へエリアを割り当てます。エリアは Ground・Water・Road・Door・Grass・Jump から選べます。描いた領域の高さ（Shape Height）、下の深さ（Shape Descent）、多角形の広げ具合（Poly Offset）を調整できます。ビルドのときに `rcMarkConvexPolyArea` でコンパクト高さフィールドにエリアが付きます。[ボクセル化とフィルター](voxelize.md#areas) の印付けの実験になります。

### Create Off-Mesh Connections（`Tool_OffMeshConnection.cpp`）

2 点をクリックしてオフメッシュ接続を足します。`Bidirectional` のチェックで双方向か一方通行かを選べます。[ナビメッシュ](navmesh.md#offmesh) のオフメッシュ接続の実験です。

### Test Navmesh（`Tool_NavMeshTester.cpp`）

ナビメッシュに問い合わせをして、結果を描画します。モードは次のとおりです。それぞれが[問い合わせ](query.md) の関数に対応します。

- Pathfind Follow: `findPath` で廊下を求めその上を歩いて追従する
- Pathfind Straight: `findStraightPath`。`straightPathOptions` として交差点の頂点をなし・エリア・全部から選べる（`DT_STRAIGHTPATH_AREA_CROSSINGS`・`ALL_CROSSINGS`）
- Pathfind Sliced: スライスの経路探索（`initSlicedFindPath` など）
- Distance to Wall: `findDistanceToWall`
- Raycast: `raycast`
- Find Polys in Circle: `findPolysAroundCircle`
- Find Polys in Shape: `findPolysAroundShape`
- Find Local Neighborhood: `findLocalNeighbourhood`

`Set Start` と `Set End` で始点と終点を置きます。`Include Flags` と `Exclude Flags` のチェックはフィルターの `includeFlags` と `excludeFlags` にそのまま対応します（Walk・Swim・Door・Jump）。`Random Points` は `findRandomPoint` の結果をまとめて描きます。フラグを切り替えて経路がどう変わるかを見ると、フィルターの理解が深まります。

### Prune Navmesh（`Tool_NavMeshPrune.cpp`）

マップ上でクリックした地点から、つながっているポリゴンをたどって選びます。`Prune Unselected` を押すと選ばれなかったポリゴン（`disableUnvisitedPolys`）が、無効になります。ポリゴンを消すのではなく `dtNavMesh` のフラグを無効にする方式です。到達できない島（マップの外の小さな足場など）を取り除く用途です。ゲームではここで見たような「島の除去」をビルドのあとの後処理として、自分で書くことになります。`Clear Selection` で選択を解除します。

### Crowd（`Tool_Crowd.cpp`）

[DetourCrowd](crowd.md) の実験場です。モードはエージェントを作る（Create Agents）、目的地を動かす（Move Target）、エージェントを選ぶ（Select Agent）、ポリゴンの通行を切り替える（Toggle Polys）です。`Optimize Visibility`・`Optimize Topology`・`Anticipate Turns`・`Obstacle Avoidance`・`Separation` のチェックが、`updateFlags` に対応し `Avoidance Quality`（0〜3）が回避の設定の番号に対応します。

ソースを読むとデモは回避の設定を 4 種類、次の値で登録しています。いずれも `velBias` は 0.5 で、ほかの重みは群衆の既定のままです。

| 番号 | `adaptiveDivs` | `adaptiveRings` | `adaptiveDepth` |
| --- | --- | --- | --- |
| 0（低） | 5 | 2 | 1 |
| 1 | 5 | 2 | 2 |
| 2 | 7 | 2 | 3 |
| 3（高） | 7 | 3 | 3 |

デバッグの描画は「Show Corners」「Show Collision Segments」「Show Path」「Show VO」（速度の候補とペナルティ）「Show Neighbors」「Show Prox Grid」「Show Perf Graph」などのチェックで、切り替えます。回避の動きを理解するには 1 体を選んで、`Show VO` を見るのが近道です。

## 入力のジオメトリ

デモは `.obj` 形式の三角形メッシュを読み込みます（`InputGeom.cpp`）。`.gset` というメッシュのファイル名・ビルドの設定・オフメッシュ接続・凸多角形の領域を書いた、テキストの設定ファイルも読めます（拡張子で、`.obj` と `.gset` を見分けます）。サンプルのメッシュが `RecastDemo/Bin/Meshes` に入っています（`dungeon.obj`・`nav_test.obj`・`undulating.obj`）。自分のゲームのレベルを `.obj` に書き出して、読み込めば実際のジオメトリで、パラメーターを試せます。

ナビメッシュの保存は `Sample::saveAll` と `loadAll` が、[ナビメッシュ](navmesh.md#save-load) で説明した形式で行います。

## ゲームでの使いどころ

パラメーターの決定に使います。自分のゲームのレベルの `.obj` を読み込みエージェントの寸法をゲームの値に合わせて、`cs` を粗くしてポリゴンの数とビルドの時間を確かめます。ナビメッシュの見た目（崖の縁・階段・狭い通路）を確認してから、その値をゲームのビルドの設定にします。ライブラリの組み込みで迷ったら、デモのソースの対応する関数を手本として読めます。

## 解説しなかったもの

RecastDemo の描画の基盤（`DebugUtils`）、画面の GUI の実装（`SampleInterfaces.cpp`・`main.cpp`）、`TestCase`（テスト ケースの実行）、`PartitionedMesh`（チャンク分割した三角形の空間分割）、`ValueHistory`（性能のグラフ）はこのサイトでは読んでいません。公式のリポジトリのソースを直接ご覧ください。

## よくあるミス

??? failure "デモで良い結果になった値をそのままゲームに移すと、結果が違う"
    デモの値は `rcConfig` の値ではなく、ワールドの単位（`cs` やエージェントの高さ）です。ボクセルの単位に換算する式（高さは `ch` で割る半径は `cs` で割る）をゲーム側でも同じにします（[rcConfig](config.md)）。

??? failure "ゲームの座標系で、デモのメッシュと向きが合わない"
    デモは右手系・Y が上・時計回りが表（公式の FAQ の記述）の前提です。左手系のゲームで使うときの扱いは[ナビメッシュとは](overview.md) の注記を参照してください。

## これだけ覚える

!!! abstract "まとめ"
    - [x] RecastDemo は、パラメーターと問い合わせと群衆の動きを画面で確かめる実験場
    - [x] サンプルは 3 つ。ツールは凸領域・オフメッシュ・テスト・プルーン・群衆の 5 つ
    - [x] 自分のレベルを `.obj` で読み込んで、パラメーターを決めてからゲームに移す
    - [x] 実装の手本としても、ソースが読める

## 関連ページ

- [Recast & Detour](index.md)
- [導入と組み込み](integration.md)
- [rcConfig の全パラメータ](config.md)
- [DetourCrowd：群衆と回避](crowd.md)
