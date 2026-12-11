---
title: Alchemy AO
tags:
  - 描画
---

# Alchemy AO

<strong>Alchemy AO</strong>（Alchemy Screen-Space Ambient Obscurance）は、2011 年に McGuire らが発表した方式です。それまでの SSAO が経験的な式（「面の奥にあれば 1、手前なら 0」を数える）だったのに対し、AO の積分から導いた式を遮蔽物の表面の点ごとに足すだけの形にしました。比較（if）がなく連続的な式なのでノイズが少なく、サンプル数を減らせます。後の SAO（[Scalable AO](sao.md)）や多くのエンジンの SSAO の基になった式です。

!!! tip "ポイント"
    - 入力は<strong>ビュー空間の位置と法線</strong>。<strong>各サンプルについて p から遮蔽物の点 q へのベクトル v を使う</strong>。
    - 式は`max(0, v·n + z·β) / (v·v + ε)` を足し合わせるだけ。0/1 の判定がなく連続。
    - 項の意味は「法線に近い向き（v·n）ほど大きく、距離（v·v）が大きいほど小さい」。
    - バイアス βが平らな面の自己遮蔽を打ち消す。εは 0 除算を防ぐ。
    - サンプルは画面上の螺旋に置き画素ごとに回転する。
    - 最後に強度 σ とコントラスト k（べき乗）で、見た目を調整する。

## 半球 SSAO との違い

[半球 SSAO](ssao-hemisphere.md) と Alchemy AO は、見た目は似ていますが考え方がかなり違います。

半球 SSAO は p の周りの半球の中に <strong>3D のサンプル点 s</strong> を置き、「その点が面の奥にあるか」を 0 または 1 で数えます。Alchemy AO はサンプル点を画面上に螺旋状に置きその画素に映っている面の位置 q を読んで、ベクトル v = q − p を式に入れます。判定が 0/1 でなく連続値になるため、少ないサンプルでも結果が滑らかで、ノイズが少なくなります。

範囲チェックの扱いも違います。半球 SSAO では `smoothstep` による範囲チェックを別に書く必要がありました。Alchemy AO では式の分母に距離の 2 乗（v·v）が入っているので、遠い遮蔽物の寄与は式の中で自然に弱まります。自己遮蔽の対策も半球 SSAO では経験的な bias ですが、Alchemy AO では「法線方向の成分から、深度に比例した値 β を引く」形で式に含まれています。そして、最大の違いは導出です。半球 SSAO は経験的なヒューリスティックでしたが、Alchemy AO は AO の積分から導いた式なので、パラメータの意味がはっきりしています。

!!! info "ここで使われる「積分」をやさしく言うと"
    Alchemy AO は方向を刻まず「周りの点それぞれが、どれだけ遮るか」の簡単な式を足し合わせる方式です。

    - 周りの点 `q` について、`p` から `q` へのベクトル `v` だけで、遮りの強さを決める。
    - 法線の向きに近い方向にある点（`v·n` が大きい）ほど強く遮る。
    - 近い点（`v·v` が小さい）ほど強く遮る。
    - 全部の点の寄与を足して、1 から引く。

    もとは半球全体の積分でしたが、点ごとの足し算に書き直したことで、サンプルを数えるだけで済みノイズも少なくなります。

    数式を使わないくわしい説明は [Integrals and Elevation Angles in Plain Words](theory/integral-intuition.md) です。

## 式

画素の位置 $C$（ビュー空間）、法線 $\mathbf{n}$、サンプル $i$ で読んだ <strong>遮蔽物の面の位置</strong> $C_i$ とします。ベクトル $\mathbf{v}_i = C_i - C$ です。

$$
A(C) = \left[\, \max\!\left(0,\ 1 - \frac{2\sigma}{s} \sum_{i=1}^{s} \frac{\max\!\left(0,\ \mathbf{v}_i\cdot\mathbf{n} + z_C\,\beta\right)}{\mathbf{v}_i\cdot\mathbf{v}_i + \epsilon}\right) \right]^{k}
$$

記号を 1 つずつ説明します。

- $A(C)$: 画素 $C$ の AO です。1 が遮蔽なし、0 が真っ暗です。
- $s$: サンプル数です（9〜13 程度）。$\frac{1}{s}$ は、サンプルの平均を取るためです。
- $\mathbf{v}_i\cdot\mathbf{n}$: ベクトル $\mathbf{v}_i$ の法線方向の成分です。正ならサンプルは面の上側にあり、遮蔽物になりえます。$\mathbf{v}_i$ が法線に近い向きなほど大きく、重みが増えます（コサイン重みの代わり）。
- $\mathbf{v}_i\cdot\mathbf{v}_i$: 距離の 2 乗です。遠い遮蔽物の寄与を、距離の 2 乗に反比例して弱めます。
- $z_C\,\beta$: バイアスです。$z_C$ は $C$ の深度（カメラからの距離）で、遠いほど大きくなり、深度の精度の悪化に対応します。$\beta$ は、その比例定数です。
- $\epsilon$: 0 除算を防ぐ小さな値です（0.0001 など）。サンプルが $C$ にほぼ重なったとき、分母が 0 になるのを防ぎます。
- $\sigma$: 強度（intensity）です。大きいほど暗くなります。
- $k$: コントラスト（べき乗）です。$A$ は 0〜1 なので、$k$ を大きくするほど、暗い所が濃くなります。
- 係数 $2$: 論文の式の定数です。$\sigma$ と合わせて、全体の強さを決めます。

読み方は、「1 から、周りの点の遮り具合の平均（強さ $\sigma$ 倍）を引き、0 未満は 0 に切って、べき乗でコントラストを付けたもの」です。

なぜこの形か。分子の $\mathbf{v}_i\cdot\mathbf{n}$ は、サンプルが法線に近い向きにあるほど大きい値で、積分の $\cos\theta$ に当たります。分母は距離の 2 乗なので、遠い遮蔽物の寄与が自然に弱まります。そのため、半球 SSAO のような範囲チェックを別に書かなくて済みます。

数値で追います。$s = 9$、$\sigma = 1$、$\beta = 0.001$、$z_C = 5$、$\epsilon = 0.0001$、$k = 1$ とし、9 個のうち 1 個だけが遮蔽物を拾った場合を見ます（残りの項は 0 とします）。バイアスは $z_C\beta = 0.005$ です。

- 距離 0.5 で真正面（$\mathbf{v}\cdot\mathbf{n} = 0.5$、$\mathbf{v}\cdot\mathbf{v} = 0.25$）: 項は $0.505 / 0.2501 \approx 2.02$。$A = 1 - \frac{2}{9}\times 2.02 \approx 0.55$。$k = 2$ なら $0.55^2 \approx 0.30$ です。
- 距離 0.5 で斜め 60°（$\mathbf{v}\cdot\mathbf{n} = 0.25$）: 項は約 1.02。$A \approx 0.77$。
- 距離 0.5 で真横（平らな面。$\mathbf{v}\cdot\mathbf{n} = 0$）: 項は $0.005 / 0.2501 \approx 0.02$。$A \approx 0.996$。バイアスのおかげで、ほぼ 1 のままです。
- 距離 2 で真正面（$\mathbf{v}\cdot\mathbf{n} = 2$、$\mathbf{v}\cdot\mathbf{v} = 4$）: 項は約 0.50。$A \approx 0.89$。距離が 4 倍になると、影響は約 4 分の 1 です。

<!-- fig:alchemy-weight:begin -->

<svg class="fig illust motion" data-fig="alchemy-weight" viewBox="0 0 780 400" role="img"><rect x="0" y="0" width="780" height="400" rx="14" fill="#ffffff"/>
<defs><marker id="arr-alchemy-weight" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="20" y="28" text-anchor="start" style="font-size:17px;font-weight:700;fill:#1f2937">1 つの遮蔽物の効き方: 正面で近いほど強い（cosθ ÷ 距離）</text>
<rect x="70" y="70" width="640" height="240" fill="#ffffff" stroke="#94a3b8" stroke-width="1.5"/>
<line x1="230.0" y1="70" x2="230.0" y2="310" stroke="#e2e8f0" stroke-width="1"/>
<line x1="70" y1="130.0" x2="710" y2="130.0" stroke="#e2e8f0" stroke-width="1"/>
<line x1="390.0" y1="70" x2="390.0" y2="310" stroke="#e2e8f0" stroke-width="1"/>
<line x1="70" y1="190.0" x2="710" y2="190.0" stroke="#e2e8f0" stroke-width="1"/>
<line x1="550.0" y1="70" x2="550.0" y2="310" stroke="#e2e8f0" stroke-width="1"/>
<line x1="70" y1="250.0" x2="710" y2="250.0" stroke="#e2e8f0" stroke-width="1"/>
<text x="70" y="62" text-anchor="start" style="font-size:12px;font-weight:500;fill:#64748b">遮蔽の強さ（相対）</text>
<text x="710" y="346" text-anchor="end" style="font-size:12px;font-weight:500;fill:#64748b">法線からの角度 θ (°)</text>
<path d="M70.0,310.0 L77.11,308.01 L84.22,306.01 L91.33,304.03 L98.44,302.05 L105.56,300.08 L112.67,298.12 L119.78,296.18 L126.89,294.25 L134.0,292.34 L141.11,290.46 L148.22,288.59 L155.33,286.76 L162.44,284.95 L169.56,283.17 L176.67,281.43 L183.78,279.72 L190.89,278.05 L198.0,276.41 L205.11,274.82 L212.22,273.27 L219.33,271.76 L226.44,270.31 L233.56,268.89 L240.67,267.53 L247.78,266.23 L254.89,264.97 L262.0,263.77 L269.11,262.63 L276.22,261.54 L283.33,260.51 L290.44,259.55 L297.56,258.64 L304.67,257.8 L311.78,257.02 L318.89,256.3 L326.0,255.65 L333.11,255.07 L340.22,254.55 L347.33,254.11 L354.44,253.73 L361.56,253.41 L368.67,253.17 L375.78,253.0 L382.89,252.89 L390.0,252.86 L397.11,252.89 L404.22,253.0 L411.33,253.17 L418.44,253.41 L425.56,253.73 L432.67,254.11 L439.78,254.55 L446.89,255.07 L454.0,255.65 L461.11,256.3 L468.22,257.02 L475.33,257.8 L482.44,258.64 L489.56,259.55 L496.67,260.51 L503.78,261.54 L510.89,262.63 L518.0,263.77 L525.11,264.97 L532.22,266.23 L539.33,267.53 L546.44,268.89 L553.56,270.31 L560.67,271.76 L567.78,273.27 L574.89,274.82 L582.0,276.41 L589.11,278.05 L596.22,279.72 L603.33,281.43 L610.44,283.17 L617.56,284.95 L624.67,286.76 L631.78,288.59 L638.89,290.46 L646.0,292.34 L653.11,294.25 L660.22,296.18 L667.33,298.12 L674.44,300.08 L681.56,302.05 L688.67,304.03 L695.78,306.01 L702.89,308.01 L710.0,310.0" fill="none" stroke="#2563eb" stroke-width="4" opacity="0"><animate attributeName="opacity" dur="12.5s" repeatCount="indefinite" keyTimes="0.0000;0.0797;0.0800;1.0000" values="0;0;1;1"/></path>
<text x="77.11" y="244.86" text-anchor="start" style="font-size:12px;font-weight:700;fill:#2563eb" opacity="0">距離 1.0<animate attributeName="opacity" dur="12.5s" repeatCount="indefinite" keyTimes="0.0000;0.0797;0.0800;1.0000" values="0;0;1;1"/></text>
<path d="M70.0,310.0 L77.11,306.01 L84.22,302.03 L91.33,298.05 L98.44,294.09 L105.56,290.15 L112.67,286.24 L119.78,282.35 L126.89,278.5 L134.0,274.68 L141.11,270.91 L148.22,267.19 L155.33,263.52 L162.44,259.9 L169.56,256.35 L176.67,252.86 L183.78,249.44 L190.89,246.09 L198.0,242.82 L205.11,239.64 L212.22,236.54 L219.33,233.53 L226.44,230.61 L233.56,227.79 L240.67,225.07 L247.78,222.45 L254.89,219.94 L262.0,217.54 L269.11,215.25 L276.22,213.08 L283.33,211.03 L290.44,209.09 L297.56,207.28 L304.67,205.59 L311.78,204.04 L318.89,202.61 L326.0,201.31 L333.11,200.14 L340.22,199.11 L347.33,198.21 L354.44,197.45 L361.56,196.83 L368.67,196.34 L375.78,195.99 L382.89,195.78 L390.0,195.71 L397.11,195.78 L404.22,195.99 L411.33,196.34 L418.44,196.83 L425.56,197.45 L432.67,198.21 L439.78,199.11 L446.89,200.14 L454.0,201.31 L461.11,202.61 L468.22,204.04 L475.33,205.59 L482.44,207.28 L489.56,209.09 L496.67,211.03 L503.78,213.08 L510.89,215.25 L518.0,217.54 L525.11,219.94 L532.22,222.45 L539.33,225.07 L546.44,227.79 L553.56,230.61 L560.67,233.53 L567.78,236.54 L574.89,239.64 L582.0,242.82 L589.11,246.09 L596.22,249.44 L603.33,252.86 L610.44,256.35 L617.56,259.9 L624.67,263.52 L631.78,267.19 L638.89,270.91 L646.0,274.68 L653.11,278.5 L660.22,282.35 L667.33,286.24 L674.44,290.15 L681.56,294.09 L688.67,298.05 L695.78,302.03 L702.89,306.01 L710.0,310.0" fill="none" stroke="#2ea043" stroke-width="4" opacity="0"><animate attributeName="opacity" dur="12.5s" repeatCount="indefinite" keyTimes="0.0000;0.3197;0.3200;1.0000" values="0;0;1;1"/></path>
<text x="77.11" y="187.71" text-anchor="start" style="font-size:12px;font-weight:700;fill:#2ea043" opacity="0">距離 0.5<animate attributeName="opacity" dur="12.5s" repeatCount="indefinite" keyTimes="0.0000;0.3197;0.3200;1.0000" values="0;0;1;1"/></text>
<path d="M70.0,310.0 L77.11,302.02 L84.22,294.06 L91.33,286.11 L98.44,278.19 L105.56,270.31 L112.67,262.48 L119.78,254.7 L126.89,247.0 L134.0,239.37 L141.11,231.82 L148.22,224.38 L155.33,217.03 L162.44,209.8 L169.56,202.69 L176.67,195.71 L183.78,188.88 L190.89,182.18 L198.0,175.65 L205.11,169.28 L212.22,163.08 L219.33,157.06 L226.44,151.22 L233.56,145.58 L240.67,140.14 L247.78,134.9 L254.89,129.88 L262.0,125.08 L269.11,120.51 L276.22,116.16 L283.33,112.05 L290.44,108.18 L297.56,104.56 L304.67,101.19 L311.78,98.07 L318.89,95.21 L326.0,92.62 L333.11,90.28 L340.22,88.22 L347.33,86.42 L354.44,84.9 L361.56,83.65 L368.67,82.68 L375.78,81.99 L382.89,81.57 L390.0,81.43 L397.11,81.57 L404.22,81.99 L411.33,82.68 L418.44,83.65 L425.56,84.9 L432.67,86.42 L439.78,88.22 L446.89,90.28 L454.0,92.62 L461.11,95.21 L468.22,98.07 L475.33,101.19 L482.44,104.56 L489.56,108.18 L496.67,112.05 L503.78,116.16 L510.89,120.51 L518.0,125.08 L525.11,129.88 L532.22,134.9 L539.33,140.14 L546.44,145.58 L553.56,151.22 L560.67,157.06 L567.78,163.08 L574.89,169.28 L582.0,175.65 L589.11,182.18 L596.22,188.88 L603.33,195.71 L610.44,202.69 L617.56,209.8 L624.67,217.03 L631.78,224.38 L638.89,231.82 L646.0,239.37 L653.11,247.0 L660.22,254.7 L667.33,262.48 L674.44,270.31 L681.56,278.19 L688.67,286.11 L695.78,294.06 L702.89,302.02 L710.0,310.0" fill="none" stroke="#e5484d" stroke-width="4" opacity="0"><animate attributeName="opacity" dur="12.5s" repeatCount="indefinite" keyTimes="0.0000;0.5597;0.5600;1.0000" values="0;0;1;1"/></path>
<text x="77.11" y="73.43" text-anchor="start" style="font-size:12px;font-weight:700;fill:#e5484d" opacity="0">距離 0.25<animate attributeName="opacity" dur="12.5s" repeatCount="indefinite" keyTimes="0.0000;0.5597;0.5600;1.0000" values="0;0;1;1"/></text>
<text x="390" y="360" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">式: max(0, v·n) ÷ (v·v) ≒ cosθ ÷ 距離<animate attributeName="opacity" dur="12.5s" repeatCount="indefinite" keyTimes="0.0000;0.0797;0.0800;1.0000" values="1;1;0;0"/></text>
<text x="390" y="360" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">距離 1: 真上（θ = 0）で最大 1<animate attributeName="opacity" dur="12.5s" repeatCount="indefinite" keyTimes="0.0000;0.0797;0.0800;0.3197;0.3200;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="360" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">距離 0.5: 2 倍強い<animate attributeName="opacity" dur="12.5s" repeatCount="indefinite" keyTimes="0.0000;0.3197;0.3200;0.5597;0.5600;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="360" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">距離 0.25: 4 倍強い。横（θ = ±90°）はどれも 0<animate attributeName="opacity" dur="12.5s" repeatCount="indefinite" keyTimes="0.0000;0.5597;0.5600;1.0000;1.0000" values="0;0;1;1;0"/></text>
</svg>

<!-- fig:alchemy-weight:end -->

### 各項の意味

遮蔽物の点 $q$ が点 $p$ を遮る強さを $\dfrac{\max(0,\ \mathbf{v}\cdot\mathbf{n} + z\beta)}{\mathbf{v}\cdot\mathbf{v} + \epsilon}$ と近似しています。これを分解して眺めます。

分子の $\mathbf{v}\cdot\mathbf{n}$ は $\lvert\mathbf{v}\rvert\cos\theta$ と同じです。$q$ の方向が法線に近い（$\cos\theta$ が大きい）ほど $q$ は $p$ の「真上」に近い位置にあり、強く遮ります。これが[理論](theory/index.md)に出てきたコサイン重みに相当します。分母の $\mathbf{v}\cdot\mathbf{v}$ は距離の 2 乗なので、遠い遮蔽物ほど急激に弱まります。分子と分母を合わせるとおおよそ $\cos\theta / \lvert\mathbf{v}\rvert$ になり近く、かつ法線方向にある遮蔽物ほど強く寄与するという直感に合った重みが得られます。$\max(0, \cdots)$ は面の下側（$\mathbf{v}\cdot\mathbf{n} < 0$）にある点は遮蔽物でないとして 0 にします。

つまり、「遮蔽物の表面の点 1 つ 1 つが、p をどれだけ暗くするか」を近い・正面ほど大きくなる式で足し合わせているわけです。

!!! note "導出について"
    論文では AO の積分を方向についての積分から、面の点についての和に書き換えいくつかの近似（遮蔽物の面が p を向いていると仮定する、距離の逆数で近似するなど）を重ねて、この式を導いています。途中の近似を受け入れれば実装は簡単な式 1 つです。式の詳しい導出は論文（参考を参照）を見てください。

### バイアス $\beta$ の役割

平らな面では面上の別の点 $q$ の $\mathbf{v}$ は、面と平行です。$\mathbf{v}\cdot\mathbf{n}$ は 0 に近いはずですが、深度の誤差でわずかに正になり自己遮蔽（平らな面が暗くなる）を起こします。

$\mathbf{v}\cdot\mathbf{n} + z\beta$ の $\beta$ を $\mathbf{v}\cdot\mathbf{n}$ の誤差より大きくすると、平らな面では全体が 0 以下になり $\max(0, \cdots)$ で切り捨てられます。$z$ を掛けるのは遠いほど深度の誤差が大きいためです。

## サンプルの配置：画面上の螺旋

<strong>画面上</strong>で画素の周りに螺旋状にサンプルを置きます。

$$
\alpha_i = \frac{i + 0.5}{s},\qquad \theta_i = 2\pi\,\alpha_i\,\tau + \varphi,\qquad \text{位置} = \mathbf{u} + (R'\alpha_i)\,(\cos\theta_i,\ \sin\theta_i)
$$

- $\mathbf{u}$: 画素の画面上の位置です。サンプルはこの点の周りに置きます。
- $R'$: 画面上の半径（ピクセル）です。ビュー空間の半径 $R$ を距離で割って、画面の大きさにします。$R' = R \cdot (\text{画面の大きさの係数}) / z$ です。
- $\alpha_i$: 0〜1 の値です。$i + 0.5$ とすることで、中心から外へ等間隔に、両端（0 と 1）を避けて並べます。
- $\theta_i$: サンプルの向き（ラジアン）です。$\alpha_i$ に比例して回るので、螺旋になります。
- $\tau$: 螺旋の巻き数です（論文の例ではサンプル 9 個に対し 7 回転）。サンプルの方向がばらつくようにします。
- $\varphi$: 画素ごとのランダムな回転角です（ハッシュ等で作る）。ノイズとして後で消します。

読み方は、「中心から外へ半径を増やしながら、少しずつ向きを回してサンプルを並べる」です。

数値で追います。$s = 9$、$\tau = 7$、$\varphi = 0$、$R = 0.5\,\mathrm{m}$、係数 1000、$z = 5\,\mathrm{m}$ とすると、$R' = 0.5 \times 1000 / 5 = 100$ ピクセルです（$z = 10$ なら 50 ピクセル）。

- $i = 0$: $\alpha \approx 0.056$、向き 140°、中心から約 5.6 ピクセルの所です。
- $i = 4$: $\alpha = 0.5$、向き $7\pi$（= 180°）、中心から 50 ピクセルで、左（$-x$）の方向です。
- $i = 8$: $\alpha \approx 0.944$、向き 220°、中心から約 94 ピクセルの所です。

半径は等間隔で増えます。向きは 1 つ進むごとに 280°（$2\pi\tau/s$）回るので、隣り合うサンプルが同じ方向に並びません。

画面上で一定の大きさではなく、ビュー空間の半径 R が一定になるように近い所は画面上で大きく、遠い所は小さくサンプルを広げます。

```hlsl
float AlchemyAO(float2 uv, float3 c, float3 n) {
  float screen_radius = radius * projection_scale / c.z;
  float angle0 = Hash(uv) * 6.2831853;

  float sum = 0.0;
  for (int i = 0; i < kSamples; ++i) {
    float alpha = (i + 0.5) / kSamples;
    float angle = alpha * kTurns * 6.2831853 + angle0;
    float2 offset = float2(cos(angle), sin(angle)) * (screen_radius * alpha);

    float2 suv = uv + offset * texel_size;
    float3 q = ViewPositionFromDepth(suv);
    float3 v = q - c;

    sum += max(0.0, dot(v, n) + c.z * beta) / (dot(v, v) + epsilon);
  }

  float a = max(0.0, 1.0 - 2.0 * sigma * sum / kSamples);
  return pow(a, contrast);
}
```

- `Hash(uv)`: 画素ごとのランダム値。ハッシュの出来でノイズの質が変わる（[AO Filtering](filtering/index.md)）
- `ViewPositionFromDepth`: 深度から位置を復元（[Crytek SSAO](ssao-crytek.md)）。ポイント サンプリング
- `pow(a, contrast)`: `k` 乗でコントラストを調整
- `2σ/s`: 式の係数をまとめたもの。`σ` で全体の強さを決める

## 後処理

Alchemy AO は <strong>サンプルが少ない（9 個前後）</strong>のでノイズが残ります。分離可能なバイラテラル ブラー（横 → 縦）で、深度を考慮して滑らかにします（[フィルタ](filtering/index.md)）。

## 長所と短所

Alchemy AO の長所は判定に if がなく連続なので、少ないサンプルでもきれいに仕上がることです。自己遮蔽の対策（β）と遠い遮蔽物の弱めが式に入っているため、別に範囲チェックを書く必要がありません。導出が公開されているのでパラメータの意味が明確で、実装も短く済みます。

短所は半径が大きいときにサンプルが画面の遠くに散ってキャッシュが効かず遅くなることです。ハローは完全には消えません。法線が必要で（深度からの復元もできます）、コサイン重みや可視性の扱いは近似です。

## 次の方式

半径が大きいときの遅さは深度のミップで遠いサンプルを粗く読む [SAO](sao.md) で解決されます。地平線を直接扱いたいなら[HBAO](hbao.md) と [GTAO](gtao.md) に進みます。

## よくあるミス

??? failure "`β` を小さくしすぎて、平らな面が縞状に暗くなる"
    β を大きくします（0.001〜0.01 程度から調整）。

??? failure "`v·n` を正規化した v で計算して、距離の効きが失われる"
    式は<strong>正規化していない v</strong> で計算します（`v·v` の項が距離の弱めになる）。

??? failure "螺旋の半径を画面上で固定して、遠い物の AO が大きすぎる"
    ビュー空間の半径 R を距離で割って、画面の半径に変換します。

??? failure "`ε` を入れずサンプルが p と同じ位置で NaN"
    `v·v + ε` にします。

## これだけ覚える

!!! abstract "まとめ"
    - [x] Alchemy AO ＝ <strong>AO の積分から導いた式をサンプル点ごとに足す</strong>方式
    - [x] 式は`max(0, v·n + zβ) / (v·v + ε)` の和。if がなく連続
    - [x] 近く法線方向にある遮蔽物ほど強く効く（cosθ / 距離）
    - [x] サンプルは画面上の螺旋。半径はビュー空間で一定になるよう距離で割る
    - [x] 弱点は半径が大きいときの遅さ（→ SAO）

## 参考

- McGuire, Osman, Bukowski, Hennessy, "The Alchemy Screen-Space Ambient Obscurance Algorithm", High-Performance Graphics 2011
- McGuire, Mara, Luebke, "Scalable Ambient Obscurance", High-Performance Graphics 2012
- Zhukov, Iones, Kronin, "An Ambient Light Illumination Model", Rendering Techniques '98（Eurographics Workshop on Rendering 1998）（obscurance の原典）

## 関連ページ

- [Ambient Occlusion (AO)](index.md)
- [Hemisphere SSAO](ssao-hemisphere.md)
- [SAO（Scalable AO）](sao.md)
- [AO Filtering](filtering/index.md)
- [AO Theory](theory/index.md)
