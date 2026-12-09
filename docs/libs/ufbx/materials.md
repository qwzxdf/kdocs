---
title: ufbx のマテリアルとテクスチャ
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx のマテリアルとテクスチャ

メッシュの形が正しく出ても色が違えば別物に見えます。ところが FBX のマテリアルはツールごとに形がばらばらです。Maya は Lambert や Phong、3ds Max は Physical Material、Blender は独自のシェーダー ノード、Arnold は Standard Surface。同じ「赤い金属」でもファイルの中身はまったく違う形で保存されています。ufbx はこれらを 1 つの**PBR の形**（メタリック・ラフネス系）に読み替えて渡す機能を持っています。

このページはマテリアルの 2 つの読み方（`pbr` と `fbx`）、1 つ 1 つの項目（値とテクスチャの組）、シェーダーの種類、テクスチャのパスと埋め込み UV の変換、レイヤー化されたテクスチャまでを説明します。

!!! tip "ポイント"
    ゲームで使うならまず `material->pbr` を読みます。`base_color`・`metalness`・`roughness`・`normal_map`・`emission_color` が主な項目で、どれも「値」と「テクスチャ」を持つ `ufbx_material_map` です。値は `has_value` でテクスチャは `texture != nullptr` で、設定されているかを確かめます。テクスチャのファイル名は制作者の PC の絶対パスのことがあるので、ファイル名だけを取り出してゲームのフォルダーで探します。ufbx が変換できるのは ufbx が知っている形のマテリアルだけです。ほかは `fbx` の側で読みます。

!!! info "このページを読む前に"
    - [FBX と ufbx の基本](quickstart.md)（シーンとリスト）
    - [メッシュ](meshes.md)（`material_parts` と `node->materials`）
    - [PBR](../../3d/pbr.md)（メタリックとラフネス）

## マテリアルの 2 つの読み方

`ufbx_material` には同じマテリアルを 2 通りに見たものが入っています。

`material->fbx` は FBX が元々持っている形です。Lambert、Phong 系の項目（拡散色、鏡面色、反射、透明度、発光、環境光、鏡面の指数、バンプ、ディスプレースメントなど）を持ちます。`material->pbr` は ufbx が各種のマテリアルを PBR の形に読み替えたものです。メタリック・ラフネスを中心に鏡面、透過、サブサーフェス、布の光沢（sheen）、コート、薄膜、発光などの項目を持ちます。

ゲームのシェーダーが PBR なら `pbr` を読むのが簡単です。ufbx が元のマテリアルの種類（`shader_type`）を見分けて、項目を対応づけてくれるからです。`fbx` は `pbr` では足りないときたとえば Phong の鏡面の指数をそのまま使いたいとき、のためにあります。

### ufbx_material_map：値とテクスチャの組

`pbr` と `fbx` の各項目は `ufbx_material_map` です。1 つの項目が「単色の値」と「テクスチャ」の両方を持てます。ノーマルマップのようにテクスチャだけの項目もあります。

`value_real`、`value_vec2`、`value_vec3`、`value_vec4` は値の共用体です。何成分を使うかは `value_components` で分かります。`value_int` は整数の値です。`texture` はその項目につながるテクスチャで、なければ `nullptr` です。`has_value` は値が設定されているかどうか `texture_enabled` は、テクスチャが有効かどうかです。`feature_disabled` が `true` ならその機能自体が、マテリアルで無効になっています。

```cpp
struct GameMaterial {
  Vector4 base_color = {1, 1, 1, 1};                          // 基本色（RGBA。テクスチャがあるときは係数として掛ける）
  float metallic = 0.0f;                                      // 金属度（0 = 非金属, 1 = 金属）
  float roughness = 0.5f;                                     // 粗さ（0 = 鏡面, 1 = ざらざら）
  Vector3 emission = {0, 0, 0};                               // 自己発光の色
  std::string base_color_texture;                             // 基本色のテクスチャのファイル名（なければ空）
  std::string normal_texture;                                 // 法線マップのファイル名
};
```

この構造体に `ufbx_material` から値を詰めます。

```cpp
GameMaterial ConvertMaterial(const ufbx_material* m) {
  GameMaterial out;

  const ufbx_material_map& base = m->pbr.base_color;
  if (base.has_value) {
    out.base_color = Vector4((float)base.value_vec4.x, (float)base.value_vec4.y,
                             (float)base.value_vec4.z, (float)base.value_vec4.w);
  }
  if (base.texture != nullptr) out.base_color_texture = base.texture->filename.data;
```

`has_value` を見ずに `value_vec4` を読むと設定されていない項目の値（0 や不定）を読んでしまいます。1 つ 1 つの項目で必ず確かめます。`value_vec4` は 4 成分の値ですが `base_color` の `w` が透明度になるのか使われないのかは、ファイルとツールで違います。

```cpp
  if (m->pbr.metalness.has_value)  out.metallic  = (float)m->pbr.metalness.value_real;
  if (m->pbr.roughness.has_value)  out.roughness = (float)m->pbr.roughness.value_real;

  const ufbx_material_map& em = m->pbr.emission_color;
  if (em.has_value) {
    out.emission = Vector3((float)em.value_vec3.x, (float)em.value_vec3.y, (float)em.value_vec3.z);
  }
  if (m->pbr.normal_map.texture != nullptr) out.normal_texture = m->pbr.normal_map.texture->filename.data;

  return out;
}
```

発光は色（`emission_color`）に加えて係数 `emission_factor` を持っています。係数の項目は色に掛けて使うという意味で `_factor` と付いています。係数と色を両方読むと元のマテリアルの見た目に近くなります。

`pbr` の項目を系統ごとに挙げます。基本は `base_factor`、`base_color`、`roughness`、`metalness`、`diffuse_roughness` です。鏡面は `specular_factor`、`specular_color`、`specular_ior`、`specular_anisotropy`、`specular_rotation`。透過は `transmission_*` の一式です。サブサーフェスは `subsurface_*`、布のような縁の光沢は `sheen_*`、クリア コートは `coat_*`、薄膜は `thin_film_*` です。そのほか `opacity`、`normal_map`、`tangent_map`、`displacement_map`、`ambient_occlusion` などがあります。全部を読む必要はありません。ゲームのシェーダーが使う項目だけを読みます。

`fbx` の項目は `diffuse_factor` と `diffuse_color`、`specular_*`、`reflection_*`、`transparency_*`、`emission_*`、`ambient_*` の組、そして `specular_exponent`、`normal_map`、`bump`、`displacement` などです。

## シェーダーの種類と機能

`material->shader_type` は元のマテリアルの種類です。FBX の Lambert と Phong、OSL と Arnold の Standard Surface、3ds Max の Physical Material と PBR 系、glTF、OpenPBR、ShaderFX のグラフ、Blender の Phong、Wavefront OBJ の MTL、不明（unknown）などの値があります。ufbx はこの種類に応じて、`pbr` への変換を変えます。

`material->features` は機能ごとのフラグの集まりで PBR、金属度、拡散、鏡面、発光、透過、コート、光沢の縁（sheen）、不透明度などがそれぞれ `enabled`（有効か）と `is_explicit`（ファイルが明示しているか）を持ちます。`features.pbr.enabled` でこのマテリアルが PBR として扱えるかを判定できます。

`material->shading_model_name` は FBX に書かれたシェーディング モデルの名前（`"Phong"`、`"Lambert"` など）です。`material->shader` は拡張のシェーダー情報へのポインタで、なければ `nullptr` です。

FBX のマテリアルはツールで見た目が全然違うことがあります。ufbx の変換で見た目が合わないときは、ツール側で PBR のマテリアル（Stingray PBR や glTF のマテリアル、Blender の Principled BSDF）を書き出してもらうのが、確実です。

`use_blender_pbr_material` は Blender の PBR を変換して書き出したマテリアルを Blender の Phong シェーダーとして読み、ラフネスとメタリックのテクスチャを解釈できるようにする設定です（ヘッダーのコメントによる）。Blender から書き出したファイルで、これらのテクスチャが読めないときに試します。

## テクスチャ

`ufbx_texture` は画像そのものではなく画像の「参照」と設定です。種類は `type` でファイルのテクスチャ（`UFBX_TEXTURE_FILE`）、レイヤー化されたテクスチャ（`..._LAYERED`）、シェーダーのテクスチャ（`..._SHADER`）、手続き型（`..._PROCEDURAL`、予約）の 4 つです。

### ファイルのパス

ファイルのテクスチャは画像のパスを 3 つの形で持ちます。`filename` は読み込んだ FBX から見て解決される名前です。`absolute_filename` は絶対パスです。`relative_filename` は相対パスです（別のドライブにあるときは、絶対パスになることがあります）。どれも UTF-8 です。UTF-8 でない元の文字列は `raw_filename` などの `ufbx_blob` で読めます。

```cpp
std::string TextureFileName(const ufbx_texture* t) {
  std::string path = t->filename.data;                        // 制作者の PC の絶対パスのことがある
  size_t slash = path.find_last_of("/\\");                    // どちらの区切りも入り得る
  return slash == std::string::npos ? path : path.substr(slash + 1);   // ファイル名だけにする
}
```

制作者の PC のパスはゲームを動かす PC には存在しません。たとえば `D:\Projects\chara\tex\body.png` と入っていたら、`body.png` だけを取り出してゲームのテクスチャ フォルダーから探します。区切りは `/` も `\` も入り得るので、両方で探します。`ufbx_load_opts::path_separator` でパスの区切り文字を指定できます（既定は、Windows で `\`、それ以外で `/`）。

### 埋め込みのテクスチャ

FBX は画像を中に埋め込めます。そのとき `texture->content` に画像のバイト列が `ufbx_blob` として入ります。たとえば PNG のファイルの内容そのものです。

```cpp
if (texture->content.size > 0) {
  // content.data / content.size が、PNG や JPEG のファイルの中身そのもの
  DecodeImageFromMemory(texture->content.data, texture->content.size);
} else {
  LoadImageFromFile(TextureFileName(texture));                // 外部のファイルを探す
}
```

埋め込みの内容を読みたくないときは `ignore_embedded` を `true` にします。ファイルの中身をゲームの側で別に管理しているときは、この設定で読み込みが速くなりメモリも減ります。

`scene->texture_files` はシーンが参照している重複のないファイルの一覧です。1 つの画像ファイルを複数のテクスチャが使っていることがあります。`texture->file_index` と `has_file` でこのリストの添字を引けます。

### UV の変換とラップ

テクスチャには UV の変換が付くことがあります。`has_uv_transform` が `true` のとき `uv_transform`（位置・回転・拡大縮小）と行列の `texture_to_uv`、`uv_to_texture` が使えます。タイル状に繰り返したいテクスチャが、UV の拡大縮小で表されます。

`wrap_u` と `wrap_v` は UV が 0〜1 を超えたときの動きです。`UFBX_WRAP_REPEAT` は繰り返し `UFBX_WRAP_CLAMP` は端で止めます。これを DirectX のサンプラーの `D3D11_TEXTURE_ADDRESS_WRAP` と `CLAMP` に対応させます。`uv_set` はこのテクスチャが使う UV セットの名前です。

### レイヤー化されたテクスチャ

FBX は複数のテクスチャを重ねる「レイヤー化されたテクスチャ」を持ちます。`texture->type` が `UFBX_TEXTURE_LAYERED` のとき `texture->layers` に下から上の順で、重ねるテクスチャが入ります。各レイヤーはテクスチャ `texture`、合成の方法 `blend_mode`、不透明度 `alpha` を持ちます。

合成の方法には加算（additive）、乗算（multiply）、オーバーレイ（overlay）、スクリーン（screen）など 30 種類を超える値があります。ゲームで使うときはほとんどの場合、あらかじめ 1 枚の画像に焼き込んだものをツールから書き出してもらいます。実行時にレイヤーを合成することはあまりありません。

`texture->file_textures` はそのテクスチャを表す「ファイルのテクスチャ」の一覧です。ファイルのテクスチャなら自分自身 1 つだけが入っています。レイヤー化されたテクスチャから、元の画像を全部列挙したいときに使えます。

### シェーダーのテクスチャ

`UFBX_TEXTURE_SHADER` はシェーダー ノードのグラフとして表されたテクスチャです。3ds Max や Maya のノード ベースのマテリアルから来ます。`texture->shader` にシェーダーの種類（`type`）、名前、入力、メインのテクスチャが入ります。ここはツール固有の話が多いので、通常のゲームの資産ではファイルのテクスチャに焼き込んでもらうのが無難です。

## 外部ファイルの読み込み

OBJ の `.mtl` や頂点キャッシュのファイルのような暗黙に参照される外部ファイルは、`load_external_files` を `true` にしたときだけ ufbx が自動で開きます。信頼できない入力では危険になり得るので、既定では無効です。ファイルが見つからないと失敗しますが、`ignore_missing_external_files` を `true` にすると警告として記録されるだけになります。

## よくあるミス

??? failure "`has_value` を見ずに値を読んで、設定のない項目に 0 が入る"
    設定のない `base_color` を読むと黒（0, 0, 0, 0）になります。`has_value` が `false` なら既定の値（白、など）を使います。

??? failure "テクスチャのパスをそのまま開こうとして、制作者の PC の絶対パスが見つからない"
    ファイル名だけを取り出して、ゲームのフォルダーから探します。埋め込みなら `texture->content` を使います。

??? failure "Blender のファイルで、ラフネスとメタリックのテクスチャが読めない"
    `use_blender_pbr_material` を `true` にして読みます。

??? failure "マテリアルの見た目が、DCC ツールで見たものと違う"
    ufbx の PBR への変換は、近似です。元のツールのレンダラーの結果とは一致しません。ツール側で PBR のマテリアルを書き出してもらうかゲームの側で見た目を調整します。

??? failure "テクスチャの UV の変換を無視して、タイルの数がずれる"
    `has_uv_transform` を確かめて `uv_transform` を UV に掛けます。

## 関連ページ

- [ufbx（目次）](index.md)
- [メッシュ](meshes.md)
- [データの取り出し方](reading.md)
- [PBR](../../3d/pbr.md)

## 参考資料

- ufbx のヘッダー `ufbx.h`（`ufbx_material`、`ufbx_material_map`、`ufbx_material_pbr_map`、`ufbx_material_fbx_map`、`ufbx_texture`、`ufbx_load_opts` のコメント）: <https://github.com/ufbx/ufbx>

マテリアルとテクスチャは公式ドキュメントのサイトに専用のページがなく、このページは `ufbx.h` のコメントだけを根拠にしています。ヘッダーを読めた範囲で `ufbx_material_map` の項目と `pbr` と `fbx` の項目の名前、シェーダーの種類、`ufbx_texture` の項目、`ufbx_load_opts` の関連項目を確かめました。`pbr` の変換がシェーダーの種類ごとに具体的にどう対応づけられるかは、読めておらず解説していません。`ufbx_material_features` の個々の項目の意味、`blend_mode` の 30 種類の個別の説明も解説していません。このページのコードはコンパイルしていません。
