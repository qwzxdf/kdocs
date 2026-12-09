---
title: sol2：コンテナ
tags:
  - 外部ライブラリ
---

# sol2：コンテナ

敵のリストを `std::vector<Enemy>` で持っているとき、Lua から `#enemies` で数えて `enemies[1]` で取り出したくなります。毎回 Lua のテーブルへ全要素をコピーするのは無駄で、Lua 側の変更も C++ に戻りません。

sol2 は `std::vector` や `std::map` のようなコンテナを、**コピーせずに** Lua へ見せられます。C++ から渡したコンテナは、特別なメタテーブルを持つ userdata になり、Lua と C++ が同じ実体を共有します。このページは、公式ドキュメントの「containers」の章と、API の `as_table`・`nested`・`as_container` を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [ユーザー型（usertype）](usertypes.md)（userdata とメタテーブル）
    - [関数](functions.md)（`sol::as_returns` と `sol::as_args`）

## 渡すとどうなるか {#overview}

コンテナは、「中身を調べたり、走査したりするもの」です。`sol::is_container<T>` で判定され、コンテナならば userdata として押され、`sol::usertype_container<T>` の関数が付きます。C の配列も、コンテナです。

```cpp
std::vector<int> v{1, 2, 3, 4, 5};
lua["arr"] = v;                                      // コピーが Lua に入る（所有は Lua）
lua["arr_ref"] = std::ref(v);                        // 参照。C++ の v と同じ実体を共有する
```

```lua
function f(x)
  for i = 1, #x do print(i, x[i]) end                -- コンテナの添字は Lua の 1 始まり
end
f(arr_ref)
arr_ref:add(28)                                      -- Lua から要素を足す
arr_ref:clear()                                      -- 空にする
```

C++ で `lua["arr"]` から参照（`std::vector<int>& r = lua["arr"];`）を取り出して `push_back(12)` すれば、Lua でも 6 要素に見えます。Lua のテーブルに自動で変換されるわけではありません。

C の配列は、`&arr` か `std::ref(arr)` で渡します。`T*` はコンテナとは見なされず、文字列リテラルも配列型なので、包む必要があります。

Lua のバージョンで違いがあります。Lua 5.1 と LuaJIT では、`as_table` や `nested` なしで渡したコンテナは、`pairs` と `ipairs` で走査できません。5.2 以降は普通に使えます。

### Lua 5.2 より前で走査する {#old-lua}

数値の `for` で `#vec` まで回して `vec[i]` で読みます。キーと値の走査なら、メソッド形式の `my_container:pairs()` を使います。`pairs(c)` の形は、5.1 では assert で失敗します。

```cpp
std::unordered_set<std::pair<std::string, std::string>, pair_hash> s;   // pair_hash は自作のハッシュ
lua["v"] = std::ref(s);
```

```lua
for k, v1, v2 in v:pairs() do                         -- 1 要素が pair なので、v1 と v2 に分かれる
  print(k, v1, v2)
end
```

## コンテナの判定 {#detection}

`sol::is_container<T>` は、型がコンテナかどうかを決める特性です。

- 無効にする: `std::false_type` を継承するように特殊化します。`begin`・`end` を持つのにコンテナではない型で使います。その型は、普通の userdata として押されます。
- 有効にする: `std::true_type` を継承するように特殊化し、`iterator` と `value_type` の typedef を用意します。ないと、操作が失敗するか、コンパイルが通りません。
- 手を入れられない型: `is_container` と `usertype_container` の両方を特殊化します。上書きしなかった関数は既定の動作で、認識できないコンテナにはエラーを出します。
- usertype が優先: `new_usertype` か `new_simple_usertype` で登録した型は、コンテナとして扱われません。`sol::as_container(value)` で包めば、コンテナの動作を強制できます。

`sol::as_container` は、usertype として登録された型でありながら、C++ では `value_type`・`iterator`・`begin`・`end` などのコンテナらしい部分を持つ場合に使います。戻り値か setter の位置で包めば、`is_container` の判定にかかわらずコンテナの動作が付きます。

## コンテナの分類 {#classification}

sol2 は、持っているメンバーでコンテナを分類します。

- シーケンス: `erase(iterator)` と `push_back` か `insert` を持つ（`std::vector`・`std::deque`・`std::list`・`std::forward_list`）。
- 固定長: 挿入も削除もない（`std::array` と C 配列）。
- 順序つきの集合: `key_type`・`erase(key)`・`find(key)`・`insert(key)` を持つ（`std::set`・`std::multiset`）。
- 順序つきの連想: `mapped_type` を持ち、キーと値の組を挿入する（`std::map`・`std::multimap`）。
- ハッシュの集合と連想: 上の 2 つのハッシュ版（`std::unordered_set`・`std::unordered_map` など）。

`find` は、シーケンスでは線形の探索です。`std::forward_list` は前進だけのイテレーターなので、探索も線形になります。

## コンテナの操作 {#operations}

`usertype_container<T>` が提供する操作を、Lua 側の書き方とともに並べます。どれも、生の Lua の C 関数で上書きできます。sol2 は上書きされた関数に例外処理を付けますが、自分で書いた生の関数には付きません。

`c:set(key, value)` は、値を代入します。nil を入れると、その要素を消します。シーケンスでは、末尾の 1 つ先のキーを指定すると、末尾へ追加になります（Lua の習慣に合わせた動作です）。`c[key] = value`（`index_set`）は、既定で `set` に任せます。

`c:at(key)` は、要素を返します。ランダムアクセスでないコンテナでは、イテレーターを線形にたどるので、for 文の中で使うと遅くなります。`c:get(key)` は、要素を返し、複数の値を返すことがあります。`c[key]`（`index_get`）は、1 つの値を返します。キーがメンバー関数の名前と一致したら、その関数を返します。

`c:find(target)` は、非ルックアップのコンテナなら値を、ルックアップのコンテナならキーを探します。`c:erase(target)` は、シーケンスなら添字、ルックアップならキーで消します。イテレーターを無効にしうる操作です。`c:insert(target, value)` は、シーケンスなら添字の位置に、それ以外ならキーの位置に挿入します。`c:add(value)` か `c:add(key, value)` は、要素を足します。順序つきのコンテナでは、整列した位置に入ります。これもイテレーターを無効にしえます。

`#c`（`size`）は、`.size()` があればそれを使い、なければ `std::distance` で数えます。`c:clear()` は空にします。`clear` を持たない型への代替はありません。`index_adjustment` は、Lua の 1 始まりを C++ の 0 始まりに直す関数で、既定は -1 を返します。`SOL_CONTAINERS_START` で、C++ のコンテナの開始の添字を変えられます（既定は 1）。

`begin`・`end` は、2 番目の `T&` の引数のコンテナから、イテレーターを返します。既定の操作は、これを呼びます。`next` は、`pairs` が使う走査の関数で、上級者だけが置き換えます。`pairs` は Lua 5.2 以降で `pairs(c)` と書けます。5.1 と LuaJIT では、`c:pairs()` と書きます。`ipairs` は 5.2 で使えますが、5.3 では非推奨です。

`begin` と `end` が用意できない型は、usertype に `pairs` を自分で実装します。そのような型は、`as_table` や `nested` で強制的にテーブルにしようとするとコンパイルエラーになります。

## テーブルとして渡す: as_table と nested {#as-table}

コンテナを userdata ではなく、**Lua の普通のテーブル**として渡したいときは、`sol::as_table` を使います。

```cpp
lua["my_table"] = sol::as_table(std::vector<int>{1, 2, 3, 4, 5});   // コピーが入る
lua.script("for i, v in ipairs(my_table) do print(i, v) end");
```

引数は、ポインター・参照・`std::reference_wrapper`・値のどれでも構いません。`begin()`・`end()` が必要で、`value_type` が `std::pair<Key, Value>` なら Lua の辞書に、そうでなければ配列になります。

入れ子も扱えます。

```cpp
void demo_explicit(
    sol::as_table_t<std::map<std::string, sol::as_table_t<std::vector<std::string>>>> src) {
  const auto& outer = src.value();                    // value() で、中の map を取る
  for (const auto& kv : outer) {
    const auto& inner = kv.second.value();            // 内側の vector も value() で取る
    for (const auto& s : inner) std::cout << s << " ";
  }
}
lua.set_function("f", demo_explicit);
lua.script("f({ key1 = {'a', 'b', 'c'}, key2 = {'d', 'e', 'f'} })");
```

押すときに型の情報は消えます。Lua のテーブルを C++ へ読み戻すときは、`as_table_t` などで型を明示します。結果は、元の C++ のデータへの参照ではなく、Lua のテーブルから作った**新しい C++ のオブジェクト**です。メンバー変数には `as_table` を直接かけられません。`as_table` した結果を返す getter を作って、プロパティにします。usertype には `as_table` は効きません。

`sol::nested<T>` は、`as_table` に似ていますが、中の全部のコンテナ型を Lua のテーブルとして読みます。入れ子の `vector` や `map` に向いています。

```cpp
void demo(sol::nested<std::map<std::string, std::vector<std::string>>> src) {
  auto& m = src.value();                              // value() で本体を得る
  for (auto& kv : m) {
    std::cout << kv.first << ": ";
    for (auto& s : kv.second) std::cout << s << " ";
  }
}
```

`nested` は、どの Lua の値をテーブルとして、どれを userdata として扱うかの細かい制御ができません。大抵の入れ子のテーブルには、これで足ります。

## よくあるミス {#mistakes}

??? failure "Lua 5.1 や LuaJIT で、`pairs(c)` が落ちる"
    `c:pairs()` のメソッド形式で書きます。数値の `for` と `#c` の組み合わせでも走査できます。

??? failure "コンテナが、Lua のテーブルのように使えると思って、`table.insert` を使う"
    userdata のコンテナには、Lua のテーブルライブラリは使えません。`c:add(v)` や `c[#c + 1] = v` を使います。

??? failure "`std::ref` を忘れて、コピーが書き換わる"
    `lua["arr"] = v;` はコピーです。C++ の `v` と共有したいなら `std::ref(v)` で渡します。その場合は、`v` を `sol::state` より長生きさせます。

## これだけ覚える {#summary}

- コンテナは userdata になり、Lua と C++ で同じ実体を共有する（コピーではない）
- Lua のテーブルとして渡すなら `sol::as_table`、入れ子は `sol::nested`
- Lua 5.1 と LuaJIT では `c:pairs()`。`add`・`clear`・`#c` が基本の操作

## 関連ページ

- [ユーザー型（usertype）](usertypes.md)
- [関数](functions.md)
- [所有権とカスタマイズ](ownership-customization.md)
