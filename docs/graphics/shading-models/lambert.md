---
title: Lambert Diffuse
tags:
  - 描画
---

# Lambert Diffuse

球に色を 1 色だけ塗ってライトの計算を何もしないで描くとただの平らな円盤になります。丸いのか平らなのかが見ても分かりません。立体に見せる一番の手がかりは光に向いた面が明るく、背を向けた面が暗いという明暗です。この明暗を法線とライトの向きの内積だけで作るのが、ランバートの拡散反射（Lambert diffuse）です。式が短く 1 画素あたりの計算が軽いので、ゲームの拡散光の土台として今も使われています。このページではなぜ内積で明るさが決まるのかを光の広がりから確かめます。そのあと `1/π` が付く理由、数値での追い方、HLSL（DirectX 11）の完成形、間違えたときの症状を見ます。式だけを紹介した[法線とライティング](../../3d/lighting-normals.md)の深掘りです。

!!! tip "ポイント"
    - 明るさは法線 $\mathbf{N}$ とライトへの向き $\mathbf{L}$ の内積 $\mathbf{N}\cdot\mathbf{L}$（$=\cos\theta$）で決まります。
    - 斜めから来た光は面の上で $1/\cos\theta$ 倍に広がるので、単位面積あたりの明るさは $\cos\theta$ 倍に下がります。
    - 内積が負（光が裏から来る）なら 0 に切ります。切らないと光が負になって他の光を打ち消します。
    - 見る向き（視線）は式に出てきません。カメラを動かしても拡散の明るさは変わりません。
    - 反射率 $\rho$（albedo）は、$\pi$ で割ってから使います。割ると入った光より多くは返さない式になります。
    - $\mathbf{N}$ と $\mathbf{L}$ は、長さ 1 で同じ空間（ここではワールド空間）に置きます。

## 光が斜めに当たると暗くなる {#cosine-law}

懐中電灯を壁に斜めに向けると、光の円が楕円に伸びて薄暗くなります。光の量は変わっていません。同じ量の光が広い面積に散らばっただけです。

<svg class="fig flow" viewBox="0 0 720 320" role="img" aria-label="斜めから当たった光は、面の上で 1/cosθ 倍に広がる">
<defs><marker id="lmA" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14.0" y="22.0" text-anchor="start" style="font-size:14px;font-weight:700">同じ光の束も、斜めに当たると、広い面に薄く広がる</text>
<rect x="40" y="240" width="640" height="16" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/>
<polygon points="250,240 310.0,240 394.9,191.0 379.9,165.0" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<line x1="379.9" y1="165.0" x2="394.9" y2="191.0" stroke="#e5aa28" stroke-width="3"/>
<text x="409.4" y="182.0" text-anchor="start" style="font-size:12px;font-weight:600">光の束の幅 w</text>
<line x1="250.0" y1="270.0" x2="310.0" y2="270.0" stroke="#e5aa28" stroke-width="3"/>
<text x="280.0" y="290.0" text-anchor="middle" style="font-size:12px;font-weight:600">面の上では w / cosθ</text>
<line x1="250.0" y1="240.0" x2="250.0" y2="120.0" stroke="currentColor" stroke-width="2" marker-end="url(#lmA)"/>
<text x="240.0" y="116.0" text-anchor="end" style="font-size:14px;font-weight:700">N</text>
<line x1="250.0" y1="240.0" x2="345.3" y2="185.0" stroke="#4c8bf5" stroke-width="3" marker-end="url(#lmA)"/>
<text x="339.3" y="173.0" text-anchor="end" style="font-size:14px;font-weight:700">L</text>
<path d="M 250 180 A 60 60 0 0 1 302.0 210.0" fill="none" stroke="currentColor" stroke-width="1.5"/>
<text x="274.0" y="176.0" text-anchor="middle" style="font-size:14px;font-weight:700">θ</text>
<text x="470.0" y="60.0" text-anchor="start" style="font-size:12px;font-weight:400">θ = 0°　面の幅 w　明るさ 1</text>
<text x="470.0" y="82.0" text-anchor="start" style="font-size:12px;font-weight:400">θ = 60°　面の幅 2w　明るさ 0.5</text>
<text x="470.0" y="104.0" text-anchor="start" style="font-size:12px;font-weight:400">θ = 80°　面の幅 5.76w　明るさ 0.17</text>
<text x="470.0" y="126.0" text-anchor="start" style="font-size:12px;font-weight:400">θ = 90°　面の幅 無限　明るさ 0</text>
<text x="440.0" y="282.0" text-anchor="start" style="font-size:12px;font-weight:600">光の量は同じ。面積だけ 1/cosθ 倍。</text>
<text x="440.0" y="302.0" text-anchor="start" style="font-size:12px;font-weight:600">単位面積あたりは cosθ 倍の明るさ。</text>
</svg>

面に垂直な向きを $\mathbf{N}$、光へ向かう向きを $\mathbf{L}$、その間の角を $\theta$ とします。幅 $w$ の平行な光の束が、角度 $\theta$ で面に当たると、面の上では幅 $w/\cos\theta$ の範囲に広がります。光の総量が同じで面積が $1/\cos\theta$ 倍になるので、単位面積あたりの明るさは $\cos\theta$ 倍です。

角度で見るとこの変化は急です。$\theta=60^\circ$ なら面積は 2 倍で、明るさは 0.5 です。$80^\circ$ では面積が約 5.76 倍に伸びて、明るさは 0.17 まで落ちます。$90^\circ$ では光は面をかすめるだけで、面積は無限に伸び明るさは 0 です。

この「面が受ける光は $\cos\theta$ に比例する」という関係が、ランバートの余弦則です。ヨハン・ハインリヒ・ランベルトが、1760 年の『Photometria』で扱いました（出典は末尾）。

## 式 {#formula}

ランバートの拡散反射は次の式です。

$$
L_o = \frac{\rho}{\pi}\; E_\perp\; \max(0,\ \mathbf{N}\cdot\mathbf{L})
$$

式の記号を 1 つずつ説明します。添え字の $o$ は out（出る）の頭文字です。

- $L_o$: 面の 1 点から、カメラへ出ていく光の量です。この値が画素の色になります。RGB の成分ごとに計算します。
- $\rho$（ロー）: 反射率で、albedo（拡散色）とも呼びます。入ってきた光のうち何割を拡散して返すかを表します。範囲は 0〜1 で RGB の成分ごとに持ちます。0 なら全部吸収して真っ黒、1 なら全部返して真っ白です。
- $\pi$: 円周率です。半球に散らばった光を全部足すと 1 になるように割る数です（理由は後の節で書きます）。
- $E_\perp$: ライトの光に垂直な面が受ける明るさです。ライトの強さ（と色）を表します。0 以上の値で点光源なら距離で弱まります。
- $\mathbf{N}$: 面の法線です。面に垂直で長さ 1 のベクトルです。
- $\mathbf{L}$: 面からライトへ向かう向きです。長さ 1 のベクトルで光が進む向きとは逆です。
- $\mathbf{N}\cdot\mathbf{L}$: 内積です。両方の長さが 1 なので$\cos\theta$ に等しくなります。真正面（$\theta=0^\circ$）で 1、真横（$90^\circ$）で 0、裏側で負になります。
- $\max(0,\ \cdot)$: 負の値を 0 に切ります。

読み方は「出る光 ＝ 反射率 ÷ π × ライトの強さ × 面が光に向いている度合い」です。

### 視線が出てこない理由

式のどこにもカメラへの向き $\mathbf{V}$ がありません。ランバート面はどの向きから見ても同じ明るさ（放射輝度）に見える面と定義されます。表面が光をすべての向きに同じだけ散らすという仮定です。見る角度で明るさが変わらないので、カメラを回しても陰影は面に張りついたまま動きません。ツヤのあるハイライトがカメラについて動くのとは、対照的です。

### なぜ内積なのか

$\mathbf{N}$ と $\mathbf{L}$ の長さが 1 なら、内積は $\mathbf{N}\cdot\mathbf{L} = \lVert\mathbf{N}\rVert\,\lVert\mathbf{L}\rVert\cos\theta = \cos\theta$ です。角度を求めて $\cos$ を計算する代わりに成分の積の和（3 回の掛け算と 2 回の足し算）で済みます。この近道があるのは$\mathbf{N}$ と $\mathbf{L}$ を、長さ 1 で持つ約束だからです。長さが 1 でないと内積は $\cos\theta$ にならず明るさが長さの積の分だけずれます。

### なぜ max(0, …) で切るのか

光が面の裏から来るとき（$\theta>90^\circ$）、内積は負になります。裏から来た光は面を照らしません。負の明るさというものはないので、0 にします。切らないと 2 つの光を足したとき片方が負だともう片方の光を打ち消します。たとえば、表から 0.4、裏から $-0.5$ なら足して $-0.1$ になり色が負になります。HLSL では `saturate`（0〜1 に切る）か `max(0, x)` を使います。

<svg class="fig flow" viewBox="0 0 720 330" role="img" aria-label="明るさ ＝ max(0, cosθ)：90° を超えると 0 に切る">
<text x="14.0" y="22.0" text-anchor="start" style="font-size:14px;font-weight:700">明るさ ＝ max(0, cosθ)：90° を超えると 0 に切る</text>
<line x1="70.0" y1="60.0" x2="680.0" y2="60.0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 4"/>
<text x="62.0" y="64.0" text-anchor="end" style="font-size:11px;font-weight:400">1</text>
<line x1="70.0" y1="115.0" x2="680.0" y2="115.0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 4"/>
<text x="62.0" y="119.0" text-anchor="end" style="font-size:11px;font-weight:400">0.5</text>
<line x1="70.0" y1="170.0" x2="680.0" y2="170.0" stroke="#94a3b8" stroke-width="1"/>
<text x="62.0" y="174.0" text-anchor="end" style="font-size:11px;font-weight:400">0</text>
<line x1="70.0" y1="225.0" x2="680.0" y2="225.0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 4"/>
<text x="62.0" y="229.0" text-anchor="end" style="font-size:11px;font-weight:400">-0.5</text>
<line x1="70.0" y1="280.0" x2="680.0" y2="280.0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 4"/>
<text x="62.0" y="284.0" text-anchor="end" style="font-size:11px;font-weight:400">-1</text>
<line x1="70.0" y1="60.0" x2="70.0" y2="280.0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 4"/>
<text x="70.0" y="298.0" text-anchor="middle" style="font-size:11px;font-weight:400">0°</text>
<line x1="171.7" y1="60.0" x2="171.7" y2="280.0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 4"/>
<text x="171.7" y="298.0" text-anchor="middle" style="font-size:11px;font-weight:400">30°</text>
<line x1="273.3" y1="60.0" x2="273.3" y2="280.0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 4"/>
<text x="273.3" y="298.0" text-anchor="middle" style="font-size:11px;font-weight:400">60°</text>
<line x1="375.0" y1="60.0" x2="375.0" y2="280.0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 4"/>
<text x="375.0" y="298.0" text-anchor="middle" style="font-size:11px;font-weight:400">90°</text>
<line x1="476.7" y1="60.0" x2="476.7" y2="280.0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 4"/>
<text x="476.7" y="298.0" text-anchor="middle" style="font-size:11px;font-weight:400">120°</text>
<line x1="578.3" y1="60.0" x2="578.3" y2="280.0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 4"/>
<text x="578.3" y="298.0" text-anchor="middle" style="font-size:11px;font-weight:400">150°</text>
<line x1="680.0" y1="60.0" x2="680.0" y2="280.0" stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 4"/>
<text x="680.0" y="298.0" text-anchor="middle" style="font-size:11px;font-weight:400">180°</text>
<text x="375.0" y="318.0" text-anchor="middle" style="font-size:12px;font-weight:400">θ（法線とライトへの向きのなす角）</text>
<polyline points="70.0,60.0 76.8,60.1 83.6,60.3 90.3,60.6 97.1,61.1 103.9,61.7 110.7,62.4 117.4,63.3 124.2,64.3 131.0,65.4 137.8,66.6 144.6,68.0 151.3,69.5 158.1,71.1 164.9,72.9 171.7,74.7 178.4,76.7 185.2,78.8 192.0,81.0 198.8,83.3 205.6,85.7 212.3,88.3 219.1,90.9 225.9,93.6 232.7,96.4 239.4,99.3 246.2,102.3 253.0,105.3 259.8,108.5 266.6,111.7 273.3,115.0 280.1,118.4 286.9,121.8 293.7,125.3 300.4,128.8 307.2,132.4 314.0,136.0 320.8,139.7 327.6,143.4 334.3,147.1 341.1,150.9 347.9,154.7 354.7,158.5 361.4,162.3 368.2,166.2 375.0,170.0 381.8,173.8 388.6,177.7 395.3,181.5 402.1,185.3 408.9,189.1 415.7,192.9 422.4,196.6 429.2,200.3 436.0,204.0 442.8,207.6 449.6,211.2 456.3,214.7 463.1,218.2 469.9,221.6 476.7,225.0 483.4,228.3 490.2,231.5 497.0,234.7 503.8,237.7 510.6,240.7 517.3,243.6 524.1,246.4 530.9,249.1 537.7,251.7 544.4,254.3 551.2,256.7 558.0,259.0 564.8,261.2 571.6,263.3 578.3,265.3 585.1,267.1 591.9,268.9 598.7,270.5 605.4,272.0 612.2,273.4 619.0,274.6 625.8,275.7 632.6,276.7 639.3,277.6 646.1,278.3 652.9,278.9 659.7,279.4 666.4,279.7 673.2,279.9 680.0,280.0" fill="none" stroke="#94a3b8" stroke-width="2" stroke-dasharray="6 5"/>
<polyline points="70.0,60.0 76.8,60.1 83.6,60.3 90.3,60.6 97.1,61.1 103.9,61.7 110.7,62.4 117.4,63.3 124.2,64.3 131.0,65.4 137.8,66.6 144.6,68.0 151.3,69.5 158.1,71.1 164.9,72.9 171.7,74.7 178.4,76.7 185.2,78.8 192.0,81.0 198.8,83.3 205.6,85.7 212.3,88.3 219.1,90.9 225.9,93.6 232.7,96.4 239.4,99.3 246.2,102.3 253.0,105.3 259.8,108.5 266.6,111.7 273.3,115.0 280.1,118.4 286.9,121.8 293.7,125.3 300.4,128.8 307.2,132.4 314.0,136.0 320.8,139.7 327.6,143.4 334.3,147.1 341.1,150.9 347.9,154.7 354.7,158.5 361.4,162.3 368.2,166.2 375.0,170.0 381.8,170.0 388.6,170.0 395.3,170.0 402.1,170.0 408.9,170.0 415.7,170.0 422.4,170.0 429.2,170.0 436.0,170.0 442.8,170.0 449.6,170.0 456.3,170.0 463.1,170.0 469.9,170.0 476.7,170.0 483.4,170.0 490.2,170.0 497.0,170.0 503.8,170.0 510.6,170.0 517.3,170.0 524.1,170.0 530.9,170.0 537.7,170.0 544.4,170.0 551.2,170.0 558.0,170.0 564.8,170.0 571.6,170.0 578.3,170.0 585.1,170.0 591.9,170.0 598.7,170.0 605.4,170.0 612.2,170.0 619.0,170.0 625.8,170.0 632.6,170.0 639.3,170.0 646.1,170.0 652.9,170.0 659.7,170.0 666.4,170.0 673.2,170.0 680.0,170.0" fill="none" stroke="#4c8bf5" stroke-width="4"/>
<text x="480.7" y="217.0" text-anchor="start" style="font-size:11px;font-weight:400">負の値（切らないと光が「引ける」）</text>
<text x="476.7" y="160.0" text-anchor="middle" style="font-size:12px;font-weight:700">max(0, cosθ) = 0</text>
<circle cx="273.3" cy="115.0" r="5" fill="#e5aa28"/>
<text x="283.3" y="107.0" text-anchor="start" style="font-size:12px;font-weight:700">60° で 0.5</text>
<text x="103.9" y="52.0" text-anchor="start" style="font-size:12px;font-weight:700">0° で 1</text>
<text x="408.9" y="76.5" text-anchor="start" style="font-size:11px;font-weight:400">点線：cosθ そのまま　青：max(0, cosθ)</text>
</svg>

### なぜ π で割るのか

$\rho$ は「入った光のうち返す割合」です。1 のとき入った光を全部返す式になっていてほしいので、$\pi$ で割ります。式の形で確かめます。ランバート面は出ていく向きによらず反射の割合が一定です。その値を $f$ とおきます。ある面に真上から単位量の光が入るとします。出ていく光の合計は半球のすべての向きに$f\cos\theta$ を足した値になります。

$$
\int_{\Omega} f\,\cos\theta\; d\omega
= f\int_0^{2\pi}\!\!\int_0^{\pi/2} \cos\theta\,\sin\theta\; d\theta\, d\phi
= f \cdot 2\pi \cdot \frac{1}{2} = f\,\pi
$$

$\Omega$ は面の上側の半球、$d\omega$ は向きを細かく刻んだ 1 つ分の広がり（立体角）、$\phi$ は半球を水平に回る角です。$\sin\theta$ は$\theta$ が大きいほど半球の輪が長くなる分を補います。結果は $f\pi$ なので、これを $\rho$ に等しくするには、$f=\rho/\pi$ とします。式の $\rho/\pi$ はこの $f$ です。

つまり、$\rho=1$ なら入った光をちょうど全部返し、$\rho<1$ ならその割合だけ返します。物理ベースの教科書 *Physically Based Rendering*（第 4 版）の拡散反射の節も、同じ $R/\pi$ の形を使い$R$ が 0〜1 の反射率であり半球で積分すると $R$ に戻る、と説明しています（出典は末尾）。

ゲームの実装ではこの $1/\pi$ をライト側の強さに含める流儀もあります（ライトの値を $\pi$ 倍して持っておく）。どちらでもかまいませんがどちらか 1 か所だけにします。両方に入れると 1/π 倍に暗くなりどちらにも入れないと $\pi$ 倍に明るくなります。このページのコードはシェーダー側で $\pi$ で割ります。

### 数値で追う

$\rho=0.8$、$E_\perp=3.0$ の面を考えます。$f=0.8/\pi\approx0.2546$ なので、$f\,E_\perp\approx0.7639$ です。これに $\max(0,\cos\theta)$ を掛けます。

- $\theta=0^\circ$（$\cos=1$）: $0.7639\times1=0.764$
- $\theta=30^\circ$（$\cos=0.866$）: $0.7639\times0.866\approx0.662$
- $\theta=60^\circ$（$\cos=0.5$）: $0.7639\times0.5\approx0.382$
- $\theta=80^\circ$（$\cos=0.174$）: $0.7639\times0.174\approx0.133$
- $\theta=90^\circ$（$\cos=0$）: $0$
- $\theta=120^\circ$（$\cos=-0.5$）: 切って $0$（切らなければ $-0.382$）

$60^\circ$ の値 0.38 は、[PBR](../../3d/pbr.md) のページの数値例と同じです。真上から真横へ向かうと明るさが 0.76 から 0 へ$\cos\theta$ の形で下がります。$30^\circ$ ずれても 13% しか暗くならないのに、$60^\circ$ から $80^\circ$ では 0.38 から 0.13 へ、3 分の 1 まで落ちます。

色は RGB の成分ごとに独立です。albedo が $(0.8,\,0.4,\,0.2)$ の面を$\theta=60^\circ$ で同じ光が照らすと、成分ごとに $\rho/\pi\times3\times0.5$ を計算して、$(0.382,\,0.191,\,0.096)$ になります。比は albedo と同じ 4 : 2 : 1 のままで、明るさだけが変わります。

球に当てはめます。カメラが $+Z$ を向く左手系で、ライトへの向きを $\mathbf{L}=(0.5,\,0.5,\,-0.707)$（右上の手前）とします。手前を向く点の法線は $(0,0,-1)$ で、内積は 0.707 です。右の縁は $(1,0,0)$ で 0.5、左の縁は $(-1,0,0)$ で $-0.5$ なので、切って 0 です。球の左側が真っ黒になるのはこのためです。

<svg class="fig flow" viewBox="0 0 720 260" role="img" aria-label="Lambert で照らした球の明暗の分布">
<defs><marker id="lmS" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14.0" y="22.0" text-anchor="start" style="font-size:14px;font-weight:700">球の明暗：ライトに向く側が明るく、横で暗くなり、裏側は真っ黒</text>
<g transform="translate(40,60)"><g shape-rendering="crispEdges"><rect x="54" y="0" width="6" height="6" fill="rgb(188,188,188)"/><rect x="60" y="0" width="6" height="6" fill="rgb(202,202,202)"/><rect x="66" y="0" width="6" height="6" fill="rgb(211,211,211)"/><rect x="72" y="0" width="6" height="6" fill="rgb(217,217,217)"/><rect x="78" y="0" width="6" height="6" fill="rgb(220,220,220)"/><rect x="84" y="0" width="6" height="6" fill="rgb(220,220,220)"/><rect x="36" y="6" width="6" height="6" fill="rgb(152,152,152)"/><rect x="42" y="6" width="6" height="6" fill="rgb(180,180,180)"/><rect x="48" y="6" width="6" height="6" fill="rgb(197,197,197)"/><rect x="54" y="6" width="6" height="6" fill="rgb(209,209,209)"/><rect x="60" y="6" width="6" height="6" fill="rgb(218,218,218)"/><rect x="66" y="6" width="6" height="6" fill="rgb(225,225,225)"/><rect x="72" y="6" width="6" height="6" fill="rgb(230,230,230)"/><rect x="78" y="6" width="6" height="6" fill="rgb(234,234,234)"/><rect x="84" y="6" width="6" height="6" fill="rgb(237,237,237)"/><rect x="90" y="6" width="6" height="6" fill="rgb(238,238,238)"/><rect x="96" y="6" width="6" height="6" fill="rgb(236,236,236)"/><rect x="102" y="6" width="6" height="6" fill="rgb(227,227,227)"/><rect x="30" y="12" width="6" height="6" fill="rgb(153,153,153)"/><rect x="36" y="12" width="6" height="6" fill="rgb(178,178,178)"/><rect x="42" y="12" width="6" height="6" fill="rgb(194,194,194)"/><rect x="48" y="12" width="6" height="6" fill="rgb(207,207,207)"/><rect x="54" y="12" width="6" height="6" fill="rgb(217,217,217)"/><rect x="60" y="12" width="6" height="6" fill="rgb(225,225,225)"/><rect x="66" y="12" width="6" height="6" fill="rgb(231,231,231)"/><rect x="72" y="12" width="6" height="6" fill="rgb(237,237,237)"/><rect x="78" y="12" width="6" height="6" fill="rgb(241,241,241)"/><rect x="84" y="12" width="6" height="6" fill="rgb(244,244,244)"/><rect x="90" y="12" width="6" height="6" fill="rgb(246,246,246)"/><rect x="96" y="12" width="6" height="6" fill="rgb(246,246,246)"/><rect x="102" y="12" width="6" height="6" fill="rgb(244,244,244)"/><rect x="108" y="12" width="6" height="6" fill="rgb(239,239,239)"/><rect x="24" y="18" width="6" height="6" fill="rgb(141,141,141)"/><rect x="30" y="18" width="6" height="6" fill="rgb(169,169,169)"/><rect x="36" y="18" width="6" height="6" fill="rgb(187,187,187)"/><rect x="42" y="18" width="6" height="6" fill="rgb(201,201,201)"/><rect x="48" y="18" width="6" height="6" fill="rgb(212,212,212)"/><rect x="54" y="18" width="6" height="6" fill="rgb(221,221,221)"/><rect x="60" y="18" width="6" height="6" fill="rgb(228,228,228)"/><rect x="66" y="18" width="6" height="6" fill="rgb(234,234,234)"/><rect x="72" y="18" width="6" height="6" fill="rgb(240,240,240)"/><rect x="78" y="18" width="6" height="6" fill="rgb(244,244,244)"/><rect x="84" y="18" width="6" height="6" fill="rgb(247,247,247)"/><rect x="90" y="18" width="6" height="6" fill="rgb(250,250,250)"/><rect x="96" y="18" width="6" height="6" fill="rgb(251,251,251)"/><rect x="102" y="18" width="6" height="6" fill="rgb(251,251,251)"/><rect x="108" y="18" width="6" height="6" fill="rgb(249,249,249)"/><rect x="114" y="18" width="6" height="6" fill="rgb(243,243,243)"/><rect x="18" y="24" width="6" height="6" fill="rgb(120,120,120)"/><rect x="24" y="24" width="6" height="6" fill="rgb(154,154,154)"/><rect x="30" y="24" width="6" height="6" fill="rgb(175,175,175)"/><rect x="36" y="24" width="6" height="6" fill="rgb(191,191,191)"/><rect x="42" y="24" width="6" height="6" fill="rgb(204,204,204)"/><rect x="48" y="24" width="6" height="6" fill="rgb(214,214,214)"/><rect x="54" y="24" width="6" height="6" fill="rgb(222,222,222)"/><rect x="60" y="24" width="6" height="6" fill="rgb(230,230,230)"/><rect x="66" y="24" width="6" height="6" fill="rgb(236,236,236)"/><rect x="72" y="24" width="6" height="6" fill="rgb(241,241,241)"/><rect x="78" y="24" width="6" height="6" fill="rgb(245,245,245)"/><rect x="84" y="24" width="6" height="6" fill="rgb(249,249,249)"/><rect x="90" y="24" width="6" height="6" fill="rgb(252,252,252)"/><rect x="96" y="24" width="6" height="6" fill="rgb(253,253,253)"/><rect x="102" y="24" width="6" height="6" fill="rgb(254,254,254)"/><rect x="108" y="24" width="6" height="6" fill="rgb(253,253,253)"/><rect x="114" y="24" width="6" height="6" fill="rgb(250,250,250)"/><rect x="120" y="24" width="6" height="6" fill="rgb(243,243,243)"/><rect x="12" y="30" width="6" height="6" fill="rgb(78,78,78)"/><rect x="18" y="30" width="6" height="6" fill="rgb(132,132,132)"/><rect x="24" y="30" width="6" height="6" fill="rgb(159,159,159)"/><rect x="30" y="30" width="6" height="6" fill="rgb(178,178,178)"/><rect x="36" y="30" width="6" height="6" fill="rgb(193,193,193)"/><rect x="42" y="30" width="6" height="6" fill="rgb(204,204,204)"/><rect x="48" y="30" width="6" height="6" fill="rgb(214,214,214)"/><rect x="54" y="30" width="6" height="6" fill="rgb(223,223,223)"/><rect x="60" y="30" width="6" height="6" fill="rgb(230,230,230)"/><rect x="66" y="30" width="6" height="6" fill="rgb(236,236,236)"/><rect x="72" y="30" width="6" height="6" fill="rgb(241,241,241)"/><rect x="78" y="30" width="6" height="6" fill="rgb(246,246,246)"/><rect x="84" y="30" width="6" height="6" fill="rgb(249,249,249)"/><rect x="90" y="30" width="6" height="6" fill="rgb(252,252,252)"/><rect x="96" y="30" width="6" height="6" fill="rgb(254,254,254)"/><rect x="102" y="30" width="6" height="6" fill="rgb(255,255,255)"/><rect x="108" y="30" width="6" height="6" fill="rgb(255,255,255)"/><rect x="114" y="30" width="6" height="6" fill="rgb(253,253,253)"/><rect x="120" y="30" width="6" height="6" fill="rgb(249,249,249)"/><rect x="126" y="30" width="6" height="6" fill="rgb(239,239,239)"/><rect x="6" y="36" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="36" width="6" height="6" fill="rgb(97,97,97)"/><rect x="18" y="36" width="6" height="6" fill="rgb(137,137,137)"/><rect x="24" y="36" width="6" height="6" fill="rgb(161,161,161)"/><rect x="30" y="36" width="6" height="6" fill="rgb(179,179,179)"/><rect x="36" y="36" width="6" height="6" fill="rgb(192,192,192)"/><rect x="42" y="36" width="6" height="6" fill="rgb(204,204,204)"/><rect x="48" y="36" width="6" height="6" fill="rgb(214,214,214)"/><rect x="54" y="36" width="6" height="6" fill="rgb(222,222,222)"/><rect x="60" y="36" width="6" height="6" fill="rgb(229,229,229)"/><rect x="66" y="36" width="6" height="6" fill="rgb(235,235,235)"/><rect x="72" y="36" width="6" height="6" fill="rgb(240,240,240)"/><rect x="78" y="36" width="6" height="6" fill="rgb(245,245,245)"/><rect x="84" y="36" width="6" height="6" fill="rgb(248,248,248)"/><rect x="90" y="36" width="6" height="6" fill="rgb(251,251,251)"/><rect x="96" y="36" width="6" height="6" fill="rgb(253,253,253)"/><rect x="102" y="36" width="6" height="6" fill="rgb(255,255,255)"/><rect x="108" y="36" width="6" height="6" fill="rgb(255,255,255)"/><rect x="114" y="36" width="6" height="6" fill="rgb(254,254,254)"/><rect x="120" y="36" width="6" height="6" fill="rgb(251,251,251)"/><rect x="126" y="36" width="6" height="6" fill="rgb(244,244,244)"/><rect x="132" y="36" width="6" height="6" fill="rgb(227,227,227)"/><rect x="6" y="42" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="42" width="6" height="6" fill="rgb(102,102,102)"/><rect x="18" y="42" width="6" height="6" fill="rgb(137,137,137)"/><rect x="24" y="42" width="6" height="6" fill="rgb(160,160,160)"/><rect x="30" y="42" width="6" height="6" fill="rgb(177,177,177)"/><rect x="36" y="42" width="6" height="6" fill="rgb(191,191,191)"/><rect x="42" y="42" width="6" height="6" fill="rgb(202,202,202)"/><rect x="48" y="42" width="6" height="6" fill="rgb(212,212,212)"/><rect x="54" y="42" width="6" height="6" fill="rgb(220,220,220)"/><rect x="60" y="42" width="6" height="6" fill="rgb(227,227,227)"/><rect x="66" y="42" width="6" height="6" fill="rgb(233,233,233)"/><rect x="72" y="42" width="6" height="6" fill="rgb(239,239,239)"/><rect x="78" y="42" width="6" height="6" fill="rgb(243,243,243)"/><rect x="84" y="42" width="6" height="6" fill="rgb(247,247,247)"/><rect x="90" y="42" width="6" height="6" fill="rgb(250,250,250)"/><rect x="96" y="42" width="6" height="6" fill="rgb(252,252,252)"/><rect x="102" y="42" width="6" height="6" fill="rgb(253,253,253)"/><rect x="108" y="42" width="6" height="6" fill="rgb(254,254,254)"/><rect x="114" y="42" width="6" height="6" fill="rgb(253,253,253)"/><rect x="120" y="42" width="6" height="6" fill="rgb(251,251,251)"/><rect x="126" y="42" width="6" height="6" fill="rgb(246,246,246)"/><rect x="132" y="42" width="6" height="6" fill="rgb(236,236,236)"/><rect x="6" y="48" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="48" width="6" height="6" fill="rgb(101,101,101)"/><rect x="18" y="48" width="6" height="6" fill="rgb(135,135,135)"/><rect x="24" y="48" width="6" height="6" fill="rgb(157,157,157)"/><rect x="30" y="48" width="6" height="6" fill="rgb(174,174,174)"/><rect x="36" y="48" width="6" height="6" fill="rgb(188,188,188)"/><rect x="42" y="48" width="6" height="6" fill="rgb(199,199,199)"/><rect x="48" y="48" width="6" height="6" fill="rgb(209,209,209)"/><rect x="54" y="48" width="6" height="6" fill="rgb(217,217,217)"/><rect x="60" y="48" width="6" height="6" fill="rgb(224,224,224)"/><rect x="66" y="48" width="6" height="6" fill="rgb(230,230,230)"/><rect x="72" y="48" width="6" height="6" fill="rgb(236,236,236)"/><rect x="78" y="48" width="6" height="6" fill="rgb(240,240,240)"/><rect x="84" y="48" width="6" height="6" fill="rgb(244,244,244)"/><rect x="90" y="48" width="6" height="6" fill="rgb(247,247,247)"/><rect x="96" y="48" width="6" height="6" fill="rgb(250,250,250)"/><rect x="102" y="48" width="6" height="6" fill="rgb(251,251,251)"/><rect x="108" y="48" width="6" height="6" fill="rgb(252,252,252)"/><rect x="114" y="48" width="6" height="6" fill="rgb(252,252,252)"/><rect x="120" y="48" width="6" height="6" fill="rgb(250,250,250)"/><rect x="126" y="48" width="6" height="6" fill="rgb(246,246,246)"/><rect x="132" y="48" width="6" height="6" fill="rgb(238,238,238)"/><rect x="0" y="54" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="54" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="54" width="6" height="6" fill="rgb(95,95,95)"/><rect x="18" y="54" width="6" height="6" fill="rgb(130,130,130)"/><rect x="24" y="54" width="6" height="6" fill="rgb(153,153,153)"/><rect x="30" y="54" width="6" height="6" fill="rgb(170,170,170)"/><rect x="36" y="54" width="6" height="6" fill="rgb(184,184,184)"/><rect x="42" y="54" width="6" height="6" fill="rgb(195,195,195)"/><rect x="48" y="54" width="6" height="6" fill="rgb(205,205,205)"/><rect x="54" y="54" width="6" height="6" fill="rgb(213,213,213)"/><rect x="60" y="54" width="6" height="6" fill="rgb(221,221,221)"/><rect x="66" y="54" width="6" height="6" fill="rgb(227,227,227)"/><rect x="72" y="54" width="6" height="6" fill="rgb(232,232,232)"/><rect x="78" y="54" width="6" height="6" fill="rgb(237,237,237)"/><rect x="84" y="54" width="6" height="6" fill="rgb(241,241,241)"/><rect x="90" y="54" width="6" height="6" fill="rgb(244,244,244)"/><rect x="96" y="54" width="6" height="6" fill="rgb(247,247,247)"/><rect x="102" y="54" width="6" height="6" fill="rgb(248,248,248)"/><rect x="108" y="54" width="6" height="6" fill="rgb(249,249,249)"/><rect x="114" y="54" width="6" height="6" fill="rgb(249,249,249)"/><rect x="120" y="54" width="6" height="6" fill="rgb(247,247,247)"/><rect x="126" y="54" width="6" height="6" fill="rgb(244,244,244)"/><rect x="132" y="54" width="6" height="6" fill="rgb(237,237,237)"/><rect x="138" y="54" width="6" height="6" fill="rgb(220,220,220)"/><rect x="0" y="60" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="60" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="60" width="6" height="6" fill="rgb(85,85,85)"/><rect x="18" y="60" width="6" height="6" fill="rgb(123,123,123)"/><rect x="24" y="60" width="6" height="6" fill="rgb(146,146,146)"/><rect x="30" y="60" width="6" height="6" fill="rgb(164,164,164)"/><rect x="36" y="60" width="6" height="6" fill="rgb(178,178,178)"/><rect x="42" y="60" width="6" height="6" fill="rgb(190,190,190)"/><rect x="48" y="60" width="6" height="6" fill="rgb(200,200,200)"/><rect x="54" y="60" width="6" height="6" fill="rgb(209,209,209)"/><rect x="60" y="60" width="6" height="6" fill="rgb(216,216,216)"/><rect x="66" y="60" width="6" height="6" fill="rgb(223,223,223)"/><rect x="72" y="60" width="6" height="6" fill="rgb(228,228,228)"/><rect x="78" y="60" width="6" height="6" fill="rgb(233,233,233)"/><rect x="84" y="60" width="6" height="6" fill="rgb(237,237,237)"/><rect x="90" y="60" width="6" height="6" fill="rgb(240,240,240)"/><rect x="96" y="60" width="6" height="6" fill="rgb(243,243,243)"/><rect x="102" y="60" width="6" height="6" fill="rgb(245,245,245)"/><rect x="108" y="60" width="6" height="6" fill="rgb(246,246,246)"/><rect x="114" y="60" width="6" height="6" fill="rgb(245,245,245)"/><rect x="120" y="60" width="6" height="6" fill="rgb(244,244,244)"/><rect x="126" y="60" width="6" height="6" fill="rgb(241,241,241)"/><rect x="132" y="60" width="6" height="6" fill="rgb(234,234,234)"/><rect x="138" y="60" width="6" height="6" fill="rgb(220,220,220)"/><rect x="0" y="66" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="66" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="66" width="6" height="6" fill="rgb(69,69,69)"/><rect x="18" y="66" width="6" height="6" fill="rgb(112,112,112)"/><rect x="24" y="66" width="6" height="6" fill="rgb(138,138,138)"/><rect x="30" y="66" width="6" height="6" fill="rgb(157,157,157)"/><rect x="36" y="66" width="6" height="6" fill="rgb(172,172,172)"/><rect x="42" y="66" width="6" height="6" fill="rgb(184,184,184)"/><rect x="48" y="66" width="6" height="6" fill="rgb(194,194,194)"/><rect x="54" y="66" width="6" height="6" fill="rgb(203,203,203)"/><rect x="60" y="66" width="6" height="6" fill="rgb(211,211,211)"/><rect x="66" y="66" width="6" height="6" fill="rgb(218,218,218)"/><rect x="72" y="66" width="6" height="6" fill="rgb(223,223,223)"/><rect x="78" y="66" width="6" height="6" fill="rgb(228,228,228)"/><rect x="84" y="66" width="6" height="6" fill="rgb(232,232,232)"/><rect x="90" y="66" width="6" height="6" fill="rgb(236,236,236)"/><rect x="96" y="66" width="6" height="6" fill="rgb(239,239,239)"/><rect x="102" y="66" width="6" height="6" fill="rgb(240,240,240)"/><rect x="108" y="66" width="6" height="6" fill="rgb(241,241,241)"/><rect x="114" y="66" width="6" height="6" fill="rgb(241,241,241)"/><rect x="120" y="66" width="6" height="6" fill="rgb(240,240,240)"/><rect x="126" y="66" width="6" height="6" fill="rgb(237,237,237)"/><rect x="132" y="66" width="6" height="6" fill="rgb(230,230,230)"/><rect x="138" y="66" width="6" height="6" fill="rgb(217,217,217)"/><rect x="0" y="72" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="72" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="72" width="6" height="6" fill="rgb(37,37,37)"/><rect x="18" y="72" width="6" height="6" fill="rgb(98,98,98)"/><rect x="24" y="72" width="6" height="6" fill="rgb(128,128,128)"/><rect x="30" y="72" width="6" height="6" fill="rgb(148,148,148)"/><rect x="36" y="72" width="6" height="6" fill="rgb(164,164,164)"/><rect x="42" y="72" width="6" height="6" fill="rgb(177,177,177)"/><rect x="48" y="72" width="6" height="6" fill="rgb(188,188,188)"/><rect x="54" y="72" width="6" height="6" fill="rgb(197,197,197)"/><rect x="60" y="72" width="6" height="6" fill="rgb(205,205,205)"/><rect x="66" y="72" width="6" height="6" fill="rgb(212,212,212)"/><rect x="72" y="72" width="6" height="6" fill="rgb(218,218,218)"/><rect x="78" y="72" width="6" height="6" fill="rgb(223,223,223)"/><rect x="84" y="72" width="6" height="6" fill="rgb(227,227,227)"/><rect x="90" y="72" width="6" height="6" fill="rgb(230,230,230)"/><rect x="96" y="72" width="6" height="6" fill="rgb(233,233,233)"/><rect x="102" y="72" width="6" height="6" fill="rgb(235,235,235)"/><rect x="108" y="72" width="6" height="6" fill="rgb(236,236,236)"/><rect x="114" y="72" width="6" height="6" fill="rgb(236,236,236)"/><rect x="120" y="72" width="6" height="6" fill="rgb(234,234,234)"/><rect x="126" y="72" width="6" height="6" fill="rgb(231,231,231)"/><rect x="132" y="72" width="6" height="6" fill="rgb(225,225,225)"/><rect x="138" y="72" width="6" height="6" fill="rgb(211,211,211)"/><rect x="0" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="78" width="6" height="6" fill="rgb(78,78,78)"/><rect x="24" y="78" width="6" height="6" fill="rgb(114,114,114)"/><rect x="30" y="78" width="6" height="6" fill="rgb(137,137,137)"/><rect x="36" y="78" width="6" height="6" fill="rgb(154,154,154)"/><rect x="42" y="78" width="6" height="6" fill="rgb(168,168,168)"/><rect x="48" y="78" width="6" height="6" fill="rgb(180,180,180)"/><rect x="54" y="78" width="6" height="6" fill="rgb(189,189,189)"/><rect x="60" y="78" width="6" height="6" fill="rgb(198,198,198)"/><rect x="66" y="78" width="6" height="6" fill="rgb(205,205,205)"/><rect x="72" y="78" width="6" height="6" fill="rgb(211,211,211)"/><rect x="78" y="78" width="6" height="6" fill="rgb(216,216,216)"/><rect x="84" y="78" width="6" height="6" fill="rgb(221,221,221)"/><rect x="90" y="78" width="6" height="6" fill="rgb(224,224,224)"/><rect x="96" y="78" width="6" height="6" fill="rgb(227,227,227)"/><rect x="102" y="78" width="6" height="6" fill="rgb(229,229,229)"/><rect x="108" y="78" width="6" height="6" fill="rgb(230,230,230)"/><rect x="114" y="78" width="6" height="6" fill="rgb(230,230,230)"/><rect x="120" y="78" width="6" height="6" fill="rgb(228,228,228)"/><rect x="126" y="78" width="6" height="6" fill="rgb(225,225,225)"/><rect x="132" y="78" width="6" height="6" fill="rgb(218,218,218)"/><rect x="138" y="78" width="6" height="6" fill="rgb(202,202,202)"/><rect x="0" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="84" width="6" height="6" fill="rgb(42,42,42)"/><rect x="24" y="84" width="6" height="6" fill="rgb(96,96,96)"/><rect x="30" y="84" width="6" height="6" fill="rgb(123,123,123)"/><rect x="36" y="84" width="6" height="6" fill="rgb(142,142,142)"/><rect x="42" y="84" width="6" height="6" fill="rgb(158,158,158)"/><rect x="48" y="84" width="6" height="6" fill="rgb(170,170,170)"/><rect x="54" y="84" width="6" height="6" fill="rgb(180,180,180)"/><rect x="60" y="84" width="6" height="6" fill="rgb(189,189,189)"/><rect x="66" y="84" width="6" height="6" fill="rgb(197,197,197)"/><rect x="72" y="84" width="6" height="6" fill="rgb(203,203,203)"/><rect x="78" y="84" width="6" height="6" fill="rgb(209,209,209)"/><rect x="84" y="84" width="6" height="6" fill="rgb(213,213,213)"/><rect x="90" y="84" width="6" height="6" fill="rgb(217,217,217)"/><rect x="96" y="84" width="6" height="6" fill="rgb(220,220,220)"/><rect x="102" y="84" width="6" height="6" fill="rgb(222,222,222)"/><rect x="108" y="84" width="6" height="6" fill="rgb(223,223,223)"/><rect x="114" y="84" width="6" height="6" fill="rgb(222,222,222)"/><rect x="120" y="84" width="6" height="6" fill="rgb(221,221,221)"/><rect x="126" y="84" width="6" height="6" fill="rgb(217,217,217)"/><rect x="132" y="84" width="6" height="6" fill="rgb(209,209,209)"/><rect x="138" y="84" width="6" height="6" fill="rgb(188,188,188)"/><rect x="6" y="90" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="90" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="90" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="90" width="6" height="6" fill="rgb(67,67,67)"/><rect x="30" y="90" width="6" height="6" fill="rgb(105,105,105)"/><rect x="36" y="90" width="6" height="6" fill="rgb(128,128,128)"/><rect x="42" y="90" width="6" height="6" fill="rgb(145,145,145)"/><rect x="48" y="90" width="6" height="6" fill="rgb(159,159,159)"/><rect x="54" y="90" width="6" height="6" fill="rgb(170,170,170)"/><rect x="60" y="90" width="6" height="6" fill="rgb(180,180,180)"/><rect x="66" y="90" width="6" height="6" fill="rgb(188,188,188)"/><rect x="72" y="90" width="6" height="6" fill="rgb(194,194,194)"/><rect x="78" y="90" width="6" height="6" fill="rgb(200,200,200)"/><rect x="84" y="90" width="6" height="6" fill="rgb(205,205,205)"/><rect x="90" y="90" width="6" height="6" fill="rgb(209,209,209)"/><rect x="96" y="90" width="6" height="6" fill="rgb(212,212,212)"/><rect x="102" y="90" width="6" height="6" fill="rgb(214,214,214)"/><rect x="108" y="90" width="6" height="6" fill="rgb(214,214,214)"/><rect x="114" y="90" width="6" height="6" fill="rgb(214,214,214)"/><rect x="120" y="90" width="6" height="6" fill="rgb(212,212,212)"/><rect x="126" y="90" width="6" height="6" fill="rgb(207,207,207)"/><rect x="132" y="90" width="6" height="6" fill="rgb(197,197,197)"/><rect x="6" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="96" width="6" height="6" fill="rgb(78,78,78)"/><rect x="36" y="96" width="6" height="6" fill="rgb(109,109,109)"/><rect x="42" y="96" width="6" height="6" fill="rgb(129,129,129)"/><rect x="48" y="96" width="6" height="6" fill="rgb(145,145,145)"/><rect x="54" y="96" width="6" height="6" fill="rgb(158,158,158)"/><rect x="60" y="96" width="6" height="6" fill="rgb(168,168,168)"/><rect x="66" y="96" width="6" height="6" fill="rgb(177,177,177)"/><rect x="72" y="96" width="6" height="6" fill="rgb(184,184,184)"/><rect x="78" y="96" width="6" height="6" fill="rgb(190,190,190)"/><rect x="84" y="96" width="6" height="6" fill="rgb(195,195,195)"/><rect x="90" y="96" width="6" height="6" fill="rgb(199,199,199)"/><rect x="96" y="96" width="6" height="6" fill="rgb(202,202,202)"/><rect x="102" y="96" width="6" height="6" fill="rgb(204,204,204)"/><rect x="108" y="96" width="6" height="6" fill="rgb(204,204,204)"/><rect x="114" y="96" width="6" height="6" fill="rgb(204,204,204)"/><rect x="120" y="96" width="6" height="6" fill="rgb(201,201,201)"/><rect x="126" y="96" width="6" height="6" fill="rgb(194,194,194)"/><rect x="132" y="96" width="6" height="6" fill="rgb(180,180,180)"/><rect x="6" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="102" width="6" height="6" fill="rgb(81,81,81)"/><rect x="42" y="102" width="6" height="6" fill="rgb(109,109,109)"/><rect x="48" y="102" width="6" height="6" fill="rgb(128,128,128)"/><rect x="54" y="102" width="6" height="6" fill="rgb(142,142,142)"/><rect x="60" y="102" width="6" height="6" fill="rgb(154,154,154)"/><rect x="66" y="102" width="6" height="6" fill="rgb(164,164,164)"/><rect x="72" y="102" width="6" height="6" fill="rgb(172,172,172)"/><rect x="78" y="102" width="6" height="6" fill="rgb(178,178,178)"/><rect x="84" y="102" width="6" height="6" fill="rgb(184,184,184)"/><rect x="90" y="102" width="6" height="6" fill="rgb(188,188,188)"/><rect x="96" y="102" width="6" height="6" fill="rgb(191,191,191)"/><rect x="102" y="102" width="6" height="6" fill="rgb(192,192,192)"/><rect x="108" y="102" width="6" height="6" fill="rgb(193,193,193)"/><rect x="114" y="102" width="6" height="6" fill="rgb(191,191,191)"/><rect x="120" y="102" width="6" height="6" fill="rgb(187,187,187)"/><rect x="126" y="102" width="6" height="6" fill="rgb(178,178,178)"/><rect x="132" y="102" width="6" height="6" fill="rgb(152,152,152)"/><rect x="12" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="108" width="6" height="6" fill="rgb(78,78,78)"/><rect x="48" y="108" width="6" height="6" fill="rgb(105,105,105)"/><rect x="54" y="108" width="6" height="6" fill="rgb(123,123,123)"/><rect x="60" y="108" width="6" height="6" fill="rgb(137,137,137)"/><rect x="66" y="108" width="6" height="6" fill="rgb(148,148,148)"/><rect x="72" y="108" width="6" height="6" fill="rgb(157,157,157)"/><rect x="78" y="108" width="6" height="6" fill="rgb(164,164,164)"/><rect x="84" y="108" width="6" height="6" fill="rgb(170,170,170)"/><rect x="90" y="108" width="6" height="6" fill="rgb(174,174,174)"/><rect x="96" y="108" width="6" height="6" fill="rgb(177,177,177)"/><rect x="102" y="108" width="6" height="6" fill="rgb(179,179,179)"/><rect x="108" y="108" width="6" height="6" fill="rgb(178,178,178)"/><rect x="114" y="108" width="6" height="6" fill="rgb(175,175,175)"/><rect x="120" y="108" width="6" height="6" fill="rgb(169,169,169)"/><rect x="126" y="108" width="6" height="6" fill="rgb(153,153,153)"/><rect x="18" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="114" width="6" height="6" fill="rgb(67,67,67)"/><rect x="54" y="114" width="6" height="6" fill="rgb(96,96,96)"/><rect x="60" y="114" width="6" height="6" fill="rgb(114,114,114)"/><rect x="66" y="114" width="6" height="6" fill="rgb(128,128,128)"/><rect x="72" y="114" width="6" height="6" fill="rgb(138,138,138)"/><rect x="78" y="114" width="6" height="6" fill="rgb(146,146,146)"/><rect x="84" y="114" width="6" height="6" fill="rgb(153,153,153)"/><rect x="90" y="114" width="6" height="6" fill="rgb(157,157,157)"/><rect x="96" y="114" width="6" height="6" fill="rgb(160,160,160)"/><rect x="102" y="114" width="6" height="6" fill="rgb(161,161,161)"/><rect x="108" y="114" width="6" height="6" fill="rgb(159,159,159)"/><rect x="114" y="114" width="6" height="6" fill="rgb(154,154,154)"/><rect x="120" y="114" width="6" height="6" fill="rgb(141,141,141)"/><rect x="24" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="120" width="6" height="6" fill="rgb(42,42,42)"/><rect x="60" y="120" width="6" height="6" fill="rgb(78,78,78)"/><rect x="66" y="120" width="6" height="6" fill="rgb(98,98,98)"/><rect x="72" y="120" width="6" height="6" fill="rgb(112,112,112)"/><rect x="78" y="120" width="6" height="6" fill="rgb(123,123,123)"/><rect x="84" y="120" width="6" height="6" fill="rgb(130,130,130)"/><rect x="90" y="120" width="6" height="6" fill="rgb(135,135,135)"/><rect x="96" y="120" width="6" height="6" fill="rgb(137,137,137)"/><rect x="102" y="120" width="6" height="6" fill="rgb(137,137,137)"/><rect x="108" y="120" width="6" height="6" fill="rgb(132,132,132)"/><rect x="114" y="120" width="6" height="6" fill="rgb(120,120,120)"/><rect x="30" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="60" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="66" y="126" width="6" height="6" fill="rgb(37,37,37)"/><rect x="72" y="126" width="6" height="6" fill="rgb(69,69,69)"/><rect x="78" y="126" width="6" height="6" fill="rgb(85,85,85)"/><rect x="84" y="126" width="6" height="6" fill="rgb(95,95,95)"/><rect x="90" y="126" width="6" height="6" fill="rgb(101,101,101)"/><rect x="96" y="126" width="6" height="6" fill="rgb(102,102,102)"/><rect x="102" y="126" width="6" height="6" fill="rgb(97,97,97)"/><rect x="108" y="126" width="6" height="6" fill="rgb(78,78,78)"/><rect x="36" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="60" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="66" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="72" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="78" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="84" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="90" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="96" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="102" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="138" width="6" height="6" fill="rgb(0,0,0)"/><rect x="60" y="138" width="6" height="6" fill="rgb(0,0,0)"/><rect x="66" y="138" width="6" height="6" fill="rgb(0,0,0)"/><rect x="72" y="138" width="6" height="6" fill="rgb(0,0,0)"/><rect x="78" y="138" width="6" height="6" fill="rgb(0,0,0)"/><rect x="84" y="138" width="6" height="6" fill="rgb(0,0,0)"/></g><circle cx="72" cy="72" r="72" fill="none" stroke="#94a3b8" stroke-width="1.5"/></g>
<text x="112.0" y="226.0" text-anchor="middle" style="font-size:12px;font-weight:600">Lambert（max(0, N·L)）</text>
<line x1="330.0" y1="100.0" x2="365.0" y2="65.0" stroke="#4c8bf5" stroke-width="3" marker-end="url(#lmS)"/>
<text x="330.0" y="118.0" text-anchor="start" style="font-size:12px;font-weight:600">L = (0.5, 0.5, −0.707)</text>
<text x="330.0" y="150.0" text-anchor="start" style="font-size:12px;font-weight:400">手前を向く点　N = (0, 0, −1)　N·L = 0.707</text>
<text x="330.0" y="172.0" text-anchor="start" style="font-size:12px;font-weight:400">右の縁　　　　N = (1, 0, 0)　　N·L = 0.5</text>
<text x="330.0" y="194.0" text-anchor="start" style="font-size:12px;font-weight:400">左の縁　　　　N = (−1, 0, 0)　N·L = −0.5 → 0</text>
<text x="330.0" y="222.0" text-anchor="start" style="font-size:11px;font-weight:400">画面は sRGB 表示用に、明るさを 1/2.2 乗して描いた。</text>
</svg>

## 完成形のコード

DirectX 11 で平行光 1 つと点光源 1 つ環境光をランバートで描くシェーダーを書きます。計算はすべてワールド空間で行い座標系は左手系・Y-up、ベクトルは行ベクトル（`v * M`）です。HLSL は Shader Model 5 です。

### 定数バッファ

```hlsl
// lambert.hlsl : Shader Model 5 / Direct3D 11
// 左手系・Y-up・行ベクトル（v * M）。計算はすべてワールド空間で行う。

static const float kPi = 3.14159265f;

// オブジェクトごとに変わる値（b0）。
cbuffer PerObject : register(b0) {
  row_major float4x4 world;        // モデル → ワールド
  row_major float4x4 world_inv_t;  // world の逆行列の転置（法線用）
  row_major float4x4 view_proj;    // ワールド → クリップ
};

// フレームごとに変わる値（b1）。float3 の後ろに float を置いて 16 バイトに詰める。
cbuffer PerFrame : register(b1) {
  float3 to_light;         // 面から光へ向かう向き（ワールド・長さ 1）
  float  light_intensity;  // 光に垂直な面が受ける明るさ（単位なし・リニア）
  float3 light_color;      // ライトの色（リニア RGB）
  float  point_intensity;  // 点光源の強さ（距離 1 の位置での明るさ）
  float3 point_pos;        // 点光源の位置（ワールド）
  float  pad0;
  float3 ambient_color;    // 環境光（リニア RGB。向きによらず一定）
  float  pad1;
};
```

`PerObject` はオブジェクトごとに書き換える行列です。`row_major` を付けるのは C++ の `XMFLOAT4X4` が行優先で並ぶためです。付けないと HLSL は列優先で読み行列が転置されて、位置も向きも崩れます。法線用に `world_inv_t` を別に持つ理由は頂点シェーダーの節で説明します。

`PerFrame` はフレームごとの光です。`to_light` は「面から光へ」向かう向きで、光が進む向きの逆です。ここを逆に渡すと陰影が反転します。`float3` の直後に `float` を置くのは、定数バッファが 16 バイトの区切り（4 つの `float`）で詰められるからです。`float3` の後ろに `float3` を並べると、HLSL は 2 つ目を次の区切りへ送り C++ の構造体とずれます。末尾の `pad0`、`pad1` はその区切りを数えて合わせるための詰め物です。

`light_intensity` と `point_intensity` はリニア空間の値で、単位はありません。「光に垂直な面が受ける明るさ」を画面の明るさの目安になるように選んだ数と考えてください。

### 頂点シェーダー

```hlsl

struct VsIn {
  float3 position : POSITION;  // モデル空間
  float3 normal   : NORMAL;    // モデル空間（長さ 1）
  float2 uv       : TEXCOORD0;
};

struct VsOut {
  float4 position : SV_POSITION;  // クリップ空間
  float3 world_pos : TEXCOORD1;   // 点光源の向きを求めるのに使う
  float3 world_nrm : TEXCOORD2;   // ワールド空間の法線（補間で短くなる）
  float2 uv        : TEXCOORD0;
};

VsOut VSMain(VsIn v) {
  VsOut o;
  float4 wp = mul(float4(v.position, 1.0f), world);  // 行ベクトルなので左に置く
  o.position = mul(wp, view_proj);
  o.world_pos = wp.xyz;
  // 法線は world ではなく逆転置で変える（非一様スケールでも垂直を保つ）。
  // 方向なので平行移動は要らず、3x3 だけ使う。
  o.world_nrm = mul(v.normal, (float3x3)world_inv_t);
  o.uv = v.uv;
  return o;
}
```

位置は `mul(float4(位置, 1), world)` でワールド空間へ運びます。行ベクトルなのでベクトルを左、行列を右に書きます。平行移動を効かせるために `w` は 1 です。

法線の変換は位置と違います。法線は面に垂直であることが大事で、`world` で変換すると非一様なスケール（たとえば $x$ だけ 2 倍）で面と垂直でなくなります。面の向きを保つ行列が逆行列の転置です。`(float3x3)` で 3×3 だけを取るのは、向きに平行移動は関係ないからです。スケールが一様か回転と平行移動だけなら `world` のままでも結果は同じです。

ここでは正規化しません。頂点ごとの出力は三角形の内側で補間されます。長さ 1 のベクトルを補間すると、途中で長さが 1 より短くなるので、正規化は画素シェーダーで使う直前にやり直します。

### ランバートの関数

```hlsl

// Lambert の拡散反射。n と l は長さ 1。radiance はライトが運ぶ光（リニア RGB）。
float3 LambertDiffuse(float3 albedo, float3 n, float3 l, float3 radiance) {
  float n_dot_l = saturate(dot(n, l));  // 裏側（負）を 0 に切る
  return (albedo / kPi) * radiance * n_dot_l;
}
```

式 $L_o=(\rho/\pi)\,E_\perp\max(0,\mathbf{N}\cdot\mathbf{L})$ を、そのまま書いたものです。`radiance` が $E_\perp$（ライトの色と強さの積）に当たります。内積を `saturate` にしているのは負を 0 に切るためで、1 を超えることはないので上側の切り捨ては働きません。

`n` と `l` は呼び出し側が正規化して渡す約束です。関数の中で毎回正規化するとライトが多いときに無駄が増えます。

### 画素シェーダー

```hlsl

Texture2D    albedo_tex : register(t0);  // DXGI_FORMAT_*_SRGB で作る
SamplerState linear_smp : register(s0);

float4 PSMain(VsOut i) : SV_Target {
  // 補間で長さが 1 から外れるので、使う直前に正規化する。
  float3 n = normalize(i.world_nrm);

  // sRGB 形式のテクスチャは、Sample の時点でリニアに変換される。
  float3 albedo = albedo_tex.Sample(linear_smp, i.uv).rgb;

  // 平行光：向きは全画素で同じ。
  float3 sun = LambertDiffuse(albedo, n, normalize(to_light),
                              light_color * light_intensity);

  // 点光源：向きは画素ごとに違う。距離の 2 乗で弱くなる。
  float3 to_point = point_pos - i.world_pos;
  float dist2 = max(dot(to_point, to_point), 1e-4f);  // 0 除算の保険
  float3 l_point = to_point * rsqrt(dist2);
  float3 lamp = LambertDiffuse(albedo, n, l_point,
                               light_color * (point_intensity / dist2));

  // 環境光は向きに依存しない。陰影がつかず、影の側が平らになる。
  float3 ambient = albedo * ambient_color;

  return float4(sun + lamp + ambient, 1.0f);  // バックバッファは _SRGB
}

// N·L だけを灰色で見るデバッグ用。陰影の向きの間違いを見つけやすい。
float4 PSDebugNdotL(VsOut i) : SV_Target {
  float n_dot_l = saturate(dot(normalize(i.world_nrm), normalize(to_light)));
  return float4(n_dot_l.xxx, 1.0f);
}
```

最初に補間されて短くなった法線を `normalize` します。次に、albedo のテクスチャを読みます。色のテクスチャは `DXGI_FORMAT_R8G8B8A8_UNORM_SRGB` で作ると、`Sample` の時点で自動的にリニアに変換されます。リニアに変えないで計算すると、色が白っぽくなり陰影の中間が浅くなります。

平行光は `to_light` が全画素で同じです。点光源は `point_pos - world_pos` で画素ごとに向きが違います。この差ベクトルは長さが 1 でないので、`rsqrt(dist2)` を掛けて長さ 1 にしています。長さの 2 乗 `dist2` で強さを割るのは、点光源の光が距離の 2 乗に反比例して弱まるからです（球面上に光が広がるため）。点光源が画素の位置と重なると `dist2` が 0 になるので、小さな下限（`1e-4`）を入れています。これは資料にない処理で私が足しました。

環境光は向きによらない一定の値です。陰影がつかないので影の側が平らな 1 色になります。向きで変える方法は[Half-Lambert](half-lambert.md) のページの環境光（ambient cube）で扱います。

最後の `PSDebugNdotL` は$\mathbf{N}\cdot\mathbf{L}$ だけを灰色で出します。陰影が反転していないか真っ黒の領域が想定どおりかを albedo やテクスチャを外して確かめられます。陰影がおかしいときはまずこれに差し替えます。

??? example "完成形：lambert.hlsl の全体"
    ```hlsl
    // lambert.hlsl : Shader Model 5 / Direct3D 11
    // 左手系・Y-up・行ベクトル（v * M）。計算はすべてワールド空間で行う。

    static const float kPi = 3.14159265f;

    // オブジェクトごとに変わる値（b0）。
    cbuffer PerObject : register(b0) {
      row_major float4x4 world;        // モデル → ワールド
      row_major float4x4 world_inv_t;  // world の逆行列の転置（法線用）
      row_major float4x4 view_proj;    // ワールド → クリップ
    };

    // フレームごとに変わる値（b1）。float3 の後ろに float を置いて 16 バイトに詰める。
    cbuffer PerFrame : register(b1) {
      float3 to_light;         // 面から光へ向かう向き（ワールド・長さ 1）
      float  light_intensity;  // 光に垂直な面が受ける明るさ（単位なし・リニア）
      float3 light_color;      // ライトの色（リニア RGB）
      float  point_intensity;  // 点光源の強さ（距離 1 の位置での明るさ）
      float3 point_pos;        // 点光源の位置（ワールド）
      float  pad0;
      float3 ambient_color;    // 環境光（リニア RGB。向きによらず一定）
      float  pad1;
    };

    struct VsIn {
      float3 position : POSITION;  // モデル空間
      float3 normal   : NORMAL;    // モデル空間（長さ 1）
      float2 uv       : TEXCOORD0;
    };

    struct VsOut {
      float4 position : SV_POSITION;  // クリップ空間
      float3 world_pos : TEXCOORD1;   // 点光源の向きを求めるのに使う
      float3 world_nrm : TEXCOORD2;   // ワールド空間の法線（補間で短くなる）
      float2 uv        : TEXCOORD0;
    };

    VsOut VSMain(VsIn v) {
      VsOut o;
      float4 wp = mul(float4(v.position, 1.0f), world);  // 行ベクトルなので左に置く
      o.position = mul(wp, view_proj);
      o.world_pos = wp.xyz;
      // 法線は world ではなく逆転置で変える（非一様スケールでも垂直を保つ）。
      // 方向なので平行移動は要らず、3x3 だけ使う。
      o.world_nrm = mul(v.normal, (float3x3)world_inv_t);
      o.uv = v.uv;
      return o;
    }

    // Lambert の拡散反射。n と l は長さ 1。radiance はライトが運ぶ光（リニア RGB）。
    float3 LambertDiffuse(float3 albedo, float3 n, float3 l, float3 radiance) {
      float n_dot_l = saturate(dot(n, l));  // 裏側（負）を 0 に切る
      return (albedo / kPi) * radiance * n_dot_l;
    }

    Texture2D    albedo_tex : register(t0);  // DXGI_FORMAT_*_SRGB で作る
    SamplerState linear_smp : register(s0);

    float4 PSMain(VsOut i) : SV_Target {
      // 補間で長さが 1 から外れるので、使う直前に正規化する。
      float3 n = normalize(i.world_nrm);

      // sRGB 形式のテクスチャは、Sample の時点でリニアに変換される。
      float3 albedo = albedo_tex.Sample(linear_smp, i.uv).rgb;

      // 平行光：向きは全画素で同じ。
      float3 sun = LambertDiffuse(albedo, n, normalize(to_light),
                                  light_color * light_intensity);

      // 点光源：向きは画素ごとに違う。距離の 2 乗で弱くなる。
      float3 to_point = point_pos - i.world_pos;
      float dist2 = max(dot(to_point, to_point), 1e-4f);  // 0 除算の保険
      float3 l_point = to_point * rsqrt(dist2);
      float3 lamp = LambertDiffuse(albedo, n, l_point,
                                   light_color * (point_intensity / dist2));

      // 環境光は向きに依存しない。陰影がつかず、影の側が平らになる。
      float3 ambient = albedo * ambient_color;

      return float4(sun + lamp + ambient, 1.0f);  // バックバッファは _SRGB
    }

    // N·L だけを灰色で見るデバッグ用。陰影の向きの間違いを見つけやすい。
    float4 PSDebugNdotL(VsOut i) : SV_Target {
      float n_dot_l = saturate(dot(normalize(i.world_nrm), normalize(to_light)));
      return float4(n_dot_l.xxx, 1.0f);
    }
    ```


### C++ 側の準備

定数バッファの構造体は HLSL の `cbuffer` と同じ並びで書きます。

```cpp
#include <cstdint>
#include <cstring>

#include <d3d11.h>
#include <DirectXMath.h>
#include <wrl/client.h>

using Microsoft::WRL::ComPtr;
using namespace DirectX;

// HLSL の PerObject と同じ並び。XMFLOAT4X4 は行優先で、HLSL の row_major と一致する。
struct PerObject {
  XMFLOAT4X4 world;
  XMFLOAT4X4 world_inv_t;
  XMFLOAT4X4 view_proj;
};

// HLSL の PerFrame と同じ並び。float3 の直後の float で 16 バイトに揃える。
struct PerFrame {
  XMFLOAT3 to_light;
  float light_intensity;
  XMFLOAT3 light_color;
  float point_intensity;
  XMFLOAT3 point_pos;
  float pad0;
  XMFLOAT3 ambient_color;
  float pad1;
};
static_assert(sizeof(PerObject) % 16 == 0 && sizeof(PerFrame) % 16 == 0,
              "定数バッファのサイズは 16 バイトの倍数");

// CPU から毎フレーム書き換える定数バッファを作る（DYNAMIC + WRITE）。
ComPtr<ID3D11Buffer> CreateConstantBuffer(ID3D11Device* device, UINT byte_size) {
  D3D11_BUFFER_DESC desc = {};
  desc.ByteWidth = byte_size;
  desc.Usage = D3D11_USAGE_DYNAMIC;
  desc.BindFlags = D3D11_BIND_CONSTANT_BUFFER;
  desc.CPUAccessFlags = D3D11_CPU_ACCESS_WRITE;
  ComPtr<ID3D11Buffer> buffer;
  device->CreateBuffer(&desc, nullptr, &buffer);
  return buffer;
}

// DISCARD で開いて、新しい中身を丸ごと書く。GPU が使用中の古い内容を待たずに済む。
template <typename T>
void UpdateConstants(ID3D11DeviceContext* ctx, ID3D11Buffer* buffer, const T& data) {
  D3D11_MAPPED_SUBRESOURCE mapped = {};
  if (SUCCEEDED(ctx->Map(buffer, 0, D3D11_MAP_WRITE_DISCARD, 0, &mapped))) {
    std::memcpy(mapped.pData, &data, sizeof(T));
    ctx->Unmap(buffer, 0);
  }
}
```

`XMFLOAT4X4` は行優先で 16 個の `float` を持ちます。HLSL の `row_major float4x4` とメモリの並びが同じです。`PerFrame` は `float3` のあとに `float` を置いて、HLSL の 16 バイトの区切りと合わせます。`static_assert` で 16 の倍数を確かめるのは、定数バッファのサイズが 16 の倍数でないと `CreateBuffer` が失敗するからです。

更新には `D3D11_USAGE_DYNAMIC` のバッファと `D3D11_MAP_WRITE_DISCARD` を使います。DISCARD は古い内容を捨てて新しい領域をもらう指定で、GPU が前のフレームのデータを使っている間でも待たずに書けます。

次は毎フレームの更新とシェーダーへの結び付けです。

```cpp

// 1 フレーム分の定数を詰めて、2 つのバッファに書く。
void UpdateLighting(ID3D11DeviceContext* ctx, ID3D11Buffer* per_object_cb,
                    ID3D11Buffer* per_frame_cb, XMMATRIX world, XMVECTOR eye) {
  // 行ベクトルなので、掛ける順は「ワールド → ビュー → 射影」（左から右）。
  XMMATRIX view = XMMatrixLookAtLH(eye, XMVectorZero(), XMVectorSet(0, 1, 0, 0));
  XMMATRIX proj = XMMatrixPerspectiveFovLH(XM_PIDIV4, 16.0f / 9.0f, 0.1f, 100.0f);

  PerObject object;
  XMStoreFloat4x4(&object.world, world);
  // 法線行列は (M の逆行列) の転置。平行移動は (float3x3) で捨てられる。
  XMStoreFloat4x4(&object.world_inv_t,
                  XMMatrixTranspose(XMMatrixInverse(nullptr, world)));
  XMStoreFloat4x4(&object.view_proj, view * proj);
  UpdateConstants(ctx, per_object_cb, object);

  // 光が「進む」向きで持っておき、渡す直前に反転して「光へ向かう」向きにする。
  XMVECTOR travel = XMVector3Normalize(XMVectorSet(-0.4f, -1.0f, 0.3f, 0));
  PerFrame frame = {};
  XMStoreFloat3(&frame.to_light, XMVectorNegate(travel));
  frame.light_intensity = 3.0f;               // 垂直な面が受ける明るさ（一例）
  frame.light_color = {1.0f, 0.96f, 0.9f};    // 少し暖かい白（リニア値）
  frame.point_intensity = 4.0f;               // 距離 1 での明るさ（一例）
  frame.point_pos = {2.0f, 1.5f, -1.0f};      // ワールド座標（m）
  frame.ambient_color = {0.03f, 0.04f, 0.06f};  // 暗めの青み（一例）
  UpdateConstants(ctx, per_frame_cb, frame);
}

// 描く前に、定数バッファをスロットに結ぶ。b0 と b1 は HLSL の register と同じ番号。
void BindLighting(ID3D11DeviceContext* ctx, ID3D11Buffer* per_object_cb,
                  ID3D11Buffer* per_frame_cb) {
  ID3D11Buffer* vs_buffers[] = {per_object_cb};  // VS は b0 だけ使う
  ctx->VSSetConstantBuffers(0, 1, vs_buffers);
  ID3D11Buffer* ps_buffers[] = {per_frame_cb};   // PS は b1 だけ使う
  ctx->PSSetConstantBuffers(1, 1, ps_buffers);
}
```

行列は `world * view * proj` の順に掛けます。行ベクトルは左から右へ変換されるので、掛ける順も左から右です。`XMMatrixLookAtLH` と `XMMatrixPerspectiveFovLH` は左手系用の関数です。右手系の `RH` 版を混ぜると画面の向きが反転します。

ライトは「光が進む向き」`(-0.4, -1, 0.3)` で考えると直感に合います（上から斜めに降る光）。渡す直前に `XMVectorNegate` で反転して「面から光へ」向く `to_light` にします。`XMStoreFloat3` で書く前に必ず `XMVector3Normalize` で長さ 1 にします。`BindLighting` の `0` と `1` は HLSL の `register(b0)`、`register(b1)` の番号です。ここがずれると行列やライトが別の定数として読まれます。

??? example "完成形：C++ 側の全体"
    ```cpp
    #include <cstdint>
    #include <cstring>

    #include <d3d11.h>
    #include <DirectXMath.h>
    #include <wrl/client.h>

    using Microsoft::WRL::ComPtr;
    using namespace DirectX;

    // HLSL の PerObject と同じ並び。XMFLOAT4X4 は行優先で、HLSL の row_major と一致する。
    struct PerObject {
      XMFLOAT4X4 world;
      XMFLOAT4X4 world_inv_t;
      XMFLOAT4X4 view_proj;
    };

    // HLSL の PerFrame と同じ並び。float3 の直後の float で 16 バイトに揃える。
    struct PerFrame {
      XMFLOAT3 to_light;
      float light_intensity;
      XMFLOAT3 light_color;
      float point_intensity;
      XMFLOAT3 point_pos;
      float pad0;
      XMFLOAT3 ambient_color;
      float pad1;
    };
    static_assert(sizeof(PerObject) % 16 == 0 && sizeof(PerFrame) % 16 == 0,
                  "定数バッファのサイズは 16 バイトの倍数");

    // CPU から毎フレーム書き換える定数バッファを作る（DYNAMIC + WRITE）。
    ComPtr<ID3D11Buffer> CreateConstantBuffer(ID3D11Device* device, UINT byte_size) {
      D3D11_BUFFER_DESC desc = {};
      desc.ByteWidth = byte_size;
      desc.Usage = D3D11_USAGE_DYNAMIC;
      desc.BindFlags = D3D11_BIND_CONSTANT_BUFFER;
      desc.CPUAccessFlags = D3D11_CPU_ACCESS_WRITE;
      ComPtr<ID3D11Buffer> buffer;
      device->CreateBuffer(&desc, nullptr, &buffer);
      return buffer;
    }

    // DISCARD で開いて、新しい中身を丸ごと書く。GPU が使用中の古い内容を待たずに済む。
    template <typename T>
    void UpdateConstants(ID3D11DeviceContext* ctx, ID3D11Buffer* buffer, const T& data) {
      D3D11_MAPPED_SUBRESOURCE mapped = {};
      if (SUCCEEDED(ctx->Map(buffer, 0, D3D11_MAP_WRITE_DISCARD, 0, &mapped))) {
        std::memcpy(mapped.pData, &data, sizeof(T));
        ctx->Unmap(buffer, 0);
      }
    }

    // 1 フレーム分の定数を詰めて、2 つのバッファに書く。
    void UpdateLighting(ID3D11DeviceContext* ctx, ID3D11Buffer* per_object_cb,
                        ID3D11Buffer* per_frame_cb, XMMATRIX world, XMVECTOR eye) {
      // 行ベクトルなので、掛ける順は「ワールド → ビュー → 射影」（左から右）。
      XMMATRIX view = XMMatrixLookAtLH(eye, XMVectorZero(), XMVectorSet(0, 1, 0, 0));
      XMMATRIX proj = XMMatrixPerspectiveFovLH(XM_PIDIV4, 16.0f / 9.0f, 0.1f, 100.0f);

      PerObject object;
      XMStoreFloat4x4(&object.world, world);
      // 法線行列は (M の逆行列) の転置。平行移動は (float3x3) で捨てられる。
      XMStoreFloat4x4(&object.world_inv_t,
                      XMMatrixTranspose(XMMatrixInverse(nullptr, world)));
      XMStoreFloat4x4(&object.view_proj, view * proj);
      UpdateConstants(ctx, per_object_cb, object);

      // 光が「進む」向きで持っておき、渡す直前に反転して「光へ向かう」向きにする。
      XMVECTOR travel = XMVector3Normalize(XMVectorSet(-0.4f, -1.0f, 0.3f, 0));
      PerFrame frame = {};
      XMStoreFloat3(&frame.to_light, XMVectorNegate(travel));
      frame.light_intensity = 3.0f;               // 垂直な面が受ける明るさ（一例）
      frame.light_color = {1.0f, 0.96f, 0.9f};    // 少し暖かい白（リニア値）
      frame.point_intensity = 4.0f;               // 距離 1 での明るさ（一例）
      frame.point_pos = {2.0f, 1.5f, -1.0f};      // ワールド座標（m）
      frame.ambient_color = {0.03f, 0.04f, 0.06f};  // 暗めの青み（一例）
      UpdateConstants(ctx, per_frame_cb, frame);
    }

    // 描く前に、定数バッファをスロットに結ぶ。b0 と b1 は HLSL の register と同じ番号。
    void BindLighting(ID3D11DeviceContext* ctx, ID3D11Buffer* per_object_cb,
                      ID3D11Buffer* per_frame_cb) {
      ID3D11Buffer* vs_buffers[] = {per_object_cb};  // VS は b0 だけ使う
      ctx->VSSetConstantBuffers(0, 1, vs_buffers);
      ID3D11Buffer* ps_buffers[] = {per_frame_cb};   // PS は b1 だけ使う
      ctx->PSSetConstantBuffers(1, 1, ps_buffers);
    }
    ```


HLSL は `fxc`（`/T vs_5_0`、`/T ps_5_0`）でコンパイルしてエラーも警告も出ないことを確かめました。C++ は MSVC（`/W4`）でコンパイルだけして確かめました（リンクと実行はしていません）。

## 間違えたときの症状

??? failure "法線を正規化していない"
    補間された法線は三角形の中央で長さが 1 より短くなります。内積が長さの分だけ小さくなり頂点では正常でも面の中ほどが暗くなります。ローポリの球で面の中央に暗い斑点が出たら、これを疑います。画素シェーダーで `normalize` します。逆に、スケールで法線が長くなると明るく飛びます。

??? failure "負の内積を切っていない"
    裏側の画素の明るさが負になります。1 つの光だけならバックバッファに書くときに 0 に丸められるので気づきにくいです。ところが、2 つ目の光を足すと負の値が、そちらの光を打ち消します。光を足した結果が思ったより暗いあるいは光の境目に黒い帯が出るというときは、`saturate` を確かめます。

??? failure "L の向きが逆になっている"
    陰影が反転します。光に向いた面が暗く背を向けた面が明るくなります。`to_light` に光が進む向きを入れたときに起きます。`PSDebugNdotL` で見て光源の側が明るければ正しい向きです。

??? failure "ワールド空間とビュー空間を混ぜている"
    たとえば法線はワールド空間で、ライトの向きはビュー空間です。カメラが止まっている間は正しく見えて、カメラを回すと陰影だけが回ります。陰影が物ではなくカメラについて動いて見えたら、これです。空間を 1 つに決めて全部の値を同じ空間に置きます。どの空間でもかまいませんがこのページはワールド空間にそろえています。

??? failure "法線を world 行列で変換している"
    スケールが一様なら気づきません。非一様なスケール（たとえば平たく潰す）を使うと法線が面から傾いて、陰影が歪みます。逆転置行列（`world_inv_t`）を使います。

??? failure "π を掛け忘れる、または二重に割る"
    albedo を $\pi$ で割らずに使うと全体が $\pi$ 倍（約 3.14 倍）明るくなります。ライト側にも $\pi$ を入れてあるのに、シェーダーでも割ると$1/\pi$ 倍に暗くなります。ライトの強さを調整しても追いつかない明るさのずれは、これを疑います。

??? failure "albedo を sRGB のまま計算している"
    テクスチャを `_SRGB` 形式で作らずに `UNORM` で読むとガンマ空間の値で計算します。陰影の中間が不自然に明るくなり暗い側が持ち上がります。テクスチャは `_SRGB` 形式でバックバッファも `_SRGB` のビューにして、計算をリニアで行います。

??? failure "ライトの向きが、正規化されていない"
    CPU 側で `(−0.4, −1, 0.3)` のまま渡すと長さが約 1.1 になり内積が 1.1 倍になります。1 を超える側で明るくなりすぎます。C++ で正規化してから渡し、念のためシェーダーでも `normalize` します（このページのコードは両方でやっています）。

## 他のモデルとの関係

ランバートは「なめらかに散らす面」の単純なモデルで、ほかの拡散モデルの出発点です。

- **Half-Lambert**: Lambert の内積を暗い側が潰れないように変えた式です。式の違いと使いどころは[Half-Lambert](half-lambert.md) で比べます。
- **Oren-Nayar**: 面の粗さを考えた拡散モデルです。Lambert はどの向きから見ても同じ明るさになるという仮定でしたが、粗い面ではこの仮定が外れます。粗さを入れた式は[Oren-Nayar](oren-nayar.md) で扱います。
- **Phong / Blinn-Phong**: 拡散の項は、ランバートがそのまま使われます。違いはハイライトを作る鏡面の項を足す点です。[Phong](phong.md)、[Blinn-Phong](blinn-phong.md) を見てください。
- **PBR**: 拡散の項はランバート（$\rho/\pi$）が基本です。鏡面に回った分を引いて拡散に掛けます。[PBR](../../3d/pbr.md) のページに全体の式があります。
- **肌**: 肌は光が皮膚の中で散らばってから出てくるので、表面の 1 点で完結するランバートでは、柔らかさが出ません。[Pre-Integrated Skin](../skin-hair/skin/pre-integrated.md) のような別の手法を使います。

補間の方法も見え方に効きます。法線を頂点ごとに計算して補間するのか画素ごとに計算するのかで、同じ式でも仕上がりが変わります。[Shading Interpolation](shading-interpolation.md) で扱います。

## 限界

ランバートはゲームで最もよく使う拡散モデルですが、現実の面は完全にはこの式に従いません。粗い面は視線によって明るさが変わります。肌や葉のように光が内部で散らばる材質は、光の当たっていない側にも光が回ります。光の方向だけで決まるので近くの物からの反射光（間接光）も表せません。これらは別の項（環境光、GI、サブサーフェスの手法）で補います。ランバートは「直接光が当たった面の基本の明暗」を作る部品です。

## 参考資料

- Matt Pharr, Wenzel Jakob, Greg Humphreys. *Physically Based Rendering: From Theory to Implementation*, 4th edition. MIT Press, 2023. 「Reflection Models」の拡散反射の節（<https://pbr-book.org/4ed/Reflection_Models/Diffuse_Reflection>）。Lambert の BRDF が $R/\pi$ であること$R$ が 0〜1 の反射率であること、半球で積分すると $R$ になることを参照しました。
- Wikipedia, "Lambert's cosine law"（<https://en.wikipedia.org/wiki/Lambert%27s_cosine_law>）。余弦則の内容、ランバート面が視線によらず一定の明るさに見えることヨハン・ハインリヒ・ランベルト『Photometria』（1760 年）の出典を参照しました。

読めた範囲と読めなかった範囲を書きます。上の 2 つはページの本文を読みました。ただし Wikipedia は一次資料ではなく、Lambert の原典（*Photometria, sive de mensura et gradibus luminis, colorum et umbrae*, 1760）そのものは、読んでいません。年と書名は Wikipedia の記述によります。Oren-Nayar の原論文などほかのモデルの論文は読んでおらず「他のモデルとの関係」は、各モデルのページへの案内と一般的な知識の範囲にとどめています。面積の広がりの導出、$\pi$ の積分の計算、数値例、コードは資料にあるものではなく、このページのために自分で書いて、手計算（と Python）で確かめたものです。

## 関連ページ

- [Half-Lambert](half-lambert.md)
- [Oren-Nayar](oren-nayar.md)
- [Phong](phong.md)
- [Blinn-Phong](blinn-phong.md)
- [Shading Interpolation](shading-interpolation.md)
- [法線とライティング](../../3d/lighting-normals.md)
- [PBR（物理ベースレンダリング）](../../3d/pbr.md)
