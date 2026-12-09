---
title: ImSequencer
tags:
  - 外部ライブラリ
  - GUI
---

# ImSequencer

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="ver ver-11">C++11〜</span>
`#include "ImSequencer.h"`
</div>

**ImSequencer**（イムシーケンサー）は、[ImGuizmo](imguizmo.md) と同じ作者のリポジトリに入っている、タイムライン（シーケンサー）を出す ImGui の部品です。動画編集ソフトや Unity の Timeline のような横軸が時間（フレーム）で、縦に項目が並びそれぞれの項目が「いつからいつまで」を帯で表す画面を作れます。アニメーションのクリップ、エフェクトの発生タイミング、カットシーンのイベントなどをマウスで編集できます。使い方は自分のデータを `SequenceInterface` という決まった窓口（インターフェース）でライブラリに見せる形です。

!!! tip "ポイント"
    - 自分の **データ（項目の一覧）を持つクラス**を作り**`ImSequencer::SequenceInterface` を継承**して、決まった関数を実装する。
    - 毎フレーム、<strong>`ImSequencer::Sequencer(...)` を呼ぶ</strong>。現在のフレーム・開閉・選択・表示の先頭フレームは、自分の変数を渡してライブラリに更新してもらう。
    - 項目の「開始・終了フレーム」は、<strong>ポインタ（`int*`）を渡す</strong>ので、ライブラリがマウス操作で書き換える。
    - オプションのフラグで、追加・削除・フレームの移動・コピペのどれを許すかを決める。
    - 項目の中の絵（カーブなど）は、`CustomDraw` で自由に描ける。

!!! info "このページを読む前に"
    - [Dear ImGui](index.md)（このセクション全体の地図と読む順番）
    - [Dear ImGui の導入（Visual Studio）](install.md)（ImGui の入れ方）

## 導入（Visual Studio）

ImSequencer は ImGuizmo のリポジトリに含まれています。[Dear ImGui の導入](install.md) を済ませてから、**ソースを 2 つ追加**します。

1. [ImGuizmo（GitHub）](https://github.com/CedricGuillemet/ImGuizmo) を取得して、`third_party/ImGuizmo/` に置く
2. ソリューション エクスプローラーで、プロジェクトに追加する

- `ImSequencer.h` / `ImSequencer.cpp`: タイムライン本体
- `ImCurveEdit.h` / `ImCurveEdit.cpp`: カーブ エディタ（項目の中にカーブを描いて編集したいときだけ）

3. 追加のインクルード ディレクトリ に `$(SolutionDir)third_party\ImGuizmo` を追加する
4. `imgui_internal.h` を使うので ImGui のインクルード パスも通っていること

!!! note "vcpkg"
    `vcpkg install imguizmo:x64-windows` で入る ImGuizmo には、ImSequencer も含まれていることが多いです。`vcpkg search imguizmo` とインストール先の `include` フォルダーを確認してください。

## 画面のしくみ

<div class="anim" data-type="graph" data-label="タイムライン：帯をドラッグして編集する">
n r1 走る 0 0
n r2 ジャンプ 2 1
n r3 爆発 1 2
# 横が時間（フレーム）。帯の左端が開始、右端が終了
---
n r1 走る 1 0 hit
n r2 ジャンプ 2 1
n r3 爆発 1 2
# 帯をドラッグすると開始・終了フレームがまとめて動く（start / end の変数が書き換わる）
---
n r1 走る 1 0
n r2 ジャンプ 2 1 hit
n r3 爆発 3 2 hit
# ほかの項目も同じように動かせる。現在のフレームの縦線は目盛りをクリックして動かす
</div>


- 項目の**帯の端をドラッグ**すると、開始・終了フレームが変わる
- 帯の中をドラッグすると帯ごと前後に動く
- 上の目盛りをクリックすると、現在のフレームが動く
- マウス ホイールで時間軸がスクロールする

## 基本の使い方

最小の実装です。3 種類の項目（アニメーション、効果音、エフェクト）が並んだタイムラインを作ります。

```cpp
#include <string>
#include <vector>

#include "ImSequencer.h"
#include "imgui.h"

// 1 つの項目（時間軸の上の 1 本の帯）
struct Clip {
  int type;   // 項目の種類（0: アニメ、1: 効果音、2: エフェクト）
  int start;  // 開始フレーム
  int end;    // 終了フレーム
  bool expanded = false;
};

// ライブラリに自分のデータを見せる窓口
class MySequence : public ImSequencer::SequenceInterface {
 public:
  int GetFrameMin() const override { return frame_min_; }
  int GetFrameMax() const override { return frame_max_; }
  int GetItemCount() const override { return static_cast<int>(clips_.size()); }

  // index 番目の項目の情報をポインタで教える（start / end はマウスで書き換えられる）
  void Get(int index, int** start, int** end, int* type, unsigned int* color) override {
    Clip& clip = clips_[index];
    if (color) {
      *color = kColors[clip.type];
    }
    if (start) {
      *start = &clip.start;
    }
    if (end) {
      *end = &clip.end;
    }
    if (type) {
      *type = clip.type;
    }
  }

  void Add(int type) override { clips_.push_back({type, 0, 10}); }  // 「追加」で呼ばれる
  void Del(int index) override { clips_.erase(clips_.begin() + index); }
  void Duplicate(int index) override { clips_.push_back(clips_[index]); }

  size_t GetCustomHeight(int index) override {
    return clips_[index].expanded ? 300 : 0;  // 開いたときの追加の高さ
  }

  // 項目の種類
  int GetItemTypeCount() const override { return 3; }
  const char* GetItemTypeName(int type) const override { return kTypeNames[type]; }
  const char* GetItemLabel(int index) const override {
    static char label[64];
    snprintf(label, sizeof(label), "%s", kTypeNames[clips_[index].type]);
    return label;
  }

  int frame_min_ = 0;
  int frame_max_ = 100;
  std::vector<Clip> clips_;

 private:
  static constexpr const char* kTypeNames[3] = {"アニメーション", "効果音", "エフェクト"};
  static constexpr unsigned int kColors[3] = {0xFFAA8844, 0xFF44AA88, 0xFF8844AA};
};

// ---- 毎フレーム ----
void DrawTimeline(MySequence& sequence) {
  static int current_frame = 0;      // 現在のフレーム（縦線の位置）
  static bool expanded = true;       // タイムラインの開閉
  static int selected_entry = -1;    // 選択中の項目
  static int first_frame = 0;        // 表示の先頭フレーム（スクロール）

  ImGui::Begin("タイムライン");
  ImSequencer::Sequencer(&sequence, &current_frame, &expanded, &selected_entry,
                         &first_frame,
                         ImSequencer::SEQUENCER_EDIT_STARTEND |  // 端をドラッグできる
                             ImSequencer::SEQUENCER_ADD |        // 追加できる
                             ImSequencer::SEQUENCER_DEL |        // 削除できる
                             ImSequencer::SEQUENCER_CHANGE_FRAME);  // 現在のフレームを動かせる
  ImGui::End();
}
```

### 流れ

<svg class="fig flow" viewBox="0 0 570 172" role="img" aria-label="ImSequencer のデータの流れ"><defs><marker id="fl57298" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">ImSequencer のデータの流れ</text><line x1="141.0" y1="124.0" x2="199.0" y2="124.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl57298)"/><text x="170.0" y="118.0" text-anchor="middle" style="font-size:12px">Get で見せる</text><line x1="370.0" y1="124.0" x2="428.0" y2="124.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl57298)"/><text x="399.0" y="118.0" text-anchor="middle" style="font-size:12px">毎フレーム</text><path d="M486.5,102.0 Q284.8,50.0 83.0,102.0" fill="none" stroke="currentColor" stroke-width="2" marker-end="url(#fl57298)"/><text x="284.8" y="64.0" text-anchor="middle" style="font-size:12px">直接書き換え</text><rect x="28.0" y="104.0" width="110" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="83.0" y="124.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">自分のデータ</text><rect x="202.0" y="104.0" width="165" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="284.5" y="124.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">SequenceInterface</text><rect x="431.0" y="104.0" width="111" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="486.5" y="124.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">Sequencer()</text></svg>


## 関数・型の詳しい説明

### Sequencer {#sequencer}

```cpp
namespace ImSequencer {
bool Sequencer(SequenceInterface* sequencer, int* currentFrame, bool* expanded,
               int* selectedEntry, int* firstFrame, int sequenceOptions);
}
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `sequencer` | `SequenceInterface*` | 自分のデータを見せる `SequenceInterface` |
| `currentFrame` | `int*` | **現在のフレーム**の変数へのポインタ。マウスで動かすと書き換わる |
| `expanded` | `bool*` | タイムライン全体が開いているかの変数へのポインタ（折りたたみ用） |
| `selectedEntry` | `int*` | 選択中の項目の番号へのポインタ（選択がなければ `-1`） |
| `firstFrame` | `int*` | 画面左端のフレームへのポインタ（スクロール位置） |
| `sequenceOptions` | `int` | 許可する操作のフラグ（[オプション](#options)） |

- 戻り値: 今のフレームにユーザーが何かを操作したとき `true`
- `currentFrame`、`expanded`、`selectedEntry`、`firstFrame` は自分で持っている変数（`static` やメンバ）を渡します。毎フレーム新しく作ると状態が保持されません
- `ImGui::Begin` と `End` の間で呼びます
- ヘッダーのコメントは戻り値を「選択が行われたら `true`」と書いています。実際の更新は、引数のポインターから受け取ります
- `expanded` を `nullptr` にすると折りたたみのボタンは出ず常に開いた状態になります。`currentFrame` と `firstFrame` もソースが `nullptr` を確かめる箇所があり省けます

#### 内部のしくみ（ソースから）

ソースを読むと次のことが分かります。ここに挙げるものはすべて `ImSequencer.cpp` の挙動です。

- **ズームの状態は関数内の `static` 変数に入っています。** 1 フレームの幅（ピクセル）は、初期値が 10 で 0.1 から 50 の範囲に収められ目標値へ向けて毎フレーム 0.33 ずつ近づきます。つまり、ウィンドウ 1 つにシーケンサーを 2 つ出すとズームが共有されます
- **目盛りの間隔はズームに合わせて自動で変わります。** ラベルの間が約 150 ピクセル以上になるまで、間隔を広げます
- **帯の描画は `Get` が返した開始と終了のフレームを含みます。** 右端は終了フレームの次の境（`終了 × 幅 + 幅`）までです。1 フレームだけの項目は幅が 1 フレーム分になります
- **Alt を押しながら、マウスの中ボタンをドラッグすると、表示範囲がスクロールします。** ウィンドウにフォーカスがあるときだけ動きます
- **画面下のスクロール バーはズーム バーを兼ねています。** バーの両端のつまみをドラッグすると、ズームします。マウス ホイールでのズームはソースでは `#if 0` の中にあり無効です
- **項目の追加はヘッダーの「＋」ボタンで開く `addEntry` のポップアップから行います。** `GetItemTypeCount()` 個の種類を選択肢に並べ選ぶと `Add(type)` を呼んで、新しい項目を選択状態にします
- **「−」ボタンは各項目の左にあります。** 押すとそのフレームの描画の後で `Del(index)` が呼ばれ選択中の項目なら選択が外れます。複製も同じように描画の後で `Duplicate(index)` が呼ばれます
- **`BeginEdit(index)` は帯をつかんだ瞬間に `EndEdit()` は、離したときに呼ばれます。** 端をつかむか中をつかむかで、動かす対象（開始、終了、両方）が変わります


### SequenceInterface {#interface}

```cpp
struct SequenceInterface {
  virtual int GetFrameMin() const = 0;
  virtual int GetFrameMax() const = 0;
  virtual int GetItemCount() const = 0;

  virtual void BeginEdit(int /*index*/) {}
  virtual void EndEdit() {}
  virtual int GetItemTypeCount() const { return 0; }
  virtual const char* GetItemTypeName(int /*typeIndex*/) const { return ""; }
  virtual const char* GetItemLabel(int /*index*/) const { return ""; }
  virtual const char* GetCollapseFmt() const { return "%d Frames / %d entries"; }

  virtual void Get(int index, int** start, int** end, int* type, unsigned int* color) = 0;
  virtual void Add(int /*type*/) {}
  virtual void Del(int /*index*/) {}
  virtual void Duplicate(int /*index*/) {}
  virtual void Copy() {}
  virtual void Paste() {}

  virtual size_t GetCustomHeight(int /*index*/) { return 0; }
  virtual void DoubleClick(int /*index*/) {}
  virtual void CustomDraw(int index, ImDrawList* draw_list, const ImRect& rc,
                          const ImRect& legendRect, const ImRect& clippingRect,
                          const ImRect& legendClippingRect) {}
  virtual void CustomDrawCompact(int index, ImDrawList* draw_list, const ImRect& rc,
                                 const ImRect& clippingRect) {}
};
```

必ず実装する（`= 0`）のは `GetFrameMin`、`GetFrameMax`、`GetItemCount`、`Get` の 4 つです。ほかは必要なものだけ上書きします。

| 関数 | 何を返す・何をする |
| --- | --- |
| `GetFrameMin()` / `GetFrameMax()` | タイムライン全体の最小・最大のフレーム |
| `GetItemCount()` | 項目の数 |
| `Get(index, &start, &end, &type, &color)` | `index` 番目の項目の開始・終了フレームへのポインタ、種類、帯の色（`0xAABBGGRR`）を設定する |
| `GetItemTypeCount()` / `GetItemTypeName(type)` | 「追加」で選べる種類の数とその名前 |
| `GetItemLabel(index)` | 左の一覧に出す項目の名前 |
| `Add(type)` | 「追加」で種類 `type` の項目を作る |
| `Del(index)` | 項目を削除する |
| `Duplicate(index)` | 項目を複製する |
| `Copy()` / `Paste()` | コピー・貼り付け（`SEQUENCER_COPYPASTE` が有効なとき） |
| `BeginEdit(index)` / `EndEdit()` | 帯をドラッグし始めたとき・終わったときに呼ばれる。アンドゥ用に操作の前後の状態を保存するのに使う |
| `GetCustomHeight(index)` | その項目を開いたときの追加の高さ（ピクセル）。0 なら開かない |
| `DoubleClick(index)` | 項目をダブルクリックしたとき（項目を開く、など） |
| `CustomDraw(...)` | 開いた項目の中身を自分で描く（カーブ、波形など） |
| `CustomDrawCompact(...)` | 閉じているときの帯の上に小さな絵を描く（キーフレームの印など） |
| `GetCollapseFmt()` | タイムラインを折りたたんだときの表示の書式 |

`SequenceInterface` には仮想関数のほかにメンバー変数 `bool focused` が 1 つあります（初期値は `false`）。ソースでは `Sequencer` が描く子ウィンドウにフォーカスがあるかを毎フレームここへ書き込みます。キーボードの操作（コピー、貼り付け再生のキー）をシーケンサーにフォーカスがあるときだけ受け付けたいときに読みます。

仮想デストラクターはヘッダーで `= default` として定義されているので、派生クラスを基底のポインターで消しても問題ありません。

`GetCollapseFmt` の既定値は `"%d Frames / %d entries"` でタイムライン全体を折りたたんだときの 1 行にフレーム数（最大 − 最小）と項目の数を、この順に入れます。書式に `%d` を 2 つこの順で入れます。日本語にするなら `"%d フレーム / %d 件"` のように返します。

!!! warning "Get の `color` の並び"
    色は `0xAABBGGRR`（赤と青が逆の ABGR）です。`0xFF0000FF` は赤になります。

### オプションのフラグ {#options}

```cpp
enum SEQUENCER_OPTIONS {
  SEQUENCER_EDIT_NONE = 0,
  SEQUENCER_EDIT_STARTEND = 1 << 1,
  SEQUENCER_CHANGE_FRAME = 1 << 3,
  SEQUENCER_ADD = 1 << 4,
  SEQUENCER_DEL = 1 << 5,
  SEQUENCER_COPYPASTE = 1 << 6,
  SEQUENCER_EDIT_ALL = SEQUENCER_EDIT_STARTEND | SEQUENCER_CHANGE_FRAME
};
```

- `SEQUENCER_EDIT_NONE`: 何も編集できない（表示だけ）
- `SEQUENCER_EDIT_STARTEND`: 帯の端と中をドラッグして、開始・終了フレームを変える
- `SEQUENCER_CHANGE_FRAME`: 上の目盛りをクリック・ドラッグして、現在のフレームを動かす
- `SEQUENCER_ADD`: 「＋」ボタンで項目を追加できる
- `SEQUENCER_DEL`: 「−」ボタンで項目を削除できる（選択中の項目）
- `SEQUENCER_COPYPASTE`: 「Copy」「Paste」のボタンを出す
- `SEQUENCER_EDIT_ALL`: `EDIT_STARTEND` と `CHANGE_FRAME`

`SEQUENCER_EDIT_ALL` に追加・削除・コピーが含まれない点に注意します。値は `1 << 2` と `1 << 0` が欠番で `EDIT_STARTEND` が 2、`CHANGE_FRAME` が 8、`ADD` が 16、`DEL` が 32、`COPYPASTE` が 64 です。メニューで「追加と削除も許す」ときは、`SEQUENCER_EDIT_ALL | SEQUENCER_ADD | SEQUENCER_DEL` と書きます。

`|` で組み合わせます。再生中は `SEQUENCER_EDIT_NONE`（または `CHANGE_FRAME` だけ）にして、編集を止めるといった切り替えができます。

### Get {#get}

```cpp
void Get(int index, int** start, int** end, int* type, unsigned int* color);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `index` | `int` | 項目の番号 |
| `start` | `int**` | 開始フレームの変数のアドレスを入れる（`nullptr` のときは入れなくてよい） |
| `end` | `int**` | 終了フレームの変数のアドレスを入れる |
| `type` | `int*` | 項目の種類の番号を入れる |
| `color` | `unsigned int*` | 帯の色を入れる |

- 戻り値: なし（引数に値を入れる）
- `start` / `end` はポインタのポインタです。`*start = &clip.start;` のように自分のデータの変数のアドレスを渡します。ライブラリがそのアドレスを通して、直接書き換えます
- 引数が `nullptr` の場合があるので、`if (start) { ... }` と確認して書きます

### BeginEdit と EndEdit（アンドゥ） {#undo data-toc-label="BeginEdit / EndEdit"}

```cpp
virtual void BeginEdit(int index) {}
virtual void EndEdit() {}
```

- 帯のドラッグを始めたときに `BeginEdit(index)`、離したときに `EndEdit()` が呼ばれます
- ここで操作前と操作後の値を保存して、アンドゥ（元に戻す）の履歴に積みます（[コマンドパターン](../../design/patterns/command.md)）。ドラッグの途中の値を全部積むとアンドゥが使いにくくなります

```cpp
void BeginEdit(int index) override {
  editing_ = index;
  before_ = clips_[index];  // 操作前の値を覚える
}
void EndEdit() override {
  if (editing_ >= 0 && (before_.start != clips_[editing_].start ||
                        before_.end != clips_[editing_].end)) {
    undo_stack_.push_back({editing_, before_, clips_[editing_]});  // 変わったときだけ積む
  }
  editing_ = -1;
}
```

### CustomDraw {#customdraw}

```cpp
virtual void CustomDraw(int index, ImDrawList* draw_list, const ImRect& rc,
                        const ImRect& legendRect, const ImRect& clippingRect,
                        const ImRect& legendClippingRect);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `index` | `int` | 項目の番号 |
| `draw_list` | `ImDrawList*` | 描画先 |
| `rc` | `const ImRect&` | 項目の描画領域（時間軸の部分） |
| `legendRect` | `const ImRect&` | 左の凡例の領域 |
| `clippingRect` | `const ImRect&` | 時間軸側の切り取り範囲（これより外には描かない） |
| `legendClippingRect` | `const ImRect&` | 凡例側の切り取り範囲 |

- 戻り値: なし
- `GetCustomHeight` が 0 でない項目を開いたときにその中身を自分で描くために呼ばれます。カーブ エディタ（`ImCurveEdit`）を埋め込んで、イージングやパラメータの変化を編集する使い方が定番です
- `draw_list->PushClipRect(clippingRect.Min, clippingRect.Max, true);` で描く範囲を制限してから描きます

### ImCurveEdit（カーブの編集） {#curveedit data-toc-label="ImCurveEdit"}

ImCurveEdit はカーブ（折れ線やベジェ）を描いて、点をマウスで動かす部品です。`ImCurveEdit.h` に `Delegate`、`CurveType`、`EditPoint`、`Edit` の 4 つがあります。`#include "ImCurveEdit.h"` で使います。

```cpp
namespace ImCurveEdit {
enum CurveType { CurveNone, CurveDiscrete, CurveLinear, CurveSmooth, CurveBezier };

struct EditPoint { int curveIndex; int pointIndex; };   // 選択中の点（カーブの番号と点の番号）

struct Delegate {
  bool focused = false;                                  // Edit が、フォーカスの有無を書き込む
  virtual size_t GetCurveCount() = 0;                    // カーブの本数
  virtual bool IsVisible(size_t curveIndex) { return true; }
  virtual CurveType GetCurveType(size_t curveIndex) const { return CurveLinear; }
  virtual ImVec2& GetMin() = 0;                          // 表示範囲の左下（値の空間）
  virtual ImVec2& GetMax() = 0;                          // 表示範囲の右上
  virtual size_t GetPointCount(size_t curveIndex) = 0;
  virtual uint32_t GetCurveColor(size_t curveIndex) = 0; // 0xAABBGGRR
  virtual ImVec2* GetPoints(size_t curveIndex) = 0;      // x が時間、y が値の点の配列
  virtual int EditPoint(size_t curveIndex, int pointIndex, ImVec2 value) = 0;
  virtual void AddPoint(size_t curveIndex, ImVec2 value) = 0;
  virtual unsigned int GetBackgroundColor() { return 0xFF202020; }
  virtual void BeginEdit(int index) {}                   // アンドゥ用
  virtual void EndEdit() {}
};

int Edit(Delegate& delegate, const ImVec2& size, unsigned int id,
         const ImRect* clippingRect = nullptr, ImVector<EditPoint>* selectedPoints = nullptr);
}
```

必ず実装するのは `GetCurveCount`、`GetMin`、`GetMax`、`GetPointCount`、`GetCurveColor`、`GetPoints`、`EditPoint`、`AddPoint` の 8 つです。

`GetMin` と `GetMax` が参照（`ImVec2&`）を返すのは `Edit` が、ズームやスクロールのたびにこの値を直接書き換えるためだと考えられます（ソースでは、`Edit` が `GetMin()` と `GetMax()` の参照を取り、ホイールのズームで `min.y` と `max.y` を書き換えています）。表示範囲を保持する変数をデリゲートのメンバーに持たせて、そのまま返します。

`CurveType` は点の間のつなぎ方です。`CurveNone` は線を描かず `CurveDiscrete` は階段状に `CurveLinear` は直線で、`CurveSmooth` はなめらかな補間で `CurveBezier` はベジェ曲線で、つなぎます。`GetCurveType` を上書きしなければ `CurveLinear` です。

`EditPoint` の戻り値は点を動かしたあとのその点の新しい番号です。点が x 方向に動いて隣の点を追い越すと並びが変わるので、`Edit` は、返された番号で、選択を付け替えます（デリゲート側で、x の昇順に並べ直すのが定番です）。`AddPoint` はカーブ上の空いた所をダブルクリックしたときに新しい点を足します。

`Edit` の戻り値は `int` です。戻り値の意味はヘッダーに書かれていません。`selectedPoints` を渡すと選択中の点（`EditPoint`）の配列が、この引数へ書き込まれます。`id` は ImGui の ID スタックと同じ役割で、1 つの画面に複数のカーブ エディタを置くときに別々の値にします。

```cpp
struct RampEdit : ImCurveEdit::Delegate {
  RampEdit() {
    points_[0] = {ImVec2(0.0f, 0.0f), ImVec2(0.5f, 0.8f), ImVec2(1.0f, 1.0f)};   // 3 点のカーブ
    min_ = ImVec2(0.0f, 0.0f);
    max_ = ImVec2(1.0f, 1.0f);
  }
  size_t GetCurveCount() override { return 1; }
  size_t GetPointCount(size_t) override { return points_[0].size(); }
  ImVec2* GetPoints(size_t i) override { return points_[i].data(); }
  uint32_t GetCurveColor(size_t) override { return 0xFF0080FF; }      // オレンジ（ABGR）
  ImVec2& GetMin() override { return min_; }
  ImVec2& GetMax() override { return max_; }
  int EditPoint(size_t curve, int point, ImVec2 v) override {
    points_[curve][point] = v;
    std::sort(points_[curve].begin(), points_[curve].end(),
              [](const ImVec2& a, const ImVec2& b) { return a.x < b.x; });   // x の昇順に保つ
    return point;   // 並べ直しで番号が変わるなら、探し直して返す（この例は省略）
  }
  void AddPoint(size_t curve, ImVec2 v) override { points_[curve].push_back(v); }

  std::vector<ImVec2> points_[1];
  ImVec2 min_, max_;
};

// 毎フレーム（ImGui のウィンドウの中で）
static RampEdit ramp;
ImCurveEdit::Edit(ramp, ImVec2(400.0f, 200.0f), 137);   // 137 は、このエディタの ID
```

このコードはコンパイルしていません。`Edit` の引数の意味とデリゲートの形はヘッダーから書いたものです。細かい使い方は ImGuizmo のリポジトリの `example/main.cpp` の `RampEdit` が参考になります。

### ImZoomSlider（表示範囲のスライダー） {#zoomslider data-toc-label="ImZoomSlider"}

リポジトリには `ImZoomSlider.h` もあります。横（または縦）のバーの両端のつまみをドラッグして、表示する範囲を決める部品でタイムラインやカーブの下に置いて、ズームを操作するために使います。ヘッダーだけのテンプレート関数です。

```cpp
template<typename T>
bool ImZoomSlider::ImZoomSlider(const T lower, const T higher, T& viewLower, T& viewHigher,
                                float wheelRatio = 0.01f, ImGuiZoomSliderFlags flags = 0);
```

`lower` と `higher` は全体の範囲、`viewLower` と `viewHigher` はいま表示している範囲です（参照で受け取り書き換えます）。`wheelRatio` はマウス ホイール 1 目盛りで動かす量を表示範囲の幅に対する割合で表した値です（ソースでは `ホイール量 × wheelRatio × 表示範囲の幅`）。

`flags` は 4 つです。`ImGuiZoomSliderFlags_Vertical`（1）で縦向きにします。`ImGuiZoomSliderFlags_NoAnchors`（2）は両端のつまみ（アンカー）を出さず `ImGuiZoomSliderFlags_NoMiddleCarets`（4）は、バーの中央の印を出さず `ImGuiZoomSliderFlags_NoWheel`（8）はホイールでの操作を止めます。

## タイムラインとゲームをつなぐ

タイムラインの値を**ゲームのアニメーションに反映**します。

```cpp
// 現在のフレームに合わせて、各項目を再生する
void ApplyTimeline(const MySequence& sequence, int current_frame) {
  for (const Clip& clip : sequence.clips_) {
    bool active = current_frame >= clip.start && current_frame < clip.end;
    if (active) {
      float t = static_cast<float>(current_frame - clip.start) / (clip.end - clip.start);
      PlayClip(clip.type, t);  // t は 0.0〜1.0 の進み具合
    }
  }
}
```

- 再生 / 停止ボタン: 自分で `ImGui::Button` を置いて、再生中は毎フレーム `current_frame` を進める
- スクラブ（頭出し）: 縦線をドラッグすると、`current_frame` が変わる。変わるたびにその時点の状態を表示する
- 保存と読み込み: `clips_` を [JSON](../serialization/nlohmann-json.md) などで保存する

## ゲームでの使いどころ

- カットシーン・演出の編集: カメラ、キャラのアニメ、効果音、台詞のタイミングをタイムラインで並べる
- エフェクト（パーティクル）の発生タイミング: 帯の開始・終了で、発生・消滅を決める
- ボスの行動パターン: 攻撃の予兆と判定の時間をフレーム単位で調整する
- アニメーションのイベント: 「このフレームで足音を出す」を印として置く

## よくあるミス

??? failure "`Get` で `start` / `end` に値のコピーを渡す"
    `*start = &local_variable;` のように**一時的な変数のアドレス**を渡すと関数を抜けたあとに無効になります。`std::vector<Clip>` の中の要素などずっと残るデータのアドレスを渡します。vector が再確保されると、アドレスが無効になるのでタイムラインを描いている最中に項目を追加・削除しません（`Add` / `Del` の中では、描画の後に反映するなどの工夫をします）。

??? failure "状態の変数を毎フレーム作り直す"
    `int current_frame = 0;` を関数の中に書くと毎フレーム 0 に戻って、縦線が動かせません。`static` やメンバ変数で持ちます。

??? failure "`GetFrameMax` が小さすぎて、帯が見えない"
    項目の `end` が `GetFrameMax()` より大きいとはみ出して描かれません。範囲を広げるか項目を範囲内に収めます。

??? failure "色の並びを間違える"
    色は `0xAABBGGRR`（ABGR）です。RGBA の感覚で書くと赤と青が入れ替わります。

??? failure "Add / Del の最中に項目の配列が壊れる"
    ライブラリは項目の並びを使っている最中に `Add` / `Del` を呼ぶことがあります。描画が終わったあとにまとめて反映するか `index` の範囲を毎回確認します。

## 類似

| 名前 | 違い |
| --- | --- |
| [ImGuizmo](imguizmo.md) | 同じリポジトリ。3D のギズモ |
| ImGui の `imgui_neo_sequencer` | 別の作者のよりモダンな見た目のシーケンサー |
| Unity の Timeline / Unreal の Sequencer | 商用エンジンの、同じ種類の機能 |
| 自作 | ImGui の描画 API（`ImDrawList`）で自作もできる |

## これだけ覚える

!!! abstract "まとめ"
    - [x] `SequenceInterface` を継承して、自分のデータを見せる（`Get` で開始・終了のアドレスを渡す）
    - [x] 毎フレーム `ImSequencer::Sequencer(...)` を呼び現在のフレームなどは**自分の変数**で持つ
    - [x] オプションのフラグで、編集できる範囲を決める
    - [x] アンドゥは `BeginEdit` / `EndEdit`、項目の中の絵は `CustomDraw`
    - [x] 色は `0xAABBGGRR`

## 関連ページ

- [Dear ImGui](index.md)
- [ImGuizmo](imguizmo.md)
- [imgui-node-editor](node-editor.md)
- [コマンドパターン（アンドゥ）](../../design/patterns/command.md)
- [ImGuizmo / ImSequencer（GitHub）](https://github.com/CedricGuillemet/ImGuizmo)
