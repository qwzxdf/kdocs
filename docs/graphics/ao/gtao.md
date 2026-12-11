---
title: GTAO
tags:
  - 描画
---

# GTAO

<strong>GTAO</strong>（Ground Truth Ambient Occlusion）は、2016 年に Jimenez らが発表した方式です。「正解（グラウンド トゥルース）に近い AO をリアルタイムで」を目指し、これまでの SSAO が省略していた、コサイン重みを正しく積分しました。HBAO と同じ「地平線を探す」考え方ですが積分の内側を解析的に解く式を導き、少ない方向数でレイトレース AO に近い結果を出します。さらにマルチ バウンスの近似・ベント法線・スペキュラ遮蔽も同じ枠組みで扱います。

!!! tip "ポイント"
    - 画素ごとに<strong>1〜数本の「スライス」</strong>（視線を含む平面）を取り、<strong>各スライスで両側の地平線 h1・h2</strong>を探す。
    - コサイン重み付きの積分を閉じた式で解く：`â(h1, h2, γ)`。γ はスライスに投影した法線の角度。
    - 面の表側（法線を中心とした半円）に地平線を丸める（クランプ）。
    - 投影した法線の長さが、スライスの重み（外側の積分）。
    - 時間方向にスライスの向きを回して、少ない方向数でも収束させる。
    - マルチ バウンス（間接光の回り込み）の近似、ベント法線、スペキュラ遮蔽が付く。

## HBAO からの改良

HBAO と GTAO はどちらも「地平線を探す」方式ですが、積分の扱いが違います。HBAO は<strong>立体角の割合</strong>を積分し、コサイン重みを省略していました。GTAO はコサイン重みを含めて、正しい AO の積分を行います。そのため、スライスごとに法線をスライス平面へ投影し、投影された法線の長さをそのスライスの重みにします。

内側の積分も違います。HBAO は $\sin h - \sin t$ でしたが、GTAO は、コサイン重みを含めた閉じた式 $\hat{a}(h_1, h_2, \gamma)$ を使います。地平線の探し方も HBAO は片側に歩くだけですが、GTAO は両側（±）に歩いて、h1 と h2 の 2 つを求めます。さらに GTAO はマルチ バウンスの近似、ベント法線、スペキュラ遮蔽を同じ枠組みで扱い薄い物体のための簡単なヒューリスティックも持っています。

!!! info "ここで使われる「積分」をやさしく言うと"
    GTAO も HBAO と同じく、断面ごとに仰角（地平線）を 2 つ探して、見えている割合を式で出す方式です。違いは足すときの重みです。

    - AO では真上に近い方向ほど重く足す（コサイン重み）のが正しい。
    - HBAO はこの重みを省略した式を使っていた。
    - GTAO はコサイン重みも含めて、正確に積分した式（下の $\hat{a}$）を使う。

    断面の中で方向を刻まずに済むのは、コサインの積分がサインやコサインの式になるからです。仰角が 2 つ分かれば式 1 回で、答えが出ます。断面を何枚も平均するのは HBAO と同じです。

    数式を使わないくわしい説明は [Integrals and Elevation Angles in Plain Words](theory/integral-intuition.md) です。

## 理論：スライスに分けた積分

[理論](theory/index.md)の AO は次の積分でした。

$$
\mathrm{AO} = \frac{1}{\pi} \int_{\Omega} V(\omega)\, (\mathbf{n}\cdot\omega)\, d\omega
$$

GTAO は<strong>視線ベクトル $\mathbf{v}$ を含む平面（スライス）</strong>に半球を分けます。スライスの向きを $\phi$（0〜$\pi$）で表します。各スライスの中で仰角の積分を解析的に行い、$\phi$ について積分します。

$$
\mathrm{AO}(x) = \frac{1}{\pi} \int_{0}^{\pi}\!\int_{-\pi/2}^{\pi/2} V(\phi,\theta)\, \cos(\theta-\gamma)\,\lvert\sin\theta\rvert\; d\theta\, d\phi
\ \ \rightarrow\ \
\frac{1}{\pi} \int_{0}^{\pi} \lVert\mathbf{n}_p\rVert\, \hat{a}\bigl(h_1(\phi),\, h_2(\phi),\, \gamma(\phi)\bigr)\, d\phi
$$

左の式の内側は、スライス 1 枚の中の積分で、これを閉じた式 $\hat{a}$ に置き換えたものが右の式です（$\hat{a}$ は、$\theta$ の積分を $h_1$ から $h_2$ まで行った値です）。記号を 1 つずつ説明します。

- $\mathbf{v}$: 視線ベクトルです。画素からカメラへ向かう、長さ 1 のベクトルです。
- $\phi$: スライスの向きです。画面上の方向の角度で、0〜$\pi$（0〜180°）を回します。半周で足りるのは、スライスが両側（$+$ と $-$）に歩くからです。
- $\theta$: スライスの中で、$\mathbf{v}$ から測った角度です（$-\pi/2$〜$\pi/2$）。$V(\phi,\theta)$ は、その方向が空に開いていれば 1、遮られていれば 0 です。
- $\mathbf{n}_p$: 法線 $\mathbf{n}$ をスライスの平面に投影したベクトルです。$\lVert\mathbf{n}_p\rVert$ はその長さで、法線がスライスの平面に寝ているほど 1 に近く、平面に垂直なら 0 です。
- $\gamma$（ガンマ）: 視線 $\mathbf{v}$ と、投影した法線 $\mathbf{n}_p$ の間の角度です。
- $h_1$, $h_2$: スライスの中での両側の地平線の角度です（$\mathbf{v}$ を基準に測る。$h_1$ は負側、$h_2$ は正側）。
- $\hat{a}(h_1, h_2, \gamma)$: スライス内のコサイン重み付き可視性です（閉じた式）。0〜1 です。
- $\cos(\theta-\gamma)$: 法線の向きに近い方向ほど重く数えるコサイン重みです。
- $\lvert\sin\theta\rvert$: 角度の積分を立体角の積分に直すための補正です。$\mathbf{v}$ のまわりで、角度 $d\theta$ が占める立体角は、$\lvert\sin\theta\rvert$ に比例します。
- $\frac{1}{\pi}$: 全部が空のとき 1 になるようにする正規化です。

読み方は、「半球をスライスに切り分け、各スライスの『見えている割合』を、法線がそのスライスに寝ている度合い $\lVert\mathbf{n}_p\rVert$ で重みづけして、平均したもの」です。

$\lVert\mathbf{n}_p\rVert\,\hat{a}$ は、1 つのスライスが AO に寄与する量です。法線がスライス平面から外を向いている（$\lVert\mathbf{n}_p\rVert$ が小さい）スライスは、寄与が小さくなります。この重みがコサイン重みを正しく反映しています。

数値で追います。全部のスライスで $\hat{a} = 1$、$\lVert\mathbf{n}_p\rVert = 1$（法線が視線と同じ向きで、遮蔽なし）なら、$\mathrm{AO} = \frac{1}{\pi}\int_0^\pi 1\, d\phi = 1$ です。法線が視線から 60° 傾いていると、$\lVert\mathbf{n}_p\rVert$ はスライスの向きによって 1（傾きの方向のスライス）から 0.5（直交するスライス。$\cos 60°$）の間で変わります。

<!-- fig:gtao-visibility:begin -->

<svg class="fig illust motion" data-fig="gtao-visibility" viewBox="0 0 960 540" role="img"><rect x="0" y="0" width="960" height="540" rx="14" fill="#ffffff"/>
<defs><marker id="arr-gtao-visibility" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="30" y="32" text-anchor="start" style="font-size:22px;font-weight:700;fill:#1f2937">GTAO の可視性: 1 つの断面で、地平線の角度 h1・h2 から、cos 重み付きの「見える割合」を式で一発で求める</text>
<text x="30" y="52" text-anchor="start" style="font-size:13px;font-weight:500;fill:#64748b">面の法線が視線方向から n だけ傾いている。地平線の角度(h1 = 左、h2 = 右)を式と、細かい数値積分で比べる</text>
<rect x="30" y="96" width="700" height="280" fill="#ffffff" stroke="#2563eb" stroke-width="1.8" rx="6"/>
<text x="30" y="86" text-anchor="start" style="font-size:15px;font-weight:700;fill:#2563eb">① 見える割合 V(h1 = h2 = h、法線の傾き n = 0°, 25°, 50°)</text>
<path d="M70.0,350.0 L80.67,349.84 L91.33,349.37 L102.0,348.58 L112.67,347.49 L123.33,346.08 L134.0,344.37 L144.67,342.36 L155.33,340.06 L166.0,337.47 L176.67,334.59 L187.33,331.45 L198.0,328.04 L208.67,324.37 L219.33,320.46 L230.0,316.32 L240.67,311.95 L251.33,307.37 L262.0,302.6 L272.67,297.63 L283.33,292.5 L294.0,287.21 L304.67,281.77 L315.33,276.21 L326.0,270.54 L336.67,264.76 L347.33,258.91 L358.0,252.99 L368.67,247.02 L379.33,241.02 L390.0,235.0 L400.67,228.98 L411.33,222.98 L422.0,217.01 L432.67,211.09 L443.33,205.24 L454.0,199.46 L464.67,193.79 L475.33,188.23 L486.0,182.79 L496.67,177.5 L507.33,172.37 L518.0,167.4 L528.67,162.63 L539.33,158.05 L550.0,153.68 L560.67,149.54 L571.33,145.63 L582.0,141.96 L592.67,138.55 L603.33,135.41 L614.0,132.53 L624.67,129.94 L635.33,127.64 L646.0,125.63 L656.67,123.92 L667.33,122.51 L678.0,121.42 L688.67,120.63 L699.33,120.16 L710.0,120.0" fill="none" stroke="#2ea043" stroke-width="3.5" opacity="0"><animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0665;0.0667;1.0000" values="0;0;1;1"/></path>
<text x="705.9999999999999" y="112.0" text-anchor="end" style="font-size:12px;font-weight:700;fill:#2ea043" opacity="0">n = 0°<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0665;0.0667;1.0000" values="0;0;1;1"/></text>
<path d="M70.0,350.0 L80.67,349.86 L91.33,349.43 L102.0,348.72 L112.67,347.72 L123.33,346.45 L134.0,344.9 L144.67,343.08 L155.33,340.99 L166.0,338.64 L176.67,336.04 L187.33,333.19 L198.0,330.09 L208.67,326.77 L219.33,323.23 L230.0,319.47 L240.67,315.52 L251.33,311.37 L262.0,307.04 L272.67,302.54 L283.33,297.89 L294.0,293.09 L304.67,288.17 L315.33,283.13 L326.0,277.98 L336.67,272.75 L347.33,267.44 L358.0,262.08 L368.67,256.67 L379.33,251.23 L390.0,245.77 L400.67,240.32 L411.33,234.88 L422.0,229.47 L432.67,224.1 L443.33,218.8 L454.0,213.57 L464.67,208.42 L475.33,203.38 L486.0,198.46 L496.67,193.66 L507.33,189.01 L518.0,184.51 L528.67,180.18 L539.33,176.0 L550.0,171.88 L560.67,167.8 L571.33,163.79 L582.0,159.85 L592.67,155.98 L603.33,152.2 L614.0,148.51 L624.67,144.91 L635.33,141.42 L646.0,138.04 L656.67,134.77 L667.33,131.62 L678.0,128.6 L688.67,125.71 L699.33,122.96 L710.0,120.34" fill="none" stroke="#e5aa28" stroke-width="3.5" opacity="0"><animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.1998;0.2000;1.0000" values="0;0;1;1"/></path>
<text x="705.9999999999999" y="112.34297856058319" text-anchor="end" style="font-size:12px;font-weight:700;fill:#e5aa28" opacity="0">n = 25°<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.1998;0.2000;1.0000" values="0;0;1;1"/></text>
<path d="M70.0,350.0 L80.67,349.9 L91.33,349.6 L102.0,349.09 L112.67,348.38 L123.33,347.48 L134.0,346.38 L144.67,345.09 L155.33,343.61 L166.0,341.94 L176.67,340.1 L187.33,338.07 L198.0,335.88 L208.67,333.53 L219.33,331.01 L230.0,328.35 L240.67,325.54 L251.33,322.6 L262.0,319.53 L272.67,316.34 L283.33,313.04 L294.0,309.64 L304.67,306.15 L315.33,302.57 L326.0,298.92 L336.67,295.21 L347.33,291.45 L358.0,287.64 L368.67,283.71 L379.33,279.66 L390.0,275.48 L400.67,271.18 L411.33,266.76 L422.0,262.24 L432.67,257.61 L443.33,252.88 L454.0,248.06 L464.67,243.16 L475.33,238.19 L486.0,233.14 L496.67,228.03 L507.33,222.87 L518.0,217.67 L528.67,212.42 L539.33,207.15 L550.0,201.85 L560.67,196.54 L571.33,191.22 L582.0,185.91 L592.67,180.6 L603.33,175.32 L614.0,170.06 L624.67,164.84 L635.33,159.67 L646.0,154.54 L656.67,149.47 L667.33,144.47 L678.0,139.55 L688.67,134.7 L699.33,129.94 L710.0,125.28" fill="none" stroke="#e5484d" stroke-width="3.5" opacity="0"><animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.3332;0.3333;1.0000" values="0;0;1;1"/></path>
<text x="705.9999999999999" y="117.28136271515862" text-anchor="end" style="font-size:12px;font-weight:700;fill:#e5484d" opacity="0">n = 50°<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.3332;0.3333;1.0000" values="0;0;1;1"/></text>
<text x="70.0" y="366" text-anchor="middle" style="font-size:10px;font-weight:500;fill:#64748b">0°</text>
<text x="283.3333333333333" y="366" text-anchor="middle" style="font-size:10px;font-weight:500;fill:#64748b">30°</text>
<text x="496.66666666666663" y="366" text-anchor="middle" style="font-size:10px;font-weight:500;fill:#64748b">60°</text>
<text x="710.0" y="366" text-anchor="middle" style="font-size:10px;font-weight:500;fill:#64748b">90°</text>
<text x="710.0" y="366" text-anchor="end" style="font-size:11px;font-weight:500;fill:#64748b">地平線の角度 h(法線から測る)</text>
<circle cx="496.67" cy="177.5" r="6" fill="#2ea043" stroke="#ffffff" stroke-width="2" opacity="0"><animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.1109;0.1111;1.0000" values="0;0;1;1"/></circle>
<circle cx="496.67" cy="193.66" r="6" fill="#e5aa28" stroke="#ffffff" stroke-width="2" opacity="0"><animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.2443;0.2444;1.0000" values="0;0;1;1"/></circle>
<circle cx="496.67" cy="228.03" r="6" fill="#e5484d" stroke="#ffffff" stroke-width="2" opacity="0"><animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.3776;0.3778;1.0000" values="0;0;1;1"/></circle>
<rect x="750" y="96" width="180" height="280" fill="#ffffff" stroke="#7c3aed" stroke-width="1.8" rx="6"/>
<text x="750" y="86" text-anchor="start" style="font-size:15px;font-weight:700;fill:#7c3aed">h = 60° のとき</text>
<g opacity="0"><animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.1109;0.1111;1.0000" values="0;0;1;1"/><text x="766" y="150" text-anchor="start" style="font-size:13px;font-weight:700;fill:#2ea043">n = 0°</text>
<text x="766" y="178" text-anchor="start" style="font-size:20px;font-weight:700;fill:#2ea043">V = 0.750</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.2443;0.2444;1.0000" values="0;0;1;1"/><text x="766" y="220" text-anchor="start" style="font-size:13px;font-weight:700;fill:#e5aa28">n = 25°</text>
<text x="766" y="248" text-anchor="start" style="font-size:20px;font-weight:700;fill:#e5aa28">V = 0.680</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.3776;0.3778;1.0000" values="0;0;1;1"/><text x="766" y="290" text-anchor="start" style="font-size:13px;font-weight:700;fill:#e5484d">n = 50°</text>
<text x="766" y="318" text-anchor="start" style="font-size:20px;font-weight:700;fill:#e5484d">V = 0.530</text>
</g>
<text x="40" y="410" text-anchor="start" style="font-size:14px;font-weight:700;fill:#1f2937">式の読み込み回数(地平線を探した後):</text>
<text x="40" y="438" text-anchor="start" style="font-size:14px;font-weight:700;fill:#2563eb" opacity="0">式は 1 回(三角関数のみ)。数値積分なら、角度を 4000 等分(= 4000 回)<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.4665;0.4667;1.0000" values="0;0;1;1"/></text>
<text x="340" y="414" text-anchor="start" style="font-size:26px;font-weight:700;fill:#7c3aed" opacity="1">0<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0665;0.0667;1.0000" values="1;1;0;0"/></text>
<text x="340" y="414" text-anchor="start" style="font-size:26px;font-weight:700;fill:#7c3aed" opacity="0">4,000<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0665;0.0667;0.4665;0.4667;1.0000" values="0;0;1;1;0;0"/></text>
<text x="340" y="414" text-anchor="start" style="font-size:26px;font-weight:700;fill:#7c3aed" opacity="0">1<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.4665;0.4667;1.0000" values="0;0;1;1"/></text>
<g opacity="0"><animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.5109;0.5111;1.0000" values="0;0;1;1"/><rect x="40" y="456" width="880" height="56" rx="12" fill="#eff6ff" stroke="#2563eb" stroke-width="2.5"/>
<text x="56" y="480" text-anchor="start" style="font-size:13px;font-weight:700;fill:#1e3a8a">全方向が空(h = 90°、n = 0)で V = 1.00、完全にふさがる(h = 0)と V = 0。法線が傾くほど、見える割合は、変わる</text>
</g>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">断面で、見える角度の範囲(地平線)が決まる<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0665;0.0667;1.0000" values="1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">cos 重みの積分は、閉じた式になるので、数値積分が要らない<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0665;0.0667;0.5109;0.5111;1.0000" values="0;0;1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">式 1 回で、見える割合が決まる(GTAO の核心)<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.5109;0.5111;1.0000;1.0000" values="0;0;1;1;0"/></text>
</svg>

<!-- fig:gtao-visibility:end -->

### 内側の積分の式

地平線 $h_1$・$h_2$ が法線を中心にした cos の半円にクランプされたあとの、スライス内の可視性は次の式です。

$$
\hat{a}(h_1, h_2, \gamma) = \frac{1}{4}\Bigl(-\cos(2h_1-\gamma) + \cos\gamma + 2h_1\sin\gamma\Bigr) + \frac{1}{4}\Bigl(-\cos(2h_2-\gamma) + \cos\gamma + 2h_2\sin\gamma\Bigr)
$$

- $h_1$, $h_2$: 地平線の角度（ラジアン）です。$\mathbf{v}$ から測り、$h_1$ は負、$h_2$ は正です。
- $\gamma$: 法線の方向（ラジアン）で、$\mathbf{v}$ から測ります。0 なら、法線がスライスの中で視線と同じ向きです。
- $\cos(2h-\gamma)$: コサイン重みを角度で積分した結果に現れる項です。
- $\frac{1}{4}$: 積分を解いたときに出る係数です。$\gamma = 0$ のとき、$h_1$ の項も $h_2$ の項も最大 $\frac{1}{2}$ で、2 つ足して 1 になります。

読み方は、「見える角度の範囲 $[h_1, h_2]$ について、コサイン重みと $\lvert\sin\theta\rvert$ をかけたものを積分した値を、$h_1$ 側と $h_2$ 側の 2 つの項の和で出す」です。

この式は「$h$ から法線の方向まで、$\cos(\theta - \gamma)$ を積分する」ことを、$\int \cos(\theta-\gamma)\,\lvert\sin\theta\rvert\, d\theta$ として解いたものです。サンプルで数える代わりに、地平線 2 つの角度を入れるだけで、積分が出るのが GTAO の核心です。

数値で追います（$\gamma = 0$ の、法線が視線と同じ向きの場合）。

- $h_1 = -90°$、$h_2 = 90°$（遮蔽なし）: 各項は $\frac{1}{4}(-\cos(\pm\pi) + 1) = \frac{1}{2}$ で、合計 $\hat{a} = 1$ です。
- $h_1 = -60°$、$h_2 = 60°$: 各項は $\frac{1}{4}(-\cos(2\pi/3) + 1) = \frac{1}{4}\times 1.5 = 0.375$ で、合計 $\hat{a} = 0.75$ です。
- $h_1 = -30°$、$h_2 = 30°$: 各項は $\frac{1}{4}(-\cos(\pi/3) + 1) = \frac{1}{4}\times 0.5 = 0.125$ で、合計 $\hat{a} = 0.25$ です。

見える範囲が $\pm 90°$ から $\pm 60°$ に狭まっても 0.75 残り、$\pm 30°$ では 0.25 です（$\hat{a} = \sin^2 h$ に等しい）。範囲の幅が半分になっても、可視性が半分にならないのは、法線に近い（真上に近い）方向ほど重みが大きいからです。数値積分（$\int \cos\theta\,\lvert\sin\theta\rvert\,d\theta$）と一致することを、Python で確かめました。

### 地平線のクランプ

法線から ±90 度より外はコサイン重みが 0（面の裏側）です。地平線が法線の半円の外に出ないように丸めます。

$$
h_1 \leftarrow \gamma + \max\!\left(h_1-\gamma,\ -\frac{\pi}{2}\right),\qquad
h_2 \leftarrow \gamma + \min\!\left(h_2-\gamma,\ +\frac{\pi}{2}\right)
$$

$h - \gamma$ は、地平線が法線の向きからどれだけ離れているかです。$\pm\pi/2$（90°）より離れていたら、90° に丸めます。$\gamma + (\pm\pi/2)$ に戻して、再び $\mathbf{v}$ からの角度にします。

数値で追います。$\gamma = 30°$、$h_1 = -90°$、$h_2 = 90°$（遮蔽なし）の場合です。$h_1 - \gamma = -120°$ は $-90°$ より外なので、$-90°$ に丸められ、$h_1 = 30° - 90° = -60°$ になります。$h_2 - \gamma = 60°$ は範囲内なので、そのまま $h_2 = 90°$ です。法線が傾くと、法線の裏側にあたる $-60°$ より先は、コサイン重みが 0 なので、数えません。

## 地平線の探し方

各スライスで両側（＋方向と −方向）に深度バッファを歩きます。角度をそのまま測らず「コサイン」で扱うと `acos` を毎ステップ呼ばずに済み計算が安く済みます。

手順は次のとおりです。まず、φ から画面上の方向 `dir` を決めます（ビュー空間では `(dir, 0)`）。次に、`+dir` と `−dir` の両側に数ステップ（8〜12）歩きます。ステップ幅は半径を画面の大きさに直して、ステップ数で割った値です。遠いほど幅を広げる（べき乗で間隔を取る）と近くのサンプルが密になり近い遮蔽物をよく拾えます。各サンプルの位置 S について、視線ベクトル v との角度の cos を `dot(normalize(S − P), v)` で求めます。地平線の cos をこの値の<strong>最大</strong>（角度が最小、つまり最も高く見える遮蔽）で更新します。最後に、`h₁ = −acos(cos₁)`、`h₂ = acos(cos₂)` で角度に戻します。

距離の減衰は地平線の cos を遠いサンプルほど −1（遮蔽なし）に近づける形で入れます。遠い遮蔽物が地平線を押し上げる力が弱まるということです。

```hlsl
float falloff = saturate((radius_dist - dist) * falloff_mul + falloff_add);
horizon_cos = max(horizon_cos, lerp(low_horizon_cos, shc, falloff));
```

## 1 つのスライスの計算

```hlsl
float SliceVisibility(float3 p, float3 v, float3 n, float2 dir, float2 h_cos) {
  float3 dir3 = float3(dir.x, -dir.y, 0.0);
  float3 axis = normalize(cross(dir3, v));
  float3 ortho_dir = dir3 - dot(dir3, v) * v;

  float3 proj_n = n - axis * dot(n, axis);
  float proj_n_len = length(proj_n);
  float cos_n = saturate(dot(proj_n, v) / max(proj_n_len, 1e-5));
  float n_angle = -sign(dot(proj_n, ortho_dir)) * acos(cos_n);

  float h1 = -acos(clamp(h_cos.x, -1.0, 1.0));
  float h2 = acos(clamp(h_cos.y, -1.0, 1.0));

  h1 = n_angle + max(h1 - n_angle, -1.5707963);
  h2 = n_angle + min(h2 - n_angle, 1.5707963);

  float sin_n = sin(n_angle);
  float v1 = (cos_n + 2.0 * h1 * sin_n - cos(2.0 * h1 - n_angle));
  float v2 = (cos_n + 2.0 * h2 * sin_n - cos(2.0 * h2 - n_angle));
  return proj_n_len * (v1 + v2) * 0.25;
}
```

- `axis`: スライス平面の法線（`dir` と `v` の外積）
- `proj_n`: 法線をスライス平面に投影（`axis` 成分を引く）
- `n_angle`: `v` と `proj_n` の間の角度（符号つき）
- クランプ: 地平線を法線の ±90 度に丸める
- 戻り値: $\lVert\mathrm{proj\_n}\rVert\,\hat{a}(h_1, h_2, \mathrm{n\_angle})$。スライスごとの可視性

<strong>最終的な AO はスライスの可視性の平均</strong>です。

$$
\mathrm{visibility} = \frac{1}{N} \sum_{j=1}^{N} \mathrm{SliceVisibility}_j
$$

$N$ はスライスの数、$\mathrm{SliceVisibility}_j$ は $j$ 番目のスライスの $\lVert\mathbf{n}_p\rVert\,\hat{a}$ です。外側の積分 $\frac{1}{\pi}\int_0^\pi d\phi$ を、$N$ 本の等間隔のサンプルの平均に置き換えたものです。数値で追います。$N = 2$ で、可視性が 0.75 と 0.25 なら、$\mathrm{visibility} = 0.5$ です。

!!! note "実装の参考"
    Intel の XeGTAO（GameTechDev/XeGTAO）は、GTAO の実装を HLSL の完全なコードとして公開しています。パラメータの意味・ノイズ・時間蓄積・ベント法線まで含んでおり自分で実装する際の最もよい参考資料です。

## スライスの数とノイズ

画素あたりのスライス数は 1〜2 本です（リアルタイムでは、これが限界です）。これでどうやって収束させるのでしょうか。答えは <strong>空間と時間の両方に分散させる</strong>ことです。

画素ごとにスライスの向きを変え空間的にノイズに変えます（4×4 や IGN など。[Noise Patterns](filtering/noise-pattern.md)）。さらに、フレームごとにスライスの向きを回して、時間的にも別の向きを見ます。ステップの位置にもジッターを足します。そして、バイラテラル ブラーと時間蓄積で、これらのノイズを平均します。実質、毎画素で数十本のスライスを使ったのと同じ結果になります。

GTAO が実用的な速さで動くのは、この時間蓄積のおかげです。1 フレームの結果は粗いものですが、数フレームを重ねるときれいになります（[Temporal Accumulation](filtering/temporal.md)）。

## 薄い物体への対策

スクリーン空間では手前の物体の「厚み」が分かりません。深度バッファが示すのは面の手前側だけです。薄い柱の後ろにある面は柱が無限に厚いとみなされ必要以上に暗くなります（[Screen Edges and Thin Objects](artifacts/edge-thin.md)）。

GTAO の論文は簡単なヒューリスティックを提案しています。「物体は手前の面から奥へ一定の厚みしかない」と仮定して、<strong>遠い遮蔽物による地平線の更新を弱める</strong>方法です。これで薄い物の後ろが暗くなりすぎるのを防げます。ほかの選択肢は距離の減衰を強めに掛けることあるいは（高コストですが）手前の面とその裏の面の 2 枚の深度を持つことです。実装は XeGTAO などを参照してください。

## マルチ バウンス：回り込みの近似

AO は「<strong>遮蔽された方向は真っ暗</strong>」と考えます。しかし、現実には遮蔽物の表面で光が反射して、そこそこ明るいです（間接光の 2 回目以降の反射＝マルチ バウンス）。明るい色の部屋の隅が真っ黒になるのは、不自然です。

GTAO はアルベドに応じて、AO の値を明るく戻す簡単な近似式を提案しています。

$$
A_{mb} = \max\bigl(A,\ ((A\,a + b)\,A + c)\,A\bigr),\qquad
\begin{aligned}
a &= 2.0404\,\rho - 0.3324\\
b &= -4.7951\,\rho + 0.6417\\
c &= 2.7552\,\rho + 0.6903
\end{aligned}
$$

- $A$: もとの AO（0〜1）です。
- $\rho$: 表面のアルベド（0〜1）です。通常は、グレースケール化したものを入れます。0 は真っ黒の面、1 は真っ白の面です。
- $A_{mb}$: マルチ バウンスを考慮した AO です。
- $a$, $b$, $c$: アルベド $\rho$ から決まる 3 つの係数です。

読み方は、「AO を 3 次式で持ち上げる。ただし、もとの $A$ より暗くはしない（$\max$）」です。$\max$ で、もとの $A$ より暗くなることを防いでいます。

数値で追います。$A = 0.5$ の場合です。

- $\rho = 0.1$（暗い色）: $a = -0.128$、$b = 0.162$、$c = 0.966$ から、$((0.5\times(-0.128) + 0.162)\times 0.5 + 0.966)\times 0.5 \approx 0.507$。ほぼそのままです。
- $\rho = 0.5$: $\approx 0.681$。
- $\rho = 0.9$（明るい色）: $\approx 0.855$。AO が大きく持ち上がります。

$A = 0.3$ なら、同じ $\rho = 0.1,\ 0.5,\ 0.9$ で、0.301、0.481、0.661 です。

```hlsl
float3 MultiBounce(float ao, float3 albedo) {
  float3 a = 2.0404 * albedo - 0.3324;
  float3 b = -4.7951 * albedo + 0.6417;
  float3 c = 2.7552 * albedo + 0.6903;
  return max(ao, ((ao * a + b) * ao + c) * ao);
}
```

明るい色（$\rho$ が大きい）ほど AO が持ち上がり暗い色ではほぼそのままです。色ごと（RGB）に計算すると赤い壁の隅が赤く照らされる効果も出ます。

## ベント法線とスペキュラ遮蔽

### ベント法線

可視な範囲の平均の方向を <strong>ベント法線</strong>（bent normal）と呼びます。普通の法線は面が向いている方向ですが、ベント法線は空が見えている方向を向きます。

拡散の環境光（IBL）では法線の代わりにベント法線で環境マップを引くと遮られた方向の光を拾わなくなります。また、スペキュラ遮蔽では可視円錐の向きとして使います。GTAO ではスライスごとの可視な範囲の中心から、ベント法線を作れます。

### スペキュラ遮蔽

AO は拡散（ざらっとした反射）に掛けるものです。鏡面反射にも遮蔽があります。隅の見えないはずの所に環境マップの反射が見えてしまう破綻です。これをスペキュラ遮蔽で弱めます。

厳密には可視円錐（AO の大きさとベント法線の向きで決まる）と反射の円錐（粗さと反射方向で決まる）がどれだけ重なるかを求めます。簡易な近似として AO・粗さ・`n·v` から直接求める式があります。

```hlsl
float SpecularOcclusion(float n_dot_v, float ao, float roughness) {
  return saturate(pow(n_dot_v + ao, exp2(-16.0 * roughness - 1.0)) - 1.0 + ao);
}
```

粗さが低い（鏡面に近い）ほど AO の影響を弱くし、粗いほど AO に近づけます。Lagarde による広く使われている近似です。

## GTAO の位置づけ

精度の面ではコサイン重みが正確で積分が解析的なので、レイトレース AO に近い結果が出ます。コストはスライス 1〜2 本 × 両側のステップ 8〜12 で、時間蓄積が前提です。入力は深度と（あれば）法線で、深度から復元もできます。マルチ バウンス・ベント法線・スペキュラ遮蔽も付いてきます。実装は XeGTAO が公開されており主要なエンジンが GTAO 系を採用または提供しています。

## 弱点

スクリーン空間の限界（画面外・隠れた物・薄い物）は残り薄い物はヒューリスティックで軽減するだけです。ノイズと時間蓄積に依存するので、動きの速い場面ではゴースト（残像）やちらつきが出ることがあります。角度・クランプ・符号の管理が細かく、実装は複雑です。画素 × スライス × 両側のステップというステップのコストもかかります。

## より良いやり方

GTAO を超える精度が必要ならレイトレース AO に切り替えます（[RTAO](world-space/rtao.md)）。ハードウェアのレイトレーシングが使える環境では、画面外や薄い物の問題が根本的に消えます。そうでない環境では GTAO を基本として、画面に映らない大きな遮蔽は距離場 AO や焼き込んだ AO で補うのが現実的です（[World-Space AO Comparison](world-space/comparison.md)）。

## よくあるミス

??? failure "地平線のクランプを忘れて、面の裏側の遮蔽が効く"
    `h₁, h₂` を法線の ±90 度に丸めます。

??? failure "法線をスライスに投影せず重みを掛けない"
    `‖n_p‖`（投影した法線の長さ）がスライスの重みです。

??? failure "1 フレームの結果をそのまま使って、ノイズだらけ"
    <strong>ブラーと時間蓄積</strong>が前提です（[フィルタ](filtering/index.md)）。

??? failure "マルチ バウンスをグレーのアルベドで色付きの壁に掛けて、色味が失われる"
    色ごと（RGB）に計算すると色の回り込みが出ます。

??? failure "スペキュラ遮蔽を入れず隅に環境マップの反射がまぶしく映る"
    スペキュラ遮蔽を足します。

## これだけ覚える

!!! abstract "まとめ"
    - [x] GTAO ＝ コサイン重みを正しく積分する、地平線ベースの AO
    - [x] スライスごとに両側の地平線 h₁・h₂ を探し、`‖n_p‖ · â(h₁, h₂, γ)` を平均
    - [x] 地平線を法線の ±90 度にクランプ。内側の積分は閉じた式
    - [x] 時間・空間でスライスの向きを変えブラーと時間蓄積で収束
    - [x] マルチ バウンス・ベント法線・スペキュラ遮蔽も扱える

## 参考

- Jimenez, Wu, Pesce, Jarabo, "Practical Real-Time Strategies for Accurate Indirect Occlusion", SIGGRAPH 2016, Physically Based Shading in Theory and Practice
- Intel, XeGTAO（GitHub: GameTechDev/XeGTAO、GTAO の HLSL 実装）
- Bavoil, Sainz, Dimitrov, "Image-Space Horizon-Based Ambient Occlusion", SIGGRAPH 2008 Talks
- Lagarde, de Rousiers, "Moving Frostbite to Physically Based Rendering 3.0", SIGGRAPH 2014（スペキュラ オクルージョン）

## 関連ページ

- [Ambient Occlusion (AO)](index.md)
- [HBAO](hbao.md)
- [AO Filtering](filtering/index.md)
- [AO Comparison](comparison.md)
- [PBR](../../3d/pbr.md)
