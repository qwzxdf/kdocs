---
title: sol2：Lua の世界と実行
tags:
  - 外部ライブラリ
---

# sol2：Lua の世界と実行

Lua を組み込んだゲームでは、最初にやることが決まっています。Lua の実行環境を 1 つ作り、使ってよい標準ライブラリだけを開き、スクリプトのファイルを読んで実行します。ゲームがすでに Lua の C API で書かれていて、一部だけを sol2 に置き換えたい場合もあります。

このページは、公式ドキュメントの tutorial（getting started・existing code・quick 'n' dirty の前半）と、API の `state` の章に沿って、`sol::state` と `sol::state_view`、スクリプトの実行と読み込みの違い、環境、バイトコードの転送を解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [sol2（Lua の組み込み）](index.md)（導入と最小の例）

## sol::state と sol::state_view {#state}

`sol::state` は、新しい `lua_State*` を作って所有します。スコープを抜けると Lua の世界ごと片付けます。ゲームの起動時に 1 つ作り、終了まで持つのが普通です。

```cpp
sol::state lua;                                // lua_State を新しく作る。破棄で閉じる
lua.open_libraries(sol::lib::base, sol::lib::package);   // 開く標準ライブラリを選ぶ
```

`open_libraries` は、`sol::lib` の値をいくつでも受け取ります。値は `base`・`package`・`coroutine`・`string`・`os`・`math`・`table`・`debug`・`bit32`・`io`・`ffi`・`jit` です。`bit32` は Lua 5.2 の、`ffi` と `jit` は LuaJIT のライブラリです。使わないものを開かないのが、安全でも軽さでも得です。たとえばスクリプトに `io` や `os` を開くと、ファイルの削除や外部コマンドの実行までできてしまいます。

`sol::state_view` は、すでにある `lua_State*` を包む型です。`sol::state` と同じ操作ができますが、所有しないので破棄しても Lua を閉じません。Lua の世界を C のコードが作っていて、その一部だけを sol2 で書きたいときに使います。

```cpp
int use_sol2(lua_State* L) {                   // Lua から呼ばれる、素の C 関数
  sol::state_view lua(L);                      // 既存の状態を包む（所有しない）
  lua.script("print('hello from sol2')");      // 通常どおり使える
  sol::table t(L, -1);                         // スタックの一番上の値をテーブルとして扱う
  return 0;                                    // 戻り値の数。素の C 関数の約束事
}
```

`state_view` は、グローバルテーブルとレジストリへの参照を保持します。そのため `lua_State` を閉じる前にスコープを抜けさせる必要があります。sol2 自体には、プログラムの間ずっと生かしておく初期化はなく、C++ 側の状態も持ちません。後述の `sol::table` や `sol::function` も、`lua_State*` とスタックの位置さえあれば作れます。使いたい型だけを足していく導入ができます。

DLL を Lua のモジュールとして作り、`require` で読み込ませる場合にも `state_view` が役立ちます。また、スクリプトのファイルや、それが返す値を C++ の変数に受け取りたいなら、後述の `require` を使います。

### sol::state が自動で行う設定 {#defaults}

`sol::state` を作ると、いくつかの既定の設定が行われます。既定のパニックハンドラー、`protected_function` が使う既定のエラーハンドラー（トレースバックを作る）、例外ハンドラーの登録、メインスレッドの登録（Lua 5.1 だけで意味がある）、LuaJIT のときの C 関数の例外ハンドラーです。

`state_view` ではこれらは行われません。自分の `lua_State*` に sol2 の既定の挙動が欲しければ、`set_default_state` を呼びます。ただし、その呼び出しは既存のパニックハンドラーを上書きします（LuaJIT では C 関数の例外ハンドラーも上書きします）。

## スクリプトを実行する {#script}

文字列は `script`、ファイルは `script_file` で実行します。

```cpp
lua.script("a = 'test'");                      // 文字列を実行する
lua.script_file("a_lua_script.lua");           // ファイルを読んで実行する
int value = lua.script("return 54");           // チャンクの戻り値を受け取れる（54）
```

実行したコードが `local` を使わないなら、変数はグローバルに残り、他のスクリプトからも見えます。隔離したいときは、後述の環境を渡します。

失敗する可能性があるときは、エラーを受け取るハンドラーを渡せます。

```cpp
auto result = lua.script("123 herp.derp",       // 文法エラーのコード
    [](lua_State*, sol::protected_function_result pfr) {
      return pfr;                               // エラーをそのまま呼び出し元へ返す
    });
bool ok = result.valid();                       // false（失敗した）
```

ハンドラーは、何かが失敗したときだけ呼ばれます。引数は `lua_State*` と `sol::protected_function_result` です。sol2 は 2 つの既定のハンドラーを用意しています。`sol::script_default_on_error` はトレースバックを作って例外を投げます（例外が無効ならパニック）。`sol::script_pass_on_error` はエラーをそのまま呼び出し元に戻します。

```cpp
lua.script("123 herp.derp", &sol::script_default_on_error);   // 失敗で例外が飛ぶ（既定の挙動）
auto r = lua.safe_script("123 herp.derp", sol::script_pass_on_error);   // 受け取る
```

### script・safe_script・unsafe_script {#safe-unsafe}

実行の関数には、`safe_` と `unsafe_` の接頭辞が付いた版があります（`safe_script`・`unsafe_script`・`safe_script_file`・`unsafe_script_file`）。`safe_script` は常に `protected_function_result` を返し、エラーを検査できます。`unsafe_script` は検査せず、エラーなら `lua_error` を呼んでパニックになります。

接頭辞のない `script` は、`SOL_SAFE_FUNCTION` か `SOL_ALL_SAFETIES_ON` が有効なら `safe_script` を、そうでなければ `unsafe_script` を呼びます。公式は、誤りを見落とさないように、開発中は安全な版を使うことを勧めています。

結果を `protected_function_result` として受けるなら、`valid()` で成否を調べ、失敗なら `sol::error` に変換してメッセージを取ります。

```cpp
sol::protected_function_result r = lua.safe_script(code, sol::script_pass_on_error);
if (!r.valid()) {
  sol::error err = r;                          // Lua のエラー文字列が入っている
  std::cerr << "Lua error: " << err.what() << "\n";   // 例: "[string ...]:1: ..." の形式
}
```

`script` の戻り値を型に直接代入できるのも、`protected_function_result` の暗黙変換のおかげです。成功した結果は `int v = r;` のように読めます。

### 環境を渡して隔離する {#environment}

`script` の系列は、`sol::environment` を第 2 引数に受け取ります。環境は「スクリプトが見るグローバル変数の入れ物」を差し替えるものです。

```cpp
sol::environment my_env(lua, sol::create);     // 空のテーブルの環境。何も見えない
lua.script("x = 50", my_env);                  // x は my_env の中にだけ作られる
// グローバルの print が要るなら、フォールバック先を指定する
sol::environment other(lua, sol::create, lua.globals());   // 見つからない名前は globals を見る
lua.script("print(443)", other);               // print が見える。書き込みは other に入る
```

`sol::environment` は `sol::table` を継承しているので、テーブルの操作がそのまま使えます。第 3 引数にフォールバックのテーブルを渡すと、環境のメタテーブルの `__index` にそれが設定され、グローバルを読めるが書き込まないスクリプトになります。コピーは同じ Lua のテーブルへの参照を増やすだけで、深いコピーではありません。

空の環境の `print` が見えないのは、前の節の `open_libraries` とは別の話です。ライブラリを開いても、環境がそれを見ていなければスクリプトからは使えません。ゲームの MOD やデータ定義のスクリプトを、グローバルを汚さず読ませる用途に向きます。

関数やスレッドに環境を設定するには、`sol::set_environment(env, target)` か、`env.set_on(target)` を使います。目的語から環境を取り出すのは `sol::get_environment<E>(target)` です。対象が環境を持たなければ、`valid()` が false です。Lua 5.1 では、環境を設定できるのは userdata・スレッド・関数だけです。5.2 以降は制約が緩くなります。

呼ばれた関数の中で「いま呼び出し元の環境は何か」を知りたいときは、引数に `sol::this_environment` を取ります。`sol::this_state` と同じく、Lua 側からは見えない引数です。

## ロードと実行を分ける {#load}

`script` は読み込みと実行を一度にやります。両者を分けたいときは、`load`・`load_file`・`load_buffer` を使います。これらはコードをコンパイルして、実行しないまま `sol::load_result` を返します。

```cpp
sol::load_result script1 = lua.load_file("a_lua_script.lua");   // 読んだだけで実行しない
sol::protected_function_result r = script1();                    // 呼ぶと実行される
bool ok = r.valid();

sol::load_result script3 = lua.load("return 24");
int value2 = script3();                                         // 戻り値を直接受けられる（24）
```

`load_result` は、関数のように呼べます。`sol::function` や `sol::protected_function` に変換することもできます。`load` は Lua の reader コールバックとユーザーデータのポインターも受け取るので、文字列やファイルではない読み込み元（暗号化されたアーカイブの中身など）からも読めます。公式は、特別な理由がなければ `script` を使うことを勧めています。

`do_string` と `do_file` は、読み込みと実行をまとめて行い `protected_function_result` を返します。環境は渡せますが、エラーのコールバックは渡せません。`script` で足りるので、公式は `script` を勧めています。

### スクリプトに引数を渡す {#args}

Lua のチャンクは、`...` で可変長の引数を受け取れます。`load` で得た関数に、引数を渡して呼びます。

```cpp
sol::load_result fx = lua.load("local a, b, c = ...\nprint(a, b, c)");
if (!fx.valid()) {
  sol::error err = fx;                         // 文法エラーなら、変換してメッセージを取る
  std::cerr << err.what() << "\n";
} else {
  fx("your", "arguments", "here");             // a, b, c にこの 3 つが入って実行される
}
```

`fx.valid()` は、コンパイルに成功したかどうかです。実行の結果とは別なので、混同しないでください。

### バイトコードの転送 {#bytecode}

コンパイル済みの関数を、別の `lua_State` に渡すことができます。

```cpp
sol::load_result lr = lua.load("a = function(v) print(v) return v end");
sol::protected_function target = lr.get<sol::protected_function>();
sol::bytecode bc = target.dump();              // 関数のバイトコード（バイト列）を取り出す

sol::state lua2;
lua2.open_libraries(sol::lib::base);           // 受け取る側は base だけ開いている
lua2.safe_script(bc, sol::script_pass_on_error);   // バイトコードをそのまま実行する
sol::protected_function a = lua2["a"];         // 関数が lua2 に定義されている
int v = a(25557);                              // 25557 が返る
```

`sol::bytecode` をそのまま `safe_script` に渡せる、というのが公式の例の書き方です。バイトコードは、Lua のバージョンとビルドの設定に依存します。ゲームの外へ保存して別の版で読ませるような使い方はできません。同じ版の Lua を使う別の状態の間で、関数を移すための仕組みです。

## require でモジュールを読む {#require}

`require`・`require_script`・`require_file` は、Lua の `luaL_requiref` のように、モジュールを 1 度だけ読み込み、すでにあれば再度は読まず、`sol::object` で返します。第 3 引数の `create_global`（既定は true）は、同じキーをグローバルにも作るかどうかを決めます。スクリプトが返した値を、C++ の変数に受け取りたいときに便利です。

## テーブルと状態の操作 {#members}

`globals()` は、グローバルテーブルを `sol::global_table` で返します。`registry()` は Lua のレジストリを `sol::table` で返します。`create_table` と `create_table_with` は、テーブルを作る関数です（[変数とテーブル](tables.md)で詳しく扱います）。`lua["名前"]` は、グローバルテーブルの添字演算子と同じです。

`set_panic` は、パニック関数を差し替えます。シグネチャは `int(lua_State*)` です（パニックの扱いは[エラーと安全性](errors-safety.md#panic)）。`memory_used()` は、その状態が使っているメモリをバイトで返します。`collect_garbage()` は、ガベージコレクターを走らせます。参照が残っているものは、解放されません。

## 実行の流れ {#flow}

実行の流れを整理します。

1. `sol::state` を作る。既定のハンドラーが入る。
2. `open_libraries` で、必要な標準ライブラリを開く。
3. `script`（または `load` してから呼ぶ）で、コードを実行する。失敗の扱いはハンドラーかチェックで決める。
4. C++ 側で `lua["名前"]` を通じて、変数や関数をやり取りする。
5. スコープを抜けると、`sol::state` が Lua の世界を閉じる。その前に、`sol::object` などの参照型を破棄する。

## よくあるミス {#mistakes}

??? failure "`state_view` なのにパニックの挙動が既定と違う"
    `state_view` は既定のハンドラーを設定しません。必要なら `set_default_state` を呼びます。ただし、既存のパニックハンドラーが上書きされる点に注意します。

??? failure "環境を渡したのに `print` が使えない"
    環境が空だと、グローバルの `print` は見えません。第 3 引数にフォールバックとして `lua.globals()` を渡します。

??? failure "バイトコードを別の版の Lua で読もうとして失敗する"
    バイトコードは Lua の版とビルドに固有です。保存して持ち運ばず、同じ版の状態の間だけで使います。

## これだけ覚える {#summary}

- `sol::state` は Lua の世界を所有し、`sol::state_view` は既存の世界を包むだけ
- `open_libraries` で必要なものだけ開く。`script` は失敗の扱いを意識して書く
- `load` は実行しない。`environment` でスクリプトの見える範囲を隔離する

## 関連ページ

- [sol2（Lua の組み込み）](index.md)
- [変数とテーブル](tables.md)
- [エラーと安全性](errors-safety.md)
