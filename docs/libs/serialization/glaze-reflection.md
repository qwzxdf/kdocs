---
title: Glaze：リフレクションとラッパー
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze：リフレクションとラッパー

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/glaze.hpp>`
</div>

[Glaze](glaze.md) は構造体を何も書かずに JSON へ書き出せます。ところが実際のゲームのデータではすぐ手を入れたくなる所が出てきます。サーバーの仕様に合わせてキー名を `firstName` の形にしたい。古いセーブデータの別名も受け付けたい。数値が文字列で届く。HP のようなメンバーは 0 から 100 の範囲だけ受け付けたい。列挙型は名前で書きたい。`std::variant` に入れた複数の型を JSON の形から見分けたい。

Glaze はこうした調整を**型の外**で指定できるようにしています。構造体そのものを書き換えずに `glz::meta<T>` という特殊化に「この型はこう読み書きする」と書き足す形です。このページはその `glz::meta` の細かい使い方、メンバー 1 つずつの読み書きを変えるラッパー、列挙型、`std::variant`、null になれる型、C++26 のリフレクション（P2996）を扱います。基本の読み書きと `glz::meta` の入口は [Glaze](glaze.md) にあります。JSON のオプションや `glz::generic` は [Glaze：JSON の詳細](glaze-json.md) です。

このページは Glaze の公式ドキュメントを日本語に直して、順に説明を足したものです。公式のコード例はほぼ全部載せ各行にコメントを付けました。公式の文書にない補足は「補足」や「筆者の推測」と書いて区別しています。

!!! tip "ポイント"
    - 集成体の構造体はメタデータなしで読み書きできる（純粋なリフレクション）。名前を少しだけ変えたいなら `glz::meta<T>::modify` で、変えたいキーだけを書く。
    - `glz::meta<T>::value` を書くと純粋なリフレクションをまるごと置き換える。並べなかったメンバーは出力されない。
    - メンバー 1 つの読み書きは、ラッパー（`glz::quoted_num`、`glz::custom` など）で変える。構造体の定義は変わらない。
    - 列挙型を文字列にするには `glz::enumerate` か magic_enum などから `keys` と `value` を渡す。
    - `std::variant` は JSON の形から自動で見分ける。同じ形が並ぶときは `tag` と `ids` で明示する。
    - C++26 の P2996 が使える環境では、128 個の上限もなくなり非集成体も扱える。

## 全体像

Glaze が型を読み書きするときメンバーの一覧と名前をどこから得るかには優先順位があります。図はその順を示したものです。上にあるほど優先されます。

<svg class="fig flow" viewBox="0 0 720 300" role="img" aria-label="Glaze がメンバーの一覧を決める優先順位。glz::meta の value、modify、純粋なリフレクションの順"><defs><marker id="grA" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">メンバーの一覧と名前は、どこから決まるか</text><rect x="16" y="44" width="250" height="52" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="141" y="66" text-anchor="middle" style="font-size:13px;font-weight:600">1. glz::meta&lt;T&gt;::value</text><text x="141" y="85" text-anchor="middle" style="font-size:11px">または struct glaze { value }</text><rect x="16" y="112" width="250" height="52" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="141" y="134" text-anchor="middle" style="font-size:13px;font-weight:600">2. glz::meta&lt;T&gt;::modify</text><text x="141" y="153" text-anchor="middle" style="font-size:11px">改名・別名・追加キーだけ上書き</text><rect x="16" y="180" width="250" height="52" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="141" y="202" text-anchor="middle" style="font-size:13px;font-weight:600">3. 純粋なリフレクション</text><text x="141" y="221" text-anchor="middle" style="font-size:11px">集成体ならメンバー名から自動</text><line x1="141" y1="96" x2="141" y2="112" stroke="currentColor" stroke-width="2" marker-end="url(#grA)"/><line x1="141" y1="164" x2="141" y2="180" stroke="currentColor" stroke-width="2" marker-end="url(#grA)"/><text x="300" y="70" style="font-size:12px">書いてあれば、これだけが使われる。</text><text x="300" y="87" style="font-size:12px">並べなかったメンバーは読み書きされない。</text><text x="300" y="138" style="font-size:12px">書いたキーだけ差し替え、残りは 3 のまま。</text><text x="300" y="155" style="font-size:12px">メンバーを足せば 3 が自動で拾う。</text><text x="300" y="206" style="font-size:12px">コンストラクターや private があると使えない。</text><text x="300" y="223" style="font-size:12px">その型は 1 を書く必要がある。</text><text x="16" y="268" style="font-size:12px">どの段階でも、メンバー 1 つの読み書きはラッパー（glz::quoted_num など）で変えられる。</text><text x="16" y="287" style="font-size:12px">C++26 の P2996 が使えるなら、3 の中身が置き換わる（128 個の上限なし。非集成体も可）。</text></svg>

## メタデータの詳細 {#meta}

### リフレクションの結果を確かめる

Glaze のリフレクションはコンパイル時に働きます。結果は `glz::refl<T>` から取り出せます。公式の最初の例はメンバー数とキー名を `static_assert` で確かめるものです。

```cpp
struct T {
  int a{};                      // 0 番目のメンバー。キーは "a"
  std::string str{};            // 1 番目のメンバー。キーは "str"
  std::array<float, 3> arr{};   // 2 番目のメンバー。固定長の配列も 1 メンバー
};

static_assert(glz::refl<T>::size == 3);       // メンバーの数。コンパイル時に決まる
static_assert(glz::refl<T>::keys[0] == "a");  // 0 番目のキー名。宣言した順に並ぶ
```

`size` と `keys` は実行時に何も計算しません。コンパイルが通れば構造体のメンバーが 3 つで、先頭の名前が `a` だと保証されます。メンバーを足し忘れたときや順番を入れ替えたときにコンパイルで気づく用途にも使えます。これは公式の例を言い換えた使い方の提案です。

### reflectable と has_reflect

Glaze には型がリフレクションできるかを調べるコンセプトが 2 つあります。

`glz::reflectable<T>` はメタデータなしで自動にリフレクションできる集成体の型を表します。名前のとおり「構造体だけを見て名前が取れる型」です。`glz::meta` の特殊化を持つ型はこれを満たしません。

`glz::has_reflect<T>` は `glz::reflect<T>` を実体化できる型を全部表します。集成体に加えて `glz::meta` を持つ型（`glaze_object_t`、`glaze_array_t`、`glaze_enum_t` など）と `std::map` や `std::unordered_map` のように読める連想配列も含みます。今後 `reflect<T>` の特殊化が増えても、このコンセプトは自動で追従します。実体化できるかどうかで判定しているからです。

違いはコードで見ると分かります。

```cpp
// 集成体。reflectable でもあり has_reflect でもある
struct Aggregate {
  int value;                    // 何も書かなくても名前 "value" が取れる
};

// glz::meta を持つ構造体。reflectable ではないが has_reflect ではある
struct WithMeta {
  int x;
  double y;
};

template <>
struct glz::meta<WithMeta> {
  using T = WithMeta;                                          // &T::x を短く書くための別名
  static constexpr auto value = glz::object(&T::x, &T::y);     // メンバーを明示して並べる
};

static_assert(glz::reflectable<Aggregate>);   // true: 集成体
static_assert(glz::has_reflect<Aggregate>);   // true: reflect<T> が使える

static_assert(!glz::reflectable<WithMeta>);   // false: meta の特殊化があるので「純粋」ではない
static_assert(glz::has_reflect<WithMeta>);    // true: meta 経由で reflect<T> が使える

// どちらの型でも reflect<T> を安全に使える
constexpr auto aggregate_size = glz::reflect<Aggregate>::size;  // 1
constexpr auto meta_size = glz::reflect<WithMeta>::size;        // 2
```

使い分けは次のとおりです。メタデータのない集成体だけを対象にしたいなら `reflectable<T>` を使います。`glz::reflect<T>` を安全に呼べるかを確かめたいときやメタデータの有無を問わず動くジェネリックなコードを書くときは `has_reflect<T>` を使います。

```cpp
// reflect<T> を持つ型なら何でも受け取る関数。コンセプトが引数の型を制限する
template <glz::has_reflect T>
void print_field_count(const T& obj) {
  std::cout << "Type has " << glz::reflect<T>::size << " fields\n";  // メンバー数を表示
}

print_field_count(Aggregate{});  // 集成体でも動く
print_field_count(WithMeta{});   // glz::meta を持つ型でも動く
```

### glz::convert_struct

`glz::convert_struct` はリフレクションの応用例として公式が挙げている関数です。メンバー名が同じ 2 つの構造体の間で、値をコピーします。名前が一致しないメンバーがあると、コンパイルエラーになります。コピー先が `std::optional` でも構いません。

たとえば、保存用の構造体と画面表示用の構造体で、メンバーだけは同じ名前にそろえておけば、変換の関数を書かずに済みます。

```cpp
struct a_type {
  float fluff = 1.1f;           // 既定値は 1.1
  int goo = 1;
  std::string stub = "a";
};

struct b_type {
  float fluff = 2.2f;           // a_type と同じ名前・同じ型のメンバー
  int goo = 2;
  std::string stub = "b";
};

struct c_type {
  std::optional<float> fluff = 3.3f;       // 名前が同じで型が optional
  std::optional<int> goo = 3;
  std::optional<std::string> stub = "c";
};
```

3 つの型を準備しました。a と b は名前も型も同じです。c は同じ名前で型が `std::optional` です。

```cpp
suite convert_tests = [] {                       // 公式のテスト（boost::ut）の書き方
  "convert a to b"_test = [] {
    a_type in{};                                 // 入力側（値は 1.1, 1, "a"）
    b_type out{};                                // 出力側（値は 2.2, 2, "b"）

    glz::convert_struct(in, out);                // in の各メンバーを、同じ名前の out へコピーする

    expect(out.fluff == 1.1f);                   // 値が入れ替わっている
    expect(out.goo == 1);
    expect(out.stub == "a");
  };

  "convert a to c"_test = [] {
    a_type in{};
    c_type out{};

    glz::convert_struct(in, out);                // 値から optional への代入になる

    expect(out.fluff.value() == 1.1f);           // optional の中身にコピーされている
    expect(out.goo.value() == 1);
    expect(out.stub.value() == "a");
  };

  "convert c to a"_test = [] {
    c_type in{};
    a_type out{};

    glz::convert_struct(in, out);                // optional から値への代入。中身が入っている前提

    expect(out.fluff == 3.3f);
    expect(out.goo == 3);
    expect(out.stub == "c");
  };
};
```

公式のテストでは a から b、a から c、c から a の 3 方向を試しています。c から a は optional に値が入っていたので動きました。空の optional を渡したときにどうなるかは、公式のドキュメントに書かれていません。

### 純粋なリフレクション {#pure}

メタデータを 1 行も書かずに構造体を読み書きできる仕組みを公式は**純粋なリフレクション**（pure reflection）と呼びます。Clang・MSVC・GCC で、集成体初期化ができる構造体に対して使えます。

集成体初期化ができる条件は公式の説明では次の 4 つです。ユーザーが宣言したコンストラクターがない。ユーザーが宣言した（または継承した）コンストラクターがない。private や protected の非静的データメンバーがない。仮想基底クラスがない。

マクロも `glz::meta` も要りません。リフレクションはユーザーから隠れた所で、コンパイル時に計算されます。この性質を満たす型は先に出てきた `glz::reflectable<T>` を満たします。メタデータを持つ型も含めてリフレクションを使えるか知りたいなら `glz::has_reflect<T>` を使います。

純粋なリフレクションを使うと決めた後でもキーを 2 つ 3 つ改名したくなることはあります。その場合は `glz::meta<T>` に `modify` を書きます。既存のメンバーは純粋なリフレクションのままで、書いたキーだけが変わるか足されます（詳しくは [modify](#modify)）。もちろん完全な `glz::meta` の `value` を書けば、既定のリフレクションを丸ごと置き換えます。

C++26 のコンパイラなら P2996 のリフレクションを土台にできます。そのときは、公式によれば 128 メンバーの上限もなくなり実装も単純になります（[P2996](#p2996)）。

### 構造体を位置で決まる配列として扱う {#as-array}

JSON の世界には構造体の代わりに配列を使うデータがあります。`["Joe","Doe","London","Chamber St"]` のように名前を省いて並びだけで意味を持たせる形です。サイズが小さくなるので座標や色のような短いデータでよく見かけます。C++ の側は名前つきの構造体で持ちたいとき `glz::as_array<&T::member>` でメンバーを包みます。

```cpp
struct Person_details {
  std::string_view name;        // 配列の 0 番目に対応する
  std::string_view surname;     // 1 番目
  std::string_view city;        // 2 番目
  std::string_view street;      // 3 番目
};

struct Person {
  int id{};
  Person_details person{};      // JSON では配列で受け取りたいメンバー
};

template <>
struct glz::meta<Person> {
  using T = Person;
  static constexpr auto value = glz::object(
      "id", &T::id,                              // 普通のメンバーはそのまま
      "person", glz::as_array<&T::person>        // この配列を Person_details として読む
  );
};
```

`Person_details` には何もメタデータを書いていないことに注目してください。`as_array` は包んだ型のリフレクション（純粋なリフレクションか明示した `glz::meta`）を使って、配列の何番目をどのメンバーに入れるかを決めます。書き出すときも同じ順で配列にします。

```cpp
std::string_view payload = R"({
   "id": 1,
   "person": ["Joe", "Doe", "London", "Chamber St"]
})";                                                   // person が配列で届く

Person p{};
if (auto ec = glz::read_json(p, payload); ec) {        // 戻り値のエラーを必ず調べる
  throw std::runtime_error(glz::format_error(ec, payload));  // 位置つきのエラー文を作って投げる
}

auto out = glz::write_json(p).value();
// out == R"({"id":1,"person":["Joe","Doe","London","Chamber St"]})"   書き戻しも配列になる
```

公式はこのラッパーが JSON だけでなく BEVE・CSV・TOML など Glaze のあらゆる形式で使えると書いています。

#### 型そのものを配列として扱う（reflect_array）

`as_array` はメンバーを包む仕組みなので、「配列の配列」のように配列の形をした構造体がコンテナの直下に現れるときは使えません。そのときは、型そのものに `glz::reflect_array{}` というメタデータを付けます。`glz::array(&T::x, &T::y, ...)` のようにメンバーを並べ上げなくて済みます。

```cpp
struct Point {
  double x{};                   // 配列の 0 番目
  double y{};                   // 1 番目
  std::string label{};          // 2 番目
};

template <>
struct glz::meta<Point> {
  static constexpr auto value = glz::reflect_array{};    // この型は位置で決まる配列として読み書きする
};

std::string_view payload = R"([[1,2,"a"],[3,4,"b"]])";   // 配列の配列

std::vector<Point> points{};
if (auto ec = glz::read_json(points, payload); ec) {
  throw std::runtime_error(glz::format_error(ec, payload));
}

auto out = glz::write_json(points).value();
// out == R"([[1,2,"a"],[3,4,"b"]])"                      そのまま書き戻せる
```

`glz::reflect_array{}` は全メンバーを宣言順に並べた `glz::array(...)` と同じメタデータを作ります。どの形式でも型が位置で決まる配列として動きます。クラスの中の `struct glaze { static constexpr auto value = glz::reflect_array{}; };` という局所メタにも使えます。

### 独自の to と from が負けるとき

!!! warning "公式の注意（CUSTOMIZATION NOTE）"
    自分で `to<JSON>` や `from<JSON>` を特殊化して書いたとき `glz::meta` を書いていない型では、リフレクションの仕組みが自作の特殊化より優先されることがあります。リフレクションは「その型に特殊化がない」ことを見分けようとしますが、いつも見分けられるとは限りません。

解決策は 2 つです。クラスに `static constexpr auto glaze_reflect = false;` を足すとその型は純粋なリフレクションの対象から外れます。または、その型に `glz::meta` を書きます。独自の to / from の詳細は [自作のラッパーと from / to](#custom) にあります。

### リフレクションの数え間違いを防ぐ（make_reflectable）

コンストラクターを持つ構造体は集成体ではないので `glz::meta` を書いてメンバーを列挙します。ところが、そういう型を別の構造体のメンバーにすると、外側の構造体のメンバーの数え方が狂うことがあります。公式の対処はコンストラクターを 1 つ足すことです。`my_struct(glz::make_reflectable) {}` と書くと数え上げが正しく働きます。

```cpp
struct V2 {
  float x{};
  float y{};

  V2(glz::make_reflectable) {}              // 数え上げ用のコンストラクター。本体は空でよい
  V2() = default;                           // 既定の構築も残す

  V2(V2&&) = default;                       // ムーブ。ユーザー宣言があるので集成体ではなくなる
  V2(const float* arr) : x(arr[0]), y(arr[1]) {}   // 配列から作る独自のコンストラクター
};

template <>
struct glz::meta<V2> {
  static constexpr auto value = object(&V2::x, &V2::y);   // 集成体ではないので、メンバーを明示する
};

struct V2Wrapper {
  V2 x{};                                   // make_reflectable のコンストラクターがないと、リフレクションが働かない
};
```

最後のコメントは公式のものをそのまま日本語にしたものです。なぜ数え間違いが起きるのかは公式に説明がありません。純粋なリフレクションがメンバーの数を調べるときにコンストラクターの引数の形を使っているためだと筆者は推測しますが、確かめていません。

### キー名を一括で変える（rename_key） {#rename}

メンバー名の `first_name` を JSON では `firstName` にしたいというような場合にメンバーごとにキーを書くのは手間です。`glz::meta<T>` に `rename_key` という関数を書くと全メンバーの名前を 1 つの関数で変換できます。変換はコンパイル時に済み実行時に文字列は作られません。書き出しにも読み込みにも効きます。

C++ のメンバー名を使うので、Glaze が使うキーの表（コンパイル時のハッシュ表）が、変換後の名前で作られます。ですから実行時の速さは変わりません。公式は用途として命名規則の違い（キャメルケースとスネークケース）、キーの形式が決まっている外部 API、接頭辞や接尾辞の追加、メンバー名を変えても JSON との互換性を保つを挙げています。

基本の形は `std::string_view` を受けて `std::string_view` を返す静的関数です。

```cpp
struct my_struct_t {
  std::string member_name{};
};

template <>
struct glz::meta<my_struct_t> {
  static constexpr std::string_view rename_key(const std::string_view key) {
    // key には C++ のメンバー名が 1 つずつ渡される。返した文字列が JSON のキーになる
    return transformed_key;    // 公式の説明用の疑似コード。transformed_key は定義されていない
  }
};
```

#### 特定のキーだけ変える

関数の中で名前を比べて変えたいものだけ別の名前を返します。

```cpp
struct renamed_t {
  std::string first_name{};
  std::string last_name{};
  int age{};
};

template <>
struct glz::meta<renamed_t> {
  static constexpr std::string_view rename_key(const std::string_view key) {
    if (key == "first_name") {
      return "firstName";       // 文字列リテラルを返す。リテラルは寿命の心配がない
    } else if (key == "last_name") {
      return "lastName";
    }
    return key;                 // 変えないものはそのまま返す
  }
};
```

```cpp
renamed_t obj{};
std::string buffer{};

// 書き出し
glz::write_json(obj, buffer);
// 出力: {"firstName":"","lastName":"","age":0}

// 読み込み
buffer = R"({"firstName":"Kira","lastName":"Song","age":29})";
glz::read_json(obj, buffer);
// obj.first_name == "Kira"（読み込みでも新しいキーを使う）
// obj.last_name == "Song"
// obj.age == 29
```

#### 全部のキーに同じ変換をかける

`std::string` を返す版なら文字列を組み立てられます。公式の例はすべてのキーに `_name` を足すものです。

```cpp
struct suffixed_keys_t {
  std::string first{};
  std::string last{};
};

template <>
struct glz::meta<suffixed_keys_t> {
  static constexpr std::string rename_key(const auto key) {
    return std::string(key) + "_name";    // コンパイル時に評価されるので、実行時の確保は起きない
  }
};
```

```cpp
suffixed_keys_t obj{};
std::string buffer{};

glz::write_json(obj, buffer);
// 出力: {"first_name":"","last_name":""}

buffer = R"({"first_name":"Kira","last_name":"Song"})";
glz::read_json(obj, buffer);
// obj.first == "Kira"
// obj.last == "Song"
```

戻り値の型は `const char*` か `std::string_view`（文字列リテラルの変換用）か `std::string`（文字列を組み立てるとき）です。`std::string` を返す場合も公式の説明では全部コンパイル時に処理されます。

#### 命名規則の変換器

キャメルケースやスネークケースのような決まった変換なら自分で関数を書かなくても、変換器を継承するだけで済みます。`glz::meta<T>` を変換器の構造体から継承して宣言します。

```cpp
struct my_struct {
  int user_id = 123;
  std::string first_name = "John";
  bool is_active = true;
};

// 命名規則を 1 つ選んで、次のうちのどれか 1 行だけを書く（複数同時には書けない）
template <> struct glz::meta<my_struct> : glz::camel_case {};           // {"userId":123,"firstName":"John","isActive":true}
template <> struct glz::meta<my_struct> : glz::pascal_case {};          // {"UserId":123,"FirstName":"John","IsActive":true}
template <> struct glz::meta<my_struct> : glz::snake_case {};           // {"user_id":123,"first_name":"John","is_active":true}
template <> struct glz::meta<my_struct> : glz::screaming_snake_case {}; // {"USER_ID":123,"FIRST_NAME":"John","IS_ACTIVE":true}
template <> struct glz::meta<my_struct> : glz::kebab_case {};           // {"user-id":123,"first-name":"John","is-active":true}
template <> struct glz::meta<my_struct> : glz::screaming_kebab_case {}; // {"USER-ID":123,"FIRST-NAME":"John","IS-ACTIVE":true}
template <> struct glz::meta<my_struct> : glz::lower_case {};           // {"userid":123,"firstname":"John","isactive":true}
template <> struct glz::meta<my_struct> : glz::upper_case {};           // {"USERID":123,"FIRSTNAME":"John","ISACTIVE":true}
```

8 種類の変換器が公式の例のとおり用意されています。入力と出力の関係は次のとおりです。

- `camel_case`: `hello_world` を `helloWorld` にする。
- `pascal_case`: `hello_world` を `HelloWorld` にする。
- `snake_case`: `helloWorld` を `hello_world` にする。
- `screaming_snake_case`: `helloWorld` を `HELLO_WORLD` にする。
- `kebab_case`: `hello_world` を `hello-world` にする。
- `screaming_kebab_case`: `hello_world` を `HELLO-WORLD` にする。
- `lower_case`: `HelloWorld` を `helloworld` にする。
- `upper_case`: `HelloWorld` を `HELLOWORLD` にする。

変換の関数は単独でも使えます。

```cpp
std::string camel = glz::to_camel_case("hello_world");        // "helloWorld"
std::string snake = glz::to_snake_case("XMLParser");          // "xml_parser"（頭字語をまとめて 1 語として扱う）
std::string kebab = glz::to_kebab_case("HTTPSConnection");    // "https-connection"
```

公式の実装メモは 4 点です。`XMLParser` のような頭字語を賢く扱う。数字は識別子の中で保たれる。読み込みと書き出しで同じ変換器が使える（双方向）。すべての変換が `constexpr` でコンパイル時に終わるので、実行時の負担がない。

#### 型を見て名前を決める（インデックス版の rename_key）

文字列だけを見る `rename_key` ではメンバーの型で処理を変えられません。もう 1 つの形、`template <size_t Index> static constexpr auto rename_key()` はメンバーの番号 `Index` を受け取ります。番号から型は `glz::member_type_t<T, Index>`、名前は `glz::member_nameof<Index, T>` で得られます。

公式の例 1 は列挙型のメンバーのキーをメンバー名ではなく列挙型の型名にするものです。

```cpp
namespace mylib {
  enum struct MyEnum { First, Second };
  enum struct MyFlag { Yes, No };
}

// 列挙型を Glaze に登録する（文字列で読み書きするため）
template <>
struct glz::meta<mylib::MyEnum> {
  using enum mylib::MyEnum;                         // 名前を修飾なしで書けるようにする
  static constexpr auto value = enumerate(First, Second);
};

template <>
struct glz::meta<mylib::MyFlag> {
  using enum mylib::MyFlag;
  static constexpr auto value = enumerate(Yes, No);
};

struct AppContext {
  int num{};
  mylib::MyEnum e{};          // 通常のキーは "e"
  mylib::MyFlag f{};          // 通常のキーは "f"
};

template <>
struct glz::meta<AppContext> {
  template <size_t Index>
  static constexpr auto rename_key() {
    using MemberType = glz::member_type_t<AppContext, Index>;   // Index 番目のメンバーの型

    if constexpr (std::is_enum_v<MemberType>) {
      return glz::name_v<MemberType>;                           // 列挙型なら型名をキーにする
    } else {
      return glz::member_nameof<Index, AppContext>;             // それ以外はメンバー名のまま
    }
  }
};
```

```cpp
AppContext obj{42, mylib::MyEnum::Second, mylib::MyFlag::Yes};
std::string json = glz::write_json(obj).value();
// 出力: {"num":42,"mylib::MyEnum":"Second","mylib::MyFlag":"Yes"}
```

名前空間つきの型名がそのままキーになります。名前空間を取り除きたいならコンパイル時に文字列を切り出します（公式の例 2）。

```cpp
template <>
struct glz::meta<AppContext> {
  template <size_t Index>
  static constexpr auto rename_key() {
    using MemberType = glz::member_type_t<AppContext, Index>;

    if constexpr (std::is_enum_v<MemberType>) {
      constexpr auto full_name = glz::name_v<MemberType>;                // "mylib::MyEnum"
      constexpr size_t pos = full_name.rfind("::");                      // 最後の "::" の位置
      return (pos == std::string_view::npos)
                 ? full_name                                             // "::" がなければそのまま
                 : full_name.substr(pos + 2);                            // "::" の後ろだけを取る
    } else {
      return glz::member_nameof<Index, AppContext>;
    }
  }
};
// 出力: {"num":42,"MyEnum":"Second","MyFlag":"Yes"}
```

例 3 は型で処理を分ける例です。列挙型は型名、整数は元の名前、そのほかはキャメルケースにします。

```cpp
struct MixedTypes {
  std::string name{};
  int count{};
  Status status{};              // 列挙型（Status の定義は公式の例にない）
};

template <>
struct glz::meta<MixedTypes> {
  template <size_t Index>
  static constexpr auto rename_key() {
    using MemberType = glz::member_type_t<MixedTypes, Index>;
    constexpr auto name = glz::member_nameof<Index, MixedTypes>;       // 元のメンバー名

    if constexpr (std::is_enum_v<MemberType>) {
      return glz::name_v<MemberType>;           // 列挙型には型名を使う
    } else if constexpr (std::is_integral_v<MemberType>) {
      return name;                              // 整数は元の名前を保つ
    } else {
      return glz::to_camel_case(name);          // それ以外はキャメルケース
    }
  }
};
```

例 4 は型を使わない単純な変換です。`x` と `y` を大文字にします。

```cpp
struct Point {
  double x{};
  double y{};
};

template <>
struct glz::meta<Point> {
  template <size_t Index>
  static constexpr auto rename_key() {
    constexpr auto name = glz::member_nameof<Index, Point>;   // Index 番目のメンバー名

    if constexpr (name == "x") return "X";                    // コンパイル時に分岐する
    else if constexpr (name == "y") return "Y";
    else return name;
  }
};

Point p{3.14, 2.71};
std::string json = glz::write_json(p).value();
// 出力: {"X":3.14,"Y":2.71}
```

インデックス版の長所として公式は型を見て決められることどんな変換も書けること、実行時の負担がないこと複数の方針を組み合わせられること自動のリフレクションにそのまま使えることを挙げています。守る決まりは 3 つあります。戻り値は `std::string_view` に変換できる型にする。文字列版とインデックス版は同時に書けない。1 つの型に書ける `rename_key` は 1 種類だけ。

使い分けは次のとおりです。キーの文字列の中身を見て変換するなら `rename_key(const std::string_view key)` を使います。メンバーの型や番号が必要なら `template <size_t Index> rename_key()` です。決まった命名規則に直したいだけなら `glz::camel_case` のような変換器を継承するのが一番短くなります。

#### エスケープが要るキー

書き出しではキーはそのまま出力されます。ですから改名したキーに `"` や `\`、制御文字（0x00 から 0x1F）が入ると、不正な JSON になります。

```cpp
static constexpr std::string_view rename_key(const std::string_view key) {
  if (key == "x") return R"(he said "hi")";   // {"he said "hi"":0} と書き出される。不正な JSON
  return key;
}
```

直す方法は 2 つあります。エスケープした形を自分で書くか `glz::escape_unicode` でコンパイル時に作ります。

```cpp
static constexpr std::string_view rename_key(const std::string_view key) {
  if (key == "x") return glz::escape_unicode<R"(he said "hi")">;   // 引用符がエスケープされた形になる
  return key;
}
// 書き出し: {"he said \"hi\"":0}
```

`glz::meta` の `value` に直接書くキーも同じです。

```cpp
template <>
struct glz::meta<my_struct> {
  using T = my_struct;
  static constexpr auto value = object(escape_unicode<R"(he said "hi")">, &T::x);   // キー名の位置にも使える
};
```

ASCII でない文字（日本語やユーロ記号など）には、この処理は要りません。生の UTF-8 は JSON のキーとして正しく、Glaze は正しく読み書きします。

```cpp
static constexpr auto value = object("€uro", &T::x);   // {"€uro":0} と書き出される。これは正しい JSON
```

`escape_unicode` は非 ASCII の文字も `\uXXXX` に変えます。たとえば `glz::escape_unicode<"€uro">` は `{"€uro":0}` と書きます。同じ意味の文字列でもバイト列は違います。JSON はエスケープされたキーと生の UTF-8 のキーを同じとみなしますから、非 ASCII のキーに `escape_unicode` を使うのは、エスケープされた形で届く入力に合わせたいときだけにします。

`glz::escape_unicode` は constexpr の `std::string` が必要です。`_GLIBCXX_USE_CXX11_ABI=0` でコンパイルするときは使えません。公式は判定用に `GLZ_HAS_CONSTEXPR_STRING` マクロと `glz::has_constexpr_string` を挙げています。

## modify：一部のキーだけを変える {#modify}

純粋なリフレクションはメンバーを足しても自動で拾ってくれるのが取り柄です。ところが、1 つだけキーを変えたいという理由で `glz::meta<T>::value` に全メンバーを並べると、その取り柄を失います。メンバーを足して並べ忘れると、黙って無視されます。

`glz::meta<T>` に `static constexpr auto modify = glz::object(...);` を書くと純粋なリフレクションを残したまま改名・別名・新しいキーの追加だけができます。メンバーを後から足しても自動で拾われます。公式は次の場面で `modify` を勧めています。

- 一部のフィールドだけを改名し、残りは純粋なリフレクションに任せたいとき。
- 構造体の定義を複製せずに別の JSON のフィールド名（別名）を足したいとき。
- 計算した値や補助的な見え方をリフレクションしたメンバーと並べて出したいとき。

出力の形をすべて自分で決めたいとき（メンバーを省く、並びを全部指定する形式ごとに混ぜる）は、これまでどおり `value` を使います。

### 基本の使い方

```cpp
struct point {
  double x{};
  double y{};
};

// x を改名し、y に別のキーを付け、計算した大きさを追加キーにする
template <> struct glz::meta<point> {
  static constexpr auto modify = glz::object(
      "real", &point::x,                    // 既定のキー x を real に改名
      "imag", &point::y,                    // 既定のキー y を imag に改名
      "radius", [](auto& self) {            // 追加のキー。ラムダが値を計算する
        return std::hypot(self.x, self.y);  // 原点からの距離（3, 4 なら 5）
      }
  );
};
```

`point{3, 4}` を書き出すと次の JSON になります。

```json
{"real":3,"imag":4,"radius":5}
```

元のメンバーの一覧はそのまま使われます。変わるのは名前を上書きしたキーだけです。`modify` で触れなかったメンバーは自動で付いた名前と順番を保ちます。

### 一部のキーだけ上書きする

メンバーの多い構造体のうち数個だけ手を入れる場合の例です。

```cpp
struct server_status {
  std::string name;                       // 純粋なリフレクションがこのキーを作る
  std::string region;                     // これも
  uint64_t active_sessions;               // これも
  std::optional<std::string> maintenance; // 空なら出力されない型
  double cpu_percent{};
};

template <> struct glz::meta<server_status> {
  static constexpr auto modify = glz::object(
      "maintenance_alias", [](auto& self) -> auto& { return self.maintenance; },  // 同じメンバーを別のキーでも見せる
      "cpuPercent", &server_status::cpu_percent                                    // cpu_percent を cpuPercent に改名
  );
};
```

書き出した結果は元のフィールドが残り 2 つの変更が足された形になります。

```json
{
  "name": "edge-01",
  "region": "us-east",
  "active_sessions": 2412,
  "maintenance": "scheduled",
  "cpuPercent": 73.5,
  "maintenance_alias": "scheduled"
}
```

触ったのは `maintenance_alias` と `cpuPercent` だけです。`name`・`region`・`active_sessions`・`maintenance` は純粋なリフレクションがそのまま作ります。あとでメンバーを足しても外しても、その分は自動で追従します。

出力を見ると `cpuPercent` が元の `cpu_percent` の位置に置かれラムダで足したキーが最後に来ています。これは公式の出力例から読み取れる並びで、順序の規則を公式が明言しているわけではありません。

### メンバーを改名する

キーを上書きするにはメンバーへのポインターの前に文字列リテラルを置きます。

```cpp
static constexpr auto modify = glz::object(
    "first_name", &person::first,       // person::first のキーを first_name にする
    "last_name", &person::last
);
```

読み込みでも新しい名前が使われます。元の名前（`first`、`last`）は別名を足さない限り受け付けられません。古いデータの互換が要るなら次の「別名を足す」で両方を受けます。

### 別名を足す

別名は目的のメンバーへ転送するラムダ（または呼び出せるもの）です。

```cpp
static constexpr auto modify = glz::object(
    "id", &widget::identifier,                                      // 新しいキー
    "legacy_id", [](auto& self) -> auto& { return self.identifier; } // 古いキー。同じメンバーへの参照を返す
);
```

これで `"id"` も `"legacy_id"` も同じメンバーを読み書きします。読み込みで両方のキーが同じ入力に現れたときは、公式の説明では最後に出てきた値が使われます（別名が基の名前に勝つと書かれています）。

### 追加のキーで拡張する

`modify` のキーがリフレクションしたどのメンバーにも対応しなければ、それは拡張として扱われます。別の見え方や導出したデータを足すのに向いています。

```cpp
static constexpr auto modify = glz::object(
    "values", &complex_modify::records,                              // 通常のメンバーの改名
    "summary", [](auto& self) {                                       // 拡張。対応するメンバーがない
      return std::make_pair("count", self.records.size());          // 補助的な見え方の例。件数を返している
    }
);
```

拡張のキーはリフレクションした全メンバーに加えて出力されます。読み込みでは Glaze がその呼び出せるものを呼ぶので、内部のフィールドを好きに更新できます。

### コンテナや optional との組み合わせ

`modify` は既存のリフレクションの上に重なる仕組みなので、入れ子のコンテナや optional のメンバーでも普通に動きます。

```cpp
struct dashboard {
  std::vector<entry> items;                 // entry は公式の例にある別の構造体
  std::map<std::string, double> metrics;
  std::optional<int> flag;
};

template <> struct glz::meta<dashboard> {
  static constexpr auto modify = glz::object(
      "items", &dashboard::items,                                  // そのまま（改名なし）
      "items_alias", [](auto& self) -> auto& { return self.items; }, // 同じ配列の別名
      "stats", &dashboard::metrics,                                // metrics を stats に改名
      "flag_status", &dashboard::flag                              // flag を flag_status に改名
  );
};
```

追加の準備は要りません。Glaze は公開したメンバーの種類ごとに既存のコンテナ用の読み書きをそのまま使います。

### 守ること

- `modify` が考慮されるのは `glz::reflectable<T>` を満たすはずの集成体だけです。
- `modify` の中で使うラムダや関数オブジェクトは、代入に使うなら左辺値参照を返します。書き出し専用の追加なら値を返しても構いません。
- 既存のメンバーに対応しない呼び出せるものには、キーの文字列を必ず付けます。メンバーポインターならキーを推測してくれます。
- `skip`・`requires_key`・`unknown_read` のような `glz::meta` の他のフックは、`modify` と併用できます。
- 後から `value` の完全な特殊化を書けば、純粋なリフレクションも `modify` もまるごと上書きされます。

`modify` と `value` の選び方をまとめます。メンバー数個の改名、導出値の追加、別名の追加なら `modify` が向いています。メンバーを取り除くとき出力の順序が重要なとき関係のないデータを交ぜて書きたいときは `value` に戻します。

## ラッパー {#wrappers}

セーブデータの `int` を JSON では `"5"` のような文字列で受けたい。巨大な配列を上書きではなく追記で読みたい。0 から 120 の範囲を外れた年齢は、読んだ時点で弾きたい。こうした「このメンバーだけ読み書きの仕方を変えたい」要求のために Glaze は**ラッパー**を持っています。ラッパーはメタデータの中でメンバーポインターを包む書き方で、C++ のクラスそのものには手を入れません。

ラッパーはコンパイル時に「この値をどう読みどう書くか」を指定します。公式の一覧を索引として先に掲げます。説明はそれぞれの節にあります。

| ラッパー | 用途 |
|---|---|
| [`append_arrays`](#append-arrays) | 読み込み時に配列へ追記する |
| [`bools_as_numbers`](#bools-as-numbers) | 真偽値を数値で読み書きする |
| [`cast`](#cast) | 別の型に変換して読み書きする |
| [`quoted_num`](#quoted-num) | 数値を文字列で読み書きする |
| [`quoted`](#quoted) | 文字列に入った JSON を読み書きする |
| [`as_array`](#as-array-wrapper) | 構造体を位置で決まる配列にする |
| [`flatten_map`](#flatten-map) | マップを平らな配列にする |
| [`string_as_number`](#string-as-number) | 文字列を数値として読み書きする |
| [`unquoted`](#unquoted) | 引用符なしで書く |
| [`raw_string`](#raw-string) | エスケープを処理しない |
| [`escaped`](#escaped) | `raw_string` を打ち消す |
| [`escape_bytes`](#escape-bytes) | バイト列を完全にエスケープする |
| [`read_constraint`](#read-constraint) | 読み込み時に値を検証する |
| [`max_length`](#max-length) | 長さの上限（BEVE） |
| [`partial_read`](#partial-read-wrapper) | 既存の要素だけ読んで止める |
| [`invoke`](#invoke) | 関数を JSON から呼ぶ |
| [`write_float32` ほか](#write-float) | 浮動小数点の精度を制限する |
| [`float_format`](#float-format) | `std::format` の書式で書く |
| [`custom`](#custom-wrapper) | 読み書きの関数を自分で与える |
| [`manage`](#manage) | 読み込み後・書き出し前に関数を呼ぶ |
| `date_format`・`epoch_count` | 時刻の書式（解説していない） |

!!! note "形式が対応していないラッパー"
    ラッパーに対応していない形式は、ラッパーをそのまま書き出すのではなく、コンパイル時に拒否します。たとえば `glz::quoted`・`glz::raw_string`・`glz::escape_bytes` は JSON 用のラッパーなので、これを使った構造体は BEVE では読み書きできません。そういう構造体を別の形式でも使うには、そのメンバーを [skip](glaze-json.md#skip) で除外します。`skip` はすべての形式に効きます。

`glz::date_format` と `glz::epoch_count` はほかのラッパーと違って、メンバーポインターを非型テンプレート引数ではなく値の引数で渡します。`#include "glaze/chrono.hpp"` が必要で JSON のようなテキスト系の形式だけが対象です。公式は `chrono.md` に詳細があると書いていますが、このページを書くときには読んでいないので、解説していません。

### オプションとの関係

`glz::opts` は読み書きの挙動を決めるコンパイル時のオプション構造体です。多くのラッパーには対応するオプションがあります。ラッパーはメンバー 1 つだけの指定で、オプションは全体の指定です。

`quoted_num`・`string_as_number`・`unquoted`・`raw_string`・`structs_as_arrays` は継承して足すオプションです。既定の `glz::opts` のメンバーではありません。全体に使うには `glz::opts` を継承した自前のオプション構造体に足します。

```cpp
struct my_opts : glz::opts {
  bool quoted_num = true;          // 数値を引用符つきの文字列として扱う
  bool string_as_number = true;    // 文字列を数値として扱う
  bool unquoted = true;            // 文字列を引用符なしで書く
  bool raw_string = true;          // エスケープの処理を省く
  bool structs_as_arrays = true;   // 構造体を配列として書く
};
```

これは公式の説明用の例で全部を同時に有効にすると意味が矛盾するものもあります（引用符つき数値と引用符なし文字列など）。実際には、必要なものだけを足します。

### append_arrays：読み込みで配列に追記する {#append-arrays}

追記できる配列（`std::vector` など）に読み込むとき普通は中身が上書きされます。`glz::append_arrays` を付けると新しいデータが後ろに追加されます。小さな JSON を何回かに分けて受け取り 1 つの配列に貯めたいときに使えます。

対応するオプションは `bool append_arrays = true;` を足した自前のオプション構造体です（例: `struct append_arrays_opts : glz::opts { bool append_arrays = true; };`）。

```cpp
struct append_obj {
  std::vector<std::string> names{};              // 文字列の配列
  std::vector<std::array<int, 2>> arrays{};      // 要素が 2 個の配列の配列
};

template <>
struct glz::meta<append_obj> {
  using T = append_obj;
  static constexpr auto value = object("names", append_arrays<&T::names>,     // names を追記モードで読む
                                       "arrays", append_arrays<&T::arrays>);  // arrays も追記モード
};
```

使い方です。同じオブジェクトに 2 回読み込んで、追記されることを確かめます。

```cpp
append_obj obj{};
expect(not glz::read_json(obj, R"({"names":["Bob"],"arrays":[[0,0]]})"));   // 1 回目。エラーなし
expect(obj.names == std::vector<std::string>{"Bob"});                       // まだ 1 件
expect(obj.arrays == std::vector<std::array<int, 2>>{{0,0}});

expect(not glz::read_json(obj, R"({"names":["Liz"],"arrays":[[1,1]]})"));   // 2 回目。同じ obj に読む
expect(obj.names == std::vector<std::string>{"Bob", "Liz"});                // 上書きされず、後ろに足される
expect(obj.arrays == std::vector<std::array<int, 2>>{{0,0},{1,1}});
```

### bools_as_numbers：真偽値を 0 と 1 で扱う {#bools-as-numbers}

`true` と `false` ではなく `1` と `0` で届く（または送りたい）データがあります。`glz::bools_as_numbers` は真偽値を数値で読み書きします。対応するオプションは `bool bools_as_numbers = true;` を足した自前のオプション構造体です。

```cpp
struct bools_as_numbers_struct {
  bool a{};
  bool b{};
  bool c{};
  bool d{};

  struct glaze {                                  // クラス内に書く局所メタ
    using T = bools_as_numbers_struct;
    static constexpr auto value = glz::object(
        "a", glz::bools_as_numbers<&T::a>,        // a と b は 1 / 0 で扱う
        "b", glz::bools_as_numbers<&T::b>,
        &T::c, &T::d);                            // c と d は通常どおり true / false
  };
};
```

```cpp
std::string s = R"({"a":1,"b":0,"c":true,"d":false})";   // a と b は数値、c と d は真偽値
bools_as_numbers_struct obj{};
expect(!glz::read_json(obj, s));                          // 読み込みは成功する
expect(obj.a == true);                                    // 1 は true になる
expect(obj.b == false);                                   // 0 は false になる
expect(glz::write_json(obj) == s);                        // 書き戻すと元と同じ文字列になる
```

#### オプションで全体に適用する

メンバーごとにラッパーを付けず全体を数値にしたいときは、オプションを使います。

```cpp
std::string s = R"([1,0,1,0])";                    // 真偽値の配列が数値で届く
std::array<bool, 4> obj{};
struct bools_as_numbers_opts : glz::opts {
  bool bools_as_numbers = true;                    // 全体で、真偽値を数値として扱う
};
constexpr bools_as_numbers_opts opts{};            // コンパイル時の定数にする
expect(!glz::read<opts>(obj, s));                  // オプションを指定して読む
expect(glz::write<opts>(obj) == s);                // 同じオプションで書くと元に戻る
```

### cast：別の型に読み替える {#cast}

`glz::cast<&T::x, CastType>` はメンバー本来の型ではなく、指定した型で読み書きします。`static_cast` と同じ変換です。小数が書かれた JSON を整数メンバーに読み込むといった場面に使えます。

```cpp
struct cast_obj {
  int integer{};                                    // C++ では整数で持つ
};

template <>
struct glz::meta<cast_obj> {
  using T = cast_obj;
  static constexpr auto value = object("integer", cast<&T::integer, double>);   // JSON では double として読み書きする
};
```

```cpp
cast_obj obj{};
std::string buffer = R"({"integer":5.7})";          // JSON は小数
expect(not glz::read_json(obj, buffer));             // double として読んでから int に変換される
expect(obj.integer == 5);                            // 小数部は切り捨てられる
```

`5.7` が `5` になったのは `static_cast<int>` と同じ切り捨てだからです。四捨五入が欲しいときは `cast` ではなく [`custom`](#custom-wrapper) で変換を書きます（筆者の補足）。

cast を使った型を `std::map<MyId, T>` のキーに使うときは、BEVE が `cast` を認識して、cast 先の型と同じヘッダーを書きます。公式は強い型の ID を JSON・TOML・BEVE で使い回せると書いています。

### quoted_num：数値を文字列で読み書きする {#quoted-num}

数値が `"5"` のように引用符つきで届く API があります（JavaScript が 64 ビット整数を扱えない問題を避けるためによく使われます。これは筆者の補足です）。`glz::quoted_num` は数値を文字列として読み書きします。対応するオプションは `bool quoted_num = true;` です。

```cpp
struct foo {
  int x{};
};

template <>
struct glz::meta<foo> {
  using T = foo;
  static constexpr auto value = object("x", quoted_num<&T::x>);   // x を "5" のような文字列で扱う
};
```

```cpp
std::string input = R"({ "x": "5" })";                          // 数値が文字列で届く
foo obj{};
expect(!glz::read_json(obj, input));                             // "5" が 5 になる
expect(glz::write_json(obj) == R"({ "x": "5" })");               // 書き出しも文字列になる（公式の例の表記のまま）
```

公式は数値には `quoted` より `quoted_num` のほうが効率がよいと述べています。

### quoted：文字列に入った JSON を読み書きする {#quoted}

`glz::quoted` は読むとき値をいったん文字列として読んでエスケープを外し、そのあと普通に読み直します。書くときは値をいったん書いてから文字列にして、エスケープを付けます。公式は「上位の JSON の中にエスケープされた JSON を保存するのに便利」と説明しています。

```cpp
struct client_state {
  uint64_t id{};
  std::map<std::string, std::vector<std::string>> layouts{};   // 文字列の中に JSON として保存されるデータ
};

template <>
struct glz::meta<client_state> {
  using T = client_state;
  static constexpr auto value = object("id", &T::id,
                                       "layouts", quoted<&T::layouts>);   // layouts は JSON を文字列に入れた形
};
```

```cpp
client_state obj{};
std::string input = R"({
"id": 4848,
"layouts": "{\"first layout\": [ \"inner1\", \"inner2\" ] }"
})";                                                             // layouts の値は、JSON を入れた文字列
expect(!glz::read_json(obj, input));                              // 文字列を解いて、さらに JSON として読む
expect(obj.id == 4848);
expect(obj.layouts.at("first layout") == std::vector<std::string>{"inner1", "inner2"});

std::string out{};
glz::write_json(obj, out);                                        // 書くときは、文字列として 1 段包む
expect(out == R"({"id":4848,"layouts":"{\"first layout\":[\"inner1\",\"inner2\"]}"})");
```

### as_array：位置で決まる配列として扱う {#as-array-wrapper}

位置で決まる JSON 配列を既存の構造体に読み込み書くときも配列で戻すラッパーです。`glz::object` の中でメンバーに `glz::as_array<&T::member>` を付けます。サーバーが小さな配列で送ってくるのに、C++ の側では名前つきの構造体で持ちたいというときに便利です。例と型全体を配列にする `glz::reflect_array{}` は [前の節](#as-array) に載せました。

```cpp
// 前の節の Person と Person_details を使う
std::string payload = R"({
   "id": 1,
   "person": ["Joe", "Doe", "London", "Chamber St"]
})";

Person p{};
expect(!glz::read_json(p, payload));                // 配列が構造体のメンバーに振り分けられる
expect(p.person.city == "London");                  // 2 番目の要素が city になる

auto written = glz::write_json(p).value();
expect(written == R"({"id":1,"person":["Joe","Doe","London","Chamber St"]})");   // 配列で書き戻される
```

### flatten_map：マップを平らな配列にする {#flatten-map}

キーが固定長の値（`std::pair<int, int>` など）のマップは、JSON のオブジェクトのキー（文字列）にできません。`glz::flatten_map` はマップのキーと値を `[キーの要素..., 値]` の順に並べた 1 つの配列にします。ヘッダー `glaze/json/flatten_map.hpp` を別に取り込みます。

```cpp
#include "glaze/json/flatten_map.hpp"      // 任意のヘッダー。flatten_map を使うときだけ要る
```

`glz::object` の中で `glz::flatten_map<&T::member>` を使います。

```cpp
struct pair_hash {                                     // pair のキーをハッシュするための関数オブジェクト
  size_t operator()(const std::pair<int, int>& value) const noexcept {
    return std::hash<int>{}(value.first) ^ (std::hash<int>{}(value.second) << 1);   // 2 つの値を混ぜる
  }
};

struct payload {
  std::unordered_map<std::pair<int, int>, std::string, pair_hash> map{};   // キーが pair のマップ
};

template <>
struct glz::meta<payload> {
  using T = payload;
  static constexpr auto value = glz::object("map", glz::flatten_map<&T::map>);   // map を平らな配列で扱う
};
```

```cpp
payload value{};
value.map[{1, 2}] = "example";                         // キー (1, 2)、値 "example"

std::string json{};
expect(!glz::write_json(glz::flatten_map<&payload::map>(value), json));   // 値を包んで書く
expect(json == R"([1,2,"example"])");                  // キーの 2 要素、続いて値が並ぶ

payload parsed{};
auto wrapped = glz::flatten_map<&payload::map>(parsed);   // 読み込み先を包む
expect(!glz::read_json(wrapped, json));
expect(parsed.map.at({1, 2}) == "example");            // 元のマップに戻る
```

エントリーが複数あれば `[1,2,"example",3,4,"another"]` のように 1 つの配列に続けて並びます。公式は対象を pair の範囲とキーを追加のメタデータなしで平らにできるマップ状のコンテナと説明しています。`std::pair`・タプル・Glaze の配列・`std::array` のような固定長のコンテナがキーにできます。

メタデータを定義せずに最上位のマップをそのまま書きたいときは、`glz::flatten_map_wrapper` で包みます。

```cpp
std::unordered_map<std::pair<int, int>, std::string, pair_hash> map{};
map[{1, 2}] = "example";

std::string json{};
expect(!glz::write_json(glz::flatten_map_wrapper{map}, json));    // マップを直接包む
expect(json == R"([1,2,"example"])");

std::unordered_map<std::pair<int, int>, std::string, pair_hash> parsed{};
auto wrapped = glz::flatten_map_wrapper{parsed};                  // 読み込み先を包む
expect(!glz::read_json(wrapped, json));
expect(parsed.at({1, 2}) == "example");
```

### string_as_number：文字列を数値として扱う {#string-as-number}

`glz::string_as_number` は JSON の数値を文字列として読み文字列を JSON の数値として書きます。`quoted_num` の逆向きの関係です。数値をそのままの桁で文字列に保存したい（桁の大きな数や高精度の小数を変換の誤差なく持ち回したい）ときに使えます（用途は筆者の補足）。対応するオプションは `bool string_as_number = true;` です。

```cpp
struct numbers_as_strings {
  std::string x{};                               // JSON では数値、C++ では文字列
  std::string y{};
};

template <>
struct glz::meta<numbers_as_strings> {
  using T = numbers_as_strings;
  static constexpr auto value = object("x", glz::string_as_number<&T::x>,   // x を数値として読み書きする
                                       "y", glz::string_as_number<&T::y>);
};
```

```cpp
std::string input = R"({"x":555,"y":3.14})";     // 数値で届く
numbers_as_strings obj{};
expect(!glz::read_json(obj, input));
expect(obj.x == "555");                           // 文字列として保存される
expect(obj.y == "3.14");                          // 桁もそのまま

std::string output;
glz::write_json(obj, output);                     // 数値として書き戻す
expect(input == output);
```

### unquoted：引用符なしで書く {#unquoted}

`glz::unquoted` は文字列に近い型を引用符なしで書き出します。すでに JSON の形をしている文字列をそのまま JSON に埋め込みたいときに便利です。対応するオプションは `bool unquoted = true;` です。

```cpp
struct unquoted_struct {
  std::string str{};
};

template <>
struct glz::meta<unquoted_struct> {
  using T = unquoted_struct;
  static constexpr auto value = object("str", glz::unquoted<&T::str>);   // str を引用符なしで書く
};
```

```cpp
suite unquoted_test = [] {
  unquoted_struct obj{.str = R"("Hello")"};      // 中身に、すでに引用符が入っている
  // unquoted がなければ、中の引用符はエスケープされていた
  expect(glz::write_json(obj) == R"({"str":"Hello"})");
};
```

公式のコメントのとおり `unquoted` を付けない場合は、`str` の中の引用符がエスケープされます。付けると文字列の中身がそのまま JSON の値の位置に出ます。結果の `"Hello"` は JSON の文字列として正しい形ですが、これは中身が正しい JSON だったからです。中身が不正な JSON のときの動きは、公式に書かれていません。公式の説明は書き出しについてだけで、読み込みでの挙動には触れていません。

### raw_string：エスケープを処理しない {#raw-string}

文字列にバックスラッシュのエスケープ（`\n` など）が入っていても、変換せずにそのまま読み書きするラッパーです。エスケープを解釈する処理を省くので、読み書きが速くなります。入力にエスケープが来ないと分かっているときやエスケープの中身に興味がないときに向いています。対応するオプションは `bool raw_string = true;` です。

```cpp
struct raw_stuff {
  std::string a{};
  std::string b{};
  std::string c{};

  struct glaze {
    using T = raw_stuff;
    static constexpr auto value = glz::object(&T::a, &T::b, &T::c);
  };
};

struct raw_stuff_wrapper {
  raw_stuff data{};                                            // 中の文字列すべてに raw_string が効く

  struct glaze {
    using T = raw_stuff_wrapper;
    static constexpr auto value{glz::raw_string<&T::data>};    // data 全体を包む（object ではなく直接渡す）
  };
};
```

ここでは `raw_stuff_wrapper` の `value` に `glz::object` を使わずラッパーを直接渡しています。包んだのは構造体 `data` でその中の文字列すべてに `raw_string` の効果が及びます。

```cpp
raw_stuff_wrapper obj{};
std::string buffer = R"({"a":"Hello\nWorld","b":"Hello World","c":"\tHello\bWorld"})";

expect(!glz::read_json(obj, buffer));
expect(obj.data.a == R"(Hello\nWorld)");            // \n は改行に変換されず、バックスラッシュと n のまま
expect(obj.data.b == R"(Hello World)");
expect(obj.data.c == R"(\tHello\bWorld)");          // \t と \b も同様

buffer.clear();
glz::write_json(obj, buffer);                       // 書くときも変換しない
expect(buffer == R"({"a":"Hello\nWorld","b":"Hello World","c":"\tHello\bWorld"})");   // 元に戻る
```

### escaped：raw_string を打ち消す {#escaped}

`glz::escaped` は `glz::raw_string` の効果を打ち消します。外側で `raw_string` を効かせておきつつ一部だけ通常のエスケープ処理に戻すという使い方を想定していると考えられます（筆者の推測）。

```cpp
struct raw_stuff_escaped {
  raw_stuff data{};

  struct glaze {
    using T = raw_stuff_escaped;
    static constexpr auto value{glz::escaped<&T::data>};   // data をエスケープ処理ありで扱う
  };
};
```

```cpp
raw_stuff_escaped obj{};
std::string buffer = R"({"a":"Hello\nWorld"})";

expect(!glz::read_json(obj, buffer));
expect(obj.data.a ==
       R"(Hello
World)");                                            // \n が実際の改行に変換されている

buffer.clear();
glz::write_json(obj, buffer);                        // 書き出しでは、改行が \n に戻る
expect(buffer == R"({"a":"Hello\nWorld","b":"","c":""})");
```

### escape_bytes：バイト列を完全にエスケープする {#escape-bytes}

C の文字配列（`char[]`）や `std::vector<char>` に入ったバイナリデータを完全にエスケープした JSON 文字列として読み書きするラッパーです。途中に `\0`（ヌル文字）や制御文字が入ったデータは、普通の文字列として扱うとそこで切れてしまいます。それを防ぎます。

メタデータの中で使うのが `glz::escape_bytes<&T::member>` で、その場限りの局所で使うのが `glz::escape_bytes_t{value}` です。

```cpp
struct binary_data {
  char data[4];                                       // ヌル文字を含みうる 4 バイト
};

template <>
struct glz::meta<binary_data> {
  using T = binary_data;
  static constexpr auto value = object("data", glz::escape_bytes<&T::data>);   // data をバイト列として完全にエスケープする
};
```

```cpp
binary_data obj;
obj.data[0] = 0;                                      // ヌル文字
obj.data[1] = 1;                                      // 制御文字
obj.data[2] = 0;
obj.data[3] = 2;

std::string out;
glz::write_json(obj, out);
expect(out == R"({"data":"\u0000\u0001\u0000\u0002"})");   // 全バイトが \u00XX の形で出る

binary_data obj2;
glz::read_json(obj2, out);                            // 読み戻すと、同じバイト列になる
expect(std::memcmp(obj.data, obj2.data, 4) == 0);
```

局所の `escape_bytes_t` はメタデータを書かずに 1 回だけ使いたいときのものです。

```cpp
char local_data[4] = {0, 'A', 0, 'B'};                     // ヌル文字を含む配列
std::string out;
glz::write_json(glz::escape_bytes_t{local_data}, out);     // 一時的に包んで書く
expect(out == R"("\u0000A\u0000B")");                      // A と B は普通の文字のまま

char read_back_data[4];
glz::read_json(glz::escape_bytes_t{read_back_data}, out);  // 包んで読む
expect(read_back_data[0] == 0);                            // 4 バイトとも元に戻る
expect(read_back_data[1] == 'A');
expect(read_back_data[2] == 0);
expect(read_back_data[3] == 'B');
```

### read_constraint：読み込み時に値を検証する {#read-constraint}

年齢が負の数だった名前が長すぎたといった値は、読み込んだ直後に弾きたいものです。`glz::read_constraint` は `glz::meta` の中、またはメンバー関数で読み込み時の制約を定義します。制約に違反するとその場で読み込みが打ち切られメッセージつきのエラーが返ります。

制約の関数は読み込み先のオブジェクトの参照と読み込んだ値を受け取って、`bool`（真なら合格）を返すラムダです。

```cpp
struct constrained_object {
  int age{};
  std::string name{};
};

template <>
struct glz::meta<constrained_object> {
  using T = constrained_object;
  static constexpr auto limit_age = [](const T&, int age) {
    return (age >= 0 && age <= 120);                       // 0 から 120 だけ合格
  };

  static constexpr auto limit_name = [](const T&, const std::string& name) {
    return name.size() <= 8;                               // 8 文字まで合格
  };

  static constexpr auto value = object(
      "age", read_constraint<&T::age, limit_age, "Age out of range">,       // 違反したときのメッセージ
      "name", read_constraint<&T::name, limit_name, "Name is too long">);   // 同上
};
```

#### フィールドの順序と省略されたメンバー

Glaze は JSON の入力にメンバーが現れた順番で読みます。入力を宣言順に並べ替えなくて済むようにした意図的な設計です。したがって `read_constraint` が頼れるのは、すでに入力に現れたフィールドだけです。オブジェクトの最終状態を検証したいときは、次に説明する `self_constraint` を使います。`self_constraint` はすべてのフィールドを読み終えてから動きます。

省略可能なメンバーは遅延して読まれます。入力にそのキーがなければメンバーは変わらず対応する `read_constraint` も評価されません。省略されたデータが制約に引っかからない、という保証になります。ただし、同じ C++ オブジェクトを何度も読み込むとあとの入力で省略されたフィールドは、前の値を保ちます。新しい状態を期待するなら毎回オブジェクトを作り直します。

#### read_constraint の検証を省く

速さが何より大切でデータが正しいと分かっているときは、`read_constraint` の検査を無効にできます。`skip_read_constraint = true` を足した自前のオプション構造体を使います。

```cpp
struct skip_constraint_opts : glz::opts {
  bool skip_read_constraint = true;               // read_constraint の評価を飛ばす
};

// 使い方
constexpr skip_constraint_opts opts{};
auto ec = glz::read<opts>(obj, buffer);           // 制約は定義されたままだが、評価されない
```

`glz::meta<T>` には `read_constraint` が定義されたままです。読み込みのときに評価されないだけなので、コンパイル時に検証のオン・オフを切り替えられます。

#### オブジェクト全体の検証（self_constraint）

複数のフィールドの組み合わせを検証するには、`self_constraint` を 1 つだけ書きます。すべてのメンバーを読み終えたあと 1 回だけ評価されるので、最終的な状態をもとに判断できます。

```cpp
struct cross_constrained {
  int age{};
  std::string name{};
};

template <>
struct glz::meta<cross_constrained> {
  using T = cross_constrained;

  static constexpr auto combined = [](const T& v) {
    return ((v.name.starts_with('A') && v.age > 10) || v.age > 5);   // 名前と年齢の組み合わせを見る
  };

  static constexpr auto value = object(&T::age, &T::name);
  static constexpr auto self_constraint = glz::self_constraint<combined, "Age/name combination invalid">;   // 違反時のメッセージ
};
```

もっと複雑な業務のルールも書けます。公式の例は登録リクエストのパスワードが 12 文字以上で、確認用と一致しユーザー名が空でないことを調べます。

```cpp
struct registration_request {
  std::string username{};
  std::string password{};
  std::string confirm_password{};
  std::optional<std::string> email{};
};

template <>
struct glz::meta<registration_request> {
  using T = registration_request;

  static constexpr auto strong_credentials = [](const T& value) {
    const bool strong_length = value.password.size() >= 12;           // 12 文字以上
    const bool matches = value.password == value.confirm_password;     // 確認用と一致
    const bool has_username = !value.username.empty();                 // ユーザー名が空でない
    return strong_length && matches && has_username;                   // 全部を満たせば合格
  };

  static constexpr auto value = object(
      &T::username,
      &T::password,
      &T::confirm_password,
      &T::email);

  static constexpr auto self_constraint = glz::self_constraint<strong_credentials,
      "Password must be at least 12 characters and match confirmation">;
};
```

`self_constraint` に違反すると読み込みは止まって `glz::error_code::constraint_violated` が、メッセージつきで返ります。

使い分けはメモリの状態で決めます。ほかのコードが読み込み途中のオブジェクトを観察しているときなど代入のたびにメモリが正しい状態であってほしいなら、個々のメンバーに `read_constraint` を付けます。制約はメンバーに書き込む前に働くので、不正な値は保存されません。`self_constraint` はフィールドを埋めたあとで働くため、複数のメンバーにまたがる問題は検出できますが、エラーが報告されるまでの間、オブジェクトが問題のあるデータを持っています。

#### self_constraint の検証を省く

`self_constraint` も `skip_self_constraint = true` で飛ばせます。速さが大切でデータが正しいと分かっているときまたは検証を後の段階に回したいときに使います。

```cpp
struct skip_constraint_opts : glz::opts {
  bool skip_self_constraint = true;               // self_constraint の評価を飛ばす
};

// 使い方
constexpr skip_constraint_opts opts{};
auto ec = glz::read<opts>(obj, buffer);
```

<svg class="fig flow" viewBox="0 0 720 250" role="img" aria-label="read_constraint はメンバーを書き込む前に、self_constraint は全メンバーを読んだあとに評価される流れ"><defs><marker id="grB" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">制約が評価されるタイミング</text><rect x="16" y="46" width="130" height="50" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="81" y="68" text-anchor="middle" style="font-size:12px;font-weight:600">キー "age" を読む</text><text x="81" y="86" text-anchor="middle" style="font-size:11px">値は 200</text><rect x="186" y="46" width="170" height="50" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="271" y="68" text-anchor="middle" style="font-size:12px;font-weight:600">read_constraint</text><text x="271" y="86" text-anchor="middle" style="font-size:11px">0〜120 か。書き込む前に調べる</text><rect x="396" y="46" width="130" height="50" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="461" y="68" text-anchor="middle" style="font-size:12px;font-weight:600">メンバーに代入</text><text x="461" y="86" text-anchor="middle" style="font-size:11px">合格したときだけ</text><rect x="566" y="46" width="138" height="50" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="635" y="68" text-anchor="middle" style="font-size:12px;font-weight:600">self_constraint</text><text x="635" y="86" text-anchor="middle" style="font-size:11px">全メンバーを読み終えてから</text><line x1="146" y1="71" x2="186" y2="71" stroke="currentColor" stroke-width="2" marker-end="url(#grB)"/><line x1="356" y1="71" x2="396" y2="71" stroke="currentColor" stroke-width="2" marker-end="url(#grB)"/><line x1="526" y1="71" x2="566" y2="71" stroke="currentColor" stroke-width="2" marker-end="url(#grB)" stroke-dasharray="5 4"/><text x="271" y="124" text-anchor="middle" style="font-size:12px">違反なら、ここで打ち切る</text><line x1="271" y1="98" x2="271" y2="112" stroke="currentColor" stroke-width="2"/><text x="14" y="168" style="font-size:12px">read_constraint: 入力に現れたキーだけを頼れる。不正な値はメモリに入らない。</text><text x="14" y="190" style="font-size:12px">self_constraint: 全メンバーがそろった状態を検証できる。違反が分かるまで、不正な値が入っている。</text><text x="14" y="212" style="font-size:12px">省略されたキーのメンバーは変わらず、read_constraint も評価されない。</text><text x="14" y="234" style="font-size:12px">どちらも、skip_read_constraint / skip_self_constraint で、コンパイル時に飛ばせる。</text></svg>

### max_length：長さの上限（BEVE） {#max-length}

悪意のある入力や壊れた入力が、「長さ 40 億の文字列」のようなデータを持ち込むとメモリを使い尽くされます。`glz::max_length<&T::x, N>` は BEVE のようなバイナリ形式から読むときに文字列の長さや配列の要素数の上限を、メンバーごとに決めます。文字列（`std::string`）は最大の文字数、配列やベクターは最大の要素数を制限します。公式は現在対応している形式を BEVE と書いています。

```cpp
struct user_input {
  std::string username;
  std::string bio;
  std::vector<int> scores;
  std::vector<std::string> tags;
};

template <>
struct glz::meta<user_input> {
  using T = user_input;
  static constexpr auto value = object(
      "username", glz::max_length<&T::username, 64>,    // 64 文字まで
      "bio", &T::bio,                                    // 上限なし
      "scores", glz::max_length<&T::scores, 100>,       // 100 要素まで
      "tags", glz::max_length<&T::tags, 10>             // 10 個の文字列まで
  );
};
```

```cpp
user_input obj{};
std::string buffer;

// 上限に収まるデータ
user_input valid{.username = "alice", .bio = "Hello!", .scores = {95, 87, 92}, .tags = {"cpp", "glaze"}};
glz::write_beve(valid, buffer);                          // BEVE で書く

auto ec = glz::read_beve(obj, buffer);                   // BEVE から読む
expect(!ec);                                              // 成功する

// 上限を超えるデータ
user_input oversized{.username = std::string(100, 'x'), .bio = "", .scores = {}, .tags = {}};
buffer.clear();
glz::write_beve(oversized, buffer);

ec = glz::read_beve(obj, buffer);
expect(ec.ec == glz::error_code::invalid_length);        // username が 64 文字を超えるので拒否される
```

要素が構造体の配列でも使えます。

```cpp
struct item {
  std::string name;
  int value;
  std::vector<double> data;
};

struct container {
  std::vector<item> items;
};

template <>
struct glz::meta<container> {
  using T = container;
  static constexpr auto value = object(
      "items", glz::max_length<&T::items, 50>           // 複雑な要素でも、最大 50 個まで
  );
};
```

すべての文字列・配列に同じ上限を課したいときは、オプションを使います。

```cpp
struct secure_opts : glz::opts {
  uint32_t format = glz::BEVE;                // BEVE の読み書きにする
  size_t max_string_length = 1024;            // 文字列 1 つにつき 1 KB まで
  size_t max_array_size = 10000;              // 配列 1 つにつき 10000 要素まで
};

auto ec = glz::read<secure_opts{}>(obj, buffer);
```

確保の上限と DoS 対策の詳細は公式の `security.md` にあるとのことですが、読んでいないので解説していません。

### partial_read：既存の要素だけ読んで止める {#partial-read-wrapper}

`glz::partial_read<&T::x>` は既存のオブジェクトや配列の要素にだけ読み込み残りの入力は解析せずに止まります。文書の先頭の情報（ヘッダー）を読んでから、残りの読み方を決めるときや配列の先頭の数要素だけが欲しいときに使えます。詳しくは [Glaze：JSON の詳細](glaze-json.md) にあります。

### invoke：関数を JSON から呼ぶ {#invoke}

`std::function` やメンバー関数を JSON の配列に入れた引数で呼び出します。引数の数は何個でも構いません。

```cpp
struct invoke_struct {
  int y{};
  std::function<void(int x)> square{};                  // 引数 1 個の関数。y に 2 乗を入れる
  void add_one() { ++y; }                               // 引数なしのメンバー関数

  // MSVC は、this をキャプチャするために、このコンストラクターが要る
  invoke_struct() {
    square = [&](int x) { y = x * x; };
  }
};

template <>
struct glz::meta<invoke_struct> {
  using T = invoke_struct;
  static constexpr auto value = object("square", invoke<&T::square>,     // "square": [5] で呼ぶ
                                       "add_one", invoke<&T::add_one>);  // "add_one": [] で呼ぶ
};
```

```cpp
std::string s = R"(
{
	"square":[5],
	"add_one":[]
})";                                                    // square を 5 で、add_one を引数なしで呼ぶ
invoke_struct obj{};
expect(!glz::read_json(obj, s));
expect(obj.y == 26);                                    // 5 * 5 + 1
```

`invoke` のメンバーは状態ではなく呼び出し口です。書き出す値が存在しないので書き出せません。読み込みはそのメンバーを呼ぶ動作になります。`invoke` のメンバーを書こうとすると、コンパイルエラーになります。出力から外すには `skip` を `glz::meta` に足して、`glz::operation::serialize` のときに真を返します。

```cpp
template <>
struct glz::meta<invoke_struct> {
  using T = invoke_struct;
  static constexpr auto value = object("square", invoke<&T::square>, "add_one", invoke<&T::add_one>);

  // 追加: invoke のメンバーは読み取り専用にする
  static constexpr bool skip(const std::string_view key, const glz::meta_context& ctx) {
    return ctx.op == glz::operation::serialize && (key == "square" || key == "add_one");   // 書き出しのときだけ省く
  }
};
```

公式の補足は 3 点です。v9.0.0 より前では `invoke` のメンバーは `[]`（メンバー関数ポインター）や `[[0]]`（値渡しの引数を持つ `std::function`）として書かれていましたが、どちらも意味のある出力ではありませんでした。構造体を書き出せるままにしたいなら上の `skip` を足します。この制約はすべての形式に当てはまります。`invoke` の読み込みは引数を JSON として解析するので JSON 専用で、他の形式で読もうとするとコンパイルエラーです。`glz::operation::parse` のときも真を返す `skip` を書けば、他の形式で構造体を読めますが、`skip` は形式に依存しないので JSON からメンバーを呼ぶこともできなくなります。

### write_float32・write_float64・write_float_full：精度を制限する {#write-float}

浮動小数点数を書き出すとき桁数を減らしたいことがあります。`double` の円周率を `float` の精度（`3.1415927`）で十分な場面です。

`glz::write_float32<&T::x>` は数値を `float32_t` の精度までで書き出します。`glz::write_float64` は `float64_t` の精度、`glz::write_float_full` は完全な精度で書きます。`write_float_full` は上位のオプションで指定された精度の制限を無効にするためのものです。

```cpp
struct write_precision_t {
  double pi = std::numbers::pi_v<double>;       // double の円周率

  struct glaze {
    using T = write_precision_t;
    static constexpr auto value = glz::object("pi", glz::write_float32<&T::pi>);   // float32 の精度で書く
  };
};
```

```cpp
write_precision_t obj{};
std::string json_float = glz::write_json(obj).value();
expect(json_float == R"({"pi":3.1415927})") << json_float;   // double なら 3.141592653589793 になる桁が、短くなる
```

公式は精度のラッパーは既定の `glz::opts` を含むどんなオプションでも動くと書いています。全部の浮動小数点数に同じ制限をかけるには、[`float_max_write_precision`](#float-precision-opts) を使います。

### float_format：std::format の書式で書く {#float-format}

C++23 の `std::format` と同じ書式の文字列で、メンバーごとに浮動小数点数の書式を決めます。桁数、固定小数点か指数表記かといった細かい指定ができます。

```cpp
struct coordinates {
  double latitude{37.7749295};          // 緯度
  double longitude{-122.4194155};       // 経度
  float altitude{10.5f};                // 高度
};

template <>
struct glz::meta<coordinates> {
  using T = coordinates;
  static constexpr auto value = glz::object(
      "lat", glz::float_format<&T::latitude, "{:.4f}">,     // 小数点以下 4 桁
      "lon", glz::float_format<&T::longitude, "{:.4f}">,    // 同上
      "alt", glz::float_format<&T::altitude, "{:.1f}">      // 小数点以下 1 桁
  );
};
```

```cpp
coordinates point{};
std::string json = glz::write_json(point).value_or("error");
// 出力: {"lat":37.7749,"lon":-122.4194,"alt":10.5}

// 読み込みは普通に動く。書式が効くのは書き出しだけ
coordinates point2{};
glz::read_json(point2, R"({"lat":40.7128,"lon":-74.0060,"alt":5.0})");
```

書式の文字列は `std::format` の書式です。浮動小数点数でよく使う指定は公式の例では次のようになります。

```text
{:.2f}   固定小数点で小数点以下 2 桁。3.14159 が 3.14 になる
{:.0f}   固定小数点で小数なし（丸める）。3.7 が 4 になる
{:.6f}   固定小数点で小数点以下 6 桁。3.14159 が 3.141590 になる
{:.2e}   指数表記（小文字）。1234567.89 が 1.23e+06 になる
{:.3E}   指数表記（大文字）。0.000123 が 1.230E-04 になる
{:.4g}   一般形式（f と e を自動で選ぶ）。0.0001234 が 0.0001234 になる
```

書式を付けたメンバーと付けないメンバーを混ぜられます。精度が要る値は普通のメンバーポインターで、表示用の値には書式を付けます。

```cpp
struct sensor_data {
  double temperature{23.456789};         // 高い精度が必要
  double display_value{23.456789};       // 表示用に丸める
  int sensor_id{42};
};

template <>
struct glz::meta<sensor_data> {
  using T = sensor_data;
  static constexpr auto value = glz::object(
      "temperature", &T::temperature,                                 // 既定のまま、完全な精度
      "display", glz::float_format<&T::display_value, "{:.1f}">,      // 小数点以下 1 桁
      "id", &T::sensor_id
  );
};
// 出力: {"temperature":23.456789,"display":23.5,"id":42}
```

無限大のような特別な値は `std::format` の動作に従います。公式は無限大のとき出力に `"inf"` が含まれる、と書いています。

```cpp
coordinates point{std::numeric_limits<double>::infinity(), -0.0, 0.0f};
// 出力には、無限大の値が "inf" として含まれる
```

メンバーごとのラッパーと全体のオプション `float_format` の違いです。ラッパーはメンバー単位でフィールドごとに違う書式にできて、`glz::meta` の中に書きます。オプションは書き出すすべての浮動小数点数に同じ書式を使い自前の `glz::opts` の構造体で指定します。フィールドごとに違う書式が要るならラッパー、全部が同じ書式でよいならオプションを使います。

オプション `float_format` は自前のオプション構造体に足します。

```cpp
struct format_opts : glz::opts {
  static constexpr std::string_view float_format = "{:.2f}";    // 全部の浮動小数点数に使う書式
};

double pi = 3.14159265358979;
std::string json = glz::write<format_opts{}>(pi).value_or("error");
// 出力: 3.14
```

`float_format` は内部で `std::format` を使うので C++23 が必要です。書式の文字列は `std::format_string` でコンパイル時に検証されます。誤った書式はコンパイルエラーになります。

#### 精度の上限を全体に決める {#float-precision-opts}

すべての浮動小数点数の精度を一律に抑えたいときは、`float_max_write_precision` を使います。精度の種類は次の列挙型です。

```cpp
enum struct float_precision : uint8_t { full, float32 = 4, float64 = 8, float128 = 16 };   // 数値は精度のバイト数
```

`float_max_write_precision` も継承して足すオプションなので、`glz::opts` のメンバーではありません。自前のオプション構造体に足します。

```cpp
struct float_opts : glz::opts {
  // 書き出す浮動小数点数の精度の上限。これより高い精度の値は、この精度に落とされる
  glz::float_precision float_max_write_precision{};
};

std::string json = glz::write<float_opts{{}, glz::float_precision::float32}>(value).value();   // float32 の精度に制限して書く
```

### custom：読み書きの関数を自分で与える {#custom-wrapper}

`glz::custom<read, write>` は読み込みの関数と書き出しの関数を自分で与えます。`std::function`・ラムダ・メンバー関数のどれでも使えます。JSON・BEVE・CBOR・MessagePack・BSON・JSONB・TOML・YAML・EETF が対応しています。CSV は列ごとに行の値の入れ物を求めるため、1 つの値には使えず対応していません。

読み込みの関数が入力を受け取らない形（`custom<&T::trigger, &T::get>`）のときは、そこにある値を読み込んで捨てて、そのあと関数を呼びます。

```cpp
struct custom_encoding {
  uint64_t x{};
  std::string y{};
  std::array<uint32_t, 3> z{};

  void read_x(const std::string& s) { x = std::stoi(s); }     // JSON の文字列を整数に変えて x に入れる

  uint64_t write_x() { return x; }                            // x を整数のまま書く

  void read_y(const std::string& s) { y = "hello" + s; }      // 読んだ文字列に接頭辞を付けて保存

  auto& write_z() {
    z[0] = 5;                                                  // 書き出すとき z の先頭を 5 に書き換える（公式の動作確認用）
    return z;
  }
};

template <>
struct glz::meta<custom_encoding> {
  using T = custom_encoding;
  static constexpr auto value = object("x", custom<&T::read_x, &T::write_x>,   // 読みと書きを別の関数で
                                       "y", custom<&T::read_y, &T::y>,         // 書きはメンバーそのまま
                                       "z", custom<&T::z, &T::write_z>);       // 読みはメンバーに直接
};
```

読み込みの引数に使うものには関数のほかにメンバー変数のポインター（`&T::y`、`&T::z`）も渡せます。その場合、メンバーが普通に読み書きされます。

```cpp
"custom_reading"_test = [] {
  custom_encoding obj{};
  std::string s = R"({"x":"3","y":"world","z":[1,2,3]})";   // x は文字列で届く
  expect(!glz::read_json(obj, s));
  expect(obj.x == 3);                                       // read_x が整数に変換した
  expect(obj.y == "helloworld");                            // read_y が接頭辞を付けた
  expect(obj.z == std::array<uint32_t, 3>{1, 2, 3});
};

"custom_writing"_test = [] {
  custom_encoding obj{};
  std::string s = R"({"x":"3","y":"world","z":[1,2,3]})";
  expect(!glz::read_json(obj, s));
  std::string out{};
  glz::write_json(obj, out);
  expect(out == R"({"x":3,"y":"helloworld","z":[5,2,3]})");   // x は数値、z の先頭は write_z が 5 にした
};
```

#### constexpr のラムダで書く例

別の書き方です。メタデータの中に `constexpr` のラムダを置きます。

```cpp
struct custom_buffer_input {
  std::string str{};
};

template <>
struct glz::meta<custom_buffer_input> {
  static constexpr auto read_x = [](custom_buffer_input& s, const std::string& input) { s.str = input; };   // 読み込みの関数
  static constexpr auto write_x = [](auto& s) -> auto& { return s.str; };                                     // 書き出しの関数。参照を返す
  static constexpr auto value = glz::object("str", glz::custom<read_x, write_x>);
};
```

```cpp
std::string s = R"({"str":"Hello!"})";
custom_buffer_input obj{};
expect(!glz::read_json(obj, s));
expect(obj.str == "Hello!");
s.clear();
glz::write_json(obj, s);
expect(s == R"({"str":"Hello!"})");
expect(obj.str == "Hello!");
```

!!! note "読み込みのラムダの引数は具体的な型にする"
    `[](custom_buffer_input& s, const std::string& input)` のような読み込みのラムダでは、2 つの型とも具体的な型にします。`auto` にはできません。`auto` にするとコンパイルエラーになります。Glaze は入力を `input` に渡す前にどの型で解読するかを知っておく必要があるからです。

### manage：読んだ後・書く前に関数を呼ぶ {#manage}

`glz::manage<&T::x, &T::read_x, &T::write_x>` はメンバーを読んだあとで読み込み用の関数を呼び書く前に書き出し用の関数を呼びます。ユーザーに見せる形式から内部の複雑な形式へ状態を変換するときに便利です。

```cpp
struct manage_x {
  std::vector<int> x{};                 // 外に見せる形式
  std::vector<int> y{};                 // 内部の形式

  bool read_x() {
    y = x;                              // x を読み終えたあと、内部形式の y に変換する
    return true;                        // false を返すと失敗として扱われる（筆者の推測）
  }

  bool write_x() {
    x = y;                              // x を書く前に、y から x を作り直す
    return true;
  }
};

template <>
struct glz::meta<manage_x> {
  using T = manage_x;
  static constexpr auto value = object("x", manage<&T::x, &T::read_x, &T::write_x>);
};
```

```cpp
manage_x obj{};
std::string s = R"({"x":[1,2,3]})";
expect(!glz::read_json(obj, s));         // 読むと read_x が呼ばれる
expect(obj.y[0] == 1);                   // y に変換されている
expect(obj.y[1] == 2);
obj.x.clear();                           // x を空にしても
s.clear();
glz::write_json(obj, s);                 // 書く前に write_x が x を y から作り直す
expect(s == R"({"x":[1,2,3]})");
expect(obj.x[0] == 1);
expect(obj.x[1] == 2);
```

ラムダで書く版は次のとおりです。

```cpp
struct manage_x_lambda {
  std::vector<int> x{};
  std::vector<int> y{};
};

template <>
struct glz::meta<manage_x_lambda> {
  using T = manage_x_lambda;
  static constexpr auto read_x = [](auto& s) {
    s.y = s.x;                           // 読んだあと、x から y を作る
    return true;
  };
  static constexpr auto write_x = [](auto& s) {
    s.x = s.y;                           // 書く前に、y から x を作る
    return true;
  };
  [[maybe_unused]] static constexpr auto value = object("x", manage<&T::x, read_x, write_x>);   // 未使用警告を抑える属性つき
};
```

```cpp
manage_x_lambda obj{};
std::string s = R"({"x":[1,2,3]})";
expect(!glz::read_json(obj, s));
expect(obj.y[0] == 1);
expect(obj.y[1] == 2);
obj.x.clear();
s.clear();
glz::write_json(obj, s);
expect(s == R"({"x":[1,2,3]})");
expect(obj.x[0] == 1);
expect(obj.x[1] == 2);
```

### skip_null_members_on_read：null の読み飛ばし {#skip-null-on-read}

これはラッパーではなくオプションですが、公式が同じ文書に載せています。`skip_null_members_on_read` を有効にすると JSON や BEVE に `null` があっても、`std::optional` で包まずに読めます。`null` の値は読み飛ばされ C++ のメンバーの既存の値は変わりません。

次の場面で役立ちます。外部から届く JSON が `null` を含みうるが、既定値や既存の値を保ちたいとき。`null` を許すためだけに全部の型を `std::optional` で包みたくないとき。`null` が「このフィールドは変えない」を意味する部分更新を実装するとき。

自前のオプション構造体に `bool skip_null_members_on_read = true;` を足します。

```cpp
struct Person {
  std::string name = "Unknown";
  int age = 0;
  double salary = 0.0;
};

template <>
struct glz::meta<Person> {
  using T = Person;
  static constexpr auto value = glz::object(&T::name, &T::age, &T::salary);
};

struct opts_skip_null : glz::opts {
  bool skip_null_members_on_read = true;      // null を読み飛ばす
};
```

```cpp
Person person;
person.name = "Alice";
person.age = 30;
person.salary = 75000.0;

// null を含む JSON
std::string json = R"({"name":null,"age":35,"salary":null})";

glz::read<opts_skip_null{}>(person, json);

// null のフィールドは読み飛ばされて、既存の値が保たれる
expect(person.name == "Alice");     // 変わらない（JSON では null）
expect(person.age == 35);           // 更新された
expect(person.salary == 75000.0);   // 変わらない（JSON では null）
```

JSON と BEVE のどちらでも使えます。BEVE のときはオプションに `format = glz::BEVE` も足します。

```cpp
struct opts_skip_null_json : glz::opts {
  bool skip_null_members_on_read = true;
  // format は JSON（既定）
};

struct opts_skip_null_beve : glz::opts {
  uint32_t format = glz::BEVE;                // BEVE で読み書きする
  bool skip_null_members_on_read = true;
};
```

有効のとき入力の `null` は読み飛ばされ C++ のメンバーは既存の値を保ちます。無効（既定）のときは `null` を許さない型ではエラーになり `std::optional` は空になります。

`std::optional` で受けた場合と比べます。有効にしないと `std::optional` のメンバーは `null` で空になります。

```cpp
struct PersonWithOptional {
  std::optional<std::string> name;
  std::optional<int> age;
};

PersonWithOptional p;
p.name = "Alice";
p.age = 30;

glz::read_json(p, R"({"name":null,"age":35})");

// null で name が空になる
expect(!p.name.has_value());
expect(p.age == 35);
```

有効にすれば `std::optional` を使わなくても、既存の値が保たれます。

```cpp
struct Person {
  std::string name;     // optional なし
  int age;
};

Person p;
p.name = "Alice";
p.age = 30;

glz::read<opts_skip_null{}>(p, R"({"name":null,"age":35})");

// name は既存の値を保つ
expect(p.name == "Alice");
expect(p.age == 35);
```

このオプションは `glz::opts` の基本のメンバーではありません。上の例のように自前のオプション構造体に足して使います。

## 自作のラッパーと from / to {#custom}

ラッパーの一覧にない読み書きがほしいことがあります。数値を `"3.14"` のように引用符で囲んで書きたい `True` と `False` を使う Python 風の真偽値を読みたい、UUID の型を文字列で読み書きしたい。Glaze は `glz::from<形式, 型>` と `glz::to<形式, 型>` を自分で特殊化して書けるようにしています。ここまでの `glz::custom` は関数を渡すだけの簡単な入口です。この節はその奥にある仕組みを使います。

### 基本の形

読み込みは `glz::from`、書き出しは `glz::to` の特殊化です。それぞれの `op` という静的関数に読み書きの処理を書きます。Glaze は `parse` と `serialize` という補助も用意しています。値の型を見て適切な `from` や `to` を呼び分けてくれるので、別の型を読み書きするときの記述が短くなります。

例として数値の `uint64_t` と人が読む文字列を持つ `date` 型を考えます。JSON では文字列（`"55"`）で読み書きして、C++ では数値でも持ちたいという設計です。

```cpp
struct date {
  uint64_t data;                 // 数値のデータ
  std::string human_readable;    // 文字列の形
};

template <>
struct glz::meta<date> {
  using T = date;
  static constexpr auto value = object("date", &T::human_readable);   // 型の情報を glz::meta に登録する
};
```

次に、読み込みの `from` を書きます。

```cpp
namespace glz {
  template <>
  struct from<JSON, date> {                                 // JSON から date を読む特殊化
    template <auto Opts>                                    // コンパイル時のオプションを受ける
    static void op(date& value, is_context auto&& ctx, auto&& it, auto&& end) {
      parse<JSON>::op<Opts>(value.human_readable, ctx, it, end);   // まず文字列として読む
      value.data = std::stoi(value.human_readable);                // 読んだ文字列から数値を作る
    }
  };
```

`parse<JSON>::op<Opts>` は第 1 引数の型を見て、適切な読み込みの処理に進みます。ここでは文字列を読む処理です。そのあと `std::stoi` で数値に変えて `data` に入れます。

続けて書き出しの `to` です。

```cpp
  template <>
  struct to<JSON, date> {                                   // date を JSON に書く特殊化
    template <auto Opts>
    static void op(date& value, is_context auto&& ctx, auto&& b, auto&& ix) noexcept {
      value.human_readable = std::to_string(value.data);           // 数値から文字列を作る
      serialize<JSON>::op<Opts>(value.human_readable, ctx, b, ix); // 文字列として書き出す
    }
  };
}
```

`serialize<JSON>::op<Opts>` も値の型を見て適切な書き出しの処理に進みます。

使い方です。

```cpp
void example() {
  date d{};
  d.data = 55;

  std::string s{};
  expect(not glz::write_json(d, s));      // 書き出しは成功する

  expect(s == R"("55")");                 // 数値 55 が、文字列 "55" として書かれる

  d.data = 0;                             // 値を消してから
  expect(not glz::read_json(d, s));       // 読み込む
  expect(d.data == 55);                   // 文字列から数値に戻る
}
```

#### op の引数の意味

公式は `Opts` というテンプレート引数にコンパイル時のオプションが入ると説明しています。

読み込み（`from` の特殊化）の引数は次のとおりです。`value` は読み込み先のオブジェクトです。`ctx` は実行時のオプションを持つコンテキストです（`is_context auto&&` で受けます）。`it` は入力バッファの現在位置を指すイテレーターです。`end` は入力バッファの終端です。

書き出し（`to` の特殊化）の引数は次のとおりです。`value` は書き出すオブジェクトです。`ctx` は同じくコンテキストです。`b` は書き込み先の出力バッファです。`ix` は出力バッファの現在位置（添字）です。

### 数値を引用符で囲む自作ラッパー

`glz::custom` ではなく自作のラッパーを書く例です。ラッパーとはメンバーへの参照を持つ小さな型で、その型に対する `from` と `to` を特殊化したものです。基本の型（`int`、`double`、`std::string` など）の読み書きをメンバー 1 つだけ変えたいときに向いています。

```cpp
template <class T>
struct quoted_helper {
  T& val;                                 // 実際の値への参照。ラッパーが値を持つのではなく、参照するだけ
};
```

まず、読み込みです。引用符で囲まれた数値を読みます。

```cpp
namespace glz {
  template <class T>
  struct from<JSON, quoted_helper<T>> {
    template <auto Opts>
    static void op(auto&& value, auto&& ctx, auto&& it, auto&& end) {
      skip_ws<Opts>(ctx, it, end);                      // 空白を読み飛ばす
      if (match<'"'>(ctx, it)) {                         // 開きの引用符を確認する。違えばエラーが ctx に入る
        return;
      }
      parse<JSON>::op<Opts>(value.val, ctx, it, end);    // 中身を、本来の型として読む
      if (match<'"'>(ctx, it)) {                         // 閉じの引用符を確認する
        return;
      }
    }
  };
```

`match<'"'>` は次の文字が引用符であれば進め違えばエラーを `ctx` に設定する関数です。エラーが設定されたら以降の処理は意味がないので `return` で戻ります。

続けて書き出しです。

```cpp
  template <class T>
  struct to<JSON, quoted_helper<T>> {
    template <auto Opts>
    static void op(auto&& value, is_context auto&& ctx, auto&& b, auto&& ix) noexcept {
      dump<'"'>(b, ix);                                       // 開きの引用符を書く
      serialize<JSON>::op<Opts>(value.val, ctx, b, ix);       // 中身を、本来の型として書く
      dump<'"'>(b, ix);                                       // 閉じの引用符を書く
    }
  };
}
```

これを `glz::meta` から使うにはメンバーポインターを受けて、ラッパーを返す関数を用意します。

```cpp
template <auto MemPtr>
constexpr decltype(auto) qouted() {             // 公式の綴りのまま（quoted のスペルミス）
  return [](auto&& val) {
    return quoted_helper<std::decay_t<decltype(val.*MemPtr)>>{val.*MemPtr};   // メンバーへの参照を持つラッパーを作る
  };
}
```

`qouted` は公式の例の綴りのままです。`quoted` の打ち間違いと思われますが、公式のコードに合わせました。

```cpp
struct A {
  double x;
};

template <>
struct glz::meta<A> {
  static constexpr auto value = object("x", qouted<&A::x>());
  // または…
  // static constexpr auto value = object("x", [](auto&& val) { return quoted_helper(val.x); });
};

void example() {
  A a{3.14};
  std::string buffer{};
  expect(not glz::write_json(a, buffer));
  expect(buffer == R"({"x":"3.14"})");            // 数値が引用符で囲まれて出る

  buffer = R"({"x":"999.2"})";
  expect(not glz::read_json(a, buffer));
  expect(a.x == 999.2);                           // 引用符つきの文字列から数値に読める
}
```

### Python 風の真偽値を読む

Python は真偽値を `True` と `False` と書きます。JSON の `true` と `false` は小文字なので、Python が出力した「JSON 風」のデータは、そのままでは読めません。公式はこれを例に自作ラッパーの作り方を 5 段階で説明しています。

1 段目はラッパーの土台です。

```cpp
template <class T>
struct python_bool_helper {
  T& val;                      // 実際の真偽値への参照
};
```

2 段目は読み込み（`from`）です。先頭が `T` なら `True`、`F` なら `False` を確認します。

```cpp
namespace glz {
  template <class T>
  struct from<JSON, python_bool_helper<T>> {
    template <auto Opts>
    static void op(auto&& value, auto&& ctx, auto&& it, auto&& end) {
      skip_ws<Opts>(ctx, it, end);                          // 空白を読み飛ばす

      if (it >= end) {                                       // 入力が尽きていたら
        ctx.error = error_code::unexpected_end;              // 終端のエラーにする
        return;
      }

      // 'T'（True）か 'F'（False）かを見分ける
      if (*it == 'T') {
        if (it + 4 <= end && std::string_view(it, 4) == "True") {   // 4 文字を読めて "True" と一致するか
          value.val = true;
          it += 4;                                           // 4 文字ぶん進める
        } else {
          ctx.error = error_code::expected_true_or_false;    // "True" でなければエラー
        }
      } else if (*it == 'F') {
        if (it + 5 <= end && std::string_view(it, 5) == "False") {  // 5 文字を読めて "False" と一致するか
          value.val = false;
          it += 5;
        } else {
          ctx.error = error_code::expected_true_or_false;
        }
      } else {
        ctx.error = error_code::expected_true_or_false;      // 先頭がどちらでもない
      }
    }
  };
```

3 段目は書き出し（`to`）です。`True` と `False` を書きます。

```cpp
  template <class T>
  struct to<JSON, python_bool_helper<T>> {
    template <auto Opts, class B>
    static void op(auto&& value, is_context auto&&, B&& b, auto&& ix) noexcept {
      if (value.val) {
        std::memcpy(&b[ix], "True", 4);        // 出力バッファの現在位置に直接コピーする
        ix += 4;                                // 書いた分だけ位置を進める
      } else {
        std::memcpy(&b[ix], "False", 5);
        ix += 5;
      }
    }
  };
}
```

この `memcpy` はバッファの容量が足りているかを確かめていません。公式の例は確保を別の所で済ませているものと考えられますが、公式の説明には理由が書かれていません。自分でバッファを扱う `to` を書くときは、容量の扱いを Glaze のソースで確かめるべきです（筆者の注意）。

4 段目は使いやすくする関数です。

```cpp
template <auto MemPtr>
constexpr decltype(auto) python_bool() {
  return [](auto&& val) {
    return python_bool_helper<std::decay_t<decltype(val.*MemPtr)>>{val.*MemPtr};   // メンバーを包んで返す
  };
}
```

5 段目は構造体に組み込みます。

```cpp
struct ConfigData {
  std::string name;
  int port;
  bool debug_mode;
  bool enable_logging;
};

template <>
struct glz::meta<ConfigData> {
  using T = ConfigData;
  static constexpr auto value = object(
      &T::name,
      &T::port,
      "debug_mode", python_bool<&T::debug_mode>(),        // このメンバーだけ Python 風の真偽値
      "enable_logging", python_bool<&T::enable_logging>() // 同上
  );
};
```

使い方です。

```cpp
ConfigData config{.name = "MyApp", .port = 8080, .debug_mode = true, .enable_logging = false};

// 書き出し: {"name":"MyApp","port":8080,"debug_mode":True,"enable_logging":False}
std::string json_output;
glz::write_json(config, json_output);

// 読み込みは Python 風の真偽値を受け付ける
std::string python_json = R"({"name":"TestApp","port":3000,"debug_mode":False,"enable_logging":True})";
ConfigData parsed_config;
glz::read_json(parsed_config, python_json);
```

ほかの方法として公式は 2 つを挙げています。1 つは自分で真偽値の型を作りその型に `glz::to` と `glz::from` を特殊化する方法です。純粋なリフレクションのままで使えます。もう 1 つは真偽値の読み書きを全体で上書きする方法で、すべての真偽値のフィールドに影響します。公式はここで示したラッパーのやり方が、もっとも柔軟で性能もよい（フィールドごとに制御できる）と述べています。

### ビットフィールド

C++ のビットフィールドはメンバーへのポインターで参照できません。そのため、`glz::meta` に `glz::custom` のアダプターを書いて、普通の整数として見せます。型の中のビットの詰め方は変わりません。

```cpp
struct bitfield_struct_t {
  uint8_t f1 : 4{};        // 下位 4 ビットのフィールド
  uint8_t f2 : 4{};        // 上位 4 ビットのフィールド
  uint8_t f3{};            // 普通のメンバー
};

template <>
struct glz::meta<bitfield_struct_t> {
  using T = bitfield_struct_t;

  static constexpr auto read_f1  = [](T& self, uint8_t v) { self.f1 = v; };                     // 読んだ値を f1 に代入する
  static constexpr auto write_f1 = [](const T& self) { return static_cast<uint8_t>(self.f1); }; // f1 を整数として返す
  static constexpr auto read_f2  = [](T& self, uint8_t v) { self.f2 = v; };
  static constexpr auto write_f2 = [](const T& self) { return static_cast<uint8_t>(self.f2); };

  static constexpr auto value = object(
      "f1", glz::custom<read_f1, write_f1>,           // ビットフィールドはラムダ経由
      "f2", glz::custom<read_f2, write_f2>,
      "f3", &T::f3                                    // 普通のメンバーは、これまでどおりポインターで
  );
};
```

### UUID の例

UUID のライブラリがあって、`std::string_view` から `uuid_t` を作る関数と `uuid_t` から `std::string` を作る関数があるとします。これを JSON の文字列として読み書きするのが、公式のもう 1 つの例です。`uuid_lib` は公式の説明用の仮のライブラリ名です。

```cpp
namespace glz {
  template <>
  struct from<JSON, uuid_t> {
    template <auto Opts>
    static void op(uuid_t& uuid, is_context auto&& ctx, auto&& it, auto&& end) {
      // 適切な長さのバッファで string_view を初期化する
      // 別の方法として、任意の長さに対応する std::string も使えるが、確保が起きる
      std::string_view str = "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX";   // UUID の文字数（36）ぶんの箱
      parse<JSON>::op<Opts>(str, ctx, it, end);                       // 文字列として読む
      uuid = uuid_lib::uuid_from_string_view(str);                    // UUID に変換する
    }
  };

  template <>
  struct to<JSON, uuid_t> {
    template <auto Opts>
    static void op(const uuid_t& uuid, is_context auto&& ctx, auto&& b, auto&& ix) noexcept {
      std::string str = uuid_lib::uuid_to_string(uuid);               // UUID を文字列にする
      serialize<JSON>::op<Opts>(str, ctx, b, ix);                     // 文字列として書き出す
    }
  };
}
```

公式のコメントには `std::string_view` の中身をあらかじめ適切な長さの文字列で初期化する、という使い方が書かれています。`std::string_view` に読み込むとき確保を避けるための工夫と読み取れます。この動作の細かい説明は公式にはありません。

### 曖昧な部分特殊化の解決

自分の型を Glaze の部分特殊化に当たる型として読ませたいことがあります。たとえば、Glaze は次のような特殊化を持っています。

```cpp
template <class T> requires readable_array_t<T>
struct from<JSON, T>
```

自作でも部分特殊化を書くと候補が 2 つ以上になって曖昧になることがあります。

```cpp
template <class T> requires std::derived_from<T, vec_t>
struct from<JSON, T>
```

この曖昧さを解くために Glaze は `glz::meta` の中の `custom_read` と `custom_write` を見ます。これらがあれば曖昧さを取り除いて、自作の読み書きを使います。

```cpp
template <class T> requires std::derived_from<T, vec_t>
struct glz::meta<T> {
  static constexpr auto custom_read = true;      // 自作の読み込みを優先する
};
```

### 標準の型として振る舞う（mimic）

自作の型が `std::string` のような標準の型と同じ形で書かれるときその関係を `mimic` で宣言できます。これで次の場面が正しく動きます。

- 自作の型をマップのキーに使うとき（二重の引用符にならない）。
- 自作の型をvariant の中に入れるとき（型が正しく推論される）。
- JSON スキーマを正しく作るとき。

`glz::meta` に `using mimic = <型>;` を足します。

```cpp
struct my_key {
  std::string value{};
  auto operator<=>(const my_key&) const = default;      // マップのキーにするので、順序比較を付ける
};

template <>
struct glz::meta<my_key> {
  using mimic = std::string;                            // この型は、文字列のように振る舞うと宣言する
  static constexpr auto value = &my_key::value;         // 実際の読み書きは value メンバーを通す
};

// マップのキーとして正しく動く（二重に引用符で囲まれない）
std::map<my_key, int> m{{{"hello"}, 42}};
// 出力: {"hello":42}

// variant でも動く
std::variant<int, my_key> v;
glz::read_json(v, "\"hello\"");  // → my_key{"hello"}
```

`mimic` に関連するコンセプトが用意されています。`glz::has_mimic<T>` は `T` に `mimic` 型が定義されているかを確かめます。`glz::mimic_type<T>` は `mimic` の型を取り出します。`glz::mimics<T, Target>` は `T` がちょうど `Target` を真似ているかを調べます。`glz::mimics_str_t<T>` は文字列の型、`glz::mimics_num_t<T>` は数値の型、`glz::mimics_bool_t<T>` は真偽値の型を真似ているかを調べます。

### `glz::custom` の型の自動推論

`glz::custom` の読み込み関数を与えると、Glaze は関数の引数の型から、JSON のどの型に当たるかを推論します。`double` や `int` などの数値の引数なら `custom_num_t<T>`、`std::string` や `std::string_view` なら `custom_str_t<T>`、`bool` なら `custom_bool_t<T>` のコンセプトを満たします。

```cpp
struct Amount {
  double value{};
};

template <>
struct glz::meta<Amount> {
  // 'const double&' の引数から、Glaze は数値だと推論する
  static constexpr auto read_fn = [](Amount& a, const double& input) {
    a.value = input;                                          // 読んだ数値を保存する
  };
  static constexpr auto write_fn = [](const Amount& a) -> const double& {
    return a.value;                                           // 数値の参照を返す
  };
  static constexpr auto value = glz::custom<read_fn, write_fn>;
};

// variant の中でも自動で動く。mimic は要らない
std::variant<std::string, Amount> v;
glz::read_json(v, "42.5");  // → Amount{42.5}
```

variant での使い方は [variant](#custom-in-variant) に続きます。

## 列挙型 {#enum}

[Glaze](glaze.md) で見たように列挙型は何も指定しなければ整数で書かれます。文字列で書くには列挙型ごとに `glz::enumerate` を書く方法があります。ところが、ゲームでは列挙型が何十個もあります。しかも値を足すたびに書き直しが要ります。

そこで、列挙型を自動でリフレクションする外部ライブラリの結果を Glaze に渡す方法があります。公式はこの節の方法ですべての列挙型を個別のメタデータなしで文字列にできると説明しています。

### 問題

公式の出発点は `glz::enumerate` で値を 1 つずつ書く方法です。

```cpp
enum class Color { Red, Green, Blue };

template <>
struct glz::meta<Color> {
  using enum Color;                                       // Red と書けば Color::Red になる
  static constexpr auto value = glz::enumerate(Red, Green, Blue);   // 値を全部並べる
};
```

これは列挙型が増えるほど手間になります。列挙型を変更したときにメタデータを直すことも必要です。

### 解決：keys と value

Glaze の `meta<T>` は列挙型について 2 つのメンバーに対応しています。`keys` は文字列の名前の配列、`value` は列挙型の値の配列です。列挙型の名前と値をコンパイル時に取り出せるライブラリがあれば、この 2 つを自動で渡す 1 つの汎用テンプレートが書けます。

注意があります。書き出せるのは `value` に入っている値だけです。ライブラリが取り出さなかった値（範囲外の値や `|` で合成したフラグなど）を書こうとすると、`glz::error_code::unexpected_enum` で失敗します。

### magic_enum

[magic_enum](https://github.com/Neargye/magic_enum) はもっとも広く使われている列挙型のリフレクションのライブラリです。

```cpp
#include <glaze/glaze.hpp>
#include <magic_enum/magic_enum.hpp>

namespace glz {
template <typename T>
  requires std::is_enum_v<T>                                  // 列挙型であれば何でも
struct meta<T> {
  static constexpr auto keys = magic_enum::enum_names<T>();   // 名前の配列
  static constexpr auto value = magic_enum::enum_values<T>(); // 値の配列
};
}
```

制約が 2 つあります。まず、既定の範囲は `[-128, 127]` です。範囲を広げるには magic_enum のヘッダーより前に次のマクロを定義します。

```cpp
#define MAGIC_ENUM_RANGE_MIN 0       // 調べる範囲の最小値
#define MAGIC_ENUM_RANGE_MAX 256     // 調べる範囲の最大値
```

もう 1 つは大きなプロジェクトでコンパイル時間が増えやすいことです。

### enchantum

[enchantum](https://github.com/ZXShady/enchantum) は magic_enum よりもコンパイルが速いことを重視したライブラリです。

```cpp
#include <glaze/glaze.hpp>
#include <enchantum/enchantum.hpp>
#include <enchantum/entries.hpp>

namespace glz {
template <typename T>
  requires std::is_enum_v<T>
struct meta<T> {
  static constexpr auto keys = enchantum::names<T>;      // 名前の配列
  static constexpr auto value = enchantum::values<T>;    // 値の配列
};
}
```

公式は利点として magic_enum よりコンパイル時間がかなり短いことと、バイナリが小さいことを挙げています。

### simple_enum

[simple_enum](https://github.com/arturbac/simple_enum) は Glaze 5.x への組み込みが用意されています。5.x では simple_enum の組み込みがすべてを自動で処理します。新しい版の Glaze では同じ形のテンプレートを書きます。

```cpp
#include <glaze/glaze.hpp>
#include <simple_enum/simple_enum.hpp>

namespace glz {
template <typename T>
  requires std::is_enum_v<T>
struct meta<T> {
  static constexpr auto keys = simple_enum::enum_names_array_v<T>;     // 名前の配列
  static constexpr auto value = simple_enum::enum_values_array_v<T>;   // 値の配列
};
}
```

利点は範囲を限定した列挙型に対応し、コンパイル時間が効率よいことと Glaze 5.x への組み込みです。

### 使用例

上のどれかを入れたあとは列挙型を書くだけで文字列になります。

```cpp
enum class Status { Active, Inactive, Pending };
enum class Priority : int { Low = 1, Medium = 5, High = 10 };    // 値が飛び飛び

struct Task {
  std::string name;
  Status status;
  Priority priority;
};

int main() {
  Task task{"My Task", Status::Active, Priority::High};

  auto json = glz::write_json(task).value();
  // 結果: {"name":"My Task","status":"Active","priority":"High"}

  Task parsed{};
  glz::read_json(parsed, json);
  // 文字列から列挙型の値に正しく戻る
}
```

公式によればこの方法はスコープ付き列挙型（`enum class`）、スコープなしの列挙型（`enum`）、値が連続しない列挙型、コンテナの中の列挙型（`std::vector<MyEnum>`・`std::map<MyEnum, T>`）、構造体の中の列挙型で動きます。

### 特定の列挙型だけ名前を変える

汎用のテンプレートとは別に特定の列挙型に明示の特殊化を書くとそれが優先されます。

```cpp
enum class HttpStatus { OK = 200, NotFound = 404 };

// 汎用のテンプレートより、この特殊化が優先される
template <>
struct glz::meta<HttpStatus> {
  static constexpr std::array keys{"200 OK", "404 Not Found"};                     // 好きな文字列
  static constexpr std::array value{HttpStatus::OK, HttpStatus::NotFound};         // 対応する値
};
```

### ライブラリの選び方

公式の比較をまとめます。magic_enum はいちばん普及していて資料も多く、コンパイルは遅めで既定の範囲に `[-128, 127]` の制限があります。enchantum はコンパイルが速く、範囲を設定できます。simple_enum は速くて、範囲を限定した列挙型向けで Glaze 5.x への組み込みがあります。列挙型が多いプロジェクトやコンパイル時間が大事なときは、enchantum か simple_enum を検討します。小さなプロジェクトや互換性を最優先するときは、magic_enum が無難です。

### C++26 の P2996 なら

C++26 の P2996 に対応したコンパイラ（GCC 16 以降か Bloomberg の clang-p2996）では、外部ライブラリなしで列挙型を自動でリフレクションできます。[P2996 の節](#p2996-enum) を見てください。

## variant {#variant}

`std::variant` はゲームでは「複数種類のコマンド」や「複数種類のアイテム」を 1 つの型で持つのによく使います。書き出しは現在入っている型の値を書くだけです。難しいのは読み込みです。JSON を読んだときどの型として解釈するかを決める必要があります。

Glaze は JSON の形（文字列か数値かオブジェクトか）、キーの有無、明示的なタグ、のどれかから自動で型を決めます。

### 基本の型

variant の中に JSON の基本の型（文字列・数値・オブジェクト・配列・真偽値）に当たる型が1 種類ずつまでなら、自動で見分けられます。

- `std::variant<double, std::string>` は動く（数値が 1 つ文字列が 1 つ）。
- `std::variant<double, float>` はこのままでは自動で見分けられない（数値が 2 つ。明示的な扱いが要る）。
- `std::variant<bool, std::string, double>` は動く（1 種類ずつ）。

書き出しの例です。

```cpp
std::variant<double, std::string> d = "not_a_fish";        // 文字列が入っている
auto s = glz::write_json(d);
expect(s == R"("not_a_fish")");                            // 入っている型の値がそのまま出る
```

読み込みの例です。

```cpp
std::variant<int32_t, double> x = 44;
glz::read_json(x, "33");                                   // 整数の形なので int32_t が選ばれる
expect(std::get<int32_t>(x) == 33);
```

#### 同じ種類の型が複数あるとき

同じ JSON の種類（複数の配列型や複数の数値型）の型が並んでいるときは、自動で決められません。Glaze は宣言した順に 1 つずつ試して、最初に読めたものを採用します。

```cpp
// 複数の配列型。対応している
using NestedArrayVariant = std::variant<std::vector<double>, std::vector<std::vector<double>>>;

NestedArrayVariant var;
glz::read_json(var, "[1.0, 2.0, 3.0]");              // → std::vector<double>
glz::read_json(var, "[[1.0, 2.0], [3.0, 4.0]]");     // → std::vector<std::vector<double>>
```

どんな組み合わせでも同じです。

```cpp
// 複数の数値型
using NumberVariant = std::variant<int, float, double>;
NumberVariant n;
glz::read_json(n, "42");     // まず int を試して、成功する
glz::read_json(n, "3.14");   // int は失敗するので、次に float を試して、成功する
```

先に試す型が読めてしまうとあとの型は選ばれません。たとえば `3.14` を `float` が先に読むので、`double` の精度が欲しいなら並び順に気をつけます（筆者の補足）。

### variant の中の自作の型 {#custom-in-variant}

自作の型を variant に入れるときその型が JSON の何に当たるのかを、Glaze が知る必要があります。方法は 2 つです。

#### 方法 1：mimic

単純なメンバーポインターで読み書きする型には、`using mimic = <型>` を使います。

```cpp
struct my_key {
  std::string value{};
};

template <>
struct glz::meta<my_key> {
  using mimic = std::string;                       // この型は文字列のように振る舞うと宣言する
  static constexpr auto value = &my_key::value;
};

// variant の中でもマップのキーでも使える
std::variant<int, my_key> v;
glz::read_json(v, "\"hello\"");  // → my_key{"hello"}
```

#### 方法 2：自動の推論

`glz::custom` を使う型は読み込み関数の引数の型から、JSON の型が自動で推論されます。

```cpp
struct Percentage {
  double value{};
};

template <>
struct glz::meta<Percentage> {
  // 'const double&' の引数から、数値だと推論される
  static constexpr auto read_fn = [](Percentage& p, const double& input) {
    p.value = input;
  };
  static constexpr auto write_fn = [](const Percentage& p) -> const double& {
    return p.value;
  };
  static constexpr auto value = glz::custom<read_fn, write_fn>;
};

// 自動で動く。mimic は要らない
std::variant<std::string, Percentage> v;
glz::read_json(v, "1.5");  // → Percentage{1.5}
```

引数の型と推論の対応は次のとおりです。`double` や `int` などは数値で `custom_num_t<T>` を満たします。`std::string` と `std::string_view` は文字列で `custom_str_t<T>` を満たします。`bool` は真偽値で `custom_bool_t<T>` を満たします。

#### 完全な例

金額を表す強い型を文字列とともに variant に入れる例です。

```cpp
#include "glaze/glaze.hpp"

// 金額を表す強い型
struct Amount {
  double value{};
};

template <>
struct glz::meta<Amount> {
  static constexpr auto read_fn = [](Amount& a, const double& input) {
    a.value = input;                                  // 数値として読んで保存する
  };
  static constexpr auto write_fn = [](const Amount& a) -> const double& {
    return a.value;                                   // 数値として書く
  };
  static constexpr auto value = glz::custom<read_fn, write_fn>;
};

struct Transaction {
  std::string description;
  std::variant<std::string, Amount> value;            // 金額かメモ文字列のどちらか
};

void example() {
  Transaction t1;
  glz::read_json(t1, R"({"description":"Payment","value":99.99})");
  // t1.value は Amount{99.99} を持つ

  Transaction t2;
  glz::read_json(t2, R"({"description":"Note","value":"Pending approval"})");
  // t2.value は std::string{"Pending approval"} を持つ
}
```

コンパイル時に確かめるコンセプトもあります。

```cpp
// mimic を使った型
static_assert(glz::has_mimic<my_key>);
static_assert(glz::mimics<my_key, std::string>);
static_assert(glz::mimics_str_t<my_key>);

// 自動で推論される型
static_assert(glz::custom_num_t<Percentage>);
static_assert(glz::custom_str_t<StrongString>);       // StrongString は公式の例にある別の型
```

公式の注意は 5 つです。単純なメンバーポインターには `mimic`、`glz::custom` には自動の推論、と使い分けます。同じ型に `mimic` と `glz::custom` を両方定義してはいけません。目的が違うので組み合わせると、variant の型の推論が誤る可能性があります。variant に入れる型は explicit でない既定のコンストラクターが要ります。1 つの型が表せるのは JSON の 1 種類だけです。同じ JSON の種類の自作の型が複数あるときは、順番に試されます。

### オブジェクトの型

variant に入っているのがオブジェクトの型だけのとき Glaze は複数の方法で、どの型を使うかを決めます。

#### 集成体のキーから自動で決める

単純な集成体の構造体は `glz::meta` なしで variant に入れられます。Glaze はリフレクションで、キーの名前から型を決めます。

```cpp
// glz::meta は要らない
struct Book {
  std::string title;
  std::string author;
  int pages;
};

struct Movie {
  std::string director;
  int duration;
  float rating;
};

struct Song {
  std::string artist;
  std::string album;
  int year;
};

// 固有のキーで自動に決まる
using MediaVariant = std::variant<Book, Movie, Song>;

MediaVariant media;
glz::read_json(media, R"({"title":"1984","author":"Orwell","pages":328})");        // → Book
glz::read_json(media, R"({"director":"Nolan","duration":148,"rating":8.8})");        // → Movie
glz::read_json(media, R"({"artist":"Beatles","album":"Abbey Road","year":1969})");   // → Song

// 一部のキーだけでも決められる
glz::read_json(media, R"({"title":"Partial Book"})");   // → Book（title は Book だけのキー）
glz::read_json(media, R"({"director":"Unknown"})");     // → Movie（director は Movie だけのキー）
```

#### glz::meta のオブジェクトから自動で決める

より複雑な型や独自の読み書きが要る場合は、明示的な `glz::meta` でも使えます。キーの組み合わせが型ごとに固有なら自動で決まります。

```cpp
struct xy_t {
  int x{};
  int y{};
};

template <>
struct glz::meta<xy_t> {
  using T = xy_t;
  static constexpr auto value = object(&T::x, &T::y);
};

struct yz_t {
  int y{};
  int z{};
};

template <>
struct glz::meta<yz_t> {
  using T = yz_t;
  static constexpr auto value = object(&T::y, &T::z);
};

struct xz_t {
  int x{};
  int z{};
};

template <>
struct glz::meta<xz_t> {
  using T = xz_t;
  static constexpr auto value = object(&T::x, &T::z);
};
```

3 つの型はキーの組み合わせが (x, y)・(y, z)・(x, z) と、すべて違います。

```cpp
suite metaobject_variant_auto_deduction = [] {
  "metaobject_variant_auto_deduction"_test = [] {
    std::variant<xy_t, yz_t, xz_t> var{};

    std::string b = R"({"y":1,"z":2})";                          // y と z を持つ
    expect(glz::read_json(var, b) == glz::error_code::none);
    expect(std::holds_alternative<yz_t>(var));                   // yz_t が選ばれる
    expect(std::get<yz_t>(var).y == 1);
    expect(std::get<yz_t>(var).z == 2);

    b = R"({"x":5,"y":7})";                                      // x と y を持つ
    expect(glz::read_json(var, b) == glz::error_code::none);
    expect(std::holds_alternative<xy_t>(var));                   // xy_t が選ばれる
    expect(std::get<xy_t>(var).x == 5);
    expect(std::get<xy_t>(var).y == 7);

    b = R"({"z":3,"x":4})";                                      // キーの順番が違っても決まる
    expect(glz::read_json(var, b) == glz::error_code::none);
    expect(std::holds_alternative<xz_t>(var));                   // xz_t が選ばれる
    expect(std::get<xz_t>(var).z == 3);
    expect(std::get<xz_t>(var).x == 4);
  };
};
```

それぞれの型が固有のキーの組み合わせを持つので、JSON にどのキーがあるかで、型が決まります。

#### 曖昧なとき：いちばん小さい型が勝つ

複数のオブジェクトの型が入力の JSON に当てはまる（必要なキーがすべてある）とき、Glaze は**フィールド数がいちばん少ない型**を選びます。もっとも具体的な型を選ぶという方針です。

```cpp
struct SwitchBlock {
  int value{};                  // 1 フィールド
};

struct PDataBlock {
  std::string p_id{};           // 2 フィールド
  int value{};
};

using var_t = std::variant<SwitchBlock, PDataBlock>;

// JSON: {"value": 42}
// どちらの型も当てはまるが、SwitchBlock が選ばれる（1 フィールド < 2 フィールド）
var_t v1;
glz::read_json(v1, R"({"value": 42})");
// v1 は SwitchBlock を持つ

// JSON: {"p_id": "test", "value": 99}
// 必要なキーが全部あるのは PDataBlock だけ
var_t v2;
glz::read_json(v2, R"({"p_id": "test", "value": 99})");
// v2 は PDataBlock を持つ
```

この解決は variant にオブジェクトの型が 2 つ以上あり複数の型が JSON にあるキーですべてまかなえるときに働きます。フィールド数が最小の型が自動で選ばれます。使いどころとして公式は 3 つを挙げています。同じ概念で段階的に詳細が増える型。単純な型が複雑な型の部分集合になっている場合。新しい型が古い型にフィールドを足した API のバージョン違い。

複数の段階の例です。

```cpp
struct PersonBasic {
  std::string name{};
};

struct PersonWithAge {
  std::string name{};
  int age{};
};

struct PersonFull {
  std::string name{};
  int age{};
  double height{};
};

using person_variant = std::variant<PersonBasic, PersonWithAge, PersonFull>;

// 入力にあるフィールドに応じて、もっとも具体的な型が自動で選ばれる
person_variant p1;
glz::read_json(p1, R"({"name": "Alice"})");                                    // → PersonBasic
glz::read_json(p1, R"({"name": "Bob", "age": 30})");                           // → PersonWithAge
glz::read_json(p1, R"({"name": "Charlie", "age": 25, "height": 175.5})");      // → PersonFull
```

#### 見分けがつかない型 {#indistinguishable}

キーも型も同じ 2 つの型にはドキュメントの中に区別の手がかりがありません。読み込みでは書いたのがどちらでも最初の型しか作れません。ですからそういう variant を見分けるものなしで JSON から読むことは、**コンパイルエラー**です。

```cpp
struct Celsius { double value{}; };
struct Fahrenheit { double value{}; };
using Temperature = std::variant<Celsius, Fahrenheit>;

Temperature t{};
glz::write_json(Fahrenheit{98.6});          // 問題なし: {"value":98.6}
glz::read_json(t, R"({"value":98.6})");     // static_assert で失敗する
```

直すには `tag` と `ids` を宣言します（次に説明します）。2 つの型が本当に同じ意味なら片方を消す手もあります。書き出しだけのコードには影響しません。

判定に使われるのはリフレクションしたキーの集合（順番は問わない）と各キーのメンバーの型です。スマートポインターを通して見ます。つまり、`std::variant<Celsius, std::unique_ptr<Fahrenheit>>` も拒否されます。キーは同じでも型が違う場合は拒否されません。コンパイル時にキーの集合を決められない型（`std::variant<std::vector<int>, std::deque<int>>`・マップ・独自の読み込みを持つ型）も拒否されません。それらは上で説明した方法で決まりますが、先にある型の読み込みが値を受け付けてしまうことがあります。書いたとおりの型が戻ると確実に言えるのは、区別のための印（discriminator）を付けたときだけです。

ほかの形式（JSONB・BSON・BEVE・MessagePack・CBOR・YAML）は、こういう variant を同じようには拒否しません。JSONB と BSON はオブジェクトの型が 2 つあるタグなしの variant をすべて拒否します。BEVE・MessagePack・CBOR・YAML は、実行時に最初の型にまとめます。BEVE の詳細は公式の `binary.md` にあるとのことですが、このページを書くときに読んでいません。

### タグ付きの variant

自動で決めたくないとき明示的に型を決めたいときキーに入っている値で型を決めたいときは、タグを使います。次のような場面に役立ちます。

- フィールドがあるかどうかに関係なく、型を選ぶ方法を明確にしたいとき。
- 自動の決定が曖昧になりそうまたは予測しにくいとき。
- 同じフィールド構造の型を扱うとき。

```cpp
struct put_action {
  std::map<std::string, int> data{};
};

template <>
struct glz::meta<put_action> {
  using T = put_action;
  static constexpr auto value = object(&T::data);
};

struct delete_action {
  std::string data{};
};

template <>
struct glz::meta<delete_action> {
  using T = delete_action;
  static constexpr auto value = object(&T::data);
};
```

この 2 つの型はキー（`data`）が同じなので、自動では見分けられません。variant の側にタグを宣言します。

```cpp
using tagged_variant = std::variant<put_action, delete_action>;

template <>
struct glz::meta<tagged_variant> {
  static constexpr std::string_view tag = "action";                  // タグのキー名
  static constexpr auto ids = std::array{"PUT", "DELETE"};           // 型ごとの値。省略すると、型の名前（glz::name_v）が使われる
};
```

テストです。

```cpp
suite tagged_variant_tests = [] {
  "tagged_variant_write_tests"_test = [] {
    tagged_variant var = delete_action{{"the_internet"}};
    std::string s{};
    glz::write_json(var, s);
    expect(s == R"({"action":"DELETE","data":"the_internet"})");     // タグが先頭のキーとして足される
  };

  "tagged_variant_read_tests"_test = [] {
    tagged_variant var{};
    expect(glz::read_json(var, R"({"action":"DELETE","data":"the_internet"})") == glz::error_code::none);
    expect(std::get<delete_action>(var).data == "the_internet");     // タグの値から delete_action が選ばれる
  };
};
```

#### タグの載せ方を選ぶ

判別つきの variant を JSON でどういう形にするかは、中に入っている型ではなくvariant の型で決まります。Glaze は `glz::meta` から 1 回だけ決めて、すべての型がそれに従います。

3 つの形があります。`glz::meta` に何も宣言しなければタグはなく、入っている型の値がそのまま書かれ読み込み時に型を決めます。`tag` だけを宣言すると**内部タグ**で、`{"type":"circle","radius":5}` のように型のオブジェクトにキーを足します。`tag` と `content` の両方を宣言すると**隣接タグ**で、`{"type":"circle","value":{"radius":5}}` のようにタグと値を別のキーに置きます。

内部タグはタグを型自身のオブジェクトに混ぜ込みます。見た目がいちばんきれいで既定の選択に向いています。ただし、型がオブジェクトのときだけ使えます。`[1,2]` や `42` のような値にはキーを足す場所がありません。

オブジェクトでない型を含む variant に `tag` だけを宣言すると、コンパイルエラーです。

```cpp
using Mixed = std::variant<Circle, std::vector<double>, int>;

template <> struct glz::meta<Mixed> {
  static constexpr std::string_view tag = "type";                     // static_assert で失敗する
  static constexpr auto ids = std::array{"circle", "vec", "num"};
};
```

古い版ではこれを受け付けてオブジェクトでない型をタグなしで黙って書いていました。1 つの variant に `{"type":"circle",…}`・`[1,2]`・`42` というスキーマで説明できない形が混ざり、形が同じでタグのない型どうしは読むときに区別がつきませんでした。今は `content` を宣言します。

隣接タグはタグを値の隣の別のキーに置きます。どんな型にも使えます。代わりに入れ子が 1 段増えます。

```cpp
template <> struct glz::meta<Mixed> {
  static constexpr std::string_view tag = "type";            // タグのキー名
  static constexpr std::string_view content = "value";       // 値を入れるキー名
  static constexpr auto ids = std::array{"circle", "vec", "num"};
};

glz::write_json(Mixed{Circle{5}});                  // {"type":"circle","value":{"radius":5}}
glz::write_json(Mixed{std::vector<double>{1,2}});   // {"type":"vec","value":[1,2]}
glz::write_json(Mixed{42});                         // {"type":"num","value":42}
```

隣接タグでは判別が型の形に左右されないので、形が同じ型でも正しく往復します。

```cpp
using AV = std::variant<std::vector<double>, std::deque<double>>;     // 形（配列）が同じ

template <> struct glz::meta<AV> {
  static constexpr std::string_view tag = "type";
  static constexpr std::string_view content = "value";
  static constexpr auto ids = std::array{"vec", "deq"};
};

AV v = std::deque<double>{1, 2, 3};
auto s = glz::write_json(v).value();          // {"type":"deq","value":[1,2,3]}
glz::read_json<AV>(s)->index();               // 1 → 書いたとおりの deque が戻る
```

<svg class="fig flow" viewBox="0 0 720 270" role="img" aria-label="variant の 3 つの表現。タグなし、内部タグ、隣接タグの JSON の形"><defs><marker id="grC" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">variant に Circle{radius=5} が入っているときの JSON の形</text><rect x="16" y="42" width="204" height="150" rx="9" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="2"/><text x="118" y="64" text-anchor="middle" style="font-size:13px;font-weight:600">タグなし（既定）</text><text x="118" y="90" text-anchor="middle" style="font-size:12px;font-family:monospace">{"radius":5}</text><text x="118" y="116" text-anchor="middle" style="font-size:11px">入っている型の値だけ</text><text x="118" y="136" text-anchor="middle" style="font-size:11px">読むときは JSON の形で決める</text><text x="118" y="156" text-anchor="middle" style="font-size:11px">同じ形の型は区別できない</text><rect x="258" y="42" width="204" height="150" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="360" y="64" text-anchor="middle" style="font-size:13px;font-weight:600">内部タグ（tag）</text><text x="360" y="90" text-anchor="middle" style="font-size:12px;font-family:monospace">{"type":"circle","radius":5}</text><text x="360" y="116" text-anchor="middle" style="font-size:11px">オブジェクトにキーを足す</text><text x="360" y="136" text-anchor="middle" style="font-size:11px">見た目がいちばんきれい</text><text x="360" y="156" text-anchor="middle" style="font-size:11px">オブジェクトの型だけで使える</text><rect x="500" y="42" width="204" height="150" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="602" y="64" text-anchor="middle" style="font-size:13px;font-weight:600">隣接タグ（tag + content）</text><text x="602" y="90" text-anchor="middle" style="font-size:11px;font-family:monospace">{"type":"circle","value":{"radius":5}}</text><text x="602" y="116" text-anchor="middle" style="font-size:11px">タグと値を別のキーに置く</text><text x="602" y="136" text-anchor="middle" style="font-size:11px">どんな型でも使える</text><text x="602" y="156" text-anchor="middle" style="font-size:11px">入れ子が 1 段増える</text><text x="14" y="222" style="font-size:12px">どの形になるかは variant の型（glz::meta）で決まり、入っている型には依存しない。</text><text x="14" y="242" style="font-size:12px">JSON・BEVE・JSONB・MessagePack・CBOR で、2 つのタグの形は同じ。</text><text x="14" y="262" style="font-size:12px">tag だけを、オブジェクトでない型を含む variant に宣言すると、コンパイルエラーになる。</text></svg>

補足があります。

- 2 つのキー（`tag` と `content`）は読み込みのときどちらの順番でも構いません。これ以外のキーは既定のオプションでは `unknown_key` のエラーです。
- `tag` と `content` は違う名前にします。`content` を使うには `tag` が要ります。
- 2 つの表現は JSON・BEVE・JSONB・MessagePack・CBOR で同じです。ですから `glz::beve_to_json(glz::write_beve(v))` は `glz::write_json(v)` と一致します。`glz::jsonb_to_json` でも同じです。
- `tag` も `content` も宣言しない variant は、どの形式でも入っている型の値が、判別なしで書かれます。読み込みでは宣言順に試すので、形が同じ型どうしは区別できません。区別が大事なら `tag` を宣言します。JSON ではそれがコンパイルエラーになる場合があります（[見分けがつかない型](#indistinguishable)）。
- BEVE の `structs_as_arrays` では隣接タグは `[id, value]` という 2 要素の配列になります。内部タグはキーそのものが仕組みなので、配列には写せません。このモードで `tag` だけを宣言すると、コンパイルエラーです。
- `glz::json_schema` は隣接タグの variant を判別の `const` を持つ 2 つのプロパティのオブジェクトの `oneOf` として表します。
- YAML は隣接タグがまだ実装されておらず内部タグだけです。`content` を宣言して YAML を読み書きすると、別の形に黙って切り替わるのではなく、コンパイルエラーになります。TOML はどちらの表現でも判別に対応しておらず入っている型をタグなしで書きます。

#### タグを構造体の中に持たせる

タグを構造体のメンバーとして持たせる方法もあります。実行時に `std::visit` を使わずにどの型かを調べられます。

```cpp
// 文字列のタグを持たせる例
struct CreateAction {
  std::string action{"CREATE"};            // タグのフィールドを持つ。既定値を型ごとに決めておく
  std::string resource;
  std::map<std::string, std::string> attributes;
};

struct UpdateAction {
  std::string action{"UPDATE"};
  std::string id;
  std::map<std::string, std::string> changes;
};

struct DeleteAction {
  std::string action{"DELETE"};
  std::string id;
};

using ActionVariant = std::variant<CreateAction, UpdateAction, DeleteAction>;

template <>
struct glz::meta<ActionVariant> {
  static constexpr std::string_view tag = "action";                     // タグになるフィールド名
  static constexpr auto ids = std::array{"CREATE", "UPDATE", "DELETE"}; // 型ごとの値
};
```

```cpp
// 書き出し: タグが二重にならず、"action" は 1 つだけ
ActionVariant v = UpdateAction{"UPDATE", "123", {{"status", "active"}}};
auto json = glz::write_json(v);
// 結果: {"action":"UPDATE","id":"123","changes":{"status":"active"}}

// 読み込み: タグのフィールドが自動で設定される
ActionVariant v2;
glz::read_json(v2, json.value());
if (std::holds_alternative<UpdateAction>(v2)) {
  auto& update = std::get<UpdateAction>(v2);
  // std::visit なしで、判別に直接アクセスできる
  assert(update.action == "UPDATE");
}
```

タグに列挙型も使えます。型の安全性が上がります。

```cpp
enum class OperationType { GET, POST, PUT, DELETE };

// 列挙型の文字列への対応を定義する
template <>
struct glz::meta<OperationType> {
  using enum OperationType;
  static constexpr auto value = enumerate(GET, POST, PUT, DELETE);
};

struct GetRequest {
  OperationType operation{OperationType::GET};      // 列挙型のタグを持つ
  std::string path;
  std::map<std::string, std::string> params;
};

struct PostRequest {
  OperationType operation{OperationType::POST};
  std::string path;
  std::string body;
};

using RequestVariant = std::variant<GetRequest, PostRequest>;

template <>
struct glz::meta<RequestVariant> {
  static constexpr std::string_view tag = "operation";
  static constexpr auto ids = std::array{"GET", "POST"};
};

// 列挙型は、JSON では文字列で書かれる
RequestVariant req = PostRequest{OperationType::POST, "/api/users", R"({"name":"Alice"})"};
auto json = glz::write_json(req);
// 結果: {"operation":"POST","path":"/api/users","body":"{\"name\":\"Alice\"}"}
```

タグを構造体に埋め込む利点は 4 つです。`std::visit` なしでタグの値に直接アクセスできる。JSON にタグが 1 回しか出ない（重複がない）。列挙型を使えばコンパイル時の検査が効く。判別がそれが説明するデータの近くにまとまる。

#### リフレクションできる構造体のタグ付き variant

構造体に `glz::meta` を書かなくても、タグ付きの variant が使えます。

```cpp
// 単純な構造体。glz::meta は要らない
struct Person {
  std::string name;
  int age;
};

struct Animal {
  std::string species;
  float weight;
};

struct Vehicle {
  std::string model;
  int wheels;
};

using EntityVariant = std::variant<Person, Animal, Vehicle>;

// タグのために、variant にだけ meta を書く
template <>
struct glz::meta<EntityVariant> {
  static constexpr std::string_view tag = "type";
  static constexpr auto ids = std::array{"person", "animal", "vehicle"};
};

// 書き出しには、型のタグが入る
EntityVariant e = Person{"Alice", 30};
auto json = glz::write_json(e);
// 結果: {"type":"person","name":"Alice","age":30}

// 読み込みは、タグで型を決める
EntityVariant e2;
glz::read_json(e2, R"({"type":"animal","species":"Lion","weight":190.5})");
// e2 は Animal{"Lion", 190.5f} を持つ

// タグとフィールドの検証: タグの値とフィールドが一致しなければ、エラーになる
EntityVariant e3;
auto error = glz::read_json(e3, R"({"species":"Lion","type":"person","weight":190.5})");
// エラー: no_matching_variant_type（タグは "person" だが、フィールドは Animal のもの）
```

最後の例はタグの検証です。キーの順番が違っていてもタグは `"person"` なのに、キーが `Animal` のものなのでエラーになります。

#### 既定の型（キャッチオール）

タグ付きの variant ではあらかじめ決めたリストにないタグの値が届くことがあります。`ids` の配列を variant の型の数より短くすると、Glaze は ID のない最初の型を未知のタグの受け皿（既定の型）にします。

```cpp
struct CreateAction {
  std::string action{"CREATE"};
  std::string resource;
  std::map<std::string, std::string> attributes;
};

struct UpdateAction {
  std::string action{"UPDATE"};
  std::string id;
  std::map<std::string, std::string> changes;
};

// 未知のアクション用の受け皿
struct UnknownAction {
  std::string action;                       // 実際のタグの値が入る
  std::optional<std::string> id;
  std::optional<std::string> resource;
  std::optional<std::string> target;
  // 未知の形式に備えて、省略可能なフィールドを足せる
};

using ActionVariant = std::variant<CreateAction, UpdateAction, UnknownAction>;

template <>
struct glz::meta<ActionVariant> {
  static constexpr std::string_view tag = "action";
  // 型は 3 つで ID は 2 つだけ。UnknownAction が既定の型になる
  static constexpr auto ids = std::array{"CREATE", "UPDATE"};
};
```

```cpp
// 既知のアクションは、期待どおりに動く
std::string_view json = R"({"action":"CREATE","resource":"user","attributes":{"name":"Alice"}})";
ActionVariant av;
glz::read_json(av, json);
// av は CreateAction を持ち、action == "CREATE"

// 未知のアクションは、既定の型に回る
json = R"({"action":"DELETE","id":"123","target":"resource"})";
glz::read_json(av, json);
// av は UnknownAction を持ち、action == "DELETE"
if (std::holds_alternative<UnknownAction>(av)) {
  auto& unknown = std::get<UnknownAction>(av);
  std::cout << "Unknown action: " << unknown.action << std::endl;   // DELETE と表示される
}
```

公式はこの機能の用途を 4 つ挙げています。将来のアクションを既存のコードを壊さずに扱える（前方互換）。API のバージョンが違う新しいメッセージを穏やかに扱える。未知の操作を失敗にせず捕まえて記録できる。拡張が独自のアクションを定義できるプラグインの仕組み。

既定の型は数値のタグでも使えます。

```cpp
struct TypeA {
  int type{1};
  std::string data;
};

struct TypeB {
  int type{2};
  double value;
};

struct TypeDefault {
  int type;                                // 実際の数値のタグが入る
  std::optional<std::string> data;
  std::optional<double> value;
};

using NumericVariant = std::variant<TypeA, TypeB, TypeDefault>;

template <>
struct glz::meta<NumericVariant> {
  static constexpr std::string_view tag = "type";
  static constexpr auto ids = std::array{1, 2};     // それ以外の値は TypeDefault が受ける
};

// 99 は未知なので、TypeDefault に回る
std::string_view json = R"({"type":99,"data":"unknown"})";
NumericVariant nv;
glz::read_json(nv, json);
// nv は TypeDefault を持ち、type == 99
```

重要な注意が 3 つあります。既定の型は対応する ID を持たない、variant の最後の型にします。既定の型のタグのフィールドには JSON にある実際のタグの値が入ります。既定の型になるのは ID のない最初の 1 つだけで、既定の受け皿は 1 つしか持てません。

### スマートポインターの variant

`std::unique_ptr` と `std::shared_ptr` も variant の選択肢として使えます。自動の決定もタグ付きも対応しています。多態的な型、ファクトリー、variant の中での所有権の管理に便利です。

#### 自動の決定

スマートポインターでもフィールド名による自動の決定がそのまま働きます。

```cpp
struct Cat {
  std::string name;
  int lives;
};

struct Dog {
  std::string name;
  std::string breed;
};

// スマートポインターの variant。自動の決定が動く
using PetVariant = std::variant<std::unique_ptr<Cat>, std::unique_ptr<Dog>>;

PetVariant pet;
glz::read_json(pet, R"({"name":"Fluffy","lives":9})");
// pet は std::unique_ptr<Cat> を持つ

glz::read_json(pet, R"({"name":"Rover","breed":"Labrador"})");
// pet は std::unique_ptr<Dog> を持つ
```

#### タグ付き

```cpp
struct SiteDiagnostic {
  std::string message;
  int severity;
};

struct DerivedSite {
  std::string message;
  int severity;
  std::string additional_info;
};

using DiagnosticVariant = std::variant<
    std::unique_ptr<SiteDiagnostic>,
    std::unique_ptr<DerivedSite>
>;

template <>
struct glz::meta<DiagnosticVariant> {
  static constexpr std::string_view tag = "type";
  static constexpr auto ids = std::array{"SiteDiagnostic", "DerivedSite"};
};

// 書き出しには型のタグが入る
DiagnosticVariant diag = std::make_unique<SiteDiagnostic>(
    SiteDiagnostic{"Error occurred", 3}
);
auto json = glz::write_json(diag);
// 結果: {"type":"SiteDiagnostic","message":"Error occurred","severity":3}

// 読み込みは、タグで型を決める
DiagnosticVariant parsed;
glz::read_json(parsed, R"({"type":"DerivedSite","message":"Warning","severity":2,"additional_info":"Details"})");
// parsed は std::unique_ptr<DerivedSite> を持つ
```

重要な注意が 4 つあります。スマートポインターは読み込みの途中で自動に確保されます。書き出しのとき null のスマートポインターはエラーになります。自動の決定とタグ付きの両方が、スマートポインターで動きます。`std::variant<Cat, std::unique_ptr<Dog>>` のように混ぜた variant も対応しています。

### BEVE と JSON の変換

BEVE のバージョン 2 は variant を自己記述的な普通の値として、JSON とまったく同じ形で書きます。内部タグは混ぜ込んだオブジェクト、隣接タグは 2 メンバーのオブジェクト、タグなしは入っている型の値そのものです。`{"index":…,"value":…}` のような包みも型タグの拡張バイトもありません。

2 つの形式が一致するので `glz::beve_to_json` は variant を忠実に変換できます。

```cpp
auto beve = glz::write_beve(v).value();
std::string json{};
glz::beve_to_json(beve, json);          // json == glz::write_json(v).value()
```

型タグの拡張バイトを持つバージョン 1 のバッファは、今でも読めます。詳細は公式の `binary.md` にありますが、読んでいないので解説していません。

## null になれる型 {#nullable}

`std::optional` やスマートポインター、生のポインターのように「値がないかもしれない」型は、JSON の `null` に対応します。Glaze は `nullable_t` というコンセプトを満たす型をすべてこの仲間として扱います。自作の型でもこのコンセプトを満たせば、読み書きできます。

```cpp
template <class T>
concept nullable_t = !meta_value_t<T> && !str_t<T> && requires(T t) {
  bool(t);          // bool に変換できる（値があるかを調べられる）
  {
    *t              // 間接参照して、中身を取り出せる
  };
};
```

### 生のポインター

`T*` の生のポインターも null になれる型として扱われ `nullable_t` を自動で満たします。

#### 書き出し

単独のポインターを書くとき null のポインターは `null` に null でないポインターは指している値になります。

```cpp
int* ptr = nullptr;
std::string json;
glz::write_json(ptr, json);  // 結果: "null"

int value = 42;
ptr = &value;
glz::write_json(ptr, json);  // 結果: "42"
```

構造体のメンバーがポインターのときの動きは、`skip_null_members` オプションで決まります。

既定（`skip_null_members = true`）では null のポインターのメンバーは出力から省かれます。

```cpp
struct my_struct {
  int* ptr{};                 // null のまま
  double value{3.14};
};

my_struct obj;
std::string json;
glz::write_json(obj, json);  // 結果: {"value":3.14}

int x = 10;
obj.ptr = &x;                // ポインターに値を設定する
glz::write_json(obj, json);  // 結果: {"ptr":10,"value":3.14}
```

`skip_null_members = false` にすると null のメンバーは `null` として書かれます。

```cpp
constexpr auto opts = glz::opts{.skip_null_members = false};
my_struct obj;
std::string json;
glz::write<opts>(obj, json);  // 結果: {"ptr":null,"value":3.14}
```

ポインターのメンバーは純粋なリフレクションでもそのまま使えます。`glz::meta` は要りません。

```cpp
struct example {
  int* int_ptr{};
  std::string* str_ptr{};
  double value{};
};
// glz::meta は要らない。自動のリフレクションが、ポインターのメンバーを正しく扱う
```

生のポインターは `std::optional` や `std::shared_ptr` のようなほかの null になれる型と同じ動きをします。`skip_null_members` に従い null のメンバーを省くか `null` で書くかを選べて、null でない値は指している先のデータとして書かれます。

!!! warning "ポインターの寿命"
    構造体に生のポインターを入れるときは、書き出しの間、指している先のデータが有効であることを確かめます。Glaze は指している先のオブジェクトの寿命を管理しません。

#### 読み込み

すでに確保されているポインター（null でない）には、指している先のオブジェクトに直接読み込みます。

```cpp
struct example {
  int x{}, y{}, z{};
};

example obj;
example* ptr = &obj;  // 確保済み

std::string json = R"({"x":1,"y":2,"z":3})";
glz::read_json(ptr, json);  // 動く: 既存のオブジェクトに読み込む
// obj.x == 1, obj.y == 2, obj.z == 3
```

null のポインターは既定では読み込みのとき Glaze が**メモリを確保しません**。安全のための仕様です。Glaze は `new` を呼ぶ必要がありますが、そのメモリがどう解放されるかを知りません。確保を許すとメモリリークを簡単に作ってしまいます。

```cpp
example* ptr = nullptr;
std::string json = R"({"x":1,"y":2,"z":3})";
auto ec = glz::read_json(ptr, json);
// ec == glz::error_code::invalid_nullable_read（設計どおりに失敗する）
```

null のポインターへの確保が必要なら `allocate_raw_pointers` オプションを有効にします。ポインターのコンテナを読むときなどあらかじめ確保するのが難しい場面で便利です。

```cpp
struct alloc_opts : glz::opts {
  bool allocate_raw_pointers = true;                // 確保を許す
};

// 単独のポインター
example* ptr = nullptr;
std::string json = R"({"x":1,"y":2,"z":3})";
auto ec = glz::read<alloc_opts{}>(ptr, json);
// ptr は new で確保され、値が入る
// 重要: 使い終わったら自分で delete する
delete ptr;

// ポインターの vector
std::vector<example*> vec;
std::string json_array = R"([{"x":1,"y":2,"z":3},{"x":4,"y":5,"z":6}])";
auto ec2 = glz::read<alloc_opts{}>(vec, json_array);
// vec には、新しく確保された 2 つのポインターが入る
// 重要: 各ポインターを自分で delete する
for (auto* p : vec) delete p;
```

!!! warning "確保したメモリは自分で解放する"
    `allocate_raw_pointers = true` では**確保したメモリの管理は自分の責任**です。Glaze は `new` で確保しますが、追跡も解放もしません。適切に `delete` しないとメモリリークになります。

このオプションは JSON・BEVE・CBOR・MSGPACK のすべての形式で動きます。

null になれる型に読み込むには型が `.reset()` を持つか空の波括弧からの代入（`value = {}`）ができる必要があります。`"null"` を読んだときに Glaze が値をリセットするためです。

### nullable_value_t

`std::optional` に似ているのに `operator bool()` を持てない型があります。その場合は `nullable_value_t` というコンセプトに合わせます。

```cpp
// operator bool() を定義できない、optional のような型用
template <class T>
concept nullable_value_t = !meta_value_t<T> && requires(T t) {
  t.value();                                           // 中身を取り出せる
  {
    t.has_value()                                      // 値があるかを調べられる
  } -> std::convertible_to<bool>;
};
```

## C++26 の P2996 リフレクション {#p2996}

ここまでの純粋なリフレクションは `__PRETTY_FUNCTION__` の文字列を解析したり構造化束縛を使った探り方に頼っています。巧妙ですがメンバーが 128 個までという上限があります。そのうえ、コンストラクターを持つ型などは扱えません。

C++26 の標準に入る P2996 は、リフレクションを言語の機能にしました。Glaze はこれを代替の土台として使えます。公式は P2996 が 2025 年 6 月に C++26 に採用されたと書いています。

### 概要

P2996 は型の情報のコンパイル時の問い合わせ構造体のメンバーの列挙、メンバーの名前と型の取得、リフレクションしたものをコードへ戻す展開（splice）を提供します。

`GLZ_REFLECTION26` を有効にすると Glaze は次の機能に P2996 を使います。メンバーを数える `count_members<T>`。メンバーへの参照のタプルを作る `to_tie(T&)`。N 番目のメンバーの名前の `member_nameof<N, T>`。全メンバー名の配列の `member_names<T>`。型の名前を文字列で得る `type_name<T>`。

Glaze の API は変わりません。JSON・BEVE・CSV などのすべての形式が、これまでどおりに動きます。

### 必要な環境

P2996 のリフレクションに対応した C++26 のコンパイラが必要です。

- GCC 16 以降: リフレクションの対応が GCC のトランクに入りました。Ubuntu Toolchain PPA かソースからのビルドで入手できます。対応するリフレクションの提案の一覧は、GCC 16 の変更点のページにあります。
- Bloomberg の clang-p2996: P2996 に対応した、実験的な Clang の派生版です。リポジトリは `https://github.com/bloomberg/clang-p2996`、Docker イメージは `vsavkov/clang-p2996:amd64` です。

コンパイラのフラグです。

```bash
# GCC 16 以降
g++-16 -std=c++26 -freflection

# Bloomberg の clang-p2996
clang++ -std=c++26 -freflection -fexpansion-statements -stdlib=libc++
```

`-std=c++26` は C++26 のモードを有効にします。`-freflection` は P2996 のリフレクションを有効にします。`-fexpansion-statements` は展開文を有効にするもので、Bloomberg の Clang でだけ必要です。`-stdlib=libc++` は `<meta>` ヘッダーに必要で、同じく Bloomberg の Clang だけです。

### P2996 を有効にする

方法が 3 つあります。

方法 1: CMake（推奨）

```cmake
set(glaze_ENABLE_REFLECTION26 ON)       # FetchContent_MakeAvailable の前に設定する
FetchContent_MakeAvailable(glaze)
```

方法 2: コンパイラの定義

```bash
clang++ -DGLZ_REFLECTION26=1 -std=c++26 -freflection ...
```

方法 3: 自動検出

コンパイラが `__cpp_lib_reflection` か `__cpp_impl_reflection` を定義していれば、Glaze が自動で P2996 を有効にします。

有効かどうかをコンパイル時に確かめられます。

```cpp
#include "glaze/core/feature_test.hpp"

#if GLZ_REFLECTION26
// P2996 のリフレクションが使える
#endif

// constexpr の変数でも調べられる
if constexpr (glz::has_reflection26) {
  // P2996 用のコード
}
```

### 使用例

API は P2996 を使っても、従来のリフレクションでも同じです。

```cpp
#include "glaze/glaze.hpp"

struct Person {
  std::string name;
  int age;
  double height;
};

int main() {
  // JSON の書き出しは同じように動く
  Person p{"Alice", 30, 1.65};
  std::string json = glz::write_json(p).value_or("error");
  // {"name":"Alice","age":30,"height":1.65}

  // メンバー名の取得
  constexpr auto names = glz::member_names<Person>;
  // names == {"name", "age", "height"}

  // メンバー数の取得
  constexpr auto count = glz::detail::count_members<Person>;
  // count == 3

  // 型名の取得
  constexpr auto type = glz::type_name<Person>;
  // type == "Person"

  // to_tie でメンバーに参照でアクセスする
  auto tie = glz::to_tie(p);
  glz::get<0>(tie) = "Bob";  // p.name を書き換える
}
```

### P2996 の利点

従来の方法と P2996 の違いを項目ごとに見ます。

メンバー数の上限: 従来は 128 個まで、P2996 は上限なしです。

非集成体: 従来は扱えません。P2996 では全面的に対応します。

継承: 従来は明示的な `glz::meta` が要ります。P2996 では自動で基底クラスのメンバーが先に来ます（`bases_of` を使います）。

メンバー名の取り出し: 従来は `__PRETTY_FUNCTION__` の文字列解析、P2996 は `std::meta::identifier_of` です。

メンバー数: 従来は構造化束縛による探り P2996 は `nonstatic_data_members_of().size()` です。

private メンバーへのアクセス: 従来は限定的、P2996 は `access_context::unchecked()` を使えばすべて可能です。

安全性: 従来はコンパイラ固有の小技に頼っていました。P2996 は標準化された API です。

#### メンバー数の上限がなくなる

従来のリフレクションは構造化束縛を使ったコンパイル時の二分探索で、メンバー数を調べます。このため構造体は 128 メンバーまでに制限されます。P2996 にはこの上限がありません。

```cpp
// P2996 なら動く。従来のリフレクションでは失敗する
struct LargeStruct {
  int field1, field2, /* ... */ field200;
};

constexpr auto count = glz::detail::count_members<LargeStruct>;
// count == 200（P2996 のとき）
```

#### 非集成体への対応

従来のリフレクションは集成体でなければなりません。ユーザー定義のコンストラクター、private のメンバー、仮想関数、基底クラスが使えません。P2996 はこの制限を取り除きます。

コンストラクターを持つクラスです。

```cpp
class ConstructedClass {
 public:
  std::string name;
  int value;

  ConstructedClass() : name("default"), value(0) {}                       // 既定のコンストラクター
  ConstructedClass(std::string n, int v) : name(std::move(n)), value(v) {} // 引数つきのコンストラクター
};

// P2996 なら動く
std::string json;
glz::write_json(ConstructedClass{"test", 42}, json);
// {"name":"test","value":42}
```

private のメンバーを持つクラスです。ここは `glz::meta` でアクセスを許します。

```cpp
class PrivateMembers {
  std::string secret;                                        // private のメンバー
  int hidden;
 public:
  PrivateMembers(std::string s, int h) : secret(std::move(s)), hidden(h) {}
  friend struct glz::meta<PrivateMembers>;                   // meta に private へのアクセスを許す
};

template <>
struct glz::meta<PrivateMembers> {
  using T = PrivateMembers;
  static constexpr auto value = object(&T::secret, &T::hidden);   // メンバーポインターで列挙する
};
```

仮想関数を持つクラスです。

```cpp
class VirtualClass {
 public:
  std::string name;
  virtual ~VirtualClass() = default;
  virtual void do_something() {}
};

// P2996 なら動く
constexpr auto count = glz::detail::count_members<VirtualClass>;
// count == 1（'name' だけ。仮想関数テーブルのポインターは数えない）
```

継承では基底クラスのメンバーが自動で含まれます。

```cpp
class Base {
 public:
  std::string name;
  int id;
  Base() : name("base"), id(0) {}
};

class Derived : public Base {
 public:
  std::string extra;
  Derived() : Base(), extra("derived") {}
};

// glz::meta は要らない。P2996 が基底クラスのメンバーを自動で含める
std::string json;
glz::write_json(Derived{}, json);
// {"name":"base","id":0,"extra":"derived"}

// メンバー名には、継承したメンバーも含まれる（基底が先、派生が後）
constexpr auto names = glz::member_names<Derived>;
// names == {"name", "id", "extra"}

constexpr auto count = glz::detail::count_members<Derived>;
// count == 3（Base から 2 つ、Derived から 1 つ）
```

各基底クラスのメンバーは派生クラス自身のメンバーより前に来ます。基底クラスは宣言の順でそれぞれを再帰的にたどります。仮想基底クラスは 1 つの部分オブジェクトなので、仮想継承のひし形ではメンバーは 1 回だけ並びます。private の基底クラスは private のメンバーと同じようにリフレクションされます。

次の 2 つの場合はコンパイルエラーになります。黙って間違ったキーを作るのを避けるためです。

- 基底クラスが `glz::meta` か局所の `glaze` 構造体を持つ。リフレクションはそのメタデータを派生クラスに適用できず基底クラスのメンバーが C++ の名前で書かれてしまいます。派生クラスに専用の `glz::meta` を書きます。
- 基底クラスのメンバーが別のメンバーと同じ名前になり 2 つが 1 つのキーを共有してしまう。どちらかを改名するか派生クラスに `glz::meta` を書きます。

### 列挙型を自動で文字列にする {#p2996-enum}

P2996 が有効なら `glz::meta` を書かなくても、列挙型を自動で文字列にできます。使うのは `reflect_enums` オプションです。基本の `glz::opts` にはないので自前のオプション構造体で有効にします。

```cpp
struct reflect_enums_opts : glz::opts {
  bool reflect_enums = true;                    // 列挙型を自動で文字列にする
};

enum class Color { Red, Green, Blue };

Color c = Color::Green;

// 列挙型を文字列で書く
auto json = glz::write<reflect_enums_opts{}>(c).value_or("error");
// json == "\"Green\""

// 文字列から列挙型に戻す
Color c2;
glz::read<reflect_enums_opts{}>(c2, json);
// c2 == Color::Green
```

構造体の中の列挙型にも効きます。

```cpp
struct Pixel {
  int x;
  int y;
  Color color;
};

Pixel p{10, 20, Color::Blue};
auto json = glz::write<reflect_enums_opts{}>(p).value_or("error");
// {"x":10,"y":20,"color":"Blue"}
```

名前のない値（`static_cast<Color>(7)` など）を `reflect_enums` で書くと `glz::error_code::unexpected_enum` で失敗します。読み戻せない値だからです。

P2996 は `enum_to_string` と `string_to_enum` のユーティリティ関数も提供します。

```cpp
constexpr auto name = glz::enum_to_string(Color::Red);
// name == "Red"

constexpr auto value = glz::string_to_enum<Color>("Blue");
// value == Color::Blue

constexpr auto invalid = glz::string_to_enum<Color>("Invalid");
// invalid == std::nullopt（該当なしは空の optional）
```

公式の注意書きがあります。`reflect_enums` を使わない場合は P2996 が有効でも `glz::meta` のない列挙型は、これまでどおり基底の整数値で書かれます。

### 型名がきれいになる

P2996 は `std::meta::display_string_of` でより整った型名を返します。

```cpp
// 従来: コンパイラによって "Person" か "struct Person" になりうる
// P2996: 常に "Person"
constexpr auto name = glz::type_name<Person>;
```

!!! warning "破壊的な変更"
    P2996 の `type_name` は名前空間の接頭辞を含まない名前を返します。従来のリフレクションは含みます。従来は `"mylib::MyEnum"`、P2996 は `"MyEnum"` です。型名の正確な形に依存するコード（`rename_key` でのキーの生成など）は、出力が変わる可能性があります。

#### 修飾つきの型名のオプション

`qualified_type_names` オプションは将来の P2996 の実装のために用意されています。Bloomberg の clang-p2996 は、`std::meta::qualified_name_of` にまだ対応していないので、このオプションは P2996 では今のところ効果がありません。従来のリフレクションはこのオプションにかかわらず常に修飾つきの名前を返します。

このオプションと関連の関数（`type_name_for_opts`・`name_for_opts`）は、前方互換のために使えます。

```cpp
struct my_opts : glz::opts {
  bool qualified_type_names = true;
};

// これらの関数は、qualified_name_of が使えるようになったときのために用意されている
constexpr auto name = glz::type_name_for_opts<mylib::MyType, my_opts{}>();
constexpr auto name2 = glz::name_for_opts<mylib::MyType, my_opts{}>();
```

`std::meta::qualified_name_of` が P2996 の実装に加わると、これらの関数は名前空間の接頭辞つきの完全な型名を自動で返すようになります。

### 開発環境（Docker）

Bloomberg の clang-p2996 を入れた Docker コンテナーを、開発とテストに使えます。公式の Dockerfile です。

```dockerfile
FROM ubuntu:22.04

# ビルドに必要なものを入れる
RUN apt-get update && apt-get install -y \
    git cmake ninja-build python3

# Bloomberg の clang-p2996 を取得してビルドする
RUN git clone https://github.com/bloomberg/clang-p2996.git /opt/llvm-project
WORKDIR /opt/llvm-project
RUN cmake -S llvm -B build -G Ninja \
    -DCMAKE_BUILD_TYPE=Release \
    -DLLVM_ENABLE_PROJECTS="clang" \
    -DLLVM_ENABLE_RUNTIMES="libcxx;libcxxabi"
RUN cmake --build build
```

Docker でテストを走らせる例です。

```bash
docker run --rm -v $(pwd):/glaze -w /glaze glaze-p2996-test \
    clang++ -std=c++26 -freflection -fexpansion-statements -stdlib=libc++ \
    -I/glaze/include -DGLZ_REFLECTION26=1 \
    -Wl,-rpath,/opt/llvm-project/build/lib/aarch64-unknown-linux-gnu \
    -o /tmp/test tests/p2996_test/p2996_json_test.cpp && /tmp/test
```

### 実装の仕組み

公式は P2996 の実装が次の基本の操作を使うと説明しています。

```cpp
// 型に対してリフレクションして、メタ情報を得る
constexpr auto type_info = ^^Person;

// 静的でないデータメンバーを、すべて取得する
constexpr auto members = std::meta::nonstatic_data_members_of(
    ^^Person,
    std::meta::access_context::unchecked()       // アクセス指定を無視する
);

// メンバーの名前を取得する
constexpr auto name = std::meta::identifier_of(members[0]);
// name == "name"

// splice でメンバーにアクセスする
Person p;
p.[:members[0]:] = "Alice";  // p.name に代入する
```

`^^Person` は型を値（リフレクション）に変える演算子です。`[: ... :]` はリフレクションをコードに戻す splice です。

Glaze は `access_context::unchecked()` を使ってアクセス指定にかかわらずすべてのメンバーをリフレクションします。このため P2996 の自動リフレクションでは、friend の宣言なしで private のメンバーにも触れます。

ただし、明示的な `glz::meta` で `&T::private_member` のようにメンバーポインターを書く場合は、C++ のメンバーポインターがアクセス制御に従うので、`friend` の宣言が要ります。`unchecked()` で抜けられるのは P2996 の自動リフレクションだけです。

### 互換性

P2996 は**オプトイン**で、標準のコンパイラのビルドには影響しません。既存の `glz::meta` の特殊化はすべてそのまま動きます。`glz::reflectable<T>` と `glz::has_reflect<T>` のコンセプトも同じように動きます。独自のシリアライザー（`glz::to<JSON>`・`glz::from<JSON>`）も影響を受けません。

公式は将来について C++26 のコンパイラが成熟して P2996 が広く使えるようになれば、これが優先のリフレクションの仕組みになると書いています。`__PRETTY_FUNCTION__` を使う従来の方法は C++23 のコンパイラのために残ります。

## 標準ライブラリの型の対応 {#stl}

Glaze は C++20 のコンセプトで、標準ライブラリだけでなく同じインターフェースを満たす他のライブラリや自作の型にも対応します。

### 配列になる型

配列の型は JSON の配列に変換されます。標準ライブラリのインターフェースに合えば、自作のコンテナーでも使えます。

- `std::tuple`、`std::array`、`std::vector`、`std::deque`、`std::list`、`std::forward_list`
- `std::span`
- `std::set`、`std::unordered_set`

### オブジェクトになる型

- `glz::object`（コンパイル時の型が混ざったオブジェクト）
- `std::map`、`std::unordered_map`
- `glz::ordered_small_map`（挿入順を保つ。キーは文字列。コンパクト）
- `glz::ordered_map`（挿入順を保つ。任意のキー。Robin Hood ハッシュ）

挿入順を保つ 2 つのマップは[挿入順を保つマップ](#ordered-maps) で説明します。

### variant

`std::variant` は自動の決定とタグ付きに対応します。スマートポインター（`std::unique_ptr`・`std::shared_ptr`）もタグ付きを含めて、完全に使えます。詳しくは [variant](#variant) です。

### null になれる型

`std::unique_ptr`、`std::shared_ptr`、`std::optional`、生のポインター（`T*`）が対象です。null になれる型は有効な入力によって確保され `null` というキーワードで空になります。スマートポインターは variant の選択肢としても使えます（`std::variant<std::unique_ptr<A>, std::unique_ptr<B>>` など）。

生のポインターは自動のリフレクションで動き `skip_null_members` オプションに従います。詳しくは [null になれる型](#nullable) です。

### 文字列になる型

`std::string`、`std::string_view`、`std::filesystem::path` が文字列として扱われます。`std::filesystem::path` は GCC と MSVC の純粋なリフレクションでは動きません（`glz::meta` が要ります）。

`std::bitset` も文字列になります。

```cpp
std::bitset<8> b = 0b10101010;
// 文字列として書かれる: "10101010"
```

### 時間の型（chrono）

`std::chrono::duration<Rep, Period>` は数値の個数として書かれます。`std::chrono::system_clock::time_point` は JSON では ISO 8601 形式の文字列、TOML ではネイティブの日時です。`std::chrono::steady_clock::time_point` と `std::chrono::high_resolution_clock::time_point` は数値の個数です。`std::chrono::year_month_day` は TOML のローカル日付、`std::chrono::hh_mm_ss<Duration>` は TOML のローカル時刻として書かれます。

時刻の書き出しの詳細と `epoch_time` のラッパーは、公式の `chrono.md` にあり TOML の日時の対応は `toml.md` にありますが、どちらも読んでいないので解説していません。

### std::expected

`std::expected` は期待した値が JSON で普通に扱われるとおりに処理されます。期待しない値（エラー側）は `"unexpected"` というキーを持つ JSON のオブジェクトとして扱われます。

エラー側の例です。

```json
{"unexpected": "my error string"}
```

## 挿入順を保つマップ {#ordered-maps}

JSON のオブジェクトを読んで、そのまま書き戻したいときキーの順番が変わるのは困ります。`std::map` はキーを並べ替えます。`std::unordered_map` は順番が不定です。Glaze には挿入した順番を保ちながら、高速な検索もできるマップが 2 つあります。

### glz::ordered_small_map

`#include "glaze/containers/ordered_small_map.hpp"`

小さい〜中くらいの JSON のオブジェクト向けに最適化されたコンパクトな文字列キーのマップです。これは[`glz::generic`](glaze-json.md#generic) の既定のマップです。

```cpp
glz::ordered_small_map<int> m;
m["first"] = 1;
m["second"] = 2;
m["third"] = 3;

// 反復の順番は、挿入した順番と同じ
for (auto& [key, value] : m) {
  // "first" → 1, "second" → 2, "third" → 3
}
```

特徴は次のとおりです。

- キー: `std::string` だけです。
- 空のときの大きさ: 24 バイトです。
- 8 個以下の検索: 線形探索で、索引のための負担がありません。
- 8 個より多いときの検索: ソートされたハッシュの索引で二分探索をします。計算量は O(log n) です。
- 異種検索: `std::string_view` とそれに変換できる型が使えます。
- ブルームフィルター: 9〜128 個のマップで、128 バイトのブルームフィルターが、挿入時の重複の検出を速めます。
- 遅延した値の構築: `try_emplace` は、挿入が成功したときだけ `T` を構築します。

API です。

```cpp
glz::ordered_small_map<T> m;

// 挿入
m["key"] = value;
m.emplace("key", value);
m.try_emplace("key", args...);
m.insert({"key", value});
m.insert_or_assign("key", value);

// 検索
auto it = m.find("key");        // string_view を受け付ける
bool has = m.contains("key");
T& val = m.at("key");           // なければ例外を投げる
auto opt = m.lookup("key");     // C++26 のみ。下の lookup() を参照

// 削除
m.erase(it);
m.erase("key");
m.clear();

// 容量
m.size();
m.empty();
m.reserve(n);
m.shrink_to_fit();

// 反復（挿入順）
for (auto& [key, value] : m) { ... }
```

### glz::ordered_map

`#include "glaze/containers/ordered_map.hpp"`

Robin Hood ハッシュを使う汎用の挿入順マップです。キーの型は何でもよくハッシュ関数と等値比較もカスタマイズできます。

```cpp
glz::ordered_map<std::string, int> m;
m["first"] = 1;
m["second"] = 2;
m["third"] = 3;

// 反復の順番は、挿入した順番と同じ
for (auto& [key, value] : m) {
  // "first" → 1, "second" → 2, "third" → 3
}
```

特徴は次のとおりです。

- キー: 任意の型です。
- 検索: Robin Hood ハッシュ表で、平均 O(1) です。
- ハッシュと等値比較: テンプレート引数 `Hash` と `KeyEqual` で指定します。
- 透過的な検索: `Hash::is_transparent` と `KeyEqual::is_transparent` が定義されていれば使えます。
- 順序を崩す削除: 挿入順を犠牲にして、償却 O(1) で削除します。

API です。

```cpp
glz::ordered_map<Key, T, Hash, KeyEqual, Allocator> m;

// 挿入
m["key"] = value;
m.emplace(key, value);
m.try_emplace(key, args...);
m.insert({key, value});
m.insert_or_assign(key, value);

// 検索
auto it = m.find(key);
bool has = m.contains(key);
T& val = m.at(key);            // なければ例外を投げる
auto opt = m.lookup(key);      // C++26 のみ。下の lookup() を参照

// 順序を保つ削除（挿入順を保つ。O(n)）
m.erase(it);
m.erase(key);

// 順序を崩す削除（挿入順を崩す。償却 O(1)）
m.unordered_erase(it);
m.unordered_erase(key);

m.clear();

// 位置によるアクセス
auto& [k, v] = m.front();
auto& [k, v] = m.back();
auto it = m.nth(2);            // 3 番目の要素へのイテレーター
auto* ptr = m.data();          // 内部の配列へのポインター

// ハッシュのポリシー
m.reserve(n);
m.rehash(bucket_count);
float lf = m.load_factor();
m.max_load_factor(0.8f);

// 反復（挿入順）
for (auto& [key, value] : m) { ... }
```

### lookup()

`lookup(key)` は `std::optional<mapped_type&>` を返します。[P3091R6](https://wg21.link/p3091r6) に従っています。`contains` と `at` の組み合わせを 1 回の検索に置き換えます。結果は `std::optional` のモナド操作と組み合わせられます。

```cpp
glz::ordered_map<std::string, int> m{};
m["a"] = 1;

int doubled = m.lookup("a").transform([](int v) { return v * 2; }).value_or(0);   // 見つかれば 2 倍、なければ 0

if (auto slot = m.lookup("a")) {
  *slot = 42;  // 保存されている値に、直接書き込む
}
```

`std::optional<T&>` は C++26 で加わったので、このメソッドは標準ライブラリが提供するときだけコンパイルされます。使う所を `GLZ_HAS_OPTIONAL_REF`（または定数式の `glz::has_optional_ref`）で囲みます。どちらも `glaze/core/feature_test.hpp` にあります。

```cpp
#if GLZ_HAS_OPTIONAL_REF
auto slot = m.lookup(key);
#endif
```

`ordered_map` では異種検索の版は `Hash` と `KeyEqual` の両方が `is_transparent` を宣言しているときだけ使えます。`find` や `at` と同じです。`ordered_small_map` はいつものとおり `std::string_view` に変換できるものなら何でも受け付けます。

### 2 つの選び方

`ordered_small_map` は JSON のオブジェクトや文字列キーに向いています。キーは `std::string` だけです。検索は小さいときは O(n)、大きいときは O(log n) です。空のときの負担は 24 バイトと小さく、8 個以下なら索引は確保されません。削除を O(1) にする `unordered_erase` やハッシュと等値比較の変更はできません。

`ordered_map` は任意のキーや大きなマップに向いています。キーはハッシュできる型なら何でも使えます。検索は平均 O(1) です。空のときの負担は大きく（ベクターとハッシュ表）、小さなマップでもハッシュ表が常にあります。`unordered_erase` による O(1) の削除とハッシュ・等値比較の変更ができます。

`ordered_small_map` を選ぶのはキーが文字列（典型的な JSON）で、マップが小〜中規模（ほとんどの JSON のオブジェクト）で、メモリの効率が大事でいちばん単純でコンパクトなものがほしいときです。

`ordered_map` を選ぶのはキーが文字列でない（`int` や自作の型）とき大きなマップで O(1) の検索が必要なとき、`unordered_erase` で O(1) の削除が必要なとき独自のハッシュや等値比較が必要なときです。

### glz::generic と組み合わせる

既定では `glz::generic` は JSON のオブジェクトに `ordered_small_map` を使います。互換のあるマップなら差し替えられます。

```cpp
// 既定: ordered_small_map で挿入順を保つ
glz::generic json{};

// 組み込みの、キーでソートされるエイリアス（従来の辞書順）
glz::generic_sorted sorted_json{};
glz::generic_sorted_i64 sorted_json_i64{};
glz::generic_sorted_u64 sorted_json_u64{};

// Robin Hood ハッシュの ordered_map を使う
template <class T>
using robin_map = glz::ordered_map<std::string, T>;

using robin_generic = glz::generic_json<glz::num_mode::f64, robin_map>;
```

## volatile のサポート {#volatile}

Glaze は `volatile` 修飾子に対応します。ハードウェアのレジスタを扱うときに特に役立ちます。ゲームの描画やロジックではあまり使う場面はありませんが、組み込みの機器と通信するツールを作るときの参考になります（用途は筆者の補足）。

`glaze/hardware/volatile_array.hpp` には `glz::volatile_array` があります。`std::array` と同じ API を持ちメモリとメソッドが `volatile` です。

自動のリフレクションを使った構造体の例です。

```cpp
struct my_struct {
  glz::volatile_array<uint16_t, 4> a{};    // volatile のメモリを持つ固定長の配列
  bool b{};
  int32_t c{};
  double d{};
  uint32_t e{};
};
```

公式の単体テストです。

```cpp
volatile my_struct obj{{1, 2, 3, 4}, true, -7, 9.9, 12};     // オブジェクト全体を volatile にする
std::string s{};
glz::write_json(obj, s);
expect(s == R"({"a":[1,2,3,4],"b":true,"c":-7,"d":9.9,"e":12})") << s;

obj.a.fill(0);                                                // 全部を 0 にして
obj.b = false;
obj.c = 0;
obj.d = 0.0;
obj.e = 0;

expect(!glz::read_json(obj, s));                              // 読み戻す
expect(obj.a == glz::volatile_array<uint16_t, 4>{1, 2, 3, 4});
expect(obj.b == true);
expect(obj.c == -7);
expect(obj.d == 9.9);
expect(obj.e == 12);
```

## 範囲（ranges） {#ranges}

Glaze は標準の範囲（ranges）に特別に対応します。`std::pair` の範囲やビューを作ると連結した JSON のオブジェクトとして書き出せます。

```cpp
auto num_view =
    std::views::iota(-2, 3) | std::views::transform([](const auto i) { return std::pair(i, i * i); });
// -2 から 2 までの整数と、その 2 乗の pair のビュー
expect(glz::write_json(num_view) == glz::sv{R"({"-2":4,"-1":1,"0":0,"1":1,"2":4})"});   // 数値のキーは文字列になる

auto str_view = std::views::iota(-2, 3) |
                std::views::transform([](const auto i) { return std::pair(i, std::to_string(i * i)); });
expect(glz::write_json(str_view) == glz::sv{R"({"-2":"4","-1":"1","0":"0","1":"1","2":"4"})"});   // 値が文字列のとき
```

### 配列の配列を書きたいとき

2 要素の配列を並べた JSON の配列にしたいときは、値の型に `std::pair` を使いません。`std::pair` はオブジェクトになるからです。代わりに `std::array`、`std::tuple`、`glz::array` を使います。

## 構造体への JSON ポインター {#struct-pointer}

[Glaze：JSON の詳細](glaze-json.md#pointer) では、JSON ポインター（RFC 6901）の書き方を見ました。これは `glz::generic` だけでなく構造体にもそのまま使えます。型の安全性を保ったままパスで値を読み書きできます。実行時に JSON を変える `glz::generic` の RFC 6902（JSON Patch）の機能と違い、コンパイル時に型が決まる版です。

次の 5 つの操作があります。`glz::get` は指定のパスの値を読みます。`glz::set` はパスに値を書きます。`glz::seek` はパスの値に関数を呼びます。`glz::read_as_json` は JSON を構造体のパスに読み込みます。`glz::write_at` は生の JSON のパスに書きます。構造体に対してはすべて使えます。

### get：値を読む

#### get（参照）

指定のパスの値への参照のラッパーを返します。

```cpp
struct Person {
  std::string name;
  int age;
};

Person p{"Alice", 30};

auto name = glz::get<std::string>(p, "/name");     // パスと型を指定する
if (name) {                                         // 見つかって、型も合っていれば、真になる
  // name->get() == "Alice"
  name->get() = "Bob";                              // 参照を通して、値を書き換えられる
}

auto age = glz::get<int>(p, "/age");
if (age) {
  // age->get() == 30
}
```

#### get_if（ポインター）

値へのポインターを返します。見つからないか型が違えば `nullptr` です。

```cpp
Person p{"Alice", 30};

if (auto* name = glz::get_if<std::string>(p, "/name")) {
  // *name == "Alice"
}

// 型が違うと nullptr を返す
auto* wrong = glz::get_if<int>(p, "/name");  // nullptr
```

#### get_value（コピー）

値のコピーを返します。

```cpp
Person p{"Alice", 30};

auto age = glz::get_value<int>(p, "/age");
if (age) {
  // *age == 30（参照ではなくコピー）
}
```

### set：値を書く

指定のパスに値を代入します。

```cpp
struct Config {
  int timeout;
  std::string host;
  struct {
    int port;
    bool ssl;
  } server;                                   // 入れ子の無名構造体
};

Config cfg{30, "localhost", {8080, false}};

glz::set(cfg, "/timeout", 60);                          // 数値を書き換える
glz::set(cfg, "/host", std::string("example.com"));     // 文字列も書ける
glz::set(cfg, "/server/port", 443);                     // 入れ子のメンバーも、パスで指す
glz::set(cfg, "/server/ssl", true);
```

`set` は代入に成功したら `true` を返します。パスが存在しないか型に互換性がないときは `false` です。

### seek：型が分からないときの汎用のアクセス

指定のパスの値にラムダを呼びます。コンパイル時に型が分からないときに便利です。

```cpp
struct Data {
  int x;
  double y;
  std::string z;
};

Data d{1, 2.5, "hello"};

std::any result;
glz::seek([&](auto& value) {
  result = value;                             // value の型はパスごとに決まる
}, d, "/y");
// result は 2.5 を持つ
```

### 入れ子の構造

どの操作も深く入れ子になった構造で使えます。

```cpp
struct Inner {
  int value;
};

struct Middle {
  Inner inner;
  std::vector<int> items;
};

struct Outer {
  Middle middle;
  std::map<std::string, int> scores;
};

Outer obj{{{{42}, {1, 2, 3}}, {{"math", 95}}}};

// 入れ子の構造体にアクセスする
auto val = glz::get<int>(obj, "/middle/inner/value");   // 42

// ベクターの要素にアクセスする
auto item = glz::get<int>(obj, "/middle/items/1");      // 2

// マップの値にアクセスする
auto score = glz::get<int>(obj, "/scores/math");        // 95

// 入れ子の値を書き換える
glz::set(obj, "/middle/inner/value", 100);
glz::set(obj, "/middle/items/0", 10);
```

### JSON のバッファに対する操作

#### read_as_json

JSON を構造体の特定のパスに直接読み込みます。

```cpp
struct Scene {
  struct {
    double x, y, z;
  } position;
  std::string name;
};

Scene scene{};

// JSON を、特定の場所に読み込む
glz::read_as_json(scene, "/position", R"({"x": 1.0, "y": 2.0, "z": 3.0})");
glz::read_as_json(scene, "/name", R"("Main Camera")");
```

#### get_as_json

JSON のバッファの特定のパスから、型つきの値を取り出します。

```cpp
std::string json = R"({"user": {"name": "Alice", "age": 30}})";

auto name = glz::get_as_json<std::string, "/user/name">(json);   // パスはテンプレート引数
// name == "Alice"

auto age = glz::get_as_json<int, "/user/age">(json);
// age == 30
```

#### get_sv_json

パスにある生の JSON への `std::string_view` を返します。解析はしません。

```cpp
std::string json = R"({"data": {"values": [1, 2, 3]}})";

auto view = glz::get_sv_json<"/data/values">(json);
// view == "[1, 2, 3]"
```

#### write_at

バッファの中の特定のパスの JSON を置き換えます。

```cpp
std::string json = R"({"action": "pending", "count": 0})";

glz::write_at<"/action">(R"("complete")", json);     // 値は、生の JSON のまま渡す
glz::write_at<"/count">("42", json);
// json == {"action": "complete", "count": 42}
```

### JSON Patch との違い

構造体に対する操作は型の安全性がコンパイル時に効きます。キーの追加も削除もできません（構造体は固定です）。値の置き換えは `glz::set` でできます。move や copy、test の操作はなく複数の操作をまとめる処理は、自分でループを書きます。

JSON Patch（`glz::generic`）は型の検査が実行時です。キーを追加・削除でき値の置き換えも move・copy・test も使えます。複数の操作はアトミックなトランザクションにできます。

構造体の操作はスキーマがコンパイル時に分かっていて、最高の性能が要り型の安全性が大切で、構造が固定（動的なキーなし）のときに使います。JSON Patch（`glz::generic`）はスキーマが不明か動的なとき RFC 6902 に完全に従う必要があるとき、実行時にキーを足したり消したりするとき外部からのパッチを処理するときロールバックのあるアトミックな一括操作が要るときに使います。

### エラー処理

多くの操作は成功を表す `expected` か `bool` を返します。

```cpp
struct Data { int x; };
Data d{42};

// パスが存在しない
auto result = glz::get<int>(d, "/nonexistent");
if (!result) {
  // result.error().ec == glz::error_code::nonexistent_json_ptr
}

// 型が違う
auto wrong = glz::get<std::string>(d, "/x");
if (!wrong) {
  // wrong.error().ec == glz::error_code::get_wrong_type
}

// set は bool を返す
bool ok = glz::set(d, "/x", 100);   // true
bool fail = glz::set(d, "/y", 0);   // false（パスが存在しない）
```

## ゲームでの使いどころ

サーバーの仕様に合わせたキー名: C++ のメンバーは `snake_case` で書き、サーバーとのやり取りだけキャメルケースにしたいときは、`glz::camel_case` を継承します。キーを数個だけ変えたいなら `modify` です。メンバーを足しても自動で追従します。

古いセーブデータの互換: キーを改名したとき `modify` の別名で、古いキーも受け付けます。両方のキーが入力にあれば最後に現れた値が使われます。

読み込み時の検証: HP やレベルの範囲は `read_constraint` で、複数のフィールドの組み合わせは `self_constraint` で調べます。外から来るデータを読み込む所に置くと不正な値がゲームの状態に入りません。ただし、`self_constraint` は読んだあとに調べるので、違反が分かるまでの間、オブジェクトは不正な値を持っています。

列挙型を名前で保存: 武器やステータスの列挙型は、名前で保存すると人が読めます。列挙型の並びを変えても保存データが壊れません。magic_enum や enchantum で全部の列挙型をまとめて対応できます。

コマンドやイベントを variant で: 複数種類のコマンドは、`std::variant` に `tag` と `ids` を宣言して、`"type"` のキーで見分けます。未知の型を受けたいときは `ids` を短くして、最後の型を受け皿にします。

エディターのプロパティ画面: 構造体への JSON ポインター（`glz::get`・`glz::set`）で、実行時のパスから値を読み書きできます。

## よくあるミス

??? failure "メタデータを足したら、メンバーが出力されなくなった"
    原因: `glz::meta<T>::value` を書くと純粋なリフレクションがまるごと置き換わる。`value` に並べなかったメンバーは読み書きされない。
    対処: 一部のキーだけを変えたいなら `value` ではなく `modify` を使う。メンバーを足したときのために `value` を書くなら並びを見直す。

??? failure "modify に書いたのに、効かない"
    原因: `modify` は `glz::reflectable<T>` を満たす集成体にだけ効く。コンストラクターや private のメンバーを持つ型では使えない。
    対処: その型には `value` を書く。C++26 の P2996 が使えるなら非集成体も扱える。

??? failure "自作の from / to が使われない"
    原因: `glz::meta` のない型では、リフレクションの仕組みが自作の特殊化より優先されることがある。
    対処: クラスに `static constexpr auto glaze_reflect = false;` を足すかその型に `glz::meta` を書く。部分特殊化が曖昧になるなら `glz::meta` に `custom_read = true` を足す。

??? failure "コンストラクターのある型を入れ子にしたら、メンバーの数が合わない"
    原因: 外側の構造体のリフレクションが、内側の型のコンストラクターのせいで、メンバーを数え間違える。
    対処: 内側の型に `V2(glz::make_reflectable) {}` のようなコンストラクターを足す。

??? failure "variant を読む所がコンパイルエラーになる"
    原因: キーも型も同じ 2 つのオブジェクトの型が、タグなしの variant に並んでいる。または、`tag` だけを宣言した variant にオブジェクトでない型が入っている。
    対処: 前者は `tag` と `ids` を宣言するか型を 1 つにまとめる。後者は `content` も宣言して隣接タグにする。

??? failure "variant の読み込みで、期待と違う型が選ばれる"
    原因: 複数の型が当てはまると、フィールド数が最小の型が選ばれる。数値型が並ぶときは先に試す型が優先される。
    対処: 並びを見直す。型を区別したいならタグを使う。

??? failure "null のポインターに読み込めない"
    原因: 既定では null の生のポインターに Glaze はメモリを確保しない（`invalid_nullable_read`）。
    対処: ポインターを先に確保しておく。確保させるなら `allocate_raw_pointers = true` にして自分で `delete` する。

??? failure "数値を文字列にするラッパーが、BEVE でコンパイルエラーになる"
    原因: `quoted`・`raw_string`・`escape_bytes` などは JSON 用のラッパーで、ほかの形式は対応していないラッパーを拒否する。
    対処: そのメンバーを `skip` で除外するか形式ごとに型を分ける。

??? failure "read_constraint が働かない"
    原因: 入力にそのキーがない（省略されたメンバーは、制約が評価されない）。または、`skip_read_constraint` が有効になっている。
    対処: 必須にしたいなら `requires_key` や `error_on_missing_keys`（[Glaze：JSON の詳細](glaze-json.md#required)）を併用する。

## これだけ覚える

- 少しだけ変えるなら `modify`、全部を決めるなら `value`。`value` は並べなかったメンバーを消す。
- 全体のキー名の規則は `glz::camel_case` のような変換器か `rename_key` で変える。
- メンバー 1 つの読み書きを変えるのは、ラッパー。数値の文字列化は `quoted_num`、範囲の検証は `read_constraint`、自由な変換は `custom`。
- 自作の型の読み書きは `glz::from` と `glz::to` の特殊化。
- 列挙型は `glz::enumerate` か magic_enum などの `keys` と `value` で文字列にする。
- variant はキーで自動に決まる。同じ形が並ぶときは `tag` と `ids`、オブジェクトでない型を含むなら `content` も。
- 生のポインターの読み込みは確保済みなら読める。確保させるなら `allocate_raw_pointers` で解放は自分で。
- C++26 の P2996 は 128 個の上限をなくし、非集成体と継承を自動で扱う。

## 関連ページ

- [Glaze](glaze.md)
- [Glaze：JSON の詳細](glaze-json.md)
- [Glaze：ほかの形式](glaze-formats.md)
- [Glaze：RPC・HTTP・性能](glaze-network.md)
- [nlohmann/json](nlohmann-json.md)

## 参考資料

このページは Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>、v9.1.0 の時点）の次の文書を全部読んで書きました。

- `docs/reflection.md`、`docs/pure-reflection.md`、`docs/modify-reflection.md`
- `docs/rename-keys.md`
- `docs/wrappers.md`、`docs/custom-wrappers.md`、`docs/custom-serialization.md`
- `docs/enum-reflection.md`、`docs/variant-handling.md`、`docs/nullable-types.md`
- `docs/p2996-reflection.md`
- `docs/stl-support.md`、`docs/ordered-maps.md`、`docs/volatile-support.md`、`docs/ranges.md`、`docs/struct-json-pointer.md`

公式のドキュメントから参照されているが、読んでいないものはこのページでは解説していません。`docs/chrono.md`（`date_format`・`epoch_count`、時刻の書式）、`docs/security.md`（確保の上限と DoS 対策）、`docs/binary.md`（BEVE の variant）、`docs/json-patch.md`、`docs/json-pointer-syntax.md` の細部です。README の「Custom Read/Write」の節も読んでいません。

サンプルコードは公式の例を日本語のコメントつきで載せたものです。このサイトではコンパイルしていません。公式のテスト用の書き方（`expect`・`suite`・`"..."_test`）は、そのまま残しています。「筆者の補足」「筆者の推測」と書いた部分は、公式のドキュメントには書かれておらず筆者が加えた説明です。
