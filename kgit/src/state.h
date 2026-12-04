#pragma once
// app.cpp（処理）と ui.cpp（描画）で共有する内部の状態。
#include <functional>
#include <memory>
#include <string>
#include <vector>

#include "app.h"
#include "git.h"
#include "imgui.h"

namespace app {

using namespace kgit;
using Cmd = std::vector<std::string>;

struct LogEntry {
  std::string cmd;
  std::string out;
  int code = 0;
};

struct OpResult {
  bool ok = true;
  std::vector<LogEntry> log;
  GitResult last;
  Cmd failedCmd;
};

struct RepoEntry {
  std::string path;
  bool autoSync = true;
};

struct Settings {
  std::vector<RepoEntry> repos;
  int active = 0;
  bool dark = true;
  bool fetchOnOpen = true;
  bool stageAllIfEmpty = true;
  bool showLog = false;
  int pullMode = 0;  // 0 早送りのみ、1 リベース、2 マージ
  float fontSize = 17.0f;
  int autoMinutes = 5;    // 開いている間の自動 Fetch の間隔（分）。0 でやらない
  bool autoPull = true;   // Fetch のあと、安全なときだけ早送りで Pull する
};

// 確認ダイアログに出す操作
struct PendingOp {
  std::string title;
  std::string helpKey;
  std::string detail;
  std::vector<Cmd> cmds;
  bool danger = false;
  std::string okLabel = "実行";
};

struct DiffView {
  bool open = false;
  bool loading = false;
  int gen = 0;
  std::string title;
  std::string note;
  std::vector<DiffLine> lines;
  int add = 0, del = 0;
};

struct DiffRequest {
  enum Kind { CommitDiff, Unstaged, Staged, Head, Untracked } kind = CommitDiff;
  std::string hash, parent, path, orig;
};

struct ResolveState {
  bool open = false;
  bool requestOpen = false;
  int mode = 0;  // 0 履歴が分かれた、1 競合を解決する
  bool wasPush = false;
  bool loadingLists = false;
  std::vector<std::string> incoming;  // 相手だけにあるコミット
  std::vector<std::string> outgoing;  // 自分だけにあるコミット
  std::string output;
  char cmd[256] = {};
};

enum class Sel { None, Work, Commit };

struct State {
  HWND hwnd = nullptr;
  float dpi = 1.0f;
  Settings set;

  int cur = -1;
  int gen = 0;
  int forceTab = -1;
  RepoData data;
  bool loaded = false;
  bool loading = false;
  std::string loadError;
  int seq = 0;
  int applied = 0;
  int nCommits = 1500;

  bool busy = false;
  std::string busyLabel;
  bool fetching = false;
  std::vector<LogEntry> log;
  bool logScrollEnd = false;
  std::string statusText;
  bool statusErr = false;
  double statusUntil = 0;

  Sel sel = Sel::None;
  std::string selHash;
  CommitDetail detail;
  bool detailLoading = false;
  int detailGen = 0;
  DiffView diff;

  float leftW = 340.0f;
  float rightW = 410.0f;
  int tab = 0;  // 0 変更、1 履歴
  long long lastFetch = 0;

  // ダイアログ
  bool openHelp = false;
  std::string helpKey;
  PendingOp pending;
  bool openConfirm = false;
  bool openNewBranch = false;
  char branchName[256] = {};
  std::string branchStart;
  bool branchSwitch = true;
  bool openTag = false;
  char tagName[256] = {};
  std::string tagTarget;
  bool openStash = false;
  char stashMsg[256] = {};
  bool stashUntracked = false;
  bool openClone = false;
  char cloneUrl[512] = {};
  char cloneDir[512] = {};
  bool openSettings = false;
  bool openError = false;
  std::string errorTitle, errorText, errorHint;
  bool openAddMenu = false;

  char summary[512] = {};
  char body[4096] = {};
  bool amend = false;
  char branchFilter[128] = {};

  ResolveState rs;

  ImFont* font = nullptr;
  ImFont* bold = nullptr;
  ImFont* mono = nullptr;

  std::string autoSyncLog;

  // 開いている間の自動 Fetch / Pull
  unsigned long long nextAuto = 0;  // 次に走らせる時刻（GetTickCount64 のミリ秒）
  bool autoRunning = false;
  long long lastAuto = 0;           // 最後に走った時刻（UNIX 秒）
  std::string autoText;             // 最後の結果（設定とステータスバーに出す）
};

extern State S;

// ---- app.cpp（処理）----
void SaveSettings();
void Defer(std::function<void()> f);
void SetStatus(const std::string& text, bool err = false);
void SwitchTo(int index);
void CloseTab(int index);
void AddRepo(const std::string& path, bool select);
void Reload(bool full);
void RunOp(const std::string& label, std::vector<Cmd> cmds, bool full = true, bool quiet = false,
           std::function<void(const OpResult&)> after = {});
void AfterOp(const OpResult& r, const std::string& label);
void Confirm(PendingOp op);
void IgnorePattern(const std::string& pattern, const std::string& pathspec, bool tracked);
void ApplyIgnoreToTracked();
void OpenGitignore();
void DoFetch();
void DoPull();
void DoPush();
Cmd PushCmd();
void DoCommit(bool andPush);
void SelectWork();
void SelectCommit(const std::string& hash);
void OpenDiff(const DiffRequest& req, const std::string& title);
void CloseDiff();
void ShowError(const std::string& title, const GitResult& r);
void OpenResolve(bool diverged, bool wasPush);
void ResolveRun(const std::string& label, std::vector<Cmd> cmds);
void ResolveFile(const FileChange& f, int choice);  // 0 自分、1 相手、2 解決済み、3 削除する
void ResolveContinue();
void ResolveAbort();
void ResolveCustom();
void CloneRepo();
void InitRepo(const std::string& dir);
std::string PickFolder(HWND owner);
std::string CurrentPath();
std::string BaseName(const std::string& path);
bool IsStartupRegistered();
void SetStartupRegistered(bool on);
std::string ReadAutoSyncLog();
std::string CurrentBranchLabel();

// ---- ui.cpp（描画）----
void ApplyTheme(bool dark);
void LoadFonts(float dpi);
void ApplyWindowTheme();  // タイトル バーの色を、テーマに合わせる
void ResetAutoTimer();    // app.cpp：自動 Fetch の間隔を、いまから数え直す
void AutoSyncNow();       // app.cpp：自動 Fetch / Pull をいま走らせる
void DrawUI();

}  // namespace app
