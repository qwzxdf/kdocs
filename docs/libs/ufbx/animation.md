---
title: ufbx のアニメーション
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx のアニメーション

FBX のアニメーションをそのままゲームで再生するのは、見た目より難しい作業です。キーフレームは 3 次曲線で結ばれ時間の進み方も非線形です。回転はオイラー角で回転の順序もファイルごとに違います。事前回転、ピボット、レイヤーの合成まで考えると自前で正しく解釈するのは大変です。ufbx はこの評価を肩代わりする機能を持っています。

このページは FBX のアニメーションの構造（スタック・レイヤー・カーブ）から始めて、ゲームで最もよく使う**ベイク**（一定のレートで焼き込む）、時刻を指定して姿勢を求める評価の関数、カーブとキーフレームそのものの読み方までを説明します。

!!! tip "ポイント"
    ゲームで使うなら `ufbx_bake_anim` が第一候補です。キーフレームを位置・回転（クォータニオン）・拡大縮小の「線形補間のキー」に変換してくれるのであとは、自分のアニメーションのクリップにコピーするだけです。3 次補間とオイラー角のカーブは `resample_rate`（既定 30）で再サンプリングされます。時刻を 1 つ指定して姿勢が欲しいだけなら `ufbx_evaluate_transform` を使います。時間の単位はどの関数でも秒（`double`）です。

!!! info "このページを読む前に"
    - [ノードと座標系](nodes.md)（ノードの変換と座標系の変換）
    - [スキンとブレンドシェイプ](deformers.md)（アニメーションで動くスキンの姿勢）
    - [スキニングとアニメーション](../../3d/skinning-animation.md)（ボーン行列の考え方）

## アニメーションの構造

FBX のアニメーションは**スタック**の中に**レイヤー**が入る構造です。`ufbx_anim_stack` は 1 つのクリップ（テイク）に当たります。歩き走りジャンプが別々のスタックです。スタックは `time_begin` と `time_end`（秒）で、再生の範囲を持ちます。

```cpp
for (const ufbx_anim_stack* stack : scene->anim_stacks) {
  std::println("クリップ {}: {:.2f} 〜 {:.2f} 秒（レイヤー {} 枚）",
               stack->name.data, stack->time_begin, stack->time_end, stack->layers.count);
}
```

スタックの中の `ufbx_anim_layer` はアニメーションの層です。Maya などでは基本のアニメーションの上に手の調整を別のレイヤーで重ねます。レイヤーは重み `weight` と合成の方法（`blended`、`additive`、`compose_rotation`、`compose_scale`）を持ちます。重みがアニメーションする（`weight_is_animated`）こともあります。

ufbx は評価の対象を `ufbx_anim` という 1 つの型にまとめています。`ufbx_anim` は時間の範囲、レイヤーのリスト、上書きの設定を持つ記述子です。得るには 4 つの方法があります。シーンの既定は `scene->anim`、スタック単位は `stack->anim`、レイヤー単位は `layer->anim`、そして `ufbx_create_anim` で自分で作る方法です。レイヤー単位に評価したいときにスタック全体と同じ関数が使えるので、便利です。

## ベイクする（ufbx_bake_anim）

ゲームで再生するアニメーションは事前に「焼き込んで」おくのが基本です。`ufbx_bake_anim` はノードの変換のアニメーションを**線形補間の位置・クォータニオンの回転・拡大縮小のキー**に変換します。3 次補間のカーブとオイラー角は `resample_rate` の頻度で再サンプリングされて、クォータニオンに変換されます。すでにキーが十分に密なトラックは `minimum_sample_rate` を基準に再サンプリングされません。

まず、公式の資料の例にならってキーの数を表示します。

```cpp
void BakeAndPrint(ufbx_scene* scene, ufbx_anim* anim) {
  ufbx_error error;
  ufbx_baked_anim* bake = ufbx_bake_anim(scene, anim, nullptr, &error);   // nullptr の設定 = 既定
  if (bake == nullptr) {
    std::println("ベイクに失敗: {}", error.description.data);
    return;
  }

  for (const ufbx_baked_node& bn : bake->nodes) {
    const ufbx_node* node = scene->nodes[bn.typed_id];        // typed_id でノードに戻る
    std::println("  {}: 位置 {} キー、回転 {} キー、拡大縮小 {} キー",
                 node->name.data, bn.translation_keys.count, bn.rotation_keys.count, bn.scale_keys.count);
  }

  ufbx_free_baked_anim(bake);                                 // ベイク結果は、シーンとは別に解放する
}
```

`bake->nodes` はアニメーションするノードごとの結果です。ノードは `typed_id` で `scene->nodes[...]` に引き戻せます。キーのない成分は `constant_translation`、`constant_rotation`、`constant_scale` が定数の値を持ちます（アニメーションしない成分）。結果は `ufbx_free_baked_anim` で解放します。シーンを解放してもベイクの結果は解放されません。

### ゲームのクリップにコピーする

ベイクした結果はゲームの構造体にコピーします。

```cpp
struct Key3 { float time; Vector3 value; };
struct KeyQ { float time; Quaternion value; };

struct NodeTrack {
  int node_index;                                             // ゲームのボーンの番号
  std::vector<Key3> translation;
  std::vector<KeyQ> rotation;
  std::vector<Key3> scale;
};

struct AnimationClip {
  std::string name;
  float duration = 0.0f;                                      // 秒
  std::vector<NodeTrack> tracks;
};
```

```cpp
AnimationClip ConvertClip(const ufbx_scene* scene, const ufbx_anim_stack* stack, const ufbx_baked_anim* bake) {
  AnimationClip clip;
  clip.name = stack->name.data;
  clip.duration = (float)bake->playback_duration;             // 再生の長さ（秒）

  for (const ufbx_baked_node& bn : bake->nodes) {
    NodeTrack track;
    track.node_index = (int)bn.typed_id;                      // ゲームのボーン番号を、ufbx の typed_id と同じにしておく例

    for (const ufbx_baked_vec3& k : bn.translation_keys) {
      track.translation.push_back({(float)k.time, Vector3((float)k.value.x, (float)k.value.y, (float)k.value.z)});
    }
    for (const ufbx_baked_quat& k : bn.rotation_keys) {
      track.rotation.push_back({(float)k.time, Quaternion((float)k.value.x, (float)k.value.y,
                                                          (float)k.value.z, (float)k.value.w)});
    }
    for (const ufbx_baked_vec3& k : bn.scale_keys) {
      track.scale.push_back({(float)k.time, Vector3((float)k.value.x, (float)k.value.y, (float)k.value.z)});
    }
    clip.tracks.push_back(std::move(track));
  }
  return clip;
}
```

`time` は秒です。`value` は親ノードから見たローカルな値です。再生のときはキーのあいだを位置と拡大縮小は線形補間、回転は球面線形補間（`Quaternion::Slerp`）で補間します。この補間はベイクで線形補間として焼いたキーを前提にしています。

各キーには `flags` が付きます。`UFBX_BAKED_KEY_KEYFRAME`（0x8）は元のキーフレームの位置、`..._STEP_LEFT`、`..._STEP_RIGHT`、`..._STEP_KEY` はステップ（階段状）のアニメーションを表すためのフラグ、`..._REDUCED` はキーの削減で間引かれたあとに残ったキーです。ステップのアニメーション（表示と非表示の切り替えなど）を線形補間で再生すると、中間の値が出てしまうのでフラグを見て補間を止めます。

### ベイクの設定

`ufbx_bake_opts` で焼き方を調整します。設定はゼロで初期化して使うものだけを埋めます。

```cpp
ufbx_bake_opts opts = {};
opts.resample_rate = 30.0;                                    // カーブを 1 秒に 30 回サンプリングする
opts.minimum_sample_rate = 19.5;                              // これ以上の密度のキーは、再サンプリングしない
opts.trim_start_time = true;                                  // アニメーションの開始を 0 秒にそろえる
opts.key_reduction_enabled = true;                            // 直線に乗るキーを間引く
opts.key_reduction_threshold = 0.000001;                      // 許容する誤差（負の値で無効）

ufbx_baked_anim* bake = ufbx_bake_anim(scene, stack->anim, &opts, &error);
```

`resample_rate` は 3 次補間やオイラー角のカーブを焼くときの 1 秒あたりのサンプル数です。既定は 30 です。大きくするほど元の曲線に近づきますが、キーが増えます。見積もりの例を挙げます。10 秒のクリップで 60 本のボーンが全部アニメーションし、位置・回転・拡大縮小の 3 トラックを 30 サンプル/秒で焼くとキーは `10 × 30 × 60 × 3 = 54,000` 個になります。1 つが 16〜20 バイト程度とすると、約 1 MB です。

`minimum_sample_rate` は既定 19.5 です。すでにこれ以上の頻度で打たれたキーのトラックは、再サンプリングしません。`maximum_sample_rate` は逆に近すぎるキーを取り除きます。

`trim_start_time` はキーの時刻を先頭が 0 になるようにずらします。FBX の元のクリップが 1 秒や 100 フレームから始まっていると、再生の側で開始時刻の扱いが面倒になるので、有効にしておくと楽です。`no_resample_rotation` は回転のキーを再サンプリングしません。`bake_transform_props` はノードの変換の元のプロパティも焼き込みます。`skip_node_transforms` はノードの変換を焼かずそのほかのプロパティだけを焼きます。

`step_handling` はステップの接線のキーをどう表すかです。`step_custom_duration` と `step_custom_epsilon` がカスタムの方法のときの時間と許容値です。`max_keyframe_segments` は 1 つのキーフレームの区間を最大で何個の線分に分けるか（既定 32）です。`ignore_layer_weight_animation` はレイヤーの重みのアニメーションを無視します。

`key_reduction_enabled` を有効にすると直線の上に乗るキーを間引きます。しきい値 `key_reduction_threshold` の既定は 0.000001 です。回転も間引くなら `key_reduction_rotation` を有効にします。間引きの繰り返しの上限が `key_reduction_passes`（既定 4）です。

ノードの変換以外のプロパティ、たとえばライトの色やマテリアルのパラメーターのアニメーションもベイクされます。`bake->elements` にエレメントごとの結果が、プロパティ名とキーの組で入ります。

## 時刻を指定して評価する

ベイクせずある時刻の姿勢だけが欲しい場面もあります。エディターのプレビューやデバッグの表示などです。

```cpp
const ufbx_anim_stack* stack = scene->anim_stacks[0];
double time = 0.5;                                            // 秒

ufbx_transform t = ufbx_evaluate_transform(&stack->anim, node, time);   // その時刻の、親から見た変換
Vector3 position((float)t.translation.x, (float)t.translation.y, (float)t.translation.z);
Quaternion rotation((float)t.rotation.x, (float)t.rotation.y, (float)t.rotation.z, (float)t.rotation.w);
Vector3 scale((float)t.scale.x, (float)t.scale.y, (float)t.scale.z);
```

`ufbx_evaluate_transform` はノードの変換を位置・回転・拡大縮小で返します。ブレンドシェイプの重みは `ufbx_evaluate_blend_weight`、1 つのプロパティは `ufbx_evaluate_prop`、全プロパティは `ufbx_evaluate_props` で評価します。さらに下の層にはアニメーションの値を直接評価する `ufbx_evaluate_anim_value_real`、`ufbx_evaluate_anim_value_vec3` とカーブを評価する `ufbx_evaluate_curve` があります。

シーン全体をある時刻の状態にしたいときは、`ufbx_evaluate_scene(scene, anim, time, nullptr, &error)` を使います。アニメーションを適用した新しいシーンが返ります。重い処理ですがスキニング後のメッシュまで得られます（`evaluate_skinning` を指定したとき）。返ったシーンは `ufbx_free_scene` で解放します。

毎フレーム `ufbx_evaluate_transform` を呼ぶとゲームでは重すぎます。実行時はベイクして自前のクリップから補間するのが基本です。

## カーブとキーフレーム

ベイクで足りない特殊な用途のために元のカーブも読めます。`ufbx_anim_layer` は `anim_values`（束ねた値）と `anim_props`（エレメントとプロパティ名で引ける値）を持ちます。`ufbx_anim_value` は既定値 `default_value` と成分ごとのカーブ `curves[3]`（なければ `nullptr`）を持ちます。

`ufbx_anim_curve` は時刻順のキーフレームのリスト `keyframes` と範囲の外のふるまいを持ちます。範囲の外は `pre_extrapolation` と `post_extrapolation` で決まり定数・繰り返し・ミラー・傾きの延長・相対的な繰り返しの 5 つがあります。繰り返しの回数 `repeat_count` が負なら無限に繰り返します。値と時間の範囲は `min_value`、`max_value`、`min_time`、`max_time` です。

```cpp
const ufbx_anim_curve* curve = value->curves[0];              // X 成分
for (const ufbx_keyframe& key : curve->keyframes) {
  std::println("{:.3f} 秒: {}（補間 {}）", key.time, key.value, (int)key.interpolation);
}
```

`ufbx_keyframe` は時刻 `time`（秒）、値 `value`、補間の方法 `interpolation`、左右の接線 `left` と `right` を持ちます。補間は**そのキーから次のキーまで**の区間の方法です。定数（直前の値を保つ `CONSTANT_PREV`、次の値へ飛ぶ `CONSTANT_NEXT`）、線形、3 次の 4 つがあります。3 次の区間は前のキーの右の接線と次のキーの左の接線で、ベジェ曲線になります。接線 `ufbx_tangent` は時間方向の成分 `dx` と値方向の成分 `dy` を持ちます。

3 次のカーブを自分で評価するのは面倒です。この点が公式の資料が評価の関数を使うことを勧める理由です。

## 時間の扱い

ufbx の時間は秒（`double`）で表されます。FBX の内部では整数の「KTime」で持たれていますが、ufbx がそれを秒に直します。`scene->settings.frames_per_second` がファイルのフレーム レートです。キーの位置をフレーム番号で扱いたいときに使います。たとえば 30 FPS のファイルで 2 秒は、60 フレーム目です。

## よくあるミス

??? failure "実行時に毎フレーム `ufbx_evaluate_transform` を呼んで重い"
    評価はゲームの再生用ではありません。`ufbx_bake_anim` で焼いて自前のクリップから補間します。

??? failure "ステップのアニメーションを線形補間で再生して、中間の値が出る"
    表示と非表示、アイテムの切り替えのような値はステップです。キーの `flags` の `STEP_*` を見て補間しません。

??? failure "クォータニオンの補間に線形補間を使って、回転が不自然になる"
    回転は球面線形補間（`Quaternion::Slerp`）で補間します。

??? failure "ベイクの結果を `ufbx_free_scene` の後でも使えると思う"
    ベイクの結果は別に確保されていて、シーンの解放では解放されません。`ufbx_free_baked_anim` を呼びます。ただし、`typed_id` で `scene->nodes` を引くならシーンは生きている必要があります。

??? failure "クリップの開始時刻がずれて、再生が最初から始まらない"
    `trim_start_time` を `true` にして開始を 0 秒にそろえます。

## 関連ページ

- [ufbx（目次）](index.md)
- [スキンとブレンドシェイプ](deformers.md)
- [データの取り出し方](reading.md)
- [スキニングとアニメーション](../../3d/skinning-animation.md)
- [ベイク](../../optimize/baking.md)

## 参考資料

- ufbx 公式ドキュメント「Animation」: <https://ufbx.github.io/elements/animation/>
- ufbx のヘッダー `ufbx.h`（`ufbx_anim_stack`、`ufbx_anim_layer`、`ufbx_anim`、`ufbx_anim_curve`、`ufbx_keyframe`、`ufbx_bake_opts`、`ufbx_baked_*` のコメント）: <https://github.com/ufbx/ufbx>

公式ドキュメントの「Animation」の全文とヘッダーの該当部分を読んで書きました。`ufbx_baked_anim` の `playback_duration` という項目の名前はヘッダーのコメントからは「再生の長さ」と読み取った範囲で、使う版で確認してください。`ufbx_create_anim` の上書きの設定、`step_handling` の各値、`ufbx_evaluate_scene` の評価フラグは読めておらず解説していません。ベイクのキー数の見積もりは資料にない筆者の計算例です。このページのコードはコンパイルしていません。
