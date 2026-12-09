---
title: ufbx の入出力コールバック（ストリーム・外部ファイル・進捗）
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# ufbx の入出力コールバック（ストリーム・外部ファイル・進捗）

ゲームのアセットはふつうの `.fbx` ファイルとしてディスクに置かれているとは限りません。1 つのパッケージ ファイルにまとめて圧縮してあったりネットワークから届いたり、OS のファイル API を通さない独自の仮想ファイル システムの中にあったりします。そのたびに FBX を一時ファイルへ書き出してから読み直すのは遅いですし、ファイルを作れない環境もあります。

ufbx はデータの入口を `ufbx_stream` というコールバックの束に抜き出しているので、読み出しの元を自分で用意できます。このページは `ufbx_stream`、外部ファイル（ジオメトリ キャッシュと OBJ の `.mtl`）を開く `open_file_cb`、`ufbx_open_file` と `ufbx_open_memory`、読み込みの進捗を受け取る `progress_cb` を説明します。

!!! tip "ポイント"
    `ufbx_stream` は `read_fn`（必須）、`skip_fn`・`size_fn`・`close_fn`（任意）と自分のデータへのポインタ `user` の組です。`read_fn` が `SIZE_MAX` を返すと `UFBX_ERROR_IO` で失敗します。外部ファイルの開き方は `ufbx_load_opts::open_file_cb` で差し替えられメインのファイルだけは `open_main_file_with_default` で除外できます。

!!! info "このページを読む前に"
    - [FBX と ufbx の基本](quickstart.md)（`ufbx_load_*` の入口とエラー）
    - [読み込みオプション](load-options.md)（`load_external_files` など）

## ufbx_stream

`ufbx_stream` の定義は次のとおりです（`ufbx.h`、コメントは日本語にしました）。

```cpp
typedef struct ufbx_stream {
  ufbx_read_fn* read_fn;     // 必須。最大 size バイトを data に読み、読めたバイト数を返す
  ufbx_skip_fn* skip_fn;     // 任意。size バイト読み飛ばす。なければ read_fn で代用される
  ufbx_size_fn* size_fn;     // 任意。ファイル サイズを返す
  ufbx_close_fn* close_fn;   // 任意。ストリームを閉じるときに 1 回呼ばれる
  void* user;                // 上の関数にそのまま渡される自分のデータ
} ufbx_stream;
```

### read_fn {#stream-read}

```cpp
typedef size_t ufbx_read_fn(void* user, void* data, size_t size);
```

`data` に最大 `size` バイトを書き込み実際に書いたバイト数を返します。ファイルの終わりに達したら残りの分だけ書いて返し（`size` より小さい値を返してよい）、次の呼び出しでは 0 を返します。読み出しに失敗したときだけ `SIZE_MAX` を返します。すると ufbx は読み込みを `UFBX_ERROR_IO` で失敗させます。`SIZE_MAX` を返さずに途中で 0 を返し続けると、ufbx はファイルが途中で切れたと見なして `UFBX_ERROR_TRUNCATED_FILE` にします。両者の違いは「壊れたデータ」と「デバイスの失敗」を区別するためです。

`size` が小さい（数バイト）呼び出しも来ます。1 回ごとに重い処理（ネットワークの往復など）を挟む実装では、`ufbx_load_opts::read_buffer_size` で ufbx 側の読み取りバッファを大きくして、呼び出し回数を減らせます。

### skip_fn {#stream-skip}

```cpp
typedef bool ufbx_skip_fn(void* user, size_t size);
```

`size` バイトを読み飛ばします。成功なら `true`、失敗なら `false` です。ufbx はバイナリの FBX で、必要ないデータを読み飛ばすときに使います。省略すると ufbx は `read_fn` で読んで捨てます。ファイルを `fseek` で飛ばせるなら実装する価値があります。圧縮ストリームのように先頭から展開するしかないものは、省略して構いません。

### size_fn {#stream-size}

```cpp
typedef uint64_t ufbx_size_fn(void* user);
```

ファイル全体のバイト数を返します。分からなければ 0 を返します。エラーのときは `UINT64_MAX` を返します。進捗の表示（後述）で全体の大きさとして使われます。分からない場合は `ufbx_load_opts::file_size_estimate` に見積もりを入れておくと進捗の割合が出ます。

### close_fn {#stream-close}

```cpp
typedef void ufbx_close_fn(void* user);
```

読み込みが終わったときまたはエラーで中断したときに ufbx が 1 回呼びます。`user` が指す資源（`FILE*` やメモリ）をここで解放します。呼び出し側が自分で閉じる設計にするなら省略します。

## 完成形: 自作のパッケージから読む

パッケージ ファイルの中の 1 区間（`offset` から `size` バイト）を FBX として読む例です。パッケージ全体は `std::ifstream` ではなくメモリ上にあるものとして、読み位置を自分で持ちます。

```cpp
#include <algorithm>   // std::min
#include <cstdint>
#include <cstring>     // std::memcpy
#include <print>

#include "ufbx.h"

// パッケージ内の 1 ファイルを指す読み取り元。ufbx_stream::user に渡す。
struct PackEntry {
  const uint8_t* base;   // 先頭のアドレス（パッケージ全体をメモリに載せてある）
  size_t size;           // この FBX のバイト数
  size_t pos;            // 次に読む位置（0 から size まで）
};

// read_fn: 残りの範囲を超えないように切り詰めてコピーする。
// 終端に達していれば min が 0 になるので、そのまま 0 を返せる。
static size_t PackRead(void* user, void* data, size_t size) {
  auto* e = static_cast<PackEntry*>(user);
  const size_t n = std::min(size, e->size - e->pos);
  std::memcpy(data, e->base + e->pos, n);
  e->pos += n;
  return n;
}

// skip_fn: 位置を進めるだけ。範囲を超える指示は失敗として false を返す。
static bool PackSkip(void* user, size_t size) {
  auto* e = static_cast<PackEntry*>(user);
  if (size > e->size - e->pos) return false;
  e->pos += size;
  return true;
}

// size_fn: 全体の大きさ。進捗の分母になる。
static uint64_t PackSize(void* user) {
  return static_cast<PackEntry*>(user)->size;
}

ufbx_scene* LoadFromPack(const uint8_t* base, size_t size) {
  PackEntry entry{base, size, 0};

  ufbx_stream stream = {};          // 使わない関数は nullptr のまま（ゼロ初期化）
  stream.read_fn = PackRead;
  stream.skip_fn = PackSkip;
  stream.size_fn = PackSize;
  stream.user = &entry;             // close_fn がないので、entry の寿命は呼び出し側が管理する

  ufbx_load_opts opts = {};
  ufbx_error error;
  ufbx_scene* scene = ufbx_load_stream(&stream, &opts, &error);
  if (scene == nullptr) {
    std::println("読み込み失敗: {}", error.description.data);
  }
  return scene;                     // entry は関数を抜けると消えるが、読み込みは終わっている
}
```

`entry` はこの関数のローカル変数ですが、`ufbx_load_stream` が戻る前にすべての読み出しが終わるので、ポインタが宙に浮くことはありません。ただし `load_external_files` で外部ファイルを開く設定にしている場合、その開き方は別の仕組み（次の節）になります。このコードはコンパイルしていません。

### 先頭を読んでから渡す: _prefix 版

`ufbx_load_stream_prefix`（と `ufbx_load_stdio_prefix`）はストリームの先頭の数バイトをすでに自分で読んでしまったときに使います。たとえば先頭の 8 バイトで「FBX かどうか」「別の形式か」を調べたあとです。読んだ分を `prefix` と `prefix_size` に渡すと ufbx はそれを先頭として扱い続きをストリームから読みます。ストリームを巻き戻せない（ネットワークなど）場合に便利です。

## open_file_cb: 外部ファイルを開く方法を差し替える

FBX はジオメトリ キャッシュ（`.mc` や `.xml`）を外のファイルとして持つことがあり、OBJ は材質を `.mtl` に持ちます。`load_external_files` を `true` にすると ufbx はこれらを自動で開こうとします。そのときのファイルの開き方が `open_file_cb` です。

```cpp
typedef bool ufbx_open_file_fn(void* user, ufbx_stream* stream,
                               const char* path, size_t path_len,
                               const ufbx_open_file_info* info);
```

`path` は ufbx が元のファイル名（`info->original_filename`）を読み込み時の `filename` を基準に解決した UTF-8 の相対パスです。NUL で終わるとは限らないので、長さ `path_len` を必ず使います。`stream` にはあなたが `ufbx_stream` を埋めて返します。成功したら `true`、見つからなければ `false` です。`false` を返すと既定では `UFBX_ERROR_EXTERNAL_FILE_NOT_FOUND` で読み込みが失敗します。`ignore_missing_external_files` を `true` にすると警告（`UFBX_WARNING_MISSING_EXTERNAL_FILE`）に変わって読み込みは続きます。

`info->type` は開こうとしているファイルの種類で、`UFBX_OPEN_FILE_MAIN_MODEL`（メインのファイル）、`UFBX_OPEN_FILE_GEOMETRY_CACHE`、`UFBX_OPEN_FILE_OBJ_MTL` のどれかです。`info->context` はあとで説明する `ufbx_open_file_ctx` や `ufbx_open_memory_ctx` に渡すための値です。

`ufbx_open_file_cb` は `fn`（関数）と `user` の組の構造体です。C++ ではヘッダーに用意された補助機能で、ラムダを渡せる書き方もあります。ここでは、通常の関数で書く例を示します。

```cpp
// 仮想ファイル システムから外部ファイルを探す例。
// VirtualFs は自作のもの（ここでは中身を省略する）。
struct VirtualFs {
  bool Find(const char* path, size_t len, const uint8_t** data, size_t* size);
};

static bool OpenFromVfs(void* user, ufbx_stream* stream, const char* path,
                        size_t path_len, const ufbx_open_file_info* info) {
  auto* vfs = static_cast<VirtualFs*>(user);

  // メインのファイルは opts.open_main_file_with_default = true にして
  // ここへ来ないようにしておくと、種類の分岐が減る。
  if (info->type == UFBX_OPEN_FILE_MAIN_MODEL) return false;

  const uint8_t* data = nullptr;
  size_t size = 0;
  if (!vfs->Find(path, path_len, &data, &size)) return false;   // 見つからない → ufbx がエラーか警告にする

  // ufbx_open_memory で、メモリ上のデータを読むストリームを作る。
  // no_copy = true にして、データをコピーせず参照だけにする（VFS が寿命を保証する前提）。
  ufbx_open_memory_opts mem_opts = {};
  mem_opts.no_copy = true;
  return ufbx_open_memory_ctx(stream, info->context, data, size, &mem_opts, nullptr);
}

ufbx_scene* LoadWithVfs(VirtualFs& vfs, const char* path) {
  ufbx_load_opts opts = {};
  opts.load_external_files = true;                // ジオメトリ キャッシュなどを自動で開く
  opts.open_file_cb.fn = OpenFromVfs;
  opts.open_file_cb.user = &vfs;
  opts.open_main_file_with_default = true;        // メインの FBX は標準の fopen で開く
  ufbx_error error;
  return ufbx_load_file(path, &opts, &error);
}
```

`ufbx_open_memory_ctx` の `error` に `nullptr` を渡せるかはヘッダーのコメントに書かれていません。確実にするなら `ufbx_error` を用意して渡してください。このコードもコンパイルしていません。

`open_main_file_with_default` はメインのファイルを開くときには `open_file_cb` を呼ばず標準の開き方（`stdio`）を使うという意味です。外部ファイルだけを自作の経路に任せたいときに使います。

### ufbx_default_open_file と ufbx_open_file

`ufbx_default_open_file` は標準の開き方そのものです。`open_file_cb` の中から「自分の経路にないものだけ標準に任せる」ために呼べます。`user` 引数は使われません。`ufbx_open_file` は同じことを `ufbx_open_file_opts` つきで行う関数です。`path_len` に `SIZE_MAX` を渡すと NUL 終端として扱います。`opts.filename_null_terminated` は `path` が確実に NUL で終わることを知らせる安全でない指定です。

### ufbx_open_memory

`ufbx_open_memory` はメモリ上のデータを読む `ufbx_stream` を作ります。既定ではデータを内部にコピーします。`no_copy` を `true` にするとコピーせずに渡したポインタを参照し続けるので、ストリームを閉じるまでデータを有効にしておく必要があります。`close_cb` を指定すると閉じるときに自分でメモリを解放できます。コピーをしない場合も小さなメタデータの確保にはアロケーターが使われます（`opts.allocator`）。`ufbx_open_memory` 自体は ufbx の既定のアロケーターを使います。

## progress_cb: 進捗を受け取る

大きな FBX の読み込みは数秒かかることがあります。読み込み画面に進捗バーを出したいときやユーザーが取り消せるようにしたいときは `progress_cb` を使います。

```cpp
static ufbx_progress_result OnProgress(void* user, const ufbx_progress* p) {
  auto* cancel = static_cast<std::atomic<bool>*>(user);
  // p->bytes_read / p->bytes_total で割合が出る。bytes_total が 0 のときは全体の大きさが不明。
  if (cancel->load()) return UFBX_PROGRESS_CANCEL;       // 読み込みを中止して UFBX_ERROR_CANCELLED で失敗する
  return UFBX_PROGRESS_CONTINUE;                         // 続ける
}

std::atomic<bool> cancel{false};
ufbx_load_opts opts = {};
opts.progress_cb.fn = OnProgress;
opts.progress_cb.user = &cancel;
opts.progress_interval_hint = 64 * 1024;                 // 目安: 64 KB 読むごとに呼ぶ
```

`progress_interval_hint` はコールバックを呼ぶ間隔の目安（バイト）です。厳密な保証ではありません。`bytes_total` は `size_fn` か `file_size_estimate` から決まります。コールバックはふつう読み込みを呼んだスレッドで呼ばれますが、スレッド プールを使う設定では公式の資料に呼ばれるスレッドが書かれていないため、`std::atomic` のような安全な方法で通知するのが無難です。

## よくあるミス

??? failure "`read_fn` が終端でも 0 以外を返し続けるまたは `SIZE_MAX` を返さずに失敗を無視する"
    終端では 0 を返します。デバイスの失敗は `SIZE_MAX` で伝えます。無視すると `UFBX_ERROR_TRUNCATED_FILE` で壊れたファイルと区別がつかなくなります。

??? failure "`no_copy` のメモリをストリームを閉じる前に解放する"
    ufbx は読み込みの最後までポインタを参照します。`close_cb` で解放するか読み込みが戻るまで生かします。

??? failure "`path` を NUL 終端の文字列として `fopen` に渡す"
    `path` は NUL で終わるとは限りません。`std::string(path, path_len)` にコピーしてから使います。

## 関連ページ

- [ufbx（目次）](index.md)
- [FBX と ufbx の基本](quickstart.md)
- [読み込みオプション](load-options.md)
- [メモリとスレッド](errors-memory.md)

## 参考資料

- ufbx のヘッダー `ufbx.h`（`ufbx_stream`、`ufbx_open_file_*`、`ufbx_open_memory_*`、`ufbx_progress_*`、`ufbx_load_stream_prefix` のコメントと宣言）: <https://github.com/ufbx/ufbx>

ヘッダーの該当部分を読んで書きました。`read_fn` が 0 を返し続けたときに `UFBX_ERROR_TRUNCATED_FILE` になることと `read_buffer_size` の効果の細かい挙動は、ヘッダーの `UFBX_ERROR_TRUNCATED_FILE`・`UFBX_ERROR_IO` のコメントからの推論です。ufbx.c の実装は読んでいません。このページのコードはコンパイルしていません。
