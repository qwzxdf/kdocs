---
title: FBX SDK のオブジェクトの仕組み
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX SDK のオブジェクトの仕組み

FBX SDK のコードを読むと `new` も `delete` も出てこず `Create` と `Destroy` ばかりです。ノードの位置は `node->LclTranslation.Get()` とメンバー変数ではなくプロパティ経由で読みます。親子や材質の関係は `ConnectSrcObject` のような関数でつながります。これらはすべて FBX SDK 全体を貫く「オブジェクト モデル」の約束事です。ここを理解しておくと残りの API の読み方が一気に楽になります。

このページはマネージャーによるメモリの管理、オブジェクトの作成・名前・コピー・破棄、コレクション、プロパティ、接続、エラー処理、文字列の形式を公式のドキュメントに沿って説明します。

!!! tip "ポイント"
    オブジェクトは `FbxManager`（または `FbxScene`）を渡して `Create()` で作り `Destroy()` で壊します。`delete` は使いません。マネージャーを `Destroy()` すると残っているオブジェクトもまとめて消えます。FBX SDK はスレッドセーフであることを保証していません。メンバー変数の代わりに `FbxProperty` を使いオブジェクトどうしの関係は接続（ソースとデスティネーション）で表します。失敗した関数は `false` を返し `GetStatus()` に理由が入ります。

!!! info "このページを読む前に"
    - [FBX SDK の基本](quickstart.md)（最小の読み込み）

## マネージャーとメモリ

`FbxManager` は FBX SDK のオブジェクトを作り管理し、壊す係です。プログラムに 1 つあればよく、最初に作ります。

```cpp
FbxManager* manager = FbxManager::Create();                   // 最初に 1 つ作る
FbxScene* scene = FbxScene::Create(manager, "Scene Name");    // マネージャーを渡して作る

FbxNode* node = FbxNode::Create(scene, "node");               // シーンの要素は、シーンを渡して作る
FbxMesh* mesh = FbxMesh::Create(scene, "");                   // 名前は空でも構わない

mesh->Destroy();                                              // 個別に壊す
node->Destroy();
scene->Destroy();                                             // シーンと、その中のオブジェクトを壊す
manager->Destroy();                                           // 残りの全部を壊す
```

オブジェクトは各クラスの静的な `Create()` で作ります。第 1 引数にマネージャーかシーンを渡します。内部でマネージャーがメモリを確保します。確保の方法は `fbxalloc.h` の `FbxSetMallocHandler` などで差し替えられます（SDK のサンプル `ViewScene/main.cxx` に例があります）。

シーンの要素（メッシュ、ライト、アニメーション、キャラクターなど）は**マネージャーではなくシーンを渡して**作ります。そうすると、シーンを書き出すときに要素も一緒に書き出されシーンを壊したときにメモリも解放されます。`FbxNode` や `FbxNodeAttribute` をマネージャーだけで作ると、シーンを壊しても壊れません。明示的に `Destroy()` するかマネージャーを壊すまで残ります。

`Destroy()` はメモリを解放するだけでなく、そのオブジェクトの接続やプロパティ、関連するオブジェクトも更新します。

### 名前

`Create()` の文字列はオブジェクトの名前です。名前は一意でなくてよく空でも構いません。デバッグや出力の解釈に役立ちます。ノードの名前はファイル形式によっては重複が許されずそのときは `nodename_ncl1` のように書き換えられます。FBX の 6.1 までの版は重複を一切許しませんでした。

### スレッド

FBX SDK はスレッドセーフを保証していません。同じマネージャーから作ったオブジェクトに複数のスレッドからアクセスすると、クラッシュする可能性が高いと公式のドキュメントは書いています。ライブラリを複数のスレッドで使うときは、読み込みを 1 つのスレッドに集めます。

## FBX オブジェクト

FBX のオブジェクトは `FbxObject` かその派生クラスのインスタンスです。`GetFbxManager()` で作ったマネージャーを取り出せます。

シーン、アニメーション スタック、アニメーション レイヤーのような入れ物は、`FbxCollection` を継承しています。`AddMember`・`RemoveMember`・`GetMemberCount`・`GetMember`・`FindMember` でメンバーを管理します。`GetMemberCount()` と `GetMember()` は `FbxCriteria` で絞り込むこともできます。

オブジェクトのコピーは `Copy()` で行います。代入演算子は private で、使えません。コピー元とコピー先は同じクラスでなければなりません。

```cpp
FbxMesh* source = FbxMesh::Create(scene, "");
// source の制御点などを設定する
FbxMesh* target = FbxMesh::Create(scene, "");
target->Copy(source);                                         // プロパティと値が、コピーされる
```

コピーされるのはプロパティとその値です。**接続（親子関係など）はコピーされません**。必要ならコピーのあとで自分で設定します。

## プロパティ

`FbxProperty` はオブジェクトのデータを型付きで持つための仕組みです。たとえば、`FbxNode` のローカルな位置は `FbxDouble3` 型のプロパティです。メンバー変数の代わりにプロパティを使うことで、型付きのデータをあとから動的に足せます。

```cpp
FbxDouble3 t = node->LclTranslation.Get();                    // 読む
node->LclTranslation.Set(FbxDouble3(1.0, 2.0, 3.0));          // 書く

FbxProperty p = FbxProperty::Create(scene, DTDouble3, "Vector3Property");   // 独自のプロパティを足す
p.Set(FbxDouble3(1.1, 2.2, 3.3));
```

値はプロパティのデータ型に合っていなければなりません（`int` を `double` のところに渡すような、暗黙の変換は許されます）。名前は `GetName()` で得られ `FindProperty()` で名前から探せます。`FbxObject::GetFirstProperty()` と `GetNextProperty()` で全部を巡れます。プロパティはフラグ（`FbxPropertyFlags`）を持ちアニメーションできるか（`eAnimatable`）などもこれで表されます。

プロパティは階層を作れます。親のプロパティの下に子のプロパティを持てて、`GetParent`・`GetChild`・`GetSibling`・`Find` でたどれます。`FbxIOSettings` がこの階層でできています。

ユーザー データを足す用途にも使えます。たとえば、ゲーム用のメタデータをツールで付けておく、といった使い方です。SDK のサンプルの `UserProperties` と `ExportScene05` に例があります。

## 接続

オブジェクトとプロパティどうしの関係は、**接続**で表されます。接続はソースとデスティネーションの階層を作ります。API に `Connection` というクラスはなく、`FbxObject::GetSrcObject()` や `ConnectSrcObject()` といった関数で操作します。

接続は 3 種類あります。オブジェクトとプロパティの接続ではプロパティがオブジェクトのソースです。オブジェクトとオブジェクトの接続は親子関係で、子がソース、親がデスティネーションです。プロパティとプロパティの接続も同様の階層です。

```cpp
FbxNode* parent = scene->GetRootNode();
FbxNode* child = FbxNode::Create(scene, "child");
parent->AddChild(child);                                      // child は parent のソース、parent は child のデスティネーション
```

`AddChild` を呼ぶとこの接続が作られます。ノードにノード属性を付ける `SetNodeAttribute` も接続です。マテリアルはノードのソースとして接続されます。1 つのノードに多数のマテリアルが付けられて、1 つのマテリアルを多数のノードで共有できます。

接続は型で絞って数え上げられます。

```cpp
for (int i = 0; i < scene->GetSrcObjectCount<FbxMesh>(); ++i) {
  FbxMesh* mesh = scene->GetSrcObject<FbxMesh>(i);            // シーンの中のメッシュを、全部巡る
}
```

シーンを統合する（2 つのシーンを入れ替える）ときもノードの接続を直接つなぎ替えます（公式の「Merging two scenes」の例）。ただし、公式のページのコードには増分の抜け（`c` に `++` がない）などの誤りが、そのまま載っているのでそのまま写しません。

## エラー処理

多くの関数は失敗しうる関数です。失敗すると関数は `false` を返し、`GetStatus().GetErrorString()` に理由が `GetStatus().GetCode()` に種類（`FbxStatus` の列挙）が入ります。

```cpp
bool LoadScene(FbxManager* manager, FbxScene* scene, const char* path) {
  FbxImporter* importer = FbxImporter::Create(manager, "");
  if (!importer->Initialize(path, -1, manager->GetIOSettings())) {
    std::println("初期化に失敗: {}", importer->GetStatus().GetErrorString());
    if (importer->GetStatus().GetCode() == FbxStatus::eInvalidFileVersion) {
      // FBX のファイルの版が、この SDK より新しい（または古い）
    }
    importer->Destroy();
    return false;
  }
  bool ok = importer->Import(scene);
  if (!ok && importer->GetStatus().GetCode() == FbxStatus::ePasswordError) {
    // パスワードで保護されたファイル。パスワードを設定して、Import をやり直す（導入と読み込みのページ）
  }
  importer->Destroy();
  return ok;
}
```

`Import` が成功しても状態が `eSuccess` でないことがあります。このとき、ファイルは読めたもののエラーを含んでいて、シーンが不完全かもしれません。`GetStatus().GetErrorStringHistory()` でこれまでのエラーの履歴が取れます（公式のサンプル `Common/Common.cxx` のやり方）。

## 文字列

FBX SDK は内部の文字列を UTF-8 で持っています。OS の API を呼ぶときは必要な形に変換します。ASCII 以外の文字を含む `char` の文字列を渡すときは、**UTF-8 に変換してから**渡します。Windows 用に `fbxstring.h` に変換関数が 4 つあります。

```cpp
FbxWCToAnsi(wide, ansi);      // wchar_t から ANSI へ
FbxAnsiToWC(ansi, wide);      // ANSI から wchar_t へ
FbxAnsiToUTF8(ansi, utf8);    // ANSI から UTF-8 へ
FbxUTF8ToAnsi(utf8, ansi);    // UTF-8 から ANSI へ
```

日本語のパスを `Initialize` に渡すときは UTF-8 に直します。戻りのポインタの解放の責任はヘッダーで確かめてください。

## よくあるミス

??? failure "FBX SDK のオブジェクトを `delete` で解放する"
    SDK の内部のメモリ管理と衝突します。`Destroy()` を使います。

??? failure "ノードをシーンではなくマネージャーだけで作って、シーンを壊してもメモリが残る"
    `FbxNode::Create(scene, ...)` のようにシーンを渡します。

??? failure "複数のスレッドから、同じマネージャーのオブジェクトを触って、クラッシュする"
    SDK はスレッドセーフを保証していません。1 つのスレッドに集めます。

??? failure "`Copy()` したのに、親子の関係が付いていない"
    コピーされるのはプロパティと値だけです。接続は自分で設定します。

## 関連ページ

- [FBX SDK（目次）](index.md)
- [FBX SDK の基本](quickstart.md)
- [FBX SDK のファイルの入出力](import-export.md)
- [FBX SDK のシーンとノード](scene-graph.md)

## 参考資料

- Autodesk「FBX SDK object model」「Managing memory with the FBX SDK manager」「FBX objects」「FBX properties」「Connections」「Error handling」「Supported string formats」（FBX SDK 2020 ドキュメント）: <https://help.autodesk.com/cloudhelp/2020/ENU/FBX-Developer-Help/files/FBX_Developer_Help_fbx_sdk_object_model_html.html>

上の 7 ページを読んで書きました。「Customizing the FBX SDK」のページは読んでおらず、解説していません。`FbxStatus` の全部のコードの一覧も確認していません。コードの一部は公式の例をもとにしていますが、コンパイルしていません。
