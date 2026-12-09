---
title: tinygltf の拡張と extras
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# tinygltf の拡張と extras

glTF は仕様を変えずに機能を足すために `extensions`（標準化された拡張）と `extras`（アプリケーション固有の自由なデータ）という 2 つの口を用意しています。Blender で付けたカスタム プロパティ、ライトの情報、テクスチャの UV 変換、Draco の圧縮メッシュはどれもここを通ります。tinygltf はこれらを `tinygltf::Value` という JSON 風の型で保持します。このページでは `Value` の使い方、`extras` と `extensions` の読み方、元の JSON の文字列を残す設定、Draco、tinygltf が自動で解釈する拡張を説明します。

!!! tip "ポイント"
    - `extras` と `extensions` は `tinygltf::Value` に入る。型を調べてから値を取り出す。
    - 数値は整数か実数かが、JSON の書き方で決まる。`GetNumberAsDouble()` を使うとどちらでも `double` で受けられる。
    - 元の JSON の文字列が欲しいなら `SetStoreOriginalJSONForExtrasAndExtensions(true)`。
    - Draco は `TINYGLTF_ENABLE_DRACO` で有効にする。デコードのみでエンコードはできない。
    - 対応しない必須の拡張は tinygltf だけでは扱えない。

!!! info "このページを読む前に"
    - [glTF の基本と規約](gltf-basics.md#extensions)（拡張とは何か）
    - [tinygltf のオプションとコールバック](options.md)（マクロの置き方）

## Value 型 {#value}

`tinygltf::Value` は JSON の値を表す型です。内部の型は `Type()` で調べられます。

- `NULL_TYPE`、`BOOL_TYPE`、`INT_TYPE`、`REAL_TYPE`、`STRING_TYPE` はスカラーです
- `ARRAY_TYPE` は配列で `OBJECT_TYPE` はキーと値の組（オブジェクト）です
- `BINARY_TYPE` はバイト列です

型の判定には `IsBool()`・`IsInt()`・`IsReal()`・`IsNumber()`・`IsString()`・`IsArray()`・`IsObject()`・`IsBinary()` を使います。`IsNumber()` は整数でも実数でも `true` です。値の取り出しは `Get<T>()`（`bool`・`int`・`double`・`std::string`・`Array`・`Object` に対応）です。

数値には落とし穴があります。JSON の `1` と `1.0` は別の型として保持されます。`Get<double>()` を整数として保持された値に呼ぶと期待した値になりません。README も「JSON の数値は int か float として解析されるので、浮動小数点が欲しいときは `GetNumberAsDouble()` を使う」と書いています。整数としても使うなら `GetNumberAsInt()` があります。

オブジェクトと配列は次の関数で引きます。`Has(key)` はキーがあるか `Keys()` はキーの一覧、`Get(key)` は `std::string` のキーで値を `Get(index)` は配列の添字で値を返します（範囲外は、`null` の `Value` が返ります）。`ArrayLen()` は配列の長さ `Size()` はオブジェクトか配列の要素数です。`operator[]` はありません。

## extras を読む {#extras}

`extras` はほとんどの glTF のオブジェクトに付けられる、自由な JSON です。tinygltf では `Model`・`Node`・`Mesh`・`Material`・`Primitive` などの `extras` フィールド（`tinygltf::Value`）に入ります。

```cpp
// ノードの extras から、"tag" という文字列と "hp" という数値を読む例。
void ReadNodeExtras(const tinygltf::Node& node) {
  const tinygltf::Value& extras = node.extras;
  if (!extras.IsObject()) return;           // extras がない（NULL）か、オブジェクトでない

  if (extras.Has("tag")) {
    const tinygltf::Value& tag = extras.Get("tag");
    if (tag.IsString()) {
      std::string name = tag.Get<std::string>();    // 例: "enemy_spawn"
    }
  }
  if (extras.Has("hp")) {
    const tinygltf::Value& hp = extras.Get("hp");
    if (hp.IsNumber()) {
      double value = hp.GetNumberAsDouble();        // 整数で書かれていても double で受かる
    }
  }
}
```

使い道の代表はレベル デザインです。Blender のカスタム プロパティに「スポーン地点」「当たり判定の種類」を入れて、glTF にエクスポートすれば、ゲーム側が `extras` を読んでオブジェクトを配置できます。

`extras` がないオブジェクトの `Value` は `NULL_TYPE` になるので、`IsObject()` で確かめてから使います。確認なしで `Get` すると空の値が返るだけですが、呼び出し側の期待とずれます。

## extensions を読む {#extensions}

`extensions` は `ExtensionMap`（`std::map<std::string, Value>`）で拡張の名前をキー、内容を `Value` として持ちます。tinygltf が自動で解釈する拡張（後述）は、専用のフィールドに入りますが、それ以外の拡張はここに残ります。

```cpp
// マテリアルの拡張を調べる例。KHR_materials_emissive_strength の強さを読む。
void ReadMaterialExtensions(const tinygltf::Material& material) {
  auto it = material.extensions.find("KHR_materials_emissive_strength");
  if (it == material.extensions.end()) return;     // この拡張は使われていない

  const tinygltf::Value& ext = it->second;
  if (ext.IsObject() && ext.Has("emissiveStrength")) {
    double strength = ext.Get("emissiveStrength").GetNumberAsDouble();  // 発光の強さ（既定 1.0）
  }
}
```

ファイル全体の拡張の宣言は `Model::extensionsUsed`（使っている拡張）と `Model::extensionsRequired`（これがないと正しく表示できない拡張）です。どちらも `std::vector<std::string>` です。`extensionsRequired` に自分が対応していない拡張が入っていたら、正しく描画できない可能性が高いので、読み込み後に確認してエラーにすると、見た目がおかしい原因を早く見つけられます。

```cpp
// 対応している拡張の名前（自分のゲームが解釈できるもの）。
const std::set<std::string> kSupported = {"KHR_materials_emissive_strength", "KHR_texture_transform"};

for (const std::string& required : model.extensionsRequired) {
  if (!kSupported.contains(required)) {
    std::println("未対応の必須拡張: {}", required);   // 圧縮メッシュなどはここで気づく
  }
}
```

## 元の JSON の文字列を残す {#raw-json}

`Value` の木をたどるのは深い構造だと面倒です。`SetStoreOriginalJSONForExtrasAndExtensions(true)` を呼んでから読み込むと `extras` と `extensions` の元の JSON が、文字列として `extras_json_string` と `extensions_json_string` に入ります。この文字列を自分の JSON ライブラリ（nlohmann/json や simdjson）で解析し直せば、構造体に直接、変換できます。

```cpp
loader.SetStoreOriginalJSONForExtrasAndExtensions(true);   // 読み込みの前に呼ぶ
loader.LoadBinaryFromFile(&model, &err, &warn, path);

// 例: ノードの extras を nlohmann/json で解析する。
nlohmann::json j = nlohmann::json::parse(node.extras_json_string, nullptr, false);
if (!j.is_discarded() && j.contains("hp")) {
  int hp = j["hp"].get<int>();
}
```

文字列は読み込みのときに保存されるので、メモリを多めに使います。`extras` を使わないなら有効にしません。

## tinygltf が解釈する拡張 {#supported}

tinygltf のデータ構造から読み取れる範囲で、専用のフィールドがあるものを挙げます。`KHR_lights_punctual` は `Model::lights`（`Light`: 色・強度・種類・範囲・スポットの角度）と `Node::light` に入ります。`KHR_texture_transform` などのテクスチャ関連の拡張は `TextureInfo` の `extensions` に `Value` として残るので、自分で解釈します。`KHR_materials_*` の各拡張はマテリアルの `extensions` にあります。

`Material` には古い仕様の名残で `values` と `additionalValues`（`ParameterMap`）もあります。通常の PBR のデータは `pbrMetallicRoughness` にあります。

`tiny_gltf.h`（v2 系）の実装を読むと、`extensions` の中から自動で専用のフィールドに取り出す拡張は、次の 4 つです。

- `KHR_lights_punctual`: `Model::lights` と `Node::light` に入ります。
- `KHR_draco_mesh_compression`: 読み込み時に展開します。ただし `TINYGLTF_ENABLE_DRACO` を定義して Draco をリンクしたときだけです（[Draco 圧縮](#draco)）。
- `KHR_audio`: シーン全体の音源は `Scene::audioEmitters`（エミッターの番号の配列）、ノードに付く音源は `Node::emitter`（番号）に入ります。エミッターは `AudioEmitter`（`gain`・`loop`・`playing`、`type` が `positional` か `global`（既定）、`distanceModel` が `linear`・`inverse`（既定）・`exponential`、`positional` は円錐の角度と距離の減衰の設定）で、音源のファイルは `AudioSource`（`uri` か `bufferView`+`mimeType`）です。
- `MSFT_lod`: ノードの `extensions["MSFT_lod"]` の `ids` が `Node::lods` に入ります（マテリアルの `lods` も同様です）。LOD の番号の配列で、解釈と切り替えは自分で行います。

これ以外の拡張は、`extensions` の `Value` として残るだけで、tinygltf は中身を解釈しません。ゲームでよく使う `KHR_texture_transform` や `KHR_materials_*` も、ここに入ります。

## Draco 圧縮 {#draco}

`KHR_draco_mesh_compression` はメッシュの頂点とインデックスを Draco というライブラリで圧縮する拡張です。ファイルが劇的に小さくなります。tinygltf は v2.1.0 で、Draco のデコードに対応しました。

使うには `TINYGLTF_ENABLE_DRACO` を定義し Draco のインクルード パスとライブラリを自分でビルドに追加します。tinygltf は Draco を同梱していません。有効にすると読み込みの途中でメッシュが展開されバッファ ビューの `dracoDecoded` が `true` になります。

README の制限はエンコード（Draco 圧縮での書き出し）は、できないことです。また、Draco を有効にしていないビルドで、`extensionsRequired` に Draco が入ったファイルを読むとメッシュのデータが得られません。ゲームの実行時のロード時間を重視するなら Draco よりもビルド時にゲーム専用の形式へ変換するほうが速いことが多いです（[3D モデルの読み込みライブラリの選び方](../model-loading.md)）。

## ほかの圧縮・テクスチャ拡張 {#others}

`EXT_meshopt_compression`、`KHR_texture_basisu`（KTX2）、`EXT_texture_webp` は tinygltf だけでは展開も解釈もできません。画像は `extensions` に `Value` として残り `images` の `uri` が、デコードに失敗するか別の画像を指します。これらを使うなら fastgltf（`EXT_meshopt_compression` と `KHR_texture_basisu` の参照を解釈します。[オプションと拡張](../fastgltf/options.md#extensions)）か自分で `Value` を読んで、別のライブラリ（meshoptimizer や libktx）に渡します。

## よくあるミス {#mistakes}

??? failure "`Get<double>()` で整数の値が、期待どおりに取れない"
    JSON の `1` は整数として保持されます。数値を `double` で欲しいときは `GetNumberAsDouble()` を使います。

??? failure "`extras` が空のオブジェクトを確認せず `Get` する"
    `extras` がないと `NULL_TYPE` です。先に `IsObject()` で確認します。

??? failure "`extras_json_string` が空になる"
    `SetStoreOriginalJSONForExtrasAndExtensions(true)` を読み込みの前に呼んでいません。

??? failure "Draco のメッシュが空になる"
    `TINYGLTF_ENABLE_DRACO` を定義し Draco をリンクしたビルドでだけ展開されます。

## 関連ページ

- [tinygltf（目次）](index.md)
- [glTF の基本と規約](gltf-basics.md)
- [オプションとコールバック](options.md)
- [fastgltf のオプションと拡張](../fastgltf/options.md)

## 参考資料

- tinygltf の README（Note on Extension Properties、Features、Status）と `tiny_gltf.h`（v2.9.7、`Value`・`ExtensionMap`・各構造体）: <https://github.com/syoyo/tinygltf>
- 実装部（`attic/tiny_gltf.h`）で、`"KHR_lights_punctual"`・`"KHR_draco_mesh_compression"`・`"KHR_audio"`・`MSFT_lod` を探して、自動で解釈する拡張の一覧を確かめた
- 読んでいない範囲: `KHR_audio` の読み取りの細部（エラーの条件）
- コードはコンパイルしていない
