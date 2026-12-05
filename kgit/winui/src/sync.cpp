#include "sync.h"

#include <windows.h>
#include <shellapi.h>

#include <filesystem>
#include <fstream>
#include <mutex>
#include <thread>

#include "git.h"
#include "settings.h"

using namespace kgit;

namespace kg {

SyncOutcome SyncRepo(const std::string& repoPath, int attempts, bool pull) {
  SyncOutcome o;
  o.path = repoPath;
  std::string name = BaseName(repoPath);
  std::wstring path = ToWide(repoPath);
  GitResult f;
  for (int attempt = 0; attempt < attempts; ++attempt) {
    f = RunGit(path, {"fetch", "--all", "--prune", "--jobs=4"});
    if (f.ok()) break;
    if (attempt + 1 < attempts) Sleep(15000);  // 起動直後はネットワークが未接続のことがある
  }
  if (!f.ok()) {
    o.line = name + ": Fetch に失敗しました（ネットワークか認証）";
    o.failed = true;
    return o;
  }
  RepoData d;
  LoadRepo(path, 0, false, d);
  const RepoStatus& st = d.status;
  o.behind = st.behind;
  if (d.ok && st.behind > 0 && !st.upstream.empty()) {  // 取り込む前に 何が来るのかを 控える
    o.tip = Trim(RunGit(path, {"rev-parse", "--short=12", "@{u}"}).out);
    auto lg = RunGit(path, {"log", "-n", "5", "--format=%an: %s", "HEAD..@{u}"});
    o.commits = Trim(lg.out);
  }
  if (!d.ok) { o.line = name + ": リポジトリを開けませんでした"; o.failed = true; }
  else if (!pull) o.line = name + (st.behind > 0 ? ": " + std::to_string(st.behind) + " 件の新しい変更があります" : ": 最新です");
  else if (st.InTrouble()) o.line = name + ": 作業の途中なので Fetch だけにしました";
  else if (!st.files.empty()) o.line = name + ": 変更があるので Fetch だけにしました";
  else if (st.upstream.empty()) o.line = name + ": 追跡先がないので Fetch だけにしました";
  else if (st.behind > 0 && st.ahead == 0) {
    GitResult p = RunGit(path, {"pull", "--ff-only"});  // 作業中のファイルや手元のコミットを壊さない
    if (p.ok()) { o.line = name + ": " + std::to_string(st.behind) + " 件の更新を取り込みました"; o.updated = true; }
    else { o.line = name + ": Pull に失敗しました"; o.failed = true; }
  } else if (st.behind > 0) o.line = name + ": 手元にも未 Push のコミットがあるので Fetch だけにしました";
  else o.line = name + ": 最新です";
  return o;
}

static LRESULT CALLBACK AutoProc(HWND h, UINT m, WPARAM w, LPARAM l) {
  if (m == WM_TIMER) { PostQuitMessage(0); return 0; }
  return DefWindowProcW(h, m, w, l);
}

int RunAuto(void* hInstance) {
  HINSTANCE hi = (HINSTANCE)hInstance;
  InitProcessEnv();
  Settings s;
  LoadSettings(s);
  std::mutex mu;
  std::vector<std::thread> th;
  std::vector<std::string> lines;
  int updated = 0, failed = 0, repos = 0;
  for (const auto& r : s.repos) {
    if (!r.autoSync) continue;
    ++repos;
    th.emplace_back([&, r] {
      SyncOutcome o = SyncRepo(r.path, 4, true);
      std::lock_guard<std::mutex> lk(mu);
      lines.push_back(o.line);
      if (o.updated) ++updated;
      if (o.failed) ++failed;
    });
  }
  for (auto& t : th) t.join();

  std::wstring logPath = DataDir() + L"\\autosync.log";
  std::error_code ec;
  if (std::filesystem::exists(logPath, ec) && std::filesystem::file_size(logPath, ec) > 64 * 1024) std::filesystem::remove(logPath, ec);
  {
    std::ofstream f(logPath, std::ios::app);
    f << FormatDateTime(time(nullptr)) << "  自動同期（" << repos << " 件）\n";
    for (const auto& l : lines) f << "  " << l << "\n";
  }
  if (updated == 0 && failed == 0) return 0;

  WNDCLASSW wc{};
  wc.lpfnWndProc = AutoProc;
  wc.hInstance = hi;
  wc.lpszClassName = L"KGitAuto";
  RegisterClassW(&wc);
  HWND h = CreateWindowExW(WS_EX_TOOLWINDOW, wc.lpszClassName, L"KGit", WS_POPUP, 0, 0, 0, 0, nullptr, nullptr, hi, nullptr);
  std::string text;
  if (updated > 0) text += std::to_string(updated) + " 件のリポジトリを 最新にしました。\n";
  if (failed > 0) text += std::to_string(failed) + " 件で うまくいきませんでした。\n";
  int shown = 0;
  for (const auto& l : lines) {
    if (l.find("最新です") != std::string::npos || l.find("Fetch だけ") != std::string::npos) continue;
    if (shown++ >= 2) break;
    text += l + "\n";
  }
  NOTIFYICONDATAW nid{sizeof nid};
  nid.hWnd = h;
  nid.uID = 1;
  nid.uFlags = NIF_ICON | NIF_INFO | NIF_TIP;
  nid.hIcon = LoadIconW(hi, MAKEINTRESOURCEW(1));
  wcsncpy_s(nid.szTip, L"KGit", _TRUNCATE);
  wcsncpy_s(nid.szInfoTitle, L"KGit  自動同期", _TRUNCATE);
  wcsncpy_s(nid.szInfo, ToWide(text).c_str(), _TRUNCATE);
  nid.dwInfoFlags = NIIF_INFO;
  Shell_NotifyIconW(NIM_ADD, &nid);
  SetTimer(h, 1, 9000, nullptr);
  MSG msg;
  while (GetMessageW(&msg, nullptr, 0, 0) > 0) { TranslateMessage(&msg); DispatchMessageW(&msg); }
  Shell_NotifyIconW(NIM_DELETE, &nid);
  return 0;
}

}  // namespace kg
