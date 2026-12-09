---
title: デバッグ描画
tags:
  - 外部ライブラリ
  - 物理演算
---

# デバッグ描画

物理の不具合の原因（衝突の形がずれている、重心が違う接触点が変）は数値を見ても分かりにくいものです。衝突の形、制約、速度を画面に描けば一目で分かります。Jolt にはその仕組み（`DebugRenderer`）があり自分の描画につなぐだけで使えます。

このページは有効にする方法から始めて、`DebugRenderer` を継承する 2 つの道（簡易版の `DebugRendererSimple` と塗りつぶしまで描ける本格版）、本格版で必要な `CreateTriangleBatch` と `DrawGeometry` の仕組み（TriangleBatch、LOD）、描画する対象を選ぶ `DrawSettings`、制約や内部の状態の描画を解説します。

!!! tip "ポイント"
    デバッグ描画は `JPH_DEBUG_RENDERER` を定義してビルドしたときだけ使えます。ライブラリと自分のプロジェクトで、定義を一致させます。最も手軽なのは `DebugRendererSimple` を継承して `DrawLine` と `DrawText3D` を実装することです。塗りつぶしで描きたいときは `DebugRenderer` を直接継承して `DrawTriangle`、`CreateTriangleBatch`、`DrawGeometry` を実装します。製品版では定義しません。

!!! info "このページを読む前に"
    - [Jolt Physics](index.md)（このセクション全体の地図と読む順番）
    - [ビルドと設定](build.md)（`JPH_DEBUG_RENDERER` の定義の仕方）

## 有効にする

デバッグ描画はビルド時に `JPH_DEBUG_RENDERER` を定義したときだけコードに含まれます。Jolt のライブラリをこの定義つきでビルドし（vcpkg なら `debug-renderer` 機能）、自分のプロジェクトにも同じ定義を入れます。食い違うとクラスのレイアウトが変わって、クラッシュします（[ビルドと設定](build.md)）。

製品版ではこの定義を外します。デバッグ描画のコードがライブラリに含まれなくなりサイズと速度を節約できます。

## DebugRenderer を継承する

`DebugRenderer` はデバッグ用の簡単な三角形の描画器です。自分の描画につなぐために継承して、次の仮想関数を実装します。

- `DrawLine(from, to, color)`: 線を描きます
- `DrawTriangle(v1, v2, v3, color, cast_shadow)`: 裏面を消した三角形を 1 枚描きます
- `DrawText3D(position, text, color, height)`: 3D 空間の位置に文字を描きます
- `CreateTriangleBatch(...)`: 三角形のまとまり（バッチ）を効率よく描ける形で作ります
- `DrawGeometry(...)`: そのバッチを使った形状を描きます

実装のコンストラクタで `Initialize()` を呼びます。呼ばないと球や箱などの既定の形状が準備されません。

三角形を 1 枚ずつ `DrawTriangle` で描くのは、遅くなります。複雑な形は `CreateTriangleBatch` で三角形のまとまりを先に作っておき `DrawGeometry` の 1 回の呼び出しで描きます。これが `DebugRenderer` の大切な仕組みです。

## 簡易版（DebugRendererSimple）

`DebugRendererSimple` は線と文字だけ描ければよい人のための近道です。`CreateTriangleBatch` と `DrawGeometry` が実装済みで三角形は `DrawTriangle` の既定の実装が、3 本の線で描きます（ワイヤーフレーム）。公式もこれは手っ取り早い開始用で、最も効率の良い実装ではないと書いています。

```cpp
#ifdef JPH_DEBUG_RENDERER

class MyDebugRenderer final : public DebugRendererSimple {
 public:
  MyDebugRenderer() { Initialize(); }

  void DrawLine(RVec3Arg from, RVec3Arg to, ColorArg color) override {
    lines_.push_back({ToVector3(from), ToVector3(to), ToColor(color)});
  }

  void DrawText3D(RVec3Arg position, const string_view& text, ColorArg color, float height) override {
    texts_.push_back({ToVector3(position), std::string(text), ToColor(color)});
  }

  void Flush(const Matrix& view, const Matrix& proj, Viewport viewport) {
    ImDrawList* draw = ImGui::GetBackgroundDrawList();
    for (const Line& line : lines_) {
      ImVec2 a;
      ImVec2 b;
      if (WorldToScreen(line.from, view, proj, viewport, a) &&
          WorldToScreen(line.to, view, proj, viewport, b)) {
        draw->AddLine(a, b, line.color);
      }
    }
    lines_.clear();
    texts_.clear();
  }

 private:
  struct Line { Vector3 from; Vector3 to; ImU32 color; };
  struct Text { Vector3 position; std::string text; ImU32 color; };
  std::vector<Line> lines_;
  std::vector<Text> texts_;
};

#endif
```

`DrawLine` は描画命令を出さずに線を溜めるだけです。物体が多いと線は数万本になるので、1 本ずつ描画命令を出さないためです。`Flush` で ImGui の背景の描画リストにまとめて描きます。

`DebugRendererSimple` には `SetCameraPos(位置)` があります。毎フレーム呼んでカメラの位置を伝えます。これが `DrawGeometry` の中でどの LOD（詳細度）の三角形を使うかを選ぶ基準になります。呼ばないと LOD を距離で選べません。

### 3D の線を画面に描く

ImGui の `ImDrawList` に描くにはワールド座標を画面のピクセル座標へ変換します。

```cpp
bool WorldToScreen(const Vector3& world, const Matrix& view, const Matrix& proj,
                   const Viewport& viewport, ImVec2& out) {
  Vector3 screen = viewport.Project(world, proj, view, Matrix::Identity);
  if (screen.z < 0.0f || screen.z > 1.0f) return false;   // カメラの後ろや、遠すぎる点は描かない
  out = ImVec2(screen.x, screen.y);
  return true;
}
```

`Viewport::Project` は SimpleMath の関数です（[SimpleMath](../../gamemath/simplemath.md)、[変換と MVP](../../3d/transforms-mvp.md)）。ImGui の線は深度テストがなく、手前の壁の向こうにある物体も透けて見えます。深度テストをしたいときは専用の線描画（頂点バッファとシェーダー）を作ります（[デバッグ画面](../imgui/debug-ui.md)）。

## 本格版：三角形のバッチとジオメトリ

塗りつぶしで形を描くなら `DebugRenderer` を継承して、三角形のバッチを自分の描画の資源に変換します。そのための型が `DebugRenderer` の中に入れ子で定義されています。

### 頂点と三角形

`DebugRenderer::Vertex` は頂点の形式です。

```cpp
class Vertex {
  Float3 mPosition;   // 位置（モデル空間）
  Float3 mNormal;     // 法線
  Float2 mUV;         // テクスチャ座標
  Color  mColor;      // 頂点の色
};
```

`DebugRenderer::Triangle` は 3 つの `Vertex`（`mV[3]`）を持つ三角形です。コンストラクタは 2 つあり 3 点と色だけを渡す版とさらにテクスチャの原点と向きを渡す版です。

### Batch（TriangleBatch）

`DebugRenderer::Batch` は三角形のまとまりへのハンドルです。実体は `Ref<RefTargetVirtual>` で参照カウントされた中身が不透明なオブジェクトです。何が入るかは実装が決めます。典型的には GPU の頂点バッファとインデックス バッファです。

バッチは `CreateTriangleBatch` で作ります。純粋仮想の 2 つが実装の本体です。

```cpp
// 三角形を並べた形式で渡す
virtual Batch CreateTriangleBatch(const Triangle* triangles, int triangle_count) = 0;
// 頂点とインデックスの形式で渡す
virtual Batch CreateTriangleBatch(const Vertex* vertices, int vertex_count,
                                  const uint32* indices, int index_count) = 0;
```

もう 2 つのオーバーロードは基底クラスが用意した上の純粋仮想関数への近道です。1 つ目は `Array<Triangle>`、2 つ目は `Array<Vertex>` と `Array<uint32>` を受け取ります。そのほかに `Float3` の頂点配列と `IndexedTriangleNoMaterial` の配列を受け取る版、`VertexList` と `IndexedTriangleNoMaterialList` を受け取る版があります。

実装の例を示します。この例では DirectX 11 の頂点バッファを作る部分は、書いていません。

```cpp
class MyBatch final : public RefTargetVirtual {
 public:
  void AddRef() override { ++ref_count_; }
  void Release() override { if (--ref_count_ == 0) delete this; }

  ComPtr<ID3D11Buffer> vertex_buffer;
  ComPtr<ID3D11Buffer> index_buffer;
  UINT index_count = 0;

 private:
  std::atomic<uint32_t> ref_count_{0};
};

DebugRenderer::Batch CreateTriangleBatch(const Vertex* vertices, int vertex_count,
                                         const uint32* indices, int index_count) override {
  auto* batch = new MyBatch();
  // vertices から頂点バッファ、indices からインデックス バッファを作る（DirectX 11 の部分は省略）
  batch->index_count = static_cast<UINT>(index_count);
  return batch;                      // Ref に包まれ、参照カウントで管理される
}
```

`Triangle` 版の純粋仮想関数も同じ要領で、頂点を番号で共有しないぶん頂点が増えます。`DebugRendererSimple` は `Triangle` の配列をそのまま持つ `BatchImpl` を使い描くときに線へ変換しています。

### 凸な形からバッチを作る

`CreateTriangleBatchForConvex(support関数, 分割のレベル, 境界ボックスの出力)` は凸な形のサポート関数だけから、三角形のバッチを作ります。`SupportFunction` は方向を受け取ってその方向に最も遠い点を返す関数です。球、カプセル、凸包のデバッグ表示を作るために Jolt の内部が使っています。`CreateTriangleGeometryForConvex(support関数)` はさらに LOD つきのジオメトリまで作ります。

### Geometry と LOD

`DebugRenderer::Geometry` は複数の LOD（詳細度）のバッチをまとめた描画の単位です。参照カウントされ `GeometryRef` で扱います。

- `mLODs`: LOD の配列です。各要素 `LOD` はバッチ（`mTriangleBatch`）とそのバッチを使い始める距離（`mDistance`）を持ちます
- `mBounds`: すべての LOD を含む境界ボックスです
- `GetLOD(カメラ位置, ワールド空間の境界, LOD のスケール 2 乗)`: 距離から描く LOD を選びます。条件に合う LOD がなければ、最後の（最も粗い）要素を返します

`inLODScaleSq` はモデル行列のスケールの 2 乗です。LOD の距離に掛けて実際の距離を出します。1 より大きいとより細かい LOD が選ばれます。

コンストラクタは境界だけを受け取る版と 1 つのバッチと境界を受け取る版があります。バッチを 1 つしか持たない簡単な形状は、後者で十分です。

`sCalculateBounds(頂点, 頂点数)` は三角形の頂点配列から境界ボックスを計算する、補助の静的関数です。

### DrawGeometry

```cpp
virtual void DrawGeometry(RMat44Arg model_matrix, const AABox& world_space_bounds,
                          float lod_scale_sq, ColorArg model_color, const GeometryRef& geometry,
                          ECullMode cull_mode = ECullMode::CullBackFace,
                          ECastShadow cast_shadow = ECastShadow::On,
                          EDrawMode draw_mode = EDrawMode::Solid) = 0;
```

ジオメトリを描く純粋仮想関数です。引数は次のとおりです。

- `model_matrix`: ジオメトリをワールド空間へ運ぶ行列です
- `world_space_bounds`: 変換後の境界ボックスです。視錐台カリングに使えます
- `lod_scale_sq`: 上で説明した LOD のスケール
- `model_color`: 頂点の色に掛ける色です。物体ごとに色を変えるために使います
- `geometry`: 描くジオメトリです。`geometry->GetLOD(...)` でバッチを選びます
- `cull_mode`: 面のカリングです。`CullBackFace`（裏面を描かない）、`CullFrontFace`（表面を描かない）、`Off`（両面）
- `cast_shadow`: 影を落とすか（`On`、`Off`）
- `draw_mode`: `Solid`（塗りつぶし）か `Wireframe`

この関数の中では `GetLOD` で選んだバッチを取り出し、実装の型にキャストして描画命令を出します。

```cpp
void DrawGeometry(RMat44Arg model_matrix, const AABox& bounds, float lod_scale_sq,
                  ColorArg color, const GeometryRef& geometry, ECullMode cull,
                  ECastShadow shadow, EDrawMode mode) override {
  const LOD& lod = geometry->GetLOD(Vec3(camera_position_), bounds, lod_scale_sq);
  auto* batch = static_cast<const MyBatch*>(lod.mTriangleBatch.GetPtr());
  // model_matrix と color を定数バッファへ入れる
  // cull / mode でラスタライザー ステートを選ぶ
  // batch の頂点バッファとインデックス バッファで DrawIndexed する（省略）
}
```

もう 1 つのオーバーロードは境界ボックスと LOD のスケールをモデル行列から自動で計算する近道です。

```cpp
void DrawGeometry(RMat44Arg model_matrix, ColorArg model_color, const GeometryRef& geometry,
                  ECullMode cull_mode = ECullMode::CullBackFace,
                  ECastShadow cast_shadow = ECastShadow::On,
                  EDrawMode draw_mode = EDrawMode::Solid);
```

### DrawTriangle の既定値に注意

`DrawTriangle` の `inCastShadow` の既定値は `ECastShadow::Off` です。一方、`DrawBox`、`DrawSphere`、`DrawCapsule` などの塗りつぶしの図形は既定で `On` です。影を使う描画器を作るときはこの違いに気をつけます。

## 基本の図形を描く関数

`DebugRenderer` は自分で描くための関数もたくさん持っています。これらは実装した `DrawLine` や `DrawTriangle`、`DrawGeometry` を通して描かれます。

- 線: `DrawWireBox`（`AABox`、`OrientedBox`、行列つき）、`DrawMarker`、`DrawArrow`、`DrawCoordinateSystem`（x が赤、y が緑、z が青）、`DrawPlane`、`DrawWireTriangle`、`DrawWirePolygon`、`DrawWireSphere`、`DrawWireUnitSphere`
- 塗りつぶし: `DrawBox`、`DrawSphere`、`DrawUnitSphere`、`DrawCapsule`（円柱部分の半分の高さと半径を渡す）、`DrawCylinder`、`DrawOpenCone`（底のない円錐）、`DrawSwingConeLimits`、`DrawSwingPyramidLimits`、`DrawPie`（円の一部）、`DrawTaperedCylinder`

塗りつぶしの関数は最後の 2 つの引数に `ECastShadow`（既定 `On`）と `EDrawMode`（既定 `Solid`）を取ります。

`NextFrame()` はフレームの終わりに 1 回呼びます。使われなくなった動的に作られたジオメトリを解放します。`DebugRenderer::sInstance` はシングルトンの参照で Jolt の内部の描画が、この描画器を使います。

## 描く対象を選ぶ

### DrawBodies と DrawSettings

```cpp
#ifdef JPH_DEBUG_RENDERER
void DrawPhysicsDebug(PhysicsSystem& system, MyDebugRenderer& renderer) {
  BodyManager::DrawSettings settings;
  settings.mDrawShape = true;
  settings.mDrawShapeWireframe = true;
  settings.mDrawShapeColor = BodyManager::EShapeColor::SleepColor;
  settings.mDrawCenterOfMassTransform = true;

  system.DrawBodies(settings, &renderer);
  system.DrawConstraints(&renderer);
  system.DrawConstraintLimits(&renderer);
}
#endif
```

`PhysicsSystem` には 4 つの描画関数があります。`DrawBodies(設定, 描画器, 物体のフィルター)` は物体、`DrawConstraints(描画器)` は制約、`DrawConstraintLimits(描画器)` は制約の可動範囲、`DrawConstraintReferenceFrame(描画器)` は制約の基準の座標系を描きます。

`BodyManager::DrawSettings` の項目をまとめて説明します。

形に関する項目です。

- `mDrawShape`（既定 `true`）: すべての物体の形を描きます
- `mDrawShapeWireframe`（既定 `false`）: 塗りつぶしでなく、ワイヤーフレームにします
- `mDrawShapeColor`: 色分けの方法です。次の節で説明します
- `mDrawGetSupportFunction`: 凸な衝突検出に使うサポート関数を描きます
- `mDrawSupportDirection`: そのときどの向きがどのサポート点に対応したかも描きます
- `mDrawGetSupportingFace`: 衝突検出で見つかった、衝突する面を描きます

物体の状態に関する項目です（既定はすべて `false`）。

- `mDrawBoundingBox`: 物体ごとの境界ボックス
- `mDrawCenterOfMassTransform`: 重心の座標軸
- `mDrawWorldTransform`: ワールド変換（重心と違うことがあります）
- `mDrawVelocity`: 速度のベクトル
- `mDrawMassAndInertia`: 質量と慣性（箱に換算して）
- `mDrawSleepStats`: スリープのアルゴリズムの統計

ソフトボディの項目です（[ソフトボディ](softbody.md)）。`mDrawSoftBodyVertices`、`mDrawSoftBodyVertexVelocities`、`mDrawSoftBodyEdgeConstraints`、`mDrawSoftBodyBendConstraints`、`mDrawSoftBodyVolumeConstraints`、`mDrawSoftBodySkinConstraints`、`mDrawSoftBodyLRAConstraints`、`mDrawSoftBodyRods`、`mDrawSoftBodyRodStates`、`mDrawSoftBodyRodBendTwistConstraints`、`mDrawSoftBodyPredictedBounds`。名前のとおりの内容を描きすべて既定は `false` です。拘束の色の付け方は `mDrawSoftBodyConstraintColor`（`ESoftBodyConstraintColor`）で選びます。`ConstraintType` は種類ごと `ConstraintGroup` は並列に解けるグループごと（並列でないグループは赤）、`ConstraintOrder` はさらにグループ内の順番をグラデーションで示します。

### EShapeColor

`mDrawShapeColor` に渡す `EShapeColor` は 6 種類です。

- `InstanceColor`: 物体ごとのランダムな色
- `ShapeTypeColor`: 凸は緑、スケールつきは黄、複合は橙、メッシュは赤
- `MotionTypeColor`（既定）: 静的は灰、運動学的は緑、動的は物体ごとのランダムな色
- `SleepColor`: 静的は灰、運動学的は緑、動的は黄、スリープ中は赤
- `IslandColor`: 静的は灰、アクティブは島ごとのランダムな色、スリープ中は薄い灰
- `MaterialColor`: 形の `PhysicsMaterial` が決める色

スリープが効いているかを見るなら `SleepColor`、どの物体が同じ島に属するかを見るなら `IslandColor` が便利です。

### BodyDrawFilter

`DrawBodies` の第 3 引数に `BodyDrawFilter` を渡すと描く物体を絞れます。`ShouldDraw(const Body&)` を実装して描きたい物体だけ `true` を返します。カメラの近くの物体だけ特定のレイヤーだけのように絞れば、線の数が減ります。

### DrawSettings に出ない内部の描画

`DrawSettings` に出ないシミュレーションの奥の情報は、静的な変数で有効にします。これらは `DebugRenderer::sInstance` で描かれます。

- `ContactConstraintManager::sDrawContactManifolds`: 接触の多様体（接触点と法線）
- `PhysicsSystem::sDrawMotionQualityLinearCast`: 連続衝突検出（`LinearCast`）が使われたとき
- `CharacterVirtual::sDrawConstraints`、`sDrawWalkStairs`、`sDrawStickToFloor`: キャラクターの更新の中身（[キャラクター](character.md)）
- `Shape::sDrawSubmergedVolumes`: 水と相互作用する形の体積

接触点と法線はすり抜けやめり込みの調査に最も役に立ちます。ヘッダーによると `DrawSettings` に出ないものは、Jolt 自身のデバッグ用の機能です。

## 性能

物体が多いと線が数万本になります。次の工夫が効きます。

- 線を溜めてまとめて描きます。1 本ずつ描画命令を出さない
- `BodyDrawFilter` でカメラの近くの物体だけにします
- ボタンでオンとオフを切り替えます（[デバッグ画面](../imgui/debug-ui.md)）
- 本格版では三角形をバッチで描きます。`DebugRendererSimple` は三角形を線に分解するので、重くなります

## 使い方のコツ

- 衝突の形が見た目と合っているか: ワイヤーフレームで描き見た目のメッシュを半透明にします
- すり抜けとめり込み: 形と境界ボックスを描いて、位置関係を見ます
- 重心: `mDrawCenterOfMassTransform` を使います
- ヒンジの動き: `DrawConstraints` と `DrawConstraintLimits` を使います
- 休止: `SleepColor` で色分けしスリープが効いているかを見ます

## よくあるミス

??? failure "`JPH_DEBUG_RENDERER` をライブラリだけに定義して、クラッシュする"
    自分のプロジェクトにも同じ定義が必要です。

??? failure "`Initialize()` を呼ばず球や箱が描かれない"
    基底クラスの既定の形状は `Initialize()` で準備されます。実装のコンストラクタで呼びます。

??? failure "`DrawBodies` を呼んでも何も描かれない"
    `DrawLine` の実装が画面に出ていない（溜めるだけで、描いていない）、`mDrawShape` が `false`、カメラの外、が考えられます。

??? failure "`DrawGeometry` を実装していないため、塗りつぶしの形が出ない"
    `DebugRenderer` を直接継承したときは `CreateTriangleBatch` と `DrawGeometry` も実装が必要です。簡易版なら `DebugRendererSimple` を使います。

??? failure "LOD が切り替わらない"
    `DebugRendererSimple` を使うとき `SetCameraPos` を毎フレーム呼んでいません。

??? failure "デバッグの線が、手前の壁を透けて見える"
    ImGui の描画は深度テストがありません。専用の線描画で深度テストを有効にします。

??? failure "製品版にもデバッグ描画が残っている"
    `JPH_DEBUG_RENDERER` を定義しないビルドにします。

## これだけ覚える

!!! abstract "まとめ"
    - [x] `JPH_DEBUG_RENDERER` をライブラリと自分のプロジェクトで一致して定義する
    - [x] 手軽なのは `DebugRendererSimple`（`DrawLine` と `DrawText3D`）。コンストラクタで `Initialize()`
    - [x] 本格版は `DrawTriangle`、`CreateTriangleBatch`（バッチ）、`DrawGeometry`（LOD つきのジオメトリ）を実装
    - [x] `DrawBodies(DrawSettings, 描画器, 物体のフィルター)` で物体、`DrawConstraints` で制約
    - [x] 接触点などの内部の描画は、静的な変数（`sDrawContactManifolds` など）で有効にする
    - [x] 線やバッチをまとめて描く。製品版では無効

## 参考資料

このページは Jolt のヘッダー（`DebugRenderer.h`、`DebugRendererSimple.h`、`BodyManager.h` の `DrawSettings`、`PhysicsSystem.h` の描画関数）の宣言とそこに書かれたコメントを元にしています。`.cpp` の実装、公式のサンプル（`Samples` のレンダラー）は読んでいません。コードはコンパイルしていません。DirectX 11 への接続の部分は、解説のための骨組みで省略した箇所があります。

- Jorrit Rouwé. JoltPhysics, `Jolt/Renderer/`（MIT ライセンス）. <https://github.com/jrouwe/JoltPhysics>

## 関連ページ

- [Jolt Physics](index.md)
- [ビルドと設定](build.md)
- [キャラクター](character.md)
- [ソフトボディ](softbody.md)
- [ImGui でデバッグ画面](../imgui/debug-ui.md)
- [変換と MVP](../../3d/transforms-mvp.md)
- [SimpleMath](../../gamemath/simplemath.md)
