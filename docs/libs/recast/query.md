---
title: Detour：経路を探す
tags:
  - 外部ライブラリ
  - AI
---

# Detour：経路を探す

ナビメッシュを読み込んだらいよいよ問い合わせです。「ここからあそこまでの経路は」「このクリックした点にいちばん近い歩ける場所は」「この先に壁はあるか」。こうした問いに答えるのが `dtNavMeshQuery` です。

問い合わせはほとんどがポリゴンの参照（`dtPolyRef`）を入口にします。ゲームの座標をそのまま渡すのではなく、先に `findNearestPoly` でポリゴンに直します。このページでは問い合わせの全関数を使う順に説明します。

!!! tip "ポイント"
    先にクエリー オブジェクトを `init` して、フィルターを用意します。ゲームの座標は `findNearestPoly` でポリゴンの参照に直してから渡します。経路探索は `findPath` でポリゴンの列を求め `findStraightPath` で点の列にします。短い距離の移動と衝突は `moveAlongSurface` と `raycast` を使います。結果のバッファが足りなくても、関数は成功で返すことがあるので、`DT_BUFFER_TOO_SMALL` と `DT_PARTIAL_RESULT` を確かめます。

!!! info "このページを読む前に"
    - [Detour：ナビメッシュと経路探索](navmesh.md)（`dtNavMesh`・ポリゴンの参照・エリアとフラグ・ステータス）

## クエリー オブジェクト

### 作る・初期化する

```cpp
dtNavMeshQuery* dtAllocNavMeshQuery();
dtStatus init(const dtNavMesh* nav, const int maxNodes);
void dtFreeNavMeshQuery(dtNavMeshQuery* query);
```

`dtAllocNavMeshQuery` で確保し `init` でナビメッシュに結び付けます。`maxNodes` は探索で使うノードの最大数で、範囲は 0 より大きく 65535 以下です。経路探索は探索の状態（調べたノードの記録）を内部に持ちます。この記録に使えるノードが `maxNodes` 個です。足りなくなると探索は `DT_OUT_OF_NODES` で打ち切られそこまでの最善の結果が返ります。RecastDemo は 2048 を使っています。

`init` はほかの関数より先に必ず呼びます。何度でも呼べます。1 つのクエリー オブジェクトは探索の状態を専有するので、複数のスレッドで同時に使えません。スレッドごとに作ります。確保は `dtAlloc` を通ります。

```cpp
dtNavMeshQuery* query = dtAllocNavMeshQuery();
if (dtStatusFailed(query->init(nav, 2048))) { /* maxNodes が範囲外など */ }
// ... 使う ...
dtFreeNavMeshQuery(query);
```

### フィルター（dtQueryFilter） {#filter}

ほとんどの問い合わせは `const dtQueryFilter*` を受け取ります。フィルターはどのポリゴンを通ってよいか（`passFilter`）と通るのにかかるコスト（`getCost`）を決めます。

```cpp
dtQueryFilter filter;                          // 既定: 全部通れる・コストは全エリア 1.0
filter.setIncludeFlags(FLAG_WALK | FLAG_DOOR); // このビットのどれかを持つポリゴンだけ通る
filter.setExcludeFlags(FLAG_DISABLED);         // このビットを持つポリゴンは通らない
filter.setAreaCost(AREA_WATER, 5.0f);          // 水エリアは、距離の 5 倍のコスト
filter.setAreaCost(AREA_ROAD, 0.5f);           // 道は半分のコスト（好んで通る）
```

既定の `passFilter` は `(poly->flags & includeFlags) != 0 && (poly->flags & excludeFlags) == 0` です（ソースを読んで確認）。コンストラクターは `includeFlags` を 0xffff、`excludeFlags` を 0、全エリアのコストを 1.0 にします。つまり、フラグが 0 のポリゴンは既定のフィルターでも通れません。

既定の `getCost` は線分の長さにそのポリゴンのエリア コストを掛けた値です（`dtVdist(pa, pb) * areaCost[curPoly->getArea()]`）。コストが 1 より大きいエリアは避けられ 1 より小さいエリアは好まれます。コストを 0 以下にすると探索が壊れるので、正の値にします。

細かい制御がほしければ `dtQueryFilter` を継承して、`passFilter` と `getCost` を自分で書けます。ただし、ビルドで `DT_VIRTUAL_QUERYFILTER` を定義して仮想関数を有効にする必要があります（[導入と組み込み](integration.md)）。有効にしない既定の状態はインライン展開されて速いので、継承しないなら定義しないでください。

エージェントの種類（人間・水棲・飛べない敵）ごとに別のフィルターを用意するのが定石です。フィルターは軽い構造体なので、毎回作ってかまいません。

## ゲームの座標をポリゴンに直す

### findNearestPoly

```cpp
dtStatus findNearestPoly(const float* center, const float* halfExtents,
                         const dtQueryFilter* filter,
                         dtPolyRef* nearestRef, float* nearestPt) const;
// isOverPoly も返す版
dtStatus findNearestPoly(const float* center, const float* halfExtents,
                         const dtQueryFilter* filter,
                         dtPolyRef* nearestRef, float* nearestPt, bool* isOverPoly) const;
```

`center` を中心に `halfExtents`（x・y・z の半分の長さ）の箱の中で、いちばん近いポリゴンを探します。`nearestRef` に参照、`nearestPt` にポリゴン上の最も近い点が入ります。ゲームの座標をナビメッシュに「吸着」させる最も基本の関数です。

公式の注意があります。探索の箱がどのポリゴンとも交わらないとき関数は `DT_SUCCESS` を返し、`nearestRef` は 0 になります。成功が返っても `nearestRef` が 0 でないか必ず確かめてください。0 のまま `nearestPt` を使うと未初期化の値を読みます。

`halfExtents` の決め方が肝心です。小さすぎると足場の少し上にある点が見つかりません。大きすぎると遠くの別の階のポリゴンを拾います。RecastDemo は `{2, 4, 2}` 程度の箱を使っています。高さ方向はキャラクターの足元の誤差と段差を考えて決めます。

`isOverPoly` の版は `center` がそのポリゴンの真上か真下にあるか（xz がポリゴンの内側か）を返します。「ナビメッシュの外にいるのか境界の近くなのか」を区別できます。

### queryPolygons

```cpp
dtStatus queryPolygons(const float* center, const float* halfExtents,
                       const dtQueryFilter* filter,
                       dtPolyRef* polys, int* polyCount, const int maxPolys) const;
dtStatus queryPolygons(const float* center, const float* halfExtents,
                       const dtQueryFilter* filter, dtPolyQuery* query) const;
```

箱と重なる全部のポリゴンを返します。1 つ目の版は配列に入れます。ポリゴンが 0 個なら `DT_SUCCESS` で `polyCount` が 0 です。配列が足りなければ入るだけを返しますが、どのポリゴンが入るかは未定義です。

2 つ目の版は `dtPolyQuery` を継承した自分のクラスで、結果を受け取ります。`process(tile, polys, refs, count)` が重なるポリゴンのまとまりごとに何度も呼ばれます。結果を溜める配列の大きさを気にしなくてよく、条件に合うものだけをその場で選べます。重なりの判定はポリゴンの境界ボックスなので、「箱の中に実際に入っている」とは限りません。

### closestPointOnPoly

```cpp
dtStatus closestPointOnPoly(dtPolyRef ref, const float* pos, float* closest, bool* posOverPoly) const;
```

ポリゴン上で `pos` にいちばん近い点を返します。詳細メッシュを使って高さを求めるので、最も正確です。`pos` はポリゴンの範囲の外でもかまいません。`posOverPoly` は `pos` がポリゴンの真上か真下にあるかを返します（不要なら `nullptr`）。より速くて機能が限られた版が、次の関数です。

### closestPointOnPolyBoundary

```cpp
dtStatus closestPointOnPolyBoundary(dtPolyRef ref, const float* pos, float* closest) const;
```

ポリゴンの**縁**で `pos` にいちばん近い点を返します。`closestPointOnPoly` よりずっと速いです。`pos` がポリゴンの xz の範囲の中なら `closest` は `pos` と等しくなります。ただし、高さには詳細メッシュを使わずポリゴンの境界の高さになります。

### getPolyHeight

```cpp
dtStatus getPolyHeight(dtPolyRef ref, const float* pos, float* height) const;
```

ポリゴン上の `pos` の xz の位置の高さを返します。`pos` がポリゴンの xz の範囲の外なら `DT_FAILURE | DT_INVALID_PARAM` を返します。キャラクターを地面の高さに置き直すときによく使います。

```cpp
// 例: クリックした点を、ナビメッシュ上の点とポリゴンに直す
const float kHalf[3] = {2.0f, 4.0f, 2.0f};
dtPolyRef ref = 0;
float nearest[3];
query->findNearestPoly(click_pos, kHalf, &filter, &ref, nearest);
if (ref == 0) { /* ナビメッシュの近くではない。クリックを無視する */ }
```

## 経路を探す

### findPath

```cpp
dtStatus findPath(dtPolyRef startRef, dtPolyRef endRef,
                  const float* startPos, const float* endPos,
                  const dtQueryFilter* filter,
                  dtPolyRef* path, int* pathCount, const int maxPath) const;
```

開始のポリゴンから終了のポリゴンまで、ポリゴンの列（廊下）を求めます。`startPos` と `endPos` はそれぞれのポリゴンの中の位置で、コストの計算に使われます（y の値も影響します）。結果は `path` に開始から終了の順に入ります。`maxPath` は 1 以上で `path` に入る数の上限です。

アルゴリズムは A* です。ソースを読むと評価は現在までのコスト（フィルターの `getCost`）と終点までの直線距離に 0.999 を掛けた予測の和です。予測を少し小さくしているので、最短に近い経路が得られます。

3 つの注意があります。1 つ目は終点に到達できないとき経路の最後のポリゴンが、終点にいちばん近いポリゴンになることです。つまり、失敗は返りません。成功でも経路が終点のポリゴンに届いているか `path[pathCount - 1] == endRef` で確かめます。部分的な結果のときステータスに `DT_PARTIAL_RESULT` が立ちます。2 つ目は `path` が小さいと開始から終了の方向へ入るだけが入ることです。3 つ目はノードが足りなくなると、`DT_OUT_OF_NODES` を伴う部分的な結果になることです。

### findStraightPath

```cpp
dtStatus findStraightPath(const float* startPos, const float* endPos,
                          const dtPolyRef* path, const int pathSize,
                          float* straightPath, unsigned char* straightPathFlags,
                          dtPolyRef* straightPathRefs, int* straightPathCount,
                          const int maxStraightPath, const int options = 0) const;
```

ポリゴンの列を実際に歩く点の列に直します。ストリング プル（糸を引く）と呼ばれる処理で、廊下の中をできるだけ直線で結びます。出力は `straightPath`（点の座標の配列）と任意の `straightPathFlags`（点ごとのフラグ）と `straightPathRefs`（その点で入るポリゴンの参照）です。

`startPos` は最初のポリゴンに `endPos` は最後のポリゴンにそれぞれ丸められます（ヘッダーの説明）。そのため、それぞれ最初と最後のポリゴンの中かすぐ近くにある必要があります。`straightPathRefs` の終点に対応する値は常に 0 です。これはオフメッシュ接続の端点と対応するポリゴンを結び付けるのに役立ちます。

フラグは `dtStraightPathFlags` のビットです。`DT_STRAIGHTPATH_START` は経路の始点、`DT_STRAIGHTPATH_END` は終点、`DT_STRAIGHTPATH_OFFMESH_CONNECTION` はオフメッシュ接続の始点です。接続の点に着いたら自前の移動（ジャンプなど）を始めます。

`options` は点を足す条件です。`DT_STRAIGHTPATH_AREA_CROSSINGS` はエリアが変わるポリゴンの辺で、点を足します。たとえば、水に入る場所で泳ぐ動作に切り替えたいときに使います。`DT_STRAIGHTPATH_ALL_CROSSINGS` はポリゴンの辺をまたぐたびに点を足します。

結果の配列が足りないときは始点から終点に向かって入るだけが入りステータスに `DT_BUFFER_TOO_SMALL` が立ちます。

```cpp
// 経路を探して、点の列にする。ここで kMaxPolys は、経路の廊下の最大のポリゴン数
constexpr int kMaxPolys = 256;
dtPolyRef polys[kMaxPolys];
int num_polys = 0;
query->findPath(start_ref, end_ref, start_pos, end_pos, &filter, polys, &num_polys,
                kMaxPolys);

if (num_polys > 0) {
  float end_on_mesh[3];
  // 終点が最後のポリゴンに届いていないときのため、ポリゴンの中の最寄りの点にそろえる
  query->closestPointOnPoly(polys[num_polys - 1], end_pos, end_on_mesh, nullptr);

  float points[kMaxPolys * 3];
  unsigned char flags[kMaxPolys];
  dtPolyRef refs[kMaxPolys];
  int num_points = 0;
  query->findStraightPath(start_pos, end_on_mesh, polys, num_polys, points, flags,
                          refs, &num_points, kMaxPolys);
  // points[0..num_points) が、歩く点の列
}
```

### 分割した経路探索（スライス） {#sliced}

長い経路の探索を 1 フレームで終えると、処理が重くゲームがもたつきます。そこで、探索を複数のフレームに分けて進められます。

```cpp
dtStatus initSlicedFindPath(dtPolyRef startRef, dtPolyRef endRef,
                            const float* startPos, const float* endPos,
                            const dtQueryFilter* filter, const unsigned int options = 0);
dtStatus updateSlicedFindPath(const int maxIter, int* doneIters);
dtStatus finalizeSlicedFindPath(dtPolyRef* path, int* pathCount, const int maxPath);
dtStatus finalizeSlicedFindPathPartial(const dtPolyRef* existing, const int existingSize,
                                       dtPolyRef* path, int* pathCount, const int maxPath);
```

使い方は 3 段階です（公式の説明）。まず `initSlicedFindPath` で始め次に `updateSlicedFindPath` を終わるまで毎フレーム呼び最後に `finalizeSlicedFindPath` で結果を受け取ります。`updateSlicedFindPath` の `maxIter` は 1 回に行う反復の最大数です。戻り値が `DT_IN_PROGRESS` の間はまだ終わっていません。`doneIters` に実際の反復数が入ります。

`options` に `DT_FINDPATH_ANY_ANGLE` を指定すると探索中にレイキャストで、近道を試します（コストは考慮されます）。ポリゴンの辺の中点を結ぶ折れ線が、不自然なときより直線的な経路が得られます。レイキャストの距離はエージェントの半径の 50 倍（`DT_RAY_CAST_LIMIT_PROPORTIONS`）で打ち切られます。

`finalizeSlicedFindPathPartial` は探索が途中でもすでに持っている経路（`existing`）の中で、探索中にたどり着けたいちばん遠いポリゴンまでの経路を返します。ユーザーが目的地を変えたときなどに使います。

**警告があります。** `finalizeSlicedFindPath` か `finalizeSlicedFindPathPartial` を呼ぶ前にスライス以外の関数を呼ぶとデータが壊れることがあります（ヘッダーの警告）。スライス中は同じクエリー オブジェクトで、ほかの問い合わせを混ぜないでください。さらに、`filter` のポインターは探索の間、保存されて使われるのでその間はフィルターを破棄しないでください。

## 近くを動く・調べる

### moveAlongSurface

```cpp
dtStatus moveAlongSurface(dtPolyRef startRef, const float* startPos, const float* endPos,
                          const dtQueryFilter* filter,
                          float* resultPos, dtPolyRef* visited, int* visitedCount,
                          const int maxVisitedSize) const;
```

ナビメッシュの表面に沿って `startPos` から `endPos` へ動かします。壁にぶつかったら壁に沿って滑ります。キャラクターを壁に引っかからせずナビメッシュの上に留めたまま動かしたいときに使います。小さな移動量と少ないポリゴンの数に最適化されていて、長い距離に使うと経路が不完全になります。

`resultPos` は終点に着けば `endPos` と同じです。着けなければたどり着ける最も近い位置です。ナビメッシュの表面に**投影されません**（高さは補正されない）。高さが要るなら `getPolyHeight` を使います。終点は `raycast` と同じく 2D の点として扱われます。`visited` は通ったポリゴンの参照で、配列が足りなければ始点から終点の方向へ入るだけです。

### raycast

```cpp
dtStatus raycast(dtPolyRef startRef, const float* startPos, const float* endPos,
                 const dtQueryFilter* filter, float* t, float* hitNormal,
                 dtPolyRef* path, int* pathCount, const int maxPath) const;
dtStatus raycast(dtPolyRef startRef, const float* startPos, const float* endPos,
                 const dtQueryFilter* filter, const unsigned int options,
                 dtRaycastHit* hit, dtPolyRef prevRef = 0) const;
```

ナビメッシュの上で始点から終点へ光線を飛ばして、壁（ナビメッシュの縁）に当たるかを調べます。「ここからあそこが見通せるか」「この先に崖はあるか」といった、短い距離の判定に向きます。物理エンジンのレイキャストとは別物で、ナビメッシュの縁しか見えません。

結果の `t` は衝突のパラメーターです。公式の説明は次の 3 通りです。`t` が `FLT_MAX`（非常に大きな値）なら光線は終点まで届いたので、`path` は終点までの有効な廊下で、`hitNormal` は未定義です。`t` が 0 なら始点がすでに壁の上にあり `hitNormal` は未定義です。`0 < t < 1` なら壁に当たりました。

```cpp
// 0 < t < 1 のときの、当たった場所
// 当たるまでの距離 = 終点までの距離 * t
// 当たった点        = startPos + (endPos - startPos) * t
float hit_point[3];
dtVlerp(hit_point, start_pos, end_pos, t);   // 上の式と同じ
```

2 つ目の版は `dtRaycastHit` に結果を詰めます。`t` と `hitNormal` のほかに `hitEdgeIndex`（最後のポリゴンで、当たった辺の番号）、`path`・`pathCount`・`maxPath`（通ったポリゴンの列）、`pathCost`（当たるまでの経路のコスト）があります。`options` に `DT_RAYCAST_USE_COSTS` を指定すると光線に沿った移動コストを計算して、`pathCost` に入れます。`prevRef` は始点がオフメッシュ接続の直後のときその手前のポリゴンを渡します。

**使い方の制限があります。** レイキャストは終点の y の値を無視する、2D の判定です。公式の例で 1 階の上に 2 階のバルコニーが張り出している場面を考えます。ナビメッシュは 1 階の上にもバルコニーにもあります。始点が 1 階で終点がバルコニーの上のとき光線は 1 階のナビメッシュを、終点の xz の位置まで進みます。そこに届けば `FLT_MAX`（壁に当たらなかった）を返します。つまり、「届いた」と答えますがそれは 1 階での話で、バルコニーの上ではありません。この問い合わせが短い距離の判定向きとされる理由の 1 つです。

### findDistanceToWall

```cpp
dtStatus findDistanceToWall(dtPolyRef startRef, const float* centerPos, const float maxRadius,
                            const dtQueryFilter* filter,
                            float* hitDist, float* hitPos, float* hitNormal) const;
```

`centerPos` から最も近い壁までの距離とその壁の点と法線を返します。壁際を避けたい配置や安全な場所の判定に使えます。壁が半径内になければ `hitDist` は `maxRadius` と同じで、`hitPos` と `hitNormal` は未定義です。`hitDist` が非常に小さいとき法線は予測できなくなります。`hitPos` は詳細メッシュの高さで補正されません。

### getPolyWallSegments

```cpp
dtStatus getPolyWallSegments(dtPolyRef ref, const dtQueryFilter* filter,
                             float* segmentVerts, dtPolyRef* segmentRefs,
                             int* segmentCount, const int maxSegments) const;
```

ポリゴンの辺のうち壁になっている線分を返します。`segmentVerts` は `(ax, ay, az, bx, by, bz)` の並びです。`segmentRefs` を渡すと壁だけでなく隣のポリゴンとの境目も含めた全部の線分が、隣の参照つきで返ります。フィルターによって隣のポリゴンが通れなくなったときは、本来は境目の辺も壁として返ります。バッファはナビメッシュのポリゴンあたりの最大の辺の数（普通は 6）に合わせます。

### findLocalNeighbourhood

```cpp
dtStatus findLocalNeighbourhood(dtPolyRef startRef, const float* centerPos, const float radius,
                                const dtQueryFilter* filter,
                                dtPolyRef* resultRef, dtPolyRef* resultParent,
                                int* resultCount, const int maxResult) const;
```

`centerPos` の周りの小さな円の中にあるポリゴンを返します。始点のポリゴンからナビメッシュのつながりをたどって探します。小さな半径と少ない結果の数に最適化されています。交差の判定は 2D（xz 平面）で、中心の y の値は判定に影響しません。

## 範囲の探索（ダイクストラ法）

### findPolysAroundCircle と findPolysAroundShape

```cpp
dtStatus findPolysAroundCircle(dtPolyRef startRef, const float* centerPos, const float radius,
                               const dtQueryFilter* filter,
                               dtPolyRef* resultRef, dtPolyRef* resultParent, float* resultCost,
                               int* resultCount, const int maxResult) const;
dtStatus findPolysAroundShape(dtPolyRef startRef, const float* verts, const int nverts,
                              const dtQueryFilter* filter,
                              dtPolyRef* resultRef, dtPolyRef* resultParent, float* resultCost,
                              int* resultCount, const int maxResult) const;
```

円（または凸多角形）に触れるポリゴンを始点から、ナビメッシュのつながりをたどって探します。結果はコストの小さい順です。`resultParent` は各結果の親（たどってきた手前のポリゴン）で、親がなければ 0 です。`resultCost` は中心（多角形なら重心）から、そのポリゴンまでのコストです。結果の配列は少なくとも 1 つを渡します。

公式の説明で重要なのは次の点です。候補はグラフを探索して見つけるので、円と交わるポリゴンでもグラフ上でつながっていなければ、結果に入りません。たとえば、ポリゴン A が始点で B が A と辺を共有し、C が B と共有しているとき円が C に重なっても、B が結果に入っていなければ、C は入りません。多角形版の頂点は反時計回りで渡します。交差の判定は 2D の投影で行い中心の y は、コストの計算にだけ影響します。

「爆発の範囲で巻き込まれる敵」「音が届く範囲」を壁を考慮して求めるときに使えます。

### getPathFromDijkstraSearch

```cpp
dtStatus getPathFromDijkstraSearch(dtPolyRef endRef, dtPolyRef* path, int* pathCount, int maxPath) const;
```

直前の探索（A* かダイクストラ）で調べたノードから、`endRef` までの経路を取り出します。`findPolysAroundCircle` の結果のポリゴンまでの経路が、あとからほしいときに使います。`isInClosedList(ref)` でそのポリゴンが直前の探索で、完全に評価されたか（閉リストに入っているか）を確かめられます。

## ランダムな点

```cpp
dtStatus findRandomPoint(const dtQueryFilter* filter, float (*frand)(),
                         dtPolyRef* randomRef, float* randomPt) const;
dtStatus findRandomPointAroundCircle(dtPolyRef startRef, const float* centerPos, const float maxRadius,
                                     const dtQueryFilter* filter, float (*frand)(),
                                     dtPolyRef* randomRef, float* randomPt) const;
```

ナビメッシュ全体（または円の中）から、ランダムな歩ける点を返します。`frand` は 0 以上 1 以下の乱数を返す関数ポインターで、自分の乱数生成器を渡します。パトロールの目的地や敵の出現位置に使います。

```cpp
// 例: 乱数は、ゲームの乱数生成器を包む
float Frand() { return static_cast<float>(std::rand()) / static_cast<float>(RAND_MAX); }

dtPolyRef ref = 0;
float pt[3];
if (dtStatusSucceed(query->findRandomPoint(&filter, Frand, &ref, pt))) {
  // pt は、ナビメッシュ上のランダムな点で、ref が、その点のポリゴン
}
```

## 経路を追従する

`findStraightPath` の点の列はそのままたどるより少しずつ進めて、曲がり角を判断するほうが安定します。RecastDemo の「経路追従」（`Tool_NavMeshTester.cpp`）は、次の流れです。

1. `findPath` でポリゴンの列を求め位置の最寄りの点をナビメッシュ上に取る
2. 位置から `findStraightPath` で先の数点（3 点）を求め操舵の目標を選ぶ（オフメッシュ接続の点か、位置から一定の距離（`SLOP` = 0.01）より遠い点）
3. 目標へ一定の歩幅（`STEP_SIZE` = 0.5）だけ進む
4. `moveAlongSurface` でナビメッシュに沿って動かし、通ったポリゴンを `dtMergeCorridorStartMoved` で廊下に反映する
5. 高さを `getPolyHeight` で補正する
6. 終点かオフメッシュ接続の手前ならそれぞれの処理をする

```cpp
// 1 歩進める。corridor は先頭が現在のポリゴンの廊下、pos は現在位置
// 公式のサンプルを簡略化した。コンパイルしていない。
void StepAlongPath(dtNavMeshQuery* query, const dtQueryFilter* filter,
                   dtPolyRef* corridor, int* corridor_size, int max_corridor,
                   float* pos, const float* target) {
  // 先の数点だけを求める
  float steer_pts[3 * 3];
  unsigned char steer_flags[3];
  dtPolyRef steer_refs[3];
  int num_steer = 0;
  query->findStraightPath(pos, target, corridor, *corridor_size, steer_pts,
                          steer_flags, steer_refs, &num_steer, 3);
  if (num_steer == 0) return;

  // 向かう点。ここでは最初の点にする（公式は、近すぎる点を飛ばす）
  const float* steer = &steer_pts[0];
  float delta[3];
  dtVsub(delta, steer, pos);
  float len = std::sqrt(dtVdot(delta, delta));
  const float kStep = 0.5f;                       // 1 回の歩幅 [wu]
  const float k = (len < kStep) ? 1.0f : kStep / len;  // 近ければ、その点まで
  float move_to[3];
  dtVmad(move_to, pos, delta, k);                 // pos + delta * k

  // ナビメッシュに沿って動かす
  float result[3];
  dtPolyRef visited[16];
  int num_visited = 0;
  query->moveAlongSurface(corridor[0], pos, move_to, filter, result, visited,
                          &num_visited, 16);
  // 通ったポリゴンを、廊下の先頭に反映する（廊下が、現在位置から始まるように）
  *corridor_size = dtMergeCorridorStartMoved(corridor, *corridor_size, max_corridor,
                                             visited, num_visited);
  // 高さを地面に合わせる
  float h = 0;
  query->getPolyHeight(corridor[0], result, &h);
  result[1] = h;
  dtVcopy(pos, result);
}
```

`dtMergeCorridorStartMoved` は廊下の先頭が動いたあとの位置のポリゴンになるように通ったポリゴンを廊下に取り込みます（`DetourPathCorridor.h`）。このあと[DetourCrowd](crowd.md) の `dtPathCorridor` が、これと同じ処理をまとめた形で提供します。自分で経路追従を書くより `dtPathCorridor` を使うほうが、確実です。

## 補助の関数

`isValidPolyRef(ref, filter)` は参照が有効でさらにフィルターを通るかを返します（`dtNavMesh` の `isValidPolyRef` は、フィルターを見ません）。`getAttachedNavMesh` は結び付いたナビメッシュを返します。`DetourCommon.h` には `dtVadd`・`dtVsub`・`dtVmad`・`dtVlerp`・`dtVdist`・`dtVdist2D`・`dtVnormalize` などのベクトルの補助、`dtClosestPtPointTriangle`・`dtPointInPolygon`・`dtIntersectSegmentPoly2D`・`dtOverlapPolyPoly2D`・`dtCalcPolyCenter` などの幾何の補助があります。Recast の `rcV...` と同じ形で、`float[3]` を引数に取ります。

## ゲームでの使いどころ

敵の追跡では定期的に（毎フレームではなく、0.5 秒ごとなど）、標的の位置を `findNearestPoly` でポリゴンに直して、`findPath` を呼び `findStraightPath` で点を取ります。目的地に着いたかは `path` の最後のポリゴンが、標的のポリゴンかで判定します。長い経路はスライスの探索で複数のフレームに分けます。エージェントの種類（フィルター）ごとの探索は、`dtNavMeshQuery` をスレッドごとに分けて並列に実行できます。

## よくあるミス

??? failure "`findNearestPoly` の結果が 0 のまま経路探索に渡す"
    箱の中にポリゴンがないと成功が返っても、`nearestRef` は 0 です。そのまま `findPath` に渡すと失敗します。0 の判定を必ず入れます。

??? failure "終点に届かない経路を届いたものとして扱う"
    `findPath` は到達できないとき終点に最も近いポリゴンまでの経路を成功として返します。`DT_PARTIAL_RESULT` か最後のポリゴンが `endRef` と同じかを確かめます。

??? failure "結果の配列が小さく、経路が途中で切れる"
    `DT_BUFFER_TOO_SMALL` は成功と同時に立ちます。経路の長さに合わせて `maxPath` を大きくします。

??? failure "スライス中にほかの問い合わせを混ぜる"
    `finalizeSlicedFindPath` の前にほかの問い合わせを呼ぶとデータが壊れることがあります。スライスの専用に別のクエリー オブジェクトを使います。

??? failure "`raycast` を遠い距離や階をまたぐ判定に使う"
    2D の判定なので重なった別の階を見分けられません。短い距離の判定に限ります。

??? failure "同じクエリー オブジェクトを複数のスレッドで共有する"
    探索の状態を内部に持つので、同時に使うとデータが壊れます。スレッドごとに作ります。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 座標は `findNearestPoly` でポリゴンに直す。`nearestRef` が 0 でないか確かめる
    - [x] 経路は `findPath` でポリゴンの列、`findStraightPath` で点の列にする
    - [x] フィルターはフラグ（通れるか）とエリア コスト（通りたさ）を決める
    - [x] 短い移動は `moveAlongSurface`、見通しは `raycast`（2D で短い距離のみ）
    - [x] `DT_BUFFER_TOO_SMALL` と `DT_PARTIAL_RESULT` は成功と一緒に立つ

## 関連ページ

- [Recast & Detour](index.md)
- [Detour：ナビメッシュと経路探索](navmesh.md)
- [群衆と回避](crowd.md)
- [A*（アルゴリズム）](../../optimize/algorithms.md)
