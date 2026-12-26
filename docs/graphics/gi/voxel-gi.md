---
title: Voxel GI
tags:
  - 描画
---

# Voxel GI

[SSGI](ssgi.md) は画面に映っているものしか見えませんでした。ボクセル GI（Voxel Cone Tracing、VXGI）はシーン全体を 3D の格子（ボクセル）に変換し、そこに「形（遮蔽）」と「光（出射光）」を保存します。画素から半球の方向に「円錐（コーン）」を飛ばし、ボクセルの上をミップ マップをたどりながら進むことで、画面外・裏側も含めた間接光をノイズなし（または少なく）で得られます。2011 年の Crassin らの手法で当時、リアルタイム GI の大きな進歩でした。

!!! tip "ポイント"
    - シーンを<strong>ボクセル化</strong>し、<strong>各ボクセルに「不透明度」と「出射光（放射輝度）」</strong>を保存する。
    - ボクセルのミップ マップを作る（粗い階層）。遠くほど粗いミップを読む。
    - コーン トレース：画素から円錐を飛ばし、円錐の広がりに合うミップを前から後ろへ累積。
    - 拡散は広い円錐を数本（5〜6 本）、鏡面は細い円錐 1 本。
    - 画面外も反映。ノイズが少ない（円錐が空間をまとめて積分）。
    - 欠点：ボクセルの解像度が粗い（光漏れ）。メモリ・更新コストが重い。

## 全体の流れ

1. シーンをボクセル化して、各ボクセルにアルベド、法線、不透明度を書きます。
2. ボクセルに直接光を当てて、出ていく光（放射輝度）を書きます。
3. 3D テクスチャのミップ マップを作ります。
4. 各画素から円錐（コーン）を飛ばし、ミップをたどって間接光を集めます。

## ① ボクセル化 {#voxelize}

三角形を、面積が最も大きく見える軸（X、Y、Z のどれか）に投影してラスタライズし、ピクセル シェーダーで 3D テクスチャに書きます。軸の選択はジオメトリ シェーダーで行います。小さな三角形が漏れないように、保守的ラスタライズを併用します。コンピュート シェーダーで三角形ごとに書き込む方法もあります。静的な部分はキャッシュしておき、動く物だけを毎フレーム書き直します。

```hlsl
struct VoxelPSInput {
  float4 position : SV_Position;
  float3 world_position : POSITION0;
  float3 world_normal : NORMAL0;
  float2 uv : TEXCOORD0;
};

cbuffer Voxel : register(b0) {
  float3 g_voxel_origin;      // 格子の最小の角（ワールド座標）
  float g_voxel_size;         // ボクセル 1 辺の長さ（m）
  float3 g_sun_color;
  float g_voxel_extent;       // 格子 1 辺の長さ（m）= 解像度 × g_voxel_size
  float3 g_sun_dir;           // 太陽の光が進む向き
};

Texture2D<float4> g_albedo : register(t0);
SamplerState g_linear_wrap : register(s0);
RWTexture3D<float4> g_voxel_albedo : register(u1);
RWTexture3D<float4> g_voxel_normal : register(u2);

void VoxelizePS(VoxelPSInput input) {
  // ワールド位置 → ボクセル格子の整数座標。
  int3 voxel = (int3)floor((input.world_position - g_voxel_origin) / g_voxel_size);
  float4 albedo = g_albedo.Sample(g_linear_wrap, input.uv);
  // 同じボクセルに複数の三角形が入る。ここでは上書きする（本来は平均などを取る）。
  g_voxel_albedo[voxel] = float4(albedo.rgb, 1.0);                  // a = 占有されている
  g_voxel_normal[voxel] = float4(input.world_normal * 0.5 + 0.5, 1.0);
}
```

ボクセルの 1 辺は 10〜50 cm が目安で、解像度は 128³〜512³ です。範囲を広げるとボクセルが粗くなります。

## ② 直接光の注入 {#inject}

各ボクセルに太陽やライトを当てて、そこから出ていく光を保存します。影の中のボクセルは、シャドウ マップを引いて暗くします。

```hlsl
RWTexture3D<float4> g_voxel_radiance : register(u3);  // rgb = 出射放射輝度, a = 不透明度

float SampleShadow(float3 world_position);            // 影なら 0（中身はシャドウの章）

[numthreads(8, 8, 8)]
void InjectCS(uint3 id : SV_DispatchThreadID) {
  float4 albedo = g_voxel_albedo[id];
  if (albedo.a < 0.5) {
    g_voxel_radiance[id] = 0.0;                       // 空のボクセル。前の値を残さない
    return;
  }
  float3 pos = g_voxel_origin + (float3(id) + 0.5) * g_voxel_size;  // ボクセルの中心
  float3 n = normalize(g_voxel_normal[id].xyz * 2.0 - 1.0);
  float3 radiance = albedo.rgb * g_sun_color * saturate(dot(n, -g_sun_dir)) * SampleShadow(pos);
  g_voxel_radiance[id] = float4(radiance, albedo.a);
}
```

前のフレームのボクセルから間接光を読んで足し込むと、フレームをまたいで多重反射が積み重なります。表と裏で光が違う薄い壁を表したいときは、±X、±Y、±Z の 6 方向ごとに値を持つ異方性ボクセルにします。

## ③ ミップ マップの生成 {#mipmap}

上のミップほど、広い範囲の平均になります。1 段進むごとに 8 ボクセルを 1 つにまとめます。

```hlsl
Texture3D<float4> g_src_mip : register(t1);           // 1 段細かいミップ
RWTexture3D<float4> g_dst_mip : register(u4);

[numthreads(4, 4, 4)]
void DownsampleCS(uint3 id : SV_DispatchThreadID) {
  float4 sum = 0.0;
  for (uint i = 0; i < 8; ++i) {
    uint3 offset = uint3(i & 1, (i >> 1) & 1, i >> 2);
    sum += g_src_mip[id * 2 + offset];
  }
  g_dst_mip[id] = sum / 8.0;                          // 空（すべて 0）も含めて平均する
}
```

空のボクセルは色も不透明度も 0 なので、平均した色には不透明度がすでに掛かった形（プリマルチプライ）になります。次のコーン トレースは、この前提で合成します。

<!-- fig:voxel-cone-trace:begin -->

<svg class="fig illust motion" data-fig="voxel-cone-trace" viewBox="0 0 960 540" role="img"><rect x="0" y="0" width="960" height="540" rx="14" fill="#ffffff"/>
<defs><marker id="arr-voxel-cone-trace" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="30" y="32" text-anchor="start" style="font-size:22px;font-weight:700;fill:#1f2937">ボクセル コーン トレーシング: 太る円錐で進み、遠いほど「粗いボクセル」を読む</text>
<text x="30" y="52" text-anchor="start" style="font-size:13px;font-weight:500;fill:#64748b">2 次元のボクセル(24×12)。光線ではなく、広がる円錐を 1 本飛ばして、周りの色と遮蔽を一度に集める</text>
<rect x="30" y="96" width="596.0" height="318.0" fill="#ffffff" stroke="#2563eb" stroke-width="1.8" rx="6"/>
<text x="30" y="86" text-anchor="start" style="font-size:15px;font-weight:700;fill:#2563eb">① ボクセル(色つきが壁・床・箱)と、円錐</text>
<rect x="40.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="64.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="88.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="112.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="136.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="160.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="184.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="208.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="232.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="256.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="280.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="304.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="328.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="352.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="376.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="400.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="424.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="448.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="472.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="496.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="520.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="544.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="568.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="592.0" y="360.0" width="23.0" height="23.0" fill="#ccccb2" stroke="#ffffff" stroke-width="0.8"/>
<rect x="448.0" y="336.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="448.0" y="312.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="448.0" y="288.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="448.0" y="264.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="448.0" y="240.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="448.0" y="216.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="448.0" y="192.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="472.0" y="336.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="472.0" y="312.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="472.0" y="288.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="472.0" y="264.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="472.0" y="240.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="472.0" y="216.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="472.0" y="192.0" width="23.0" height="23.0" fill="#f2332e" stroke="#ffffff" stroke-width="0.8"/>
<rect x="304.0" y="336.0" width="23.0" height="23.0" fill="#f2d933" stroke="#ffffff" stroke-width="0.8"/>
<rect x="304.0" y="312.0" width="23.0" height="23.0" fill="#f2d933" stroke="#ffffff" stroke-width="0.8"/>
<rect x="328.0" y="336.0" width="23.0" height="23.0" fill="#f2d933" stroke="#ffffff" stroke-width="0.8"/>
<rect x="328.0" y="312.0" width="23.0" height="23.0" fill="#f2d933" stroke="#ffffff" stroke-width="0.8"/>
<circle cx="208.0" cy="359.52" r="7" fill="#1f2937"/>
<text x="208.0" y="381.52" text-anchor="middle" style="font-size:12px;font-weight:700;fill:#1f2937">調べる点(床の上)</text>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.3317;0.3319;1.0000" values="1;1;0;0"/><line x1="208.0" y1="359.52" x2="523.74" y2="474.44" stroke="#93c5fd" stroke-width="1.5" stroke-dasharray="5 4"/>
<line x1="208.0" y1="359.52" x2="479.83" y2="162.02" stroke="#93c5fd" stroke-width="1.5" stroke-dasharray="5 4"/>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.0679;0.0681;1.0000" values="0;0;1;1"/><circle cx="231.77" cy="356.18" r="12.76" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="231.77" cy="356.18" r="4" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.0892;0.0894;1.0000" values="0;0;1;1"/><circle cx="255.53" cy="352.84" r="25.52" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="255.53" cy="352.84" r="4" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.1105;0.1106;1.0000" values="0;0;1;1"/><circle cx="280.81" cy="349.29" r="39.09" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="280.81" cy="349.29" r="4" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.1317;0.1319;1.0000" values="0;0;1;1"/><circle cx="319.52" cy="343.85" r="59.88" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="319.52" cy="343.85" r="4" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.1530;0.1532;1.0000" values="0;0;1;1"/><circle cx="378.81" cy="335.51" r="91.72" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="378.81" cy="335.51" r="4" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.1743;0.1745;1.0000" values="0;0;1;1"/><circle cx="469.64" cy="322.75" r="140.48" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="469.64" cy="322.75" r="4" fill="#e5484d"/>
</g>
<text x="560" y="120" text-anchor="start" style="font-size:16px;font-weight:700;fill:#7c3aed">円錐 1(角度 8°)</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.3317;0.3319;0.6211;0.6213;1.0000" values="0;0;1;1;0;0"/><line x1="208.0" y1="359.52" x2="543.18" y2="336.08" stroke="#93c5fd" stroke-width="1.5" stroke-dasharray="5 4"/>
<line x1="208.0" y1="359.52" x2="376.0" y2="68.54" stroke="#93c5fd" stroke-width="1.5" stroke-dasharray="5 4"/>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.3573;0.3574;1.0000" values="0;0;1;1"/><circle cx="228.35" cy="346.8" r="12.76" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="228.35" cy="346.8" r="4" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.3786;0.3787;1.0000" values="0;0;1;1"/><circle cx="248.71" cy="334.08" r="25.52" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="248.71" cy="334.08" r="4" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.3998;0.4000;1.0000" values="0;0;1;1"/><circle cx="270.35" cy="320.56" r="39.09" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="270.35" cy="320.56" r="4" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.4211;0.4213;1.0000" values="0;0;1;1"/><circle cx="303.5" cy="299.84" r="59.88" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="303.5" cy="299.84" r="4" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.4424;0.4426;1.0000" values="0;0;1;1"/><circle cx="354.28" cy="268.11" r="91.72" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="354.28" cy="268.11" r="4" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.4637;0.4638;1.0000" values="0;0;1;1"/><circle cx="432.06" cy="219.51" r="140.48" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="432.06" cy="219.51" r="4" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.4849;0.4851;1.0000" values="0;0;1;1"/><circle cx="551.2" cy="145.07" r="215.18" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="551.2" cy="145.07" r="4" fill="#2ea043"/>
</g>
<text x="560" y="120" text-anchor="start" style="font-size:16px;font-weight:700;fill:#7c3aed">円錐 2(角度 32°)</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.6211;0.6213;1.0000" values="0;0;1;1"/><line x1="208.0" y1="359.52" x2="486.56" y2="171.63" stroke="#93c5fd" stroke-width="1.5" stroke-dasharray="5 4"/>
<line x1="208.0" y1="359.52" x2="208.0" y2="23.52" stroke="#93c5fd" stroke-width="1.5" stroke-dasharray="5 4"/>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.6466;0.6468;1.0000" values="0;0;1;1"/><circle cx="219.27" cy="338.33" r="12.76" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="219.27" cy="338.33" r="4" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.6679;0.6681;1.0000" values="0;0;1;1"/><circle cx="230.53" cy="317.14" r="25.52" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="230.53" cy="317.14" r="4" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.6892;0.6894;1.0000" values="0;0;1;1"/><circle cx="242.52" cy="294.6" r="39.09" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="242.52" cy="294.6" r="4" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.7105;0.7106;1.0000" values="0;0;1;1"/><circle cx="260.87" cy="260.09" r="59.88" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="260.87" cy="260.09" r="4" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.7317;0.7319;1.0000" values="0;0;1;1"/><circle cx="288.98" cy="207.22" r="91.72" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="288.98" cy="207.22" r="4" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.7530;0.7532;1.0000" values="0;0;1;1"/><circle cx="332.04" cy="126.24" r="140.48" fill="#60a5fa" fill-opacity="0.14" stroke="#3b82f6" stroke-width="1.5"/>
<circle cx="332.04" cy="126.24" r="4" fill="#2ea043"/>
</g>
<text x="560" y="120" text-anchor="start" style="font-size:16px;font-weight:700;fill:#7c3aed">円錐 3(角度 62°)</text>
</g>
<rect x="690" y="96" width="240" height="330" fill="#ffffff" stroke="#7c3aed" stroke-width="1.8" rx="6"/>
<text x="690" y="86" text-anchor="start" style="font-size:15px;font-weight:700;fill:#7c3aed">② 進むたびの読み込み</text>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.3317;0.3319;1.0000" values="1;1;0;0"/><g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.0679;0.0681;1.0000" values="0;0;1;1"/><text x="702" y="130" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 1: 幅 1.1 → ミップ 0</text>
<text x="915" y="130" text-anchor="end" style="font-size:11px;font-weight:700;fill:#64748b">遮蔽 0.00</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.0892;0.0894;1.0000" values="0;0;1;1"/><text x="702" y="151" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 2: 幅 2.1 → ミップ 1</text>
<text x="915" y="151" text-anchor="end" style="font-size:11px;font-weight:700;fill:#e5484d">遮蔽 0.65</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.1105;0.1106;1.0000" values="0;0;1;1"/><text x="702" y="172" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 3: 幅 3.3 → ミップ 2</text>
<text x="915" y="172" text-anchor="end" style="font-size:11px;font-weight:700;fill:#e5484d">遮蔽 0.82</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.1317;0.1319;1.0000" values="0;0;1;1"/><text x="702" y="193" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 4: 幅 5.0 → ミップ 2</text>
<text x="915" y="193" text-anchor="end" style="font-size:11px;font-weight:700;fill:#e5484d">遮蔽 0.91</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.1530;0.1532;1.0000" values="0;0;1;1"/><text x="702" y="214" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 5: 幅 7.6 → ミップ 3</text>
<text x="915" y="214" text-anchor="end" style="font-size:11px;font-weight:700;fill:#e5484d">遮蔽 0.93</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.1743;0.1745;1.0000" values="0;0;1;1"/><text x="702" y="235" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 6: 幅 11.7 → ミップ 3</text>
<text x="915" y="235" text-anchor="end" style="font-size:11px;font-weight:700;fill:#e5484d">遮蔽 0.96</text>
</g>
<text x="702" y="392" text-anchor="start" style="font-size:13px;font-weight:700;fill:#1f2937">集めた色:</text>
<rect x="780" y="376" width="60" height="22" fill="#c8c29d" stroke="#334155" stroke-width="1.5"/>
<text x="850" y="392" text-anchor="start" style="font-size:13px;font-weight:700;fill:#7c3aed">遮蔽 0.96</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.3317;0.3319;0.6211;0.6213;1.0000" values="0;0;1;1;0;0"/><g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.3573;0.3574;1.0000" values="0;0;1;1"/><text x="702" y="130" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 1: 幅 1.1 → ミップ 0</text>
<text x="915" y="130" text-anchor="end" style="font-size:11px;font-weight:700;fill:#64748b">遮蔽 0.00</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.3786;0.3787;1.0000" values="0;0;1;1"/><text x="702" y="151" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 2: 幅 2.1 → ミップ 1</text>
<text x="915" y="151" text-anchor="end" style="font-size:11px;font-weight:700;fill:#64748b">遮蔽 0.00</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.3998;0.4000;1.0000" values="0;0;1;1"/><text x="702" y="172" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 3: 幅 3.3 → ミップ 2</text>
<text x="915" y="172" text-anchor="end" style="font-size:11px;font-weight:700;fill:#64748b">遮蔽 0.49</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.4211;0.4213;1.0000" values="0;0;1;1"/><text x="702" y="193" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 4: 幅 5.0 → ミップ 2</text>
<text x="915" y="193" text-anchor="end" style="font-size:11px;font-weight:700;fill:#e5484d">遮蔽 0.74</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.4424;0.4426;1.0000" values="0;0;1;1"/><text x="702" y="214" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 5: 幅 7.6 → ミップ 3</text>
<text x="915" y="214" text-anchor="end" style="font-size:11px;font-weight:700;fill:#e5484d">遮蔽 0.80</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.4637;0.4638;1.0000" values="0;0;1;1"/><text x="702" y="235" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 6: 幅 11.7 → ミップ 3</text>
<text x="915" y="235" text-anchor="end" style="font-size:11px;font-weight:700;fill:#e5484d">遮蔽 0.89</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.4849;0.4851;1.0000" values="0;0;1;1"/><text x="702" y="256" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 7: 幅 17.9 → ミップ 3</text>
<text x="915" y="256" text-anchor="end" style="font-size:11px;font-weight:700;fill:#e5484d">遮蔽 0.89</text>
</g>
<text x="702" y="392" text-anchor="start" style="font-size:13px;font-weight:700;fill:#1f2937">集めた色:</text>
<rect x="780" y="376" width="60" height="22" fill="#c2b075" stroke="#334155" stroke-width="1.5"/>
<text x="850" y="392" text-anchor="start" style="font-size:13px;font-weight:700;fill:#7c3aed">遮蔽 0.89</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.6211;0.6213;1.0000" values="0;0;1;1"/><g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.6466;0.6468;1.0000" values="0;0;1;1"/><text x="702" y="130" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 1: 幅 1.1 → ミップ 0</text>
<text x="915" y="130" text-anchor="end" style="font-size:11px;font-weight:700;fill:#64748b">遮蔽 0.00</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.6679;0.6681;1.0000" values="0;0;1;1"/><text x="702" y="151" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 2: 幅 2.1 → ミップ 1</text>
<text x="915" y="151" text-anchor="end" style="font-size:11px;font-weight:700;fill:#64748b">遮蔽 0.00</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.6892;0.6894;1.0000" values="0;0;1;1"/><text x="702" y="172" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 3: 幅 3.3 → ミップ 2</text>
<text x="915" y="172" text-anchor="end" style="font-size:11px;font-weight:700;fill:#64748b">遮蔽 0.49</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.7105;0.7106;1.0000" values="0;0;1;1"/><text x="702" y="193" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 4: 幅 5.0 → ミップ 2</text>
<text x="915" y="193" text-anchor="end" style="font-size:11px;font-weight:700;fill:#64748b">遮蔽 0.49</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.7317;0.7319;1.0000" values="0;0;1;1"/><text x="702" y="214" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 5: 幅 7.6 → ミップ 3</text>
<text x="915" y="214" text-anchor="end" style="font-size:11px;font-weight:700;fill:#e5484d">遮蔽 0.61</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.7530;0.7532;1.0000" values="0;0;1;1"/><text x="702" y="235" text-anchor="start" style="font-size:11px;font-weight:700;fill:#1f2937">歩 6: 幅 11.7 → ミップ 3</text>
<text x="915" y="235" text-anchor="end" style="font-size:11px;font-weight:700;fill:#e5484d">遮蔽 0.61</text>
</g>
<text x="702" y="392" text-anchor="start" style="font-size:13px;font-weight:700;fill:#1f2937">集めた色:</text>
<rect x="780" y="376" width="60" height="22" fill="#858053" stroke="#334155" stroke-width="1.5"/>
<text x="850" y="392" text-anchor="start" style="font-size:13px;font-weight:700;fill:#7c3aed">遮蔽 0.61</text>
</g>
<text x="40" y="452" text-anchor="start" style="font-size:14px;font-weight:700;fill:#1f2937">円錐 1 本あたりの歩数:</text>
<text x="240" y="456" text-anchor="start" style="font-size:22px;font-weight:700;fill:#2563eb" opacity="1">0<animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.1956;0.1957;1.0000" values="1;1;0;0"/></text>
<text x="240" y="456" text-anchor="start" style="font-size:22px;font-weight:700;fill:#2563eb" opacity="0">6<animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.1956;0.1957;0.5062;0.5064;1.0000" values="0;0;1;1;0;0"/></text>
<text x="240" y="456" text-anchor="start" style="font-size:22px;font-weight:700;fill:#2563eb" opacity="0">7<animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.5062;0.5064;0.7743;0.7745;1.0000" values="0;0;1;1;0;0"/></text>
<text x="240" y="456" text-anchor="start" style="font-size:22px;font-weight:700;fill:#2563eb" opacity="0">6<animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.7743;0.7745;1.0000" values="0;0;1;1"/></text>
<g opacity="0"><animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.8892;0.8894;1.0000" values="0;0;1;1"/><rect x="330" y="436" width="600" height="80" rx="12" fill="#eff6ff" stroke="#2563eb" stroke-width="2.5"/>
<text x="346" y="460" text-anchor="start" style="font-size:15px;font-weight:700;fill:#1e3a8a">円錐 3 本で 19 歩。1 歩ごとに、広い範囲を 1 回で読める</text>
<text x="346" y="484" text-anchor="start" style="font-size:13px;font-weight:700;fill:#64748b">最後の幅は 12 ボクセル。細い光線なら、同じ幅を埋めるのに 12 本ずつ必要</text>
</g>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">細い光線を何百本も飛ばす代わりに、広がる円錐を数本飛ばす<animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.0424;0.0426;1.0000" values="1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">遠くなるほど円錐が太くなり、粗い(ぼかした)ボクセルを読む<animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.0424;0.0426;0.9105;0.9106;1.0000" values="0;0;1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">遮蔽が十分に溜まったら終わり。壁の赤い色が床へにじむ<animate attributeName="opacity" dur="23.5s" repeatCount="indefinite" keyTimes="0.0000;0.9105;0.9106;1.0000;1.0000" values="0;0;1;1;0"/></text>
</svg>

<!-- fig:voxel-cone-trace:end -->

## ④ コーン トレース {#cone}

画素から半球の方向へ、数本の円錐を飛ばします。円錐は進むほど太くなるので、太さに合うミップを読みながら、前から後ろへ累積します。

<svg class="fig illust" viewBox="0 0 780 260" role="img" aria-label="コーン トレース">
<text x="20" y="24" class="fig-title">円錐が広がるにつれて、粗いミップを読み、前から後ろへ累積する</text>
<circle cx="80" cy="140" r="6" fill="currentColor"/><text x="60" y="166" style="font-size:12px">画素</text>
<polygon points="80,140 700,60 700,220" fill="rgba(76,139,245,0.12)" stroke="currentColor" stroke-dasharray="4 3"/>
<circle cx="140" cy="132" r="8" fill="none" stroke="currentColor"/><circle cx="220" cy="122" r="16" fill="none" stroke="currentColor"/><circle cx="350" cy="106" r="32" fill="none" stroke="currentColor"/><circle cx="550" cy="82" r="60" fill="none" stroke="currentColor"/>
<text x="110" y="210" style="font-size:12px">細かいミップ</text><text x="500" y="210" style="font-size:12px">粗いミップ</text>
<text x="40" y="250" style="font-size:12px">ステップごとに、円の大きさ（円錐の太さ）に合うミップ レベルを読む。不透明度が 1 に達したら終了</text>
</svg>

$$
\mathrm{color} \leftarrow \mathrm{color} + (1-\alpha)\, c_i
\qquad
\alpha \leftarrow \alpha + (1-\alpha)\, a_i
$$

円錐を、手前のステップから奥のステップへ（前から後ろへ）順に足していく式です。記号は次のとおりです。

- $i$: ステップの番号です。手前が 0 で、奥へ進むほど大きくなります。
- $c_i$、$a_i$: $i$ 番目のステップで読んだ、ボクセルの色と不透明度です。色は不透明度を掛けた形（プリマルチプライ）で持ちます。下のコードの `s.rgb`、`s.a` に当たります。
- $\alpha$: ここまでに溜まった不透明度です。0 から始まり、1 に達すると、奥は見えません。
- $1-\alpha$: まだ光が通り抜けられる割合です。奥のボクセルは、この割合だけ効きます。
- $\mathrm{color}$: ここまでに溜まった色です。円錐が集めた間接光になります。

読み方は、「手前から順に、まだ隠れていない割合だけ、奥の色を足す」です。手前の不透明なボクセルが、奥のボクセルを隠す様子を表します。$\alpha$ が 1 に近づけば追加分が 0 に近づくので、ループを打ち切ってよい理由にもなります（コードの `acc.a < 0.95`）。

数値で追います。ステップ 0 が $(c,a) = (0.4, 0.4)$、ステップ 1 が $(0.3, 0.5)$、ステップ 2 が $(0.5, 0.5)$ とします。ステップ 0 の後は color $= 0.4$、$\alpha = 0.4$ です。ステップ 1 の後は color $= 0.4 + 0.6\times 0.3 = 0.58$、$\alpha = 0.4 + 0.6 \times 0.5 = 0.7$ です。ステップ 2 の後は color $= 0.58 + 0.3\times 0.5 = 0.73$、$\alpha = 0.7 + 0.3\times 0.5 = 0.85$ です。ステップ 2 の色は 0.5 ですが、手前に隠されて、実際に足されたのは 0.15 だけです。

```hlsl
Texture3D<float4> g_radiance_mips : register(t2);     // ミップ付きの出射放射輝度
SamplerState g_linear_clamp : register(s1);

// aperture は tan(半角)。戻り値は rgb = 集めた光, a = 遮られた割合。
float4 TraceCone(float3 origin, float3 dir, float aperture, float max_distance) {
  float4 acc = 0.0;
  float dist = g_voxel_size;                          // 自分のボクセルを避けて始める
  while (dist < max_distance && acc.a < 0.95) {       // ほぼ塞がれたら打ち切る
    float diameter = max(g_voxel_size, 2.0 * aperture * dist);
    float mip = log2(diameter / g_voxel_size);        // 太さがボクセル何個分か
    float3 uvw = (origin + dir * dist - g_voxel_origin) / g_voxel_extent;
    if (any(uvw < 0.0) || any(uvw > 1.0)) break;      // 格子の外は情報がない
    float4 s = g_radiance_mips.SampleLevel(g_linear_clamp, uvw, mip);
    acc += (1.0 - acc.a) * s;                         // s.rgb は不透明度を掛けた形
    dist += diameter * 0.5;                           // 太さの半分ずつ進む
  }
  return acc;
}
```

合成で `s.rgb` に `s.a` をもう一度掛けないように注意します。二重に掛けると、粗いミップほど暗くなります。

ミップの値は、数で追うと分かります。ボクセル 1 辺 0.25 m、半角 30°（$\tan 30^\circ \approx 0.577$）、距離 2 m なら、太さは約 2.31 m です。ボクセル約 9.2 個分なので、ミップは約 3.2 になります。

### 拡散の間接光

法線の周りの半球を、真上 1 本と斜め 5 本の合わせて 6 本で覆います。開き角は 60° です。

```hlsl
float3 VoxelDiffuseGI(float3 position, float3 normal, float3 albedo) {
  // 法線から直交する 2 軸 t, b を作る。
  float3 up = abs(normal.y) < 0.99 ? float3(0, 1, 0) : float3(1, 0, 0);
  float3 t = normalize(cross(up, normal));
  float3 b = cross(normal, t);
  // z が法線の向き。重みは合計 1。
  static const float3 kConeDirs[6] = {
      float3(0, 0, 1), float3(0, 0.866, 0.5), float3(0.823, 0.268, 0.5),
      float3(0.509, -0.700, 0.5), float3(-0.509, -0.700, 0.5), float3(-0.823, 0.268, 0.5)};
  static const float kConeWeights[6] = {0.25, 0.15, 0.15, 0.15, 0.15, 0.15};
  float3 sum = 0.0;
  for (int i = 0; i < 6; ++i) {
    float3 dir = t * kConeDirs[i].x + b * kConeDirs[i].y + normal * kConeDirs[i].z;
    // 始点を 1 ボクセル浮かせる。最大距離 50 m は例。
    sum += TraceCone(position + normal * g_voxel_size, dir, 0.577, 50.0).rgb * kConeWeights[i];
  }
  return albedo * sum;
}
```

上のシェーダーをつなげたものは、`dxc` でコンパイルできることを確かめました（`SampleShadow` は仮の中身を足しています）。実行はしていません。

### 鏡面反射と AO

鏡面の間接光は、反射方向に細いコーンを 1 本飛ばし、粗さに応じて開き角を変えます。つるつるの鏡面は、ボクセルの解像度が足りないのでぼやけます。短い距離のコーンの不透明度からは、環境光遮蔽（AO）も同時に得られます。

## カスケード（クリップマップ）

シーン全体を細かいボクセルで覆うと、メモリが足りません。視点の周りに入れ子の格子を置き、近くは細かく、遠くは粗くします（[Cascaded Shadow Maps (CSM)](../shadows/cascaded.md) と同じ発想です）。カメラの移動に合わせて、格子をスクロールさせます。

## 長所と短所

長所は、画面の外や物の裏側の光も使えて、動く物やライトに追従することです。円錐が平均済みの値を読むので、ノイズは少なめです。拡散と粗い鏡面が 1 つの仕組みで得られ、レイトレーシングのハードウェアも要りません。

短所は、メモリと更新コストが大きいことです。RGBA8 の 512³ は、ミップを除いても約 512 MB になります。解像度が粗いので、細かい影や薄い壁は表せません。画素ごとに数本のコーンを数十ステップ進めるので、トレースも重くなります。格子の範囲は有限なので、その外の間接光はありません。

## 光漏れ

壁がボクセル 1 つより薄いと、そのボクセルは半透明の扱いになり、コーンがすり抜けて向こうの光を拾います。対策は次のとおりです。

- ボクセルを細かくします。メモリとコストが増えます。
- ボクセル化で占有を保守的にして、薄い壁もほぼ不透明にします。
- 異方性ボクセルにして、壁の向きごとに不透明度を持ちます。
- コーンの始点を法線の向きにずらします。

## 現在の位置づけ

Crassin らの方式は NVIDIA の VXGI として製品化されましたが、メモリ、コスト、光漏れの問題から、今の主流ではありません。それでも「3D の格子に光を保存して、コーンやレイでたどる」考え方は、多くの動的 GI に受け継がれています。Lumen（Unreal Engine 5）は距離場とサーフェス キャッシュを使い、SDFGI（Godot）はカスケードの SDF とプローブを組み合わせます（[Ray-Traced GI](rt-gi/index.md)）。

## よくあるミス

??? failure "ボクセル化で小さい三角形が漏れて、穴が空く"
    保守的ラスタライズを使います。

??? failure "円錐のミップ選択が合わず、ぼやけすぎ・ブロック状になる"
    $\text{mip} = \log_2(\text{diameter}/\text{voxel\_size})$ で 太さに合わせて選びます。

??? failure "薄い壁の向こうの光が漏れる"
    異方性ボクセル・壁を厚く・サンプル位置のオフセット。

??? failure "メモリを使いすぎる"
    カスケードで遠くを粗く・ボクセルの解像度を下げる。

## これだけ覚える

!!! abstract "まとめ"
    - [x] ボクセル GI ＝ シーンを 3D 格子に変換し、不透明度と出射光を保存、ミップ マップを作る
    - [x] コーン トレース：円錐の太さに合うミップを前から後ろへ累積
    - [x] 拡散は広い円錐を数本、鏡面は細い円錐 1 本
    - [x] 画面外も反映・ノイズ少ないが解像度が粗い・光漏れ・メモリが重い
    - [x] 現在は Lumen・SDFGI などの派生に考え方が受け継がれている

## 参考

- Crassin, Neyret, Sainz, Green, Eisemann, "Interactive Indirect Illumination Using Voxel Cone Tracing", Computer Graphics Forum (Pacific Graphics 2011)
- Kaplanyan, Dachsbacher, "Cascaded Light Propagation Volumes for Real-Time Indirect Illumination", Symposium on Interactive 3D Graphics and Games 2010
- Kaplanyan, "Light Propagation Volumes in CryEngine 3", SIGGRAPH 2009, Advances in Real-Time Rendering in 3D Graphics and Games
- Akenine-Möller, Haines, Hoffman, Pesce, Iwanicki, Hillaire, "Real-Time Rendering", 4th Edition, CRC Press, 2018（大域照明の章）

## 関連ページ

- [Global Illumination (GI)](index.md)
- [GI Theory](theory/index.md)
- [SSGI](ssgi.md)
- [Ray-Traced GI](rt-gi/index.md)
- [Cascaded Shadow Maps (CSM)](../shadows/cascaded.md)
