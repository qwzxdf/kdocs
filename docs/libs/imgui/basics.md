---
title: ImGui の仕組みと最小のコード
tags:
  - 外部ライブラリ
  - GUI
---

# ImGui の仕組みと最小のコード

ゲームのパラメーターを実行中に変えたい敵の一覧を出したいフレーム時間のグラフが見たい。そう思ったとき普通の GUI ライブラリでは、ウィンドウの部品を作り配置し、イベントにつなぎ値を同期する作業が先に来ます。ImGui は逆の発想です。画面に出したいものを**毎フレーム、関数で書き並べるだけ**にします。部品を保持せずボタンは `if (ImGui::Button("リセット")) { ... }` と書けば、押されたフレームだけ中が実行されます。この考え方が**即時モード GUI**です。

このページは即時モードの意味、1 フレームの流れ DirectX 11 + Win32 の最小のコード、`ImGuiIO` の主な設定、入力をゲームと ImGui でどう分けるか版の確かめ方を説明します。基準は **Dear ImGui 1.92 以降**（`imgui.h` の版は 1.93.2 WIP）です。

!!! tip "ポイント"
    ImGui は毎フレーム `NewFrame()` から `Render()` までの間にウィジェット関数を呼んで画面を組み立てます。状態は ImGui ではなく、自分の変数に持ちます。使い方で迷ったら `ImGui::ShowDemoWindow()` を毎フレーム呼んで、動かして試します。ほとんどの部品の見た目とそれを出すコードの場所（`imgui_demo.cpp`）が分かります。

!!! info "このページを読む前に"
    - [Dear ImGui](index.md)（このセクション全体の地図と読む順番）
    - [Dear ImGui の導入（Visual Studio）](install.md)（ImGui の入れ方）

## 即時モード GUI とは {#immediate}

普通の GUI（Windows のフォーム、Unity の UI など）は部品（オブジェクト）を作って画面に置きイベントを待つ**保持モード**です。ImGui は毎フレーム「今こうなっている」と描くたびに伝えるだけの**即時モード**です。

```cpp
// 保持モード（イメージ）: 部品を作って保持し、クリックの処理をつなぐ
Button* reset = new Button("Reset");
reset->OnClick([] { Reset(); });
window->Add(reset);

// 即時モード（ImGui）: 毎フレーム、これを呼ぶだけ
if (ImGui::Button("Reset")) {    // 押されたフレームだけ true
  Reset();
}
```

保持モードでは部品の生存期間の管理（作る消す）と変数と部品の値の同期が必要です。即時モードではどちらもありません。スライダーに変数のポインターを渡せば、ImGui がその変数を書き換えます。表示するかどうかは `if` で呼ぶか呼ばないかで決まります。コードは短く値の食い違いも起きにくくなります。

弱点は 2 つあります。見た目の自由度が低いことです。ImGui はツールやデバッグ画面のための道具で、ゲーム本体のきれいな UI には向きません。もう 1 つは毎フレーム組み立て直すため、非常に多くの部品を出す画面では工夫が要ることです（[ウィジェット一覧](widgets.md#clipper)の `ImGuiListClipper` など）。

## 1 フレームの流れ {#frame}

ImGui を使う 1 フレームは「新しいフレームの開始 → ウィジェットを呼ぶ → 描画データの確定 → 実際の描画」です。

<svg class="fig flow" viewBox="0 0 778 112" role="img" aria-label="ImGui を使う 1 フレーム"><defs><marker id="fl55364" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">ImGui を使う 1 フレーム</text><line x1="127.0" y1="64.0" x2="185.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl55364)"/><line x1="279.0" y1="64.0" x2="337.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl55364)"/><line x1="453.0" y1="64.0" x2="511.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl55364)"/><line x1="593.0" y1="64.0" x2="651.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl55364)"/><rect x="28.0" y="44.0" width="96" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="76.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ゲーム更新</text><rect x="188.0" y="44.0" width="88" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="232.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">NewFrame</text><rect x="340.0" y="44.0" width="110" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="395.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ウィジェット</text><rect x="514.0" y="44.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="552.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">Render</text><rect x="654.0" y="44.0" width="96" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="702.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ゲーム描画</text></svg>

`ImGui::NewFrame()` を呼ぶ前にバックエンドが、入力（マウス、キーボード）と画面の大きさ前のフレームからの経過時間を `ImGuiIO` に書き込みます。`NewFrame()` と `Render()` の間でウィジェット関数を呼び続けます。`Render()` は呼ばれたウィジェットを頂点とインデックスの描画データ（`ImDrawData`）にまとめます。最後に、バックエンドの `RenderDrawData()` がその描画データを実際の API（DirectX など）で描きます。

<!-- fig:imgui-frame-loop:begin -->

<svg class="fig illust motion" data-fig="imgui-frame-loop" viewBox="0 0 780 420" role="img"><rect x="0" y="0" width="780" height="420" rx="14" fill="#ffffff"/>
<defs><marker id="arr-imgui-frame-loop" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="20" y="28" text-anchor="start" style="font-size:17px;font-weight:700;fill:#1f2937">ImGui は毎フレーム、画面を最初から組み立て直す(状態は自分の変数に持つ)</text>
<rect x="70" y="120" width="190" height="80" fill="#ffffff" stroke="#94a3b8" stroke-width="2.5"/>
<text x="165" y="166" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937">NewFrame()</text>
<line x1="262" y1="160" x2="366" y2="160" stroke="#64748b" stroke-width="3" marker-end="url(#arr-imgui-frame-loop)" opacity="1"/>
<rect x="300" y="120" width="190" height="80" fill="#ffffff" stroke="#94a3b8" stroke-width="2.5"/>
<text x="395" y="166" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937">Button() などの呼び出し</text>
<line x1="492" y1="160" x2="596" y2="160" stroke="#64748b" stroke-width="3" marker-end="url(#arr-imgui-frame-loop)" opacity="1"/>
<rect x="530" y="120" width="190" height="80" fill="#ffffff" stroke="#94a3b8" stroke-width="2.5"/>
<text x="625" y="166" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937">Render() → 描画</text>
<rect x="70" y="120" width="190" height="80" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.0569;0.0571;0.1255;0.1257;1.0000" values="0;0;0.35;0.35;0;0"/></rect>
<rect x="300" y="120" width="190" height="80" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.1255;0.1257;0.1941;0.1943;1.0000" values="0;0;0.35;0.35;0;0"/></rect>
<rect x="530" y="120" width="190" height="80" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.1941;0.1943;0.2626;0.2629;1.0000" values="0;0;0.35;0.35;0;0"/></rect>
<rect x="70" y="120" width="190" height="80" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.3141;0.3143;0.3826;0.3829;1.0000" values="0;0;0.35;0.35;0;0"/></rect>
<rect x="300" y="120" width="190" height="80" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.3826;0.3829;0.4512;0.4514;1.0000" values="0;0;0.35;0.35;0;0"/></rect>
<rect x="530" y="120" width="190" height="80" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.4512;0.4514;0.5198;0.5200;1.0000" values="0;0;0.35;0.35;0;0"/></rect>
<rect x="70" y="120" width="190" height="80" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.5712;0.5714;0.6398;0.6400;1.0000" values="0;0;0.35;0.35;0;0"/></rect>
<rect x="300" y="120" width="190" height="80" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.6398;0.6400;0.7083;0.7086;1.0000" values="0;0;0.35;0.35;0;0"/></rect>
<rect x="530" y="120" width="190" height="80" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.7083;0.7086;0.7769;0.7771;1.0000" values="0;0;0.35;0.35;0;0"/></rect>
<text x="390" y="290" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">ゲームのループが 1 回まわるのが、1 フレーム<animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.0569;0.0571;1.0000" values="1;1;0;0"/></text>
<text x="390" y="290" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">フレーム 1: ボタンは押されていない → Button() は false を返す。hp = 100<animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.0569;0.0571;0.3141;0.3143;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="290" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">フレーム 2: ボタンが押された → Button() が true を返す。if の中で hp-- して 99 に<animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.3141;0.3143;0.5712;0.5714;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="290" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">フレーム 3: 押されていない → false。hp は 99 のまま(変数に残っている)<animate attributeName="opacity" dur="17.5s" repeatCount="indefinite" keyTimes="0.0000;0.5712;0.5714;1.0000;1.0000" values="0;0;1;1;0"/></text>
<text x="390" y="340" text-anchor="middle" style="font-size:12px;font-weight:500;fill:#64748b">UI の部品は残らない。毎回「いま何を表示するか」を書き直す(即時モード)</text>
</svg>

<!-- fig:imgui-frame-loop:end -->

`imgui.h` のコメントでは `EndFrame()` も説明されています。`Render()` は中で `EndFrame()` を呼ぶので普通は自分で呼びません。描画をしないフレームでも `NewFrame()` を呼んだなら `Render()` か `EndFrame()` のどちらかを呼ぶ必要があります。描画データ（`GetDrawData()`）は `Render()` の後から次の `NewFrame()` までの間だけ有効です。

## 最小のコード（DirectX 11 + Win32） {#minimal}

ウィンドウと DirectX 11 の初期化（`CreateDeviceD3D`、`WndProc` など）は ImGui の `examples/example_win32_directx11/main.cpp` と同じです。そのファイルをプロジェクトにコピーして動かすのが、一番確実な最初の一歩です。ここでは、ImGui に関係する部分だけを抜き出します。

まず、ヘッダーとウィンドウ プロシージャーです。

```cpp
#include "imgui.h"
#include "imgui_impl_dx11.h"   // DirectX 11 のレンダラー バックエンド
#include "imgui_impl_win32.h"  // Win32 のプラットフォーム バックエンド

// imgui_impl_win32.cpp が定義している関数。ヘッダーでは宣言されていないので、自分で宣言する
extern IMGUI_IMPL_API LRESULT ImGui_ImplWin32_WndProcHandler(
    HWND hWnd, UINT msg, WPARAM wParam, LPARAM lParam);

LRESULT CALLBACK WndProc(HWND hWnd, UINT msg, WPARAM wParam, LPARAM lParam) {
  // ImGui にもメッセージを渡す。これを忘れると、マウスもキーも効かない
  if (ImGui_ImplWin32_WndProcHandler(hWnd, msg, wParam, lParam)) {
    return true;   // ImGui が処理したので、ここで終わる
  }
  // ... 自分のメッセージ処理（WM_SIZE でバッファの作り直し、WM_DESTROY など）...
  return DefWindowProcW(hWnd, msg, wParam, lParam);
}
```

`ImGui_ImplWin32_WndProcHandler` はマウスの移動、クリック、キー入力、文字入力などの `WM_` メッセージを受け取り `ImGuiIO` に入力のイベントとして積みます。ここで呼ばないと ImGui には入力が一切届きません。

次は初期化です。ウィンドウと DirectX のデバイスを作った後で、1 回だけ呼びます。

```cpp
// ---- 初期化（ウィンドウと DirectX のデバイスを作った後で 1 回） ----
void InitImGui(HWND hwnd, ID3D11Device* device, ID3D11DeviceContext* context) {
  IMGUI_CHECKVERSION();                        // ヘッダーとライブラリの版・構造体の大きさが合っているか確かめる
  ImGui::CreateContext();                      // ImGui の全状態を持つコンテキストを作る
  ImGuiIO& io = ImGui::GetIO();                // 入出力の設定（ここで ConfigFlags などを決める）
  io.ConfigFlags |= ImGuiConfigFlags_NavEnableKeyboard;  // キーボード（Tab・矢印・Enter）で操作できるようにする

  ImGui::StyleColorsDark();                    // 見た目（ダーク）。[スタイルとテーマ] で詳しく

  ImGui_ImplWin32_Init(hwnd);                  // プラットフォーム バックエンド: 入力と画面の大きさを担当
  ImGui_ImplDX11_Init(device, context);        // レンダラー バックエンド: 描画を担当
}
```

`IMGUI_CHECKVERSION()` は `imgui.h` の版と `imgui.cpp` の版、そして `ImGuiIO`・`ImGuiStyle`・`ImDrawVert` などの構造体の大きさが、コンパイルした時点で一致しているかを確かめます。バージョンの違うヘッダーと実装を混ぜたとき（`imconfig.h` が、ファイルによって違うなど）に原因が分かりにくいクラッシュになる前に気づけます。

毎フレームの処理です。ゲームの更新の後に呼びます。

```cpp
// ---- 毎フレーム ----
void DrawDebugUi(float& speed, bool& paused) {
  ImGui_ImplDX11_NewFrame();      // レンダラー側の、フレーム開始の準備
  ImGui_ImplWin32_NewFrame();     // 入力・画面の大きさ・経過時間を ImGuiIO に書き込む
  ImGui::NewFrame();              // ここから Render() まで、ウィジェット関数を呼べる

  ImGui::Begin("デバッグ");       // ウィンドウを開く（なければ作られる）
  ImGui::Text("FPS: %.1f", ImGui::GetIO().Framerate);   // 書式付きの文字
  ImGui::SliderFloat("速さ", &speed, 0.0f, 10.0f);      // 0〜10 のスライダー。speed が書き換わる
  ImGui::Checkbox("一時停止", &paused);
  if (ImGui::Button("リセット")) {   // 押されたフレームだけ true
    speed = 1.0f;
    paused = false;
  }
  ImGui::End();                   // Begin の戻り値に関係なく、必ず呼ぶ

  ImGui::Render();                // 描画データを確定する（まだ画面には何も出ていない）
  // ここでゲームの画面を描いた後、最後に ImGui を重ねる
  ImGui_ImplDX11_RenderDrawData(ImGui::GetDrawData());   // 実際に DirectX で描く
}
```

`ImGui_ImplDX11_NewFrame()`、`ImGui_ImplWin32_NewFrame()`、`ImGui::NewFrame()` の順序は変えてはいけません。`RenderDrawData` は描画先のレンダー ターゲットが設定された状態で呼びます。ゲームのシーンを描いた後、バックバッファに対して呼ぶとゲームの上に ImGui が重なります。呼び忘れると何も表示されません。

最後に、終了の処理です。

```cpp
// ---- 終了 ----
void ShutdownImGui() {
  ImGui_ImplDX11_Shutdown();      // 初期化の逆順に片付ける
  ImGui_ImplWin32_Shutdown();
  ImGui::DestroyContext();        // コンテキストを破棄する（NULL なら、現在のコンテキスト）
}
```

初期化と逆の順序で呼びます。`DestroyContext()` の後に ImGui の関数を呼ぶとクラッシュします。

!!! warning "日本語が `?` になる"
    ImGui に最初から入っているフォントには、日本語の字形がありません。日本語を出すには日本語のフォントを読み込みます。Windows のメイリオなら初期化の最後に `io.Fonts->AddFontFromFileTTF("C:/Windows/Fonts/meiryo.ttc");` と書きます（1.92 以降）。旧版の書き方と詳しい説明は[日本語フォントとアイコン](fonts.md)にあります。

## ImGuiIO：入出力と設定 {#io}

`ImGui::GetIO()` が返す `ImGuiIO` は ImGui とアプリの間の窓口です。バックエンドが書き込む「入力」、アプリが書く「設定」、ImGui が書く「出力」の 3 種類が入っています。`imgui.h` にある主なメンバーを説明します。

### 設定

`ConfigFlags` はアプリが決める機能のフラグです。`ImGuiConfigFlags_NavEnableKeyboard` はキーボードの操作（Tab、矢印キー、Space、Enter での起動）を有効にします。`NavEnableGamepad` はゲームパッドの操作でバックエンドが `ImGuiBackendFlags_HasGamepad` を立てている必要があります。`NoMouse` はマウスの入力を無効にします。`NoMouseCursorChange` はバックエンドにマウス カーソルの形や表示を変えないよう伝えます。`NoKeyboard` はキーボードの入力を無視します。`IsSRGB` と `IsTouchScreen` はアプリが sRGB に対応していることタッチ画面を使うことを示す印です（ImGui 本体は使いません）。

`BackendFlags` はバックエンドが「できること」を報告するフラグです。`HasGamepad`（ゲームパッドが接続されている）、`HasMouseCursors`（マウス カーソルの形を変えられる）、`HasSetMousePos`（OS のマウス位置を動かせる）、`RendererHasVtxOffset`（頂点オフセットに対応し 6 万 5 千頂点を超える大きなメッシュを扱える）、`RendererHasTextures`（テクスチャの作成と更新の要求に対応している。1.92 の動的フォントに必要です）があります。アプリが書くのではなくバックエンドの初期化が、立てます。

`DisplaySize` は画面の大きさ（ピクセル）で、毎フレーム変わりえます。通常は、バックエンドが設定します。`DisplayFramebufferScale` は高 DPI 画面の密度で、既定は (1, 1) です。`DeltaTime` は前のフレームからの経過時間（秒）で、既定は 1/60 です。バックエンドが毎フレーム更新します。ImGui のアニメーションやホバーの待ち時間は、この値で動くので 0 以下だとアサートします。

`IniFilename` はウィンドウの位置や大きさを保存する、ファイルのパスです。既定は `"imgui.ini"` でカレントディレクトリに作られます。`nullptr` を入れると自動の保存と読み込みをやめます。`IniSavingRate` は保存の最短の間隔（秒）で、既定は 5 秒です。`LogFilename` はログのファイル名です。`UserData` は自由に使えるポインターです。

使うフォントの設定は `Fonts`（`ImFontAtlas*`）と `FontDefault`（既定のフォント。`nullptr` なら 1 つ目）、`FontAllowUserScaling`（Ctrl+ホイールで文字の倍率を変えられるようにする）です。

### 設定（Config 系）

`ConfigNavSwapGamepadButtons` はゲームパッドの決定とキャンセルのボタンを入れ替えます。`ConfigNavMoveSetMousePos` はキーボードで動いたときマウス カーソルも動かします（`HasSetMousePos` が必要）。`ConfigNavCaptureKeyboard`（既定 true）はナビゲーション中に `WantCaptureKeyboard` を立てます。`ConfigNavEscapeClearFocusItem`、`ConfigNavEscapeClearFocusWindow` は Esc でフォーカスを外す範囲です。`ConfigNavCursorVisibleAuto` と `ConfigNavCursorVisibleAlways` はキーボードの操作の枠をいつ出すかです。

`ConfigMacOSXBehaviors` は macOS 風の操作（Cmd キーなど）です。`ConfigInputTrickleEventQueue`（既定 true）は入力イベントを 1 フレームずつ順に処理します。マウス ボタンの押して離すが 1 フレームに収まるようなとき（低い FPS）に、クリックを取りこぼさないための設定です。`ConfigInputTextCursorBlink` は `InputText` のカーソルの点滅です。`ConfigDragClickToInputText` は `Drag` をドラッグせずにクリックしたとき数値の入力に切り替えます（beta）。`ConfigWindowsResizeFromEdges`（既定 true）はウィンドウの縁をつかんで、大きさを変えられるようにします。`ConfigWindowsMoveFromTitleBarOnly` はタイトル バーからしかウィンドウを動かせなくします。ウィンドウの中の部品のドラッグとウィンドウの移動が混ざるときに有効です。`ConfigScrollbarScrollByPage` はスクロールバーの溝をクリックしたとき 1 ページ分動きます。`ConfigMemoryCompactTimer`（既定 60 秒）は使われていないメモリを縮める間隔で、-1 で無効にします。`MouseDrawCursor` は ImGui がマウス カーソルを描きます。OS のカーソルを隠せない環境（コンソール機など）で使います。

ini の設定は `ConfigIniSettingsSaveLastUsedDate`、`ConfigIniSettingsAutoDiscardMonths`（beta）、`ConfigDebugIniSettings` です。入力の時間の設定は `MouseDoubleClickTime`（既定 0.30 秒）、`MouseDoubleClickMaxDist`（6 ピクセル）、`MouseSingleClickDelay`（0.60 秒）、`MouseDragThreshold`（6 ピクセル）、`KeyRepeatDelay`（0.275 秒）、`KeyRepeatRate`（0.050 秒）です。デバッグ用の設定（`ConfigErrorRecovery` など）は[ゲームでのデバッグ画面](debug-ui.md)で説明しています。

### 出力と状態

`WantCaptureMouse` は ImGui がマウスを使っている（ImGui のウィンドウの上にある、操作中など）ことを示します。真のときアプリはマウスの入力をゲームに渡してはいけません。`WantCaptureKeyboard` はキーボードについて同じです。`WantTextInput` は画面のキーボードを出したい（テキスト入力中）ことを示します。`WantSetMousePos` はバックエンドに OS のマウス位置を動かしてほしいことを示します。`WantSaveIniSettings` は `.ini` を手動で保存する要求で、保存した後に自分で `false` に戻します。`NavActive` と `NavVisible` はキーボード操作の状態です。

`Framerate` は移動平均の FPS です。`MetricsRenderVertices`、`MetricsRenderIndices`、`MetricsRenderWindows`、`MetricsActiveWindows` は描画の統計です。デバッグ用に画面に出すのに便利です。

`MousePos`（マウスの位置、ピクセル）、`MouseDown[5]`、`MouseClicked[5]`、`MouseDoubleClicked[5]`、`MouseReleased[5]`、`MouseWheel`、`MouseWheelH`、`MouseDelta`、`KeyCtrl`・`KeyShift`・`KeyAlt`・`KeySuper` などは入力の状態です。ボタンの番号は 0 が左、1 が右、2 が中央です。

### 入力をゲームと ImGui で分ける {#capture}

ImGui のウィンドウの上でクリックしたのに、ゲームの操作も反応してしまうという困りごとが、最もよくあります。`io.WantCaptureMouse` が `true` のときゲームはマウスの入力を無視します。キーボードは `io.WantCaptureKeyboard` です。

```cpp
ImGuiIO& io = ImGui::GetIO();
if (!io.WantCaptureMouse) {          // ImGui がマウスを使っていないときだけ
  camera.OnMouseMove(mouse_dx, mouse_dy);       // ゲームに渡す
  if (mouse_pressed) {
    PickObject(mouse_x, mouse_y);               // 3D の物体を選ぶ
  }
}
if (!io.WantCaptureKeyboard) {       // テキスト入力中に WASD でキャラが動かないように
  player.Move(keys);
}
```

呼ぶタイミングは `NewFrame()` の後、つまり今フレームの ImGui の状態が決まった後です。`ImGui::IsWindowHovered()` で代用してはいけません。ポップアップや操作中のスライダーなどで、判断が変わるからです。シーンビューのように ImGui のウィンドウの中にゲームの画面を出しているときは、`WantCaptureMouse` が常に真になるので別の判断が要ります（[テクスチャと画像](textures.md#sceneview)）。

## バックエンドの組み合わせ {#backends}

ImGui はプラットフォーム（ウィンドウと入力）とレンダラー（描画）を、別々に選びます。公式のバックエンドの一覧と選び方は [バックエンドと例](backends.md)で説明しています。ここでは主なものだけを挙げます。

プラットフォームは `imgui_impl_win32`（Win32 API。Windows 専用）、`imgui_impl_glfw`（GLFW。OpenGL・Vulkan で使いやすい）、`imgui_impl_sdl2` と `imgui_impl_sdl3`（SDL。ゲームパッドの入力にも強い）です。レンダラーは `imgui_impl_dx11`（DirectX 11）、`imgui_impl_dx12`（DirectX 12）、`imgui_impl_opengl3`、`imgui_impl_vulkan` などです。自作のゲーム エンジンですでに DirectX 11 を使っているなら `imgui_impl_win32` と `imgui_impl_dx11` の組み合わせが、最も簡単です。DX12 の注意は [DirectX 12 での初期化まとめ](dx12.md)にあります。

## デモ ウィンドウと調べる道具 {#demo}

`ImGui::ShowDemoWindow()` は ImGui のほぼ全部の部品を動かして見られるウィンドウです。ソースは `imgui_demo.cpp` に全部あり「この見た目を出すコードはどこか」をそのまま引けます。ImGui の使い方に迷ったら、まずここを見ます。

ほかにも `ShowMetricsWindow()`（描画の統計、ウィンドウの一覧、ドロー コマンドの確認）、`ShowDebugLogWindow()`（デバッグ ログ）、`ShowIDStackToolWindow()`（ID の重なりの調査）、`ShowStyleEditor()`（見た目の調整）、`ShowAboutWindow()`（バージョンなど）、`ShowUserGuide()`（マウスとキーボードの操作の説明）があります。使い方は [ゲームでのデバッグ画面](debug-ui.md)にあります。

!!! tip "デモ ウィンドウで、コードを探す"
    デモ ウィンドウは項目の名前と `imgui_demo.cpp` の中の `ImGui::TreeNode("...")` の文字列が、一致しています。見たい部品の項目名でファイルを検索すると、その部品を出すコードが見つかります。

## よくある基本の疑問

**ImGui のウィンドウは実際の OS のウィンドウですか。** いいえ。ImGui のウィンドウは描画データの上の仮想的な領域です。OS のウィンドウの中に描かれた絵にすぎません。OS のウィンドウとして出す（ビューポート）には、docking ブランチの機能が必要です（[ドッキングとビューポート](docking.md)）。

**毎フレーム全部を作り直して、遅くないですか。** 通常のデバッグ画面なら十分速いです。`Render()` が頂点データを作るのは数十から数百のウィンドウでもフレーム時間に比べて小さいです。何千行もの表のように重くなる場面では `ImGuiListClipper` で、見える範囲だけを描きます。

**`imgui.ini` は何ですか。** ウィンドウの位置、大きさ折りたたみの状態を保存する、テキスト ファイルです。カレントディレクトリに作られます。ゲームのリリース ビルドでは `io.IniFilename = nullptr` にして、作らないようにします。

## 参考資料

- Dear ImGui `imgui.h`（`ImGuiIO`、`ImGuiConfigFlags_`、`ImGuiBackendFlags_`、Context creation and access、Demo・Debug・Information の節）。版は 1.93.2 WIP でした。
- Dear ImGui `examples/example_win32_directx11/main.cpp`（最小のコードの形のもとです）。この資料では全文を読んでいません。サンプルの `main.cpp` とこのページのコードの関係は、既知の構成に基づいています。
- 読んでいないもの: `ImGuiIO` の入力の API（`AddKeyEvent` など）の詳細、`imgui_impl_win32.cpp` の内部。
- このページのコードは**コンパイルして確かめていません**。

## よくあるミス

??? failure "ウィジェットの名前が重複して、片方しか動かない"
    ImGui は名前から ID を作って部品を区別しています。同じ名前のボタンを 2 つ並べると、同じ部品とみなされ一方しか反応しません。`ImGui::Button("削除##1")`、`ImGui::Button("削除##2")` のように `##` の後ろに ID を付けます（`##` より後ろは、表示されません）。ループの中では `ImGui::PushID(i);` と `ImGui::PopID();` で囲みます。

??? failure "`Begin` と `End`、`TreeNode` と `TreePop` の組が合っていない"
    `Begin()` は返り値が `false` でも必ず `End()` を呼びます（これは例外です）。`TreeNode()` は `true` のときだけ `TreePop()` を呼びます。合っていないと実行時にアサートで止まります。

??? failure "ImGui の上でクリックしたのに、ゲームの操作も反応する"
    `io.WantCaptureMouse` が `true` のときはゲームのマウス入力を無視します。キーボードは `WantCaptureKeyboard` です。

??? failure "`NewFrame` を呼ぶ順番が違う"
    `ImGui_ImplDX11_NewFrame()`、`ImGui_ImplWin32_NewFrame()`、`ImGui::NewFrame()` の順番を守ります。`Render()` の後に `RenderDrawData` を呼び忘れると、何も表示されません。

??? failure "マウスもキーも効かない"
    `WndProc` で `ImGui_ImplWin32_WndProcHandler` を呼んでいません。

??? failure "実行ファイルの隣に `imgui.ini` が増える"
    既定の動作です。ゲームの製品版では `io.IniFilename = nullptr` にするか保存先を決めます。

??? failure "リリースビルドにも ImGui が入っている"
    デバッグ用の画面は製品版に含めないようにします。`#ifdef _DEBUG` で囲むか `imconfig.h` で `IMGUI_DISABLE` を定義します（[imconfig.h の設定マクロ](config.md)）。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 即時モード: 部品を保持せず毎フレーム、関数を呼んで画面を組み立てる。状態は自分の変数に持つ
    - [x] 1 フレームはバックエンドの `NewFrame` → `ImGui::NewFrame` → ウィジェット → `Render` → `RenderDrawData`
    - [x] 初期化は `IMGUI_CHECKVERSION`、`CreateContext`、バックエンドの `Init`。終了は逆の順番
    - [x] `WndProc` で `ImGui_ImplWin32_WndProcHandler` を呼ぶ
    - [x] ゲームに入力を渡すかは、`io.WantCaptureMouse` と `WantCaptureKeyboard` で決める
    - [x] 迷ったら `ImGui::ShowDemoWindow()`。ソースは `imgui_demo.cpp`

## 関連ページ

- [Dear ImGui（目次）](index.md)
- [バックエンドと例](backends.md)
- [ウィジェット一覧](widgets.md)
- [レイアウトとウィンドウ](layout.md)
- [スタイルとテーマ](style.md)
- [日本語フォントとアイコン](fonts.md)
- [FAQ（つまずきの解決）](faq.md)
- [imconfig.h の設定マクロ](config.md)
