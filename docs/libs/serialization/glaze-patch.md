---
title: Glaze：JSON Patch と Merge Patch
tags:
  - 外部ライブラリ
  - シリアライズ
---

# Glaze：JSON Patch と Merge Patch

<div class="page-badges" markdown>
<span class="rank rank-rare">知ってるだけ</span>
<span class="perf perf-3">○ 普通</span>
<span class="ver ver-23">C++23〜</span>
`#include <glaze/json/patch.hpp>`
</div>

セーブデータやサーバー上のプレイヤー情報を更新するとき毎回、全体を送り直すのは無駄です。「HP を 80 にした」「アイテムを 1 つ足した」という**差分だけ**を送れれば、通信も保存も軽くなります。

JSON の差分の表し方には標準が 2 つあります。**JSON Patch（RFC 6902）**は、「この場所へ追加する」「ここを消す」といった操作を並べた配列です。**JSON Merge Patch（RFC 7386）**は、変えたい部分だけを書いた JSON を重ねる方式で、書き方が簡単です。Glaze は `glz::generic`（型を決めない JSON の値）に対して、どちらも実装する計画を設計文書にまとめています。

**注意**: このページが読んだのは、ユーザー向けの使い方の文書ではなく、**設計文書**（`docs/design/` の 2 つ）です。設計文書には実装の前の案と実装済みの内容が混ざっています。関数の名前と引数は設計文書の書き方で、v9.1.0 の実際のヘッダーで確かめていません。使う前に実際のヘッダー（`glaze/json/patch.hpp`）を見てください。サンプルコードは設計文書の例で、**このサイトではコンパイルしていません**。

!!! tip "ポイント"
    - 全体を送り直さず差分だけを送るのが目的。2 つの形式を使い分ける。
    - JSON Patch は表現力が高い（追加・削除・置換・移動・コピー・検査）。配列の要素の操作と「値を `null` にする」ができる。
    - Merge Patch は書きやすい。ただし、**`null` が「削除」の意味になり**、配列は丸ごと置き換わる。
    - 差分の作成は `diff`（JSON Patch）と `merge_diff`、適用は `patch` と `merge_patch`。
    - JSON Patch の適用は、既定で**原子的**（途中で失敗したら全部元に戻す）。そのぶん文書の複製が要る。

## 全体像 {#overview}

2 つの形式を比べた図です。同じ更新を JSON Patch は操作の列で、Merge Patch は重ねる JSON で表します。

<svg class="fig flow" viewBox="0 0 720 230" role="img" aria-label="JSON Patch と JSON Merge Patch の違い"><defs><marker id="gnI" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">2 つの差分の形式</text><rect x="16" y="50" width="320" height="100" rx="9" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="2"/><text x="176.0" y="90.0" text-anchor="middle" style="font-size:13px;font-weight:600">JSON Patch（RFC 6902）</text><text x="176.0" y="107.0" text-anchor="middle" style="font-size:11px">操作の配列：add・remove・replace</text><text x="176.0" y="121.0" text-anchor="middle" style="font-size:11px">move・copy・test</text><rect x="384" y="50" width="320" height="100" rx="9" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="2"/><text x="544.0" y="90.0" text-anchor="middle" style="font-size:13px;font-weight:600">JSON Merge Patch（RFC 7386）</text><text x="544.0" y="107.0" text-anchor="middle" style="font-size:11px">1 つの JSON：null は削除</text><text x="544.0" y="121.0" text-anchor="middle" style="font-size:11px">配列は丸ごと置き換え</text><text x="176" y="180" text-anchor="middle" style="font-size:12px">null も値として扱える。配列の要素を直せる。</text><text x="544" y="180" text-anchor="middle" style="font-size:12px">書くのが簡単。null を値にはできない。</text><text x="360" y="214" text-anchor="middle" style="font-size:12px">どちらも glz::generic に対して diff / patch が使える設計（設計文書の段階の内容）。</text></svg>

## 2 つの形式の使い分け {#choose}

Merge Patch は単純な値の一部更新に向いています。API の利用者にとって書きやすいのも長所です。JSON Patch は明示的に `null` を入れたいとき配列の要素を操作したいとき、移動やコピーが要るとき更新の前に値を検査したい（`test` 操作）ときに向きます。表現力は JSON Patch が上です。

| 観点 | JSON Patch（RFC 6902） | JSON Merge Patch（RFC 7386） |
| --- | --- | --- |
| 形 | 操作のオブジェクトの配列 | 1 つの JSON の値 |
| `null` の扱い | `null` も普通の値 | `null` は「削除」 |
| 配列の操作 | 添字で追加・削除 | 丸ごと置き換えるだけ |
| 複雑さ | 表現力が高い | 簡単で直感的 |
| MIME タイプ | `application/json-patch+json` | `application/merge-patch+json` |

## JSON Patch（RFC 6902） {#json-patch}

### 設計の目標 {#patch-goals}

設計文書は 4 つを目標にしています。6 つの操作（`add`・`remove`・`replace`・`move`・`copy`・`test`）すべてに対応する、RFC への準拠。`expected` の戻り値やオプション構造体という Glaze らしい API。確保を減らしその場での変更も許す性能。失敗したら元に戻す**原子的な適用**、です。コンパイル時の構造体の差分、Merge Patch（別の機能として）、3 方向のマージは目標に含まれません。

### 操作の型 {#patch-types}

1 つの操作は `patch_op` で操作の配列が差分の文書（`patch_document`）です。

```cpp
namespace glz
{
   // RFC 6902 の操作の種類
   enum struct patch_op_type : uint8_t {
      add,
      remove,
      replace,
      move,
      copy,
      test
   };

   // 1 つの操作。操作によって、あるフィールドとないフィールドがある
   // - value: add・replace・test で必須
   // - from: move・copy で必須
   struct patch_op
   {
      patch_op_type op{};
      std::string path{};                    // JSON ポインター（RFC 6901）
      std::optional<generic> value{};        // add・replace・test 用
      std::optional<std::string> from{};     // move・copy 用
   };

   // メンバー名が JSON のキーと同じなので、glz::meta は要らない。
   // std::optional のフィールドは、std::nullopt のとき書き出されない

   template <>
   struct meta<patch_op_type>
   {
      using enum patch_op_type;
      static constexpr auto value = enumerate(add, remove, replace, move, copy, test);
   };

   // 差分の文書は、操作の配列
   using patch_document = std::vector<patch_op>;
}
```

### 主な関数 {#patch-functions}

```cpp
namespace glz
{
   // source を target に変える差分を作る。次が保証される:
   //   auto doc = source;
   //   patch(doc, diff(source, target));
   //   assert(doc == target);
   [[nodiscard]] expected<patch_document, error_ctx> diff(
      const generic& source, const generic& target, diff_opts opts = {});

   // 差分を文書に適用する（その場で変更）
   [[nodiscard]] error_ctx patch(
      generic& document, const patch_document& ops, patch_opts opts = {});

   // 差分を適用した新しい値を返す（元は変えない）
   [[nodiscard]] expected<generic, error_ctx> patched(
      const generic& document, const patch_document& ops, patch_opts opts = {});

   // JSON の文字列を直接受ける版
   [[nodiscard]] expected<patch_document, error_ctx> diff(
      std::string_view source_json, std::string_view target_json, diff_opts opts = {});

   [[nodiscard]] expected<std::string, error_ctx> patch_json(
      std::string_view document_json, std::string_view patch_json, patch_opts opts = {});
}
```

`diff` は「作る」、`patch` は「その場で適用」、`patched` は「新しい値を返す」です。ゲームのセーブデータで元を残したまま試したいときは `patched` が向きます。

### オプション {#patch-opts}

```cpp
namespace glz
{
   struct diff_opts
   {
      // 値が消えて別の場所に現れたとき、move を作る。既定: false
      bool detect_moves = false;

      // 同じ値が target に複数あるとき、copy を作る。既定: false
      bool detect_copies = false;

      // 配列で、最長共通部分列（LCS）を使う。既定: false（添字で比べる）
      bool array_lcs = false;
   };

   struct patch_opts
   {
      // add で、途中のオブジェクトや配列を作る。既定: false
      // RFC 6902 4.1 は、親が存在することを求める
      bool create_intermediate = false;

      // 失敗したら、全部の変更を元に戻す。既定: true
      // 元の文書の複製が要るので、O(n) の領域を使う
      bool atomic = true;
   };
}
```

`diff_opts` の 3 つはどれも既定で切れています。`move` と `copy` の検出はハッシュの費用が増えるからで（nlohmann/json の挙動に合わせてもいます）、配列は LCS（O(n×m)）より添字の比較（O(n)）が既定です。LCS が要る場面はまれというのが設計の判断です。

`patch_opts::create_intermediate` を `false` にしておくと親がない場所への `add` が失敗します。標準に従う挙動です。`atomic` を切ると途中までの変更が残ったまま失敗しますが、文書の複製が要らなくなり大きな文書でメモリを節約できます。

### 差分を作る（diff） {#diff}

`diff` は 2 つの値を再帰的に比べます。擬似コードで書くと次のとおりです。

```text
diff(source, target, path) -> operations:
    if source.type != target.type:
        return [replace(path, target)]            # 型が違えば、丸ごと置き換え

    switch source.type:
        case null, bool, number, string:
            if source != target:
                return [replace(path, target)]
            return []

        case object:
            ops = []
            for key in source.keys():             # source にだけあるキーは削除
                if key not in target:
                    ops.append(remove(path + "/" + escape(key)))
            for key in target.keys():
                child_path = path + "/" + escape(key)
                if key not in source:             # target にだけあるキーは追加
                    ops.append(add(child_path, target[key]))
                else:                             # 両方にあれば、再帰
                    ops.extend(diff(source[key], target[key], child_path))
            return ops

        case array:                               # 添字で比べる簡単な方式
            ops = []
            min_len = min(source.size(), target.size())
            for i in range(min_len):
                ops.extend(diff(source[i], target[i], path + "/" + str(i)))
            if target.size() > source.size():     # 長くなった分は追加
                for i in range(min_len, target.size()):
                    ops.append(add(path + "/" + str(i), target[i]))
            else:                                 # 短くなった分は、添字がずれないよう末尾から削除
                for i in range(source.size() - 1, min_len - 1, -1):
                    ops.append(remove(path + "/" + str(i)))
            return ops
```

配列の末尾から消すのは前から消すと後ろの添字が詰まり次の操作の場所がずれるからです。

#### JSON ポインターのエスケープ {#pointer-escape}

キーに `~` や `/` が入ると、そのままではパスの区切りと混ざります。RFC 6901 は `~` を `~0`、`/` を `~1` にして書くと決めています。

```cpp
// JSON ポインターのトークンのエスケープ
inline std::string escape_json_ptr(std::string_view token)
{
   std::string result;
   result.reserve(token.size());
   for (char c : token) {
      if (c == '~') result += "~0";
      else if (c == '/') result += "~1";
      else result += c;
   }
   return result;
}

// 元に戻す。不正な並び（末尾の "~"・"~2" など）はエラー
// RFC 6901: "~" の後ろは "0" か "1" でなければならない
inline expected<std::string, error_ctx> unescape_json_ptr(std::string_view token)
{
   std::string result;
   result.reserve(token.size());
   for (size_t i = 0; i < token.size(); ++i) {
      if (token[i] == '~') {
         if (i + 1 >= token.size()) {
            return unexpected(error_ctx{error_code::invalid_json_pointer});   // 末尾の ~
         }
         if (token[i + 1] == '0') { result += '~'; ++i; }
         else if (token[i + 1] == '1') { result += '/'; ++i; }
         else {
            return unexpected(error_ctx{error_code::invalid_json_pointer});   // ~2 など
         }
      }
      else {
         result += token[i];
      }
   }
   return result;
}
```

### 差分を適用する（patch） {#apply}

適用は操作を順に実行します。操作ごとの規則は次のとおりです。

```cpp
// add: path に値を入れる
// - path が配列の添字なら、その位置に挿入する
// - path がオブジェクトのキーなら、そのキーを設定する
// - path の末尾が "-" なら、配列の末尾へ追加する
// - 親が存在しなければならない（create_intermediate が立っていなければ）
error_ctx apply_add(generic& doc, sv path, const generic& value, const patch_opts& opts);

// remove: path の値を消す。path が存在しなければならない
error_ctx apply_remove(generic& doc, sv path);

// replace: 既存の path の値を置き換える。path が存在しなければならない
error_ctx apply_replace(generic& doc, sv path, const generic& value);

// move: from から取り除いて path へ入れる（remove(from) + add(path, 取り除いた値) と同じ）
// - from が存在しなければならない
// - 値を自分自身の中へ動かせない（from が path の接頭辞だと失敗）
error_ctx apply_move(generic& doc, sv from, sv path, const patch_opts& opts);

// copy: from の値を path へ複製する（add(path, get(from)) と同じ）。from が存在しなければならない
error_ctx apply_copy(generic& doc, sv from, sv path, const patch_opts& opts);

// test: path の値が期待と等しいか調べる。等しくない・path がなければエラー
error_ctx apply_test(const generic& doc, sv path, const generic& expected);
```

`test` は更新の**前提を確かめる**操作です。たとえば「版が 3 なら HP を変える」というときに先頭へ `test` を置けば、版がずれていたとき全体が失敗します。

原子的な適用は実行の前に文書を複製し、失敗したら複製へ戻します。

```cpp
error_ctx patch(generic& document, const patch_document& ops, patch_opts opts)
{
   if (opts.atomic) {
      generic backup = document;                    // 戻す用の複製。O(n) の領域が要る

      for (size_t i = 0; i < ops.size(); ++i) {
         auto ec = apply_operation(document, ops[i], opts);
         if (ec) {
            document = std::move(backup);           // 失敗したので元に戻す
            ec.operation_index = i;                 // どの操作で失敗したかを入れる
            return ec;
         }
      }
   }
   else {
      for (size_t i = 0; i < ops.size(); ++i) {
         auto ec = apply_operation(document, ops[i], opts);
         if (ec) {
            ec.operation_index = i;                 // 戻さない。途中までの変更は残る
            return ec;
         }
      }
   }
   return {};
}
```

RFC 6902 は最初のエラーで中止することを求めています。設計では失敗した操作の番号をエラーに入れる点が加えられています。

### 補助の関数 {#helpers}

設計文書は `glz::generic` 用に次の補助の関数が要ると書いています。すでにある JSON ポインターの機能（`navigate_to`・`seek`・`glz::get`・`glz::set`）を再利用する方針です。

```cpp
namespace glz
{
   // 親まで進んで、最後のキー（添字）を得る
   expected<std::pair<std::reference_wrapper<generic>, std::string>, error_ctx>
   navigate_to_parent(generic& root, sv json_ptr);

   // JSON ポインターの位置に値を入れる。親が存在しなければならない（create_intermediate でなければ）
   error_ctx insert_at(generic& root, sv path, generic value, bool create_intermediate = false);

   // JSON ポインターの位置の値を消して、その値を返す。なければエラー
   expected<generic, error_ctx> remove_at(generic& root, sv path);

   // generic の深い等価比較
   bool equal(const generic& a, const generic& b);
}
```

### エラーコード {#patch-errors}

設計では `error_code` に次のエラーコードが足されます。

| コード | 意味 |
| --- | --- |
| `invalid_json_pointer` | 不正な JSON ポインター（末尾の `~`・`~2`） |
| `patch_test_failed` | `test` の値が合わない |
| `patch_path_not_found` | remove・replace・test の path がない |
| `patch_from_not_found` | move・copy の `from` がない |
| `patch_invalid_array_index` | 配列の添字が範囲外か不正 |
| `patch_move_into_self` | 値を自分自身の中へ動かそうとした |
| `patch_invalid_operation` | 未知の操作の種類 |
| `patch_missing_value` | add・replace・test に `value` がない |
| `patch_missing_from` | move・copy に `from` がない |

エラーには失敗した操作の番号・原因になった path・`test` の失敗なら期待した値と実際の値が入ることを、設計は求めています。

### 試験の方針 {#patch-tests}

設計文書は試験の方針も書いています。各操作の単体、`patch(source, diff(source, target))` が `target` になる往復、公式の [json-patch-tests](https://github.com/json-patch/json-patch-tests)、そして端の場合です。端の場合には空の文書、入れ子、特殊文字のキー、`-` の添字（末尾への追加）、不正なポインター（`"/a~"`・`"/a~2b"`・`"//a"`・`"a/b"`）、型の不一致（文字列への add など）、Unicode のキー（`{"日本語": 1}`）、ルート（`""`）、配列の添字の端（負・先頭が 0 の `"/01"`・範囲外）、自己参照（`from` が `path` の接頭辞）が挙がっています。

例は次のような形です。

```cpp
ut::test("diff replace primitive") = [] {
   auto source = glz::read_json<glz::generic>(R"({"a": 1})");
   auto target = glz::read_json<glz::generic>(R"({"a": 2})");

   auto patch = glz::diff(*source, *target);
   ut::expect(patch.has_value());
   ut::expect(patch->size() == 1);                                   // 操作は 1 つ
   ut::expect((*patch)[0].op == glz::patch_op_type::replace);
   ut::expect((*patch)[0].path == "/a");
};

ut::test("remove operation serialization") = [] {
   glz::patch_op op{};
   op.op = glz::patch_op_type::remove;
   op.path = "/foo";                                                 // value と from は nullopt

   auto json = glz::write_json(op);
   ut::expect(json == R"({"op":"remove","path":"/foo"})");           // nullopt は出力されない
};
```

### 計算量 {#patch-complexity}

設計文書の見積もりはオブジェクトの `diff` が時間 O(n + m)、配列の `diff` が O(max(n, m))、領域はどちらも差分の大きさ d に比例、`patch` が時間 O(p × log n) で、領域は非原子的なら O(1)、原子的なら O(n)、です（n・m は文書の大きさ p は差分の大きさ）。原子的な適用は全体の複製を使うので、メモリが問題なら `atomic = false` にできます。

### 設計の判断 {#patch-decisions}

配列の差分を添字で比べるのは、O(n) で済み LCS（O(n×m)）が要る場面がまれだからです。`move`・`copy` の検出を既定で切るのは、ハッシュの費用がかかり nlohmann/json と同じ挙動にそろえるためです。差分の形式を配列だけにするのは、RFC 6902 が配列の形だけを定めているからです。エラーで即中止なのは RFC が最初のエラーでの中止を求めるからです。`create_intermediate` が既定で `false` なのは RFC が親の存在を求めるからです。

将来の拡張としてはコンパイル時の構造体の差分（Glaze のリフレクションを使う）、巨大な文書のストリーミング適用、逆向きの差分も同時に作る双方向の `diff`、3 方向のマージのための衝突検出が挙がっています。

## JSON Merge Patch（RFC 7386） {#merge-patch}

### アルゴリズム {#merge-algorithm}

Merge Patch の規則は短く、RFC 7386 の 2 節が擬似コードで定めています。

```text
define MergePatch(Target, Patch):
  if Patch is an Object:
    if Target is not an Object:
      Target = {}                      # 中身は捨てて、空のオブジェクトにする
    for each Name/Value pair in Patch:
      if Value is null:
        if Name exists in Target:
          remove the Name/Value pair from Target     # null は「削除」
      else:
        Target[Name] = MergePatch(Target[Name], Value)   # 再帰
    return Target
  else:
    return Patch                       # オブジェクトでなければ、丸ごと置き換え
```

意味は 5 つです。オブジェクトは再帰的に重なります。`null` はそのキーを消します。配列は丸ごと置き換わり要素だけを直す方法はありません。パッチがオブジェクトでなければ、対象は丸ごと置き換わります。対象がオブジェクトでなくパッチがオブジェクトなら対象は空のオブジェクトから始まります。

例を見ます。

```text
対象:   {"tags": ["a", "b", "c"]}
パッチ: {"tags": ["x", "y"]}
結果:   {"tags": ["x", "y"]}        ← 配列は丸ごと置き換え

対象:   {"a": 1, "b": 2}
パッチ: 42
結果:   42                          ← パッチがオブジェクトでないので、全体が置き換わる
```

### API {#merge-api}

```cpp
namespace glz
{
   // 対象をその場で変更する
   [[nodiscard]] error_ctx merge_patch(generic& target, const generic& patch);

   // 新しい値を返す（対象は変えない）
   [[nodiscard]] expected<generic, error_ctx> merge_patched(
      const generic& target, const generic& patch);

   // 文字列を受ける版
   [[nodiscard]] error_ctx merge_patch(generic& target, std::string_view patch_json);

   [[nodiscard]] expected<std::string, error_ctx> merge_patch_json(
      std::string_view target_json, std::string_view patch_json);

   [[nodiscard]] expected<generic, error_ctx> merge_patched(
      std::string_view target_json, std::string_view patch_json);

   // source を target にするパッチを作る。
   // target に明示的な null があると、削除と解釈されるので、完全には往復できない
   [[nodiscard]] expected<generic, error_ctx> merge_diff(
      const generic& source, const generic& target);

   // 文字列版。JSON の文字列を返す
   [[nodiscard]] expected<std::string, error_ctx> merge_diff_json(
      std::string_view source_json, std::string_view target_json);
}
```

構造体にも使えます（設計文書の「実装済み」の節）。リフレクションで型つきの構造体に部分更新を適用できます。

```cpp
template <class T>
error_ctx merge_patch(T& target, const generic& patch);

template <class T>
error_ctx merge_patch(T& target, std::string_view patch_json);

template <class T>
expected<T, error_ctx> merge_patched(const T& target, const generic& patch);

template <class T>
expected<generic, error_ctx> merge_diff(const T& source, const T& target);

template <class T>
expected<std::string, error_ctx> merge_diff_json(const T& source, const T& target);
```

ゲームの設定の構造体を「変えたいキーだけを書いた JSON」で更新する、といった使い方ができます（これは筆者の例です）。

### 実装の中身 {#merge-impl}

設計文書にある再帰の実装です。深さの上限で悪意のある深い入れ子から守ります。

```cpp
namespace glz::detail
{
   inline error_ctx apply_merge_patch_impl(
      generic& target,
      const generic& patch,
      uint32_t depth = 0
   )
   {
      if (depth >= max_recursive_depth_limit) [[unlikely]] {      // 上限は 256
         return error_ctx{error_code::exceeded_max_recursive_depth};
      }

      if (patch.is_object()) {
         if (!target.is_object()) {
            target.data = generic::object_t{};                     // 対象を空のオブジェクトにする
         }

         auto& target_obj = target.get_object();
         const auto& patch_obj = patch.get_object();

         for (const auto& [key, value] : patch_obj) {
            if (value.is_null()) {
               target_obj.erase(key);                              // null は、キーの削除
            }
            else if (value.is_object()) {
               // オブジェクトは再帰。try_emplace で、検索を 1 回に抑える
               auto [it, inserted] = target_obj.try_emplace(key, generic{});
               auto ec = apply_merge_patch_impl(it->second, value, depth + 1);
               if (ec) { return ec; }
            }
            else {
               target_obj[key] = value;                            // オブジェクトでなければ、そのまま代入
            }
         }
      }
      else {
         target = patch;                                           // オブジェクトでなければ、全体を置き換え
      }

      return {};
   }
}
```

差分を作る `merge_diff` は型が違うか source がオブジェクトでなければ、target をそのままパッチにします。両方がオブジェクトなら source にだけあるキーに `null`（削除）を target にだけあるキーとその値を、両方にあって違うものは再帰（または置き換え）を書きます。等しいキーは書きません。

### null の限界 {#merge-null}

Merge Patch には避けられない限界があります。パッチの `null` は「削除」の意味なので、**値を `null` にする**ことができません。RFC 7386 はこれを承知の上で、「明示的な `null` を使わず主にオブジェクトで構成された JSON の変更を表すのに向く」と書いています。

設計文書の試験はこの限界を確かめています。`{"a": 1}` を `{"a": null}` にする `merge_diff` が作るパッチは `{"a": null}` ですが、これを適用すると `a` は **`null` になるのではなく、消えます**。明示的な `null` が要るなら JSON Patch を使います。

### エラーと安全 {#merge-errors}

Merge Patch はパスの欠落や型の不一致で失敗しません。アルゴリズムが全部の場合を処理するからです。起こりうるエラーは 2 つだけです。文字列を受ける版で JSON が不正なとき（`parse_error`）と再帰が深さの上限（256）を超えたとき（`exceeded_max_recursive_depth`）です。

スレッド安全の面では別々の対象の文書への呼び出しなら安全です。同じ `generic` を同時に変更するなら外から排他制御します。`patch` の引数は読み取り専用なので、スレッドで共有できます。

### 試験の例 {#merge-tests}

RFC 7386 の付録 A の例も試験に入っています。対象とパッチ、期待する結果は次のとおりです。

```text
対象:
{ "title": "Goodbye!",
  "author": { "givenName": "John", "familyName": "Doe" },
  "tags": ["example", "sample"],
  "content": "This will be unchanged" }

パッチ:
{ "title": "Hello!",
  "phoneNumber": "+01-123-456-7890",
  "author": { "familyName": null },
  "tags": ["example"] }

結果:
{ "title": "Hello!",
  "author": { "givenName": "John" },
  "tags": ["example"],
  "content": "This will be unchanged",
  "phoneNumber": "+01-123-456-7890" }
```

`title` は置き換わり `author.familyName` は `null` で消え `tags` は配列が丸ごと置き換わり `content` は触れられず、`phoneNumber` は追加されます。

### HTTP との組み合わせ {#merge-http}

Merge Patch の MIME タイプは `application/merge-patch+json` です（RFC 7386 の 3 節）。設計文書の「将来の拡張」には HTTP クライアントの `patch` との統合が例として挙がっています（[Glaze：HTTP クライアント](glaze-http-client.md)）。

```cpp
// 設計文書にある、HTTP クライアントとの連携の案
auto response = client.patch(url, merge_patch_document, {
   {"Content-Type", "application/merge-patch+json"}
});
```

ほかの将来の案として型が変わる更新を拒否する `strict_types` の検証オプションと `null` を値として扱う `preserve_nulls`（標準にない拡張で、そう明記すべきだと設計文書は書いています）が挙がっています。

## よくあるミス

??? failure "Merge Patch で null を入れたつもりが、キーが消える"
    **原因**: Merge Patch では `null` は「削除」。値を `null` にする手段がない。
    **対処**: 明示的な `null` が要るなら JSON Patch の `replace` か `add` を使う。

??? failure "Merge Patch で配列の 1 要素だけ直したつもりが、配列が全部入れ替わる"
    **原因**: 配列は丸ごと置き換わる。
    **対処**: 要素の操作が要るなら JSON Patch（添字のパス）を使う。または、配列の全体を送る。

??? failure "JSON Patch の add が失敗する"
    **原因**: 親のオブジェクトや配列が存在しない。RFC は親の存在を求める。
    **対処**: 先に親を `add` する。または `create_intermediate = true`（標準にない動き）。

??? failure "patch が失敗したのに、途中まで変わっている"
    **原因**: `atomic = false` にしている。途中までの変更は戻らない。
    **対処**: 原子的な適用（既定）を使う。メモリの都合で切るなら失敗の扱いを自分で決める。

??? failure "キーに / や ~ を含むパスが効かない"
    **原因**: JSON ポインターのエスケープをしていない。
    **対処**: `/` は `~1`、`~` は `~0` に直す。

## これだけ覚える

- 差分を送るための 2 つの標準。表現力は JSON Patch、簡単さは Merge Patch。
- Merge Patch は `null` が削除、配列は丸ごと置き換え。`null` を値にしたいなら JSON Patch。
- JSON Patch は 6 つの操作（add・remove・replace・move・copy・test）。既定で原子的に適用される。
- `diff` と `merge_diff` で差分を作り `patch` と `merge_patch` で適用する。
- このページは設計文書を読んだもの。実際の API はヘッダーで確かめる。

## 関連ページ

- [Glaze](glaze.md)
- [Glaze：JSON の詳細](glaze-json.md)
- [Glaze：HTTP クライアント](glaze-http-client.md)
- [Glaze：RPC・HTTP・性能](glaze-network.md)

## 参考資料

Glaze の公式リポジトリ（<https://github.com/stephenberry/glaze>、v9.1.0 の時点）の次の**設計文書**を全部読んで書きました。

- `docs/design/json_patch_rfc6902.md`
- `docs/design/json_merge_patch_rfc7386.md`

規格そのもの（[RFC 6902](https://datatracker.ietf.org/doc/html/rfc6902)・[RFC 7386](https://datatracker.ietf.org/doc/html/rfc7386)・[RFC 6901](https://datatracker.ietf.org/doc/html/rfc6901)）は、設計文書が引く範囲でしか読んでいません。ユーザー向けの `json-patch.md` と `json-merge-patch.md` は読んでいません（解説していません）。設計文書は実装の前の案を含むため、関数の名前・引数・エラーコードは実際の v9.1.0 と違う可能性があります。サンプルコードは設計文書の例を日本語のコメントつきで写したもので、**このサイトではコンパイルしていません**。「ゲームの設定の構造体を更新する」例は、公式にない筆者の想像です。
