---
title: FBX SDK のアニメーション
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX SDK のアニメーション

FBX SDK のアニメーションは「スタック」「レイヤー」「カーブ ノード」「カーブ」「キー」という 5 つのクラスが、入れ子とつなぎ合わせでできています。1 つのノードの位置をアニメーションさせるだけでもそのうちの 4 つを作ることになります。慣れないうちは遠回りに見えますが、歩きから走りへのブレンドのような複雑な合成のためにこの構造が必要なのです。

このページは 5 つのクラスの関係、アニメーションの作り方、取り出し方、ブレンド（レイヤーの合成）、評価の方法を公式のドキュメントに沿って説明します。

!!! tip "ポイント"
    シーンは複数の `FbxAnimStack`（クリップ）を持ちスタックは 1 つ以上の `FbxAnimLayer` を持ちます。レイヤーの中の `FbxAnimCurveNode` がプロパティと `FbxAnimCurve`（カーブ）をつなぎカーブはキー（`FbxAnimCurveKey`）の並びです。ある時刻の姿勢は `EvaluateLocalTransform(time)` や `EvaluateGlobalTransform(time)` で得ます。ゲームではツールで一定のレートに焼き込むのが定番です。

!!! info "このページを読む前に"
    - [FBX SDK のノードと変換](transforms.md)（ノードの変換と評価）
    - [FBX SDK のオブジェクトの仕組み](object-model.md)（プロパティと接続）

## 5 つのクラス

`FbxAnimStack` はアニメーション データの最上位の入れ物で、1 つ以上のレイヤーを持ちます。歩き走りのようなクリップがスタック 1 つ分です。アニメーションがないシーンにはスタックは要りません。

`FbxAnimLayer` はレイヤーです。スタックには最低 1 つの基本のレイヤーが必要です。ブレンドを使うなら複数のレイヤーを持ちます。レイヤーはカーブ ノードを持ちます。

`FbxAnimCurveNode` はカーブと FBX のプロパティをつなぐ接続点です。1 つのカーブ ノードは 1 つのオブジェクトの 1 つのプロパティにだけつなげます。位置（X・Y・Z）のように値が複数あるプロパティには、チャンネルを持つカーブ ノードが要ります。カーブ ノードを複数のレイヤーで共有すると、それらのレイヤーは同じ値を使います。レイヤーごとに別の値にしたいならレイヤーごとにカーブ ノードを作ります。

`FbxAnimCurve` は**ファンクション カーブ**（FCurve）とも呼ばれプロパティが時間でどう変わるかを定義します。1 つのカーブは複数のカーブ ノードにつなげられます。カーブは省略できるのでアニメーションしないプロパティには、カーブを作らずメモリを節約します。`FbxAnimCurveKey` はカーブのキー（キーフレーム）です。

2010 年版より前の SDK は別の構造（テイク ノード、テイク ノード コンテナ、テイク情報）を使っていました。古いコードを移行するときは公式の「新しいアニメーションのデータ構造への移行」のページが助けになります。

## アニメーションを作る

公式の例にならってカメラのノードの位置を 20 秒かけて X 方向に 500 動かします。

```cpp
FbxAnimStack* stack = FbxAnimStack::Create(scene, "My stack");        // クリップ
FbxAnimLayer* base_layer = FbxAnimLayer::Create(scene, "Base Layer"); // 基本のレイヤー（必須）
stack->AddMember(base_layer);                                         // スタックに入れる
```

次に、位置のプロパティのカーブを作ります。

```cpp
FbxAnimCurve* curve_x = camera_node->LclTranslation.GetCurve(
    base_layer, FBXSDK_CURVENODE_COMPONENT_X, true);                  // true: なければ作る。カーブ ノードも自動で作られる

FbxTime time;
curve_x->KeyModifyBegin();                                            // キーの編集を始める
time.SetSecondDouble(0.0);
int key = curve_x->KeyAdd(time);                                      // 0 秒のキー
curve_x->KeySet(key, time, 0.0f, FbxAnimCurveDef::eInterpolationLinear);     // 値 0、線形補間

time.SetSecondDouble(20.0);
key = curve_x->KeyAdd(time);                                          // 20 秒のキー
curve_x->KeySet(key, time, 500.0f, FbxAnimCurveDef::eInterpolationLinear);   // 値 500
curve_x->KeyModifyEnd();                                              // キーの編集を終える
```

`GetCurve()` の最後の引数を `true` にすると、カーブがなければ作ります。このとき、`LclTranslation` が `FbxDouble3` なので `double` のチャンネルを 3 つ持つカーブ ノードも自動で作られ、プロパティに接続されレイヤーのメンバーになります。

キーの編集は `KeyModifyBegin()` と `KeyModifyEnd()` で囲みます。`KeyAdd` は指定した時刻にキーを追加し、番号を返します。同じ時刻にすでにキーがあれば、新しくは足されません。追加したあと `KeySet` で値と補間の方法を設定します。補間は定数（`eInterpolationConstant`）、線形（`eInterpolationLinear`）、3 次（`eInterpolationCubic`）です。3 次のときは接線のモード（`eTangentAuto`、`eTangentUser`、`eTangentBreak`）が効きます。

公式のページのコードは変数の名前が途中で変わっていたり宣言が抜けていたりして、そのままではコンパイルできません。上のコードは名前をそろえて書き直したもので、コンパイルしていません。

## アニメーションを読む

読み込んだシーンから取り出すには上の階層を順に下ります。

```cpp
int num_stacks = scene->GetSrcObjectCount<FbxAnimStack>();
for (int s = 0; s < num_stacks; ++s) {
  FbxAnimStack* stack = scene->GetSrcObject<FbxAnimStack>(s);            // クリップを取る
  int num_layers = stack->GetMemberCount<FbxAnimLayer>();
  for (int l = 0; l < num_layers; ++l) {
    FbxAnimLayer* layer = stack->GetMember<FbxAnimLayer>(l);             // レイヤーを取る

    FbxAnimCurve* curve = node->LclTranslation.GetCurve(layer, FBXSDK_CURVENODE_COMPONENT_X);
    if (curve == nullptr) continue;                                      // アニメーションしていない
    for (int k = 0; k < curve->KeyGetCount(); ++k) {
      double t = curve->KeyGetTime(k).GetSecondDouble();                 // キーの時刻（秒）
      float v = curve->KeyGetValue(k);                                   // キーの値
    }
  }
}
```

プロパティのカーブは `GetCurve(layer, チャンネル)` で取ります。ノード属性のプロパティ、たとえばライトの色の赤成分なら `attr->Color.GetCurve<FbxAnimCurve>(layer, FBXSDK_CURVENODE_COLOR_RED)` です。カーブ ノードから直接読むこともできます。プロパティの `GetCurveNode(layer)` がアニメーションしていなければ `NULL` を返します。

`FbxAnimCurve` にはキーの数 `KeyGetCount()`、時刻 `KeyGetTime(i)`、値 `KeyGetValue(i)`、補間 `KeyGetInterpolation(i)`、左の傾き `KeyGetLeftDerivative(i)`、時間の範囲 `GetTimeInterval()`、時刻から値を求める `Evaluate(time)` があります。SDK の `ImportScene/DisplayAnimation.cxx` がより完全な例です。

### FbxTime

時刻は `FbxTime` で表されます。時・分・秒・フレーム・フィールドを扱えますが、「ある瞬間」を表すもので期間は `FbxTimeSpan` です。秒の `double` との変換は `SetSecondDouble()` と `GetSecondDouble()` です。フレームは `GetFrameCount(mode)` でフレーム レートのモード（`eFrames24`、`eFrames30`、`ePAL` の 25 など）を指定します。内部は 64 ビット整数です。

## ブレンド

ブレンドはある動きから別の動きへなめらかに移るための機能です。歩きから走りのように似た動きどうしで、うまくいきます。ブレンドには複数のレイヤーが要ります。歩きを Layer0（基本のレイヤー）に走りを Layer1 に入れる、といった具合です。

レイヤーはスタックに追加した順で評価されます（Layer0、Layer1、…）。各レイヤーは**重み**を持ちどのくらい影響するかを決めます。1 秒かけて歩きから走りに移るなら Layer0 の重みを 0.99 から 0.01 へ、Layer1 の重みを 0.01 から 0.99 へ変えます。

レイヤーの**ブレンド モード**は、下のレイヤーとどう合わせるかです。`Additive`（加算）は下のレイヤーにこのレイヤーの値を足します。両方が X の位置を動かすなら合計になります。`Override`（上書き）は下のレイヤーの値を置き換えます。下で 10、上で 15 なら結果は 15 です。`Override-Passthrough` は上書きと同じですがレイヤーの重みで不透明度が決まり下のレイヤーが重みに応じて透けます。関連する列挙体は `FbxAnimLayer::EBlendMode`、`ERotationAccumulationMode`、`EScaleAccumulationMode` です。

## 評価する

アニメーションの結果をある時刻で求めるには、ノードの関数が簡単です。

```cpp
FbxTime time;
time.SetSecondDouble(3.5);
FbxAMatrix local = node->EvaluateLocalTransform(time);        // その時刻の、ローカル変換
FbxAMatrix global = node->EvaluateGlobalTransform(time);      // その時刻の、ワールド変換
```

シーンの `FbxAnimEvaluator`（`scene->GetAnimationEvaluator()`）の `GetNodeGlobalTransform(node, time)` と `GetNodeLocalTransform(node, time)` は同じ結果です。カメラの位置のようなプロパティの値は `GetPropertyValue(property, time)` が、`FbxAnimCurveNode` に入れて返します。この場合のカーブ ノードは接続点ではなく、**値の入れ物**として使われています。マテリアルの色は `GetDiffuseColor()->EvaluateValue(time)` で求められます。

評価の結果の値は `FbxAnimCurveNode::GetChannelValue()` などで読みます。`fbxdatatypes.h` にアニメーションできるプロパティのデータ型の一覧があります。

## ゲームでの使いどころ

実行時に毎フレーム `EvaluateLocalTransform` を呼ぶのは、重いので避けます。ツール（ビルド時）で一定のレート（たとえば 30 FPS）で全ノードの姿勢をサンプリングして、ゲーム用の配列に焼き込みます（[ベイク](../../optimize/baking.md)）。

```cpp
struct Pose { Vector3 t; Quaternion r; Vector3 s; };

std::vector<std::vector<Pose>> BakeClip(FbxScene* scene, FbxAnimStack* stack,
                                        const std::vector<FbxNode*>& bones, double rate) {
  scene->SetCurrentAnimationStack(stack);                     // 評価の対象のクリップを選ぶ
  FbxTimeSpan span = stack->GetLocalTimeSpan();
  double start = span.GetStart().GetSecondDouble();
  double stop = span.GetStop().GetSecondDouble();

  std::vector<std::vector<Pose>> frames;
  for (double t = start; t <= stop; t += 1.0 / rate) {        // 浮動小数の累積誤差に注意。長いクリップでは整数で数える
    FbxTime time;
    time.SetSecondDouble(t);
    std::vector<Pose> frame;
    for (FbxNode* bone : bones) {
      FbxAMatrix m = bone->EvaluateLocalTransform(time);
      FbxVector4 tr = m.GetT(), s = m.GetS();
      FbxQuaternion q = m.GetQ();
      frame.push_back({Vector3((float)tr[0], (float)tr[1], (float)tr[2]),
                       Quaternion((float)q[0], (float)q[1], (float)q[2], (float)q[3]),
                       Vector3((float)s[0], (float)s[1], (float)s[2])});
    }
    frames.push_back(std::move(frame));
  }
  return frames;
}
```

このコードの `SetCurrentAnimationStack`・`EvaluateLocalTransform`・`GetT`・`GetQ`・`GetS` は、FBX SDK 2020 の API リファレンスで宣言を確認しました（[スキン・ポーズ・制約など](skin-pose-misc.md)に整理しました）。コンパイルしていません。

## よくあるミス

??? failure "基本のレイヤーを作らずスタックにカーブ ノードを置いて、アニメーションが読めない"
    スタックには最低 1 つのレイヤーが必要です。`AddMember` でレイヤーを入れます。

??? failure "カーブ ノードを複数のレイヤーで共有して、レイヤーごとの値が同じになる"
    レイヤーごとに値を変えたいならレイヤーごとにカーブ ノードを作ります。

??? failure "ブレンドで、重みの合計が 1 でなく動きが縮む伸びる"
    重みの合計の扱いはブレンド モードによります。公式の例は合計が 1 になる値で、重みを動かしています。

??? failure "実行時に毎フレーム FBX SDK でアニメーションを評価して重い"
    ツールで焼き込んでゲームには軽い形式を渡します。

## 関連ページ

- [FBX SDK（目次）](index.md)
- [FBX SDK のノードと変換](transforms.md)
- [データの取り出し方](reading.md)
- [ufbx のアニメーション](../ufbx/animation.md)
- [スキニングとアニメーション](../../3d/skinning-animation.md)

## 参考資料

- Autodesk「Animation」「Animation data structures」「Blending animation」「Extracting the animation data from a FBX file」「Evaluating the animation in a scene」「Animating a node」「Using the blend modes」（FBX SDK 2020 ドキュメント）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-Developer-Help/files/FBX_Developer_Help_animation_html.html>
- Autodesk「FbxAnimCurve Class Reference」「FbxTime Class Reference」（FBX SDK 2020 API リファレンス）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_anim_curve.html>

上のページと API リファレンスを読んで書きました。「Bypassing the Blend mode for specific data types」「Writing and using your own evaluator」「Storing animation in a vertex cache」「Migrating to the new data structures」は読んでおらず、解説していません。`FbxAnimCurveDef` の列挙体の定義の詳細も確認できていません。
