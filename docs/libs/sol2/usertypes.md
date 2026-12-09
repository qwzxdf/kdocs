---
title: sol2：ユーザー型（usertype）
tags:
  - 外部ライブラリ
---

# sol2：ユーザー型（usertype）

敵や武器のようなゲームのオブジェクトを、スクリプトから `enemy:damage(10)` と書いて操作したくなります。関数を 1 つずつ登録して `enemy_damage(e, 10)` と呼ぶ方法もありますが、クラスの形で見せたほうが、スクリプトが読みやすくなります。

sol2 は、C++ のクラスを Lua に見せる仕組みを **usertype** と呼びます。C++ のオブジェクトは Lua の userdata になり、メタテーブルがメソッドやプロパティの窓口になります。このページは、公式ドキュメントの tutorial「C++ in Lua」と、「usertypes」の章、API の `usertype`・`usertype memory`・`var`・`property`・`readonly`・`as_function`・`metatable_key` を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [関数](functions.md)（関数の結び付け、`sol::overload`）
    - [変数とテーブル](tables.md)（名前空間とテーブルの作り方）

## 最初の usertype {#first}

次の `player` クラスを、Lua に見せます。

```cpp
struct player {
public:
  int bullets = 3;                                  // 公開メンバー
  int speed = 0;

  player() = default;
  player(int ammo) : bullets(ammo) {}
  player(int ammo, int hitpoints) : bullets(ammo), hp(hitpoints) {}

  void boost() { speed += 10; }
  bool shoot() {
    if (bullets < 1) return false;                  // 弾がなければ撃てない
    --bullets;
    return true;
  }
  void set_hp(int value) { hp = value; }            // 非公開の hp には、アクセサーで触る
  int get_hp() const { return hp; }

private:
  int hp = 100;
};
```

```cpp
sol::state lua;
lua.open_libraries(sol::lib::base);

lua["p2"] = player(0);                              // 型を登録する前に値を入れてもよい

sol::usertype<player> player_type = lua.new_usertype<player>("player",
    sol::constructors<player(), player(int), player(int, int)>());   // 3 つのコンストラクター

player_type["shoot"] = &player::shoot;              // メンバー関数
player_type["boost"] = &player::boost;
player_type["hp"] = sol::property(&player::get_hp, &player::set_hp);   // getter と setter の対
player_type["speed"] = &player::speed;              // メンバー変数。読み書きできる
player_type.set("bullets", sol::readonly(&player::bullets));   // 読み取り専用
```

`new_usertype<player>("player", ...)` は、Lua に `player` という名前の型を作ります。`sol::constructors<...>` に、使わせたいコンストラクターのシグネチャを並べます。Lua からは `player.new()`、`player.new(2)`、`player.new(2, 545)` のように呼べます。

登録した後で、`player_type[...]` に、メンバーを足せます。`player_type.set(foo, bar)` は `player_type[foo] = bar` と同じです。

```lua
local p1 = player.new(2)
p1.hp = 545                 -- sol::property の setter が呼ばれる
print(p1.hp)                -- 545。getter が呼ばれる
print(p1:shoot())           -- true  （弾 2 → 1）
print(p1:shoot())           -- true  （弾 1 → 0）
print(p1:shoot())           -- false （弾がない）
print(p1.bullets)           -- 0。読み取りはできる。代入するとエラー
p1:boost()                  -- C++ のメンバー関数
p1.speed = p1.speed + 5     -- メンバー変数は代入できる
print(p2:shoot())           -- C++ 側で作った player(0)。弾がなく false
```

`:` はメソッド呼び出しで、`self` を暗黙で渡します。`obj:method(a, b)` は `obj.method(obj, a, b)` と同じです。`:` と `.` を取り違えると、C++ の関数に誤った引数が渡り、クラッシュしかねません。`SOL_ALL_SAFETIES_ON` を有効にしておくと、`self` が nil の誤りなどは、クラッシュせずエラーになります。

教材のコードでは、`player(int, int)` が `speed` を初期化していませんでした。そのまま読むと未定義の動作です。上の例は `speed = 0` と初期化してあります。クラスのメンバーは、必ず初期化します。

Lua のコードから、C++ にないメソッドを足すことも、クラス全体に対してはできます。

```lua
function player:brake()
  self.speed = 0
  print("braked!")
end
```

個々のオブジェクトに足すことは、できません。クラス（のメタテーブル）に足します。

## 登録する対象と書き方 {#members}

`new_usertype` は、名前の後ろに「Lua での名前, 中身」の組を、いくつでも並べられます。中身の種類ごとに、振る舞いが変わります。

### コンストラクターと生成 {#constructors}

既定構築できる型は、自動で `new` 関数が付きます。使わせたくなければ `sol::no_constructor` を指定します（呼ぶとエラーになります）。

`sol::constructors<...>` は、コンストラクターのシグネチャを並べます。最初の引数として渡すと、名前は `new` になります。

`sol::initializers(f...)` は、Lua が確保済みのメモリ（`T*` か `T&`）を受け取る関数を渡します。中では、`new` ではなく placement new で構築します。

`sol::factories(f...)` は、何を返してもよい関数（ファクトリー）を渡します。登録すると、既定の `new` は付きません。型を `unique_ptr` で返せば、Lua 側で所有します。

名前付きの関数を 1 つ渡して、ファクトリーとして使うこともできます。

`sol::call_constructor` は、Lua で `player(24)` のように、型名を関数のように呼ぶ書き方を可能にします。コンストラクター・イニシャライザー・ファクトリーのどれかを包んで渡します。普通の関数を渡すと、第 1 引数にメタテーブルが渡されて、誤動作します。

```cpp
lua.new_usertype<player>("player",
    sol::call_constructor, sol::constructors<player(), player(int)>());
```

### デストラクター {#destructor}

破棄できる型には、`__gc` に結び付いたデストラクターが自動で付きます。`sol::destructor(func)` で、独自のものにできます。引数は `T*` か `T&` です。ここで `delete` してはいけません。メモリは、`__gc` の後に Lua が解放します。既定を維持するなら、`sol::default_destructor` を指定します。デストラクターは `sol::destructor` で包み、`sol::meta_function::garbage_collect`（または `"__gc"`）に対応させます。そうしないと無視されるか、エラーです。

### メンバー変数と関数 {#member}

メンバー関数やメンバー変数は、メンバーポインターで渡します。自由関数や static 関数は、第 1 引数が `T*` か `T&` なら、メソッドとして結び付きます。そうでなければ、型のテーブルの関数として呼びます（`name.my_function(...)`）。

`sol::readonly(&T::var)` は、変数を読み取り専用にします。コピーできない型のメンバーでも、読み取り専用にすれば登録できます（Lua の setter は C++ のコピーコンストラクターを必要とするため）。

`sol::as_function(&T::var)` は、変数を getter と setter の関数として結び付けます。`obj:name()` で読み、`obj:name(value)` で書きます。

```cpp
struct B { int bvar = 24; };
lua.new_usertype<B>("B",
    "b", &B::bvar,                                  // obj.b
    "f", sol::as_function(&B::bvar));               // obj:f()
```

`sol::property` は、getter と setter の関数の対を、1 つの変数に見せます。どちらかだけを渡せば、読み取り専用か書き込み専用になります。`std::function` を使うこともできます。

```cpp
class Player {
  int hp = 50;
  int maxhp = 50;
public:
  int get_hp() const { return hp; }
  void set_hp(int v) { hp = v; }
  int get_max_hp() const { return maxhp; }        // 公式の例は hp を返す誤りだった（maxhp が正しい）
  void set_max_hp(int v) { maxhp = v; }
};

lua.new_usertype<Player>("Player",
    "hp", sol::property(&Player::get_hp, &Player::set_hp),
    "maxHp", sol::property(&Player::get_max_hp, &Player::set_max_hp));
```

`sol::var(value)` は、値や static 変数を、型の変数として結び付けます。値をそのまま渡せば、その時点の値のコピーが入ります。`std::ref(x)` で渡せば、変数への参照になり、変化が見えます。

```cpp
struct test { static int number; };
int test::number = 25;

lua.new_usertype<test>("test",
    "direct", sol::var(2),                           // 定数 2
    "number", sol::var(test::number),                // 25 を複製（後で変えても 25）
    "ref_number", sol::var(std::ref(test::number))); // 参照。test::number = 542 にすると 542 に見える
```

`std::ref` の参照先がローカル変数だと、スコープを抜けた後に読んでぶら下がります。参照の対象は `sol::state` より長生きするものにします。

メンバー変数を、メンバー関数と同じ型に登録すると、メンバー関数の呼び出しに一定のオーバーヘッドが加わります。これは Lua の実装上の制約です。関数だけを登録すれば最速ですが、使いやすさと保守性を先に考えるべきだと公式は述べています。

`sol::protect(f)` は、安全確認の設定に関わらず、その関数を検査付きにします（[関数](functions.md#protect)）。`sol::overload(...)` は、1 つの名前に複数の関数を束ねます。同じ名前に複数の関数を、`overload` なしで登録しても、オーバーロードにはなりません。

### 名前空間付きの登録 {#namespaces}

クラスは、テーブルの下に作れます（`bark.new_usertype<my_class>(...)`）。詳しくは[変数とテーブル](tables.md#namespace)にあります。

## メタ関数 {#meta}

Lua のメタメソッド（`__index`、`__add`、`__tostring` など）には、`sol::meta_function` の列挙値で名前が付けられます。

主な値は、`index`・`new_index`・`call`・`to_string`・`concatenation`・`addition`・`subtraction`・`multiplication`・`division`・`equal_to`・`less_than`・`less_than_or_equal_to`・`length`・`unary_minus`・`garbage_collect` などです。いくつかは別名があります（`call_function` は `call`、`involution` は `power_of` など）。`construct` は、`new` という名前に対応します。`pairs` は Lua 5.2 以降が必要で、`ipairs` は 5.2 だけです。sol2 独自のものに `type_info`・`call_construct`・`static_index`・`static_new_index` があります。`storage` と `gc_names` は内部用です。

```cpp
struct vec2 {
  float x = 0, y = 0;
  vec2 operator+(const vec2& o) const { return {x + o.x, y + o.y}; }
};

lua.new_usertype<vec2>("vec2",
    sol::constructors<vec2(), vec2(float, float)>(),
    "x", &vec2::x, "y", &vec2::y,
    sol::meta_function::addition, &vec2::operator+,   // a + b
    sol::meta_function::to_string, [](const vec2& v) {
      return "(" + std::to_string(v.x) + ", " + std::to_string(v.y) + ")";
    });
```

`index` と `new_index` は、そのオブジェクトがまだ知らないキーにだけ呼ばれます。型全体のテーブルに登録すると、型の検索テーブルへの追加になります。`static_index` と `static_new_index` は、メタテーブルそのものへキーでアクセスしたときに呼ばれます。

`sol::metatable_key` を使えば、userdata を `sol::table` として受けて、そのメタテーブルを取り出せます。取り出した `__call` は、`self` を第 1 引数に取ります。

```cpp
sol::table t = lua["b"];                             // userdata をテーブルとして見る
sol::table mt = t[sol::metatable_key];               // メタテーブルを取り出す
sol::function call = mt["__call"];                   // メタメソッドを直接呼ぶ
call(lua["b"], 1);                                   // self を明示して渡す
```

### 自動で作られるメタ関数 {#automagic}

メタ関数を明示しなくても、型が必要な演算を持つなら、sol2 が自動で作ります。

- `to_string`: `operator<<`・`to_string()` メンバー・ADL の `to_string(const T&)` を、この順で探します。`sol::is_to_stringable<T>` を `std::false_type` に特殊化すれば無効です。
- `call`: `operator()` から作ります。オーバーロードやテンプレートの `operator()` では使えず、自分で結び付けます。
- `pairs`: `begin()`・`end()` を持つコンテナから作ります（Lua 5.2 以降）。
- `length`: `.size()` があれば作ります。
- `<` と `<=`: 作られます。`>` と `>=` は Lua 側で導かれます。
- 等価（`==`）: いつも作られます。`operator==` があれば値で、なければポインターで比べます。異なる型の間の等価は、サポートされません。

これらの自動生成を止めたいときは、`sol::is_automagical<T>` を `std::false_type` に特殊化するか、`SOL_DEFAULT_AUTOMAGICAL_USERTYPES` を 0 にします。`sol::automagic_enrollments` の構造体（既定コンストラクター・デストラクター・`pairs`・`to_string`・`call`・`<`・`<=`・`length`・`==` のフラグ）を `new_usertype` に渡せば、型が対応しているかどうかにかかわらず、結び付ける、結び付けないを強制できます。

## 継承 {#inheritance}

複雑な仮想継承や多重継承のない単純な階層なら、基底クラスの宣言を省いて、少し速くできます。それ以外は、基底クラスを `sol::bases<...>`（`sol::base_classes` に対応させて）で全部宣言します。間接的な基底も含めます。

```cpp
struct Entity { int id = 0; void Dump() {} };
struct Enemy : Entity { int hp = 10; };

lua.new_usertype<Entity>("Entity", "id", &Entity::id, "dump", &Entity::Dump);
lua.new_usertype<Enemy>("Enemy",
    sol::base_classes, sol::bases<Entity>(),         // Enemy の基底は Entity
    "hp", &Enemy::hp);
```

アップキャスト（派生から基底への変換）は、実行時に働きます。ダウンキャストは、サポートされません。基底のメンバーが、派生の型に自動で継承される動作は、公式が「文書化されていない」としています。意味も曖昧で、最速ではありません。登録の前後は問いませんが、派生が基底を宣言している必要があります。派生クラスのテーブルに、基底のメンバーを明示的に並べると、基底までの距離に比例する検索の費用がなくなります。

継承とオーバーロードを組み合わせると、先に一致した関数が呼ばれます。**最も派生した型を引数に取る版を先頭に置く**か、キャストする中間の C++ 関数を書きます。

基底を宣言すると、userdata から型を取り出すときに、sol2 が検査してキャストするので、遅くなります。取り出す場所で正確な型が分かっているなら、基底を宣言せずに、その型で取り出し、自分で基底へキャストします。

## 実行時に追加する・登録を外す {#runtime}

クラス全体への関数の追加は、C++ の API からでも、Lua のスクリプトからでもできます（`function player:brake() ... end` のように）。個別のオブジェクトには、追加できません。

`usertype<T>` や `metatable` に `unregister()` を呼ぶと、sol2 の内部の検索構造と、その型のキー情報が取り除かれます。

## 列挙型 {#enums}

`new_enum` は、列挙型をテーブルとして登録します（既定で読み取り専用です）。

```cpp
enum class Kind { Dog, Cat };
lua.new_enum<Kind>("Kind", {{"Dog", Kind::Dog}, {"Cat", Kind::Cat}});   // 初期化子リストの形
```

テーブルの `new_enum(name, ...)` は、キーと値の組から列挙のテーブルを作ります。大きな列挙には、`initializer_list` の形があります。この引数の書き方は公式の API の説明に基づくもので、細部は確かめていません。

## メモリの配置と所有 {#memory}

userdata の寿命や配置を知っておくと、他のライブラリとの連携や不具合の調査で役立ちます。

sol2 が作る userdata は、先頭の `sizeof(T*)` バイトに、型付きのメモリを指す `T*` を持ちます。この約束事があるので、Lua の C API の側から、次のように読めます。

```cpp
void* raw = lua_touserdata(L, index);             // ブロックの先頭
T* obj = *static_cast<T**>(raw);                  // 先頭の T* を読む
```

これは、値・ポインター・`unique_ptr` のどの形でも成り立ちます。ただし、図は整列（アライメント）を省いています。sol2 は実際にはメモリを整列するので、自分でオフセットを計算してはいけません。`sol::detail::align_usertype_pointer`・`align_usertype`・`align_usertype_unique` を使うか、一般には `lua_touserdata` の後に `align_usertype_pointer` を呼びます。`SOL_NO_MEMORY_ALIGNMENT` を定義すれば、図のとおりの配置になりますが、整列しない読み書きが起こり、古い CPU でのクラッシュやサニタイザーの警告の原因になります。

- 値 `T`: 先頭は `T*`、その後ろにオブジェクト本体。`__gc` でデストラクターが呼ばれ、メモリは Lua が解放します。
- 参照 `T*` と `std::reference_wrapper`: `T*` だけを持ちます。`__gc` はなく、所有しません。「sol2 は生ポインターを所有しない」とされています。
- `unique_ptr`・`shared_ptr`: `T*` の後ろに、デリーターの関数ポインターと、オブジェクト本体を持ちます。専用のメタテーブルで管理されます。

値で取り出すと**コピー**され、Lua のメモリは変わりません。`T&` と `T*` で取り出すと、Lua が持つメモリそのものを指します。値型の userdata を `T&` で取り出して書き換えれば、Lua 側にも反映されます。Lua に参照（ポインターや `std::ref`）で渡した場合は、C++ のオブジェクトがその間生きていなければなりません。

```cpp
Doge dog{};                                       // Doge は tailwag メンバーを持つ型
lua["dog"] = dog;                                 // コピー。Lua が所有する
lua["dog_ref"] = std::ref(dog);                   // 参照。C++ のオブジェクトが先に消えてはいけない
lua["dog_moved"] = std::move(dog);                // ムーブ。Lua が所有する

Doge& lua_dog = lua["dog"];                       // Lua が持つ実体への参照
lua_dog.tailwag = 5;                              // Lua の側も 5 に見える
Doge copy = lua["dog"];                           // コピー。変更しても Lua に影響しない
```

C++ のオブジェクトの所有関係については、[所有権とカスタマイズ](ownership-customization.md)に、まとめがあります。

## 性能の注意 {#perf}

メンバー変数を登録すると、関数の呼び出しに固定の費用が乗ります。基底を宣言すると、取り出しが遅くなります。使う場面で測ってから、変えるかどうかを決めます。コンパイルの速さは、usertype を多く使うほど悪くなります。MSVC では `/bigobj`、GCC や Clang ではテンプレートの深さ（`-ftemplate-depth`）の追加の設定が要ることがあります（[エラーと安全性](errors-safety.md#compile)）。

## よくあるミス {#mistakes}

??? failure "`:` と `.` を取り違えて、落ちる"
    メソッドを `obj.method(x)` と書くと、`self` が渡らず、引数がずれます。`SOL_ALL_SAFETIES_ON` を有効にして、エラーで気づけるようにします。

??? failure "Lua が持つポインターの先が、C++ 側で消えてクラッシュする"
    生ポインターと `std::ref` は、所有しません。消えうるオブジェクトは、スマートポインターか、ハンドルで渡します。

??? failure "継承で、基底のメンバーが見つからない"
    `sol::bases<...>` で基底を宣言し忘れています。間接的な基底も、全部並べます。

??? failure "`call_constructor` に普通の関数を渡して、引数がずれる"
    普通の関数は、第 1 引数にメタテーブルを受け取ります。コンストラクター・イニシャライザー・ファクトリーを包んで渡します。

## これだけ覚える {#summary}

- `new_usertype<T>("名前", ...)` にコンストラクターとメンバーを並べる。`:` でメソッド、`.` で変数
- getter と setter の対は `sol::property`、読み取り専用は `sol::readonly`、static は `sol::var`
- 値で取り出すとコピー。ポインターと参照は、Lua とメモリを共有する。寿命に注意する

## 関連ページ

- [関数](functions.md)
- [コンテナ](containers.md)
- [所有権とカスタマイズ](ownership-customization.md)
