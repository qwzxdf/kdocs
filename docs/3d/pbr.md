---
title: PBR（物理ベースレンダリング）
tags:
  - 3Dゲーム
---

# PBR（物理ベースレンダリング）

**PBR**（ピー・ビー・アール、Physically Based Rendering）は、光の物理的な振る舞いに沿って、陰影を計算する描画の考え方です。[法線とライティング](lighting-normals.md)のブリン・フォンは、「それっぽく見える」式を見た目を見ながら調整する方法でした。PBR では材質を物理的な意味を持つ数字（色・金属度・粗さ）で表し、どんな光の中でも破綻しない見た目を目指します。現在のほとんどのゲームエンジン（Unreal、Unity、Godot）と glTF の標準の材質が PBR です。このページはなぜその式になるのかという原理から、DX11 / HLSL での実装までをまとめます。

!!! tip "ポイント"
    - PBR の<strong>原則は 3 つ</strong>：<strong>① エネルギー保存</strong>（出る光は入る光より多くならない）、② マイクロファセット（表面は微小な鏡の集まり）、③ フレネル（浅い角度ほどよく反射する）。
    - 材質は「ベースカラー・金属度（metallic）・粗さ（roughness）」で表す（メタリック・ラフネス方式）。
    - 反射の式は Cook-Torrance：鏡面 ＝ D × G × F ÷ (4 × (N·L) × (N·V))、拡散はランバート。
    - D（法線分布）＝ハイライトの形、G（幾何減衰）＝微小な凹凸による影、F（フレネル）＝角度による反射率。
    - 金属は拡散光がなく、反射が色付き。非金属の F0 は約 0.04（ほぼ一定）。
    - 間接光（空・周囲の景色）は、IBL（環境マップ）で。これがないと PBR は真っ黒になる。
    - 計算はリニア空間、最後にトーンマッピング + ガンマ補正。色のテクスチャは sRGB、それ以外はリニア。

## なぜ PBR か

ブリン・フォンには次の問題があります。

- **エネルギー保存がない**: 光沢を上げるとハイライトが小さくなるだけで、明るさの総量が物理と合わない
- パラメータが見た目任せ: `shininess = 32` が、何を意味するのか物理的な根拠がない。ライトや環境が変わると調整し直し
- 材質がライトに依存: 「この金属はこの光なら良く見える」の職人技
- 金属の表現が苦手: 金属は拡散光がなく、反射が色付きという性質を式に持たない
- 斜めから見たときの反射が違う: 現実は浅い角度で反射が強くなる（フレネル）

PBR は物理の式をそのまま近似するので材質の数字を決めれば、どんな光の下でもそれらしくなります。アーティストとプログラマが同じ言葉（粗さ・金属度）で、話せます。

## 光の物理（ここから理解する）

### 光が表面に当たると

光が物体の表面に当たると**2 つのこと**が起きます。

<svg class="fig flow" viewBox="0 0 1065 364" role="img" aria-label="光が表面に当たったとき：表面で反射する光と、内部に入る光"><defs><marker id="fl24487" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">光が表面に当たったとき：表面で反射する光と、内部に入る光</text><line x1="127.0" y1="148.0" x2="185.0" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl24487)"/><line x1="267.0" y1="134.5" x2="410.8" y2="87.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl24487)"/><text x="338.9" y="104.7" text-anchor="middle" style="font-size:12px">一部が反射</text><line x1="267.0" y1="161.5" x2="410.8" y2="209.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl24487)"/><text x="338.9" y="179.3" text-anchor="middle" style="font-size:12px">残りが入る</text><line x1="559.5" y1="232.0" x2="694.0" y2="232.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl24487)"/><text x="626.8" y="226.0" text-anchor="middle" style="font-size:12px">散乱</text><line x1="559.5" y1="249.2" x2="791.0" y2="299.5" stroke="currentColor" stroke-width="2" marker-end="url(#fl24487)"/><text x="675.2" y="268.3" text-anchor="middle" style="font-size:12px">吸収</text><rect x="28.0" y="128.0" width="96" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="76.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">入射する光</text><circle cx="30.0" cy="130.0" r="10" fill="#4c8bf5"/><text x="30.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="188.0" y="128.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="226.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">表面</text><circle cx="190.0" cy="130.0" r="10" fill="#4c8bf5"/><text x="190.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="328.0" y="44.0" width="305" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="480.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">鏡面反射（specular） 表面ですぐ跳ね返る</text><circle cx="330.0" cy="46.0" r="10" fill="#2ea043"/><text x="330.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="404.5" y="212.0" width="152" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="480.5" y="232.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">内部へ入る（屈折）</text><circle cx="406.5" cy="214.0" r="10" fill="#e5a828"/><text x="406.5" y="214.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="697.0" y="212.0" width="340" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="867.0" y="232.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">拡散反射（diffuse） 内部で散乱して、出てくる</text><circle cx="699.0" cy="214.0" r="10" fill="#e5484d"/><text x="699.0" y="214.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text><rect x="794.0" y="296.0" width="146" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2" opacity="0.55"/><text x="867.0" y="316.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">熱になる （吸収）</text><circle cx="796.0" cy="298.0" r="10" fill="#e5484d"/><text x="796.0" y="298.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text></svg>

| 光 | 起きること | 見え方 |
| --- | --- | --- |
| 鏡面反射（specular） | 表面ですぐ跳ね返る。入射角と同じ角度で出る | ハイライト、映り込み。光の色のまま（金属以外） |
| 拡散反射（diffuse） | 内部へ入り散乱して、あらゆる方向へ出る。物体の色に染まる | 面の色・陰影 |
| 吸収 | 内部で熱になる | 色の暗さ（吸収されなかった波長が物体の色になる） |

金属は特別です。内部に入った光がすぐに吸収されてしまうので、拡散反射がありません。すべての光が鏡面反射で反射の色が金属の色（金は黄色、銅は赤みがかった色）になります。

### エネルギー保存

反射する光の合計は入ってきた光より多くならない——これが、エネルギー保存です。鏡面反射が増えれば拡散反射は減ります。

```text
入ってきた光 ＝ 鏡面反射 ＋ 拡散反射 ＋ 吸収
    1.0     ＝   F      ＋ (1 − F) × 色 ＋ 残り
```

PBR の式は鏡面と拡散の比率をフレネル `F` で決めます（`kS = F`、`kD = 1 − F`）。

## 光の量の言葉（放射量）

式に出てくる言葉を**直感的に**整理します。

| 名前 | 意味 | 例えると |
| --- | --- | --- |
| 放射束（Flux）Φ | 光源が出す光の総量（W） | 電球の明るさ（ワット数） |
| 放射照度（Irradiance）E | 面が受け取る光の量。単位面積あたり（W/m²） | 机の上の明るさ |
| 放射輝度（Radiance）L | ある方向に進む光の量。単位面積・単位立体角あたり | 目やカメラに入る光。ピクセルの色はこれ |

ピクセルの色 ＝ そのピクセルから、カメラに向かう光の放射輝度 `Lo` です。

### 半球と入射光

面に当たる光は面の上の半球のあらゆる方向から、来ます。

<svg class="fig" viewBox="0 0 601 250" role="img" aria-label="半球と入射・出射方向">
<defs><marker id="pa" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs>
<path d="M 60 200 A 180 160 0 0 1 420 200" fill="none" stroke="currentColor" stroke-width="1.5" stroke-dasharray="5 4"/>
<line x1="30" y1="200" x2="450" y2="200" stroke="currentColor" stroke-width="3"/>
<circle cx="240" cy="200" r="5" fill="currentColor"/><text x="248" y="222">点 p</text>
<line x1="240" y1="200" x2="240" y2="55" stroke="currentColor" stroke-width="2" marker-end="url(#pa)"/><text x="246" y="62">N（法線）</text>
<line x1="95" y1="105" x2="232" y2="193" stroke="currentColor" stroke-width="2" marker-end="url(#pa)"/><text x="50" y="98">入射光 Li（方向 ωi）</text>
<line x1="248" y1="193" x2="380" y2="110" stroke="currentColor" stroke-width="2" marker-end="url(#pa)"/><text x="330" y="100">出射 Lo（方向 ωo：カメラへ）</text>
<line x1="130" y1="140" x2="140" y2="165" stroke="currentColor" stroke-width="1" /><line x1="300" y1="160" x2="320" y2="120" stroke="currentColor" stroke-width="1" />
<text x="470" y="90">半球のあらゆる方向</text><text x="470" y="112">から、光が来る</text>
</svg>

### レンダリング方程式

ここまでを 1 つの式にまとめたものが、レンダリング方程式です。

$$
L_o(p,\omega_o) = L_e(p,\omega_o) + \int_{\Omega} f_r(p,\omega_i,\omega_o)\, L_i(p,\omega_i)\, (\mathbf{N}\cdot\omega_i)\, d\omega_i
$$

式に出てくる記号を、1 つずつ説明します。添え字の $o$ は out（出る）、$i$ は in（入る）の頭文字です。

- $p$: 明るさを求める、面の上の 1 点です。ピクセルに見えている面の位置に当たります。
- $\omega_o$（オメガ・アウト）: 光が出ていく方向です。長さ 1 のベクトルで、点 $p$ からカメラへ向かう向きを入れます。
- $\omega_i$（オメガ・イン）: 光が入ってくる方向です。同じく長さ 1 のベクトルで、点 $p$ から光の来る側へ向く向きを入れます。半球のあらゆる向きを取ります。
- $L_o(p,\omega_o)$: 点 $p$ から方向 $\omega_o$ へ出ていく光の量です。カメラへ向かう分が、そのままピクセルの色になります。この式で求めたいものです。
- $L_e(p,\omega_o)$: 物体自身が出す光です（発光。エミッシブ）。光らない物体では 0 です。
- $L_i(p,\omega_i)$: 方向 $\omega_i$ から点 $p$ に届く光の量です。光源から直接来る光も、ほかの物に跳ね返った光も、ここに含まれます。
- $f_r(p,\omega_i,\omega_o)$: BRDF です。方向 $\omega_i$ から入った光のうち、方向 $\omega_o$ へ出ていく割合を返します。材質の違い（ざらざら・つるつる・金属）は、ここに入ります。
- $\mathbf{N}\cdot\omega_i$: 面の法線 $\mathbf{N}$ と入射方向の内積で、入射角を $\theta$ とすると $\cos\theta$ です。斜めから来た光は、同じ面積に薄く広がって当たるので、その分だけ暗くします（ランバートの余弦則）。
- $\Omega$（オメガ大文字）: 面の上側の半球です。入射方向 $\omega_i$ が動く範囲を表します。
- $\int_{\Omega}\cdots\,d\omega_i$: 半球のすべての入射方向について、$\cdots$ の値を足し合わせます（積分）。$d\omega_i$ は、方向を細かく刻んだ 1 つ分の広がり（立体角）です。

読み方は、「出る光 ＝ 自分で出す光 ＋ 半球から入った光を、BRDF と角度の係数で重みづけして、全部足したもの」です。

#### なぜ積分になるのか

面の 1 点には、真上だけでなく、半球のあらゆる向きから光が来ます。向きごとに光の強さ $L_i$ も違います。1 つの向きだけを見て明るさを決めることはできないので、全部の向きの寄与を足すしかありません。向きは連続して無限にあるので、足し算が積分になります。

#### なぜ $\mathbf{N}\cdot\omega_i$ を掛けるのか

同じ強さの光でも、斜めから当たると、面の上では広い範囲に薄く広がります。たとえば懐中電灯を壁に斜めに当てると、光の円が楕円に伸びて、暗くなります。広がる倍率が $1/\cos\theta$ なので、面の 1 点あたりの明るさは $\cos\theta$ 倍に下がります。$\theta=0^\circ$（真上）なら 1、$60^\circ$ なら 0.5、$90^\circ$（真横）なら 0 です。$\theta$ が $90^\circ$ を超える（面の裏側から来る）光は、内積が負になるので、実装では 0 で打ち切ります（$\max(0,\mathbf{N}\cdot\omega_i)$）。

#### ゲームでの形：積分を、ライトごとの足し算にする

光源が $n$ 個の点光源やスポットライトなら、光が来る向きは $n$ 個だけです。積分は、次の足し算になります。

$$
L_o = L_e + \sum_{k=1}^{n} f_r(\omega_k,\omega_o)\, L_k\, \max(0,\mathbf{N}\cdot\omega_k)
$$

$k$ 番目のライトの向きが $\omega_k$、そのライトが届ける光の量が $L_k$ です。シェーダーでは、ライトのループの中で、この 1 項を計算して加算します。

#### 数値で追う

地の色（albedo）が 0.8 の拡散だけの面を考えます。拡散の BRDF は一定値で、$f_r = 0.8/\pi \approx 0.255$ です。光が 1 つあり、$L_k=3.0$、入射角が $60^\circ$（$\cos\theta=0.5$）とします。

$$
L_o = 0 + 0.255 \times 3.0 \times 0.5 \approx 0.38
$$

同じ光を真上（$\cos\theta=1$）から当てると 0.76 になり、ちょうど倍です。入射角を変えるだけで、明るさが $\cos\theta$ に比例して変わる様子が、ここから分かります。

ゲームではこの積分をそのまま計算できません。そこで光源が数個なら積分をライトごとの足し算にし（直接光）、空や周囲の景色からの光は事前計算（IBL）で扱います。

## BRDF（反射の割合）

**BRDF**（Bidirectional Reflectance Distribution Function：双方向反射率分布関数）は、「ある方向から入った光がある方向へどれだけ反射するか」を表す関数です。PBR は BRDF を物理的に正しい形で作ることです。

- エネルギー保存: すべての方向に反射する光の合計が入ってきた光を超えない
- 相反性: 入る方向と出る方向を入れ替えても、値が同じ（光の経路は逆にたどれる）
- 非負: 反射が負になることはない

## マイクロファセット理論

**表面は肉眼では平らでも顕微鏡で見れば、微小な凸凹**の集まりです。ひとつひとつは完全な鏡（マイクロファセット）と考えます。

<svg class="fig" viewBox="0 0 600 230" role="img" aria-label="滑らかな面と粗い面のマイクロファセット">
<defs><marker id="pb" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs>
<text x="20" y="22" class="fig-title">滑らか（roughness 小）</text>
<polyline points="20,150 70,148 120,151 170,149 220,150 270,148" fill="none" stroke="currentColor" stroke-width="3"/>
<line x1="70" y1="40" x2="120" y2="146" stroke="currentColor" stroke-width="2" marker-end="url(#pb)"/>
<line x1="125" y1="146" x2="175" y2="40" stroke="currentColor" stroke-width="2" marker-end="url(#pb)"/>
<line x1="155" y1="40" x2="190" y2="144" stroke="currentColor" stroke-width="2" marker-end="url(#pb)"/>
<line x1="195" y1="144" x2="245" y2="40" stroke="currentColor" stroke-width="2" marker-end="url(#pb)"/>
<text x="20" y="190">反射が同じ方向にそろう</text><text x="20" y="212">→ 小さく鋭いハイライト（鏡に近い）</text>
<text x="320" y="22" class="fig-title">粗い（roughness 大）</text>
<polyline points="320,150 345,125 370,160 395,120 420,158 445,128 470,162 495,122 520,156 560,130" fill="none" stroke="currentColor" stroke-width="3"/>
<line x1="350" y1="40" x2="372" y2="156" stroke="currentColor" stroke-width="2" marker-end="url(#pb)"/>
<line x1="382" y1="156" x2="340" y2="45" stroke="currentColor" stroke-width="2" marker-end="url(#pb)"/>
<line x1="420" y1="40" x2="440" y2="150" stroke="currentColor" stroke-width="2" marker-end="url(#pb)"/>
<line x1="450" y1="150" x2="520" y2="50" stroke="currentColor" stroke-width="2" marker-end="url(#pb)"/>
<line x1="490" y1="40" x2="515" y2="150" stroke="currentColor" stroke-width="2" marker-end="url(#pb)"/>
<text x="320" y="190">反射がばらばらの方向へ散る</text><text x="320" y="212">→ 広くぼんやりしたハイライト</text>
</svg>

ある方向へ光を反射できるのは、「法線がちょうど光と視線の真ん中（ハーフベクトル H）を向いている」微小な面だけです。そこで、BRDF は次の 3 つを組み合わせて作ります。

| 項 | 名前 | 何を表すか |
| --- | --- | --- |
| D | 法線分布関数 | 微小な面のうち法線が H を向いているものの割合。粗さで形が変わる |
| G | 幾何減衰（シャドウイング・マスキング） | 微小な凸凹に光が遮られる（入る光）、反射が遮られる（出る光）割合 |
| F | フレネル | 角度によって変わる反射する割合 |

## Cook-Torrance BRDF

PBR の標準の BRDF は**拡散**と鏡面の和です。

$$
f_r = k_D \cdot \frac{\mathrm{albedo}}{\pi} + k_S \cdot \frac{D \cdot G \cdot F}{4\,(\mathbf{N}\cdot\mathbf{L})(\mathbf{N}\cdot\mathbf{V})}
$$

記号を 1 つずつ説明します。

- $f_r$: BRDF 全体です。拡散の項と鏡面の項の和でできています。
- $k_D$: 拡散に回る光の割合です（0〜1）。$k_D = (1-k_S)(1-\mathrm{metallic})$ で、鏡面に使われた分を引きます。金属は光を表面で反射し切るので、$\mathrm{metallic}=1$ なら $k_D=0$（拡散なし）です。
- $k_S$: 鏡面反射に回る光の割合です。フレネル $F$ がそのまま決めるので、$k_S = F$ とします。$k_S$ と $k_D$ を足して 1 を超えないようにするのは、エネルギー保存のためです。
- $\mathrm{albedo}$: 拡散反射の色（地の色）です。RGB の各成分が 0〜1 で、「入った光のうち何割を反射するか」を表します。
- $\pi$: 拡散の項の `albedo / π` の係数です。拡散光は半球のすべての方向へ均等に出ます。その全方向を $\cos\theta$ の重みで積分すると $\pi$ になるので、あらかじめ $\pi$ で割って、反射の合計が入射を超えないようにします。
- $D$, $G$, $F$: 鏡面の 3 つの部品です。それぞれ次の節で説明します。$D$ は微小な面の向きの分布、$G$ は凸凹による遮り、$F$ は見る角度による反射率です。
- $4\,(\mathbf{N}\cdot\mathbf{L})(\mathbf{N}\cdot\mathbf{V})$: 分母の係数です。微小な面の向きの分布（$D$）を、実際の「入る光と出る光の道筋」の割合に直すための変換です。
- $\mathbf{N}$: 面の法線です。$\mathbf{L}$: 点から光源へ向かう向きです。$\mathbf{V}$: 点からカメラへ向かう向きです。どれも長さ 1 のベクトルです。内積 $\mathbf{N}\cdot\mathbf{L}$ は、斜めの度合いを表します。

分母の $(\mathbf{N}\cdot\mathbf{L})$ や $(\mathbf{N}\cdot\mathbf{V})$ が 0 に近づくと、割り算の結果が発散します。実装では、小さい値（例: 0.0001）で下から押さえます。

#### 拡散と鏡面を分ける理由

光が面に当たると、一部は表面でそのまま跳ね返ります（鏡面）。残りは面の内側へ入り、中で散らばってから、あちこちの向きへ出てきます（拡散）。拡散の光は、出てくる向きが見る角度に依らず、ほぼ均等です。そのため、拡散の BRDF は定数 $\mathrm{albedo}/\pi$ で済みます。鏡面の光は、見る向きと光の向きの関係で、強さが大きく変わります。だから $D$・$G$・$F$ という複雑な項が要ります。

#### 数値で追う

非金属（$\mathrm{metallic}=0$）で、真正面から見たときの $F=F_0=0.04$ とします。このとき $k_S=0.04$ で、$k_D=(1-0.04)\times 1=0.96$ です。つまり、入った光の 4% が鏡面で跳ね返り、96% が拡散の側へ回ります。拡散の項は $0.96\times 0.8/\pi \approx 0.244$ です。鏡面の項は、$D$・$G$ の値が決まってから、同じ形で足します。

### D：法線分布関数（GGX）

GGX（Trowbridge-Reitz）は、現在の標準です。ハイライトのすそが長い（中心が鋭く、周りになだらかに広がる）のが実際の材質と合います。

$$
D(h) = \frac{\alpha^2}{\pi\left((\mathbf{N}\cdot\mathbf{H})^2(\alpha^2-1)+1\right)^2} \qquad \alpha = \mathrm{roughness}^2
$$

- $D(h)$: 微小な面のうち、法線がハーフベクトル $h$ の向きを向いているものの密度です。値が大きいほど、その向きの微小面が多く、反射が強くなります。
- $\mathbf{H}$（ハーフベクトル）: $\mathbf{L}$ と $\mathbf{V}$ の真ん中の向きで、$\mathbf{H} = \dfrac{\mathbf{L}+\mathbf{V}}{\lVert \mathbf{L}+\mathbf{V}\rVert}$ です。微小面の法線が $\mathbf{H}$ を向いているときだけ、光が $\mathbf{L}$ から $\mathbf{V}$ へ鏡のように反射します。
- $\mathbf{N}\cdot\mathbf{H}$: 面の法線とハーフベクトルの一致の度合いです。1 で完全に一致（ハイライトの中心）で、離れるほど小さくなります。
- $\alpha$: 粗さの係数です。$\alpha = \mathrm{roughness}^2$ と二乗するのは、roughness を 0〜1 で動かしたときの見た目の変化を、なるべく均等にするためです（Disney の方式）。
- $\pi$: 分母の $\pi$ は、半球全体で $D$ を積分したときの正規化の係数です。
- $\alpha^2-1$: $\alpha$ が 1 より小さいので負の値で、$\mathbf{N}\cdot\mathbf{H}$ が 1 から離れるほど分母が大きくなり、$D$ が下がります。

roughness が小さいと、$\mathbf{N}\cdot\mathbf{H}=1$ の周りだけがとても大きい値になり、小さく鋭いハイライトになります。大きいと、広い範囲でなだらかになり、広くぼやけたハイライトになります。

#### 数値で追う

$\mathbf{N}\cdot\mathbf{H}=1$（ハイライトの中心）と、$0.9$（少し外れた所。角度で約 $26^\circ$）で比べます。

- roughness $=0.5$ のとき、$\alpha=0.25$ です。中心で $D\approx 5.1$、$0.9$ の所で $D\approx 0.34$ になります。中心の約 15 分の 1 まで下がります。
- roughness $=0.1$ のとき、$\alpha=0.01$ です。中心で $D\approx 3{,}183$、$0.9$ の所で $D\approx 0.0009$ になります。中心のほぼ 360 万分の 1 です。

つるつるな面ほど、中心の値が桁違いに大きく、少し外れるだけで、ほぼ 0 になります。小さくて、眩しいハイライトになる理由が、この数字です。この値が HDR のまま画面に出るので、トーンマッピング（後の節）が必要になります。

### G：幾何減衰（Smith + Schlick-GGX）

微小な凸凹で入る光が隣の山に隠れ（シャドウイング）、出る光が隠れる（マスキング）ことを表します。入る側と出る側を別々に計算して、掛け合わせます（Smith）。

$$
G = G_1(\mathbf{N}\cdot\mathbf{L})\, G_1(\mathbf{N}\cdot\mathbf{V}) \qquad G_1(x) = \frac{x}{x(1-k)+k} \qquad k = \frac{(\mathrm{roughness}+1)^2}{8}\ \text{（直接光）}
$$

- $G$: 遮られずに残る光の割合です（0〜1）。入る光の遮り $G_1(\mathbf{N}\cdot\mathbf{L})$ と、出る光の遮り $G_1(\mathbf{N}\cdot\mathbf{V})$ を、別々に求めて掛け合わせます（Smith の方法）。
- $G_1(x)$: 1 方向ぶんの遮られにくさです。引数 $x$ には $\mathbf{N}\cdot\mathbf{L}$ か $\mathbf{N}\cdot\mathbf{V}$ を入れます。$x$ が小さい（浅い角度）ほど、微小な山に隠れやすいので、$G_1$ は小さくなります。$x=1$（真正面）なら、どの $k$ でも $G_1=1$ です。
- $k$: 粗さから決める係数です。直接光では $k=(\mathrm{roughness}+1)^2/8$、IBL では $k=\mathrm{roughness}^2/2$ を使います（Epic Games の近似）。roughness が大きいほど $k$ が大きく、全体に遮られやすくなります。
- $\mathrm{roughness}$: 材質の粗さです。0 がつるつる、1 がざらざらです。

#### 数値で追う

roughness $=0.5$ のとき、直接光の $k=(0.5+1)^2/8=0.28125$ です。

- $x=1$（真正面）では、$G_1 = 1/(0.71875+0.28125) = 1$ です。遮られません。
- $x=0.2$（約 $78^\circ$ の浅い角度）では、$G_1 = 0.2/(0.2\times 0.71875+0.28125) \approx 0.47$ です。半分近くが遮られます。
- $x=0.05$（約 $87^\circ$）では、$G_1\approx 0.16$ です。ほとんどが遮られます。

入る光と出る光の両方が浅い角度なら、$G$ は 2 つの $G_1$ の積なので、さらに小さくなります。ふちが暗く落ちる理由は、ここにあります。

### F：フレネル（Schlick の近似）

フレネルは「浅い角度で見るほど反射が強くなる」現象です。水面を真上から見ると透けますが、遠くの水面は空を鏡のように映します。

$$
F = F_0 + (1-F_0)\,\bigl(1-(\mathbf{H}\cdot\mathbf{V})\bigr)^5
$$

- $F$: その角度での反射率です（0〜1）。
- $F_0$: 真正面から見たときの反射率です。非金属は約 0.04（4%）、金属は色つきで 0.5〜1 程度です。
- $\mathbf{H}\cdot\mathbf{V}$: 視線とハーフベクトルの内積で、正面から見るほど 1 に近づきます。$1-\mathbf{H}\cdot\mathbf{V}$ は、浅い角度ほど 1 に近づく値です。
- 5 乗: 実際のフレネル方程式を安く近似する、経験的な指数です（Schlick の近似）。正面付近ではほぼ 0 のままで、浅い角度で急に立ち上がります。

#### 数値で追う

非金属で $F_0=0.04$ とします。$\mathbf{H}\cdot\mathbf{V}$ を変えながら、$F$ を計算します。

- $\mathbf{H}\cdot\mathbf{V}=1$（正面）: $F=0.04$ です。4% しか反射しません。
- $\mathbf{H}\cdot\mathbf{V}=0.5$（約 $60^\circ$）: $(1-0.5)^5=0.031$ なので、$F\approx 0.07$ です。ほとんど変わりません。
- $\mathbf{H}\cdot\mathbf{V}=0.1$（約 $84^\circ$）: $(0.9)^5=0.59$ なので、$F\approx 0.61$ です。6 割を反射します。
- $\mathbf{H}\cdot\mathbf{V}=0.02$（ほぼ真横）: $F\approx 0.91$ です。ほぼ鏡です。

正面から $60^\circ$ までは 4% から 7% でほとんど変わらず、最後の $10^\circ$ ほどで一気に 1 に近づきます。遠くの水面が空を映すのは、この立ち上がりのためです。

<svg class="fig" viewBox="0 0 679 250" role="img" aria-label="フレネル反射率の曲線">
<defs><marker id="pc" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs>
<line x1="60" y1="200" x2="520" y2="200" stroke="currentColor" stroke-width="2" marker-end="url(#pc)"/>
<line x1="60" y1="200" x2="60" y2="30" stroke="currentColor" stroke-width="2" marker-end="url(#pc)"/>
<text x="470" y="222">視線の角度（正面 → 浅い角度）</text><text x="64" y="26">反射率 F</text>
<line x1="60" y1="180" x2="500" y2="180" stroke="currentColor" stroke-dasharray="4 4" stroke-width="1"/><text x="505" y="184">F0</text>
<path d="M 60 180 C 280 178 400 170 440 120 S 490 50 500 45" fill="none" stroke="currentColor" stroke-width="3"/>
<text x="70" y="168">正面：F0（非金属は約 0.04＝4%）</text>
<text x="300" y="75">真横に近づくと、</text><text x="300" y="95">1（100%）に近づく</text>
<text x="60" y="244">非金属：真正面はほとんど反射せず、浅い角度で、鏡のようになる</text>
</svg>

- F0: 正面から見たときの反射率。物質で決まる
- `H·V`: 視線とハーフベクトルの内積。浅い角度ほど 0 に近づく
- `(1 − H·V)⁵`: 浅い角度で急に効いてくる項

## 材質：メタリック・ラフネス

材質を**3 つの数字**で表します。

| パラメータ | 範囲 | 意味 |
| --- | --- | --- |
| ベースカラー（albedo） | RGB | 非金属は拡散色、金属は反射色（F0） |
| 金属度（metallic） | 0〜1 | 0 ＝ 非金属（プラスチック・木・肌）、1 ＝ 金属。中間は錆びなど境目に使う |
| 粗さ（roughness） | 0〜1 | 0 ＝ 鏡、1 ＝ ざらざら（マット） |

### 金属と非金属

<svg class="fig" viewBox="0 0 603 220" role="img" aria-label="金属と非金属の光の振る舞い">
<defs><marker id="pd" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs>
<text x="20" y="22" class="fig-title">非金属（絶縁体）</text>
<rect x="20" y="110" width="250" height="70" fill="none" stroke="currentColor" stroke-width="2"/>
<line x1="60" y1="40" x2="120" y2="108" stroke="currentColor" stroke-width="2" marker-end="url(#pd)"/>
<line x1="120" y1="108" x2="180" y2="40" stroke="currentColor" stroke-width="2" marker-end="url(#pd)"/>
<text x="185" y="50">鏡面（白〜光の色。約 4%）</text>
<path d="M 120 108 L 150 150 L 190 128 L 235 108" fill="none" stroke="currentColor" stroke-width="2" stroke-dasharray="4 3" marker-end="url(#pd)"/>
<text x="30" y="205">内部で散乱して出る＝拡散（物体の色）</text>
<text x="320" y="22" class="fig-title">金属（導体）</text>
<rect x="320" y="110" width="250" height="70" fill="none" stroke="currentColor" stroke-width="2"/>
<line x1="360" y1="40" x2="420" y2="108" stroke="currentColor" stroke-width="2" marker-end="url(#pd)"/>
<line x1="420" y1="108" x2="480" y2="40" stroke="currentColor" stroke-width="2" marker-end="url(#pd)"/>
<text x="485" y="50">鏡面（金属の色）</text>
<text x="330" y="150">内部に入った光は、すぐ吸収される</text>
<text x="330" y="205">拡散なし。反射がほぼすべて</text>
</svg>

| | 非金属（metallic = 0） | 金属（metallic = 1） |
| --- | --- | --- |
| 拡散（diffuse） | あり（ベースカラー） | なし（0） |
| 鏡面の色（F0） | 約 0.04（無色・白）。ほぼ全物質で同じ | ベースカラー（色付き） |
| 例 | プラスチック、木、石、肌、布、ゴム | 金、銅、鉄、アルミ |

### F0 と拡散色の計算

```hlsl
float3 f0 = lerp(float3(0.04f, 0.04f, 0.04f), base_color, metallic);
float3 diffuse_color = base_color * (1.0f - metallic);
```

| 材質 | F0（リニア） | 備考 |
| --- | --- | --- |
| 非金属（標準） | 0.04 | 水・プラスチック・ガラスは約 0.02〜0.05 |
| 宝石（ダイヤモンド） | 0.17 | |
| 鉄 | (0.56, 0.57, 0.58) | |
| アルミ | (0.91, 0.92, 0.92) | |
| 金 | (1.00, 0.77, 0.34) | |
| 銅 | (0.95, 0.64, 0.54) | |

金属度は 0 か 1 に近い値にします（中間の値は錆びや汚れの境目だけに使います）。

### 材質のサンプル

<svg class="fig" viewBox="0 0 709 330" role="img" aria-label="metallic と roughness の見え方">
<defs>
<radialGradient id="d1" cx="35%" cy="30%" r="80%"><stop offset="0" stop-color="#5f8ff0"/><stop offset="0.7" stop-color="#2a4fa8"/><stop offset="1" stop-color="#101a3a"/></radialGradient>
<radialGradient id="h1" cx="35%" cy="30%" r="14%"><stop offset="0" stop-color="#ffffff" stop-opacity="1"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></radialGradient>
<radialGradient id="h2" cx="35%" cy="30%" r="28%"><stop offset="0" stop-color="#ffffff" stop-opacity="0.8"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></radialGradient>
<radialGradient id="h3" cx="35%" cy="30%" r="45%"><stop offset="0" stop-color="#ffffff" stop-opacity="0.5"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></radialGradient>
<radialGradient id="h4" cx="35%" cy="30%" r="65%"><stop offset="0" stop-color="#ffffff" stop-opacity="0.28"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></radialGradient>
<radialGradient id="m1" cx="35%" cy="30%" r="80%"><stop offset="0" stop-color="#6b5320"/><stop offset="1" stop-color="#0c0a05"/></radialGradient>
<radialGradient id="mh1" cx="35%" cy="30%" r="14%"><stop offset="0" stop-color="#ffe9a8" stop-opacity="1"/><stop offset="1" stop-color="#e6b84a" stop-opacity="0"/></radialGradient>
<radialGradient id="mh2" cx="35%" cy="30%" r="30%"><stop offset="0" stop-color="#f6d27a" stop-opacity="0.95"/><stop offset="1" stop-color="#e6b84a" stop-opacity="0"/></radialGradient>
<radialGradient id="mh3" cx="35%" cy="30%" r="55%"><stop offset="0" stop-color="#e8bd55" stop-opacity="0.85"/><stop offset="1" stop-color="#c8962c" stop-opacity="0"/></radialGradient>
<radialGradient id="mh4" cx="35%" cy="30%" r="85%"><stop offset="0" stop-color="#d9a63a" stop-opacity="0.8"/><stop offset="1" stop-color="#8a6a1c" stop-opacity="0.1"/></radialGradient>
</defs>
<text x="20" y="22" class="fig-title">上：非金属（metallic = 0）　下：金属（metallic = 1）　左 → 右：roughness 0.1 / 0.35 / 0.65 / 1.0</text>
<g>
<circle cx="90" cy="100" r="55" fill="url(#d1)"/><circle cx="90" cy="100" r="55" fill="url(#h1)"/>
<circle cx="245" cy="100" r="55" fill="url(#d1)"/><circle cx="245" cy="100" r="55" fill="url(#h2)"/>
<circle cx="400" cy="100" r="55" fill="url(#d1)"/><circle cx="400" cy="100" r="55" fill="url(#h3)"/>
<circle cx="555" cy="100" r="55" fill="url(#d1)"/><circle cx="555" cy="100" r="55" fill="url(#h4)"/>
<circle cx="90" cy="250" r="55" fill="url(#m1)"/><circle cx="90" cy="250" r="55" fill="url(#mh1)"/>
<circle cx="245" cy="250" r="55" fill="url(#m1)"/><circle cx="245" cy="250" r="55" fill="url(#mh2)"/>
<circle cx="400" cy="250" r="55" fill="url(#m1)"/><circle cx="400" cy="250" r="55" fill="url(#mh3)"/>
<circle cx="555" cy="250" r="55" fill="url(#m1)"/><circle cx="555" cy="250" r="55" fill="url(#mh4)"/>
</g>
<text x="40" y="322">小さく鋭い</text><text x="195" y="322">やや広い</text><text x="355" y="322">広くぼんやり</text><text x="500" y="322">ほぼ一面</text>
</svg>

## 直接光の計算（HLSL、DX11）

ここまでの式をそのまま HLSL にします。**ライトごとに足し算**します。

```hlsl
static const float kPi = 3.14159265359f;

float DistributionGGX(float n_dot_h, float roughness) {
  float a = roughness * roughness;
  float a2 = a * a;
  float d = n_dot_h * n_dot_h * (a2 - 1.0f) + 1.0f;
  return a2 / (kPi * d * d);
}

float GeometrySchlickGGX(float n_dot_x, float roughness) {
  float r = roughness + 1.0f;
  float k = (r * r) / 8.0f;
  return n_dot_x / (n_dot_x * (1.0f - k) + k);
}

float GeometrySmith(float n_dot_v, float n_dot_l, float roughness) {
  return GeometrySchlickGGX(n_dot_v, roughness) * GeometrySchlickGGX(n_dot_l, roughness);
}

float3 FresnelSchlick(float h_dot_v, float3 f0) {
  return f0 + (1.0f - f0) * pow(1.0f - h_dot_v, 5.0f);
}

float3 DirectLight(float3 n, float3 v, float3 l, float3 radiance,
                   float3 albedo, float metallic, float roughness) {
  float3 h = normalize(v + l);
  float n_dot_l = max(dot(n, l), 0.0f);
  float n_dot_v = max(dot(n, v), 0.0001f);
  float n_dot_h = max(dot(n, h), 0.0f);
  float h_dot_v = max(dot(h, v), 0.0f);

  float3 f0 = lerp(float3(0.04f, 0.04f, 0.04f), albedo, metallic);

  float d = DistributionGGX(n_dot_h, roughness);
  float g = GeometrySmith(n_dot_v, n_dot_l, roughness);
  float3 f = FresnelSchlick(h_dot_v, f0);

  float3 specular = (d * g * f) / max(4.0f * n_dot_v * n_dot_l, 0.0001f);

  float3 k_d = (1.0f - f) * (1.0f - metallic);
  float3 diffuse = k_d * albedo / kPi;

  return (diffuse + specular) * radiance * n_dot_l;
}
```

- `n_dot_v` に最小値: `0` になると分母がゼロ割りになる
- roughness の下限: 0.04 程度にする（0 だとハイライトが点になって消える）
- `radiance`: ライトの色 × 強さ（ポイントライトは、距離の 2 乗で減衰させる）
- **最後の `* n_dot_l`**: レンダリング方程式の `(N·ωi)`

### ピクセルシェーダー

```hlsl
Texture2D albedo_map : register(t0);
Texture2D normal_map : register(t1);
Texture2D metal_rough_map : register(t2);
Texture2D ao_map : register(t3);
SamplerState linear_sampler : register(s0);

float4 PSMain(VsOutput input) : SV_TARGET {
  float3 albedo = albedo_map.Sample(linear_sampler, input.uv).rgb;
  float2 mr = metal_rough_map.Sample(linear_sampler, input.uv).bg;
  float metallic = mr.x;
  float roughness = max(mr.y, 0.04f);
  float ao = ao_map.Sample(linear_sampler, input.uv).r;

  float3 n = normalize(input.normal);
  float3 v = normalize(camera_position - input.world_position);

  float3 color = float3(0, 0, 0);
  for (int i = 0; i < light_count; ++i) {
    float3 l = normalize(-lights[i].direction);
    color += DirectLight(n, v, l, lights[i].color, albedo, metallic, roughness);
  }

  float3 ambient = AmbientIBL(n, v, albedo, metallic, roughness) * ao;
  color += ambient;

  return float4(color, 1.0f);
}
```

## 間接光（IBL）

**ライトの直接光だけ**では金属はほぼ真っ黒になります（拡散がなく、反射する相手が光源だけ）。実際の金属は空や周囲の景色を映すので、周囲全体からの光を考えます。これがIBL（Image Based Lighting、画像ベースのライティング）です。

環境マップ（キューブマップ。周囲 360° の景色の画像）を光源として扱います。レンダリング方程式の積分は重いので事前に計算しておきます。

<svg class="fig flow" viewBox="0 0 677 280" role="img" aria-label="IBL：重い積分を、事前計算して、テクスチャにしておく"><defs><marker id="fl52825" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">IBL：重い積分を事前計算して、テクスチャにしておく</text><line x1="202.8" y1="125.0" x2="324.7" y2="87.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl52825)"/><text x="263.8" y="100.0" text-anchor="middle" style="font-size:12px">半球で積分</text><line x1="233.0" y1="148.0" x2="291.0" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl52825)"/><text x="262.0" y="142.0" text-anchor="middle" style="font-size:12px">粗さごとにぼかす</text><line x1="455.9" y1="87.0" x2="564.0" y2="130.4" stroke="currentColor" stroke-width="2" marker-end="url(#fl52825)"/><text x="509.9" y="102.7" text-anchor="middle" style="font-size:12px">法線で引く</text><line x1="506.0" y1="148.0" x2="564.0" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl52825)"/><text x="535.0" y="142.0" text-anchor="middle" style="font-size:12px">反射方向で引く</text><line x1="445.5" y1="213.2" x2="564.0" y2="165.6" stroke="currentColor" stroke-width="2" marker-end="url(#fl52825)"/><text x="504.8" y="183.4" text-anchor="middle" style="font-size:12px">粗さ・角度で引く</text><rect x="28.0" y="128.0" width="202" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2" opacity="0.55"/><text x="129.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">環境マップ （周囲の景色）</text><circle cx="30.0" cy="130.0" r="10" fill="#4c8bf5"/><text x="30.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="297.5" y="44.0" width="202" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="398.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">拡散用 irradiance マップ</text><circle cx="299.5" cy="46.0" r="10" fill="#2ea043"/><text x="299.5" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="294.0" y="128.0" width="209" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="398.5" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">鏡面用 プリフィルタ マップ</text><circle cx="296.0" cy="130.0" r="10" fill="#2ea043"/><text x="296.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="354.5" y="212.0" width="88" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="398.5" y="232.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">BRDF LUT</text><circle cx="356.5" cy="214.0" r="10" fill="#2ea043"/><text x="356.5" y="214.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="567.0" y="128.0" width="82" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="608.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ピクセル</text><circle cx="569.0" cy="130.0" r="10" fill="#e5a828"/><text x="569.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text></svg>

### 拡散の間接光（irradiance マップ）

法線方向の半球から来る光をあらかじめ平均（積分）して、小さなキューブマップ（32×32 程度）に保存します。法線で引くだけでその向きの拡散の環境光が分かります。球面調和関数（SH）で 9 個の係数に圧縮する方法もあります。

### 鏡面の間接光（split-sum 近似）

鏡面は積分が視線に依存するのでさらに2 つに分けて、事前計算します（split-sum 近似、Epic Games）。

$$
\text{鏡面の間接光} \approx \mathrm{prefiltered}(R,\mathrm{roughness}) \times (F_0 A + B)
$$

式の記号は、次のとおりです。

- $R$: 視線を法線で反射させた向き（反射ベクトル）です。環境マップを引く向きに使います。
- $\mathrm{prefiltered}(R,\mathrm{roughness})$: 環境マップを粗さごとにぼかして、保存したものです。粗さが大きいほど、ぼかしの強い段を引きます。
- $F_0$: 真正面の反射率です。
- $A$, $B$: 視線角度 $\mathbf{N}\cdot\mathbf{V}$ と粗さから決まる 2 つの係数です。$F_0 A + B$ の形にして、フレネルの影響を後から掛けられるようにします。

| 部分 | 事前計算 | 引き方 |
| --- | --- | --- |
| prefiltered(R, roughness) | 環境マップを粗さごとにぼかして、ミップマップの各段に保存 | 反射方向 R と粗さ（ミップのレベル）で引く |
| A, B（BRDF LUT） | 視線角度 (N·V) と 粗さから、F0 の係数を求めた 2D テクスチャ | `(N·V, roughness)` で引く（材質に依らず 1 枚でよい） |

```hlsl
TextureCube irradiance_map : register(t4);
TextureCube prefilter_map : register(t5);
Texture2D brdf_lut : register(t6);

float3 AmbientIBL(float3 n, float3 v, float3 albedo, float metallic, float roughness) {
  float n_dot_v = max(dot(n, v), 0.0001f);
  float3 f0 = lerp(float3(0.04f, 0.04f, 0.04f), albedo, metallic);

  float3 k_s = f0 + (max(1.0f - roughness, f0) - f0) * pow(1.0f - n_dot_v, 5.0f);
  float3 k_d = (1.0f - k_s) * (1.0f - metallic);

  float3 diffuse = irradiance_map.Sample(linear_sampler, n).rgb * albedo * k_d;

  float3 r = reflect(-v, n);
  const float kMaxMip = 4.0f;
  float3 prefiltered = prefilter_map.SampleLevel(linear_sampler, r, roughness * kMaxMip).rgb;
  float2 brdf = brdf_lut.Sample(linear_sampler, float2(n_dot_v, roughness)).rg;
  float3 specular = prefiltered * (f0 * brdf.x + brdf.y);

  return diffuse + specular;
}
```

- 環境マップは HDR: `DXGI_FORMAT_R16G16B16A16_FLOAT`。太陽の明るさは 1 を大きく超える
- BRDF LUT: 起動時に生成（またはファイルから）。2 チャンネル（R16G16）
- 作るのはビルド時（ツール）: 実行時にやると重い。cmgen・IBLBaker・自作のツールで事前に
- AO（アンビエント オクルージョン）: 間接光を凹みで暗くする。`ao_map` を間接光だけに掛ける

## 色空間とトーンマッピング

PBR は物理的な光の量を足し算するのでリニア空間で計算します。

- 色のテクスチャ（albedo、emissive）: sRGB（ガンマ付き）で保存されている。`_SRGB` フォーマットで読めば読み込み時にリニアへ自動変換
- データのテクスチャ（法線、metallic、roughness、AO）: リニア。sRGB にしない
- 計算: すべてリニア空間
- HDR の値: 光の量は 1 を超えてよい（太陽は 100 以上など）
- トーンマッピング: HDR の値を 0〜1 の画面の範囲に収める。Reinhard、ACES など
- ガンマ補正: 最後に sRGB へ（レンダーターゲットが `_SRGB` なら自動）

```hlsl
float3 ToneMapReinhard(float3 c, float exposure) {
  c *= exposure;
  return c / (1.0f + c);
}
```

トーンマッピングを忘れると明るい所が真っ白に飛び見た目がきつくなります。

## テクスチャセット

PBR の材質は複数のテクスチャで与えます。

| テクスチャ | 内容 | 色空間 |
| --- | --- | --- |
| ベースカラー（albedo） | 拡散色 / 金属の色。影・光の情報を含めない | sRGB |
| 法線マップ | 細かな凹凸（[法線マップ](lighting-normals.md)） | リニア |
| メタリック・ラフネス | glTF では、G ＝ roughness、B ＝ metallic | リニア |
| AO（オクルージョン） | 凹みの暗さ。glTF では R | リニア |
| エミッシブ | 自己発光 | sRGB |

!!! warning "テクスチャに光の情報を焼き込まない"
    ベースカラーに影やハイライトを描き込むと PBR のライトと二重になり、不自然になります。光はライトに任せるのが PBR の約束です。

## DX11 での実装の流れ

1. 1. 定数バッファ: カメラ位置、ライト（方向・色・強さ）、材質のスカラー（metallic・roughness の倍率）
2. 2. テクスチャ（SRV）: albedo（`_SRGB`）・法線・metallic-roughness・AO を `PSSetShaderResources`
3. 3. IBL 用リソース: irradiance・prefilter（キューブマップ）・BRDF LUT をスロットに設定
4. 4. サンプラー: `MIN_MAG_MIP_LINEAR` + 異方性（[メッシュとテクスチャ](mesh-textures.md)）
5. 5. 描画先は HDR: `R16G16B16A16_FLOAT` に描いて、最後にトーンマップしてバックバッファへ
6. 6. 頂点にタンジェント: 法線マップに必要（[メッシュとテクスチャ](mesh-textures.md)）

```cpp
struct LightCB {
  Vector3 direction;
  float intensity;
  Vector3 color;
  float pad;
};

struct MaterialCB {
  Vector4 base_color_factor;
  float metallic_factor;
  float roughness_factor;
  Vector2 pad;
};
```

## ブリン・フォンとの違い

| | ブリン・フォン | PBR |
| --- | --- | --- |
| 材質の数字 | 拡散色・鏡面色・光沢（見た目任せ） | ベースカラー・金属度・粗さ（物理的な意味） |
| ハイライトの形 | `pow(N·H, 光沢)` | GGX（すそが長い） |
| 角度による反射 | なし | フレネル（浅い角度で強い） |
| エネルギー保存 | なし | あり |
| 金属 | 工夫が必要 | metallic = 1 で |
| 環境光 | 一定の色 | IBL（周囲の景色） |
| 計算量 | 軽い | 重め（ピクセルごとに多くの計算） |
| 向いている | 古い・軽い描画、スタイライズ | 写実的な描画、多くの照明条件 |

## よくあるミス

??? failure "金属が真っ黒になる"
    間接光（IBL）がありません。金属は周囲を映すので環境マップが必要です。

??? failure "色が白っぽく・暗く見える"
    ガンマ（sRGB）の扱いが間違っています。albedo は `_SRGB`、法線・metallic・roughness は、リニア。最後にトーンマッピングします。

??? failure "非金属なのに、ハイライトが色付きになる"
    `F0` をベースカラーにしています。非金属は 0.04 の無色です（`lerp(0.04, albedo, metallic)`）。

??? failure "roughness を 0 にして、ハイライトが消える・NaN になる"
    下限（0.04 程度）を設けます。分母のゼロ割りも `max(..., 0.0001)` で避けます。

??? failure "metallic が、0.5 などの中間値ばかり"
    現実の材質にはほぼ中間がありません。0 か 1 にします（境目だけ中間）。

??? failure "albedo テクスチャに影が描き込んである"
    ライトと二重になります。光の情報を除いたテクスチャにします。

??? failure "法線マップの Y が逆で、凹凸が反転する"
    DirectX 系と OpenGL 系で、Y（緑）の向きが逆です。モデルのツールの設定を確認します。

??? failure "パラメータを見た目でライトごとに調整している"
    PBR の目的に反します。材質は物理の値にしてライトの強さ・色で調整します。

## これだけ覚える

!!! abstract "まとめ"
    - [x] PBR の核はエネルギー保存・マイクロファセット・フレネル
    - [x] 材質はベースカラー・金属度・粗さ。非金属の F0 ＝ 0.04、金属は拡散なし・F0 ＝ベースカラー
    - [x] 反射は Cook-Torrance：D（GGX）× G（Smith）× F（Schlick）÷ 4(N·L)(N·V) ＋ ランバート（albedo / π）
    - [x] 直接光はライトごとの足し算、間接光は IBL（irradiance・prefilter・BRDF LUT）
    - [x] リニア空間で計算し、トーンマッピング + ガンマ補正。色は sRGB、それ以外はリニア
    - [x] roughness の下限、ゼロ割りの回避、法線の Y の向きに注意

## 関連ページ

- [3D ゲーム（目次）](index.md)
- [法線とライティング](lighting-normals.md)
- [メッシュとテクスチャ](mesh-textures.md)
- [変換と MVP](transforms-mvp.md)
- [深度とカリング](depth-culling.md)
