---
title: Half-Lambert
tags:
  - 描画
---

# Half-Lambert

[Lambert](lambert.md) で照らした球は光に背を向けた半分が真っ黒になります。光が 1 つしかない場面ではそれが自然です。ところが、ゲームのキャラクターは横から強い光を当てると、影の側が 1 色の黒い塊になり腕や顔の形が読めなくなります。環境光を足せば黒は消えますが、今度は影の側が平らな 1 色になります。そこで、Valve が Half-Life の時代から使ってきた小さな工夫が、Half-Lambert です。内積を 0.5 倍して 0.5 を足し、2 乗します。たったそれだけで光の裏側にも緩やかな明暗が残ります。このページでは式の意味と数値、HLSL（DirectX 11）の完成形、物理ベースの式と混ぜたときの注意を見ます。

!!! tip "ポイント"
    - 式は $\left(\tfrac12\,\mathbf{N}\cdot\mathbf{L}+\tfrac12\right)^2$ です。内積の範囲 $[-1,1]$ を $[0,1]$ に写してから 2 乗します。
    - 真裏（内積が $-1$）だけが 0 になり真横（内積が 0）でも 0.25 の明るさが残ります。
    - 負の内積を切る必要がありません。範囲を変換した時点で値は 0 以上です。
    - 影の側の形が読めるようになりますが、物理的な式ではありません。全方向の平均の明るさは Lambert の約 1.33 倍です。
    - シャドウ マップの影とは、別の話です。光が届かない面を Half-Lambert が明るくしても、影は消えません。
    - 使う場所はキャラクターや植物など影の側の形を見せたい物です。物理ベースの材質にはそのまま混ぜません。

## Lambert の裏側は平らに潰れる {#problem}

<svg class="fig flow" viewBox="0 0 720 270" role="img" aria-label="横から光を当てた球。Lambert と Half-Lambert">
<text x="14.0" y="22.0" text-anchor="start" style="font-size:14px;font-weight:700">横から光を当てた球：Half-Lambert は、裏側の形が残る</text>
<g transform="translate(60,60)"><g shape-rendering="crispEdges"><rect x="54" y="0" width="6" height="6" fill="rgb(111,111,111)"/><rect x="60" y="0" width="6" height="6" fill="rgb(137,137,137)"/><rect x="66" y="0" width="6" height="6" fill="rgb(155,155,155)"/><rect x="72" y="0" width="6" height="6" fill="rgb(170,170,170)"/><rect x="78" y="0" width="6" height="6" fill="rgb(183,183,183)"/><rect x="84" y="0" width="6" height="6" fill="rgb(192,192,192)"/><rect x="36" y="6" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="6" width="6" height="6" fill="rgb(40,40,40)"/><rect x="48" y="6" width="6" height="6" fill="rgb(96,96,96)"/><rect x="54" y="6" width="6" height="6" fill="rgb(125,125,125)"/><rect x="60" y="6" width="6" height="6" fill="rgb(146,146,146)"/><rect x="66" y="6" width="6" height="6" fill="rgb(163,163,163)"/><rect x="72" y="6" width="6" height="6" fill="rgb(177,177,177)"/><rect x="78" y="6" width="6" height="6" fill="rgb(189,189,189)"/><rect x="84" y="6" width="6" height="6" fill="rgb(200,200,200)"/><rect x="90" y="6" width="6" height="6" fill="rgb(209,209,209)"/><rect x="96" y="6" width="6" height="6" fill="rgb(216,216,216)"/><rect x="102" y="6" width="6" height="6" fill="rgb(220,220,220)"/><rect x="30" y="12" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="12" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="12" width="6" height="6" fill="rgb(62,62,62)"/><rect x="48" y="12" width="6" height="6" fill="rgb(103,103,103)"/><rect x="54" y="12" width="6" height="6" fill="rgb(129,129,129)"/><rect x="60" y="12" width="6" height="6" fill="rgb(149,149,149)"/><rect x="66" y="12" width="6" height="6" fill="rgb(165,165,165)"/><rect x="72" y="12" width="6" height="6" fill="rgb(179,179,179)"/><rect x="78" y="12" width="6" height="6" fill="rgb(191,191,191)"/><rect x="84" y="12" width="6" height="6" fill="rgb(202,202,202)"/><rect x="90" y="12" width="6" height="6" fill="rgb(212,212,212)"/><rect x="96" y="12" width="6" height="6" fill="rgb(220,220,220)"/><rect x="102" y="12" width="6" height="6" fill="rgb(227,227,227)"/><rect x="108" y="12" width="6" height="6" fill="rgb(232,232,232)"/><rect x="24" y="18" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="18" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="18" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="18" width="6" height="6" fill="rgb(68,68,68)"/><rect x="48" y="18" width="6" height="6" fill="rgb(106,106,106)"/><rect x="54" y="18" width="6" height="6" fill="rgb(130,130,130)"/><rect x="60" y="18" width="6" height="6" fill="rgb(150,150,150)"/><rect x="66" y="18" width="6" height="6" fill="rgb(166,166,166)"/><rect x="72" y="18" width="6" height="6" fill="rgb(180,180,180)"/><rect x="78" y="18" width="6" height="6" fill="rgb(192,192,192)"/><rect x="84" y="18" width="6" height="6" fill="rgb(203,203,203)"/><rect x="90" y="18" width="6" height="6" fill="rgb(213,213,213)"/><rect x="96" y="18" width="6" height="6" fill="rgb(221,221,221)"/><rect x="102" y="18" width="6" height="6" fill="rgb(229,229,229)"/><rect x="108" y="18" width="6" height="6" fill="rgb(236,236,236)"/><rect x="114" y="18" width="6" height="6" fill="rgb(240,240,240)"/><rect x="18" y="24" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="24" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="24" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="24" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="24" width="6" height="6" fill="rgb(69,69,69)"/><rect x="48" y="24" width="6" height="6" fill="rgb(105,105,105)"/><rect x="54" y="24" width="6" height="6" fill="rgb(130,130,130)"/><rect x="60" y="24" width="6" height="6" fill="rgb(149,149,149)"/><rect x="66" y="24" width="6" height="6" fill="rgb(165,165,165)"/><rect x="72" y="24" width="6" height="6" fill="rgb(179,179,179)"/><rect x="78" y="24" width="6" height="6" fill="rgb(192,192,192)"/><rect x="84" y="24" width="6" height="6" fill="rgb(203,203,203)"/><rect x="90" y="24" width="6" height="6" fill="rgb(213,213,213)"/><rect x="96" y="24" width="6" height="6" fill="rgb(222,222,222)"/><rect x="102" y="24" width="6" height="6" fill="rgb(230,230,230)"/><rect x="108" y="24" width="6" height="6" fill="rgb(237,237,237)"/><rect x="114" y="24" width="6" height="6" fill="rgb(242,242,242)"/><rect x="120" y="24" width="6" height="6" fill="rgb(246,246,246)"/><rect x="12" y="30" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="30" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="30" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="30" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="30" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="30" width="6" height="6" fill="rgb(66,66,66)"/><rect x="48" y="30" width="6" height="6" fill="rgb(103,103,103)"/><rect x="54" y="30" width="6" height="6" fill="rgb(128,128,128)"/><rect x="60" y="30" width="6" height="6" fill="rgb(148,148,148)"/><rect x="66" y="30" width="6" height="6" fill="rgb(164,164,164)"/><rect x="72" y="30" width="6" height="6" fill="rgb(178,178,178)"/><rect x="78" y="30" width="6" height="6" fill="rgb(191,191,191)"/><rect x="84" y="30" width="6" height="6" fill="rgb(202,202,202)"/><rect x="90" y="30" width="6" height="6" fill="rgb(212,212,212)"/><rect x="96" y="30" width="6" height="6" fill="rgb(221,221,221)"/><rect x="102" y="30" width="6" height="6" fill="rgb(229,229,229)"/><rect x="108" y="30" width="6" height="6" fill="rgb(236,236,236)"/><rect x="114" y="30" width="6" height="6" fill="rgb(243,243,243)"/><rect x="120" y="30" width="6" height="6" fill="rgb(248,248,248)"/><rect x="126" y="30" width="6" height="6" fill="rgb(251,251,251)"/><rect x="6" y="36" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="36" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="36" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="36" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="36" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="36" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="36" width="6" height="6" fill="rgb(60,60,60)"/><rect x="48" y="36" width="6" height="6" fill="rgb(100,100,100)"/><rect x="54" y="36" width="6" height="6" fill="rgb(126,126,126)"/><rect x="60" y="36" width="6" height="6" fill="rgb(145,145,145)"/><rect x="66" y="36" width="6" height="6" fill="rgb(162,162,162)"/><rect x="72" y="36" width="6" height="6" fill="rgb(176,176,176)"/><rect x="78" y="36" width="6" height="6" fill="rgb(189,189,189)"/><rect x="84" y="36" width="6" height="6" fill="rgb(200,200,200)"/><rect x="90" y="36" width="6" height="6" fill="rgb(210,210,210)"/><rect x="96" y="36" width="6" height="6" fill="rgb(220,220,220)"/><rect x="102" y="36" width="6" height="6" fill="rgb(228,228,228)"/><rect x="108" y="36" width="6" height="6" fill="rgb(236,236,236)"/><rect x="114" y="36" width="6" height="6" fill="rgb(242,242,242)"/><rect x="120" y="36" width="6" height="6" fill="rgb(248,248,248)"/><rect x="126" y="36" width="6" height="6" fill="rgb(252,252,252)"/><rect x="132" y="36" width="6" height="6" fill="rgb(252,252,252)"/><rect x="6" y="42" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="42" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="42" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="42" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="42" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="42" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="42" width="6" height="6" fill="rgb(51,51,51)"/><rect x="48" y="42" width="6" height="6" fill="rgb(95,95,95)"/><rect x="54" y="42" width="6" height="6" fill="rgb(122,122,122)"/><rect x="60" y="42" width="6" height="6" fill="rgb(142,142,142)"/><rect x="66" y="42" width="6" height="6" fill="rgb(159,159,159)"/><rect x="72" y="42" width="6" height="6" fill="rgb(174,174,174)"/><rect x="78" y="42" width="6" height="6" fill="rgb(187,187,187)"/><rect x="84" y="42" width="6" height="6" fill="rgb(198,198,198)"/><rect x="90" y="42" width="6" height="6" fill="rgb(209,209,209)"/><rect x="96" y="42" width="6" height="6" fill="rgb(218,218,218)"/><rect x="102" y="42" width="6" height="6" fill="rgb(227,227,227)"/><rect x="108" y="42" width="6" height="6" fill="rgb(234,234,234)"/><rect x="114" y="42" width="6" height="6" fill="rgb(241,241,241)"/><rect x="120" y="42" width="6" height="6" fill="rgb(247,247,247)"/><rect x="126" y="42" width="6" height="6" fill="rgb(252,252,252)"/><rect x="132" y="42" width="6" height="6" fill="rgb(255,255,255)"/><rect x="6" y="48" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="48" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="48" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="48" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="48" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="48" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="48" width="6" height="6" fill="rgb(37,37,37)"/><rect x="48" y="48" width="6" height="6" fill="rgb(89,89,89)"/><rect x="54" y="48" width="6" height="6" fill="rgb(117,117,117)"/><rect x="60" y="48" width="6" height="6" fill="rgb(138,138,138)"/><rect x="66" y="48" width="6" height="6" fill="rgb(156,156,156)"/><rect x="72" y="48" width="6" height="6" fill="rgb(171,171,171)"/><rect x="78" y="48" width="6" height="6" fill="rgb(184,184,184)"/><rect x="84" y="48" width="6" height="6" fill="rgb(196,196,196)"/><rect x="90" y="48" width="6" height="6" fill="rgb(206,206,206)"/><rect x="96" y="48" width="6" height="6" fill="rgb(216,216,216)"/><rect x="102" y="48" width="6" height="6" fill="rgb(225,225,225)"/><rect x="108" y="48" width="6" height="6" fill="rgb(232,232,232)"/><rect x="114" y="48" width="6" height="6" fill="rgb(240,240,240)"/><rect x="120" y="48" width="6" height="6" fill="rgb(246,246,246)"/><rect x="126" y="48" width="6" height="6" fill="rgb(251,251,251)"/><rect x="132" y="48" width="6" height="6" fill="rgb(255,255,255)"/><rect x="0" y="54" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="54" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="54" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="54" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="54" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="54" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="54" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="54" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="54" width="6" height="6" fill="rgb(81,81,81)"/><rect x="54" y="54" width="6" height="6" fill="rgb(112,112,112)"/><rect x="60" y="54" width="6" height="6" fill="rgb(134,134,134)"/><rect x="66" y="54" width="6" height="6" fill="rgb(152,152,152)"/><rect x="72" y="54" width="6" height="6" fill="rgb(167,167,167)"/><rect x="78" y="54" width="6" height="6" fill="rgb(181,181,181)"/><rect x="84" y="54" width="6" height="6" fill="rgb(193,193,193)"/><rect x="90" y="54" width="6" height="6" fill="rgb(203,203,203)"/><rect x="96" y="54" width="6" height="6" fill="rgb(213,213,213)"/><rect x="102" y="54" width="6" height="6" fill="rgb(222,222,222)"/><rect x="108" y="54" width="6" height="6" fill="rgb(230,230,230)"/><rect x="114" y="54" width="6" height="6" fill="rgb(237,237,237)"/><rect x="120" y="54" width="6" height="6" fill="rgb(244,244,244)"/><rect x="126" y="54" width="6" height="6" fill="rgb(249,249,249)"/><rect x="132" y="54" width="6" height="6" fill="rgb(253,253,253)"/><rect x="138" y="54" width="6" height="6" fill="rgb(254,254,254)"/><rect x="0" y="60" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="60" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="60" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="60" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="60" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="60" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="60" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="60" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="60" width="6" height="6" fill="rgb(71,71,71)"/><rect x="54" y="60" width="6" height="6" fill="rgb(105,105,105)"/><rect x="60" y="60" width="6" height="6" fill="rgb(128,128,128)"/><rect x="66" y="60" width="6" height="6" fill="rgb(147,147,147)"/><rect x="72" y="60" width="6" height="6" fill="rgb(163,163,163)"/><rect x="78" y="60" width="6" height="6" fill="rgb(177,177,177)"/><rect x="84" y="60" width="6" height="6" fill="rgb(189,189,189)"/><rect x="90" y="60" width="6" height="6" fill="rgb(200,200,200)"/><rect x="96" y="60" width="6" height="6" fill="rgb(210,210,210)"/><rect x="102" y="60" width="6" height="6" fill="rgb(219,219,219)"/><rect x="108" y="60" width="6" height="6" fill="rgb(228,228,228)"/><rect x="114" y="60" width="6" height="6" fill="rgb(235,235,235)"/><rect x="120" y="60" width="6" height="6" fill="rgb(242,242,242)"/><rect x="126" y="60" width="6" height="6" fill="rgb(247,247,247)"/><rect x="132" y="60" width="6" height="6" fill="rgb(252,252,252)"/><rect x="138" y="60" width="6" height="6" fill="rgb(253,253,253)"/><rect x="0" y="66" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="66" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="66" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="66" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="66" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="66" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="66" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="66" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="66" width="6" height="6" fill="rgb(57,57,57)"/><rect x="54" y="66" width="6" height="6" fill="rgb(97,97,97)"/><rect x="60" y="66" width="6" height="6" fill="rgb(122,122,122)"/><rect x="66" y="66" width="6" height="6" fill="rgb(142,142,142)"/><rect x="72" y="66" width="6" height="6" fill="rgb(158,158,158)"/><rect x="78" y="66" width="6" height="6" fill="rgb(173,173,173)"/><rect x="84" y="66" width="6" height="6" fill="rgb(185,185,185)"/><rect x="90" y="66" width="6" height="6" fill="rgb(197,197,197)"/><rect x="96" y="66" width="6" height="6" fill="rgb(207,207,207)"/><rect x="102" y="66" width="6" height="6" fill="rgb(216,216,216)"/><rect x="108" y="66" width="6" height="6" fill="rgb(225,225,225)"/><rect x="114" y="66" width="6" height="6" fill="rgb(232,232,232)"/><rect x="120" y="66" width="6" height="6" fill="rgb(239,239,239)"/><rect x="126" y="66" width="6" height="6" fill="rgb(245,245,245)"/><rect x="132" y="66" width="6" height="6" fill="rgb(249,249,249)"/><rect x="138" y="66" width="6" height="6" fill="rgb(251,251,251)"/><rect x="0" y="72" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="72" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="72" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="72" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="72" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="72" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="72" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="72" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="72" width="6" height="6" fill="rgb(34,34,34)"/><rect x="54" y="72" width="6" height="6" fill="rgb(87,87,87)"/><rect x="60" y="72" width="6" height="6" fill="rgb(115,115,115)"/><rect x="66" y="72" width="6" height="6" fill="rgb(136,136,136)"/><rect x="72" y="72" width="6" height="6" fill="rgb(153,153,153)"/><rect x="78" y="72" width="6" height="6" fill="rgb(168,168,168)"/><rect x="84" y="72" width="6" height="6" fill="rgb(181,181,181)"/><rect x="90" y="72" width="6" height="6" fill="rgb(193,193,193)"/><rect x="96" y="72" width="6" height="6" fill="rgb(203,203,203)"/><rect x="102" y="72" width="6" height="6" fill="rgb(213,213,213)"/><rect x="108" y="72" width="6" height="6" fill="rgb(221,221,221)"/><rect x="114" y="72" width="6" height="6" fill="rgb(229,229,229)"/><rect x="120" y="72" width="6" height="6" fill="rgb(236,236,236)"/><rect x="126" y="72" width="6" height="6" fill="rgb(242,242,242)"/><rect x="132" y="72" width="6" height="6" fill="rgb(246,246,246)"/><rect x="138" y="72" width="6" height="6" fill="rgb(248,248,248)"/><rect x="0" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="78" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="78" width="6" height="6" fill="rgb(74,74,74)"/><rect x="60" y="78" width="6" height="6" fill="rgb(106,106,106)"/><rect x="66" y="78" width="6" height="6" fill="rgb(129,129,129)"/><rect x="72" y="78" width="6" height="6" fill="rgb(147,147,147)"/><rect x="78" y="78" width="6" height="6" fill="rgb(163,163,163)"/><rect x="84" y="78" width="6" height="6" fill="rgb(176,176,176)"/><rect x="90" y="78" width="6" height="6" fill="rgb(188,188,188)"/><rect x="96" y="78" width="6" height="6" fill="rgb(199,199,199)"/><rect x="102" y="78" width="6" height="6" fill="rgb(209,209,209)"/><rect x="108" y="78" width="6" height="6" fill="rgb(217,217,217)"/><rect x="114" y="78" width="6" height="6" fill="rgb(225,225,225)"/><rect x="120" y="78" width="6" height="6" fill="rgb(232,232,232)"/><rect x="126" y="78" width="6" height="6" fill="rgb(238,238,238)"/><rect x="132" y="78" width="6" height="6" fill="rgb(242,242,242)"/><rect x="138" y="78" width="6" height="6" fill="rgb(244,244,244)"/><rect x="0" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="6" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="84" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="84" width="6" height="6" fill="rgb(57,57,57)"/><rect x="60" y="84" width="6" height="6" fill="rgb(96,96,96)"/><rect x="66" y="84" width="6" height="6" fill="rgb(121,121,121)"/><rect x="72" y="84" width="6" height="6" fill="rgb(141,141,141)"/><rect x="78" y="84" width="6" height="6" fill="rgb(157,157,157)"/><rect x="84" y="84" width="6" height="6" fill="rgb(171,171,171)"/><rect x="90" y="84" width="6" height="6" fill="rgb(183,183,183)"/><rect x="96" y="84" width="6" height="6" fill="rgb(194,194,194)"/><rect x="102" y="84" width="6" height="6" fill="rgb(204,204,204)"/><rect x="108" y="84" width="6" height="6" fill="rgb(213,213,213)"/><rect x="114" y="84" width="6" height="6" fill="rgb(221,221,221)"/><rect x="120" y="84" width="6" height="6" fill="rgb(228,228,228)"/><rect x="126" y="84" width="6" height="6" fill="rgb(234,234,234)"/><rect x="132" y="84" width="6" height="6" fill="rgb(238,238,238)"/><rect x="138" y="84" width="6" height="6" fill="rgb(238,238,238)"/><rect x="6" y="90" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="90" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="90" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="90" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="90" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="90" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="90" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="90" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="90" width="6" height="6" fill="rgb(23,23,23)"/><rect x="60" y="90" width="6" height="6" fill="rgb(83,83,83)"/><rect x="66" y="90" width="6" height="6" fill="rgb(112,112,112)"/><rect x="72" y="90" width="6" height="6" fill="rgb(133,133,133)"/><rect x="78" y="90" width="6" height="6" fill="rgb(150,150,150)"/><rect x="84" y="90" width="6" height="6" fill="rgb(165,165,165)"/><rect x="90" y="90" width="6" height="6" fill="rgb(177,177,177)"/><rect x="96" y="90" width="6" height="6" fill="rgb(189,189,189)"/><rect x="102" y="90" width="6" height="6" fill="rgb(199,199,199)"/><rect x="108" y="90" width="6" height="6" fill="rgb(208,208,208)"/><rect x="114" y="90" width="6" height="6" fill="rgb(216,216,216)"/><rect x="120" y="90" width="6" height="6" fill="rgb(223,223,223)"/><rect x="126" y="90" width="6" height="6" fill="rgb(229,229,229)"/><rect x="132" y="90" width="6" height="6" fill="rgb(233,233,233)"/><rect x="6" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="96" width="6" height="6" fill="rgb(0,0,0)"/><rect x="60" y="96" width="6" height="6" fill="rgb(66,66,66)"/><rect x="66" y="96" width="6" height="6" fill="rgb(100,100,100)"/><rect x="72" y="96" width="6" height="6" fill="rgb(124,124,124)"/><rect x="78" y="96" width="6" height="6" fill="rgb(142,142,142)"/><rect x="84" y="96" width="6" height="6" fill="rgb(158,158,158)"/><rect x="90" y="96" width="6" height="6" fill="rgb(171,171,171)"/><rect x="96" y="96" width="6" height="6" fill="rgb(183,183,183)"/><rect x="102" y="96" width="6" height="6" fill="rgb(193,193,193)"/><rect x="108" y="96" width="6" height="6" fill="rgb(203,203,203)"/><rect x="114" y="96" width="6" height="6" fill="rgb(211,211,211)"/><rect x="120" y="96" width="6" height="6" fill="rgb(218,218,218)"/><rect x="126" y="96" width="6" height="6" fill="rgb(224,224,224)"/><rect x="132" y="96" width="6" height="6" fill="rgb(227,227,227)"/><rect x="6" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="12" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="102" width="6" height="6" fill="rgb(0,0,0)"/><rect x="60" y="102" width="6" height="6" fill="rgb(37,37,37)"/><rect x="66" y="102" width="6" height="6" fill="rgb(86,86,86)"/><rect x="72" y="102" width="6" height="6" fill="rgb(113,113,113)"/><rect x="78" y="102" width="6" height="6" fill="rgb(133,133,133)"/><rect x="84" y="102" width="6" height="6" fill="rgb(150,150,150)"/><rect x="90" y="102" width="6" height="6" fill="rgb(164,164,164)"/><rect x="96" y="102" width="6" height="6" fill="rgb(176,176,176)"/><rect x="102" y="102" width="6" height="6" fill="rgb(187,187,187)"/><rect x="108" y="102" width="6" height="6" fill="rgb(197,197,197)"/><rect x="114" y="102" width="6" height="6" fill="rgb(205,205,205)"/><rect x="120" y="102" width="6" height="6" fill="rgb(212,212,212)"/><rect x="126" y="102" width="6" height="6" fill="rgb(217,217,217)"/><rect x="132" y="102" width="6" height="6" fill="rgb(217,217,217)"/><rect x="12" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="18" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="60" y="108" width="6" height="6" fill="rgb(0,0,0)"/><rect x="66" y="108" width="6" height="6" fill="rgb(67,67,67)"/><rect x="72" y="108" width="6" height="6" fill="rgb(100,100,100)"/><rect x="78" y="108" width="6" height="6" fill="rgb(123,123,123)"/><rect x="84" y="108" width="6" height="6" fill="rgb(141,141,141)"/><rect x="90" y="108" width="6" height="6" fill="rgb(156,156,156)"/><rect x="96" y="108" width="6" height="6" fill="rgb(169,169,169)"/><rect x="102" y="108" width="6" height="6" fill="rgb(180,180,180)"/><rect x="108" y="108" width="6" height="6" fill="rgb(190,190,190)"/><rect x="114" y="108" width="6" height="6" fill="rgb(198,198,198)"/><rect x="120" y="108" width="6" height="6" fill="rgb(204,204,204)"/><rect x="126" y="108" width="6" height="6" fill="rgb(208,208,208)"/><rect x="18" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="24" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="60" y="114" width="6" height="6" fill="rgb(0,0,0)"/><rect x="66" y="114" width="6" height="6" fill="rgb(30,30,30)"/><rect x="72" y="114" width="6" height="6" fill="rgb(83,83,83)"/><rect x="78" y="114" width="6" height="6" fill="rgb(110,110,110)"/><rect x="84" y="114" width="6" height="6" fill="rgb(130,130,130)"/><rect x="90" y="114" width="6" height="6" fill="rgb(146,146,146)"/><rect x="96" y="114" width="6" height="6" fill="rgb(160,160,160)"/><rect x="102" y="114" width="6" height="6" fill="rgb(171,171,171)"/><rect x="108" y="114" width="6" height="6" fill="rgb(181,181,181)"/><rect x="114" y="114" width="6" height="6" fill="rgb(189,189,189)"/><rect x="120" y="114" width="6" height="6" fill="rgb(195,195,195)"/><rect x="24" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="30" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="60" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="66" y="120" width="6" height="6" fill="rgb(0,0,0)"/><rect x="72" y="120" width="6" height="6" fill="rgb(57,57,57)"/><rect x="78" y="120" width="6" height="6" fill="rgb(93,93,93)"/><rect x="84" y="120" width="6" height="6" fill="rgb(116,116,116)"/><rect x="90" y="120" width="6" height="6" fill="rgb(134,134,134)"/><rect x="96" y="120" width="6" height="6" fill="rgb(149,149,149)"/><rect x="102" y="120" width="6" height="6" fill="rgb(161,161,161)"/><rect x="108" y="120" width="6" height="6" fill="rgb(171,171,171)"/><rect x="114" y="120" width="6" height="6" fill="rgb(178,178,178)"/><rect x="30" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="36" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="60" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="66" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="72" y="126" width="6" height="6" fill="rgb(0,0,0)"/><rect x="78" y="126" width="6" height="6" fill="rgb(68,68,68)"/><rect x="84" y="126" width="6" height="6" fill="rgb(98,98,98)"/><rect x="90" y="126" width="6" height="6" fill="rgb(119,119,119)"/><rect x="96" y="126" width="6" height="6" fill="rgb(135,135,135)"/><rect x="102" y="126" width="6" height="6" fill="rgb(147,147,147)"/><rect x="108" y="126" width="6" height="6" fill="rgb(155,155,155)"/><rect x="36" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="42" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="48" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="54" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="60" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="66" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="72" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="78" y="132" width="6" height="6" fill="rgb(0,0,0)"/><rect x="84" y="132" width="6" height="6" fill="rgb(69,69,69)"/><rect x="90" y="132" width="6" height="6" fill="rgb(96,96,96)"/><rect x="96" y="132" width="6" height="6" fill="rgb(113,113,113)"/><rect x="102" y="132" width="6" height="6" fill="rgb(122,122,122)"/><rect x="54" y="138" width="6" height="6" fill="rgb(0,0,0)"/><rect x="60" y="138" width="6" height="6" fill="rgb(0,0,0)"/><rect x="66" y="138" width="6" height="6" fill="rgb(0,0,0)"/><rect x="72" y="138" width="6" height="6" fill="rgb(0,0,0)"/><rect x="78" y="138" width="6" height="6" fill="rgb(0,0,0)"/><rect x="84" y="138" width="6" height="6" fill="rgb(0,0,0)"/></g><circle cx="72" cy="72" r="72" fill="none" stroke="#94a3b8" stroke-width="1.5"/></g>
<g transform="translate(420,60)"><g shape-rendering="crispEdges"><rect x="54" y="0" width="6" height="6" fill="rgb(155,155,155)"/><rect x="60" y="0" width="6" height="6" fill="rgb(167,167,167)"/><rect x="66" y="0" width="6" height="6" fill="rgb(177,177,177)"/><rect x="72" y="0" width="6" height="6" fill="rgb(186,186,186)"/><rect x="78" y="0" width="6" height="6" fill="rgb(194,194,194)"/><rect x="84" y="0" width="6" height="6" fill="rgb(201,201,201)"/><rect x="36" y="6" width="6" height="6" fill="rgb(123,123,123)"/><rect x="42" y="6" width="6" height="6" fill="rgb(138,138,138)"/><rect x="48" y="6" width="6" height="6" fill="rgb(150,150,150)"/><rect x="54" y="6" width="6" height="6" fill="rgb(161,161,161)"/><rect x="60" y="6" width="6" height="6" fill="rgb(171,171,171)"/><rect x="66" y="6" width="6" height="6" fill="rgb(181,181,181)"/><rect x="72" y="6" width="6" height="6" fill="rgb(190,190,190)"/><rect x="78" y="6" width="6" height="6" fill="rgb(198,198,198)"/><rect x="84" y="6" width="6" height="6" fill="rgb(206,206,206)"/><rect x="90" y="6" width="6" height="6" fill="rgb(213,213,213)"/><rect x="96" y="6" width="6" height="6" fill="rgb(219,219,219)"/><rect x="102" y="6" width="6" height="6" fill="rgb(223,223,223)"/><rect x="30" y="12" width="6" height="6" fill="rgb(115,115,115)"/><rect x="36" y="12" width="6" height="6" fill="rgb(129,129,129)"/><rect x="42" y="12" width="6" height="6" fill="rgb(141,141,141)"/><rect x="48" y="12" width="6" height="6" fill="rgb(153,153,153)"/><rect x="54" y="12" width="6" height="6" fill="rgb(163,163,163)"/><rect x="60" y="12" width="6" height="6" fill="rgb(173,173,173)"/><rect x="66" y="12" width="6" height="6" fill="rgb(183,183,183)"/><rect x="72" y="12" width="6" height="6" fill="rgb(192,192,192)"/><rect x="78" y="12" width="6" height="6" fill="rgb(200,200,200)"/><rect x="84" y="12" width="6" height="6" fill="rgb(208,208,208)"/><rect x="90" y="12" width="6" height="6" fill="rgb(216,216,216)"/><rect x="96" y="12" width="6" height="6" fill="rgb(223,223,223)"/><rect x="102" y="12" width="6" height="6" fill="rgb(229,229,229)"/><rect x="108" y="12" width="6" height="6" fill="rgb(233,233,233)"/><rect x="24" y="18" width="6" height="6" fill="rgb(104,104,104)"/><rect x="30" y="18" width="6" height="6" fill="rgb(118,118,118)"/><rect x="36" y="18" width="6" height="6" fill="rgb(131,131,131)"/><rect x="42" y="18" width="6" height="6" fill="rgb(143,143,143)"/><rect x="48" y="18" width="6" height="6" fill="rgb(153,153,153)"/><rect x="54" y="18" width="6" height="6" fill="rgb(164,164,164)"/><rect x="60" y="18" width="6" height="6" fill="rgb(174,174,174)"/><rect x="66" y="18" width="6" height="6" fill="rgb(183,183,183)"/><rect x="72" y="18" width="6" height="6" fill="rgb(192,192,192)"/><rect x="78" y="18" width="6" height="6" fill="rgb(201,201,201)"/><rect x="84" y="18" width="6" height="6" fill="rgb(209,209,209)"/><rect x="90" y="18" width="6" height="6" fill="rgb(217,217,217)"/><rect x="96" y="18" width="6" height="6" fill="rgb(224,224,224)"/><rect x="102" y="18" width="6" height="6" fill="rgb(231,231,231)"/><rect x="108" y="18" width="6" height="6" fill="rgb(236,236,236)"/><rect x="114" y="18" width="6" height="6" fill="rgb(241,241,241)"/><rect x="18" y="24" width="6" height="6" fill="rgb(91,91,91)"/><rect x="24" y="24" width="6" height="6" fill="rgb(106,106,106)"/><rect x="30" y="24" width="6" height="6" fill="rgb(119,119,119)"/><rect x="36" y="24" width="6" height="6" fill="rgb(131,131,131)"/><rect x="42" y="24" width="6" height="6" fill="rgb(143,143,143)"/><rect x="48" y="24" width="6" height="6" fill="rgb(153,153,153)"/><rect x="54" y="24" width="6" height="6" fill="rgb(164,164,164)"/><rect x="60" y="24" width="6" height="6" fill="rgb(173,173,173)"/><rect x="66" y="24" width="6" height="6" fill="rgb(183,183,183)"/><rect x="72" y="24" width="6" height="6" fill="rgb(192,192,192)"/><rect x="78" y="24" width="6" height="6" fill="rgb(200,200,200)"/><rect x="84" y="24" width="6" height="6" fill="rgb(209,209,209)"/><rect x="90" y="24" width="6" height="6" fill="rgb(217,217,217)"/><rect x="96" y="24" width="6" height="6" fill="rgb(224,224,224)"/><rect x="102" y="24" width="6" height="6" fill="rgb(231,231,231)"/><rect x="108" y="24" width="6" height="6" fill="rgb(237,237,237)"/><rect x="114" y="24" width="6" height="6" fill="rgb(243,243,243)"/><rect x="120" y="24" width="6" height="6" fill="rgb(247,247,247)"/><rect x="12" y="30" width="6" height="6" fill="rgb(77,77,77)"/><rect x="18" y="30" width="6" height="6" fill="rgb(93,93,93)"/><rect x="24" y="30" width="6" height="6" fill="rgb(107,107,107)"/><rect x="30" y="30" width="6" height="6" fill="rgb(119,119,119)"/><rect x="36" y="30" width="6" height="6" fill="rgb(131,131,131)"/><rect x="42" y="30" width="6" height="6" fill="rgb(142,142,142)"/><rect x="48" y="30" width="6" height="6" fill="rgb(153,153,153)"/><rect x="54" y="30" width="6" height="6" fill="rgb(163,163,163)"/><rect x="60" y="30" width="6" height="6" fill="rgb(172,172,172)"/><rect x="66" y="30" width="6" height="6" fill="rgb(182,182,182)"/><rect x="72" y="30" width="6" height="6" fill="rgb(191,191,191)"/><rect x="78" y="30" width="6" height="6" fill="rgb(200,200,200)"/><rect x="84" y="30" width="6" height="6" fill="rgb(208,208,208)"/><rect x="90" y="30" width="6" height="6" fill="rgb(216,216,216)"/><rect x="96" y="30" width="6" height="6" fill="rgb(223,223,223)"/><rect x="102" y="30" width="6" height="6" fill="rgb(231,231,231)"/><rect x="108" y="30" width="6" height="6" fill="rgb(237,237,237)"/><rect x="114" y="30" width="6" height="6" fill="rgb(243,243,243)"/><rect x="120" y="30" width="6" height="6" fill="rgb(248,248,248)"/><rect x="126" y="30" width="6" height="6" fill="rgb(251,251,251)"/><rect x="6" y="36" width="6" height="6" fill="rgb(58,58,58)"/><rect x="12" y="36" width="6" height="6" fill="rgb(78,78,78)"/><rect x="18" y="36" width="6" height="6" fill="rgb(93,93,93)"/><rect x="24" y="36" width="6" height="6" fill="rgb(106,106,106)"/><rect x="30" y="36" width="6" height="6" fill="rgb(118,118,118)"/><rect x="36" y="36" width="6" height="6" fill="rgb(130,130,130)"/><rect x="42" y="36" width="6" height="6" fill="rgb(141,141,141)"/><rect x="48" y="36" width="6" height="6" fill="rgb(151,151,151)"/><rect x="54" y="36" width="6" height="6" fill="rgb(162,162,162)"/><rect x="60" y="36" width="6" height="6" fill="rgb(171,171,171)"/><rect x="66" y="36" width="6" height="6" fill="rgb(181,181,181)"/><rect x="72" y="36" width="6" height="6" fill="rgb(190,190,190)"/><rect x="78" y="36" width="6" height="6" fill="rgb(198,198,198)"/><rect x="84" y="36" width="6" height="6" fill="rgb(207,207,207)"/><rect x="90" y="36" width="6" height="6" fill="rgb(215,215,215)"/><rect x="96" y="36" width="6" height="6" fill="rgb(222,222,222)"/><rect x="102" y="36" width="6" height="6" fill="rgb(230,230,230)"/><rect x="108" y="36" width="6" height="6" fill="rgb(236,236,236)"/><rect x="114" y="36" width="6" height="6" fill="rgb(243,243,243)"/><rect x="120" y="36" width="6" height="6" fill="rgb(248,248,248)"/><rect x="126" y="36" width="6" height="6" fill="rgb(252,252,252)"/><rect x="132" y="36" width="6" height="6" fill="rgb(252,252,252)"/><rect x="6" y="42" width="6" height="6" fill="rgb(61,61,61)"/><rect x="12" y="42" width="6" height="6" fill="rgb(78,78,78)"/><rect x="18" y="42" width="6" height="6" fill="rgb(92,92,92)"/><rect x="24" y="42" width="6" height="6" fill="rgb(105,105,105)"/><rect x="30" y="42" width="6" height="6" fill="rgb(117,117,117)"/><rect x="36" y="42" width="6" height="6" fill="rgb(129,129,129)"/><rect x="42" y="42" width="6" height="6" fill="rgb(139,139,139)"/><rect x="48" y="42" width="6" height="6" fill="rgb(150,150,150)"/><rect x="54" y="42" width="6" height="6" fill="rgb(160,160,160)"/><rect x="60" y="42" width="6" height="6" fill="rgb(170,170,170)"/><rect x="66" y="42" width="6" height="6" fill="rgb(179,179,179)"/><rect x="72" y="42" width="6" height="6" fill="rgb(188,188,188)"/><rect x="78" y="42" width="6" height="6" fill="rgb(197,197,197)"/><rect x="84" y="42" width="6" height="6" fill="rgb(205,205,205)"/><rect x="90" y="42" width="6" height="6" fill="rgb(213,213,213)"/><rect x="96" y="42" width="6" height="6" fill="rgb(221,221,221)"/><rect x="102" y="42" width="6" height="6" fill="rgb(228,228,228)"/><rect x="108" y="42" width="6" height="6" fill="rgb(235,235,235)"/><rect x="114" y="42" width="6" height="6" fill="rgb(242,242,242)"/><rect x="120" y="42" width="6" height="6" fill="rgb(247,247,247)"/><rect x="126" y="42" width="6" height="6" fill="rgb(252,252,252)"/><rect x="132" y="42" width="6" height="6" fill="rgb(255,255,255)"/><rect x="6" y="48" width="6" height="6" fill="rgb(61,61,61)"/><rect x="12" y="48" width="6" height="6" fill="rgb(77,77,77)"/><rect x="18" y="48" width="6" height="6" fill="rgb(91,91,91)"/><rect x="24" y="48" width="6" height="6" fill="rgb(103,103,103)"/><rect x="30" y="48" width="6" height="6" fill="rgb(115,115,115)"/><rect x="36" y="48" width="6" height="6" fill="rgb(127,127,127)"/><rect x="42" y="48" width="6" height="6" fill="rgb(138,138,138)"/><rect x="48" y="48" width="6" height="6" fill="rgb(148,148,148)"/><rect x="54" y="48" width="6" height="6" fill="rgb(158,158,158)"/><rect x="60" y="48" width="6" height="6" fill="rgb(168,168,168)"/><rect x="66" y="48" width="6" height="6" fill="rgb(177,177,177)"/><rect x="72" y="48" width="6" height="6" fill="rgb(186,186,186)"/><rect x="78" y="48" width="6" height="6" fill="rgb(195,195,195)"/><rect x="84" y="48" width="6" height="6" fill="rgb(203,203,203)"/><rect x="90" y="48" width="6" height="6" fill="rgb(211,211,211)"/><rect x="96" y="48" width="6" height="6" fill="rgb(219,219,219)"/><rect x="102" y="48" width="6" height="6" fill="rgb(227,227,227)"/><rect x="108" y="48" width="6" height="6" fill="rgb(234,234,234)"/><rect x="114" y="48" width="6" height="6" fill="rgb(240,240,240)"/><rect x="120" y="48" width="6" height="6" fill="rgb(246,246,246)"/><rect x="126" y="48" width="6" height="6" fill="rgb(251,251,251)"/><rect x="132" y="48" width="6" height="6" fill="rgb(255,255,255)"/><rect x="0" y="54" width="6" height="6" fill="rgb(39,39,39)"/><rect x="6" y="54" width="6" height="6" fill="rgb(59,59,59)"/><rect x="12" y="54" width="6" height="6" fill="rgb(75,75,75)"/><rect x="18" y="54" width="6" height="6" fill="rgb(89,89,89)"/><rect x="24" y="54" width="6" height="6" fill="rgb(101,101,101)"/><rect x="30" y="54" width="6" height="6" fill="rgb(113,113,113)"/><rect x="36" y="54" width="6" height="6" fill="rgb(124,124,124)"/><rect x="42" y="54" width="6" height="6" fill="rgb(135,135,135)"/><rect x="48" y="54" width="6" height="6" fill="rgb(146,146,146)"/><rect x="54" y="54" width="6" height="6" fill="rgb(156,156,156)"/><rect x="60" y="54" width="6" height="6" fill="rgb(165,165,165)"/><rect x="66" y="54" width="6" height="6" fill="rgb(175,175,175)"/><rect x="72" y="54" width="6" height="6" fill="rgb(184,184,184)"/><rect x="78" y="54" width="6" height="6" fill="rgb(193,193,193)"/><rect x="84" y="54" width="6" height="6" fill="rgb(201,201,201)"/><rect x="90" y="54" width="6" height="6" fill="rgb(209,209,209)"/><rect x="96" y="54" width="6" height="6" fill="rgb(217,217,217)"/><rect x="102" y="54" width="6" height="6" fill="rgb(224,224,224)"/><rect x="108" y="54" width="6" height="6" fill="rgb(232,232,232)"/><rect x="114" y="54" width="6" height="6" fill="rgb(238,238,238)"/><rect x="120" y="54" width="6" height="6" fill="rgb(244,244,244)"/><rect x="126" y="54" width="6" height="6" fill="rgb(249,249,249)"/><rect x="132" y="54" width="6" height="6" fill="rgb(253,253,253)"/><rect x="138" y="54" width="6" height="6" fill="rgb(254,254,254)"/><rect x="0" y="60" width="6" height="6" fill="rgb(38,38,38)"/><rect x="6" y="60" width="6" height="6" fill="rgb(57,57,57)"/><rect x="12" y="60" width="6" height="6" fill="rgb(73,73,73)"/><rect x="18" y="60" width="6" height="6" fill="rgb(86,86,86)"/><rect x="24" y="60" width="6" height="6" fill="rgb(99,99,99)"/><rect x="30" y="60" width="6" height="6" fill="rgb(111,111,111)"/><rect x="36" y="60" width="6" height="6" fill="rgb(122,122,122)"/><rect x="42" y="60" width="6" height="6" fill="rgb(133,133,133)"/><rect x="48" y="60" width="6" height="6" fill="rgb(143,143,143)"/><rect x="54" y="60" width="6" height="6" fill="rgb(153,153,153)"/><rect x="60" y="60" width="6" height="6" fill="rgb(163,163,163)"/><rect x="66" y="60" width="6" height="6" fill="rgb(172,172,172)"/><rect x="72" y="60" width="6" height="6" fill="rgb(181,181,181)"/><rect x="78" y="60" width="6" height="6" fill="rgb(190,190,190)"/><rect x="84" y="60" width="6" height="6" fill="rgb(199,199,199)"/><rect x="90" y="60" width="6" height="6" fill="rgb(207,207,207)"/><rect x="96" y="60" width="6" height="6" fill="rgb(215,215,215)"/><rect x="102" y="60" width="6" height="6" fill="rgb(222,222,222)"/><rect x="108" y="60" width="6" height="6" fill="rgb(229,229,229)"/><rect x="114" y="60" width="6" height="6" fill="rgb(236,236,236)"/><rect x="120" y="60" width="6" height="6" fill="rgb(242,242,242)"/><rect x="126" y="60" width="6" height="6" fill="rgb(247,247,247)"/><rect x="132" y="60" width="6" height="6" fill="rgb(252,252,252)"/><rect x="138" y="60" width="6" height="6" fill="rgb(253,253,253)"/><rect x="0" y="66" width="6" height="6" fill="rgb(36,36,36)"/><rect x="6" y="66" width="6" height="6" fill="rgb(55,55,55)"/><rect x="12" y="66" width="6" height="6" fill="rgb(70,70,70)"/><rect x="18" y="66" width="6" height="6" fill="rgb(83,83,83)"/><rect x="24" y="66" width="6" height="6" fill="rgb(96,96,96)"/><rect x="30" y="66" width="6" height="6" fill="rgb(108,108,108)"/><rect x="36" y="66" width="6" height="6" fill="rgb(119,119,119)"/><rect x="42" y="66" width="6" height="6" fill="rgb(130,130,130)"/><rect x="48" y="66" width="6" height="6" fill="rgb(140,140,140)"/><rect x="54" y="66" width="6" height="6" fill="rgb(150,150,150)"/><rect x="60" y="66" width="6" height="6" fill="rgb(160,160,160)"/><rect x="66" y="66" width="6" height="6" fill="rgb(169,169,169)"/><rect x="72" y="66" width="6" height="6" fill="rgb(179,179,179)"/><rect x="78" y="66" width="6" height="6" fill="rgb(187,187,187)"/><rect x="84" y="66" width="6" height="6" fill="rgb(196,196,196)"/><rect x="90" y="66" width="6" height="6" fill="rgb(204,204,204)"/><rect x="96" y="66" width="6" height="6" fill="rgb(212,212,212)"/><rect x="102" y="66" width="6" height="6" fill="rgb(219,219,219)"/><rect x="108" y="66" width="6" height="6" fill="rgb(227,227,227)"/><rect x="114" y="66" width="6" height="6" fill="rgb(233,233,233)"/><rect x="120" y="66" width="6" height="6" fill="rgb(239,239,239)"/><rect x="126" y="66" width="6" height="6" fill="rgb(245,245,245)"/><rect x="132" y="66" width="6" height="6" fill="rgb(249,249,249)"/><rect x="138" y="66" width="6" height="6" fill="rgb(251,251,251)"/><rect x="0" y="72" width="6" height="6" fill="rgb(32,32,32)"/><rect x="6" y="72" width="6" height="6" fill="rgb(51,51,51)"/><rect x="12" y="72" width="6" height="6" fill="rgb(66,66,66)"/><rect x="18" y="72" width="6" height="6" fill="rgb(80,80,80)"/><rect x="24" y="72" width="6" height="6" fill="rgb(93,93,93)"/><rect x="30" y="72" width="6" height="6" fill="rgb(105,105,105)"/><rect x="36" y="72" width="6" height="6" fill="rgb(116,116,116)"/><rect x="42" y="72" width="6" height="6" fill="rgb(127,127,127)"/><rect x="48" y="72" width="6" height="6" fill="rgb(137,137,137)"/><rect x="54" y="72" width="6" height="6" fill="rgb(147,147,147)"/><rect x="60" y="72" width="6" height="6" fill="rgb(157,157,157)"/><rect x="66" y="72" width="6" height="6" fill="rgb(166,166,166)"/><rect x="72" y="72" width="6" height="6" fill="rgb(176,176,176)"/><rect x="78" y="72" width="6" height="6" fill="rgb(184,184,184)"/><rect x="84" y="72" width="6" height="6" fill="rgb(193,193,193)"/><rect x="90" y="72" width="6" height="6" fill="rgb(201,201,201)"/><rect x="96" y="72" width="6" height="6" fill="rgb(209,209,209)"/><rect x="102" y="72" width="6" height="6" fill="rgb(216,216,216)"/><rect x="108" y="72" width="6" height="6" fill="rgb(224,224,224)"/><rect x="114" y="72" width="6" height="6" fill="rgb(230,230,230)"/><rect x="120" y="72" width="6" height="6" fill="rgb(236,236,236)"/><rect x="126" y="72" width="6" height="6" fill="rgb(242,242,242)"/><rect x="132" y="72" width="6" height="6" fill="rgb(246,246,246)"/><rect x="138" y="72" width="6" height="6" fill="rgb(248,248,248)"/><rect x="0" y="78" width="6" height="6" fill="rgb(28,28,28)"/><rect x="6" y="78" width="6" height="6" fill="rgb(47,47,47)"/><rect x="12" y="78" width="6" height="6" fill="rgb(63,63,63)"/><rect x="18" y="78" width="6" height="6" fill="rgb(76,76,76)"/><rect x="24" y="78" width="6" height="6" fill="rgb(89,89,89)"/><rect x="30" y="78" width="6" height="6" fill="rgb(101,101,101)"/><rect x="36" y="78" width="6" height="6" fill="rgb(113,113,113)"/><rect x="42" y="78" width="6" height="6" fill="rgb(123,123,123)"/><rect x="48" y="78" width="6" height="6" fill="rgb(134,134,134)"/><rect x="54" y="78" width="6" height="6" fill="rgb(144,144,144)"/><rect x="60" y="78" width="6" height="6" fill="rgb(154,154,154)"/><rect x="66" y="78" width="6" height="6" fill="rgb(163,163,163)"/><rect x="72" y="78" width="6" height="6" fill="rgb(172,172,172)"/><rect x="78" y="78" width="6" height="6" fill="rgb(181,181,181)"/><rect x="84" y="78" width="6" height="6" fill="rgb(190,190,190)"/><rect x="90" y="78" width="6" height="6" fill="rgb(198,198,198)"/><rect x="96" y="78" width="6" height="6" fill="rgb(206,206,206)"/><rect x="102" y="78" width="6" height="6" fill="rgb(213,213,213)"/><rect x="108" y="78" width="6" height="6" fill="rgb(220,220,220)"/><rect x="114" y="78" width="6" height="6" fill="rgb(227,227,227)"/><rect x="120" y="78" width="6" height="6" fill="rgb(233,233,233)"/><rect x="126" y="78" width="6" height="6" fill="rgb(239,239,239)"/><rect x="132" y="78" width="6" height="6" fill="rgb(243,243,243)"/><rect x="138" y="78" width="6" height="6" fill="rgb(244,244,244)"/><rect x="0" y="84" width="6" height="6" fill="rgb(21,21,21)"/><rect x="6" y="84" width="6" height="6" fill="rgb(42,42,42)"/><rect x="12" y="84" width="6" height="6" fill="rgb(58,58,58)"/><rect x="18" y="84" width="6" height="6" fill="rgb(72,72,72)"/><rect x="24" y="84" width="6" height="6" fill="rgb(85,85,85)"/><rect x="30" y="84" width="6" height="6" fill="rgb(97,97,97)"/><rect x="36" y="84" width="6" height="6" fill="rgb(109,109,109)"/><rect x="42" y="84" width="6" height="6" fill="rgb(120,120,120)"/><rect x="48" y="84" width="6" height="6" fill="rgb(130,130,130)"/><rect x="54" y="84" width="6" height="6" fill="rgb(140,140,140)"/><rect x="60" y="84" width="6" height="6" fill="rgb(150,150,150)"/><rect x="66" y="84" width="6" height="6" fill="rgb(160,160,160)"/><rect x="72" y="84" width="6" height="6" fill="rgb(169,169,169)"/><rect x="78" y="84" width="6" height="6" fill="rgb(178,178,178)"/><rect x="84" y="84" width="6" height="6" fill="rgb(186,186,186)"/><rect x="90" y="84" width="6" height="6" fill="rgb(194,194,194)"/><rect x="96" y="84" width="6" height="6" fill="rgb(202,202,202)"/><rect x="102" y="84" width="6" height="6" fill="rgb(210,210,210)"/><rect x="108" y="84" width="6" height="6" fill="rgb(217,217,217)"/><rect x="114" y="84" width="6" height="6" fill="rgb(223,223,223)"/><rect x="120" y="84" width="6" height="6" fill="rgb(230,230,230)"/><rect x="126" y="84" width="6" height="6" fill="rgb(235,235,235)"/><rect x="132" y="84" width="6" height="6" fill="rgb(239,239,239)"/><rect x="138" y="84" width="6" height="6" fill="rgb(239,239,239)"/><rect x="6" y="90" width="6" height="6" fill="rgb(37,37,37)"/><rect x="12" y="90" width="6" height="6" fill="rgb(53,53,53)"/><rect x="18" y="90" width="6" height="6" fill="rgb(68,68,68)"/><rect x="24" y="90" width="6" height="6" fill="rgb(81,81,81)"/><rect x="30" y="90" width="6" height="6" fill="rgb(93,93,93)"/><rect x="36" y="90" width="6" height="6" fill="rgb(105,105,105)"/><rect x="42" y="90" width="6" height="6" fill="rgb(116,116,116)"/><rect x="48" y="90" width="6" height="6" fill="rgb(126,126,126)"/><rect x="54" y="90" width="6" height="6" fill="rgb(136,136,136)"/><rect x="60" y="90" width="6" height="6" fill="rgb(146,146,146)"/><rect x="66" y="90" width="6" height="6" fill="rgb(156,156,156)"/><rect x="72" y="90" width="6" height="6" fill="rgb(165,165,165)"/><rect x="78" y="90" width="6" height="6" fill="rgb(174,174,174)"/><rect x="84" y="90" width="6" height="6" fill="rgb(182,182,182)"/><rect x="90" y="90" width="6" height="6" fill="rgb(190,190,190)"/><rect x="96" y="90" width="6" height="6" fill="rgb(198,198,198)"/><rect x="102" y="90" width="6" height="6" fill="rgb(206,206,206)"/><rect x="108" y="90" width="6" height="6" fill="rgb(213,213,213)"/><rect x="114" y="90" width="6" height="6" fill="rgb(219,219,219)"/><rect x="120" y="90" width="6" height="6" fill="rgb(225,225,225)"/><rect x="126" y="90" width="6" height="6" fill="rgb(231,231,231)"/><rect x="132" y="90" width="6" height="6" fill="rgb(234,234,234)"/><rect x="6" y="96" width="6" height="6" fill="rgb(30,30,30)"/><rect x="12" y="96" width="6" height="6" fill="rgb(48,48,48)"/><rect x="18" y="96" width="6" height="6" fill="rgb(63,63,63)"/><rect x="24" y="96" width="6" height="6" fill="rgb(76,76,76)"/><rect x="30" y="96" width="6" height="6" fill="rgb(88,88,88)"/><rect x="36" y="96" width="6" height="6" fill="rgb(100,100,100)"/><rect x="42" y="96" width="6" height="6" fill="rgb(111,111,111)"/><rect x="48" y="96" width="6" height="6" fill="rgb(122,122,122)"/><rect x="54" y="96" width="6" height="6" fill="rgb(132,132,132)"/><rect x="60" y="96" width="6" height="6" fill="rgb(142,142,142)"/><rect x="66" y="96" width="6" height="6" fill="rgb(152,152,152)"/><rect x="72" y="96" width="6" height="6" fill="rgb(161,161,161)"/><rect x="78" y="96" width="6" height="6" fill="rgb(170,170,170)"/><rect x="84" y="96" width="6" height="6" fill="rgb(178,178,178)"/><rect x="90" y="96" width="6" height="6" fill="rgb(186,186,186)"/><rect x="96" y="96" width="6" height="6" fill="rgb(194,194,194)"/><rect x="102" y="96" width="6" height="6" fill="rgb(202,202,202)"/><rect x="108" y="96" width="6" height="6" fill="rgb(209,209,209)"/><rect x="114" y="96" width="6" height="6" fill="rgb(215,215,215)"/><rect x="120" y="96" width="6" height="6" fill="rgb(221,221,221)"/><rect x="126" y="96" width="6" height="6" fill="rgb(226,226,226)"/><rect x="132" y="96" width="6" height="6" fill="rgb(228,228,228)"/><rect x="6" y="102" width="6" height="6" fill="rgb(19,19,19)"/><rect x="12" y="102" width="6" height="6" fill="rgb(41,41,41)"/><rect x="18" y="102" width="6" height="6" fill="rgb(57,57,57)"/><rect x="24" y="102" width="6" height="6" fill="rgb(71,71,71)"/><rect x="30" y="102" width="6" height="6" fill="rgb(83,83,83)"/><rect x="36" y="102" width="6" height="6" fill="rgb(95,95,95)"/><rect x="42" y="102" width="6" height="6" fill="rgb(107,107,107)"/><rect x="48" y="102" width="6" height="6" fill="rgb(117,117,117)"/><rect x="54" y="102" width="6" height="6" fill="rgb(128,128,128)"/><rect x="60" y="102" width="6" height="6" fill="rgb(138,138,138)"/><rect x="66" y="102" width="6" height="6" fill="rgb(147,147,147)"/><rect x="72" y="102" width="6" height="6" fill="rgb(156,156,156)"/><rect x="78" y="102" width="6" height="6" fill="rgb(165,165,165)"/><rect x="84" y="102" width="6" height="6" fill="rgb(174,174,174)"/><rect x="90" y="102" width="6" height="6" fill="rgb(182,182,182)"/><rect x="96" y="102" width="6" height="6" fill="rgb(190,190,190)"/><rect x="102" y="102" width="6" height="6" fill="rgb(197,197,197)"/><rect x="108" y="102" width="6" height="6" fill="rgb(204,204,204)"/><rect x="114" y="102" width="6" height="6" fill="rgb(210,210,210)"/><rect x="120" y="102" width="6" height="6" fill="rgb(216,216,216)"/><rect x="126" y="102" width="6" height="6" fill="rgb(220,220,220)"/><rect x="132" y="102" width="6" height="6" fill="rgb(220,220,220)"/><rect x="12" y="108" width="6" height="6" fill="rgb(32,32,32)"/><rect x="18" y="108" width="6" height="6" fill="rgb(50,50,50)"/><rect x="24" y="108" width="6" height="6" fill="rgb(64,64,64)"/><rect x="30" y="108" width="6" height="6" fill="rgb(78,78,78)"/><rect x="36" y="108" width="6" height="6" fill="rgb(90,90,90)"/><rect x="42" y="108" width="6" height="6" fill="rgb(101,101,101)"/><rect x="48" y="108" width="6" height="6" fill="rgb(112,112,112)"/><rect x="54" y="108" width="6" height="6" fill="rgb(123,123,123)"/><rect x="60" y="108" width="6" height="6" fill="rgb(133,133,133)"/><rect x="66" y="108" width="6" height="6" fill="rgb(142,142,142)"/><rect x="72" y="108" width="6" height="6" fill="rgb(151,151,151)"/><rect x="78" y="108" width="6" height="6" fill="rgb(160,160,160)"/><rect x="84" y="108" width="6" height="6" fill="rgb(169,169,169)"/><rect x="90" y="108" width="6" height="6" fill="rgb(177,177,177)"/><rect x="96" y="108" width="6" height="6" fill="rgb(185,185,185)"/><rect x="102" y="108" width="6" height="6" fill="rgb(192,192,192)"/><rect x="108" y="108" width="6" height="6" fill="rgb(199,199,199)"/><rect x="114" y="108" width="6" height="6" fill="rgb(205,205,205)"/><rect x="120" y="108" width="6" height="6" fill="rgb(210,210,210)"/><rect x="126" y="108" width="6" height="6" fill="rgb(213,213,213)"/><rect x="18" y="114" width="6" height="6" fill="rgb(41,41,41)"/><rect x="24" y="114" width="6" height="6" fill="rgb(57,57,57)"/><rect x="30" y="114" width="6" height="6" fill="rgb(71,71,71)"/><rect x="36" y="114" width="6" height="6" fill="rgb(84,84,84)"/><rect x="42" y="114" width="6" height="6" fill="rgb(95,95,95)"/><rect x="48" y="114" width="6" height="6" fill="rgb(107,107,107)"/><rect x="54" y="114" width="6" height="6" fill="rgb(117,117,117)"/><rect x="60" y="114" width="6" height="6" fill="rgb(127,127,127)"/><rect x="66" y="114" width="6" height="6" fill="rgb(137,137,137)"/><rect x="72" y="114" width="6" height="6" fill="rgb(146,146,146)"/><rect x="78" y="114" width="6" height="6" fill="rgb(155,155,155)"/><rect x="84" y="114" width="6" height="6" fill="rgb(164,164,164)"/><rect x="90" y="114" width="6" height="6" fill="rgb(172,172,172)"/><rect x="96" y="114" width="6" height="6" fill="rgb(179,179,179)"/><rect x="102" y="114" width="6" height="6" fill="rgb(186,186,186)"/><rect x="108" y="114" width="6" height="6" fill="rgb(193,193,193)"/><rect x="114" y="114" width="6" height="6" fill="rgb(198,198,198)"/><rect x="120" y="114" width="6" height="6" fill="rgb(202,202,202)"/><rect x="24" y="120" width="6" height="6" fill="rgb(48,48,48)"/><rect x="30" y="120" width="6" height="6" fill="rgb(63,63,63)"/><rect x="36" y="120" width="6" height="6" fill="rgb(77,77,77)"/><rect x="42" y="120" width="6" height="6" fill="rgb(89,89,89)"/><rect x="48" y="120" width="6" height="6" fill="rgb(100,100,100)"/><rect x="54" y="120" width="6" height="6" fill="rgb(111,111,111)"/><rect x="60" y="120" width="6" height="6" fill="rgb(121,121,121)"/><rect x="66" y="120" width="6" height="6" fill="rgb(131,131,131)"/><rect x="72" y="120" width="6" height="6" fill="rgb(140,140,140)"/><rect x="78" y="120" width="6" height="6" fill="rgb(149,149,149)"/><rect x="84" y="120" width="6" height="6" fill="rgb(158,158,158)"/><rect x="90" y="120" width="6" height="6" fill="rgb(166,166,166)"/><rect x="96" y="120" width="6" height="6" fill="rgb(173,173,173)"/><rect x="102" y="120" width="6" height="6" fill="rgb(180,180,180)"/><rect x="108" y="120" width="6" height="6" fill="rgb(186,186,186)"/><rect x="114" y="120" width="6" height="6" fill="rgb(190,190,190)"/><rect x="30" y="126" width="6" height="6" fill="rgb(53,53,53)"/><rect x="36" y="126" width="6" height="6" fill="rgb(68,68,68)"/><rect x="42" y="126" width="6" height="6" fill="rgb(81,81,81)"/><rect x="48" y="126" width="6" height="6" fill="rgb(93,93,93)"/><rect x="54" y="126" width="6" height="6" fill="rgb(104,104,104)"/><rect x="60" y="126" width="6" height="6" fill="rgb(114,114,114)"/><rect x="66" y="126" width="6" height="6" fill="rgb(124,124,124)"/><rect x="72" y="126" width="6" height="6" fill="rgb(134,134,134)"/><rect x="78" y="126" width="6" height="6" fill="rgb(143,143,143)"/><rect x="84" y="126" width="6" height="6" fill="rgb(151,151,151)"/><rect x="90" y="126" width="6" height="6" fill="rgb(159,159,159)"/><rect x="96" y="126" width="6" height="6" fill="rgb(166,166,166)"/><rect x="102" y="126" width="6" height="6" fill="rgb(172,172,172)"/><rect x="108" y="126" width="6" height="6" fill="rgb(177,177,177)"/><rect x="36" y="132" width="6" height="6" fill="rgb(55,55,55)"/><rect x="42" y="132" width="6" height="6" fill="rgb(71,71,71)"/><rect x="48" y="132" width="6" height="6" fill="rgb(84,84,84)"/><rect x="54" y="132" width="6" height="6" fill="rgb(96,96,96)"/><rect x="60" y="132" width="6" height="6" fill="rgb(106,106,106)"/><rect x="66" y="132" width="6" height="6" fill="rgb(116,116,116)"/><rect x="72" y="132" width="6" height="6" fill="rgb(126,126,126)"/><rect x="78" y="132" width="6" height="6" fill="rgb(135,135,135)"/><rect x="84" y="132" width="6" height="6" fill="rgb(143,143,143)"/><rect x="90" y="132" width="6" height="6" fill="rgb(150,150,150)"/><rect x="96" y="132" width="6" height="6" fill="rgb(156,156,156)"/><rect x="102" y="132" width="6" height="6" fill="rgb(160,160,160)"/><rect x="54" y="138" width="6" height="6" fill="rgb(83,83,83)"/><rect x="60" y="138" width="6" height="6" fill="rgb(95,95,95)"/><rect x="66" y="138" width="6" height="6" fill="rgb(106,106,106)"/><rect x="72" y="138" width="6" height="6" fill="rgb(115,115,115)"/><rect x="78" y="138" width="6" height="6" fill="rgb(124,124,124)"/><rect x="84" y="138" width="6" height="6" fill="rgb(131,131,131)"/></g><circle cx="72" cy="72" r="72" fill="none" stroke="#94a3b8" stroke-width="1.5"/></g>
<text x="132.0" y="226.0" text-anchor="middle" style="font-size:12px;font-weight:600">Lambert：左半分は真っ黒</text>
<text x="492.0" y="226.0" text-anchor="middle" style="font-size:12px;font-weight:600">Half-Lambert：左でも段階が残る</text>
<text x="360.0" y="250.0" text-anchor="middle" style="font-size:11px;font-weight:400">光は右手前から（L ≈ (0.90, 0.30, −0.30)）。明るさは sRGB 表示用に 1/2.2 乗して描いた。</text>
</svg>

球を横から照らした図です。Lambert では内積が負になる左半分が、全部 0 に切られて真っ黒になります。0 に切るので黒の中に濃淡がなく、球の丸みが失われます。環境光の一定値を足しても黒が灰色に変わるだけで、やはり平らです。

Half-Lambert は同じ光で、左半分にも段階が残ります。光源から遠い所ほど暗くはなりますが、真っ黒にはならず球の形が最後まで追えます。

## 式 {#formula}

Valve の式は次のとおりです。

$$
f_{\mathrm{half}}(\mathbf{N},\mathbf{L}) = \left(\frac{1}{2}\,(\mathbf{N}\cdot\mathbf{L}) + \frac{1}{2}\right)^{2}
$$

記号は次のとおりです。

- $\mathbf{N}$: 面の法線です。長さ 1 のベクトルです。
- $\mathbf{L}$: 面からライトへ向かう向きです。長さ 1 のベクトルです。
- $\mathbf{N}\cdot\mathbf{L}$: 内積で、$\cos\theta$ に等しい値です。真正面で 1、真横で 0、真裏で $-1$ になります。Lambert の式ではこれを 0 以上に切って使っていました。
- $\tfrac12$ を掛ける: 範囲 $[-1,1]$ を $[-0.5,0.5]$ に縮めます。
- $\tfrac12$ を足す: 範囲を $[0,1]$ に持ち上げます。真裏が 0、真横が 0.5、真正面が 1 に対応します。
- 2 乗: 範囲 $[0,1]$ を保ったまま中間の値を下げます。0.5 は 0.25 になります。

読み方は「内積を 0〜1 に写して、2 乗した値を明るさの係数にする」です。

<svg class="fig flow" viewBox="0 0 760 250" role="img" aria-label="Half-Lambert の 3 段階：0.5 倍、0.5 を足す、2 乗">
<defs><marker id="hlF" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14.0" y="22.0" text-anchor="start" style="font-size:14px;font-weight:700">内積 c の値が、3 段階でどう変わるか</text>
<text x="90.0" y="52.0" text-anchor="middle" style="font-size:13px;font-weight:700">c = N·L</text>
<rect x="20" y="70" width="140" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="90.0" y="89" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">−1</text>
<rect x="20" y="120" width="140" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="90.0" y="139" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">0</text>
<rect x="20" y="170" width="140" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="90.0" y="189" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">1</text>
<line x1="160.0" y1="89.0" x2="200.0" y2="89.0" stroke="currentColor" stroke-width="2" marker-end="url(#hlF)"/>
<line x1="160.0" y1="139.0" x2="200.0" y2="139.0" stroke="currentColor" stroke-width="2" marker-end="url(#hlF)"/>
<line x1="160.0" y1="189.0" x2="200.0" y2="189.0" stroke="currentColor" stroke-width="2" marker-end="url(#hlF)"/>
<text x="270.0" y="52.0" text-anchor="middle" style="font-size:13px;font-weight:700">× 0.5</text>
<rect x="200" y="70" width="140" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="270.0" y="89" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">−0.5</text>
<rect x="200" y="120" width="140" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="270.0" y="139" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">0</text>
<rect x="200" y="170" width="140" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="270.0" y="189" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">0.5</text>
<line x1="340.0" y1="89.0" x2="380.0" y2="89.0" stroke="currentColor" stroke-width="2" marker-end="url(#hlF)"/>
<line x1="340.0" y1="139.0" x2="380.0" y2="139.0" stroke="currentColor" stroke-width="2" marker-end="url(#hlF)"/>
<line x1="340.0" y1="189.0" x2="380.0" y2="189.0" stroke="currentColor" stroke-width="2" marker-end="url(#hlF)"/>
<text x="450.0" y="52.0" text-anchor="middle" style="font-size:13px;font-weight:700">+ 0.5</text>
<rect x="380" y="70" width="140" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="450.0" y="89" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">0</text>
<rect x="380" y="120" width="140" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="450.0" y="139" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">0.5</text>
<rect x="380" y="170" width="140" height="38" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="450.0" y="189" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">1</text>
<line x1="520.0" y1="89.0" x2="560.0" y2="89.0" stroke="currentColor" stroke-width="2" marker-end="url(#hlF)"/>
<line x1="520.0" y1="139.0" x2="560.0" y2="139.0" stroke="currentColor" stroke-width="2" marker-end="url(#hlF)"/>
<line x1="520.0" y1="189.0" x2="560.0" y2="189.0" stroke="currentColor" stroke-width="2" marker-end="url(#hlF)"/>
<text x="630.0" y="52.0" text-anchor="middle" style="font-size:13px;font-weight:700">2 乗</text>
<rect x="560" y="70" width="140" height="38" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="630.0" y="89" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">0</text>
<rect x="560" y="120" width="140" height="38" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="630.0" y="139" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">0.25</text>
<rect x="560" y="170" width="140" height="38" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="630.0" y="189" text-anchor="middle" dominant-baseline="central" style="font-size:14px;font-weight:600">1</text>
<text x="380.0" y="236.0" text-anchor="middle" style="font-size:12px;font-weight:600">真裏（c = −1）は 0、真横（c = 0）は 0.25、真正面（c = 1）は 1。真横が、まだ暗くない。</text>
</svg>

### なぜこの形なのか

Valve の資料はこの項の目的を局所ライトの拡散を柔らかくして、光源の裏側にある物体の背面が、形を失って平らに見えるのを防ぐことと説明しています。範囲を $[0,1]$ に写す操作は、内積が負でも値を 0 に切らずに残すための工夫です。写しただけの値（2 乗しない $\tfrac12\mathbf{N}\cdot\mathbf{L}+\tfrac12$）は、真横でも 0.5 と明るすぎ 60° でも 0.75 で、全体が平らに明るくなります。2 乗すると中間の値が下がり（0.5 は 0.25、0.75 は約 0.56）、正面付近は Lambert に近く、真横から裏へ向かって暗くなります。

資料はこれを「完全に物理的でない（non-physical）が、実装の手間に対して見た目の効果が大きい」手法だと述べています。2 乗の形は資料が心地よい減衰（pleasing falloff）と書いている点までで、式の細かい導出は資料にありません。

### 切れ目のない暗がり

Lambert の係数は内積が 0 の所（真横）で折れ曲がります。内積が正の側では傾きが 1、負の側では 0 で折れ目がはっきり見えることがあります。Half-Lambert は内積 $c$ で微分すると $(c+1)/2$ で、$c=0$ では 0.5 です。折れ目がなく真横を越えてもなめらかに暗くなります。

### 数値で追う

$\rho=0.8$、ライトの強さ 3.0 の面で、Lambert の最大値を $0.8/\pi\times3\approx0.764$ とします（[Lambert](lambert.md) の例と同じ値です）。係数だけ角度ごとに並べます。

- $\theta=0^\circ$: Lambert 1、Half-Lambert 1。明るさは 0.764 で同じです。
- $\theta=30^\circ$（$\cos=0.866$）: Lambert 0.866、Half-Lambert $(0.933)^2=0.871$。差は 0.5% です。
- $\theta=60^\circ$（$\cos=0.5$）: Lambert 0.5、Half-Lambert $(0.75)^2=0.5625$。1.125 倍です。
- $\theta=80^\circ$（$\cos=0.174$）: Lambert 0.174、Half-Lambert $(0.587)^2=0.344$。約 2 倍です。
- $\theta=90^\circ$: Lambert 0、Half-Lambert 0.25。明るさは $0.764\times0.25\approx0.191$ です。
- $\theta=120^\circ$（$\cos=-0.5$）: Lambert 0、Half-Lambert $(0.25)^2=0.0625$。明るさは約 0.048 です。
- $\theta=180^\circ$: どちらも 0 です。

正面付近では 2 つの式はほとんど同じです。違いが出るのは$60^\circ$ を超えてからで、真横（$90^\circ$）の 0.25 と裏側の細い裾が、Half-Lambert だけの明るさです。係数が 0.5 になる角度は Lambert が $60^\circ$、Half-Lambert が約 $65.5^\circ$（$2\sqrt{0.5}-1\approx0.414$ の逆余弦）なので、明るい領域も少し広がります。

<svg class="fig flow" viewBox="0 0 720 330" role="img" aria-label="Lambert と Half-Lambert：角度ごとの明るさの係数">
<text x="14.0" y="22.0" text-anchor="start" style="font-size:14px;font-weight:700">Lambert と Half-Lambert：角度ごとの明るさの係数</text>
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
<polyline points="70.0,60.0 76.8,60.1 83.6,60.3 90.3,60.6 97.1,61.1 103.9,61.7 110.7,62.4 117.4,63.3 124.2,64.3 131.0,65.4 137.8,66.6 144.6,68.0 151.3,69.5 158.1,71.1 164.9,72.9 171.7,74.7 178.4,76.7 185.2,78.8 192.0,81.0 198.8,83.3 205.6,85.7 212.3,88.3 219.1,90.9 225.9,93.6 232.7,96.4 239.4,99.3 246.2,102.3 253.0,105.3 259.8,108.5 266.6,111.7 273.3,115.0 280.1,118.4 286.9,121.8 293.7,125.3 300.4,128.8 307.2,132.4 314.0,136.0 320.8,139.7 327.6,143.4 334.3,147.1 341.1,150.9 347.9,154.7 354.7,158.5 361.4,162.3 368.2,166.2 375.0,170.0 381.8,170.0 388.6,170.0 395.3,170.0 402.1,170.0 408.9,170.0 415.7,170.0 422.4,170.0 429.2,170.0 436.0,170.0 442.8,170.0 449.6,170.0 456.3,170.0 463.1,170.0 469.9,170.0 476.7,170.0 483.4,170.0 490.2,170.0 497.0,170.0 503.8,170.0 510.6,170.0 517.3,170.0 524.1,170.0 530.9,170.0 537.7,170.0 544.4,170.0 551.2,170.0 558.0,170.0 564.8,170.0 571.6,170.0 578.3,170.0 585.1,170.0 591.9,170.0 598.7,170.0 605.4,170.0 612.2,170.0 619.0,170.0 625.8,170.0 632.6,170.0 639.3,170.0 646.1,170.0 652.9,170.0 659.7,170.0 666.4,170.0 673.2,170.0 680.0,170.0" fill="none" stroke="#94a3b8" stroke-width="3" stroke-dasharray="6 5"/>
<polyline points="70.0,60.0 76.8,60.1 83.6,60.3 90.3,60.6 97.1,61.1 103.9,61.7 110.7,62.4 117.4,63.2 124.2,64.2 131.0,65.3 137.8,66.5 144.6,67.9 151.3,69.3 158.1,70.9 164.9,72.5 171.7,74.2 178.4,76.1 185.2,78.0 192.0,80.0 198.8,82.1 205.6,84.2 212.3,86.4 219.1,88.7 225.9,91.0 232.7,93.4 239.4,95.8 246.2,98.2 253.0,100.7 259.8,103.1 266.6,105.6 273.3,108.1 280.1,110.6 286.9,113.1 293.7,115.6 300.4,118.0 307.2,120.5 314.0,122.9 320.8,125.3 327.6,127.6 334.3,129.9 341.1,132.1 347.9,134.3 354.7,136.5 361.4,138.5 368.2,140.5 375.0,142.5 381.8,144.4 388.6,146.2 395.3,147.9 402.1,149.6 408.9,151.2 415.7,152.7 422.4,154.2 429.2,155.6 436.0,156.9 442.8,158.1 449.6,159.2 456.3,160.3 463.1,161.3 469.9,162.3 476.7,163.1 483.4,163.9 490.2,164.7 497.0,165.3 503.8,165.9 510.6,166.5 517.3,167.0 524.1,167.4 530.9,167.8 537.7,168.2 544.4,168.5 551.2,168.8 558.0,169.0 564.8,169.2 571.6,169.4 578.3,169.5 585.1,169.6 591.9,169.7 598.7,169.8 605.4,169.9 612.2,169.9 619.0,169.9 625.8,170.0 632.6,170.0 639.3,170.0 646.1,170.0 652.9,170.0 659.7,170.0 666.4,170.0 673.2,170.0 680.0,170.0" fill="none" stroke="#4c8bf5" stroke-width="4"/>
<circle cx="375.0" cy="142.5" r="5" fill="#e5aa28"/>
<text x="385.0" y="134.5" text-anchor="start" style="font-size:12px;font-weight:700">90° でも 0.25（Lambert は 0）</text>
<circle cx="680.0" cy="170.0" r="5" fill="#e5aa28"/>
<text x="672.0" y="160.0" text-anchor="end" style="font-size:12px;font-weight:700">180° で 0</text>
<text x="103.9" y="52.0" text-anchor="start" style="font-size:12px;font-weight:700">0° で 1（どちらも同じ）</text>
<text x="408.9" y="76.5" text-anchor="start" style="font-size:11px;font-weight:400">点線：Lambert　青：Half-Lambert</text>
<text x="408.9" y="98.5" text-anchor="start" style="font-size:11px;font-weight:400">Half-Lambert は、0° から 180° まで値が下がり続ける</text>
</svg>

### 全体の明るさは上がる

球面全体で法線が一様に分布するとします。内積 $c$ は$[-1,1]$ で一様な値になります（球面では、高さ方向に面積が一様だからです）。この前提で平均を取ると Lambert（負を 0 に切る）は $\tfrac14$、Half-Lambert は $\tfrac13$ です。

$$
\overline{f_{\mathrm{half}}}=\frac{1}{2}\int_{-1}^{1}\left(\frac{c+1}{2}\right)^{2}dc=\frac{1}{2}\cdot\frac{2}{3}=\frac13
$$

Half-Lambert のほうが、平均で $\tfrac43$ 倍（約 1.33 倍）明るくなります。これは資料にない私の計算で全方向の平均の話です（Python で数値積分して、0.25 と 0.3333 になることを確かめました）。ライトの強さを調整するときは Half-Lambert に切り替えると、全体が明るく見える理由がここにあります。同じ平均にそろえたいなら$\tfrac34$ を掛けます。ただし、半球の積分でエネルギーを保つ式ではありません。

## Valve の使い方 {#valve}

Valve の資料（*Shading in Valve's Source Engine*、SIGGRAPH 2006）で、Half-Lambert は局所ライトの拡散に使われます。環境光は別の方法（ambient cube）で足します。ambient cube は$+X,-X,+Y,-Y,+Z,-Z$ の 6 方向に色を持ち、法線の成分の 2 乗で重みづけして混ぜる軽い環境光の表現です。資料の図 8 と図 9 では「Lambert 2 つ + 一定の環境光」と、「Half-Lambert 2 つ + ambient cube」を並べて、後者のほうが影の側の形が残ることを示しています。

資料によれば元の Half-Life では、キャラクターの陰影のほとんどが、この Half-Lambert だけでした。ライトの裏側を一定の環境光だけで照らさずに済みキャラクターが平らに見えない、という効果を狙ったと書かれています。ここでの「2 つの光」は資料が、画面に効く局所ライトを 2 つまでに絞っていた、という事情です（資料の対象は当時のピクセル シェーダー 2.0 の GPU です）。

## HLSL で書く {#hlsl}

Lambert のページと同じ約束（左手系・Y-up、行ベクトル、ワールド空間）で Lambert と Half-Lambert を切り替えられるシェーダーを書きます。2 つの方向光と ambient cube の環境光を足します。

### 定数バッファ

```hlsl
// half_lambert.hlsl : Shader Model 5 / Direct3D 11
// 左手系・Y-up・行ベクトル。計算はワールド空間。

cbuffer PerObject : register(b0) {
  row_major float4x4 world;
  row_major float4x4 world_inv_t;  // world の逆行列の転置
  row_major float4x4 view_proj;
};

cbuffer Lights : register(b1) {
  float3 to_light0;     // 面から光へ向かう向き（ワールド・長さ 1）
  float  pad0;
  float3 color0;        // 1 つ目の光の色（リニア RGB。強さを含む）
  float  pad1;
  float3 to_light1;     // 2 つ目の光
  float  pad2;
  float3 color1;
  int    shading_mode;  // 0 = Lambert, 1 = Half-Lambert
  float4 cube[6];       // 環境光の 6 色。+X, -X, +Y, -Y, +Z, -Z の順（リニア RGB）
};
```

`to_light0`、`to_light1` は面からライトへ向かう向きです。`color0` と `color1` はリニア RGB で、強さを含みます。このページでは拡散の `1/π` を色の値に含める流儀にしています（Valve の式も、$\pi$ で割りません）。物理ベースの式と合わせるときは[Lambert](lambert.md) の節を見て、割る場所を 1 か所に決めてください。

`shading_mode` は 0 が Lambert、1 が Half-Lambert です。`float3` の次に `int` を置いて 16 バイトの区切りにそろえています。`cube[6]` は `float4` の配列です。HLSL の定数バッファでは配列の要素が 1 つずつ 16 バイトの区切りに置かれるので、`float3` で宣言しても実際には 16 バイトずつ使います。C++ 側と食い違わないよう最初から `float4` で宣言します。

### 2 つの係数

```hlsl

// 明るさの係数だけを返す。albedo や光の色は、あとで掛ける。
float LambertTerm(float3 n, float3 l) {
  return saturate(dot(n, l));          // [-1, 1] → 負を 0 に切る
}

// Valve の式：内積を 0.5 倍して 0.5 を足し、2 乗する。
float HalfLambertTerm(float3 n, float3 l) {
  float h = dot(n, l) * 0.5f + 0.5f;   // [-1, 1] → [0, 1]。クランプは要らない
  return h * h;                        // 2 乗で、明るい側を少し締める
}

float DiffuseTerm(float3 n, float3 l) {
  return (shading_mode == 1) ? HalfLambertTerm(n, l) : LambertTerm(n, l);
}
```

`LambertTerm` は負を 0 に切ります。`HalfLambertTerm` は内積を $[0,1]$ に写してから 2 乗するだけで、`saturate` は要りません。法線が長さ 1 なら `h` は 0 以上 1 以下で、2 乗しても範囲を出ないからです。法線が正規化されていないと `h` が範囲を外れて、2 乗で一気に暗くなったり明るくなったりします。呼び出し側は必ず正規化した `n` と `l` を渡します。

### 環境光（ambient cube）

```hlsl

// 環境光：法線の向きで、6 色を混ぜる。
float3 AmbientCube(float3 n) {
  float3 w = n * n;                    // 各軸の重み。長さ 1 なら 3 つの合計は 1
  float3 neg = 1.0f - step(0.0f, n);   // 成分が負なら 1。−X、−Y、−Z の側を選ぶ
  return w.x * cube[0 + (int)neg.x].rgb
       + w.y * cube[2 + (int)neg.y].rgb
       + w.z * cube[4 + (int)neg.z].rgb;
}
```

法線 `n` の各成分を 2 乗して、重みにします。長さ 1 の法線なら$n_x^2+n_y^2+n_z^2=1$ なので、3 つの重みの合計は 1 で、色の合計が明るくなりすぎません。成分が負のとき（$-X$ の側）は `cube` の別の色を選びます。`step(0, n)` は成分が 0 以上なら 1 なので `1 - step(0, n)` が、負のとき 1 になる印です。Valve の資料の ambient cube のコード（Listing 1）と同じ構造ですが、このページのコードは私が書き直したものです。

### 頂点シェーダーと画素シェーダー

```hlsl

struct VsIn {
  float3 position : POSITION;
  float3 normal   : NORMAL;
  float2 uv       : TEXCOORD0;
};

struct VsOut {
  float4 position  : SV_POSITION;
  float3 world_nrm : TEXCOORD1;
  float2 uv        : TEXCOORD0;
};

VsOut VSMain(VsIn v) {
  VsOut o;
  o.position = mul(mul(float4(v.position, 1.0f), world), view_proj);
  o.world_nrm = mul(v.normal, (float3x3)world_inv_t);
  o.uv = v.uv;
  return o;
}

Texture2D    albedo_tex : register(t0);  // _SRGB 形式
SamplerState linear_smp : register(s0);

float4 PSMain(VsOut i) : SV_Target {
  float3 n = normalize(i.world_nrm);
  float3 albedo = albedo_tex.Sample(linear_smp, i.uv).rgb;

  // 2 つの光の拡散を足す。係数は、選んだ式で変わる。
  float3 light = color0 * DiffuseTerm(n, normalize(to_light0))
               + color1 * DiffuseTerm(n, normalize(to_light1));

  // 環境光は、Lambert とは別に足す。cube の値は、そのまま「入ってくる光」。
  float3 ambient = AmbientCube(n);

  return float4(albedo * (light + ambient), 1.0f);
}

// 係数だけを灰色で見る。2 つの式を並べて比べるときに使う。
float4 PSDebugTerm(VsOut i) : SV_Target {
  float t = DiffuseTerm(normalize(i.world_nrm), normalize(to_light0));
  return float4(t.xxx, 1.0f);
}
```

頂点シェーダーは Lambert のページと同じで、法線を逆転置行列で運びます。画素シェーダーは 2 つの光の係数にそれぞれの光の色を掛けて足し、環境光を足してから albedo を掛けます。`DiffuseTerm` が `shading_mode` で式を切り替えます。毎画素で分岐しますが `shading_mode` は定数なので、全画素が同じ側に進みます。

`PSDebugTerm` は係数だけを灰色で見る出力です。Lambert と Half-Lambert を切り替えて、同じ場面を並べると真っ黒な領域が段階のある灰色に変わる様子が、直接見えます。

??? example "完成形：half_lambert.hlsl の全体"
    ```hlsl
    // half_lambert.hlsl : Shader Model 5 / Direct3D 11
    // 左手系・Y-up・行ベクトル。計算はワールド空間。

    cbuffer PerObject : register(b0) {
      row_major float4x4 world;
      row_major float4x4 world_inv_t;  // world の逆行列の転置
      row_major float4x4 view_proj;
    };

    cbuffer Lights : register(b1) {
      float3 to_light0;     // 面から光へ向かう向き（ワールド・長さ 1）
      float  pad0;
      float3 color0;        // 1 つ目の光の色（リニア RGB。強さを含む）
      float  pad1;
      float3 to_light1;     // 2 つ目の光
      float  pad2;
      float3 color1;
      int    shading_mode;  // 0 = Lambert, 1 = Half-Lambert
      float4 cube[6];       // 環境光の 6 色。+X, -X, +Y, -Y, +Z, -Z の順（リニア RGB）
    };

    // 明るさの係数だけを返す。albedo や光の色は、あとで掛ける。
    float LambertTerm(float3 n, float3 l) {
      return saturate(dot(n, l));          // [-1, 1] → 負を 0 に切る
    }

    // Valve の式：内積を 0.5 倍して 0.5 を足し、2 乗する。
    float HalfLambertTerm(float3 n, float3 l) {
      float h = dot(n, l) * 0.5f + 0.5f;   // [-1, 1] → [0, 1]。クランプは要らない
      return h * h;                        // 2 乗で、明るい側を少し締める
    }

    float DiffuseTerm(float3 n, float3 l) {
      return (shading_mode == 1) ? HalfLambertTerm(n, l) : LambertTerm(n, l);
    }

    // 環境光：法線の向きで、6 色を混ぜる。
    float3 AmbientCube(float3 n) {
      float3 w = n * n;                    // 各軸の重み。長さ 1 なら 3 つの合計は 1
      float3 neg = 1.0f - step(0.0f, n);   // 成分が負なら 1。−X、−Y、−Z の側を選ぶ
      return w.x * cube[0 + (int)neg.x].rgb
           + w.y * cube[2 + (int)neg.y].rgb
           + w.z * cube[4 + (int)neg.z].rgb;
    }

    struct VsIn {
      float3 position : POSITION;
      float3 normal   : NORMAL;
      float2 uv       : TEXCOORD0;
    };

    struct VsOut {
      float4 position  : SV_POSITION;
      float3 world_nrm : TEXCOORD1;
      float2 uv        : TEXCOORD0;
    };

    VsOut VSMain(VsIn v) {
      VsOut o;
      o.position = mul(mul(float4(v.position, 1.0f), world), view_proj);
      o.world_nrm = mul(v.normal, (float3x3)world_inv_t);
      o.uv = v.uv;
      return o;
    }

    Texture2D    albedo_tex : register(t0);  // _SRGB 形式
    SamplerState linear_smp : register(s0);

    float4 PSMain(VsOut i) : SV_Target {
      float3 n = normalize(i.world_nrm);
      float3 albedo = albedo_tex.Sample(linear_smp, i.uv).rgb;

      // 2 つの光の拡散を足す。係数は、選んだ式で変わる。
      float3 light = color0 * DiffuseTerm(n, normalize(to_light0))
                   + color1 * DiffuseTerm(n, normalize(to_light1));

      // 環境光は、Lambert とは別に足す。cube の値は、そのまま「入ってくる光」。
      float3 ambient = AmbientCube(n);

      return float4(albedo * (light + ambient), 1.0f);
    }

    // 係数だけを灰色で見る。2 つの式を並べて比べるときに使う。
    float4 PSDebugTerm(VsOut i) : SV_Target {
      float t = DiffuseTerm(normalize(i.world_nrm), normalize(to_light0));
      return float4(t.xxx, 1.0f);
    }
    ```


### C++ 側の準備

```cpp
#include <cstdint>
#include <cstring>

#include <d3d11.h>
#include <DirectXMath.h>

using namespace DirectX;

// HLSL の Lights と同じ並び。合計 160 バイト（16 の倍数）。
struct Lights {
  XMFLOAT3 to_light0;
  float pad0;
  XMFLOAT3 color0;
  float pad1;
  XMFLOAT3 to_light1;
  float pad2;
  XMFLOAT3 color1;
  std::int32_t shading_mode;  // 0 = Lambert, 1 = Half-Lambert
  XMFLOAT4 cube[6];           // +X, -X, +Y, -Y, +Z, -Z の順。w は使わない
};
static_assert(sizeof(Lights) == 160, "HLSL の cbuffer とサイズを合わせる");

// 光の向きは「光が進む向き」で書いて、面から光へ向かう向きに直して詰める。
static XMFLOAT3 ToLight(float x, float y, float z) {
  XMFLOAT3 out;
  XMStoreFloat3(&out, XMVectorNegate(XMVector3Normalize(XMVectorSet(x, y, z, 0))));
  return out;
}

Lights MakeLights(bool half_lambert) {
  Lights l = {};
  l.to_light0 = ToLight(-0.5f, -0.7f, 0.5f);  // 主光源：右上の手前から
  l.color0 = {2.0f, 1.9f, 1.7f};              // リニア値（一例）
  l.to_light1 = ToLight(0.8f, -0.2f, -0.4f);  // 補助光：左の横から。弱い
  l.color1 = {0.3f, 0.4f, 0.6f};              // 青みの弱い光（一例）
  l.shading_mode = half_lambert ? 1 : 0;

  // 空は青く明るく、地面は茶色く暗い。横は中間。
  const XMFLOAT4 sky = {0.25f, 0.30f, 0.40f, 0}, side = {0.15f, 0.15f, 0.17f, 0},
                 ground = {0.08f, 0.06f, 0.05f, 0};
  l.cube[0] = l.cube[1] = l.cube[4] = l.cube[5] = side;  // ±X, ±Z
  l.cube[2] = sky;                                       // +Y
  l.cube[3] = ground;                                    // -Y
  return l;
}

// 毎フレーム書くなら、Lambert のページの UpdateConstants(ctx, buffer, lights) をそのまま使う。
void BindLights(ID3D11DeviceContext* ctx, ID3D11Buffer* lights_cb) {
  ID3D11Buffer* buffers[] = {lights_cb};
  ctx->PSSetConstantBuffers(1, 1, buffers);  // HLSL の register(b1)
}
```

構造体は HLSL の `Lights` と同じ並びで、`static_assert` で 160 バイトを確かめます。`ToLight` は光が進む向きで書いた値を面から光へ向かう向きに直して、長さ 1 にします。`cube` は上（空）が青く明るく下（地面）が茶色く暗く、横が中間という屋外を想定した値です（どれもリニア値の一例です）。定数バッファの作成と更新は[Lambert](lambert.md) の `CreateConstantBuffer` と `UpdateConstants` をそのまま使います。

??? example "完成形：C++ 側の全体"
    ```cpp
    #include <cstdint>
    #include <cstring>

    #include <d3d11.h>
    #include <DirectXMath.h>

    using namespace DirectX;

    // HLSL の Lights と同じ並び。合計 160 バイト（16 の倍数）。
    struct Lights {
      XMFLOAT3 to_light0;
      float pad0;
      XMFLOAT3 color0;
      float pad1;
      XMFLOAT3 to_light1;
      float pad2;
      XMFLOAT3 color1;
      std::int32_t shading_mode;  // 0 = Lambert, 1 = Half-Lambert
      XMFLOAT4 cube[6];           // +X, -X, +Y, -Y, +Z, -Z の順。w は使わない
    };
    static_assert(sizeof(Lights) == 160, "HLSL の cbuffer とサイズを合わせる");

    // 光の向きは「光が進む向き」で書いて、面から光へ向かう向きに直して詰める。
    static XMFLOAT3 ToLight(float x, float y, float z) {
      XMFLOAT3 out;
      XMStoreFloat3(&out, XMVectorNegate(XMVector3Normalize(XMVectorSet(x, y, z, 0))));
      return out;
    }

    Lights MakeLights(bool half_lambert) {
      Lights l = {};
      l.to_light0 = ToLight(-0.5f, -0.7f, 0.5f);  // 主光源：右上の手前から
      l.color0 = {2.0f, 1.9f, 1.7f};              // リニア値（一例）
      l.to_light1 = ToLight(0.8f, -0.2f, -0.4f);  // 補助光：左の横から。弱い
      l.color1 = {0.3f, 0.4f, 0.6f};              // 青みの弱い光（一例）
      l.shading_mode = half_lambert ? 1 : 0;

      // 空は青く明るく、地面は茶色く暗い。横は中間。
      const XMFLOAT4 sky = {0.25f, 0.30f, 0.40f, 0}, side = {0.15f, 0.15f, 0.17f, 0},
                     ground = {0.08f, 0.06f, 0.05f, 0};
      l.cube[0] = l.cube[1] = l.cube[4] = l.cube[5] = side;  // ±X, ±Z
      l.cube[2] = sky;                                       // +Y
      l.cube[3] = ground;                                    // -Y
      return l;
    }

    // 毎フレーム書くなら、Lambert のページの UpdateConstants(ctx, buffer, lights) をそのまま使う。
    void BindLights(ID3D11DeviceContext* ctx, ID3D11Buffer* lights_cb) {
      ID3D11Buffer* buffers[] = {lights_cb};
      ctx->PSSetConstantBuffers(1, 1, buffers);  // HLSL の register(b1)
    }
    ```


HLSL は `fxc` でコンパイルして、エラーも警告も出ないことを確かめました。C++ は MSVC（`/W4`）でコンパイルだけして確かめました（リンクと実行はしていません）。

## 間違えたときの症状 {#mistakes}

??? failure "物理ベースの式の上にそのまま重ねている"
    [PBR](../../3d/pbr.md) の拡散項（$\rho/\pi$）の内積を Half-Lambert に替えると、光に当たっていない面にも光が回り全体が明るくなります。エネルギー保存も崩れます。PBR の材質には Half-Lambert を使わず植物やキャラクターの一部など、見た目で調整する物にだけ使います。

??? failure "影の側が明るくなったのに、影が消えない（または光が漏れて見える）"
    Half-Lambert は、面の向きだけで明るさを決めるので、シャドウ マップの結果とは無関係です。シャドウ マップで影になった面に Half-Lambert の明るさを掛けると、光の裏側の面（影のはず）が不自然に明るく見えることがあります。影の判定を掛ける位置と掛け方を決めて、見た目で確かめます。これは資料にない一般的な注意で、私の推測を含みます。

??? failure "2 乗を忘れて、0.5 倍して 0.5 を足すだけにする"
    角度に比例して下がる直線になり 60° でも 0.75、真横でも 0.5 と全体が明るく平らになります。立体感が弱くなるので Valve の式のとおり 2 乗まで含めます。

??? failure "法線を正規化していない"
    内積が $[-1,1]$ を外れ$\tfrac12 c+\tfrac12$ が 0〜1 を外れます。2 乗するので外れた分が増幅されます。[Lambert](lambert.md) と同じく、画素シェーダーで `normalize` します。

??? failure "Lambert の `saturate` を残したまま Half-Lambert にしている"
    内積を先に 0 に切ってから 0.5 倍して 0.5 を足すと最小値が 0.25 になり、裏側が全部 0.25 の平らな明るさになります。切らずに生の内積に式を当てます。

??? failure "環境光を向きに関係なく足している"
    Half-Lambert で裏側に濃淡が出ても、そこへ一定の環境光を足すと濃淡が埋もれます。環境光を向きで変えるか（ambient cube など）、環境光の値を小さくします。

??? failure "光の向きが逆になっている"
    [Lambert](lambert.md) と同じで、陰影が反転します。`PSDebugTerm` で光源の側が明るいかを確かめます。

## Lambert と比べて、どう選ぶか {#compare}

Lambert は物理に近い基本の式で、物理ベースの描画の拡散項になります。Half-Lambert は見た目を整える式です。

物理ベースの描画では Lambert を使います。値の意味が決まっていてほかの項と合わせられるからです。一方で、キャラクターの影の側を読みやすくしたい植物の裏側が真っ黒にならないようにしたい、というような見た目の都合で物理を気にしないなら Half-Lambert が簡単で効果の大きい選択肢です。

内積を 0〜1 に写して使う考え方は、2 乗を別の関数に替えたりシフトの量を変えたりして、広げられます。たとえば、$(c+w)/(1+w)$ を 0〜1 に切る形は、$w$ で裏側への回り込みの量を決められます（これは、私が一般化した形で資料にはありません。$w=1$ で 2 乗しない Half-Lambert の前半と同じです）。

鏡面の項や粗さのある拡散は[Phong](phong.md)、[Blinn-Phong](blinn-phong.md)、[Oren-Nayar](oren-nayar.md) で扱います。頂点で計算するのか画素で計算するのかは、[Shading Interpolation](shading-interpolation.md) で扱います。

## 参考資料

- Jason Mitchell, Gary McTaggart, Chris Green. "Shading in Valve's Source Engine". *Advanced Real-Time Rendering in 3D Graphics and Games*, SIGGRAPH 2006 Course Notes, Chapter 8. Valve Corporation, 2006（<https://cdn.cloudflare.steamstatic.com/apps/valve/2006/SIGGRAPH06_Course_ShadingInValvesSourceEngine.pdf>）。8.4.4 節「Half Lambert Diffuse」（式の内容、目的、図 7〜9）と ambient cube の節（図 4、Listing 1）を参照しました。

読めた範囲と読めなかった範囲を書きます。上の資料は全 14 ページの PDF から、本文を `pypdf` で取り出して読みました。読んだのは 8.4 節の周辺（ambient cube、irradiance volume、局所ライト、Half Lambert、局所スペキュラの冒頭）と参考文献の一覧です。それ以外の節（Radiosity Normal Mapping、HDR、トーン マッピング、フォグなど）は解説していません。式は資料の文章「内積を 1/2 倍して、1/2 を足し 2 乗する」から起こしました。資料に書かれていないことは本文で「私の計算」「私の推測」と書いて区別しました（平均の明るさの比、$\tfrac34$ の補正、$w$ を使った一般化、シャドウ マップとの関係）。資料にあるのは手法の説明と見た目の比較の図です。コードはこのページのために自分で書いて、コンパイルで確かめたものです。

## 関連ページ

- [Lambert Diffuse](lambert.md)
- [Phong](phong.md)
- [Blinn-Phong](blinn-phong.md)
- [Oren-Nayar](oren-nayar.md)
- [Shading Interpolation](shading-interpolation.md)
- [法線とライティング](../../3d/lighting-normals.md)
- [PBR（物理ベースレンダリング）](../../3d/pbr.md)
