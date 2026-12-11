---
title: Phong Reflection
tags:
  - 描画
---

# Phong Reflection

ランバートの拡散だけで描いた球は粘土のようにのっぺり見えます。プラスチックや金属の球にある、小さな光の点（ハイライト）が出ないからです。ハイライトは表面が鏡のように光を跳ね返した成分で、光が反射した向きにカメラがあるときに光ります。ただし実物の表面は鏡ほど滑らかではないので、反射の向きから少しずれたカメラにも弱い光が届きます。Bui Tuong Phong が 1975 年の論文で示したのは、このずれの角度の cos を累乗するだけで、その様子を作れることでした。これが Phong の鏡面反射モデルで、ゲームのシェーダーで最初に書く「ツヤ」の式です。

!!! tip "ポイント"
    - ハイライトの強さは鏡のように反射した向き $\mathbf{R}$ とカメラの向き $\mathbf{V}$ の角度 $\varphi$ で決まります。式は $(\cos\varphi)^n$ です。
    - $\mathbf{R}$ は HLSL では `reflect(-L, N)` で求めます。符号を間違えるとハイライトが消えるか反対側に出ます。
    - 光沢度 $n$ が大きいほどハイライトは小さく鋭くなります。$n$ を 4 倍にすると幅は半分になります。
    - $\mathbf{N}\cdot\mathbf{L}\le 0$（光が裏から当たる面）では、鏡面を 0 にします。省くと光の当たらない面にハイライトが出ます。
    - エネルギー保存を考えていません。$n$ を変えても最大値が変わらないので、$n$ を上げるとハイライトの総量が減ります。
    - 物理ベース（Cook-Torrance）の式は、この $(\cos\varphi)^n$ を分布・遮蔽・フレネルの 3 つの項に置き換えたものです。

## 鏡面反射を「向きのずれ」で測る

鏡に光を当てると法線から測った入射角と反射角が等しくなる向きに光が跳ね返ります。この向きを $\mathbf{R}$ と書きます。カメラが $\mathbf{R}$ の上にあれば、光源がそのまま映って見えます。カメラが少しずれると鏡なら何も見えません。つるつるでも鏡でもない表面はずれが小さいうちは、まだ光って見えます。そこで、$\mathbf{R}$ と点からカメラへ向かう向き $\mathbf{V}$ の角度 $\varphi$ を測り、$\varphi$ が小さいほど明るくします。

<svg class="fig flow" viewBox="0 0 700 250" role="img" aria-label="Phong のベクトル：N、L、R、V と、R と V の角度"><defs><marker id="pha" markerUnits="userSpaceOnUse" markerWidth="11" markerHeight="11" refX="10" refY="5.5" orient="auto"><path d="M0,0 L11,5.5 L0,11 z" fill="currentColor"/></marker></defs><text x="14.0" y="22.0" text-anchor="start" class="fig-title">Phong のベクトル：R と V が近いほど、ハイライトが強い</text><line x1="40" y1="200" x2="560" y2="200" stroke="currentColor" stroke-width="3"/><line x1="300" y1="200" x2="300.0" y2="60.0" stroke="currentColor" stroke-width="2.5" marker-end="url(#pha)"/><line x1="300" y1="200" x2="220.0" y2="61.4" stroke="#4c8bf5" stroke-width="2.5" marker-end="url(#pha)"/><line x1="300" y1="200" x2="380.0" y2="61.4" stroke="#e5484d" stroke-width="2.5" marker-end="url(#pha)"/><line x1="300" y1="200" x2="354.7" y2="49.6" stroke="#2ea043" stroke-width="2.5" marker-end="url(#pha)"/><text x="300.0" y="50.0" text-anchor="start" dx="6">N</text><text x="210.0" y="55.4" text-anchor="end">L（光源へ）</text><text x="388.0" y="53.4" text-anchor="start">R（反射）</text><text x="294.7" y="37.6" text-anchor="start">V（カメラへ）</text><path d="M 270.0 148.0 A 60 60 0 0 1 300.0 140.0" fill="none" stroke="currentColor" stroke-width="1.5"/><text x="262.0" y="128.0" text-anchor="end">30°</text><path d="M 300.0 124.0 A 76 76 0 0 1 338.0 134.2" fill="none" stroke="currentColor" stroke-width="1.5"/><text x="334.0" y="114.0" text-anchor="start">30°</text><path d="M 338.3 94.8 A 112 112 0 0 1 356.0 103.0" fill="none" stroke="#e5a828" stroke-width="1.5"/><text x="396.0" y="108.0" text-anchor="start" style="fill:#e5a828">φ = 10°</text><text x="300.0" y="235.0" text-anchor="start" style="font-size:12px">法線から測った L と R の角度は等しい（鏡と同じ）</text><text x="40.0" y="235.0" text-anchor="start" style="font-size:13px">cos φ = R·V</text></svg>

ベクトルはすべて描く点から出ていく長さ 1 の向きです。$\mathbf{N}$ は法線、$\mathbf{L}$ は点から光源へ向かう向き（光が進む向きとは逆）、$\mathbf{V}$ は点からカメラへ向かう向きです。$\mathbf{L}$ と $\mathbf{V}$ の向きを光の進行方向やカメラの視線方向と取り違えると、式が合わなくなります（[法線とライティング](../../3d/lighting-normals.md)も同じ約束です）。

図の数値はこのページの計算例に使います。$\mathbf{L}$ は法線から $30^\circ$ 傾き、$\mathbf{R}$ は反対側に同じ $30^\circ$ 傾きます。$\mathbf{V}$ は $\mathbf{R}$ から $10^\circ$ ずれた向きです。

## 式

Phong が論文で示した式は拡散・環境光・鏡面を 1 つの式にまとめたものでした。論文の式 (3) は材質ごとの反射係数に拡散の項と鏡面の項を足した形で、鏡面の項は $W(i)\,[\cos s]^n$ です。$W(i)$ は入射角 $i$ に応じた反射の割合、$s$ は反射した向きと視線の角度です。ゲームで使う形は Blinn の 1977 年の論文が書いている $i = p_a + d\,p_d + s\,p_s$ という足し算（環境光・拡散・鏡面）と同じ構造で、$W(i)$ を一定の係数 $k_s$ にしたものです。

$$
I = k_a + k_d\,\max(0,\ \mathbf{N}\cdot\mathbf{L}) + k_s\,\max(0,\ \mathbf{R}\cdot\mathbf{V})^{\,n}
$$

式の記号を 1 つずつ説明します。

- $I$: 求める明るさです。実際には、RGB の 3 チャンネルそれぞれにこの式を計算します。
- $k_a$: 環境光の係数です。光が当たらない面にも残る最低限の明るさを与えます。0 だと影が真っ黒になります。
- $k_d$: 拡散反射の係数です。物体の色（アルベド）にあたります。0〜1 です。
- $k_s$: 鏡面反射の係数で、ハイライトの最大の明るさを決めます。0 ならハイライトなしです。非金属なら白〜灰色の小さな値にします。
- $\mathbf{N}\cdot\mathbf{L}$: 光の当たり方です。真上から当たれば 1、真横なら 0 です（拡散の cos）。
- $\mathbf{R}\cdot\mathbf{V}$: 鏡面の向きの一致の度合いで、$\cos\varphi$ です。$\mathbf{V}$ が $\mathbf{R}$ と重なれば 1、$90^\circ$ ずれれば 0、それ以上ずれれば負です。
- $n$: 光沢度（shininess）です。1 以上の実数で大きいほどハイライトが小さく鋭くなります。次の節で詳しく見ます。
- $\max(0,\cdot)$: 負の値を 0 に切ります。$\varphi$ が $90^\circ$ を超えると cos が負になり、奇数乗では負の明るさに偶数乗では正の明るさになってしまうからです。

読み方は「明るさ ＝ 最低限の明るさ ＋ 光の当たり方に比例する拡散 ＋ 鏡の向きに近いほど強い鏡面」です。

なぜ cos の累乗なのでしょうか。$\cos\varphi$ は $\varphi=0$ で 1、$90^\circ$ で 0 になるなめらかな山の形です。これを $n$ 乗すると 1 のまま残る頂上は変わらず頂上から少し離れた所が急に小さくなります（$0.9^{10}\approx 0.35$）。山を細くする係数として手軽に使えます。Phong 自身もこれに物理的な根拠はなく、見た目に合わせて調整する値だと書いています（資料の節を参照）。

### 数値で追う

$k_a=0.1$、$k_d=0.6$、$k_s=0.3$、$n=32$ とします。先ほどの配置（$\mathbf{N}\cdot\mathbf{L}=\cos 30^\circ=0.866$、$\varphi=10^\circ$）を使います。

$\mathbf{R}\cdot\mathbf{V}=\cos 10^\circ=0.9848$ です。$0.9848^{32}=0.613$ になります。

$$
I = 0.1 + 0.6\times 0.866 + 0.3\times 0.613 = 0.1 + 0.520 + 0.184 = 0.804
$$

カメラがさらに離れて $\varphi=30^\circ$ になると、$0.866^{32}=0.010$ なので、鏡面の項は $0.003$ です。$I=0.623$ でほぼ環境光と拡散だけです。逆に、カメラが $\mathbf{R}$ の真上（$\varphi=0^\circ$）なら、鏡面の項は $k_s=0.3$ そのままで、$I=0.920$ です。

同じ $\varphi=10^\circ$ で $n=128$ にすると、$0.9848^{128}=0.141$ なので、鏡面の項は $0.042$ に下がります。$n$ を上げると頂上以外は一気に暗くなります。

## R の求め方と reflect の符号 {#reflect}

<svg class="fig flow" viewBox="0 0 760 270" role="img" aria-label="R = 2(N·L)N − L の作り方"><defs><marker id="phb" markerUnits="userSpaceOnUse" markerWidth="11" markerHeight="11" refX="10" refY="5.5" orient="auto"><path d="M0,0 L11,5.5 L0,11 z" fill="currentColor"/></marker></defs><text x="14.0" y="22.0" text-anchor="start" class="fig-title">R = 2(N·L)N − L の作り方</text><line x1="40" y1="230" x2="560" y2="230" stroke="currentColor" stroke-width="3"/><line x1="300" y1="230" x2="300.0" y2="108.8" stroke="#e5a828" stroke-width="2.5" marker-end="url(#phb)"/><line x1="300" y1="230" x2="230.0" y2="108.8" stroke="#4c8bf5" stroke-width="2.5" marker-end="url(#phb)"/><line x1="300" y1="230" x2="300.0" y2="-8.5" stroke="#e5a828" stroke-width="1.5" stroke-dasharray="3 4"/><line x1="300" y1="230" x2="370.0" y2="108.8" stroke="#e5484d" stroke-width="2.5" marker-end="url(#phb)"/><line x1="230.0" y1="108.8" x2="300.0" y2="108.8" stroke="currentColor" stroke-width="1.2" stroke-dasharray="4 4"/><line x1="300.0" y1="-12.5" x2="370.0" y2="108.8" stroke="currentColor" stroke-width="1.2" stroke-dasharray="4 4"/><circle cx="300.0" cy="108.8" r="3.5" fill="currentColor"/><circle cx="300.0" cy="-12.5" r="3.5" fill="currentColor"/><text x="220.0" y="102.8" text-anchor="end">L</text><text x="380.0" y="102.8" text-anchor="start">R</text><text x="310.0" y="112.8" text-anchor="start">(N·L)N</text><text x="310.0" y="-8.5" text-anchor="start">2(N·L)N</text><text x="400.0" y="90.0" text-anchor="start" style="font-size:13px">① L を N に落とした長さ：N·L</text><text x="400.0" y="112.0" text-anchor="start" style="font-size:13px">② N の向きに 2 倍まで伸ばした点（2(N·L)N）</text><text x="400.0" y="134.0" text-anchor="start" style="font-size:13px">③ その点から L を引くと R になる</text><text x="400.0" y="162.0" text-anchor="start" style="font-size:13px;fill:#e5484d;font-weight:600">HLSL では reflect(-L, N)</text></svg>

$\mathbf{R}$ は$\mathbf{L}$ を法線で折り返したものです。$\mathbf{L}$ を法線の向きの成分 $(\mathbf{N}\cdot\mathbf{L})\mathbf{N}$ と、面に沿った成分 $\mathbf{L}-(\mathbf{N}\cdot\mathbf{L})\mathbf{N}$ に分けます。鏡は法線の成分をそのままにして、面に沿った成分だけを逆向きにします。

$$
\mathbf{R} = (\mathbf{N}\cdot\mathbf{L})\mathbf{N} - \bigl(\mathbf{L} - (\mathbf{N}\cdot\mathbf{L})\mathbf{N}\bigr) = 2(\mathbf{N}\cdot\mathbf{L})\,\mathbf{N} - \mathbf{L}
$$

$\mathbf{N}$ と $\mathbf{L}$ は長さ 1 のベクトルなので、$\mathbf{R}$ も長さ 1 になります（`normalize` は不要です）。

Phong の論文は同じ結果を座標で導いています。光の向きを $z$ 軸にとった座標で、法線 $\mathbf{N}_p=(X_n,Y_n,Z_n)$ から、反射の向きを $X_r=2Z_nX_n$、$Y_r=2Z_nY_n$、$Z_r=2Z_n^2-1$ と求めます（論文の式 (6)〜(8)）。この座標では $\mathbf{L}=(0,0,1)$ で $\mathbf{N}\cdot\mathbf{L}=Z_n$ なので、上の $2(\mathbf{N}\cdot\mathbf{L})\mathbf{N}-\mathbf{L}$ と、成分ごとに一致します。論文は頂点で $\mathbf{R}$ を求めて補間するより画素ごとに補間した法線から求めるほうが速く、記憶量も少ないと書いています。

### 数値で追う

$\mathbf{N}=(0,1,0)$、$\mathbf{L}=(0.5,\,0.866,\,0)$ とします。$\mathbf{N}\cdot\mathbf{L}=0.866$ です。$2(\mathbf{N}\cdot\mathbf{L})\mathbf{N}=(0,\,1.732,\,0)$ から $\mathbf{L}$ を引くと、$\mathbf{R}=(-0.5,\,0.866,\,0)$ です。$x$ 成分の符号だけが反転し、法線からの傾きは $30^\circ$ のまま保たれています。

### HLSL の reflect の向き

HLSL の `reflect(i, n)` は$\mathbf{i}-2(\mathbf{n}\cdot\mathbf{i})\,\mathbf{n}$ を返します。引数の `i` は「面に入ってくる光の進む向き」で、$\mathbf{L}$ とは逆向きです。そのため、`reflect(-l, n)` と書きます。`-l` を入れると $-\mathbf{L}-2(\mathbf{N}\cdot(-\mathbf{L}))\mathbf{N}=2(\mathbf{N}\cdot\mathbf{L})\mathbf{N}-\mathbf{L}$ になり、上の式と一致します。

`reflect(l, n)` と書くと$\mathbf{L}-2(\mathbf{N}\cdot\mathbf{L})\mathbf{N}=-\mathbf{R}$ が返ります。$\mathbf{R}$ の逆向きなので、`dot(r, v)` は鏡の向きでは負になります。`saturate` で 0 に切られてハイライトが出ません。カメラを $\mathbf{R}$ の反対側（面の下側）に動かすとそこでだけ光ります。

## 光沢度 n：ハイライトの大きさ {#shininess}

<svg class="fig flow" viewBox="0 0 760 296" role="img" aria-label="cos の n 乗の形"><text x="14.0" y="22.0" text-anchor="start" class="fig-title">光沢度 n が大きいほど、ハイライトは鋭く小さくなる</text><line x1="70" y1="230" x2="590" y2="230" stroke="currentColor" stroke-width="1.5"/><line x1="70" y1="50" x2="70" y2="230" stroke="currentColor" stroke-width="1.5"/><line x1="70" y1="230" x2="590" y2="230" stroke="currentColor" stroke-opacity="0.2"/><text x="62.0" y="234.0" text-anchor="end" style="font-size:12px">0</text><line x1="70" y1="140.0" x2="590" y2="140.0" stroke="currentColor" stroke-opacity="0.2"/><text x="62.0" y="144.0" text-anchor="end" style="font-size:12px">0.5</text><line x1="70" y1="50" x2="590" y2="50" stroke="currentColor" stroke-opacity="0.2"/><text x="62.0" y="54.0" text-anchor="end" style="font-size:12px">1</text><text x="70.0" y="248.0" text-anchor="middle" style="font-size:12px">0°</text><text x="156.7" y="248.0" text-anchor="middle" style="font-size:12px">15°</text><text x="243.3" y="248.0" text-anchor="middle" style="font-size:12px">30°</text><text x="330.0" y="248.0" text-anchor="middle" style="font-size:12px">45°</text><text x="416.7" y="248.0" text-anchor="middle" style="font-size:12px">60°</text><text x="503.3" y="248.0" text-anchor="middle" style="font-size:12px">75°</text><text x="590.0" y="248.0" text-anchor="middle" style="font-size:12px">90°</text><text x="590.0" y="266.0" text-anchor="end" style="font-size:12px">角度</text><polyline points="70.0,50.0 72.9,50.0 75.8,50.0 78.7,50.1 81.6,50.1 84.4,50.2 87.3,50.2 90.2,50.3 93.1,50.4 96.0,50.6 98.9,50.7 101.8,50.8 104.7,51.0 107.6,51.2 110.4,51.3 113.3,51.5 116.2,51.8 119.1,52.0 122.0,52.2 124.9,52.5 127.8,52.7 130.7,53.0 133.6,53.3 136.4,53.6 139.3,53.9 142.2,54.3 145.1,54.6 148.0,55.0 150.9,55.3 153.8,55.7 156.7,56.1 159.6,56.5 162.4,57.0 165.3,57.4 168.2,57.9 171.1,58.3 174.0,58.8 176.9,59.3 179.8,59.8 182.7,60.3 185.6,60.9 188.4,61.4 191.3,62.0 194.2,62.5 197.1,63.1 200.0,63.7 202.9,64.3 205.8,64.9 208.7,65.6 211.6,66.2 214.4,66.9 217.3,67.5 220.2,68.2 223.1,68.9 226.0,69.6 228.9,70.3 231.8,71.1 234.7,71.8 237.6,72.6 240.4,73.3 243.3,74.1 246.2,74.9 249.1,75.7 252.0,76.5 254.9,77.4 257.8,78.2 260.7,79.0 263.6,79.9 266.4,80.8 269.3,81.7 272.2,82.6 275.1,83.5 278.0,84.4 280.9,85.3 283.8,86.2 286.7,87.2 289.6,88.2 292.4,89.1 295.3,90.1 298.2,91.1 301.1,92.1 304.0,93.1 306.9,94.2 309.8,95.2 312.7,96.2 315.6,97.3 318.4,98.4 321.3,99.4 324.2,100.5 327.1,101.6 330.0,102.7 332.9,103.8 335.8,105.0 338.7,106.1 341.6,107.2 344.4,108.4 347.3,109.6 350.2,110.7 353.1,111.9 356.0,113.1 358.9,114.3 361.8,115.5 364.7,116.7 367.6,117.9 370.4,119.2 373.3,120.4 376.2,121.7 379.1,122.9 382.0,124.2 384.9,125.5 387.8,126.8 390.7,128.0 393.6,129.3 396.4,130.7 399.3,132.0 402.2,133.3 405.1,134.6 408.0,136.0 410.9,137.3 413.8,138.6 416.7,140.0 419.6,141.4 422.4,142.7 425.3,144.1 428.2,145.5 431.1,146.9 434.0,148.3 436.9,149.7 439.8,151.1 442.7,152.5 445.6,153.9 448.4,155.4 451.3,156.8 454.2,158.2 457.1,159.7 460.0,161.1 462.9,162.6 465.8,164.0 468.7,165.5 471.6,167.0 474.4,168.4 477.3,169.9 480.2,171.4 483.1,172.9 486.0,174.4 488.9,175.9 491.8,177.4 494.7,178.9 497.6,180.4 500.4,181.9 503.3,183.4 506.2,184.9 509.1,186.5 512.0,188.0 514.9,189.5 517.8,191.0 520.7,192.6 523.6,194.1 526.4,195.7 529.3,197.2 532.2,198.7 535.1,200.3 538.0,201.8 540.9,203.4 543.8,204.9 546.7,206.5 549.6,208.1 552.4,209.6 555.3,211.2 558.2,212.7 561.1,214.3 564.0,215.9 566.9,217.4 569.8,219.0 572.7,220.6 575.6,222.1 578.4,223.7 581.3,225.3 584.2,226.9 587.1,228.4 590.0,230.0" fill="none" stroke="#4c8bf5" stroke-width="2.5"/><polyline points="70.0,50.0 72.9,50.0 75.8,50.1 78.7,50.2 81.6,50.4 84.4,50.7 87.3,51.0 90.2,51.3 93.1,51.7 96.0,52.2 98.9,52.7 101.8,53.3 104.7,53.9 107.6,54.6 110.4,55.3 113.3,56.1 116.2,56.9 119.1,57.8 122.0,58.7 124.9,59.7 127.8,60.7 130.7,61.8 133.6,62.9 136.4,64.0 139.3,65.2 142.2,66.5 145.1,67.8 148.0,69.1 150.9,70.5 153.8,71.9 156.7,73.3 159.6,74.8 162.4,76.3 165.3,77.9 168.2,79.5 171.1,81.1 174.0,82.7 176.9,84.4 179.8,86.1 182.7,87.9 185.6,89.6 188.4,91.4 191.3,93.3 194.2,95.1 197.1,97.0 200.0,98.9 202.9,100.8 205.8,102.7 208.7,104.6 211.6,106.6 214.4,108.6 217.3,110.5 220.2,112.5 223.1,114.5 226.0,116.6 228.9,118.6 231.8,120.6 234.7,122.6 237.6,124.7 240.4,126.7 243.3,128.8 246.2,130.8 249.1,132.8 252.0,134.9 254.9,136.9 257.8,138.9 260.7,140.9 263.6,143.0 266.4,145.0 269.3,147.0 272.2,149.0 275.1,150.9 278.0,152.9 280.9,154.8 283.8,156.8 286.7,158.7 289.6,160.6 292.4,162.5 295.3,164.3 298.2,166.2 301.1,168.0 304.0,169.8 306.9,171.6 309.8,173.4 312.7,175.1 315.6,176.8 318.4,178.5 321.3,180.2 324.2,181.8 327.1,183.4 330.0,185.0 332.9,186.6 335.8,188.1 338.7,189.6 341.6,191.1 344.4,192.5 347.3,193.9 350.2,195.3 353.1,196.7 356.0,198.0 358.9,199.3 361.8,200.5 364.7,201.8 367.6,203.0 370.4,204.1 373.3,205.3 376.2,206.4 379.1,207.5 382.0,208.5 384.9,209.5 387.8,210.5 390.7,211.5 393.6,212.4 396.4,213.3 399.3,214.2 402.2,215.0 405.1,215.8 408.0,216.6 410.9,217.3 413.8,218.1 416.7,218.8 419.6,219.4 422.4,220.1 425.3,220.7 428.2,221.3 431.1,221.8 434.0,222.4 436.9,222.9 439.8,223.4 442.7,223.8 445.6,224.3 448.4,224.7 451.3,225.1 454.2,225.4 457.1,225.8 460.0,226.1 462.9,226.5 465.8,226.8 468.7,227.0 471.6,227.3 474.4,227.5 477.3,227.8 480.2,228.0 483.1,228.2 486.0,228.4 488.9,228.5 491.8,228.7 494.7,228.8 497.6,229.0 500.4,229.1 503.3,229.2 506.2,229.3 509.1,229.4 512.0,229.5 514.9,229.5 517.8,229.6 520.7,229.7 523.6,229.7 526.4,229.8 529.3,229.8 532.2,229.8 535.1,229.9 538.0,229.9 540.9,229.9 543.8,229.9 546.7,229.9 549.6,230.0 552.4,230.0 555.3,230.0 558.2,230.0 561.1,230.0 564.0,230.0 566.9,230.0 569.8,230.0 572.7,230.0 575.6,230.0 578.4,230.0 581.3,230.0 584.2,230.0 587.1,230.0 590.0,230.0" fill="none" stroke="#2ea043" stroke-width="2.5"/><polyline points="70.0,50.0 72.9,50.1 75.8,50.4 78.7,51.0 81.6,51.7 84.4,52.7 87.3,53.9 90.2,55.3 93.1,56.9 96.0,58.7 98.9,60.7 101.8,62.8 104.7,65.1 107.6,67.6 110.4,70.3 113.3,73.1 116.2,76.1 119.1,79.2 122.0,82.4 124.9,85.7 127.8,89.1 130.7,92.6 133.6,96.2 136.4,99.9 139.3,103.6 142.2,107.4 145.1,111.2 148.0,115.0 150.9,118.9 153.8,122.8 156.7,126.6 159.6,130.5 162.4,134.3 165.3,138.2 168.2,141.9 171.1,145.7 174.0,149.4 176.9,153.0 179.8,156.5 182.7,160.0 185.6,163.5 188.4,166.8 191.3,170.1 194.2,173.2 197.1,176.3 200.0,179.3 202.9,182.2 205.8,185.0 208.7,187.6 211.6,190.2 214.4,192.7 217.3,195.1 220.2,197.4 223.1,199.5 226.0,201.6 228.9,203.6 231.8,205.4 234.7,207.2 237.6,208.9 240.4,210.5 243.3,212.0 246.2,213.4 249.1,214.7 252.0,216.0 254.9,217.1 257.8,218.2 260.7,219.2 263.6,220.2 266.4,221.0 269.3,221.8 272.2,222.6 275.1,223.3 278.0,223.9 280.9,224.5 283.8,225.1 286.7,225.6 289.6,226.0 292.4,226.4 295.3,226.8 298.2,227.2 301.1,227.5 304.0,227.8 306.9,228.0 309.8,228.2 312.7,228.4 315.6,228.6 318.4,228.8 321.3,228.9 324.2,229.1 327.1,229.2 330.0,229.3 332.9,229.4 335.8,229.5 338.7,229.5 341.6,229.6 344.4,229.7 347.3,229.7 350.2,229.8 353.1,229.8 356.0,229.8 358.9,229.8 361.8,229.9 364.7,229.9 367.6,229.9 370.4,229.9 373.3,229.9 376.2,229.9 379.1,230.0 382.0,230.0 384.9,230.0 387.8,230.0 390.7,230.0 393.6,230.0 396.4,230.0 399.3,230.0 402.2,230.0 405.1,230.0 408.0,230.0 410.9,230.0 413.8,230.0 416.7,230.0 419.6,230.0 422.4,230.0 425.3,230.0 428.2,230.0 431.1,230.0 434.0,230.0 436.9,230.0 439.8,230.0 442.7,230.0 445.6,230.0 448.4,230.0 451.3,230.0 454.2,230.0 457.1,230.0 460.0,230.0 462.9,230.0 465.8,230.0 468.7,230.0 471.6,230.0 474.4,230.0 477.3,230.0 480.2,230.0 483.1,230.0 486.0,230.0 488.9,230.0 491.8,230.0 494.7,230.0 497.6,230.0 500.4,230.0 503.3,230.0 506.2,230.0 509.1,230.0 512.0,230.0 514.9,230.0 517.8,230.0 520.7,230.0 523.6,230.0 526.4,230.0 529.3,230.0 532.2,230.0 535.1,230.0 538.0,230.0 540.9,230.0 543.8,230.0 546.7,230.0 549.6,230.0 552.4,230.0 555.3,230.0 558.2,230.0 561.1,230.0 564.0,230.0 566.9,230.0 569.8,230.0 572.7,230.0 575.6,230.0 578.4,230.0 581.3,230.0 584.2,230.0 587.1,230.0 590.0,230.0" fill="none" stroke="#e5a828" stroke-width="2.5"/><polyline points="70.0,50.0 72.9,50.4 75.8,51.7 78.7,53.9 81.6,56.9 84.4,60.6 87.3,65.1 90.2,70.3 93.1,76.0 96.0,82.3 98.9,89.0 101.8,96.0 104.7,103.4 107.6,110.9 110.4,118.5 113.3,126.1 116.2,133.7 119.1,141.2 122.0,148.5 124.9,155.6 127.8,162.4 130.7,168.9 133.6,175.1 136.4,180.8 139.3,186.2 142.2,191.2 145.1,195.8 148.0,200.0 150.9,203.9 153.8,207.3 156.7,210.4 159.6,213.2 162.4,215.6 165.3,217.8 168.2,219.7 171.1,221.3 174.0,222.7 176.9,224.0 179.8,225.0 182.7,225.9 185.6,226.6 188.4,227.3 191.3,227.8 194.2,228.2 197.1,228.6 200.0,228.9 202.9,229.1 205.8,229.3 208.7,229.4 211.6,229.6 214.4,229.7 217.3,229.7 220.2,229.8 223.1,229.9 226.0,229.9 228.9,229.9 231.8,229.9 234.7,230.0 237.6,230.0 240.4,230.0 243.3,230.0 246.2,230.0 249.1,230.0 252.0,230.0 254.9,230.0 257.8,230.0 260.7,230.0 263.6,230.0 266.4,230.0 269.3,230.0 272.2,230.0 275.1,230.0 278.0,230.0 280.9,230.0 283.8,230.0 286.7,230.0 289.6,230.0 292.4,230.0 295.3,230.0 298.2,230.0 301.1,230.0 304.0,230.0 306.9,230.0 309.8,230.0 312.7,230.0 315.6,230.0 318.4,230.0 321.3,230.0 324.2,230.0 327.1,230.0 330.0,230.0 332.9,230.0 335.8,230.0 338.7,230.0 341.6,230.0 344.4,230.0 347.3,230.0 350.2,230.0 353.1,230.0 356.0,230.0 358.9,230.0 361.8,230.0 364.7,230.0 367.6,230.0 370.4,230.0 373.3,230.0 376.2,230.0 379.1,230.0 382.0,230.0 384.9,230.0 387.8,230.0 390.7,230.0 393.6,230.0 396.4,230.0 399.3,230.0 402.2,230.0 405.1,230.0 408.0,230.0 410.9,230.0 413.8,230.0 416.7,230.0 419.6,230.0 422.4,230.0 425.3,230.0 428.2,230.0 431.1,230.0 434.0,230.0 436.9,230.0 439.8,230.0 442.7,230.0 445.6,230.0 448.4,230.0 451.3,230.0 454.2,230.0 457.1,230.0 460.0,230.0 462.9,230.0 465.8,230.0 468.7,230.0 471.6,230.0 474.4,230.0 477.3,230.0 480.2,230.0 483.1,230.0 486.0,230.0 488.9,230.0 491.8,230.0 494.7,230.0 497.6,230.0 500.4,230.0 503.3,230.0 506.2,230.0 509.1,230.0 512.0,230.0 514.9,230.0 517.8,230.0 520.7,230.0 523.6,230.0 526.4,230.0 529.3,230.0 532.2,230.0 535.1,230.0 538.0,230.0 540.9,230.0 543.8,230.0 546.7,230.0 549.6,230.0 552.4,230.0 555.3,230.0 558.2,230.0 561.1,230.0 564.0,230.0 566.9,230.0 569.8,230.0 572.7,230.0 575.6,230.0 578.4,230.0 581.3,230.0 584.2,230.0 587.1,230.0 590.0,230.0" fill="none" stroke="#e5484d" stroke-width="2.5"/><text x="600.0" y="60.0" text-anchor="start" style="fill:#4c8bf5;font-weight:600;font-size:13px">n=1</text><text x="600.0" y="82.0" text-anchor="start" style="fill:#2ea043;font-weight:600;font-size:13px">n=4</text><text x="600.0" y="104.0" text-anchor="start" style="fill:#e5a828;font-weight:600;font-size:13px">n=16</text><text x="600.0" y="126.0" text-anchor="start" style="fill:#e5484d;font-weight:600;font-size:13px">n=64</text><text x="70.0" y="286.0" text-anchor="start" style="font-size:12px">横軸：R と V のなす角 φ。縦軸：(cos φ)ⁿ。0.5 の線との交点が半分の幅</text></svg>

$n$ はハイライトの幅を決めます。強度が頂上の半分（0.5）になる角度 $\varphi_{1/2}$ は、$(\cos\varphi_{1/2})^n=0.5$ を解いて、次のようになります。

$$
\varphi_{1/2} = \arccos\!\bigl(0.5^{1/n}\bigr) \approx \sqrt{\frac{2\ln 2}{n}}\ \text{[rad]}
$$

右側の近似は角度が小さいとき $\cos\varphi\approx e^{-\varphi^2/2}$ と見なせることから出ます（筆者の導出で、資料には書かれていません）。$n$ が 4 倍になると$\varphi_{1/2}$ は半分になります。

- $n=1$: $60^\circ$。山がとても広く拡散に近い見た目です。
- $n=4$: $32.8^\circ$。
- $n=16$: $16.7^\circ$。ゴムやプラスチックの広くぼんやりしたツヤです。
- $n=64$: $8.4^\circ$。
- $n=256$: $4.2^\circ$。金属やガラスの小さく鋭い光の点です。

Phong 自身の論文では$n$ は 1 から 10 の範囲、$W(i)$ は 10〜80% の範囲で、どちらも絵に合わせて経験的に決めたものだと書かれています（$n=1$〜$10$ は、半分の幅が $60^\circ$ から約 $23^\circ$ までの広い山です）。Blinn の 1977 年の論文は、似た式の指数について典型的な値を 50 や 60 と書いています（OCR の文字が崩れていて、数字は読み取りの結果です）。この 2 つの資料が示す指数の範囲が違うので、「正しい値」は材質と絵で決めるものです。実装では `pow(0, 0)` が不定になるのを避けるため、$n$ の下限を 1 にします。

## N·L が負のとき鏡面を出さない {#back-face}

$\mathbf{R}\cdot\mathbf{V}$ は、光が面の裏から当たっていても、正になることがあります。たとえば $\mathbf{L}$ が法線から $95^\circ$（面の裏側）、$\mathbf{V}$ が反対側へ $80^\circ$ のとき$\mathbf{N}\cdot\mathbf{L}=-0.087$ です。$n=32$ なら $(\mathbf{R}\cdot\mathbf{V})^{32}=0.330$ になり、光の当たらない面に強いハイライトが出てしまいます（C++ で計算して確かめました）。

Phong の論文は入射角が $90^\circ$ 以下の場合だけを考え、光源が表面の後ろにある場合は計算しない、という前提を置いています。実装では `n_dot_l > 0` のときだけ鏡面を足します。拡散の `saturate(n_dot_l)` は自然に 0 になりますが、鏡面は別の式なので自分で打ち切る必要があります。

この打ち切りは段差になります。$\mathbf{N}\cdot\mathbf{L}$ が 0 をまたぐ線（明暗境界）の上で、明るいハイライトが突然消える可能性があります。ただし、$n$ が大きいとそもそも境界付近でハイライトが出る向きが狭いので、目立つことは少ないです。

## DirectX 11 で組む

ここまでの式を DirectX 11 のシェーダーにします。左手系・Y-up、行ベクトル（`mul(v, M)`）、Shader Model 5.0 です。C++ 側で定数バッファを作り頂点シェーダーでワールド空間の位置と法線を作り、ピクセルシェーダーで式を評価します。

### C++ 側：定数バッファの構造体

```cpp
#include <cstring>

#include <d3d11.h>
#include <wrl/client.h>

#include "SimpleMath.h"

using DirectX::SimpleMath::Matrix;
using DirectX::SimpleMath::Vector3;
using Microsoft::WRL::ComPtr;

// 構造体の並びは HLSL の cbuffer とそろえる。float3 の後ろの float で 16 バイトに収める。
struct TransformCb {
  Matrix world;                    // モデル -> ワールド
  Matrix world_inverse_transpose;  // 法線用。非一様スケールでも面に垂直なまま
  Matrix view_proj;                // ワールド -> クリップ
};

struct LightCb {
  Vector3 direction;        // 面から光源へ向かう向き = L（正規化済み）
  float pad0;
  Vector3 color;            // リニアの光の色（1 を超えてもよい）
  float pad1;
  Vector3 camera_position;  // V を作るためのカメラのワールド位置
  float pad2;
};

struct MaterialCb {
  Vector3 diffuse_albedo;   // k_d。0〜1、リニア
  float shininess;          // n。1 以上
  Vector3 specular_color;   // k_s。ハイライトの最大の明るさ（0.1 は一例）
  float pad3;
  Vector3 ambient_color;    // k_a。影の部分の最低限の明るさ
  float pad4;
};

static_assert(sizeof(LightCb) % 16 == 0);     // 定数バッファは 16 バイトの倍数
static_assert(sizeof(MaterialCb) % 16 == 0);
```

`Matrix` と `Vector3` は SimpleMath の型で、`Matrix` は行優先の 4×4（行ベクトル規約）です。HLSL へそのまま渡すので、HLSL 側で `row_major` を付けます（付けないと転置されて読まれ変形がおかしくなります）。`float3` の直後に `float` を置くとちょうど 16 バイトに収まります。`static_assert` は詰め物の足りなさをコンパイルで見つけるために置きます。

### C++ 側：作成・更新・描画

```cpp
// 動的な定数バッファを作る。毎フレーム Map で書き換える。
template <typename T>
ComPtr<ID3D11Buffer> CreateConstantBuffer(ID3D11Device* device) {
  D3D11_BUFFER_DESC desc = {};
  desc.ByteWidth = sizeof(T);                    // 16 の倍数であること
  desc.Usage = D3D11_USAGE_DYNAMIC;              // CPU から毎フレーム書く
  desc.BindFlags = D3D11_BIND_CONSTANT_BUFFER;
  desc.CPUAccessFlags = D3D11_CPU_ACCESS_WRITE;
  ComPtr<ID3D11Buffer> buffer;
  device->CreateBuffer(&desc, nullptr, &buffer);
  return buffer;
}

template <typename T>
void UpdateConstantBuffer(ID3D11DeviceContext* context, ID3D11Buffer* buffer, const T& data) {
  D3D11_MAPPED_SUBRESOURCE mapped = {};
  context->Map(buffer, 0, D3D11_MAP_WRITE_DISCARD, 0, &mapped);  // 前の内容は捨てる
  std::memcpy(mapped.pData, &data, sizeof(T));
  context->Unmap(buffer, 0);
}

void DrawPhongObject(ID3D11DeviceContext* context, const Matrix& world, const Matrix& view,
                     const Matrix& proj, const Vector3& camera_position) {
  TransformCb transform;
  transform.world = world;
  transform.world_inverse_transpose = world.Invert().Transpose();  // 物体ごとに 1 回だけ作る
  transform.view_proj = view * proj;                               // 行ベクトルなので左から右
  UpdateConstantBuffer(context, g_transform_buffer.Get(), transform);

  LightCb light;
  light.direction = Vector3(1.0f, 2.0f, -1.0f);
  light.direction.Normalize();                 // L は長さ 1 にして渡す
  light.color = Vector3(3.0f, 3.0f, 3.0f);
  light.camera_position = camera_position;
  UpdateConstantBuffer(context, g_light_buffer.Get(), light);

  MaterialCb material;
  material.diffuse_albedo = Vector3(0.8f, 0.2f, 0.2f);
  material.shininess = 32.0f;
  material.specular_color = Vector3(0.1f, 0.1f, 0.1f);
  material.ambient_color = Vector3(0.03f, 0.03f, 0.03f);
  UpdateConstantBuffer(context, g_material_buffer.Get(), material);

  ID3D11Buffer* vs_buffers[] = {g_transform_buffer.Get()};
  context->VSSetConstantBuffers(0, 1, vs_buffers);          // b0
  ID3D11Buffer* ps_buffers[] = {g_light_buffer.Get(), g_material_buffer.Get()};
  context->PSSetConstantBuffers(1, 2, ps_buffers);          // b1, b2
  // ... 頂点バッファ、シェーダー、入力レイアウトを設定して DrawIndexed ...
}
```

`world.Invert().Transpose()` は物体ごとに C++ で 1 回だけ計算します。ピクセルシェーダーで逆行列を作るのは重すぎます。`view * proj` は行ベクトルの規約では左（ビュー）から先に掛ける順です。ビューとプロジェクションは DirectXMath の `XMMatrixLookAtLH`、`XMMatrixPerspectiveFovLH` で作ります。`Matrix::CreateLookAt` などは右手系なので使いません。`g_*_buffer` は起動時に `CreateConstantBuffer<T>` で作っておく変数（ここでは宣言を省略）です。この C++ はコンパイルしていません。

### HLSL：定数バッファ

```hlsl
cbuffer Transform : register(b0) {
  row_major float4x4 world;                    // モデル -> ワールド
  row_major float4x4 world_inverse_transpose;  // 法線をワールドへ
  row_major float4x4 view_proj;                // ワールド -> クリップ
};

cbuffer Light : register(b1) {
  float3 light_direction;  // 面から光源へ向かう向き = L
  float  pad0;
  float3 light_color;      // 光の色（リニア）
  float  pad1;
  float3 camera_position;  // ワールド空間のカメラ位置
  float  pad2;
};

cbuffer Material : register(b2) {
  float3 diffuse_albedo;   // k_d
  float  shininess;        // n
  float3 specular_color;   // k_s
  float  pad3;
  float3 ambient_color;    // k_a
  float  pad4;
};
```

HLSL の `cbuffer` は各メンバーが 16 バイトの境界をまたがないように配置されます。`float3` の次に `float` を置くと 4 つの float が 1 つの境界に収まるので、C++ の構造体とぴったり重なります。ライトとマテリアルを別のバッファにしたのは、ライトはフレームごとマテリアルは物体ごとに変わるからです（更新の頻度が違うものを分けると、書き込みが減ります）。

### HLSL：頂点シェーダー

```hlsl
struct VsInput {
  float3 position : POSITION;
  float3 normal   : NORMAL;
};

struct VsOutput {
  float4 position       : SV_POSITION;  // クリップ空間（ラスタライザ用）
  float3 world_position : TEXCOORD0;    // V を作るために、ワールドの位置が要る
  float3 world_normal   : TEXCOORD1;    // 補間される。長さは 1 からずれる
};

VsOutput VSMain(VsInput input) {
  VsOutput output;
  float4 world_pos = mul(float4(input.position, 1.0f), world);  // 位置は w = 1
  output.position = mul(world_pos, view_proj);
  output.world_position = world_pos.xyz;
  // 法線は逆転置行列で。float3x3 にキャストして、平行移動を捨てる。
  output.world_normal = mul(input.normal, (float3x3)world_inverse_transpose);
  return output;
}
```

法線は位置と違ってワールド行列では変換しません。非一様スケールがあると面に垂直でなくなるからです（[法線とライティング](../../3d/lighting-normals.md)）。補間された法線は長さが 1 からずれるので、ピクセルシェーダーで `normalize` します。

### HLSL：ピクセルシェーダー

最初に 3 つのベクトルを作ります。

```hlsl
float4 PSMain(VsOutput input) : SV_TARGET {
  float3 n = normalize(input.world_normal);   // 補間で縮んだ法線を、長さ 1 に戻す
  float3 l = normalize(light_direction);      // 念のため。定数が正規化済みなら省ける
  float3 v = normalize(camera_position - input.world_position);  // 点 -> カメラ
```

`v` は点からカメラへ向かう向きです。`camera_position - world_position` の順で逆にすると $\mathbf{V}$ が反転して、ハイライトが光源とは逆の側に出ます。ポイントライトなら `l` も画素ごとに `normalize(light_position - world_position)` で作ります。

次に、拡散と反射ベクトルを求めます。

```hlsl
  float n_dot_l = dot(n, l);
  float diffuse = saturate(n_dot_l);          // 裏から当たる光は 0

  float3 r = reflect(-l, n);                  // R = 2(N·L)N - L。-l を入れる
  float r_dot_v = saturate(dot(r, v));        // cos(φ)。90 度を超えたら 0
```

`saturate` は `max(0, min(1, x))` で$\max(0,\cdot)$ を兼ねます。cos は 1 を超えないので、上限の 1 は影響しません。

最後に、累乗をしてライトが裏から当たる面を打ち切り色を合成します。

```hlsl
  // pow(0, 0) は不定なので、n の下限を 1 にする。n_dot_l が 0 以下なら鏡面なし。
  float specular = (n_dot_l > 0.0f) ? pow(r_dot_v, max(shininess, 1.0f)) : 0.0f;

  // 環境光と拡散は物体の色を掛ける。鏡面は specular_color だけ（ハイライトは光の色）。
  float3 color = ambient_color * diffuse_albedo
               + light_color * (diffuse_albedo * diffuse + specular_color * specular);
  return float4(color, 1.0f);   // リニアのまま返す。レンダーターゲットが sRGB なら自動で補正される
}
```

拡散には物体の色を掛け鏡面には掛けないのは、Blinn が書いているとおり鏡面は表面で跳ね返った光なので、光源の色に近くなるからです（論文はハイライトが色の飽和の少ない白っぽい色になると書いています）。色付きの鏡面にするのは金属のときです。

### 完成形

??? example "Phong.hlsl の全体（Shader Model 5.0）"
    ```hlsl
    // Phong.hlsl : Phong の鏡面反射（R と V の内積）。Shader Model 5.0 / Direct3D 11。
    // 左手系・Y-up・行ベクトル（mul(v, M)）。C++ 側の SimpleMath の行列をそのまま渡すので row_major。

    cbuffer Transform : register(b0) {
      row_major float4x4 world;                   // モデル -> ワールド
      row_major float4x4 world_inverse_transpose; // 法線用（非一様スケールでも面に垂直なまま）
      row_major float4x4 view_proj;               // ワールド -> クリップ
    };

    cbuffer Light : register(b1) {
      float3 light_direction;  // 面から光源へ向かう向き（正規化済み）= L
      float  pad0;             // float3 の後ろを 16 バイト境界にそろえる詰め物
      float3 light_color;      // 光の色（リニア）
      float  pad1;
      float3 camera_position;  // ワールド空間のカメラ位置（V を作るのに使う）
      float  pad2;
    };

    cbuffer Material : register(b2) {
      float3 diffuse_albedo;   // 拡散反射の色（0〜1、リニア）
      float  shininess;        // 光沢度 n（1 以上。大きいほど鋭い）
      float3 specular_color;   // 鏡面反射の色（非金属なら白〜灰色）
      float  pad3;
      float3 ambient_color;    // 環境光（影の部分の最低限の明るさ）
      float  pad4;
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

    float4 PSMain(VsOutput input) : SV_TARGET {
      float3 n = normalize(input.world_normal);
      float3 l = normalize(light_direction);
      float3 v = normalize(camera_position - input.world_position);

      float n_dot_l = dot(n, l);
      float diffuse = saturate(n_dot_l);

      float3 r = reflect(-l, n);
      float r_dot_v = saturate(dot(r, v));
      float specular = (n_dot_l > 0.0f) ? pow(r_dot_v, max(shininess, 1.0f)) : 0.0f;

      float3 color = ambient_color * diffuse_albedo
                   + light_color * (diffuse_albedo * diffuse + specular_color * specular);
      return float4(color, 1.0f);
    }
    ```

このシェーダーは `fxc`（Windows SDK 10.0.26100.0）で、`-T vs_5_0 -E VSMain` と `-T ps_5_0 -E PSMain` の両方をコンパイルして確かめました（エラーなし）。実行した絵は確かめていません。

## 間違えたときの症状

??? failure "ハイライトが出ない"
    `reflect(l, n)` と書いています（`-l` にしていない）。$-\mathbf{R}$ が返るので、`dot(r, v)` が負になり `saturate` で 0 に切られます。`reflect(-l, n)` に直します。

??? failure "ハイライトが光源と反対側に出る"
    `v` を `world_position - camera_position` で作っています（カメラから点へ向かう向き）。または、`light_direction` を光が進む向きで渡しています。どちらも「点から出ていく向き」にそろえます。

??? failure "光の当たらない面にハイライトが出る"
    `n_dot_l > 0` の打ち切りがありません。拡散だけ `saturate` されていて鏡面は別の式なので、裏の面にも値が残ります。

??? failure "ハイライトが全体に広がって暗くなるまたは真っ白な縞になる"
    `normalize` していません。補間後の法線が縮んでいると `dot` が小さく出てハイライトが弱くなります。`l` が長さ 1 でないと$\mathbf{R}$ の長さも 1 でなくなり、cos が 1 を超えて累乗が暴れます。

??? failure "黒い点が出る（NaN）"
    `shininess` が 0 のとき `pow(0, 0)` が不定になります。定数バッファを初期化し忘れたときも起きます。`max(shininess, 1.0f)` で下限を決めます。

??? failure "拡大した物体で、ハイライトの位置がずれる"
    法線をワールド行列で変換しています。逆転置行列を使います。

## 限界：エネルギー保存・フレネル・PBR へ

Phong の式は見た目を作る式であって、物理の式ではありません。主な限界は 3 つです。

エネルギー保存をしません。$(\cos\varphi)^n$ の最大値は、$n$ によらず 1 です。上の式からハイライトの幅は $1/\sqrt{n}$ に比例するので、面積は $1/n$ に比例します。同じ $k_s$ のまま $n$ を上げると、ハイライトの総量が減って暗く見えます。逆に $n$ を下げると総量が増え$k_d + k_s$ が 1 を超えると、入ってきた以上の光が出ることにもなります。正規化の係数を付ける流儀もありますが、このページで読んだ 2 つの論文には書かれていません。

フレネルがありません。実際の表面は、浅い角度から見る（光が浅い角度で当たる）ほど反射が強くなります。Blinn の論文は入射角 $70^\circ$ で、Phong の式と実験に合う Torrance-Sparrow の式を比べ、鏡面の山が後者のほうがずっと大きく、向きも少しずれていることを示しています。$30^\circ$ ではほぼ同じでした。差が出るのは浅い角度で金属より非金属で目立つと論文は述べています。

遮蔽（マイクロファセット同士の影・マスキング）もありません。Blinn の論文は Torrance-Sparrow の鏡面を分布 $D$・遮蔽 $G$・フレネル $F$ の積として説明しています。物理ベースレンダリングの Cook-Torrance の式は、この系統で$(\cos\varphi)^n$ に当たる部分が $D$ です（[PBR](../../3d/pbr.md)）。Blinn の論文は$\cos$ の累乗は、微小面の向きの分布を表す $D$ のひとつと見なせると書いています（ただし Blinn は、この分布を$\mathbf{N}$ と $\mathbf{H}$ の角度で書いています。次のページで見ます）。

次のページ [Blinn-Phong](blinn-phong.md) で、$\mathbf{R}$ の代わりにハーフベクトル $\mathbf{H}$ を使う、安くて扱いやすい形を見ます。

## 参考資料

- Bui Tuong Phong. "Illumination for Computer Generated Pictures". Communications of the ACM, Vol. 18, No. 6, pp. 311–317, 1975. DOI: 10.1145/360825.360839
    - 読んだもの: 大学の授業のサイトに置かれたスキャン版（[PDF](https://users.cs.northwestern.edu/~ago820/cs395/Papers/Phong_1975.pdf)、7 ページ）の OCR された文字層です。
    - 読んだ範囲: 法線の補間（式 (2)）、シェーディング関数（式 (3)）、反射の向きの導出（式 (4)〜(8)）、結論（Mach band、ハードウェアの話）。
    - 読んでいない範囲: 前半の多角形モデルと Gouraud の方法の解説（拡散の式 (1) の周辺は目を通しただけ）、図、同じ内容の 1973 年の学位論文。OCR の崩れで式の細部（添え字の位置）は、本文の説明と照らして読みました。
- James F. Blinn. "Models of Light Reflection for Computer Synthesized Pictures". SIGGRAPH '77 Proceedings, pp. 192–198, 1977.
    - 読んだもの: Microsoft Research に置かれたスキャン版（[PDF](https://microsoft.com/en-us/research/wp-content/uploads/1977/01/p192-blinn.pdf)、7 ページ）の OCR された文字層です。
    - 読んだ範囲: 導入、簡単なハイライトのモデル、Torrance-Sparrow のモデルの説明、ファセットの分布、Phong との比較、結論。
    - 読めなかった範囲: 式の多くが OCR で崩れていて、読めません。G と F の式、$D$ の式、指数の換算に関する式は確かめていません。図 5〜7 は図の説明だけを読みました。
- 読んでいない資料: Gouraud（1971）、Torrance と Sparrow（1967）、Cook と Torrance（1982）。このページの$\varphi_{1/2}$ の近似式と「筆者が計算した」と書いた数値は、資料ではなくこのページの筆者の計算です。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 鏡面は$\mathbf{R}$ と $\mathbf{V}$ の角度の cos の $n$ 乗。$n$ が大きいほど鋭い
    - [x] $\mathbf{R}$ は `reflect(-L, N)`。$\mathbf{L}$ と $\mathbf{V}$ は、点から出ていく向き
    - [x] $\mathbf{N}\cdot\mathbf{L}\le 0$ では鏡面を 0 にする
    - [x] エネルギー保存・フレネル・遮蔽はない。PBR はそれを足した式

## 関連ページ

- [Blinn-Phong](blinn-phong.md)
- [Lambert](lambert.md)
- [Half Lambert](half-lambert.md)
- [Oren-Nayar](oren-nayar.md)
- [Shading Interpolation](shading-interpolation.md)
- [法線とライティング](../../3d/lighting-normals.md)
- [PBR（物理ベースレンダリング）](../../3d/pbr.md)
