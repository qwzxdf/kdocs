---
title: VSM, ESM and MSM
tags:
  - 描画
---

# VSM, ESM and MSM

<strong>通常のシャドウ マップは深度を比べる「0 か 1」の判定</strong>なので、そのままぼかす（フィルタする）と深度の平均になってしまい正しい影になりません。VSM 系は深度でなく「深度の統計（平均と二乗の平均）」を保存し、統計から「影の割合」を計算することで、シャドウ マップ自体をフィルタ（ぼかし）できます。柔らかい影が安く得られる反面、光漏れという独特の欠点があります。このセクションでは VSM の仕組み・光漏れ・ESM・EVSM・MSM・比較を 1 つずつ別のページで説明します。

## 発想：深度でなく統計を保存する
PCF が<strong>平均できない</strong>理由は深度を平均してから比べると、誤ることでした。VSM は「ある範囲の深度の分布」を平均 μ と 2 乗平均の 2 つの数で、保存します。これらは平均（ぼかし）しても意味が保たれる量です。

保存する量は 2 つです。$M_1 = E[z]$ は深度の平均、$M_2 = E[z^2]$ は深度の 2 乗の平均です。この 2 つから分散 $\sigma^2 = M_2 - M_1^2$ が求まります。

分散は次のとおりです。

$$
\sigma^2 = M_2 - M_1^2
$$

式の記号は、次のとおりです。

- $z$: シャドウ マップの 1 テクセルに書かれた深度です。0〜1 の値で、光に近いほど小さくなります。
- $E[\cdot]$: ぼかしの範囲（フィルターの範囲）での平均です。$E[z]$ は範囲の深度の平均、$E[z^2]$ は 2 乗の平均です。
- $M_1$, $M_2$: 1 次と 2 次のモーメントです。テクスチャの 2 チャンネルに保存して、フィルターで平均する値です。
- $\sigma^2$: 範囲の深度の分散です。深度がそろっている平らな面では 0 で、手前の物と奥の地面が混ざる縁では大きくなります。

読み方は、「ばらつき ＝ 2 乗の平均 − 平均の 2 乗」です。

この形は、分散の定義 $E[(z-\mu)^2]$ を展開すると出ます。$E[z^2 - 2\mu z + \mu^2] = E[z^2] - 2\mu E[z] + \mu^2 = M_2 - M_1^2$ です（$\mu = M_1$）。平均はぼかして求められるので、この形に直すと、$z$ と $z^2$ を書いてぼかすだけで、分散まで得られます。

数字で追います。16 サンプルのうち、手前の物の深度が 0.4 で 6 個、奥の地面の深度が 0.8 で 10 個とします。$M_1 = (6 \times 0.4 + 10 \times 0.8)/16 = 0.65$、$M_2 = (6 \times 0.16 + 10 \times 0.64)/16 = 0.46$ なので、$\sigma^2 = 0.46 - 0.65^2 = 0.0375$ です。全部が 0.8 の平らな面なら $M_1 = 0.8$、$M_2 = 0.64$ で $\sigma^2 = 0$ です。

シャドウ マップに深度 $z$ と $z^2$ を書きぼかし（平均）をすれば範囲の $M_1$・$M_2$ が得られます。ぼかしても統計としての意味が保たれるのがポイントです。

<!-- fig:vsm-chebyshev:begin -->

<svg class="fig illust motion" data-fig="vsm-chebyshev" viewBox="0 0 960 540" role="img"><rect x="0" y="0" width="960" height="540" rx="14" fill="#ffffff"/>
<defs><marker id="arr-vsm-chebyshev" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="30" y="32" text-anchor="start" style="font-size:22px;font-weight:700;fill:#1f2937">分散シャドウ マップ(VSM): 深度の平均と分散だけ覚えて、チェビシェフの不等式で「光が届く割合の上限」を出す</text>
<text x="30" y="52" text-anchor="start" style="font-size:13px;font-weight:500;fill:#64748b">フィルター範囲の 16 サンプルの深度が手前の物(0.4)6 個と、奥の地面(0.8)10 個。受ける点の深度 t を 0.2 → 1.0 に動かす</text>
<rect x="30" y="96" width="480" height="170" fill="#ffffff" stroke="#2563eb" stroke-width="1.8" rx="6"/>
<text x="30" y="86" text-anchor="start" style="font-size:15px;font-weight:700;fill:#2563eb">① 16 個のサンプルの深度(棒 = 1 個)</text>
<rect x="48" y="206.0" width="22" height="44.0" fill="#fca5a5" stroke="#64748b" stroke-width="1"/>
<rect x="75" y="206.0" width="22" height="44.0" fill="#fca5a5" stroke="#64748b" stroke-width="1"/>
<rect x="102" y="206.0" width="22" height="44.0" fill="#fca5a5" stroke="#64748b" stroke-width="1"/>
<rect x="129" y="206.0" width="22" height="44.0" fill="#fca5a5" stroke="#64748b" stroke-width="1"/>
<rect x="156" y="206.0" width="22" height="44.0" fill="#fca5a5" stroke="#64748b" stroke-width="1"/>
<rect x="183" y="206.0" width="22" height="44.0" fill="#fca5a5" stroke="#64748b" stroke-width="1"/>
<rect x="210" y="162.0" width="22" height="88.0" fill="#93c5fd" stroke="#64748b" stroke-width="1"/>
<rect x="237" y="162.0" width="22" height="88.0" fill="#93c5fd" stroke="#64748b" stroke-width="1"/>
<rect x="264" y="162.0" width="22" height="88.0" fill="#93c5fd" stroke="#64748b" stroke-width="1"/>
<rect x="291" y="162.0" width="22" height="88.0" fill="#93c5fd" stroke="#64748b" stroke-width="1"/>
<rect x="318" y="162.0" width="22" height="88.0" fill="#93c5fd" stroke="#64748b" stroke-width="1"/>
<rect x="345" y="162.0" width="22" height="88.0" fill="#93c5fd" stroke="#64748b" stroke-width="1"/>
<rect x="372" y="162.0" width="22" height="88.0" fill="#93c5fd" stroke="#64748b" stroke-width="1"/>
<rect x="399" y="162.0" width="22" height="88.0" fill="#93c5fd" stroke="#64748b" stroke-width="1"/>
<rect x="426" y="162.0" width="22" height="88.0" fill="#93c5fd" stroke="#64748b" stroke-width="1"/>
<rect x="453" y="162.0" width="22" height="88.0" fill="#93c5fd" stroke="#64748b" stroke-width="1"/>
<text x="48" y="118" text-anchor="start" style="font-size:12px;font-weight:500;fill:#64748b">赤 = 手前の物(深度 0.4)、青 = 奥の地面(0.8)</text>
<line x1="40" y1="178.5" x2="490" y2="178.5" stroke="#2ea043" stroke-width="2.5" stroke-dasharray="6 5"/>
<text x="488" y="172.5" text-anchor="end" style="font-size:12px;font-weight:700;fill:#2ea043">平均 μ = 0.650</text>
<rect x="540" y="96" width="390" height="170" fill="#ffffff" stroke="#7c3aed" stroke-width="1.8" rx="6"/>
<text x="540" y="86" text-anchor="start" style="font-size:15px;font-weight:700;fill:#7c3aed">② 覚えておく値は、たった 2 つ</text>
<text x="560" y="130" text-anchor="start" style="font-size:13px;font-weight:500;fill:#64748b">平均(深度の平均)</text>
<text x="560" y="150" text-anchor="start" style="font-size:16px;font-weight:700;fill:#7c3aed">μ = 0.650</text>
<text x="560" y="170" text-anchor="start" style="font-size:13px;font-weight:500;fill:#64748b">2 乗の平均 − 平均の 2 乗</text>
<text x="560" y="190" text-anchor="start" style="font-size:16px;font-weight:700;fill:#7c3aed">分散 σ² = 0.0375</text>
<text x="560" y="210" text-anchor="start" style="font-size:13px;font-weight:500;fill:#64748b">保存するもの</text>
<text x="560" y="230" text-anchor="start" style="font-size:16px;font-weight:700;fill:#7c3aed">(深度, 深度²) の 2 枚</text>
<rect x="30" y="290" width="900" height="190" fill="#ffffff" stroke="#e5484d" stroke-width="1.8" rx="6"/>
<text x="30" y="280" text-anchor="start" style="font-size:15px;font-weight:700;fill:#e5484d">③ 受ける点の深度 t を動かしたときの、光が届く割合</text>
<path d="M70.0,304.0 L90.5,304.0 L111.0,304.0 L131.5,304.0 L152.0,304.0 L172.5,304.0 L193.0,304.0 L213.5,304.0 L234.0,304.0 L254.5,304.0 L275.0,304.0 L295.5,360.25 L316.0,360.25 L336.5,360.25 L357.0,360.25 L377.5,360.25 L398.0,360.25 L418.5,360.25 L439.0,360.25 L459.5,360.25 L480.0,360.25 L500.5,360.25 L521.0,360.25 L541.5,360.25 L562.0,360.25 L582.5,360.25 L603.0,360.25 L623.5,360.25 L644.0,360.25 L664.5,360.25 L685.0,360.25 L705.5,454.0 L726.0,454.0 L746.5,454.0 L767.0,454.0 L787.5,454.0 L808.0,454.0 L828.5,454.0 L849.0,454.0 L869.5,454.0 L890.0,454.0" fill="none" stroke="#2ea043" stroke-width="3.5"/>
<path d="M70.0,304.0 L90.5,304.0 L111.0,304.0 L131.5,304.0 L152.0,304.0 L172.5,304.0 L193.0,304.0 L213.5,304.0 L234.0,304.0 L254.5,304.0 L275.0,304.0 L295.5,304.0 L316.0,304.0 L336.5,304.0 L357.0,304.0 L377.5,304.0 L398.0,304.0 L418.5,304.0 L439.0,304.0 L459.5,304.0 L480.0,304.0 L500.5,304.0 L521.0,304.0 L541.5,304.4 L562.0,307.52 L582.5,313.38 L603.0,321.33 L623.5,330.64 L644.0,340.59 L664.5,350.6 L685.0,360.25 L705.5,369.29 L726.0,377.57 L746.5,385.07 L767.0,391.78 L787.5,397.75 L808.0,403.05 L828.5,407.74 L849.0,411.9 L869.5,415.58 L890.0,418.84" fill="none" stroke="#e5484d" stroke-width="3.5" stroke-dasharray="7 5"/>
<circle cx="86" cy="468" r="6" fill="#2ea043"/>
<text x="96" y="472" text-anchor="start" style="font-size:12px;font-weight:500;fill:#64748b">正解(深度の分布をそのまま数える)</text>
<circle cx="305.79999999999995" cy="468" r="6" fill="#e5484d"/>
<text x="315.79999999999995" y="472" text-anchor="start" style="font-size:12px;font-weight:500;fill:#64748b">VSM(平均と分散から、チェビシェフ)</text>
<circle cx="70.0" cy="304.0" r="6" fill="#2ea043"><animate attributeName="cx" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0667;0.0806;0.0944;0.1083;0.1222;0.1361;0.1500;0.1639;0.1778;0.1917;0.2056;0.2194;0.2333;0.2472;0.2611;0.2750;0.2889;0.3028;0.3167;0.3306;0.3444;0.3583;0.3722;0.3861;0.4000;0.4139;0.4278;0.4417;0.4556;0.4694;0.4833;0.4972;0.5111;0.5250;0.5389;0.5528;0.5667;0.5806;0.5944;0.6083;0.6222;1.0000" values="70;70;90.5;111;131.5;152;172.5;193;213.5;234;254.5;275;295.5;316;336.5;357;377.5;398;418.5;439;459.5;480;500.5;521;541.5;562;582.5;603;623.5;644;664.5;685;705.5;726;746.5;767;787.5;808;828.5;849;869.5;890;890"/><animate attributeName="cy" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0667;0.0806;0.0944;0.1083;0.1222;0.1361;0.1500;0.1639;0.1778;0.1917;0.2056;0.2194;0.2333;0.2472;0.2611;0.2750;0.2889;0.3028;0.3167;0.3306;0.3444;0.3583;0.3722;0.3861;0.4000;0.4139;0.4278;0.4417;0.4556;0.4694;0.4833;0.4972;0.5111;0.5250;0.5389;0.5528;0.5667;0.5806;0.5944;0.6083;0.6222;1.0000" values="304;304;304;304;304;304;304;304;304;304;304;304;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;360.25;454;454;454;454;454;454;454;454;454;454;454"/></circle>
<circle cx="70.0" cy="304.0" r="6" fill="#e5484d"><animate attributeName="cx" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0667;0.0806;0.0944;0.1083;0.1222;0.1361;0.1500;0.1639;0.1778;0.1917;0.2056;0.2194;0.2333;0.2472;0.2611;0.2750;0.2889;0.3028;0.3167;0.3306;0.3444;0.3583;0.3722;0.3861;0.4000;0.4139;0.4278;0.4417;0.4556;0.4694;0.4833;0.4972;0.5111;0.5250;0.5389;0.5528;0.5667;0.5806;0.5944;0.6083;0.6222;1.0000" values="70;70;90.5;111;131.5;152;172.5;193;213.5;234;254.5;275;295.5;316;336.5;357;377.5;398;418.5;439;459.5;480;500.5;521;541.5;562;582.5;603;623.5;644;664.5;685;705.5;726;746.5;767;787.5;808;828.5;849;869.5;890;890"/><animate attributeName="cy" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0667;0.0806;0.0944;0.1083;0.1222;0.1361;0.1500;0.1639;0.1778;0.1917;0.2056;0.2194;0.2333;0.2472;0.2611;0.2750;0.2889;0.3028;0.3167;0.3306;0.3444;0.3583;0.3722;0.3861;0.4000;0.4139;0.4278;0.4417;0.4556;0.4694;0.4833;0.4972;0.5111;0.5250;0.5389;0.5528;0.5667;0.5806;0.5944;0.6083;0.6222;1.0000" values="304;304;304;304;304;304;304;304;304;304;304;304;304;304;304;304;304;304;304;304;304;304;304;304;304.4;307.52;313.38;321.33;330.64;340.59;350.6;360.25;369.29;377.57;385.07;391.78;397.75;403.05;407.74;411.9;415.58;418.84;418.84"/></circle>
<text x="70" y="500" text-anchor="start" style="font-size:13px;font-weight:700;fill:#1f2937" opacity="0">受ける点が手前の物より手前(t ≤ μ)なら、無条件で光が届く<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0665;0.0667;1.0000" values="1;1;0;0"/></text>
<text x="70" y="500" text-anchor="start" style="font-size:13px;font-weight:700;fill:#1f2937" opacity="0">t が 0.4 〜 0.8: 正解は 0.625(奥の 10 個だけ届く)、VSM は それ以上の値(上限)<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.0665;0.0667;0.2887;0.2889;1.0000" values="0;0;1;1;0;0"/></text>
<text x="70" y="500" text-anchor="start" style="font-size:13px;font-weight:700;fill:#1f2937" opacity="0">t &gt; 0.8: 全部の深度より奥 → 正解は 0、VSM は 小さいが 0 ではない<animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.2887;0.2889;0.6220;0.6222;1.0000" values="0;0;1;1;0;0"/></text>
<g opacity="0"><animate attributeName="opacity" dur="22.5s" repeatCount="indefinite" keyTimes="0.0000;0.6665;0.6667;1.0000" values="0;0;1;1"/><rect x="540" y="96" width="390" height="170" rx="12" fill="#fef2f2" stroke="#e5484d" stroke-width="2.5"/>
<text x="556" y="120" text-anchor="start" style="font-size:15px;font-weight:700;fill:#991b1b">VSM は、上限なので、</text>
<text x="556" y="144" text-anchor="start" style="font-size:15px;font-weight:700;fill:#991b1b">本当より明るくなる側にずれる</text>
<text x="556" y="168" text-anchor="start" style="font-size:15px;font-weight:700;fill:#991b1b">最大のずれ 0.56</text>
<text x="556" y="192" text-anchor="start" style="font-size:13px;font-weight:700;fill:#64748b">(光が漏れる = ライト ブリーディング)</text>
</g>
</svg>

<!-- fig:vsm-chebyshev:end -->

## 影の割合：チェビシェフの不等式
受け手の深度を $t$ とします。<strong>範囲の深度の分布</strong>（平均 $\mu$・分散 $\sigma^2$）から、「$t$ より奥にある深度の割合」＝日向の割合を見積もります。正確な分布は分からないのでチェビシェフの（片側）不等式で上限を使います。

$$
\text{日向} =
\begin{cases}
1 & (t \le \mu) \\[4pt]
p_{\max}(t) = \dfrac{\sigma^2}{\sigma^2 + (t - \mu)^2} & (t > \mu)
\end{cases}
$$

式の記号は、次のとおりです。

- $t$: 受け手の深度です。光からの距離を 0〜1 にした値で、シャドウ マップの深度と同じ単位です。
- $\mu$: 範囲の深度の平均です。前の節の $M_1$ に当たります。
- $\sigma^2$: 範囲の深度の分散です。$M_2 - M_1^2$ です。0 だと、$t > \mu$ のとき $p_{\max} = 0$ で、少しでも奥なら真っ暗になります。
- $p_{\max}(t)$: 日向の割合の上限です。0〜1 で、1 が完全な日向、0 が完全な影です。

読み方は、「受け手が平均より奥なら、日向の割合は、ばらつきを、ばらつきと平均からの距離の 2 乗の和で割った値を、上限とする」です。

チェビシェフの不等式による判定は 2 つの場合に分かれます。$t \le \mu$（受け手が平均より手前）なら完全に日向です。$t > \mu$（受け手が平均より奥）なら遮蔽物がある可能性があり日向の割合の上限が $p_{\max}$ で与えられます。

$p_{\max}$ は $t$ が $\mu$ に近いほど 1 に近く、離れるほど 0 に近づきます。分散が大きい（深度がばらついている＝エッジの近く）ほど半影（中間の値）が出ます。

なぜこの形かを説明します。$(t-\mu)^2$ は、受け手が平均からどれだけ離れているかです。離れるほど、受け手より手前に遮蔽物がある確率が高いことになります。一方で分散が大きいと、平均から離れた深度が元から多いので、遮蔽物とは言い切れません。割り算 $\sigma^2/(\sigma^2 + (t-\mu)^2)$ は、この 2 つの釣り合いを 0〜1 の値にしたものです。

数字で追います。前の節の例（$\mu = 0.65$、$\sigma^2 = 0.0375$）で、受け手の深度を変えます。$t = 0.5$ は $t \le \mu$ なので 1 です。$t = 0.7$ なら $0.0375/(0.0375 + 0.0025) = 0.9375$、$t = 0.8$ なら $0.0375/(0.0375 + 0.0225) = 0.625$、$t = 0.9$ なら $0.375$ です。実際に、深度が $t$ 以上のサンプルの割合は、$t = 0.8$ で $10/16 = 0.625$ とちょうど一致しますが、$t = 0.7$ では実際は 0.625 で、0.9375 は大きく見積もりすぎています。$t = 0.9$ では実際は 0（全サンプルが手前）で、0.375 の日向が残ります。これが光漏れです。

```hlsl
float ChebyshevUpperBound(float2 moments, float t) {
  float mean = moments.x;
  float variance = max(moments.y - mean * mean, kMinVariance);
  float d = t - mean;
  float p_max = variance / (variance + d * d);
  return (t <= mean) ? 1.0 : p_max;
}
```

コードの要点です。`kMinVariance` は分散が 0（平らな面）のとき 0 除算やアクネにならないようにする下限で、バイアスの代わりになります。`t ≤ mean` なら完全に日向です。戻り値は日向の割合（上限）で、影の濃さは `1 − 日向` です。

## 手順
VSM の処理は 3 段階です。深度でなく (z, z²) をピクセル シェーダーで書き込みます（浮動小数点の 2 チャンネル）。次に、分離可能なガウス ブラーやミップ・異方性フィルタでぼかします。最後に、受け手の深度でぼかされたモーメントを引きチェビシェフで日向の割合を求めます。

```hlsl
float2 WriteMoments(float depth) {
  float dx = ddx(depth);
  float dy = ddy(depth);
  float moment2 = depth * depth + 0.25 * (dx * dx + dy * dy);
  return float2(depth, moment2);
}
```

コードの要点です。`ddx・ddy` の項は面の傾きによる深度の分散を `M₂` に足すもので、傾いた面でもアクネが出ません（バイアスの代わり）。フォーマットは `R32G32_FLOAT` にします。精度が大事で 16 ビットでは足りないことが多いです。ぼかしはシャドウ マップに分離したガウス ブラーをかけミップを作って遠くを粗くすることもできます。

### 利点：フィルタが安い

| フィルタ | PCF | VSM |
| --- | --- | --- |
| 広いソフトネス | サンプルを増やす（重い） | ぼかしておくだけ（シャドウ マップ全体に 1 回）。画素あたりは 1 サンプル |
| ミップ・異方性 | 使えない | 使える（遠くの影を安く滑らか） |
| MSAA | 難しい | 使える |
| アクネ | バイアスが必要 | 出にくい（面の傾きが分散に入る） |

## ページ一覧

| ページ | 内容 |
| --- | --- |
| [Light Bleeding](light-bleeding.md) | VSM の最大の弱点と対策 |
| [ESM](esm.md) | 指数で深度をゆがめる簡単な改良 |
| [EVSM](evsm.md) | 指数と VSM を組み合わせる |
| [MSM](msm.md) | 高次のモーメントで、光漏れを抑える |
| [Comparison with PCF](comparison.md) | VSM 系の比較・PCF との選び方 |

## 通常のシャドウ マップの弱点

通常のシャドウ マップは <strong>「画素の深度」と「保存された深度」を比較</strong>して 0 か 1 を返します。この結果はフィルタ（ぼかし）がかけられません（深度をぼかしてから比べると、間違った影になる）。PCFは複数回、比較して平均しますが 1 画素あたり数十回の読み込みが必要で重いです。

フィルタ可能なシャドウ マップは深度をぼかしてから比較できる表現に変えます。ぼかしはシャドウ マップに 1 回だけかけシェーダーでは 1 回の読み込みで、なめらかな影が得られます。

| 手法 | 保存するもの | ぼかしの可否 |
| --- | --- | --- |
| 通常 | 深度 `z` | ぼかせない（比較結果の平均が必要） |
| VSM（Variance） | 深度の平均と2 乗の平均（分散を求めるため） | ぼかせる（ガウスぼかしミップ、異方性フィルタ） |
| ESM（Exponential） | `exp(c × z)` | ぼかせる |
| EVSM | `exp(c × z)` の平均と 2 乗の平均 + `exp(−c × z)` | ぼかせる。光漏れを減らす |
| MSM（Moment） | 深度の 4 つのモーメント（`z`、`z²`、`z³`、`z⁴`） | ぼかせる。光漏れが少ない |

## 共通の利点

| 利点 | 内容 |
| --- | --- |
| ぼかしを安く | シャドウ マップにガウスぼかしをかけるだけで柔らかい影。1 画素あたりシェーダーで 1 回の読み込み |
| ミップマップ、異方性フィルタ | シャドウ マップにミップを作れる。遠くの影のエイリアシングが減る |
| 影のハードウェア フィルタリング | テクスチャのバイリニア、トライリニア、異方性がそのまま使える |
| バイアスが小さい | 比較は確率的な推定なので自己影が出にくい |

## 共通の欠点

| 欠点 | 内容 |
| --- | --- |
| 光漏れ（light bleeding） | 影の中に明るい斑点が出る。重なる遮蔽物で起きやすい（[Light Bleeding](light-bleeding.md)） |
| メモリが増える | 深度 1 値ではなく、2〜4 値（`R32G32`、`R32G32B32A32`）を保存する |
| 精度 | 浮動小数点の精度が必要（16 ビットでは足りないことがある） |
| シャドウ パスが重い | 深度を値の変換して書き出す（ピクセル シェーダーが必要） |

## 手法の選び方

| 優先すること | 手法 |
| --- | --- |
| まず、フィルタ可能に（シンプル） | VSM（[VSM](#vsm)）。光漏れが許容できる場面（遮蔽物が単純） |
| 光漏れを減らしたい | EVSM（[EVSM](evsm.md)）、MSM（[MSM](msm.md)） |
| 実装を軽く（1 チャンネル） | ESM（[ESM](esm.md)）。遮蔽物と受け手が離れている場面（光漏れ・影の薄れが、出る） |
| PCF で足りる | VSM 系は、使わない。PCF のほうが光漏れがなく、確実 |

近年は <strong>PCF とブルー ノイズ、TAA</strong>（[PCF](../pcf.md)）、ハードウェア レイトレーシングで、柔らかい影を得る方向に移っています。VSM 系は特定の場面（特にカスケードのフィルタ、ぼかしの広い影）で使われます。

## VSM（分散シャドウ マップ） {#vsm}

Donnelly と Lauritzen（2006）の <strong>VSM</strong>は シャドウ マップに深度 `z` と深度の 2 乗 `z²` を保存します。

```hlsl
// シャドウ パス: 深度と、深度の 2 乗を書き出す（R32G32_FLOAT のレンダー ターゲット）。
float2 main(float4 pos : SV_Position) : SV_Target {
  float z = pos.z;                           // 0〜1 の深度（正射影では線形）
  float dx = ddx(z), dy = ddy(z);
  float moment2 = z * z + 0.25 * (dx * dx + dy * dy);       // 画素内の、深度の変化を 2 乗の項に加える
  return float2(z, moment2);
}
```

```hlsl
// メイン パス: ぼかした、2 つのモーメントから、チェビシェフの不等式で、光が当たる確率の、上限を求める。
float ChebyshevUpperBound(float2 moments, float t) {
  float mean = moments.x;                    // E[z]
  float variance = max(moments.y - mean * mean, 1e-5);       // E[z²] − E[z]²
  float d = t - mean;
  float p_max = variance / (variance + d * d);                // チェビシェフの不等式
  return (t <= mean) ? 1.0 : p_max;                           // 手前なら、完全に光が当たる
}

float lit = ChebyshevUpperBound(g_shadow_vsm.SampleLevel(g_linear_clamp, uv, 0).xy, depth);
```

考え方：シャドウ マップの 1 画素（ぼかした後は周りの複数の画素）に 深度の分布（平均 $\mu$ と、分散 $\sigma^2$）が入っている。画素の深度 $t$ が $\mu$ より遠いとき「$t$ より手前に遮蔽物がある確率」の上限をチェビシェフの不等式で求めます。

$$
P(z \ge t) \le \frac{\sigma^2}{\sigma^2 + (t - \mu)^2} \qquad (t > \mu)
$$

$P(z \ge t)$ は、範囲の深度 $z$ が $t$ 以上（受け手の手前に遮蔽物がない）である確率で、光が当たる割合に当たります。右辺は、前の節の $p_{\max}$ と同じ式です。これが 光が当たる確率の上限で 影のなめらかさに使います。

## よくあるミス

??? failure "VSM の影の中に光が漏れて白い筋が出る"
    <strong>光漏れ</strong>。[Light Bleeding](light-bleeding.md)の対策（しきい値で絞る・EVSM・MSM）。

## これだけ覚える

!!! abstract "まとめ"
    - [x] VSM は深度の統計を保存してフィルタ可能にする
    - [x] 柔らかい影が安いが、光漏れがある

## 参考

- Donnelly, Lauritzen, "Variance Shadow Maps", Symposium on Interactive 3D Graphics and Games 2006
- Annen, Mertens, Seidel, Eisemann, Durand, "Exponential Shadow Maps", Graphics Interface 2008
- Lauritzen, McGuire, "Layered Variance Shadow Maps", Graphics Interface 2008（光漏れの軽減）
- Peters, Klein, "Moment Shadow Mapping", Symposium on Interactive 3D Graphics and Games 2015
- Lauritzen, "Summed-Area Variance Shadow Maps", GPU Gems 3, Chapter 8, 2007

## 関連ページ

- [Shadows](../index.md)
- [PCF](../pcf.md)
- [Light Bleeding](light-bleeding.md)
