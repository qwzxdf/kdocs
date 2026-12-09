---
title: sol2：変数とテーブル
tags:
  - 外部ライブラリ
---

# sol2：変数とテーブル

ゲームの設定ファイルを Lua で書いておけば、解像度やフルスクリーンの有無を、ビルドし直さずに変えられます。C++ から Lua の変数を読んで、結果を書き戻す。これがスクリプト連携で最初に必ず使う操作です。

このページは、公式ドキュメントの tutorial の variables・tables の章と、API の `table`・`proxy`・`optional`・`object`・`new_table`・`environment` などの章を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [Lua の世界と実行](state.md)（`sol::state` とスクリプトの実行）

## 変数を読む {#read}

次のような設定ファイル `variables.lua` があるとします。

```lua
config = {
  fullscreen = false,
  resolution = { x = 1024, y = 768 }
}
```

```cpp
sol::state lua;
lua.script_file("variables.lua");               // config テーブルが作られる

bool fs = lua["config"]["fullscreen"];          // false。暗黙変換で bool になる
sol::table config = lua["config"];              // テーブルのハンドルとして取り出す
int x = config["resolution"]["x"];              // 1024。入れ子もそのまま書ける
```

`sol::state` は、グローバルテーブルのように振る舞います。`lua["config"]` と書いた時点では、まだ値は読まれません。**プロキシ**（`sol::proxy`）という軽い中間オブジェクトが返り、変数に代入するか型へ変換するか `get<T>()` を呼んだ瞬間に、まとめて評価されます。入れ子の `["a"]["b"]["c"]` も、評価は最後にまとめて行われます。

プロキシの型はテーブルとキーの型に依存するので、長い名前になります。短く保持するなら `auto` で受けます。ただし公式は、プロキシを別のクラスや関数へ持ち回さないことを勧めています。使い方は、保存して、スクリプトや Lua の関数を実行し、あとで値を読むところまでに留めます。

### 存在を確かめる {#exists}

存在しないキーを読むとどうなるでしょうか。`valid()` で確かめられます。

```cpp
auto bark = lua["config"]["bark"];              // プロキシのまま受ける
if (!bark.valid()) {                            // config.bark は存在しない
  std::cout << "bark is not present\n";
}
```

`valid()` は、`sol::stack::probe_get_field` で、キーの連鎖をたどれるところまでたどって結果を返します。途中のテーブルがなくても、落ちずに false になります。

### sol::optional で型まで確かめる {#optional}

もっと簡潔な方法が `sol::optional<T>` です。キーの連鎖と、値の型の一致を、一度に確かめます。

```cpp
sol::optional<int> a = lua["config"]["fullscreen"];      // fullscreen は bool なので空
sol::optional<bool> b = lua["config"]["fullscreen"];     // 値が入っている（false）
sol::optional<double> c = lua["not_there"];              // 存在しないので空

if (b) {                                        // 値があるか
  bool v = *b;                                  // 取り出し
}
```

空は `sol::nullopt` と比べられます。`sol::optional` は sol2 が持つ実装です。標準の `std::optional` が使える環境では、それを使おうとします。公式は、これが主に内部の部品（`stack::check_get`・`stack::get<optional<T>>`・テーブルの読み取り）で使われると説明しています。`SOL_USE_BOOST` を定義すれば、`boost::optional` に切り替えられます。

型が合わないことの確認が、リリースビルドでも残ります。安全確認のマクロ（デバッグでだけ有効なもの）に頼らず、必要な場所だけで厳密に検査したいときに向いています。

### get_or で既定値を持つ {#get-or}

値がなければ代わりを使う、という場面には `get_or` です。

```cpp
int n = lua["config"]["fullscreen"].get_or(24);          // 型が違うので 24（bool は数ではない）
bool fs = lua["config"]["fullscreen"].get_or(true);      // 値が bool なので false を返す
int w = lua["config"]["resolution"]["width"].get_or(800);   // キーがなければ 800
```

`get_or` の既定値は、読み取りに失敗したとき（キーがない・型が違う）の値です。その型で値が読めるなら、既定値は使われません。2 行目のように、値が存在すれば `true` ではなく `false` が返ります。

## 変数を書く {#write}

```cpp
lua.open_libraries(sol::lib::base);
lua["bark"] = 50;                               // グローバル変数を作る（なければ作成）
lua["some_table"] = lua.create_table_with(
    "key0", 24,                                 // キーと値を交互に並べる
    "key1", "a string",
    lua["bark"], "keyed by bark's value");      // キーに別の変数の値（50）を使う
lua.script(R"(
  print(some_table[50])                         -- "keyed by bark's value"
  print(some_table["key0"])                     -- 24
  print(_G["bark"])                             -- 50
)");
```

C++ で入れた値は、そのまま Lua から使えます。書き込みは、新しい最上位のキーなら自動で作られます。ただし途中のテーブルが存在しない書き込みはパニックです。

```cpp
lua["does_not_exist"]["b"] = 20;                // does_not_exist が nil なのでパニック（落ちる）
```

書き込みでは、途中のテーブルは作られません。先に `create_named_table` などで作ってから、中に入れます。プロキシを先に作っておけば、後から作成もできます。

```cpp
auto barkkey = lua["new_bark"];                 // まだ存在しない
if (!barkkey.valid()) {
  barkkey = 50;                                 // ここで作られる
}
```

### 消す {#erase}

`sol::lua_nil` を代入すると、変数が消えます（Lua の `nil` を入れるのと同じです）。

```cpp
lua["bark"] = sol::lua_nil;                     // 変数を消す
sol::optional<int> x = lua["bark"];             // 空になる
```

消してもガベージコレクターが走るまで、userdata のデストラクターは呼ばれません。値が C++ のクラスなら、「nil を代入したので、もうデストラクターが走った」とは考えないでください。

## テーブルを扱う {#tables}

テーブルの操作は、`sol::table` を使います。`sol::state` 自体もテーブルです。

```cpp
sol::table abc = lua["abc"];                    // 既存のテーブルの参照を取る
int v = abc[1];                                 // 配列の要素（Lua の配列は 1 始まり）
int d = lua["def"]["ghi"]["bark"];              // 深い入れ子の読み取り
sol::optional<int> safe = lua["def"]["ghi"]["bark"];     // 途中が欠けても落ちない
int e = lua["def"]["ghi"]["bark"].get_or(25);            // 欠けたら 25
```

深い入れ子で途中のテーブルが欠けている場合、非安全な読み取りは例外かパニックになります。`optional` か `get_or` を使うのが安全です。公式の tutorial は、この 2 つを深い読み取りの定石として示しています。

### テーブルを作る {#create}

```cpp
// 空のテーブル。配列部と連想部の大きさの見積もり（ヒント）を渡せる
sol::table t1 = lua.create_table(0, 24);
// キーと値を一度に渡す。他の値やテーブルを値にしてよい
sol::table t2 = lua.create_table_with("name", "slime", "hp", 10);
// グローバルに名前を付けて作る。中身は続く引数で渡す
lua.create_named_table("def_sol2", "ghi", t2);  // def_sol2 = { ghi = t2 }
```

`create` の系列は、テーブル型の `sol::table` のメンバーにもあります。

- `create(narr, nrec, ...)` は、テーブルを作ります。ゼロのヒントはコンパイル時に推測されます。
- `create_with(args...)` は、キー位置の並びからヒントを推測して作ります。
- `create_named(name, args...)` は、作って、親のテーブルの `name` に入れます。

`create_table` の 2 つの数は、配列として使う要素数と、連想として使う要素数の見積もりです。見積もりが当たっていれば、後から要素を足すときの再割り当てが減ります。当たらなくても動作は変わりません。

`sol::table` を直接作るときは、ヒントの型 `sol::new_table` を渡します。`sol::create` は、ヒントなしの既定値です。

```cpp
sol::table plain(lua, sol::create);             // ヒントなし
sol::table sized(lua, sol::new_table(8, 16));   // 配列部 8、連想部 16 の見積もり
```

`sol::table` と `sol::environment` には複数のコンストラクターがあり、`sol::new_table` はどれを選ぶかを区別するための印です。

### 名前空間を作る {#namespace}

C++ のクラスや関数を、グローバルではなく名前付きのテーブルの下にまとめたいことがあります。

```cpp
// 存在すれば取得し、なければテーブルを作る
sol::table bark = lua["bark"].get_or_create<sol::table>();

bark.new_usertype<my_class>("my_class",         // bark.my_class として登録
    "f", &my_class::f,
    "g", &my_class::g);
bark.set_function("print_my_class", [](my_class& c) { std::cout << c.b << "\n"; });
```

```lua
local obj = bark.my_class.new()    -- bark の下のクラスから作る
obj:g()                            -- メンバー関数
bark.print_my_class(obj)           -- bark の下の関数
```

名前空間は、好きなだけ入れ子にできます。ただし、中に登録する前にそのテーブルが存在していなければいけません。`get_or_create` は、その「なければ作る」をまとめた書き方です。

### 走査（イテレーション） {#iterate}

`begin`・`end`（と `cbegin`・`cend`）が使えるので、範囲 for で全要素を走査できます。ただし、これは**単一パスの入力イテレーター**で、走査の順序は保証されません。数値の順に並ぶことも保証されません。

```cpp
for (auto& kv : table) {                        // kv は std::pair<sol::object, sol::object>
  sol::object key = kv.first;
  sol::object value = kv.second;
  // 順序は不定。キーが文字列や数が混ざっていてもよい
}
```

配列として走査したいときは、`size()` を使って 1 から数えます。

```cpp
for (std::size_t i = 1; i <= table.size(); ++i) {   // Lua の配列は 1 始まり
  int v = table[i];
}
```

`size()` が正しいのは、連続した整数キーで、値が nil でない場合だけです。穴のある配列では、値が定まりません。`add(args...)` は、引数を配列の末尾へ追加します。これも同じ前提です。配列以外のキーが混ざった表に `for_each` や範囲 for を使うと、非配列の項目が混ざります。配列部分だけが欲しければ、添字で回します。

`for_each(fx)` は、キーと値を受け取る関数を各要素で呼びます。スタックの後始末は、sol2 が行います。

### 深いキーの読み書き {#traverse}

`traverse_get<T>(keys...)` は、キーを連鎖して読みます。`traverse_set(keys..., value)` は、同様に連鎖して書きます（最後の引数が値）。途中のテーブルは作られません。`raw_get`・`raw_set`・`traverse_raw_get`・`traverse_raw_set`・`raw_get_or` は、メタメソッドを飛ばして直接読み書きします。

`get<...>(keys...)` は、複数のキーを渡すと、値を `std::tuple` で返します。`set(key_a, value_a, key_b, value_b, ...)` は、複数の組を一度に書きます。値は、既定ではコピーかムーブです。参照で渡したいなら `std::ref` か、ポインターを使います。

### コンテナを渡す {#containers}

C++ のコンテナを Lua に渡す方法は、[コンテナ](containers.md)で扱います。`sol::as_table` と `sol::nested` は、コンテナを Lua のテーブルとして渡す指定です。

## sol::object と型の判定 {#object}

`sol::object` は、Lua の任意の値（または nil）を持つ、一般的な参照です。`sol::reference` を継承しています。テーブルのイテレーターの要素の型でもあります。

```cpp
sol::object o = lua["some_value"];              // 何でも入る
sol::type t = o.get_type();                     // sol::type::number、::function、::table など
if (o.is<int>()) {                              // int として読めるか（stack::check と同じ判定）
  int i = o.as<int>();                          // stack::get<int> と同じ規則で取り出す
}
if (o == sol::lua_nil) {                        // nil との比較（==、!= の両方が使える）
  // 何も持っていない
}
```

`as<T>()` と `is<T>()` が、`sol::stack::get` と `sol::stack::check` に対応しています。`sol::lua_nil` との比較は、「非 nil の値を指しているか」の確認です。

`sol::object` は、4 通りで作れます。別の参照型（`sol::table` など）から、`lua_State*` とスタックの位置（既定は -1）から、`sol::in_place` で値を直接作る形、`sol::in_place_type<T>` に引数を渡して作る形です。後ろの 2 つは、値をスタックに積んでオブジェクトにし、そのあと取り除きます。

`sol::make_object(L, value)` と `sol::make_reference<R>(L, value)` は、値をスタックに積んで参照型に変える補助関数です。`make_object` は、`make_reference` の戻り値の型を `object` にして、積んだ値を取り除く特別な形です。公式は、新しいコードでは `object` の in-place コンストラクターを勧めていますが、既存のコードのために `make_object` も残すとしています。`stack_reference` や、その派生型にした場合だけ、値はスタックに残ります。

`sol::userdata` と `sol::light_userdata` は、どちらも `sol::table` を継承した型で、Lua の userdata を持ちます。型が確定しているので、安全確認を有効にしたときに型の誤りを見つけやすくなります。`is<T>()` と `as<T>()` が使えます。

`sol::lua_value` は、テーブルの初期化子リストなどで、何でも入る値として使える型です。

## 参照型の寿命 {#reference}

`sol::table`・`sol::function`・`sol::object` などは、Lua のレジストリに参照を作って、その参照を保持します。参照を持つ間、Lua のガベージコレクターはその値を回収しません。逆に、参照型は `sol::state` より先に破棄しないと、解放済みの `lua_State` を指すことになります（[所有権とカスタマイズ](ownership-customization.md)）。

`sol::stack_reference` 系の型（`sol::stack_object` など）は、レジストリを使わず、スタックの位置を直接持ちます。コピーのコストがなくなる代わりに、スタックが変化すると壊れます。

## よくあるミス {#mistakes}

??? failure "存在しない途中のテーブルに書いて、パニックで落ちる"
    `lua["a"]["b"] = 20;` は `a` が nil だとパニックです。先に `lua["a"] = lua.create_table();` で作ります。名前空間なら `get_or_create<sol::table>()` が便利です。

??? failure "`size()` が思った数にならない"
    Lua の配列の長さは、値が nil の要素があると定まりません。穴のあるテーブルには `size()` を使わず、`for_each` で走査します。

??? failure "プロキシを持ち回して、思わぬ値を読む"
    `lua["x"]` の戻り値は、遅延評価されるプロキシです。関数の戻り値や、メンバーとして長く保持しません。型に変換して値で持ちます。

## これだけ覚える {#summary}

- `lua["名前"]` はプロキシ。代入か変換の瞬間に評価される
- 欠けているかもしれない値は `optional` か `get_or` で読む。入れ子の途中に書き込みはできない
- テーブルの走査の順序は不定。配列は添字で回す

## 関連ページ

- [Lua の世界と実行](state.md)
- [関数](functions.md)
- [コンテナ](containers.md)
