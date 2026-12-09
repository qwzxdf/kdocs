---
title: cista 詳細（モード・ポインター・独自の読み書き・安全性・ハッシュコンテナー）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# cista 詳細（モード・ポインター・独自の読み書き・安全性・ハッシュコンテナー）

<div class="page-badges" markdown>
<span class="ver ver-17">C++17〜</span>
`#include <cista.h>`
</div>

cista はデータをメモリ上の形のまま書き出して、読むときはポインターを `reinterpret_cast` するだけという方式のライブラリです。この方式は速い反面、疑問も出ます。バージョンが変わったデータを読んだらどうなるのか。改ざんされたファイルを読んで、安全なのか。グラフ構造のようなお互いを指すポインターは保存できるのか。コンストラクターのある型はどうするのか。

このページは cista の README と公式 wiki（Serialization Reference、Security、Pointers、Custom (De-)Serialization Functions、Hash Containers、Data Structure Versioning）を読んで、本編のページ（[cista](cista.md)）に無い項目をまとめたものです。wiki のうち Equality Framework、Hashing Framework、Hash Map Benchmark、Installation and Usage は、読んでいません。コードは wiki の説明に沿って書いたもので、このサイトではコンパイルして確かめていません。

!!! tip "ポイント"
    書き込みと読み込みで、同じ `mode` を使います（特に `WITH_VERSION` と `WITH_INTEGRITY` は、データの開始位置を変えます）。信用できないデータには `DEEP_CHECK` を付けます。ポインターは `unique_ptr`・`indexed_vector`・`indexed` で指せる先を作ってから指します。

!!! info "このページを読む前に"
    [cista](cista.md)（offset モードと raw モード、`serialize`・`deserialize`・`mmap`）を先に読んでください。

## 名前空間とデータ構造

`cista::offset` と `cista::raw` のどちらにも `vector<T>`・`string`・`unique_ptr<T>`・`hash_map<K, V>`・`ptr<T>` があります。`std::` のものとはインターフェイスが完全には一致しません。`hash_map` は Google の Swiss Table に基づきます。`ptr<T>` は `raw` では `T*` そのもので、`offset` では `T*` のように使える専用の型 `offset_ptr<T>` です。

## モード（mode）

書き込みと読み込みは**同じモード**で行います。モードはビットフラグで `|` で組み合わせます。`constexpr` の変数に入れて両方の関数に渡すのが、wiki の勧める書き方です。

```cpp
constexpr auto const MODE = cista::mode::WITH_VERSION |    // 型のハッシュ（版）を先頭に付ける
                            cista::mode::WITH_INTEGRITY |  // データのハッシュ（チェックサム）も付ける
                            cista::mode::DEEP_CHECK;       // 読み込みで、深い安全検査をする
```

`NONE` は既定です。`UNCHECKED` は型の範囲検査を省きます（読み込みだけ）。`WITH_VERSION` は 8 バイトのデータ構造のバージョンを保存します。`WITH_INTEGRITY` はデータの 8 バイトのハッシュを保存します。`SERIALIZE_BIG_ENDIAN` はビッグエンディアンで書きます（既定は、リトルエンディアン）。`DEEP_CHECK` はより深い安全検査を行います（読み込みだけ）。`CAST` はバッファのポインターを直接キャストします。コンパイル時にバッファが書き換えられていないことエンディアン変換がないこと、offset ポインターだけであることが確認されます。

バージョンと整合性のデータは読み込みのときに存在すれば検証されます。`WITH_VERSION` や `WITH_INTEGRITY` はデータの開始位置を変えるので、書き込みと読み込みの間で足したり外したりできません。

## 書き込みと読み込みの関数

`std::vector<uint8_t> cista::serialize<モード>(T const&)` は新しいバッファを返します。`cista::serialize<モード>(対象, T const&)` は対象に書きます。対象は `cista::buf<Buf>`（`std::vector<uint8_t>` か `cista::mmap` を包む）と `cista::file` で、独自の対象には `write` 関数が必要です。

読み込みは `T* deserialize<T, モード>(コンテナー)`（`std::vector<uint8_t>` など）か `T* deserialize<T, モード>(char* 始まり, char* 終わり = nullptr)` です。壊れたデータでは `std::runtime_error` を投げます。`reinterpret_cast<T>(ptr)` は `deserialize<T, mode::CAST>` と同じ意味です。offset モードで環境のエンディアンが保存したデータと一致していれば、そのまま使えます。

`const` の入力も受け付けますが制限があります。raw ポインター（`cista::raw` のほとんどのコンテナー）への変換とエンディアン変換は、バッファを書き換える必要があるので、`const` では使えません。offset モードでエンディアン変換がなければ、書き換えが不要なので `const` でも動きます。

## ポインターの指し先を作る

`ptr<T>` が指せるのは null かシリアライズするバッファの中にある値です。指す先のオフセットがシリアライズの時点で分かっている必要があります。そのため、指される側は次の 3 つのどれかで作ります。

`cista::unique_ptr<T>` はすべてのインスタンスに索引が付くので、中の値を指せます。`cista::indexed_vector<T>` はすべての要素を参照でき `vector<unique_ptr<T>>` より効率的です。ただし、`resize` や `emplace_back` のような変更ではポインターの安定性が保たれません。`cista::indexed<T>` はメンバー変数を指せるようにします。`T` を継承しているので `T` として使えます。

```cpp
namespace data = cista::offset;

struct node;
struct edge {
  data::ptr<node> from_, to_;              // ノードへのポインター。どちらも、同じバッファ内を指す
};
struct node {
  uint32_t id_{0};
  data::vector<data::ptr<edge>> edges_;     // このノードから出る辺
  cista::indexed<data::string> name_;       // 名前。他から指せるように indexed にする
};
struct graph {
  data::indexed_vector<node> nodes_;        // ノードの実体。すべて指せる
  data::indexed_vector<edge> edges_;        // 辺の実体
  data::vector<data::ptr<data::string>> node_names_;  // 名前を指す
};
```

wiki はこの例でお互いを指すグラフ構造を保存できることを示しています。ただし、循環の扱いや所有権の細かい規則は wiki のこのページに書かれていません。

## 独自の読み書きと cista_members

標準レイアウトでポリモーフィズムを持たない集成体は、何も書かずに扱えます。コンストラクターを持つ型、他人の構造体、RAII でメモリを管理する型は `cista_members` か独自の `serialize` と `deserialize` が必要です。

`cista_members` は継承やコンストラクターのある型で、ロジックがメンバーを `serialize` や `deserialize` に渡すだけのとき使います。保存するメンバーへの参照のタプルを返します。親クラスのメンバーは並べるか親の `cista_members` をキャストして再利用します。独自の `serialize` や `deserialize` もあれば、そちらが優先されます。

```cpp
struct Enemy : Base {
  Enemy(int hp) : hp_(hp) {}      // 引数つきのコンストラクター
  int hp_;
  // 保存するメンバーを、参照のタプルで返す。親のメンバーも入れる
  auto cista_members() { return std::tie(base_member_, hp_); }
  int base_member_ = 0;
};
```

独自の `serialize` は書き込みのコンテキスト（アライメント付きで追記する `write` と、位置を指定して上書きする `write`）、元のオブジェクトへのポインター、オブジェクトがコピーされたオフセットを受け取ります。ポインターをオフセットに付け替える処理を `offsetof` で書けます。**独自の処理を書いたらすべてのメンバーに自分で `serialize` を呼ぶ必要があります**。wiki はメンバーを足したときに更新を忘れないよう注意しています。

独自の読み込みは 2 通りです。`DEEP_CHECK`（信用できないデータに必要）を使うなら 3 つの関数に分けます。`convert_endian_and_ptr` はスカラーのエンディアンを戻し、raw モードでは保存されたオフセットを絶対ポインターに変換します。`check_state` は復元したメンバーを検証します。`recurse` はコンテナーをさらに読み込みに渡します。`DEEP_CHECK` が不要なら 1 つの `deserialize` 関数にまとめます。`is_mode_enabled(Ctx::MODE, mode::UNCHECKED)` で境界の検査を外せます。コンテキストには `deserialize_ptr`・`check_ptr`・`check_bool`・`require`・`convert_endian` があります。

## 安全性（信用できないデータを読む）

cista は信用できないデータを読めるように設計されていて、LLVM の LibFuzzer で、複数のデータ構造をファジングしています（CI では、コミットごとに短いテストが走ります）。wiki は読み方を 3 段階に分けています。

1. **検査なし。** offset モードで、`reinterpret_cast<T>(ptr)` を使うだけです。信用できるデータだけに使います。
2. **簡単な検査。** `cista::deserialize<T>(buf)` がメモリの階層を検証します。ポインターは null か十分なバイトのある有効な位置を指す必要がありスカラーはバッファに収まる必要があります。循環した構造は深くは調べないので、ポインターが無効なデータに行きつく可能性があります。
3. **深い検査。** `cista::deserialize<T, cista::mode::DEEP_CHECK>(buf)` は循環した構造（グラフなど）も含めて、ぶら下がりポインターから守ります。

信用できるデータでメモリの破損だけを検出したいときは、`cista::deserialize<T, cista::mode::UNCHECKED | cista::mode::WITH_INTEGRITY>`（必要なら `WITH_VERSION`）を使います。境界の検査を省き（cista が書いたデータでは省けます）、チェックサムで変更を検出します。

wiki の重要な注意があります。**シリアライズされたデータを書き換えると、予想外の壊れ方をします**。信用できない入力からのデータを書き換えて使うのは危険です。書き換えずに読むだけなら安全とされています。

## バージョン管理（WITH_VERSION）

`WITH_VERSION` はデータ構造の型ハッシュを計算して、保存します。読み込みで期待した構造と一致するかを検査できます。構造のレイアウトが互換でなくなると、変わります。

```cpp
struct s1 { int i; int j; int k; };
struct s2 { int i; int j; };

constexpr auto const MODE = cista::mode::WITH_VERSION;
s1 obj{1, 2};
auto serialized = cista::serialize<MODE>(obj);
// s1 で書いたデータを s2 で読もうとすると、例外になる。
// 版がなければ、sizeof(s2) <= sizeof(s1) なので、大きさの検査を通ってしまう
auto const deserialized = cista::deserialize<s2, MODE>(serialized);
```

64 ビットの版の値はデータの前に置かれます。そのため、書き込みと読み込みでモードが違うとデータの開始位置が狂います。

ハッシュは実行時に型を再帰的にたどって計算します。構造体はフィールドごと（`cista::for_each_field`）に `vector<T>` のようなコンテナーは、要素の型 `T` でたどります。それぞれの型名をハッシュして、途中のハッシュに混ぜます。グラフのように循環する型はすでに訪れた型を `std::map<hash_t, unsigned>` で記録して、2 回目以降は見つけた順の番号だけを混ぜます。

Cista 0.5 以降は `raw::ptr<T>` も保存形式では相対オフセットなので、`offset::ptr<T>` と互換です。同じ型ハッシュになるため `cista::raw` と `cista::offset` を切り替えても、保存したデータを作り直す必要がありません。

コンストラクターや継承を持つ型には独自の型ハッシュが必要です。`cista_members` を使うか `hash_t type_hash(my_type const& el, hash_t h, std::map<hash_t, unsigned>& done)` を実装します。補助関数には `hash_combine(h, 値)`、`hash(文字列, h)`、`type2str_hash<T>()` があります。

制限があります。レイアウトを変えない変更は検出できません（同じ型の隣り合うメンバーの名前を入れ替える、など）。ハッシュを実行時に再帰的に計算するので、コストがあります。版が一致しても信用できないデータを読んでよいことにはなりません。

## ハッシュコンテナー

cista の `hash_map` と `hash_set` はシリアライズできる独自の実装です。アプリケーションの中でも使えるように設計されています。Swiss Table と同じ方式なので、ポインターとイテレーターの安定性は保証されません。Abseil が 16 バイトのグループ（SSE による検索）を使うのに対し、cista は 8 バイトのグループで、性能の差は小さいと wiki に書かれています。サニタイザーの補助とアロケーターには、対応していません。インターフェイスは `std::unordered_map<K, V>` に似ていますが、完全ではありません。

検証は実際の利用と Clang の LibFuzzer で行われています。ファジングではランダムな挿入と削除をして、中身を `std::unordered_map` と比べています。`cista::hashing` の `is_hash_equivalent` と可変な型の `cista::equal_to<T>::operator()` を使うと別の文字列系の型をキーにした `cista::hash_map` に対して、`std::string_view` で `find()` できます。検索のたびにコピーを作らずに済みます。

## 解説していないこと

README と wiki のうち Hashing Framework、Equality Framework、Hash Map Benchmark、Installation and Usage のページは、読んでいません。README にも `optional`・`variant`・`tuple`・`bitset`・`array` の個別の説明や JSON のサポート、`to_tuple` の説明はありませんでした。

## 注意点（よくあるミス）

??? failure "書き込みと読み込みでモードが違って、データがずれる"
    `WITH_VERSION` と `WITH_INTEGRITY` はデータの開始位置を変えます。片方にだけ付けると読み込みはでたらめな位置から始まります。`constexpr` の変数にモードを入れて両方に渡します。

??? failure "インターネットから来たデータを reinterpret_cast で読む"
    検査が一切ありません。外から来るデータには `deserialize<T, DEEP_CHECK>` を使い読んだ後に書き換えないでください。

??? failure "indexed_vector に要素を追加したら、ポインターが無効になった"
    `resize` や `emplace_back` はポインターの安定性を保ちません。ポインターを張る前に要素を全部入れておきます。

## 関連ページ

- [cista](cista.md)
- [zpp_bits](zpp-bits.md)
- [cista 公式 wiki](https://github.com/felixguendling/cista/wiki)
