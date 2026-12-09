---
title: FBX と ufbx の基本
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX と ufbx の基本

3D モデルを Maya や Blender で作って、ゲームに持ち込もうとするとまず「どの形式で受け渡すか」で悩みます。FBX はほぼすべての制作ツールが書き出せて読み込めるいちばん通りの良い形式です。ところが仕様は公開されておらず自分でファイルを解析するのは現実的ではありません。そこで使うのが ufbx です。`ufbx.c` と `ufbx.h` を置くだけで FBX を読んで中身を C の構造体として渡してくれます。

このページは FBX がどんな形式か ufbx で最小のファイルを読む手順、エラーと警告の扱い ufbx のデータ型の約束、シーン全体の構造と寿命をまとめます。座標系やメッシュの細かい話はこのあとのページに分けてあります。

!!! tip "ポイント"
    FBX は Autodesk の独自形式で、仕様が公開されていません。ufbx はファイルを `ufbx_load_file` で読み失敗すると `nullptr` を返して `ufbx_error` に理由を入れます。読み込みの設定は `ufbx_load_opts` に書き必ずゼロで初期化します。読み終えたシーンは `ufbx_free_scene` で解放し、解放したあとのポインタには触りません。可変長のデータは文字列・バイト列・リストの 3 種類の型に包まれています。

!!! info "このページを読む前に"
    - [ufbx（FBX の読み込み）](index.md)（このセクション全体の地図と、読む順番）
    - [3D モデルの読み込みライブラリの選び方](../model-loading.md)（なぜ FBX と ufbx を選ぶのか）

## FBX とは

FBX はもともと Kaydara 社の MotionBuilder のための形式で、のちに Autodesk が引き継ぎました。メッシュだけでなくマテリアル、テクスチャ、ボーン、アニメーション、カメラ、ライト、さらにツール固有の情報までを 1 つのファイルに入れられます。拡張子は `.fbx` のまま中身はバイナリと ASCII（テキスト）の 2 通りがあります。

ファイルの形式は Autodesk の公式の資料でも「公開していない」と明記されています。読み書きには Autodesk の FBX SDK を使うことが想定されていて、その SDK はソースが公開されておらず再配布にも許可が要ります（[FBX SDK](../fbxsdk/index.md)）。ufbx はこの FBX を独自に解析するライブラリで、FBX SDK を使いません。ライセンスは MIT またはパブリックドメインのどちらかを選べるので、製品に組み込みやすくなっています。

FBX は「制作ツールの間でデータをやり取りする」ための形式です。実行時に軽く読む配るといった用途にはもともと向いていません。glTF は逆の設計で仕様が公開され GPU に渡しやすい形に整えてあります。

| | FBX | glTF |
| --- | --- | --- |
| 目的 | 制作ツール間のやり取り | 配布・実行時の読み込み |
| 仕様 | 非公開（Autodesk） | 公開（Khronos） |
| 読み込み | 複雑（ufbx・FBX SDK） | 簡単（tinygltf・fastgltf） |
| PBR | ツール依存で形がまちまち | 標準（メタリック・ラフネス） |
| 向く用途 | 制作パイプラインの入口 | ゲーム・Web の実行時 |

制作側から FBX で受け取って、ゲーム用に glTF や独自のバイナリへ変換する流れがよくあります（[ベイク](../../optimize/baking.md)）。小さなゲームなら FBX をそのまま実行時に読む選択もあります。

## ufbx の特徴

ufbx は C99 / C++11 の単一ソースのライブラリで、依存するのは標準 C ライブラリだけです。公式の説明では不正なファイルやメモリ不足を安全に扱えること C++ と Rust の束縛では範囲を検査するスライスが使えること、徹底したテストとファジングを受けていることが特徴に挙がっています。読み込み専用で FBX の書き出しはできません。

速度については公式の資料に FBX SDK との比較の数字が出てこないので、このページでは「速い」と断定しません。ゲームでは読み込みを制作時（ビルド時）に済ませるなら速度が問題になることは少ないはずです。

## 最小の読み込み

まず、ファイルを読んでノードの名前を出すだけのプログラムです。ここで使う型と関数はすべて後のページで詳しく説明します。

```cpp
#include <print>

#include "ufbx.h"

int main() {
  ufbx_load_opts opts = {};                                  // 必ずゼロ初期化する。ゼロが「既定の設定」を意味する
  ufbx_error error;                                          // 失敗したときの理由が入る（成功時は触られない）

  ufbx_scene* scene = ufbx_load_file("model.fbx", &opts, &error);
  if (scene == nullptr) {                                    // 失敗は nullptr。戻り値の確認は省かない
    std::println("読み込みに失敗: {}", error.description.data);
    return 1;
  }
```

`ufbx_load_opts` は設定をまとめた構造体です。ufbx はこの構造体の「ゼロ以外の項目」だけを読みます。そのため、`= {}` でゼロにしておくのが必須の約束です。ゼロにしないままで渡すとごみの値が設定として解釈され `UFBX_ERROR_UNINITIALIZED_OPTIONS` で失敗します。構造体の先頭と末尾に `_begin_zero` と `_end_zero` という予約領域があり ufbx はそこがゼロかどうかで初期化漏れを検出しています。

`ufbx_error` は第 3 引数に渡す出力先です。`nullptr` を渡しても構いません。ただしその場合はなぜ失敗したのか分からなくなります。

```cpp
  std::println("ノード {} 個、メッシュ {} 個、マテリアル {} 個",
               scene->nodes.count, scene->meshes.count, scene->materials.count);

  for (ufbx_node* node : scene->nodes) {                     // C++ では範囲 for が使える
    std::println("  {}", node->name.data);                   // name は UTF-8 で NUL 終端の文字列
  }

  ufbx_free_scene(scene);                                    // 使い終わったら必ず解放する
}
```

`scene->nodes` は後で説明する「リスト型」です。`.count` が個数で `.data` が先頭のポインタです。C++ では `begin` と `end` があるので、範囲 for で回せます。名前などの文字列は `ufbx_string` で `.data` と `.length` を持ちます。`ufbx_free_scene` を呼ぶとシーンの中のメッシュ、ノード、文字列のすべてがまとめて解放されます。

## エラーと警告

### ufbx_error の中身

読み込みの失敗は `ufbx_error` に入ります。

`type` が `ufbx_error_type` の値で `UFBX_ERROR_NONE` なら成功です。`description` はその種類を説明する文字列です。`info` には足りなかったファイル名のような追加の情報が UTF-8 で入ります。`stack` には ufbx の内部のどの関数で失敗したかの記録（行番号・関数名・説明）が最大 `UFBX_ERROR_STACK_MAX_DEPTH` 個入りますが、これは `UFBX_ENABLE_ERROR_STACK` を定義してビルドしたときだけ有効です。

これらをまとめて 1 つの文字列にするのが `ufbx_format_error` です。

```cpp
char message[1024];                                          // 足りなければ切り詰められる
ufbx_format_error(message, sizeof(message), &error);         // 種類・情報・スタックをまとめた文字列にする
std::println("{}", message);
```

ログには `description` だけでなくこの整形した文字列を出すのがお勧めです。ファイル名やどの要素で失敗したかが一緒に出るので、原因を探しやすくなります。

### 主なエラーの種類

エラーの種類は多いのでよく出会うものだけを説明します。残りはヘッダー（`ufbx.h` の `ufbx_error_type`）にコメント付きで並んでいます。

`UFBX_ERROR_FILE_NOT_FOUND` はファイルが見つからないという意味です。パスの間違いか作業ディレクトリが想像と違うことがほとんどです。`UFBX_ERROR_EMPTY_FILE` はファイルが空です。書き出しに失敗した FBX によく起きます。`UFBX_ERROR_TRUNCATED_FILE` はファイルが途中で終わっています。ダウンロードの失敗や転送の途中のファイルで起きます。

`UFBX_ERROR_UNRECOGNIZED_FILE_FORMAT` は形式を判定できなかったことを示します。FBX ではない拡張子のファイルを読んだときなどです。`UFBX_ERROR_UNSUPPORTED_VERSION` は対応していない版の FBX で、読み込みは失敗します。警告の `UFBX_WARNING_UNSUPPORTED_VERSION` と区別します。警告のほうは読めてはいるが古い版かもしれない、という注意です。

`UFBX_ERROR_OUT_OF_MEMORY` はメモリの確保が `NULL` を返した場合で、`UFBX_ERROR_MEMORY_LIMIT` と `UFBX_ERROR_ALLOCATION_LIMIT` は自分で決めた上限（[メモリとスレッド](errors-memory.md)）を超えた場合です。`UFBX_ERROR_UNINITIALIZED_OPTIONS` は先に書いたゼロ初期化の漏れです。`UFBX_ERROR_FEATURE_DISABLED` は必要な機能をビルド時に外しているときに出ます（[ビルドの設定](build-options.md)）。

### 警告（ufbx_warning）

読み込みは成功してもファイルに少しおかしな所があったとき ufbx は警告を記録します。

```cpp
for (const ufbx_warning& warning : scene->metadata.warnings) {
  std::println("警告: {}（{} 回）", warning.description.data, warning.count);
}
```

`ufbx_warning` には種類 `type`、説明 `description`、関係する要素の ID `element_id`（なければ `UFBX_NO_INDEX`）、回数 `count` が入ります。種類の例は外部ファイルが見つからない、範囲外のインデックスを丸めた不正な Unicode を直した重複した接続があった、空の面を取り除いたなどです。

どの種類の警告があったかを一覧を回さずに調べたいときは `scene->metadata.has_warning[種類]` を使います。ゲームのアセットでは「警告が 1 つでもあったら、その FBX をビルドで弾く」という運用もできます。逆に、ユーザーが持ち込むファイルを読むなら警告は無視してよい場合が多いです。

## データ型の約束

ufbx の構造体を読むと `ufbx_string`、`ufbx_blob`、`ufbx_xxx_list` という型が頻繁に出てきます。これらは可変長のデータを「長さ付き」で表すための型です。

`ufbx_string` は UTF-8 で NUL 終端の文字列です。`.data` が先頭、`.length` が長さ（NUL を含まない）です。ufbx はファイルの中の文字が不正な UTF-8 だったとき既定では不正な部分を置き換えます。置き換え方は `unicode_error_handling` で選べます（[読み込みオプション](load-options.md)）。そのため、`.data` を `printf` に渡して大丈夫です。日本語のノード名もそのまま UTF-8 で入ります。

`ufbx_blob` はバイナリのデータです。`.data` と `.size` を持ちます。埋め込みのテクスチャの中身（PNG のバイト列そのもの）が、これで渡されます。

`ufbx_xxx_list` は `.data` と `.count` を持つ配列で、型ごとに `ufbx_node_list`、`ufbx_mesh_list` のように作られます。C++ と Rust では `[]` で添字を読むときに範囲が検査され範囲外なら `assert` で止まります。範囲外のアクセスをこっそり許さない、という設計です。

型に包まれていないポインタは「必ず 1 つの有効なオブジェクトを指す」という約束です。`nullptr` になり得るポインタはヘッダーで `nullable` と明記されています（たとえば `node->mesh`）。ただし、壊れたファイルを読む設定（`connect_broken_elements` や `allow_missing_vertex_position`）を使うとこの約束が緩むことがあります。`scene->metadata.may_contain_broken_elements` などのフラグでそうなり得るかどうかが分かります。

デバッガーで構造体の中身を見やすくするために `ufbx.natvis` というファイルが公式から出ています。Visual Studio の `Visualizers` フォルダーに置くかプロジェクトに追加すると、`ufbx_string` や list が読みやすく表示されます。

## ファイル以外から読む

`ufbx_load_file` はファイル名を受け取りますが、ほかの入口もあります。

```cpp
// メモリ上のデータから（アーカイブから展開した FBX など）
ufbx_scene* a = ufbx_load_memory(data, size, &opts, &error);

// 標準の FILE* から
ufbx_scene* b = ufbx_load_stdio(file, &opts, &error);

// 自分のストリーム（独自のパッケージファイル、ネットワークなど）から
ufbx_stream stream = {};                                     // read_fn、skip_fn などを自分で埋める
ufbx_scene* c = ufbx_load_stream(&stream, &opts, &error);
```

`ufbx_load_memory` はゲームのパッケージの中に FBX を入れていて、ファイルシステムに触れずに読みたいときに使います。ufbx はデータを読むだけで、`data` の所有権は持ちません。ただし、読み込みが終わるまでは有効でなければなりません。

`ufbx_load_stream` は `ufbx_stream` 構造体の `read_fn` などのコールバックでデータを渡します。`ufbx_stream` の細かい項目はこのページでは扱いません。ヘッダー（`ufbx_stream`）を見てください。末尾に `_prefix` が付いた版（`ufbx_load_stdio_prefix` など）は、先頭の数バイトを自分で先に読んで形式を調べたあとにその分を ufbx に渡して続きを読ませるための関数です。

`ufbx_load_file` のパスは UTF-8 の文字列として渡します。日本語のパスもそのまま渡せます（Windows での扱いは、公式の資料に詳しい記述がないので、実機で確かめてください）。パスの長さを明示する `ufbx_load_file_len` という版もあります。

## シーンの構造

`ufbx_scene` の中は種類ごとのリストです。FBX のあらゆる要素はいったん「エレメント」として一元管理されその上で種類ごとに配列へ振り分けられています。詳しい説明は[エレメントとプロパティ](elements.md)にあります。

<svg class="fig flow" viewBox="0 0 640 230" role="img" aria-label="ufbx_scene の構造"><defs><marker id="u1" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">ufbx_scene：種類ごとのリストが、ポインタでつながる</text><line x1="136" y1="105" x2="190" y2="50" stroke="currentColor" stroke-width="2" marker-end="url(#u1)"/><line x1="136" y1="112" x2="190" y2="110" stroke="currentColor" stroke-width="2" marker-end="url(#u1)"/><line x1="136" y1="125" x2="190" y2="176" stroke="currentColor" stroke-width="2" marker-end="url(#u1)"/><line x1="300" y1="44" x2="370" y2="44" stroke="currentColor" stroke-width="2" marker-end="url(#u1)"/><line x1="300" y1="110" x2="370" y2="110" stroke="currentColor" stroke-width="2" marker-end="url(#u1)"/><text x="335.0" y="104.0" text-anchor="middle" style="font-size:12px;font-weight:400">skin</text><line x1="300" y1="176" x2="370" y2="176" stroke="currentColor" stroke-width="2" marker-end="url(#u1)"/><text x="335.0" y="170.0" text-anchor="middle" style="font-size:12px;font-weight:400">texture</text><line x1="500" y1="110" x2="540" y2="110" stroke="currentColor" stroke-width="2" marker-end="url(#u1)"/><rect x="16" y="90" width="120" height="44" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="76.0" y="112.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">ufbx_scene</text><rect x="190" y="24" width="110" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="245.0" y="44.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">nodes</text><rect x="190" y="90" width="110" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="245.0" y="110.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">meshes</text><rect x="190" y="156" width="110" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="245.0" y="176.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">materials</text><rect x="370" y="24" width="130" height="40" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="435.0" y="44.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">root_node</text><rect x="370" y="90" width="130" height="40" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="435.0" y="110.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">skin_deformers</text><rect x="370" y="156" width="130" height="40" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="435.0" y="176.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">textures</text><rect x="540" y="90" width="90" height="40" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="585.0" y="110.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">anim_stacks</text><line x1="245" y1="64" x2="245" y2="90" stroke="currentColor" stroke-width="2" marker-end="url(#u1)"/><text x="268" y="80" style="font-size:12px">mesh</text><line x1="245" y1="130" x2="245" y2="156" stroke="currentColor" stroke-width="2" marker-end="url(#u1)"/><text x="268" y="146" style="font-size:12px">materials</text></svg>

主なリストは次のとおりです。`nodes` は階層と変換を持つノードです。`meshes` はメッシュで頂点と面を持ちます。`materials` と `textures` は見た目を決めるデータです。`skin_deformers` はボーンと重みを持つスキンです。`anim_stacks` はアニメーションの 1 クリップ（テイク）です。`cameras` と `lights` はそのままカメラとライトです。`root_node` は階層の根です。そのほかに `bones`、`blend_deformers`、`anim_layers`、`anim_curves`、`poses`、NURBS 関連、ほかにも何十種類のリストがあります。

### 参照はポインタ

glTF は配列の番号で別の要素を参照しますが、ufbx はポインタでつなぎます。

ノードからメッシュは `node->mesh`、親から子は `node->children`、メッシュからマテリアルは `mesh->materials` です。ポインタがシーンの中のデータを指しているので、`ufbx_free_scene` の後にはどれにも触れません。ゲーム用の構造体にコピーしてから、解放します。

### シーンの寿命

シーンは参照カウントで管理されています。`ufbx_retain_scene` で参照を増やし `ufbx_free_scene` で減らします。参照が 0 になったときにすべてが解放されます。読み込みのスレッドと使うスレッドが別のとき後者が `retain` しておくと解放のタイミングを気にせずに済みます。

どの時点でも `ufbx_free_scene` は 1 回の `ufbx_load_*` と 1 回の `ufbx_retain_scene` に対して 1 回ずつ呼びます。解放を自動にするなら `std::unique_ptr` に削除関数を付けると便利です。

```cpp
struct SceneDeleter {
  void operator()(ufbx_scene* scene) const { ufbx_free_scene(scene); }
};
using ScenePtr = std::unique_ptr<ufbx_scene, SceneDeleter>;  // 早期 return や例外でも解放される

ScenePtr scene(ufbx_load_file("model.fbx", &opts, &error));
```

## 座標系と単位

FBX は座標系も長さの単位もツールごとに違います。Maya は Y が上で右手系、3ds Max と Blender は Z が上です。長さもセンチメートルが多いもののメートルで書き出すツールもあります。読み込み時に ufbx に変換させるのが定石で、そのための設定が `target_axes` と `target_unit_meters` です。

```cpp
ufbx_load_opts opts = {};
opts.target_axes = ufbx_axes_right_handed_y_up;              // 右手系・Y 上にそろえる
opts.target_unit_meters = 1.0f;                              // 1 単位 = 1 メートル
opts.space_conversion = UFBX_SPACE_CONVERSION_MODIFY_GEOMETRY;
```

これを指定しないとモデルが横倒し巨大、小さすぎるといった症状になります。変換の 3 つの方式の違い左手系への変換、Blender や Maya のファイルで気をつけることは、[ノードと座標系](nodes.md)に詳しく書きました。

### 巻き順と UV

FBX は右手系なので反時計回りが表です。このサイトの DirectX の描画は、左手系で時計回りが表です。右手系から左手系に変換するときはルートに X を反転する行列を掛けるのではなく、ufbx の `handedness_conversion_axis` による鏡映を使い必要に応じて `reverse_winding` で面の向きを反転します（[ノードと座標系](nodes.md)）。UV は FBX が左下を原点にしていて、V が上に伸びます。DirectX のテクスチャは左上が原点なので、`v = 1 - v` と変換します（[メッシュとテクスチャ](../../3d/mesh-textures.md)）。

## よくあるミス

??? failure "`ufbx_load_file` が `nullptr` を返すのに、`error` を見ない"
    ゲームが黙って何も表示せず原因が分からなくなります。`ufbx_format_error` で整形してログに出します。ファイル名やパスが原因であれば、`info` に出ます。

??? failure "`ufbx_load_opts` をゼロで初期化せず `UFBX_ERROR_UNINITIALIZED_OPTIONS` になる"
    スタックに作った構造体にはごみの値が入っています。`ufbx_load_opts opts = {};` と必ず初期化します。

??? failure "`ufbx_free_scene` の後にメッシュやノードのポインタを使う"
    すべてのポインタが無効になるので、クラッシュするか不正な値を読みます。ゲーム用のデータにコピーしてから解放します。

??? failure "座標系・単位を指定せずモデルが横倒しになる巨大になる"
    `target_axes` と `target_unit_meters` を指定します。Blender 由来のファイルではあわせて `space_conversion` の選び方も効きます。

??? failure "UV が上下逆になる"
    FBX の UV は左下が原点です。DirectX では `v = 1 - v` にします。

??? failure "四角形の面をそのまま三角形として GPU に渡して形が崩れる"
    面は 3 角形、4 角形、それ以上の多角形があり得ます。`ufbx_triangulate_face` で三角形にします（[メッシュ](meshes.md)）。

## 関連ページ

- [ufbx（目次）](index.md)
- [エレメントとプロパティ](elements.md)
- [ノードと座標系](nodes.md)
- [読み込みオプション](load-options.md)
- [データの取り出し方](reading.md)
- [3D モデルの読み込みライブラリの選び方](../model-loading.md)
- [座標系](../../gamemath/coordinate-systems.md)
- [FBX SDK](../fbxsdk/index.md)

## 参考資料

- ufbx 公式ドキュメント（Getting started、Elements、Nodes、Meshes、Animation、Deformers、FBX、Build Options の各ページ）: <https://ufbx.github.io/>
- ufbx のヘッダー `ufbx.h`（エラー、警告、データ型のコメント）: <https://github.com/ufbx/ufbx>

公式ドキュメントの本文と `ufbx.h` の中の型・関数の説明を読んで書きました。`ufbx_stream` の項目、`ufbx_load_*_len` 系の細かい引数、`ufbx.natvis` の中身は読んでおらずここでは解説していません。このページのコードはコンパイルしていません。
