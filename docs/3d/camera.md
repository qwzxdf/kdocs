---
title: カメラ
tags:
  - 3Dゲーム
---

# カメラ

3D ゲームの**カメラ**は「3D の世界をどこから、どの向きで見るか」を決める部品です。実は 3D のカメラは描画の世界には存在しません。実際に動いているのは世界のほうです。カメラが右に動くのは「世界全体が左に動く」のと同じです。そこでビュー行列が「世界をカメラが原点・正面を向いた座標に直す」変換をします（[MVP 変換](transforms-mvp.md)）。このページはビュー行列の作り方（LookAt）とゲームでよく使うカメラの動かし方（FPS カメラ、軌道カメラ、追従カメラ）、カメラの演出（揺れ滑らかな追従）を説明します。

!!! tip "ポイント"
    - <strong>カメラ ＝ 位置と向き</strong>。<strong>ビュー行列 ＝ カメラのワールド行列の逆行列</strong>。
    - 普通は`XMMatrixLookAtLH(位置, 見る点, 上方向)` で作る（左手系・前は +Z）。
    - カメラの向きは角度（yaw・pitch）で持つと操作しやすい。pitch は ±89° に制限する（真上・真下で上方向が定まらなくなる）。
    - 三人称カメラはターゲットの後ろに置いて、補間（`Lerp`）で追従させる。壁を通り抜けないようにレイキャストで調整する。
    - カメラの更新はキャラクターの更新のあとに行う（1 フレーム遅れて、ガタつくのを防ぐ）。
    - ビュー行列は 1 フレームに 1 回作って、全オブジェクトで共有する。

## ビュー行列

**カメラの位置・向きをワールド行列で表し、その逆行列がビュー行列**です。

<div class="anim" data-type="graph" data-label="ビュー行列：世界を、カメラが原点にいる座標に直す">
n w 世界の座標 0 0
n cam カメラ_位置(0,2,5) 1 0 hit
l cam w - 原点を見ている
---
n w 世界の座標 0 0
n v ビュー行列 1 0 hit
n cs カメラが原点・前は+Z 2 0 new
l w v
l v cs - 直す
</div>

### LookAt で作る

```cpp
// カメラの位置、見る点（注視点）、上方向から、ビュー行列を作る（左手系）
Matrix view = XMMatrixLookAtLH(camera_position, camera_target, Vector3::Up);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `camera_position` | `Vector3` | カメラの位置（ワールド座標） |
| `camera_target` | `Vector3` | 見ている点（ワールド座標）。向きではなく点 |
| `Vector3::Up` | `Vector3` | 「上」の方向。ほとんどの場合 `(0, 1, 0)` |

向き（前方向）から作るときは「位置 + 前方向」を見る点にします。

```cpp
Vector3 forward = ...;   // 正規化した前方向
Matrix view = XMMatrixLookAtLH(position, position + forward, Vector3::Up);
```

### LookAt が内部でやっていること

カメラの 3 本の軸（右・上・前）を作り行列にします。図の手順を式にすると、次のとおりです。

$$
\mathbf{f} = \frac{\mathbf{t} - \mathbf{p}}{\lVert\mathbf{t} - \mathbf{p}\rVert}, \qquad
\mathbf{r} = \frac{\mathbf{u}_0 \times \mathbf{f}}{\lVert\mathbf{u}_0 \times \mathbf{f}\rVert}, \qquad
\mathbf{u} = \mathbf{f} \times \mathbf{r}
$$

- $\mathbf{p}, \mathbf{t}$: カメラの位置と、見る点です。
- $\mathbf{u}_0$: 指定した上方向（ふつう $(0,1,0)$）です。
- $\mathbf{f}, \mathbf{r}, \mathbf{u}$: カメラの前・右・上の軸です。長さ 1 で、互いに直角になります。

見る点への向きが前で、上方向と前の外積が右、前と右の外積が「本当の上」です。$\mathbf{p}=(0,2,5),\ \mathbf{t}=(0,0,0)$ なら、$\mathbf{t}-\mathbf{p}=(0,-2,-5)$ で長さ 5.385、$\mathbf{f}\approx(0,\ -0.371,\ -0.928)$ です。$\mathbf{u}_0\times\mathbf{f}$ は、$(0,1,0)\times(0,-0.371,-0.928)=(-0.928,\ 0,\ 0)$ で、右は $(-1,0,0)$ になります。後ろ（$+z$ 側）から原点を見ると、左手系では、右が $-x$ になるためです。

<svg class="fig flow" viewBox="0 0 789 112" role="img" aria-label="ビュー行列を作る手順"><defs><marker id="fl2919" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">ビュー行列を作る手順</text><line x1="162.0" y1="64.0" x2="220.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl2919)"/><text x="191.0" y="58.0" text-anchor="middle" style="font-size:12px">up×前</text><line x1="342.0" y1="64.0" x2="400.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl2919)"/><text x="371.0" y="58.0" text-anchor="middle" style="font-size:12px">前×右</text><line x1="540.0" y1="64.0" x2="598.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl2919)"/><text x="569.0" y="58.0" text-anchor="middle" style="font-size:12px">3軸と位置から</text><rect x="28.0" y="44.0" width="131" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="93.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">① forward(前)</text><circle cx="30.0" cy="46.0" r="10" fill="#4c8bf5"/><text x="30.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="223.0" y="44.0" width="116" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="281.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">② right(右)</text><circle cx="225.0" cy="46.0" r="10" fill="#2ea043"/><text x="225.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="403.0" y="44.0" width="134" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="470.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">③ up(本当の上)</text><circle cx="405.0" cy="46.0" r="10" fill="#e5a828"/><text x="405.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="601.0" y="44.0" width="160" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="681.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">④ 世界→カメラ行列</text><circle cx="603.0" cy="46.0" r="10" fill="#e5484d"/><text x="603.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text></svg>

上方向（`up`）と前方向が平行（真上・真下を見る）だと外積が 0 になり右方向が決まりません。これが真上を見たときに画面が不安定になる原因です（ジンバルロックに似た現象）。

## FPS カメラ（一人称）

<svg class="fig" viewBox="0 0 786 240" role="img" aria-label="yaw と pitch"><defs><marker id="y1" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs><text x="20" y="20" class="fig-title">yaw（左右）：真上から見た図</text><circle cx="130" cy="130" r="8" fill="currentColor"/><text x="100" y="160">カメラ</text><line x1="130" y1="130" x2="130" y2="50" stroke="currentColor" stroke-width="3" marker-end="url(#y1)" /><text x="138" y="55">yaw = 0（前は +Z）</text><line x1="130" y1="130" x2="190" y2="70" stroke="currentColor" stroke-width="2" marker-end="url(#y1)" stroke-dasharray="4 3"/><text x="194" y="68">yaw が増える</text><path d="M 130 90 A 40 40 0 0 1 158 100" fill="none" stroke="currentColor"/><text x="330" y="20" class="fig-title">pitch（上下）：横から見た図</text><circle cx="400" cy="140" r="8" fill="currentColor"/><text x="370" y="170">カメラ</text><line x1="400" y1="140" x2="520" y2="140" stroke="currentColor" stroke-width="3" marker-end="url(#y1)" /><text x="470" y="160">pitch = 0</text><line x1="400" y1="140" x2="500" y2="80" stroke="currentColor" stroke-width="2" marker-end="url(#y1)" stroke-dasharray="4 3"/><text x="470" y="70">上を向く</text><text x="330" y="215">pitch は ±89° に制限する（真上・真下で、向きが定まらなくなるため）</text></svg>

**マウスで見る方向を変える**カメラです。向きをyaw（左右）と pitch（上下）の 2 つの角度で持ちます。

```cpp
class FpsCamera {
 public:
  void Rotate(float yaw_delta, float pitch_delta) {
    yaw_ += yaw_delta;
    pitch_ = std::clamp(pitch_ + pitch_delta, -kMaxPitch, kMaxPitch);   // 上下は制限する
  }

  Vector3 Forward() const {
    // yaw=0, pitch=0 で、+Z（左手系の前）を向く。yaw が正なら、右（時計回り）へ回る
    return Vector3(std::sin(yaw_) * std::cos(pitch_),
                   std::sin(pitch_),
                   std::cos(yaw_) * std::cos(pitch_));
  }

  Matrix View() const {
    return XMMatrixLookAtLH(position, position + Forward(), Vector3::Up);
  }

  Vector3 position;

 private:
  static constexpr float kMaxPitch = DirectX::XMConvertToRadians(89.0f);
  float yaw_ = 0.0f;     // 左右（Y 軸まわり）
  float pitch_ = 0.0f;   // 上下（X 軸まわり）
};
```

- yaw と pitch で持つ: 行列やクォータニオンに累積させるより、角度を持つほうが傾き（roll）が溜まらず安定する
- pitch を ±89° に制限: 真上・真下（±90°）では上方向が定まらず、画面が反転する
- マウスの移動量 × 感度: 移動量（ピクセル）を角度に変える。フレームレートに依存しない（マウスの移動量は、すでに差分）
- 前方向は yaw と pitch から計算: 左手系・前 +Z なら次の式（座標系で式が変わる）

$$
\mathbf{f} = (\sin\psi\cos\phi,\ \ \sin\phi,\ \ \cos\psi\cos\phi)
$$

$\psi$ は yaw（左右の角度、ラジアン）、$\phi$ は pitch（上下の角度。上を向くと正）です。$\cos\phi$ は、水平面に残る長さで、上を向くほど短くなります。水平の長さを yaw で $x$（$\sin\psi$）と $z$（$\cos\psi$）に分け、高さは $\sin\phi$ です。3 成分の 2 乗の和は $\cos^2\phi+\sin^2\phi=1$ で、長さ 1 になります。$\psi=0,\ \phi=0$ なら $(0,0,1)$（前）、$\psi=90^\circ,\ \phi=0$ なら $(1,0,0)$（右）、$\psi=0,\ \phi=30^\circ$ なら $(0,\ 0.5,\ 0.866)$ です。$\phi=\pm90^\circ$ では水平の長さが 0 になり、yaw がどんな値でも同じ向き $(0,\pm1,0)$ になって、上方向と前方向が平行になります。pitch を $\pm89^\circ$ に制限する理由です。


### 移動

カメラの向きに対して前後左右に動きます。上下の向き（pitch）は地面を歩く移動には、含めません。

```cpp
Vector3 flat_forward(Forward().x, 0.0f, Forward().z);      // pitch を無視した、水平方向の前
flat_forward.Normalize();
Vector3 right = Vector3::Up.Cross(flat_forward);            // 左手系：上 × 前 ＝ 右

Vector3 move = flat_forward * input.forward + right * input.strafe;
if (move.LengthSquared() > 0.0f) {
  move.Normalize();
  position += move * speed * dt;                           // 斜め移動が速くならないよう、正規化
}
```

## 軌道カメラ（オービット）

<svg class="fig" viewBox="0 0 560 230" role="img" aria-label="軌道カメラ"><defs><marker id="o1" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs><text x="20" y="20" class="fig-title">軌道カメラ：注視点のまわりを回る</text><circle cx="200" cy="130" r="8" fill="currentColor"/><text x="215" y="150">注視点（キャラクター）</text><circle cx="200" cy="130" r="80" fill="none" stroke="currentColor" stroke-dasharray="4 4"/><circle cx="270" cy="90" r="7" fill="rgba(76,139,245,0.8)" stroke="currentColor"/><text x="282" y="86">カメラ</text><line x1="266" y1="92" x2="208" y2="126" stroke="currentColor" stroke-width="2" marker-end="url(#o1)" /><text x="230" y="100"></text><text x="330" y="60" class="fig-title">位置 ＝ 注視点 ＋ 方向 × 距離</text><text x="330" y="90">yaw と pitch で、方向を決める</text><text x="330" y="118">距離 ＝ ズーム</text><text x="330" y="146">常に、注視点を向く</text></svg>

**注視点のまわりを回るカメラ**です。モデルの鑑賞（ビューアー）、エディターのシーン ビュー、三人称ゲームの基本形です。角度（yaw、pitch）と距離で持ちます。

```cpp
class OrbitCamera {
 public:
  Matrix View() const {
    // 球座標：注視点のまわりに、距離 distance_ で、角度 yaw_, pitch_ の位置に置く
    Vector3 offset(-distance_ * std::cos(pitch_) * std::sin(yaw_),
                   distance_ * std::sin(pitch_),
                   -distance_ * std::cos(pitch_) * std::cos(yaw_));
    return XMMatrixLookAtLH(target + offset, target, Vector3::Up);
  }

  void Rotate(float yaw_delta, float pitch_delta) {
    yaw_ += yaw_delta;
    pitch_ = std::clamp(pitch_ + pitch_delta, -kMaxPitch, kMaxPitch);
  }
  void Zoom(float delta) { distance_ = std::max(kMinDistance, distance_ - delta); }

  Vector3 target;                        // 注視点

 private:
  static constexpr float kMaxPitch = DirectX::XMConvertToRadians(89.0f);
  static constexpr float kMinDistance = 0.5f;
  float yaw_ = 0.0f;
  float pitch_ = 0.3f;
  float distance_ = 8.0f;
};
```

- 回転（マウス ドラッグ）: yaw、pitch を増減
- ズーム（ホイール）: distance を増減（最小・最大を制限）
- パン（平行移動）: カメラの右・上方向に注視点を動かす

## 三人称カメラ（追従）

**キャラクターの後ろから追いかける**カメラです。軌道カメラの注視点をキャラの位置（少し上）にします。

```cpp
void ThirdPersonCamera::Update(float dt, const Vector3& player_position) {
  // 注視点をプレイヤーの少し上（頭の高さ）に滑らかに追従させる
  Vector3 desired_target = player_position + Vector3(0.0f, 1.5f, 0.0f);
  float t = 1.0f - std::exp(-kFollowSpeed * dt);          // フレームレートに依存しない補間
  target = Vector3::Lerp(target, desired_target, t);
}
```

### 滑らかな追従

カメラがキャラにぴったりくっつくと動きが硬く、酔いやすくなります。少し遅れて追いかけると滑らかに見えます。

| 方法 | 式 | 特徴 |
| --- | --- | --- |
| 指数補間 | $\mathbf{p} \leftarrow \mathrm{lerp}(\mathbf{p},\ \mathbf{t},\ 1 - e^{-k\Delta t})$ | フレームレートに依存しない。簡単で定番 |
| 単純な Lerp | $\mathbf{p} \leftarrow \mathrm{lerp}(\mathbf{p},\ \mathbf{t},\ 0.1)$ | フレームレートで追従の速さが変わる（避ける） |
| スプリング（バネ） | バネと減衰で速度を持たせる | オーバーシュート（行き過ぎ）で、弾む動き |
| SmoothDamp | 目標に滑らかに近づく（Unity の関数） | 速度の上限を指定できる |

$\mathbf{p}$ はカメラの位置、$\mathbf{t}$ は目標の位置、$k$ は追従の速さ（1/秒）、$\Delta t$ は 1 フレームの秒数です。$k=10$ のとき、60 FPS では 1 フレームで差の約 15%（$1-e^{-10/60}$）、144 FPS では約 6.7% 縮みます。1 秒あたりでは、どちらも差が $e^{-10}$ まで縮み、同じ速さで追いつきます。固定の 0.1 では、60 FPS と 144 FPS で、1 秒後の残りが $0.9^{60}\approx0.002$ と $0.9^{144}\approx2.6\times10^{-7}$ と、桁違いになります。

### 壁をすり抜けない

カメラが壁の後ろに回ると壁の内側が映ったりキャラが隠れたりします。注視点からカメラ位置へレイキャストして、壁に当たったらその手前にカメラを置きます。

```cpp
// 注視点からカメラの理想の位置に向かって、レイを飛ばす
Vector3 ideal = target + offset;
Vector3 dir = ideal - target;
float length = dir.Length();
dir.Normalize();

float hit_distance;
if (RaycastWorld(target, dir, length, &hit_distance)) {
  position = target + dir * std::max(0.3f, hit_distance - 0.2f);   // 壁の少し手前に置く
} else {
  position = ideal;
}
```

[ピッキングとレイキャスト](picking-raycast.md)、物理エンジン（[Jolt](../libs/jolt/index.md)）のレイキャストを使います。

## カメラの演出

- **画面の揺れ**（爆発・被ダメージ）: カメラの位置・向きに減衰するランダム（ノイズ）を足す。振れ幅は $s \leftarrow s\,e^{-d\,\Delta t}$（$d$ は減衰の強さ。$d=5$ なら 0.1 秒で約 61%、1 秒で約 0.7% に縮む）
- ズーム: FOV を変える（[投影](projection.md)）、または距離を変える
- ヘッド ボブ（歩くときの上下の揺れ）: 位置に $A\sin(\omega t)$ を足す（$A$ は振れ幅、$\omega$ は歩く速さに合わせた角速度）。控えめに（酔いやすい）
- ロック オン（敵を注視）: 注視点を敵の位置に補間する
- カット シーン: スプライン（曲線）に沿って動かす。キーフレームを補間（[回転](../gamemath/rotation.md)）
- スローモーション: `dt` を小さくする（カメラは実時間の `dt` で動かすこともある）

```cpp
// 画面の揺れ：強さが、時間で減衰する
void Camera::AddShake(float intensity) { shake_ = std::max(shake_, intensity); }

Vector3 Camera::ShakeOffset(float dt) {
  Vector3 offset(random.Range(-1.0f, 1.0f), random.Range(-1.0f, 1.0f), 0.0f);
  offset *= shake_;
  shake_ *= std::exp(-8.0f * dt);       // 指数的に減衰
  return offset;
}
```

## カメラの更新順序

| 順番 | 処理 |
| --- | --- |
| 1 | 入力を受け取る |
| 2 | **キャラクター・物理の更新** |
| 3 | カメラの更新（キャラの新しい位置を使う） |
| 4 | ビュー行列を作る（1 回） |
| 5 | 描画 |

カメラの更新がキャラクターの更新より前だと 1 フレーム遅れた位置を追うので、キャラが画面の中でぶるぶる震えて見えます。必ず後に更新します。

## カメラのクラス設計

- <strong>`Camera`（基本）</strong>: 位置、向き（クォータニオン）、FOV、near、far。`View()` と `Proj()` を返す
- カメラの制御（FPS、軌道、追従）: `Camera` を毎フレーム動かす。制御の種類を差し替えられる（[ストラテジー](../design/patterns/strategy.md)）
- カメラのデータ: ビュー行列、プロジェクション行列、`view * proj`、位置、視錐台（カリング用）。1 フレームに 1 回計算して共有

```cpp
struct CameraData {
  Matrix view;
  Matrix proj;
  Matrix view_proj;
  Vector3 position;
};
```

## ゲームでの使いどころ

- FPS: FPS カメラ（yaw、pitch）。マウス感度の設定
- 三人称アクション: 軌道カメラ + 追従 + 壁のすり抜け防止 + ロック オン
- 見下ろし型（ARPG・RTS）: 固定角度のカメラ。キャラを追従。パン・ズーム
- 2D 横スクロール（3D で表示）: 横に固定した正射投影か遠近感の弱いカメラ
- エディター（シーン ビュー）: 軌道カメラ + パン + ズーム + フライ（右クリックで WASD）
- カット シーン: スプラインとキーフレーム

## よくあるミス

??? failure "pitch を制限せず真上を見たら画面が反転する"
    上方向と前方向が平行になり外積が 0 になります。pitch を ±89° に制限します。

??? failure "追従を `Lerp(pos, target, 0.1f)` にして、フレームレートで速さが変わる"
    60 FPS と 144 FPS で、追従の速さが違います。$1 - e^{-k\Delta t}$ を使います。

??? failure "カメラの更新がキャラクターの更新より前で、震える"
    カメラが 1 フレーム前のキャラの位置を追っています。キャラの更新のあとにカメラを更新します。

??? failure "壁の裏にカメラが回って、何も見えない"
    カメラの位置を注視点から壁へのレイキャストで、手前に調整します。

??? failure "斜め移動が速くなる"
    前後と左右の入力を足したベクトルを正規化してから、速さを掛けます。

??? failure "向きをオイラー角の累積だけで管理して傾く"
    回転を行列やクォータニオンに累積すると、roll（傾き）が溜まります。FPS カメラは yaw と pitch を別々に持ち毎回作り直します。

## これだけ覚える

!!! abstract "まとめ"
    - [x] <strong>ビュー行列 ＝ カメラのワールド行列の逆</strong>。`XMMatrixLookAtLH(位置, 見る点, Up)` で作る
    - [x] FPS・軌道カメラはyaw と pitchで持つ。pitch は ±89° に制限
    - [x] 追従は $1 - e^{-k\Delta t}$ で補間（フレームレート非依存）。壁はレイキャストで避ける
    - [x] カメラの更新はキャラクターの更新のあと。ビュー行列は 1 フレーム 1 回
    - [x] 演出（揺れ・ズーム・ボブ）は控えめに。酔いやすい

## 関連ページ

- [3D ゲーム（目次）](index.md)
- [MVP 変換](transforms-mvp.md)
- [投影（プロジェクション）](projection.md)
- [回転とクォータニオン](../gamemath/rotation.md)
- [ピッキングとレイキャスト](picking-raycast.md)
