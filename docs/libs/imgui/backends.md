---
title: ImGui のバックエンドと例
tags:
  - 外部ライブラリ
  - GUI
---

# ImGui のバックエンドと例

Dear ImGui 本体（ルートにある `imgui.cpp` など）は、ウィンドウを作りません。マウスの位置も読みません。三角形も描きません。本体がやるのは「この入力があったら、この三角形の並びを出す」という計算だけです。入力を集めてできた三角形を実際の画面に出す部分が**バックエンド**で、`backends/` フォルダーに OS や描画 API ごとに用意されています。

ゲーム エンジンに ImGui を入れるなら自分のエンジンが使っている OS と描画 API に合うバックエンドを、2 つ選ぶことから始まります。このページでは標準で入っているバックエンドの一覧、選び方、公式の例、そして自作するときに何を実装するかを公式の `docs/BACKENDS.md` と `docs/EXAMPLES.md` に沿って説明します。

!!! info "このページを読む前に"
    - [仕組みと最小のコード](basics.md)（1 フレームの流れ。バックエンドの関数がどこで呼ばれるか）
    - [導入（Visual Studio）](install.md)（バックエンドのファイルを足す手順）

読んだのは公式の `docs/BACKENDS.md` と `docs/EXAMPLES.md`（どちらも master）の全体です。バックエンドのソース コード自体は読んでいません。`ImGuiPlatformIO` の各関数の詳しい引数はヘッダーを読んでいないので書きません。

## プラットフォームとレンダラー {#roles}

バックエンドは**プラットフォーム**と**レンダラー**の 2 つの役割に分かれます。

プラットフォームの役割は入力・カーソルの形・時間・ウィンドウです。マウスとキーボードの入力を `ImGuiIO` に流し込み `io.DeltaTime`（前のフレームからの秒数）と `io.DisplaySize`（ウィンドウの大きさ）を毎フレーム設定し、ImGui が指定したカーソルの形を OS に反映します。

レンダラーの役割はフォントのテクスチャの作成と更新、そして ImGui が出した「テクスチャ付きの三角形の並び」をクリップしながら描くことです。

アプリはふつうプラットフォームを 1 つレンダラーを 1 つ選んで、ImGui 本体と合わせて使います。Win32 のウィンドウで DirectX 11 を使うなら `imgui_impl_win32` と `imgui_impl_dx11` です。1 つのバックエンドが両方の役割をまとめて持つ高水準なフレームワーク用のものもあります。

<svg class="fig flow" viewBox="0 0 820 170" role="img" aria-label="プラットフォームとレンダラーの間に ImGui 本体がある">
<defs><marker id="bk1" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<rect x="10" y="50" width="170" height="70" rx="6" fill="rgba(76,139,245,0.22)" stroke="currentColor"/>
<text x="95" y="80" text-anchor="middle" font-size="14">プラットフォーム</text>
<text x="95" y="102" text-anchor="middle" font-size="12">imgui_impl_win32 など</text>
<rect x="325" y="50" width="170" height="70" rx="6" fill="rgba(229,170,40,0.28)" stroke="currentColor"/>
<text x="410" y="80" text-anchor="middle" font-size="14">ImGui 本体</text>
<text x="410" y="102" text-anchor="middle" font-size="12">imgui.cpp など</text>
<rect x="640" y="50" width="170" height="70" rx="6" fill="rgba(76,139,245,0.22)" stroke="currentColor"/>
<text x="725" y="80" text-anchor="middle" font-size="14">レンダラー</text>
<text x="725" y="102" text-anchor="middle" font-size="12">imgui_impl_dx11 など</text>
<line x1="180" y1="70" x2="323" y2="70" stroke="currentColor" marker-end="url(#bk1)"/>
<text x="252" y="62" text-anchor="middle" font-size="12">入力・時間・画面の大きさ</text>
<line x1="495" y1="70" x2="638" y2="70" stroke="currentColor" marker-end="url(#bk1)"/>
<text x="567" y="62" text-anchor="middle" font-size="12">ImDrawData（三角形）</text>
<line x1="638" y1="100" x2="497" y2="100" stroke="currentColor" marker-end="url(#bk1)"/>
<text x="567" y="118" text-anchor="middle" font-size="12">テクスチャ要求への応答</text>
<line x1="323" y1="100" x2="182" y2="100" stroke="currentColor" marker-end="url(#bk1)"/>
<text x="252" y="118" text-anchor="middle" font-size="12">カーソルの形</text>
</svg>

本体はどちらのバックエンドも知りません。`ImGuiIO` と `ImDrawData` というデータだけでやり取りします。だから、バックエンドの差し替えは `imgui_impl_xxx` の 2 つのファイルを替えるだけで済みます。

## 標準で入っているバックエンド {#standard}

標準のバックエンドは `imgui_impl_XXXX.cpp` と `imgui_impl_XXXX.h` の 2 つのファイルの組です。

### プラットフォーム

`imgui_impl_win32.cpp` は Windows の API を直接使うバックエンドです。Windows だけで動きます。自分でウィンドウを作るゲーム エンジンには、これがいちばん素直です。マルチ ビューポートを使うときも Win32 のバックエンドは、ほかより細かい所までうまく処理します。

`imgui_impl_glfw.cpp` は GLFW 用で Windows・macOS・Linux などで動きます。`imgui_impl_sdl2.cpp` と `imgui_impl_sdl3.cpp` は SDL 用で、Windows・macOS・Linux・iOS・Android で動きます。ゲームパッドの入力にも強いので、ゲームではよく使われます。

`imgui_impl_android.cpp` は Android のネイティブ アプリ API、`imgui_impl_osx.mm` は macOS のネイティブ API、`imgui_impl_qnx.cpp` は QNX Screen 用です。macOS のネイティブ版は GLFW や SDL のバックエンドより機能が少ない、と公式は書いています。`imgui_impl_glut.cpp` は GLUT と FreeGLUT 用ですが、古いので公式は勧めていません。

### レンダラー

DirectX は `imgui_impl_dx9.cpp`、`imgui_impl_dx10.cpp`、`imgui_impl_dx11.cpp`、`imgui_impl_dx12.cpp` の 4 つです。DirectX 12 のバックエンドは、初期化が長いので[DirectX 12 での初期化まとめ](dx12.md) に分けてあります。

Apple 系は `imgui_impl_metal.mm`（Metal）と `imgui_impl_metal4.mm`（Metal 4）です。Objective-C からも C++ からも使えます。

OpenGL 系は 2 つあります。`imgui_impl_opengl3.cpp` は OpenGL 3 と 4、OpenGL ES 2 と 3、WebGL に対応します。`imgui_impl_opengl2.cpp` は昔の固定機能パイプラインを使う OpenGL 2 用で、シェーダーを使う今の OpenGL のコードとは混ぜられません。

`imgui_impl_vulkan.cpp` は Vulkan、`imgui_impl_wgpu.cpp` は WebGPU（Web とデスクトップの両方）です。SDL 系のレンダラーは 3 つあります。`imgui_impl_sdlgpu3.cpp` は SDL3 の移植性のある 3D 描画 API（SDL_GPU）用です。`imgui_impl_sdlrenderer2.cpp` は SDL2 の SDL_Renderer 用で、SDL 2.0.18 以降が必要です。`imgui_impl_sdlrenderer3.cpp` は SDL3 の SDL_Renderer 用で、SDL3 なら SDL_GPU のほうが勧められています。

### 高水準なフレームワーク用

`imgui_impl_allegro5.cpp`（Allegro 5）はプラットフォームとレンダラーの両方を 1 つのファイルでまかないます。`imgui_impl_null.cpp` は何も出さないヘッドレスのバックエンドです。ImGui 本体がいろいろな環境でコンパイルできるかを確かめるために使います。

Emscripten（ブラウザー向けのビルド）は、公式がサポートしています。SDL2 + GL、SDL3 + GL、GLFW + GL、GLFW + WebGPU の例が、Emscripten でビルドして動きます。

### どれを選ぶか

移植性のあるアプリで迷ったときは公式は SDL3（`imgui_impl_sdl3.cpp`）を勧めています。次に SDL2、GLFW、そして Sokol（`util/sokol_imgui.h`。SDL や GLFW より低水準）です。Windows だけで自分で Win32 のウィンドウを管理しているなら、Win32 と DirectX 11 または 12 の組み合わせです。自作のゲーム エンジンがすでに DirectX 11 で描いているならレンダラーを増やす必要はありません。

公式の Wiki の Bindings のページには、標準以外のサードパーティのバックエンドが多数載っています。Unity・Unreal Engine・Godot・Ogre・SFML・Cinder・openFrameworks・MonoGame・GameMaker Studio 2 などです。

## 公式の例（examples フォルダー） {#examples}

`examples/` には標準のバックエンドの組み合わせごとにそのまま動く完全なアプリが入っています。自分のエンジンに組み込む前に近い組み合わせの `main.cpp` を読むのが、いちばん早い理解の方法です。公式は標準のバックエンドを使えば、既存のアプリへの組み込みは 20 行未満で済むと書いています。

| 例 | 組み合わせ | メモ |
| --- | --- | --- |
| `example_win32_directx11` | Win32 + DirectX 11 | Windows のみ。このサイトの最小コードの元 |
| `example_win32_directx12` | Win32 + DirectX 12 | 長い |
| `example_win32_directx9` / `directx10` | Win32 + DirectX 9 / 10 | Windows のみ |
| `example_win32_opengl3` | Win32 + OpenGL 3 | プログラマブル パイプライン |
| `example_win32_vulkan` | Win32 + Vulkan | |
| `example_sdl3_directx11` | SDL3 + DirectX 11 | Windows のみ |
| `example_sdl3_opengl3` | SDL3 + OpenGL 3 / ES | Emscripten 対応 |
| `example_sdl3_sdlgpu3` | SDL3 + SDL_GPU | |
| `example_sdl3_sdlrenderer3` | SDL3 + SDL_Renderer | |
| `example_sdl3_vulkan` / `wgpu` / `metal` | SDL3 + 各 API | Metal は Mac のみ |
| `example_sdl2_directx11` / `opengl3` / `vulkan` | SDL2 + 各 API | OpenGL 3 は Emscripten 対応 |
| `example_sdl2_sdlrenderer2` | SDL2 + SDL_Renderer | SDL 2.0.18 以降 |
| `example_glfw_opengl3` | GLFW + OpenGL 3 | 現代の GL ではこれが基本 |
| `example_glfw_vulkan` / `wgpu` / `metal` | GLFW + 各 API | Metal は Mac のみ |
| `example_android_opengl3` | Android + OpenGL ES | |
| `example_apple_metal` / `opengl3` ほか | macOS / iOS | Xcode のプロジェクト |
| `example_qnx_opengl3` / `vulkan` | QNX Screen | QNX の再帰 make を使う |
| `example_allegro5` | Allegro 5 | |
| `example_null` | なし（ヘッドレス） | ウィンドウも出力もない |
| `example_*_opengl2`、`example_glut_opengl2` | 古い OpenGL 2 / GLUT | 資料として読む用 |

この表はファイルの名前から探す索引です。それぞれの例の組み合わせは名前（`プラットフォーム_描画 API`）がそのまま表しています。Vulkan と DirectX 12 の例が長いのは、API 自体がスワップチェーンや同期の準備をアプリに求めるからです。Vulkan の例の `main.cpp` は `imgui_impl_vulkan.h/cpp` にあるヘルパー関数を使っています。

ビルドは Linux と macOS には Makefile、Visual Studio 2008 以降にはバッチ ファイル、Visual Studio 2012 以降には `.sln`、Apple の例には Xcode プロジェクトがあります。外部のウィンドウ ライブラリに依存する例を全環境向けにそろえて保つのは難しいので、CMake の公式なビルドはありません。自分のコードベースに `imgui_impl_xxx` のファイルを取り込む形が基本です。

### 呼び出しの順番（どの例でも同じ） {#frame}

どの例の `main.cpp` も次の順番で呼びます。`XXXX` はバックエンドの名前です。

```cpp
// 初期化（アプリの起動時に 1 回）
ImGui::CreateContext();                  // コンテキストを作る。最初に呼ぶ
ImGui_ImplWin32_Init(hwnd);              // プラットフォームを初期化する（ウィンドウのハンドルを渡す）
ImGui_ImplDX11_Init(device, context);    // レンダラーを初期化する。バックエンドごとに引数が違う

// 毎フレームの最初
ImGui_ImplDX11_NewFrame();               // レンダラーのフレーム準備。内部で必要なら GPU のリソースを作る
ImGui_ImplWin32_NewFrame();              // プラットフォームのフレーム準備。DeltaTime、DisplaySize、マウスを更新する
ImGui::NewFrame();                       // ImGui の 1 フレームを始める。ここから ImGui::Begin などを呼べる

// ... ここで ImGui::Begin() などを呼ぶ ...

// 毎フレームの最後
ImGui::Render();                         // 描画データ（ImDrawData）を作る。まだ何も描かない
ImGui_ImplDX11_RenderDrawData(ImGui::GetDrawData());   // 実際の描画。バックエンドが GPU に出す

// 終了（アプリの終了時に 1 回）
ImGui_ImplDX11_Shutdown();               // 初期化と逆の順で後始末する
ImGui_ImplWin32_Shutdown();
ImGui::DestroyContext();                 // 最後にコンテキストを捨てる
```

初期化では先に `CreateContext` を呼んでから、各バックエンドを初期化します。毎フレームの先頭は 2 つのバックエンドの `NewFrame` の後に `ImGui::NewFrame` です。順番を変えると `DisplaySize` が 0 のままになったり `DeltaTime` が未設定のままになったりして、ImGui が assert を出します。終了は逆の順です。このコードはこのページで書いたもので、コンパイルしていません。実際に動く完全な形は [仕組みと最小のコード](basics.md) にあります。

### マウス カーソルの遅れ {#latency}

ImGui を使うとカーソルの動きが遅れて感じられることがあります。ImGui 自体が足す遅れはごくわずかです。`NewFrame` の前に最後に `io.AddMousePosEvent()` で渡した位置が、そのフレームの終わりのウィンドウの位置を決めるからです。

遅れて感じるのは OS のカーソルが、ハードウェアの経路で描かれているからです。グラフィックス API で描いた内容より滑らかに動いて見えます。`io.MouseDrawCursor` を有効にすると ImGui が自分でカーソルを描くので、見え方を比べられます。60 FPS のソフトウェア カーソルは、重く感じやすいのでドラッグ中だけ有効にするのが普通です。ディスプレイやドライバーが足す遅れの切り分けには、カーソルの下に単純な 2D 図形を描いて試します。

## バックエンドを自作する {#custom-backend}

公式は自作を勧めていません。自作のバックエンドは標準のものより機能が少なくバグが多くなりがちです。描画側（レンダラー）を書くのは簡単ですが、入力側（プラットフォーム）は難しく、バグが入りやすいと書かれています。複数のバックエンドをコンパイル時や実行時に切り替えて使うのは、移植性を上げる良い方法です。

公式は 3 つの場合を挙げています。

A. Windows と DirectX 11 で作った、自作の描画レイヤーを持つエンジンです。まず標準の Win32 と DirectX 11 のバックエンドで始めます。必要になってからレンダラーだけを自作に置き換えます。

B. Windows・Mac・Linux で、DirectX 11・Metal・Vulkan を使い分けるエンジンです。標準のバックエンドを複数使います。必要になってから部分的に抽象化します。

C. PS4・PS5・Switch のように公開されたバックエンドがない環境です。先に移植性のないバックエンドでデスクトップ版を動かします。その後にそのエンジンの API を使った、自作のバックエンドを書きます。

### マルチ ビューポートの注意 {#viewports}

docking ブランチのマルチ ビューポートは、ImGui のウィンドウをメインのウィンドウの外に出せる機能です。これにはプラットフォームとレンダラーのバックエンドに追加の層が必要です。ImGui が「OS のウィンドウを作る」「描画コンテキストを作る」「ウィンドウの位置を聞く」といった動作を、バックエンドに頼める必要があるからです。その頼み方は `ImGuiPlatformIO` にまとまっています。マウスの下にある OS のウィンドウを探すときマウスを素通りさせるウィンドウを無視するのは、特に難しい作業です。標準のバックエンドの `.cpp` を改造せずに使えば、ビューポートの改善と修正を自動で受け取れます。

### プラットフォーム側の実装 {#platform-impl}

`ImGui_ImplXXX_Init()` でやることは 4 つあります。

1. バックエンドのデータを確保して、`io.BackendPlatformUserData` に保存する。
2. `io.BackendPlatformName` に `"imgui_impl_xxxx"` のような名前を設定する。About ボックスなどに出る。
3. `io.BackendFlags` に対応する機能のフラグを立てる。
4. 必要ならクリップボードなどの関数を `ImGuiPlatformIO` に登録する。

フラグはバックエンドが何をできるかを ImGui に伝える働きをします。

- `ImGuiBackendFlags_HasGamepad`: ゲームパッドに対応していて、少なくとも 1 つ接続されている。
- `ImGuiBackendFlags_HasMouseCursors`: `GetMouseCursor()` が返す形に OS のカーソルを変えられる。
- `ImGuiBackendFlags_HasSetMousePos`: `io.WantSetMousePos` に応じて OS のマウス位置を動かせる。これが使われるのは `io.ConfigNavMoveSetMousePos` を有効にしたときだけ。
- `ImGuiBackendFlags_PlatformHasViewports`: マルチ ビューポートに対応している。
- `ImGuiBackendFlags_HasMouseHoveredViewport`: マウスの下のビューポートを `io.AddMouseViewportEvent()` で報告できる。`ImGuiViewportFlags_NoInputs` のウィンドウはできるかぎり無視する。この機能がないと ImGui は不完全な推測で代用する。

`ImGui_ImplXXX_NewFrame()` では `io.DeltaTime`（前のフレームからの秒数）、`io.DisplaySize`（ウィンドウの大きさ）を設定します。`io.DisplayFramebufferScale` はピクセル密度で macOS と iOS だけが設定します。サポートしているならカーソルの形もここで更新します。

入力は `NewFrame` の中か OS のイベント ハンドラーで、`io` に渡します。

- マウス: `io.AddMousePosEvent()`、`io.AddMouseButtonEvent()`、`io.AddMouseWheelEvent()`。マウス・タッチ・ペンの区別は `io.AddMouseSourceEvent()` で渡す。タッチとペンは別の処理が必要なため。マルチ ビューポートでは `io.AddMouseViewportEvent()` を慎重に使う。
- キーボード: キーは `io.AddKeyEvent()`、文字は `io.AddInputCharacter()`。
- ゲームパッド: `io.AddKeyEvent()` と `io.AddKeyAnalogEvent()` に `ImGuiKey_GamepadXXX` の値を渡す。
- その他: クリップボードは `ImGuiPlatformIO` の `Platform_GetClipboardTextFn()` と `Platform_SetClipboardTextFn()`。シェルで開く機能は `Platform_OpenInShellFn()`。IME は `Platform_SetImeDataFn()`。ウィンドウのフォーカスは `io.AddFocusEvent()`。

マルチ ビューポートに対応するならモニターの一覧を更新し `ImGuiPlatformIO` に OS のウィンドウの作成・破棄・移動・リサイズ・タイトル変更・フォーカスのハンドラーを設定します。

### レンダラー側の実装：RenderDrawData {#render-draw-data}

レンダラーの中心は `ImDrawData` を受け取って描く関数 `RenderDrawData` です。流れは次のとおりです。コードは公式の説明をダミーの関数名で書き直したものです。`MyXxx` は実際の API の呼び出しに置き換える名前で、コンパイルしていません。

```cpp
void MyRenderDrawData(ImDrawData* drawData) {
    // 1. 状態が OK でないテクスチャを更新する（1.92 以降。詳しくは次の節）
    if (drawData->Textures != nullptr) {
        for (ImTextureData* tex : *drawData->Textures) {
            if (tex->Status != ImTextureStatus_OK) {
                MyUpdateTexture(tex);                 // 作成・更新・破棄のどれかを行う
            }
        }
    }

    // 2. 描画状態を決める。アルファ ブレンドあり、背面カリングなし、深度テスト・書き込みなし、シザーあり
    MySetRenderState(drawData);

    // 3. 座標の変換行列。DisplayPos から DisplayPos + DisplaySize の範囲を、画面全体に写す正射影
    //    ウィンドウを持つマルチ ビューポートでは、DisplayPos が 0 でないことがある
    ImVec2 clipOff = drawData->DisplayPos;            // クリップ矩形を、画面座標から外す量
    ImVec2 clipScale = drawData->FramebufferScale;    // Retina などで、論理座標と実ピクセルが違う倍率

    for (const ImDrawList* cmdList : drawData->CmdLists) {
        // 頂点バッファとインデックス バッファを、GPU に送る（API ごとに方法が違う）
        MyUploadBuffers(cmdList->VtxBuffer, cmdList->IdxBuffer);

        for (const ImDrawCmd& cmd : cmdList->CmdBuffer) {
            if (cmd.UserCallback != nullptr) {
                // 4. ユーザー コールバック。描画状態を壊すことがある
                if (cmd.UserCallback == ImGui::GetPlatformIO().DrawCallback_ResetRenderState) {   // 1.92.8 以降の書き方（旧 ImDrawCallback_ResetRenderState は廃止予定）
                    MySetRenderState(drawData);       // 状態を元に戻す、という印
                } else {
                    cmd.UserCallback(cmdList, &cmd);  // ユーザーが仕込んだ関数を呼ぶ
                }
            } else {
                // 5. クリップ矩形を、フレームバッファの座標にする。(x1, y1, x2, y2) の最小と最大
                ImVec2 clipMin((cmd.ClipRect.x - clipOff.x) * clipScale.x,
                               (cmd.ClipRect.y - clipOff.y) * clipScale.y);
                ImVec2 clipMax((cmd.ClipRect.z - clipOff.x) * clipScale.x,
                               (cmd.ClipRect.w - clipOff.y) * clipScale.y);
                if (clipMax.x <= clipMin.x || clipMax.y <= clipMin.y) {
                    continue;                         // 空の矩形は描かない。API によっては、幅 0 が不正になる
                }

                MySetScissor(clipMin, clipMax);       // シザー矩形。API によっては (最小, 大きさ) で渡す
                MyBindTexture(cmd.GetTexID());        // この描画に使うテクスチャ
                // 頂点番号とインデックス番号の起点を使って、インデックス付きの三角形を描く
                MyDrawIndexed(cmd.ElemCount, cmd.IdxOffset, cmd.VtxOffset);
            }
        }
    }
}
```

描画状態は公式の手順で決まっています。アルファ ブレンドを有効にし、背面カリングと深度テスト・深度書き込みを無効にし、シザーを有効にします。ImGui の三角形は描く順番で重なりが決まるので、深度は使いません（この理由は公式の説明ではなく、私の推測です）。テクスチャのサンプリングは最近傍ではなく**バイリニア**にします。

シェーダーは単純で頂点が `float2` の位置、`float2` の UV、`u32` の色を持ちピクセル シェーダーが、テクスチャを 1 枚サンプルして、頂点の色を掛けます。座標変換は `DisplayPos` から `DisplayPos + DisplaySize` までを画面全体に写す正射影です。

`cmd.ClipRect` は `(x1, y1, x2, y2)` の左・上・右・下です。API によってはシザーを `(x, y, 幅, 高さ)` で受け取るので、変換が必要です。この変換は [FAQ](faq.md#render-problems) で挙げたクリップの失敗の原因になります。シザー自体が使えない API でも動かないわけではありません。ウィンドウの外に要素がはみ出して見えるだけの小さな見た目の不具合で済みます。後から直せます。

`ImGuiBackendFlags_RendererHasVtxOffset` は `ImDrawCmd::VtxOffset` を使えるレンダラーが立てるフラグです。立てないと 1 つの描画リストが、64K（65,536）頂点までに制限されます。その代わりに `imconfig.h` で `ImDrawIdx` を `unsigned int`（32 ビット）に定義する方法もあります（[imconfig.h の設定マクロ](config.md)）。

### テクスチャの対応（1.92 以降） {#textures-support}

1.92.0（2025 年 6 月）で、レンダラーのバックエンドがテクスチャの作成・更新・破棄を担当する形になりました。動的なフォントの拡大縮小などが、この仕組みの上に作られています。公式は 2026 年 6 月より前にすべてのバックエンドで必須になる見込みと書いています。

そのため `ImFontAtlas` の `Build()`・`GetTexDataAsRGBA32()`・`GetTexDataAsAlpha8()`・`SetTexID()`・`IsBuilt()` は、古い API になりました。代わりにバックエンドが `Textures[]` の配列をたどり要求されたときにテクスチャを更新します。標準のバックエンドの対応に必要だった追加の行数は、DirectX 12 で約 87 行、Metal で約 55 行、DirectX 9 で約 48 行、OpenGL 3 で約 47 行、そのほかの多くは 20 〜 40 行ほどだった、と公式は書いています。

対応するには次のようにします。

- `io.BackendFlags` に `ImGuiBackendFlags_RendererHasTextures` を立てる。
- 描画のとき `ImDrawData::Textures[]` のすべてのテクスチャを処理する。
- 終了のとき `ImGui::GetPlatformIO().Textures[]` のすべてのテクスチャを破棄する。

どちらの配列も `ImVector<ImTextureData*>` です。描画データはリストへのポインターを持つので、マルチスレッドの描画をしたい上級者は、自分のリストに差し替えられます。

テクスチャごとの `Status` に応じて、次のように処理します。

```cpp
void MyUpdateTexture(ImTextureData* tex) {
    if (tex->Status == ImTextureStatus_WantCreate) {
        // 幅・高さ・ピクセルから、GPU のテクスチャを作る。ほとんどのバックエンドは RGBA32。
        // メモリが厳しい環境だけ Alpha8 を使うことがある
        MyTexture* gpu = MyCreateTexture(tex->Width, tex->Height, tex->GetPixels());
        tex->SetTexID((ImTextureID)gpu);          // 描画時に GetTexID() で取り出せるように、番号を登録する
        tex->SetStatus(ImTextureStatus_OK);       // 作成が済んだ印。これを忘れると毎フレーム作り直す
        tex->BackendUserData = gpu;               // 自分のデータを持たせたいなら、ここに入れる（任意）
    }
    if (tex->Status == ImTextureStatus_WantUpdates) {
        // 変わった範囲（UpdateRect）だけを、アップロードする。更新は、これまで使っていない領域にだけ入る
        MyUploadRect((MyTexture*)tex->BackendUserData, tex->UpdateRect, tex->GetPixels());
        tex->SetStatus(ImTextureStatus_OK);
    }
    if (tex->Status == ImTextureStatus_WantDestroy && tex->UnusedFrames > 0) {
        // 使われなくなったテクスチャ。UnusedFrames > 0 のときに破棄する
        MyDestroyTexture((MyTexture*)tex->BackendUserData);
        tex->SetTexID(ImTextureID_Invalid);
        tex->SetStatus(ImTextureStatus_Destroyed);
    }
}
```

`WantCreate` のときは幅・高さ・ピクセルからテクスチャを作ります。`SetTexID` で描画時の番号を登録し `SetStatus(ImTextureStatus_OK)` で完了を伝えます。`WantUpdates` のときは変わった矩形（`UpdateRect`）だけを送ります。`Updates[]` の配列をたどる方法もありますが、公式は勧めていません。`WantDestroy` は `UnusedFrames > 0` のときつまりもうフレームで使われていないときだけ破棄します。フレームを何枚か先行して描く構成（in-flight フレーム）では、GPU がまだ古いテクスチャを使っている可能性があるので、「2 より大きいとき」のようにしきい値を上げます。

## このページで再現していないもの

`BACKENDS.md` の中で次の点は訳していません。各バックエンドの対応機能の細かい差（ファイルごとの変更履歴）は、各 `imgui_impl_xxxx.cpp` の先頭にあります。サードパーティのバックエンドの完全な一覧は、公式の Wiki の Bindings のページです。`EXAMPLES.md` の「Windows 用のビルド済みバイナリ」の配布先は、書いていません。

## 関連ページ

- [仕組みと最小のコード](basics.md)
- [DirectX 12 での初期化まとめ](dx12.md)
- [ImGui の FAQ](faq.md)
- [imconfig.h の設定マクロ](config.md)
- [ドッキングとビューポート](docking.md)
- [テクスチャと画像](textures.md)
- [Dear ImGui のバックエンド（公式）](https://github.com/ocornut/imgui/blob/master/docs/BACKENDS.md)
- [Dear ImGui の例（公式）](https://github.com/ocornut/imgui/blob/master/docs/EXAMPLES.md)
