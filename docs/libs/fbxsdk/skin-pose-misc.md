---
title: FBX SDK のスキン・ポーズ・制約・NURBS・メッシュ補助・I/O プラグイン
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX SDK のスキン・ポーズ・制約・NURBS・メッシュ補助・I/O プラグイン

キャラクターのモデルを FBX SDK で読むと `FbxMesh` と `FbxSkin` のほかにバインド ポーズ（`FbxPose`）、制約（`FbxConstraint`）、キャラクター定義（`FbxCharacter`）といったクラスが出てきます。ファイルに入っているので存在は気になるのに、ゲームで使うのか無視してよいのか判断する材料がなければ、読み込みコードに「とりあえず全部対応する」という重い選択をしてしまいます。

このページは既存のページで解説していなかった `FbxSkin` のスキニング方式、`FbxPose`、`FbxConstraint` と `FbxCharacter`、`FbxNurbs`、`FbxMesh` の補助関数、独自形式を足す `FbxIOPluginRegistry` を Autodesk の API リファレンスに沿って説明します。

!!! tip "ポイント"
    ゲームのスキニングで必ず確認するのは `FbxSkin::GetSkinningType()` です。`eLinear` は普通のリニア スキニング、`eDualQuaternion` はデュアル クォータニオンで、実行時の計算が違います。バインド ポーズは `FbxPose::IsBindPose()` で見分けます。`FbxConstraint` と `FbxCharacter` は DCC ツール上のリグの設定で、ゲームではベイクされたアニメーションがあれば読む必要はありません。

!!! info "このページを読む前に"
    - [データの取り出し方](reading.md)（`FbxSkin` と `FbxCluster` の基本）
    - [FBX SDK のメッシュとマテリアル](meshes.md)（`FbxMesh` と制御点）
    - [FBX SDK のオブジェクトの仕組み](object-model.md)（接続）

## FbxSkin のスキニング方式

`FbxSkin` はスキン デフォーマーです。`FbxCluster`（ボーン 1 本ごとの影響）をまとめて持ちどのジオメトリを変形させるかを `SetGeometry()` と `GetGeometry()` で持ちます。読み込みではメッシュの `GetDeformer(i, FbxDeformer::eSkin)` で取り出します（[データの取り出し方](reading.md)）。ここでは、そのクラスが持つ残りの項目を説明します。

### スキニングの種類

```cpp
FbxSkin::EType type = skin->GetSkinningType();
switch (type) {
  case FbxSkin::eRigid:           // 制御点 1 つにつき、影響するボーンが 1 本だけ
    break;
  case FbxSkin::eLinear:          // 古典的なリニア ブレンド スキニング（頂点シェーダーでよく使う方式）
    break;
  case FbxSkin::eDualQuaternion:  // デュアル クォータニオン スキニング
    break;
  case FbxSkin::eBlend:           // リニアとデュアル クォータニオンを、頂点ごとの重みで混ぜる
    break;
}
```

`eRigid` は頂点がちょうど 1 本のボーンに完全に従う方式です。関節をなめらかに曲げる必要がなく、機械的な部品に向きます。`eLinear` は複数のボーンの変換行列を重みで足し合わせる広く使われる方式です。ひじやひざを深く曲げると体積が減る欠点（いわゆるキャンディの包み紙の問題）があります。`eDualQuaternion` は回転と平行移動をデュアル クォータニオンで混ぜるので、ねじりで体積が減りにくい方式です。`eBlend` は 2 つの方式を頂点ごとの重みで混ぜます。

ゲームのシェーダーがリニア スキニングだけを実装しているなら `eLinear` 以外のファイルを受け取ったときの扱いを決めます。変換ツールで警告を出してリニアで近似するかデュアル クォータニオンのシェーダーも用意するかです。FBX SDK のリファレンスは各方式の計算式を載せていません。この説明はリファレンスの短い記述とスキニングの一般的な知識の組み合わせです。

### eBlend の重み

`AddControlPointIndex(int index, double blend_weight = 0)` は制御点の番号とブレンド重みを登録します。ブレンド重みは 0 から 1 に丸められて、0 が完全にリニア、1 が完全にデュアル クォータニオンです。`GetControlPointIndicesCount()`、`GetControlPointIndices()`、`GetControlPointBlendWeights()` で読み出せます。`eBlend` 以外のときはこれらは空のことがあります（`nullptr`）。ポインタが `nullptr` のときの確認を忘れると、読み込みの途中で落ちます。`SetControlPointIWCount(int)` は作る側が配列の大きさを決める関数です。

### 精度

`SetDeformAccuracy(double)` と `GetDeformAccuracy()` は変形の精度を 1%（おおまかな見積もり）から 100%（完全）の範囲で持ちます。DCC ツール側の表示のための値で、ゲームの実行時に使うことはほとんどありません。

### クラスターの追加と削除

書き出すときは `FbxSkin::Create(manager, name)` で作り `AddCluster(FbxCluster*)` で追加します。`RemoveCluster(FbxCluster*)` はポインタを渡して取り除きます（添字ではありません）。このスキンが持っていないクラスターを渡すと `nullptr` が返ります。`GetClusterCount()` と `GetCluster(index)` で読み出します。範囲外の添字は `nullptr` を返すので、`for (int i = 0; i < GetClusterCount(); ++i)` の形で回します。

## ポーズ（FbxPose）

`FbxPose` はノードの姿勢（行列）を 1 組保存したものです。次の 2 種類がありどちらかを `IsBindPose()` と `IsRestPose()` で見分けます。

バインド ポーズはスキンを張ったときの姿勢です。変形に関わるすべてのノード（変形されるジオメトリ、それを変形させるボーン、その祖先）の行列を持ちます。行列はグローバル（ワールド）空間で、`IsLocalMatrix()` は常に `false` です。1 つのノードが所属できるバインド ポーズは 1 つだけで `Add()` が、システム内の全 `FbxPose` を調べてこれを確かめます。

レストポーズは編集の基準にする姿勢の記録です（アニメーションのサイクルを編集するときの基準位置など）。`Add()` の `pLocalMatrix` 引数を呼び出し側が決めるので、1 つのレスト ポーズの中にローカルとグローバルの行列が混ざることがあります。読む側は `IsLocalMatrix(index)` を確かめて必要なら変換します。

```cpp
for (int i = 0; i < scene->GetPoseCount(); ++i) {
  FbxPose* pose = scene->GetPose(i);                       // 範囲外は nullptr
  if (!pose->IsBindPose()) continue;                       // バインド ポーズだけ読む
  for (int j = 0; j < pose->GetCount(); ++j) {
    FbxNode* node = pose->GetNode(j);                      // 添字が不正か、ノードが未設定なら nullptr
    const FbxMatrix& world = pose->GetMatrix(j);           // 不正な添字なら単位行列が返る
    // node の、バインド時のグローバル行列（バインド ポーズなら常にグローバル）
  }
}
```

`Add(FbxNode*, const FbxMatrix&, bool local = false, bool multiple_bind_pose = true)` はポーズへ行列を足します。戻り値は新しい項目の添字で失敗なら -1 です。すでにそのノードがポーズにあるときは、渡した行列が保存済みと一致しなければ -1 を返します。保存した項目は書き換えられないので、変えるときは `Remove(index)` して `Add()` し直します。内部のリストは並び替えられていないので、`Find()` は先頭からの線形探索です。

`IsValidBindPose(root, tolerance = 0.0001, status = nullptr)` はバインド ポーズが決められた条件を満たしているかを確認します。最初の失敗で止まります。`IsValidBindPoseVerbose` は失敗しても続けて問題のあるノードをまとめて集めます。読み込んだファイルのスキンがおかしいときの原因調べに使えます。

スキンの逆バインド行列は `FbxCluster` の `GetTransformMatrix`（メッシュ側）と `GetTransformLinkMatrix`（ボーン側）から計算するのが普通で、ポーズは読まなくて済みます（[データの取り出し方](reading.md)）。ポーズはクラスターが持っていないモデルの基準姿勢を知りたいときに使います。

`FbxPose::GetBindPoseContaining(...)` などの静的関数は特定のノードを含むポーズを探します。引数の形はオーバーロードがありここでは確認していません。

## 制約（FbxConstraint）

`FbxConstraint` はあるオブジェクトの位置・回転・拡大縮小を別のオブジェクトで制御する仕組みです。DCC ツールのリグの設定そのもので、ゲームのスキニングと直接の関係はありません。

継承クラスは `FbxConstraintPosition`、`FbxConstraintRotation`、`FbxConstraintScale`、`FbxConstraintParent`、`FbxConstraintAim`（対象に向ける）、`FbxConstraintSingleChainIK`（1 本の鎖の IK）、`FbxConstraintCustom` です。`GetConstraintType()` は `EType`（`eUnknown`、`ePosition`、`eRotation`、`eScale`、`eParent`、`eSingleChainIK`、`eAim`、`eCharacter`、`eCustom`）を返します。基底クラスの `GetConstraintType()` は `eUnknown` を返し、派生クラスが上書きします。

読むための関数は `GetConstrainedObject()`（制約を受けるオブジェクト）、`GetConstraintSourceCount()` と `GetConstraintSource(int)`（制約の源）、`GetSourceWeight(const FbxObject*)`（源ごとの重み）です。プロパティは `Weight`（0.0 から 100.0、既定は 100.0）、`Active`（有効か。既定は `true`）、`Lock`（制約が有効な間、制約された位置から動かせないようにするか。既定は `false`）です。`Weight` が 0 から 100 の範囲（百分率）である点は、他のライブラリの値と混ぜるとき 100 倍ずれる原因になります。

派生クラスごとの設定（`FbxConstraintAim` の向ける軸、上方向の決め方など）の関数は読んでいません。

ゲームで使うことは少ないです。制約の結果はツール側でアニメーションにベイクしてから書き出すのが一般的で、ベイクされていれば実行時に制約を解く必要はありません。ベイクされていないファイルはこのクラスの設定を読んで、自分で IK やエイムを実装する必要があります。ベイク済みかどうかはファイルごとに確認します。

## キャラクター（FbxCharacter）

`FbxCharacter` は `FbxConstraint` を継承したクラスで、「あらかじめ決められた骨格を持つ人や動物」のモデルです。ノードを標準の ID に対応づけて、ツールが骨格を識別・制御できるようにします。HumanIK のようなキャラクター リグのためのものです。

`SetCharacterLink(ENodeId, const FbxCharacterLink&, bool update_object_list = true)` と `GetCharacterLink(ENodeId, FbxCharacterLink* = nullptr)` で ID ごとにリンクを設定・取得します。`ENodeId` は `eHips`、`eLeftKnee`、`eHead`、`eLeftIndexA` のように骨格の部位を表す列挙体です。`GetControlSet()` は関連する `FbxControlSet` を返します。そのほかに `SetInput` と `GetInputType`・`GetInputObject`、`Reset`、ID と名前を変換する静的関数（`GetCharacterNodeNameFromNodeId`、`GetCharacterNodeIdFromNodeName`）、グループを調べる `GetCharacterGroupCount` などがあります。

ゲームでこのクラスを使う場面はヒューマノイドのリターゲット用に骨のマッピングを自動で取りたいときです。ただし、ファイルに入っているとは限りません。ここでは `FbxControlSet` の中身とシーンから `FbxCharacter` を列挙する関数（`GetCharacterCount()` と `GetCharacter(int)` があることだけ確認）の詳しい使い方は読んでいません。

## NURBS（FbxNurbs）

`FbxNurbs` は NURBS 曲面を表すジオメトリです。制御点と U 方向と V 方向のノット ベクトルを持ちます。`InitControlPoints(int u_count, EType u_type, int v_count, EType v_type)` が制御点とノット、多重度のベクトルをまとめて確保します。`EType` は `ePeriodic`（周期的）、`eClosed`（閉じている）、`eOpen`（開いている）です。

読むときは `GetUCount()`・`GetVCount()`（方向ごとの制御点数）、`GetNurbsUType()`・`GetNurbsVType()`（種類）、`GetUKnotCount()` と `GetUKnotVector()`（U 方向のノット ベクトル）などを使います。V 方向にも対応する関数があります。`SetSurfaceMode` と `GetSurfaceMode` は描画時の表示方法の選択です。`Reset()` で既定値に戻せます。

GPU は NURBS を直接描けないので、ゲームでは DCC ツールで三角形メッシュに変換してから書き出してもらうのが普通です。FBX SDK は NURBS を三角形メッシュに変換する `FbxGeometryConverter::TriangulateNurbs` などを提供しますが、このページでは確認していません。`FbxNurbsCurve`、`FbxNurbsSurface`、`FbxNurbsBase` との関係も読んでいません。ufbx は NURBS の評価と分割の関数を持っています（[ufbx のそのほかのエレメント](../ufbx/other-elements.md)）。

## FbxMesh の補助関数

[メッシュとマテリアル](meshes.md)で触れていない `FbxMesh` の関数を API リファレンスの記述にそって整理します。

### 読み取り

`GetPolygonCount()` はポリゴンの数です。`GetPolygonSize(i)` は `i` 番目のポリゴンの頂点数で、範囲外なら -1 です。`GetPolygonVertex(i, j)` は `i` 番目のポリゴンの `j` 番目の頂点の制御点番号で、不正なら -1 です。`GetPolygonVertices()` は全ポリゴンの頂点番号を連結した配列で、各ポリゴンの先頭の位置は `GetPolygonVertexIndex(i)` が返します（範囲外なら -1）。`GetPolygonGroup(i)` はポリゴンのグループ番号です（範囲外なら -1）。

```cpp
const int* indices = mesh->GetPolygonVertices();            // 全ポリゴンの制御点番号を連結した配列
for (int p = 0; p < mesh->GetPolygonCount(); ++p) {
  int first = mesh->GetPolygonVertexIndex(p);               // この面の先頭の位置
  int size = mesh->GetPolygonSize(p);                       // この面の頂点数（三角形なら 3）
  for (int k = 0; k < size; ++k) {
    int control_point = indices[first + k];                 // GetPolygonVertex(p, k) と同じ値
  }
}
```

`IsTriangleMesh()` はすべてのポリゴンが三角形なら `true` です。三角形かどうかで読み込みの経路を分けるときに全ポリゴンを調べる手間が省けます。

`GetPolygonVertexNormal(poly, vertex, FbxVector4& normal)` は面の頂点ごとの法線を返す関数です。`GetPolygonVertexNormals(FbxArray<FbxVector4>&)` は全部をまとめて取ります。`GetPolygonVertexUV(poly, vertex, uv_set_name, FbxVector2& uv, bool& unmapped)` は UV を返し `unmapped` が `true` のときこの頂点には UV が割り当てられていません。`GetTextureUVIndex(poly, position, type)` は UV のインデックスで、マッピング モードが `eByPolygonVertex` のときだけ動きます。

### 辺

`BuildMeshEdgeArray()` が辺の配列を作り `GetMeshEdgeCount()` で辺の数、`GetMeshEdgeVertices(edge, start, end)` で辺の両端の頂点番号を得ます。`GetMeshEdgeIndex(start, end, reversed, existing_count = -1)` は 2 頂点の間の辺の番号を返し（なければ -1）、`GetMeshEdgeIndexForPolygon(poly, position)` はポリゴンの特定の辺の番号を返します。隣接情報が必要な処理（シルエットの検出、メッシュの最適化）の前に `BuildMeshEdgeArray()` を呼びます。

### 生成と修復

`GenerateNormals(overwrite = false, by_control_point = false, clockwise = false)` は法線がないメッシュに法線を作ります。スムージング グループがあれば考慮します。`overwrite` が `false` ならすでにある法線は消しません。`by_control_point` は制御点ごと（`true`）かポリゴン頂点ごと（`false`）かを決めます。`clockwise` は面の巻き方向の指定です。

`GenerateTangentsData(uv_set_name = nullptr, overwrite = false, ignore_tangent_flip = false)` は指定した UV セットの接線を作ります。層の番号で指定するオーバーロードもあります。ノーマル マップが要るのにファイルに接線がないときゲームのインポーターが自前で計算するかわりに使えます。ただし、ゲームのシェーダーの接線の定義（符号、従接線の作り方）と合うかどうかは自分で確かめます。ここでは、計算式を確認していません。

`SplitPoints(type = eTextureDiffuse)` は制御点を分割して面を切り離します（UV の継ぎ目に沿って頂点を複製する処理）。戻り値は分割したかどうかです。`RemoveBadPolygons()` は頂点が重なるなど潰れたポリゴンを取り除いて、取り除いた数を返します（失敗は -1）。

### 作る側

`ReservePolygonCount(n)` と `ReservePolygonVertexCount(n)` は先にメモリを確保します。大きなメッシュを `BeginPolygon`・`AddPolygon`・`EndPolygon` で作るとき呼んでおくと再確保が減ります。`BeginPolygon(material = -1, texture = -1, group = -1, legacy = true)` の引数はそのポリゴンの材質・テクスチャ・グループの番号です。`AddPolygon(control_point, uv_index = -1)` はポリゴンへ頂点を足し `EndPolygon()` で閉じます。`BeginPolygonExt(material, int* textures)` はテクスチャの種類ごとの番号を渡す拡張版です。

`ComputeBBox()` と `CheckIfVertexHasTangent` はリファレンスの読んだ範囲に見つからず確認していません。

## I/O プラグイン（FbxIOPluginRegistry）

FBX SDK は FBX のほかに OBJ、3DS、DXF、Collada（DAE）などの形式を持っています。これらは「リーダー」と「ライター」という部品が、`FbxIOPluginRegistry` に登録されることで使えるようになります。自分で新しい形式の読み書きを足したいときこのレジストリに登録します。`FbxManager::GetIOPluginRegistry()` で取得します。

形式の一覧と検索は次の関数です。`GetReaderFormatCount()` と `GetWriterFormatCount()` が形式の数で同じ形式の別の識別子も別々に数えます。`GetReaderFormatDescription(id)`・`GetReaderFormatExtension(id)` は形式の説明と拡張子を返します（ライター側にも同じ名前の関数があります）。`FindReaderIDByExtension("obj")` や `FindReaderIDByDescription(...)` は ID を返し見つからなければ -1 です。`DetectReaderFileFormat(filename, id)` は拡張子とファイルの中身から形式を判定します（ファイルがすでに開かれている必要があります）。

```cpp
FbxIOPluginRegistry* registry = manager->GetIOPluginRegistry();
for (int i = 0; i < registry->GetReaderFormatCount(); ++i) {
  std::println("{}: {} (.{})", i, registry->GetReaderFormatDescription(i),
               registry->GetReaderFormatExtension(i));
}
int fbx_binary = registry->GetNativeReaderFormat();       // FBX のネイティブ形式の ID
bool is_fbx = registry->ReaderIsFBX(fbx_binary);          // FBX（バイナリか ASCII）か
bool genuine = registry->ReaderIsGenuine(fbx_binary);     // SDK 内蔵の形式（FBX・DXF・3DS・OBJ・DAE）か
```

自作の形式の追加は `RegisterReader` と `RegisterWriter` で行います。プラグインのライブラリ（DLL）のパスを渡す方法と作成関数と情報関数を直接渡す方法があります。

```cpp
int first_id = 0, count = 0;
// 作成関数、情報関数、（任意の）設定の初期化関数を自分で用意して渡す。
// 各関数の型は FbxReader::CreateFuncType などで、このページでは確認していない。
registry->RegisterReader(MyCreateReader, MyGetReaderInfo, first_id, count,
                         nullptr /* IO 設定の補助関数 */, false /* 既存の同じ拡張子を置き換えるか */);
```

`pOverride` を `true` にすると同じ拡張子の既存のリーダーを置き換えます。リファレンスの説明にはリーダー側の `pOverride` の説明に「writer」とある、コピーの誤記と思われる箇所があります。意味は「リーダーを置き換える」と読むのが自然です。`FbxReader` と `FbxWriter` の継承の仕方、作成関数と情報関数のシグネチャは読んでいないので、実際に足すときは `fbxreader.h` と `fbxwriter.h` を確認してください。

## BakeClip の例の裏取り

[アニメーション](animation.md)の BakeClip の例で使っている API を API リファレンスで確認しました。

`FbxScene::SetCurrentAnimationStack(FbxAnimStack*)` は評価器が使うスタックを設定し、変えると評価器の状態もリセットされます。対になる `GetCurrentAnimationStack()` は設定していなければ既定のスタックを返します。

`FbxNode::EvaluateLocalTransform(FbxTime time = FbxTime(0x7fffffffffffffffLL), EPivotSet pivot = eSourcePivot, bool apply_target = false, bool force_eval = false)` は `FbxAMatrix&`（参照）を返します。引数の時刻を省くと特別な値（時刻の最大値）が既定になりアニメーションなしの既定の行列が返ります。参照で返る行列は評価器のキャッシュを指すので、次の評価で書き換わる可能性があります。例のように `FbxAMatrix m = ...` で値としてコピーしておけば安全です。`EvaluateGlobalTransform` も同じ形です。`apply_target` はカメラやライトのターゲットを反映するか `force_eval` はキャッシュを使わず評価し直すかです。

`FbxAMatrix` の `GetT()` と `GetS()` は `FbxVector4`、`GetQ()` は `FbxQuaternion`、`GetR()` はオイラー角の `FbxVector4`（回転順は XYZ）を返す引数なしの `const` 関数です。

## よくあるミス

??? failure "`GetControlPointIndices()` が `nullptr` なのに読んで落ちる"
    `FbxSkin` のブレンド重みの配列は `eBlend` 以外では空のことがあります。`GetControlPointIndicesCount()` が 0 でないかも先に確かめます。

??? failure "`RemoveCluster` に添字を渡す"
    引数はクラスターのポインタです。添字ではありません。そのスキンのクラスターでなければ `nullptr` が返り何も消えません。

??? failure "バインド ポーズのローカル行列を読もうとする"
    バインド ポーズの行列は常にグローバルで、`IsLocalMatrix()` は `false` です。レスト ポーズでは項目ごとにローカルとグローバルが混ざり得ます。

??? failure "制約やキャラクターを実行時に解こうとして、ベイク済みのアニメーションと二重に効かせる"
    ツール側でアニメーションにベイクされているなら実行時に制約を評価する必要はありません。

## 関連ページ

- [FBX SDK（目次）](index.md)
- [データの取り出し方](reading.md)
- [FBX SDK のメッシュとマテリアル](meshes.md)
- [FBX SDK のアニメーション](animation.md)
- [ufbx のそのほかのエレメント](../ufbx/other-elements.md)

## 参考資料

- Autodesk「FbxSkin Class Reference」（FBX SDK 2020 API リファレンス）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_skin.html>
- Autodesk「FbxPose Class Reference」: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_pose.html>
- Autodesk「FbxConstraint Class Reference」: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_constraint.html>
- Autodesk「FbxCharacter Class Reference」: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_character.html>
- Autodesk「FbxNurbs Class Reference」: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_nurbs.html>
- Autodesk「FbxMesh Class Reference」: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_mesh.html>
- Autodesk「FbxIOPluginRegistry Class Reference」: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_i_o_plugin_registry.html>
- Autodesk「FbxScene Class Reference」（`SetCurrentAnimationStack`、`GetPose`、`GetCharacter`）、「FbxNode」「FbxAMatrix」の各リファレンス（`EvaluateLocalTransform`、`GetT`・`GetQ`・`GetS`）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_scene.html>

各クラスのリファレンスのメンバー関数の一覧と説明を読んで書きました。ページが長く `FbxMesh`・`FbxNurbs`・`FbxCharacter`・`FbxScene` は全体を読めていません（`FbxScene` の制約の関数、`FbxNurbs` の V 方向と次数の関数、`FbxCharacter` の後半、`FbxControlSet` を含む）。スキニング方式の式の説明、`FbxConstraintAim` などの派生クラスの関数、`FbxReader`・`FbxWriter` の作り方は読んでおらず一般的な知識に基づく記述はそう明記しました。このページのコードはコンパイルしていません。
