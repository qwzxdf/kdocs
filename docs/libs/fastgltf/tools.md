---
title: fastgltf のアクセサー ツール
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# fastgltf のアクセサー ツール

glTF の頂点データはバッファ ビューのオフセットとバイトの間隔、成分の型、正規化、スパース（一部だけ上書きするデータ）が絡み合っていて、自分で読むと見落としが出やすい部分です。`fastgltf/tools.hpp` のアクセサー ツールはそれらの面倒な場合分けを引き受けて、「この型で 1 要素ずつ欲しい」「この配列にまとめて欲しい」という頼み方で読めるようにします。このページでは 4 つの読み取り関数、型を結びつける `ElementTraits`、データの取り出し口を差し替える `BufferDataAdapter`、半精度浮動小数点、ノード階層の巡回までを扱います。

!!! tip "ポイント"
    - 読み取りは `getAccessorElement`（1 つ）・`iterateAccessor`・`iterateAccessorWithIndex`・`copyFromAccessor`（まとめて）の 4 つ。
    - どれもスパース アクセサーを自動で処理する。自分で `sparse` を見なくてよい。
    - 受け取る型には `ElementTraits` が要る。DirectXMath 用は `dxmath_element_traits.hpp` にある。
    - 型が合わないと assert する。3 成分のアクセサーを 2 成分の型で読まない。
    - 既定では `ByteView`・`Array`・`Vector` のバッファだけを読める。URI のままのバッファは `LoadExternalBuffers` を付けるかアダプターを渡す。

!!! info "このページを読む前に"
    - [特徴と最小の読み込み](quickstart.md)（`Asset` と `Expected`）
    - [オプションと拡張](options.md#data-source)（`DataSource` の種類）
    - [glTF の構造](../tinygltf/structure.md)（accessor・bufferView・buffer の関係）

## ElementTraits {#element-traits}

アクセサー ツールの関数は受け取る型 `ElementType` をテンプレート引数に取ります。fastgltf はその型が「何成分のベクトルか」「成分は何の型か」を知らないと変換できません。それを教えるのが `ElementTraits` の特殊化です。

```cpp
// 自作のベクトル型 MyVec3 を、「float の 3 成分」と教える。
template <>
struct fastgltf::ElementTraits<MyVec3>
    : fastgltf::ElementTraitsBase<MyVec3, fastgltf::AccessorType::Vec3, float> {};
```

`ElementTraitsBase` の 3 つのテンプレート引数は自分の型、`AccessorType`（`Scalar`・`Vec2`・`Vec3`・`Vec4`・`Mat2`・`Mat3`・`Mat4`）、成分の型です。これを書いておけば `iterateAccessor<MyVec3>` のように自分の型で受け取れます。

fastgltf 自身の `fastgltf::math::fvec3` や `fmat4x4` などは、標準で特殊化されています。glm と DirectXMath には、そのためのヘッダーが用意されています。

- `fastgltf/glm_element_traits.hpp` は glm の型用です
- `fastgltf/dxmath_element_traits.hpp` は DirectXMath の型用です

DirectX で使うなら後者を読み込むだけで、DirectXMath の型で直接受け取れます。`dxmath_element_traits.hpp`（`<DirectXMath.h>` と `<DirectXPackedVector.h>` が `__has_include` で見つかったとき）が特殊化している型は、次のとおりです。

- 浮動小数点のベクトル: `XMFLOAT2`・`XMFLOAT3`・`XMFLOAT4`（成分は `float`）
- 整数のベクトル: `XMUINT2`・`XMUINT3`・`XMUINT4`（成分は `std::uint32_t`）
- 圧縮型（`DirectX::PackedVector`）: `XMBYTE2`・`XMBYTE4`（`int8_t`）、`XMUBYTE2`・`XMUBYTE4`（`uint8_t`）、`XMSHORT2`・`XMSHORT4`（`int16_t`）、`XMUSHORT2`・`XMUSHORT4`（`uint16_t`）
- 行列: `XMFLOAT3X3`・`XMFLOAT4X4`（`float`。`TransposedElementTraits` で特殊化されています）

行列には注意が必要です。`TransposedElementTraits` は、`ElementTraitsBase` の最後の引数 `transpose` を `true` にしたものです。読み取りのときに、成分の番号を `(i % n) * n + (i / n)` に入れ替え（`getComponentIndex`、`tools.hpp`）、転置して書き込みます。glTF の行列は列優先なので、転置すると、`XMFLOAT4X4` の `m[行][列]` が数学の行列の（行, 列）と一致します。平行移動は `_14`・`_24`・`_34` に入ります。ところが DirectXMath は行ベクトル規約（`v * M`）で、平行移動は `_41`・`_42`・`_43` に置きます。つまり、`ElementTraits<XMFLOAT4X4>` で読んだ行列は、そのままでは DirectXMath の行列として使えず、`XMMatrixTranspose` をもう一度かけるのが必要になる、とソースの読みからは言えます。上の「成分の順にそのままコピーできる」やり方（[データの取り出し方](reading.md#nodes)）のほうが、間違えにくいです。この転置の挙動は、実際に動かして確かめてはいません。

SimpleMath の `Vector3` は `XMFLOAT3` を継承した型ですが、`ElementTraits` は型ごとの完全な特殊化なので、`Vector3` は自動では対応しません。`iterateAccessor<DirectX::SimpleMath::Vector3>` を使うには、上の `MyVec3` の例のように、自分で特殊化を足します。（`XMFLOAT3` で受けて、`Vector3` に写してもかまいません。）

型が合わない場合は assert が発動します。たとえば、`Vec3` のアクセサーを `Vec2` の `ElementTraits` を持つ型で読むとデバッグ ビルドでは止まります。`ElementTraits` が指定した `AccessorType` とアクセサーの `type` が一致していなければなりません。成分の型（`float` と `uint16_t` など）は違っていてもかまいません。変換と正規化はライブラリがします。

## getAccessorElement {#get-accessor-element}

```cpp
template <typename ElementType, typename BufferDataAdapter = DefaultBufferDataAdapter>
ElementType getAccessorElement(const Asset& asset, const Accessor& accessor,
                               std::size_t index,
                               const BufferDataAdapter& adapter = {});
```

アクセサーの `index` 番目の要素だけを取り出します。スパースや型変換も処理されます。全部を読みたいなら次の関数のほうが速く、ランダムアクセスしたいときの関数です。たとえば、特定の頂点の位置だけを確かめたいときに使います。範囲外の `index` を渡したときの動作は公式の資料では読めていません。`accessor.count` 未満にします。

## iterateAccessor と iterateAccessorWithIndex {#iterate}

```cpp
std::vector<std::uint32_t> indices(accessor.count);
std::size_t i = 0;
fastgltf::iterateAccessor<std::uint32_t>(asset, accessor,
                                         [&](std::uint32_t index) { indices[i++] = index; });
```

`std::for_each` のように要素ごとに関数を呼びます。関数が呼ばれるたびに要素が `ElementType` に変換されて渡されます。`unsigned short` のインデックスを `uint32_t` で受ければ、型の違いはライブラリが吸収してくれます。

`iterateAccessorWithIndex` は関数に要素の番号（`std::size_t`）も渡す版です。出力先の配列に番号で書き込むならこちらが書きやすく、上の例のようにカウンターを別に持たなくて済みます。

```cpp
// 頂点の位置を、アクセサーから Vertex 配列へ。スパースがあっても動く。
fastgltf::iterateAccessorWithIndex<fastgltf::math::fvec3>(
    asset, positionAccessor, [&](fastgltf::math::fvec3 p, std::size_t i) {
      vertices[i].position = p;
      vertices[i].uv = fastgltf::math::fvec2();  // UV は別のアクセサーで埋めるので、いったん 0
    });
```

関数を渡さずに `iterateAccessor` を呼ぶと `IterableAccessor` が返ります。範囲 for 文で使えます。

```cpp
std::size_t i = 0;
for (auto element : fastgltf::iterateAccessor<fastgltf::math::fvec3>(asset, accessor)) {
  array[i++] = element;
}
```

## copyFromAccessor {#copy-from-accessor}

```cpp
template <typename ElementType, std::size_t TargetStride = sizeof(ElementType),
          typename BufferDataAdapter = DefaultBufferDataAdapter>
void copyFromAccessor(const Asset& asset, const Accessor& accessor, void* dest,
                      const BufferDataAdapter& adapter = {});
```

アクセサーの全要素を `dest` の先頭から順に書き込みます。`TargetStride` は出力側の 1 要素あたりのバイト数で、既定は `sizeof(ElementType)`（隙間なし）です。インターリーブした頂点バッファのように要素の間に隙間を空けたいときは、この値を変えます。

内部では `ElementType` が既定構築可能で、アクセサーの配置がそのままコピーできる形なら `memcpy` で一気にコピーします。そうでなければ 1 要素ずつ変換して書きます（正規化とスパースも尊重されます）。

つまり、インデックスのバッファのように「型を変えずにそのまま GPU に渡したい」ものは `copyFromAccessor` が最速で、`unsigned short` を `uint32_t` に広げるといった変換は同じ関数が変換しながらコピーします。

```cpp
std::vector<std::uint32_t> indices(accessor.count);
fastgltf::copyFromAccessor<std::uint32_t>(asset, accessor, indices.data());
```

## BufferDataAdapter {#adapter}

ツールはバッファのバイト列を `BufferDataAdapter` を通して受け取ります。既定の `DefaultBufferDataAdapter` は `operator()(const Asset&, std::size_t bufferViewIdx)` を持つ構造体で、`sources::ByteView`・`sources::Array`・`sources::Vector` のバッファだけを扱えます。

外部のバッファは `Options::LoadExternalBuffers` を付けない限り `sources::URI` のままなので、既定のアダプターでは読めません。選択肢は 2 つあります。1 つは `LoadExternalBuffers` を付けて読み込むことです。もう 1 つは自前のアダプターを最後の引数に渡すことです。アダプターは関数オブジェクトでよく、ラムダでも書けます。

```cpp
// 自分のメモリ上のバイト列を返すアダプター（C++20）。
// 返すのは、そのバッファ ビューの範囲の std::span<const std::byte>。
auto adapter = [&](const fastgltf::Asset& asset, std::size_t bufferViewIdx) {
  const auto& view = asset.bufferViews[bufferViewIdx];
  std::span<const std::byte> whole = MyBufferMemory(view.bufferIndex);  // 自前の取得関数（仮）
  return whole.subspan(view.byteOffset, view.byteLength);
};
fastgltf::copyFromAccessor<fastgltf::math::fvec3>(asset, accessor, dst, adapter);
```

公式のページには同じ意図のラムダが載っていますが、`const` の位置が文法的に誤っていたので上は、意図だけを写した書き直したものです。コンパイルはしていません。`MyBufferMemory` は仮の関数です。

## 半精度浮動小数点（binary16） {#half-float}

glTF 2.1 と `KHR_accessor_float16` 拡張は半精度（16 ビット）の浮動小数点のアクセサーを認めています。頂点カラーや法線を小さく持ちたいときに使われます。

読み方はいちばん簡単には `float` の型で受け取る方法です。変換は自動で行われます。

```cpp
fastgltf::iterateAccessorWithIndex<fastgltf::math::fvec3>(
    asset, accessor, [&](auto&& value, std::size_t i) { colors[i] = value; });
```

C++23 の `std::float16_t` で直接受けることもできます。`fastgltf::math::vec<std::float16_t, 3>` が使えます。ハードウェアが 16 ビットの浮動小数点を持たない x86 などでは、`uint16_t` と `float` で擬似的に実装され結果は正確ですが `float` より遅くなるので、保存や GPU 向けのバッファに向きます。公式によるとこの型を使えるのは、記述の時点で GCC 13 以降だけです。

MSVC と Clang では代わりに `fastgltf::HalfFloat` を使います。これは `float` と相互変換できる `std::uint16_t` で、演算はできません。保存専用です。fastgltf は半精度用の `fvec3` のようなエイリアスを意図的に用意していません。

```cpp
fastgltf::iterateAccessorWithIndex<fastgltf::math::vec<fastgltf::HalfFloat, 3>>(
    asset, accessor, [&](auto&& value, std::size_t i) {
      values[i] = fastgltf::math::fvec3(value);  // float に戻して使う
    });
```

## ノード階層を巡回する {#iterate-scene-nodes}

シーンのノードをワールド変換つきで巡回するには、`fastgltf::iterateSceneNodes` を使います。引数は `Asset`、シーンの番号、初期の行列、そしてノードとその行列を受け取る関数です。

```cpp
// 初期の行列は、ふつう単位行列。別の行列を渡せば、シーン全体をまとめて変換できる。
fastgltf::iterateSceneNodes(asset, sceneIndex, fastgltf::math::fmat4x4(),
                            [&](fastgltf::Node& node, fastgltf::math::fmat4x4 world) {
                              if (node.meshIndex.has_value()) {
                                Draw(*node.meshIndex, world);  // world は親の変換込み
                              }
                            });
```

初期の行列の型は `nmat4x4` で通常は `mat<float, 4, 4>` です。`FASTGLTF_USE_64BIT_FLOAT` を有効にすると `double` になります。自前の巡回を書きたいときは `fastgltf::getTransformMatrix(node)` で 1 つのノードのローカル変換を取れます。使い方は[データの取り出し方](reading.md#nodes)にあります。

## 例：プリミティブの位置を読む {#example}

公式のページの例は `POSITION` を OpenGL のマップしたバッファに書き込みます。流れは次の 4 手順です。

1. `primitive.findAttribute("POSITION")` で位置のアクセサーを探します。glTF の仕様ではすべてのプリミティブに `POSITION` が必須です。
2. アクセサーに `bufferViewIndex` がなければ飛ばします（スパースだけの特別なケースなどです）。
3. バッファを作ってマップします。
4. `iterateAccessorWithIndex<fastgltf::math::fvec3>` でマップしたメモリに 1 頂点ずつ書きます。

この流れは GPU バッファが DX11 に変わっても同じです。マップした `D3D11_MAPPED_SUBRESOURCE::pData` を頂点配列として扱えば、そのまま書き込めます（[データの取り出し方](reading.md)）。公式の例のコードは `asset` と `asset.get()` が混ざっていて、そのままではコンパイルできません。ここでは、手順だけを引用しました。

## よくあるミス {#mistakes}

??? failure "assert で止まる（型が合わない）"
    アクセサーの `type`（`VEC3` など）と `ElementTraits` の `AccessorType` が違います。`TEXCOORD_0` は `Vec2`、`POSITION` と `NORMAL` は `Vec3`、`TANGENT` と `COLOR_0`（RGBA）は `Vec4` です。

??? failure "バッファが URI のままで、読み出しに失敗する"
    既定のアダプターは `ByteView`・`Array`・`Vector` だけを扱います。`LoadExternalBuffers` を付けるかアダプターを渡します。

??? failure "`bufferViewIndex` がないアクセサーを読んで落ちる"
    `bufferView` を省略したアクセサーは全要素 0 のデータ（とスパースによる上書き）を意味します。読む前に `accessor.bufferViewIndex.has_value()` を確認します。

??? failure "SimpleMath の型で受けようとしてコンパイルできない"
    `ElementTraits` がない型は使えません。`fastgltf::math::fvec3` で受けて写すか `dxmath_element_traits.hpp` を試すか自分で特殊化します。

## 関連ページ

- [fastgltf（目次）](index.md)
- [データの取り出し方](reading.md)
- [オプションと拡張](options.md)
- [glTF の構造](../tinygltf/structure.md)

## 参考資料

- fastgltf 公式ドキュメントの Accessor tools ページと Usage Guide: <https://fastgltf.readthedocs.io/latest/tools.html>
- 読んでいない範囲: `dxmath_element_traits.hpp` と `glm_element_traits.hpp` の本体、行列アクセサーの扱い（公式のページに説明がない）、範囲外のインデックスの動作
- コードはコンパイルしていない
