---
title: FBX SDK（Autodesk 公式）
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# FBX SDK（Autodesk 公式）

<div class="page-badges" markdown>
<span class="rank rank-rare">知ってるだけ</span>
</div>

**FBX SDK**は**FBX の開発元（Autodesk）が提供する、公式の C++ ライブラリ**です。**FBX の読み込み・書き出し・変換**が**すべての機能**（アニメーション・スキン・カメラ・ライト・ツール固有の情報）で、**できます**。**正確さ・網羅性**では**最も信頼できる**一方、**導入が重くライセンスの制約があり閉じたライブラリ**（ソースが見られない）です。**ゲームの実行時に組み込む**より**アセット変換ツール**で使われることが多いです。

## ページ一覧

| ページ | 内容 |
| --- | --- |
| [導入（Visual Studio）](install.md) | 入手・プロジェクトの設定・DLL・ライセンス |
| [FBX SDK の基本](quickstart.md) | 最小の読み込み・Create と Destroy・三角形化 |
| [オブジェクトの仕組み](object-model.md) | マネージャー・プロパティ・接続・エラー処理 |
| [ファイルの入出力](import-export.md) | IO 設定・インポーター・エクスポーター・埋め込み |
| [シーンとノード](scene-graph.md) | シーン・ノード・属性・カメラ・ライト |
| [ノードと変換](transforms.md) | 変換行列・ピボット・座標系と単位 |
| [メッシュとマテリアル](meshes.md) | 制御点・レイヤー要素・マテリアル・テクスチャ |
| [アニメーション](animation.md) | スタック・レイヤー・カーブ・ブレンド・評価 |
| [データの取り出し方](reading.md) | 読み込んだシーンからゲーム用のデータへ |
| [スキン・ポーズ・制約など](skin-pose-misc.md) | スキニング方式・ポーズ・制約・NURBS・メッシュ補助・I/O プラグイン |

## 関連ページ

- [3D モデルの読み込みライブラリの選び方](../model-loading.md)
- [ufbx](../ufbx/index.md)
- [tinygltf](../tinygltf/index.md)
- [スキニングとアニメーション](../../3d/skinning-animation.md)
