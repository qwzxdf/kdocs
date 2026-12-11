---
title: Tracy メモリ・コールスタック・サンプリング
tags:
  - 外部ライブラリ
  - プロファイラ
---

# Tracy メモリ・コールスタック・サンプリング

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="ver ver-11">C++11〜</span>
`#include <tracy/Tracy.hpp>`
</div>

ゾーン（`ZoneScoped`）を置くと「どの関数が何 ms かかったか」は分かります。でも困りごとはそれだけでは終わりません。メモリが毎フレーム少しずつ増えている。ゾーンの中で時間を使っているのは、自分のコードなのかその先の別のライブラリなのか。そもそもゾーンを置いていない場所が重い。こうなると時間だけを測る道具では手がかりが足りません。

Tracy は時間のほかに 4 つの情報を同じタイムラインに重ねて見せてくれます。<strong>メモリの確保と解放</strong>、<strong>呼び出し元の経路（コールスタック）</strong>、<strong>一定間隔の観察（サンプリング）</strong>、そして <strong>OS の動き（システムトレース）</strong>です。このページはその 4 つを順に説明します。どれも「ゾーンを置く」だけの計測より多くを教えてくれる代わりにコストや権限の条件があります。条件を知らずに有効にして遅くなったり何も出なかったりするのが、よくある失敗です。

!!! tip "ポイント"
    - メモリは `TracyAlloc(ptr, size)` と `TracyFree(ptr)` を `operator new` と `operator delete` の中に置く。確保と解放が必ず対になっていないと Tracy は接続を切る
    - 独自のアロケーターや GPU のメモリは、名前つき（`TracyAllocN`）で別のプールとして追う
    - コールスタックは末尾に `S` が付いたマクロに深さを渡して取る。深さに比例して遅くなり取れる深さは最大 62 まで
    - サンプリングとシステムトレースは、Windows ではゲーム側を管理者として実行する必要がある。ビューアー側ではない
    - ビルドに PDB（デバッグ情報）が必要。ないと関数名が出ない

このページの内容は Tracy 公式マニュアルの「Memory profiling」「Collecting call stacks」「Automated data collection」の各節に沿っています。マニュアルに書かれていないこと（たとえば CPU の周波数の記録）は、書かれていないと明記します。コードは手元でコンパイルしていません。マクロの引数はマニュアルの記述と v0.15.0 のヘッダー（`Tracy.hpp`）で照らしました。

## メモリの計測 {#memory}

Tracy にメモリの動きを教えると、次のことが分かるようになります。

- メモリ使用量のグラフ（massif のようなもので、画面の上で自由に動かせる）
- プログラムが終わった時点で残っている確保の一覧（リークの候補）
- アドレス空間の地図（メモリ マップ）
- 実行中の好きな時点まで巻き戻したその時点の確保の一覧
- ゾーンごとの確保と解放の回数と量
- どの呼び出し経路がメモリを確保しているかの木

材料は確保のたびに「アドレスと大きさ」、解放のたびに「アドレス」を Tracy に知らせることだけです。

### TracyAlloc と TracyFree {#tracyalloc}

```cpp
TracyAlloc(ptr, size);  // ptr から size バイトを確保した、と記録する
TracyFree(ptr);         // ptr を解放した、と記録する
```

確保したメモリの先頭アドレス `ptr` とその大きさ `size`（バイト）を渡します。解放では `ptr` だけです。ふつうは `operator new` と `operator delete` を置き換えて、その中に書きます。こうすればプログラム全体の `new` と `delete` が、一度に記録されます。

マニュアルの例をそのまま写します。

```cpp
std::mutex memoryLock;

void* operator new(std::size_t count)
{
    std::lock_guard lock(memoryLock);
    auto ptr = malloc(count);
    TracyAlloc(ptr, count);
    return ptr;
}

void operator delete(void* ptr) noexcept
{
    std::lock_guard lock(memoryLock);
    TracyFree(ptr);
    free(ptr);
}
```

`std::mutex` が付いている理由がいちばん大事です。マニュアルは「実際にメモリの操作が起きた順番が、Tracy に知らせた順番と一致しなければならない」と書いています。ロックがないと次のようなことが起きえます。

1. スレッド A が `free(p)` で `p` を返す。
2. すぐにスレッド B が `malloc` を呼んで、同じアドレス `p` をもらう。
3. B が `TracyAlloc(p, ...)` を先に記録して、そのあとで A が `TracyFree(p)` を記録する。

Tracy から見ると「`p` が確保された」あとに「`p` が解放された」ので、B の確保は解放されたことになります。実際は、B が持っているのにです。これでは後で数字が合わなくなります。ロックで「確保して記録する」「記録して解放する」を不可分にします。

ただし、全部のスレッドの確保が 1 本の `std::mutex` を通ります。確保の多いゲームではこれ自体が待ちの原因になりえます（これはマニュアルにない、筆者の注意です）。計測のための仕掛けが測っている対象を遅くしていないかゾーンやロックの表示で確かめてください。

マニュアルの例は最小限です。実際に置き換えるときは次の関数も要ります。

```cpp
// 以下の 3 つは、マニュアルの例にはない。筆者が足した。
void* operator new[](std::size_t count)  { return operator new(count); }
void operator delete[](void* ptr) noexcept { operator delete(ptr); }
void operator delete(void* ptr, std::size_t) noexcept { operator delete(ptr); }  // サイズつき delete
```

`new[]` の既定の実装は標準の定め（`operator new[]` は、既定では `operator new` を呼ぶ）で `operator new` に流れます。配列版を書かなくても動く場合が多いですが、書いておけばどの経路を通るかを自分で決められます。サイズつきの `delete` は C++14 以降の `delete` 式が選ぶことがあります。これを置き換えないと解放の記録が漏れて、「確保だけあって解放がない」ように見えます。さらに、アラインメント指定の `new`（`std::align_val_t` つき）を使う型があれば、その版も同じように置き換えます。この 2 点は一般的な C++ の話で、Tracy のマニュアルには書かれていません。

### 対になっていないと止まる {#pairing}

マニュアルの警告をそのまま重く受け止めてください。<strong>解放の記録には必ず対応する確保の記録が要ります。</strong>この前提が崩れると Tracy は計測のセッションを終了します（ビューアーに、計装の失敗のエラーが出て接続が切れます）。マニュアルが挙げる原因は次の 5 つです。

- `malloc` と `new`、`free` と `delete` の取り違え。片方だけに記録を置くと必ず崩れる
- 同じアドレスを解放の記録を挟まずに 2 回確保したと報告している
- 二重解放
- 外部のライブラリが確保して、自分のコードが解放するメモリ（確保の記録がない）
- メモリを確保しているのに、計測のコードが入っていない場所

実際には、`operator new` を置き換えたのにライブラリが `malloc` で確保して `delete` で消すといった混在で起きます。置き換える範囲を決めたらそのメモリを `malloc` や別の確保関数で返すライブラリが残っていないかを疑ってください。

なお、オンデマンド モード（`TRACY_ON_DEMAND`）ではこの前提が緩みます。確保がビューアーの接続より前に起きている可能性があるためです。接続の前に確保された分の解放が、対になる確保なしで届いても止まりません。逆に、起動直後からの確保を全部見たいときは、オンデマンドにしてはいけません。接続の前の確保が記録に残らないからです。

### 名前つきのプール {#pools}

ゲームのメモリは `malloc` のヒープだけではありません。Vulkan のような API の内部、スクリプト言語のメモリ、自分のアロケーターなど別の置き場所があります。これらを `new` のヒープと混ぜて 1 つのグラフにすると、何が増えているのか分かりません。

そこで、名前つきの版を使います。

```cpp
TracyAllocN(ptr, size, name);  // name のプールに確保を記録する
TracyFreeN(ptr, name);         // name のプールから解放を記録する
```

`name` は文字列リテラルへの<strong>一意なポインター</strong>です。マニュアルの「Unique pointers」の注意が、ここで効きます。同じ文字列でもコンパイラーはファイルごとに別のアドレスにするかもしれません。すると、確保と解放が別のプールとして数えられてしまいます。マニュアルの勧めは 1 つのファイルで名前のポインターを作って、ほかのファイルからはその変数を使うことです。C++17 以降なら `inline constexpr` の配列で、同じことが簡単に書けます（この書き方は、筆者の案です）。

```cpp
// tracy_pools.h  プールの名前を 1 か所に集める。inline 変数なので、どのファイルから見ても住所は 1 つ。
inline constexpr char kFrameArenaPool[] = "FrameArena";
inline constexpr char kEnemyPool[] = "EnemyPool";
```

名前つきの確保はビューアーのメモリ ウィンドウで、プールごとに切り替えて見られます。

### アリーナ アロケーターと TracyMemoryDiscard {#arena}

「フレーム アロケーター」と呼ばれる、ポインターを進めるだけの確保（アリーナ）では、1 つずつの解放ができません。フレームの最後に全部まとめて捨てます。この「まとめて捨てる」には専用のマクロがあります。

```cpp
TracyMemoryDiscard(name);  // name のプールの確保を、すべて解放済みにする
```

これを使うフレーム アロケーターを通して書くと次のようになります。コードは Tracy の記録を足した最小の例です（コンパイルしていません）。

```cpp
#include <cstddef>
#include <cstdint>
#include <memory>

#include <tracy/Tracy.hpp>
#include "tracy_pools.h"

// 1 フレームの間だけ生きるメモリを、ポインターを進めて配る。
class FrameArena {
 public:
  explicit FrameArena(std::size_t capacity)
      : buffer_(std::make_unique<std::byte[]>(capacity)), capacity_(capacity) {}

  void* Allocate(std::size_t size, std::size_t align) {
    std::size_t aligned = (offset_ + align - 1) & ~(align - 1);  // align は 2 のべき乗
    if (aligned + size > capacity_) {
      return nullptr;  // 足りない。呼ぶ側が決める
    }
    void* ptr = buffer_.get() + aligned;
    offset_ = aligned + size;
    TracyAllocN(ptr, size, kFrameArenaPool);  // このプールに「確保」を記録する
    return ptr;
  }

  // フレームの最後に 1 回だけ呼ぶ。個別の Free はない。
  void Reset() {
    offset_ = 0;
    TracyMemoryDiscard(kFrameArenaPool);  // まとめて解放したことを記録する
  }

 private:
  std::unique_ptr<std::byte[]> buffer_;  // 実体の確保は、プールとは別（new の記録に入る）
  std::size_t capacity_;
  std::size_t offset_ = 0;
};
```

`buffer_` の実体は `new` で一度だけ確保されます。これは先ほどの `operator new` の置き換えで、既定のプールに記録されます。一方、`Allocate` が配る小さな領域は `kFrameArenaPool` に記録されます。2 つのプールを別々に見られるので、「バッファーの総量」と「実際に使った量」を分けて確かめられます。

### 独自アロケーターに入れる位置 {#custom}

独自のアロケーターを使うゲームでは記録を置く位置が大事です。

- 内部で `operator new` や `malloc` から大きなブロックを取ってくる設計なら置き換えた `new` は大きなブロックだけを記録します。個々のオブジェクトの確保は見えません。
- 個々の確保を見たいならアロケーターの `Allocate` と `Free` に `TracyAllocN` と `TracyFreeN` を書きます。名前つきなら `new` のヒープの記録とは別のプールになります。

注意点は同じアドレスを 2 つの経路で記録しないことです。たとえば、プール アロケーターが返したポインターが、`operator new` から来たものと同じ領域の中にある場合を考えます。両方で同じアドレスに `TracyAlloc` を打つと「同じアドレスを解放なしで 2 回確保した」ことになり、先ほどの失敗に当たります。名前つきのプールで分けるか外側（`new`）の記録を外します。

```cpp
// 固定サイズのブロックを配る、簡単なプール。スロットごとの確保と解放を、名前つきのプールで記録する。
template <typename T, std::size_t kCount>
class ObjectPool {
 public:
  ObjectPool() {
    for (std::size_t i = 0; i < kCount; ++i) {
      slots_[i].next = (i + 1 < kCount) ? &slots_[i + 1] : nullptr;
    }
    free_ = &slots_[0];
  }

  T* Allocate() {
    if (free_ == nullptr) return nullptr;
    Slot* slot = free_;
    free_ = slot->next;
    TracyAllocN(slot, sizeof(T), kEnemyPool);  // スロットのアドレスを、そのまま記録する
    return reinterpret_cast<T*>(slot);
  }

  void Free(T* obj) {
    Slot* slot = reinterpret_cast<Slot*>(obj);
    TracyFreeN(slot, kEnemyPool);  // 解放の記録を先に。リストに戻してから記録すると、順序がずれる
    slot->next = free_;
    free_ = slot;
  }

 private:
  union Slot {
    Slot* next;
    alignas(T) std::byte storage[sizeof(T)];
  };
  Slot slots_[kCount];
  Slot* free_ = nullptr;
};
```

`Free` で記録を先にしているのは、`new` の置き換えと同じ理屈です。リストに戻したあとは別のスレッドが同じスロットを取りうるからです（このクラス自体はスレッド セーフではないので、複数スレッドから使うときはロックを足してください）。

### アドレスが安定しないメモリ {#unstable}

マニュアルは渡すポインターが実際のメモリの並びを反映しなくてもよいと述べています。GPU のメモリのように確保のときと解放のときでマップされるアドレスが違うもの、デフラグでポインターが動くものは、アドレスの代わりに <strong>一意な数値の ID</strong>を渡せます。ただし、このときは一部の機能が使えなくなります。たとえば、メモリ マップは意味をなさなくなります。

### ビューアーでの見方 {#memory-viewer}

メモリを記録するとタイムラインに「Memory usage」のグラフ（プロット）が自動で出ます。確保の点に重ねたカーソルでその確保が生きていた長さが帯で見えます。クリックすると確保の情報ウィンドウが開きます。

<svg class="fig flow" viewBox="0 0 720 300" role="img" aria-label="確保と解放の線。解放されない確保が最後まで伸びる"><defs><marker id="tmA" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">確保と解放は「線」になる</text><text x="14" y="58" text-anchor="start" style="font-size:12px;font-weight:400">時間</text><line x1="120" y1="62" x2="690" y2="62" stroke="currentColor" stroke-width="1.8" marker-end="url(#tmA)"/><text x="14" y="92" text-anchor="start" style="font-size:11px;font-weight:400">0x1000  64 B</text><rect x="150" y="78" width="110" height="20" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><line x1="150" y1="78" x2="150" y2="98" stroke="#4c8bf5" stroke-width="3" opacity="1"/><text x="14" y="120" text-anchor="start" style="font-size:11px;font-weight:400">0x2000  4 KB</text><rect x="190" y="106" width="280" height="20" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><line x1="190" y1="106" x2="190" y2="126" stroke="#4c8bf5" stroke-width="3" opacity="1"/><text x="14" y="148" text-anchor="start" style="font-size:11px;font-weight:400">0x3000  256 B</text><rect x="300" y="134" width="80" height="20" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><line x1="300" y1="134" x2="300" y2="154" stroke="#4c8bf5" stroke-width="3" opacity="1"/><text x="14" y="176" text-anchor="start" style="font-size:11px;font-weight:400">0x4000  1 KB</text><rect x="340" y="162" width="350" height="20" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><text x="515.0" y="172.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:400">まだ解放されていない</text><line x1="340" y1="162" x2="340" y2="182" stroke="#4c8bf5" stroke-width="3" opacity="1"/><text x="14" y="204" text-anchor="start" style="font-size:11px;font-weight:400">0x5000  64 B</text><rect x="520" y="190" width="80" height="20" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><line x1="520" y1="190" x2="520" y2="210" stroke="#4c8bf5" stroke-width="3" opacity="1"/><text x="120" y="232" text-anchor="start" style="font-size:11px;font-weight:400">左端 = TracyAlloc</text><text x="400" y="232" text-anchor="middle" style="font-size:11px;font-weight:400">右端 = TracyFree</text><text x="690" y="232" text-anchor="end" style="font-size:11px;font-weight:400">緑 = 終了まで残った（リークの候補）</text><text x="14" y="262" text-anchor="start" style="font-size:11px;font-weight:400">メモリ使用量</text><polyline points="120,285 150,278 190,262 260,270 300,258 340,248 380,258 470,270 520,262 600,270 690,262" fill="none" stroke="#e5aa28" stroke-width="2"/><text x="404" y="296" text-anchor="middle" style="font-size:11px;font-weight:400">確保で上がり、解放で下がる。右端で下がりきらない分が残りの確保</text></svg>

メイン メニューの「Memory」で、メモリ ウィンドウが開きます。複数のプールを記録しているときは先頭の選択ボックスで見るプールを切り替えます。上段には確保の総数、生きている確保の数、現在の使用量、アドレス空間の幅（観測した最大と最小のアドレスの差）が出ます。ウィンドウは次の窓に分かれています。

- <strong>Allocations</strong>: アドレスを指定して、そのアドレスがプログラムの全期間にどう使われたかを探す
- <strong>Active allocations</strong>: 今も生きている確保の一覧と、合計の使用量。プログラムが終わったあとならそのままリークの一覧になる
- <strong>Memory map</strong>: アドレス空間の絵。生きている確保は緑、解放済みは赤。色が鮮やかなほど最近に動いた場所
- <strong>Bottom-up call stack tree</strong> と <strong>Top-down call stack tree</strong>: どの呼び出し経路がメモリを確保したか。確保の記録にコールスタックを付けたときだけ使える

一覧の列には確保したスレッド、確保したゾーン（`zone alloc`）、解放したゾーン（`zone free`）が出ます。「どのゾーンの中で確保したか」を見られるのが、`ZoneScoped` を置いてあるときの利点です。解放が済んでいない確保は期間の欄が緑で表示されます。

メモリ ウィンドウは普段は「今」の状態を表示します。「Limits」を有効にして時間の範囲を指定すれば、その範囲だけのメモリの動きが見えます。たとえば、「ステージの読み込みが終わった直後」と「ステージを抜けたあと」の 2 点を選んで差を見る、といった使い方ができます。

### リークの見つけ方 {#leak}

流れは次の通りです。

1. `TracyAlloc` と `TracyFree` を `new` と `delete`（必要なら独自アロケーターも）に入れて、ゲームを実行する。
2. 調べたい動作（ステージを始めて、終わってタイトルに戻る）を 1 周する。
3. 終了した状態でビューアーの Memory を開いて、<strong>Active allocations</strong> を見る。
4. 残っている確保のうちサイズの大きいものや数の多いものを「zone alloc」の列で確かめる。
5. もっと詳しく知りたいときは `TracyAllocS(ptr, size, depth)` と `TracyFreeS(ptr, depth)` にして、コールスタックを付けてもう一度やる。Bottom-up のツリーで、確保元の関数が出る。

ステップ 1 をコールスタックつきの版で書くと次のようになります。

```cpp
void* operator new(std::size_t count)
{
    std::lock_guard lock(memoryLock);
    void* ptr = malloc(count);
    if (ptr == nullptr) throw std::bad_alloc();  // 足した。マニュアルの例にはない
    TracyAllocS(ptr, count, 12);  // 深さ 12 のコールスタックを付けて記録する。12 は一例
    return ptr;
}

void operator delete(void* ptr) noexcept
{
    std::lock_guard lock(memoryLock);
    TracyFreeS(ptr, 12);  // 確保と同じ深さにそろえる必要があるかは、マニュアルに書かれていない。そろえておく
    free(ptr);
}
```

「終了後に残っている」確保が、すべてリークとは限りません。シングルトンやプログラムの終了まで生きるキャッシュも残ります。`Active allocations` は候補の一覧で判断は人間がします。見分けるには「ステージを 1 周するたびに数が増えるか」を 2 周、3 周と比べるのが確実です。1 周目で増えて 2 周目で増えない確保は、キャッシュです。

オンデマンド モード（`TRACY_ON_DEMAND`）のままだと接続前の確保が見えないので、リークの調査ではオンデマンドを切ります。この場合、接続までイベントがメモリにため込まれます（マニュアルは、数ギガバイトに達しうると警告しています）。

## コールスタック {#callstack}

ゾーンにそのゾーンに「誰から呼ばれたか」の経路を付けられます。ゾーン、メッセージ、メモリの確保に付けられあとでビューアーのウィンドウで読めます。

### 末尾が S のマクロ {#s-macros}

名前の末尾に `S` が付いたマクロが、コールスタックを取る版です。追加の引数で深さを渡します。

```cpp
ZoneScopedS(depth);              // ゾーン
ZoneScopedNS("名前", depth);     // 名前つき
TracyMessageS(text, size, depth);
TracyAllocS(ptr, size, depth);
TracyFreeS(ptr, depth);
```

マニュアルが挙げる対象は `ZoneScopedS`、`ZoneScopedNS`、`ZoneScopedCS`、`ZoneScopedNCS`、`TracyAllocS`、`TracyFreeS`、`TracyMessageS`、`TracyMessageLS`、`TracyMessageCS`、`TracyMessageLCS`、`TracyGpuZoneS`、`TracyGpuZoneCS`、`TracyVkZoneS`、`TracyVkZoneCS`、そして名前つきや一時的な（transient）変種です。

非 `S` のマクロにも一括で深さを与える方法があります。`TRACY_CALLSTACK` を取りたい深さの数値に定義します（たとえば `TRACY_CALLSTACK=8`）。この設定は明示的に `S` を書いたマクロには効きません。

```cpp
void LoadLevel(const char* path)
{
    ZoneScopedNS("LoadLevel", 10);  // 深さ 10。この関数を誰が呼んだかが、あとで見られる
    // ...
}

void Log(const char* msg)
{
    TracyMessageS(msg, std::strlen(msg), 8);  // メッセージにも、出した場所の経路を付ける。size は終端を含まない
}
```

### 深さとコスト {#callstack-cost}

マニュアルはコールスタックの取得は「比較的遅い処理」だとはっきり書いています。深さが増えると時間が直線的に増えます。

<svg class="fig flow" viewBox="0 0 720 270" role="img" aria-label="コールスタックの深さと 1 回の取得時間（x64、資料の表）"><defs><marker id="tcB" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">深さに比例して、取得に時間がかかる</text><line x1="70" y1="220" x2="690" y2="220" stroke="currentColor" stroke-width="1" opacity="1"/><line x1="70" y1="50" x2="70" y2="220" stroke="currentColor" stroke-width="1" opacity="1"/><rect x="100" y="208.1" width="60" height="11.9" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="130" y="202.1" text-anchor="middle" style="font-size:12px;font-weight:600">98 ns</text><text x="130" y="238" text-anchor="middle" style="font-size:12px;font-weight:400">深さ 1</text><rect x="196" y="194.9857142857143" width="60" height="25.014285714285712" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="226" y="188.9857142857143" text-anchor="middle" style="font-size:12px;font-weight:600">206 ns</text><text x="226" y="238" text-anchor="middle" style="font-size:12px;font-weight:400">深さ 5</text><rect x="292" y="182.84285714285716" width="60" height="37.15714285714286" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="322" y="176.84285714285716" text-anchor="middle" style="font-size:12px;font-weight:600">306 ns</text><text x="322" y="238" text-anchor="middle" style="font-size:12px;font-weight:400">深さ 10</text><rect x="388" y="155.52142857142857" width="60" height="64.47857142857143" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="418" y="149.52142857142857" text-anchor="middle" style="font-size:12px;font-weight:600">531 ns</text><text x="418" y="238" text-anchor="middle" style="font-size:12px;font-weight:400">深さ 20</text><rect x="484" y="104.64285714285714" width="60" height="115.35714285714286" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="514" y="98.64285714285714" text-anchor="middle" style="font-size:12px;font-weight:600">950 ns</text><text x="514" y="238" text-anchor="middle" style="font-size:12px;font-weight:400">深さ 40</text><rect x="580" y="53.64285714285714" width="60" height="166.35714285714286" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="610" y="47.64285714285714" text-anchor="middle" style="font-size:12px;font-weight:600">1.37 µs</text><text x="610" y="238" text-anchor="middle" style="font-size:12px;font-weight:400">深さ 60</text><text x="14" y="262" text-anchor="start" style="font-size:12px;font-weight:400">1 秒に 1 万回取ると、深さ 60 で 13.7 ms（1370 ns × 10000）。深さ 10 なら 3.06 ms。</text></svg>

x64（i7 8700K）の中央値は、深さ 1 で 98 ns、5 で 206 ns、10 で 306 ns、20 で 531 ns、60 で 1.37 µs でした。ARM 系は桁が違います。深さ 1 で 6.62 µs（ARM、Banana Pi）や 6.63 µs（ARM64、ODROID-C2）、深さ 60 で 92.75 µs や 106.59 µs です。PC のゲームなら x64 の数字が目安になります。ただし、これは 1 回のコストです。1 フレームに 1 万回取るなら深さ 10 で、約 3 ms（306 ns × 10000 = 3.06 ms）。60 FPS の予算（16.6 ms）の 2 割弱です。

使い分けは次のようになります。

- 毎フレーム何千回も通るゾーンには、付けない
- 1 回しか通らない読み込みや「たまにしか呼ばれない重い関数」には、深い目に付ける
- メモリの確保にコールスタックを付けるのは、リーク探しのときだけにする。確保は数が多いので

取得できる深さの上限は 62 です。OS 側の制限だとマニュアルは書いています。また、Tracy はパススルーのラッパー関数など「面白くない」関数を自動で省きます。

### コールスタックの読み方 {#readingcallstacks}

マニュアルはコールスタックの読み方にもう 1 つ注意を添えています。コールスタックは「関数が呼ばれた経路」ではなく、<strong>「関数が戻る先」の並び</strong>です。たとえば、次のコードがあります。

```cpp
int main()
{
    auto app = std::make_unique<Application>();
    app->Run();
    app.reset();
}
```

`Application::Run` の中で取ったコールスタックが、次のようになることがあります。

```text
0. …
1. …
2. Application::Run
3. std::unique_ptr<Application>::reset
4. main
```

`reset` が `Run` を呼んだように見えますが、そうではありません。最適化の結果、`Run` が `main` ではなく `reset` に直接戻る（末尾呼び出し）ようになっただけです。戻る先の並びを見ているのだと思い出せば、説明がつきます。また、リンカーが同じ中身の 2 つの関数を 1 つにまとめることもあり（たとえば、メモリをゼロで埋めるだけのコンストラクター）、そのときはどちらの関数か区別がつきません。コールスタックが変だと思ったらまずこの 2 つを疑ってください。

### デバッグ情報（PDB）と Windows の設定 {#symbols}

関数名や行番号を出すには計測するアプリにデバッグ情報が要ります。Visual Studio（MSVC）では、プロジェクトのプロパティの「リンカー」→「デバッグ」→「デバッグ情報の生成」を有効にします（マニュアルは「Generate Debug Information」と書いています）。これで PDB ファイルができます。Release 構成でも PDB を作れます。

外部ライブラリのシンボルもサンプリングでは重要になります。Visual Studio の「ツール」→「オプション」→「デバッグ」→「シンボル」で、シンボル ファイルの場所（シンボル サーバー）を設定します。ただし、追加のシンボルはアプリの起動時間を大きく伸ばすことがあります。vcpkg で入れたライブラリは Release でも PDB を持つことが多く、ソースがローカルにあるので Tracy で、ライブラリのソース表示も可能になります（マニュアルの記述）。

#### dbghelp を自分でも使うとき {#dbghelp}

Tracy は Windows で `dbghelp.dll` を使ってシンボルを解決します。dbghelp の関数はスレッド セーフではないので、ゲームが同じ `Sym*` 関数群を呼んでいると、衝突します。その場合、`TRACY_DBGHELP_LOCK` をロック関数の接頭辞にして定義します。たとえば、`TRACY_DBGHELP_LOCK=DbgHelp` です。そして、C のリンケージで `DbgHelpInit`、`DbgHelpLock`、`DbgHelpUnlock` の 3 つを用意します。マニュアルの例は次の通りです。

```cpp
extern "C"
{
static HANDLE dbgHelpLock;

void DbgHelpInit() { dbgHelpLock = CreateMutex(nullptr, FALSE, nullptr); }
void DbgHelpLock() { WaitForSingleObject(dbgHelpLock, INFINITE); }
void DbgHelpUnlock() { ReleaseMutex(dbgHelpLock); }
}
```

ゲーム側で dbghelp を触るコードも同じロックで守ります。後始末の関数はありません。

#### 起動が遅い・ビューアーが固まったように見えるとき {#symbols-slow}

Tracy は初期化のときにドライバーとプロセスのモジュールのシンボルを先に読み込もうとします。PDB が大量にあると遅くなります。環境変数 `TRACY_NO_DBGHELP_INIT_LOAD` を `1` にすると、先読みをやめて必要になったときに読み込みます。

また、Windows のインライン フレームの解決は、通常の解決より桁違いに遅いことがあります。ビューアーが止まったように見え問い合わせの待ち行列（バックログ）が数十万件になって、少しずつ減っていくという状態です。速度を優先するなら `TRACY_NO_CALLSTACK_INLINES` を定義します。インライン関数の行は出なくなります。

#### オフラインでシンボルを解決する {#offline}

既定ではゲームの中の別スレッドが、実行中にシンボルを解決します。これは追加のメモリ確保を伴い問い合わせが多いとゲームの速度に響きます。別の方法として環境変数 `TRACY_SYMBOL_OFFLINE_RESOLVE` を `1` にすると、ゲームはライブラリのパスとオフセットだけを記録します。トレースには `[unresolved]` と出ます。あとから `update` ツールで解決します。

```powershell
$env:TRACY_SYMBOL_OFFLINE_RESOLVE = "1"   # ゲームを起動する前に設定する
# ... 計測してトレースを保存したあと
tracy-update -r input.tracy output.tracy   # -r でオフライン解決。名前は、ビルドしたものに合わせる
```

マニュアルによれば既定の解決は記録したパスと同じ場所のライブラリを使います（同じマシンか、同じ構成のマシン）。別の場所のシンボルを使うには `-p` でパスの置き換え別の解決ツールには `-a`、そのツールへの追加の引数には `-A` を使います。`-p` と `-A` の引数の書き式はマニュアルから確かめていないので、ここでは書きません。なお、`update` はパスが合えばバージョンを確かめずにシンボル ファイルを使います。コードと合わないシンボルを渡すと間違った結果が出ます。また、オフラインで解決したあともシンボルの統計は更新されず未解決として数えられたままです。

### 実行コードの取得 {#code-transfer}

コールスタックを取るとゲームの実行コードの一部を Tracy が、ビューアーへ送ります（逆アセンブルの表示のため）。送られるのは 128 KB 以下の関数で、シンボル情報があるものに限ります。最初のうちは新しいコードが次々に見つかるので、リアルタイムの取得が少し遅くなります。

公開できないコードを扱うときは注意してください。トレースの中にコードが入るからです。`TRACY_NO_CODE_TRANSFER` を定義すれば送りません。保存済みのトレースからは `update` の `-s` で、記号（`C`: シンボルのコード、`S`: ソース ファイルのキャッシュ）を指定して取り除けます。

### 無効にする {#callstack-off}

コールスタックを使わなくても、Tracy はその準備をします。これが邪魔なときは `TRACY_NO_CALLSTACK` を定義します。一部のプラットフォームでは `TRACY_LIBUNWIND_BACKTRACE` で libunwind に切り替えて、速くなることもあります。Windows のゲームでは使いません。

## サンプリング {#sampling}

ゾーンは置いたところしか測れません。システム ライブラリの中や OS のカーネルの中には、置けません。置き忘れた場所はタイムラインの空白になって、手がかりがありません。

<svg class="fig flow" viewBox="0 0 720 300" role="img" aria-label="計測の区間（ゾーン）とサンプルの違い"><defs><marker id="tcC" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">ゾーンは「全部」、サンプルは「ところどころ」</text><text x="14" y="56" text-anchor="start" style="font-size:12px;font-weight:400">時間</text><line x1="100" y1="52" x2="700" y2="52" stroke="currentColor" stroke-width="1.8" marker-end="url(#tcC)"/><text x="14" y="92" text-anchor="start" style="font-size:12px;font-weight:600">手で置いたゾーン</text><rect x="100" y="74" width="600" height="30" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="400.0" y="89.0" text-anchor="middle" dominant-baseline="central" style="font-size:12px;font-weight:600">Update</text><rect x="100" y="108" width="250" height="28" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="225.0" y="122.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">AI</text><rect x="354" y="108" width="200" height="28" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="454.0" y="122.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Physics</text><text x="560" y="128" text-anchor="start" style="font-size:11px;font-weight:400">← 置いていない部分は空白</text><text x="14" y="182" text-anchor="start" style="font-size:12px;font-weight:600">サンプル（一定間隔）</text><line x1="110" y1="166" x2="110" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="110" cy="178" r="4" fill="#4c8bf5"/><line x1="140" y1="166" x2="140" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="140" cy="178" r="4" fill="#3caa64"/><line x1="170" y1="166" x2="170" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="170" cy="178" r="4" fill="#3caa64"/><line x1="200" y1="166" x2="200" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="200" cy="178" r="4" fill="#3caa64"/><line x1="230" y1="166" x2="230" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="230" cy="178" r="4" fill="#3caa64"/><line x1="260" y1="166" x2="260" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="260" cy="178" r="4" fill="#4c8bf5"/><line x1="290" y1="166" x2="290" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="290" cy="178" r="4" fill="#3caa64"/><line x1="320" y1="166" x2="320" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="320" cy="178" r="4" fill="#3caa64"/><line x1="350" y1="166" x2="350" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="350" cy="178" r="4" fill="#3caa64"/><line x1="380" y1="166" x2="380" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="380" cy="178" r="4" fill="#3caa64"/><line x1="410" y1="166" x2="410" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="410" cy="178" r="4" fill="#4c8bf5"/><line x1="440" y1="166" x2="440" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="440" cy="178" r="4" fill="#3caa64"/><line x1="470" y1="166" x2="470" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="470" cy="178" r="4" fill="#3caa64"/><line x1="500" y1="166" x2="500" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="500" cy="178" r="4" fill="#3caa64"/><line x1="530" y1="166" x2="530" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="530" cy="178" r="4" fill="#3caa64"/><line x1="560" y1="166" x2="560" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="560" cy="178" r="4" fill="#4c8bf5"/><line x1="590" y1="166" x2="590" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="590" cy="178" r="4" fill="#3caa64"/><line x1="620" y1="166" x2="620" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="620" cy="178" r="4" fill="#3caa64"/><line x1="650" y1="166" x2="650" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="650" cy="178" r="4" fill="#3caa64"/><line x1="680" y1="166" x2="680" y2="190" stroke="#94a3b8" stroke-width="1" stroke-dasharray="4 3" opacity="1"/><circle cx="680" cy="178" r="4" fill="#3caa64"/><text x="14" y="232" text-anchor="start" style="font-size:12px;font-weight:600">ゴースト ゾーン</text><rect x="100" y="214" width="150" height="26" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="175.0" y="227.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:400">MoveEntity()</text><rect x="250" y="214" width="150" height="26" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="325.0" y="227.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:400">BuildGrid()</text><rect x="400" y="214" width="120" height="26" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="460.0" y="227.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:400">memcpy</text><rect x="520" y="214" width="180" height="26" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="610.0" y="227.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:400">ResolvePairs()</text><text x="14" y="280" text-anchor="start" style="font-size:11px;font-weight:400">8 kHz なら点の間隔は 125 µs。ゴースト ゾーンの長さは「次のサンプルまで」であって、本当の実行時間ではない。</text></svg>

サンプリングはこれを補います。Tracy が一定間隔でスレッドの状態をのぞいて、その瞬間のコールスタックを記録します。ゾーンほどの精度はありませんが、「次にどこへ手を入れるか」の手がかりになります。

### 周波数と設定 {#sampling-hz}

既定の周波数は Windows で 8 kHz です。これが上限です。Linux と Android では、10 kHz です。8 kHz ならサンプルの間隔は 1/8000 秒 = 125 µs です。周波数は `TRACY_SAMPLING_HZ`（単位は Hz）で変えられます。

- `TRACY_NO_SAMPLING`: サンプリングを無効にする
- `TRACY_SAMPLING_PROFILER_MANUAL_START`: `TracyClient.cpp` をコンパイルするときに定義する。サンプリングをアプリの始まりから終わりまででなく、自分で始めて終われる

```cpp
// TRACY_SAMPLING_PROFILER_MANUAL_START を定義して TracyClient.cpp をビルドしたとき。
tracy::BeginSamplingProfiling();  // ここからサンプリングを始める（読み込みの間は取らない、など）
RunBattleScene();
tracy::EndSamplingProfiling();    // ここで終える
```

C のインターフェースは `TracyCBeginSamplingProfiling()` と `TracyCEndSamplingProfiling()` です。

### 権限 {#sampling-privilege}

マニュアルは「この機能は Windows では権限の昇格が必要」で、Linux では不要と書いています。Linux では root で実行すると、カーネルのスタックも取れます。Windows のゲーム開発では「ゲームを管理者として起動する」のが条件です。Visual Studio を管理者として起動すると、そこから起動するゲームも管理者権限を引き継ぎます（マニュアルの脚注）。

<svg class="fig flow" viewBox="0 0 720 220" role="img" aria-label="管理者権限を持たせる相手は、計測される側のゲーム"><defs><marker id="tcD" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">管理者権限が要るのは、ゲーム側</text><rect x="30" y="60" width="270" height="90" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><text x="165.0" y="97.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">計測される側（ゲーム）</text><text x="165.0" y="113.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">Tracy のクライアント組み込み済み</text><rect x="420" y="60" width="270" height="90" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="555.0" y="97.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">ビューアー</text><text x="555.0" y="113.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">tracy-profiler</text><line x1="300" y1="105" x2="420" y2="105" stroke="currentColor" stroke-width="1.8" marker-end="url(#tcD)"/><text x="360" y="96" text-anchor="middle" style="font-size:11px;font-weight:400">ネットワーク</text><text x="165" y="176" text-anchor="middle" style="font-size:12px;font-weight:600">管理者として実行する（OS の内部情報を読むため）</text><text x="555" y="176" text-anchor="middle" style="font-size:12px;font-weight:400">通常の権限でよい</text><text x="360" y="208" text-anchor="middle" style="font-size:11px;font-weight:400">ビューアーは別のマシンかもしれない。そこでは、ゲームの OS の内部情報は読めない。</text></svg>

権限を渡す相手は <strong>計測されるアプリ</strong>です。ビューアーではありません。マニュアルは「ビューアーは別のマシンで動いているかもしれずそこではカーネルのデータは読めない」と説明しています。

### ゴースト ゾーンの見方 {#ghost}

サンプリングのデータはビューアーで、2 つに現れます。1 つはスレッド名の下に並ぶ点です（緑はアプリ、青は外部ライブラリ、赤はカーネルのサンプル）。もう 1 つは <strong>ゴースト ゾーン</strong>です。ゾーンを 1 つも置いていないスレッドには、自動で出ます。スレッド名の横のゴーストのアイコンで、手で置いたゾーンとの表示を切り替えられます。

ゴースト ゾーンはサンプルから作った推定の区間です。マニュアルは見るときの落とし穴を 2 つ挙げています。

1 つ目は時間の精度です。8 kHz のサンプリングで、ある小さな関数が 125 µs のゴースト ゾーンに見えたとしても、それは「2 つのサンプルの間の時間」で、本当の実行時間ではありません。2 回以上の別々の呼び出しが、1 つのゴースト ゾーンにまとまることもあります。

2 つ目は並びの順序です。「期待した順序ではない」とマニュアルは強調しています。前節の「戻る先の並び」の話です。

### 統計での見方 {#sampling-stats}

「Statistics」ウィンドウは、サンプルがあるとき計装（Instrumentation）とサンプリング（Sampling）の 2 つのモードを切り替えられます。サンプリングのモードでは関数ごとのサンプルの数が出ます。時間は「サンプルの数 × サンプルの平均間隔」で見積もった値です。正確な時間ではありません。この見方は[ビューアー](viewer.md)のページでも扱います。

サンプルがシステム ライブラリや別のスレッドのどこに多いかは、ビューアーのフレーム グラフ（Flame）でも見られます。

### 待ちのスタック {#wait-stacks}

サンプリングはコンテキスト スイッチ（スレッドが止まったり再開したりした瞬間）のコールスタックも取ります。これは「待ちのスタック（wait stacks）」と呼ばれスレッドが止まったときに、アプリが何をしていたかを教えてくれます。マニュアルは待ちを 3 つに分けています。

1. たまたま起きたプリエンプションによる切り替え。普通のことで、意味はない
2. 想定している待ち。スリープ、ロックの待ち I/O など。数を調べると問題が見つかることもある（ただし、「たぶん見つからない」とマニュアルは書いている）
3. 想定していない待ち。すぐ直すべきもの。たとえば、アンチウイルス ソフトがファイルを読むたびに割り込む

待ちのスタックはサンプリングの統計には含まれません（切り替えの瞬間に取られ、時間の偏りがあるため）。タイムラインと専用のウィンドウにだけ出ます。多くのスレッドがある環境ではカーネルがスタックをたどる分のオーバーヘッドが、無視できない場合があります。`TRACY_NO_WAIT_STACKS` で待ちのスタックだけを止められます（切り替えの記録は残ります）。

### ハードウェア サンプリング {#hardware-sampling}

CPU のカウンター（IPC、分岐予測の失敗率、キャッシュ ミス率）を使うサンプリングもあります。ただし、マニュアルによれば現時点で使えるのは Linux（と Windows 上の WSL2）だけで、Windows のネイティブ アプリでは使えません。このサイトの主な読者（Windows のゲーム）には、直接は関係しません。必要になったらマニュアルの「Hardware sampling」を読んでください。

## システムトレース {#system}

Tracy はユーザーが何も設定しなくても、OS からシステムの情報を自動で集めます。使える機能はプラットフォームで違います（マニュアルの機能表で、Windows は CPU 使用率、コンテキスト スイッチ、待ちのスタック、CPU トポロジー、サンプリング、V-Sync が「あり」です）。

### 権限の昇格 {#privilege}

一部の情報はカーネルから取るので、通常の権限では取れません。管理者として実行します（Windows は、「管理者として実行」）。意図的に止めたいときは `TRACY_NO_SYSTEM_TRACING` を定義します。実行時に止めるなら環境変数 `TRACY_NO_SYSTEM_TRACING` を `1` にします。

権限は先ほどの図の通りゲーム側に与えます。起動のたびに管理者の確認が出て面倒なら Visual Studio を管理者として起動すると、デバッグなしの実行（`Ctrl + F5`）で起動するゲームにも引き継がれます。

### CPU 使用率 {#cpu-usage}

システム全体の CPU 使用率が、100 ms に 1 回の間隔で、プロットとして出ます。ゲームだけでなく PC 全体の使用率です。ゲームが重いフレームに別のアプリが CPU を使っていなかったか確かめられます。

### コンテキスト スイッチ {#context-switch}

スレッドは OS のスケジューラーによって、止められたり再開されたりします。あるゾーンの時間が長かったときそれが自分のコードの遅さか OS に止められていたせいかは、時間だけでは分かりません。Tracy はコンテキスト スイッチを記録して、ゾーンの間にスレッドが「実行中」だったか「待ち」だったかを見せます。無効にするには `TRACY_NO_CONTEXT_SWITCH` を定義します。この機能も権限の昇格が要ります。

ビューアーではスレッドの下の太い線で見えます。緑は実行中、赤はスケジューラーの再開待ち青は別の CPU コアへ移りながらの待ち（キャッシュの冷えに注意）、銅色は再開の直前（実行待ちのキューに入った状態）です。

### CPU トポロジー {#topology}

Tracy は CPU の構成（パッケージ、ダイ、コア、論理 CPU）も取ってコンテキスト スイッチの情報と合わせて見せます。同じコアで走る 2 つのスレッドは実行ユニットとキャッシュを奪い合います。スレッドが別のコアに移ると L1 と L2 のキャッシュが無効になり別のパッケージに移ると、L3 も無効になります。マニュアルはこの文脈で「コア」という語を物理コアでなく「論理 CPU」の意味で使っています。

### V-Sync {#vsync}

Windows と Linux では、ハードウェアの V-Sync のイベントも自動で取れます（権限の昇格が必要な場合があります）。ビューアーには「[x] Vsync」という名前のフレーム群として出ます。デスクトップ コンポジションやコマンド キューのバッファリングのせいで、アプリが見ている V-Sync とは、ずれることがあります。止めるには `TRACY_NO_VSYNC_CAPTURE` を定義します。

### CPU の周波数について {#frequency}

「CPU の周波数」をタイムラインに出す機能は、マニュアルの「Automated data collection」の節には、書かれていませんでした。このページでは取り上げません。周波数そのものはターボブーストや省電力（コアの周波数が上がるのに時間がかかる）で、測る時間を大きく動かします。マニュアルは「環境を整える」節で、それらを切ってから測るよう勧めています。これは次の「計測環境」の節で、短く触れます。

### 計測環境 {#environment}

マニュアルの「Check your environment」から、ゲームの計測に関係するものだけを拾います。

- 計測の前にブラウザー、音楽プレーヤー、ゲーム ランチャーなどを閉じる。コンテキスト スイッチの記録を見れば、他のプログラムの割り込みが分かる
- デバッガーを付けて実行しない。Visual Studio では F5（デバッグ開始）ではなく、`Ctrl + F5`（デバッグなしで開始）で実行する
- ターボ モードは周波数が、使うコアの数や熱で変わるので、結果がばらつく。可能なら切る。同じ処理が 4 通りの速さで測れた例をマニュアルが挙げている
- 省電力はコアが低い周波数から上がるのに時間がかかる。GPU の完了待ちが長いフレームでは、CPU の周波数が最大まで上がらず測定が遅めに出る
- ハイパースレッディングは同じコアの別の論理 CPU に他の処理が来て、測定を乱す。実機の構成に合わせて判断する

## よくあるミス {#mistakes}

??? failure "計測を始めたら、すぐにビューアーから切断された"
    `TracyFree` に対応する `TracyAlloc` がない場合に起きます。`malloc` と `delete` の混在、同じアドレスの二重の確保、二重解放、外部ライブラリが確保したメモリを自分が解放している、などが原因です。置き換えた `new` と `delete` の範囲を見直してください。起動の直後から確保を見たいときはオンデマンドにしないでください。

??? failure "メモリのグラフが、解放されないまま増え続けて見える"
    サイズつきの `delete` やアラインメント指定の `delete` を置き換えていないと、解放の記録が抜けます。実際には解放されているのに残っているように見えます。`operator delete` の全種類を置き換えているか確認します。

??? failure "関数名が、アドレスの数字（0x7ff…）でしか出ない"
    デバッグ情報（PDB）が、見つからないか出力されていません。リンカーの「デバッグ情報の生成」を有効にして、PDB が実行ファイルと同じ場所（または、シンボル サーバー）にあるか確かめます。Release 構成でも PDB は作れます。

??? failure "コールスタックを有効にしたら、ゲームが急に遅くなった"
    深さ × 回数の積が効いています。深さ 10 で 1 回約 0.3 µs なので、1 フレームに 1 万回で約 3 ms です。毎フレーム何千回も通る場所では `S` つきのマクロを外します。

??? failure "サンプリングを有効にしたのに点もゴースト ゾーンも出ない"
    Windows では権限の昇格が必要です。ゲームを管理者として実行しているか確かめます。ビューアーに権限を与えても効きません。

??? failure "ビューアーが、「問い合わせの待ち行列」を抱えたまま止まって見える"
    Windows のインライン フレームの解決が遅いためです。`TRACY_NO_CALLSTACK_INLINES` を定義するか `TRACY_NO_DBGHELP_INIT_LOAD` で先読みをやめます。それでも重いときはオフラインでの解決に切り替えます。

??? failure "ゴースト ゾーンの時間をそのまま関数の実行時間として読んだ"
    ゴースト ゾーンの長さはサンプルの間隔の整数倍で、本当の時間ではありません。長いかどうかではなくサンプルが多く集まる関数がどこかという見方に使います。

## これだけ覚える {#summary}

!!! abstract "まとめ"
    - [x] メモリは `new` と `delete` の中で `TracyAlloc` と `TracyFree`。ロックで順序を守る
    - [x] 解放には対応する確保が必要。そうでないとセッションが終了する
    - [x] 独自のアロケーターや GPU のメモリは、`TracyAllocN` で別のプールにする。アリーナは `TracyMemoryDiscard`
    - [x] リークはメモリ ウィンドウの Active allocations。コールスタックを付けて確保元を探す
    - [x] コールスタックは、末尾 `S` のマクロ。深さに比例して遅く上限は 62
    - [x] 関数名には PDB が要る
    - [x] サンプリングとシステムトレースは、ゲームを管理者で実行する。ビューアーではない

## 参考資料 {#references}

- Bartosz Taudul, "Tracy Profiler: The user manual"（[wolfpld/tracy の manual/tracy.tex](https://github.com/wolfpld/tracy/blob/master/manual/tracy.tex)）。master ブランチを 2026-12-11 に取得して読んだ。版番号は文書の中に書かれていない。最新のリリースは v0.15.0 だった。読んだ節は「Memory profiling」（メモリ プール、`TracyMemoryDiscard` を含む）、「Collecting call stacks」（デバッグ情報、dbghelp、オフライン解決を含む）、「Automated data collection」（権限、CPU 使用率、コンテキスト スイッチ、CPU トポロジー、コールスタック サンプリング、ハードウェア サンプリング、実行コードの取得、V-Sync）、「Check your environment」、「Feature support matrix」、「Handling text strings」、「On-demand profiling」、メモリ ウィンドウの節、「Trace versioning」のデータ除去
- マクロの引数は v0.15.0 の `public/tracy/Tracy.hpp` で確かめた（`TracyAllocS`、`TracyFreeS`、`TracyMessageS`、`ZoneScopedNS` など）
- 読めなかった範囲、書かなかった範囲: ハードウェア サンプリングの詳細（Linux 専用のため、概要のみ）、Linux 固有の設定（`perf_event`、`kernel.perf_event_max_sample_rate`、debuginfod、libunwind）、Tracy Assist、ソース ビューと逆アセンブルの画面の詳細。CPU の周波数の記録はマニュアルに記述が見つからなかった

## 関連ページ

- [Tracy の導入](install.md)
- [Tracy のゾーン](zones.md)
- [Tracy を使いこなす](practice.md)
- [Tracy の GPU 計測](gpu.md)
- [Tracy ビューアーの見方](viewer.md)
- [Tracy（紹介）](../../vs/tracy.md)
- [計測（プロファイリング）](../../optimize/measure.md)
- [メモリ使用量](../../optimize/memory-usage.md)
