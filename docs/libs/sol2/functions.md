---
title: sol2：関数
tags:
  - 外部ライブラリ
---

# sol2：関数

スクリプトが役に立つのは、C++ のゲームの機能を呼べるときです。`spawn_enemy("slime", 10, 5)` のように書けて、逆に C++ 側から `update(dt)` のような Lua の関数を毎フレーム呼べる。sol2 は、この両方向を短いコードで書けるようにします。引数と戻り値の型変換も、自動です。

このページは、公式ドキュメントの tutorial の functions と、「functions」の章、API の `function`・`protected_function`・`overload`・`resolve`・`c_call`・`variadic_args`・`variadic_results`・`as_args`・`as_returns`・`this_state`・`policies`・`protect`・`tie` を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [変数とテーブル](tables.md)（`lua["名前"]` とプロキシ）

## C++ の関数を Lua に渡す {#bind}

自由関数を Lua に結び付ける書き方は 3 つあり、どれも同じ結果になります。

```cpp
std::string my_function(int a, std::string b) {     // 例: b の後ろに 'D' を a 個足す
  return b + std::string(a, 'D');                   // 引数の順序は (個数, 文字)
}

lua["my_func"] = my_function;                       // 代入
lua.set("my_func", my_function);                    // set
lua.set_function("my_func", my_function);           // set_function（関数であることを明示）
```

```lua
print(my_func(1, 'Da'))                             -- "DaD"
```

引数と戻り値の変換は、sol2 が自動で行います。ラムダや、`operator()` を持つ構造体も渡せます。ラムダを `set` で渡すと、同じシグネチャのラムダが衝突することがあります（コンパイラが一意な型名を付けない場合）。公式は、ラムダには常に `set_function` を使うことを勧めています。呼び出しの演算子が検出できる呼び出し可能オブジェクトは、sol2 2.18.2 以降なら `lua["f"] = obj;` でも関数として結び付きますが、`set_function` か `sol::as_function` で意図を明示するほうが確実です。

ラムダの戻り値は、返り型を書かなければ値に「崩れ」ます。参照を返したいなら、`decltype(auto)` か、`-> test&` のように型を書きます。

### メンバー関数 {#member}

```cpp
struct my_class {
  int a = 0;
  explicit my_class(int v = 0) : a(v) {}
  int func() { return ++a; }                        // 増やして返す
};

// インスタンスを一緒に渡す。Lua 側は引数なしで呼べる
lua.set_function("my_class_func", &my_class::func, my_class());
// インスタンスは渡さない。Lua が第 1 引数として渡す
lua.set_function("my_class_func_2", &my_class::func);
```

```lua
print(my_class_func())                              -- 1
print(my_class_func())                              -- 2（同じインスタンスが増え続ける）
obj = my_class.new(24)                              -- usertype を登録済みの場合
print(my_class_func_2(obj))                         -- 25
```

1 つ目の書き方では、インスタンスが関数の中に保持されます。2 つ目は、呼ぶたびに対象を渡します。メンバー変数も、同様に関数として結び付きます。ただし、クラスを見せる目的なら、[ユーザー型](usertypes.md)で登録するほうが `obj.a` のように自然に書けます。

### テンプレート関数 {#template}

テンプレートは、実体化してからでないと渡せません。テンプレート引数を全部書きます。

```cpp
template <typename A, typename B>
auto my_add(A a, B b) { return a + b; }

lua["my_add"] = my_add<int, int>;                   // 実体化した版を渡す

// 複数の実体化を、1 つの名前にまとめる
lua["my_combine"] = sol::overload(my_add<int, int>, my_add<std::string, std::string>);
```

既定引数は、オーバーロードを自動では作りません。`int func(int a = 20)` は、引数が 1 つの関数として登録されます。引数なしでも呼べるようにしたいなら、`sol::overload` で明示します。

## Lua の関数を C++ から呼ぶ {#call}

```lua
function f(a)
  return a + 5
end
```

```cpp
lua.script_file("f.lua");
int r1 = lua["f"](30);                              // その場で呼ぶ。35
sol::function f = lua["f"];                         // 取り出して、保持する
int r2 = f(20);                                     // 25
```

`sol::function` は、実は `unsafe_function` の別名です。結果の取得も、エラーの検査もしないで、成功すると決め打ちします。速い代わりに、エラーでパニックを起こします。`SOL_SAFE_FUNCTION` や `SOL_ALL_SAFETIES_ON` を有効にすると、`sol::function` の既定が `protected_function` に変わります。

戻り値の型を指定するには、`f.call<int>(20)` か `f(sol::types<int>(), 20)` と書きます。`std::function<int(int)> g = f;` のように、`std::function` へ変換することもできます。

`unsafe_function_result`（`function_result`）を `auto` で変数に保存してはいけません。この型は、戻り値がスタックの一番上にあると仮定して、デストラクターで取り除きます。保存して他のスタック操作を挟むと、見つけにくいバグになります。`protected_function_result` は保存して構いません。

### protected_function {#protected}

Lua のスクリプトは、書き間違いで簡単に失敗します。失敗を受け取るなら `sol::protected_function` です。

```cpp
sol::protected_function f = lua["f"];
f.error_handler = lua["handler"];                   // エラー時に呼ばれる Lua の関数

sol::protected_function_result result = f(-500);    // f が負の値でエラーを起こす場合
if (!result.valid()) {                              // 失敗したか
  sol::error err = result;                          // エラーメッセージを取り出す
  std::cout << err.what() << "\n";                  // 例: "Handled this message: negative number detected"
}
```

`protected_function` は、Lua のエラーと C++ の例外を両方とも捕まえます。コンストラクターに、ハンドラーを渡す形もあります（`sol::protected_function f(lua["f"], lua["handler"])`）。ハンドラーは、コンストラクターの時点で決まりますが、`error_handler` メンバーは後から書き換えられ、最後の値が使われます。

ハンドラーは、文字列を 1 つ受けて文字列を 1 つ返す関数です。C++ の関数をハンドラーにするなら、引数と戻り値を `std::string` にします。例外が有効なら、sol2 が例外の `what()` を文字列にしてハンドラーへ渡します。既定のハンドラーは `get_default_handler()` で得られ、`set_default_handler` で変えられます。`sol::state` を作ると、トレースバックを作る既定のハンドラーが入ります。

エラーの受け方には、もう 1 つあります。`sol::optional<T>` で結果を受ければ、成功か失敗かだけを、メッセージなしで確かめられます。

注意点があります。`protected_function` は、失敗したスクリプトの読み込みや実行まで守るものではありません。そのような失敗にはパニックハンドラーが必要です（[エラーと安全性](errors-safety.md)）。`protected_function_result` は、デストラクターで戻り値をスタックから取り除きます。その下の項目を `lua_remove` で消すような操作は、できません。

## 複数の戻り値 {#multiple}

Lua の関数は、複数の値を返せます。

```lua
function f(a, b, c)
  return a, b, c
end
```

```cpp
std::tuple<int, int, int> t = lua["f"](100, 200, 300);   // 全部を tuple で受ける

int a, b;                                            // 宣言は、別々の文で書く
std::string c;
sol::tie(a, b, c) = lua["f"](100, 200, "bark");      // 既存の変数に展開する
```

`sol::tie` を使います。標準の `std::tie` は、`sol::function_result` との組み合わせで、ぶら下がる参照を作ることがあります。`using namespace sol;` していても、`sol::tie` と修飾して書きます。

C++ の関数から複数の値を返すには、`std::make_tuple` を返します。

```cpp
lua["g"] = [](int a, int b, sol::object c) {
  return std::make_tuple(a, b, c);                   // 3 つの戻り値になる
};
```

Lua の側では、`x, y, z = g(1, 2, "meow")` で受けられます。戻り値の数が実行のときまで決まらない場合は、`sol::variadic_results` を使います。これは `std::vector<sol::object>` を継承した型で、値を追加して返します。コンテナの要素を、複数の戻り値に広げたいなら `sol::as_returns(container)` です。`begin` と `end` を持つコンテナを受け取り、各要素を別々の戻り値にします。

```cpp
lua.set_function("f", []() {
  std::set<std::string> results{"arf", "bark", "woof"};
  return sol::as_returns(std::move(results));        // 3 つの戻り値になる
});
// lua: v1, v2, v3 = f()   -- "arf", "bark", "woof"（set なので辞書順）
```

逆向きの `sol::as_args(container)` は、コンテナの要素を、関数呼び出しの別々の引数に広げます。

```cpp
std::vector<int> v{3, 4};
sol::function f = lua["f"];                          // f(a, b, c, d) を想定
f(1, 2, sol::as_args(v));                            // f(1, 2, 3, 4) と同じ
```

## 何でも受ける・何でも返す {#any}

`sol::object` は、引数にも戻り値にも使える、型を問わない入れ物です。`sol::this_state` は、呼ばれた Lua の状態を得る引数です。

```cpp
lua["fancy"] = [](sol::object a, sol::object b, sol::this_state s) -> sol::object {
  sol::state_view lua(s);                            // 呼び出し元の状態を包む
  if (a.is<int>() && b.is<int>()) {
    return sol::make_object(lua, a.as<int>() + b.as<int>());   // 両方 int なら合計
  }
  if (a.is<bool>()) {
    double d = b.as<double>();
    return sol::make_object(lua, a.as<bool>() ? d * 3 : d);    // 真なら 3 倍、偽ならそのまま
  }
  return sol::make_object(lua, sol::lua_nil);        // それ以外は nil
};
```

`fancy(1, 2)` は 3、`fancy(false, 2.5)` は 2.5、`fancy(true, 5.5)` は 16.5 です。`sol::this_state` は、Lua 側から見えない引数です。引数の数に数えず、引数リストのどこに置いてもよく、Lua の側は気にしません。

```cpp
lua.set_function("bark", [](sol::this_state s, int a, int b) {
  lua_State* L = s;                                  // 生の lua_State* に変換できる
  return a + b + lua_gettop(L);                      // lua_gettop は、積まれている引数の数（2）
});
```

`bark(2, 2)` は 2 + 2 + 2 で 6 を返します。`this_state` の位置を引数の最後に動かしても、結果は同じです。

### 可変長の引数 {#variadic}

`sol::variadic_args` は、「その位置とそれ以降の引数全部」を表す透過的な引数です。引数の数に数えないので、引数リストのどこにでも置けます。`begin()`・`end()` を持ち、各要素は欲しい型へ暗黙に変換されます。

```cpp
lua["add_all"] = [](int a, sol::variadic_args va, int b) {   // va は a の後ろ全部（b も含む）
  int total = a;
  for (int v : va) total += v;                       // 各要素を int として足す
  return total;
};
```

注意点は、`variadic_args` の後ろに引数を書いても、その分の引数は、`variadic_args` の側に含まれることです。上の例の `b` は「必須の最後の引数」として働き、`va` の中にも入っています。`add_all(25, 25)` は `a = 25` と `va = [25]` なので 50 になります。1 つしか渡さなければ、必須の `b` が足りずエラーです。

引数を後で使うために保存するなら、`std::vector<sol::object>` にコピーします。`sol::as_args` で、あとから呼べます。

```cpp
std::vector<std::function<void()>> deferred;
lua["defer"] = [&deferred](sol::function fn, sol::variadic_args va) {
  std::vector<sol::object> saved(va.begin(), va.end());     // 引数を、型を問わず保存
  deferred.push_back([fn, saved]() { fn(sol::as_args(saved)); });
};
```

`sol::variadic_args(L, 3)` のように、スタックの位置を指定して作ることもできます。位置 3 から始まるので、最初の 2 つの引数は飛ばされます。`f(1, 2, 3, 4)` なら `3 + 4 = 7` です。

## オーバーロード {#overload}

Lua には関数のオーバーロードがありません。`sol::overload` は、複数の C++ 関数を 1 つの名前に束ね、Lua の引数の型と数で振り分けます。

```cpp
struct pup {
  int barks = 0;
  void bark() { ++barks; }
  bool is_cute() const { return true; }
};
void ultra_bark(pup& p, int n) { for (int i = 0; i < n; ++i) p.bark(); }
void picky_bark(pup& p, std::string s) { if (s == "bark") p.bark(); }

lua.set_function("bark", sol::overload(
    ultra_bark,                                      // bark(pup, int)
    []() { return "the bark from nowhere"; }));      // bark() 引数なし

lua.new_usertype<pup>("pup",
    "is_cute", &pup::is_cute,
    "bark", sol::overload(&pup::bark, &picky_bark)); // メンバーと自由関数を 1 つの名前に
```

```lua
barker = pup.new()
barker:bark()               -- 引数なし。pup::bark（+1）
barker:bark("meow")         -- picky_bark（変化なし）
barker:bark("bark")         -- picky_bark（+1）
bark(barker, 20)            -- ultra_bark（+20）
print(bark())               -- ラムダの戻り値を表示
```

振り分けは、**先に登録したものが先に選ばれる**方式です。複数の候補が同じ引数を受け付けるなら、先頭のものが選ばれます。末尾に `sol::variadic_args` を取る関数を置くと、「何でも受ける」受け皿になります。

sol2 は、引数の数が合わない候補を最初に除外します。そのため、実行のときの費用は、「同じ引数の数を持つオーバーロードがいくつあるか」でほぼ決まります。

オーバーロードの区別には、2 つの制約があります。整数と浮動小数点の違いは、`SOL_SAFE_NUMERICS` を有効にしなければ見分けられません。また、数値と文字列の自動変換は、オーバーロードの中では起きません（`SOL_STRINGS_ARE_NUMBERS` で変えられます）。

### sol::resolve で C++ のオーバーロードを選ぶ {#resolve}

C++ にオーバーロードされた関数があるとき、`&overloaded` のようには、どの版か決まらず渡せません。`sol::resolve` に、欲しいシグネチャを渡します。

```cpp
int overloaded(int x);
int overloaded(int x, int y);
int overloaded(int x, int y, int z);
struct thing {
  int overloaded() const;
  int overloaded(int x);
  int overloaded(int x, int y);
  int overloaded(int x, int y, int z);
};

lua.set_function("a", sol::resolve<int(int)>(overloaded));
lua.set_function("b", sol::resolve<int(int, int)>(overloaded));
lua.set_function("c", sol::resolve<int(int, int, int)>(&thing::overloaded));   // メンバー
lua.set_function("d", sol::resolve<int() const>(&thing::overloaded));          // const は末尾
```

`const` のメンバー関数は、シグネチャの**末尾**に `const` を付けます。付け忘れると、コンパイラーがエラーを出します。`sol::resolve` は、テンプレートの版と非テンプレートの版が同じ名前で混ざっていると失敗します。その場合は、`static_cast` で関数ポインターの型を明示します。メンバー関数なら、`const`・`volatile`・参照修飾も正確に書きます。

### sol::c_call {#c-call}

`sol::c_call` は、関数をコンパイル時に埋め込んだ、生の `lua_CFunction` を作ります。呼び出しの速さを優先する代わりに、書き方が読みにくくなります。

```cpp
int f1(int a) { return a; }
int f2(int a, int b) { return a + b; }

lua["h"] = sol::c_call<decltype(&f2), &f2>;          // 型と関数を並べて渡す
lua["f"] = sol::c_call<sol::wrap<decltype(&f2), &f2>, sol::wrap<decltype(&f1), &f1>>;   // オーバーロード
```

複数の関数をまとめてオーバーロードにするには、それぞれを `sol::wrap` で包みます。結果は `lua_CFunction` なので、Lua の C API にも渡せます。公式は、`decltype(&name), name` を、プロジェクトのマクロにまとめることを勧めています。

## 呼び出しの詳細な制御 {#policies}

### sol::policies {#policy}

`sol::policies` は、呼び出しから戻る直前に、Lua のスタックを書き換える低レベルの仕組みです。luabind の「return reference to」や「dependency」に相当します。

```cpp
lua["set_name"] = sol::policies(&Player::SetName, sol::returns_self());
```

組み込みのポリシーは、次のとおりです。

`sol::returns_self()` は、スタックの 1 番の値（メンバー関数なら `self`）を、そのまま戻り値にします。同じ C++ のメモリを指す別の userdata を作らず、元の userdata の参照をコピーするので、メモリを節約できて、元のオブジェクトの生存も保たれます。メソッドチェーン（`obj:a():b()`）を書くときに使います。

`sol::returns_self_with<2, 3>()` は、`returns_self` に加えて、引数の 2 番と 3 番を self に依存させます。

`sol::self_dependency()` は、戻り値が `self` に依存するようにします。メンバー変数への参照を返すときに、親のオブジェクトが先に消えないようにします。

`sol::stack_dependencies(target, 2, 1)` は、`target` の位置の値に、指定した位置の値を「保持する」ための隠しテーブルを付けます。

自作のポリシーも書けます。`int(lua_State*, int)` の形の呼び出し可能なものなら、ラムダでも構いません。第 2 引数は現在の戻り値の数で、戻す値の数を返します。ポリシーは userdata にしか使えず、`table::set`・`set_function`・usertype のどの登録にも使えます。

### sol::protect {#protect}

`sol::protect` は、関数やメンバー変数に、グローバルの安全確認が無効でも検査を適用します。

```cpp
struct protect_me { int gen(int x) { return x; } };
lua.new_usertype<protect_me>("protect_me", "gen", sol::protect(&protect_me::gen));
```

```lua
pm = protect_me.new()
local ok = pcall(pm.gen, "wrong argument")    -- 引数の型が違うので、エラーが pcall で捕まる
```

`protect` を付けないと、型の違う呼び出しが検査されずに通ることがあります。

### sol::yielding {#yielding}

`sol::yielding(f)` は、C++ の関数が、Lua のコルーチンへ結果を yield するように印を付けます。使い方は、関数を包んで、普通の関数と同じ場所へ結び付けるだけです。usertype の定義の中では使えません。詳しい使い方は、公式のページにも書かれていません。[コルーチンとスレッド](coroutines-threads.md)に手がかりがあります。

## 引数の受け渡しと例外 {#args}

関数の引数は、**転送参照**の規則で渡されます。受け手が明示的にコピーしない限り、コピーされません。`SOL_FUNCTION_CALL_VALUE_SEMANTICS` や `sol::is_value_semantic_for_function<T>` で、この挙動を変えられます。

コピーが安い型（`sol::table`・`sol::object`・`sol::userdata` と、`int`・`double` などの基本型）は、値で受けて構いません。それ以外の C++ の型は、`const T&` か `T&` で受けます。参照で受ければ、Lua 側の変更が C++ のデータにそのまま反映されます。ポインターの引数は `T*` にします。特に `nil` が渡るかもしれないときです。`shared_ptr` と `unique_ptr` の間の暗黙のキャストは、サポートされず、未定義の動作です。

`sol::stack_object` とその仲間は、Lua の参照ではなく、スタックの位置を直接指すので、速いです。スタックが変わると使えなくなります。`std::string` と `std::wstring` は、常にコピーします。`const char*` ならコピーしませんが、Lua のスタックが保たれていることが前提です。

### 例外の安全性 {#exceptions}

sol2 に結び付けた関数は、例外を Lua のエラーに変えるトランポリンで包まれます。例外は、`pcall` などで捕まえられます。例外は、`protected_function` が捕まえます。

例外の注意点は、2 つあります。`protected_function` 自身も、自分のトランポリンとエラーハンドラーを持ちますが、例外がそれを抜けて外へ出る場合の安全は保証されません。sol2 の API から例外が漏れたら、Lua の状態は壊れている可能性があると考えます（[エラーと安全性](errors-safety.md)）。

### 生の lua_CFunction {#raw}

シグネチャが `int(lua_State*)` の関数（ステートレスなラムダも同じ）は、生の C 関数として渡されます。この場合は、例外のトランポリンが付きません。例外を自分で捕まえなければなりません。Lua を C++ としてビルドした場合でも、例外を関数の外へ出してはいけません。Lua が認識するのは `lua_error` で起こしたエラーだけです。呼ばれた状態は `sol::this_state` で得られます。

## よくあるミス {#mistakes}

??? failure "`variadic_args` の後ろの引数を、別の引数だと思っている"
    `variadic_args` は、その位置以降の全部を含みます。後ろに書いた必須の引数の値も、その中に入ります。数えたいなら、引数の数から引きます。

??? failure "オーバーロードが、思った版を選ばない"
    先に登録した版が選ばれます。より具体的な型の版を先頭に置きます。数と文字列の区別が要るなら `SOL_STRINGS_ARE_NUMBERS` や `SOL_SAFE_NUMERICS` の設定を確かめます。

??? failure "`auto r = f(1);` と書いて、結果を持ち続けて壊れる"
    `function_result` は、スタックの状態に依存します。値は、使う型に代入して取り出します。保持したいなら `protected_function` の結果にします。

## これだけ覚える {#summary}

- 関数は `lua["名前"] = ...` か `set_function` で結び付ける。ラムダは `set_function`
- 失敗しうる呼び出しは `protected_function`。複数の戻り値は `tuple` と `sol::tie`
- オーバーロードは `sol::overload`（先に登録した版が優先）。C++ の版の選択は `sol::resolve`

## 関連ページ

- [変数とテーブル](tables.md)
- [ユーザー型（usertype）](usertypes.md)
- [エラーと安全性](errors-safety.md)
- [コルーチンとスレッド](coroutines-threads.md)
