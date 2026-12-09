---
title: FBX SDK の基本
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX SDK の基本

FBX SDK の使い方は <strong>「マネージャー（FbxManager）→ インポーター（FbxImporter）→ シーン（FbxScene）」</strong>の流れです。オブジェクトの管理（`Create` と `Destroy`）に独特のルールがあります。このページは最小の読み込み座標系・単位の変換、三角形化、シーンの構造をまとめます（FBX 自体の説明は、[FBX と ufbx の基本](../ufbx/quickstart.md)）。

!!! tip "ポイント"
    - <strong>最初に `FbxManager::Create()`</strong>。<strong>最後に `manager->Destroy()`</strong>（これで関連するすべてのオブジェクトが解放される）。
    - オブジェクトは `new` / `delete` ではなく `Create` / `Destroy`。FBX SDK がメモリを管理。
    - 読み込みは`FbxImporter::Initialize` → `Import(scene)`。`Import` の後、インポーターは破棄してよい。
    - `FbxAxisSystem::ConvertScene` で座標系を回転して変換します（手の向きの鏡映はできません）。`FbxSystemUnit::m.ConvertScene` でメートルにします。
    - `FbxGeometryConverter::Triangulate` で 全メッシュを三角形化。
    - シーンはノードの木（`GetRootNode()` → `GetChild(i)`）。ノードが属性（メッシュなど）を持つ。

!!! info "このページを読む前に"
    - [FBX SDK（Autodesk 公式）](index.md)（このセクション全体の地図と、読む順番）
    - [3D モデルの読み込みライブラリの選び方](../model-loading.md)（3D モデルの読み込みの選び方）

## 最小の読み込み

```cpp
#include <fbxsdk.h>

FbxScene* LoadFbx(FbxManager* manager, const char* path) {
  FbxIOSettings* ios = FbxIOSettings::Create(manager, IOSROOT);
  manager->SetIOSettings(ios);

  FbxImporter* importer = FbxImporter::Create(manager, "");
  if (!importer->Initialize(path, -1, manager->GetIOSettings())) {
    std::println("読み込みに失敗: {}", importer->GetStatus().GetErrorString());
    importer->Destroy();
    return nullptr;
  }

  FbxScene* scene = FbxScene::Create(manager, "scene");
  importer->Import(scene);
  importer->Destroy();
  return scene;
}

int main() {
  FbxManager* manager = FbxManager::Create();

  FbxScene* scene = LoadFbx(manager, "assets/character.fbx");
  if (scene) {
    FbxNode* root = scene->GetRootNode();
    std::println("子ノード数: {}", root->GetChildCount());
  }

  manager->Destroy();
}
```

- **`FbxManager::Create()`**: SDK 全体の管理者。最初に 1 つ作る
- `FbxIOSettings::Create(manager, IOSROOT)`: 入出力の設定（何を読み込むか）
- `FbxImporter::Create(manager, "")`: インポーター（ファイルを読む係）
- `importer->Initialize(path, -1, ios)`: ファイルを開く（`-1` ＝ 形式を自動判定）。失敗は `false`
- `FbxScene::Create(manager, "scene")`: シーン（読み込み先の入れ物）
- `importer->Import(scene)`: ファイルの内容をシーンに読む
- `importer->Destroy()`: インポーターを破棄（`Import` の後、不要）
- `manager->Destroy()`: すべてのオブジェクトを解放

### Create と Destroy

FBX SDK のオブジェクトは `new` と `delete` ではなく、`Create` と `Destroy` で扱います。`manager->Destroy()` で残りのオブジェクトがまとめて解放されます。`manager->Destroy()` のあとはシーンから取ったポインタが無効になるので、先にゲーム用のデータにコピーします。詳しくは[オブジェクトの仕組み](object-model.md)です。

`std::unique_ptr<FbxManager, void(*)(FbxManager*)>` に `Destroy` を呼ぶ削除関数を渡すと例外や早期の `return` でも解放されます（[RAII](../../design/patterns/raii.md)）。

## 座標系・単位の変換

FBX はツールごとに座標系と単位が違うので、読み込んだあとに変換します。詳しい仕組みと注意は[ノードと変換](transforms.md)にあります。ここでは、最小の呼び方だけを示します。

```cpp
FbxAxisSystem target = FbxAxisSystem::OpenGL;                 // Y 上・右手系
if (scene->GetGlobalSettings().GetAxisSystem() != target) {
  target.ConvertScene(scene);                                 // ノードの事前回転とアニメーションを変える
}

if (scene->GetGlobalSettings().GetSystemUnit() != FbxSystemUnit::m) {
  FbxSystemUnit::m.ConvertScene(scene);                       // 拡大縮小で、メートルにそろえる
}
```

`FbxAxisSystem::ConvertScene` はシーンのルート ノードを回転するだけです。**右手系から左手系への鏡映（手の向きの変更）はできません**。また、メッシュの頂点の値も変えません。DirectX の左手系にそろえるときは、右手系・Y 上にそろえたあとルートのノードに X か Z を反転する行列を掛けて、面の巻き順を入れ替えます（[座標系](../../gamemath/coordinate-systems.md)）。変換のあと実際に表示して前後と左右、巻き順を確かめます。

## 三角形化

**FBX のメッシュは多角形（四角形以上）を含みます**。GPU は三角形なので変換します。

```cpp
FbxGeometryConverter converter(manager);
converter.Triangulate(scene, true);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `Triangulate(scene, replace)` | `FbxScene*`, `bool` | シーンの全メッシュを三角形化。`true` ＝ 元のメッシュを置き換える |
| 効果 | — | 以後、`GetPolygonSize(p)` がすべて 3 |

スキン・ブレンドシェイプも保ったまま三角形化されます。

## シーンの構造

**シーンはノードの木**で、ノードに属性（メッシュ・カメラ・ライトなど）が付きます。

<svg class="fig flow" viewBox="0 0 950 280" role="img" aria-label="FBX SDK のシーン：ノードの木と、ノードが持つ属性"><defs><marker id="fl42827" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">FBX SDK のシーン：ノードの木と、ノードが持つ属性</text><line x1="119.0" y1="148.0" x2="177.0" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl42827)"/><text x="148.0" y="142.0" text-anchor="middle" style="font-size:12px">GetRootNode</text><line x1="294.3" y1="125.0" x2="375.7" y2="87.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl42827)"/><text x="335.0" y="100.0" text-anchor="middle" style="font-size:12px">GetChild</text><line x1="294.3" y1="171.0" x2="375.7" y2="209.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl42827)"/><text x="335.0" y="184.0" text-anchor="middle" style="font-size:12px">GetChild</text><line x1="479.0" y1="64.0" x2="545.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl42827)"/><text x="512.0" y="58.0" text-anchor="middle" style="font-size:12px">GetMesh</text><line x1="695.0" y1="64.0" x2="761.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl42827)"/><line x1="479.0" y1="232.0" x2="537.0" y2="232.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl42827)"/><rect x="28.0" y="128.0" width="88" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="72.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">FbxScene</text><circle cx="30.0" cy="130.0" r="10" fill="#4c8bf5"/><text x="30.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="180.0" y="128.0" width="130" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="245.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ルート FbxNode</text><circle cx="182.0" cy="130.0" r="10" fill="#2ea043"/><text x="182.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="374.0" y="44.0" width="102" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="425.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">子 FbxNode</text><circle cx="376.0" cy="46.0" r="10" fill="#e5a828"/><text x="376.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="374.0" y="212.0" width="102" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="425.0" y="232.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">子 FbxNode</text><circle cx="376.0" cy="214.0" r="10" fill="#e5a828"/><text x="376.0" y="214.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="548.0" y="44.0" width="144" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="620.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">FbxMesh （属性）</text><circle cx="550.0" cy="46.0" r="10" fill="#e5484d"/><text x="550.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text><rect x="764.0" y="44.0" width="158" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="843.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">FbxSkin （スキン）</text><circle cx="766.0" cy="46.0" r="10" fill="#e5484d"/><text x="766.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text><rect x="540.0" y="212.0" width="160" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="620.0" y="232.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">FbxSkeleton （ボーン）</text><circle cx="542.0" cy="214.0" r="10" fill="#e5484d"/><text x="542.0" y="214.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text></svg>

- `FbxScene`: シーン全体
- `FbxNode`: ノード（階層・変換）。`GetChild(i)`・`GetChildCount()`・`GetParent()`
- `FbxNodeAttribute`: ノードに付く中身（メッシュ・ボーン・カメラ・ライト）
- `FbxMesh`: メッシュ
- `FbxSkeleton`: ボーン
- `FbxSurfaceMaterial`: マテリアル
- `FbxAnimStack` / `FbxAnimLayer`: アニメーション（テイクとレイヤー）

```cpp
void Traverse(FbxNode* node) {
  FbxNodeAttribute* attribute = node->GetNodeAttribute();
  if (attribute && attribute->GetAttributeType() == FbxNodeAttribute::eMesh) {
    FbxMesh* mesh = node->GetMesh();
  }
  for (int i = 0; i < node->GetChildCount(); ++i) {
    Traverse(node->GetChild(i));
  }
}
```

ポインタでつながっています（ufbx と同じ。glTF の「番号」とは違う）。

## よくあるミス

??? failure "`delete` で、FBX SDK のオブジェクトを解放して、クラッシュ"
    **`Destroy()`**、または `manager->Destroy()` を使います。

??? failure "`manager->Destroy()` の後にノード・メッシュを触る"
    すべて無効です。先にゲーム用のデータにコピーします。

??? failure "座標系の変換をしないで、モデルが横倒し・裏返しになる"
    `ConvertScene`（座標系・単位）を呼びます。`FbxAxisSystem::OpenGL`（右手系・Y 上）にそろえルートの X 反転と巻き順の入れ替えを行います。

??? failure "三角形化せずに四角形を扱って形が崩れる"
    `FbxGeometryConverter::Triangulate`。

??? failure "`importer->Initialize` が `false` で、理由が分からない"
    `importer->GetStatus().GetErrorString()` を表示します。パスの文字コード（UTF-8）も確認。

## 関連ページ

- [FBX SDK のオブジェクトの仕組み](object-model.md)
- [FBX SDK のファイルの入出力](import-export.md)
- [FBX SDK のシーンとノード](scene-graph.md)

- [FBX SDK（目次）](index.md)
- [データの取り出し方](reading.md)
- [FBX と ufbx の基本](../ufbx/quickstart.md)
- [座標系](../../gamemath/coordinate-systems.md)
