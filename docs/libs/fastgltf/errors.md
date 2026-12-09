---
title: fastgltf のエラー処理
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# fastgltf のエラー処理

アセットの読み込みはゲームの中でも失敗しやすい処理です。ファイルがない壊れている必要な拡張に対応していない、といった理由で毎回のように失敗します。fastgltf は例外を投げず `Expected<T, Error>` を返すことで、失敗を値として扱います。このページでは `Expected` の使い方、`Error` の値の意味、原因ごとの調べ方を説明します。

!!! tip "ポイント"
    - 失敗は例外ではなく `Expected` の値。`has_error()` で確かめる。
    - `get()` は値がないときに未定義動作。確認なしで呼ばない。
    - `Error` は約 20 種類（非推奨の別名を含む）。ファイルの問題、JSON の問題、glTF の中身の問題、拡張の問題に分けて考える。
    - 外部から受け取ったファイルは、`validate` でさらに検証する。

!!! info "このページを読む前に"
    - [特徴と最小の読み込み](quickstart.md)（`loadGltf` の基本の流れ）

## Expected の使い方 {#expected}

`Expected<T, E = Error>` は `T` の値か `E` のエラーのどちらか 1 つを持つ型です。コピーはできずムーブだけできます。1.0 で作り直され構造化束縛は使えなくなりました。

- `has_value()` と `has_error()` は状態を `bool` で返します
- `operator bool` は `has_value()` と同じです
- `error()` はエラーの値を返します
- `get()` は値への参照を返します。値がないときは未定義動作です
- `get_if()` は値へのポインターを返し、値がないときは `nullptr` を返します
- `operator->` と `operator*` は値へのアクセスです

```cpp
auto asset = parser.loadGltf(data.get(), directory, options);

// 書き方 1: 失敗を先にはじく（早期 return）。
if (asset.has_error()) {
  Log("glTF 読み込み失敗: {}", fastgltf::getErrorName(asset.error()));
  return false;
}
const fastgltf::Asset& a = asset.get();

// 書き方 2: get_if で確認と取り出しを同時に。
if (auto* p = asset.get_if()) {
  Use(*p);
}
```

`Asset` はムーブしかできないので、`Expected<Asset>` から取り出すときは `std::move(asset.get())` で自分の変数に移します。

## Error の一覧と読み方 {#error-values}

`Error` は `std::uint64_t` の列挙型です。名前だけだと原因をつかみにくいので、種類ごとにまとめます。

### ファイルに関するエラー {#file-errors}

`InvalidPath` は `loadGltf` などに渡した `directory` が無効なときです。外部ファイルの基準フォルダーが間違っていないかを見ます。`MissingExternalFile` は `LoadExternalBuffers` か `LoadExternalImages` を付けたのに、ローカルのファイルが見つからなかったときです。`.bin` や画像のパスの大文字小文字、相対パスの基準を疑います（旧名の `MissingExternalBuffer` は、非推奨のエイリアスです）。`InvalidFileData` はファイルの内容が不正で、種類を判断できないときです。`FileBufferAllocationFailed` は `GltfDataBuffer` がメモリを確保できなかったときで、巨大なファイルを読もうとしたときに出ます。`FailedWritingFiles` は `FileExporter` がバッファか画像を書けなかったときです。

### JSON に関するエラー {#json-errors}

`InvalidJson` は JSON の構文が壊れているときで、エディターで開いて末尾が切れていないか `.glb` を JSON として読んでいないかを見ます。`UnexpectedJsonType` は値の型が違うときです（数値のはずが文字列、など）。`ValueOutOfRange` は JSON の数値が fastgltf の表現できる範囲を超えているときです。

### glTF の中身に関するエラー {#gltf-errors}

`MissingField` は仕様で必須の項目が欠けているときです。`InvalidGltf` はデータが欠けているか不正なときの広い分類です。`InvalidGLB` は GLB のコンテナが不正なときで、1.0 では GLB のバージョン 3 は拒否されます。`InvalidURI` はバッファか画像の URI を解析できなかったときです。`InvalidOrMissingAssetField` は `asset` オブジェクトが欠けているか不正なときですが、1.0 では非推奨のエイリアスです。`UnsupportedVersion` と `InvalidVersion` は glTF のバージョンが未対応か文字列が不正なときで、1.0 では `minVersion` が 2.1 のアセットを拒否します。

### 拡張に関するエラー {#extension-errors}

`MissingExtensions` はファイルの `extensionsRequired` にある拡張を `Parser` に教えていないときです。`Extensions` に足せば直ります。`UnknownRequiredExtension` は fastgltf がその必須拡張に対応していないときで、`Extensions` に足しても直りません。そのファイルを読むには拡張を使わずに書き出し直すか別のライブラリを使います。

### そのほか {#other-errors}

`None` はエラーなしです。`Unknown` は予期しないエラーで fastgltf のバグの可能性があります。再現するファイルを添えて報告します。

## エラーを人間が読める形にする {#error-name}

`Error` は `std::uint64_t` を土台にした列挙型なので、そのままログに出すと数字になります。`fastgltf/error.hpp` には、名前と説明の文字列を返す関数が用意されています。

`getErrorName(Error)` は `"InvalidGLB"` のような列挙子の名前を `std::string_view` で返します。`getErrorMessage(Error)` は `"The GLB container is invalid."` のような英語の説明を返します。`Error::None` の説明は空文字列です。どちらも `constexpr` です。

`operator<<` も定義されていて、`std::cout << error;` と書けば `名前: 説明` の形で出ます（`None` のときは名前だけです）。C++20 の `<format>` が使える環境なら、`std::formatter<fastgltf::Error>` も用意されているので、`std::println("{}", error)` のように書いても同じ形になります。

```cpp
#include <iostream>

#include <fastgltf/core.hpp>

void LogError(fastgltf::Error e) {
  // 名前だけが欲しいとき。string_view なので、ログ関数には data() ではなく size つきで渡す。
  std::cerr << fastgltf::getErrorName(e) << '\n';

  // 名前と英語の説明が欲しいとき。"InvalidGLB: The GLB container is invalid." の形になる。
  std::cerr << e << '\n';
}
```

自前の `switch` で日本語の説明を付けたいときは、列挙子の全部を並べます。`Error` には `[[nodiscard]]` が付いているので、関数の戻り値を捨てるとコンパイラーが警告します。

```cpp
// 日本語の補足を付けたいときの例。列挙子は error.hpp にあるもので全部。
const char* ErrorHint(fastgltf::Error e) {
  using fastgltf::Error;
  switch (e) {
    case Error::InvalidPath: return "基準のフォルダーが無効";
    case Error::MissingExtensions: return "必須の拡張を Parser に教えていない";
    case Error::UnknownRequiredExtension: return "fastgltf が未対応の拡張が必須";
    case Error::MissingExternalFile: return ".bin や画像が見つからない";
    case Error::FailedWritingFiles: return "Exporter がファイルを書けなかった";
    default: return "";  // 説明は getErrorMessage に任せる
  }
}
```

## ファイルを使う前の検証 {#validate}

パーサーが受け入れたデータでもアクセサーが範囲外を指しているなど実際には使えないことがあります。`fastgltf::validate(asset)` はさらに厳しく入力を検証して `Error` を返します。`validateAccessorBounds(asset, accessor)` は 1 つのアクセサーが有効なバッファ ビューの有効な範囲を指しているかだけを確かめます。ユーザーが持ち込む MOD やダウンロードしたファイルのように信頼できないファイルを読むなら、必ずかけます。自分のビルド パイプラインが作ったアセットなら開発中だけにして、製品版では省けます。

1.0 のパーサー自身も検証が厳しくなっています。ルートの JSON オブジェクトの重複、プリミティブのないメッシュ、有限でないノードの変換、未知の列挙値を読み込みの時点で拒否します。0.x で読めたファイルが 1.0 で読めなくなったら、これが原因かもしれません。

## 関連ページ

- [fastgltf（目次）](index.md)
- [特徴と最小の読み込み](quickstart.md)
- [オプションと拡張](options.md)
- [ガイド](guides.md)

## 参考資料

- fastgltf 公式ドキュメントの API ページ（Error、Expected）と Changelog: <https://fastgltf.readthedocs.io/latest/api.html>
- リポジトリの `include/fastgltf/core.hpp`（`validate`、`validateAccessorBounds`）
- `fastgltf/error.hpp`（`Error`、`getErrorName`、`getErrorMessage`、`operator<<`、`std::formatter`、`Expected`）を読んだ
- 読んでいない範囲: 各エラーが出る正確な条件（ヘッダーの説明は 1 行ずつで、細かい条件は書かれていない）
- コードはコンパイルしていない
