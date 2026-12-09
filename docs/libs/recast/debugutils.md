---
title: DebugUtils でナビメッシュを描く
tags:
  - 外部ライブラリ
  - AI
---

# DebugUtils でナビメッシュを描く

ナビメッシュがおかしいとき数字を眺めても原因は分かりません。ボクセルのどこが歩ける面になったのか領域がどう分かれたのかポリゴンがどうつながったのか。段階ごとの結果を画面に出して初めて「ここで崩れた」と言えます。Recast の `DebugUtils` はそのための描画関数の集まりです。

特徴は描画 API に依存しないことです。`DebugUtils` 自体は何も描きません。「点・線・三角形・四角形を色つきの頂点で出す」という抽象的な窓口 `duDebugDraw` を通して頂点を渡すだけです。この窓口を自分の描画（DirectX 11 など）で実装すれば、RecastDemo と同じデバッグ表示が自分のゲームの中でも出せます。

!!! tip "ポイント"
    実装するのは `duDebugDraw` の仮想関数（`depthMask`・`texture`・`begin`・`vertex` の 4 つの版・`end`）で、`begin` から `end` の間に溜まった頂点をプリミティブの種類に合わせて 1 回で描きます。描画の関数は結果を表示するだけで、ナビメッシュのデータを書き換えません。製品のビルドでは `DebugUtils` ごと外せます。

!!! info "このページを読む前に"
    - [導入と組み込み](integration.md)（`DebugUtils` を入れる場所）
    - [Recast のデータ構造](data-structures.md)（描く対象の構造体）
    - [RecastDemo で試す](demo.md)（`DebugUtils` を使っている実例）

## 全体の形 {#overview}

呼び出し側（自分のコード）が `duDebugDrawNavMesh(&dd, navMesh, flags)` のような関数を呼ぶと `DebugUtils` は、ナビメッシュの中を走査して `dd.begin()`、`dd.vertex()` を何度も呼び最後に `dd.end()` を呼びます。実際に頂点バッファへ書いて描くのは、`dd` の実装（自分のクラス）です。

<svg class="fig flow" viewBox="0 0 760 200" role="img" aria-label="DebugUtils の描画関数が duDebugDraw を呼び、自分の描画 API に頂点を渡す"><defs><marker id="duA" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">描くのは自分のクラス。DebugUtils は頂点を渡すだけ</text><rect x="16" y="60" width="190" height="56" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="111" y="82" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">duDebugDrawNavMesh</text><text x="111" y="102" text-anchor="middle" dominant-baseline="central" style="font-size:12px">duDebugDrawPolyMesh など</text><rect x="276" y="60" width="200" height="56" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="376" y="82" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">duDebugDraw（抽象）</text><text x="376" y="102" text-anchor="middle" dominant-baseline="central" style="font-size:12px">begin / vertex / end</text><rect x="546" y="60" width="200" height="56" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="646" y="82" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">自分の実装</text><text x="646" y="102" text-anchor="middle" dominant-baseline="central" style="font-size:12px">頂点バッファへ溜めて Draw</text><line x1="206" y1="88" x2="276" y2="88" stroke="currentColor" stroke-width="2" marker-end="url(#duA)"/><line x1="476" y1="88" x2="546" y2="88" stroke="currentColor" stroke-width="2" marker-end="url(#duA)"/><text x="241" y="80" text-anchor="middle" style="font-size:12px">呼ぶ</text><text x="511" y="80" text-anchor="middle" style="font-size:12px">継承</text><text x="380" y="160" text-anchor="middle" style="font-size:12px">描画の関数を呼ぶ側は、DirectX を知らない。duDebugDraw を継承して、</text><text x="380" y="178" text-anchor="middle" style="font-size:12px">頂点を受けるクラスを、自分で書く。</text></svg>

## duDebugDraw を実装する {#implement}

`duDebugDraw`（`DebugDraw.h`）の仮想関数は次のとおりです。

- `depthMask(bool state)` は深度バッファへの書き込みの on と off です。`duDebugDrawNavMesh` などが面を描く間は `false` にして、描き終わると `true` に戻します（ナビメッシュの面を深度を汚さず重ねるためと考えられます）。
- `texture(bool state)` はテクスチャを使うかどうかです。入力の三角形メッシュを描く `duDebugDrawTriMesh` などが、`true` で呼んで描き終わると `false` で呼びます（`uv` つきの頂点を渡すので、模様を貼る前提と考えられます）。使わないなら何もしない実装でかまいません。
- `begin(prim, size)` は描き始めです。`prim` は `DU_DRAW_POINTS`・`DU_DRAW_LINES`・`DU_DRAW_TRIS`・`DU_DRAW_QUADS` の 4 種類で、`size` は点の大きさか線の太さです（三角形と四角形では使いません）。
- `vertex(...)` は頂点を 1 つ渡します。引数は位置 `(x, y, z)`、色 `color`、必要なら `uv` で位置を配列で渡す版と 3 つの float で渡す版があります。
- `end()` は描き終わりです。

`prim` が `DU_DRAW_QUADS` のときは 4 頂点で 1 枚の四角形です。Direct3D 11 には四角形のプリミティブがないので、`vertex` を受けるときに三角形 2 枚（`0,1,2` と `0,2,3`）に直します。

色は `unsigned int` で `duRGBA(r, g, b, a)` が `r | (g << 8) | (b << 16) | (a << 24)` に詰めます。リトル エンディアンでメモリに置くと `R, G, B, A` の順なので、`DXGI_FORMAT_R8G8B8A8_UNORM` の頂点属性としてそのまま読めます。

次は DirectX 11 向けの実装の骨組みです。頂点を溜めておき `end()` でまとめて描きます。バッファの作り方と描画の呼び出しは自分のコードに合わせます。ここでは、そこを関数 `Flush` に追い出しました。コンパイルはしていません。

```cpp
#include <cstdint>
#include <vector>

#include "DebugDraw.h"  // duDebugDraw（DebugUtils/Include）

// 1 頂点。DXGI_FORMAT_R32G32B32_FLOAT の位置と、R8G8B8A8_UNORM の色。
struct DebugVertex {
  float x, y, z;
  std::uint32_t color;  // duRGBA の並び（R が下位バイト）
};

class DxDebugDraw : public duDebugDraw {
 public:
  void depthMask(bool state) override { depth_write_ = state; }  // 半透明の面で false になる
  void texture(bool) override {}                                  // 模様は使わないので何もしない

  void begin(duDebugDrawPrimitives prim, float size) override {
    prim_ = prim;
    size_ = size;       // 線の太さ。D3D11 は 1px 固定なので、太くしたいなら自分で四角形にする
    verts_.clear();     // 前の begin～end のものは、end で描いてある
  }

  void vertex(const float* pos, unsigned int color) override {
    verts_.push_back({pos[0], pos[1], pos[2], color});
  }
  void vertex(const float x, const float y, const float z, unsigned int color) override {
    verts_.push_back({x, y, z, color});
  }
  // uv つきの 2 つ。市松模様を使わないので、uv は捨てる。
  void vertex(const float* pos, unsigned int color, const float*) override { vertex(pos, color); }
  void vertex(const float x, const float y, const float z, unsigned int color, const float,
              const float) override {
    vertex(x, y, z, color);
  }

  void end() override {
    if (prim_ == DU_DRAW_QUADS) {
      // 4 頂点 1 組の四角形を、三角形 2 枚に開く。
      std::vector<DebugVertex> tris;
      for (size_t i = 0; i + 3 < verts_.size(); i += 4) {
        tris.push_back(verts_[i + 0]);
        tris.push_back(verts_[i + 1]);
        tris.push_back(verts_[i + 2]);
        tris.push_back(verts_[i + 0]);
        tris.push_back(verts_[i + 2]);
        tris.push_back(verts_[i + 3]);
      }
      Flush(tris, /*topology=*/TriangleList);
    } else {
      Flush(verts_, prim_ == DU_DRAW_POINTS ? PointList
                    : prim_ == DU_DRAW_LINES ? LineList
                                             : TriangleList);
    }
  }

 private:
  enum Topology { PointList, LineList, TriangleList };
  // 頂点バッファへ書いて、深度書き込みの設定（depth_write_）を反映して Draw する。自分で書く。
  void Flush(const std::vector<DebugVertex>& v, Topology t);

  std::vector<DebugVertex> verts_;
  duDebugDrawPrimitives prim_ = DU_DRAW_TRIS;
  float size_ = 1.0f;
  bool depth_write_ = true;
};
```

`Flush` の中でやることは一時的な動的頂点バッファ（`D3D11_USAGE_DYNAMIC`）へのコピーと `IASetPrimitiveTopology` と `Draw` です。`begin` から `end` は 1 フレームで何度も呼ばれるので、バッファを毎回作り直さず大きめのバッファを 1 つ持って使い回します。

座標系にも注意します。Recast は Y を上にした座標を前提にしています。左手系・前が +Z のこのサイトの描画に重ねるときは、ナビメッシュのデータを描画側の座標系に合わせて入れたうえで、三角形の巻き方向が裏向きにならないかを確かめます。巻き方向を気にしたくなければ、デバッグ描画ではカリングを切ります。

## 描く関数の一覧 {#functions}

描画の関数は 3 つのヘッダーに分かれています。どれも第 1 引数は `duDebugDraw*` です。関数は `Recast` が作る途中経過と `Detour` の結果とで、描くものが違います。

### RecastDebugDraw.h（ビルドの途中経過） {#recast-draw}

ナビメッシュを作る各段階の結果を順に見るための関数です。[Recast：ナビメッシュを作る](build.md)の順に並んでいます。

- `duDebugDrawTriMesh` は入力の三角形メッシュです。法線とフラグ（歩ける面かどうか）を渡すとフラグで色分けします。`duDebugDrawTriMeshSlope` は `walkableSlopeAngle` を超える傾きの面を別の色で塗ります。「`walkableSlopeAngle` を 45 度にしたらどの面が歩けなくなるのか」を数字を読まずに確かめられます。
- `duDebugDrawHeightfieldSolid` はボクセルの高さ場（`rcHeightfield`）を中実の箱として描きます。`duDebugDrawHeightfieldWalkable` は歩けるスパンだけを描きます。ボクセル化で床の面が欠けていないか細い面が消えていないかを確かめます。
- `duDebugDrawCompactHeightfieldSolid` は圧縮した高さ場の歩ける面を描きます。`duDebugDrawCompactHeightfieldRegions` は領域の ID で色分けします。`duDebugDrawCompactHeightfieldDistance` は境界からの距離場（領域の分割の元になる値）を濃淡で描きます。分割がおかしい（領域が細かすぎる・つながっていない）ときは、まず領域と距離場を見ます。
- `duDebugDrawHeightfieldLayer`・`duDebugDrawHeightfieldLayers`・`duDebugDrawHeightfieldLayersRegions` はタイル キャッシュ用の「層」（`rcHeightfieldLayer`）を描きます。層の分け方がずれているとあとの結合で段差が出ます（[タイル キャッシュ](tilecache.md)）。
- `duDebugDrawRegionConnections` は領域どうしのつながりを線で描きます。`duDebugDrawRawContours` は領域の輪郭の単純化する前の頂点で `duDebugDrawContours` は、単純化したあとです。両方を重ねると `maxSimplificationError` でどれだけ形が崩れたかが見えます（[ポリゴンにする](polygonize.md)）。
- `duDebugDrawPolyMesh` は凸ポリゴンのメッシュ（`rcPolyMesh`）です。`duDebugDrawPolyMeshDetail` は高さを補ったあとの三角形（`rcPolyMeshDetail`）です。

### DetourDebugDraw.h（ナビメッシュの中身） {#detour-draw}

完成した `dtNavMesh` と探索の途中を描きます。`flags` には `DrawNavMeshFlags` を `|` で組み合わせて渡します。`DU_DRAWNAVMESH_OFFMESHCONS` はオフメッシュ接続を描き `DU_DRAWNAVMESH_CLOSEDLIST` はクエリ（`dtNavMeshQuery`）の探索済み（クローズド リスト）のノードを描き `DU_DRAWNAVMESH_COLOR_TILES` は、タイルごとに色を変えます。

- `duDebugDrawNavMesh(dd, mesh, flags)` はナビメッシュのポリゴンと境界を描きます。エリアの色は `duDebugDraw::areaToCol` が決めます。
- `duDebugDrawNavMeshWithClosedList` は直前の探索のクローズド リストを重ねて描きます。`duDebugDrawNavMeshNodes` は探索ノードの親子の線を描きます。A* がどう広がったかを見られます。
- `duDebugDrawNavMeshBVTree` は各タイルの BV ツリー（バウンディングボックスの木）を描きます。`duDebugDrawNavMeshPortals` はタイルの境界のつながっているポータルを描きます。タイルの継ぎ目が切れていないかを確かめるときに使います。
- `duDebugDrawNavMeshPolysWithFlags` は指定したフラグを持つポリゴンだけを指定した色で塗ります。`duDebugDrawNavMeshPoly` はポリゴン 1 つ（`dtPolyRef`）を塗ります。`findPath` の結果の経路を色で強調するのに向きます。
- `duDebugDrawTileCacheLayerAreas`・`LayerRegions`・`Contours`・`PolyMesh` はタイル キャッシュ（`dtTileCache`）の途中経過を描きます。

### DebugDraw.h（形と色の部品） {#primitives}

`duDebugDrawBox`・`duDebugDrawBoxWire`・`duDebugDrawCylinder`・`duDebugDrawCylinderWire`・`duDebugDrawCircle`・`duDebugDrawCross`・`duDebugDrawArrow`・`duDebugDrawArc`・`duDebugDrawGridXZ` のような図形の関数です。`begin` から `end` までを自分で含む版（`duDebugDraw...`）と含まない版（`duAppend...`）があります。`duAppend...` を使うと複数の図形を 1 回の `begin` と `end` にまとめられます。エージェントを大量に描くときは `duAppendCircle` を並べて、頂点バッファへの書き込みを 1 回にします。

色の関数もここにあります。`duRGBA(r, g, b, a)`（0 から 255）と `duRGBAf`（0.0 から 1.0）は、色を詰めます。`duMultCol(col, d)` は明るさを `d / 256` 倍します（`d` は 0 から 255 ほどで、255 でほぼそのまま）。`duDarkenCol` は半分の暗さにします。`duLerpCol(a, b, u)` は `u`（0 から 255）で 2 色を混ぜます。`duTransCol(c, a)` は色はそのままでアルファだけ替えます。`duIntToCol(i, a)` は整数から見分けやすい色を作ります（領域の ID の色分けに使います）。

`duDebugDraw::areaToCol(area)` は仮想関数です。既定はエリア 0 を水色（`0, 192, 255`）、それ以外を `duIntToCol(area, 255)` で塗ります。自分のゲームのエリア（`AREA_WATER` など）に色を決めたいときは、`DxDebugDraw` でこの関数を上書きします。

`duDisplayList` は `duDebugDraw` を継承した描画の命令を記録しておく入れ物です。重い描画（ナビメッシュ全体など）を毎フレーム作り直さず 1 回だけ記録して、`draw(dd)` で再生できます。ナビメッシュは構築後は変わらないので、これで十分です。

## 保存して再現する（RecastDump.h） {#dump}

ビルドの途中の結果をファイルに書き出して、あとから同じ入力で調べるための関数もあります。`duFileIO` を継承して `write` と `read` を実装（`fwrite`・`fread` に流すだけ）すれば使えます。

- `duDumpPolyMeshToObj`・`duDumpPolyMeshDetailToObj` はポリゴン メッシュを OBJ 形式で書き出します。ナビメッシュを Blender などで開いて確かめられます。
- `duDumpContourSet`・`duReadContourSet`・`duDumpCompactHeightfield`・`duReadCompactHeightfield` は輪郭と圧縮した高さ場を書き出して読み戻します。不具合の報告のときに問題のデータごと添えられます。
- `duLogBuildTimes(ctx, totalTileUsec)` は `rcContext` が計った各段階の時間をログに出します（[Recast：ナビメッシュを作る](build.md)の `rcContext::startTimer`）。

## ゲームでの使いどころ {#usage}

最もよくある使い方は開発中のキーひとつで、ナビメッシュを重ねて表示することです。`duDebugDrawNavMesh` に `DU_DRAWNAVMESH_OFFMESHCONS` を付けてゲームの画面にそのまま描きます。敵が壁に向かって止まるときナビメッシュがそこで切れているのか `dtQueryFilter` で除外されているのかを、画面を見て切り分けられます。

ナビメッシュのビルドをツール側で行うなら `duDebugDrawPolyMesh` と `duDebugDrawContours` を段階ごとに表示するビューアを作ると、パラメーターの調整が速くなります。RecastDemo はこれをそのまま行っています。製品に入れるのは `Detour` と `DetourCrowd` だけで、`DebugUtils` は含めません。

??? failure "描いたナビメッシュが、地面に埋まって見えない"
    ナビメッシュは床の面とほぼ同じ高さにあるので、深度テストで床と重なってちらつくか負けて見えなくなります。ラスタライザーの深度バイアス（`DepthBias`・`SlopeScaledDepthBias`）をかけるか行列で少し手前へ寄せます。`DebugUtils` が頂点の高さを持ち上げるのは、オフメッシュ接続などの一部で（0.1 から 0.2 ほど）、ポリゴンの面は持ち上げません。

??? failure "四角形が出ない・欠ける"
    `DU_DRAW_QUADS` をそのまま三角形として描くと 4 頂点のうち 3 頂点しか使われず、1 枚が欠けます。`end()` で三角形 2 枚に開きます。

??? failure "色がおかしい（赤と青が入れ替わる）"
    `duRGBA` は R を下位バイトに詰めます。`DXGI_FORMAT_B8G8R8A8_UNORM` として読むと R と B が入れ替わります。頂点の色の形式は `R8G8B8A8_UNORM` にします。

## 関連ページ

- [Recast & Detour](index.md)
- [Recast：ナビメッシュを作る](build.md)
- [Recast のデータ構造](data-structures.md)
- [RecastDemo で試す](demo.md)
- [Detour：経路を探す](query.md)

## 参考資料

- Recast Navigation のリポジトリ `DebugUtils/Include/DebugDraw.h`・`DetourDebugDraw.h`・`RecastDebugDraw.h`・`RecastDump.h` と `DebugUtils/Source/DebugDraw.cpp`・`DetourDebugDraw.cpp`: <https://github.com/recastnavigation/recastnavigation>
- 読んでいない範囲: `RecastDebugDraw.cpp` の各描画関数の中身（描き方の細部）、`duDebugDraw::texture` が呼ばれる条件の細部。サイト内のコードはコンパイルしていない
