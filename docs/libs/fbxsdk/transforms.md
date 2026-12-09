---
title: FBX SDK のノードと変換
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX SDK のノードと変換

FBX SDK でモデルを読むとまず「位置が合わない」「向きがおかしい」「大きさが 100 倍になる」といった問題に当たります。原因はノードの変換の持ち方と座標系・単位の違いです。このページはノードの変換のデータ、全体の変換行列を求める関数、ピボットの焼き込み座標系・単位の変換を公式のドキュメントに沿って説明します。

!!! tip "ポイント"
    ノードのローカルな変換は `LclTranslation`・`LclRotation`・`LclScaling` の 3 つのプロパティで、親から見た値です。ワールドの変換行列は `EvaluateGlobalTransform()` で得ます（直接設定する API はありません）。メッシュのような中身だけを動かす変換が、ジオメトリ変換で子には伝わりません。座標系は `FbxAxisSystem::ConvertScene`、単位は `FbxSystemUnit::ConvertScene` で変換しますがどちらもメッシュの頂点の値は変えません。

!!! info "このページを読む前に"
    - [FBX SDK の基本](quickstart.md)（マネージャーとシーン）
    - [FBX SDK のオブジェクトの仕組み](object-model.md)（プロパティ）

## 変換のデータ

ノードは位置・回転・拡大縮小を親ノードから見た値として、プロパティで持っています。名前の `Lcl` は「ローカル」の略です。

```cpp
FbxDouble3 translation = node->LclTranslation.Get();         // 位置（親から見た）
FbxDouble3 rotation = node->LclRotation.Get();               // 回転（オイラー角、度）
FbxDouble3 scaling = node->LclScaling.Get();                 // 拡大縮小
```

どれも `FbxDouble3`（3 つの `double`）です。これらは「既定値」である時刻の本当の値は、既定値のほかにノードにかかっている制限（`FbxNode::GetLimits()`）、拘束（`FbxConstraint`）、現在のアニメーション スタックのカーブで決まります。

### 全体とローカルの行列

行列で欲しいときはノードかシーンのアニメーション評価器から得ます。

```cpp
FbxAMatrix& global = node->EvaluateGlobalTransform();        // ワールド変換（親の変換を含む）
FbxAMatrix& local = node->EvaluateLocalTransform();          // 親から見たローカル変換

FbxTime time;
time.SetSecondDouble(2.0);                                   // 2 秒の時点
FbxAMatrix& at2 = node->EvaluateGlobalTransform(time);       // アニメーションしているノードの 2 秒の姿勢
```

引数の時刻を省くと既定の（時刻 0 の）行列が返ります。公式の資料によるとこれらの関数は `scene->GetAnimationEvaluator()` が返す `FbxAnimEvaluator` の `GetNodeGlobalTransform` などと同じ結果です。注意として FBX SDK では**ノードのグローバルな変換行列を直接設定することはできません**。設定したいときはローカルのプロパティを変えます。

返り値の `FbxAMatrix` は `double` の 4×4 行列です。ゲームの `float` の行列へは要素ごとにコピーします（[データの取り出し方](reading.md)）。

### ジオメトリ変換

`GeometricTranslation`・`GeometricRotation`・`GeometricScaling` はノードの**中身（ノード属性）だけ**をずらす変換です。ノードのローカルな変換を計算したあとに属性に掛かります。子ノードには伝わりません。3ds Max のピボットの表現（オブジェクト オフセット）に対応する、と公式のページは説明しています。

ゲームのエンジンはこの仕組みを持たないことが多いので、メッシュを描くときはジオメトリ変換を含めたワールド行列を作る必要があります（ufbx の `geometry_to_world` に当たる）。

## 変換行列の計算式

公式のページ「Computing transformation matrices」は、FBX SDK と Maya の式を次のように示しています。

```
WorldTransform = ParentWorldTransform * T * Roff * Rp * Rpre * R * Rpost^-1 * Rp^-1 * Soff * Sp * S * Sp^-1
```

`T` が平行移動、`Roff` が回転のオフセット、`Rp` が回転のピボット、`Rpre` が事前回転、`R` が回転、`Rpost` が事後回転、`Soff` が拡大縮小のオフセット、`Sp` が拡大縮小のピボット、`S` が拡大縮小です。ベクトルは `V' = WorldTransform * V` で変換されます。効果としてはベクトルは先に拡大縮小され次に回転され最後に平行移動されます。`R` は回転の順序で変わります。既定の XYZ では `R = Rz * Ry * Rx` です。

3ds Max は別の式を使います。

```
WorldTransform = ParentWorldTransform * T * R * S * OT * OR * OS
```

`OT`・`OR`・`OS` がジオメトリ変換です。ジオメトリ変換は継承されないので、`ParentWorldTransform` には親の `OT`・`OR`・`OS` は含まれません。3ds Max 用の FBX のインポーターとエクスポーターは、この 2 つの式の違いを自動で変換します。

## ピボットを焼き込む

ピボット、事前回転・事後回転、オフセットを持つ FBX は扱いにくい形をしています。これらを標準の位置・回転・拡大縮小に焼き込む関数が、`FbxNode::ConvertPivotAnimationRecursive()` です。

手順は公式のページによると次のとおりです。

1. 元（source）と先（destination）の両方で、ピボットの処理を有効にします。
2. 先のピボット、オフセット、事前・事後回転をゼロにします。ゼロにしたものが焼き込まれます。先の値を元と同じにするとその値は焼かれずそのまま残ります。
3. 先の環境が対応していれば、回転の順序とジオメトリ変換を元と同じにします。対応していないならゼロにします。
4. クォータニオンの補間の設定を合わせます。
5. シーンのルートノードに対して、サンプリング レートを指定して呼びます。

```cpp
void SetupPivotBake(FbxNode* node) {
  FbxVector4 zero(0, 0, 0);

  node->SetPivotState(FbxNode::eSourcePivot, FbxNode::ePivotActive);        // 元側の処理を有効に
  node->SetPivotState(FbxNode::eDestinationPivot, FbxNode::ePivotActive);   // 先側の処理を有効に

  node->SetPostRotation(FbxNode::eDestinationPivot, zero);                  // 先の値をゼロにする = 焼き込む
  node->SetPreRotation(FbxNode::eDestinationPivot, zero);
  node->SetRotationOffset(FbxNode::eDestinationPivot, zero);
  node->SetScalingOffset(FbxNode::eDestinationPivot, zero);
  node->SetRotationPivot(FbxNode::eDestinationPivot, zero);
  node->SetScalingPivot(FbxNode::eDestinationPivot, zero);
}

// すべてのノードで SetupPivotBake を呼んだあとで、ルートから変換する
scene->GetRootNode()->ConvertPivotAnimationRecursive(FbxNode::eDestinationPivot, 30.0);   // 30 はサンプリング レート（例）
```

公式の例は回転の順序とジオメトリ変換も元から先へコピーしています。上のコードはその一部だけを示しています。このコードはコンパイルしていません。

ピボットの設定はすぐには反映されません。`ResetPivotSetAndConvertAnimation()` または `ConvertPivotAnimationRecursive()` を呼んだときにはじめて適用されます。パラメーターを変えるたびに行列とカーブを再計算しないための仕組みです。

## 座標系と単位の変換

FBX SDK のオブジェクトは**右手系・Y 上**の座標系で作られます。アプリケーションに合わせてシーンの座標系を変換できます。

```cpp
FbxAxisSystem target = FbxAxisSystem::eDirectX;               // 変換先の座標系
target.ConvertScene(scene);                                   // 事前回転とアニメーションを変える

const FbxSystemUnit::ConversionOptions options = {
    false,   // mConvertRrsNodes: eINHERIT_Rrs のノードの拡大縮小を変換しない
    true,    // mConvertLimits
    true,    // mConvertClusters
    true,    // mConvertLightIntensity
    true,    // mConvertPhotometricLProperties
    true     // mConvertCameraClipPlanes
};
FbxSystemUnit::m.ConvertScene(scene, options);                // センチメートルからメートルへ
```

`FbxAxisSystem::ConvertScene()` はノードの変換（事前回転）とアニメーションを変えます。`FbxSystemUnit::ConvertScene()` はノードの変換（拡大縮小）とアニメーションを変えます。**どちらも、メッシュの頂点の値は変えません**。すでに目的の座標系・単位なら何も起きません。

暗黙の単位はセンチメートルです。頂点が (0,0,0)、(1,0,0)、(1,1,0)、(0,1,0) の平面ですべての拡大縮小と単位の係数が 1 なら「1×1 cm の平面」です。書き出す側のアプリは単位を明示的に設定します。読む側は元の単位（`GetSystemUnit()`）を基準にします。

拡大縮小が変換後に合わないときは継承タイプが違うノード（`ETransformInheritType`、特に `eInherit_Rrs`）が原因のことがあります。それを避けるため上のコードのように `mConvertRrsNodes` を `false` にした変換のオプションを使います。

`FbxAxisSystem::ConvertScene()` は**回転するだけ**で、手の向きの変更（右手系から左手系への鏡映）はできません。公式の API リファレンスにそう書かれています。`FbxAxisSystem::eDirectX` は Y 上・左手系ですが回転だけで右手系のシーンを左手系にはできないので、手の向きの違いは自前で扱う必要があります（ルートに X や Z を反転する行列を掛け、面の巻き順を入れ替えるという方法が定番です。[座標系](../../gamemath/coordinate-systems.md)）。変換のあと必ず画面で確かめます。

定義済みの座標系は `eMayaZUp`、`eMayaYUp`、`eMax`（Z 上、右手系）、`eMotionBuilder`、`eOpenGL`（Y 上、右手系）、`eDirectX`（Y 上、左手系）、`eLightwave`（Y 上、左手系）です。

## 制限・拘束

ノードには位置・回転・拡大縮小の**制限**を付けられます（`GetTranslationLimits()` など `FbxLimits`）。ノードを別のオブジェクトに従わせる**拘束**は、`FbxConstraint` で表されます。どちらも、評価した変換の結果に反映されます。

## よくあるミス

??? failure "ワールド行列を `LclTranslation` などから自前で組み立てて、ピボットや事前回転が抜ける"
    `EvaluateGlobalTransform()` を使います。

??? failure "`ConvertScene` を呼んだのに、頂点の座標が変わっていない"
    変換されるのはノードの変換とアニメーションだけです。メッシュの頂点の値は変わりません。

??? failure "メッシュの描画にジオメトリ変換を含めずに位置がずれる"
    `GetGeometricTranslation` などをワールド行列に掛けます。

## 関連ページ

- [FBX SDK（目次）](index.md)
- [FBX SDK のシーンとノード](scene-graph.md)
- [FBX SDK のアニメーション](animation.md)
- [ufbx のノードと座標系](../ufbx/nodes.md)
- [座標系](../../gamemath/coordinate-systems.md)

## 参考資料

- Autodesk「FBX Transformation data」「Computing transformation matrices」「Scene axis and unit conversion」（FBX SDK 2020 ドキュメント、Nodes and the Scene Graph）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-Developer-Help/files/nodes_and_scene_graph/FBX_Developer_Help_nodes_and_scene_graph_fbx_nodes_html.html>
- Autodesk「FbxAxisSystem Class Reference」（FBX SDK 2020 API リファレンス）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_axis_system.html>

上の 3 つのドキュメントと `FbxAxisSystem` のリファレンスを読んで書きました。`FbxTransform` クラスや回転の順序、クォータニオン補間、`FbxAMatrix` の API の細部は読んでおらず解説していません。コードの一部は公式の例をもとにしていますが、コンパイルしていません。
