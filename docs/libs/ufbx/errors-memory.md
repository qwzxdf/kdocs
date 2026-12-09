---
title: ufbx のメモリとスレッド
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx のメモリとスレッド

大きな FBX を読むとメモリを何百 MB も使うことがあります。ゲームの起動時に読むならメモリの上限を決めておきたいですし、ファイルを読む処理を複数のスレッドに分けて速くしたい場合もあります。ufbx はメモリの確保とスレッドの扱いを `ufbx_load_opts` の中で差し替えられるように作られています。

このページはアロケーターと上限、読み込みの途中のメモリの統計、スレッド プール、シーンの参照カウントを説明します。エラーの種類は[FBX と ufbx の基本](quickstart.md)に書きました。

!!! tip "ポイント"
    確保の方法は `temp_allocator`（読み込み中だけの一時データ）と `result_allocator`（できあがるシーン）で別々に指定できます。`memory_limit` と `allocation_limit` で上限を決めると、超えたとき `UFBX_ERROR_MEMORY_LIMIT` や `UFBX_ERROR_ALLOCATION_LIMIT` で失敗します。使ったメモリは `scene->metadata.result_memory_used` などで分かります。

!!! info "このページを読む前に"
    - [FBX と ufbx の基本](quickstart.md)（エラーとシーンの寿命）
    - [読み込みオプション](load-options.md)

## アロケーターを差し替える

`ufbx_allocator_opts` は確保の関数と上限をまとめた構造体です。

`allocator` は `ufbx_allocator` で `alloc_fn`・`realloc_fn`・`free_fn`・`free_allocator_fn` と自分のデータを持たせる `user` を持ちます。何も指定しなければ標準の `malloc` が使われます。

```cpp
ufbx_load_opts opts = {};
opts.temp_allocator.memory_limit = 256 * 1024 * 1024;     // 一時データの上限 256 MB
opts.result_allocator.memory_limit = 512 * 1024 * 1024;   // できあがるシーンの上限 512 MB
opts.result_allocator.allocation_limit = 10'000'000;      // 確保の回数の上限（異常な入力の防御）
```

`memory_limit` は確保できる総バイト数の上限、`allocation_limit` は確保を試みる回数の上限です。信頼できないファイルを読むサーバーなどで、巨大な確保によるメモリ枯渇を防ぐために使います。

`huge_threshold` はこれを超える大きさの確保を個別に行うしきい値です（既定 1 MB。デバッグ用に 1 にするとすべてが個別になりメモリ チェッカーで追いやすくなります）。`max_chunk_size` は小さな確保をまとめて取る塊の最大の大きさです（既定 16 MB）。ufbx は小さな確保をまとめて管理するので、1 回ごとの `malloc` は少なくなっています。

## メモリの統計

読み込んだあと `scene->metadata` に使用量が入ります。`result_memory_used` はシーンが使っているバイト数、`temp_memory_used` は一時データの最大、`result_allocs` と `temp_allocs` は確保の回数です。

```cpp
std::println("シーン {} KB（確保 {} 回）",
             scene->metadata.result_memory_used / 1024, scene->metadata.result_allocs);
```

ゲーム用のデータにコピーしたあとにシーンを解放するならピークのメモリ使用量は「シーン」と「ゲーム用データ」の合計になります。起動時に読むならこの合計を見積もっておきます。

## スレッド

`thread_opts` は読み込みを並列化するための設定です。`pool` に `ufbx_thread_pool`（`init_fn`・`run_fn`・`wait_fn`・`free_fn` と `user`）を渡すと ufbx はそのスレッド プールでタスクを実行します。スレッドを自分で作らずゲームのジョブ システムに乗せられます。`num_tasks` は同時に走らせる最大のタスク数（既定 2048）、`memory_limit` は並列の作業に使う最大のメモリ（既定 32 MB）です。

### スレッド プールを自作する

`ufbx_thread_pool` は 4 つの関数と `user` でできています。`init_fn` と `free_fn` は任意でプールの準備と後片付けです。`run_fn` と `wait_fn` が必須です。ufbx はタスクを自分では実行せず「この範囲の番号のタスクをどこかのスレッドで走らせてください」と頼みます。

`run_fn(user, ctx, group, start_index, count)` が呼ばれたら `[start_index, start_index + count)` の番号それぞれについて、どれかのスレッドから `ufbx_thread_pool_run_task(ctx, index)` を呼びます。この関数は呼ばれたスレッドで実際の作業をして、終わったら戻ります。`run_fn` 自体はすぐ戻って構いません（非同期）。できるだけその範囲をすべて並列で走らせるのが理想です。

`wait_fn(user, ctx, group, max_index)` は同じ `group` で先に `run_fn` へ渡したタスクの完了を待ちます。`max_index` はその `group` の最後の `run_fn` の `start_index + count` です。`group` は 0 から `UFBX_THREAD_GROUP_COUNT`（4）未満の番号で、ufbx が最大 4 つのバッチを同時に走らせるための区別です。

ヘッダーに載っている呼び出しの例（グループ数を 2 と仮定）は次のとおりです。

```text
run_fn(group=0, start=0,  count=4)   -> スレッド t0 でタスク 0..3 を実行
run_fn(group=1, start=4,  count=10)  -> スレッド t1 でタスク 4..9 を実行
wait_fn(group=0, max_index=4)        -> t0 の完了を待つ
run_fn(group=0, start=10, count=15)  -> t0 でタスク 10..14 を実行
wait_fn(group=1, max_index=10)       -> t1 の完了を待つ
wait_fn(group=0, max_index=15)       -> t0 の完了を待つ
```

`init_fn` は `ufbx_thread_pool_info`（`max_concurrent_tasks`）を受け取り `true` を返せば成功です。`false` を返すとスレッドを使わずに読み込みが続くかどうかは、ヘッダーに書かれていません。`ufbx_thread_pool_set_user_ptr` と `ufbx_thread_pool_get_user_ptr` は `ctx` ごとに自分のデータを 1 つ付けておくための関数です（`user` とは別に、読み込みごとの状態を持たせたいとき用）。どちらも `ufbx_unsafe` の印が付いています。

`std::async` で書いた最小の例です。

```cpp
#include <array>
#include <future>
#include <vector>

#include "ufbx.h"

struct AsyncPool {
  // group ごとに、走らせたタスクの future をためておく。
  std::array<std::vector<std::future<void>>, UFBX_THREAD_GROUP_COUNT> groups;
};

static void PoolRun(void* user, ufbx_thread_pool_context ctx, uint32_t group,
                    uint32_t start_index, uint32_t count) {
  auto* pool = static_cast<AsyncPool*>(user);
  for (uint32_t i = start_index; i < start_index + count; ++i) {
    // 1 タスクを 1 つの非同期実行にする。本番ではスレッド プールのキューに積む。
    pool->groups[group].push_back(std::async(std::launch::async, [ctx, i] {
      ufbx_thread_pool_run_task(ctx, i);   // ufbx に「この番号の仕事をして」と頼む
    }));
  }
}

static void PoolWait(void* user, ufbx_thread_pool_context, uint32_t group,
                     uint32_t /*max_index*/) {
  auto* pool = static_cast<AsyncPool*>(user);
  // max_index までと決められているが、これは呼び出しが 1 本のスレッドから順に来るので
  // 「その group の今までの分を全部待つ」で足りる。
  for (auto& f : pool->groups[group]) f.get();
  pool->groups[group].clear();
}

AsyncPool pool;
ufbx_load_opts opts = {};
opts.thread_opts.pool.run_fn = PoolRun;    // 必須
opts.thread_opts.pool.wait_fn = PoolWait;  // 必須
opts.thread_opts.pool.user = &pool;
```

タスク 1 つごとに `std::async(launch::async)` でスレッドを作るのは重いので、実際のゲームでは自分のジョブ システムにタスクを積みます。`wait_fn` が「今までの分を全部」待つ実装でよい根拠は、ufbx の呼び出しが 1 本のスレッドから順に来ることですが、公式の資料に明記された保証ではなく、ヘッダーの例からの判断です。このコードはコンパイルしていません。ヘッダーによれば `extra/ufbx_os.h` が用意されていて、OS のスレッドを使うプールを `thread_opts.pool` に渡せます。使うならそれが手早い方法です（中身は読んでいません）。

ASCII の FBX を並列に読んでいて配列の解析に失敗すると、`UFBX_ERROR_THREADED_ASCII_PARSE` になります。そのときは `force_single_thread_ascii_parsing` を使います。

## 参照カウントと共有

シーンは参照カウントで管理されます。`ufbx_retain_scene` で増やし `ufbx_free_scene` で減らします。別のスレッドが読み終えたシーンを別のスレッドで使い続けるときに便利です。同じシーンを複数のスレッドから同時に**読む**ことは、シーンが読み込み後は変更されないので問題ありません。参照カウントの増減などは `ufbx_is_thread_safe()` が `true` を返すときに限り複数のスレッドから呼べます。GCC・Clang・MSVC・ICC・Emscripten・TCC のどれかでコンパイルしたか、C++11 以降または `<stdatomic.h>` のある C11 以降でコンパイルした `ufbx.c` なら、`true` が保証されます。`false` の場合は `ufbx_evaluate_scene`・`ufbx_free_scene`・`ufbx_subdivide_mesh`・`ufbx_tessellate_nurbs_surface`・`ufbx_free_mesh` を同時に呼べません。

メッシュ、折れ線、ジオメトリ キャッシュも同様に参照カウントを持ちます（`ufbx_retain_mesh`・`ufbx_free_mesh` など）。

## よくあるミス

??? failure "巨大な FBX で、起動時にメモリが足りなくなる"
    `memory_limit` で上限を設けて超えたら失敗にします。ゲーム用のデータへ変換したあとにシーンを解放します。

??? failure "別スレッドで読んだシーンを読み込みスレッドが解放してしまう"
    使うスレッドが `ufbx_retain_scene` で参照を持ちます。

## 関連ページ

- [ufbx（目次）](index.md)
- [読み込みオプション](load-options.md)
- [ビルドの設定](build-options.md)
- [入出力コールバック](io-streams.md)

## 参考資料

- ufbx のヘッダー `ufbx.h`（`ufbx_allocator_opts`、`ufbx_thread_opts`、`ufbx_thread_pool`、`ufbx_metadata`、`ufbx_is_thread_safe` のコメント）: <https://github.com/ufbx/ufbx>

ヘッダーのこれらの構造体のコメントと `ufbx_thread_pool_*`・`ufbx_is_thread_safe` の宣言を読んで書きました。`extra/ufbx_os.h` の中身と `init_fn` が失敗したときの動きは、読めておらず解説していません。このページのコードはコンパイルしていません。
