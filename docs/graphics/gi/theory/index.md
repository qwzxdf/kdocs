---
title: GI Theory
tags:
  - 描画
---

# GI Theory

<strong>GI（グローバル イルミネーション）は、光が壁や床で跳ね返って周りを照らす「間接光」を表現する技術</strong>です。<strong>手法はたくさんありますがどれも「レンダリング方程式」という同じ式をどう近似するかの違い</strong>です。このセクションではレンダリング方程式・拡散と鏡面・放射照度・球面調和関数（SH）・モンテカルロ積分・手法の分類・見た目への効果を 1 つずつ別のページで説明します。

## レンダリング方程式
面の上の点 $p$ から方向 $\omega_o$ に出る光の量（放射輝度）は、次のとおりです。

$$
L_o(p,\omega_o) = L_e(p,\omega_o) + \int_{\Omega} L_i(p,\omega_i)\, f(p,\omega_i,\omega_o)\, (\mathbf{n}\cdot\omega_i)\, d\omega_i
$$

添え字の $o$ は out（出る）、$i$ は in（入る）です。記号は次のとおりです。

- $p$: 明るさを求める、面の上の 1 点です。
- $\omega_o$: 光が出ていく方向です。長さ 1 のベクトルで、点から視線（カメラ）へ向かう向きを入れます。
- $\omega_i$: 光が入ってくる方向です。長さ 1 のベクトルで、点から光の来る側へ向く向きです。
- $L_o(p,\omega_o)$: 点から視線方向へ出ていく光です。求めたい値で、ピクセルの色になります。
- $L_e(p,\omega_o)$: 点自身が出す光（発光）です。光らない面では 0 です。
- $L_i(p,\omega_i)$: 方向 $\omega_i$ から入ってくる光です。直接来る光も、ほかの面で跳ね返った光も含みます。
- $f(p,\omega_i,\omega_o)$: BRDF です。方向 $\omega_i$ から入った光のうち、方向 $\omega_o$ へ出ていく割合を返します。0 以上の値で、拡散面なら一定値 $\text{albedo}/\pi$ です。
- $\mathbf{n}\cdot\omega_i$: 法線と入射方向の内積で、入射角を $\theta$ とすると $\cos\theta$ です。斜めから来る光ほど、面の上で薄く広がるので、その分だけ暗くします。面の裏側（$\theta > 90^\circ$）から来る光は、実装では 0 で打ち切ります。
- $\Omega$、$\int_\Omega \cdots d\omega_i$: 面の上側の半球と、その全方向について足し合わせる積分です。

読み方は、「出る光 ＝ 自分で出す光 ＋ 半球から入った光を BRDF と角度の係数で重みづけして、全部足したもの」です。光は半球のあらゆる向きから来て、向きごとに強さが違うので、1 方向だけでは明るさが決まりません。向きは連続して無限にあるので、足し算が積分になります。

数値で追います。拡散面で albedo が 0.5 なら、$f = 0.5/\pi \approx 0.159$ です。発光なし（$L_e=0$）で、$L_i = 4$ の光が入射角 $60^\circ$（$\cos\theta = 0.5$）から 1 方向だけ来るとすると、$L_o = 0.159 \times 4 \times 0.5 \approx 0.318$ です。真上から来る（$\cos\theta = 1$）なら 0.637 で、ちょうど倍になります。

入ってくる光 $L_i(p,\omega_i)$ は、その方向にある別の面 $q$ から出てきた光 $L_o(q,-\omega_i)$ です。つまり、右辺の中に同じ式（別の点で）が含まれる<strong>再帰</strong>になっています。この再帰を入ってくる光の出どころで分けて呼びます。光源から直接来る光が<strong>直接光</strong>（シャドウ マップとライトの計算で処理）、別の面で 1 回反射してから来る光が 1 バウンスの間接光、2 回以上反射してから来る光が多バウンスの間接光です。

リアルタイムの GI はほとんどが 1〜数バウンスを近似したものです。反射するたびに光は面の反射率（アルベド）の分だけ弱まります。たとえばアルベドが 0.5 の部屋なら 1 バウンス目の光は直接光の約半分、2 バウンス目は約 1/4、3 バウンス目は約 1/8 です。バウンス数が増えるほど急速に弱まるので、<strong>1 バウンスが一番重要</strong>で、その後は急に効きが小さくなります。ただし、アルベドの高い白い部屋では減り方が遅く、バウンスを多く取らないと暗く見えます。そのため、後でマルチ バウンスを補正する工夫が必要になります。

## ページ一覧

| ページ | 内容 |
| --- | --- |
| [Diffuse and Specular](diffuse-specular.md) | 間接光を 2 つに分けて考える |
| [Irradiance](irradiance.md) | 拡散の間接光を方向で畳み込む |
| [Spherical Harmonics (SH)](spherical-harmonics.md) | 方向の関数を少数の係数で持つ |
| [Monte Carlo Integration](monte-carlo.md) | ランダムな試行で積分を近似 |
| [Taxonomy of Methods](taxonomy.md) | 2 つの軸で、GI 手法を整理 |
| [Visual Effect](visual-effect.md) | 間接光があると、何が変わるか |

## これだけ覚える

!!! abstract "まとめ"
    - [x] GI はレンダリング方程式の近似
    - [x] 拡散の間接光は低周波で、軽く表せる

## 参考

- Kajiya, "The Rendering Equation", SIGGRAPH 1986（レンダリング方程式の原典）
- Ramamoorthi, Hanrahan, "An Efficient Representation for Irradiance Environment Maps", SIGGRAPH 2001（放射照度を 9 個の SH 係数で表す）
- Pharr, Jakob, Humphreys, "Physically Based Rendering: From Theory to Implementation", 4th Edition, MIT Press, 2023（モンテカルロ積分、重点サンプリング）
- Goral, Torrance, Greenberg, Battaile, "Modeling the Interaction of Light Between Diffuse Surfaces", SIGGRAPH 1984（ラジオシティの原典）
- Akenine-Möller, Haines, Hoffman, Pesce, Iwanicki, Hillaire, "Real-Time Rendering", 4th Edition, CRC Press, 2018（大域照明、放射照度、SH の章）

## 関連ページ

- [GI](../index.md)
- [GI Comparison](../comparison.md)
- [AO Theory](../../ao/theory/index.md)
