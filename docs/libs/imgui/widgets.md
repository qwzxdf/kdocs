---
title: ImGui のウィジェット一覧
tags:
  - 外部ライブラリ
  - GUI
---

# ImGui のウィジェット一覧

ImGui の**部品（ウィジェット）**は、関数を 1 回呼ぶだけで画面に出て、操作の結果が戻り値と渡した変数に返ってきます。「ボタンを作ってクリックのイベントに処理をつなぐ」という手順がありません。`if (ImGui::Button("リセット")) { Reset(); }` と書けば押されたフレームで `Reset()` が呼ばれます。

このページは `imgui.h` の Widgets の節にある関数を種類ごとに説明します。テキスト、ボタン、チェックボックス、コンボ、ドラッグとスライダー、キーボード入力、色、ツリー、選択項目、複数選択、リスト ボックス、グラフ、メニュー、ツールチップ、ポップアップ、テーブル、ドラッグ アンド ドロップ、無効化、`ImGuiListClipper` です。基準は **Dear ImGui 1.92 以降**（`imgui.h` の版は 1.93.2 WIP）です。各部品の引数とフラグは省略せずに説明します。

!!! tip "ポイント"
    部品は「描く」と「入力を受け取る」を 1 回の関数呼び出しで行います。戻り値は今のフレームで変更やクリックがあったかです。値はポインター（`float*`、`bool*`）で渡し ImGui がその変数を直接書き換えます。ラベルの文字列は ID を兼ねるので、同じラベルが 2 つあると同じ部品として扱われます（`##` で、見えない ID を足します）。`Begin...` 系は返り値が `true` のときだけ対応する `End...` を呼ぶものが多いです。例外は `Begin` / `End` と `BeginChild` / `EndChild` で、返り値に関係なく `End` を呼びます。

!!! info "このページを読む前に"
    - [Dear ImGui](index.md)（このセクション全体の地図と読む順番）
    - [Dear ImGui の導入（Visual Studio）](install.md)（ImGui の入れ方）
    - [仕組みと最小のコード](basics.md)（即時モードと 1 フレームの流れ）
    - [レイアウトとウィンドウ](layout.md)（`Begin` / `End` と部品の並べ方）

## 基本の考え方 {#basic}

```cpp
static float speed = 3.0f;      // static: フレームをまたいで値を持つ。ローカル変数だと毎フレーム初期化されて、スライダーが戻ってしまう
static bool godmode = false;

ImGui::Begin("デバッグ");       // ウィンドウを開く（なければ作られる）

if (ImGui::Button("リセット")) {                 // クリックされたフレームだけ true
  Reset();
}
ImGui::SliderFloat("速さ", &speed, 0.0f, 10.0f); // 変更されたフレームだけ true。speed が直接書き換わる
ImGui::Checkbox("無敵", &godmode);               // オン・オフが切り替わると true

ImGui::End();                   // Begin の戻り値に関係なく必ず呼ぶ
```

ここで重要なのは**部品が自分の状態を持たない**ことです。スライダーの値は呼び出し側の変数 `speed` にあります。毎フレーム、`SliderFloat` は `speed` の今の値を読んでつまみを描きユーザーが動かしたら、`speed` に書き戻します。部品を「作る」「消す」という操作がなく、出したくなければその `if` を通らなければ済みます。

<svg class="fig imgui" data-fig="imgui-gallery-basic" viewBox="0 0 780 340" role="img" aria-label="基本ウィジェットの見た目"><rect x="0" y="0" width="780" height="340" fill="#1b1b1f" rx="6"/><rect x="20.0" y="20.0" width="360.0" height="300.0" rx="0" fill="#0f0f0f" stroke="#4b4b57" stroke-width="1" /><rect x="20.0" y="20.0" width="360.0" height="19.0" rx="0" fill="#294a7a" /><path d="M27,26 l5,0 l-2.5,7 z" fill="#ffffff"/><text x="40.0" y="34.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Demo</text><text x="28.0" y="61.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Hello, ImGui!</text><rect x="28.0" y="70.0" width="48.0" height="19.0" rx="3" fill="#23456d" /><text x="36.0" y="84.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Save</text><rect x="28.0" y="93.0" width="17.0" height="17.0" rx="3" fill="#1d2f49" /><path d="M32,102 l4,4 l7,-8" fill="none" stroke="#4296fa" stroke-width="2.2"/><text x="49.0" y="107.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Enable</text><circle cx="36" cy="125" r="8" fill="#1d2f49"/><text x="48.0" y="130.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >A</text><circle cx="76" cy="125" r="8" fill="#1d2f49"/><circle cx="76" cy="125" r="4" fill="#4296fa"/><text x="88.0" y="130.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >B</text><circle cx="116" cy="125" r="8" fill="#1d2f49"/><text x="128.0" y="130.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >C</text><rect x="28.0" y="139.0" width="213.0" height="19.0" rx="3" fill="#1d2f49" /><rect x="139.2" y="141.0" width="10.0" height="15.0" rx="2" fill="#3d85e0" /><text x="118.5" y="153.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >5.50</text><text x="249.0" y="153.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >speed</text><rect x="28.0" y="162.0" width="213.0" height="19.0" rx="3" fill="#1d2f49" /><text x="114.5" y="176.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >1.250</text><text x="249.0" y="176.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >pos</text><rect x="28.0" y="185.0" width="213.0" height="19.0" rx="3" fill="#1d2f49" /><text x="32.0" y="199.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Player</text><text x="249.0" y="199.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >name</text><rect x="28.0" y="208.0" width="213.0" height="19.0" rx="3" fill="#1d2f49" /><rect x="222.0" y="208.0" width="19.0" height="19.0" rx="3" fill="#23456d" /><path d="M227,215 l4.5,6 l4.5,-6 z" fill="#ffffff"/><text x="32.0" y="222.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Fast</text><text x="249.0" y="222.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >mode</text><rect x="28.0" y="231.0" width="19.0" height="19.0" rx="3" fill="#4296fa" stroke="#4b4b57"/><rect x="51.0" y="231.0" width="190.0" height="19.0" rx="3" fill="#1d2f49" /><text x="55.0" y="245.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >0.26 0.59 0.98</text><text x="249.0" y="245.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >color</text><rect x="28.0" y="254.0" width="220.0" height="19.0" rx="3" fill="#1d2f49" /><rect x="28.0" y="254.0" width="136.4" height="19.0" rx="3" fill="#3d85e0" /><text x="127.2" y="268.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >62%</text><rect x="21.0" y="279.0" width="358.0" height="1.0" rx="0" fill="#5c5c6e" /><line x1="385" y1="56" x2="405" y2="56" stroke="#9ec5ff" stroke-width="1"/><text x="412" y="60" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::Text("...")</text><line x1="385" y1="79" x2="405" y2="79" stroke="#9ec5ff" stroke-width="1"/><text x="412" y="83" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::Button("Save")</text><line x1="385" y1="102" x2="405" y2="102" stroke="#9ec5ff" stroke-width="1"/><text x="412" y="106" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::Checkbox("Enable", &amp;b)</text><line x1="385" y1="125" x2="405" y2="125" stroke="#9ec5ff" stroke-width="1"/><text x="412" y="129" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::RadioButton("A", &amp;i, 0)</text><line x1="385" y1="148" x2="405" y2="148" stroke="#9ec5ff" stroke-width="1"/><text x="412" y="152" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::SliderFloat("speed", &amp;f, 0, 10)</text><line x1="385" y1="171" x2="405" y2="171" stroke="#9ec5ff" stroke-width="1"/><text x="412" y="175" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::DragFloat("pos", &amp;f, 0.01f)</text><line x1="385" y1="194" x2="405" y2="194" stroke="#9ec5ff" stroke-width="1"/><text x="412" y="198" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::InputText("name", buf, size)</text><line x1="385" y1="217" x2="405" y2="217" stroke="#9ec5ff" stroke-width="1"/><text x="412" y="221" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::Combo("mode", &amp;i, items, n)</text><line x1="385" y1="240" x2="405" y2="240" stroke="#9ec5ff" stroke-width="1"/><text x="412" y="244" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::ColorEdit3("color", col)</text><line x1="385" y1="263" x2="405" y2="263" stroke="#9ec5ff" stroke-width="1"/><text x="412" y="267" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::ProgressBar(0.62f, size)</text></svg>

実際の見た目とそれを出す関数です。関数の一覧は [関数早見表](reference/widgets.md) にまとめています。

## 値の渡し方と ID {#id}

部品の ID はラベル文字列から作られます。同じラベルのボタンが 2 つあると、同じ部品として扱われ片方しか反応しません。見た目のラベルを変えずに ID だけを変える方法が 3 つあります。

`##` はそれより後ろを画面に出さずに ID にだけ含めます。`"削除##1"` と `"削除##2"` はどちらも「削除」と表示され ID は別になります。ラベルを完全に隠したいときは `"##name"` のように `##` から始めます。`###` はそれより後ろだけを ID にします。`"体力: 80###hp"` のように表示する文字が毎フレーム変わっても、ID が `###hp` で固定されるので、状態が失われません。`PushID(x)` と `PopID()` は ID のスタックに値を積みます。ループの中で同じラベルのボタンを並べるときに最も安全です。

```cpp
for (int i = 0; i < (int)enemies.size(); ++i) {
  ImGui::PushID(i);                   // i を ID に混ぜる。この間に出す部品は、i ごとに別の ID になる
  if (ImGui::Button("削除")) {
    Remove(i);
  }
  ImGui::PopID();                     // 必ず対にする
}
```

ID の仕組みの詳しい説明と重なりを調べる道具は、[レイアウトとウィンドウ](layout.md#id)と [FAQ](faq.md) にあります。

## テキスト {#text}

文字を出す関数は `Text`・`TextColored`・`TextDisabled`・`TextWrapped`・`TextUnformatted`・`LabelText`・`BulletText`・`SeparatorText` です。`TextV` のように末尾が `V` の関数は `va_list` を受け取る版です。

`Text(fmt, ...)` は `printf` の書式で文字を出します。最もよく使います。`TextUnformatted(text, text_end)` は書式を解釈せずにそのまま出します。`%` を含む文字列を安全に出せて、長い文字列も速く描けます。`text_end` に終端の位置を渡すと `\0` で終わっていない文字列の一部も出せます。ログの全行を出すときに使います。

```cpp
ImGui::Text("HP: %d / %d", hp, max_hp);                              // printf 形式
ImGui::TextColored(ImVec4(1.0f, 0.3f, 0.3f, 1.0f), "警告: 残りわずか"); // 色は ImVec4(r, g, b, a) で 0.0〜1.0
ImGui::TextDisabled("(選択されていません)");                          // style.Colors[ImGuiCol_TextDisabled] の灰色
ImGui::TextWrapped("長い説明文はウィンドウの幅で折り返される");        // 折り返し位置は、PushTextWrapPos で変えられる
ImGui::TextUnformatted(log_line.c_str());                            // 書式を解釈しない。ユーザーの文字列はこれで出す
```

!!! warning "ユーザーの文字列をそのまま `Text` に渡さない"
    `ImGui::Text(user_string)` は文字列の中の `%` を書式として解釈します。`%s` や `%n` が含まれていると、クラッシュしたりメモリを読んだりします。`TextUnformatted(str)` か `Text("%s", str)` にします。

`LabelText(label, fmt, ...)` は左に値、右にラベルを置きます。入力欄と同じ並びの読み取り専用の項目です。`BulletText` は行頭に点を付けます。`Bullet()` は点だけを出します。`SeparatorText("見出し")` は見出し付きの区切り線です。

`TextLink("ラベル")` はハイパーリンク風の文字で、クリックされたフレームに `true` を返します。色は `ImGuiCol_TextLink` です。`TextLinkOpenURL("ラベル", url)` はクリックされると OS の既定のブラウザーで URL を開きます。OS に開く処理を渡す関数は `ImGuiPlatformIO::Platform_OpenInShellFn` が、バックエンドから設定されている必要があります（公式のバックエンドは設定済みです）。

## ボタンと選択 {#button}

`Button(label, size)` は普通のボタンです。`size` が `ImVec2(0, 0)`（既定）なら文字に合わせた大きさです。`size.x` が 0 より大きければその幅に固定され負なら右端から手前までです。クリックされたフレームだけ `true` を返します。

`SmallButton(label)` は縦の余白がないボタンです。文章の途中に入れたいときに使います。`ArrowButton(str_id, dir)` は矢印のボタンで `ImGuiDir_Left`・`Right`・`Up`・`Down` を選びます。`InvisibleButton(str_id, size, flags)` は見えないボタンで自分で描いた図形にクリックなどの判定だけを足したいときに使います。

```cpp
if (ImGui::Button("保存")) { Save(); }                         // 文字に合わせた大きさ
if (ImGui::Button("実行", ImVec2(120, 40))) { Run(); }          // 幅 120、高さ 40 ピクセルに固定
if (ImGui::ArrowButton("##left", ImGuiDir_Left)) { Prev(); }   // ラベルは見せないので ## で ID だけ
```

`Checkbox(label, &flag)` は `bool` のオンとオフです。`CheckboxFlags(label, &flags, mask)` は `int` や `unsigned int` のビットのうち `mask` のビットだけを切り替えます。`RadioButton(label, active)` は `active` が真のときに丸が塗られクリックされたら `true` を返します。`RadioButton(label, &v, v_button)` は `v` に `v_button` を入れる形で、同じ `v` に番号違いで並べると、複数の中から 1 つを選ぶ UI になります。

```cpp
static int mode = 0;
ImGui::RadioButton("移動", &mode, 0);     // mode == 0 のとき丸が塗られる。クリックで mode = 0
ImGui::SameLine();                        // 同じ行に並べる
ImGui::RadioButton("回転", &mode, 1);
ImGui::SameLine();
ImGui::RadioButton("拡大", &mode, 2);

static unsigned int layers = 0b0011;      // 各ビットが 1 つのレイヤー
ImGui::CheckboxFlags("地形", &layers, 1u << 0);  // 第 3 引数のビットだけを、オン・オフする
ImGui::CheckboxFlags("敵", &layers, 1u << 1);
```

`ProgressBar(fraction, size, overlay)` は進行バーです。`fraction` は 0.0〜1.0 で `size` に `ImVec2(-FLT_MIN, 0)` を渡すと幅いっぱいです。`overlay` に文字列を渡すとバーの上にその文字が出ます（`nullptr` ならパーセントを自動で出します）。負の `fraction` を渡すと進み具合の分からない、動き続けるバーになります。

## コンボ ボックス {#combo}

`Combo(label, &current, items, items_count, popup_max_height_in_items)` は配列から 1 つを選ぶドロップダウンです。`items` は `const char*` の配列、または `\0` で区切って `\0\0` で終わる 1 本の文字列です。自作のコールバックで項目名を返す版もあります。

```cpp
static int current = 0;
const char* items[] = {"スライム", "ゴブリン", "ドラゴン"};
ImGui::Combo("敵の種類", &current, items, IM_ARRAYSIZE(items));       // IM_ARRAYSIZE は配列の要素数
ImGui::Combo("難易度", &difficulty, "易しい\0普通\0難しい\0\0");     // \0 区切り。最後は \0\0
```

項目を動的に作りたいときは `BeginCombo(label, preview, flags)` と `EndCombo()` を使います。`BeginCombo` が `true` のときだけ中身を出して `EndCombo` を呼びます。

```cpp
if (ImGui::BeginCombo("敵の種類", enemy_names[current].c_str())) {   // 第 2 引数は、閉じているときに見せる文字
  for (int i = 0; i < (int)enemy_names.size(); ++i) {
    bool selected = (current == i);
    if (ImGui::Selectable(enemy_names[i].c_str(), selected)) {       // クリックされたら選択を変える
      current = i;
    }
    if (selected) {
      ImGui::SetItemDefaultFocus();   // 開いたときに、選択中の項目にキーボードのフォーカスを置く
    }
  }
  ImGui::EndCombo();                  // BeginCombo が true のときだけ
}
```

`ImGuiComboFlags_` の値は次のとおりです。`PopupAlignLeft` はポップアップを左に寄せます。`HeightSmall` は約 4 項目、`HeightRegular`（既定）は約 8 項目、`HeightLarge` は約 20 項目、`HeightLargest` は入るだけ多く表示します。`NoArrowButton` は右の矢印ボタンを消します。`NoPreview` はプレビューを消して矢印だけにします。`WidthFitPreview` はプレビューの文字に合わせた幅にします。

## ドラッグ（Drag） {#drag}

`DragFloat(label, &v, v_speed, v_min, v_max, format, flags)` は部品の上でマウスを左右にドラッグして、値を増減する部品です。範囲が広い値や範囲がはっきりしない値の調整に最も向いています。ダブルクリックか Ctrl+クリックで、数値をキーボードで直接入力できます。

`v_speed` は 1 ピクセル動かしたときの値の変化量です。既定は 1.0 です。位置のように細かく動かしたいなら 0.01 や 0.1、角度のように大きく動かしたいなら 1.0 以上にします。`v_min` と `v_max` は範囲です。両方が 0 のときは範囲なしです。`format` は表示の書式で既定は `"%.3f"` です。単位を付けて `"%.1f 度"` のようにもできます。

```cpp
ImGui::DragFloat("速さ", &speed, 0.05f, 0.0f, 20.0f, "%.2f");           // 1 ピクセルで 0.05 動く。0〜20 に収める
ImGui::DragFloat3("位置", &transform.position.x, 0.1f);                  // x, y, z の 3 つを横に並べて編集
ImGui::DragFloatRange2("射程", &range_min, &range_max, 0.1f, 0.0f, 100.0f);  // 最小と最大を 1 つの部品で
ImGui::DragInt("HP", &hp, 1.0f, 0, 999);                                 // 整数版
```

2 つ 3 つ 4 つの成分をまとめて編集する `DragFloat2`・`DragFloat3`・`DragFloat4`・`DragInt2/3/4` は、配列の先頭のポインターを受け取ります。`&v.x` は `x`・`y`・`z` が連続して並んだ `float` のときだけ有効です。`Vector3` のような構造体に使えるのは、メンバーが `float` で連続しているときだけです。`double` や `uint8_t` など任意の型には `DragScalar(label, data_type, p_data, ...)` と `DragScalarN` を使います。`data_type` は `ImGuiDataType_Float`・`ImGuiDataType_S32` などです。

## スライダー（Slider） {#slider}

`SliderFloat(label, &v, v_min, v_max, format, flags)` はつまみを動かして値を決める部品です。範囲が決まっている値（0〜1 の比率、視野角など）に向いています。ダブルクリックか Ctrl+クリックで、数値を直接入力できます。

```cpp
ImGui::SliderFloat("FOV", &camera.fov, 30.0f, 120.0f, "%.0f 度");   // 範囲 30〜120。表示は整数＋「度」
ImGui::SliderInt("レベル", &level, 1, 99);                          // 整数版
ImGui::SliderAngle("回転", &yaw_rad, -180.0f, 180.0f);              // 値はラジアンで持ち、表示は度
ImGui::VSliderFloat("##vol", ImVec2(24, 120), &volume, 0.0f, 1.0f); // 縦のスライダー（大きさを指定）
```

`SliderAngle` は値をラジアンで保持して、度で表示します。`v_degrees_min` と `v_degrees_max` が度で渡す範囲です。`SliderFloat2/3/4` と `SliderInt2/3/4` は複数の成分をまとめたものです。`SliderScalar(label, data_type, p_data, p_min, p_max, ...)` と `SliderScalarN`、`VSliderScalar` は任意の型の版です。

### ドラッグとスライダーのフラグ（ImGuiSliderFlags_）

`flags` には次の値を渡します。`Logarithmic` は対数のスケールにします。0.001 から 1000 のように桁が何段も違う値をつまみの全域で扱えます。`NoRoundToFormat` は `format` の桁数に値を丸めません。既定では表示した桁数に値が丸められます。`NoInput` は Ctrl+クリックとダブルクリックでの数値の直接入力を禁止します。`WrapAround` はドラッグで最大を超えると最小に戻る動きで、`Drag` 系だけで有効です。`ClampOnInput` は数値を直接入力したとき範囲に収めます。`ClampZeroRange` は最小と最大が両方 0 のときにも範囲に収めます。`AlwaysClamp` はこの 2 つを合わせたものです。`NoSpeedTweaks` は Ctrl や Shift で、速さが変わる機能を無効にします。`ColorMarkers` は各成分に R・G・B・A の印を付けます。

!!! note "範囲外の値が入る"
    `SliderFloat` や `DragFloat` は Ctrl+クリックで数値を直接入力すると、既定では範囲を超える値が入ることがあります。`ImGuiSliderFlags_AlwaysClamp` を付けると必ず範囲内に収まります。

## キーボードで入力する（Input） {#input}

`InputText(label, buf, buf_size, flags, callback, user_data)` は 1 行の文字入力です。固定長の `char` 配列を渡しサイズも渡します。

```cpp
static char name[64] = "";                                  // バッファ。64 バイト（終端の \0 を含む）
ImGui::InputText("名前", name, sizeof(name));               // sizeof(name) は配列そのもののときだけ正しいサイズになる
```

日本語は UTF-8 で入るので、1 文字が 3 バイトになります。64 バイトのバッファには日本語を 20 文字ほどしか入れられません。足りなくなった分は無言で切り捨てられます。

固定長の配列は不便なので `std::string` を直接渡す版があります。ImGui に同梱の `misc/cpp/imgui_stdlib.h` をインクルードして、`InputText(label, &str)` と書きます。内部では `ImGuiInputTextFlags_CallbackResize` でバッファを伸ばしています。

```cpp
#include "misc/cpp/imgui_stdlib.h"     // 公式の misc/cpp にある。ImGui::InputText の std::string 版が入る

static std::string name;
ImGui::InputText("名前", &name);                   // 文字数の上限なし
ImGui::InputTextMultiline("メモ", &memo, ImVec2(-FLT_MIN, 120));   // 複数行。大きさは (幅, 高さ)
ImGui::InputTextWithHint("##search", "検索...", &query);            // 空のときだけ見える、薄い案内文
```

`InputTextMultiline` は複数行の入力です。`InputTextWithHint(label, hint, ...)` は入力が空のときだけ薄い文字（ヒント）を出します。

### InputText のフラグ（ImGuiInputTextFlags_）

文字を絞るフラグです。`CharsDecimal` は数字と `. + - * /` だけ `CharsHexadecimal` は 16 進の数字だけ `CharsScientific` は、それに `e` と `E` を足したものです。`CharsUppercase` は小文字を大文字に変え `CharsNoBlank` は空白とタブを受け付けません。

入力の振る舞いを決めるフラグです。`AllowTabInput` は Tab キーでタブ文字を入れます（既定では次の部品に移ります）。`EnterReturnsTrue` は Enter を押したときだけ `true` を返します（既定では、1 文字変わるたびに `true` です）。検索ボックスなどで確定したときだけ処理したいときに使います。`EscapeClearsAll` は Esc で文字が入っていれば全部消し、空ならば入力を終えます。`CtrlEnterForNewLine` は複数行で Enter が確定、Ctrl+Enter が改行になります。`ReadOnly` は読み取り専用です。`Password` は `*` で表示しコピーを無効にします。`AlwaysOverwrite` は上書きモードです。`AutoSelectAll` は最初のクリックで全選択します。`NoHorizontalScroll` はカーソルを追って横にスクロールしません。`NoUndoRedo` は元に戻す操作を無効にします。`ElideLeft` ははみ出したとき左側を隠します（単一行のみ）。`WordWrap` は複数行で長い行を折り返します（beta で遅く、十分には試されていません）。

`ParseEmptyRefVal` と `DisplayEmptyRefVal` は `InputFloat`・`InputInt`・`InputScalar` 用です。前者は空の入力を 0 として扱い後者は、0 の値を表示しません。

### InputText のコールバック（ImGuiInputTextCallbackData） {#inputtext-callback}

`InputText` の第 5 引数にコールバック関数を渡すと入力の途中に自分のコードを割り込ませられます。使いどころは入力できる文字の制限、Tab による補完、上下キーによる履歴、そして `std::string` のようにバッファが伸びる型のサポートです。割り込む場面は `flags` に立てた `ImGuiInputTextFlags_Callback...` のフラグで選びます。関数の型は `int (*)(ImGuiInputTextCallbackData* data)` で**普通は 0 を返します**。第 6 引数 `user_data` に渡したポインターは、コールバックの中の `data->UserData` で受け取れます。

場面は 6 つあります。

- `CallbackCompletion`: Tab キーが押されたとき。補完の候補を出す用です。
- `CallbackHistory`: 上矢印か下矢印が押されたとき。コマンドラインの履歴をたどる用です。
- `CallbackAlways`: 入力欄が処理される**たびに**（毎フレーム）。カーソル位置を調べるテキストを書き換えるといった用途です。
- `CallbackCharFilter`: 文字が 1 つ入力されるたび。文字を置き換えるか捨てるかを決められます。
- `CallbackResize`: 文字列の容量が足りなくなったとき。文字列が伸びる型で使います。
- `CallbackEdit`: 文字が編集されたとき。`InputText` は編集されると `true` を返し、`IsItemEdited()` でも分かりますがこのコールバックは、**入力欄が操作されている最中**にバッファを書き換えたいときに役立ちます。

コールバックの中で使う `ImGuiInputTextCallbackData` のメンバーは次のとおりです。読み取り専用のもの読み書きできるものどの場面で意味を持つかが、メンバーごとに決まっています。

- `EventFlag`（読み取り）: いま呼ばれた理由。`ImGuiInputTextFlags_Callback...` のどれか 1 つです。複数のフラグを立てたときはこれで分岐します。
- `Flags`（読み取り）: `InputText` に渡した `flags`。
- `UserData`（読み取り）: `InputText` に渡した `user_data`。
- `ID`（読み取り）: この入力欄の ID。
- `EventKey`（読み取り。Completion と History）: 押されたキー。`ImGuiKey_Tab`・`ImGuiKey_UpArrow`・`ImGuiKey_DownArrow` のどれかです。
- `EventChar`（読み書き。CharFilter）: 入力された文字。**別の文字に書き換えると置き換わり 0 にすると捨てられます**。コールバックから 1 を返すことも 0 を入れるのと同じ効果です。
- `EventActivated`（読み取り。Always）: 入力欄がちょうど有効になった（クリックされた）フレームだけ `true`。
- `BufDirty`（書き込み。Completion・History・Always）: `Buf` か `BufTextLen` を**直接書き換えたら `true` にします**。ImGui はこの印で内部の状態を更新します。
- `Buf`（読み書き）: テキストのバッファ。Resize のときだけは渡したバッファと同じものを指し、ポインターを入れ替えられます。Completion・History・Always のときは、**ImGui 内部のバッファ**を指し（渡したバッファそのものではありません）、ポインターの入れ替えは禁止で、指す先の中身だけを書きます。書いた内容はコールバックのあとすぐに渡したバッファへ反映されます。
- `BufTextLen`（読み書き）: テキストのバイト数。終端の `\0` を含みません。C++ の `string::length()` に当たります。
- `BufSize`（読み取り）: バッファの大きさ（バイト数）で、終端の `\0` を含みます。`string::capacity() + 1` に当たります。
- `CursorPos`・`SelectionStart`・`SelectionEnd`（読み書き）: カーソル位置と選択範囲（バイトの位置）。選択がないときは `SelectionStart` と `SelectionEnd` が等しくなります。CharFilter でも読み書きできます。

文字列の編集にはメンバーを直接書き換えるより**ヘルパー関数**を使うほうが安全です。

- `DeleteChars(int pos, int bytes_count)`: `pos` から `bytes_count` バイトを消します。
- `InsertChars(int pos, const char* text, const char* text_end = nullptr)`: `pos` に文字列を挿入します。容量が足りなければ**Resize のコールバックを呼んで**バッファを伸ばします。
- `SelectAll()`: 全部を選択します。
- `SetSelection(int s, int e)`: 選択範囲を設定します（カーソルは `e` に置かれます）。
- `ClearSelection()`: 選択を解除します。
- `HasSelection()`: 選択があるか調べます。

これらを呼ぶと選択が解除される点に注意します（ヘッダーのコメント）。`Buf` を直接書き換えてよいのは、容量が変わらない編集のときだけで、その場合は `BufTextLen`（0 以上で `BufSize` 未満）を更新して、`BufDirty` を `true` にします。

#### 文字の制限（CharFilter）

```cpp
// 英数字だけを受け付けるフィルター。それ以外の文字は捨てる
static int FilterAlnum(ImGuiInputTextCallbackData* data) {
  ImWchar c = data->EventChar;                       // いま入力された文字（Unicode のコードポイント）
  if ((c >= '0' && c <= '9') || (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z')) {
    return 0;                                        // 0 を返すと受け付ける
  }
  return 1;                                          // 1 を返すと捨てる（data->EventChar = 0 と同じ）
}

static char id[32] = "";
ImGui::InputText("ID", id, sizeof(id), ImGuiInputTextFlags_CallbackCharFilter, FilterAlnum);
```

`ImWchar` は既定で 16 ビットです。1 文字が 16 ビットを超える文字（絵文字など）を扱うときは、`imconfig.h` で `IMGUI_USE_WCHAR32` を定義します。`Chars...` のフラグ（数字だけなど）で足りる制限は、フラグのほうが簡単です。

#### 補完と履歴（Completion・History）

```cpp
// コンソールの履歴。上下キーで過去のコマンドをたどる
struct Console {
  std::vector<std::string> history;                  // 入力済みのコマンド
  int pos = -1;                                      // -1 は新しい入力。0 以上は history の添字
};

static int ConsoleCallback(ImGuiInputTextCallbackData* data) {
  Console* con = static_cast<Console*>(data->UserData);   // InputText の最後の引数で渡したもの
  if (data->EventFlag == ImGuiInputTextFlags_CallbackHistory) {
    int prev = con->pos;
    if (data->EventKey == ImGuiKey_UpArrow) {              // 上キー：より古い履歴へ
      if (con->pos == -1) con->pos = static_cast<int>(con->history.size()) - 1;
      else if (con->pos > 0) --con->pos;
    } else if (data->EventKey == ImGuiKey_DownArrow) {     // 下キー：より新しい履歴へ（end で空に戻る）
      if (con->pos != -1 && ++con->pos >= static_cast<int>(con->history.size())) con->pos = -1;
    }
    if (prev != con->pos) {                                // 位置が変わったときだけ、欄の中身を入れ替える
      const char* text = (con->pos >= 0) ? con->history[con->pos].c_str() : "";
      data->DeleteChars(0, data->BufTextLen);              // 全部消して
      data->InsertChars(0, text);                          // 履歴の文字列を入れる（容量不足なら自動で伸びる）
    }
  }
  return 0;
}

static Console con;
static char line[256] = "";
ImGui::InputText("##cmd", line, sizeof(line),
                 ImGuiInputTextFlags_EnterReturnsTrue | ImGuiInputTextFlags_CallbackHistory,
                 ConsoleCallback, &con);
```

補完は同じ作りで `ImGuiInputTextFlags_CallbackCompletion` を立て `EventFlag` が `CallbackCompletion` のときにカーソルの位置（`CursorPos`）の手前の単語を取り出して、候補を `InsertChars` で挿入します。`imgui_demo.cpp` の「Console」の例が、補完・履歴・色付きのログまでそろえた実装で、同じ構造です。

#### 文字列が伸びる型を渡す（Resize）

`CallbackResize` は文字列の容量が足りなくなったとき呼ばれ新しい `BufSize` を渡してきます。コールバックは**その大きさを実現しなければなりません**（`std::string` なら `resize` を呼んで、`Buf` を新しいポインターに差し替えます）。`misc/cpp/imgui_stdlib.cpp` の `InputText(label, std::string*)` がこの形の標準的な実装です。

```cpp
// imgui_stdlib.cpp と同じ形の最小の実装（公式の実装を読んで、同じ構造で書いたもの）
static int ResizeCallback(ImGuiInputTextCallbackData* data) {
  if (data->EventFlag == ImGuiInputTextFlags_CallbackResize) {
    auto* str = static_cast<std::string*>(data->UserData);
    str->resize(data->BufTextLen);                       // 新しい長さに合わせて伸ばす（終端の \0 は string が持つ）
    data->Buf = const_cast<char*>(str->c_str());         // バッファのポインターが変わったことを伝える
  }
  return 0;
}

std::string text;
ImGui::InputText("メモ", const_cast<char*>(text.c_str()), text.capacity() + 1,
                 ImGuiInputTextFlags_CallbackResize, ResizeCallback, &text);
```

実際は、`imgui_stdlib.h` を取り込めば `InputText(label, &str)` の 1 行で済みます。公式の実装は `CallbackResize` のほか利用者が渡した別のコールバックも**連鎖して**呼ぶ作りで、自分でも使える形です。上のコードは仕組みを見せるための最小形で、`string::capacity()` が 0 のとき（空の文字列）の扱いまでは確かめていません（コンパイルしていません）。

#### 入力の確定のタイミングと LiveEdit

`InputText` は既定では**打った文字が 1 文字ずつ**、すぐに元の変数へ反映されます（`ImGuiItemFlags_LiveEditOnInputText` が既定で有効）。1.92.9（2026 年 7 月）から、`DragFloat`・`SliderInt`・`InputScalar` などの数値の部品は逆になりキーボードで数値を打つとき**確定したとき（Enter、Tab、フォーカスが外れたとき）にだけ**反映されます（`ImGuiItemFlags_LiveEditOnInputScalar` が既定で無効）。たとえば「123」と打つとき LiveEdit が有効なら 1、12、123 と順に値が変わり無効なら確定後に 123 になるだけです。変更中の値が途中の状態でゲームに影響してはいけない設定の値には、無効のほうが安全です。切り替えは `PushItemFlag(ImGuiItemFlags_LiveEditOnInput, true)` のように行います（[スタイルとテーマ](style.md#itemflag)）。`EnterReturnsTrue` を使う代わりに `IsItemDeactivatedAfterEdit()` で確定を検出する方法もヘッダーは勧めています。

### 数値の入力：InputFloat・InputInt・InputDouble

`InputFloat(label, &v, step, step_fast, format, flags)` はキーボードで数値を入力します。`step` に 0 より大きい値を渡すと右に `-` と `+` のボタンが付き押すたびに `step` だけ増減します。Ctrl を押しながらなら `step_fast` だけ動きます。`InputInt`、`InputDouble`、`InputFloat2/3/4`、`InputInt2/3/4`、`InputScalar`、`InputScalarN` もあります。ドラッグ操作が要らず正確な値を入れたいときに向いています。

```cpp
ImGui::InputInt("個数", &count, 1, 10);                 // - と + のボタン。Ctrl で 10 刻み
ImGui::InputFloat("倍率", &scale, 0.1f, 1.0f, "%.2f");  // 0.1 刻み。Ctrl で 1.0 刻み
ImGui::InputDouble("経過時間", &seconds, 0.0, 0.0, "%.6f");  // step が 0 なら、ボタンなし
```

## 色 {#color}

`ColorEdit3(label, col, flags)` は小さな色見本と R・G・B の数値の入力欄です。色見本をクリックするとピッカーが開きます。`ColorEdit4` はアルファを足したものです。`ColorPicker3` と `ColorPicker4` は大きなピッカーを直接出します。`ColorPicker4` の最後の引数 `ref_col` に色を渡すと「元の色」との比較が、出ます。`ColorButton(desc_id, col, flags, size)` は押せる色見本です。

```cpp
ImGui::ColorEdit3("ライトの色", &light.color.x);                       // float[3]（r, g, b）の先頭を渡す
ImGui::ColorEdit4("霧", &fog.x, ImGuiColorEditFlags_AlphaBar);         // float[4]。アルファのバーを出す
ImGui::ColorPicker4("ベース カラー", &base.x, ImGuiColorEditFlags_PickerHueWheel);  // 色相の輪
```

色は `float` の 0.0〜1.0 です。`ImVec4` は `x, y, z, w` の順に R, G, B, A として、そのまま `&c.x` で渡せます。

### ImGuiColorEditFlags_ の主な値

表示するものを減らすフラグです。`NoAlpha` はアルファを無視し 3 成分だけを扱います。`NoPicker` は色見本のクリックでピッカーを開きません。`NoOptions` は右クリックのオプション メニューを出しません。`NoSmallPreview` は小さな色見本を `NoInputs` は入力欄を `NoTooltip` はプレビューのツールチップを `NoLabel` はラベルを（ツールチップとピッカーには出ます）、`NoSidePreview` はピッカーの大きなプレビューを `NoDragDrop` はドラッグ アンド ドロップを `NoBorder` は `ColorButton` の枠を、`NoColorMarkers` は R・G・B・A の印を消します。

アルファの見せ方を決めるフラグです。`AlphaOpaque` はアルファを無視した色見本を出します（アルファの編集はできます）。`AlphaNoBg` は市松模様の背景を出しません。`AlphaPreviewHalf` は半分を不透明、半分を透明で表示します。`AlphaBar` はピッカーにアルファの縦のバーを出します。`HDR` は 0〜1 の範囲の制限を外します（作業中の機能です）。

表示形式と値の形式のフラグです。`DisplayRGB`・`DisplayHSV`・`DisplayHex` は数値の表示です。`Uint8` は 0〜255 の整数、`Float` は 0.0〜1.0 の小数で出します。`PickerHueBar` は色相のバーと彩度・明度の四角形、`PickerHueWheel` は色相の輪と彩度・明度の三角形で `PickerNoRotate` は、三角形を回転させません。`InputRGB` と `InputHSV` は渡す配列が RGB か HSV のどちらかを表します。既定は `Uint8 | DisplayRGB | InputRGB | PickerHueBar` です。ユーザーの右クリックで設定が変わります。全体の既定は `io.ConfigColorEditFlags` で変えられます。

## リスト ボックス {#listbox}

`BeginListBox(label, size)` は枠付きのスクロール領域を作ります。`true` のときだけ中身を出し `EndListBox()` を呼びます。中には `Selectable` を並べます。`ListBox(label, &current, items, count, height_in_items)` は `Combo` と同じ形の簡易版です。

```cpp
// 幅は右端まで、高さは 8 行分
if (ImGui::BeginListBox("##list", ImVec2(-FLT_MIN, 8 * ImGui::GetTextLineHeightWithSpacing()))) {
  for (int i = 0; i < (int)items.size(); ++i) {
    if (ImGui::Selectable(items[i].c_str(), i == selected)) {   // 選択中の行をハイライトする
      selected = i;
    }
  }
  ImGui::EndListBox();      // BeginListBox が true のときだけ
}
```

<svg class="fig imgui" data-fig="imgui-gallery-containers" viewBox="0 0 780 380" role="img" aria-label="コンテナ系ウィジェットの見た目"><rect x="0" y="0" width="780" height="380" fill="#1b1b1f" rx="6"/><rect x="20.0" y="20.0" width="360.0" height="340.0" rx="0" fill="#0f0f0f" stroke="#4b4b57" stroke-width="1" /><rect x="20.0" y="20.0" width="360.0" height="19.0" rx="0" fill="#294a7a" /><path d="M27,26 l5,0 l-2.5,7 z" fill="#ffffff"/><text x="40.0" y="34.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Containers</text><rect x="21.0" y="39.0" width="358.0" height="19.0" rx="0" fill="#232329" /><text x="28.0" y="53.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >File</text><text x="74.0" y="53.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Edit</text><text x="120.0" y="53.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >View</text><rect x="28.0" y="66.0" width="60.0" height="19.0" rx="3" fill="#3369ad" /><text x="38.0" y="80.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Scene</text><rect x="90.0" y="66.0" width="68.0" height="19.0" rx="3" fill="#2e5994" /><text x="100.0" y="80.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Assets</text><rect x="160.0" y="66.0" width="44.0" height="19.0" rx="3" fill="#2e5994" /><text x="170.0" y="80.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Log</text><rect x="28.0" y="85.0" width="344.0" height="2.0" rx="0" fill="#3369ad" /><rect x="22.0" y="93.0" width="356.0" height="19.0" rx="0" fill="#24435f" /><path d="M30,99 l10,0 l-5,9 z" fill="#ffffff"/><text x="46.0" y="107.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Transform</text><rect x="44.0" y="116.0" width="213.0" height="19.0" rx="3" fill="#1d2f49" /><text x="86.5" y="130.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >0.00  1.50  0.00</text><text x="265.0" y="130.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >position</text><rect x="44.0" y="139.0" width="213.0" height="19.0" rx="3" fill="#1d2f49" /><text x="86.5" y="153.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >0.00  0.00  0.00</text><text x="265.0" y="153.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >rotation</text><path d="M30,168 l10,0 l-5,9 z" fill="#ffffff"/><text x="46.0" y="176.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Hierarchy</text><rect x="22.0" y="185.0" width="356.0" height="19.0" rx="0" fill="#24435f" /><path d="M47,189 l0,10 l9,-5 z" fill="#ffffff"/><text x="62.0" y="199.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Player</text><path d="M47,212 l0,10 l9,-5 z" fill="#ffffff"/><text x="62.0" y="222.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Enemy</text><text x="28.0" y="245.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >item 0</text><rect x="26.0" y="252.0" width="348.0" height="19.0" rx="0" fill="#3a7bc4" /><text x="28.0" y="266.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >item 1</text><text x="28.0" y="287.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >item 2</text><rect x="28.0" y="294.0" width="260.0" height="19.0" rx="0" fill="#303033" /><text x="32.0" y="308.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Name</text><text x="152.0" y="308.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >HP</text><text x="222.0" y="308.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Lv</text><text x="32.0" y="327.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Slime</text><text x="152.0" y="327.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >12</text><text x="222.0" y="327.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >1</text><rect x="28.0" y="332.0" width="260.0" height="19.0" rx="0" fill="#3a7bc4" /><text x="32.0" y="346.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Goblin</text><text x="152.0" y="346.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >30</text><text x="222.0" y="346.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >3</text><text x="32.0" y="365.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >Dragon</text><text x="152.0" y="365.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >999</text><text x="222.0" y="365.0" style="fill:#ffffff;font-family:Consolas,'Courier New',monospace;font-size:13px;" >50</text><rect x="148.0" y="294.0" width="1.0" height="76.0" rx="0" fill="#3a3a44" /><rect x="218.0" y="294.0" width="1.0" height="76.0" rx="0" fill="#3a3a44" /><line x1="385" y1="75" x2="405" y2="75" stroke="#9ec5ff"/><text x="412" y="79" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::BeginTabBar / BeginTabItem</text><line x1="385" y1="102" x2="405" y2="102" stroke="#9ec5ff"/><text x="412" y="106" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::CollapsingHeader("Transform")</text><line x1="385" y1="171" x2="405" y2="171" stroke="#9ec5ff"/><text x="412" y="175" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::TreeNode / TreePop</text><line x1="385" y1="240" x2="405" y2="240" stroke="#9ec5ff"/><text x="412" y="244" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::Selectable("item", sel)</text><line x1="385" y1="303" x2="405" y2="303" stroke="#9ec5ff"/><text x="412" y="307" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::BeginTable / TableNextRow</text><line x1="385" y1="40" x2="405" y2="40" stroke="#9ec5ff"/><text x="412" y="44" style="fill:#9ec5ff;font-family:Consolas,monospace;font-size:12px;">ImGui::BeginMenuBar / BeginMenu</text></svg>

ツリー・タブ・テーブル・メニューの実際の見た目です。

## ツリーと折りたたみ {#tree}

`TreeNode(label)` は開閉できる木の 1 つの節です。開いているとき `true` を返しその場合に限り中身を出して `TreePop()` を呼びます。`CollapsingHeader(label, flags)` は大きな折りたたみの見出しで、`TreePop()` は要りません。字下げもしません。`p_visible` を渡す版は右に閉じるボタンが付きます。

```cpp
if (ImGui::TreeNode("Transform")) {            // 開いているときだけ true
  ImGui::DragFloat3("位置", &t.position.x);
  ImGui::TreePop();                            // TreeNode が true のときだけ
}

if (ImGui::CollapsingHeader("Physics", ImGuiTreeNodeFlags_DefaultOpen)) {   // 最初から開く
  ImGui::DragFloat("質量", &mass);             // TreePop は不要
}
```

`TreeNode` には ID と表示を分けた版があります。`TreeNode(str_id, fmt, ...)` と `TreeNode(ptr_id, fmt, ...)` です。ポインターを ID にすると、同じ名前の節が並ぶ場合（エンティティの名前が重なるなど）でも区別できます。

```cpp
for (Entity* e : entities) {
  if (ImGui::TreeNode(e, "%s", e->name.c_str())) {   // e のポインターが ID。名前が重なっても別の節になる
    ImGui::TreePop();
  }
}
```

`TreeNodeEx(label, flags)` はフラグ付きの版です。`ImGuiTreeNodeFlags_` の値は次のとおりです。

`DefaultOpen` は最初から開いた状態にします。`Selected` は選択されている見た目にします。`Framed` は枠と背景を付けます。`Leaf` は矢印と開閉を持たない末端の節にします。`Bullet` は矢印の代わりに点を出します。`OpenOnArrow` は矢印をクリックしたときだけ開きます。`OpenOnDoubleClick` はダブルクリックで開きます。この 2 つを使うと節の本体をクリックして「選択」する動きと開閉を分けられます。`NoTreePushOnOpen` は開いたときに字下げと ID の `Push` をしません（`TreePop` が要りません）。`NoAutoOpenOnLog` はログ出力中に自動で開きません。`AllowOverlap` は後から出す部品がこの節の当たり判定と重なれるようにします。

当たり判定の広さを決めるフラグがあります。`SpanAvailWidth` は右端まで広げます。`SpanFullWidth` は字下げの部分も含めて広げます。`SpanLabelWidth` はラベルの幅だけです。`SpanAllColumns` はテーブルの全列にまたがります。`LabelSpanAllColumns` はラベルが全列にまたがります。`FramePadding` は枠のある部品と文字の高さをそろえます。`NavLeftJumpsToParent` は左矢印キーで親の節に戻ります。

実験的なツリーの線のフラグがあります。`DrawLinesNone`（なし）、`DrawLinesFull`（全部）、`DrawLinesToNodes`（節まで）です。`CollapsingHeader` は `Framed | NoTreePushOnOpen | NoAutoOpenOnLog` の組み合わせです。

エンティティの階層（シーンのツリー）では、`Leaf` や `OpenOnArrow` を組み合わせます。

```cpp
// 子のいるノードは、矢印で開閉し、本体のクリックで選択する
ImGuiTreeNodeFlags flags = ImGuiTreeNodeFlags_OpenOnArrow | ImGuiTreeNodeFlags_SpanAvailWidth;
if (node.children.empty()) {
  flags |= ImGuiTreeNodeFlags_Leaf | ImGuiTreeNodeFlags_NoTreePushOnOpen;   // 末端: Pop が要らない
}
if (selected == &node) {
  flags |= ImGuiTreeNodeFlags_Selected;                // 選択中の見た目
}
bool open = ImGui::TreeNodeEx(&node, flags, "%s", node.name.c_str());
if (ImGui::IsItemClicked() && !ImGui::IsItemToggledOpen()) {
  selected = &node;                                    // 矢印のクリックでなければ、選択する
}
if (open && !node.children.empty()) {
  for (Node& c : node.children) {
    DrawNode(c);                                       // 再帰
  }
  ImGui::TreePop();
}
```

`SetNextItemOpen(is_open, cond)` は次の節の開閉を指定します。`IsItemToggledOpen()` は直前の節がこのフレームで開閉されたかを返します。

## 選択項目：Selectable {#selectable}

`Selectable(label, selected, flags, size)` はリストの 1 項目です。`selected` が真ならハイライトされます。クリックされたフレームに `true` を返します。`Selectable(label, &selected)` の版は `bool` を直接書き換えます。

`ImGuiSelectableFlags_` の値は次のとおりです。`NoAutoClosePopups` はポップアップの中でクリックしても、閉じません。`SpanAllColumns` はテーブルの全列にまたがります。`AllowDoubleClick` はダブルクリックでも反応します。`Disabled` は選べず灰色になります。`AllowOverlap` は後から出す部品が重なれます。`Highlight` はホバー中の見た目にします。`SelectOnNav` はキーボード操作で移動したとき自動で選択します。

### 複数選択（Multi-select）

エクスプローラーのように Ctrl や Shift、ドラッグの範囲選択で複数の項目を選ぶ仕組みが、`BeginMultiSelect` と `EndMultiSelect` です。選択の状態は `ImGuiSelectionBasicStorage` が持ちます。この機能は `imgui.h` で beta とされていて、API が変わる可能性があります。

```cpp
static ImGuiSelectionBasicStorage selection;                // 選択された ID の集合
ImGuiMultiSelectFlags ms_flags = ImGuiMultiSelectFlags_ClearOnEscape | ImGuiMultiSelectFlags_BoxSelect1d;
ImGuiMultiSelectIO* ms_io = ImGui::BeginMultiSelect(ms_flags, selection.Size, (int)items.size());
selection.ApplyRequests(ms_io);                             // 選択の要求（全選択、範囲選択など）を反映する

for (int n = 0; n < (int)items.size(); ++n) {
  ImGui::SetNextItemSelectionUserData(n);                   // この項目の「番号」を教える
  bool is_selected = selection.Contains((ImGuiID)n);
  ImGui::Selectable(items[n].c_str(), is_selected);
}

ms_io = ImGui::EndMultiSelect();
selection.ApplyRequests(ms_io);                             // 終わった後にも、もう一度反映する
```

このコードは**コンパイルして確かめていません**。`ImGuiMultiSelectFlags_` には次の値があります。`SingleSelect`（1 つだけ）、`NoSelectAll`（Ctrl+A を無効）、`NoRangeSelect`（Shift での範囲選択を無効）、`NoAutoSelect`（移動で選択しない）、`NoAutoClear`、`NoAutoClearOnReselect`、`BoxSelect1d`（幅と x がそろった項目の範囲選択）、`BoxSelect2d`（グリッドのような不揃いの項目。遅い）、`BoxSelectNoScroll`、`ClearOnEscape`（Esc で選択を解除）、`ClearOnClickVoid`（空白のクリックで解除）、`ScopeWindow`（範囲がウィンドウ全体。既定）、`ScopeRect`（`Begin` と `End` の間の矩形）、`SelectOnClickAlways`、`SelectOnClickRelease`、`NavWrapX`、`NoSelectOnRightClick` です。

## グラフ（Plot） {#plot}

`PlotLines(label, values, values_count, values_offset, overlay_text, scale_min, scale_max, graph_size)` は折れ線のグラフです。`PlotHistogram` は棒グラフです。

```cpp
static float frame_times[120] = {};              // 直近 120 フレーム分のリング バッファ
static int offset = 0;                           // 次に書く位置
frame_times[offset] = ImGui::GetIO().DeltaTime * 1000.0f;      // 秒をミリ秒にして記録
offset = (offset + 1) % IM_ARRAYSIZE(frame_times);             // 末尾まで行ったら、先頭に戻る

ImGui::PlotLines("フレーム時間(ms)", frame_times, IM_ARRAYSIZE(frame_times), offset,
                 nullptr,                        // overlay_text: グラフの上に出す文字（なし）
                 0.0f, 33.0f,                    // 縦軸の範囲: 0〜33 ミリ秒（30 FPS の 1 フレーム分）
                 ImVec2(0, 80));                 // 大きさ: 幅は残り全部、高さ 80 ピクセル
```

`values_offset` にリング バッファの次の書き込み位置を渡すと古い値が左、新しい値が右に正しく並びます。`scale_min` と `scale_max` に `FLT_MAX` を渡すとデータの範囲から自動で決めます。配列でなくコールバックで値を返す版もあります。`Value(prefix, v)` は「prefix: 値」を 1 行で出す小さな補助関数です。リング バッファの考え方は[フレーム時間の設計](../../optimize/frame-budget.md)にもあります。本格的なグラフが要るなら ImPlot などの拡張があります。

## メニュー {#menu}

メニューは `BeginMainMenuBar`（画面の上端）か `BeginMenuBar`（ウィンドウの中。ウィンドウに `ImGuiWindowFlags_MenuBar` が必要）の中に作ります。

```cpp
if (ImGui::BeginMainMenuBar()) {                       // 画面の上端に、全幅のメニュー バー
  if (ImGui::BeginMenu("ファイル")) {                  // 開いているときだけ true
    if (ImGui::MenuItem("保存", "Ctrl+S")) {           // 第 2 引数は、右に出す、ショートカットの表示だけ（実際のキー処理は別）
      Save();
    }
    if (ImGui::MenuItem("終了")) {
      quit = true;
    }
    ImGui::EndMenu();                                  // BeginMenu が true のときだけ
  }
  if (ImGui::BeginMenu("表示")) {
    ImGui::MenuItem("デバッグ", nullptr, &show_debug); // bool* を渡すと、チェック付きの項目になる
    ImGui::EndMenu();
  }
  ImGui::EndMainMenuBar();                             // BeginMainMenuBar が true のときだけ
}
```

`MenuItem(label, shortcut, selected, enabled)` の `shortcut` は**表示だけ**です。実際のキーの処理は自分で書くか `ImGui::Shortcut(ImGuiKey_S | ImGuiMod_Ctrl)` を使います。`enabled` を `false` にすると灰色で選べません。`BeginMenu(label, enabled)` も同様です。

## ツールチップ {#tooltip}

直前の部品にマウスを乗せたとき説明を出します。

```cpp
ImGui::Button("攻撃");
if (ImGui::IsItemHovered()) {                                  // マウスが直前の部品に乗っている
  ImGui::SetTooltip("敵に %d のダメージを与える", damage);       // 文字だけの簡易版。書式が使える
}

ImGui::Button("防御");
if (ImGui::BeginItemTooltip()) {                               // 乗ったとき、少し待ってから true（標準のホバー条件）
  ImGui::TextUnformatted("ダメージを半分にする");
  ImGui::Image(shield_icon, ImVec2(32, 32));                   // 画像や複数行も入れられる
  ImGui::EndTooltip();                                         // BeginItemTooltip が true のときだけ
}
ImGui::SetItemTooltip("1 ターンだけ有効");                      // BeginItemTooltip + Text の短縮形
```

`BeginTooltip()` と `EndTooltip()` は自由な内容を出す版で `BeginItemTooltip()` は、「直前の項目がホバーされているとき」の条件を含みます。`SetItemTooltip(fmt, ...)` はその文字だけの版です。ホバーの待ち時間は `style.HoverDelayNormal` などで決まります（[スタイルとテーマ](style.md)）。

## ポップアップとモーダル {#popup}

ポップアップは `OpenPopup(id)` で「開く」と記録し、`BeginPopup(id)` で中身を出します。`OpenPopup` は一度だけ呼びます（ボタンが押された瞬間など）。`BeginPopup` は毎フレーム呼びます。

```cpp
if (ImGui::Button("削除")) {
  ImGui::OpenPopup("確認");                                    // 開く（押された 1 フレームだけ呼ぶ）
}

// モーダル: 閉じるまで、後ろのウィンドウを操作できない
if (ImGui::BeginPopupModal("確認", nullptr, ImGuiWindowFlags_AlwaysAutoResize)) {
  ImGui::Text("本当に削除しますか？");
  if (ImGui::Button("はい")) {
    Delete();
    ImGui::CloseCurrentPopup();                                // このポップアップを閉じる
  }
  ImGui::SameLine();
  if (ImGui::Button("いいえ")) {
    ImGui::CloseCurrentPopup();
  }
  ImGui::EndPopup();                                           // BeginPopup... が true のときだけ
}
```

`BeginPopup(id, flags)` は普通のポップアップです。外側をクリックすると閉じます。`BeginPopupModal(name, p_open, flags)` はモーダルで背景が暗くなります（`ImGuiCol_ModalWindowDimBg`）。`p_open` を渡すと閉じるボタンが付きます。`IsPopupOpen(id, flags)` で開いているかを調べられます。

右クリックのメニューには `BeginPopupContextItem()`（直前の項目）、`BeginPopupContextWindow()`（ウィンドウの空き領域）、`BeginPopupContextVoid()`（どのウィンドウでもない場所）があります。`OpenPopupOnItemClick(str_id, flags)` は直前の項目をクリックしたとき開くのを簡単にします。

```cpp
ImGui::Selectable(entity.name.c_str());
if (ImGui::BeginPopupContextItem()) {              // 直前の項目を、右クリックしたときに開く
  if (ImGui::MenuItem("複製")) { Duplicate(entity); }
  if (ImGui::MenuItem("削除")) { Remove(entity); }
  ImGui::EndPopup();
}
```

`ImGuiPopupFlags_` の値は次のとおりです。`MouseButtonLeft`・`MouseButtonRight`（既定）・`MouseButtonMiddle` はどのボタンで開くかです。1 つだけ指定できます。1.92.6 で既定のボタンが変わったと `imgui.h` にあるので、版を確かめてください。`NoReopen` はすでに開いているポップアップを開き直しません。`NoOpenOverExistingPopup` は同じ階層にポップアップがあるとき開きません。`NoOpenOverItems` は `BeginPopupContextWindow` で項目の上では開きません。`AnyPopupId` と `AnyPopupLevel` と `AnyPopup` は `IsPopupOpen` で、ID や階層を問わずに調べます。

ポップアップの ID は開いた場所の ID スタックの影響を受けます。`OpenPopup` と `BeginPopup` の間に `PushID` が挟まると、別の ID になり開きません。

## テーブル {#table}

表形式の表示です。列の幅の変更、並べ替えスクロール、ソートができます。

```cpp
ImGuiTableFlags flags = ImGuiTableFlags_Borders |         // 全部の罫線
                        ImGuiTableFlags_RowBg |           // 行ごとの背景色（縞模様）
                        ImGuiTableFlags_Resizable |       // 列の境界をドラッグして、幅を変えられる
                        ImGuiTableFlags_ScrollY |         // 縦スクロール（ヘッダーを固定できる）
                        ImGuiTableFlags_Sortable;         // ヘッダーのクリックでソート

if (ImGui::BeginTable("enemies", 3, flags, ImVec2(0, 200))) {   // id, 列数, フラグ, 外側の大きさ（高さ 200）
  ImGui::TableSetupScrollFreeze(0, 1);                          // 左 0 列、上 1 行（ヘッダー）を固定
  ImGui::TableSetupColumn("名前");                              // 既定: 残りの幅を分け合う
  ImGui::TableSetupColumn("HP", ImGuiTableColumnFlags_WidthFixed, 60.0f);  // 幅 60 ピクセルに固定
  ImGui::TableSetupColumn("位置");
  ImGui::TableHeadersRow();                                     // ヘッダー行を出す（ソートの操作もここ）

  for (const Enemy& e : enemies) {
    ImGui::TableNextRow();                                      // 次の行へ
    ImGui::TableNextColumn();                                   // 1 列目
    ImGui::TextUnformatted(e.name.c_str());
    ImGui::TableNextColumn();                                   // 2 列目
    ImGui::Text("%d", e.hp);
    ImGui::TableNextColumn();                                   // 3 列目
    ImGui::Text("%.1f, %.1f", e.x, e.y);
  }
  ImGui::EndTable();                                            // BeginTable が true のときだけ
}
```

`imgui.h` に書かれた呼び出しの流れは次の 5 段階です。

1. `BeginTable()` を呼びます。`false` が返ったら `EndTable()` を呼ばずに次へ進みます。
2. 必要なら `TableSetupColumn()` と `TableSetupScrollFreeze()` を呼びます。
3. 必要なら `TableHeadersRow()` か `TableAngledHeadersRow()`（斜めのヘッダー。最初の行でなければなりません）を呼びます。
4. セルを埋めます。`TableNextRow()` と `TableSetColumnIndex(n)` の組、または `TableNextColumn()`（最後の列の次は自動で次の行に進みます）です。
5. `EndTable()` を呼びます。

`TableNextRow()` の後に列を選ばずに部品を出すと文字が見えなくなります。必ず `TableNextColumn()` か `TableSetColumnIndex(n)` を呼びます。

### テーブルのフラグ（ImGuiTableFlags_）

`BeginTable(str_id, columns, flags, outer_size, inner_width)` の `flags` です。機能のフラグから説明します。`Resizable` は列の境界のドラッグで幅を変えられます。`Reorderable` はヘッダーのドラッグで列を並べ替えられます。`Hideable` はヘッダーの右クリック メニューで列の表示を切り替えられます。`Sortable` はヘッダーのクリックでソートします。`NoSavedSettings` は `.ini` に列の状態を保存しません。`ContextMenuInBody` はヘッダー以外でも右クリックでメニューを出します。

見た目のフラグです。`RowBg` は行の背景を縞にします。罫線は `BordersInnerH`（内側の横）、`BordersOuterH`（外側の横）、`BordersInnerV`（内側の縦）、`BordersOuterV`（外側の縦）の 4 つの組み合わせで、まとめて `BordersH`・`BordersV`・`BordersInner`・`BordersOuter`・`Borders` があります。`NoBordersInBody` と `NoBordersInBodyUntilResize` は本体の罫線を消します（alpha の機能です）。

列の幅の決め方のフラグは 4 つのうち 1 つを選びます。`SizingFixedFit` は内容に合わせた固定幅、`SizingFixedSame` は全列が同じ固定幅、`SizingStretchProp` は幅に比例した伸び縮み `SizingStretchSame` は全列が同じ割合で伸び縮みします。`Resizable` の有無や `ScrollX` で既定が変わります。

そのほかです。`NoHostExtendX` と `NoHostExtendY` は外側の枠が利用できる領域を超えて広がらないようにします。`NoKeepColumnsVisible` は横スクロールで列が見えなくなっても、そのままにします。`PreciseWidths` は列の幅の端数を精密に計算します。`NoClip` はセルのクリップをしません。`PadOuterX`・`NoPadOuterX`・`NoPadInnerX` は左右の余白の指定です。`ScrollX` と `ScrollY` はスクロールを有効にします。`SortMulti` は Shift+クリックで、複数の列のソートを許可します。`SortTristate` は昇順・降順・なしの 3 つを巡回します。`HighlightHoveredColumn` はマウスが乗った列をハイライトします。

### 列の設定（ImGuiTableColumnFlags_）

`TableSetupColumn(label, flags, init_width_or_weight, user_id)` の `flags` です。`Disabled` は列を完全に使わない（メニューにも出ない）ようにします。`DefaultHide` は最初は隠します。`DefaultSort` は最初のソートの列です。`WidthStretch` は伸縮、`WidthFixed` は固定幅で `init_width_or_weight` がそれぞれ重みと幅になります。`NoResize` はその列の幅の変更を禁止します。`NoReorder` は並べ替えを禁止します。`NoHide` は隠せなくします。`NoClip` はその列のクリップをしません。`NoSort`・`NoSortAscending`・`NoSortDescending` はソートを禁止します。`NoHeaderLabel` はヘッダーの文字を出しません（アイコンの列などで使います）。`NoHeaderWidth` はヘッダーの文字を列の幅の計算に入れません。`PreferSortAscending` と `PreferSortDescending` は最初のクリックの向きです。`IndentEnable` と `IndentDisable` はその列の字下げを決めます。`AngledHeader` は斜めのヘッダーにします。

`TableGetColumnFlags()` で読む状態のフラグもあります。`IsEnabled`（有効）、`IsVisible`（見えている）、`IsSorted`（ソートされている）、`IsHovered`（ホバーされている）です。

### ソート

`Sortable` を付けるとヘッダーのクリックで、ソートの指定が変わります。`TableGetSortSpecs()` で受け取り `SpecsDirty` が `true` のときだけ並べ直します。

```cpp
if (ImGuiTableSortSpecs* specs = ImGui::TableGetSortSpecs()) {   // ソートが無効なら nullptr
  if (specs->SpecsDirty) {                                       // 指定が変わったフレームだけ
    std::sort(enemies.begin(), enemies.end(), [specs](const Enemy& a, const Enemy& b) {
      for (int n = 0; n < specs->SpecsCount; ++n) {              // 優先順位の順に比べる
        const ImGuiTableColumnSortSpecs& s = specs->Specs[n];
        int delta = 0;
        switch (s.ColumnUserID) {                                // TableSetupColumn の user_id（列の番号の代わり）
          case 0: delta = a.name.compare(b.name); break;
          case 1: delta = (a.hp > b.hp) - (a.hp < b.hp); break;
        }
        if (delta != 0) {
          return s.SortDirection == ImGuiSortDirection_Ascending ? delta < 0 : delta > 0;
        }
      }
      return false;
    });
    specs->SpecsDirty = false;                                   // 処理したら false に戻す
  }
}
```

ポインターはフレームをまたいで持たず `BeginTable` の外でも使いません。このコードは**コンパイルして確かめていません**。

### 行・セルの背景色

`TableSetBgColor(target, color, column_n)` は行やセルの背景を変えます。`ImGuiTableBgTarget_RowBg0` と `RowBg1` は行の背景（0 が下の層、1 が選択用の上の層）、`CellBg` は最前面のセル背景です。`TableSetupColumn` の後、行の中で呼びます。`TableNextRow(row_flags, min_row_height)` の `ImGuiTableRowFlags_Headers` はヘッダー行の印です。

`TableGetColumnCount()`・`TableGetColumnIndex()`・`TableGetRowIndex()`・`TableGetColumnName(n)`・`TableSetColumnEnabled(n, bool)`・`TableGetHoveredColumn()` は状態を調べたり変えたりする関数です。

### 大量の行：ImGuiListClipper {#clipper}

数千行を毎フレーム全部描くと重くなります。`ImGuiListClipper` は見えている行だけを描く道具です。

```cpp
ImGuiListClipper clipper;
clipper.Begin((int)enemies.size());                 // 全部の行数を教える。行の高さは、最初の行から推測する
while (clipper.Step()) {                            // 見える範囲を、段階的に返す
  for (int i = clipper.DisplayStart; i < clipper.DisplayEnd; ++i) {   // 見える範囲だけ
    ImGui::TableNextRow();
    ImGui::TableNextColumn();
    ImGui::TextUnformatted(enemies[i].name.c_str());
  }
}
```

全部の行が同じ高さであることが前提です。行ごとに高さが違うときは使えません。

## ドラッグ アンド ドロップ {#dragdrop}

部品を別の部品にドラッグして落とす操作を 2 つの部分で作ります。ドラッグを始められる側（ソース）と落とせる側（ターゲット）です。

```cpp
// ソース: アイテムのスロット
ImGui::Button(item.name.c_str(), ImVec2(64, 64));
if (ImGui::BeginDragDropSource(ImGuiDragDropFlags_None)) {          // ドラッグが始まったとき true
  ImGui::SetDragDropPayload("ITEM", &item_index, sizeof(int));      // 種類名（32 文字まで）と、中身のコピー
  ImGui::Text("%s", item.name.c_str());                             // ドラッグ中にマウスに付いて出る見た目
  ImGui::EndDragDropSource();
}

// ターゲット: 装備のスロット
ImGui::Button("装備", ImVec2(64, 64));
if (ImGui::BeginDragDropTarget()) {                                 // 直前の部品が、落とし先になる
  if (const ImGuiPayload* p = ImGui::AcceptDragDropPayload("ITEM")) {   // 種類が合う中身が、落とされたときだけ
    int dropped = *(const int*)p->Data;                             // 中身は、コピーされた領域
    Equip(dropped);
  }
  ImGui::EndDragDropTarget();
}
```

`SetDragDropPayload(type, data, size)` の `type` は 32 文字までで、`_` で始まる名前は ImGui 用に予約されています。`data` は**コピー**されます。ポインターを渡すとポインターの値がコピーされます。`ImGuiDragDropFlags_` はソース側に `SourceNoPreviewTooltip`（プレビューを出さない）、`SourceNoDisableHover`、`SourceNoHoldToOpenOthers`（ドラッグ中のホバーでツリーを開かない）、`SourceAllowNullID`（ID のない部品を許可）、`SourceExtern`（ImGui の外から）、`PayloadAutoExpire`、`PayloadNoCrossContext`、`PayloadNoCrossProcess` があります。ターゲット側には `AcceptBeforeDelivery`（離す前に `true`）、`AcceptNoDrawDefaultRect`、`AcceptNoPreviewTooltip`、`AcceptDrawAsHovered`、`AcceptPeekOnly` があります。

## 無効にする {#disabled}

`BeginDisabled(disabled)` と `EndDisabled()` は囲んだ部品を操作できなくし、薄く表示します。入れ子にできます。

```cpp
ImGui::BeginDisabled(!can_attack);     // true を渡すと、無効になる
ImGui::Button("攻撃");
ImGui::EndDisabled();
```

薄さは `style.DisabledAlpha` です。ツールチップは影響を受けません。

## 参考資料

- Dear ImGui `imgui.h`（Widgets の各節、`ImGuiTreeNodeFlags_`・`ImGuiSelectableFlags_`・`ImGuiComboFlags_`・`ImGuiInputTextFlags_`・`ImGuiColorEditFlags_`・`ImGuiSliderFlags_`・`ImGuiPopupFlags_`・`ImGuiTableFlags_`・`ImGuiTableColumnFlags_`・`ImGuiMultiSelectFlags_`・`ImGuiDragDropFlags_`）。版は 1.93.2 WIP でした。
- `ImGuiInputTextCallbackData` の宣言は `imgui.h` の全文を読みました。`misc/cpp/imgui_stdlib.cpp` の `InputText(std::string*)` の実装も読みました。
- 読んでいないもの: `imgui_demo.cpp` の全文、`ImGuiSelectionBasicStorage` の宣言、`ImGuiListClipper` の宣言の詳細。そのため、複数選択のコードとソート指定のメンバー名は私の知識に基づいた書き方で、ヘッダーの原文では確かめていません。`ImPlot` は解説していません。
- 表示のコードは**コンパイルして確かめていません**。

## よくあるミス

??? failure "同じラベルのボタンが複数あり 1 つしか反応しない"
    ID が重なっています。`PushID` か `##` で ID を変えます。

??? failure "`BeginCombo` が `false` なのに `EndCombo` を呼ぶ"
    `true` のときだけ `End` を呼びます。`BeginTable`・`BeginMenu`・`BeginPopup`・`BeginTabBar` も同じです。`Begin` と `BeginChild` だけが必ず `End` を呼びます。

??? failure "ローカル変数をスライダーに渡して、値が戻る"
    ローカル変数は毎フレーム初期化されます。`static` かメンバー変数にします。

??? failure "`ImGui::Text(user_string)` でクラッシュする"
    `%` が書式として解釈されます。`TextUnformatted` か `Text("%s", ...)` にします。

??? failure "`DragFloat3(..., &v)` で、構造体が壊れる"
    `float` が連続して 3 つ並んでいる型の先頭だけに使います。`&v.x` と書き `v` のメンバーの並びを確かめます。

??? failure "大量の行を毎フレーム全部描いて遅い"
    `ImGuiListClipper` を使います。行の高さが同じであることが条件です。

??? failure "`InputText` で日本語を入れると、途中で切れる"
    UTF-8 の日本語は 1 文字 3 バイトです。バッファの大きさが足りません。`std::string` を使うかバッファを広げます。

??? failure "テーブルで、セルの文字が見えない"
    `TableNextRow()` の後に `TableNextColumn()` か `TableSetColumnIndex(n)` を呼んでいません。

??? failure "日本語のラベルが `?` になる"
    日本語フォントが必要です（[フォント](fonts.md)）。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 部品は関数 1 回で、描画と入力を行う。戻り値は変更・クリックされたか。値はポインターで渡す
    - [x] 調整は `DragFloat`、範囲があれば `SliderFloat`。`Vector3` は `DragFloat3(&v.x)`
    - [x] 文字列には `std::string` 版（`imgui_stdlib.h`）。ユーザーの文字列は `TextUnformatted`
    - [x] ラベルが ID。重なるなら `##`、`###`、`PushID` を使う
    - [x] `Begin...` が `true` のときだけ `End...` を呼ぶ。例外は `Begin` と `BeginChild`
    - [x] ポップアップは `OpenPopup` で開き `BeginPopup...` で出す。右クリックは `BeginPopupContextItem`
    - [x] 表は `BeginTable`。行が多いなら `ImGuiListClipper`。ドラッグ アンド ドロップはソースとターゲットの組

## 関連ページ

- [Dear ImGui](index.md)
- [レイアウトとウィンドウ](layout.md)
- [スタイルとテーマ](style.md)
- [テクスチャと画像](textures.md)
- [日本語フォントとアイコン](fonts.md)
- [関数早見表](reference/widgets.md)
- [ゲームでのデバッグ画面](debug-ui.md)
- [FAQ（つまずきの解決）](faq.md)
