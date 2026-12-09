---
title: rcConfig の全パラメータ
tags:
  - 外部ライブラリ
  - AI
---

# rcConfig の全パラメータ

Recast でいちばん悩むのは、`rcConfig` の値の決め方です。値が 18 個もあり単位が「ボクセル」と「ワールドの単位」で混ざりしかも互いに影響し合います。公式もロードマップの中で `rcConfig` の各項目の説明を増やすことと値の範囲を確かめる仕組みの追加を、課題として挙げています。

このページは公式のヘッダー（`Recast.h`）と詳細ドキュメント（`Docs/Extern/Recast_api.txt`）にあるパラメータの説明を、1 つずつ日本語にして例と理由を足したものです。

!!! tip "ポイント"
    先にエージェントの大きさ（半径 r と高さ h と登れる段差）を決めます。そこからボクセルの水平の大きさ `cs` を `r/2` か `r/3`、高さ `ch` を `cs` の半分で決めます。残りの値はボクセルの個数で `ceil(h / ch)` のようにワールドの長さを `cs` か `ch` で割って作ります。迷ったら RecastDemo の既定値から始めて、結果を見ながら動かします。

!!! info "このページを読む前に"
    - [Recast：ナビメッシュを作る](build.md)（`rcConfig` を使う全体の流れ）
    - [ナビメッシュとは](overview.md)（エージェントの属性）

## 単位の約束

`rcConfig` の項目には単位を示す `[Units: ...]` の注釈が付いています。単位は 2 種類です。**vx** はボクセルの個数で、水平方向は `cs`、高さ方向は `ch` が 1 個分の大きさです。**wu** はワールドの単位です。ゲームの世界がメートルなら wu はメートルです。

公式のドキュメントは用語の「フィールド（field）」を整数の格子で空間情報を持つ高さフィールドや輪郭のデータ構造のこと、と定義しています。値の上限と下限はプラットフォームの浮動小数点の精度と複数のパラメータの相互の関係に依存します。

まず、1 つの図で高さに関する 3 つの値（`walkableHeight`・`walkableClimb`・`walkableSlopeAngle`）を見ておきます。

<svg class="fig flow" viewBox="0 0 760 250" role="img" aria-label="walkableHeight と walkableClimb と傾斜の関係">
<defs><marker id="cfa1" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">高さに関する値（横から見た図）</text>
<polygon points="30,200 330,200 330,170 420,170 420,140 520,140 730,200 730,230 30,230" fill="rgba(150,150,150,0.35)" stroke="currentColor" stroke-width="2"/>
<rect x="580" y="52" width="150" height="26" fill="rgba(150,150,150,0.5)" stroke="currentColor" stroke-width="2"/>
<rect x="100" y="100" width="40" height="100" rx="12" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<line x1="160" y1="100" x2="160" y2="200" stroke="currentColor" stroke-width="2" marker-end="url(#cfa1)"/>
<text x="170" y="150" style="font-size:12px">walkableHeight</text>
<line x1="375" y1="200" x2="375" y2="172" stroke="currentColor" stroke-width="2" marker-end="url(#cfa1)"/>
<text x="290" y="130" style="font-size:12px">段差が walkableClimb 以下なら登れる</text>
<text x="500" y="130" style="font-size:12px;">傾斜が walkableSlopeAngle 以下なら歩ける</text>
<text x="500" y="44" style="font-size:12px">天井が低い所の下は歩けない</text>
</svg>

図の左のキャラクターは床の上に `walkableHeight` ぶんの空間が必要です。真ん中の段は高さが `walkableClimb` 以下なら登れる段差として扱われます。右の斜面は傾斜が `walkableSlopeAngle` 以下なら歩ける面です。右上の低い天井の下は床の上の空間が足りず歩けない場所になります。

## 値の一覧

引く用の一覧です。各項目の意味と決め方は下の小見出しで説明します。

| 項目 | 単位 | RecastDemo の既定 | 決め方の目安 |
| --- | --- | --- | --- |
| [`cs`](#cs) | wu | 0.3 | `r/2` か `r/3` |
| [`ch`](#ch) | wu | 0.2 | `cs/2` |
| [`walkableSlopeAngle`](#walkableslopeangle) | 度 | 45 | 0 以上 90 未満 |
| [`walkableHeight`](#walkableheight) | vx | 10 | `ceil(h / ch)` |
| [`walkableClimb`](#walkableclimb) | vx | 4 | `floor(maxClimb / ch)` |
| [`walkableRadius`](#walkableradius) | vx | 2 | `ceil(r / cs)` |
| [`maxEdgeLen`](#maxedgelen) | vx | 40 | `walkableRadius * 8` 前後 |
| [`maxSimplificationError`](#maxsimplificationerror) | vx | 1.3 | 1.1〜1.5 |
| [`minRegionArea`](#minregionarea) | vx（面積） | 64 | 辺の長さ 2 乗 |
| [`mergeRegionArea`](#mergeregionarea) | vx（面積） | 400 | 辺の長さ 2 乗 |
| [`maxVertsPerPoly`](#maxvertsperpoly) | 個 | 6 | 3 以上 6 以下 |
| [`detailSampleDist`](#detailsampledist) | wu | 1.8 | 0 か 0.9 以上 |
| [`detailSampleMaxError`](#detailsamplemaxerror) | wu | 0.2 | 0 以上 |
| [`width`・`height`](#width-height) | vx | 計算 | `rcCalcGridSize` |
| [`bmin`・`bmax`](#bmin-bmax) | wu | 入力の AABB | `rcCalcBounds` |
| [`tileSize`](#tilesize) | vx | 0 | タイルのときだけ |
| [`borderSize`](#bordersize) | vx | 0 | タイルのときだけ |

既定の値は RecastDemo の `Sample.cpp` の初期値（`cs` 0.3・`ch` 0.2・agentHeight 2.0・agentRadius 0.6・agentMaxClimb 0.9・agentMaxSlope 45・regionMinSize 8・regionMergeSize 20・edgeMaxLen 12・edgeMaxError 1.3・vertsPerPoly 6・detailSampleDist 6・detailSampleMaxError 1）を、サンプルが `rcConfig` に直す式で変換したものです。たとえば `walkableHeight` は `ceil(2.0 / 0.2)` で 10、`walkableClimb` は `floor(0.9 / 0.2)` で 4、`walkableRadius` は `ceil(0.6 / 0.3)` で 2 です。`detailSampleDist` は 6 × 0.3 で 1.8、`detailSampleMaxError` は 1 × 0.2 です。

## エージェントを決める

公式のドキュメントは最初にエージェントの論理的な円柱の大きさを決めることを勧めています。世界の単位がメートルなら人間サイズのエージェントの出発点は、半径 0.4、高さ 2.0 です。次の節からはこの半径 `r` と高さ `h` と登れる段差 `maxClimb` を使って、各値を導きます。

## 水平と垂直の細かさ

### cs（ボクセルの水平の大きさ） {#cs}

地面の平面（Recast では x と z）のボクセル 1 個の大きさです。この値はふつうキャラクターの半径 `r` から決めます。推奨の出発点は `r/2` か `r/3` です。屋外では `r/2` で足りることが多く、狭い部屋が続く屋内では精度のために `r/3` かそれ以下がよい結果になります。

小さくすれば解像度とナビメッシュの精度は上がりますが、生成時間は指数的に増えます。公式は値をゼロに近づけたくなる本能に釘を刺しています。ある程度から先は見た目の差がほとんど出ないのに、生成時間だけが大きく増える「収穫逓減」になるからです。生成時間が増えるとレベルデザインの試行錯誤の速さが落ちます。公式の一般的な推奨は**許す限り大きな値を使う**ことです。

`cs` と `ch` はボクセル・格子・セルの大きさを決める値なので、ボクセル単位の値すべてに影響します。たとえば、`cs` を半分にすれば `walkableRadius` の個数は倍になります。最小の値はプラットフォームの浮動小数点の精度によりますが、実用上は 0.05 くらいが下限です。

### ch（ボクセルの高さ） {#ch}

高さの精度を水平と別に決めるための値です。出発点は `cs` の半分です。`ch` を小さくすると小さな縁石や溝で隔てられた場所をナビメッシュがきちんと結べるようになります。階段や縁石のような高さの不連続の周りにナビメッシュの小さな穴ができるなら、`ch` を小さくして高さ方向の精度を上げます。最小の値の目安は `cs` と同じで、約 0.05 です。

高さの単位は `ch` なので `walkableHeight` と `walkableClimb` は `ch` で割ります。

### width・height（格子の大きさ） {#width-height}

`width` は x 軸方向、`height` は z 軸方向のボクセルの個数です（`height` が「縦」の高さではなく、z 軸方向である点に注意してください）。自分で計算せず `rcCalcGridSize` に範囲と `cs` を渡して求めます。

```cpp
// bmin / bmax は rcCalcBounds で求めたもの
rcCalcGridSize(cfg.bmin, cfg.bmax, cfg.cs, &cfg.width, &cfg.height);
```

### bmin・bmax（範囲） {#bmin-bmax}

ナビメッシュを作る範囲の AABB（軸に平行な箱）の最小と最大の座標で、単位は wu です。入力のメッシュの AABB を使うのが普通ですが、ユーザーが指定した箱でもかまいません。公式のサンプルにもそのように書かれています。`rcCalcBounds` で頂点の配列から AABB を求められます。

## エージェントの大きさ

### walkableSlopeAngle（歩ける最大の傾斜） {#walkableslopeangle}

急すぎて歩けない場所を除くための値です。ポリゴンの面の法線が世界の上向きの方向と最大何度までずれてよいかを度で表します。範囲は 0 以上 90 未満（ドキュメントの本文は `[0, 90]`）で、実用上の上限は 85 度前後です。

ボクセルではなく三角形の段階で判定するので（`rcMarkWalkableTriangles`）、この値を変えてもボクセルの細かさには影響されません。45 度にすると 45 度ぴったりの坂は、境界の扱いが「より緩い」だけなので、歩けない面になります（判定は `法線の Y 成分 > cos(傾斜)` の不等号です）。

### walkableHeight（頭上に必要な高さ） {#walkableheight}

床から天井までの歩けると見なす最小の高さで、ボクセルの個数です。エージェントの高さ `h`（wu）から、`ceil(h / ch)` で求めます。水平の `cs` ではなく高さ方向の `ch` で割ることに注意してください。下限は 3 です。

エージェントの身長より低いオーバーハング（出っ張り）の下を歩けなくするために使います。通常は、エージェントの最大の高さにします。切り上げるのはボクセルの個数が足りないと実際には頭をぶつける場所を歩けることにしてしまうからです。たとえば、`h = 2.0`、`ch = 0.2` なら 10 個です。

### walkableClimb（登れる段差） {#walkableclimb}

登り降りできる縁や段の最大の高さです。デザイナーが決める `maxClimb`（wu）から、`floor(maxClimb / ch)` で求めます。高さの値なので `ch` で割ります。

この値のおかげでナビメッシュは縁石のような低い障害物の上を流れて、階段を上り下りできます。段差のあるメッシュで床がぶつぶつに切れて、階段の上に行けないときはこの値が小さすぎるか `ch` が大きすぎる（ボクセルが粗すぎて段が表せない）可能性があります。

`rcFilterLedgeSpans` はこの値を超える段差を「崖」と見なして、歩けなくします。そのため、`walkableClimb` を大きくしすぎると崖の縁まで歩けることになり実際には登れない壁を登る経路が出ます。

### walkableRadius（エージェントの半径） {#walkableradius}

エージェントの半径をボクセルの個数で表します。`ceil(r / cs)` で求めます。地面に平行な長さなので割るのは `cs` です。

この値が 0 より大きいとナビメッシュの縁が、すべての障害物からこの距離だけ内側に引っ込みます。これには実行時の衝突判定がずっと単純になるという大きな利点があります。ゲーム側はエージェントの中心の 1 点が、ナビメッシュのポリゴンの中にあるかどうかを調べるだけで済みます。もし縮小しなければエージェントの円柱の投影をナビメッシュのポリゴンの境界の辺と衝突させなければなりません。

<svg class="fig flow" viewBox="0 0 760 230" role="img" aria-label="walkableRadius によるナビメッシュの縮小（上から見た図）">
<text x="14" y="22" class="fig-title">walkableRadius による縮小（上から見た図）</text>
<rect x="40" y="50" width="300" height="150" fill="rgba(76,139,245,0.22)" stroke="currentColor" stroke-width="2"/>
<rect x="150" y="100" width="70" height="50" fill="rgba(150,150,150,0.55)" stroke="currentColor" stroke-width="2"/>
<text x="60" y="44" style="font-size:12px">半径を考えない（床のすべて）</text>
<rect x="420" y="50" width="300" height="150" fill="rgba(150,150,150,0.35)" stroke="currentColor" stroke-width="2"/>
<rect x="440" y="70" width="260" height="110" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<rect x="530" y="100" width="70" height="50" fill="rgba(150,150,150,0.55)" stroke="currentColor" stroke-width="2"/>
<rect x="510" y="80" width="110" height="90" fill="none" stroke="#e5aa28" stroke-width="2" stroke-dasharray="5 4"/>
<text x="432" y="44" style="font-size:12px">縮小後（壁と障害物から r 引っ込む）</text>
<text x="440" y="218" style="font-size:12px">点線: 障害物から半径ぶん離れた線。内側は歩けない</text>
</svg>

右の図では壁から半径ぶんだけ内側にナビメッシュの縁が引っ込んでいます。中央の障害物の周りにも同じぶんだけ歩けない帯ができます。これでエージェントの中心がナビメッシュの上にある限り体が壁や障害物にめり込みません。

同じナビメッシュを半径の違う複数のエージェントで使い回したいときは、`walkableRadius` を 0 にもできます。ただし公式は、この場合、自分でナビメッシュの縁との衝突を処理する必要がありメッシュ生成にも変な端のケースが起こりうるので、「許されているが推奨しない」としています。

`walkableRadius` の最大は `rcErodeWalkableArea` の制限で 255 未満（`0 < value < 255`）です。そのため、`cs` を極端に小さくしすぎて半径が 255 個以上になるのも避けます。

## 輪郭とポリゴン

### maxEdgeLen（輪郭の辺の最大の長さ） {#maxedgelen}

メッシュの縁にある輪郭の辺の最大の長さで、ボクセルの個数です。外周の辺が長すぎると三角形分割の質が落ちて、細長い三角形ができることがあります。そのときは、辺の長さに上限を設けると長い辺が短い線分に分割されて、よくなります。

公式は `walkableRadius * 8` 前後をよい値としています。調整のコツはいったん非常に大きな値にして、データに長い辺ができるか見ることです。できるなら三角形分割が改善する最大の値が見つかるまで、少しずつ下げます。辺の長さを守るために頂点が足されます。0 にするとこの機能は無効になります。

RecastDemo ではワールドの単位で `edgeMaxLen`（12）を指定して、`cs` で割って個数にしています（12 / 0.3 = 40）。

### maxSimplificationError（簡略化の誤差） {#maxsimplificationerror}

ラスタライズされた領域をベクターの輪郭に戻すときどれくらい緩く簡略化するかを決めます。簡略化には Ramer–Douglas–Peucker のアルゴリズムが使われ、この値は元の輪郭からの最大のずれをボクセルの個数で表します。

よい値は `[1.1, 1.5]` の範囲です。1.3 が出発点として良好で、たいていよい結果になります。1.1 より小さいと生成された縁にギザギザが出はじめます。1.5 より大きいと簡略化が、切ってはいけない角を切りはじめます。この値は xz 平面にだけ効きます。

### minRegionArea（孤立した領域の最小面積） {#minregionarea}

ウォーターシェッドによる領域分割は距離フィールドのノイズに弱い性質があります。きれいな領域にするために分割のあとで領域をまとめ小さな孤立した領域を取り除きます。`minRegionArea` は残す孤立した領域の最小の大きさです。

ここで単位の読み方に注意が要ります。公式の詳細ドキュメントは「領域のボクセル数が `minRegionArea` の 2 乗より小さいと取り除かれる」と書いています。しかし、ソース（`RecastRegion.cpp` の `mergeAndFilterRegions`）では領域のスパン数を `minRegionArea` と**直接**比べています（`spanCount < minRegionArea`）。RecastDemo は画面で「辺の長さ」（`regionMinSize` 8）を指定して、自分で 2 乗した面積（64）を `minRegionArea` に入れています。つまり、`rcConfig` に入れる値は面積（ボクセル数）そのもので、2 乗はこちら側でします。ドキュメントの記述とコードのどちらを信じるかは、2 乗を二重にかけると小さな領域だけでなく、大きな部屋まで消えるので大切です。

面積未満の領域は歩けない扱いになります。テーブルの天板や箱の上面のような役に立たない小さな領域を取り除くのに便利です。ただし、ソースでは外周（タイルの境界）につながる領域は、小さくても捨てられません。逆に、「ところどころ小さなパッチが抜けている」というときは、この値を下げます。

### mergeRegionArea（統合する領域の面積） {#mergeregionarea}

三角形分割は小さく局所的なボクセルの領域に対して、最もうまく働きます。`mergeRegionArea` はほかの領域と統合してよい領域の最大のボクセル面積を決めます。この値より小さい領域は可能なら大きな領域に統合されます。

デモの既定では辺の長さ 20 の 2 乗で 400 です。`minRegionArea` と同じく `rcConfig` の値は面積です。

### maxVertsPerPoly（ポリゴンの頂点数の最大） {#maxvertsperpoly}

輪郭からポリゴンに変換するときのポリゴンの頂点数の上限です。下限は 3 です。ナビメッシュを Detour で使うなら上限は `DT_VERTS_PER_POLYGON`（6）以下です。

値を小さくするとポリゴンが小さく（三角形に近く）て数が増え大きくすると、大きな凸ポリゴンが増えてノードの数が減ります。ノードが減れば経路探索は速くなります。ただ、Detour は 6 を超える頂点数を受け付けないので、6 より大きい値にしてよいのは、Detour を使わないときだけです（RecastDemo も 6 を超えるとき、Detour のナビメッシュを作りません）。

### detailSampleDist（詳細メッシュの標本間隔） {#detailsampledist}

詳細メッシュを作るときの高さを調べる標本の間隔で、ワールドの単位です。高さの詳細だけに使います。値は 0 か 0.9 以上です。0 にすると標本を取らずポリゴンの頂点だけで詳細メッシュを作ります（ソースを読んで確認）。

デモは `cs` の倍数（6 → 1.8）で与え 0.9 未満なら 0 にします。標本の間隔が狭いと起伏によく追従しますが、詳細メッシュの頂点と三角形が増えて、メモリが増えます。

### detailSampleMaxError（詳細メッシュの高さ誤差） {#detailsamplemaxerror}

詳細メッシュの表面が高さフィールドのデータから、どれだけずれてよいかです。単位は wu で下限は 0 です。デモは `ch` の倍数（1 → 0.2）です。小さくすると起伏への追従が正確になりますが、三角形が増えます。

## タイルのときだけ使う値

### tileSize（タイルの大きさ） {#tilesize}

xz 平面でのタイル 1 枚の幅と高さで、ボクセルの個数です。複数タイルのメッシュを作るときだけ使います。1 枚のメッシュなら 0 のままです。

### borderSize（外周の余白） {#bordersize}

高さフィールドの xz 平面の AABB に対して、歩ける領域が近づける限界の余白の大きさです。ボクセルの個数です。内部の障害物の周りの縁には影響しません。タイルを作るときに使い公式のサンプルは `walkableRadius + 3` を余白にして、領域と輪郭の分割にはこの値を渡しています。詳しくは [タイルメッシュ](tiled.md) で説明します。

## 値を決める手順

人間サイズのエージェントで値を決める手順を数字で追います。

1. 半径を 0.4、高さを 2.0、登れる段差を 0.5 とします。
2. 水平のボクセルは `r/2` で `cs = 0.2` にします。
3. 高さのボクセルは `cs/2` で `ch = 0.1` にします。
4. `walkableHeight = ceil(2.0 / 0.1) = 20` になります。
5. `walkableClimb = floor(0.5 / 0.1) = 5` になります。
6. `walkableRadius = ceil(0.4 / 0.2) = 2` になります。
7. `maxEdgeLen` は `walkableRadius * 8 = 16`（ボクセル）、つまり 3.2 m の辺の最大の長さです。
8. `maxSimplificationError = 1.3`、`maxVertsPerPoly = 6` はそのままです。
9. 領域は孤立した小さな島を 1 辺 1.6 m（8 個）の 2 乗である 64 未満の面積で捨てるなら、`minRegionArea = 64` です。

大きなモンスター（半径 1.2）のナビメッシュを別に作るときは、半径だけを 1.2 にします。`cs` を同じ 0.2 のままにすれば、`walkableRadius` は 6 個になり人間サイズより壁から大きく離れた経路が得られます。ただし、前の節のとおり `cs` は半径に比例させるのが推奨なので、`cs` を 0.4 に粗くして生成を速くする選択もあります。

## ゲームでの使いどころ

`rcConfig` を埋める関数を 1 つだけ作りエージェントの種類（人間・大型・小型）ごとに、半径・高さ・段差を渡して複数のナビメッシュを作ります。ゲームの単位がメートルでなければ（たとえばセンチメートル）、`cs`・`ch` とエージェントの大きさを同じ単位で渡します。公式のサンプルの数字はメートルの前提で書かれているので、そのままではなく単位に合わせて読み替えてください。

## よくあるミス

??? failure "`walkableHeight` を `cs` で割ってしまう"
    高さの個数は `ch` で割ります。`cs` で割ると `ch` が `cs` の半分のとき必要な高さの半分しか確保されず低い天井の下が歩ける扱いになります。

??? failure "`cs` を小さくしすぎて、生成が終わらない"
    柱の数は `cs` の 2 乗に反比例します。0.05 などにすると数百万本の柱になりメモリと時間が急増します。大きな値から始めて必要なら下げます。

??? failure "壁際を歩く経路ができて、キャラクターが壁にめり込む"
    `walkableRadius` が 0 か小さすぎます。ナビメッシュが縁まで広がりエージェントの中心が壁際まで来られます。半径に合わせた個数にします。

??? failure "階段の上にナビメッシュがつながらない"
    `walkableClimb` が 1 段の高さに届いていないか `ch` が粗くて段が潰れています。`ch` を小さくして `walkableClimb` を段の高さ以上にします。

??? failure "ナビメッシュのあちこちに小さな穴が空く"
    `minRegionArea` が大きすぎる可能性があります。公式も「小さなパッチがところどころ抜けているなら `minRegionArea` を下げる」と書いています。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 先にエージェントの半径・高さ・段差を決める。`cs` は `r/2` か `r/3`、`ch` は `cs/2`
    - [x] 高さ系は `ch` で割る（`walkableHeight`・`walkableClimb`）。水平系は `cs` で割る（`walkableRadius`）
    - [x] `minRegionArea` と `mergeRegionArea` は辺の長さの 2 乗の面積
    - [x] `maxVertsPerPoly` は Detour に渡すなら 6 以下
    - [x] 許す限り大きな `cs` を使う。小さくすると生成時間が急に増える

## 関連ページ

- [Recast：ナビメッシュを作る](build.md)
- [ボクセル化とフィルター](voxelize.md)
- [領域・輪郭・ポリゴン](polygonize.md)
- [タイルメッシュ](tiled.md)
