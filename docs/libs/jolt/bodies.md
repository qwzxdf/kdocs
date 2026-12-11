---
title: 物体（Body）
tags:
  - 外部ライブラリ
  - 物理演算
---

# 物体（Body）

箱を積む球を転がす扉を動かす。物理の世界でこれらをやるときの 1 つ 1 つの物が<strong>物体（Body）</strong>です。Jolt の物体は「形（Shape）が付いた剛体」で、位置・向き・速度・質量・摩擦・反発・レイヤーを持ちます。作るときの設定は `BodyCreationSettings` に書き作成・追加・削除と動かす操作は `BodyInterface` で行います。

このページでは物体の作り方から順に動き方の種類、質量と慣性、動ける自由度、摩擦と反発、減衰、力と速度の与え方、キネマティック、休止、センサー、接触リスナー、そしてマルチスレッドから触るときの決まりまでを解説します。

!!! tip "ポイント"
    物体は `BodyCreationSettings` に書いて `BodyInterface::CreateAndAddBody` で作ります。戻り値は `Body*` ではなく `BodyID` です。動き方は `Static`・`Kinematic`・`Dynamic` の 3 種類で、キネマティックは `MoveKinematic` で動かします。`PhysicsSystem::Update` の最中は物体や制約を読み書きできません。接触リスナーやアクティベーション リスナーは複数のスレッドから呼ばれるので、中では読むだけにして変更はあとでまとめて行います。

## 物体を作る

最初に球が 1 つ落ちるだけの物体を作ってみます。

```cpp
BodyInterface& bodies = physics_system.GetBodyInterface();

BodyCreationSettings settings(
    new SphereShape(0.5f),        // 形。半径 0.5 m の球
    RVec3(0.0_r, 5.0_r, 0.0_r),   // 位置（ワールド座標。単位はメートル）
    Quat::sIdentity(),            // 向き。回転なし
    EMotionType::Dynamic,         // 動き方。物理で動く
    Layers::ENEMY);               // ObjectLayer。衝突のルール

settings.mFriction = 0.5f;
settings.mRestitution = 0.3f;

BodyID id = bodies.CreateAndAddBody(settings, EActivation::Activate);
```

コンストラクタに渡す 5 つの引数は、それぞれ次の意味です。

- 形: `new SphereShape(...)` のように直接作ったものか `ShapeSettings::Create()` で作っておいた `ShapeRefC` を渡します。形は参照カウントで管理されていて、物体に渡すと物体が参照を持つので、自分で `AddRef` する必要はありません。作り方は[形](shapes.md)で解説します
- 位置: `RVec3` です。通常のビルドでは `float` の 3 次元ベクトルで、`JPH_DOUBLE_PRECISION` を定義したビルドでは `double` になります。`0.0_r` はどちらのビルドでも通る書き方です
- 向き: `Quat` です。`Quat::sIdentity()` が「回転なし」です
- 動き方: `EMotionType` です。次の節で説明します
- レイヤー: `ObjectLayer` です。どの物体と衝突するかはこのレイヤーで決まります（[レイヤー](layers.md)）

`CreateAndAddBody` の第 2 引数の `EActivation` は追加した直後に物体を起こすかどうかです。`Activate` なら次の `Update` からすぐ動きます。`DontActivate` なら休止状態で追加されて、何かが当たるか `ActivateBody` を呼ぶまで動きません。動かない地面や壁は `DontActivate` にします。

### 作成・追加・削除の関数

`CreateAndAddBody` は便利な近道で本来は「作る」と「世界に入れる」が別の操作です。

- `CreateBody(settings)`: 物体を作るだけで世界には入れません。`Body*` を返します
- `AddBody(id, activation)`: 作った物体を世界に入れます
- `RemoveBody(id)`: 世界から外します。物体そのものは残っているので、あとで `AddBody` し直せます
- `DestroyBody(id)`: 物体を完全に破棄します。世界に入ったままでは呼べません

`Body` は `new` で作れず `delete` もできません。作成は `CreateBody`、破棄は `DestroyBody` に限られます。`RemoveBody` は世界から外すだけでメモリは解放しないので、完全に消すときは `RemoveBody` に続けて `DestroyBody` も呼びます。

一時的に物体を無効にしたいだけなら `RemoveBody` してから、必要になったときに `AddBody` し直します。

### 大量の物体をまとめて追加する

物体を 1 つずつ追加すると、そのたびにブロードフェーズ（衝突候補を絞る木構造）が更新されできあがった木の質が落ちます。Jolt は質が落ちたときにトレースを出力しますし、極端な場合は木の内部ノードが足りなくなって `std::abort` が呼ばれます。数百個以上をまとめて入れるときはバッチの関数を使います。

```cpp
BodyIDVector ids;
for (const auto& s : level_settings) {
  ids.push_back(bodies.CreateBody(s)->GetID());
}

// 追加の準備。バックグラウンドのスレッドで実行できて、シミュレーションに影響しない
BodyInterface::AddState state = bodies.AddBodiesPrepare(ids.data(), (int)ids.size());

// まとめて世界に入れる。ここが原子的に（途中が見えない形で）行われる
bodies.AddBodiesFinalize(ids.data(), (int)ids.size(), state, EActivation::DontActivate);
```

`AddBodiesPrepare` は重い部分を担当して `AddBodiesFinalize` が実際に世界へ入れます。2 段階に分かれているのはステージの読み込み中にバックグラウンドで準備を進めて、最後の一瞬だけ世界に触れるようにするためです。読み込みを途中でやめるとき（ストリーミング中に遠ざかったときなど）は、`AddBodiesAbort` で準備したものを取り消します。まとめて外す `RemoveBodies` もあります。

どうしても 1 つずつ追加するしかないときは、追加が終わってから `PhysicsSystem::OptimizeBroadPhase()` で木を作り直します（[世界の初期化と更新](system.md)）。

## 動き方の種類（EMotionType）

`EMotionType` は物体がどう動くかを決めます。

<strong>静的（`Static`）</strong>はシミュレーションの対象外で動きません。地面・壁・建物のようにほかの物体から見て「動かない障害物」になるものに使います。質量は無限大として扱われます。

<strong>動的（`Dynamic`）</strong>は力・重力・衝突で動きます。ボール・箱・物理で動く敵など普通に「物理で動く物」はこれです。

<strong>キネマティック（`Kinematic`）</strong>は速度だけで動きます。力を受けない代わりにプログラムが決めた速度で動いて、ぶつかった動的な物体を押しのけます。動く床・エレベーター・扉のように物理に従わず決まった動きをするものに使います。

Jolt は動く物体にだけ `MotionProperties`（速度・質量・減衰などを持つ内部のデータ）を持たせて、静的な物体には持たせません。メモリを節約するためです。だから、静的として作った物体をあとで動的やキネマティックに切り替えることは、そのままでは**できません**。切り替える予定があるなら `BodyCreationSettings::mAllowDynamicOrKinematic = true` にして作ります。静的でも `MotionProperties` が確保されるので、切り替えられます。

静的な物体の位置を頻繁に変えるのは避けます。静的な物体は更新の少ない専用のブロードフェーズ レイヤーに入れる前提で設計されているので、動かすとそのレイヤーの木を作り直す必要が出て重くなります。動かしたいなら最初からキネマティックにします。

## 質量と慣性

動的な物体の動きやすさは <strong>質量</strong>（押したとき加速のしにくさ）と<strong>慣性テンソル</strong>（回したとき回しにくさ）で決まります。通常は、形の体積と密度から自動で計算されます。形の密度は `ShapeSettings::mDensity` で既定は 1000 kg/m³（水と同じ）です。

$$
m = \rho \, V
$$

$m$ は質量（kg）、$\rho$（ロー）は密度（kg/m³）、$V$ は形の体積（m³）です。密度が同じなら、体積が大きいほど重くなります。たとえば半径 0.5 m の球（$V = \frac{4}{3}\pi r^3 \approx 0.524\ \mathrm{m^3}$）は約 524 kg、一辺 1 m の立方体（$V = 1\ \mathrm{m^3}$）は 1000 kg です。1 m の箱が 1 トンになるので、ゲームの感覚より重くなりがちです。軽くしたいときは、密度ではなく次に説明する質量の上書きを使います。

質量の決め方は `BodyCreationSettings::mOverrideMassProperties`（`EOverrideMassProperties`）で 3 通りあります。

- `CalculateMassAndInertia`（既定）: 質量も慣性も形の密度から計算します
- `CalculateInertia`: 質量は `mMassPropertiesOverride.mMass` の値を使い慣性は密度から計算してから、その質量に合うようにスケールします
- `MassAndInertiaProvided`: 質量も慣性も `mMassPropertiesOverride` の値をそのまま使います

たとえば、体重 80 kg のキャラクターをカプセルの形はそのままで質量だけ指定するなら次のようにします。

```cpp
settings.mOverrideMassProperties = EOverrideMassProperties::CalculateInertia;
settings.mMassPropertiesOverride.mMass = 80.0f;   // kg
```

`MassAndInertiaProvided` が必須になるのは形が自分で質量を計算できない場合です。典型は `MeshShape` で三角形の集まりには「内側」がないので体積が決まりません。動的なメッシュを作るときは次のように両方を渡します。

```cpp
settings.mOverrideMassProperties = EOverrideMassProperties::MassAndInertiaProvided;
settings.mMassPropertiesOverride.mMass = 100.0f;
settings.mMassPropertiesOverride.mInertia = Mat44::sScale(10.0f);   // 慣性テンソル
```

自動計算された慣性を少しだけ調整したいときは、`mInertiaMultiplier` を使います。1 より大きいと回しにくく小さいと回しやすくなります。たとえば `2.0f` にすると箱が倒れにくくなります。この倍率は `MassAndInertiaProvided` のときは使われません（慣性を直接渡しているため）。

質量が極端に違う物体どうし（1 kg と 100 万 kg など）が接触すると、ソルバーの収束が悪くなって不安定になりやすいです。これは物理ソルバー一般の経験則で、Jolt の資料に数値の指針は書かれていません。比率は小さめに保つのが安全です。

## 動ける自由度（mAllowedDOFs）

物体は 3 軸の移動と 3 軸の回転で、合計 6 自由度を持ちます。`BodyCreationSettings::mAllowedDOFs` に `EAllowedDOFs` のフラグを組み合わせて渡すと動ける自由度を制限できます。フラグは `TranslationX`・`TranslationY`・`TranslationZ`・`RotationX`・`RotationY`・`RotationZ` で、ワールド空間の軸です。

既定は `EAllowedDOFs::All` です。2D ゲームのために XY 平面の移動と Z 軸まわりの回転だけを許すプリセット `EAllowedDOFs::Plane2D`（`TranslationX | TranslationY | RotationZ` と同じ）もあります。

```cpp
settings.mAllowedDOFs = EAllowedDOFs::Plane2D;   // 2D 風。Z 方向には動かず、Z 軸まわりにしか回らない
```

`EAllowedDOFs::None` は無効な値でクラッシュします。何も動かしたくないなら静的な物体にします。

## 摩擦と反発

`mFriction` と `mRestitution` はどちらも単位のない値で、通常は 0 から 1 の範囲で使います。

摩擦は 0 なら氷のように滑り 1 なら摩擦力が垂直抗力と同じ大きさになります。反発は 0 なら跳ねず 1 なら完全に弾性的に跳ね返ります。Jolt の既定は摩擦 0.2、反発 0 です。個々の値は負にもできますが 2 つを混ぜたあとの値が 0 を下回ってはいけません。

接触する 2 つの物体の値は 1 つに混ぜて使われます。既定の混ぜ方は、摩擦が幾何平均、反発が大きい方です。

$$
\mu = \sqrt{\mu_1 \, \mu_2}, \qquad e = \max(e_1, e_2)
$$

$\mu_1$、$\mu_2$ は接触する 2 つの物体の摩擦（0 で氷のように滑り、1 で摩擦力が垂直抗力と同じ大きさ）、$e_1$、$e_2$ は反発（0 で跳ねず、1 で完全に弾む）です。$\mu$ と $e$ が、その接触で使われる値になります。摩擦は 2 つの値の掛け算の平方根を取り、反発は大きいほうをそのまま採ります。

幾何平均にすると、片方が 0 の氷ならもう片方がどれだけ粗くても結果は 0 になります。足して 2 で割る算術平均だと、氷（0）と粗い床（0.8）で 0.4 になり、氷が滑らなくなります。幾何平均なら、同じ組み合わせが $\sqrt{0 \times 0.8} = 0$ で、氷の性質が保たれます。摩擦 0.2 の靴と摩擦 0.8 の床なら $\sqrt{0.2 \times 0.8} = 0.4$ です（算術平均なら 0.5）。両方が同じ値なら、結果もその値です（$\sqrt{0.5 \times 0.5} = 0.5$）。

反発が大きい方なのは、ゴムボールが何に当たっても跳ねるという感覚に合わせているためです。反発 0.8 のボールが反発 0 の床に当たっても $\max(0.8, 0) = 0.8$ で跳ね返ります。

混ぜ方を変えたいときは `PhysicsSystem::SetCombineFriction` と `SetCombineRestitution` に関数を渡します。関数は 2 つの物体とそれぞれの `SubShapeID`（どの部分形状が当たったか）を受け取ります。

```cpp
// 摩擦を、小さい方の値にする例
physics_system.SetCombineFriction(
    [](const Body& body1, const SubShapeID&, const Body& body2, const SubShapeID&) {
      return std::min(body1.GetFriction(), body2.GetFriction());
    });
```

`SubShapeID` を使えばメッシュの三角形ごとに摩擦を変えるような使い方もできます（公式のサンプルに `FrictionPerTriangleTest` があります）。作成後に値を変えるなら `BodyInterface::SetFriction` と `SetRestitution` です。

## 減衰（ダンピング）

`mLinearDamping` と `mAngularDamping` は物体の速度を毎ステップ少しずつ減らします。速度の変化は次の形です。

$$
\frac{dv}{dt} = -c \, v
$$

$v$ は物体の速度、$t$ は時間（秒）、$c$ は減衰の値（`mLinearDamping` または `mAngularDamping`）です。左辺は「速度が 1 秒あたりどれだけ変わるか」で、右辺の符号が負なので、速度と逆向きに、速度に比例した大きさで減ります。速いほど強く減速し、遅くなるほど減り方も小さくなるので、速度は 0 に近づくだけで負にはなりません。この式を解くと、$v(t) = v_0 \, e^{-ct}$（$v_0$ は最初の速度）になります。

既定の $c = 0.05$ で数えると、1 秒後の速度は最初の $e^{-0.05} \approx 0.95$ 倍、10 秒後は $e^{-0.5} \approx 0.61$ 倍、60 秒後でも $e^{-3} \approx 0.05$ 倍です。速度が半分になるまでは $\ln 2 / c \approx 13.9$ 秒かかります。ほとんど気にならない弱さです。$c = 0.5$ なら 1 秒で約 0.61 倍になり、箱がはっきり止まりやすくなります。

空気抵抗や水の抵抗のように速度に比例して減る物理モデルの簡易版で、接触や制約があるかどうかとは関係なく、いつでも働きます。0 を指定するとその減衰は無効になります。負の値は指定できません。

既定はどちらも 0.05 です。実際の空気抵抗の近似ではなく単純な指数減衰なので、「止まりやすくしたい」「いつまでも回り続けるのを防ぎたい」といった調整に使います。作成後に変えるには `Body::GetMotionProperties()` から `SetLinearDamping`・`SetAngularDamping` を呼びます。

```cpp
settings.mLinearDamping = 0.2f;    // 速度が減りやすい
settings.mAngularDamping = 0.5f;   // 回転が止まりやすい
```

## 位置・向き・速度を読む

`BodyInterface` から位置・向き・速度を読み取ります。

```cpp
RVec3 com = bodies.GetCenterOfMassPosition(id);
Quat rotation = bodies.GetRotation(id);
Vec3 velocity = bodies.GetLinearVelocity(id);
RMat44 world = bodies.GetWorldTransform(id);
```

`GetCenterOfMassPosition` は重心の位置で物理が実際に動かしている点です。`GetPosition` は物体の原点の位置で形によっては重心と一致しません。描画するときはメッシュの原点と合っている `GetPosition` か向きと位置をまとめた `GetWorldTransform` を使うと間違いにくいです。`OffsetCenterOfMassShape` で重心をずらした物体では 2 つが明確に違います。

## 力・衝撃・速度を与える

物体を動かす方法は力、衝撃、速度の直接指定の 3 つに分けられます。

`AddForce` は力を加えます。力は次の 1 ステップにしか効かないので、推進力や風のように継続して押すときは、固定ステップごとに呼び続けます。`AddTorque` は回転させる力です。

`AddImpulse` は衝撃（瞬間の力）です。ジャンプ、爆風、弾を撃ったときの反動のように 1 回だけ押したいときに使います。衝撃で変わる速度は質量に反比例します。同じ衝撃でも軽い物体ほど大きく動きます。

`SetLinearVelocity` と `SetAngularVelocity` は速度を直接上書きします。射出するときなどに使いますが、衝突の結果として決まるはずの速度を無視するので、キャラクターの移動などで毎フレーム上書きすると、押し合いの挙動が不自然になることがあります。

```cpp
bodies.AddImpulse(id, Vec3(0.0f, 500.0f, 0.0f));         // 上へ。単位は N·s
bodies.SetLinearVelocity(id, Vec3(5.0f, 0.0f, 0.0f));    // +X 方向へ 5 m/s
```

位置を直接変える `SetPosition`・`SetRotation`・`SetPositionAndRotation` は瞬間移動です。リスポーンやテレポートに使います。

次の点はどれも間違えると「動かない」「おかしい」になる落とし穴です。

- 物理の更新中は呼ばない。`PhysicsSystem::Update` の最中に物体を変更することはできません。呼ぶのは `Update` の前後です
- 休止中の物体は動かない。`AddForce` などをしても休止のままのことがあるので、`ActivateBody` を呼ぶか `EActivation::Activate` を渡します
- `Body` に直接 `SetLinearVelocity` を呼ぶと物体が起きない。`BodyInterface::SetLinearVelocity` は必要なら物体を起こしますが、`Body::SetLinearVelocity` は起こしません

## キネマティックな物体を動かす

キネマティックな物体を `SetPosition` で動かすと瞬間移動になります。移動前後で速度がないので上に乗っているものを運べずぶつかった相手も押せません。動く床やエレベーターは `MoveKinematic` を使います。

```cpp
// dt 秒後に、target の位置と向きにいるように、速度を計算して設定する
bodies.MoveKinematic(platform_id, target_position, target_rotation, dt);
```

`MoveKinematic` は「`dt` 秒後に目標へ着く速度」を物体に設定します。

$$
\mathbf{v} = \frac{\mathbf{x}_{\text{目標}} - \mathbf{x}_{\text{今}}}{\Delta t}
$$

$\mathbf{v}$ は設定される速度（m/s）、$\mathbf{x}_{\text{今}}$ は今の位置、$\mathbf{x}_{\text{目標}}$ は `target_position`、$\Delta t$ は引数の `dt` です。位置の差を時間で割った平均の速さになります。たとえば目標が 0.5 m 先で $\Delta t = 1/60$ 秒なら、速度は $0.5 \div (1/60) = 30\ \mathrm{m/s}$ です。`dt` を実際のステップの長さと違う値にすると、目標に着く時刻がずれます。実際に動くのは次の `Update` のときで、そこで速度に従って位置が進みます。そのため、固定ステップごとにステップの長さを `dt` にして呼びます。

## スリープ（休止）

画面のどこにも動きがない積み木まで毎フレーム計算するのは無駄です。Jolt は動かなくなった物体を自動で休止させます。

休止の単位は<strong>島（island）</strong>です。接触や制約でつながっている動的な物体のかたまりを島と呼びます。静的な物体は島に含まれません。ステップの終わりに島の中のすべての物体が静止しているなら島ごとスリープします。スリープ中の物体も衝突の検出は続くので、ほかの物体が当たれば起きます。

```cpp
bodies.ActivateBody(id);       // 起こす
bodies.DeactivateBody(id);     // 寝かせる
bool awake = bodies.IsActive(id);
```

起きるのは起きている物体が接触したときと `ActivateBody` を呼んだときです。物体を `RemoveBody` で消しても周りの物体は自動では起きません。上に積んでいた箱を支えていた床を消したのに、箱が宙に浮いたままといったことが起きます。消したあとでその物体の AABB（軸に平行な箱の範囲）を渡して `BodyInterface::ActivateBodiesInAABox` を呼びます。複数を消したときはそれらをまとめた AABB を渡します。

休止までの条件は `PhysicsSettings` で調整します。`mTimeBeforeSleep` は静止してから休止するまでの時間（秒）で `mPointVelocitySleepThreshold` は、静止とみなす点の速度の上限です。Jolt は物体のローカルな境界箱の大きい 2 軸と重心の計 3 点の動きを見て、それが一定の範囲に収まっている時間を数えています。

休止させたくない物体は `BodyCreationSettings::mAllowSleeping = false` にします。

## センサー（トリガー）

ゴール地点、ダメージを受ける床、イベントの開始位置のように「入った」ことだけを知りたい領域があります。<strong>センサー</strong>は物理的な衝突（めり込みの解決）をせず接触したことだけを `ContactListener` で通知する物体です。

```cpp
BodyCreationSettings sensor(new BoxShape(Vec3(2.0f, 2.0f, 2.0f)), position, Quat::sIdentity(),
                            EMotionType::Static, Layers::SENSOR);
sensor.mIsSensor = true;
bodies.CreateAndAddBody(sensor, EActivation::DontActivate);
```

作るときに `mIsSensor = true` にするか作ったあとで `Body::SetIsSensor` を呼びます。センサーが検出できるのは動的またはキネマティックな物体です。

センサーの動き方でコストと検出の範囲が変わります。

静的なセンサーはいちばん安いセンサーです。検出できるのは起きている物体だけで、物体が休止すると接触が失われます。位置を動かすには `BodyInterface::SetPosition` を使います。

キネマティックまたは動的なセンサーは、作ったあとで起こしておく必要があります。休止している物体も検出できますが、そのぶん実行時のコストが高くなります。

静的な物体を検出したいときは `mCollideKinematicVsNonDynamic = true` にします（作成後は `Body::SetCollideKinematicVsNonDynamic`）。

センサーが対応しているモーション クオリティは、今のところ `Discrete` だけです。

大きなセンサーが巨大なメッシュやハイトフィールドに重なると、コールバックが大量に呼ばれて、接触キャッシュが埋まります。センサーは静的な物体とあまり衝突しない専用の ObjectLayer に入れて、必要な相手とだけ衝突するように設定します。

センサーを一時的に無効にするには `RemoveBody` して、あとで `AddBody` します。または `BodyInterface::SetObjectLayer` で何とも衝突しないレイヤーに移します。その場合、ブロードフェーズのレイヤーも何とも衝突しないものにしておくと確実です。

## 接触リスナー

物体が当たった離れたといった出来事を受け取るのが `ContactListener` です。

```cpp
class MyContactListener : public ContactListener {
 public:
  ValidateResult OnContactValidate(const Body& body1, const Body& body2, RVec3Arg base_offset,
                                   const CollideShapeResult& result) override {
    return ValidateResult::AcceptAllContactsForThisBodyPair;
  }

  void OnContactAdded(const Body& body1, const Body& body2, const ContactManifold& manifold,
                      ContactSettings& io_settings) override {
    std::lock_guard lock(mutex_);
    events_.push_back({body1.GetID(), body2.GetID(), ContactEvent::kBegin});
  }

  void OnContactRemoved(const SubShapeIDPair& pair) override {
    std::lock_guard lock(mutex_);
    events_.push_back({pair.GetBody1ID(), pair.GetBody2ID(), ContactEvent::kEnd});
  }

  std::vector<ContactEvent> TakeEvents() {
    std::lock_guard lock(mutex_);
    return std::exchange(events_, {});
  }

 private:
  std::mutex mutex_;
  std::vector<ContactEvent> events_;
};

MyContactListener listener;
physics_system.SetContactListener(&listener);
```

4 つのコールバックの役割を説明します。

`OnContactValidate` は接触の詳細が計算された直後、まだ接触として登録される前に呼ばれます。ここで `Reject...` を返すとその接触を無視できます。ただし、フィルタリングの最後の段階で、コストが最も高いのでここで捨てるくらいなら前の段階（レイヤーやグループ フィルター）で除外するほうが速くなります（[レイヤー](layers.md)）。

`OnContactAdded` は新しい接触ができたときに 1 回呼ばれます。`ContactManifold` に接触点と法線、貫入の深さがあり `ContactSettings` を書き換えると、その接触の混ぜ後の摩擦・反発をその場で変えられます。

`OnContactPersisted` は接触が続いているあいだ毎ステップ呼ばれます。

`OnContactRemoved` は接触がなくなったときに呼ばれます。物体は壊れているかもしれないので、この関数には `SubShapeIDPair`（2 つの物体の ID と部分形状 ID）だけが渡されます。

リスナーは物理のジョブから複数のスレッドで同時に呼ばれます。ミューテックスで守るかスレッドごとのバッファに書くなどスレッド安全に作ります。そして、リスナーの中では物体を読むだけにします。物体の削除や追加、位置の変更をしてはいけません。この例のようにイベントを溜めておいて、`Update` が終わったあとにメインのスレッドで処理します（[ECS・ゲームとの連携](integration.md)）。

`BodyActivationListener`（物体が起きた・寝た）も同じ規則です。`PhysicsStepListener` だけはステップ中に呼ばれますが、物体と制約を読み書きしてもよい代わりに追加と削除はできません。

## BodyID とマルチスレッドからのアクセス

物体を指す方法は 2 つあります。`BodyID` はインデックスと連番を詰めた 32 ビットの ID で、物体が消えたあとに使っても連番が違うので別の物体と取り違えにくい作りです。同じ ID が再利用されるのは、追加と削除を何度も繰り返したあとです。`Body*` は物体そのものへのポインタです。物体が消えるとぶら下がるので、危険です。普通は、`BodyID` を持っておいて `BodyInterface` から操作します。

`BodyInterface` にはロックありとロックなしの 2 種類があります。ロックありは内部で物体ごとのミューテックスを取ります。物体ごとに個別のミューテックスを持つとメモリが多くなるので、固定数のミューテックスの配列（`MutexArray`）に物体をハッシュで割り振っています。ロックなしはユーザーが安全に使う責任を持ちます。

`BodyInterface` に無い操作はロックして `Body` を直接触ります。

```cpp
// 読む。Succeeded で、物体がまだあるか（取り除かれていないか）を確かめる
BodyLockRead lock(physics_system.GetBodyLockInterface(), id);
if (lock.Succeeded()) {
  const Body& body = lock.GetBody();
  float friction = body.GetFriction();
}
```

書くときは `BodyLockWrite` です。ロックはスコープを抜けると自動で解除されます。

複数の物体を同時に読み書きするときは、`BodyLockRead` を複数並べてはいけません。スレッド A が `a` → `b`、スレッド B が `b` → `a` の順に取ると、デッドロックします。`BodyLockMultiRead` と `BodyLockMultiWrite` は決まった順序でロックを取るので、この問題が起きません。

単一スレッドで使うならロックなしのインターフェース（`GetBodyInterfaceNoLock`）と `Body*` を使えます。ただし、次の制限があります。

- `PhysicsSystem::Update` の最中は物体も制約も読み書きできません。`Update` が始まるとすべての物体と制約のミューテックスがロックされます
- `ContactListener` と `SoftBodyContactListener` のコールバックは `Update` の最中に複数のスレッドから呼ばれます。中では物体のデータを読むだけにします
- `BodyActivationListener` も同じで読むだけです
- `PhysicsStepListener` も複数のスレッドから呼ばれますが、物体と制約の読み書きはできます。追加と削除はできません

マルチスレッドで使うなら `BodyID` とロックありのインターフェースを使います。ポインタを使ってよいのは所有者がはっきりしているときだけです。

## BodyCreationSettings のそのほかの項目

ここまでで取り上げなかったよく使う項目です。

- `mGravityFactor`: 重力の倍率です。既定は 1 で 0 にすると重力を受けません
- `mMotionQuality`: `EMotionQuality` です。既定は `Discrete` で高速な小さな物体が薄い壁をすり抜けることがあります。`LinearCast` にすると通常のステップのあとに取りこぼした衝突を形状キャストで探して、当たった位置まで物体を戻します。仕組みと限界は[衝突検出の詳細](collision.md)で説明します
- `mUserData`: 64 ビットの自分用のデータです。エンティティ ID を入れておくと接触リスナーから相手のエンティティが分かります
- `mObjectLayer`: 物体が属するレイヤーです。作ったあとは `BodyInterface::SetObjectLayer` で変えられます

## よくあるミス

??? failure "静的な物体を `SetPosition` で動かして、重くなる・おかしくなる"
    静的な物体を動かすとブロードフェーズの更新が重くなります。動かすなら最初から `Kinematic` にします。静的から切り替えたいなら `mAllowDynamicOrKinematic = true` で作ります。

??? failure "`RemoveBody` だけで、メモリが増え続ける"
    `RemoveBody` は世界から外すだけです。完全に消すなら `DestroyBody` も呼びます。

??? failure "1 つずつ `CreateAndAddBody` して、読み込みが遅い・abort する"
    ブロードフェーズの木の質が落ちて、極端な場合はノードが足りなくなります。`AddBodiesPrepare` と `AddBodiesFinalize` でまとめて追加します。

??? failure "休止した物体に `AddForce` しても動かない"
    `ActivateBody` を呼ぶか `EActivation::Activate` を渡します。

??? failure "物体を消したのに、上に乗っていた物が宙に浮く"
    `RemoveBody` では周りの物体は起きません。消した物体の AABB で `ActivateBodiesInAABox` を呼びます。

??? failure "キネマティックを `SetPosition` で動かしたら、乗っている物が運ばれない"
    瞬間移動には速度がありません。`MoveKinematic` を使います。

??? failure "接触リスナーの中で物体を削除して、クラッシュする"
    コールバックは物理のジョブから呼ばれます。イベントを溜めて `Update` のあとに処理します。

??? failure "`mAllowedDOFs = EAllowedDOFs::None` でクラッシュする"
    `None` は無効です。何も動かさないなら静的な物体にします。

??? failure "高速な弾が壁をすり抜ける"
    `mMotionQuality = EMotionQuality::LinearCast` にするか `collision_steps` を増やします。

## これだけ覚える

!!! abstract "まとめ"
    - [x] `BodyCreationSettings` ＋ `CreateAndAddBody` で作って、`BodyID` で扱う。削除は `RemoveBody` → `DestroyBody`
    - [x] 大量に追加するときは、`AddBodiesPrepare` → `AddBodiesFinalize`
    - [x] 動き方は `Static`・`Kinematic`・`Dynamic`。動かすなら静的でなくキネマティックにする
    - [x] 質量は `mOverrideMassProperties` で決める。メッシュは `MassAndInertiaProvided` が必須
    - [x] 力は毎ステップ `AddForce`、衝撃は `AddImpulse`、キネマティックは `MoveKinematic`
    - [x] 物体を消したら、周りを `ActivateBodiesInAABox` で起こす
    - [x] 接触リスナーは複数のスレッドから呼ばれる。中では読むだけで変更はあとで

## 参考資料

このページは Jolt Physics の公式ドキュメント「Architecture of Jolt Physics」の、Bodies・Sensors・Sleeping・Collision Filtering の節と、既存のサンプルコードを元に書いています。API リファレンス（Doxygen のクラスの詳細）は読んでいません。関数の引数の細かい型や `BodyLockMultiRead` の使い方などは、使うバージョンのヘッダーで確認してください。

- Jorrit Rouwé. *Architecture of Jolt Physics*. <https://jrouwe.github.io/JoltPhysics/>（Bodies、Sensors、Sleeping の各節）
- JoltPhysics リポジトリ（HelloWorld と Samples）. <https://github.com/jrouwe/JoltPhysics>

## 関連ページ

- [Jolt Physics](index.md)
- [形（Shape）](shapes.md)
- [レイヤー](layers.md)
- [衝突検出の詳細](collision.md)
- [世界の初期化と更新](system.md)
- [ECS・ゲームとの連携](integration.md)
- [ハンドル](../../engine/handle.md)
