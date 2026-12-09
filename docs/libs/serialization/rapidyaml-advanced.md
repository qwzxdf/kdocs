---
title: rapidyaml 詳細（木の作り方・スタイル・位置・書式・アンカー・エラー・アロケーター）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# rapidyaml 詳細（木の作り方・スタイル・位置・書式・アンカー・エラー・アロケーター）

<div class="page-badges" markdown>
<span class="ver ver-11">C++11〜</span>
`#include <ryml.hpp>`
</div>

YAML の設定ファイルを読むだけなら `parse_in_arena` と `tree["key"] >> x` で済みます。しかし、エディターが生成した YAML を書き直して保存したい人が書いたコメントや書式を崩さずに出力したい、エラーのときに YAML の何行目かをユーザーに見せたい確保するメモリを自分で管理したい、と考えるとすぐに足りなくなります。

このページは rapidyaml の公式サンプル `samples/quickstart.cpp`（master。約 32 万文字）を読んで本編のページ（[rapidyaml](rapidyaml.md)）に無い機能をまとめたものです。公式のサンプルは機能ごとに `sample_xxx()` という関数に分かれていて、このページの節もそれに対応しています。コードはサンプルを参考に書いたもので、このサイトではコンパイルして確かめていません。

!!! warning "版による名前の違い"
    このページは master の `quickstart.cpp` に基づいています。エラー処理の API（`EventHandlerTree`、`ParserOptions`、`ExceptionParse` など）は古い版には無く名前も変わっています。使っている版の `quickstart.cpp` を開いて、確かめてください。本編のページにある `parse_in_arena` や `rootref` などの基本の API は、どちらの版でも同じように使えます。

!!! tip "ポイント"
    `parse_in_place` は入力を書き換えて、木が入力を指します。`parse_in_arena` は入力をコピーします。ノードを作るとき `set_val` はコピーせず `set_serialized`（と `save`）は木のアリーナにコピーします。アンカーは `resolve()` を呼ぶまで展開されません。エラー処理は必ず戻らないようにします（例外か abort）。

!!! info "このページを読む前に"
    [rapidyaml](rapidyaml.md)（`Tree`・`NodeRef`・`csubstr` の 3 つの型）を先に読んでください。

## 2 つの API とノードの扱い

rapidyaml にはノードを**番号**で指す「インデックス API」（`tree.root_id()`・`tree.find_child(id, key)`・`tree.is_map(id)` など）と、ノードへの**参照**で指す「ノード API」（`tree.rootref()`・`ConstNodeRef`・`NodeRef`）があります。ノード API の方が書きやすく、本編のページはこちらを使っています。インデックス API は参照の分だけメモリを節約できライブラリの内部で使われます。

ノードをたどる関数は `first_child()`・`last_child()`・`prev_sibling()`・`next_sibling()`・`num_siblings()`、範囲 for 用の `children()` と `siblings()` です。

公式サンプルが挙げている落とし穴があります。`Tree::operator[]` はルートの子の数に比例する時間がかかります（線形探索）。コンテナーのノードに `val()` を呼んだりシーケンスのノードに `key()` を呼んだりすると、未定義動作です。`RYML_USE_ASSERT` を定義するとこういう間違いを assert で検出します。デバッグビルドでは有効にしておくのが安全です。`[]` はデバッグビルドでだけ読めるかどうかを assert で確認しますが `at()` は、常に確認します。

`load()` は読めなかったときにエラーを報告します。`deserialize()` は `bool`（後述する `ReadResult`）を返し、エラーの扱いを呼び出し側に任せます。`[[nodiscard]]` が付いているので戻り値を無視するとコンパイラーに警告されます。

ダブルクォートの中のスカラー値では `\u` などのエスケープが解釈されます（それ以外の形式では、解釈されません）。

## 文字列のビュー（csubstr と substr）

`c4::csubstr`（読み取り専用）と `c4::substr`（書き換え可能）は、`std::string_view` のような文字列の一部を指す型です。`std::string` や配列からは `to_csubstr`・`to_substr` で作ります。

サンプルには文字列を切り出す関数が、たくさん登場します。部分を取る `sub`・`first`・`last`・`range`・`left_of`・`right_of`、空白を削る `trim`・`triml`・`trimr`、引用符を外す `unquoted`、先頭や末尾を調べる `begins_with`・`ends_with`、検索する `find`・`count`・`first_of`、パスを分ける `basename`・`dirname`・`extshort`、区切る `split`・`pop_left`・`pop_right` です。書き換えには `reverse`・`replace`・`toupper`・`fill` があります。

注意が 1 つあります。`csubstr` の末尾には `'\0'` が保証されません。`.str` をそのまま `printf("%s")` に渡すと範囲を超えて読みます。`printf("%.*s", (int)s.len, s.str)` かストリームへの `<<`（`csubstr` に対応しています）を使います。

## 読み込みの詳細

### ファイルを読む

rapidyaml にはファイルを直接読む関数がありません。`c4::yml::file_get_contents`（`std::string` か `std::vector<char>` に読む）でバッファに読んでから、`parse_in_place` か `parse_in_arena` に渡します。`file_put_contents` はその逆です。

### parse_in_place と parse_in_arena

`parse_in_place` は書き換え可能なバッファ（`substr`）を渡します。バッファはパースの途中で書き換えられ木は、そのバッファを指します。バッファは木より長く生きている必要があります。`csubstr` を渡すとコンパイルエラーです。

`parse_in_arena` は読み取り専用のバッファ（`csubstr`）を渡します。入力は木のアリーナにコピーされ木はそのコピーを指します。`substr` を渡すオーバーロードは意図的に定義されていないので、リンクエラーになります。`csubstr` に変換してから呼びます。

### 木とパーサーを使い回す

ロード時に大量の YAML を読むなら木とパーサーを使い回します。`tree.reserve(30)` でノードを `tree.reserve_arena(256)` でアリーナの大きさを先に確保できます。`parser.reserve_stack(n)` は 16 までは何もしません（小さい分は、スタックの小さな領域に収まる最適化があるため）。17 以上のときに確保します。

使い回すときの注意は**既存の木に読むと追記される**ことです。内容を置き換えたいなら先に `tree.clear()` を呼びます。アリーナも空にするなら `clear_arena()` を呼びます。木の途中のノードに `append_child()` してから、そのノードの下に読むこともできます。

```cpp
ryml::Tree tree;
tree.reserve(30);          // ノードを 30 個分、先に確保する
tree.reserve_arena(256);   // 文字列用のアリーナを 256 バイト分、確保する
for (const std::string& text : files) {
  tree.clear();            // 前のファイルの内容を消す（消さないと、追記される）
  tree.clear_arena();      // アリーナも空にする
  ryml::parse_in_arena(ryml::to_csubstr(text), &tree);  // 確保済みの領域を使う
  Use(tree);
}
```

### 読み込み前のスタイルが残る

読み込んだノードは元の書き方（スタイル）を覚えています。`is_val_plain()`・`is_val_squo()`・`is_val_dquo()`・`is_val_literal()`・`is_val_folded()` で値のスタイルを `is_flow()`・`is_flow_sl()`・`is_flow_mlx()`・`is_block()` でコンテナーのスタイルを調べられます。`emitrs_yaml` で書き出すと入力とほぼ同じ書式で出力されます。人が書いた設定ファイルをプログラムで書き換えて保存するとき書式が保たれるのは、この仕組みのおかげです。

### 位置の追跡

エラーのときに「YAML の何行目か」を知るには、位置の追跡を有効にします。既定では無効です。`ParserOptions().locations(true)` をパーサーに渡して `parser.reserve_locations(n)` で、確保を先に済ませておけます。`node.location(parser)` が `Location`（0 から数える `offset`・`line`・`col`）を返し `parser.location_contents(loc)` が、その位置のテキストを返します。

位置は**最後にパースした木だけ**に問い合わせられます。古い木に聞くと未定義動作です。キーのないブロックのマップやフローのシーケンスは、特定のトークン（最初の子のキーや開き括弧 `[`）を指します。キーのあるコンテナーはそのキーを指します。

## 木を作る

### set_val と set_serialized

木をコードから作るときは `tree.rootref()` で `NodeRef` を取り `set_map()` か `set_seq()` で種類を決めます。存在しないキーに `root["key"]` で触ると、「種」ノード（seed）が返ります。値を設定するまで読めません。`append_child()` でシーケンスに要素を足せます。

値の設定には 2 種類あります。

`set_val(s)` は**文字列をコピーしません**。ポインターを持つだけなので元の文字列が、木より長く生きている必要があります。ローカルな `std::string` を渡すとダングリングポインターです。

`set_serialized(x)`（や `save`）は文字列にして木のアリーナにコピーします。数値の型には自動で適したスタイル（plain）を選びます。

```cpp
ryml::Tree tree;
ryml::NodeRef root = tree.rootref();
root |= ryml::MAP;                       // ルートをマップにする
root["name"] = "slime";                  // 文字列リテラルなので、コピー不要（寿命が静的）
root["hp"].set_serialized(30);           // 数値は文字列にして、アリーナにコピーする
std::string label = MakeLabel();
root["label"].set_serialized(label);     // std::string は、必ずコピー側（set_val ではない）
root["tags"] |= ryml::SEQ;               // 子のシーケンス
root["tags"].append_child().set_serialized(1);
std::string yaml = ryml::emitrs_yaml<std::string>(tree);
```

### スタイルを付けて作る

スタイルを指定しないスカラーは書き出すときに内容を走査して、適した書式を選びます。これには時間がかかります。値のスタイル（`VAL_PLAIN`・`VAL_SQUO`・`VAL_DQUO`・`VAL_LITERAL`・`VAL_FOLDED`）を明示すると、走査が省けます。コンテナーには `BLOCK`・`FLOW_SL|FLOW_SPC`・`FLOW_ML1`・`FLOW_MLN` などを指定できます。

間違ったスタイルを指定すると、読み戻せない YAML ができます。たとえば、先頭に空白のある文字列に `VAL_PLAIN` を指定した場合です。スタイルの設定は `set_key_style`（`KEY_SQUO`・`KEY_DQUO`・`KEY_FOLDED`）・`set_val_style`・`set_container_style` で行います。`clear_style(再帰するか)` で消せ `set_style_conditionally(型のマスク, 外すフラグ, 足すフラグ, 再帰するか)` で条件つきの変更もできます。スタイルのないノードは既定でブロックになりカンマを含むスカラーは、単一引用符で囲まれます。

## アリーナ

アリーナは木が持つ文字列置き場で、シリアライズされた値が追記されていきます。`parse_in_place` はアリーナを使わず値が入力のバッファを指します。`parse_in_arena` はまず入力をアリーナにコピーします。

追記された古い値は**回収されません**。また、ryml はアリーナの中を指す参照を追跡しないので、アリーナが拡張（再確保）されると、以前に取った `csubstr` が無効になることがあります。アリーナを操作する関数は `to_arena()`（シリアライズして追記）・`copy_to_arena()`（文字列をコピー）・`alloc_arena()`・`reserve_arena()`・`arena_capacity()`・`clear_arena()` です。大量に値を書くときは `reserve_arena()` であらかじめ十分な大きさにします。

## 値の型と書式

### 基本型

`to_arena()` は文字・文字列・整数・浮動小数点数・真偽値・ポインターをシリアライズします。無限大と NaN は `.inf` と `.nan` と書かれ `load()` で読み戻せます。整数があふれても既定では黙ってラップアラウンドします。`ryml::overflows<T>(文字列)` であふれるか調べられ `fmt::overflow_checked()` を使うとエラーになります。

### 空の値と null

`has_val()` は `is_container()` の逆です。空のスカラーにも値があります。**完全に空の plain スカラーだけ**が、`str` に null ポインターを持ちます。引用符で囲んだ空のスカラーは null ではないポインターを持ちます。`val_is_null()` は大文字小文字を区別して、`~`・`null`・`Null`・`NULL` に一致します。null の意味づけは rapidyaml では、利用者に任されています。

### 書式の関数

`ryml::format`・`format_sub`・`formatrs`・`formatrs_append` が書式つきの出力です。出力はバッファの大きさで切り詰められます。空のバッファを渡すと必要な大きさが返ります。`unformat` がその逆（読み込み）です。連結は `cat`・`cat_sub`・`catrs`・`catrs_append` と `uncat` です。区切り文字つきは `catsep` 系と `uncatsep` です。修飾には `fmt::boolalpha`・`hex`・`bin`・`oct`・`zpad`・`left`・`right`・`real`（`FTOA_FLOAT`・`FTOA_SCIENT`・`FTOA_FLEX`・`FTOA_HEXA`）・`raw` があります。

### 浮動小数点の精度

読み込みでは `double` の全精度が保たれます。書き出しの `save(double)` の精度はビルドで変わります。`std::to_chars`（C++17）が使えるとほぼ全精度です。使えない環境では `%g` で桁が落ちます（6 桁程度）。C++11 や C++14 で全精度にするには、`ryml::fmt::real(値, 桁数, FTOA_FLOAT)` を使います。`snprintf("%.18g")` の結果に `save(to_csubstr(buf))` を使う方法もあります。`save` はコピーしますが `set_val()` は一時的なバッファを指したままになるため、使えません。

### base64

バイナリのデータは `fmt::base64()` で base64 の文字列として保存できます。`set_serialized`・`set_key_serialized`・`load`・`load_key` と組み合わせます。複数バイトの値のエンコードは実行環境のエンディアンに従うので、リトルエンディアンとビッグエンディアンで結果が変わります。環境をまたいで共有するデータではエンコードの前にバイト順を変換しておきます。

## 自作の型と標準ライブラリの型

自作のスカラー型は `to_chars`・`from_chars` を `ryml` から呼べる位置に定義します。自作のコンテナー型は `write`（ノードに書く）と `read`（ノードから読む）を定義します。`read` は `ReadResult` を返します。偽のときはエラーの原因になったノードが、`.node` に入ります。サンプルには `my_seq_type<std::string>` に `write()` を特殊化して、文字列を木のアリーナにコピーしない例が載っています（元のメモリをそのまま指します）。

標準ライブラリの型には `ryml_std.hpp` を include します。`std::vector<my_type>` や `std::map` などを `load()` と `save()` で読み書きできます。公式サンプルでは `std::string` を `parse_in_place(to_substr(str))` で読み `load(&vec)` で `std::vector<my_type>` に読み `save(vec)` で戻すと入力と同じ YAML になることを確かめています。

`deserialize()` は `ReadResult` を返すだけでエラーハンドラーを呼びません。`load()` は失敗するとエラーハンドラー（visit エラー）を呼びます。ユーザーのデータの読み込みではどこが悪いかを示せる `deserialize` が向いています。`tree.location(parser, id)` でその位置を YAML に結びつけられます。

## 書き出し

### バッファへ

`emit_yaml(tree, id, substr{}, false)` は空のバッファを渡すと必要な大きさを返します。確保してから `error_on_excess=true` で 2 回目を呼ぶとバッファに書きます。便利な形は `emitrs_yaml(tree, &buf)` と `emitrs_yaml<std::vector<char>>(tree)`・`emitrs_yaml<std::string>(tree)` です。木の途中のノードも書き出せます。

### ストリームとファイルへ

`ss << tree` で `std::ostream` に書けます。`ss << ryml::as_json(tree)` は JSON で書きます。ファイルには `emit_yaml(tree, root_id, FILE*)` です（`stdout` も使えます）。

### 途中のノードを書き出す

途中のノードをルートとして書き出すとき `EmitOptions{}.emit_nonroot_key(false)` でキーを省き `emit_nonroot_dash(true)` で、シーケンスの要素の `-` を強制できます。スカラーは 1 行で書かれます。

### フロー形式の整形

フロー形式の細かい制御にはパーサー側の `detect_flow_ml(false)` と `flow_ml_style(FLOW_MLN)`、出力側の `force_flow_spc(true)`・`max_cols(n)`（`FLOW_MLN` の既定は 80）・`indent_flow_ml(false)` があります。パーサーは `FLOW_SPC` を検出しません。`indent_flow_ml(false)` にするとフローの各値が行頭に置かれ外側のブロックのインデントだけが反映されます。

## JSON の読み書き

YAML は JSON を含むので、`parse_in_arena` で JSON も読めます。JSON だけと分かっているならより厳格で速い `parse_json_in_arena` を使えます。書き出しは `emitrs_json<std::string>(tree)` か `as_json(tree)` です。JSON から読んだノードは元のスタイルを保つので、YAML として書き出すと JSON のような見た目になります。`clear_style()` でブロック形式にでき（スカラーは引用符つきのまま）、`clear_style(true)` で引用符も外れます。

JSON に出力するときは制限があります。ストリーム（複数のドキュメント）はシーケンスとして書かれます（`EmitOptions{}.json_err_on_stream(true)` で、エラーにできます）。タグとアンカーは `EmitOptions` で許可しない限り拒否されます。

## アンカー・エイリアス・タグ・ドキュメント

### アンカーと参照

YAML の `&anchor` と `*ref` はパース時には展開されません。`tree.resolve()` を明示的に呼んで展開します。展開は最良なら線形ですが最悪は 2 次の時間がかかるため、自動では行われません。ノードのアンカーは `key_anchor()`・`val_anchor()`・`key_ref()`・`val_ref()`・`has_key_anchor()` などで調べます。

木を作るときは `set_key_anchor`・`set_val_anchor` でアンカーを `set_val_ref`・`set_key_ref` で参照を付けます。**`set_val("*x")` は「`*x` という文字列」を作るだけで、参照にはなりません**。マージキー（`<<`）は参照 1 つか参照のシーケンスで書きます。

### タグ

`has_val_tag()`・`val_tag()`・`has_key_tag()`・`key_tag()` でタグを調べます。変換の関数は `to_tag`・`from_tag`・`from_tag_long`・`normalize_tag`・`normalize_tag_long` で、木全体では `normalize_tags()` と `normalize_tags_long()` です。タグは既定では解決されず `%TAG` ディレクティブもそのままです。`tree.resolve_tags(TagCache)` か `ParserOptions{}.resolve_tags(true)` で解決します。

### 複数のドキュメント

1 つの YAML に `---` で区切られた複数のドキュメントがあるとき木のルートは「ストリーム」で、`tree.docref(i)` か `tree.doc(i)` で i 番目のドキュメントを取ります。ノードの種類は `is_stream()` と `is_doc()` で調べられます。

## エラー処理の詳細

エラーは 3 種類ありそれぞれ別のハンドラーで扱えます。基本のエラー（`ExceptionBasic`）、パースエラー（`ExceptionParse`。YAML の文法エラー）、visit エラー（`ExceptionVisit`。`load` の型の不一致など）です。パースと visit のハンドラーが設定されていないと基本のエラーに回されます。

```cpp
// 公式サンプルに沿った書き方（版により名前が違う。コンパイルしていない）
ryml::set_callbacks(errh.callbacks());   // 自分のハンドラーを登録する
// ... YAML を読む ...
ryml::set_callbacks(original_callbacks); // 終わったら、元に戻す
```

**ハンドラーは戻ってはいけません**。例外を投げるか `longjmp` するか `abort` します。戻ると未定義動作です。パースエラーのメッセージは `invalid character: '['` のように行・列・オフセットが付きます。ソースの文脈つきで整形する `location_format_with_context` もあります。visit エラーでは保存された木とノードの ID（`saved_visit_tree`・`saved_visit_id`）から、YAML の位置を割り出せます。エラー構造体の位置は C++ のソースを指し、YAML のファイルは指しません。

## アロケーターと静的な木

全体のアロケーターは `set_callbacks` でメモリの確保と解放の関数に差し替えられます。公式サンプルでは固定の 10 KB のバンプアロケーターで、「2 つの YAML を読んだあと `reserve()`・`reserve_arena()`・`reserve_stack()` した後なら追加の確保がない」ことを確かめています。パーサーのスタックは深さが 16 を超えるまで確保しません。全体の設定は ryml を使うすべてに影響するので、使い終わったら元に戻します。

木ごとにアロケーターを持たせることもできます。`Callbacks` の関数は C のスタイルの関数ポインターなので、キャプチャのないラムダ式が使えます。コールバックの寿命はそれを使う木やイベントハンドラーより長くします。

`static ryml::Tree` のように静的な木は初期化の順序の問題で、まだ初期化されていないコールバックを使うことがあります。回避するには `static ryml::Callbacks` を `default_callbacks()` から作り静的な木のコンストラクターに渡します。

## 注意点（よくあるミス）

??? failure "set_val にローカルな std::string を渡して、後で文字化けする"
    `set_val` はコピーしません。木が指す先の文字列がスコープを抜けると消え保存した YAML がでたらめになります。ローカルな文字列は `set_serialized` か `copy_to_arena` を使います。

??? failure "同じ木に続けて読んだら前の内容と混ざった"
    既存の木に読むと追記されます。置き換えるなら先に `tree.clear()` と `clear_arena()` を呼びます。

??? failure "アンカーを使った YAML を読んだら値が参照のままだった"
    パースは参照を展開しません。`tree.resolve()` を呼びます。呼ぶ前の `val()` は参照を指す文字列（`*name`）のままです。

??? failure "エラーハンドラーから戻って、クラッシュ"
    エラーハンドラーは戻ってはいけません。例外を投げるか `abort` します。ゲームなら例外を投げてロード画面で捕まえるのが扱いやすい方法です。

## 関連ページ

- [rapidyaml](rapidyaml.md)
- [nlohmann/json](nlohmann-json.md)
- [rapidyaml 公式リポジトリ（samples/quickstart.cpp）](https://github.com/biojppm/rapidyaml/blob/master/samples/quickstart.cpp)
