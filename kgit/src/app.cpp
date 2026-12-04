#include <windows.h>

#include <shellapi.h>
#include <shlobj.h>
#include <shobjidl.h>

#include <algorithm>
#include <filesystem>
#include <fstream>
#include <map>
#include <mutex>
#include <sstream>
#include <thread>

#include "state.h"

namespace app {

State S;
static std::vector<std::function<void()>> g_deferred;

// ------------------------------------------------------------ 設定ファイル

static std::wstring DataDir() {
  wchar_t buf[MAX_PATH] = {};
  GetEnvironmentVariableW(L"APPDATA", buf, MAX_PATH);
  std::wstring d = std::wstring(buf) + L"\\KGit";
  CreateDirectoryW(d.c_str(), nullptr);
  return d;
}

static std::wstring SettingsPath() { return DataDir() + L"\\settings.txt"; }
static std::wstring AutoLogPath() { return DataDir() + L"\\autosync.log"; }

static void LoadSettingsFile(Settings& s, WindowPlacement* wp) {
  std::ifstream f(SettingsPath());
  std::string line;
  while (std::getline(f, line)) {
    // 他のエディターで保存された BOM を読み飛ばす
    if (line.size() >= 3 && (unsigned char)line[0] == 0xEF && (unsigned char)line[1] == 0xBB && (unsigned char)line[2] == 0xBF)
      line.erase(0, 3);
    if (!line.empty() && line.back() == '\r') line.pop_back();
    size_t eq = line.find('=');
    if (eq == std::string::npos) continue;
    std::string k = line.substr(0, eq), v = line.substr(eq + 1);
    if (k == "repo" && v.size() > 2 && v[1] == '|') s.repos.push_back({v.substr(2), v[0] == '1'});
    else if (k == "active") s.active = atoi(v.c_str());
    else if (k == "dark") s.dark = v == "1";
    else if (k == "fetchOnOpen") s.fetchOnOpen = v == "1";
    else if (k == "stageAll") s.stageAllIfEmpty = v == "1";
    else if (k == "showLog") s.showLog = v == "1";
    else if (k == "pullMode") s.pullMode = std::clamp(atoi(v.c_str()), 0, 2);
    else if (k == "autoMinutes") s.autoMinutes = std::clamp(atoi(v.c_str()), 0, 240);
    else if (k == "autoPull") s.autoPull = v == "1";
    else if (k == "fontSize") s.fontSize = std::clamp((float)atof(v.c_str()), 12.0f, 28.0f);
    else if (k == "leftW") S.leftW = std::clamp((float)atof(v.c_str()), 280.0f, 700.0f);
    else if (k == "rightW") S.rightW = std::clamp((float)atof(v.c_str()), 260.0f, 800.0f);
    else if (k == "win" && wp) {
      int x, y, w, h, m;
      if (sscanf(v.c_str(), "%d,%d,%d,%d,%d", &x, &y, &w, &h, &m) == 5 && w > 400 && h > 300) {
        wp->x = x; wp->y = y; wp->w = w; wp->h = h; wp->maximized = m != 0;
      }
    }
  }
}

static WindowPlacement g_placement;

WindowPlacement LoadWindowPlacement() {
  Settings tmp;
  WindowPlacement wp;
  LoadSettingsFile(tmp, &wp);
  g_placement = wp;
  return wp;
}

static void WriteSettings() {
  std::ofstream f(SettingsPath(), std::ios::trunc);
  for (const auto& r : S.set.repos) f << "repo=" << (r.autoSync ? '1' : '0') << '|' << r.path << "\n";
  f << "active=" << S.set.active << "\n";
  f << "dark=" << (S.set.dark ? 1 : 0) << "\n";
  f << "fetchOnOpen=" << (S.set.fetchOnOpen ? 1 : 0) << "\n";
  f << "stageAll=" << (S.set.stageAllIfEmpty ? 1 : 0) << "\n";
  f << "showLog=" << (S.set.showLog ? 1 : 0) << "\n";
  f << "pullMode=" << S.set.pullMode << "\n";
  f << "fontSize=" << S.set.fontSize << "\n";
  f << "autoMinutes=" << S.set.autoMinutes << "\n";
  f << "autoPull=" << (S.set.autoPull ? 1 : 0) << "\n";
  f << "leftW=" << S.leftW << "\n";
  f << "rightW=" << S.rightW << "\n";
  f << "win=" << g_placement.x << ',' << g_placement.y << ',' << g_placement.w << ',' << g_placement.h << ','
    << (g_placement.maximized ? 1 : 0) << "\n";
}

void SaveSettings() { WriteSettings(); }

void SaveWindowPlacement(const WindowPlacement& p) {
  g_placement = p;
  WriteSettings();
}

// ------------------------------------------------------------ Windows 起動時の登録

static const wchar_t* kRunKey = L"Software\\Microsoft\\Windows\\CurrentVersion\\Run";

bool IsStartupRegistered() {
  HKEY k;
  if (RegOpenKeyExW(HKEY_CURRENT_USER, kRunKey, 0, KEY_READ, &k) != ERROR_SUCCESS) return false;
  bool r = RegQueryValueExW(k, L"KGit", nullptr, nullptr, nullptr, nullptr) == ERROR_SUCCESS;
  RegCloseKey(k);
  return r;
}

void SetStartupRegistered(bool on) {
  HKEY k;
  if (RegOpenKeyExW(HKEY_CURRENT_USER, kRunKey, 0, KEY_SET_VALUE, &k) != ERROR_SUCCESS) return;
  if (on) {
    wchar_t exe[MAX_PATH];
    GetModuleFileNameW(nullptr, exe, MAX_PATH);
    std::wstring v = L"\"" + std::wstring(exe) + L"\" --auto";
    RegSetValueExW(k, L"KGit", 0, REG_SZ, (const BYTE*)v.c_str(), (DWORD)((v.size() + 1) * sizeof(wchar_t)));
  } else {
    RegDeleteValueW(k, L"KGit");
  }
  RegCloseKey(k);
}

std::string ReadAutoSyncLog() {
  std::ifstream f(AutoLogPath());
  std::vector<std::string> lines;
  std::string l;
  while (std::getline(f, l)) lines.push_back(l);
  std::string out;
  size_t start = lines.size() > 30 ? lines.size() - 30 : 0;
  for (size_t i = start; i < lines.size(); ++i) out += lines[i] + "\n";
  return out;
}

// ------------------------------------------------------------ 小さな道具

std::string BaseName(const std::string& path) {
  size_t i = path.find_last_of("\\/");
  std::string b = i == std::string::npos ? path : path.substr(i + 1);
  return b.empty() ? path : b;
}

std::string CurrentPath() {
  if (S.cur < 0 || S.cur >= (int)S.set.repos.size()) return {};
  return S.set.repos[(size_t)S.cur].path;
}

std::string CurrentBranchLabel() { return S.data.status.branch; }

static std::wstring CurrentWPath() { return ToWide(CurrentPath()); }

void SetStatus(const std::string& text, bool err) {
  S.statusText = text;
  S.statusErr = err;
  S.statusUntil = ImGui::GetTime() + 8.0;
}

static std::string Hint(const std::string& e) {
  if (Contains(e, "would be overwritten"))
    return "作業中の変更が上書きされてしまうので Git が止めました。先にコミットするか スタッシュ（一時退避）をしてください。";
  if (Contains(e, "Authentication failed") || Contains(e, "could not read Username") || Contains(e, "Permission denied") ||
      Contains(e, "403"))
    return "認証に失敗しました。Git Credential Manager などでサインインできているか リポジトリへの書き込み権限があるかを確認してください。";
  if (Contains(e, "Could not resolve host") || Contains(e, "unable to access") || Contains(e, "Connection timed out"))
    return "ネットワークにつながっていないか リモートの URL が違います。";
  if (Contains(e, "Please tell me who you are") || Contains(e, "unable to auto-detect email"))
    return "コミットに使う名前とメールアドレスが未設定です。ログの欄の下の「コマンドを実行」から git config --global user.name \"名前\" と git config --global user.email \"メール\" を実行してください。";
  if (Contains(e, "nothing to commit")) return "コミットする変更がありません。";
  if (Contains(e, "already exists")) return "同じ名前のものがすでにあります。";
  if (Contains(e, "not fully merged"))
    return "このブランチは まだマージされていないコミットを持っています。消すと そのコミットが見つからなくなります。";
  if (Contains(e, "no upstream") || Contains(e, "has no upstream"))
    return "このブランチには 送り先（追跡先）が決まっていません。Push を押すと 送り先も一緒に設定します。";
  if (Contains(e, "index.lock"))
    return "別の Git の処理が動いているか 前回の処理が途中で止まっています。他のアプリを閉じても消えなければ .git/index.lock を消してください。";
  return {};
}

void ShowError(const std::string& title, const GitResult& r) {
  S.errorTitle = title;
  std::string t = Trim(r.err.empty() ? r.out : r.err);
  S.errorText = t.empty() ? "（git から 詳しいメッセージが返りませんでした）" : t;
  S.errorHint = Hint(t);
  S.openError = true;
}

static void ShowMessage(const std::string& title, const std::string& text) {
  S.errorTitle = title;
  S.errorText = text;
  S.errorHint.clear();
  S.openError = true;
}

// ------------------------------------------------------------ 読み込み

static void FixSelection() {
  bool hasWork = !S.data.status.files.empty();
  if (S.sel == Sel::Work && !hasWork) S.sel = Sel::None;
  if (S.sel == Sel::Commit) {
    bool found = false;
    for (const auto& c : S.data.commits) if (c.hash == S.selHash) { found = true; break; }
    if (!found && !S.data.commits.empty()) S.sel = Sel::None;
  }
  if (S.sel == Sel::None) {
    if (hasWork) SelectWork();
    else if (!S.data.commits.empty()) SelectCommit(S.data.commits[0].hash);
  }
}

static long long FetchHeadTime() {
  std::wstring p = ToWide(S.data.gitDir) + L"\\FETCH_HEAD";
  WIN32_FILE_ATTRIBUTE_DATA d;
  if (!GetFileAttributesExW(p.c_str(), GetFileExInfoStandard, &d)) return 0;
  ULARGE_INTEGER u;
  u.LowPart = d.ftLastWriteTime.dwLowDateTime;
  u.HighPart = d.ftLastWriteTime.dwHighDateTime;
  return (long long)((u.QuadPart - 116444736000000000ULL) / 10000000ULL);
}

static void BackgroundFetch() {
  if (S.fetching || S.cur < 0) return;
  S.fetching = true;
  int gen = S.gen;
  std::wstring path = CurrentWPath();
  auto res = std::make_shared<GitResult>();
  Async([=] { *res = RunGit(path, {"fetch", "--all", "--prune"}); },
        [=] {
          S.fetching = false;
          S.log.push_back({"git fetch --all --prune（自動）", Trim(res->out + res->err), res->code});
          if (gen != S.gen) return;
          if (res->ok()) { S.lastFetch = (long long)time(nullptr); Reload(true); }
          else SetStatus("自動の Fetch に失敗しました（オフラインか 認証が必要かもしれません）", true);
        });
}

static void ApplyData(RepoData& d, bool full, int seq) {
  if (seq < S.applied) return;
  S.applied = seq;
  S.loading = false;
  if (!d.ok) {
    S.loadError = d.error;
    S.loaded = true;
    S.data = RepoData();
    return;
  }
  S.loadError.clear();
  if (full) {
    S.data = std::move(d);
  } else {
    S.data.status = std::move(d.status);
    S.data.gitDir = d.gitDir;
  }
  bool first = !S.loaded;
  if (full) { long long ft = FetchHeadTime(); if (ft) S.lastFetch = ft; }
  S.loaded = true;
  FixSelection();
  if (first && S.set.fetchOnOpen && !S.data.remotes.empty()) BackgroundFetch();
}

void Reload(bool full) {
  if (S.cur < 0) return;
  int gen = S.gen;
  int seq = ++S.seq;
  int n = S.nCommits;
  std::wstring path = CurrentWPath();
  auto data = std::make_shared<RepoData>();
  S.loading = true;
  Async([=] { LoadRepo(path, n, full, *data); },
        [=] {
          if (gen != S.gen) return;
          ApplyData(*data, full, seq);
        });
}

void SwitchTo(int index) {
  if (index < 0 || index >= (int)S.set.repos.size()) return;
  S.cur = index;
  S.set.active = index;
  S.gen++;
  S.data = RepoData();
  S.loaded = false;
  S.loadError.clear();
  S.sel = Sel::None;
  S.selHash.clear();
  S.detail = CommitDetail();
  S.diff = DiffView();
  S.tab = 0;
  S.summary[0] = 0;
  S.body[0] = 0;
  S.amend = false;
  S.rs.open = false;
  S.fetching = false;
  S.nCommits = 1500;
  SaveSettings();
  Reload(true);
}

void CloseTab(int index) {
  if (index < 0 || index >= (int)S.set.repos.size()) return;
  S.set.repos.erase(S.set.repos.begin() + index);
  if (S.set.repos.empty()) {
    S.cur = -1;
    S.gen++;
    S.data = RepoData();
    S.loaded = false;
    S.set.active = 0;
    SaveSettings();
    return;
  }
  int n = std::min(index > S.cur ? S.cur : (index < S.cur ? S.cur - 1 : index), (int)S.set.repos.size() - 1);
  S.forceTab = n;
  SwitchTo(n);
}

void AddRepo(const std::string& pathIn, bool select) {
  std::string path = pathIn;
  std::replace(path.begin(), path.end(), '/', '\\');
  while (path.size() > 3 && path.back() == '\\') path.pop_back();
  for (size_t i = 0; i < S.set.repos.size(); ++i) {
    if (_stricmp(S.set.repos[i].path.c_str(), path.c_str()) == 0) {
      if (select) { S.forceTab = (int)i; SwitchTo((int)i); }
      return;
    }
  }
  S.set.repos.push_back({path, true});
  SaveSettings();
  if (select) {
    S.forceTab = (int)S.set.repos.size() - 1;
    SwitchTo((int)S.set.repos.size() - 1);
  }
}

// ------------------------------------------------------------ 操作の実行

void RunOp(const std::string& label, std::vector<Cmd> cmds, bool full, bool quiet,
           std::function<void(const OpResult&)> after) {
  if (S.cur < 0) return;
  if (!quiet) {
    if (S.busy) return;
    S.busy = true;
    S.busyLabel = label;
  }
  int gen = S.gen;
  int seq = ++S.seq;
  int n = S.nCommits;
  std::wstring path = CurrentWPath();
  auto res = std::make_shared<OpResult>();
  auto data = std::make_shared<RepoData>();
  Async(
      [=] {
        for (const auto& c : cmds) {
          GitResult r = RunGit(path, c);
          std::string text = Trim(r.out);
          std::string e = Trim(r.err);
          if (!e.empty()) text += (text.empty() ? "" : "\n") + e;
          res->log.push_back({CommandLine(c), text, r.code});
          res->last = r;
          if (!r.ok()) { res->ok = false; res->failedCmd = c; break; }
        }
        LoadRepo(path, n, full, *data);
      },
      [=] {
        if (!quiet) { S.busy = false; S.busyLabel.clear(); }
        for (const auto& e : res->log)
          if (e.cmd.rfind("git fetch", 0) == 0 && e.code == 0) S.lastFetch = (long long)time(nullptr);
        for (const auto& e : res->log) S.log.push_back(e);
        if (S.log.size() > 400) S.log.erase(S.log.begin(), S.log.begin() + 100);
        S.logScrollEnd = true;
        if (gen != S.gen) return;
        ApplyData(*data, full, seq);
        if (after) after(*res);
        else if (!quiet || !res->ok) AfterOp(*res, label);
      });
}

static bool IsRejected(const GitResult& r) {
  return Contains(r.err, "rejected") || Contains(r.err, "non-fast-forward") || Contains(r.err, "fetch first") ||
         Contains(r.err, "Updates were rejected");
}

static bool IsDivergedPull(const GitResult& r) {
  return Contains(r.err, "Not possible to fast-forward") || Contains(r.err, "diverging") ||
         Contains(r.err, "Need to specify how to reconcile");
}

void AfterOp(const OpResult& r, const std::string& label) {
  const RepoStatus& st = S.data.status;
  if (r.ok) {
    SetStatus(label + " が終わりました");
    if (st.InTrouble()) OpenResolve(false, false);
    return;
  }
  bool push = !r.failedCmd.empty() && r.failedCmd[0] == "push";
  if (push && IsRejected(r.last)) { OpenResolve(true, true); return; }
  if (!r.failedCmd.empty() && r.failedCmd[0] == "pull" && IsDivergedPull(r.last)) { OpenResolve(true, false); return; }
  if (st.InTrouble()) { OpenResolve(false, push); return; }
  ShowError(label + " に失敗しました", r.last);
}

void Confirm(PendingOp op) {
  S.pending = std::move(op);
  S.openConfirm = true;
}

// ------------------------------------------------------------ .gitignore

// 行を足す。すでに同じ行があれば、足さずに false を返す。
static bool AppendGitignore(const std::string& pattern) {
  std::wstring path = ToWide(CurrentPath()) + L"\\.gitignore";
  std::string text;
  {
    std::ifstream in(path, std::ios::binary);
    std::stringstream ss;
    ss << in.rdbuf();
    text = ss.str();
  }
  std::string eol = text.find("\r\n") != std::string::npos ? "\r\n" : "\n";
  size_t pos = 0;
  while (pos <= text.size()) {
    size_t e = text.find('\n', pos);
    std::string line = text.substr(pos, e == std::string::npos ? std::string::npos : e - pos);
    if (!line.empty() && line.back() == '\r') line.pop_back();
    if (line == pattern) return false;
    if (e == std::string::npos) break;
    pos = e + 1;
  }
  std::ofstream out(path, std::ios::binary | std::ios::app);
  if (!text.empty() && text.back() != '\n') out << eol;
  out << pattern << eol;
  return true;
}

// pattern を .gitignore に足す。tracked なら、すでに追跡されているファイルを探して、追跡をやめるか聞く。
// pathspec は、git に渡す対象（ファイル、フォルダー、"*.ext"）。
void IgnorePattern(const std::string& pattern, const std::string& pathspec, bool tracked) {
  bool added = AppendGitignore(pattern);
  SetStatus(added ? "「" + pattern + "」を .gitignore に足しました" : "「" + pattern + "」は すでに .gitignore にあります");
  if (!tracked) { Reload(true); return; }
  int gen = S.gen;
  std::wstring path = CurrentWPath();
  auto res = std::make_shared<GitResult>();
  Async([=] { *res = RunGit(path, {"ls-files", "-z", "--", pathspec}); },
        [=] {
          if (gen != S.gen) return;
          std::vector<std::string> files;
          std::string cur;
          for (char c : res->out) {
            if (c == '\0') { if (!cur.empty()) files.push_back(cur); cur.clear(); }
            else cur += c;
          }
          if (files.empty()) { Reload(true); return; }
          PendingOp op;
          op.title = "追跡をやめる";
          op.helpKey = "ignore";
          op.detail = "「" + pattern + "」を .gitignore に足しました。\nでも すでに追跡されている " + std::to_string(files.size()) +
                      " 件のファイルは .gitignore だけでは外れません。\nGit の管理から外します（ファイルは手元に残ります）。\n\n";
          for (size_t i = 0; i < files.size() && i < 8; ++i) op.detail += "  " + files[i] + "\n";
          if (files.size() > 8) op.detail += "  …ほか " + std::to_string(files.size() - 8) + " 件\n";
          op.cmds = {{"rm", "-r", "--cached", "--ignore-unmatch", "--", pathspec}};
          op.okLabel = "追跡をやめる";
          Confirm(std::move(op));
          Reload(true);
        });
}

// .gitignore に合っているのに追跡されているファイルを、全部探して、追跡をやめるか聞く。
void ApplyIgnoreToTracked() {
  if (S.cur < 0) return;
  int gen = S.gen;
  std::wstring path = CurrentWPath();
  auto res = std::make_shared<GitResult>();
  Async([=] { *res = RunGit(path, {"ls-files", "-z", "-c", "-i", "--exclude-standard"}); },
        [=] {
          if (gen != S.gen) return;
          std::vector<std::string> files;
          std::string cur;
          for (char c : res->out) {
            if (c == '\0') { if (!cur.empty()) files.push_back(cur); cur.clear(); }
            else cur += c;
          }
          if (files.empty()) { SetStatus(".gitignore に合うのに追跡されているファイルは ありません"); return; }
          PendingOp op;
          op.title = "ignore を反映する（追跡をやめる）";
          op.helpKey = "ignore";
          op.detail = ".gitignore に合うのに まだ追跡されているファイルが " + std::to_string(files.size()) +
                      " 件あります。\nGit の管理から外します（ファイルは手元に残ります）。\n\n";
          for (size_t i = 0; i < files.size() && i < 8; ++i) op.detail += "  " + files[i] + "\n";
          if (files.size() > 8) op.detail += "  …ほか " + std::to_string(files.size() - 8) + " 件\n";
          Cmd c = {"rm", "-r", "--cached", "--ignore-unmatch", "--"};
          for (const auto& f : files) c.push_back(f);
          op.cmds = {c};
          op.okLabel = "追跡をやめる";
          Confirm(std::move(op));
        });
}

void OpenGitignore() {
  std::wstring p = ToWide(CurrentPath()) + L"\\.gitignore";
  if (GetFileAttributesW(p.c_str()) == INVALID_FILE_ATTRIBUTES) {
    std::ofstream(p, std::ios::binary).put('\n');
  }
  ShellExecuteW(S.hwnd, L"open", p.c_str(), nullptr, nullptr, SW_SHOWNORMAL);
}

void DoFetch() { RunOp("Fetch", {{"fetch", "--all", "--prune"}}); }

void DoPull() {
  if (S.data.status.upstream.empty()) {
    ShowMessage("Pull できません", "このブランチには 取り込み元（追跡先）が決まっていません。\n先に Push すると 送り先が設定されます。");
    return;
  }
  Cmd c;
  if (S.set.pullMode == 0) c = {"pull", "--ff-only"};
  else if (S.set.pullMode == 1) c = {"pull", "--rebase"};
  else c = {"pull", "--no-rebase", "--no-edit"};
  RunOp("Pull", {c});
}

static std::string RemoteName() {
  for (const auto& r : S.data.remotes) if (r == "origin") return r;
  return S.data.remotes.empty() ? std::string("origin") : S.data.remotes[0];
}

Cmd PushCmd() {
  if (!S.data.status.upstream.empty() && !S.data.status.gone) return {"push"};
  return {"push", "-u", RemoteName(), "HEAD"};
}

void DoPush() {
  if (S.data.status.detached) {
    ShowMessage("Push できません", "いまは どのブランチにもいない状態（detached HEAD）です。\nブランチを作ってから Push してください。");
    return;
  }
  if (S.data.remotes.empty()) {
    ShowMessage("Push できません", "このリポジトリには リモート（送り先）が登録されていません。\ngit remote add origin <URL> で登録できます。");
    return;
  }
  RunOp("Push", {PushCmd()});
}

void DoCommit(bool andPush) {
  std::string sum = Trim(S.summary);
  std::string body = Trim(S.body);
  bool amend = S.amend;
  if (sum.empty() && !amend) { SetStatus("コミットの要約（1 行目）を書いてください", true); return; }
  bool anyStaged = false, anyChange = false;
  for (const auto& f : S.data.status.files) {
    if (f.conflicted) { SetStatus("競合が残っています。先に解決してください", true); return; }
    anyChange = true;
    if (f.staged()) anyStaged = true;
  }
  std::vector<Cmd> cmds;
  if (!anyStaged) {
    if (!anyChange && !amend) { SetStatus("コミットする変更がありません", true); return; }
    if (anyChange && !S.set.stageAllIfEmpty) { SetStatus("ステージされた変更がありません。コミットに入れるファイルにチェックを入れてください", true); return; }
    if (anyChange) cmds.push_back({"add", "-A"});
  }
  Cmd c = {"commit"};
  if (amend) c.push_back("--amend");
  if (sum.empty()) c.push_back("--no-edit");
  else { c.push_back("-m"); c.push_back(sum); }
  if (!sum.empty() && !body.empty()) { c.push_back("-m"); c.push_back(body); }
  cmds.push_back(c);
  if (andPush) {
    if (S.data.remotes.empty()) { SetStatus("リモートが登録されていないので Push はできません", true); return; }
    cmds.push_back(PushCmd());
  }
  std::string label = andPush ? "コミットしてプッシュ" : "コミット";
  RunOp(label, cmds, true, false, [label](const OpResult& r) {
    for (const auto& e : r.log) {
      if (e.cmd.rfind("git commit", 0) == 0 && e.code == 0) {
        S.summary[0] = 0;
        S.body[0] = 0;
        S.amend = false;
      }
    }
    AfterOp(r, label);
  });
}

// ------------------------------------------------------------ 選択と差分

void SelectWork() {
  S.sel = Sel::Work;
  S.selHash.clear();
  CloseDiff();
}

void SelectCommit(const std::string& hash) {
  S.sel = Sel::Commit;
  S.selHash = hash;
  CloseDiff();
  S.detail = CommitDetail();
  S.detailLoading = true;
  int dg = ++S.detailGen;
  std::wstring path = CurrentWPath();
  auto d = std::make_shared<CommitDetail>();
  Async([=] { LoadCommitDetail(path, hash, *d); },
        [=] {
          if (dg != S.detailGen) return;
          S.detail = std::move(*d);
          S.detailLoading = false;
        });
}

void CloseDiff() {
  S.diff.open = false;
  S.diff.gen++;
  S.diff.lines.clear();
}

void OpenDiff(const DiffRequest& req, const std::string& title) {
  S.diff.open = true;
  S.diff.loading = true;
  S.diff.title = title;
  S.diff.note.clear();
  S.diff.lines.clear();
  int g = ++S.diff.gen;
  std::wstring path = CurrentWPath();
  auto lines = std::make_shared<std::vector<DiffLine>>();
  auto note = std::make_shared<std::string>();
  Async(
      [=] {
        const size_t kMax = 8000;
        if (req.kind == DiffRequest::Untracked && !req.path.empty() && req.path.back() == '/') {
          lines->push_back({'h', 0, 0, "フォルダーです。中のファイルは まだ Git の管理に入っていません。"});
          return;
        }
        if (req.kind == DiffRequest::Untracked) {
          namespace fs = std::filesystem;
          fs::path p = fs::path(path) / fs::path(ToWide(req.path));
          std::ifstream f(p, std::ios::binary);
          std::string buf((std::istreambuf_iterator<char>(f)), std::istreambuf_iterator<char>());
          if (buf.size() > 1024 * 1024) buf.resize(1024 * 1024);
          if (buf.find('\0') != std::string::npos) {
            lines->push_back({'h', 0, 0, "バイナリ ファイルです（中身は表示しません）"});
          } else {
            lines->push_back({'@', 0, 0, "新しいファイル（まだ Git の管理に入っていません）"});
            int no = 1;
            for (auto& l : SplitLines(buf)) {
              std::string e;
              for (char ch : l) { if (ch == '\t') e += "    "; else e += ch; }
              lines->push_back({'+', 0, no++, e});
              if (lines->size() > kMax) break;
            }
          }
          return;
        }
        Cmd c = {"diff", "--no-ext-diff", "--no-textconv", "-M"};
        if (req.kind == DiffRequest::Staged) c.push_back("--cached");
        if (req.kind == DiffRequest::Head) c.push_back("HEAD");
        if (req.kind == DiffRequest::CommitDiff) {
          c.push_back(req.parent.empty() ? "4b825dc642cb6eb9a060e54bf8d69288fbee4904" : req.parent);
          c.push_back(req.hash);
        }
        c.push_back("--");
        c.push_back(req.path);
        if (!req.orig.empty()) c.push_back(req.orig);
        GitResult r = RunGit(path, c);
        *lines = ParseDiff(r.out, kMax);
        if (lines->empty()) *note = r.ok() ? "差分がありません（中身は同じか 権限だけが変わっています）" : Trim(r.err);
      },
      [=] {
        if (g != S.diff.gen) return;
        S.diff.lines = std::move(*lines);
        S.diff.note = *note;
        S.diff.loading = false;
        S.diff.add = S.diff.del = 0;
        for (const auto& l : S.diff.lines) {
          if (l.type == '+') ++S.diff.add;
          else if (l.type == '-') ++S.diff.del;
        }
      });
}

// ------------------------------------------------------------ 競合の解決ダイアログ

static void AppendOutput(const OpResult& r) {
  for (const auto& e : r.log) {
    S.rs.output += "$ " + e.cmd + "\n";
    if (!e.out.empty()) S.rs.output += e.out + "\n";
  }
  S.rs.output += "\n";
}

void OpenResolve(bool diverged, bool wasPush) {
  bool wasOpen = S.rs.open;
  S.rs.open = true;
  S.rs.requestOpen = true;
  S.rs.mode = diverged ? 0 : 1;
  if (!wasOpen) S.rs.output.clear();
  if (diverged) S.rs.wasPush = wasPush;
  else if (wasPush) S.rs.wasPush = true;
  else if (!wasOpen) S.rs.wasPush = false;
  if (!diverged) return;
  S.rs.loadingLists = true;
  S.rs.incoming.clear();
  S.rs.outgoing.clear();
  int gen = S.gen;
  std::wstring path = CurrentWPath();
  auto in = std::make_shared<std::vector<std::string>>();
  auto out = std::make_shared<std::vector<std::string>>();
  Async(
      [=] {
        RunGit(path, {"fetch", "--all", "--prune"});
        *in = SplitLines(RunGit(path, {"log", "--format=%h  %an  %s", "-n", "30", "HEAD..@{u}"}).out);
        *out = SplitLines(RunGit(path, {"log", "--format=%h  %an  %s", "-n", "30", "@{u}..HEAD"}).out);
      },
      [=] {
        if (gen != S.gen) return;
        S.rs.incoming = *in;
        S.rs.outgoing = *out;
        S.rs.loadingLists = false;
        Reload(true);
      });
}

void ResolveRun(const std::string& label, std::vector<Cmd> cmds) {
  RunOp(label, std::move(cmds), true, false, [](const OpResult& r) {
    AppendOutput(r);
    const RepoStatus& st = S.data.status;
    if (st.InTrouble()) { S.rs.mode = 1; return; }
    if (r.ok) {
      S.rs.open = false;
      SetStatus("取り込みと送信が終わりました");
      return;
    }
    bool push = !r.failedCmd.empty() && r.failedCmd[0] == "push";
    if (push && IsRejected(r.last)) {
      S.rs.output += "（また拒否されました。取り込んでいる間に さらに誰かが push したようです）\n\n";
      OpenResolve(true, true);
      return;
    }
    S.rs.output += "（失敗しました。上のメッセージを確認してください）\n\n";
  });
}

void ResolveFile(const FileChange& f, int choice) {
  bool rebase = S.data.status.rebasing;
  const char* mine = rebase ? "--theirs" : "--ours";
  const char* other = rebase ? "--ours" : "--theirs";
  std::vector<Cmd> cmds;
  if (choice == 0) cmds = {{"checkout", mine, "--", f.path}, {"add", "--", f.path}};
  else if (choice == 1) cmds = {{"checkout", other, "--", f.path}, {"add", "--", f.path}};
  else if (choice == 2) cmds = {{"add", "--", f.path}};
  else cmds = {{"rm", "--", f.path}};
  RunOp("競合の解決", cmds, true, true, [](const OpResult& r) {
    AppendOutput(r);
    if (!r.ok) S.rs.output += "（失敗しました）\n\n";
  });
}

void ResolveContinue() {
  const RepoStatus& st = S.data.status;
  Cmd c;
  if (st.rebasing) c = {"rebase", "--continue"};
  else if (st.merging) c = {"commit", "--no-edit"};
  else if (st.picking) c = {"cherry-pick", "--continue"};
  else if (st.reverting) c = {"revert", "--continue"};
  std::vector<Cmd> cmds;
  if (!c.empty()) cmds.push_back(c);
  if (S.rs.wasPush) cmds.push_back(PushCmd());
  if (cmds.empty()) return;
  ResolveRun("取り込みを続ける", cmds);
}

void ResolveAbort() {
  const RepoStatus& st = S.data.status;
  Cmd c;
  if (st.rebasing) c = {"rebase", "--abort"};
  else if (st.merging) c = {"merge", "--abort"};
  else if (st.picking) c = {"cherry-pick", "--abort"};
  else if (st.reverting) c = {"revert", "--abort"};
  if (c.empty()) { S.rs.open = false; return; }
  RunOp("中止", {c}, true, false, [](const OpResult& r) {
    AppendOutput(r);
    if (r.ok) { S.rs.open = false; SetStatus("取り込みを中止して 元の状態に戻しました"); }
  });
}

void ResolveCustom() {
  std::string line = Trim(S.rs.cmd);
  if (line.empty()) return;
  Cmd args;
  std::string cur;
  bool inQ = false, has = false;
  for (char ch : line) {
    if (ch == '"') { inQ = !inQ; has = true; }
    else if ((ch == ' ' || ch == '\t') && !inQ) { if (has || !cur.empty()) args.push_back(cur); cur.clear(); has = false; }
    else cur += ch;
  }
  if (has || !cur.empty()) args.push_back(cur);
  if (!args.empty() && args[0] == "git") args.erase(args.begin());
  if (args.empty()) return;
  S.rs.cmd[0] = 0;
  RunOp("コマンド", {args}, true, true, [](const OpResult& r) {
    AppendOutput(r);
    if (S.data.status.InTrouble()) S.rs.mode = 1;
  });
}

// ------------------------------------------------------------ クローン・フォルダ選択

std::string PickFolder(HWND owner) {
  std::string result;
  IFileOpenDialog* dlg = nullptr;
  if (SUCCEEDED(CoCreateInstance(CLSID_FileOpenDialog, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&dlg)))) {
    DWORD opts = 0;
    dlg->GetOptions(&opts);
    dlg->SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM);
    if (SUCCEEDED(dlg->Show(owner))) {
      IShellItem* it = nullptr;
      if (SUCCEEDED(dlg->GetResult(&it))) {
        PWSTR p = nullptr;
        if (SUCCEEDED(it->GetDisplayName(SIGDN_FILESYSPATH, &p))) {
          result = ToUtf8(p);
          CoTaskMemFree(p);
        }
        it->Release();
      }
    }
    dlg->Release();
  }
  return result;
}

void CloneRepo() {
  std::string url = Trim(S.cloneUrl), dir = Trim(S.cloneDir);
  if (url.empty() || dir.empty()) { ShowMessage("クローンできません", "URL と 保存先のフォルダを入れてください。"); return; }
  std::string name = url;
  while (!name.empty() && (name.back() == '/' || name.back() == '\\')) name.pop_back();
  size_t i = name.find_last_of("/\\:");
  if (i != std::string::npos) name = name.substr(i + 1);
  if (name.size() > 4 && name.compare(name.size() - 4, 4, ".git") == 0) name.resize(name.size() - 4);
  if (name.empty()) name = "repo";
  S.busy = true;
  S.busyLabel = "クローン中";
  auto res = std::make_shared<GitResult>();
  std::wstring wdir = ToWide(dir);
  Async([=] { *res = RunGit(wdir, {"clone", url}); },
        [=] {
          S.busy = false;
          S.log.push_back({"git clone " + url, Trim(res->out + res->err), res->code});
          if (res->ok()) {
            AddRepo(dir + "\\" + name, true);
            SetStatus("クローンが終わりました");
          } else {
            ShowError("クローンに失敗しました", *res);
          }
        });
}

void InitRepo(const std::string& dir) {
  GitResult r = RunGit(ToWide(dir), {"init"});
  if (r.ok()) AddRepo(dir, true);
  else ShowError("git init に失敗しました", r);
}

// ------------------------------------------------------------ 自動同期（--auto）

struct SyncOutcome {
  std::string line;
  bool updated = false, failed = false;
};

// 1 つのリポジトリを、Fetch して、手元に変更がなく早送りできるときだけ Pull する。
// Pull は --ff-only 固定（作業中のファイルや、手元のコミットを壊さないため）。
static SyncOutcome SyncRepo(const std::string& repoPath, int attempts, bool pull) {
  SyncOutcome o;
  std::string name = BaseName(repoPath);
  std::wstring path = ToWide(repoPath);
  GitResult f;
  // 起動直後はネットワークがまだつながっていないことがあるので、必要なら少し待って試し直す
  for (int attempt = 0; attempt < attempts; ++attempt) {
    f = RunGit(path, {"fetch", "--all", "--prune"});
    if (f.ok()) break;
    if (attempt + 1 < attempts) Sleep(15000);
  }
  if (!f.ok()) {
    o.line = name + ": Fetch に失敗しました（ネットワークか認証）";
    o.failed = true;
    return o;
  }
  RepoData d;
  LoadRepo(path, 0, false, d);
  const RepoStatus& st = d.status;
  if (!d.ok) { o.line = name + ": リポジトリを開けませんでした"; o.failed = true; }
  else if (!pull) o.line = name + (st.behind > 0 ? ": " + std::to_string(st.behind) + " 件の新しい変更があります" : ": 最新です");
  else if (st.InTrouble()) o.line = name + ": 作業の途中なので Fetch だけにしました";
  else if (!st.files.empty()) o.line = name + ": 変更があるので Fetch だけにしました";
  else if (st.upstream.empty()) o.line = name + ": 追跡先がないので Fetch だけにしました";
  else if (st.behind > 0 && st.ahead == 0) {
    GitResult p = RunGit(path, {"pull", "--ff-only"});
    if (p.ok()) { o.line = name + ": " + std::to_string(st.behind) + " 件の更新を取り込みました"; o.updated = true; }
    else { o.line = name + ": Pull に失敗しました"; o.failed = true; }
  } else if (st.behind > 0) o.line = name + ": 手元にも未 Push のコミットがあるので Fetch だけにしました";
  else o.line = name + ": 最新です";
  return o;
}

AutoSyncSummary RunAutoSync() {
  AutoSyncSummary sum;
  InitProcessEnv();
  Settings s;
  LoadSettingsFile(s, nullptr);
  std::mutex mu;
  std::vector<std::thread> th;
  for (const auto& r : s.repos) {
    if (!r.autoSync) continue;
    ++sum.repos;
    th.emplace_back([&, r] {
      SyncOutcome o = SyncRepo(r.path, 4, true);
      std::lock_guard<std::mutex> lk(mu);
      sum.lines.push_back(o.line);
      if (o.updated) ++sum.updated;
      if (o.failed) ++sum.failed;
    });
  }
  for (auto& t : th) t.join();

  // 記録を残す（大きくなりすぎたら捨てる）
  std::error_code ec;
  if (std::filesystem::exists(AutoLogPath(), ec) && std::filesystem::file_size(AutoLogPath(), ec) > 64 * 1024)
    std::filesystem::remove(AutoLogPath(), ec);
  std::ofstream f(AutoLogPath(), std::ios::app);
  time_t t = time(nullptr);
  f << FormatDateTime(t) << "  自動同期（" << sum.repos << " 件）\n";
  for (const auto& l : sum.lines) f << "  " << l << "\n";
  return sum;
}

// ------------------------------------------------------------ 開いている間の自動 Fetch / Pull

void ResetAutoTimer() {
  S.nextAuto = S.set.autoMinutes > 0 ? GetTickCount64() + (unsigned long long)S.set.autoMinutes * 60000ULL : 0;
}

// 登録した（同期する）リポジトリと、いま開いているものを、裏のスレッドで順に同期する。
void AutoSyncNow() {
  if (S.autoRunning) return;
  std::vector<std::string> paths;
  for (const auto& r : S.set.repos) if (r.autoSync) paths.push_back(r.path);
  std::string curPath = S.cur >= 0 ? CurrentPath() : std::string();
  if (!curPath.empty() && std::find(paths.begin(), paths.end(), curPath) == paths.end()) paths.push_back(curPath);
  if (paths.empty()) { ResetAutoTimer(); return; }
  S.autoRunning = true;
  bool pull = S.set.autoPull;
  int gen = S.gen;
  auto res = std::make_shared<std::vector<SyncOutcome>>();
  Async([=] { for (const auto& p : paths) res->push_back(SyncRepo(p, 1, pull)); },
        [=] {
          S.autoRunning = false;
          ResetAutoTimer();
          S.lastAuto = (long long)time(nullptr);
          int updated = 0, failed = 0, behind = 0;
          std::string detail;
          for (const auto& o : *res) {
            if (o.updated) ++updated;
            if (o.failed) ++failed;
            if (o.line.find("新しい変更があります") != std::string::npos) ++behind;
            detail += o.line + "\n";
          }
          S.log.push_back({"自動 Fetch / Pull（" + std::to_string(res->size()) + " 件）", Trim(detail), failed ? 1 : 0});
          if (failed) S.autoText = std::to_string(failed) + " 件で失敗しました（オフラインか 認証が必要かもしれません）";
          else if (updated) S.autoText = std::to_string(updated) + " 件のリポジトリを 最新にしました";
          else if (behind) S.autoText = std::to_string(behind) + " 件に 新しい変更があります";
          else S.autoText = "すべて最新です";
          if (updated || failed) SetStatus("自動同期：" + S.autoText, failed != 0);
          if (gen == S.gen && S.cur >= 0 && !S.busy) {
            S.lastFetch = S.lastAuto;
            Reload(true);
          }
        });
}

void Tick() {
  DrainDone();
  if (S.set.autoMinutes <= 0 || S.nextAuto == 0 || S.autoRunning || S.busy || S.fetching || S.loading) return;
  if (GetTickCount64() >= S.nextAuto) AutoSyncNow();
}

// ------------------------------------------------------------ 起動・終了

bool SavedDark() {
  Settings s;
  LoadSettingsFile(s, nullptr);
  return s.dark;
}

void Init(HWND hwnd, float dpi) {
  S.hwnd = hwnd;
  S.dpi = dpi;
  InitProcessEnv();
  LoadSettingsFile(S.set, nullptr);
  LoadFonts(dpi);
  ApplyTheme(S.set.dark);
  S.autoSyncLog = ReadAutoSyncLog();
  ResetAutoTimer();
  if (!S.set.repos.empty()) {
    int a = std::clamp(S.set.active, 0, (int)S.set.repos.size() - 1);
    S.forceTab = a;
    SwitchTo(a);
  }
}

void Frame() {
  Tick();
  DrawUI();
}

void OnActivate() {
  if (S.cur >= 0 && !S.busy && S.loaded) Reload(true);
}

void Shutdown() { SaveSettings(); }

void Defer(std::function<void()> f) { g_deferred.push_back(std::move(f)); }

void AfterFrame() {
  auto v = std::move(g_deferred);
  g_deferred.clear();
  for (auto& f : v) f();
  if (!v.empty()) {
    // モーダルなダイアログの間に、マウスの離した通知を ImGui が受け取れていない
    ImGui::GetIO().AddMouseButtonEvent(0, false);
    ImGui::GetIO().AddMouseButtonEvent(1, false);
  }
}

bool WantsFastFrames() {
  return ImGui::GetIO().WantTextInput || S.busy || S.loading || S.fetching || S.autoRunning || S.rs.loadingLists ||
         S.detailLoading || S.diff.loading;
}

bool IsBusy() { return S.busy || S.loading || S.fetching; }

}  // namespace app
