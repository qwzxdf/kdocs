---
title: Aerial Perspective and Fog
tags:
  - 描画
---

# Aerial Perspective and Fog

<strong>遠くの景色は空気の層を通って、青く霞んで見えます</strong>。<strong>これを空気遠近法と呼び距離感を出すためにとても重要</strong>です。このセクションでは必要な理由・フォグの式・高さフォグ・太陽方向のにじみ・色を空に合わせる・物理に基づく空気遠近法・適用する場所を 1 つずつ別のページで説明します。

## なぜ必要か
<strong>フォグがない</strong>と<strong>遠くの物が近くの物と同じコントラストで見え</strong>、平面的でスケール感が出ません。フォグは遠い物ほど霞ませることで、奥行きを伝えます。

<svg class="fig illust" viewBox="0 0 780 220" role="img" aria-label="空気遠近法">
<text x="20" y="24" class="fig-title">フォグなし（上）とあり（下）：遠くほど空の色に近づく</text>
<polygon points="40,90 160,50 240,90 320,40 420,90 520,55 620,90 740,45 740,90" fill="#2d5a3d"/>
<polygon points="40,185 160,145 240,185 320,135 420,185 520,150 620,185 740,140 740,185" fill="#2d5a3d" opacity="0.9"/>
<polygon points="320,185 420,185 520,150 620,185 740,140 740,185" fill="#b8c9e0" opacity="0.65"/>
<polygon points="520,185 620,185 740,140 740,185" fill="#b8c9e0" opacity="0.4"/>
<text x="40" y="112" style="font-size:12px">全部同じ濃さ</text>
<text x="40" y="206" style="font-size:12px">遠いほど霞む</text>
</svg>

## 空気遠近法の物理

遠くの山が青く霞んで見える現象は画家たちが昔から「空気遠近法」と呼んで、絵に奥行きを出すために使ってきました。レオナルド・ダ・ヴィンチも遠景ほど青みを帯びてコントラストが下がる様子を記録しています。物理的には空気中の分子や微粒子が光を散らすために起きます。

遠くの物体から目に届く光は 2 つの変化を受けます。1 つは<strong>減衰</strong>です。物体から目に向かう光の一部は途中で空気に散らされて、別の方向へ逸れてしまいます。距離が長いほど物体本来の光は弱まります。もう 1 つは<strong>加算</strong>です。太陽や空から来た光が視線上の空気で目の方向へ散らされて、新しく目に入ってきます。これは物体とは無関係の空気自身の光で、青みがかっています（空が青い理由と同じレイリー散乱です）。この 2 つを合わせると遠景は「本来の色が薄れ空の色が混ざった」姿になります。

$$
C_\text{final} = C_\text{物体} \cdot T + C_\text{空気} \cdot (1 - T)
$$

- $C_\text{final}$: 画面に出る最終の色です。
- $C_\text{物体}$: 物体本来の色です。
- $C_\text{空気}$: 視線上の空気が目の方向へ散らす光の色です（空の色に近い、青みがかった色）。
- $T$: 透過率です。0〜1 の値で、物体の光が目まで届く割合を表します。距離が長いほど 0 に近づきます。$T=1$ なら霧がなく物体の色のまま、$T=0$ なら空気の色だけになります。

読み方は「物体の光を $T$ の割合だけ残し、減った $1-T$ の分を空気の光で置き換えたもの」です。前の段落の「減衰」が $C_\text{物体} \cdot T$、「加算」が $C_\text{空気} \cdot (1-T)$ に当たります。空気の光が $1-T$ になるのは、光が減った分だけ散乱された光があるとみなして、全体の明るさを保つ近似だからです。

数値で追います。物体の色（1 成分）を 0.8、空気の色を 0.6 とします。$T=0.9$（近い）なら $0.8 \times 0.9 + 0.6 \times 0.1 = 0.78$、$T=0.5$ なら 0.70、$T=0.1$（遠い）なら $0.8 \times 0.1 + 0.6 \times 0.9 = 0.62$ です。遠いほど空気の色 0.6 に近づきます。

ゲームではこれを<strong>フォグ</strong>として実装します。深度から距離を求め透過率 T を計算し、物体の色と空気の色を T で混ぜるだけです。式は単純ですが T の決め方（距離だけか高さも見るか）と空気の色の決め方（一定か、空から取るか太陽に応じて変えるか）で、見た目がまったく変わります。このセクションはその選択肢を順に見ていきます。

## ページ一覧

| ページ | 内容 |
| --- | --- |
| [Fog Equations](fog-equation.md) | 線形・指数・指数二乗 |
| [Height Fog](height-fog.md) | 低い所に霧がたまる |
| [Sun Inscatter](sun-inscatter.md) | 太陽の方向が明るく霞む |
| [Matching Fog Color to the Sky](color-match.md) | フォグの色の決め方 |
| [Physically Based Aerial Perspective](physical.md) | 散乱の LUT を使う |
| [Where to Apply Fog](where.md) | 夜・屋内・閉所の扱い |

## これだけ覚える

!!! abstract "まとめ"
    - [x] 距離で霞ませ空の色になじませる

## 参考

- Hillaire, "A Scalable and Production Ready Sky and Atmosphere Rendering Technique", Computer Graphics Forum (Eurographics Symposium on Rendering 2020)
- Wronski, "Volumetric Fog: Unified Compute Shader Based Solution to Atmospheric Scattering", SIGGRAPH 2014, Advances in Real-Time Rendering in Games
- Beer, "Bestimmung der Absorption des rothen Lichts in farbigen Flüssigkeiten", Annalen der Physik, 1852（吸収の法則）
- Akenine-Möller, Haines, Hoffman, Pesce, Iwanicki, Hillaire, "Real-Time Rendering", 4th Edition, CRC Press, 2018（参加媒質、雲、霧の章）

## 関連ページ

- [Sky and Atmosphere](../index.md)
- [Atmospheric Scattering](../scattering/index.md)
- [Volumetric Fog](../volumetric-fog/index.md)
