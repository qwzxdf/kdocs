---
title: sol2：コルーチンとスレッド
tags:
  - 外部ライブラリ
---

# sol2：コルーチンとスレッド

「3 秒待ってから敵を出す」「会話のウィンドウが閉じるまで待つ」のような、時間のかかる流れを、スクリプトで普通の手続きのように書けたら読みやすくなります。Lua のコルーチンは、関数の途中で一時停止（yield）し、あとで続きから再開する仕組みで、この用途に向いています。

このページは、公式ドキュメントの API の `coroutine`・`yielding`・`thread` と、「threading」の章を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [関数](functions.md)（`sol::function` と `protected_function`）
    - [Lua の世界と実行](state.md)

## sol::coroutine {#coroutine}

`sol::coroutine` は、繰り返し呼べる Lua の関数への参照です。呼ぶたびに、次の yield までを実行して、yield された値を返します。`protected_function` とほぼ同じ使い方で、yield の状態を調べる関数が加わります。作った `lua_State` の上で動きます。

次のスクリプトを考えます。

```lua
-- co.lua
function loop()
  while counter < 30 do
    coroutine.yield(counter)       -- 呼び出し元に counter を返して、ここで止まる
    counter = counter + 1
  end
  return 30                        -- 終了すると、通常の関数のように戻る
end
```

```cpp
sol::state lua;
lua.open_libraries(sol::lib::base, sol::lib::coroutine);   // coroutine ライブラリを開く
lua["counter"] = 20;                                       // C++ から初期値を入れる
lua.script_file("co.lua");

sol::coroutine loop = lua["loop"];                         // コルーチンとして取り出す
for (int i = 0; i < 10 && loop; ++i) {                     // 10 回まで。loop は runnable() の真偽
  int value = loop();                                      // 次の yield の値（20、21、22…）
  std::cout << value << "\n";
}
```

呼ぶたびに、前の yield の後ろから再開します。`loop` を `if` や `while` の条件に書けるのは、`explicit operator bool` が `runnable()` と同じだからです。`runnable()` は、まだ yield する値が残っていて、エラーでも終わっていないときに真です。

状態は `status()` で調べます。yield して止まっていれば `sol::call_status::yielded`、最後まで終えていれば `sol::call_status::ok` で、エラーなら、エラーの状態です。`error()` は、エラーが起きたかを返します。呼び出しは `protected_function_result` を返すので、`valid()` で成否を確かめられます。上の例はエラーを調べていません。結果を `auto` に保存して `valid()` を調べてください。

`operator()(args...)` は `protected_function_result` を返します。`call<Ret...>(args...)` や `operator()(types<Ret...>, args...)` で、戻り値の型を指定できます。公式のページには、`resume` という別名の関数の説明はなく、再開は、もう一度呼ぶことです。

## Lua スレッド {#thread}

コルーチンは、別の Lua スレッド（独自のスタックを持つもの）の上でも動かせます。`sol::thread` は、`sol::reference` を継承した、Lua の実行単位への参照です。これは OS のスレッドではありません。

```cpp
sol::thread runner = sol::thread::create(lua.lua_state());   // 新しい Lua スレッド
sol::state_view runner_state = runner.state();               // そのスレッドを包む状態
sol::coroutine co = runner_state["loop"];                    // このスレッドの上でコルーチンを取る
co();                                                        // 別のスタックで動く
```

`sol::thread` には、次のメンバーがあります。

- `state()`: そのスレッドの `state_view` を返します。ここから取り出したコルーチンは、そのスレッドの上で動きます。
- `thread_state()`: 生の `lua_State*` を返します。C API を使うときに必要です。
- `status()`: `thread_status` を返します。
- `is_main_thread()`: メインスレッドかどうかを返します。
- `create()`: 新しいスレッドを作ります。`create(lua_State* L)` の static 版もあります。

コンストラクターは、スタックの参照から・`(L, index)` から・`(L, actual_thread)` から作れます。

`sol::main_thread(current, backup)` は、アプリケーションのメインスレッドを返します。Lua 5.2 以降は、1 引数で正しく動きます。Lua 5.1 と LuaJIT は、レジストリにメインスレッドを持たないので、自分で参照を保管して、第 2 引数に渡します。

OS のスレッドと Lua のスレッドは、1 対 1 に対応しません。同じ `std::this_thread::get_id()` の 2 つのコールバックが、別の Lua スレッドに属することもあります。コールバックがどの Lua スレッドで動いているかを知るには、`sol::this_state` を取り、それを第 1 引数と最後の引数の両方に使って `sol::thread` を作り、`status()` などを調べます。

## 複数のスレッドの間で値を動かす {#xmove}

sol2 の参照型のコンストラクターは、`lua_xmove` で、スレッド間でオブジェクトを移します。移したい先の `sol::state_view`・`sol::state`・`lua_State*` を、オブジェクトと一緒に渡します。コピー代入とムーブ代入も、暗黙に `lua_xmove` を行います。

`sol::main_table`・`sol::main_function`・`sol::main_object` のように、各参照型には `main_` の版があります。これらは、構築や代入のときにメインスレッドの `lua_State*` に結び付きます。コルーチンやスレッドが nil になって回収された後でも、動き続けます。ただし、普通の C++ のデータ競合は、防ぎません。

公式の例は、次の流れです。Lua 側の関数 `test()` の中でコルーチンを作り、その中でクロージャー `g`（`i` を 1 増やす）を C++ のラムダ `f` に渡します。C++ のラムダは、受け取った関数を、メインの状態に属する `sol::function transferred_into` へ代入します。コルーチンを nil にしてガベージコレクションしても、メインの状態へ移した関数は生きていて、あとで C++ から呼べます。呼ぶと `i` が 1 増えます。

## スレッドの安全性 {#threading}

**Lua は、スレッドセーフではありません。** sol2 も、ロックを一切追加しません。1 つの `sol::state` は、同期のない `int&` と同じ扱いです。どの呼び出しも、状態全体に影響する可能性があるので、複数の C++ スレッドが触るなら、すべての呼び出しを自分のロックで守ります。

おすすめの設計は、C++ のスレッドごとに 1 つの Lua の状態を持つことです。状態の間で値を渡すのは、同期した点だけにします。値は、いったん C++ の値に直して、別の状態へ押し込みます。公式の `std_thread.cpp` の例が、その方法を示しています。

Lua のコルーチンを並行処理に使えるかは、公式も未確認で、おそらく本物の並列にはならないと書いています。Lua のスレッドは協調的で、yield と resume を明示的に書きます。`sol::coroutine` は、それを普通の関数呼び出しのように包みます。

## yielding {#yielding}

C++ の関数から Lua のコルーチンへ値を yield したいときは、`sol::yielding(f)` で包みます。`yield_wrapper<F>` が返るので、普通の関数と同じ場所へ結び付けます。

```cpp
lua["wait_frames"] = sol::yielding([](int n) { return n; });   // 呼ぶとコルーチンが止まる
```

使い方の制約は、usertype の定義の中では使えないことです。公式のページには、コードの例も、yield した値が Lua へどう返るかの記述もありません。上のコードは、使い方を書いたものを例示にした書き方で、確かめていません。

## よくあるミス {#mistakes}

??? failure "`coroutine` ライブラリを開かずに、`coroutine.yield` を呼んで失敗する"
    `open_libraries(sol::lib::coroutine)` を忘れています。`base` だけでは、`coroutine` テーブルがありません。

??? failure "複数の OS スレッドから 1 つの `sol::state` を触って、まれに壊れる"
    Lua はスレッドセーフではありません。スレッドごとに状態を持つか、全部の呼び出しをロックで守ります。

??? failure "コルーチンが終わっているのに呼んで、エラーになる"
    `runnable()`（または `if (co)`）で、再開できるかを確かめてから呼びます。

## これだけ覚える {#summary}

- `sol::coroutine` は呼ぶたびに次の yield まで進む。`runnable()` と `status()` で状態を見る
- `sol::thread` は OS のスレッドではなく、Lua の別のスタック
- Lua はスレッドセーフではない。スレッドごとに状態を持たせるのが基本

## 関連ページ

- [関数](functions.md)
- [エラーと安全性](errors-safety.md)
