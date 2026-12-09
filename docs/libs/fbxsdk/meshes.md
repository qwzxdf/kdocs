---
title: FBX SDK のメッシュとマテリアル
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX SDK のメッシュとマテリアル

FBX SDK のメッシュは「制御点」「ポリゴン」「レイヤー」の 3 つで表されます。位置は制御点、面は制御点の番号の並び法線や UV やマテリアルの割り当ては、レイヤーの上の「レイヤー要素」です。GPU の「頂点 1 つに位置・法線・UV」の形とは、考え方が違います。ただし、この仕組みを知ると読み込みも書き出しも迷わずに書けます。

このページはメッシュの作り方、制御点、法線と UV を持つレイヤー要素（マッピング モードと参照モード）、マテリアルとテクスチャ、インスタンス、メディアの参照、メッシュを加工する `FbxGeometryConverter` を説明します。

!!! tip "ポイント"
    メッシュの頂点は**制御点**で、面の角は制御点の番号を指します。法線・UV・マテリアルは `FbxLayerElement` が、マッピング モード（何ごとに値を持つか）と参照モード（値をどう引くか）で持ちます。マテリアルは `FbxSurfaceLambert` と `FbxSurfacePhong` で、ノードに `AddMaterial()` で付けポリゴンに番号で割り当てます。テクスチャは `FbxFileTexture` などをマテリアルのプロパティに接続します。

!!! info "このページを読む前に"
    - [FBX SDK のシーンとノード](scene-graph.md)
    - [FBX SDK のオブジェクトの仕組み](object-model.md)（接続）

## メッシュを作る

メッシュは `FbxMesh` でノードの属性として付けます。

```cpp
FbxNode* mesh_node = FbxNode::Create(scene, "meshNode");
FbxMesh* mesh = FbxMesh::Create(scene, "mesh");
mesh_node->SetNodeAttribute(mesh);                            // メッシュはノードの属性
scene->GetRootNode()->AddChild(mesh_node);
```

### 制御点

制御点はメッシュの頂点の位置です。FBX SDK のオブジェクトは右手系・Y 上で作られるので頂点もそれに合わせて定義します。`InitControlPoints()` で配列の大きさを決め `GetControlPoints()` で書きます。

公式の例は立方体を 24 個の制御点（面ごとに 4 つ）で作ります。8 つの角の頂点を作り面ごとに 4 つずつ並べます。

```cpp
FbxVector4 v0(-50, 0, 50), v1(50, 0, 50), v2(50, 100, 50), v3(-50, 100, 50);   // 手前の面の 4 つの角
mesh->InitControlPoints(24);                                  // 面 6 枚 × 4 点
FbxVector4* cp = mesh->GetControlPoints();
cp[0] = v0; cp[1] = v1; cp[2] = v2; cp[3] = v3;               // 面 1。残りの 5 面も同様に並べる
```

面ごとに別の制御点を作ると角の立った立方体で、面ごとに法線を持たせられます。制御点を共有して 8 個にする作り方もあります。

座標系を変換してもメッシュの頂点の値は、変わりません（[ノードと変換](transforms.md)）。

### ポリゴン

ポリゴンは `BeginPolygon()`・`AddPolygon()`・`EndPolygon()` で作ります。

```cpp
mesh->BeginPolygon(0);                                        // 引数は、マテリアルの番号
mesh->AddPolygon(0);                                          // 制御点の番号
mesh->AddPolygon(1);
mesh->AddPolygon(2);
mesh->AddPolygon(3);
mesh->EndPolygon();
```

読む側では `GetPolygonCount()`・`GetPolygonSize(p)`・`GetPolygonVertex(p, i)` を使います（[データの取り出し方](reading.md)）。

## 法線とレイヤー要素

法線は `FbxLayerElementNormal`（またはジオメトリの要素 `FbxGeometryElementNormal`）に入ります。レイヤー要素はメッシュの面にさまざまな方法で結びつけられます。それを決めるのが**マッピング モード**と**参照モード**です。

### マッピング モード

マッピング モード（`FbxLayerElement::EMappingMode`）は値が何ごとに持たれているかです。`eByControlPoint` は制御点ごとに 1 つ `eByPolygonVertex` はポリゴンの角ごとに 1 つ `eByPolygon` はポリゴンごとに 1 つ、`eByEdge` は辺ごとに 1 つ `eAllSame` はメッシュ全体で 1 つです。

法線がなめらかなメッシュなら `eByControlPoint`、角が立った立方体で面ごとに法線を変えるなら `eByPolygonVertex` が向きます。ポリゴンの面ごとに値を持てば、`eByPolygon` です。

### 参照モード

参照モード（`FbxLayerElement::EReferenceMode`）は値の配列をどう引くかです。`eDirect` は n 番目の要素の情報が、直接配列の n 番目にあります。`eIndexToDirect` はインデックスの配列 `mIndexArray` の各要素が、直接配列 `mDirectArray` の添字になります。同じ値が多い（立方体の法線は 6 種類だけ）ときは、こちらがデータを節約できます。`eIndex` は FBX 5.0 との互換のために残っていて、6.0 以降は `eIndexToDirect` に置き換わりました。

```cpp
FbxGeometryElementNormal* normals = mesh->CreateElementNormal();
normals->SetMappingMode(FbxGeometryElement::eByControlPoint);   // 制御点ごとに 1 つ
normals->SetReferenceMode(FbxGeometryElement::eDirect);         // n 番目の法線 = n 番目の制御点
for (int i = 0; i < 4; ++i) normals->GetDirectArray().Add(FbxVector4(0, 0, 1));   // 面 1 の 4 点の法線
```

読む側ではこの組み合わせを意識しなくて済む関数が用意されています。`GetPolygonVertexNormal(p, i, normal)` と `GetPolygonVertexUV()` がマッピングと参照を吸収して、結果を返します。

### UV

UV は `FbxGeometryElementUV` で複数の UV セットを持てます。名前が付き `GetUVSetNames()` で一覧を得ます。公式のテクスチャの例は 3 つの UV 要素（拡散・環境・発光）を `eByPolygonVertex` と `eIndexToDirect` で作っています。

UV の V の向きは FBX が左下を原点にしています。DirectX の左上原点とは反対なので、`1 - v` と直します。

## マテリアル

マテリアルの基底は `FbxSurfaceMaterial` でランバート（`FbxSurfaceLambert`）とフォン（`FbxSurfacePhong`）が派生します。

```cpp
FbxSurfacePhong* material = FbxSurfacePhong::Create(scene, "material0");
material->Emissive.Set(FbxDouble3(0.0, 0.0, 0.0));            // 自己発光
material->Ambient.Set(FbxDouble3(1.0, 0.0, 0.0));             // 環境光
material->Diffuse.Set(FbxDouble3(0.0, 1.0, 0.0));             // 拡散色
material->TransparencyFactor.Set(0.0);                        // 透明度（0 = 不透明）
material->ShadingModel.Set(FbxString("Phong"));
material->Shininess.Set(0.5);                                 // 光沢

mesh_node->AddMaterial(material);                             // ノードのマテリアルの N 番目になる
```

マテリアルはノードに `AddMaterial()` で追加します。追加した順番がノードの中の番号です。ポリゴンを作るときの `BeginPolygon(n)` の `n` が、この番号です。それをメッシュに知らせるのが、マテリアルのレイヤー要素です。

```cpp
FbxGeometryElementMaterial* me = mesh->CreateElementMaterial();
me->SetMappingMode(FbxGeometryElement::eByPolygon);           // ポリゴンごとに 1 つのマテリアル
me->SetReferenceMode(FbxGeometryElement::eIndexToDirect);     // BeginPolygon の番号で引く
```

公式の例は四角錐の底面と 4 つの側面に 5 つのマテリアルを割り当てています。マテリアルを複数持つメッシュを GPU 用にマテリアルごとに分けるには、`FbxGeometryConverter::SplitMeshesPerMaterial` が使えます。

FBX のマテリアルはフォンとランバートが中心で、PBR（メタリック・ラフネス）はツール依存です。

## テクスチャ

テクスチャの基底は `FbxTexture` です。テクスチャはマテリアルを通してだけ見た目に影響します。そのため、マテリアルのプロパティに**接続**して使います。

```cpp
FbxFileTexture* texture = FbxFileTexture::Create(scene, "Diffuse Texture");
texture->SetFileName("scene03.jpg");                          // ファイルのパス
texture->SetTextureUse(FbxTexture::eStandard);
texture->SetMappingType(FbxTexture::eUV);                     // UV で貼る
texture->SetMaterialUse(FbxFileTexture::eModelMaterial);
texture->SetSwapUV(false);
texture->SetTranslation(0.0, 0.0);                            // UV の平行移動
texture->SetScale(1.0, 1.0);                                  // UV の拡大縮小
texture->SetRotation(0.0, 0.0);                               // UV の回転

material->Diffuse.ConnectSrcObject(texture);                  // 拡散色にテクスチャを接続する
mesh_node->SetShadingMode(FbxNode::eTextureShading);          // テクスチャ付きの表示にする
```

テクスチャのクラスはファイルから読む `FbxFileTexture`、複数を重ねる `FbxLayeredTexture`、手続き型の `FbxProceduralTexture` です。公式の例は拡散・環境・発光の 3 つのチャンネルに別々のテクスチャを接続しています。

読む側ではプロパティにつながるテクスチャを `GetSrcObject<FbxFileTexture>(0)` で取ります（[データの取り出し方](reading.md)）。

### レイヤー化されたテクスチャ

`FbxLayeredTexture` は複数のファイル テクスチャを重ねます。各レイヤーに合成の方法（ブレンド モード）と不透明度を設定します。公式の例は 4 枚のテクスチャを加算（`eAdditive`）で重ねて、マテリアルの拡散色に接続します。公式のページが説明しているブレンド モードは、加算だけです。

### メディアの探し方

テクスチャのファイルが FBX の中に埋め込まれているときは、`<ファイル名>.fbm` のフォルダーに展開されます。埋め込まれていないときはまず絶対パス、なければ相対パスで探します（[ファイルの入出力](import-export.md)）。

## インスタンス

1 つのメッシュを複数のノードで共有することをインスタンスと呼びます。メモリが減り書き出す FBX の大きさも減ります。

```cpp
FbxNode* CreateInstance(FbxScene* scene, const char* name, FbxMesh* shared) {
  FbxNode* node = FbxNode::Create(scene, name);
  node->SetNodeAttribute(shared);                             // 同じメッシュを、別のノードに付ける
  node->LclScaling.Set(FbxVector4(0.3, 0.3, 0.3));            // ノードごとに、変換を変えられる
  scene->GetRootNode()->AddChild(node);
  return node;
}
```

テクスチャ、マテリアル、アニメーションのカーブも共有できます。

## FbxGeometryConverter

`FbxGeometryConverter` はメッシュなどのジオメトリを加工する道具です。主なものを説明します。

`Triangulate(scene, replace)` はシーンの対応する属性（メッシュ、パッチ、NURBS）をすべて三角形にします。失敗があっても続けますが 1 つでも失敗すると `false` を返します。`replace` が `true` なら元のものを三角形化したもので置き換えます。属性単位の `Triangulate` はスキンとシェイプのアニメーションのチャンネルを保ちます。

```cpp
FbxGeometryConverter converter(manager);
converter.Triangulate(scene, true);                           // 全メッシュを三角形にする。以後、ポリゴンのサイズはすべて 3
```

`SplitMeshesPerMaterial(scene, replace)` はマテリアルごとにメッシュを分けます。マテリアルのマッピングがポリゴンごとでないと失敗します。`EmulateNormalsByPolygonVertex(mesh)` は制御点を複製して法線が制御点ごとにしか持てない環境でも使えるようにします（ポリゴン頂点ごとの法線にそろえる）。このとき、スキンとシェイプも変換されます。`ComputeEdgeSmoothingFromNormals` などは法線とスムージングの変換です。`MergeMeshes` は複数のメッシュを 1 つにまとめます。`RemoveBadPolygonsFromMeshes` は壊れたポリゴンを取り除きます。

NURBS とパッチを三角形メッシュにする機能もこの道具にあります（`ConvertPatchToNurbs` など）。ゲームでは NURBS はほぼ使いません。

## よくあるミス

??? failure "制御点の番号とポリゴン頂点（角）の番号を混同する"
    `GetPolygonVertex(p, i)` が返すのは制御点の番号です。法線と UV はマッピング モードに従った別の関数で読みます。

??? failure "法線のマッピング モードを確かめず制御点の配列を直接読んで、法線がずれる"
    `eByPolygonVertex` のメッシュに制御点の添字で法線を引くとずれます。`GetPolygonVertexNormal` を使います。

??? failure "三角形化せず四角形のポリゴンをそのまま GPU に渡す"
    `Triangulate` を呼ぶか自分で分割します。

??? failure "テクスチャのパスが制作者の PC の絶対パスで、見つからない"
    ファイル名だけを取り出して、ゲームのフォルダーで探します。

## 関連ページ

- [FBX SDK（目次）](index.md)
- [FBX SDK のシーンとノード](scene-graph.md)
- [データの取り出し方](reading.md)
- [ufbx のメッシュ](../ufbx/meshes.md)
- [メッシュとテクスチャ](../../3d/mesh-textures.md)

## 参考資料

- Autodesk「Meshes」「Materials」「Textures」「Instancing - Sharing a mesh」「Layered textures」「Referencing media」（FBX SDK 2020 ドキュメント）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-Developer-Help/files/FBX_Developer_Help_meshes_materials_and_textures_html.html>
- Autodesk「FbxGeometryConverter Class Reference」（FBX SDK 2020 API リファレンス）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_geometry_converter.html>

上の各ページを読んで書きました。「Using hardware shaders to create materials」は読んでおらず、解説していません。マッピング モードの個々の意味は公式のページが一覧を挙げるだけで説明していないので、一般的な意味で書いています。`FbxLayer` が複数あるときの扱いエッジ、スムージング グループの詳細は解説していません。コードの一部は公式の例をもとにしていますが、コンパイルしていません。
