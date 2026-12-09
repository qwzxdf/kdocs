---
title: ソフトボディ
tags:
  - 外部ライブラリ
  - 物理演算
---

# ソフトボディ

旗がなびく風船が膨らむゴムのボールがつぶれる。剛体は形が変わらないのでこれらは表せません。形が変わる物体を扱うのが<strong>ソフトボディ</strong>（変形体）です。Jolt では小さな点（頂点）を距離を保つ拘束でつないだもので表します。ソフトボディも `Body` の一種なので、レイヤーや `BodyID`、休止、センサーといった仕組みを剛体と同じように使えます。

このページはソフトボディの作り方、剛体との違い `SoftBodyContactListener`、キャラクターのアニメーションで布を駆動するスキニング、そして今の実装の制限を解説します。

!!! tip "ポイント"
    ソフトボディは `SoftBodySharedSettings`（頂点と拘束。共有できる）と `SoftBodyCreationSettings`（位置やレイヤー）から、`CreateAndAddSoftBody` で作ります。速度や位置の操作は剛体と違って、頂点ごとの値の平均になります。ソフトボディどうしの衝突、ソフトボディへの制約、浮力は今のところ実装されていません。

!!! info "このページを読む前に"
    - [物体（Body）](bodies.md)（物体の作成と `BodyInterface`）
    - [シミュレーションの 1 ステップ](simulation-step.md)（ソフトボディのジョブの位置づけ）

## 作る

ソフトボディは 3 つの手順で作ります。

1. 初期の頂点の位置と拘束を持つ `SoftBodySharedSettings` をヒープに作ります。複数のソフトボディで共有できるので、作ったあとは変更しません
2. 位置・向き・レイヤーなどを持つ `SoftBodyCreationSettings` を作ります。スタックに置いて構いません
3. `BodyInterface::CreateAndAddSoftBody` で世界に追加します

```cpp
Ref<SoftBodySharedSettings> shared = new SoftBodySharedSettings;

// 頂点を足す（初期の位置）
for (const Float3& p : cloth_positions) {
  SoftBodySharedSettings::Vertex v;
  v.mPosition = p;
  shared->mVertices.push_back(v);
}

// 面を足して、そこからエッジ（距離を保つ拘束）を自動生成する
for (const auto& tri : cloth_triangles) {
  shared->AddFace(SoftBodySharedSettings::Face(tri[0], tri[1], tri[2]));
}
shared->CreateConstraints(/* バージョンによって引数が違う。サンプルの SoftBodyCreator を参照 */);

SoftBodyCreationSettings settings(shared, RVec3(0.0_r, 5.0_r, 0.0_r), Quat::sIdentity(),
                                  Layers::MOVING);

BodyID id = bodies.CreateAndAddSoftBody(settings, EActivation::Activate);
```

このコードは旧版のページから引き継いだ書き方で、手元でコンパイルしていません。`CreateConstraints` の引数は版によって違うので、使う版のヘッダーと公式サンプルの `SoftBodyCreator` を見てください。

物体がソフトボディかどうかは `Body::IsSoftBody()` で分かります。ソフトボディ専用の機能を使うには `Body::GetMotionProperties()` を `SoftBodyMotionProperties` にキャストします。

## 剛体との違い

ソフトボディは `Body` ですがふるまいは剛体と違います。

位置は頂点の位置の平均です。`Body::GetPosition` は全頂点の平均位置を返します。向きはシミュレーション中に更新されません。速度も同様で `Body::GetLinearVelocity` は頂点の速度の平均です。頂点の速度はソフトボディのローカル空間で持っています。そのため、`BodyInterface::SetRotation` で向きを変えると速度も一緒に回転します。

頂点ごとの値を扱うので剛体全体の速度を設定する操作は、ソフトボディには効きません。`AddTorque`、`SetLinearVelocity`、`SetLinearVelocityClamped`、`SetAngularVelocity`、`SetAngularVelocityClamped`、`AddImpulse`、`AddAngularImpulse` は何も起こしません。

摩擦と反発を混ぜる関数（`PhysicsSystem::SetCombineFriction` など）には、`SubShapeID` が空の値で渡されます。ソフトボディの接触ではこの関数が、物体の組ごとに 1 回しか呼ばれないためです（[物体](bodies.md)）。

## 接触を受け取る：SoftBodyContactListener

剛体の `ContactListener` は接触点ごとに呼ばれます。ソフトボディは頂点が多く頂点ごとに呼ぶと膨大になるので、別のリスナー `SoftBodyContactListener` が用意されています。2 つのコールバックがあります。

`OnSoftBodyContactValidate` はブロードフェーズとレイヤー・グループのフィルターを通ったあとに呼ばれます。ここでどちらかの物体の質量を上書きしたりその接触をセンサー接触（衝突を解決しない接触）に変えたりできます。

`OnSoftBodyContactAdded` はステップのあとで呼ばれます。結果は `SoftBodyManifold` から読みます。頂点を順に見てどの物体に当たったのかを調べられます。

複数のスレッドで同時に呼ばれる点は剛体のリスナーと同じです。`OnSoftBodyContactAdded` ではソフトボディは安全に読めますが、相手の物体は安定していないので、位置・向き・速度を読んではいけません。

## キャラクターのアニメーションで駆動する：スキニング

マントやスカートをキャラクターの動きについて来させたいことがあります。全体を物理に任せると体にめり込んだりまったく付いて来なかったりします。<strong>スキニング拘束</strong>はソフトボディの頂点をアニメーションで動く関節に緩く結びつける仕組みです。

準備は次のとおりです。

- 頂点はキャラクターのニュートラル ポーズ（基本姿勢）での位置にします
- 関節の行列はモデル空間のものをその頂点に対する相対で渡します
- 逆バインド行列を `SoftBodySharedSettings` に保存します
- スキニングする頂点に関節への重み（`SkinWeight`）を付けます
- `SoftBodySharedSettings::CalculateSkinnedConstraintNormals` を呼んで実行時に使う法線のデータを事前に計算します

実行時は毎ステップ、アニメーションで動かした関節の行列を `SoftBodyMotionProperties::SkinVertices` に渡します。

スキニング拘束は 2 種類のパラメーターを持ちます。`MaxDistance` はスキニングで決まる位置を中心にした球の半径で、頂点がその中を動けます。大きいほど布が自由に揺れます。`BackStopDistance` と `BackStopRadius` は 2 つで頂点が入ってはいけない内側の球を決めます。マントが体の内側に入り込むのを防ぎます。バックストップの向きには頂点の法線を使います。法線は頂点に隣り合う面から計算されます。

## 今の制限

ソフトボディは「作業中」の機能です。次のことは実装されていません。

- ソフトボディどうしの衝突。ソフトボディが衝突する相手は剛体だけです
- 浮力
- ソフトボディに対する制約。頂点を 1 つ固定したいときはその頂点の逆質量を 0 にして、速度で動かします

大量のソフトボディは重いので、数は絞ります。旗や草の揺れのような見た目だけの効果は、頂点シェーダーで風の揺れを付けるほうが、軽く済みます。主人公のマントのように見せ場のものに使うのが現実的です。

## よくあるミス

??? failure "`SetLinearVelocity` を呼んでもソフトボディが動かない"
    ソフトボディでは剛体全体の速度の操作は効きません。頂点の速度は頂点ごとに持っています。動かしたいなら `SoftBodyMotionProperties` を通して頂点を操作します。

??? failure "ソフトボディどうしがすり抜ける"
    ソフトボディどうしの衝突は実装されていません。剛体を間に置くか衝突しなくてよい配置にします。

??? failure "`SoftBodyContactListener` で、相手の物体の位置を読むと値がおかしい"
    `OnSoftBodyContactAdded` では相手の物体は安定していません。位置・向き・速度は読みません。

??? failure "ソフトボディを `CreateAndAddBody` で作ろうとしている"
    ソフトボディは専用の `CreateAndAddSoftBody` で作ります。

## これだけ覚える

!!! abstract "まとめ"
    - [x] `SoftBodySharedSettings`（共有）と `SoftBodyCreationSettings` から、`CreateAndAddSoftBody` で作る
    - [x] 位置と速度は頂点の平均。向きは更新されず剛体全体の力・速度の操作は効かない
    - [x] 接触は `SoftBodyContactListener`。結果は `SoftBodyManifold` で読む
    - [x] キャラクターに付けるならスキニング拘束（`SkinVertices` を毎ステップ）
    - [x] ソフトボディどうしの衝突・浮力・拘束は未実装

## 参考資料

このページは公式ドキュメント「Architecture of Jolt Physics」の Soft Bodies の節（Soft Body Contact Listeners、Skinning Soft Bodies、Soft Body Work In Progress）を元に書いています。作成のコードは旧版のページの書き方を引き継いでおりコンパイルしていません。API リファレンスとサンプル（`SoftBodyTest`）は読んでいません。

- Jorrit Rouwé. *Architecture of Jolt Physics*. <https://jrouwe.github.io/JoltPhysics/>

## 関連ページ

- [Jolt Physics](index.md)
- [物体（Body）](bodies.md)
- [シミュレーションの 1 ステップ](simulation-step.md)
- [車両](vehicles.md)
