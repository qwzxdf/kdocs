---
title: Detour：ナビメッシュと経路探索
tags:
  - 外部ライブラリ
  - AI
---

# Detour：ナビメッシュと経路探索

Recast が作ったデータをゲームの実行時に読み込んで使うのが Detour です。Detour の中心は 2 つのクラスです。ナビメッシュのデータそのものを持つ `dtNavMesh` とそのデータに経路探索などの問い合わせをする `dtNavMeshQuery` です。このページは前者を扱い後者は [問い合わせ](query.md) で説明します。

データは「タイル」という単位で管理されます。1 枚のナビメッシュも実は 1 枚だけのタイルとして持ちます。このページでは Recast の結果をタイルのデータにする `dtCreateNavMeshData`、タイルの出し入れポリゴンの参照（ID）、エリアとフラグ、オフメッシュ接続、保存と読み込みを説明します。

!!! tip "ポイント"
    ナビメッシュの作成は `dtCreateNavMeshData` でタイルのバイト列を作り `dtNavMesh` に `init` か `addTile` で渡します。ポリゴンは `dtPolyRef` という ID で指します。ID にはタイルの世代（salt）が入っているので、タイルを入れ替えると古い ID は無効になります。エリアは通行コストの区分、フラグは通れる条件の区分です。フラグが 0 のポリゴンは既定のフィルターに除外されます。

!!! info "このページを読む前に"
    - [Recast：ナビメッシュを作る](build.md)（`rcPolyMesh` を作るところまで）
    - [タイルメッシュ](tiled.md)（タイルの考え方と `maxTiles`・`maxPolys`）

## dtNavMesh の初期化

`dtNavMesh` は `dtAllocNavMesh` で確保して `dtFreeNavMesh` で解放します。初期化の方法は 2 つあります。

### 1 枚のタイルから初期化する

```cpp
dtStatus init(unsigned char* data, const int dataSize, const int flags);
```

`dtCreateNavMeshData` で作ったタイルのデータ 1 枚から、ナビメッシュを初期化します。タイルの配置に必要な設定は自動で作られます（ヘッダーの注意書き）。`flags` に `DT_TILE_FREE_DATA` を渡すとデータの解放をナビメッシュに任せられます。この場合、`data` は `dtAlloc` で確保した領域（`dtCreateNavMeshData` の出力がそうです）でなければなりません。

### タイルのナビメッシュとして初期化する

```cpp
dtStatus init(const dtNavMeshParams* params);
```

複数のタイルを持つナビメッシュはこちらで初期化し、あとから `addTile` で足します。

```cpp
struct dtNavMeshParams {
  float orig[3];     // タイル格子の原点 [wu]
  float tileWidth;   // タイル 1 枚の幅 (x 軸方向) [wu]
  float tileHeight;  // タイル 1 枚の奥行き (z 軸方向) [wu]
  int maxTiles;      // 同時に持てるタイルの数の上限
  int maxPolys;      // 1 タイルが持てるポリゴンの数の上限
};
```

`orig` はタイル (0, 0) の最小の角です。`tileWidth` と `tileHeight` はタイルの大きさで、通常は `tileSize × cs` です。`maxTiles` と `maxPolys` はポリゴン ID の中で、タイルの番号とポリゴンの番号に何ビットを割り当てるかを決めます（ヘッダーのコメントで、「両方の値から必要なビット数を計算する」とあります）。2 の累乗にそろえてください（[タイルメッシュ](tiled.md)）。

戻り値は `dtStatus` で `dtStatusFailed` と `dtStatusSucceed` で判定します（[ステータス](#status)）。ほかに `getParams` で初期化時の設定を取り出せます。

## タイルのデータを作る（dtCreateNavMeshData） {#create-data}

```cpp
bool dtCreateNavMeshData(dtNavMeshCreateParams* params, unsigned char** outData, int* outDataSize);
```

Recast の `rcPolyMesh` と `rcPolyMeshDetail` から、Detour 用のタイルのデータ（バイト列）を作ります。公式の説明では `dtNavMeshCreateParams` は Recast の生成パイプラインと Detour の間でデータを受け渡すための構造体です。出力のバイト列は Detour のアロケーター（`dtAlloc`）で確保されます。解放の方法はナビメッシュにどう渡すかで決まります。`DT_TILE_FREE_DATA` を付けて `addTile` するならナビメッシュが解放します。失敗したら `dtFree` で自分で解放します。

`dtNavMeshCreateParams` のメンバーは 5 つのまとまりに分かれます。

### ポリゴンメッシュ

`verts`・`vertCount`・`polys`・`polyFlags`・`polyAreas`・`polyCount`・`nvp` で、`rcPolyMesh` の同名のメンバーをそのまま渡します。`vertCount` は 3 以上、`polyCount` は 1 以上、`nvp` は 3 以上です。`verts` はボクセル単位の整数の座標です。`polyFlags` と `polyAreas` はポリゴンごとの値で、Recast が作ったあと呼び出し側が自分の規則で書き換えます。

### 高さの詳細（任意）

`detailMeshes`・`detailVerts`・`detailVertsCount`・`detailTris`・`detailTriCount` に `rcPolyMeshDetail` を渡します。省略するとポリゴンの頂点の高さだけで高さを補間するので、坂の途中の高さが粗くなります。

### オフメッシュ接続（任意）

離れた場所を結ぶ接続の配列です。後述の [オフメッシュ接続](#offmesh) で説明します。`offMeshConVerts`（端点 A と B の座標を並べた配列）、`offMeshConRad`（半径）、`offMeshConFlags`、`offMeshConAreas`、`offMeshConDir`、`offMeshConUserID`、`offMeshConCount` です。使わないなら構造体全体を `memset` で 0 にしておけば足ります。

### タイルの情報

`userId`（呼び出し側の任意の ID）、`tileX`・`tileY`・`tileLayer`（タイル格子の位置と層）、`bmin`・`bmax`（タイルの範囲 [wu]）です。公式の注記によると 1 枚のナビメッシュに入れるなら `tileX` などは 0 のままで構いません。

### 全般の設定

`walkableHeight`・`walkableRadius`・`walkableClimb`（エージェントの大きさ。**ワールドの単位**）、`cs`・`ch`（ボクセルの大きさ）、`buildBvTree` です。`buildBvTree` が `true` だとタイルの中にポリゴンを速く探すための境界ボリュームの木（BV ツリー）が作られます。公式の注記では層に分けたナビメッシュには、通常は要りません。`findNearestPoly` や `queryPolygons` はこの木があると速くなります。

### 呼び出し例

```cpp
dtNavMeshCreateParams params;
std::memset(&params, 0, sizeof(params));    // オフメッシュなど、使わない項目を 0 にする
params.verts = pmesh->verts;                // ポリゴンメッシュ
params.vertCount = pmesh->nverts;
params.polys = pmesh->polys;
params.polyAreas = pmesh->areas;            // エリア ID（通行コストの区分）
params.polyFlags = pmesh->flags;            // フラグ（通れる条件の区分）。0 のままにしない
params.polyCount = pmesh->npolys;
params.nvp = pmesh->nvp;
params.detailMeshes = dmesh->meshes;        // 高さの詳細
params.detailVerts = dmesh->verts;
params.detailVertsCount = dmesh->nverts;
params.detailTris = dmesh->tris;
params.detailTriCount = dmesh->ntris;
params.walkableHeight = 2.0f;               // エージェント [wu]
params.walkableRadius = 0.6f;
params.walkableClimb = 0.9f;
rcVcopy(params.bmin, pmesh->bmin);          // タイルの範囲
rcVcopy(params.bmax, pmesh->bmax);
params.cs = cfg.cs;
params.ch = cfg.ch;
params.buildBvTree = true;

unsigned char* data = nullptr;
int data_size = 0;
if (!dtCreateNavMeshData(&params, &data, &data_size)) { /* 失敗: ログを確認 */ }
```

### エンディアン

`dtNavMeshHeaderSwapEndian` と `dtNavMeshDataSwapEndian` はタイルのデータのバイト順を入れ替えます。ビルドした環境と実行する環境のバイト順が違うとき（たとえば、リトル エンディアンの PC で作ったデータをビッグ エンディアンのコンソールで読むとき）に使います。ヘッダーの警告によると `dtNavMeshDataSwapEndian` はヘッダーのバイト順が、すでに正しいことを前提とするので、先に `dtNavMeshHeaderSwapEndian` を呼びます。

## ポリゴンとタイルの参照 {#refs}

ナビメッシュのポリゴンは `dtPolyRef`（32 ビットの `unsigned int`。`DT_POLYREF64` を定義すると 64 ビット）という ID で指します。タイルは `dtTileRef` です。ID は**塩（salt）・タイルの番号・タイル内のポリゴンの番号**を詰めたものです。塩はタイルが入れ替わるたびに増える世代の数で、古いタイルを指す ID が新しいタイルに間違って当たらないようにするためのものです。

公式の説明では次の変更がタイルの参照を無効にします。参照先のタイルがナビメッシュから外されたとき。ナビメッシュが別の `dtNavMeshParams` で初期化し直されたとき。ポリゴンの参照はそのタイルの `dtTileRef` と同じ規則に従います。つまり、タイルの参照が変わればポリゴンの参照も無効になります。ポリゴンのフラグやエリアを変えるだけなら参照は変わりません。

`removeTile` で外したタイルをあとで同じ場所に戻すなら `addTile` の `lastRef` に前の参照を渡すと、タイルとポリゴンの参照が前と同じ値で復元されます（[タイルを足す・外す](#tiles)）。参照を保存しておく場合（たとえば、エージェントが今いるポリゴン）に役立ちます。

参照の「ビットの詰め方」を扱う関数も公開されています（`encodePolyId`・`decodePolyId` など）。ヘッダーのコメントはこれらを「通常は内部用」としています。ゲーム側は参照を中身を気にしない不透明な値として扱うのが無難です。0 は無効な参照で問い合わせが「見つからない」ときに返します。

## タイルを足す・外す {#tiles}

### addTile

```cpp
dtStatus addTile(unsigned char* data, int dataSize, int flags, dtTileRef lastRef, dtTileRef* result);
```

タイルを 1 枚足します。`data` は `dtCreateNavMeshData` が作ったバイト列です。`flags` には `DT_TILE_FREE_DATA`（データの解放を任せる）を指定できます。`lastRef` はタイルを戻すときの希望の参照で、通常は 0 です。`result` には足したタイルの参照が入り不要なら `nullptr` です。

公式の説明によれば足すのが失敗するのは、データの形式が違うとき確保済みのタイルの領域がいっぱいのとき指定した位置に、すでにタイルがあるときです。ナビメッシュは渡されたデータを専有して、動的な部分を書き換えます。そのため、タイルを外すまでは同じデータを別のナビメッシュに渡してはいけません。

### removeTile

```cpp
dtStatus removeTile(dtTileRef ref, unsigned char** data, int* dataSize);
```

タイルを外します。外したタイルのデータはあとで戻せるように `data` と `dataSize` で返せます（不要なら `nullptr`）。`DT_TILE_FREE_DATA` で足したタイルのデータはナビメッシュが解放します（公式の説明）。

### タイルを調べる関数

タイルの位置と参照は次の関数で調べます。`calcTileLoc` はワールドの座標からタイルの格子の位置 (x, y) を求めます。`getTileAt` は格子の位置と層からタイルを返し、なければ `nullptr` です。`getTilesAt` は同じ位置の全部の層のタイルを配列で返します。配列が小さくても失敗はせず入るだけを返します。`getTileRefAt` は格子の位置と層から参照を返し、なければ 0 です。`getTileRef` はタイルのポインターから参照を `getTileByRef` は逆に参照からタイルを返します。`getMaxTiles` と `getTile(i)` は番号でタイルを順に調べるときに使います。

公式の警告があります。ナビメッシュから得たタイルは中身が入っているとは限りません。まだ読み込まれていないあるいは外されたタイルは、ポインターが空です。迷ったらヘッダーの `polyCount` を見てください。

### ポリゴンを調べる関数

`getTileAndPolyByRef` はポリゴンの参照からタイルとポリゴンを返します。参照が無効なら失敗のステータスを返します。`getTileAndPolyByRefUnsafe` は検証をしないので速く参照が有効だと確かな場合だけ使います。`isValidPolyRef` は参照が有効かを `bool` で返します。`getPolyRefBase` はタイルの先頭のポリゴンの参照で `base | i` で、i 番のポリゴンの参照になります（公式の例）。

```cpp
// タイルの全ポリゴンを走査する
const dtPolyRef base = nav->getPolyRefBase(tile);
for (int i = 0; i < tile->header->polyCount; ++i) {
  const dtPoly* p = &tile->polys[i];
  const dtPolyRef ref = base | static_cast<dtPolyRef>(i);  // i 番目のポリゴンの参照
  (void)p; (void)ref;
}
```

## ポリゴンの構造 {#poly}

`dtPoly` はタイルの中の 1 つのポリゴンです。`verts` は頂点の番号（最大 `DT_VERTS_PER_POLYGON` = 6 個）で、実際の頂点はタイルの `verts` にあります。`vertCount` は頂点数です。`flags` は呼び出し側のフラグ、`firstLink` は隣とのつながり（`dtLink`）のリストの先頭です。

`neis` は辺ごとの隣のポリゴンの情報です。添え字 n が頂点 n から頂点 n + 1 への辺に対応します。0 は隣のない境界（ナビメッシュの縁）です。公式の説明では `neis[n] & 0xff` が隣の番号で、`DT_EXT_LINK`（0x8000）のビットが立っていれば、別のタイルとの境目（ポータル）の辺です。

`areaAndtype` はエリア ID（下位 6 ビット）とポリゴンの種類（上位 2 ビット）を詰めています。`getArea` と `setArea` がエリアの読み書きです。種類は `DT_POLYTYPE_GROUND`（0：普通の凸ポリゴン）と `DT_POLYTYPE_OFFMESH_CONNECTION`（1：2 頂点のオフメッシュ接続）です。

## エリアとフラグ {#area-flags}

エリアとフラグはポリゴンに付ける 2 種類の印で、役目が違います。

**エリア ID**はポリゴンの「種類」です。値は 0〜63（`DT_MAX_AREAS` = 64 個）で、経路探索のコストを決めるのに使います。たとえば、「道は 1、草地は 2、水は 5」のように通行コストの倍率を割り当てます。

**フラグ**はポリゴンを通ってよいかの「許可のビット」です。16 ビットでたとえば「歩く」「泳ぐ」「ドア」「ジャンプ」「無効」のようにビットを割り当てます。エージェントは自分に使えるビットをフィルターの `includeFlags` に指定し、通れないビットを `excludeFlags` に指定します。

RecastDemo は次のように割り当てています。

```cpp
enum SamplePolyAreas {            // エリア ID。コストの区分
  SAMPLE_POLYAREA_GROUND, SAMPLE_POLYAREA_WATER, SAMPLE_POLYAREA_ROAD,
  SAMPLE_POLYAREA_DOOR, SAMPLE_POLYAREA_GRASS, SAMPLE_POLYAREA_JUMP,
};
enum SamplePolyFlags {            // フラグ。通れる条件の区分
  SAMPLE_POLYFLAGS_WALK = 1 << 0,      // 歩ける（地面・草・道）
  SAMPLE_POLYFLAGS_SWIM = 1 << 1,      // 泳げる（水）
  SAMPLE_POLYFLAGS_DOOR = 1 << 2,      // ドアを通れる
  SAMPLE_POLYFLAGS_JUMP = 1 << 3,      // ジャンプできる
  SAMPLE_POLYFLAGS_DISABLED = 1 << 4,  // 無効なポリゴン
  SAMPLE_POLYFLAGS_ALL = ~0,
};
```

サンプルは地面・草・道のポリゴンに `WALK`、水に `SWIM`、ドアに `WALK | DOOR` を付けます。経路探索の側は `includeFlags` に `WALK` を指定するだけで、水を避けられます。値はゲームごとに決めてください。

実行中にエリアとフラグを変える関数もあります。`setPolyFlags` と `getPolyFlags`、`setPolyArea` と `getPolyArea` です。ドアを開閉したり一時的に通行止めにしたりするときに使います。これらは参照（`dtPolyRef`・`dtTileRef`）を変えません。

```cpp
// ドアのポリゴンを、閉めて通れなくする（DOOR のビットだけを外す）
unsigned short flags = 0;
nav->getPolyFlags(door_ref, &flags);
nav->setPolyFlags(door_ref, flags & ~SAMPLE_POLYFLAGS_DOOR);
```

### 状態の保存

構造が変わらない状態（フラグ・エリアなど）だけを保存して戻す関数があります。`getTileStateSize` で必要なバッファの大きさを求め `storeTileState` で書き出し、`restoreTileState` で復元します。公式の注記によるとこの状態はタイルの参照が変わるまでしか有効ではありません。ゲームのセーブでドアの開閉の状態を保存するのに向いています。

## オフメッシュ接続 {#offmesh}

ジャンプで飛び降りるはしごを登るテレポーターに乗るといった、歩いては行けない場所の接続をナビメッシュに足せます。これが**オフメッシュ接続**です。2 つの端点を結ぶ 1 本の線で、少なくとも片方の端点が普通のポリゴンの中になければなりません。公式の説明によると頂点 A は必ずメッシュの範囲の中にありますが、頂点 B は範囲外でもかまいません。

`dtNavMeshCreateParams` のオフメッシュの項目は接続 1 本につき 1 つの要素を持つ配列で、`offMeshConCount` が本数です。

- `offMeshConVerts`: 端点の座標を `(ax, ay, az, bx, by, bz)` の順に並べた配列（ワールドの単位）
- `offMeshConRad`: 端点の半径。この半径の円の中のポリゴンと端点が結ばれる
- `offMeshConFlags`: 接続のフラグ（フィルターの判定に使う `dtPoly` のフラグと同じ）
- `offMeshConAreas`: 接続のエリア ID（コストの区分）
- `offMeshConDir`: 通れる方向。0 は A から B への一方通行で、`DT_OFFMESH_CON_BIDIR`（1）は双方向
- `offMeshConUserID`: 呼び出し側の任意の ID。実行時にどの接続かを見分けるのに使う

接続はナビメッシュの中で 1 つの辺を持つ 2 頂点の特別なポリゴン（`DT_POLYTYPE_OFFMESH_CONNECTION`）になります。通る側は普通のポリゴンから端点の位置で、この接続のポリゴンに「入り」ます。

実行時、経路探索は接続を通る経路も返します。ただし、接続の上を移動する動作（ジャンプの放物線やはしごのアニメーション）は、Detour では決まりません。経路の点列に `DT_STRAIGHTPATH_OFFMESH_CONNECTION` のフラグが付いた点が出るので、そこで自分の移動処理を始めます。接続の端点は `getOffMeshConnectionPolyEndPoints` で取り出します。

```cpp
dtStatus getOffMeshConnectionPolyEndPoints(dtPolyRef prevRef, dtPolyRef polyRef,
                                           float* startPos, float* endPos) const;
const dtOffMeshConnection* getOffMeshConnectionByRef(dtPolyRef ref) const;
```

`prevRef` は接続に入る**手前**の普通のポリゴンです。公式の説明では接続は普通のポリゴンの端点から「入る」ものなので、どちらの端点から入ったかを手前のポリゴンで決めます。`startPos` と `endPos` は進行方向の順に並べて返されます。`getOffMeshConnectionByRef` は接続の定義（`dtOffMeshConnection`）を返し、`userId` で種類を区別できます。

RecastDemo の経路追従の例では、接続の手前まで普通に歩いて `getOffMeshConnectionPolyEndPoints` で端点を取り位置を終点にワープさせています。ゲームではここでジャンプなどのアニメーションを始めます。

## ステータス {#status}

Detour の多くの関数は `dtStatus`（`unsigned int`）を返します。上位のビットが大まかな結果、下位のビットが詳細です。

- `DT_FAILURE`: 失敗した
- `DT_SUCCESS`: 成功した
- `DT_IN_PROGRESS`: まだ処理の途中（分割した経路探索で使う）

`dtStatusSucceed`・`dtStatusFailed`・`dtStatusInProgress` で大まかな結果を `dtStatusDetail(status, 詳細)` で、詳細を調べます。詳細のビットは次のとおりです。

| 詳細 | 意味 |
| --- | --- |
| `DT_WRONG_MAGIC` | 入力データの形式が違う |
| `DT_WRONG_VERSION` | 入力データの版が違う |
| `DT_OUT_OF_MEMORY` | メモリ不足 |
| `DT_INVALID_PARAM` | 引数が無効 |
| `DT_BUFFER_TOO_SMALL` | 結果のバッファが小さすぎた |
| `DT_OUT_OF_NODES` | 探索のノードが足りなくなった |
| `DT_PARTIAL_RESULT` | 終点に届かず最善の推測を返した |
| `DT_ALREADY_OCCUPIED` | その位置にすでにタイルがある |

成功と詳細が同時に立つことがあります。たとえば、結果のバッファが小さいと `DT_SUCCESS | DT_BUFFER_TOO_SMALL` になり途中までの結果が返ります。`dtStatusSucceed` だけで判定すると途中で切れた結果を完全な結果と見誤るので、重要な問い合わせでは詳細も確かめてください（[問い合わせ](query.md)）。

## 保存と読み込み {#save-load}

Detour はファイルの形式を決めていません。タイルのバイト列（`dtMeshTile` の `data` と `dataSize`）を好きな形式でファイルに書いて、読み込むときに `addTile` で足します。RecastDemo の形式は手本になります。

```cpp
// RecastDemo (Sample.cpp) の形式: ヘッダー + (タイルのヘッダー + データ) の繰り返し
constexpr int NAVMESHSET_MAGIC = 'M' << 24 | 'S' << 16 | 'E' << 8 | 'T';  // 'MSET'
constexpr int NAVMESHSET_VERSION = 1;

struct NavMeshSetHeader {
  int magic;               // 形式の確認
  int version;             // 形式の版
  int numTiles;            // タイルの数
  dtNavMeshParams params;  // init(params) に渡す設定
};
struct NavMeshTileHeader {
  dtTileRef tileRef;       // タイルの参照。復元に使う
  int dataSize;            // このあとに続くデータの大きさ
};
```

書き出しはナビメッシュの全タイルを走査します。タイルが空（`header` が空か `dataSize` が 0）のものは飛ばします。

```cpp
void SaveNavMesh(const char* path, const dtNavMesh* nav) {
  FILE* f = std::fopen(path, "wb");
  if (!f) return;
  NavMeshSetHeader header{};
  header.magic = NAVMESHSET_MAGIC;
  header.version = NAVMESHSET_VERSION;
  for (int i = 0; i < nav->getMaxTiles(); ++i) {  // 有効なタイルを数える
    const dtMeshTile* t = nav->getTile(i);
    if (t && t->header && t->dataSize) ++header.numTiles;
  }
  std::memcpy(&header.params, nav->getParams(), sizeof(dtNavMeshParams));
  std::fwrite(&header, sizeof(header), 1, f);
  for (int i = 0; i < nav->getMaxTiles(); ++i) {  // タイルごとに、ヘッダーとデータ
    const dtMeshTile* t = nav->getTile(i);
    if (!t || !t->header || !t->dataSize) continue;
    NavMeshTileHeader th;
    th.tileRef = nav->getTileRef(t);
    th.dataSize = t->dataSize;
    std::fwrite(&th, sizeof(th), 1, f);
    std::fwrite(t->data, t->dataSize, 1, f);
  }
  std::fclose(f);
}
```

読み込みはヘッダーで `init(&params)`、そのあとタイルを順に `addTile` します。`lastRef` に保存した `tileRef` を渡すとポリゴンの参照が、保存時と同じ値になります。

```cpp
// （エラー処理を省略した抜粋。magic と version は、必ず確認する）
dtNavMesh* nav = dtAllocNavMesh();
nav->init(&header.params);
for (int i = 0; i < header.numTiles; ++i) {
  NavMeshTileHeader th;
  std::fread(&th, sizeof(th), 1, f);
  if (!th.tileRef || !th.dataSize) break;
  // データは dtAlloc で確保する。DT_TILE_FREE_DATA で、ナビメッシュに解放を任せる
  unsigned char* data = static_cast<unsigned char*>(dtAlloc(th.dataSize, DT_ALLOC_PERM));
  std::fread(data, th.dataSize, 1, f);
  nav->addTile(data, th.dataSize, DT_TILE_FREE_DATA, th.tileRef, nullptr);
}
```

ここで示したコードは公式のサンプルの `Sample::saveAll` と `loadAll` を短く書き直したものです。コンパイルしていません。タイルのデータ（`DT_NAVMESH_VERSION` は 7）の版が、ライブラリの版と合わないと `addTile` が `DT_WRONG_VERSION` で失敗します。ライブラリを更新したら保存済みのナビメッシュを作り直す前提です。

## ゲームでの使いどころ

ゲームの起動時やレベルの読み込み時に保存したファイルからナビメッシュを作ります。ストリーミングする世界ではタイルごとに別ファイルにしておき必要なときに `addTile`、不要になったら `removeTile` します。エリアとフラグはゲームの規則を最初に決め Recast のビルド（ポリゴンに付ける値）と、実行時のフィルター（使うビット）で、同じ定義を共有します。

## よくあるミス

??? failure "`polyFlags` を 0 のまま渡す"
    既定のフィルターはフラグのどれかが一致するポリゴンだけを通します。0 のポリゴンは除外されどこにも経路が見つかりません。

??? failure "`DT_TILE_FREE_DATA` を付けたデータを自分でも解放する"
    ナビメッシュが解放するので、二重解放になります。逆に、付けずに渡したデータは自分で解放し、`removeTile` で外すまでは解放できません。

??? failure "古いポリゴンの参照をタイルを入れ替えたあとも使う"
    入れ替えで塩が変わり参照が無効になります。`isValidPolyRef` で確かめるか参照を取り直します。保存しておくなら `lastRef` で復元する方法もあります。

??? failure "タイルをストリーミングするとき隣のタイルがない境目で、経路が途切れる"
    隣のタイルが未読み込みなら境目につながりがありません。経路の探索範囲に入るタイルは先に読み込んでおきます。

??? failure "`DT_BUFFER_TOO_SMALL` を無視する"
    成功と同時に立つので、見落としがちです。途中で切れた結果は正しい経路ではありません。バッファを大きくします。

## これだけ覚える

!!! abstract "まとめ"
    - [x] `dtCreateNavMeshData` で作ったバイト列を `init` か `addTile` で `dtNavMesh` に渡す
    - [x] ポリゴンは `dtPolyRef`。タイルを入れ替えると古い参照は無効になる
    - [x] エリアは「コストの区分」、フラグは「通れる条件の区分」。フラグを 0 にしない
    - [x] オフメッシュ接続は、ジャンプやはしごの出入り口。移動の動作は自分で作る
    - [x] 保存の形式は自由。magic と version を持たせて、`addTile` で復元する

## 関連ページ

- [Recast & Detour](index.md)
- [Recast：ナビメッシュを作る](build.md)
- [タイルメッシュ](tiled.md)
- [Detour：経路を探す](query.md)
- [群衆と回避](crowd.md)
- [タイル キャッシュと動く障害物](tilecache.md)
