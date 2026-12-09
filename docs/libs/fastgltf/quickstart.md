---
title: fastgltf の特徴と最小の読み込み
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# fastgltf の特徴と最小の読み込み

大きなシーンを何十個も読み込むゲームでは、glTF の JSON を解析する時間が無視できなくなります。fastgltf はその解析を SIMD で速くしつつ「ない可能性がある値」を `std::optional` で、「いくつかの形のどれか」を `std::variant` で表すことで、`-1` との比較や `nullptr` の確認を書き忘れる事故を減らしたライブラリです。このページでは最小の読み込みコードを 1 行ずつ追い `Asset` の中身と `tinygltf` との違いを整理します。構造（参照は配列の番号）は tinygltf と同じなので、[glTF の構造](../tinygltf/structure.md)を先に読むと理解しやすくなります。

!!! tip "ポイント"
    - 流れは `Parser` を作る `GltfDataBuffer` にファイルを読む `loadGltf` で `Asset` を得るの 3 段階。
    - 戻り値は `Expected<T>`。`has_error()` を確かめてから `get()` か `->` で値に触る。
    - 1.0 から C++20 が必須。C++17 の環境では v0.9.x を使う。
    - 省略できる参照は `std::optional<std::size_t>`。`-1` ではない。
    - 外部の `.bin` や画像を読むかどうかは `Options` で決める。画像のデコードはしない。
    - 使う拡張は `Parser` の作成時に `Extensions` で教える。

!!! info "このページを読む前に"
    - [fastgltf（高速な glTF 読み込み）](index.md)（このセクション全体の地図と、読む順番）
    - [3D モデルの読み込みライブラリの選び方](../model-loading.md)（なぜ fastgltf を選ぶのか）

## 公式ドキュメントが言っていること {#overview}

公式の概要ページは fastgltf を「速さと使いやすさに重点を置いた C++20 の glTF 2.0 ライブラリ」と説明しています。速さのために解析や読み込みの複数の箇所で SIMD を使います。使いやすさのために C++20 の機能でデータへ安全にアクセスできるようにし、C++20 の名前付きモジュールとしても提供しています。glTF 2.0 の仕様全体と多くの拡張に対応します。

設計の方針は「使わない機能にはコストを払わない」です。既定では JSON の解析だけを行いバッファと画像は、埋め込みなら `std::vector` として外部ファイルなら URI のまま返します。アクセサーの読み取り GPU のマップしたバッファへの直接の書き込み変換行列の分解は、必要なときに自分で呼びます。

比較の観点では公式は cgltf・tinygltf と比べています。fastgltf にあって他にないか部分的なものとして、アクセサー、スパース アクセサー、行列アクセサー、ノード変換のツールを挙げています。逆に、画像のデコードと Draco の展開はしません。メモリ関連ではバッファと画像のメモリは差し替えられますが、すべてのヒープ確保を制御できるわけではありません。公式は逆シリアライズが多くの場合で 2 倍以上速く、場合によっては 20 倍近いと書いています。

速さの数字も載っています。測定は JSON の解析と逆シリアライズだけで、画像とバッファの読み込みは切ってあります。Apple M3 Pro と Ryzen 5800X で、Catch2 を使い Clang でビルドした結果です。

- 2CylinderEngine（base64 埋め込みのバッファが 1.7 MB）では、fastgltf は tinygltf（RapidJSON 版）の 24.56 倍、cgltf の 7.4 倍の速さです。base64 のデコーダーが AVX2、SSE4、ARM Neon を使うことが効いています。
- Amazon の Bistro（JSON が約 14.8 万行）では、tinygltf の 1.4 倍、cgltf の 5 倍です。

JSON が大きいほど差が出る一方で、バッファの大半が `.bin` に分かれた普通のモデルでは、解析時間そのものが短いので体感できる差は小さくなります。この数字はあくまで公式が測った環境のものです。自分のアセットで測るのが確実です。

## 最小の読み込み {#minimal}

```cpp
#include <filesystem>
#include <print>

#include <fastgltf/core.hpp>
#include <fastgltf/types.hpp>

// glTF / GLB を 1 つ読み込んで Asset を返す。失敗したら false。
bool LoadModel(const std::filesystem::path& path, fastgltf::Asset& out) {
  // 使う拡張をここで宣言する。宣言のない必須拡張を含むファイルは
  // Error::MissingExtensions で読み込みに失敗する。
  fastgltf::Parser parser(fastgltf::Extensions::KHR_mesh_quantization |
                          fastgltf::Extensions::KHR_texture_transform);

  // ファイルの中身をメモリに読む。ここで失敗するのは「開けない」などの I/O の問題。
  auto data = fastgltf::GltfDataBuffer::FromPath(path);
  if (data.has_error()) {
    std::println("ファイルを読めません（Error = {}）", static_cast<std::uint64_t>(data.error()));
    return false;
  }

  // 外部の .bin と画像も、解析の中で読み込む。両方は独立したオプション。
  constexpr auto kOptions = fastgltf::Options::LoadExternalBuffers |
                            fastgltf::Options::LoadExternalImages;

  // 第 2 引数は、外部ファイルの相対パスを解決する基準のフォルダー。
  auto asset = parser.loadGltf(data.get(), path.parent_path(), kOptions);
  if (asset.has_error()) {
    std::println("glTF の解析に失敗（Error = {}）", static_cast<std::uint64_t>(asset.error()));
    return false;
  }

  out = std::move(asset.get());  // Asset はムーブのみ。コピーはできない。
  return true;
}
```

最初に `Parser` を作ります。引数の `Extensions` は使ってよい拡張のビットフラグです。fastgltf はファイルが `extensionsRequired` に書いた拡張のうちここで有効にしていないものがあると、解析を止めます。症状は `Error::MissingExtensions` です。逆に、必須ではなく `extensionsUsed` にだけ書いてある拡張は、有効にしないと単に無視されます（マテリアルの拡張が黙って落ちて、見た目が変わる原因になります）。`Parser` はスレッドセーフではなく、コピーもできません（ムーブはできます）。スレッドごとに 1 つ持ちます。

次の `GltfDataBuffer::FromPath` はファイル全体をメモリに読みます。戻り値は `Expected<GltfDataBuffer>` で `has_error()` が `true` なら `error()` に原因が入ります。ここで失敗するのはファイルがない、権限がないといった入出力の問題です。JSON の中身が壊れているかどうかは、まだ分かりません。

`loadGltf` が本体です。バッファの内容から JSON の glTF か GLB かを自動で見分けるので、tinygltf のように読み込み関数を拡張子で分ける必要はありません。第 2 引数の `directory` は `buffers` や `images` の相対パスを解決する基準のフォルダーで、通常は `.gltf` のあるフォルダーです。このフォルダーが無効だと `Error::InvalidPath` になります（公式の説明は「読み込み関数に渡したディレクトリが無効」です）。第 3 引数が `Options` で詳しくは[オプションと拡張](options.md)にまとめました。

戻り値の `Expected<Asset>` の中身は成功なら `Asset`、失敗なら `Error` です。1.0 でタグ付きの union に作り直されたため、構造化束縛は使えなくなりました。`has_value()`・`has_error()`・`operator bool` で状態を調べ `get()`（失敗時は未定義動作）、`get_if()`（失敗時は `nullptr`）、`->`、`*` で値を取ります。値の確認を飛ばして `get()` を呼ぶのが、一番多い事故です。

最後の `std::move` は `Asset` がムーブ専用だからです。中には巨大な `std::vector` が並んでいるので、うっかりコピーされない作りになっています。

## ファイルの渡し方いろいろ {#data-getter}

`loadGltf` は `GltfDataBuffer` そのものではなく `GltfDataGetter` という抽象クラスの参照を受け取ります。バイト列を先頭から順に読む窓口で、解析の最初に `reset()` が呼ばれます。標準で 3 つの実装があります。

`GltfDataBuffer` はメモリにある内容を持つ実装です。ファクトリ関数は 3 つあります。`FromPath` はファイルから `FromBytes(const std::byte*, std::size_t)` は自分のメモリのポインターと長さから、`FromSpan` は `std::span<std::byte>` から作ります。アーカイブから展開したバイト列やネットワークで受け取ったデータを読むときは、`FromBytes` や `FromSpan` を使います。いずれも `Expected` を返しメモリが確保できなかった場合は `Error::FileBufferAllocationFailed` になります。

`GltfFileStream` は `std::ifstream` を薄く包んだ実装です。ファイル全体をメモリに載せず必要な分を順に読みます。作った後に `isOpen()` で開けたかを確かめてから渡します。

```cpp
fastgltf::GltfFileStream stream(path);
if (!stream.isOpen()) {
  return false;  // ファイルを開けなかった
}
auto asset = parser.loadGltf(stream, path.parent_path(), kOptions);
```

3 つ目の `AndroidGltfDataBuffer` は APK 内のアセットも読める版で、[ガイド](guides.md#android)で扱います。

どのデータの形か分からないときは `Parser::determineGltfFileType` が `GltfDataGetter` の先頭を見て、`glTF`・`GLB`・`Invalid` のどれかを返します。`loadGltf` はこれを内部で呼んでいます。JSON だと分かっているなら `loadGltfJson`、GLB だと分かっているなら `loadGltfBinary` を直接呼んでもかまいません。取り違えたときのエラーはおそらく `Error::InvalidJson` か `Error::InvalidGLB` ですが、確かめていません。

## Asset の中身 {#asset}

`fastgltf::Asset` は glTF の内容をそのまま構造体にしたものです。配列の名前は glTF の JSON と同じで、要素の参照は `std::size_t` の番号で表します。

`scenes`・`nodes`・`meshes` が構造の骨格で `accessors`・`bufferViews`・`buffers` が数値データの読み方・範囲・実体です。見た目は `materials`・`textures`・`images`・`samplers` が担当し、ボーンとアニメーションは `skins`・`animations` です。`cameras` と `lights`（`KHR_lights_punctual`）もあります。`defaultScene` は `std::optional<std::size_t>` で指定のない glTF では空です。

`Asset` にはほかにファイルの出所を示す `assetInfo`（`copyright`・`generator`・`version`・`minVersion`）、`extensionsUsed`、`extensionsRequired`、`materialVariants`（`KHR_materials_variants`）、物理関連の `physicsMaterials`・`physicsJoints`・`collisionFilters`・`shapes` があります。1.0 では `assetInfo` が `optional` ではなくなりました。読み込めた範囲を表す `availableCategories` も持っています。

```cpp
// 省略できる参照は optional。値があるかを確かめてから引く。
if (node.meshIndex.has_value()) {
  const fastgltf::Mesh& mesh = asset.meshes[node.meshIndex.value()];
  for (const fastgltf::Primitive& primitive : mesh.primitives) {
    if (primitive.indicesAccessor.has_value()) {
      const fastgltf::Accessor& accessor = asset.accessors[*primitive.indicesAccessor];
    }
  }
}
```

`optional` の参照は `.has_value()` で確かめてから `.value()` か `*` で取ります。空のまま `.value()` を呼ぶと `std::bad_optional_access` が投げられ `*` を使うと未定義動作になります。tinygltf の `-1` とは違い型が「ない可能性」を教えてくれるので、確認の書き忘れはコンパイル時の警告やコードレビューで気づきやすくなります。

## tinygltf との違い {#difference}

違いはまず使い方の面に出ます。tinygltf は JSON ライブラリ（nlohmann/json）が同梱で、参照を `int` で持ち `-1` が「なし」を表します。画像は stb_image でデコードまでしてくれます。一方 fastgltf は JSON の解析に simdjson を使い参照は `std::size_t` で、なしは `std::optional` です。画像はデコードしません。

バッファの持ち方も異なります。tinygltf は `std::vector<unsigned char>` 1 種類で、読み込み先を選べません。fastgltf は `DataSource` という `std::variant` に配列・URI・バッファ ビュー・外部メモリへの参照など、持ち方を選べる形を持たせています（[オプションと拡張](options.md#data-source)）。

データの取り出しは tinygltf では自分で `byteStride` や型の変換を書きます。fastgltf は `iterateAccessor` などのヘルパーがそれを引き受けます（[アクセサー ツール](tools.md)）。書き出しは tinygltf が JSON から GLB まで一通り書けるのに対し、fastgltf は `Exporter` で書けるようになっています（[ガイド](guides.md#export)）。

API の安定性は fastgltf の弱点です。0.x から 1.0 への移行で、`Expected` の作り直し `Optional` から `optional` への改名、ヘッダーの分割、C++20 化と大きな変更がありました（[変更履歴](options.md#changelog)）。tinygltf は 2.9 系が長く安定しています。

選ぶ目安は学習や手軽さなら tinygltf、ロード時間が問題になる規模なら fastgltf です（[3D モデルの読み込みライブラリの選び方](../model-loading.md)）。

## ソースの構成 {#headers}

公式ガイドによるとヘッダーの役割は次のとおりです。普段は `core.hpp` を読み込み必要なら `tools.hpp` を足します。

`fastgltf/core.hpp` が基本のヘッダーでパーサーとエクスポーター、検証関数をまとめて使えます（1.0 から実装は `parser.hpp` と `exporter.hpp` に分かれ `core.hpp` は検証を持ちます）。`fastgltf/types.hpp` は glTF のデータ型と列挙型です。`fastgltf/tools.hpp` は任意でアクセサー ツールとノード変換の補助が入っています。`fastgltf/base64.hpp` は SIMD を使った base64 のデコードで、fastgltf の外でも使えます。`fastgltf/math.hpp` は glTF 向けの小さな数学ライブラリです。`fastgltf/glm_element_traits.hpp` と `fastgltf/dxmath_element_traits.hpp` はアクセサー ツールを glm や DirectXMath の型と結ぶ設定です。`fastgltf/util.hpp` は共通のマクロとユーティリティで、普通は間接的に読み込まれます。

## よくあるミス {#mistakes}

??? failure "`has_error()` を確認せず `get()` する"
    失敗した `Expected` の `get()` は未定義動作で、クラッシュしたり壊れた `Asset` を読んだりします。必ず先に `has_error()` か `operator bool` で確かめます。`get_if()` は失敗時に `nullptr` を返すので、確認と取り出しを 1 行にできます。

??? failure "`LoadExternalBuffers` を指定せずバッファが空に見える"
    バッファが `sources::URI`（場所だけ）のままです。オプションを足すか自分で URI から読みます。外部画像は `LoadExternalImages` で別に指定します。2 つは独立しています。

??? failure "tinygltf の書き方（`-1` との比較）をそのまま使う"
    省略できる参照は `std::optional` です。`.has_value()` と `.value()` を使います。`index != -1` と書いてもコンパイルは通りますが、意味が変わります。

??? failure "使う拡張を `Parser` に教えず `MissingExtensions` で読めない"
    `extensionsRequired` に書かれた拡張は `Extensions` に足さないと読み込めません。`UnknownRequiredExtension` が出る場合は fastgltf がその拡張自体に対応していません。

??? failure "古い記事のコードがコンパイルできない"
    0.x の記事は `Expected` の構造化束縛、`loadFromFile`、`fastgltf::Optional`、`fastgltf/parser.hpp` など 1.0 で消えた書き方をしています。使っている版のヘッダーと公式の `examples` を見ます。

## 関連ページ

- [fastgltf（目次）](index.md)
- [オプションと拡張](options.md)
- [アクセサー ツール](tools.md)
- [データの取り出し方](reading.md)
- [glTF の構造](../tinygltf/structure.md)
- [tinygltf](../tinygltf/index.md)
- [3D モデルの読み込みライブラリの選び方](../model-loading.md)

## 参考資料

- fastgltf 公式ドキュメント（Overview、Usage Guide、API、Changelog）: <https://fastgltf.readthedocs.io/>。このページはその概要・ガイド・API 参照・変更履歴を読んで書いた
- fastgltf リポジトリの `include/fastgltf/parser.hpp`（`Options` と `Parser`）、`types.hpp`（`sources` と `Primitive`）、`core.hpp`（検証）
- コードはコンパイルしていない
