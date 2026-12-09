---
title: ufbx のノードと座標系
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx のノードと座標系

FBX を読み込んでゲームに出すとモデルが寝ていたり 100 倍に膨らんでいたり、鏡に映したように左右が逆になっていたりします。原因のほとんどは座標系と単位の違いとノードの変換の持ち方の複雑さです。FBX は「ピボット」「事前回転」「ジオメトリだけの変換」といった、DCC ツールの事情を反映した変換の仕組みを持っています。ufbx はこれを扱いやすい形に整えて渡す機能を読み込みオプションとして持っています。

このページはノードの基本の項目から始めて、座標系・単位の変換（3 つの方式）、ジオメトリだけの変換、継承モード、ピボットの順に説明します。FBX の変換の式そのものと ufbx の「補正の変換」は、[FBX のノード変換の中身](fbx-transforms.md)に分けました。

!!! tip "ポイント"
    描画にはまず `node->node_to_world`（ワールド行列）とメッシュには `node->geometry_to_world` を使います。座標系は `target_axes`、単位は `target_unit_meters` で読み込み時に変換します。変換の方式 `space_conversion` は Blender から出したファイルなら `ADJUST_TRANSFORMS`、Maya から出したファイルなら `MODIFY_GEOMETRY` が、公式の資料の勧めです。左手系に変換するときはシーンを鏡映します。ジオメトリだけの変換と継承モード、ピボットの扱いは読み込みオプションで「保持する」か「取り除く」かを選びます。

!!! info "このページを読む前に"
    - [FBX と ufbx の基本](quickstart.md)（読み込みと `ufbx_load_opts`）
    - [エレメントとプロパティ](elements.md)（`instances` など）
    - [座標系](../../gamemath/coordinate-systems.md)（左手系と右手系）

## ノードの基本

ノードは FBX のシーン グラフの 1 要素です。位置・回転・拡大縮小からなる**ローカルな変換**と親子の関係を持ちます。メッシュ、ライト、カメラ、ボーンといった中身はノードに「属性」として付きます。

```cpp
void PrintNode(const ufbx_node* node, int depth) {
  std::println("{:{}}{}", "", depth * 2, node->name.data);   // 階層の深さに応じて字下げする

  if (node->mesh != nullptr)   std::println("{:{}}  メッシュ", "", depth * 2);
  if (node->light != nullptr)  std::println("{:{}}  ライト", "", depth * 2);
  if (node->camera != nullptr) std::println("{:{}}  カメラ", "", depth * 2);
  if (node->bone != nullptr)   std::println("{:{}}  ボーン", "", depth * 2);

  for (const ufbx_node* child : node->children) {            // 子ノードを再帰で回る
    PrintNode(child, depth + 1);
  }
}

PrintNode(scene->root_node, 0);
```

`mesh`、`light`、`camera`、`bone` はその属性を持たないとき `nullptr` です。最もよく使う 4 種類をこのように直接のフィールドにして、あまり使わない属性（NURBS、マーカーなど）は `node->attrib` と `node->all_attribs`、`attrib_type` から読みます。`ufbx_as_xxx` の関数で具体的な型へ変換します。

`root_node` は FBX のファイルには存在しない、ufbx が足した根です。シーンのすべてのノードの親をたどると、ここに行き着きます。`node->parent` はルートだけが `nullptr` です（読み込みオプション `allow_nodes_out_of_root` を使ったときの例外は別です）。`node->is_root` でルートかどうかを判定できます。

1 つの属性は複数のノードで共有できます。たとえば 100 本の木が 1 つのメッシュ データを共有して、位置だけが違う。この共有を**インスタンス**と呼びます。属性の側からは `mesh->instances` でそのメッシュを使うノードの一覧を引けます。

### 描画に使う項目

ノードの変換はさまざまな形で持たれています。描画に使うのは次の 4 つの行列です。

`node->node_to_parent` はノードのローカル空間から、親ノードの空間への変換です。`node->node_to_world` はワールド空間への変換で、親の変換をすべて含みます。自分で親から掛け合わせる必要はありません。`node->geometry_to_node` と `node->geometry_to_world` はノードに付いた**ジオメトリ**（メッシュの頂点）をノードの空間・ワールド空間へ移す行列です。ジオメトリだけの変換（後述）を含みます。

メッシュを描くときは `node_to_world` ではなく `geometry_to_world` を使うのが、公式の資料の勧めです。ジオメトリだけの変換があるファイルでも正しい位置に出るからです。`node->unscaled_node_to_world` は拡大縮小を除いたワールド行列で、スキンの計算などで出てきます。

`node->local_transform` は親からのローカルな変換を位置 `translation`、回転 `rotation`（クォータニオン）、拡大縮小 `scale` に分けて持つ構造体です。階層を自分で編集したりアニメーションと合成したりするときに使います。`node->euler_rotation` は度の単位のオイラー角で、`rotation_order` で回転の順序を示します。

### ufbx の行列を SimpleMath に移す

`ufbx_matrix` は 3×4 の列優先の行列です。4 行目の `(0, 0, 0, 1)` は省略されています。このサイトの SimpleMath は行ベクトルの規約で、平行移動が 4 行目に入ります。そのため、転置して詰めます。

```cpp
Matrix ToMatrix(const ufbx_matrix& m) {
  return Matrix(m.m00, m.m10, m.m20, 0.0f,    // x 軸の方向（ufbx の 1 列目を 1 行目へ）
                m.m01, m.m11, m.m21, 0.0f,    // y 軸の方向
                m.m02, m.m12, m.m22, 0.0f,    // z 軸の方向
                m.m03, m.m13, m.m23, 1.0f);   // 平行移動（ufbx の 4 列目を 4 行目へ）
}
```

`ufbx_real` は既定では `double` です。`Matrix` の `float` への変換は暗黙に行われます（警告が出るなら明示的にキャストします）。ビルド設定で `UFBX_REAL_IS_FLOAT` を定義すると、`float` にできます（[ビルドの設定](build-options.md)）。

ここまで読めば階層を回って描画のリストを作れます。

```cpp
void Collect(const ufbx_node* node, std::vector<DrawItem>& out) {
  if (node->mesh != nullptr) {
    out.push_back({node->mesh, ToMatrix(node->geometry_to_world)});   // メッシュには geometry_to_world
  }
  for (const ufbx_node* child : node->children) Collect(child, out);
}
```

## 座標系と単位

FBX のファイルは任意の座標軸と任意の長さの単位で書かれています。`scene->settings` に元の軸 `axes` と 1 単位が何メートルか `unit_meters` が入っています。FBX の単位の既定は 0.01（センチメートル）です。

ゲームのほうの座標系にそろえるには読み込みオプションで変換を頼みます。

```cpp
ufbx_load_opts opts = {};
opts.target_axes = ufbx_axes_right_handed_y_up;                       // 目的の軸
opts.target_unit_meters = 1.0f;                                       // 1 単位 = 1 メートル
opts.target_camera_axes = ufbx_axes_right_handed_y_up;                // カメラの向きも合わせる
opts.target_light_axes = ufbx_axes_right_handed_y_up;                 // ライトの向きも合わせる
opts.space_conversion = UFBX_SPACE_CONVERSION_ADJUST_TRANSFORMS;      // 変換の方式（次の節）
```

`target_axes` は `ufbx_coordinate_axes`（右・上・前の 3 軸）です。`ufbx_axes_right_handed_y_up` のような定義済みの値があります。ヘッダーには右手系と左手系の Y 上・Z 上が用意されています。

`target_unit_meters` は「1 ワールド単位が何メートルか」です。1.0 でメートルになります。設定しなければ単位の変換は行われません。

`target_camera_axes` と `target_light_axes` はカメラとライトの向きの変換です。FBX のカメラは既定で +X を向いています。ライトの既定の向きは −Y です。これを自分の座標系の「前」に合わせたいときに指定します。`ufbx_light::local_direction` とカメラの `projection_axes` などの項目で、変換後の向きを確かめられます。

### 変換の方式を選ぶ

軸と単位をどのように変換するかは `space_conversion` で 3 つから選びます。

`UFBX_SPACE_CONVERSION_TRANSFORM_ROOT` は変換をルートノードのローカルな変換に押し込みます。各ノードやメッシュの頂点には一切触りません。最も単純で安全です。ただし、ゲームに持ち込むときにルートに残った回転と拡大縮小をどこかで扱う必要があります。

`UFBX_SPACE_CONVERSION_ADJUST_TRANSFORMS` は各ノードの「補正の変換」（`adjust_pre_rotation`、`adjust_pre_scale` など）に変換を押し込んで、ルートの変換を取り除きます。メッシュの頂点には触りません。ノードに補正が入るのでノードの変換を自分で解釈している場合は影響を受けます（[FBX のノード変換の中身](fbx-transforms.md)）。

`UFBX_SPACE_CONVERSION_MODIFY_GEOMETRY` は補正の変換に加えてメッシュの頂点も実際に拡大縮小します。ノードの変換に残る拡大縮小は最小限になります。メッシュに適用した拡大は `scene->metadata.geometry_scale` に残ります。

どれを選ぶかには正解がありません。FBX の単位と軸の約束がツールごとにばらばらだからです。次の節で公式の資料が挙げているツールごとの違いを見ます。

### 実際のファイルでの違い

FBX の単位の約束は混乱の元です。ファイルの多くはセンチメートルを単位にしています。

Blender は Y 上のセンチメートルとして書き出すときトップレベルのノードに 100 倍の拡大を掛けます。このファイルを `ADJUST_TRANSFORMS` で読むとその 100 倍が取り除かれて、メートルの正しい大きさになります。`MODIFY_GEOMETRY` で読むとメッシュのほうが縮み途中のノードに半端な倍率が残ります。そのため、Blender のファイルには `ADJUST_TRANSFORMS` が向いています。

Maya のファイルは多くの場合、センチメートルがメッシュの頂点に焼き込まれています。`ADJUST_TRANSFORMS` で読むとトップレベルのノードに 0.01 の拡大が付いてしまいます。ノードのスケールが 1 のまま残るほうが扱いやすいので、`MODIFY_GEOMETRY` が向いています。

つまり、ファイルの出どころで選ぶのが現実的です。出どころは軽く読み込んで調べられます。`ignore_all_content` を指定して読み込むとメッシュやアニメーションを読まずにメタデータだけを取れます。`scene->metadata.exporter` に書き出したツールの種類が入ります。

```cpp
bool IsBlender(const char* path) {
  ufbx_load_opts probe = {};
  probe.ignore_all_content = true;                          // 形状・アニメーション・埋め込みを読まない。速い
  ufbx_error error;
  ufbx_scene* scene = ufbx_load_file(path, &probe, &error);
  if (scene == nullptr) return false;
  bool blender = scene->metadata.exporter == UFBX_EXPORTER_BLENDER_BINARY ||
                 scene->metadata.exporter == UFBX_EXPORTER_BLENDER_ASCII;
  ufbx_free_scene(scene);
  return blender;
}

ufbx_load_opts opts = {};
opts.target_axes = ufbx_axes_right_handed_y_up;
opts.target_unit_meters = 1.0f;
opts.space_conversion = IsBlender(path) ? UFBX_SPACE_CONVERSION_ADJUST_TRANSFORMS
                                        : UFBX_SPACE_CONVERSION_MODIFY_GEOMETRY;
```

これは公式の資料の例をこのサイトの書き方に直したものです。制作側を制御できるなら Blender の書き出しの設定で「スケールを適用」を「FBX 単位スケール」にしてもらうのが、公式の資料の勧めです。ファイルがメートルで余計な変換のないものになります。どの変換の方式にも一長一短があるので、ユーザーに選ばせる画面を作るのも有効な手です。

### 左手系に変換する

ufbx はシーンを鏡映して、右手系と左手系を行き来できます。FBX のファイルのほとんどは右手系なので、右手系を目的にするときは普通は不要です。DirectX のゲームのように左手系を目的にするときは、ほぼ必ず必要です。

```cpp
ufbx_load_opts opts = {};
opts.target_axes = ufbx_axes_left_handed_y_up;              // 左手系・Y 上
opts.handedness_conversion_axis = UFBX_MIRROR_AXIS_Z;       // どの軸で鏡映するか（Z で鏡映する例）
opts.target_unit_meters = 1.0f;
```

`handedness_conversion_axis` が鏡映に使う軸です。鏡映ではノードの変換とメッシュの頂点とスキンの行列が、一貫して反転されます。面の巻き順も既定では向きが保たれるように入れ替わります。`handedness_conversion_retain_winding` を `true` にすると巻き順は入れ替えずそのまま保ちます。`reverse_winding` はすべての面の巻き順を無条件に反転します。

どの軸を使うのがこのサイトの「左手系・Y 上・前が +Z」に合うのかは、公式の資料の要約からは確かめられませんでした。`UFBX_MIRROR_AXIS_Z` という名前も使う版のヘッダーで確かめてください。前が +Z の左手系にするなら前後の軸を鏡映するのが素直です。読み込んだあと実際に前後が正しいか巻き順が CW の表になっているかを画面で確かめます（[深度とカリング](../../3d/depth-culling.md)）。

## ジオメトリだけの変換

FBX にはノードの変換のほかに**ジオメトリだけの変換**があります。ノードに付いたメッシュ（などの中身）にだけ掛かって、子ノードには継承されません。FBX の元の用語は「Geometric」ですが、ufbx は分かりやすく「ジオメトリ変換」と呼んでいます。この仕組みを持つシーン グラフは多くないので、ゲームエンジンに持ち込むと困ります。

3 つの扱い方があります。

そのまま使うには `node->geometry_transform`（位置・回転・拡大縮小）と行列の `geometry_to_node`、`geometry_to_world` を使います。静的なメッシュなら `geometry_to_world` を頂点に掛けるだけで済みます。

取り除くには `geometry_transform_handling` を設定します。`UFBX_GEOMETRY_TRANSFORM_HANDLING_HELPER_NODES` はノードとジオメトリの間にヘルパーのノードを挿入します。必ずうまくいきますがノードが増えます。`..._MODIFY_GEOMETRY` は変換をメッシュの頂点に焼き込みます。きれいですがメッシュが複数のノードで共有されているときは、ヘルパーのノードに切り替わります。`..._MODIFY_GEOMETRY_NO_FALLBACK` はヘルパーのノードを決して作りません。そのかわり共有されたジオメトリでは正しく変換されないことがあります。

何も指定しなければ `..._PRESERVE` でジオメトリ変換はそのまま残ります。

## 継承モード

ノードの変換の親から子への伝わり方（継承）には、標準のもの以外があります。FBX には親の拡大縮小を無視するモードと拡大縮小と回転を別々に合成するモードがあります。標準では親の変換の行列をそのまま子の変換に掛けます。

`inherit_mode_handling` で扱いを選びます。

`..._PRESERVE` は `inherit_mode` として情報を残すだけです。標準以外のモードがあれば自分で扱います。`..._HELPER_NODES` は特殊な継承のノードに拡大縮小用のヘルパー ノードを作ります。必ず動きますがノードが増えます。`..._COMPENSATE` はボーンの拡大縮小を子の側で逆に拡大縮小して打ち消します。拡大縮小が均一でないときまたはアニメーションしているときは、ヘルパー ノードに切り替わります。`..._COMPENSATE_NO_FALLBACK` は同じ補正をヘルパー ノードなしで行います。`..._IGNORE` はすべてのノードを標準の継承に強制します。継承モードに対応していないインポーターと同じ結果になるので、いちばん単純です。ただし、見た目が元と違うことがあります。

## ピボット

ピボットは回転と拡大縮小の中心点です。FBX は回転のピボットと拡大縮小のピボット、そしてそれぞれのオフセットを持ちます。ufbx は既定ではこれを平行移動に焼き込んで、ピボットをなかったことにします（`UFBX_PIVOT_HANDLING_RETAIN`）。

`UFBX_PIVOT_HANDLING_ADJUST_TO_PIVOT` は回転と拡大縮小のピボットが一致しているとき物体をピボットの位置に移して、ジオメトリ変換に変えます。この設定は `geometry_transform_handling` の設定と一緒に使います（ジオメトリ変換を扱えない設定のままでは、変換の逃げ場がありません）。`..._ADJUST_TO_ROTATION_PIVOT` は回転のピボットに移します。空のノード（メッシュなどの属性がない、グループ用のノード）も補正されますが、`pivot_handling_retain_empties` が `true` なら空のノードの変換は元のままです。

ゲームエンジンのようにピボットが「ノードの原点」に固定されているならピボットはジオメトリ変換に変換させて、さらにジオメトリ変換を頂点に焼き込ませるという流れが自然です。

## そのほかのノードのプロパティ

ノードには表示と非表示を表す `visible` があります。メッシュのマテリアルはノードごとに上書きできます。`node->materials` がそのノードで使うマテリアルのリストです。メッシュ自体の `mesh->materials` は複数のノードで共有されたメッシュでは、正しくないことがあります。マテリアルは `node->materials` から読むのが、公式の資料の勧めです（[メッシュ](meshes.md)）。

`node->bind_pose` はバインド ポーズ（スキンを結びつけた時点の姿勢）の情報へのポインタです。使い方は公式の資料に書かれていないので、ここでは解説しません。

## よくあるミス

??? failure "メッシュの描画に `node_to_world` を使い位置がずれる"
    ジオメトリだけの変換があるファイルでは、メッシュの位置がずれます。メッシュには `geometry_to_world` を使います。

??? failure "Blender のファイルを `MODIFY_GEOMETRY` で読んで、途中のノードに半端なスケールが残る"
    Blender の 100 倍のスケールが、メッシュ側に押し込まれてノードに 0.01 倍が残ることがあります。Blender のファイルには `ADJUST_TRANSFORMS` が向いています。

??? failure "Maya のファイルを `ADJUST_TRANSFORMS` で読んで、トップのノードのスケールが 0.01 になる"
    Maya の単位は頂点に焼き込まれています。`MODIFY_GEOMETRY` を試します。

??? failure "右手系のまま DirectX で描いて、左右が反転して見える面が裏返る"
    左手系を目的にして ufbx にシーンを鏡映させます。巻き順は鏡映のときに自動で入れ替わります（`handedness_conversion_retain_winding` を使っていなければ）。

??? failure "継承モードやピボットを無視して、アニメーションのモデルが崩れる"
    FBX には特殊な継承やピボットが、普通にあります。`PRESERVE` のままで自前の変換を書くより ufbx に取り除かせるほうが簡単です。

## 関連ページ

- [ufbx（目次）](index.md)
- [FBX のノード変換の中身](fbx-transforms.md)
- [読み込みオプション](load-options.md)
- [メッシュ](meshes.md)
- [座標系](../../gamemath/coordinate-systems.md)

## 参考資料

- ufbx 公式ドキュメント「Nodes」: <https://ufbx.github.io/elements/nodes/>
- ufbx のヘッダー `ufbx.h`（`ufbx_node`、`ufbx_load_opts` と `ufbx_space_conversion`・`ufbx_geometry_transform_handling`・`ufbx_inherit_mode_handling`・`ufbx_pivot_handling` の各列挙体のコメント）: <https://github.com/ufbx/ufbx>

公式ドキュメントの「Nodes」の全文とヘッダーの該当部分を読んで書きました。`ufbx_mirror_axis` の値の名前と鏡映の既定の軸は読めた範囲では確認できておらず本文のとおり、使う版で確かめる必要があります。`target_axes` に前方向（`front`）まで指定したときの細かい挙動も解説していません。このページのコードはコンパイルしていません。
