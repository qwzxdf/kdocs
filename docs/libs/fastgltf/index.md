---
title: fastgltf（高速な glTF 読み込み）
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# fastgltf（高速な glTF 読み込み）

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-17">C++17〜</span>
</div>

大きなモデルを何十個も読み込むゲームでは、glTF の JSON を解析するだけで、ロード時間の目立つ部分を占めるようになります。**fastgltf**（ファスト ジーエルティーエフ）は、その解析を SIMD で速くした C++ の glTF 2.0 ライブラリです。JSON の解析に simdjson を使い、公式の測定では、base64 を多用したファイルで tinygltf の約 24 倍、大きなシーンの JSON でも 1.4 倍の速さでした。読む対象は [tinygltf](../tinygltf/index.md) と同じ glTF（構造は「番号でつながる」）ですが、「ない可能性のある値」は `std::optional`、「いくつかの形のどれか」は `std::variant` で表す、型の厳密な作りです。画像のデコードはしません。1.0 から C++20 が必須で、C++17 の環境では v0.9.x を使います。

## ページ一覧

| ページ | 内容 |
| --- | --- |
| [導入（Visual Studio）](install.md) | vcpkg・CMake・Conan での入れ方 |
| [特徴と最小の読み込み](quickstart.md) | `Parser`・`Asset`・`Expected`、tinygltf との違い |
| [オプションと拡張](options.md) | `Options`・`Category`・`Extensions`・`DataSource`・CMake のオプション・変更履歴 |
| [アクセサー ツール](tools.md) | `iterateAccessor`・`copyFromAccessor`・`ElementTraits`・半精度 |
| [データの取り出し方](reading.md) | メッシュ・ノード・マテリアル・アニメーションを SimpleMath で取り出す |
| [ガイド](guides.md) | extras・書き出し・Android・数学ライブラリ |
| [エラー処理](errors.md) | `Expected` と `Error` の値、検証 |

## 関連ページ

- [3D モデルの読み込みライブラリの選び方](../model-loading.md)
- [glTF の構造](../tinygltf/structure.md)
- [tinygltf](../tinygltf/index.md)
- [メッシュとテクスチャ](../../3d/mesh-textures.md)
