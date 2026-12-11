---
title: Flat, Gouraud, and Phong Shading
tags:
  - 描画
---

# Flat, Gouraud, and Phong Shading

低ポリゴンの球をライティングすると、面ごとの色の違いがはっきり見えて、カクカクの球になります。面の数を増やせば滑らかになりますが、頂点も増えます。1970 年代の研究者は面の数を増やさずに滑らかに見せる方法を探して、「面の中の色をどう決めるか」という補間の方式を考え出しました。面ごとに 1 つの色で塗るのがフラット、頂点で光を計算して色を補間するのがグーロー、法線を補間して画素ごとに光を計算するのがフォンです。

どの方式も「光の式」そのものではなく、「式をどこで何回計算して間をどう埋めるか」を決めます。そして「Phong」という名前が付く別のものとよく混同されます。このページは 3 つの方式の違いと混同の整理と現在の GPU での実装（頂点シェーダーとピクセルシェーダー）をまとめます。光の式の側は[法線とライティング](../../3d/lighting-normals.md)と [Phong](phong.md)・[Blinn-Phong](blinn-phong.md) のページが扱います。

!!! tip "ポイント"
    - フラットは面ごとに 1 回、グーローは頂点ごとに 1 回、フォンは画素ごとに 1 回、光を計算します。
    - グーローは頂点の「色」をフォンは頂点の「法線」を補間します。補間する値が違います。
    - 「Phong シェーディング」は補間の方式で、「Phong 反射モデル」は光の式です。別のものです。両者は同じ 1975 年の論文で提案されました。
    - ハイライトのような急な変化は、頂点の間に隠れるとグーローでは出ません。フォンなら出ます。
    - 現在の GPU ではフォンが標準です。頂点シェーダーで法線を渡して、ピクセルシェーダーで正規化して光を計算します。
    - 補間した法線は長さが 1 でなくなるので、ピクセルシェーダーで必ず `normalize` します。

## 3 つの方式の違い

<svg class="fig flow" viewBox="0 0 990 342" role="img" aria-label="フラット・グーロー・フォンの計算の場所"><defs><marker id="i1a" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" text-anchor="start" class="fig-title" style="font-size:13px;font-weight:700">3 つの方式は、「どこで光を計算するか」が違う</text><text x="14" y="82" text-anchor="start" style="font-size:14px;font-weight:700">フラット</text><text x="14" y="102" text-anchor="start" style="font-size:11px">面ごとに 1 回</text><rect x="130" y="60" width="250" height="44" rx="8" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="255.0" y="87" text-anchor="middle" style="font-size:13px;font-weight:700">頂点</text><line x1="384" y1="82" x2="416" y2="82" stroke="currentColor" stroke-width="2" marker-end="url(#i1a)"/><rect x="420" y="60" width="250" height="44" rx="8" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="545.0" y="87" text-anchor="middle" style="font-size:13px;font-weight:700">面の法線で 1 回計算</text><line x1="674" y1="82" x2="706" y2="82" stroke="currentColor" stroke-width="2" marker-end="url(#i1a)"/><rect x="710" y="60" width="250" height="44" rx="8" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="835.0" y="87" text-anchor="middle" style="font-size:13px;font-weight:700">面全体を同じ色で塗る</text><text x="14" y="166" text-anchor="start" style="font-size:14px;font-weight:700">グーロー</text><text x="14" y="186" text-anchor="start" style="font-size:11px">頂点ごとに 1 回</text><rect x="130" y="144" width="250" height="44" rx="8" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="255.0" y="171" text-anchor="middle" style="font-size:13px;font-weight:700">頂点の法線</text><line x1="384" y1="166" x2="416" y2="166" stroke="currentColor" stroke-width="2" marker-end="url(#i1a)"/><rect x="420" y="144" width="250" height="44" rx="8" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="545.0" y="171" text-anchor="middle" style="font-size:13px;font-weight:700">頂点で計算して色を出す</text><line x1="674" y1="166" x2="706" y2="166" stroke="currentColor" stroke-width="2" marker-end="url(#i1a)"/><rect x="710" y="144" width="250" height="44" rx="8" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="835.0" y="171" text-anchor="middle" style="font-size:13px;font-weight:700">色を補間して塗る</text><text x="14" y="250" text-anchor="start" style="font-size:14px;font-weight:700">フォン</text><text x="14" y="270" text-anchor="start" style="font-size:11px">画素ごとに 1 回</text><rect x="130" y="228" width="250" height="44" rx="8" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="255.0" y="255" text-anchor="middle" style="font-size:13px;font-weight:700">頂点の法線</text><line x1="384" y1="250" x2="416" y2="250" stroke="currentColor" stroke-width="2" marker-end="url(#i1a)"/><rect x="420" y="228" width="250" height="44" rx="8" fill="rgba(229,170,40,0.28)" stroke="#e5a828" stroke-width="2"/><text x="545.0" y="255" text-anchor="middle" style="font-size:13px;font-weight:700">法線を補間する</text><line x1="674" y1="250" x2="706" y2="250" stroke="currentColor" stroke-width="2" marker-end="url(#i1a)"/><rect x="710" y="228" width="250" height="44" rx="8" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="835.0" y="255" text-anchor="middle" style="font-size:13px;font-weight:700">画素で計算して色を出す</text><text x="14" y="322" text-anchor="start" style="font-size:12px">GPU では、グーローは頂点シェーダーで光を計算し、フォンはピクセルシェーダーで計算する。補間（ラスタライザー）は、どちらも間に入る。</text></svg>

3 つの方式は「頂点」「面」「画素」のどこで光の式を評価するかだけが違います。

フラットシェーディングは三角形ごとに法線を 1 つだけ使います。光の式を 1 回計算して三角形全体を同じ色で塗ります。面と面の境目で色が不連続になるので、低ポリゴンの球はカクカクに見えます。ただし立方体のような本当に角のある物体では、これが正しい見た目です。

グーローシェーディングは頂点ごとに法線を持たせて、頂点で光の式を計算して色を出します。三角形の中の画素は 3 つの頂点の色を補間して塗ります。隣り合う三角形は共有する頂点の色が同じなので、辺をまたいで色がつながります。

フォンシェーディングは頂点の法線のほうを補間します。三角形の中の画素ごとに補間した法線で光の式を計算します。

## 「Phong」が指すものを整理する

「Phong」と付くものが少なくとも 2 つあります。どちらも、Bui Tuong Phong の 1975 年の論文（Illumination for Computer Generated Pictures）に出てきます。

| 名前 | 何を決めるか | 入力 | 対応するページ |
| --- | --- | --- | --- |
| Phong 反射モデル | 1 点の明るさの式 | 法線・光・視線 | [Phong](phong.md) |
| Phong シェーディング | 三角形の中の補間の方式 | 頂点の法線 | このページ |
| グーローシェーディング | 三角形の中の補間の方式 | 頂点の色 | このページ |
| フラットシェーディング | 補間をしない方式 | 面の法線 | このページ |

論文は 2 つを別々に説明しています。1 つ目は頂点の法線を線形補間して、面の上の各点の法線を求める手順です。2 つ目は 1 点の法線・光・視線から、拡散と鏡面の和として明るさを出す式です。論文は式を次のように書いています（元の記号に沿っています）。

$$
S_p = C_p\bigl[\cos(i)\,(1-d) + d\bigr] + W(i)\,\bigl[\cos(s)\bigr]^n
$$

- $S_p$: 点 P の明るさ（シェーディング）です。
- $C_p$: 点 P の反射係数です。波長ごとに決まり物体の色に当たります。
- $i$: 入射角です。光の向きと法線のなす角で$\cos(i)$ が拡散の項です。
- $d$: 環境光の拡散反射係数です。光が当たらない面にも$C_p\,d$ だけ明るさが残ります。
- $W(i)$: 入射角に応じて、鏡面反射の割合を決める関数です。論文は 10〜80% の範囲だと書いています。
- $s$: 反射した光の向きと視線のなす角です。$\cos(s)$ を $n$ 乗するのが、ハイライトの形です。
- $n$: 鏡面反射のしぼりを決める指数です。論文は 1〜10 の範囲だとしておりその値が「見た目に合わせて経験的に決めたもので、物理的な根拠はない」と書いています。

この式は補間の方式と無関係に使えます。グーローの頂点に使ってもよく、フォンの画素に使ってもよくフラットの面に使ってもかまいません。逆に、フォンシェーディングの補間に別の光の式（Blinn-Phong や PBR）を載せても、フォンシェーディングと呼べます。

名前が混同される理由は論文が両方を 1 つの提案として出し、ゲームの世界でも「Phong」と言えば、ハイライトの式と画素ごとの計算の両方を指す使い方が広まったからです。このサイトでは式のほうを「Phong 反射モデル」、補間のほうを「Phong シェーディング」と呼びます。

## グーローシェーディング

頂点の色を補間する方式は Henri Gouraud が 1971 年に提案しました。Phong の論文は Gouraud の方式を次のように説明しています。頂点ごとに法線を求めてそこから明るさを 1 つ計算します。面を描くときは明るさを辺に沿って線形補間し、さらに走査線の上でも線形補間します。

<svg class="fig flow" viewBox="0 0 860 300" role="img" aria-label="三角形の中の補間（重心座標）"><defs><marker id="i2a" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" text-anchor="start" class="fig-title" style="font-size:13px;font-weight:700">三角形の中の 1 画素 P の値は、3 つの頂点の値の重みつき平均（重心座標）</text><polygon points="110,260 430,260 250,60" fill="rgba(128,128,128,0.10)" stroke="currentColor" stroke-width="2"/><circle cx="110" cy="260" r="7" fill="#4c8bf5" stroke="#4c8bf5" stroke-width="2"/><line x1="110" y1="260" x2="276.0" y2="160.0" stroke="#4c8bf5" stroke-width="1.5" stroke-dasharray="5 4"/><circle cx="430" cy="260" r="7" fill="#2ea043" stroke="#2ea043" stroke-width="2"/><line x1="430" y1="260" x2="276.0" y2="160.0" stroke="#2ea043" stroke-width="1.5" stroke-dasharray="5 4"/><circle cx="250" cy="60" r="7" fill="#e5484d" stroke="#e5484d" stroke-width="2"/><line x1="250" y1="60" x2="276.0" y2="160.0" stroke="#e5484d" stroke-width="1.5" stroke-dasharray="5 4"/><text x="104" y="286" text-anchor="middle" style="font-size:12px;fill:#4c8bf5">頂点 0  重み 0.2</text><text x="436" y="286" text-anchor="middle" style="font-size:12px;fill:#2ea043">頂点 1  重み 0.3</text><text x="250" y="46" text-anchor="middle" style="font-size:12px;fill:#e5484d">頂点 2  重み 0.5</text><circle cx="276.0" cy="160.0" r="7" fill="#e5a828" stroke="#e5a828" stroke-width="2"/><text x="288.0" y="164.0" text-anchor="start" style="font-size:12px;font-weight:700">画素 P</text><text x="520" y="70" text-anchor="start" style="font-size:13px;font-weight:700">補間する値</text><text x="520" y="98" text-anchor="start" style="font-size:12px">グーロー：頂点の色</text><text x="540" y="118" text-anchor="start" style="font-size:12px">C(P) = 0.2·C0 + 0.3·C1 + 0.5·C2</text><text x="520" y="152" text-anchor="start" style="font-size:12px">フォン：頂点の法線</text><text x="540" y="172" text-anchor="start" style="font-size:12px">N(P) = 0.2·N0 + 0.3·N1 + 0.5·N2</text><text x="540" y="192" text-anchor="start" style="font-size:12px">N(P) ← normalize(N(P))（長さを 1 に戻す）</text><text x="520" y="226" text-anchor="start" style="font-size:12px">重みの合計は 1。画素ごとの重みは、</text><text x="520" y="246" text-anchor="start" style="font-size:12px">ラスタライザーが計算して、属性に掛ける。</text></svg>

走査線の上の補間を 2 回重ねた結果は、三角形の頂点 3 つに対する重みつき平均（重心座標）と同じです。画素 P の重みが $(w_0,w_1,w_2)$（合計 1）ならグーローの色は次です。

$$
C(P) = w_0\,C_0 + w_1\,C_1 + w_2\,C_2
$$

$C_k$ は頂点 $k$ で光の式を計算した色です。$w_k$ は画素 P が頂点 $k$ にどれだけ近いかを表す 0〜1 の重みで、ラスタライザーが画素ごとに計算します。図の例（$w=(0.2,0.3,0.5)$）では、頂点 2 の色が半分を占めます。

### 拡散ではあまり困らない理由

ランバートの拡散 $\max(0,\mathbf{N}\cdot\mathbf{L})$ は、法線 $\mathbf{N}$ の線形関数です。そのため、頂点の拡散の色を補間した結果は法線を補間してから内積を取った結果とほぼ一致します。違いが出るのは$\max(0,\cdot)$ で負の値を 0 に切る場所と、補間した法線の長さが 1 でなくなる分だけです。ゆるやかに変わる拡散光はグーローで十分に見えます。

問題が出るのは$\cos(s)^n$ のように法線に対して非線形で、変化の急な項です。

## フォンシェーディング

法線のほうを補間する方式は論文では次のように書かれています。辺の上の点の法線は両端の頂点の法線から、$N_t = t\,N_1 + (1-t)\,N_0$（$t$ は 0 から 1）で求めます。面の中の点は走査線との交点の法線をさらに線形補間します。三角形の中ではグーローと同じ重みで、次のようになります。

$$
\mathbf{N}(P) = \frac{w_0\,\mathbf{N}_0 + w_1\,\mathbf{N}_1 + w_2\,\mathbf{N}_2}{\lVert w_0\,\mathbf{N}_0 + w_1\,\mathbf{N}_1 + w_2\,\mathbf{N}_2 \rVert}
$$

分母は補間した結果を長さ 1 に戻すための正規化です。論文は補間の結果が単位ベクトルにならないので、ハードウェアで実現するには「正規化」の回路が要ると書いています。

補間すると長さが縮む理由は向きの違う 2 つの単位ベクトルの平均が、2 つの中間の向きを向いて長さが 1 より短くなるからです。たとえば、2 つの法線がハイライトの向き H から ±20° ずれているとします。2 つの平均の長さは $\cos20^\circ\approx0.94$ です。正規化せずに使うと$\mathbf{N}\cdot\mathbf{H}=0.94$ になり、ハイライトの $\mathbf{N}\cdot\mathbf{H}$ が 1 に届きません。

画素ごとに光の式を評価するので、法線の向きの変化がそのまま明るさに出ます。ハイライトの位置と形は三角形の配置ではなく、曲面の形で決まります。論文はこの点が改善の核心で計算は重くなるが、ハイライトの精度が大きく上がると述べています。

## ハイライトが欠ける理由

<svg class="fig flow" viewBox="0 0 1000 350" role="img" aria-label="ハイライトの断面：グーローは頂点の位置に左右される"><defs><marker id="i3a" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" text-anchor="start" class="fig-title" style="font-size:13px;font-weight:700">表面に沿った断面で、スペキュラの明るさを比べる（ハイライトは 0° の位置。指数 32）</text><text x="20" y="46" text-anchor="start" style="font-size:12px;font-weight:700">頂点が -15° と +15°：ハイライトが辺の真ん中にある</text><rect x="60" y="60" width="380" height="190" fill="none" stroke="currentColor" stroke-opacity="0.5"/><line x1="60.0" y1="60" x2="60.0" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="60.0" y="266" text-anchor="middle" style="font-size:11px">-60°</text><line x1="155.0" y1="60" x2="155.0" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="155.0" y="266" text-anchor="middle" style="font-size:11px">-30°</text><line x1="250.0" y1="60" x2="250.0" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="250.0" y="266" text-anchor="middle" style="font-size:11px">0°</text><line x1="345.0" y1="60" x2="345.0" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="345.0" y="266" text-anchor="middle" style="font-size:11px">30°</text><line x1="440.0" y1="60" x2="440.0" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="440.0" y="266" text-anchor="middle" style="font-size:11px">60°</text><line x1="60" y1="250" x2="440" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="54" y="254" text-anchor="end" style="font-size:11px">0</text><line x1="60" y1="155.0" x2="440" y2="155.0" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="54" y="159.0" text-anchor="end" style="font-size:11px">0.5</text><line x1="60" y1="60" x2="440" y2="60" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="54" y="64" text-anchor="end" style="font-size:11px">1</text><polyline points="60.0,250.0 61.6,250.0 63.2,250.0 64.8,250.0 66.3,250.0 67.9,250.0 69.5,250.0 71.1,250.0 72.7,250.0 74.2,250.0 75.8,250.0 77.4,250.0 79.0,250.0 80.6,250.0 82.2,250.0 83.8,250.0 85.3,250.0 86.9,250.0 88.5,250.0 90.1,250.0 91.7,250.0 93.2,250.0 94.8,250.0 96.4,250.0 98.0,250.0 99.6,250.0 101.2,250.0 102.8,250.0 104.3,250.0 105.9,250.0 107.5,250.0 109.1,250.0 110.7,250.0 112.2,250.0 113.8,250.0 115.4,250.0 117.0,250.0 118.6,250.0 120.2,250.0 121.8,250.0 123.3,250.0 124.9,250.0 126.5,249.9 128.1,249.9 129.7,249.9 131.2,249.9 132.8,249.9 134.4,249.8 136.0,249.8 137.6,249.7 139.2,249.7 140.8,249.6 142.3,249.5 143.9,249.4 145.5,249.3 147.1,249.2 148.7,249.0 150.2,248.8 151.8,248.6 153.4,248.4 155.0,248.1 156.6,247.8 158.2,247.4 159.8,247.0 161.3,246.5 162.9,245.9 164.5,245.3 166.1,244.6 167.7,243.8 169.2,242.8 170.8,241.8 172.4,240.7 174.0,239.5 175.6,238.1 177.2,236.6 178.8,234.9 180.3,233.1 181.9,231.1 183.5,228.9 185.1,226.6 186.7,224.0 188.2,221.3 189.8,218.4 191.4,215.2 193.0,211.9 194.6,208.3 196.2,204.5 197.8,200.5 199.3,196.3 200.9,191.9 202.5,187.3 204.1,182.6 205.7,177.6 207.2,172.5 208.8,167.2 210.4,161.8 212.0,156.3 213.6,150.7 215.2,145.0 216.8,139.3 218.3,133.6 219.9,127.9 221.5,122.2 223.1,116.6 224.7,111.1 226.2,105.7 227.8,100.5 229.4,95.4 231.0,90.6 232.6,86.1 234.2,81.8 235.8,77.9 237.3,74.3 238.9,71.0 240.5,68.2 242.1,65.7 243.7,63.7 245.2,62.1 246.8,60.9 248.4,60.2 250.0,60.0 251.6,60.2 253.2,60.9 254.7,62.1 256.3,63.7 257.9,65.7 259.5,68.2 261.1,71.0 262.7,74.3 264.2,77.9 265.8,81.8 267.4,86.1 269.0,90.6 270.6,95.4 272.2,100.5 273.8,105.7 275.3,111.1 276.9,116.6 278.5,122.2 280.1,127.9 281.7,133.6 283.2,139.3 284.8,145.0 286.4,150.7 288.0,156.3 289.6,161.8 291.2,167.2 292.8,172.5 294.3,177.6 295.9,182.6 297.5,187.3 299.1,191.9 300.7,196.3 302.2,200.5 303.8,204.5 305.4,208.3 307.0,211.9 308.6,215.2 310.2,218.4 311.8,221.3 313.3,224.0 314.9,226.6 316.5,228.9 318.1,231.1 319.7,233.1 321.2,234.9 322.8,236.6 324.4,238.1 326.0,239.5 327.6,240.7 329.2,241.8 330.8,242.8 332.3,243.8 333.9,244.6 335.5,245.3 337.1,245.9 338.7,246.5 340.2,247.0 341.8,247.4 343.4,247.8 345.0,248.1 346.6,248.4 348.2,248.6 349.8,248.8 351.3,249.0 352.9,249.2 354.5,249.3 356.1,249.4 357.7,249.5 359.2,249.6 360.8,249.7 362.4,249.7 364.0,249.8 365.6,249.8 367.2,249.9 368.8,249.9 370.3,249.9 371.9,249.9 373.5,249.9 375.1,250.0 376.7,250.0 378.2,250.0 379.8,250.0 381.4,250.0 383.0,250.0 384.6,250.0 386.2,250.0 387.8,250.0 389.3,250.0 390.9,250.0 392.5,250.0 394.1,250.0 395.7,250.0 397.2,250.0 398.8,250.0 400.4,250.0 402.0,250.0 403.6,250.0 405.2,250.0 406.8,250.0 408.3,250.0 409.9,250.0 411.5,250.0 413.1,250.0 414.7,250.0 416.2,250.0 417.8,250.0 419.4,250.0 421.0,250.0 422.6,250.0 424.2,250.0 425.8,250.0 427.3,250.0 428.9,250.0 430.5,250.0 432.1,250.0 433.7,250.0 435.2,250.0 436.8,250.0 438.4,250.0 440.0,250.0" fill="none" stroke="#2ea043" stroke-width="3"/><polyline points="107.5,250.0 202.5,187.3 297.5,187.3 392.5,250.0" fill="none" stroke="#e5484d" stroke-width="3" stroke-dasharray="7 4"/><circle cx="107.5" cy="249.99710083007812" r="4" fill="#e5484d" stroke="#e5484d" stroke-width="2"/><circle cx="202.5" cy="187.34517803881312" r="4" fill="#e5484d" stroke="#e5484d" stroke-width="2"/><circle cx="297.5" cy="187.34517803881312" r="4" fill="#e5484d" stroke="#e5484d" stroke-width="2"/><circle cx="392.5" cy="249.99710083007812" r="4" fill="#e5484d" stroke="#e5484d" stroke-width="2"/><text x="60" y="286" text-anchor="start" style="font-size:11px">横軸：面の上の位置（法線の角度）。丸は頂点</text><text x="258.0" y="181.3" text-anchor="start" style="font-size:12px;font-weight:700;fill:#e5484d">グーロー 0.33</text><text x="262.0" y="74" text-anchor="start" style="font-size:12px;font-weight:700;fill:#2ea043">フォン 1.00</text><text x="560" y="46" text-anchor="start" style="font-size:12px;font-weight:700">頂点が 0°：ハイライトが頂点にある</text><rect x="600" y="60" width="380" height="190" fill="none" stroke="currentColor" stroke-opacity="0.5"/><line x1="600.0" y1="60" x2="600.0" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="600.0" y="266" text-anchor="middle" style="font-size:11px">-60°</text><line x1="695.0" y1="60" x2="695.0" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="695.0" y="266" text-anchor="middle" style="font-size:11px">-30°</text><line x1="790.0" y1="60" x2="790.0" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="790.0" y="266" text-anchor="middle" style="font-size:11px">0°</text><line x1="885.0" y1="60" x2="885.0" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="885.0" y="266" text-anchor="middle" style="font-size:11px">30°</text><line x1="980.0" y1="60" x2="980.0" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="980.0" y="266" text-anchor="middle" style="font-size:11px">60°</text><line x1="600" y1="250" x2="980" y2="250" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="594" y="254" text-anchor="end" style="font-size:11px">0</text><line x1="600" y1="155.0" x2="980" y2="155.0" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="594" y="159.0" text-anchor="end" style="font-size:11px">0.5</text><line x1="600" y1="60" x2="980" y2="60" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="594" y="64" text-anchor="end" style="font-size:11px">1</text><polyline points="600.0,250.0 601.6,250.0 603.2,250.0 604.8,250.0 606.3,250.0 607.9,250.0 609.5,250.0 611.1,250.0 612.7,250.0 614.2,250.0 615.8,250.0 617.4,250.0 619.0,250.0 620.6,250.0 622.2,250.0 623.8,250.0 625.3,250.0 626.9,250.0 628.5,250.0 630.1,250.0 631.7,250.0 633.2,250.0 634.8,250.0 636.4,250.0 638.0,250.0 639.6,250.0 641.2,250.0 642.8,250.0 644.3,250.0 645.9,250.0 647.5,250.0 649.1,250.0 650.7,250.0 652.2,250.0 653.8,250.0 655.4,250.0 657.0,250.0 658.6,250.0 660.2,250.0 661.8,250.0 663.3,250.0 664.9,250.0 666.5,249.9 668.1,249.9 669.7,249.9 671.2,249.9 672.8,249.9 674.4,249.8 676.0,249.8 677.6,249.7 679.2,249.7 680.8,249.6 682.3,249.5 683.9,249.4 685.5,249.3 687.1,249.2 688.7,249.0 690.2,248.8 691.8,248.6 693.4,248.4 695.0,248.1 696.6,247.8 698.2,247.4 699.8,247.0 701.3,246.5 702.9,245.9 704.5,245.3 706.1,244.6 707.7,243.8 709.2,242.8 710.8,241.8 712.4,240.7 714.0,239.5 715.6,238.1 717.2,236.6 718.8,234.9 720.3,233.1 721.9,231.1 723.5,228.9 725.1,226.6 726.7,224.0 728.2,221.3 729.8,218.4 731.4,215.2 733.0,211.9 734.6,208.3 736.2,204.5 737.8,200.5 739.3,196.3 740.9,191.9 742.5,187.3 744.1,182.6 745.7,177.6 747.2,172.5 748.8,167.2 750.4,161.8 752.0,156.3 753.6,150.7 755.2,145.0 756.8,139.3 758.3,133.6 759.9,127.9 761.5,122.2 763.1,116.6 764.7,111.1 766.2,105.7 767.8,100.5 769.4,95.4 771.0,90.6 772.6,86.1 774.2,81.8 775.8,77.9 777.3,74.3 778.9,71.0 780.5,68.2 782.1,65.7 783.7,63.7 785.2,62.1 786.8,60.9 788.4,60.2 790.0,60.0 791.6,60.2 793.2,60.9 794.8,62.1 796.3,63.7 797.9,65.7 799.5,68.2 801.1,71.0 802.7,74.3 804.2,77.9 805.8,81.8 807.4,86.1 809.0,90.6 810.6,95.4 812.2,100.5 813.8,105.7 815.3,111.1 816.9,116.6 818.5,122.2 820.1,127.9 821.7,133.6 823.2,139.3 824.8,145.0 826.4,150.7 828.0,156.3 829.6,161.8 831.2,167.2 832.8,172.5 834.3,177.6 835.9,182.6 837.5,187.3 839.1,191.9 840.7,196.3 842.2,200.5 843.8,204.5 845.4,208.3 847.0,211.9 848.6,215.2 850.2,218.4 851.8,221.3 853.3,224.0 854.9,226.6 856.5,228.9 858.1,231.1 859.7,233.1 861.2,234.9 862.8,236.6 864.4,238.1 866.0,239.5 867.6,240.7 869.2,241.8 870.8,242.8 872.3,243.8 873.9,244.6 875.5,245.3 877.1,245.9 878.7,246.5 880.2,247.0 881.8,247.4 883.4,247.8 885.0,248.1 886.6,248.4 888.2,248.6 889.8,248.8 891.3,249.0 892.9,249.2 894.5,249.3 896.1,249.4 897.7,249.5 899.2,249.6 900.8,249.7 902.4,249.7 904.0,249.8 905.6,249.8 907.2,249.9 908.8,249.9 910.3,249.9 911.9,249.9 913.5,249.9 915.1,250.0 916.7,250.0 918.2,250.0 919.8,250.0 921.4,250.0 923.0,250.0 924.6,250.0 926.2,250.0 927.8,250.0 929.3,250.0 930.9,250.0 932.5,250.0 934.1,250.0 935.7,250.0 937.2,250.0 938.8,250.0 940.4,250.0 942.0,250.0 943.6,250.0 945.2,250.0 946.8,250.0 948.3,250.0 949.9,250.0 951.5,250.0 953.1,250.0 954.7,250.0 956.2,250.0 957.8,250.0 959.4,250.0 961.0,250.0 962.6,250.0 964.2,250.0 965.8,250.0 967.3,250.0 968.9,250.0 970.5,250.0 972.1,250.0 973.7,250.0 975.2,250.0 976.8,250.0 978.4,250.0 980.0,250.0" fill="none" stroke="#2ea043" stroke-width="3"/><polyline points="600.0,250.0 695.0,248.1 790.0,60.0 885.0,248.1 980.0,250.0" fill="none" stroke="#e5484d" stroke-width="3" stroke-dasharray="7 4"/><circle cx="600.0" cy="249.99999995576218" r="4" fill="#e5484d" stroke="#e5484d" stroke-width="2"/><circle cx="695.0" cy="248.09570680605248" r="4" fill="#e5484d" stroke="#e5484d" stroke-width="2"/><circle cx="790.0" cy="60.0" r="4" fill="#e5484d" stroke="#e5484d" stroke-width="2"/><circle cx="885.0" cy="248.09570680605248" r="4" fill="#e5484d" stroke="#e5484d" stroke-width="2"/><circle cx="980.0" cy="249.99999995576218" r="4" fill="#e5484d" stroke="#e5484d" stroke-width="2"/><text x="600" y="286" text-anchor="start" style="font-size:11px">横軸：面の上の位置（法線の角度）。丸は頂点</text><text x="798.0" y="72" text-anchor="start" style="font-size:12px;font-weight:700">どちらも 1.00</text><text x="894.5" y="132.2" text-anchor="start" style="font-size:12px">15° の位置で</text><text x="894.5" y="148.2" text-anchor="start" style="font-size:12px;fill:#e5484d">グーロー 0.51</text><text x="894.5" y="164.2" text-anchor="start" style="font-size:12px;fill:#2ea043">フォン 0.33</text><text x="14" y="330" text-anchor="start" style="font-size:12px">赤の破線：グーロー（頂点の値を直線で結ぶ）。緑の実線：フォン（画素ごとに計算）。</text></svg>

指数 32 のハイライトで断面を比べた図です。左は頂点が $\pm15^\circ$ にあって、ハイライトの頂点（0°）が辺の真ん中に来る場合です。

- 頂点の値は $\cos^{32}15^\circ\approx0.33$ です。グーローは頂点の値を線で結ぶので、辺の真ん中でも 0.33 で、ハイライトが消えます。
- フォンは真ん中の法線を補間して正規化すると 0° の向きになり$\cos^{32}0^\circ=1.00$ です。

右は頂点が 0° に来た場合です。頂点の値は 1.00 でグーローでもハイライトが出ます。ただし裾は、隣の頂点（±30°）までの直線で、$15^\circ$ の位置で 0.51 です。フォンの 0.33 より広く緩く、三角形の形に引きずられます。

つまり、グーローのハイライトはモデルの回転や三角形の分割で、出たり消えたり形が変わったりします。論文が指摘した「ハイライトが物体の曲面ではなく、ポリゴンの配置と形に依存する」問題がこれです。論文は回転する物体でハイライトのある見た目と一様な色の見た目が、フレームごとに入れ替わるちらつきも挙げています。

三角形を細かくすればグーローでもハイライトは拾えます。ただし論文は、頂点を増やすとメモリと隠面処理の時間が増えると指摘しています。マッハバンドの影響も受けます。

### マッハバンド

グーローは色が連続になる代わりに色の変化の傾きが辺で不連続になります。傾きが急に変わる場所を人間の目は強調して、辺に沿って明るい筋・暗い筋に見えます。これがマッハバンドです。論文は頂点を増やしても画素の大きさになるまで消えないと述べています。

フォンも法線を線形補間するので、辺で傾きが不連続になる場合は残ります。論文はその効果はグーローよりずっと見えにくいと書いています。

### 数値で追う

2 つの頂点の法線がハイライトの向きから ±20° ずれている辺の真ん中の画素を考えます。指数は 32 とします。

1. 頂点のスペキュラは $\cos^{32}20^\circ\approx0.137$ です。
2. グーローは 2 つの頂点の値の平均なので、真ん中も 0.137 です。
3. フォンは 2 つの法線の平均（長さ 0.94）を正規化して、真ん中の法線を H と同じ向きにします。$\mathbf{N}\cdot\mathbf{H}=1$ で、スペキュラは 1.00 です。
4. 正規化を忘れると$\mathbf{N}\cdot\mathbf{H}=0.94$ で、$0.94^{32}\approx0.138$ です。グーローとほぼ同じ値になりハイライトが消えます。

同じ配置で ±30° なら頂点の値は $\cos^{32}30^\circ\approx0.010$ で、グーローは 0.010、フォンは 1.00 です。

## 頂点の法線をどう作るか

グーローもフォンも頂点に法線があることが前提です。Phong の論文は頂点の法線は Gouraud が述べた方法のどれかで近似できると書いています。Gouraud の方法の細部は原論文を読めていないので、ここでは扱いません。

モデリングツールやモデルの読み込みでは、頂点を共有する面の法線を平均する方法が、よく使われます（面の面積や角の大きさで重みを付ける流儀もあります）。滑らかな曲面ならこれで曲面の法線に近い向きが得られます。

角のある物体では平均が裏目に出ます。立方体の 1 つの角には 3 つの面（法線が $(1,0,0)$、$(0,1,0)$、$(0,0,1)$）が集まります。平均して正規化すると $(1,1,1)/\sqrt{3}\approx(0.577,0.577,0.577)$ で、どの面の法線ともなす角が約 54.7° です。光が $+Z$ の面の法線と同じ向きから来るならその面の明るさは本来 1.00 ですが、角の頂点では $\mathbf{N}\cdot\mathbf{L}=0.577$ になり、面の全体が角に向かって暗くなって丸く見えます。

硬い辺を残すには辺の位置で頂点を分けます。立方体なら 1 つの面に 4 頂点を割り当てて、6 面で 24 頂点にします。頂点は増えますが各面の中は同じ法線で、面と面の境目は不連続のまま保てます。

## 現在の GPU での実装

かつての固定機能パイプラインは頂点ごとにライティングを計算して色を補間する方式でした。プログラマブルなシェーダーでは頂点シェーダーとピクセルシェーダーを自分で書けるので、どの方式でも書けます。

- 頂点シェーダーは頂点ごとに 1 回実行されます。ここで光を計算すればグーローです。
- ラスタライザーは頂点シェーダーの出力を三角形の中で自動的に補間します（遠近を考慮した補間です）。補間される値は色でも法線でも位置でも `TEXCOORD` のようなセマンティクスに載せたものすべてです。
- ピクセルシェーダーは画素ごとに 1 回実行されます。ここで光を計算すればフォンです。

以下は 3 方式を同じ光の式（拡散 + Blinn-Phong のスペキュラ）で並べた、DirectX 11（Shader Model 5）の実装です。座標系は左手系・Y-up・行ベクトルです。光の式は 1 つの関数 `Shade` にまとめて、方式の違いが「どこで `Shade` を呼ぶか」だけになるようにします。

### 定数バッファ

```cpp
// HLSL の cbuffer と、並びと大きさを一致させる。float3 の後ろに float を 1 つ置くと 16 バイトに収まる。
struct TransformCB {
  Matrix world;
  Matrix world_inverse_transpose;   // world.Invert().Transpose()。法線用
  Matrix view_proj;
};

struct LightCB {
  Vector3 direction;     // 面から光源へ向かう向き（正規化して渡す）
  float pad0;
  Vector3 color;         // 光の色 × 強さ
  float pad1;
  Vector3 camera_position;
  float shininess;       // スペキュラの指数。8〜128 程度
};

struct MaterialCB {
  Vector3 albedo;
  float pad2;
  Vector3 specular_color;
  float pad3;
  Vector3 ambient_color;
  float pad4;
};
```

```hlsl
cbuffer Transform : register(b0) {
  row_major float4x4 world;
  row_major float4x4 world_inverse_transpose;  // 非一様スケールでも法線を面に垂直に保つ
  row_major float4x4 view_proj;
};

cbuffer Light : register(b1) {
  float3 light_direction;   // 面から光源へ向かう向き
  float pad0;
  float3 light_color;
  float pad1;
  float3 camera_position;   // ワールド座標。視線 V を作るのに使う
  float shininess;
};

cbuffer Material : register(b2) {
  float3 albedo;
  float pad2;
  float3 specular_color;
  float pad3;
  float3 ambient_color;
  float pad4;
};

struct VsInput {
  float3 position : POSITION;
  float3 normal : NORMAL;
};
```

### 光の式

```hlsl
// どの方式からも呼ぶ、共通の光の式。法線の長さは、中で 1 に戻す。
float3 Shade(float3 n, float3 world_position) {
  n = normalize(n);                                     // 補間で縮んだ長さを戻す
  float3 l = normalize(light_direction);
  float3 v = normalize(camera_position - world_position);
  float3 h = normalize(l + v);                          // ハーフベクトル（Blinn-Phong）

  float n_dot_l = saturate(dot(n, l));
  float n_dot_h = saturate(dot(n, h));
  float lit = (n_dot_l > 0.0f) ? 1.0f : 0.0f;           // 光が当たらない面にハイライトを出さない

  float3 diffuse = albedo * light_color * n_dot_l;
  float3 specular = specular_color * light_color * pow(n_dot_h, shininess) * lit;
  float3 ambient = albedo * ambient_color;
  return ambient + diffuse + specular;
}
```

`Shade` は Phong の論文の式（3）の拡散と鏡面の和に当たります。鏡面に $\cos(s)$（反射ベクトルと視線）ではなく $\mathbf{N}\cdot\mathbf{H}$ を使うのは、[法線とライティング](../../3d/lighting-normals.md)と同じ Blinn-Phong の形に揃えるためです。この関数を差し替えれば補間の方式を変えずに光の式だけを変えられます。

### フラット

```hlsl
struct FlatVsOutput {
  float4 position : SV_POSITION;
  float3 world_position : TEXCOORD0;
};

FlatVsOutput VsFlat(VsInput input) {
  FlatVsOutput output;
  float4 world_pos = mul(float4(input.position, 1.0f), world);
  output.position = mul(world_pos, view_proj);
  output.world_position = world_pos.xyz;     // 法線は渡さない。面の向きは画素側で求める
  return output;
}

float4 PsFlat(FlatVsOutput input) : SV_TARGET {
  // 画面の隣の画素との位置の差から、面の法線を求める（ddx と ddy）。
  // 左手系・画面の y は下向きが正なので、cross(ddx, ddy) がカメラ側を向く。
  float3 face_normal = normalize(cross(ddx(input.world_position), ddy(input.world_position)));
  return float4(Shade(face_normal, input.world_position), 1.0f);
}
```

頂点データに面の法線を持たなくても、ワールド座標の画面空間での微分（`ddx` と `ddy`）の外積で、面の向きが求まります。三角形の中ではこの向きが一定なので、三角形全体が 1 色になります。`ddx` と `ddy` は画素を 2×2 のまとまりで実行して、隣の画素との差を取る仕組みです。符号は左手系でカメラに向いた面の法線が $-\mathbf{Z}$ 側に出るように手で確かめました（実機で確かめた値ではありません）。

もう 1 つの方法は頂点シェーダーが出した色に `nointerpolation` を付けることです。補間をやめて 1 つの頂点（プロボーキング頂点）の値を三角形全体に使います。どの頂点が選ばれるかは API の規則で決まります。

### グーロー

```hlsl
struct GouraudVsOutput {
  float4 position : SV_POSITION;
  float3 color : COLOR0;                      // 頂点で計算した色を、そのまま補間する
};

GouraudVsOutput VsGouraud(VsInput input) {
  GouraudVsOutput output;
  float4 world_pos = mul(float4(input.position, 1.0f), world);
  float3 world_normal = mul(input.normal, (float3x3)world_inverse_transpose);
  output.position = mul(world_pos, view_proj);
  output.color = Shade(world_normal, world_pos.xyz);   // 光の式は、頂点シェーダーの中
  return output;
}

float4 PsGouraud(GouraudVsOutput input) : SV_TARGET {
  return float4(input.color, 1.0f);           // ピクセルシェーダーは、補間された色を出すだけ
}
```

グーローは `Shade` を頂点シェーダーで呼びます。ピクセルシェーダーは補間された色を出力するだけです。画素ごとの計算が軽く画面を埋める画素の数より頂点の数が少ないほど得をします。

### フォン

```hlsl
struct PhongVsOutput {
  float4 position : SV_POSITION;
  float3 world_position : TEXCOORD0;          // V を画素ごとに作るため、位置も補間する
  float3 normal : TEXCOORD1;                  // 補間のあいだに長さが 1 でなくなる
};

PhongVsOutput VsPhong(VsInput input) {
  PhongVsOutput output;
  float4 world_pos = mul(float4(input.position, 1.0f), world);
  output.position = mul(world_pos, view_proj);
  output.world_position = world_pos.xyz;
  output.normal = mul(input.normal, (float3x3)world_inverse_transpose);
  return output;
}

float4 PsPhong(PhongVsOutput input) : SV_TARGET {
  return float4(Shade(input.normal, input.world_position), 1.0f);   // 光の式は、画素ごと
}
```

フォンは頂点シェーダーで法線とワールド座標を渡すだけで、光の計算は `Shade` をピクセルシェーダーで呼びます。`Shade` の先頭で `normalize` するので補間で縮んだ法線の長さは 1 に戻ります。

この HLSL（定数バッファ・`Shade`・3 方式の頂点シェーダーとピクセルシェーダー）は、`fxc`（`vs_5_0` と `ps_5_0`）でコンパイルして、エラーと警告が出ないことを確かめました。実行して画面の見た目を確かめたわけではありません。C++ の構造体はコンパイルしていません。

### どれを使うか

現在のゲームではほとんどの光の計算をピクセルシェーダーで行います。法線マップを使うと法線は画素ごとにテクスチャから読むので、頂点で光を計算する余地がありません。

グーローの強みは計算が少ないことです。たとえば、1080p（約 207 万画素）の画面の 4 分の 1 を球が占めるなら約 52 万画素ですが、球が 2000 頂点ならグーローの光の計算は頂点側で 2000 回、フォンは画素側で約 52 万回で、およそ 260 倍の違いです。ただし、現在のハードウェアで光の式の計算が全体の時間のどれだけを占めるかは、実測しないと分かりません。

頂点の少ないモデルでゆるやかな拡散光だけならグーローでも見た目がほとんど変わりません。ハイライトや距離で減衰する点光源は頂点では足りません。たとえば、10 m 四方の床を 4 頂点で描いて、真ん中の 1 m 上に点光源を置くと各隅は光源から約 7.1 m です。$1/d^2$ の減衰は中央（$d=1$）が 1.00、隅が $1/51\approx0.02$ です。グーローは 4 隅の暗い色を補間するだけなので、光源の真下の明るい円が出ません。

## よくあるミス

??? failure "ハイライトが、辺の真ん中で消える・点滅する"
    グーローの特性です。ハイライトが頂点の間に入ると出なくなります。モデルを回転させると頂点に重なる瞬間だけ出ます。ピクセルシェーダーで光を計算する（フォン）か頂点を増やします。

??? failure "ピクセルシェーダーで正規化し忘れて、面の中央で暗くなる"
    補間した法線は頂点の向きが違うほど短くなります。±20° なら長さが 0.94 で、`pow` に入れるとハイライトが 0.14 倍に落ちます。`normalize` を `Shade` の先頭に入れます。

??? failure "球が、ごつごつした塊に見える"
    フラットの状態です。頂点法線を持たないか面ごとに法線を割り当てると、面の色が不連続になります。隣り合う面で頂点を共有して法線を平均します。

??? failure "立方体の辺が、丸くぼやける"
    頂点法線を平均した結果、角の頂点の法線が 3 つの面の中間を向いて、全体が丸いグラデーションになります。角のある物体は面ごとに頂点を分けて、それぞれの面の法線を持たせます。立方体なら 8 頂点ではなく 24 頂点（面ごとに 4 つ）になります。

??? failure "大きな床に点光源の円が出ない"
    頂点の少ない大きな面をグーローで描いています。光の式をピクセルシェーダーに移します。

## 参考資料

読めた資料:

- Bui Tuong Phong, "Illumination for Computer Generated Pictures", Communications of the ACM, Vol. 18, No. 6, pp. 311–317, 1975（DOI 10.1145/360825.360839）. 本文全体（7 ページ）を PDF から取り出して読みました。この中でフラット・Warnock・Newell らの方式・Gouraud の方式の説明、マッハバンド、法線の補間（式（2））、光の式（式（3））、結論（ハードウェアの実現の記述）を使いました。図は画像なので読んでいません。

読めなかった資料:

- Henri Gouraud, "Continuous Shading of Curved Surfaces", IEEE Transactions on Computers, C-20(6), pp. 623–629, 1971. 原論文は取得できず、読んでいません。このページでのグーローの説明は Phong の論文の説明（上の資料）と Wikipedia の記事（二次資料）にもとづきます。原論文が頂点の法線をどう求めるかの詳細は、このページでは解説していません。
- 現在の GPU での補間の遠近補正やプロボーキング頂点の詳細は、公式の仕様書を読んでいません。このページの記述は HLSL のコンパイル結果と一般的な実装の知識にもとづきます。

## これだけ覚える

!!! abstract "まとめ"
    - [x] フラットは面で 1 回、グーローは頂点で 1 回、フォンは画素で 1 回、光を計算する。グーローは色をフォンは法線を補間する
    - [x] 「Phong シェーディング」は補間の方式、「Phong 反射モデル」は光の式。別のもの
    - [x] 補間した法線は短くなるので、ピクセルシェーダーで `normalize` する

## 関連ページ

- [Lambert](lambert.md)
- [Half Lambert](half-lambert.md)
- [Phong](phong.md)
- [Blinn-Phong](blinn-phong.md)
- [Oren-Nayar](oren-nayar.md)
- [法線とライティング](../../3d/lighting-normals.md)
- [PBR（物理ベースレンダリング）](../../3d/pbr.md)
