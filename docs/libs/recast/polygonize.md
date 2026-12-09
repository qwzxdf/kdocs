---
title: 領域・輪郭・ポリゴン
tags:
  - 外部ライブラリ
  - AI
---

# 領域・輪郭・ポリゴン

ボクセルの床ができてもまだナビメッシュではありません。ボクセルは何万個もの小さな立方体の集まりで、経路探索のノードにするには細かすぎます。そこで Recast は歩ける面を「領域」にまとめ領域の外周を「輪郭」の線にし、輪郭を「凸ポリゴン」に分けます。最後に、ポリゴンの中の高さの起伏を表す「詳細メッシュ」を足します。

このページでは領域分割から詳細メッシュまでの 4 段階を関数ごとに説明します。特に、3 通りある領域分割の選び方はナビメッシュの質と生成の速さを左右します。

!!! tip "ポイント"
    領域分割はウォーターシェッド（質が高い・遅い）、モノトーン（速い・細長いポリゴンができる）、レイヤー（その中間でタイル向き）の 3 通りです。ウォーターシェッドだけが事前に `rcBuildDistanceField` を必要とします。輪郭は `maxSimplificationError` で簡略化されポリゴンは `maxVertsPerPoly` 以下の頂点数の凸ポリゴンになります。詳細メッシュは高さの起伏を表す三角形で、省略もできます。

!!! info "このページを読む前に"
    - [Recast：ナビメッシュを作る](build.md)（工程の全体）
    - [ボクセル化とフィルター](voxelize.md)（コンパクト高さフィールドとエリア）
    - [rcConfig の全パラメータ](config.md)（`minRegionArea`・`maxEdgeLen` など）

## 領域分割 {#regions}

**領域**（region）はコンパクト高さフィールドの中のつながった歩けるスパンの集まりです。公式のヘッダーによると 0 でない領域は、つながっていて重ならない歩けるスパンからなり 1 つの輪郭になります。輪郭は単純な（自己交差のない）多角形になります。領域の番号はスパンの `reg` に書き込まれます。0 は「領域なし」で `maxRegions` には最大の番号が入ります。

分け方によってポリゴンの形と数が変わります。公式のサンプル（`Sample_SoloMesh.cpp`）のコメントに書かれた比較をまとめます。

| 手法 | 速さ | 質 | 弱点 | 向く場面 |
| --- | --- | --- | --- | --- |
| ウォーターシェッド | 遅い | 最もきれい | 穴や重なりが出る場合がある | 事前に作る・広い空間 |
| モノトーン | 最速 | 細長いポリゴンが出る | 経路が遠回りになる | 速さ優先 |
| レイヤー | かなり速い | モノトーンより良い | 広い空間に小さな障害物があると遅く、少し醜い | 小〜中のタイル |

### rcBuildDistanceField {#distancefield}

```cpp
bool rcBuildDistanceField(rcContext* ctx, rcCompactHeightfield& chf);
```

各スパンについて最も近い境界（壁や段差の縁）までの距離を計算します。結果は `chf.dist` に入り最大値は `chf.maxDistance` に入ります。公式のドキュメントによるとこれは完全なコンパクト高さフィールドを作る過程の最後から 2 番目の工程で、`rcBuildRegions` と `rcBuildRegionsMonotone` の前に必須です。距離のあとにぼかし（blur）の処理も入ります（ソースのタイマー名 `RC_TIMER_BUILD_DISTANCEFIELD_DIST` と `…_BLUR` から分かります）。

距離フィールドは地形の標高にたとえられます。壁から離れた広い場所ほど「谷が深い」ので、次のウォーターシェッドは谷底から水を満たすように領域を育てます。

### rcBuildRegions（ウォーターシェッド） {#watershed}

```cpp
bool rcBuildRegions(rcContext* ctx, rcCompactHeightfield& chf,
                    int borderSize, int minRegionArea, int mergeRegionArea);
```

距離フィールドを使ってウォーターシェッド分割をします。壁から最も遠い所（谷底）に領域の種を置き水位を下げるように（距離の大きい順に）広げて（ソースのタイマー名の `EXPAND`・`FLOOD`）、領域を育てます。そのあと小さな領域を取り除くフィルター（`FILTER`）をかけます。

`minRegionArea` 未満のスパン数の領域は領域 0（なし）にされて、歩けない扱いになります（外周につながる領域を除く）。`mergeRegionArea` は必要以上に小さい領域を隣と統合する基準です。公式はウォーターシェッドの分割が、特に斜めの廊下で必要以上に小さな領域を作りがちだと説明しています。`borderSize` は外周の余白で 1 枚のメッシュなら 0、タイルなら `rcConfig` の `borderSize` を渡します。

公式のサンプルのコメントにはこの方法の長所と短所が書かれています。古典的な Recast の分割で、最もきれいな三角形分割ができます。ただし、たいてい最も遅い方法です。そして、いくつかの特殊な場合に領域に穴や重なりができます。穴は広い空間の近くに小さな障害物があるときに現れます。三角形分割は失敗しません。重なりはらせん階段のような狭い螺旋の廊下で起きることがありこのときは三角形分割が失敗します。広い空間があるものをあらかじめ（ビルド時に）作るならたいていこれが最善、というのがサンプルのコメントの推奨です。

### rcBuildRegionsMonotone {#monotone}

```cpp
bool rcBuildRegionsMonotone(rcContext* ctx, rcCompactHeightfield& chf,
                            int borderSize, int minRegionArea, int mergeRegionArea);
```

単純なモノトーン分割です。距離フィールドは要りません。サンプルのコメントによれば最速で、穴も重なりもない領域に分けることが保証されています。ただし、細長いポリゴンができることがありそれが経路の遠回り（回り道）の原因になります。生成の速さを優先したいときの選択肢です。

### rcBuildLayerRegions（レイヤー） {#layers}

```cpp
bool rcBuildLayerRegions(rcContext* ctx, rcCompactHeightfield& chf,
                         int borderSize, int minRegionArea);
```

高さフィールドを重ならない層に分けて領域にします。距離フィールドは要りません。`mergeRegionArea` を取らない点に注意してください。サンプルのコメントによるとかなり速く、重ならない領域に分けます。穴や重なりを三角形分割のコードに処理させるので、モノトーンより遅くなります。それでもモノトーンよりよい三角形ができウォーターシェッドの特殊な場合が起きません。

広い空間に小さな障害物が散らばる場面では遅く、醜い（それでもモノトーンよりはまし）分割になります。タイルに分ければこの問題は小さくなります。小〜中サイズのタイルのナビメッシュによい選択です。名前が似ている `rcBuildHeightfieldLayers`（[タイルメッシュ](tiled.md)）とは別の関数です。

### 領域のデータ

3 つの関数はどれも `chf.spans[i].reg`（領域の番号）を書きます。領域の番号に `RC_BORDER_REG`（0x8000）のビットが立っているスパンは、外周の余白の領域で歩けない扱いです（領域と輪郭の構築の間だけ使われます）。

## 輪郭 {#contours}

### rcBuildContours

```cpp
bool rcBuildContours(rcContext* ctx, const rcCompactHeightfield& chf,
                     float maxError, int maxEdgeLen, rcContourSet& cset,
                     int buildFlags = RC_CONTOUR_TESS_WALL_EDGES);
```

各領域の外周をたどって輪郭（頂点の列）にします。まず、領域の縁に正確に一致する**生の輪郭**を作りそれを簡略化します。簡略化した輪郭が生の輪郭にどれだけ近いかは、`maxError` と `maxEdgeLen` で決まります。

<svg class="fig flow" viewBox="0 0 760 250" role="img" aria-label="輪郭の簡略化">
<text x="14" y="22" class="fig-title">輪郭の簡略化（上から見た図）</text>
<polyline points="60,200 60,160 100,160 100,130 140,130 140,100 190,100 190,70 240,70 240,60 330,60 330,200 60,200" fill="rgba(150,150,150,0.25)" stroke="currentColor" stroke-width="2"/>
<text x="60" y="226" style="font-size:12px">生の輪郭（ボクセルの階段状の縁）</text>
<polygon points="450,200 450,160 600,60 700,60 700,200" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<circle cx="450" cy="200" r="4" fill="#e5484d"/><circle cx="450" cy="160" r="4" fill="#e5484d"/><circle cx="600" cy="60" r="4" fill="#e5484d"/><circle cx="700" cy="60" r="4" fill="#e5484d"/><circle cx="700" cy="200" r="4" fill="#e5484d"/>
<text x="450" y="226" style="font-size:12px">簡略化した輪郭（maxSimplificationError 以内のずれ）</text>
</svg>

左の生の輪郭はボクセルの階段状の縁です。右は許す誤差の範囲で頂点を減らしたものです。赤い点が残した頂点です。誤差は「ボクセルの個数」で `rcConfig` の `maxSimplificationError`（既定の目安 1.3）を渡します。ヘッダーの `rcBuildContours` の説明は `[Units: wu]` と書いていますが、`rcConfig` 側は `[Units: vx]` で公式のサンプルは `config.maxSimplificationError`（ボクセル単位）をそのまま渡しています。この点はヘッダーの注記が食い違っていると考えられるので、サンプルに従ってください。

領域どうしが接する辺（ポータル）の頂点は、隣の領域の頂点と位置を一致させる必要があります。そのため、公式の説明どおり簡略化ではポータルの頂点が**必須の頂点**として残されます。これで隣り合うポリゴンが同じ辺を共有できます。

`maxEdgeLen`（ボクセル）は外周の辺の最大の長さで、長すぎる辺に頂点を足して分割します。0 で無効です。`buildFlags` は辺の分割（テッセレーション）の対象を決めます。`RC_CONTOUR_TESS_WALL_EDGES`（既定）は固体の壁に接する辺を `maxEdgeLen` で分割します。`RC_CONTOUR_TESS_AREA_EDGES` はエリアの境目の辺も分割します。両方を OR で指定することもできます。

成功すると `cset`（`rcContourSet`）に領域ごとの輪郭が入ります。輪郭が 0 個になる（歩ける場所がない）ことがあります。タイルではそのタイルを作らず次へ進みます（公式の `Sample_TileMesh.cpp` が `contourSet->nconts == 0` で打ち切ります）。

## ポリゴンメッシュ {#polymesh}

### rcBuildPolyMesh

```cpp
bool rcBuildPolyMesh(rcContext* ctx, const rcContourSet& cset, const int nvp, rcPolyMesh& mesh);
```

輪郭を三角形に分け三角形を併合して、頂点が `nvp` 以下の凸ポリゴンにします。ソースの関数名（`triangulate`・`getPolyMergeValue`・`mergePolyVerts`）から、2 段階で行うことが分かります。まず、各輪郭を対角線の判定（`diagonal`・`inCone`）で、三角形に分けます。次に、辺を共有する 2 つの多角形を合わせた頂点数が `nvp` に収まる限り（`na + nb − 2 <= nvp`）併合します。凸であることを保つ併合だけを行います。

`nvp` は大きいほどポリゴンの数が減ります。Detour に渡すなら `DT_VERTS_PER_POLYGON`（6）以下が必須です（ヘッダーの注意書き）。

出力の `rcPolyMesh` は頂点が `unsigned short`（量子化された格子の座標）で `polys` に頂点番号と隣のポリゴンの番号が入ります（[データ構造](data-structures.md#polymesh)）。ポリゴンのエリア ID は領域のエリア ID が引き継がれます。ポリゴンのフラグ（`flags`）は Recast は何もしないので、呼び出し側が決めます（[ナビメッシュを作る](build.md)）。

メッシュの頂点番号は 16 ビットなので、1 つのメッシュの頂点数は 0xffff 未満です。大きなマップを 1 枚で作ると、ここで失敗します。公式の `Sample_TileMesh.cpp` は「タイルあたりの頂点が多すぎる」というエラーを出しています。そのため、大きなマップはタイルに分けて作ります。

### rcMergePolyMeshes

```cpp
bool rcMergePolyMeshes(rcContext* ctx, rcPolyMesh** meshes, const int nmeshes, rcPolyMesh& mesh);
```

複数のポリゴンメッシュを 1 つにまとめます。`meshes` はメッシュへのポインターの配列で、出力の `mesh` は確保済みのものを渡します。別々に作った地形のブロックを 1 つのナビメッシュにまとめたいときに使います。

### rcCopyPolyMesh

```cpp
bool rcCopyPolyMesh(rcContext* ctx, const rcPolyMesh& src, rcPolyMesh& dst);
```

ポリゴンメッシュをコピーします。出力の `dst` は確保済みでかつ空のメッシュでなければなりません。

## 詳細メッシュ {#detail}

### rcBuildPolyMeshDetail

```cpp
bool rcBuildPolyMeshDetail(rcContext* ctx, const rcPolyMesh& mesh, const rcCompactHeightfield& chf,
                           float sampleDist, float sampleMaxError, rcPolyMeshDetail& dmesh);
```

ポリゴンメッシュの各ポリゴンを細かい三角形に分け直して、高さの起伏を持たせます。`sampleDist` は高さフィールドの標本を取る間隔、`sampleMaxError` は詳細メッシュの表面が高さフィールドから許されるずれ（ワールドの単位）です。どちらも `rcConfig` の `detailSampleDist` と `detailSampleMaxError` です。

入力はポリゴンメッシュを作ったときの**同じ**コンパクト高さフィールドです。そのため、ポリゴンメッシュを作ったあとも詳細メッシュを作り終えるまで `chf` を解放しないでください。

なぜ必要かを数字で見ます。ポリゴンは数メートルの大きさになることがあります。1 つの頂点の高さしか持たないままだと 10 m の坂道の途中の高さが、両端の頂点からの直線補間になります。実際の地面が、緩やかなカーブなら補間した高さと地面が、数十 cm ずれることもあります。詳細メッシュは起伏に合わせて、ポリゴンの中に頂点を足します。実行時の `closestPointOnPoly` や `getPolyHeight` はこの詳細メッシュを使って、地面の高さを返します（[Detour の問い合わせ](query.md)）。

`sampleDist` が 0 のときは標本を取らない粗い詳細メッシュです。詳細メッシュは 1 つのポリゴンあたり頂点が 127 個、三角形が 255 個までです（公式のドキュメント）。

### rcMergePolyMeshDetails

```cpp
bool rcMergePolyMeshDetails(rcContext* ctx, rcPolyMeshDetail** meshes, const int nmeshes,
                            rcPolyMeshDetail& mesh);
```

複数の詳細メッシュを 1 つにまとめます。`rcMergePolyMeshes` でポリゴンメッシュをまとめたときに対応する詳細メッシュも同じ順番でまとめます。

## 通して使う

次のコードは領域分割の方法を選べるようにした領域から詳細メッシュまでの部分です。`chf` は縮小と印付けが終わった状態を前提とします。ビルドは `build.md` の関数の途中に入る部分で、**コンパイルしていません**。

```cpp
enum class Partition { kWatershed, kMonotone, kLayers };

bool BuildRegionsToDetail(rcContext* ctx, const rcConfig& cfg, Partition method,
                          rcCompactHeightfield& chf, rcPolyMesh*& pmesh,
                          rcPolyMeshDetail*& dmesh) {
  // 1) 領域分割。borderSize は、1 枚のメッシュなら 0、タイルなら cfg.borderSize
  switch (method) {
    case Partition::kWatershed:
      // ウォーターシェッドだけが、距離フィールドを必要とする
      if (!rcBuildDistanceField(ctx, chf)) return false;
      if (!rcBuildRegions(ctx, chf, cfg.borderSize, cfg.minRegionArea,
                          cfg.mergeRegionArea)) return false;
      break;
    case Partition::kMonotone:
      if (!rcBuildRegionsMonotone(ctx, chf, cfg.borderSize, cfg.minRegionArea,
                                  cfg.mergeRegionArea)) return false;
      break;
    case Partition::kLayers:
      // レイヤーは mergeRegionArea を取らない
      if (!rcBuildLayerRegions(ctx, chf, cfg.borderSize, cfg.minRegionArea))
        return false;
      break;
  }

  // 2) 輪郭。歩ける領域が 1 つもないと、nconts は 0 になる（失敗ではない）
  rcContourSet* cset = rcAllocContourSet();
  if (!cset) return false;
  if (!rcBuildContours(ctx, chf, cfg.maxSimplificationError, cfg.maxEdgeLen, *cset) ||
      cset->nconts == 0) {
    rcFreeContourSet(cset);
    return false;  // 呼び出し側で、「このタイルは空」と扱う
  }

  // 3) ポリゴンメッシュ。cfg.maxVertsPerPoly は Detour 向けなら 6 以下
  pmesh = rcAllocPolyMesh();
  if (!pmesh || !rcBuildPolyMesh(ctx, *cset, cfg.maxVertsPerPoly, *pmesh)) {
    rcFreePolyMesh(pmesh);
    pmesh = nullptr;
    rcFreeContourSet(cset);
    return false;
  }
  rcFreeContourSet(cset);  // 輪郭は、もう要らない

  // 4) 詳細メッシュ。chf は、ここまで解放しない
  dmesh = rcAllocPolyMeshDetail();
  if (!dmesh || !rcBuildPolyMeshDetail(ctx, *pmesh, chf, cfg.detailSampleDist,
                                       cfg.detailSampleMaxError, *dmesh)) {
    rcFreePolyMeshDetail(dmesh);
    dmesh = nullptr;
    rcFreePolyMesh(pmesh);
    pmesh = nullptr;
    return false;
  }
  return true;
}
```

関数の返り値が `false` のとき `pmesh` と `dmesh` は `nullptr` に戻してあるので、呼び出し側は解放を気にせずに済みます。輪郭が 0 個だった場合も `false` になるので、「失敗」と「何もなかった」を区別したいときは、`ctx` のログを見るか戻り値を 3 値にします。

## ゲームでの使いどころ

ビルド時に作って保存するナビメッシュは、ウォーターシェッドが基本です。遅くても 1 回しか作らないからです。エディターでレベルデザイナーが何度も作り直す場面は、モノトーンやレイヤーで素早く確認して、最終ビルドだけウォーターシェッドにする、という使い分けがあります。実行時に動的な障害物でタイルを作り直す場合は、レイヤーを使います（[タイル キャッシュ](tilecache.md)）。

## よくあるミス

??? failure "距離フィールドを作らずに `rcBuildRegions` を呼ぶ"
    公式の警告のとおりウォーターシェッドは、事前に `rcBuildDistanceField` が必要です。省くと領域が作られず輪郭が 0 個になります。

??? failure "詳細メッシュを作る前にコンパクト高さフィールドを解放する"
    `rcBuildPolyMeshDetail` はポリゴンメッシュと同じ `chf` を必要とします。先に解放すると無効なメモリを読みます。輪郭 (`cset`) は先に解放してかまいません。

??? failure "`maxVertsPerPoly` を 6 より大きくして Detour に渡す"
    Detour は 6 を超えるポリゴンを受け付けません。`dtCreateNavMeshData` が失敗します。Detour に渡すなら 6 以下です。

??? failure "細長い三角形が出て、経路が遠回りになる"
    モノトーン分割の特徴です。ウォーターシェッドかレイヤーに替えるか `maxEdgeLen` で長い辺を分割します（[rcConfig](config.md#maxedgelen)）。

??? failure "らせん階段のあるマップで、ナビメッシュの生成が失敗する"
    ウォーターシェッドは狭い螺旋の廊下で領域が重なり三角形分割が失敗することがあります（公式のサンプルのコメント）。レイヤーかモノトーンを試します。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 領域分割は 3 通り。ウォーターシェッドは最良で遅く、距離フィールドが要る。モノトーンは最速。レイヤーはタイル向き
    - [x] 輪郭は `maxSimplificationError`（ボクセル）で簡略化する。ポータルの頂点は残される
    - [x] ポリゴンは `maxVertsPerPoly` 以下の凸ポリゴン。Detour 向けなら 6 以下
    - [x] 詳細メッシュはポリゴンの起伏を表す。ポリゴンと同じ `chf` が要る
    - [x] 1 つのメッシュの頂点数は 0xffff 未満。大きな世界はタイルに分ける

## 関連ページ

- [Recast：ナビメッシュを作る](build.md)
- [ボクセル化とフィルター](voxelize.md)
- [Recast のデータ構造](data-structures.md)
- [タイルメッシュ](tiled.md)
- [rcConfig の全パラメータ](config.md)
