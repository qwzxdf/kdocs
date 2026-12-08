#pragma once
// 設定（%APPDATA%\KGit\settings.txt。ImGui 版と同じ形式）と、Windows 起動時の登録。
#include <string>
#include <vector>

namespace kg {

struct RepoEntry {
  std::string path;
  bool autoSync = true;
};

struct Settings {
  std::vector<RepoEntry> repos;
  int active = 0;
  std::vector<std::string> recent;  // 最近開いたリポジトリ（新しい順）
  std::string cloneDir;             // クローンの既定の置き場所（空なら Documents\GitHub）
  int lang = 0;             // 表示の言語 0 日本語、1 English
  int accent = 0;           // アクセントカラー 0 システム、1〜 色の見本
  int backdrop = 0;         // 背景の素材 0 Mica、1 Mica Alt、2 アクリル、3 なし
  int theme = 0;            // 0 システムに合わせる、1 ライト、2 ダーク
  bool fetchOnOpen = true;
  bool stageAllIfEmpty = true;
  int pullMode = 0;         // 0 早送りのみ、1 リベース、2 マージ
  int autoMinutes = 5;      // 開いている間の自動 Fetch の間隔（分）。0 でやらない
  bool autoPull = true;
  // GitHub の OAuth App の Client ID（サインイン用。Device Flow では公開してよい値）。既定は KGit 用の OAuth App
  std::string ghClientId = "Ov23li97O2KT2orKgBRj";
  bool notify = true;       // だれかの Push などを 通知センターにためる
  bool loginAsked = false;  // 初回起動のサインイン案内を、出したか
  bool sideBySide = false; // 差分を、左右に並べて見る
  bool avatars = true;      // コミットした人のアイコンを、GitHub / Gravatar から取ってくる
  int winX = -1, winY = -1, winW = 1360, winH = 840;
  bool maximized = false;
};

std::wstring DataDir();
void LoadSettings(Settings& s);
void SaveSettings(const Settings& s);

bool IsStartupRegistered();
void SetStartupRegistered(bool on);

std::string BaseName(const std::string& path);

}  // namespace kg
