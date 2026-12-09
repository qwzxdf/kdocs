---
title: ufbx の読み込みオプション
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx の読み込みオプション

ufbx の読み込みは既定のままでも動きます。ただし、ゲームに使うなら座標系の変換、不要なデータの読み飛ばしファイルが少し壊れていたときの扱いなど設定したくなる場面がすぐ来ます。それらはすべて `ufbx_load_opts` の項目です。項目が多いので目的別に分けて説明します。

!!! tip "ポイント"
    `ufbx_load_opts opts = {};` とゼロで初期化し、変えたい項目だけを書きます。座標系は `target_axes`、単位は `target_unit_meters`、変換の方式は `space_conversion`（[ノードと座標系](nodes.md)）です。ツールでファイルを調べるだけなら `ignore_all_content` で読み飛ばし、外部ファイルを開く `load_external_files` は信頼できない入力では使いません。

!!! info "このページを読む前に"
    - [FBX と ufbx の基本](quickstart.md)（`ufbx_load_opts` の初期化）
    - [ノードと座標系](nodes.md)（変換の 3 方式）

## 読み込む内容を減らす

`ignore_geometry` は頂点や面を `ignore_animation` はアニメーションのカーブを `ignore_embedded` は埋め込みの内容（テクスチャなど）を、読み飛ばします。3 つをまとめて指定するのが `ignore_all_content` で、ファイルの出どころを調べるだけのときに速く読めます。

```cpp
ufbx_load_opts opts = {};
opts.ignore_animation = true;        // 静的なモデルならカーブ不要。メモリと時間が減る
opts.ignore_embedded = true;         // テクスチャを別ファイルで管理しているなら読まない
```

`skip_skin_vertices` はスキンの頂点ごとの重みの計算を `skip_mesh_parts` はマテリアルや面グループごとのパーツの計算を省きます。使わない機能を止めると読み込みが軽くなります。`evaluate_skinning` と `evaluate_caches` は逆にスキニング後の頂点と頂点キャッシュの評価を読み込み時に行います。

## 外部ファイル

`load_external_files` は暗黙に参照される外部ファイル（ジオメトリ キャッシュ、OBJ の `.mtl`）を自動で開きます。信頼できない入力ではリスクがあるので、既定は無効です。ファイルが見つからないと失敗しますが、`ignore_missing_external_files` を使うと警告になります。`open_file_cb` でファイルの開き方（独自のパッケージなど）を差し替えられます。`open_main_file_with_default` を `true` にするとメインのファイルだけは `open_file_cb` を使いません。

`path_separator` はパスの区切り文字で Windows では `\`、ほかでは `/` です。`filename` と `raw_filename` は相対パスを解決する基準のファイル名です。メモリから読むときに基準を教えるために使います。

## 座標系と変換

次の項目が空間の変換に関わります。意味は[ノードと座標系](nodes.md)で説明しました。

`target_axes`・`target_unit_meters`・`target_camera_axes`・`target_light_axes` が変換の目標です。`space_conversion` で方式を選びます。`handedness_conversion_axis` と `handedness_conversion_retain_winding`、`reverse_winding` が鏡映と面の向きです。`geometry_transform_handling`・`inherit_mode_handling`・`pivot_handling`（と `pivot_handling_retain_empties`）が FBX 特有の変換の扱いです。`geometry_transform_helper_name` と `scale_helper_name` は ufbx が足すヘルパー ノードの名前です。`use_root_transform` と `root_transform` でルートの変換を自分で上書きできます。

## 法線・接線・欠けたデータ

`generate_missing_normals` は法線のないメッシュに法線を作ります。`normalize_normals` と `normalize_tangents` は法線と接線を正規化します。`retain_vertex_attrib_w` は法線・接線の W 成分を残します。`key_clamp_threshold` は特定の補間方式のキーの値を抑えるしきい値です。

## 壊れたファイルへの対応

`strict` を `true` にすると少しでも壊れたファイルは読み込みません。逆に、`allow_nodes_out_of_root`、`allow_missing_vertex_position`、`allow_empty_faces`、`connect_broken_elements` は壊れた構造を許します。`index_error_handling` は範囲外のインデックスの扱いです（[メッシュ](meshes.md)）。`unicode_error_handling` は不正な UTF-8 の扱いです。

`unicode_error_handling` の値は U+FFFD に置き換える（`REPLACEMENT_CHARACTER`）、`_` にする（`UNDERSCORE`）、`?` にする（`QUESTION_MARK`）、取り除く（`REMOVE`）、読み込みを失敗させる（`ABORT_LOADING`）です。`UNSAFE_IGNORE` はそのまま通しますが UTF-8 の保証が崩れるので `allow_unsafe` が必要です。

`disable_quirks` は書き出したツールを見て読み方を変える ufbx の補正を止めます。`force_single_thread_ascii_parsing` は ASCII の FBX をより寛容な単一スレッドで読みます。`node_depth_limit` はノードの階層の深さの上限で、0 なら無制限です。`allow_unsafe` は安全の保証を崩す設定を許可するスイッチです。使うほど結果のポインタに `nullptr` や不正な値が混ざり得ます（`metadata.is_unsafe` で分かります）。

## 進捗とキャンセル

`progress_cb` に関数を渡すと読み込みの途中で呼ばれます。`UFBX_PROGRESS_CANCEL` を返すと読み込みは `UFBX_ERROR_CANCELLED` で止まります。`progress_interval_hint` は呼び出しの間隔のおよそのバイト数、`file_size_estimate` は進捗の割合を出すためのファイルサイズの見積もりです。大きなファイルを読むエディターで、プログレスバーを出す用途です。

## ファイル形式の判定と OBJ

`file_format` で形式を強制し `file_format_lookahead`（既定 16 kB）で、判定に先読みするバイト数を決めます。`no_format_from_content` と `no_format_from_extension` で中身と拡張子による判定を止められます。

ufbx は Wavefront OBJ も読めます。`obj_*` の項目がそれで `obj_mtl_path` や `obj_mtl_data` で `.mtl` を指定し、`obj_unit_meters` と `obj_axes` で OBJ の単位と軸を伝えます。`obj_merge_objects`・`obj_merge_groups`・`obj_split_groups` はメッシュの分け方です。OBJ はこのサイトの主題ではないので、ここでは項目を挙げるにとどめます。

## 内部の設定

`temp_allocator` と `result_allocator`、`thread_opts` はメモリとスレッドの設定です（[メモリとスレッド](errors-memory.md)）。`retain_dom` は FBX の生の構造を `ufbx_dom_node` として残します。`read_buffer_size` はファイルの読み取りバッファの大きさです。

## よくあるミス

??? failure "設定を足したのに効かない、または `UNINITIALIZED_OPTIONS` で失敗する"
    構造体をゼロで初期化していません。`ufbx_load_opts opts = {};` にします。

??? failure "信頼できないファイルで `load_external_files` を有効にする"
    外部のファイルを自動で開くので、意図しないファイルの読み込みにつながり得ます。必要なときだけにします。

??? failure "`allow_unsafe` や `UNSAFE_IGNORE` を気軽に使う"
    UTF-8 とインデックスの保証がなくなり後続のコードがメモリ不正アクセスになり得ます。

## 関連ページ

- [ufbx（目次）](index.md)
- [ノードと座標系](nodes.md)
- [メモリとスレッド](errors-memory.md)

## 参考資料

- ufbx のヘッダー `ufbx.h`（`ufbx_load_opts` と関連する列挙体のコメント）: <https://github.com/ufbx/ufbx>

`ufbx_load_opts` の全項目と `ufbx_unicode_error_handling`・`ufbx_index_error_handling` などの列挙体は、ヘッダーのコメントを読んで書きました。`ufbx_progress_cb` の引数の型、`thread_opts` の詳細、OBJ の各項目の細かい動作は解説していません。このページのコードはコンパイルしていません。
