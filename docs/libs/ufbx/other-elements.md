---
title: ufbx のそのほかのエレメント（曲線・LOD・ポーズ・制約・キャッシュ・DOM・数学）
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx のそのほかのエレメント（曲線・LOD・ポーズ・制約・キャッシュ・DOM・数学）

ゲームの FBX で毎回出会うのはメッシュ、ノード、マテリアル、アニメーションくらいです。けれど FBX は DCC ツール（Maya、3ds Max、MotionBuilder）の作業状態をほとんどそのまま保存できる形式なので、LOD グループや IK の制約、表示レイヤー、頂点キャッシュ、NURBS 曲面といったものも入っています。「見たことのない配列が `scene` にある」「ファイルが期待より大きい」と思ったときに、何が入っているのかゲームに要るのかを判断できるようここにまとめます。

[エレメントとプロパティ](elements.md)で説明した共通部分（`name`・`props`・`element_id`・`typed_id`）は、ここに出てくるすべての型が持ちます。型ごとの配列はどれも `scene->` の下にあります。

!!! tip "ポイント"
    `UFBX_ELEMENT_*` は`UNKNOWN` を含めて 42 種類あり `ufbx_as_*` 関数で `ufbx_element*` から具体的な型に変えられます。ゲームで使うことが多いのは `lod_groups`、`poses`（バインド ポーズ）、`constraints`（IK・エイム）、`cache_files`（頂点キャッシュ）、`nurbs_surfaces` です。曲線と曲面は ufbx の関数でメッシュに変えてから使います。

!!! info "このページを読む前に"
    - [エレメントとプロパティ](elements.md)（共通部分と ID）
    - [メッシュ](meshes.md)（`ufbx_mesh` のデータ）

## エレメントの種類の全体

`ufbx_element_type` の値は次のとおりです。`UFBX_ELEMENT_NODE` から `UFBX_ELEMENT_LOD_GROUP` までの間（`UFBX_ELEMENT_TYPE_FIRST_ATTRIB` から `UFBX_ELEMENT_TYPE_LAST_ATTRIB`）がノードに結びつく属性（メッシュ、ライト、カメラ、ボーン、空など）です。

```text
属性（ノードに付く）  MESH LIGHT CAMERA BONE EMPTY LINE_CURVE NURBS_CURVE NURBS_SURFACE
                      NURBS_TRIM_SURFACE NURBS_TRIM_BOUNDARY PROCEDURAL_GEOMETRY
                      STEREO_CAMERA CAMERA_SWITCHER MARKER LOD_GROUP
デフォーマー          SKIN_DEFORMER SKIN_CLUSTER BLEND_DEFORMER BLEND_CHANNEL BLEND_SHAPE
                      CACHE_DEFORMER CACHE_FILE
マテリアル周り        MATERIAL TEXTURE VIDEO SHADER SHADER_BINDING
アニメーション        ANIM_STACK ANIM_LAYER ANIM_VALUE ANIM_CURVE
そのほか              DISPLAY_LAYER SELECTION_SET SELECTION_NODE CHARACTER CONSTRAINT
                      AUDIO_LAYER AUDIO_CLIP POSE METADATA_OBJECT UNKNOWN
```

メッシュ、ライト、カメラ、ボーン、マテリアル、スキンとブレンド、アニメーションはそれぞれ専用のページで説明しています。このページは残りを説明します。`scene->elements_by_type[UFBX_ELEMENT_LINE_CURVE]` のように種類で引ける配列もあります。

## 折れ線（ufbx_line_curve）

`ufbx_line_curve` は頂点が点でつながった折れ線です。メッシュを持たないパスやスプラインの代わりにも使われます。`color` は線の色です。`control_points` は線が通りうる点のリストで `point_indices` がそのうちどれをどの順に通るかを決めます。線は途中で切れることがあり切れ目ごとの範囲が `segments` です。1 つの `ufbx_line_segment` は `point_indices` の `index_begin` から `num_indices` 個を 1 本の連続した線とします。

`from_tessellated_nurbs` が `true` のときは NURBS 曲線を ufbx が折れ線に分割した結果です（次の節）。

```cpp
for (ufbx_line_curve* line : scene->line_curves) {
  for (const ufbx_line_segment& seg : line->segments) {
    for (uint32_t i = 0; i < seg.num_indices; ++i) {
      uint32_t point = line->point_indices[seg.index_begin + i];   // control_points への添字
      ufbx_vec3 p = line->control_points[point];                   // ローカル空間の位置
      // p をパスの点として使う。ワールド空間にするには、line->instances のノードの
      // geometry_to_world を掛ける
    }
  }
}
```

## NURBS の曲線と曲面

NURBS（Non-Uniform Rational B-Spline）は、CAD やモデリング ツールで使われる曲線・曲面の表現です。少ない制御点でなめらかな形を表せますが GPU は直接描けないのでゲームでは使う前に三角形へ変換します。ufbx は評価と分割の関数を持っています。

`ufbx_nurbs_curve` は `basis`（基底）と `control_points`（`ufbx_vec4_list`）を持ちます。`ufbx_nurbs_surface` は `basis_u`・`basis_v`・`num_control_points_u`・`num_control_points_v` と `V * num_control_points_u + U` の順に並んだ `control_points` を持ちます。制御点の `w` 成分は重みですが同次座標ではない点に注意が要ります。ヘッダーによれば評価の前に自分で `xyz` に `w` を掛ける必要があります（ufbx の関数を使えば内部で扱われます）。`flip_normals` が `true` なら評価した法線を反転します。`material` は面全体のマテリアルで `nullptr` のことがあります。

`ufbx_nurbs_basis` は 1 方向の基底です。`order` は影響する制御点の数で次数より 1 大きく `topology` は `OPEN`（端がつながらない）・`PERIODIC`（先頭の `order - 1` 個の制御点を末尾に繰り返す）・`CLOSED`（先頭の 1 個を末尾に繰り返す）のどれかです。`knot_vector`（ノット ベクトル）、`t_min` と `t_max`（パラメーターの範囲）、`spans`（制御点に対応するパラメーター値）、`valid`（基底が正しく定義されているか）も持ちます。`ufbx_evaluate_nurbs_curve` などを使うなら `num_wrap_control_points` を気にする必要はありません。

### 評価

```cpp
// u は basis.t_min から t_max の間。範囲外は valid = false になる。
ufbx_curve_point cp = ufbx_evaluate_nurbs_curve(curve, u);
if (cp.valid) {
  ufbx_vec3 pos = cp.position;
  ufbx_vec3 tangent = cp.derivative;      // u での微分（接線の向き。正規化されていない）
}

// 曲面は 2 変数。
ufbx_surface_point sp = ufbx_evaluate_nurbs_surface(surface, u, v);
// 法線 = 2 つの微分の外積。flip_normals が true ならさらに反転する。
if (sp.valid) {
  // 2 つの微分の外積を自前で計算し、ufbx_vec3_normalize で正規化する。
  ufbx_vec3 du = sp.derivative_u, dv = sp.derivative_v;
  ufbx_vec3 n = ufbx_vec3_normalize(ufbx_vec3{du.y * dv.z - du.z * dv.y,
                                              du.z * dv.x - du.x * dv.z,
                                              du.x * dv.y - du.y * dv.x});
}
```

`ufbx_evaluate_nurbs_basis` は基底関数の重みと微分を自分で取り出す低レベルの関数です。ふつうは使いません。外積の関数は `ufbx.h` に見つからなかったので上のコードでは自前で計算しています。

### メッシュと折れ線への分割

```cpp
ufbx_tessellate_surface_opts sopts = {};
sopts.span_subdivision_u = 8;      // パラメーターの各区間を 8 分割（既定は 4）
sopts.span_subdivision_v = 8;
ufbx_error error;
ufbx_mesh* mesh = ufbx_tessellate_nurbs_surface(surface, &sopts, &error);
// 使い終わったら ufbx_free_mesh(mesh);

ufbx_tessellate_curve_opts copts = {};
copts.span_subdivision = 16;
ufbx_line_curve* line = ufbx_tessellate_nurbs_curve(curve, &copts, &error);
// 使い終わったら ufbx_free_line_curve(line);
```

`span_subdivision_u/v` が既定で 4 なのは `ufbx_nurbs_surface::span_subdivision_u/v`（ファイルに書かれた値）をそのまま使わないためです。ヘッダーによればファイルの値をそのまま使うと悪意のあるファイルで極端に細かい分割を指定されてしまうからです。ファイルの値を使いたいなら上限を決めた上で自分でコピーします。`skip_mesh_parts` を `true` にすると `material_parts` の計算を省きます。

## 細分割曲面（Catmull-Clark）

`ufbx_subdivide_mesh` はメッシュを Catmull-Clark で細分割します。モデリング ツールのサブディビジョン サーフェスをゲーム用の高密度メッシュとして出力したいときなどに使います。

```cpp
ufbx_subdivide_opts opts = {};
opts.boundary = UFBX_SUBDIVISION_BOUNDARY_DEFAULT;       // 境界辺の扱い
opts.uv_boundary = UFBX_SUBDIVISION_BOUNDARY_SHARP_BOUNDARY;   // UV の境界（OpenSubdiv の FVAR_LINEAR_BOUNDARIES 相当）
opts.interpolate_normals = true;                         // 既存の法線を細分割の規則で補間（false なら新しく生成）
ufbx_error error;
ufbx_mesh* sub = ufbx_subdivide_mesh(mesh, 2, &opts, &error);   // 2 は細分割のレベル数
```

`boundary` と `uv_boundary` は `ufbx_subdivision_boundary` で `DEFAULT`、`LEGACY`、`SHARP_CORNERS`、`SHARP_NONE`、`SHARP_BOUNDARY`、`SHARP_INTERIOR` を選べます。最後の 4 つは OpenSubdiv の境界処理の名前（`VTX_BOUNDARY_EDGE_AND_CORNER`、`VTX_BOUNDARY_EDGE_ONLY`、`FVAR_LINEAR_BOUNDARIES`、`FVAR_LINEAR_ALL`）に対応するとヘッダーのコメントにあります。

`ignore_normals` は法線を作りません。`interpolate_tangents` は接線も細分割します。`evaluate_source_vertices` を `true` にすると細分割後の各頂点が元のどの頂点からどの重みで作られたかを返します。`evaluate_skin_weights` は細分割後の頂点のスキン重みを計算します。どちらも、`max_source_vertices` や `max_skin_weights` で上限を決めないと計算量が頂点数の 2 乗になりうるとヘッダーに注意書きがあります。細分割後のメッシュは大きくなるのでレベルは 1 か 2 に留めます（1 レベルで面の数は、おおむね 4 倍になります）。

## LOD グループ（ufbx_lod_group）

LOD（Level Of Detail）は、カメラから遠いほど軽いモデルに切り替える技法です。FBX ではノードの属性として `ufbx_lod_group` を持つノードが子ノードを LOD レベルとして並べます。

`lod_levels` は `ufbx_node::children` と順番が対応するリストです。各 `ufbx_lod_level` はそのレベルを表示する最小の `distance` を持ちます。単位は `relative_distances` が `false` ならワールド単位、`true` なら画面サイズのパーセントです。`display` は `USE_LOD`（距離に応じて表示）、`SHOW`（常に表示）、`HIDE`（常に非表示）のどれかですがヘッダーによれば編集用の設定なのでモデリング ツールを作るのでない限り無視して構いません。

`use_distance_limit` が `true` のときは距離が `distance_limit_min` から `distance_limit_max` の間でなければグループ全体を隠します。`ignore_parent_transform` は距離の計算で親の変換を使わないという指定です。

```cpp
for (ufbx_lod_group* lod : scene->lod_groups) {
  for (ufbx_node* node : lod->instances) {
    for (size_t i = 0; i < lod->lod_levels.count; ++i) {
      ufbx_node* child = node->children[i];                   // lod_levels と children は同じ順
      float from = (float)lod->lod_levels[i].distance;        // この距離から表示（relative_distances なら % ）
      // child のメッシュを LOD i として登録する。次のレベルの from が、このレベルの終わり
    }
  }
}
```

Unity や Unreal へ取り込むときの FBX の LOD 名の約束（`_LOD0` など）は ufbx の資料にはなく、このページでは扱いません。

## ポーズ（ufbx_pose）

`ufbx_pose` はノードの姿勢を 1 組保存したものです。`is_bind_pose` が `true` のものがバインド ポーズ（スキンを張った瞬間の姿勢）でボーンの逆バインド行列を確認するときに使います。ふつうは `ufbx_skin_cluster::geometry_to_bone` を使うので（[スキンとブレンドシェイプ](deformers.md)）、ポーズを読む場面は限られます。

`bone_poses` は `ufbx_node::typed_id` の順に並んだリストです。各 `ufbx_bone_pose` は `bone_node`（対象のノード）、`bone_to_world`（ノードのローカルからワールドへの行列）、`bone_to_parent`（親空間への行列）を持ちます。FBX が保存するのはワールド変換だけなので `bone_to_parent` は親のワールド変換から近似した値だとヘッダーのコメントにあります。

```cpp
for (ufbx_pose* pose : scene->poses) {
  if (!pose->is_bind_pose) continue;
  for (const ufbx_bone_pose& bp : pose->bone_poses) {
    // bp.bone_node の、バインド時のワールド行列
    ufbx_matrix world = bp.bone_to_world;
  }
}
// 特定のノードのポーズだけ欲しいとき
ufbx_bone_pose* one = ufbx_get_bone_pose(pose, node);   // ポーズにノードがなければ nullptr
```

## 制約（ufbx_constraint）

`ufbx_constraint` は「このノードをあのノードに向ける」のようなリグの制約です。MotionBuilder や Maya で作ったキャラクターが持っています。`type` は `AIM`（向ける）、`PARENT`、`POSITION`、`ROTATION`、`SCALE`、`SINGLE_CHAIN_IK`（1 本の鎖の IK）のどれかで `UNKNOWN` のときは `type_name` に元の名前が入ります。

`node` が制約を受けるノード、`targets` が重み付きの目標のリストです。各 `ufbx_constraint_target` はノード `node`、相対的な重み `weight`（合計が 1 とは限りません）、目標からのずれ `transform` を持ちます。IK のときは `targets` が極ベクトル（ひじやひざの向きを決める点）のリストです。`weight` は制約全体の強さ `active` は有効かどうかです。`constrain_translation[3]`・`constrain_rotation[3]`・`constrain_scale[3]` は X・Y・Z のどの軸に効くかを示し `transform_offset` は制約された位置からのずれです。

`AIM` では `aim_vector` が向ける方向、`aim_up_type` が上方向の決め方、`aim_up_node` と `aim_up_vector` がその材料です。`aim_up_type` は `SCENE`（シーンの上向きに合わせる）、`TO_NODE`（`aim_up_node` へ向ける）、`ALIGN_NODE`（`aim_up_node` の上向きを写す）、`VECTOR`（`aim_up_vector` を使う）、`NONE`（合わせない）です。`SINGLE_CHAIN_IK` では `ik_effector`（IK の目標）、`ik_end_node`（鎖の末端）、`ik_pole_vector` を使います。

FBX が持つのは制約の「設定」だけで効果を評価した結果ではありません。ゲーム エンジンで使うには自前でエイムや IK を実装してこれらの値を渡す必要があります。ufbx が制約を評価した姿勢を返す機能は、ヘッダーの範囲では見つかりませんでした。アニメーションにすでにベイクされた結果を使うなら制約は無視して構いません。

## キャラクター・表示レイヤー・選択セット・マーカー

`ufbx_character` はヘッダーでは共通部分以外の項目を持たない型です（HumanIK のキャラクター定義のための枠です）。中のボーンの対応づけは `props` から読むことになりますが読み方は ufbx の資料に書かれていません。

`ufbx_display_layer` は DCC ツールの表示レイヤーです。`nodes`（含まれるノード。1 つのノードが属せるのは多くて 1 レイヤー）、`visible`（表示されているか）、`frozen`（編集できないか）、`ui_color`（UI での色）を持ちます。ゲームでは「非表示のレイヤーのノードを読み込まない」という使い方があります。

```cpp
for (ufbx_display_layer* layer : scene->display_layers) {
  if (layer->visible) continue;
  for (ufbx_node* node : layer->nodes) {
    // ツール上で非表示にされているノード。書き出し対象から除くか、ゲームでも隠す
  }
}
```

`ufbx_selection_set` と `ufbx_selection_node` は保存された選択です。`ufbx_selection_node` は `target_node` と `target_mesh`（どちらも `nullptr` のことがある）、`include_node`（ノード自体が選択に含まれるか）、メッシュ内の選択された `vertices`・`edges`・`faces` の添字を持ちます。`index_error_handling` に応じて `target_mesh` があるときは添字が有効であることが保証されます。ゲームでは当たり判定の範囲を選択セットで指定するといった独自の運用をしているツールのファイルで見かけます。

`ufbx_marker` は位置を示すマーカーです。`type` は `FK_EFFECTOR`（FK のエフェクター）、`IK_EFFECTOR`（IK のエフェクター）、`UNKNOWN` です。

## オーディオとビデオ

`ufbx_audio_layer` はオーディオ クリップのまとまりで `clips` を持ちます。`ufbx_audio_clip` と `ufbx_video` は外部ファイルまたは埋め込みの中身を指します。どちらも `filename`（読み込んだファイルを基準にした相対パス）、`absolute_filename`（ファイルに書かれた絶対パス）、`relative_filename`（ファイルに書かれた相対パス）とそれぞれ UTF-8 でない `raw_*` 版、さらに埋め込みの場合の `content`（`ufbx_blob`）を持ちます。`ufbx_texture` のファイル名と同じ仕組みで[マテリアルとテクスチャ](materials.md)の説明がそのまま当てはまります。`ufbx_load_file` 以外で読むときは `ufbx_load_opts::filename` に基準のパスを渡さないと `filename` が解決されません。

## ジオメトリ キャッシュ（ufbx_cache_file）

ジオメトリ キャッシュはメッシュの頂点位置をフレームごとに別のファイルへ保存したものです。クロスや流体のシミュレーション結果を FBX に載せるときに使われます。FBX 側には `ufbx_cache_deformer`（メッシュに付く）と `ufbx_cache_file`（外部ファイルの参照）がありキャッシュの形式は `format` で `PC2`（`.pc2` ポイント キャッシュ）または `MC`（`.mc` / `.mcx` Maya キャッシュ）です。

`load_external_files` が `true` のとき `external_cache` に読み込んだ `ufbx_geometry_cache` が入ります。`evaluate_caches` を `true` にするとキャッシュを評価した頂点が `ufbx_mesh::skinned_vertices` などに入ります。大きなキャッシュは全部をメモリに読むと重いので ufbx は最初にファイルの構造だけを調べ頂点データはあとから 1 フレームずつ読む設計です。

### 手で読む

```cpp
ufbx_geometry_cache_opts copts = {};
copts.frames_per_second = 30.0;     // フレーム番号から秒への換算に使う
ufbx_error error;
ufbx_geometry_cache* cache = ufbx_load_geometry_cache("cloth.xml", &copts, &error);
if (cache != nullptr) {
  for (ufbx_cache_channel& ch : cache->channels) {
    // ch.interpretation: POINTS / VERTEX_POSITION / VERTEX_NORMAL / UNKNOWN
    // ch.frames は時刻 ch.frames[i].time（秒）の昇順
    // ch.mirror_axis と ch.scale_factor: 座標系と大きさの補正
    if (ch.interpretation == UFBX_CACHE_INTERPRETATION_VERTEX_POSITION ||
        ch.interpretation == UFBX_CACHE_INTERPRETATION_POINTS) {
      std::vector<ufbx_real> data(mesh->num_vertices * 3);
      ufbx_geometry_cache_data_opts dopts = {};
      // 1 フレームを読む
      size_t n = ufbx_read_geometry_cache_real(&ch.frames[0], data.data(), data.size(), &dopts);
      // 2 つのフレームの間を線形補間して、時刻 t の値を得るなら:
      // ufbx_sample_geometry_cache_real(&ch, t, data.data(), data.size(), &dopts);
    }
  }
  ufbx_free_geometry_cache(cache);
}
```

`ufbx_cache_frame` は 1 フレームのデータの場所を持ちます。`filename`（データを含むファイル。複数のフレームを 1 ファイルに入れることがある）、`data_offset`（ファイル内のバイト位置）、`data_count`（データ要素の数）、`data_element_bytes`（1 要素のバイト数）、`data_total_bytes`（全体のバイト数）、`data_format`（`REAL_FLOAT`・`VEC3_FLOAT`・`REAL_DOUBLE`・`VEC3_DOUBLE`）、`data_encoding`（`LITTLE_ENDIAN`・`BIG_ENDIAN`）です。ufbx がこれらを見て正しく読み込みと型の変換を行います。`ufbx_read_geometry_cache_real` は実数の列として読む関数で `data_format` が `VEC3_*` のフレームは `data_count * 3` 個の実数になります（この関数以外の読み出し関数があるかは、確認していません）。

`ufbx_geometry_cache_data_opts` の `additive` と `use_weight`・`weight` は読んだ値をすでにある値に重み付きで足し込む指定で、複数のキャッシュを混ぜるときに使います。`ignore_transform` はシーンの変換を適用しない指定です。

## 生の構造（DOM）

通常は `ufbx_scene` のエレメントを読めば足ります。しかし ufbx が解釈しないデータが FBX のファイルに入っているとき、ファイルの生の構造を自分で読めると便利です。`ufbx_load_opts::retain_dom` を `true` にすると `scene->dom_root` に FBX の木が残ります（既定は `nullptr`）。エレメントごとの `dom_node` からもそのエレメントに対応する節へたどれます。

`ufbx_dom_node` は `name`（節の名前）、`children`（子の節）、`values`（値のリスト）を持ちます。`ufbx_dom_value` は `type` で型を区別し `value_str`・`value_blob`・`value_int`・`value_float` のうち型に合うものを使います。`type` は数値（`NUMBER`）、文字列（`STRING`）、バイナリ（`BLOB`）、配列（`ARRAY_I32`・`ARRAY_I64`・`ARRAY_F32`・`ARRAY_F64`・`ARRAY_BLOB`・`ARRAY_IGNORED`）です。`ARRAY_IGNORED` は ufbx が読み飛ばした配列です。

```cpp
ufbx_load_opts opts = {};
opts.retain_dom = true;
ufbx_scene* scene = ufbx_load_file("model.fbx", &opts, &error);

// "Objects" の下の "Model" など、名前で子を探す。見つからなければ nullptr。
ufbx_dom_node* objects = ufbx_dom_find(scene->dom_root, "Objects");
if (objects != nullptr) {
  for (ufbx_dom_node* child : objects->children) {
    // child->name は "Geometry"、"Model"、"Material" など
    for (const ufbx_dom_value& v : child->values) {
      if (v.type == UFBX_DOM_VALUE_STRING) { /* v.value_str */ }
    }
  }
}
```

配列の節のために `ufbx_dom_is_array`、`ufbx_dom_array_size`、`ufbx_dom_as_real_list`（`float`／`double` のどちらの配列でも `ufbx_real` の列として得る）、`ufbx_dom_as_float_list`、`ufbx_dom_as_double_list`、`ufbx_dom_as_int32_list`、`ufbx_dom_as_int64_list`、`ufbx_dom_as_blob_list` が用意されています。DOM はファイルのサイズ分のメモリを余計に使います。保存形式の調査や ufbx が対応していない項目の読み取り専用に使い通常は有効にしません。

## 数学とユーティリティの関数

ufbx は行列やクォータニオンの小さな関数群を `ufbx.h` に持っています。自分の数学ライブラリがない小さなツールで便利です。座標の取り扱いはどれも ufbx のものと同じ規則（`ufbx_matrix` は 3 行 4 列で、3 次元ベクトルの列 4 本（`cols[4]`）として持つ）なので ufbx のデータと混ぜても変換が要りません。

行列は `ufbx_matrix_mul`（`a * b`）と `ufbx_matrix_invert` で組み立てます。`ufbx_transform_position` は点を `ufbx_transform_direction` は向きを変換します。両者の違いは平行移動を足すかどうかです。法線は逆転置行列で変換する必要があります。`ufbx_matrix_for_normals(&node->geometry_to_world)` が正しい行列を返しこれで変換した法線は `ufbx_vec3_normalize` で正規化します。行列の行列式が負（左右反転）のときは、向きを反転させた行列になります。`ufbx_get_compatible_matrix_for_normals` は Autodesk のソフトと同じ（わずかに不正確な）結果になる行列を返すもので、Maya などの見え方と合わせたいときだけ使います。

`ufbx_matrix_to_transform` と `ufbx_transform_to_matrix` は行列と `ufbx_transform`（平行移動・回転・拡大縮小）の変換です。クォータニオンには `ufbx_quat_mul`・`ufbx_quat_dot`・`ufbx_quat_normalize`・`ufbx_quat_slerp`（球面線形補間）・`ufbx_quat_rotate_vec3` とアニメーションの補間で符号が反転して逆回りになるのを防ぐ `ufbx_quat_fix_antipodal(q, reference)` があります。オイラー角とは `ufbx_euler_to_quat(euler, order)`、`ufbx_quat_to_euler(q, order)` で変換します。`order` は `ufbx_rotation_order` です。

メッシュのためには面を含む添字から面を探す `ufbx_find_face_index(mesh, index)`（範囲外なら `UFBX_NO_INDEX`）、ブレンド シェイプの頂点がオフセット配列のどこかを引く `ufbx_get_blend_shape_offset_index`（その頂点を含まなければ `UFBX_NO_INDEX`）、現在のブレンド重みでの頂点のずれを返す `ufbx_get_blend_vertex_offset` があります。`ufbx_triangulate_face` の例外つきの版の `ufbx_catch_*`（`ufbx_catch_triangulate_face` など）は、`ufbx_panic` を引数に取り範囲外などの誤りを panic で返します。必要な出力の大きさは `(face.num_indices - 2) * 3 - 1` 個以上、迷ったら `mesh->max_face_triangles * 3` 個です。

そのほか名前を長さつきで渡す `_len` 付きの検索関数（`ufbx_find_node_len` など）、アニメーションの評価に `flags` を渡す版（`ufbx_evaluate_curve_flags`、`ufbx_evaluate_transform_flags` など。現時点で指定できるフラグは `UFBX_EVALUATE_FLAG_NO_EXTRAPOLATION`、キーフレームの外を外挿しない）、マテリアルの検索（`ufbx_find_prop_texture`、`ufbx_find_prop_element` など）、ベイクしたアニメーションの参照（`ufbx_find_baked_node`、`ufbx_find_baked_element`、`ufbx_evaluate_baked_vec3`）、`ufbx_retain_anim` と `ufbx_free_anim`、座標軸が正しい組かの確認 `ufbx_coordinate_axes_valid`、DEFLATE の展開 `ufbx_inflate` があります。`ufbx_inflate` は ufbx が内部の圧縮データのために持つ展開器で FBX の外でも使えますが通常は他のライブラリ（zlib など）を使うほうが一般的です。

## よくあるミス

??? failure "NURBS の制御点の `w` を掛けずに使う"
    FBX の NURBS の制御点は同次座標ではありません。自分で評価するなら `xyz` に `w` を掛けます。`ufbx_evaluate_nurbs_*` を使えば内部で扱われます。

??? failure "NURBS を分割する細かさにファイルの値をそのまま使い、巨大なメッシュができる"
    `ufbx_tessellate_nurbs_surface` の `span_subdivision_*` の既定が 4 なのは、そのためです。ファイルの値を使うなら上限を決めます。

??? failure "細分割で `evaluate_source_vertices` を上限なしで使い処理が止まる"
    `max_source_vertices` を設定します。ヘッダーは設定しないと頂点数の 2 乗の時間がかかりうると注意しています。

??? failure "LOD の子ノードと `lod_levels` の順番を取り違える"
    `lod_levels[i]` は `ufbx_node::children[i]` に対応します。ノードの順番をあとで並べ替えた配列に対して添字だけを使うとずれます。

## 関連ページ

- [ufbx（目次）](index.md)
- [エレメントとプロパティ](elements.md)
- [メッシュ](meshes.md)
- [スキンとブレンドシェイプ](deformers.md)
- [入出力コールバック](io-streams.md)

## 参考資料

- ufbx のヘッダー `ufbx.h`（`ufbx_element_type`、`ufbx_line_curve`、`ufbx_nurbs_*`、`ufbx_lod_group`、`ufbx_pose`、`ufbx_constraint`、`ufbx_display_layer`、`ufbx_selection_*`、`ufbx_audio_*`、`ufbx_video`、`ufbx_cache_*`、`ufbx_geometry_cache_*`、`ufbx_dom_*`、`ufbx_subdivide_opts`、`ufbx_tessellate_*_opts`、数学関数の宣言とコメント）: <https://github.com/ufbx/ufbx>

ヘッダーの該当部分を読んで書きました。`ufbx_read_geometry_cache_real` の細かい引数、`ufbx_character` の中身、LOD の名前の約束、ufbx.c の実装は確認していません。このページのコードはコンパイルしていません。
