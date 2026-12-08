#pragma once
// git.exe を呼び出して、結果を読みやすい形に直す層。
// UI からは触らない（ワーカー スレッドから呼ぶ）。
#include <cstdint>
#include <functional>
#include <string>
#include <vector>

namespace kgit {

std::wstring ToWide(const std::string& s);
std::string ToUtf8(const std::wstring& w);
std::vector<std::string> SplitLines(const std::string& s);
std::string Trim(const std::string& s);
bool StartsWith(const std::string& s, const char* prefix);
bool Contains(const std::string& s, const char* part);

struct GitResult {
  int code = -1;
  bool timedOut = false;  // 時間内に終わらず 止めた
  std::string out;
  std::string err;
  bool ok() const { return code == 0; }
};

// 環境変数（プロンプト無効、エディター無効など）を整える。起動時に 1 回呼ぶ。
void InitProcessEnv();

// git を同期実行する。repo が空なら現在のフォルダで実行する。
GitResult RunGit(const std::wstring& repo, const std::vector<std::string>& args);

// ログ表示用の「git status -b」のような 1 行。
std::string CommandLine(const std::vector<std::string>& args);

// ---- 非同期 ----
// work をワーカーで走らせ、終わったら done をメイン スレッドの DrainDone() で呼ぶ。
void Async(std::function<void()> work, std::function<void()> done);
void DrainDone();
void* WakeEvent();  // Async が終わると signal される HANDLE

// ---- データ ----
struct GraphSeg {
  int16_t x0, x1;  // レーン番号
  uint8_t y0, y1;  // 0 = 行の上端、1 = 中央（コミットの丸）、2 = 下端
  uint8_t color;
};

struct RefLabel {
  std::string name;
  int kind = 0;  // 0 ローカル、1 リモート、2 タグ
  bool head = false;
};

struct Commit {
  std::string hash;
  std::string author;
  std::string email;  // 作者のメールアドレス（アイコンの取得に使う）
  std::vector<std::string> parents;
  int64_t time = 0;
  std::string subject;
  std::vector<RefLabel> refs;
  int col = 0;
  int colColor = 0;
  std::vector<GraphSeg> segs;
};

struct FileChange {
  char x = ' ';  // ステージ側
  char y = ' ';  // 作業ツリー側
  std::string path;
  std::string orig;  // 改名元
  bool conflicted = false;
  bool untracked() const { return x == '?'; }
  bool staged() const { return !conflicted && x != ' ' && x != '?'; }
  bool unstaged() const { return !conflicted && y != ' ' && y != '?'; }
};

struct RepoStatus {
  std::string branch;
  std::string upstream;
  bool detached = false;
  bool noCommits = false;
  bool gone = false;  // 追跡先のブランチがリモートから消えた
  int ahead = 0;
  int behind = 0;
  bool rebasing = false;
  bool merging = false;
  bool picking = false;
  bool reverting = false;
  std::vector<FileChange> files;
  int ConflictCount() const;
  bool InTrouble() const { return rebasing || merging || picking || reverting || ConflictCount() > 0; }
};

struct BranchInfo {
  std::string name;  // refs/heads/ などを除いた名前
  std::string upstream;
  bool head = false;
  int kind = 0;  // 0 ローカル、1 リモート、2 タグ
  int64_t time = 0;  // 先頭コミットの日時（UNIX 秒。新しい順に並べるため）
};

struct StashInfo {
  std::string ref;      // stash@{0}
  std::string subject;
};

struct RepoData {
  bool ok = true;
  std::string error;
  std::string gitDir;
  RepoStatus status;
  std::vector<BranchInfo> branches;
  std::vector<StashInfo> stashes;
  std::vector<Commit> commits;
  int maxLanes = 1;
  std::vector<std::string> remotes;
};

// リポジトリの状態を読む。full が false なら status だけ。
void LoadRepo(const std::wstring& path, int nCommits, bool full, RepoData& out);

struct FileEntry {
  char st = 'M';
  std::string path;
  std::string orig;
};

struct CommitDetail {
  std::string hash;
  std::string author;
  std::string email;
  std::string date;
  std::string message;
  std::string parent;  // 最初の親（なければ空）
  std::vector<FileEntry> files;
  bool ok = false;
};
void LoadCommitDetail(const std::wstring& path, const std::string& hash, CommitDetail& out);

struct DiffLine {
  char type = ' ';  // ' ' 文脈、'+' 追加、'-' 削除、'@' 塊の見出し、'h' 注記
  int oldNo = 0;
  int newNo = 0;
  std::string text;
};
std::vector<DiffLine> ParseDiff(const std::string& diff, size_t maxLines);

std::string FormatRelTime(int64_t t);
std::string FormatDateTime(int64_t t);

}  // namespace kgit
