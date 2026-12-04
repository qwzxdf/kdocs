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

## WinUI 3 版（`winui/`）

本物の Fluent（WinUI 3）で作った版です。`winui\build.ps1` でビルドします（初回は `winui/deps` の NuGet 復元が要ります）。

- 変更・履歴（コミットグラフつき）・差分（空白を無視）・コミット（amend、コミットして Push）・ブランチ（作成・マージ・削除・タグ）・スタッシュ・競合の解決・クローン・ignore の管理・自動 Fetch / Pull・ドラッグ＆ドロップでの追加
- ショートカット: Ctrl+Enter でコミット、F5 で読み直し、Ctrl+O でフォルダーを開く、Ctrl+F で絞り込み、Ctrl+, で設定
- 起動は約 200ms（ImGui 版は約 37ms）。実行には Windows App Runtime 1.8 が必要です
- git・ファイルの読み書き・差分の解析は、すべてワーカー スレッドで行います

### 自動同期の通知と、文字コード・改行の変換（WinUI 3 版）

- 起動の数秒後と、設定した間隔ごとに、同期の対象にしたすべてのリポジトリを、並べて Fetch します。新しい変更があれば右下に通知を出します。手元に変更・未 Push のコミット・作業の途中がなく、早送りできるときだけ、自動で Pull します。
- 「…」メニューの「文字コード・改行をそろえる」で、リポジトリのテキストファイルを、まとめて UTF-8 にできます。Shift_JIS・UTF-16 は自動で見分けます。変わるファイル数を確認してから書き換え、`.editorconfig`（と、選べば `.gitattributes`）も作ります。
