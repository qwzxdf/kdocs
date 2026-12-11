---
title: Alpha Blending and Sorting
tags:
  - 描画
---

# Alpha Blending and Sorting

<strong>半透明は「手前の色」と「奥の色」をアルファ値で混ぜて表現します</strong>。<strong>混ぜる順序で結果が変わる</strong>ので、奥から手前の順（ソート）で描く必要があります。このセクションではブレンドの式・DirectX 11 のブレンド ステート・乗算済みアルファ・ソート・ソフト パーティクルを 1 つずつ別のページで説明します。

## アルファ ブレンドの式
<strong>ソース色 $C_s$</strong>（今描く）、<strong>ソース アルファ $\alpha_s$</strong>、デスティネーション色 $C_d$（すでにある）とします。

$$
C_{\text{out}} = C_s \cdot \alpha_s + C_d \cdot (1 - \alpha_s)
$$

式の記号は、次のとおりです。

- $C_s$: 今描こうとしている物の色です。RGB の各成分は 0〜1 です。
- $\alpha_s$: 今描く物の不透明度です。0 で完全に透明（何も混ざらない）、1 で不透明（下を完全に隠す）です。
- $C_d$: 画面（レンダー ターゲット）にすでにある色です。
- $C_{\text{out}}$: 混ぜた結果の色で、レンダー ターゲットに書き戻します。
- $(1 - \alpha_s)$: 下の色が透けて見える割合です。$\alpha_s$ と足して、いつも 1 になります。

読み方は、「結果 ＝ 今描く色を $\alpha_s$ の割合、すでにある色を残りの割合で混ぜた色」です。

<strong>α が 0.5 なら半分ずつ混ざり</strong>ます。<strong>この式は「後から描いた物ほど手前にある」</strong>ことを前提にしています。上書きされる側（$C_d$）には、それまでに描いた物の結果が入っているので、描く順序が、そのまま、手前か奥かの順序になるからです。

数字で追います。白（1, 1, 1）の背景に、赤（1, 0, 0）を $\alpha_s = 0.25$ で描くと、$0.25 \times (1,0,0) + 0.75 \times (1,1,1) = (1, 0.75, 0.75)$ で、薄い赤になります。$\alpha_s = 0.5$ なら $(1, 0.5, 0.5)$、$\alpha_s = 1$ なら $(1, 0, 0)$ で背景が見えません。

### 順序で結果が変わる

<strong>赤（α = 0.5）と青（α = 0.5）を白い背景に重ねる</strong>場合を考えます。

赤（α = 0.5）と青（α = 0.5）を白い背景に重ねる場合を考えます。赤を先に描くと、背景との混ざりは $0.5 \times (1,0,0) + 0.5 \times (1,1,1) = (1, 0.5, 0.5)$ です。続けて青を描くと $0.5 \times (0,0,1) + 0.5 \times (1, 0.5, 0.5) = (0.5, 0.25, 0.75)$ で、青っぽい紫になります（青が手前）。順序を逆にして、青を先、赤を後（赤が手前）に描くと、$(0.75, 0.25, 0.5)$ の赤っぽい紫になります。同じ 2 枚でも順序で結果が変わります。これがソートが必要な理由です。

<strong>どちらが手前か</strong>が <strong>見た目を決める</strong>ので、奥の物から先に描く必要があります。

## ページ一覧

| ページ | 内容 |
| --- | --- |
| [Blend State](blend-state.md) | DirectX 11 での設定 |
| [Premultiplied Alpha](premultiplied.md) | 式を単純にして、品質も上げる |
| [Sorting](sorting.md) | 描く順序の決め方 |
| [Soft Particles](soft-particles.md) | 深度を読んで、交差の硬い線を消す |

## これだけ覚える

!!! abstract "まとめ"
    - [x] 半透明は奥から手前へ混ぜながら描く
    - [x] 深度は書かず読むだけ

## 参考

- Porter, Duff, "Compositing Digital Images", SIGGRAPH 1984（アルファ合成の原典）
- Smith, "Image Compositing Fundamentals", Microsoft Technical Memo 4, 1995（乗算済みアルファ）
- Lorach, "Soft Particles", NVIDIA White Paper, 2007
- Akenine-Möller, Haines, Hoffman, Pesce, Iwanicki, Hillaire, "Real-Time Rendering", 4th Edition, CRC Press, 2018（透明、屈折、フレネルの章）

## 関連ページ

- [Translucency](../index.md)
- [OIT](../oit/index.md)
- [Alpha Testing](../alpha-test/index.md)
