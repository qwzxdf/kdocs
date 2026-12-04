# KGit

起動が速い、日本語の Git クライアント（C++23 / Dear ImGui / Direct3D 11）。kdocs には、まだ公開していない。

- 各操作（Fetch・Pull・Push・ブランチ・マージ・リベース・スタッシュなど）の横の「？」で、自然な日本語の説明と、実際に実行される git コマンドが出る
- コミットとプッシュを 1 ボタンで行える
- main に直接 push して拒否されたとき、リベースかマージで取り込み、競合を 1 ファイルずつ解決する画面が開く
- Windows 起動時に `kgit.exe --auto` が動き、登録したリポジトリを Fetch する。手元に変更がなく、相手だけが進んでいれば、そのまま pull（早送り）する
- 開いている間も、設定した間隔（既定は 5 分。設定で 1〜60 分、または「しない」）で、登録したリポジトリを裏で Fetch する。手元に変更がなく、早送りで進められるときだけ pull する。最小化中も続く
- 見た目は Fluent（Windows 11 風）。ダークとライトがあり、文字は Segoe UI に游ゴシックを足したもの
- git の操作は git.exe を呼ぶ。起動時は git を待たずに、先にウィンドウを出す

## ビルド

```powershell
.\build.ps1        # build/default/kgit.exe ができる
```

Visual Studio（C++）と、PATH 上の git が要る。ImGui（v1.93.0-docking）は `third_party/imgui` に入れてある。

## 設定

`%APPDATA%\KGit\settings.txt`（リポジトリの一覧、テーマ、ウィンドウ位置）と、`autosync.log`（自動同期の記録）。

## インストーラー

`installer\build_installer.ps1` で `installer\Output\KGit-Setup-<版>.exe` ができる（Inno Setup 6 が必要）。「PC の起動時に、KGit を自動で起動する（起動時の自動 Fetch / Pull ができます）」は、既定でオン。オンのまま入れると `HKCU\...\Run` に `kgit.exe --auto` が登録され、設定画面のチェックと同じ状態になる。
