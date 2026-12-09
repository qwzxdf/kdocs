---
title: tinygltf のオプションとコールバック
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# tinygltf のオプションとコールバック

tinygltf はヘッダー 1 つで動く手軽さの代わりに組み込みの環境に合わせる調整をマクロで行います。stb_image をすでに使っているので二重定義を避けたい画像を自前のデコーダーで読みたい、ファイルをパッケージから読みたい例外を使えない、Draco を有効にしたい。そうした要望はすべてこのページのマクロとコールバックで解決します。公式の README と `tiny_gltf.h` に出てくるものを用途ごとに説明します。

!!! tip "ポイント"
    - 設定は `#include "tiny_gltf.h"` の前に `#define` するマクロと `TinyGLTF` のメンバー関数の 2 系統。
    - `TINYGLTF_IMPLEMENTATION` は 1 つの `.cpp` だけ。ほかのマクロも実装を持つ `.cpp` 側で書く。
    - 画像のデコードを自前にするなら `TINYGLTF_NO_STB_IMAGE` と `SetImageLoader`。
    - ファイルの読み書きは `SetFsCallbacks`、URI の処理は `SetURICallbacks` で差し替える。
    - 設定のコールバックは一部だけを差し替えられない。全部を定義する。

!!! info "このページを読む前に"
    - [tinygltf の導入（Visual Studio）](install.md)（`TINYGLTF_IMPLEMENTATION` の置き方）
    - [tinygltf の読み込み API](loading.md)（読み込み関数と画像の設定）

## マクロ {#macros}

マクロは実装を展開する `.cpp`（`TINYGLTF_IMPLEMENTATION` を書いたファイル）の `#include "tiny_gltf.h"` の前に定義します。ヘッダーだけを読み込むほかの `.cpp` で食い違いがあると、構造体の定義が変わって動作がおかしくなる設定（たとえば `TINYGLTF_USE_RAPIDJSON`）もあります。そうしたマクロはプロジェクト全体の定義（`/D` や CMake の `target_compile_definitions`）で、全ファイルに共通に与えます。

### 実装と例外 {#impl-macros}

`TINYGLTF_IMPLEMENTATION` は関数の実装をそのファイルに展開します。1 つの `.cpp` だけに書きます。複数に書くと `LNK2005`（二重定義）になります。

`TINYGLTF_NOEXCEPTION` は JSON の解析で C++ の例外を使わないようにします。`-fno-exceptions` を付けたときや nlohmann の `JSON_NOEXCEPTION` と一緒に定義したときにも同じ状態になります。例外を無効にするビルド設定のゲームで使います。

### 画像のマクロ {#image-macros}

`TINYGLTF_NO_STB_IMAGE` は内蔵の画像ローダー（stb_image によるデコード）を無効にします。代わりに `SetImageLoader` で自分のローダーを渡します。プロジェクトがすでに `STB_IMAGE_IMPLEMENTATION` を持っていて、二重定義になるときの解決にもなります。

`TINYGLTF_NO_STB_IMAGE_WRITE` は内蔵の画像の書き出し（stb_image_write）を無効にして、`SetImageWriter` に任せます。

`TINYGLTF_NO_EXTERNAL_IMAGE` は読み込み中に外部の画像ファイルを読まないようにします。画像の `uri` は `Image::uri` に入るだけで、デコードされません。画像を自前のテクスチャ管理で読みたいときに使います。

`TINYGLTF_NO_INCLUDE_STB_IMAGE` と `TINYGLTF_NO_INCLUDE_STB_IMAGE_WRITE` は `stb_image.h` と `stb_image_write.h` を tinygltf が `#include` しないようにします。自分で別のパスや別の版を読み込みたいときです。

### JSON のマクロ {#json-macros}

既定の JSON のライブラリは nlohmann の `json.hpp` です。`TINYGLTF_NO_INCLUDE_JSON` は tinygltf が `json.hpp` を `#include` しないようにします。vcpkg の nlohmann-json を使うなど自分で読み込むときに使います。

`TINYGLTF_USE_RAPIDJSON` は JSON の解析と出力に RapidJSON を使います。RapidJSON は同梱されていないので、インクルード パスを通す必要があります。`TINYGLTF_NO_INCLUDE_RAPIDJSON` は RapidJSON のヘッダーを tinygltf が `#include` しないようにします。

### その他のマクロ {#other-macros}

`TINYGLTF_NO_FS` はファイル システムを使う部分（`std::ifstream` など）を無効にします。ファイルのない環境でメモリからだけ読むときに使います。

`TINYGLTF_ENABLE_DRACO` は Draco 圧縮メッシュのデコードを有効にします。Draco のインクルード パスとライブラリは、自分で用意します（[拡張と extras](extensions.md#draco)）。

`TINYGLTF_ANDROID_LOAD_FROM_ASSETS` は Android のアプリのアセットからファイルを読みます。使う前に `tinygltf::asset_manager` にアセット マネージャーを渡しておく必要があります。

## CMake のオプション {#cmake}

tinygltf の CMake には、2 つのオプションがあります。`TINYGLTF_HEADER_ONLY` を `ON` にするとヘッダーのみで使います。`TINYGLTF_INSTALL` を `OFF` にするとインストールを無効にします。`add_subdirectory` で使う前に設定します。サブモジュールとして使うときはヘッダーのパスが自動では追加されないので、`target_include_directories` で足します。

v2.9.4 で同梱ヘッダーをインストールしないオプションが入りました。v2.9.6 で使われていなかった `TINYGLTF_USE_CPP14` が、消えました。

## 画像ローダーを差し替える {#image-loader}

内蔵の stb_image では足りない場合があります。たとえば、HDR 画像を読みたい DDS や KTX2 のまま渡したい自分のデコーダーを使いたい、などです。そのときは `TINYGLTF_NO_STB_IMAGE` を定義して `SetImageLoader` に関数を渡します。

```cpp
// 画像ローダーの型。
using LoadImageDataFunction = bool (*)(
    tinygltf::Image* image,       // 結果を書き込む Image
    const int image_idx,          // images 配列の何番目か
    std::string* err,             // 失敗の理由
    std::string* warn,            // 警告
    int req_width, int req_height,  // 要求サイズ（0 以下なら指定なし）
    const unsigned char* bytes,   // 画像ファイルのバイト列（PNG・JPEG のまま）
    int size,                     // bytes の長さ
    void* user_data);             // SetImageLoader に渡したポインター
```

ローダーは `bytes` と `size` から画像をデコードして、`image` の `width`・`height`・`component`・`bits`・`pixel_type`・`image` を埋めます。成功なら `true`、失敗なら `err` に理由を書いて `false` を返します。

```cpp
// 例: デコードせず、ファイルのバイト列をそのまま Image::image に入れるローダー。
// GPU に圧縮テクスチャとして渡す、別ライブラリ（DirectXTex など）でデコードする、などに使う。
bool PassThroughLoader(tinygltf::Image* image, const int image_idx, std::string* err,
                       std::string* warn, int req_width, int req_height,
                       const unsigned char* bytes, int size, void* user_data) {
  (void)image_idx; (void)err; (void)warn; (void)req_width; (void)req_height; (void)user_data;
  image->image.assign(bytes, bytes + size);  // エンコードされたまま保存する
  image->as_is = true;                       // デコード済みでないことの目印
  return true;
}

// 設定。TINYGLTF_NO_STB_IMAGE を定義したビルドで使う。
loader.SetImageLoader(PassThroughLoader, nullptr);
```

`nullptr` を渡すと `RemoveImageLoader()` と同じでローダーが外れます。書き出し側にも同じ形の `SetImageWriter(WriteImageDataFunction, void*)` があります。関数の型は `bool(const std::string* basepath, const std::string* filename, const Image* image, bool embedImages, const FsCallbacks* fs_cb, const URICallbacks* uri_cb, std::string* out_uri, void* user_pointer)` で `out_uri` にファイルのパスかデータ URI を書きます。

### 既定のローダーの動き {#default-loader}

差し替えないときに使われる既定のローダー（`tinygltf::LoadImageData`）は、`stb_image` を呼びます。実装を読んで確かめた動きは次のとおりです。

1. まず `stbi_info_from_memory` で画像のヘッダーだけを調べます。形式を判別できないと「Unknown image format. STB cannot decode image header」になります。通常は `err` に入って `false` で失敗します。ただし `as_is`（デコードせず元のバイト列を持つ設定）のときは `warn` に入るだけで、バイト列を `image` にコピーし、`width`・`height`・`component`・`bits`・`pixel_type` を `-1` にして成功扱いになります。サイズが `-1` の画像が出てくる場合は、これが原因です。
2. 16 ビットの画像（`stbi_is_16_bit_from_memory`）は、`bits = 16`、`pixel_type = UNSIGNED_SHORT` として、まず 16 ビットで読みます。失敗したら 8 ビットで読み直します。
3. チャンネル数は、`preserve_channels` が `true`（または `as_is`）ならファイルのまま、`false`（既定）なら**常に 4（RGBA）**にそろえます。コメントには、Vulkan の一部のドライバーが 24 ビット（RGB）の画像を扱えないため、とあります。つまり、既定では `Image::component` は 3 にならず、`image` のサイズは `width * height * 4`（8 ビットのとき）です。RGB のまま使いたければ、`SetPreserveImageChannels(true)` を呼びます。
4. `req_width` と `req_height` が 1 以上のとき、実際の画像の大きさと違えば「Image width mismatch」「Image height mismatch」で失敗します。これは、画像が `bufferView` から来る場合に、glTF 側で宣言された大きさとの照合に使われます。

DirectX 11 のテクスチャにするときは、既定の RGBA・8 ビット（`DXGI_FORMAT_R8G8B8A8_UNORM`）が、そのまま使える形です。sRGB のベースカラーなら `_UNORM_SRGB` にします。

README はカスタム ローダーの使用例として、OpenEXR のデコーダーを挙げています。

## ファイル システムのコールバック {#fs-callbacks}

ファイルの存在確認、パスの展開、読み込み書き込みサイズの取得を自分の関数に差し替えられます。製品版でパッケージ ファイルや仮想ファイル システムから読むときに使います。

```cpp
struct FsCallbacks {
  FileExistsFunction FileExists;          // bool(const std::string& abs_filename, void*)
  ExpandFilePathFunction ExpandFilePath;  // std::string(const std::string&, void*)
  ReadWholeFileFunction ReadWholeFile;    // bool(std::vector<unsigned char>*, std::string* err,
                                          //      const std::string&, void*)
  WriteWholeFileFunction WriteWholeFile;  // bool(std::string* err, const std::string&,
                                          //      const std::vector<unsigned char>&, void*)
  GetFileSizeFunction GetFileSizeInBytes; // bool(size_t* filesize_out, std::string* err,
                                          //      const std::string& abs_filename, void*)
  void* user_data;                        // 各関数の最後の引数として渡される
};
bool SetFsCallbacks(FsCallbacks callbacks, std::string* err = nullptr);
```

ヘッダーのコメントには「コールバックを定義するならすべて定義しなければならない」とあります。一部だけ差し替えて残りを内蔵に任せることはできません。定義が足りないときは `SetFsCallbacks` が `false` を返して `err` に理由を入れる作りだと考えられますが、実装は読んでいません。

```cpp
// 例: 読み込みだけをパッケージ経由にする。ほかの関数も、必ず定義する。
tinygltf::FsCallbacks fs;
fs.user_data = &package;                                  // 自前のパッケージ オブジェクト
fs.FileExists = [](const std::string& path, void* ud) { return static_cast<Package*>(ud)->Has(path); };
fs.ExpandFilePath = [](const std::string& path, void*) { return path; };  // そのまま返す
fs.ReadWholeFile = [](std::vector<unsigned char>* out, std::string* err, const std::string& path, void* ud) {
  return static_cast<Package*>(ud)->Read(path, out, err);
};
fs.WriteWholeFile = [](std::string* err, const std::string&, const std::vector<unsigned char>&, void*) {
  *err = "書き込みは未対応";
  return false;
};
fs.GetFileSizeInBytes = [](size_t* size, std::string*, const std::string& path, void* ud) {
  return static_cast<Package*>(ud)->Size(path, size);
};
loader.SetFsCallbacks(fs);
```

`Package` は例のための仮のクラスで、このコードはコンパイルしていません。

## URI のコールバック {#uri-callbacks}

バッファと画像の URI のエンコードとデコードを差し替えます。v2.8.0 で入った機能です。

```cpp
struct URICallbacks {
  URIEncodeFunction encode;   // 省略可。bool(const std::string& in_uri, const std::string& object_type,
                              //              std::string* out_uri, void*)
  URIDecodeFunction decode;   // 必須。bool(const std::string& in_uri, std::string* out_uri, void*)
  void* user_data;
};
bool SetURICallbacks(URICallbacks callbacks, std::string* err = nullptr);
```

`decode` は必須で `nullptr` だと `SetURICallbacks` が `false` を返します。パーセント エンコーディング（スペースが `%20` になるなど）の扱いや独自のスキームを、自分で処理したいときに使います。README の TODO には URI のデコードとエンコードを堅牢にする課題（issue #369）が残っています。

## シリアライズと JSON のオプション {#other-settings}

`SetSerializeDefaultValues(bool)` は書き出しで既定値と同じ値を省略せずに出すかどうかです。既定は `false` です。

`SetStoreOriginalJSONForExtrasAndExtensions(bool)` を `true` にすると `extras` と `extensions` の元の JSON の文字列が、`extras_json_string` と `extensions_json_string` に残ります（[拡張と extras](extensions.md#raw-json)）。

## Android とそのほかの環境 {#platforms}

README は tinygltf を標準ライブラリだけで書かれた C++11 の移植しやすいコードとして説明しています。動作の対象は macOS と iOS（clang）、Linux（gcc と clang）、Windows（MinGW と Visual Studio 2015 Update 3 以降）、Android NDK、Emscripten です。Visual Studio 2013 は対応していません。README は信頼できない glTF を安全に扱いたいとき（オンライン変換ツールなど）に、WASI/WASM のビルドを勧めています。

## よくあるミス {#mistakes}

??? failure "`TINYGLTF_NO_STB_IMAGE` を定義したのに、画像が空になる"
    ローダーを外したあとに `SetImageLoader` を呼んでいないと画像はデコードされません。ローダーを必ず設定します。

??? failure "`SetFsCallbacks` が `false` を返す"
    すべての関数を定義していない可能性があります。`err` を読み足りない関数を足します。

??? failure "マクロを一部の `.cpp` にだけ定義して、構造体が食い違う"
    `TINYGLTF_USE_RAPIDJSON` のようにヘッダーの内容を変えるマクロは、全ファイルで同じにします。

## 関連ページ

- [tinygltf（目次）](index.md)
- [tinygltf の導入（Visual Studio）](install.md)
- [tinygltf の読み込み API](loading.md)
- [拡張と extras](extensions.md)
- [書き出し](writing.md)

## 参考資料

- tinygltf の README（Compile Options、CMake Options、Features）と `tiny_gltf.h`（v2.9.7、`FsCallbacks`・`URICallbacks`・`LoadImageDataFunction`）: <https://github.com/syoyo/tinygltf>
- `tiny_gltf.h`（v2 系。`attic/tiny_gltf.h`）の既定の `LoadImageData` と `UpdateImageObject` を読んだ
- 読んでいない範囲: ファイル システムと URI のコールバックの、呼ばれる順番の細部
- コードはコンパイルしていない
