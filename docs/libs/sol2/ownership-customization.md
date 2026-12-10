---
title: sol2：所有権とカスタマイズ
tags:
  - 外部ライブラリ
---

# sol2：所有権とカスタマイズ

C++ のオブジェクトを Lua に渡したとき「誰が消すのか」「いつまで生きているのか」が曖昧だと、リークやぶら下がりのバグになります。さらに、自分のゲームの型（座標や色など）を Lua のテーブルではなく数値の並びとして自然に受け渡したいこともあります。

このページは公式ドキュメントの tutorial の「ownership」「adding your own types」と、API の `stack`・`unique_usertype_traits`・「customization traits」を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [ユーザー型（usertype）](usertypes.md)（userdata のメモリの配置）
    - [関数](functions.md)（引数の受け渡し）

## オブジェクトの所有権 {#ownership}

sol2 は既定では安全ですが、いくつかの書き方はぶら下がりとリークを生みます。

### Lua の値への参照 {#object-ownership}

`sol::object` や `sol::reference` を持つとその Lua の値を保持できます。

```cpp
lua["obj"] = "an object";
sol::object keep_alive = lua["obj"];                 // 参照を保持する
lua.script(R"(
  obj = nil
  function say(a) print(a) end
)");
lua.collect_garbage();                               // ガベージコレクションを走らせる
lua["say"](lua["obj"]);                              // obj は nil。nil が表示される
std::string s = keep_alive;                          // 参照が生きているので、値は残っている
lua["say"](keep_alive);                              // もう一度 Lua に渡せる
```

`obj = nil` にしても `keep_alive` が参照を持つ限り文字列は回収されません。

重要な約束があります。`sol::object`・`sol::reference`・`sol::table`・`sol::userdata` などの全部の参照型は、**`sol::state` より先に破棄**します。そうでなければ解放済みの Lua の状態を指して、未定義の動作になります。クラスのメンバーに参照型を持つならその順序に気をつけます（メンバーの宣言順が、破棄の逆順になることを使います）。

### ポインターの所有権 {#pointer-ownership}

生ポインターは指す先を所有しないので、sol2 はそれを `delete` しません。次の書き方はリークになります。

```cpp
lua["f"] = []() { return new my_type(); };          // 誰も delete しない
lua.set("x", new my_type());                        // 同様
```

勧められる書き方は次のとおりです。

```cpp
lua["f"] = []() { return std::make_unique<my_type>(); };   // unique_ptr を返す。Lua が所有する
lua["g"] = []() { return std::make_shared<my_type>(); };   // shared_ptr も同様
lua["h"] = []() { return my_type(); };                      // 値で返す（コピーかムーブ）
auto sp = std::make_shared<my_type>();
lua.set("shared", sp);                                      // 所有が共有される
```

`static` なオブジェクトの生ポインターは Lua の使う間ずっと生きているなら構いません。

`nullptr` を返したときは `nil` が押されるので、ぶら下がる値にはなりません。それでもポインターを返すラムダが生の `nullptr` を返すのは、よくない習慣です。`std::nullptr_t` か `sol::lua_nil` を返すか空の `unique_ptr` や `shared_ptr` を返す（これも `nil` になります）ように、明示します。`lua.set("x", nullptr)` や代入で値を `nullptr` にするのは問題ありません。値は `nil` になり他に参照がなければ、あとのガベージコレクションで回収されます。

### 一時的な（プロキシの）オブジェクト {#ephemeral}

`function_result`・`protected_function_result`・`load_result`・`stack_reference` は Lua のスタックの状態に依存します。コンストラクターとデストラクターが、スタックを操作します。これらを C++ の関数から返すのは安全ではありません。安全に返すには実装に依存する注意深い扱いが必要です。1 つの C++ 関数の中で、複数のロード結果や関数の結果を扱うときは、特に注意します。返したいなら先に `sol::object` のような持続する型に変換します。

要約すると C++ のオブジェクトを渡すときは、スマートポインターか値を使い Lua の参照は sol2 のハンドル型で持たせ、`sol::state` の前に全部破棄しスタックに依存する結果型を返さないことです。

## 独自の型を Lua の値にする {#customization}

sol2 は既定では C++ の `struct` や `class` を userdata として扱います。これを変えて自分の型を Lua の普通の値（数や真偽値）へ変換することもできます。カスタマイズ点は 4 つで `sol_lua_check`・`sol_lua_get`・`sol_lua_push`・`sol_lua_check_get` です。どれもテンプレートや関数のオーバーロード（ADL）で上書きします。

例として `int` と `bool` を持つ型を Lua の 2 つの値として受け渡します。

```cpp
struct two_things { int a; bool b; };

// 型の確認: スタックの index から 2 つの値が、int と bool か
template <typename Handler>
bool sol_lua_check(sol::types<two_things>, lua_State* L, int index,
                   Handler&& handler, sol::stack::record& tracking) {
  int abs = lua_absindex(L, index);                  // 負の位置を、先頭からの位置に直す
  bool ok = sol::stack::check<int>(L, abs, handler)             // 1 つ目が int
         && sol::stack::check<bool>(L, abs + 1, handler);       // 2 つ目が bool
  tracking.use(2);                                   // スタックを 2 つ使ったと報告する
  return ok;
}

// 取り出し: 2 つの値から構造体を組み立てる
two_things sol_lua_get(sol::types<two_things>, lua_State* L, int index,
                       sol::stack::record& tracking) {
  int abs = lua_absindex(L, index);
  int a = sol::stack::get<int>(L, abs);              // 1 つ目の値
  bool b = sol::stack::get<bool>(L, abs + 1);        // 次の位置の値
  tracking.use(2);
  return two_things{a, b};
}

// 押し込み: 構造体を 2 つの値として積む。
// 公式の例では、check と get と違って sol::types<T> を取らない（lua_State* が先頭）
int sol_lua_push(lua_State* L, const two_things& v) {
  int amount = sol::stack::push(L, v.a);             // 1 つ積む
  amount += sol::stack::push(L, v.b);                // もう 1 つ積む
  return amount;                                     // 積んだ数は 2
}
```

上の 3 つの関数は、公式のサンプル `examples/source/customization_multiple.cpp`（develop ブランチ）と同じ引数リストです。`sol_lua_check` と `sol_lua_get` は先頭に `sol::types<T>`（どの型の関数かを選ぶタグ）を取り、`sol_lua_push` は取らず `lua_State*` から始まります。ここを取り違えると、関数が見つからずに既定の userdata 経路へ落ちて、実行時に意図しない変換になります。使う側は特別なことをしなくて済みます。

```cpp
lua.script("function f(a, b) print(a, b) return a, b end");
sol::function f = lua["f"];
two_things r = f(two_things{24, false});             // 2 つの引数として渡され、2 つの戻り値を受ける
```

`tracking`（`sol::stack::record`）はチェックと取得が何個のスタックを消費したかの記録です。取り出したメンバーのたびに `tracking.use(...)` で報告します。次の要素は位置に 1 を足して読むので、位置の計算を間違えないようにします。入れ子の型では `tracking.last` が直前のチェックか取得の消費数で、`stack::check` の後に元の位置に `tracking.last` を足して進めます。

注意点がいくつかあります。

押す側だけを特殊化すると押せるけれども取り出せない型になります。Lua から返す型には `getter` と `checker` を Lua へ送る型には `pusher` を特殊化します。`sol::lua_size` の特性は対応する向きごとに特殊化します。ただし、押す値がちょうど 1 つなら既定でそう仮定されます。

チェッカー・ゲッター・プッシャーは `T` と `T*` を別の型として扱います。`T*` のチェッカーは `T` のチェッカーに転送しますが、`T*` のゲッターは `T` のゲッターに転送しません。ポインターの意味づけが必要なら両方を特殊化します。

`sol::lua_value` や `std::string` 以外の文字列型（公式の例では wxString）を押す特殊化も同じ仕組みで書けます。

## sol::stack 名前空間 {#stack}

`sol::stack` は Lua のスタックを直接扱う低レベルの層です。公式はインターフェースが十分に文書化されておらず版の間で変わりうるとしています。拡張点を上書きすると sol2 の安全の保証が弱まることがあります。

構造体は 2 つあります。`record` は取得とチェックのたびの消費数を持ちます（`last` は直前の操作が取った数、`used` は合計、`use(count)` で報告）。`probe` は `probe_get_field` の結果で `success`・たどれた段数の `levels`・`bool` への変換を持ちます。

主な関数を挙げます。`get` は位置の値を取ります。パニックするエラーハンドラー付きで、`sol::optional` で包めば型が合わなくても投げません。`check` は位置の値の型を確かめます。失敗するとハンドラーが呼ばれます。`check_get` は安全に取得して `optional` で返します。`SOL_ALL_SAFETIES_ON` では `get` がより厳しいハンドラー付きのこの経路へ切り替わります。`push`・`push_reference`・`multi_push` は 1 つか複数の値を積みます。トップレベルの `const` と参照は `sol_lua_push` に着く前に取り除かれます。`tuple` は要素を左から順に積むので、複数の戻り値になります。`pop` は `sol::lua_size<T>` で決まる数だけ取り除きます。`top` はスタックの値の数です。`set_field`・`get_field`・`probe_get_field` はテーブルかグローバルのキーを設定・取得します。`call_lua` は生の C 関数を呼びます。

拡張点は `sol_lua_get`・`sol_lua_push`・`sol_lua_check` です。sol2 は数・文字列・userdata・C 関数・`std::function`・参照・標準のスマートポインターの既定の実装を持っています。`sol_lua_interop_check` と `sol_lua_interop_get` は他のライブラリの userdata を扱うためのもので、`SOL_USE_INTEROP` が必要です。外来の userdata が、すでに sol2 のメモリ配置に合っているなら要りません。

## unique_usertype_traits {#unique}

標準の `std::unique_ptr<T, D>` と `std::shared_ptr<T>` はすでに扱えます。それ以外の特別なポインターやハンドル（`boost::shared_ptr` や COM のような参照カウントの型、独自のハンドル）を扱うなら `sol::unique_usertype_traits<T>` を特殊化します。userdata として押すとき所有権と破棄の意味づけをカスタマイズします。

メンバーは次のとおりです。`type` は Lua と sol2 が扱う型（普通は指す先の `T`）です。`actual_type` は所有権を管理する実際の型です。`value` は既定が `false` で特殊化では `true` にします。`is_null(const actual_type&)` はハンドルが空かどうかです。`get(const actual_type&)` は所有しない生の `type*` を返します。

```cpp
namespace sol {
template <typename T>
struct unique_usertype_traits<boost::shared_ptr<T>> {
  typedef T type;                                    // Lua が見る型
  typedef boost::shared_ptr<T> actual_type;          // 所有権を持つ実際の型
  static const bool value = true;                    // 特別扱いを有効にする
  static bool is_null(const actual_type& p) { return p == nullptr; }
  static type* get(const actual_type& p) { return p.get(); }
};
}
```

`is_null` が `true` を返すと sol2 は空の userdata の代わりに `nil` を押します。Lua に空のハンドルを返すときに効きます。

## コンテナのカスタマイズ {#traits}

`begin` と `end` を持つのにコンテナではない型は、コンパイルエラーの原因になります。`sol::is_container<T>` と `sol::usertype_container<T>` を特殊化して扱いを変えます（[コンテナ](containers.md)）。

## 既存の Lua のコードと連携する {#interop}

すでに Lua の C API で書かれたコードがあるなら `sol::state_view` で、そこから少しずつ sol2 を足せます。sol2 のほとんどの型（`sol::table`・`sol::function`・`sol::coroutine` など）は、`lua_State*` とスタックの位置だけで作れるので、使いたい型だけを使えます。他の Lua のバインディングのライブラリと共存したいなら `SOL_USE_INTEROP` と `sol_lua_interop_check`・`sol_lua_interop_get` を使います（公式に、連携の例があります）。

## よくあるミス {#mistakes}

??? failure "`sol::object` をメンバーに持つクラスが、`sol::state` より後に破棄される"
    解放済みの Lua の状態を指して、終了時にクラッシュします。参照型のメンバーは状態より先に破棄されるように宣言順を並べます。

??? failure "`new` した生ポインターを Lua に渡して、リークする"
    sol2 は生ポインターを `delete` しません。`std::unique_ptr`・`std::shared_ptr`・値のどれかで渡します。

??? failure "カスタマイズで、`tracking.use(n)` を忘れて後続の引数がずれる"
    チェックと取得は消費したスタックの数を報告します。2 つ読むなら 2 を報告します。

## これだけ覚える {#summary}

- Lua に渡す C++ のオブジェクトは、スマートポインターか値で。生ポインターは所有されない
- `sol::object` などの参照型は `sol::state` より先に壊す。結果型（`function_result` など）は返さない
- 独自の型の変換は `sol_lua_check`・`sol_lua_get`・`sol_lua_push` を特殊化する。特別なポインターは `unique_usertype_traits`

## 関連ページ

- [ユーザー型（usertype）](usertypes.md)
- [コンテナ](containers.md)
- [エラーと安全性](errors-safety.md)
