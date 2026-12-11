---
title: キャラクター
tags:
  - 外部ライブラリ
  - 物理演算
---

# キャラクター

プレイヤーや敵を普通の動的な剛体で作ると、操作感が悪くなります。摩擦で滑る坂で止まらない段差の角に引っかかる壁に押しつけると張り付く。ゲームのキャラクターに必要なのは、物理的な正しさより思ったとおりに動くことです。Jolt はこの用途のために `Character` と `CharacterVirtual` の 2 つを用意しています。このページは 2 つの違いから始めて、`CharacterVirtual` の設定、毎フレームの更新、階段と床への吸着、接触のコールバック、キャラクターどうしの衝突、形の切り替え（しゃがみ）をヘッダーの宣言に沿って解説します。

!!! tip "ポイント"
    プレイヤーには `CharacterVirtual` を使います。物理世界の中の物体ではなく `NarrowPhaseQuery` で衝突を調べながら、自分で動かすキャラクターです。移動は「速度を設定してから `ExtendedUpdate`」の 1 本で、階段と床への吸着も含みます。重力は自動では掛からないので、速度に自分で足します。`CharacterVirtual` は `PhysicsSystem` に登録されないので、`SaveState` も自分で呼びます。

## Character と CharacterVirtual

### Character（剛体版）

`Character` は 1 つの剛体（普通はカプセル）を持ち移動だけを許して、常に直立させたキャラクターです。ほかの物体と一緒に `PhysicsSystem::Update` でシミュレーションされるので、押し合いが自然に起こり処理も安価です。アプリは速度を設定して動かします（運動学的な操作）。ただし、プレイヤーに必要な「急に止まる」「壁をずるずる滑らない」といった非物理的な動きは、苦手です。

`Character` の使い方は次のとおりです。

1. `CharacterSettings` に形、質量（`mMass`、既定 80 kg）、摩擦（`mFriction`、既定 0.2）、重力係数（`mGravityFactor`、既定 1）、動ける自由度（`mAllowedDOFs`、既定は並進だけ）、レイヤー（`mLayer`）を設定します
2. `new Character(&settings, 位置, 回転, ユーザー データ, &physics_system)` で作り `AddToPhysicsSystem()` で世界に追加します
3. 毎フレーム、`SetLinearVelocity` などで速度を決めます。`AddImpulse` で撃力も加えられます
4. `PhysicsSystem::Update` のあとで `PostSimulation(最大の分離距離)` を呼びます

`PostSimulation` の引数は「床とキャラクターが、この距離以内にあれば立っているとみなす」距離（m）です。これを呼ぶと接地の情報（`GetGroundState()` など）が更新されます。

`SetShape(形, 最大の貫入の深さ)` で立ち姿とかがみ姿を切り替えられます。`FLT_MAX` 以外を渡すと切り替えた形が世界とその深さを超えて重ならないか先に調べ、重なるなら切り替えずに `false` を返します。

### CharacterVirtual（仮想キャラクター）

`CharacterVirtual` は剛体を持たず `CharacterVirtual::Update` の中で、`NarrowPhaseQuery` による衝突検出だけで動きます。「仮想」の名のとおりほかの物体からは見えません。利点は更新の位置をフレームのどこにでも置けること。欠点は動いている間に剛体へインパルスを与えるため、更新の順序によっては不自然な動きが出ること（下降するエレベーターの上で浮いて見える、など）とほかの物体から存在が見えないことです。複数の `CharacterVirtual` は並列に更新できます。

<strong>`CharacterVirtual` は `PhysicsSystem` が追跡しません。</strong>`PhysicsSystem::SaveState` はその状態を保存しないので、`CharacterVirtual::SaveState` を自分で呼びます（[決定性](determinism.md)）。また、レイキャストは `CharacterVirtual` に当たりません。当てたいときは `NarrowPhaseQuery::CastRay` に加えて `CharacterVirtual::GetTransformedShape()` の `CastRay` も呼びます。ほかの物体にも見える存在にしたい場合は、後述の内側の剛体を使います。

`CharacterVirtual` には次の機能があります。

- 壁ずり（壁に当たったら壁に沿った成分だけ残す）
- エレベーターや動く床に乗る
- 急な坂の判定（漏斗のように両側が急でも底には立てる）
- 階段を上る坂で床に張りつく（`ExtendedUpdate`）
- 宇宙船の中のようなローカルな座標系での移動（公式サンプルの `CharacterSpaceShipTest`）

### 使い分け

押し合いが自然に起きてほしい単純な AI や物理が主体のゲームには `Character` を使います。階段・坂・動く床を含めて操作感を作り込むプレイヤーや敵には `CharacterVirtual` を使います。

## 共通の設定（CharacterBaseSettings）

`Character` と `CharacterVirtual` の設定は `CharacterBaseSettings` を共通の基底にしています。

`mUp`（既定は Y 軸）はキャラクターの上方向です。重力の向きと違ってもよく球面の惑星の上を歩くキャラクターなどは、毎フレームこれを変えます（`SetUp`）。

`mShape` はキャラクターの体積を表す形です。普通はカプセルですが <strong>形の底が原点に来る</strong>ように作ります。カプセルの中心が原点だと足が地面にめり込みます。`CapsuleShape` を `RotatedTranslatedShape` で持ち上げて作ります。

`mMaxSlopeAngle`（既定 50 度、ラジアンで渡す）は歩ける坂の最大の角度です。これより急な面は立てない地面として扱われます。`mSupportingVolume` はキャラクターのローカル空間で定義した平面で、この平面より後ろ（下）の接触だけが、キャラクターを支えられます。それより前（上）の接触は壁としてだけ働きます。たとえば、カプセルの下半分だけで立つなら `Plane(Vec3::sAxisY(), -0.3f)` のようにします。既定ではどんな接触も受け入れます。

`mEnhancedInternalEdgeRemoval`（既定 `false`）はメッシュの内部の辺で起こるゴースト衝突をより念入りに取り除く設定です。滑らかになる代わりに重くなります（[衝突検出の詳細](collision.md)）。

## CharacterVirtual を作る

```cpp
Ref<CharacterVirtualSettings> settings = new CharacterVirtualSettings();
settings->mShape = RotatedTranslatedShapeSettings(
    Vec3(0, 0.9f, 0), Quat::sIdentity(), new CapsuleShape(0.6f, 0.3f)).Create().Get();
settings->mMaxSlopeAngle = DegreesToRadians(45.0f);
settings->mUp = Vec3::sAxisY();
settings->mSupportingVolume = Plane(Vec3::sAxisY(), -0.3f);
settings->mMass = 70.0f;
settings->mMaxStrength = 100.0f;

character = new CharacterVirtual(settings, RVec3(0, 2, 0), Quat::sIdentity(), &physics_system);
```

`CharacterVirtualSettings` の項目を動きの設定ごとに説明します。

### 質量と力

`mMass`（既定 70 kg）はキャラクターが下の物体を押す力の計算に使います。乗った物体に重力による力を掛けるためです。`mMaxStrength`（既定 100 N）はキャラクターがほかの物体を押す力の上限です。重い物はこの力では動きません。`mShapeOffset` は形をローカル空間でずらす量です。実行中に変えると形が衝突の中へ瞬間移動することがあります。`mID`（`CharacterID`）は決定的な並べ替えと接触が消えたときの通知で、キャラクターを識別する ID です。既定では自動で採番されます。

### 衝突の動かし方

- `mPredictiveContactDistance`（既定 0.1 m）: 形の外側をこの距離だけ先読みして接触を探します。0 にすると滑る向きが計算できなくなり引っかかりやすくなります。大きすぎるとゴースト衝突が起きます
- `mCharacterPadding`（既定 0.02 m）: ジオメトリから、この距離だけ離れて止まります。スイープが何かに当たる回数を減らして、コストを下げ引っかかるのを防ぎます
- `mCollisionTolerance`（既定 0.001 m）: どこまでの貫入を許すか
- `mMaxCollisionIterations`（既定 5）: 衝突の検出と移動のループの最大回数
- `mMaxConstraintIterations`（既定 15）: 拘束を解く繰り返しの最大回数
- `mMinTimeRemaining`（既定 0.0001 秒）: 残りの時間がこれ以下なら打ち切ります
- `mPenetrationRecoverySpeed`（既定 1）: めり込みを解消する速さ。0 なら何も解消されず 1 なら 1 回の更新で全部解消されます
- `mBackFaceMode`（既定 `CollideWithBackFaces`）: 三角形の裏側に衝突するか。既定では裏からでも通り抜けられません
- `mMaxNumHits`（既定 256）: 集める接触の最大数。複雑な形では超えることがありそのとき遠いものから捨てます。`GetMaxHitsExceeded()` で超えたかを調べられます
- `mHitReductionCosMaxAngle`（既定 0.999、約 2.5 度）: 法線の向きがほぼ同じ接触をまとめる角度のしきい値。-1 でまとめません

### 内側の剛体

`mInnerBodyShape` に形を渡すとキャラクターに追従する内側の剛体が作られます。これがあると次のことが起きます。

- `NarrowPhaseQuery::CastRay` などの通常の衝突テストが、キャラクターに当たります
- 通常の `ContactListener` が呼ばれます（`CharacterContactListener` と並行して）
- `LinearCast` の高速な物体が 1 ステップでキャラクターを通り抜けません

`mInnerBodyLayer` はその剛体のレイヤーです。決定的なシミュレーションでは `mInnerBodyIDOverride` で、決まった `BodyID` を指定します。内側の形を変えたいときは `SetShape` が成功したあとに `SetInnerBodyShape` を呼びます。`GetInnerBodyID()` でその物体を取れます。

## 毎フレームの更新

<svg class="fig flow" viewBox="0 0 1035 112" role="img" aria-label="CharacterVirtual：ゲームが速度を決め、Jolt が、衝突・階段・坂を処理する"><defs><marker id="fl58645" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">CharacterVirtual：ゲームが速度を決め、Jolt が、衝突・階段・坂を処理する</text><line x1="191.0" y1="64.0" x2="249.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl58645)"/><line x1="457.0" y1="64.0" x2="515.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl58645)"/><text x="486.0" y="58.0" text-anchor="middle" style="font-size:12px">設定</text><line x1="786.0" y1="64.0" x2="844.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl58645)"/><text x="815.0" y="58.0" text-anchor="middle" style="font-size:12px">階段・坂・壁</text><rect x="28.0" y="44.0" width="160" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="108.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">入力 （移動の向き）</text><circle cx="30.0" cy="46.0" r="10" fill="#4c8bf5"/><text x="30.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="252.0" y="44.0" width="202" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="353.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">速度を決める （ゲーム側）</text><circle cx="254.0" cy="46.0" r="10" fill="#2ea043"/><text x="254.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="518.0" y="44.0" width="265" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="650.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">CharacterVirtual ExtendedUpdate</text><circle cx="520.0" cy="46.0" r="10" fill="#e5a828"/><text x="520.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="847.0" y="44.0" width="160" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="927.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">衝突を解決した 位置</text><circle cx="849.0" cy="46.0" r="10" fill="#e5484d"/><text x="849.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text></svg>

```cpp
void UpdateCharacter(float dt, const Vec3& move_direction, bool jump) {
  Vec3 current = character->GetLinearVelocity();

  Vec3 ground_velocity = character->GetGroundVelocity();
  bool on_ground = character->GetGroundState() == CharacterBase::EGroundState::OnGround;

  Vec3 new_velocity;
  if (on_ground) {
    new_velocity = move_direction * kMoveSpeed + ground_velocity;   // 床と一緒に動く
    if (jump) new_velocity += Vec3(0, kJumpSpeed, 0);
  } else {
    new_velocity = Vec3(move_direction.GetX() * kAirControl, current.GetY(),
                        move_direction.GetZ() * kAirControl);
    new_velocity += physics_system.GetGravity() * dt;               // 重力は自分で足す
  }
  character->SetLinearVelocity(new_velocity);

  CharacterVirtual::ExtendedUpdateSettings update_settings;
  update_settings.mStickToFloorStepDown = Vec3(0, -0.5f, 0);
  update_settings.mWalkStairsStepUp = Vec3(0, 0.4f, 0);

  character->ExtendedUpdate(dt, physics_system.GetGravity(), update_settings,
                            physics_system.GetDefaultBroadPhaseLayerFilter(Layers::PLAYER),
                            physics_system.GetDefaultLayerFilter(Layers::PLAYER),
                            {}, {}, *temp_allocator);
}
```

まず、接地状態を調べます（`GetGroundState()`）。次に、入力から速度を決めます。速度は、接地して地面から離れる向きに動いていないとき、次の式です。

$$
\mathbf{v} = \mathbf{v}_{\text{床}} + \mathbf{v}_{\text{入力}} + \mathbf{v}_{\text{ジャンプ}} + \Delta t \, \mathbf{g}
$$

それ以外のとき（空中など）は、次の式です。

$$
\mathbf{v} = \mathbf{v}_{\text{垂直}} + \mathbf{v}_{\text{入力}} + \Delta t \, \mathbf{g}
$$

$\mathbf{v}$ は `SetLinearVelocity` に渡す速度（m/s）です。$\mathbf{v}_{\text{床}}$ は立っている床の速度（動く床に乗せて運ぶため）、$\mathbf{v}_{\text{入力}}$ は入力から決めた水平の速度、$\mathbf{v}_{\text{ジャンプ}}$ はジャンプの垂直の初速、$\mathbf{v}_{\text{垂直}}$ は今の垂直方向の速度、$\Delta t$ は 1 回の `Update` の時間、$\mathbf{g}$ は重力加速度ベクトルです。最後の項 $\Delta t \, \mathbf{g}$ が、1 ステップぶんの重力による速度の増え方になります。

$\Delta t = 1/60$ 秒、$\mathbf{g} = (0, -9.81, 0)$ なら、1 ステップで垂直の速度が約 $0.16\ \mathrm{m/s}$ ずつ下向きに増え、60 ステップ（0.5 秒）で約 $4.9\ \mathrm{m/s}$ になります。接地していれば、この項を足さないので、床に押しつけられて速度が溜まり続けることはありません。`SetLinearVelocity` で速度を渡し `ExtendedUpdate` を呼びます。<strong>重力は `Update` が自動で掛けません。</strong>引数の `inGravity` はキャラクターが物体の上に立っているとき下の物体を押し下げる力にだけ使われます。

最後の 4 つの引数は順に `BroadPhaseLayerFilter`、`ObjectLayerFilter`、`BodyFilter`、`ShapeFilter` です（[クエリ](queries.md)）。`{}` は何も除外しません。`TempAllocator` は一時的な確保に使われ関数が戻るまでにすべて解放されます。

### Update

`Update(dt, 重力, 4 種のフィルター, アロケータ)` は基本の移動です。現在の速度に従って衝突しながら動きます。氷のような滑る地面は地面の材質を調べて、速度や最大の坂の角度を毎フレーム調整して、再現します。

### WalkStairs と CanWalkStairs

`CanWalkStairs(望む速度)` はキャラクターが急すぎる斜面（壁など）に向かって動いているときに `true` を返します。そのとき、`WalkStairs` を呼びます。`WalkStairs` は上、前、下の順にキャストして登れる位置を探します。

- `inStepUp`: 上に上がる向きと距離。登れる段差の最大の高さです
- `inStepForward`: 上がったあとに前へ進む向きと距離
- `inStepForwardTest`: 高い頻度で更新すると、`inStepForward` が小さくなり降りるときに段の側面に当たって、法線が最大の坂の角度を超えることがあります。その場合に上の位置からこの距離で、もう一度試します
- `inStepDownExtra`: 降りるとき追加で下へ動く量です。上り下りで高さを変えたいときに使います。上と逆の向きにします

戻り値は階段を登れたかです。

### StickToFloor

小さな段差の上で水平に動き出すと垂直の速度が 0 で、水平の速度が大きいため床との接触を失います。`StickToFloor(inStepDown, ...)` は下向きにもう一度衝突を調べて、床が距離内にあればキャラクターを床に押しつけます。見つからなければ `false` です。

### ExtendedUpdate

`ExtendedUpdate` は `Update` ＋ `StickToFloor` ＋ `WalkStairs` をまとめたものです。公式のヘッダーはこれを「組み合わせ方の例」として書いています。設定は `ExtendedUpdateSettings` です。

- `mStickToFloorStepDown`（既定 (0, -0.5, 0)）: 下向きに吸着する距離。ゼロで無効
- `mWalkStairsStepUp`（既定 (0, 0.4, 0)）: 登れる段差の高さ。ゼロで無効
- `mWalkStairsMinStepForward`（既定 0.02）: 前に進む最小の量。大きさだけで向きは今の速度から決まります
- `mWalkStairsStepForwardTest`（既定 0.15）: 上の `inStepForwardTest`
- `mWalkStairsCosAngleForwardContact`（既定 cos 75 度）: 床の法線の水平成分と進行方向の角度が、これ以内なら前方テストを接触の法線に向けて調整します
- `mWalkStairsStepDownExtra`（既定 0）: 上の `inStepDownExtra`

### 接触の通知を 1 回にまとめる

`Update`、`WalkStairs`、`StickToFloor`、`ExtendedUpdate` はそれぞれ内部で接触の変化を追跡します。複数の操作を続けて呼ぶと同じ接触に追加と継続の両方のコールバックが呼ばれます。`StartTrackingContactChanges()` と `FinishTrackingContactChanges()` で囲むと接触ごとに 1 回のコールバックにまとめられます。

### そのほかの操作

- `CancelVelocityTowardsSteepSlopes(望む速度)`: `Update` の前に呼ぶと急な斜面へ登る向きの成分を取り除いた速度を返します
- `RefreshContacts(...)`: テレポートしたあとに新しい位置の接触を調べ直します
- `UpdateGroundVelocity()`: 衝突検出をやり直さずに地面の速度だけを更新します。`RefreshContacts` より速く精度は劣ります
- `SetPosition`、`SetRotation`: 位置と回転を直接設定します。内側の剛体も更新されます
- `GetActiveContacts()` と `HasCollidedWith(...)`: 今の接触の一覧と最近の操作で衝突したかの確認です

## 接地の状態

`GetGroundState()` は 4 つの状態を返します。

- `OnGround`: 歩ける地面に立っています。自由に動きジャンプできます
- `OnSteepGround`: 急すぎる坂（`mMaxSlopeAngle` を超える）にいます。これ以上は登れません。滑り落ちたいならアプリが下向きの速度を足します
- `NotSupported`: 何かに触れているが、支えられていません。落ちるべきですが `GetGroundXxx` は触れている物体の情報を返します
- `InAir`: 何にも触れていません

`IsSupported()` は `OnGround` か `OnSteepGround` のとき `true` です。地面の情報は `GetGroundPosition()`（接触点）、`GetGroundNormal()`、`GetGroundVelocity()`（動く床の速度）、`GetGroundMaterial()`、`GetGroundBodyID()`（消えていることがあるので、使う前に確かめます）、`GetGroundSubShapeID()`、`GetGroundUserData()` で取れます。

ジャンプは `OnGround` のときだけ許します。落ち始めてから少しの間だけ許す（コヨーテタイム）などの調整は、ゲーム側の仕事です。

動く床に乗せるには `GetGroundVelocity()` を速度に足します。エレベーターや回る床に乗ったキャラクターが、一緒に運ばれます。

## 接触のコールバック（CharacterContactListener）

`CharacterContactListener` を継承して `SetListener` で登録します。物体との接触では次のコールバックが呼ばれます。キャラクターとの接触（`CharacterVirtual` どうし）には、`OnCharacterContact…` という名前の対応する関数があります。

```cpp
class MyCharacterListener : public CharacterContactListener {
 public:
  bool OnContactValidate(const CharacterVirtual* character, const CharacterContact& contact) override {
    return true;                       // false にすると、この接触を無視する（すり抜ける）
  }

  void OnContactAdded(const CharacterVirtual* character, const CharacterContact& contact,
                      CharacterContactSettings& io_settings) override {
    io_settings.mCanPushCharacter = false;   // この物体は、キャラクターを押せない
  }

  void OnAdjustBodyVelocity(const CharacterVirtual* character, const Body& body2,
                            Vec3& io_linear_velocity, Vec3& io_angular_velocity) override {
    // ベルトコンベアのように、キャラクターから見た床の速度を変える
  }
};

character->SetListener(&listener);
```

- `OnAdjustBodyVelocity`: キャラクターから見た物体の速度を調整します。コンベアや慣性を打ち消す宇宙船の床に使えます。`body2` は呼び出し中ロックされているので、自由に読めます
- `OnContactValidate`: 接触が有効かを決めます。`false` を返すとその接触は無視されます
- `OnContactAdded`: 物体に初めて当たったときに呼ばれます。`CharacterContactSettings` の `mCanPushCharacter`（物体がキャラクターを押せるか既定 `true`）と `mCanReceiveImpulses`（キャラクターが物体に撃力を与えられるか、既定 `true`）を変えられます。`mCanReceiveImpulses` は剛体に対してだけ効きます。別の `CharacterVirtual` は自分の更新の中でしか動かせないので、相手の `OnCharacterContactAdded` で `mCanPushCharacter` を `true` にします
- `OnContactPersisted`: 接触が続いているとき毎回呼ばれます。引数は `OnContactAdded` と同じです
- `OnContactRemoved`: 接触が切れたときに呼ばれます。その時点で物体やサブ形状が存在する保証はありません。ID だけが渡されます
- `OnContactSolve`: 拘束を解くときに接触ごとに呼ばれます。計算された速度（壁に沿って滑る速度）を `ioNewCharacterVelocity` で上書きできます。特定の面で滑らないようにしたいといった用途です

接触の情報は `CharacterContact` で渡されます。接触点（`mPosition`）、接触点の速度（`mLinearVelocity`）、法線（`mContactNormal`、キャラクターに向く）、表面の法線（`mSurfaceNormal`）、距離（`mDistance`、0 以下が実際の接触で正なら予測）、材質、ユーザー データ、相手の動きの種類などを持ちます。`mHadCollision` は実際に衝突したか `mWasDiscarded` は検証で捨てられたか（センサーも含む）、`mIsBackFacingContact` は裏側の接触かを表します。

## キャラクターどうしの衝突

`CharacterVirtual` は剛体を持たないのでそのままでは、ほかの `CharacterVirtual` と衝突しません。`CharacterVsCharacterCollision` を実装して `SetCharacterVsCharacterCollision` で渡します。標準の実装が `CharacterVsCharacterCollisionSimple` で登録した全員を総当たりで調べます（`Add`、`Remove`）。数が多いなら自分で階層構造を作ります。スレッドセーフではないので同時に衝突を調べる `CharacterVirtual` は 1 つにします。

## 形の切り替え（しゃがみ）

`CharacterVirtual::SetShape(形, 最大の貫入の深さ, フィルター..., アロケータ)` で立ち姿とかがみ姿を切り替えます。`FLT_MAX` 以外の深さを渡すと切り替えた先の形が、その深さを超えて世界と重なる場合は切り替えません。成功したら `true` を返します。内側の剛体があるならあとで `SetInnerBodyShape` を呼びます。

## デバッグ描画

`JPH_DEBUG_RENDERER` を有効にすると次の静的な変数で、内部の状態を描けます（[デバッグ描画](debug-renderer.md)）。

- `CharacterVirtual::sDrawConstraints`: 拘束の状態
- `CharacterVirtual::sDrawWalkStairs`: 階段を登る処理の状態
- `CharacterVirtual::sDrawStickToFloor`: 床への吸着の状態
- `CharacterVirtual::sDrawSupportingVolume`: 支えの平面

## 敵と NPC

敵の移動も `CharacterVirtual` で作れます。経路探索（ナビメッシュ）が決めた次の目標点から、移動の向きを決め同じ更新を使います。数百体の `CharacterVirtual` はやや重くなります。遠くの敵は物理なしの簡易な移動に切り替えます。単純な AI なら `Character`（剛体版）も安価な選択肢です（[ベイク](../../optimize/baking.md)）。

<!-- fig:character-slide:begin -->

<svg class="fig illust motion" data-fig="character-slide" viewBox="0 0 780 420" role="img"><rect x="0" y="0" width="780" height="420" rx="14" fill="#ffffff"/>
<defs><marker id="arr-character-slide" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="20" y="28" text-anchor="start" style="font-size:17px;font-weight:700;fill:#1f2937">壁にぶつかったら、速度を壁に沿った成分だけにする(スライド)</text>
<rect x="440" y="90" width="22" height="230" fill="#94a3b8"/>
<text x="451" y="80" text-anchor="middle" style="font-size:13px;font-weight:700;fill:#64748b">壁</text>
<circle cx="240.0" cy="240.0" r="11" fill="#1f2937"/>
<line x1="240.0" y1="240.0" x2="390.0" y2="165.0" stroke="#e5484d" stroke-width="4" marker-end="url(#arr-character-slide)" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;1.0000" values="0;0;1;1"/></line>
<text x="295.0" y="184.5" text-anchor="middle" style="font-size:13px;font-weight:700;fill:#e5484d" opacity="0">速度 v<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;1.0000" values="0;0;1;1"/></text>
<line x1="240.0" y1="246.0" x2="390.0" y2="246.0" stroke="#64748b" stroke-width="3" marker-end="url(#arr-character-slide)" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.2756;0.2759;1.0000" values="0;0;1;1"/></line>
<text x="310.0" y="274.0" text-anchor="middle" style="font-size:12px;font-weight:700;fill:#64748b" opacity="0">壁に向かう成分(捨てる)<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.2756;0.2759;1.0000" values="0;0;1;1"/></text>
<line x1="234.0" y1="240.0" x2="234.0" y2="165.0" stroke="#2ea043" stroke-width="4" marker-end="url(#arr-character-slide)" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4825;0.4828;1.0000" values="0;0;1;1"/></line>
<text x="220.0" y="200.0" text-anchor="end" style="font-size:12px;font-weight:700;fill:#2ea043" opacity="0">壁に沿う成分(残す)<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4825;0.4828;1.0000" values="0;0;1;1"/></text>
<text x="390" y="380" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">法線 n = (−1, 0) の壁に v = (3, −1.5) で突っ込む<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;1.0000" values="1;1;0;0"/></text>
<text x="390" y="380" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">そのまま進むと、壁にめり込む<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;0.2756;0.2759;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="380" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">壁に向かう成分 (v·n)n を取り除く<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.2756;0.2759;0.4825;0.4828;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="380" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">v − (v·n)n = (0, −1.5)。壁に沿って、滑るように動く<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4825;0.4828;1.0000;1.0000" values="0;0;1;1;0"/></text>
</svg>

<!-- fig:character-slide:end -->

## よくあるミス

??? failure "キャラクターを `Dynamic` な剛体にして、操作感が悪い"
    `CharacterVirtual`（または `Character`）を使います。

??? failure "足が地面にめり込む"
    `mShape` の原点がカプセルの中心になっています。底が原点に来るよう `RotatedTranslatedShape` で持ち上げます。

??? failure "階段を登れない"
    `mWalkStairsStepUp` を段差の高さより大きくします。`Update` でなく `ExtendedUpdate` を使っているかも確かめます。

??? failure "下り坂で浮いて落ちる"
    `mStickToFloorStepDown` を設定します。

??? failure "重力が掛からない"
    `Update` は重力を速度に足しません。`SetLinearVelocity` の前に自分で足します。

??? failure "動く床に置いていかれる"
    `GetGroundVelocity()` を速度に足します。

??? failure "空中で何度もジャンプできる"
    `GetGroundState() == OnGround` のときだけ許します。

??? failure "ロールバックで、キャラクターの位置が戻らない"
    `CharacterVirtual` は `PhysicsSystem::SaveState` に含まれません。`CharacterVirtual::SaveState` と `RestoreState` を自分で呼びます。

??? failure "レイキャストが、キャラクターに当たらない"
    `CharacterVirtual` は世界の物体ではありません。`mInnerBodyShape` を設定するか `GetTransformedShape()` に別に `CastRay` します。

??? failure "可変の `dt` で、ジャンプの高さが変わる"
    固定ステップで更新します（[世界の初期化と更新](system.md)）。

## これだけ覚える

!!! abstract "まとめ"
    - [x] プレイヤーには `CharacterVirtual`。ゲーム側が速度を決め Jolt が衝突・坂・階段を処理する
    - [x] 形は底が原点のカプセル。`mMaxSlopeAngle`（坂）、`mWalkStairsStepUp`（階段）、`mStickToFloorStepDown`（吸着）
    - [x] 毎フレーム「速度を設定 → `ExtendedUpdate`」。重力は自分で足す
    - [x] 接地は `GetGroundState()`。ジャンプは `OnGround` のときだけ。床の速度は足す
    - [x] 接触は `CharacterContactListener`。キャラクターどうしは `CharacterVsCharacterCollision`
    - [x] `CharacterVirtual` は世界の外にいる。保存もレイキャストの対象も自分で面倒を見る

## 参考資料

このページは公式ドキュメント「Architecture of Jolt Physics」の Character Controllers の節と、ヘッダー（`CharacterBase.h`、`Character.h`、`CharacterVirtual.h`）の宣言とそこに書かれたコメントを元にしています。`.cpp` の実装、公式サンプル（`CharacterTest.cpp`、`CharacterVirtualTest.cpp`）は読んでいません。コードはコンパイルしていません。

- Jorrit Rouwé. *Architecture of Jolt Physics*. <https://jrouwe.github.io/JoltPhysics/>
- Jorrit Rouwé. JoltPhysics, `Jolt/Physics/Character/`（MIT ライセンス）. <https://github.com/jrouwe/JoltPhysics>

## 関連ページ

- [Jolt Physics](index.md)
- [世界の初期化と更新](system.md)
- [物体（Body）](bodies.md)
- [クエリ（レイキャストなど）](queries.md)
- [決定性・ロールバック](determinism.md)
- [デバッグ描画](debug-renderer.md)
- [カメラ](../../3d/camera.md)
