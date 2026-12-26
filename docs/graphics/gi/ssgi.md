---
title: SSGI
tags:
  - 描画
---

# SSGI

<strong>SSGI</strong>（Screen-Space Global Illumination、画面空間 GI）は [SSAO](../ao/ssao-hemisphere.md) と同じ発想を「暗さ」だけでなく「光（色）」にまで広げたものです。画素の周りの半球にレイを飛ばし（深度バッファ上で）、当たった画素の「色（その画素の出射光）」を間接光として集めます。事前計算が不要で動く物・動くライトも自動的に反映されます。ただし、画面に映っているものしか見えないという画面空間の限界があります。

!!! tip "ポイント"
    - <strong>画素から半球方向にレイ</strong>を飛ばし（<strong>深度バッファ上</strong>）、当たった点の色を間接光として平均。
    - SSAO は「遮られた量」、SSGI は「当たった先の色」。
    - 前フレームの最終画像（ライティング済み）を光源として使うと多バウンスがほぼ無料で得られる。
    - 少ないレイ ＋ ノイズ ＋ デノイズ（時間・空間）が必須。
    - 限界：画面外・裏側・隠れた面は見えない。画面端でゲインが変わる。
    - 他の GI（プローブ等）の補助として、近距離の細かい間接光を足す使い方が多い。

## 原理

[SSAO](../ao/ssao-hemisphere.md) は、半球に飛ばしたレイが「遮られたか」だけを見ました。SSGI は、レイが当たった画素の色まで読みます。出力は暗さの 1 値ではなく、RGB の間接光です。そのため、赤い壁の近くの床が赤みを帯びる、カラー ブリーディングが出ます。

<!-- fig:ssgi-bounce:begin -->

<svg class="fig illust motion" data-fig="ssgi-bounce" viewBox="0 0 960 540" role="img"><rect x="0" y="0" width="960" height="540" rx="14" fill="#ffffff"/>
<defs><marker id="arr-ssgi-bounce" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="30" y="32" text-anchor="start" style="font-size:22px;font-weight:700;fill:#1f2937">SSGI: 画面に見えている色を周りの画素から集めて、壁の色が床へ「にじむ」</text>
<text x="30" y="52" text-anchor="start" style="font-size:13px;font-weight:500;fill:#64748b">断面。右に赤い壁、床は灰色。床の 1 画素が周りの見える画素(の明るさと色)を 16 個サンプルして集める</text>
<rect x="30" y="96" width="840" height="150" fill="#ffffff" stroke="#2563eb" stroke-width="1.8" rx="6"/>
<text x="30" y="86" text-anchor="start" style="font-size:15px;font-weight:700;fill:#2563eb">① 断面</text>
<rect x="660.0" y="130.0" width="19.0" height="96.0" fill="#e62e26"/>
<rect x="680.0" y="130.0" width="19.0" height="96.0" fill="#e62e26"/>
<rect x="700.0" y="130.0" width="19.0" height="96.0" fill="#e62e26"/>
<rect x="720.0" y="130.0" width="19.0" height="96.0" fill="#e62e26"/>
<rect x="740.0" y="130.0" width="19.0" height="96.0" fill="#e62e26"/>
<rect x="760.0" y="130.0" width="19.0" height="96.0" fill="#e62e26"/>
<rect x="780.0" y="130.0" width="19.0" height="96.0" fill="#e62e26"/>
<rect x="800.0" y="130.0" width="19.0" height="96.0" fill="#e62e26"/>
<rect x="820.0" y="130.0" width="19.0" height="96.0" fill="#e62e26"/>
<rect x="840.0" y="130.0" width="19.0" height="96.0" fill="#e62e26"/>
<line x1="60.0" y1="226.0" x2="860.0" y2="226.0" stroke="#94a3b8" stroke-width="3"/>
<circle cx="590.0" cy="225.52" r="7" fill="#1f2937"/>
<text x="590.0" y="244.0" text-anchor="middle" style="font-size:12px;font-weight:700;fill:#1f2937">調べる画素</text>
<path d="M470.0,226.0 A120.0,144.0 0 0 1 710.0,226.0" fill="none" stroke="#93c5fd" stroke-width="2" stroke-dasharray="5 4"/>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.0486;0.0488;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="637.77" y2="219.87" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="637.77" cy="219.87" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.0657;0.0659;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="678.52" y2="193.3" stroke="#e5484d" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="678.52" cy="193.3" r="4.5" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.0827;0.0829;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="647.32" y2="188.75" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="647.32" cy="188.75" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.0998;0.1000;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="674.64" y2="142.16" stroke="#e5484d" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="674.64" cy="142.16" r="4.5" fill="#e5484d"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.1169;0.1171;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="642.02" y2="149.46" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="642.02" cy="149.46" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.1340;0.1341;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="615.69" y2="167.85" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="615.69" cy="167.85" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.1510;0.1512;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="618.74" y2="111.85" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="618.74" cy="111.85" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.1681;0.1683;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="597.01" y2="140.15" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="597.01" cy="140.15" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.1852;0.1854;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="578.63" y2="87.01" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="578.63" cy="87.01" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.2022;0.2024;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="564.31" y2="123.91" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="564.31" cy="123.91" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.2193;0.2195;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="561.25" y2="160.98" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="561.25" cy="160.98" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.2364;0.2366;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="523.08" y2="127.67" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="523.08" cy="127.67" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.2535;0.2537;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="529.72" y2="166.15" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="529.72" cy="166.15" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.2705;0.2707;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="545.48" y2="196.96" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="545.48" cy="196.96" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.2876;0.2878;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="499.11" y2="192.44" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="499.11" cy="192.44" r="4.5" fill="#2ea043"/>
</g>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.3047;0.3049;1.0000" values="0;0;1;1"/><line x1="590.0" y1="225.52" x2="522.85" y2="217.58" stroke="#86efac" stroke-width="1.2" stroke-dasharray="3 3"/>
<circle cx="522.85" cy="217.58" r="4.5" fill="#2ea043"/>
</g>
<text x="40" y="276" text-anchor="start" style="font-size:14px;font-weight:700;fill:#e5484d">サンプル 16 個のうち、赤い壁に当たったのは 2 個</text>
<text x="40" y="302" text-anchor="start" style="font-size:13px;font-weight:700;fill:#64748b">色のにじみなし(直接光だけ)</text>
<rect x="60.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3610" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="80.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3629" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="100.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3649" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="120.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3668" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="140.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3688" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="160.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3707" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="180.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3727" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="200.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3746" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="220.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3766" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="240.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3785" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="260.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3805" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="280.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3824" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="300.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3844" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="320.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3863" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="340.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3883" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="360.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3902" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="380.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3922" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="400.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3941" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="420.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3961" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="440.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3980" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="460.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4000" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="480.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4020" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="500.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4039" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="520.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4059" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="540.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4078" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="560.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4098" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="580.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4117" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="600.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4137" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="620.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4156" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="640.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4176" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="660.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4195" values="#e5e7eb;#cf2922"/></rect>
<rect x="680.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4215" values="#e5e7eb;#cf2922"/></rect>
<rect x="700.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4234" values="#e5e7eb;#cf2922"/></rect>
<rect x="720.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4254" values="#e5e7eb;#cf2922"/></rect>
<rect x="740.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4273" values="#e5e7eb;#cf2922"/></rect>
<rect x="760.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4293" values="#e5e7eb;#cf2922"/></rect>
<rect x="780.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4312" values="#e5e7eb;#cf2922"/></rect>
<rect x="800.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4332" values="#e5e7eb;#cf2922"/></rect>
<rect x="820.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4351" values="#e5e7eb;#cf2922"/></rect>
<rect x="840.0" y="306.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4371" values="#e5e7eb;#cf2922"/></rect>
<rect x="60.0" y="306" width="800.0" height="20.0" fill="none" stroke="#94a3b8" stroke-width="1.5"/>
<text x="40" y="346" text-anchor="start" style="font-size:13px;font-weight:700;fill:#2563eb">SSGI(16 サンプル)</text>
<rect x="60.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4683" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="80.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4702" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="100.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4722" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="120.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4741" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="140.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4761" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="160.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4780" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="180.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4800" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="200.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4820" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="220.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4839" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="240.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4859" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="260.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4878" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="280.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4898" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="300.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4917" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="320.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4937" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="340.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4956" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="360.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4976" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="380.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4995" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="400.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5015" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="420.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5034" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="440.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5054" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="460.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5073" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="480.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5093" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="500.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5112" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="520.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5132" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="540.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5151" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="560.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5171" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="580.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5190" values="#e5e7eb;#c7bbb5"/></rect>
<rect x="600.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5210" values="#e5e7eb;#dbbfb9"/></rect>
<rect x="620.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5229" values="#e5e7eb;#dcbfb9"/></rect>
<rect x="640.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5249" values="#e5e7eb;#ebc2bb"/></rect>
<rect x="660.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5268" values="#e5e7eb;#cf2922"/></rect>
<rect x="680.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5288" values="#e5e7eb;#cf2922"/></rect>
<rect x="700.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5307" values="#e5e7eb;#cf2922"/></rect>
<rect x="720.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5327" values="#e5e7eb;#cf2922"/></rect>
<rect x="740.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5346" values="#e5e7eb;#cf2922"/></rect>
<rect x="760.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5366" values="#e5e7eb;#cf2922"/></rect>
<rect x="780.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5385" values="#e5e7eb;#cf2922"/></rect>
<rect x="800.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5405" values="#e5e7eb;#cf2922"/></rect>
<rect x="820.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5424" values="#e5e7eb;#cf2922"/></rect>
<rect x="840.0" y="350.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5444" values="#e5e7eb;#cf2922"/></rect>
<rect x="60.0" y="350" width="800.0" height="20.0" fill="none" stroke="#94a3b8" stroke-width="1.5"/>
<text x="40" y="390" text-anchor="start" style="font-size:13px;font-weight:700;fill:#2ea043">正解(細かい光線 180 本)</text>
<rect x="60.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5756" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="80.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5776" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="100.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5795" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="120.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5815" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="140.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5834" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="160.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5854" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="180.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5873" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="200.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5893" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="220.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5912" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="240.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5932" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="260.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5951" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="280.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5971" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="300.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5990" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="320.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6010" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="340.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6029" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="360.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6049" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="380.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6068" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="400.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6088" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="420.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6107" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="440.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6127" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="460.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6146" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="480.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6166" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="500.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6185" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="520.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6205" values="#e5e7eb;#b8b8b3"/></rect>
<rect x="540.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6224" values="#e5e7eb;#bfb9b4"/></rect>
<rect x="560.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6244" values="#e5e7eb;#ccbcb6"/></rect>
<rect x="580.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6263" values="#e5e7eb;#d4bdb8"/></rect>
<rect x="600.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6283" values="#e5e7eb;#debfb9"/></rect>
<rect x="620.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6302" values="#e5e7eb;#edc2bc"/></rect>
<rect x="640.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6322" values="#e5e7eb;#ffc6bf"/></rect>
<rect x="660.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6341" values="#e5e7eb;#cf2922"/></rect>
<rect x="680.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6361" values="#e5e7eb;#cf2922"/></rect>
<rect x="700.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6380" values="#e5e7eb;#cf2922"/></rect>
<rect x="720.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6400" values="#e5e7eb;#cf2922"/></rect>
<rect x="740.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6420" values="#e5e7eb;#cf2922"/></rect>
<rect x="760.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6439" values="#e5e7eb;#cf2922"/></rect>
<rect x="780.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6459" values="#e5e7eb;#cf2922"/></rect>
<rect x="800.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6478" values="#e5e7eb;#cf2922"/></rect>
<rect x="820.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6498" values="#e5e7eb;#cf2922"/></rect>
<rect x="840.0" y="394.0" width="20.3" height="20.3" fill="#e5e7eb"><animate attributeName="fill" dur="20.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6517" values="#e5e7eb;#cf2922"/></rect>
<rect x="60.0" y="394" width="800.0" height="20.0" fill="none" stroke="#94a3b8" stroke-width="1.5"/>
<text x="40" y="450" text-anchor="start" style="font-size:14px;font-weight:700;fill:#1f2937">サンプル数(画素あたり):</text>
<text x="250" y="450" text-anchor="start" style="font-size:14px;font-weight:700;fill:#7c3aed">SSGI 16 個 / 正解 180 本</text>
<g opacity="0"><animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.7071;0.7073;1.0000" values="0;0;1;1"/><rect x="40" y="462" width="860" height="56" rx="12" fill="#eff6ff" stroke="#2563eb" stroke-width="2.5"/>
<text x="56" y="486" text-anchor="start" style="font-size:15px;font-weight:700;fill:#1e3a8a">壁に近い床へ赤い色がにじむ。正解とのずれ(平均): にじみなし 0.013 → SSGI 0.005</text>
<text x="56" y="510" text-anchor="start" style="font-size:12px;font-weight:700;fill:#64748b">画面に見えていない物(壁の裏・画面の外)の色は、集められない</text>
</g>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">床の画素が周りの見える画素の色を集める<animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.0486;0.0488;1.0000" values="1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">半円の中に 16 個のサンプルを撒き、壁に当たったら、その色を足す<animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.0486;0.0488;0.3608;0.3610;1.0000" values="0;0;1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">全部の画素で繰り返すと、壁の近くの床が赤みを帯びる<animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.3608;0.3610;0.7071;0.7073;1.0000" values="0;0;1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">細かい光線の正解に近い色になる(サンプルが少ないとノイズが出る)<animate attributeName="opacity" dur="20.5s" repeatCount="indefinite" keyTimes="0.0000;0.7071;0.7073;1.0000;1.0000" values="0;0;1;1;0"/></text>
</svg>

<!-- fig:ssgi-bounce:end -->

手順は次のとおりです。

1. 画素の法線を中心とする半球から、余弦で重み付けしたランダムな方向を選びます。
2. その方向へ、深度バッファ上でレイを進めます（[SSR](../reflections/ssr-basics/index.md) や [Hi-Z](../reflections/ssr-hiz.md) と同じ進め方です）。
3. レイが面の奥に入り、厚みの範囲内ならヒットとします。
4. ヒットした画素のライティング済みの色を、その方向から来る光として足します。
5. 全レイの平均にアルベドを掛けると、間接拡散光になります。

## 画面空間のレイマーチ

```hlsl
Texture2D<float> g_depth : register(t0);             // ビュー空間の Z（距離）
Texture2D<float3> g_lit_scene : register(t1);        // 前のフレームのライティング済みの色
Texture2D<float2> g_motion : register(t2);           // 前の uv − 今の uv（足した。向きはエンジンに合わせる）
SamplerState g_point_clamp : register(s0);
SamplerState g_linear_clamp : register(s1);

cbuffer Ssgi : register(b0) {
  float4x4 g_proj;
  float g_ssgi_max_distance;                         // レイの長さ（m）。例: 3
  float g_thickness;                                 // 面の厚みの仮定（m）。例: 0.3
  float g_near_z;                                    // near plane（m）
  uint g_frame_index;
  float3 g_sky_ambient;                              // 当たらないときに使う環境光
  float g_bounce_scale;                              // 1 未満。例: 0.9（バウンスの発散を防ぐ）
};

// 画素ごとに違う 0〜1 の値（Jimenez の Interleaved Gradient Noise）。
float InterleavedGradientNoise(float2 pixel) {
  return frac(52.9829189 * frac(dot(pixel, float2(0.06711056, 0.00583715))));
}

// dir_vs の向きにレイを進め、当たった画素の色を返す。当たらなければ false。
bool TraceScreenSpace(float3 origin_vs, float3 dir_vs, float2 pixel, out float3 hit_color) {
  const int kSteps = 16;
  float step_len = g_ssgi_max_distance / kSteps;     // 世界でのステップ間隔
  float jitter = InterleavedGradientNoise(pixel);    // 開始をずらして縞を消す
  hit_color = 0;
  for (int i = 0; i < kSteps; ++i) {
    float3 p_vs = origin_vs + dir_vs * ((i + jitter) * step_len);
    if (p_vs.z <= g_near_z) return false;            // カメラの手前は投影できない
    float4 clip = mul(float4(p_vs, 1.0), g_proj);
    float2 uv = clip.xy / clip.w * float2(0.5, -0.5) + 0.5;
    if (any(uv < 0.0) || any(uv > 1.0)) return false;  // 画面の外は情報がない
```

ビュー空間でレイを進めて、各点を画面の uv に投影します。画面の外に出たり、near plane より手前に来たりしたら打ち切ります。near plane の判定を省くと、`clip.w` が 0 や負になって、反対側の画素を読みます。

```hlsl
    float scene_z = g_depth.SampleLevel(g_point_clamp, uv, 0);
    float diff = p_vs.z - scene_z;                   // 正なら、レイは面より奥（左手系は前が +Z）
    if (diff > 0.0 && diff < g_thickness) {          // 厚みの内側だけを当たりにする
      // 色は前のフレームのものなので、当たった画素が前にいた位置を読む。
      float2 prev_uv = uv + g_motion.SampleLevel(g_point_clamp, uv, 0);
      if (any(prev_uv < 0.0) || any(prev_uv > 1.0)) return false;  // 前は画面の外
      hit_color = g_lit_scene.SampleLevel(g_linear_clamp, prev_uv, 0) * g_bounce_scale;
      return true;
    }
  }
  return false;
}
```

厚みの判定を外すと、手前の細い物の裏を通るレイまで当たりになります（[Thickness](../reflections/ssr-basics/thickness.md)）。小さくしすぎると、今度はステップの間に面を飛び越えます。上の例では 3 m を 16 分割するので間隔は約 0.19 m で、厚み 0.3 m はそれより大きい値です。

## 間接光を積算する

```hlsl
// 画素と番号から 0〜1 の乱数を 2 つ作る（整数ハッシュ）。
float2 Random2(float2 pixel, uint n) {
  uint3 v = uint3(uint2(pixel), n) * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  v ^= v >> 16u;
  v.x += v.y * v.z; v.y += v.z * v.x;
  return float2(v.xy) * (1.0 / 4294967296.0);
}

// 法線 n の側の半球から、余弦に比例する確率で方向を選ぶ。
float3 CosineSample(float3 n, float2 u) {
  float z = 1.0 - 2.0 * u.x;
  float phi = 6.2831853 * u.y;
  float r = sqrt(saturate(1.0 - z * z));
  return normalize(n + float3(r * cos(phi), r * sin(phi), z));  // 法線 + 球面上の点
}

float3 SSGI(float2 pixel, float3 position_vs, float3 normal_vs, float3 albedo) {
  const uint kRays = 2;                              // 少なくして、デノイズで補う
  float3 sum = 0.0;
  for (uint k = 0; k < kRays; ++k) {
    float3 dir = CosineSample(normal_vs, Random2(pixel, g_frame_index * kRays + k));
    float3 hit_color;
    // 始点を法線の向きに少し浮かせて、自分自身に当たるのを防ぐ。
    if (TraceScreenSpace(position_vs + normal_vs * 0.02, dir, pixel, hit_color)) {
      sum += hit_color;
    } else {
      sum += g_sky_ambient;                          // 画面の外は分からないので補う
    }
  }
  return albedo * sum / kRays;                       // 余弦に比例して選んだので、平均でよい
}
```

余弦に比例した確率で方向を選ぶと、式の中の余弦と確率が打ち消し合います。そのため、当たった色の平均にアルベドを掛けるだけで済みます（[Monte Carlo Integration](theory/monte-carlo.md)）。当たらなかったレイを 0 のまま数えると、空が見える場所まで暗くなります。

この 3 つのコードをつなげたものは、`dxc`（`cs_6_0`）でコンパイルできることを確かめました。実行はしていません。

## 多バウンスの得かた

何バウンスになるかは、何の色を読むかで決まります。今のフレームの直接光だけを読めば 1 バウンスです。前のフレームの最終画像には前の SSGI の結果が含まれているので、フレームを重ねるごとにバウンスが増えます。追加のレイは要りません。ただし、アルベドなどの掛け合わせが 1 以上になると、明るくなり続けて発散します。必ず 1 未満の減衰を掛けます。

## ノイズとデノイズ

画素あたり 1〜2 本のレイでは、ノイズだらけになります。時間蓄積と空間フィルタの組み合わせは、ほぼ必須です（[Fighting Noise](rt-gi/noise.md)）。

- 時間蓄積: 動きベクトルで前のフレームの結果を再投影して混ぜます。
- 空間フィルタ: 法線と深度が近い画素どうしをぼかします（バイラテラル、À-Trous）。
- ブルー ノイズ: 乱数の偏り方を変えて、ノイズを目立ちにくくします。

## 画面空間の限界

- 画面の外の光源や壁は見えないので、カメラの向きで明るさが変わります。
- 深度バッファは一番手前の面だけなので、物の裏側は分かりません。
- 画面の端ではレイがすぐ外へ出るため、暗くなります。フォールバックへ徐々に切り替えます。
- 厚みは仮定の値なので、当たりの取りこぼしや誤ったヒットが出ます。

## コストと工夫

コストは画面の解像度、レイ数、ステップ数の掛け算で増えます。半解像度で計算するとレイの総数は 4 分の 1 になり、結果はバイラテラルで拡大します。レイの距離を短くすると安くなりますが、遠くの面の光は入りません。長いレイには [Hi-Z トレース](../reflections/ssr-hiz.md)が向いています。

## 見えない分は別の GI に任せる

SSGI の弱点は、画面の外が見えないことに集まっています。そこで SSGI を単独では使わず、レイが画面の外に出たり何にも当たらなかったりしたら、ライト プローブや DDGI から光を読みます。SSGI は近くの細部を担当して、遠くと画面の外は世界空間の GI が担当する形です。Lumen も、画面空間トレースで外れたら距離場、さらに外れたらワールド プローブと、順に切り替えます（[Lumen-Style Approaches](rt-gi/lumen-style.md)）。

## 長所と短所

長所は、事前計算もシーンの形状データも要らず、動く物や動くライトがそのまま反映されることです。ポスト プロセスとして足せて、レイトレーシングのハードウェアも要りません。

短所は、画面にあるものしか光源にできないことです。ノイズが出るのでデノイズが必須で、カメラを動かすと結果が変わります。GI の主役にはせず、プローブやライトマップの細かい部分を補う使い方が向いています。

## よくあるミス

??? failure "画面端で、間接光が急に暗くなる"
    画面端付近をフェードさせる・ベースの GI にフォールバックします。

??? failure "前フレームの色を再投影せずに読んで動くとずれる"
    動きのベクトルで再投影します。

??? failure "前フレーム色を減衰なしで読み続けて発散して明るくなる"
    減衰（1 未満）を掛けます。

??? failure "ノイズが残って、チラつく"
    時間蓄積 ＋ 空間フィルタを強め、ブルー ノイズを使います。

## これだけ覚える

!!! abstract "まとめ"
    - [x] SSGI ＝ SSAO の拡張。半球レイが当たった画素の「色」を間接光として集める
    - [x] 前フレームの最終画像を光源にすると、多バウンスがほぼ無料
    - [x] 少ないレイ ＋ 時間・空間デノイズが必須
    - [x] 画面外・裏側は見えない。視点依存。単独は不安定
    - [x] ベースの GI ＋ SSGI（近距離の補助）が実用的

## 参考

- Ritschel, Grosch, Seidel, "Approximating Dynamic Global Illumination in Image Space", Symposium on Interactive 3D Graphics and Games 2009（スクリーン スペースの、間接光）
- Stachowiak, "Stochastic All The Things: Raytracing in Hybrid Real-Time Rendering", Digital Dragons 2018（SEED のハイブリッド レイトレーシング）
- Schied, Kaplanyan, Wyman, Patney, Chaitanya, Burgess, Liu, Dachsbacher, Lefohn, Salvi, "Spatiotemporal Variance-Guided Filtering: Real-Time Reconstruction for Path-Traced Global Illumination", High-Performance Graphics 2017（SVGF）
- McGuire, Mara, "Efficient GPU Screen-Space Ray Tracing", Journal of Computer Graphics Techniques, Vol. 3, No. 4, 2014

## 関連ページ

- [Global Illumination (GI)](index.md)
- [GI Theory](theory/index.md)
- [SSAO](../ao/ssao-hemisphere.md)
- [SSR Basics](../reflections/ssr-basics/index.md)
- [Hi-Z SSR](../reflections/ssr-hiz.md)
- [AO Filtering](../ao/filtering/index.md)
