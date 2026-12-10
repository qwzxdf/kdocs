---
title: glTF の基本と規約
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# glTF の基本と規約

glTF とは何かファイルの形、**座標系・規約**、拡張、ほかのライブラリとの比較をまとめます。

## glTF とは

- **正式名称**: GL Transmission Format
- 作った所: Khronos Group（OpenGL / Vulkan の団体）。オープンな規格
- バージョン: 2.0 が、現在の標準
- 特徴: 軽量。PBR のマテリアル（金属度・粗さ）に対応。ボーン・アニメーションも持てる
- 向き: ゲーム・Web・アプリへの配布・受け渡し
- 拡張子: `.gltf`（JSON + 外部ファイル）、`.glb`（1 ファイルにまとめたバイナリ）

## ファイルの形

| 形式 | 構成 | 特徴 |
| --- | --- | --- |
| **`.gltf`** | JSON ＋ `.bin`（バイナリ）＋ 画像（`.png` など） | ファイルが分かれる。中身をテキストエディターで見られる |
| `.glb` | すべてを 1 つにまとめたバイナリ | 1 ファイルで、扱いやすい。配布向き |
| 埋め込み `.gltf` | JSON の中にデータを `base64` で入れたもの | 1 ファイルだが、サイズが大きくなる |

### 外部ファイルと埋め込み（URI）

`buffers[].uri` と `images[].uri` に書けるのは仕様の範囲では 2 種類だけです。1 つは `.gltf` ファイルから見た**相対パス**（`textures/skin.png` のようなもの）、もう 1 つは `data:` で始まるデータ URL です。`https://` や絶対パス、`?` で始まるクエリは実装が独自に対応してもよいものの仕様の外です。ファイル名は URI なので日本語やスペースは `%E3%81...` のようにパーセントエンコードされていることがあります。読み込み側はデコードしてからファイルを開きます（tinygltf は `URIDecode` を呼びます）。

データ URL の画像やバッファは `data:application/gltf-buffer;base64,...` のような形です。`mediatype` はデータの中身と一致していなければなりません。base64 は元のデータより約 33 % 大きくなる（3 バイトが 4 文字になる）ので、数 KB を超える頂点データを埋め込むのはおすすめしません。ファイルが大きくなるだけでなく読み込みでもデコードの時間がかかります。

### GLB のバイナリ構造 {#glb-layout}

`.glb` はリトルエンディアンの 12 バイトのヘッダーとチャンクの並びからできています。ヘッダーは 3 つの 32 ビット整数です。

1. `magic`: `0x46546C67`（ASCII で `glTF`）。ファイルの先頭 4 バイトがこれなら GLB です。
2. `version`: GLB の入れ物の版で 2 です。中の glTF の版（`asset.version`）とは別物です。
3. `length`: ヘッダーとすべてのチャンクを含むファイル全体のバイト数です。

そのあとにチャンクが続きます。1 つのチャンクは `chunkLength`（データ部の長さ）、`chunkType`、データの順です。`chunkLength` は 4 の倍数でなければならず JSON チャンクの末尾は空白文字（スペースなど）で、BIN チャンクの末尾は任意のバイトで埋めます。種類は 2 つで `0x4E4F534A`（ASCII で `JSON`）の JSON チャンクが**必ず最初に 1 つ**、`0x004E4942`（`BIN` と 0 バイト）の BIN チャンクが**あれば 2 番目に 1 つ**です。JSON の `buffers` の 0 番目に `uri` が無ければそれが BIN チャンクを指します。`uri` の無いバッファは 0 番目以外では意味が決まっていません。

```text
offset 0   : "glTF" (0x46546C67)   magic
offset 4   : 2                      version
offset 8   : 全体の長さ             length
offset 12  : JSON チャンクの長さ    chunkLength   ← 4 の倍数
offset 16  : 'JSON' (0x4E4F534A)    chunkType
offset 20  : { ... } 空白で 4 の倍数に埋める
...        : BIN チャンクの長さ     chunkLength
           : 'BIN\0' (0x004E4942)   chunkType
           : バイナリ（accessor が参照する頂点・インデックス・画像など）
```

BIN チャンクの長さは `buffers[0].byteLength` と等しいとは限りません。パディングで少し長くなるので仕様は「チャンクの長さが `byteLength` 以上」であることだけを求めています。読み込み側は `byteLength` ではなくチャンクの実際の長さで範囲を確かめると、パディング付きのファイルで誤って失敗することを避けられます。

画像を GLB の中に入れるときは `images[].bufferView` を使い `mimeType`（`image/png` か `image/jpeg`）を必ず書きます。この bufferView には `byteStride` と `target` を付けられません。仕様が認めている画像の形式は PNG と JPEG だけで、画像に埋め込まれた ICC プロファイルやガンマの情報は**無視する**決まりです。色の扱いは画像を参照するオブジェクト（ベースカラーなら sRGB、法線ならリニア）が決めます。

### asset と版 {#asset}

JSON の最上位には `asset` が必須でその中の `version`（`"2.0"` のような文字列）も必須です。`minVersion` は「この版以上に対応していないと読めない」という指定です。読み込み側は `minVersion` があればそれをなければ `version` の主版（2）を確かめます。`generator`（書き出したツールの名前）と `copyright` は省略できる情報です。


## glTF の座標系・規約

3D モデルの取り込みで一番つまずくのは、**座標系の違い**です。glTF は右手系でこのサイトのゲームは左手系なので、何も考えずに読み込むとモデルが左右反転したり裏返ったりします。下の表で項目ごとの違いを確認し、そのあとに具体的な変換の方法を説明します。

| 項目 | glTF | このサイトの規約（左手系・DX11） |
| --- | --- | --- |
| 座標系 | 右手系 | 左手系（ルートに X 反転の行列を掛けて取り込む） |
| 上方向 | +Y | +Y（同じ） |
| 前方向 | +Z が「正面向き」（モデルが+Z を向いて作られる） | カメラの前は +Z。X を反転するので正面は +Z のまま（[座標系](../../gamemath/coordinate-systems.md)） |
| 単位 | メートル | メートル（同じ） |
| UV の原点 | 左上（V は下向き） | 左上（DirectX と同じ。反転は不要） |
| 三角形の表 | 反時計回り（CCW） | 時計回り（CW）（`FrontCounterClockwise = FALSE`）。インデックスの 2 番目と 3 番目を入れ替える |
| 回転（クォータニオン） | `(x, y, z, w)` の順 | 同じ並び。ノードの値は変換せずルートの行列でまとめて反転 |
| 行列 | 列優先（column-major）の 16 個 | 行ベクトル規約（行優先）。転置と同じ並びなのでそのまま `memcpy` できる（[データの取り出し方](reading.md)） |

## 左手系へ変換する {#to-left-handed}

glTF は右手系、このサイトは左手系なので**取り込むときに座標系をそろえます**。標準の方法は X 軸を反転する行列をモデルのルートに 1 回だけ掛けることです（[座標系](../../gamemath/coordinate-systems.md#right-to-left)）。

```cpp
inline const Matrix kRightToLeft = Matrix::CreateScale(-1.0f, 1.0f, 1.0f);

Matrix draw_world = node_world * kRightToLeft * entity_world;
```

- 頂点の位置: そのまま（ルートの行列で反転される）
- 法線: 位置と同じワールド行列で変換する（`mul(float4(normal, 0), world)`）。ルートの `kRightToLeft` が一緒に反転するので、ライティングは逆にならない
- ノードの移動・回転・拡大、`matrix`: そのまま（`node_world` は glTF の値だけで求める）
- スキンの逆バインド行列・アニメーション: そのまま
- 三角形のインデックス: 読み込み時に 1 回、三角形ごとに 2 番目と 3 番目を入れ替える（CCW → CW）
- 接線の `w`: 反転する（`kRightToLeft` は鏡像なので）

```cpp
void FlipWinding(std::vector<uint32_t>& indices) {
  for (size_t i = 0; i + 2 < indices.size(); i += 3) {
    std::swap(indices[i + 1], indices[i + 2]);
  }
}
```

!!! tip "X を反転する理由"
    glTF はモデルの正面が **+Z** です。**X だけを反転**すれば、上（+Y）も前（+Z）も変わらないので、キャラクターが `kForward` の向きを向いたままになります。Z を反転すると正面が −Z になり 180 度回す必要が出ます。

!!! info "このページを読む前に"
    - [tinygltf（glTF の読み込み）](index.md)（このセクション全体の地図と、読む順番）
    - [3D モデルの読み込みライブラリの選び方](../model-loading.md)（3D モデルの読み込みの選び方）

!!! note "変換しない読み方との違い"
    何もせずに左手系として読む（右手系のデータをそのまま使う）とモデルは左右が反転した鏡像になります。巻き方向は偶然合いますが文字・左利きの物・非対称な傷などが、逆になります。このサイトではルートに `kRightToLeft` を掛けて、鏡像にならないようにします。

手書きの変換コードを頂点・ノードごとに書かないのが利点です。変換は行列 1 つとインデックスの入れ替えで終わります（[ベイク](../../optimize/baking.md)で、ビルド時に済ませてもよい）。

## 拡張（extensions） {#extensions}

glTF は**拡張**で機能を足せます。どのオブジェクトにも `extensions` を付けられます。使った拡張は最上位の `extensionsUsed` に全部書かなければなりません。そのうち「読めないと正しく表示できない」ものは `extensionsRequired` にも書きこちらは `extensionsUsed` の部分集合です。たとえば `KHR_texture_transform` を使わないと UV がずれるアセットは `extensionsRequired` に入れます。読み込み側は自分が対応していない拡張が `extensionsRequired` にあれば読み込みを止めるのが安全です。tinygltf（v2.9 系）はこの 2 つの配列を `model.extensionsUsed` と `model.extensionsRequired` に文字列として入れるだけで、対応しているかどうかの判定はしません（ヘッダーのパース処理を読んで確かめました）。止めるかどうかは自分のコードで決めます。

| 拡張 | 内容 | tinygltf の対応 |
| --- | --- | --- |
| `KHR_materials_*` | クリアコート・透過・光沢などのマテリアルの追加機能 | 値は読める（`extensions` に入る。解釈は自分で） |
| `KHR_texture_transform` | UV の移動・回転・拡大 | 値は読める。自分で適用 |
| `KHR_lights_punctual` | ライト | 読める |
| `KHR_draco_mesh_compression` | Draco によるメッシュ圧縮 | `TINYGLTF_ENABLE_DRACO` を定義して Draco をリンクしたときだけ展開する（[拡張と extras](extensions.md#draco)） |
| `EXT_meshopt_compression` | meshopt による圧縮 | デコードしない |
| `KHR_texture_basisu` | KTX2（Basis）のテクスチャ圧縮 | 画像として読めない（別のライブラリが必要） |
| `KHR_mesh_quantization` | 頂点属性を整数（byte / short）で持つ | 値は読める。自分で float に直す（`normalized` の変換が要る） |
| `KHR_materials_emissive_strength` | 発光の強さを 1 より大きくする | 値は読める（`extensions` に入る） |
| `KHR_materials_unlit` | ライティングをしない（影を付けない）マテリアル | 値は読める。シェーダーで切り替える |

Draco 以外の圧縮（meshopt・KTX2）は tinygltf だけでは頂点や画像を取り出せません。Draco もマクロを有効にしたビルドでないと展開されません。書き出しのときに圧縮を使わない設定にするのがいちばん簡単です。


## ほかの選択肢

- **tinygltf**: ヘッダのみ・使いやすい。構造がそのまま見える。学習・小規模向き
- fastgltf: 速い（simdjson 使用）。C++20 以降（1.0 の要件）。大きなデータ向き
- cgltf: C 言語の単一ヘッダ。軽い。構造がポインタで辿れる
- Assimp: 多くの形式に対応（glTF・FBX・OBJ…）。重い

学習・普通のゲームなら tinygltfが理解しやすいです。

## 関連ページ

- [tinygltf（目次）](index.md)
- [glTF の構造](structure.md)
- [データの取り出し方](reading.md)

## 参考資料

- glTF 2.0 Specification（Khronos Group。<https://github.com/KhronosGroup/glTF/tree/main/specification/2.0>）の Concepts（Asset・Coordinate System and Units・URIs・Buffers・Textures・Images）、GLB File Format Specification、Specifying Extensions を読み、この章の内容を突き合わせました。
- tinygltf の拡張の扱いは `attic/tiny_gltf.h`（v2.9 系）のパース処理で確かめました。
