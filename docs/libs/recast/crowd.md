---
title: DetourCrowd：群衆と回避
tags:
  - 外部ライブラリ
  - AI
---

# DetourCrowd：群衆と回避

`findPath` で経路が求まってもそれはまだ「通る廊下」でしかありません。実際にキャラクターを動かすには廊下の曲がり角を先読みして向きを決め加速度に合わせて速度を変え、ほかのキャラクターとぶつからないよう避け壁際で止まらず滑らせるといった処理が要ります。しかも地形が変わって廊下が無効になれば、経路を引き直します。

DetourCrowd はこの「経路に沿った局所的な操舵」を引き受けるモジュールです。エージェントを追加して目的地を与えると、毎フレームの `update` で新しい位置と速度が得られます。

!!! tip "ポイント"
    エージェントの位置と速度は群衆（`dtCrowd`）に完全に預けます。毎フレーム自分で位置を上書きすると、群衆が動作しません。目的地は現在位置から 256 ポリゴン以内にします。遠い目的地は自分で中継点に分けます。公式の目安は群衆全体で 20〜30 体まで、25 体で 1 フレーム 0.5 ms です。1 つの群衆の中で使えるフィルターは種類ごとに 16 種類まで、回避の設定は 8 種類までです。

## 何を引き受けるのか

公式の説明では `dtNavMeshQuery` と `dtPathCorridor` が提供するのは、経路の計画と向かう先の点までです。速度を決めることほかのエージェントを避けて操舵することは、利用者側の仕事になります。それを引き受けるのが `dtCrowd` です。エージェントの設定（最大速度・加速度など）と局所的な目的地を与えると、毎回の更新でそのフレームの位置と速度が返されます。動きはナビメッシュの上に拘束されエージェント同士がぶつからないように操舵されます。

このため制限が 2 つあります。1 つ目は位置の制御を群衆に渡すことです。最大速度や加速度は更新できますが、毎フレームの位置や速度の上書きは群衆の仕事と衝突します。2 つ目は目的地が局所的な範囲に限られることです。公式の説明では目的地は現在位置から 256 ポリゴンより遠くしてはいけません。遠いと到達できないことがあります。遠くへ行きたければ自分で長距離の経路を計画して、中継点を目的地として渡します。

そのほか公式の説明は群衆の管理が比較的高価であることも挙げています。1 度に管理する数の上限は 20〜30 で、25 体で 1 フレーム 0.5 ms が出発点の目安です（古い環境の数字で、いまのマシンではもっと多く扱えます）。

## 作る

```cpp
dtCrowd* dtAllocCrowd();
bool init(const int maxAgents, const float maxAgentRadius, dtNavMesh* nav);
void dtFreeCrowd(dtCrowd* ptr);
```

`init` の `maxAgents` は同時に持てるエージェントの数（1 以上）で、固定のプールを確保します。`maxAgentRadius` は追加するエージェントの最大の半径（0 より大きい）です。ソースを読むと近傍のエージェントを探す格子の大きさとナビメッシュ上の位置を探すときの箱の大きさ（`x`・`z` が半径の 2 倍、`y` が 1.5 倍）がこの値から決まります。実際の半径より小さいと探索が足りなくなります。

内部では `init` が経路の問い合わせ用の `dtNavMeshQuery`（ノード数 512）、経路の依頼を並べる `dtPathQueue`（ノード数 4096）、回避の計算用のオブジェクト、近傍探索用の格子（`dtProximityGrid`）を作ります。1 つの群衆の経路の長さは最大 256 ポリゴンです。回避の設定 8 種類は既定値で埋められます（後述）。

```cpp
dtCrowd* crowd = dtAllocCrowd();
if (!crowd->init(25, 0.6f, nav)) { /* 失敗 */ }  // 25 体・最大の半径 0.6 [wu]
// ... update を毎フレーム呼ぶ ...
dtFreeCrowd(crowd);  // 破棄は、ナビメッシュより先に
```

## エージェントを足す・設定する

### dtCrowdAgentParams {#params}

```cpp
struct dtCrowdAgentParams {
  float radius;                  // 半径 [wu]。0 以上
  float height;                  // 高さ [wu]。0 より大きい
  float maxAcceleration;         // 最大の加速度 [wu/s^2]
  float maxSpeed;                // 最大の速さ [wu/s]
  float collisionQueryRange;     // 衝突を調べる距離 [wu]
  float pathOptimizationRange;   // 経路を最適化する距離 [wu]
  float separationWeight;        // 分離の強さ
  unsigned char updateFlags;     // 操舵の機能のビット
  unsigned char obstacleAvoidanceType;  // 回避の設定の番号（0〜7）
  unsigned char queryFilterType;        // フィルターの番号（0〜15）
  void* userData;                       // ゲーム側の任意のデータ
};
```

`radius` と `height` はエージェントの大きさです。近傍のエージェントを探すとき高さの差が、2 体の高さの平均を超えると、近傍に数えません（ソースの `getNeighbours`）。階の違う重なったエージェントを避けない仕組みです。

`maxSpeed` と `maxAcceleration` は速度の上限と速度の変化の上限です。実際の速度は、回避で決めた「望ましい速度」へ加速度の制限つきで近づきます。急に止まったり曲がったりしない、自然な動きの源です。

`collisionQueryRange` は衝突の対象を調べる距離です。対象はほかのエージェントとナビメッシュの境界です。公式の目安は `radius * 8` のような半径か最大速度に基づく値です。小さいと避ける判断が遅れ大きいと判断の対象が増えて重くなります。ソースを読むと境界のデータは位置がこの距離の 4 分の 1 動いたときだけ更新されます。分離の力の及ぶ距離もこの値です。

`pathOptimizationRange` は `DT_CROWD_OPTIMIZE_VIS` のときだけ使う近道を探す距離です。公式の目安は `radius * 30` です。

`separationWeight` はほかのエージェントから離れようとする強さです。大きいとお互いに距離を取るようになりますが、狭い場所での操舵が難しくなります（公式の説明）。

### updateFlags {#update-flags}

操舵の機能はビットで個別に選びます。

- `DT_CROWD_ANTICIPATE_TURNS`（1）: 曲がり角を先読みして、早めに曲がり始める。曲がり角の直前で急に向きを変える動きをなだらかにします。
- `DT_CROWD_OBSTACLE_AVOIDANCE`（2）: 速度のサンプリングによる障害物（近傍のエージェントと壁）の回避。切ると望ましい速度がそのまま使われます。
- `DT_CROWD_SEPARATION`（4）: 近くのエージェントから離れる力を望ましい速度に足します。
- `DT_CROWD_OPTIMIZE_VIS`（8）: 先の点が見通せるなら廊下を近道に直します（`optimizePathVisibility`）。
- `DT_CROWD_OPTIMIZE_TOPO`（16）: 廊下を局所的な範囲で探し直します（`optimizePathTopology`）。ソースを読むとこれは 0.5 秒ごとに 1 フレームあたり 1 体だけ行われます。

RecastDemo はすべてを組み合わせて使えるようにしています。ゲームではまず先読みと回避と分離を入れて、重さを見ながら残りを足すとよいでしょう。

### addAgent など

```cpp
int addAgent(const float* pos, const dtCrowdAgentParams* params);
void updateAgentParameters(const int idx, const dtCrowdAgentParams* params);
void removeAgent(const int idx);
```

`addAgent` は位置 `pos` にエージェントを足し、プールの中の番号を返します。空きがなければ -1 です。足したときの位置は `pos` の近くのナビメッシュ上の点（探索の箱の中の最寄り）に直されます。見つからなければエージェントは無効（`DT_CROWDAGENT_STATE_INVALID`）の状態で入ります。`updateAgentParameters` は設定を差し替えます（最大速度を変えるのに使う）。`removeAgent` はプールの枠を空きに戻します。番号は再利用されます。

状態は `getAgent(idx)` が返す `dtCrowdAgent` から読めます。主なメンバーは位置 `npos`、実際の速度 `vel`、望ましい速度 `dvel`、回避後の速度 `nvel`、状態 `state` です。`state` が `DT_CROWDAGENT_STATE_WALKING` なら普通のポリゴンの上、`DT_CROWDAGENT_STATE_OFFMESH` ならオフメッシュ接続の通過中、`INVALID` ならナビメッシュ上にいません。`partial` は経路が有効でも要求した位置まで届いていない（部分的な経路）ことを示します。

## 目的地を与える

```cpp
bool requestMoveTarget(const int idx, dtPolyRef ref, const float* pos);
bool requestMoveVelocity(const int idx, const float* vel);
bool resetMoveTarget(const int idx);
```

`requestMoveTarget` は目的地を位置 `pos` とそのポリゴン `ref` で依頼します。`ref` は `findNearestPoly` で求めます（0 は無効）。成功すると `true` を返し経路の探索は次の `update` 以降に非同期で進みます。そのため、依頼した直後には経路はまだありません。

`requestMoveVelocity` は目的地ではなく**速度**を直接指定します。ゲームパッドの入力でプレイヤーのキャラクターを動かしながら、回避や壁の拘束は群衆に任せたいときに使います。`resetMoveTarget` は依頼を取り消します。

エージェントの目的地の状態は `targetState` で読めます。`DT_CROWDAGENT_TARGET_NONE`（なし）、`FAILED`（失敗）、`VALID`（有効な経路がある）、`REQUESTING`（依頼中）、`WAITING_FOR_QUEUE`（探索の順番待ち）、`WAITING_FOR_PATH`（探索中）、`VELOCITY`（速度の指定）です。

## 毎フレームの更新

```cpp
void update(const float dt, dtCrowdAgentDebugInfo* debug);
```

`dt` は経過時間（秒、0 より大きい）で `debug` はデバッグ情報を受ける任意の引数です。ソースを読むと 1 回の `update` は次の順に進みます。

1. 経路の有効性を調べる。位置のポリゴンが無効なら最寄りへ直し、廊下の近く 10 ポリゴンが無効なら再計画を依頼する
2. 移動の依頼と経路の探索を進める。1 回の更新で最大 100 回の反復（`MAX_ITERS_PER_UPDATE`）まで
3. `DT_CROWD_OPTIMIZE_TOPO` の廊下の最適化（1 体まで）
4. 近傍探索用の格子に全エージェントを登録する
5. 各エージェントの近傍（ほかのエージェント最大 6 体、`DT_CROWDAGENT_MAX_NEIGHBOURS`）とナビメッシュの境界を調べる
6. 次の曲がり角（最大 4 個、`DT_CROWDAGENT_MAX_CORNERS`）を求める。オフメッシュ接続の手前なら接続の通過を始める
7. 操舵: 望ましい速度を計算し、終点が近いほど遅くする。分離の力を足す
8. 速度の計画: 回避で望ましい速度を安全な速度に直す
9. 加速度の制限つきで速度から位置を積分する
10. 衝突の解決。重なったエージェントを 4 回の反復で押し離す。重なりの 70 %（`COLLISION_RESOLVE_FACTOR`）ずつ
11. 位置をナビメッシュの表面に沿わせ（`moveAlongSurface`）、廊下を更新する
12. オフメッシュ接続の通過中のエージェントを動かす

2 の「依頼と探索」は経路の問い合わせをフレームをまたいで分けて進める仕組みです。1 回の更新で新しい探索の依頼は最大 8 体（`PATH_MAX_AGENTS`）まで受け付けられ探索自体も、スライスで少しずつ進みます。そのため、依頼から経路が得られるまでは数フレームかかります。

```cpp
// ゲームループ
crowd->update(dt, nullptr);                      // 1) 群衆を更新

for (int i = 0; i < crowd->getAgentCount(); ++i) {
  const dtCrowdAgent* ag = crowd->getAgent(i);
  if (!ag->active) continue;                     // 空きの枠
  // 2) 結果の位置と速度を、キャラクターに反映する
  character[i].position = {ag->npos[0], ag->npos[1], ag->npos[2]};
  character[i].velocity = {ag->vel[0], ag->vel[1], ag->vel[2]};
}
```

`getAgentCount` はプールの大きさ（`maxAgents`）を返します。有効なエージェントだけの数ではないので、`active` を確かめます。全部の有効なエージェントへのポインターが欲しいときは、`getActiveAgents` を使います。

### 速度の計算の中身

望ましい速度の計算はソースから読めます。向きは水平面（y を 0 にして）での単位ベクトルです。先読みがなければ最初の角へ向かいます。先読みが有効なら最初の角への方向 `dir0` から、2 番目の角への単位方向 `dir1` に `len0 * 0.5`（`len0` は最初の角までの距離）を掛けたものを引き、正規化します。角の手前で次の角へ向かって膨らむように曲がる向きです。速さは `maxSpeed` ですが終点まで半径の 2 倍（`slowDownRadius`）に近づくと距離に比例して遅くします。終点でぴたりと止まるための公式のコメントが「ちょっとした手抜き（hacky）」と書いている処理です。

分離の力は近傍のエージェントごとに、次の重みで、離れる向きの変位を足して平均します。

$$
w = w_{\text{sep}} \left( 1 - \left( \frac{d}{R} \right)^2 \right)
$$

$w$ は近傍の 1 体からの重み、$w_{\text{sep}}$ は `separationWeight`、$d$ はそのエージェントまでの距離、$R$ は `collisionQueryRange` です。$d = 0$ で $w = w_{\text{sep}}$ と最大になり、$d = R$ で 0 になります。範囲の外のエージェントは近傍に入りません。たとえば $R = 2$ なら、$d = 0.5$ で $1 - 0.0625 = 0.9375$ 倍、$d = 1$ で 0.75 倍、$d = 1.5$ で約 0.44 倍です。近いうちはほとんど弱まらず、範囲の端に近づくと急に弱まります。足した結果の速さは `maxSpeed` を超えないように切り詰められます。

## 障害物の回避 {#avoidance}

回避は「どの速度ならぶつからないか」をサンプリングで探します。候補の速度をいくつか試してそれぞれに点数（ペナルティ）を付けいちばん低いものを選びます。回避の設定は `dtObstacleAvoidanceParams` で群衆に 8 種類まで登録できエージェントの `obstacleAvoidanceType` で番号を選びます。

```cpp
dtObstacleAvoidanceParams params;
std::memcpy(&params, crowd->getObstacleAvoidanceParams(0), sizeof(params));  // 既定をコピー
params.velBias = 0.5f;
params.adaptiveDivs = 7;
params.adaptiveRings = 2;
params.adaptiveDepth = 3;
crowd->setObstacleAvoidanceParams(1, &params);  // 設定 1 番に登録（品質の違う設定を作る）
```

構造体のメンバーは `velBias`・`weightDesVel`・`weightCurVel`・`weightSide`・`weightToi`・`horizTime`・`gridSize`・`adaptiveDivs`・`adaptiveRings`・`adaptiveDepth` です。ソースの `init` が入れる既定値は `velBias` 0.4、`weightDesVel` 2.0、`weightCurVel` 0.75、`weightSide` 0.75、`weightToi` 2.5、`horizTime` 2.5、`gridSize` 33、`adaptiveDivs` 7、`adaptiveRings` 2、`adaptiveDepth` 5 です。

`weight...` の 4 つはペナルティの重みです。デバッグ用の構造体 `dtObstacleAvoidanceDebugData` が持つ 4 種類の内訳（`getSampleDesiredVelocityPenalty`・`CurrentVelocityPenalty`・`PreferredSidePenalty`・`CollisionTimePenalty`）と名前が対応します。つまり、望ましい速度からのずれ現在の速度からのずれ望ましい側（どちらにかわすか）からのずれ、衝突までの時間の短さの 4 つです。`horizTime` は衝突を予測する先の時間（秒）です。

### 点数の計算（processSample） {#penalty}

ここから先は `DetourObstacleAvoidance.cpp` の `processSample` を読んだ内容です。候補の速度 `vcand` 1 本ごとに、次の 4 つの点数を足して、合計が低い候補を選びます。`vmax` は最大速度、`dvel` は望ましい速度、`vel` は現在の速度です。

1. $\mathrm{vpen} = w_{\text{des}} \, \lVert \mathbf{v}_{\text{cand}} - \mathbf{v}_{\text{des}} \rVert / v_{\max}$（`weightDesVel * |vcand - dvel| / vmax`）。望ましい速度から離れるほど増えます。`vmax` で割るので、0 から 1 に近い範囲に収まります。
2. $\mathrm{vcpen} = w_{\text{cur}} \, \lVert \mathbf{v}_{\text{cand}} - \mathbf{v} \rVert / v_{\max}$（`weightCurVel * |vcand - vel| / vmax`）。現在の速度から急に変えるほど増えます。小さくすると鋭く向きを変え、大きくすると動きが滑らかになる代わりに、かわすのが遅れます。
3. $\mathrm{spen} = w_{\text{side}} \cdot \mathrm{side}$（`weightSide * side`）。どちら側にかわすかの偏りです。近傍のエージェントごとに `side` を足して、個数で割った平均を使います。どちらに避けるかを決める基準は、相手が自分の進行方向に対して左右のどちらにいるかです（`prepare` が、相手の位置の向き `dp` と、速度の差から、右回り・左回りの法線 `np` を決めます）。これにより、正面から来たエージェントが、全員が同じ側へ避ける傾向が出ます。
4. $\mathrm{tpen} = w_{\text{toi}} \cdot \dfrac{1}{0.1 + t_{\min} / T_h}$（`weightToi * (1 / (0.1 + tmin / horizTime))`）。`tmin` は、その速度で進んだときに最初にぶつかるまでの時間（Time of Impact、秒）です。`horizTime` に等しい（ぶつからない）なら `1 / 1.1` で小さく、`tmin` が 0 に近いほど 10 に近づきます。`0.1` を足しているのは、0 で割らないためです。

式の記号は、$w_{\text{des}}$・$w_{\text{cur}}$・$w_{\text{side}}$・$w_{\text{toi}}$ が重み（`weightDesVel`・`weightCurVel`・`weightSide`・`weightToi`）、$\mathbf{v}_{\text{cand}}$ が候補の速度、$\mathbf{v}_{\text{des}}$ が望ましい速度（`dvel`）、$\mathbf{v}$ が現在の速度（`vel`）、$v_{\max}$ が最大速度、$t_{\min}$ が最初にぶつかるまでの時間、$T_h$ が `horizTime` です。$\lVert\ \rVert$ はベクトルの長さです。

数字で追います。$v_{\max} = 3.5$ で、候補が望ましい速度から 1.0 離れていれば、1 番目は重みを除いて $1.0 \div 3.5 \approx 0.29$、2.0 離れていれば約 0.57 です。4 番目は $T_h = 1$（説明用の値）とすると、$t_{\min} = 1$（ぶつからない）で $1 \div 1.1 \approx 0.91$、$t_{\min} = 0.5$ で約 1.67、$t_{\min} = 0.25$ で約 2.86、$t_{\min} = 0$（今すぐぶつかる）で 10 です。ぶつかりそうな候補ほど点数が急に大きくなるので、望ましい速度から多少外れても、衝突する候補より選ばれます。

円（他のエージェント）との `tmin` は、相手の速度も考えます。RVO（Reciprocal Velocity Obstacles）の考え方で、お互いが半分ずつ避けると仮定して、相対速度を次の式として、

$$
\mathbf{v}_{\text{rel}} = 2 \, \mathbf{v}_{\text{cand}} - \mathbf{v} - \mathbf{v}_{\text{相手}}
$$

（$\mathbf{v}_{\text{相手}}$ は相手の `vel`）、`sweepCircleCircle` で円どうしが当たる時刻を求めます。すでに重なっているとき（`htmin < 0 < htmax`）は、`htmin = -htmin * 0.5` として、より強く避けます。壁の線分は `isectRaySeg` でレイとの交差の時刻を求め、`htmin *= 2` で壁へ向かう衝突を円より軽く評価します（壁際を進むときに避けすぎないためです）。線分から 0.01 以内にいる場合（`touch`）は、線分の法線と速度の内積で向きを調べ、壁に向かう速度は即座に衝突、離れる速度は無視します。

計算を減らす工夫もあります。それまでの最小の点数 `minPenalty` を超えることが `vpen + vcpen` と時間の閾値から分かったら、その候補の残りの計算を打ち切って `minPenalty` を返します。サンプルの数が多い割に軽いのは、この早期の打ち切りのおかげです。

### 候補の速度の作り方 {#sampling}

`sampleVelocityGrid` は、望ましい速度に `velBias` を掛けた点 `(dvel.x * velBias, dvel.z * velBias)` を中心にして、`gridSize` × `gridSize` の正方形の格子を作ります。格子の間隔は次の式です。

$$
c_s = \frac{2 \, v_{\max} (1 - b)}{n_g - 1}
$$

$c_s$ は格子の間隔（m/s）、$v_{\max}$ は `vmax`、$b$ は `velBias`、$n_g$ は `gridSize` です。格子の一辺の長さが $2 v_{\max} (1 - b)$ で、点が $n_g$ 個、すき間が $n_g - 1$ 個なので、一辺をすき間の数で割ります。たとえば `vmax = 3.5`、`velBias = 0.4`、`gridSize = 33` なら $c_s = 3.5 \times 2 \times 0.6 \div 32 = 0.13125$ で、33 × 33 = 1089 本が候補になります（半径 `vmax + cs/2` の円の外は除きます）。`velBias` が大きいほど、中心が望ましい速度に近づき、格子の範囲は狭くなります。

`sampleVelocityAdaptive` が、`dtCrowd` の使う方式です。まず、望ましい向きに合わせた同心円状のパターンを作ります。原点（速度 0）と、`adaptiveRings` 個の輪（半径は外から `1`、`(n-1)/n`、…）の上に、`adaptiveDivs` 個ずつ等間隔に点を置きます。輪ごとに 1 つ目の点の向きを、望ましい向きと、そこから半周期の半分だけ回した向きで交互に変えて、点が重ならないようにします。最大でも `32 * 4 + 1 = 129` 点です。

次に、中心を `(dvel * velBias)`、半径を $c_r = v_{\max} (1 - b)$（`cr = vmax * (1 - velBias)`）として、パターンの全点を評価します。いちばん点数が低い候補を次の中心にして、半径を半分にし、これを `adaptiveDepth` 回繰り返します。つまり、粗く探してから、よさそうな所の周りを 2 分の 1 の細かさで探し直します。評価回数は最大で `(adaptiveDivs * adaptiveRings + 1) * adaptiveDepth` です。既定値（7・2・5）なら `(14 + 1) * 5 = 75` 回で、格子（1089 回）より、1 桁以上軽くなります。戻り値は評価した候補の数です。

`dtObstacleAvoidanceDebugData` は、どちらの方式でも、サンプルごとの座標・大きさ・4 つの点数の内訳を記録します。`normalizeSamples` で各点数を 0 から 1 にそろえて、色で描くための入れ物です（RecastDemo の群衆のツールが使います）。`dtCrowd::update(dt, debug)` の `debug`（`dtCrowdAgentDebugInfo`）に、見たいエージェントの番号 `idx` と、このデータへのポインター `vod` を入れて渡すと、そのエージェントの回避の計算が記録されます。`getVelocitySampleCount` は、直前の `update` で評価した候補の数の合計です。デバッグ専用なので、製品のビルドでは渡しません（`nullptr` のままにします）。

サンプリングの方式は `gridSize`（格子状の候補）と `adaptiveDivs`・`adaptiveRings`・`adaptiveDepth`（適応型：円形に配置し、良い所の周りを細かく探し直す）の 2 通りがあります。ソースを読むと `dtCrowd::update` は適応型を使います（格子は使われない）。`adaptiveDivs` は最大 32（`DT_MAX_PATTERN_DIVS`）、`adaptiveRings` は最大 4（`DT_MAX_PATTERN_RINGS`）です。品質の高い設定はサンプル数が増えて重くなります。近いエージェントだけ高品質にして、遠くは低品質にするといった使い分けに設定の番号が使えます。

回避の対象は近傍のエージェント（円。位置・速度・半径）とナビメッシュの壁の線分です。壁の線分はエージェントの背後（向きの外側）にあるものを飛ばします。

## 廊下（dtPathCorridor） {#corridor}

各エージェントが持つ `dtPathCorridor` は現在位置から目的地までのポリゴンの列（廊下）と、位置・目的地を管理します。群衆とは別に単独でも使えます。[問い合わせ](query.md) の経路追従の手作業をまとめた形です。

`findCorners` は廊下をストリング プルした先の曲がり角（点）を返します。`movePosition` は位置を動かして廊下を更新します（内部で `moveAlongSurface` を使う）。`moveTargetPosition` は目的地を動かします。`optimizePathVisibility` は見通せる先の点があれば、廊下を近道に直します。`optimizePathTopology` は局所的な範囲を探し直します。`isValid` は先頭の数ポリゴンがまだ有効か（タイルの入れ替えで、無効になっていないか）を調べます。`reset`・`setCorridor` で位置と廊下を設定します。

`dtMergeCorridorStartMoved`・`dtMergeCorridorEndMoved`・`dtMergeCorridorStartShortcut` は廊下の先頭と終端が動いたとき通ったポリゴンを廊下に取り込む関数です。群衆を使わず自分で経路追従を書くときにも[問い合わせ](query.md) のコード例のように使えます。

## ほかの部品

ソースの `DetourCrowd.h` は次の部品を取り込んでいます。このページでは公開されているヘッダーの範囲で、役割だけを説明します。細部のコードは読んでいません。

`dtLocalBoundary` はエージェントの周りのナビメッシュの境界の線分をキャッシュします（衝突の対象を、毎フレーム探し直さないため）。位置が `collisionQueryRange` の 4 分の 1 以上動くかキャッシュが無効になったときに更新されます。`dtProximityGrid` は近傍のエージェントを探す空間の格子です。毎フレーム、全エージェントを登録し直します。`dtPathQueue` は経路の探索の依頼を並べるキューで、スライスの探索をフレームをまたいで進めます。1 つの経路の最大長は 256 ポリゴンです。

## ゲームでの使いどころ

多数の敵がプレイヤーに群がる場面や街の通行人に向きます。1 体ずつ自分で経路追従と回避を書くより `dtCrowd` に預けるほうが速くて、品質も安定します。プレイヤーのキャラクターは `requestMoveVelocity` で、入力の速度を渡せます。群衆の外に出したいキャラクター（アニメーション中の演出など）は、`removeAgent` で外します。

エージェントの種類（大きい敵・小さい敵、歩く・泳ぐ）は `radius` と `queryFilterType`（フィルターの番号）で分けます。フィルターは `getEditableFilter(i)` で番号ごとに設定します。1 つの群衆に最大 16 種類で、群衆ごとのナビメッシュは 1 つです。

## よくあるミス

??? failure "群衆に預けたキャラクターの位置を毎フレーム自分で上書きする"
    群衆の計算が毎フレーム壊れます。位置は群衆が決めます。ワープさせたいときは `removeAgent` と `addAgent` でやり直します。

??? failure "遠い目的地をそのまま `requestMoveTarget` に渡す"
    256 ポリゴンより遠いと到達できません。`findPath` で長距離の経路を求めて中継点を目的地として、順に渡します。

??? failure "`requestMoveTarget` の直後に経路があると思う"
    探索はフレームをまたぐ非同期です。`targetState` が `VALID` になるのを待ちます。

??? failure "`maxAgentRadius` を実際の最大の半径より小さくする"
    近傍探索の格子や位置探索の箱が、足りなくなります。最大の半径を渡します。

??? failure "`getAgentCount` を有効なエージェントの数だと思う"
    プールの大きさです。`active` を確かめるか `getActiveAgents` を使います。

??? failure "群衆をナビメッシュより後で破棄する"
    群衆は `dtNavMesh` とそのタイルのデータを参照しています。群衆を先に破棄します。タイルを入れ替えたあとの無効な廊下は、群衆が自動で再計画します。

## これだけ覚える

!!! abstract "まとめ"
    - [x] `dtCrowd` は経路に沿った操舵とエージェント同士の回避を引き受ける。位置と速度は群衆に預ける
    - [x] 目的地は現在位置から 256 ポリゴン以内。遠いなら中継点に分ける
    - [x] エージェントの設定は `dtCrowdAgentParams`。機能は `updateFlags` のビットで選ぶ
    - [x] 回避の設定は 8 種類、フィルターは 16 種類まで。番号で選ぶ
    - [x] `requestMoveTarget` は非同期。`update` を毎フレーム呼び `npos` と `vel` を読む

## 関連ページ

- [Recast & Detour](index.md)
- [Detour：経路を探す](query.md)
- [Detour：ナビメッシュと経路探索](navmesh.md)
- [タイル キャッシュと動く障害物](tilecache.md)
