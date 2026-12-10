---
title: sol2：基本型・参照型・走査キー
tags:
  - 外部ライブラリ
  - 3Dゲーム
---

# sol2：基本型・参照型・走査キー

sol2 を使っていると `sol::type`、`sol::reference`、`sol::stack_reference`、`sol::lua_value` といった型がサンプルの片隅に出てきます。どれも普段は意識しなくても動きますが、「`sol::table` を別のスレッドへ持ち出したい」「スタックの上で関数を直接呼びたい」「`lua["a"]["b"] = 1` が `a` が nil のせいで落ちる」といった場面で、名前を知らないと解決の糸口がつかめません。

このページは公式ドキュメントの `types`、`reference`、`stack_reference`、`lua_value`、`user`（`light<T>`・`user<T>`）、`this_environment`、`table_traversal_keys`、`compatibility` の各節をまとめて説明します。

!!! tip "ポイント"
    sol2 のあらゆる Lua の値の入れ物（`table`、`function`、`object`、`coroutine` など）は `sol::reference` を土台にしていて、値は Lua のレジストリで生かされます。スタックだけを参照する `sol::stack_*` 版は軽いですが、スタックが変わると壊れます。深いキーへ書くときは `lua[sol::create_if_nil][...]...` で途中のテーブルを自動で作れます。

!!! info "このページを読む前に"
    - [変数とテーブル](tables.md)（`sol::object` と参照型の寿命）
    - [所有権とカスタマイズ](ownership-customization.md)（`sol::stack`）

## sol::type と状態の列挙体

`sol::type` は Lua の型を表す列挙体です。値は C API の `LUA_T*` と同じ数です。

```cpp
enum class type : int {
  none, lua_nil, string, number, thread, boolean,
  function, userdata, lightuserdata, table,
  poly,        // 「まだ型を確かめていない」ことを表す印。ふつうは見ない
  nil = lua_nil
};
```

`sol::type_of<T>()` は C++ の型が Lua のどの型に対応するかを返します。`sol::type_of(L, index)` はスタックの位置の値の型を返します。`sol::type_name(L, t)` は型の名前（`"number"` など）を文字列で返します。`sol::lua_type_of<T>` はその対応を決める特性で、既定は `type::userdata` です。独自の型を数や文字列として扱わせたいときは、これを特殊化します（[所有権とカスタマイズ](ownership-customization.md)）。

関数の呼び出しや読み込みの結果を表す列挙体が 4 つあります。

`sol::call_syntax` は関数が `obj.func(...)`（`dot`）と `obj:func(...)`（`colon`）のどちらで呼ばれたかです。コロン呼び出しでは最初の引数に `obj` が渡されるので、メンバー関数の定義で食い違うとずれが起こります。

`sol::call_status` は `sol::protected_function` や `sol::coroutine` の呼び出しの結果です。`ok`、`yielded`（コルーチンが一時停止）、`runtime`（実行時エラー）、`memory`、`handler`（エラー ハンドラー自体のエラー）、`gc` があります。`sol::thread_status` は Lua のスレッドの状態で、同じ値に `dead` が加わります。`dead` はスタックに何もなく何も実行していないスレッドです。`sol::load_status` は `load` 系の結果で `ok`、`runtime`（構文エラー）、`memory`、`gc`、`file`（ファイルが読めない）です。

```cpp
sol::load_result lr = lua.load("return 1 +");              // 構文エラーのコード
if (!lr.valid()) {
  sol::load_status st = lr.status();                       // load_status::runtime
  sol::error err = lr;                                     // 理由の文字列を取り出す
}
```

### nil・non_null・types

`sol::lua_nil`（別名 `sol::nil`）は Lua の `nil` を表す定数です。`sol::object` やプロキシと `==` で比べられます。`sol::non_null<T*>` は `stack::get<non_null<T*>>` で使うタグ型で userdata のポインターを取るときの nil の確認を省きます。確実に nil でない場合の速度の工夫です。

`sol::types<Args...>` は中身を持たない型のリストで、sol2 のあちこちで「この型の組」を指すために使います。`std::tuple` のように値は持ちません。

### 添字を指定する型

`sol::reference` などのコンストラクターへ渡す添字は、`int` のほかに 4 つの型で意味を指定できます。`sol::raw_index` は負でもそのまま C API へ渡します。`sol::absolute_index` は先に `lua_absindex` で先頭からの位置に直します。`sol::ref_index` はレジストリの参照番号として扱います。`sol::upvalue_index` はアップ値の位置です。`sol::userdata_value` と `sol::light_userdata_value` は 2 種類の `void*`（フル userdata とライト userdata）を区別するための包みです。

## sol::reference

`sol::reference` は Lua の値を 1 つレジストリに置いて生かしておく型です。`sol::table`、`sol::function`、`sol::coroutine`、`sol::thread`、`sol::object`、`sol::userdata` はすべてこれを土台にしています。「ある値をスクリプトの外で長く持ち続けたい」ときに直接 C++ のオブジェクトへのポインターを取るよりも、`reference`（や `object`）で持っておいて必要なときに `obj.as<T>()` で取り出すほうが、公式も勧めています。

```cpp
sol::reference ref(L, -1);               // スタックの一番上の値をレジストリに登録して持つ
ref.push();                              // 持っている値をスタックに積む（戻り値は積んだ数。ふつう 1）
int id = ref.registry_index();           // レジストリ内の参照番号
bool ok = ref.valid();                   // nil でなく、何かを指しているか（explicit bool と同じ）
sol::type t = ref.get_type();            // 指している値の Lua の型
lua_State* st = ref.lua_state();         // この参照が属する lua_State
```

コンストラクターは次の形です。

```cpp
reference(lua_State* L, int index = -1);      // スタックの値をレジストリに登録して参照を作る
reference(lua_State* L, lua_nil_t);           // nil を指す参照
reference(lua_State* L, absolute_index i);    // 添字の解釈を指定する版
reference(lua_State* L, raw_index i);
reference(lua_State* L, ref_index i);         // すでにレジストリにある値を指す参照
template <typename Object> reference(Object&& o);
template <typename Object> reference(lua_State* L, Object&& o);
```

最後の 2 つの形は既存の参照型から作ります。後ろの形は `lua_xmove` の安全装置を内蔵していて、ある値を別のスレッド（またはメインのスレッド）に固定（pin）できます。

```cpp
sol::reference pinned(state, other_reference);   // other_reference の値が、state のスレッドにも存在するようにする
pinned = sol::lua_nil;                           // 固定を解いて、lua_State も空にする
```

固定の解除（`= sol::lua_nil`）は `sol::function`・`sol::protected_function`・`sol::thread`・`sol::object`・`sol::table` など派生型すべてで同じように使えます。コルーチンやスレッドをまたいで値を渡すときの考え方は、[コルーチンとスレッド](coroutines-threads.md)にあります。

比較は `==` と `!=` で Lua の `lua_compare` による値の等しさです。同じ値を指す別々の参照は等しいと判定されます。

### sol::stack_reference

`sol::stack_reference` はレジストリを使わずスタックの位置だけを持つ型です。API は `sol::reference` と同じで `sol::stack_table`・`sol::stack_function`・`sol::stack_protected_function`・`sol::stack_userdata`・`sol::stack_object` などの派生型もあります。コピーの時にレジストリを触らないぶん軽くなります。

ただし、値を固定しません。スタックが縮んだり手前に値が積まれたりすると、`stack_reference` が指す先は別の値に変わってしまいます。関数の中で受け取ってすぐに使い終える限定的な場面向けです。受け取った値を関数の外へ持ち出すときは、`sol::reference` 系を使います。

`sol::stack_aligned_function` はスタック専用の型です。呼ぶ前に関数自身をスタックへ積み直す動作を省きます。関数が目的の位置にすでにありその上に引数が積んである前提で、そのまま呼び出します。

```cpp
sol::state lua;
lua.script("function func(a, b) return (a + b) * 2 end");

sol::reference func_ref = lua["func"];
func_ref.push();                                   // 関数をスタックに積む（C API の世界へ入る）

lua_State* L = lua.lua_state();
sol::stack_aligned_unsafe_function func(L, -1);    // スタックの一番上の関数を指す（保護なし版）
lua_pushinteger(L, 5);                             // 引数 1 を C API で積む
lua_pushinteger(L, 6);                             // 引数 2

int result = func(sol::stack_count(2));            // 上から 2 個を引数として呼ぶ
// result == 22。呼んだあとのスタックは釣り合っている（lua.stack_top() == 0）
```

`sol::stack_count(n)` にスタックの上から何個を引数にするかを渡します。このコードは公式のサンプル `stack_aligned_function.cpp` を日本語のコメントで書き直したものです。`lua_load` を自分で呼ぶ `lua_CFunction` の中で動く、といった既存の C API のコードと混ぜるときに使います。

`sol::stack_aligned_protected_function` では `sol::stack_count` を使ってはいけません。既定の動作がエラー ハンドラー（`get_error_handler`）が有効な値かを調べて、あればスタックに積んでから呼び出す準備をするので、スタックの形が変わってしまうからです。公式はハンドラーをスタック上の参照として渡す専用の別名 `sol::stack_aligned_stack_handler_protected_function` を用意しています。この型の細かい使い方はここでは取り上げません。

## sol::lua_value と array_value

`sol::lua_value` は何でも入る値を C++ の初期化子リストで書くための型です。テーブルや配列の記述を C++ のコードの中で簡単にしたいときに使います。内部でスレッド ローカルな `lua_State*` を使うので、`sol::state` を作ると自動で準備されます（手動でも設定できます）。

```cpp
sol::state lua;
lua.open_libraries(sol::lib::base);

sol::lua_value lv_int(lua, 56);                                  // 数
sol::lua_value lv_array(lua, {1, 2, 3, 4, 5});                   // 配列（添字 1〜5 のテーブル）
sol::lua_value lv_map(lua, {{"bark bark", "meow hiss!"},         // 組の列はキーと値のテーブル
                            {3, 4},
                            {":D", 6}});
sol::lua_value lv_mixed(lua, sol::array_value{1, my_type(2), 3});   // 型が混ざる配列は array_value で明示する
sol::lua_value lv_nested(lua, sol::array_value{1, 3,
                         sol::array_value{5, 6, "8"}});             // 入れ子の配列
```

`sol::array_value` は「これは組の列（キーと値）ではなく、値の並びだ」と区別するための型です。`{ {"a", 1}, {"b", 2} }` のような書き方はキーと値の組のリストとして解釈されます。値の並びを渡したいときは `array_value` で包みます。安全性と速度を少し犠牲にして、手軽さを得る設計だと公式は述べています。

## sol::user と sol::light

`sol::user<T>` と `sol::light<T>` は `sol::usertype<T>` の仕組みを使わずに最小の手間で 1 つの値を Lua に預け、1 つの値を取り出すための型です。メタテーブルも登録も要りません。

```cpp
lua["u"] = sol::make_user(my_struct{...});     // my_struct の値を userdata として Lua へ入れる
lua["p"] = sol::make_light(&my_struct_object); // ポインターをライト userdata として入れる

// 取り出し方の例は公式の文書にない。sol::user<T> は T& と T* へ暗黙に変換できるとだけ書かれている
sol::user<my_struct> u = lua["u"];                        // この書き方は未確認
```

`user<T>` はフル userdata（Lua が確保したメモリにコピー）、`light<T>` はライト userdata（ポインターだけ）です。どちらも `T*` と `T&` へ暗黙に変換できます。メンバー関数を Lua から呼びたいなら `sol::usertype<T>` を使います（[ユーザー型](usertypes.md)）。

## sol::this_environment

`sol::this_state` と同じく Lua からは見えない引数で「いまこの関数を呼び出した Lua の側の環境」を受け取れます。呼び出し元がどのスクリプトかどの環境かを知りたいときに使います。呼び出し元の行や関数名のようなデバッグ情報までは取れません（それは Lua のデバッグ API で、sol2 は完全にはラップしていません）。

```cpp
void env_check(sol::this_state ts, int x, sol::this_environment te) {
  if (!te) {                                       // 環境を持たない呼び出しなら、bool への変換が false になる
    return;
  }
  sol::environment& env = te;                      // 環境へ暗黙に変換できる
  sol::state_view lua = ts;
  sol::environment freshenv = lua["freshenv"];
  bool is_same_env = (freshenv == env);            // 呼び出し元の環境が、登録しておいたものと同じか
}

sol::state lua;
sol::environment freshenv(lua, sol::create, lua.globals());   // グローバルを引き継ぐ、新しい環境
lua["freshenv"] = freshenv;
lua.set_function("f", env_check);                  // Lua からは f(25) の形で呼ぶ（引数は 1 つ）
lua.script("f(25)", freshenv);                     // freshenv の中でスクリプトを実行する
```

`sol::this_state` や `sol::this_environment` は Lua から渡す引数の数に数えられません。ここでは Lua 側で `f(25)` と 1 引数で呼んでいます。複数の隔離された環境で同じ C++ 関数を呼ばせ環境ごとに別の挙動を取らせる、という使い方の入口です（サンドボックスの作り方は [Lua の世界と実行](state.md)）。

## 走査キー: create_if_nil・update_if_empty・override_value

テーブルの深いキーに書くとき途中のテーブルが nil だと `lua["a"]["b"] = 1` は落ちます（`nil` の添字参照）。sol2 は 3 つの特別なキーを用意していて、走査の先頭に渡すと途中で作るかどうかを選べます。

`sol::create_if_nil` は途中が `nil` ならテーブルを作りながら進みます。`sol::update_if_empty` は連鎖の最後の値が空のときだけ更新します（すでに値があれば書き換えません）。`sol::override_value` は連鎖の途中にあるものを値でもテーブルでも上書きしながら進みます。

```cpp
sol::state lua;
lua.open_libraries(sol::lib::base);

// lua["sf"]["value"] = 256;                     // sf が nil なので、ここでは落ちる
lua[sol::create_if_nil]["sf"]["value"] = 256;    // sf を新しいテーブルとして作ってから value を入れる

lua.script("assert(sf.value == 256)");           // Lua からも読める
```

3 つとも読み出しにも書き込みにも使えると公式は述べています。名前空間を段階的に作る設定値の既定値だけを入れる（`update_if_empty`）、といった使い方があります。`update_if_empty` と `override_value` の細かい動作は公式のサンプルを読めておらずここでは説明しません。

## 互換性ヘッダー（compatibility）

Lua 5.1 と LuaJIT には、5.2 と 5.3 以降の API が足りません。sol2 は内部の `compatibility` ヘッダーで、足りない API を補っています。Lua 本体と KeplerProject の `lua-compat` リポジトリの MIT ライセンスのコードを一部含みます。内部用で公式も詳しい文書は用意していません。

すでに自分のプロジェクトに同じ互換層があって、再定義エラーが出るときは `sol.hpp` を含める前に `#define SOL_NO_COMPAT 1` を書くかコマンド ラインで渡します。これで sol2 の互換層が無効になります。足りない互換機能を見つけたら、公式の Issue に報告するよう案内されています。

## 読んでいない範囲

公式の `api` の下の節のうちこのページと既存のページで扱っていないのは、`usertype` の全メンバーの詳細、`proxy`、`object`、`optional` の全メンバーの一覧などです。それらは既存のページ（[変数とテーブル](tables.md)、[ユーザー型](usertypes.md)）で使い方の範囲に絞って書いています。

## 関連ページ

- [sol2（目次）](index.md)
- [変数とテーブル](tables.md)
- [所有権とカスタマイズ](ownership-customization.md)
- [コルーチンとスレッド](coroutines-threads.md)
- [Lua の世界と実行](state.md)

## 参考資料

- sol2 公式ドキュメント（`documentation/source/api` の `types.rst`、`reference.rst`、`stack_reference.rst`、`lua_value.rst`、`user.rst`、`this_environment.rst`、`table_traversal_keys.rst`、`compatibility.rst`）: <https://github.com/ThePhD/sol2/tree/develop/documentation/source/api>
- 公式のサンプル `examples/source/stack_aligned_function.cpp`、`lua_value.cpp`、`table_create_if_nil.cpp`、`environment_snooping.cpp`: <https://github.com/ThePhD/sol2/tree/develop/examples/source>

develop ブランチの `.rst` とサンプルの該当部分を読んで書きました。`update_if_empty` と `override_value` の個別のサンプル、`sol::user` の `make_user` の細かい引数は読んでいません。このページのコードは公式のサンプルを書き直したものを含みコンパイルしていません。
