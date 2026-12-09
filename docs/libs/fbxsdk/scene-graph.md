---
title: FBX SDK のシーンとノード
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX SDK のシーンとノード

FBX SDK のシーンはノードの木です。メッシュもカメラもライトもボーンもまず「ノード」があって、そこに中身（ノード属性）が付く、という形で表されます。この「位置を決める係」と「中身を決める係」を分けた設計を理解すると、シーンをたどるコードが書けるようになります。

このページはシーンの作り方、ノードの階層、ノード属性の種類、カメラとライト、全体の設定、アニメーション評価器、SDK が扱えるシーンの要素の一覧を説明します。

!!! tip "ポイント"
    `FbxScene` は 1 ファイルに 1 つで、ルートの `FbxNode` と全体の設定（`FbxGlobalSettings`）を持ちます。ノードは位置・回転・拡大縮小を持ちメッシュなどの中身は `FbxNodeAttribute` を継承したクラスで、`SetNodeAttribute()` で付けます。1 つのノードは複数の属性を持てます（LOD に使えます）。1 つの属性を複数のノードで共有すると、メモリを節約できます。ルートのノードは書き出しでは保存されません。

!!! info "このページを読む前に"
    - [FBX SDK の基本](quickstart.md)
    - [FBX SDK のオブジェクトの仕組み](object-model.md)（接続とプロパティ）

## シーン

`FbxScene` はシーン グラフを表します。`FbxManager` を渡して作るとルートの `FbxNode` と既定値の `FbxGlobalSettings` が、一緒にできます。

```cpp
FbxScene* scene = FbxScene::Create(manager, "Scene Name");
FbxNode* root = scene->GetRootNode();                         // ルート。ここに子ノードをぶら下げる
FbxNode* child = FbxNode::Create(scene, "child");             // シーンを渡して作ると、書き出しに含まれる
root->AddChild(child);
```

1 つのファイルに `FbxScene` は 1 つだけです。シーンの要素はシーンを渡して作ります。

### 全体の設定

軸の向き単位、環境光、時間の設定は `FbxGlobalSettings` に入っています。`scene->GetGlobalSettings()` で得ます。座標系は `GetAxisSystem()`、単位は `GetSystemUnit()` です（[ノードと変換](transforms.md)）。デフォルトのカメラの名前は `SetDefaultCamera()` で設定します。

### アニメーション評価器

シーンは `FbxAnimEvaluator` を持っていて（`GetAnimationEvaluator()`）、ノードの変換やマテリアルの色のようなアニメーションするプロパティをある時刻で評価します（[アニメーション](animation.md)）。

### マテリアルとテクスチャ

シーンに含まれるマテリアルとテクスチャは、`scene->GetMaterial(i)` や `GetTexture(i)` で読めます（[メッシュとマテリアル](meshes.md)）。キャラクター（`FbxCharacter`）とキャラクターのポーズ（`FbxCharacterPose`）も `GetCharacter()` と `GetCharacterPose()` で取れます。

## ノード

ノードはシーンの要素の位置・回転・拡大縮小を決めます。親子の階層があり子の変換は親の座標系から見た値です。親を動かすと子も動きますが無関係なノードは動きません。公式のページは立方体とライトとカメラの例で、立方体のノードを動かすとその子のライトが動きカメラは動かないと説明しています。

階層は `GetChild(i)`・`GetChildCount()`・`GetParent()` でたどります。回転や拡大縮小が親から子へどう伝わるかは、`ETransformInheritType`（`SetTransformationInheritType()` で設定）で決まります。

```cpp
void Walk(FbxNode* node, int depth) {
  std::println("{:{}}{}", "", depth * 2, node->GetName());
  for (int i = 0; i < node->GetChildCount(); ++i) {
    Walk(node->GetChild(i), depth + 1);                       // 子を再帰でたどる
  }
}

Walk(scene->GetRootNode(), 0);
```

属性を持たないノードも有効です。子をまとめたり位置を決めたりするためだけのグループとして使われます。同じ名前のノードを持てないファイル形式では、重複した名前が `nodename_ncl1` のように変えられます。

## ノード属性

メッシュ、ライト、カメラなどは `FbxNodeAttribute` を継承したクラスで表されます。ノードに付けるには `SetNodeAttribute()` を使います。属性がなければ `GetNodeAttribute()` は `NULL` を返します。

```cpp
FbxNode* node = FbxNode::Create(scene, "lightNode");
FbxLight* light = FbxLight::Create(scene, "light");
light->LightType.Set(FbxLight::eSpot);
light->CastLight.Set(true);
node->SetNodeAttribute(light);                                // light は node の属性
scene->GetRootNode()->AddChild(node);
```

属性の種類は `GetAttributeType()` が `FbxNodeAttribute::EType` で返します。この値で適切な派生クラスへキャストします。

```cpp
void Visit(FbxNode* node) {
  FbxNodeAttribute* attr = node->GetNodeAttribute();
  if (attr != nullptr) {
    switch (attr->GetAttributeType()) {
      case FbxNodeAttribute::eMesh:     /* node->GetMesh() */ break;
      case FbxNodeAttribute::eSkeleton: /* ボーン */ break;
      case FbxNodeAttribute::eLight:    /* ライト */ break;
      case FbxNodeAttribute::eCamera:   /* カメラ */ break;
      default: break;
    }
  }
  for (int i = 0; i < node->GetChildCount(); ++i) Visit(node->GetChild(i));
}
```

属性のクラスは主に次のとおりです。カメラは `FbxCamera` と `FbxCameraStereo`。カメラ スイッチャー（MotionBuilder の独自のカメラ定義）は `FbxCameraSwitcher`。ライトは `FbxLight`。メッシュは `FbxMesh`。NURBS は `FbxNurbs`・`FbxNurbsCurve`・`FbxNurbsSurface`・`FbxTrimNurbsSurface`。パッチは `FbxPatch`。LOD のグループは `FbxLodGroup`。マーカーは `FbxMarker`。ボーンは `FbxSkeleton`。何もない空の属性を表す `FbxNull` もあります。`FbxNull` のオブジェクトは `NULL` ポインタとは別物です。

`FbxGeometry` は制御点の変形（デフォーム）ができるジオメトリの基底クラスで、`FbxMesh`・`FbxNurbs`・`FbxPatch`・`FbxLine` が継承しています。

### 複数の属性と共有

1 つのノードは複数の属性を持てます。LOD のメッシュを入れる用途です（`GetNodeAttributeCount()`・`GetNodeAttributeByIndex()`）。逆に、1 つの属性を複数のノードで共有できます。これを**インスタンス**と呼びメモリが減り書き出す FBX の大きさも減ります。マテリアル、テクスチャ、アニメーションのカーブも共有できます（[メッシュとマテリアル](meshes.md)）。

マテリアル（`FbxSurfaceMaterial`）はノードに付いて、その属性に適用されますが `FbxNodeAttribute` のサブクラスではありません。

## カメラ

カメラは `FbxCamera` で既定ではノードの +X 方向を向きます。

```cpp
FbxNode* camera_node = FbxNode::Create(scene, "cameraNode");
FbxCamera* camera = FbxCamera::Create(scene, "camera");
camera_node->SetNodeAttribute(camera);
scene->GetRootNode()->AddChild(camera_node);

scene->GetGlobalSettings().SetDefaultCamera(camera->GetName());   // 1 つでも、明示的に設定する
```

シーンの既定のカメラはカメラが 1 つしかなくても、明示的に設定しなければなりません。カメラをターゲットに向け続けるにはターゲットのノードを作り `FbxMarker` を付けて、カメラのノードの `SetTarget()` に渡します。焦点は既定ではカメラの注視点にあります（`FocusSource` の `eFocusSrcCameraInterest`）。固定の距離に合わせるなら `FocusSource` を `eFocusSpecificDistance` にして、`FocusDistance` を設定します（既定は 200.0）。

## ライト

ライトは `FbxLight` で既定ではノードの −Y 方向を照らします。種類は `LightType` で `eSpot`（円錐状に広がる）、`ePoint`（全方向）、`eDirectional`（円柱状）です。スポットの円錐は `InnerAngle` と `OuterAngle`（度）で決めます。

色は `Color`（既定は白）、強さは `Intensity`（既定は 100.0）です。FBX の強さは 100 が標準の値として扱われます（ufbx は、この値を 100 で割って `intensity` として渡します。[エレメントとプロパティ](../ufbx/elements.md)）。

減衰の種類は `DecayType` で `eNone`（減衰なし）、`eLinear`、`eQuadratic`（距離の 2 乗、物理的にもっとも正確）、`eCubic` です。影は `CastShadows` で有効にし `ShadowColor` で色を決めます。

ライトをターゲットに向けるときはカメラと同じく `SetTarget()` を使います。ノードの狙う方向の既定は +X で、ライトの既定は −Y なので、ずれを `SetPostTargetRotation()` で 90 度回して直します。

## FBX SDK が扱えるシーンの要素

公式のドキュメントは SDK が読み書きできる要素として、次の 16 種類を挙げています。メッシュ（`FbxMesh`）、LOD グループ、カメラ、ライトとゴボ、NURBS、テクスチャ、マテリアル、拘束（`FbxConstraint`）、頂点キャッシュ アニメーション（`FbxDeformer`）、シーンの設定（`FbxGlobalSettings`、`FbxAxisSystem`）、変換のデータ（`FbxNode`）、マーカー、ライン、スケルトン（`FbxSkeleton`、ルート・リム・リム ノードの区分がある）、アニメーションのカーブ（`FbxAnimCurve`）、レスト ポーズとバインド ポーズ（`FbxPose`）です。

## よくあるミス

??? failure "ルート ノードに属性を付けて、書き出しで消える"
    ルート ノードは保存されません。子ノードに付けます。

??? failure "ノードの属性の種類を確かめずキャストして `NULL` や不正なポインタを触る"
    `GetNodeAttribute()` が `NULL` のことがあります。`GetAttributeType()` で確かめてからキャストします。

??? failure "既定のカメラを設定せず読み込んだ側で、どのカメラを使えばよいか分からない"
    カメラが 1 つでも `SetDefaultCamera()` で明示します。

## 関連ページ

- [FBX SDK（目次）](index.md)
- [FBX SDK のノードと変換](transforms.md)
- [FBX SDK のメッシュとマテリアル](meshes.md)
- [FBX SDK のオブジェクトの仕組み](object-model.md)

## 参考資料

- Autodesk「FBX scenes」「FBX nodes」「FBX node attributes」「Cameras」「Lights」「Geometry」「Supported scene elements」（FBX SDK 2020 ドキュメント）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-Developer-Help/files/FBX_Developer_Help_nodes_and_scene_graph_html.html>

上の各ページを読んで書きました。カメラのプロパティの一覧とステレオ カメラ、NURBS、LOD グループの詳細は公式のドキュメントでも別のクラス リファレンスにあり、読んでおらず解説していません。コードの一部は公式の例をもとにしていますが、コンパイルしていません。
