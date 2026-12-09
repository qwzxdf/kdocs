---
title: レイアウトとウィンドウ
tags:
  - 外部ライブラリ
  - GUI
---

# ImGui のレイアウトとウィンドウ

ImGui には「ボタンを (100, 50) に置く」という絶対位置の指定がほとんど要りません。部品を呼んだ順に上から下へ積まれていきます。その代わりに**カーソル**という見えない位置が内部にあり部品を 1 つ置くたびに、カーソルが下へ動きます。レイアウトとはこのカーソルをどう動かすかという話です。`SameLine()` はカーソルを右に戻し `Indent()` は左端をずらし、`BeginGroup()` は複数の部品を 1 つの塊として扱います。

このページはウィンドウの作り方（`Begin` / `End`、位置と大きさフラグ）、カーソルと並べ方、幅の指定、子ウィンドウとスクロール、タブ、メニュー バー、ID スタック、ホバーとフォーカスの調べ方を `imgui.h` に沿って説明します。基準は **Dear ImGui 1.92 以降**（`imgui.h` の版は 1.93.2 WIP）です。ウィジェットそのものは [ウィジェット一覧](widgets.md)にあります。

!!! tip "ポイント"
    `Begin()` と `BeginChild()` は返り値が `false`（折りたたまれている、見えない）でも必ず `End()` / `EndChild()` を呼びます。`BeginTabBar`・`BeginTable`・`BeginPopup` などは逆で `true` のときだけ `End` 系を呼びます。位置と大きさは `SetNextWindowPos` / `SetNextWindowSize` を `Begin` の直前に呼んで指定し、`ImGuiCond_FirstUseEver` を付けるとユーザーの変更が `.ini` に残ります。

!!! info "このページを読む前に"
    - [Dear ImGui](index.md)（このセクション全体の地図と読む順番）
    - [Dear ImGui の導入（Visual Studio）](install.md)（ImGui の入れ方）
    - [仕組みと最小のコード](basics.md)（1 フレームの流れ）

## ウィンドウ：Begin と End {#window}

ImGui の部品は必ずウィンドウの中に置きます。ウィンドウは名前（タイトル）で区別されます。

```cpp
ImGui::Begin("デバッグ");                    // 名前が ID になる。同じ名前なら同じウィンドウ（なければ作られる）
ImGui::Text("ここに部品を並べる");
ImGui::End();                                // Begin の戻り値に関係なく、必ず呼ぶ
```

`Begin(name, p_open, flags)` はウィンドウをスタックに積み以降の部品をそこに追加します。`End()` が降ろします。`p_open` に `bool*` を渡すとタイトル バーに閉じるボタン（×）が付き押されたときに `*p_open` が `false` になります。`false` になった後にウィンドウを出すかどうかは、呼び出し側の `if` で決めます。ImGui が勝手に消すわけではありません。

```cpp
static bool show_window = true;               // ウィンドウを出すかどうか。×ボタンで false になる
if (show_window) {
  if (ImGui::Begin("設定", &show_window)) {   // 戻り値 true: 中身を作る必要がある
    ImGui::Text("中身");
  }
  ImGui::End();                               // false のときも End は呼ぶ
}
```

戻り値が `false` なのはウィンドウが折りたたまれているか完全にクリップされて見えないときです。そのとき、中身を作る処理を省くと無駄な計算を減らせます。それでも `End()` は必要です。

同じ名前の `Begin` / `End` を同じフレームの中で何度も呼ぶと同じウィンドウに部品を追加できます。ただし、フラグと `p_open` は最初の `Begin` の分だけが有効です。別の場所のコードが同じデバッグ ウィンドウに項目を足したいときに使えます。

### 位置と大きさ

位置と大きさは `Begin` の**直前**に `SetNextWindow...` を呼んで決めます。`imgui.h` のコメントも `SetWindowPos` のような現在のウィンドウを触る関数よりこの形を推奨しています。

```cpp
ImGui::SetNextWindowPos(ImVec2(20, 20), ImGuiCond_FirstUseEver);    // 位置 (ピクセル): 初回だけ
ImGui::SetNextWindowSize(ImVec2(320, 400), ImGuiCond_FirstUseEver); // 大きさ: 初回だけ。あとはユーザーが変えられる
ImGui::Begin("インスペクター");
```

`SetNextWindowPos(pos, cond, pivot)` の `pivot` は `pos` がウィンドウのどこを指すかです。`ImVec2(0.5f, 0.5f)` なら `pos` がウィンドウの中心になります。画面の中央に出したいときは `GetMainViewport()->GetCenter()` と `pivot (0.5, 0.5)` を組み合わせます。

`SetNextWindowSize(size, cond)` は 0 を指定した軸を内容に合わせて自動で決めます。`ImVec2(0, 0)` なら縦横とも内容に合わせます。

`SetNextWindowSizeConstraints(size_min, size_max, callback, data)` は大きさの下限と上限です。最大値に `FLT_MAX` を使うとその軸は制限しません。コールバックを渡すと縦横比を固定する、のような独自の制限もできます。`SetNextWindowContentSize(size)` はスクロールできる内容の大きさを固定します。装飾と余白は含みません。`SetNextWindowCollapsed(bool, cond)` は折りたたみの状態、`SetNextWindowFocus()` はフォーカスして最前面に出す指示です。`SetNextWindowScroll(scroll)` はスクロール位置で負の値を入れた軸は変えません。`SetNextWindowBgAlpha(alpha)` は背景のアルファだけをこのウィンドウに限って変えます。

### 条件：ImGuiCond {#cond}

`SetNext...` には `ImGuiCond` という条件を渡せます。「いつその値を適用するか」を指定します。値を組み合わせず 1 つだけ選びます。

`ImGuiCond_Always`（0 と同じ）は毎回適用します。ユーザーが動かしても毎フレーム元に戻ります。`ImGuiCond_Once` はプログラムの実行中に 1 回だけです。`ImGuiCond_FirstUseEver` は `.ini` に保存された設定がないときだけです。つまり、初めて起動したときの既定の位置と大きさを決めるのに向いています。ユーザーが変えた位置と大きさは `imgui.ini` に残り次の起動でも保たれます。`ImGuiCond_Appearing` はウィンドウが隠れた後に再び現れたときまたは初めて現れたときです。

何も指定しない（0）と `Always` と同じ扱いになります。ウィンドウがユーザーに動かせない、勝手に元の位置へ戻るという症状の原因は、ほとんどこれです。

## ウィンドウのフラグ：ImGuiWindowFlags {#flags}

`Begin` の第 3 引数に `ImGuiWindowFlags_` を `|` でつないで渡します。`imgui.h` にある値を役割ごとに説明します。

**見た目の装飾。** `NoTitleBar` はタイトル バーを消します。`NoCollapse` はダブルクリックでの折りたたみを禁止します。`NoBackground` は背景を描きません。`NoScrollbar` はスクロールバーを出しません（マウス ホイールではスクロールできます）。`NoScrollWithMouse` はホイールでのスクロールを禁止します。`AlwaysVerticalScrollbar` と `AlwaysHorizontalScrollbar` はスクロールバーを常に出します。`HorizontalScrollbar` は横スクロール バーを許可します（既定は出ません）。`MenuBar` はメニュー バーを付けます。`UnsavedDocument` はタイトルの横に未保存の印を出します。

**操作の禁止。** `NoResize` は大きさの変更を禁止します。`NoMove` は移動を禁止します。`NoMouseInputs` はマウスの入力を完全に無視し、下のウィンドウに通します。`NoNavInputs` はキーボードとゲームパッドの操作の入力を無視します。`NoNavFocus` はナビゲーションでフォーカスを受けません。

**表示の振る舞い。** `AlwaysAutoResize` は毎フレーム内容に合わせて、大きさを自動で決めます。`NoSavedSettings` は位置や大きさを `.ini` に保存しません。`NoFocusOnAppearing` は現れたときにフォーカスを奪いません。`NoBringToFrontOnFocus` はフォーカスされても最前面に出しません。

**まとめて指定するもの。** `NoNav` は `NoNavInputs | NoNavFocus` です。`NoDecoration` は `NoTitleBar | NoResize | NoScrollbar | NoCollapse` です。`NoInputs` は `NoMouseInputs | NoNavInputs | NoNavFocus` です。

内部用の `ChildWindow`・`Tooltip`・`Popup`・`Modal`・`ChildMenu` は自分で指定しません。

### 固定のオーバーレイ（FPS 表示など） {#overlay}

画面の隅に枠なしで FPS などを出すよくある形です。

```cpp
const float kPad = 10.0f;                                         // 画面の端からの余白（ピクセル）
ImGuiViewport* viewport = ImGui::GetMainViewport();               // メインの画面（ビューポート）
ImVec2 pos(viewport->WorkPos.x + viewport->WorkSize.x - kPad,     // 右端から kPad 手前
           viewport->WorkPos.y + kPad);                           // 上端から kPad
ImGui::SetNextWindowPos(pos, ImGuiCond_Always, ImVec2(1.0f, 0.0f)); // pivot (1, 0): ウィンドウの右上角が pos になる
ImGui::SetNextWindowBgAlpha(0.35f);                               // 背景を半透明に（ゲーム画面が透ける）

ImGuiWindowFlags flags = ImGuiWindowFlags_NoDecoration |          // タイトル バー・リサイズ・スクロールバーなし
                         ImGuiWindowFlags_AlwaysAutoResize |      // 内容の大きさに合わせる
                         ImGuiWindowFlags_NoSavedSettings |       // 位置を .ini に保存しない（毎回計算するので不要）
                         ImGuiWindowFlags_NoFocusOnAppearing |    // 出たときにフォーカスを奪わない
                         ImGuiWindowFlags_NoNav |                 // キー操作の対象にしない
                         ImGuiWindowFlags_NoMove;                 // 動かせない
if (ImGui::Begin("##overlay", nullptr, flags)) {                  // 名前の ## 以降は表示されない
  ImGui::Text("FPS: %.1f", ImGui::GetIO().Framerate);             // io.Framerate は移動平均の FPS
}
ImGui::End();
```

`WorkPos` と `WorkSize` はメイン メニュー バーなどを除いた、使える領域です。`Pos` と `Size` を使うとメニュー バーの下に隠れます。FPS を出すだけなら `NoInputs`（マウスを下に通す）を足すとゲームの操作を邪魔しません。

## カーソルと並べ方 {#cursor}

部品を呼ぶたびにカーソルは下へ進みます。次の関数で動きを変えます。

`SameLine(offset_from_start_x, spacing)` は次の部品を直前の部品の右（同じ行）に置きます。引数なしなら `style.ItemSpacing.x` だけ空けます。`offset_from_start_x` に値を入れるとウィンドウの左端からの絶対位置に置くので、列を揃えるのに使えます。`spacing` に負の値（既定の -1）を使うと既定の間隔です。`NewLine()` は `SameLine()` を打ち消し改行します。`Spacing()` は縦に少し空けます。`Dummy(size)` は見えない場所を確保します。クリックも受けません。`Separator()` は横線を引きます（メニュー バーの中や横並びの中では縦線になります）。

```cpp
ImGui::Button("保存");
ImGui::SameLine();                 // 次の部品を、同じ行の右に置く
ImGui::Button("読み込み");
ImGui::SameLine(0.0f, 24.0f);      // offset 0 は「直前の部品の右」、spacing 24 は、間隔を 24 ピクセルにする
ImGui::Button("終了");
```

`Indent(w)` と `Unindent(w)` は左端をずらします。0 を渡すと `style.IndentSpacing` の値を使います。ツリー ノードは内部でこれを使っています。

### グループ：BeginGroup / EndGroup

`BeginGroup()` と `EndGroup()` は複数の部品を 1 つの部品のように扱います。グループ全体に対して `SameLine` が効き `IsItemHovered()` などの項目の関数もグループ全体を対象にできます。

```cpp
ImGui::BeginGroup();            // 左の塊
ImGui::Text("左");
ImGui::Button("A");
ImGui::EndGroup();              // ここまでが 1 つの項目
ImGui::SameLine();              // 塊の右に、次の塊を置く
ImGui::BeginGroup();            // 右の塊
ImGui::Text("右");
ImGui::Button("B");
ImGui::EndGroup();
```

`BeginGroup` を使わずに 2 段組みをしようとすると、`SameLine` が最後の 1 つの部品にしか効かずうまくいきません。縦に積んだ複数の部品を横に並べたいときは、グループ、`BeginChild`、または表（`BeginTable`）を使います。

### 文字の位置合わせ

文字はフレームの余白（`FramePadding`）を持たないため、ボタンの横に `Text` を置くと文字が少し上にずれます。`AlignTextToFramePadding()` を `Text` の前に呼ぶとフレーム付きの部品と同じ基準線に揃います。

```cpp
ImGui::AlignTextToFramePadding();   // 次の Text を、ボタンの文字の高さに揃える
ImGui::Text("名前:");
ImGui::SameLine();
ImGui::Button("変更");
```

`GetTextLineHeight()` はフォントの大きさとほぼ同じ高さで `GetTextLineHeightWithSpacing()` は、それに行間（`ItemSpacing.y`）を足した値です。`GetFrameHeight()` はフレーム付きの部品の高さ（フォントの大きさ + `FramePadding.y * 2`）で `GetFrameHeightWithSpacing()` は、間隔を足した値です。

### 幅の指定 {#width}

`SetNextItemWidth(w)` は次の 1 つの部品の幅を決めます。`PushItemWidth(w)` と `PopItemWidth()` はその間にある部品の幅です。`CalcItemWidth()` は今の設定で部品が持つ幅を返します。値の意味は次のとおりです。正の値はピクセル、0 は既定（ウィンドウの幅の約 65%）、負の値は右端から `-w` だけ手前までです。`-FLT_MIN` なら右端いっぱいに広げます。

```cpp
ImGui::SetNextItemWidth(-FLT_MIN);     // 次の入力欄を、右端いっぱいに広げる
ImGui::InputText("##name", &name);     // ラベルは非表示（## で ID だけ）なので、幅を全部使える
```

ラベル付きの部品（`SliderFloat("速さ", ...)` など）は幅を決めた後にラベルが右に付きます。右端まで広げるとラベルがはみ出すので、`-FLT_MIN` ではなくラベルの分を引いた値を渡します。

### テキストの折り返し

`PushTextWrapPos(x)` と `PopTextWrapPos()` は文字を折り返す位置を決めます。0.0 はウィンドウの右端で折り返します。負の値は折り返しなしです。正の値はウィンドウの左端からの絶対位置です。`TextWrapped` はこの処理を内部で呼んでいる、簡易版です。

### カーソルの位置を直接触る

`GetCursorScreenPos()` と `SetCursorScreenPos(pos)` は画面の絶対座標でカーソルを扱います。`imgui.h` が推奨する形です。`GetCursorPos()`・`SetCursorPos(local)`・`GetCursorPosX/Y`・`SetCursorPosX/Y`・`GetCursorStartPos()` はウィンドウの内側の座標（スクロール込み）です。`GetContentRegionAvail()` は今の位置からウィンドウの端までの残りの大きさを返します。

右寄せのボタンは残りの幅から、ボタンの幅を引いた位置にカーソルを動かして置きます。

```cpp
float button_w = ImGui::CalcTextSize("閉じる").x + ImGui::GetStyle().FramePadding.x * 2.0f;  // ボタンの幅 = 文字 + 左右の余白
float avail = ImGui::GetContentRegionAvail().x;                                              // 残りの幅
ImGui::SetCursorPosX(ImGui::GetCursorPosX() + avail - button_w);                             // 右端にカーソルを動かす
ImGui::Button("閉じる");
```

`GetContentRegionAvail().x` がボタンの幅より小さいと位置が負の方向にずれます。ウィンドウが極端に狭い場合は `std::max` で 0 に切ります。

`GetWindowPos()` / `GetWindowSize()` / `GetWindowWidth()` / `GetWindowHeight()` はウィンドウ自体の大きさです。`imgui.h` は「滅多に必要ない」としています。

## 子ウィンドウとスクロール {#child}

ウィンドウの中に独立してスクロールする領域を作るのが、子ウィンドウです。ログの表示、リストのサイドバー、プロパティのパネルなど固定の大きさで、中身が溢れる領域に使います。

```cpp
// 高さ 150 ピクセルのログ領域（横は、残り幅いっぱい）
if (ImGui::BeginChild("ログ", ImVec2(0, 150), ImGuiChildFlags_Borders)) {   // 枠線を付ける
  for (const std::string& line : log_lines) {
    ImGui::TextUnformatted(line.c_str());     // 長いログに、Text（書式解釈あり）は重いので TextUnformatted
  }
  if (scroll_to_bottom) {
    ImGui::SetScrollHereY(1.0f);              // 一番下へ（0.0 = 上、0.5 = 中央、1.0 = 下）
  }
}
ImGui::EndChild();                            // BeginChild の戻り値に関係なく、必ず呼ぶ
```

`BeginChild(str_id, size, child_flags, window_flags)` の `size` は軸ごとに意味が違います。0 は親の残りの領域いっぱいです。正の値は固定のピクセル数です。負の値は反対側の端から `-size` だけ手前までです。たとえば `ImVec2(0, -30)` は「縦は下から 30 ピクセル残して、いっぱいに」で下にボタンを並べる領域を残せます。

`ImGuiChildFlags_` には次のものがあります。`Borders` は枠線を付けます（旧版の `bool border = true`）。`AlwaysUseWindowPadding` は枠線がなくても余白を入れます。`ResizeX` と `ResizeY` は右下の取っ手などで、ユーザーが大きさを変えられます。`AutoResizeX` と `AutoResizeY` は内容に合わせて、その軸の大きさを自動で決めます。`AlwaysAutoResize` は常に内容に合わせて決めますが、推奨されません。`FrameStyle` は枠のある部品（入力欄）のような見た目にします。`NavFlattened` はキーボード操作で親と子の間を 1 つの領域のように移動できるようにします。

1.90 で `BeginChild` の `bool border` 引数が `ImGuiChildFlags` に変わりました。旧版のコードの `BeginChild("id", size, true)` は `true` が `ImGuiChildFlags_Borders` に当たります。

### スクロール

`GetScrollX()` / `GetScrollY()` は今のスクロール量です。`GetScrollMaxX()` / `GetScrollMaxY()` は最大のスクロール量です。`SetScrollX(v)` と `SetScrollY(v)` は位置を指定します。`SetScrollHereX/Y(ratio)` は今のカーソルの位置が見える位置までスクロールし `ratio` で、見える範囲のどこに置くかを決めます。0 が端、0.5 が中央、1 が反対の端です。`SetScrollFromPosX/Y(local, ratio)` は指定した位置を見える範囲に収めます。

ログを自動で一番下へ送るには「今、一番下にいるか」を調べてから、新しい行を足したときだけ送ります。ユーザーが上に戻って読んでいる最中に強制的に下へ戻すと使いにくくなります。

```cpp
bool at_bottom = ImGui::GetScrollY() >= ImGui::GetScrollMaxY() - 1.0f;   // 一番下に居るか（誤差 1 ピクセル）
// ... ログの行を描く ...
if (new_line_added && at_bottom) {
  ImGui::SetScrollHereY(1.0f);    // 居たときだけ追従する
}
```

大量の行は全部を描くと重くなります。`ImGuiListClipper` は見えている行だけを描く道具です（[ウィジェット一覧](widgets.md)と[ゲームでのデバッグ画面](debug-ui.md)で扱います）。

## 表（Table）と列 {#table}

行と列で揃えて並べるなら `BeginTable` です。詳しい使い方は [ウィジェット一覧](widgets.md#table)にあります。旧式の `Columns` API は機能が少ないので、使いません。

```cpp
if (ImGui::BeginTable("props", 2, ImGuiTableFlags_SizingStretchProp)) {   // 2 列。幅は、内容に比例して伸びる
  ImGui::TableNextRow();                          // 1 行目
  ImGui::TableNextColumn(); ImGui::TextUnformatted("名前");              // 1 列目
  ImGui::TableNextColumn(); ImGui::TextUnformatted(entity.name.c_str()); // 2 列目
  ImGui::TableNextRow();                          // 2 行目
  ImGui::TableNextColumn(); ImGui::TextUnformatted("HP");
  ImGui::TableNextColumn(); ImGui::DragInt("##hp", &entity.hp);          // ラベルは 1 列目にあるので ## にする
  ImGui::EndTable();                              // BeginTable が true のときだけ呼ぶ
}
```

ラベルと値をそろえるインスペクターに 2 列の表が便利です。

## タブ {#tab}

```cpp
if (ImGui::BeginTabBar("tabs", ImGuiTabBarFlags_Reorderable)) {   // タブをドラッグで並べ替えられる
  if (ImGui::BeginTabItem("基本")) {          // 選択されているタブのときだけ true
    ImGui::Text("基本の設定");
    ImGui::EndTabItem();                      // BeginTabItem が true のときだけ呼ぶ
  }
  if (ImGui::BeginTabItem("物理")) {
    ImGui::Text("物理の設定");
    ImGui::EndTabItem();
  }
  ImGui::EndTabBar();                         // BeginTabBar が true のときだけ呼ぶ
}
```

`ImGuiTabBarFlags_` の値は次のとおりです。`Reorderable` はタブの並べ替えを許可します（新しいタブは末尾に追加されます）。`AutoSelectNewTabs` は新しいタブを自動で選択します。`TabListPopupButton` はタブの一覧を出すポップアップ ボタンです（`imgui.h` のコメントは分かりにくく、使う前に実際の表示で確かめてください）。`NoCloseWithMiddleMouseButton` は中ボタンで閉じるのを禁止します。`NoTabListScrollingButtons` はスクロール ボタンを隠します。`NoTooltip` はタブへのホバーで出るツールチップを消します。`DrawSelectedOverline` は選択中のタブに上線を引きます。

タブが入り切らないときの方針は 3 つから選びます。`FittingPolicyMixed`（既定）はまず縮めそれでも入り切らなければスクロールします。`FittingPolicyShrink` は縮めて収めます。`FittingPolicyScroll` はスクロール ボタンを出します。

`BeginTabItem(label, p_open, flags)` の `p_open` を渡すとタブに閉じるボタンが付きます。`ImGuiTabItemFlags_` は `UnsavedDocument`（タブに点を出す）、`SetSelected`（プログラムで選択する）、`NoCloseWithMiddleMouseButton`、`NoPushId`、`NoTooltip`、`NoReorder`（並べ替え不可）、`Leading` と `Trailing`（左端と右端に固定）、`NoAssumedClosure`（×を押してもすぐに閉じたとみなさない）です。`TabItemButton(label, flags)` は選択できないボタンとして働くタブです（「+」ボタンなど）。

## メニュー バーとステータス バー {#menubar}

画面の上端のメニュー バーは `BeginMainMenuBar` です（[ウィジェット一覧](widgets.md#menu)）。ウィンドウの中のメニュー バーは `ImGuiWindowFlags_MenuBar` を付けて、`BeginMenuBar` を使います。下端のステータス バーはメイン ビューポートに沿った、固定のウィンドウで作ります。

```cpp
ImGuiViewport* viewport = ImGui::GetMainViewport();
// 作業領域の下端にぴったり付ける（高さ 24 ピクセルの帯）
ImGui::SetNextWindowPos(ImVec2(viewport->WorkPos.x, viewport->WorkPos.y + viewport->WorkSize.y - 24));
ImGui::SetNextWindowSize(ImVec2(viewport->WorkSize.x, 24));
ImGuiWindowFlags flags = ImGuiWindowFlags_NoDecoration |           // 装飾なし
                         ImGuiWindowFlags_NoMove |                 // 動かせない
                         ImGuiWindowFlags_NoSavedSettings |        // 保存しない（毎回計算する）
                         ImGuiWindowFlags_NoBringToFrontOnFocus;   // クリックしても、他のウィンドウの上に出てこない
if (ImGui::Begin("##statusbar", nullptr, flags)) {
  ImGui::Text("FPS: %.0f   オブジェクト: %d", ImGui::GetIO().Framerate, object_count);
}
ImGui::End();
```

ドッキングを使うならステータス バーのような固定の帯は、`DockSpaceOverViewport` と競合しないように作る必要があります（[ドッキングとビューポート](docking.md)）。

## ID（ウィンドウと部品） {#id}

部品は名前から作られた ID で区別されます。ID は**ID スタック**で組み立てられます（ウィンドウの名前 → `PushID` の値 → ラベル）。同じ名前のボタンが 2 つあると、同じ ID になり一方しか反応しません。`PushID` / `PopID` でスタックに値を積むと同じラベルでも ID が変わります。

```cpp
for (int i = 0; i < count; ++i) {
  ImGui::PushID(i);                     // i を ID スタックに積む（文字列・ポインター・整数が使える）
  if (ImGui::Button("削除")) {          // ラベルは同じでも、ID は i ごとに別
    Delete(i);
  }
  ImGui::PopID();                       // Push と対にする
}
```

`GetID(...)` は今のスタックの状態での ID を計算します。ID の重なりと `##` / `###` の使い分けは [FAQ](faq.md) にあります。ID の重なりの警告を調べる道具は[ゲームでのデバッグ画面](debug-ui.md)の ID Stack Tool です。

## ホバー・フォーカス・項目の問い合わせ {#query}

直前に出した部品について調べる関数があります。`IsItemHovered(flags)` はマウスが乗っているか `IsItemActive()` は操作中か（ボタンを押している間、スライダーをドラッグしている間）、`IsItemFocused()` はキーボードのフォーカスがあるか `IsItemClicked(button)` は、クリックされたかを返します。`IsItemVisible()` は画面に見えているか `IsItemEdited()` は値が変わったか `IsItemActivated()` と `IsItemDeactivated()` は、操作を始めた瞬間と終えた瞬間、`IsItemDeactivatedAfterEdit()` は編集して終えた瞬間です（ドラッグ後に 1 回だけ処理したい元に戻す操作の記録に使えます）。`GetItemRectMin()` / `GetItemRectMax()` / `GetItemRectSize()` は部品の矩形です。

`IsItemHovered` のフラグ（`ImGuiHoveredFlags_`）は「どの状況でもホバーとみなすか」を決めます。`AllowWhenBlockedByPopup` はポップアップに隠れていても、`AllowWhenBlockedByActiveItem` は別の項目が操作中でも `AllowWhenOverlappedByItem` / `AllowWhenOverlappedByWindow` は、重なっていても `AllowWhenDisabled` は無効な項目でもホバーとみなします。`NoNavOverride` はキーボード操作中でもマウスを調べます。

待ち時間のフラグはツールチップでよく使います。`DelayNone`（既定）はすぐに `true` になります。`DelayShort` は約 0.15 秒（`style.HoverDelayShort`）、`DelayNormal` は約 0.40 秒（`style.HoverDelayNormal`）のあいだ待ってから、`true` になります。`Stationary` はマウスが止まっていることを条件にします。`NoSharedDelay` は待ち時間を項目どうしで共有しません。`ForTooltip` はスタイルの標準のツールチップの条件をまとめたものです。

ウィンドウに対しては `IsWindowFocused(flags)` と `IsWindowHovered(flags)` があります。`ImGuiFocusedFlags_` / `ImGuiHoveredFlags_` の `ChildWindows`（子も含める）、`RootWindow`（根のウィンドウから見る）、`AnyWindow`（どれでも）、`NoPopupHierarchy` が使えます。`imgui.h` は `IsWindowHovered` や `AnyWindow` でゲームに入力を渡すかを決めてはいけない、としています。決めるときは `io.WantCaptureMouse` と `io.WantCaptureKeyboard` を使います（[FAQ](faq.md)）。

## DPI とスケール

高解像度のディスプレイでの大きさとフォントの合わせ方は、[スタイルとテーマ](style.md#dpi)にまとめています。フォントの大きさは [日本語フォントとアイコン](fonts.md#size) です。

## 参考資料

- Dear ImGui `imgui.h`（Windows、Child Windows、Window manipulation、Layout、ID stack、Tabs、Item/Widgets Utilities、`ImGuiWindowFlags_`、`ImGuiChildFlags_`、`ImGuiTabBarFlags_`、`ImGuiTabItemFlags_`、`ImGuiHoveredFlags_`、`ImGuiFocusedFlags_`、`ImGuiCond_` の各節）。版は 1.93.2 WIP でした。
- 読んでいないもの: `imgui_demo.cpp` の Layout・Child windows・Tabs の節の全文。`SameLine` のオフセットの細かい挙動と `BeginGroup` の内部、ウィンドウの自動サイズの計算式は解説していません。
- このページのコードは**コンパイルして確かめていません**。

## よくあるミス

??? failure "`Begin` が `false` のとき `End` を呼ばない"
    `Begin` は `false` を返しても `End()` を必要とします。呼ばないと次のフレームでアサートします。`BeginChild` も同じく返り値に関係なく `EndChild()` を呼びます。`BeginTabBar`・`BeginTabItem`・`BeginTable`・`BeginPopup`・`BeginMenu` などは `true` のときだけ `End` 系を呼びます。

??? failure "ウィンドウを動かせない・動かしても元の位置に戻る"
    `SetNextWindowPos` に `ImGuiCond_Always`（または条件なし）を指定しています。`ImGuiCond_FirstUseEver` にすると初回だけ位置が決まりあとはユーザーに任せられます。

??? failure "ウィンドウの位置が毎回変わらない・以前の位置から変わらない"
    `.ini` に位置が保存されています。`ImGuiCond_FirstUseEver` の設定は `.ini` があると使われません。動作を確かめるときは `imgui.ini` を消します。

??? failure "同じ名前の部品が反応しない"
    ID が重なっています。ラベルの後ろに `##` で ID を付けるか `PushID` で包みます。

??? failure "`SameLine` の後ろの部品が、意図しない場所に出る"
    `SameLine()` は直前の 1 つの部品にしか効きません。複数を横に並べるなら `BeginGroup` で包みます。

??? failure "右端に寄せたボタンが、狭いウィンドウで画面の外にはみ出す"
    残りの幅が負になっています。`std::max(0.0f, avail - button_w)` で下限を 0 にします。

??? failure "ゲームの入力が、ImGui の上でも反応する"
    `io.WantCaptureMouse` を見ていません。`IsWindowHovered()` ではポップアップなどの場合を拾えません。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 部品はカーソルに沿って積まれる。`SameLine` で横に `BeginGroup` で塊にする
    - [x] `Begin` / `End` と `BeginChild` / `EndChild` は、戻り値に関係なく `End` を呼ぶ。`BeginTabBar` や `BeginTable` は `true` のときだけ
    - [x] 位置と大きさは `SetNextWindowPos` / `SetNextWindowSize` に `ImGuiCond_FirstUseEver`
    - [x] 幅は `SetNextItemWidth`。負の値は右端から手前。`-FLT_MIN` で右端いっぱい
    - [x] 子ウィンドウの `size` は、0 が残り全部、負が反対側から手前。枠は `ImGuiChildFlags_Borders`
    - [x] ID は ID スタックで決まる。同じラベルが並ぶなら `PushID` か `##`
    - [x] ゲームに入力を渡すかは、`io.WantCaptureMouse` で決める

## 関連ページ

- [Dear ImGui](index.md)
- [ウィジェット一覧](widgets.md)
- [スタイルとテーマ](style.md)
- [ドッキングとビューポート](docking.md)
- [ゲームでのデバッグ画面](debug-ui.md)
- [FAQ（つまずきの解決）](faq.md)
- [日本語フォントとアイコン](fonts.md)
