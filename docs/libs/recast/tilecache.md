---
title: タイル キャッシュと動く障害物
tags:
  - 外部ライブラリ
  - AI
---

# タイル キャッシュと動く障害物

ドアが閉まる箱が置かれる車が道をふさぐ。ゲームの途中で通れる場所が変わることはよくあります。ナビメッシュを作り直せばよいのですが、元の三角形から作るとボクセル化の時間がかかって、1 フレームでは終わりません。

DetourTileCache はこの問題を「ボクセル化の結果を圧縮して保存しておく」ことで解きます。障害物が増減したときは保存しておいたデータから、障害物の部分だけを印付けし直して、該当のタイルだけを組み立て直します。重い処理を先に済ませておく考え方です。

!!! tip "ポイント"
    タイル キャッシュはタイルを「層（レイヤー）」ごとに高さ・エリア・つながりの 3 つのバイト列として、圧縮して持ちます。障害物は円柱・箱・回転した箱の 3 種類です。追加と削除は依頼として溜められ `update` で、少しずつ処理されます。呼び出し側が用意するのは圧縮器・確保器・後処理の 3 つのクラスです。再構築されたタイルは `dtNavMesh` に自動で入れ替わります。

!!! info "このページを読む前に"
    - [タイルメッシュ](tiled.md)（タイルの作り方と層への分割）
    - [Detour：ナビメッシュと経路探索](navmesh.md)（`addTile`・`removeTile` とポリゴンの参照）

## 全体の流れ

生成は 2 段に分かれます。オフラインか読み込み時に全タイルを層に分けて圧縮し、タイル キャッシュに預けます（Recast の側）。実行時は障害物の依頼のたびに該当のタイルを展開し、障害物の領域に印を付け領域分割から Detour 用のデータまでを作り直します（Detour の側。ボクセル化はしない）。

層の保存データを作るまでが Recast の側です。タイルの範囲を余白つきでボクセル化し、コンパクト高さフィールドを作り縮小と印付けをして、`rcBuildHeightfieldLayers` で層に分けます。層ごとに `dtTileCacheLayerHeader` を埋めて `dtBuildTileCacheLayer` で圧縮したバイト列にします。公式の RecastDemo（`Sample_TempObstacles.cpp`）の流れは、次のとおりです。

```cpp
// 層の保存データを作る（タイル (tx, tz)。chf は、縮小と印付けが済んだコンパクト高さフィールド）
rcHeightfieldLayerSet* lset = rcAllocHeightfieldLayerSet();
rcBuildHeightfieldLayers(ctx, *chf, cfg.borderSize, cfg.walkableHeight, *lset);

for (int i = 0; i < rcMin(lset->nlayers, kMaxLayers); ++i) {
  const rcHeightfieldLayer* layer = &lset->layers[i];

  dtTileCacheLayerHeader header;
  header.magic = DT_TILECACHE_MAGIC;      // 形式の確認用の値 'DTLR'
  header.version = DT_TILECACHE_VERSION;  // 形式の版
  header.tx = tx;                         // タイル格子の位置と、層の番号
  header.ty = tz;
  header.tlayer = i;
  dtVcopy(header.bmin, layer->bmin);      // 層の範囲 [wu]
  dtVcopy(header.bmax, layer->bmax);
  header.width = static_cast<unsigned char>(layer->width);    // 層の大きさ [vx]
  header.height = static_cast<unsigned char>(layer->height);
  header.minx = static_cast<unsigned char>(layer->minx);      // 使える範囲 [vx]
  header.maxx = static_cast<unsigned char>(layer->maxx);
  header.miny = static_cast<unsigned char>(layer->miny);
  header.maxy = static_cast<unsigned char>(layer->maxy);
  header.hmin = static_cast<unsigned short>(layer->hmin);     // 高さの範囲 [vx]
  header.hmax = static_cast<unsigned short>(layer->hmax);

  unsigned char* data = nullptr;   // dtAlloc で確保され、圧縮された結果
  int data_size = 0;
  dtBuildTileCacheLayer(&compressor, &header, layer->heights, layer->areas,
                        layer->cons, &data, &data_size);
  // data を、タイル キャッシュに addTile で渡す
}
rcFreeHeightfieldLayerSet(lset);
```

`width` と `height` が `unsigned char` なので層の大きさは 255 ボクセルまでです。`tileSize + borderSize * 2` が 255 を超えると収まりません。RecastDemo のスライダーもタイル キャッシュのサンプルでは、タイルの大きさを小さい範囲にしています。

## 呼び出し側が用意する 3 つのクラス

### 圧縮器（dtTileCacheCompressor）

```cpp
struct dtTileCacheCompressor {
  virtual int maxCompressedSize(const int bufferSize) = 0;
  virtual dtStatus compress(const unsigned char* buffer, const int bufferSize,
                            unsigned char* compressed, const int maxCompressedSize,
                            int* compressedSize) = 0;
  virtual dtStatus decompress(const unsigned char* compressed, const int compressedSize,
                              unsigned char* buffer, const int maxBufferSize,
                              int* bufferSize) = 0;
};
```

ライブラリは圧縮のアルゴリズムを持ちません。自分で圧縮のクラスを継承して渡します。RecastDemo は FastLZ（速さに特化した軽量の圧縮）を使っています。`maxCompressedSize` は入力の大きさから圧縮後の最大の大きさを返します（バッファの確保に使う）。公式のサンプルは `bufferSize * 1.05` を返します。圧縮は入力より大きくなる場合もあるので、余裕が要るからです。

```cpp
struct FastLZCompressor : dtTileCacheCompressor {
  int maxCompressedSize(const int size) override {
    return static_cast<int>(size * 1.05f);  // FastLZ の最悪の場合の余裕
  }
  dtStatus compress(const unsigned char* buf, const int size, unsigned char* out,
                    const int, int* out_size) override {
    *out_size = fastlz_compress(buf, size, out);
    return DT_SUCCESS;
  }
  dtStatus decompress(const unsigned char* in, const int in_size, unsigned char* out,
                      const int max_size, int* out_size) override {
    *out_size = fastlz_decompress(in, in_size, out, max_size);
    return *out_size < 0 ? DT_FAILURE : DT_SUCCESS;
  }
};
```

圧縮しない（コピーするだけの）実装でも動きます。メモリが問題でなければ実装が簡単です。

### 確保器（dtTileCacheAlloc）

```cpp
struct dtTileCacheAlloc {
  virtual void reset() {}
  virtual void* alloc(const size_t size) { return dtAlloc(size, DT_ALLOC_TEMP); }
  virtual void free(void* ptr) { dtFree(ptr); }
};
```

タイルを組み立て直すときの一時的なメモリの確保器です。既定の実装は Detour のアロケーターを使います。組み立ての最初に `reset` が呼ばれるので、**線形アロケーター**（確保するだけで、個別には解放せず `reset` で一括して戻す）を作れば速くて、断片化しません。RecastDemo はそのような線形アロケーターを使い `free` は何もしません。

### 後処理（dtTileCacheMeshProcess）

```cpp
struct dtTileCacheMeshProcess {
  virtual void process(struct dtNavMeshCreateParams* params,
                       unsigned char* polyAreas, unsigned short* polyFlags) = 0;
};
```

タイル キャッシュはポリゴンを作って、`dtCreateNavMeshData` を呼ぶ直前にこの `process` を呼びます。ここでポリゴンのエリアからフラグを決めオフメッシュ接続を渡します。[ナビメッシュ](navmesh.md#area-flags) のエリアとフラグの割り当てをここに書くことになります。

タイル キャッシュ内部ではエリアは `DT_TILECACHE_WALKABLE_AREA`（63）と `DT_TILECACHE_NULL_AREA`（0）で扱われます。RecastDemo の後処理はまず 63 をサンプルの地面のエリアに置き換え次に、エリアごとにフラグを決めます。

```cpp
void process(dtNavMeshCreateParams* params, unsigned char* areas,
             unsigned short* flags) override {
  for (int i = 0; i < params->polyCount; ++i) {
    if (areas[i] == DT_TILECACHE_WALKABLE_AREA) areas[i] = AREA_GROUND;  // 63 を、ゲームの地面に
    if (areas[i] == AREA_GROUND || areas[i] == AREA_GRASS || areas[i] == AREA_ROAD)
      flags[i] = FLAG_WALK;                    // 歩けるエリア
    else if (areas[i] == AREA_WATER)
      flags[i] = FLAG_SWIM;
    else if (areas[i] == AREA_DOOR)
      flags[i] = FLAG_WALK | FLAG_DOOR;
  }
  // オフメッシュ接続は、ここで params->offMeshCon... に渡す（ゲーム側の配列）
}
```

## 作る・タイルを預ける

```cpp
struct dtTileCacheParams {
  float orig[3];                // タイル格子の原点 [wu]
  float cs, ch;                 // ボクセルの大きさ
  int width, height;            // タイル 1 枚の大きさ [vx]（tileSize）
  float walkableHeight;         // エージェント [wu]
  float walkableRadius;
  float walkableClimb;
  float maxSimplificationError; // 輪郭の簡略化の許容誤差 [vx]
  int maxTiles;                 // 預けられる層（タイル）の最大数
  int maxObstacles;             // 同時に持てる障害物の最大数
};
```

`maxTiles` はタイルの枚数ではなく**層**の総数です。同じタイルの位置に層が複数あるので、RecastDemo はタイルの枚数に想定する層の数（`EXPECTED_LAYERS_PER_TILE` = 4）を掛けています。`maxObstacles` は障害物の枠でサンプルでは 128 です。

```cpp
dtTileCache* cache = dtAllocTileCache();
if (dtStatusFailed(cache->init(&params, &allocator, &compressor, &mesh_process))) {
  // 失敗: params や、ポインターを確認する
}
// ... 使う ...
dtFreeTileCache(cache);
```

`init` に渡す 3 つのクラス（確保器・圧縮器・後処理）は、タイル キャッシュより長く生きている必要があります（キャッシュは、ポインターを保持するだけで所有しません）。

預ける関数は `addTile` と `removeTile` です。

```cpp
dtStatus addTile(unsigned char* data, const int dataSize, unsigned char flags,
                 dtCompressedTileRef* result);
dtStatus removeTile(dtCompressedTileRef ref, unsigned char** data, int* dataSize);
```

`addTile` は `dtBuildTileCacheLayer` が作った圧縮データを預けます。`flags` に `DT_COMPRESSEDTILE_FREE_DATA` を指定するとタイル キャッシュが、データの解放を引き受けます。この時点では `dtNavMesh` には何も入りません。**ナビメッシュのタイルを作るのは、別の関数です。**

```cpp
dtStatus buildNavMeshTilesAt(const int tx, const int ty, class dtNavMesh* navmesh);
dtStatus buildNavMeshTile(const dtCompressedTileRef ref, class dtNavMesh* navmesh);
```

`buildNavMeshTilesAt` はタイルの位置 (tx, ty) にある、全部の層のナビメッシュのタイルを組み立てて、`navmesh` に入れます。`buildNavMeshTile` は 1 つの層だけです。最初の読み込みでは全タイルに `buildNavMeshTilesAt` を呼びます（RecastDemo もそうしています）。

組み立ての中身は層を展開し（`dtDecompressTileCacheLayer`）、現在の障害物を印付けし（`dtMarkCylinderArea`・`dtMarkBoxArea`）、領域を作り（`dtBuildTileCacheRegions`）、輪郭を作り（`dtBuildTileCacheContours`）、ポリゴンを作り（`dtBuildTileCachePolyMesh`）、後処理を呼んで `dtCreateNavMeshData` でナビメッシュのデータにします。Recast のそれぞれの工程の簡略版で、タイル キャッシュ専用に層の形式のデータを扱います。詳細メッシュは作られません。そのため、高さはポリゴンの頂点から補間され起伏の細かさは、Recast の通常のナビメッシュより粗くなります。

## 障害物

### 追加する

```cpp
dtStatus addObstacle(const float* pos, const float radius, const float height, dtObstacleRef* result);
dtStatus addBoxObstacle(const float* bmin, const float* bmax, dtObstacleRef* result);
dtStatus addBoxObstacle(const float* center, const float* halfExtents,
                        const float yRadians, dtObstacleRef* result);
```

障害物は 3 種類です。`addObstacle` は円柱で `pos` は底面の中心、`radius` は半径、`height` は高さです。`addBoxObstacle` の 1 つ目は軸に平行な箱（AABB）です。2 つ目は y 軸まわりに回転した箱（OBB）で、`center` は中心、`halfExtents` は半分の長さ `yRadians` は回転の角度です。

結果の `result` に入る参照（`dtObstacleRef`）で、あとから障害物を指します。追加の依頼は内部のキューに溜められます。キューの大きさは 64 件（`MAX_REQUESTS`）で、あふれると `DT_BUFFER_TOO_SMALL` で失敗します。この時点ではまだナビメッシュは変わりません。

### 削除する

```cpp
dtStatus removeObstacle(const dtObstacleRef ref);
```

障害物の削除も依頼です。参照が分からなくなったら RecastDemo の `hitTestObstacle` のように `getObstacle(i)` で全部の枠を調べ、`getObstacleBounds` で境界を取って当たりを判定します。`getObstacleByRef` と `getObstacleRef` で参照とポインターを行き来できます。

### 状態

障害物は `state` を持ちます。`DT_OBSTACLE_EMPTY`（空き枠）、`PROCESSING`（追加の依頼を処理中）、`PROCESSED`（反映済み）、`REMOVING`（削除の依頼を処理中）です。`touched` は反映済みのタイル、`pending` は処理を待っているタイルです。1 つの障害物が触れられるタイルは最大 8 個（`DT_MAX_TOUCHED_TILES`）です。大きな障害物が 8 個を超えるタイルにまたがると、はみ出した分が反映されません。タイルの大きさに比べて障害物が大きくなりすぎないようにします。

## 更新する {#update}

```cpp
dtStatus update(const float dt, class dtNavMesh* navmesh, bool* upToDate = 0);
```

毎フレーム（または一定の間隔で）呼びます。公式の説明では `update` は未処理の障害物の依頼に触れられたタイルを組み立て直します。`dt` は現在は使われていません。`upToDate` は依頼と再構築がすべて終わったかを返します。`true` なら次の `update` は何もしません。`false` なら続きの処理が残っています。

ソースを読むと 1 回の `update` で組み立てるタイルは **1 枚だけ**です。依頼を触れられたタイルの一覧（最大 64 枚、`MAX_UPDATE`）に展開しその先頭の 1 枚を `buildNavMeshTile` で作り一覧から外します。重い再構築をフレームに分けることで、1 フレームの負荷を抑えます。大きな障害物が多くのタイルにまたがると、その枚数ぶんの `update` が要ります。障害物を足してから実際にナビメッシュに反映されるまでに数フレームの遅れが出ます。すぐに必要なら `upToDate` が `true` になるまで、ループで呼びます。

```cpp
// 障害物を足して、反映を待つ（読み込み時など、遅れてよくない場面）
dtObstacleRef ref = 0;
cache->addObstacle(pos, 1.0f, 2.0f, &ref);   // 半径 1.0 m・高さ 2.0 m の円柱
bool up_to_date = false;
while (!up_to_date) cache->update(0.0f, nav, &up_to_date);

// ふだんの毎フレーム
cache->update(dt, nav);                       // 数フレームかけて、少しずつ反映される
```

## 経路への影響

再構築されたタイルは `dtNavMesh` の中で、古いタイルと入れ替わります（タイルの参照が変わる）。そのため、古いポリゴンの参照は無効になります。[DetourCrowd](crowd.md) は廊下の先頭の数ポリゴンが無効になったことを検知して、再計画します。自前で参照を保持しているなら `isValidPolyRef` で確かめて、無効なら取り直します。

## 注意と限界

読んだ範囲で分かる限界をまとめます。障害物は 3 種類の形に限られます。層の大きさが `unsigned char` で 255 ボクセルまでです。1 つの障害物が触れるタイルは 8 個までです。詳細メッシュを作らないので高さの精度が粗くなります。

エリアの印付けは障害物ごとに `dtMarkCylinderArea` などで行われエリア ID は `DT_TILECACHE_NULL_AREA`（0）、つまり歩けない扱いです。「毒の沼」のように歩けるがコストが違うエリアを動的に作る用途は、公式の `dtTileCache` の障害物からは直接はできません。層の印付けの関数（`dtMarkCylinderArea` など）は公開されているので、独自の工程で使えますがこのページでは、その使い方を確かめていません。

保存データには `dtTileCacheHeaderSwapEndian` というヘッダーのバイト順を入れ替える関数が用意されています。層のデータはバイトの並びなので、入れ替えは不要です。

## ゲームでの使いどころ

壊せる壁、動くドア、置ける障害物（罠・バリケード）に使います。ドアのように開閉するだけならタイル キャッシュより[ポリゴンのフラグ](navmesh.md#area-flags) を切り替えるほうが、安くて速いです。フラグの切り替えは形を変えず通れるかどうかだけを変えます。形が変わる大きな障害物だけをタイル キャッシュに任せます。

## よくあるミス

??? failure "障害物を足したのに、経路が変わらない"
    `update` を呼んでいません。または、呼んでいても数フレームかけて反映されます。`upToDate` が `true` になるまで待ちます。

??? failure "`maxTiles` をタイルの枚数だけにする"
    層の総数を数えます。2 階建てのタイルが多いと足りなくなります。想定の層の数（例: 4）を掛けます。

??? failure "圧縮器・確保器・後処理をローカル変数で作って、`init` の後に破棄する"
    タイル キャッシュはポインターだけを保持します。キャッシュより長く生かしておきます。

??? failure "後処理で、ポリゴンのフラグを埋めない"
    フラグが 0 のポリゴンは既定のフィルターに除外されます（[ナビメッシュ](navmesh.md#area-flags)）。タイルを組み立て直すたびに `process` が呼ばれるので、そこで埋めます。

??? failure "巨大な障害物を足して、一部が反映されない"
    触れられるタイルは 8 個までです。大きな物は複数の障害物に分けます。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 層ごとに圧縮して預け障害物の変化のときそのタイルだけを組み立て直す
    - [x] 圧縮器・確保器・後処理の 3 つを自分で用意する。後処理でフラグを埋める
    - [x] 障害物は円柱・箱・回転した箱。依頼は溜められ `update` で少しずつ反映される
    - [x] 反映が済んだかは `upToDate` で調べる。再構築されたタイルの参照は変わる
    - [x] 開閉だけならポリゴンのフラグの切り替えのほうが安い

## 関連ページ

- [Recast & Detour](index.md)
- [タイルメッシュ](tiled.md)
- [Detour：ナビメッシュと経路探索](navmesh.md)
- [DetourCrowd：群衆と回避](crowd.md)
