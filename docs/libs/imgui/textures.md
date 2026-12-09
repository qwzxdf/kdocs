---
title: テクスチャと画像
tags:
  - 外部ライブラリ
  - GUI
---

# ImGui のテクスチャと画像

エディタを作っているとほぼ必ず「画像を出したい」場面が来ます。アセットのサムネイル、ツールバーのアイコン、そしてゲーム本体の画面そのもの（シーンビュー）です。ImGui には `ImGui::Image()` という画像用の部品がありますが、画像ファイルを読む機能はありません。ImGui は描画 API に口を出さない作りで、テクスチャの作り方は呼び出し側の仕事になっています。

そこで ImGui はテクスチャを**不透明な番号**（`ImTextureID`）として受け取ります。ImGui は中身を見ず描画のときにそのままバックエンドに渡します。バックエンドが番号を本物のテクスチャに戻して、四角形に貼ります。このページはその番号の意味、DirectX 11 での渡し方、画像ファイルの読み込みシーンビュー、UV、1.92 で増えた `ImTextureRef` と `ImTextureData` までを説明します。

!!! tip "ポイント"
    DirectX 11 では `ImTextureID` は `ID3D11ShaderResourceView*`（SRV）をキャストしたものです。画像を出すにはテクスチャを作って SRV を作り `ImGui::Image((ImTextureID)(intptr_t)srv, ImVec2(w, h))` を毎フレーム呼びます。SRV は ImGui が描き終わるまで生かしておく必要があります。ゲームの画面を出したいときはレンダー ターゲットに描いて、その SRV を渡します。

!!! info "このページを読む前に"
    - [Dear ImGui](index.md)（このセクション全体の地図と読む順番）
    - [Dear ImGui の導入（Visual Studio）](install.md)（ImGui の入れ方）
    - [仕組みと最小のコード](basics.md)（1 フレームの流れ。`Render` の後にバックエンドが描く）

## ImTextureID と ImTextureRef {#id}

`ImTextureID` は `imgui.h` で次のように説明されています。バックエンド固有の GPU 上のテクスチャを指す識別子です。レンダラーのバックエンドが自分のネイティブなハンドルをこの中に入れます。型は `ImU64` で 1.91.4 で `void*` から変わりました。ポインターでも整数でも入るようにするためです。`ImTextureID_Invalid`（無効な値）は 0 です。`imconfig.h` で型を変更することもできます。

バックエンドごとに中身は次のとおりです。ImGui の Wiki「Image Loading and Displaying Examples」にある対応表です。

| バックエンド | `ImTextureID` に入れるもの |
| --- | --- |
| DirectX 11 | `ID3D11ShaderResourceView*` |
| DirectX 12 | `D3D12_GPU_DESCRIPTOR_HANDLE`（の `.ptr`） |
| OpenGL | テクスチャ名（`GLuint`） |
| Vulkan | イメージ ビューに対応する `VkDescriptorSet` |
| SDL_Renderer | `SDL_Texture*` |
| WebGPU | `WGPUTextureView` |

1.92 では `ImGui::Image()` などの引数の型が `ImTextureID` から **`ImTextureRef`** に変わりました。`ImTextureRef` は `ImTextureID` か `ImTextureData*` のどちらか一方を持つ少し賢い入れ物です。`ImTextureData*` を持っているときは描画の直前に `GetTexID()` で本物の ID に変換されます。まだ GPU に上がっていないテクスチャでもとりあえず `ImTextureRef` として渡せる、というのが狙いです。フォント アトラスはこの仕組みで管理されています（後述の「ImTextureData」）。

`ImTextureRef` には `ImTextureID` から作るコンストラクターがあります。そのため、普通の使い方ではこれまでと同じに書けます。

```cpp
ID3D11ShaderResourceView* srv = /* 後述の方法で作った SRV */ nullptr;

// SRV のポインターを、いったん整数 (intptr_t) にしてから ImTextureID に変換する
// 版（void* の旧版 / ImU64 の新しい版）によらず書ける形
ImTextureID id = (ImTextureID)(intptr_t)srv;
ImGui::Image(id, ImVec2(128.0f, 128.0f));  // id から ImTextureRef が暗黙に作られる
```

逆向きの変換（`ImTextureRef` から `ImTextureID`）は暗黙には行えません。描画の前では変換が不完全になりうるためです。

## 画像を表示する：Image {#image}

1.92 の `imgui.h` にある画像系の関数は 3 つです。

```cpp
void Image(ImTextureRef tex_ref, const ImVec2& image_size,
           const ImVec2& uv0 = ImVec2(0, 0), const ImVec2& uv1 = ImVec2(1, 1));

void ImageWithBg(ImTextureRef tex_ref, const ImVec2& image_size,
                 const ImVec2& uv0 = ImVec2(0, 0), const ImVec2& uv1 = ImVec2(1, 1),
                 const ImVec4& bg_col = ImVec4(0, 0, 0, 0),
                 const ImVec4& tint_col = ImVec4(1, 1, 1, 1));

bool ImageButton(const char* str_id, ImTextureRef tex_ref, const ImVec2& image_size,
                 const ImVec2& uv0 = ImVec2(0, 0), const ImVec2& uv1 = ImVec2(1, 1),
                 const ImVec4& bg_col = ImVec4(0, 0, 0, 0),
                 const ImVec4& tint_col = ImVec4(1, 1, 1, 1));
```

`Image` が基本形です。第 1 引数が画像、第 2 引数が**画面上の大きさ**（ピクセル）で、画像の元の大きさではありません。元が 1024 ピクセルでも `ImVec2(64, 64)` と書けば 64 ピクセルに縮んで表示されます。`uv0` と `uv1` は画像のどの範囲を表示するかです。既定の `(0,0)`〜`(1,1)` で画像全体です。

`ImageWithBg` は背景の色と色味（ティント）を付けられる版です。`bg_col` は画像の裏に敷く色で透過 PNG の下地になります。`tint_col` は画像に掛ける色です。`ImVec4(1, 0.5f, 0.5f, 1)` なら赤みを帯びアルファを 0.5 にすれば半透明に `ImVec4(0.5f, 0.5f, 0.5f, 1)` なら暗くなります。旧版の `Image` にあった `tint_col` と `border_col` の引数はなくなり色味の指定は `ImageWithBg` に枠は `ImGuiStyleVar_ImageBorderSize` と `ImGuiCol_Border` にまとめられました。

!!! note "古い記事のコードが動かない"
    古い記事の `ImGui::Image(tex, size, uv0, uv1, tint_col, border_col)` は 1.92 ではコンパイルエラーになります。色が要るなら `ImageWithBg` に枠が要るなら `PushStyleVar(ImGuiStyleVar_ImageBorderSize, 1.0f)` に書き換えます。

`ImageButton` は画像がそのままボタンになる部品です。第 1 引数の `str_id` は ID です。同じ画像のボタンを複数並べるとき ID が重なると片方しか反応しないので、`"##play"` のように別の文字列を付けます。戻り値はクリックされたフレームだけ `true` です。旧版の `ImageButton(texture, size, ...)` は ID を取る形に変わっています。

クリックを調べる方法はもう 1 つあります。`Image` の直後に `IsItemClicked()` と `IsItemHovered()` を呼びます。

```cpp
ImGui::Image(id, ImVec2(64, 64));            // 画像を 64x64 で出す
if (ImGui::IsItemClicked()) {                // 直前の項目（画像）がクリックされた
  OnSelect();
}
if (ImGui::IsItemHovered()) {                // マウスが乗っている間だけ
  ImGui::SetTooltip("クリックして選択");      // ツールチップ（文字だけの簡易版）
}
```

`ImageButton` が使う枠や色はスタイルの `ImGuiCol_Button` 系で決まります。画像の角を丸くしたいときは `ImGuiStyleVar_ImageRounding` を使います。詳しくは [スタイルとテーマ](style.md)です。

## DX11 のテクスチャを作る {#dx11}

ImGui に渡す SRV を作る流れは、ふつうの DirectX 11 のテクスチャ作成と同じです。ゲーム側ですでに読み込んでいるテクスチャがあるならその SRV をそのまま `Image` に渡せます（アセット ブラウザーなど）。ここでは、ImGui の Wiki にある方法に沿って、画像ファイルから作る例を書きます。

### ステップ 1: ファイルをピクセルに展開する

PNG や JPG のファイルは圧縮されているので、まず生のピクセル（RGBA、1 ピクセル 4 バイト）に展開します。Wiki の例が使っている `stb_image.h` は 1 つのヘッダーだけで使える単純なライブラリです。

```cpp
#define STB_IMAGE_IMPLEMENTATION   // 実装の本体を出す。プロジェクトの .cpp のうち 1 つだけに書く
#include "stb_image.h"             // 複数の .cpp に書くとリンク エラー（二重定義）になる
```

ファイルのパスを渡す `stbi_load` かメモリ上のデータを渡す `stbi_load_from_memory` で展開します。

```cpp
int width = 0;
int height = 0;
// 最後の引数 4 は「元が何チャンネルでも RGBA の 4 チャンネルに揃える」の意味
unsigned char* pixels = stbi_load(path, &width, &height, nullptr, 4);
if (pixels == nullptr) {
  // 読めなかった。stbi_failure_reason() に理由の文字列が入っている
  return false;
}
```

ファイルが見つからない原因の多くはパスです。相対パスはカレントディレクトリから探されます。文字列リテラルの `\` は `\\` か `/` にします（[フォントのページ](fonts.md#load)にも同じ注意があります）。

### ステップ 2: テクスチャと SRV を作る

展開したピクセルから GPU のテクスチャを作ります。

```cpp
D3D11_TEXTURE2D_DESC desc = {};
desc.Width = width;                              // 横（ピクセル）
desc.Height = height;                            // 縦（ピクセル）
desc.MipLevels = 1;                              // ミップなし（UI 用途なら 1 で十分）
desc.ArraySize = 1;                              // 配列ではない 1 枚
desc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;        // stb が出す 8 ビット RGBA にそのまま合う
desc.SampleDesc.Count = 1;                       // MSAA なし（SRV にする画像は 1 が必須）
desc.Usage = D3D11_USAGE_DEFAULT;                // 作った後は GPU が読むだけ
desc.BindFlags = D3D11_BIND_SHADER_RESOURCE;     // シェーダーから読む（SRV にできる）

D3D11_SUBRESOURCE_DATA data = {};
data.pSysMem = pixels;                           // 初期データ = 展開したピクセル
data.SysMemPitch = width * 4;                    // 1 行のバイト数（RGBA で 1 ピクセル 4 バイト）

ID3D11Texture2D* texture = nullptr;
device->CreateTexture2D(&desc, &data, &texture); // 戻り値（HRESULT）は、実際のコードでは必ず確認する
```

`SysMemPitch` は 1 行が何バイトかです。画像の幅が 4 ピクセルの倍数でなくても、stb の出力は隙間なく詰まっているので、`width * 4` で正しい値になります。ここを間違えると画像が斜めにずれて見えます。

```cpp
D3D11_SHADER_RESOURCE_VIEW_DESC srv_desc = {};
srv_desc.Format = desc.Format;                               // テクスチャと同じ形式
srv_desc.ViewDimension = D3D11_SRV_DIMENSION_TEXTURE2D;      // 2D のテクスチャとして見る
srv_desc.Texture2D.MipLevels = 1;                            // ミップ 1 枚だけ
srv_desc.Texture2D.MostDetailedMip = 0;                      // 一番大きいミップから

ID3D11ShaderResourceView* srv = nullptr;
device->CreateShaderResourceView(texture, &srv_desc, &srv);  // これが ImGui に渡すもの

texture->Release();   // SRV がテクスチャを参照しているので、手元の参照は手放してよい
stbi_image_free(pixels);  // 展開した CPU 側のピクセルはもう要らない
```

SRV は内部でテクスチャへの参照を持っています。そのため、テクスチャ本体の `Release()` を先に呼んでも SRV が生きている限りテクスチャは消えません。SRV を `Release()` したときに一緒に消えます。この `LoadTextureFromFile` の全体は Wiki の例とほぼ同じ形です。出力として SRV と画像の幅・高さを返すと使いやすくなります。

```cpp
bool LoadTextureFromFile(ID3D11Device* device, const char* path,
                         ID3D11ShaderResourceView** out_srv, int* out_width, int* out_height);
```

ゲーム本体のテクスチャの読み込みについては [メッシュとテクスチャ](../../3d/mesh-textures.md)で説明しています。仕組みは同じです。

### 画像の縦横比を保って表示する

`Image` の大きさは自分で決めるので、そのまま 100×100 のように書くと元が縦長の画像が潰れます。表示領域に収めつつ縦横比を保つには小さいほうの倍率に合わせます。

```cpp
ImVec2 avail = ImGui::GetContentRegionAvail();      // 今のウィンドウの残りの領域（ピクセル）
float scale = std::min(avail.x / tex_w, avail.y / tex_h);  // 横と縦、どちらかが先に埋まる倍率
ImVec2 size(tex_w * scale, tex_h * scale);          // 縦横比そのままの大きさ
ImGui::Image(id, size);
```

`GetContentRegionAvail()` が 0 や負になる場合（ウィンドウが極端に小さい）は、`scale` が 0 以下になって画像が消えます。表示するかどうかを先に判断してください。

## ImTextureData：ImGui が自分で管理するテクスチャ {#texturedata}

1.92 ではフォント アトラスのような「ImGui 自身が内容を持っているテクスチャ」を、バックエンドが GPU に作って更新する仕組みになりました。バックエンドが `ImGuiBackendFlags_RendererHasTextures` を立てると、その仕組みが使えます。`ImGui::GetPlatformIO().Textures` に管理対象の `ImTextureData*` の一覧が入っていて、ImGui は毎フレーム、これらのテクスチャの状態（`ImTextureStatus`）を書き換えます。バックエンドはそれを見て必要な処理をします。

状態は 5 つです。`OK` は何もしなくてよい定常状態です。`WantCreate` はバックエンドにテクスチャの作成を求めている状態で、`Pixels` に全体のピクセルが入っています。バックエンドは作った後に `SetTexID()` で ID を教え状態を `OK` に戻します。`WantUpdates` は一部のピクセルだけ更新が必要な状態です。`Updates[]`（または `UpdateRect`）にある矩形だけを送ります。未使用の領域を新しく使い始めた場合も含まれます。`WantDestroy` は破棄を求める状態でバックエンドが破棄して `Destroyed` にします。`Destroyed` は作られていない初期状態です。

`ImTextureData` の主なメンバーは `Status`（状態。`SetStatus()` で変える）、`TexID`（`SetTexID()` で変える）、`Format`（`ImTextureFormat_RGBA32` か `Alpha8`）、`Width` / `Height`、`BytesPerPixel`（4 か 1）、`Pixels`（全体のバッファ）、`UsedRect`（過去と予定の更新を含む範囲）、`UpdateRect`（予定の更新の範囲）、`Updates`（個々の矩形）、`UnusedFrames`（連続して使われなかったフレーム数）、`RefCount`、`UseColors` です。`GetPixels()` は `ImFontAtlas::Clear()` の直後などでポインターが `nullptr` だとアサートします。

ここまではバックエンドを自作する人向けの話です。公式のバックエンドはすでにこの処理をしています。**通常の画像表示に使う必要はありません**。自作の DirectX 11 アプリでは、自分で SRV を作って `ImTextureID` を渡すのが、今でも一番分かりやすい方法です。バックエンドの自作や自分で `ImTextureData` を作って登録する方法は、この資料では読んでおらず解説していません。自作の手順は [バックエンドと例](backends.md)を参照してください。

## ゲームの画面を ImGui のウィンドウに出す：シーンビュー {#sceneview}

エディタのようにゲームの 3D 画面を ImGui のウィンドウの中に出す方法です。ゲームの描画先を画面のバックバッファの代わりに**レンダー ターゲット（テクスチャ）**にします。描き終わったテクスチャの SRV を `Image` で表示します。

<svg class="fig flow" viewBox="0 0 1027 112" role="img" aria-label="シーンビュー：ゲームの画面をテクスチャに描いて、ImGui のウィンドウの中に出す"><defs><marker id="fl66077" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">シーンビュー：ゲームの画面をテクスチャに描いて、ImGui のウィンドウの中に出す</text><line x1="141.0" y1="64.0" x2="199.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl66077)"/><text x="170.0" y="58.0" text-anchor="middle" style="font-size:12px">描く</text><line x1="470.0" y1="64.0" x2="528.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl66077)"/><text x="499.0" y="58.0" text-anchor="middle" style="font-size:12px">読む</text><line x1="610.0" y1="64.0" x2="668.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl66077)"/><text x="639.0" y="58.0" text-anchor="middle" style="font-size:12px">渡す</text><line x1="792.0" y1="64.0" x2="850.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl66077)"/><text x="821.0" y="58.0" text-anchor="middle" style="font-size:12px">表示</text><rect x="28.0" y="44.0" width="110" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="83.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ゲームの描画</text><circle cx="30.0" cy="46.0" r="10" fill="#4c8bf5"/><text x="30.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="202.0" y="44.0" width="265" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="334.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">レンダー ターゲット （テクスチャ）</text><circle cx="204.0" cy="46.0" r="10" fill="#2ea043"/><text x="204.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="531.0" y="44.0" width="76" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="569.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">SRV</text><circle cx="533.0" cy="46.0" r="10" fill="#e5a828"/><text x="533.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="671.0" y="44.0" width="118" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="730.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ImGui::Image</text><circle cx="673.0" cy="46.0" r="10" fill="#e5484d"/><text x="673.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text><rect x="853.0" y="44.0" width="146" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="926.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">シーン ウィンドウ</text><circle cx="855.0" cy="46.0" r="10" fill="#e5484d"/><text x="855.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text></svg>

まず、レンダー ターゲットを持つ小さなクラスを作ります。サイズが変わったときに作り直すのがポイントです。

```cpp
#include <wrl/client.h>   // Microsoft::WRL::ComPtr

#include <d3d11.h>

class SceneView {
 public:
  // ウィンドウの大きさが変わったとき、レンダー ターゲットを作り直す
  void Resize(ID3D11Device* device, int width, int height) {
    if (width <= 0 || height <= 0) {
      return;  // ウィンドウが折りたたまれて 0 になることがある。作ろうとすると失敗する
    }
    if (width == width_ && height == height_) {
      return;  // 大きさが同じなら何もしない（毎フレーム作り直さない）
    }
    width_ = width;
    height_ = height;

    D3D11_TEXTURE2D_DESC desc = {};
    desc.Width = static_cast<UINT>(width);
    desc.Height = static_cast<UINT>(height);
    desc.MipLevels = 1;
    desc.ArraySize = 1;
    desc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
    desc.SampleDesc.Count = 1;                  // MSAA を使うなら、別のテクスチャへ解決（Resolve）してから表示する
    desc.Usage = D3D11_USAGE_DEFAULT;
    desc.BindFlags = D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE;  // 描ける + 読める

    texture_.Reset();   // 古いものを先に解放する（ComPtr の Reset が Release を呼ぶ）
    rtv_.Reset();
    srv_.Reset();
    device->CreateTexture2D(&desc, nullptr, &texture_);
    device->CreateRenderTargetView(texture_.Get(), nullptr, &rtv_);    // 描く側（ゲーム用）
    device->CreateShaderResourceView(texture_.Get(), nullptr, &srv_);  // 読む側（ImGui::Image 用）
  }

  ID3D11RenderTargetView* Rtv() const { return rtv_.Get(); }
  ID3D11ShaderResourceView* Srv() const { return srv_.Get(); }
  int Width() const { return width_; }
  int Height() const { return height_; }

 private:
  Microsoft::WRL::ComPtr<ID3D11Texture2D> texture_;
  Microsoft::WRL::ComPtr<ID3D11RenderTargetView> rtv_;
  Microsoft::WRL::ComPtr<ID3D11ShaderResourceView> srv_;
  int width_ = 0;
  int height_ = 0;
};
```

`BindFlags` に `D3D11_BIND_RENDER_TARGET` と `D3D11_BIND_SHADER_RESOURCE` を両方入れるのが肝心です。前者でゲームがこのテクスチャに描き込め後者で ImGui が読めます。深度バッファも同じ大きさで作り直す必要があります（ここでは省略しています）。

毎フレームの流れは次のとおりです。ImGui のウィンドウを先に組み立て、そこで得た大きさでレンダー ターゲットを整えてから、ゲームを描きます。

```cpp
// --- 1. ImGui のウィンドウを組み立てる（まだ何も描いていない） ---
ImGui::PushStyleVar(ImGuiStyleVar_WindowPadding, ImVec2(0, 0));  // 余白を 0 に。画像をウィンドウいっぱいに出す
if (ImGui::Begin("シーン")) {
  ImVec2 size = ImGui::GetContentRegionAvail();        // ウィンドウの中身の大きさ（ピクセル）
  scene_view.Resize(device, (int)size.x, (int)size.y); // 大きさが変わったときだけ作り直す
  ImGui::Image((ImTextureID)(intptr_t)scene_view.Srv(), size);  // 前フレームまでに描いた絵を出す
}
ImGui::End();                     // Begin の戻り値に関係なく必ず呼ぶ
ImGui::PopStyleVar();             // Push と数を合わせる
ImGui::Render();                  // 描画データを確定する（ここまでの ImGui の呼び出しが対象）

// --- 2. ゲームをレンダー ターゲットに描く ---
context->OMSetRenderTargets(1, &rtv, depth_stencil_view);  // 出力先をシーンのテクスチャにする
RenderGame();                                              // カメラの aspect はテクスチャの縦横比にする

// --- 3. バックバッファに戻して、ImGui を重ねる ---
context->OMSetRenderTargets(1, &back_buffer_rtv, nullptr);
ImGui_ImplDX11_RenderDrawData(ImGui::GetDrawData());
```

順番に注意が必要です。`Image` に渡した SRV は ImGui の描画（3.）で読まれます。同じ SRV をゲームの描画（2.）では書き込み先として使っています。同じテクスチャを同時に出力と入力にしてはいけません。この流れでは 2. で描き終わった後に 3. で読むので問題ありません。ただし、`Image` を呼んだ時点で表示される絵は**1 フレーム前**の結果になります（組み立ての時点では、今フレームの描画がまだ終わっていないため）。大きさが変わった直後の 1 フレームは、作り直した直後の未初期化のテクスチャを表示します。気になる場合はサイズ変更の直後は先にゲームを描いてから `Image` を呼ぶ順番にします。

シーンビューで気をつけることがいくつかあります。

- **縦横比。** ウィンドウの縦横比をカメラの `aspect` に反映します（[射影](../../3d/projection.md)）。反映しないと画像が伸びます。
- **大きさが 0。** ウィンドウが折りたたまれると `GetContentRegionAvail()` が 0 になります。`Resize` で弾きます。
- **マウスの位置。** ゲーム内のクリック位置はウィンドウの左上を原点にした座標に変換します。`ImGui::GetItemRectMin()`（直前に出した `Image` の左上）を引くと求まります（[ピッキング](../../3d/picking-raycast.md)）。
- **入力の振り分け。** シーンビューの上にマウスがあるときだけゲームに入力を渡します。`ImGui::IsItemHovered()` を `Image` の直後に調べるか `IsWindowHovered()` / `IsWindowFocused()` を使います。ImGui のウィンドウ全体のマウス占有を調べる `io.WantCaptureMouse` は、シーンビュー上でも `true` になるので、そのまま使うとゲームが入力を受けなくなります。[FAQ](faq.md)で入力の振り分けを扱っています。

DirectX 12 では事情が少し違います。1.91.5 以降、SRV のディスクリプターは**アプリが確保**し、`ImTextureID` にはその GPU ハンドルの `.ptr` を入れます。確保の方法は [DirectX 12 での初期化まとめ](dx12.md)にあります。1 フレームの描画が終わるまで、ディスクリプターとリソースを解放しないのは、DX11 と同じです。

## 画像のボタンとアイコン {#icons}

ツールバーのアイコンのように画像をボタンにするには `ImageButton` を使います。

```cpp
// str_id "##play" が ID。画像だけのボタンなので、見える文字は無い
if (ImGui::ImageButton("##play", (ImTextureID)(intptr_t)icon_play_srv, ImVec2(24, 24))) {
  Play();  // 押されたフレームだけ true
}
if (ImGui::BeginItemTooltip()) {      // 直前のボタンにマウスが乗っているとき（少し待ってから出る）
  ImGui::TextUnformatted("再生");
  ImGui::EndTooltip();                // BeginItemTooltip が true のときだけ呼ぶ
}
```

画像ファイルを用意せずフォントの文字としてアイコンを出す方法もあります。色もサイズも変えやすくテキストの隣に置くと揃います。[フォントのアイコン フォント](fonts.md#icons)を見てください。

## UV とスプライトシート {#uv}

`uv0` と `uv1` を指定すると画像の一部だけを表示できます。**UV**は画像の左上を `(0,0)`、右下を `(1,1)` とする座標です。画像全体は `(0,0)`〜`(1,1)` です。アイコンを 1 枚の画像にまとめた**スプライトシート**から、1 つを切り出すのに使います。

```cpp
const int kColumns = 8;                    // シートの横のコマ数
const int kRows = 8;                       // シートの縦のコマ数
const float cell_u = 1.0f / kColumns;      // 1 コマの横幅を UV で表したもの（0.125）
const float cell_v = 1.0f / kRows;         // 1 コマの縦幅を UV で表したもの

int index = 10;                            // 取り出したいコマの番号（左上から右へ、行ごとに）
int column = index % kColumns;             // 10 % 8 = 2 列目
int row = index / kColumns;                // 10 / 8 = 1 行目

ImVec2 uv0(column * cell_u, row * cell_v);                  // コマの左上: (0.25, 0.125)
ImVec2 uv1((column + 1) * cell_u, (row + 1) * cell_v);      // コマの右下: (0.375, 0.25)
ImGui::Image((ImTextureID)(intptr_t)sheet_srv, ImVec2(32, 32), uv0, uv1);
```

UV の原点が左上であることは DirectX では普通の約束です。OpenGL のテクスチャを使うと上下が逆になることがありその場合は `uv0` と `uv1` の `y` を入れ替えます（Wiki にも、「Y を入れ替えると上下が反転する」と書かれています）。画像の一部を拡大して見せたいときはピクセルの座標をテクスチャの大きさで割って UV にします。大きさを変えて UV は同じままにすれば、同じ範囲が拡大縮小されます。

アイコンを 1 枚にまとめる利点は読み込むファイルとテクスチャの数が減ることです。ImGui の描画も同じテクスチャが続けば 1 回のドロー コールにまとめられます。

### 虫めがねのツールチップ

画像の上にマウスを乗せると拡大して見せる表示です。公式のデモにも似た例があります。

```cpp
ImVec2 pos = ImGui::GetCursorScreenPos();     // 画像の左上（画面上の座標）
ImGui::Image(id, ImVec2(tex_w, tex_h));       // 画像を原寸で出す
if (ImGui::BeginItemTooltip()) {              // 画像にマウスが乗っているとき
  ImGuiIO& io = ImGui::GetIO();
  float region = 32.0f;                       // 拡大して見たい範囲の大きさ（元の画像のピクセル）
  float zoom = 4.0f;                          // 倍率
  // マウスの位置を中心にした範囲の左上。画像の外に出ないように 0〜(大きさ - 範囲) に収める
  float x = std::clamp(io.MousePos.x - pos.x - region * 0.5f, 0.0f, tex_w - region);
  float y = std::clamp(io.MousePos.y - pos.y - region * 0.5f, 0.0f, tex_h - region);
  ImVec2 uv0(x / tex_w, y / tex_h);                           // ピクセル座標を UV に直す
  ImVec2 uv1((x + region) / tex_w, (y + region) / tex_h);
  ImGui::Image(id, ImVec2(region * zoom, region * zoom), uv0, uv1);
  ImGui::EndTooltip();
}
```

クランプを忘れると画像の端でマウスを動かしたとき UV が 0〜1 の外に出ます。繰り返しの設定のサンプラーなら反対側の絵が混ざり端の色を引き伸ばす設定なら縁が伸びます。`std::clamp` には `<algorithm>` が必要です。

## サンプラーとレンダー ステート {#sampler}

ImGui が画像を貼るときのフィルターは、バックエンドが決めます。DX11 のバックエンドは通常はバイリニア（なめらかに補間）のサンプラーを使います。ピクセル アートを拡大してドットをくっきり見せたいときは、これでは困ります。

1.92 の Wiki では `ImGui::GetPlatformIO().DrawCallback_SetSamplerNearest` と `DrawCallback_SetSamplerLinear` という描画コールバックが用意されています。これを `ImDrawList::AddCallback` で挟んでサンプラーを切り替えます。

```cpp
ImDrawList* draw_list = ImGui::GetWindowDrawList();                        // 今のウィンドウの描画リスト
ImGuiPlatformIO& platform_io = ImGui::GetPlatformIO();
draw_list->AddCallback(platform_io.DrawCallback_SetSamplerNearest, nullptr);  // ここから最近傍法に切り替え
ImGui::Image(pixel_art_id, ImVec2(256, 256));                              // ドットがくっきり出る
draw_list->AddCallback(platform_io.DrawCallback_SetSamplerLinear, nullptr);   // 元に戻す（他の部品がぼやけないように）
```

戻し忘れると以降の ImGui の全部の描画が最近傍になりフォントが荒くなります。この機能の有無はバックエンドの版によります。Wiki は 1.92.8 で追加されたと書いています。古い版ではバックエンドの自作や独自の描画コールバックが必要です。同じ Wiki には 1.91.3 から `Renderer_RenderState`（バックエンドが描画中に公開する状態）で、DX11 の例が自分でポイント サンプラーを設定してから、`nullptr` で既定に戻す形で書かれています。

## 色空間（ガンマ）と透明 {#gamma}

ImGui の色は基本的に「渡した値がそのまま画面に出る」前提です。バックバッファが `DXGI_FORMAT_R8G8B8A8_UNORM` ならそのままです。バックバッファを `_UNORM_SRGB` にしている場合は、シェーダーの出力が sRGB に変換されるので、ImGui の UI の色が明るく淡くなります。UI を正しい色で出すにはバックバッファを UNORM にするか変換を打ち消す処理が必要です。FAQ にこの話があります（[FAQ](faq.md)）。

画像側も同じです。sRGB の画像（普通の PNG の見た目）を `_SRGB` の SRV にすると、読むときにリニアに変換されそれをそのまま UNORM のバックバッファに書くと暗く見えます。UI に出す画像は `R8G8B8A8_UNORM` の SRV にするのが素直です。

PNG の透明はそのままアルファとして表示されます。ストレート アルファ（RGB にアルファが掛かっていない）を前提としたブレンドです。縁に黒い線が出る場合は元の画像が乗算済みアルファか縁の色の問題です。

## 画像が表示されない・ずれるときの調べ方 {#debug}

`ImGui::ShowMetricsWindow()` の「DrawLists」で、`Image` が作るドロー コマンドの `TexID` と頂点の UV を見られます。画像を出しているのに黒い四角になる場合は、`TexID` が期待した値かを最初に確かめます。`TexID` が 0（無効）なら SRV が `nullptr` です。この画面の使い方は [ゲームでのデバッグ画面](debug-ui.md)で説明しています。

描画を RenderDoc などでキャプチャすると、ImGui の描画の中でどのテクスチャが何番にバインドされているか分かります。キャプチャで SRV が正しく入っているのに黒い場合は、テクスチャ自体に絵が入っていません（`pSysMem` が違うレンダー ターゲットに描けていない、など）。

## 描画の注意

- **ステートの保存。** `ImGui_ImplDX11_RenderDrawData` は自分が変えたパイプライン ステートを元に戻します。ゲームのステートを壊すことはありません。ただし、ゲームの描画が終わった後に ImGui を呼ぶのが基本です。
- **テクスチャは毎フレーム作らない。** 読み込みは 1 回です。毎フレーム `CreateTexture2D` を呼ぶと極端に重くなります。
- **大きな画像。** 画面に出す大きさへ縮小されて表示されますが、GPU は元の大きさのテクスチャを持ち続けます。アセットの一覧のサムネイルはあらかじめ縮小版を作って読み込みます。ミップマップを作ると縮小がきれいになります。

## 参考資料

- Dear ImGui Wiki「Image Loading and Displaying Examples」（https://github.com/ocornut/imgui/wiki/Image-Loading-and-Displaying-Examples）。OpenGL・DX11・DX12・Vulkan・SDL・WebGPU の例の説明を読みました。DX11 の要約だけをこのページで説明しています。
- Dear ImGui `imgui.h`（`ImTextureID`、`ImTextureRef`、`ImTextureData`、`ImTextureStatus`、`ImGuiPlatformIO` の節）。版は 1.93.2 WIP です。
- 読んでいないもの: DX11 バックエンド（`imgui_impl_dx11.cpp`）のソース。サンプラーやブレンドの細かい挙動、sRGB の扱いの節は一般的な説明を含み実装で確かめていません。Vulkan・SDL_GPU の例は解説していません。
- このページのコードは**コンパイルして確かめていません**。

## よくあるミス

??? failure "画像が真っ黒・何も出ない"
    SRV が `nullptr` か `stbi_load` が失敗しています（パス違い）。`BindFlags` に `D3D11_BIND_SHADER_RESOURCE` が入っていないと SRV を作れず `CreateShaderResourceView` が失敗します。HRESULT を必ず確認します。

??? failure "`ImGui::Image` にテクスチャそのものを渡している"
    `ID3D11Texture2D*` ではなく `ID3D11ShaderResourceView*` を渡します。型が違ってもポインターのキャストはコンパイルが通るので、実行時に落ちます。

??? failure "フレームの途中で SRV を解放してクラッシュする"
    `Image` に渡した SRV は `RenderDrawData` が終わるまで読まれます。同じフレームの描画の前に `Release()` すると、解放済みのオブジェクトを読んで落ちます。入れ替えるときは次のフレームの描画が終わるまで古いものを持ち続けます。

??? failure "古い記事の `Image(tex, size, uv0, uv1, tint, border)` がエラーになる"
    1.92 では引数が変わりました。色味は `ImageWithBg`、枠は `ImGuiStyleVar_ImageBorderSize` にします。

??? failure "シーンビューがぼやける・伸びる"
    ウィンドウの大きさに合わせて、レンダー ターゲットを作り直していません。`GetContentRegionAvail()` を使って大きさが変わったときだけ作り直します。

??? failure "シーンビューのクリックがゲームに届かない・ずれる"
    `io.WantCaptureMouse` はシーンビューの上でも `true` です。`IsItemHovered()` などでシーンビュー上かを判断します。座標は `GetItemRectMin()` を引いて画像内の座標にします。

??? failure "画像が上下逆に出る"
    UV の向き（`uv0` と `uv1` の `y` の入れ替え）かレンダー ターゲットの Y の向きの問題です。

??? failure "色が暗い・薄い"
    sRGB の扱いを確認します。バックバッファか SRV が `_SRGB` になっていないかを調べます。

## これだけ覚える

!!! abstract "まとめ"
    - [x] ImGui は画像を持たず `ImTextureID`（DX11 では SRV のポインター）を受け取って描く
    - [x] 表示は `ImGui::Image((ImTextureID)(intptr_t)srv, 大きさ, uv0, uv1)`。色味が要るなら `ImageWithBg`
    - [x] 画像ファイルは `stb_image` で展開し、`CreateTexture2D` → `CreateShaderResourceView` で SRV にする
    - [x] シーンビュー ＝ レンダー ターゲットに描いて、その SRV を `Image` で出す。ウィンドウの大きさに合わせて作り直す
    - [x] 1.92 では引数が `ImTextureRef` に変わった。`ImTextureData` はバックエンドが扱う
    - [x] SRV は描画が終わるまで解放しない。`WantCaptureMouse` とは別にシーンビュー上かを判断する

## 関連ページ

- [Dear ImGui](index.md)
- [バックエンドと例](backends.md)
- [DirectX 12 での初期化まとめ](dx12.md)
- [ドッキングとビューポート](docking.md)
- [日本語フォントとアイコン](fonts.md)
- [スタイルとテーマ](style.md)
- [メッシュとテクスチャ](../../3d/mesh-textures.md)
- [射影](../../3d/projection.md)
