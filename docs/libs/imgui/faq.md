---
title: ImGui の FAQ（つまずきの解決）
tags:
  - 外部ライブラリ
  - GUI
---

# ImGui の FAQ（つまずきの解決）

ImGui を使い始めると決まった所で同じように詰まります。ボタンを 2 つ並べたのに片方しか反応しない。ImGui のウィンドウをクリックしたら、後ろのゲームまで反応してしまう。文字が小さな四角で埋まる。公式の FAQ（`docs/FAQ.md`）はこうした疑問を 1 か所に集めています。このページはその FAQ を読んで、ゲームを作る学生向けに組み直したものです。

FAQ の本文は公式の GitHub にある `docs/FAQ.md`（master）を読みました。読んだのは FAQ の全体です。このページのコードは、FAQ の説明を元に書いたもので、コンパイルしていません。FAQ が参照しているバックエンドの話は [バックエンドと例](backends.md)、設定マクロは [imconfig.h の設定マクロ](config.md) に分けて書いています。

!!! info "このページを読む前に"
    - [仕組みと最小のコード](basics.md)（即時モードと 1 フレームの流れ。このページの話はすべてその上に乗っています）
    - [ウィジェット一覧](widgets.md)（ボタンやスライダーの基本）

## 名前と立ち位置 {#about}

正式な名前は **Dear ImGui** です。ImGui や IMGUI と略して呼ばれますが、IMGUI は本来「即時モード GUI」という設計の総称で、特定のライブラリの名前ではありません。2015 年 12 月にこの混同を減らすためにライブラリの名前を Dear ImGui と呼ぶ形にそろえました。

「即時モード」が指すのはアプリと GUI の間の API の形であって、内部の作りではありません。アプリは自分のデータを自分で持ち続けます。GUI の側は毎フレーム渡されたデータから画面を作り直します。これを守る限り ImGui の内部がどれだけ状態を持っていても、アプリは GUI 用の状態を持たずに済みます。

Qt や WPF のような普通の GUI ツールキットと比べると、違いは次のとおりです。

普通のツールキットは部品を作って保持し、値が変わったらイベントで同期します。ImGui は毎フレームの呼び出しで画面を作るので、レイアウトを毎フレーム変えられますし、データと表示がずれる心配もありません。API は低水準で `ImGui::SliderFloat("Slider", &m_MyValue, 0.0f, 1.0f);` のように既存の変数のポインタをそのまま渡します。ソースを自分のプロジェクトにコンパイルして使うので、デバッグも改造も簡単です。反面、見た目を作り込んだ製品向けの UI を作る用途には向きません。色・大きさ・余白・角の丸み・フォントは変えられますが、設計の目的はデバッグ ツールやエディタです。

使うバージョンは公式は master の最新を使うことを勧めています。ときどきタグ付きのリリースも出ます。ドッキングとマルチ ビューポートが入った `docking` ブランチは、master に追従して同期されています（[ドッキングとビューポート](docking.md)）。

## 迷ったときの調べ先 {#where-to-look}

ドキュメントは多くありません。それを補うために公式が用意している調べ先があります。1 つ目は `examples/` フォルダーの実際に動く例です。2 つ目は `imgui_demo.cpp` で `ImGui::ShowDemoWindow()` を呼ぶとほぼすべてのウィジェットの使い方が、動くデモとして出ます。コードを読みたい所はデモ ウィンドウで見つけてから、同じ名前を `imgui_demo.cpp` で検索するのが近道です。3 つ目は `imgui.cpp` と `imgui.h` の先頭と各所のコメントで、特に `imgui.cpp` の先頭には PROGRAMMER GUIDE があります。4 つ目は内部の状態を見られる `ImGui::ShowMetricsWindow()` です（[ゲームでのデバッグ画面](debug-ui.md)）。

## ID スタック：ボタンが反応しない {#id-stack}

ImGui でいちばん多い間違いが、**同じ ID のウィジェットを同じ場所に 2 つ置く**ことです。症状は 2 つ目のボタンを押しても 1 つ目が反応する、チェックボックスを切り替えても隣が変わるといったものです。

ImGui は部品を覚えておく代わりにラベルの文字列から **ID**（ハッシュ値）を作って、「どの部品がクリックされたか」を判断します。ID はラベルだけではなく親のスコープ（ウィンドウ、ツリー ノード、`PushID` した値）と組み合わせて作られます。ラベルが同じでも親のスコープが違えば別の ID になります。

```cpp
ImGui::Begin("Player");           // ウィンドウ "Player" が、ID スタックの底になる
ImGui::Button("Play");            // ID = ハッシュ("Player" + "Play")
ImGui::Button("Play");            // 同じ ID。押しても、上のボタンが反応する（バグ）
ImGui::End();
```

最初の `Button("Play")` と 2 つ目はどちらも `"Player"` の中の `"Play"` なので、まったく同じ ID になります。ImGui は 2 つを同じ部品として扱うので、片方を押すと両方が押されたように見えたり片方がまったく反応しなかったりします。ラベルが空の `Button("")` も同様で親の ID と同じになります。

解決方法は 4 つあります。どれも「ID にだけ違いを足す」か「ID を作る範囲を変える」ものです。

1 つ目は `##` に続く文字を足す方法です。`##` より後ろは ID の計算には使いますが、画面には表示しません。

```cpp
ImGui::Button("Play##foo1");      // 画面には "Play"。ID は "Play##foo1" から作る
ImGui::Button("Play##foo2");      // 画面には同じ "Play"。ID は別物になる
```

2 つ目はループの中で使う `PushID` と `PopID` です。ID を作る範囲に整数・文字列・ポインターを足します。この方法は要素の数が実行時に決まるときに向いています。

```cpp
for (int i = 0; i < enemies.size(); ++i) {
    ImGui::PushID(i);                    // 敵の番号を ID スタックに積む
    if (ImGui::Button("Delete")) {       // ID = ハッシュ(親 + i + "Delete")。敵ごとに別になる
        RemoveEnemy(i);                  // 要素を消すとき。ループの添字の扱いには注意する
    }
    ImGui::PopID();                      // Push と必ず対にする。忘れると、次のフレームでずれる
}
```

整数ではなく敵のポインターや固有 ID を `PushID` に渡すのも普通です。リストの並びが変わっても同じ敵のウィジェットの状態（開いている・選択されている）が、その敵に付いたままになるからです。

3 つ目は `###` です。`###` 以降だけで ID を作り手前は ID に使いません。ラベルの文字が毎フレーム変わる場所で使います。

```cpp
ImGui::Button("Disable###MyButton");     // 画面は "Disable"。ID は "###MyButton" だけで決まる
ImGui::Button("Enable###MyButton");      // ラベルが変わっても、同じボタンとして扱われる
```

ウィンドウのタイトルに FPS を出したい場合も `Begin("FPS: 60###fps")` のように書きます。`###` がないと数字が変わるたびに別のウィンドウとして扱われて、位置やサイズがリセットされます。

4 つ目はラベルを空にして ID だけを渡す方法です。ラベルを別に描くときに使います。

```cpp
ImGui::Checkbox("##On", &enabled);       // 表示するラベルなし。ID は "##On" から作る
```

ツリー ノード（`TreeNode`）は自動で ID のスコープを積みます。同じラベルのノードが別の親の下にあるだけなら衝突しません。

どこで衝突しているか分からないときは、デモ ウィンドウの Tools の「ID Stack Tool」か `ImGui::ShowIDStackToolWindow()` で調べられます。`imconfig.h` の `IMGUI_DEBUG_HIGHLIGHT_ALL_ID_CONFLICTS` を定義するとホバーする前から衝突している部品が強調されますが、ImGui が大幅に遅くなるので、たまに使う程度にします。

## 入力の振り分け：ゲームとの取り合い {#input-routing}

ゲームの上に ImGui を重ねると、スライダーをドラッグしたときにゲームのキャラクターも向きを変えてしまうことがあります。マウスもキーボードも ImGui とゲームの両方に届いているからです。

ImGui は `ImGuiIO` に入力を ImGui が使いたいかどうかのフラグを出しています。`io.WantCaptureMouse` はマウスを ImGui が使いたいときに真になります。ImGui のウィンドウの上にカーソルがあるときや ImGui の部品をドラッグしているとき、ポップアップやモーダルが開いているときです。`io.WantCaptureKeyboard` はキーボードを使いたいとき。`io.WantTextInput` はテキスト入力欄がアクティブで、ソフトウェア キーボードなどを出したいときです。

```cpp
ImGuiIO& io = ImGui::GetIO();

// 毎フレームの、入力を処理する場所。
// 1. バックエンドには、フラグに関係なく、常にすべての入力を渡す（ここではバックエンドが自動でやる）。
// 2. ゲームには、ImGui が使わないときだけ渡す。
if (!io.WantCaptureMouse) {
    UpdateCameraFromMouse();       // ImGui の上でなければ、カメラを動かす
}
if (!io.WantCaptureKeyboard) {
    UpdatePlayerFromKeyboard();    // 文字入力中は、WASD でキャラクターを動かさない
}
```

覚えておくべき点が 3 つあります。

1 つ目はフラグが立っていても、ImGui への入力は止めないことです。ImGui は何もない所でのクリックを見て、フォーカスを外します。入力を止めるとウィンドウが選択されたままになります。

2 つ目は「マウスが ImGui のウィンドウの上にあるか」を自分で調べないことです。ドラッグ中、ポップアップ、モーダルなどの細かい条件はフラグが正しく処理しています。

3 つ目はキーを離した瞬間のずれです。テキスト入力は Return のキー押下でフォーカスを外します。その直後のキー離しがゲーム側に届くことがあります。ゲーム側でキー押下を覚えておき対応するキー離しを無視してください。

自作のバックエンドを書くときはマウスのボタンを `io.AddMouseButtonEvent(button, down)` で渡します。標準のバックエンドはこれをすでにやっています。

### キーボードとゲームパッドで操作する {#nav}

マウスなしで ImGui を操作できるようにナビゲーションの機能があります。有効にするのは `ConfigFlags` です。

```cpp
ImGuiIO& io = ImGui::GetIO();
io.ConfigFlags |= ImGuiConfigFlags_NavEnableKeyboard;   // 矢印キーと Tab、Enter で操作できる
io.ConfigFlags |= ImGuiConfigFlags_NavEnableGamepad;    // ゲームパッドで操作できる。バックエンドが対応している場合だけ
```

ゲームパッドの操作は PS4・Xbox One・Switch の操作一覧が、公式のリポジトリにあります。ゲームパッドに対応していないバックエンドでは、フラグを立てても動きません。対応は `io.BackendFlags` の `ImGuiBackendFlags_HasGamepad` で分かります。

### マウスもキーボードも画面もない環境 {#no-input}

開発機にマウスやキーボードがつなげられない場合のために FAQ はいくつかの案を挙げています。Synergy でマウスを共有する方法（組み込みクライアントの `uSynergy.c/.h` が、micro-synergy-client というリポジトリにあります）。コンソールでは DualShock4 のタッチパッドやアナログ スティックでマウスを真似る方法。画面がない場合は頂点データをネットワークで送る netImgui・Remote ImGui・imgui-ws があります。タッチ操作では `style.TouchPadding` を増やして、当たり判定を広げます。

## 文字が四角になる・はみ出す {#render-problems}

ImGui を組み込んだ直後の典型的な失敗が 2 つあります。

### 文字が小さな四角になる

文字が白い小さな四角で埋まるのは、フォントのテクスチャが GPU にアップロードされていないかピクセル シェーダーにバインドされていないときです。原因として `ImGui_ImplXXX_NewFrame()` を呼んだ後にフォント アトラスを変更したアトラスが大きすぎてアップロードできなかった、などがあります。標準のバックエンドを使っていて、1.92 以降ならバグとして公式に報告してください。自作のバックエンドならアップロード・シェーダー・バインドしたテクスチャを確かめます。RenderDoc で実際にバインドされているテクスチャを見ると、原因が分かりやすいです。

### 部品がウィンドウの外にはみ出す・消える

クリップ矩形（`ImDrawCmd::ClipRect`）の使い方が間違っています。この矩形は `(x1, y1, x2, y2)`、つまり左・上・右・下の座標で、`(x, y, 幅, 高さ)` ではありません。DirectX 11 のバックエンドは、`DisplayPos` を引いて空の矩形を飛ばしてから、シザー矩形に設定しています。自作の描画ではこの変換を忘れると、切り抜きが効かない・全部消えるのどちらかになります（詳しくは [バックエンドと例](backends.md) の描画の手順）。

## 画像とテクスチャ {#textures}

自分で作った画像を表示するときは `ImGui::Image()`、`ImGui::ImageButton()`、`ImDrawList::AddImage()` を使います。ファイルから画像を読み込む処理は ImGui の範囲外です。公式の Wiki の「Image Loading and Displaying Examples」にあります（[テクスチャと画像](textures.md)）。

画像を指す値は `ImTextureID` でバックエンドごとに中身が違います。デフォルトは `ImU64` です。OpenGL なら `GLuint`、DirectX 9 なら `LPDIRECT3DTEXTURE9`、DirectX 11 なら `ID3D11ShaderResourceView*`、DirectX 12 なら `D3D12_GPU_DESCRIPTOR_HANDLE` を入れます。`imconfig.h` で `ImTextureID` を別の型に定義することもできます。

1.92（2025 年 6 月）から、画像を渡す引数の型が `ImTextureRef` になりました。`ImTextureRef` は `ImTextureID` か `ImTextureData*` のどちらかを包みます。ふつうのユーザー コードは `ImTextureID` を保存して渡すだけで済みます。`ImTextureRef` から `ImTextureID` への暗黙の変換はありません。フォント アトラスのテクスチャは `io.Fonts->TexRef`、バックエンドが作ったテクスチャは `ImTextureData::GetTexRef()` で取り出します。

## 型と数学：ImVec2 の足し算 {#math}

ImGui は `ImVec2` の `+` や `*` をデフォルトでは外に出していません。使いたいときは `imgui.h` を include する前に次の行を書きます。

```cpp
#define IMGUI_DEFINE_MATH_OPERATORS   // ImVec2 と ImVec4 の演算子を有効にする。imgui.h より前に書く
#include "imgui.h"                    // ここで読むと、ImVec2 同士の + や、ImVec2 * float が使える
```

ゲーム側の独自のベクトル型と変換したいときは、`imconfig.h` に `IM_VEC2_CLASS_EXTRA` と `IM_VEC4_CLASS_EXTRA` を書いて、コンストラクターと型変換演算子を足します（[imconfig.h の設定マクロ](config.md)）。

`std::string` や `std::vector` は ImGui の API には出てきません。生の型だけを使う作りです。`std::string` を `InputText` で編集するには `misc/cpp/imgui_stdlib.h` を include します。Combo や ListBox に `std::vector<std::string>` を渡したい場合は、古い `Combo()` や `ListBox()` ではなく `BeginCombo()`／`EndCombo()` と `ListBoxHeader()`／`ListBoxFooter()` を使って、自分でループを回すほうが素直です。毎フレーム大量に文字列を作ると、アロケーションが重くなります。

## 独自の図形を描く {#custom-draw}

グラフや独自のゲージが欲しいときは `ImDrawList` に直接描きます。

```cpp
ImDrawList* dl = ImGui::GetWindowDrawList();     // 今のウィンドウに描くための描画リスト
ImVec2 p = ImGui::GetCursorScreenPos();          // 今のカーソル位置（画面の座標）。ここが描画の基準点
dl->AddCircleFilled(ImVec2(p.x + 20, p.y + 20), 16.0f, IM_COL32(255, 200, 0, 255));
                                                 // 中心、半径（px）、色（RGBA の 0 〜 255）。色の順に注意
dl->AddLine(p, ImVec2(p.x + 60, p.y + 40), IM_COL32(255, 255, 255, 255), 2.0f);
                                                 // 線の太さは 2 px
ImGui::Dummy(ImVec2(80, 50));                    // 描いた分の場所を、レイアウトに確保する。ないと次の部品が重なる
```

`ImDrawList` は描いても場所を取りません。`Dummy` で大きさを教えて初めてレイアウトの中の場所として扱われます。色は `IM_COL32(r, g, b, a)` が確実です。`ImGui::GetColorU32()` は `style.Alpha` を掛けた色を返します。

すべてのウィンドウの背面や最前面に描きたいときは、`GetBackgroundDrawList()` と `GetForegroundDrawList()` を使います。ゲームの 3D 空間の上にラベルを重ねるときなどに便利です。描画だけの空のウィンドウ（`NoBackground | NoDecoration | NoSavedSettings | NoInputs` のフラグを付けたもの）を作る方法もあります。さらに自作の `ImDrawList` を `ImDrawListSharedData` を使って作る方法もあります。デモの Examples > Custom Rendering にいくつもの例があります（詳しくは [関数早見表：描画](reference/draw.md)）。

## マルチスレッド {#threads}

1 つのコンテキストを複数のスレッドから同時に使ってはいけません。デバッグ用にときどき別スレッドから触りたいだけならロックで囲みます。

描画を別スレッドで行いたいときはフレームの終わりに `ImDrawData` とテクスチャの要求を、別のスレッドに渡せる形にして保存します。公式は `imgui_club` に `ImDrawDataSnapshot` と `ImTextureQueue` を用意しています。複数のコンテキストを複数のスレッドで使う場合は、`GImGui` をスレッド ローカルにします。複数のコンテキストを 1 つの画面に重ねる `imgui_multicontext_compositor` もあります。明示的にコンテキストを渡す API の改造パッチ（#5856）もありますが、メンテナンスされていません。

## DPI とフォント {#dpi}

1.92 以降はフォントを好きなサイズで使えます。基準のサイズは `style.FontSizeBase`、全フォントの拡大率は `style.FontScaleDpi` です。`ImGui::PushFont(nullptr, 42.0f)` と書くとフォントはそのままで、サイズだけを 42 にします。このサイズには `FontScaleDpi` が掛かります。`ImGui::PushFont(newFont, 42.0f)` はフォントとサイズを同時に変えます。

docking ブランチには `io.ConfigDpiScaleFonts` と `io.ConfigDpiScaleViewports` があります。余白や角の丸みなどのスタイルの大きさは、`style.ScaleAllSizes(factor)` で一度だけ拡大します（単一のビューポートの場合）。大きさを直接の数値で書かずに `GetFontSize()` や `GetFrameHeight()` から導くほうが、DPI が変わっても崩れません（[スタイルとテーマ](style.md#dpi)）。

Windows ではアプリが DPI 対応を宣言していないと OS が画面を引き伸ばして、文字がぼやけます。SDL2 は `SDL_WINDOW_ALLOW_HIGHDPI` と `::SetProcessDPIAware()`、SDL3 は `SDL_WINDOW_HIGH_PIXEL_DENSITY` を指定します。GLFW は自動です。それ以外（Win32 を直接使う場合など）は、`ImGui_ImplWin32_EnableDpiAwareness()` を呼ぶかアプリケーション マニフェストに `<dpiAware>` を書きます。

## フォントと日本語 {#fonts}

自分のフォントを使うには `io.Fonts->AddFontFromFileTTF("myfontfile.ttf", size_in_pixels)` を呼びます。何も指定しないときのフォントはソースに埋め込まれた ProggyClean（等幅・サイズ 13）です。文字列の中の `\` は `"MyFolder\\MyFont.ttf"` のように 2 つ重ねるか `/` を使います。アイコン フォントはメインのフォントに結合して使い複数のフォントは、1 つのアトラスにまとめます（[日本語フォントとアイコン](fonts.md)）。

非ラテン文字（日本語）の扱いは 1.92 以降で変わりました。1.92 以降は文字の範囲（グリフ範囲）を指定する必要がありません。1.92 より前は `io.Fonts->GetGlyphRangesJapanese()` のような範囲を渡すか `ImFontGlyphRangesBuilder` の `AddText`・`AddChar`・`AddRanges`・`BuildRanges` で、必要な文字だけの範囲を作りました。

すべての文字列は UTF-8 です。C++11 なら `u8"..."` を使います。ローカルのコード ページ（Shift-JIS など）は使えません（[文字コード](../../encoding/index.md)）。文字の入力は `io.AddInputCharacter()` で渡します。Windows の `WM_CHAR`・`WM_UNICHAR`・`WM_IME_CHAR` から渡す形です。IME の候補ウィンドウの位置を合わせるには `ImGui::GetMainViewport()->PlatformHandleRaw` に自分の `HWND` を設定します。

## よくある不安 {#concerns}

**本格的なツールに使えるか。** 使えます。ゲームのエディタ・デバッガ・プロファイラが、ImGui で作られています。作りが単純なのでチーム全員が使う常設のツールにしやすいという利点があります。

**見た目を作り込めるか。** 色・大きさ・余白・角の丸み・フォントは変えられますが設計は、デバッグ ツール向けです。製品のゲーム内 UI をこれだけで作り込む使い方は想定されていません。

**C++ の何を使っているか。** 関数のオーバーロード・デフォルト引数・名前空間・コンストラクター・テンプレート（`ImVector<>` など）という、C++11 の小さな部分集合です。C++ の標準ヘッダーは include しません。他の言語から使うためのバインディングを作る道具として、Dear Bindings と cimgui があります。

## このページで再現していないもの

FAQ の末尾の「Community」の節（企業や個人の資金援助、ISSUE や Wiki への協力のお願い使用事例の共有）は、ライブラリの使い方ではないので、訳していません。使用事例の一覧と資金援助の案内は公式の Wiki にあります。

## 関連ページ

- [バックエンドと例](backends.md)
- [imconfig.h の設定マクロ](config.md)
- [仕組みと最小のコード](basics.md)
- [レイアウトとウィンドウ](layout.md)（ID の節）
- [日本語フォントとアイコン](fonts.md)
- [テクスチャと画像](textures.md)
- [Dear ImGui の FAQ（公式）](https://github.com/ocornut/imgui/blob/master/docs/FAQ.md)
