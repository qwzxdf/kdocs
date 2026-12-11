---
title: Order-Independent Transparency (OIT)
tags:
  - 描画
---

# Order-Independent Transparency (OIT)

<strong>半透明はソートしないと崩れますが、入り組んだ形ではソートで解決できません</strong>。<strong>OIT（Order-Independent Transparency）は、描く順序に依存せず正しい半透明を作る手法の総称</strong>です。このセクションでは問題の整理・Depth Peeling・PPLL・WBOIT・確率的透明・ハイブリッドを 1 つずつ別のページで説明します。

## 問題の整理
<strong>画素ごとに複数の半透明の層が重なる</strong>場合、<strong>正しい色は奥から手前の順に合成した結果</strong>です。

$$
C = C_1\alpha_1 + (1-\alpha_1)\bigl(C_2\alpha_2 + (1-\alpha_2)(C_3\alpha_3 + \cdots)\bigr) \qquad \text{（1 が最も手前）}
$$

式の記号は、次のとおりです。

- $C_i$: $i$ 番目の層の色です。添え字 1 が最も手前で、番号が大きいほど奥です。
- $\alpha_i$: $i$ 番目の層の不透明度です。0〜1 で、1 ならその層が後ろを完全に隠します。
- $(1-\alpha_i)$: $i$ 番目の層を光が通り抜ける割合（透過率）です。0 なら、それより奥は見えません。

読み方は、「手前の層の色 ＋ 手前の層を通り抜けた光で見える、奥の層の合成結果」です。かっこの中が同じ形で入れ子になるので、手前から順に開くと、層ごとに「それより手前の層の透過率の積」を掛けた色を足した形になります。奥の層ほど、手前の層の $(1-\alpha)$ をたくさん掛けられて、暗く寄与します。

数字で追います。赤 $C_1 = (1,0,0)$、$\alpha_1 = 0.5$ が手前で、青 $C_2 = (0,0,1)$、$\alpha_2 = 0.5$ が奥なら、$C = 0.5 \times (1,0,0) + 0.5 \times (0.5 \times (0,0,1)) = (0.5, 0, 0.25)$ です（背景を含まない）。入れ替えて青が手前なら $(0.25, 0, 0.5)$ になって、結果が変わります。背景があるなら、さらに $(1-\alpha_1)(1-\alpha_2)$ に背景の色を掛けたものが足されます。

<strong>この式は層の順序に依存</strong>します。<strong>OIT は「層の順序」を知らなくても、この結果を近似または再現</strong>します。

| 方式 | 順序の扱い | 精度 | コスト | メモリ |
| --- | --- | --- | --- | --- |
| <strong>ソート（従来）</strong> | オブジェクト単位で並べる | 交差で破綻 | 小 | 小 |
| Depth Peeling | 深度を使って、1 層ずつ取り出す | 正確 | N 回の描画（N 層） | 中（N 枚） |
| PPLL | 全層を保存して、最後に並べる | 正確 | <strong>中（ソートが重い）</strong> | 大（画素 × 層数） |
| Weighted Blended | 順序を無視し、重みで近似 | 近似 | 小（1 パス） | 小（2 枚） |
| 確率的 | アルファを確率にして、TAA で平均 | 収束すれば正確 | 小〜中 | 小 |

## ページ一覧

| ページ | 内容 |
| --- | --- |
| [Depth Peeling](depth-peeling.md) | 手前の層から、1 枚ずつ剥ぐ |
| [PPLL](ppll.md) | 画素ごとのリストに集めて、並べ替える |
| [WBOIT](wboit.md) | 重み付き平均で、近似する |
| [Stochastic Transparency](stochastic.md) | ランダムに捨てて、平均する |
| [Hybrid Approaches and Choosing](hybrid.md) | 組み合わせと、選択の目安 |

## これだけ覚える

!!! abstract "まとめ"
    - [x] OIT は順序に依存しない半透明
    - [x] 正確さとコストのトレードオフ

## 参考

- Carpenter, "The A-buffer, an Antialiased Hidden Surface Method", SIGGRAPH 1984
- Everitt, "Interactive Order-Independent Transparency", NVIDIA White Paper, 2001（デプス ピーリング）
- Yang, Hensley, Grün, Thibieroz, "Real-Time Concurrent Linked List Construction on the GPU", Computer Graphics Forum (Eurographics Symposium on Rendering 2010)
- McGuire, Bavoil, "Weighted Blended Order-Independent Transparency", Journal of Computer Graphics Techniques, Vol. 2, No. 2, 2013
- Enderton, Sintorn, Shirley, Luebke, "Stochastic Transparency", Symposium on Interactive 3D Graphics and Games 2010
- Wyman, "Exploring and Expanding the Continuum of OIT Algorithms", High-Performance Graphics 2016

## 関連ページ

- [Translucency](../index.md)
- [Alpha Blending and Sorting](../blending-sorting/index.md)
- [Refraction](../refraction/index.md)
