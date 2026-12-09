---
title: imconfig.h の設定マクロ
tags:
  - 外部ライブラリ
  - GUI
---

# imconfig.h の設定マクロ

ImGui の挙動は `imgui.h` を直接いじらなくても、かなり変えられます。デモ ウィンドウを製品に入れたくない。フォントの描画を FreeType にしたい。1 つの描画リストで 65,536 頂点を超えたい。こうした要望はほとんど `imconfig.h` のマクロで済みます。

`imconfig.h` は ImGui のソースに最初から入っている設定ファイルです。中身はすべてコメントアウトされたマクロの見本で、有効になっているのは `#pragma once` だけです。使いたいマクロの行のコメントを外すかビルド設定（プロジェクトのプリプロセッサ定義）に書きます。ImGui を更新するたびに `imconfig.h` が上書きされるのが困るなら `IMGUI_USER_CONFIG` で、自分の設定ファイルを指す方法もあります。

!!! info "このページを読む前に"
    - [導入（Visual Studio）](install.md)（プロジェクトにマクロを定義する場所）
    - [バックエンドと例](backends.md)（`ImDrawIdx` などがバックエンドとつながる部分）

このページは公式の `imconfig.h`（master）を全部読んで、そこにあるマクロをすべて挙げています。ただし、各マクロが実装のどこで効くか（`imgui.cpp` などの中）は、読んでいないので書いていません。コメントに書かれている範囲の説明です。コードはコンパイルしていません。

!!! warning "全体で同じ定義にする"
    設定のマクロは ImGui を使うすべてのソース ファイルで、同じ値でなければなりません。一部のファイルだけ違う定義で `imgui.h` を読むと構造体の大きさが食い違って、実行時に壊れます。ビルド設定に書くか `imconfig.h` に書いてください。1 つの `.cpp` の中で `#define` する方法は、`IMGUI_DEFINE_MATH_OPERATORS` だけが例外です。

## 設定ファイルの指定と基本 {#basic}

`IMGUI_USER_CONFIG` は `imconfig.h` の代わりに読み込む設定ファイルの名前です。たとえば `"my_imgui_config.h"` と定義します。ImGui のソースに手を入れずに設定を自分のリポジトリに持てます。

`IM_ASSERT(_EXPR)` は assert の動作です。デフォルトは標準の `assert()` です。ImGui の API を間違って使うと assert で止まる作りなので、これを自分のログ システムに差し替えたり例外にしたりできます。`((void)(_EXPR))` に定義すると assert が無効になります。製品ビルドで無効にするのは止まらないだけで、間違った使い方が直るわけではない点に注意します。

`IMGUI_API` は API のシンボルの宣言に付く属性です。ImGui を DLL にして使うときに MSVC なら `__declspec(dllexport)` や `dllimport`、GCC と Clang なら `visibility("default")` を指定するために使います。

`IMGUI_DISABLE_OBSOLETE_FUNCTIONS` は古い関数・列挙型・挙動を定義しないようにします。新しい版に上げたときに古い API を使っている所が、コンパイル エラーとして見つかります。ImGui を更新するたびに一度これを有効にしてビルドすると、後で消える API を使っていないか確認できます。

## 機能を無効にする {#disable}

`IMGUI_DISABLE` を定義すると ImGui のすべてが無効になります。ヘッダーもソースも空になります。ImGui を使わないビルド構成（配布用など）で、ソースの一覧を変えずに済ませたいときに使います。

`IMGUI_DISABLE_DEMO_WINDOWS` は `ShowDemoWindow()` と `ShowStyleEditor()` を空にします。デモのコードは大きいので実行ファイルを小さくしたいときに効きます。`IMGUI_DISABLE_DEBUG_TOOLS` は `ShowMetricsWindow()`・`ShowDebugLogWindow()`・`ShowIDStackToolWindow()` を空にします。これらを使う場合は[ゲームでのデバッグ画面](debug-ui.md) と[FAQ](faq.md#id-stack) の ID スタックの話を見てください。

`IMGUI_DISABLE_SSE` は SSE の命令を使える環境でも使わないようにします。

## OS の関数とデフォルトの実装 {#platform}

ImGui はクリップボードや時刻など OS の機能を使うデフォルトの実装を持っています。自分で用意するときやリンクしたくないライブラリがあるときに無効にします。

Win32 では 4 つあります。`IMGUI_DISABLE_WIN32_DEFAULT_CLIPBOARD_FUNCTIONS` はデフォルトの Win32 のクリップボードの処理とそれがリンクする関数を外します。`IMGUI_ENABLE_WIN32_DEFAULT_IME_FUNCTIONS` はデフォルトの Win32 の IME の処理を入れます。これは imm32 に依存します。`IMGUI_DISABLE_WIN32_DEFAULT_IME_FUNCTIONS` は逆に IME の処理を外して、imm32 を要らなくします。`IMGUI_DISABLE_WIN32_FUNCTIONS` はクリップボードと IME を含め Win32 の関数を一切使わせません。

macOS には `IMGUI_ENABLE_OSX_DEFAULT_CLIPBOARD_FUNCTIONS` があります。デフォルトの macOS のクリップボードの処理を入れるもので、ApplicationServices のリンクが必要です。

デフォルトの関数を外すマクロは次のものです。

- `IMGUI_DISABLE_TIME_FUNCTIONS`: `platform_io.Platform_SessionDate` を `time()` と `localtime_r()` で設定する処理を止める。
- `IMGUI_DISABLE_DEFAULT_SHELL_FUNCTIONS`: デフォルトの `platform_io.Platform_OpenInShellFn()` を外す。
- `IMGUI_DISABLE_DEFAULT_FORMAT_FUNCTIONS`: `ImFormatString` と `ImFormatStringV` を外し、自分で用意する。
- `IMGUI_DISABLE_DEFAULT_MATH_FUNCTIONS`: `ImFabs`・`ImSqrt`・`ImPow`・`ImFmod`・`ImCos`・`ImSin`・`ImAcos`・`ImAtan2` を外す。
- `IMGUI_DISABLE_FILE_FUNCTIONS`: ファイル関数と `ImFileHandle` をすべて外し、中身のないものに置き換える。
- `IMGUI_DISABLE_DEFAULT_FILE_FUNCTIONS`: デフォルトのファイル関数を外し、自分で実装する。`LogToTTY()` も使えなくなる。
- `IMGUI_DISABLE_DEFAULT_ALLOCATORS`: デフォルトの `malloc()` と `free()` を使うアロケーターを外す。その場合は `ImGui::SetAllocatorFunctions()` を必ず呼ぶ。

ゲーム エンジンではメモリの確保を自分のアロケーターに通したいことがよくあります。`IMGUI_DISABLE_DEFAULT_ALLOCATORS` を定義して `SetAllocatorFunctions` をコンテキストを作る前に呼びます。呼ばないまま使うと確保の時点で落ちます。

```cpp
// アロケーターを、エンジンのものに差し替える。CreateContext より前に呼ぶ。
// IMGUI_DISABLE_DEFAULT_ALLOCATORS を定義したときは、この呼び出しが必須。
ImGui::SetAllocatorFunctions(
    [](size_t size, void* userData) -> void* { return MyEngineAlloc(size); },   // 確保。size は bytes
    [](void* ptr, void* userData) { MyEngineFree(ptr); },                       // 解放
    nullptr);                                                                   // userData。使わなければ nullptr
ImGui::CreateContext();                                                         // この後に、コンテキストを作る
```

この呼び出しはラムダ式を使う私の例で、`MyEngineAlloc` と `MyEngineFree` は仮の名前です。コンパイルしていません。

## フォントの設定 {#fonts}

フォントは ImGui に埋め込まれた 2 種類があります。`IMGUI_DISABLE_DEFAULT_FONT` はその両方を無効にします（ビットマップの ProggyClean と、ベクターの ProggyForever）。このとき `AddFontDefault…` 系の関数は assert で止まります。`IMGUI_DISABLE_DEFAULT_FONT_BITMAP` はビットマップ版（ProggyClean）だけを無効にし、`AddFontDefaultBitmap()` が assert になります。`IMGUI_DISABLE_DEFAULT_FONT_VECTOR` はベクター版（ProggyForever）だけを無効にし、`AddFontDefaultVector()` が assert になります。自分のフォントを必ず読み込む構成なら埋め込みを外して、実行ファイルを小さくできます。日本語のフォントについては [日本語フォントとアイコン](fonts.md) です。

FreeType と stb_truetype の切り替えもここで決めます。デフォルトの ImGui は `stb_truetype` でフォントを描きます。`IMGUI_ENABLE_FREETYPE` を定義するとフォント アトラスの構築とラスタライズに FreeType を使います。FreeType を使うには `misc/freetype/` のファイルもプロジェクトに足す必要があります。この点はこのページで読んだ `imconfig.h` には書かれていないので、公式の `misc/freetype/` のドキュメントを確認してください。

`IMGUI_ENABLE_FREETYPE_PLUTOSVG` と `IMGUI_ENABLE_FREETYPE_LUNASVG` は OpenType の SVG フォント（絵文字など）を plutosvg または lunasvg で描きます。どちらも `IMGUI_ENABLE_FREETYPE` が前提です。`IMGUI_ENABLE_STB_TRUETYPE` は FreeType を使うビルドでも stb_truetype の実装をあわせてコンパイルさせます。

`IMGUI_USE_WCHAR32` は `ImWchar` を 32 ビットにします。Unicode の 0xFFFF を超えるコードポイント（一部の絵文字や、まれな漢字）を扱いたいときに定義します。

## 描画に関わる設定 {#draw}

`ImDrawIdx` は頂点インデックスの型です。デフォルトは 16 ビットで、1 つの描画リストで使える頂点数が 65,536 に制限されます。`ImDrawIdx` を `unsigned int` に定義するとこれを超える大きなメッシュを描けます。ただし、バックエンドが 32 ビットのインデックスに対応している必要があります。代わりに `ImGuiBackendFlags_RendererHasVtxOffset` に対応するレンダラーを使う方法もあります（[バックエンドと例](backends.md#render-draw-data)）。

`ImDrawCallback` は描画コールバックの関数の型を差し替えるマクロです。レンダラーのバックエンドも同じ型に合わせて直す必要があります。

色のパックの形も変えられます。`IMGUI_USE_BGRA_PACKED_COLOR` を定義すると頂点の色を RGBA ではなく BGRA の 8 ビットで詰めます。バックエンド側にもその対応が必要です。`IM_COL32_R_SHIFT`・`IM_COL32_G_SHIFT`・`IM_COL32_B_SHIFT`・`IM_COL32_A_SHIFT`・`IM_COL32_A_MASK` は `IM_COL32()` が色を詰めるビット位置を直接上書きします。デフォルト以外の値にするときはやはりバックエンドの対応が要ります。

`IMGUI_USE_LEGACY_CRC32_ADLER` は 1.91.6 より前の CRC32-adler のテーブルを使うマクロです。`imgui.ini` などに保存した古いデータとの互換を保つために使います。

## stb ライブラリの設定 {#stb}

ImGui はフォントの描画や矩形のパッキングに stb のライブラリの一部を、組み込んで使っています。

`IMGUI_STB_TRUETYPE_FILENAME` と `IMGUI_STB_RECT_PACK_FILENAME` は自分で用意した `stb_truetype.h` と `stb_rect_pack.h` のパスを指します。すでにプロジェクトに stb を入れていて、2 つの版が衝突するときに使います。`IMGUI_STB_SPRINTF_FILENAME` は `stb_sprintf.h` のパスです。`IMGUI_USE_STB_SPRINTF` を定義したときだけ使われます。

`IMGUI_DISABLE_STB_TRUETYPE_IMPLEMENTATION` と `IMGUI_DISABLE_STB_RECT_PACK_IMPLEMENTATION` は ImGui に埋め込まれた実装をコンパイルしないようにします。`IMGUI_DISABLE_STB_SPRINTF_IMPLEMENTATION` も同様で `IMGUI_USE_STB_SPRINTF` のときだけ意味があります。ほかの場所で同じ stb の実装を定義していると、リンクのときに同じシンボルが 2 重にあるというエラーになります。そのときに、ImGui 側を外します。

`IMGUI_USE_STB_SPRINTF` は `vsnprintf` の代わりにより速い stb_sprintf を使います。このとき、コンパイラーによる書式文字列の引数チェックが無効になります。`imconfig.h` には `IMGUI_DISABLE_STB_TRUETYPE` という名前も stb_truetype のオプションの並びにありますが、説明は書かれていません。

## 数学型との連携 {#math}

自分のベクトル型と `ImVec2` の間を行き来できるようにするマクロが 3 つあります。

`IM_VEC2_CLASS_EXTRA` と `IM_VEC4_CLASS_EXTRA` は `ImVec2` と `ImVec4` のクラスの中に展開されるコードで、自分のベクトル型との間のコンストラクターと型変換演算子を書きます。

```cpp
// imconfig.h に書く例。MyVec2 と MyVec4 は、自分のゲームのベクトル型（x, y, z, w のメンバーを持つ）
#define IM_VEC2_CLASS_EXTRA                                              \
    constexpr ImVec2(const MyVec2& f) : x(f.x), y(f.y) {}                \
    operator MyVec2() const { return MyVec2(x, y); }

#define IM_VEC4_CLASS_EXTRA                                              \
    constexpr ImVec4(const MyVec4& f) : x(f.x), y(f.y), z(f.z), w(f.w) {} \
    operator MyVec4() const { return MyVec4(x, y, z, w); }
```

これで `ImGui::SetCursorPos(myVec2)` のように自分の型をそのまま渡せ `ImVec2` を受け取る側も自分の型として使えます。この書き方は `imconfig.h` のコメントが示す形を私が具体化した例で、コンパイルしていません。

`IMGUI_DEFINE_MATH_OPERATORS` は `ImVec2` と `ImVec4` の基本的な演算子（`+` `-` `*` `/`）を `imgui.h` を読むすべてのファイルで有効にします。1 つのファイルだけで使いたいときは、そのファイルの `#include "imgui.h"` の前に定義します。

## デバッグ用のマクロ {#debug}

`IM_DEBUG_BREAK` はデバッガーに止める動作です。`IM_ASSERT(0)` や `__debugbreak()` に定義します。`IMGUI_DEBUG_PARANOID` は遅くなる代わりにより厳密な assert を有効にします。`IMGUI_DEBUG_HIGHLIGHT_ALL_ID_CONFLICTS` は ID の衝突をホバーする前から強調します。ImGui が大幅に遅くなるので、ときどき使うだけにします（[ID スタックの説明](faq.md#id-stack)）。

`IMGUI_ENABLE_TEST_ENGINE` は imgui_test_engine のフックを有効にします。ふつうは `imgui_te_imconfig.h` を include すると、定義されます。

## ユーザー用のヘッダー {#user-header}

`IMGUI_INCLUDE_IMGUI_USER_H` を定義すると `imgui.h` の末尾で `imgui_user.h` が読み込まれます。`IMGUI_USER_H_FILENAME` でそのファイルのパスを変えられます。ImGui の名前空間に自分の補助関数を足したいときに使えます。

## このページで再現していないもの

`imconfig.h` の各マクロが ImGui 本体のどのファイルで参照されているかは読んでいません。FreeType のビルド手順（`misc/freetype/`）は、別のドキュメントでこのページでは扱っていません。

## 関連ページ

- [導入（Visual Studio）](install.md)
- [ImGui の FAQ](faq.md)
- [バックエンドと例](backends.md)
- [日本語フォントとアイコン](fonts.md)
- [imconfig.h（公式）](https://github.com/ocornut/imgui/blob/master/imconfig.h)
