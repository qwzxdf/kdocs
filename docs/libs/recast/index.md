---
title: Recast & Detour
tags:
  - 外部ライブラリ
  - AI
---

# Recast & Detour

**Recast Navigation** は、ゲームの 3D 空間で**キャラクターが歩ける場所（ナビゲーション メッシュ）を自動で作り、経路探索をする**ためのライブラリです。**Recast** がナビメッシュを**作る**側、**Detour** がナビメッシュの上で**経路を探す**側、**DetourCrowd** が**多数のエージェントを動かす**側です。Unreal Engine・Unity・Godot など多くのエンジンの内部でも使われています。

## ページ一覧

最初に「ナビメッシュとは」で全体像をつかみ「導入と組み込み」で動かします。作る側は「Recast：ナビメッシュを作る」から順に使う側は「Detour：ナビメッシュと経路探索」から読みます。

| ページ | 内容 |
| --- | --- |
| [ナビメッシュとは](overview.md) | 考え方・経路探索との関係・ライブラリの構成 |
| [導入と組み込み](integration.md) | vcpkg・ソースの組み込み・マクロ・アロケーター・RecastDemo のビルド |
| [Recast：ナビメッシュを作る](build.md) | 三角形から Detour のデータまでの工程と、通して読めるコード |
| [rcConfig の全パラメータ](config.md) | 設定値ごとの意味・単位・決め方 |
| [ボクセル化とフィルター](voxelize.md) | 高さフィールド・スパン・フィルター・縮小・エリアの印付け |
| [領域・輪郭・ポリゴン](polygonize.md) | 領域分割の 3 方式・輪郭・ポリゴンメッシュ・詳細メッシュ |
| [Recast のデータ構造](data-structures.md) | 各構造体のメモリ上の並びと走査のコード |
| [タイルメッシュ](tiled.md) | タイルに分けて作る手順・余白・ID のビット配分 |
| [Detour：ナビメッシュと経路探索](navmesh.md) | `dtNavMesh`・参照・エリアとフラグ・オフメッシュ・保存 |
| [Detour：経路を探す](query.md) | `dtNavMeshQuery` の全関数・フィルター・レイキャスト |
| [DetourCrowd：群衆と回避](crowd.md) | エージェントの操舵・回避・廊下 |
| [タイル キャッシュと動く障害物](tilecache.md) | 圧縮した層・障害物の追加と削除・更新 |
| [DebugUtils でナビメッシュを描く](debugutils.md) | `duDebugDraw` の実装・描画関数・ダンプ |
| [RecastDemo で試す](demo.md) | サンプルとツールの使い方 |

## 関連ページ

- [外部ライブラリ](../index.md)
- [3D の衝突判定](../../3d/collision-3d.md)
- [ベイク](../../optimize/baking.md)
- [Jolt Physics](../jolt/index.md)
