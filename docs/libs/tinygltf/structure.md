---
title: glTF の構造
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# glTF の構造

glTF のファイルは**種類ごとの配列**（`nodes`、`meshes`、`accessors` ...）の集まりです。配列の要素同士はポインタではなく、「配列の何番目か」という番号（インデックス）でつながっています。この「参照はインデックスで表す」という約束を理解すれば、glTF の構造はほぼ分かります。このページは各配列の役割と番号でつながる仕組みを図と一緒に説明します。ここで説明する構造はそのまま tinygltf の `tinygltf::Model` の構造です。

!!! tip "ポイント"
    - glTF の中の<strong>「参照」は、すべて「配列の番号（インデックス）」</strong>。<strong>ポインタでも名前でもない</strong>。
    - たとえば `"mesh": 0` は「`meshes` 配列の 0 番目」という意味。
    - どの配列の番号なのかは、キーの名前で決まっている（`mesh` なら `meshes`、`material` なら `materials`）。
    - データ本体は `buffers` → `bufferViews` → `accessors` の 3 段階で、「どこをどう読むか」を指定する。
    - 番号は 0 始まり。配列の順番を変えると番号の参照がすべてずれる（書き換えるときは全部直す）。
    - tinygltf では `model.meshes[i]`、`model.accessors[j]` のように番号でそのまま配列を引く。

!!! info "このページを読む前に"
    - [tinygltf（glTF の読み込み）](index.md)（このセクション全体の地図と、読む順番）
    - [3D モデルの読み込みライブラリの選び方](../model-loading.md)（3D モデルの読み込みの選び方）

## 参照は「番号」で表す

glTF の要素は**配列の中に並んでいます**。ほかの要素を指したいときはその要素が配列の何番目かを書くだけです。

<svg class="fig" viewBox="0 0 665 300" role="img" aria-label="配列の番号による参照">
<defs><marker id="sa" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs>
<text x="20" y="22" class="fig-title">nodes（配列）</text>
<rect x="20" y="36" width="150" height="34" fill="rgba(150,150,150,0.2)" stroke="currentColor"/><text x="30" y="58">[0] 床</text>
<rect x="20" y="76" width="150" height="34" fill="rgba(76,139,245,0.35)" stroke="currentColor"/><text x="30" y="98">[1] 敵  "mesh": 1</text>
<rect x="20" y="116" width="150" height="34" fill="rgba(150,150,150,0.2)" stroke="currentColor"/><text x="30" y="138">[2] 木</text>
<text x="240" y="22" class="fig-title">meshes（配列）</text>
<rect x="240" y="36" width="170" height="34" fill="rgba(150,150,150,0.2)" stroke="currentColor"/><text x="250" y="58">[0] 床のメッシュ</text>
<rect x="240" y="76" width="170" height="34" fill="rgba(76,139,245,0.35)" stroke="currentColor"/><text x="250" y="98">[1] 敵のメッシュ</text>
<line x1="170" y1="93" x2="238" y2="93" stroke="currentColor" stroke-width="2" marker-end="url(#sa)"/>
<text x="176" y="84" style="font-size:11px">1 番目</text>
<text x="480" y="22" class="fig-title">materials（配列）</text>
<rect x="480" y="36" width="140" height="34" fill="rgba(150,150,150,0.2)" stroke="currentColor"/><text x="490" y="58">[0] 石</text>
<rect x="480" y="76" width="140" height="34" fill="rgba(46,160,67,0.35)" stroke="currentColor"/><text x="490" y="98">[1] 敵の皮膚</text>
<text x="240" y="150" style="font-size:12px">"material": 1 が、meshes[1] の中に書いてある</text>
<line x1="410" y1="93" x2="478" y2="93" stroke="currentColor" stroke-width="2" marker-end="url(#sa)"/>
<text x="20" y="195" class="fig-title">どの配列の番号かは、キーの名前で決まる</text>
<text x="20" y="220">"mesh": 1　→ meshes の 1 番目　　　"material": 1　→ materials の 1 番目</text>
<text x="20" y="245">"children": [2, 3]　→ nodes の 2 番目と 3 番目　　"texture" の "index": 0　→ textures の 0 番目</text>
<text x="20" y="275" style="font-size:12px">番号だけでは、「どの配列か」は分からない。キー名で判断する</text>
</svg>

### なぜ「番号」なのか

- ファイルに書ける: ポインタ（アドレス）は、ファイルに保存しても意味がない。番号ならそのまま保存できる
- 読み込み側で自由に配置できる: メモリのどこに置くかは、読み込む側が決める。番号は配列の位置さえ分かれば、引ける
- 共有しやすい: 1 つのメッシュを複数のノードから参照（インスタンス）できる。同じ番号を書くだけ
- コンパクト: 数字 1 つで済む
- どの言語でも読める: JSON の数字なので、言語に依存しない

[ハンドル](../../engine/handle.md)や[ポインタをインデックスにする](../../optimize/data-layout.md)のと同じ考え方です。

### 番号は配列の何番目か（0 始まり）

```json
{
  "nodes":  [ { "name": "A" }, { "name": "B", "mesh": 0 }, { "name": "C" } ],
  "meshes": [ { "name": "Enemy" } ]
}
```

- `nodes[1]` の `"mesh": 0`: `meshes` 配列の 0 番目（`Enemy`）を使う
- `-1`（tinygltf の既定値）: 参照なし（その要素は、使わない）

tinygltf では「参照なし」は `-1` で表されます（`int` の既定値が `-1`）。使う前に `-1` かどうかを必ず調べます。

```cpp
const tinygltf::Node& node = model.nodes[1];
if (node.mesh >= 0) {
  const tinygltf::Mesh& mesh = model.meshes[node.mesh];
}
```

## 誰が誰を参照しているか（全体の参照図）

**どの配列のどのフィールドがどの配列を指しているか**を 1 枚にまとめた図です。

<svg class="fig" viewBox="0 0 760 470" role="img" aria-label="glTF の要素が、誰を参照しているか"><defs><marker id="rf" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs><text x="20" y="18" class="fig-title">矢印の元が「番号」を持っている側。矢印の先がその番号が指す配列</text><rect x="20" y="40" width="120" height="56" rx="6" fill="rgba(76,139,245,0.22)" stroke="currentColor" stroke-width="2"/><text x="30" y="68" style="font-weight:700">scenes</text><rect x="200" y="40" width="120" height="56" rx="6" fill="rgba(76,139,245,0.22)" stroke="currentColor" stroke-width="2"/><text x="210" y="68" style="font-weight:700">nodes</text><rect x="390" y="40" width="120" height="56" rx="6" fill="rgba(46,160,67,0.22)" stroke="currentColor" stroke-width="2"/><text x="400" y="68" style="font-weight:700">meshes</text><rect x="590" y="40" width="130" height="56" rx="6" fill="rgba(229,170,40,0.25)" stroke="currentColor" stroke-width="2"/><text x="600" y="68" style="font-weight:700">accessors</text><rect x="20" y="170" width="120" height="56" rx="6" fill="rgba(76,139,245,0.22)" stroke="currentColor" stroke-width="2"/><text x="30" y="198" style="font-weight:700">cameras</text><rect x="200" y="170" width="120" height="56" rx="6" fill="rgba(76,139,245,0.22)" stroke="currentColor" stroke-width="2"/><text x="210" y="198" style="font-weight:700">skins</text><rect x="390" y="170" width="120" height="56" rx="6" fill="rgba(229,72,77,0.2)" stroke="currentColor" stroke-width="2"/><text x="400" y="198" style="font-weight:700">materials</text><rect x="590" y="170" width="130" height="56" rx="6" fill="rgba(229,170,40,0.25)" stroke="currentColor" stroke-width="2"/><text x="600" y="198" style="font-weight:700">bufferViews</text><rect x="20" y="300" width="120" height="56" rx="6" fill="rgba(76,139,245,0.22)" stroke="currentColor" stroke-width="2"/><text x="30" y="328" style="font-weight:700">animations</text><rect x="390" y="300" width="120" height="56" rx="6" fill="rgba(229,72,77,0.2)" stroke="currentColor" stroke-width="2"/><text x="400" y="328" style="font-weight:700">textures</text><rect x="590" y="300" width="130" height="56" rx="6" fill="rgba(229,170,40,0.25)" stroke="currentColor" stroke-width="2"/><text x="600" y="328" style="font-weight:700">buffers</text><rect x="390" y="410" width="120" height="48" rx="6" fill="rgba(229,72,77,0.2)" stroke="currentColor" stroke-width="2"/><text x="400" y="438" style="font-weight:700">images</text><rect x="590" y="410" width="130" height="48" rx="6" fill="rgba(229,72,77,0.2)" stroke="currentColor" stroke-width="2"/><text x="600" y="438" style="font-weight:700">samplers</text><line x1="140" y1="68" x2="198" y2="68" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="142" y="60" style="font-size:11px">.nodes[]</text><line x1="320" y1="68" x2="388" y2="68" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="334" y="60" style="font-size:11px">.mesh</text><line x1="510" y1="60" x2="588" y2="60" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="514" y="52" style="font-size:11px">.attributes</text><line x1="510" y1="78" x2="588" y2="78" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="520" y="92" style="font-size:11px">.indices</text><line x1="260" y1="170" x2="260" y2="98" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="264" y="140" style="font-size:11px">.joints[]</text><line x1="210" y1="96" x2="100" y2="168" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="110" y="128" style="font-size:11px">.camera</text><line x1="450" y1="96" x2="450" y2="168" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="455" y="134" style="font-size:11px">.material</text><line x1="655" y1="96" x2="655" y2="168" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="660" y="134" style="font-size:11px">.bufferView</text><line x1="655" y1="226" x2="655" y2="298" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="660" y="266" style="font-size:11px">.buffer</text><line x1="450" y1="226" x2="450" y2="298" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="455" y="262" style="font-size:11px">.baseColorTexture.index など</text><line x1="450" y1="356" x2="450" y2="408" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="455" y="386" style="font-size:11px">.source</text><line x1="510" y1="340" x2="590" y2="420" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)" /><text x="552" y="372" style="font-size:11px">.sampler</text><path d="M 20 330 L 8 330 L 8 118 L 230 118 L 230 98" fill="none" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)"/><text x="150" y="316" style="font-size:11px">.channels[].target.node</text><path d="M 300 40 C 300 14 240 14 240 38" fill="none" stroke="currentColor" stroke-width="1.8" marker-end="url(#rf)"/><text x="224" y="32" style="font-size:11px">.children[]</text><text x="20" y="400" style="font-size:11px">そのほか：skins.inverseBindMatrices → accessors　／　animations.samplers[].input・output → accessors</text></svg>

### 実際の参照の連なり（キャラクターの例）

1 体のキャラクターがどの番号をたどって、数値データまで行きつくかをツリーで示します。`→` の先がその番号が指す要素です。

<ul class="reftree">
<li><code>scene: 0</code> → <b>scenes[0]</b>
<ul>
<li><code>nodes: [0]</code> → <b>nodes[0]</b>（Character）
<ul>
<li><code>children: [1, 2]</code> → <b>nodes[1]</b>（Body）、<b>nodes[2]</b>（Weapon）
<ul>
<li><b>nodes[1]</b>：<code>mesh: 0</code> → <b>meshes[0]</b>
<ul>
<li><code>primitives[0].attributes.POSITION: 1</code> → <b>accessors[1]</b> → <code>bufferView: 1</code> → <b>bufferViews[1]</b> → <code>buffer: 0</code> → <b>buffers[0]</b>
</li>
<li><code>primitives[0].indices: 0</code> → <b>accessors[0]</b> → <code>bufferView: 0</code> → <b>bufferViews[0]</b> → <code>buffer: 0</code> → <b>buffers[0]</b>
</li>
<li><code>primitives[0].material: 0</code> → <b>materials[0]</b>
<ul>
<li><code>baseColorTexture.index: 0</code> → <b>textures[0]</b>
<ul>
<li><code>source: 0</code> → <b>images[0]</b>（skin_albedo.png）</li>
<li><code>sampler: 0</code> → <b>samplers[0]</b></li>
</ul>
</li>
<li><code>normalTexture.index: 2</code> → <b>textures[2]</b> → <code>source: 2</code> → <b>images[2]</b></li>
</ul>
</li>
</ul>
</li>
<li><b>nodes[2]</b>：<code>mesh: 1</code> → <b>meshes[1]</b>（以下、同じ形）</li>
</ul>
</li>
<li><b>nodes[0]</b>：<code>skin: 0</code> → <b>skins[0]</b>
<ul>
<li><code>joints: [3, 4, 5]</code> → <b>nodes[3]</b>・<b>nodes[4]</b>・<b>nodes[5]</b>（ボーンになるノード）</li>
<li><code>inverseBindMatrices: 8</code> → <b>accessors[8]</b></li>
</ul>
</li>
</ul>
</li>
<li><b>animations[0]</b>
<ul>
<li><code>channels[0].target.node: 5</code> → <b>nodes[5]</b>（動かすノード）</li>
<li><code>channels[0].sampler: 0</code> → <b>animations[0].samplers[0]</b>（※ このアニメーションの中の配列）
<ul>
<li><code>input: 10</code> → <b>accessors[10]</b>（時刻）</li>
<li><code>output: 11</code> → <b>accessors[11]</b>（値）</li>
</ul>
</li>
</ul>
</li>
</ul>
</li>
</ul>

読み方のコツ：どの行も「フィールド名: 番号 → その番号の配列の要素」の形です。`buffer` の行まで来たら数値データ（バイナリ）の実体に着きます。

| 参照を持つ側 | フィールド | 指す先 |
| --- | --- | --- |
| scenes | `nodes[]` | nodes |
| nodes | `children[]` / `mesh` / `skin` / `camera` | nodes / meshes / skins / cameras |
| meshes（primitives） | `attributes.*` / `indices` / `material` | accessors / accessors / materials |
| accessors | `bufferView` | bufferViews |
| bufferViews | `buffer` | buffers |
| materials | `*Texture.index` | textures |
| textures | `source` / `sampler` | images / samplers |
| skins | `joints[]` / `inverseBindMatrices` | nodes / accessors |
| animations | `channels[].target.node` / `samplers[].input・output` | nodes / accessors |
| images（`.glb` 内） | `bufferView` | bufferViews |

参照を持たない側（images（外部ファイル時）・samplers・buffers・cameras）が行き止まりです。

## 全体の地図

<svg class="fig flow" viewBox="0 0 765 280" role="img" aria-label="glTF の構造：矢印はすべて「番号（インデックス）」で参照する"><defs><marker id="fl27197" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">glTF の構造：矢印はすべて「番号（インデックス）」で参照する</text><line x1="107.0" y1="64.0" x2="165.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl27197)"/><text x="136.0" y="58.0" text-anchor="middle" style="font-size:12px">nodes （番号）</text><line x1="247.0" y1="64.0" x2="314.5" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl27197)"/><text x="280.8" y="58.0" text-anchor="middle" style="font-size:12px">mesh</text><line x1="206.0" y1="87.0" x2="206.0" y2="125.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl27197)"/><text x="206.0" y="100.0" text-anchor="middle" style="font-size:12px">skin</text><line x1="396.5" y1="64.0" x2="464.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl27197)"/><text x="430.2" y="58.0" text-anchor="middle" style="font-size:12px">attributes / indices</text><line x1="355.5" y1="87.0" x2="355.5" y2="125.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl27197)"/><text x="355.5" y="100.0" text-anchor="middle" style="font-size:12px">material</text><line x1="565.0" y1="64.0" x2="623.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl27197)"/><text x="594.0" y="58.0" text-anchor="middle" style="font-size:12px">bufferView</text><line x1="681.5" y1="87.0" x2="681.5" y2="125.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl27197)"/><text x="681.5" y="100.0" text-anchor="middle" style="font-size:12px">buffer</text><line x1="406.0" y1="148.0" x2="467.5" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl27197)"/><text x="436.8" y="142.0" text-anchor="middle" style="font-size:12px">baseColorTexture .index</text><line x1="514.5" y1="171.0" x2="514.5" y2="209.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl27197)"/><text x="514.5" y="184.0" text-anchor="middle" style="font-size:12px">source</text><line x1="560.2" y1="171.0" x2="635.8" y2="209.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl27197)"/><text x="598.0" y="184.0" text-anchor="middle" style="font-size:12px">sampler</text><rect x="28.0" y="44.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="66.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">scenes</text><circle cx="30.0" cy="46.0" r="10" fill="#4c8bf5"/><text x="30.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="168.0" y="44.0" width="76" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="206.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">nodes</text><circle cx="170.0" cy="46.0" r="10" fill="#4c8bf5"/><text x="170.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="317.5" y="44.0" width="76" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="355.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">meshes</text><circle cx="319.5" cy="46.0" r="10" fill="#2ea043"/><text x="319.5" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="168.0" y="128.0" width="76" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="206.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">skins</text><circle cx="170.0" cy="130.0" r="10" fill="#2ea043"/><text x="170.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="467.0" y="44.0" width="95" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="514.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">accessors</text><circle cx="469.0" cy="46.0" r="10" fill="#e5a828"/><text x="469.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="308.0" y="128.0" width="95" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="355.5" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">materials</text><circle cx="310.0" cy="130.0" r="10" fill="#e5a828"/><text x="310.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="626.0" y="44.0" width="111" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="681.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">bufferViews</text><circle cx="628.0" cy="46.0" r="10" fill="#e5484d"/><text x="628.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text><rect x="641.5" y="128.0" width="80" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="681.5" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">buffers</text><circle cx="643.5" cy="130.0" r="10" fill="#e5484d"/><text x="643.5" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text><rect x="470.5" y="128.0" width="88" height="40" rx="9" fill="rgba(150,100,230,0.22)" stroke="#9664e6" stroke-width="2"/><text x="514.5" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">textures</text><circle cx="472.5" cy="130.0" r="10" fill="#9664e6"/><text x="472.5" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">5</text><rect x="476.5" y="212.0" width="76" height="40" rx="9" fill="rgba(150,100,230,0.22)" stroke="#9664e6" stroke-width="2"/><text x="514.5" y="232.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">images</text><circle cx="478.5" cy="214.0" r="10" fill="#9664e6"/><text x="478.5" y="214.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">5</text><rect x="637.5" y="212.0" width="88" height="40" rx="9" fill="rgba(150,100,230,0.22)" stroke="#9664e6" stroke-width="2"/><text x="681.5" y="232.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">samplers</text><circle cx="639.5" cy="214.0" r="10" fill="#9664e6"/><text x="639.5" y="214.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">5</text></svg>

| 参照元 | キー | 参照先（配列） |
| --- | --- | --- |
| **`scenes[i].nodes`** | `[...]` | `nodes` |
| `nodes[i].children` | `[...]` | `nodes`（子ノード） |
| `nodes[i].mesh` | 番号 | `meshes` |
| `nodes[i].skin` | 番号 | `skins` |
| `nodes[i].camera` | 番号 | `cameras` |
| `meshes[i].primitives[j].attributes` | `{"POSITION": 番号, ...}` | `accessors` |
| `meshes[i].primitives[j].indices` | 番号 | `accessors` |
| `meshes[i].primitives[j].material` | 番号 | `materials` |
| `accessors[i].bufferView` | 番号 | `bufferViews` |
| `bufferViews[i].buffer` | 番号 | `buffers` |
| `materials[i]....baseColorTexture.index` | 番号 | `textures` |
| `textures[i].source` | 番号 | `images` |
| `textures[i].sampler` | 番号 | `samplers` |
| `skins[i].joints` | `[...]` | `nodes`（ボーンになるノード） |
| `skins[i].inverseBindMatrices` | 番号 | `accessors` |
| `animations[i].channels[j].target.node` | 番号 | `nodes` |
| `animations[i].samplers[j].input / output` | 番号 | `accessors`（時刻・値） |

## 実際のファイルを読んでみる

glTF の最も小さな例（三角形 1 つ）です。**番号でどうつながっているか**を追いかけます。

```json
{
  "scene": 0,
  "scenes":  [ { "nodes": [ 0 ] } ],
  "nodes":   [ { "mesh": 0 } ],
  "meshes":  [ { "primitives": [ { "attributes": { "POSITION": 1 }, "indices": 0 } ] } ],
  "buffers": [ { "uri": "triangle.bin", "byteLength": 44 } ],
  "bufferViews": [
    { "buffer": 0, "byteOffset": 0, "byteLength": 6,  "target": 34963 },
    { "buffer": 0, "byteOffset": 8, "byteLength": 36, "target": 34962 }
  ],
  "accessors": [
    { "bufferView": 0, "componentType": 5123, "count": 3, "type": "SCALAR" },
    { "bufferView": 1, "componentType": 5126, "count": 3, "type": "VEC3", "max": [1, 1, 0], "min": [0, 0, 0] }
  ],
  "asset": { "version": "2.0" }
}
```

### 番号を順に追いかける

<svg class="fig flow" viewBox="0 0 1052 196" role="img" aria-label="三角形の頂点の位置を探す：番号をたどって、バイナリのどこかを見つける"><defs><marker id="fl5299" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">三角形の頂点の位置を探す：番号をたどって、バイナリのどこかを見つける</text><line x1="126.0" y1="64.0" x2="195.5" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl5299)"/><line x1="381.5" y1="64.0" x2="516.5" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl5299)"/><line x1="671.5" y1="64.0" x2="818.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl5299)"/><line x1="911.0" y1="87.0" x2="911.0" y2="125.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl5299)"/><text x="911.0" y="100.0" text-anchor="middle" style="font-size:12px">POSITION</text><line x1="795.0" y1="148.0" x2="737.0" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl5299)"/><line x1="451.0" y1="148.0" x2="393.0" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl5299)"/><rect x="28.0" y="44.0" width="95" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="75.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">scene = 0</text><circle cx="30.0" cy="46.0" r="10" fill="#4c8bf5"/><text x="30.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="198.5" y="44.0" width="180" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="288.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">scenes[0] .nodes=[0]</text><circle cx="200.5" cy="46.0" r="10" fill="#2ea043"/><text x="200.5" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="519.5" y="44.0" width="149" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="594.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">nodes[0] .mesh=0</text><circle cx="521.5" cy="46.0" r="10" fill="#e5a828"/><text x="521.5" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="821.0" y="44.0" width="180" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="911.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">meshes[0] POSITION=1</text><circle cx="823.0" cy="46.0" r="10" fill="#e5484d"/><text x="823.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text><rect x="798.0" y="128.0" width="226" height="40" rx="9" fill="rgba(150,100,230,0.22)" stroke="#9664e6" stroke-width="2"/><text x="911.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">accessors[1] .bufferView=1</text><circle cx="800.0" cy="130.0" r="10" fill="#9664e6"/><text x="800.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">5</text><rect x="454.0" y="128.0" width="280" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="594.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">bufferViews[1] .buffer=0 offset=8</text><circle cx="456.0" cy="130.0" r="10" fill="#4c8bf5"/><text x="456.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">6</text><rect x="187.0" y="128.0" width="203" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="288.5" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">buffers[0] triangle.bin</text><circle cx="189.0" cy="130.0" r="10" fill="#2ea043"/><text x="189.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">7</text></svg>

| 手順 | 見るところ | 値 | 意味 |
| --- | --- | --- | --- |
| 1 | `scene` | `0` | 表示するシーンは `scenes[0]` |
| 2 | `scenes[0].nodes` | `[0]` | シーンのノードは `nodes[0]` |
| 3 | `nodes[0].mesh` | `0` | そのノードのメッシュは `meshes[0]` |
| 4 | `meshes[0].primitives[0].attributes.POSITION` | `1` | 頂点の位置は `accessors[1]` |
| 5 | `accessors[1].bufferView` | `1` | そのデータは、`bufferViews[1]` の範囲 |
| 6 | `bufferViews[1].buffer` | `0` | その範囲は、`buffers[0]`（`triangle.bin`）の8 バイト目から 36 バイト |
| 7 | `meshes[0].primitives[0].indices` | `0` | インデックス（三角形の番号リスト）は `accessors[0]` |

番号をたどるだけで「どのファイルの何バイト目から、何を読むか」が分かります。

## データ本体：buffers・bufferViews・accessors

**頂点やインデックスなどの数値**は、バイナリで保存されています。それを取り出すために3 段階で指定します。

<svg class="fig" viewBox="0 0 640 300" role="img" aria-label="buffer・bufferView・accessor の関係">
<defs><marker id="sb" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="currentColor"/></marker></defs>
<text x="20" y="22" class="fig-title">buffer（バイナリ全体）</text>
<rect x="20" y="34" width="600" height="36" fill="rgba(150,150,150,0.2)" stroke="currentColor" stroke-width="2"/>
<rect x="20" y="34" width="100" height="36" fill="rgba(229,170,40,0.45)" stroke="currentColor"/><text x="30" y="57">インデックス</text>
<rect x="130" y="34" width="300" height="36" fill="rgba(76,139,245,0.4)" stroke="currentColor"/><text x="140" y="57">頂点（位置・法線・UV が、まとまっている）</text>
<rect x="440" y="34" width="180" height="36" fill="rgba(46,160,67,0.4)" stroke="currentColor"/><text x="450" y="57">アニメーションの値</text>
<text x="20" y="102" class="fig-title">bufferView（buffer の、どこからどこまでか）</text>
<rect x="20" y="114" width="100" height="30" fill="rgba(229,170,40,0.45)" stroke="currentColor"/><text x="28" y="134">view[0]</text>
<rect x="130" y="114" width="300" height="30" fill="rgba(76,139,245,0.4)" stroke="currentColor"/><text x="138" y="134" style="font-size:11px">view[1]  buffer=0, byteOffset, byteLength</text>
<line x1="70" y1="72" x2="70" y2="112" stroke="currentColor" stroke-width="1.5" marker-end="url(#sb)"/>
<line x1="280" y1="72" x2="280" y2="112" stroke="currentColor" stroke-width="1.5" marker-end="url(#sb)"/>
<text x="20" y="180" class="fig-title">accessor（bufferView の中の、どう読むか）</text>
<rect x="130" y="192" width="90" height="30" fill="rgba(76,139,245,0.7)" stroke="currentColor"/><text x="138" y="212" style="fill:#fff">位置</text>
<rect x="220" y="192" width="90" height="30" fill="rgba(46,160,67,0.7)" stroke="currentColor"/><text x="228" y="212" style="fill:#fff">法線</text>
<rect x="310" y="192" width="60" height="30" fill="rgba(229,72,77,0.7)" stroke="currentColor"/><text x="316" y="212" style="fill:#fff">UV</text>
<rect x="370" y="192" width="90" height="30" fill="rgba(76,139,245,0.7)" stroke="currentColor"/><text x="378" y="212" style="fill:#fff">位置</text>
<text x="20" y="250" style="font-size:12px">POSITION accessor：componentType=FLOAT, type=VEC3, count=頂点数, byteOffset=0</text>
<text x="20" y="270" style="font-size:12px">NORMAL accessor：byteOffset=12 …（同じ bufferView の、別の場所）</text>
<line x1="180" y1="146" x2="180" y2="190" stroke="currentColor" stroke-width="1.5" marker-end="url(#sb)"/>
</svg>

| 段階 | 役割 | 主なキー |
| --- | --- | --- |
| buffer | バイナリ全体（`.bin` ファイル、または `.glb` 内のデータ） | `uri`（ファイル名）、`byteLength` |
| bufferView | buffer のある範囲 | `buffer`（番号）、`byteOffset`、`byteLength`、`byteStride`、`target` |
| accessor | bufferView の中の 「どう読むか」 | `bufferView`（番号）、`byteOffset`、`componentType`、`count`、`type` |

### accessor が持つ情報

| キー | 意味 | 例 |
| --- | --- | --- |
| `componentType` | 1 つの数の型 | `5126`＝float、`5125`＝unsigned int、`5123`＝unsigned short、`5122`＝short、`5121`＝unsigned byte、`5120`＝byte |
| `type` | まとまりの種類 | `"SCALAR"`（1 つ）、`"VEC2"`、`"VEC3"`、`"VEC4"`、`"MAT4"` |
| `count` | 要素の個数 | 頂点の数 |
| `byteOffset` | bufferView の先頭からのずれ | `0`、`12` |
| `normalized` | 整数を 0〜1 に変換して読むか | UV や色（`unsigned byte`）に使う |
| `min` / `max` | 値の範囲 | POSITION は必須（境界の計算に使える） |

「`VEC3` の `float` が `count` 個」と指定すれば、頂点の位置の並びが取り出せます。

#### 型の組み合わせと 1 要素の大きさ

仕様（glTF 2.0 Specification の Accessors の節）は、`componentType` と `normalized` の組み合わせで「実効的な成分の型」を決めます。`5120`〜`5123` の 4 つは整数のままでも `normalized: true` を付けて 0〜1（符号つきなら −1〜+1）の小数として読むこともできます。変換式は `unsigned byte` なら `c / 255.0`、`unsigned short` なら `c / 65535.0` です。符号つきは `max(c, -127) / 127.0`（byte）と `max(c, -32767) / 32767.0`（short）なので `-128` と `-127` はどちらも `-1.0` になります。`normalized` を `true` にできるのは整数の型だけで `5125`（unsigned int）と `5126`（float）には付けられません。多バイトの値はすべてリトルエンディアンです。

1 要素の大きさは成分の大きさに成分の数（`SCALAR` が 1、`VEC2` が 2、`VEC3` が 3、`VEC4` が 4、`MAT2` が 4、`MAT3` が 9、`MAT4` が 16）を掛けたものです。`VEC3` の `float` なら 12 バイト、`VEC2` の `unsigned short` なら 4 バイトです。行列だけは例外で**列ごとに 4 バイトの倍数へ切り上げます**。`MAT3` の `unsigned byte` は 1 列が 3 バイトではなく 4 バイトになり全体で 12 バイトです（`MAT2` の 1 バイト成分は 8 バイト、`MAT3` の 2 バイト成分は 24 バイト）。スキンの逆バインド行列は `MAT4` の `float`（64 バイト）なので、この切り上げは関係しません。

#### 並びのきまり

bufferView の中の i 番目の要素は `accessor.byteOffset + i × stride` の位置から始まります。`stride` は bufferView に `byteStride` があればその値、なければ 1 要素の大きさです。bufferView の長さは最後の要素まで入る長さ（`byteOffset + (count − 1) × stride + 要素の大きさ`）以上でなければなりません。足りないファイルは壊れているので読む前に確かめると範囲外アクセスを防げます。

`accessor.byteOffset` と `bufferView.byteOffset` はどちらも成分の大きさの倍数でなければなりません。頂点属性に使う accessor はさらに厳しく 4 バイト境界に置きます。この決まりのおかげで読み込み側は buffer の先頭を `float*` や `uint16_t*` にそのまま読み替えられます。`memcpy` でコピーすれば済むので境界の揃っていない読み方（1 バイトずつ組み立てる）は要りません。

#### bufferView を持たない accessor とスパース accessor

`bufferView` が無い accessor はすべての要素が 0 として扱われます。モーフ ターゲットで「ほとんどの頂点は動かない」ときのために `sparse` で一部の要素だけを置き換えられます。`sparse` は `count`（置き換える個数）、`indices`（置き換える要素の番号。unsigned の整数で昇順で重複なし）、`values`（置き換えた値）を持ちます。i 番目の値を求めるには `indices` に i があれば `values` の対応する値をなければ元の accessor の値（`bufferView` が無ければ 0）を使います。たとえば 12636 頂点のうち 10 頂点だけが動くモーフなら密に書く 12636 × 12 バイトの代わりに、10 個の番号と 10 個のベクトルで済みます。tinygltf は `Accessor::sparse` に持たせますがフラットな配列として取り出す補助は用意していないので、自分で上の手順を書く必要があります（このコードは仕様から書いたもので、コンパイルしていません）。

```cpp
// sparse accessor の i 番目の要素を求める考え方（成分は float の VEC3 とする）。
// dense: 密な値の配列（bufferView が無ければ 0 で埋めた配列）
// sparse_indices / sparse_values: sparse.indices と sparse.values を読んだもの（ともに sparse.count 個）
void ApplySparse(std::vector<float>& dense,
                 const std::vector<uint32_t>& sparse_indices,
                 const std::vector<float>& sparse_values) {
  for (size_t j = 0; j < sparse_indices.size(); ++j) {
    const size_t dst = static_cast<size_t>(sparse_indices[j]) * 3;  // 3 は VEC3 の成分数
    dense[dst + 0] = sparse_values[j * 3 + 0];  // 置き換えるので、元の値は使わない
    dense[dst + 1] = sparse_values[j * 3 + 1];
    dense[dst + 2] = sparse_values[j * 3 + 2];
  }
}
```

#### min / max

`min` と `max` は成分ごとの最小値と最大値の配列で長さは成分の数と同じです。頂点の位置（`POSITION`）とアニメーションの入力（時刻）の accessor には、**必ず付けなければなりません**。位置の `min` / `max` はそのままメッシュの AABB（軸に平行な箱）になるので、バッファを走査せずにカリング用の境界を作れます。`normalized` な整数の accessor でも `min` / `max` は正規化する前の整数の値で書きます。float の accessor では JSON の数値が float に丸めたあとで一致していれば有効です（`1.2` と書かれていても、float の `1.2` の値と一致します）。

### byteStride（インターリーブ）

位置・法線・UV を 1 頂点ぶんずつ交互に並べる（インターリーブ）と、頂点バッファそのままで GPU に渡せます。

```text
通常：  [位置×N] [法線×N] [UV×N]           （項目ごとに、まとまる）
交互：  [位置 法線 UV][位置 法線 UV] ...     （1 頂点ずつ、まとまる）  → byteStride = 32 など
```

- `byteStride` が無い: 要素は隙間なく並ぶ
- `byteStride` がある: 次の要素までの距離。要素の大きさ以上

仕様は `byteStride` に決まりを置いています。値は 4 以上 252 以下の 4 の倍数で bufferView の長さを超えてはいけません。同じ bufferView を 2 つ以上の頂点属性が使うときは、必ず `byteStride` を書きます。頂点属性以外（インデックスやアニメーションの値）の bufferView には書いてはいけません。

tinygltf では`Accessor::ByteStride(bufferView)` が、実際の間隔を返します（隙間なしなら要素のサイズ）。

## シーンとノード

**ノード**は 3D 空間の中の 1 つの「物」です。親子関係を持ち位置・回転・拡大を持ちます。

```json
"nodes": [
  { "name": "Character", "children": [1, 2], "translation": [0, 0, 5] },
  { "name": "Body", "mesh": 0 },
  { "name": "Weapon", "mesh": 1, "translation": [0.5, 1, 0], "rotation": [0, 0, 0, 1] }
]
```

<svg class="fig flow" viewBox="0 0 655 280" role="img" aria-label="ノードは親子の木。子の位置は、親の位置を基準にした相対値"><defs><marker id="fl22118" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">ノードは親子の木。子の位置は、親の位置を基準にした相対値</text><line x1="126.0" y1="148.0" x2="184.0" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl22118)"/><text x="155.0" y="142.0" text-anchor="middle" style="font-size:12px">nodes=[0]</text><line x1="338.5" y1="125.0" x2="452.5" y2="87.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl22118)"/><text x="395.5" y="100.0" text-anchor="middle" style="font-size:12px">children</text><line x1="338.5" y1="171.0" x2="452.5" y2="209.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl22118)"/><text x="395.5" y="184.0" text-anchor="middle" style="font-size:12px">children</text><rect x="28.0" y="128.0" width="95" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2" opacity="0.55"/><text x="75.5" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">scenes[0]</text><circle cx="30.0" cy="130.0" r="10" fill="#4c8bf5"/><text x="30.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="187.0" y="128.0" width="165" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="269.5" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">nodes[0] Character</text><circle cx="189.0" cy="130.0" r="10" fill="#2ea043"/><text x="189.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="424.0" y="44.0" width="195" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="521.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">nodes[1] Body (mesh 0)</text><circle cx="426.0" cy="46.0" r="10" fill="#e5a828"/><text x="426.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="416.0" y="212.0" width="211" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="521.5" y="232.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">nodes[2] Weapon (mesh 1)</text><circle cx="418.0" cy="214.0" r="10" fill="#e5a828"/><text x="418.0" y="214.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text></svg>

- `children`: 子ノードの番号のリスト。子の位置・回転は親からの相対値
- `mesh`: このノードに表示するメッシュの番号
- `translation`: 位置 `[x, y, z]`
- `rotation`: 回転 `[x, y, z, w]`（クォータニオン）
- `scale`: 拡大 `[x, y, z]`
- `matrix`: 上の 3 つの代わりに4×4 行列（16 個、列優先）で指定。最後の行が `(0, 0, 0, 1)` でせん断や射影を含まない（TRS に分解できる）行列でなければならない
- `skin`: ボーンを使うときスキンの番号
- `camera`: カメラを使うときカメラの番号

!!! warning "TRS と matrix は、どちらか一方"
    `translation` / `rotation` / `scale` と `matrix` は、どちらか一方で指定されます。tinygltf では`matrix` が空かどうかで、判断します（[データの取り出し方](reading.md)）。

`scenes[i].nodes` はそのシーンの根（ルート）のノードの番号です。根から `children` をたどると全ノードに到達します。ノードの親子はサイクルのない木の集まりでなければならず 1 つのノードの親は 0 個か 1 個です。同じ番号を `children` に 2 回書くこともできません。

TRS から局所行列を作る順序は拡大 → 回転 → 移動です。列ベクトルの書き方では `M = T × R × S` になります（`translation` は最後に足されます）。ノードのワールド行列は親のワールド行列に自分の局所行列を掛けたものです。回転のクォータニオンは `(x, y, z, w)` の順で長さが 1 でなければなりません。何も書かなければ局所変換は単位行列です。アニメーションの対象にできるのは `matrix` を持たないノードだけです。行列の分解は一意に決まらず 1 つの成分だけを動かすと実装によって結果が変わるからです。

## メッシュとプリミティブ

**`meshes` の 1 つ**は 複数の「プリミティブ」を持ちます。プリミティブは1 つのマテリアルで描く、三角形の集まりです。

```json
"meshes": [
  {
    "name": "Character",
    "primitives": [
      { "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 }, "indices": 3, "material": 0 },
      { "attributes": { "POSITION": 4, "NORMAL": 5, "TEXCOORD_0": 6 }, "indices": 7, "material": 1 }
    ]
  }
]
```

- `attributes`: 頂点の項目名 → accessor の番号の対応
- `indices`: 三角形のインデックスの accessor の番号（無ければ、頂点を順に並べる）
- `material`: マテリアルの番号（省略すると、既定のマテリアル）
- `mode`: 描画の種類（`4`＝三角形のリスト。通常）

### 頂点属性の名前

| 名前 | 内容 | type |
| --- | --- | --- |
| `POSITION` | 位置 | `VEC3` float |
| `NORMAL` | 法線 | `VEC3` float |
| `TANGENT` | 接線（法線マップ用）。w は従接線の向き（±1） | `VEC4` float |
| `TEXCOORD_0` | UV（1 組目） | `VEC2` |
| `TEXCOORD_1` | UV（2 組目。ライトマップなど） | `VEC2` |
| `COLOR_0` | 頂点カラー | `VEC3` / `VEC4` |
| `JOINTS_0` | 影響を受けるボーンの番号（4 つ） | `VEC4` unsigned byte/short |
| `WEIGHTS_0` | ボーンの重み（4 つ。合計 1） | `VEC4` float、または正規化した unsigned byte/short |

仕様はこの表の組み合わせ以外を認めていません。`TEXCOORD_n` と `COLOR_n` は float のほかに**正規化した** unsigned byte / unsigned short でも書けます（`normalized: true`）。`COLOR_n` の `n` と `TEXCOORD_n` の `n` は 0 から欠番なしに増やします（`TEXCOORD_1` があるなら `TEXCOORD_0` も必要です）。名前が `_` で始まる属性（`_TEMPERATURE` など）はアプリケーション独自のデータです。`COLOR_0` の成分は 0〜1 の範囲に入っていなければならず `TANGENT` の `w` は −1 か +1 です。1 つのプリミティブの属性の accessor は `count` がすべて同じでなければなりません。

ボーンが 1 頂点につき 5 本以上必要なときは `JOINTS_1` と `WEIGHTS_1`（さらに 4 本ぶん）を足します。`JOINTS_n` と `WEIGHTS_n` は必ず対で書き使わない枠は重み 0・ボーン番号 0 にします。重みを正規化した整数で持つときは合計がちょうど 1 になっていなければなりません（unsigned byte なら 255 を使って合計 255 になるよう量子化します）。仕様は実装が最初の 4 本だけに対応してよいとしているので、ゲーム側で「1 頂点 4 本まで」と決めて書き出すのは普通のやり方です。

このプリミティブごとに 1 回の描画（`DrawIndexed`）になります。マテリアルが 2 つならプリミティブは 2 つです（[メッシュとテクスチャ](../../3d/mesh-textures.md)）。

## マテリアル・テクスチャ・画像・サンプラー

**マテリアル**は質感の設定です。テクスチャを番号で参照します。

```json
"materials": [
  {
    "name": "Skin",
    "pbrMetallicRoughness": {
      "baseColorTexture": { "index": 0 },
      "baseColorFactor": [1, 1, 1, 1],
      "metallicFactor": 0.0,
      "roughnessFactor": 0.8,
      "metallicRoughnessTexture": { "index": 1 }
    },
    "normalTexture": { "index": 2 },
    "occlusionTexture": { "index": 1 },
    "emissiveFactor": [0, 0, 0]
  }
],
"textures": [
  { "source": 0, "sampler": 0 },
  { "source": 1, "sampler": 0 },
  { "source": 2, "sampler": 0 }
],
"images":   [ { "uri": "skin_albedo.png" }, { "uri": "skin_orm.png" }, { "uri": "skin_normal.png" } ],
"samplers": [ { "magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497 } ]
```

<svg class="fig flow" viewBox="0 0 632 280" role="img" aria-label="マテリアル → テクスチャ → 画像・サンプラー。ここも、すべて番号でつながる"><defs><marker id="fl91863" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">マテリアル → テクスチャ → 画像・サンプラー。ここも、すべて番号でつながる</text><line x1="149.0" y1="148.0" x2="207.0" y2="148.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl91863)"/><text x="178.0" y="142.0" text-anchor="middle" style="font-size:12px">baseColorTexture.index=0</text><line x1="324.0" y1="126.5" x2="431.8" y2="87.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl91863)"/><text x="377.9" y="100.8" text-anchor="middle" style="font-size:12px">source=0</text><line x1="324.0" y1="169.5" x2="436.0" y2="210.5" stroke="currentColor" stroke-width="2" marker-end="url(#fl91863)"/><text x="380.0" y="184.0" text-anchor="middle" style="font-size:12px">sampler=0</text><rect x="28.0" y="128.0" width="118" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2" opacity="0.55"/><text x="87.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">materials[0]</text><circle cx="30.0" cy="130.0" r="10" fill="#4c8bf5"/><text x="30.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="210.0" y="128.0" width="111" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="265.5" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">textures[0]</text><circle cx="212.0" cy="130.0" r="10" fill="#2ea043"/><text x="212.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="385.0" y="44.0" width="219" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="494.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">images[0] skin albedo.png</text><circle cx="387.0" cy="46.0" r="10" fill="#e5a828"/><text x="387.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="439.0" y="212.0" width="111" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="494.5" y="232.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">samplers[0]</text><circle cx="441.0" cy="214.0" r="10" fill="#e5a828"/><text x="441.0" y="214.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text></svg>

| 配列 | 役割 | 主なキー |
| --- | --- | --- |
| `materials` | 質感の設定 | `pbrMetallicRoughness`（`baseColorFactor`・`metallicFactor`・`roughnessFactor`・各テクスチャ）、`normalTexture`、`occlusionTexture`、`emissiveTexture`、`alphaMode` |
| `textures` | 画像 + サンプラーの組み合わせ | `source`（画像の番号）、`sampler`（サンプラーの番号） |
| `images` | 画像データ | `uri`（ファイル名）、または `bufferView`（`.glb` に埋め込み） |
| `samplers` | 読み方の設定 | `magFilter`、`minFilter`、`wrapS`、`wrapT` |

### テクスチャの参照は 2 段階

1. マテリアル → テクスチャ: `{ "index": 0 }` ＝ `textures[0]`
2. テクスチャ → 画像・サンプラー: `source` ＝ `images[…]`、`sampler` ＝ `samplers[…]`

同じ画像を別のサンプラーで使うときは、`textures` の要素が増えます（画像は 1 つテクスチャが 2 つ）。

### alphaMode と doubleSided

マテリアルには透明の扱いを決める `alphaMode` があります。値は 3 つです。`OPAQUE`（既定）はアルファを無視して不透明に描きます。`MASK` はベースカラーのアルファが `alphaCutoff`（既定 0.5）以上なら不透明、未満なら完全に透明として扱います。木の葉や金網のように「抜け」で表すものに使い深度は書き込むのでソートは要りません。`BLEND` は背景と「over」で混ぜる半透明です。ソートの要・不要や深度の書き込みは仕様が実装に任せています（完全な正解がないからです）。

`doubleSided` が `false`（既定）なら裏向きの三角形は描きません。`true` なら両面を描き裏から見た面の法線は反転して使います。薄い布や葉のように裏側も見えるモデルに使います。バックフェイス カリングの設定をマテリアルから決める値だと覚えておくと `D3D11_RASTERIZER_DESC` の `CullMode` を切り替える場所が分かります。

マテリアルを何も指定しないプリミティブはプロパティが 1 つも無い既定のマテリアルで描きます。ベースカラーは白（金属度と粗さは 1）ですが発光はなく照明が無ければ黒く見えます。

### PBR のテクスチャ

| 場所 | 内容 | 色空間 |
| --- | --- | --- |
| `baseColorTexture` | ベースカラー（RGB + A） | sRGB |
| `metallicRoughnessTexture` | G ＝ roughness、B ＝ metallic | リニア |
| `normalTexture` | 法線マップ | リニア |
| `occlusionTexture` | R ＝ AO（metallicRoughness と、同じ画像を使うことが多い） | リニア |
| `emissiveTexture` | 自己発光 | sRGB |

色空間を間違えないようにします（[PBR](../../3d/pbr.md#色空間とトーンマッピング)）。

## スキンとアニメーション

### スキン（ボーン）

**ボーンは普通のノードです**。スキンは 「どのノードをボーンとして使うか」の一覧を持ちます。

```json
"skins": [
  { "joints": [3, 4, 5, 6], "inverseBindMatrices": 8, "skeleton": 3 }
]
```

- `joints`: ボーンになるノードの番号のリスト。順番が `JOINTS_0` の番号に対応
- `inverseBindMatrices`: 逆バインド行列の accessor の番号（`MAT4`）。ボーンごとに 1 つ（[スキニング](../../3d/skinning-animation.md)のオフセット行列）
- `skeleton`: ボーンの根のノードの番号

頂点の `JOINTS_0` の値 `2` は「`skins[0].joints[2]` のボーン」という意味です（ノードの番号そのものではなく、`joints` 配列の位置）。ここも番号のもう 1 段の参照です。

<svg class="fig flow" viewBox="0 0 634 112" role="img" aria-label="頂点のボーン番号は、joints 配列の位置。その先が、ノードの番号"><defs><marker id="fl7390" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">頂点のボーン番号は、joints 配列の位置。その先がノードの番号</text><line x1="149.0" y1="64.0" x2="207.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl7390)"/><text x="178.0" y="58.0" text-anchor="middle" style="font-size:12px">joints の 2 番目</text><line x1="408.0" y1="64.0" x2="466.0" y2="64.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl7390)"/><text x="437.0" y="58.0" text-anchor="middle" style="font-size:12px">ノード番号</text><rect x="28.0" y="44.0" width="118" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="87.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">JOINTS 0 = 2</text><circle cx="30.0" cy="46.0" r="10" fill="#4c8bf5"/><text x="30.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="210.0" y="44.0" width="195" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="307.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">skins[0].joints[2] = 5</text><circle cx="212.0" cy="46.0" r="10" fill="#2ea043"/><text x="212.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="469.0" y="44.0" width="137" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="537.5" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">nodes[5] （ボーン）</text><circle cx="471.0" cy="46.0" r="10" fill="#e5a828"/><text x="471.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text></svg>

### アニメーション

アニメーションは 「どのノードの何をどう変えるか」です。

```json
"animations": [
  {
    "name": "Walk",
    "samplers": [ { "input": 10, "output": 11, "interpolation": "LINEAR" } ],
    "channels": [ { "sampler": 0, "target": { "node": 5, "path": "rotation" } } ]
  }
]
```

<svg class="fig flow" viewBox="0 0 868 305" role="img" aria-label="アニメーション：channel が、sampler と、動かすノードを指す"><defs><marker id="fl6720" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">アニメーション：channel が、sampler と、動かすノードを指す</text><line x1="157.0" y1="173.2" x2="215.0" y2="173.2" stroke="currentColor" stroke-width="2" marker-end="url(#fl6720)"/><line x1="328.8" y1="150.2" x2="420.2" y2="112.2" stroke="currentColor" stroke-width="2" marker-end="url(#fl6720)"/><text x="374.5" y="125.2" text-anchor="middle" style="font-size:12px">sampler=0</text><line x1="328.8" y1="196.2" x2="420.2" y2="234.2" stroke="currentColor" stroke-width="2" marker-end="url(#fl6720)"/><text x="374.5" y="209.2" text-anchor="middle" style="font-size:12px">target.node=5</text><line x1="534.0" y1="83.4" x2="633.0" y2="73.7" stroke="currentColor" stroke-width="2" marker-end="url(#fl6720)"/><text x="583.5" y="72.5" text-anchor="middle" style="font-size:12px">input</text><line x1="534.0" y1="102.7" x2="631.1" y2="125.0" stroke="currentColor" stroke-width="2" marker-end="url(#fl6720)"/><text x="582.5" y="107.8" text-anchor="middle" style="font-size:12px">output</text><rect x="28.0" y="153.2" width="126" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="91.0" y="173.2" text-anchor="middle" dominant-baseline="central" style="font-weight:600">animations[0]</text><circle cx="30.0" cy="155.2" r="10" fill="#4c8bf5"/><text x="30.0" y="155.2" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">1</text><rect x="218.0" y="153.2" width="111" height="40" rx="9" fill="rgba(46,160,67,0.22)" stroke="#2ea043" stroke-width="2"/><text x="273.5" y="173.2" text-anchor="middle" dominant-baseline="central" style="font-weight:600">channels[0]</text><circle cx="220.0" cy="155.2" r="10" fill="#2ea043"/><text x="220.0" y="155.2" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">2</text><rect x="420.0" y="69.2" width="111" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="475.5" y="89.2" text-anchor="middle" dominant-baseline="central" style="font-weight:600">samplers[0]</text><circle cx="422.0" cy="71.2" r="10" fill="#e5a828"/><text x="422.0" y="71.2" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="393.0" y="237.2" width="165" height="40" rx="9" fill="rgba(229,170,40,0.25)" stroke="#e5a828" stroke-width="2"/><text x="475.5" y="257.2" text-anchor="middle" dominant-baseline="central" style="font-weight:600">nodes[5] .rotation</text><circle cx="395.0" cy="239.2" r="10" fill="#e5a828"/><text x="395.0" y="239.2" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">3</text><rect x="636.0" y="44.0" width="190" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="731.0" y="64.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">accessors[10] （時刻）</text><circle cx="638.0" cy="46.0" r="10" fill="#e5484d"/><text x="638.0" y="46.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text><rect x="622.0" y="128.0" width="218" height="40" rx="9" fill="rgba(229,72,77,0.20)" stroke="#e5484d" stroke-width="2"/><text x="731.0" y="148.0" text-anchor="middle" dominant-baseline="central" style="font-weight:600">accessors[11] （回転の値）</text><circle cx="624.0" cy="130.0" r="10" fill="#e5484d"/><text x="624.0" y="130.0" text-anchor="middle" dominant-baseline="central" style="fill:#fff;font-size:12px;font-weight:700">4</text></svg>

- `channels[j].target.node`: 動かすノードの番号
- `channels[j].target.path`: 何を動かすか：`translation` / `rotation` / `scale` / `weights`
- `channels[j].sampler`: `samplers` の番号（値の出所）
- `samplers[j].input`: 時刻の accessor の番号（`SCALAR` float）
- `samplers[j].output`: 値の accessor の番号（`VEC3` / `VEC4`）
- `interpolation`: 補間：`LINEAR`、`STEP`、`CUBICSPLINE`

時刻の配列と値の配列は同じ数で時刻 `input[k]` のときの値が `output[k]` です（[スキニング](../../3d/skinning-animation.md)のキーフレーム）。ただし `CUBICSPLINE` だけは別で 1 つのキーフレームに「入力側の接線・値・出力側の接線」の 3 つが並ぶので、`output` の要素数は `input` の 3 倍です。

仕様は時刻の accessor に決まりを置いています。型は `SCALAR` の float で `min` と `max` が必須です。値は 0 以上で**厳密に増加**します（同じ時刻を 2 回書けません）。単位は秒でアニメーションの開始時刻からの相対値です。`interpolation` を省略したときは `LINEAR` です。回転（クォータニオン）の `LINEAR` は球面線形補間（slerp）です。隣り合う 2 つのキーフレームの内積が負のときは片方の符号をすべて反転して、短いほうの弧を通るようにします。`STEP` は次のキーフレームの時刻までは前の値を保ちます。`CUBICSPLINE` はキーフレームが 2 個以上ないと使えません。

## 構造の覚え方

- 何を表示するか: `scenes` → `nodes`（親子の木）
- ノードは何を持つか: 位置・回転・拡大（TRS）と、`mesh` / `skin` / `camera` の番号
- メッシュの形は: `meshes` → `primitives` → `attributes` / `indices`（accessor の番号）
- 数値の実体は: `accessors` → `bufferViews` → `buffers`（3 段階で、番号をたどる）
- 見た目は: `primitives[].material` → `materials` → `textures` → `images` + `samplers`
- ボーンは: `skins[].joints`（ノードの番号の一覧）、頂点の `JOINTS_0` はjoints の位置
- 動きは: `animations` → `channels`（どのノードを）、`samplers`（時刻と値の accessor）

すべて「配列の何番目か」で、つながっています。

<!-- fig:gltf-chain:begin -->

<svg class="fig illust motion" data-fig="gltf-chain" viewBox="0 0 780 440" role="img"><rect x="0" y="0" width="780" height="440" rx="14" fill="#ffffff"/>
<defs><marker id="arr-gltf-chain" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="#1f2937"/>
</marker>
</defs>
<text x="20" y="28" text-anchor="start" style="font-size:17px;font-weight:700;fill:#1f2937">glTF は、番号でたどる: シーン → ノード → メッシュ → データの場所</text>
<g opacity="0"><animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.0538;0.0541;1.0000" values="0;0;1;1"/><rect x="70" y="110" width="170" height="60" fill="#ffffff" stroke="#2563eb" stroke-width="3"/>
<text x="155" y="136" text-anchor="middle" style="font-size:16px;font-weight:700;fill:#1f2937">scene</text>
<text x="155" y="156" text-anchor="middle" style="font-size:10px;font-weight:500;fill:#64748b">scenes[0].nodes = [0]</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.1728;0.1730;1.0000" values="0;0;1;1"/><rect x="280" y="110" width="170" height="60" fill="#ffffff" stroke="#2ea043" stroke-width="3"/>
<text x="365" y="136" text-anchor="middle" style="font-size:16px;font-weight:700;fill:#1f2937">node</text>
<text x="365" y="156" text-anchor="middle" style="font-size:10px;font-weight:500;fill:#64748b">nodes[0].mesh = 0</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.2917;0.2919;1.0000" values="0;0;1;1"/><rect x="490" y="110" width="170" height="60" fill="#ffffff" stroke="#e5aa28" stroke-width="3"/>
<text x="575" y="136" text-anchor="middle" style="font-size:16px;font-weight:700;fill:#1f2937">mesh</text>
<text x="575" y="156" text-anchor="middle" style="font-size:10px;font-weight:500;fill:#64748b">meshes[0].primitives[0]</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.4106;0.4108;1.0000" values="0;0;1;1"/><rect x="490" y="250" width="170" height="60" fill="#ffffff" stroke="#7c3aed" stroke-width="3"/>
<text x="575" y="276" text-anchor="middle" style="font-size:16px;font-weight:700;fill:#1f2937">accessor</text>
<text x="575" y="296" text-anchor="middle" style="font-size:10px;font-weight:500;fill:#64748b">attributes.POSITION = 2</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.5295;0.5297;1.0000" values="0;0;1;1"/><rect x="280" y="250" width="170" height="60" fill="#ffffff" stroke="#e5484d" stroke-width="3"/>
<text x="365" y="276" text-anchor="middle" style="font-size:16px;font-weight:700;fill:#1f2937">bufferView</text>
<text x="365" y="296" text-anchor="middle" style="font-size:10px;font-weight:500;fill:#64748b">accessors[2].bufferView = 1</text>
</g>
<g opacity="0"><animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.6484;0.6486;1.0000" values="0;0;1;1"/><rect x="70" y="250" width="170" height="60" fill="#ffffff" stroke="#64748b" stroke-width="3"/>
<text x="155" y="276" text-anchor="middle" style="font-size:16px;font-weight:700;fill:#1f2937">buffer</text>
<text x="155" y="296" text-anchor="middle" style="font-size:10px;font-weight:500;fill:#64748b">bufferViews[1].buffer = 0</text>
</g>
<line x1="240" y1="140" x2="276" y2="140" stroke="#e5484d" stroke-width="3" marker-end="url(#arr-gltf-chain)" opacity="0"><animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.1565;0.1568;1.0000" values="0;0;1;1"/></line>
<line x1="450" y1="140" x2="486" y2="140" stroke="#e5484d" stroke-width="3" marker-end="url(#arr-gltf-chain)" opacity="0"><animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.2755;0.2757;1.0000" values="0;0;1;1"/></line>
<line x1="575" y1="172" x2="575" y2="246" stroke="#e5484d" stroke-width="3" marker-end="url(#arr-gltf-chain)" opacity="0"><animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.3944;0.3946;1.0000" values="0;0;1;1"/></line>
<line x1="486" y1="280" x2="450" y2="280" stroke="#e5484d" stroke-width="3" marker-end="url(#arr-gltf-chain)" opacity="0"><animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.5133;0.5135;1.0000" values="0;0;1;1"/></line>
<line x1="276" y1="280" x2="240" y2="280" stroke="#e5484d" stroke-width="3" marker-end="url(#arr-gltf-chain)" opacity="0"><animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.6322;0.6324;1.0000" values="0;0;1;1"/></line>
<text x="390" y="370" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">glTF の JSON は、配列の添字(番号)でつながっている<animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.0538;0.0541;1.0000" values="1;1;0;0"/></text>
<text x="390" y="370" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">シーンは、ルートのノードの番号を持つ<animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.0538;0.0541;0.1728;0.1730;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="370" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">ノードは、メッシュの番号を持つ<animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.1728;0.1730;0.2917;0.2919;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="370" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">メッシュは、プリミティブを持つ<animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.2917;0.2919;0.4106;0.4108;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="370" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">プリミティブの属性(POSITION)がアクセサの番号を指す<animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.4106;0.4108;0.5295;0.5297;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="370" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">アクセサは、バッファビューの番号を指す(どのバイト範囲か)<animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.5295;0.5297;0.6484;0.6486;1.0000" values="0;0;1;1;0;0"/></text>
<text x="390" y="370" text-anchor="middle" style="font-size:14px;font-weight:700;fill:#1f2937" opacity="0">バッファビューは、バッファ(.bin)の番号を指す。ここに実データがある<animate attributeName="opacity" dur="18.5s" repeatCount="indefinite" keyTimes="0.0000;0.6484;0.6486;1.0000;1.0000" values="0;0;1;1;0"/></text>
</svg>

<!-- fig:gltf-chain:end -->

## よくあるミス

??? failure "番号を別の配列の番号と取り違える"
    `nodes[1].mesh = 0` は`meshes[0]`です。`nodes[0]` ではありません。キー名で配列を判断します。

??? failure "`-1`（参照なし）を調べず `model.meshes[-1]` を引く"
    範囲外アクセスです。使う前に `>= 0` を確認します。

??? failure "`JOINTS_0` の値をノード番号として使う"
    `skins[…].joints[値]` を引いた先がノード番号です。

??? failure "`byteStride` を無視して、隙間なしで読む"
    インターリーブのデータは、`byteStride` ごとに次の要素が来ます。

??? failure "accessor の `byteOffset` と bufferView の `byteOffset` の、足し忘れ"
    データの先頭 ＝ buffer の先頭 ＋ bufferView.byteOffset ＋ accessor.byteOffset です。

??? failure "配列の順番を入れ替えて、参照が壊れる"
    番号の参照はすべて、ずれます。入れ替えたら参照している場所もすべて書き換えます（ツールを使う）。

??? failure "1 つのメッシュに複数のプリミティブがあることを忘れる"
    マテリアルごとにプリミティブが分かれます。`primitives[0]` だけを読むと一部が表示されません。

## これだけ覚える

!!! abstract "まとめ"
    - [x] glTF は種類ごとの配列。参照はすべて「配列の番号（0 始まり）」
    - [x] どの配列かはキー名で決まる（`mesh` → `meshes`、`material` → `materials`）。`-1` は参照なし
    - [x] データ本体は buffer → bufferView → accessor の 3 段階。accessor が「どう読むか」
    - [x] ノードは親子の木。メッシュはプリミティブ（マテリアルごと）の集まり
    - [x] マテリアル → texture → image + sampler。ボーンの番号（`JOINTS_0`）は `joints` の位置
    - [x] アニメーションは、channel（どのノード）＋ sampler（時刻と値の accessor）

## 関連ページ

- [tinygltf（glTF の読み込み）](index.md)
- [データの取り出し方](reading.md)
- [ハンドル](../../engine/handle.md)
- [メッシュとテクスチャ](../../3d/mesh-textures.md)
- [スキニングとアニメーション](../../3d/skinning-animation.md)
- [PBR（物理ベースレンダリング）](../../3d/pbr.md)

## 参考資料

- glTF 2.0 Specification（Khronos Group。<https://github.com/KhronosGroup/glTF/tree/main/specification/2.0>）の Accessors・Buffer Views・Vertex Attributes・Nodes and Hierarchy・Transformations・Skins・Animations・Materials（alphaMode と doubleSided）の各節を読み、この章の数字と決まりを突き合わせました。
- 読んでいない範囲: Cameras、Morph Targets の適用の式、Properties Reference、BRDF の付録。このページでは解説していません。
