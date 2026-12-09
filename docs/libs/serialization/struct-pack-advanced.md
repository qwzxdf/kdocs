---
title: struct_pack 詳細（ストリーム・継承・型チェック・独自型・varint）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# struct_pack 詳細（ストリーム・継承・型チェック・独自型・varint）

<div class="page-badges" markdown>
<span class="ver ver-20">C++20〜</span>
`#include <ylt/struct_pack.hpp>`
</div>

struct_pack は構造体を `serialize` で書き `deserialize<T>` で読むだけで使えます。しかし、ゲームのセーブやネットワークで使い込むと疑問が出ます。巨大なデータをファイルへ直接ストリームで書きたい。基底クラスのポインターの配列を保存したい。違う型のデータを読み間違えたくない。バージョンが上がっても古いデータを読みたい。自分で作った型の書き方を決めたい。

このページは yalantinglibs の struct_pack の公式ドキュメント（`struct_pack_intro.md`）を読んで、本編のページ（[struct_pack](struct-pack.md)）に無い項目や詳しい規則をまとめたものです。コードはドキュメントの説明に沿って書いたもので、このサイトではコンパイルして確かめていません。公式ドキュメントに詳しく書かれていなかった項目（アラインメント、設定フラグの全一覧、サイズの上限、`detail` 名前空間、`deserialize_to_with_offset`、エラーコードの全一覧）は最後に挙げます。

!!! tip "ポイント"
    型の識別にはコンパイル時に計算した型のハッシュ（32 ビット）が使われます。新しいメンバーは `compatible<T, 版番号>` で足し、版番号は必ず増やします。継承は `STRUCT_PACK_DERIVED_DECL` などの専用のマクロで扱います。

!!! info "このページを読む前に"
    [struct_pack](struct-pack.md)（`serialize`・`deserialize`・`compatible` の基本）を先に読んでください。

## 書き出しと読み込みの形

ドキュメントが挙げる書き出しの形は 7 つです。`serialize(obj)` は `std::vector<char>` を返します。`serialize<Container>(obj)` は出力のコンテナー（`std::string` など）を選びます。`serialize_to(container, obj)` は既存のコンテナーに追記します。`serialize_to(ptr, size, obj)` は自分で用意したメモリに書きます。必要な大きさは `get_needed_size(obj)` で調べます。`serialize(a, b, ...)` は複数の値をタプルのように 1 つにまとめます。`serialize_to(ostream, obj)` はストリームに書きます。

読み込みは `deserialize<T>(buffer)`（結果は `has_value()` で確認）、`deserialize<T>(ptr, size)`（生のメモリ）、`deserialize_to(obj, buffer)`（既存のオブジェクトに読みエラーコードを返す。成功は偽）、`deserialize<T1, T2, ...>(buffer)`（複数の値）、`deserialize<T>(istream)`（ストリーム）があります。`get_field<T, 番号>(ptr, size)` は全部を読まず 1 つのフィールドだけを取り出します。大きなデータの一部の値だけが必要なときに速くなります。

対応する型は `std::vector`・`std::list`・`std::deque`・`std::map`・`std::multimap`・`std::set`・`std::multiset`・`std::unordered_map`・`std::unordered_multimap`・`std::array`・C の配列・`std::pair`・`std::optional`・`std::unique_ptr` です。`std::map` を継承した型も使えますが、ドキュメントは STL のコンテナーの継承をテスト用と位置づけています。`absl::flat_hash_map` も使えます。

## 型の定義の方法（YLT_REFL）

集成体は何も書かずに読み書きできます。集成体でない型（コンストラクターを持つ型）、フィールドの順番を変えたい型、基底クラスを持つ型、保存したくないフィールドを持つ型は `YLT_REFL` で、保存するメンバーを書きます。

クラスの**外**に同じ名前空間で `YLT_REFL(Type, field1, field2, ...)` と書く方法とクラスの**中**に同じ形で書く方法があります。後者は静的なリフレクション関数を登録するので、private のメンバーも保存できます。メンバーの代わりに参照を返す関数も指定できます。その場合、`const` 版と非 `const` 版の 2 つが必要です。

## 型のチェックとハッシュ

保存したデータには型のハッシュ（32 ビット）が含まれ読むときに照合されます。型が違うデータを読むとエラーになります。ハッシュはコンパイル時に計算され実行時には 32 ビットの比較だけです。同じ ID を持つ型はコンパイル時に拒否されます。

違う型どうしのハッシュが衝突する確率は、約 2 の 32 乗分の 1 です。デバッグビルドでは型の文字列全体も含めて、衝突を見つけます。衝突したら型に `constexpr static std::size_t struct_pack_id = N;` を足します。同じ名前空間に `constexpr std::size_t struct_pack_id(Type*)` という自由関数を書く方法もあります。ID は型の定義を変えても変わらなくなるので、**互換性を保ちたい型に先に付けておく**手もあります。

## 互換性（compatible）

新しいメンバーは `struct_pack::compatible<T, 版>` で包んで、構造体の末尾に足します。版の既定は 0 です。**版の番号は構造体を変えるたびに必ず増やします**（たとえば 20230101 のあとに 20230402）。増やさないと互換性の検査が省かれ変換が未定義動作になります。日付を番号にすると増やし忘れにくくなります。

```cpp
struct SaveData {
  int level = 0;
  std::string name;
  // v2 で足したメンバー。古いデータには無く、その場合は、空（std::nullopt）になる
  struct_pack::compatible<int, 20240101> gold;
  // v3 で足したメンバー。版は、必ず前より大きくする
  struct_pack::compatible<std::string, 20240601> title;
};
```

## 独自の型を読み書きする

自分で作った型（たとえば 2 次元の浮動小数点の配列）には、3 つの関数を定義します。`sp_get_needed_size` は書き出したときの大きさを返します。`sp_serialize_to(writer, obj)` は書き出します。`sp_deserialize_to(reader, obj)` は読み込みでエラーコードを返します。

省略できる関数もあります。`sp_set_type_name` は型のチェックに使う型名の文字列を決めます（既定は、型の名前そのもの）。`sp_deserialize_to_with_skip` は `get_field` などでその型を飛ばして読む必要があるときに定義します。ドキュメントの例は 2 次元の `float` の配列で、`struct_pack::write` と `read` の補助と読む前にバッファの長さを調べる `struct_pack::checkable_reader_t` を使っています。バッファが足りないと `errc::no_buffer_space` が返ります。

## 独自のストリーム

ファイルやネットワークに直接書くためのストリームを自分で作れます。書き込み側（`writer_t`）は `write(const char*, size_t)` を持ち bool に変換できる値を返します。例は `fwrite` を使う `FILE*` のラッパーです。読み込み側（`reader_t`）は `read(char*, size_t)`、`ignore(size_t)`、符号なしの位置を返す `tellg()` を持ちます。コピーなしで `string_view` を読みたいときは `read_view(size_t)` が `const char*` を返す `view_reader_t` を使います。`std::ostream`・`std::istream`・`std::stringstream` は最初から使えます。

## varint（可変長整数）

小さい値を短いバイト数で書くため、`struct_pack::var_int32_t`（符号つき。zigzag と varint）と `struct_pack::var_uint64_t`（符号なし）が使えます。型ごとにこの符号化を有効にするには次の定数を定義します。`USE_FAST_VARINT` は速い方の符号器を有効にします。

```cpp
struct Counters {
  struct_pack::var_uint64_t kills;  // 小さい値が多いので、可変長にする
  struct_pack::var_int32_t score;   // 負の値もありうる
  // この型の符号化の設定
  constexpr static auto struct_pack_config =
      struct_pack::ENCODING_WITH_VARINT | struct_pack::USE_FAST_VARINT;
};
```

## 継承したクラス

基底クラスのポインターの配列（`std::vector<std::unique_ptr<Base>>`）を保存するには、基底に純粋仮想関数 `get_struct_pack_id()` を持たせ派生クラスで上書きします。派生クラスごとに `YLT_REFL` を書きます。階層の宣言は `STRUCT_PACK_DERIVED_DECL(基底, 派生...)`、`get_struct_pack_id()` の実装は `STRUCT_PACK_DERIVED_IMPL(基底, 派生...)` のマクロで行います。保存は `std::vector<std::unique_ptr<Base>>` をそのまま渡します。読み込みで具体的なオブジェクトを基底のポインターで受けるには、`deserialize_derived_class<Base, 派生...>(buffer)` を使います。ゲームの敵やアイテムの種類を多態で持つデータに使えます。

## 速い理由と測定の条件

ドキュメントによると速い理由は 5 つです。型のハッシュがコンパイル時に計算され実行時は 32 ビット整数の比較だけで済むこと。レイアウトが C++ のオブジェクトに近いこと。連続したコンテナーが `memcpy` で処理されること。`string_view` でコピーなしの読み込みができること。使わない機能に実行時の負荷がかからないことです。

測定は 100 万回の書き出しと読み込みの平均で、オブジェクトは先に初期化し出力のメモリも先に確保しています。対象は `person`（`int64_t`・文字列・`int`・`double`）、`Monster`（入れ子の構造体・`vector`・文字列・列挙型・武器のリスト）、`rect`（`int32_t` が 4 つ）です。環境は Alibaba Clang 13 と Intel Xeon Platinum 8163（2.50 GHz）です。結果は画像だけでドキュメントには数字が書かれていません。protobuf と msgpack より速いという記述はあります。

## 解説していないこと

読めたドキュメントにはアラインメント、設定フラグの全一覧、サイズの上限、`struct_pack::detail`、`trivial_view`、`deserialize_to_with_offset`、`errc` の全一覧に関する詳しい節がありませんでした。型システムとレイアウトは別のページに分かれているとだけ書かれていて、そちらは読めていません。本編の `sp_config`・`trivial_view` の説明は別の資料に基づく可能性があるので、使うときはヘッダーで確かめてください。

## 注意点（よくあるミス）

??? failure "compatible の版を増やさずに古いデータが壊れる"
    構造体を変えるたびに `compatible` の版は、前より大きくします。増やさないと検査が省かれ読み込みが未定義動作になります。

??? failure "型を変えたのに、古いセーブが読めなくなった"
    型のハッシュが変わるので、型チェックでエラーになります。新しいメンバーを `compatible` で包んで末尾に足すと古いデータも読めます。

??? failure "継承した型の配列を保存しようとして、コンパイルが通らない"
    `get_struct_pack_id()` と `STRUCT_PACK_DERIVED_DECL` / `STRUCT_PACK_DERIVED_IMPL`、派生クラスごとの `YLT_REFL` が必要です。読み込みは `deserialize_derived_class` を使います。

## 関連ページ

- [struct_pack](struct-pack.md)
- [zpp_bits](zpp-bits.md)
- [yalantinglibs 公式ドキュメント](https://github.com/alibaba/yalantinglibs)
