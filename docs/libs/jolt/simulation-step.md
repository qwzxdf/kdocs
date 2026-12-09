---
title: シミュレーションの 1 ステップ
tags:
  - 外部ライブラリ
  - 物理演算
---

# シミュレーションの 1 ステップ

`PhysicsSystem::Update` を 1 回呼ぶと、中では何が起きているのでしょうか。「箱が床にめり込む」「積み木が崩れる」「高速な弾が当たらない」といった不具合を直すとき、内部の流れを知っていると、どの設定を触ればよいかが分かります。`mNumVelocitySteps` を増やすと何が変わるのか、`collision_steps` は何を分けているのか、といった疑問にも答えが出ます。

このページは、Jolt の 1 ステップを、大づかみな流れ、ソルバーの考え方、ジョブごとの詳細の順に解説します。

!!! tip "ポイント"
    1 ステップは、重力の適用 → 衝突検出 → 速度の拘束を解く → 位置を進める → 連続衝突判定 → 位置の拘束を解く、の順です。ソルバーは、ウォームスタート付きの逐次インパルス法です。島（接触でつながった物体のかたまり）ごとに別のジョブで解くので、マルチスレッドで速くなります。

!!! info "このページを読む前に"
    - [世界の初期化と更新](system.md)（`Update` の引数と、固定タイムステップ）
    - [物体（Body）](bodies.md)（休止と島の考え方）
    - [衝突検出の詳細](collision.md)（ブロードフェーズとナローフェーズ）

## 大づかみな流れ

`PhysicsSystem::Update` の仕事は、`JobSystem` に渡されたジョブとして、複数の CPU コアで実行されます。ステップの流れは次のとおりです。

<svg class="fig flow" viewBox="0 0 980 140" role="img" aria-label="1 ステップの流れ">
<defs><marker id="flst1" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">1 ステップの流れ（collision_steps が 1 のとき）</text>
<line x1="170" y1="76" x2="190" y2="76" stroke="currentColor" stroke-width="2" marker-end="url(#flst1)"/>
<line x1="352" y1="76" x2="372" y2="76" stroke="currentColor" stroke-width="2" marker-end="url(#flst1)"/>
<line x1="540" y1="76" x2="560" y2="76" stroke="currentColor" stroke-width="2" marker-end="url(#flst1)"/>
<line x1="722" y1="76" x2="742" y2="76" stroke="currentColor" stroke-width="2" marker-end="url(#flst1)"/>
<rect x="14" y="48" width="156" height="56" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="92" y="72" text-anchor="middle" style="font-weight:600">重力・島の構築</text>
<text x="92" y="92" text-anchor="middle" style="font-size:12px">Apply Gravity</text>
<rect x="190" y="48" width="162" height="56" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="271" y="72" text-anchor="middle" style="font-weight:600">衝突検出</text>
<text x="271" y="92" text-anchor="middle" style="font-size:12px">Find Collisions</text>
<rect x="372" y="48" width="168" height="56" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="456" y="72" text-anchor="middle" style="font-weight:600">速度の拘束を解く</text>
<text x="456" y="92" text-anchor="middle" style="font-size:12px">Solve Velocity</text>
<rect x="560" y="48" width="162" height="56" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/>
<text x="641" y="72" text-anchor="middle" style="font-weight:600">位置を進める・CCD</text>
<text x="641" y="92" text-anchor="middle" style="font-size:12px">Integrate / CCD</text>
<rect x="742" y="48" width="224" height="56" rx="9" fill="rgba(150,100,230,0.22)" stroke="#9664e6" stroke-width="2"/>
<text x="854" y="72" text-anchor="middle" style="font-weight:600">位置の拘束を解く・休止</text>
<text x="854" y="92" text-anchor="middle" style="font-size:12px">Solve Position</text>
</svg>

1 つのステップを、さらに複数の「衝突ステップ」に分けられます。60 Hz で `collision_steps` が 2 なら、1/120 秒で衝突検出と積分、さらに 1/120 秒で衝突検出と積分、の順に進みます。分割すると、物体が 1 回で進む距離が半分になるので、すり抜けや貫入が減ります。そのぶん計算は増えます。公式の資料では、60 Hz で衝突ステップ 1 回でも安定して動くとされています。

## ソルバーの考え方

Jolt の拘束ソルバーは、<strong>逐次インパルス法</strong>（Sequential Impulse）です。Erin Catto が GDC 2009 で発表した手法で、物体どうしの接触と、ヒンジなどの制約を、同じやり方で扱います。

考え方は次のとおりです。接触や制約は、「この方向の相対速度をゼロにする」「この方向には、相手に近づく速度を許さない」といった条件です。これらの条件を 1 つずつ順番に見て、満たすように、物体に小さな衝撃（インパルス）を与えます。1 つの条件を直すと、別の条件が崩れることがあるので、全体を何周もして、衝撃が十分に小さくなるまで繰り返します。

<strong>ウォームスタート</strong>は、前のステップで求めた衝撃を、最初の値として使う工夫です。積み木のように、毎ステップ同じような接触が続く場面では、前の答えがほぼそのまま使えるので、少ない反復で収束します。Jolt は、この前のステップの衝撃を、接触キャッシュに保存しています。

ソルバーには、速度を解く段階と、位置を解く段階があります。速度の段階で、めり込みを直す速度を作ります。しかし、速度だけで解くと、位置の誤差が少しずつ溜まります（ドリフト）。そのため、積分のあとに、位置を直接直す段階が加わります。

反復回数は、`PhysicsSettings` で決めます。速度の段階は `mNumVelocitySteps`、位置の段階は `mNumPositionSteps` です。増やすと積み木や長い鎖が安定しますが、計算も増えます。どちらも、衝撃が十分小さくなれば、上限に達する前に打ち切られます。

## ジョブごとの詳細

ここからは、1 ステップの中のジョブを、実行順に説明します。Jolt の資料では、各ジョブが位置や速度を読むのか書くのか、物体を起こすのか寝かせるのかが、図で整理されています。同じデータを、同時に読み書きするジョブはありません。

### 1. ブロードフェーズの準備と、ステップ リスナー

<strong>Broad Phase Update Prepare</strong> は、前のステップで広がった AABB を締め直すために、新しい木を、古い木を使い続けたまま作ります。作った木は、ステップの終わりの <strong>Broad Phase Update Finalize</strong> で入れ替えられます。古い木は、次の `Update` の最初に捨てられるので、その間もブロードフェーズへの問い合わせは使えます。

`PhysicsSystem::AddStepListener` で登録した `PhysicsStepListener` は、ステップごとに 1 回、`OnStep` が呼ばれます。ラグドールの物体に速度を設定するといった処理に使います。

### 2. 重力と島

<strong>Apply Gravity</strong> は、複数のジョブが、起きている物体の一部ずつを受け持って、重力と減衰を、線形速度と角速度に適用します。

<strong>Determine Active Constraints</strong> は、接触以外の制約（ヒンジなど）について、つないでいる物体が起きていれば、その制約を有効にします。

<strong>Build Islands from Constraints</strong> は、物体と制約を島に振り分けます。島は、ステップのたびに最初から作り直します。物体の追加と削除が同時に起こり得るためです。ロックを使わず、制約の数に対して O(N) の時間で終わります。起きている物体と寝ている物体をつなぐ制約があると、寝ている物体は、ここで起こされます。

### 3. 衝突検出

<strong>Find Collisions</strong> が、ブロードフェーズとナローフェーズを実行します。起きている物体の数に応じて、複数のジョブが起動して、それぞれが一部の物体を、ブロードフェーズで衝突相手の候補と突き合わせます。見つかった組は、ロックなしのキューに入ります。キューが満杯になると、その場で処理されて、空いているコアがあればジョブが追加されます。

起きている物体がなくなったら、ナローフェーズに進み、接触拘束を作ります。接触の途中で、寝ていた物体が起こされると、その物体も処理し直します。このジョブは、Apply Gravity を待ちます。弾性衝突の計算に、速度が要るからです。

接触点は、GJK と EPA で求めます。点ごとに面があり、2 つの面を切り抜いて接触マニフォールド（点、線、多角形）を作ります。法線の似たマニフォールドは、`PhysicsSystem::ProcessBodyPair::ReductionCollideShapeCollector` でまとめます。そのあとで `ContactConstraintManager` が、接触拘束と、そのヤコビアン、有効質量を作ります。

接触キャッシュには、前のステップの接触を持つ読み取り用と、新しい組を書き込む書き込み用があります。前のステップから続いている接触は、読み取り用から書き込み用へコピーされます。これもロックを使いません。

### 4. 速度の拘束を解く

<strong>Setup Velocity Constraints</strong> は、接触以外の拘束について、ヤコビアンと有効質量を計算します。<strong>Finalize Islands</strong> は、島の構築を完了します。以降は、島ごとに別々にシミュレーションされます。起きている物体の数に対して O(N) です。

<strong>Solve Velocity Constraints</strong> は、複数のジョブが、まだ処理していない島を 1 つずつ取って解きます。接触キャッシュの衝撃でウォームスタートして、接触と接触以外の拘束を、衝撃が小さくなるか `mNumVelocitySteps` に達するまで反復します。求めた衝撃は、次のステップのために保存します。

1 つの島が巨大（拘束と接触の合計が `LargeIslandSplitter::cLargeIslandTreshold` を超える）だと、そのジョブだけが長くかかって、ほかのコアが遊んでしまいます。そこで `LargeIslandSplitter` が、島を「グループ」に分けます。Chen らの 2010 年の論文を元にした貪欲な分け方で、同じグループの中には、同じ物体を共有する拘束がありません。そのため、グループの中の拘束は、安全に並列に解けます。グループの境目で、コアは同期します。グループが多くなりすぎるときは、残りを、最後の 1 つの、単一スレッドのグループにまとめます。

### 5. 積分と連続衝突判定

<strong>Pre Integrate</strong> は、CCD 用のバッファを準備します。

<strong>Integrate & Clamp Velocities</strong> が、速度を積分して、位置を更新します。そのときに、最大速度で速度を制限します。モーション クオリティが `LinearCast` の物体は、移動量が、形の内側の半径（`Shape::GetInnerRadius`）に応じたしきい値を超えると、CCD の対象になります。

<strong>Post Integrate</strong> は、<strong>Find CCD Contacts</strong> のジョブを必要なぶんだけ作ります。CCD の対象がなければ、すぐに次へ進みます。Find CCD Contacts は、対象の物体ごとに線形キャストを行い、最初の衝突を探します。物体が完全に詰まらないよう、内側の半径の一部だけは、必ず動けるようにします。<strong>Resolve CCD Contacts</strong> は、その結果を位置と速度に反映します。衝突した物体は、時間を盗まれて、速度から計算した距離より短くしか動きません。

### 6. 後始末と位置の拘束

<strong>Finalize Contact Cache, Contact Removed Callbacks</strong> は、読み取り用と書き込み用の接触キャッシュを入れ替えます。前のステップにあって今回なくなった接触を見つけて、`ContactListener` の `OnContactRemoved` を呼びます。

<strong>Solve Position Constraints, Update Bodies Broad Phase</strong> は、島ごとに、位置ベースのソルバーで、速度の段階で残ったドリフトを直します。補正が十分小さくなるか `mNumPositionSteps` に達するまで反復します。大きな島の分割は、速度の段階のものを再利用します。そのあとで、新しい位置と AABB を、ブロードフェーズに通知します。休止の判定も、ここで行います。

### 7. ソフトボディ

起きているソフトボディがあるときだけ、剛体のあとに、4 つのジョブが走ります。<strong>Soft Body Prepare</strong> が、ジョブと、並べ替えた作業情報（`SoftBodyUpdateContext`）を準備します。<strong>Soft Body Collide</strong> が、ソフトボディの境界箱と交わる剛体を、ブロードフェーズで探します。<strong>Soft Body Simulate</strong> が、頂点を剛体と衝突させ、XPBD（位置ベースの拘束解法）で動かします。<strong>Soft Body Finalize</strong> が、剛体の速度の変化を書き戻して、位置と速度を更新します。くわしくは[ソフトボディ](softbody.md)で説明します。

## 設定を触るときの指針

不具合と、触る場所の対応です。ここに書いたのは、上の仕組みから導けることで、公式資料が「こうせよ」と述べている推奨ではありません。

- 箱の山が崩れる、鎖がびよびよ伸びる: `mNumVelocitySteps` と `mNumPositionSteps` を増やすと、収束が良くなります。まず値を 1〜2 増やして、効果と処理時間を計ります
- 高速な物体が壁をすり抜ける: そのステップの移動量が大きすぎます。`LinearCast` か、`collision_steps` を増やします
- 処理時間が、巨大な 1 つの島に引きずられる: 島が大きいと、分割しても最後は単一スレッドのグループが残ります。物体どうしの接触を減らす（積み上げる数を減らす）か、レイヤーで衝突を減らします
- ステップ リスナーで物体の追加や削除をするとおかしくなる: ステップ リスナーは物理のジョブの中で呼ばれます。読み書きはできても、追加と削除はできません

## これだけ覚える

!!! abstract "まとめ"
    - [x] 1 ステップは、重力 → 衝突検出 → 速度の拘束 → 積分と CCD → 位置の拘束、の順
    - [x] ソルバーは、ウォームスタート付きの逐次インパルス法。島ごとに並列で解く
    - [x] 反復回数は `mNumVelocitySteps` と `mNumPositionSteps`。増やすと安定するが、重くなる
    - [x] 巨大な島は `LargeIslandSplitter` が分けるが、最後は単一スレッドのグループが残る
    - [x] コールバックは物理のジョブの中で呼ばれるので、物体の追加・削除はしない

## 参考資料

このページは、公式ドキュメント「Architecture of Jolt Physics」の The Simulation Step と The Simulation Step in Detail の節を元に書いています。ジョブの依存関係を表す図は、資料の画像で、ここでは読んでいません（本文の記述だけを使っています）。`mNumVelocitySteps` などの既定値は、読んだ範囲に書かれていないため、載せていません。

- Jorrit Rouwé. *Architecture of Jolt Physics*. <https://jrouwe.github.io/JoltPhysics/>
- Erin Catto. GDC 2009 の発表（逐次インパルス法）。Architecture ドキュメントが出典として挙げているもので、題名は確かめていません

## 関連ページ

- [Jolt Physics](index.md)
- [世界の初期化と更新](system.md)
- [衝突検出の詳細](collision.md)
- [ソフトボディ](softbody.md)
- [物体（Body）](bodies.md)
