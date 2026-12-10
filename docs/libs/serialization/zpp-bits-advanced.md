---
title: zpp_bits 詳細（RPC・Protobuf・ビルドの調整）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# zpp_bits 詳細（RPC・Protobuf・ビルドの調整）

<div class="page-badges" markdown>
<span class="ver ver-20">C++20〜</span>
`#include <zpp_bits.h>`
</div>

zpp_bits の基本は構造体を `out(x)` で書き `in(y)` で読むだけです。それで足りなくなる場面がゲームではすぐ来ます。敵のリストの要素数を 4 バイトではなく 1 バイトで済ませたい。パケットの種類を番号で見分けて、種類ごとに違う構造体を読みたい。サーバーの関数をリモートから番号で呼びたい。壊れたデータでメモリを食いつぶされたくない。

このページは zpp_bits の公式 README（github.com/eyalz800/zpp_bits）を読んで、本編のページ（[zpp_bits](zpp-bits.md)）に収まらない RPC・Protobuf などをまとめたものです。コードは README のサンプルの考え方に沿って書いたもので、このサイトではコンパイルして確かめていません。README に書かれていない挙動（ビットフィールド、`std::shared_ptr` の扱いなど）は推測で書かず「解説していない」ものとして最後に挙げます。

!!! tip "ポイント"
    RPC は `rpc<bind<関数, ID>...>` で呼べる関数を宣言し、クライアントとサーバーで要求と応答をやり取りします。Protobuf の形式は実験的で、README によると読み込みが 2 倍から 5 倍遅くなります。サイズの型・上限・variant の ID など、シリアライズ本体の項目は、本編に移しました。

!!! info "このページを読む前に"
    [zpp_bits](zpp-bits.md)（`in`・`out`・`data_in_out`・エラー処理の基本）を先に読んでください。

## 本編に移した項目

アーカイブの作り方とオプション・エラーの種類・集成体でない型と `members<N>`・明示的な `serialize` と `as_bytes`・サイズの型・variant と ID・バイト順とビュー・位置と上限・`optional_ptr`・リフレクションの道具・varint・リテラルとコンパイル時の `to_bytes` は、[zpp_bits の本編](zpp-bits.md#readme)に、まとめて移しました。重複を避けるため、このページには書きません。

このページに残すのは、RPC・Protobuf・ビルドの調整・解説していないこと・注意点です。`zpp::bits::apply(関数, in)` は、引数を読み込んで、そのまま関数を呼ぶ関数です。対象は、オーバーロードが 1 つだけで、テンプレートでない関数です。

## RPC（リモート関数呼び出し）

`rpc<bind<関数, ID>...>` で呼び出せる関数の一覧を宣言します。クライアントとサーバーは `client_server(in, out)` で組み立てるか別々に作ります。クライアントは `request<ID>(引数...)` でリクエストを書き `response<ID>()` で結果を読みます。サーバーは `serve()` でリクエストを処理します。

メンバー関数も使えますがサーバーにオブジェクトの参照を渡す必要がありすべて同じクラスのものに限ります。`bind_opaque` を使うと関数が自分でシリアライズと逆シリアライズを行えます。`request_body` と `serve(ID)` は ID を本体と別に送るときに使います。

ネットワークゲームのクライアントからサーバーへの「関数呼び出し」風の通信を、手で書くパケットの解釈なしで実現するのが、主な使い道です。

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
