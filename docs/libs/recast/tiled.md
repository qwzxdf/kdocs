---
title: タイルメッシュ
tags:
  - 外部ライブラリ
  - AI
---

# タイルメッシュ

1 枚のナビメッシュは小さなマップなら手軽です。ところが、大きなマップでは困ります。生成に時間がかかりメモリも食い 1 か所を直すだけで全体を作り直すことになります。ポリゴンの頂点番号が 16 ビットなので、1 枚に入る頂点数にも限りがあります。

そこで、世界を格子状の**タイル**に区切って、タイルごとにナビメッシュを作ります。このページではタイルに分けて作る手順（余白・範囲・領域分割）と Detour に渡すときの `maxTiles` と `maxPolys` の決め方を説明します。

!!! tip "ポイント"
    タイルは `tileSize` ボクセル四方の正方形です。作るときは外周に `borderSize` の余白を足した範囲で、ボクセル化します。余白は `walkableRadius + 3` が公式のサンプルの値です。タイルを足すときは `dtNavMesh::addTile`、作り直すときは先に `removeTile` します。タイルとタイルの中のポリゴンを区別する ID は、合わせて 22 ビットを分け合います。動く障害物にはレイヤーに分けるタイル キャッシュを使います。

## なぜタイルに分けるのか

公式のドキュメントはタイルのナビメッシュを「より複雑に使うことになるが、大きくて動的な環境に向いている」と説明しています。さらに、タイルに分けることで再ベイク（一部だけの作り直し）、階層的な経路計画、データのストリーミングといった Detour の機能が使えるようになります。利点を 3 つに分けて説明します。

1 つ目は部分的な作り直しです。マップの一部が変わったときその部分のタイルだけを作り直せます。作る範囲が小さいほど速く終わります。2 つ目はストリーミングです。遠くのタイルを読み込まずプレイヤーの周りのタイルだけをメモリに置けます。3 つ目は並列化の余地です。タイルはお互いに独立しているので、タイルごとに別のスレッドで作れます（公式のロードマップの「スレッド」の項目も、タイルごとの生成が並列化しやすいと書いています）。

欠点は手間です。タイルの境界でナビメッシュがつながるように余白を足し、座標を合わせる必要があります。

## タイルの大きさ

`tileSize` はボクセルの個数です。RecastDemo ではスライダーで 16〜1024 の範囲で、16 の倍数に丸めています。ワールドの長さに直すと、次の式です。

$$
L_{\text{tile}} = s_t \, c_s
$$

$L_{\text{tile}}$ はタイル 1 枚の一辺（m）、$s_t$ は `tileSize`（ボクセルの個数）、$c_s$ は `cs`（1 ボクセルの水平の大きさ、m）です。たとえば、`tileSize = 64`、`cs = 0.3` なら $64 \times 0.3 = 19.2$ m で、1 枚が 19.2 m 四方です。

小さなタイルは作り直しが速く、ストリーミングもしやすいのですが、タイルの数が増えます。境界の数も増えるので境界で二重に作るぶんが無駄になり実行時には、隣のタイルとのつながりを調べる処理が増えます。大きなタイルは逆です。公式のドキュメントには推奨のタイルの大きさは書かれていません。サンプルではレイヤー分割を小〜中サイズのタイルに向く、としています（[領域](polygonize.md#layers)）。

格子の枚数は次のように求めます。RecastDemo と同じ式です。

```cpp
// 範囲全体のボクセル数（rcCalcGridSize の結果）
int grid_w = 0, grid_h = 0;
rcCalcGridSize(bmin, bmax, cell_size, &grid_w, &grid_h);

// タイルの枚数。端数の分も 1 枚と数える（切り上げ）
const int tile_w = (grid_w + tile_size - 1) / tile_size;
const int tile_h = (grid_h + tile_size - 1) / tile_size;

// タイル 1 枚のワールドの長さ
const float tile_world_size = tile_size * cell_size;
```

たとえば、1000 m × 1000 m のマップを `cs = 0.3`、`tileSize = 64` で作ると格子は約 3333 × 3333 で、タイルは $\lceil 3333 \div 64 \rceil = 53$ 枚ずつの $53 \times 53 = 2809$ 枚です（端のタイルは小さく、切り上げ）。

## タイルの ID の分け方

Detour のポリゴンの参照（`dtPolyRef`）は、32 ビットの整数で塩（salt）・タイルの番号・タイル内のポリゴンの番号を詰めています。RecastDemo のコメントによると、タイルとポリゴンを区別するために使えるのは、**22 ビット**です（残りはタイルの世代を表す塩）。

```cpp
// RecastDemo と同じ決め方。tile_w * tile_h はタイルの枚数
int tile_bits = std::min(
    static_cast<int>(ilog2(nextPow2(tile_w * tile_h))), 14);  // タイルの番号に使うビット数
int poly_bits = 22 - tile_bits;                               // 残りが、ポリゴンの番号
const int max_tiles = 1 << tile_bits;                         // dtNavMeshParams::maxTiles
const int max_polys_per_tile = 1 << poly_bits;                // dtNavMeshParams::maxPolys
```

タイルの枚数が 2809 なら 2 の累乗に切り上げて 4096（12 ビット）、残りが 10 ビットで 1 タイルのポリゴンは 1024 個までです。タイルの数が多いとポリゴンの上限が小さくなるというトレードオフです。タイルの番号のビットは最大 14 にしています。足りなくなったら `DT_POLYREF64` で 64 ビットの参照にすることもできます（[導入と組み込み](integration.md)）。

動的な障害物のサンプル（`Sample_TempObstacles.cpp`）は 1 つのタイルの位置に複数のレイヤーが載るので、タイルの枚数に想定するレイヤー数（`EXPECTED_LAYERS_PER_TILE` = 4）を掛けて、ビット数を決めています。

## 1 枚のタイルを作る

公式の `buildTileMesh` の流れを読みやすく書き直します。1 枚のナビメッシュの手順（[Recast：ナビメッシュを作る](build.md)）との違いは、範囲と余白と領域分割の 3 点です。**コンパイルしていません。**

```cpp
// タイル (tx, tz) 用の rcConfig を作る。base は、全体で共通の値を入れた設定
rcConfig MakeTileConfig(const rcConfig& base, const float* world_min, int tx,
                        int tz, int tile_size) {
  rcConfig cfg = base;
  cfg.tileSize = tile_size;                   // タイルの大きさ [vx]
  cfg.borderSize = cfg.walkableRadius + 3;    // 余白 [vx]。公式のサンプルの値
  // ボクセル化する格子は、タイルの両側に余白を足した大きさ
  cfg.width = cfg.tileSize + cfg.borderSize * 2;
  cfg.height = cfg.tileSize + cfg.borderSize * 2;

  // タイル本体の範囲 [wu]
  const float tile_world = tile_size * cfg.cs;
  cfg.bmin[0] = world_min[0] + tx * tile_world;
  cfg.bmin[2] = world_min[2] + tz * tile_world;
  cfg.bmax[0] = cfg.bmin[0] + tile_world;
  cfg.bmax[2] = cfg.bmin[2] + tile_world;
  // 余白の分だけ、範囲を外側に広げる。入力の三角形も、この範囲で集める
  cfg.bmin[0] -= cfg.borderSize * cfg.cs;
  cfg.bmin[2] -= cfg.borderSize * cfg.cs;
  cfg.bmax[0] += cfg.borderSize * cfg.cs;
  cfg.bmax[2] += cfg.borderSize * cfg.cs;
  // 高さ方向 (y) の範囲は、base の bmin[1] と bmax[1] をそのまま使う
  return cfg;
}
```

**余白**が必要な理由は 2 つあります。1 つ目は隣のタイルとの境目で、ナビメッシュがつながるようにするためです。境目の近くの障害物による縮小（`rcErodeWalkableArea`）は、境目の外側にある障害物の影響も受けます。外側の三角形を含めてボクセル化しないと境目だけ縮小が足りなくなります。2 つ目は `rcFilterLedgeSpans` が高さフィールドの外周を崖として扱うからです（[フィルター](voxelize.md#filters)）。外周の余白の部分はあとで切り捨てられます。

公式のサンプルのコメントには重要な注意があります。入力の三角形はタイル本体の範囲ではなく、**余白を足した範囲**で集めてください。地形をタイルに分けているなら隣のタイルの三角形も渡す必要があります。単純には 8 つの隣すべてを渡すか余白の範囲に重なる部分だけを渡します。余白の領域にはポリゴンも輪郭も作られません。

あとは 1 枚のナビメッシュと同じ流れで、ボクセル化・フィルター・コンパクト化・縮小・領域分割・輪郭・ポリゴン・詳細・`dtCreateNavMeshData` を行います。違うのは次の 3 点です。

1. 領域分割は `rcBuildRegions(ctx, chf, cfg.borderSize, ...)` のように `borderSize` を渡します（0 ではありません）。
2. 輪郭が 0 個ならそのタイルは空です（歩ける場所がない）。`nullptr` を返して作らないことにします。
3. `dtNavMeshCreateParams` に `tileX`・`tileY`・`tileLayer`（通常 0）を入れます。ポリゴンメッシュの頂点数が 0xffff 以上なら頂点番号が 16 ビットに収まらず、失敗します。

```cpp
  // dtCreateNavMeshData に、タイルの位置を教える（1 枚のメッシュのときは 0 のまま）
  params.tileX = tx;
  params.tileY = tz;
  params.tileLayer = 0;  // 層が 1 つなら 0。複数の層は、下の「レイヤー」で
```

## ナビメッシュに足す・外す・作り直す

タイルのデータができたら `dtNavMesh` に足します。初期化は 1 枚のときの `init(data, size, flags)` ではなく、タイルの設定を渡す `init(const dtNavMeshParams*)` です。

```cpp
dtNavMeshParams nav_params;
rcVcopy(nav_params.orig, world_min);          // タイル格子の原点 [wu]。タイル (0, 0) の最小の角
nav_params.tileWidth = tile_size * cell_size;   // タイル 1 枚の幅 [wu]
nav_params.tileHeight = tile_size * cell_size;  // タイル 1 枚の奥行き [wu]
nav_params.maxTiles = max_tiles;                // 同時に持てるタイルの数の上限
nav_params.maxPolys = max_polys_per_tile;       // 1 タイルのポリゴンの上限

dtNavMesh* nav = dtAllocNavMesh();
if (!nav || dtStatusFailed(nav->init(&nav_params))) { /* 失敗 */ }

// タイルを足す。DT_TILE_FREE_DATA: データの解放を、ナビメッシュに任せる
dtStatus st = nav->addTile(tile_data, tile_size_bytes, DT_TILE_FREE_DATA, 0, nullptr);
if (dtStatusFailed(st)) dtFree(tile_data);  // 失敗したら、自分で解放する
```

タイルを作り直すときは古いタイルを先に外します。RecastDemo の `buildTile` は次の順です。

```cpp
// 1) 位置からタイルの番号を求める
int tx = static_cast<int>((pos[0] - world_min[0]) / tile_world_size);
int tz = static_cast<int>((pos[2] - world_min[2]) / tile_world_size);

// 2) 新しいデータを作る（nullptr なら、そのタイルは空）
unsigned char* data = BuildTileMesh(tx, tz, &data_size);

// 3) 古いタイルを外す（なければ、何も起きない）。データはナビメッシュが解放する
nav->removeTile(nav->getTileRefAt(tx, tz, 0), nullptr, nullptr);

// 4) 新しいタイルを足す
if (data) {
  if (dtStatusFailed(nav->addTile(data, data_size, DT_TILE_FREE_DATA, 0, nullptr)))
    dtFree(data);
}
```

`getTileRefAt` はそこにタイルがなければ 0 を返します。`removeTile(0, ...)` は何もしません。足す側は同じ位置に既存のタイルがあると失敗するので（`DT_ALREADY_OCCUPIED` に相当）、必ず先に外します。外したタイルのデータが別のタイルの再利用に要るなら `removeTile` の第 2、第 3 引数でデータとサイズを受け取れます。

## レイヤー {#layers}

2 階建ての建物のように同じ xz の位置に高さの違う歩ける面が重なる場所があります。1 つのタイルの 1 つの高さフィールドには、重なりの全部が入りますが動的な障害物のタイル キャッシュは、これを**層**（レイヤー）に分けて、圧縮して持ちます。層に分ける関数が `rcBuildHeightfieldLayers` です。

```cpp
bool rcBuildHeightfieldLayers(rcContext* ctx, const rcCompactHeightfield& chf,
                              int borderSize, int walkableHeight,
                              rcHeightfieldLayerSet& lset);
```

縮小と印付けが済んだコンパクト高さフィールドを受け取り重ならない層の集合 `lset` を作ります。`lset` は `rcAllocHeightfieldLayerSet` で確保したものを渡して、`rcFreeHeightfieldLayerSet` で解放します。層ごとに 8 ビットの高さエリア ID、4 方向のつながりが入ります。層の数は `lset.nlayers` で公式のサンプルは最大 32 層まで扱っています。

層から実行時のタイル データを作る手順は、[タイル キャッシュ](tilecache.md) で説明します。

## ゲームでの使いどころ

マップが大きいまたはストリーミングする、または動的に地形が変わるゲームで使います。たとえば、オープン ワールドではプレイヤーの周りのタイルだけをファイルから読んで `addTile` し、遠くなったら `removeTile` で外します。保存はタイルごとのバイト列（`dtMeshTile::data` と `dataSize`）をそのままファイルに書きます（[保存と読み込み](navmesh.md#save-load)）。

## よくあるミス

??? failure "タイルの境目だけナビメッシュが切れる"
    余白を足さずにボクセル化したか入力の三角形を余白を足した範囲で集めていません。`borderSize` を `walkableRadius + 3` 以上にして範囲と入力の両方に反映します。

??? failure "領域分割の `borderSize` を 0 のままにする"
    `rcBuildRegions` などに `cfg.borderSize` を渡さないと余白の領域が歩ける扱いのまま残りポリゴンが余白にはみ出して、隣のタイルと重なります。

??? failure "`addTile` が失敗する"
    同じ位置にタイルが残っているか `maxTiles` が足りないかデータの版（`DT_NAVMESH_VERSION`）が合いません。`removeTile` を先に呼び戻り値の `dtStatus` を確かめます。

??? failure "ポリゴンの数が足りずタイルが失敗する"
    `maxPolys`（1 タイルのポリゴンの上限）は、2 の累乗でタイルの枚数に応じて小さくなります。タイルの枚数が多いのに 1 タイルのポリゴンが多いとあふれます。`tileSize` を小さくするか `DT_POLYREF64` を使います。

??? failure "`addTile` に渡したデータを別のナビメッシュでも使う"
    ナビメッシュは渡されたデータを専有して、動的な部分（リンクなど）を書き換えます。`removeTile` で外すまでほかのナビメッシュには渡せません（公式のドキュメント）。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 大きなマップはタイルに分ける。作り直し・ストリーミング・並列化がしやすい
    - [x] ボクセル化する範囲は、タイルに余白（`walkableRadius + 3` が公式の値）を足した範囲。入力の三角形もその範囲で集める
    - [x] タイルとポリゴンの ID は 22 ビットを分け合う。`maxTiles`・`maxPolys` は 2 の累乗
    - [x] 作り直しは `removeTile` で外してから `addTile`
    - [x] 動く障害物には層に分けて、圧縮して持つタイル キャッシュ

## 関連ページ

- [Recast：ナビメッシュを作る](build.md)
- [領域・輪郭・ポリゴン](polygonize.md)
- [Detour：ナビメッシュと経路探索](navmesh.md)
- [タイル キャッシュと動く障害物](tilecache.md)
