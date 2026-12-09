---
title: 髪（Hair）
tags:
  - 外部ライブラリ
  - 物理演算
---

# 髪（Hair）

キャラクターの髪をボーンを数本入れてバネで揺らす方法は、昔からよく使われています。ただ、髪が数万本あるリアルなキャラクターでは、数本のボーンでは「束」としてしか動きません。髪の 1 本ずつを物理で動かす<strong>ストランド（strand）ベースのヘア シミュレーション</strong>を、Jolt は v5.6.0 から GPU で実行する機能として持っています。

このページは Jolt の Hair の考え方、使うまでの手順、材質（`Material`）の項目、毎フレームの更新、結果の読み出しそして「まだ開発中」の制限を解説します。公式の Architecture ドキュメントには、この機能の章はありません。ソース（ヘッダー、`Hair.cpp`、サンプルの `HairTest.cpp`）とリリースノートを元に書いています。

!!! tip "ポイント"
    髪は `PhysicsSystem` に入れる物体ではなく、独立した `Hair` オブジェクトです。物理の世界は衝突する物体を探すために読むだけです。計算は `ComputeSystem`（DX12・Vulkan・Metal・CPU）に出して、`Update` が積んだ処理を呼び出し側が `ComputeQueue` で実行します。機能は開発中で衝突できるのは凸包（`ConvexHullShape`）だけです。

!!! info "このページを読む前に"
    - [Jolt Physics](index.md)（このセクション全体の地図と読む順番）
    - [ソフトボディ](softbody.md)（もう 1 つの変形する物体。髪とは別の仕組み）
    - [物体（Body）](bodies.md)（髪が衝突する相手は、ふつうの物体）

## 何をするものか

髪の 1 本を点（頂点）を数珠つなぎにした<strong>ロッド（棒）</strong>の列として表します。論文の名前でいうコセラ ロッド（Cosserat rods）の考え方で、各頂点が位置と向きを持ち曲げと伸びに抵抗します。リリースノートはこの仕組みを次のように説明しています。

- 伸びすぎを防ぐためにロング レンジ アタッチメント（LRA）という拘束で髪を、モデリングした姿勢の近くに引き留める
- シミュレーションする髪（ガイド）と描画だけする髪（フォロワー）に分ける。全部を物理で動かすと重すぎるので、一部のストランドだけを動かして残りは、近くのガイドに合わせて動かす
- 髪どうしの衝突は格子（グリッド）に平均の速度を集めて、近くの髪を同じ向きに動かす方法で近似する
- 環境との衝突は凸包と複合形状（コンパウンド）だけに対応する
- 髪の根元は頭皮のメッシュにスキニングする（頭皮メッシュに貼りつけ頭の動きに付いていく）

ガイドを物理で動かしてフォロワーを補間で作る方式は、少ない計算で本数の多い髪を動かすための定番の考え方です。

## 全体の流れ

使うまでの流れは次のとおりです。サンプルの初期化の順序に沿っています。

1. `HairShaders` を作って `Init(compute_system)` でシェーダーを読み込む
2. `HairSettings` に頭皮のメッシュ、スキニングの重み髪の頂点とストランド、材質を入れる
3. `InitRenderAndSimulationStrands` で描画用とシミュレーション用のストランドに分ける
4. `HairSettings::Init` を呼ぶ
5. `HairSettings::InitCompute` で計算用のバッファを作る
6. `Hair` を作って `Init` を呼ぶ
7. 毎フレーム、位置と向きを設定して `Update` を呼び `ComputeQueue` を実行する
8. 描画用の位置を読む

## HairSettings：髪型の設定

`HairSettings` は髪型（グルーム）の設定で、複数の `Hair` で共有できます。参照カウントのオブジェクトです。次のコードはサンプルの手順を元にした骨組みで、コンパイルしていません。

```cpp
// 1. シェーダー。全部の髪で共有できる
Ref<HairShaders> shaders = new HairShaders;
shaders->Init(compute_system);

// 2. 髪型の設定
Ref<HairSettings> settings = new HairSettings;
settings->mScalpVertices = scalp_vertices;        // 頭皮メッシュの頂点
settings->mScalpTriangles = scalp_triangles;      // 頭皮メッシュの三角形
settings->mScalpInverseBindPose = inverse_bind;   // 頭皮の関節の逆バインド ポーズ
settings->mScalpSkinWeights = skin_weights;       // 頂点ごとの関節への重み
settings->mScalpNumSkinWeightsPerVertex = 4;      // 1 頂点あたりの重みの数
settings->mNumIterationsPerSecond = 360;          // 1 秒あたりの反復回数
settings->mInitialGravity = initial_gravity;      // 髪のローカル空間での重力
```

頭皮メッシュは髪の根元をどこに貼りつけるかを決めます。髪の頂点（`mSimVertices`）は頭皮の頂点と同じ空間にそろえる必要があります。スキニングの重みは頂点ごとに `mScalpNumSkinWeightsPerVertex` 個を並べます。

`mInitialGravity` は髪のローカル空間での重力で、重力でたるんでいない「ぶら下がっていない髪」の基準姿勢（アンロード ポーズ）を求めるために使います。サンプルは物理の世界の重力を頭の関節の逆バインド ポーズの回転で変換しています。

反復回数の既定は 1 秒あたり 360 回（`cDefaultIterationsPerSecond`）です。1 フレームの時間をこの回数で割った小さなステップを複数回まわすので、フレームレートが変わっても髪の動きがほぼ変わりません。`mMaxDeltaTime`（既定 1/30 秒）は 1 回の更新に使う時間の上限で、遅いフレームでも計算が長くなりすぎないようにします。その代わり時間が遅く進むように見えます。

### 髪の頂点とストランド

髪の元になる頂点とストランドは `SVertex` と `SStrand` の配列で用意します。

```cpp
Array<HairSettings::SVertex> vertices;
Array<HairSettings::SStrand> strands;

for (/* ストランドごと */) {
  HairSettings::SStrand strand;
  strand.mStartVtx = (uint32)vertices.size();
  for (/* 頂点ごと */) {
    HairSettings::SVertex v(position);       // モデリングした姿勢での位置
    v.mInvMass = (is_root ? 0.0f : 1.0f);    // 根元は質量の逆数 0 で固定
    vertices.push_back(v);
  }
  strand.mEndVtx = (uint32)vertices.size();
  strand.mMaterialIndex = 0;                 // mMaterials の添字
  strands.push_back(strand);
}
```

`mInvMass`（質量の逆数）が 0 の頂点は動きません。サンプルはストランドの 1 番目の頂点（根元）を 0、残りを 1 にしています。`mLength` と `mStrandFraction`、`mBishop`、`mOmega0` は `Init` が計算するので設定しません。

`HairSettings::sResample` はストランドごとの頂点数を固定の数にそろえ直します。頂点数がばらばらのデータを使うなら `Init` の前に呼びます。

### InitRenderAndSimulationStrands

`InitRenderAndSimulationStrands(vertices, strands)` は渡したストランド（すべて描画用）を描画用とシミュレーション用に分けます。シミュレーションにする割合は材質の `mSimulationStrandsFraction`（既定 0.1、つまり 1 割）です。さらに、描画用の頂点が近くのシミュレーション頂点にどう影響されるか（`SVertexInfluence`）を計算します。この関数が戻ると `mSimVertices`、`mSimStrands`、`mRenderVertices`、`mRenderStrands` が上書きされます。

### Init と InitCompute

`Init` はシミュレーションの範囲（`mSimulationBounds`）、頂点ごとの性質、初期の密度の格子を計算します。戻り値の `outMaxDistSqHairToScalp` は髪の根元から頭皮までの距離の 2 乗の最大値です。髪が頭皮に合っているかを確かめる値で、サンプルは `1.0e-4` より小さいことを検査しています。大きいときは髪と頭皮の空間がずれています。

`InitCompute` は `Init` のあとに呼んで計算用のバッファを作ります。

`SaveBinaryState` と `RestoreBinaryState` で `HairSettings` を保存できます。計算用のバッファは保存されません。`ObjectStream` で扱いたいときは `RegisterTypes()` のあとで、`RegisterHair()` を呼びます。髪の機能は既定では登録されません。

## Material：髪の物性

`HairSettings::Material` はストランドごとのシミュレーションの設定です。`mMaterials` に入れてストランドの `mMaterialIndex` で選びます。項目ごとに意味と既定値を説明します。

### 衝突と拘束

`mEnableCollision`（既定 `true`）は髪と環境との衝突を有効にするかどうかです。`mEnableLRA`（既定 `true`）はロング レンジ アタッチメントで、髪をモデリングした姿勢の近くに引き留めます。頭が速く動いたときに髪が伸びすぎるのを防ぎます。

`mBendCompliance`（既定 1.0e-7）は曲げ拘束のコンプライアンスで、剛性の逆数です。小さいほど曲がりにくくなります。`mBendComplianceMultiplier`（既定 `{1, 100, 100, 1}`）はストランドの 0%・33%・66%・100% の位置での、倍率です。中ほどで 100 倍にすると、中ほどが柔らかくなり根元と毛先は固くなります。`mStretchCompliance`（既定 1.0e-8）は伸び拘束のコンプライアンスです。

`mInertiaMultiplier`（既定 10）はロッドの質量に掛けて、慣性を決める倍率です。

### 減衰と速度の上限

`mLinearDamping`（既定 2）と `mAngularDamping`（既定 2）はロッドの速度と角速度の減衰です。`mMaxLinearVelocity`（既定 10）と `mMaxAngularVelocity`（既定 50）は、頂点の速度と角速度の上限です。

### 重力・摩擦・半径

`mGravityFactor` は重力の効き具合で 0 なら重力なし、1 なら全部です。既定は `Gradient{0.1, 1.0, 0.2, 0.8}`、つまりストランドの 20% の位置までは 0.1、80% 以降は 1.0 でその間を直線でつなぎます。根元は重力を弱めて毛先は全部受けます。

`mFriction`（既定 0.2）は衝突の摩擦係数で、通常は 0〜1 です。`mHairRadius`（既定 0.001 m）は髪の太さ（半径）で、衝突判定に使います。

### 頭の動きと格子の効果

`mWorldTransformInfluence`（既定 `{0, 1}`）は頭を回したときの影響です。0 なら髪は慣性なしで頭と一緒に動き 1 なら頭が動いても髪はその場にとどまり、正しくシミュレーションされます。既定は根元が 0、毛先が 1 で頭を回したときに根元が不自然に振られるのを防ぎます。

`mGridVelocityFactor`（既定 `{0.05, 0.01}`）は反復のたびに格子の速度を頂点の速度に混ぜる割合です。髪どうしが一緒に動く効果を作ります。反復回数が既定の 360 でないときは、内部で補正されます。`mGridDensityForceFactor`（既定 0）は髪の密度を中立の密度に近づける力で、アーティファクトが出ることがあるので、既定は 0 です。

`mGlobalPose`（既定 `{0.01, 0, 0.0, 0.3}`）は反復のたびに中立の姿勢を頂点の位置に混ぜる割合で、髪型を保つ働きです。`mSkinGlobalPose`（既定 `{1.0, 0.0, 0.0, 0.1}`）はグローバル ポーズが頭皮のスキンに従う度合いです。

### Gradient

`Gradient` はストランドに沿った値の変化です。`mMin`、`mMax`、`mMinFraction`、`mMaxFraction` を持ちストランドの割合（0 が根元、1 が毛先）が `mMinFraction` のとき `mMin`、`mMaxFraction` のとき `mMax` でその間は直線補間、外側は端の値です。ヘッダーに「テクスチャの参照で置き換える予定で、今は機能が限られる」と書かれています。

### まだ使えない項目

`mGravityPreloadFactor`（既定 0）は「まだ完全には動かない」と書かれています。モデリングした姿勢から重力のぶんを取り除く量を決める項目です。

## Hair：髪のインスタンス

`Hair` は `HairSettings` を元にした髪の 1 つです。`HairSettings` は `Hair` が生きている間、保持しておきます。

```cpp
Hair* hair = new Hair(settings, head_position, head_rotation, Layers::MOVING);
hair->Init(compute_system);
```

第 4 引数のレイヤーは「髪が衝突する相手のレイヤー」です。このレイヤーと衝突する物体だけが、髪の衝突の対象になります。`Hair` は `NonCopyable` で `PhysicsSystem` には追加しません。

### 衝突する相手

`Update` は髪のシミュレーション範囲に重なる物体をブロードフェーズで探します。見つかった物体のうち剛体でセンサーでないものだけを使います。その形の葉（リーフ）のうち `ConvexHullShape` だけが衝突の対象です。ほかの形は黙って無視されます。つまり、頭や肩を箱やカプセルで表していると、髪はそれを通り抜けます。髪の衝突用の物体は凸包で作ります。

サンプルは頭や肩に合わせた凸包をキネマティックな物体として作って（`EMotionType::Kinematic`、`EActivation::DontActivate`）、毎フレーム `MoveKinematic` でアニメーションに追従させています。

### 毎フレームの更新

```cpp
hair->SetPosition(head_position);   // ワールド空間の位置
hair->SetRotation(head_rotation);   // ワールド空間の向き

hair->Update(delta_time,
             joint_to_hair,         // 関節空間 → 髪のローカル空間の変換
             joint_matrices,        // 頭皮の関節の行列
             physics_system, shaders, compute_system, compute_queue);

compute_queue->ExecuteAndWait();    // 呼び出し側が実行する
```

`Update` は計算の処理を `ComputeQueue` に積むだけで、実行はしません。呼び出し側が `ExecuteAndWait` などで実行します。`joint_matrices` の個数は `HairSettings::mScalpInverseBindPose` の個数に合わせます。

関節の行列の空間についてはヘッダーの説明が食い違っています。`Hair::Update` は「ワールド空間」、`HairSettings::PrepareForScalpSkinning` は「モデル空間」と書いています。サンプルでは頭の関節の逆行列を `joint_to_hair` に渡しています。使うときはサンプルの `HairTest.cpp` に合わせるのが確実です。

`Update` の中の処理は次の順です。

1. 時間の準備。`delta_time` を `mMaxDeltaTime` でクランプして反復回数（`delta_time × mNumIterationsPerSecond` の四捨五入）と 1 反復の時間を決めます。衝突が必要か格子が必要かも材質から決めます
2. 頭皮の関節行列をスキニング用に準備します
3. 衝突する形のデータを作ります（`ConvexHullShape` だけ）
4. 材質と定数を GPU のバッファに書きます
5. 計算シェーダーを積みます。テレポート直後は髪を初期姿勢に戻します。それ以外で位置や向きが変わっていれば、差分の変換を適用します。頭皮の頂点のスキニング、根元のスキニング、衝突の平面の計算、格子のクリア・集計・正規化、積分、反復ごとのストランドの更新と速度の更新、最後に描画用の位置の計算（常に実行）です

`delta_time` が 0 のときは反復が 0 回になりソルバーは動きません。ただし、テレポート、スキニング、描画位置の計算は実行されます。サンプルは初期化の最後に `Update(0.0f, ...)` を 1 回呼んで、髪を初期姿勢にしています。

### テレポート

頭を瞬間移動したときは `OnTeleported()` を呼びます。次の `Update` で髪は新しい位置と向きに初期姿勢・速度 0 で置かれます。呼ばないと髪は元の位置から新しい位置まで、一気に振り回されます。

## 結果の読み出し

描画用の位置は `GetRenderPositionsCB()`（GPU のバッファ）にあります。これをそのまま頂点バッファとして描画に使うのが、GPU 描画の本来の使い方です。どのストランドがどこから始まって終わるかは、`HairSettings::mRenderStrands`（`mStartVtx` と `mEndVtx`）で分かります。

CPU で結果を読みたいときは次の手順です。ヘッダーはこれを「デバッグ用で遅い」と書いています。

```cpp
hair->ReadBackGPUState(compute_queue);   // GPU から読み戻す（実行を待つ）
hair->LockReadBackBuffers();
const Float3* render_positions = hair->GetRenderPositions();
// ... 描画やデバッグに使う ...
hair->UnlockReadBackBuffers();
```

`GetPositions()`、`GetRotations()`、`GetVelocities()` などでシミュレーション頂点の位置・向き・速度も読めます。位置は髪のローカル空間なので、ワールド空間にするには `GetWorldTransform()` を掛けます。`ReadBackGPUState` はサンプルが毎フレーム呼んでいますが、製品では GPU のバッファを描画にそのまま使います。

独自のシェーダーで描画用の位置のバッファを自分で用意したいときは、`OverrideRenderPositionsCB` と `SetRenderPositionsCB` を使えます。`OverrideRenderPositionsCB` は `Init` の前に呼びます。形式が違うときはシェーダーの `JPH_SHADER_BIND_RENDER_POSITIONS` を合わせて上書きします。

頭皮のスキニングを自分で行うときは `SetScalpVerticesCB` と `SetScalpTrianglesCB` で頭皮のバッファを渡し `SetScalpToHead` で、頭皮から頭の空間への変換を設定します。

## 計算の実行環境

`Hair` は `ComputeSystem` と `ComputeQueue` を呼び出し側から受け取ります。GPU と CPU のどちらで動くかは、アプリが選んだ `ComputeSystem` の実装で決まり `Hair` は選びません。リリースノートによると v5.6.0 で、DX12・Vulkan・Metal の実装が足されました。CMake のオプションは `JPH_USE_DX12`、`JPH_USE_VK`、`JPH_USE_MTL`、`JPH_USE_CPU_COMPUTE` で `OFF` にもできます。

CPU で実行するときの注意が、`HairShaders::Init` の説明にありますがそこに出てくる `HairRegisterShaders` という関数は、読んだヘッダーに見当たりません。ヘッダーが指す関数は実際は `RegisterHair()` かもしれませんが、確かめていません。使う版のソースで確認してください。

リリースノートには髪の関係の修正が複数あります。v5.7.0 で macOS と iOS での髪のちらつきが、シェーダーの命令の並べ替えが原因だったとして、修正されています。未リリースの修正に CPU で計算シェーダーを実行するときに浮動小数点の例外を無効にする、というものがあります。

## デバッグ描画

`JPH_DEBUG_RENDERER` が有効なビルドでは `Hair::Draw(settings, debug_renderer)` で、髪の中身を描けます。`Hair::DrawSettings` の項目で何を描くかを選びます。

- `mSimulationStrandBegin` と `mSimulationStrandEnd`: 描くシミュレーション ストランドの範囲
- `mDrawRods`（既定 `true`）: ロッドを描く。`mDrawUnloadedRods`: 重力をかける前のロッド
- `mDrawVertexVelocity`、`mDrawAngularVelocity`、`mDrawOrientations`: 速度、角速度、向き
- `mDrawNeutralDensity`、`mDrawGridDensity`、`mDrawGridVelocity`: 格子の密度と速度
- `mDrawSkinPoints`: 頭皮への貼りつき点。`mDrawRenderStrands`: 描画用のストランド
- `mDrawInitialGravity`（既定 `true`）: 初期の重力の向き
- `mRenderStrandColor`: ストランドの色の付け方（`ERenderStrandColor`）。`PerRenderStrand`、`PerSimulatedStrand`（既定）、`GravityFactor`、`WorldTransformInfluence`、`GridVelocityFactor`、`GlobalPose`、`SkinGlobalPose` から選びます。材質のパラメーターを色で見て調整できます

## 今の制限

`Hair` のクラスの説明には機能が開発中で、次のものが欠けていると書かれています。

- LOD（遠くの髪を減らす仕組み）
- 風の力
- 格子の速度場の移流（アドベクション）
- `ConvexHullShape` 以外の形との衝突
- `Gradient` の機能が限られる（テクスチャの参照に置き換える予定）
- 重力のプリロード（`mGravityPreloadFactor`）が完全には動かない
- メモリの無駄が多い（CPU と GPU の両方にすべて持つ）
- 目指す中立の姿勢が 1 つだけ
- さらなる最適化の余地

実際のゲームではキャラクターの髪が、遠くでは単純なものに切り替わる LOD が必要になります。今の `Hair` にはそれがないので、画面に大きく映る主役の髪やデモに向く機能です。群衆のキャラクターには向きません。

## よくあるミス

??? failure "髪が頭や肩を通り抜ける"
    髪が衝突する形は `ConvexHullShape` だけです。頭や肩を凸包の物体（キネマティック）で作り `Hair` のレイヤーと衝突するレイヤーに入れます。

??? failure "頭を瞬間移動させたら、髪が振り回された"
    瞬間移動のあとで `OnTeleported()` を呼びます。

??? failure "`Update` を呼んでも髪が動かない"
    `Update` は処理を積むだけです。`ComputeQueue` を実行しているかを確認します。`HairShaders::AllValid()` が `true` かも確認します。

??? failure "`Init` の `outMaxDistSqHairToScalp` が大きい"
    髪の頂点と頭皮のメッシュの空間が、そろっていません。同じ座標系にします。

??? failure "髪の根元が、頭と一緒に動かない"
    根元の頂点の `mInvMass` を 0 にしているかとスキニングの重みと関節の行列の個数を確認します。

??? failure "髪が伸びてしまう"
    `mEnableLRA` が `true` か `mStretchCompliance` が大きすぎないかを確認します。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 髪は `PhysicsSystem` に追加しない独立した `Hair`。衝突の相手は物理の世界から読む
    - [x] `HairShaders` → `HairSettings`（`InitRenderAndSimulationStrands`、`Init`、`InitCompute`）→ `Hair`（`Init`）の順に作る
    - [x] 毎フレーム、位置と向きを設定して `Update` を呼び `ComputeQueue` を実行する。結果は GPU のバッファで描画する
    - [x] 衝突できるのは `ConvexHullShape` だけ。頭を瞬間移動したら `OnTeleported()`
    - [x] 開発中の機能。LOD も風もない。主役の髪向け

## 参考資料

このページは JoltPhysics リポジトリの `Jolt/Physics/Hair/` の `Hair.h`、`HairSettings.h`、`HairShaders.h`、`RegisterHair.h`、`Hair.cpp`、サンプルの `Samples/Tests/Hair/HairTest.cpp`、リリースノート（`Docs/ReleaseNotes.md`）を読んで書いています。`HairSettings.cpp`、`HairShaders.cpp`、シェーダー（`Jolt/Shaders/`）、ほかの髪のサンプルは読んでいません。そのため、ストランドの分け方や各計算シェーダーの中身は解説していません。コードはサンプルの手順を元にした骨組みで、コンパイルしていません。開発中の機能なので版によって API が変わります。

- Jorrit Rouwé. JoltPhysics, `Jolt/Physics/Hair/`, `Samples/Tests/Hair/`（MIT ライセンス）. <https://github.com/jrouwe/JoltPhysics>
- JoltPhysics Release Notes（v5.6.0 の Hair の項、v5.7.0 の修正）

## 関連ページ

- [Jolt Physics](index.md)
- [ソフトボディ](softbody.md)
- [物体（Body）](bodies.md)
- [形（Shape）](shapes.md)
- [デバッグ描画](debug-renderer.md)
