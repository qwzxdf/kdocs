---
title: Tracy の計測の入れ方（ゾーン・フレーム・プロット・ロック）
tags:
  - 外部ライブラリ
  - 最適化
---

# Tracy の計測の入れ方（ゾーン・フレーム・プロット・ロック）

<div class="page-badges" markdown>
<span class="rank rank-often">よく使う</span>
<span class="ver ver-11">C++11〜</span>
</div>

Tracy をゲームにつないでも計測の印を入れなければ、ビューアーには何も出ません。マニュアルも自動のサンプリングが使えない限りは、手で計測を入れる必要があると書いています。印の入れ方は思ったより少なくて済みます。関数の先頭に `ZoneScoped;` と書けばその関数が 1 つの**ゾーン**（区間）として記録されて、メインループの終わりに `FrameMark;` と書けば、時間軸が**フレーム**に区切られます。

このページは使うマクロを 1 つずつ見ていきます。どれも `public/tracy/Tracy.hpp` を include すれば使えます（[導入](install.md)）。最初に全体の見え方と文字列を渡すときの決まりを説明します。ここはあとのすべてのマクロに関わります。

## 時間軸に積まれるゾーン {#overview}

`ZoneScoped` は書いたスコープに入った時刻と抜けた時刻を記録します。関数の中で別の関数を呼ぶとそのゾーンは、呼び出し元のゾーンの内側に入ります。ビューアーでは時間が左から右、呼び出しの深さが上から下の積み木になります。

<svg class="fig flow" viewBox="0 0 720 270" role="img" aria-label="1 フレームの時間軸。メイン スレッドでは Update と Render が並び、ワーカーでは Physics が走る。FrameMark でフレームが区切られる">
<text x="14" y="22" class="fig-title">1 フレームの中で、ゾーンが積まれる様子（概念図）</text>
<line x1="60" y1="244" x2="700" y2="244" stroke="currentColor" stroke-width="1.5"/>
<text x="700" y="262" text-anchor="end" style="font-size:12px">時間</text>
<line x1="60" y1="40" x2="60" y2="244" stroke="currentColor" stroke-width="1" stroke-dasharray="4 4"/>
<line x1="380" y1="40" x2="380" y2="244" stroke="#e5aa28" stroke-width="2"/>
<line x1="700" y1="40" x2="700" y2="244" stroke="currentColor" stroke-width="1" stroke-dasharray="4 4"/>
<text x="380" y="38" text-anchor="middle" style="font-size:12px;font-weight:600">FrameMark：ここで 1 フレームが終わる</text>
<text x="14" y="76" style="font-size:12px">メイン</text>
<rect x="60" y="60" width="320" height="26" rx="3" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.5"/>
<text x="220" y="73" text-anchor="middle" dominant-baseline="central" style="font-size:12px;font-weight:600">GameLoop</text>
<rect x="64" y="90" width="110" height="26" rx="3" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.5"/>
<text x="119" y="103" text-anchor="middle" dominant-baseline="central" style="font-size:12px">Update</text>
<rect x="68" y="120" width="60" height="26" rx="3" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.5"/>
<text x="98" y="133" text-anchor="middle" dominant-baseline="central" style="font-size:12px">AI</text>
<rect x="178" y="90" width="198" height="26" rx="3" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.5"/>
<text x="277" y="103" text-anchor="middle" dominant-baseline="central" style="font-size:12px">Render</text>
<rect x="182" y="120" width="80" height="26" rx="3" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.5"/>
<text x="222" y="133" text-anchor="middle" dominant-baseline="central" style="font-size:12px">Shadow</text>
<rect x="266" y="120" width="106" height="26" rx="3" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.5"/>
<text x="319" y="133" text-anchor="middle" dominant-baseline="central" style="font-size:12px">Main（長い）</text>
<text x="14" y="190" style="font-size:12px">ワーカー</text>
<rect x="90" y="176" width="160" height="26" rx="3" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.5"/>
<text x="170" y="189" text-anchor="middle" dominant-baseline="central" style="font-size:12px">Physics</text>
<rect x="400" y="60" width="280" height="26" rx="3" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.5"/>
<text x="540" y="73" text-anchor="middle" dominant-baseline="central" style="font-size:12px;font-weight:600">GameLoop（次のフレーム。こちらは重い）</text>
<text x="540" y="108" text-anchor="middle" style="font-size:12px">フレームの幅が変わるので、重いフレームがすぐ分かる</text>
</svg>

この図が Tracy の使い方のすべてです。重かったフレームを見つけてその中で幅の広い積み木をたどり原因の関数に降りていきます。1 つのゾーンの幅は「その関数が実際に使った時間」で、ほかのゾーンの内側に入っているぶんも含みます。

## 文字列の渡し方 {#strings}

マクロに文字列を渡すとき Tracy には 2 つの流儀があります。この違いを知らないとクラッシュや文字化けにつながります。

1 つめは**ポインターだけを渡す**マクロです（例: `TracyMessageL(text)`）。渡した文字列はプログラムが終わるまで（`main` を抜けたあとも）ずっと読めて、内容が変わらない必要があります。実際には、**文字列リテラルだけ**が使えます。Tracy は文字列をコピーせずポインターを記録して、あとで読むからです。この方式が 1 ゾーンあたり数 ns という小ささを支えています（[オーバーヘッド](index.md#overhead)）。

2 つめは**ポインターと長さを渡す**マクロです（例: `TracyMessage(text, size)`）。Tracy は一時的なバッファに内容をコピーします。`size` には終端の NUL を含めない長さを渡します。`strlen(text)` を使って構いません。コピーのぶん少しだけ時間がかかります。

1 つの文字列は 64 KB までです。

### 同じ名前を指す同じポインター {#unique-pointers}

フレームやプロットの名前では同じ文字列リテラルを書いても、**同じポインターになる保証がありません**。マニュアルはコンパイラーが 2 つの文字列を 1 つにまとめる（文字列プーリング）かどうかは、実装による（MSVC では「文字列プールを有効にする」オプション）と説明しています。バラバラのポインターになると、Tracy は別の名前だと受け取ってしまいます。

マニュアルが勧める方法は 1 つのソースで変数を作りほかのソースから参照することです。

```cpp
// audio.cpp（定義は 1 か所だけ）
const char* const sl_AudioProcessing = "Audio processing";

// 他のファイル
extern const char* const sl_AudioProcessing;

FrameMarkStart(sl_AudioProcessing);
// ...
FrameMarkEnd(sl_AudioProcessing);
```

名前を変えたくなったときも定義の 1 行を直すだけで済みます。名前が実行時に決まるとき（「Worker 0」「Worker 1」など）は、一度だけ確保して**解放しない** `char` の配列を作って、そのポインターを使います。

```cpp
char* workerId = new char[16];
snprintf(workerId, 16, "Worker %i", id);  // 一度だけ作る。あとで書き換えない
FrameMarkStart(workerId);
```

DLL を実行中に外すゲームではリテラルを置いた DLL が消えると、そのポインターが無効になります。マニュアルはこれをデータの寿命の問題として警告しています。その場合は上の `new char[]` の方法かあとで説明する `ZoneTransient` を使います。

色は `0xRRGGBB` の形で書きます。`common/TracyColor.hpp` に X11 の色名の定数もあります。**`0x000000` は「色なし」の意味**なので、黒にしたいときは `0x000001` を使います。

## ゾーン {#zones}

### ZoneScoped {#zonescoped}

```cpp
void UpdateEnemies() {
  ZoneScoped;  // この関数の実行時間を記録する
  // ...
}
```

書いたスコープに入ってから抜けるまでを 1 つのゾーンとして記録します。ゾーンの名前には関数名が使われて、ファイル名と行番号も自動で記録されます。実体はスコープを抜けるときに自動で終了を記録するオブジェクト（RAII）です。そのため、`return` や例外で途中で抜けても終了の記録は漏れません。

関数全体ではなく一部だけを計るなら波括弧で囲みます。

```cpp
void RenderScene() {
  ZoneScoped;
  {
    ZoneScoped;  // 内側のスコープだけの区間
    DrawShadows();
  }
  DrawMain();
}
```

同じスコープに 2 つ書くことはできません。`ZoneScoped` は `___tracy_scoped_zone` という名前の変数を作るので、同名の変数が衝突します。内側と外側の入れ子は変数が隠れる（シャドーイング）警告が出ることがありますが、既定では抑えられています。警告を出したいときは `TRACY_ALLOW_SHADOW_WARNING` を定義します。

### ZoneScopedN {#zonescopedn}

```cpp
void Game::Tick() {
  ZoneScopedN("Tick");  // ビューアーに「Tick」と出る
}
```

ゾーンに名前を付けます。関数名が長い（`namespace::Class::Method(...)` が出てくる）ときや 1 つの関数の中に複数のブロックを分けたいときに使います。名前は**文字列リテラル**です。同じ名前のゾーンはビューアーの統計で 1 つにまとめられるので、ゾーンごとの合計と回数を見るときに便利です。

### ZoneScopedC と ZoneScopedNC {#zonescopedc}

```cpp
ZoneScopedC(0xFF8800);              // オレンジ。名前は関数名
ZoneScopedNC("Physics", 0x00AA55);  // 名前と色の両方
```

ゾーンに色を付けます。`ZoneScopedC(color)` は色だけで `ZoneScopedNC(name, color)` は名前と色の両方です。システムごと（物理・描画・音）に色を決めておくと時間軸を見たときにどのシステムが幅を取っているか、ひと目で分かります。色はコンパイル時に決まる値です。マニュアルは「パラメーターにしないこと」と書いています。実行時に色を変えたいときはあとで説明する `ZoneColor` を使います。

### ZoneNamed と ZoneNamedN {#zonenamed}

`ZoneScoped` は同じスコープに 1 つしか置けません。1 つのスコープに複数のゾーンを置くときは、変数に名前を付ける `ZoneNamed` を使います。

```cpp
void LoadLevel() {
  ZoneNamedN(loadMesh, "LoadMesh", true);  // (変数名, ゾーン名, 有効かどうか)
  LoadMeshes();
  // 前のゾーンを終えてから、次を始めたいので、波括弧で分ける形が基本
}
```

引数の最後は**そのゾーンを記録するかどうか**です。`true` の定数なら分岐がなくなり実行時のコストもありません。実行時の変数にもできるので「デバッグ用の切り替えで、このゾーンだけ取る」ことができます。マニュアルの例では `SUBSYSTEMS & Sys_Physics` のようにビルドの定義でサブシステムごとにゾーンを有効・無効にしています。定数が `false` ならそのゾーンはコードからなくなります。

`ZoneNamed` で作ったゾーンには変数名を付けた `V` 付きのマクロ（`ZoneTextV`、`ZoneColorV`、`ZoneValueV`、`ZoneIsActiveV`、`ZoneNameV`）を使います。変数のメソッド（`Text`、`Color`、`Value`、`IsActive`、`Name`）を直接呼んでも同じです。このゾーンのオブジェクトは**コピーも移動もできません**。

注意が 1 つあります。**ゾーンはスタックのように扱う**必要があります。外側のゾーンの `Text` を呼べるのは、内側のゾーンを作る前か内側のゾーンが終わったあとだけです。変数が見えていても内側のゾーンが生きている間に外側のゾーンへ操作するのは、不正です。

### ZoneText と ZoneTextF {#zonetext}

```cpp
void LoadTexture(const std::string& path) {
  ZoneScopedN("LoadTexture");
  ZoneText(path.c_str(), path.size());  // どのファイルを読んだかを記録
  // ...
}
```

ゾーンに文字列を添えます。ビューアーのゾーンの情報に出ます。「どのファイルを読んだゾーンか」が分かると、「このフレームだけ遅い」が特定のファイルの読み込みだと突き止められます。1 つのゾーンに複数の文字列を付けられます。

`ZoneText(text, size)` は長さつきの方式なので**動的な文字列が使えます**。内容はコピーされます。`printf` 形式で書ける `ZoneTextF(fmt, ...)` もあります。

```cpp
ZoneTextF("enemy=%d hp=%d", id, hp);  // 書式で文字列を作る
```

数値を表示するだけなら文字列に変換するより `ZoneValue` のほうが軽くなります。

### ZoneName と ZoneNameF {#zonename}

```cpp
ZoneScoped;
ZoneName(name.c_str(), name.size());  // 呼び出しごとにゾーンの名前を変える
```

ゾーンの名前を**呼び出しごとに**決めます。`ZoneScopedN` の名前が静的なのに対して、これは動的です。注意点があります。`ZoneName` で付けた名前はビューアーの統計の**まとめ（グルーピング）には使われません**。同じ静的な名前のゾーンとして、集計されます。`ZoneNameF(fmt, ...)` は書式つきです。

### ZoneColor {#zonecolor}

```cpp
ZoneScoped;
ZoneColor(isBoss ? 0xFF0000 : 0x00AA00);  // 実行時の色で、静的な色を上書きする
```

ゾーンの色を実行時に決めます。静的な色（`ZoneScopedC`）を上書きします。`uint32_t` の `0xRRGGBB` を渡します。「ボス戦だけ赤」のように状態を色で見せたいときに使います。

### ZoneValue {#zonevalue}

```cpp
ZoneScopedN("DrawBatch");
ZoneValue(batch.drawCallCount);  // 文字列にせず、数値を付ける
```

ゾーンに `uint64_t` の数値を付けます。数値を文字列にする時間をかけたくないときに使います。ドローコールの数や処理した要素の数を添えると、時間と数の関係が見えます。

### ZoneIsActive {#zoneisactive}

`ZoneIsActive` でいまのゾーンが記録されているかどうかを調べます。`ZoneNamed` の第 3 引数が `false` だったときや on-demand の接続がないときは偽になります。記録されないゾーンに添える情報を作るための計算を飛ばしたいときに使います。

```cpp
ZoneScoped;
if (ZoneIsActive) {
  ZoneTextF("%s", BuildExpensiveDescription().c_str());  // 重い文字列作りは、記録中だけ
}
```

### ZoneTransient と ZoneTransientN {#zonetransient}

ゾーンの場所の情報（名前・ファイル名・行）は、プログラムの中の静的なデータに置かれていて、Tracy はそのポインターを実行の最後まで読めると思っています。DLL の読み込みと解放を繰り返すゲームでは、この前提が崩れます。

`ZoneTransient` と `ZoneTransientN` は場所のデータを**ヒープにコピー**します。DLL を外してもポインターが残らなくなります。そのぶんメモリの使用量が増えます。引数は `ZoneNamed` と同じです。

```cpp
ZoneTransientN(zone, "PluginUpdate", true);
```

### その他: 呼び出し履歴つきのゾーン {#zones-callstack}

`ZoneScopedS` のように末尾が `S` のマクロはゾーンの開始時の**呼び出し履歴**を記録します（深さを引数で渡します）。便利ですが遅い操作です。マニュアルの表によると x64 では深さ 1 で約 98 ns、深さ 10 で約 306 ns、深さ 60 で約 1.37 µs かかります。詳しい使い方は[メモリと呼び出し履歴](memory-callstack.md)で説明します。

### 計測中にプログラムを終了しないこと {#exit}

ゾーンの内側で `exit()` を呼ぶのは、サポートされていません。Tracy は終了のときにすべてのゾーンが閉じるのを待つので、ゾーンの途中で止まるとゲームがハングしたように見えます。マニュアルは `main` の最下層に `try`/`catch` を置いて、`exit()` の代わりに例外を投げキャッチしてから `exit()` を呼ぶ方法を勧めています。

## フレーム {#frames}

### FrameMark {#framemark}

```cpp
while (running) {
  Update();
  Render();
  Present();   // スワップチェーンの Present
  FrameMark;   // 描き終えたら、フレームを区切る
}
```

フレームの区切りです。マニュアルは「フレームの描画を終えたあとできれば、バッファのスワップの直後に置く」と書いています。次のフレームは前のフレームが終わった瞬間に始まります。ビューアーの一番上にフレームごとの時間が並び重いフレームの棒が、背高く見えます。これを入れないと時間軸はフレームに区切られません。

### FrameMarkNamed {#framemarknamed}

```cpp
FrameMarkNamed("Physics");  // 物理の更新が 1 周するたびに呼ぶ
```

メインのフレームとは別の**もう 1 組のフレーム**を作ります。名前ごとに独立した系列になります。固定のステップで回る物理やロードのバッチなどメインループと周期が違う処理に向きます。名前は前に見た**同じポインター**の決まりを守ります。

### FrameMarkStart と FrameMarkEnd {#framemarkstart}

```cpp
void AudioCallback() {
  FrameMarkStart("Audio");  // 音の処理が始まる
  MixSamples();
  FrameMarkEnd("Audio");    // 終わる
}
```

物理の固定ステップや別スレッドで動く音のコールバックは、間に休みが入る**不連続なフレーム**です。始まりと終わりをはっきり書きます。マニュアルは守るべきことを 3 つ挙げています。同じ名前の系列で連続と不連続を**混ぜない**こと。`Start` と `End` を**正しい順**で呼ぶこと（マルチスレッドで特に注意）。名前のポインターをそろえること。

### FrameImage {#frameimage}

```cpp
FrameImage(pixels, 320, 180, lag, false);  // RGBA の画像、幅、高さ、遅れ、上下反転か
```

画面のスクリーンショットをフレームに添えます。画像は RGBA で**幅と高さは 4 の倍数**にします。`offset`（上の `lag`）は「いまの画像が何フレーム前のものか」で、GPU からの読み戻しが遅れる分を表します。`flip` はグラフィックス API が画像を上下逆に持つときに `true` にします（マニュアルによると、OpenGL は逆で Vulkan は逆ではありません）。画像は 4 ビット/ピクセルに圧縮されて送られるので、320×180 くらいに縮小してから渡します。1080p の無圧縮の画像は 8 MB なので、そのままでは大きすぎます。圧縮後に 256 KB を超える画像は送れません。使わないときは圧縮用のスレッドを止める `TRACY_NO_FRAME_IMAGE` を定義します。画像の取得方法（GPU からの非同期の読み戻し）は、マニュアルが OpenGL の例で説明しています。Direct3D 11 の例はマニュアルにありません。

## プロットとメッセージ {#plots}

### TracyPlot {#tracyplot}

```cpp
TracyPlot("Enemies", (int64_t)enemies.size());  // フレームごとの数
TracyPlot("DrawCalls", (int64_t)drawCalls);
```

時間とともに変わる数値をグラフで描きます。敵の数、ドローコールの数、キューの長さなど時間軸のゾーンと並べて見たい値を送ります。「このフレームが重いとき敵の数も増えているか」が、すぐに分かります。名前が同じものが 1 つのグラフです。色は名前から決まり記録のたびに変わりません。

### TracyPlotConfig {#tracyplotconfig}

```cpp
TracyPlotConfig("Memory", tracy::PlotFormatType::Memory, false, true, 0);
// (名前, 表示形式, 階段状か, 塗りつぶすか, 色(0 は自動))
```

プロットの見た目を決めます。表示形式は 3 種類で `Number`（そのまま）、`Memory`（KB・MB で表示）、`Percentage`（100 が 100%）です。`step` を `true` にすると折れ線ではなく階段になります。ちなみに、`TracyPlotConfig(name, Number, false, true, 0)` は何も変えない呼び出しです。

### TracyMessage {#tracymessage}

```cpp
TracyMessageL("Level loaded");                 // 文字列リテラル
TracyMessage(name.c_str(), name.size());       // 動的な文字列（コピーされる）
TracyMessageLC("Out of memory!", 0xFF0000);    // 色つき
```

時間軸にログを重ねます。大量のデータの中で「いつ何が起きたか」の目印になります。`TracyMessageL` はリテラル専用で `TracyMessage(text, size)` は動的な文字列用です。色を付ける `TracyMessageC` と `TracyMessageLC` もあります。

重大度は `TracyLogString` で変えられます。`TracyMessage` 系は `Info` です。重大度の種類は `Trace`・`Debug`・`Info`・`Warning`・`Error`・`Fatal` です。

```cpp
TracyLogString(tracy::MessageSeverity::Warning, 0, 0, "Texture cache is full");
// (重大度, 色(0 は自動), 呼び出し履歴の深さ(0 は取らない), 文字列リテラル)
```

引数の並びはマニュアルの例に合わせています。マニュアルはこのマクロを直接呼ぶより自分のマクロで包むことを勧めています。

### TracyAppInfo {#tracyappinfo}

```cpp
TracyAppInfo("build 1234, env=dev", 19);  // 記録の説明に出る
```

記録の説明に出す情報です。ソースのリビジョンや `dev`・`prod` といった環境を書きます。あとで記録のファイルを見るときに「どの版の記録か」が分からなくなるのを防げます。

## スレッドとロック {#threads}

### スレッド名 {#threadname}

```cpp
#include <tracy/Tracy.hpp>
#include <common/TracySystem.hpp>

tracy::SetThreadName("Render");  // スレッドの先頭で一度だけ
```

スレッドに名前を付けます。マニュアルは OS の機能（スレッド名の設定）は機能が限られるので、この関数を使うよう勧めています。名前を付けないと時間軸の行が、数字のスレッド ID だけになりどれがどれか分かりません。グループを決めたいときは `tracy::SetThreadNameWithHint(name, groupHint)` です。ヒントは任意の数で同じ数のスレッドが、ビューアーで同じ組に並びます。メイン スレッドの値は 0 です。

### TracyLockable {#tracylockable}

複数のスレッドで同じデータを守るロック（mutex）は、取り合いになるとせっかくのマルチスレッドが台無しになります。Tracy はロックの取得待ちと保持を時間軸に出せます。

```cpp
TracyLockable(std::mutex, m_lock);  // std::mutex m_lock; の代わりに書く

void Push(Job job) {
  std::lock_guard<LockableBase(std::mutex)> lock(m_lock);  // ガードの型は LockableBase で
  LockMark(m_lock);   // 「ここでロックを持っている」の印（任意）
  queue_.push(job);
}
```

`std::mutex m_lock;` を `TracyLockable(std::mutex, m_lock);` に置き換えるだけで、ロックの動きが記録されます。ロックの型は Mutex の要件を満たす必要があります（時間つきのロックは使えません）。`std::lock_guard` や `std::unique_lock` の型引数には `LockableBase(型)` を書きます（C++17 のテンプレート引数推論を使うなら不要です）。`LockMark(変数)` はロックを取得したあとに書く、保持している位置の印で任意です。

ロックに名前を付ける方法は 2 つあります。`TracyLockableN(型, 変数名, 説明)` は全体の名前です。`LockableName(変数名, 名前, size)` は個々のインスタンスの名前です。`std::condition_variable` は `std::mutex` しか受けないので、Tracy のロックと使うときは `std::condition_variable_any` にします。

読み書きロックは `TracySharedLockable`、`TracySharedLockableN`、`SharedLockableBase` を使います。`std::shared_mutex` と `std::shared_timed_mutex` が使えます。

## ファイバー {#fibers}

ファイバー（コルーチンやグリーン スレッドなどアプリが自分で切り替える軽い実行の単位）は、OS のスレッドと違って Tracy から見えません。ゲームのジョブ システムがファイバーでジョブを回しているなら次のようにします。

```cpp
// TRACY_FIBERS を定義して、ビルドする（性能への影響があるので、明示が必要）
void RunJob(Job& job) {
  TracyFiberEnter(job.name);  // ファイバーが走り出す・再開するたびに呼ぶ
  job.Execute();
  TracyFiberLeave;            // ワーカーの通常のコードに戻るときに呼ぶ
}
```

ファイバーを再開する場所に `TracyFiberEnter(fiber)` を通常のコードに戻る場所に `TracyFiberLeave` を入れます。ファイバーが別のファイバーに直接切り替わるなら `Leave` を挟まず `Enter` を続けて呼んで構いません。ファイバーは `const char*` の名前で見分けるので、**同じポインター**の決まりを守ります。グループのヒントを付ける `TracyFiberEnterHint(fiber, groupHint)` もあります。

あとはゾーンやメッセージが実行中のファイバーの行に記録されます。マニュアルの例ではスレッド `t1` で始めたゾーンをスレッド `t2` で終えています。ファイバーの印があればどちらのスレッドでもなく、ファイバー `job1` の行にゾーンが出ます。`TRACY_FIBERS` はゾーンの記録に少し余計な処理が入るため、必要なときだけ定義します。

## セクション {#sections}

ゾーンより大きな「いま何をしている時期か」（メニュー、ステージ 1 など）は**セクション**で表せます。

```cpp
struct TracySection {
  explicit TracySection(const char* name) : idx(TracySectionEnter("%s", name)) {}
  ~TracySection() { TracySectionLeave(idx); }
  uint32_t idx;  // TracySectionEnter が返す識別子
};
```

`TracySectionEnter(fmt, ...)` は `uint32_t` の識別子を返します。それを `TracySectionLeave(id)` に渡して閉じます。上はマニュアルにある RAII のラッパーの例です。セクションどうしは独立で重なってもかまいません。カテゴリで分類したいときは `TracySectionEnterCategory(category, fmt, ...)` とカテゴリの名前を付ける `TracySectionSetup(category, fmt, ...)` を使います。

## 低レベル API（C API） {#capi}

C で書かれた部分や別の言語へのバインディングのために `public/tracy/TracyC.h` に C 向けのマクロがあります。C++ のコンパイラーとライブラリは必要です。ロックと GPU のゾーンは C のマクロにありません（GPU は、低レベルの関数があります）。

```c
#include <tracy/TracyC.h>

void LoadAsset(void) {
  TracyCZoneN(ctx, "LoadAsset", 1);  // ctx は、ゾーンの情報を入れる変数。1 は有効
  TracyCZoneText(ctx, "hero.png", 8);
  /* ... */
  TracyCZoneEnd(ctx);                // 手で終わらせる。必ず 1 回だけ
}
```

C には自動の後始末がないので、`TracyCZoneEnd(ctx)` で閉じるのは自分の仕事です。`ctx` の型は `TracyCZoneCtx` で代入でコピーできます（アドレスは使わない）。終了は**同じスレッド**で行い**ちょうど 1 回**にします。ゾーンの途中で関数をまたぐこともできます。名前や色の付いた `TracyCZoneN`、`TracyCZoneC`、`TracyCZoneNC` もあります。`TracyCZoneText`、`TracyCZoneValue`、`TracyCZoneName` で情報を足せます。

C のマクロは手作業で計測を入れるため、開始や終了を入れ忘れる事故を Tracy が検査します。検査を省くと少し速くなるので、確実なときは `TRACY_NO_VERIFY` を定義します。

フレームは `TracyCFrameMark`、`TracyCFrameMarkNamed(name)`、`TracyCFrameMarkStart(name)`、`TracyCFrameMarkEnd(name)`、プロットとメッセージは `TracyCPlot(name, val)`、`TracyCMessage(txt, size)` などです。

### ___tracy で始まる関数 {#tracy-functions}

別の言語へのバインディングを書くために `___tracy` で始まる関数も出ています。動的な場所（ファイル名や関数名を実行時に決める）のゾーンは、次の手順です。

```c
/* 文字列は、呼び出し後に解放してかまわない */
uint64_t srcloc = ___tracy_alloc_srcloc_name(
    line, source, sourceSize, function, functionSize, name, nameSize);
TracyCZoneCtx ctx = ___tracy_emit_zone_begin_alloc(srcloc, 1);
/* ... */
TracyCZoneEnd(ctx);
```

`___tracy_alloc_srcloc`（名前なし）と `___tracy_alloc_srcloc_name`（名前つき）は場所の情報を確保して、`uint64_t` の識別子を返します。文字列は関数の呼び出し後に不要になります。`___tracy_emit_zone_begin_alloc(srcloc, active)` に渡すと `TracyCZoneCtx` が返ります。識別子は**1 回渡したら使い回せません**。ゾーンのたびに確保し直します。呼び出し履歴つきの `___tracy_emit_zone_begin_alloc_callstack(srcloc, depth, active)` もあります。この関数を直接呼ぶと `TRACY_ENABLE` がないときにコードを消す処理を自分で書く必要があります。このコードはコンパイルしていません。

## 完成形：ゲームのメインループ {#complete}

ここまでを組み合わせた例です。名前のあるゾーンとフレーム、プロット、ロック、スレッド名を 1 つのプログラムにまとめます。Tracy のヘッダーは手元でコンパイルしていません。マクロの名前と並びはマニュアルにあるものだけを使っています。

```cpp
#include <chrono>
#include <cstdint>
#include <mutex>
#include <thread>
#include <vector>

#include <tracy/Tracy.hpp>
#include <common/TracySystem.hpp>

namespace {

TracyLockable(std::mutex, g_jobLock);  // ロックの待ちが時間軸に出る
std::vector<int> g_jobs;

void Sleep(int ms) { std::this_thread::sleep_for(std::chrono::milliseconds(ms)); }

void Update(int frame) {
  ZoneScopedN("Update");
  ZoneValue(static_cast<uint64_t>(frame));  // どのフレームかを数値で添える
  {
    ZoneScopedN("AI");
    Sleep(2);
  }
  {
    std::lock_guard<LockableBase(std::mutex)> lock(g_jobLock);
    LockMark(g_jobLock);
    g_jobs.push_back(frame);
  }
}

void Render(int frame) {
  ZoneScopedNC("Render", 0x4C8BF5);  // 青
  Sleep(frame % 100 == 99 ? 25 : 6);  // 100 フレームに 1 回だけ重い
  TracyPlot("Jobs", static_cast<int64_t>(g_jobs.size()));
}

void WorkerMain() {
  tracy::SetThreadName("Worker");  // スレッドの先頭で名前を付ける
  for (int i = 0; i < 300; ++i) {
    ZoneScopedN("WorkerTick");
    std::lock_guard<LockableBase(std::mutex)> lock(g_jobLock);
    g_jobs.clear();
    Sleep(1);
  }
}

}  // namespace

int main() {
  tracy::SetThreadName("Main");
  TracyAppInfo("zones sample", 12);  // 記録の説明
  std::thread worker(WorkerMain);

  for (int frame = 0; frame < 300; ++frame) {
    Update(frame);
    Render(frame);
    FrameMark;  // 1 フレームが終わる
  }
  worker.join();
}
```

見どころは `Render` の `Sleep` の行です。100 フレームに 1 回だけ 25 ms かかるように書いたので、ビューアーではフレームの棒グラフに 100 フレームごとの背の高い棒が出ます。それをクリックして `Render` が幅を取っていると分かります。「平均では見えないあるフレームだけの重さ」を時間軸で見る体験です。

## よくあるミス {#mistakes}

??? failure "動的な文字列をリテラル専用のマクロに渡して、クラッシュや文字化けになる"
    `TracyMessageL(text)` や `ZoneScopedN(name)` はポインターを記録して、**あとで**読みます。`std::string::c_str()` を渡すと文字列が消えたあとに読んでしまいます。動的な文字列は長さつきのマクロ（`TracyMessage`、`ZoneText`、`ZoneName`）に渡します。

??? failure "同じ名前のフレームが、別の系列になる"
    フレームやプロットの名前のポインターが、ファイルごとに別のものです。同じリテラルでもコンパイラーの設定で、まとめられるかどうかが違います。`extern const char* const` の変数を 1 つ作ってそれを使います。

??? failure "ZoneScoped を同じスコープに 2 つ書いて、コンパイルエラー"
    変数の名前が衝突します。波括弧で別のスコープにするか `ZoneNamed` で変数名を付けます。

??? failure "0x000000 を黒のつもりで渡して、色が付かない"
    0 は「色を指定しない」の意味です。黒にしたいときは `0x000001` を使います。

??? failure "FrameMarkStart と FrameMarkEnd の順番がずれる"
    マルチスレッドで呼ぶと End が先に届くことがあります。`Start` と `End` は同じスレッドで、順番どおりに呼びます。

??? failure "小さい関数に全部 ZoneScoped を付けて、遅くなった"
    1 つあたり数 ns でも 1 フレームに数万個あれば、測れる大きさになります。処理のまとまり（システムの更新・描画パス）に付けて、細かい所は必要になってから足します（[ゲームでの使い方](practice.md#granularity)）。

??? failure "ゾーンの内側で exit() を呼んで、ゲームが止まったように見える"
    Tracy がゾーンの終了を待ち続けます。`main` に `try`/`catch` を置いて例外で抜けてから `exit()` します。

## これだけ覚える

- 関数の先頭に `ZoneScoped;`、メインループの最後に `FrameMark;`
- 名前や色が欲しいときは `ZoneScopedN`・`ZoneScopedC`・`ZoneScopedNC`。動的な文字列は長さつきのマクロ
- 名前のポインターは**同じものをそろえる**。実行時に決まる名前は解放しない配列で作る
- 数や状態を時間軸に重ねたいときは `TracyPlot`、ログは `TracyMessage`、ロックは `TracyLockable`

## 関連ページ

- [Tracy（目次）](index.md)
- [導入](install.md)
- [ゲームでの使い方](practice.md)
- [メモリと呼び出し履歴](memory-callstack.md)
- [GPU の計測](gpu.md)

## 参考資料

- Tracy Profiler の公式マニュアル（`manual/tracy.tex`、`master`。最新のリリースは v0.15.0）の「Client markup」（Handling text strings、Specifying colors、Marking frames、Marking zones、Marking sections、Marking locks、Plotting data、Message log、Fibers、C API）と「Collecting call stacks」の深さと時間の表。読んだ
- 読んでいない範囲: Lua・Python・Fortran の連携、MCP サーバー、GPU の計測（[GPU の計測](gpu.md)で扱う）、メモリの記録（[メモリと呼び出し履歴](memory-callstack.md)で扱う）
- マニュアルの記述にない「ZoneNamedC」などの派生は、書いていない。`TracyLogString` の引数の並びはマニュアルの例にもとづく
- コードは Tracy のヘッダーを使って、コンパイルしていない
