---
title: ufbx のエレメントとプロパティ
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx のエレメントとプロパティ

FBX の中身はメッシュ、ノード、マテリアル、ライト、アニメーションのカーブ、と種類がたくさんあります。これらを 1 つずつ別の仕組みで扱うと「名前で探す」「共通の情報を読む」といった基本の操作が、型ごとに書き直しになってしまいます。ufbx は FBX の中のあらゆるものを**エレメント**という共通の枠で包んで、この問題を避けています。

このページはエレメントの共通部分、2 種類の ID（番号）、そして FBX が「何でも入る箱」として持っているプロパティの扱いを説明します。`scene->nodes` のように型ごとの配列から読むだけなら意識しなくてよい話ですが、ライトの強さが 100 倍で入っている理由やユーザー定義の値の読み方は、ここを知らないと分かりません。

!!! tip "ポイント"
    ufbx の `ufbx_node` や `ufbx_mesh` は、どれも先頭に `ufbx_element` の共通部分（`name`、`props`、`element_id`、`typed_id`）を持ちます。`element_id` はシーン全体で一意、`typed_id` は同じ種類の中で一意の番号で、シーンの配列の添字として使えます。値は `ufbx_node::local_transform` のように型付きの項目へ解釈して渡されますが、元のキーと値の組（`props`）も読めます。ただし元の値と解釈後の値は同じとは限りません。

!!! info "このページを読む前に"
    - [FBX と ufbx の基本](quickstart.md)（シーンとリストの形）

## エレメントとは

`ufbx_node`、`ufbx_mesh`、`ufbx_material` といった型はどれも `ufbx_element` を先頭に埋め込んだ構造体です。そのため、どれでも `ufbx_element` として扱え共通の項目をそのまま読めます。

共通の項目でよく使うのは次の 4 つです。`name` は FBX に書かれた名前（UTF-8）です。`props` は FBX 本来のプロパティの集まりです。`element_id` と `typed_id` は次の節で説明する番号です。

```cpp
for (ufbx_node* node : scene->nodes) {
  std::println("ノード {}（element_id={}, typed_id={}）",
               node->name.data, node->element_id, node->typed_id);
}
```

C++ では `ufbx_as_node(element)` のような関数で、`ufbx_element*` から具体的な型へ変換できます。要素の種類が違えば `nullptr` が返ります。`ufbx_as_` の付く関数はメッシュ、ライト、カメラなど 40 種類以上が用意されています。

ufbx が知らない種類の要素は `ufbx_unknown` として `scene->unknowns` に入ります。ゲームのアセットで出会うことは少ないですが、特殊な機能を使ったツールのファイルで見かけることがあります。

## 2 種類の ID

エレメントには番号が 2 つ付きます。

`element_id` はシーンに含まれるすべてのエレメントを通した一意の番号です。`scene->elements[element_id]` でそのエレメントを引き戻せます。`typed_id` は同じ種類の中だけで一意の番号です。ノードなら `scene->nodes[typed_id]`、メッシュなら `scene->meshes[typed_id]` が同じ要素を指します。

```cpp
ufbx_mesh* mesh = scene->meshes[3];
ufbx_node* same = scene->nodes[mesh->instances[0]->typed_id];   // メッシュを使うノードの typed_id から、ノード配列を引く
```

番号で保持しておく使い方はポインタを保存するより安全な場面があります。たとえば、ゲーム用のデータに変換するときに「メッシュ N 番」と記録しておけば、ufbx のポインタを持ち回らずに済みます。

同じファイルを同じ設定で読み直したなら番号は変わりません。しかし、ツールから書き出し直したファイルでは、番号が変わることがあります。番号はファイルの外に保存して使うものではありません。FBX の作り直しのたびに変わり得るので、保存したい識別子には名前を使います。

`ufbx_node` などの属性はどのノードに使われているかを `instances` で持ちます。1 つのメッシュを複数のノードで共有している（インスタンス）ことが FBX では普通にあるので、「メッシュからノードを探す」ときに使います（[ノードと座標系](nodes.md)）。

## 名前で探す

ノードやマテリアルを名前で探す関数があります。

```cpp
ufbx_node* hand = ufbx_find_node(scene, "RightHand");
if (hand == nullptr) {
  // 見つからない。名前の大文字小文字や、ツールが付けた接頭辞（"Armature|" など）を確かめる
}
ufbx_material* skin = ufbx_find_material(scene, "Skin");
ufbx_anim_stack* walk = ufbx_find_anim_stack(scene, "Walk");
```

`ufbx_find_node` は名前が一致するノードを返し、なければ `nullptr` です。同じ名前のノードが複数あるときはそのうちの 1 つが返ります。FBX では同じ名前のノードを持てるので、名前だけで一意に決まる保証はありません。`scene->elements_by_name` は名前と種類で並べ替えた配列で、同じ名前のものを全部調べたいときに使えます。

## プロパティ

FBX は各エレメントにキーと値の組（プロパティ）を大量に持たせます。ノードの位置、ライトの色、マテリアルの拡散色、ユーザーが Maya で付けたメモ。ほぼすべての情報が最終的にはこのプロパティの形で保存されています。

ufbx はよく使われるプロパティを解釈して、型付きの項目に入れてくれます。ノードの `local_transform`、ライトの `intensity`、メッシュの属性などがそうです。普段はそれを読めば足ります。

それでも `props` を直接読みたい場面は 3 つあります。アニメーションのカーブがどのプロパティを動かすかを調べるときユーザーが追加した独自のプロパティを読むとき、ufbx が解釈しない特殊なマテリアルを読むときです。

```cpp
const ufbx_props& props = node->props;
ufbx_real hp = ufbx_find_real(&props, "HitPoints", 100.0);          // なければ既定値 100.0 が返る
ufbx_vec3 color = ufbx_find_vec3(&props, "TintColor", ufbx_vec3{1, 1, 1});
ufbx_string tag = ufbx_find_string(&props, "Tag", ufbx_empty_string);
int32_t layer = (int32_t)ufbx_find_int(&props, "Layer", 0);
bool is_trigger = ufbx_find_bool(&props, "IsTrigger", false);
```

`ufbx_find_real`、`ufbx_find_vec3`、`ufbx_find_int`、`ufbx_find_bool`、`ufbx_find_string`、`ufbx_find_blob` は名前でプロパティを探して、型に合わせて値を返します。見つからなければ最後の引数に渡した既定値が返ります。

`ufbx_find_prop` は値ではなく `ufbx_prop` 自体（型、フラグ、値）を返します。見つからなかったときは `UFBX_PROP_FLAG_NOT_FOUND` が立った `ufbx_prop` が返ります。

ゲーム用のメタデータ（当たり判定の種類、スポーン位置の種類など）を DCC ツールのユーザー定義プロパティで持たせるのは、制作側と相談して決める価値のある手段です。ツール側で `Custom Properties`（Maya ならカスタム アトリビュート、Blender ならカスタム プロパティ）に値を入れて書き出すと FBX の `props` に載ります。ただし、どのツールがどのように書き出すかは ufbx の公式の資料には書かれていません。実際のファイルで確かめてください。

### 元の値と解釈後の値は違う

`props` に入っている値はファイルに書かれた値そのままです。解釈後の項目は ufbx が単位や慣習を直したあとの値です。公式の資料の例ではライトの強さがこれに当たります。

FBX はライトの強さを「実際の値の 100 倍」で保存しています。強さ 2.0 のライトはファイルでは `Intensity` が 200 です。ufbx はこれを 100 で割って、`ufbx_light::intensity` に 2.0 を入れます。`ufbx_find_real(&light->props, "Intensity", 0)` で直接読むと 200 が返ります。

```cpp
ufbx_light* light = scene->lights[0];
std::println("解釈後: {:.2f}", light->intensity);                                  // 2.00
std::println("元の値: {:.2f}", ufbx_find_real(&light->props, "Intensity", 0.0));  // 200.00
```

「解釈後の項目があるなら必ずそれを使う」のが原則です。`props` の値は ufbx が補正する前の値なので、自分で同じ補正を書く必要が出ます。

## 解釈した項目の主なもの

ufbx が解釈して型付きの項目にしているものをいくつか挙げます。どれも次のページ以降で詳しく説明します。

ノードは `local_transform`（位置・回転・拡大縮小）、各種の行列、`parent` と `children`、`mesh` や `light` などの属性へのポインタを持ちます（[ノードと座標系](nodes.md)）。メッシュは頂点と面と属性を持ちます（[メッシュ](meshes.md)）。マテリアルは `pbr` と `fbx` の 2 通りの読み方を持ちます（[マテリアルとテクスチャ](materials.md)）。スキンとブレンドシェイプは「デフォーマー」にまとまっています（[スキンとブレンドシェイプ](deformers.md)）。アニメーションはスタック、レイヤー、カーブの階層です（[アニメーション](animation.md)）。

ライトは色 `color`、強さ `intensity`、向き `local_direction`、種類 `type`（点・平行・スポット・面・ボリューム）、減衰 `decay`（なし・1 次・2 次・3 次）、スポットの内側と外側の角度、影を落とすかどうかといった項目を持ちます。カメラは投影の種類（透視・正射影）、画角（度、またはその tan）、アスペクト比、近くと遠くのクリップ面、焦点距離などを持ちます。FBX のカメラの既定の向きは +X、ライトの既定の向きは −Y です。向きを変換する設定が `target_camera_axes` と `target_light_axes` です（[読み込みオプション](load-options.md)）。ボーンは見た目用の半径と相対的な長さだけを持ちます。変換のデータはノード側にあります。

## よくあるミス

??? failure "ライトの強さを `props` から読んで、100 倍の値を使ってしまう"
    FBX は強さを 100 倍で保存しています。解釈後の `ufbx_light::intensity` を使います。

??? failure "`element_id` や `typed_id` をファイルの外に保存して、あとで読み直したファイルとずれる"
    番号は書き出し直しで変わります。保存したい識別子には名前を使います。

??? failure "`ufbx_find_node` で名前の一致するノードが 1 つだけだと思い込む"
    FBX は同じ名前のノードを許します。意図したノードが返らないときは `elements_by_name` で全部調べるかツール側で名前を一意にしてもらいます。

## 関連ページ

- [ufbx（目次）](index.md)
- [FBX と ufbx の基本](quickstart.md)
- [ノードと座標系](nodes.md)
- [メッシュ](meshes.md)

## 参考資料

- ufbx 公式ドキュメント「Elements」: <https://ufbx.github.io/elements/>
- ufbx のヘッダー `ufbx.h`（`ufbx_element`、`ufbx_scene`、`ufbx_light`、`ufbx_camera`、`ufbx_find_*` のコメント）: <https://github.com/ufbx/ufbx>

公式ドキュメントの「Elements」の全文とヘッダーの該当部分を読んで書きました。`ufbx_prop` と `ufbx_props` の構造体の内部の詳細（型の列挙、フラグの全種類）は読めた範囲では確認できておらずここでは解説していません。ユーザー定義プロパティの書き出し方がツールごとにどう違うかは、公式の資料に記述がありません。このページのコードはコンパイルしていません。
