---
title: DDGI
tags:
  - 描画
---

# DDGI

[ライト プローブ](probes/index.md)は <strong>ベイク</strong>すると固定になるので、ライトが動いても追従できません。扉を開けても部屋の明るさが変わらない、ということが起きます。DDGI（Dynamic Diffuse Global Illumination）は、3D 格子に並べたプローブを毎フレーム少数のレイトレースで更新して、動くライトや物体に追従させる動的 GI です。プローブには放射照度に加えて「壁までの距離（可視性）」も保存し、壁越しの光漏れを抑えます。Majercik ら（2019）の論文が元で、NVIDIA の RTXGI として製品化されました。

!!! tip "ポイント"
    - <strong>3D 格子</strong>にプローブを置き、毎フレーム各プローブから数十〜数百本のレイを飛ばします。
    - 結果はプローブごとの小さな八面体マップ（放射照度と距離）に、時間をかけて混ぜ込みます。
    - ヒット点で前のフレームのプローブを読むので、追加のレイなしで多重反射が積み重なります。
    - 距離と距離の 2 乗を保存しておき、壁の向こうにあるプローブの重みを下げます。
    - レイトレース（DXR）が必要です。更新のコストは画素数ではなく、プローブ数とレイ数で決まります。

<!-- fig:ddgi-probe-rays:begin -->

<svg class="fig illust motion" data-fig="ddgi-probe-rays" viewBox="0 0 780 420" role="img"><rect x="0" y="0" width="780" height="420" rx="14" fill="#ffffff"/>
<defs><marker id="arr-ddgi-probe-rays" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="20" y="28" text-anchor="start" style="font-size:17px;font-weight:700;fill:#1f2937">DDGI:プローブからレイを飛ばし、結果を少しずつ混ぜ込む</text>
<rect x="40" y="80" width="420" height="250" fill="#f8fafc" stroke="#94a3b8" stroke-width="1.5"/>
<rect x="40" y="80" width="420" height="12" fill="#94a3b8"/>
<rect x="40" y="318" width="420" height="12" fill="#94a3b8"/>
<rect x="448" y="80" width="12" height="250" fill="#e5484d"/>
<rect x="40" y="80" width="12" height="250" fill="#2ea043"/>
<rect x="230" y="260" width="70" height="58" fill="#cbd5e1" stroke="#64748b" stroke-width="1.5"/>
<circle cx="250" cy="190" r="10" fill="#2563eb" stroke="#ffffff" stroke-width="2"/>
<text x="264" y="178" text-anchor="start" style="font-size:12px;font-weight:700;fill:#2563eb">プローブ</text>
<line x1="250" y1="190" x2="448" y2="150" stroke="#e5484d" stroke-width="2.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></line>
<circle cx="448" cy="150" r="6" fill="#e5484d" stroke="#1f2937" stroke-width="1.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></circle>
<line x1="250" y1="190" x2="448" y2="230" stroke="#e5484d" stroke-width="2.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.1170;0.1172;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></line>
<circle cx="448" cy="230" r="6" fill="#e5484d" stroke="#1f2937" stroke-width="1.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.1170;0.1172;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></circle>
<line x1="250" y1="190" x2="52" y2="140" stroke="#2ea043" stroke-width="2.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.1652;0.1655;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></line>
<circle cx="52" cy="140" r="6" fill="#2ea043" stroke="#1f2937" stroke-width="1.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.1652;0.1655;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></circle>
<line x1="250" y1="190" x2="52" y2="240" stroke="#2ea043" stroke-width="2.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.2135;0.2138;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></line>
<circle cx="52" cy="240" r="6" fill="#2ea043" stroke="#1f2937" stroke-width="1.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.2135;0.2138;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></circle>
<line x1="250" y1="190" x2="330" y2="92" stroke="#94a3b8" stroke-width="2.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.2618;0.2621;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></line>
<circle cx="330" cy="92" r="6" fill="#94a3b8" stroke="#1f2937" stroke-width="1.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.2618;0.2621;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></circle>
<line x1="250" y1="190" x2="160" y2="92" stroke="#94a3b8" stroke-width="2.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.3101;0.3103;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></line>
<circle cx="160" cy="92" r="6" fill="#94a3b8" stroke="#1f2937" stroke-width="1.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.3101;0.3103;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></circle>
<line x1="250" y1="190" x2="265" y2="260" stroke="#cbd5e1" stroke-width="2.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.3583;0.3586;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></line>
<circle cx="265" cy="260" r="6" fill="#cbd5e1" stroke="#1f2937" stroke-width="1.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.3583;0.3586;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></circle>
<line x1="250" y1="190" x2="215" y2="318" stroke="#94a3b8" stroke-width="2.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4066;0.4069;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></line>
<circle cx="215" cy="318" r="6" fill="#94a3b8" stroke="#1f2937" stroke-width="1.5" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4066;0.4069;0.5583;0.5586;1.0000" values="0;0;1;1;0;0"/></circle>
<rect x="520" y="100" width="220" height="170" fill="#ffffff" stroke="#94a3b8" stroke-width="1.5"/>
<line x1="575.0" y1="100" x2="575.0" y2="270" stroke="#e2e8f0" stroke-width="1"/>
<line x1="520" y1="142.5" x2="740" y2="142.5" stroke="#e2e8f0" stroke-width="1"/>
<line x1="630.0" y1="100" x2="630.0" y2="270" stroke="#e2e8f0" stroke-width="1"/>
<line x1="520" y1="185.0" x2="740" y2="185.0" stroke="#e2e8f0" stroke-width="1"/>
<line x1="685.0" y1="100" x2="685.0" y2="270" stroke="#e2e8f0" stroke-width="1"/>
<line x1="520" y1="227.5" x2="740" y2="227.5" stroke="#e2e8f0" stroke-width="1"/>
<text x="740" y="290" text-anchor="end" style="font-size:12px;font-weight:500;fill:#64748b">フレーム</text>
<text x="520" y="92" text-anchor="start" style="font-size:12px;font-weight:500;fill:#64748b">プローブの値</text>
<line x1="520" y1="134.0" x2="740" y2="134.0" stroke="#64748b" stroke-width="1.5" stroke-dasharray="4 3"/>
<text x="740" y="128.0" text-anchor="end" style="font-size:11px;font-weight:700;fill:#64748b">今のフレームの結果</text>
<path d="M520.0,236.0 L538.33,215.6 L556.67,199.28 L575.0,186.22 L593.33,175.78 L611.67,167.42 L630.0,160.74 L648.33,155.39 L666.67,151.11 L685.0,147.69 L703.33,144.95 L721.67,142.76 L740.0,141.01" fill="none" stroke="#2ea043" stroke-width="4" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4963;0.4966;1.0000" values="0;0;1;1"/></path>
<circle cx="520.0" cy="236.0" r="6" fill="#e5484d" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4963;0.4966;1.0000" values="0;0;1;1"/><animate attributeName="cx" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4966;0.5276;0.5586;0.5897;0.6207;0.6517;0.6828;0.7138;0.7448;0.7759;0.8069;0.8379;0.8690;1.0000" values="520;520;538.33;556.67;575;593.33;611.67;630;648.33;666.67;685;703.33;721.67;740;740"/><animate attributeName="cy" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4966;0.5276;0.5586;0.5897;0.6207;0.6517;0.6828;0.7138;0.7448;0.7759;0.8069;0.8379;0.8690;1.0000" values="236;236;215.6;199.28;186.22;175.78;167.42;160.74;155.39;151.11;147.69;144.95;142.76;141.01;141.01"/></circle>
<text x="40" y="60" text-anchor="start" style="font-size:16px;font-weight:700;fill:#1f2937" opacity="0">プローブから、ランダムな方向へ<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;1.0000" values="1;1;0;0"/></text>
<text x="40" y="60" text-anchor="start" style="font-size:16px;font-weight:700;fill:#1f2937" opacity="0">レイが当たった所の色（明るさ・色）を集める<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;0.4963;0.4966;1.0000" values="0;0;1;1;0;0"/></text>
<text x="40" y="60" text-anchor="start" style="font-size:16px;font-weight:700;fill:#1f2937" opacity="0">集めた結果を前フレームの値と混ぜる（ヒステリシス）<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4963;0.4966;1.0000;1.0000" values="0;0;1;1;0"/></text>
<text x="40" y="370" text-anchor="start" style="font-size:13px;font-weight:500;fill:#64748b">赤い壁・緑の壁の色がプローブに入る。毎フレーム少しずつ混ぜるので、ちらつかず、光の変化にも追従する。</text>
</svg>

<!-- fig:ddgi-probe-rays:end -->

## 全体の流れ

1. 各プローブから N 本（例：64〜256）のレイを、球面上に散らして飛ばします。
2. レイが当たった点の直接光（影付き）を計算します。間接光は前のフレームのプローブから読むので、再帰せずに済みます。
3. 集めた放射輝度と距離を、プローブの八面体マップに混ぜ込みます。
4. 画面の各画素が周囲 8 個のプローブを補間して、間接拡散光を得ます（[Interpolation Methods](probes/interpolation.md)）。

## プローブのデータ

各プローブは 2 枚の小さなテクスチャを持ちます。1 つは放射照度（Irradiance）で、6×6 テクセル（枠を含めて 8×8）に各方向の余弦で重み付けした入射光（RGB）を保存します。もう 1 つは距離（Distance）で、14×14 テクセル（枠を含めて 16×16）にヒットまでの平均距離と、距離の 2 乗の平均（RG）を保存します。全プローブの分は、大きなアトラスかテクスチャ配列にまとめて並べます。

SH（L2 なら 9 係数 × RGB）で持つ方法と比べると、八面体マップは数値の数が増える代わりに、方向の分解能を上げやすくなります。距離のように急に変わるデータも保存でき、SH で出る負の値（リンギング）もありません。

### 八面体マッピング {#octahedral}

球面の方向を八面体（8 枚の三角形でできた立体）に投影して、上半分はそのまま、下半分は四隅へ折り返して正方形にします。変換が安く、面積の歪みも小さいので、球の保存に向いています。

```hlsl
// 成分ごとに 1 か -1 を返す（0 は 1 にする）。
float2 SignNotZero(float2 v) {
  return float2(v.x >= 0.0 ? 1.0 : -1.0, v.y >= 0.0 ? 1.0 : -1.0);
}

// 単位ベクトル（方向）→ 八面体マップの uv（0〜1）。
float2 OctEncode(float3 n) {
  n /= (abs(n.x) + abs(n.y) + abs(n.z));              // 八面体の表面に投影（L1 ノルムで割る）
  float2 p = n.xy;
  if (n.z < 0.0) {                                    // 下半球は四隅へ折り返す
    p = (1.0 - abs(p.yx)) * SignNotZero(p);
  }
  return p * 0.5 + 0.5;
}

// 逆変換: uv → 方向。
float3 OctDecode(float2 uv) {
  float2 f = uv * 2.0 - 1.0;
  float3 n = float3(f.x, f.y, 1.0 - abs(f.x) - abs(f.y));
  if (n.z < 0.0) {
    n.xy = (1.0 - abs(n.yx)) * SignNotZero(n.xy);
  }
  return normalize(n);
}
```

`SignNotZero` を成分ごとに書いているのは、`dxc` がベクトルを条件にした `?:` をエラーにするためです。HLSL の `sign` は 0 に 0 を返すので、そのまま使うと軸の上の方向がつぶれます。

## プローブからレイを飛ばす {#trace}

レイ生成シェーダーを（レイ番号, プローブ番号）の 2 次元で起動して、1 本ずつ結果を書きます。ヒット シェーダーとミス シェーダーは、このページには載せていません。ヒット側では直接光と前のフレームのプローブから色を計算し、距離を返します。

```hlsl
static const uint kRaysPerProbe = 128;                // 1 プローブのレイ数（例）

struct Payload { float3 radiance; float hit_distance; };

RaytracingAccelerationStructure g_scene : register(t0);
StructuredBuffer<float3> g_probe_positions : register(t1);  // ワールド座標
RWTexture2D<float3> g_ray_radiance : register(u0);    // x = レイ番号, y = プローブ番号
RWTexture2D<float> g_ray_distance : register(u1);
cbuffer Frame : register(b0) {
  float3x3 g_random_rotation;                         // 毎フレーム変える回転
};

// 球面にほぼ均等に並ぶ i 番目の方向（球面フィボナッチ）。
float3 SphericalFibonacci(uint i, uint n) {
  float phi = 6.2831853 * frac(i * 0.61803399);       // 黄金比で経度をずらす
  float z = 1.0 - (2.0 * i + 1.0) / n;                // 高さは等間隔（面積が均等になる）
  float r = sqrt(saturate(1.0 - z * z));
  return float3(r * cos(phi), r * sin(phi), z);
}

// 更新のシェーダーと同じ方向になるように、関数にまとめる。
float3 RayDirection(uint ray_index) {
  return mul(SphericalFibonacci(ray_index, kRaysPerProbe), g_random_rotation);
}

[shader("raygeneration")]
void ProbeRayGen() {
  uint ray_index = DispatchRaysIndex().x;             // このプローブの何本目か
  uint probe_index = DispatchRaysIndex().y;

  // { 始点, TMin, 向き, TMax } の順。
  RayDesc ray = { g_probe_positions[probe_index], 0.0, RayDirection(ray_index), 1e27 };
  Payload payload = { float3(0, 0, 0), 0.0 };
  TraceRay(g_scene, RAY_FLAG_NONE, 0xFF, 0, 1, 0, ray, payload);

  g_ray_radiance[uint2(ray_index, probe_index)] = payload.radiance;
  g_ray_distance[uint2(ray_index, probe_index)] = payload.hit_distance;  // 可視性の計算に使う
}
```

方向は毎フレーム全体を回転させます。同じ方向ばかり飛ばすと、隙間にある明かりを拾えないまま固定されるからです。回転させれば、時間で平均したときに球面全体が埋まります。

## 結果をプローブに混ぜる {#update}

### 指数移動平均 {#hysteresis}

1 フレームに飛ばすレイは少ないので、結果にはノイズが多く乗ります。そこで前のフレームの値と混ぜて、滑らかにします。

$$
x_{\text{new}} = \mathrm{lerp}(x_{\text{old}},\ x_{\text{sample}},\ 1-h) = h\,x_{\text{old}} + (1-h)\,x_{\text{sample}}\qquad (h \approx 0.97)
$$

- $x_{\text{old}}$: プローブに溜まっている値です。マップのテクセル 1 つ分に当たります。
- $x_{\text{sample}}$: このフレームのレイから求めた値です。
- $h$: hysteresis（履歴の重み）です。1 に近いほど前の値を残し、0 なら毎フレーム入れ替わります。

$h=0.97$ なら、新しい値が入る割合は 3 % です。約 $1/(1-h) \approx 33$ フレーム分を平均するのと、同じくらいの効果になります。

ライトを消して、本当の値が 1.0 から 0.0 に変わった場合を考えます。値が半分に下がるまでのフレーム数は $0.97^n = 0.5$ から $n \approx 22.8$ です。$h=0.9$ なら約 6.6 フレーム、$h=0.99$ なら約 69 フレームです。60 fps で 0.99 を使うと半分になるだけで 1 秒以上かかるので、遅れが目立ちます。

### 放射照度の更新 {#update-irradiance}

1 グループが 1 プローブを受け持つので、`Dispatch(プローブ数, 1, 1)` で呼びます。プローブ 1 つを配列の 1 スライスにする例です。配列は 2048 スライスまでなので、それより多いときは 1 枚のアトラスに並べます。

```hlsl
static const uint kIrradianceTexels = 6;              // 枠を除く一辺

Texture2D<float3> g_ray_radiance_in : register(t2);
RWTexture2DArray<float4> g_probe_irradiance : register(u2);  // 一辺は 6 + 枠 2 = 8

[numthreads(kIrradianceTexels, kIrradianceTexels, 1)]
void UpdateProbeIrradianceCS(uint3 group_id : SV_GroupID,        // x = プローブ番号
                             uint3 local_id : SV_GroupThreadID)  // プローブ内の位置（0〜5）
{
  float3 texel_dir = OctDecode((local_id.xy + 0.5) / kIrradianceTexels);
  float3 sum = 0.0;
  float weight_sum = 0.0;
  for (uint r = 0; r < kRaysPerProbe; ++r) {
    float w = max(0.0, dot(texel_dir, RayDirection(r)));     // 近い向きのレイほど重い
    sum += g_ray_radiance_in[uint2(r, group_id.x)] * w;
    weight_sum += w;
  }
  float3 result = sum / max(weight_sum, 1e-4);               // ゼロ除算を防ぐ

  uint3 dst = uint3(local_id.xy + 1, group_id.x);            // +1 は枠の分
  float3 history = g_probe_irradiance[dst].rgb;

  // 値が大きく変わったら履歴を弱める（このページで足した例。閾値は調整する）。
  float3 diff = abs(result - history);
  float change = max(diff.x, max(diff.y, diff.z)) /
                 max(max(history.x, max(history.y, history.z)), 1e-3);
  float h = lerp(0.97, 0.7, saturate(change * 4.0));
  g_probe_irradiance[dst] = float4(lerp(result, history, h), 1.0);
}
```

グループの中の位置には `SV_GroupThreadID` を使います。`SV_DispatchThreadID` は全グループを通した番号なので、2 個目のプローブから 6 以上になり、方向の計算も書き込み先もずれます。周りの枠 1 テクセルは、このあと別のパスで内側からコピーします（コードは載せていません）。

### 距離の更新 {#update-distance}

距離も同じ形で混ぜます。違うのは、平均距離と距離の 2 乗の平均を保存することと、重みを鋭くすることです。余弦のままだと遠い向きの距離まで混ざり、壁の輪郭がぼけます。

```hlsl
static const uint kDistanceTexels = 14;               // 枠を除く一辺

Texture2D<float> g_ray_distance_in : register(t3);
RWTexture2DArray<float2> g_probe_distance : register(u3);    // 一辺は 14 + 枠 2 = 16

[numthreads(kDistanceTexels, kDistanceTexels, 1)]
void UpdateProbeDistanceCS(uint3 group_id : SV_GroupID, uint3 local_id : SV_GroupThreadID) {
  float3 texel_dir = OctDecode((local_id.xy + 0.5) / kDistanceTexels);
  float2 sum = 0.0;
  float weight_sum = 0.0;
  for (uint r = 0; r < kRaysPerProbe; ++r) {
    float d = g_ray_distance_in[uint2(r, group_id.x)];
    float w = pow(max(0.0, dot(texel_dir, RayDirection(r))), 50.0);  // 指数は調整する値の例
    sum += float2(d, d * d) * w;                             // (距離, 距離の 2 乗)
    weight_sum += w;
  }
  uint3 dst = uint3(local_id.xy + 1, group_id.x);
  float2 history = g_probe_distance[dst];
  // 近くにレイがないテクセルは、前の値を残す。
  float2 result = weight_sum > 1e-6 ? sum / weight_sum : history;
  g_probe_distance[dst] = lerp(result, history, 0.97);
}
```

何にも当たらないレイの距離は、ミス シェーダーで上限の値（例: プローブ間隔の 1.5 倍）にします。`1e27` のような値をそのまま 2 乗すると、平均が壊れます。

上のコードは、このページの断片をつなげて `dxc`（`lib_6_3` と `cs_6_0`）でコンパイルできることを確かめました。実行はしていません。

### 更新の間引き {#update-budget}

- 画面に近いプローブを毎フレーム更新し、遠いプローブは数フレームに 1 回にします。
- 重要なプローブにはレイを多く割り当てます。
- 壁の中にあるプローブや、何も見えないプローブは止めます。
- カメラの周りだけに格子を置き、移動に合わせて使い回します（カスケード、スクロール）。

## 可視性（光漏れ対策） {#visibility}

プローブをそのまま補間すると、壁の向こうのプローブの光まで拾います。DDGI は各プローブが方向ごとの「壁までの距離」を覚えておき、画素がその壁より手前にあるかを調べます。

<svg class="fig illust" viewBox="0 0 780 250" role="img" aria-label="DDGI の可視性">
<text x="20" y="24" class="fig-title">画素からプローブ方向のヒット距離が画素までの距離より短ければ、間に壁がある</text>
<rect x="340" y="40" width="20" height="190" fill="rgba(150,150,150,0.7)" stroke="currentColor" stroke-width="2"/><text x="326" y="34" style="font-size:12px">壁</text>
<circle cx="520" cy="140" r="8" fill="currentColor"/><text x="500" y="168" style="font-size:12px">画素</text>
<circle cx="180" cy="140" r="8" fill="rgba(229,170,40,0.9)" stroke="currentColor" stroke-width="2"/><text x="120" y="168" style="font-size:12px">プローブ（壁の向こう）</text>
<line x1="180" y1="140" x2="340" y2="140" stroke="currentColor" stroke-width="2"/><line x1="340" y1="140" x2="520" y2="140" stroke="currentColor" stroke-dasharray="4 3"/>
<text x="200" y="124" style="font-size:12px">保存された距離（壁まで）</text><text x="400" y="124" style="font-size:12px">画素までの距離</text>
<text x="40" y="222" style="font-size:12px">保存された距離 ＜ 画素までの距離 → 壁に遮られている → このプローブの重みを下げる</text>
</svg>

画素からプローブへの向きで距離マップを引き、平均と 2 乗の平均から分散を求めます。あとはチェビシェフの不等式で「見える確率」を見積もります（[VSM](../shadows/vsm/index.md) と同じ考え方です）。

```hlsl
// moments: x = 平均距離, y = 距離の 2 乗の平均。dist: プローブから画素までの距離。
float Visibility(float2 moments, float dist) {
  if (dist <= moments.x) return 1.0;                  // 平均の壁より手前なら見える
  float variance = max(moments.y - moments.x * moments.x, 1e-5);
  float d = dist - moments.x;
  return variance / (variance + d * d);               // 壁の奥ほど 0 に近づく
}
```

戻り値を補間の重みに掛けると、壁越しのプローブの重みが自然に下がります。法線方向に位置を少しずらすバイアスも、あわせて使います。

## 画素のシェーディング {#shading}

画素のワールド位置を囲む 8 個のプローブ（格子のセルの角）を求め、次の 3 つの重みを掛け合わせます。

1. トライリニア: 位置による基本の重みです。
2. 方向: プローブが法線の裏側にあるほど、重みを下げます。
3. 可視性: 上の `Visibility` の値です。

最後に重みの合計で割って、間接拡散光を得ます。

## 長所と短所

長所は、光や物体や扉が動いても追従して、ベイクの待ち時間がないことです。画面の外の光も使えるので、[SSGI](ssgi.md) の弱点がありません。ベイク済みのプローブと違い、光漏れの対策も距離マップから自動で決まります。

短所は、DXR が必要なことです。プローブの間隔より細かい接触の影は出ないので、AO やコンタクト シャドウで補います。履歴と混ぜるぶん、光の変化には少し遅れます。扱うのは拡散光だけで、鏡面反射には別の手法が要ります。品質はプローブの置き方（[Probe Placement](probes/placement.md)）に左右され、薄い壁や小さな隙間では漏れが残ることがあります。

## コスト

- プローブ数は数千〜数万個、1 プローブのレイ数は 128〜256 本が目安です。
- 1 フレームのレイの総数は、数十万〜数百万本になります。
- 更新のコストは約 0.5〜2 ms（GPU の世代による）です。
- メモリは、放射照度（8×8、RGBA16）と距離（16×16、RG16）でプローブ 1 つあたり約 1.5 KB です。

後続の研究（Majercik ら、2021）は、少ないレイで品質を保つためのリサンプリングを提案しています。

## DirectX 11 では動かない部分

DXR（DirectX Raytracing）は DirectX 12 の機能で、DirectX 11 にはありません。このページの `TraceRay` を使うコードは、D3D12 のレンダラーで動かします。D3D11 だけで近い効果を狙うときは、次のように置き換えます。

- レイと三角形の交差: 距離場（SDF）やボクセル、またはスクリーン空間のレイマーチ（[Linear Marching](../reflections/ssr-basics/linear-march.md)）
- 影: シャドウ マップ（[Shadow Map Basics](../shadows/shadow-map-basics/index.md)）
- 間接光: ライトマップ、プローブ、SSGI、ボクセル GI（[Global Illumination (GI)](index.md)）

D3D12 側の初期化（加速構造、ステート オブジェクト、シェーダー テーブル、`DispatchRays`）は [DXR Host Setup](../../directx/dx12/dxr-host.md) にまとめています。

## よくあるミス

??? failure "hysteresis が大きすぎて、ライトの変化に追従しない"
    値の変化が大きいテクセルは、一時的に履歴の重みを下げます。

??? failure "壁越しに光が漏れる"
    距離（可視性）の重みと法線バイアスを確かめ、足りなければプローブの間隔を狭めます。

??? failure "全プローブを毎フレーム更新して重い"
    優先度を付けて、遠いプローブは更新の頻度を下げます。

??? failure "八面体マップの枠を埋めず、補間で継ぎ目が出る"
    枠のテクセルに内側の値をコピーして、バイリニア補間が正しく働くようにします。

## これだけ覚える

!!! abstract "まとめ"
    - [x] DDGI ＝ 3D 格子のプローブを、毎フレームのレイトレースで更新する動的 GI
    - [x] 放射照度と距離をプローブごとの八面体マップに保存し、時間をかけて混ぜる
    - [x] 距離の平均と 2 乗の平均から可視性を求めて、光漏れを抑える
    - [x] 動く光と物に追従する。低周波の拡散光だけで、DXR が必要
    - [x] 更新の間引きでコストを抑える

## 参考

- Majercik, Guertin, Nowrouzezahrai, McGuire, "Dynamic Diffuse Global Illumination with Ray-Traced Irradiance Fields", Journal of Computer Graphics Techniques, Vol. 8, No. 2, 2019（DDGI）
- Majercik, Müller, Keller, Cline, McGuire, "Dynamic Diffuse Global Illumination Resampling", SIGGRAPH 2021 Talks
- Microsoft, "DirectX Raytracing (DXR) Functional Spec"
- Akenine-Möller, Haines, Hoffman, Pesce, Iwanicki, Hillaire, "Real-Time Rendering", 4th Edition, CRC Press, 2018（大域照明の章）

## 関連ページ

- [Global Illumination (GI)](index.md)
- [Probe GI](probes/index.md)
- [Ray-Traced GI](rt-gi/index.md)
- [VSM, ESM and MSM](../shadows/vsm/index.md)
- [Ray-Traced Reflections](../reflections/rt-reflections/index.md)
