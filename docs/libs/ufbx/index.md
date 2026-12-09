---
title: ufbx（FBX の読み込み）
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx（FBX の読み込み）

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
</div>

**ufbx**（ユー エフ ビー エックス）は、**FBX ファイルを読み込む**、**単一のソースファイル**（`ufbx.c` と `ufbx.h`）のライブラリです。**FBX**は**Autodesk の独自形式**で**Maya・3ds Max・Blender・Unity・Unreal**などの、**ほぼすべての 3D ツールが書き出せる**ので**ゲームの制作現場で広く使われています**。公式の FBX SDK は**使うのが大変**（導入・ライセンス）ですが、ufbx は**ファイルを 2 つ置くだけ**で <strong>許可の厳しいライセンス（MIT / パブリックドメイン）</strong>で使えます。

## ページ一覧

| ページ | 内容 |
| --- | --- |
| [導入（Visual Studio）](install.md) | 2 ファイルを置く・vcpkg・CMake |
| [FBX と ufbx の基本](quickstart.md) | FBX とは・最小の読み込み・エラー・データ型 |
| [エレメントとプロパティ](elements.md) | エレメント・ID・プロパティ |
| [そのほかのエレメント](other-elements.md) | 曲線・NURBS・LOD・ポーズ・制約・キャッシュ・DOM・数学 |
| [ノードと座標系](nodes.md) | 変換・座標系と単位・ジオメトリ変換・ピボット |
| [メッシュ](meshes.md) | 面・属性・三角形化・頂点バッファ |
| [マテリアルとテクスチャ](materials.md) | PBR・テクスチャ・埋め込み |
| [スキンとブレンドシェイプ](deformers.md) | 重み・逆バインド行列・モーフ |
| [アニメーション](animation.md) | スタック・ベイク・評価・カーブ |
| [読み込みオプション](load-options.md) | `ufbx_load_opts` の項目 |
| [メモリとスレッド](errors-memory.md) | アロケーター・上限・スレッド |
| [入出力コールバック](io-streams.md) | ストリーム・外部ファイル・進捗 |
| [FBX のノード変換の中身](fbx-transforms.md) | 変換の連鎖と補正 |
| [ビルドの設定](build-options.md) | マクロでの機能の切り替え |
| [データの取り出し方](reading.md) | 読み込みから変換までの一連の流れ |

## 関連ページ

- [3D モデルの読み込みライブラリの選び方](../model-loading.md)
- [FBX SDK](../fbxsdk/index.md)
- [tinygltf](../tinygltf/index.md)
- [スキニングとアニメーション](../../3d/skinning-animation.md)
