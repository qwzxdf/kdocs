---
title: 日本語フォントとアイコン
tags:
  - 外部ライブラリ
  - GUI
---

# ImGui のフォント（日本語・アイコン・サイズ）

ImGui を初めて動かして `ImGui::Text("こんにちは")` と書くと画面には `????` が並びます。ボタンの名前を日本語にしたいだけなのに、何も読めません。原因は ImGui に最初から入っているフォントに日本語の字形がないことです。日本語を出すには日本語を含むフォントファイル（`.ttf` / `.otf` / `.ttc`）を自分で読み込んで ImGui に渡します。

このページは公式の `docs/FONTS.md` と `imgui.h` のコメントに沿って、フォントまわりを一通り日本語で説明します。基準にしたのは **Dear ImGui 1.92 以降**（`imgui.h` の版は 1.93.2 WIP）です。1.92 でフォントの仕組みが大きく変わり「文字範囲を先に指定する」「サイズごとに別のフォントを作る」という手間がなくなりました。古い版（〜1.91）の書き方は各節の最後と「旧版の書き方」にまとめています。

!!! tip "ポイント"
    1.92 以降の ImGui は、使われた文字をその場でアトラスに焼き付けます。日本語のために `GetGlyphRangesJapanese()` を渡す必要はありません。フォントの大きさも `PushFont(nullptr, 24.0f)` のようにいつでも変えられます。ただしこの動的な仕組みにはバックエンドが `ImGuiBackendFlags_RendererHasTextures` を立てていることが必要です。公式のバックエンドは対応済みです。古いバックエンドや自作のバックエンドを使っているときは、[バックエンドと例](backends.md)を見てください。

!!! info "このページを読む前に"
    - [Dear ImGui](index.md)（このセクション全体の地図と読む順番）
    - [Dear ImGui の導入（Visual Studio）](install.md)（ImGui の入れ方）
    - [仕組みと最小のコード](basics.md)（`CreateContext` と 1 フレームの流れ）

## 日本語が `?` になる理由 {#why}

ImGui は文字を描くときあらかじめ**フォント アトラス**と呼ぶ 1 枚のテクスチャに文字の絵（グリフ）を並べておき、その一部を切り出して四角形として描きます。アトラスにない文字は描けません。

ImGui にはフォントを何も読み込まなくても文字が出るように 2 種類のフォントが実行ファイルの中に埋め込まれています。1 つは **ProggyClean** で、13 ピクセルの大きさにぴったり合わせたビットマップ風のフォントです。拡大すると崩れます。もう 1 つは **ProggyForever** の一部で、ProggyClean に似せた拡大に強いフォントです。どちらも MIT ライセンスで、収録している文字は主にラテン文字です。ひらがなもカタカナも漢字もありません。

字形がない文字はフォールバックの文字（既定では `?` か U+FFFD）で置き換えられます。つまり日本語が `?` になるのは、ImGui の不具合ではありません。日本語の字形を持つフォントを読み込めば直ります。

```text
埋め込みのフォント:  A B C a b c 1 2 3 ...     （日本語の字形なし → ? で表示）
日本語フォント     :  A B C あ い う 漢 字 ...   （日本語の字形あり）
```

埋め込みのフォントを使うかどうかを選ぶ関数が `AddFontDefault()` です。1.92 以降は次の 3 つがあります。

- `AddFontDefaultVector()` は ProggyForever を読み込みます。大きなサイズでもきれいに描けます。
- `AddFontDefaultBitmap()` は ProggyClean を読み込みます。13 ピクセル前後で拡大しない使い方に向いています。
- `AddFontDefault()` はサイズを見て自動で選びます。`style.FontSizeBase * style.FontScaleMain * style.FontScaleDpi` が 15 以上なら ProggyForever です。

何も読み込まずに `NewFrame()` を呼ぶと ImGui は `AddFontDefault()` を自分で呼びます。実行ファイルを小さくしたいときは `imconfig.h` で `IMGUI_DISABLE_DEFAULT_FONT` を定義すると埋め込みのフォントを外して約 26 KB 減らせます。そのときは必ず自分でフォントを読み込んでください。フォントが 1 つもない状態では描けずアサートで止まることがあります。マクロの扱いは [imconfig.h の設定マクロ](config.md)にまとめています。

<svg class="fig flow" viewBox="0 0 894 112" role="img" aria-label="文字を出すまでの流れ"><defs><marker id="fl30661" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">文字を出すまでの流れ</text><line x1="189" y1="64" x2="241" y2="64" stroke="currentColor" stroke-width="2" marker-end="url(#fl30661)"/><line x1="453" y1="64" x2="505" y2="64" stroke="currentColor" stroke-width="2" marker-end="url(#fl30661)"/><line x1="685" y1="64" x2="737" y2="64" stroke="currentColor" stroke-width="2" marker-end="url(#fl30661)"/><rect x="28" y="44" width="158" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="107.0" y="64" text-anchor="middle" dominant-baseline="central" style="font-weight:600">フォントファイル</text><rect x="244" y="44" width="206" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="347.0" y="64" text-anchor="middle" dominant-baseline="central" style="font-weight:600">アトラス（テクスチャ）</text><rect x="508" y="44" width="174" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="595.0" y="64" text-anchor="middle" dominant-baseline="central" style="font-weight:600">文字の絵を切り出す</text><rect x="740" y="44" width="126" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="803.0" y="64" text-anchor="middle" dominant-baseline="central" style="font-weight:600">四角形で描く</text></svg>

## 日本語フォントを読み込む {#load}

最小の形は次のとおりです。1.92 以降の書き方です。

```cpp
#include "imgui.h"

// ImGui::CreateContext() の後、最初の NewFrame() の前（バックエンドの初期化の前後どちらでもよい）に呼ぶ
void LoadJapaneseFont() {
  ImGuiIO& io = ImGui::GetIO();  // フォント アトラスは io.Fonts が持っている

  // 戻り値は ImFont*。1 つ目に読み込んだフォントが既定のフォントになる
  ImFont* font = io.Fonts->AddFontFromFileTTF(
      "C:/Windows/Fonts/meiryo.ttc");  // 区切りは / か \\（\ 1 本は文字列のエスケープになる）

  // font が nullptr のときは読み込みに失敗している（AddFontXXX はパス不正でアサートする）
  IM_ASSERT(font != nullptr);
}
```

`AddFontFromFileTTF` はファイルを開いてフォントのデータを読みアトラスに登録します。1.92 以降はサイズの引数を省略できます。省略したときは `ImGui::GetStyle().FontSizeBase` を基準の大きさとして使います。FONTS.md には「基準の大きさは `style.FontSizeBase` で決める」とあります。旧版ではサイズ（ピクセル）を必ず引数で渡す必要がありました。

どの文字を取り込むかを指定する必要もありません。`Text("こんにちは")` と書いた瞬間に使われた文字のグリフが焼き付けられアトラスのテクスチャが更新されます。日本語の漢字は数千字ありますが、画面に出した文字だけがアトラスに入るので、メモリも起動時間も小さく済みます。

### フォントファイルの置き場所

OS にあるフォントを使うかゲームにフォントを同梱するかを決めます。

OS のフォントは手軽です。Windows ならメイリオ（`meiryo.ttc`）、游ゴシック（`YuGothM.ttc`）、MS ゴシック（`msgothic.ttc`）が標準で入っています。ただし環境によって入っていないことがありフォントによっては再配布も許されていません。ツールを自分の PC だけで使うなら十分です。

配布するゲームやツールにはフォントを同梱します。Noto Sans JP のような SIL Open Font License（OFL）のフォントは同梱でき、見た目がどの PC でもそろいます。実行ファイルの隣に `assets/fonts/NotoSansJP-Regular.ttf` のように置きパスは実行ファイルを基準に組み立てます。相対パスは**実行ファイルの場所ではなく、カレントディレクトリ**から探されます。Visual Studio のデバッグ実行ではカレントディレクトリがプロジェクトのフォルダになることが多く、IDE で動くのに単体で動かすと失敗する、という症状になります。

`.ttc` は複数のフォントを 1 つにまとめたファイルです。`ImFontConfig::FontNo` に番号を入れると中のどのフォントを使うかを選べます。既定は 0（先頭）です。MS ゴシックの `msgothic.ttc` には MS ゴシック・MS UI ゴシック・MS Pゴシックが入っていて、番号で切り替えます。

### パスと UTF-8 の落とし穴

FONTS.md はフォントが出ない原因として次の 4 つを挙げています。順に確かめるのが早道です。

1. **ファイル名が間違っている。** 文字列リテラルでバックスラッシュを 1 本だけ書くと `\M` のようにエスケープとして解釈されます。`\\` か `/` を使ってください。パス不正のとき `AddFontXXX()` はアサートで止まります。止まらずに `nullptr` を返す設定（アサートの無効化）にしている場合は、戻り値を必ず調べます。
2. **UTF-8 が壊れている。** 表示する文字列が UTF-8 で正しく入っていないと文字が化けます。`ImGui::DebugTextEncoding("こんにちは")` で文字列のバイト列を確かめられます。
3. **文字範囲が足りない。** これは 1.92 より前の話です。1.92 以降でバックエンドも新しければ、範囲の指定は要りません。
4. **アトラスのアップロードに失敗している。** 画面に白い四角が出る症状です。詳しくは後の「アトラスの大きさ」で書きます。

UTF-8 についてはソースの文字コードも関わります。MSVC では `/utf-8` を付けてコンパイルしてください。付けないとソースが UTF-8 でも文字列リテラルが Shift_JIS の解釈で埋め込まれることがあります。文字コード全般は[文字コードの基礎](../../encoding/unicode-basics.md)と [Windows API と文字コード](../../encoding/windows-api.md)で説明しています。

C++20 では `u8"..."` リテラルの型が `char8_t` になり `const char*` を受け取る ImGui の関数にそのまま渡せなくなります。キャストするか `/Zc:char8_t-`（MSVC）や `-fno-char8_t`（Clang / GCC）でこの挙動を切ってください。UTF-8 でソースを保存して `/utf-8` を付けるなら `u8` を付けずに普通のリテラルで書くのが一番簡単です。

## フォントの大きさ {#size}

1.92 以降は大きさを 3 つの値で管理します。いずれも `ImGuiStyle`（`ImGui::GetStyle()`）のメンバーです。

`FontSizeBase` は基準の大きさです。ピクセル単位で `PushFont(nullptr, size)` で一時的に変えられます。`FontScaleMain` はアプリ全体の倍率です。ユーザーが「文字を 1.2 倍にしたい」と設定する用途を想定しています。`FontScaleDpi` はモニターの DPI から決まる倍率です。この 3 つを掛けたものが実際に描かれるピクセルの大きさです。

```cpp
ImGuiStyle& style = ImGui::GetStyle();
style.FontSizeBase = 18.0f;      // 倍率をかける前の基準の大きさ（ピクセル）
style.FontScaleMain = 1.0f;      // アプリ全体の倍率（設定画面の「文字の大きさ」など）
style.FontScaleDpi = 1.5f;       // 150% 表示のモニターなら 1.5（描かれる大きさは 18 × 1 × 1.5 = 27 ピクセル）
```

高 DPI への対応は `FontScaleDpi` にモニターのコンテンツ スケールを入れるだけで済みます。余白や枠の太さも倍にしたいときは `style.ScaleAllSizes(scale)` を呼びます。この関数は初期化のときに 1 回呼ぶか倍率が変わるたびに呼びます。毎フレーム呼ぶ場合は元の値から計算し直す必要があります（呼ぶたびに掛け算されるため）。詳しくは [スタイルとテーマ](style.md#dpi)で説明します。macOS のバッキング スケールは、新しいバックエンドなら自動で処理されます。

旧版では `io.FontGlobalScale` が全体の倍率でした。1.92.0 で `FontScaleMain` に移っています。古い `FontGlobalScale` で拡大するとアトラスの絵を引き伸ばすので文字がぼやけました。1.92 の動的フォントでは拡大後のサイズで絵を焼き直すので、ぼやけません。

### 場所ごとに大きさを変える：PushFont

見出しだけ大きく注釈だけ小さくしたいときは、`PushFont(font, size)` と `PopFont()` を使います。

```cpp
// 第 1 引数 nullptr は「今のフォントのまま」、第 2 引数 0.0f は「今の大きさのまま」の意味
ImGui::PushFont(nullptr, 32.0f);   // 大きさだけ 32 ピクセルにする（FontSizeBase の置き換え）
ImGui::Text("タイトル");
ImGui::PopFont();                  // Push と数を必ず合わせる（合わないとアサート）

ImGui::PushFont(bold_font, 0.0f);  // フォントだけ太字用に替え、大きさは今のまま
ImGui::Text("警告");
ImGui::PopFont();
```

`GetFontSize()` は倍率を掛けた後の描画サイズを返します。これを `PushFont` の第 2 引数に渡してはいけません。倍率が二重にかかります。基準の大きさが欲しいときは `style.FontSizeBase` を読みます。1 引数だけの `PushFont(font)` は 1.92 で削除されました。古いコードをそのまま使うとコンパイルエラーになります。`PushFont(font, 0.0f)` に直してください。

読み込み時に決めた大きさで固定される旧版では、見出し用に 32 ピクセルのフォントをもう 1 つ読み込む必要がありました。動的フォントなら同じフォントを別の大きさで使うだけです。サイズごとに「焼き付けたもの（`ImFontBaked`）」が内部で用意され `GetFontBaked()` で今の大きさの分を取れます。

## 複数のフォントを結合する {#merge}

日本語フォントにはラテン文字の字形がないものや見た目がぱっとしないものがあります。「英数字は好みのフォント、日本語は別のフォント、アイコンはアイコン フォント」のように複数のフォントを 1 つのフォントにまとめるのが**結合（マージ）**です。

```cpp
ImGuiIO& io = ImGui::GetIO();

// 1 つ目: 土台になるフォント（ラテン文字が綺麗なもの）
io.Fonts->AddFontFromFileTTF("assets/fonts/Roboto-Medium.ttf");

// 2 つ目: 日本語。MergeMode を立てると「直前に読み込んだフォントに足す」意味になる
ImFontConfig config;
config.MergeMode = true;           // 新しいフォントを作らず、前のフォントの一部にする
io.Fonts->AddFontFromFileTTF("assets/fonts/NotoSansJP-Regular.ttf", 0.0f, &config);
```

`MergeMode = true` の入力は新しいフォントを作らず**直前に読み込んだフォントの文字を増やします**。そのため、必ず土台のフォントを先に読み込みます。`ImFontConfig` はコピーされるのでローカル変数のままで構いません。

同じ文字を複数のフォントが持っているときは、**リストの前にあるフォントが優先されます**。1.92 以降は描くときに前のフォントから順に調べ最初にその文字を持っていたフォントを使います。たとえば土台の Roboto にも数字と記号が入っていて、日本語フォントにも英数字が入っていれば、英数字は Roboto で描かれます。

どのフォントが文字を提供しているかを確かめるには、Metrics / Debugger の「Input Glyphs Overlap Detection Tool」を使います（[ゲームでのデバッグ画面](debug-ui.md)で関連する画面を扱っています）。

特定の範囲だけは使いたくない、という場合は `ImFontConfig::GlyphExcludeRanges` に除外する範囲（`{0x0020, 0x00FF, 0}` のようなゼロ終端の配列）を渡します。日本語フォントのラテン文字だけを無視する、といった使い方です。この配列はフォントが生きている間、メモリ上に残しておく必要があります。

## ImFontConfig の全項目 {#config}

`ImFontConfig` はフォントを 1 つ読み込むときの細かい設定です。`AddFontXXX` に渡した構造体は内部でコピーされます。`imgui.h` にあるメンバーを役割ごとに説明します。

### データの出どころ

`Name` はデバッグ表示用の名前です（40 文字まで）。自動で埋まるので触る必要はあまりありません。`FontData` と `FontDataSize` はメモリ上の TTF / OTF のデータとそのサイズです。`AddFontFromMemoryTTF` を使うときに内部で設定されます。

`FontDataOwnedByAtlas`（既定 `true`）はそのデータの持ち主がアトラスかどうかです。`true` のときはアトラスが後でメモリを解放します。自分で確保した配列や静的な配列を渡すときは `false` にします。`true` のまま静的な配列を渡すと終了時に存在しないものを `free` しようとして落ちます。1.92 以降はデータがアトラスの生きている間ずっと有効でなければならない点にも注意してください（途中でサイズを変えて焼き直すためです）。FONTS.md によると 1.92.0 のこの経路にはバグがあり 1.92.6 で直りました。

`FontNo`（既定 0）は `.ttc` の中の番号です。

### 見た目の調整

`SizePixels` はラスタライザーが出力するサイズ（ピクセル）です。`AddFontXXX` の引数で渡した値が入ります。`OversampleH`（自動で 2 前後）と `OversampleV`（自動で 1 前後）は、サブピクセル位置の描画を滑らかにする水平・垂直方向のオーバーサンプリングです。値を増やすと文字の縁が滑らかになりますが、アトラスが大きくなります。`PixelSnapH`（既定 `false`）は各グリフの送り幅（`AdvanceX`）を整数ピクセルに揃えます。文字の間隔がそろってくっきりしますが、小数のサイズでは崩れます。有効にすると `OversampleH/V` は 1 になります。

`GlyphOffset`（既定 0, 0）はこのフォントの全グリフを上下左右にずらす量です。複数のフォントを結合したときベースラインがずれて見える場合の補正に使います。`GlyphMinAdvanceX`（既定 0）と `GlyphMaxAdvanceX`（既定 `FLT_MAX`）は送り幅の下限と上限です。両方に同じ値を入れると等幅になります。アイコン フォントを等幅にそろえるのに使います。`GlyphExtraAdvanceX`（既定 0）はグリフごとに足す余白です。拡大縮小の対象にならない値です。

`RasterizerMultiply`（既定 1.0）はラスタライズした濃さにかける倍率です。薄いフォントを少し濃くしたいときに 1.2 などにします。`RasterizerDensity`（既定 1.0）は旧い DPI 対応の値で、バックエンドがテクスチャの更新に対応していないときだけ使われます。`ExtraSizeScale`（既定 1.0）は `SizePixels` に対する追加の倍率です。`EllipsisChar` は省略記号に使う文字コードを明示します。0 なら自動です。

### 文字範囲（旧版・特殊用途）

`GlyphRanges` は旧版で取り込む文字の範囲を指定するための配列です（0 で終わる閉区間の組を並べたもの）。1.92 以降は不要になりました。使う場合でもフォントが生きている間は配列をメモリに残しておきます。`GlyphExcludeRanges` は先ほどの除外用の配列です。

### 結合とローダー

`MergeMode` は結合のフラグです。`FontLoaderFlags`（既定 0）はフォントのローダー固有のフラグです。FreeType では後述の色付きグリフなどをここで指定します。迷ったら 0 のままにしてください。旧名の `FontBuilderFlags` は 1.92 で `FontLoaderFlags` に変わりました。

なお `PixelSnapV` は 1.91.6 で廃止され `GlyphExtraSpacing` は削除されています。古い記事のコードにこれらが出てくる場合は、無視して構いません。

## アイコン フォント {#icons}

ボタンやメニューに小さな絵（保存、削除、再生…）を付けたいとき画像ファイルを使う代わりに**アイコン フォント**を使う方法があります。アイコンの絵を文字として収録したフォントで、文字と同じように色もサイズも変えられます。Font Awesome・Material Icons などが有名です。

使い方は結合と同じです。土台のフォントの後にアイコン フォントを `MergeMode` で足します。

```cpp
#include "IconsFontAwesome6.h"  // IconFontCppHeaders が作る、ICON_FA_... のマクロの定義

ImGuiIO& io = ImGui::GetIO();
io.Fonts->AddFontFromFileTTF("assets/fonts/NotoSansJP-Regular.ttf");  // 土台のフォント

ImFontConfig icons;
icons.MergeMode = true;             // 土台に足す
icons.GlyphMinAdvanceX = 18.0f;     // アイコンの最小の送り幅。揃えると並べたとき整う（ピクセル）
io.Fonts->AddFontFromFileTTF("assets/fonts/fa-solid-900.ttf", 18.0f, &icons);
```

アイコンの文字コードは IconFontCppHeaders（GitHub の juliettef/IconFontCppHeaders）が作るヘッダーに、`ICON_FA_FLOPPY_DISK` のようなマクロとして書かれています。マクロは UTF-8 の文字列なので、そのまま普通の文字列に連結できます。

```cpp
if (ImGui::Button(ICON_FA_FLOPPY_DISK " 保存")) {   // アイコン + 空白 + 日本語を、1 つの文字列に連結
  Save();
}
ImGui::Text(ICON_FA_TRASH " 削除");
```

`GlyphMinAdvanceX` を使うときはフォントの大きさも一緒に渡すと意図どおりになると FONTS.md は書いています。アイコンを選ぶ範囲を絞りたいときは旧版の `GlyphRanges`（Font Awesome なら `0xf000` 付近の私用領域）を使います。

アイコンが四角（豆腐）や空白で出るときは、次の点を確かめます。土台のフォントより後に読み込んでいるか。`MergeMode` が立っているか。使っているヘッダーの版とフォントの版（Font Awesome 5 と 6 でコードが違う）が合っているか。

### 色付きのグリフと絵文字

絵文字のようなカラーのグリフは FreeType のレンダラー（`imgui_freetype`）と FreeType 2.10 以上、そして `FontLoaderFlags` に `ImGuiFreeTypeLoaderFlags_LoadColor`（1.92.0 より前の名前は `ImGuiFreeTypeBuilderFlags_LoadColor` を立てると表示できます。0xFFFF より大きい文字コードを扱うには、`imconfig.h` で `IMGUI_USE_WCHAR32` を定義します。肌の色の修飾子など一部の種類のカラー フォントには対応していません。

### 自作のアイコン（カスタム矩形）

アイコンを画像で用意しフォントの文字として使いたい場合のためにアトラスに矩形を確保する関数があります。1.92 以降は自前の `ImFontLoader` を作るのが推奨です。旧版では `AddCustomRect()` で矩形を確保し、`GetCustomRect()` で位置と UV を調べて自分でピクセルを書き込み `AddCustomRectFontGlyph()` で文字に割り当てていました。これらは beta の API で、1.92 では `AddCustomRectFontGlyph()` が obsolete になっています。`GetCustomRect()` の結果はテクスチャが変わるたびに変わるので、保存してはいけません。

## メモリからフォントを読み込む {#memory}

フォントのファイルを別に置きたくないときは、ファイルを C の配列としてソースに埋め込めます。公式の `misc/fonts/binary_to_compressed_c.cpp` というツールがフォントを圧縮した配列に変換します。

```cpp
// binary_to_compressed_c で作った、圧縮済みの配列（NotoSansJP_compressed_data など）をインクルードしている前提
extern const unsigned int NotoSansJP_compressed_size;
extern const unsigned int NotoSansJP_compressed_data[];

io.Fonts->AddFontFromMemoryCompressedTTF(
    NotoSansJP_compressed_data,         // 圧縮された TTF のバイト列
    (int)NotoSansJP_compressed_size);   // そのバイト数
```

`AddFontFromMemoryCompressedTTF()` が圧縮バイナリ用、`AddFontFromMemoryCompressedBase85TTF()` が base85 でテキスト化した配列用です。base85 版はソースが小さくなりますが、実行ファイルのバイナリは約 20% 大きくなります。どちらも、データの持ち主は呼び出し側です。

圧縮していない生のメモリには `AddFontFromMemoryTTF()` を使います。こちらは既定でアトラスが持ち主になります（`FontDataOwnedByAtlas`）。自分で持ち続けるなら `false` にしてください。データは `atlas->RemoveFont()` か終了時まで有効でなければなりません。

日本語フォントは数 MB あります。ソースに埋め込むとコンパイルが遅くなるので、ゲームでは普通に同梱ファイルとして読み込むほうが扱いやすいです。

## アトラスの大きさとメモリ {#atlas}

アトラスは 1 枚のテクスチャです。GPU に置かれ ImGui の描画のたびに読まれます。1.92 以降は使われた文字が増えるとテクスチャが自動で大きくなります。

大きさの範囲は `ImFontAtlas` のメンバーで決まります。`TexMinWidth` / `TexMinHeight`（既定 512 / 128）が初期の大きさ `TexMaxWidth` / `TexMaxHeight`（既定 8192）が上限です。`TexGlyphPadding`（既定 1）はグリフ同士の間隔です。バイリニア補間のにじみを防ぐための余白です。最初から大きなテクスチャを確保したい場合は、`TexMinWidth` / `TexMinHeight` を大きくすると途中で何度も拡大して作り直す手間を避けられます。

アトラスのアップロードに失敗すると、画面に白い四角が並びます。旧版では次の対策がありました。`OversampleH` を減らす。`ImFontGlyphRangesBuilder` で必要な文字だけの範囲を作る。`ImFontAtlasFlags_NoPowerOfTwoHeight` を立てる。1.92 以降はバックエンドが上限（`Renderer_TextureMaxWidth` / `Height`）を報告し、アトラスはその範囲で大きくなります。

メモリの目安を概算してみます（実測ではなく、掛け算だけの見積もりです）。サイズ 20 ピクセルの日本語フォントで、1 文字が約 20 × 20 ピクセルとします。1 ピクセルが 1 バイト（Alpha8）なら 1 文字が約 400 バイトです。常用漢字を中心に 3000 字を全部焼き付けると、約 1.2 MB。RGBA32 のアトラスなら 4 倍の約 4.8 MB です。サイズを 2 種類使えばそれぞれ別に焼かれるので倍になります。実際に使った文字だけが入る動的フォントは、これよりずっと小さく済みます。

不要になったフォントのデータは `atlas->RemoveFont(font)` で外せます。`CompactCache()` は使われていないデータを整理して縮めます。`ClearFonts()` は全フォントを消します。1.92 以降はフレームの途中でも呼べます。`Clear()` はフォントとテクスチャの両方を消すので、フレームの途中では呼べません。

## FreeType で文字をきれいにする {#freetype}

標準のレンダラーは `stb_truetype` です。小さな文字では線が細くてにじんで見えることがあります。公式の `misc/freetype/imgui_freetype.cpp` を組み込むと FreeType が文字を描きます。FONTS.md は「FreeType のオートヒンティングは、特に小さな解像度で小さな文字の読みやすさを大きく改善する」と書いています。また stb_truetype で必要だった、オーバーサンプリング（`OversampleH`）が FreeType では不要で、たいてい結果も良いとも書いています。

使い方は 2 つです。`imgui_freetype.cpp` をビルドに加えて `imconfig.h`（かビルドの設定）に `IMGUI_ENABLE_FREETYPE` を定義すると、自動で FreeType が既定のローダーになります。これは `io.Fonts->SetFontLoader(ImGuiFreeType::GetFontLoader())` を呼ぶのと同じ意味です（`imgui_freetype.h` の冒頭のコメント）。実行中に切り替えたいときはその関数を自分で呼びます。

```cpp
// imconfig.h
#define IMGUI_ENABLE_FREETYPE   // imgui_freetype.cpp を使う（FreeType ライブラリのリンクも必要）
```

```cpp
#include "misc/freetype/imgui_freetype.h"

// 実行中にローダーを切り替える（`IMGUI_ENABLE_FREETYPE` を定義せずに、コードで選びたいとき）
io.Fonts->SetFontLoader(ImGuiFreeType::GetFontLoader());     // FreeType にする
```

FreeType の入手と設定（vcpkg での入れ方、`imconfig.h` のマクロ）は [imconfig.h の設定マクロ](config.md)で説明しています。FONTS.md には「正しい sRGB ブレンドが品質に影響する」という注意があります。色が暗く見えたり明るく見えたりする場合は、レンダーターゲットの sRGB の扱いを見直してください。

### FreeType のフラグ（ImGuiFreeTypeLoaderFlags_） {#freetype-flags}

FreeType 用のフラグは `imgui_freetype.h` の `ImGuiFreeTypeLoaderFlags_` です。1.92.0（2025 年 6 月）で、`ImGuiFreeTypeBuilderFlags_` から改名されました（古い名前は `IMGUI_DISABLE_OBSOLETE_FUNCTIONS` を定義しない限り使えます。FONTS.md の文章には旧名が残っています）。渡し方は 2 つあります。`ImFontAtlas::FontLoaderFlags` はアトラスの**全フォント共通**、`ImFontConfig::FontLoaderFlags` は**そのフォントだけ**です。値はどちらも 0 が既定で**ローダーの実装ごとに意味が決まる**値なので、stb_truetype に FreeType のフラグを渡しても何も起きません。

```cpp
ImFontConfig cfg;
cfg.FontLoaderFlags |= ImGuiFreeTypeLoaderFlags_LightHinting;    // このフォントだけ、軽いヒンティングにする
io.Fonts->AddFontFromFileTTF("C:/Windows/Fonts/meiryo.ttc", 0.0f, &cfg);
```

ヘッダーの説明ではヒンティングは見た目と文字の大きさの両方に強く影響します。既定ではヒンティングは有効で、**フォントが持つ元のヒンターが、オートヒンターより優先**されます。

- `NoHinting`: ヒンティングを切ります。文字がぼやけますが stb_truetype の見た目に近づきます。
- `NoAutoHint`: オートヒンターを使いません。
- `ForceAutoHint`: フォント自身のヒンターよりオートヒンターを優先します。
- `LightHinting`: 軽いヒンティングです。ヘッダーによると文字は少しぼやけますが、元の形に近く Microsoft のラスタライザーの見た目に近くなります。グリフを**縦方向（Y 軸）だけ**ピクセルの格子に合わせる方式で、ClearType や Adobe のレンダラーと同じ考え方です。横方向は合わせないので横書きの文字の間隔が保たれます。
- `MonoHinting`: 強いヒンティングで、**白黒（モノクロ）の出力にだけ**使います。
- `Monochrome`: アンチエイリアスを切ります。`MonoHinting` と組み合わせると最も良い結果になります（ヘッダーのコメント）。
- `Bold`: 太字のフォントがなくても、FreeType の変換で**擬似的に太く**します。
- `Oblique`: 斜体のフォントがなくても、文字を**斜めに傾けて**斜体の代わりにします。
- `LoadColor`: 色付きの層でできたグリフ（カラー絵文字）を読み込みます。FreeType 2.10 以上が必要です。
- `Bitmap`: フォントの中のビットマップのグリフを使います。`imgui_freetype.cpp` の実装ではこのフラグがないときビットマップのグリフは読み込まれません（`FT_LOAD_NO_BITMAP`）。

`Bold` と `Oblique` は実際のフォントの太字や斜体ではなく、FreeType の変形を当てているだけです。字形の質は本物の太字や斜体のフォントより落ちます。

### そのほかの関数 {#freetype-functions}

- `ImGuiFreeType::SetAllocatorFunctions(alloc_func, free_func, user_data = nullptr)`: FreeType のメモリ確保を別のヒープに向けます。FreeType は大量にメモリを確保するので、ImGui の `IM_ALLOC` と `IM_FREE`（既定の確保先）とは別の領域に分けたいときに使います。
- `ImGuiFreeType::DebugEditFontLoaderFlags(ImGuiFreeTypeLoaderFlags* p_flags)`: フラグをチェックボックスで編集する UI を出します。`ImFontAtlas::FontLoaderFlags`（共通）か `ImFontConfig::FontLoaderFlags`（1 つのフォント）を渡して、見た目を実際に見ながら決められます。変更があれば `true` を返します。
- `ImGuiFreeType::GetFontLoader()`: ローダーを返します。上の `SetFontLoader` に渡します。ホットリロードなどで静的なデータが壊れる環境では、自分の `ImFontLoader` へ深いコピーを取って使うようヘッダーは書いています。

### SVG フォント {#freetype-svg}

OpenType の SVG フォント（絵文字など）は、別のライブラリを足すと使えます。`IMGUI_ENABLE_FREETYPE_PLUTOSVG`（plutosvg）か `IMGUI_ENABLE_FREETYPE_LUNASVG`（lunasvg）を定義します。どちらのライブラリも ImGui には同梱されていないので、自分で入れます（`imgui_freetype.h`）。

## 旧版（〜1.91）の書き方 {#legacy}

古いバージョンの ImGui を使っている、あるいは古い記事やコードを読むときのために 1.92 より前のやり方を残します。1.92 以降でも一部は後方互換のために動きますが、新しく書くときは使いません。

旧版では文字の範囲を明示的に指定する必要がありました。

```cpp
ImGuiIO& io = ImGui::GetIO();

// 旧版: 大きさ（ピクセル）と、日本語の文字範囲を渡す
io.Fonts->AddFontFromFileTTF(
    "C:/Windows/Fonts/meiryo.ttc",
    18.0f,                                    // この大きさでアトラスに焼かれる（後からは変えられない）
    nullptr,                                  // ImFontConfig。nullptr なら既定
    io.Fonts->GetGlyphRangesJapanese());      // ひらがな・カタカナ・常用漢字など約 2500 字
```

文字範囲を返す関数は `GetGlyphRangesDefault()`（基本のラテン文字と拡張ラテン）、`GetGlyphRangesJapanese()`、`GetGlyphRangesChineseSimplifiedCommon()`、`GetGlyphRangesChineseFull()`、`GetGlyphRangesKorean()`、`GetGlyphRangesCyrillic()`、`GetGlyphRangesGreek()`、`GetGlyphRangesThai()`、`GetGlyphRangesVietnamese()` です。1.92 ではすべて obsolete になりました。

`GetGlyphRangesJapanese()` は日常的な漢字しか含みません。人名や地名の珍しい漢字（髙、﨑など）が `?` になるときは `ImFontGlyphRangesBuilder` で自分で範囲を作りました。

```cpp
ImFontGlyphRangesBuilder builder;
builder.AddRanges(io.Fonts->GetGlyphRangesJapanese());  // まず標準の日本語の範囲を入れる
builder.AddText("髙﨑");                                  // 足りない文字を UTF-8 の文字列で追加する
builder.AddChar(0x2605);                                 // 1 文字だけ文字コードで足す（★）
static ImVector<ImWchar> ranges;                         // static: 範囲配列は、アトラスの構築が終わるまで生きている必要がある
builder.BuildRanges(&ranges);                            // 圧縮した範囲のリストにする

io.Fonts->AddFontFromFileTTF("font.ttf", 18.0f, nullptr, ranges.Data);
```

範囲の配列は `Build()`、`GetTexDataAsAlpha8()`、`GetTexDataAsRGBA32()` のどれかでアトラスが構築されるまで、メモリに残しておく必要があります。ローカル変数にすると構築のときには消えていて、文字が化けるか落ちます。

旧版のアトラスは `NewFrame()` までに 1 回だけ構築されました。実行中にフォントを追加するには `io.Fonts->Clear()` の後に作り直し、バックエンドのデバイス オブジェクトを作り直す手間がありました。大きさごとに別のフォントとして読み込むため、見出し用に別のサイズが要るならもう 1 つ読み込みました。

## ImFont と ImFontAtlas の主な関数

`ImFontAtlas` の主な関数は次のとおりです。ほとんどは前の節で使い方を説明しました。

- `AddFont(cfg)` は `ImFontConfig` から追加します。
- `AddFontDefault` / `AddFontDefaultVector` / `AddFontDefaultBitmap` は埋め込みのフォントです。
- `AddFontFromFileTTF` / `AddFontFromMemoryTTF` / `AddFontFromMemoryCompressedTTF` / `AddFontFromMemoryCompressedBase85TTF` は読み込みです。
- `RemoveFont` / `CompactCache` / `Clear` / `ClearFonts` は後始末です。
- `SetFontLoader` はローダー（stb_truetype か FreeType）の切り替えです。

`ImFont` からは `IsGlyphInFont(c)`（その文字を持っているか）、`IsLoaded()`、`GetDebugName()`、`GetFontBaked(size, density)`（そのサイズの焼き付け済みデータ。ポインターはそのフレームの間だけ有効）、`CalcTextSizeA(...)`、`CalcWordWrapPosition(...)` などが呼べます。`FallbackChar`（既定は U+FFFD か `?`）は字形がない文字の代わりに出る文字で、`AddRemapCodepoint(from, to)` で文字コードを別の文字に置き換えることもできます。

テキストの大きさを測るだけなら `ImGui::CalcTextSize("文字列")` が簡単です。レイアウトで「右寄せ」「ボタンの幅を文字に合わせる」といった用途に使います（[レイアウトとウィンドウ](layout.md)）。

## 同梱されているフォントとライセンス

`misc/fonts/` にはいくつかのフォントが入っています。FONTS.md の説明では今ではほとんど必要のないファイルです。参考のためにライセンスを書いておきます。

- ProggyClean・ProggyTiny は、Tristan Grimmer による MIT です。ProggyForever は Disco Hello と Tristan Grimmer による MIT です。
- Roboto-Medium は Christian Robertson による Apache 2.0 です。DroidSans は Steve Matteson による Apache 2.0 です。
- Cousine-Regular は、Steve Matteson（Google がデジタル化）による SIL OFL 1.1 です。Karla-Regular は Jonathan Pinhorn による SIL OFL 1.1 です。

ゲームに同梱するフォントは必ずライセンス文書の表示や再配布の条件を確認してください。FONTS.md が挙げているフォントの入手先は、アイコン用が IconFontCppHeaders・FontAwesome・OpenFontIcons・Google Material Icons・Kenney・IcoMoon、通常のフォントが Google Noto・Open Sans・M+（日本語）、等幅が Proggy・Sweet16・Noto Mono・Inconsolata・Source Code Pro などです。日本語なら Noto Sans JP や M+ が、再配布しやすく選びやすい候補です。

## デバッグの道具

フォントの調子が悪いときは Metrics / Debugger（`ImGui::ShowMetricsWindow()`）の Fonts を開くと、読み込まれているフォントとアトラスの絵を見られます。Style Editor の Fonts タブにも同じものがあります。同じ画面の Tools には「UTF-8 Encoding Viewer」があります。これは文字列がどのバイト列になっているかを見る道具で、コンパイラーが正しい文字コードで解釈したかまでは検証しません。使い方は [ゲームでのデバッグ画面](debug-ui.md)も参照してください。

## 参考資料

- Dear ImGui `docs/FONTS.md`（https://github.com/ocornut/imgui/blob/master/docs/FONTS.md）。このページの骨格はこれです。全体を読みました。
- Dear ImGui `imgui.h`（`ImFontConfig`、`ImFontAtlas`、`ImFont`、`ImGuiStyle` の節）。メンバーと既定値はここのコメントによります。版は 1.93.2 WIP でした。
- `misc/freetype/imgui_freetype.h` の全文と `imgui_freetype.cpp` のフラグを FreeType の読み込みに変換する部分を読みました。
- 読んでいないもの: `ImFontLoader` の自作の手順、`docs/CHANGELOG.txt` の 1.92 の節、`misc/freetype/README.md`。
- このページのコードは**コンパイルして確かめていません**。1.92 以降の API（サイズ引数の省略、`PushFont(nullptr, size)`）は `imgui.h` の宣言と FONTS.md に従っています。

## よくあるミス

??? failure "日本語が `?` のまま"
    日本語の字形を持つフォントを読み込んでいません。`AddFontFromFileTTF` を呼ぶ前に最初の `NewFrame()` を呼んでいないかを確かめます。パスの間違いならアサートで止まるはずです。旧版では `GetGlyphRangesJapanese()` を渡していないことも原因になります。

??? failure "フォントが見つからずアサートで落ちる"
    相対パスは実行ファイルの場所ではなく**カレントディレクトリ**から探されます。Visual Studio からの実行とエクスプローラーからの実行で、結果が変わります。絶対パスで試すか実行ファイルの位置からパスを組み立てます。バックスラッシュは `\\` か `/` を使います。

??? failure "拡大するとぼやける"
    旧版で `io.FontGlobalScale` を使っていると、アトラスの絵を引き伸ばすのでぼやけます。1.92 以降は `style.FontScaleMain` / `FontScaleDpi` か `PushFont(nullptr, size)` を使えば、拡大後の大きさで焼き直されるので、ぼやけません。

??? failure "漢字の一部だけ `?` になる"
    フォントがその字を持っていません。游ゴシックやメイリオにない字はフォールバックで `?` になります。字を持つフォントを後ろに結合（`MergeMode`）してください。旧版なら `ImFontGlyphRangesBuilder::AddText` で範囲に足すのも必要です。

??? failure "アイコンが豆腐や空白になる"
    アイコン フォントを土台より前に読み込んでいるか `MergeMode` を立てていないか、ヘッダーの版（Font Awesome 5 / 6）とフォントの版が違っています。

??? failure "画面に白い四角が並ぶ"
    アトラスのアップロードが失敗しています。バックエンドが `RendererHasTextures` に対応していない古いものだと動的フォントが動かない場合があります。旧版ではオーバーサンプルを減らす文字範囲を絞るが対処です。

??? failure "`PushFont` を呼んで、Pop し忘れてアサートする"
    `PushFont` と `PopFont` の数が合っていません。`Begin` / `End` と同じでフレームの終わりまでに数がそろっていないとアサートします。

??? failure "同梱したフォントが他の PC で表示されない・配布できない"
    OS のフォントを実行ファイルのコピーとして配ってはいけません。ゲームにフォントを同梱するなら OFL のフォント（Noto Sans JP など）を選び、ライセンス表記を添えます。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 日本語が `?` なのは、埋め込みのフォント（ProggyClean / ProggyForever）に日本語の字形がないから
    - [x] `io.Fonts->AddFontFromFileTTF("パス")` で日本語フォントを読み込む。1.92 以降は文字範囲もサイズも省略できる
    - [x] 大きさは `FontSizeBase`、`FontScaleMain`、`FontScaleDpi` の積。場所ごとの変更は `PushFont(nullptr, size)`
    - [x] 結合は `MergeMode`。土台のフォントを先に読み込み前にあるフォントの字形が優先される
    - [x] アイコンは `ICON_FA_...` のマクロ。`MergeMode` と `GlyphMinAdvanceX` で土台に足す
    - [x] ゲームに同梱するフォントは、ライセンスを確かめる。パスはカレントディレクトリに注意
    - [x] 旧版（〜1.91）は `GetGlyphRangesJapanese()` とサイズごとのフォントが要る

## 関連ページ

- [Dear ImGui](index.md)
- [スタイルとテーマ](style.md)
- [ウィジェット一覧](widgets.md)
- [バックエンドと例](backends.md)
- [imconfig.h の設定マクロ](config.md)
- [FAQ（つまずきの解決）](faq.md)
- [文字コードの基礎](../../encoding/unicode-basics.md)
- [Windows API と文字コード](../../encoding/windows-api.md)
