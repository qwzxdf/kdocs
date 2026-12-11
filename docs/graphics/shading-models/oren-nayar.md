---
title: Oren-Nayar
tags:
  - 描画
---

# Oren-Nayar

粘土の壺や月はランバートの式で描くと実物と違って見えます。ランバートの球は中心が明るく縁へ向かってどんどん暗くなります。ところが満月は縁まで同じ明るさの平らな円盤に見えます。ざらざらした壁や布も光の側から見ると、ランバートの予想より明るく返ってきます。Oren-Nayar（オーレン・ネイヤー）は、この違いを「表面の細かい凹凸」で説明する拡散反射のモデルです。粗さを 1 つのパラメーター σ で表し、σ を 0 にするとランバートに戻ります。

!!! tip "ポイント"
    - ランバートは「どこから見ても同じ明るさ」と仮定します。粗い面では見る向きが光の向きに近いほど明るくなります。
    - 粗い面をランバートの面でできた無数の V 字の溝の集まりと考えます。粗さ σ は溝の面の傾きの標準偏差です（ラジアン）。
    - 簡略式は <strong>$A + B\,\max(0,\cos(\phi_r-\phi_i))\sin\alpha\tan\beta$</strong> を、ランバートの $\cos\theta_i$ に掛けるだけです。$A$ と $B$ は σ だけで決まります。
    - σ = 0 なら $A=1$、$B=0$ でランバートと一致します。
    - ランバートと違って、視線 V が要ります。法線・光・視線の 3 つが揃うのでピクセルシェーダーで計算します。
    - 鏡面反射（ハイライト）は含みません。拡散の部分だけを置き換えるモデルです。

## ランバートで足りない場面

ランバートの面はどの方向から見ても同じ明るさです。明るさは $\cos\theta_i$（光と法線の角度）だけで決まり視線は式に出てきません。

論文の著者らは円柱の形をした粘土の壺を視線と同じ向きの光で撮影しています。ランバートで描くと円柱の縁へ向かって暗くなります。ところが実物は縁の直前までほとんど一定の明るさでした。壺にはハイライトも出ていないので、原因は鏡面反射ではありません。論文はその原因を表面の粗さに求めています。

粗い面を遠くから見ると 1 画素の中に向きの違う無数の微小な面が入ります。1 つ 1 つの面がランバートでも集めた結果はランバートになりません。これがこのモデルの出発点です。

## 粗い面を V 字の溝の集まりと考える

論文は表面を「長い対称な V 字の溝」の集まりと考えます。溝の両側の面はランバートの面です。光源から見て片方の面は光に向いて明るく、もう片方は斜めで暗くなります。

<svg class="fig flow" viewBox="0 0 940 350" role="img" aria-label="V 字の溝のモデル：見る向きで明るい面の見える割合が変わる"><defs><marker id="on1a" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" text-anchor="start" class="fig-title" style="font-size:13px;font-weight:700">粗い面は、微小な V 字の溝の集まりと考える（ランバートの面でできた溝）</text><text x="14" y="50" text-anchor="start" style="font-size:13px;font-weight:700">視線 A：光と反対側から見る</text><polyline points="40,120 110,120 190,200 270,120 340,120" fill="none" stroke="currentColor" stroke-width="3"/><line x1="110" y1="120" x2="190" y2="200" stroke="#e5a828" stroke-width="5"/><line x1="190" y1="200" x2="270" y2="120" stroke="#7a7f8a" stroke-width="5"/><text x="104" y="170" text-anchor="end" style="font-size:12px">左の面</text><text x="276" y="170" text-anchor="start" style="font-size:12px">右の面</text><line x1="300" y1="60" x2="265.0" y2="120.62" stroke="#e5a828" stroke-width="2" marker-end="url(#on1a)"/><line x1="328" y1="60" x2="293.0" y2="120.62" stroke="#e5a828" stroke-width="2" marker-end="url(#on1a)"/><line x1="356" y1="60" x2="321.0" y2="120.62" stroke="#e5a828" stroke-width="2" marker-end="url(#on1a)"/><text x="345" y="66" text-anchor="start" style="font-size:12px">光</text><line x1="157.50808638406147" y1="120.7292010253387" x2="183.1595971334866" y2="191.20614758428184" stroke="#4c8bf5" stroke-width="2" marker-end="url(#on1a)"/><text x="154.08788495080478" y="107.33227481747961" text-anchor="middle" style="font-size:12px;fill:#4c8bf5">視線</text><text x="40" y="246" text-anchor="start" style="font-size:12px">見える面積の比（隠れを無視した見積もり）</text><rect x="40" y="254" width="96.0" height="22" fill="rgba(229,170,40,0.28)" stroke="#e5a828" stroke-width="2"/><rect x="136.0" y="254" width="204.0" height="22" fill="rgba(122,127,138,0.35)" stroke="#7a7f8a" stroke-width="2"/><text x="88.0" y="270" text-anchor="middle" style="font-size:12px">明るい面 32%</text><text x="238.0" y="270" text-anchor="middle" style="font-size:12px">暗い面 68%</text><text x="40" y="304" text-anchor="start" style="font-size:13px;font-weight:700">平均の明るさ ≈ 0.48</text><text x="484" y="50" text-anchor="start" style="font-size:13px;font-weight:700">視線 B：光の側から見る</text><polyline points="510,120 580,120 660,200 740,120 810,120" fill="none" stroke="currentColor" stroke-width="3"/><line x1="580" y1="120" x2="660" y2="200" stroke="#e5a828" stroke-width="5"/><line x1="660" y1="200" x2="740" y2="120" stroke="#7a7f8a" stroke-width="5"/><text x="574" y="170" text-anchor="end" style="font-size:12px">左の面</text><text x="746" y="170" text-anchor="start" style="font-size:12px">右の面</text><line x1="770" y1="60" x2="735.0" y2="120.62" stroke="#e5a828" stroke-width="2" marker-end="url(#on1a)"/><line x1="798" y1="60" x2="763.0" y2="120.62" stroke="#e5a828" stroke-width="2" marker-end="url(#on1a)"/><line x1="826" y1="60" x2="791.0" y2="120.62" stroke="#e5a828" stroke-width="2" marker-end="url(#on1a)"/><text x="815" y="66" text-anchor="start" style="font-size:12px">光</text><line x1="692.4919136159385" y1="120.7292010253387" x2="666.8404028665134" y2="191.20614758428184" stroke="#4c8bf5" stroke-width="2" marker-end="url(#on1a)"/><text x="695.9121150491952" y="107.33227481747961" text-anchor="middle" style="font-size:12px;fill:#4c8bf5">視線</text><text x="510" y="246" text-anchor="start" style="font-size:12px">見える面積の比（隠れを無視した見積もり）</text><rect x="510" y="254" width="204.0" height="22" fill="rgba(229,170,40,0.28)" stroke="#e5a828" stroke-width="2"/><rect x="714.0" y="254" width="96.0" height="22" fill="rgba(122,127,138,0.35)" stroke="#7a7f8a" stroke-width="2"/><text x="612.0" y="270" text-anchor="middle" style="font-size:12px">明るい面 68%</text><text x="762.0" y="270" text-anchor="middle" style="font-size:12px">暗い面 32%</text><text x="510" y="304" text-anchor="start" style="font-size:13px;font-weight:700">平均の明るさ ≈ 0.74</text><text x="14" y="336" text-anchor="start" style="font-size:12px">平らなランバート面なら、どちらから見ても同じ 0.87（光の入射角 30°）。粗い面は、光の側から見るほど明るい。</text></svg>

図は溝を 1 つだけ取り出したものです。光を右の上から当てると左の面が光にほぼ正対して明るく、右の面は斜めで暗くなります。

視線 A のように光と反対の側から見ると、左の明るい面は斜めに見えるので、見える面積が小さくなります。暗い右の面が見える面積の大半を占めます。視線 B のように光の側へ近づくと明るい面が大きく見えて、全体が明るくなります。論文はこの「見る向きが光の向きに近づくほど明るい」という性質を粗い拡散面が本質的にランバートでない理由として挙げています。

図の数字は面の向きだけから見積もった値です。左の面は光との角度が 15°（$\cos 15^\circ \approx 0.97$）、右の面は 75°（$\cos 75^\circ \approx 0.26$）です。20° ずれた視線では見える面積の比が $\cos$ の値に比例するので、視線 A は明るい面が 32%、視線 B は 68% になります。平均の明るさは視線 A で $0.32\times0.97+0.68\times0.26\approx 0.48$、視線 B で $0.68\times0.97+0.32\times0.26\approx 0.74$ です。平らなランバートの面ならどちらも $\cos30^\circ\approx0.87$ で同じです。隠れ・影・溝の中での反射は無視したごく粗い見積もりです。論文のモデルはこれらも式に入れています。

### 粗さ σ の意味

溝の面の傾きはそろっていません。論文は面の傾きが「平均 0 の正規分布」に従うと仮定して、その標準偏差を σ と呼びます。σ が 0 なら全部の面が水平で、ただの平らな面です。σ が大きいほど傾いた面が増えて、ごつごつします。

論文の図ではσ を 0°・10°・20°・40° と度で示しています。式に入れるときはラジアンにします。$40^\circ \approx 0.70$ rad です。度のまま $A$・$B$ に入れると、$\sigma^2$ が 1600 のような数になって、粗さが無限大の極限（$A=0.5$、$B=0.45$）に張り付きます。

## 式

論文には積分を数値で評価する完全な式とそれを近似した式、さらに簡略した式があります。ここでは、ゲームで使われる簡略式を先に読みます。

$$
L_r = \frac{\rho}{\pi}\,E_0\cos\theta_i\,\Bigl(A + B\,\max\bigl(0,\cos(\phi_r-\phi_i)\bigr)\,\sin\alpha\,\tan\beta\Bigr)
$$

$$
A = 1.0 - 0.5\,\frac{\sigma^2}{\sigma^2 + 0.33},\qquad B = 0.45\,\frac{\sigma^2}{\sigma^2 + 0.09}
$$

$$
\alpha = \max(\theta_i,\theta_r),\qquad \beta = \min(\theta_i,\theta_r)
$$

記号を 1 つずつ説明します。添え字の $i$ は入ってくる光（in）、$r$ は見る側（reflect）です。

- $L_r$: 視線の向きへ出ていく光の量（放射輝度）です。ピクセルの色の元になります。
- $\rho$: 反射率（albedo）です。0〜1 で入った光のうち何割を拡散で返すかを表します。
- $E_0$: 光が面に垂直に当たったときの光の強さ（放射照度）です。ライトの色と強さに当たります。
- $\theta_i$: 法線と光の向き L のなす角です。0° が真上からの光で 90° が真横です。
- $\theta_r$: 法線と視線の向き V のなす角です。
- $\phi_i$、$\phi_r$: 光と視線を面の上へ射影したときの向き（方位角）です。差 $\phi_r-\phi_i$ が 0° なら光と視線は面の同じ側にあります。180° なら反対側です。
- $\sigma$: 粗さです。溝の面の傾きの標準偏差で単位はラジアンです。0 以上で実用では 0 〜 1 くらいです。
- $A$、$B$: σ だけで決まる係数です。$A$ は角度に関係なく掛かる基本の明るさです。$B$ は「光と視線が近いほど明るい」効果の強さです。
- $\alpha$、$\beta$: $\theta_i$ と $\theta_r$ の大きいほうと小さいほうです。後で説明するとおり$\sin\alpha\tan\beta$ は、見る角度の効果を表す項です。
- $\pi$: ランバートの $\rho/\pi$ と同じで、半球全体への反射の合計が入射を超えないようにする係数です。

式全体の読み方は「ランバートの $\rho/\pi\,E_0\cos\theta_i$ に、粗さと見る向きで決まる補正 $(A+B\cdots)$ を掛けたもの」です。補正の部分が 1 ならランバートです。

### σ = 0 でランバートになること

$\sigma=0$ を代入します。$A=1-0=1$、$B=0$ です。補正は $1+0=1$ になり$L_r=\frac{\rho}{\pi}E_0\cos\theta_i$ が残ります。ランバートそのものです。論文も簡略式がランバートに帰着することを書いています。

<svg class="fig flow" viewBox="0 0 780 360" role="img" aria-label="係数 A と B の変化"><defs><marker id="on4a" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" text-anchor="start" class="fig-title" style="font-size:13px;font-weight:700">係数 A と B は、σ（ラジアン）で決まる</text><rect x="70" y="50" width="670" height="240" fill="none" stroke="currentColor" stroke-opacity="0.5"/><line x1="70.0" y1="50" x2="70.0" y2="290" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="70.0" y="308" text-anchor="middle" style="font-size:11px">0</text><line x1="181.66666666666669" y1="50" x2="181.66666666666669" y2="290" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="181.66666666666669" y="308" text-anchor="middle" style="font-size:11px">0.2</text><line x1="293.33333333333337" y1="50" x2="293.33333333333337" y2="290" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="293.33333333333337" y="308" text-anchor="middle" style="font-size:11px">0.4</text><line x1="405.0" y1="50" x2="405.0" y2="290" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="405.0" y="308" text-anchor="middle" style="font-size:11px">0.6</text><line x1="516.6666666666667" y1="50" x2="516.6666666666667" y2="290" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="516.6666666666667" y="308" text-anchor="middle" style="font-size:11px">0.8</text><line x1="628.3333333333334" y1="50" x2="628.3333333333334" y2="290" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="628.3333333333334" y="308" text-anchor="middle" style="font-size:11px">1</text><line x1="740.0" y1="50" x2="740.0" y2="290" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="740.0" y="308" text-anchor="middle" style="font-size:11px">1.2</text><line x1="70" y1="290.0" x2="740" y2="290.0" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="62" y="294.0" text-anchor="end" style="font-size:11px">0</text><line x1="70" y1="232.85714285714286" x2="740" y2="232.85714285714286" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="62" y="236.85714285714286" text-anchor="end" style="font-size:11px">0.25</text><line x1="70" y1="175.71428571428572" x2="740" y2="175.71428571428572" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="62" y="179.71428571428572" text-anchor="end" style="font-size:11px">0.5</text><line x1="70" y1="118.57142857142856" x2="740" y2="118.57142857142856" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="62" y="122.57142857142856" text-anchor="end" style="font-size:11px">0.75</text><line x1="70" y1="61.428571428571445" x2="740" y2="61.428571428571445" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="62" y="65.42857142857144" text-anchor="end" style="font-size:11px">1</text><text x="740" y="330" text-anchor="end" style="font-size:12px">σ（ラジアン。0.5 ≈ 29°、0.7 ≈ 40°）</text><text x="70" y="42" text-anchor="start" style="font-size:12px">係数の値</text><polyline points="70.0,61.4 75.6,61.5 81.2,61.6 86.8,61.7 92.3,62.0 97.9,62.3 103.5,62.7 109.1,63.1 114.7,63.6 120.2,64.2 125.8,64.8 131.4,65.5 137.0,66.2 142.6,67.0 148.2,67.8 153.8,68.7 159.3,69.7 164.9,70.6 170.5,71.6 176.1,72.7 181.7,73.8 187.2,74.9 192.8,76.0 198.4,77.2 204.0,78.4 209.6,79.6 215.2,80.9 220.8,82.1 226.3,83.4 231.9,84.6 237.5,85.9 243.1,87.2 248.7,88.5 254.3,89.8 259.8,91.1 265.4,92.4 271.0,93.7 276.6,94.9 282.2,96.2 287.8,97.5 293.3,98.7 298.9,100.0 304.5,101.2 310.1,102.5 315.7,103.7 321.2,104.9 326.8,106.1 332.4,107.3 338.0,108.4 343.6,109.6 349.2,110.7 354.8,111.8 360.3,112.9 365.9,114.0 371.5,115.0 377.1,116.1 382.7,117.1 388.2,118.1 393.8,119.1 399.4,120.1 405.0,121.1 410.6,122.0 416.2,122.9 421.8,123.8 427.3,124.7 432.9,125.6 438.5,126.5 444.1,127.3 449.7,128.1 455.2,128.9 460.8,129.7 466.4,130.5 472.0,131.3 477.6,132.0 483.2,132.7 488.8,133.5 494.3,134.2 499.9,134.8 505.5,135.5 511.1,136.2 516.7,136.8 522.2,137.5 527.8,138.1 533.4,138.7 539.0,139.3 544.6,139.9 550.2,140.5 555.8,141.0 561.3,141.6 566.9,142.1 572.5,142.6 578.1,143.1 583.7,143.7 589.2,144.2 594.8,144.6 600.4,145.1 606.0,145.6 611.6,146.0 617.2,146.5 622.8,146.9 628.3,147.4 633.9,147.8 639.5,148.2 645.1,148.6 650.7,149.0 656.3,149.4 661.8,149.8 667.4,150.1 673.0,150.5 678.6,150.9 684.2,151.2 689.8,151.6 695.3,151.9 700.9,152.2 706.5,152.6 712.1,152.9 717.7,153.2 723.2,153.5 728.8,153.8 734.4,154.1 740.0,154.4" fill="none" stroke="#4c8bf5" stroke-width="3"/><text x="237.5" y="70.57142857142858" text-anchor="start" style="font-size:12px;font-weight:700;fill:#4c8bf5">A（σ = 0 で 1：ランバートそのもの）</text><polyline points="70.0,290.0 75.6,289.9 81.2,289.5 86.8,289.0 92.3,288.2 97.9,287.2 103.5,286.0 109.1,284.7 114.7,283.2 120.2,281.5 125.8,279.7 131.4,277.8 137.0,275.8 142.6,273.7 148.2,271.6 153.8,269.4 159.3,267.2 164.9,265.0 170.5,262.8 176.1,260.6 181.7,258.4 187.2,256.2 192.8,254.0 198.4,251.9 204.0,249.9 209.6,247.8 215.2,245.9 220.8,244.0 226.3,242.1 231.9,240.3 237.5,238.6 243.1,236.9 248.7,235.3 254.3,233.7 259.8,232.2 265.4,230.7 271.0,229.3 276.6,227.9 282.2,226.6 287.8,225.4 293.3,224.2 298.9,223.0 304.5,221.9 310.1,220.8 315.7,219.8 321.2,218.8 326.8,217.8 332.4,216.9 338.0,216.0 343.6,215.2 349.2,214.4 354.8,213.6 360.3,212.8 365.9,212.1 371.5,211.4 377.1,210.7 382.7,210.1 388.2,209.5 393.8,208.9 399.4,208.3 405.0,207.7 410.6,207.2 416.2,206.7 421.8,206.2 427.3,205.7 432.9,205.2 438.5,204.8 444.1,204.3 449.7,203.9 455.2,203.5 460.8,203.1 466.4,202.7 472.0,202.4 477.6,202.0 483.2,201.7 488.8,201.3 494.3,201.0 499.9,200.7 505.5,200.4 511.1,200.1 516.7,199.8 522.2,199.6 527.8,199.3 533.4,199.0 539.0,198.8 544.6,198.5 550.2,198.3 555.8,198.1 561.3,197.9 566.9,197.6 572.5,197.4 578.1,197.2 583.7,197.0 589.2,196.8 594.8,196.7 600.4,196.5 606.0,196.3 611.6,196.1 617.2,196.0 622.8,195.8 628.3,195.6 633.9,195.5 639.5,195.3 645.1,195.2 650.7,195.0 656.3,194.9 661.8,194.8 667.4,194.6 673.0,194.5 678.6,194.4 684.2,194.3 689.8,194.1 695.3,194.0 700.9,193.9 706.5,193.8 712.1,193.7 717.7,193.6 723.2,193.5 728.8,193.4 734.4,193.3 740.0,193.2" fill="none" stroke="#e5484d" stroke-width="3"/><text x="416.1666666666667" y="253.42857142857144" text-anchor="start" style="font-size:12px;font-weight:700;fill:#e5484d">B（σ = 0 で 0：角度による補正なし）</text><text x="734.4166666666667" y="166.57142857142856" text-anchor="end" style="font-size:12px">A は 0.5 へ</text><text x="734.4166666666667" y="203.14285714285714" text-anchor="end" style="font-size:12px">B は 0.45 へ</text></svg>

σ を大きくすると$A$ は 1 から 0.5 へ$B$ は 0 から 0.45 へ向かいます。$\sigma^2/(\sigma^2+\text{定数})$ の形は、σ が 0 付近では $\sigma^2$ に比例して立ち上がり大きくなると 1 に頭打ちになります。どれだけ粗くしても補正が際限なく大きくなったり$A$ が負になったりしないための形です。$A$ の定数 0.33 と $B$ の定数 0.09 は、論文が数値積分の結果に合わせて決めた値で、導出ではありません。

### $\sin\alpha\tan\beta$ と $\cos(\phi_r-\phi_i)$ の意味

$B$ に掛かる項は「光と視線が、面の上でどれだけ近いか」を測っています。

$\cos(\phi_r-\phi_i)$ は、光と視線が面の同じ側にあるときに正、反対の側にあるときに負です。負のときは $\max(0,\cdot)$ で 0 にするので、補正は $A$ だけになります。つまり、光と反対の側から見ると$A$ に落ち着いて、暗くなります（図の視線 A）。

$\sin\alpha\tan\beta$ は、2 つの角度が大きいほど大きくなる項です。光が真上（$\theta_i=0$）なら$\sin\alpha\tan\beta$ は $\sin\theta_r\tan0=0$ なので、補正は $A$ のままです。論文が「入射角が小さいときはランバートに近い」と述べた性質に対応します。入射角も視角も大きい（光も視線も斜め）ほどこの項が効いて、明るさが持ち上がります。

### 数値で追う

$\sigma=0.5$（約 29°）、$\theta_i=60^\circ$、$\theta_r=30^\circ$、光と視線が面の同じ側（$\cos(\phi_r-\phi_i)=1$）の場合です。

1. $\sigma^2=0.25$ です。
2. $A = 1-0.5\times0.25/(0.25+0.33) = 1-0.125/0.58 \approx 0.785$ です。
3. $B = 0.45\times0.25/(0.25+0.09) = 0.1125/0.34 \approx 0.331$ です。
4. $\alpha=60^\circ$、$\beta=30^\circ$ なので、$\sin\alpha\tan\beta = 0.866\times0.577 = 0.5$ です。
5. 補正は $0.785+0.331\times0.5\approx0.950$ です。$\cos\theta_i=0.5$ を掛けると、ランバートの 0.5 に対して 0.475 です。

同じ条件で視線を光の反対側（$\phi_r-\phi_i=180^\circ$）に置くと、$\max(0,-1)=0$ なので補正は $A=0.785$ で、$0.5\times0.785\approx0.39$ です。反対に光と視線を同じ向き（$\theta_i=\theta_r=60^\circ$）に置くと、$\sin60^\circ\tan60^\circ=1.5$ なので、補正は $0.785+0.331\times1.5\approx1.28$ です。ランバートの 1.28 倍明るく、$0.5\times1.28=0.64$ になります。3 つの条件で 0.39、0.475、0.64 と並びます。見る向きで明るさが変わる様子が、数字で分かります。

補正が 1 を超えるのはエネルギーが増えたわけではありません。光の側へ多く返す代わりに反対の側への分が減っています。

### 球と壺の見え方

<svg class="fig flow" viewBox="0 0 780 330" role="img" aria-label="球の見え方：粗さが大きいほど、縁まで明るい"><defs><marker id="on2a" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><defs><radialGradient id="on2g0" cx="50%" cy="50%" r="50%"><stop offset="0.000" stop-color="rgb(255,255,255)"/><stop offset="0.083" stop-color="rgb(254,254,254)"/><stop offset="0.167" stop-color="rgb(251,251,251)"/><stop offset="0.250" stop-color="rgb(247,247,247)"/><stop offset="0.333" stop-color="rgb(240,240,240)"/><stop offset="0.417" stop-color="rgb(232,232,232)"/><stop offset="0.500" stop-color="rgb(221,221,221)"/><stop offset="0.583" stop-color="rgb(207,207,207)"/><stop offset="0.667" stop-color="rgb(190,190,190)"/><stop offset="0.750" stop-color="rgb(169,169,169)"/><stop offset="0.833" stop-color="rgb(141,141,141)"/><stop offset="0.917" stop-color="rgb(102,102,102)"/><stop offset="0.999" stop-color="rgb(11,11,11)"/></radialGradient><radialGradient id="on2g1" cx="50%" cy="50%" r="50%"><stop offset="0.000" stop-color="rgb(221,221,221)"/><stop offset="0.083" stop-color="rgb(220,220,220)"/><stop offset="0.167" stop-color="rgb(219,219,219)"/><stop offset="0.250" stop-color="rgb(218,218,218)"/><stop offset="0.333" stop-color="rgb(215,215,215)"/><stop offset="0.417" stop-color="rgb(212,212,212)"/><stop offset="0.500" stop-color="rgb(208,208,208)"/><stop offset="0.583" stop-color="rgb(202,202,202)"/><stop offset="0.667" stop-color="rgb(194,194,194)"/><stop offset="0.750" stop-color="rgb(183,183,183)"/><stop offset="0.833" stop-color="rgb(168,168,168)"/><stop offset="0.917" stop-color="rgb(144,144,144)"/><stop offset="0.999" stop-color="rgb(76,76,76)"/></radialGradient><radialGradient id="on2g2" cx="50%" cy="50%" r="50%"><stop offset="0.000" stop-color="rgb(179,179,179)"/><stop offset="0.083" stop-color="rgb(179,179,179)"/><stop offset="0.167" stop-color="rgb(179,179,179)"/><stop offset="0.250" stop-color="rgb(179,179,179)"/><stop offset="0.333" stop-color="rgb(180,180,180)"/><stop offset="0.417" stop-color="rgb(180,180,180)"/><stop offset="0.500" stop-color="rgb(179,179,179)"/><stop offset="0.583" stop-color="rgb(178,178,178)"/><stop offset="0.667" stop-color="rgb(176,176,176)"/><stop offset="0.750" stop-color="rgb(173,173,173)"/><stop offset="0.833" stop-color="rgb(166,166,166)"/><stop offset="0.917" stop-color="rgb(153,153,153)"/><stop offset="0.999" stop-color="rgb(105,105,105)"/></radialGradient></defs><text x="14" y="22" text-anchor="start" class="fig-title" style="font-size:13px;font-weight:700">同じ球を、視線と同じ向きの光で照らす（左ほど滑らか、右ほど平らに見える）</text><circle cx="130" cy="150" r="90" fill="url(#on2g0)" stroke="#7a7f8a" stroke-width="1.5"/><text x="130" y="264" text-anchor="middle" style="font-size:13px;font-weight:700">σ = 0°（ランバート）</text><text x="130" y="284" text-anchor="middle" style="font-size:12px">中心 1.00　縁の近く（半径の 0.9）0.44</text><circle cx="380" cy="150" r="90" fill="url(#on2g1)" stroke="#7a7f8a" stroke-width="1.5"/><text x="380" y="264" text-anchor="middle" style="font-size:13px;font-weight:700">σ = 20°</text><text x="380" y="284" text-anchor="middle" style="font-size:12px">中心 0.87　縁の近く（半径の 0.9）0.59</text><circle cx="630" cy="150" r="90" fill="url(#on2g2)" stroke="#7a7f8a" stroke-width="1.5"/><text x="630" y="264" text-anchor="middle" style="font-size:13px;font-weight:700">σ = 40°</text><text x="630" y="284" text-anchor="middle" style="font-size:12px">中心 0.70　縁の近く（半径の 0.9）0.61</text></svg>

光と視線が同じ向き（懐中電灯を持って見る状況）では、$\theta_i=\theta_r=\theta$、$\cos(\phi_r-\phi_i)=1$ で、明るさは $\cos\theta\,(A+B\sin\theta\tan\theta)=A\cos\theta+B\sin^2\theta$ と簡単になります。球の中心（$\theta=0$）は $A$、縁（$\theta\to90^\circ$）は $B$ に向かいます。

σ = 40° なら$A\approx0.70$、$B\approx0.38$ です。中心が 0.70、$\theta=60^\circ$ で 0.64、$75^\circ$ で 0.54 とほとんど下がりません。ランバートの $1.0\to0.5\to0.26$ と比べると、平らに見える理由が分かります。論文はこの現象を満月の観測と同じだと述べています。

<svg class="fig flow" viewBox="0 0 780 380" role="img" aria-label="円柱の断面の明るさ：ランバートと Oren-Nayar"><defs><marker id="on3a" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" text-anchor="start" class="fig-title" style="font-size:13px;font-weight:700">円柱（壺）の断面の明るさ：光が視線と同じ向きのとき</text><rect x="70" y="50" width="670" height="260" fill="none" stroke="currentColor" stroke-opacity="0.5"/><line x1="70.0" y1="50" x2="70.0" y2="310" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="70.0" y="328" text-anchor="middle" style="font-size:11px">-1</text><line x1="237.5" y1="50" x2="237.5" y2="310" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="237.5" y="328" text-anchor="middle" style="font-size:11px">-0.5</text><line x1="405.0" y1="50" x2="405.0" y2="310" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="405.0" y="328" text-anchor="middle" style="font-size:11px">0</text><line x1="572.5" y1="50" x2="572.5" y2="310" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="572.5" y="328" text-anchor="middle" style="font-size:11px">0.5</text><line x1="740.0" y1="50" x2="740.0" y2="310" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="740.0" y="328" text-anchor="middle" style="font-size:11px">1</text><line x1="70" y1="310.0" x2="740" y2="310.0" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="62" y="314.0" text-anchor="end" style="font-size:11px">0</text><line x1="70" y1="248.0952380952381" x2="740" y2="248.0952380952381" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="62" y="252.0952380952381" text-anchor="end" style="font-size:11px">0.25</text><line x1="70" y1="186.1904761904762" x2="740" y2="186.1904761904762" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="62" y="190.1904761904762" text-anchor="end" style="font-size:11px">0.5</text><line x1="70" y1="124.28571428571428" x2="740" y2="124.28571428571428" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="62" y="128.28571428571428" text-anchor="end" style="font-size:11px">0.75</text><line x1="70" y1="62.38095238095241" x2="740" y2="62.38095238095241" stroke="rgba(128,128,128,0.25)" stroke-width="1"/><text x="62" y="66.38095238095241" text-anchor="end" style="font-size:11px">1</text><text x="740" y="350" text-anchor="end" style="font-size:12px">円柱の上の位置（-1 は左の縁、0 は中央、1 は右の縁）</text><text x="70" y="42" text-anchor="start" style="font-size:12px">明るさ（ρ/π × E0 を 1 としたときの値）</text><polyline points="80.1,249.8 86.5,233.1 93.0,219.7 99.5,208.3 106.0,198.3 112.5,189.2 119.0,181.0 125.5,173.4 132.0,166.4 138.5,159.9 145.0,153.8 151.5,148.1 158.0,142.7 164.5,137.6 171.0,132.8 177.5,128.2 184.0,123.9 190.5,119.8 197.0,115.9 203.5,112.2 210.0,108.6 216.5,105.3 223.0,102.1 229.5,99.1 236.0,96.2 242.5,93.5 249.0,90.9 255.5,88.4 262.0,86.1 268.5,83.9 275.0,81.8 281.5,79.8 288.0,78.0 294.5,76.2 301.0,74.6 307.5,73.1 314.0,71.7 320.5,70.4 327.0,69.2 333.5,68.1 340.0,67.1 346.5,66.2 353.0,65.4 359.5,64.7 366.0,64.1 372.5,63.5 379.0,63.1 385.5,62.8 392.0,62.6 398.5,62.4 405.0,62.4 411.5,62.4 418.0,62.6 424.5,62.8 431.0,63.1 437.5,63.5 444.0,64.1 450.5,64.7 457.0,65.4 463.5,66.2 470.0,67.1 476.5,68.1 483.0,69.2 489.5,70.4 496.0,71.7 502.5,73.1 509.0,74.6 515.5,76.2 522.0,78.0 528.5,79.8 535.0,81.8 541.5,83.9 548.0,86.1 554.5,88.4 561.0,90.9 567.5,93.5 574.0,96.2 580.5,99.1 587.0,102.1 593.5,105.3 600.0,108.6 606.5,112.2 613.0,115.9 619.5,119.8 626.0,123.9 632.5,128.2 639.0,132.8 645.5,137.6 652.0,142.7 658.5,148.1 665.0,153.8 671.5,159.9 678.0,166.4 684.5,173.4 691.0,181.0 697.5,189.2 704.0,198.3 710.5,208.3 717.0,219.7 723.5,233.1 730.0,249.8" fill="none" stroke="#e5484d" stroke-width="3"/><text x="103.5" y="206.0" text-anchor="start" style="font-size:12px;font-weight:700;fill:#e5484d">ランバート</text><polyline points="80.1,179.2 86.5,171.1 93.0,165.1 99.5,160.4 106.0,156.7 112.5,153.6 119.0,150.9 125.5,148.7 132.0,146.8 138.5,145.2 145.0,143.7 151.5,142.5 158.0,141.5 164.5,140.5 171.0,139.7 177.5,139.0 184.0,138.5 190.5,137.9 197.0,137.5 203.5,137.1 210.0,136.8 216.5,136.5 223.0,136.3 229.5,136.1 236.0,136.0 242.5,135.9 249.0,135.8 255.5,135.7 262.0,135.7 268.5,135.7 275.0,135.7 281.5,135.7 288.0,135.7 294.5,135.7 301.0,135.7 307.5,135.8 314.0,135.8 320.5,135.8 327.0,135.9 333.5,135.9 340.0,136.0 346.5,136.0 353.0,136.0 359.5,136.1 366.0,136.1 372.5,136.1 379.0,136.2 385.5,136.2 392.0,136.2 398.5,136.2 405.0,136.2 411.5,136.2 418.0,136.2 424.5,136.2 431.0,136.2 437.5,136.1 444.0,136.1 450.5,136.1 457.0,136.0 463.5,136.0 470.0,136.0 476.5,135.9 483.0,135.9 489.5,135.8 496.0,135.8 502.5,135.8 509.0,135.7 515.5,135.7 522.0,135.7 528.5,135.7 535.0,135.7 541.5,135.7 548.0,135.7 554.5,135.7 561.0,135.8 567.5,135.9 574.0,136.0 580.5,136.1 587.0,136.3 593.5,136.5 600.0,136.8 606.5,137.1 613.0,137.5 619.5,137.9 626.0,138.5 632.5,139.0 639.0,139.7 645.5,140.5 652.0,141.5 658.5,142.5 665.0,143.7 671.5,145.2 678.0,146.8 684.5,148.7 691.0,150.9 697.5,153.6 704.0,156.7 710.5,160.4 717.0,165.1 723.5,171.1 730.0,179.2" fill="none" stroke="#4c8bf5" stroke-width="3"/><text x="338.0" y="161.42857142857144" text-anchor="start" style="font-size:12px;font-weight:700;fill:#4c8bf5">Oren-Nayar（σ = 40°、簡略式）</text><text x="405.0" y="280.2857142857143" text-anchor="middle" style="font-size:12px">縁へ向かって、ランバートは 0 まで落ちる。</text><text x="405.0" y="300.0952380952381" text-anchor="middle" style="font-size:12px">簡略式は 0.38 で止まる（論文の完全な式と実物は、縁の直前で急に落ちる）。</text></svg>

円柱の断面で比べるとランバートは縁で 0 まで落ちますが、簡略式は縁でも $B$ の値（σ = 40° で 0.38）を保ちます。論文は実物の壺が縁のごく近くで急に暗くなることを示しており完全な式（次の節）はその落ち込みも再現するとしています。簡略式は縁のごく近くで実物より明るく出る近似です。

## 完全な式と簡略式の違い

論文の式（27）は直接光の成分を 3 つの係数 $C_1$・$C_2$・$C_3$ で表します。簡略式の $A$ は $C_1$ に$B$ は $C_2$ にそのまま対応します。

完全な式との違いは次の 2 点です。論文は数値積分した結果を見ながら、それぞれの影響を調べています。

- $C_3$ の項を捨てます。論文はシミュレーションの結果、$C_3$ の寄与が小さいと述べています。$C_3$ は$\sigma^2/(\sigma^2+0.09)$ を含む係数に、2 つの角度の積を含む項を掛けたものです。このページでは式の全体を転記していません。
- 溝の面どうしの反射（相互反射）の成分を捨てます。論文の式（28）がこの成分で、$\rho^2$ に比例します。反射率が高い面ほどこの成分が効きます。

さらに論文は、完全な式で光と視線が反対の側（$\cos(\phi_r-\phi_i)<0$）にあるとき、$C_2$ の形を変えています。簡略式はこの場合を 0 にして $A$ だけにしています。

論文の脚注には相互反射を省いた分を埋める方法として、$A$ の定数 0.33 を 0.57 に置き換えると、ある程度補えると書いてあります。これは論文の記述でありほかのゲームエンジンの実装がその値を使っているかどうかは、このページでは確かめていません。

論文はまた完全な式を RenderMan のシェーダーとして実装したと述べています。簡略式は「高い精度が必要でない用途に実用的」という位置づけです。ゲームでは 1 画素ごとに何度も実行するので、簡略式を使うのが普通です。

## HLSL で実装する

DirectX 11（Shader Model 5）で、簡略式を実装します。ランバートのシェーダーと並べて、差を見ます。座標系は左手系・Y-up、行ベクトルです。

### 定数バッファと頂点シェーダー

```hlsl
cbuffer Transform : register(b0) {
  row_major float4x4 world;
  row_major float4x4 world_inverse_transpose;  // 法線用（非一様スケールでも垂直を保つ）
  row_major float4x4 view_proj;
};

cbuffer Light : register(b1) {
  float3 light_direction;   // 面から光源へ向かう向き
  float pad0;
  float3 light_color;       // E0 に当たる。π はここに含める（後述）
  float pad1;
  float3 camera_position;   // ワールド座標。視線 V を作るのに使う
  float pad2;
};

cbuffer Material : register(b2) {
  float3 albedo;            // ρ。0〜1
  float oren_a;             // A。σ だけで決まるので C++ で計算して渡す
  float3 ambient_color;
  float oren_b;             // B
};
```

`Transform` はランバートと同じです。ここでの違いは `Material` で粗さ σ そのものではなく、$A$ と $B$ を渡す点です。σ の式（割り算が 2 つ）をピクセルごとに計算するのは無駄で、$A$ と $B$ はマテリアルごとに 1 回だけ決まるからです。

```hlsl
struct VsInput {
  float3 position : POSITION;
  float3 normal : NORMAL;
};

struct VsOutput {
  float4 position : SV_POSITION;
  float3 world_position : TEXCOORD0;   // 視線 V の計算に使う
  float3 normal : TEXCOORD1;
};

VsOutput VSMain(VsInput input) {
  VsOutput output;
  float4 world_pos = mul(float4(input.position, 1.0f), world);
  output.position = mul(world_pos, view_proj);
  output.world_position = world_pos.xyz;
  output.normal = mul(input.normal, (float3x3)world_inverse_transpose);
  return output;
}
```

頂点シェーダーは法線とワールド座標を渡すだけです。ランバートでは視線が要らないので、ワールド座標は通常は渡しません。Oren-Nayar では V が要るので、ワールド座標を補間してピクセルシェーダーで `camera_position` との差を取ります。

### C++ 側で A と B を計算する

```cpp
// sigma はラジアン。0 でランバート、大きいほど粗い。
void ComputeOrenNayar(float sigma, float* a, float* b) {
  const float s2 = sigma * sigma;
  *a = 1.0f - 0.5f * s2 / (s2 + 0.33f);
  *b = 0.45f * s2 / (s2 + 0.09f);
}

// 例: 度で持っているなら、ラジアンにしてから渡す。
// ComputeOrenNayar(DirectX::XMConvertToRadians(30.0f), &cb.oren_a, &cb.oren_b);
```

アーティストには度で調整させるほうが分かりやすいので、保存は度で行ってこの関数に渡す直前でラジアンに直します。

### 補正係数の関数

```hlsl
// 戻り値は A + B * max(0, cos(φr - φi)) * sin(α) * tan(β)。
// n, l, v はいずれも長さ 1 のベクトル（ワールド空間）。
float OrenNayarFactor(float3 n, float3 l, float3 v) {
  float n_dot_l = dot(n, l);                    // cos(θi)
  float n_dot_v = max(dot(n, v), 1e-4f);        // cos(θr)。0 割り防止の下限は足した
```

`n_dot_v` は面が真横を向くとき（$\theta_r\to90^\circ$）に 0 へ近づきます。後で $\tan\beta$ の分母に入るので、0 になると無限大です。そこで、小さい下限を足しています。論文の式にはない処理です。

```hlsl
  // θ が大きいほど cos は小さい。α = 大きいほうの角度、β = 小さいほうの角度。
  float cos_alpha = min(n_dot_l, n_dot_v);
  float cos_beta = max(n_dot_l, n_dot_v);
  float sin_alpha = sqrt(saturate(1.0f - cos_alpha * cos_alpha));
  float tan_beta = sqrt(saturate(1.0f - cos_beta * cos_beta)) / max(cos_beta, 1e-4f);
```

角度そのものを `acos` で求めるより cos から $\sin=\sqrt{1-\cos^2}$ と $\tan=\sin/\cos$ を作るほうが軽く、精度も落ちません。`saturate` は丸め誤差で $1-\cos^2$ がわずかに負になって、`sqrt` が NaN になるのを防ぎます。

```hlsl
  // 光と視線を、面の上へ射影して、そのなす角の cos を求める（cos(φr - φi)）。
  float3 l_perp = l - n * n_dot_l;
  float3 v_perp = v - n * n_dot_v;
  float cos_phi = dot(l_perp, v_perp)
                * rsqrt(max(dot(l_perp, l_perp) * dot(v_perp, v_perp), 1e-8f));
  cos_phi = max(cos_phi, 0.0f);   // 反対の側（cos が負）は 0。論文の簡略式の max(0, ...)

  return oren_a + oren_b * cos_phi * sin_alpha * tan_beta;
}
```

法線の成分を引いた $\mathbf{l}-\mathbf{n}(\mathbf{n}\cdot\mathbf{l})$ が、面の上に射影した光の向きです。2 つの射影ベクトルを正規化した内積が、方位角の差の cos です。光が真上（$l_\perp=0$）のときは、割り算の下が 0 に近づきますが、分子も 0 なので `cos_phi` は 0 になり補正は $A$ だけです。下限 `1e-8` はこの 0/0 を避けるために足しました。

### ピクセルシェーダー

```hlsl
float4 PSLambert(VsOutput input) : SV_TARGET {
  float3 n = normalize(input.normal);
  float3 l = normalize(light_direction);
  float n_dot_l = saturate(dot(n, l));
  float3 color = albedo * (ambient_color + light_color * n_dot_l);
  return float4(color, 1.0f);
}

float4 PSOrenNayar(VsOutput input) : SV_TARGET {
  float3 n = normalize(input.normal);                       // 補間で長さがずれる
  float3 l = normalize(light_direction);
  float3 v = normalize(camera_position - input.world_position);
  float n_dot_l = saturate(dot(n, l));
  float3 diffuse = light_color * n_dot_l * OrenNayarFactor(n, l, v);
  float3 color = albedo * (ambient_color + diffuse);
  return float4(color, 1.0f);
}
```

`PSOrenNayar` の違いは `n_dot_l` に `OrenNayarFactor` を掛けただけです。論文の $\rho/\pi\,E_0\cos\theta_i\,(\cdots)$ のうち、$\rho$ は `albedo`、$E_0$ は `light_color`、$\cos\theta_i$ は `n_dot_l` です。$1/\pi$ は掛けていません。このサイトの[法線とライティング](../../3d/lighting-normals.md)のランバートに揃えて、$\pi$ をライトの強さに含める前提にしています。$\pi$ を掛けるかどうかをランバートとの比較で食い違えると、明るさが 3.14 倍ずれるので、どちらかにそろえます。

この HLSL は `fxc`（Shader Model 5.0、`vs_5_0` と `ps_5_0`）でコンパイルして、エラーと警告が出ないことを確かめました。実行して画面の色を確かめたわけではありません。補正係数の値は C++ と同じ式で、上の数値例の 0.950 と 1.281 を手計算と照らして確かめています。

### ライトが複数あるとき

補正係数は光の向き L に依存します。ライトが複数ならライトごとに係数を求めて足します。視線 V と法線 N はライトによらないので、ループの外で 1 回だけ求めます。

```hlsl
#define MAX_LIGHTS 4

cbuffer Lights : register(b3) {
  float4 light_directions[MAX_LIGHTS];   // xyz: 面から光源へ向かう向き（正規化済み）
  float4 light_colors[MAX_LIGHTS];       // xyz: 色 × 強さ（E0）
  uint light_count;                      // 実際に使う数。MAX_LIGHTS 以下
  float3 pad3;
};

float4 PSOrenNayarMulti(VsOutput input) : SV_TARGET {
  float3 n = normalize(input.normal);
  float3 v = normalize(camera_position - input.world_position);   // 視線はライトによらない

  float3 diffuse = 0.0f;
  [loop] for (uint i = 0; i < light_count; ++i) {
    float3 l = normalize(light_directions[i].xyz);
    float n_dot_l = saturate(dot(n, l));
    // ライトごとに、l と v の位置関係が違うので、補正係数もライトごとに求める
    diffuse += light_colors[i].rgb * n_dot_l * OrenNayarFactor(n, l, v);
  }
  return float4(albedo * (ambient_color + diffuse), 1.0f);
}
```

`light_count` は C++ 側が実際に使うライトの数です。`[loop]` を付けるのは回数がシェーダーの外で決まるので、展開せずループとして残させるためです。ライト 1 つあたりの追加コストは `OrenNayarFactor` 1 回分（`sqrt` 2 回・割り算 1 回・`rsqrt` 1 回ほど）です。この追加分はライトの数に比例して増えます。コンパイルした範囲は前の節と同じく `fxc` の `ps_5_0` で、エラーと警告が出ないことまでです。

## ほかのモデルと比べる

ランバートは式が最も軽く視線が要りません。Oren-Nayar は法線・光・視線から 2 つの cos と 1 つの tan を作る分、ピクセルごとの計算が増えます。`sqrt` が 2 回、割り算が 1 回、`rsqrt` が 1 回ほど加わりますが、ライトが少なければ画面全体で見て大きな負担にはなりません。

見た目が変わるのは粗い面（月・粘土・布・石膏・砂）を光の側から見る場面です。光と視線が近いほどランバートとの差が大きくなります。逆に、光が真上から当たり視線も正面に近いなら補正はほぼ $A$ だけなので、ランバートを少し暗くしたものにしかなりません。

[PBR](../../3d/pbr.md) のページの拡散項はランバート（$\mathrm{albedo}/\pi$ に $k_D$ を掛けたもの）です。Oren-Nayar を使うならこの拡散項を置き換えます。鏡面の項（Cook-Torrance）は、そのまま残せます。ただし、PBR の粗さ（roughness）と σ は別の量です。1 つのスライダーで両方を動かすなら対応を自分で決めます。両者の対応や拡散項に粗さを入れた他のモデルの式は、このページでは扱っていません。

## よくあるミス

??? failure "σ を度のまま式に入れて、全部が暗く平らになる"
    $A$・$B$ の式はラジアンの σ を想定しています。度のまま 30 を入れると $\sigma^2=900$ で、$A\approx0.5$、$B\approx0.45$ に張り付きます。ほとんど粗さが最大の見た目になるので、全体が暗くのっぺりします。`XMConvertToRadians` でラジアンにしてから渡します。

??? failure "縁や真横を向いた面に白い点やノイズが出る"
    $\tan\beta$ は$\cos\beta\to0$（面が真横）で発散します。`max(cos_beta, 1e-4)` のような下限を入れないと 0 割りで無限大や NaN が出ます。補間で法線が少しずれた画素でも起こるので、下限はほぼ必須です。

??? failure "ハイライトが出ない"
    このモデルは拡散反射だけで、鏡面反射を含みません。鏡面の項は[Blinn-Phong](blinn-phong.md) や [PBR](../../3d/pbr.md) の鏡面項を別に足します。

??? failure "ランバートの結果と並べたら、全体の明るさが 3 倍ずれた"
    論文の式には $1/\pi$ が入っています。ランバート側が $\pi$ を省いているのに、Oren-Nayar だけ $\pi$ で割ると、約 3.14 分の 1 になります。逆なら 3.14 倍です。両方をそろえます。

??? failure "光と反対の側から見ると、真っ暗になる"
    $\max(0,\cos(\phi_r-\phi_i))$ を外して、負のまま足すと補正が $A$ より小さくなって暗く沈みます。`cos_phi` は 0 で止めます。

## 参考資料

読めた資料と読めなかった資料を分けて書きます。

読めた資料:

- Michael Oren, Shree K. Nayar, "Generalization of Lambert's Reflectance Model", Proceedings of SIGGRAPH '94, pp. 239–246, 1994. 本文全体（15 ページ）を PDF から取り出して読みました。この節で扱ったのは V 字の溝のモデル、ガウス分布の傾き完全な式（27）〜（29）、簡略式（30）、係数 $A$・$B$、実験（壁の石膏、サンドペーパー、砂）、壺と球の画像、満月への言及です。式の記号はテキスト抽出で一部が崩れていたので、式（30）の読み取りは図の説明（σ = 40°、ρ = 0.90、θi = 75° など）とσ = 0 でランバートになるという本文の記述に照らして確かめました。

読めなかった範囲:

- 論文の付録（付録 A・B の導出）と完全な式 $C_2$・$C_3$ の細かい形（式（27）の係数の全体）は、式の記号が崩れていて確実に読み取れませんでした。このページではその中身を書いていません。
- 論文の図（グラフ）の数値は画像なので読んでいません。実験の測定値との定量的な一致は論文の記述を要約したにとどまります。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 粗い拡散面はランバートと違って、見る向きが光に近いほど明るい。粗さ σ（ラジアン）が大きいほど球が平らに見える
    - [x] 簡略式はランバートに $A + B\max(0,\cos\Delta\phi)\sin\alpha\tan\beta$ を掛ける。$A$、$B$ は σ だけで決まりσ = 0 でランバート
    - [x] 視線が要る。$\tan\beta$ の 0 割りを防ぐ下限とσ のラジアン変換を忘れない

## 関連ページ

- [Lambert](lambert.md)
- [Half Lambert](half-lambert.md)
- [Phong](phong.md)
- [Blinn-Phong](blinn-phong.md)
- [Flat, Gouraud, and Phong Shading](shading-interpolation.md)
- [法線とライティング](../../3d/lighting-normals.md)
- [PBR（物理ベースレンダリング）](../../3d/pbr.md)
