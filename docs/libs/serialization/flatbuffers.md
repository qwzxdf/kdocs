---
title: FlatBuffers（バイナリ・ゼロコピー・スキーマ進化）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# FlatBuffers（バイナリ・ゼロコピー・スキーマ進化）

<div class="page-badges" markdown>
<span class="rank rank-often">よく使う</span>
<span class="perf perf-4">◎ 速い</span>
<span class="ver ver-11">C++11〜</span>
`#include "flatbuffers/flatbuffers.h"`
</div>

ステージのデータやキャラクターの設定をファイルから読み込む場面を考えます。JSON ならまず文字列をパースして、木構造のオブジェクトをヒープに作りそこから自分の構造体へ値を写し替えます。ロード画面が長いのはたいていこの「作って写して、捨てる」の部分です。バイナリ形式にしても普通のシリアライザは同じ作業をします。バイト列を読んで `std::string` や `std::vector` を作り直しているからです。

**FlatBuffers**（フラットバッファーズ）は、この作業そのものをなくすライブラリです。もともと Google がゲーム開発のために作りました。保存するときにポインターのかわりにオフセット（バッファの中の位置）で結ばれた構造をバイト列に書き出します。読むときはバイト列の先頭をそのまま「ルートのオブジェクト」として見るだけです。パースもコピーもメモリ確保もありません。バッファをファイルからメモリマップで開けば、100 MB のデータでも触った部分だけが読み込まれます。

その一方でデータの形はスキーマ（`.fbs` ファイル）で決めます。スキーマからコードを自動生成するので、型の安全なアクセサー（`monster->hp()` のような読み出し関数）が使えます。フィールドを後ろに足しても古いデータを新しいコードで読めて、新しいデータを古いコードで読めます。セーブデータやアセットのようにゲームの更新を何度も越えて残るデータには、この性質が効きます。

このページは FlatBuffers の公式ドキュメント（Overview、Building、Quick Start、Tutorial、White Paper、Benchmarks）と C++ のヘッダーとサンプルを読んで、導入から読み書きまでの流れをまとめたものです。細かい話題は次の詳細ページに分けています。

!!! tip "ポイント"
    - **読み込みにパースがない。** バッファの先頭を `GetMonster(buf)` で「ルートのテーブル」として見るだけで、データは 1 バイトもコピーされない。
    - **データの形はスキーマ（`.fbs`）で決める。** `flatc` というコンパイラーが、C++ のヘッダーを生成する。
    - **書くときは葉から根へ。** 文字列・ベクター・子のテーブルを先に作って、そのオフセットを親に渡す。最後に `Finish` でルートを決める。
    - **読み出したポインターはバッファの中を指す。** バッファを先に解放すると使えない。
    - **外から来たデータは `Verifier` で検査してから読む。** 生成コードのアクセサーはオフセットを検査しない。
    - **フィールドは後ろに足す。** 途中への挿入、削除、デフォルト値の変更はしない（詳しくは[スキーマの進化](flatbuffers-evolution.md)）。

!!! info "このページを読む前に"
    [シリアライズの概要](../../engine/serialization/index.md)で、保存・読み込みの全体像を先に読んでください。メモリ上の形をそのまま使う考え方は[ポインタ](../../basics/pointer.md)と[キャッシュ効率](../../basics/cache.md)を読むと分かりやすくなります。同じゼロコピーの [cista](cista.md) と比べると、スキーマを使う利点が見えてきます。

## このページと詳細ページの構成

FlatBuffers は項目が多いライブラリです。公式ドキュメントの全体を次の 6 ページに分けて日本語にまとめています。

- このページ（本編）: 動機、導入、チュートリアル、よくあるミス
- [スキーマ言語（`.fbs`）](flatbuffers-schema.md): テーブル、構造体、型、列挙、共用体、属性、JSON の書き方、文法
- [`flatc` と生成コード](flatbuffers-flatc.md): コンパイラーの全オプション、ビルド方法、`--conform`、`--annotate`、`.bfbs`
- [C++ ガイド](flatbuffers-cpp.md): Builder、アクセサー、変更、Verifier、ソート済みベクター、JSON の読み込みスレッド、gRPC
- [Object API とリフレクション](flatbuffers-object-api.md): `MonsterT`、`native_type`、バイナリスキーマのリフレクション、Mini Reflection
- [スキーマの進化とバイナリ形式](flatbuffers-evolution.md): 互換性の規則、vtable とオフセット、バイト単位の例
- [FlexBuffers](flexbuffers.md): スキーマなしで使う FlatBuffers の仲間の形式

## 全体の流れ

FlatBuffers を使う作業は、5 つの段階に分かれます。スキーマを書く。`flatc` でコードを生成する。生成コードとランタイム（`flatbuffers.h`）をプロジェクトに入れる。データを書き出す。データを読む。

<svg class="fig flow" viewBox="0 0 660 250" role="img" aria-label="FlatBuffers の作業の流れ：スキーマ、flatc、生成ヘッダー、書き込み、バイト列、読み込み">
<defs><marker id="fbflow1" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">FlatBuffers の作業の流れ</text>
<rect x="14" y="50" width="120" height="44" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="74" y="72" text-anchor="middle" dominant-baseline="central" style="font-weight:600">monster.fbs</text>
<line x1="134" y1="72" x2="188" y2="72" stroke="currentColor" stroke-width="2" marker-end="url(#fbflow1)"/>
<rect x="190" y="50" width="100" height="44" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="240" y="72" text-anchor="middle" dominant-baseline="central" style="font-weight:600">flatc</text>
<line x1="290" y1="72" x2="344" y2="72" stroke="currentColor" stroke-width="2" marker-end="url(#fbflow1)"/>
<rect x="346" y="50" width="200" height="44" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="446" y="72" text-anchor="middle" dominant-baseline="central" style="font-weight:600">monster_generated.h</text>
<text x="446" y="116" text-anchor="middle" style="font-size:12px">型・Create 関数・アクセサー・Verify</text>
<line x1="446" y1="96" x2="446" y2="142" stroke="currentColor" stroke-width="2" marker-end="url(#fbflow1)"/>
<rect x="346" y="146" width="200" height="44" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="446" y="168" text-anchor="middle" dominant-baseline="central" style="font-weight:600">FlatBufferBuilder で書く</text>
<line x1="344" y1="168" x2="290" y2="168" stroke="currentColor" stroke-width="2" marker-end="url(#fbflow1)"/>
<rect x="190" y="146" width="100" height="44" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="240" y="168" text-anchor="middle" dominant-baseline="central" style="font-weight:600">バイト列</text>
<text x="240" y="208" text-anchor="middle" style="font-size:12px">ファイル・通信・mmap</text>
<line x1="188" y1="168" x2="134" y2="168" stroke="currentColor" stroke-width="2" marker-end="url(#fbflow1)"/>
<rect x="14" y="146" width="120" height="44" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="74" y="168" text-anchor="middle" dominant-baseline="central" style="font-weight:600">GetMonster()</text>
<text x="74" y="208" text-anchor="middle" style="font-size:12px">コピーなしで読む</text>
</svg>

`flatc` はビルドのときに 1 度だけ動かします。ゲームの実行時には要りません。実行時に必要なのは `flatbuffers.h` を中心としたヘッダーだけのランタイムです。公式ドキュメントも C++ では「ランタイムは 1 つのヘッダー（`include/flatbuffers/flatbuffers.h`）で、コンパイルするものは普通ない」と書いています。

## 読むときに何が起きるか

「パースなしで読める」の中身を先に確かめておきます。後のチュートリアルで出てくる `monster->hp()` は、次のことだけをします。

1. バッファの先頭にある 4 バイトの数（ルートまでの距離）を読みルートのテーブルの位置を求める
2. そのテーブルの先頭にある数から、vtable（フィールドの位置表）の位置を求める
3. vtable の中から `hp` の欄を探す。欄が 0 か表の外ならフィールドは書かれていないので、スキーマのデフォルト値を返す
4. 欄が示す位置から `int16_t` を 1 つ読む

すべてが「いまの位置からの距離」で結ばれているので、バッファがメモリのどこに置かれても動きます。ファイルをそのままメモリマップしても、ネットワークから受け取ったバイト列を受信バッファのまま読んでも同じです。この表の仕組みは[スキーマの進化とバイナリ形式](flatbuffers-evolution.md)で、バイト単位に追います。

<svg class="fig flow" viewBox="0 0 640 230" role="img" aria-label="読み出しの経路：ルートのオフセット、テーブル、vtable、フィールド">
<defs><marker id="fbflow2" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs>
<text x="14" y="22" class="fig-title">monster-&gt;hp() が値にたどり着くまで</text>
<rect x="14" y="60" width="110" height="40" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="69" y="80" text-anchor="middle" dominant-baseline="central" style="font-weight:600">先頭の 4 バイト</text>
<line x1="124" y1="80" x2="248" y2="130" stroke="currentColor" stroke-width="2" marker-end="url(#fbflow2)"/>
<text x="168" y="92" text-anchor="middle" style="font-size:12px">ルートへの距離</text>
<rect x="250" y="110" width="160" height="80" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/>
<text x="330" y="128" text-anchor="middle" style="font-weight:600">ルートのテーブル</text>
<text x="330" y="150" text-anchor="middle" style="font-size:12px">先頭: vtable への距離</text>
<text x="330" y="172" text-anchor="middle" style="font-size:12px">続き: 書かれたフィールド</text>
<line x1="410" y1="130" x2="484" y2="70" stroke="currentColor" stroke-width="2" marker-end="url(#fbflow2)"/>
<text x="470" y="108" text-anchor="middle" style="font-size:12px">vtable へ</text>
<rect x="486" y="44" width="140" height="50" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/>
<text x="556" y="62" text-anchor="middle" style="font-weight:600">vtable</text>
<text x="556" y="82" text-anchor="middle" style="font-size:12px">hp の欄: 20（0 なら未記録）</text>
<line x1="486" y1="84" x2="412" y2="170" stroke="currentColor" stroke-width="2" marker-end="url(#fbflow2)" stroke-dasharray="5 4"/>
<text x="500" y="150" text-anchor="middle" style="font-size:12px">欄の値だけ進む</text>
</svg>

## 他の形式との比較

公式ドキュメントは FlatBuffers を Protocol Buffers と JSON に並べて説明しています。Protocol Buffers とは、見た目（スキーマを書いてコードを生成する）が似ています。違いは読む前にパースして別の表現に直す段階が要るかどうかです。その段階はたいてい個々のオブジェクトごとのメモリ確保を伴います。公式は「生成されるコードの量も桁が 1 つ違う」と書いています。JSON は人が読みやすく動的型付けの言語では便利です。ただし静的型付けの言語では実行時の効率が落ちる上に動的な型の仕組みのせいで、アクセスのコードがかえって増えると書かれています。

公式のベンチマークのページには数字があります。測ったのは Windows 7 の 64 ビット環境で、約 10 個のオブジェクト（配列 1 つ文字列 4 ついろいろなサイズの整数・浮動小数）を、ゲームのシーンデータの代表として使っています。古い測定なので絶対値より桁の違いを見るものです。

| 項目 | FlatBuffers（バイナリ） | Protocol Buffers LITE | RapidJSON | FlatBuffers（JSON） |
| --- | --- | --- | --- | --- |
| 読み込み＋走査＋解放（100 万回、秒） | 0.08 | 302 | 583 | 105 |
| 書き込み（100 万回、秒） | 3.2 | 185 | 650 | 169 |
| ワイヤーサイズ（通常 / zlib、バイト） | 344 / 220 | 228 / 174 | 1475 / 322 | 1029 / 298 |
| 読み込み後に使うメモリ（バイト / ブロック） | 0 / 0 | 760 / 20 | 65689 / 4 | 328 / 1 |
| 生成コードの大きさ（KB） | 4 | 61 | 0 | 4 |

この表で見るべき点は 3 つあります。1 つ目は読み込み＋走査が 0.08 秒に対して、Protocol Buffers が 302 秒、RapidJSON が 583 秒で、桁が 3 つ以上違うことです。内訳の表を見ると FlatBuffers の「パース」は 0 秒で、走査の 0.08 秒がすべてです。2 つ目は書き込みが読み込みよりずっと遅いことです。書き込みはサイズが 344 バイトでも 3.2 秒かかる（100 万回の合計）ので、FlatBuffers は「何度も読むデータ」のための形式だと分かります。3 つ目はサイズです。バイナリ同士では FlatBuffers の方が大きいです。その差は zlib で圧縮すると小さくなります（220 と 174）。サイズだけが目的なら Protocol Buffers の方が有利な場面もあります。

公式はほかにも Cap'n Proto、MessagePack、Thrift、YAML、C# の組み込みシリアライズ、Project Anarchy のシリアライズを比べた対象として挙げています。ただし、これらは測っていません。ベンチマークのコードは `benchmarks/` ディレクトリー（git の `benchmarks` ブランチ）にあります。

## 導入

### Visual Studio で導入する（最初に読む）

Visual Studio を使っているならここから読みます。ライブラリを入れる基本の手順は [Visual Studio：外部ライブラリの入れ方](../../vs/libraries.md) にまとめています。FlatBuffers はヘッダーに加えて、スキーマからコードを作るコンパイラー `flatc.exe` が要ります。そのため、「ライブラリを入れる」と「`flatc` を動かす」の 2 つを準備します。

=== "vcpkg"

    1. 初回だけ Developer PowerShell で `vcpkg integrate install` を実行する（[準備](../../vs/libraries.md#vcpkg)）
    2. ライブラリを入れる

        ```powershell
        vcpkg install flatbuffers:x64-windows
        ```

        （マニフェスト モードなら `vcpkg.json` の `dependencies` に `"flatbuffers"` を足す）
    3. プロジェクトには何も設定せずに `#include "flatbuffers/flatbuffers.h"` と書けば使える
    4. `flatc.exe` は vcpkg が入れ先の `tools` フォルダーにコピーする。通常は `<vcpkg のルート>\installed\x64-windows\tools\flatbuffers\flatc.exe` にある（見つからないときは、`installed` の下を `flatc.exe` で検索する）

=== "ファイルを置く"

    1. [リリースページ](https://github.com/google/flatbuffers/releases) から、Windows 用の `flatc` の zip（バイナリ）とソースの zip をダウンロードする
    2. ソースの `include` フォルダーを `third_party/flatbuffers/include` に置く。`flatc.exe` は `tools/flatc.exe` に置く
    3. プロジェクトのプロパティを開き（[画面つきの手順](../../vs/include-dirs.md#additional)）、構成を すべての構成、プラットフォームを x64 にする
    4. C/C++ → 全般 → 追加のインクルード ディレクトリ に、`$(SolutionDir)third_party\flatbuffers\include` を追加する

公式のリリースページにはビルド済みのバイナリが置かれています。リリースは SLSA3 の署名つきで、検証の手順がビルドのページに書かれています（[`flatc` と生成コード](flatbuffers-flatc.md)で触れます）。

!!! note "vcpkg の中身（ポートのファイルを読んだ範囲）"
    vcpkg の flatbuffers ポート（執筆時の版は 25.12.19）は、静的ライブラリだけを作る設定です。`flatc` は Release の構成だけでビルドされ `tools` にコピーされます（Debug 用のビルドでは作りません）。ここまではポートの `portfile.cmake` を読んで確かめました。手元の Visual Studio での動作は、確かめていません。

### スキーマからビルドのたびにヘッダーを作る

スキーマ（`.fbs`）を直したらヘッダーを作り直す必要があります。Visual Studio ではビルド前のイベントに `flatc` を書いておくのが簡単です。

1. プロジェクトのプロパティを開き構成を すべての構成、プラットフォームを x64 にする
2. ビルド イベント → ビルド前イベント → コマンド ライン に次の 1 行を書く

```text
"$(SolutionDir)tools\flatc.exe" --cpp -o "$(ProjectDir)generated" "$(ProjectDir)schema\monster.fbs"
```

`--cpp` は C++ のコードを作る指定です。`-o` は出力先のフォルダーです。出力先の `generated` を追加のインクルード ディレクトリにも加えておくと `#include "monster_generated.h"` が通ります。生成されたヘッダーはバージョン管理に入れる流儀と入れずに毎回作る流儀があります。このページでは毎回作る方を前提にします。生成ヘッダーの先頭には `flatbuffers.h` のバージョンが一致しているかを調べる `static_assert` が入ります（後で見ます）。`flatc` とライブラリのバージョンがずれると、ここでビルドが止まります。

### そのほかの方法（CMake など）

公式のビルドの手順は CMake が中心です。`flatc` を自分でビルドするときは次の 2 行で足ります。Windows では `-G "Visual Studio 17 2022"` のようにジェネレーターを選びます。

```sh
cmake -G "Unix Makefiles" -DCMAKE_BUILD_TYPE=Release
make -j
```

自分のプロジェクトが CMake を使っているなら FlatBuffers のソースを `add_subdirectory` で取り込むのが、公式のおすすめです。コンパイラーの設定がそろうので、Debug と Release の混在によるエラーを避けられます。

```cmake
# FlatBuffers をビルドに直接取り込む（flatbuffers のターゲットができる）
add_subdirectory(${FLATBUFFERS_SRC_DIR}
                 ${CMAKE_CURRENT_BINARY_DIR}/flatbuffers-build
                 EXCLUDE_FROM_ALL)

# 自分のターゲットにリンクする（インクルードパスも自動で付く）
target_link_libraries(own_project_target PRIVATE flatbuffers)
```

Conan（`conan install --requires="flatbuffers/[*]" --build=missing`）や Bazel のビルド方法もあります。これらの詳しい手順は[`flatc` と生成コード](flatbuffers-flatc.md)にまとめました。

## スキーマを書く

チュートリアルで使うのは公式サンプルの `monster.fbs` です。ゲームの敵キャラクター（モンスター）を表します。

```c title="monster.fbs"
// モンスターのスキーマ（公式サンプルの monster.fbs）

namespace MyGame.Sample;                      // 生成する C++ の名前空間

enum Color:byte { Red = 0, Green, Blue = 2 }  // 8 ビットの列挙。Green は 1

union Equipment { Weapon }                    // 装備。Weapon 型だけを持つ共用体

struct Vec3 {                                 // 位置。構造体は固定サイズで、後から変えられない
  x:float;
  y:float;
  z:float;
}

table Monster {                               // テーブルは、フィールドの追加・廃止ができる
  pos:Vec3;                                   // 構造体は、テーブルの中に直接置かれる
  mana:short = 150;                           // デフォルト値つき。150 のときは書き込まれない
  hp:short = 100;
  name:string;                                // 文字列は、別の場所に置かれて参照される
  friendly:bool = false (deprecated);         // 廃止したフィールド（アクセサーは作られない）
  inventory:[ubyte];                          // バイトのベクター
  color:Color = Blue;
  weapons:[Weapon];                           // テーブルのベクター
  equipped:Equipment;                         // 共用体（型の欄と値の欄の 2 つが作られる）
  path:[Vec3];                                // 構造体のベクター
}

table Weapon {
  name:string;
  damage:short;
}

root_type Monster;                            // バッファの入口になるテーブル
```

最初に覚えるのは**テーブル**と**構造体**の違いです。テーブルはフィールドを省略でき後から足せます。そのかわり読むときに vtable をたどる一手間がかかります。構造体は全部のフィールドを必ず持ち後から変えられません。そのかわり親の中に直接置かれて、速くて小さいです。座標のように「絶対に変わらない小さな塊」だけを構造体にして、それ以外はテーブルにします。

もう 1 つ覚えるのはデフォルト値の扱いです。`mana:short = 150;` のフィールドに 150 を書き込もうとしても、バッファには何も入りません。読むときにフィールドが無ければ 150 を返すからです。データが小さくなる良い仕組みですが、後でデフォルト値を変えると古いデータの読み出し結果が変わってしまいます。この落とし穴は[スキーマの進化とバイナリ形式](flatbuffers-evolution.md)で説明します。

スキーマの全構文は[スキーマ言語（`.fbs`）](flatbuffers-schema.md)で 1 つずつ見ます。

## コードを生成する

```sh
flatc --cpp monster.fbs
```

これで `monster_generated.h` ができます。`-o` で出力先を `-I` で `include` の探し先を変えられます（全オプションは [`flatc` と生成コード](flatbuffers-flatc.md)）。生成されたヘッダーには次のものが入っています。

- `Color`、`Equipment` の列挙と `EnumNameColor` のような名前の変換関数
- `Vec3`（構造体）、`Monster`、`Weapon`（テーブル）。テーブルのクラスには読むためのアクセサー（`hp()` など）がある
- `MonsterBuilder` と `CreateMonster`、`CreateMonsterDirect`（書くための関数）
- `GetMonster`（ルートを取り出す）、`VerifyMonsterBuffer`（検査）、`FinishMonsterBuffer`（ルートの確定）

生成ヘッダーの先頭には使った `flatc` のバージョンを `static_assert` で確かめる記述があります。これは公式サンプルの `monster_generated.h` で確かめました。

```cpp
// ヘッダーを作った flatc と、読み込んだ flatbuffers.h の版がずれていたら、ここで止まる
static_assert(FLATBUFFERS_VERSION_MAJOR == 25 &&
              FLATBUFFERS_VERSION_MINOR == 12 &&
              FLATBUFFERS_VERSION_REVISION == 19,
             "Non-compatible flatbuffers version included");
```

## データを書く

以下のコードは公式のチュートリアルと `samples/sample_binary.cpp` に沿って、このサイトで書き直したものです。生成ヘッダーの名前（`CreateWeapon` など）はサンプルの `monster_generated.h` と照らして確かめました。コンパイルはしていません。

```cpp
#include <cstdint>
#include <vector>

#include "flatbuffers/flatbuffers.h"
#include "monster_generated.h"       // flatc が作ったヘッダー

using namespace MyGame::Sample;      // スキーマの namespace
```

まず、`FlatBufferBuilder` を作ります。書き込み用のバイト列を持つクラスです。

```cpp
// 1024 バイトの領域で始める。足りなくなると、自動で大きくなる
flatbuffers::FlatBufferBuilder builder(1024);
```

引数は最初に確保するバイト数です。省略すると 1024 です。足りなくなったときは領域を広げます（広げ方は、ここでは読んでいません）。大きいデータを作るなら最初に近い大きさを渡すと広げる回数が減ると考えられます。builder はコピーできません（コピー用の関数が、`protected` に隠されています）。関数に渡すときは参照かポインターにします。

### 文字列と子のテーブルを先に作る

FlatBuffers の書き込みで、一番戸惑うのは順番です。**参照される側を先に作る**必要があります。文字列もベクターも子のテーブルも親から「オフセット」で指されます。親を作る時点で指す先のオフセットが決まっていなければなりません。そのため、葉から根へ向かって作ります（深さ優先で、先に子を作る順です）。

```cpp
// 武器の名前（文字列）を先に作る。戻り値は「バッファの中の位置」を表すオフセット
flatbuffers::Offset<flatbuffers::String> sword_name = builder.CreateString("Sword");
flatbuffers::Offset<flatbuffers::String> axe_name = builder.CreateString("Axe");
```

`CreateString` は文字列をバッファにコピーして、そのオフセットを返します。戻り値の `flatbuffers::Offset<T>` は型が付いただけの整数です。「Weapon 型のオフセット」に「String 型のオフセット」を渡すと、コンパイルエラーになります。長い型名は `auto` で受けても構いません。

```cpp
// 武器のテーブルを作る。CreateWeapon は flatc が作った関数
flatbuffers::Offset<Weapon> sword = CreateWeapon(builder, sword_name, 3);  // 攻撃力 3
flatbuffers::Offset<Weapon> axe = CreateWeapon(builder, axe_name, 5);      // 攻撃力 5
```

`CreateWeapon` の引数は builder、各フィールド（スキーマに書いた順）です。この関数は `WeaponBuilder` の `add_name` などを呼んで、`EndTable` で閉じる作業をまとめたものです。使わずに `WeaponBuilder` を直接使うこともできます（[C++ ガイド](flatbuffers-cpp.md)）。引数に渡した値がデフォルト値ならそのフィールドは書き込まれません。

### ベクターを作る

```cpp
// Weapon のオフセットを std::vector に集めて、FlatBuffers のベクターにする
std::vector<flatbuffers::Offset<Weapon>> weapon_offsets;
weapon_offsets.push_back(sword);
weapon_offsets.push_back(axe);
auto weapons = builder.CreateVector(weapon_offsets);   // 戻り値はベクターへのオフセット
```

`CreateVector` は `std::vector` の中身をバッファに書き出します。テーブルのベクターはテーブルそのものではなく、テーブルへのオフセットの並びです。そのため、先に各テーブルを作っておく必要があります。

```cpp
// バイトのベクター（持ち物の ID）。配列の先頭と要素数を渡す
uint8_t treasure[] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9};
auto inventory = builder.CreateVector(treasure, 10);

// 構造体のベクター（移動経路）。構造体は、そのまま並べて書き込まれる
Vec3 points[] = {Vec3(1.0f, 2.0f, 3.0f), Vec3(4.0f, 5.0f, 6.0f)};
auto path = builder.CreateVectorOfStructs(points, 2);
```

数値のベクターと構造体のベクターはオフセットではなく中身を直接並べます。構造体のベクターには `CreateVector` ではなく `CreateVectorOfStructs` を使います。

### 共用体を設定してルートを決める

```cpp
auto name = builder.CreateString("Orc");   // モンスターの名前
Vec3 position(1.0f, 2.0f, 3.0f);           // 構造体は、オフセットではなく値として渡す

// CreateMonster は、スキーマのフィールドの順に引数を取る
auto orc = CreateMonster(
    builder,
    &position,           // pos: 構造体はポインターで渡す（書き込み時にコピーされる）
    150,                 // mana: デフォルト値（150）と同じなので、バッファには書かれない
    300,                 // hp: デフォルト（100）と違うので書かれる
    name,                // name
    inventory,           // inventory
    Color_Red,           // color
    weapons,             // weapons
    Equipment_Weapon,    // equipped_type: 共用体の「型」の欄。入れる型の列挙値を明示する
    axe.Union(),         // equipped: 共用体の「値」の欄。型情報を消したオフセットにする
    path);               // path
```

共用体のフィールドは実際には 2 つのフィールドです。型を示す列挙値（`equipped_type`）と値へのオフセット（`equipped`）です。`CreateMonster` の引数にも 2 つ並びます。`axe.Union()` は `Offset<Weapon>` を型のない `Offset<void>` に変える関数です。型の欄に `Equipment_Weapon` を入れ忘れると、読む側からは「何も入っていない」ように見えます。

最後に `Finish` でルートのテーブルを決めます。

```cpp
// orc をルートにする。FinishMonsterBuffer(builder, orc) と書いても同じ
builder.Finish(orc);

const uint8_t* buf = builder.GetBufferPointer();   // バイト列の先頭
const flatbuffers::uoffset_t size = builder.GetSize();   // バイト数
```

`Finish` を呼ぶとその builder には、もうデータを足せません。`GetBufferPointer` と `GetSize` は `Finish` の後でしか呼べません（呼ぶと assert で止まります）。ポインターは builder が生きている間だけ有効です。ファイルに書くときはバイナリモードで開きます。テキストモードで書くと改行の変換でバッファが壊れて、原因を探しにくい不具合になります。

## データを読む

```cpp
// バッファの先頭から、ルートのテーブルを取り出す。コピーはしない
const Monster* monster = GetMonster(buf);
```

`GetMonster` は先頭の 4 バイトを読んで、ルートのテーブルのアドレスを返します。戻り値はバッファの中を指しています。バッファを解放した後に使うと不正なメモリアクセスになります。

```cpp
int16_t hp = monster->hp();                 // 300
int16_t mana = monster->mana();             // 150。書かれていないので、デフォルト値が返る
const char* name = monster->name()->c_str();   // "Orc"
```

`mana` は書き込まなかったのに 150 が読めます。アクセサーがデフォルト値を埋め込んでいるからです。文字列やテーブルのフィールドは書かれていないと `nullptr` が返ります。`name()->c_str()` のように検査なしで使うとクラッシュするので、スキーマで `(required)` を付けるか `nullptr` を確かめます。

```cpp
const Vec3* pos = monster->pos();   // 構造体のフィールド。書かれていなければ nullptr
float x = pos->x();                 // 1.0f
float z = pos->z();                 // 3.0f
```

```cpp
const flatbuffers::Vector<uint8_t>* inv = monster->inventory();
auto count = inv->size();      // 10
uint8_t third = inv->Get(2);   // 2。範囲外は assert で止まる（Release では未定義）

const auto* weapons_vec = monster->weapons();   // テーブルのベクター
for (auto it = weapons_vec->begin(); it != weapons_vec->end(); ++it) {
  const Weapon* weapon = *it;            // 要素ごとにテーブルへのポインターが得られる
  const char* weapon_name = weapon->name()->c_str();   // "Sword"、次に "Axe"
  int16_t damage = weapon->damage();     // 3、次に 5
}
```

`Vector` は `begin()`・`end()` を持ちます。範囲 for 文でも走査できます。要素の型が構造体なら `const Vec3*`、テーブルなら `const Weapon*` を返します。

```cpp
// 共用体は「型」を先に見て、対応する型へキャストする
if (monster->equipped_type() == Equipment_Weapon) {
  const Weapon* equipped = monster->equipped_as_Weapon();   // 型が違えば nullptr
  // static_cast<const Weapon*>(monster->equipped()) でも取れる
  const char* weapon_name = equipped->name()->c_str();      // "Axe"
  int16_t damage = equipped->damage();                      // 5
}
```

公式のチュートリアルは `static_cast<const Weapon*>(monster->equipped())` と書いています。サンプルの生成ヘッダーを読むと `equipped_as_Weapon()`（型が一致しないと `nullptr`）も作られています。こちらの方が型の取り違えに気づける分、安全です。

### 外から来たバッファは検査する

```cpp
// 信用できないバッファ（ネットワーク・ユーザーのファイル）は、読む前に検査する
flatbuffers::Verifier verifier(buf, size);          // 先頭と、バイト数を渡す
if (!VerifyMonsterBuffer(verifier)) {
  // 範囲外を指すオフセットや、途中で切れた文字列などがあった。このバッファは使わない
  return;
}
const Monster* safe = GetMonster(buf);
```

生成コードのアクセサーはオフセットがバッファの内側かどうかを検査しません。壊れたデータで関係のないメモリを読んで、クラッシュすることがあります。自分の作ったファイルだけを読むなら省けますが、ネットワークやユーザーのファイルには、必ず検査を挟みます。`Verifier` は[C++ ガイド](flatbuffers-cpp.md)で詳しく説明します。

## 全体を 1 つにまとめた例

ここまでを `CreateMonsterDirect` という簡単な書き方も使って、1 つにまとめます。`CreateMonsterDirect` は `const char*` や `std::vector` を直接受け取って、文字列やベクターの作成までを自分でやる関数です。コンパイルはしていません。

```cpp
#include <cstdint>
#include <cstdio>
#include <fstream>
#include <string>
#include <vector>

#include "flatbuffers/flatbuffers.h"
#include "monster_generated.h"

using namespace MyGame::Sample;

// モンスターを作って、バイト列を返す
std::vector<uint8_t> BuildOrc() {
  flatbuffers::FlatBufferBuilder builder(1024);

  // 武器 2 つ。Direct 版は、名前を const char* のまま渡せる
  std::vector<flatbuffers::Offset<Weapon>> weapon_offsets;
  weapon_offsets.push_back(CreateWeaponDirect(builder, "Sword", 3));
  auto axe = CreateWeaponDirect(builder, "Axe", 5);
  weapon_offsets.push_back(axe);

  Vec3 position(1.0f, 2.0f, 3.0f);                    // 現在位置
  std::vector<uint8_t> inventory = {0, 1, 2, 3, 4};   // 持ち物の ID
  std::vector<Vec3> path = {Vec3(1, 2, 3), Vec3(4, 5, 6)};   // 経路

  // Direct 版は、ポインターで渡した std::vector をそのまま書き出す
  auto orc = CreateMonsterDirect(builder, &position, 150, 300, "Orc",
                                 &inventory, Color_Red, &weapon_offsets,
                                 Equipment_Weapon, axe.Union(), &path);
  FinishMonsterBuffer(builder, orc);   // ルートを決める

  // バッファをコピーして返す（builder が消えても使えるように）
  return std::vector<uint8_t>(builder.GetBufferPointer(),
                              builder.GetBufferPointer() + builder.GetSize());
}

// ファイルに書く。バイナリモードで開くのが大事
bool Save(const char* path, const std::vector<uint8_t>& data) {
  std::ofstream file(path, std::ios::binary);
  file.write(reinterpret_cast<const char*>(data.data()),
             static_cast<std::streamsize>(data.size()));
  return static_cast<bool>(file);
}

// ファイルを丸ごと読む（読んだバッファは、使い終わるまで生かしておく）
std::vector<uint8_t> Load(const char* path) {
  std::ifstream file(path, std::ios::binary | std::ios::ate);
  std::vector<uint8_t> data(static_cast<size_t>(file.tellg()));
  file.seekg(0);
  file.read(reinterpret_cast<char*>(data.data()),
            static_cast<std::streamsize>(data.size()));
  return data;
}

// 読み込み側。検査 → ルートの取得 → アクセサー
void Print(const std::vector<uint8_t>& data) {
  flatbuffers::Verifier verifier(data.data(), data.size());
  if (!VerifyMonsterBuffer(verifier)) {
    std::puts("壊れたバッファです");
    return;
  }
  const Monster* monster = GetMonster(data.data());
  std::printf("%s hp=%d mana=%d\n", monster->name()->c_str(),
              monster->hp(), monster->mana());
  if (auto* weapons = monster->weapons()) {            // 書かれていないときは nullptr
    for (const Weapon* weapon : *weapons) {            // 範囲 for で走査できる
      std::printf("  %s (%d)\n", weapon->name()->c_str(), weapon->damage());
    }
  }
}
```

読み込み側の `Load` が返した `std::vector` は `Print` が終わるまで生かしておきます。`monster` ポインターはその中を指しているからです。

## ゲームでの使いどころ

**アセットのビルド結果。** エディターやツールでは読みやすい JSON でデータを持ちます。ビルドのときに `flatc -b monster.fbs monster.json` でバイナリへ変換して（[`flatc` と生成コード](flatbuffers-flatc.md)）、ゲームには変換後だけを入れます。ゲームの実行時には JSON パーサーが要りません。

**セーブデータ。** フィールドを後ろに足していく運用なら古いセーブも新しいゲームで読めます。ただし、書き込みは読み込みより遅く `Create` を呼ぶ順番も決まっています。大量の小さな変更があるデータより「ときどき丸ごと書く」データに向きます。

**ネットワークのメッセージ。** 受信したバイト列をそのまま読めます。メッセージの種類は共用体で表すと素直です。長さの区切りのない通信路ではサイズ付きのバッファ（`FinishSizePrefixed`）を使います。信用できない相手のデータは必ず `Verifier` を通します。

**巨大なデータ。** ナビメッシュ、地形、レベルの構造のように読み込むだけのデータが大きいときは、メモリマップとの相性が良いです。触った部分のページだけが読み込まれます。

**向いていない場面。** 実行時に 1 つのデータの一部を頻繁に書き換える用途には、向きません。公式は既存のバッファの中の値を直接書き換える機能（`mutate_`）を用意していますが、文字列やベクターの長さは変えられません。柔軟な変更が多いなら Object API（[Object API とリフレクション](flatbuffers-object-api.md)）で C++ のオブジェクトに展開するか、ほかの形式を選びます。

## よくあるミス

??? failure "バッファを先に解放する"
    `GetMonster(buf)` が返すポインターは `buf` の内側を指しています。ファイルを読み込んだ `std::vector` を関数の外に出すとポインターがダングリングになります。バッファとルートのポインターは 1 つのクラスで一緒に持ちます。

??? failure "`Finish` を呼ぶ前に `GetBufferPointer` を呼ぶ"
    `Finished()` の assert で止まります（ヘッダーのコメントには、「`Finish` を呼んでいないバッファにアクセスしようとしている」と書かれています）。assert が無効のビルドでは未完成のバッファを読んでしまうので、必ず `Finish` を先に呼びます。

??? failure "テーブルの作成の途中で、別のものを作る"
    `MonsterBuilder` を開いたまま `CreateString` を呼ぶことはできません。`NotNested()` の assert がこれを検出します。`CreateMonster` なら引数を全部作った後にテーブルを作るので、起きません。`Builder` を直接使うときは文字列やベクターを先に作ります。

??? failure "ファイルをテキストモードで書く・読む"
    改行の変換でバイト列が書き換わります。壊れ方が不規則なので原因が分かりにくいです。`std::ios::binary` を付けます。

??? failure "アクセサーの戻り値を `nullptr` 確認なしで使う"
    文字列・ベクター・テーブル・構造体のフィールドは、書かれていないと `nullptr` です。`monster->name()->c_str()` は `name` が書かれていないとクラッシュします。必須にしたいフィールドはスキーマで `(required)` にして、書く側にも検査させます。

??? failure "`mana = 150` のような値で、存在を調べる"
    デフォルト値と同じ値はバッファに書かれません。「書いたか」を知りたいスカラーには `mana:short = null;` のようなオプションのスカラーを使います（[スキーマ言語（`.fbs`）](flatbuffers-schema.md)）。

??? failure "デフォルト値を後から変える"
    古いデータはデフォルト値の欄を「書かない」ことで表しています。新しいコードがデフォルトを変えると、古いデータの読み出し結果が変わります。変えるときはデータを全部作り直せるときだけにします。

??? failure "フィールドを途中に足す消す"
    後ろに足す以外は古いデータを壊します。消したいフィールドには `(deprecated)` を付けます。確かめるには `flatc --conform` が使えます。

??? failure "ネットワークのデータを検査せずに読む"
    攻撃者が作ったオフセットで、関係のないメモリを読ませることができます。`Verifier` はすべてのオフセットと文字列の終端を確かめます。

## 類似ライブラリ

- Protocol Buffers: スキーマとコード生成が似ているが、読む前にパースが必要。通信でよく使われる定番
- Cap'n Proto: 公式は「Protocol Buffers を FlatBuffers と同様に減らすが、バイナリ形式がより複雑で柔軟性が低い」と書いている（読んだのは、この 1 行の紹介だけで実際は確かめていない）
- [cista](cista.md): C++ の型そのものをゼロコピーで読む。スキーマが要らないが型が変わると読めなくなる
- [cereal](cereal.md) / [zpp_bits](zpp-bits.md) / [struct_pack](struct-pack.md): 読み込みでコピーして、普通の C++ の型に復元する。扱いやすいがパースが残る
- [nlohmann/json](nlohmann-json.md) / [simdjson](simdjson.md): 人が読み書きできる形式。ビルド前のデータの交換に向く

## コンパイラ対応

公式の対応表（Support のページ）では、C++ の対応は「Codegen、JSON 読み込み単純な変更、リフレクション、バッファの検査、Native Object API、オプションのスカラー、FlexBuffers」のすべてが Yes です。ほかの言語より機能が揃っています。Windows は VS2010 からと書かれていますが、これは古い表の記載です。現在のバージョンのビルド要件は読んでいません。このページのコードは C++11 以降を前提にしました。`--cpp-std c++17` を指定すると生成コードが C++17 の機能を使います（実験的と書かれています）。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 読み込みはパースもコピーもしない。バッファの先頭がそのままルートになる
    - [x] `.fbs` スキーマを書いて、`flatc --cpp` でヘッダーを作る
    - [x] 書くときは葉から根の順に作る。最後に `Finish` する
    - [x] テーブルはフィールドを後ろに足せる。構造体は変えられない
    - [x] デフォルト値と同じ値は書かれない。デフォルト値は変えない
    - [x] 書かれていないフィールドは `nullptr`。外から来たバッファは `Verifier` で検査する
    - [x] バッファが生きている間だけ読み出したポインターを使う

## 参考資料

読んだ範囲は公式ドキュメントのソース（`google/flatbuffers` の `docs/source`）にある Overview（`index.md`）、Quick Start、Tutorial の C++ の部分、Building、Benchmarks、Support、White Paper の冒頭です。ほかに C++ のヘッダー（`flatbuffer_builder.h`、`verifier.h`、`flatbuffers.h`）と `samples/monster.fbs`、`samples/sample_binary.cpp`、`samples/monster_generated.h`（25.12.19 の生成ヘッダー）も読みました。vcpkg のポートは `portfile.cmake` と `vcpkg.json` を読みました。

読んでいないものは C++ 以外の言語のチュートリアル（Java、C#、Go、Python、Rust、Swift など。言語別のガイドは C++ 以外は読んでいません）、`docs/source/languages` の C++ 以外のページ、Cap'n Proto など他の形式の個別の比較の中身です。サンプルのコードはすべてコンパイルしていません。

- Google, "FlatBuffers Documentation", <https://flatbuffers.dev/>（Overview、Quick Start、Tutorial、Building、Benchmarks、Support）
- Google, "FlatBuffers white paper", `docs/source/white_paper.md`（冒頭の Motivation と Summary を読んだ）
- Google, flatbuffers リポジトリー, <https://github.com/google/flatbuffers>
- Microsoft, vcpkg の flatbuffers ポート, <https://github.com/microsoft/vcpkg/tree/master/ports/flatbuffers>

## 関連ページ

- [スキーマ言語（`.fbs`）](flatbuffers-schema.md)
- [`flatc` と生成コード](flatbuffers-flatc.md)
- [C++ ガイド](flatbuffers-cpp.md)
- [Object API とリフレクション](flatbuffers-object-api.md)
- [スキーマの進化とバイナリ形式](flatbuffers-evolution.md)
- [FlexBuffers](flexbuffers.md)
- [シリアライズの概要](../../engine/serialization/index.md)
- [cista（バイナリ・ゼロコピー）](cista.md)
- [cereal（バイナリ）](cereal.md)
- [FlatBuffers 公式サイト](https://flatbuffers.dev/)
- [FlatBuffers（GitHub）](https://github.com/google/flatbuffers)
