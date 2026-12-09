---
title: FBX のノード変換の中身
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX のノード変換の中身

普段は `node->node_to_world` を読めば足りるので、このページは読まなくても ufbx は使えます。ただし、FBX のノードの変換がなぜ「位置・回転・拡大縮小」の 3 つで済まないのか、ufbx の `adjust_*` が何なのかを知りたいときのために FBX の内部の考え方をまとめます。公式の資料もこの内容は高度な用途だけで必要になると書いています。

!!! tip "ポイント"
    FBX のノードの変換は平行移動・回転・拡大縮小に回転のオフセットとピボット、事前回転と事後回転、拡大縮小のオフセットとピボットを加えた変換の連鎖です。ufbx はこれを `local_transform` にまとめて渡します。`adjust_*` は座標系の変換のために ufbx が足す補正の変換で、`space_conversion` に `ADJUST_TRANSFORMS` か `MODIFY_GEOMETRY` を選んだときだけ関わります。

!!! info "このページを読む前に"
    - [ノードと座標系](nodes.md)（`space_conversion`・ジオメトリ変換・ピボット）

## 変換の連鎖

FBX のノードの変換は次のプロパティで決まります。

`Lcl Translation`、`Lcl Rotation`（オイラー角）、`Lcl Scaling` が基本の 3 つです。`RotationOrder` がオイラー角の回転の順序を決めます。`RotationOffset` と `RotationPivot` は回転のオフセットと中心、`ScalingOffset` と `ScalingPivot` は拡大縮小のオフセットと中心です。`PreRotation` は `Lcl Rotation` の前に掛ける回転で、順序は常に XYZ です。`PostRotation` は後に掛ける回転の逆で同じく XYZ です。

これらを組み合わせた変換の式は次のとおりです。FBX SDK と Maya の式です（[FBX SDK のノードと変換](../fbxsdk/transforms.md)も参照）。

```
World = Parent * T * Roff * Rp * Rpre * R * Rpost^-1 * Rp^-1 * Soff * Sp * S * Sp^-1
```

右から順に作用します。ベクトルは先に拡大縮小され次に回転し、最後に平行移動されます。

```cpp
// 公式の資料の get_transform() にならった、概念を示す疑似コード（コンパイルしていない）
Matrix GetTransform(const FbxNodeProps& n) {
  return Parent * Translate(n.t) * Translate(n.rotation_offset) * Translate(n.rotation_pivot)
       * Rotate(n.pre_rotation) * RotateByOrder(n.rotation, n.order) * Inverse(Rotate(n.post_rotation))
       * Inverse(Translate(n.rotation_pivot)) * Translate(n.scaling_offset)
       * Translate(n.scaling_pivot) * Scale(n.scale) * Inverse(Translate(n.scaling_pivot));
}
```

これを毎回自分で書く必要はありません。ufbx の `node_to_parent` がこの結果を持っています。

## ufbx の補正の変換

座標系や単位を変換するとき `ADJUST_TRANSFORMS` では変換をルートに集めず各ノードの補正の変換に分散します。補正は `adjust_pre_rotation`、`adjust_pre_scale`、`adjust_translation_scale`、`adjust_pre_translation`、`adjust_post_scale`、`adjust_post_rotation` です。ノードが補正を持つとき `has_adjust_transform` が `true` になります。

補正を適用するのはいつも安全です。補正を含めた変換の式でも拡大縮小の補正 `adjust_translation_scale` は、平行移動の部分にだけ掛かります。ただし、補正を含めた式の厳密な形は公式の資料では、`ufbxi_get_transform()` のソースを読むように案内されています。位置・回転・拡大縮小を別々に出したいときも同様です。自前で再計算するより `ufbx_node` の行列と `local_transform` を使うのが現実的です。

## ジオメトリの変換

ジオメトリだけの変換も同じように 3 つのプロパティです。`GeometricTranslation`、`GeometricScaling`、`GeometricRotation`（順序は XYZ）。ノードの中身だけを動かし子には伝わりません。これを行列にしたものが `geometry_to_node` です。3ds Max の式では `World = Parent * T * R * S * OT * OR * OS` の最後の 3 つ（オブジェクト オフセット）に当たります。

## よくあるミス

??? failure "FBX の変換の式を自分で実装して、ピボットや事前回転が抜ける"
    ufbx の `node_to_parent` と `local_transform` を使います。

## 関連ページ

- [ufbx（目次）](index.md)
- [ノードと座標系](nodes.md)
- [FBX SDK のノードと変換](../fbxsdk/transforms.md)

## 参考資料

- ufbx 公式ドキュメント「Node Transforms」: <https://ufbx.github.io/fbx/node-transforms/>
- Autodesk「Computing Transformation Matrices」（FBX SDK ドキュメント）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-Developer-Help/files/nodes_and_scene_graph/fbx_nodes/FBX_Developer_Help_nodes_and_scene_graph_fbx_nodes_computing_transformation_matrix_html.html>

ufbx の公式ドキュメントのこのページは、要約を通して読みました。式は Autodesk のページのものです。`adjust_*` 各項目が変換の式のどこに入るかの厳密な位置は、読めておらず解説していません。擬似コードはコンパイルしていません。
