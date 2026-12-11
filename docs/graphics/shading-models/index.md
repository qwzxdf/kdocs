---
title: Shading Models
tags:
  - 描画
---

# Shading Models

面の明るさを、法線・光・視線から決める式のあつまりです。球に光を当てると、光に向いた所は明るく、横を向くほど暗くなり、つるつるした物にはハイライトが乗ります。この見え方を、どんな式で、どの段階（頂点か画素か）で計算するかが、シェーディング モデルです。

PBR が主流になった今でも、古典のモデルは消えていません。Lambert の内積は PBR の拡散反射の土台ですし、Half-Lambert はキャラクターの陰影に、Blinn-Phong は軽い鏡面反射に、今もよく使われます。式がどこから来たかを知ると、PBR の式（`3d/pbr.md`）の読み方も変わります。

## ページ一覧

| ページ | 内容 |
| --- | --- |
| [Lambert Diffuse](lambert.md) | 拡散反射の基本。法線と光の内積 |
| [Half-Lambert](half-lambert.md) | 暗い側を持ち上げて、のっぺり感を減らす |
| [Oren-Nayar](oren-nayar.md) | ざらざらした面の拡散反射 |
| [Phong Reflection](phong.md) | 反射ベクトルによる鏡面反射 |
| [Blinn-Phong](blinn-phong.md) | ハーフベクトルによる、より軽い鏡面反射 |
| [Flat, Gouraud, and Phong Shading](shading-interpolation.md) | 式をどこで計算するか（面・頂点・画素） |

## 読む順番

1. [Lambert Diffuse](lambert.md) で、内積と cos の意味をつかみます。
2. 暗い側の扱いを [Half-Lambert](half-lambert.md)、粗い面への拡張を [Oren-Nayar](oren-nayar.md) で見ます。
3. 鏡面反射は [Phong Reflection](phong.md) から [Blinn-Phong](blinn-phong.md) へ進みます。
4. 最後に [Flat, Gouraud, and Phong Shading](shading-interpolation.md) で、計算する場所の違いを確かめます。

## 関連ページ

- [PBR（物理ベースレンダリング）](../../3d/pbr.md)
- [法線とライティング](../../3d/lighting-normals.md)
- [Lighting](../lighting/index.md)
