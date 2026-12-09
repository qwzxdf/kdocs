---
title: 決定性・ロールバック・大きな世界
tags:
  - 外部ライブラリ
  - 物理演算
---

# 決定性・ロールバック・大きな世界

対戦ゲームの通信量を減らすために、「物体の位置を毎フレーム送る」のをやめて、「入力だけを送り、両方のマシンで同じ物理を走らせる」方式があります。リプレイを、入力の記録だけで再現する方式もあります。どちらも、<strong>同じ入力から、必ず同じ結果が出る</strong>こと（決定性）が前提です。また、数 km 以上の広い世界では、原点から遠いほど、単精度の浮動小数点の誤差が目立ってきます。

このページは、Jolt が決定性のために何を保証していて、アプリ側が何を守るのか、ロールバックの方法、複数の物理世界を同時に動かす方法、広い世界の精度の扱いを解説します。ビルド設定そのものは[ビルドと設定](build.md)にあります。

!!! tip "ポイント"
    同じバイナリなら、CPU が違っても決定的です。異なるコンパイラ・OS・CPU 間でも合わせたいときは、`CROSS_PLATFORM_DETERMINISTIC` を有効にして作ります（約 8% 遅くなります）。ブロードフェーズへの問い合わせの結果は決定的ではなく、リスナーの呼ばれる順序もまちまちなので、ロジックに使うときは自分で並べ直します。巻き戻しは `SaveState` と `RestoreState`。大きな世界は `JPH_DOUBLE_PRECISION` です。

!!! info "このページを読む前に"
    - [世界の初期化と更新](system.md)（固定タイムステップ）
    - [ビルドと設定](build.md)（`JPH_DOUBLE_PRECISION` などの定義）
    - [物体（Body）](bodies.md)（`BodyID` と接触リスナー）

## 決定的になる条件

Jolt のシミュレーションが決定的になる条件は、2 つです。

1. 世界を変更する API 呼び出しを、同じ順序で行うこと（順序を変えてよい例外は、後の節で説明します）
2. 同じバイナリを使うこと

2 つ目の条件のもとでは、CPU のハードウェアの違いは問題になりません。同じ実行ファイルなら、別の PC で動かしても結果は一致します。

## 環境をまたぐ決定性

別のコンパイラ、別の OS、別の CPU の間でも一致させたいときは、CMake のオプション `CROSS_PLATFORM_DETERMINISTIC`（ビルドの定義は `JPH_CROSS_PLATFORM_DETERMINISTIC`）を有効にして、ライブラリを作ります。資料によると、約 8% 遅くなります。そのかわり、次の組み合わせのあいだで、結果が一致します。

- コンパイラ: MSVC 2022、Clang、GCC、Emscripten
- 構成: Debug、Release、Distribution
- OS: Windows、macOS、Linux
- アーキテクチャ: x86、ARM、RISC-V、PowerPC、LoongArch
- ワード サイズ: 32 ビットと 64 ビット

確かめにくい性質なので、検証された組み合わせは限られます。公式の資料には、Windows の MSVC（x86-64 AVX2 と x86 SSE2）、macOS の Clang（ARM64）、Linux の Clang と GCC（x86-64、ARM64 など）、RISC-V、PowerPC、LoongArch、WASM が挙がっています。

ただし、次の注意が必要です。

- 同じソースと、同じ定義で作ること。たとえば `JPH_DOUBLE_PRECISION` の有無を混ぜてはいけません
- `BroadPhaseQuery` の結果は、決定的ではありません。物体が動くと、AABB は次のメンテナンスまで広がったままです。決定的な結果が欲しいときは、自作の `CollisionCollector` を使います。`AddHit` の中で、物体の `Body::GetWorldSpaceBounds` を改めて調べて、本当に当たっている物体だけ受け入れて、結果を並べ替えます
- `NarrowPhaseQuery` の結果の内容は一致しますが、順序は変わることがあります
- `BodyActivationListener`、`PhysicsStepListener`、`SoftBodyContactListener`、`ContactListener` は、複数のスレッドから呼ばれます。複数のコールバックの結果をもとにロジックを組むときは、データを並べ替えてから使います
- `PhysicsSystem::GetActiveBodies` が返す順序は、決定的ではありません

## アプリ側で守ること

Jolt のライブラリを正しく作っても、アプリ側のコードやビルド設定が、結果をずらすことがあります。公式の資料が挙げているチェックリストは、次のとおりです。

- 浮動小数点を、厳密なモードでコンパイルする。Clang は `-ffp-model=precise`、MSVC は `/fp:precise` です
- 浮動小数点の演算の融合（FMA など）を止める。Clang は `-ffp-contract=off` です
- FPU の状態を一定にする。丸めは最近接偶数への丸めにして、デノーマルのフラッシュ（DAZ と FTZ）の設定をそろえます
- `sin` や `cos` などの標準関数を使わず、Jolt の `Sin` と `Cos` を使う
- `std::sort` を使わず、`QuickSort` を使う
- `std::push_heap` と `std::pop_heap` を使わず、`BinaryHeapPush` と `BinaryHeapPop` を使う
- `std::hash` を使わず、Jolt の `Hash` を使う

資料は、これらを置き換える理由までは書いていません。一般に、標準ライブラリの関数は、コンパイラや標準ライブラリの実装によって、結果の末尾の桁や、等しい要素の並びが変わり得ます。環境をまたぐ決定性では、それが問題になるため、結果が決まった Jolt 側の関数に置き換える、という理解です（この理由づけは、資料の記述ではなく、筆者の補足です）。

## 決定性を確かめる

手元のサンプル アプリ（`Samples`）には、決定性の検査があります。ESC を押して、Physics Settings の「Check Determinism」にチェックを入れます。毎ステップ、`StateRecorder` で状態を記録し、巻き戻して、同じステップをもう一度行い、結果を比べます。自分のゲームで、同じことをするには、`SaveState` と `RestoreState` を使います（次の節）。

なお、このサンプルの `MultiThreaded` のテストは、複数のスレッドから物体を追加・削除するため、検査が無効になっています。複数のスレッドから世界を変更すると、順序が決まらないので、決定的にはなりません。

## ロールバック

ネットワーク対戦で、遅れて届いた他のプレイヤーの入力に合わせて、過去のフレームからやり直す方式を、ロールバックと言います。Jolt では、`PhysicsSystem::SaveState` で毎フレームの状態を保存しておき、巻き戻すときに `RestoreState` で、そのフレームの状態に戻します。そこから、新しい入力で、フレームを再生し直します。

```cpp
// 保存。StateRecorder の実装クラス（StateRecorderImpl など）に書き出す
StateRecorderImpl snapshot;
physics_system.SaveState(snapshot);          // 引数の詳細は、使う版のヘッダーで確認

// 巻き戻し。必要なフレームの snapshot を使う
physics_system.RestoreState(snapshot);
```

このコードは、概念を示すための骨組みで、コンパイルしていません。`SaveState` の引数（保存する範囲の `EStateRecorderState` と `StateRecorderFilter`）は、使う版のヘッダーを見てください。

`SaveState` が記録するのは、シミュレーションの更新が変更するもの（位置や速度など）だけです。それ以外の変更、たとえばフレーム N + 2 で `SetFriction` を呼んだなら、巻き戻したあとで、自分で元に戻し、同じ呼び出しをやり直す必要があります。

世界に、物体や制約を追加・削除すると、`RestoreState` は壊れます。巻き戻すときに物体を取り除き、再生のときに、正しい初期状態で追加し直します。

保存するデータの量は、`StateRecorderFilter` で減らせます。たとえば `ShouldSaveBody` で、静的な物体や休止中の物体に `false` を返すと、スナップショットが小さくなります。

クライアントとサーバーで、世界を変更する API の呼び出し順を、そろえなければなりません。順序が違うと、`BodyID` が食い違って、スナップショットに互換性がなくなります。`BodyID` を安定させる方法は 2 つあります。物体を破棄して作り直すのをやめ、`RemoveBody` と `AddBody` で出し入れする方法と、両側で `BodyInterface::CreateBodyWithID` を使う方法です。

## 順序を入れ替えてもよい場合

世界を変更する呼び出しは、順序が同じなら必ず決定的ですが、次のような入れ替えは許されます。

- 別々の物体への `SetFriction` の呼び出しは、どの順でもよい
- 物体 A と B の追加は、`BodyID` が一貫していれば、A → B でも B → A でも同じ
- 制約の追加は、各制約の `ConstraintSettings::mConstraintPriority` が、一意なら、順序を入れ替えられる。システム内のすべての制約の優先度が、一意でなければなりません

`PhysicsSystem::SaveState` は、制約の順序に依存します。順序の違う制約を許したいときは、`EStateRecorderState::Constraints` を設定せず、制約ごとに `Constraint::SaveState` と `RestoreState` を、自分で呼びます。

## 複数の PhysicsSystem を同時に使う

2 つ以上の `PhysicsSystem` を同時に動かせます。ただし、物体と制約は共有できません。`BodyID` は、作った世界でしか意味を持ちません。共有できるのは `Shape` だけです。

物体を別の世界へ移すには、`Body::GetBodyCreationSettings` で作成時の設定を取り出して、移動先で作り直します。制約は `Constraint::GetConstraintSettings` を使います。

世界をまたいで共有されるものもあります。`Factory::sInstance`（RTTI のファクトリ）、`PhysicsMaterial::sDefault`、`DebugRenderer::sInstance`（多くの関数は、自前の `DebugRenderer` を渡せます）、独自の形と `CollisionDispatch` の関数、独自のメモリ確保関数、`Trace` と `AssertFailed` の関数です。これらは、使う前に登録します。

## 大きな世界

Jolt は、位置を既定で `float` で持ちます。原点から遠くなるほど精度が落ちて、公式の資料は、原点から約 5 km までなら実用になる、としています。`JPH_DOUBLE_PRECISION` を定義すると、位置を `double` で持つようになり、数千 km でも精度を保てます（型は `RVec3`、`Real`。[ビルドと設定](build.md)）。

すべてを `double` にすると、2 倍以上遅くなります。Jolt は、必要な所にだけ `double` を使うので、`float` のビルドとの差は、5〜10% 程度に収まります。

衝突のクエリには、基準のオフセットを渡します。結果は、そのオフセットからの相対値の `float` で返ります。基準のオフセットは、結果が出そうな場所の近くに選びます。

注意点が 3 つあります。

- 許容誤差（イプシロン）は、「規約と制限」の範囲（動的な物体の長さ 0.1〜10 m、速度 0〜500 m/s、重力 0〜10 m/s²、静的な物体 0.1〜2000 m）に合わせて調整されています。原点から遠い場所でも、物体の大きさと速さは、この範囲に収めます
- 1 回のクエリの結果が、互いに何 km も離れていると、精度が落ちます
- ブロードフェーズは `float` です。原点から 10000 km では、分解能が約 1 m になり、1 m 以内にある物体は、衝突しているとみなされます。シミュレーションの品質は保たれますが、ナローフェーズの仕事が増えます

## 宇宙のシミュレーション

宇宙のような規模は、そのままでは Jolt に向いていません。ブロードフェーズが `float` で、遠くで精度と効率が落ちること、速度が `float` なので、高速なとき、拘束でつながった物体の相対速度が不正確になること、回転 `Quat` が `float` で、惑星を回して、地表の物体を動かさずにおくような計算が不正確になること（`RVec3` は `Quat` で回せません）が理由です。

公式の資料が示す回避策は、宇宙を、複数の `PhysicsSystem` に分けることです。各システムでは、物体を原点の近くで、低速に保ちます。たとえば、高速で飛ぶ宇宙船は、船と一緒に動くシステムに入れて、そのシステム内では、ほぼ静止させます。惑星は、自分のシステムの中では静的にして、自転は描画用の変換で表します。小惑星帯では、船を 1 つの形に単純化します。この方式は、X4 Foundations で使われている、と資料に書かれています。

## よくあるミス

??? failure "別のマシンで結果が違う"
    ライブラリを `CROSS_PLATFORM_DETERMINISTIC` なしで作っていないか、コンパイラの浮動小数点のオプション（`/fp:precise`、`-ffp-contract=off`）を確認します。同じバイナリでないなら、`sin` や `cos`、`std::sort` といった標準関数も疑います。

??? failure "ブロードフェーズのクエリの結果を使って、毎回違う動きになる"
    `BroadPhaseQuery` の結果は、決定的ではありません。自作の `CollisionCollector` で、本当に当たっているものだけを受け入れて、並べ替えます。

??? failure "コンタクト リスナーの呼ばれた順に処理して、結果がずれる"
    リスナーは複数のスレッドから呼ばれます。データを溜めて、並べ替えてから処理します。

??? failure "`RestoreState` のあとで、おかしな状態になる"
    巻き戻しの間に、物体や制約を追加・削除していないか、`SaveState` が記録しない変更（`SetFriction` など）を戻し忘れていないかを確認します。

??? failure "原点から遠い場所で、物体が震える"
    単精度の限界です。`JPH_DOUBLE_PRECISION` を使うか、世界の原点を、プレイヤーの近くに移します。

## これだけ覚える

!!! abstract "まとめ"
    - [x] 同じ順序の呼び出しと、同じバイナリなら決定的。環境をまたぐなら `CROSS_PLATFORM_DETERMINISTIC`（約 8% 遅い）
    - [x] ブロードフェーズのクエリとリスナーの順序は、決定的ではない。自分で並べ替える
    - [x] アプリ側は、`/fp:precise`、`Sin` と `Cos`、`QuickSort`、`Hash` を使う
    - [x] 巻き戻しは `SaveState` と `RestoreState`。物体の追加・削除をしない。`BodyID` を安定させる
    - [x] 広い世界は `JPH_DOUBLE_PRECISION`（5〜10% 遅い）。宇宙は複数の `PhysicsSystem` に分ける

## 参考資料

このページは、公式ドキュメント「Architecture of Jolt Physics」の Deterministic Simulation、Rolling Back a Simulation、Being Sloppy While Still Being Deterministic、Working With Multiple Physics Systems、Big Worlds、Space Simulations、Conventions and Limits の各節を元に書いています。資料の内容は、そのとおりに書いたつもりですが、`SaveState` の引数などの API の細部は、API リファレンスを読んでいないので、ヘッダーで確認してください。

- Jorrit Rouwé. *Architecture of Jolt Physics*. <https://jrouwe.github.io/JoltPhysics/>

## 関連ページ

- [Jolt Physics](index.md)
- [ビルドと設定](build.md)
- [世界の初期化と更新](system.md)
- [ECS・ゲームとの連携](integration.md)
- [ゲームループと固定タイムステップ](../../engine/game-loop.md)
