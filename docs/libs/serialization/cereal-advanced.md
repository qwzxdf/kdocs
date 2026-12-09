---
title: cereal 詳細（アーカイブ・ポインタ・継承・登録・PIMPL・Boost からの移行）
tags:
  - 外部ライブラリ
  - シリアライズ
---

# cereal 詳細（アーカイブ・ポインタ・継承・登録・PIMPL・Boost からの移行）

<div class="page-badges" markdown>
<span class="ver ver-11">C++11〜</span>
`#include <cereal/cereal.hpp>`
</div>

cereal の基本は型に `serialize` を 1 つ書いて、`ar(a, b, c)` と呼ぶだけです。ところが、ゲームのセーブデータを本気で作ると、次々に困りごとが出てきます。出力したのに XML のファイルが空になる。基底クラスのポインターで持った敵の種類が、読み込み後に消える。ポインターが循環していて保存中にスタックが溢れる。DLL に分けたら型が登録されない。ヘッダーを汚さずに内部のデータを保存したい。

このページは cereal 公式ドキュメント（uscilab.github.io/cereal）の「Serialization Archives」「Serialization Functions」「Pointers and References」「Inheritance」「Polymorphism」「Archive Specialization」「Thread Safety」「PIMPL Idiom」「Transitioning From Boost」を読んで、本編のページ（[cereal](cereal.md)）に無い項目や詳しい規則をまとめたものです。コードは公式ドキュメントのサンプルを参考に書いたもので、このサイトではコンパイルして確かめていません。標準ライブラリの型の完全な一覧は公式の Doxygen（STL Support のグループ）に載っています。ここでは再現していません。

!!! tip "ポイント"
    アーカイブはスコープを閉じて破棄したときに初めて確実に書き出されます。ポインターは `std::shared_ptr` と `std::unique_ptr` だけで、同じオブジェクトは 1 回しか保存されません。基底クラスのポインターで保存する型は `CEREAL_REGISTER_TYPE` で登録し、Windows の DLL では登録をヘッダーに書きます。

!!! info "このページを読む前に"
    [cereal](cereal.md)（`serialize`・アーカイブ・バージョンの基本）を先に読んでください。

## アーカイブの性質を詳しく

### 出力は破棄されるまで確定しない

アーカイブは `std::ostream` へ書き `std::istream` から読みます。ファイルでもメモリ上のストリームでも使えます。公式ドキュメントは**アーカイブは破棄されたときに初めて、書き出しが保証される**と書いています。特に XML はメモリ上に木を作って、破棄のときに書き出すのでアーカイブが生きている間は、ファイルが空のままです。

```cpp
#include <fstream>

#include <cereal/archives/json.hpp>

void Save(const GameState& state) {
  std::ofstream file("save.json");
  {
    cereal::JSONOutputArchive ar(file);  // この波括弧が、書き出しの範囲
    ar(CEREAL_NVP(state));               // JSON は NVP（名前つきの値）でキーが付く
  }                                      // ← ここでアーカイブが破棄され、JSON が閉じて書き出される
  // 波括弧を外して同じスコープで読み戻すと、閉じ括弧が足りないファイルを読むことになる
}
```

アーカイブを必ず中括弧の中で作る（RAII）のは、このためです。ファイルに書き出したあとに別のアーカイブで同じファイルを読む処理を同じ関数に書くときは、書き出しのアーカイブを先に破棄してからにします。

cereal は長期保存のための形式ではありません。**保存したときと同じ版の cereal で読む**ことが前提で、版が違うデータを読んでもエラーになる保証はありません。データの中の版情報も最小限しか入っていません（クラスごとのバージョン番号は別です）。

### バイナリとポータブルバイナリ

`BinaryOutputArchive` は一番小さく速い形式です。値だけを書き名前つきの値（NVP）の名前は無視されます。ただし、**エンディアンを保存しません**。リトルエンディアンの PC で書いたデータをビッグエンディアンのコンピューターで読むと、値が壊れます。異なる環境で共有するデータには `PortableBinaryOutputArchive` を使います（少し遅く、少し大きくなります）。`std::fstream` で保存するときは `std::ios::binary` を指定します。指定しないと Windows が改行の変換を行って、データを壊します。

### XML

XML アーカイブは RapidXML を使います。NVP の名前をノード名にし、名前のない値は自動的に名前が付きます。動的なコンテナー（`std::vector` など）は要素数を記録しないため、読み込む前に XML を手で編集して、要素を足せます。固定長のコンテナーは足せません。型名を付けたり浮動小数点の精度を変えたりする設定もできます。既定の精度は `double` に収まる最大の桁数です。バイナリデータを base64 で明示的に書くには、`saveBinaryValue` と `loadBinaryValue` を使います。

### JSON

JSON アーカイブは RapidJSON を使います。動的なコンテナーは配列に固定長のコンテナーはオブジェクトになります。配列の要素は足せますがオブジェクトには足せません。値は編集できます。多くの数値型は数値として書かれますが、`long long`・`unsigned long long`・`long double` は精度を保つため**文字列として**書かれます。JSON を他のツール（Python など）で読むとき 64 ビット整数が文字列になっているのは、このためです。

### 名前の順番が違うデータを読む（XML と JSON）

テキストのアーカイブは既定ではドキュメントの順番に読みます。ところが、NVP の名前が次に期待している名前と合わないとき cereal は、現在のノードの階層からその名前を探します。見つかったらそこへ移って読み続けます。見つからないと例外を投げます。これを利用すると手で並べ替えた JSON でも読めます。ただし、読み込んだ位置からはまた順番どおりに読み進めるため、飛んだあとの順番に注意が必要です。

## 保存関数の書き方の規則

保存関数の書き方は内部（メンバー）と外部（メンバーでない関数テンプレート）、および `serialize` 1 つか `load` と `save` の組かで選びます。公式ドキュメントは `serialize` を優先し、読み込み中にメモリを確保するなど保存と読み込みで処理が違うときだけ分けるように勧めています。cereal は存在する方を自動で選びどれを使うか決められないときは、コンパイル時に失敗します。

`save` は `const` のメンバー関数か `const` 参照を取る関数でなければなりません。`const` でないと `static_assert` で止まります。外部の関数はその型と同じ名前空間か `cereal` 名前空間に置きます。

### private のメンバーに触る

`private` や `protected` の関数でもクラスで `cereal::access`（`<cereal/access.hpp>`）を `friend` にすれば呼べます。`load` と `save` の組にも同じです。

```cpp
#include <cereal/access.hpp>

class Player {
 public:
  explicit Player(int hp) : hp_(hp) {}

 private:
  friend class cereal::access;  // cereal が private の serialize を呼べるようにする
  template <class Archive>
  void serialize(Archive& ar) { ar(hp_); }

  int hp_ = 0;
};
```

### save_minimal と load_minimal

型を 1 つの算術値か `std::string` だけで表せるなら `save_minimal` と `load_minimal` を使えます。アーカイブは `const&` で受け取ります。`load_minimal` は `save_minimal` が返した型の `const&` を受け取ります。主な目的は XML や JSON のような人が読む形式を簡単にすることです。公式ドキュメントの JSON の例では、最小の値が内部のノードなしでそのまま書かれます。ID や色のような型に向いています。

### クラスごとのバージョン

どの書き方でも関数に `std::uint32_t const version` の引数を足すとバージョンを受け取れます。`load` と `save` に分けるなら両方に付けます。番号は `CEREAL_CLASS_VERSION(型, 番号)` で決めます。このマクロを書かないとバージョンつきの関数は 0 を保存し、バージョン情報は書かれません。バージョンつきの関数を持たない型にマクロだけ書いても、何も保存されません。

バージョンなしで保存したデータをバージョンつきの関数で読むことはできません。逆も同じです。公式ドキュメントは食い違ったまま読むとデータが壊れたりクラッシュしたりすると警告しています。**あとから** `version` 引数を足すと古いデータが読めなくなる点に注意してください。最初から付けておくのが安全です。

### 継承した関数のあいまいさ

基底クラスの保存関数は派生クラスに継承されます。基底が `serialize`、派生が `load` と `save` の組を持つとあいまいで `static_assert` が出ます。基底の `serialize` を `private` にしても、`cereal::access` を `friend` にしているなら解決しません。どれを使うか `cereal::specialize<Archive, T, cereal::specialization::member_load_save>` を特殊化して明示します。全アーカイブに効かせるならグローバルスコープで `CEREAL_SPECIALIZE_FOR_ALL_ARCHIVES` を使います。

型はアクセスできる既定コンストラクターを持つ必要があります。持たない型は次のポインターの節の `load_and_construct` を使います。

### アーカイブごとに処理を変える

アーカイブの種類で処理を変えたいときは、関数のテンプレートを制限します。`<cereal/details/traits.hpp>` に道具があります。`EnableIf` と `DisableIf` は渡した条件がすべて真のときにオーバーロードを有効または無効にします。`is_text_archive` はアーカイブが `TextArchive` の印を持つか調べます（JSON と XML は持っています）。`is_same_archive` はラッパーと `const` を外して比べます。`strip_minimal` は `save_minimal` などのメタプログラミングで、生のテンプレート引数の代わりに使います。cereal が型を包むことがあるためです。

```cpp
// テキストのアーカイブ（JSON・XML）以外のときだけ有効にする。バイナリ向けの別の書き方に使える
template <class Archive>
cereal::DisableIf<cereal::traits::is_text_archive<Archive>::value>
save(Archive& ar, const Particle& p) {
  ar(cereal::binary_data(&p, sizeof(p)));  // バイナリならメモリをそのまま書く
}
```

特殊化はテンプレートの関数より優先されます。ただし、cereal の既定のテンプレートより優先されるには、少なくとも 1 つのテンプレート引数を明示的に特殊化する必要があります。特定のアーカイブ向けに書くときはテンプレート引数ではなく、`cereal::XMLOutputArchive&` のようにアーカイブの型を書いた `save` と `load` を `cereal` 名前空間に置きます。この目的では `serialize` を使いません（保存と読み込みの両方を 1 つの関数で扱うため、分けにくい）。

## ポインターと参照

cereal が扱えるのは `<memory>` のスマートポインター（`std::shared_ptr`・`std::unique_ptr`・`std::weak_ptr`）と `std::enable_shared_from_this` です。`<cereal/types/memory.hpp>` を include します。**生のポインターと参照はサポートされません**。`std::auto_ptr` も `std::shared_ptr` のエイリアシングコンストラクターも対象外です。

公式ドキュメントが挙げる理由は生のポインターを許すと同じオブジェクトを 2 回保存しないために、すべてのオブジェクトの追跡が必要で、実行時の負荷と複雑さが大きいからです。生のポインターが指すデータをどう扱うかは、利用者が決めます。ゲームなら ID やハンドルで持つのが普通です。

同じオブジェクトを指す複数の `std::shared_ptr` や `std::weak_ptr` は、1 つのアーカイブの中でデータが 1 回だけ保存され読み込みでも余計な確保がされません。内部の仕組みは `shared_ptr` がポインターごとに ID を保存し（最上位ビットが、最初に出てきた印）、`unique_ptr` は 1 バイトの有効フラグだけを保存します。

### 既定コンストラクターの無い型（load_and_construct）

スマートポインターで読み込む型が、既定のコンストラクターを持たないとき `load_and_construct` が必要です。静的なメンバー関数、または `cereal::LoadAndConstruct` の特殊化で書きます。cereal がメモリを確保して、`construct` オブジェクトを渡すのでそこから自分のコンストラクターを呼びます。

```cpp
struct Monster {
  Monster(int id, int hp) : id_(id), hp_(hp) {}  // 既定コンストラクターが無い

  template <class Archive>
  void serialize(Archive& ar) { ar(id_, hp_); }   // 保存側は、普通の serialize

  // 読み込み側。cereal が確保した領域に、construct でコンストラクターを呼んで作る
  template <class Archive>
  static void load_and_construct(Archive& ar, cereal::construct<Monster>& construct) {
    int id, hp;
    ar(id, hp);            // 先にデータを読み
    construct(id, hp);     // そのデータでコンストラクターを呼ぶ
  }

  int id_ = 0;
  int hp_ = 0;
};
```

### defer（深い構造・循環構造）

グラフのような深い構造や循環した構造をポインターでたどると、再帰が深くなってスタックを使い切ることがあります。ポインターを `cereal::defer` で包むとその保存を後回しにできアーカイブごとに 1 回、`serializeDeferments()` を呼んでまとめて処理します。

## 継承した型を保存する

### base_class

派生クラスの `serialize` の中で基底クラスのデータを保存するには、`cereal::base_class<Base>(this)` を使います（`<cereal/types/base_class.hpp>`）。基底の `serialize` を直接呼ばないのは、基底がどの書き方（`serialize` か `save` と `load` の組か）でも対応するためです。`static_cast` を使わないのは基底が抽象クラスのときに失敗するためです。

```cpp
struct Derived : Base {
  int y = 0;
  template <class Archive>
  void serialize(Archive& ar) {
    ar(cereal::base_class<Base>(this), y);  // 基底のデータを先に、次に自分のデータ
  }
};
```

### 仮想継承とダイヤモンド継承

基底が仮想継承されているなら `cereal::virtual_base_class<Base>(this)` を使います。cereal がどの基底のオブジェクトを保存したかを追跡して、1 度だけ保存します。普通の `base_class` では同じ基底が複数の経路に現れると、データが重複します。

公式ドキュメントのダイヤモンドの例では、`Left` と `Right` が `Base` を仮想継承し、`Derived` が `Left` と `Right` を仮想継承します。それぞれが `virtual_base_class` で基底を保存すると、`Base` の `x` も 1 回だけ保存されます。この例では `Base` の `serialize` を**メンバーでない関数**として書いています。2 つの経路から到達する基底の関数を派生クラスからメンバーとして呼ぶことができないためです。

## ポリモーフィズム（基底クラスのポインターで保存する）

基底クラスの `std::shared_ptr<Base>` や `std::unique_ptr<Base>` に派生クラスのオブジェクトを入れて保存するには、型を登録します。`<cereal/types/polymorphic.hpp>` を include し派生クラスごとに `CEREAL_REGISTER_TYPE(Derived)` を書きます。基底クラスの登録は要りません。型名を別の名前で保存したいなら `CEREAL_REGISTER_TYPE_WITH_NAME(Derived, "名前")` を使います。

基底クラスを `cereal::base_class` で保存していれば、派生から基底への関係は自動で分かります。そうでない場合（純粋仮想で保存するデータがない基底など）は `CEREAL_REGISTER_POLYMORPHIC_RELATION(Base, Derived)` で、関係を教えます。

```cpp
#include <cereal/archives/binary.hpp>     // 先に、使うアーカイブを include する
#include <cereal/types/memory.hpp>
#include <cereal/types/polymorphic.hpp>

struct Enemy {
  virtual ~Enemy() = default;
  virtual void Update() = 0;
  template <class Archive> void serialize(Archive&) {}   // 保存するデータが無い抽象の基底
};

struct Slime : Enemy {
  int hp = 10;
  void Update() override {}
  template <class Archive>
  void serialize(Archive& ar) { ar(cereal::base_class<Enemy>(this), hp); }
};

CEREAL_REGISTER_TYPE(Slime)                                  // 派生クラスの登録
CEREAL_REGISTER_POLYMORPHIC_RELATION(Enemy, Slime)           // base_class を使っていれば、省略できる
```

### 登録の置き場所と順番

登録はヘッダーに書く方法とソースファイルに書く方法があります。ヘッダーに書くとどんな状況でも動きますが、そのヘッダーを include する全員に cereal のヘッダー（特にアーカイブ）を include させることになります。ソースファイルに書くと cereal の include を隠せて、翻訳単位ごとに違うアーカイブで登録し直せます。ただし、別の翻訳単位から明示的に参照しないとその型が初期化されないことがあります。その場合は `CEREAL_REGISTER_DYNAMIC_INIT` と `CEREAL_FORCE_DYNAMIC_INIT` を使います。

**アーカイブのヘッダーは `CEREAL_REGISTER_TYPE` より前に include する**必要があります。後から include したアーカイブは、その型と結びつかず保存するときに実行時エラーになります。

### Windows の DLL

Windows で動的ライブラリ（DLL）を作るときは、**登録をヘッダーファイルに書く**必要があります。ソースファイルの登録は DLL の外では行われないためです。Linux と macOS ではこの問題はないと公式ドキュメントに書かれています。

## スレッドから使う

1 つのアーカイブには同時に 1 つのスレッドしか触れません。cereal はアーカイブへのアクセスが順番に行われることを前提にしていて、そうでなければ未定義動作になります。複数のアーカイブを別々のスレッドで同時に使うには、`CEREAL_THREAD_SAFE` が必要です。

cereal はポリモーフィズムとバージョンの情報をグローバルなオブジェクトで管理しています。既定ではロックしません。`CEREAL_THREAD_SAFE` を 0 以外にするとこれらがロックで守られます。代償はミューテックスの負荷です。

```cpp
// すべての cereal ヘッダーより前に、すべての翻訳単位で定義する
#define CEREAL_THREAD_SAFE 1
#include <cereal/cereal.hpp>
```

一部の翻訳単位だけで定義しても、効果がありません。`<cereal/macros.hpp>` の既定値を変えるか CMake の `THREAD_SAFE` オプションを使うと手で定義せずに済みます。

## PIMPL を保存する

PIMPL（実装を `std::unique_ptr<Impl>` の後ろに隠す書き方）の型も cereal で保存できます。公式ドキュメントの規則は 2 つです。保存関数は PIMPL のクラスが宣言されたあとに定義します。使うアーカイブの種類ごとに保存関数を**明示的にインスタンス化**します。

ヘッダーでは実装クラスを前方宣言し、`serialize` を宣言だけして定義は書きません。

```cpp
// widget.hpp
#include <memory>
#include <cereal/access.hpp>

class Widget {
 public:
  Widget();
  ~Widget();   // Impl が完全な型の場所（widget.cpp）で定義する

 private:
  int id_;
  class Impl;                    // 前方宣言
  std::unique_ptr<Impl> impl_;

  friend class cereal::access;
  template <class Archive>
  void serialize(Archive& ar);   // 定義はソースファイルに書く
};
```

ソースファイルに実装クラスの `save` と `load`、`serialize` の定義を書き最後に使うアーカイブごとにインスタンス化します。

```cpp
// widget.cpp
#include "widget.hpp"
#include <cereal/types/memory.hpp>
#include <cereal/archives/json.hpp>

class Widget::Impl {
 public:
  double ratio = 2.5;
 private:
  friend class cereal::access;
  template <class Archive> void save(Archive& ar) const { ar(CEREAL_NVP(ratio)); }
  template <class Archive> void load(Archive& ar) { ar(CEREAL_NVP(ratio)); }
};

template <class Archive>
void Widget::serialize(Archive& ar) { ar(CEREAL_NVP(id_), CEREAL_NVP(impl_)); }

Widget::Widget() : id_(1), impl_(new Impl()) {}
Widget::~Widget() = default;

// ソースファイルにあるテンプレートは、ここで明示的に作らないと、リンクエラーになる
template void Widget::Impl::save<cereal::JSONOutputArchive>(cereal::JSONOutputArchive&) const;
template void Widget::Impl::load<cereal::JSONInputArchive>(cereal::JSONInputArchive&);
// serialize は 1 つの関数でも、出力側と入力側の両方のインスタンス化が必要
template void Widget::serialize<cereal::JSONOutputArchive>(cereal::JSONOutputArchive&);
template void Widget::serialize<cereal::JSONInputArchive>(cereal::JSONInputArchive&);
```

別のアーカイブ（たとえば `BinaryOutputArchive`）でも使うなら同じように追加します。忘れるとリンクエラーになります。JSON の出力では `unique_ptr` の中身が、`ptr_wrapper` の下に `valid` と `data` として書かれます。

## Boost.Serialization からの移行

公式ドキュメントが挙げる違いを整理します。cereal はメタデータを最小限しか保存しません（Boost は既定でライブラリの版と型情報を保存します）。cereal はヘッダーだけで使えリンクするものがありません。標準ライブラリをほぼ全部そのまま扱え `<memory>`・`<tuple>`・unordered 系のコンテナーも対応しています。生のポインターは扱いません。`static_assert` で間違いを分かりやすく報告します。

書き方の面では `ar(a, b)` の `()` を推奨しますが、Boost 式の `&`・`<<`・`>>` も使えます。`boost::serialization::access` は `cereal::access` に `BOOST_CLASS_VERSION` は `CEREAL_CLASS_VERSION` に変わります。バージョン引数の型は `std::uint32_t` で、cereal ではバージョンは任意なので、ほとんどの関数が省略します。`BOOST_SERIALIZATION_SPLIT_MEMBER` に当たるものはなく `save` と `load` の組を書けば、cereal が見つけます。小さなプロジェクトならアーカイブを cereal に変えて、`friend` とバージョンのマクロを直すだけで移れます。

## 注意点（よくあるミス）

??? failure "ファイルへの保存が空、または閉じていない"
    アーカイブが生きている間は出力が確定しません。必ず波括弧で範囲を区切り閉じてから読み戻します。XML は特に破棄のときにまとめて書かれます。

??? failure "派生クラスの型が、読み込み後に消える・実行時エラー"
    `CEREAL_REGISTER_TYPE` を書き忘れているかアーカイブの include より前に書いています。アーカイブの `#include` を登録より先に書いてください。DLL に分けたなら登録はヘッダーに書きます。

??? failure "別の PC で読んだら数値がでたらめ"
    `BinaryOutputArchive` はエンディアンを保存しません。異なる CPU 間で共有するデータには、`PortableBinaryOutputArchive` を使います。`std::ofstream` には `std::ios::binary` も付けます。

??? failure "バージョンの引数を後から足して、古いセーブが読めない"
    バージョンなしで保存したデータは、バージョンつきの関数では読めません。新しい形式を足すときは最初からバージョン引数を付けておきます。

## 関連ページ

- [cereal](cereal.md)
- [zpp_bits](zpp-bits.md)（速度重視のバイナリ）
- [ハンドルと ID](../../engine/handle.md)（生のポインターの代わり）
- [cereal 公式ドキュメント](https://uscilab.github.io/cereal/)
