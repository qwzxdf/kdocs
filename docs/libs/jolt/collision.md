---
title: 衝突検出の詳細
tags:
  - 外部ライブラリ
  - 物理演算
---

# 衝突検出の詳細

物体が 1 万個あるとき、すべての組み合わせ（約 5000 万組）を毎フレーム調べるのは無理です。Jolt は、まず「ぶつかりそうな組」を安く絞り込み、残った組だけを細かく調べます。さらに、レイヤーやフィルターで、調べなくてよい組を早い段階で捨てます。このページは、その仕組みを順にたどります。ブロードフェーズとナローフェーズ、フィルターの順番、見た目用と判定用で形を分ける方法、高速な物体のすり抜けを防ぐ連続衝突判定（CCD）、メッシュの継ぎ目で引っかかる「ゴースト衝突」の対策です。

!!! tip "ポイント"
    衝突は、ブロードフェーズ（AABB で絞る）→ ナローフェーズ（GJK と EPA で正確に調べる）の 2 段階です。フィルターはできるだけ早い段階で効かせるほど安くなります。すり抜けは `LinearCast`、メッシュの継ぎ目の引っかかりは `mActiveEdgeCosThresholdAngle` と `mEnhancedInternalEdgeRemoval` で対処します。

!!! info "このページを読む前に"
    - [レイヤー](layers.md)（`ObjectLayer` と `BroadPhaseLayer` の作り方）
    - [物体（Body）](bodies.md)（物体の作成とモーション クオリティ）
    - [クエリ（レイキャストなど）](queries.md)（レイキャストと形状キャストの使い方）

## 衝突の問い合わせの入口

Jolt には、衝突を調べる入口が対象の大きさ別に 4 つあります。

- `BroadPhaseQuery`（`PhysicsSystem::GetBroadPhaseQuery`）: AABB だけの粗い問い合わせです。形は見ません
- `NarrowPhaseQuery`（`PhysicsSystem::GetNarrowPhaseQuery`）: 世界全体に対する、形まで見る問い合わせです
- `TransformedShape`（`Body::GetTransformedShape`）: 1 つの物体に対する問い合わせです
- `Shape` のメソッドと `CollisionDispatch`: 1 つの形に対する問い合わせです。たとえば `Shape::CastRay` です

調べる内容は 4 種類あります。レイキャスト（`CastRay`）、静止した形との衝突（`CollideShape`）、形を動かしながらの衝突（`CastShape`）、点が入っているか（`CollidePoint`）です。レイキャストは 4 つの入口すべてに、`CastShape` は `NarrowPhaseQuery` と `TransformedShape` と `CollisionDispatch` に、`CollidePoint` は 4 つすべてにあります。使い方は[クエリ](queries.md)で解説しています。

三角形メッシュへのレイキャストには、落とし穴があります。2 つの三角形が共有している辺にぴったり沿ったレイは、丸め誤差で外れることがあります。外れては困る場合は、小さな球などを `NarrowPhaseQuery::CastShape` で飛ばすか、原点を少しずらしたレイを何本か飛ばして、いちばん近い当たりを採用します。

## ブロードフェーズ：AABB で絞る

世界に追加した物体は、AABB（軸に平行な箱）としてブロードフェーズの木に入ります。Jolt の木は<strong>四分木</strong>（クアッドツリー）で、1 つのノードが 4 つの子を持ちます。4 つにしているのは、SIMD（1 命令で 4 つの値を同時に計算する CPU の機能）の幅に合わせるためで、4 つの子との重なり判定を 1 回で済ませられます。子の AABB どうしは重なってもかまいませんが、重なりが少ないほど検索は速くなります。葉には最大 4 つの形が入り、それより多くなるとノードが分割されます。

物体が動いたときの更新は、ロックを取らずに行われます。動いた物体の AABB を、根から葉までのノードで広げます。広がったノードには印が付いていて、次のステップの間にバックグラウンドで「ぴったりした」木が作り直され、ステップが終わるまでに差し替えられます。この木の更新の間は、物体の追加と削除はできません。

木は、`BroadPhaseLayer` ごとに別々に持ちます。標準的な構成では、最低 2 つ作ります。ほとんど動かない静的な物体のための木と、毎フレーム動く物体のための木です。静的な木は更新がほとんど起きず、物体の数が多くても検索が速くなります。ただし、レイヤーごとにオーバーヘッドがあるので、数は少なくします。

ブロードフェーズへの問い合わせの結果は、`BodyID` の一覧です。形は調べていないので、「AABB が重なっている」だけで、実際に当たっているとは限りません。

## ナローフェーズ：形を正確に調べる

ブロードフェーズで残った組は、ナローフェーズで形どうしを調べます。凸な形どうしの距離と接触は、GJK（Gilbert–Johnson–Keerthi 法）と EPA（Expanding Polytope Algorithm）で計算します。GJK は 2 つの凸な形が離れているときの最短距離を、EPA はめり込んでいるときの貫入の深さと方向を求めます。

見つかった接触点は、それぞれ「面」を持ちます。2 つの面を切り抜き（クリップ）して、接触の形（点・線・多角形）である接触マニフォールドを作ります。法線の似たマニフォールドは、1 つにまとめられます。

`NarrowPhaseQuery` は、まずブロードフェーズに問い合わせて、物体を一瞬ロックし、`TransformedShape`（位置・向き・参照カウントされた形・物体 ID のスナップショット）を作ります。スナップショットは破棄するまで有効なので、ロックは短くて済みます。ナビメッシュの生成のように、長い時間をかけて領域内の形を処理するジョブでは、`NarrowPhaseQuery::CollectTransformedShapes` で形をまとめて取り出しておくと、その後はロックなしで処理できます。

## フィルターの順番

フィルターは、`PhysicsSystem` で設定するものと、クエリのときに渡すものがあります。衝突の判定は、次の順に進みます。前の段階で捨てるほど安くなります。

<svg class="fig flow" viewBox="0 0 960 150" role="img" aria-label="衝突フィルターの順番：左ほど安く、右ほど高い">
<defs><marker id="flcol1" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">衝突フィルターの順番：左ほど安く、右ほど高い</text>
<line x1="150" y1="80" x2="172" y2="80" stroke="currentColor" stroke-width="2" marker-end="url(#flcol1)"/>
<line x1="318" y1="80" x2="340" y2="80" stroke="currentColor" stroke-width="2" marker-end="url(#flcol1)"/>
<line x1="486" y1="80" x2="508" y2="80" stroke="currentColor" stroke-width="2" marker-end="url(#flcol1)"/>
<line x1="654" y1="80" x2="676" y2="80" stroke="currentColor" stroke-width="2" marker-end="url(#flcol1)"/>
<line x1="822" y1="80" x2="844" y2="80" stroke="currentColor" stroke-width="2" marker-end="url(#flcol1)"/>
<rect x="14" y="50" width="136" height="60" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="82" y="72" text-anchor="middle" style="font-weight:600">1 ブロードフェーズ</text>
<text x="82" y="94" text-anchor="middle" style="font-size:12px">ObjectVsBroadPhase</text>
<rect x="172" y="50" width="146" height="60" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="245" y="72" text-anchor="middle" style="font-weight:600">2 オブジェクト層</text>
<text x="245" y="94" text-anchor="middle" style="font-size:12px">ObjectLayerPairFilter</text>
<rect x="340" y="50" width="146" height="60" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="413" y="72" text-anchor="middle" style="font-weight:600">3 グループ</text>
<text x="413" y="94" text-anchor="middle" style="font-size:12px">GroupFilter / BodyFilter</text>
<rect x="508" y="50" width="146" height="60" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="581" y="72" text-anchor="middle" style="font-weight:600">4 部分形状</text>
<text x="581" y="94" text-anchor="middle" style="font-size:12px">ShapeFilter</text>
<rect x="676" y="50" width="146" height="60" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="749" y="72" text-anchor="middle" style="font-weight:600">5 接触リスナー</text>
<text x="749" y="94" text-anchor="middle" style="font-size:12px">OnContactValidate</text>
</svg>

1 番目は、`ObjectVsBroadPhaseLayerFilter` です。物体のオブジェクト レイヤーが、そのブロードフェーズ レイヤーの木と衝突するかを、木ごと丸ごと判定します。木に入る前に切れるので、最も安く済みます。

2 番目は、オブジェクト レイヤーの判定です。シミュレーションでは `ObjectLayerPairFilter` が使われます。クエリでは `ObjectLayerFilter` を渡しますが、渡さなければ `DefaultObjectLayerFilter` が使われて、これは `ObjectLayerPairFilter` をそのまま呼びます。つまり、特別な指定をしなければ、クエリの結果とシミュレーションの結果が一致します。

3 番目は、シミュレーションでは `GroupFilter`、クエリでは `BodyFilter` です。AABB が重なった組に対して呼ばれます。ラグドールの自己衝突の除外には、`GroupFilterTable` が使えます。

4 番目は、複合形状（コンパウンド）の子を個別に除外する `ShapeFilter`（クエリ用）と `SimShapeFilter`（シミュレーション用）です。`SimShapeFilter` は `PhysicsSystem::SetSimShapeFilter` で設定します。

5 番目は、`ContactListener` の `OnContactValidate` です。接触を捨てられますが、すべてのフィルターの最後で、いちばん高くつきます。

`ShouldCollide(A, B)` と `ShouldCollide(B, A)` は、必ず同じ結果にします。違うと、AB の順で呼ばれるか BA の順で呼ばれるかで結果が変わります。

## 見た目用と判定用で形を分ける（LOD）

ひとつの物体は、ひとつのレイヤーにしか属しません。そのため、シミュレーションには簡単な形を使い、弾の命中判定には細かい形を使いたいときは、2 つの物体を作ります。

低詳細の物体は、動的な物体で、通常のレイヤー（たとえば `MOVING`）に入れます。高詳細の物体は、キネマティックにします。ほかの動的な物体と相互作用しないなら静的でも構いません。レイヤーは、弾用のレイヤー（たとえば `BULLET`）にして、通常のシミュレーションとは衝突しない設定にします。

`PhysicsSystem::Update` のあとで、動的な物体を順に見て、高詳細の物体の位置を追従させます。キネマティックなら `BodyInterface::MoveKinematic`、静的なら `BodyInterface::SetPositionAndRotation` です。

もう 1 つの方法は、2 つの形を 1 つの `StaticCompoundShape` にまとめることです。そのうえで、`SetSimShapeFilter` で高詳細の形をシミュレーションから隠し、クエリの `ShapeFilter` で低詳細の形を隠します。どちらの形かは `Shape::GetUserData` で見分けます。

## 連続衝突判定（CCD）

物理のステップは、一定時間ごとに物体を動かして、その位置での衝突を調べます。弾のように速くて小さい物体は、1 ステップで壁の厚さより遠くへ進むと、壁の手前から壁の向こうへ一気に移ってしまい、衝突が見つかりません。これが<strong>すり抜け</strong>（トンネリング）です。

対策は、物体ごとのモーション クオリティ（`EMotionQuality`）です。既定の `Discrete` はすり抜けを防ぎません。`LinearCast` は、通常のステップのあとで、動いた経路に沿って形状キャストを行い、取りこぼした衝突を探します。当たったら、物体を衝突した位置まで戻して、次のステップまでそこにとどめます。

```cpp
settings.mMotionQuality = EMotionQuality::LinearCast;   // 高速な小さい物体だけに使う
```

この方式は、物体の時間を「盗む」ことになります。そのステップで本来進むはずだった距離より短く進むので、物体は 1 ステップだけ遅く見えて、次のステップで再び加速します。時間を巻き戻して再計算する方式は、高くつきすぎるので採用されていません。

`LinearCast` にも限界があります。長くて細い物体が速く回転しているときは、すり抜けが残ります。回転を先に適用してから形状キャストをするので、回転の途中で物体を横切った場合を見逃します。また、キャストのコストがかかるので、すべての物体に付けず、弾や高速な投射物など、必要なものだけに使います。

CCD が必要かどうかは、1 ステップの移動量が、形の内側の半径（`Shape::GetInnerRadius`）のしきい値を超えるかで判断されます。内側の半径は、形の内側にすっぽり収まる球の半径の目安です（資料に定義の記述はなく、名前からの説明です）。CCD の探索では、少なくとも内側の半径の一部だけは必ず動けるようにしていて、物体が完全に詰まって動けなくなるのを避けています。

## ゴースト衝突

床を、同じ高さの箱 2 つ、または三角形 2 つで作ったとします。その上を物体が滑るとき、2 つの継ぎ目の辺に物体の角が当たって、ガクッと止まったり、跳ねたりすることがあります。これが<strong>ゴースト衝突</strong>です。見た目は平らなのに、見えない出っ張りに引っかかったように見えるので、この名前がついています。

原因は、継ぎ目の辺での接触の法線です。平らな面の中なら、法線は面の法線と同じ（上向き）です。辺に当たったときは、法線が 2 つの面の中間の向きになることがあり、それが物体の動きを妨げます。

`MeshShape` と `HeightFieldShape` は、作るときに各辺を、<strong>有効な辺</strong>（凸で、角度がしきい値より急）と<strong>無効な辺</strong>（凹か、ほぼ平ら）に分類します。無効な辺で当たったときは、法線を面の法線にするので、ゴースト衝突は起きません。

しきい値は、`MeshShapeSettings::mActiveEdgeCosThresholdAngle` と `HeightFieldShapeSettings::mActiveEdgeCosThresholdAngle` で変えます。名前のとおり、角度のコサインを指定します。既定は 5 度に相当する値です。大きくすると、ゴースト衝突は減りますが、正面から壁に当たったときなどに、おかしな挙動が出ることがあります。

もっと確実にしたいときは、`BodyCreationSettings::mEnhancedInternalEdgeRemoval = true` にします。実行時の追加の検査で、内部の辺を取り除きます。ただし、次の条件を満たす必要があります。

- 継ぎ目の辺が、頂点まで正確に一致していること。大きさの違う箱を並べたときや、T 字の接合の三角形では、ゴースト衝突が残ります
- 継ぎ目の辺が、同じ形（Shape）の中にあること。複数の箱を並べるときは、別々の物体にせず、1 つの `StaticCompoundShape` にまとめます

自分でナローフェーズの判定を書く場合は、`InternalEdgeRemovingCollector` を使います。

## よくあるミス

??? failure "弾が薄い壁をすり抜ける"
    既定の `Discrete` はすり抜けを防ぎません。弾の物体だけ `mMotionQuality = EMotionQuality::LinearCast` にします。それでも細長い物体が高速で回るとすり抜けるので、その場合は形を変えるか、ステップを細かくします。

??? failure "床の継ぎ目で、物体が引っかかる・跳ねる"
    ゴースト衝突です。床を 1 つの `MeshShape` にして、`mActiveEdgeCosThresholdAngle` を調整するか、`mEnhancedInternalEdgeRemoval` を使います。箱を並べているなら、1 つの `StaticCompoundShape` にまとめます。

??? failure "メッシュの辺に沿ったレイキャストが外れる"
    共有の辺では、丸め誤差で 2 つの三角形のどちらにも当たらないことがあります。小さな球の `CastShape` に置き換えるか、少しずらしたレイを複数本飛ばします。

??? failure "接触リスナーで接触を捨てているのに、遅い"
    `OnContactValidate` はフィルターの最後で、最も高い段階です。その前の、レイヤーやグループ フィルターで除外します。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 衝突は、ブロードフェーズ（AABB の四分木）→ ナローフェーズ（GJK と EPA）の 2 段階
    - [x] フィルターは、ブロードフェーズ レイヤー → オブジェクト レイヤー → グループ → 部分形状 → 接触リスナーの順。前で捨てるほど安い
    - [x] 見た目と判定で形を分けたいときは、2 つの物体を作って追従させる
    - [x] すり抜けは `LinearCast`。ただし時間を盗むので、必要な物体だけに使う
    - [x] 継ぎ目のゴースト衝突は、有効な辺のしきい値と `mEnhancedInternalEdgeRemoval` で対処する

## 参考資料

このページは、公式ドキュメント「Architecture of Jolt Physics」の Collision Detection の節（Broad Phase、Narrow Phase、Collision Filtering、Level of Detail、Continuous Collision Detection、Ghost Collisions）と、Simulation Step in Detail の Find Collisions・Integrate の節を元に書いています。API リファレンスは読んでいません。`mActiveEdgeCosThresholdAngle` の具体的な既定値の式などは、使うバージョンのヘッダーで確認してください。

- Jorrit Rouwé. *Architecture of Jolt Physics*. <https://jrouwe.github.io/JoltPhysics/>

## 関連ページ

- [Jolt Physics](index.md)
- [レイヤー](layers.md)
- [クエリ（レイキャストなど）](queries.md)
- [物体（Body）](bodies.md)
- [形（Shape）](shapes.md)
- [シミュレーションの 1 ステップ](simulation-step.md)
