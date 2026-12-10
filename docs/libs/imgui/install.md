---
title: Dear ImGui の導入（Visual Studio）
tags:
  - 外部ライブラリ
  - GUI
---

# Dear ImGui の導入（Visual Studio）

ほかのライブラリは `vcpkg install` をして `#include` を書けば使えます。Dear ImGui は少し毛色が違います。公式の導入の手引きは**自分のプロジェクトにソースを直接入れる**ことを勧めています。ライブラリとして単独でビルドすることもできますが手引きは導入の途中で自分に余計な問題を作らないために静的ライブラリや共有ライブラリにしないよう勧めています。

理由は ImGui の構成にあります。ImGui の本体は描画の API にもウィンドウの仕組みにも依存しません。それをつなぐ**バックエンド**（`imgui_impl_win32.cpp` や `imgui_impl_dx11.cpp`）が別のファイルになっていて、自分が使う組み合わせの分だけをプロジェクトに足します。この足し算のしやすさがソースを入れる形式の利点です。

このページは Visual Studio でソースを入れる方法、vcpkg、CMake の順に導入を解説します。そのあと Win32 と DirectX 11 または DirectX 12 で、最小限の組み込みを済ませるコード、導入の確認、よくあるエラーを説明します。

!!! tip "ポイント"
    - 基本は**ソースをプロジェクトに入れる**。本体の 4 つの `.cpp`、バックエンドの 2 つの `.cpp`、必要ならデモの 1 つの `.cpp` を足す。
    - ドッキングを使うなら `docking` ブランチを選ぶ。`master` と `docking` はどちらも保守されている。
    - インクルード ディレクトリに `imgui` と `imgui/backends` の両方を足す。
    - 本体とバックエンドは必ず同じ版にそろえる。
    - 導入の確認は `IMGUI_CHECKVERSION()` と `GetVersion()` を呼ぶところまで、画面を出す前に済ませる。

!!! note "このページの資料"
    公式の wiki「Getting Started」（導入の手引き）とリポジトリの `docs/README.md`、`misc/` の README、vcpkg の `imgui` ポートの `vcpkg.json`（版 1.93.1）を読みました。コードは手引きと `example_win32_directx12` を日本語のコメントで書き直したもので、コンパイルして確かめていません。

## 先に公式の例を動かす

公式の手引きは自分のプロジェクトに入れる前に**公式の例のどれかをビルドして実行する**ことを最初に勧めています。リポジトリの `examples/imgui_examples.sln` を Visual Studio で開くと `example_win32_directx11`、`example_win32_directx12`、`example_glfw_opengl3`、`example_sdl3_opengl3` など多数のプロジェクトが入っています。自分が使う SDK が入っていない例はビルドできませんが Win32 と DirectX の例は、Visual Studio だけで動きます。

例のフォルダーは取り込み方の見本になります。**導入でつまずいたらまず例の `main.cpp` と見比べる**のが、公式の勧める解決方法です。例はわざと素朴に書かれています。きれいなフォントを読み込まずデモ ウィンドウはファイルを読めないので、テクスチャの表示などの例は含まれません。

## 導入 {#install}

=== "Visual Studio"

    **1. ブランチを選ぶ**

    取得する前にブランチを決めます。`master`（安定版）と `docking`（ドッキングとマルチビューポートが入った版）の 2 つがありどちらも保守されていていつでも切り替えられます。公式の README はリリースのタグもあるが最新の `master` か `docking` を取るのが、一般に安全でお勧めだと書いています。回帰の不具合は報告されるとすぐ直るとも書いています。エディタを作るなら `docking` ブランチを選びます（[ドッキングとビューポート](docking.md)）。

    取得は `git clone` か GitHub の ZIP です。プロジェクトのサブモジュールにするかフォルダーをコピーしてコミットしてしまうかのどちらかを公式は勧めています。

    ```text
    git clone -b docking https://github.com/ocornut/imgui third_party/imgui
    ```

    **2. ファイルをプロジェクトに足す**

    次のファイルを Visual Studio のソリューション エクスプローラーで、プロジェクトに追加します（追加、既存の項目）。

    - 本体の 4 つ: `imgui.cpp`、`imgui_draw.cpp`、`imgui_tables.cpp`、`imgui_widgets.cpp`。ImGui の中核でルートのフォルダーにあります。公式の手引きはルートの `*.cpp` と `*.h` はすべて足すと書いています
    - デモ: `imgui_demo.cpp`。`ImGui::ShowDemoWindow()` を使えるようにする。全部の部品の見本で学ぶのに最適です。公式はいつでも呼べるようにしておくことを勧めています
    - プラットフォームのバックエンド: `backends/imgui_impl_win32.cpp`。ウィンドウと入力を担当
    - 描画のバックエンド: DirectX 11 なら `backends/imgui_impl_dx11.cpp`、DirectX 12 なら `backends/imgui_impl_dx12.cpp`

    バックエンドはほかにも `imgui_impl_dx9`、`imgui_impl_dx10`、`imgui_impl_opengl3`、`imgui_impl_vulkan`、`imgui_impl_glfw`、`imgui_impl_sdl3` などがあります。自分が使う組み合わせの `.cpp` と `.h` だけを足します（[バックエンドと例](backends.md)）。

    デバッグが楽になる任意のファイルが 3 組あります。

    - `misc/debuggers/imgui.natvis`: Visual Studio のデバッガーで、`ImVector<>` などの ImGui の型を読みやすく表示する。プロジェクトに追加するだけで有効になる
    - `misc/debuggers/imgui.natstepfilter`: ステップ実行で ImGui の小さな関数に入り込まないようにする
    - `misc/cpp/imgui_stdlib.cpp` と `imgui_stdlib.h`: `InputText` に `std::string` を直接渡せるようにする。`#include "misc/cpp/imgui_stdlib.h"` として `ImGui::InputText("名前", &name);` と書ける

    **3. インクルード ディレクトリを足す**

    プロジェクトのプロパティで C/C++、全般、追加のインクルード ディレクトリに次の 2 つを足します。

    ```text
    $(SolutionDir)third_party\imgui
    $(SolutionDir)third_party\imgui\backends
    ```

    手引きの要点は `imgui/` と `imgui/backends/` の**両方**をインクルード パスに足すことです。片方だけだと `imgui.h` は見つかるのに `imgui_impl_win32.h` が見つからない、という症状になります。

    **4. ライブラリをリンクする**

    DirectX 11 を使うなら `d3d11.lib` と `dxgi.lib`、DirectX 12 を使うなら `d3d12.lib` と `dxgi.lib` にリンクします。DX12 のバックエンドは実行時にシェーダーを `D3DCompile` で作るので、`d3dcompiler.lib` が必要ですがソースの中に `#pragma comment(lib, "d3dcompiler")` があり自動でリンクされます。DX11 のバックエンドも同じ仕組みです。自分のアプリがすでに DirectX を使っているならリンクの設定は済んでいるはずです。手引きにも「そのバックエンドが対応する API をすでに使っているアプリならそのままコンパイルとリンクが通る」とあります。リンクの問題の多くは ImGui ではなく下の DirectX や SDL などの導入にあります。

=== "vcpkg"

    ```powershell
    vcpkg install imgui[win32-binding,dx11-binding]:x64-windows
    ```

    `[ ]` の中は使う**機能（feature）**の指定です。vcpkg の `imgui` ポートはバックエンドを機能として切り分けています。ポートの `vcpkg.json`（1.93.1）には次の機能があります。

    - バックエンド（プラットフォーム）: `win32-binding`、`glfw-binding`、`sdl3-binding`、`osx-binding`、`android-binding`、`glut-binding`、`allegro5-binding`
    - バックエンド（描画）: `dx9-binding`、`dx10-binding`、`dx11-binding`、`dx12-binding`、`opengl2-binding`、`opengl3-binding`、`vulkan-binding`、`metal-binding`、`webgpu-binding`、`sdl3-renderer-binding`、`sdlgpu3-binding`
    - `docking-experimental`: ドッキングを有効にしてビルドする。マルチビューポートも同じブランチの機能なのでこの機能で使える
    - `freetype`: フォントの描画を既定の stb_truetype ではなく、FreeType にする。`freetype-svg` は OpenType の SVG フォントにも対応
    - `wchar32`: 文字を 16 ビットでなく 32 ビットで扱う（`ImWchar` を 32 ビットにする）
    - `test-engine`: テスト エンジンもビルドする
    - `libigl-imgui`: libigl 向けのヘッダーを入れる

    マニフェスト モード（`vcpkg.json`）なら次のように書きます。

    ```json
    {
      "dependencies": [
        { "name": "imgui",
          "features": ["win32-binding", "dx12-binding", "docking-experimental"] }
      ]
    }
    ```

    vcpkg 版はバックエンドのヘッダーが `backends/` の下に入るので、`#include <imgui.h>` と `#include <backends/imgui_impl_dx12.h>` のように書きます。ソースを入れる方法の `#include "imgui_impl_dx12.h"` とは少し違います。vcpkg のポートの版は公式の最新より少し遅れることがあります（この調査の時点では、ポートが 1.93.1、公式のソースが `1.93.2 WIP`）。

=== "CMake"

    ImGui は `CMakeLists.txt` を持ちません。自分でライブラリを定義します。

    ```cmake
    include(FetchContent)
    FetchContent_Declare(
      imgui
      GIT_REPOSITORY https://github.com/ocornut/imgui.git
      GIT_TAG docking)                  # ブランチ名またはタグ。固定したいなら、v1.92.0-docking のようなタグにする
    FetchContent_MakeAvailable(imgui)

    # ImGui 本体と、使うバックエンドだけを列挙する
    add_library(imgui STATIC
      ${imgui_SOURCE_DIR}/imgui.cpp
      ${imgui_SOURCE_DIR}/imgui_draw.cpp
      ${imgui_SOURCE_DIR}/imgui_tables.cpp
      ${imgui_SOURCE_DIR}/imgui_widgets.cpp
      ${imgui_SOURCE_DIR}/imgui_demo.cpp
      ${imgui_SOURCE_DIR}/backends/imgui_impl_win32.cpp
      ${imgui_SOURCE_DIR}/backends/imgui_impl_dx11.cpp)
    target_include_directories(imgui PUBLIC ${imgui_SOURCE_DIR} ${imgui_SOURCE_DIR}/backends)
    target_link_libraries(imgui PUBLIC d3d11 dxgi d3dcompiler)       # DX11 の場合
    ```

    `GIT_TAG` にブランチ名を書くと取得のたびに内容が変わる可能性があります。再現できるビルドが必要ならタグかコミットの ID を書きます。公式は自分のアプリにソースを直接入れる形を勧めており静的ライブラリにする場合は、手引きの範囲を超えて自力で解決することになります。

!!! note "ImGui の C++ の標準"
    ImGui 本体は古い C++ でも動くように書かれていて、C++23 でもそのままビルドできます。ビルドの警告が気になるなら `third_party` をプロジェクトの「外部インクルード ディレクトリ」に指定し、警告のレベルを分けます。

### 日本語のソースと /utf-8

ImGui のコードに日本語の文字列リテラルを書くならソースを UTF-8 で保存し、コンパイラに `/utf-8` を渡します。そうしないと MSVC はソースを現在のコード ページで解釈して、文字が化けます（[UTF-8 の設定](../../vs/utf8.md)）。ImGui の既定のフォントは日本語を含まないのでフォントの読み込みも要ります（[フォント](fonts.md)）。

## バックエンドの組み込み（DirectX 11 の最小のコード）

ファイルを入れたあとアプリに足すコードは公式の手引きでは**5 か所**です。DX11 の例を日本語のコメントで示します。完全な例は公式の `example_win32_directx11/main.cpp` にあります。

### 1. インクルード

```cpp
#include "imgui.h"                // ImGui 本体
#include "imgui_impl_win32.h"     // プラットフォーム: Win32
#include "imgui_impl_dx11.h"      // 描画: DirectX 11
```

### 2. 初期化（ウィンドウと DX11 のデバイスを作ったあと）

```cpp
IMGUI_CHECKVERSION();                       // ヘッダーと .cpp の版・構造体の大きさの一致を検査
ImGui::CreateContext();                     // ImGui の状態の入れ物を作る
ImGuiIO& io = ImGui::GetIO();
io.ConfigFlags |= ImGuiConfigFlags_NavEnableKeyboard;   // キーボード操作を有効にする
io.ConfigFlags |= ImGuiConfigFlags_NavEnableGamepad;    // ゲームパッド操作を有効にする
io.ConfigFlags |= ImGuiConfigFlags_DockingEnable;       // docking ブランチのときだけ
ImGui::StyleColorsDark();                   // 配色（省略可）

ImGui_ImplWin32_Init(hwnd);                 // Win32 バックエンド（HWND を渡す）
ImGui_ImplDX11_Init(device, device_context);// DX11 バックエンド（ID3D11Device と ID3D11DeviceContext）
```

`CreateContext` の前に ImGui の関数を呼ぶとアサートで止まります。フォントやスタイルは `CreateContext` のあとバックエンドの `Init` の前後のどちらでも設定できます（[フォント](fonts.md)、[スタイル](style.md)）。

### 3. メイン ループの先頭

```cpp
// （自分の処理で、Win32 のメッセージを取り出して配る）

ImGui_ImplDX11_NewFrame();       // 描画バックエンドの準備
ImGui_ImplWin32_NewFrame();      // 入力、画面の大きさ、経過時間の更新
ImGui::NewFrame();               // ここから、UI を書ける

ImGui::ShowDemoWindow();         // デモ ウィンドウを出す。動作確認に使う
```

呼ぶ順番は描画、プラットフォーム、ImGui です。`ImGui::NewFrame()` を最後にします。

### 4. メイン ループの末尾

```cpp
// （自分の処理で、フレームバッファをクリアし、ゲームの描画を済ませる）

ImGui::Render();                                         // 描画データ（ImDrawData）を作る
ImGui_ImplDX11_RenderDrawData(ImGui::GetDrawData());     // 描画データを、実際に描く

// （自分の処理で、スワップチェーンの Present を呼ぶ）
```

### 5. メッセージ処理（WndProc）の先頭

```cpp
// バックエンドの関数を、自分で宣言する（ヘッダーには入っていない）
extern IMGUI_IMPL_API LRESULT ImGui_ImplWin32_WndProcHandler(HWND, UINT, WPARAM, LPARAM);

LRESULT CALLBACK WndProc(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam) {
  if (ImGui_ImplWin32_WndProcHandler(hwnd, msg, wparam, lparam)) {
    return true;                   // ImGui が処理したメッセージは、ここで終わる
  }
  // （自分のメッセージ処理）
  // io.WantCaptureMouse / WantCaptureKeyboard が true のときは、ゲームにマウスとキー入力を渡さない
  return ::DefWindowProcW(hwnd, msg, wparam, lparam);
}
```

マウスとキーボードをゲームと ImGui のどちらが使うかという調停は、[ゲームでのデバッグ画面](debug-ui.md)と [FAQ](faq.md#input-routing)にあります。

### 6. 終了

```cpp
ImGui_ImplDX11_Shutdown();         // 初期化の逆の順番で解放する
ImGui_ImplWin32_Shutdown();
ImGui::DestroyContext();
```

### DirectX 12 のとき

DX12 は初期化の引数が多くヒープの割り当て関数などアプリ側の準備が要ります。手引きの DX12 のコードは `ImGui_ImplDX12_InitInfo` にデバイス、コマンド キュー、フレーム数、RTV のフォーマット、SRV のヒープと割り当て・返却の関数を入れ `ImGui_ImplDX12_Init(&init_info)` を呼ぶ形です。描画では `ImGui_ImplDX12_RenderDrawData(ImGui::GetDrawData(), command_list)` にコマンド リストを渡します。詳しい解説は[DirectX 12 での初期化](dx12.md)にあります。

## 動作確認：コンパイルとリンクの確認

導入できたかをまず**バージョンを表示する**だけで確かめます。画面に何かを出す前のリンクの段階で問題がないかを見られます。

```cpp
#include <print>

#include "imgui.h"

int main() {
  IMGUI_CHECKVERSION();                                    // ヘッダーとライブラリの、版と構造体の大きさを確認
  ImGuiContext* context = ImGui::CreateContext();
  std::println("Dear ImGui {}", ImGui::GetVersion());      // 例: 1.93.1
  ImGui::DestroyContext(context);
}
```

`IMGUI_CHECKVERSION()` はヘッダーとコンパイルした `.cpp` の版が食い違っていないかを実行時に確かめます。食い違うとアサートで止まります。DLL にしたときや `imconfig.h` の設定がライブラリ側と利用側で違うときの事故を早く見つけられます。このコードはコンパイルして確かめていません。

画面を出したら `ImGui::ShowDemoWindow()` を呼びます。公式の手引きは導入のあとの 3 つの勧めを書いています。デモ ウィンドウを実行し `imgui_demo.cpp` を読んでやり方を知ること。Item Picker である項目を作ったコードにデバッガーを止めること（[ImGui のデバッグ ツール](debug-tools.md)）。そして、`imconfig.h` を編集するか `#define IMGUI_USER_CONFIG "my_imconfig.h"` をビルドの設定に書いてコンパイル時の設定を変えること（[imconfig.h の設定](config.md)）。

## 追加するファイルのまとめ

ソースを入れる場合にプロジェクトに追加するファイルを使う API ごとに並べます。

| 区分 | ファイル | 役割 |
| --- | --- | --- |
| 本体 | `imgui.cpp`、`imgui_draw.cpp`、`imgui_tables.cpp`、`imgui_widgets.cpp` | ImGui の中核 |
| Win32 | `backends/imgui_impl_win32.cpp` | ウィンドウ、入力 |
| DX11 | `backends/imgui_impl_dx11.cpp` | 描画 |
| DX12 | `backends/imgui_impl_dx12.cpp` | 描画（DX12 のとき） |
| デモ（任意） | `imgui_demo.cpp` | `ImGui::ShowDemoWindow()` が使える |
| 任意 | `misc/cpp/imgui_stdlib.cpp`、`misc/debuggers/imgui.natvis` | `std::string` 対応、デバッガーの表示 |

## よくあるエラー

??? failure "LNK2019: `ImGui::…` が未解決"
    `imgui.cpp`、`imgui_draw.cpp`、`imgui_tables.cpp`、`imgui_widgets.cpp` のどれかをプロジェクトに追加していません。本体の 4 つはすべて足します。

??? failure "LNK2019: `ImGui_ImplWin32_…` や `ImGui_ImplDX11_…` が未解決"
    バックエンドの `.cpp` を追加していません。使う API の分の `imgui_impl_*.cpp` を足します。

??? failure "C1083: `imgui_impl_win32.h` を開けない"
    バックエンドのヘッダーは `backends/` フォルダーにあります。追加のインクルード ディレクトリに `backends` も足します。

??? failure "起動時に `IM_ASSERT` で止まる"
    `IMGUI_CHECKVERSION` が食い違っているか `CreateContext` の前に ImGui の関数を呼んでいます。ヘッダーと `.cpp` を同じ版にして `CreateContext` を先に呼びます。

??? failure "LNK2019: `D3DCompile` が未解決（DX11・DX12）"
    `d3dcompiler.lib` がリンクされていません。バックエンドは `#pragma comment(lib, "d3dcompiler")` で自動でリンクしますが MSVC 以外のコンパイラやプロジェクトの設定で、この指示が効かない場合があります。リンカーの入力に `d3dcompiler.lib` を足します。

??? failure "日本語が `???` になるまたは文字化けする"
    ソースの文字コードと `/utf-8` の指定を確かめます。そのうえで、既定のフォントに日本語は入っていないので日本語のフォントを読み込みます（[フォント](fonts.md)）。

## バージョンの注意

ImGui は版が上がると**バックエンドの API が変わる**ことがあります。DX12 バックエンドの `Init` が引数を並べる形から構造体を渡す形に変わった例があります（[DirectX 12 での初期化](dx12.md)）。本体（`imgui.cpp`）とバックエンド（`imgui_impl_*.cpp`）は同じ版の組を使います。片方だけ更新すると `IMGUI_CHECKVERSION` が通ってもバックエンドが使う ImGui 本体の内部の仕様と食い違い描画が崩れる、またはクラッシュします。

古い記事のコードを写すときは `ImGui_ImplXxx_Init` の引数、`ImTextureID` の型（1.91.4 で `void*` から `ImU64` に変更）が、いまの版と同じかをヘッダーで確かめます。

## 関連ページ

- [Dear ImGui（目次）](index.md)
- [バックエンドと例](backends.md)
- [DirectX 12 での初期化](dx12.md)
- [imconfig.h の設定](config.md)
- [ウィジェット一覧](widgets.md)
- [レイアウトとウィンドウ](layout.md)
