---
title: 形（Shape）
tags:
  - 外部ライブラリ
  - 物理演算
---

# 形（Shape）

<strong>形（Shape）</strong>は物体の「衝突判定に使う形」です。見た目のモデル（数万ポリゴン）とは別に単純な形（箱・球・カプセル）や凸包・メッシュを物理用に用意します（[3D の衝突判定](../../3d/collision-3d.md)）。形によって速さ・正確さ・使える物体の種類が変わります。このページは形の種類、作り方、複合形状、スケール・重心のずれ選び方をまとめます。

!!! tip "ポイント"
    - 形は<strong>`XxxShapeSettings` で設定して、`Create()` で作る</strong>。<strong>結果は `ShapeRefC`（参照カウント付き）</strong>。エラーを確認する。
    - 基本の形：箱・球・カプセル・円柱。最も速く安定。まずこれ。
    - 凸包（`ConvexHull`）は凸の形。動く物体に使える。三角形メッシュは静的な物体だけ。
    - 複合形状（Compound）で、複数の形を 1 つの物体にまとめる（凹んだ形を凸の集まりで近似）。
    - 形は共有できる（同じ形を多数の物体で使い回し）。1 回だけ作る。
    - 見た目と物理の形は別。物理はできるだけ単純に。

!!! info "このページを読む前に"
    - [Jolt Physics](index.md)（このセクション全体の地図と読む順番）
    - [物理演算の全体像](overview.md)（Jolt の全体像）

## 形の作り方

```cpp
BoxShapeSettings box_settings(Vec3(0.5f, 0.5f, 0.5f));
ShapeSettings::ShapeResult result = box_settings.Create();

if (result.HasError()) {
  Log::Error("形の作成に失敗: {}", result.GetError().c_str());
  return;
}

ShapeRefC box_shape = result.Get();
```

- **`XxxShapeSettings`**: 形の設定（大きさなど）
- `Create()`: 形を作る。`ShapeResult` を返す（エラーが含まれうる）
- `HasError()` / `GetError()`: 失敗の確認と理由
- `ShapeRefC`: 形への参照（参照カウント）。コピーすると共有される。最後の参照が消えると解放

単純な形（`BoxShape`・`SphereShape`）は直接 `new` で作ることもできます（エラーが起きにくいため）。

```cpp
new SphereShape(0.5f)
new BoxShape(Vec3(1, 0.5f, 2))
```

### 形を共有する

同じ形の物体が多数（弾・木・箱）あるなら形を 1 回だけ作って、使い回します。

```cpp
ShapeRefC bullet_shape = new SphereShape(0.1f);

for (...) {
  BodyCreationSettings s(bullet_shape, pos, Quat::sIdentity(), EMotionType::Dynamic, Layers::PLAYER_BULLET);
  bodies.CreateAndAddBody(s, EActivation::Activate);
}
```

参照カウントで管理されるので、形を物体が持っている間は解放されません。メモリの節約になります。

## 基本の形

| 形 | 作り方 | 特徴 | 用途 |
| --- | --- | --- | --- |
| **箱**（`BoxShape`） | `BoxShape(Vec3 half_extent, float convex_radius = 0.05f)` | 直方体。半分の大きさで指定 | 壁・箱・建物 |
| 球（`SphereShape`） | `SphereShape(float radius)` | 最も速く、安定 | ボール・弾・簡易な敵 |
| カプセル（`CapsuleShape`） | `CapsuleShape(float half_height, float radius)` | 円柱の両端に半球。転がりやすく段差に強い | 人型のキャラクター |
| 円柱（`CylinderShape`） | `CylinderShape(float half_height, float radius)` | 円柱 | 樽・柱・車輪 |
| テーパー カプセル | `TaperedCapsuleShape` | 両端の半径が違う | 手足 |

### 半分の大きさ（half extent）

箱の大きさは「半分」で指定します（中心から面までの距離）。幅 2m・高さ 1m・奥行き 4m の箱なら `Vec3(1.0f, 0.5f, 2.0f)` です（[3D の衝突判定](../../3d/collision-3d.md)の `BoundingBox` と同じ）。

### 凸半径（convex radius）

箱などの角はわずかに丸められます（凸半径、既定 0.05）。衝突判定の安定性と速さのためです。小さな物体（大きさが凸半径より小さい）は、凸半径を小さくします。

```cpp
BoxShape(Vec3(0.05f, 0.05f, 0.05f), 0.01f)
```

### 向き（円柱・カプセルの軸）

カプセルや円柱は Y 軸方向に伸びます（立っている形）。横向きにしたければ回転した物体にするか `RotatedTranslatedShape` で包みます。

## 凸包（ConvexHull）

**頂点の集まり（点群）の外側を包む凸の形**です。

```cpp
Array<Vec3> points = {Vec3(-1, 0, -1), Vec3(1, 0, -1), Vec3(0, 0, 1), Vec3(0, 2, 0)};
ConvexHullShapeSettings hull_settings(points);
ShapeRefC hull = hull_settings.Create().Get();
```

- 凸（へこみがない）: どの 2 点を結んでも形の内側に収まる
- 動く物体に使える: 三角形メッシュと違い `Dynamic` の物体でも OK
- 点の数: 数十〜百個程度に抑える（増えると重い）
- 見た目のメッシュから作る: 頂点を渡す（簡略化した点群で）

凹んだ形（ドーナツ・椅子）は 1 つの凸包では表せません。複数の凸包に分割して複合形状にします。

## 三角形メッシュ（MeshShape）

**三角形のメッシュそのもの**を衝突の形にします。正確ですが制限があります。

```cpp
TriangleList triangles;
triangles.push_back(Triangle(Float3(0, 0, 0), Float3(10, 0, 0), Float3(0, 0, 10)));

MeshShapeSettings mesh_settings(triangles);
ShapeRefC mesh = mesh_settings.Create().Get();
```

- 静的な物体だけ（`Static`）: `Dynamic` の物体には、使えない（重い・不安定）
- 中が空洞: メッシュは表面だけ。内側に入った物体は外に出せないことがある
- 三角形が多い: メモリを使う。BVH（空間分割）が自動で作られる
- 用途: 地形・建物・洞窟の静的な背景

地形には `HeightFieldShape`（高さの配列）も使えます（メッシュより軽くて速い）。

## 複合形状（Compound）

**複数の形を 1 つの物体にまとめます**。位置と向きを形ごとに指定できます。

```cpp
StaticCompoundShapeSettings compound;
compound.AddShape(Vec3(0, 0, 0), Quat::sIdentity(), new BoxShape(Vec3(1, 0.1f, 1)));
compound.AddShape(Vec3(0, 0.5f, 0), Quat::sIdentity(), new BoxShape(Vec3(0.1f, 0.5f, 0.1f)));
ShapeRefC table = compound.Create().Get();
```

- `StaticCompoundShape`: 作った後、変更できない。速い（普通はこれ）
- `MutableCompoundShape`: 後から形の追加・削除・移動ができる。やや重い

用途：
- 凹んだ形を凸の組み合わせで近似（椅子・テーブル）
- キャラクターの部位ごとの判定（頭・胴・腕）
- 見た目が複雑な物体を少数の単純な形で近似

## 形をずらす・回す・拡大する

- **`RotatedTranslatedShape`**: 形を位置・向きをずらして包む（中心が物体の原点と違うとき）
- `ScaledShape`: 形を拡大・縮小して包む（同じ形を違う大きさで共有）
- `OffsetCenterOfMassShape`: 重心をずらす（傾きやすい・安定しやすいを調整）

```cpp
ShapeRefC lying_capsule = RotatedTranslatedShapeSettings(
    Vec3::sZero(), Quat::sRotation(Vec3::sAxisZ(), JPH_PI * 0.5f), new CapsuleShape(1.0f, 0.3f)).Create().Get();

ShapeRefC big_box = new ScaledShape(box_shape, Vec3(2, 1, 2));
```

!!! warning "非一様スケールには、制限がある"
    `ScaledShape` で軸ごとに違う倍率（非一様スケール）を使うと一部の形（球・カプセル）は、正しく扱えません。一様スケール（全軸同じ）が安全です。

## 重心と慣性

<strong>物体の「重心」</strong>は形の体積の中心で自動計算されます。

- 重心と物体の原点が違う: `GetCenterOfMassPosition` と `GetPosition` で、位置が違う
- 重心をずらしたい: `OffsetCenterOfMassShape`
- 慣性（回しやすさ）: 形と質量から、自動計算。手動で変えることもできる

細長い形を立てると倒れやすい（重心が高い）。重心を少し下げると安定します。

## 形の選び方

| 物体 | 形 | 理由 |
| --- | --- | --- |
| **ボール・弾** | 球 | 最速・安定 |
| 人型のキャラクター | カプセル | 段差・坂に強い |
| 箱・壁・建物 | 箱 | 単純で速い |
| 樽・柱 | 円柱 | |
| 岩・石（動く） | 凸包 | 動かせて、形が自由 |
| 椅子・テーブル（動く） | 複合形状（箱の組み合わせ） | 凹みがある |
| 地形（動かない） | `HeightFieldShape`、`MeshShape` | 静的な背景 |
| 建物・洞窟（動かない） | `MeshShape` | 凹凸が複雑 |

物理の形はできるだけ単純にします（頂点数・三角形数が少ないほど速い）。見た目のモデルと完全に同じ形にする必要は、ありません。

!!! note "ベイク（事前計算）"
    凸包の計算・メッシュの BVH の構築は、重い処理です。ステージのロード時に毎回やらずビルド時に物理用データとして焼いておく（クッキング）と、ロードが速くなります（[ベイク](../../optimize/baking.md)）。Jolt は `Shape::SaveBinaryState` / `RestoreFromBinaryState` で形のバイナリ保存ができます。

## 形の情報を調べる

| 関数 | 内容 |
| --- | --- |
| `GetLocalBounds()` | **ローカル空間の境界ボックス** |
| `GetWorldSpaceBounds(transform, scale)` | ワールド空間の境界ボックス |
| `GetVolume()` | 体積 |
| `GetMassProperties()` | 質量・慣性（密度から） |
| `GetSubType()` | 形の種類（`EShapeSubType::Box` など） |

## 形の種類と、選ぶときの注意（公式の資料から）

公式の資料は、形を計算コストの小さい順に並べています。球 `SphereShape`、箱 `BoxShape`、カプセル `CapsuleShape`、先細りのカプセル `TaperedCapsuleShape`、円柱 `CylinderShape`、先細りの円柱 `TaperedCylinderShape`、凸包 `ConvexHullShape`、三角形 `TriangleShape`、平面 `PlaneShape`、複合形状（`StaticCompoundShape` と `MutableCompoundShape`）、メッシュ `MeshShape`、ハイトフィールド `HeightFieldShape`、何ともぶつからない `EmptyShape` です。

選ぶときの注意は次のとおりです。

- 円柱と先細りの円柱は、最も安定しない形です。資料は、できれば別の形（カプセルや凸包）を使うよう勧めています
- `TriangleShape` は 1 枚の三角形です。複数なら `MeshShape` を使います
- `PlaneShape` は無限に広い平面で、負の側の半空間が中身になります
- `HeightFieldShape` を使う物体は、静的でなければなりません
- `StaticCompoundShape` は、作ったあとで変えられない代わりに、子を木で持つので速く、`MutableCompoundShape` は、実行時に子を変えられる代わりに、子をリストで持ちます
- `EmptyShape` は、場所取りの形で、何とも衝突しません

形を包んで性質を変える形（デコレーター）が 3 つあります。`ScaledShape` は子を拡大・縮小し、`RotatedTranslatedShape` は子の位置と向きをずらし、`OffsetCenterOfMassShape` は子の形はそのままで、重心だけをずらします（車の重心を下げて、横転しにくくする用途です）。

## 作成の細部

### 設定を変えて Create し直すときの落とし穴

`ShapeSettings::Create()` の結果は、最初の 1 回でキャッシュされます。設定のメンバーを書き換えてもう一度 `Create()` を呼んでも、同じ形が返ってきます。変えた設定で作り直すには、先に `ClearCachedResult()` を呼びます。

### 重心は、作るときに原点へ移される

形は、作られるときに、自分の重心が原点にくるよう、内部でずらされます。重心は `Shape::GetCenterOfMass()` で分かります。多くの関数は、この重心を原点とした空間で動きます。名前に `WS`（ワールド空間）や `SS`（形の空間）が付く関数だけは、作ったときの元の空間を使います。

たとえば、半サイズ 1 の箱を、X 方向へ 10 ずらして作った形に、レイキャストを飛ばすとします。レイの原点から `GetCenterOfMass()` を引いてから渡さないと、外れます。`GetLocalBounds()` が返す境界は、原点が中心になっているので、元の空間の位置に直すには、`GetCenterOfMass()` を足します。`BroadPhaseQuery`、`NarrowPhaseQuery`、`TransformedShape` は、この変換を、自分でやってくれます。

### どの部分に当たったか：SubShapeID

メッシュの三角形や、複合形状の子のように、形の中のどの部分に当たったかを表すのが `SubShapeID` です。32 ビットの値で、形の階層を根から葉まで、たどった経路を表します。

ビットは、下位から順に、階層ごとに、その階層の子を区別するのに必要なだけ使われます。たとえば、子が 5 つの複合形状は 3 ビット、その子の複合形状（子が 3 つ）は 2 ビット、さらにその中のメッシュが三角形を区別するのに 7 ビットを使います。何も指さない空の ID は、全ビットが立った `0xFFFFFFFF` で、`SubShapeID::IsEmpty()` で調べられます。

ルートの形から、葉の形や素材を引くには、`Shape::GetLeafShape`、`Shape::GetMaterial`（`PhysicsMaterial`）、`Shape::GetSubShapeUserData` を使います。

形の構造が変わると、`SubShapeID` は無効になります。`MutableCompoundShape` から子を 1 つ取り除くと、その複合形状の ID がずれます。接触の ID を、次のフレームまで保存しておくときは、`ContactListener` の `OnContactPersisted` と `OnContactRemoved` を踏まえて使います。

### 拡大縮小

`ScaledShape(shape, Vec3(x, y, z))` で、形を拡大縮小します。ただし、どんな倍率も、どんな形にも使えるわけではありません。`Shape::IsValidScale` で、有効かどうかを調べられます。

倍率は、`Shape::ScaleShape` で決めるのが勧められています。これは、最も近い有効な倍率にして、新しい形を返します。回転した子を持つ複合形状に、非一様な倍率をかけるときは、全体を `ScaledShape` で包むと、子がせん断（ひし形にゆがむこと）して、Jolt はそれを扱えません。そこで、子を 1 つずつ拡大した複合形状を、新しく作ります。

`ScaleShape` は、形の原点を基準に拡大します。一方、`CollisionDispatch::sCollideShapeVsShape` など、多くの関数は、重心を基準に拡大します。基準が違う点に気をつけます。

`ScaledShape::SetScale` は、ありません。衝突のクエリが、スレッド安全でなくなるためです。物体を作ったあとで拡大すると、「パイプより大きい球」のように、解決できない状況が生まれることもあります（公式のサンプルに `DynamicScaledShape` があります）。

### 凸半径の考え方

凸な形は、凸半径のぶんだけ内側へ縮められてから、同じぶんだけ膨らまされます。結果として、角が丸くなります。半径が大きいと、高速になる代わりに、正確さが落ちます。0 も指定できます。

### 動的なメッシュ

メッシュは、通常は静的に使います。キネマティックや動的にもできますが、ほかのメッシュやハイトフィールドと衝突する場合は、アサートして衝突を無視します。メッシュは質量と慣性を計算できないので、`MassAndInertiaProvided` で自分で与えます（[物体](bodies.md)）。公式は、動的メッシュは高価なので避けるよう勧めています。

メッシュには、はっきりした内側と外側がありません。三角形が、相手に交わったときだけ衝突するので、物体が、メッシュの中に入り込んで出られなくなることがあります。

## 形を保存する

形を保存する方法は 2 つあります。

1 つ目は、加工していないデータを、`ObjectStream`（バイナリかテキスト）で保存する方法です。バージョンをまたいで互換性が保たれやすい形式ですが、保証はされません。

2 つ目は、加工（クッキング）したデータを、`SaveBinaryState` で保存する方法です。読み込みが速くなるよう最適化されていますが、バージョンが変わると形式が変わりやすいので、主な保存形式にしてはいけません。`JPH_DOUBLE_PRECISION` と `JPH_OBJECT_LAYER_BITS` の設定にも依存します。ヘルパーとして、`Shape::SaveWithChildren` と `Shape::sRestoreWithChildren` があります。

公式の推奨は、自分の形式で元のデータを持ち、コンテンツのビルド時にクッキングして、`SaveBinaryState` で保存し、ライブラリを更新したときに、強制的にクッキングし直せるようにしておくことです。

信頼できないデータを読み込むときは、注意が必要です。オブジェクト ストリームは構造しか検査せず、`RestoreBinaryState` は何も検査しません。チェックサムや署名で、改ざんを防ぎます。

## 独自の形を作る

公式の資料が示す手順は、次のとおりです。

1. `Shape` を継承する。凸なら `ConvexShape`、複数の子なら `CompoundShape`、1 つの形を包むなら `DecoratedShape` を継承します
2. `ShapeSettings` を継承した `MyShapeSettings` を作って、`Create()` を実装する
3. 設定をシリアライズしたいなら、`Factory::sInstance->Register(RTTI_OF(MyShapeSettings))` で登録する
4. `EShapeType` と `EShapeSubType` を選ぶ（`EShapeType::User1`、`EShapeSubType::User1` など）。`ConvexShape` を継承するなら `EShapeSubType::UserConvex1` が使えて、衝突の関数を書かずに済みます
5. 基底クラスの仮想関数を実装する。使わない機能は、ダミーで構いません（浮力を使わないなら `GetSubmergedVolume` など）
6. `MyShape::sRegister()` を書いて、`RegisterTypes()` のあとで呼ぶ。参考は `MeshShape::sRegister` です
7. `CollisionDispatch::sRegisterCollideShape` と `sRegisterCastShape` で、衝突とキャストの関数を登録する。`sReversedCollideShape` と `sReversedCastShape` を使うと、A 対 B の関数から B 対 A が作れます

## よくあるミス

??? failure "`Create()` のエラーを確認せず `Get()` して、クラッシュする"
    `HasError()` を確認します。

??? failure "動く物体に `MeshShape` を使って、エラー・不安定になる"
    `MeshShape` は静的な物体だけ。動く物体は凸包・複合形状に。

??? failure "同じ形を物体ごとに作って、メモリを使いすぎる"
    形を 1 回作って `ShapeRefC` を共有します。

??? failure "箱の大きさを全体の幅で渡して、倍の大きさになる"
    半分の大きさ（half extent）です。

??? failure "小さな物体で、凸半径が大きくて形が丸くなる"
    凸半径を小さくします。

??? failure "非一様スケールで、球が楕円にならない"
    一部の形は非一様スケールに対応しません。一様スケールにするか別の形に。

??? failure "物理の形を見た目のメッシュと同じにして重い"
    単純な形（箱・カプセル・凸包）に簡略化します。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 形は`XxxShapeSettings` ＋ `Create()`。`HasError()` を確認。結果は `ShapeRefC`（共有できる）
    - [x] 基本は箱・球・カプセル・円柱。人はカプセル。箱は半分の大きさ
    - [x] 凸包は動く物体に。`MeshShape` は静的な物体だけ。地形は `HeightFieldShape`
    - [x] 複合形状（`StaticCompoundShape`）で、凹んだ形を凸の集まりで近似
    - [x] 形は共有。物理の形は見た目より単純に。重い計算はベイクしておく

## 参考資料

追記した節は、公式ドキュメント「Architecture of Jolt Physics」の Shapes（Sub Shape IDs、Dynamic Mesh Shapes、Creating Shapes、Saving Shapes、Convex Radius、Center of Mass、Scaling Shapes、Creating Custom Shapes） の節を元に書いています。API リファレンスは読んでいません。

- Jorrit Rouwé. *Architecture of Jolt Physics*. <https://jrouwe.github.io/JoltPhysics/>

## 関連ページ

- [Jolt Physics](index.md)
- [物体（Body）](bodies.md)
- [クエリ（レイキャストなど）](queries.md)
- [3D の衝突判定](../../3d/collision-3d.md)
- [ベイク（事前計算）](../../optimize/baking.md)
