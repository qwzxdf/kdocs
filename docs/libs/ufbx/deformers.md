---
title: ufbx のスキンとブレンドシェイプ
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx のスキンとブレンドシェイプ

キャラクターの腕を曲げたとき肘のまわりの頂点が骨に引きずられて、なめらかに曲がるのがスキニングです。表情を変えるときにあらかじめ作った別の形へ頂点を動かすのが、ブレンドシェイプ（モーフ ターゲット）です。どちらも、メッシュの頂点を動かす仕組みなので、FBX ではメッシュに付く**デフォーマー**として保存されています。

ufbx はデフォーマーを 3 種類サポートします。スキン（ボーンの重み）、ブレンド（ブレンドシェイプ）、キャッシュ（ディスクに書かれた頂点のキャッシュ）です。このページはスキンとブレンドシェイプを GPU スキニングに渡す形まで説明します。

!!! tip "ポイント"
    メッシュの `skin_deformers` が持つクラスター（1 本のボーンの影響の情報）に、`bone_node`（ボーンのノード）と `geometry_to_bone`（逆バインド行列）があります。頂点ごとの重みは影響の大きい順に並んで渡されるので、先頭の 4 つを取って合計が 1 になるよう割り直せば、GPU スキニングに使えます。重みは FBX では正規化が保証されていません。ブレンドシェイプはチャンネルの `target_shape` から、頂点ごとのオフセットを引きます。

!!! info "このページを読む前に"
    - [メッシュ](meshes.md)（頂点・インデックスの取り出し）
    - [ノードと座標系](nodes.md)（ワールド行列）
    - [スキニングとアニメーション](../../3d/skinning-animation.md)（GPU スキニングの考え方）

## デフォーマーの全体像

メッシュに付くデフォーマーは `mesh->skin_deformers`、`blend_deformers`、`cache_deformers` に種類ごとに入っています。全種類をまとめたリスト `mesh->all_deformers` は FBX に書かれた順序を保っています。デフォーマーの順序は結果に影響することがあるので、順序を守って適用したいときはこちらを使います。

## スキン

### ボーン・クラスター・逆バインド行列

スケルトンは普通のノードの階層です。ボーンの属性（`node->bone`）を持つノードが多いですが、ボーンの属性は表示用でスキニングに必須ではありません。

`ufbx_skin_deformer` はメッシュとボーンを結びつけるデフォーマーです。その中の `clusters` がボーン 1 本ごとの影響の情報（クラスター）です。

```cpp
const ufbx_skin_deformer* skin = mesh->skin_deformers[0];

for (const ufbx_skin_cluster* cluster : skin->clusters) {
  const ufbx_node* bone = cluster->bone_node;                 // このクラスターが追従するボーンのノード
  const ufbx_matrix& inverse_bind = cluster->geometry_to_bone;  // 逆バインド行列
  // ボーン配列の添字 = クラスターの添字として、ボーンの行列を並べる
}
```

`cluster->bone_node` はボーンのノードです。`cluster->geometry_to_bone` はメッシュのジオメトリ空間から、バインドしたときのボーン空間への変換で、いわゆる**逆バインド行列**です。バインド ポーズ（スキンを結びつけた時点の姿勢）のときに頂点をボーンのローカル空間に移すために使います。

ほかにも `mesh_node_to_bone`、`bind_to_world`、現在の姿勢のための `geometry_to_world` などが、クラスターにあります。まず `bone_node` と `geometry_to_bone` を押さえれば、基本のスキニングはできます。

### 頂点ごとの重み

頂点がどのボーンにどれだけ影響されるかは、`skin->vertices`（頂点ごとの範囲）と `skin->weights`（重みの本体）に入っています。

```cpp
ufbx_skin_vertex sv = skin->vertices[vertex];                 // vertex はメッシュの頂点番号（インデックスではない）
for (uint32_t i = 0; i < sv.num_weights; ++i) {
  ufbx_skin_weight w = skin->weights[sv.weight_begin + i];
  uint32_t cluster_index = w.cluster_index;                   // skin->clusters の添字
  float weight = (float)w.weight;                             // 重み（正規化は保証されない）
}
```

`ufbx_skin_vertex` は頂点 1 つの重みの範囲を `weight_begin` と `num_weights` で持ちます。`ufbx_skin_weight` はどのクラスターか（`cluster_index`）と重み（`weight`）の組です。重みは**影響の大きい順**に並んでいます。そのため、エンジンが頂点あたりの重みの数に上限（4 や 8）を設けているなら先頭の N 個だけを取れば済みます。

### 4 本までに絞って正規化する

GPU スキニングの頂点は 4 本のボーンの番号と重みを持つのが標準です。次の関数は公式の資料の例をこのサイトの書き方に直したものです。

```cpp
constexpr int kMaxWeights = 4;

struct SkinnedVertex {
  Vector3 position;                                           // 位置
  Vector3 normal;                                             // 法線
  float weights[kMaxWeights] = {};                            // 4 本ぶんの重み（余りは 0）
  uint32_t bones[kMaxWeights] = {};                           // 4 本ぶんのボーン番号（クラスターの添字）
};

SkinnedVertex MakeSkinnedVertex(const ufbx_mesh* mesh, const ufbx_skin_deformer* skin, uint32_t index) {
  SkinnedVertex v;
  ufbx_vec3 p = mesh->vertex_position[index];
  ufbx_vec3 n = mesh->vertex_normal[index];
  v.position = Vector3((float)p.x, (float)p.y, (float)p.z);
  v.normal = Vector3((float)n.x, (float)n.y, (float)n.z);

  uint32_t vertex = mesh->vertex_indices[index];              // インデックスから頂点番号へ。重みは頂点ごとにある
  ufbx_skin_vertex sv = skin->vertices[vertex];
  size_t count = std::min<size_t>(sv.num_weights, kMaxWeights);   // 影響の大きい順なので、先頭の 4 つでよい

  float total = 0.0f;
  for (size_t i = 0; i < count; ++i) {
    ufbx_skin_weight w = skin->weights[sv.weight_begin + i];
    v.bones[i] = w.cluster_index;
    v.weights[i] = (float)w.weight;
    total += v.weights[i];
  }
  if (total > 0.0f) {                                         // 全部ゼロの頂点でゼロ除算しない（資料にない処理）
    for (size_t i = 0; i < count; ++i) v.weights[i] /= total; // 切り捨てた分があるので、合計が 1 になるよう割り直す
  }
  return v;
}
```

重みは FBX では合計が 1 になる保証がありません。また、5 本目以降を捨てると合計が 1 より小さくなります。割り直さないと肘が体の中に縮んだり頂点が原点の方向に引き寄せられたりします。

`mesh->vertex_indices[index]` はインデックスから頂点番号を引く配列です。同じ頂点番号の計算は頂点ごとに同じ結果になるので、`num_vertices` 個の配列に先に計算しておいて、あとで引くほうが速くなります。

重みが負の値、ゼロ、NaN のものを取り除きたいときは `clean_skin_weights` を `true` にします。スキンの頂点データをそもそも作りたくないときは、`skip_skin_vertices` です（頂点の重みが要らずボーンの情報だけを使う場合）。

### スキニングの方式

`skin->skinning_method` はスキンの計算方式です。剛体（rigid）、線形ブレンド（linear）、デュアル クォータニオン、デュアル クォータニオンと線形の混合、の 4 つがあります。混合の方式では頂点ごとに追加の重み（`dq_weight`）が付きます。公式の資料はほとんどの利用者はこの設定を無視してよいと書いています。ゲームの標準の GPU スキニングは線形ブレンドです。

### 現在の姿勢のボーン行列

アニメーションの姿勢でスキニングするとき頂点は、「バインド ポーズ時のジオメトリの空間 → ボーンの空間 → 現在のワールド」と変換します。ボーンごとの行列は現在のボーンのワールド行列と `geometry_to_bone` の積になります。

```cpp
Matrix BoneMatrix(const ufbx_skin_cluster* cluster, const ufbx_node* bone_at_time) {
  Matrix bone_world = ToMatrix(bone_at_time->node_to_world);       // 現在の姿勢でのボーンのワールド
  Matrix inverse_bind = ToMatrix(cluster->geometry_to_bone);       // 逆バインド行列
  return inverse_bind * bone_world;                                // 行ベクトルなので、左から順に掛ける
}
```

`ToMatrix` は[ノードと座標系](nodes.md)にある変換です。行ベクトル規約では先に作用する行列が左に来るので、`inverse_bind * bone_world` と並べます。この式は ufbx の公式の資料にあるものではなく、スキンの一般的な構造から書いた筆者の説明です。座標系を鏡映で変換している場合も ufbx がスキンの行列も一貫して変換しているので、同じ式が使えるはずですが実機で確かめてください。

あらかじめ ufbx に計算させる方法もあります。`evaluate_skinning` を `true` にして読むと `mesh->skinned_position` や `skinned_normal` にスキニング後の頂点が入ります。`ufbx_evaluate_scene` である時刻のシーンを評価すると、その時刻のスキニング済みのメッシュが得られます（[アニメーション](animation.md)）。これは重いのでツールやプレビューで使いゲームの実行時の GPU スキニングには向きません。`mesh->skinned_is_local` が `true` のときは結果がメッシュのローカル空間にあります。ワールドへは `geometry_to_world` を掛けます。

## ブレンドシェイプ

ブレンドシェイプ（モーフ ターゲット）は、基本の形からあらかじめ用意した別の形へ頂点を動かす仕組みです。表情の変化によく使われます。FBX では `ufbx_blend_deformer` の中に複数の**ブレンド チャンネル**があります。

チャンネルは `ufbx_blend_channel` です。ほかのツールにはあまりない機能ですが、FBX のチャンネルは**中間のキーフレーム**（in-between）を持てます。0% から 50%、100% にかけて別々の形を通るという使い方です。`channel->keyframes` がその形のリストです。`target_shape` は最後のキーフレームの形を便利のために直接指すフィールドです。中間のキーフレームを使わないならこれで十分です。

各形 `ufbx_blend_shape` は一部の頂点にだけオフセットを持ちます。`num_offsets` が個数で `offset_vertices` が頂点番号、`position_offsets` が位置のずれです。法線のずれ `normal_offsets` はないかゼロのことが多いです。頂点が形に含まれているかは関数が調べてくれます。

```cpp
constexpr int kMaxBlends = 4;

struct BlendVertex {
  Vector3 position;
  Vector3 normal;
  Vector3 offsets[kMaxBlends] = {};                           // チャンネルごとの、位置のずれ（100% のとき）
};

BlendVertex MakeBlendVertex(const ufbx_mesh* mesh, const ufbx_blend_deformer* blend, uint32_t index) {
  BlendVertex v;
  ufbx_vec3 p = mesh->vertex_position[index];
  ufbx_vec3 n = mesh->vertex_normal[index];
  v.position = Vector3((float)p.x, (float)p.y, (float)p.z);
  v.normal = Vector3((float)n.x, (float)n.y, (float)n.z);

  uint32_t vertex = mesh->vertex_indices[index];              // ブレンドシェイプの頂点番号は、インデックスではなく頂点

  size_t count = std::min<size_t>(blend->channels.count, kMaxBlends);
  for (size_t i = 0; i < count; ++i) {
    const ufbx_blend_shape* shape = blend->channels[i]->target_shape;
    if (shape == nullptr) continue;                           // 壊れたファイルで、理屈の上では欠ける
    ufbx_vec3 o = ufbx_get_blend_shape_vertex_offset(shape, vertex);   // 含まれない頂点は、ゼロが返る
    v.offsets[i] = Vector3((float)o.x, (float)o.y, (float)o.z);
  }
  return v;
}
```

`ufbx_get_blend_shape_vertex_offset` は形に含まれない頂点にはゼロのベクトルを返します。そのため、頂点ごとに呼ぶだけで済みます。公式の例でも `target_shape` が欠けることがあり得るため、`assert` で確かめています。

実行時にはチャンネルの**重み**で、オフセットを混ぜます。`channel->weight` が現在の重みで `ufbx_evaluate_blend_weight` でアニメーションの時刻ごとの重みを求められます。位置は `基本の位置 + Σ（重み × オフセット）` です。`ufbx_add_blend_shape_vertex_offsets` は重みを指定して頂点の配列にオフセットを足す関数です。デフォーマー全体に足す `ufbx_add_blend_vertex_offsets` は現在のアニメーションの重みに依存します。

## キャッシュ デフォーマー

`cache_deformers` は頂点の動きを外部ファイル（ジオメトリ キャッシュ）に書き出したものです。重い水や布のシミュレーションの結果が、これで保存されます。`ufbx_load_geometry_cache` でメタデータを読み `ufbx_read_geometry_cache_vec3` などで 1 フレームずつ読み `ufbx_sample_geometry_cache_vec3` で時刻を指定して補間します。キャッシュは巨大になるので `ufbx_load_geometry_cache` はデータを読まずメタデータだけを読みます。ゲームのキャラクターのアニメーションでは、ほとんど使いません。ここでは、これ以上は解説しません。

## よくあるミス

??? failure "頂点あたりの重みを 4 つに切るだけで、合計が 1 にならず体が縮む"
    切り捨てたぶんだけ合計が 1 を下回ります。残した重みの合計で割って正規化し直します。

??? failure "重みをインデックスの番号で引いて、別の頂点の重みになる"
    スキンの重みは頂点ごとです。`mesh->vertex_indices[index]` で頂点番号に直してから `skin->vertices[...]` を引きます。

??? failure "全部ゼロの重みの頂点を割り算して、NaN が出る"
    ゼロの合計では割らずルートのボーンに重みを 1 つ与えるといった代わりの扱いを決めます。

??? failure "クラスターの添字とボーンの配列の添字がずれる"
    重みの `cluster_index` は `skin->clusters` の添字です。ゲームのボーン配列をクラスターの順に作れば、そのまま使えます。別の順で作るなら変換表を作ります。

??? failure "逆バインド行列をワールドの行列として使ってしまう"
    `geometry_to_bone` はジオメトリからボーンへの変換です。現在のボーンのワールド行列と掛けて、はじめてスキニングの行列になります。

## 関連ページ

- [ufbx（目次）](index.md)
- [メッシュ](meshes.md)
- [アニメーション](animation.md)
- [スキニングとアニメーション](../../3d/skinning-animation.md)

## 参考資料

- ufbx 公式ドキュメント「Deformers」: <https://ufbx.github.io/elements/deformers/>
- ufbx のヘッダー `ufbx.h`（`ufbx_skin_deformer`、`ufbx_skin_cluster`、`ufbx_skin_weight`、`ufbx_skin_vertex`、`ufbx_blend_*`、ジオメトリ キャッシュの関数のコメント）: <https://github.com/ufbx/ufbx>

公式ドキュメントの「Deformers」の全文とヘッダーの該当部分を読んで書きました。デュアル クォータニオンの重みの使い方、ブレンド チャンネルの中間キーフレームの補間の式、`ufbx_get_skin_vertex_matrix` の引数は読めた範囲では確認できておらず解説していません。現在の姿勢のボーン行列の式は資料にある式ではなく、筆者の補足です。このページのコードはコンパイルしていません。
