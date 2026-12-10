---
title: 3D モデルの読み込みライブラリの選び方
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# 3D モデルの読み込みライブラリの選び方

3D モデルの**ファイル形式**とそれを読み込むライブラリは、種類が多いのでどれを選ぶかで、迷います。このページは主な形式（glTF・FBX・OBJ）の違いとライブラリ（tinygltf・fastgltf・ufbx・FBX SDK・Assimp）の選び方をまとめます。

!!! tip "ポイント"
    - <strong>ゲームの実行時に読む形式は、glTF が第一候補</strong>（<strong>公開仕様・軽い・PBR 対応</strong>）。
    - 制作データ（ツールの出力）は、FBX が多い。ufbx で読むのが手軽（FBX SDK は、導入・ライセンスが重い）。
    - 本番はビルド時にゲーム専用のバイナリに変換（ベイク）。読み込みライブラリは変換ツールの中だけに置くのが理想。
    - 学習・小規模なら tinygltf。大量・高速なら fastgltf。信頼できないファイルを読むなら検証の強さも見る。
    - 多くの形式を 1 つの API で読みたいなら Assimp（重い）。

!!! info "このページを読む前に"
    - [libs/index.md](index.md)（このセクション全体の地図と読む順番）
    - [外部ライブラリの入れ方](../vs/libraries.md)（外部ライブラリの入れ方（vcpkg））

## 形式の比べ

形式の選び方は「**誰が作って、どこで使うか**」で決まります。制作ツール（Blender や Maya）から出てくる形式とゲームが実行時に読む形式は、別のものにするのが普通です。制作用は情報が多くて柔軟ですが重く、実行用は軽くて読みやすいことが求められるからです。以下で 4 つの形式の特徴を比べます。

| 形式 | 作った所 | 特徴 | 向く用途 |
| --- | --- | --- | --- |
| glTF / glb | Khronos | 公開仕様・軽量・PBR 標準・ボーン・アニメ | ゲーム・Web の、実行時 |
| FBX | Autodesk | 制作ツールの標準・アニメに強い・仕様は非公開・複雑 | 制作パイプラインの入口 |
| OBJ | Wavefront | 単純なテキスト・メッシュと簡単なマテリアルのみ（ボーン・アニメなし） | 学習・簡単な静的モデル |
| 独自形式 | 自作 | そのまま読める・最速 | 製品版（ビルド時に変換） |

（glTF の詳細は [glTF の構造](tinygltf/structure.md)、FBX は [FBX と ufbx の基本](ufbx/quickstart.md)）

## ライブラリの比べ

形式が決まったら読み込むライブラリを選びます。判断軸は**導入の簡単さ・読み込みの速さ・ライセンス**の 3 つです。学習なら導入が簡単なもの大量のモデルを扱うなら速いもの商用で使うならライセンスを最優先で見ます。

| ライブラリ | 形式 | 導入 | 速さ | ライセンス | 特徴 |
| --- | --- | --- | --- | --- | --- |
| [tinygltf](tinygltf/index.md) | glTF | ヘッダのみ・簡単 | 普通 | MIT | 読み書きできる。構造が分かりやすい。学習向き |
| [fastgltf](fastgltf/index.md) | glTF | vcpkg・CMake | 速い | MIT | simdjson。型が厳密。大きなアセット向き |
| [ufbx](ufbx/index.md) | FBX | 2 ファイル・簡単 | 速い | MIT / PD | 読み込みのみ。依存なし |
| [FBX SDK](fbxsdk/index.md) | FBX | 手動・重い | 普通 | Autodesk の条件 | 公式。書き出し・全機能。ツール向き |
| Assimp | 多数（FBX・glTF・OBJ ...） | vcpkg | 普通〜遅い | BSD | 万能だが重い。変換の品質は形式ごとに差 |
| tinyobjloader | OBJ | ヘッダのみ | 普通 | MIT | OBJ 専用の、軽い読み込み |

## 選び方

<div class="anim" data-type="graph" data-label="3D モデルの読み込み：何を読むかで、選ぶライブラリが決まる">
n q 何を読む？ 0 1 hit
---
n q 何を読む？ 0 1
n g glTF 1 0 new
n f FBX 1 1 new
n o OBJ 1 2 new
l q g hit
l q f hit
l q o hit
---
n g glTF 1 0
n f FBX 1 1
n o OBJ 1 2
n tg 学習・小規模_tinygltf 2 -0.3 new
n fg 速さ重視_fastgltf 2 0.4 new
n uf 手軽_ufbx 2 1 new
n sdk 公式の機能_FBX_SDK 2 1.8 new
n ob tinyobjloader 2 2 new
l g tg hit
l g fg hit
l f uf hit
l f sdk hit
l o ob hit
</div>

- <strong>ゲームの実行時にモデルを読む（新規）</strong>: glTF ＋ tinygltf / fastgltf
- ロードをとにかく速くしたい・大量のモデル: fastgltf、または独自形式にビルド時変換
- 制作側から FBX を受け取る（実行時に読む）: ufbx
- FBX の書き出し・全機能（ツール）: FBX SDK（ライセンスを確認）
- 多様な形式を 1 つの API で: Assimp（ツール・プロトタイプ）
- 学習・まず動かす: tinygltf（簡単）。OBJ なら tinyobjloader
- 製品版: ビルド時に独自のバイナリへ変換（[ベイク](../optimize/baking.md)）

## 製品版の定番の構成

**ゲームの実行ファイルに FBX の読み込みを入れない**構成がよく使われます。

<svg class="fig flow" viewBox="0 0 1034 112" role="img" aria-label="アセット パイプライン：制作データを、ビルド時に、ゲーム専用の形式に変換する"><defs><marker id="fl43356" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">アセット パイプライン：制作データをビルド時にゲーム専用の形式に変換する</text><line x1="231.0" y1="64.0" x2="289.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl43356)"/><text x="260.0" y="58.0" text-anchor="middle" style="font-size:12px">ビルド時</text><line x1="569.0" y1="64.0" x2="627.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl43356)"/><text x="598.0" y="58.0" text-anchor="middle" style="font-size:12px">出力</text><line x1="785.0" y1="64.0" x2="843.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl43356)"/><text x="814.0" y="58.0" text-anchor="middle" style="font-size:12px">そのまま読む</text><rect x="28.0" y="44.0" width="200" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="128.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">制作データ （FBX・glTF）</text><circle cx="30.0" cy="46.0" r="10" fill="#4c8bf5"/><text x="30.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="292.0" y="44.0" width="274" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="429.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">変換ツール （ufbx・tinygltf など）</text><circle cx="294.0" cy="46.0" r="10" fill="#2ea043"/><text x="294.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="630.0" y="44.0" width="152" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="706.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ゲーム専用バイナリ</text><circle cx="632.0" cy="46.0" r="10" fill="#2ea043"/><text x="632.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="846.0" y="44.0" width="160" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="926.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ゲーム （読むだけ）</text><circle cx="848.0" cy="46.0" r="10" fill="#e5a828"/><text x="848.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text></svg>

| 利点 | 説明 |
| --- | --- |
| ロードが最速 | 解析なし・そのまま読める（[シリアライズでロードを速く](../optimize/serialization-speed.md)） |
| 実行ファイルが軽い | FBX SDK・ufbx をゲームに含めない |
| ライセンスの問題を避けられる | FBX SDK は、ツールだけ |
| 形式の違いを吸収 | 入力が FBX でも glTF でも出力は同じ |

（[ベイク](../optimize/baking.md)、[メッシュとテクスチャ](../3d/mesh-textures.md)）

## glTF ライブラリを詳しく比べる {#gltf-libs}

glTF を読むライブラリは tinygltf と fastgltf のほかに、C の単一ヘッダーの cgltf があります。公式のドキュメントが比べている観点をそのまま並べます（fastgltf の概要ページと tinygltf の README に基づく）。

| 観点 | tinygltf v2.9 | tinygltf v3 | fastgltf 1.0 | cgltf |
| --- | --- | --- | --- | --- |
| 言語 | C++11 | C11 | C++20 | C |
| JSON | nlohmann（既定） | 自前（純 C） | simdjson | 自前 |
| 画像のデコード | stb_image | 任意（stb_image） | しない | しない |
| 書き出し | できる | できる | できる（`Exporter`） | 限定的 |
| アクセサーの補助 | なし（スパースも自分で） | 要素サイズとストライドの関数のみ | あり（スパース・行列対応） | あり（スパースは一部の関数のみ） |
| Draco の展開 | 任意（`TINYGLTF_ENABLE_DRACO`） | 実装に Draco の処理が見つからない | しない | しない |
| 型の安全 | `-1` と `int` | POD の C 構造体 | `optional`・`variant` | ポインター |

（tinygltf v2.9 と fastgltf の列は fastgltf の概要ページの比較表と tinygltf のヘッダーで確かめました。tinygltf v3 の列は `tiny_gltf_v3.h` の宣言を読んで埋めました。cgltf の列は fastgltf の概要ページの記述に基づき cgltf の中身は読んでいません）

違いが効く場面を場面ごとに考えます。

学習や小さなツールなら tinygltf の v2.9 系が、手軽です。ヘッダーを置いて `LoadASCIIFromFile` を呼べば、`Model` が得られ画像もデコードされます。[読み込み API](tinygltf/loading.md) と[データの取り出し方](tinygltf/reading.md)で、一通りの使い方が分かります。

ロード時間が問題になるなら fastgltf です。fastgltf の公式の測定では base64 を多く含むファイルで（RapidJSON を使う）tinygltf の約 24.6 倍、JSON が大きなシーンで 1.4 倍でした。条件によって差が大きく変わるので自分のアセットで測ります。画像のデコードは自分で行うので `stb_image` などを使いデコードを別スレッドに回します。`Parser` はスレッドごとに 1 つ持ちます（[fastgltf](fastgltf/index.md)）。

信頼できないファイル（ユーザーが持ち込む MOD、ネットから取得したモデル）を読むなら検証の強さが大事です。tinygltf v3 は範囲外のインデックスを既定で拒否し、ファズ テストを持ちます。fastgltf は `validate` と `validateAccessorBounds` で追加の検証をかけられます。tinygltf v3 のヘッダーは外部ファイルを読むとき `..` や絶対パスを含む URI を拒否するもののフォルダーへの閉じ込めまではしないと注意書きしています。攻撃者が作れるファイルを読むときは `tg3_fs_callbacks` で読めるフォルダーを自分で制限します。さらに、読み込みを別プロセスやサンドボックスに隔離する方法もあります（これはこのサイトの提案で、tinygltf の README は WASM のブラウザー デモのビルドを載せているだけです）。

## 読み込みの流れを設計する {#pipeline}

どのライブラリでもゲームに組み込むときの流れは、同じ 4 段階です。

1. ファイルを読み込みます。ライブラリの `Model` か `Asset` ができます。エラーは必ず確認します（tinygltf は `err` と `warn`、fastgltf は `Expected`）。
2. 必須の拡張を確認します。対応していない圧縮拡張（Draco・meshopt・KTX2）が必須になっていたら、ここで止めます。
3. ゲーム用の形に変換します。1 プリミティブを 1 回の描画の単位として、頂点配列・インデックス配列・マテリアルの値・テクスチャの参照を取り出します（[tinygltf](tinygltf/reading.md) と [fastgltf](fastgltf/reading.md) のページ）。このとき座標系の変換（左手系、巻き順、UV）を一括でかけます。
4. ライブラリのデータを捨てます。`Model` や `Asset` は変換後にすぐ解放して、メモリを空けます。

この流れを実行時ではなくビルド時のツールで行うのが、製品版の定番です。ツールが自前のバイナリ形式に変換して、ゲームはそれを読むだけにします。そうすれば実行ファイルに glTF のライブラリを入れる必要もなく、ロード時間も最短になります（[ベイク](../optimize/baking.md)）。

## ロード時間を縮める方法 {#load-time}

読み込みを速くする方法を効果の大きい順に考えます。まず、ビルド時に独自形式へ変換して、解析そのものをなくすのが最も効きます。次に、画像のデコードを並列にします。大きなモデルのロード時間は JSON の解析より画像のデコードとバッファの読み込みが支配的なことが多いからです。fastgltf の `LoadExternalImages` を使わず `sources::URI` のまま受け取って、自分のスレッド プールで読む方法が使えます。

テクスチャは PNG や JPEG のままではなく、GPU が直接使える圧縮形式（BC7 など）にビルド時に変換しておくとデコードが不要になります。glTF の `KHR_texture_basisu`（KTX2）はこの用途の拡張ですが、展開には別のライブラリが必要です。

最後に、必要な範囲だけ読む方法があります。fastgltf は `Category` で読み込むカテゴリを絞れます（[オプションと拡張](fastgltf/options.md#category)）。

## 読み込みの失敗を扱う {#failure}

アセットの読み込みはゲームの中でも失敗しやすい処理です。失敗したときにゲームを落とさず代わりのモデル（目立つ色の立方体など）を表示して、ログに理由を残すのが実用的です。tinygltf は `err` の文字列に fastgltf は、`Error` の値に理由が入ります（[fastgltf のエラー処理](fastgltf/errors.md)）。どちらでも「どのファイルがなぜ失敗したか」をログに出します。

## 共通の注意

- **座標系・単位**: 形式ごとに違う。読み込み時に右手系・Y 上・メートルにそろえルートに X 反転の行列を掛けて左手系にする（[座標系](../gamemath/coordinate-systems.md)）
- UV の原点: glTF は左上（DirectX と同じ）、FBX・OBJ は左下（`v = 1 - v`）
- 巻き順: どれも反時計回りが表。このサイトは時計回りが表なので、左手系へ変換するときインデックスを入れ替える
- 色空間: ベースカラーは sRGB、法線・メタリック・ラフネスはリニア（[PBR](../3d/pbr.md)）
- ボーンの重みの数: glTF は `JOINTS_1` / `WEIGHTS_1` で 5 本以上も持てるが、GPU スキニングでは頂点あたり 4 本に絞るのが一般的。絞ったら重みの合計を 1 に直す
- テクスチャのパス: 相対パスにして、ゲームのフォルダーで探す
- 読み込み後の解放: ライブラリのデータは、ゲーム用にコピーして解放

## 参考資料

- glTF 2.0 Specification（Khronos Group）: <https://github.com/KhronosGroup/glTF/tree/main/specification/2.0>。アクセサーの型とアライメント、頂点属性、ノードの変換、アニメーション、マテリアルの alphaMode、GLB の構造（Binary glTF Layout）、拡張の宣言を読みました。Properties Reference（各プロパティの一覧）と BRDF の付録は、細かい所まで読んでいません。
- fastgltf のドキュメントの概要ページ（`docs/overview.rst`）: ライブラリの機能比較と測定結果。
- tinygltf の README と `tiny_gltf_v3.h`、`attic/tiny_gltf.h`（v2.9 系）: 比較表の確認に使いました。

## 関連ページ

- [外部ライブラリ（目次）](index.md)
- [tinygltf](tinygltf/index.md)
- [fastgltf](fastgltf/index.md)
- [tinygltf の読み込み API](tinygltf/loading.md)
- [fastgltf のオプションと拡張](fastgltf/options.md)
- [ufbx](ufbx/index.md)
- [FBX SDK](fbxsdk/index.md)
- [ベイク（事前計算）](../optimize/baking.md)
- [メッシュとテクスチャ](../3d/mesh-textures.md)
