---
title: 車両
tags:
  - 外部ライブラリ
  - 物理演算
---

# 車両

レーシングゲームでなくても車やバギー、戦車、バイクが出るゲームは多いはずです。車を剛体の箱に車輪を回る円柱にして物理に任せると、タイヤが地面の凹凸で引っかかったり高速で震えたりして、まず運転できません。Jolt は車体を 1 つの剛体として、車輪を「地面までの距離を測るレイ」で表す専用の仕組みを持っています。サスペンション（バネ）とタイヤの摩擦が力を作りエンジン・変速機・差動装置が駆動力を配ります。

このページは車両の構造、車輪付き車両の組み立て車輪の設定項目、エンジン・変速機・差動装置、入力の渡し方、地面の検出（コリジョン テスター）、コールバック、描画のための変換、戦車（履帯）とバイクを解説します。

!!! tip "ポイント"
    車両は「車体の剛体 ＋ `VehicleConstraint`」です。`VehicleConstraint` は制約として世界に追加し、ステップ リスナーとしても登録します。入力は `GetController()` で取り出したコントローラーに毎フレーム渡します。車輪の見た目の位置は `GetWheelWorldTransform` から取ります。リアルな設定はゲームでは運転しにくいので、グリップや重心はゲーム向けに調整します。

## 車両の構造

車両の部品と役割は次のとおりです。

- 車体（`Body`）: 質量・形・重心を持つふつうの動的な剛体です
- `VehicleConstraint`: 車輪・サスペンション・コントローラーをまとめた制約です。物理のステップ リスナーでもあります
- 車輪（`Wheel`）: 車体に付いた、地面までの距離を測る点です。独立した物体ではありません
- サスペンション: 車輪をバネで車体に支えます。バネの固さと減衰を設定します
- コントローラー（`VehicleController`）: 駆動を担当します。車輪付きなら `WheeledVehicleController` でエンジン・変速機・差動装置を持ちます
- コリジョン テスター（`VehicleCollisionTester`）: 車輪の下の地面をどう調べるかを決めます

<svg class="fig flow" viewBox="0 0 810 280" role="img" aria-label="車両：車体に付いた車輪が地面にレイを飛ばして、サスペンションと摩擦で力を生む"><defs><marker id="fl61617" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">車両：車体に付いた車輪が地面にレイを飛ばして、サスペンションと摩擦で力を生む</text><line x1="149.0" y1="148.0" x2="207.0" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl61617)"/><text x="178.0" y="142.0" text-anchor="middle" style="font-size:12px">取り付け</text><line x1="387.0" y1="148.0" x2="501.0" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl61617)"/><text x="444.0" y="142.0" text-anchor="middle" style="font-size:12px">レイを飛ばす</text><line x1="364.1" y1="125.0" x2="474.9" y2="87.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl61617)"/><line x1="364.1" y1="171.0" x2="474.9" y2="209.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl61617)"/><line x1="596.5" y1="87.0" x2="697.0" y2="129.4" stroke="currentColor" stroke-width="2" marker-end="url(#fl61617)"/><line x1="596.5" y1="209.0" x2="697.0" y2="166.6" stroke="currentColor" stroke-width="2" marker-end="url(#fl61617)"/><rect x="28.0" y="128.0" width="118" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="87.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">車体 （剛体）</text><circle cx="30.0" cy="130.0" r="10" fill="#4c8bf5"/><text x="30.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="210.0" y="128.0" width="174" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="297.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">車輪 （レイキャスト）</text><circle cx="212.0" cy="130.0" r="10" fill="#2ea043"/><text x="212.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="504.0" y="128.0" width="76" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="542.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">地面</text><circle cx="506.0" cy="130.0" r="10" fill="#e5a828"/><text x="506.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="448.0" y="44.0" width="188" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="542.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">サスペンション （バネ）</text><circle cx="450.0" cy="46.0" r="10" fill="#e5484d"/><text x="450.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text><rect x="448.0" y="212.0" width="188" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="542.0" y="232.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">タイヤの摩擦 （縦・横）</text><circle cx="450.0" cy="214.0" r="10" fill="#e5484d"/><text x="450.0" y="214.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text><rect x="700.0" y="128.0" width="82" height="40" rx="9" fill="rgba(150,100,230,0.22)" stroke="#9664e6" stroke-width="2"/><text x="741.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">車体に力</text><circle cx="702.0" cy="130.0" r="10" fill="#9664e6"/><text x="702.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">5</text></svg>

車輪を物体にしないのは回転する円柱を地面の三角形に当てると、継ぎ目や段差で不安定になりやすいためです。レイ（またはキャスト）で地面を探せば、車輪が地面に触れる位置と法線が決まり安定して速く計算できます。

## 車輪付き車両を作る

車体を作り `VehicleConstraintSettings` に車輪とコントローラーを設定して、`VehicleConstraint` を作ります。次のコードはヘッダーの宣言と既定値を元に書いた骨組みで、コンパイルしていません。

```cpp
// 1. 車体。動的な物体で、重心が低くなる形にしておくと横転しにくい
BodyCreationSettings car_body_settings(car_shape, RVec3(0.0_r, 2.0_r, 0.0_r), Quat::sIdentity(),
                                       EMotionType::Dynamic, Layers::MOVING);
Body* car_body = bodies.CreateBody(car_body_settings);
bodies.AddBody(car_body->GetID(), EActivation::Activate);
```

車体を世界に入れておくのは `VehicleConstraint::IsActive` が、車体がブロードフェーズに入っていることを条件にしているためです。

```cpp
// 2. 車両の設定
VehicleConstraintSettings vehicle;
vehicle.mUp = Vec3::sAxisY();        // 車体のローカル座標での「上」
vehicle.mForward = Vec3::sAxisZ();   // 同じく「前」

auto make_wheel = [](Vec3 position, bool front) {
  WheelSettingsWV* w = new WheelSettingsWV;
  w->mPosition = position;               // サスペンションの取り付け点（車体のローカル座標）
  w->mSuspensionDirection = Vec3(0, -1, 0);
  w->mSuspensionMinLength = 0.3f;        // m。いちばん縮んだとき
  w->mSuspensionMaxLength = 0.5f;        // m。いちばん伸びたとき
  w->mSuspensionSpring.mFrequency = 1.5f;  // Hz
  w->mSuspensionSpring.mDamping = 0.5f;
  w->mRadius = 0.35f;
  w->mWidth = 0.25f;
  w->mMaxSteerAngle = front ? DegreesToRadians(30.0f) : 0.0f;  // 前輪だけ切れる
  return w;
};

vehicle.mWheels = {
    make_wheel(Vec3(-0.9f, -0.3f, 1.4f), true),    // 前左
    make_wheel(Vec3(0.9f, -0.3f, 1.4f), true),     // 前右
    make_wheel(Vec3(-0.9f, -0.3f, -1.4f), false),  // 後左
    make_wheel(Vec3(0.9f, -0.3f, -1.4f), false)};  // 後右
```

車輪の既定値を知らずにサイズや取り付け位置を決めると、サスペンションが地面に届かなかったり車体が地面にめり込んだりします。数値の意味は次の節で説明します。

```cpp
// 3. 駆動。後輪駆動の例（差動装置が左右の後輪を駆動する）
WheeledVehicleControllerSettings* controller = new WheeledVehicleControllerSettings;
controller->mEngine.mMaxTorque = 500.0f;
controller->mTransmission.mMode = ETransmissionMode::Auto;

VehicleDifferentialSettings rear;
rear.mLeftWheel = 2;     // vehicle.mWheels の添字
rear.mRightWheel = 3;
rear.mEngineTorqueRatio = 1.0f;   // 全差動装置の合計が 1 になるようにする
controller->mDifferentials.push_back(rear);
vehicle.mController = controller;

// 4. 制約を作る。コリジョン テスターと、ステップ リスナーの登録を忘れない
VehicleConstraint* constraint = new VehicleConstraint(*car_body, vehicle);
constraint->SetVehicleCollisionTester(new VehicleCollisionTesterRay(Layers::MOVING));
physics_system.AddConstraint(constraint);
physics_system.AddStepListener(constraint);
```

`VehicleConstraint` のクラスの説明にはステップ リスナーとして `PhysicsSystem` に登録するのを忘れないこと、と明記されています。登録しないと車輪の更新が実行されず車が動きません。コリジョン テスターは `VehicleConstraintSettings` ではなく、制約を作ったあとに `SetVehicleCollisionTester` で設定します。既定のテスターがあるかどうかは読んだヘッダーからは分からないので、明示的に設定しておくのが確実です。

## 車輪の設定項目

`WheelSettings`（とその派生の `WheelSettingsWV`）の項目を 1 つずつ説明します。長さの単位はメートルです。

### 取り付けと向き

`mPosition` はサスペンションの取り付け点で、車体のローカル座標です。車輪はここから `mSuspensionDirection` の向きにサスペンションの長さだけ離れた位置に来ます。向きの既定は `(0, -1, 0)` で下向きです。

`mSuspensionForcePoint` はサスペンションとタイヤの力を加える点です。既定は `(0, 0, 0)` で車輪の中心を指すとよいと書かれています。ただし、`mEnableSuspensionForcePoint` が `false`（既定）のときは使われず力は、接地点に加わります。接地点に加えるほうが動く物体の上に乗ったときの動きは正確ですが、安定性は下がります。`true` にするとすべての力がこの固定の点に加わります。

`mSteeringAxis` はステアリングの回転軸で、上向き（既定は `(0, 1, 0)`）にします。バイクのようにサスペンションが傾いたものでは、`-mSuspensionDirection` にすると書かれています。`mWheelUp` と `mWheelForward` はハンドルを切っていないときの車輪の上と前です。普通は、車両の `mUp` と `mForward` と同じにします。少しずらすとキャンバー（車輪の傾き）やトー（内向き・外向き）を作れます。

### サスペンションの長さとバネ

`mSuspensionMinLength`（既定 0.3）はいちばん縮んだときの長さ `mSuspensionMaxLength`（既定 0.5）は、いちばん伸びたときの長さです。取り付け点を基準にした長さです。車輪が地面に届くには最大に伸びた長さが足りている必要があります。

`mSuspensionPreloadLength`（既定 0）は自然長に足すぶんです。バネの自然長は `mSuspensionMaxLength + mSuspensionPreloadLength` になります。0 以外にすると車が地面に触れた瞬間に力が不連続になり弾みやすくなるとヘッダーに書かれています。

`mSuspensionSpring` は `SpringSettings` で既定は周波数と減衰比の方式で、1.5 Hz、減衰比 0.5 です（[制約](constraints.md)のバネの節と同じ考え方です）。周波数が高いほど硬く減衰比が低いほど揺れが残ります。

### 大きさ

`mRadius`（既定 0.3）と `mWidth`（既定 0.1）が、タイヤの半径と幅です。描画のメッシュの大きさと合わせます。

### 車輪付き専用の項目（WheelSettingsWV）

`mInertia`（既定 0.9 kg·m²）は車輪の慣性です。円柱として次の式で求めます。

$$
I = \frac{1}{2} \, m \, r^2
$$

$I$ は慣性（kg·m²。車輪の回しにくさ）、$m$ は車輪の質量（kg）、$r$ は半径（m）です。質量が大きいほど、半径が大きいほど回しにくく、半径は 2 乗で効きます。半径 0.3 m で 20 kg の車輪なら $\frac{1}{2} \times 20 \times 0.3^2 = 0.9$ で、既定の値と一致します。半径が 0.6 m の大きな車輪なら、同じ質量でも 4 倍の 3.6 です。`mAngularDamping`（既定 0.2）は車輪の回転の減衰です。

`mMaxSteerAngle`（既定 70 度）はハンドルを最大に切ったときの車輪の角度で、単位はラジアンです。操舵しない車輪には 0 を設定します。`mMaxBrakeTorque`（既定 1500 N·m）はブレーキの最大トルク、`mMaxHandBrakeTorque`（既定 4000 N·m）はサイドブレーキの最大トルクで、後輪だけに付けるのが普通です。

### タイヤの摩擦の曲線

`mLongitudinalFriction` と `mLateralFriction` は数値ではなく曲線（`LinearCurve`）です。

縦方向の摩擦は横軸が<strong>スリップ率</strong>です。

$$
s = \frac{\omega \, r - v}{\lvert v \rvert}
$$

$s$ はスリップ率（単位なし）、$\omega$（オメガ）は車輪の角速度（rad/s）、$r$ は車輪の半径（m）、$v$ は車輪の前後方向の速度（m/s）です。$\omega r$ は、車輪の外周が地面に対して動く速さです。車輪が地面を滑らずに転がっていれば、$\omega r$ と $v$ が等しいので、$s = 0$ になり、完全にグリップしています。$s$ が 0 から離れるほど、車輪と地面がずれて滑っています。

たとえば $r = 0.3\ \mathrm{m}$、車の速さ $v = 10\ \mathrm{m/s}$ で、車輪が $\omega = 20\ \mathrm{rad/s}$ で回っていると、$\omega r = 6\ \mathrm{m/s}$ で $s = (6 - 10) \div 10 = -0.4$ です。ブレーキで車輪の回転が車体の速さに追いつかない状態です。車輪が止まれば（$\omega = 0$）$s = -1$ になります。逆に、停止状態からアクセルを踏んで $v = 5$ に対して $\omega r = 10$ なら、$s = (10 - 5) \div 5 = 1$ で、空転です。$\lvert v \rvert$ で割るのは、速さが違っても同じ尺度で比べるためです。$v$ が 0 に近いとき式は発散するので、この範囲を Jolt がどう扱うかは、読んだ範囲では確かめていません。符号を曲線がどう扱うか（絶対値で引くか）も、確かめていません。縦軸が摩擦の大きさで普通は 0 から 1 で、わずかに 1 を超えることもあります。

横方向の摩擦は横軸が<strong>スリップ角</strong>（度）で、タイヤの向きと地面に対する速度の向きの角度です。縦軸は縦方向と同じです。

この曲線で「少し滑るくらいがいちばんグリップする」「滑りすぎるとグリップが落ちる」といった、タイヤらしい特性を作ります。ドリフトしやすくしたいなら横方向の摩擦をスリップ角が大きいところで下げます。

## エンジン・変速機・差動装置

### エンジン

`VehicleEngineSettings` の項目です。

- `mMaxTorque`（既定 500 N·m）: 出せる最大のトルク
- `mMinRPM`（既定 1000）と `mMaxRPM`（既定 6000）: 止まらずに回せる最低の回転数と、最高の回転数
- `mNormalizedTorque`: 回転数に対するトルクの割合の曲線。横軸は 0 が `mMinRPM`、1 が `mMaxRPM` です。縦軸は 1 が `mMaxTorque` です
- `mInertia`（既定 0.5 kg·m²）と `mAngularDamping`（既定 0.2）

アクセルの量を $a$（0〜1）とすると、トルクは次の式で決まります。

$$
\tau = a \cdot \tau_{\max} \cdot C\!\left(\frac{\mathrm{RPM}}{\mathrm{RPM}_{\max}}\right)
$$

$\tau$ はエンジンが出すトルク（N·m）、$\tau_{\max}$ は `mMaxTorque`、$\mathrm{RPM}$ は今の回転数（1 分あたりの回転）、$\mathrm{RPM}_{\max}$ は `mMaxRPM`、$C$ はトルク曲線で、回転数の割合（0〜1）を入れると、0〜1 の倍率を返します。アクセルを離せば $a = 0$ でトルクも 0、全開（$a = 1$）なら、曲線の値がそのまま効きます。たとえば $\tau_{\max} = 500\ \mathrm{N{\cdot}m}$、$a = 0.5$、曲線が回転数の割合 0.5 で 1.0 を返すなら $\tau = 0.5 \times 500 \times 1.0 = 250\ \mathrm{N{\cdot}m}$ です（数値は説明用の例）。同じアクセルでも、回転数の割合 0.1 で曲線が 0.6 なら 150 N·m に下がります。曲線を低回転で小さく中回転で最大にすると、実際のエンジンのような「回して使う」特性になります。

### 変速機

`VehicleTransmissionSettings` の項目です。`mMode` は `Auto`（自動、既定）か `Manual` です。

- `mGearRatios`（既定 `{2.66, 1.78, 1.3, 1.0, 0.74}`）: 前進の変速比で、先頭が 1 速です
- `mReverseGearRatios`（既定 `{-2.90}`）: 後退の変速比
- `mShiftUpRPM`（既定 4000）と `mShiftDownRPM`（既定 2000）: 自動のときこの回転数を超えるとシフト アップ、下回るとシフト ダウン
- `mSwitchTime`（0.5 秒）、`mClutchReleaseTime`（0.3 秒）、`mSwitchLatency`（0.5 秒）: 自動のときの変速にかかる時間、クラッチをつなぐ時間、変速の間隔
- `mClutchStrength`（既定 10）: クラッチの強さ。エンジンと車輪の速度差に比例して、トルクを伝えます

変速中（`IsSwitchingGear()`）はエンジンは車輪にトルクを伝えません。手動で変速するときは `VehicleTransmission::Set(gear, clutch_friction)` を使います。ギアは-1 が後退、0 がニュートラル、1 が 1 速でクラッチの値は 0〜1 です。ヘッダーの説明文はこれを別の名前で呼んでいますが、実際のメソッドは `Set` です。

### 差動装置

`VehicleDifferentialSettings` はどの車輪を駆動するかを決めます。`WheeledVehicleControllerSettings::mDifferentials` に必要な数だけ入れます。後輪駆動は後輪の左右を結ぶ 1 つ四輪駆動は、前と後ろで 2 つです。

- `mLeftWheel` と `mRightWheel`: `mWheels` の添字です。既定の -1 はその側に車輪がないことを表します
- `mDifferentialRatio`（既定 3.42）: 変速機から車輪への回転速度の比
- `mLeftRightSplit`（既定 0.5）: 0 なら全部左へ 0.5 なら中央、1 なら全部右へ配分
- `mLimitedSlipRatio`（既定 1.4）: 左右の車輪の速度比の上限。超えると遅いほうの車輪にトルクが集中します。`FLT_MAX` ならオープン デフ（制限なし）です。1 より大きくします
- `mEngineTorqueRatio`（既定 1）: エンジンのトルクのうちこの差動装置に配る割合。全差動装置の合計が 1 でなければなりません

`WheeledVehicleControllerSettings::mDifferentialLimitedSlipRatio`（既定 1.4）は複数の差動装置の間の平均の車輪速度の比の上限です。超えると遅い差動装置にすべてのトルクを送ります。

## 入力を渡す

毎フレーム、プレイヤーの入力をコントローラーに渡します。`GetController()` は基底の `VehicleController*` を返すので、車輪付きの機能を使うにはキャストします。

```cpp
auto* controller = static_cast<WheeledVehicleController*>(constraint->GetController());
controller->SetDriverInput(forward, right, brake, hand_brake);
```

`forward` は自動変速のとき-1〜1 で、正がアクセル、負がバックです。前進中の 0〜1 はアクセルの量です。`right` は-1〜1 で 1 が右に切ります。`brake` と `hand_brake` は 0〜1 です。

入力はなめらかに変化させます。ボタンのオンオフでいきなり 1 にすると、ハンドルを切った瞬間に車が横滑りします。1 フレームあたりの変化量に上限をつけて、近づけます。

個別の入力は `SetForwardInput` などでも設定できます。エンジンの回転数は `GetEngine().GetCurrentRPM()` で現在のギアは `GetTransmission().GetCurrentGear()` で、読めます。`GetEngine()` や `GetTransmission()` の非 const 版で値を書き換えると、変更は次のステップから効きます。

## 地面の検出：コリジョン テスター

車輪の下に地面があるかを調べる方法が、`VehicleCollisionTester` です。3 種類あります。

`VehicleCollisionTesterRay` は 1 本のレイで調べます。いちばん安く一般的です。引数は車輪のオブジェクト レイヤー、「上」の向き最大の傾斜角（既定 80 度）です。上の向きと傾斜角で垂直な壁を地面と間違えないようにします。

`VehicleCollisionTesterCastSphere` は球を飛ばして調べます。半径を渡す必要があります。細かい凹凸をまたいで滑らかに走れます。

`VehicleCollisionTesterCastCylinder` は車輪の円柱を飛ばして調べます。最も正確で最も高価です。角の丸め具合を車輪の幅の半分（半径のほうが小さければ半径）に対する割合（既定 0.1）で指定します。

どのテスターも地面として扱う物体のレイヤーを `SetObjectLayer` や `SetObjectLayerFilter`、`SetBroadPhaseLayerFilter`、`SetBodyFilter` で決めます。既定では車両自身の車体は除外されます。

遠くにある車両の負荷を下げたいときは `SetNumStepsBetweenCollisionTestActive` で、地面の検出を何ステップに 1 回にするかを決められます。0 で検出しません。1（既定）で毎ステップです。大きくすると動きにアーティファクトが出るので、遠くの車両だけに使います。休止中の車両は `SetNumStepsBetweenCollisionTestInactive` で車輪の下に物体が来たかを調べる間隔を決めます。

## コールバックとそのほかの設定

`VehicleConstraint` にはステップの中の 3 か所にコールバックを差し込めます。

- `SetPreStepCallback`: ステップの最初です。車両の姿勢を変えられる最後の機会で、まだ車輪の衝突検出は行われていません。ステアリングの調整に向きます
- `SetPostCollideCallback`: 車輪の衝突検出のあとです。タイヤの接触を読んだり速度を変えたりできます。位置は変えません
- `SetPostStepCallback`: ステップの終わりです。空中での姿勢の制御に向きます。位置は変えません

`SetCombineFriction` はタイヤと地面の摩擦の混ぜ方を決めます。既定は 2 つの幾何平均です。`SetMaxPitchRollAngle` は車体の傾きの上限で `VehicleConstraintSettings::mMaxPitchRollAngle`（既定は π で、無効）でも設定できます。横転を防ぐには小さい値にします。`OverrideGravity` でこの車両だけの重力を変えられます。

重い車が軽い障害物（小さなガレキなど）の上を走るとき車体が沈み込むことがあります。ヘッダーの説明は対策として速度のソルバーの反復回数（`PhysicsSettings::mNumVelocitySteps`）を増やす質量比を下げる、車輪がガレキと衝突しないようフィルターで除外する、を挙げています。

## 描画のために車輪の位置を取る

車輪の見た目は物理が計算した位置に合わせます。

```cpp
// モデルの車輪が Y 軸を中心にした円柱のとき。右は +X、上は +Y
RMat44 wheel_world = constraint->GetWheelWorldTransform(wheel_index, Vec3::sAxisY(), Vec3::sAxisX());
```

`GetWheelWorldTransform(index, 右, 上)` は Y 軸にそろえた円柱をワールド空間に移す行列を返します。引数の「右」と「上」はモデル空間の単位ベクトルです。1 つの車輪のモデルを左右で使い回すときは左右で、反対の右のベクトルを渡します。車体のローカル空間なら `GetWheelLocalTransform` です。

車輪の状態は `Wheel` から読めます。`GetSteerAngle()`（左が正）、`GetRotationAngle()`、`GetAngularVelocity()`（前進で正）、`GetSuspensionLength()`、`HasContact()`、`GetContactNormal()` などです。接触の情報は `HasContact()` が `true` のときだけ使えます。`false` のときに読むとアサートします。タイヤの煙や跡を出すのは `GetLongitudinalLambda` と `GetLateralLambda`、または `WheelWV::mLongitudinalSlip` と `mLateralSlip` を使うと作れます。

## 戦車（履帯）

`TrackedVehicleController` は履帯の車両です。左右の履帯の回転の差で旋回します。車輪の設定は `WheelSettingsTV` で `mLongitudinalFriction`（既定 4）と `mLateralFriction`（既定 2）の 2 つです。車輪付きと違い摩擦は曲線ではなく数値です。

入力は `SetDriverInput(forward, left_ratio, right_ratio, brake)` です。`left_ratio` と `right_ratio` は-1〜1 の各履帯の回転の倍率で、0 は指定できません（アサートします）。左右の倍率を変えると旋回します。その場旋回なら片方を -1、もう片方を 1 にします。

戦車には差動装置とリミテッド スリップの設定がありません。既定値は M1 エイブラムスに基づいています。ヘッダーはゲームでは戦車の質量を実物の約 10 分の 1 にして、エンジンとブレーキのトルクも 10 分の 1 にするよう勧めています。

## バイク

`MotorcycleController` は車輪付きのコントローラーに倒れないようにするバネを足したものです。ヘッダーに開発中でうまく動かすには多くの調整やハックが必要かもしれない、と書かれています。

倒れ方の設定は `MotorcycleControllerSettings` の項目です。`mMaxLeanAngle`（既定 45 度）はカーブで傾ける最大の角度、`mLeanSpringConstant`（既定 5000）と `mLeanSpringDamping`（既定 1000）は、傾きを戻すバネ、`mLeanSmoothingFactor`（既定 0.8）は傾きの平滑化です。0 で平滑化なし 1 で傾きが変わりません。フレームレートに依存します。

`EnableLeanController(false)` にするとバイクは倒れます。`EnableLeanSteeringLimit` は速度に応じてハンドルの切れ角を制限して、転倒を防ぎます。どちらも、既定で有効です。車輪の設定では `mSteeringAxis` を `-mSuspensionDirection` にします。

## 調整の指針

リアルな設定の車はゲームでは運転しにくいのが普通です。次の方向でゲーム向けに調整します。ヘッダーに根拠のある数値ではなく、一般的な調整の方向です。

- 重心を低くする。`OffsetCenterOfMassShape` が使えます（[形](shapes.md)）。横転しにくくなります
- 車体の質量を増やす。安定しますが鈍くなります
- サスペンションを硬くする。揺れにくくなりますが路面の凹凸が伝わります
- グリップ（摩擦の曲線）を強くする。曲がりやすくなります
- ハンドルの切れ角を速度に応じて減らす。高速で切りすぎるのを防ぎます
- 傾きの上限（`SetMaxPitchRollAngle`）を使って、横転を防ぐ

## よくあるミス

??? failure "車が動かない"
    `AddStepListener` を呼んでいない `SetVehicleCollisionTester` を呼んでいない、`SetDriverInput` を呼んでいないサスペンションが地面に届いていない、のどれかです。車体が休止していないかも確認します。

??? failure "車がすぐ横転する"
    重心を下げるサスペンションを硬くする、質量を増やすハンドルの切れ角を速度で減らす `SetMaxPitchRollAngle` で傾きを制限する、を試します。

??? failure "車が滑る・グリップしない"
    摩擦の曲線（`mLongitudinalFriction`、`mLateralFriction`）を確認します。曲線の縦軸の値が小さいとグリップが出ません。

??? failure "車輪の見た目が車体と合わない"
    `mPosition` とモデルの車輪の位置をそろえます。描画の行列は `GetWheelWorldTransform` から取ります。左右で同じモデルを使うなら右のベクトルを左右で反転します。

??? failure "`GetContactNormal` でアサートする"
    接触の情報は `HasContact()` が `true` のときだけ読めます。

??? failure "戦車の `SetDriverInput` でアサートする"
    左右の倍率は 0 にできません。止めたいときはブレーキか前進入力の 0 を使います。

??? failure "車両が重い（処理時間が大きい）"
    コリジョン テスターを円柱のキャストから、レイに変えます。遠くの車両は検出の間隔を広げます。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 車両は車体の剛体と `VehicleConstraint`。車輪は地面までの距離を測る点
    - [x] `AddConstraint` と `AddStepListener` の両方と `SetVehicleCollisionTester` を呼ぶ
    - [x] 入力は `GetController()` をキャストして `SetDriverInput`。値はなめらかに変える
    - [x] タイヤの摩擦はスリップ率とスリップ角の曲線。差動装置の `mEngineTorqueRatio` は合計 1
    - [x] 車輪の描画は `GetWheelWorldTransform`。接触の情報は `HasContact()` を確かめてから読む
    - [x] 戦車は左右の倍率（0 は不可）、バイクは開発中。ゲーム向けにグリップと重心を調整する

## 参考資料

このページは Jolt のヘッダー（`VehicleConstraint.h`、`Wheel.h`、`WheeledVehicleController.h`、`VehicleEngine.h`、`VehicleTransmission.h`、`VehicleDifferential.h`、`VehicleCollisionTester.h`、`TrackedVehicleController.h`、`MotorcycleController.h`）の宣言とそこに書かれたコメントを元にしています。`.cpp` の実装、`VehicleController.h`、`VehicleTrack.h`、`VehicleAntiRollBar.h`、サンプル（`VehicleTest`）は読んでいません。そのため、アンチロール バーと履帯の詳細な設定は、解説していません。コードはコンパイルしていません。バージョンによってメンバーの名前や既定値が変わるので、使う版のヘッダーで確認してください。

- Jorrit Rouwé. JoltPhysics, `Jolt/Physics/Vehicle/`（MIT ライセンス）. <https://github.com/jrouwe/JoltPhysics>

## 関連ページ

- [Jolt Physics](index.md)
- [制約（Constraint）](constraints.md)
- [キャラクター](character.md)
- [物体（Body）](bodies.md)
- [ソフトボディ](softbody.md)
- [公式サンプル（GitHub）](https://github.com/jrouwe/JoltPhysics)
