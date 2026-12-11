---
title: Recast のデータ構造
tags:
  - 外部ライブラリ
  - AI
---

# Recast のデータ構造

Recast の工程はデータ構造を次々に作り替えていく流れです。ふだんは中身を見なくても使えますが、デバッグ描画を自分で書くときナビメッシュのデータを別の形式に変換するとき、あるいは独自の工程（カバー ポイントの自動生成など）を差し込むときは、各構造体の並び方を知る必要があります。

このページは公式のヘッダーと詳細ドキュメント（`Recast.h`・`Recast_api.txt`）に書かれた構造体の説明を、公式の走査コードと合わせて説明します。

!!! tip "ポイント"
    高さフィールドは柱ごとのスパンの連結リストです。コンパクト高さフィールドは配列にまとめた「空き空間」で、隣との行き来を 6 ビットずつ持ちます。輪郭は `(x, y, z, r)` の整数の列です。ポリゴンメッシュは `nvp * 2` 個の `unsigned short` を 1 ポリゴンとして持ち前半が頂点番号、後半が隣のポリゴンの番号です。詳細メッシュはポリゴンごとの小さなメッシュをまとめて 1 つの配列に並べています。座標は `bmin + 整数 × cs（ch）` でワールドに戻します。

## rcHeightfield {#heightfield}

ボクセル化の結果で「障害物がある空間」を表します。xz 平面の格子が `cs` で決まりスパンの下端と上端は、柱の底から `ch` 刻みの整数です。1 ボクセルより小さなスパンは作れません。つまり、最小のスパンは `cs × cs × ch` の大きさです。

主なメンバーは `width` と `height`（x 方向と z 方向のボクセル数）、`bmin` と `bmax`、`cs` と `ch`、そして柱ごとの先頭スパンの配列 `spans`（長さ `width * height`）です。スパンはメモリを節約するために `pools`（2048 個ずつのまとまり）から確保されます。

高さフィールドを標準の手順で作るには、`rcAllocHeightfield` で確保し `rcCreateHeightfield` で初期化し `rcRasterizeTriangle` などでスパンを足します。公式の走査の例を日本語のコメントで示します。

```cpp
// hf は rcHeightfield への参照
const float* orig = hf.bmin;  // 格子の原点（ワールド座標）
const float cs = hf.cs;       // 水平のボクセルの大きさ
const float ch = hf.ch;       // 高さのボクセルの大きさ

for (int z = 0; z < hf.height; ++z) {      // 公式のコードは変数名が y だが、軸は z
  for (int x = 0; x < hf.width; ++x) {
    // この柱の、ワールドでの最小の角（x, z）
    const float fx = orig[0] + x * cs;
    const float fz = orig[2] + z * cs;
    // 柱の最下のスパン。スパンがなければ nullptr
    for (const rcSpan* s = hf.spans[x + z * hf.width]; s; s = s->next) {
      // スパンの下端と上端のワールドの高さ
      const float ymin = orig[1] + s->smin * ch;
      const float ymax = orig[1] + s->smax * ch;
      // s->area は、このスパンの上面のエリア ID（0 は歩けない）
      (void)fx; (void)fz; (void)ymin; (void)ymax;
    }
  }
}
```

`rcSpan` の `smin` は下端（含む）、`smax` は上端（含まない）です。どちらも 13 ビットなので、`RC_SPAN_MAX_HEIGHT`（8191）が上限です。`area` は 6 ビットでエリア ID（0〜63）です。

## rcCompactHeightfield {#compact}

「空いている空間」を読み取りに向いた配列で持ちます。公式の説明によるとスパンの追加と削除には向きません。隣り合う柱のつながり（軸方向の隣）が計算されていて領域、距離、エリアの情報もこの構造体の中の配列に入ります。

主なメンバーは次のとおりです。`cells` は柱ごとの `rcCompactCell`（`index` が柱の最初のスパンの番号、`count` がスパンの個数）の配列で、長さ `width * height` です。`spans` は `rcCompactSpan` の配列で長さ `spanCount` です。`dist` はスパンごとの境界距離、`areas` はスパンごとのエリア ID です。`maxDistance` と `maxRegions` は距離と領域の最大値です。

`rcCompactSpan` は `y`（空間の下端。固体の上面の高さ）、`h`（空間の高さ）、`reg`（領域の番号）、`con`（4 方向のつながり）を持ちます。`con` は 24 ビットで方向ごとに 6 ビットです。方向は次の座標のずれで表されます。

```text
方向 0 = (-1,  0)    x が 1 つ小さい隣
方向 1 = ( 0, +1)    z が 1 つ大きい隣
方向 2 = (+1,  0)    x が 1 つ大きい隣
方向 3 = ( 0, -1)    z が 1 つ小さい隣
```

隣のスパンの番号を方向 `dir` で取り出すには、`rcGetCon` を使います。`RC_NOT_CONNECTED`（63）ならつながりがありません。`rcGetDirOffsetX` と `rcGetDirOffsetY` は方向に対する格子の座標のずれ（`Y` の名前ですが、実際は z 軸方向）を返します。方向の値は 4 で割った余りに丸められます（6 は 2 として扱われる）。公式の走査の例をコメントを足して示します。

```cpp
// chf は rcCompactHeightfield への参照
const float cs = chf.cs;
const float ch = chf.ch;

for (int z = 0; z < chf.height; ++z) {
  for (int x = 0; x < chf.width; ++x) {
    // 柱のセル。index から count 個が、この柱のスパン
    const rcCompactCell& c = chf.cells[x + z * chf.width];
    for (unsigned i = c.index, ni = c.index + c.count; i < ni; ++i) {
      const rcCompactSpan& s = chf.spans[i];

      // 空間の床の高さ。公式のコードは (s.y + 1) * ch としている（床の 1 つ上のボクセル）
      const float fy = chf.bmin[1] + (s.y + 1) * ch;
      (void)fy;

      // エリア ID の判定
      if (chf.areas[i] == RC_WALKABLE_AREA) {
        // 既定の「歩ける」エリア
      } else if (chf.areas[i] == RC_NULL_AREA) {
        // 歩けない（フィルターや縮小で外れた）
      } else {
        // 独自に付けたエリア
      }

      // 4 方向の隣を調べる
      for (int dir = 0; dir < 4; ++dir) {
        if (rcGetCon(s, dir) == RC_NOT_CONNECTED) continue;  // 行き来できない
        const int nx = x + rcGetDirOffsetX(dir);
        const int nz = z + rcGetDirOffsetY(dir);
        // 隣の柱の先頭番号に、つながりの値（柱の中での順番）を足す
        const int ni2 = static_cast<int>(chf.cells[nx + nz * chf.width].index) +
                        rcGetCon(s, dir);
        const rcCompactSpan& ns = chf.spans[ni2];
        (void)ns;
      }
    }
  }
}
```

公式のドキュメントの例には隣の番号を求める行で `rcGetCon(s, 0)` と書かれた箇所がありますが、方向 `dir` の値を使うのが正しい使い方です。上のコードは `dir` を使うように直してあります。

## rcContour と rcContourSet {#contour}

`rcContourSet` は領域ごとの輪郭 `rcContour` の集まりです。全部の輪郭は集合の `bmin`・`cs`・`ch` を共有します。輪郭は `xz` 平面に投影すると単純な多角形になります。ただし、境界の高さは変化してかまいません。

`rcContour` は簡略化した頂点 `verts`（`nverts` 個）と生の頂点 `rverts`（`nrverts` 個）を持ちます。どちらも、`(x, y, z, r)` の 4 つの `int` が 1 頂点です。`r` には領域とつながりの情報が詰められています。

```cpp
// 輪郭の頂点 i の r の値
int r = verts[i * 4 + 3];
int region_id = r & RC_CONTOUR_REG_MASK;  // 0xffff で、領域の番号を取り出す
if (r & RC_BORDER_VERTEX) {
  // この辺は、固体の境界（タイルの境界で、後で除かれる頂点でもある）
}
if (r & RC_AREA_BORDER) {
  // この辺は、異なるエリアの境目
}
```

頂点をワールド座標に戻すには次のようにします。

```cpp
// cset は rcContourSet。vertX などは verts の整数
float world_x = cset.bmin[0] + vert_x * cset.cs;
float world_y = cset.bmin[1] + vert_y * cset.ch;
float world_z = cset.bmin[2] + vert_z * cset.cs;
```

## rcPolyMesh {#polymesh}

ポリゴンメッシュです。3 個から `nvp` 個の頂点を持つ凸ポリゴンの集まりで、頂点は `cs` と `ch` の格子に並びます。公式の説明では「重なる可能性のある」凸ポリゴンとされています。

`verts` は `(x, y, z)` の 3 つの `unsigned short` を頂点の個数ぶん並べたものです。ワールドの座標は次のとおりです。

```cpp
float world_x = bmin[0] + verts[i * 3 + 0] * cs;
float world_y = bmin[1] + verts[i * 3 + 1] * ch;
float world_z = bmin[2] + verts[i * 3 + 2] * cs;
```

`polys` は 1 ポリゴンあたり `nvp * 2` 個の `unsigned short` で、前半が頂点の番号、後半が各辺の隣のポリゴンの番号です。頂点の番号の並びは最初の `RC_MESH_NULL_IDX`（0xffff）で終わります。隣の番号が `RC_MESH_NULL_IDX` ならその辺は隣のポリゴンのない境界（壁）です。公式の例では `nvp = 6` で次のような 1 ポリゴンです。

```text
(1, 3, 4, 8, NULL, NULL,   18, NULL, 21, NULL, NULL, NULL)
 └─ 頂点 (1, 3, 4, 8) の 4 角形 ─┘   └─ 隣: 辺 1→3 が 18 番、辺 4→8 が 21 番 ─┘
辺 3→4 と 8→1 は、隣のない境界
```

注意が要るのは隣の番号が辺の「始点の位置」に対応することです。辺 `n` は頂点 `n` から頂点 `n + 1` へ向かう辺で、隣の番号は `p[n + nvp]` です。

そのほか `regs`（領域の番号）、`flags`（呼び出し側が決めるフラグ）、`areas`（エリア ID）がポリゴンの個数ぶんあります。標準の工程は歩けるポリゴンに `RC_WALKABLE_AREA` を付けますが、ID はあとで好きな値に変えて、ゲームの要求に合わせられます。`maxpolys` は確保した個数で `npolys` は実際の個数です。公式の走査の例は次のとおりです。

```cpp
const int nvp = mesh.nvp;
for (int i = 0; i < mesh.npolys; ++i) {
  const unsigned short* p = &mesh.polys[i * nvp * 2];
  for (int j = 0; j < nvp; ++j) {
    if (p[j] == RC_MESH_NULL_IDX) break;  // 頂点の列の終わり
    if (p[j + nvp] == RC_MESH_NULL_IDX) {
      // 頂点 j から始まる辺は、境界
    } else {
      // この辺は、ポリゴン p[j + nvp] とつながる
    }
    const unsigned short* v = &mesh.verts[p[j] * 3];
    const float x = mesh.bmin[0] + v[0] * mesh.cs;
    const float y = mesh.bmin[1] + v[1] * mesh.ch;
    const float z = mesh.bmin[2] + v[2] * mesh.cs;
    (void)x; (void)y; (void)z;
  }
}
```

## rcPolyMeshDetail {#detailmesh}

ポリゴンメッシュの各ポリゴンの高さの詳細を持つ三角形のメッシュです。ポリゴンごとに独立した小さなメッシュ（サブメッシュ）を持ち全部を 1 つの配列に並べています。

`meshes` はサブメッシュごとに `(頂点の先頭番号, 頂点数, 三角形の先頭番号, 三角形数)` の 4 つの `unsigned int` です。サブメッシュはポリゴンメッシュのポリゴンと同じ順番に並びます。たとえば、詳細メッシュの 5 番はポリゴンの 5 番に対応します。1 つのサブメッシュは頂点が 127 個、三角形が 255 個までです。

`verts` は `(x, y, z)` の `float` でワールドの座標です。サブメッシュごとに独立しているので、重複があります。各サブメッシュの先頭の頂点は対応するポリゴンの頂点と同じ順番で並びそのあとに追加の詳細頂点が続きます。ポリゴンが 5 頂点ならサブメッシュは最低でも 5 頂点で、先頭の 5 つがポリゴンの頂点と一致します。

`tris` は `(頂点 A, 頂点 B, 頂点 C, フラグ)` の 4 つの `unsigned char` で、1 三角形です。頂点の番号はサブメッシュの中のローカルな番号です。全体の番号にするにはサブメッシュの頂点の先頭番号を足します。たとえば、先頭番号が 5 で三角形が `(4, 8, 7, 0)` なら実際の頂点は `(4+5, 8+5, 7+5)` です。

フラグは各辺が内部の辺か外部の辺かを 2 ビットずつ持ちます。辺 AB は下位の 2 ビット、辺 BC は次の 2 ビット（`>> 2`）、辺 CA はその次（`>> 4`）です。外部の辺は別のサブメッシュや領域のないところへの出入り口です。判定は次のとおりです。

```cpp
if (((flags >> 2) & 0x3) != 0) {
  // 辺 BC は、外部の辺
}
```

公式の走査の例を下に示します。

```cpp
// dmesh は rcPolyMeshDetail への参照
for (int i = 0; i < dmesh.nmeshes; ++i) {
  const unsigned int* mesh_def = &dmesh.meshes[i * 4];
  const unsigned int base_verts = mesh_def[0];
  const unsigned int base_tri = mesh_def[2];
  const int ntris = static_cast<int>(mesh_def[3]);

  const float* verts = &dmesh.verts[base_verts * 3];       // このサブメッシュの頂点
  const unsigned char* tris = &dmesh.tris[base_tri * 4];   // このサブメッシュの三角形

  for (int j = 0; j < ntris; ++j) {
    // 三角形 j の頂点 A の座標。tris[j*4+0] はローカル番号
    const float* a = &verts[tris[j * 4 + 0] * 3];
    (void)a;
  }
}
```

公式の例では `verts[tris[j*4+0]*3]` のように x だけを取り出して、`y` と `z` の添え字を `+1`・`+2` にしていない書き方になっています。座標を取り出すなら上のように 3 つの値を連続して読んでください。

## rcHeightfieldLayerSet {#layerset}

`rcHeightfieldLayerSet` は高さフィールドを重ならない層に分けたものです。`rcBuildHeightfieldLayers` で作ります（[タイルメッシュ](tiled.md#layers)）。各層 `rcHeightfieldLayer` は `heights`・`areas`・`cons` の 3 つのバイト配列（長さ `width * height`）と使える範囲（`minx`・`maxx`・`miny`・`maxy`・`hmin`・`hmax`）を持ちます。層ごとの高さは 8 ビットで、`hmin` を基準にした値です。

## 定数の早見表

| 定数 | 値 | 意味 |
| --- | --- | --- |
| `RC_NULL_AREA` | 0 | 歩けない |
| `RC_WALKABLE_AREA` | 63 | 既定の歩ける。エリア ID の最大 |
| `RC_NOT_CONNECTED` | 0x3f | スパンの隣とのつながりなし |
| `RC_MESH_NULL_IDX` | 0xffff | ポリゴンメッシュの空の番号 |
| `RC_BORDER_REG` | 0x8000 | 外周の余白の領域（歩けない） |
| `RC_MULTIPLE_REGS` | 0 | 複数の領域にまたがるポリゴン |
| `RC_BORDER_VERTEX` | 0x10000 | タイルの境界上の頂点 |
| `RC_AREA_BORDER` | 0x20000 | エリアの境目 |
| `RC_CONTOUR_REG_MASK` | 0xffff | 輪郭の頂点の `r` から領域の番号を取る |
| `RC_SPAN_MAX_HEIGHT` | 8191 | スパンの高さの上限（13 ビット） |

## DetourCommon.h の数学ヘルパー {#detour-common}

Detour は、ベクトルの計算を自前で持っています（`Detour/Include/DetourCommon.h`）。ナビメッシュの座標は `float[3]` の素の配列で渡されるので、SimpleMath などに変換せず、そのまま計算できるように用意されたものです。Recast 側にも同じ名前の `rcV...`（`rcVadd`・`rcVsub`・`rcVdot`・`rcVcross`・`rcVmad` など）があります。ここに挙げるのは、`dt` 版です。ナビメッシュの座標は、ゲームの座標から変換して使うので（[導入と組み込み](integration.md)）、これらは「ナビメッシュ側の座標を、その場で少し調べる」ときに使います。

- ベクトル: `dtVadd`・`dtVsub`・`dtVscale`・`dtVmad`（`v1 + v2 * s`）・`dtVlerp`・`dtVcross`・`dtVdot`・`dtVcopy`・`dtVset`・`dtVmin`・`dtVmax`（成分ごとの最小・最大を、引数の配列へ入れる）・`dtVnormalize` です。
- 長さと距離: `dtVlen`・`dtVlenSqr`・`dtVdist`・`dtVdistSqr` は 3 次元です。`dtVdist2D`・`dtVdist2DSqr`・`dtVdot2D`・`dtVperp2D` は、Y（高さ）を無視した XZ 平面の計算です。平面の上で調べるものが多いのは、ナビメッシュが、高さのある平面の集まりだからです。2 乗のまま比べられる版（`...Sqr`）があるのは、平方根を避けて、距離の比較を軽くするためです。
- 判定: `dtVequal` は、2 点の距離の 2 乗が小さな値（`1/16384` の 2 乗）より小さいかを見ます。`dtVisfinite`・`dtVisfinite2D` は、NaN や無限大が入っていないかを調べます。
- 三角形と点: `dtTriArea2D(a, b, c)` は、XZ 平面の符号つきの面積の 2 倍で、`dtTriArea2D` の符号が点の左右（巻き方向）の判定になります。`dtClosestPtPointTriangle` は三角形上の最も近い点を、`dtClosestHeightPointTriangle` はその点の高さを返します。
- 多角形と線分: `dtPointInPolygon`（点が凸ポリゴンの内側か）・`dtDistancePtPolyEdgesSqr`・`dtDistancePtSegSqr2D`（点と線分の 2 乗の距離と、線分上の位置 `t`）・`dtIntersectSegmentPoly2D`・`dtIntersectSegSeg2D`・`dtOverlapPolyPoly2D`・`dtCalcPolyCenter`（凸ポリゴンの重心）です。
- 範囲: `dtOverlapBounds`（AABB が重なるか）と `dtOverlapQuantBounds`（BV ツリーの量子化した範囲の比較）です。
- 乱数: `dtRandomPointInConvexPoly(pts, npts, areas, s, t, out)` は、凸ポリゴンの中の、一様な点を返します。`s` と `t` は 0 から 1 の乱数で、`areas` は作業用の領域です（ランダムな地点を選ぶ処理で使われると考えられますが、呼び元は確かめていません）。
- 整数とエンディアン: `dtNextPow2`・`dtIlog2`・`dtAlign4`・`dtOppositeTile(side)`（タイルの隣の向きの反転。`(side + 4) & 7`）・`dtSwapEndian` です。`dtSwapEndian` は、ナビメッシュのデータを、別のエンディアンの機械で読むための関数です。

テンプレートの `dtMin`・`dtMax`・`dtAbs`・`dtSqr`・`dtClamp`・`dtSwap` もあります。ゲーム側で `std::min` や `std::clamp` が使えるなら、自分のコードでは使う必要がありません。

## ゲームでの使いどころ

これらのデータを直接読む場面は多くありません。たとえば、ナビメッシュを自前のデバッグ描画で表示するなら `rcPolyMesh` の `polys` を走査して、頂点を `cs` と `ch` でワールドに戻します。公式の `DebugUtils` が同じことをしています。ナビメッシュの生成途中のデータを書き換えて、独自の印付け（カバー ポイントなど）を行うときは、コンパクト高さフィールドの `areas` を直接書き換えます。

## よくあるミス

??? failure "`rcPolyMesh` の座標をワールドの座標と思って読む"
    `verts` は `bmin` からの整数の格子の座標です。次の式で戻さないと原点付近に固まった座標になります。

    $$
    x_{\text{世界}} = b_{\min} + i \, c_s
    $$

    $b_{\min}$ は `bmin`（その軸の値、m）、$i$ は `verts` の整数の値、$c_s$ は `cs` です（高さの軸は `ch` を使います）。たとえば $b_{\min} = -10$、$c_s = 0.3$、$i = 50$ なら $-10 + 50 \times 0.3 = 5.0$ m です。

??? failure "詳細メッシュの三角形の頂点番号を全体の番号として使う"
    `tris` の番号はサブメッシュ内のローカル番号です。サブメッシュの頂点の先頭番号を足してから、`verts` を引きます。

??? failure "`areas` と `flags` を混同する"
    `areas`（エリア ID）は通行コストなどの「種類」を `flags`（フラグ）は、通れるかどうかの「許可のビット」を表します。Recast は `flags` を埋めません。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 高さフィールドは、スパンの連結リスト。コンパクト版は配列と 4 方向のつながり
    - [x] 輪郭の頂点は `(x, y, z, r)`。`r` から領域と境界の印を取る
    - [x] ポリゴンは `nvp * 2` 個の `unsigned short`。前半が頂点、後半が隣
    - [x] 詳細メッシュはサブメッシュの並び。三角形の頂点番号はローカル
    - [x] 整数の座標は `bmin + 値 × cs`（高さは `ch`）でワールドに戻す

## 関連ページ

- [Recast：ナビメッシュを作る](build.md)
- [ボクセル化とフィルター](voxelize.md)
- [領域・輪郭・ポリゴン](polygonize.md)
- [タイルメッシュ](tiled.md)
