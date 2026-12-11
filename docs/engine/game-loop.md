---
title: ゲームループと固定タイムステップ
tags:
  - ゲームエンジン
---

# ゲームループと固定タイムステップ

<div class="page-badges" markdown>
<span class="rank rank-must">必須</span>
</div>

**ゲームループ**は <strong>「入力を読む → ゲームの状態を進める → 画面に描く」を毎フレーム繰り返す</strong>、ゲームの心臓部です。どんなゲームエンジンも中ではこのループが回っています。大事なのは「1 回の更新でどれだけ時間を進めるか」で、PC の速さによってゲームの進み方が変わらないようにする工夫（デルタタイム、固定タイムステップ）が必要になります。

!!! tip "ポイント"
    - ループの基本形は `while (running) { ProcessInput(); Update(dt); Render(); }`。
    - 動きは「速さ × 経過時間（dt）」で計算する。フレーム数で動かすと速い PC ほど速く動いてしまう。
    - **物理や当たり判定は固定タイムステップ**（毎回 1/60 秒ずつ進める）にすると、結果が安定して再現性も出る。
    - 経過時間の計測は `std::chrono::steady_clock`。

## 基本

### 一番シンプルなループ

```cpp
while (running) {
  ProcessInput();  // キーボード・パッドの状態を読む
  Update();        // ゲームを 1 フレーム進める
  Render();        // 画面に描く
}
```

これだと**PC が速いほど Update が多く呼ばれゲームが速く進んでしまいます**。

### 可変タイムステップ（デルタタイム）

前のフレームから何秒経ったか（デルタタイム、dt）を測って動きに掛けます。

$$
x \leftarrow x + v \, \Delta t
$$

$x$ は位置（ピクセルなど）、$v$ は速さ（1 秒あたりの移動量）、$\Delta t$ は前のフレームからの経過時間（秒）です。左向きの矢印は「右辺を計算して $x$ に入れ直す」の意味で、プログラムの `x += v * dt` です。「速さ ＝ 1 秒あたりの距離」なので、経過時間を掛ければ、その間に進む距離になります。フレームが重くて $\Delta t$ が大きくなれば、1 回の移動も大きくなり、1 秒あたりでは同じ速さになります。

$v = 100$ なら、60 FPS（$\Delta t = 1/60$）で 1 フレームあたり約 1.67、144 FPS（$\Delta t = 1/144$）で約 0.69 ずつ進みます。1 秒ぶん足せば、どちらも 100 です。`dt` を掛けず毎フレーム `x += 2` と書くと、60 FPS で 1 秒に $2 \times 60 = 120$、144 FPS で $2 \times 144 = 288$ 進み、2.4 倍の差が出ます。

```cpp
#include <chrono>
#include <print>
#include <thread>

struct Player {
  float x = 0.0f;
  float speed = 100.0f;  // 1 秒あたり 100 ピクセル
};

int main() {
  using Clock = std::chrono::steady_clock;
  using namespace std::chrono_literals;

  Player player;
  const auto start = Clock::now();
  auto previous = start;

  // 0.5 秒だけ回す。1 フレームの重さは sleep_for で仮に作る（実際のゲームでは描画などの処理）
  while (Clock::now() - start < 500ms) {
    std::this_thread::sleep_for(2ms);

    const auto now = Clock::now();
    const float dt = std::chrono::duration<float>(now - previous).count();  // 前のフレームからの秒数
    previous = now;

    player.x += player.speed * dt;  // 速さ × 経過時間
  }
  std::println("0.5 秒で進んだ距離: {:.0f}", player.x);
}
```

```text title="実行結果"
0.5 秒で進んだ距離: 50
```

1 フレームが 2 ミリ秒でも 16 ミリ秒でも、**進む距離は「速さ × 経過時間」の合計**になります。`sleep_for` の長さは環境で変わりますが、結果は変わりません。

<svg class="fig flow" viewBox="0 0 412 172" role="img" aria-label="ゲームループ：1 フレームの流れ"><defs><marker id="fl61423" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">ゲームループ：1 フレームの流れ</text><line x1="107.0" y1="124.0" x2="165.0" y2="124.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl61423)"/><line x1="247.0" y1="124.0" x2="305.0" y2="124.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl61423)"/><path d="M346.0,102.0 Q206.0,50.0 66.0,102.0" fill="none" stroke="currentColor" stroke-width="2" marker-end="url(#fl61423)"/><text x="206.0" y="64.0" text-anchor="middle" style="font-size:12px">次のフレーム</text><rect x="28.0" y="104.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="66.0" y="124.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">入力</text><rect x="168.0" y="104.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="206.0" y="124.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">更新</text><rect x="308.0" y="104.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="346.0" y="124.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">描画</text></svg>

## 詳しく

### 可変タイムステップの問題

- 処理落ちで dt が大きくなる: 弾が壁をすり抜けるジャンプの高さが変わる
- 物理の計算が dt によって変わる: 同じ操作でも結果が毎回少し違う（リプレイ・オンライン同期ができない）
- デバッガで止めた後: dt が何秒にもなって、全部が吹っ飛ぶ

### 固定タイムステップ

可変タイムステップは、dt が毎回違うことが問題の元でした。そこで逆に、**Update に渡す時間をいつも同じ値（例: 1/60 秒）に固定**します。物理や当たり判定の計算が、PC の速さや処理落ちに左右されなくなります。

ただ、「毎回 1/60 秒ずつ進める」と決めても、Update を**いつ・何回**呼ぶかは決まっていません。ここでは、いちばん素朴な書き方から始めて、時計（`Now`）を使う形まで順に直していきます。

#### フレームを数える（Frame++）

最初に思いつくのは、「1 フレームにつき Update を 1 回呼ぶ。1 回で 1/60 秒進む」と決める書き方です。

```cpp
constexpr double kDt = 1.0 / 60.0;  // 1 回の Update で進む時間（秒）
int frame = 0;                      // 数えたフレーム。ゲームの中の時間は frame * kDt

while (IsRunning()) {
  ProcessInput();
  Update(kDt);  // 1 フレームにつき必ず 1 回、必ず kDt ぶん進める
  ++frame;
  Render();
}
```

時計を使わないので、同じ入力を与えれば毎回まったく同じ結果になります。リプレイやオンライン同期には都合がよい形です。

ただし、「1 フレーム = 1/60 秒」が成り立つのは、**画面の更新（VSync）がちょうど 60Hz で、1 フレームの処理がそれより軽いとき**だけです。外れると、次のようになります。

- 144Hz のモニターで VSync を待つと、1 秒に 144 回 Update が呼ばれて、ゲームが 2.4 倍速になる
- 処理が重くて 1 フレームが 1/30 秒かかると、ゲームが半分の速さ（スローモーション）になる
- VSync を切ると、PC が回せるだけ回す

最後の例を、実際に確かめてみます。待ちを入れずに 1 秒間ループを回して、Update が何回呼ばれたかを数えます。

```cpp
#include <chrono>
#include <print>

int main() {
  using Clock = std::chrono::steady_clock;
  using namespace std::chrono_literals;

  const auto start = Clock::now();
  long long updates = 0;

  // 1 秒だけ回す。待ちは入れない（VSync を切った状態）
  while (Clock::now() - start < 1s) {
    ++updates;  // Update(kDt) を呼んだことにする
  }
  std::println("1 秒間の Update: {} 回", updates);
}
```

```text title="実行結果（環境で変わる）"
1 秒間の Update: 28341907 回
```

本当は 1 秒で 60 回のはずが、桁違いの回数になります。回数は PC の速さで変わるので、数字そのものに意味はありません。**「現実の 1 秒」と「ゲームの中の 1 秒」が結び付いていない**ことが問題です。

#### Now で、あるべき回数を求める

結び付けるには、時計を見るしかありません。ゲームを始めてから**実際に何秒経ったか**を `Now` で測れば、「その時点までに Update が何回済んでいるべきか」が計算できます。足りない分だけ Update を呼べば、フレームを数える書き方（`++frame`）はそのままで、進む速さだけが時計に合います。

```cpp
using Clock = std::chrono::steady_clock;
constexpr double kDt = 1.0 / 60.0;

const auto start = Clock::now();  // ゲームを始めた時刻
int frame = 0;                    // 済ませた Update の回数

while (IsRunning()) {
  ProcessInput();

  // 始めてから実際に経った秒数
  const double elapsed = std::chrono::duration<double>(Clock::now() - start).count();
  // その時点で済んでいるべき Update の回数（切り捨て）
  const int due = static_cast<int>(elapsed / kDt);

  while (frame < due) {  // 足りない分だけ、固定の kDt で進める
    Update(kDt);
    ++frame;
  }
  Render();
}
```

`due` が現実の時計で決まるので、フレームの重さによって Update の回数が変わります。軽いフレームでは `frame` が `due` に追いついているので 0 回。重いフレームのあとでは `due` が 2 以上増えているので、**遅れた分をまとめて取り戻します**。どちらでも、ゲームの時間は現実の時間と同じ速さで進みます。

先ほどと同じく、待ちなしで 1 秒間回して確かめます。

```cpp
#include <chrono>
#include <print>

int main() {
  using Clock = std::chrono::steady_clock;
  constexpr double kDt = 1.0 / 60.0;

  const auto start = Clock::now();
  int frame = 0;
  long long renders = 0;

  while (true) {
    const double elapsed = std::chrono::duration<double>(Clock::now() - start).count();
    const int due = static_cast<int>(elapsed / kDt);  // 済んでいるべき回数

    while (frame < due) {
      ++frame;  // Update(kDt) を呼んだことにする
    }
    ++renders;  // Render() を呼んだことにする

    if (elapsed >= 1.0) break;  // 1 秒たったら終わる（取り戻したあとで判定する）
  }
  std::println("描画 {} 回 / Update {} 回", renders, frame);
}
```

```text title="実行結果（描画の回数は環境で変わる）"
描画 27975286 回 / Update 60 回
```

描画は PC が回せるだけ回りますが、Update はきっちり 60 回です。**描画の速さと、ゲームの進む速さが切り離せました。**

#### 差分を貯める（アキュムレータ）

この書き方は、ゲーム開始からの合計時間で回数を決めるので、次の弱点があります。

- デバッガで止めたり、ウィンドウをドラッグして固まったりすると、再開した瞬間に `due` が一気に跳ね上がる。数秒ぶんの Update を一度に実行して、さらに重くなる
- ポーズやスロー再生で、「ゲームの時間だけ止める」ことができない
- 合計時間が長くなると、`double` の誤差が `elapsed` に溜まる

そこで、**始めからの合計ではなく、前のフレームからの差分を見る**形に変えます。差分を「貯金」箱（アキュムレータ）に入れて、1 回ぶん（1/60 秒）貯まるたびに Update を 1 回呼び、貯金から引きます。

```cpp
#include <chrono>
#include <print>

int main() {
  using Clock = std::chrono::steady_clock;
  using namespace std::chrono_literals;

  // 1 回の Update で進む時間。ナノ秒の整数で持つ（1/60 秒 ≒ 16,666,666 ナノ秒。端数は切り捨て）
  constexpr Clock::duration kStep = 1'000'000'000ns / 60;

  Clock::duration accumulator = 0ns;  // 貯金（まだ Update に使っていない時間）
  Clock::duration total = 0ns;        // 動かした合計時間
  int updates = 0;

  auto previous = Clock::now();
  while (total < 1s) {
    const auto now = Clock::now();
    const Clock::duration frame_time = now - previous;  // 前のフレームから経った時間
    previous = now;

    total += frame_time;
    accumulator += frame_time;      // 経った時間を貯める
    while (accumulator >= kStep) {  // 1 回ぶん貯まっている間は
      ++updates;                    // Update(kStep) を呼んだことにする
      accumulator -= kStep;         // 使ったぶんを引く（端数は次のフレームに持ち越す）
    }
  }
  std::println("Update {} 回", updates);
}
```

```text title="実行結果"
Update 60 回
```

時間を `double` の秒ではなく、`std::chrono` のナノ秒（整数）で持っているのは、足し引きで誤差が出ないようにするためです。`accumulator` の端数（1/60 秒に満たない時間）は捨てずに次のフレームへ持ち越すので、**長く動かしても Update の回数がずれません。**

差分の方式なら、ポーズ中は `accumulator` に足さなければ時間が止まります。次の節の本番の形のように、`frame_time` に上限を付ければ、デバッガで止めたあとに一気に走り出すこともありません。

### 本番に近い形

固定タイムステップで貯金箱から引く手順を、式にすると次のとおりです。

$$
n = \left\lfloor \frac{a}{\Delta t_{\text{固定}}} \right\rfloor, \qquad a \leftarrow a - n \, \Delta t_{\text{固定}}, \qquad \alpha = \frac{a}{\Delta t_{\text{固定}}}
$$

$a$ は貯金（`accumulator`、秒）、$\Delta t_{\text{固定}}$ は 1 回の Update が進める時間（1/60 秒）、$n$ はそのフレームで Update を呼ぶ回数です。$\lfloor\ \rfloor$ は切り捨てなので、$n$ は貯金から $\Delta t_{\text{固定}}$ を何回引けるかを表します。引いたあとの残り $a$ は次のフレームへ持ち越し、$\alpha$ は残りが 1 回ぶんのどこまで貯まっているかの割合（0 以上 1 未満）です。

たとえばフレームに 40 ミリ秒かかり、貯金がもともと 0 なら、$a = 0.040$、$n = \lfloor 0.040 \times 60 \rfloor = 2$ 回、残りは $0.040 - 2/60 \approx 0.0067$ 秒、$\alpha \approx 0.4$ です。4 ミリ秒のフレームなら $n = 0$ で Update は呼ばれず、貯金だけが増えます（$\alpha = 0.24$）。

```cpp
#include <algorithm>
#include <chrono>

void RunGame() {
  using Clock = std::chrono::steady_clock;
  constexpr double kFixedDt = 1.0 / 60.0;
  constexpr double kMaxFrameTime = 0.25;  // これ以上は切り捨てる（デバッガで止めた後など）

  auto previous = Clock::now();
  double accumulator = 0.0;

  while (IsRunning()) {
    auto now = Clock::now();
    double frame_time = std::chrono::duration<double>(now - previous).count();
    previous = now;
    frame_time = std::min(frame_time, kMaxFrameTime);  // 「死のスパイラル」を防ぐ

    ProcessInput();

    accumulator += frame_time;
    while (accumulator >= kFixedDt) {
      FixedUpdate(kFixedDt);  // 物理・当たり判定・ゲームロジック
      accumulator -= kFixedDt;
    }

    double alpha = accumulator / kFixedDt;  // 次の Update までの割合（0〜1）
    Render(alpha);                          // 前の状態と今の状態を alpha で補間して描く
  }
}
```

- `kMaxFrameTime`: 1 フレームの時間に上限を付ける。重すぎると Update が追いつかずさらに重くなる「死のスパイラル」を防ぐ
- `FixedUpdate`: 固定の dt で呼ばれる。物理やロジックはここ
- `alpha` と補間: Update が 60 回/秒でも 144Hz のモニタで滑らかに見せるために、前の位置と今の位置の間を描く

### 何をどこで更新するか

- 物理、当たり判定、AI、ゲームのルール: `FixedUpdate`（固定 dt）
- 入力の読み取り: フレームの最初
- アニメーション、カメラの追従、パーティクル: `Update(dt)`（可変 dt）か FixedUpdate
- 描画: `Render`（補間して描く）

Unity の `FixedUpdate` と `Update` の違いもこの考え方です。

### 待ち方（フレームレートの制限）

- 垂直同期（VSync）: モニタの更新に合わせて描画 API が待ってくれる。一番簡単で正確
- `std::this_thread::sleep_for`: OS の都合で長めに寝ることがあり正確ではない
- 忙しく待つ（ループで時間を見る）: 正確だが CPU を 100% 使う

## ゲームでの例

ライブラリ（DxLib、SDL、raylib、Siv3D など）を使う場合もループの形は同じです。

```cpp
while (ProcessMessage() == 0) {   // DxLib の例
  input.Update();
  scene_manager.Update(dt);
  scene_manager.Draw();
  ScreenFlip();                   // VSync で待つ
}
```

<!-- fig:fixed-step-accum:begin -->

<svg class="fig illust motion" data-fig="fixed-step-accum" viewBox="0 0 780 420" role="img"><rect x="0" y="0" width="780" height="420" rx="14" fill="#ffffff"/>
<defs><marker id="arr-fixed-step-accum" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="20" y="28" text-anchor="start" style="font-size:17px;font-weight:700;fill:#1f2937">固定タイムステップ: 描画の間隔がバラバラでも、物理は一定の刻みで進める</text>
<text x="70" y="100" text-anchor="start" style="font-size:13px;font-weight:700;fill:#2563eb">物理の刻み（1/60 秒ごと）</text>
<text x="70" y="215" text-anchor="start" style="font-size:13px;font-weight:700;fill:#e5aa28">描画フレーム（実際の経過時間）</text>
<line x1="70" y1="140" x2="710" y2="140" stroke="#94a3b8" stroke-width="2"/>
<line x1="70" y1="255" x2="710" y2="255" stroke="#94a3b8" stroke-width="2"/>
<rect x="115.6124031007752" y="235" width="8" height="40" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;1.0000" values="0;0;1;1"/></rect>
<text x="119.6124031007752" y="295" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b" opacity="0">10 ms<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;1.0000" values="0;0;1;1"/></text>
<rect x="214.8372093023256" y="235" width="8" height="40" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.1859;0.1862;1.0000" values="0;0;1;1"/></rect>
<text x="218.8372093023256" y="295" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b" opacity="0">20 ms<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.1859;0.1862;1.0000" values="0;0;1;1"/></text>
<rect x="149.68733850129198" y="120" width="6" height="40" fill="#2563eb" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.2066;0.2069;1.0000" values="0;0;1;1"/></rect>
<rect x="438.09302325581393" y="235" width="8" height="40" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.3032;0.3034;1.0000" values="0;0;1;1"/></rect>
<text x="442.09302325581393" y="295" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b" opacity="0">45 ms<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.3032;0.3034;1.0000" values="0;0;1;1"/></text>
<rect x="232.37467700258395" y="120" width="6" height="40" fill="#2563eb" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.3239;0.3241;1.0000" values="0;0;1;1"/></rect>
<rect x="315.06201550387595" y="120" width="6" height="40" fill="#2563eb" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.3239;0.3241;1.0000" values="0;0;1;1"/></rect>
<rect x="397.7493540051679" y="120" width="6" height="40" fill="#2563eb" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.3239;0.3241;1.0000" values="0;0;1;1"/></rect>
<rect x="517.4728682170542" y="235" width="8" height="40" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4204;0.4207;1.0000" values="0;0;1;1"/></rect>
<text x="521.4728682170542" y="295" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b" opacity="0">16 ms<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4204;0.4207;1.0000" values="0;0;1;1"/></text>
<rect x="480.43669250645996" y="120" width="6" height="40" fill="#2563eb" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4411;0.4414;1.0000" values="0;0;1;1"/></rect>
<rect x="557.1627906976744" y="235" width="8" height="40" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.5377;0.5379;1.0000" values="0;0;1;1"/></rect>
<text x="561.1627906976744" y="295" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b" opacity="0">8 ms<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.5377;0.5379;1.0000" values="0;0;1;1"/></text>
<rect x="706.0" y="235" width="8" height="40" fill="#e5aa28" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.6549;0.6552;1.0000" values="0;0;1;1"/></rect>
<text x="710.0" y="295" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b" opacity="0">30 ms<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.6549;0.6552;1.0000" values="0;0;1;1"/></text>
<rect x="563.1240310077519" y="120" width="6" height="40" fill="#2563eb" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.6756;0.6759;1.0000" values="0;0;1;1"/></rect>
<rect x="645.811369509044" y="120" width="6" height="40" fill="#2563eb" opacity="0"><animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.6756;0.6759;1.0000" values="0;0;1;1"/></rect>
<text x="390" y="345" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">実際の経過時間は、ばらつく（10〜45 ms）<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;1.0000" values="1;1;0;0"/></text>
<text x="390" y="345" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">フレーム 1（10 ms）: 物理を 0 回進める<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.0687;0.0690;0.1859;0.1862;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="345" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">フレーム 2（20 ms）: 物理を 1 回進める<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.1859;0.1862;0.3032;0.3034;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="345" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">フレーム 3（45 ms）: 物理を 3 回進める<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.3032;0.3034;0.4204;0.4207;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="345" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">フレーム 4（16 ms）: 物理を 1 回進める<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.4204;0.4207;0.5377;0.5379;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="345" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">フレーム 5（8 ms）: 物理を 0 回進める<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.5377;0.5379;0.6549;0.6552;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="345" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">フレーム 6（30 ms）: 物理を 2 回進める<animate attributeName="opacity" dur="14.5s" repeatCount="indefinite" keyTimes="0.0000;0.6549;0.6552;1.0000;1.0000" values="0;0;1;1;0"/></text>
<text x="390" y="385" text-anchor="middle" style="font-size:12px;font-weight:500;fill:#64748b">溜まった時間（アキュムレータ）から、1/60 秒ずつ引いて、引けた回数だけ物理を進める</text>
</svg>

<!-- fig:fixed-step-accum:end -->

## よくあるミス

??? failure "フレーム数で動かす"
    `x += 2;` を毎フレーム実行すると、60FPS と 144FPS で速さが 2 倍以上違います。`x += speed * dt;` にします。

??? failure "dt に上限を付けない"
    ウィンドウをドラッグしている間やデバッガで止めた後、dt が数秒になりキャラクターが壁をすり抜けて飛んでいきます。

??? failure "float で経過時間を足し続ける"
    長時間のプレイで誤差が溜まります。合計時間は `double` か整数の `std::chrono::nanoseconds` などで持ちます。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 入力 → 更新 → 描画 を毎フレーム繰り返す
    - [x] 動きは `速さ × dt`
    - [x] 物理・ロジックは固定タイムステップ、dt には上限
    - [x] 計測は `steady_clock`

## 関連ページ

- [std::chrono](../stl/utilities/chrono.md)
- [Gaffer On Games: Fix Your Timestep!](https://gafferongames.com/post/fix_your_timestep/)
