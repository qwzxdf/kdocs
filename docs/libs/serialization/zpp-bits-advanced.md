---
title: zpp_bits 詳細（サイズ型・ID と variant・RPC・位置と上限・varint・Protobuf）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# zpp_bits 詳細（サイズ型・ID と variant・RPC・位置と上限・varint・Protobuf）

<div class="page-badges" markdown>
<span class="ver ver-20">C++20〜</span>
`#include <zpp_bits.h>`
</div>

zpp_bits の基本は構造体を `out(x)` で書き `in(y)` で読むだけです。それで足りなくなる場面がゲームではすぐ来ます。敵のリストの要素数を 4 バイトではなく 1 バイトで済ませたい。パケットの種類を番号で見分けて、種類ごとに違う構造体を読みたい。サーバーの関数をリモートから番号で呼びたい。壊れたデータでメモリを食いつぶされたくない。

このページは zpp_bits の公式 README（github.com/eyalz800/zpp_bits）を読んで、本編のページ（[zpp_bits](zpp-bits.md)）に無い項目をまとめたものです。コードは README のサンプルの考え方に沿って書いたもので、このサイトではコンパイルして確かめていません。README に書かれていない挙動（ビットフィールド、`std::shared_ptr` の扱いなど）は推測で書かず「解説していない」ものとして最後に挙げます。

!!! tip "ポイント"
    可変長の型の要素数は既定で 4 バイトです。`sized_t` や `size1b` で型ごと・アーカイブごとに変えられます。信用できないデータには `alloc_limit` と `nesting_limit` を付けます。エラーは戻り値で返り `.or_throw()` で例外にもできます。

!!! info "このページを読む前に"
    [zpp_bits](zpp-bits.md)（`in`・`out`・`data_in_out`・エラー処理の基本）を先に読んでください。

## 書き込み先と読み込み元

アーカイブは `data_in_out()`（`std::vector<std::byte>` を作って、入出力の対を返す）、`in_out(data)`、`data_in()`、`data_out()`、あるいは別々の `in` と `out` で作ります。対象は `std::vector`・`std::string`・C の配列・`std::array`・`std::span` で、要素の型は `std::byte`・`char`・`unsigned char` です。オプションは引数の後ろに順不同で並べます（エンディアン・サイズの型・`append`・上限など）。

## エラーの種類

結果は `std::errc` に暗黙に変換でき `failure(result)` で失敗かどうかを調べます。`.or_throw()` を付けると例外になります。`zpp::throwing` を `co_await` で使う書き方も README にあります。

README が挙げるエラーコードは、次のとおりです。`result_out_of_range` は読むデータが足りないときです。`no_buffer_space` は固定の大きさのバッファに入りきらないときです。`value_too_large` は値や入れ子の深さが上限を超えたときです。`message_size` はメッセージの大きさが合わないときです。`not_supported`・`bad_message`・`invalid_argument`・`protocol_error` もあります。

## 型を対応させる方法

集成体（aggregate）は何も書かずに自動で分解されます。集成体でない型（コンストラクターを持つ型など）は、メンバー数を教えます。クラスの中に `using serialize = zpp::bits::members<N>;` と書くか ADL で見つかる `serialize` 関数が `members<N>` を返すようにします。C++26 ではメンバー数が不要になります。

private のメンバーを持つなら `zpp::bits::access` を `friend` にします。もっと細かい制御が欲しいなら静的な `serialize(archive, self)` 関数を書いて、その中で `archive(...)` にメンバーを渡します。`archive.kind()` で入力か出力かを調べて分岐もできます。

```cpp
struct Player {
  Player(int hp, std::string name) : hp_(hp), name_(std::move(name)) {}  // 集成体ではない

  using serialize = zpp::bits::members<2>;   // 保存するメンバーの数を教える

  int hp_ = 0;            // 1 番目
  std::string name_;      // 2 番目
};
```

`ZPP_BITS_AUTODETECT_MEMBERS_MODE` による自動検出は最近の clang が対応しなくなったため、非推奨です。

## サイズの型を選ぶ

`std::vector`・`std::string`・`std::span` のような長さが可変の型は、要素数を先頭に付けて書きます。既定は 4 バイトです。長さが固定の型（配列・タプルなど）は、余計なものが付きません。

特定のメンバーだけ要素数の型を変えるなら `sized<型, 要素数の型>` / `sized_t<...>` を使うか別名の `vector1b` から `vector8b`、`native_vector`、`static_vector` などを使います。要素数を書かないなら `unsized` / `unsized_t` です（読む側が、数を知っているとき）。アーカイブ全体に適用するなら `size1b`・`size2b`・`size4b`・`size8b`・`size_native`・`no_size`・`size_varint` を `in` と `out` の引数として渡します。書くときと読むときで同じものにそろえてください。

```cpp
// 敵のリストは、255 体までと決めて、要素数を 1 バイトにする
auto [data, in, out] = zpp::bits::data_in_out();
// アーカイブごと size1b にしても、型ごとに vector1b にしてもよい
auto out1 = zpp::bits::out(data, zpp::bits::size1b{});
```

## バイト列とビュー

構造体の中のバイト列をコピーなしで読み書きするには、`as_bytes(self)`（明示的な `serialize` の中で使う）や `bytes(コンテナー)` を使います。`bytes()` は要素数を書きません。入力側では `std::span<const std::byte>` で元のバッファを指すビューとして読めます。**元のバッファが消えるとビューはぶら下がります**。README もこの点を警告しています。

エンディアンは `big`・`little`・`network`（ビッグエンディアンの別名）・`swapped`・`native`（既定）から選びます。ネットワークや別の CPU 間でデータを渡すなら両側で同じものにします。

## variant・ID・パケットの種類

`std::variant` は既定ではどの型が入っているかの番号を `std::byte` で書きます。番号の代わりに `zpp::bits::id<...>` で ID を決められます。ID は文字列リテラル、ハッシュしたリテラル（`_sha1`・`_sha256`）、ハッシュを切り詰めた整数（`_sha256_int` など）で作れます。通信のパケットの種類を名前から決まる ID で判別でき番号を手で管理する必要がありません。

`known_id` を使うと ID を通信の上に載せずコンパイル時（または、読み込み時の実行時）に分かっているものとして扱えます。同じ variant の ID は長さがそろっていないとコンパイルが通りません。

## リテラルと apply

README は `_s`・`_b`・`_sha1`・`_sha256`・`_sha1_int`・`_sha256_int`・`_decode_hex` のリテラルを挙げています。`zpp::bits::apply(関数, in)` は引数を読み込んで関数を呼びます。対象はオーバーロードが 1 つしかなく、テンプレートでない関数です。

## RPC（リモート関数呼び出し）

`rpc<bind<関数, ID>...>` で呼び出せる関数の一覧を宣言します。クライアントとサーバーは `client_server(in, out)` で組み立てるか別々に作ります。クライアントは `request<ID>(引数...)` でリクエストを書き `response<ID>()` で結果を読みます。サーバーは `serve()` でリクエストを処理します。

メンバー関数も使えますがサーバーにオブジェクトの参照を渡す必要がありすべて同じクラスのものに限ります。`bind_opaque` を使うと関数が自分でシリアライズと逆シリアライズを行えます。`request_body` と `serve(ID)` は ID を本体と別に送るときに使います。

ネットワークゲームのクライアントからサーバーへの「関数呼び出し」風の通信を、手で書くパケットの解釈なしで実現するのが、主な使い道です。

## 位置・上限・バッファの伸ばし方

`position()` は読み書きしたバイト数です。`reset()` でカーソルを戻し `position()` を直接書き換えることもできます。`append{}` は書き込み先の最後に追記します。

信用できない入力のために 2 つの上限があります。`alloc_limit<N>` は入力では 1 つのコンテナーの要素数に出力では伸びる量に上限をかけます。`nesting_limit<N>` は自己参照する型や入れ子になったメッセージの再帰の深さの上限で、超えると `value_too_large` です。既定では無効です。

バッファの扱いは `no_fit_size{}`（最後に大きさを詰めず `position()` で終わりを追う）、`enlarger<Mul, Div>` と `exact_enlarger{}`（バッファの伸ばし方）、`no_enlarge_overflow{}`（伸ばすときのオーバーフロー検査を外す）で調整します。

## ポインターと null

README によると生ポインターと所有しないポインターは、サポートされません。null ポインターも直接は書けません。代わりに `std::optional` か `zpp::bits::optional_ptr<T>`（所有する null になりうるポインター）を使います。`optional_ptr` は `std::optional<T>` と同じ形で書かれます（null は 0 バイト 1 つあるときは 1 のバイトに続けてオブジェクト）。

## リフレクションの道具

`number_of_members<T>()` はメンバー数を数えます。`visit_members(obj, f)` は各メンバーを `f` に渡します。`visit_members_types<T>(f)` はメンバーの型をテンプレート引数として渡します。型を自動で分解する仕組みを自分のコード（デバッグ表示やエディター用のメンバー一覧など）に使えます。

## varint（可変長整数）

`varint<型, 符号化>` は小さい値ほど短いバイト数で書く整数です。符号化は `normal` か `zig_zag` で負の数を含むなら zig-zag を選びます。別名の `vint32_t`・`vint64_t`・`vuint32_t`・`vuint64_t`・`vsint32_t`・`vsint64_t`・`vsize_t` が用意されています。値が小さいことが多い ID やカウンターに向きます。

## Protobuf（実験的）

README に Protobuf の形式で書き出す実験的な機能があります。`pb_protocol` か `protocol<pb{...}>` を使いフィールド番号は暗黙にも `pb_field<T, N>` で明示的にも付けられます。`pb_reserved` で番号を飛ばし `pb_map` で付け替えられます。繰り返しのフィールドは `std::vector` で表します。README はネイティブの形式より主に読み込みで、2 倍から 5 倍遅いと書いています。他の言語のツールと通信する必要があるときの手段で、普通のゲームの保存にはネイティブの形式で足ります。

## ビルドの調整とベンチマーク

`ZPP_BITS_INLINE_DECODE_VARINT=1` は varint の復号を完全にインライン化します。`ZPP_BITS_INLINE_MODE=0` は強制的なインライン化をやめコードサイズを減らします。再帰する型で always-inline に関するエラーが出るコンパイラーでは、明示的な `serialize` を書くと回避できます。

README のベンチマーク（fraillt/cpp_serializers_benchmark、GCC 11）では一般的なテストケースで、zpp_bits は書き込みが約 733 ms、読み込みが約 693 ms で、bitsery の約 1470 ms と約 1524 ms より速いと報告されています。これは作者の数字で独立した測定ではありません。

## 解説していないこと

README を確かめた範囲ではビットフィールド、pfr による継承クラスの扱い `zpp::bits::any`、`std::shared_ptr` の細かい挙動は書かれていませんでした。そのため、このページでは扱っていません。

## 注意点（よくあるミス）

??? failure "書くときと読むときで、サイズの型がそろっていない"
    `size1b` で書いたデータを既定の 4 バイトで読むと要素数がでたらめになります。多くの場合、巨大な確保か `result_out_of_range` になります。書く側と読む側で同じオプションを使います。

??? failure "span で読んだビューが、バッファの解放後にぶら下がる"
    `std::span<const std::byte>` や `string_view` で読んだ値は元のバッファを指します。ファイルのバッファを解放したあとで使うと未定義動作です。長く持つなら `std::vector` や `std::string` にコピーして読みます。

??? failure "壊れたパケットで、巨大なメモリの確保が起きる"
    ネットワークから来るデータには、`alloc_limit` を付けて再帰する型には `nesting_limit` も付けます。

## 関連ページ

- [zpp_bits](zpp-bits.md)
- [struct_pack](struct-pack.md)
- [cereal](cereal.md)
- [zpp_bits 公式リポジトリ](https://github.com/eyalz800/zpp_bits)
