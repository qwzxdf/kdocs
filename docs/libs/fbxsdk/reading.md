---
title: FBX SDK のデータの取り出し方
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX SDK のデータの取り出し方

FBX SDK で読み込んだ**シーン**から、メッシュ・法線・UV・マテリアル・スキン・アニメーションを取り出す方法をまとめます。FBX SDK は API が細かく、独特（「コントロール ポイント」と「ポリゴン頂点」の区別など）で、慣れが必要です。三角形化済み（[基本](quickstart.md)）の前提で説明します。

!!! tip "ポイント"
    - <strong>メッシュの頂点は「コントロール ポイント」</strong>（<strong>位置が異なる点</strong>）。面の角（「ポリゴン頂点」）がコントロール ポイントの番号を指す。
    - `GetPolygonVertex(poly, i)` で面の i 番目の角がどのコントロール ポイントか。
    - 法線・UV は「ポリゴン頂点ごと」「コントロール ポイントごと」などのマッピング方式で持つ。`GetPolygonVertexNormal` / `GetPolygonVertexUV` が面倒を吸収。
    - ノードのワールド変換は `EvaluateGlobalTransform()`（`FbxAMatrix`）。
    - スキンは `FbxSkin` ＞ `FbxCluster`（ボーンごとの影響する頂点と重み）。
    - アニメーションは時刻を指定して、姿勢を評価（`FbxTime`）。
    - `manager->Destroy()` の前にゲーム用にコピー。

!!! info "このページを読む前に"
    - [FBX SDK（Autodesk 公式）](index.md)（このセクション全体の地図と、読む順番）
    - [3D モデルの読み込みライブラリの選び方](../model-loading.md)（3D モデルの読み込みの選び方）

## メッシュ

```cpp
struct Vertex {
  Vector3 position;
  Vector3 normal;
  Vector2 uv;
};

void ReadMesh(FbxMesh* mesh, std::vector<Vertex>& vertices, std::vector<uint32_t>& indices) {
  FbxVector4* control_points = mesh->GetControlPoints();

  FbxStringList uv_sets;
  mesh->GetUVSetNames(uv_sets);
  const char* uv_name = uv_sets.GetCount() > 0 ? uv_sets.GetStringAt(0) : nullptr;

  int polygon_count = mesh->GetPolygonCount();
  for (int p = 0; p < polygon_count; ++p) {
    int size = mesh->GetPolygonSize(p);
    for (int i = 0; i < size; ++i) {
      int control_point_index = mesh->GetPolygonVertex(p, i);
      FbxVector4 position = control_points[control_point_index];

      FbxVector4 normal;
      mesh->GetPolygonVertexNormal(p, i, normal);

      FbxVector2 uv(0, 0);
      bool unmapped = false;
      if (uv_name) mesh->GetPolygonVertexUV(p, i, uv_name, uv, unmapped);

      Vertex v;
      v.position = Vector3(float(position[0]), float(position[1]), float(position[2]));
      v.normal = Vector3(float(normal[0]), float(normal[1]), float(normal[2]));
      v.uv = Vector2(float(uv[0]), 1.0f - float(uv[1]));

      indices.push_back(static_cast<uint32_t>(vertices.size()));
      vertices.push_back(v);
    }
  }
}
```

| 関数 | 意味 |
| --- | --- |
| **`mesh->GetControlPoints()`** | コントロール ポイント（位置）の配列（`FbxVector4`：`double` の 4 つ） |
| `GetPolygonCount()` | 面の数 |
| `GetPolygonSize(p)` | 面 p の角の数（三角形化済みなら 3） |
| `GetPolygonVertex(p, i)` | 面 p の i 番目の角が指すコントロール ポイントの番号 |
| `GetPolygonVertexNormal(p, i, normal)` | 面 p の i 番目の角の法線（マッピング方式を吸収） |
| `GetPolygonVertexUV(p, i, uv_set, uv, unmapped)` | UV（UV セットの名前を指定） |
| `1.0f - uv[1]` | UV の V を反転（FBX は左下原点、DirectX は左上） |

`FbxVector4` は `double`です。`float` に変換して使います。4 つ目の成分（`w`）は位置では 1。

!!! note "コントロール ポイントとポリゴン頂点"
    同じ位置のコントロール ポイントが複数の面で共有されます。面の角ごとに法線・UV が違うことがあります（角の立った箱）。角ごとに頂点を作る（重複させる）のが、GPU 向けの簡単な変換です。後で重複をまとめる（[メッシュの最適化](../../optimize/data-layout.md)）。

## ノードの変換

```cpp
FbxAMatrix global = node->EvaluateGlobalTransform();

Matrix world;
for (int row = 0; row < 4; ++row) {
  for (int col = 0; col < 4; ++col) {
    world.m[row][col] = static_cast<float>(global.Get(row, col));
  }
}
```

| 関数 | 意味 |
| --- | --- |
| **`node->EvaluateGlobalTransform(time)`** | ワールド変換（`FbxAMatrix`）。時刻（既定は 0） |
| `EvaluateLocalTransform(time)` | 親からのローカル変換 |
| `FbxAMatrix::Get(row, col)` | 要素（`double`） |
| 行列の規約 | FBX の `FbxAMatrix` は、行ベクトル規約（平行移動が 4 行目）。SimpleMath と同じ並びで、そのまま写せることが多い（座標系の変換を先に済ませる） |
| `GetGeometricTranslation`・`Rotation`・`Scaling` | ノードのジオメトリだけの変換（ピボットのオフセット）。必要なら掛ける |

## マテリアル

```cpp
int material_count = node->GetMaterialCount();
for (int i = 0; i < material_count; ++i) {
  FbxSurfaceMaterial* material = node->GetMaterial(i);

  FbxProperty diffuse = material->FindProperty(FbxSurfaceMaterial::sDiffuse);
  if (diffuse.IsValid()) {
    FbxDouble3 color = diffuse.Get<FbxDouble3>();

    int texture_count = diffuse.GetSrcObjectCount<FbxFileTexture>();
    if (texture_count > 0) {
      FbxFileTexture* texture = diffuse.GetSrcObject<FbxFileTexture>(0);
      const char* file_name = texture->GetFileName();
    }
  }
}
```

| 関数 | 意味 |
| --- | --- |
| **`node->GetMaterialCount()` / `GetMaterial(i)`** | ノードのマテリアル |
| `FindProperty(FbxSurfaceMaterial::sDiffuse)` | 拡散色のプロパティ（`sNormalMap`・`sSpecular`・`sEmissive` なども） |
| `Get<FbxDouble3>()` | 色（RGB） |
| `GetSrcObject<FbxFileTexture>` | プロパティにつながるテクスチャ |
| `GetFileName()` | テクスチャのファイル名（絶対パスのことが多い。ファイル名だけ取り出して自分のフォルダーで探す） |

FBX のマテリアルは Phong / Lambert が中心で、PBR（メタリック・ラフネス）はツール依存です。PBR が必要なら glTF の方が自然です（[3D モデルの読み込みライブラリの選び方](../model-loading.md)）。

## スキン（ボーン）

```cpp
int skin_count = mesh->GetDeformerCount(FbxDeformer::eSkin);
for (int s = 0; s < skin_count; ++s) {
  FbxSkin* skin = static_cast<FbxSkin*>(mesh->GetDeformer(s, FbxDeformer::eSkin));

  int cluster_count = skin->GetClusterCount();
  for (int c = 0; c < cluster_count; ++c) {
    FbxCluster* cluster = skin->GetCluster(c);
    FbxNode* bone = cluster->GetLink();

    int* indices = cluster->GetControlPointIndices();
    double* weights = cluster->GetControlPointWeights();
    int count = cluster->GetControlPointIndicesCount();

    FbxAMatrix link_matrix;
    cluster->GetTransformLinkMatrix(link_matrix);
  }
}
```

| 関数 | 意味 |
| --- | --- |
| **`GetDeformer(i, eSkin)`** | スキン |
| `FbxCluster` | 1 本のボーンの影響の情報 |
| `cluster->GetLink()` | ボーンのノード |
| `GetControlPointIndices()` / `GetControlPointWeights()` | このボーンが影響する、コントロール ポイントと重み |
| `GetTransformLinkMatrix` | バインド時のボーンの変換（逆行列が逆バインド行列） |

### クラスターのリンク モードと重み

`FbxCluster` には重みの扱い方を決める**リンク モード**（`ELinkMode`、`GetLinkMode()`）があります。`eNormalize` は制御点に割り当てた重みの合計を 1.0 に正規化します。`eAdditive` は重みをそのままにして変位に比例して掛けます（重み 2.0 なら動きが 2 倍になります）。`eTotalOne` は正規化はせず合計がすでに 1.0 になっている前提です。

`GetLink()` は影響を与えるノード（ボーン）で、`SetLink()` されていなければ `NULL` です。`GetTransformMatrix()` はジオメトリを持つノードの初期の変換、`GetTransformLinkMatrix()` はリンクのノード（ボーン）のワールドでの初期の変換です。スキニングの式はこの 2 つから逆バインド行列を作って組みます。

重みを頂点側から見た形にまとめて、4 本に絞るコードです。

```cpp
struct SkinWeights {
  int bones[4] = {};                                          // ボーンの番号（クラスターの添字）
  float weights[4] = {};                                      // 重み（合計が 1 になるよう割り直す）
};

std::vector<SkinWeights> CollectSkin(FbxSkin* skin, int control_point_count) {
  std::vector<std::vector<std::pair<int, float>>> influences(control_point_count);

  for (int c = 0; c < skin->GetClusterCount(); ++c) {
    FbxCluster* cluster = skin->GetCluster(c);
    int* indices = cluster->GetControlPointIndices();
    double* weights = cluster->GetControlPointWeights();
    for (int i = 0; i < cluster->GetControlPointIndicesCount(); ++i) {
      influences[indices[i]].push_back({c, (float)weights[i]});   // 制御点ごとに、(ボーン, 重み) を集める
    }
  }

  std::vector<SkinWeights> out(control_point_count);
  for (int p = 0; p < control_point_count; ++p) {
    auto& v = influences[p];
    std::sort(v.begin(), v.end(), [](auto& a, auto& b) { return a.second > b.second; });   // 重みの大きい順
    size_t n = std::min<size_t>(v.size(), 4);                 // 4 本に絞る
    float total = 0.0f;
    for (size_t i = 0; i < n; ++i) { out[p].bones[i] = v[i].first; out[p].weights[i] = v[i].second; total += v[i].second; }
    if (total > 0.0f) for (size_t i = 0; i < n; ++i) out[p].weights[i] /= total;   // 正規化（ゼロ除算を避ける）
  }
  return out;
}
```

ufbx は重みを頂点ごとに影響の大きい順で渡してくれますが、FBX SDK はクラスターごとに「制御点の番号と重み」を持つ形です。上のように制御点を軸に集め直します。このコードはコンパイルしていません。

頂点（コントロール ポイント）ごとにボーンと重みを集め直す（頂点側から見た形）と、GPU スキニングに使えます（[スキニング](../../3d/skinning-animation.md)）。1 つの頂点に 4 つを超える重みは、上位 4 つに絞って正規化します。

## アニメーション

```cpp
FbxAnimStack* stack = scene->GetCurrentAnimationStack();
FbxTimeSpan span = stack->GetLocalTimeSpan();
double start = span.GetStart().GetSecondDouble();
double stop = span.GetStop().GetSecondDouble();

for (double t = start; t <= stop; t += 1.0 / 30.0) {
  FbxTime time;
  time.SetSecondDouble(t);
  FbxAMatrix transform = node->EvaluateLocalTransform(time);
}
```

| 関数 | 意味 |
| --- | --- |
| **`scene->GetCurrentAnimationStack()`** | 今のアニメーション（テイク） |
| `GetLocalTimeSpan()` | 開始・終了の時刻 |
| `FbxTime` | 時刻（`SetSecondDouble` で秒から作る） |
| `node->EvaluateLocalTransform(time)` | その時刻のローカル変換 |

一定のレート（30 FPS など）で、全ノードの姿勢をサンプリングして、ゲーム用の配列に焼くのが定番です（[ベイク](../../optimize/baking.md)）。FBX SDK のまま実行時に評価すると重いのでツールで変換します。

## ゲーム用にコピーして解放する

- **ゲーム用の構造体にコピー**: 頂点・インデックス・ボーン・アニメ
- `manager->Destroy()`: コピー後に解放
- ビルド時に変換するツールにする: FBX SDK を使うのは、ツールだけ。ゲームの実行ファイルにはリンクしない（配布・ライセンス・サイズの面で楽）

## よくあるミス

??? failure "コントロール ポイントの番号と頂点の番号を混同する"
    **`GetPolygonVertex(p, i)`** が返すのはコントロール ポイントの番号です。法線・UV は角（ポリゴン頂点）ごとに別の関数で。

??? failure "`FbxVector4` の `w` を位置に含めて、間違える"
    `[0]`〜`[2]` だけ使います。

??? failure "UV が、上下逆になる"
    V を反転します。

??? failure "テクスチャのパスが制作者の PC の絶対パスで、見つからない"
    ファイル名だけ取り出して、ゲームのフォルダーで探します。

??? failure "実行時に FBX SDK でアニメーションを評価して重い"
    ツールで事前に焼きます。

## 参考資料

- Autodesk「FbxCluster Class Reference」（FBX SDK 2020 API リファレンス）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-API-Reference/cpp_ref/class_fbx_cluster.html>
- 各ページは[メッシュとマテリアル](meshes.md)・[アニメーション](animation.md)・[ノードと変換](transforms.md)の参考資料を参照してください。

クラスターの項は API リファレンスの `ELinkMode` と `GetLink`・`GetTransform*` の説明を読んで書きました。`FbxSkin` のスキニング方式、`FbxBlendShape` は読んでおらず解説していません。

## 関連ページ

- [FBX SDK のメッシュとマテリアル](meshes.md)
- [FBX SDK のアニメーション](animation.md)
- [FBX SDK のノードと変換](transforms.md)

- [FBX SDK（目次）](index.md)
- [FBX SDK の基本](quickstart.md)
- [ufbx のデータの取り出し方](../ufbx/reading.md)
- [メッシュとテクスチャ](../../3d/mesh-textures.md)
- [スキニングとアニメーション](../../3d/skinning-animation.md)
