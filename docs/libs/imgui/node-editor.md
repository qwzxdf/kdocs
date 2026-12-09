---
title: imgui-node-editor
tags:
  - 外部ライブラリ
  - GUI
---

# imgui-node-editor

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="ver ver-14">C++14〜</span>
`#include <imgui_node_editor.h>`
</div>

**imgui-node-editor**（イムグイ・ノード・エディタ）は、[Dear ImGui](index.md) の上で動くノード エディタのライブラリです。四角いノード（箱）を並べてピン（接続口）をリンク（線）でつなぐあの画面を作れます。Unreal Engine の Blueprint、Unity の Shader Graph、Blender のシェーダー ノードと同じ形式です。ゲームではシェーダーやマテリアルの編集、ビジュアル スクリプト、会話・クエストの分岐、AI（ビヘイビア ツリー）の編集などに使います。作者は thedmd（Michał Cichoń）です。

!!! tip "ポイント"
    - ノードエディタは <strong>「ノード」「ピン」「リンク」の 3 つ</strong>で成り立つ。それぞれに**一意な ID** を付けて渡す。
    - 描き方は ImGui と同じ即時モード。毎フレーム、`ed::Begin` → `ed::BeginNode` ... `ed::EndNode` → `ed::Link` → `ed::End` と呼ぶ。
    - データ（ノードの一覧、リンクの一覧）は自分で持つ。ライブラリは描画とユーザーの操作の通知だけをする。
    - リンクを新しく作る・消す操作は、`BeginCreate` / `BeginDelete`<strong> で受け取り </strong>自分のデータに反映する（`AcceptNewItem` で許可）。
    - ノードの位置などはライブラリが設定ファイル（JSON）に自動で保存する。

!!! info "このページを読む前に"
    - [Dear ImGui](index.md)（このセクション全体の地図と読む順番）
    - [Dear ImGui の導入（Visual Studio）](install.md)（ImGui の入れ方）

## 導入（Visual Studio）

imgui-node-editor は、**ソースを数ファイル、プロジェクトに追加する**のが一番確実です。先に [Dear ImGui の導入](install.md) を済ませておきます。

### 方法 1：ソースを入れる

1. [GitHub の imgui-node-editor](https://github.com/thedmd/imgui-node-editor) を取得して、`third_party/imgui-node-editor/` に置く（`git clone` または ZIP）
2. 次のファイルをソリューション エクスプローラーでプロジェクトに追加

| ファイル | 内容 |
| --- | --- |
| `imgui_node_editor.cpp` | 本体 |
| `imgui_node_editor_api.cpp` | 公開する関数 |
| `imgui_canvas.cpp` | ズーム・移動できる画面 |
| `crude_json.cpp` | 設定ファイル用の JSON |
| `imgui_node_editor.h` / `imgui_node_editor_internal.h` / `imgui_node_editor_internal.inl` / `imgui_bezier_math.h` / `imgui_bezier_math.inl` / `imgui_extra_math.h` / `imgui_extra_math.inl` / `imgui_canvas.h` / `crude_json.h` | ヘッダ（フォルダーごと置けばよい） |

3. 追加のインクルード ディレクトリ に `$(SolutionDir)third_party\imgui-node-editor` を追加する
4. ImGui の `imgui_internal.h` を使うので、ImGui のインクルード パスも通っていること

!!! warning "ImGui のバージョンとの組み合わせ"
    imgui-node-editor は、ImGui の内部の仕組みを使っているので、新しすぎる ImGui だとビルドエラーになることがあります。`master` ブランチと同じころの ImGui（リポジトリのタグ、`develop` ブランチなど）の組み合わせを使います。うまくいかないときは ImGui のバージョンを 1 つ前に下げます。

### 方法 2：vcpkg

```powershell
vcpkg search imgui-node-editor
```

ポートがある場合は `vcpkg install` で入れられます。ポートの有無・名前・バージョンは変わるので、必ず `vcpkg search` で確認します。見つからなければ方法 1 を使います。

### 名前空間の別名

ライブラリの名前空間は `ax::NodeEditor` で長いので、別名を付けて使います（サンプルも同じ書き方です）。

```cpp
#include <imgui_node_editor.h>

namespace ed = ax::NodeEditor;  // 以降、ed:: と書ける
```

## 仕組み：ノード・ピン・リンク

<svg class="fig flow" viewBox="0 0 418 280" role="img" aria-label="ノード・ピン・リンク"><defs><marker id="fl88120" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">ノード・ピン・リンク</text><line x1="107.0" y1="64.0" x2="311.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl88120)"/><text x="209.0" y="58.0" text-anchor="middle" style="font-size:12px">リンク</text><rect x="28.0" y="44.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="66.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">数値</text><circle cx="30.0" cy="46.0" r="10" fill="#4c8bf5"/><text x="30.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="314.0" y="44.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="352.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">足し算</text><circle cx="316.0" cy="46.0" r="10" fill="#4c8bf5"/><text x="316.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="168.0" y="128.0" width="82" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="209.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">出力ピン</text><circle cx="170.0" cy="130.0" r="10" fill="#2ea043"/><text x="170.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="168.0" y="212.0" width="82" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="209.0" y="232.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">入力ピン</text><circle cx="170.0" cy="214.0" r="10" fill="#2ea043"/><text x="170.0" y="214.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text></svg>


| 用語 | 意味 | ID の型 |
| --- | --- | --- |
| **ノード**（Node） | 四角い箱。位置を持つ。中に名前や設定を描く | `ed::NodeId` |
| ピン（Pin） | ノードの接続口。左側の入力と右側の出力 | `ed::PinId` |
| リンク（Link） | 2 つのピンをつなぐ線 | `ed::LinkId` |

- 3 つの ID は別々の型ですが、中身は整数（ポインタ）です。種類が違っても同じ数字を使わないほうが安全です（たとえば、ノードは 1〜、ピンは 100〜、リンクは 1000〜、のように範囲を分ける）
- 自分のデータとして `std::vector<Node>`、`std::vector<Link>` のようなものを持ちます。ライブラリはそれを描くだけです

## 基本の使い方

2 つのノードを並べてリンクでつなぐ最小の例です。

```cpp
#include <vector>

#include <imgui.h>
#include <imgui_node_editor.h>

namespace ed = ax::NodeEditor;

// ---- 自分のデータ ----
struct Pin {
  int id;
  bool is_input;
};

struct Node {
  int id;
  const char* name;
  std::vector<Pin> pins;
};

struct Link {
  int id;
  int from;  // 出力ピンの ID
  int to;    // 入力ピンの ID
};

struct Graph {
  std::vector<Node> nodes;
  std::vector<Link> links;
  int next_id = 1000;
};

class NodeEditorWindow {
 public:
  NodeEditorWindow() {
    ed::Config config;
    config.SettingsFile = "node_editor.json";  // ノードの位置などの保存先
    context_ = ed::CreateEditor(&config);

    graph_.nodes = {{1, "数値", {{11, false}}},
                    {2, "足し算", {{21, true}, {22, true}, {23, false}}}};
    graph_.links = {{100, 11, 21}};
  }

  ~NodeEditorWindow() { ed::DestroyEditor(context_); }

  void Draw() {
    ImGui::Begin("ノード エディタ");
    ed::SetCurrentEditor(context_);

    ed::Begin("エディタ", ImVec2(0.0f, 0.0f));  // 0, 0 で、ウィンドウいっぱいに

    // ① ノードとピン
    for (const Node& node : graph_.nodes) {
      ed::BeginNode(node.id);
      ImGui::TextUnformatted(node.name);
      for (const Pin& pin : node.pins) {
        ed::BeginPin(pin.id, pin.is_input ? ed::PinKind::Input : ed::PinKind::Output);
        ImGui::Text(pin.is_input ? "-> 入力 %d" : "出力 %d ->", pin.id);
        ed::EndPin();
      }
      ed::EndNode();
    }

    // ② リンク
    for (const Link& link : graph_.links) {
      ed::Link(link.id, link.from, link.to);
    }

    // ③ ユーザーの操作（リンクを作る・消す）
    HandleCreate();
    HandleDelete();

    ed::End();
    ed::SetCurrentEditor(nullptr);
    ImGui::End();
  }

 private:
  void HandleCreate() {
    if (ed::BeginCreate()) {
      ed::PinId from, to;
      if (ed::QueryNewLink(&from, &to)) {  // ピンから、別のピンまでドラッグした
        if (from && to && from != to) {
          if (ed::AcceptNewItem()) {  // マウスを離したとき true
            graph_.links.push_back({graph_.next_id++, static_cast<int>(from.Get()),
                                    static_cast<int>(to.Get())});
          }
        } else {
          ed::RejectNewItem();  // つなげない（赤く表示される）
        }
      }
    }
    ed::EndCreate();
  }

  void HandleDelete() {
    if (ed::BeginDelete()) {
      ed::LinkId link_id;
      while (ed::QueryDeletedLink(&link_id)) {
        if (ed::AcceptDeletedItem()) {
          std::erase_if(graph_.links, [&](const Link& l) {
            return l.id == static_cast<int>(link_id.Get());
          });
        }
      }
    }
    ed::EndDelete();
  }

  ed::EditorContext* context_ = nullptr;
  Graph graph_;
};
```

### 流れ

<svg class="fig flow" viewBox="0 0 809 112" role="img" aria-label="ノード エディタの 1 フレーム"><defs><marker id="fl82824" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">ノード エディタの 1 フレーム</text><line x1="126.0" y1="64.0" x2="184.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl82824)"/><line x1="300.0" y1="64.0" x2="358.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl82824)"/><line x1="452.0" y1="64.0" x2="510.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl82824)"/><line x1="640.0" y1="64.0" x2="698.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl82824)"/><rect x="28.0" y="44.0" width="95" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="75.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ed::Begin</text><rect x="187.0" y="44.0" width="110" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="242.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ノードとピン</text><rect x="361.0" y="44.0" width="88" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="405.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ed::Link</text><rect x="513.0" y="44.0" width="124" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="575.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">操作の受け取り</text><rect x="701.0" y="44.0" width="80" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="741.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">ed::End</text></svg>


## 関数・型の詳しい説明

### CreateEditor と DestroyEditor {#create_editor}

```cpp
EditorContext* CreateEditor(const Config* config = nullptr);
void DestroyEditor(EditorContext* ctx);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `config` | `const Config*` | 設定（保存先のファイル名など）。`nullptr` なら既定 |
| `ctx` | `EditorContext*` | 破棄するエディタ |

- 戻り値: `CreateEditor` はエディタを表す `EditorContext*`
- エディタ 1 つにつき**1 回**作って、使い終わったら `DestroyEditor` で破棄します（クラスのコンストラクタ・デストラクタが向いています）

### Config {#config}

`CreateEditor` に渡す設定の構造体です。コンストラクターが下の既定値を入れるので、変えたい項目だけを代入します。

```cpp
ed::Config config;
config.SettingsFile = "MaterialEditor.json";   // 位置とズームの保存先。エディタごとに別の名前にする
config.EnableSmoothZoom = true;                // ホイールのズームをなめらかにする
ed::EditorContext* editor = ed::CreateEditor(&config);
```

`SettingsFile`（既定は `"NodeEditor.json"`）はノードの位置、ビューの位置、ズームを保存する JSON ファイルの名前です。エディタを複数持つとき同じ名前にすると、位置が混ざります。公式のサンプルは保存先のパスを `std::string` のメンバーに組み立てて、その `c_str()` を渡しています。ポインターを保持する実装かどうかはヘッダーに書かれていないので、エディタが生きている間は文字列を残しておくのが安全です。

保存の仕組みをファイル以外に変えるための関数ポインターが、6 つあります。`SaveSettings` と `LoadSettings` はエディタ全体の設定を自分の仕組み（プロジェクトの保存ファイルなど）へ入れ替えます。`SaveNodeSettings` と `LoadNodeSettings` はノード 1 つごとの設定を入れ替えます。`BeginSaveSession` と `EndSaveSession` は保存の前後に呼ばれる関数で、何度も呼ばれる `Save…` を 1 回のまとまりとして扱うために使います。`UserPointer` はこれらのコールバックに渡される、自分のデータへのポインターです。

`SaveSettings` に渡される `SaveReasonFlags reason` は保存の理由です。`Navigation`（ビューの移動・ズーム）、`Position`（ノードの移動）、`Size`（ノードやグループの大きさ）、`Selection`（選択の変更）、`AddNode`、`RemoveNode`、`User` のビットの組み合わせで「ビューを動かしただけなら保存し直さない」といった絞り込みができます。コールバックは `bool` を返し保存に成功したかを伝えます。`Load…` は読み込んだバイト数を返す形（`size_t`）です。

`CustomZoomLevels` はズーム倍率の段階を `ImVector<float>` で指定します。空ならエディタの既定の段階を使います。

`CanvasSizeMode` はエディタのウィンドウの大きさが変わったとき前のビューをどう合わせるかです。`FitVerticalView`（既定）は縦に合わせて拡縮し `FitHorizontalView` は、横に合わせて拡縮し `CenterOnly` は拡縮せず中央を保ちます。

`DragButtonIndex`（既定 0）、`SelectButtonIndex`（0）、`NavigateButtonIndex`（1）、`ContextMenuButtonIndex`（1）は操作に使うマウス ボタンで、0 が左、1 が右、2 が中ボタンです。既定では左ボタンでノードを動かして選択し、右ボタンでビューをスクロールし、右クリックでコンテキスト メニューを出します。右ボタンがスクロールとメニューの両方に割り当てられているので、右クリックしてもほとんど動かさなければ、メニューとして扱われます（この動きの詳細は、ヘッダーに書かれていません）。

`EnableSmoothZoom`（既定 `false`）と `SmoothZoomPower`（既定 1.3。macOS では 1.1）は更新履歴の v0.9.4 に載っている、スムーズ ズームの設定です。有効にするとホイールの 1 目盛りの倍率が段階的ではなく、連続して変わります。

### SetCurrentEditor {#set_current_editor}

```cpp
void SetCurrentEditor(EditorContext* ctx);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `ctx` | `EditorContext*` | これから操作するエディタ（`nullptr` で解除） |

- 戻り値: なし
- 以降の `ed::` の関数はここで選んだエディタに対して働きます。エディタを複数持つときに描く前に切り替えます。使い終わったら `nullptr` に戻します

### Begin と End {#begin_end}

```cpp
bool Begin(const char* id, const ImVec2& size = ImVec2(0, 0));
void End();
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `id` | `const char*` | エディタの ID（文字列） |
| `size` | `const ImVec2&` | 画面の大きさ。`(0, 0)` で今のウィンドウの空きを全部使う |

- 戻り値: `Begin` は描画してよいなら `true`
- `ed::Begin` から `ed::End` の間にノードとリンクを描きます。ImGui のウィンドウ（`ImGui::Begin`）の中で呼びます

### BeginNode と EndNode {#node}

```cpp
void BeginNode(NodeId id);
void EndNode();
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `id` | `NodeId` | ノードの ID（`ed::NodeId`。整数からそのまま作れる） |

- 戻り値: なし
- この間に ImGui の関数（`Text`、`Button`、`InputFloat`、`Image` など）でノードの中身を描きます。普通の ImGui の部品がそのままノードの中に置けます
- ノードの大きさは中身に合わせて自動で決まります
- 位置は `SetNodePosition` で決めます（最初に 1 回）。それ以降はユーザーがドラッグして動かします

```cpp
ed::BeginNode(node.id);
ImGui::TextUnformatted("パラメータ");
ImGui::SetNextItemWidth(100.0f);
ImGui::DragFloat("値", &node.value, 0.1f);   // ノードの中に ImGui の部品
ed::EndNode();
```

### BeginPin と EndPin {#pin}

```cpp
void BeginPin(PinId id, PinKind kind);
void EndPin();
enum class PinKind { Input, Output };
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `id` | `PinId` | ピンの ID（`ed::PinId`） |
| `kind` | `PinKind` | `PinKind::Input`（入力：左側）か `PinKind::Output`（出力：右側） |

- 戻り値: なし
- `BeginNode` と `EndNode` の間で使います。この間に描いた ImGui の部品（文字や絵）の範囲がピンの当たり判定になります
- 入力ピンは左側、出力ピンは右側に置くのが普通です。`ImGui::SameLine()` でノードの中の左右に並べます
- 当たり判定の範囲を変えたいときは、`PinRect`<strong>（当たり判定の矩形）と </strong>`PinPivotRect`（リンクがつながる点）を使います

```cpp
ed::BeginPin(pin.id, ed::PinKind::Input);
ImGui::Text("-> %s", pin.name);
ed::EndPin();
ImGui::SameLine();            // 同じ行の右に出力ピン
ed::BeginPin(out_id, ed::PinKind::Output);
ImGui::Text("%s ->", out_name);
ed::EndPin();
```

### Link {#link}

```cpp
bool Link(LinkId id, PinId startPinId, PinId endPinId,
          const ImVec4& color = ImVec4(1, 1, 1, 1), float thickness = 1.0f);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `id` | `LinkId` | リンクの ID（`ed::LinkId`） |
| `startPinId` | `PinId` | 始まりのピン（出力ピン） |
| `endPinId` | `PinId` | 終わりのピン（入力ピン） |
| `color` | `const ImVec4&` | 線の色 |
| `thickness` | `float` | 線の太さ |

- 戻り値: リンクが描かれたとき `true`
- 毎フレーム、自分のリンクの一覧からすべてのリンクに対して呼びます。呼ばれなかったリンクは画面から消えます
- 色を変えてデータの型（数値は緑、文字は赤、など）を区別するのがよく使われます

### BeginCreate と QueryNewLink {#create}

```cpp
bool BeginCreate(const ImVec4& color = ImVec4(1, 1, 1, 1), float thickness = 1.0f);
bool QueryNewLink(PinId* startId, PinId* endId);
bool AcceptNewItem();
void RejectNewItem();
void EndCreate();
```

| 関数 | 意味 |
| --- | --- |
| `BeginCreate()` | リンクを作る操作を受け付ける。ユーザーがピンからドラッグしているとき `true` |
| `QueryNewLink(&a, &b)` | 今ドラッグしているリンクの両端のピンを `a`、`b` に入れる。つなげられそうなら `true` |
| `AcceptNewItem()` | つないでよいと答える。マウスを離した瞬間に `true` になる（このときに自分のデータにリンクを追加する） |
| `RejectNewItem()` | つなげないと答える。線が赤くなる |
| `EndCreate()` | 受け付けを終える（`BeginCreate` が `false` でも必ず呼ぶ） |

- つなげてよいかの判定は自分で行います。たとえば、
    - 同じノードの中のピンどうしはダメ
    - 出力どうし入力どうしはダメ
    - 型が合わないものはダメ（数値の出力を文字の入力につなげない）
    - 入力ピンにはリンクを 1 本までにする
- `AcceptNewItem()` の中が `true` のときだけリンクを追加します（ドラッグ中は `false`）

```cpp
if (ed::QueryNewLink(&from, &to)) {
  bool ok = from && to && from != to && IsCompatible(from, to);
  if (!ok) {
    ed::RejectNewItem();
  } else if (ed::AcceptNewItem()) {
    AddLink(from, to);
  }
}
```

!!! note "ピンから何もない所にドラッグしたとき"
    `QueryNewNode(&pin)` を使うとピンから、何もない場所までドラッグして離したことを受け取れます（Blueprint の「引き出してノードを作る」メニュー）。`AcceptNewItem()` のあとメニューを開いて新しいノードを作ります。

<svg class="fig flow" viewBox="0 0 564 196" role="img" aria-label="リンクを作る操作（BeginCreate）"><defs><marker id="fl55422" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">リンクを作る操作（BeginCreate）</text><line x1="253.0" y1="148.0" x2="311.0" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl55422)"/><text x="282.0" y="142.0" text-anchor="middle" style="font-size:12px">QueryNewLink</text><rect x="28.0" y="44.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="66.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">数値</text><rect x="460.0" y="44.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="498.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">足し算</text><rect x="168.0" y="128.0" width="82" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="209.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">出力ピン</text><rect x="314.0" y="128.0" width="82" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="355.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">入力ピン</text></svg>

### BeginDelete と QueryDeletedLink {#delete}

```cpp
bool BeginDelete();
bool QueryDeletedLink(LinkId* linkId, PinId* startId = nullptr, PinId* endId = nullptr);
bool QueryDeletedNode(NodeId* nodeId);
bool AcceptDeletedItem(bool deleteDependencies = true);
void RejectDeletedItem();
void EndDelete();
```

| 関数 | 意味 |
| --- | --- |
| `BeginDelete()` | 削除の操作（Delete キー）を受け付ける |
| `QueryDeletedLink(&id)` | 削除されようとしているリンクを 1 つずつ取る（`while` で回す） |
| `QueryDeletedNode(&id)` | 削除されようとしているノードを取る |
| `AcceptDeletedItem()` | 削除してよい。`true` のときに自分のデータから消す |
| `RejectDeletedItem()` | 削除させない（固定のノードなど） |
| `EndDelete()` | 受け付けを終える（必ず呼ぶ） |

- ノードを削除するとつながっていたリンクもまとめて削除対象になります（`deleteDependencies = true`）
- 自分のデータ（`std::vector`）から消すのを忘れると、次のフレームでまた描かれて「消えない」ように見えます

<div class="anim" data-type="graph" data-label="リンクを消す操作（BeginDelete）">
n a 数値 0 0
n b 足し算 2 0
l a b hit リンク
# リンクを選んで Delete キーを押す
---
n a 数値 0 0
n b 足し算 2 0
l a b gone QueryDeletedLink
# BeginDelete が true。消されようとしているリンクが分かる
---
n a 数値 0 0
n b 足し算 2 0
# AcceptDeletedItem のあと自分のデータから消す。次のフレームで ed::Link が呼ばれないので、線が消える
</div>

### SetNodePosition と GetNodePosition {#position}

```cpp
void SetNodePosition(NodeId nodeId, const ImVec2& editorPosition);
ImVec2 GetNodePosition(NodeId nodeId);
ImVec2 GetNodeSize(NodeId nodeId);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `nodeId` | `NodeId` | ノードの ID |
| `editorPosition` | `const ImVec2&` | エディタの座標での位置（画面の座標ではなく、ズームや移動の影響を受けない座標） |

- 戻り値: `Get...` は位置・大きさ
- ノードを最初に置く位置に `SetNodePosition` を使います（毎フレーム呼ぶとドラッグで動かせなくなります。作ったフレームに 1 回だけ）
- 位置は設定ファイルに保存されるので、2 回目以降の起動では保存された位置が使われます

### NavigateToContent {#navigate}

```cpp
void NavigateToContent(float duration = -1.0f);
void NavigateToSelection(bool zoomIn = false, float duration = -1.0f);
```

| 引数 | 型 | 意味 |
| --- | --- | --- |
| `duration` | `float` | 画面が動く時間（秒）。`-1` で既定、`0` ですぐ |
| `zoomIn` | `bool` | 選択したものにズームするか |

- 戻り値: なし
- 画面を全部のノードが見えるように移動・拡大します（「全体を表示」ボタン用）。起動直後に 1 回呼ぶとノードが画面外にあって見えない、を防げます

### Suspend と Resume {#suspend}

```cpp
void Suspend();
void Resume();
```

- 戻り値: なし
- ポップアップ（右クリック メニューなど）を出すときに使います。エディタはズームや移動の変換をかけた特殊な状態で描いているので、そのまま `ImGui::OpenPopup` / `BeginPopup` を使うと位置がずれたりズームで拡大されたりします。`Suspend()` で変換を一時的に解除して、`Resume()` で戻します

```cpp
ed::Suspend();
if (ImGui::BeginPopup("コンテキスト メニュー")) {
  if (ImGui::MenuItem("ノードを追加")) { AddNode(); }
  ImGui::EndPopup();
}
ed::Resume();
```

### ShowNodeContextMenu など（右クリックの検出） {#context_menu data-toc-label="コンテキスト メニューの検出"}

```cpp
bool ShowNodeContextMenu(NodeId* nodeId);
bool ShowPinContextMenu(PinId* pinId);
bool ShowLinkContextMenu(LinkId* linkId);
bool ShowBackgroundContextMenu();
```

- 戻り値: 右クリックされたとき `true`（クリックされたものの ID が引数に入る）
- `if (ed::ShowNodeContextMenu(&id)) { ImGui::OpenPopup("NodeMenu"); }` のように使いポップアップは `Suspend` / `Resume` で囲んで出します

### 選択の取得と設定 {#selection}

```cpp
bool HasSelectionChanged();                          // 前のフレームで、選択が変わったか
int  GetSelectedObjectCount();                       // 選択中のノードとリンクの合計
int  GetSelectedNodes(NodeId* nodes, int size);      // 配列に入れて、個数を返す
int  GetSelectedLinks(LinkId* links, int size);
bool IsNodeSelected(NodeId nodeId);
bool IsLinkSelected(LinkId linkId);
void ClearSelection();
void SelectNode(NodeId nodeId, bool append = false);
void SelectLink(LinkId linkId, bool append = false);
void DeselectNode(NodeId nodeId);
void DeselectLink(LinkId linkId);
```

`GetSelectedNodes(nodes, size)` は選択中のノードの ID を `nodes`（要素数 `size`）に入れて、入れた個数を返します。まず `GetSelectedObjectCount()` で個数を調べてその大きさの配列（`std::vector<ed::NodeId>`）を用意するのが定番です。`SelectNode` の `append` が `false`（既定）ならいまの選択を置き換え `true` なら足します。

`HasSelectionChanged()` はヘッダーのコメントに「最後のフレームで選択が変わったか。`Begin()` と `End()` の間で尋ねてもよい」とあります。インスペクター（別ウィンドウ）の表示を選択が変わったときだけ更新するために使います。

```cpp
if (ed::HasSelectionChanged()) {                       // 選択が変わったフレームだけ
  std::vector<ed::NodeId> selected(ed::GetSelectedObjectCount());
  const int count = ed::GetSelectedNodes(selected.data(), static_cast<int>(selected.size()));
  selected.resize(count);                              // リンクを選んでいたら、ノードの数は、配列より少ない
  inspector.SetTargets(selected);                      // 自分のインスペクターに渡す
}
```

このコードはコンパイルしていません。`GetSelectedObjectCount` はノードとリンクの合計なので、ノードだけの数ではありません。そのため、配列の大きさを合計で確保して、戻り値で縮めています。

### ノードとリンクの操作 {#node-ops}

選択のほかにノードとリンクをコードから操作する関数があります。

```cpp
bool DeleteNode(NodeId nodeId);         // 呼んだ側から消す
bool DeleteLink(LinkId linkId);
bool HasAnyLinks(NodeId nodeId);        // このノードにつながるリンクがあるか
bool HasAnyLinks(PinId pinId);
int  BreakLinks(NodeId nodeId);         // このノードのリンクを全部切って、切った数を返す
int  BreakLinks(PinId pinId);
bool PinHadAnyLinks(PinId pinId);       // 前のフレームの時点でのリンクの有無
bool GetLinkPins(LinkId linkId, PinId* startPinId, PinId* endPinId);   // リンクの両端のピン
```

`DeleteNode` と `DeleteLink` はキーボードの Delete キーと同じ確認の流れ（[BeginDelete](#delete)）に乗せて消す、という意味に読めますがヘッダーに説明はないので動きは、試して確かめてください。`GetLinkPins` は見つからない `LinkId` に対して `false` を返します。興味のないピンには `nullptr` を渡せます（ヘッダーのコメント）。

### ノードの位置・大きさ・前後関係 {#node-pos}

```cpp
void SetNodePosition(NodeId nodeId, const ImVec2& editorPosition);
ImVec2 GetNodePosition(NodeId nodeId);
ImVec2 GetNodeSize(NodeId nodeId);
void SetGroupSize(NodeId nodeId, const ImVec2& size);
void CenterNodeOnScreen(NodeId nodeId);
void SetNodeZPosition(NodeId nodeId, float z);   // 大きい値ほど手前
float GetNodeZPosition(NodeId nodeId);           // 既定は 0
void RestoreNodeState(NodeId nodeId);
int  GetNodeCount();                                  // Begin 以降に描いたノードの数
int  GetOrderedNodeIds(NodeId* nodes, int size);      // 描かれる順の ID
```

`SetNodeZPosition` はヘッダーのコメントによると、「値が大きいノードは小さいノードの上に描かれる」関数で、既定は 0.0 です。ノードが重なったときいま選んでいるノードを前に出すといった使い方をします。`GetOrderedNodeIds` は「描かれる順」の ID の配列を埋めて、実際に入れた個数を返します。`size` を超える分は入りません。`GetNodeCount` は `Begin()` 以降に描いたノードの数です。

`RestoreNodeState` は保存された位置の状態をそのノードに復元する関数です。ヘッダーに説明はありません。

### グループとヒント {#group}

ノードをほかのノードをまとめる箱（グループ）にできます。

```cpp
void Group(const ImVec2& size);                // BeginNode ～ EndNode の中で呼ぶ
bool BeginGroupHint(NodeId nodeId);            // BeginNode の外で呼ぶ
ImVec2 GetGroupMin();
ImVec2 GetGroupMax();
ImDrawList* GetHintForegroundDrawList();
ImDrawList* GetHintBackgroundDrawList();
void EndGroupHint();
ImDrawList* GetNodeBackgroundDrawList(NodeId nodeId);  // EndNode のあとで使う
```

`Group(size)` はそのノードの内側を `size` の大きさの空間として確保し、グループ ノードとして扱います。グループの中にほかのノードをドラッグして入れる動きになります。`BeginGroupHint` から `EndGroupHint` はグループの上にラベル（ヒント）を描くための区間で、`GetGroupMin()` と `GetGroupMax()` がグループの範囲、`GetHintForegroundDrawList()` と `GetHintBackgroundDrawList()` がヒントの描画先です。`GetNodeBackgroundDrawList` はヘッダーのコメントによると、`EndNode()` のあとで有効で `Begin()` と `End()` の外やそのフレームに描かれていないノードに対しては、`nullptr` を返します。ノードの背景に自分で絵（ヘッダーの色の帯など）を足すときに使います。

`StyleColor_GroupBg`、`StyleColor_GroupBorder`、`StyleVar_GroupRounding`、`StyleVar_GroupBorderWidth` がグループの見た目です。

### ピンの当たり判定を調整する {#pin-rect}

`BeginPin` から `EndPin` の間でピンの当たり判定（`PinRect`）とリンクの根元の位置（ピボット）を、中身の描画と別に決められます。

```cpp
void PinRect(const ImVec2& a, const ImVec2& b);         // 当たり判定の矩形
void PinPivotRect(const ImVec2& a, const ImVec2& b);    // リンクがつながる位置の矩形
void PinPivotSize(const ImVec2& size);
void PinPivotScale(const ImVec2& scale);
void PinPivotAlignment(const ImVec2& alignment);        // 0 から 1。既定は (0.5, 0.5) で中央
```

既定ではピンの当たり判定は `BeginPin` から `EndPin` の間に描いた中身の矩形です。アイコンを小さく描いたとき当たり判定も小さくなってしまうので、`PinRect` で広げます。リンクはピボット（既定ではピンの矩形の中央）へつながります。ノードの縁にリンクをつなぎたいなら `PinPivotAlignment` を `ImVec2(0.0f, 0.5f)`（左端の中央）などにします。

### 位置の変換とビュー {#view}

```cpp
float  GetCurrentZoom();
ImVec2 GetScreenSize();                     // エディタの表示領域の大きさ
ImVec2 ScreenToCanvas(const ImVec2& pos);   // 画面の座標 → エディタの座標
ImVec2 CanvasToScreen(const ImVec2& pos);   // エディタの座標 → 画面の座標
void NavigateToContent(float duration = -1);
void NavigateToSelection(bool zoomIn = false, float duration = -1);
```

`ScreenToCanvas` は右クリックの位置に新しいノードを置くときに使います（`SetNodePosition` に渡す座標は、エディタの座標）。`NavigateToSelection(zoomIn, duration)` は選択中のノードへビューを動かす関数です。`duration` の既定 -1 はスタイルの `ScrollDuration`（既定 0.35 秒）を使うという意味に読めます（ヘッダーには書かれていない）。

### ホバーとクリックの検出 {#hover}

```cpp
NodeId GetHoveredNode();       PinId GetHoveredPin();       LinkId GetHoveredLink();
NodeId GetDoubleClickedNode(); PinId GetDoubleClickedPin(); LinkId GetDoubleClickedLink();
bool IsBackgroundClicked();    bool IsBackgroundDoubleClicked();
ImGuiMouseButton GetBackgroundClickButtonIndex();         // 押されたボタン。なければ -1
ImGuiMouseButton GetBackgroundDoubleClickButtonIndex();
bool IsActive();                // エディタが操作中か
bool IsSuspended();             // Suspend 中か
```

戻り値の `NodeId`・`PinId`・`LinkId` は対象がなければ、無効な ID（`Invalid`、値は 0）です。`bool(id)` で有効かを確かめます（`explicit operator bool` が、ヘッダーにある）。ID の型が 3 つとも別の型なので、`NodeId` を `PinId` にうっかり渡すとコンパイル エラーになります。この型のおかげでピンとノードの ID の取り違えをコンパイラーが見つけてくれます。ID は整数、またはポインターから作れます（`ed::NodeId(1)`、`ed::NodeId(&node)`）。3 種類の ID は別の型なので、ノードとピンに同じ数値を付けても、型の上では区別されます（内部の扱いは、ヘッダーに書かれていません）。

### ショートカット（切り取り・コピー・貼り付け） {#shortcuts}

```cpp
void EnableShortcuts(bool enable);
bool AreShortcutsEnabled();

if (ed::BeginShortcut()) {
  if (ed::AcceptCopy())      { /* 選択中のノードを、クリップボードにコピー */ }
  if (ed::AcceptPaste())     { /* 貼り付け */ }
  if (ed::AcceptCut())       { /* 切り取り */ }
  if (ed::AcceptDuplicate()) { /* 複製 */ }
  if (ed::AcceptCreateNode()){ /* 新規ノードの作成 */ }
  const int n = ed::GetActionContextSize();   // 対象のノードとリンクの数
  // GetActionContextNodes / GetActionContextLinks で、対象の ID を取得
  ed::EndShortcut();
}
```

ショートカットは既定で有効です。`BeginShortcut()` から `EndShortcut()` の間で押されたショートカットを `Accept…` で受け取ります。`GetActionContextSize` と `GetActionContextNodes`、`GetActionContextLinks` はそのショートカットの対象になるノードとリンクを調べる関数です。ホスト側のウィジェット（入力欄など）が操作されているときは、エディタがショートカットを無視する、と更新履歴にあります。キーの割り当てなどの詳細はヘッダーに書かれていないので、解説していません。

### 動き（Flow）とリンクの色 {#flow}

```cpp
void Flow(LinkId linkId, FlowDirection direction = FlowDirection::Forward);
```

`Flow` はリンクに沿って動く印を流して、データの流れを見せる関数です。`FlowDirection::Forward` は始点から終点へ `Backward` はその逆です。色、速さ間隔は `StyleColor_Flow`、`StyleColor_FlowMarker`、`StyleVar_FlowSpeed`（既定 150）、`StyleVar_FlowDuration`（既定 2.0 秒）、`StyleVar_FlowMarkerDistance`（既定 30）が決めます。

### 新規作成の詳細（QueryNewNode など） {#create-more}

```cpp
bool BeginCreate(const ImVec4& color = ImVec4(1,1,1,1), float thickness = 1.0f);
bool QueryNewLink(PinId* startId, PinId* endId);
bool QueryNewNode(PinId* pinId);                 // ピンから、空きスペースへ、リンクをドラッグして放した
bool AcceptNewItem();   void RejectNewItem();
void EndCreate();
```

ヘッダーのコメントは `QueryNewLink` の `startId` を「ドラッグを始めたピン」、`endId` を「いま重なっているピン」と説明しています。どちらも、入力か出力かの種類は決まっていません（`startId` が入力ピンのこともある）。つなげられるかを `PinKind` や型で確かめてから、`AcceptNewItem()` または `RejectNewItem()` を呼びます。色と太さを渡す形（`AcceptNewItem(color, thickness)`）はつなげられる場合は緑、つなげられない場合は赤、のようにドラッグ中のリンクの色を変えるためのものです。

`QueryNewNode(&pinId)` はリンクをピンから空きスペースへドラッグして放したときに `true` になります。Blueprint のようにその場所に新しいノードを作るメニューを開くきっかけにします。

```cpp
if (ed::BeginCreate()) {
  ed::PinId from, to;
  if (ed::QueryNewLink(&from, &to)) {
    if (CanConnect(from, to) && ed::AcceptNewItem()) {   // つなげられるなら、受け入れる
      links.push_back({NextId(), from, to});
    } else {
      ed::RejectNewItem(ImVec4(1.0f, 0.2f, 0.2f, 1.0f), 2.0f);   // 赤い線で、拒否を示す
    }
  }
  ed::PinId dropped;
  if (ed::QueryNewNode(&dropped)) {
    if (ed::AcceptNewItem()) {
      pending_pin = dropped;                // 次に、ノードの作成メニューを開く
      open_create_menu = true;
    }
  }
}
ed::EndCreate();                            // BeginCreate が false でも、必ず呼ぶ
```

このコードはコンパイルしていません。`CanConnect`、`NextId`、`links`、`pending_pin` は説明のために置いた名前です。`EndCreate` は `BeginCreate` の戻り値に関わらず呼ぶというのが、`BeginDelete` と `EndDelete` を含めたこのライブラリの流儀です（ヘッダーに理由はありませんが、サンプルはすべてこの形です）。

### 削除の詳細 {#delete-more}

`QueryDeletedLink(&linkId, &start, &end)` の `start` と `end` は省略できます。`QueryDeletedNode(&nodeId)` は消されるノードを順に返します。`AcceptDeletedItem(bool deleteDependencies = true)` は既定ではそのノードにつながるリンクも一緒に消す扱いにします。`RejectDeletedItem()` は消さない（そのまま残す）ことを伝えます。

### コンテキスト メニュー {#context}

```cpp
ed::Suspend();                               // メニューは、エディタの座標の外で開くので、一時停止する
if (ed::ShowNodeContextMenu(&node_id))        ImGui::OpenPopup("node_menu");
else if (ed::ShowPinContextMenu(&pin_id))     ImGui::OpenPopup("pin_menu");
else if (ed::ShowLinkContextMenu(&link_id))   ImGui::OpenPopup("link_menu");
else if (ed::ShowBackgroundContextMenu())     ImGui::OpenPopup("background_menu");
ed::Resume();
```

この 4 つは右クリック（`ContextMenuButtonIndex`）で、それぞれ対象のノード、ピン、リンク、背景が選ばれた瞬間に `true` を返し、ID を引数のポインターに入れます。`ImGui::OpenPopup` は `Suspend` と `Resume` の間で呼ぶのが、サンプルの形です。`Suspend` の間はエディタの座標変換が外れて、ImGui のウィジェットが、画面の座標で描かれます。

### Suspend と Resume の補足 {#suspend-more}

`IsSuspended()` でいま一時停止中かが分かります。更新履歴によると v0.9.4 では `BeginNode` と `EndNode` の内側でも `Suspend` と `Resume` が動くように直りました（#282）。ノードの内側にポップアップを開くボタンを置くときに関係します。

### バージョンと依存の目安 {#version-notes}

README によると依存は Dear ImGui 1.80 以上（1.93.0 WIP まで確認）と C++14 です。ソースを自分のプロジェクトにコピーして使います（`imgui_node_editor.h`、`imgui_node_editor.cpp`、`imgui_node_editor_api.cpp`、`imgui_node_editor_internal.h` などのリポジトリの直下のファイル）。更新履歴の v0.9.4（開発中）では、Dear ImGui 1.93 に合わせた修正（描画の flag の名前、ピクセル密度の設定、枠線の位置）が入りました。例のプログラムは CMake 3.24 以上でビルドし、Windows では Win32 と DirectX 11 を使います（`IMGUI_NODE_EDITOR_EXAMPLES_BACKEND` と `…RENDERER` で、GLFW と OpenGL にもできる）。

### スタイルの変更（PushStyleColor など） {#style}

```cpp
ed::Style& GetStyle();
void PushStyleColor(StyleColor colorIndex, const ImVec4& color);
void PushStyleVar(StyleVar varIndex, float value);
void PopStyleColor(int count = 1);
void PopStyleVar(int count = 1);
```

| 項目 | 意味 |
| --- | --- |
| `StyleColor_Bg` / `StyleColor_Grid` | 背景・グリッドの色 |
| `StyleColor_NodeBg` / `StyleColor_NodeBorder` | ノードの背景・枠の色 |
| `StyleColor_HovNodeBorder` / `SelNodeBorder` | マウスを重ねたとき・選択したときの枠の色 |
| `StyleColor_PinRect` / `PinRectBorder` | ピンの当たり判定の色 |
| `StyleVar_NodePadding` | ノードの中の余白 |
| `StyleVar_NodeRounding` | ノードの角の丸み |
| `StyleVar_NodeBorderWidth` | 枠の太さ |

- ノードの種類ごとに色を変えるときは、`BeginNode` の前に `PushStyleColor` し `EndNode` の後に `PopStyleColor` します

### スタイルの全項目 {#style-all}

スタイルの色（`StyleColor`）と値（`StyleVar`）を全部挙げます。値はヘッダーのコンストラクターにある既定値です。

色は `Bg`（背景）、`Grid`（グリッド）、`NodeBg`、`NodeBorder`、`HovNodeBorder`、`SelNodeBorder`、`NodeSelRect`、`NodeSelRectBorder`（ノードの範囲選択の矩形）、`HovLinkBorder`、`SelLinkBorder`、`HighlightLinkBorder`、`LinkSelRect`、`LinkSelRectBorder`、`PinRect`、`PinRectBorder`、`Flow`、`FlowMarker`、`GroupBg`、`GroupBorder` の 19 色です。接頭辞は `StyleColor_` です。`GetStyleColorName(index)` で名前の文字列が取れます。

値は `NodePadding`（`ImVec4`、既定 8, 8, 8, 8。左、上、右、下の余白）、`NodeRounding`（12）、`NodeBorderWidth`（1.5）、`HoveredNodeBorderWidth`（3.5）、`SelectedNodeBorderWidth`（3.5）、`PinRounding`（4）、`PinBorderWidth`（0）、`LinkStrength`（100。リンクの曲がりの強さ）、`SourceDirection`（1, 0）、`TargetDirection`（-1, 0）、`ScrollDuration`（0.35 秒）、`FlowMarkerDistance`（30）、`FlowSpeed`（150）、`FlowDuration`（2 秒）、`PivotAlignment`（0.5, 0.5）、`PivotSize`（0, 0）、`PivotScale`（1, 1）、`PinCorners`（全部の角）、`PinRadius`（0）、`PinArrowSize`（0）、`PinArrowWidth`（0）、`GroupRounding`（6）、`GroupBorderWidth`（1）、`HighlightConnectedLinks`（0）、`SnapLinkToPinDir`（0）です。ほかにスタイルの構造体には `HoverNodeBorderOffset` と `SelectedNodeBorderOffset`（どちらも 0）があり `PushStyleVar` の側にもその名前の `StyleVar` があります。

`SourceDirection` と `TargetDirection` はリンクがピンから出ていく向き（始点）と入ってくる向き（終点）です。既定では始点は右向き終点は左向きなので、リンクは左から右へ流れる S 字のベジェ曲線になります。上下に流れるグラフなら `(0, 1)` と `(0, -1)` にします。`LinkStrength` がその向きにどれだけ伸びてから曲がるかです。

`PushStyleVar` は `float`、`ImVec2`、`ImVec4` の 3 つの型のオーバーロードがあります。`NodePadding` は `ImVec4`、`SourceDirection` などは `ImVec2` です。型が合わないオーバーロードを呼んだときの動きは、ヘッダーに書かれていません。

### EditorContext の複数化 {#multiple}

- エディタを複数（マテリアル エディタ、ビヘイビア ツリー エディタなど）持つときは `ed::CreateEditor` で、別々の `EditorContext` を作ります。描くときに `SetCurrentEditor` で切り替えます。`Config::SettingsFile` をエディタごとに別の名前にします

## ノードを実際のゲームのデータにつなぐ

ノード エディタは**見た目と操作だけ**で、何を意味するかは自分で決めます。ゲームでは次の流れで使います。

```text
① 自分のデータ構造を決める
     Node { id, type, params, pins[] }   Link { id, from_pin, to_pin }
② ノードの種類ごとに、中身を描く関数を作る（ImGui の部品で）
③ ed:: の関数で、ノードとリンクを描く
④ ユーザーの操作（作る・消す・動かす）を受け取って、①のデータに反映する
⑤ ①のデータを保存（JSON など）・読み込み・実行する
```

- マテリアル / シェーダー グラフ: グラフをたどって、HLSL のコードを生成する
- ビジュアル スクリプト: 出力ピンから入力ピンへ実行の順番にたどる（データの流れ / 実行の流れ）
- 会話・クエストの分岐: ノード ＝ 台詞や条件、リンク ＝ 次の台詞。実行時はグラフをたどって会話を進める
- ビヘイビア ツリー（AI）: ノード ＝ 行動、リンク ＝ 親子。保存してゲームで読む

!!! tip "データは自分で保存する"
    ライブラリが保存する設定ファイル（JSON）は、**ノードの位置と画面の状態**だけです。**ノードの種類やパラメータ、リンク**は自分のデータなので、[JSON](../serialization/nlohmann-json.md) や [cereal](../serialization/cereal.md) で自分で保存・読み込みします。ID の重複を避けるため読み込んだあとに次に使う ID を最大値 + 1 にします。

## ゲームでの使いどころ

- シェーダー・マテリアルをノードで作る: 出力のコードを生成する
- 会話やクエストの分岐を編集: ノード ＝ イベント、リンク ＝ 遷移
- AI（ビヘイビア ツリー、ステートマシン）の編集: [ステートマシン](../../design/patterns/state-machine.md) を画面で組む
- ビジュアル スクリプトで、ゲームの仕組みを作る: ゲームデザイナーがコードを書かずに作れる
- アニメーションのブレンド ツリー: 入力のアニメーションをノードで混ぜる

## よくあるミス

??? failure "ID が重複して、ノードやピンが反応しない"
    ノード・ピン・リンクの ID は、**エディタの中で一意**である必要があります。ループ変数 `i` をそのまま ID にして、ノードのピンも `i` を使うとぶつかります。種類ごとに範囲を分けるか 1 つのカウンターから発番します。

??? failure "`SetNodePosition` を毎フレーム呼んで、ノードが動かせない"
    毎フレーム位置を上書きするので、ドラッグしても元に戻ります。ノードを作ったフレームに 1 回だけ呼びます。

??? failure "`Begin` / `End` や `BeginCreate` / `EndCreate` の対応がずれる"
    `BeginCreate()` や `BeginDelete()` が `false` でも `EndCreate()` / `EndDelete()` を必ず呼びます。呼ばないとアサートで止まります。

??? failure "リンクを消したのに、自分のデータから消していない"
    `AcceptDeletedItem()` が `true` のときに自分の `std::vector<Link>` からも消します。消さないと次のフレームで `ed::Link` が呼ばれて、また線が出ます。

??? failure "ポップアップがずれる・拡大される"
    ノード エディタの中で、直接 `ImGui::OpenPopup` / `BeginPopup` を使うとズームの影響を受けます。`ed::Suspend()` と `ed::Resume()` で囲みます。

??? failure "ImGui を更新したら、ビルドエラーになる"
    imgui-node-editor は、ImGui の内部に依存します。ImGui を新しくしたら imgui-node-editor も対応する新しいバージョンにします。両方を Git のタグ（コミット）で固定しておくと突然壊れません。

## 類似

| 名前 | 違い |
| --- | --- |
| ImNodes（Nelarius） | もっと小さくて、使いやすい ImGui のノード エディタ。機能は少なめ |
| ImGuizmo の `GraphEditor` | ImGuizmo に入っている、簡単なグラフ エディタ |
| [ImSequencer](imsequencer.md) | 時間軸の編集 |
| Unreal Blueprint / Unity Shader Graph | 商用エンジンの、同じ種類の機能 |

## これだけ覚える

!!! abstract "まとめ"
    - [x] ノード・ピン・リンクに重ならない ID を付ける
    - [x] `ed::Begin` の中で、`BeginNode` / `BeginPin` と `ed::Link` を毎フレーム描く
    - [x] リンクの作成・削除は、`BeginCreate` / `BeginDelete` で受け取り**自分のデータ**に反映する
    - [x] 位置の保存はライブラリ、中身の保存は自分
    - [x] ポップアップは `Suspend` / `Resume` で囲む

## 関連ページ

- [Dear ImGui](index.md)
- [ImGuizmo](imguizmo.md)
- [ImSequencer](imsequencer.md)
- [ステートマシン](../../design/patterns/state-machine.md)
- [Visual Studio：外部ライブラリの入れ方](../../vs/libraries.md)
- [imgui-node-editor（GitHub）](https://github.com/thedmd/imgui-node-editor)
