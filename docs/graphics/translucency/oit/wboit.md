---
title: Weighted Blended OIT (WBOIT)
tags:
  - 描画
---

# Weighted Blended OIT (WBOIT)

<strong>WBOIT は深度に応じた重みで、半透明の色を加重平均する近似の手法</strong>です。1 パスで描けてとても軽いので、実用的です。ただし、近似なので正確さは劣ります。このページでは WBOIT の式と重みの選び方を説明します。

!!! tip "ポイント"
    - 色の合計とアルファの積を 2 枚のバッファに蓄積する。
    - 手前ほど重くする重み関数を使う。
    - 1 パスでソート不要。
    - 近似なので色の順序が正確でない。

## Weighted Blended OIT
<strong>順序を無視</strong>して 深度に応じた「重み」を付けた加重平均で合成する、近似手法です（McGuire と Bavoil、2013）。1 パスで描けレンダー ターゲット 2 枚だけなので軽く、ゲームで実用的です。

<!-- fig:wboit-layers:begin -->

<svg class="fig illust motion" data-fig="wboit-layers" viewBox="0 0 960 540" role="img"><rect x="0" y="0" width="960" height="540" rx="14" fill="#ffffff"/>
<defs><marker id="arr-wboit-layers" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="30" y="32" text-anchor="start" style="font-size:22px;font-weight:700;fill:#1f2937">WBOIT: 並べ替えずに、重みを付けて 1 回で混ぜる(半透明 3 枚)</text>
<text x="30" y="52" text-anchor="start" style="font-size:13px;font-weight:500;fill:#64748b">1 列 28 画素に赤・緑・青の半透明を重ねる。正解は「奥から順に混ぜた」結果</text>
<text x="60.0" y="98" text-anchor="start" style="font-size:13px;font-weight:700;fill:#64748b">半透明の 3 枚(深度 3 / 6 / 12)</text>
<g opacity="0"><animate attributeName="opacity" dur="19.5s" repeatCount="indefinite" keyTimes="0.0000;0.0511;0.0513;1.0000" values="0;0;1;1"/><rect x="110.0" y="106" width="375.0" height="22" fill="#ff4040" fill-opacity="0.5"/>
<text x="116.0" y="122" text-anchor="start" style="font-size:12px;font-weight:700;fill:#1f2937">赤 α=0.5 深度 3</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="19.5s" repeatCount="indefinite" keyTimes="0.0000;0.1126;0.1128;1.0000" values="0;0;1;1"/><rect x="260.0" y="132" width="375.0" height="22" fill="#33cc4c" fill-opacity="0.6"/>
<text x="266.0" y="148" text-anchor="start" style="font-size:12px;font-weight:700;fill:#1f2937">緑 α=0.6 深度 6</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="19.5s" repeatCount="indefinite" keyTimes="0.0000;0.1742;0.1744;1.0000" values="0;0;1;1"/><rect x="360.0" y="158" width="375.0" height="22" fill="#3366ff" fill-opacity="0.5"/>
<text x="366.0" y="174" text-anchor="start" style="font-size:12px;font-weight:700;fill:#1f2937">青 α=0.5 深度 12</text>
</g>
<text x="60.0" y="201" text-anchor="start" style="font-size:13px;font-weight:700;fill:#2ea043">正解(奥から順に混ぜる = 並べ替えが必要)</text>
<rect x="60.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2564" values="#e5e7eb;#f2f2f2"/></rect>
<rect x="85.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2626" values="#e5e7eb;#f2f2f2"/></rect>
<rect x="110.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2687" values="#e5e7eb;#f99999"/></rect>
<rect x="135.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2749" values="#e5e7eb;#f99999"/></rect>
<rect x="160.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2810" values="#e5e7eb;#f99999"/></rect>
<rect x="185.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2872" values="#e5e7eb;#f99999"/></rect>
<rect x="210.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2933" values="#e5e7eb;#f99999"/></rect>
<rect x="235.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.2995" values="#e5e7eb;#f99999"/></rect>
<rect x="260.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3056" values="#e5e7eb;#bf8e67"/></rect>
<rect x="285.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3118" values="#e5e7eb;#bf8e67"/></rect>
<rect x="310.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3179" values="#e5e7eb;#bf8e67"/></rect>
<rect x="335.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3241" values="#e5e7eb;#bf8e67"/></rect>
<rect x="360.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3303" values="#e5e7eb;#ac8069"/></rect>
<rect x="385.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3364" values="#e5e7eb;#ac8069"/></rect>
<rect x="410.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3426" values="#e5e7eb;#ac8069"/></rect>
<rect x="435.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3487" values="#e5e7eb;#ac8069"/></rect>
<rect x="460.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3549" values="#e5e7eb;#ac8069"/></rect>
<rect x="485.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3610" values="#e5e7eb;#59bf91"/></rect>
<rect x="510.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3672" values="#e5e7eb;#59bf91"/></rect>
<rect x="535.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3733" values="#e5e7eb;#59bf91"/></rect>
<rect x="560.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3795" values="#e5e7eb;#59bf91"/></rect>
<rect x="585.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3856" values="#e5e7eb;#59bf91"/></rect>
<rect x="610.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3918" values="#e5e7eb;#59bf91"/></rect>
<rect x="635.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.3979" values="#e5e7eb;#93acf9"/></rect>
<rect x="660.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4041" values="#e5e7eb;#93acf9"/></rect>
<rect x="685.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4103" values="#e5e7eb;#93acf9"/></rect>
<rect x="710.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4164" values="#e5e7eb;#93acf9"/></rect>
<rect x="735.0" y="206.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4226" values="#e5e7eb;#f2f2f2"/></rect>
<rect x="60.0" y="206" width="700.0" height="25.0" fill="none" stroke="#94a3b8" stroke-width="1.5"/>
<text x="60.0" y="257" text-anchor="start" style="font-size:13px;font-weight:700;fill:#e5484d">描いた順に混ぜる(並べ替えなし)</text>
<rect x="60.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4697" values="#e5e7eb;#f2f2f2"/></rect>
<rect x="85.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4759" values="#e5e7eb;#f2f2f2"/></rect>
<rect x="110.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4821" values="#e5e7eb;#f99999"/></rect>
<rect x="135.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4882" values="#e5e7eb;#f99999"/></rect>
<rect x="160.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.4944" values="#e5e7eb;#f99999"/></rect>
<rect x="185.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5005" values="#e5e7eb;#f99999"/></rect>
<rect x="210.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5067" values="#e5e7eb;#f99999"/></rect>
<rect x="235.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5128" values="#e5e7eb;#f99999"/></rect>
<rect x="260.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5190" values="#e5e7eb;#82b86b"/></rect>
<rect x="285.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5251" values="#e5e7eb;#82b86b"/></rect>
<rect x="310.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5313" values="#e5e7eb;#82b86b"/></rect>
<rect x="335.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5374" values="#e5e7eb;#82b86b"/></rect>
<rect x="360.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5436" values="#e5e7eb;#5b8fb5"/></rect>
<rect x="385.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5497" values="#e5e7eb;#5b8fb5"/></rect>
<rect x="410.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5559" values="#e5e7eb;#5b8fb5"/></rect>
<rect x="435.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5621" values="#e5e7eb;#5b8fb5"/></rect>
<rect x="460.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5682" values="#e5e7eb;#5b8fb5"/></rect>
<rect x="485.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5744" values="#e5e7eb;#59a1c7"/></rect>
<rect x="510.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5805" values="#e5e7eb;#59a1c7"/></rect>
<rect x="535.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5867" values="#e5e7eb;#59a1c7"/></rect>
<rect x="560.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5928" values="#e5e7eb;#59a1c7"/></rect>
<rect x="585.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.5990" values="#e5e7eb;#59a1c7"/></rect>
<rect x="610.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6051" values="#e5e7eb;#59a1c7"/></rect>
<rect x="635.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6113" values="#e5e7eb;#93acf9"/></rect>
<rect x="660.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6174" values="#e5e7eb;#93acf9"/></rect>
<rect x="685.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6236" values="#e5e7eb;#93acf9"/></rect>
<rect x="710.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6297" values="#e5e7eb;#93acf9"/></rect>
<rect x="735.0" y="262.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6359" values="#e5e7eb;#f2f2f2"/></rect>
<rect x="60.0" y="262" width="700.0" height="25.0" fill="none" stroke="#94a3b8" stroke-width="1.5"/>
<text x="60.0" y="313" text-anchor="start" style="font-size:13px;font-weight:700;fill:#2563eb">WBOIT(重み付き平均・並べ替えなし)</text>
<rect x="60.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6831" values="#e5e7eb;#f2f2f2"/></rect>
<rect x="85.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6892" values="#e5e7eb;#f2f2f2"/></rect>
<rect x="110.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6954" values="#e5e7eb;#f99999"/></rect>
<rect x="135.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7015" values="#e5e7eb;#f99999"/></rect>
<rect x="160.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7077" values="#e5e7eb;#f99999"/></rect>
<rect x="185.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7138" values="#e5e7eb;#f99999"/></rect>
<rect x="210.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7200" values="#e5e7eb;#f99999"/></rect>
<rect x="235.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7262" values="#e5e7eb;#f99999"/></rect>
<rect x="260.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7323" values="#e5e7eb;#d77d66"/></rect>
<rect x="285.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7385" values="#e5e7eb;#d77d66"/></rect>
<rect x="310.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7446" values="#e5e7eb;#d77d66"/></rect>
<rect x="335.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7508" values="#e5e7eb;#d77d66"/></rect>
<rect x="360.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7569" values="#e5e7eb;#cd6f5c"/></rect>
<rect x="385.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7631" values="#e5e7eb;#cd6f5c"/></rect>
<rect x="410.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7692" values="#e5e7eb;#cd6f5c"/></rect>
<rect x="435.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7754" values="#e5e7eb;#cd6f5c"/></rect>
<rect x="460.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7815" values="#e5e7eb;#cd6f5c"/></rect>
<rect x="485.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7877" values="#e5e7eb;#59c686"/></rect>
<rect x="510.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7938" values="#e5e7eb;#59c686"/></rect>
<rect x="535.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8000" values="#e5e7eb;#59c686"/></rect>
<rect x="560.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8062" values="#e5e7eb;#59c686"/></rect>
<rect x="585.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8123" values="#e5e7eb;#59c686"/></rect>
<rect x="610.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8185" values="#e5e7eb;#59c686"/></rect>
<rect x="635.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8246" values="#e5e7eb;#93acf9"/></rect>
<rect x="660.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8308" values="#e5e7eb;#93acf9"/></rect>
<rect x="685.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8369" values="#e5e7eb;#93acf9"/></rect>
<rect x="710.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8431" values="#e5e7eb;#93acf9"/></rect>
<rect x="735.0" y="318.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8492" values="#e5e7eb;#f2f2f2"/></rect>
<rect x="60.0" y="318" width="700.0" height="25.0" fill="none" stroke="#94a3b8" stroke-width="1.5"/>
<text x="60.0" y="380" text-anchor="start" style="font-size:13px;font-weight:700;fill:#64748b">WBOIT が 1 回の描画で貯める 2 つの値</text>
<rect x="60.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6831" values="#e5e7eb;#f1f5f9"/></rect>
<rect x="85.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6892" values="#e5e7eb;#f1f5f9"/></rect>
<rect x="110.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6954" values="#e5e7eb;#9b6cf0"/></rect>
<rect x="135.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7015" values="#e5e7eb;#9b6cf0"/></rect>
<rect x="160.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7077" values="#e5e7eb;#9b6cf0"/></rect>
<rect x="185.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7138" values="#e5e7eb;#9b6cf0"/></rect>
<rect x="210.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7200" values="#e5e7eb;#9b6cf0"/></rect>
<rect x="235.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7262" values="#e5e7eb;#9b6cf0"/></rect>
<rect x="260.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7323" values="#e5e7eb;#8143ee"/></rect>
<rect x="285.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7385" values="#e5e7eb;#8143ee"/></rect>
<rect x="310.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7446" values="#e5e7eb;#8143ee"/></rect>
<rect x="335.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7508" values="#e5e7eb;#8143ee"/></rect>
<rect x="360.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7569" values="#e5e7eb;#7c3aed"/></rect>
<rect x="385.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7631" values="#e5e7eb;#7c3aed"/></rect>
<rect x="410.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7692" values="#e5e7eb;#7c3aed"/></rect>
<rect x="435.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7754" values="#e5e7eb;#7c3aed"/></rect>
<rect x="460.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7815" values="#e5e7eb;#7c3aed"/></rect>
<rect x="485.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7877" values="#e5e7eb;#d2c3f6"/></rect>
<rect x="510.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7938" values="#e5e7eb;#d2c3f6"/></rect>
<rect x="535.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8000" values="#e5e7eb;#d2c3f6"/></rect>
<rect x="560.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8062" values="#e5e7eb;#d2c3f6"/></rect>
<rect x="585.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8123" values="#e5e7eb;#d2c3f6"/></rect>
<rect x="610.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8185" values="#e5e7eb;#d2c3f6"/></rect>
<rect x="635.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8246" values="#e5e7eb;#ececf8"/></rect>
<rect x="660.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8308" values="#e5e7eb;#ececf8"/></rect>
<rect x="685.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8369" values="#e5e7eb;#ececf8"/></rect>
<rect x="710.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8431" values="#e5e7eb;#ececf8"/></rect>
<rect x="735.0" y="388.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8492" values="#e5e7eb;#f1f5f9"/></rect>
<rect x="60.0" y="388" width="700.0" height="25.0" fill="none" stroke="#94a3b8" stroke-width="1.5"/>
<rect x="60.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6831" values="#e5e7eb;#f1f5f9"/></rect>
<rect x="85.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6892" values="#e5e7eb;#f1f5f9"/></rect>
<rect x="110.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.6954" values="#e5e7eb;#80cdf1"/></rect>
<rect x="135.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7015" values="#e5e7eb;#80cdf1"/></rect>
<rect x="160.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7077" values="#e5e7eb;#80cdf1"/></rect>
<rect x="185.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7138" values="#e5e7eb;#80cdf1"/></rect>
<rect x="210.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7200" values="#e5e7eb;#80cdf1"/></rect>
<rect x="235.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7262" values="#e5e7eb;#80cdf1"/></rect>
<rect x="260.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7323" values="#e5e7eb;#3bb5ec"/></rect>
<rect x="285.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7385" values="#e5e7eb;#3bb5ec"/></rect>
<rect x="310.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7446" values="#e5e7eb;#3bb5ec"/></rect>
<rect x="335.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7508" values="#e5e7eb;#3bb5ec"/></rect>
<rect x="360.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7569" values="#e5e7eb;#25adeb"/></rect>
<rect x="385.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7631" values="#e5e7eb;#25adeb"/></rect>
<rect x="410.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7692" values="#e5e7eb;#25adeb"/></rect>
<rect x="435.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7754" values="#e5e7eb;#25adeb"/></rect>
<rect x="460.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7815" values="#e5e7eb;#25adeb"/></rect>
<rect x="485.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7877" values="#e5e7eb;#3bb5ec"/></rect>
<rect x="510.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.7938" values="#e5e7eb;#3bb5ec"/></rect>
<rect x="535.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8000" values="#e5e7eb;#3bb5ec"/></rect>
<rect x="560.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8062" values="#e5e7eb;#3bb5ec"/></rect>
<rect x="585.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8123" values="#e5e7eb;#3bb5ec"/></rect>
<rect x="610.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8185" values="#e5e7eb;#3bb5ec"/></rect>
<rect x="635.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8246" values="#e5e7eb;#80cdf1"/></rect>
<rect x="660.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8308" values="#e5e7eb;#80cdf1"/></rect>
<rect x="685.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8369" values="#e5e7eb;#80cdf1"/></rect>
<rect x="710.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8431" values="#e5e7eb;#80cdf1"/></rect>
<rect x="735.0" y="414.0" width="25.3" height="25.3" fill="#e5e7eb"><animate attributeName="fill" dur="19.5s" repeatCount="indefinite" calcMode="discrete" keyTimes="0.0000;0.8492" values="#e5e7eb;#f1f5f9"/></rect>
<rect x="60.0" y="414" width="700.0" height="25.0" fill="none" stroke="#94a3b8" stroke-width="1.5"/>
<text x="768.0" y="403" text-anchor="start" style="font-size:11px;font-weight:500;fill:#7c3aed">合計(α×重み)</text>
<text x="768.0" y="429" text-anchor="start" style="font-size:11px;font-weight:500;fill:#0ea5e9">1 − 透過率</text>
<g opacity="0"><animate attributeName="opacity" dur="19.5s" repeatCount="indefinite" keyTimes="0.0000;0.8962;0.8964;1.0000" values="0;0;1;1"/><rect x="60" y="450" width="840" height="62" rx="12" fill="#eff6ff" stroke="#2563eb" stroke-width="2.5"/>
<text x="76" y="474" text-anchor="start" style="font-size:15px;font-weight:700;fill:#1e3a8a">正解とのずれ(平均): 描いた順 0.084 / WBOIT 0.027</text>
<text x="76" y="498" text-anchor="start" style="font-size:13px;font-weight:700;fill:#64748b">WBOIT は、手前ほど重みを大きくして平均する。並べ替えなしの 1 パスで、順序を近似する</text>
</g>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">半透明は、混ぜる順番で色が変わる<animate attributeName="opacity" dur="19.5s" repeatCount="indefinite" keyTimes="0.0000;0.0511;0.0513;1.0000" values="1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">3 枚が重なる(描いた順 = 手前から)<animate attributeName="opacity" dur="19.5s" repeatCount="indefinite" keyTimes="0.0000;0.0511;0.0513;0.2562;0.2564;1.0000" values="0;0;1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">正解: 奥から順に混ぜる。事前の並べ替えが必要<animate attributeName="opacity" dur="19.5s" repeatCount="indefinite" keyTimes="0.0000;0.2562;0.2564;0.4695;0.4697;1.0000" values="0;0;1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">描いた順にそのまま混ぜると、順序が逆なので色が違う<animate attributeName="opacity" dur="19.5s" repeatCount="indefinite" keyTimes="0.0000;0.4695;0.4697;0.6829;0.6831;1.0000" values="0;0;1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">WBOIT: 重み付き平均と、透過率の積を貯めて、最後に合成<animate attributeName="opacity" dur="19.5s" repeatCount="indefinite" keyTimes="0.0000;0.6829;0.6831;0.8962;0.8964;1.0000" values="0;0;1;1;0;0"/></text>
<text x="30" y="534" text-anchor="start" style="font-size:14px;font-weight:500;fill:#64748b" opacity="0">完全には一致しないが、並べ替えなしで、かなり近い<animate attributeName="opacity" dur="19.5s" repeatCount="indefinite" keyTimes="0.0000;0.8962;0.8964;1.0000;1.0000" values="0;0;1;1;0"/></text>
</svg>

<!-- fig:wboit-layers:end -->

### 考え方

手前の物ほど重みを大きくして、平均します。順序を知らなくても「手前らしさ」を深度から推定して、近似的な順序づけを得ます。

$$
C = \frac{\sum_i C_i \alpha_i w_i}{\sum_i \alpha_i w_i}, \qquad \alpha_{\text{total}} = 1 - \prod_i (1 - \alpha_i)
$$

式の記号は、次のとおりです。

- $C_i$, $\alpha_i$: 層 $i$ の色と不透明度です。ソートしないので、$i$ の順序に意味はありません。
- $w_i$: 層 $i$ の重みです。深度が小さい（手前）ほど大きくなります。全部同じ値なら、$\alpha$ だけで重みづけた平均になります。
- $\sum_i C_i \alpha_i w_i$: 重み付きの色の合計（アキュムレーション）です。
- $\sum_i \alpha_i w_i$: 重みの合計です。割り算で、合計が 1 になるように正規化します。
- $\prod_i (1 - \alpha_i)$: 全層の透過率の積で、リビール（背景の見える割合）と呼びます。全部が透明なら 1、1 層でも不透明なら 0 です。
- $\alpha_{\text{total}}$: 重ねた結果の不透明度です。積は順序によらないので、この値は正確です。

読み方は、「色 ＝ 手前ほど重い重みづけの平均色、不透明度 ＝ 1 − 全層の透過率の積」です。色だけが近似で、不透明度は、足し算の順序に依存しない積なので、正確に求められます。

正確なアルファ合成は順序に依存しますが、積と和は順序を入れ替えても変わりません。そこで、順序の情報を、重み $w_i$（深度から推定した「手前らしさ」）に置き換えます。

数字で追います。赤 $(1,0,0)$ が手前、青 $(0,0,1)$ が奥で、ともに $\alpha = 0.5$ とします。重みを $w_{\text{赤}} = 2$、$w_{\text{青}} = 1$ にすると、分子は $(1,0,0) + (0,0,0.5) = (1, 0, 0.5)$、分母は $1 + 0.5 = 1.5$ で、$C = (0.667, 0, 0.333)$ です。$\alpha_{\text{total}} = 1 - 0.5 \times 0.5 = 0.75$ です。正確な合成は $(0.5, 0, 0.25)$ を $0.75$ で割った $(0.667, 0, 0.333)$ で、この重みなら一致します。重みが等しい（$w = 1$）なら $C = (0.5, 0, 0.5)$ になり、手前の赤が強く出ません。重みの付け方が、そのまま近似の質になります。

原典は McGuire と Bavoil の "Weighted Blended Order-Independent Transparency"（Journal of Computer Graphics Techniques、2013）です。

### 2 枚のレンダー ターゲット

2 枚のレンダー ターゲットを使います。アキュムレーションは `R16G16B16A16_FLOAT` で、`(Cᵢ·αᵢ·wᵢ, αᵢ·wᵢ)` を加算します（ブレンドは ONE / ONE）。リビールは `R8_UNORM` で `αᵢ` を透過率として乗算します（ブレンドは ZERO / INV_SRC_COLOR で、`(1 − αᵢ)` を掛けます）。

```hlsl
struct PsOutput {
  float4 accumulation : SV_Target0;
  float reveal : SV_Target1;
};

PsOutput PSWeighted(VsOutput input) {
  float4 color = Shade(input);
  float z = input.position.z;
  float weight = max(min(1.0, max(max(color.r, color.g), color.b) * color.a), color.a) *
                 clamp(0.03 / (1e-5 + pow(z / 200.0, 4.0)), 1e-2, 3e3);

  PsOutput output;
  output.accumulation = float4(color.rgb * color.a, color.a) * weight;
  output.reveal = color.a;
  return output;
}
```

出力のコードの要点です。`weight` は McGuire らの深度に基づく重み関数で手前（z 小）ほど大きくなります。`output.accumulation` は `(RGB·α·w, α·w)` で加算ブレンドで累積します。`output.reveal` は `α` で乗算ブレンドにより `(1 − α)` の積が残ります。

### 合成

```hlsl
float4 PSComposite(VsOutput input) : SV_Target {
  float4 accum = accumulation_texture.Load(int3(input.position.xy, 0));
  float reveal = reveal_texture.Load(int3(input.position.xy, 0)).r;
  if (reveal >= 0.999) discard;
  float3 average_color = accum.rgb / max(accum.a, 1e-5);
  return float4(average_color, 1.0 - reveal);
}
```

合成のコードの要点です。`reveal`（背景の見える割合）が 1 なら半透明が何もないので描かずに捨てます。`average_color` は重み付き平均の色です。出力アルファ `1 − reveal` は半透明全体の不透明度で、通常のアルファ ブレンドで背景に重ねます。

WBOIT の利点は 1 パスで軽いこと（2 枚の RT）、ソート不要なことパーティクル・草・髪などの大量の重なりに強いことです。欠点は近似であること（同じ色の層が多いと順序が反映されません）、色が違う層の重なりで順序が違って見えること（手前の赤と奥の青が混ざって見える）、重み関数の調整が必要なこと（シーンの深度範囲に合わせます）です。

## 考え方：順序の近似

<strong>WBOIT</strong>（Weighted Blended OIT、McGuire と Bavoil、2013）は ソートも複数パスもリストも使わず 1 パスで順序の影響を近似する方法です。

通常のアルファ ブレンドは 順序に依存します。そこで、各フラグメントに重みを付けた平均を取ります。重みは手前ほど大きくします。順序に依存しない計算（足し算）だけで手前がより強く、見える結果を近似的に作ります。

## 式

各フラグメント $i$（色 $C_i$、アルファ $\alpha_i$、深度 $z_i$）に <strong>重み $w_i$</strong> を付けます。

$$
\begin{aligned}
\text{累積色} &= \sum_i C_i\,\alpha_i\,w_i && \text{加算ブレンドで足せる} \\
\text{累積重み} &= \sum_i \alpha_i\,w_i && \text{加算ブレンドで足せる} \\
\text{透過度} &= \prod_i (1 - \alpha_i) && \text{乗算ブレンドで掛けられる（reveal）} \\
\text{合成色} &= \frac{\text{累積色}}{\text{累積重み}} && \text{重みつき平均の色} \\
\text{最終} &= \text{合成色} \times (1 - \text{透過度}) + \text{背景} \times \text{透過度}
\end{aligned}
$$

- 累積色 / 累積重み: 半透明全体の平均的な色（手前ほど重みが大きい）です。累積重みが 0（半透明が何もない）のときは、割り算が発散するので、コードは先に捨てます。
- 透過度（reveal）: すべての層を通過して背景に届く光の割合。$\prod(1-\alpha_i)$ です。1 なら半透明が何もなく、0 なら背景が見えません。
- 最終色: 半透明全体の色を $1 - \text{透過度}$ の割合で背景に重ねる

数字で追います。背景が白 $(1,1,1)$ で、前の節の 2 層（赤 $\alpha=0.5$ $w=2$、青 $\alpha=0.5$ $w=1$）なら、合成色は $(0.667, 0, 0.333)$、透過度は $0.5 \times 0.5 = 0.25$ です。最終は $(0.667,0,0.333) \times 0.75 + (1,1,1) \times 0.25 = (0.75, 0.25, 0.5)$ です。

足し算と掛け算だけなので順序に依存しません。加算ブレンドと乗算ブレンドの組み合わせで 1 パスで実現できます。

## 2 つのレンダー ターゲット

| ターゲット | 形式 | 内容 | ブレンド |
| --- | --- | --- | --- |
| 0：累積（accum） | `R16G16B16A16_FLOAT` | `rgb` = 累積色、`a` = 累積重み | 加算（`ONE`、`ONE`） |
| 1：透過度（reveal） | `R8_UNORM`（または `R16_FLOAT`） | `Π(1 − α)` | 乗算（`ZERO`、`INV_SRC_COLOR`） |

```cpp
// WBOIT の、ブレンド ステート。2 つのレンダー ターゲットに別のブレンドを使う。
D3D11_BLEND_DESC blend = {};
blend.IndependentBlendEnable = TRUE;
```

WBOIT は 2 枚のレンダー ターゲットに別々のブレンドを使います。ターゲットごとに設定を変えるので `IndependentBlendEnable` を有効にします。

```cpp
// ターゲット 0: 累積（加算）
D3D11_RENDER_TARGET_BLEND_DESC& accum = blend.RenderTarget[0];
accum.BlendEnable = TRUE;
accum.SrcBlend = D3D11_BLEND_ONE;       accum.DestBlend = D3D11_BLEND_ONE;
accum.BlendOp = D3D11_BLEND_OP_ADD;
accum.SrcBlendAlpha = D3D11_BLEND_ONE;  accum.DestBlendAlpha = D3D11_BLEND_ONE;
accum.BlendOpAlpha = D3D11_BLEND_OP_ADD;
accum.RenderTargetWriteMask = D3D11_COLOR_WRITE_ENABLE_ALL;
```

ターゲット 0 は累積（加算）です。色に重みを掛けた値を足し込むだけなので、描画の順序に依存しません。

```cpp
// ターゲット 1: 透過度（乗算）。出力した値 α が、(1 − α) として、掛けられる。
D3D11_RENDER_TARGET_BLEND_DESC& reveal = blend.RenderTarget[1];
reveal.BlendEnable = TRUE;
reveal.SrcBlend = D3D11_BLEND_ZERO;     reveal.DestBlend = D3D11_BLEND_INV_SRC_COLOR;
reveal.BlendOp = D3D11_BLEND_OP_ADD;
reveal.SrcBlendAlpha = D3D11_BLEND_ZERO; reveal.DestBlendAlpha = D3D11_BLEND_INV_SRC_ALPHA;
reveal.BlendOpAlpha = D3D11_BLEND_OP_ADD;
reveal.RenderTargetWriteMask = D3D11_COLOR_WRITE_ENABLE_RED;
```

ターゲット 1 は透過度の積です。各フラグメントが出力した `α` が、`(1 − α)` として掛かり最後に残る透過度が貯まります。

```cpp
device->CreateBlendState(&blend, &wboit_blend);
// ターゲット 0 は 0 で、ターゲット 1 は 1（reveal の初期値 = 透過度 1）で、クリアしておく。
```

## 半透明のピクセル シェーダー

```hlsl
struct WboitOut {
  float4 accum : SV_Target0;
  float reveal : SV_Target1;
};

WboitOut main(PSInput input) {
  float4 color = ShadeFragment(input);        // 通常のライティング。color.a は、アルファ
  float z = input.position.z;                  // 0（近い）〜 1（遠い）

  // 重み関数: 手前ほど大きく、アルファが大きいほど大きい。論文の候補の 1 つ。
  float weight = max(min(1.0, max(max(color.r, color.g), color.b) * color.a), color.a)
               * clamp(0.03 / (1e-5 + pow(z / 200.0, 4.0)), 1e-2, 3e3);

  WboitOut o;
  o.accum = float4(color.rgb * color.a, color.a) * weight;     // 累積色（α 乗算済み）と、累積重み（α）に重みを掛ける
  o.reveal = color.a;                                            // 乗算ブレンドの、(1 − α) 用
  return o;
}
```

重みは <strong>深度 `z`</strong>（遠いほど小さい）と色・アルファで決まります。論文には複数の候補が載っています。場面の深度の範囲（近い面、遠い面）に合わせて調整が必要です。

## 合成パス

全画面のピクセル シェーダーで、<strong>累積と透過度から最終色</strong>を作って、背景に重ねます。

```hlsl
Texture2D<float4> g_accum : register(t0);
Texture2D<float> g_reveal : register(t1);

float4 main(float4 pos : SV_Position) : SV_Target {
  int3 p = int3(pos.xy, 0);
  float reveal = g_reveal.Load(p);                    // 透過度（1 = 何も描かれていない）
  if (reveal >= 1.0) discard;                         // 半透明が何もない画素

  float4 accum = g_accum.Load(p);
  // 極端に大きい値（オーバーフロー）の対策
  if (isinf(accum.a)) accum.a = max(max(accum.r, accum.g), accum.b);
  float3 average_color = accum.rgb / max(accum.a, 1e-5);       // 重みつき平均の色

  // 出力: 色 = 平均色、アルファ = 1 − 透過度。通常のアルファ ブレンド（SRC_ALPHA, INV_SRC_ALPHA）で、背景に重ねる。
  return float4(average_color, 1.0 - reveal);
}
```

## 長所と短所

- 長所: 1 パス。ソート不要。メモリ、帯域が小さい（2 枚のターゲット）
- 長所: 実装が簡単。ブレンド ステートだけで実現
- 長所: 多くの層（煙、葉）が重なってもコストが変わらない
- 短所: 近似。色が正しくないことがある（特に色が大きく違う層が重なるとき）
- 短所: 手前の不透明に近い物が奥の物よりうっすらに見えることがある
- 短所: 重み関数の調整が場面ごとに必要
- 短所: アルファが大きい（不透明に近い）物の前後関係は不正確

### どんな時にうまくいく / 悪いか

- 煙・霧・パーティクル（同じような色が重なる）: よく合う
- ガラス（色が違う層が重なる）: 前後が混ざる（赤が手前、青が奥のはずが紫になる）
- 髪の毛: 近い色が重なるので、まずまず
- 不透明に近い半透明（アルファ 0.9）: 悪い（手前がちゃんと手前に見えない）

## 改良版

- 色の補正: 論文の後続で色のずれを減らす工夫が提案されている
- 屈折: WBOIT の画面のコピーを使い背景の屈折を扱う
- ハイブリッド: 手前の数層だけ正確に（PPLL、デプス ピーリング）、残りを WBOIT で近似（[Hybrid Approaches and Choosing](hybrid.md)）

## よくあるミス

??? failure "半透明の重なりの色が不自然"
    <strong>重み関数を調整</strong>する、または PPLLにする。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 重み付き平均で近似
    - [x] 軽くて実用的

## 参考

- McGuire, Bavoil, "Weighted Blended Order-Independent Transparency", Journal of Computer Graphics Techniques, Vol. 2, No. 2, 2013
- Wyman, "Exploring and Expanding the Continuum of OIT Algorithms", High-Performance Graphics 2016
- Microsoft Learn, "D3D11_RENDER_TARGET_BLEND_DESC"（`SrcBlend`、`DestBlend`、`BlendOp`）
- Münstermann, Krumpen, Klein, Peters, "Moment-Based Order-Independent Transparency", High-Performance Graphics 2018

## 関連ページ

- [OIT](index.md)
- [PPLL](ppll.md)
- [Hybrid Approaches and Choosing](hybrid.md)
