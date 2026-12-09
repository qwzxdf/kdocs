---
title: FBX SDK のファイルの入出力
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX SDK のファイルの入出力

FBX SDK の利点は FBX を読むだけでなく**書き出せる**ことです。ゲームのツールでモデルを加工して FBX に戻す別の形式（Collada や OBJ）へ変換する、といった用途は ufbx にはできません。入出力の入り口は `FbxImporter` と `FbxExporter` で、何を読み書きするかを `FbxIOSettings` で決めます。

このページは対応するファイル形式、`FbxIOSettings` の設定、インポーターとエクスポーターの使い方、メディア（テクスチャ）の埋め込みと探し方、パスワードの保護を公式のドキュメントに沿って説明します。

!!! tip "ポイント"
    読み込みは `FbxIOSettings` を作ってマネージャーに設定し、`FbxImporter::Initialize` で開いて `Import(scene)` でシーンに読みます。何を読むかは `IMP_FBX_*`、何を書くかは `EXP_FBX_*` のブール値の設定で決めます。メディアの埋め込みはバイナリの FBX のときだけできます。FBX SDK はメモリ ストリームへの直接の入出力をサポートしていません。

!!! info "このページを読む前に"
    - [FBX SDK の基本](quickstart.md)（最小の読み込み）
    - [FBX SDK のオブジェクトの仕組み](object-model.md)（エラー処理）

## 対応するファイル形式

FBX のファイルの版は読み込みが 7.5・7.4・7.3・7.2・7.1・7.0・6.1・6.0、書き出しが 7.5・7.4・7.3・7.2・7.1・7.0・6.1 です（FBX SDK 2020 のドキュメント）。FBX のファイルにはバイナリ（本来の形式）と ASCII があり拡張子はどちらも `.fbx` です。メディアの埋め込みはバイナリだけが対応しています。

FBX 以外では AutoCAD の DXF（版 13 以前）、Collada の DAE（版 1.5 以前）、Alias の OBJ が読み書きできます。3DS は FBX SDK 2012.0 から、書き出しがなくなり読み込みだけが残っています。

FBX は MotionBuilder・3ds Max・Maya・Mudbox などの Autodesk の製品と、連携しています。

## FbxIOSettings

`FbxIOSettings` は何を読み書きするかの設定です。`FbxManager` に作らせてマネージャーに設定します。

```cpp
FbxIOSettings* ios = FbxIOSettings::Create(manager, IOSROOT);   // IOSROOT は、設定の木の根を指すマクロ
manager->SetIOSettings(ios);
```

設定の名前は `Fbxiosettingspath.h` に定義されています。`IMP_` で始まるものが読み込み `EXP_` で始まるものが書き出しです。新しい `FbxIOSettings` は既定の設定を持っています。

```cpp
FbxIOSettings& io = *manager->GetIOSettings();
io.SetBoolProp(IMP_FBX_MATERIAL, true);                       // マテリアルを読む
io.SetBoolProp(IMP_FBX_TEXTURE, true);                        // テクスチャを読む
io.SetBoolProp(IMP_FBX_LINK, false);                          // リンク（スキンのボーンなど）を読まない
io.SetBoolProp(IMP_FBX_SHAPE, false);                         // シェイプ（ブレンドシェイプ）を読まない
io.SetBoolProp(IMP_FBX_GOBO, false);                          // ゴボ（ライトの投影パターン）を読まない
io.SetBoolProp(IMP_FBX_ANIMATION, true);                      // アニメーションを読む
io.SetBoolProp(IMP_FBX_GLOBAL_SETTINGS, true);                // 軸・単位などの全体設定を読む
```

読み込みの設定は既定ですべて `true` です。スキンのないモデルを読むなら `IMP_FBX_LINK` と `IMP_FBX_SHAPE` を切ると、読み込みが軽くなります。書き出しも同じで `EXP_FBX_MATERIAL`・`EXP_FBX_TEXTURE`・`EXP_FBX_EMBEDDED`・`EXP_FBX_SHAPE`・`EXP_FBX_GOBO`・`EXP_FBX_ANIMATION`・`EXP_FBX_GLOBAL_SETTINGS` があります。既定では `EXP_FBX_EMBEDDED`（埋め込み）だけが `false` で、ほかは `true` です。現在の値は `GetBoolProp()` で読めます。

独自の設定は `FbxIOSettings::AddProperty()` と `AddPropertyGroup()` で足せます。`FbxIOSettings` は `FbxProperty` の木であることを知っておくと扱いやすくなります（[オブジェクトの仕組み](object-model.md)）。

## インポーター

読み込みは `FbxImporter` が行います。

```cpp
FbxImporter* importer = FbxImporter::Create(manager, "");
bool ok = importer->Initialize("file.fbx", -1, manager->GetIOSettings());
if (!ok) {
  std::println("失敗: {}", importer->GetStatus().GetErrorString());
  importer->Destroy();
  return;
}

FbxScene* scene = FbxScene::Create(manager, "myScene");
importer->Import(scene);                                      // ファイルの内容を、シーンに読む
importer->Destroy();                                          // 読んだら、インポーターは要らない
```

`Initialize` の引数は 3 つです。ファイルのパス、ファイル形式の番号、`FbxIOSettings` です。形式の番号を `-1` にすると拡張子から自動で判定します。失敗すると `false` を返し理由は `GetStatus().GetErrorString()` にあります。

ファイルの版は `importer->GetFileVersion(major, minor, revision)` で取れます。SDK の版は `fbxsdk_version.h` の `FBXSDK_VERSION_STRING` です。ファイルの版が新しすぎるときは `FbxStatus::eInvalidFileVersion` になります。

インポーターが知らない種類のオブジェクトに出会うと実行時にそのためのクラスを作ります。取り出すにはクラス ID で絞ります。

```cpp
FbxClassId shader_class = manager->FindFbxFileClass("Shader", "FlatShader");
for (int i = 0; i < node->GetSrcObjectCount(shader_class); ++i) {
  FbxObject* obj = node->GetSrcObject(shader_class, i);
}
```

## エクスポーター

書き出しは `FbxExporter` です。使い方はインポーターとほぼ同じです。

```cpp
FbxExporter* exporter = FbxExporter::Create(manager, "");
if (!exporter->Initialize("out.fbx", -1, manager->GetIOSettings())) {
  std::println("失敗: {}", exporter->GetStatus().GetErrorString());
  return;
}
exporter->Export(scene);                                      // シーンを書き出す
exporter->Destroy();
```

**シーンのルート ノードは書き出されません**。子ノードだけが書かれるので保存したいデータをルートに付けてはいけません。書き出す FBX の版は `FbxManager::GetFileFormatVersion(major, minor, revision)` で分かります。

## メディアの埋め込みと探し方

`EXP_FBX_EMBEDDED` を `true` にするとテクスチャなどのメディアが、書き出す FBX の中に埋め込まれます。バイナリの FBX だけです。ファイル形式の番号にバイナリの書き出し形式を指定します。

```cpp
manager->GetIOSettings()->SetBoolProp(EXP_FBX_EMBEDDED, true);
int format = manager->GetIOPluginRegistry()->GetNativeWriterFormat();   // バイナリの FBX
exporter->Initialize("out.fbx", format, manager->GetIOSettings());
```

`false` ならメディアは埋め込まれず FBX は、メディアのファイルへの**相対パス**を持ちます。

読み込むとき埋め込まれたメディアは既定で、FBX と同じ場所の `<ファイル名>.fbm` というフォルダーに展開されます。たとえば `MyScene.fbx` なら `MyScene.fbm\` です。展開先を変えるには `FbxImporter::SetEmbeddingExtractionFolder` を使います。

埋め込まれていないメディアを探すときは、2 段階です。まず、書き出したアプリが記録した**絶対パス**を探します（`FbxFileTexture::SetFileName()` で設定された値）。そこになければ FBX が持つ**相対パス**を使います。制作者の PC の絶対パスはゲームを動かす PC にはないので、実際には相対パスやファイル名だけを使って探すことになります。

## パスワード

FBX のファイルはパスワードで保護できます。

```cpp
FbxIOSettings& io = *manager->GetIOSettings();
io.SetStringProp(IMP_FBX_PASSWORD, FbxString("secret"));      // 読み込みのパスワード
io.SetBoolProp(IMP_FBX_PASSWORD_ENABLE, true);

io.SetStringProp(EXP_FBX_PASSWORD, FbxString("secret"));      // 書き出しのパスワード
io.SetBoolProp(EXP_FBX_PASSWORD_ENABLE, true);
```

パスワードが必要なファイルをパスワードなしで読むと `Import` が `false` になり状態が `FbxStatus::ePasswordError` になります。そこで、パスワードを設定してやり直します。

## ファイル形式の拡張

独自のファイル形式を足したいときは SDK の I/O プラグインで拡張できます。公式のドキュメントに「Customizing file formats with FBX SDK I/O plug-ins」があり、このサイトでは扱いません。

## よくあるミス

??? failure "`Initialize` の失敗の理由を表示せず原因が分からない"
    `GetStatus().GetErrorString()` を必ずログに出します。パスの文字コード（UTF-8）も確かめます。

??? failure "ASCII の FBX にメディアを埋め込もうとする"
    埋め込みはバイナリだけです。

??? failure "ルート ノードにデータを付けて書き出し、読み直すと消えている"
    ルート ノードは書き出されません。子ノードに付けます。

??? failure "不要なスキンやシェイプも読んで、読み込みが重い"
    `IMP_FBX_LINK`・`IMP_FBX_SHAPE`・`IMP_FBX_ANIMATION` を使わないなら `false` にします。

## 関連ページ

- [FBX SDK（目次）](index.md)
- [FBX SDK の基本](quickstart.md)
- [FBX SDK のオブジェクトの仕組み](object-model.md)

## 参考資料

- Autodesk「Importing a scene」「Exporting a scene」「IO settings」「Referencing media」「Supported file formats」（FBX SDK 2020 ドキュメント）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-Developer-Help/files/importing_and_exporting_a_scene/FBX_Developer_Help_importing_and_exporting_a_scene_importing_a_scene_html.html>

上の 5 ページを読んで書きました。「Customizing file formats with FBX SDK I/O plug-ins」は読んでおらず、解説していません。`IMP_*` と `EXP_*` の全項目の一覧は確認できた範囲のみ載せています。コードの一部は公式の例をもとにしていますが、コンパイルしていません。
