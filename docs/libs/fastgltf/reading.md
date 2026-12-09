---
title: fastgltf のデータの取り出し方
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# fastgltf のデータの取り出し方

fastgltf は**アクセサー（accessor）からのデータの取り出し**をヘルパー関数で簡単にしてくれます。型の変換・`byteStride`・正規化をライブラリが処理します。このページは頂点・インデックス・ノード・マテリアル・アニメーションを SimpleMath の型で取り出す方法をまとめます。番号で配列を引く考え方は[glTF の構造](../tinygltf/structure.md)と同じです。

!!! tip "ポイント"
    - <strong>メッシュの描画単位は `Primitive`</strong>。<strong>`findAttribute("POSITION")` で頂点属性の accessor の番号</strong>を得る。
    - `fastgltf::iterateAccessor<T>(asset, accessor, 関数)` で 1 要素ずつ `copyFromAccessor<T>(asset, accessor, 出力先)` でまとめてコピー（[アクセサー ツール](tools.md)）。
    - 型は `fastgltf::math::fvec3` など。SimpleMath の `Vector3` には成分を写す（または要素の特性を定義）。
    - ノードの変換は `getTransformMatrix`（TRS または行列を 4×4 に）。シーン全体なら `iterateSceneNodes`。
    - `std::optional` の参照は `.has_value()` を確認してから使う。
    - 画像は自分でデコード（`stb_image`）。

!!! info "このページを読む前に"
    - [fastgltf（高速な glTF 読み込み）](index.md)（このセクション全体の地図と、読む順番）
    - [3D モデルの読み込みライブラリの選び方](../model-loading.md)（3D モデルの読み込みの選び方）

## 頂点を取り出す

```cpp
#include <fastgltf/tools.hpp>
#include <SimpleMath.h>
using namespace DirectX::SimpleMath;

struct Vertex {
  Vector3 position;
  Vector3 normal;
  Vector2 uv;
};

bool ReadPrimitive(const fastgltf::Asset& asset, const fastgltf::Primitive& primitive,
                   std::vector<Vertex>& vertices, std::vector<uint32_t>& indices) {
  auto position_it = primitive.findAttribute("POSITION");
  if (position_it == primitive.attributes.end()) return false;

  const fastgltf::Accessor& position_accessor = asset.accessors[position_it->accessorIndex];
  vertices.resize(position_accessor.count);

  fastgltf::iterateAccessorWithIndex<fastgltf::math::fvec3>(
      asset, position_accessor, [&](fastgltf::math::fvec3 p, size_t i) {
        vertices[i].position = Vector3(p.x(), p.y(), p.z());
      });

  if (auto it = primitive.findAttribute("NORMAL"); it != primitive.attributes.end()) {
    fastgltf::iterateAccessorWithIndex<fastgltf::math::fvec3>(
        asset, asset.accessors[it->accessorIndex], [&](fastgltf::math::fvec3 n, size_t i) {
          vertices[i].normal = Vector3(n.x(), n.y(), n.z());
        });
  }

  if (auto it = primitive.findAttribute("TEXCOORD_0"); it != primitive.attributes.end()) {
    fastgltf::iterateAccessorWithIndex<fastgltf::math::fvec2>(
        asset, asset.accessors[it->accessorIndex], [&](fastgltf::math::fvec2 uv, size_t i) {
          vertices[i].uv = Vector2(uv.x(), uv.y());
        });
  }

  if (primitive.indicesAccessor.has_value()) {
    const fastgltf::Accessor& index_accessor = asset.accessors[primitive.indicesAccessor.value()];
    indices.resize(index_accessor.count);
    fastgltf::copyFromAccessor<uint32_t>(asset, index_accessor, indices.data());
  }
  return true;
}
```

| 関数・型 | 意味 |
| --- | --- |
| **`primitive.findAttribute("POSITION")`** | 属性名 → accessor の番号（`attributes` の中を探す）。見つからなければ `end()` |
| `it->accessorIndex` | accessor の番号（`std::size_t`） |
| `asset.accessors[番号]` | accessor |
| `iterateAccessorWithIndex<T>(asset, accessor, 関数)` | 各要素を `T` 型に変換して、関数に渡す（要素の番号つき） |
| `iterateAccessor<T>` | 番号なし版 |
| `copyFromAccessor<T>(asset, accessor, dst)` | 全要素を `dst` にまとめてコピー（インデックスなどそのまま使う型） |
| `fastgltf::math::fvec3` など | fastgltf の小さなベクトル型（`.x()`・`.y()`・`.z()`） |
| `primitive.indicesAccessor` | インデックスの accessor の番号（`std::optional`） |

ライブラリが `byteStride`・`componentType`（`unsigned short` → `uint32_t`）・正規化（`normalized`）を自動で処理します（tinygltf では、自分で書いた部分）。

!!! note "バージョン差に注意"
    ベクトル型は古い版では `glm`（`glm::vec3`）、新しい版では独自の `fastgltf::math` です。SimpleMath の型を直接渡すには、`fastgltf::ElementTraits<Vector3>` を特殊化します。DirectXMath 用の `fastgltf/dxmath_element_traits.hpp` も用意されています。くわしくは[アクセサー ツール](tools.md#element-traits)にあります。

## インデックスがないとき

**`indicesAccessor` が `std::nullopt`**（インデックスなし）の場合は、頂点を順に 3 つずつ三角形にします。

```cpp
if (!primitive.indicesAccessor.has_value()) {
  indices.resize(vertices.size());
  std::iota(indices.begin(), indices.end(), 0u);
}
```

## ノードの階層 {#nodes}

```cpp
void Traverse(const fastgltf::Asset& asset, size_t node_index, const Matrix& parent_world,
              std::vector<DrawItem>& out) {
  const fastgltf::Node& node = asset.nodes[node_index];

  fastgltf::math::fmat4x4 local = fastgltf::getTransformMatrix(node);
  Matrix local_matrix;
  std::memcpy(&local_matrix, local.data(), sizeof(Matrix));

  Matrix world = local_matrix * parent_world;

  if (node.meshIndex.has_value()) {
    out.push_back({node.meshIndex.value(), world});
  }
  for (size_t child : node.children) {
    Traverse(asset, child, world, out);
  }
}

void LoadScene(const fastgltf::Asset& asset, std::vector<DrawItem>& out) {
  size_t scene_index = asset.defaultScene.value_or(0);
  for (size_t root : asset.scenes[scene_index].nodeIndices) {
    Traverse(asset, root, Matrix::Identity, out);
  }
}
```

- **`node.transform`**: TRS か行列の `std::variant`。`getTransformMatrix(node)`（公式のガイドにある名前）で、4×4 行列に統一
- 行列の並び: glTF は列優先。SimpleMath の行優先（行ベクトル規約）にそのまま `memcpy` できる（[tinygltf の取り出し方](../tinygltf/reading.md)と同じ理由）。左手系へはルートに X 反転の行列を掛ける（[glTF の基本と規約](../tinygltf/gltf-basics.md#to-left-handed)）
- `node.meshIndex`: `std::optional<size_t>`。`has_value()` を確認
- `node.children`: 子ノードの番号（`size_t` の配列）
- **`world = local * parent_world`: 行ベクトル規約での 子 × 親**
- `asset.defaultScene.value_or(0)`: 既定のシーン、なければ 0 番

`Options::DecomposeNodeMatrices` を指定するとノードの行列を TRS に分解して持ちます（アニメーションで、TRS が必要なとき）。

## マテリアル・テクスチャ

```cpp
const fastgltf::Material& material = asset.materials[primitive.materialIndex.value()];

const auto& pbr = material.pbrData;
Vector4 base_color(pbr.baseColorFactor[0], pbr.baseColorFactor[1], pbr.baseColorFactor[2], pbr.baseColorFactor[3]);
float metallic = pbr.metallicFactor;
float roughness = pbr.roughnessFactor;

if (pbr.baseColorTexture.has_value()) {
  size_t texture_index = pbr.baseColorTexture->textureIndex;
  const fastgltf::Texture& texture = asset.textures[texture_index];
  size_t image_index = texture.imageIndex.value();
  const fastgltf::Image& image = asset.images[image_index];
}
```

- **`primitive.materialIndex`**: `std::optional<size_t>`（マテリアルなしもある）
- `material.pbrData`: メタリック・ラフネスのデータ
- `baseColorTexture`: `std::optional`。`->textureIndex`（`textures` の番号）
- `texture.imageIndex`: `images` の番号（`std::optional`）
- `texture.samplerIndex`: `samplers` の番号
- `material.normalTexture`・`occlusionTexture`・`emissiveTexture`: 同様（`std::optional`）

### 画像の実体

`image.data` は`std::variant`で場所かメモリを持ちます。

```cpp
std::visit(fastgltf::visitor{
    [&](const fastgltf::sources::URI& uri) {
      std::filesystem::path path = base_directory / uri.uri.fspath();
      LoadImageFile(path);
    },
    [&](const fastgltf::sources::Array& array) {
      DecodeImage(array.bytes.data(), array.bytes.size());
    },
    [&](const fastgltf::sources::BufferView& view) {
      const fastgltf::BufferView& bv = asset.bufferViews[view.bufferViewIndex];
      const fastgltf::Buffer& buffer = asset.buffers[bv.bufferIndex];
      // buffer の中の、bv.byteOffset から bv.byteLength バイトが画像
    },
    [](auto&) {},
}, image.data);
```

- `URI`: 外部ファイル（`.png` など）の場所
- `Array`: メモリ上のバイト列（`LoadExternalImages` や base64 の埋め込み）
- `BufferView`: `.glb` の中に埋め込まれた画像

デコードは `stb_image`（`stbi_load_from_memory`）などで自分で行います（[ImGui のテクスチャ](../imgui/textures.md)）。色の空間（sRGB かリニアか）は tinygltf と同じです（[PBR](../../3d/pbr.md)）。

## アニメーション

```cpp
const fastgltf::Animation& animation = asset.animations[0];

for (const fastgltf::AnimationChannel& channel : animation.channels) {
  const fastgltf::AnimationSampler& sampler = animation.samplers[channel.samplerIndex];

  std::vector<float> times(asset.accessors[sampler.inputAccessor].count);
  fastgltf::copyFromAccessor<float>(asset, asset.accessors[sampler.inputAccessor], times.data());

  if (channel.path == fastgltf::AnimationPath::Rotation) {
    fastgltf::iterateAccessor<fastgltf::math::fvec4>(
        asset, asset.accessors[sampler.outputAccessor], [&](fastgltf::math::fvec4 q) {
          Quaternion rotation(q.x(), q.y(), q.z(), q.w());
        });
  }

  size_t target_node = channel.nodeIndex.value();
}
```

- **`channel.samplerIndex`**: そのアニメーションの `samplers` の番号
- `channel.nodeIndex`: 動かすノードの番号（`std::optional`）
- `channel.path`: `Translation` / `Rotation` / `Scale` / `Weights`
- `sampler.inputAccessor` / `outputAccessor`: 時刻・値の accessor の番号
- `sampler.interpolation`: `Linear` / `Step` / `CubicSpline`

クォータニオンは `(x, y, z, w)` で SimpleMath と同じ並びです。ノードの値は変換せずルートの X 反転の行列でまとめて反転します（[glTF の基本と規約](../tinygltf/gltf-basics.md#to-left-handed)）。補間は `Slerp`（[回転](../../gamemath/rotation.md)）。

## スキン

```cpp
const fastgltf::Skin& skin = asset.skins[node.skinIndex.value()];
std::vector<size_t> joints(skin.joints.begin(), skin.joints.end());

std::vector<Matrix> inverse_bind(skin.joints.size());
fastgltf::copyFromAccessor<fastgltf::math::fmat4x4>(
    asset, asset.accessors[skin.inverseBindMatrices.value()], inverse_bind.data());
```

**頂点の `JOINTS_0` の値は `skin.joints` の位置**（ノード番号ではない）、という点は tinygltf と同じです（[スキニング](../../3d/skinning-animation.md)）。

## 頂点属性をすべて調べる {#attributes}

ここまでは `POSITION`・`NORMAL`・`TEXCOORD_0` と名前を決めて探しました。`Primitive::attributes` は属性の名前とアクセサー番号の組を並べた配列なので、モデルがどの属性を持つかを調べてから、頂点の形を決めることもできます。

```cpp
// このプリミティブが持つ頂点属性を列挙する（読み込みの診断や、頂点レイアウトを決める材料）。
for (const auto& attribute : primitive.attributes) {
  const fastgltf::Accessor& accessor = asset.accessors[attribute.accessorIndex];
  std::println("{}: {} 個, 型 {}, 成分 {}", std::string_view(attribute.name), accessor.count,
               static_cast<int>(accessor.type), static_cast<int>(accessor.componentType));
}
```

`TANGENT` は 4 成分で `w` が従接線の向き（`+1` か `-1`）を表します。`COLOR_0` は 3 成分か 4 成分で、成分の型が `float` か正規化された `unsigned byte` / `unsigned short` です。`iterateAccessor<fvec4>` で受ければ正規化された整数は自動で 0 から 1 の `float` になります。`JOINTS_0` と `WEIGHTS_0` はスキニング用で、`JOINTS_0` は `unsigned byte` か `unsigned short` の 4 成分、`WEIGHTS_0` は 4 成分の `float`、または正規化された整数です。`primitive.type`（`PrimitiveType`）は既定で `Triangles` ですが、`TriangleStrip` や `Lines` のこともあるので、三角形のリストとして扱う前に確認します。

## モーフ ターゲット {#morph-targets}

`primitive.targets` はモーフ ターゲットごとの属性の配列です。各ターゲットは `POSITION`・`NORMAL`・`TANGENT` の「基準からの差分」のアクセサーを持ちます。最終的な頂点は基準の頂点にウェイトを掛けた差分を足したものです。ウェイトの初期値は `mesh.weights` にありノードの `weights` が上書きできます。アニメーションの `AnimationPath::Weights` で時間とともに変わります。

```cpp
// 1 つ目のモーフ ターゲットの位置の差分を読む例。
if (!primitive.targets.empty()) {
  const auto& target = primitive.targets[0];
  auto it = std::find_if(target.begin(), target.end(), [](const fastgltf::Attribute& a) {
    return std::string_view(a.name) == "POSITION";
  });
  if (it != target.end()) {
    std::vector<fastgltf::math::fvec3> deltas(asset.accessors[it->accessorIndex].count);
    fastgltf::copyFromAccessor<fastgltf::math::fvec3>(asset, asset.accessors[it->accessorIndex],
                                                      deltas.data());
  }
}
```

## カメラとライト {#cameras-lights}

`asset.cameras` の要素は `Camera` で `std::variant` の `Perspective`（`aspectRatio`・`yfov`・`zfar`・`znear`）か `Orthographic`（`xmag`・`ymag`・`zfar`・`znear`）です。`zfar` は省略できて無限遠の射影を意味します。DirectX の左手系の射影行列は、DirectXMath の `LH` 関数で作り直します（glTF の行列をそのまま使いません）。

`KHR_lights_punctual` を `Parser` に教えると `asset.lights` に `Light` が入ります。`type` は `Directional`・`Spot`・`Point` で `color` は線形の RGB、`intensity` は点とスポットがカンデラ、方向光はルクスです。`range` は省略でき省略は無限を意味します。スポットは `innerConeAngle` と `outerConeAngle` を持ちます。ライトはノードの `lightIndex` で結ばれます。

## 完成形：DX11 向けに 1 メッシュを組む {#complete}

ここまでの部品を組み合わせて、1 つのメッシュを DX11 の頂点バッファとインデックス バッファ向けの配列に変換する完成形を示します。コンパイルしていません。

```cpp
#include <cstdint>
#include <numeric>
#include <vector>

#include <fastgltf/core.hpp>
#include <fastgltf/tools.hpp>
#include <fastgltf/types.hpp>
#include <SimpleMath.h>

using DirectX::SimpleMath::Vector2;
using DirectX::SimpleMath::Vector3;
using DirectX::SimpleMath::Vector4;

// GPU に送る頂点。入力レイアウトと同じ並びにする。
struct Vertex {
  Vector3 position;  // メートル
  Vector3 normal;    // 長さ 1
  Vector2 uv;        // 左上原点（DirectX と同じ）
  Vector4 tangent;   // xyz = 接線、w = 従接線の向き（±1）
};

struct MeshData {
  std::vector<Vertex> vertices;
  std::vector<std::uint32_t> indices;
  std::size_t material = 0;  // asset.materials の番号（なければ 0）
};

// 1 つのプリミティブを MeshData にする。三角形リスト以外は未対応で false。
bool BuildPrimitive(const fastgltf::Asset& asset, const fastgltf::Primitive& primitive,
                    MeshData& out) {
  // 三角形のリスト以外（ストリップなど）は、ここでは扱わない。
  if (primitive.type != fastgltf::PrimitiveType::Triangles) return false;

  // POSITION は、仕様で必須。ないファイルは壊れているので、はじく。
  auto position = primitive.findAttribute("POSITION");
  if (position == primitive.attributes.end()) return false;
  const fastgltf::Accessor& position_accessor = asset.accessors[position->accessorIndex];

  out.vertices.assign(position_accessor.count, Vertex{});  // 全属性を 0 で初期化

  fastgltf::iterateAccessorWithIndex<fastgltf::math::fvec3>(
      asset, position_accessor, [&](fastgltf::math::fvec3 p, std::size_t i) {
        out.vertices[i].position = Vector3(p.x(), p.y(), p.z());
      });

  // 法線がなければ、0 のまま。ライティングが黒くなるので、必要なら後で計算する。
  if (auto it = primitive.findAttribute("NORMAL"); it != primitive.attributes.end()) {
    fastgltf::iterateAccessorWithIndex<fastgltf::math::fvec3>(
        asset, asset.accessors[it->accessorIndex], [&](fastgltf::math::fvec3 n, std::size_t i) {
          out.vertices[i].normal = Vector3(n.x(), n.y(), n.z());
        });
  }
  if (auto it = primitive.findAttribute("TEXCOORD_0"); it != primitive.attributes.end()) {
    fastgltf::iterateAccessorWithIndex<fastgltf::math::fvec2>(
        asset, asset.accessors[it->accessorIndex], [&](fastgltf::math::fvec2 uv, std::size_t i) {
          out.vertices[i].uv = Vector2(uv.x(), uv.y());
        });
  }
  if (auto it = primitive.findAttribute("TANGENT"); it != primitive.attributes.end()) {
    fastgltf::iterateAccessorWithIndex<fastgltf::math::fvec4>(
        asset, asset.accessors[it->accessorIndex], [&](fastgltf::math::fvec4 t, std::size_t i) {
          out.vertices[i].tangent = Vector4(t.x(), t.y(), t.z(), t.w());
        });
  }

  // インデックスは任意。ないときは 0, 1, 2, ... の連番（頂点を 3 つずつ三角形にする）。
  if (primitive.indicesAccessor.has_value()) {
    const fastgltf::Accessor& index_accessor = asset.accessors[*primitive.indicesAccessor];
    out.indices.resize(index_accessor.count);
    // unsigned byte / short / int のどれでも、uint32_t に広げてコピーされる。
    fastgltf::copyFromAccessor<std::uint32_t>(asset, index_accessor, out.indices.data());
  } else {
    out.indices.resize(out.vertices.size());
    std::iota(out.indices.begin(), out.indices.end(), 0u);
  }

  // 左手系へ変換するときは、三角形の巻き順を入れ替える（0,1,2 を 0,2,1 に）。
  // ルートの X 反転の行列でまとめて変換する方式なら、ここは要らない（前のページを参照）。

  out.material = primitive.materialIndex.value_or(0);
  return true;
}
```

`indices` を読んだあとの値は `vertices.size()` 未満でなければなりません。壊れたファイルを守るならここで範囲を確かめます。`fastgltf::validate` を先にかけていればアクセサー自体の範囲は確認できますが、インデックスの値の範囲は別の話です。

## まとめ方

- **プリミティブごとに `MeshData`**: 1 プリミティブ ＝ 1 回の描画
- テクスチャは番号の表で重複を避ける: 同じ `textures[i]` を一度だけ作る
- `Asset` は変換後に捨てる: メモリを節約
- 非同期ロード: `Parser` と `Asset` は別スレッドで読み込める（スレッドごとに `Parser`）
- ゲーム用の形式にビルド時に変換: 開発中は glTF、製品は独自のバイナリ（[ベイク](../../optimize/baking.md)）

## よくあるミス

??? failure "`std::optional` の参照を `.has_value()` を確認せず `.value()` する"
    **値がないと例外**（`bad_optional_access`）です。

??? failure "accessor の型と `iterateAccessor<T>` の `T` が合わずコンパイルエラー"
    要素の型（`VEC3` なら3 成分の型）を指定します。SimpleMath の型はそのままでは使えません（`fastgltf::math` の型で受けて、写す）。

??? failure "インデックスなしのメッシュを `indicesAccessor.value()` で読んで落ちる"
    インデックスは省略可能です。

??? failure "画像が `URI` のままで、デコードを忘れる"
    `LoadExternalImages`、または自分で読み込んでデコードします。

??? failure "関数の名前がバージョンで違いコンパイルできない"
    使っている版のヘッダー（`fastgltf/tools.hpp`・`math.hpp`）を確認します。0.x の記事の `getLocalTransformMatrix` などはそのままでは通りません。

## 参考資料

- fastgltf 公式ドキュメント（Accessor tools、Usage Guide、API）: <https://fastgltf.readthedocs.io/>
- このページのコードはコンパイルしていません。`Attribute` の名前の型やアニメーションの型の細部は、使う版のヘッダーで確かめてください

## 関連ページ

- [fastgltf（目次）](index.md)
- [特徴と最小の読み込み](quickstart.md)
- [glTF の構造](../tinygltf/structure.md)
- [tinygltf のデータの取り出し方](../tinygltf/reading.md)
- [メッシュとテクスチャ](../../3d/mesh-textures.md)
- [スキニングとアニメーション](../../3d/skinning-animation.md)
