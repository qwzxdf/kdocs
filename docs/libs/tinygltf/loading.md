---
title: tinygltf の読み込み API
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# tinygltf の読み込み API

ファイルから読むメモリから読む `.gltf` と `.glb` で関数が違うエラーが 2 種類ある、必須の項目を選べる。tinygltf の読み込みの関数は数が少ないわりに引数の意味を知らないと、読み込みの失敗の原因を追うのに時間がかかります。このページでは 4 つの読み込み関数、`err` と `warn` の読み方、必須の項目を指定する `check_sections`、厳しさを選ぶ `SetParseStrictness`、画像まわりの設定を順に説明します。

!!! tip "ポイント"
    - 読み込み関数は 4 つ。`.gltf` は `LoadASCII…`、`.glb` は `LoadBinary…`、それぞれ「ファイルから」と「メモリから」がある。
    - 戻り値の `bool` だけでなく、`err` と `warn` も必ず見る。
    - メモリから読むときは `base_dir`（外部ファイルを探す基準のフォルダー）を渡す。展開済みのパスにする。
    - 必須の項目は `check_sections`（既定は `REQUIRE_VERSION` だけ）で増やせる。
    - tinygltf の v2.9 系は保守モードで、新機能は入らない。新しい v3 は別の API（[v3 の概要](v3.md)）。

!!! info "このページを読む前に"
    - [tinygltf（glTF の読み込み）](index.md)（このセクション全体の地図と、読む順番）
    - [最小の読み込みと Model の全体像](quickstart.md)（最小のコードと `Model` の中身）

## 4 つの読み込み関数 {#functions}

```cpp
class TinyGLTF {
 public:
  // .gltf（JSON）をファイルから読む。
  bool LoadASCIIFromFile(Model* model, std::string* err, std::string* warn,
                         const std::string& filename,
                         unsigned int check_sections = REQUIRE_VERSION);

  // .gltf（JSON）をメモリから読む。length は str のバイト数。
  bool LoadASCIIFromString(Model* model, std::string* err, std::string* warn,
                           const char* str, const unsigned int length,
                           const std::string& base_dir,
                           unsigned int check_sections = REQUIRE_VERSION);

  // .glb をファイルから読む。
  bool LoadBinaryFromFile(Model* model, std::string* err, std::string* warn,
                          const std::string& filename,
                          unsigned int check_sections = REQUIRE_VERSION);

  // .glb をメモリから読む。base_dir は省略できる。
  bool LoadBinaryFromMemory(Model* model, std::string* err, std::string* warn,
                            const unsigned char* bytes, const unsigned int length,
                            const std::string& base_dir = "",
                            unsigned int check_sections = REQUIRE_VERSION);
};
```

読み込み関数は `TinyGLTF` クラスのメンバーです。`.gltf` か `.glb` かで関数が分かれていて、取り違えると失敗します。`.glb` を `LoadASCIIFromFile` に渡すと先頭のバイナリを JSON として読もうとして構文エラーになり、`.gltf` を `LoadBinaryFromFile` に渡すと GLB のヘッダーがないと言われます。拡張子で分けるのが手軽で確実です。

引数の意味を順に見ます。1 つ目の `model` は結果を受け取る `tinygltf::Model` へのポインターです。v2.9.2 から読み込みの前に `model` が空に戻されるので、読み込みのたびに使い回しても、前の内容が残ることはありません。

2 つ目と 3 つ目の `err` と `warn` は、メッセージを受け取る文字列へのポインターです。どちらも `nullptr` を渡せますが原因が分からなくなるので、渡さないのはおすすめしません。

`filename` はファイルのパスです。外部の `.bin` や画像はこのファイルのあるフォルダーを基準にして探されます。

メモリから読む関数には `base_dir` があります。外部ファイルを探す基準のフォルダーで、ヘッダーのコメントに「展開済みのパスでなければならない」とあります。`~` や環境変数を含んだままにせず実際のパスにします。外部ファイルをまったく使わない（すべて埋め込み）なら空でかまいません。`LoadBinaryFromMemory` の `length` は `bytes` のバイト数です。

最後の `check_sections` は次の節で説明します。

## err と warn の読み方 {#err-warn}

戻り値が `true` でも `warn` に何かが入っていることがあります。どういうときに入るかの一覧は読んだ資料にはありませんが、対応していない拡張や仕様から外れた値が、典型的な候補です。`warn` をログに出しておくと「テクスチャが出ない」といった見た目の不具合の原因が、ここで見つかることがあります。

`false` が返ったときは `err` に原因が入ります。よくある原因は（実装は読んでいません）、ファイルが見つからない JSON の構文が壊れている、必須の項目が足りないバッファの長さと `byteLength` が合わない、画像の読み込みに失敗したというものです。外部のリソースが見つからない場合はどのファイルかが、メッセージに入ります。

```cpp
#include <print>
#include <string>

#include "tiny_gltf.h"

// 拡張子で関数を選んで読み込む。結果を Model に入れて、成否を返す。
bool Load(const std::string& path, tinygltf::Model& model) {
  tinygltf::TinyGLTF loader;
  std::string err;
  std::string warn;

  const bool is_glb = path.ends_with(".glb");
  const bool ok = is_glb ? loader.LoadBinaryFromFile(&model, &err, &warn, path)
                         : loader.LoadASCIIFromFile(&model, &err, &warn, path);

  // 成功しても警告は出る。見た目の不具合の手がかりなので、必ずログに残す。
  if (!warn.empty()) std::println("[警告] {}: {}", path, warn);
  if (!ok) {
    std::println("[失敗] {}: {}", path, err);  // 失敗の理由は err にだけ入る
    return false;
  }
  return true;
}
```

## 必須の項目を指定する（check_sections） {#check-sections}

4 つの関数の最後の引数 `check_sections` は「この項目が、ファイルになければ失敗にする」を指定するビットフラグです。既定は `REQUIRE_VERSION` だけで `asset.version` がないと失敗します。

```cpp
enum SectionCheck {
  NO_REQUIRE = 0x00,
  REQUIRE_VERSION = 0x01,
  REQUIRE_SCENE = 0x02,
  REQUIRE_SCENES = 0x04,
  REQUIRE_NODES = 0x08,
  REQUIRE_ACCESSORS = 0x10,
  REQUIRE_BUFFERS = 0x20,
  REQUIRE_BUFFER_VIEWS = 0x40,
  REQUIRE_ALL = 0x7f
};
```

指定の使い道は「ゲームが期待する最低限の構造を満たさないファイルを読み込みの段階ではじく」ことです。たとえば、`scenes` と `nodes` がないモデルは描画できないので、`REQUIRE_SCENES | REQUIRE_NODES` を指定しておけば後の処理で空の配列を引いて落ちる前に `err` に理由が出ます。

```cpp
// シーンがあって、ノードとアクセサーとバッファを持つ glTF だけを受け付ける。
const unsigned int kRequired = tinygltf::REQUIRE_VERSION | tinygltf::REQUIRE_SCENES |
                               tinygltf::REQUIRE_NODES | tinygltf::REQUIRE_ACCESSORS |
                               tinygltf::REQUIRE_BUFFERS;
loader.LoadBinaryFromFile(&model, &err, &warn, path, kRequired);
```

「`REQUIRE_ALL` を指定すれば安全」とは限りません。glTF はメッシュのないアニメーションだけのファイルやノードだけのファイルも仕様上は正しいので、実際に読みたいファイルを拒否してしまうことがあります。

## 厳しさを選ぶ（SetParseStrictness） {#strictness}

```cpp
typedef enum { Permissive, Strict } ParseStrictness;
void SetParseStrictness(ParseStrictness strictness);
```

`SetParseStrictness` は仕様に反する入力をどこまで許すかを決めます。既定は `Strict` です。`Permissive` にすると仕様違反のいくつかが、エラーではなく許容されます。外部のツールが書いた完全には仕様に沿っていないファイルを読む必要があるときに使います。ただし、どの違反が許されるかの完全な一覧は読んだ資料にはありません。使う版のヘッダーで確かめてください。

## メモリから読む（アーカイブ・ネットワーク） {#from-memory}

ゲームの製品版ではアセットを自前のパッケージ ファイルにまとめて、そこから読むことが多くなります。そのときは、ファイルではなくメモリから読む関数を使います。

```cpp
// パッケージから取り出した .glb のバイト列を読む例。
bool LoadFromPackage(const std::vector<unsigned char>& bytes, const std::string& base_dir,
                     tinygltf::Model& model) {
  tinygltf::TinyGLTF loader;
  std::string err;
  std::string warn;
  // 外部の画像や .bin を使わない（すべて GLB の中）なら base_dir は空でもよい。
  const bool ok = loader.LoadBinaryFromMemory(&model, &err, &warn, bytes.data(),
                                              static_cast<unsigned int>(bytes.size()), base_dir);
  if (!warn.empty()) std::println("[警告] {}", warn);
  if (!ok) std::println("[失敗] {}", err);
  return ok;
}
```

`length` が `unsigned int` なので 4 GB を超えるバイト列は渡せません。`static_cast` を付けて警告を避けます。

外部のファイルもパッケージから取り出したいならファイル システムのコールバック（`SetFsCallbacks`）で、`ReadWholeFile` を自分のパッケージの読み込みに差し替えます（[オプションとコールバック](options.md#fs-callbacks)）。

## 画像の読み込みの設定 {#image-settings}

tinygltf は既定で `stb_image` を使い読み込みの途中で画像をデコードします。その挙動を調整する設定が 3 つあります。

`SetPreserveImageChannels(bool)` は既定の `false` では画像のチャンネル数を RGBA の 4 チャンネルに広げます（グレースケールや RGB の画像でも、4 チャンネルで入ります）。`true` にするとファイルに書かれているチャンネル数のまま読み込みます。メモリを節約したいときたとえば、ラフネスだけのグレースケール画像に使います。ただし、これは内蔵の `stb_image` のローダーでだけ有効で、`SetImageLoader` で差し替えたローダーには効きません。

`SetImagesAsIs(bool)` は `true` にすると画像をデコードせずファイルのバイト列（PNG・JPEG のまま）を `Image::image` に入れます。GPU に圧縮のまま渡す別のライブラリ（`DirectXTex` など）でデコードする、といった場合に便利でロード時間も短くなります。このとき `Image::as_is` が `true` になります。

`SetMaxExternalFileSize(size_t)` は外部ファイルの最大サイズを決めます。既定は 2 GB で内蔵の `ReadWholeFile` だけが対象です。信頼できないファイルを読むときは小さく絞ると、巨大なファイルによるメモリの枯渇を避けられます。

読み込んだ `Image` の主なフィールドは `width`・`height`・`component`（チャンネル数）・`bits`（1 チャンネルのビット数）・`pixel_type`・`image`（ピクセルのバイト列）・`uri`・`mimeType`・`bufferView` です。8 ビットの PNG は `bits = 8`、16 ビットの PNG は `bits = 16` で入ります。JPEG は 8 ビットだけです。

## 古い版との違い {#versions}

tinygltf の README に載っている版ごとの変更を読み込みに関わるものだけ挙げます。

- v2.2.0 で 16 ビットの PNG の読み込みとスパース アクセサーに対応しました。v2.1.0 で Draco のデコードに対応しました
- v2.5.0 で `SetPreserveImageChannels()` が入りました
- v2.8.0 で `URICallbacks` が入りました（バッファと画像の URI の処理を差し替えられます）
- v2.9.0 でファイル システムのコールバックの API が変わりました
- v2.9.1 では `inverseBindMatrices` が任意になり v2.9.2 は読み込み前にモデルを空にし、v2.9.5 はバッファ ビューから読む画像の範囲を確かめるようになりました

読み込みが「古い記事の通りに動かない」ときはまず使っている版を確かめます。

## よくあるミス {#mistakes}

??? failure "`warn` を見ず拡張の未対応に気づかない"
    戻り値が `true` でも問題が `warn` にだけ出ることがあります。ログに出して確認します。

??? failure "メモリから読むときに `base_dir` を空にして、外部の画像が見つからない"
    `.gltf` が外部の `.bin` や画像を参照しているなら `base_dir` にその場所を渡します。

??? failure "`unsigned int` の範囲を超えるデータをメモリ版に渡す"
    `length` は `unsigned int` です。4 GB 以上の GLB はファイル版で読みます。

??? failure "`REQUIRE_ALL` を指定して、アニメーションだけのファイルが読めない"
    必須にした項目がファイルにありません。必要な項目だけを指定します。

## 関連ページ

- [tinygltf（目次）](index.md)
- [最小の読み込みと Model の全体像](quickstart.md)
- [オプションとコールバック](options.md)
- [データの取り出し方](reading.md)

## 参考資料

- tinygltf の `tiny_gltf.h`（v2.9.7、`TinyGLTF` クラスと `SectionCheck`）と README（Status、Features、Compile Options）: <https://github.com/syoyo/tinygltf>
- 読んでいない範囲: `tiny_gltf.h` の実装部（後半の約 18 万字）。`Permissive` で許される違反の一覧は未確認
- コードはコンパイルしていない
