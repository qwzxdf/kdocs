---
title: ufbx のデータの取り出し方
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx のデータの取り出し方

ここまでのページで ufbx の個々の機能を説明しました。このページはそれらをゲームの読み込みコードとしてつなぎます。読み込みゲーム用の構造体への変換、シーンの解放という一連の流れを 1 つの関数としてたどります。詳細は各ページに戻って確認してください。

!!! tip "ポイント"
    流れは「`ufbx_load_file`（座標系・単位を指定）、ノードを回ってメッシュ・マテリアル・スキン・アニメーションを自前の構造体へコピー、`ufbx_free_scene`」です。解放したあとはシーンのポインタに触れないので、コピーを先に済ませます。実行時に毎回 FBX を読むよりビルド時に独自のバイナリへ変換するのが一般的です。

!!! info "このページを読む前に"
    - [FBX と ufbx の基本](quickstart.md)
    - [ノードと座標系](nodes.md)
    - [メッシュ](meshes.md)

## 全体の流れ

```cpp
struct GameModel {
  std::vector<MeshPart> parts;                                // メッシュ: マテリアルごとの頂点とインデックス
  std::vector<GameMaterial> materials;                        // マテリアル
  std::vector<AnimationClip> clips;                           // ベイクしたアニメーション
};

std::optional<GameModel> LoadModel(const char* path) {
  ufbx_load_opts opts = {};
  opts.target_axes = ufbx_axes_right_handed_y_up;             // 左手系にするなら、鏡映の設定を足す（ノードと座標系）
  opts.target_unit_meters = 1.0f;
  opts.space_conversion = UFBX_SPACE_CONVERSION_MODIFY_GEOMETRY;
  opts.generate_missing_normals = true;                       // 法線のないメッシュに法線を作る

  ufbx_error error;
  ufbx_scene* scene = ufbx_load_file(path, &opts, &error);
  if (scene == nullptr) {
    char message[1024];
    ufbx_format_error(message, sizeof(message), &error);      // 失敗の理由を、ログに出す
    std::println("{}", message);
    return std::nullopt;
  }
  ScenePtr guard(scene);                                      // 以降は、どの経路でも解放される
```

`ScenePtr` は[FBX と ufbx の基本](quickstart.md)の `unique_ptr` です。これで途中の `return` でも `ufbx_free_scene` が呼ばれます。

```cpp
  GameModel model;

  for (const ufbx_mesh* mesh : scene->meshes) {               // メッシュをマテリアルごとのパーツにする
    for (MeshPart& part : ConvertMesh(mesh)) model.parts.push_back(std::move(part));
  }
  for (const ufbx_material* m : scene->materials) {           // マテリアルを変換する
    model.materials.push_back(ConvertMaterial(m));
  }
  for (const ufbx_anim_stack* stack : scene->anim_stacks) {   // アニメーションをベイクして、クリップにする
    ufbx_baked_anim* bake = ufbx_bake_anim(scene, stack->anim, nullptr, &error);
    if (bake == nullptr) continue;
    model.clips.push_back(ConvertClip(scene, stack, bake));
    ufbx_free_baked_anim(bake);
  }
  return model;                                               // guard が scene を解放する。model はコピーなので安全
}
```

`ConvertMesh` は [メッシュ](meshes.md)、`ConvertMaterial` は[マテリアルとテクスチャ](materials.md)、`ConvertClip` は[アニメーション](animation.md)にあります。スキンは[スキンとブレンドシェイプ](deformers.md)の方法で、頂点に 4 本のボーンと重みを持たせボーン配列を `skin->clusters` の順に作ります。

実際には、ノードの階層も必要です。ノードを回って各ノードのメッシュと `geometry_to_world`（またはローカルの `local_transform`）を記録します。この部分は[ノードと座標系](nodes.md)のコードを使います。

## 実行時に読むかビルド時に変換するか

ゲームの起動のたびに FBX を読むと解析とメッシュの組み替えに時間を使います。変換した結果を GPU に渡せる形のバイナリとして保存しておけば、実行時はファイルを読んでバッファに転送するだけです。開発中は FBX を直接読み製品では独自形式にするのが、定石です（[ベイク](../../optimize/baking.md)、[シリアライズの速度](../../optimize/serialization-speed.md)）。

## よくあるミス

??? failure "`ufbx_free_scene` の後にノードやメッシュを触る"
    ポインタが無効です。コピーを先に済ませます。

??? failure "ノードの変換を自分で親から掛けて、二重に掛ける"
    `node_to_world` と `geometry_to_world` は親の変換を含みます。

??? failure "頂点のスキンの重みが 4 つを超えて、GPU に入らない"
    先頭の 4 つを取って、合計が 1 になるよう割り直します（[スキンとブレンドシェイプ](deformers.md)）。

## 関連ページ

- [ufbx（目次）](index.md)
- [メッシュ](meshes.md)
- [マテリアルとテクスチャ](materials.md)
- [スキンとブレンドシェイプ](deformers.md)
- [アニメーション](animation.md)
- [3D モデルの読み込みライブラリの選び方](../model-loading.md)

## 参考資料

- ufbx 公式ドキュメント: <https://ufbx.github.io/>

このページは前のページのコードをつないだ例で、公式の資料にある例ではありません。コンパイルしていません。
