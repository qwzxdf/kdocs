---
title: 浮動小数点と数値の注意
tags:
  - ゲーム数学
---

# 浮動小数点と数値の注意

ゲームの計算は、ほとんど `float`（浮動小数点）で行います。しかし、**浮動小数点は実数を近似したもの**で誤差があります。`0.1 + 0.2 == 0.3` が成り立たない、`==` で比べると当たらない、原点から遠くでキャラが震える、といった現象は、どれも浮動小数点の性質から来ます。このページでは、ゲームで困りやすい数値の問題と、その対策をまとめます。

!!! tip "ポイント"
    - `float` は<strong>約 7 桁</strong>の精度。<strong>`double` は約 16 桁</strong>。
    - `==` で小数を比べない。許容誤差（イプシロン）で比べる。
    - 大きな値と小さな値の足し算は、小さい値が消える（桁落ち）。
    - 原点から遠いほど、精度が下がる。ワールドが広いと原点を動かす。
    - NaN・無限大は伝染する。ゼロ除算・負の平方根・`acos` の範囲外に注意。
    - 決定性（毎回同じ結果）が必要なら、固定小数点や環境を固定する。

## 浮動小数点の仕組み

`float`（32 ビット）は、**符号 1 ビット・指数 8 ビット・仮数 23 ビット**で数を表します。科学的記数法（$1.234 \times 10^5$）の 2 進数版です。

| 型 | ビット数 | 有効桁数（10 進） | 表せる範囲 | 使いどころ |
| --- | --- | --- | --- | --- |
| `float` | 32 | 約 7 桁 | 約 $\pm3.4 \times 10^{38}$ | ゲームの標準・GPU |
| `double` | 64 | 約 16 桁 | 約 $\pm1.8 \times 10^{308}$ | 精度が必要な計算・時刻・大きな座標 |
| `half`（16 ビット） | 16 | 約 3 桁 | 約 $\pm65504$ | GPU の中間値・圧縮 |

### 誤差が出る理由

0.1 は、2 進数で表すと無限に続く小数（0.000110011...）になり、有限のビット数で切る必要があります。そのため、ほんのわずかな誤差を持ちます。

```cpp
float a = 0.1f + 0.2f;
bool same = (a == 0.3f);
```

この `same` は `false` になることがあります。

### 精度は、値の大きさで変わる

浮動小数点の刻み幅は、値が大きいほど粗くなります。

- 1 付近: 0.0000001（$1.2 \times 10^{-7}$）
- 1,000 付近: 0.00006
- 100,000 付近: 0.008
- 1,000,000 付近: 0.06
- 16,777,216（$2^{24}$）以上: 整数でも、1 ずつ数えられない

原点から 10 km 離れた位置（1 単位 = 1 m）では、`float` の刻みは約 1 mm です。100 km 離れると約 8 mm、1000 km で約 6 cm になります。

<svg class="fig illust" data-fig="numeric-float-density" viewBox="0 0 780 250" role="img" aria-label="float の目盛りの間隔"><text x="20" y="24" class="fig-title">2 倍ごとに区間の幅が倍になり、各区間の目盛りの数は同じ。大きい数ほど目盛りが粗い</text><rect x="40" y="80" width="160" height="40" fill="#4c8bf5" fill-opacity="0.12" stroke="currentColor" stroke-opacity="0.5"/><line x1="40.0" y1="80.0" x2="40.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="60.0" y1="80.0" x2="60.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="80.0" y1="80.0" x2="80.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="100.0" y1="80.0" x2="100.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="120.0" y1="80.0" x2="120.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="140.0" y1="80.0" x2="140.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="160.0" y1="80.0" x2="160.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="180.0" y1="80.0" x2="180.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="200.0" y1="80.0" x2="200.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><text x="40" y="150" style="font-size:13px;font-weight:700">1 〜 2</text><text x="40" y="172" style="font-size:11px;">間隔 ＝ 1 × 2⁻²³</text><rect x="210" y="80" width="160" height="40" fill="#4c8bf5" fill-opacity="0.16999999999999998" stroke="currentColor" stroke-opacity="0.5"/><line x1="210.0" y1="80.0" x2="210.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="230.0" y1="80.0" x2="230.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="250.0" y1="80.0" x2="250.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="270.0" y1="80.0" x2="270.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="290.0" y1="80.0" x2="290.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="310.0" y1="80.0" x2="310.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="330.0" y1="80.0" x2="330.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="350.0" y1="80.0" x2="350.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="370.0" y1="80.0" x2="370.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><text x="210" y="150" style="font-size:13px;font-weight:700">2 〜 4</text><text x="210" y="172" style="font-size:11px;">間隔 ＝ 2 × 2⁻²³</text><rect x="380" y="80" width="160" height="40" fill="#4c8bf5" fill-opacity="0.22" stroke="currentColor" stroke-opacity="0.5"/><line x1="380.0" y1="80.0" x2="380.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="400.0" y1="80.0" x2="400.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="420.0" y1="80.0" x2="420.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="440.0" y1="80.0" x2="440.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="460.0" y1="80.0" x2="460.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="480.0" y1="80.0" x2="480.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="500.0" y1="80.0" x2="500.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="520.0" y1="80.0" x2="520.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="540.0" y1="80.0" x2="540.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><text x="380" y="150" style="font-size:13px;font-weight:700">4 〜 8</text><text x="380" y="172" style="font-size:11px;">間隔 ＝ 4 × 2⁻²³</text><rect x="550" y="80" width="160" height="40" fill="#4c8bf5" fill-opacity="0.27" stroke="currentColor" stroke-opacity="0.5"/><line x1="550.0" y1="80.0" x2="550.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="570.0" y1="80.0" x2="570.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="590.0" y1="80.0" x2="590.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="610.0" y1="80.0" x2="610.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="630.0" y1="80.0" x2="630.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="650.0" y1="80.0" x2="650.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="670.0" y1="80.0" x2="670.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="690.0" y1="80.0" x2="690.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><line x1="710.0" y1="80.0" x2="710.0" y2="120.0" stroke="currentColor" stroke-width="1" stroke-opacity="0.7"/><text x="550" y="150" style="font-size:13px;font-weight:700">8 〜 16</text><text x="550" y="172" style="font-size:11px;">間隔 ＝ 8 × 2⁻²³</text><text x="40" y="60" style="font-size:12px;">どの区間にも、同じ数（約 840 万個）の float があるが、区間の「幅」は倍々に広がる</text><text x="40" y="212" style="font-size:12px;">→ 大きな座標では、1 つ隣の float までの間隔が広がる（ワールドが広いと、細かい動きが表せない）</text></svg>

float の目盛りは、大きな数ほど粗くなります。誤差の許容値（イプシロン）を値の大きさに合わせる理由はここにあります。

## 比較の方法

### `==` を使わない

```cpp
bool NearlyEqual(float a, float b, float epsilon = 1e-5f) {
  return std::abs(a - b) <= epsilon;
}
```

| 方式 | 説明 |
| --- | --- |
| **絶対誤差** | $\lvert a - b\rvert \le \varepsilon$。0 付近の比較に向く。値が大きいと厳しすぎる |
| 相対誤差 | $\lvert a - b\rvert \le \varepsilon \cdot \max(\lvert a\rvert,\ \lvert b\rvert)$。大きな値の比較に向く。0 付近では使えない |
| 組み合わせ | 両方を使う（絶対誤差 $\le \varepsilon_{\mathrm{abs}}$ または 相対誤差の式） |
| ULP 比較 | 浮動小数点で何個離れているかで比べる（厳密） |

$a, b$ は比べる 2 つの値、$\varepsilon$（イプシロン）は「この差までは同じ値とみなす」許容誤差です。絶対誤差は、差そのものを $\varepsilon$ と比べます。相対誤差は、$\varepsilon$ に値の大きさを掛けるので、許容する差が値に比例して広がります。浮動小数点の刻み幅が値に比例する性質（上の節）に、合う考え方です。

数値で追います。$\varepsilon=10^{-5}$ とします。$a=1{,}000{,}000,\ b=1{,}000{,}000.0625$（`float` で隣り合う値）の差は 0.0625 で、絶対誤差の基準 $10^{-5}$ では、「違う値」になります。相対誤差なら、許容は $10^{-5}\times10^6=10$ で、「同じ値」です。逆に、$a=10^{-8},\ b=0$ は、相対誤差では許容が $0$ になるので、いつも「違う値」です。0 付近は、絶対誤差で見ます。コードの `NearlyEqualRelative` は、この 2 つを合わせたものです。

```cpp
bool NearlyEqualRelative(float a, float b, float rel_eps = 1e-5f, float abs_eps = 1e-8f) {
  float diff = std::abs(a - b);
  if (diff <= abs_eps) {
    return true;
  }
  return diff <= rel_eps * std::max(std::abs(a), std::abs(b));
}
```

### 0 との比較

- ほぼ 0 か: `std::abs(x) < 1e-6f`
- ゼロベクトルか: `LengthSquared() < 1e-12f`
- 符号の判定: `x > 0`・`x < 0` は、そのまま使ってよい（誤差による揺れは、境界付近のみ）

イプシロンの値は、扱う値の大きさで決めます。「長さ 1 の単位」で 1e-5がよく使われる値です。

### 範囲の判定

`x >= 0 && x <= 1` で、境界ぴったりの値が誤差で外れることがあります。わずかな余裕（$-\varepsilon$、$1 + \varepsilon$）を持たせるか、clamp してから使います。

## 桁落ちと情報落ち

### 情報落ち（大きい値に小さい値を足す）

```cpp
float big = 16777216.0f;
big += 1.0f;
```

`big` は、**16777216 のまま**で、1 が消えます（刻みが 2 になるため）。

- 経過時間を `float` の秒で積算: 長時間（数時間）たつと、1 フレーム分の足し算が消える（時間が進まなくなる）
- スコアを `float` で: 大きな値で、1 点が足せなくなる
- 座標を毎フレーム足す: 原点から遠いと小さな動きが消える（動かないのに見える）

対策：時間は `double`（または整数のミリ秒・マイクロ秒）で保持し、ゲームの値は `int`（整数）で持ちます。

### 桁落ち（近い値の引き算）

ほぼ同じ値どうしを引くと、有効桁が失われ、誤差が相対的に大きくなります。

- 遠い 2 点の差: 大きな座標どうしを引くと、近い物の相対位置の精度が落ちる
- 2 次方程式の解の公式: 条件によって、一方の解の精度が落ちる（別の式に書き換える）
- $1 - \cos\theta$（小さな $\theta$）: $2\sin^2(\theta/2)$ に書き換える（$\theta=0.001$ ラジアンで、`float` の `1 - cos` は約 $4.77\times10^{-7}$、書き換えた式は約 $5.0\times10^{-7}$。正しい値は $5.0\times10^{-7}$ なので、前者は約 5% ずれる）

### 足し算の順序

`float` の足し算は、順序で結果が変わる（結合法則が成り立たない）。大量の小さな値を足すときは、小さい順に足す、または Kahan 加算（誤差を補正しながら足す）、`double` で足す、といった対策があります。

## 大きなワールドの精度

**原点から遠い位置**でキャラが震える・モデルが歪む・影がずれる問題があります。`float` の刻みが粗くなるためです。

- 原点シフト（フローティング オリジン）: プレイヤーが原点から離れたら、世界全体を逆方向へずらして、プレイヤーを原点付近に戻す
- カメラ相対の座標で描画: 描画のとき、カメラ位置を引いた座標を GPU へ渡す（引き算を `double` で行う）
- 座標を `double` で持つ: ワールド上の絶対位置は `double`。GPU 用だけ `float` に変換
- セル（区画）＋ ローカル座標: 位置を区画の番号（整数）と、区画内の座標（`float`）で持つ
- 物理エンジンの倍精度ビルド: Jolt の `JPH_DOUBLE_PRECISION`（[Jolt](../libs/jolt/index.md)）

```cpp
struct WorldPosition {
  int64_t cell_x;
  int64_t cell_z;
  Vector3 local;
};
```

## NaN と無限大

- <strong>`inf`（無限大）</strong>: `1.0f / 0.0f`
- `NaN`（非数）: `0.0f / 0.0f`・`sqrt(-1)`・`inf - inf`・`acos(1.1)`

NaN の性質：

- 伝染する: NaN を含む計算の結果は、全部 NaN になる
- 自分自身と等しくない: `nan == nan` は false。`isnan` で調べる
- 比較はすべて false: `nan < 1`・`nan > 1` も false（`if` の分岐が予想外になる）
- 1 つの NaN が全体を壊す: キャラの位置が NaN になると、画面から消え、カメラも NaN になる

```cpp
bool IsValid(float x) {
  return std::isfinite(x);
}
```

### NaN が出やすい箇所

- ゼロベクトルの正規化: 長さを確認する（[ベクトル公式](vector-recipes.md)）
- `acos`・`asin` の引数が範囲外: `std::clamp(x, -1.0f, 1.0f)`
- `sqrt` に負の値: `std::max(0.0f, x)`
- `dt = 0` での割り算: `dt` が 0 でないか確認
- `log(0)`・`pow(0, 負)`: 範囲を確認
- 逆補間の `b - a = 0`: 範囲が 0 でないことを確認

### デバッグ

- `assert(std::isfinite(x))`: 主要な値の更新後に確認する（デバッグビルド）
- 浮動小数点例外を有効にする: NaN が出たその場で止める（`_controlfp_s` で有効化。Visual Studio で止まる）
- 発生源を探す: NaN は伝染するので、最初に出た場所を見つける

## 整数の注意

- <strong>オーバーフロー（符号あり）</strong>: `int` の範囲（約 ±21 億）を超えると未定義動作（[未定義動作](../basics/ub.md)）
- 符号なしの引き算: `size_t a = 3, b = 5; a - b` は、巨大な値になる
- 整数の割り算: `5 / 2 = 2`（切り捨て）。`float` が欲しいなら、キャストする
- 負の数の `%`: `-7 % 3 = -1`（C++）。正の剰余が欲しいなら、補正する
- 符号付きと符号なしの比較: 意図しない変換が起きる。型をそろえる

```cpp
int PositiveMod(int a, int n) {
  int r = a % n;
  return r < 0 ? r + n : r;
}
```

マップの端でループ（0 の左は最後のセル）させたいときに、`PositiveMod` が必要です。

### 丸め

| 関数 | 動き | -2.5 | 2.5 |
| --- | --- | --- | --- |
| `floor` | 負の無限大方向へ | -3 | 2 |
| `ceil` | 正の無限大方向へ | -2 | 3 |
| `trunc`（`static_cast<int>`） | 0 の方向へ | -2 | 2 |
| `round` | 四捨五入（0 から遠い方へ） | -3 | 3 |
| `nearbyint`・`lrint` | 偶数丸め（銀行丸め） | -2 | 2 |

キャストは `trunc` です。負の数で `floor` が欲しいときは、明示的に `std::floor` を使います。

## 固定小数点と決定性

**同じ入力から、毎回同じ結果**が必要なゲーム（格闘ゲーム・RTS・ロックステップ通信のオンライン対戦）では浮動小数点の違いが問題になります。

- CPU・コンパイラの違い: 命令の順序・最適化・FMA で結果がわずかに違う
- SIMD・x87 の精度: 中間の精度が違う
- 三角関数の実装: ライブラリで末尾の桁が違う

- 固定小数点: 整数で小数を表す（例：$1/65536$ 単位）。どの環境でも同じ結果
- コンパイラの設定を固定: `/fp:strict`・FMA 無効・同じコンパイラ・同じオプション
- 整数だけで計算: ダメージ・位置を整数で
- 同期用の値は整数: 状態のハッシュでずれを検出

```cpp
using Fixed = int32_t;
constexpr int kFractionBits = 16;

constexpr Fixed ToFixed(float v) { return static_cast<Fixed>(v * (1 << kFractionBits)); }
constexpr float ToFloat(Fixed v) { return static_cast<float>(v) / (1 << kFractionBits); }
constexpr Fixed Mul(Fixed a, Fixed b) { return static_cast<Fixed>((static_cast<int64_t>(a) * b) >> kFractionBits); }
```

- 乗算は 64 ビットで: 途中でオーバーフローしないように
- 範囲が狭い: 16.16 形式なら、約 $\pm32768$（整数部が 16 ビットなので $\pm2^{15}$）、刻みは $1/65536\approx0.0000153$。範囲を設計する
- 三角関数などは、テーブル: 事前計算の表を引く（環境に依存しない）

## 数値の単位

- **単位を統一**: メートル・秒・ラジアンで（ピクセル・フレーム・度は境界で変換）
- 大きさの目安: `float` が得意なのは、0.001〜10000 程度（上の刻み幅で、10000 付近の刻みは約 0.001）。それを超える単位は避ける（ミリメートル単位で数十 km は、精度が不足）
- 時間の単位: 秒（`float` の `dt`）。長期の時刻は `double` や整数

<!-- fig:float-spacing:begin -->

<svg class="fig illust motion" data-fig="float-spacing" viewBox="0 0 780 440" role="img"><rect x="0" y="0" width="780" height="440" rx="14" fill="#ffffff"/>
<defs><marker id="arr-float-spacing" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="20" y="28" text-anchor="start" style="font-size:17px;font-weight:700;fill:#1f2937">float は、値が大きいほど、隣り合う数の間隔が広がる</text>
<rect x="70" y="70" width="640" height="250" fill="#ffffff" stroke="#94a3b8" stroke-width="1.5"/>
<line x1="230.0" y1="70" x2="230.0" y2="320" stroke="#e2e8f0" stroke-width="1"/>
<line x1="70" y1="132.5" x2="710" y2="132.5" stroke="#e2e8f0" stroke-width="1"/>
<line x1="390.0" y1="70" x2="390.0" y2="320" stroke="#e2e8f0" stroke-width="1"/>
<line x1="70" y1="195.0" x2="710" y2="195.0" stroke="#e2e8f0" stroke-width="1"/>
<line x1="550.0" y1="70" x2="550.0" y2="320" stroke="#e2e8f0" stroke-width="1"/>
<line x1="70" y1="257.5" x2="710" y2="257.5" stroke="#e2e8f0" stroke-width="1"/>
<text x="70" y="62" text-anchor="start" style="font-size:12px;font-weight:500;fill:#64748b">隣の値までの間隔 (2 の何乗か)</text>
<text x="710" y="356" text-anchor="end" style="font-size:12px;font-weight:500;fill:#64748b">値の大きさ (2 の何乗か)</text>
<text x="70.0" y="338" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b">2^0</text>
<text x="176.67" y="338" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b">2^4</text>
<text x="283.33" y="338" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b">2^8</text>
<text x="390.0" y="338" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b">2^12</text>
<text x="496.67" y="338" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b">2^16</text>
<text x="603.33" y="338" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b">2^20</text>
<text x="710.0" y="338" text-anchor="middle" style="font-size:11px;font-weight:500;fill:#64748b">2^24</text>
<path d="M70.0,320.0 L72.67,320.0 L75.33,320.0 L78.0,320.0 L80.67,320.0 L83.33,320.0 L86.0,320.0 L88.67,320.0 L91.33,320.0 L94.0,320.0 L96.67,310.0 L99.33,310.0 L102.0,310.0 L104.67,310.0 L107.33,310.0 L110.0,310.0 L112.67,310.0 L115.33,310.0 L118.0,310.0 L120.67,310.0 L123.33,300.0 L126.0,300.0 L128.67,300.0 L131.33,300.0 L134.0,300.0 L136.67,300.0 L139.33,300.0 L142.0,300.0 L144.67,300.0 L147.33,300.0 L150.0,290.0 L152.67,290.0 L155.33,290.0 L158.0,290.0 L160.67,290.0 L163.33,290.0 L166.0,290.0 L168.67,290.0 L171.33,290.0 L174.0,290.0 L176.67,280.0 L179.33,280.0 L182.0,280.0 L184.67,280.0 L187.33,280.0 L190.0,280.0 L192.67,280.0 L195.33,280.0 L198.0,280.0 L200.67,280.0 L203.33,270.0 L206.0,270.0 L208.67,270.0 L211.33,270.0 L214.0,270.0 L216.67,270.0 L219.33,270.0 L222.0,270.0 L224.67,270.0 L227.33,270.0 L230.0,260.0 L232.67,260.0 L235.33,260.0 L238.0,260.0 L240.67,260.0 L243.33,260.0 L246.0,260.0 L248.67,260.0 L251.33,260.0 L254.0,260.0 L256.67,250.0 L259.33,250.0 L262.0,250.0 L264.67,250.0 L267.33,250.0 L270.0,250.0 L272.67,250.0 L275.33,250.0 L278.0,250.0 L280.67,250.0 L283.33,240.0 L286.0,240.0 L288.67,240.0 L291.33,240.0 L294.0,240.0 L296.67,240.0 L299.33,240.0 L302.0,240.0 L304.67,240.0 L307.33,240.0 L310.0,230.0 L312.67,230.0 L315.33,230.0 L318.0,230.0 L320.67,230.0 L323.33,230.0 L326.0,230.0 L328.67,230.0 L331.33,230.0 L334.0,230.0 L336.67,220.0 L339.33,220.0 L342.0,220.0 L344.67,220.0 L347.33,220.0 L350.0,220.0 L352.67,220.0 L355.33,220.0 L358.0,220.0 L360.67,220.0 L363.33,210.0 L366.0,210.0 L368.67,210.0 L371.33,210.0 L374.0,210.0 L376.67,210.0 L379.33,210.0 L382.0,210.0 L384.67,210.0 L387.33,210.0 L390.0,200.0 L392.67,200.0 L395.33,200.0 L398.0,200.0 L400.67,200.0 L403.33,200.0 L406.0,200.0 L408.67,200.0 L411.33,200.0 L414.0,200.0 L416.67,190.0 L419.33,190.0 L422.0,190.0 L424.67,190.0 L427.33,190.0 L430.0,190.0 L432.67,190.0 L435.33,190.0 L438.0,190.0 L440.67,190.0 L443.33,180.0 L446.0,180.0 L448.67,180.0 L451.33,180.0 L454.0,180.0 L456.67,180.0 L459.33,180.0 L462.0,180.0 L464.67,180.0 L467.33,180.0 L470.0,170.0 L472.67,170.0 L475.33,170.0 L478.0,170.0 L480.67,170.0 L483.33,170.0 L486.0,170.0 L488.67,170.0 L491.33,170.0 L494.0,170.0 L496.67,160.0 L499.33,160.0 L502.0,160.0 L504.67,160.0 L507.33,160.0 L510.0,160.0 L512.67,160.0 L515.33,160.0 L518.0,160.0 L520.67,160.0 L523.33,150.0 L526.0,150.0 L528.67,150.0 L531.33,150.0 L534.0,150.0 L536.67,150.0 L539.33,150.0 L542.0,150.0 L544.67,150.0 L547.33,150.0 L550.0,140.0 L552.67,140.0 L555.33,140.0 L558.0,140.0 L560.67,140.0 L563.33,140.0 L566.0,140.0 L568.67,140.0 L571.33,140.0 L574.0,140.0 L576.67,130.0 L579.33,130.0 L582.0,130.0 L584.67,130.0 L587.33,130.0 L590.0,130.0 L592.67,130.0 L595.33,130.0 L598.0,130.0 L600.67,130.0 L603.33,120.0 L606.0,120.0 L608.67,120.0 L611.33,120.0 L614.0,120.0 L616.67,120.0 L619.33,120.0 L622.0,120.0 L624.67,120.0 L627.33,120.0 L630.0,110.0 L632.67,110.0 L635.33,110.0 L638.0,110.0 L640.67,110.0 L643.33,110.0 L646.0,110.0 L648.67,110.0 L651.33,110.0 L654.0,110.0 L656.67,100.0 L659.33,100.0 L662.0,100.0 L664.67,100.0 L667.33,100.0 L670.0,100.0 L672.67,100.0 L675.33,100.0 L678.0,100.0 L680.67,100.0 L683.33,90.0 L686.0,90.0 L688.67,90.0 L691.33,90.0 L694.0,90.0 L696.67,90.0 L699.33,90.0 L702.0,90.0 L704.67,90.0 L707.33,90.0 L710.0,80.0" fill="none" stroke="#e5484d" stroke-width="4" opacity="1"/>
<circle cx="70.0" cy="320.0" r="7" fill="#1f2937"><animate attributeName="cx" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.0741;0.0818;0.0895;0.0972;0.1049;0.1127;0.1204;0.1281;0.1358;0.1435;0.1512;0.1590;0.1667;0.1744;0.1821;0.1898;0.1975;0.2052;0.2130;0.2207;0.2284;0.2361;0.2438;0.2515;0.2593;0.2670;0.2747;0.2824;0.2901;0.2978;0.3056;0.3133;0.3210;0.3287;0.3364;0.3441;0.3519;0.3596;0.3673;0.3750;0.3827;0.3904;0.3981;0.4059;0.4136;0.4213;0.4290;0.4367;0.4444;0.4522;0.4599;0.4676;0.4753;0.4830;0.4907;0.4985;0.5062;0.5139;0.5216;0.5293;0.5370;0.5448;0.5525;0.5602;0.5679;0.5756;0.5833;0.5910;0.5988;0.6065;0.6142;0.6219;0.6296;0.6373;0.6451;0.6528;0.6605;0.6682;0.6759;0.6836;0.6914;0.6991;0.7068;0.7145;0.7222;0.7299;0.7377;0.7454;0.7531;0.7608;0.7685;0.7762;0.7840;0.7917;0.7994;0.8071;0.8148;1.0000" values="70;70;76.67;83.33;90;96.67;103.33;110;116.67;123.33;130;136.67;143.33;150;156.67;163.33;170;176.67;183.33;190;196.67;203.33;210;216.67;223.33;230;236.67;243.33;250;256.67;263.33;270;276.67;283.33;290;296.67;303.33;310;316.67;323.33;330;336.67;343.33;350;356.67;363.33;370;376.67;383.33;390;396.67;403.33;410;416.67;423.33;430;436.67;443.33;450;456.67;463.33;470;476.67;483.33;490;496.67;503.33;510;516.67;523.33;530;536.67;543.33;550;556.67;563.33;570;576.67;583.33;590;596.67;603.33;610;616.67;623.33;630;636.67;643.33;650;656.67;663.33;670;676.67;683.33;690;696.67;703.33;710;710"/><animate attributeName="cy" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.0741;0.0818;0.0895;0.0972;0.1049;0.1127;0.1204;0.1281;0.1358;0.1435;0.1512;0.1590;0.1667;0.1744;0.1821;0.1898;0.1975;0.2052;0.2130;0.2207;0.2284;0.2361;0.2438;0.2515;0.2593;0.2670;0.2747;0.2824;0.2901;0.2978;0.3056;0.3133;0.3210;0.3287;0.3364;0.3441;0.3519;0.3596;0.3673;0.3750;0.3827;0.3904;0.3981;0.4059;0.4136;0.4213;0.4290;0.4367;0.4444;0.4522;0.4599;0.4676;0.4753;0.4830;0.4907;0.4985;0.5062;0.5139;0.5216;0.5293;0.5370;0.5448;0.5525;0.5602;0.5679;0.5756;0.5833;0.5910;0.5988;0.6065;0.6142;0.6219;0.6296;0.6373;0.6451;0.6528;0.6605;0.6682;0.6759;0.6836;0.6914;0.6991;0.7068;0.7145;0.7222;0.7299;0.7377;0.7454;0.7531;0.7608;0.7685;0.7762;0.7840;0.7917;0.7994;0.8071;0.8148;1.0000" values="320;320;320;320;320;310;310;310;310;300;300;300;300;290;290;290;290;280;280;280;280;270;270;270;270;260;260;260;260;250;250;250;250;240;240;240;240;230;230;230;230;220;220;220;220;210;210;210;210;200;200;200;200;190;190;190;190;180;180;180;180;170;170;170;170;160;160;160;160;150;150;150;150;140;140;140;140;130;130;130;130;120;120;120;120;110;110;110;110;100;100;100;100;90;90;90;90;80;80"/></circle>
<text x="390" y="395" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">値 1 付近: 間隔 約 0.0000001（1.2e-7）<animate attributeName="opacity" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.0738;0.0741;0.2590;0.2593;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="395" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">値 1,000 付近: 間隔 約 0.00006（6.1e-5）<animate attributeName="opacity" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.2590;0.2593;0.4441;0.4444;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="395" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">値 100,000 付近: 間隔 約 0.008<animate attributeName="opacity" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.4441;0.4444;0.6293;0.6296;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="395" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">値 16,777,216 (2^24): 間隔 2 → 1 を足しても変わらない<animate attributeName="opacity" dur="13.5s" repeatCount="indefinite" keyTimes="0.0000;0.6293;0.6296;0.8145;0.8148;1.0000" values="0;0;1;1;0;0"/></text>
</svg>

<!-- fig:float-spacing:end -->

## よくあるミス

??? failure "`==` で `float` を比べる"
    イプシロンで比べます。

??? failure "ゼロベクトルを正規化して NaN"
    長さを確認します。

??? failure "`acos` の引数に 1.0000001 を渡して NaN"
    `clamp` します。

??? failure "経過時間を `float` で積算して、時間が止まる"
    `double` か、整数で持ちます。

??? failure "原点から遠い所で、キャラが震える"
    原点シフト・カメラ相対・倍精度を使います。

??? failure "負の数を `static_cast<int>` して、`floor` と違う結果になる"
    切り捨て（0 方向）です。`std::floor` を使います。

??? failure "格闘ゲームで、環境によって結果が違う"
    固定小数点・整数計算にします。

## これだけ覚える

!!! abstract "まとめ"
    - [x] `float` は<strong>約 7 桁</strong>。`==` で比べず、イプシロンで
    - [x] 大きい値に小さい値を足すと消える。時間・スコアは `double` か整数
    - [x] 原点から遠いと精度が落ちる：原点シフト・カメラ相対
    - [x] NaN は伝染する。ゼロ割り・`acos` の範囲・負の `sqrt` に注意
    - [x] 整数：オーバーフロー・符号なしの引き算・負の `%`・丸め
    - [x] 決定性が必要なら固定小数点

## 関連ページ

- [ゲーム数学](index.md)
- [三角関数と角度](trigonometry.md)
- [ゲームでよく使うベクトル公式](vector-recipes.md)
- [未定義動作](../basics/ub.md)
- [Jolt Physics](../libs/jolt/index.md)
