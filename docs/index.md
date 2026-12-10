---
hide:
  - navigation
---

# kdocs

C++ の入門書や cppreference のようなリファレンスは、「何ができるか」は教えてくれます。でもゲームを作っていると本当に知りたいのは別のことです。

- 数百ある関数のうち <strong>実際に使うのはどれ？</strong>（ほとんど使わないものまで、同じ重みで並んでいる）
- <strong>どんな場面で使うの？</strong>（仕様は分かっても、使いどころが分からない）
- <strong>遅くないの？ 使ってはいけない場面は？</strong>（リファレンスは、速さや落とし穴をあまり教えてくれない）

このサイトはその 3 つに答えるために作った、ゲーム制作をしている学生のための <strong>C++23 のノート</strong>です。全部を説明するのではなく <strong>「9 割はこう使う」「これは覚えなくていい」「ここでハマる」「遅いからやめたほうがいい」</strong> を動く実例つきで書いています。正確な仕様が必要になったら[cpprefjp](https://cpprefjp.github.io/) や [cppreference](https://en.cppreference.com/) を見てください。

## 目次

まず読むページです。

<div class="grid cards" markdown>

- [**このサイトの読み方**](how-to-read.md)

    表記や、重要度のバッジの見方

- [**学習ロードマップ**](roadmap.md)

    何から読むか、順番の案

</div>

## 基礎

言語、標準ライブラリ、開発環境の土台です。

<div class="grid cards" markdown>

- [**STL**](stl/index.md)

    コンテナ、アルゴリズム、文字列。使う関数に絞った早見

- [**基礎**](basics/index.md)

    C++ の言語機能を、1 つずつ

- [**Visual Studio**](vs/index.md)

    C++23 の設定、ライブラリの入れ方、デバッグ

- [**Git**](git/index.md)

    バージョン管理の考え方と、日々の操作

- [**文字コード**](encoding/index.md)

    UTF-8 の統一、Windows API、文字化けの直し方

</div>

## 応用

ゲームを作り込むための、数学・設計・実装・最適化です。

<div class="grid cards" markdown>

- [**ゲーム数学**](gamemath/index.md)

    ベクトル、行列、回転など、ゲームで使う数学

- [**ゲームエンジン**](engine/index.md)

    エンジンの設計と実装。シリアライズなど

- [**設計**](design/index.md)

    設計の基礎、パターン、実践

- [**最適化**](optimize/index.md)

    計測して原因を見つけ、直す進め方

- [**C# 連携**](csharp/index.md)

    C++ と C# をつなぐ

- [**3D ゲーム**](3d/index.md)

    DirectX 11 で、3D ゲームの画面を組む

- [**外部ライブラリ**](libs/index.md)

    Dear ImGui、Jolt、Recast など、ライブラリごとの解説

</div>

## 描画

画面に絵を出すための、API と原理です。

<div class="grid cards" markdown>

- [**DirectX**](directx/index.md)

    DirectX 11 と 12 の API

- [**グラフィックス**](graphics/index.md)

    影、ポストプロセスなどの原理と、軽くする話

</div>

## ツール

このサイトの作者が作った、開発の道具です。

<div class="grid cards" markdown>

- [**K-HLSL**](khlsl/index.md)

    Visual Studio 拡張機能

- [**K-CppUltimateAssist**](kcppassist/index.md)

    Visual Studio 拡張機能

- [**K-ChildAttach**](kchildattach/index.md)

    Visual Studio 拡張機能。子プロセスに自動でアタッチ

- [**KModelViewer**](kmodelviewer/index.md)

    モデル ビューア。.mdl の入出力に対応

- [**KGit**](kgit/index.md)

    日本語の Git クライアント。GitHub にサインインして clone もできる

- [**K-SoundEditor**](ksoundeditor/index.md)

    ゲーム用の音素材を整える軽い音声ツール

</div>
