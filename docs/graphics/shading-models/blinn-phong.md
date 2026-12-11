---
title: Blinn-Phong
tags:
  - 描画
---

# Blinn-Phong

[Phong](phong.md) の鏡面反射は毎ピクセル `reflect` で $\mathbf{R}$ を作り、$\mathbf{V}$ との cos を測ります。式は単純ですが困ることが 2 つあります。1 つは$\mathbf{R}\cdot\mathbf{V}$ が負になる角度（$\varphi\ge 90^\circ$）で、ハイライトが打ち切られることです。もう 1 つは$\mathbf{L}$ と $\mathbf{V}$ が両方とも固定（光もカメラも遠い）のとき、ピクセルが変わっても同じ値になるはずの量を使い回せないことです。Blinn が 1977 年の論文で整理した形は、$\mathbf{R}$ の代わりに$\mathbf{L}$ と $\mathbf{V}$ のちょうど真ん中を向くハーフベクトル $\mathbf{H}$ を使い、法線 $\mathbf{N}$ との cos を測ります。これが Blinn-Phong で、固定機能パイプラインの時代から、ゲームの標準のツヤの式になりました。

!!! tip "ポイント"
    - $\mathbf{H}=\mathrm{normalize}(\mathbf{L}+\mathbf{V})$ を作り、$(\mathbf{N}\cdot\mathbf{H})^n$ を鏡面にします。`reflect` は要りません。
    - 入射面の中では$\mathbf{R}$ と $\mathbf{V}$ の角度 $\varphi$ は、$\mathbf{N}$ と $\mathbf{H}$ の角度 $\alpha$ の 2 倍です。同じ指数なら Blinn-Phong のハイライトは Phong より広くなります。
    - Phong と同じ幅にしたいなら指数を約 4 倍にします（筆者の導出で、資料には書かれていません）。
    - 光と視線が浅い角度のとき Phong は $\mathbf{R}\cdot\mathbf{V}$ が負になって切れます。Blinn-Phong は切れずに緩やかに弱まります。
    - 法線のまわりに視線を振ると、Blinn-Phong のハイライトは、Phong より細くなります。浅い光ほど差が大きくなります。
    - $\mathbf{N}\cdot\mathbf{L}\le 0$ の打ち切り、エネルギー保存をしないことは Phong と同じです。

## 反射ベクトルをやめてハーフベクトルを使う

Phong の式は$\mathbf{R}$（光が鏡で跳ね返った向き）と $\mathbf{V}$ の一致を見ていました。同じことを逆の側から言い換えられます。光が $\mathbf{L}$ から来て、カメラが $\mathbf{V}$ にあるとき鏡の面がカメラへ光を送るには、面の法線が$\mathbf{L}$ と $\mathbf{V}$ のちょうど真ん中を向いている必要があります。この「真ん中の向き」が $\mathbf{H}$（ハーフベクトル）です。実際の法線 $\mathbf{N}$ が $\mathbf{H}$ に近いほど、ハイライトが強くなります。

<svg class="fig flow" viewBox="0 0 760 270" role="img" aria-label="Blinn-Phong のベクトル：H は L と V の真ん中"><defs><marker id="blb" markerUnits="userSpaceOnUse" markerWidth="11" markerHeight="11" refX="10" refY="5.5" orient="auto"><path d="M0,0 L11,5.5 L0,11 z" fill="currentColor"/></marker></defs><text x="14.0" y="22.0" text-anchor="start" class="fig-title">Blinn-Phong のベクトル：H は L と V のちょうど真ん中</text><line x1="40" y1="215" x2="560" y2="215" stroke="currentColor" stroke-width="3"/><line x1="300" y1="215" x2="300.0" y2="65.0" stroke="currentColor" stroke-width="2.5" marker-end="url(#blb)"/><line x1="300" y1="215" x2="217.5" y2="72.1" stroke="#4c8bf5" stroke-width="2.5" marker-end="url(#blb)"/><line x1="300" y1="215" x2="356.4" y2="60.0" stroke="#2ea043" stroke-width="2.5" marker-end="url(#blb)"/><line x1="300" y1="215" x2="286.9" y2="65.6" stroke="#e5a828" stroke-width="2.5" marker-end="url(#blb)"/><line x1="300" y1="215" x2="375.0" y2="85.1" stroke="#e5484d" stroke-width="2.5" stroke-dasharray="6 4" marker-end="url(#blb)"/><text x="308.0" y="63.0" text-anchor="start">N</text><text x="209.5" y="66.1" text-anchor="end">L</text><text x="366.4" y="58.0" text-anchor="start">V</text><text x="272.9" y="57.6" text-anchor="end" style="fill:#e5a828;font-weight:700">H</text><text x="385.0" y="81.1" text-anchor="start">R</text><path d="M 291.3 115.4 A 100 100 0 0 1 300.0 115.0" fill="none" stroke="#e5a828" stroke-width="1.5"/><text x="296.0" y="107.0" text-anchor="start" style="fill:#e5a828">α</text><path d="M 342.8 97.5 A 125 125 0 0 1 362.5 106.7" fill="none" stroke="#e5484d" stroke-width="1.5"/><text x="378.0" y="81.0" text-anchor="start" style="fill:#e5484d">φ</text><text x="450.0" y="60.0" text-anchor="start" style="font-size:13px;font-weight:600">H = normalize(L + V)</text><text x="450.0" y="82.0" text-anchor="start" style="font-size:13px">α = 5°（N と H）</text><text x="450.0" y="104.0" text-anchor="start" style="font-size:13px">φ = 10°（R と V）</text><text x="450.0" y="126.0" text-anchor="start" style="font-size:13px;font-weight:600">入射面の中では φ = 2α</text><text x="40.0" y="252.0" text-anchor="start" style="font-size:12px">（φ は、鏡のように反射した光 R と、カメラの向き V の、ずれの角度）</text></svg>

Blinn の論文はこの向きを $\mathbf{H}$ と名付けて、「最大のハイライトの向き」と書いています。そして、Phong のモデルを$\mathbf{N}\cdot\mathbf{H}$ を累乗する形で紹介しています（式は OCR で崩れていますが、「$\mathbf{N}$ と $\mathbf{H}$ の角度の cos を、ある累乗にする」という文章は読めます）。Phong 自身の 1975 年の論文は、$\mathbf{R}$ と視線の角度の cos を使っていたので、2 つは違う式です。このページでは$\mathbf{H}$ を使う形を Blinn-Phong と呼びます。この呼び名は読んだ 2 つの論文には出てきません。

## 式

$$
\mathbf{H} = \frac{\mathbf{L}+\mathbf{V}}{\lVert \mathbf{L}+\mathbf{V}\rVert}, \qquad
I = k_a + k_d\,\max(0,\ \mathbf{N}\cdot\mathbf{L}) + k_s\,\max(0,\ \mathbf{N}\cdot\mathbf{H})^{\,n'}
$$

記号は [Phong](phong.md#式) と同じで、違いは 2 つです。

- $\mathbf{H}$: ハーフベクトルです。$\mathbf{L}$ と $\mathbf{V}$ は長さ 1 なので、足したベクトルは 2 つの真ん中を向きます。長さは $2\cos(\text{L と V の角度の半分})$ なので、1 になるように割ります（$\lVert\cdot\rVert$ は長さ）。$\mathbf{L}$ と $\mathbf{V}$ が真逆だと足すと 0 になり、割り算ができません（ゼロ除算）。点が面の上にありカメラも光源も面の上側にあれば、この状況は起きません。
- $n'$: Blinn-Phong の光沢度です。Phong の $n$ と同じ値を入れると、広いハイライトになります。次の節で同じ見た目にするための換算を見ます。

読み方は「Phong の鏡面の項の $\mathbf{R}\cdot\mathbf{V}$ を、$\mathbf{N}\cdot\mathbf{H}$ に取り替えたもの」です。足しているものと環境光・拡散の項は変わりません。

なぜ $\mathbf{N}$ と $\mathbf{H}$ を比べるのでしょうか。表面が小さな鏡（マイクロファセット）の集まりだと考えます。カメラに光が届くのは$\mathbf{L}$ を $\mathbf{V}$ へ反射する向きの鏡、つまり法線が $\mathbf{H}$ を向いた鏡だけです。平均の法線 $\mathbf{N}$ が $\mathbf{H}$ に近いほど、$\mathbf{H}$ を向いた小さな鏡が多いので、明るくなります。Blinn の論文も鏡面を$\mathbf{H}$ の向きを向いたファセットの数（分布 $D$）から説明しています。Phong が $\mathbf{R}$ を使う考え方は、この分布を光の反射の向きを基準に測っているのと同じです。

### 数値で追う

[Phong](phong.md) と同じ配置を使います。$\mathbf{N}=(0,1,0)$、$\mathbf{L}$ は法線から $30^\circ$、$\mathbf{V}$ は反対側へ $20^\circ$ です。

$\mathbf{L}+\mathbf{V}=(0.5-0.342,\ 0.866+0.940,\ 0)=(0.158,\ 1.806,\ 0)$ で、長さは $1.813$ です。割ると $\mathbf{H}=(0.087,\ 0.996,\ 0)$ になります。法線から $5^\circ$ のところで、$30^\circ$ と $-20^\circ$ の真ん中です。

$\mathbf{N}\cdot\mathbf{H}=\cos 5^\circ=0.9962$ です。$n'=32$ なら $0.9962^{32}=0.885$ で、Phong の $n=32$ での $0.613$ よりずっと明るくなります。$n'=128$ にすると $0.614$ で、Phong の $0.613$ にそろいます（C++ で計算して確かめました）。

## Phong と同じ見た目にするための指数の換算 {#exponent}

入射面（$\mathbf{N}$、$\mathbf{L}$、$\mathbf{V}$ が同じ平面にある場合）の中では、$\mathbf{R}$ と $\mathbf{V}$ の角度 $\varphi$ は、$\mathbf{N}$ と $\mathbf{H}$ の角度 $\alpha$ の 2 倍です。$\mathbf{R}$ は $\mathbf{L}$ を $\mathbf{N}$ のまわりに折り返した向きで、$\mathbf{H}$ は $\mathbf{L}$ と $\mathbf{V}$ の中間です。$\mathbf{N}$ から $\mathbf{L}$ までの角度を $\theta_L$、$\mathbf{V}$ までの角度を（反対側へ）$\theta_V$ とすると、$\mathbf{R}$ は反対側へ $\theta_L$ の位置にあるので、$\varphi=\theta_L-\theta_V$ です。一方、$\mathbf{H}$ は $\tfrac{\theta_L-\theta_V}{2}$ の位置にあるので、$\alpha=\varphi/2$ です。前の例では$\varphi=10^\circ$、$\alpha=5^\circ$ でした。

<svg class="fig flow" viewBox="0 0 760 296" role="img" aria-label="Phong と Blinn-Phong の強度曲線"><text x="14.0" y="22.0" text-anchor="start" class="fig-title">同じ n だと Blinn-Phong は広い。n を 4 倍にすると Phong に重なる</text><line x1="70" y1="230" x2="590" y2="230" stroke="currentColor" stroke-width="1.5"/><line x1="70" y1="50" x2="70" y2="230" stroke="currentColor" stroke-width="1.5"/><line x1="70" y1="230" x2="590" y2="230" stroke="currentColor" stroke-opacity="0.2"/><text x="62.0" y="234.0" text-anchor="end" style="font-size:12px">0</text><line x1="70" y1="140.0" x2="590" y2="140.0" stroke="currentColor" stroke-opacity="0.2"/><text x="62.0" y="144.0" text-anchor="end" style="font-size:12px">0.5</text><line x1="70" y1="50" x2="590" y2="50" stroke="currentColor" stroke-opacity="0.2"/><text x="62.0" y="54.0" text-anchor="end" style="font-size:12px">1</text><text x="70.0" y="248.0" text-anchor="middle" style="font-size:12px">0°</text><text x="156.7" y="248.0" text-anchor="middle" style="font-size:12px">10°</text><text x="243.3" y="248.0" text-anchor="middle" style="font-size:12px">20°</text><text x="330.0" y="248.0" text-anchor="middle" style="font-size:12px">30°</text><text x="416.7" y="248.0" text-anchor="middle" style="font-size:12px">40°</text><text x="503.3" y="248.0" text-anchor="middle" style="font-size:12px">50°</text><text x="590.0" y="248.0" text-anchor="middle" style="font-size:12px">60°</text><text x="590.0" y="266.0" text-anchor="end" style="font-size:12px">φ（R と V のなす角）</text><polyline points="70.0,50.0 72.9,50.1 75.8,50.4 78.7,50.9 81.6,51.6 84.4,52.4 87.3,53.5 90.2,54.7 93.1,56.1 96.0,57.7 98.9,59.5 101.8,61.4 104.7,63.5 107.6,65.8 110.4,68.1 113.3,70.7 116.2,73.3 119.1,76.1 122.0,79.0 124.9,82.0 127.8,85.1 130.7,88.3 133.6,91.6 136.4,95.0 139.3,98.4 142.2,101.8 145.1,105.4 148.0,108.9 150.9,112.5 153.8,116.1 156.7,119.7 159.6,123.3 162.4,127.0 165.3,130.6 168.2,134.1 171.1,137.7 174.0,141.2 176.9,144.7 179.8,148.2 182.7,151.6 185.6,154.9 188.4,158.2 191.3,161.4 194.2,164.6 197.1,167.6 200.0,170.6 202.9,173.6 205.8,176.4 208.7,179.2 211.6,181.8 214.4,184.4 217.3,186.9 220.2,189.3 223.1,191.6 226.0,193.9 228.9,196.0 231.8,198.1 234.7,200.0 237.6,201.9 240.4,203.7 243.3,205.4 246.2,207.0 249.1,208.6 252.0,210.0 254.9,211.4 257.8,212.7 260.7,214.0 263.6,215.2 266.4,216.3 269.3,217.3 272.2,218.3 275.1,219.2 278.0,220.0 280.9,220.8 283.8,221.6 286.7,222.3 289.6,222.9 292.4,223.5 295.3,224.1 298.2,224.6 301.1,225.1 304.0,225.5 306.9,225.9 309.8,226.3 312.7,226.6 315.6,227.0 318.4,227.3 321.3,227.5 324.2,227.8 327.1,228.0 330.0,228.2 332.9,228.4 335.8,228.5 338.7,228.7 341.6,228.8 344.4,229.0 347.3,229.1 350.2,229.2 353.1,229.3 356.0,229.4 358.9,229.4 361.8,229.5 364.7,229.6 367.6,229.6 370.4,229.7 373.3,229.7 376.2,229.7 379.1,229.8 382.0,229.8 384.9,229.8 387.8,229.8 390.7,229.9 393.6,229.9 396.4,229.9 399.3,229.9 402.2,229.9 405.1,229.9 408.0,229.9 410.9,230.0 413.8,230.0 416.7,230.0 419.6,230.0 422.4,230.0 425.3,230.0 428.2,230.0 431.1,230.0 434.0,230.0 436.9,230.0 439.8,230.0 442.7,230.0 445.6,230.0 448.4,230.0 451.3,230.0 454.2,230.0 457.1,230.0 460.0,230.0 462.9,230.0 465.8,230.0 468.7,230.0 471.6,230.0 474.4,230.0 477.3,230.0 480.2,230.0 483.1,230.0 486.0,230.0 488.9,230.0 491.8,230.0 494.7,230.0 497.6,230.0 500.4,230.0 503.3,230.0 506.2,230.0 509.1,230.0 512.0,230.0 514.9,230.0 517.8,230.0 520.7,230.0 523.6,230.0 526.4,230.0 529.3,230.0 532.2,230.0 535.1,230.0 538.0,230.0 540.9,230.0 543.8,230.0 546.7,230.0 549.6,230.0 552.4,230.0 555.3,230.0 558.2,230.0 561.1,230.0 564.0,230.0 566.9,230.0 569.8,230.0 572.7,230.0 575.6,230.0 578.4,230.0 581.3,230.0 584.2,230.0 587.1,230.0 590.0,230.0" fill="none" stroke="#4c8bf5" stroke-width="2.5"/><polyline points="70.0,50.0 72.9,50.0 75.8,50.1 78.7,50.2 81.6,50.4 84.4,50.6 87.3,50.9 90.2,51.2 93.1,51.6 96.0,52.0 98.9,52.4 101.8,52.9 104.7,53.5 107.6,54.1 110.4,54.7 113.3,55.4 116.2,56.1 119.1,56.9 122.0,57.7 124.9,58.6 127.8,59.5 130.7,60.4 133.6,61.4 136.4,62.4 139.3,63.5 142.2,64.6 145.1,65.8 148.0,66.9 150.9,68.1 153.8,69.4 156.7,70.7 159.6,72.0 162.4,73.3 165.3,74.7 168.2,76.1 171.1,77.6 174.0,79.0 176.9,80.5 179.8,82.0 182.7,83.6 185.6,85.1 188.4,86.7 191.3,88.3 194.2,90.0 197.1,91.6 200.0,93.3 202.9,95.0 205.8,96.7 208.7,98.4 211.6,100.1 214.4,101.8 217.3,103.6 220.2,105.4 223.1,107.1 226.0,108.9 228.9,110.7 231.8,112.5 234.7,114.3 237.6,116.1 240.4,117.9 243.3,119.7 246.2,121.5 249.1,123.3 252.0,125.1 254.9,127.0 257.8,128.8 260.7,130.6 263.6,132.4 266.4,134.1 269.3,135.9 272.2,137.7 275.1,139.5 278.0,141.2 280.9,143.0 283.8,144.7 286.7,146.5 289.6,148.2 292.4,149.9 295.3,151.6 298.2,153.3 301.1,154.9 304.0,156.6 306.9,158.2 309.8,159.8 312.7,161.4 315.6,163.0 318.4,164.6 321.3,166.1 324.2,167.6 327.1,169.2 330.0,170.6 332.9,172.1 335.8,173.6 338.7,175.0 341.6,176.4 344.4,177.8 347.3,179.2 350.2,180.5 353.1,181.8 356.0,183.1 358.9,184.4 361.8,185.7 364.7,186.9 367.6,188.1 370.4,189.3 373.3,190.5 376.2,191.6 379.1,192.8 382.0,193.9 384.9,195.0 387.8,196.0 390.7,197.0 393.6,198.1 396.4,199.1 399.3,200.0 402.2,201.0 405.1,201.9 408.0,202.8 410.9,203.7 413.8,204.6 416.7,205.4 419.6,206.2 422.4,207.0 425.3,207.8 428.2,208.6 431.1,209.3 434.0,210.0 436.9,210.7 439.8,211.4 442.7,212.1 445.6,212.7 448.4,213.4 451.3,214.0 454.2,214.6 457.1,215.2 460.0,215.7 462.9,216.3 465.8,216.8 468.7,217.3 471.6,217.8 474.4,218.3 477.3,218.7 480.2,219.2 483.1,219.6 486.0,220.0 488.9,220.4 491.8,220.8 494.7,221.2 497.6,221.6 500.4,221.9 503.3,222.3 506.2,222.6 509.1,222.9 512.0,223.2 514.9,223.5 517.8,223.8 520.7,224.1 523.6,224.3 526.4,224.6 529.3,224.8 532.2,225.1 535.1,225.3 538.0,225.5 540.9,225.7 543.8,225.9 546.7,226.1 549.6,226.3 552.4,226.5 555.3,226.6 558.2,226.8 561.1,227.0 564.0,227.1 566.9,227.3 569.8,227.4 572.7,227.5 575.6,227.7 578.4,227.8 581.3,227.9 584.2,228.0 587.1,228.1 590.0,228.2" fill="none" stroke="#e5484d" stroke-width="2.5"/><polyline points="70.0,50.0 72.9,50.1 75.8,50.4 78.7,50.9 81.6,51.6 84.4,52.4 87.3,53.5 90.2,54.7 93.1,56.1 96.0,57.7 98.9,59.5 101.8,61.4 104.7,63.5 107.6,65.7 110.4,68.1 113.3,70.7 116.2,73.3 119.1,76.1 122.0,79.0 124.9,82.0 127.8,85.1 130.7,88.3 133.6,91.5 136.4,94.9 139.3,98.3 142.2,101.7 145.1,105.2 148.0,108.8 150.9,112.3 153.8,115.9 156.7,119.5 159.6,123.1 162.4,126.7 165.3,130.3 168.2,133.8 171.1,137.4 174.0,140.9 176.9,144.4 179.8,147.8 182.7,151.2 185.6,154.5 188.4,157.7 191.3,160.9 194.2,164.0 197.1,167.1 200.0,170.1 202.9,173.0 205.8,175.8 208.7,178.5 211.6,181.2 214.4,183.7 217.3,186.2 220.2,188.6 223.1,190.9 226.0,193.1 228.9,195.3 231.8,197.3 234.7,199.3 237.6,201.1 240.4,202.9 243.3,204.6 246.2,206.3 249.1,207.8 252.0,209.3 254.9,210.7 257.8,212.0 260.7,213.2 263.6,214.4 266.4,215.5 269.3,216.6 272.2,217.6 275.1,218.5 278.0,219.4 280.9,220.2 283.8,220.9 286.7,221.6 289.6,222.3 292.4,222.9 295.3,223.5 298.2,224.1 301.1,224.6 304.0,225.0 306.9,225.4 309.8,225.8 312.7,226.2 315.6,226.5 318.4,226.9 321.3,227.1 324.2,227.4 327.1,227.6 330.0,227.9 332.9,228.1 335.8,228.3 338.7,228.4 341.6,228.6 344.4,228.7 347.3,228.9 350.2,229.0 353.1,229.1 356.0,229.2 358.9,229.3 361.8,229.3 364.7,229.4 367.6,229.5 370.4,229.5 373.3,229.6 376.2,229.6 379.1,229.7 382.0,229.7 384.9,229.7 387.8,229.8 390.7,229.8 393.6,229.8 396.4,229.8 399.3,229.9 402.2,229.9 405.1,229.9 408.0,229.9 410.9,229.9 413.8,229.9 416.7,229.9 419.6,229.9 422.4,230.0 425.3,230.0 428.2,230.0 431.1,230.0 434.0,230.0 436.9,230.0 439.8,230.0 442.7,230.0 445.6,230.0 448.4,230.0 451.3,230.0 454.2,230.0 457.1,230.0 460.0,230.0 462.9,230.0 465.8,230.0 468.7,230.0 471.6,230.0 474.4,230.0 477.3,230.0 480.2,230.0 483.1,230.0 486.0,230.0 488.9,230.0 491.8,230.0 494.7,230.0 497.6,230.0 500.4,230.0 503.3,230.0 506.2,230.0 509.1,230.0 512.0,230.0 514.9,230.0 517.8,230.0 520.7,230.0 523.6,230.0 526.4,230.0 529.3,230.0 532.2,230.0 535.1,230.0 538.0,230.0 540.9,230.0 543.8,230.0 546.7,230.0 549.6,230.0 552.4,230.0 555.3,230.0 558.2,230.0 561.1,230.0 564.0,230.0 566.9,230.0 569.8,230.0 572.7,230.0 575.6,230.0 578.4,230.0 581.3,230.0 584.2,230.0 587.1,230.0 590.0,230.0" fill="none" stroke="#e5a828" stroke-width="2.5" stroke-dasharray="7 4"/><text x="370.0" y="70.0" text-anchor="start" style="fill:#4c8bf5;font-weight:600;font-size:13px">Phong n=32</text><text x="370.0" y="92.0" text-anchor="start" style="fill:#e5484d;font-weight:600;font-size:13px">Blinn-Phong n=32</text><text x="370.0" y="114.0" text-anchor="start" style="fill:#e5a828;font-weight:600;font-size:13px">Blinn-Phong n=128</text><text x="70.0" y="286.0" text-anchor="start" style="font-size:12px">Phong は (cos φ)ⁿ、Blinn-Phong は (cos(φ/2))ⁿ。破線と青い線がほぼ重なる</text></svg>

この関係から Phong の $(\cos\varphi)^n$ は、入射面の中では$(\cos 2\alpha)^n$ です。角度が小さければ$\cos x\approx 1-x^2/2$ なので、次のようになります。

$$
(\cos 2\alpha)^{n} \approx \bigl(1-2\alpha^2\bigr)^{n}, \qquad (\cos\alpha)^{n'} \approx \bigl(1-\tfrac{\alpha^2}{2}\bigr)^{n'}
$$

2 つが等しくなるのは$2n=n'/2$、つまり $n'=4n$ のときです。

資料との関係を整理します。Blinn の論文は Phong のモデルを $\mathbf{H}$ を使う形で書いていて、指数の換算には触れていません（読めた範囲）。ここで書いた「4 倍」は筆者が上のように導いたもので、資料には書かれていません。$\mathbf{V}$ の位置が入射面の外にあるときは、成り立ちません（次の節）。

数値で確かめます。前の配置（$\varphi=10^\circ$）で、Phong の $n$ と Blinn-Phong の $n'=n$ および $n'=4n$ を比べます。

- $n=8$: Phong $0.885$、Blinn-Phong（$n'=8$）$0.970$、Blinn-Phong（$n'=32$）$0.885$。
- $n=32$: Phong $0.613$、Blinn-Phong（$n'=32$）$0.885$、Blinn-Phong（$n'=128$）$0.614$。
- $n=128$: Phong $0.141$、Blinn-Phong（$n'=128$）$0.614$、Blinn-Phong（$n'=512$）$0.142$。

$n'=4n$ にすると 3 つとも小数第 3 位までほぼ一致します。既存の Phong のマテリアルを Blinn-Phong へ移すときは、光沢度を 4 倍にするのが目安です。

## 浅い角度での違い {#grazing}

入射面の中では 2 つの式は $n'=4n$ でほぼ同じです。違いが出るのは角度が大きいときと視線が入射面の外へ出るときです。

### 角度が大きいとき

Phong は$\varphi\ge 90^\circ$ になると $\mathbf{R}\cdot\mathbf{V}\le 0$ で、鏡面が 0 に切れます。Blinn-Phong は$\alpha=\varphi/2\ge 45^\circ$ でも、$\mathbf{N}\cdot\mathbf{H}$ は正のままで、緩やかに弱まります。光が真上（$0^\circ$）、カメラが $80^\circ$ の浅い角度のとき Phong（$n=4$）は $\cos^4 80^\circ=0.0009$、Blinn-Phong（$n'=16$）は $\cos^{16}40^\circ=0.014$ です。どちらも小さい値ですが Blinn-Phong のほうが約 15 倍明るく、裾が長く伸びます。$n$ が小さい（広いハイライトの）材質ほどこの差が見えます。

### 視線が入射面の外にあるとき

視線 $\mathbf{V}$ を法線 $\mathbf{N}$ のまわりに水平に振ると（カメラが物体のまわりを回るときに起きます）、$\mathbf{R}\cdot\mathbf{V}$ と $\mathbf{N}\cdot\mathbf{H}$ の減り方は、同じではなくなります。$\mathbf{V}$ が鏡の向き $\mathbf{R}$ にある状態から振って、強度が半分になる角度を Phong（$n=32$）と Blinn-Phong（$n'=128$）で計算しました（筆者の計算です）。

<svg class="fig flow" viewBox="0 0 760 270" role="img" aria-label="視線を法線のまわりに振ったときの、ハイライトが半分になる角度"><text x="14.0" y="22.0" text-anchor="start" class="fig-title">視線を法線のまわりに振ったとき、強度が半分になる角度（Phong n=32、Blinn n=128）</text><text x="156.0" y="84.0" text-anchor="end" style="font-size:13px;font-weight:600">光 30°</text><rect x="170" y="60" width="430.2" height="22" fill="rgba(76,139,245,0.28)" stroke="#4c8bf5" stroke-width="2"/><text x="608.2" y="76.0" text-anchor="start" style="font-size:12px">Phong 23.9°</text><rect x="170" y="86" width="374.4" height="22" fill="rgba(229,72,77,0.22)" stroke="#e5484d" stroke-width="2"/><text x="552.4" y="102.0" text-anchor="start" style="font-size:12px">Blinn-Phong 20.8°</text><text x="156.0" y="154.0" text-anchor="end" style="font-size:13px;font-weight:600">光 60°</text><rect x="170" y="130" width="246.6" height="22" fill="rgba(76,139,245,0.28)" stroke="#4c8bf5" stroke-width="2"/><text x="424.6" y="146.0" text-anchor="start" style="font-size:12px">Phong 13.7°</text><rect x="170" y="156" width="124.2" height="22" fill="rgba(229,72,77,0.22)" stroke="#e5484d" stroke-width="2"/><text x="302.2" y="172.0" text-anchor="start" style="font-size:12px">Blinn-Phong 6.9°</text><text x="156.0" y="224.0" text-anchor="end" style="font-size:13px;font-weight:600">光 75°</text><rect x="170" y="200" width="221.4" height="22" fill="rgba(76,139,245,0.28)" stroke="#4c8bf5" stroke-width="2"/><text x="399.4" y="216.0" text-anchor="start" style="font-size:12px">Phong 12.3°</text><rect x="170" y="226" width="57.6" height="22" fill="rgba(229,72,77,0.22)" stroke="#e5484d" stroke-width="2"/><text x="235.6" y="242.0" text-anchor="start" style="font-size:12px">Blinn-Phong 3.2°</text><text x="14.0" y="262.0" text-anchor="start" style="font-size:12px">光が浅いほど、Blinn-Phong は横方向に細くなる（数値は筆者の計算）</text></svg>

入射面の中で振るとどちらも約 $11.9^\circ$ で、そろっています。法線のまわりに振ると光が真上に近い（$30^\circ$）ときは、$23.9^\circ$ と $20.8^\circ$ で近いのですが、光が浅く（$75^\circ$）なると、Phong は $12.3^\circ$、Blinn-Phong は $3.2^\circ$ に細くなります。つまり、浅い光が当たる平面では視線を横へ振ったときの減り方が、Phong より Blinn-Phong のほうが急です。Blinn の論文もハイライトの位置と形が、簡単なモデルと違うと述べています（ただし、この論文の比較は Phong と Torrance-Sparrow のモデルの比較で、Blinn-Phong との比較ではありません）。

どちらの形が実際の物に近いのかこのページでは判断しません。Blinn は実験に合う Torrance-Sparrow のモデルと比べて、$30^\circ$ ではほぼ同じ$70^\circ$ では鏡面の山の大きさが違うと述べています。それぞれの図は図の説明文だけを読みました。

## N·L が負のとき {#back-face}

Blinn-Phong でも打ち切りは必要です。$\mathbf{N}\cdot\mathbf{H}$ は、$\mathbf{N}\cdot\mathbf{L}$ が負でも正になるからです。$\mathbf{L}$ が法線から $95^\circ$、$\mathbf{V}$ が反対側へ $80^\circ$ のとき$\mathbf{N}\cdot\mathbf{L}=-0.087$ ですが、$\mathbf{H}$ は $7.5^\circ$ で $\mathbf{N}\cdot\mathbf{H}=0.991$ です。$n'=128$ なら $0.333$ のハイライトが、光の当たらない面に出ます（Phong は $n=32$ で $0.330$）。シェーダーでは `n_dot_l > 0` のときだけ足します。

## コスト：命令数と H を使い回せる場面

Phong と Blinn-Phong を同じ文脈（同じ拡散、同じ打ち切り）で `fxc`（Windows SDK 10.0.26100.0、既定の最適化）でピクセルシェーダーにコンパイルして、命令数を比べました。どちらも「約 28 命令スロット」です。違いは中身で Phong は `reflect`（加算と積和）を使い `rsq`（逆数平方根、正規化に使う）を 3 回呼びます。Blinn-Phong は `reflect` がなく、`l + v` を作って `normalize` するので `rsq` が 4 回になります。GPU の実行時間はこのコンパイル結果からは分かりません（測っていません）。ピクセルシェーダーの中の数命令の差は、テクスチャ参照やほかの計算に比べると小さいというのが普通です。

Blinn の論文は光が無限遠にあり（$\mathbf{L}$ が全ピクセルで同じ）、カメラも無限遠にある（$\mathbf{V}$ が全ピクセルで同じ）と仮定すれば、$\mathbf{H}$ も全ピクセルで同じになり光の向きを変えたときだけ計算すればよい、と書いています。平行光源と正射影のカメラなら頂点シェーダーより前（CPU）で $\mathbf{H}$ を 1 回求めて、定数バッファで渡せます。透視投影のカメラでは$\mathbf{V}$ が画素ごとに変わるので、この節約は使えません。Phong の $\mathbf{R}$ は、法線ごとに変わるので使い回せません。

## DirectX 11 で組む：Phong と並べて切り替える

Phong のページと同じ構成で、Phong と Blinn-Phong を定数バッファのフラグで切り替えられるシェーダーを組みます。同じ絵で 2 つを並べて確かめるためです。C++ 側の準備は [Phong](phong.md#directx-11-で組む) とほぼ同じなので、変わる所だけ書きます。

### C++ 側：マテリアルと換算

```cpp
#include <cstdint>

#include "SimpleMath.h"

using DirectX::SimpleMath::Vector3;

enum class SpecularModel : std::uint32_t {
  kPhong = 0,       // R・V
  kBlinnPhong = 1,  // N・H
};

// HLSL の cbuffer Material と、並びをそろえる。specular_model は 4 バイトで、float3 の後ろの隙間に入る。
struct MaterialCb {
  Vector3 diffuse_albedo;    // k_d
  float shininess;           // 指数。モデルごとに意味が違う（下の換算を参照）
  Vector3 specular_color;    // k_s
  SpecularModel specular_model;
  Vector3 ambient_color;     // k_a
  float pad;
};
static_assert(sizeof(MaterialCb) % 16 == 0);

// Phong の指数 n から、ほぼ同じ見た目の Blinn-Phong の指数へ。
// 入射面の中で φ = 2α になることから導いた、約 4 倍（筆者の導出。資料には書かれていない）。
float PhongToBlinnPhongShininess(float phong_n) { return 4.0f * phong_n; }

MaterialCb MakeMaterial(SpecularModel model, float phong_n) {
  MaterialCb material;
  material.diffuse_albedo = Vector3(0.8f, 0.2f, 0.2f);
  material.specular_color = Vector3(0.1f, 0.1f, 0.1f);
  material.ambient_color = Vector3(0.03f, 0.03f, 0.03f);
  material.specular_model = model;
  // 同じ phong_n を渡せば、どちらのモデルでも、近い幅のハイライトになる。
  material.shininess =
      (model == SpecularModel::kPhong) ? phong_n : PhongToBlinnPhongShininess(phong_n);
  return material;
}
```

`shininess` の意味がモデルで違うことが、ミスの元になります。マテリアルを「Phong の指数で」持つと決めておき Blinn-Phong を使うときだけ、読み込み時に換算するという分け方が安全です。このコードはコンパイルしていません。

### HLSL：2 つの鏡面を関数にする

```hlsl
// Phong: 反射ベクトル R と視線 V の cos。
float PhongSpecular(float3 n, float3 l, float3 v, float power) {
  float3 r = reflect(-l, n);                     // R = 2(N·L)N - L
  return pow(saturate(dot(r, v)), power);
}

// Blinn-Phong: ハーフベクトル H と法線 N の cos。
float BlinnPhongSpecular(float3 n, float3 l, float3 v, float power) {
  float3 h = normalize(l + v);                   // l と v が真逆だと 0 割りになるが、面の上側なら起きない
  return pow(saturate(dot(n, h)), power);
}
```

2 つの関数は引数が同じです。呼ぶ側はモデルを意識せずに切り替えられます。`saturate` は$\max(0,\cdot)$ の役目です。

### HLSL：ピクセルシェーダー

```hlsl
float4 PSMain(VsOutput input) : SV_TARGET {
  float3 n = normalize(input.world_normal);
  float3 l = normalize(light_direction);
  float3 v = normalize(camera_position - input.world_position);

  float n_dot_l = dot(n, l);
  float diffuse = saturate(n_dot_l);

  float power = max(shininess, 1.0f);            // pow(0, 0) の不定を避ける
  float specular = (specular_model == 0)
                 ? PhongSpecular(n, l, v, power)
                 : BlinnPhongSpecular(n, l, v, power);
  specular *= (n_dot_l > 0.0f) ? 1.0f : 0.0f;    // 光が裏から当たる面には、鏡面を出さない

  float3 color = ambient_color * diffuse_albedo
               + light_color * (diffuse_albedo * diffuse + specular_color * specular);
  return float4(color, 1.0f);
}
```

`specular_model` は同じ画素で両方の関数を評価するのではなく、片方だけ評価します（GPU は全画素で同じ分岐を取るので、実行は 1 つに絞られます）。頂点シェーダーと `Transform`・`Light` の定数バッファは、[Phong のページ](phong.md#directx-11-で組む)と同じです。

### 完成形

??? example "BlinnPhong.hlsl の全体（Shader Model 5.0）"
    ```hlsl
    // BlinnPhong.hlsl : Blinn-Phong の鏡面反射（N と H の内積）。Phong と並べて切り替えられる。
    // Shader Model 5.0 / Direct3D 11。左手系・Y-up・行ベクトル。

    cbuffer Transform : register(b0) {
      row_major float4x4 world;
      row_major float4x4 world_inverse_transpose;
      row_major float4x4 view_proj;
    };

    cbuffer Light : register(b1) {
      float3 light_direction;  // 面から光源へ向かう向き = L（正規化済み）
      float  pad0;
      float3 light_color;      // リニアの光の色
      float  pad1;
      float3 camera_position;  // ワールド空間のカメラ位置
      float  pad2;
    };

    cbuffer Material : register(b2) {
      float3 diffuse_albedo;   // 拡散の色（0〜1）
      float  shininess;        // Blinn-Phong の指数。Phong と同じ見た目なら 4 倍にする
      float3 specular_color;   // 鏡面の色
      uint   specular_model;   // 0 = Phong（R・V）、1 = Blinn-Phong（N・H）。比較用
      float3 ambient_color;
      float  pad3;
    };

    struct VsInput {
      float3 position : POSITION;
      float3 normal   : NORMAL;
    };

    struct VsOutput {
      float4 position       : SV_POSITION;
      float3 world_position : TEXCOORD0;
      float3 world_normal   : TEXCOORD1;
    };

    VsOutput VSMain(VsInput input) {
      VsOutput output;
      float4 world_pos = mul(float4(input.position, 1.0f), world);
      output.position = mul(world_pos, view_proj);
      output.world_position = world_pos.xyz;
      output.world_normal = mul(input.normal, (float3x3)world_inverse_transpose);
      return output;
    }

    // Phong: 反射ベクトル R と視線 V の cos。
    float PhongSpecular(float3 n, float3 l, float3 v, float power) {
      float3 r = reflect(-l, n);
      return pow(saturate(dot(r, v)), power);
    }

    // Blinn-Phong: ハーフベクトル H と法線 N の cos。
    float BlinnPhongSpecular(float3 n, float3 l, float3 v, float power) {
      float3 h = normalize(l + v);
      return pow(saturate(dot(n, h)), power);
    }

    float4 PSMain(VsOutput input) : SV_TARGET {
      float3 n = normalize(input.world_normal);
      float3 l = normalize(light_direction);
      float3 v = normalize(camera_position - input.world_position);

      float n_dot_l = dot(n, l);
      float diffuse = saturate(n_dot_l);

      float power = max(shininess, 1.0f);
      float specular = (specular_model == 0)
                     ? PhongSpecular(n, l, v, power)
                     : BlinnPhongSpecular(n, l, v, power);
      specular *= (n_dot_l > 0.0f) ? 1.0f : 0.0f;

      float3 color = ambient_color * diffuse_albedo
                   + light_color * (diffuse_albedo * diffuse + specular_color * specular);
      return float4(color, 1.0f);
    }
    ```

このシェーダーは `fxc`（Windows SDK 10.0.26100.0）で、頂点・ピクセルの両方をコンパイルして確かめました（エラーなし）。実行した絵は確かめていません。

### 手で確かめる：C++ の参照実装

数値を手計算と照らすためにシェーダーと同じ式を普通の C++ で書いて実行しました。

```cpp
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <numbers>

struct Vec3 { double x, y, z; };

Vec3 operator+(Vec3 a, Vec3 b) { return {a.x + b.x, a.y + b.y, a.z + b.z}; }
Vec3 operator-(Vec3 a, Vec3 b) { return {a.x - b.x, a.y - b.y, a.z - b.z}; }
Vec3 operator*(double s, Vec3 a) { return {s * a.x, s * a.y, s * a.z}; }
double Dot(Vec3 a, Vec3 b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
Vec3 Normalize(Vec3 a) { return (1.0 / std::sqrt(Dot(a, a))) * a; }

// 法線 N（+Y）から deg 度傾いた、XY 平面内の単位ベクトル。
Vec3 FromAngle(double deg) {
  double rad = deg * std::numbers::pi / 180.0;
  return {std::sin(rad), std::cos(rad), 0.0};
}

Vec3 Reflect(Vec3 n, Vec3 l) { return (2.0 * Dot(n, l)) * n - l; }  // R = 2(N·L)N - L

double PhongSpecular(Vec3 n, Vec3 l, Vec3 v, double power) {
  if (Dot(n, l) <= 0.0) return 0.0;  // 光が裏から当たる面には出さない
  return std::pow(std::max(Dot(Reflect(n, l), v), 0.0), power);
}

double BlinnPhongSpecular(Vec3 n, Vec3 l, Vec3 v, double power) {
  if (Dot(n, l) <= 0.0) return 0.0;
  return std::pow(std::max(Dot(n, Normalize(l + v)), 0.0), power);
}

int main() {
  Vec3 n = {0.0, 1.0, 0.0};
  Vec3 l = FromAngle(30.0);   // 光は法線から 30 度
  Vec3 v = FromAngle(-20.0);  // 視線は反対側へ 20 度
  for (double p : {8.0, 32.0, 128.0}) {
    std::printf("n=%3.0f  Phong=%.3f  Blinn(n)=%.3f  Blinn(4n)=%.3f\n", p,
                PhongSpecular(n, l, v, p), BlinnPhongSpecular(n, l, v, p),
                BlinnPhongSpecular(n, l, v, 4.0 * p));
  }
}
```

```text title="実行結果（g++ 14.2、-std=c++23）"
n=  8  Phong=0.885  Blinn(n)=0.970  Blinn(4n)=0.885
n= 32  Phong=0.613  Blinn(n)=0.885  Blinn(4n)=0.614
n=128  Phong=0.141  Blinn(n)=0.614  Blinn(4n)=0.142
```

上の「指数の換算」の数値はこの出力です。`l` と `v` を `FromAngle` に入れ替えれば、ほかの配置も確かめられます。

## 間違えたときの症状

??? failure "Phong から移したら、ハイライトが大きくなった"
    指数をそのまま使っています。$\varphi=2\alpha$ なので、同じ指数では約 2 倍の幅になります（面積では約 4 倍）。指数を約 4 倍にします。

??? failure "ハイライトが出ない・光源の反対側に出る"
    `v` の向きが逆です（`world_position - camera_position`）。$\mathbf{H}$ が、光と視線の和の向きを向いてしまい法線と合わなくなります。`l` と `v` はどちらも「点から出ていく向き」にします。

??? failure "NaN で、黒い点が出る"
    `normalize(l + v)` が 0 割りになっています。`l` と `v` が真逆になる画素は面の裏側にあたる場合です。`n_dot_l` の判定を先に行うか `l + v` の長さに小さな値を足します。

??? failure "光の当たらない面にハイライトが出る"
    `n_dot_l > 0` の打ち切りがありません。$\mathbf{N}\cdot\mathbf{H}$ は、光が裏から当たっていても正になることがあります。

??? failure "拡大した物体のハイライトがずれる"
    法線の変換にワールド行列を使っています。逆転置行列を使います。

## Phong と Blinn-Phong の比較

どちらを使うかは次の観点で決めます。

コストはほぼ同じです。命令のスロット数はどちらも約 28 でした。Blinn-Phong は$\mathbf{H}$ を使い回せる場面（平行光源と平行投影のカメラ）で、有利になります。

入射面の中での見た目は指数を 4 倍にすれば、ほぼ同じです。浅い角度では Phong は $\varphi\ge 90^\circ$ で切れ、Blinn-Phong は切れずに裾が伸びます。視線が入射面の外にあるときは Blinn-Phong のほうが細くなります。

どちらが実物に近いかは Blinn の論文の比較にある通りどちらも Torrance-Sparrow の式のような、フレネルと遮蔽を含む式には及びません。ハイライトの絵を作る目的ならアーティストが好みで選んでかまいません。ただし、プロジェクトの中では 1 つに統一します。マテリアルの指数の意味が混ざると、直しにくくなります。

## 限界と PBR への発展

Blinn-Phong は Phong と同じ限界を引き継ぎます。エネルギー保存をしません。最大値が指数によらず 1 なので、指数を上げるとハイライトの総量が減ります。フレネル（浅い角度ほど反射が強くなる）も遮蔽もありません。

Cook-Torrance の式は鏡面を分布 $D$・遮蔽 $G$・フレネル $F$ の積で書きます。$(\mathbf{N}\cdot\mathbf{H})^{n'}$ は、この $D$ に当たる部分です。つまり、Blinn-Phong は PBR の鏡面から、$G$ と $F$ を省いて、$D$ を累乗で簡単にしたものと見なせます。Blinn の論文は微小面の分布として、Gaussian の $D_1$、Phong の cos の累乗 $D_2$、Trowbridge-Reitz の $D_3$ の 3 つを並べ形が似ていること、そして $D_3$ が実験にも合い計算も安いことから、$D_3$ を選ぶと書いています。今の PBR の GGX はこの $D_3$ の系統です（[PBR](../../3d/pbr.md)）。

エネルギー保存をする正規化の係数は読んだ 2 つの論文には書かれていません。必要なら PBR のページにある式へ移るほうが、素直です。

## 参考資料

- James F. Blinn. "Models of Light Reflection for Computer Synthesized Pictures". SIGGRAPH '77 Proceedings, pp. 192–198, 1977.
    - 読んだもの: Microsoft Research に置かれたスキャン版（[PDF](https://microsoft.com/en-us/research/wp-content/uploads/1977/01/p192-blinn.pdf)、7 ページ）の OCR された文字層です。
    - 読んだ範囲: 導入、簡単なハイライトのモデル（$\mathbf{H}$ の定義、Phong の式の紹介）、Torrance-Sparrow のモデルの説明、ファセットの分布 $D_1$〜$D_3$、計算上の注意（$\mathbf{H}$ を光の向きごとに 1 回）、Phong との比較（図 5〜7 の説明文）、結論。
    - 読めなかった範囲: 式の多くが OCR で崩れていて、読めません。$G$ と $F$ の式、$D$ の式、指数 $c_1$〜$c_3$ の換算式は、確かめていません。図の絵そのものも見ていません。
- Bui Tuong Phong. "Illumination for Computer Generated Pictures". Communications of the ACM, Vol. 18, No. 6, pp. 311–317, 1975. DOI: 10.1145/360825.360839
    - 読んだもの: 大学の授業のサイトに置かれたスキャン版（[PDF](https://users.cs.northwestern.edu/~ago820/cs395/Papers/Phong_1975.pdf)）の、OCR された文字層です。
    - 読んだ範囲: シェーディング関数（式 (3)）と反射の向きの導出。前半の多角形モデルの解説は目を通していません。詳しくは [Phong](phong.md#参考資料) の参考資料の節に書きました。
- 筆者の導出・計算: 「指数を約 4 倍」の換算、視線を法線のまわりに振ったときの半値角、$\alpha=\varphi/2$ の導出、命令数の比較（`fxc` の出力）は資料ではなく、このページの筆者の導出と計算です。
- 読んでいない資料: Cook と Torrance（1982）、Torrance と Sparrow（1967）、Trowbridge と Reitz（1975）。

## これだけ覚える

!!! abstract "まとめ"
    - [x] $\mathbf{H}=\mathrm{normalize}(\mathbf{L}+\mathbf{V})$、鏡面は $(\mathbf{N}\cdot\mathbf{H})^{n'}$。`reflect` は要らない
    - [x] 入射面の中では $\varphi=2\alpha$。Phong と同じ幅にするには指数を約 4 倍にする
    - [x] 浅い角度では Phong は切れ Blinn-Phong は細く伸びる
    - [x] $\mathbf{N}\cdot\mathbf{L}\le 0$ の打ち切りは必要。エネルギー保存はしない

## 関連ページ

- [Phong Reflection](phong.md)
- [Lambert](lambert.md)
- [Half Lambert](half-lambert.md)
- [Oren-Nayar](oren-nayar.md)
- [Shading Interpolation](shading-interpolation.md)
- [法線とライティング](../../3d/lighting-normals.md)
- [PBR（物理ベースレンダリング）](../../3d/pbr.md)
