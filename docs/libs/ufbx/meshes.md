---
title: ufbx のメッシュ
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx のメッシュ

GPU が描く三角形の頂点は「位置・法線・UV」が 1 つにまとまった形をしています。一方、FBX のメッシュは制作ツールの都合で作られた多角形の集まりです。位置・法線・UV がそれぞれ別のインデックスで管理されています。四角形も 5 角形もあります。この 2 つの形のずれを埋めるのが、メッシュを取り出す仕事のほとんどです。

このページは ufbx のメッシュの用語（頂点・インデックス・面）から始めて、面を回して属性を読む方法、三角形化、頂点の重複の除去、マテリアルごとの分割を完成形のコードまでたどります。そのあと UV セットと頂点カラー、面と辺の属性、ufbx が提供するトポロジーと法線の補助関数、壊れたファイルを読むときの設定を説明します。

!!! tip "ポイント"
    ufbx の「頂点」は位置、「インデックス」は頂点に UV・法線・色が付いた 1 つの組、「面」は連続したインデックスの範囲です。属性は `vertex_position`・`vertex_normal`・`vertex_uv` のように別々の `indices` と `values` を持ち `mesh->vertex_normal[index]` で引きます。GPU に渡すには `ufbx_triangulate_face` で三角形にして、`ufbx_generate_indices` で重複をまとめます。マテリアルで分けるなら `material_parts` を使いノードごとのマテリアルは `node->materials` から読みます。

!!! info "このページを読む前に"
    - [FBX と ufbx の基本](quickstart.md)（読み込みとリストの形）
    - [ノードと座標系](nodes.md)（座標系の変換とメッシュの行列）
    - [メッシュとテクスチャ](../../3d/mesh-textures.md)（頂点バッファ・インデックスバッファの形）

## 頂点・インデックス・面

ufbx のメッシュ `ufbx_mesh` は 3 つの用語で整理されています。

**頂点**は位置です。**インデックス**は頂点に UV、法線、頂点カラーといった属性を組み合わせた 1 つの組です。**面**は連続したインデックスの範囲で、1 つの平面の多角形を作ります。

1 つの頂点が複数の面に使われることがあります。立方体の角の頂点は 3 つの面で共有されますが、面ごとに法線の向きが違います。そこでインデックスは面ごとに別のものが 3 つ作られて、それぞれが同じ頂点を指しつつ別の法線を持ちます。

数は次のように持たれます。`num_vertices` は位置の異なる頂点の数です。`num_indices` は面の角の数の合計で四角形 1 つなら 4 です。`num_faces` は面の数です。`num_triangles` は全部を三角形に分けたときの三角形の数で `max_face_triangles` は、1 つの面から出る三角形の最大数です。

`mesh->faces` は面のリストです。各 `ufbx_face` は `index_begin`（最初のインデックス）と `num_indices`（角の数）を持ちます。面 `f` の角 `i` のインデックスは `f.index_begin + i` です。

## 属性を読む

位置・法線・UV などの属性は `vertex_` で始まる名前のフィールドに入っています。どれもインデックスの配列 `indices` と値の配列 `values` を持ちます。インデックス `index` の値は `values[indices[index]]` で引けます。

```cpp
ufbx_vec3 normal = mesh->vertex_normal.values[mesh->vertex_normal.indices[index]];  // 素の書き方
ufbx_vec3 same   = ufbx_get_vertex_vec3(&mesh->vertex_normal, index);                // 同じ結果を返す関数
ufbx_vec3 again  = mesh->vertex_normal[index];                                       // C++ の添字（範囲を検査する）
```

3 つとも同じ値を返します。インデックスを 2 段で引く間違いが多いので、C++ では添字の `mesh->vertex_normal[index]` が楽です。

主な属性は `vertex_position`（位置）、`vertex_normal`（法線）、`vertex_uv`（UV）、`vertex_tangent`（接線）、`vertex_bitangent`（従接線）、`vertex_color`（頂点カラー）、`vertex_crease`（クリース）です。それぞれ `exists` でそのデータがあるかどうかを確かめられます。ない属性を引くと不正な読み出しになるので、`exists` を見てから使います。

法線がないメッシュには読み込みオプションの `generate_missing_normals` を `true` にすると、ufbx が法線を作ります。作られたかどうかは `mesh->generated_normals` で分かります。

### 面を回して多角形を取り出す

最も素直な読み方は面を回して、角ごとに属性を引く形です。

```cpp
for (const ufbx_face& face : mesh->faces) {
  for (uint32_t corner = 0; corner < face.num_indices; ++corner) {
    uint32_t index = face.index_begin + corner;               // 面は連続したインデックスで決まる

    ufbx_vec3 position = mesh->vertex_position[index];
    ufbx_vec3 normal = mesh->vertex_normal[index];
    ufbx_vec2 uv = mesh->vertex_uv[index];
    // ここで、角 1 つ分のデータが使える
  }
}
```

この形は面が 3 角形か 4 角形かそれ以上かを問いません。そのまま GPU に渡せるわけではないので、三角形に分けます。

## 三角形にする

`ufbx_triangulate_face` は面を三角形に分割してそのインデックスを書き出します。

```cpp
std::vector<uint32_t> tri_indices(mesh->max_face_triangles * 3);   // 作業用。最大の面が入る大きさ

for (const ufbx_face& face : mesh->faces) {
  uint32_t num_tris = ufbx_triangulate_face(tri_indices.data(), tri_indices.size(), mesh, face);
  for (uint32_t i = 0; i < num_tris * 3; ++i) {
    uint32_t index = tri_indices[i];                          // 三角形の角が、元のインデックスの番号で並ぶ
    // index を使って、属性を引く
  }
}
```

戻り値はできた三角形の数です。書き出されるインデックスは元のメッシュの「インデックス」の番号なので、そのまま `mesh->vertex_position[index]` と引けます。

出力のバッファの大きさは `(face.num_indices - 2) * 3` 個で足ります（四角形なら 6 個）。ただし、`mesh->max_face_triangles * 3` を確保しておけばどの面にも十分です。足りないバッファを渡すと三角形が途中までしか書かれないので、小さく切らないでください。

多角形をどう三角形に分けるかは ufbx が決めます。内部の方式は公式の資料に書かれていません。

## GPU 用の頂点バッファを作る

三角形にしたインデックスごとに位置・法線・UV を 1 つの頂点にまとめて並べると、GPU に渡せる形になります。このままでは同じ頂点がいくつもの三角形で重複するので、`ufbx_generate_indices` で重複をまとめます。次の完成形は公式の資料の例をこのサイトの型（SimpleMath の `Vector3` など）に直したものです。

```cpp
struct Vertex {
  Vector3 position;                                           // 位置
  Vector3 normal;                                             // 法線
  Vector2 uv;                                                 // UV（V は反転済み）
};

struct MeshPart {
  std::vector<Vertex> vertices;                               // 重複を除いた頂点
  std::vector<uint32_t> indices;                              // 三角形のインデックス（3 つで 1 枚）
  int material_index;                                         // このパーツのマテリアル（mesh->materials の添字）
};
```

`MeshPart` をマテリアルごとに 1 つ作ります。ゲームではマテリアルが違えば別の描画コールにするので、メッシュをマテリアルで分けておくのが普通です。ufbx はこれに必要な情報を `material_parts` として渡してくれます。

```cpp
MeshPart ConvertPart(const ufbx_mesh* mesh, const ufbx_mesh_part& part) {
  std::vector<Vertex> vertices;
  std::vector<uint32_t> tri_indices(mesh->max_face_triangles * 3);

  for (uint32_t face_index : part.face_indices) {             // このマテリアルを使う面だけを回る
    ufbx_face face = mesh->faces[face_index];
    uint32_t num_tris = ufbx_triangulate_face(tri_indices.data(), tri_indices.size(), mesh, face);

    for (uint32_t i = 0; i < num_tris * 3; ++i) {
      uint32_t index = tri_indices[i];
      ufbx_vec3 p = mesh->vertex_position[index];
      ufbx_vec3 n = mesh->vertex_normal[index];
      ufbx_vec2 t = mesh->vertex_uv[index];
      vertices.push_back({Vector3((float)p.x, (float)p.y, (float)p.z),
                          Vector3((float)n.x, (float)n.y, (float)n.z),
                          Vector2((float)t.x, 1.0f - (float)t.y)});   // V を反転（FBX は左下原点）
    }
  }
```

`part.face_indices` はそのマテリアルを使う面の番号のリストです。三角形の角を連続して書き並べるので、この時点の `vertices` は三角形 1 枚につき 3 頂点が並んだ「重複だらけ」の配列です。`ufbx_real` は `double` なので `float` へ明示的にキャストしています。キャストしないと警告が出ることがあります。

```cpp
  assert(vertices.size() == part.num_triangles * 3);          // 全部書けているか確認する

  ufbx_vertex_stream streams[1] = {
      {vertices.data(), vertices.size(), sizeof(Vertex)},     // 先頭・頂点数・1 頂点の大きさ
  };
  std::vector<uint32_t> indices(part.num_triangles * 3);

  size_t num_unique = ufbx_generate_indices(streams, 1, indices.data(), indices.size(), nullptr, nullptr);
  vertices.resize(num_unique);                                // 重複を除いた頂点だけを残す

  return {std::move(vertices), std::move(indices), -1};
}
```

`ufbx_generate_indices` は頂点のバイト列を比べて、同じものをまとめます。`ufbx_vertex_stream` に頂点データの先頭、頂点数、1 頂点のバイト数を渡します。比較は `memcmp` で行われるので構造体の隙間（パディング）には、ごみが入らないように気をつけます。`Vertex` が 4 バイト境界の `float` だけで構成されているならパディングは出ません。

この関数は渡した頂点の配列を**その場で詰めて**、インデックスを別の配列に書き重複を除いた頂点の数を返します。そのため、返ってきた数で `vertices.resize` します。ストリームを複数渡せば位置は同じでも別のストリームの値が違う頂点を区別できます。

頂点が少なくなる効果はほとんどの場合で大きいです。三角形ごとに 3 頂点を作っているので、きれいなメッシュなら頂点の数が数分の一になります。

最後に、メッシュ全体のマテリアルごとのパーツに分けて、まとめます。

```cpp
std::vector<MeshPart> ConvertMesh(const ufbx_mesh* mesh) {
  std::vector<MeshPart> parts;
  for (const ufbx_mesh_part& part : mesh->material_parts) {
    if (part.num_faces == 0) continue;                        // 使われていないマテリアルは飛ばす
    MeshPart p = ConvertPart(mesh, part);
    p.material_index = (int)part.index;                       // part.index は mesh->materials の添字
    parts.push_back(std::move(p));
  }
  return parts;
}
```

マテリアルを持たないメッシュにも 1 つのパーツが作られます。`material_parts` が空になることはありません。

## マテリアルと面

メッシュは複数のマテリアルを使えます。`mesh->face_material` は面ごとのマテリアルの番号です。その番号の指す先は `mesh->materials` ですが、公式の資料は `node->materials` を使うことを勧めています。メッシュのインスタンスごとにマテリアルを差し替えられるからです。メッシュ側の `mesh->materials` はインスタンスで違うマテリアルが使われているファイルでは、正しくないことがあります。

```cpp
const ufbx_material* MaterialOf(const ufbx_node* node, const ufbx_mesh_part& part) {
  if (part.index < node->materials.count) return node->materials[part.index];   // ノードのマテリアルを優先する
  return nullptr;                                                                // マテリアルなし
}
```

面を `material_parts` でまとめて扱える機能は `skip_mesh_parts` を `true` にしない限り読み込み時に計算されます。`ufbx_mesh_part` は面の番号の配列 `face_indices`、面の数 `num_faces`、三角形の数 `num_triangles`、そして `index`（マテリアルの番号）を持ちます。マテリアルを使う順番は `material_part_usage_order` で分かります。

## UV セット・頂点カラー・接線

UV は複数持てます。ライトマップ用の UV が 2 つ目の UV セットになっている、といった具合です。`mesh->uv_sets` が全部の UV セットで、先頭が `vertex_uv` と同じものを指します。頂点カラーも同様に `color_sets` の複数セットで持てます。

```cpp
for (const ufbx_uv_set& set : mesh->uv_sets) {
  std::println("UV セット {}（{} 個の値）", set.name.data, set.vertex_uv.values.count);
}
```

接線 `vertex_tangent` と従接線 `vertex_bitangent` はノーマルマップのために使います。FBX に入っていないことも多く、そのときは `exists` が `false` です。`ufbx.h` を検索した範囲では、接線を自動で作る関数はありません（法線の生成 `generate_missing_normals` と `ufbx_compute_normals` だけです）。必要なら自前で計算するか、ツール側で書き出してもらいます。

法線・接線・従接線には W 成分（4 番目の値）を持つファイルがあります。通常は捨てられますが `retain_vertex_attrib_w` を `true` にすると、`values_w` として読めます。

## 面と辺の属性

頂点の属性のほかに面ごとの属性があります。`face_material` はマテリアル、`face_group` はグループの番号です。`face_smoothing_mask` はスムージング グループのビットマスクで、2 つの面が共有するビットがあれば、その辺はなめらかです。`face_hole` は穴の面です。

辺の属性もオプションで持てます。`mesh->edges` は辺を表す頂点のペアのリストです。`edge_smoothing` はなめらかさ `edge_visibility` は表示、`edge_crease` はクリース（細分割曲面で、辺を鋭く残す強さ）です。辺の情報は FBX が隣接情報を持たないとき `num_edges` が 0 になります。

特殊な面もあります。頂点が 1 つだけ 2 つだけの面は点や線として扱われます（`num_point_faces`・`num_line_faces`）。頂点が 0 個の面は既定では取り除かれて、警告（`UFBX_WARNING_EMPTY_FACE_REMOVED`）が記録されます。`allow_empty_faces` を `true` にするとそのまま残ります。空の面の数が `num_empty_faces` です。

## トポロジーと法線の補助関数

ufbx はメッシュを加工する関数を持っています。使う場面は限られるので名前を知っておく程度で十分です。

`ufbx_compute_topology` は半辺（half-edge）の構造を作ります。ある辺の反対側の面やある頂点のまわりの辺をたどれるようになります。`ufbx_topo_next_vertex_edge` と `ufbx_topo_prev_vertex_edge` で頂点のまわりを回れます。

`ufbx_generate_normal_mapping` はスムージング グループを尊重して、法線のインデックスを作ります。`ufbx_compute_normals` はそのインデックスから法線を計算します。ツールが法線を書き出していないファイルを後から整えたいときに使います。`ufbx_get_weighted_face_normal` は面積で重みを付けた面の法線を返します。

`ufbx_subdivide_mesh` は Catmull-Clark の細分割を指定の回数だけ行います。`ufbx_tessellate_nurbs_surface` と `ufbx_tessellate_nurbs_curve` は NURBS を三角形や折れ線に分割します。これらで作ったメッシュは `ufbx_free_mesh`（折れ線なら `ufbx_free_line_curve`）で解放します。

ブレンドシェイプとスキンの頂点の計算は、[スキンとブレンドシェイプ](deformers.md)に書きました。

## 壊れたファイルを読むとき

ファイルが壊れていたり不完全だったりしても、できる限り読むための設定がいくつかあります。通常は使わず、ツールが信頼できない出力を作るときだけ使います。

範囲外のインデックスの扱いは `index_error_handling` で選びます。`UFBX_INDEX_ERROR_HANDLING_CLAMP` は有効な範囲に丸めます。`..._NO_INDEX` は不正なインデックスを `UFBX_NO_INDEX` にします。隙間のあるファイルには公式の資料はこれを勧めています。`..._ABORT_LOADING` は読み込みを失敗させます。`..._UNSAFE_IGNORE` は不正な値をそのまま通しますが、`allow_unsafe` が必要で頂点の読み出しがメモリ安全でなくなります。

`allow_missing_vertex_position` を `true` にすると位置を持たないメッシュを許します。`connect_broken_elements` は壊れた参照（ボーンのないスキン クラスターなど）を除外せずに接続します。どちらも、`scene->metadata` の `may_contain_missing_vertex_position` と `may_contain_broken_elements` が `true` になります。そのとき、ポインタが `nullptr` になり得るので、安全の約束が緩みます（[FBX と ufbx の基本](quickstart.md)）。

## よくあるミス

??? failure "法線と UV に位置と同じインデックスをそのまま使って、値がずれる"
    属性ごとに `indices` が別です。`values[indices[index]]` で引くか `mesh->vertex_normal[index]` と添字で引きます。`values[index]` と直接引いてはいけません。

??? failure "`ufbx_triangulate_face` の出力バッファが小さく、三角形が足りない"
    `mesh->max_face_triangles * 3` を確保します。面の最大の大きさを超えない限り足ります。

??? failure "`ufbx_generate_indices` のあとに頂点の数を `resize` していない"
    関数が返した数だけが有効な頂点です。そこで切り詰めないと不要な頂点が GPU に渡ります。

??? failure "頂点の構造体にパディングのごみが入って、重複がまとまらない"
    比較が `memcmp` なので構造体の隙間に入った値が違うと同じ頂点とみなされません。構造体をゼロで初期化するかパディングが出ない形にします。

??? failure "`mesh->materials` だけを見て、インスタンスごとのマテリアルの違いを見落とす"
    `node->materials` を使います。

??? failure "`exists` を確かめずに `vertex_uv` などを引く"
    UV のないメッシュでは不正な値になります。`mesh->vertex_uv.exists` を見ます。

## 関連ページ

- [ufbx（目次）](index.md)
- [データの取り出し方](reading.md)
- [マテリアルとテクスチャ](materials.md)
- [スキンとブレンドシェイプ](deformers.md)
- [メッシュとテクスチャ](../../3d/mesh-textures.md)

## 参考資料

- ufbx 公式ドキュメント「Meshes」（用語、属性、`ufbx_triangulate_face` と `ufbx_generate_indices` の例）: <https://ufbx.github.io/elements/meshes/>
- ufbx のヘッダー `ufbx.h`（`ufbx_mesh`、`ufbx_face`、`ufbx_vertex_stream`、トポロジー関連の関数のコメント）: <https://github.com/ufbx/ufbx>

公式ドキュメントの「Meshes」とヘッダーのメッシュ関連の部分を読んで書きました。`ufbx_mesh_part` と `ufbx_uv_set` の項目の細かい型、細分割の `ufbx_subdivide_opts` の各項目、NURBS の扱いは読めた範囲の確認が十分でなく、このページでは解説していません。多角形の三角形分割の内部の方式も資料に記述がありません。このページのコードはコンパイルしていません。
