---
title: fastgltf のガイド（extras・書き出し・Android）
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# fastgltf のガイド（extras・書き出し・Android）

ここまでのページで読み込みの基本は押さえました。実際のゲームでは Blender で付けたカスタム プロパティ（extras）を読みたい、ツールで加工した結果を glTF に書き戻したい Android で APK の中のファイルを読みたい、といった場面が出てきます。このページは公式の Usage Guide にある、そうした応用の項目を順に説明します。

!!! tip "ポイント"
    - extras は `Asset` に入らない。コールバックで JSON の文字列を自分で解析する。
    - 書き出しは `Exporter`（メモリへ）と `FileExporter`（ファイルへ）。バッファと画像の置き場所は `setBufferPath` と `setImagePath`。
    - Android は最初に `setAndroidAssetManager` を呼び `AndroidGltfDataBuffer` で読む。
    - `Expected` を返すファクトリ関数は、毎回エラーを確かめる。

!!! info "このページを読む前に"
    - [特徴と最小の読み込み](quickstart.md)（`Parser`・`GltfDataBuffer`・`Expected`）
    - [オプションと拡張](options.md)（`Options` と `DataSource`）

## extras を読む {#extras}

glTF のほとんどのオブジェクトは、`extras` という自由な JSON の置き場所を持てます。Blender のカスタム プロパティが、ここに出力されます。fastgltf は extras を解析せず `Asset` にも保存しません。その代わりに解析のあいだにコールバックを呼んで、生の JSON の文字列を渡します。

コールバックが受け取るのは extras の JSON 文字列、オブジェクトの番号、`Category`（どの種類のオブジェクトか）、そして `setUserPointer` で渡したユーザー ポインターです。文字列はコールバックの中でだけ有効です。保存したければその場でコピーします。

公式の例はノードの extras から `"name"` を読み `std::vector<std::string>` に入れます。JSON の解析には simdjson を使い simdjson は末尾に余白のある文字列を要求するので、`simdjson::padded_string` にコピーしてから読みます。

```cpp
#include <fastgltf/core.hpp>
#include <simdjson.h>

// extras の読み取り結果を貯める入れ物。コールバックから user pointer 経由で渡す。
std::vector<std::string> node_names;

fastgltf::Parser parser;

// 型は fastgltf/parser.hpp の宣言どおり:
//   void(std::string_view extras, std::size_t objectIndex, Category objectType, void* userPointer)
parser.setExtrasParseCallback([](std::string_view extras, std::size_t objectIndex,
                                 fastgltf::Category category, void* userPointer) {
  if (category != fastgltf::Category::Nodes) {
    return;  // ノード以外の extras は読まない
  }
  auto* names = static_cast<std::vector<std::string>*>(userPointer);
  if (names->size() <= objectIndex) {
    names->resize(objectIndex + 1);  // 番号に合わせて入れ物を広げる
  }
  // extras は string_view（コールバックの中でだけ有効）。simdjson は末尾に余白が要るのでコピーする。
  simdjson::padded_string json(extras);
  simdjson::ondemand::parser json_parser;
  auto doc = json_parser.iterate(json);
  std::string_view name;
  if (doc["name"].get(name) == simdjson::SUCCESS) {
    (*names)[objectIndex] = std::string(name);
  }
});
parser.setUserPointer(&node_names);
```

コールバックの型は `fastgltf/parser.hpp` の `ExtrasParseCallback` で、第 1 引数は `std::string_view`（extras の生の JSON）です。上のコードは、この宣言に合わせて書き直したものですが、コンパイルはしていません。

## glTF を書き出す {#export}

読み込んだ `Asset` を加工して glTF に書き戻すときは、`Exporter` を使います。

`fastgltf::Exporter` は `Asset` を JSON 文字列（`writeGltfJson`）、または GLB のバイト列（`writeGltfBinary`）として、メモリ上に作ります。ファイルには書きません。戻り値は `Expected<ExportResult<std::string>>`（JSON）と `Expected<ExportResult<std::vector<std::byte>>>`（GLB）です。`ExportResult<T>` の `output` が本体で、`bufferPaths` と `imagePaths` は、バッファと画像の外部ファイルの書き出し先のパス（`std::optional<std::filesystem::path>` の配列。埋め込みなら空）です。自分でファイルに書くときは、この配列を見て書き出し先を決めます。

オプションは `ExportOptions` で、既定は `ExportOptions::None` です。`ValidateAsset` は書く前に `fastgltf::validate` をかけます（加工した `Asset` が壊れていないかの確認に使えます）。`PrettyPrintJson` は JSON を読みやすい形に整えます（GLB では無視されます）。2 つは `|` で組み合わせます。整形だけを後からかけたいときは `prettyPrintJson(std::string&)` も使えます。

GLB の場合の埋め込みは、「最初のバッファが `Vector`・`Array`・`ByteView` のどれかで、長さが 2^32 バイト（約 4 GB）未満」のときだけです。それ以外のバッファは外部ファイルの扱いになり、`bufferPaths` に出てきます。GLB の場合、最初のバッファが `Vector`・`Array`・`ByteView` のどれかで、4 GB 未満なら埋め込まれます。

`fastgltf::FileExporter` は `Exporter` から派生していて `writeGltfJson` と `writeGltfBinary` にパスを渡すと glTF のファイルと、バッファと画像をディスクに書きます。バッファと画像の置き場所は `setBufferPath` と `setImagePath` で、glTF からの相対パスとして指定します。絶対パスは無視されます。書けなかった場合は `Error::FailedWritingFiles` です。

```cpp
fastgltf::FileExporter exporter;
exporter.setBufferPath("buffers");  // .bin の置き場所（glTF からの相対）
exporter.setImagePath("textures");  // 画像の置き場所

// FileExporter の write は Error を直接返す（Expected ではない）。
auto result = exporter.writeGltfJson(asset, "out/model.gltf",
    fastgltf::ExportOptions::ValidateAsset | fastgltf::ExportOptions::PrettyPrintJson);
if (result != fastgltf::Error::None) {
  // FailedWritingFiles なら、書けなかったファイルがある。検証が失敗した場合は、その Error が返る
  std::cerr << result << '\n';
}
```

書き出し時にも extras のコールバックを使えます。`setExtrasWriteCallback` に登録する関数はオブジェクトの番号、カテゴリ、ユーザー ポインターを受け取り JSON の文字列（`std::optional<std::string>`）を返します。`std::nullopt` を返すとそのオブジェクトには extras を書きません。公式の例はノードに `{"name": ...}` を返します。

戻り値の型は、基底の `Exporter` と `FileExporter` で違います。`Exporter::writeGltfJson` と `writeGltfBinary` は `Expected<ExportResult<...>>` を返します。`FileExporter` の同名の関数は、ファイルまで書いてしまうので、`Error` だけを返します（`Error::None` なら成功）。`FileExporter` は基底の版を `using` で隠しているため、`FileExporter` のオブジェクトからは、パスを渡す版だけが呼べます。メモリ上の結果が欲しいときは `Exporter` を使います。

## Android で読む {#android}

Android ではアセットは APK の中にあり普通のファイル パスでは開けません。fastgltf はこのために `AndroidGltfDataBuffer` と `fastgltf::setAndroidAssetManager` を用意しています。

手順は 2 つです。まず Java 側から受け取った `AAssetManager`（`AAssetManager_fromJava`）を `setAndroidAssetManager` で登録します。これは最初に 1 回だけ行います。次に、`AndroidGltfDataBuffer::FromAsset` で glTF のファイルを APK のアセットのパスから読みます。以降は `LoadExternalBuffers` と `LoadExternalImages` が APK の中の外部ファイルにも普段と同じように効きます。

```cpp
fastgltf::setAndroidAssetManager(AAssetManager_fromJava(env, assetManagerObject));

auto data = fastgltf::AndroidGltfDataBuffer::FromAsset("models/robot.glb");
if (data.has_error()) {
  return false;  // Error::None 以外は失敗
}
```

このサイトは Windows と DirectX の解説なので、Android のコードは公式の説明の写しにとどめます。

## 読み込み後の補助 {#helpers}

`fastgltf::getTransformMatrix` は 1 つのノードのローカル変換を 4×4 の行列で返します。自前のノード巡回を書くときに使います。`iterateSceneNodes` はワールド行列を自動で積み上げます（[アクセサー ツール](tools.md#iterate-scene-nodes)）。

`fastgltf::validate(asset)`（`core.hpp`）はパーサーが受け入れたデータをさらに厳しく検証します。`validateAccessorBounds` はアクセサーが有効なバッファ ビューの有効な範囲を指しているかを確かめます。どちらも `Error` を返します。外部から受け取ったファイルを使う前に一度かけておくと安心です。

## base64 と URI {#base64-uri}

`fastgltf/base64.hpp` には SIMD で速くした base64 のデコードがあります。fastgltf の外でも使えます。1.0 では `base64::decode` が `Expected` を返し、その場で書き換える `decode_inplace` は `bool` を返します。

`fastgltf::URI` と `URIView` は RFC 3986 の URI を扱うクラスです。`scheme()`・`host()`・`path()`・`query()`・`fragment()` などで各部分を取り `fspath()` で `std::filesystem::path` にします。`isLocalPath()` と `isDataUri()` で種類を判別できます。glTF 2.0 が許す URI は、データ URI と相対パスだけですが、クラスはもっと広く受け付けます。`URI` が文字列を所有し `URIView` は持たずに見るだけです。

## 数学ライブラリ {#math}

`fastgltf/math.hpp` には glTF の処理に足りる小さな数学ライブラリが入っています。`vec<T, N>`、`quat<T>`（x, y, z, w の順）、`mat<T, N, M>`（列優先）、そして `translate`・`rotate`・`scale`、`transpose`、`determinant`、`inverse`、`affineInverse`、`slerp`、`asMatrix`（クォータニオンから 3×3 行列）、`decomposeTransformMatrix` などです。

この数学ライブラリはゲームの数学ライブラリの代わりではなく、`Asset` から値を受け取る入れ物として使いすぐに SimpleMath に写すのがこのサイトの流儀です。列優先の `mat` と行ベクトル規約の DirectXMath は、メモリ上の並びが同じなので成分の順にそのままコピーできます（[データの取り出し方](reading.md#nodes)）。

## よくあるミス {#mistakes}

??? failure "extras のコールバックで受け取った文字列を保存して、あとで読むとゴミになる"
    文字列はコールバックの中だけ有効です。使うならその場で `std::string` にコピーするか解析まで済ませます。

??? failure "`Expected` を返すファクトリ関数のエラーを見ない"
    `FromPath`・`FromAsset` などは失敗します。`has_error()` を毎回確かめます。公式のガイドもこれを強調しています。

??? failure "書き出した `.gltf` の画像が見つからない"
    `setImagePath` は glTF からの相対パスです。絶対パスは無視されるので書き出し先に合わせて相対パスで指定します。

## 関連ページ

- [fastgltf（目次）](index.md)
- [特徴と最小の読み込み](quickstart.md)
- [オプションと拡張](options.md)
- [エラー](errors.md)

## 参考資料

- fastgltf 公式ドキュメントの Usage Guide と API ページ: <https://fastgltf.readthedocs.io/latest/guides.html>
- 読んでいない範囲: `ExportOptions`、`ExportResult`、`Exporter`、`FileExporter` は `include/fastgltf/exporter.hpp` と `parser.hpp`（`ExtrasParseCallback`、`BufferMapCallback`、`BufferUnmapCallback`）を読んで確かめた（`ExtrasWriteCallback` は `std::optional<std::string>(std::size_t objectIndex, Category objectType, void* userPointer)`）
- コードはコンパイルしていない
