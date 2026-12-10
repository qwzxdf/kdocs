---
title: fastgltf のオプションと拡張
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# fastgltf のオプションと拡張

fastgltf は「頼んだことしかしない」ライブラリです。外部の `.bin` を読むかノードの行列を分解するか使える拡張はどれかといったことは、すべて呼び出し側が決めます。このページでは解析のオプション（`Options`）、読み込む範囲（`Category`）、拡張（`Extensions`）、読み込んだ結果の持ち方（`DataSource`）、ビルド時の設定（CMake のオプション）、バッファのメモリを差し替える仕組み変更履歴を順に説明します。

!!! tip "ポイント"
    - `LoadExternalBuffers` と `LoadExternalImages` は独立している。片方を指定してももう片方は読まれない。
    - 読み込むのは「バイト列」まで。画像のデコードとリモート URI のダウンロードはしない。
    - 結果の持ち方は `DataSource`（`std::variant`）。`Array` と決めつけず全部の型を扱う。
    - 必須の拡張は `Parser` に教える。教えないと `MissingExtensions` で読めない。
    - 不要なカテゴリは `Category` で読み飛ばせる。

!!! info "このページを読む前に"
    - [特徴と最小の読み込み](quickstart.md)（`Parser` と `loadGltf` の基本）

## Options {#options}

`Options` は `std::uint64_t` のビットフラグで、`|` で組み合わせて `loadGltf` の第 3 引数に渡します。何も渡さなければ `Options::None` で JSON を解析するだけです。

### LoadExternalBuffers {#load-external-buffers}

バッファの `uri` がローカルのファイルを指しているときそのファイルを読んでメモリに載せます。相対パスは `loadGltf` に渡した `directory` から解決します。ファイルが見つからないと読み込みを後回しにせずその場で `Error::MissingExternalFile` で失敗します。http や https のようなリモートの URI は、このオプションでも読みません。`sources::URI` のまま残るのでダウンロードはアプリケーション側の仕事です。

指定しなければローカルのファイルも `sources::URI` のままです。この「あとで読む」使い方は非同期ロードやストリーミングで役に立ちます。解析は速く終えて `.bin` の読み込みは別スレッドに回せるからです。

### LoadExternalImages {#load-external-images}

画像の `uri` がローカルのファイルを指しているときそのファイルの内容を読みます。読むのは符号化されたバイト列（PNG や JPEG のファイルの中身そのもの）で、ピクセルへのデコードはしません。デコードは `stb_image` などで自分で行います。

注意点が 1 つあります。画像が `bufferView` を参照している場合（GLB に埋め込まれた画像）は、このオプションの有無にかかわらず `sources::BufferView` になります。このオプションでは取り出されません。その画像の実体は参照先のバッファにありそのバッファが外部ファイルなら `LoadExternalBuffers` が効きます。

### DecomposeNodeMatrices {#decompose}

glTF のノードは位置・回転・拡大の 3 つ（TRS）か 4×4 の行列のどちらかで変換を持ちます。`Node::transform` は `std::variant<TRS, math::nmat4x4>` で行列のときは行列のままです。このオプションを付けると行列で書かれたノードを TRS に分解して持ちます。アニメーションで TRS を直接さわりたいとき行列だと困るので役に立ちます。

分解はスキュー（せん断）や透視を含まない行列だけが対象で、クォータニオンの取り出しは簡易な方法です。公式は精度の損失を抑えるために内部で `double` を使うと書いています。

### GenerateMeshIndices {#generate-indices}

`indices` のないプリミティブに連番のインデックスを作ります。インデックスのあるなしで場合分けしたくないときの互換のための機能です。同じ頂点を重複排除することはしません。インデックスなしの三角形は 3 頂点ごとに 1 枚になるので、連番になるだけです。

### AllowDouble {#allow-double}

アクセサーの `componentType` に 5130（`GL_DOUBLE`）を許します。glTF の仕様は `double` を認めていないので、既定では拒否されます。公式は代わりに `KHR_accessor_float64` 拡張を使うことを勧めています。

### LoadGLBBuffers {#load-glb-buffers}

古いオプションです。GLB の埋め込みバッファを CPU のメモリに読む機能でしたが、今は既定の動きになったため `[[deprecated]]` です。新しいコードでは書きません。

## Category {#category}

`loadGltf` の第 4 引数は `Category` のビットフラグで、読み込むカテゴリを絞れます。既定は `Category::All` です。

カテゴリは `Buffers`・`BufferViews`・`Accessors`・`Images`・`Samplers`・`Textures`・`Animations`・`Cameras`・`Materials`・`Meshes`・`Skins`・`Nodes`・`Scenes`・`Asset`、そして物理拡張用の `Shapes`・`PhysicsMaterials`・`CollisionFilters`・`PhysicsJoints` の 18 種類です。まとめて指定するための `OnlyRenderable`（描画に必要なものだけ）と `OnlyAnimations`（アニメーションに必要なものだけ）もあります。

使いどころはたとえばアニメーションだけを別のファイルから読む場合です。`Category::OnlyAnimations` を渡せばメッシュやマテリアルの解析を省けます。

カテゴリは、1 つだけ指定しても、それが参照するカテゴリが自動で足されます。`Parser::fillCategories`（`src/parser.cpp`）が `Category::All` 以外のときに、次の順で足します。

- `Scenes` を含むと `Nodes` が足されます。
- `Nodes` を含むと `Cameras`・`Meshes`・`Skins` が足されます。
- `Skins` を含むと `Accessors` と、`Nodes`・`Cameras`・`Meshes`・`Skins` が足されます（スキンはノードを参照し、ノードもスキンを参照するので、循環を避けるために、まとめて足します）。
- `Meshes` を含むと `Accessors` と `Materials` が足されます。
- `Materials` を含むと `Textures` が足されます。
- `Animations` を含むと `Accessors` が足されます。
- `Textures` を含むと `Images` と `Samplers` が足されます。
- `Images` か `Accessors` を含むと `BufferViews` が足され、`BufferViews` を含むと `Buffers` が足されます。

たとえば `Category::Meshes` だけを指定すると、実際には `Meshes`・`Accessors`・`Materials`・`Textures`・`Images`・`Samplers`・`BufferViews`・`Buffers` が読まれます。逆に、`Animations` だけを指定してもノードは読まれないので、アニメーションの対象のノードの番号は分かっても、ノードの名前や階層は `Asset` に入りません。`OnlyAnimations` が `Animations | Accessors | BufferViews | Buffers` で定義されているのは、この理由からです。`OnlyRenderable` は `All` から `Animations`・`Skins`・物理拡張の 4 つ（`Shapes`・`PhysicsMaterials`・`CollisionFilters`・`PhysicsJoints`）を引いたものです。ただし、`Nodes` を指定すると上の規則で `Skins` が足され、`Skins` が足されるとスキンも読まれます。実際に何が読まれたかは `Asset::availableCategories` で確かめられます。

```cpp
// アニメーションだけを読む例（ノードなどの依存が含まれるかは確かめていない）。
auto asset = parser.loadGltf(data.get(), directory, fastgltf::Options::None,
                             fastgltf::Category::OnlyAnimations);
```

## Extensions {#extensions}

`Parser` を作るときに渡す `Extensions` は解析に使ってよい拡張のビットフラグです。fastgltf が名前を持っている拡張は次のとおりです（公式の `parser.hpp` による）。

テクスチャ関連は `KHR_texture_transform`・`KHR_texture_basisu`・`EXT_texture_webp`・`EXT_texture_avif`・`MSFT_texture_dds` です。頂点とメッシュ関連は `KHR_mesh_quantization`・`EXT_meshopt_compression`・`KHR_meshopt_compression`・`KHR_draco_mesh_compression`・`EXT_mesh_gpu_instancing`・`KHR_accessor_float64`・`KHR_accessor_float16` が対応します。ライトは `KHR_lights_punctual` です。マテリアルは `KHR_materials_` の `specular`・`ior`・`iridescence`・`volume`・`transmission`・`clearcoat`・`emissive_strength`・`sheen`・`unlit`・`anisotropy`・`dispersion`・`variants`・`diffuse_transmission`・`retroreflection` と `KHR_materials_pbrSpecularGlossiness`、そして Microsoft のパッキング拡張 `MSFT_packing_normalRoughnessMetallic` と `MSFT_packing_occlusionRoughnessMetallic` です。

ノードの扱いは `KHR_node_visibility`・`KHR_node_selectability`・`KHR_node_hoverability`、物理は `KHR_implicit_shapes` と `KHR_physics_rigid_bodies`（1.0 から常に有効）、そのほかに `GODOT_single_root` と `KHR_gaussian_splatting` があります。

```cpp
// PBR の拡張を一通り使う例。
fastgltf::Parser parser(fastgltf::Extensions::KHR_materials_emissive_strength |
                        fastgltf::Extensions::KHR_materials_clearcoat |
                        fastgltf::Extensions::KHR_materials_transmission |
                        fastgltf::Extensions::KHR_materials_volume |
                        fastgltf::Extensions::KHR_texture_basisu);
```

ここで大事なのは拡張の有無で結果が 2 通りに分かれることです。必須（`extensionsRequired`）の拡張を `Parser` に教えないと `Error::MissingExtensions` で読み込み自体が失敗します。fastgltf が対応していない必須拡張なら `Error::UnknownRequiredExtension` です。任意（`extensionsUsed` だけ）の拡張を教えないと読み込みは成功しますが、その拡張のデータは `Asset` に入りません。

画像・メッシュの圧縮拡張には注意が要ります。`KHR_draco_mesh_compression` はデータの場所を表現するだけで、展開はしません（Draco のライブラリが別に必要です）。`EXT_meshopt_compression` と `KHR_meshopt_compression` は元データの代わりに `sources::Fallback` のバッファを作ることがあります。このバッファはデータを持ちません。`KHR_texture_basisu` は KTX2 画像への参照を返すだけで、展開は自分で行います。

名前の文字列が欲しいときは `stringifyExtension`（最初に立っているビットの名前）と `stringifyExtensionBits`（立っているビットの名前の一覧）が使えます。

## DataSource {#data-source}

`Buffer::data` と `Image::data` は `DataSource` という `std::variant` です。どの型が入るかはファイルの書き方とオプションで決まります。

`std::monostate` は中身がない状態です。`sources::URI` はファイルの場所で `uri`（`fastgltf::URI`）、`fileByteOffset`、`mimeType` を持ちます。`LoadExternalBuffers`（`LoadExternalImages`）を指定しないときのローカルのファイルとリモートの URI がここに入ります。`sources::Array` は `bytes`（`static_vector<std::byte>`）で base64 の埋め込み GLB のバイナリ チャンク、そして読み込みを指定した外部ファイルがここに入ります。

`sources::BufferView` は画像専用です。`bufferViewIndex` と `mimeType` を持ち GLB に埋め込まれた画像がここに入ります。`sources::ByteView` は自分のメモリを指す `std::span<const std::byte>` で、データはコピーされません。呼び出し側が寿命を保証します。`sources::Vector` は `std::vector<std::byte>` で書き出し用に使われます。`sources::CustomBuffer` はバッファの確保をコールバックに任せたときの結果で、`id` を持ちます。`sources::Fallback` はメンバーのない空の型で、meshopt の圧縮で元データのない場所を表します。

まとめると `std::visit` で全部の型に備えるのが安全です。`Array` だけを想定して `std::get` すると、`URI` や `BufferView` に当たったときに `std::bad_variant_access` で落ちます。

```cpp
std::visit(fastgltf::visitor{
    [&](const fastgltf::sources::Array& a) { Upload(a.bytes.data(), a.bytes.size()); },
    [&](const fastgltf::sources::Vector& v) { Upload(v.bytes.data(), v.bytes.size()); },
    [&](const fastgltf::sources::ByteView& v) { Upload(v.bytes.data(), v.bytes.size()); },
    [&](const fastgltf::sources::URI& u) { /* 自分で読む（リモートならダウンロード） */ },
    [&](const fastgltf::sources::CustomBuffer& c) { /* 自分のメモリ。id で引く */ },
    [&](const auto&) { /* monostate・Fallback・BufferView は、ここでは扱えない */ },
}, buffer.data);
```

## バッファのメモリを差し替える {#buffer-callback}

`Parser::setBufferAllocationCallback(mapCallback, unmapCallback)` は大きなバッファのメモリを fastgltf ではなく自分で確保するための仕組みです。たとえば、GPU に直接マップしたメモリに `.bin` を読み込めば、いったん CPU のメモリに読んでから GPU へコピーする手間を省けます。`mapCallback` は必須で `unmapCallback` は省略できます。両方に `nullptr` を渡すと設定を解除できます。結果のデータは `sources::CustomBuffer` になります。公式のヘッダーはこれを上級者向けの機能と説明しています。

コールバックの型は `parser.hpp` に次のとおり宣言されています。

```cpp
// 確保したメモリの先頭と、そのバッファを区別する番号（CustomBufferId）を返す。
struct BufferInfo { void* mappedMemory; CustomBufferId customId; };

// bufferSize バイトのメモリを用意して返す。読み込みの直前に呼ばれる。
using BufferMapCallback = BufferInfo(std::uint64_t bufferSize, void* userPointer);
// 読み込みが終わったら呼ばれる。GPU バッファなら、ここで Unmap する。
using BufferUnmapCallback = void(BufferInfo* bufferInfo, void* userPointer);
```

`userPointer` は `setUserPointer` で渡した値です。`customId` は、あとで `sources::CustomBuffer` から、どのバッファかを引くための番号です。

コールバックの引数の詳しい型（バッファの情報を表す構造体など）は、読めていません。使うときは使っている版の `parser.hpp` を確認してください。

## CMake のオプション {#cmake-options}

公式の `Options` のページによると、CMake のオプションはそれぞれコンパイル時のマクロに対応します。CMake を使わないビルドではマクロを `0` か `1` で直接定義します。自分のソースで `#define` するとコンパイルやリンクが壊れることがあるので、ビルド設定で渡します。

`FASTGLTF_USE_64BIT_FLOAT` は glTF の仕様で `num` と呼ぶ型に `float` ではなく `double` を使います。`FASTGLTF_ENABLE_CPP_MODULES` は対応するコンパイラーがあれば `fastgltf::module` ターゲットを出します。`FASTGLTF_USE_STD_MODULE` はモジュール版が `std` モジュールを使うようにしますが、CMake 3.30 以降の実験的な機能で、問題が出るかもしれません。`FASTGLTF_ENABLE_TESTS` と `FASTGLTF_ENABLE_EXAMPLES` はテスト（ベンチマークを含む）とサンプルのターゲットで、先に `fetch_test_deps.py` で依存を取得します。`FASTGLTF_ENABLE_DOCS` は Doxygen・Sphinx・breathe が要るドキュメントです。`FASTGLTF_ENABLE_GLTF_RS` は Rust 製の gltf-rs と比べるベンチマークです。

1.0 では `FASTGLTF_DOWNLOAD_SIMDJSON` と `FASTGLTF_DOWNLOAD_SIMDUTF` が足され `FASTGLTF_COMPILE_AS_CPP20` は消えました。

## 変更履歴 {#changelog}

使っている版を決めるときに役立つよう公式の変更履歴から、API に関わるものを挙げます。

1.0.0 は大きな更新です。C++17 から C++20 になりました。`Expected` がタグ付き union になり構造化束縛が使えなくなりました。`AssetInfo::gltfVersion` は `version` に変わり型は `Version` です。`Optional` は `optional` に `OptionalWithFlagValue` は `flagged_optional` に改名されました。ポリモーフィック アロケーターと独自のメモリ プールは削除され `Primitive::findAttribute` は `std::vector` のイテレーターを返します。base64 のコールバックは消え `base64::decode` が `Expected` を返し、simdutf に依存するようになりました。`core.hpp` は `parser.hpp` と `exporter.hpp` に分かれました。検証も厳しくなりルートの JSON オブジェクトの重複、プリミティブのないメッシュ、有限でないノード変換、未知の列挙値を拒否します。

1.0.1 では数学ライブラリの修正が入りました（`quat::operator/` の修正、行列とベクトルの積が正しい長さを返すなど）。0.9.1 は `invert` を `inverse` に改名し、`KHR_node_*` と `KHR_meshopt_compression` を足しました。0.9.0 は `KHR_draco_mesh_compression` と `KHR_physics_rigid_bodies` の対応が入りました。

## 関連ページ

- [fastgltf（目次）](index.md)
- [特徴と最小の読み込み](quickstart.md)
- [アクセサー ツール](tools.md)
- [ガイド（extras・書き出し・Android）](guides.md)
- [エラー](errors.md)

## 参考資料

- fastgltf 公式ドキュメントの Options、API、Changelog ページ: <https://fastgltf.readthedocs.io/>
- リポジトリの `include/fastgltf/parser.hpp`（`Options`、`Extensions`、`Parser`）と `types.hpp`（`Category`、`sources`）
- 読んでいない範囲: `ExportOptions` は [ガイド](guides.md#export) に書いた（`exporter.hpp` を読んだ）。バッファ マップ コールバックの型の細部
