---
title: sol2：エラーと安全性
tags:
  - 外部ライブラリ
---

# sol2：エラーと安全性

スクリプトは、書き間違いで簡単に失敗します。名前を打ち間違えれば関数が見つからず、引数の型を間違えれば変換できません。ゲームがそのたびに落ちたのでは、スクリプトの調整が成り立ちません。一方で、開発の終わった製品版では、検査の費用を払いたくないこともあります。

sol2 は、既定では速さと簡単さを優先し、検査は必要な所だけで行います。マクロで安全確認を足すと、失敗が例外やエラーになって見つかります。このページは、公式ドキュメントの「errors」「exceptions」「config and safety」「rtti」「performance」「compilation」「build」「unicode」の章と、API の `error` を日本語で解説します。サンプルコードはコンパイルして確かめていません。

!!! info "このページを読む前に"
    - [Lua の世界と実行](state.md)（`script` と `safe_script`）
    - [関数](functions.md)（`protected_function`）

## スクリプトの失敗 {#running}

スクリプトは、文法エラー・ファイルの読み込みの失敗・実行時のエラーで失敗します。`sol::state` と `sol::state_view` の `safe_script` 系の関数は、エラー用のコールバックを受け取ります。コールバックは、何かが失敗したときだけ呼ばれます。既定のコールバックは `sol::script_default_on_error` と `sol::script_pass_on_error` の 2 つです。前者はトレースバックを作って例外を投げ（例外が無効ならパニック）、後者はエラーを呼び出し元に戻します。

既定の `sol::function` と `script` は、成功を前提にしていて、エラーを検査しません。失敗を検査するなら、次の方法があります。

- `sol::protected_function` で呼んで、結果の `valid()` を調べる。
- `sol::optional` で、値を安全に取り出す。
- `safe_script`・`do_string`・`do_file`・`load`・`load_file` で、安全に読み込み・実行して、結果を調べる。

既定を速さと簡単さに寄せたので、失敗は例外として投げられ、VM を壊すことがあります。`protected_function` は万能ではなく、ファイルの読み込みの失敗や、ファイルの実行の失敗は守りません。そのときは、パニックハンドラーを登録するか、後述の「捕まえて、落とす」に従います。生の `lua_CFunction` を結び付ければ、sol2 の保護を使わずに済みます。

### sol::error {#error}

`sol::error` は、sol2 が使う唯一の例外型です。`std::runtime_error` を継承していて、メッセージの前に `lua: error: ` が付きます。自分で `throw` してはいけません（sol2 が情報を足すため）。

使われる場所は、`sol::state` を作るとき結び付く既定のパニックハンドラー（`at_panic`）です。例外が有効なら、そこに届いたエラーが `sol::error` になります。例外が無効なら、`sol::protected_function` などからエラーを取り出すとき以外には、見かけません。`std::exception` を継承するので、`catch (const std::exception& e)` で捕まえられます。Lua のエラーはすべて文字列なので、sol2 の取得系の関数に `sol::error` を要求すれば、メッセージが得られます。

## パニックと「捕まえて、落とす」 {#panic}

パニックは、Lua が回復不能と見なしたエラーのときに呼ぶ関数です。`sol::state` の既定のパニック（`default_at_panic`）は、例外を投げます。ただし公式は、たいていの場合、パニックは VM が予測できない状態になったことを意味すると述べています。回復して続けるのは危険です。勧めるのは、ログを出して、Lua の VM を早く終わらせ、新しい状態を起動できないなら、アプリケーションを落とすことです。保護なしの sol2 の呼び出しを `try { ... } catch (...) {}` で包んでも、VM をきれいに保つには不十分です。公式の結論は「Please catch, and crash」です。

パニック関数は、差し替えられます。

```cpp
int my_panic(lua_State* L) {                         // パニック関数のシグネチャは int(lua_State*)
  sol::optional<std::string> msg = sol::stack::optional_get<std::string>(L, -1);
  std::cerr << "Lua panic";
  if (msg) std::cerr << ": " << *msg;
  std::cerr << "\n";
  return 0;                                          // 戻ると、Lua が abort する
}
lua.set_panic(sol::c_call<decltype(&my_panic), &my_panic>);   // 3 つの設定方法のうち 1 つ
```

公式の例は、メッセージがあれば `std::cerr` に出す形でした。`sol::state` のコンストラクターに渡す、`lua_atpanic` を使う、`state_view` の `set_panic` を使う、の 3 通りで設定でき、どれも `sol::c_call` で包みます。上のコードは、その趣旨に沿って書き直したものです。

### 例外ハンドラー {#exception-handler}

sol2 独自の機能として、`set_exception_handler` があります。C++ の例外が Lua のエラーになる直前に呼ばれます。

```cpp
lua.set_exception_handler([](lua_State* L, sol::optional<const std::exception&> maybe_ex, sol::string_view description) {
  if (maybe_ex) std::cerr << "exception: " << maybe_ex->what() << "\n";
  else std::cerr << "error: " << std::string(description.data(), description.size()) << "\n";
  return sol::stack::push(L, description);           // Lua のエラーとして 1 つの値を積む
});
```

ハンドラーは、Lua スタックに**ちょうど 1 つ**の値を積まなければいけません。それが Lua のエラーオブジェクトになります。Lua のコードは文字列を想定することが多いので、説明の文字列を積みます。`std::exception` が取れなかった（`catch (...)` で拾った）ときは、`description` に概要が入ります。

### 例外を無効にする・伝播させる {#exceptions}

`SOL_NO_EXCEPTIONS` を定義すると、例外を使わないビルドになります。非 x64 の LuaJIT のように、例外の扱いが弱い Lua のビルドを除いて、公式は勧めません。無効にすると、既定のパニックは投げなくなり、Lua は abort に落ちます。`protected_function` が、バインドした関数から投げた C++ のエラーを捕まえる機能も、働かなくなります。

LuaJIT の例外の対応は、x64 では不安定で、他のアーキテクチャでは弱いです。sol2 のトランポリンは、結び付けた関数の例外を捕まえて Lua のエラーに変えるので、その経路では守られます。直接結び付けた C 関数が例外を投げると、保護を迂回して、クラッシュしえます。

`SOL_EXCEPTIONS_SAFE_PROPAGATION` を定義すると、例外と Lua のエラーが Lua の API を安全に通り抜けるので、C++ から `catch (...)` で捕まえられます。sol2 自身は、`(...)` で捕まえなくなります。Lua の巻き戻しが正しい環境だけで使います。Lua を C++ としてビルドした場合と、`SOL_USING_CXX_LUA`（か `SOL_USING_CXX_LUA_JIT`）を定義した場合は、自動で有効になります。LuaJIT では自動ではないので、対応するプラットフォームでは自分で定義します。`SOL_EXCEPTIONS_ALWAYS_UNSAFE` を定義すれば、自動で有効になるのを防げます。

Lua は、エラーに `setjmp` と `longjmp` を使うので、デストラクターが飛ばされます。Lua を C++ としてビルドすれば、Lua が起こしたエラーでも、スタックが正しく巻き戻ります。

### 例外が、スクリプトの外に漏れないように {#catch}

C++ の関数をスクリプトに渡すときは、トランポリンが例外を Lua のエラーにします。それでも、ゲームの呼び出し側では、`protected_function` の結果と `valid()` を見て、ログに出して続行する構造にします。

## 安全性のマクロ {#safety}

sol2 の安全確認は、マクロで足します。`SOL_ALL_SAFETIES_ON` を定義したときに限って、保護を優先する選択になります。そうでなければ、普通の `lua_to{x}` 関数を使います。

`SOL_ALL_SAFETIES_ON` は、次の 6 つのマクロのうち、まだ定義されていないものを定義します。他のマクロは有効にしません。既定は無効です。`SOL_CHECK_ARGUMENTS` は、古い別名です。

`SOL_SAFE_USERTYPE` は、usertype の関数に渡された userdata が nil のとき、クラッシュではなくエラーにします。デバッグビルド（`_NDEBUG` なし）で、clang++・g++・VC++ では既定で有効です。

`SOL_SAFE_REFERENCES` は、`sol::thread` や `sol::function` などの参照型を使うとき、Lua の型が期待どおりかを確かめます。既定はデバッグビルドで有効です。

`SOL_SAFE_FUNCTION_CALLS` は、`sol::stack::call` の全引数と、Lua からの呼び出しの全引数を検査します。既定はデバッグビルドで有効です。

`SOL_SAFE_FUNCTION` は、`sol::function` と `sol::stack_function` の既定を、保護版にします。`sol::stack_aligned_function` は保護なしのままです。環境やエラーハンドラーを渡さない `state_view::script` の呼び出しも、安全な版を使います。手動で有効にします。

`SOL_SAFE_NUMERICS` は、一致する `lua_Integer` がないとき、数が `lua_Number` に収まるかを確かめます。オーバーロードで整数と浮動小数点を区別するのに必要です。

`SOL_NO_CHECK_NUMBER_PRECISION` は、数値を押すときの精度と整数の収まりの確認を止めます。`SOL_SAFE_NUMERICS` があるときだけ意味があります。

`SOL_SAFE_GETTER` は、`sol::stack::get` が `check_get` を使い、失敗で `sol::type_panic` を起こすようにします。

`SOL_STRINGS_ARE_NUMBERS` は、`get` と `check_get` で、文字列と数を数として扱えるようにします。`sol::overload` に役立ちます。安全の設定より優先されます。真偽値と `__tostring` を持つ型は、対象外です。

`SOL_DEFAULT_PASS_ON_ERROR` は、`script_` の既定のエラーハンドラーを、投げるから、そのまま戻すに変えます。公式は「非常に危険」とし、強い理由がない限り勧めません。

機能のマクロもあります。`SOL_USE_BOOST` は `boost::optional` を使います。`SOL_PRINT_ERRORS` は、例外とエラーを `std::cerr` に出します。`SOL_GET_FUNCTION_POINTERS_UNSAFE` は、Lua に持たせた関数ポインターを型検査なしで C++ へ戻せるようにしますが、実験的で危険で、`sol::overload` を壊すことがあります。`SOL_USE_INTEROP` は、sol2 でない usertype に `extensible<T>` を使えるようにします。わずかな速度の費用がありえます。`SOL_DEFAULT_AUTOMAGICAL_USERTYPES` は、自動のメタ関数の検出を切り替えます（既定は有効で、0 で無効）。`SOL_NO_THREAD_LOCAL` は、`thread_local` の使用を全部やめます（古い iOS や Android 向け）。`SOL_ID_SIZE` は、エラーメッセージのチャンク ID に出すバイト数です。`SOL_LUAJIT` は、LuaJIT を想定します（`LUAJIT_VERSION` が見つかれば自動）。`SOL_NO_MEMORY_ALIGNMENT` は、userdata の整列をやめます（[ユーザー型](usertypes.md#memory)）。

## RTTI を使わない {#rtti}

sol2 は、RTTI（実行時型情報）を使いません。RTTI を無効にしたビルドでも動きます。公式のページは、この 1 点だけを述べています。

## 文字コード {#unicode}

sol2 は、UTF-8・UTF-16・UTF-32 の変換に、`<codecvt>` を使わず、自前のルーチンを使います。C++ の `std::string`・`std::u16string`・`std::u32string` は、プラットフォームの標準の Unicode 形式で、`std::wstring` はネイティブのワイド文字だと仮定されます。

Lua の文字列は、UTF-8 のバイト列です（長さを持ち、ヌル文字を含められます）。ワイド文字や UTF-16 と UTF-32 の文字列を扱うと、UTF-8 との変換が実行時に起こります。変換は入力を検証し、不正な文字は置換文字（U+FFFD）になります。UTF-16 と UTF-32 の `string_view` は、Lua がそのまま持たないので、用意できません。UTF-16 と UTF-32 をバイト列として Lua の文字列に押し込む回避策もありますが、Lua の複雑な文字列処理や `print` は、正しく扱えない可能性があります。

ゲームでは、[文字コードを UTF-8 に統一](../../encoding/index.md)しておけば、この変換を気にせず済みます。

## 性能 {#performance}

公式の勧めは、まず計測することです。可読性を落とす手段が含まれます。

- 速さが要る、狭いループの中の呼び出しには、`sol::c_call` を検討します。
- 引数を値で渡すか参照で渡すかで、費用が変わります。
- 基底クラスのメンバーの検索に頼りません。登録できるものは、`new_usertype` に全部並べます。
- スタックの中身が分かっているときは、`sol::stack_{}` 系の型を使えば、レジストリへのコピーを避けられます。得は小さく、危険なので「あまり割に合わない」とされています。
- usertype の取り出しで基底を宣言すると、検査とキャストの分だけ遅くなります。
- メンバー変数は、Lua の内部の検索が余分にかかります。安全な回避策が見つかるまで、この費用は避けられません。

C++ の呼び出し 1 回の費用は、5〜11 ナノ秒（2015 年ごろのマシンでの最後の測定）です。引数の渡し方で変わります。受け入れられない遅さがあるなら、GitHub に issue を立てるとよい、とされています。

## コンパイルとビルドの注意 {#compile}

sol2 は、ヘッダーのみのライブラリです。同梱の CMake スクリプトは、主に例とテストのビルド用で、自分のプロジェクト向けに `sol2` と `sol2_single` のターゲットも出します。Meson のスクリプトも付いています。

対応するコンパイラーは、公式のページでは、旧版（v2.20.1）が VC++ 2015 と 2017（最新の更新）・GCC 4.8 以降 7.x まで・Clang 3.6 から 4.x まで、新しい機能の対象が VS 2017 以降・GCC 7.x と 8.x・Clang 3.9 から 7.x まで、と書かれています。これは古い記述で、いまの環境では新しい版を使えばよいです。公式は、古いコンパイラーが必要なら v2.20.1 を使い、それ以外は最新の sol3 を使うことを勧めています。対応する Lua は 5.1・5.2・5.3 以降と、LuaJIT 2.0.x 以降です。

使用量が多いほど、usertype の登録はコンパイルが遅くなり、バイナリーも大きくなります。公式の助言は次のとおりです。

- usertype の登録は、1 つの翻訳単位にまとめます。ヘッダーに書くと、読み込むファイルの全部が再コンパイルされます。
- 登録が大きいなら、複数のソースに分けます。1 つを変えたとき、その部分だけの再コンパイルで済みます。
- 共有ライブラリーは、公開する関数を明示し、それ以外は既定で隠します。

コンパイルエラーの典型は、次のとおりです。

- `std::index_sequence` や型特性のエラーは、C++14 が有効でないのが原因です。
- `initializer_list` や `luaL_Reg` のエラーは、非基本型の自動登録が原因のことがあります。
- 長い usertype で「デバッグシンボルが切り詰められた」の警告が出ることがあります。
- 古い clang++ と g++ は、`-ftemplate-depth=2048` のようにテンプレートの深さが要ることがあります。
- MSVC の C1128 は、`/bigobj` で直します。
- ムーブしかできない型は、メンバー変数や `state_view::set_function` では、`sol::readonly` で登録します。
- Visual Studio の「Compiler out of heap space」は、プロジェクトに `<PreferredToolArchitecture>x64</PreferredToolArchitecture>` を足します。効かなければ usertype をファイルに分け、`new_usertype(...)` で一度に渡さず `my_usertype["name"] = func;` と 1 つずつ代入します。
- リンカーエラーは、Lua を C++ としてビルドしたときに出ます。`SOL_USING_CXX_LUA` を定義します（LuaJIT は `SOL_USING_CXX_LUA_JIT`）。通常の Lua や LuaJIT では定義しません。
- 「caught (...) exception」は、Lua が C++ としてビルドされているか、LuaJIT の例外連携を使っています。`SOL_EXCEPTIONS_SAFE_PROPAGATION` を先に定義します。
- macOS の LuaJIT のランダムなクラッシュは、ビルドに `-pagezero_size 10000 -image_base 100000000` を足すと直ることがあります。

テーブルの走査には、非配列の項目が混ざることがあります。順序も定義されていないので、配列は添字で回します。

## よくあるミス {#mistakes}

??? failure "開発中に型の誤りが検査されず、不正な値でクラッシュする"
    `SOL_ALL_SAFETIES_ON` を、`sol/sol.hpp` を読み込む前に定義します。ビルド設定のプリプロセッサで、プロジェクト全体に付けるのが確実です。定義が翻訳単位ごとに違うと、ODR 違反になります。

??? failure "`try { ... } catch (...)` で包んだのに、Lua の状態が壊れたまま動き続ける"
    パニックの後の VM は、予測できない状態です。ログに出して VM を作り直すか、アプリを終了します。

??? failure "リンカーエラーが大量に出る"
    Lua を C++ としてビルドしているなら `SOL_USING_CXX_LUA` を定義します。そうでなければ、定義しません。

## これだけ覚える {#summary}

- 開発中は `SOL_ALL_SAFETIES_ON`。失敗しうる呼び出しは `protected_function`・`safe_script`・`optional`
- パニック後の VM は信用しない。ログを出して作り直すか落とす
- usertype の登録は、1 つの翻訳単位にまとめる。Lua の版とビルド（C か C++ か）を、定義と合わせる

## 関連ページ

- [Lua の世界と実行](state.md)
- [関数](functions.md)
- [所有権とカスタマイズ](ownership-customization.md)
