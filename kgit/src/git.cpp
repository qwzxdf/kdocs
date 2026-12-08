#include "git.h"

#include <windows.h>

#include <algorithm>
#include <atomic>
#include <ctime>
#include <filesystem>
#include <mutex>
#include <thread>

namespace kgit {

// ---------------------------------------------------------------- 文字列

std::wstring ToWide(const std::string& s) {
  if (s.empty()) return {};
  int n = MultiByteToWideChar(CP_UTF8, 0, s.data(), (int)s.size(), nullptr, 0);
  std::wstring w((size_t)n, L'\0');
  MultiByteToWideChar(CP_UTF8, 0, s.data(), (int)s.size(), w.data(), n);
  return w;
}

std::string ToUtf8(const std::wstring& w) {
  if (w.empty()) return {};
  int n = WideCharToMultiByte(CP_UTF8, 0, w.data(), (int)w.size(), nullptr, 0, nullptr, nullptr);
  std::string s((size_t)n, '\0');
  WideCharToMultiByte(CP_UTF8, 0, w.data(), (int)w.size(), s.data(), n, nullptr, nullptr);
  return s;
}

std::vector<std::string> SplitLines(const std::string& s) {
  std::vector<std::string> v;
  size_t i = 0;
  while (i <= s.size()) {
    size_t j = s.find('\n', i);
    if (j == std::string::npos) j = s.size();
    std::string line = s.substr(i, j - i);
    if (!line.empty() && line.back() == '\r') line.pop_back();
    if (j == s.size() && line.empty()) break;
    v.push_back(std::move(line));
    i = j + 1;
  }
  return v;
}

std::string Trim(const std::string& s) {
  size_t a = 0, b = s.size();
  while (a < b && (unsigned char)s[a] <= ' ') ++a;
  while (b > a && (unsigned char)s[b - 1] <= ' ') --b;
  return s.substr(a, b - a);
}

bool StartsWith(const std::string& s, const char* prefix) { return s.rfind(prefix, 0) == 0; }
bool Contains(const std::string& s, const char* part) { return s.find(part) != std::string::npos; }

static std::vector<std::string> Split(const std::string& s, char sep) {
  std::vector<std::string> v;
  size_t i = 0;
  while (true) {
    size_t j = s.find(sep, i);
    if (j == std::string::npos) { v.push_back(s.substr(i)); break; }
    v.push_back(s.substr(i, j - i));
    i = j + 1;
  }
  return v;
}

// ---------------------------------------------------------------- プロセス

void InitProcessEnv() {
  // 認証などで入力待ちになって固まらないように、端末での質問を止める。
  SetEnvironmentVariableW(L"GIT_TERMINAL_PROMPT", L"0");
  // rebase --continue や merge でエディターが開かないようにする。
  SetEnvironmentVariableW(L"GIT_EDITOR", L"true");
  SetEnvironmentVariableW(L"GIT_MERGE_AUTOEDIT", L"no");
  // status が index を書き換えて、他の操作とぶつからないようにする。
  SetEnvironmentVariableW(L"GIT_OPTIONAL_LOCKS", L"0");
  // エラー文を英語に固定する（rejected などの判定に使う）。
  SetEnvironmentVariableW(L"LC_ALL", L"C");
}

static std::wstring QuoteArg(const std::wstring& a) {
  if (!a.empty() && a.find_first_of(L" \t\n\v\"") == std::wstring::npos) return a;
  std::wstring r = L"\"";
  for (size_t i = 0;; ++i) {
    size_t bs = 0;
    while (i < a.size() && a[i] == L'\\') { ++i; ++bs; }
    if (i == a.size()) { r.append(bs * 2, L'\\'); break; }
    if (a[i] == L'"') { r.append(bs * 2 + 1, L'\\'); r.push_back(L'"'); }
    else { r.append(bs, L'\\'); r.push_back(a[i]); }
  }
  r.push_back(L'"');
  return r;
}

static std::mutex g_indexMutex;

// index や作業ツリーを書き換える命令は、同時に走らせない（index.lock の衝突を避ける）。
static bool NeedsLock(const std::string& c) {
  static const char* k[] = {"add", "rm", "reset", "commit", "checkout", "switch", "merge", "rebase",
                            "pull", "cherry-pick", "revert", "stash", "restore", "clean", "mv"};
  for (const char* s : k) if (c == s) return true;
  return false;
}

// 時間切れにするまでの長さ。ネットワークを使う命令は長く 手元だけの命令は短くする（認証の待ちなどで 止まったままになるのを防ぐ）
static DWORD TimeoutMs(const std::string& c) {
  static const char* net[] = {"fetch", "pull", "push", "clone", "ls-remote", "remote"};
  for (const char* s : net) if (c == s) return 10 * 60 * 1000;
  return 3 * 60 * 1000;
}

// 同じリポジトリを 別の KGit（起動時の自動同期など）が 同時に書き換えないための 名前つきミューテックス
static HANDLE RepoMutex(const std::wstring& repo) {
  size_t h = std::hash<std::wstring>()(repo);
  std::wstring name = L"Local\\KGitRepo" + std::to_wstring(h);
  return CreateMutexW(nullptr, FALSE, name.c_str());
}

static std::string ReadAll(HANDLE h) {
  std::string s;
  char buf[65536];
  DWORD n = 0;
  while (ReadFile(h, buf, sizeof buf, &n, nullptr) && n > 0) s.append(buf, n);
  return s;
}

std::string CommandLine(const std::vector<std::string>& args) {
  std::string s = "git";
  for (const auto& a : args) {
    s += ' ';
    if (a.empty() || a.find_first_of(" \t\"") != std::string::npos) s += '"' + a + '"';
    else s += a;
  }
  return s;
}

GitResult RunGit(const std::wstring& repo, const std::vector<std::string>& args) {
  GitResult r;
  std::wstring cmd = L"git -c core.quotepath=off -c i18n.logOutputEncoding=UTF-8 -c color.ui=never";
  for (const auto& a : args) { cmd += L' '; cmd += QuoteArg(ToWide(a)); }

  std::unique_lock<std::mutex> lock(g_indexMutex, std::defer_lock);
  HANDLE repoMutex = nullptr;
  bool repoLocked = false;
  if (!args.empty() && NeedsLock(args[0])) {
    lock.lock();
    repoMutex = RepoMutex(repo);
    if (repoMutex) {
      DWORD w = WaitForSingleObject(repoMutex, 60 * 1000);  // 別のプロセスが 書き換え中なら 最大 60 秒 待つ
      repoLocked = w == WAIT_OBJECT_0 || w == WAIT_ABANDONED;
    }
  }
  struct Unlock {
    HANDLE m; bool& locked;
    ~Unlock() { if (m) { if (locked) ReleaseMutex(m); CloseHandle(m); } }
  } unlock{repoMutex, repoLocked};

  SECURITY_ATTRIBUTES sa{sizeof sa, nullptr, TRUE};
  HANDLE outR = nullptr, outW = nullptr, errR = nullptr, errW = nullptr;
  if (!CreatePipe(&outR, &outW, &sa, 0) || !CreatePipe(&errR, &errW, &sa, 0)) {
    r.err = "pipe を作れませんでした";
    return r;
  }
  SetHandleInformation(outR, HANDLE_FLAG_INHERIT, 0);
  SetHandleInformation(errR, HANDLE_FLAG_INHERIT, 0);
  HANDLE nul = CreateFileW(L"NUL", GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, &sa, OPEN_EXISTING, 0, nullptr);

  // 渡すハンドルを 3 つに限る。別スレッドで作った pipe が子プロセスに漏れて、読み終わらなくなるのを防ぐ。
  SIZE_T sz = 0;
  InitializeProcThreadAttributeList(nullptr, 1, 0, &sz);
  std::vector<char> attrBuf(sz);
  auto* attr = reinterpret_cast<LPPROC_THREAD_ATTRIBUTE_LIST>(attrBuf.data());
  InitializeProcThreadAttributeList(attr, 1, 0, &sz);
  HANDLE inherit[3] = {nul, outW, errW};
  UpdateProcThreadAttribute(attr, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, inherit, sizeof inherit, nullptr, nullptr);

  STARTUPINFOEXW si{};
  si.StartupInfo.cb = sizeof si;
  si.StartupInfo.dwFlags = STARTF_USESTDHANDLES | STARTF_USESHOWWINDOW;
  si.StartupInfo.wShowWindow = SW_HIDE;
  si.StartupInfo.hStdInput = nul;
  si.StartupInfo.hStdOutput = outW;
  si.StartupInfo.hStdError = errW;
  si.lpAttributeList = attr;

  PROCESS_INFORMATION pi{};
  // 時間切れのとき 子プロセス（認証の補助や ssh など）ごと止められるように ジョブに入れる
  HANDLE job = CreateJobObjectW(nullptr, nullptr);
  if (job) {
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION li{};
    li.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    SetInformationJobObject(job, JobObjectExtendedLimitInformation, &li, sizeof li);
  }
  BOOL ok = CreateProcessW(nullptr, cmd.data(), nullptr, nullptr, TRUE,
                           EXTENDED_STARTUPINFO_PRESENT | CREATE_NO_WINDOW | CREATE_SUSPENDED, nullptr,
                           repo.empty() ? nullptr : repo.c_str(), &si.StartupInfo, &pi);
  DeleteProcThreadAttributeList(attr);
  CloseHandle(outW);
  CloseHandle(errW);
  if (nul != INVALID_HANDLE_VALUE) CloseHandle(nul);
  if (ok) {
    if (job) AssignProcessToJobObject(job, pi.hProcess);
    ResumeThread(pi.hThread);
  }
  if (!ok) {
    if (job) CloseHandle(job);
    CloseHandle(outR);
    CloseHandle(errR);
    r.err = "git を起動できませんでした。git が PATH に入っているか確認してください。";
    return r;
  }
  std::string errText;
  std::thread t([&] { errText = ReadAll(errR); });
  // 見張り役：時間内に終わらなければ ジョブごと止める（止めると パイプが閉じて 読み取りも終わる）
  std::atomic<bool> timedOut{false};
  HANDLE doneEv = CreateEventW(nullptr, TRUE, FALSE, nullptr);
  DWORD limit = args.empty() ? 3 * 60 * 1000 : TimeoutMs(args[0]);
  std::thread watchdog([&] {
    if (WaitForSingleObject(doneEv, limit) == WAIT_TIMEOUT) {
      timedOut = true;
      if (job) TerminateJobObject(job, 1); else TerminateProcess(pi.hProcess, 1);
    }
  });
  r.out = ReadAll(outR);
  t.join();
  WaitForSingleObject(pi.hProcess, INFINITE);
  SetEvent(doneEv);
  watchdog.join();
  CloseHandle(doneEv);
  if (job) CloseHandle(job);
  r.timedOut = timedOut.load();
  DWORD code = 1;
  GetExitCodeProcess(pi.hProcess, &code);
  r.code = (int)code;
  r.err = std::move(errText);
  if (r.timedOut) {
    r.err = "git が 時間内に終わらなかったので 止めました（認証の入力待ちか ネットワークの停止かもしれません）。" + (r.err.empty() ? std::string() : "\n" + r.err);
    r.code = 124;
  }
  CloseHandle(pi.hProcess);
  CloseHandle(pi.hThread);
  CloseHandle(outR);
  CloseHandle(errR);
  return r;
}

// ---------------------------------------------------------------- 非同期

static std::mutex g_doneMutex;
static std::vector<std::function<void()>> g_done;
static HANDLE g_wake = CreateEventW(nullptr, FALSE, FALSE, nullptr);

void* WakeEvent() { return g_wake; }

void Async(std::function<void()> work, std::function<void()> done) {
  std::thread([w = std::move(work), d = std::move(done)]() mutable {
    w();
    {
      std::lock_guard<std::mutex> lk(g_doneMutex);
      g_done.push_back(std::move(d));
    }
    SetEvent(g_wake);
  }).detach();
}

void DrainDone() {
  std::vector<std::function<void()>> v;
  {
    std::lock_guard<std::mutex> lk(g_doneMutex);
    v.swap(g_done);
  }
  for (auto& f : v) if (f) f();
}

// ---------------------------------------------------------------- 時刻

std::string FormatDateTime(int64_t t) {
  time_t tt = (time_t)t;
  tm lt{};
  localtime_s(&lt, &tt);
  char buf[64];
  snprintf(buf, sizeof buf, "%04d/%02d/%02d %02d:%02d", lt.tm_year + 1900, lt.tm_mon + 1, lt.tm_mday, lt.tm_hour, lt.tm_min);
  return buf;
}

std::string FormatRelTime(int64_t t) {
  int64_t now = (int64_t)time(nullptr);
  int64_t d = now - t;
  char buf[64];
  if (d < 60) return "たった今";
  if (d < 3600) { snprintf(buf, sizeof buf, "%d 分前", (int)(d / 60)); return buf; }
  if (d < 86400) { snprintf(buf, sizeof buf, "%d 時間前", (int)(d / 3600)); return buf; }
  if (d < 86400 * 7) { snprintf(buf, sizeof buf, "%d 日前", (int)(d / 86400)); return buf; }
  time_t tt = (time_t)t, nn = (time_t)now;
  tm lt{}, ln{};
  localtime_s(&lt, &tt);
  localtime_s(&ln, &nn);
  if (lt.tm_year == ln.tm_year) snprintf(buf, sizeof buf, "%d/%d", lt.tm_mon + 1, lt.tm_mday);
  else snprintf(buf, sizeof buf, "%d/%d/%d", lt.tm_year + 1900, lt.tm_mon + 1, lt.tm_mday);
  return buf;
}

// ---------------------------------------------------------------- 解析

int RepoStatus::ConflictCount() const {
  int n = 0;
  for (const auto& f : files) if (f.conflicted) ++n;
  return n;
}

// %D の「HEAD -> main, origin/main, tag: v1」を分ける。
static void ParseDecoration(const std::string& d, std::vector<RefLabel>& out) {
  if (d.empty()) return;
  for (std::string tok : Split(d, ',')) {
    tok = Trim(tok);
    if (tok.empty()) continue;
    RefLabel r;
    if (StartsWith(tok, "HEAD -> ")) { r.head = true; tok = tok.substr(8); }
    else if (tok == "HEAD") { r.head = true; r.name = "HEAD"; out.push_back(r); continue; }
    if (StartsWith(tok, "tag: ")) { r.kind = 2; tok = tok.substr(5); }
    else if (tok.find('/') != std::string::npos && !r.head) {
      // origin/main のように「/」を含み、ローカルのブランチ名ではないもの
      r.kind = 1;
    }
    if (r.kind == 1 && tok.size() > 5 && tok.compare(tok.size() - 5, 5, "/HEAD") == 0) continue;
    r.name = tok;
    out.push_back(r);
  }
}

static void LayoutGraph(std::vector<Commit>& cs, int& maxLanes) {
  struct Lane { std::string hash; int color; };
  std::vector<Lane> lanes;
  int nextColor = 0;
  maxLanes = 1;
  auto firstEmpty = [&]() {
    for (size_t i = 0; i < lanes.size(); ++i) if (lanes[i].hash.empty()) return (int)i;
    lanes.push_back({"", 0});
    return (int)lanes.size() - 1;
  };
  for (auto& c : cs) {
    c.segs.clear();
    std::vector<int> mine;
    for (size_t i = 0; i < lanes.size(); ++i) if (lanes[i].hash == c.hash) mine.push_back((int)i);
    int col, color;
    if (mine.empty()) {
      col = firstEmpty();
      color = nextColor++;
    } else {
      col = mine[0];
      color = lanes[(size_t)col].color;
    }
    // 素通りするレーン
    for (size_t i = 0; i < lanes.size(); ++i) {
      if (!lanes[i].hash.empty() && lanes[i].hash != c.hash)
        c.segs.push_back({(int16_t)i, (int16_t)i, 0, 2, (uint8_t)(lanes[i].color % 8)});
    }
    // このコミットに向かうレーン
    for (int i : mine) c.segs.push_back({(int16_t)i, (int16_t)col, 0, 1, (uint8_t)(lanes[(size_t)i].color % 8)});
    for (int i : mine) lanes[(size_t)i].hash.clear();
    // 親へ向かう線
    for (size_t p = 0; p < c.parents.size(); ++p) {
      const std::string& ph = c.parents[p];
      int j = -1;
      for (size_t i = 0; i < lanes.size(); ++i) if (lanes[i].hash == ph) { j = (int)i; break; }
      if (j >= 0) {
        c.segs.push_back({(int16_t)col, (int16_t)j, 1, 2, (uint8_t)(lanes[(size_t)j].color % 8)});
      } else {
        int k;
        int cc;
        if (p == 0) { k = col; cc = color; }
        else { k = firstEmpty(); cc = nextColor++; }
        if ((size_t)k >= lanes.size()) lanes.resize((size_t)k + 1, {"", 0});
        lanes[(size_t)k] = {ph, cc};
        c.segs.push_back({(int16_t)col, (int16_t)k, 1, 2, (uint8_t)(cc % 8)});
      }
    }
    c.col = col;
    c.colColor = color % 8;
    while (!lanes.empty() && lanes.back().hash.empty()) lanes.pop_back();
    maxLanes = std::max(maxLanes, (int)lanes.size());
    maxLanes = std::max(maxLanes, col + 1);
    for (const auto& s : c.segs) maxLanes = std::max(maxLanes, std::max((int)s.x0, (int)s.x1) + 1);
  }
}

static void ParseLog(const std::string& s, std::vector<Commit>& out) {
  size_t i = 0;
  while (i < s.size()) {
    size_t j = s.find('\x1e', i);
    if (j == std::string::npos) j = s.size();
    std::string rec = s.substr(i, j - i);
    i = j + 1;
    while (!rec.empty() && (rec[0] == '\n' || rec[0] == '\r')) rec.erase(0, 1);
    if (rec.empty()) continue;
    auto f = Split(rec, '\x1f');
    if (f.size() < 6) continue;
    Commit c;
    c.hash = f[0];
    for (auto& p : Split(f[1], ' ')) if (!p.empty()) c.parents.push_back(p);
    c.author = f[2];
    c.time = _atoi64(f[3].c_str());
    ParseDecoration(f[4], c.refs);
    c.subject = f[5];
    if (f.size() > 6) c.email = f[6];
    out.push_back(std::move(c));
  }
}

static void ParseStatus(const std::string& s, RepoStatus& st) {
  size_t i = 0;
  auto next = [&](std::string& tok) {
    if (i >= s.size()) return false;
    size_t j = s.find('\0', i);
    if (j == std::string::npos) j = s.size();
    tok = s.substr(i, j - i);
    i = j + 1;
    return true;
  };
  std::string tok;
  while (next(tok)) {
    if (StartsWith(tok, "## ")) {
      std::string h = tok.substr(3);
      if (StartsWith(h, "No commits yet on ")) { st.noCommits = true; st.branch = h.substr(18); continue; }
      if (StartsWith(h, "Initial commit on ")) { st.noCommits = true; st.branch = h.substr(18); continue; }
      if (StartsWith(h, "HEAD (no branch)")) { st.detached = true; st.branch = "HEAD"; continue; }
      std::string track;
      size_t br = h.find(" [");
      if (br != std::string::npos) { track = h.substr(br + 2); h = h.substr(0, br); }
      size_t dots = h.find("...");
      if (dots != std::string::npos) { st.upstream = h.substr(dots + 3); h = h.substr(0, dots); }
      st.branch = h;
      size_t a = track.find("ahead ");
      if (a != std::string::npos) st.ahead = atoi(track.c_str() + a + 6);
      size_t b = track.find("behind ");
      if (b != std::string::npos) st.behind = atoi(track.c_str() + b + 7);
      if (track.find("gone") != std::string::npos) st.gone = true;
      continue;
    }
    if (tok.size() < 4) continue;
    FileChange f;
    f.x = tok[0];
    f.y = tok[1];
    f.path = tok.substr(3);
    if (f.x == 'R' || f.x == 'C' || f.y == 'R' || f.y == 'C') next(f.orig);
    auto is = [&](char a, char b) { return f.x == a && f.y == b; };
    f.conflicted = f.x == 'U' || f.y == 'U' || is('A', 'A') || is('D', 'D');
    st.files.push_back(std::move(f));
  }
}

void LoadRepo(const std::wstring& path, int nCommits, bool full, RepoData& d) {
  GitResult rs, rd, rl, rr, rt, rm;
  std::vector<std::thread> th;
  th.emplace_back([&] { rs = RunGit(path, {"status", "--porcelain=v1", "-z", "-b"}); });
  th.emplace_back([&] { rd = RunGit(path, {"rev-parse", "--absolute-git-dir"}); });
  if (full) {
    th.emplace_back([&, nCommits] {
      rl = RunGit(path, {"log", "--exclude=refs/stash", "--all", "--topo-order", "-n", std::to_string(nCommits),
                         "--format=%H%x1f%P%x1f%an%x1f%at%x1f%D%x1f%s%x1f%ae%x1e"});
    });
    th.emplace_back([&] {
      rr = RunGit(path, {"for-each-ref", "--format=%(refname)%1f%(upstream:short)%1f%(HEAD)%1f%(committerdate:unix)",
                         "refs/heads", "refs/remotes", "refs/tags"});
    });
    th.emplace_back([&] { rt = RunGit(path, {"stash", "list", "--format=%gd%x1f%s"}); });
    th.emplace_back([&] { rm = RunGit(path, {"remote"}); });
  }
  for (auto& t : th) t.join();

  if (!rd.ok()) {
    d.ok = false;
    d.error = rd.err.empty() ? "Git リポジトリを開けませんでした" : Trim(rd.err);
    return;
  }
  d.gitDir = Trim(rd.out);
  ParseStatus(rs.out, d.status);
  namespace fs = std::filesystem;
  fs::path g = fs::path(ToWide(d.gitDir));
  std::error_code ec;
  d.status.rebasing = fs::exists(g / L"rebase-merge", ec) || fs::exists(g / L"rebase-apply", ec);
  d.status.merging = fs::exists(g / L"MERGE_HEAD", ec);
  d.status.picking = fs::exists(g / L"CHERRY_PICK_HEAD", ec);
  d.status.reverting = fs::exists(g / L"REVERT_HEAD", ec);
  if (!full) return;

  ParseLog(rl.out, d.commits);
  LayoutGraph(d.commits, d.maxLanes);
  for (const auto& line : SplitLines(rr.out)) {
    auto f = Split(line, '\x1f');
    if (f.size() < 3) continue;
    BranchInfo b;
    const std::string& ref = f[0];
    if (StartsWith(ref, "refs/heads/")) { b.name = ref.substr(11); b.kind = 0; }
    else if (StartsWith(ref, "refs/remotes/")) {
      b.name = ref.substr(13);
      b.kind = 1;
      if (b.name.size() >= 5 && b.name.compare(b.name.size() - 5, 5, "/HEAD") == 0) continue;
    } else if (StartsWith(ref, "refs/tags/")) { b.name = ref.substr(10); b.kind = 2; }
    else continue;
    b.upstream = f[1];
    b.head = f[2] == "*";
    if (f.size() >= 4) b.time = atoll(f[3].c_str());
    d.branches.push_back(std::move(b));
  }
  // 「feature/x」のようなローカルのブランチ名を、リモートと取り違えていたら直す。
  for (auto& c : d.commits) {
    for (auto& r : c.refs) {
      if (r.kind != 1) continue;
      for (const auto& b : d.branches) {
        if (b.kind == 0 && b.name == r.name) { r.kind = 0; break; }
      }
    }
  }
  for (const auto& line : SplitLines(rt.out)) {
    auto f = Split(line, '\x1f');
    if (f.size() < 2) continue;
    d.stashes.push_back({f[0], f[1]});
  }
  for (const auto& line : SplitLines(rm.out)) {
    std::string r = Trim(line);
    if (!r.empty()) d.remotes.push_back(r);
  }
}

void LoadCommitDetail(const std::wstring& path, const std::string& hash, CommitDetail& d) {
  d.hash = hash;
  GitResult info, files;
  std::thread t([&] {
    info = RunGit(path, {"show", "-s", "--format=%an%x1f%ae%x1f%at%x1f%P%x1f%B", hash});
  });
  // 先に親を知る必要があるので、親だけ別に軽く取る
  GitResult p = RunGit(path, {"rev-list", "--parents", "-n", "1", hash});
  std::string parent;
  {
    auto f = Split(Trim(p.out), ' ');
    if (f.size() >= 2) parent = f[1];
  }
  const std::string base = parent.empty() ? "4b825dc642cb6eb9a060e54bf8d69288fbee4904" : parent;
  files = RunGit(path, {"diff", "--name-status", "-M", "-z", "--no-ext-diff", base, hash});
  t.join();
  d.parent = parent;
  if (!info.ok()) return;
  auto f = Split(info.out, '\x1f');
  if (f.size() >= 5) {
    d.author = f[0];
    d.email = f[1];
    d.date = FormatDateTime(_atoi64(f[2].c_str()));
    std::string msg = f[4];
    for (size_t i = 5; i < f.size(); ++i) msg += '\x1f' + f[i];
    d.message = Trim(msg);
  }
  const std::string& s = files.out;
  size_t i = 0;
  auto next = [&](std::string& tok) {
    if (i >= s.size()) return false;
    size_t j = s.find('\0', i);
    if (j == std::string::npos) j = s.size();
    tok = s.substr(i, j - i);
    i = j + 1;
    return true;
  };
  std::string st;
  while (next(st)) {
    if (st.empty()) continue;
    FileEntry e;
    e.st = st[0];
    if (e.st == 'R' || e.st == 'C') { next(e.orig); next(e.path); }
    else next(e.path);
    d.files.push_back(std::move(e));
  }
  d.ok = true;
}

std::vector<DiffLine> ParseDiff(const std::string& diff, size_t maxLines) {
  std::vector<DiffLine> out;
  bool inHunk = false;
  int oldNo = 0, newNo = 0;
  for (const std::string& raw : SplitLines(diff)) {
    if (out.size() >= maxLines) {
      out.push_back({'h', 0, 0, "…（長いので ここから先は表示していません）"});
      break;
    }
    if (StartsWith(raw, "@@")) {
      inHunk = true;
      // @@ -a,b +c,d @@ 見出し
      size_t m = raw.find('-');
      size_t p = raw.find('+', m);
      if (m != std::string::npos) oldNo = atoi(raw.c_str() + m + 1);
      if (p != std::string::npos) newNo = atoi(raw.c_str() + p + 1);
      out.push_back({'@', 0, 0, raw});
      continue;
    }
    if (!inHunk) {
      if (StartsWith(raw, "Binary files") || StartsWith(raw, "GIT binary patch"))
        out.push_back({'h', 0, 0, "バイナリ ファイルです（中身は表示しません）"});
      continue;
    }
    DiffLine l;
    std::string text = raw.size() > 0 ? raw.substr(1) : "";
    std::string expanded;
    for (char ch : text) {
      if (ch == '\t') expanded += "    ";
      else expanded += ch;
    }
    if (raw.empty()) { l.type = ' '; l.oldNo = oldNo++; l.newNo = newNo++; }
    else if (raw[0] == '+') { l.type = '+'; l.newNo = newNo++; }
    else if (raw[0] == '-') { l.type = '-'; l.oldNo = oldNo++; }
    else if (raw[0] == '\\') { l.type = 'h'; expanded = "改行コードが末尾にありません"; }
    else { l.type = ' '; l.oldNo = oldNo++; l.newNo = newNo++; }
    l.text = std::move(expanded);
    out.push_back(std::move(l));
  }
  return out;
}

}  // namespace kgit
