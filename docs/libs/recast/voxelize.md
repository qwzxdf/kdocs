---
title: ボクセル化とフィルター
tags:
  - 外部ライブラリ
  - AI
---

# ボクセル化とフィルター

Recast の最初の工程は三角形の山をボクセルの柱に変えることです。三角形のままでは「頭の上に天井があるか」「隣の床との段差はいくつか」といった問いに答えるのが大変です。ボクセルにすればどれも整数の比べ算になります。

このページではボクセル化（高さフィールドの作成と三角形の書き込み）、フィルター、コンパクト化、エリアの印付けを関数ごとに説明します。公式のヘッダー（`Recast.h`）の説明に `RecastFilter.cpp` などのソースを読んで確かめた内容を足しています。

!!! tip "ポイント"
    高さフィールドは xz 平面の格子の「柱」ごとに障害物がある範囲（スパン）を持ちます。三角形は `rcMarkWalkableTriangles` で歩ける印を付けてから、`rcRasterizeTriangles` で書き込みます。そのあと 3 つのフィルターで、乗り越えられる低い障害物・崖の縁・低すぎる天井の下を整えます。`rcFilterLedgeSpans` は `rcFilterLowHangingWalkableObstacles` の後に呼びます。コンパクト化で空いている空間の表現に作り替え `rcErodeWalkableArea` でエージェントの半径を焼き込みます。

## 高さフィールドと「スパン」

**高さフィールド**（`rcHeightfield`）は xz 平面を `cs` 四方の格子に分け各マス（柱）に「障害物（固体）がある高さの範囲」を、下から順に持ちます。この 1 つの範囲が**スパン**（`rcSpan`）です。スパンの下端 `smin` と上端 `smax` は柱の底（`bmin` の y）から数えた `ch` の個数です。

<svg class="fig flow" viewBox="0 0 760 260" role="img" aria-label="高さフィールドの柱とスパン">
<text x="14" y="22" class="fig-title">高さフィールドの柱とスパン（横から見た図）</text>
<g stroke="currentColor" stroke-width="1" fill="none">
<line x1="60" y1="230" x2="700" y2="230"/>
<line x1="60" y1="230" x2="60" y2="40"/>
</g>
<g fill="rgba(150,150,150,0.45)" stroke="currentColor" stroke-width="1">
<rect x="60" y="190" width="60" height="40"/>
<rect x="120" y="190" width="60" height="40"/>
<rect x="180" y="170" width="60" height="60"/>
<rect x="240" y="150" width="60" height="80"/>
<rect x="300" y="130" width="60" height="100"/>
<rect x="360" y="130" width="60" height="100"/>
<rect x="420" y="190" width="60" height="40"/>
<rect x="480" y="190" width="60" height="40"/>
<rect x="540" y="190" width="60" height="40"/>
<rect x="600" y="190" width="60" height="40"/>
</g>
<g fill="rgba(150,150,150,0.45)" stroke="currentColor" stroke-width="1">
<rect x="420" y="70" width="240" height="30"/>
</g>
<g fill="rgba(76,139,245,0.25)" stroke="#4c8bf5" stroke-width="2">
<rect x="540" y="100" width="60" height="90"/>
</g>
<text x="436" y="90" style="font-size:12px">2 つ目のスパン（天井）</text>
<text x="426" y="215" style="font-size:12px">1 つ目のスパン（床）</text>
<text x="545" y="150" style="font-size:12px">空き (≧ walkableHeight)</text>
<text x="68" y="60" style="font-size:12px">縦軸: ch の個数。smin ≤ 高さ &lt; smax が固体</text>
</svg>

図の右側の柱には床と天井の 2 つのスパンがあります。間の空きが `walkableHeight` 以上なら床のスパンの上面を歩ける場所の候補にできます。左側のようにスパンが 1 つしかない柱は、ただの地面です。スパンどうしは同じ柱の中で高さの順に `next` ポインターでつながっています。

スパンの `smin` と `smax` はそれぞれ 13 ビットです。そのため、`RC_SPAN_MAX_HEIGHT`（8191）が上限です。ワールドの高さが `ch` の 8191 倍を超えると、書き込めません。たとえば `ch = 0.2` なら約 1638 m、`ch = 0.1` なら約 819 m です。山のような地形で `ch` を小さくしたいときは、この上限に注意してください。スパンのエリア ID は 6 ビットで、0〜63 です。

## ボクセル化 {#rasterize}

### rcCalcBounds

```cpp
void rcCalcBounds(const float* verts, int numVerts, float* minBounds, float* maxBounds);
```

頂点の配列（`x, y, z` の並び）から、AABB を求めます。最小と最大の座標はそれぞれ `float[3]` に出力されます。入力のメッシュ全体を囲む範囲が、ほしいときに使います。頂点が 0 個のときの動作は定義されていないので（先頭の頂点で初期化する作りです）、空のメッシュは呼ぶ前に除いてください。

### rcCalcGridSize

```cpp
void rcCalcGridSize(const float* minBounds, const float* maxBounds, float cellSize,
                    int* sizeX, int* sizeZ);
```

範囲と `cs` から格子の幅（x）と奥行き（z）をボクセルの個数で求めます。ソースでは `(int)((max - min) / cellSize + 0.5f)` で四捨五入です。

$$
n = \left\lfloor \frac{x_{\max} - x_{\min}}{c_s} + 0.5 \right\rfloor
$$

$n$ は格子の個数（幅または奥行き）、$x_{\max}$ と $x_{\min}$ は範囲の両端（`bmax` と `bmin` のその軸の値、m）、$c_s$ は `cs`（ボクセルの水平の大きさ、m）です。範囲を 1 マスの大きさで割れば何マス分かが出て、0.5 を足してから切り捨てることで、四捨五入になります。たとえば、範囲が 10.0 で `cs = 0.3` なら 10.0 / 0.3 ≒ 33.3 に 0.5 を足して 33 です。33 × 0.3 = 9.9 なので、端の 0.1 は格子の外に出ます。`rcCreateHeightfield` には `bmax` も渡すので格子の端と `bmax` は、わずかにずれることがあります。

### rcAllocHeightfield と rcCreateHeightfield と rcFreeHeightField

```cpp
rcHeightfield* rcAllocHeightfield();
bool rcCreateHeightfield(rcContext* context, rcHeightfield& heightfield, int sizeX, int sizeZ,
                         const float* minBounds, const float* maxBounds,
                         float cellSize, float cellHeight);
void rcFreeHeightField(rcHeightfield* heightfield);
```

`rcAllocHeightfield` は空の高さフィールドを確保して返します。失敗すると `nullptr` です。`rcCreateHeightfield` が初期化で `sizeX × sizeZ` 本の柱の先頭ポインターの配列を確保して 0 で埋めます。メモリが足りなければ `false` を返します。引数の `cellSize` と `cellHeight` は `rcConfig` の `cs` と `ch` です。`rcFreeHeightField` は確保した高さフィールドを解放します。`nullptr` を渡しても安全です（ソースを読んで確認）。関数名の `Field` の `F` は他の `rcFree...` と違って大文字です。

### rcMarkWalkableTriangles {#markwalkable}

```cpp
void rcMarkWalkableTriangles(rcContext* context, float walkableSlopeAngle,
                             const float* verts, int numVerts,
                             const int* tris, int numTris, unsigned char* triAreaIDs);
```

傾斜が `walkableSlopeAngle`（度）より緩い三角形のエリア ID を `RC_WALKABLE_AREA`（63）にします。歩けない三角形の ID は変えません。つまり、出力の `triAreaIDs` は事前に 0 で初期化しておく必要があります。呼び出し側が確保して長さは三角形の個数以上です。

判定は三角形の法線の Y 成分が、`cos(傾斜)` より大きいかどうかです。法線は (v1 − v0) と (v2 − v0) の外積で、正規化されます（`Recast.cpp` を読んで確認）。そのため、三角形の頂点の並び順が逆だと法線が下向きになり上向きの床が「歩けない」ことになります。

### rcClearUnwalkableTriangles

```cpp
void rcClearUnwalkableTriangles(rcContext* context, float walkableSlopeAngle,
                                const float* verts, int numVerts,
                                const int* tris, int numTris, unsigned char* triAreaIDs);
```

こちらは逆で傾斜が `walkableSlopeAngle` 以上の三角形の ID を `RC_NULL_AREA`（0）にします。歩ける三角形の ID は変えません。すでにメッシュごとにエリアの種類（たとえば水や道）を決めた `triAreaIDs` があるときに、ID を壊さずに急な面だけを歩けなくしたいときに使います。`rcMarkWalkableTriangles` は 63 で上書きしてしまうので、使い分けます。

### rcRasterizeTriangle と rcRasterizeTriangles

```cpp
bool rcRasterizeTriangle(rcContext* context, const float* v0, const float* v1, const float* v2,
                         unsigned char areaID, rcHeightfield& heightfield, int flagMergeThreshold = 1);

// int のインデックス
bool rcRasterizeTriangles(rcContext* context, const float* verts, int numVerts,
                          const int* tris, const unsigned char* triAreaIDs, int numTris,
                          rcHeightfield& heightfield, int flagMergeThreshold = 1);
// unsigned short のインデックス
bool rcRasterizeTriangles(rcContext* context, const float* verts, int numVerts,
                          const unsigned short* tris, const unsigned char* triAreaIDs, int numTris,
                          rcHeightfield& heightfield, int flagMergeThreshold = 1);
// 三角形の頂点を 9 個の float で直接並べた配列
bool rcRasterizeTriangles(rcContext* context, const float* verts, const unsigned char* triAreaIDs,
                          int numTris, rcHeightfield& heightfield, int flagMergeThreshold = 1);
```

三角形を高さフィールドの柱にスパンとして書き込みます。4 つの形があります。`rcRasterizeTriangle` は 1 枚の三角形だけを書きます。メッシュ全体では `rcRasterizeTriangles` を 1 回呼ぶほうが効率的です（ヘッダーの注意書き）。インデックス付きのメッシュには `int` 版と `unsigned short` 版があります。頂点を三角形ごとに 3 つ並べた配列には、`numVerts` を取らない版があります。`numVerts` を取る版でもその引数は使われません（ヘッダーに「unused」と書かれています）。

三角形が高さフィールドの格子と重ならなければ、何も足されません。呼び出しは成功（`true`）です。メモリ不足などで書き込めなかったときだけ `false` を返します。ソースの結果は保守的なラスタライズです。三角形が少しでもかかった柱にはスパンが作られます。そのため、傾斜した床の下側に少し余分なスパンが出ることがあります。これが後で `rcFilterLedgeSpans` で崖の縁を取り除く理由です。

`flagMergeThreshold` は重なるスパンどうしを併合するときのエリア ID の扱いを決めます。同じ柱のスパンが重なると 1 つに併合されます。このとき、上端 `smax` の差が `flagMergeThreshold` 以内ならエリア ID は大きいほうが採用されます（ソースを読んで確認）。「ID が大きいほど優先」という約束です。`RC_WALKABLE_AREA`（63）は最大なので歩ける面はほぼ同じ高さで重なる歩けない面（0）より優先されます。公式のサンプルはこの値に `walkableClimb` を渡しています。段差ぶんまでの高さの違いは同じ面と見なして、歩ける印を残すという意味です。

### 複数のメッシュを書き込む

複数のメッシュ（地形と建物など）があるときは、メッシュごとに変換と印付けをして、同じ高さフィールドに繰り返し書き込みます。

```cpp
// 地形と建物を、別々のメッシュとして、同じ高さフィールドに書き込む。
// 三角形ごとの ID の配列は、最大の三角形数ぶんを 1 回だけ確保して使い回す
std::vector<unsigned char> areas(std::max(terrain.numTris, building.numTris));

for (const NavInput* mesh : {&terrain, &building}) {
  std::fill(areas.begin(), areas.end(), 0);  // 前のメッシュの ID を消す（0 = 歩けない）
  rcMarkWalkableTriangles(ctx, slope, mesh->verts, mesh->numVerts, mesh->tris,
                          mesh->numTris, areas.data());
  if (!rcRasterizeTriangles(ctx, mesh->verts, mesh->numVerts, mesh->tris,
                            areas.data(), mesh->numTris, *solid, climb)) {
    return false;  // メモリ不足
  }
}
```

`areas` を毎回 0 に戻さないと前のメッシュの ID が残り三角形数の多いメッシュの後に少ないメッシュを渡したとき、古い値が混ざります。ID を 0 にする前提は `rcMarkWalkableTriangles` が「歩ける三角形にだけ 63 を足す」からです。

### rcAddSpan

```cpp
bool rcAddSpan(rcContext* context, rcHeightfield& heightfield, int x, int z,
               unsigned short spanMin, unsigned short spanMax,
               unsigned char areaID, int flagMergeThreshold);
```

高さフィールドの柱 (`x`, `z`) にスパンを直接足します。`spanMin` と `spanMax` はボクセルの個数で、`spanMin < spanMax` かつ `spanMax <= RC_SPAN_MAX_HEIGHT` が必要です。`areaID` の上限は `RC_WALKABLE_AREA`（63）です。重なる既存のスパンとは上で説明した規則で併合されます。三角形では表せない形（ボクセルで作った地形など）をナビメッシュの入力にするときに使います。

### rcGetHeightFieldSpanCount

```cpp
int rcGetHeightFieldSpanCount(rcContext* context, const rcHeightfield& heightfield);
```

高さフィールド全体のスパンの個数を返します。メモリ使用量の見積もりに使えます。1 つのスパンは固定長の `rcSpan` です（`smin`・`smax`・`area` のビットフィールドが 4 バイトと、次のスパンへのポインター 1 本）。

## フィルター {#filters}

ラスタライズの結果は保守的です。そのため、床の縁がせり出していたり天井の低い場所が歩けることになっていたりします。3 つのフィルターで整えます。どれも高さフィールドのスパンのエリア ID を `RC_NULL_AREA`（歩けない）に書き換えるか、元に戻します。ソースを読んだ内容を順に説明します。

### rcFilterLowHangingWalkableObstacles

```cpp
void rcFilterLowHangingWalkableObstacles(rcContext* context, int walkableClimb,
                                         rcHeightfield& heightfield);
```

縁石や階段の 1 段のような低い障害物を歩ける面に戻します。柱を下から見て歩けない（ID が 0）スパンの直前（すぐ下）のスパンが歩けて、かつ上端の差 `span.smax − previous.smax` が `walkableClimb` 以下なら歩けない側のスパンに下のスパンの ID を写します。ヘッダーの式は `<` ですがソースの判定は `<=` です。

この処理のおかげで段差が階段状に並んだメッシュで、ナビメッシュが段を乗り越えて流れます。一方で、1 つ下のスパンが歩けない場合は何もしません。連続した歩けないスパンをドミノ式に歩ける扱いにしないためです（ソースのコメント）。

### rcFilterLedgeSpans

```cpp
void rcFilterLedgeSpans(rcContext* context, int walkableHeight, int walkableClimb,
                        rcHeightfield& heightfield);
```

崖の縁（ledge）のスパンを歩けなくします。保守的なラスタライズで増えた崖の上に「張り出した」領域を取り除くのが目的です。

ある歩けるスパンについて 4 方向の隣の柱を調べます。隣のスパンのうち頭の高さ `walkableHeight` ぶんの隙間があって行き来できるものだけが、比べる対象です。そのうち床の高さの差が `-walkableClimb` より低い（`walkableClimb` より深く落ちる）ものが 1 つでもあれば、崖の縁として歩けなくします。さらに、行き来できる隣の床の最も高いものと最も低いものの差が `walkableClimb` を超えるとき（急な斜面）も、歩けなくします。

高さフィールドの外側に隣がある（端の柱の）ときは、崖として扱われます。つまり、高さフィールドの外周 1 ボクセルは、必ず歩けなくなります。タイルで外周に余白（`borderSize`）を取るのもこの性質があるためです（[タイルメッシュ](tiled.md)）。

公式の警告のとおり `rcFilterLowHangingWalkableObstacles` の効果を上書きするので、両方を使うときは `rcFilterLedgeSpans` を後に呼びます。

### rcFilterWalkableLowHeightSpans

```cpp
void rcFilterWalkableLowHeightSpans(rcContext* context, int walkableHeight,
                                    rcHeightfield& heightfield);
```

頭上の空間が低すぎるスパンを歩けなくします。柱の中でスパンの上端 `smax`（床の高さ）から、次のスパンの下端 `smin`（天井の高さ）までの距離が `walkableHeight` より小さいと歩けなくなります。次のスパンがなければ高さフィールドの最大の高さまでを空間と見なします。机の下や低い梁の下に入れない、という判定です。

### フィルターの組み合わせ

3 つのフィルターは独立していて、必要なものだけを使えます。RecastDemo では 3 つとも画面のチェック ボックスで切り替えられます。切るとどうなるかは次のとおりです。

1. `rcFilterLowHangingWalkableObstacles` を切ると階段や縁石の 1 段ごとにナビメッシュが切れる場合があります。
2. `rcFilterLedgeSpans` を切ると崖の縁の外側に空中に張り出した領域が残ります。
3. `rcFilterWalkableLowHeightSpans` を切ると低い天井の下にもナビメッシュが広がります。

## コンパクト化 {#compact}

### rcAllocCompactHeightfield と rcBuildCompactHeightfield と rcFreeCompactHeightfield

```cpp
rcCompactHeightfield* rcAllocCompactHeightfield();
bool rcBuildCompactHeightfield(rcContext* context, int walkableHeight, int walkableClimb,
                               const rcHeightfield& heightfield,
                               rcCompactHeightfield& compactHeightfield);
void rcFreeCompactHeightfield(rcCompactHeightfield* compactHeightfield);
```

高さフィールドが「固体のある範囲」を持つのに対して、コンパクト高さフィールドは「空いている空間」を持ちます。公式の説明では読み取りに向いた効率のよい形で、スパンの追加と削除には向きません。出力の `compactHeightfield` は `rcAllocCompactHeightfield` で確保済みのものを渡します。

この関数は歩ける（ID が 0 でない）スパンの上の空間だけをコンパクトなスパン（`rcCompactSpan`）にします。このとき、隣の柱との**つながり**も計算します。2 つのスパンが「つながる」条件は隣へ行ける隙間が `walkableHeight` 以上あり床の高さの差が `walkableClimb` 以下であることです。つながりの情報は 4 方向（x−1、z+1、x+1、z−1）に方向あたり 6 ビットで、24 ビットに詰められます。6 ビットで表せるのは 0〜62 の相手のスパン番号と 63（`RC_NOT_CONNECTED`：つながりなし）です。

ここで作った時点では領域（`reg`）も距離（`dist`）も未計算です。公式の説明のとおりこれは「コンパクト高さフィールドを完成させる過程の最初」で、フィルター、距離フィールド、領域の構築がこのあとに続きます。入力の高さフィールドは変換が終われば不要なので、すぐ `rcFreeHeightField` で解放します。

### rcErodeWalkableArea

```cpp
bool rcErodeWalkableArea(rcContext* context, int erosionRadius,
                         rcCompactHeightfield& compactHeightfield);
```

歩ける範囲を境界や障害物から、指定した半径ぶん縮めます。境界や障害物から半径より近いスパンを歩けなくします。`erosionRadius` はボクセルの個数で範囲は `0 < 値 < 255` です。通常、`rcConfig` の `walkableRadius` を渡します。

ソースではまず各スパンの「境界までの距離」を求めます。境界のスパンを 0 として直交する隣へ 2 ずつ増える距離の近似です。そして、`erosionRadius * 2` 未満のスパンを歩けない（`RC_NULL_AREA`）にします。この関数は公式の説明どおり通常、高さフィールドを作った直後に呼びます。

実行時の影響が大きい処理です。ナビメッシュの縁が障害物から半径ぶん内側に引っ込むので、エージェントの中心の 1 点で、衝突を考えずに経路を探せます（[rcConfig](config.md#walkableradius)）。

## エリアの印付け {#areas}

道・水・毒の沼のように通行コストが違う場所を作りたいときは、コンパクト高さフィールドの段階で、エリア ID を書き込みます。ID は 0〜63 で 0（`RC_NULL_AREA`）は歩けない、63（`RC_WALKABLE_AREA`）は既定の「歩ける」です。エリアの ID はナビメッシュに残り実行時のコスト（[フィルター](query.md#filter)）に使えます。

印付けは `rcErodeWalkableArea` の**後**が普通です（RecastDemo もそうです）。ID を書く 3 つの関数はすでに歩けない（`RC_NULL_AREA`）スパンには書き込みません（ソースを読んで確認）。縮小で歩けなくなった所に後から ID を付けても、無視されます。複数の関数を呼ぶと後から呼んだものが上書きするので、広い範囲から先に狭い範囲を後に呼びます。

### rcMarkBoxArea

```cpp
void rcMarkBoxArea(rcContext* context, const float* boxMinBounds, const float* boxMaxBounds,
                   unsigned char areaId, rcCompactHeightfield& compactHeightfield);
```

AABB の中にあるスパンにエリア ID を付けます。最小と最大の座標はワールドの単位（wu）です。箱が格子の外にあれば何もしません。格子と一部が重なるときは格子の範囲に切り詰めます。

### rcMarkConvexPolyArea

```cpp
void rcMarkConvexPolyArea(rcContext* context, const float* verts, int numVerts,
                          float minY, float maxY, unsigned char areaId,
                          rcCompactHeightfield& compactHeightfield);
```

凸多角形の柱の中にあるスパンにエリア ID を付けます。多角形の頂点の `y` は無視されます。多角形を xz 平面に投影して、`minY` から `maxY` までの高さに伸ばした柱として扱います。頂点は凸になる並びで渡します。RecastDemo の「凸ボリューム」ツールはこれで、水たまりや危険地帯の範囲を指定します。

### rcOffsetPoly

```cpp
int rcOffsetPoly(const float* verts, int numVerts, float offset, float* outVerts, int maxOutVerts);
```

凸多角形を頂点の法線方向に `offset` ぶん広げます。鋭い角は頂点を足して面取りします。`rcMarkConvexPolyArea` に渡す多角形を大きく（あるいは小さく）したいときに使います。出力の `outVerts` は最大で入力の頂点数の 2 倍まで入ります。戻り値は広げた多角形の頂点数で、`outVerts` が足りなければ 0 です。

### rcMarkCylinderArea

```cpp
void rcMarkCylinderArea(rcContext* context, const float* position, float radius, float height,
                        unsigned char areaId, rcCompactHeightfield& compactHeightfield);
```

Y 軸に平行な円柱の中のスパンにエリア ID を付けます。`position` は円柱の底面の中心で `radius` と `height` は正の数です。たとえば、「ここにたいまつがあるので周囲 2 m は通行コストを上げる」という使い方に向きます。

### rcMedianFilterWalkableArea

```cpp
bool rcMedianFilterWalkableArea(rcContext* context, rcCompactHeightfield& compactHeightfield);
```

エリア ID にメディアン フィルターをかけて、ノイズを取り除きます。上の 3 つの関数でエリアを付けたあとに使うと ID の境目のギザギザが滑らかになります。

### 印付けの例

```cpp
// 例: 水たまり (area 1) と、その中の深い所 (area 2)
// エリア ID の意味は、ゲーム側で決める。Detour の経路コストが、この ID ごとに決まる
const unsigned char kAreaWater = 1;
const unsigned char kAreaDeepWater = 2;

// 広い範囲を先に。AABB: x, y, z の最小と最大
const float water_min[3] = {10.0f, -1.0f, 20.0f};
const float water_max[3] = {30.0f, 2.0f, 40.0f};
rcMarkBoxArea(ctx, water_min, water_max, kAreaWater, *chf);

// 次に、狭い範囲（円柱）を上書きする
const float pond_center[3] = {20.0f, 0.0f, 30.0f};  // 底面の中心
rcMarkCylinderArea(ctx, pond_center, 3.0f, 2.0f, kAreaDeepWater, *chf);

// 境目のノイズをならす（任意）
rcMedianFilterWalkableArea(ctx, *chf);
```

## ゲームでの使いどころ

ほとんどの 3D ゲームでは地形と建物のメッシュを 1 つの高さフィールドに書き込みます。水・道路・草地のようにコストの違う場所があるなら三角形の段階でメッシュごとに ID を付けるか、コンパクト化のあとでボリュームで印を付けます。マップの外周の 1 ボクセルは崖として落ちるので、ナビメッシュの範囲は遊べる範囲より少し広めに取ります。

## よくあるミス

??? failure "`triAreaIDs` を 0 で初期化しない"
    `rcMarkWalkableTriangles` は歩ける三角形にだけ 63 を書きます。確保したままのごみが残っていると、歩けない三角形の ID が 0 以外になり壁や天井が歩ける扱いになります。`memset` で 0 にしてから呼びます。

??? failure "`rcFilterLedgeSpans` を `rcFilterLowHangingWalkableObstacles` より先に呼ぶ"
    縁石や階段の 1 段が、崖として歩けなくなったあと低い障害物のフィルターが歩ける扱いに戻して、崖の判定を台無しにします。公式の警告のとおり `rcFilterLedgeSpans` は後です。

??? failure "マップの端でナビメッシュが欠ける"
    高さフィールドの外周は `rcFilterLedgeSpans` が崖として扱うので、歩けなくなります。ナビメッシュを作る範囲を実際に歩く範囲より少し広げます。

??? failure "エリアの印を縮小の前に付ける"
    歩けない場所への印付けは無視されますが、逆に縮小の前に印を付けると縮小で消えた範囲の ID が混乱することがあります。RecastDemo と同じく、縮小のあとに付けます。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 高さフィールドは、柱ごとのスパン（`smin`・`smax`）の列。ボクセルの個数で持つ
    - [x] `triAreaIDs` は 0 で初期化し、`rcMarkWalkableTriangles` で歩ける三角形に 63 を付ける
    - [x] フィルターは 3 つ。崖の縁のフィルターは低い障害物のフィルターの後
    - [x] コンパクト化でつながりを作り `rcErodeWalkableArea` で半径を焼き込む
    - [x] エリア ID は 0〜63。印付けは縮小のあとで広い範囲から先に

## 関連ページ

- [Recast：ナビメッシュを作る](build.md)
- [rcConfig の全パラメータ](config.md)
- [領域・輪郭・ポリゴン](polygonize.md)
- [Recast のデータ構造](data-structures.md)
- [Detour：経路を探す](query.md)
