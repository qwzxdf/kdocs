---
title: クエリ（レイキャストなど）
tags:
  - 外部ライブラリ
  - 物理演算
---

# クエリ（レイキャストなど）

銃を撃ったとき弾はどこに当たったのか。敵はプレイヤーを見えているのか。キャラクターの足元に地面はあるのか。爆発の範囲に何がいるのか。こうした問いは物体を動かさずに世界へ「問い合わせる」だけで答えが出ます。これが<strong>クエリ</strong>です。射撃のヒットスキャン、視線の遮蔽判定、接地、範囲攻撃、マウスのピッキング、カメラの壁抜け防止などゲームのいたるところで使います（[ピッキングとレイキャスト](../../3d/picking-raycast.md)）。

このページはクエリの 4 つの入口、レイキャストの 2 つの書き方、結果を集めるコレクター、形状キャストと重なり判定、フィルターの種類、`TransformedShape` と精度の扱い性能を解説します。

!!! tip "ポイント"
    正確な判定は `GetNarrowPhaseQuery()`、AABB だけの大まかな判定は `GetBroadPhaseQuery()` から呼びます。`CastRay` には最も近い 1 つだけを返す軽い版とコレクターで複数を集める柔軟な版があり、後退面の扱いが違います。結果の `mFraction` は 0〜1 の割合で、距離ではありません。`CollideShape` と `CastShape` には基準のオフセット（`inBaseOffset`）を渡し、結果はそこからの相対で返ります。フィルターは早い段階のものほど安く効きます。

## クエリの入口

問い合わせの入口は対象の大きさ別に 4 つあります。

- `BroadPhaseQuery`（`physics_system.GetBroadPhaseQuery()`）は物体の AABB だけを調べます。形は見ません。速い代わりに「重なっているかもしれない」物体の候補を返すだけです
- `NarrowPhaseQuery`（`GetNarrowPhaseQuery()`）はブロードフェーズで絞ってから、物体の形（三角形、球など）まで調べて衝突の詳細を返します
- `TransformedShape`（`Body::GetTransformedShape()`）は 1 つの物体だけを対象にします
- `Shape` のメソッド（`Shape::CastRay` など）と `CollisionDispatch` は、1 つの形だけを対象にします

調べる内容は 4 種類です。

- `CastRay`: 線（レイ）の上に何があるか
- `CastShape`: 形を直線に沿って動かしたら、最初に何に当たるか（太さのあるレイ）
- `CollideShape`: 形は今、何と重なっているか
- `CollidePoint`: 点はどの物体の中にあるか

```cpp
const NarrowPhaseQuery& query = physics_system.GetNarrowPhaseQuery();
const BroadPhaseQuery& broad_query = physics_system.GetBroadPhaseQuery();
```

## レイキャスト（CastRay）

### 最も近い 1 つだけ

```cpp
RRayCast ray(origin, direction * max_distance);   // 方向は、長さ（届く距離）つきのベクトル

RayCastResult hit;                                // mFraction の初期値は 1 + FLT_EPSILON
bool did_hit = query.CastRay(ray, hit,
                             SpecifiedBroadPhaseLayerFilter(BroadPhaseLayers::MOVING),
                             SpecifiedObjectLayerFilter(Layers::ENEMY),
                             IgnoreSingleBodyFilter(shooter_id));

if (did_hit) {
  RVec3 hit_point = ray.GetPointOnRay(hit.mFraction);
  BodyID hit_body = hit.mBodyID;
}
```

`RRayCast` の第 2 引数は単位ベクトルではなく、「向きと長さを持つベクトル」で、長さを超えた先は当たりとして報告されません。終点は `origin + direction * max_distance` です。

`RayCastResult` の `mFraction` はレイの何割の位置で当たったかです（0 が始点、1 が終点）。距離が欲しいときは、次の式です。

$$
d = f \cdot L
$$

$d$ は始点から当たった点までの距離（m）、$f$ は `mFraction`（0〜1）、$L$ は `max_distance`（レイの長さ）です。当たった点そのものは $\mathbf{P} = \mathbf{O} + f \, \mathbf{D}$（$\mathbf{O}$ は始点、$\mathbf{D}$ は向きと長さを持つ第 2 引数）で、`GetPointOnRay` がこれを計算します。たとえば長さ 50 m のレイで `mFraction = 0.3` なら、$d = 0.3 \times 50 = 15\ \mathrm{m}$ です。`mFraction` が 1 のときは終点ぴったり、0 のときは始点です。`mSubShapeID2` は複合形状やメッシュのどの部分に当たったかを表します。`RayCastResult` は前の結果より遠い当たりを無視するので、`mFraction` の初期値を持つ新しい `RayCastResult` で呼びます。当たらなければ `false` が返り `hit` は変更されません。

この軽い版には次の性質があります。凸な形は<strong>中身の詰まったもの</strong>として扱われレイが凸な物体の内側から始まると、`mFraction` が 0 の当たりになります。三角形の裏側から当たる後退面の当たりも返ります。

### 複数の当たりを集める

貫通する弾のようにレイ上の複数の当たりが欲しいときは、コレクター版を使います。軽い版より柔軟ですが少し遅くなります。

```cpp
AllHitCollisionCollector<CastRayCollector> collector;
RayCastSettings settings;                         // 既定の設定は、下で説明する
query.CastRay(ray, settings, collector, bp_filter, obj_filter, body_filter, shape_filter);

collector.Sort();                                 // 近い順に並べる
for (const RayCastResult& r : collector.mHits) {
  // r.mBodyID, r.mFraction, r.mSubShapeID2
}
```

`RayCastSettings` は 3 つの項目を持ちます。

`mBackFaceModeTriangles` は三角形ベースの形（`MeshShape`、`HeightFieldShape`）の裏側から当たったときの扱いです。既定は `EBackFaceMode::IgnoreBackFaces` で裏側の当たりを無視します。`CollideWithBackFaces` にすると報告されます。`mBackFaceModeConvex` は凸な形の裏側（形の内側から外へ出るときの当たり）の扱いで、既定は `IgnoreBackFaces` です。両方をまとめて設定するのが `SetBackFaceMode` です。

`mTreatConvexAsSolid`（既定 `true`）は凸な形を中身の詰まったものとして扱うかどうかです。`true` なら凸な形の内側から始まったレイは、`mFraction` 0 の当たりになります。`false` なら中から外へ出る面で当たります。

軽い版は三角形の裏面の当たりも返しますが、コレクター版の既定は無視します。同じレイでも版によって結果が違うことがあるので、気をつけます。

### 当たった面の法線

法線が欲しいときは物体をロックして形に問い合わせます。

```cpp
BodyLockRead lock(physics_system.GetBodyLockInterface(), hit.mBodyID);
if (lock.Succeeded()) {
  const Body& body = lock.GetBody();
  Vec3 normal = body.GetWorldSpaceSurfaceNormal(hit.mSubShapeID2, hit_point);
}
```

弾痕の向きや反射に使います。この関数は面の法線だけを返し、頂点や辺の法線は返しません。`CollideShape` や `CastShape` の結果には後で説明するとおり別の求め方があります。

## コレクター

結果をどう溜めるかを決めるのが<strong>コレクター</strong>（`CollisionCollector`）です。`AddHit` が見つかった当たりごとに呼ばれるのでそこで溜める捨てる探索を打ち切る、を決めます。

標準の実装が 4 つあります。

- `ClosestHitCollisionCollector`: 最も近い（または最も深く入り込んだ）当たり 1 つだけを持ちます。`HadHit()` と `mHit` で読みます
- `AllHitCollisionCollector`: すべての当たりを `mHits` に溜めます。`Sort()` で近い順に並べられます
- `ClosestHitPerBodyCollisionCollector`: 物体ごとに最も近い当たりを 1 つずつ持ちます。1 つの物体が複数の三角形で何度も当たるメッシュに向きます
- `AnyHitCollisionCollector`: 最初の 1 つで探索を終えます。「当たるかどうか」だけを知りたいとき最も速くなります

テンプレートの引数には `CastRayCollector`、`CastShapeCollector`、`CollideShapeCollector`、`CollidePointCollector` のどれかを渡します。結果の型がクエリごとに違うためです。

### 早期終了の仕組み

コレクターは「これ以上の当たりは受け付けない」という基準を持っています。これが<strong>早期終了の分数</strong>（early out fraction）です。レイとシェイプ キャストでは当たりの `mFraction` を基準にして、これより遠い当たりは探索が打ち切られます。`ClosestHit` は当たりが見つかるたびに基準を更新するので、探索が進むほど調べる範囲が狭まります。`CollideShape` では貫入の深さ（の負の値）が基準です。

`ForceEarlyOut()` を呼ぶと探索がただちに終わります。`AnyHit` はこれを使っています。`ShouldEarlyOut()` で終了状態かが分かります。

### 自分でコレクターを作る

`AddHit` を実装するだけです。たとえば、レイの当たりのうち特定の条件を満たすものだけを集めます。

```cpp
class EnemyOnlyCollector : public CastRayCollector {
 public:
  void AddHit(const ResultType& result) override {
    if (!IsEnemy(result.mBodyID)) {
      return;                        // 敵でなければ無視して、探索を続ける
    }
    if (result.mFraction < best_fraction_) {
      best_fraction_ = result.mFraction;
      best_ = result;
      UpdateEarlyOutFraction(result.mFraction);   // これより遠い当たりは、調べなくてよい
    }
  }

  float best_fraction_ = 2.0f;
  RayCastResult best_;
};
```

`OnBody(const Body&)` を上書きすると物体をロックしている間に物体の情報（ユーザー データや速度）を取り出せます。`AddHit` の時点ではロックが解かれているので、物体に触れません。`OnBodyEnd` は 1 つの物体の `AddHit` がすべて終わったあとに呼ばれます。`GetContext()` で今の `TransformedShape` が分かりますが、`AddHit` の中だけで有効です。

## 形状キャスト（CastShape）

形を直線に沿って動かしてみて、最初に何に当たるかを調べます。太さのあるレイです。

```cpp
ShapeRefC sphere = new SphereShape(0.3f);
RShapeCast shape_cast = RShapeCast::sFromWorldTransform(
    sphere, Vec3::sReplicate(1.0f), RMat44::sTranslation(start), end - start);

ShapeCastSettings settings;
ClosestHitCollisionCollector<CastShapeCollector> collector;
query.CastShape(shape_cast, settings, start, collector, bp_filter, obj_filter, body_filter, shape_filter);

if (collector.HadHit()) {
  float fraction = collector.mHit.mFraction;     // 重心が、どこまで進めたか
}
```

`RShapeCast` は形とその倍率、開始時の重心の変換、方向と長さを持ちます。`sFromWorldTransform` は重心ではなく形を作った空間のワールド変換から作れます。キャストする形にメッシュは使えません。方向の長さを超えた先は当たりとして報告されません。形は回転せず並進だけします。

第 3 引数の `inBaseOffset` は結果を返すときの基準位置です。ワールド座標で返ってほしければ 0 でも構いませんが、原点から遠い場所で調べるときは `shape_cast` の開始位置のように結果の近くの位置を渡すほうが精度が良くなります。浮動小数点は原点の近くで最も正確だからです。

`ShapeCastSettings` の項目です。

- `mExtraConvexRadius`（既定 0、単位は m）: 0 より大きいと形が全方向にこの分だけ膨らみます
- `mBackFaceModeTriangles` と `mBackFaceModeConvex`（既定は両方 `IgnoreBackFaces`）: 三角形の裏側、凸な形の内側から外へ出る動きを当たりとして報告するか
- `mUseShrunkenShapeAndConvexRadius`（既定 `false`）: 形を凸半径だけ縮めて、また膨らませる。速くなり法線が正確になる代わりに形が少し丸くなります
- `mReturnDeepestPoint`（既定 `false`）: 始めから重なっている（`mFraction` が 0）とき最も深い貫入点を計算します。そのぶん時間がかかります

`ShapeCastSettings` と `CollideShapeSettings` の共通の項目（`CollideSettingsBase`）として、`mActiveEdgeMode`（既定 `CollideOnlyWithActive`）、`mCollectFacesMode`（既定 `NoFaces`）、`mCollisionTolerance`、`mPenetrationTolerance`、`mActiveEdgeMovementDirection` があります。`mActiveEdgeMode` はメッシュの内部の辺（ゴースト衝突の原因）をどう扱うかを決めます（[衝突検出の詳細](collision.md)）。

結果の `ShapeCastResult` は `mFraction`（当たった位置の割合）、`mIsBackFaceHit`（裏側から当たったか）に加えて、`CollideShapeResult` の項目も持ちます。

用途は次のとおりです。

- キャラクターが前に進めるか: カプセルを進行方向にキャストします
- カメラの壁抜けの防止: 球を注視点からカメラへキャストします（[カメラ](../../3d/camera.md)）
- 太い弾やビーム: 球やカプセルを飛ばします
- 段差の検出: 足元へ向けてキャストします

細いレイではすり抜ける隙間や段差でも形状キャストは、形の大きさのぶん正しく反応します。

## 重なり判定（CollideShape・CollidePoint）

### CollideShape

動かさずに今の位置で何と重なっているかを調べます。

```cpp
ShapeRefC sphere = new SphereShape(radius);
AllHitCollisionCollector<CollideShapeCollector> collector;
CollideShapeSettings settings;

query.CollideShape(sphere, Vec3::sReplicate(1.0f), RMat44::sTranslation(center), settings,
                   center, collector, bp_filter, obj_filter, body_filter, shape_filter);

for (const CollideShapeResult& r : collector.mHits) {
  BodyID id = r.mBodyID2;                         // 重なっている相手の物体
}
```

引数は形、倍率、重心の変換、設定、基準のオフセット、コレクターの順です。結果の座標は `inBaseOffset` からの相対（またはワールド座標）で返ります。

`CollideShapeSettings` は `CollideSettingsBase` の項目に加えて次の項目を持ちます。

- `mMaxSeparationDistance`（既定 0、単位は m）: 0 より大きいと形の近くにある（まだ重なっていない）接触も見つかります。この場合、貫入の深さが負になり離れている距離を表します
- `mBackFaceMode`（既定 `IgnoreBackFaces`）: 三角形の裏側の扱い
- `mInternalEdgeRemovalVertexToleranceSq`: 内部の辺を取り除くときに同じ頂点とみなす距離の 2 乗

結果の `CollideShapeResult` の項目です。

- `mContactPointOn1` と `mContactPointOn2`: 2 つの形の表面の接触点です
- `mPenetrationAxis`: 形 2 を衝突から出す最短の向きです。長さに意味はありません。接触の法線が欲しいときは `-mPenetrationAxis.Normalized()` を使います
- `mPenetrationDepth`: 形 2 をこの距離だけ動かせば、衝突が解消します
- `mSubShapeID1` と `mSubShapeID2`: 各形のどの面かを表します
- `mBodyID2`: 形 2 が属する物体です
- `mShape1Face` と `mShape2Face`: `mCollectFacesMode` で頼んだときだけ入る衝突した面の頂点です

内部の辺（ゴースト衝突）を取り除いた結果が欲しいときは、`CollideShapeWithInternalEdgeRemoval` を使います。メッシュの上を動くキャラクターの判定に向きます。

用途は次のとおりです。

- 近接攻撃: 剣の振りの範囲と重なっている敵を探します
- 爆発の範囲ダメージ: 球と重なっている物体を取ります
- スポーン位置の確認: その位置が、何かと重なっていないかを調べます

### CollidePoint

点がどの物体の中にあるかを調べます。すべての形を中身が詰まったものとして扱います。メッシュは閉じた多様体（穴がなく、内外がはっきりした形）のときだけ意味のある結果を返します。

```cpp
AllHitCollisionCollector<CollidePointCollector> collector;
query.CollidePoint(point, collector, bp_filter, obj_filter, body_filter, shape_filter);
// collector.mHits の各要素は mBodyID と mSubShapeID2 を持つ
```

## ブロードフェーズのクエリ

形が不要で範囲だけで十分なら `BroadPhaseQuery` のほうが速くなります。

- `CastRay`: レイと AABB の交差です
- `CollideAABox`、`CollideSphere`、`CollidePoint`、`CollideOrientedBox`: 範囲と AABB の交差です
- `CastAABox`: 箱を動かして AABB に当たるかを調べます
- `GetBounds`: ブロードフェーズの全体の境界です

```cpp
AllHitCollisionCollector<CollideShapeBodyCollector> collector;
broad_query.CollideSphere(center, radius, collector, bp_filter, obj_filter);
// collector.mHits は BodyID の配列
```

結果は `BodyID` の一覧です。形を調べないので実際に重なっていない物体が混ざります。周囲の物体の列挙や粗い絞り込みに使います。ブロードフェーズのクエリの結果は決定的ではありません（[決定性](determinism.md)）。

## フィルター

クエリの対象を絞るフィルターは 4 種類あります。多くのクエリの引数にこの順で並んでいます。

### BroadPhaseLayerFilter と ObjectLayerFilter

`BroadPhaseLayerFilter` はどのブロードフェーズ レイヤー（木）を調べるかを決めます。木ごとスキップできるので最も安いフィルターです。

`ObjectLayerFilter` はどのオブジェクト レイヤーの物体を調べるかを決めます。`ShouldCollide(ObjectLayer)` が `true` を返したレイヤーだけが、対象です。標準の実装は 2 つあります。`DefaultObjectLayerFilter(pair_filter, layer)` は指定したレイヤーの物体が衝突する相手だけを対象にします（`ObjectLayerPairFilter` をそのまま使うので、クエリとシミュレーションの結果が合います）。`SpecifiedObjectLayerFilter(layer)` は指定した 1 つのレイヤーだけを対象にします。

```cpp
DefaultBroadPhaseLayerFilter bp_filter(object_vs_broadphase_filter, Layers::PLAYER_BULLET);
DefaultObjectLayerFilter obj_filter(object_pair_filter, Layers::PLAYER_BULLET);
```

### BodyFilter

`BodyFilter` は個々の物体を対象にするか決めます。`ShouldCollide(BodyID)` は物体をロックする前に呼ばれます。`ShouldCollideLocked(const Body&)` はロックしたあとに呼ばれるので、物体のメンバー（ユーザー データなど）で判断できます。標準の実装は `IgnoreSingleBodyFilter`（1 つを除外）、`IgnoreMultipleBodiesFilter`（複数を除外。`IgnoreBody` で足す）、`IgnoreSingleBodyFilterChained`（1 つを除外してほかのフィルターにつなぐ）です。

プレイヤーの位置からレイを飛ばすと自分自身にすぐ当たります。`IgnoreSingleBodyFilter` で自分を除外します。始点を体の外へ少しずらす方法もあります。

### ShapeFilter

`ShapeFilter` は複合形状の子など形の単位で絞ります。2 つの `ShouldCollide` があります。1 つはレイや点のように元になる形がないクエリ用で、相手の形とそのサブ形状 ID を受け取ります。もう 1 つは形と形のクエリ（`CollideShape`、`CastShape`）用で形の階層の各段階で呼ばれます。複合形状に箱が 1 つあれば、2 回呼ばれます。メッシュの三角形ごとには呼ばれません。三角形を除外したいときはコレクターの `AddHit` で、サブ形状 ID を見て捨てます。`mBodyID2` に今衝突している相手の物体 ID が入ります。

## TransformedShape とロックの外での処理

`NarrowPhaseQuery` は物体をロックして `TransformedShape`（位置・向き・参照カウントされた形・物体 ID のスナップショット）を作ります。このスナップショットは物体から切り離されているので、ロックを解いたあとでも安全に衝突のクエリを実行できます。

長い処理（ナビゲーション メッシュの生成など）では `NarrowPhaseQuery::CollectTransformedShapes(box, collector, ...)` で、範囲内の形をまとめて取り出します。取り出した `TransformedShape` からは `GetTrianglesStart` と `GetTrianglesNext` で、範囲内の三角形を取れます。`GetTrianglesNext` は要求した数より少なく返しても、まだ続きがあることがあり 0 が返ってきたときに終わりです。範囲の外の三角形も含まれることがあります。

`TransformedShape` には `CastRay`、`CollidePoint`、`CollideShape`、`CastShape`、`GetWorldSpaceSurfaceNormal`、`GetMaterial`、`GetSubShapeUserData` などがあり 1 つの物体だけを対象にしたクエリに使えます。

## 結果の使い方と性能

`mBodyID` から `BodyInterface::GetUserData(id)` でゲームのエンティティを取り出します（[ECS・ゲームとの連携](integration.md)）。当たった点は `ray.GetPointOnRay(fraction)`、距離は `fraction × レイの長さ` です。距離によるダメージの減衰に使えます。

性能の指針です。

- `AnyHit` は最速です。見つかればすぐ探索が終わります
- 範囲とレイヤーを絞るほど速くなります。フィルターは早い段階（ブロードフェーズ、オブジェクト レイヤー）のものほど安く済みます
- 毎フレームの大量のクエリは数百本までなら軽く、数千本を超えるなら頻度を下げるかまとめます（[フレーム時間の設計](../../optimize/frame-budget.md)）
- コレクターの配列を使い回すと確保を減らせます（[毎フレームのヒープ確保を避ける](../../optimize/frame-allocation.md)）

クエリは `PhysicsSystem::Update` の最中には物体が変更されるので、呼びません。

<!-- fig:raycast-hit:begin -->

<svg class="fig illust motion" data-fig="raycast-hit" viewBox="0 0 780 400" role="img"><rect x="0" y="0" width="780" height="400" rx="14" fill="#ffffff"/>
<defs><marker id="arr-raycast-hit" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="20" y="28" text-anchor="start" style="font-size:17px;font-weight:700;fill:#1f2937">レイキャスト: 線を伸ばし、最初に当たった物を返す</text>
<rect x="250" y="200" width="80" height="80" fill="#2563eb" opacity="0.85"/>
<text x="290.0" y="245.0" text-anchor="middle" style="font-size:16px;font-weight:700;fill:#ffffff">B1</text>
<rect x="430" y="150" width="90" height="80" fill="#2ea043" opacity="0.85"/>
<text x="475.0" y="195.0" text-anchor="middle" style="font-size:16px;font-weight:700;fill:#ffffff">B2</text>
<circle cx="90.0" cy="300.0" r="8" fill="#1f2937"/>
<text x="90.0" y="326.0" text-anchor="middle" style="font-size:12px;font-weight:700;fill:#1f2937">レイの始点</text>
<line x1="90.0" y1="300.0" x2="90.0" y2="300.0" stroke="#e5484d" stroke-width="3.5"><animate attributeName="x2" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.0741;0.3704;1.0000" values="90;90;250;250"/><animate attributeName="y2" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.0741;0.3704;1.0000" values="300;300;260;260"/></line>
<line x1="250.0" y1="260.0" x2="633.2798000813858" y2="164.18004997965355" stroke="#e5484d" stroke-width="2" stroke-dasharray="5 5" opacity="0"><animate attributeName="opacity" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.4812;0.4815;1.0000" values="0;0;1;1"/></line>
<circle cx="250.0" cy="260.0" r="9" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.3701;0.3704;1.0000" values="0;0;1;1"/></circle>
<text x="390" y="360" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">始点と向きから、直線を伸ばす<animate attributeName="opacity" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.0738;0.0741;1.0000" values="1;1;0;0"/></text>
<text x="390" y="360" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">線を伸ばしていく<animate attributeName="opacity" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.0738;0.0741;0.3701;0.3704;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="360" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">最初に B1 に当たった。距離 165<animate attributeName="opacity" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.3701;0.3704;0.4812;0.4815;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="360" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">B2 も線の先にあるが、手前の B1 に遮られる。通常は、最初の 1 つだけ返す<animate attributeName="opacity" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.4812;0.4815;1.0000;1.0000" values="0;0;1;1;0"/></text>
</svg>

<!-- fig:raycast-hit:end -->

## よくあるミス

??? failure "`RRayCast` の第 2 引数に正規化した方向をそのまま渡して、短すぎる"
    第 2 引数は長さを持つ方向ベクトルです。`direction * max_distance` にします。

??? failure "自分自身にレイが当たる"
    `IgnoreSingleBodyFilter` で除外します。

??? failure "レイキャストが何にも当たらない"
    レイヤーのフィルターが、対象を除外していないか物体が追加されて、`OptimizeBroadPhase` が済んでいるかを確認します。

??? failure "メッシュの裏側にレイが当たったり当たらなかったりする"
    軽い `CastRay` は裏側の当たりも返しますが、コレクター版の既定は無視します。`RayCastSettings::SetBackFaceMode` でそろえます。

??? failure "`mFraction` をそのまま距離として使う"
    0〜1 の割合です。距離は `mFraction × レイの長さ` です。

??? failure "`CollideShape` の結果の座標が、ずれている"
    結果は `inBaseOffset` からの相対です。ワールド座標にするには基準のオフセットを足します。

??? failure "メッシュの辺に沿ったレイが外れる"
    共有の辺では丸め誤差で、どちらの三角形にも当たらないことがあります。小さな球の `CastShape` に置き換えます（[衝突検出の詳細](collision.md)）。

??? failure "細い隙間を `CastRay` で判定して、すり抜ける"
    `CastShape`（太さのある形）を使います。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 入口は `NarrowPhaseQuery`（形まで）と `BroadPhaseQuery`（AABB だけ）。`CastRay`・`CastShape`・`CollideShape`・`CollidePoint`
    - [x] `RRayCast(始点, 方向 × 距離)`。`mFraction` は 0〜1 の割合
    - [x] 軽い `CastRay` とコレクター版では、後退面の既定が違う
    - [x] コレクターは `Closest`・`All`・`ClosestPerBody`・`Any`。`AddHit` を実装して自作もできる
    - [x] フィルターはブロードフェーズ → オブジェクト レイヤー → 物体 → 形の順。自分自身を除外する
    - [x] `CollideShape` の法線は `-mPenetrationAxis.Normalized()`。基準のオフセットを使う

## 参考資料

このページは Jolt のヘッダー（`NarrowPhaseQuery.h`、`BroadPhaseQuery.h`、`RayCast.h`、`CastResult.h`、`CollideShape.h`、`ShapeCast.h`、`CollisionCollector.h`、`CollisionCollectorImpl.h`、`CollidePointResult.h`、`BackFaceMode.h`、`ObjectLayer.h`、`BodyFilter.h`、`ShapeFilter.h`、`TransformedShape.h`）の宣言とそこに書かれたコメントを元にしています。`.cpp` の実装は読んでいません。コードはコンパイルしていません。`EActiveEdgeMode` と `ECollectFacesMode` の値、`CollisionCollector` の標準の定数（`cDefaultCollisionTolerance` など）の具体的な値は読んでいません。

- Jorrit Rouwé. JoltPhysics, `Jolt/Physics/Collision/`, `Jolt/Physics/Body/BodyFilter.h`（MIT ライセンス）. <https://github.com/jrouwe/JoltPhysics>

## 関連ページ

- [Jolt Physics](index.md)
- [衝突検出の詳細](collision.md)
- [レイヤー](layers.md)
- [形（Shape）](shapes.md)
- [ECS・ゲームとの連携](integration.md)
- [ピッキングとレイキャスト](../../3d/picking-raycast.md)
- [3D の衝突判定](../../3d/collision-3d.md)
