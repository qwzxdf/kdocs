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
    書き出し先のフォルダーを確認します。ファイルの置き場所は実装を確認していません。

??? failure "外部の `.bin` を持つ `.glb` を作りたい"
    tinygltf では書けません。`.glb` は `embedBuffers` を前提に埋め込みで書きます。

## 関連ページ

- [tinygltf（目次）](index.md)
- [glTF の構造](structure.md)
- [オプションとコールバック](options.md)
- [tinygltf の読み込み API](loading.md)

## 参考資料

- tinygltf の README（Saving API、Known Limitations、Examples）と `tiny_gltf.h`（v2.9.7、`WriteGltfSceneToFile` の宣言）: <https://github.com/syoyo/tinygltf>
- 読んでいない範囲: 書き出しの実装部（`embedImages` などの正確な挙動は、引数名と README からの推測を含む）
- コードはコンパイルしていない
