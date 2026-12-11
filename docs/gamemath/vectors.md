---
title: ベクトル
tags:
  - 3Dゲーム
---

# ベクトル

**ベクトル**は「向きと大きさを持つ量」です。3D ゲームでは位置、移動の速さと向きカメラの向き面の向き（法線）、光の向きなどあらゆるものをベクトルで表します。`(x, y, z)` の 3 つの数字の組でコードでは [SimpleMath](simplemath.md) の `Vector3` です。ベクトルの計算の中でゲームで特によく使うのが正規化、内積、外積の 3 つです。それぞれ「何を調べる道具か」を理解すると当たり判定、視界、反射、回転の計算が自然に書けるようになります。

!!! tip "ポイント"
    - <strong>位置</strong>も<strong>向き</strong>も同じ `(x, y, z)` で表す。意味が違うので混ぜない。
    - 正規化（長さ 1 にする）で、向きだけを取り出す。
    - 内積は「どれくらい同じ向きか」。視界（前にいるか）、明るさ射影に使う。
    - 外積は「2 つに垂直なベクトル」。法線、回転軸、左右の判定に使う。
    - 長さの比較は 2 乗のまま（`sqrt` を避ける）。速い。

## 基本 {#basics}

| 計算 | 式 | 意味 |
| --- | --- | --- |
| **足し算** | $\mathbf{a} + \mathbf{b}$ | 移動の合成。「a の後に b」 |
| 引き算 | $\mathbf{a} - \mathbf{b}$ | b から a へ向かうベクトル（b の位置から a の位置へ） |
| スカラー倍 | $k\,\mathbf{a}$ | 長さを $k$ 倍（向きは同じ。$k$ が負なら逆向き） |
| 長さ | $\lVert\mathbf{a}\rVert = \sqrt{x^2 + y^2 + z^2}$ | ベクトルの大きさ |
| 正規化 | $\mathbf{a} / \lVert\mathbf{a}\rVert$ | 長さを 1 にする（向きだけ） |
| 距離 | $\lVert\mathbf{a} - \mathbf{b}\rVert$ | 2 点間の距離 |

$\mathbf{a}, \mathbf{b}$ は 3 成分のベクトル、$(x, y, z)$ は $\mathbf{a}$ の成分、$k$ は普通の数（スカラー）、$\lVert\cdot\rVert$ は長さです。長さの式は、2D のピタゴラスの定理を、3 つ目の軸へ広げたものです。$\mathbf{a}=(1,2,2)$ なら長さは $\sqrt{1+4+4}=3$、$\mathbf{a}=(3,4,0)$ なら 5 です。$(3,4,0)$ を正規化すると $(0.6,\ 0.8,\ 0)$ で、長さは $\sqrt{0.36+0.64}=1$ になります。2 点 $(1,2,2)$ と $(0,0,0)$ の距離は 3 です。

```cpp
#include <SimpleMath.h>
using namespace DirectX::SimpleMath;

Vector3 player(1.0f, 0.0f, 2.0f);
Vector3 enemy(4.0f, 0.0f, 6.0f);

Vector3 to_enemy = enemy - player;          // プレイヤーから敵へ向かうベクトル
float distance = to_enemy.Length();          // 距離（5.0）
Vector3 direction = to_enemy;
direction.Normalize();                        // 向きだけ（長さ 1）にその場で変える

// 敵に向かって、速さ 3 で、dt 秒だけ進む
player += direction * (3.0f * dt);
```

### 位置と方向を混ぜない {#position-direction}

| 種類 | 意味 | 変換での扱い（同次座標） |
| --- | --- | --- |
| 位置（点） | 空間の中の「場所」 | w = 1。平行移動の影響を受ける。`Vector3::Transform(v, M)` |
| 方向（ベクトル） | 向きと大きさ。場所を持たない | w = 0。平行移動の影響を受けない。`Vector3::TransformNormal(v, M)` |

「敵の位置」は点、「前方向」は方向です。行列で変換するとき点は平行移動される、方向は回転だけされるという違いが出ます（[行列](matrices.md)）。

## 正規化 {#normalize}

<svg class="fig" viewBox="0 0 614 220" role="img" aria-label="正規化の図"><defs><marker id="v3" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs><text x="20" y="20" class="fig-title">正規化：向きはそのまま、長さを 1 にする</text><circle cx="140" cy="160" r="50" fill="none" stroke="currentColor" stroke-dasharray="4 4"/><text x="60" y="220">半径 1 の円</text><line x1="140" y1="160" x2="310" y2="60" stroke="currentColor" stroke-width="2" marker-end="url(#v3)" /><text x="250" y="58">v（長さ 3）</text><line x1="140" y1="160" x2="176" y2="139" stroke="currentColor" stroke-width="4" marker-end="url(#v3)" /><text x="180" y="150"></text><text x="188" y="132">v̂（長さ 1）</text><text x="340" y="100">v̂ ＝ v ÷ |v|</text><text x="340" y="128">向きだけが欲しいとき（方向・移動の向き）</text><text x="340" y="156">ゼロベクトルは割れない（長さ 0 に注意）</text></svg>

**向きだけ**が欲しいときは長さ 1 に正規化します。

```cpp
Vector3 forward = target - position;
forward.Normalize();                          // その場で正規化

Vector3 n;
(target - position).Normalize(n);             // 結果を別の変数に受ける
```

- 長さ 0 のベクトルは正規化できない: 0 で割るので、NaN になる（SimpleMath は、長さ 0 のときはそのままにする）。事前に長さを確認する
- 正規化したベクトルは長さ 1: 速さを掛けて使う（`direction * speed`）
- 移動のとき斜め移動が速くなる: $(1, 1)$ の長さは $\sqrt{2}\approx1.41$。入力ベクトルを正規化してから、速さを掛ける
- 毎回の正規化は少し重い: `sqrt` と割り算。向きが変わらないならキャッシュする

## 内積（ドット積） {#dot}

<svg class="fig" viewBox="0 0 640 230" role="img" aria-label="内積の図"><defs><marker id="v1" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs><text x="20" y="20" class="fig-title">内積：2 つの向きが、どれだけ揃っているか</text><line x1="60" y1="140" x2="200" y2="140" stroke="currentColor" stroke-width="2" marker-end="url(#v1)" /><text x="205" y="144">a</text><line x1="60" y1="140" x2="140" y2="70" stroke="currentColor" stroke-width="2" marker-end="url(#v1)" /><text x="140" y="62">b</text><path d="M 100 140 A 40 40 0 0 0 92 118" fill="none" stroke="currentColor"/><text x="100" y="128">θ</text><line x1="140" y1="70" x2="140" y2="140" stroke="currentColor" stroke-dasharray="4 4"/><line x1="60" y1="152" x2="140" y2="152" stroke="currentColor" stroke-width="4"/><text x="70" y="172">b を a に落とした長さ</text><text x="60" y="200">a · b ＝ |a| |b| cosθ（正規化していれば cosθ）</text><text x="330" y="60" class="fig-title">正：同じ向き（前方）</text><line x1="350" y1="110" x2="420" y2="110" stroke="currentColor" stroke-width="2" marker-end="url(#v1)" /><line x1="350" y1="110" x2="410" y2="80" stroke="currentColor" stroke-width="2" marker-end="url(#v1)" /><text x="430" y="114">cos > 0</text><text x="330" y="150" class="fig-title">0：直角</text><line x1="350" y1="195" x2="420" y2="195" stroke="currentColor" stroke-width="2" marker-end="url(#v1)" /><line x1="350" y1="195" x2="350" y2="150" stroke="currentColor" stroke-width="2" marker-end="url(#v1)" /><text x="430" y="199">cos = 0</text><text x="500" y="60" class="fig-title">負：逆向き（後方）</text><line x1="560" y1="110" x2="500" y2="110" stroke="currentColor" stroke-width="2" marker-end="url(#v1)" /><line x1="520" y1="110" x2="570" y2="80" stroke="currentColor" stroke-width="2" marker-end="url(#v1)" /><text x="500" y="130">cos &lt; 0</text></svg>

**内積**は 2 つのベクトルがどれくらい同じ向きを向いているかを 1 つの数字で表します。

$$
\mathbf{a}\cdot\mathbf{b} = a_x b_x + a_y b_y + a_z b_z = \lVert\mathbf{a}\rVert\,\lVert\mathbf{b}\rVert\cos\theta
$$

- $a_x, a_y, a_z$ と $b_x, b_y, b_z$: 2 つのベクトルの成分です。
- $\theta$: 2 つのベクトルの間の角度です（0〜$\pi$）。
- $\lVert\cdot\rVert$: ベクトルの長さです。

2 つの書き方は同じ値になります。左は成分ごとに掛けて足す計算で、右は長さと角度で表した意味です。右の形から、同じ向きなら $\cos0=1$ で最大、直角なら $\cos90^\circ=0$、反対向きなら $-1$ とわかります。2 つが正規化されているなら $\mathbf{a}\cdot\mathbf{b}=\cos\theta$ です。

数値で追います。$\mathbf{a}=(1,0,0)$ と $\mathbf{b}=(0.707,\ 0.707,\ 0)$（長さ 1）の内積は $0.707$ で、$\theta=\arccos0.707=45^\circ$ です。$\mathbf{b}=(0,1,0)$ なら $0$ で $90^\circ$ です。

| 内積の値（正規化済み） | 角度 | 意味 |
| --- | --- | --- |
| 1 | 0° | 完全に同じ向き |
| 0 | 90° | 直角（無関係） |
| −1 | 180° | 完全に逆向き |
| 正 | 90° 未満 | だいたい同じ向き |
| 負 | 90° より大 | だいたい逆向き |

```cpp
float dot = a.Dot(b);
```

### 内積の使いどころ

- 前にいるか・後ろにいるか: $\mathbf{f}\cdot\mathbf{d} > 0$ なら敵は前方にいる（$\mathbf{f}$ は前方向、$\mathbf{d}$ は敵への方向）
- 視野角（扇形）の判定: $\mathbf{f}\cdot\mathbf{d} > \cos(\alpha/2)$ なら視野の中（敵を発見。$\alpha$ は視野角。$\alpha=90^\circ$ なら、$\cos45^\circ\approx0.707$ より大きければ視野内）
- 明るさ（ライティング）: $\max(\mathbf{n}\cdot\mathbf{l},\ 0)$（$\mathbf{n}$ は法線、$\mathbf{l}$ は光への方向。[ライティング](../3d/lighting-normals.md)）
- 射影（あるベクトルを別のベクトルに落とす）: $(\mathbf{a}\cdot\mathbf{b})\,\mathbf{b}$（$\mathbf{b}$ が正規化済みのとき）。壁に沿った移動
- 平面からの距離: $(\mathbf{p} - \mathbf{q})\cdot\mathbf{n}$（$\mathbf{p}$ は点、$\mathbf{q}$ は平面上の点、$\mathbf{n}$ は法線。正なら表側、負なら裏側）
- 向きの近さの比較: 角度を求めずに内積の大小で比べる（$\arccos$ は重い）

```cpp
// 視野の判定：敵が前方の扇形（左右に half_angle ずつ）にいるか
bool InFieldOfView(const Vector3& self_forward, const Vector3& self_pos,
                   const Vector3& target_pos, float half_angle) {
  Vector3 to_target = target_pos - self_pos;
  to_target.Normalize();
  return self_forward.Dot(to_target) > std::cos(half_angle);   // acos を使わず、cos と比べる
}
```

### 角度を求める

```cpp
float angle = std::acos(std::clamp(a.Dot(b), -1.0f, 1.0f));   // ラジアン。誤差で範囲外にならないよう clamp
```

`acos` は重いので角度が必要なときだけ使います。判定だけなら内積のまま比べます。

<svg class="fig illust motion" data-fig="vec-dot" viewBox="0 0 780 300" role="img" aria-label="回るベクトルと内積の符号"><text x="20" y="24" class="fig-title">ベクトル b が回ると、a への射影（内積）の長さと符号が変わる</text><line x1="300.0" y1="140.0" x2="450.0" y2="140.0" stroke="#4c8bf5" stroke-width="4" /><text x="456" y="145" style="font-size:14px;fill:#4c8bf5;font-weight:700">a</text><line x1="300" y1="140" stroke="#e5aa28" stroke-width="4"><animate attributeName="x2" dur="8s" repeatCount="indefinite" values="410.0;409.7;408.9;407.6;405.7;403.4;400.5;397.1;393.3;389.0;384.3;379.1;373.6;367.7;361.5;355.0;348.2;341.2;334.0;326.6;319.1;311.5;303.8;296.2;288.5;280.9;273.4;266.0;258.8;251.8;245.0;238.5;232.3;226.4;220.9;215.7;211.0;206.7;202.9;199.5;196.6;194.3;192.4;191.1;190.3;190.0;190.3;191.1;192.4;194.3;196.6;199.5;202.9;206.7;211.0;215.7;220.9;226.4;232.3;238.5;245.0;251.8;258.8;266.0;273.4;280.9;288.5;296.2;303.8;311.5;319.1;326.6;334.0;341.2;348.2;355.0;361.5;367.7;373.6;379.1;384.3;389.0;393.3;397.1;400.5;403.4;405.7;407.6;408.9;409.7;410.0"/><animate attributeName="y2" dur="8s" repeatCount="indefinite" values="140.0;132.3;124.7;117.1;109.7;102.4;95.3;88.4;81.7;75.3;69.3;63.6;58.3;53.3;48.8;44.7;41.1;38.0;35.4;33.3;31.7;30.6;30.1;30.1;30.6;31.7;33.3;35.4;38.0;41.1;44.7;48.8;53.3;58.3;63.6;69.3;75.3;81.7;88.4;95.3;102.4;109.7;117.1;124.7;132.3;140.0;147.7;155.3;162.9;170.3;177.6;184.7;191.6;198.3;204.7;210.7;216.4;221.7;226.7;231.2;235.3;238.9;242.0;244.6;246.7;248.3;249.4;249.9;249.9;249.4;248.3;246.7;244.6;242.0;238.9;235.3;231.2;226.7;221.7;216.4;210.7;204.7;198.3;191.6;184.7;177.6;170.3;162.9;155.3;147.7;140.0"/></line><line y1="140" y2="140" stroke-width="5"><animate attributeName="stroke" dur="8s" repeatCount="indefinite" calcMode="discrete" values="#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043"/><set attributeName="x1" to="300"/><animate attributeName="x2" dur="8s" repeatCount="indefinite" values="410.0;409.7;408.9;407.6;405.7;403.4;400.5;397.1;393.3;389.0;384.3;379.1;373.6;367.7;361.5;355.0;348.2;341.2;334.0;326.6;319.1;311.5;303.8;296.2;288.5;280.9;273.4;266.0;258.8;251.8;245.0;238.5;232.3;226.4;220.9;215.7;211.0;206.7;202.9;199.5;196.6;194.3;192.4;191.1;190.3;190.0;190.3;191.1;192.4;194.3;196.6;199.5;202.9;206.7;211.0;215.7;220.9;226.4;232.3;238.5;245.0;251.8;258.8;266.0;273.4;280.9;288.5;296.2;303.8;311.5;319.1;326.6;334.0;341.2;348.2;355.0;361.5;367.7;373.6;379.1;384.3;389.0;393.3;397.1;400.5;403.4;405.7;407.6;408.9;409.7;410.0"/></line><line stroke="currentColor" stroke-dasharray="4 3" stroke-opacity="0.6"><animate attributeName="x1" dur="8s" repeatCount="indefinite" values="410.0;409.7;408.9;407.6;405.7;403.4;400.5;397.1;393.3;389.0;384.3;379.1;373.6;367.7;361.5;355.0;348.2;341.2;334.0;326.6;319.1;311.5;303.8;296.2;288.5;280.9;273.4;266.0;258.8;251.8;245.0;238.5;232.3;226.4;220.9;215.7;211.0;206.7;202.9;199.5;196.6;194.3;192.4;191.1;190.3;190.0;190.3;191.1;192.4;194.3;196.6;199.5;202.9;206.7;211.0;215.7;220.9;226.4;232.3;238.5;245.0;251.8;258.8;266.0;273.4;280.9;288.5;296.2;303.8;311.5;319.1;326.6;334.0;341.2;348.2;355.0;361.5;367.7;373.6;379.1;384.3;389.0;393.3;397.1;400.5;403.4;405.7;407.6;408.9;409.7;410.0"/><animate attributeName="x2" dur="8s" repeatCount="indefinite" values="410.0;409.7;408.9;407.6;405.7;403.4;400.5;397.1;393.3;389.0;384.3;379.1;373.6;367.7;361.5;355.0;348.2;341.2;334.0;326.6;319.1;311.5;303.8;296.2;288.5;280.9;273.4;266.0;258.8;251.8;245.0;238.5;232.3;226.4;220.9;215.7;211.0;206.7;202.9;199.5;196.6;194.3;192.4;191.1;190.3;190.0;190.3;191.1;192.4;194.3;196.6;199.5;202.9;206.7;211.0;215.7;220.9;226.4;232.3;238.5;245.0;251.8;258.8;266.0;273.4;280.9;288.5;296.2;303.8;311.5;319.1;326.6;334.0;341.2;348.2;355.0;361.5;367.7;373.6;379.1;384.3;389.0;393.3;397.1;400.5;403.4;405.7;407.6;408.9;409.7;410.0"/><animate attributeName="y1" dur="8s" repeatCount="indefinite" values="140.0;132.3;124.7;117.1;109.7;102.4;95.3;88.4;81.7;75.3;69.3;63.6;58.3;53.3;48.8;44.7;41.1;38.0;35.4;33.3;31.7;30.6;30.1;30.1;30.6;31.7;33.3;35.4;38.0;41.1;44.7;48.8;53.3;58.3;63.6;69.3;75.3;81.7;88.4;95.3;102.4;109.7;117.1;124.7;132.3;140.0;147.7;155.3;162.9;170.3;177.6;184.7;191.6;198.3;204.7;210.7;216.4;221.7;226.7;231.2;235.3;238.9;242.0;244.6;246.7;248.3;249.4;249.9;249.9;249.4;248.3;246.7;244.6;242.0;238.9;235.3;231.2;226.7;221.7;216.4;210.7;204.7;198.3;191.6;184.7;177.6;170.3;162.9;155.3;147.7;140.0"/><set attributeName="y2" to="140"/></line><circle r="6" fill="#e5aa28"><animate attributeName="cx" dur="8s" repeatCount="indefinite" values="410.0;409.7;408.9;407.6;405.7;403.4;400.5;397.1;393.3;389.0;384.3;379.1;373.6;367.7;361.5;355.0;348.2;341.2;334.0;326.6;319.1;311.5;303.8;296.2;288.5;280.9;273.4;266.0;258.8;251.8;245.0;238.5;232.3;226.4;220.9;215.7;211.0;206.7;202.9;199.5;196.6;194.3;192.4;191.1;190.3;190.0;190.3;191.1;192.4;194.3;196.6;199.5;202.9;206.7;211.0;215.7;220.9;226.4;232.3;238.5;245.0;251.8;258.8;266.0;273.4;280.9;288.5;296.2;303.8;311.5;319.1;326.6;334.0;341.2;348.2;355.0;361.5;367.7;373.6;379.1;384.3;389.0;393.3;397.1;400.5;403.4;405.7;407.6;408.9;409.7;410.0"/><animate attributeName="cy" dur="8s" repeatCount="indefinite" values="140.0;132.3;124.7;117.1;109.7;102.4;95.3;88.4;81.7;75.3;69.3;63.6;58.3;53.3;48.8;44.7;41.1;38.0;35.4;33.3;31.7;30.6;30.1;30.1;30.6;31.7;33.3;35.4;38.0;41.1;44.7;48.8;53.3;58.3;63.6;69.3;75.3;81.7;88.4;95.3;102.4;109.7;117.1;124.7;132.3;140.0;147.7;155.3;162.9;170.3;177.6;184.7;191.6;198.3;204.7;210.7;216.4;221.7;226.7;231.2;235.3;238.9;242.0;244.6;246.7;248.3;249.4;249.9;249.9;249.4;248.3;246.7;244.6;242.0;238.9;235.3;231.2;226.7;221.7;216.4;210.7;204.7;198.3;191.6;184.7;177.6;170.3;162.9;155.3;147.7;140.0"/></circle><text x="180" y="48" style="font-size:13px;fill:#e5aa28;font-weight:700">b（回る）</text><text x="500" y="70" style="font-size:13px;">内積 a·b（符号つきの長さ）</text><line x1="500.0" y1="100.0" x2="700.0" y2="100.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.4"/><line x1="560.0" y1="90.0" x2="560.0" y2="110.0" stroke="currentColor" stroke-width="2" /><text x="548" y="126" style="font-size:12px;">0</text><rect y="94" height="12"><animate attributeName="x" dur="8s" repeatCount="indefinite" values="560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;554.8;544.3;534.0;523.7;513.6;503.8;494.2;485.0;476.1;467.7;459.6;452.1;445.1;438.6;432.8;427.6;423.0;419.0;415.8;413.3;411.5;410.4;410.0;410.4;411.5;413.3;415.8;419.0;423.0;427.6;432.8;438.6;445.1;452.1;459.6;467.7;476.1;485.0;494.2;503.8;513.6;523.7;534.0;544.3;554.8;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0;560.0"/><animate attributeName="width" dur="8s" repeatCount="indefinite" values="150.0;149.6;148.5;146.7;144.2;141.0;137.0;132.4;127.2;121.4;114.9;107.9;100.4;92.3;83.9;75.0;65.8;56.2;46.4;36.3;26.0;15.7;5.2;5.2;15.7;26.0;36.3;46.4;56.2;65.8;75.0;83.9;92.3;100.4;107.9;114.9;121.4;127.2;132.4;137.0;141.0;144.2;146.7;148.5;149.6;150.0;149.6;148.5;146.7;144.2;141.0;137.0;132.4;127.2;121.4;114.9;107.9;100.4;92.3;83.9;75.0;65.8;56.2;46.4;36.3;26.0;15.7;5.2;5.2;15.7;26.0;36.3;46.4;56.2;65.8;75.0;83.9;92.3;100.4;107.9;114.9;121.4;127.2;132.4;137.0;141.0;144.2;146.7;148.5;149.6;150.0"/><animate attributeName="fill" dur="8s" repeatCount="indefinite" calcMode="discrete" values="#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#e5484d;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043;#2ea043"/></rect><text x="500" y="160" style="font-size:12px;">緑：同じ向き（正）／赤：反対向き（負）</text><text x="500" y="182" style="font-size:12px;">直角になる瞬間に長さが 0 になる</text><text x="20" y="286" style="font-size:12px;">内積 ＝ |a||b|cos θ。b が a と直角になると 0、反対側へ回ると負になる</text></svg>

内積は「a の方向への b の射影の長さ（符号つき）」です。同じ向きなら正、直角なら 0、反対向きなら負になります。

## 外積（クロス積） {#cross}

<svg class="fig" viewBox="0 0 577 230" role="img" aria-label="外積の図"><defs><marker id="v2" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs><text x="20" y="20" class="fig-title">外積：2 つのベクトルに垂直なベクトル</text><polygon points="60,190 260,190 320,130 120,130" fill="rgba(76,139,245,0.2)" stroke="currentColor"/><line x1="150" y1="165" x2="250" y2="165" stroke="currentColor" stroke-width="2" marker-end="url(#v2)" /><text x="255" y="170">a</text><line x1="150" y1="165" x2="200" y2="135" stroke="currentColor" stroke-width="2" marker-end="url(#v2)" /><text x="204" y="132">b</text><line x1="150" y1="165" x2="150" y2="55" stroke="currentColor" stroke-width="3" marker-end="url(#v2)" /><text x="158" y="60">a × b（面に垂直）</text><text x="340" y="80">左手系：a から b へ、左手の指を</text><text x="340" y="100">曲げたとき、親指の向き</text><text x="340" y="140">順番を逆にすると（b × a）</text><text x="340" y="160">向きが逆になる</text><text x="340" y="195" class="fig-title">使いどころ：面の法線、左右の判定</text></svg>

**外積**は 2 つのベクトルの両方に垂直なベクトルを作ります。

$$
\mathbf{a}\times\mathbf{b} = (a_y b_z - a_z b_y,\ \ a_z b_x - a_x b_z,\ \ a_x b_y - a_y b_x)
$$

各成分は、「自分以外の 2 軸」の掛け算の差です。X 成分は Y と Z、Y 成分は Z と X、Z 成分は X と Y を使います。$\mathbf{a}=(1,0,0),\ \mathbf{b}=(0,1,0)$ なら、$(0\cdot0-0\cdot1,\ 0\cdot0-1\cdot0,\ 1\cdot1-0\cdot0)=(0,\ 0,\ 1)$ で、X と Y の両方に垂直な Z 軸になります。順序を逆にして $\mathbf{b}\times\mathbf{a}$ なら $(0,0,-1)$ です。

- 結果は a と b の両方に垂直: 面の法線、回転軸に使える
- 長さは $\lVert\mathbf{a}\rVert\lVert\mathbf{b}\rVert\sin\theta$: 2 つの作る平行四辺形の面積
- 順序で向きが逆（$\mathbf{a}\times\mathbf{b} = -(\mathbf{b}\times\mathbf{a})$）: 右手系と左手系で幾何的な向きが逆になる（このサイトは左手系。[座標系](coordinate-systems.md)）
- 同じ向きならゼロ: 平行な 2 つの外積は 0

```cpp
Vector3 normal = edge1.Cross(edge2);     // 三角形の法線（正規化して使う）
```

### 外積の使いどころ

- 三角形の法線: $(\mathbf{v}_1 - \mathbf{v}_0)\times(\mathbf{v}_2 - \mathbf{v}_0)$（正規化する。時計回りが表の三角形で表を向く）
- 右方向を求める: `上方向.Cross(前方向)` で、右方向（左手系）。カメラの 3 軸を作る
- 回転軸: `今の向き.Cross(目標の向き)` が回転軸。内積が回転角の `cos`
- 左右の判定（2D）: 外積の Y 成分の符号で、目標が左にあるか右にあるか
- 面積: 三角形の面積 ＝ $\lVert\mathbf{e}_1\times\mathbf{e}_2\rVert / 2$（$\mathbf{e}_1, \mathbf{e}_2$ は 2 辺。$(2,0,0)$ と $(0,3,0)$ なら外積が $(0,0,6)$ で、面積は 3）
- トルク（物理）: 腕 $\times$ 力

```cpp
// 左手系・Y-up・+Z が前：上方向 × 前方向 ＝ 右方向
Vector3 right = kUp.Cross(kForward);   // (0,1,0) × (0,0,1) = (1,0,0)
```

このサイトの左手系では `上 × 前 = 右` になります（右手系では `前 × 上 = 右`。順番が逆です）。

## 反射と射影 {#reflect}

<svg class="fig" viewBox="0 0 560 230" role="img" aria-label="反射の図"><defs><marker id="v4" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs><text x="20" y="20" class="fig-title">反射：壁に当たって跳ね返る向き</text><line x1="40" y1="180" x2="320" y2="180" stroke="currentColor" stroke-width="3"/><text x="330" y="184">壁</text><line x1="180" y1="180" x2="180" y2="90" stroke="currentColor" stroke-width="2" marker-end="url(#v4)" /><text x="188" y="98">n（法線）</text><line x1="70" y1="80" x2="176" y2="176" stroke="currentColor" stroke-width="3" marker-end="url(#v4)" /><text x="40" y="70">v（入る向き）</text><line x1="184" y1="176" x2="290" y2="80" stroke="currentColor" stroke-width="3" marker-end="url(#v4)" /><text x="250" y="70">r（反射した向き）</text><text x="340" y="100">r ＝ v − 2 (v · n) n</text><text x="340" y="128">入射角と、反射角が等しい</text></svg>

| 計算 | 式（$\mathbf{n}$ は正規化した法線） | 使いどころ |
| --- | --- | --- |
| **反射** | $\mathbf{r} = \mathbf{v} - 2(\mathbf{v}\cdot\mathbf{n})\,\mathbf{n}$ | 壁で跳ね返る弾、鏡面反射 |
| 射影（$\mathbf{n}$ 方向の成分） | $(\mathbf{v}\cdot\mathbf{n})\,\mathbf{n}$ | 斜面に沿った速度の成分 |
| 平面への射影（$\mathbf{n}$ 方向の成分を引く） | $\mathbf{v} - (\mathbf{v}\cdot\mathbf{n})\,\mathbf{n}$ | 壁に沿って滑る（壁ずり） |

$(\mathbf{v}\cdot\mathbf{n})\mathbf{n}$ は、$\mathbf{v}$ のうち法線方向の成分です。壁ずりは、これを 1 回引いて法線方向を消します。反射は、2 回引くので、法線方向の成分が反転します。$\mathbf{v}=(1,-1,0)$（右下へ進む）が、床 $\mathbf{n}=(0,1,0)$ に当たると、$\mathbf{v}\cdot\mathbf{n}=-1$ で、反射は $(1,-1,0)+2(0,1,0)=(1,1,0)$（右上）、壁ずりは $(1,-1,0)+(0,1,0)=(1,0,0)$（床に沿って右）です。

```cpp
// 反射ベクトル
Vector3 reflected = Vector3::Reflect(velocity, wall_normal);

// 壁ずり：壁の法線方向の成分を引く
Vector3 slide = velocity - wall_normal * velocity.Dot(wall_normal);
```

## 補間 {#lerp}

<svg class="fig" viewBox="0 0 594 200" role="img" aria-label="線形補間の図"><defs><marker id="v5" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs><text x="20" y="20" class="fig-title">線形補間：a から b へ、t の割合だけ進む</text><line x1="60" y1="110" x2="480" y2="110" stroke="currentColor" stroke-width="2"/><circle cx="60" cy="110" r="6" fill="currentColor"/><text x="48" y="138">t=0</text><circle cx="165" cy="110" r="6" fill="currentColor"/><text x="153" y="138">t=0.25</text><circle cx="270" cy="110" r="6" fill="currentColor"/><text x="258" y="138">t=0.5</text><circle cx="480" cy="110" r="6" fill="currentColor"/><text x="468" y="138">t=1</text><text x="60" y="90">a</text><text x="470" y="90">b</text><text x="60" y="175">Lerp(a, b, t) ＝ a ＋ (b − a) × t　　t を 0 → 1 に動かすと、なめらかに移動する</text></svg>

| 方法 | 式 | 使いどころ |
| --- | --- | --- |
| <strong>線形補間（lerp）</strong> | $\mathbf{a} + (\mathbf{b} - \mathbf{a})\,t$（$t$ は 0〜1） | 位置・色・値のなめらかな変化 |
| 正規化付き線形補間（nlerp） | lerp してから正規化 | 向きの簡易補間（速いが速度が一定にならない） |
| 球面線形補間（slerp） | 球面上を一定の速さで | 向き（クォータニオン）の補間（[回転](rotation.md)） |

```cpp
Vector3 p = Vector3::Lerp(a, b, t);   // 位置の補間
```

`t` を毎フレーム少しずつ増やすとアニメーションになります。`Lerp(current, target, 0.1f)` を毎フレーム呼ぶとターゲットに指数的に近づく（カメラの追従で定番。ただしフレームレートに依存するので、`1 - exp(-k * dt)` を `t` に使うのがより正確です）。

## 要素ごとの演算（Min / Max / Clamp） {#componentwise}

`Min`・`Max`・`Clamp` はベクトルの **x、y、z を別々に**計算します（要素ごと）。長さや向きで比べるのではありません。

```cpp
Vector3 a(1, 5, 3);
Vector3 b(4, 2, 6);

Vector3 lo = Vector3::Min(a, b);          // (1, 2, 3)  各成分の小さい方
Vector3 hi = Vector3::Max(a, b);          // (4, 5, 6)  各成分の大きい方
Vector3 c = Vector3::Clamp(a, Vector3(0, 0, 0), Vector3(3, 3, 3));   // (1, 3, 3)  各成分を範囲に収める
```

- 箱（AABB）の範囲を求める: 全頂点の `Min` と `Max` が、箱の両端になる（[3D の衝突判定](../3d/collision-3d.md)）
- 位置を範囲内に収める: `Clamp(position, world_min, world_max)` で、マップの外に出さない
- 色の範囲を収める: `Clamp(color, 0, 1)`

## 長さの比較は 2 乗で {#distance}

距離を**比べるだけ**なら `sqrt` を避けて、2 乗のまま比べます。

```cpp
// 遅い：sqrt が入る
if (Vector3::Distance(a, b) < 5.0f) { ... }

// 速い：2 乗のまま比べる（5 の 2 乗は 25）
if (Vector3::DistanceSquared(a, b) < 5.0f * 5.0f) { ... }
```

当たり判定や範囲判定のように何度も呼ぶ場所では、効果があります（[アルゴリズムとデータ構造](../optimize/algorithms.md)）。

## 浮動小数点の誤差

- **`==` で比べない**: `1.0f` と `0.1f * 10` が、ちょうど等しいとは限らない。差が小さい（イプシロン以内）かで判定
- 長さ 0 の正規化: NaN が出る（またはそのまま）。長さを確認
- 正規化し直す: 計算を重ねると長さが 1 からずれる。回転ベクトル・クォータニオンはときどき正規化する
- 大きな座標で精度が落ちる: `float` は、原点から遠いほど粗くなる。広い世界では原点を動かす（フローティング オリジン）か `double`

## ゲームでの使いどころ

- 敵がプレイヤーを追いかける: $\dfrac{\mathbf{p} - \mathbf{e}}{\lVert\mathbf{p} - \mathbf{e}\rVert}\,s\,\Delta t$（$\mathbf{p}$ はプレイヤー、$\mathbf{e}$ は敵、$s$ は速さ）
- 敵の視界: 内積と視野角の `cos`（＋距離は 2 乗比較）＋レイキャスト
- 壁にぶつかって滑る: 壁の法線方向の成分を引く
- 弾が壁で跳ね返る: 反射ベクトル
- 斜面の向きにキャラを合わせる: 法線から、外積で右方向を作る
- カメラの右・上・前方向: 外積で互いに垂直な 3 方向を作る
- 範囲内の敵を探す: 距離の 2 乗の比較

## よくあるミス

??? failure "位置と方向を同じ扱いにする"
    点（位置）を方向のように平行移動なしで変換すると、位置がずれます。方向を点のように変換すると向きが狂います。`Transform`（位置）と `TransformNormal`（方向）を使い分けます。

??? failure "正規化していないベクトルで、内積を `cos` として使う"
    内積が `cos θ` になるのは、両方が長さ 1 のときだけです。長さがあると値が大きくなり判定がずれます。

??? failure "長さ 0 のベクトルを正規化して、NaN になる"
    停止中の速度、同じ位置の 2 点の差などで起きます。NaN はほかの値にも伝染し、画面が消えます。事前に長さを確認します。

??? failure "斜め移動が速い"
    `(1, 0)` と `(1, 1)` で長さが違います。入力を正規化してから速さを掛けます。

??? failure "外積の順序を逆にして、法線が裏向きになる"
    `a.Cross(b)` と `b.Cross(a)` は逆向きです。座標系（右手 / 左手）でも幾何的な向きが変わります。結果を見て反転します。

??? failure "`Normalize()` の戻り値を使おうとする"
    SimpleMath の `Normalize()` は、その場で書き換え戻り値はありません。別の変数に受けるなら `v.Normalize(result)` です。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 正規化 ＝ 向きだけ。長さ 0 に注意。斜め移動は正規化してから速さを掛ける
    - [x] 内積 ＝ 同じ向きの度合い（正規化すれば $\cos\theta$）。前後・視野・明るさ・射影
    - [x] 外積 ＝ 両方に垂直なベクトル。法線・右方向・回転軸
    - [x] 位置は `Transform`、方向は `TransformNormal`。混ぜない
    - [x] 距離の比較は2 乗のまま。`==` で比べず誤差を考える

## 関連ページ

- [3D ゲーム（目次）](../3d/index.md)
- [SimpleMath](simplemath.md)
- [座標系](coordinate-systems.md)
- [行列](matrices.md)
- [法線とライティング](../3d/lighting-normals.md)
