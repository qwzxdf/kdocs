---
title: tinygltf の書き出し
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# tinygltf の書き出し

tinygltf は読むだけでなく、`Model` から glTF のファイルを書くこともできます。ゲームの実行時には使いませんが、ツールで役に立ちます。アセットの変換ツールが加工した結果を glTF に戻す。自作のエクスポーターがモデルを出力する。テストのために小さな glTF をコードで作る。この用途のために書き出しの関数、`Model` を最初から組み立てる方法、できないことを説明します。

!!! tip "ポイント"
    - 書き出しは `WriteGltfSceneToFile`（ファイルへ）と `WriteGltfSceneToStream`（ストリームへ）。
    - `embedImages`・`embedBuffers`・`prettyPrint`・`writeBinary` の 4 つの bool で、出力の形が決まる。
    - GLB は 1 つのファイルに埋め込む形だけが書ける。外部の `.bin` を持つ GLB は書けない。
    - スパース アクセサーの書き出しは v2.6.0 から。Draco 圧縮の書き出しと 16 ビット PNG の書き出しは未対応。

!!! info "このページを読む前に"
    - [tinygltf（glTF の読み込み）](index.md)（このセクション全体の地図）
    - [glTF の構造](structure.md)（組み立てる `Model` の構造）

## 書き出しの関数 {#functions}

```cpp
// ファイルへ。
bool WriteGltfSceneToFile(const Model* model, const std::string& filename,
                          bool embedImages, bool embedBuffers,
                          bool prettyPrint, bool writeBinary);

// ストリームへ。バッファと画像は、埋め込まれる。
bool WriteGltfSceneToStream(const Model* model, std::ostream& stream,
                            bool prettyPrint, bool writeBinary);
```

4 つの bool は出力の形を決めます。ヘッダーの宣言には引数の説明がないので、名前と README から読み取れることを書きます。

`embedImages` は画像を `.gltf` の中にデータ URI（base64）で埋め込むかどうかです。`false` なら画像を別のファイルとして書き出し、`uri` でそのファイルを指します。`embedBuffers` はバッファを同様に base64 で埋め込むかです。`false` なら `.bin` を別に書きます。埋め込みはファイルが 1 つで済む代わりに base64 のため、サイズが約 3 分の 1 増えます。

`prettyPrint` は JSON をインデントして読みやすくします。デバッグ中にテキスト エディターで見るなら `true`、配布するなら `false` でサイズを減らします。

`writeBinary` は `.glb`（バイナリ）で書きます。このときは、バッファが GLB の中に埋め込まれます。

ここまでの説明は引数名からの推測ではなく、`WriteGltfSceneToFile` の実装を読んで確かめたものです。細部を足します。

**GLB のとき、埋め込まれるバッファは最初の 1 つだけです。** `writeBinary` が `true` で、`buffers[0].uri` が空のときだけ、そのバッファの中身を GLB の BIN チャンクに入れます。2 つ目以降のバッファ、または 1 つ目でも `uri` が入っているものは、`embedBuffers` の指定に従って、データ URI か外部の `.bin` として書かれます。GLB を 1 ファイルにまとめたいなら、バッファは 1 つにして `uri` を空にしておきます。

**GLB のとき、`prettyPrint` は効きません。** `writeBinary` の分岐は、JSON を整形せずに書きます。整形が使われるのは `.gltf` を書くときだけです。

**外部の `.bin` の名前は自動で決まります。** `embedBuffers` が `false` で `uri` が空のバッファは、書き出す `.gltf` のファイル名から拡張子を除いたもの + `.bin`（たとえば `model.gltf` なら `model.bin`）で保存されます。同じ名前が既に使われていたら、`model0.bin`、`model1.bin` と番号が付きます。`uri` が入っているバッファは、その名前のままで、`.gltf` と同じフォルダーに置かれます。

**`embedImages` が `false` のとき、画像は `png`・`jpg`・`bmp` の 3 つだけ書けます。** 既定の `WriteImageData` は、ファイルの拡張子を見て、`stb_image_write` で符号化して、`.gltf` と同じフォルダーにファイルを書きます。ピクセルを持っている画像（`Image::image` が空でない）が対象です。`image` が空の画像（読み込み時に `uri` だけを持つもの）は、ファイルを書かず、`uri` をファイル名（フォルダーを除いた部分）にして出力します。拡張子がこの 3 つ以外（`webp` や `ktx2` など）で、`embedImages` が `false` だと、`WriteGltfSceneToFile` は `false` を返して失敗します。`Image::as_is` が `true`（`ImageLoader` が復号せず、元のバイト列をそのまま持っているとき）は、再符号化せず、バイト列をそのまま書くか埋め込みます。PNG で書けるのは、8 ビット（`bits == 8`、`pixel_type` が `UNSIGNED_BYTE`）のときだけです。`as_is` でない 16 ビットの PNG は書けず、失敗します。拡張子は `jpg` だけが JPEG として扱われ、`jpeg` は 3 つのどれにも当たりません。

**失敗の理由は、返ってきません。** 書き出しの関数には `err` の引数がなく、戻り値の `bool` だけです。`false` のときは、書き出し先に書き込めたか、画像が上の 3 形式か、`uri` が復号できたか、を順に疑います。

`WriteGltfSceneToStream` は、ストリームに書くだけの版で、バッファと画像を常に埋め込みます（`embedImages`・`embedBuffers` を指定する引数がありません）。外部ファイルを作らないぶん、手軽ですが、ファイルのサイズは大きくなります。

README の「Saving API」には、次の対応が書かれています。バッファはファイルとして書く形と埋め込む形の両方に対応しますが、Draco 圧縮の形は未対応です。画像はファイルと埋め込みの両方に対応します。バイナリは 1 つの GLB に埋め込む形だけで、外部の `.bin` を持つ GLB はサポート外です。

```cpp
#include <print>
#include <string>

#include "tiny_gltf.h"

// Model を .glb として書き出す。
bool SaveGlb(const tinygltf::Model& model, const std::string& path) {
  tinygltf::TinyGLTF writer;
  // embedImages = true, embedBuffers = true: 1 ファイルにまとめる。
  // prettyPrint = false: JSON のサイズを小さくする。
  // writeBinary = true: .glb 形式で書く。
  const bool ok = writer.WriteGltfSceneToFile(&model, path, true, true, false, true);
  if (!ok) std::println("書き出しに失敗: {}", path);
  return ok;
}

// Model を、読みやすい .gltf（JSON）と外部ファイルで書き出す。確認用。
bool SaveGltfForDebug(const tinygltf::Model& model, const std::string& path) {
  tinygltf::TinyGLTF writer;
  return writer.WriteGltfSceneToFile(&model, path, false, false, true, false);
}
```

書き出した `.gltf` の外部ファイルは `filename` と同じフォルダーに置かれると考えられますが、実装は読んでいません。書き出したあとで実際のファイルを確かめてください。

## Model を一から作る {#build}

書き出しの用途の 1 つがコードで作ったモデルを glTF にすることです。三角形 1 枚の最小のモデルで、構造を示します。参照はすべて配列の番号なので、「バッファ、バッファ ビュー、アクセサー、メッシュ、ノード、シーン」の順に作り後から作るものが、先に作ったものの番号を指します。

```cpp
tinygltf::Model BuildTriangle() {
  tinygltf::Model model;
  model.asset.version = "2.0";               // 必須。ないと読み込み側が失敗する
  model.asset.generator = "my-exporter";

  // 1. バッファ: 頂点 3 つ分の位置（float × 3 × 3 = 36 バイト）。
  const float positions[9] = {0.0f, 0.0f, 0.0f,  1.0f, 0.0f, 0.0f,  0.0f, 1.0f, 0.0f};
  tinygltf::Buffer buffer;
  buffer.data.resize(sizeof(positions));
  std::memcpy(buffer.data.data(), positions, sizeof(positions));
  model.buffers.push_back(buffer);                       // buffers[0]

  // 2. バッファ ビュー: バッファ 0 の全体。頂点の配列なので target は ARRAY_BUFFER。
  tinygltf::BufferView view;
  view.buffer = 0;                                       // buffers[0] を指す
  view.byteOffset = 0;
  view.byteLength = sizeof(positions);
  view.target = TINYGLTF_TARGET_ARRAY_BUFFER;
  model.bufferViews.push_back(view);                     // bufferViews[0]

  // 3. アクセサー: 「float の VEC3 が 3 個」。POSITION は min / max が必須。
  tinygltf::Accessor accessor;
  accessor.bufferView = 0;
  accessor.byteOffset = 0;
  accessor.componentType = TINYGLTF_COMPONENT_TYPE_FLOAT;
  accessor.count = 3;
  accessor.type = TINYGLTF_TYPE_VEC3;
  accessor.minValues = {0.0, 0.0, 0.0};                  // 各成分の最小値（POSITION の仕様）
  accessor.maxValues = {1.0, 1.0, 0.0};                  // 各成分の最大値
  model.accessors.push_back(accessor);                   // accessors[0]

  // 4. メッシュ: プリミティブ 1 つ。POSITION は accessors[0]。
  tinygltf::Primitive primitive;
  primitive.attributes["POSITION"] = 0;
  primitive.mode = TINYGLTF_MODE_TRIANGLES;
  tinygltf::Mesh mesh;
  mesh.primitives.push_back(primitive);
  model.meshes.push_back(mesh);                          // meshes[0]

  // 5. ノードとシーン。ノードがメッシュを指し、シーンがノードを指す。
  tinygltf::Node node;
  node.mesh = 0;
  model.nodes.push_back(node);                           // nodes[0]
  tinygltf::Scene scene;
  scene.nodes.push_back(0);
  model.scenes.push_back(scene);                         // scenes[0]
  model.defaultScene = 0;
  return model;
}
```

作るときに踏みやすい点が 3 つあります。1 つ目は `asset.version` です。これが空のままだとこの glTF を読む側の既定の `check_sections`（`REQUIRE_VERSION`）で、読み込みに失敗します。2 つ目は `POSITION` のアクセサーの `minValues` と `maxValues` です。glTF の仕様では `POSITION` のアクセサーにこの 2 つが必須です。バウンディング ボックスを求める材料にもなります。3 つ目は `bufferView.target` です。頂点の配列は `TINYGLTF_TARGET_ARRAY_BUFFER`、インデックスは `TINYGLTF_TARGET_ELEMENT_ARRAY_BUFFER` を指定します。

README の「Examples」にある `build-gltf` は、簡単な glTF のシーンをゼロから作るサンプルです。このコードはそれと同じ目的で、書いた例でコンパイルしていません。

## 書き出しの制限 {#limits}

README の「Known Limitations」には、書き出しに関わる次の項目があります。

- Draco 圧縮のメッシュを保存する機能はありません
- 外部の `.bin` を持つ GLB は保存できません
- 16 ビットの PNG は書き出しに対応していません
- HDR 画像（OpenEXR など）に対応していません

画像の書き出しは内蔵の stb_image_write を使います。`TINYGLTF_NO_STB_IMAGE_WRITE` を定義して `SetImageWriter` に差し替えることもできます（[オプションとコールバック](options.md#image-loader)）。`WriteImageDataFunction()` は v2.9.3 から空の画像でも呼べるようになりました。

書き出し時に既定値の項目も省略せず出したいときは、`SetSerializeDefaultValues(true)` を使います。

## よくあるミス {#mistakes}

??? failure "書き出した glTF が、読み込めない（version がない）"
    `model.asset.version` を `"2.0"` にします。tinygltf の既定の `check_sections` が、これを必須にします。

??? failure "`POSITION` の `minValues` と `maxValues` を入れず検証ツールで警告が出る"
    glTF の仕様で必須です。頂点の位置から自分で求めて入れます。

??? failure "`embedBuffers = false` で書いたのに、`.bin` が見つからない"
    `.bin` は、書き出した `.gltf` と同じフォルダーに、`.gltf` のファイル名から拡張子を除いた名前で置かれます（`uri` が入っているバッファは、その名前で）。`.gltf` だけをコピーして `.bin` を持ち出し忘れていないかを確かめます。

??? failure "外部の `.bin` を持つ `.glb` を作りたい"
    tinygltf では書けません。`.glb` は `embedBuffers` を前提に埋め込みで書きます。

## 関連ページ

- [tinygltf（目次）](index.md)
- [glTF の構造](structure.md)
- [オプションとコールバック](options.md)
- [tinygltf の読み込み API](loading.md)

## 参考資料

- tinygltf の README（Saving API、Known Limitations、Examples）と `tiny_gltf.h`（v2.9.7、`WriteGltfSceneToFile` の宣言）: <https://github.com/syoyo/tinygltf>
- `tiny_gltf.h`（v2 系。`attic/tiny_gltf.h`）の `WriteGltfSceneToFile`・`WriteGltfSceneToStream`・`WriteImageData`・`UpdateImageObject` を読んだ
- 読んでいない範囲: `SerializeGltfModel` の各プロパティの書き出しの細部
- コードはコンパイルしていない
