---
title: キー・マウス・ショートカットの入力
tags:
  - 外部ライブラリ
  - GUI
---

# キー・マウス・ショートカットの入力

エディターを作るとすぐにこういう要望が出ます。Ctrl+S で保存したい。Delete で選んだオブジェクトを消したい。ただしテキスト欄に文字を打っている最中は、Delete は文字を消すためのキーなので、オブジェクトを消してはいけません。ImGui は `IsKeyPressed` のような生の入力を調べる関数のほかに「いまこのキーは誰のものか」を整理して答えてくれる `Shortcut` という関数を持っています。このページはキーとマウスとゲームパッドの入力を ImGui でどう調べるかを、`imgui.h` の `ImGuiKey` の一覧から順に説明します。

!!! tip "ポイント"
    キーの種類は `ImGuiKey_` の列挙 1 つで、キーボード・ゲームパッド・マウスのボタンまで全部を表します。押したかどうかは `IsKeyPressed`、持続は `IsKeyDown` で調べますが編集操作のショートカットは `Shortcut` を使うのが基本です。フォーカスのあるウィンドウや操作中の部品にキーを正しく振り分けてくれます。

!!! info "このページを読む前に"
    - [仕組みと最小のコード](basics.md)（`ImGuiIO` と入力をゲームと ImGui で分ける `WantCaptureKeyboard`）
    - [バックエンドと例](backends.md)（キーの入力を ImGui に渡すのはバックエンドの仕事です）

基準は **Dear ImGui 1.92 以降**です。読んだのは `imgui.h`（版の表記は `1.93.2 WIP`）の `ImGuiKey`・`ImGuiInputFlags_`・`ImGuiMouseButton_`・`ImGuiMouseCursor_`・`ImGuiMouseSource`・`ImGuiKeyData`・`ImGuiIO` の入力まわりと、`Inputs Utilities` の各関数のコメントです。ここのコードはコンパイルして確かめていません。

## ImGuiKey：すべての入力を表す列挙 {#imguikey}

1.87（2022 年 2 月）より前の ImGui は、キーを OS やバックエンドごとの番号（Win32 なら `VK_` の値）で扱っていました。そのため `io.KeyMap[]` という変換表を自分で用意する必要がありました。1.87 で `ImGuiKey` の列挙に一本化されて、1.91.5（2024 年 11 月）で古い番号の扱いは完全になくなりました。今の `ImGuiKey` の値は 512 から始まります。0 から 511 までは昔の番号の名残として使われないまま空いています。

ここで覚えておきたい違いが 1 つあります。`ImGuiKey` は**物理的なキー**の名前で、入力された**文字**ではありません。日本語入力でも Shift を押した `!` でもキーとしては `ImGuiKey_1` です。文字は `io.AddInputCharacter()` で別の経路から渡され `InputText` などが受け取ります。ゲームの移動に WASD を使うなら `ImGuiKey_W` などを調べれば十分で、文字の入力は気にしなくて構いません。ただし名前は標準的な US 配列のキーを基準にしているので、別の配列のキーボードではキーに印字された文字と一致しないことがあります。

### キーボード

文字のキーは `ImGuiKey_A` から `ImGuiKey_Z`、数字は `ImGuiKey_0` から `ImGuiKey_9`、ファンクションキーは `ImGuiKey_F1` から `ImGuiKey_F24` です。数字のキーパッドは `ImGuiKey_Keypad0` から `ImGuiKey_Keypad9` で、記号は `KeypadDecimal`・`KeypadDivide`・`KeypadMultiply`・`KeypadSubtract`・`KeypadAdd`・`KeypadEnter`・`KeypadEqual` があります。

編集に使うキーは次のとおりです。

- 移動: `Tab`、`LeftArrow`、`RightArrow`、`UpArrow`、`DownArrow`、`PageUp`、`PageDown`、`Home`、`End`
- 編集: `Insert`、`Delete`、`Backspace`、`Space`、`Enter`、`Escape`
- 修飾キー: `LeftCtrl`、`LeftShift`、`LeftAlt`、`LeftSuper`、`RightCtrl`、`RightShift`、`RightAlt`、`RightSuper`、`Menu`
- 記号: `Apostrophe`（`'`）、`Comma`（`,`）、`Minus`（`-`）、`Period`（`.`）、`Slash`（`/`）、`Semicolon`（`;`）、`Equal`（`=`）、`LeftBracket`（`[`）、`Backslash`（`\`）、`RightBracket`（`]`）、`GraveAccent`（`` ` ``）
- ロック類: `CapsLock`、`ScrollLock`、`NumLock`、`PrintScreen`、`Pause`
- そのほか: `AppBack`・`AppForward`（ブラウザーの戻る・進むに当たる一部のキーボードやマウスにあるキー）、`Oem102`（US 配列にないバックスラッシュの位置の追加キー）

`Super` は Windows キー（macOS では Ctrl）です。`ImGuiKey_None` は 0 で「キーなし」を表します。

### ゲームパッド

ゲームパッドのボタンもキーの列挙に入っています。値は XBOX・Switch・PlayStation のどれでも同じ位置のボタンを同じ名前で扱います。ヘッダーのコメントによる対応とナビゲーションで割り当てられる動作は次のとおりです（アナログの値は 0.0 から 1.0 です）。

- `GamepadStart`: メニュー（XBOX）、+（Switch）、Options（PS）
- `GamepadBack`: View、-、Share
- `GamepadFaceLeft`: X、Y、□。メニューの切り替え。押し続けると「ウィンドウ操作モード」（ウィンドウの移動・リサイズ・フォーカス切り替え）になる
- `GamepadFaceRight`: B、A、○。キャンセル・閉じる
- `GamepadFaceUp`: Y、X、△。コンテキスト メニューを開く
- `GamepadFaceDown`: A、B、×。決定・開く・切り替え。テキスト入力のときは 0.6 秒押し続けると決定（画面キーボードにつなぐ用途）
- `GamepadDpadLeft`・`Right`・`Up`・`Down`: 十字キー。移動・値の調整。ウィンドウ操作モードではウィンドウの移動やリサイズ
- `GamepadL1`・`GamepadR1`: 値の調整を遅く・速く。ウィンドウ操作モードでは前・次のウィンドウにフォーカス
- `GamepadL2`・`GamepadR2`: トリガー（アナログ）
- `GamepadL3`・`GamepadR3`: スティックの押し込み
- `GamepadLStickLeft`・`Right`・`Up`・`Down`: 左スティックを 4 方向のキーとして見たもの（アナログ）。ウィンドウ操作モードではウィンドウの移動
- `GamepadRStickLeft`・`Right`・`Up`・`Down`: 右スティック（アナログ）

アナログの値を読むときは `GetKeyData`（内部）ではなく、`io.KeysData[key - ImGuiKey_NamedKey_BEGIN].AnalogValue` を見ます。デッドゾーンの処理はバックエンドの責任で、ImGui 側では行いません（`AddKeyAnalogEvent` のコメントによる）。公式サイトにコントローラーの割り当て図（PNG と PSD）が置かれています。

### マウスのボタンとホイール

`ImGuiKey_MouseLeft`・`MouseRight`・`MouseMiddle`・`MouseX1`・`MouseX2`・`MouseWheelX`・`MouseWheelY` はマウスの状態を**キーの API から読むための別名**です。`io.AddMouseButtonEvent()` で渡した値が自動でここにも書かれます。「マウスのボタンもキーボードのキーも同じ入力」として扱う入力マッピングの画面を作るときや、`SetItemKeyOwner(ImGuiKey_MouseWheelY)`（後の節）のようにキーの所有権をマウスホイールにも適用したいときに使います。普通にクリックを調べるならあとで説明する `IsMouseClicked` などで足ります。

### 修飾キー ImGuiMod_ {#mods}

`ImGuiMod_Ctrl`、`ImGuiMod_Shift`、`ImGuiMod_Alt`、`ImGuiMod_Super` は修飾キーを表す値です。値はそれぞれ `1 << 12`、`1 << 13`、`1 << 14`、`1 << 15` で `ImGuiKey` の通常のキー（512 以上でビットが重ならない範囲）と OR で組み合わせられます。この組み合わせを `ImGuiKeyChord` と呼びます。

```cpp
ImGuiKeyChord save = ImGuiMod_Ctrl | ImGuiKey_S;                     // Ctrl+S
ImGuiKeyChord redo = ImGuiMod_Ctrl | ImGuiMod_Shift | ImGuiKey_Z;    // Ctrl+Shift+Z
// ImGuiKey_A | ImGuiKey_B   のように「通常のキー 2 つ」を組み合わせることはできない
```

OR で組み合わせてよいのは `ImGuiMod_` と 1 つの通常キーだけです。通常のキー同士を OR してはいけません（値が壊れます）。`ImGuiMod_Ctrl` は Windows では Ctrl キー、macOS では Cmd キーになります。macOS では `io.AddKeyEvent()` を呼ぶ時点で Cmd と Ctrl が入れ替えられるためです。そのため、移植を考えるなら `ImGuiKey_LeftCtrl` ではなく `ImGuiMod_Ctrl` を使うのが基本です。

修飾キーの値は `io.KeyCtrl`・`io.KeyShift`・`io.KeyAlt`・`io.KeySuper`（それぞれ `bool`）とまとめた `io.KeyMods`（`ImGuiMod_` のフラグの OR）にも書き込まれます。理屈の上では `ImGuiMod_Ctrl` は左右の Ctrl キーの論理和のはずですが、実際にはキーボード レイアウト・IME・固定キー機能・バックエンドの違いで、一致しないことがあります。ヘッダーのコメントは入力の割り当て画面のように全部のキーを監視するコードでは、`ImGuiMod_` を無視して実際のキー（`LeftCtrl` と `RightCtrl`）を見るほうが安全だと書いています。

`ImGuiMod_Mask_`（0xF000）は修飾ビット全体のマスクです。古い名前の `ImGuiMod_Shortcut`（1.90.7 で削除）や `ImGuiKey_ModCtrl`（1.89 で改名）は、今は使いません。

## キーを調べる関数 {#key-functions}

### IsKeyDown

```cpp
bool ImGui::IsKeyDown(ImGuiKey key);
```

そのキーが**押されている間**、毎フレーム `true` を返します。移動や視点の操作のように「押している間ずっと効く」入力に使います。

### IsKeyPressed

```cpp
bool ImGui::IsKeyPressed(ImGuiKey key, bool repeat = true);
```

キーが押された**瞬間のフレーム**で `true` を返します。`repeat` が `true`（既定）のときは押し続けると、`io.KeyRepeatDelay`（既定 0.275 秒）たってから `io.KeyRepeatRate`（既定 0.05 秒）ごとに `true` を返します。テキストエディターで文字キーを押し続けると連打になるのと同じ動作です。ジャンプのように「1 回の押下で 1 回だけ」にしたいときは `repeat` を `false` にします。

```cpp
if (ImGui::IsKeyPressed(ImGuiKey_Space, false)) Jump();     // 押した瞬間の 1 フレームだけ
if (ImGui::IsKeyDown(ImGuiKey_W)) player.MoveForward(dt);   // 押している間ずっと
```

フレームレートが低くてリピートの間隔より 1 フレームが長いときは、1 フレームの間に何回リピートしたかを `GetKeyPressedAmount()`（次の節）で数えられます。

### IsKeyReleased

```cpp
bool ImGui::IsKeyReleased(ImGuiKey key);
```

キーが離された瞬間のフレームで `true` を返します。長押しで溜めて離したら発射する、という操作に使います。

### GetKeyPressedAmount

```cpp
int ImGui::GetKeyPressedAmount(ImGuiKey key, float repeat_delay, float rate);
```

`IsKeyPressed` が使う `io.KeyRepeatDelay` と `io.KeyRepeatRate` の代わりに引数で渡した遅延と間隔で数えて、そのフレームに何回リピートが起きたかを返します。たいていは 0 か 1 ですが、`rate` が小さくて 1 フレームの `DeltaTime` のほうが長いときは 2 以上になります。ゲームでは「押している間、1 秒に 10 回の連射」のように ImGui の既定値とは別の間隔を使いたいときに便利です。

### IsKeyChordPressed

```cpp
bool ImGui::IsKeyChordPressed(ImGuiKeyChord key_chord);
```

`ImGuiMod_Ctrl | ImGuiKey_S` のような組み合わせが押された瞬間に `true` を返します。修飾キーの状態を比べたうえで `IsKeyPressed` を呼ぶだけの関数で、**副作用はありません**。フォーカスやテキスト入力との調整もしません。そのため、InputText に文字を打っている最中でも Ctrl+S が押されれば `true` になります。ヘッダーのコメントも通常は次の `Shortcut` を使うよう勧めています。

### GetKeyName

```cpp
const char* ImGui::GetKeyName(ImGuiKey key);
```

キーの英語名を返します。**デバッグ用**でファイルに保存したり文字列として比較したりするためのものではありません（名前は版によって変わる可能性があります）。入力の割り当て画面に表示する名前は自分の表を用意するほうが確実です。

### SetNextFrameWantCaptureKeyboard

```cpp
void ImGui::SetNextFrameWantCaptureKeyboard(bool want_capture_keyboard);
```

次のフレームの `io.WantCaptureKeyboard` を上書きします。ImGui の外の自作の部品がキーを使っているので、ゲーム側にキーを渡さないでほしいというときに使います。`SetNextFrameWantCaptureMouse` もマウスについて同じ動作をします。`WantCaptureXxx` の読み方は [基本のページ](basics.md#capture) を見てください。

## Shortcut：誰のキーかを決める {#shortcut}

```cpp
bool ImGui::Shortcut(ImGuiKeyChord key_chord, ImGuiInputFlags flags = 0);
void ImGui::SetNextItemShortcut(ImGuiKeyChord key_chord, ImGuiInputFlags flags = 0);
```

`IsKeyChordPressed` は押されたかどうかだけを見ます。そのため、複数の場所が Ctrl+S を調べると、全員が同時に反応します。`Shortcut` は「そのキーの組み合わせを使いたい」と**経路（ルート）を登録**して、そのうちの 1 人だけに権利を与える関数です。

ヘッダーのコメントの例で説明します。

```text
親ウィンドウ  -> Shortcut(Ctrl+S) を呼ぶ     親がフォーカスされているとき、親が受け取る
  子 1        -> Shortcut(Ctrl+S) を呼ぶ     子 1 がフォーカスされているとき、子 1 が受け取る（親より優先）
  子 2        -> 呼ばない                     子 2 がフォーカスされているとき、親が受け取る
```

深い（内側の）ウィンドウが優先され呼び出しの順番に結果は依存しません。親より先に子が呼んでも後に呼んでも同じ結果になります。他人が書いたコードや大きなプログラムに組み込むときこの性質のおかげで、ショートカットの競合を気にせずに済みます。登録された経路は Metrics ウィンドウの `Inputs` タブで見られます。

使い方は 1 行です。

```cpp
if (ImGui::Shortcut(ImGuiMod_Ctrl | ImGuiKey_S)) Save();    // フォーカスのあるウィンドウの中で Ctrl+S
if (ImGui::Shortcut(ImGuiKey_Delete, ImGuiInputFlags_Repeat)) DeleteSelected();  // 押し続けでリピート
```

`SetNextItemShortcut` は次に出す部品（ボタンなど）にショートカットを結びつけます。ショートカットが押されるとその部品がクリックされたのと同じに扱われます。`ImGuiInputFlags_Tooltip` を付けるとホバーしたときにショートカット名のツールチップが出ます（beta）。

```cpp
ImGui::SetNextItemShortcut(ImGuiMod_Ctrl | ImGuiKey_O, ImGuiInputFlags_Tooltip);
if (ImGui::Button("開く")) OpenFile();       // Ctrl+O でも、クリックでも、ここが true になる
```

### ImGuiInputFlags_ {#inputflags}

`Shortcut` と `SetNextItemShortcut` の第 2 引数のフラグです。`InputText` の `ImGuiInputTextFlags` と名前が似ていますが、別物です。経路の方針（`Route...`）は**1 つだけ**選びます。

`ImGuiInputFlags_Repeat`（値は 1 で固定）はリピートを有効にします。押し続けている間、`io.KeyRepeatDelay` のあと `io.KeyRepeatRate` ごとに `true` を返します。既存の `IsKeyPressed` はこれが既定で `IsMouseClicked` は既定で無効という違いがあります。

`ImGuiInputFlags_RouteFocused`（既定）はフォーカスのあるウィンドウの連なりに経路を渡します。一番内側のフォーカスされたウィンドウが受け取り操作中の部品（テキスト欄など）があれば、そちらがウィンドウより優先されます。上の親子の例はこの方針の動きです。

`ImGuiInputFlags_RouteActive` は操作中の部品だけに渡します。部品が操作中でないときは誰にも渡りません。

`ImGuiInputFlags_RouteGlobal` は**どのウィンドウにフォーカスがあっても**効くグローバルなショートカットです。ただしフォーカスされたウィンドウか操作中の部品が同じキーを登録していれば、そちらが勝ちます。「Ctrl+S で保存」のようなどこにいても使いたい操作に向いています。

`ImGuiInputFlags_RouteAlways` は経路を登録せずキーを直接調べます。`IsKeyChordPressed` に近い動きです。

そのうえで、追加の指定が 4 つあります。

- `ImGuiInputFlags_RouteOverFocused`: グローバルの経路をフォーカスされた経路より優先します（操作中の部品がある場合を除く）。
- `ImGuiInputFlags_RouteOverActive`: グローバルの経路を操作中の部品よりも優先します。ヘッダーのコメントは使う機会はまずないと書いています。InputText が登録している Ctrl+A のようなあらゆる操作中の部品と衝突するからです。
- `ImGuiInputFlags_RouteUnlessBgFocused`: ImGui のウィンドウが 1 つもフォーカスされていない（背景やゲームの画面にフォーカスがある）ときは、グローバルの経路を適用しません。ゲームの画面の上に重ねるツールで、ゲームにキーを渡したいときに役立ちます。
- `ImGuiInputFlags_RouteFromRootWindow`: 経路をいまのウィンドウではなく、ルートのウィンドウの視点で評価します。

優先順位はヘッダーのコメントによると `RouteGlobal`+`OverActive` が最も強く、その次が `RouteActive` か（持ち主が操作中の部品なら）`RouteFocused`、次が `RouteGlobal`+`OverFocused`、次が（フォーカスのウィンドウの連なりの中での）`RouteFocused`、最後が普通の `RouteGlobal` です。

!!! note "MenuItem の shortcut 引数について"
    `MenuItem("保存", "Ctrl+S")` の第 2 引数は**表示するだけ**で、キーの処理はしません。実際の動作には `Shortcut` を併用します（[ウィジェット](widgets.md)）。

## キーの所有権：SetItemKeyOwner {#key-owner}

```cpp
bool ImGui::SetItemKeyOwner(ImGuiKey key);
```

直前の部品がホバーされているか操作中のときそのキーの持ち主をこの部品にします。持ち主が決まると同じキーを使う他の処理（スクロールなど）がそのキーを受け取れなくなります。所有権が設定されたら `true` を返します。ヘッダーのコメントの例ではボタンの上でマウスホイールを回しても、ウィンドウをスクロールさせたくないときに書きます。

```cpp
ImGui::Button("ホイールを横取りする領域");
if (ImGui::SetItemKeyOwner(ImGuiKey_MouseWheelY)) {   // ボタンの上にマウスがあるとき true
  zoom += ImGui::GetIO().MouseWheel * 0.1f;           // ホイールをズームに使う。ウィンドウはスクロールしない
}
```

この機能は `[BETA]` と書かれていて、ヘッダーに公開されているのはこの 1 つだけです。所有権に対応した `IsKeyPressed` などの拡張版は `imgui_internal.h` にありまだ公開 API ではありません。

## マウスを調べる関数 {#mouse}

ボタンの番号は `ImGuiMouseButton_Left`（0）、`ImGuiMouseButton_Right`（1）、`ImGuiMouseButton_Middle`（2）でヘッダーによると 0 が左・1 が右・2 が中央という対応は将来も変わりません。数字をそのまま書いてもよいことになっています。`ImGuiMouseButton_COUNT` は 5 で `MouseX1`・`MouseX2`（サイドボタン）まで含めた数です。

- `IsMouseDown(button)`: ボタンが押されている間、`true`。
- `IsMouseClicked(button, repeat = false)`: 押された瞬間の 1 フレームだけ `true`。`GetMouseClickedCount() == 1` と同じです。`repeat` を `true` にすると押し続けたときに `IsKeyPressed` のようにリピートします。
- `IsMouseReleased(button)`: 離された瞬間の 1 フレームだけ `true`。
- `IsMouseDoubleClicked(button)`: ダブルクリックの瞬間に `true`。`GetMouseClickedCount() == 2` と同じです。ダブルクリックの 1 回目のクリックでも `IsMouseClicked` は `true` になります（1 回目のクリックとダブルクリックを区別したいときの注意です）。
- `GetMouseClickedCount(button)`: クリックが連続した回数（1、2、3 …）をクリックの起きたフレームで返します。クリックのないフレームは 0 です。トリプルクリックの判定にも使えます。
- `IsMouseReleasedWithDelay(button, delay = -1)`: 離してから `delay` 秒たってから `true`。ダブルクリックを待ってシングルクリックを確定させるのに使います（`io.MouseDoubleClickTime` 以上の値を使う）。多用は勧められておらず代わりに `GetItemClickedCountWithSingleClickDelay()`（高水準の関数）を使うようヘッダーは書いています。
- `IsMouseHoveringRect(r_min, r_max, clip = true)`: 画面座標の矩形の上にマウスがあるか。フォーカスやウィンドウの重なりは考慮せずクリップの設定だけを考慮します。「この部品の上」は `IsItemHovered()` のほうが適しています。
- `IsMousePosValid(mouse_pos = nullptr)`: マウスの位置が有効かどうか。マウスがないことを `(-FLT_MAX, -FLT_MAX)` で表す約束なので、それかどうかを調べます。
- `IsAnyMouseDown()`: どれかのボタンが押されているか（将来廃止予定とヘッダーに書かれています）。
- `GetMousePos()`: `io.MousePos` と同じマウスの位置（画面座標）。
- `GetMousePosOnOpeningCurrentPopup()`: いま `BeginPopup` している中のポップアップを開いた瞬間のマウス位置。右クリックのメニューが出た場所に何かを置きたいときに使います（自分で位置を覚えておく手間が省けます）。
- `IsMouseDragging(button, lock_threshold = -1)`: ドラッグ中か。クリックした位置から一定距離（`io.MouseDragThreshold`、既定 6 ピクセル。`lock_threshold` を負にしたときの既定）動いて初めて `true` になります。クリックだけの操作との誤判定を防ぐためです。
- `GetMouseDragDelta(button = 0, lock_threshold = -1)`: クリックした位置からのずれ。ボタンを押している間か離した直後だけ値が入ります。しきい値を超えるまでは 0 を返します。
- `ResetMouseDragDelta(button = 0)`: ドラッグの基準点をいまのマウスの位置に取り直します。連続したドラッグで毎フレームの差分だけを使いたいときに読み取った直後に呼びます。

```cpp
// ビューポートの上で中ボタンをドラッグしてカメラを回す
if (ImGui::IsItemHovered() && ImGui::IsMouseDragging(ImGuiMouseButton_Middle)) {
  ImVec2 d = ImGui::GetMouseDragDelta(ImGuiMouseButton_Middle);   // ドラッグ開始からの移動量（ピクセル）
  camera.Rotate(d.x * 0.005f, d.y * 0.005f);                      // 0.005 は感度の一例（ラジアン/ピクセル）
  ImGui::ResetMouseDragDelta(ImGuiMouseButton_Middle);            // 次のフレームは、ここからの差分にする
}
```

### マウス カーソルの形 {#cursor}

```cpp
ImGuiMouseCursor ImGui::GetMouseCursor();
void ImGui::SetMouseCursor(ImGuiMouseCursor cursor_type);
```

ImGui が要求するカーソルの形（`GetMouseCursor`）をバックエンドが画面に反映します。自分の部品の上でカーソルを変えたいときは、フレームの間に `SetMouseCursor` を呼びます。`ImGuiBackendFlags_HasMouseCursors` が立っていないバックエンドや `ImGuiConfigFlags_NoMouseCursorChange` を設定したアプリでは反映されません。

`ImGuiMouseCursor_` の値は `None`（-1。カーソルを隠す）、`Arrow`（通常）、`TextInput`（InputText の上）、`ResizeAll`（ImGui は使わない。移動の矢印）、`ResizeNS`（水平な境界の上。上下の矢印）、`ResizeEW`（垂直な境界や列の上。左右の矢印）、`ResizeNESW`（ウィンドウの左下の角）、`ResizeNWSE`（ウィンドウの右下の角）、`Hand`（ImGui は使わない。リンクの上などに使う手の形）、`Wait`（処理待ち）、`Progress`（処理中だが操作はできる）、`NotAllowed`（禁止。丸に斜線）です。`COUNT` は個数を表すだけの値です。

`io.MouseDrawCursor`（既定 `false`）を `true` にすると、OS のカーソルではなく ImGui が自分でカーソルを描きます。ゲームのフルスクリーンで OS のカーソルが使えないとき（コンソール機など）に使います。

### 入力元：ImGuiMouseSource {#mouse-source}

`ImGuiMouseSource_Mouse`（本物のマウス）、`TouchScreen`（タッチ画面。ホバーがなく最初の押下の狙いが粗く、2 軸のホイールがありうる）、`Pen`（筆圧・磁気ペン。サンプリング間隔が短いことが多い）の 3 種類です。ImGui の内部はすべて「マウス」という用語で扱いますが、バックエンドは `io.AddMouseSourceEvent()` で入力元の種類を伝えられます。ImGui はタッチのときにドラッグのしきい値などを変えます。アプリがこの値を使う機会はタッチ操作を前提にした UI を作るときぐらいです。

## バックエンドが入力を渡す関数（ImGuiIO） {#io-add}

自作のバックエンドやゲームエンジンの入力システムから ImGui へ入力を渡すときは、`ImGuiIO` の `Add...` 関数を使います。1.87 より前の `io.MouseDown[]` や `io.KeysDown[]` に直接書く方法は使いません。この新しい方式はイベントを**キューに積み**、フレームごとに順番に処理するので、1 フレームの間にボタンを押して離してもクリックを落としません。

```cpp
ImGuiIO& io = ImGui::GetIO();
io.AddKeyEvent(ImGuiMod_Ctrl, ctrl_is_down);           // 修飾キーも AddKeyEvent で渡す
io.AddKeyEvent(ImGuiKey_S, s_is_down);                 // 押したとき true、離したとき false
io.AddKeyAnalogEvent(ImGuiKey_GamepadR2, down, 0.7f);  // アナログ。0.0 から 1.0。デッドゾーンは自分で処理
io.AddMousePosEvent(x, y);                             // 画面の左上が原点（ピクセル）。マウスがないときは -FLT_MAX を 2 つ
io.AddMouseButtonEvent(ImGuiMouseButton_Left, true);   // ボタンの上げ下げ
io.AddMouseWheelEvent(0.0f, 1.0f);                     // wheel_y > 0 で上にスクロール。wheel_x > 0 で左
io.AddMouseSourceEvent(ImGuiMouseSource_Pen);          // 入力元が変わったとき
io.AddFocusEvent(true);                                // アプリのウィンドウにフォーカスが入った・外れた
io.AddInputCharacter(L'あ');                           // 文字入力（キーとは別の経路）
```

`AddKeyEvent` に渡すキーは「翻訳済み」のキーです。たとえば `ImGuiKey_A` はユーザーが押した物理キーが US 配列で A の位置かではなく、ユーザーが「A」として使うキーを表します。`AddMousePosEvent` に `-FLT_MAX` を 2 つ渡すと「マウスがない」ことを表します（アプリにフォーカスがなく、マウスも上にないときなど）。`AddMouseWheelEvent` の符号に注意が要ります。上スクロールが正、下が負です。多くの OS のホイールの値と同じですが、自作するときに逆にしやすい所です。

文字の入力には 3 つの関数があります。`AddInputCharacter(unsigned int c)` は 1 文字、`AddInputCharacterUTF16(ImWchar16 c)` は UTF-16 の 1 単位（サロゲートペアの片方でもよい）、`AddInputCharactersUTF8(const char* str)` は UTF-8 の文字列を渡します。Win32 の `WM_CHAR` は UTF-16 なので、`AddInputCharacterUTF16` を使うのが自然です。

そのほか次の関数があります。

- `SetKeyEventNativeData(key, native_keycode, native_scancode, native_legacy_index = -1)`: キーに OS 固有のキーコードを関連づける任意の関数です。1.87 より前の `IsKeyDown(キー番号)` の呼び出しをまだ使っている古いコードとのつなぎ用です。新しいコードでは不要です。
- `SetAppAcceptingEvents(accepting_events)`: キー・マウス・文字の入力を受け付けるかの全体のスイッチです（既定 `true`）。OS のダイアログのように ImGui のウィンドウがキーを奪われる状態のとき、入力が溜まらないようにするのに使います。
- `ClearInputKeys()`: キーボードとゲームパッドの状態とそのフレームの文字入力を全部クリアします。キーを全部離したのと同じ状態にします。
- `ClearInputMouse()`: マウスの状態をクリアします。

`AddFocusEvent(false)` を受け取ると ImGui は内部で `ClearInputKeys()` と `ClearInputMouse()` を呼びます。アプリのウィンドウからフォーカスが外れたとき押したままのキーが「押しっぱなし」で残るのを防ぐためです。この処理を無効にしたいときはデバッグ用の `io.ConfigDebugIgnoreFocusLoss`（既定 `false`）があります。

## ImGuiIO の入力まわりの設定 {#io-config}

入力の動作を決めるフィールドを既定値つきで書きます。値は `imgui.h` のコメントによります。

### ナビゲーション（キーボードとゲームパッドの操作）

`ImGuiConfigFlags_NavEnableKeyboard` と `ImGuiConfigFlags_NavEnableGamepad` を `io.ConfigFlags` に立てると、Tab・矢印・ゲームパッドで部品を移動できます。そのときの細かな動作を決める設定が次のとおりです。

`ConfigNavSwapGamepadButtons`（既定 `false`）は決定とキャンセル（A と B）のボタンを入れ替えます。日本のゲーム機のように決定を右のボタンにするレイアウトに合わせたいときに使います。

`ConfigNavMoveSetMousePos`（既定 `false`）はキーボードやゲームパッドで部品を移動したときマウス カーソルもその位置に動かします（`io.MousePos` を更新して、`io.WantSetMousePos` を `true` にします）。テレビやコンソール機のように仮想のマウスを動かすのが大変な環境で役立ちます。OS のマウス位置を動かすにはバックエンドが `ImGuiBackendFlags_HasSetMousePos` を立てている必要があります。

`ConfigNavCaptureKeyboard`（既定 `true`）はナビゲーションが有効なとき `io.WantCaptureKeyboard` を `true` にします。ゲームにキーを渡さないための設定です。

`ConfigNavEscapeClearFocusItem`（既定 `true`）は Escape キーでフォーカスされた部品とナビゲーションのハイライトを消します。`false` にするとハイライトを出したままにできます。`ConfigNavEscapeClearFocusWindow`（既定 `false`）は Escape でウィンドウのフォーカスまで外します（前の設定を含む、上位の動作です）。

`ConfigNavCursorVisibleAuto`（既定 `true`）は方向キーで操作したときナビゲーションのカーソル（枠）を出し、マウスをクリックしたときに隠します。`ConfigNavCursorVisibleAlways`（既定 `false`）は常に出し続けます。

### 部品の動作

`ConfigInputTrickleEventQueue`（既定 `true`）は同じフレームに届いたイベント（たとえばボタンの押下と解放）を、複数のフレームに分けて処理します。フレームレートが低いとき短いクリックを取りこぼさないための仕組みです。

`ConfigInputTextCursorBlink`（既定 `true`）は InputText のカーソルの点滅です。点滅が気になる人のために切れます。`ConfigInputTextEnterKeepActive`（既定 `false`、beta）は 1 行の InputText で Enter を押したとき部品をアクティブなままにして全文を選択します（Ctrl+Enter か Shift+Enter なら通常どおり終了します）。チャット欄のように続けて入力する欄で便利です。

`ConfigDragClickToInputText`（既定 `false`、beta）は `DragFloat` などを動かさずにクリックして離しただけで、テキスト入力に切り替えます。標準では Ctrl+クリックで切り替わります。キーボードのない機器（タッチなど）には向きません。

`ConfigWindowsResizeFromEdges`（既定 `true`）はウィンドウの縁と左下の角からのリサイズを許します。使うには `ImGuiBackendFlags_HasMouseCursors` が望ましいです（カーソルの形が変わるため）。`ConfigWindowsMoveFromTitleBarOnly`（既定 `false`）を `true` にすると、ウィンドウの移動をタイトルバーからだけに限ります。ウィンドウの中の空いた所をドラッグしたときにウィンドウが動いてほしくない画面（ノードエディターの背景など）で使います。`ConfigWindowsCopyContentsWithCtrlC`（既定 `false`、experimental）は Ctrl+C でフォーカスされたウィンドウの内容をクリップボードにコピーします。入れ子の `Begin` と `End` に問題があり出力の質も一定でないとヘッダーに注意が書かれています。`ConfigScrollbarScrollByPage`（既定 `true`）はスクロールバーのつまみの外をクリックしたときページ単位で動かします（`false` ならクリックした位置へ飛ぶ。`true` のときは Shift+クリックで飛べます）。

`ConfigMacOSXBehaviors`（macOS では既定 `true`）は Cmd と Ctrl を入れ替えテキスト編集のカーソル移動を Alt で行い、行頭・行末を Cmd+矢印にするなど macOS 風の動作にまとめて切り替えます。

### 時間と距離

- `MouseDoubleClickTime`（既定 0.30 秒）: 連続するクリックをダブルクリックと見なす間隔。
- `MouseDoubleClickMaxDist`（既定 6 ピクセル）: ダブルクリックと見なす位置のずれの上限。
- `MouseSingleClickDelay`（既定 0.60 秒）: `GetItemClickedCountWithSingleClickDelay()` や `IsMouseReleasedWithDelay()` が使う待ち時間。`MouseDoubleClickTime` より大きくします。
- `MouseDragThreshold`（既定 6 ピクセル）: ドラッグと見なすための最小の移動距離。
- `KeyRepeatDelay`（既定 0.275 秒）: キーを押し続けてからリピートが始まるまでの時間。
- `KeyRepeatRate`（既定 0.050 秒）: リピートの間隔（1 秒に 20 回）。

これらは部品の見た目ではなく操作の感触を決める値なので、`ImGuiStyle` ではなく `ImGuiIO` に置かれています。

## ImGuiKeyData：内部の記録 {#keydata}

`io.KeysData[]` はすべてのキーの状態の配列です。要素は `ImGuiKeyData` で `Down`（押されているか）、`DownDuration`（押されている時間。負なら押されていない 0 なら押された瞬間、正なら押し続けている秒数）、`DownDurationPrev`（前のフレームの値）、`AnalogValue`（ゲームパッドの 0.0 から 1.0）を持ちます。添字は `key - ImGuiKey_NamedKey_BEGIN` です。ヘッダーはこの配列を直接読まず `IsKeyDown` などの関数を使うよう書いています。1.87 より前に `io.KeysDownDuration[]` を使っていたコードも `IsKey...` の関数に移るよう指示されています。

全部のキーを走査して入力の割り当て画面を作るときは、`ImGuiKey_NamedKey_BEGIN` から `ImGuiKey_NamedKey_END` の範囲を回します。ただし範囲の最後の方には修飾キーの保存用に予約された内部のキー（`ImGuiKey_ReservedForModCtrl` など）が含まれるので、表示するときは飛ばします。

## ゲームでの使いどころ {#game}

ゲームのデバッグ画面でキーを調べるときの方針をまとめます。

- ゲーム自体の入力（移動・ジャンプ）は、ゲーム側のキー入力で調べます。ImGui の `IsKeyDown` で調べると、ImGui が使っていないキーでも ImGui が先に Tab などを奪ったときに動かなくなることがあります。必ず `io.WantCaptureKeyboard` を見て立っているときはゲームに渡さないようにします。
- デバッグ用のホットキー（F1 でデバッグ画面を出す F5 で再読み込みなど）は、`Shortcut(ImGuiKey_F1, ImGuiInputFlags_RouteGlobal)` が便利です。テキスト欄に入力している最中でもグローバルの経路は、操作中の部品が同じキーを使わない限り効きます。
- エディターのショートカット（Ctrl+S、Ctrl+Z、Delete）は既定の `RouteFocused` で、その画面のウィンドウがフォーカスされたときだけ効くようにします。

!!! failure "よくあるミス"
    - **テキスト欄に打った Delete で、オブジェクトが消える。** `IsKeyPressed(ImGuiKey_Delete)` はテキスト欄にフォーカスがあっても `true` を返します。`Shortcut(ImGuiKey_Delete)` に変えるか `io.WantTextInput` と `io.WantCaptureKeyboard` を調べてからゲーム側の処理を呼びます。
    - **`ImGuiKey_A | ImGuiKey_B` と書いて、おかしな値になる。** 通常のキー同士は OR できません。同時押しは `IsKeyDown(A) && IsKeyDown(B)` と書きます。
    - **`ImGuiKey_LeftCtrl` で調べたので、macOS で動かない。** Cmd と Ctrl は入れ替わります。`ImGuiMod_Ctrl` と `Shortcut` を使います。
    - **ダブルクリックで、シングルクリックの処理も動く。** `IsMouseClicked` はダブルクリックの 1 回目の押下でも `true` を返します。2 回目の押下では `GetMouseClickedCount()` が 2 になるので、回数で分けます。
    - **ホイールを回すとズームと同時にウィンドウもスクロールする。** ズームに使う部品の上で `SetItemKeyOwner(ImGuiKey_MouseWheelY)` を呼んで、ホイールの持ち主にします。
    - **`GetKeyName` の文字列で、設定ファイルに保存する。** 名前は保存や比較のためのものではありません。`ImGuiKey` の値、または自分で決めた名前の表を保存します。

## これだけ覚える

- キーは `ImGuiKey_` の列挙 1 つ。キーボード・ゲームパッド・マウスの別名がすべて入っている。値は 512 から。物理キーの名前で文字は別の経路（`AddInputCharacter`）
- 修飾キーは `ImGuiMod_Ctrl` などを `|` で 1 つの通常キーに組み合わせる。macOS では Ctrl が Cmd になる
- 押している間は `IsKeyDown`、押した瞬間は `IsKeyPressed`、離した瞬間は `IsKeyReleased`。リピートの値は `io.KeyRepeatDelay` と `io.KeyRepeatRate`
- ショートカットは `Shortcut`。経路の方針（`RouteFocused`・`RouteActive`・`RouteGlobal`・`RouteAlways`）から 1 つを選ぶ
- ドラッグの判定は `io.MouseDragThreshold`（6 ピクセル）を超えてから。`GetMouseDragDelta` のあとは `ResetMouseDragDelta` で基準を取り直す
- バックエンドは `AddKeyEvent`・`AddMousePosEvent`・`AddMouseButtonEvent`・`AddMouseWheelEvent`・`AddInputCharacter` のキューへ入力を積む

## 関連ページ

- [仕組みと最小のコード](basics.md)（`ImGuiIO`、`WantCaptureMouse`）
- [バックエンドと例](backends.md)（入力を渡す部分）
- [ウィジェット](widgets.md)（`InputText` のフラグ、`MenuItem`）
- [デバッグ ツール](debug-tools.md)（Metrics の `Inputs` タブ）
- [状態と入力の早見表](reference/state-io.md)
- [Dear ImGui の `imgui.h`（公式）](https://github.com/ocornut/imgui/blob/master/imgui.h)
