---
title: Water Interaction
tags:
  - 描画
---

# Water Interaction

<strong>物が水に入ると波紋が広がり、水が流れ物が浮きます</strong>。<strong>波の高さをシミュレーションし、水面に反映する</strong>ことでインタラクティブな水ができます。このセクションでは波動方程式・物の接触の書き込み・高さマップの反映・フローマップ・浮力を 1 つずつ別のページで説明します。

## 波動方程式
<strong>水面の高さ $h(x, y, t)$ は波動方程式に従います</strong>。

$$
\frac{\partial^2 h}{\partial t^2} = c^2\, \nabla^2 h
$$

- $h$: 水面の高さです。位置 $(x, y)$ と時刻 $t$ の関数です。
- $\dfrac{\partial^2 h}{\partial t^2}$: 高さを時間で 2 回微分したもので、上下の加速度にあたります。
- $c$: 波の速さです（m/s）。大きいほど、波紋が速く広がります。
- $\nabla^2 h$: ラプラシアンです。$\dfrac{\partial^2 h}{\partial x^2} + \dfrac{\partial^2 h}{\partial y^2}$ のことで、「周りの平均より、その点がどれだけ低いか」を表します。周りより低い（谷）なら正、高い（山）なら負です。

読み方は、「周りより低い所は上向きに、高い所は下向きに加速する」です。ばねでつながった点が揺れるのと同じで、この加速の伝わり方が、波の広がりになります。

<strong>グリッド上で差分にすると次の更新式</strong>になります。

$$
h_{\mathrm{new}} = 2h - h_{\mathrm{prev}} + c^2 \Delta t^2 \left( h_{\mathrm{left}} + h_{\mathrm{right}} + h_{\mathrm{up}} + h_{\mathrm{down}} - 4h \right)
$$

- $h$: 今のフレームの高さです。
- $h_{\mathrm{prev}}$: 1 つ前のフレームの高さです。
- $h_{\mathrm{new}}$: 次のフレームの高さです。求めたいものです。
- $\Delta t$: 1 ステップの時間（秒）です。
- $h_{\mathrm{left}}$ ほか: 上下左右の隣のテクセルの高さです。
- $h_{\mathrm{left}} + h_{\mathrm{right}} + h_{\mathrm{up}} + h_{\mathrm{down}} - 4h$: 離散のラプラシアンです。隣 4 つの平均との差の 4 倍で、周りより高い所は下がります。格子の間隔は 1 としています。

時間の 2 階微分を $(h_{\mathrm{new}} - 2h + h_{\mathrm{prev}})/\Delta t^2$ で置き換えて、$h_{\mathrm{new}}$ について解くと、この形になります。$2h - h_{\mathrm{prev}}$ は、前回からの変化をそのまま続ける慣性で、$c^2\Delta t^2(\cdots)$ が、周りに引っ張られて加速する分です。

値で追います。平らな水面（$h = 0$、$h_{\mathrm{prev}} = 0$）の 1 点だけを $h = 1$、$h_{\mathrm{prev}} = 1$（静止）にして、$c^2\Delta t^2 = 0.25$ とします。その点の次の値は $2 - 1 + 0.25 \times (0 + 0 + 0 + 0 - 4) = 0$ で、山が崩れます。隣の点は $0 - 0 + 0.25 \times (1 + 0 + 0 + 0 - 0) = 0.25$ で、山が広がり始めます。これを繰り返して、波紋になります。

<strong>周囲より高ければ下がり低ければ上がる</strong>ので<strong>振動して波が広がります</strong>。そのままだと永遠に揺れるので、毎回少し減衰させます。

```hlsl
Texture2D<float> height_now : register(t0);
Texture2D<float> height_prev : register(t1);
RWTexture2D<float> height_next : register(u0);
```

波の方程式を数値的に解く計算シェーダーです。今の高さ 1 つ前の高さ次の高さの、3 枚を使い毎フレーム、入れ替えて回します。

```hlsl
cbuffer WaveParams : register(b0) {
  float wave_speed_squared;
  float damping;
  uint2 size;
};
```

波の速さの 2 乗と減衰を定数で、与えます。波の速さは格子の間隔と時間刻みから決まり、大きすぎると計算が発散します。

```hlsl
[numthreads(8, 8, 1)]
void CSMain(uint3 id : SV_DispatchThreadID) {
  if (id.x >= size.x || id.y >= size.y) return;

  int2 p = int2(id.xy);
  float h = height_now[p];
  float left = height_now[clamp(p + int2(-1, 0), 0, int2(size) - 1)];
  float right = height_now[clamp(p + int2(1, 0), 0, int2(size) - 1)];
  float up = height_now[clamp(p + int2(0, -1), 0, int2(size) - 1)];
  float down = height_now[clamp(p + int2(0, 1), 0, int2(size) - 1)];
```

今の高さと上下左右の 4 点の高さを読みます。端は `clamp` で外側を端と同じ値にして、はみ出しを防ぎます。

```hlsl
  float laplacian = left + right + up + down - 4.0 * h;
  float next = 2.0 * h - height_prev[p] + wave_speed_squared * laplacian;
  height_next[p] = next * damping;
}
```

| 点 | 説明 |
| --- | --- |
| 3 枚をローテーション | 今・前・次を毎フレーム入れ替える（`prev ← now ← next`） |
| `wave_speed_squared` | `c²·Δt²/Δx²`。0.5 を超えると不安定で発散（CFL 条件） |
| `damping` | 0.98〜0.995。小さいほど早く静まる |
| 端の処理 | `clamp` で端を繰り返すと反射する。端で減衰を強くすると吸収される |

<svg class="fig illust motion" data-fig="water-ripple" viewBox="0 0 780 220" role="img" aria-label="波紋の広がり">
<text x="20" y="24" class="fig-title">波紋：1 点の高さが、周りに広がりながら小さくなる</text>
<line x1="60" y1="130" x2="720" y2="130" stroke="currentColor" stroke-opacity="0.3"/>
<circle cx="390" cy="130" r="10" fill="none" stroke="#4c8bf5" stroke-width="3">
<animate attributeName="r" values="10;240" dur="3s" repeatCount="indefinite"/>
<animate attributeName="stroke-opacity" values="1;0" dur="3s" repeatCount="indefinite"/>
</circle>
<circle cx="390" cy="130" r="10" fill="none" stroke="#4c8bf5" stroke-width="3">
<animate attributeName="r" values="10;240" dur="3s" begin="1s" repeatCount="indefinite"/>
<animate attributeName="stroke-opacity" values="1;0" dur="3s" begin="1s" repeatCount="indefinite"/>
</circle>
<circle cx="390" cy="130" r="10" fill="none" stroke="#4c8bf5" stroke-width="3">
<animate attributeName="r" values="10;240" dur="3s" begin="2s" repeatCount="indefinite"/>
<animate attributeName="stroke-opacity" values="1;0" dur="3s" begin="2s" repeatCount="indefinite"/>
</circle>
<circle cx="390" cy="130" r="4" fill="#e5484d"/>
<text x="402" y="116" style="font-size:12px">物が触れた点</text>
</svg>

## ページ一覧

| ページ | 内容 |
| --- | --- |
| [Writing Object Contacts](contact.md) | 水に入った物が波を起こす |
| [Applying a Height Map to the Surface](apply-height.md) | 波紋を水面の形にする |
| [Flow Maps](flow-map.md) | 水の流れの表現 |
| [Buoyancy and Reaction](buoyancy.md) | 物が浮く・水を押す |

## これだけ覚える

!!! abstract "まとめ"
    - [x] 高さマップで波紋をフローマップで流れを

## 参考

- Müller, "Fast Water Simulation for Games Using Height Fields", Game Developers Conference 2008（高さ場の波動方程式による水面）
- Tessendorf, "Interactive Water Surfaces", Game Programming Gems 4, 2004（高さ場の波紋の、シミュレーション）
- Vlachos, "Water Flow in Portal 2", SIGGRAPH 2010, Advances in Real-Time Rendering in 3D Graphics and Games（フロー マップと、2 位相の繰り返し）
- Kerner, "Water Interaction Model for Boats in Video Games", Gamedeveloper.com (Gamasutra), 2015

## 関連ページ

- [Water](../index.md)
- [Shore Foam](../shore-foam/index.md)
- [Water Waves](../waves/index.md)
