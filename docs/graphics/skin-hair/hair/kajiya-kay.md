---
title: Kajiya-Kay
tags:
  - 描画
---

# Kajiya-Kay

髪の光り方を計算する最も古く、最も軽い式が <strong>Kajiya-Kay モデル</strong>です。1989 年に Kajiya と Kay が、毛皮のレンダリングのために考案しました。「髪は細い円柱でありその接線方向（髪の流れ）が光の反射を決める」という考え方で、法線を使わず接線だけでハイライトを計算します。このページでは通常の面の反射と何が違うのか式の導出、2 本のハイライトを作るずらしの工夫（Scheuermann の方法）を説明します。

!!! tip "ポイント"
    - 髪は<strong>細い円柱</strong>。1 点に法線が無数にある（円柱の周り全方向）。接線 T で考える。
    - 拡散 ＝ <strong>sin(T, L)</strong>、鏡面 ＝ (sin(T, L)·sin(T, V) − cos(T, L)·cos(T, V))^p。
    - ハイライトは 髪の軸に垂直な方向に光が反射された円錐の上にある。
    - 接線を法線方向にずらすことで、ハイライトの位置を動かす（2 本のハイライト）。
    - ノイズでずらし量を変えると、髪の束の質感が出る。

## 円柱への反射

ふつうの面の反射（ランバートやフォンなど）は、<strong>面の法線</strong>を基準にします。面の 1 点に法線が 1 本あります。ところが、髪は細い円柱で 1 点の周りに法線が無数にあります（円柱の周り 360 度のすべての向き）。「この点の法線」を 1 つに決められません。

髪の向きを表す確かな量は髪の軸に沿った接線ベクトル T（単位ベクトル）です。そこで、Kajiya と Kay は接線 T と光の向き L・視線の向き V の関係だけで、反射を表しました。

## 拡散反射

まず拡散反射です。円柱に光が当たるとき円柱の軸に<strong>垂直に</strong>光が当たるほどよく照らされます。軸に平行に光が当たると円柱の表面をかすめるだけで、ほとんど照らされません。この関係は T と L のなす角 θ の sin で表されます。

$$
\mathrm{diffuse} = \sin(\mathbf{T},\mathbf{L}) = \sqrt{1 - (\mathbf{T}\cdot\mathbf{L})^2}
$$

式に出てくる記号を説明します。

- $\mathbf{T}$: 髪の軸に沿った接線ベクトルです。長さ 1 にそろえて入れます。
- $\mathbf{L}$: 反射させる点から光源へ向かう向きです。こちらも長さ 1 です。
- $\mathbf{T}\cdot\mathbf{L}$: 2 つのベクトルの内積です。$\mathbf{T}$ と $\mathbf{L}$ のなす角を $\theta$ とすると $\cos\theta$ に等しく、$-1$ から $1$ の値を取ります。
- $\sin(\mathbf{T},\mathbf{L})$: 同じ角 $\theta$ の $\sin$ です。0 から 1 の値を取り、これが明るさになります。

読み方は、「光が軸に垂直に当たるほど明るく、軸に平行になるほど暗い」です。

$\sin$ を内積から求めているのは、三角関数の関係 $\sin^2\theta + \cos^2\theta = 1$ から $\sin\theta = \sqrt{1-\cos^2\theta}$ と書けるからです。角度そのもの（`acos`）を求めずに、内積 1 回と平方根 1 回で済みます。通常のランバートが $\mathbf{N}\cdot\mathbf{L}$ を使うのに対し、髪では $\sqrt{1 - (\mathbf{T}\cdot\mathbf{L})^2}$ を使うことが最大の違いです。この式は、円柱の周りのすべての法線方向で平均した結果に対応しています。

値を入れて追います。

- $\mathbf{T}\cdot\mathbf{L} = 0$（垂直、$\theta = 90^\circ$）: $\sqrt{1 - 0} = 1$ で最大です。
- $\mathbf{T}\cdot\mathbf{L} = 0.6$（$\theta \approx 53^\circ$）: $\sqrt{1 - 0.36} = 0.8$ です。
- $\mathbf{T}\cdot\mathbf{L} = 0.8$（$\theta \approx 37^\circ$）: $\sqrt{1 - 0.64} = 0.6$ です。
- $\mathbf{T}\cdot\mathbf{L} = \pm 1$（平行）: $\sqrt{1 - 1} = 0$ で最小です。

符号は結果に効かないので、光が髪の先端側から来ても根元側から来ても、同じ明るさになります。

## 鏡面反射

鏡面反射はもう少し複雑ですが、考え方は単純です。円柱に光が当たって反射するとき反射光は、円柱の軸に対して入射光と<strong>同じ角度</strong>で、反対側へ出ます。この反射光は軸の周りに円錐を描いて、あらゆる方向に出ます（円柱の周りのどの法線で反射するかで、円錐の上のどこへ出るかが決まる）。

この円錐の上に視線 V があるときハイライトが見えます。視線が円錐から離れるほどハイライトは弱まります。この様子は次の式になります。

$$
\mathrm{specular} = \Bigl( \sqrt{1-(\mathbf{T}\cdot\mathbf{L})^2}\,\sqrt{1-(\mathbf{T}\cdot\mathbf{V})^2} - (\mathbf{T}\cdot\mathbf{L})(\mathbf{T}\cdot\mathbf{V}) \Bigr)^{p}
$$

$\mathbf{T}$ と $\mathbf{L}$ は拡散反射の式と同じです。$\mathbf{V}$ は反射させる点から視線（カメラ）へ向かう長さ 1 の向きで、$p$ はハイライトの鋭さを決める指数（1 以上の実数。大きいほど細い）です。

読み方は、「入射側の角と視線側の角が、軸に対して鏡のように対称なとき最大になり、ずれるほど下がる」です。

括弧の中は、$\mathbf{T}\cdot\mathbf{L} = \cos\alpha$、$\mathbf{T}\cdot\mathbf{V} = \cos\beta$ とおくと分かります。$\sin\alpha\sin\beta - \cos\alpha\cos\beta = -\cos(\alpha + \beta)$ です。$\alpha + \beta = 180^\circ$（入射角と反射角が軸に対して対称）のとき $-\cos(180^\circ) = 1$ になり、ハイライトが最大になります。外れた分だけ 1 より小さくなり、それを $p$ 乗するので、指数が大きいほど急に落ちます。

値を入れて追います。$\mathbf{T}\cdot\mathbf{L} = 0.6$（$\sin\alpha = 0.8$）で固定し、$\mathbf{V}$ を変えます。

- $\mathbf{T}\cdot\mathbf{V} = -0.6$: $0.8 \times 0.8 - 0.6 \times (-0.6) = 1.0$ です。完全に対称で、$p$ によらず 1 になります。
- $\mathbf{T}\cdot\mathbf{V} = -0.8$: $0.8 \times 0.6 + 0.48 = 0.96$ です。$p = 16$ で $0.96^{16} \approx 0.52$ まで下がります。
- $\mathbf{T}\cdot\mathbf{V} = 0.6$: $0.64 - 0.36 = 0.28$ です。$p = 16$ では $1.4 \times 10^{-9}$ で、ほぼ 0 です。

$p$ を大きくするほど、わずかなずれで急に暗くなる、細いハイライトになります。

```hlsl
float KajiyaKaySpecular(float3 t, float3 l, float3 v, float exponent) {
  float t_dot_l = dot(t, l);
  float t_dot_v = dot(t, v);
  float sin_tl = sqrt(1.0 - t_dot_l * t_dot_l);
  float sin_tv = sqrt(1.0 - t_dot_v * t_dot_v);
  float dir_atten = smoothstep(-1.0, 0.0, t_dot_l);
  return dir_atten * pow(max(sin_tl * sin_tv - t_dot_l * t_dot_v, 0.0), exponent);
}
```

`dir_atten` は光が髪の「裏」から当たるときの減衰を調整する項で、必要に応じて足します。

<!-- fig:kajiya-lobes:begin -->

<svg class="fig illust motion" data-fig="kajiya-lobes" viewBox="0 0 960 540" role="img"><rect x="0" y="0" width="960" height="540" rx="14" fill="#ffffff"/>
<defs><marker id="arr-kajiya-lobes" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="30" y="32" text-anchor="start" style="font-size:22px;font-weight:700;fill:#1f2937">髪のハイライト: 毛の向き(接線)から、細い帯のハイライトを計算する(Kajiya-Kay)</text>
<text x="30" y="52" text-anchor="start" style="font-size:13px;font-weight:500;fill:#64748b">毛の流れ(曲線)の上で、毛の向きが少しずつ変わる。光と視線は固定。1 つ目(白)と、ずらした 2 つ目(色つき)を足す</text>
<rect x="30" y="96" width="264.0" height="288.0" fill="#ffffff" stroke="#64748b" stroke-width="1.8" rx="6"/>
<text x="30" y="86" text-anchor="start" style="font-size:15px;font-weight:700;fill:#64748b">1 つ目: 白い帯(鋭い・p=90)</text>
<rect x="30.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0465" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0484" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0502" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0521" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0540" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0558" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0577" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0595" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1d1d1d"/></rect>
<rect x="42.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1d1d1d"/></rect>
<rect x="54.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1d1d1d"/></rect>
<rect x="66.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1d1d1d"/></rect>
<rect x="78.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1d1d1d"/></rect>
<rect x="90.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="102.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="114.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="126.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="138.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="150.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="162.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="174.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="186.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="198.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="210.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="222.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1c1c1c"/></rect>
<rect x="234.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1d1d1d"/></rect>
<rect x="246.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1d1d1d"/></rect>
<rect x="258.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1d1d1d"/></rect>
<rect x="270.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1d1d1d"/></rect>
<rect x="282.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0614" values="#e5e7eb;#1d1d1d"/></rect>
<rect x="30.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b1b1b1"/></rect>
<rect x="42.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b1b1b1"/></rect>
<rect x="54.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b2b2b2"/></rect>
<rect x="66.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b2b2b2"/></rect>
<rect x="78.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b3b3b3"/></rect>
<rect x="90.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b3b3b3"/></rect>
<rect x="102.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b3b3b3"/></rect>
<rect x="114.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b3b3b3"/></rect>
<rect x="126.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b4b4b4"/></rect>
<rect x="138.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b4b4b4"/></rect>
<rect x="150.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b4b4b4"/></rect>
<rect x="162.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b4b4b4"/></rect>
<rect x="174.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b4b4b4"/></rect>
<rect x="186.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b4b4b4"/></rect>
<rect x="198.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b3b3b3"/></rect>
<rect x="210.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b3b3b3"/></rect>
<rect x="222.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b3b3b3"/></rect>
<rect x="234.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b3b3b3"/></rect>
<rect x="246.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b2b2b2"/></rect>
<rect x="258.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b2b2b2"/></rect>
<rect x="270.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b1b1b1"/></rect>
<rect x="282.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0633" values="#e5e7eb;#b1b1b1"/></rect>
<rect x="30.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#c4c4c4"/></rect>
<rect x="42.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#c2c2c2"/></rect>
<rect x="54.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#c1c1c1"/></rect>
<rect x="66.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#c0c0c0"/></rect>
<rect x="78.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bfbfbf"/></rect>
<rect x="90.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bebebe"/></rect>
<rect x="102.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bebebe"/></rect>
<rect x="114.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bdbdbd"/></rect>
<rect x="126.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bdbdbd"/></rect>
<rect x="138.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bdbdbd"/></rect>
<rect x="150.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bcbcbc"/></rect>
<rect x="162.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bcbcbc"/></rect>
<rect x="174.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bdbdbd"/></rect>
<rect x="186.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bdbdbd"/></rect>
<rect x="198.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bdbdbd"/></rect>
<rect x="210.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bebebe"/></rect>
<rect x="222.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bebebe"/></rect>
<rect x="234.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#bfbfbf"/></rect>
<rect x="246.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#c0c0c0"/></rect>
<rect x="258.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#c1c1c1"/></rect>
<rect x="270.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#c2c2c2"/></rect>
<rect x="282.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0651" values="#e5e7eb;#c4c4c4"/></rect>
<rect x="30.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#222222"/></rect>
<rect x="42.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#212121"/></rect>
<rect x="54.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#202020"/></rect>
<rect x="66.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#202020"/></rect>
<rect x="78.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1f1f1f"/></rect>
<rect x="90.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1f1f1f"/></rect>
<rect x="102.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1f1f1f"/></rect>
<rect x="114.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1e1e1e"/></rect>
<rect x="126.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1e1e1e"/></rect>
<rect x="138.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1e1e1e"/></rect>
<rect x="150.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1e1e1e"/></rect>
<rect x="162.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1e1e1e"/></rect>
<rect x="174.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1e1e1e"/></rect>
<rect x="186.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1e1e1e"/></rect>
<rect x="198.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1e1e1e"/></rect>
<rect x="210.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1f1f1f"/></rect>
<rect x="222.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1f1f1f"/></rect>
<rect x="234.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#1f1f1f"/></rect>
<rect x="246.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#202020"/></rect>
<rect x="258.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#202020"/></rect>
<rect x="270.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#212121"/></rect>
<rect x="282.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0670" values="#e5e7eb;#222222"/></rect>
<rect x="30.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0688" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0707" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0726" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0744" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0763" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0781" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0800" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0819" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0837" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0856" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0874" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="30.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="42.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="54.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="66.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="78.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="90.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="102.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="114.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="126.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="138.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="150.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="162.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="174.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="186.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="198.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="210.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="222.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="234.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="246.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="258.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="270.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="282.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.0893" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335" y="96" width="264.0" height="288.0" fill="#ffffff" stroke="#e5aa28" stroke-width="1.8" rx="6"/>
<text x="335" y="86" text-anchor="start" style="font-size:15px;font-weight:700;fill:#e5aa28">2 つ目: 色つきの帯(広い・p=28、ずらす)</text>
<rect x="335.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2512" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2530" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="347.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="359.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="371.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="383.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="395.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="407.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#0f0f0e"/></rect>
<rect x="419.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#0f0f0e"/></rect>
<rect x="431.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#0f0f0e"/></rect>
<rect x="443.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#0f0f0e"/></rect>
<rect x="455.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#0f0f0e"/></rect>
<rect x="467.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#0f0f0e"/></rect>
<rect x="479.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#0f0f0e"/></rect>
<rect x="491.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#0f0f0e"/></rect>
<rect x="503.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#0f0f0e"/></rect>
<rect x="515.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#0f0f0e"/></rect>
<rect x="527.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="539.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="551.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="563.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="575.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="587.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2549" values="#e5e7eb;#100f0e"/></rect>
<rect x="335.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#312117"/></rect>
<rect x="347.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2f2016"/></rect>
<rect x="359.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2e1f16"/></rect>
<rect x="371.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2d1f16"/></rect>
<rect x="383.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2c1e15"/></rect>
<rect x="395.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2b1e15"/></rect>
<rect x="407.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2a1d15"/></rect>
<rect x="419.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#291d15"/></rect>
<rect x="431.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#291d15"/></rect>
<rect x="443.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#291d14"/></rect>
<rect x="455.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#281c14"/></rect>
<rect x="467.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#281c14"/></rect>
<rect x="479.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#291d14"/></rect>
<rect x="491.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#291d15"/></rect>
<rect x="503.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#291d15"/></rect>
<rect x="515.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2a1d15"/></rect>
<rect x="527.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2b1e15"/></rect>
<rect x="539.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2c1e15"/></rect>
<rect x="551.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2d1f16"/></rect>
<rect x="563.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2e1f16"/></rect>
<rect x="575.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#2f2016"/></rect>
<rect x="587.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2567" values="#e5e7eb;#312117"/></rect>
<rect x="335.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#a05e32"/></rect>
<rect x="347.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#9d5d32"/></rect>
<rect x="359.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#9b5b31"/></rect>
<rect x="371.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#995a31"/></rect>
<rect x="383.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#975930"/></rect>
<rect x="395.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#965830"/></rect>
<rect x="407.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#94582f"/></rect>
<rect x="419.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#93572f"/></rect>
<rect x="431.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#92572f"/></rect>
<rect x="443.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#92562f"/></rect>
<rect x="455.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#92562f"/></rect>
<rect x="467.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#92562f"/></rect>
<rect x="479.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#92562f"/></rect>
<rect x="491.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#92572f"/></rect>
<rect x="503.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#93572f"/></rect>
<rect x="515.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#94582f"/></rect>
<rect x="527.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#965830"/></rect>
<rect x="539.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#975930"/></rect>
<rect x="551.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#995a31"/></rect>
<rect x="563.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#9b5b31"/></rect>
<rect x="575.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#9d5d32"/></rect>
<rect x="587.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2586" values="#e5e7eb;#a05e32"/></rect>
<rect x="335.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="347.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="359.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="371.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="383.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="395.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="407.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="419.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="431.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="443.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="455.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="467.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="479.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="491.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="503.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="515.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="527.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="539.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="551.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="563.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="575.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="587.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2605" values="#e5e7eb;#e68c47"/></rect>
<rect x="335.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#a56134"/></rect>
<rect x="347.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#a66234"/></rect>
<rect x="359.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#a76234"/></rect>
<rect x="371.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#a86334"/></rect>
<rect x="383.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#a96335"/></rect>
<rect x="395.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#aa6335"/></rect>
<rect x="407.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#aa6435"/></rect>
<rect x="419.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#ab6435"/></rect>
<rect x="431.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#ab6435"/></rect>
<rect x="443.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#ab6435"/></rect>
<rect x="455.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#ab6435"/></rect>
<rect x="467.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#ab6435"/></rect>
<rect x="479.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#ab6435"/></rect>
<rect x="491.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#ab6435"/></rect>
<rect x="503.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#ab6435"/></rect>
<rect x="515.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#aa6435"/></rect>
<rect x="527.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#aa6335"/></rect>
<rect x="539.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#a96335"/></rect>
<rect x="551.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#a86334"/></rect>
<rect x="563.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#a76234"/></rect>
<rect x="575.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#a66234"/></rect>
<rect x="587.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2623" values="#e5e7eb;#a56134"/></rect>
<rect x="335.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#392619"/></rect>
<rect x="347.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3a2619"/></rect>
<rect x="359.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3a2619"/></rect>
<rect x="371.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3a2619"/></rect>
<rect x="383.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3a2619"/></rect>
<rect x="395.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3a2619"/></rect>
<rect x="407.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3b2619"/></rect>
<rect x="419.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3b2719"/></rect>
<rect x="431.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3b2719"/></rect>
<rect x="443.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3b2719"/></rect>
<rect x="455.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3b2719"/></rect>
<rect x="467.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3b2719"/></rect>
<rect x="479.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3b2719"/></rect>
<rect x="491.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3b2719"/></rect>
<rect x="503.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3b2719"/></rect>
<rect x="515.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3b2619"/></rect>
<rect x="527.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3a2619"/></rect>
<rect x="539.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3a2619"/></rect>
<rect x="551.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3a2619"/></rect>
<rect x="563.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3a2619"/></rect>
<rect x="575.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#3a2619"/></rect>
<rect x="587.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2642" values="#e5e7eb;#392619"/></rect>
<rect x="335.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="347.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="359.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="371.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="383.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="395.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="407.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="419.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="431.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="443.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="455.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="467.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="479.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="491.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="503.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="515.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="527.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="539.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="551.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="563.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="575.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="587.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2660" values="#e5e7eb;#13110f"/></rect>
<rect x="335.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2679" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2698" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2716" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2735" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2753" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2772" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2791" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2809" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2828" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2847" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2865" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2884" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2902" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2921" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="335.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="347.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="359.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="371.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="383.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="395.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="407.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="419.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="431.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="443.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="455.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="467.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="479.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="491.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="503.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="515.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="527.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="539.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="551.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="563.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="575.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="587.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2940" values="#e5e7eb;#0e0e0e"/></rect>
<rect x="640" y="96" width="264.0" height="288.0" fill="#ffffff" stroke="#7c3aed" stroke-width="1.8" rx="6"/>
<text x="640" y="86" text-anchor="start" style="font-size:15px;font-weight:700;fill:#7c3aed">足した結果(髪の色 + 2 つのハイライト)</text>
<rect x="640.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="96.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4558" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="108.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4577" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#352015"/></rect>
<rect x="652.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#352015"/></rect>
<rect x="664.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#352015"/></rect>
<rect x="676.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#351f15"/></rect>
<rect x="688.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="700.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="712.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="724.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="736.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="748.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="760.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="772.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="784.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="796.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="808.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="820.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="832.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="844.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#341f15"/></rect>
<rect x="856.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#351f15"/></rect>
<rect x="868.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#352015"/></rect>
<rect x="880.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#352015"/></rect>
<rect x="892.0" y="120.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4595" values="#e5e7eb;#352015"/></rect>
<rect x="640.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#4f2e1b"/></rect>
<rect x="652.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#4d2d1b"/></rect>
<rect x="664.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#4c2c1b"/></rect>
<rect x="676.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#4b2c1a"/></rect>
<rect x="688.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#4a2b1a"/></rect>
<rect x="700.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#492b1a"/></rect>
<rect x="712.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#492b1a"/></rect>
<rect x="724.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#482a1a"/></rect>
<rect x="736.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#482a1a"/></rect>
<rect x="748.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#482a1a"/></rect>
<rect x="760.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#482a1a"/></rect>
<rect x="772.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#482a1a"/></rect>
<rect x="784.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#482a1a"/></rect>
<rect x="796.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#482a1a"/></rect>
<rect x="808.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#482a1a"/></rect>
<rect x="820.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#492b1a"/></rect>
<rect x="832.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#492b1a"/></rect>
<rect x="844.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#4a2b1a"/></rect>
<rect x="856.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#4b2c1a"/></rect>
<rect x="868.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#4c2c1b"/></rect>
<rect x="880.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#4d2d1b"/></rect>
<rect x="892.0" y="132.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4614" values="#e5e7eb;#4f2e1b"/></rect>
<rect x="640.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#a55d31"/></rect>
<rect x="652.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#a35c30"/></rect>
<rect x="664.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#a15b30"/></rect>
<rect x="676.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9f5a2f"/></rect>
<rect x="688.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9e592f"/></rect>
<rect x="700.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9d592f"/></rect>
<rect x="712.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9c582f"/></rect>
<rect x="724.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9b582e"/></rect>
<rect x="736.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9a572e"/></rect>
<rect x="748.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9a572e"/></rect>
<rect x="760.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9a572e"/></rect>
<rect x="772.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9a572e"/></rect>
<rect x="784.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9a572e"/></rect>
<rect x="796.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9a572e"/></rect>
<rect x="808.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9b582e"/></rect>
<rect x="820.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9c582f"/></rect>
<rect x="832.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9d592f"/></rect>
<rect x="844.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9e592f"/></rect>
<rect x="856.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#9f5a2f"/></rect>
<rect x="868.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#a15b30"/></rect>
<rect x="880.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#a35c30"/></rect>
<rect x="892.0" y="144.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4633" values="#e5e7eb;#a55d31"/></rect>
<rect x="640.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="652.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="664.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="676.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="688.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="700.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="712.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="724.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="736.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="748.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58041"/></rect>
<rect x="760.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58041"/></rect>
<rect x="772.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58041"/></rect>
<rect x="784.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58041"/></rect>
<rect x="796.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="808.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="820.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="832.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="844.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="856.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="868.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="880.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="892.0" y="156.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4651" values="#e5e7eb;#e58141"/></rect>
<rect x="640.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#a95f32"/></rect>
<rect x="652.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#aa6032"/></rect>
<rect x="664.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#aa6032"/></rect>
<rect x="676.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ab6132"/></rect>
<rect x="688.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ac6133"/></rect>
<rect x="700.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ac6133"/></rect>
<rect x="712.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ad6133"/></rect>
<rect x="724.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ad6233"/></rect>
<rect x="736.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ad6233"/></rect>
<rect x="748.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ad6233"/></rect>
<rect x="760.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ae6233"/></rect>
<rect x="772.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ae6233"/></rect>
<rect x="784.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ad6233"/></rect>
<rect x="796.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ad6233"/></rect>
<rect x="808.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ad6233"/></rect>
<rect x="820.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ad6133"/></rect>
<rect x="832.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ac6133"/></rect>
<rect x="844.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ac6133"/></rect>
<rect x="856.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#ab6132"/></rect>
<rect x="868.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#aa6032"/></rect>
<rect x="880.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#aa6032"/></rect>
<rect x="892.0" y="168.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4670" values="#e5e7eb;#a95f32"/></rect>
<rect x="640.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#55311d"/></rect>
<rect x="652.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#55311d"/></rect>
<rect x="664.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#55321d"/></rect>
<rect x="676.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="688.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="700.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="712.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="724.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="736.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="748.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="760.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="772.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="784.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="796.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="808.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="820.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="832.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="844.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="856.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#56321d"/></rect>
<rect x="868.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#55321d"/></rect>
<rect x="880.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#55311d"/></rect>
<rect x="892.0" y="180.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4688" values="#e5e7eb;#55311d"/></rect>
<rect x="640.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="652.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="664.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="676.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="688.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="700.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="712.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="724.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#462f24"/></rect>
<rect x="736.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#462f24"/></rect>
<rect x="748.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#462f24"/></rect>
<rect x="760.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#462f24"/></rect>
<rect x="772.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#462f24"/></rect>
<rect x="784.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#462f24"/></rect>
<rect x="796.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#462f24"/></rect>
<rect x="808.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#462f24"/></rect>
<rect x="820.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="832.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="844.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="856.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="868.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="880.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="892.0" y="192.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4707" values="#e5e7eb;#463024"/></rect>
<rect x="640.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d6c2b8"/></rect>
<rect x="652.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d7c2b8"/></rect>
<rect x="664.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d7c3b9"/></rect>
<rect x="676.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d8c3b9"/></rect>
<rect x="688.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d8c4b9"/></rect>
<rect x="700.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d8c4ba"/></rect>
<rect x="712.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d9c4ba"/></rect>
<rect x="724.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d9c4ba"/></rect>
<rect x="736.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d9c4ba"/></rect>
<rect x="748.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d9c5ba"/></rect>
<rect x="760.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d9c5ba"/></rect>
<rect x="772.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d9c5ba"/></rect>
<rect x="784.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d9c5ba"/></rect>
<rect x="796.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d9c4ba"/></rect>
<rect x="808.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d9c4ba"/></rect>
<rect x="820.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d9c4ba"/></rect>
<rect x="832.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d8c4ba"/></rect>
<rect x="844.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d8c4b9"/></rect>
<rect x="856.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d8c3b9"/></rect>
<rect x="868.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d7c3b9"/></rect>
<rect x="880.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d7c2b8"/></rect>
<rect x="892.0" y="204.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4726" values="#e5e7eb;#d6c2b8"/></rect>
<rect x="640.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e9d4ca"/></rect>
<rect x="652.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e8d3c9"/></rect>
<rect x="664.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e6d2c8"/></rect>
<rect x="676.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e5d1c7"/></rect>
<rect x="688.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e4d0c6"/></rect>
<rect x="700.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e4cfc5"/></rect>
<rect x="712.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e3cfc4"/></rect>
<rect x="724.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e3cec4"/></rect>
<rect x="736.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e2cec4"/></rect>
<rect x="748.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e2cdc3"/></rect>
<rect x="760.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e2cdc3"/></rect>
<rect x="772.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e2cdc3"/></rect>
<rect x="784.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e2cdc3"/></rect>
<rect x="796.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e2cec4"/></rect>
<rect x="808.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e3cec4"/></rect>
<rect x="820.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e3cfc4"/></rect>
<rect x="832.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e4cfc5"/></rect>
<rect x="844.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e4d0c6"/></rect>
<rect x="856.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e5d1c7"/></rect>
<rect x="868.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e6d2c8"/></rect>
<rect x="880.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e8d3c9"/></rect>
<rect x="892.0" y="216.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4744" values="#e5e7eb;#e9d4ca"/></rect>
<rect x="640.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#473328"/></rect>
<rect x="652.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#463228"/></rect>
<rect x="664.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#463127"/></rect>
<rect x="676.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#453126"/></rect>
<rect x="688.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#453026"/></rect>
<rect x="700.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#443025"/></rect>
<rect x="712.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#442f25"/></rect>
<rect x="724.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#432f25"/></rect>
<rect x="736.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#432f25"/></rect>
<rect x="748.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#432f25"/></rect>
<rect x="760.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#432f25"/></rect>
<rect x="772.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#432f25"/></rect>
<rect x="784.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#432f25"/></rect>
<rect x="796.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#432f25"/></rect>
<rect x="808.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#432f25"/></rect>
<rect x="820.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#442f25"/></rect>
<rect x="832.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#443025"/></rect>
<rect x="844.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#453026"/></rect>
<rect x="856.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#453126"/></rect>
<rect x="868.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#463127"/></rect>
<rect x="880.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#463228"/></rect>
<rect x="892.0" y="228.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4763" values="#e5e7eb;#473328"/></rect>
<rect x="640.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="652.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="664.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="676.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="688.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="700.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="712.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="724.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="736.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="748.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="760.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="772.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="784.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="796.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="808.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="820.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="832.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="844.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="856.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="868.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="880.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="892.0" y="240.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4781" values="#e5e7eb;#331f15"/></rect>
<rect x="640.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="252.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="264.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4819" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="276.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4837" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="288.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4856" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="300.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4874" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="312.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4893" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="324.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4912" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="336.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4930" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="348.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4949" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="360.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4967" values="#e5e7eb;#331f14"/></rect>
<rect x="640.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="652.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="664.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="676.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="688.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="700.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="712.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="724.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="736.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="748.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="760.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="772.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="784.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="796.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="808.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="820.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="832.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="844.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="856.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="868.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="880.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<rect x="892.0" y="372.0" width="12.3" height="12.3" fill="#e5e7eb"><animate attributeName="fill" dur="21.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4986" values="#e5e7eb;#331f14"/></rect>
<text x="40" y="410" text-anchor="start" style="font-size:14px;font-weight:700;fill:#1f2937">計算した画素: 528 個(1 個ごとに、pow を 2 回)</text>
<text x="430" y="414" text-anchor="start" style="font-size:22px;font-weight:700;fill:#7c3aed" opacity="1">0<animate attributeName="opacity" dur="21.5s" repeatCount="indefinite" keyTimes="0.0000;0.0910;0.0912;1.0000" values="1;1;0;0"/></text>
<text x="430" y="414" text-anchor="start" style="font-size:22px;font-weight:700;fill:#7c3aed" opacity="0">528<animate attributeName="opacity" dur="21.5s" repeatCount="indefinite" keyTimes="0.0000;0.0910;0.0912;0.2956;0.2958;1.0000" values="0;0;1;1;0;0"/></text>
<text x="430" y="414" text-anchor="start" style="font-size:22px;font-weight:700;fill:#7c3aed" opacity="0">1,056<animate attributeName="opacity" dur="21.5s" repeatCount="indefinite" keyTimes="0.0000;0.2956;0.2958;0.5003;0.5005;1.0000" values="0;0;1;1;0;0"/></text>
<text x="430" y="414" text-anchor="start" style="font-size:22px;font-weight:700;fill:#7c3aed" opacity="0">1,584<animate attributeName="opacity" dur="21.5s" repeatCount="indefinite" keyTimes="0.0000;0.5003;0.5005;1.0000" values="0;0;1;1"/></text>
<text x="30" y="440" text-anchor="start" style="font-size:13px;font-weight:700;fill:#2563eb">Kajiya-Kay:  sin(T,L)·sin(T,V) − (T·L)(T·V)  を p 乗する</text>
<text x="30" y="462" text-anchor="start" style="font-size:12px;font-weight:500;fill:#64748b">T = 毛の向き、L = 光、V = 視線。毛を円柱と見て、「円錐状に」光が散らばるので、帯になる</text>
<g opacity="0"><animate attributeName="opacity" dur="21.5s" repeatCount="indefinite" keyTimes="0.0000;0.6603;0.6605;1.0000" values="0;0;1;1"/><rect x="560" y="410" width="370" height="100" rx="12" fill="#faf5ff" stroke="#7c3aed" stroke-width="2.5"/>
<text x="576" y="434" text-anchor="start" style="font-size:13px;font-weight:700;fill:#1f2937">1 つ目(白): 表面の反射。p が大きいので細い</text>
<text x="576" y="456" text-anchor="start" style="font-size:13px;font-weight:700;fill:#92400e">2 つ目(色): 髪の中を通った光。接線をずらして、広く・色つき</text>
<text x="576" y="478" text-anchor="start" style="font-size:13px;font-weight:700;fill:#1e3a8a">帯の位置が毛の向きで動くので、艶が髪に沿って流れる</text>
</g>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">毛の向き(接線)は、場所ごとに変わる<animate attributeName="opacity" dur="21.5s" repeatCount="indefinite" keyTimes="0.0000;0.0463;0.0465;1.0000" values="1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">1 つ目: 毛の向きだけから、細い白い帯が決まる<animate attributeName="opacity" dur="21.5s" repeatCount="indefinite" keyTimes="0.0000;0.0463;0.0465;0.2510;0.2512;1.0000" values="0;0;1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">2 つ目: 接線を少しずらして、広い色つきの帯を足す<animate attributeName="opacity" dur="21.5s" repeatCount="indefinite" keyTimes="0.0000;0.2510;0.2512;0.4556;0.4558;1.0000" values="0;0;1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">足すと、髪の艶が白と色の 2 本の帯になる<animate attributeName="opacity" dur="21.5s" repeatCount="indefinite" keyTimes="0.0000;0.4556;0.4558;1.0000;1.0000" values="0;0;1;1;0"/></text>
</svg>

<!-- fig:kajiya-lobes:end -->

## ハイライトの形

この式で出るハイライトは髪の<strong>軸に沿って</strong>流れる帯です。髪が頭に沿って弧を描いているときハイライトは、頭を一周する光の輪（天使の輪）になります。髪の流れに沿ってハイライトが伸びるのは、現実の髪の特徴でふつうの法線ベースの反射では出せません。

## 2 本のハイライト：接線のずらし

現実の髪には <strong>2 本のハイライト</strong>があります（[Hair Overview](index.md) の R と TRT）。白い（光源の色の）ハイライトと髪の色がついた、少しずれたハイライトです。Kajiya-Kay は 1 本しか出せません。そこで、Scheuermann（2004）は、接線を法線方向にずらして、ハイライトを 2 回計算する方法を提案しました。

髪のキューティクルが傾いているため、ハイライトは髪の軸の方向から少しずれます。これを接線 T を法線 N の方向にずらすことで表します。

```hlsl
float3 ShiftTangent(float3 t, float3 n, float shift) {
  return normalize(t + n * shift);
}
```

ずらし量 `shift` を変えて 2 回計算します。1 回目は小さなずれ（例：−0.1）と大きなべき指数（例：80）で、鋭く白いハイライト（R の成分）にします。2 回目は大きなずれ（例：0.2）と小さなべき指数（例：20）で 広く、色のついたハイライト（TRT の成分）にします。

```hlsl
float shift_value = shift_tex.Sample(linear_wrap, input.uv).r - 0.5;
float3 t1 = ShiftTangent(tangent, normal, kShift1 + shift_value);
float3 t2 = ShiftTangent(tangent, normal, kShift2 + shift_value);

float3 spec1 = light_color * KajiyaKaySpecular(t1, l, v, kExponent1);
float3 spec2 = hair_color * light_color * KajiyaKaySpecular(t2, l, v, kExponent2);
float3 specular = spec1 + spec2 * noise_value;
```

1 本目は光源の色（白）、2 本目は髪の色を掛けます。この 2 本が重なると白い芯の周りに色のついたハイライトが出て、髪の艶がリアルに見えます。

## ノイズで質感を出す

`shift_tex` は <strong>ずらし量のノイズ テクスチャ</strong>です。髪の毛 1 本 1 本でキューティクルの傾きやハイライトの位置が微妙に違うため、ハイライトは一様な帯でなく細かい筋に分かれて見えます。このノイズ テクスチャを髪の流れに沿った方向に引き伸ばしておきずらし量に加えると、ハイライトが細かい筋になり髪の束らしい質感が出ます。2 本目のハイライトには別のノイズ（`noise_value`）を掛けて、きらめきを足すこともあります。

## 長所と短所

長所は軽いことです。式は内積が 2 つとべき乗だけで、ピクセル シェーダーでの計算が少なく、カードに十分適します。接線とずらし量のテクスチャだけで、髪の質感をアーティストが調整できます。

短所は物理的な正確さがないことです。<strong>エネルギー保存</strong>を満たさず強い光で非現実的に光ることがあります。髪の透け（TT 成分）を表せません。逆光で髪が透けて縁が明るく光る様子は、別の処理（透過項）で足す必要があります。ハイライトの色の変化（TRT の色づき）も 2 回目のハイライトに髪の色を掛けるだけの、大雑把な近似です。

これらの限界を超えるには髪の光の散乱を物理に沿ってモデル化した Marschner のモデルを使います（[Marschner Model](marschner.md)）。

## よくあるミス

??? failure "接線の向きが、髪の流れと逆または垂直になっている"
    ハイライトが<strong>流れに垂直</strong>に出る。UV の向きと接線の定義を確認する。

??? failure "ハイライトが 1 本のベタッとした塊になる"
    接線を 2 回ずらして、2 本を作る。ノイズでずらし量を変える。

??? failure "接線を補間後に正規化していない"
    頂点の接線を補間すると長さが変わる。ピクセル シェーダーで正規化する。

??? failure "光が裏から当たっても、ハイライトが出る"
    `dir_atten` で光が髪の裏にあるときのハイライトを弱める（または、透過項を別に足す）。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 髪は<strong>細い円柱</strong>。法線でなく接線 T で反射を決める
    - [x] 拡散 ＝ sin(T, L)。鏡面 ＝ (sin·sin − cos·cos)^p
    - [x] 接線を法線方向にずらして、ハイライトを 2 本にする（白と色付き）
    - [x] ノイズでずらし量を変えて、髪の束の質感を出す
    - [x] 軽いが透け（TT）とエネルギー保存は表せない

## 参考

- Kajiya, Kay, "Rendering Fur with Three Dimensional Textures"（SIGGRAPH 1989）
- Scheuermann, "Hair Rendering and Shading"（GDC 2004, ATI）
- Marschner et al., "Light Scattering from Human Hair Fibers"（SIGGRAPH 2003）

## 関連ページ

- [Hair Overview](index.md)
- [Hair Geometry](geometry.md)
- [Marschner Model](marschner.md)
- [法線とライティング](../../../3d/lighting-normals.md)
