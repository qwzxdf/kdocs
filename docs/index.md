---
hide:
  - navigation
---

# K-Docs

C++ の入門書や cppreference のようなリファレンスは、「何ができるか」は教えてくれます。でもゲームを作っていると本当に知りたいのは別のことです。

- 数百ある関数のうち <strong>実際に使うのはどれ？</strong>（ほとんど使わないものまで、同じ重みで並んでいる）
- <strong>どんな場面で使うの？</strong>（仕様は分かっても、使いどころが分からない）
- <strong>遅くないの？ 使ってはいけない場面は？</strong>（リファレンスは、速さや落とし穴をあまり教えてくれない）

このサイトはその 3 つに答えるために作った、ゲーム制作をしている学生のための <strong>C++23 のノート</strong>です。全部を説明するのではなく <strong>「9 割はこう使う」「これは覚えなくていい」「ここでハマる」「遅いからやめたほうがいい」</strong> を動く実例つきで書いています。正確な仕様が必要になったら[cpprefjp](https://cpprefjp.github.io/) や [cppreference](https://en.cppreference.com/) を見てください。

## 目次

まず読むページです。

<div class="grid cards sec-start" markdown>

- :material-map-marker-path:{ .kd-icon } [**学習ロードマップ**](roadmap.md)

    何から読むか、順番の案

</div>

## 基礎

言語、標準ライブラリ、開発環境の土台です。

<div class="grid cards sec-basic" markdown>

- :material-code-braces:{ .kd-icon } [**STL**](stl/index.md)

    コンテナ、アルゴリズム、文字列。使う関数に絞った早見

- :material-school:{ .kd-icon } [**基礎**](basics/index.md)

    C++ の言語機能を、1 つずつ

- :material-microsoft-visual-studio:{ .kd-icon } [**Visual Studio**](vs/index.md)

    C++23 の設定、ライブラリの入れ方、デバッグ

- :material-git:{ .kd-icon } [**Git**](git/index.md)

    バージョン管理の考え方と、日々の操作

- :material-format-text:{ .kd-icon } [**文字コード**](encoding/index.md)

    UTF-8 の統一、Windows API、文字化けの直し方

</div>

## 応用

ゲームを作り込むための、数学・設計・実装・最適化です。

<div class="grid cards sec-adv" markdown>

- :material-calculator-variant:{ .kd-icon } [**ゲーム数学**](gamemath/index.md)

    ベクトル、行列、回転など、ゲームで使う数学

- :material-engine:{ .kd-icon } [**ゲームエンジン**](engine/index.md)

    エンジンの設計と実装。シリアライズなど

- :material-sitemap:{ .kd-icon } [**設計**](design/index.md)

    設計の基礎、パターン、実践

- :material-speedometer:{ .kd-icon } [**最適化**](optimize/index.md)

    計測して原因を見つけ、直す進め方

- :material-language-csharp:{ .kd-icon } [**C# 連携**](csharp/index.md)

    C++ と C# をつなぐ

- :material-cube-outline:{ .kd-icon } [**3D ゲーム**](3d/index.md)

    DirectX 11 で、3D ゲームの画面を組む

- :material-package-variant-closed:{ .kd-icon } [**外部ライブラリ**](libs/index.md)

    Dear ImGui、Jolt、Recast など、ライブラリごとの解説

</div>

## 描画

画面に絵を出すための、API と原理です。

<div class="grid cards sec-draw" markdown>

- :material-gamepad-variant:{ .kd-icon } [**DirectX**](directx/index.md)

    DirectX 11 と 12 の API

- :material-palette:{ .kd-icon } [**グラフィックス**](graphics/index.md)

    影、ポストプロセスなどの原理と、軽くする話

</div>

## ツール

このサイトの作者が作った、開発の道具です。

<div class="grid cards sec-tool" markdown>

- :material-code-tags:{ .kd-icon } [**K-HLSL**](khlsl/index.md)

    Visual Studio 拡張機能

- :material-language-cpp:{ .kd-icon } [**K-CppUltimateAssist**](kcppassist/index.md)

    Visual Studio 拡張機能

- :material-link-variant:{ .kd-icon } [**K-ChildAttach**](kchildattach/index.md)

    Visual Studio 拡張機能。子プロセスに自動でアタッチ

- :material-cube-scan:{ .kd-icon } [**K-ModelViewer**](kmodelviewer/index.md)

    モデル ビューア。.mdl の入出力に対応

- :material-source-branch:{ .kd-icon } [**K-Git**](kgit/index.md)

    日本語の Git クライアント。GitHub にサインインして clone もできる

- :material-waveform:{ .kd-icon } [**K-SoundEditor**](ksoundeditor/index.md)

    ゲーム用の音素材を整える軽い音声ツール

- :material-timer-outline:{ .kd-icon } [**K-Study**](kstudy/index.md)

    Visual Studio と VS Code で打った時間を、自動で数える勉強記録アプリ。友達と比べられる

</div>
