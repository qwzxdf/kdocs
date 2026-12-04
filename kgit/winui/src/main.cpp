// KGit（WinUI 3 版）。コードだけで UI を組む（XAML ファイルは使わない）。
//   kgit_winui.exe          通常起動
//   kgit_winui.exe --auto   Windows 起動時の自動同期（ウィンドウなし）
#include <windows.h>
#include <shellapi.h>
#include <shobjidl.h>
#include <dwmapi.h>
#include <unknwn.h>

#include <winrt/Windows.ApplicationModel.DataTransfer.h>
#include <winrt/Windows.Foundation.Collections.h>
#include <winrt/Windows.Foundation.h>
#include <winrt/Windows.Graphics.h>
#include <winrt/Windows.UI.h>
#include <winrt/Microsoft.UI.Dispatching.h>
#include <winrt/Microsoft.UI.Text.h>
#include <winrt/Microsoft.UI.Windowing.h>
#include <winrt/Microsoft.UI.Xaml.Controls.Primitives.h>
#include <winrt/Microsoft.UI.Xaml.Controls.h>
#include <winrt/Microsoft.UI.Xaml.Input.h>
#include <winrt/Microsoft.UI.Xaml.Markup.h>
#include <winrt/Microsoft.UI.Xaml.Media.h>
#include <winrt/Microsoft.UI.Xaml.XamlTypeInfo.h>
#include <winrt/Microsoft.UI.Xaml.h>

#include <MddBootstrap.h>
#include <WindowsAppSDK-VersionInfo.h>
#include <microsoft.ui.xaml.window.h>

#include <algorithm>
#include <fstream>
#include <functional>
#include <future>
#include <memory>
#include <sstream>
#include <thread>

#include "git.h"
#include "settings.h"
#include "sync.h"

using namespace winrt;
using namespace winrt::Microsoft::UI::Xaml;
namespace Ctl = winrt::Microsoft::UI::Xaml::Controls;
namespace Media = winrt::Microsoft::UI::Xaml::Media;

namespace {

// 起動の各区間の時間を測る（KGIT_TRACE があれば、ファイルに書く）
struct Trace {
  std::vector<std::pair<const char*, double>> marks;
  LARGE_INTEGER f{}, t0{};
  Trace() { QueryPerformanceFrequency(&f); QueryPerformanceCounter(&t0); }
  void Mark(const char* n) {
    LARGE_INTEGER t;
    QueryPerformanceCounter(&t);
    marks.push_back({n, (double)(t.QuadPart - t0.QuadPart) * 1000.0 / (double)f.QuadPart});
  }
  void Dump() {
    wchar_t path[MAX_PATH];
    if (!GetEnvironmentVariableW(L"KGIT_TRACE", path, MAX_PATH)) return;
    std::ofstream o(path, std::ios::trunc);
    double prev = 0;
    for (auto& m : marks) {
      o << m.first << ": " << (int)m.second << " ms (+" << (int)(m.second - prev) << ")" << '\n';
      prev = m.second;
    }
  }
} g_trace;

using Cmd = std::vector<std::string>;
using kgit::FileChange;
using kgit::GitResult;
using kgit::RepoData;

static hstring H(const std::string& s) { return hstring(kgit::ToWide(s)); }

// ---------------------------------------------------------------- 全体の状態
struct Globals {
  Window window{nullptr};
  Ctl::Grid root{nullptr};
  Ctl::Grid themeRoot{nullptr};
  winrt::Microsoft::UI::Dispatching::DispatcherQueue dq{nullptr};
  kg::Settings set;

  int cur = -1;
  int gen = 0;
  int seq = 0, applied = 0;
  RepoData data;
  bool loaded = false;
  bool busy = false;
  long long lastFetch = 0;
  std::string selPath;

  // 自動 Fetch / Pull
  bool autoRunning = false;
  ULONGLONG nextAuto = 0;
  winrt::Microsoft::UI::Dispatching::DispatcherQueueTimer timer{nullptr};

  // 画面部品
  Ctl::DropDownButton repoBtn{nullptr}, branchBtn{nullptr};
  Ctl::Button syncBtn{nullptr};
  Ctl::TextBlock syncMain{nullptr}, syncSub{nullptr};
  Ctl::TextBlock status{nullptr};
  Ctl::ProgressRing busyRing{nullptr};
  Ctl::SelectorBar tabs{nullptr};
  Ctl::Grid changesPane{nullptr};
  Ctl::TextBox summary{nullptr}, body{nullptr};
  Ctl::Button commitBtn{nullptr};
  Ctl::TextBlock diffTitle{nullptr};
  std::vector<kgit::DiffLine> diffLines;
  int syncMode = 0;
} G;

// ---------------------------------------------------------------- 小さな部品
static void Bg(std::function<void()> work, std::function<void()> done) {
  auto dq = G.dq;
  std::thread([work = std::move(work), done = std::move(done), dq] {
    work();
    dq.TryEnqueue([done] { done(); });
  }).detach();
}

static std::string CurPath() { return G.cur >= 0 && G.cur < (int)G.set.repos.size() ? G.set.repos[(size_t)G.cur].path : std::string(); }
static std::wstring CurW() { return kgit::ToWide(CurPath()); }

static void SetStatus(const std::string& t, bool err = false) {
  if (!G.status) return;
  G.status.Text(H(t));
  G.status.Opacity(err ? 1.0 : 0.7);
}

static Ctl::TextBlock TB(const std::wstring& t, double size = 14, bool bold = false, double opacity = 1.0) {
  Ctl::TextBlock b;
  b.Text(t);
  b.FontSize(size);
  if (bold) b.FontWeight(winrt::Microsoft::UI::Text::FontWeights::SemiBold());
  b.Opacity(opacity);
  b.TextTrimming(TextTrimming::CharacterEllipsis);
  b.VerticalAlignment(VerticalAlignment::Center);
  return b;
}

static Media::SolidColorBrush Argb(uint8_t a, uint8_t r, uint8_t g, uint8_t b) {
  return Media::SolidColorBrush(Windows::UI::ColorHelper::FromArgb(a, r, g, b));
}

static Style ResStyle(const wchar_t* key) {
  try { return Application::Current().Resources().Lookup(box_value(key)).as<Style>(); } catch (...) { return nullptr; }
}

static fire_and_forget Dialog(hstring title, hstring text, hstring ok, std::function<void()> yes) {
  Ctl::ContentDialog d;
  d.XamlRoot(G.root.XamlRoot());
  d.Title(box_value(title));
  Ctl::TextBlock t;
  t.Text(text);
  t.TextWrapping(TextWrapping::Wrap);
  t.IsTextSelectionEnabled(true);
  Ctl::ScrollViewer sv;
  sv.MaxHeight(360);
  sv.Content(t);
  d.Content(sv);
  if (yes) {
    d.PrimaryButtonText(ok);
    d.CloseButtonText(L"キャンセル");
    d.DefaultButton(Ctl::ContentDialogButton::Primary);
  } else {
    d.CloseButtonText(L"閉じる");
  }
  auto r = co_await d.ShowAsync();
  if (yes && r == Ctl::ContentDialogResult::Primary) yes();
}

static void Confirm(const std::string& title, const std::string& text, const std::string& ok, std::function<void()> yes) {
  Dialog(H(title), H(text), H(ok), std::move(yes));
}

static void CopyText(const std::string& s) {
  Windows::ApplicationModel::DataTransfer::DataPackage dp;
  dp.SetText(H(s));
  Windows::ApplicationModel::DataTransfer::Clipboard::SetContent(dp);
}

static HWND WindowHandle() {
  HWND hwnd = nullptr;
  G.window.as<::IWindowNative>()->get_WindowHandle(&hwnd);
  return hwnd;
}

static std::string PickFolder() {
  std::string out;
  IFileOpenDialog* dlg = nullptr;
  if (SUCCEEDED(CoCreateInstance(CLSID_FileOpenDialog, nullptr, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&dlg)))) {
    DWORD o = 0;
    dlg->GetOptions(&o);
    dlg->SetOptions(o | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM);
    if (SUCCEEDED(dlg->Show(WindowHandle()))) {
      IShellItem* it = nullptr;
      if (SUCCEEDED(dlg->GetResult(&it))) {
        PWSTR p = nullptr;
        if (SUCCEEDED(it->GetDisplayName(SIGDN_FILESYSPATH, &p))) { out = kgit::ToUtf8(p); CoTaskMemFree(p); }
        it->Release();
      }
    }
    dlg->Release();
  }
  return out;
}

// 仮想化された一覧（見えている行だけ、行の UI を作る）
struct VList {
  Ctl::ListView lv{nullptr};
  std::function<UIElement(int)> make;
  void Init(Style itemStyle) {
    lv = Ctl::ListView();
    lv.SelectionMode(Ctl::ListViewSelectionMode::None);
    if (itemStyle) lv.ItemContainerStyle(itemStyle);
    // 行の入れ物（ContentControl）だけを XAML で作り、中身は見えるときにコードで作る
    lv.ItemTemplate(Markup::XamlReader::Load(
        L"<DataTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation'>"
        L"<ContentControl HorizontalContentAlignment='Stretch' HorizontalAlignment='Stretch'/></DataTemplate>").as<DataTemplate>());
    lv.ContainerContentChanging([this](Ctl::ListViewBase const&, Ctl::ContainerContentChangingEventArgs const& a) {
      auto host = a.ItemContainer().ContentTemplateRoot().try_as<Ctl::ContentControl>();
      if (!host) return;
      if (a.InRecycleQueue()) { host.Content(nullptr); return; }
      host.Content(make(unbox_value<int>(a.Item())));
    });
  }
  void Set(int n) {
    std::vector<Windows::Foundation::IInspectable> v;
    v.reserve((size_t)n);
    for (int i = 0; i < n; ++i) v.push_back(box_value(i));
    lv.ItemsSource(single_threaded_vector(std::move(v)));
  }
};
static VList g_changes, g_history, g_diff;

static Style CompactItemStyle(int minH, int padL) {
  std::wstring x = L"<Style TargetType='ListViewItem' xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation'>"
                   L"<Setter Property='MinHeight' Value='" + std::to_wstring(minH) + L"'/>"
                   L"<Setter Property='Padding' Value='" + std::to_wstring(padL) + L",0,8,0'/>"
                   L"<Setter Property='HorizontalContentAlignment' Value='Stretch'/></Style>";
  return Markup::XamlReader::Load(x).as<Style>();
}

// ---------------------------------------------------------------- 読み込みと操作
static void Refresh();
static void LoadCur(bool full);

static void ApplyData(const std::shared_ptr<RepoData>& d, bool full, int seq) {
  if (seq < G.applied) return;
  G.applied = seq;
  if (!d->ok) {
    G.data = RepoData();
    G.loaded = true;
    SetStatus("リポジトリを開けません：" + d->error, true);
    Refresh();
    return;
  }
  if (full) G.data = std::move(*d);
  else { G.data.status = std::move(d->status); G.data.gitDir = d->gitDir; }
  G.loaded = true;
  Refresh();
}

// 起動の Bootstrap（約 120ms）と並べて、先に git を走らせておいた結果
static std::shared_future<std::shared_ptr<RepoData>> g_pre;
static std::string g_preRepo;

static void LoadCur(bool full) {
  if (G.cur < 0) return;
  int gen = G.gen, seq = ++G.seq;
  std::wstring path = CurW();
  auto data = std::make_shared<RepoData>();
  if (full && g_pre.valid() && CurPath() == g_preRepo) {
    auto fut = g_pre;
    g_pre = {};
    Bg([=] { *data = *fut.get(); }, [=] { if (gen == G.gen) ApplyData(data, true, seq); });
    return;
  }
  Bg([=] { kgit::LoadRepo(path, 400, full, *data); }, [=] { if (gen == G.gen) ApplyData(data, full, seq); });
}

static void BackgroundFetch() {
  if (G.cur < 0 || G.data.remotes.empty()) return;
  int gen = G.gen;
  std::wstring path = CurW();
  auto res = std::make_shared<GitResult>();
  Bg([=] { *res = kgit::RunGit(path, {"fetch", "--all", "--prune"}); },
     [=] {
       if (gen != G.gen) return;
       if (res->ok()) { G.lastFetch = (long long)time(nullptr); LoadCur(true); }
       else SetStatus("自動の Fetch に失敗しました（オフラインか、認証が必要かもしれません）", true);
     });
}

static void RunOp(const std::string& label, std::vector<Cmd> cmds, bool full = true, std::function<void()> after = {}) {
  if (G.cur < 0 || G.busy) return;
  G.busy = true;
  G.busyRing.IsActive(true);
  SetStatus(label + "…");
  int gen = G.gen, seq = ++G.seq;
  std::wstring path = CurW();
  auto data = std::make_shared<RepoData>();
  auto fail = std::make_shared<std::string>();
  auto fetched = std::make_shared<bool>(false);
  Bg([=] {
       for (const auto& c : cmds) {
         GitResult r = kgit::RunGit(path, c);
         if (!r.ok()) { *fail = kgit::Trim(r.err.empty() ? r.out : r.err); if (fail->empty()) *fail = "git " + c[0] + " が失敗しました"; break; }
         if (c[0] == "fetch") *fetched = true;
       }
       kgit::LoadRepo(path, 400, full, *data);
     },
     [=] {
       G.busy = false;
       G.busyRing.IsActive(false);
       if (gen != G.gen) return;
       if (*fetched) G.lastFetch = (long long)time(nullptr);
       ApplyData(data, full, seq);
       if (!fail->empty()) { SetStatus(label + "に失敗しました", true); Dialog(H(label + "に失敗しました"), H(*fail), L"", nullptr); }
       else { SetStatus(label + "が終わりました"); if (after) after(); }
     });
}

static std::string RemoteName() {
  for (const auto& r : G.data.remotes) if (r == "origin") return r;
  return G.data.remotes.empty() ? std::string("origin") : G.data.remotes[0];
}

static void DoFetch() { RunOp("Fetch", {{"fetch", "--all", "--prune"}}); }
static void DoPull() {
  if (G.data.status.upstream.empty()) { Dialog(L"Pull できません", L"このブランチには、取り込み元（追跡先）が決まっていません。\n先に Push すると、送り先が設定されます。", L"", nullptr); return; }
  Cmd c = G.set.pullMode == 0 ? Cmd{"pull", "--ff-only"} : G.set.pullMode == 1 ? Cmd{"pull", "--rebase"} : Cmd{"pull", "--no-rebase", "--no-edit"};
  RunOp("Pull", {c});
}
static Cmd PushCmd() {
  if (!G.data.status.upstream.empty() && !G.data.status.gone) return {"push"};
  return {"push", "-u", RemoteName(), "HEAD"};
}
static void DoPush() {
  if (G.data.status.detached) { Dialog(L"Push できません", L"いまは、どのブランチにもいない状態（detached HEAD）です。", L"", nullptr); return; }
  if (G.data.remotes.empty()) { Dialog(L"Push できません", L"このリポジトリには、リモートが登録されていません。", L"", nullptr); return; }
  RunOp("Push", {PushCmd()});
}

static void DoCommit() {
  std::string sum = kgit::Trim(kgit::ToUtf8(std::wstring(G.summary.Text())));
  std::string body = kgit::Trim(kgit::ToUtf8(std::wstring(G.body.Text())));
  if (sum.empty()) { SetStatus("コミットの要約（1 行目）を書いてください", true); return; }
  bool anyStaged = false, anyChange = false;
  for (const auto& f : G.data.status.files) {
    if (f.conflicted) { SetStatus("競合が残っています。先に解決してください", true); return; }
    anyChange = true;
    if (f.staged()) anyStaged = true;
  }
  std::vector<Cmd> cmds;
  if (!anyStaged) {
    if (!anyChange) { SetStatus("コミットする変更がありません", true); return; }
    if (!G.set.stageAllIfEmpty) { SetStatus("ステージされた変更がありません。チェックを入れてください", true); return; }
    cmds.push_back({"add", "-A"});
  }
  Cmd c = {"commit", "-m", sum};
  if (!body.empty()) { c.push_back("-m"); c.push_back(body); }
  cmds.push_back(c);
  RunOp("コミット", cmds, true, [] { G.summary.Text(L""); G.body.Text(L""); });
}

// ---------------------------------------------------------------- .gitignore
static bool AppendGitignore(const std::string& pattern) {
  std::wstring path = CurW() + L"\\.gitignore";
  std::string text;
  { std::ifstream in(path, std::ios::binary); std::stringstream ss; ss << in.rdbuf(); text = ss.str(); }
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

static std::vector<std::string> SplitNul(const std::string& s) {
  std::vector<std::string> v;
  std::string cur;
  for (char c : s) { if (c == '\0') { if (!cur.empty()) v.push_back(cur); cur.clear(); } else cur += c; }
  if (!cur.empty()) v.push_back(cur);
  return v;
}

static void OfferUntrack(const std::vector<std::string>& files, const std::string& head, const Cmd& rm) {
  if (files.empty()) { LoadCur(true); return; }
  std::string d = head + "\nGit の管理から外します（ファイルは手元に残ります）。\n\n";
  for (size_t i = 0; i < files.size() && i < 8; ++i) d += "  " + files[i] + "\n";
  if (files.size() > 8) d += "  …ほか " + std::to_string(files.size() - 8) + " 件\n";
  LoadCur(true);
  Confirm("追跡をやめる", d, "追跡をやめる", [rm] { RunOp("追跡をやめる", {rm}); });
}

static void IgnorePattern(const std::string& pattern, const std::string& pathspec, bool tracked) {
  bool added = AppendGitignore(pattern);
  SetStatus(added ? "「" + pattern + "」を .gitignore に足しました" : "「" + pattern + "」は、すでに .gitignore にあります");
  if (!tracked) { LoadCur(true); return; }
  int gen = G.gen;
  auto res = std::make_shared<GitResult>();
  std::wstring path = CurW();
  Bg([=] { *res = kgit::RunGit(path, {"ls-files", "-z", "--", pathspec}); },
     [=] {
       if (gen != G.gen) return;
       auto files = SplitNul(res->out);
       OfferUntrack(files, "「" + pattern + "」を .gitignore に足しました。\nでも、すでに追跡されている " + std::to_string(files.size()) + " 件は、.gitignore だけでは外れません。",
                    {"rm", "-r", "--cached", "--ignore-unmatch", "--", pathspec});
     });
}

static void ApplyIgnoreToTracked() {
  int gen = G.gen;
  auto res = std::make_shared<GitResult>();
  std::wstring path = CurW();
  Bg([=] { *res = kgit::RunGit(path, {"ls-files", "-z", "-c", "-i", "--exclude-standard"}); },
     [=] {
       if (gen != G.gen) return;
       auto files = SplitNul(res->out);
       if (files.empty()) { SetStatus(".gitignore に合うのに追跡されているファイルは、ありません"); return; }
       Cmd c = {"rm", "-r", "--cached", "--ignore-unmatch", "--"};
       for (const auto& f : files) c.push_back(f);
       OfferUntrack(files, ".gitignore に合うのに、まだ追跡されているファイルが " + std::to_string(files.size()) + " 件あります。", c);
     });
}

static void OpenGitignore() {
  std::wstring p = CurW() + L"\\.gitignore";
  if (GetFileAttributesW(p.c_str()) == INVALID_FILE_ATTRIBUTES) std::ofstream(p, std::ios::binary).put('\n');
  ShellExecuteW(nullptr, L"open", p.c_str(), nullptr, nullptr, SW_SHOWNORMAL);
}

// ---------------------------------------------------------------- 差分
static void OpenDiff(const std::string& title, Cmd cmd) {
  if (G.cur < 0) return;
  G.diffTitle.Text(H(title));
  int gen = G.gen;
  std::wstring path = CurW();
  auto res = std::make_shared<GitResult>();
  Bg([=] { *res = kgit::RunGit(path, cmd); },
     [=] {
       if (gen != G.gen) return;
       G.diffLines = kgit::ParseDiff(res->out, 20000);
       if (G.diffLines.empty()) {
         kgit::DiffLine l;
         l.type = 'h';
         l.text = res->out.empty() ? "（差分はありません）" : "（テキストの差分として表示できません）";
         G.diffLines.push_back(l);
       }
       g_diff.Set((int)G.diffLines.size());
     });
}

static void OpenChangeDiff(const FileChange& f) {
  G.selPath = f.path;
  if (f.untracked()) OpenDiff(f.path, {"diff", "--no-index", "--no-color", "--", "NUL", f.path});
  else OpenDiff(f.path, {"diff", G.data.status.noCommits ? "--cached" : "HEAD", "--no-color", "--", f.path});
}

// ---------------------------------------------------------------- 行の組み立て
static UIElement DiffRow(int i) {
  const auto& l = G.diffLines[(size_t)i];
  Ctl::Grid g;
  for (double w : {48.0, 48.0}) { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromPixels(w)); g.ColumnDefinitions().Append(c); }
  Ctl::ColumnDefinition rest;
  rest.Width(GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  g.ColumnDefinitions().Append(rest);
  Media::FontFamily mono(L"Consolas");
  auto num = [&](int n, int col) {
    auto t = TB(n > 0 ? std::to_wstring(n) : L"", 12, false, 0.5);
    t.FontFamily(mono);
    t.HorizontalAlignment(HorizontalAlignment::Right);
    t.Margin(ThicknessHelper::FromLengths(0, 0, 8, 0));
    Ctl::Grid::SetColumn(t, col);
    g.Children().Append(t);
  };
  if (l.type != '@' && l.type != 'h') { num(l.oldNo, 0); num(l.newNo, 1); }
  std::string prefix = l.type == '+' ? "+ " : l.type == '-' ? "- " : "  ";
  auto t = TB(kgit::ToWide((l.type == '@' || l.type == 'h') ? l.text : prefix + l.text), 13, l.type == '@');
  t.FontFamily(mono);
  t.TextTrimming(TextTrimming::None);
  t.TextWrapping(TextWrapping::NoWrap);
  Ctl::Grid::SetColumn(t, 2);
  g.Children().Append(t);
  if (l.type == '+') g.Background(Argb(46, 60, 190, 80));
  else if (l.type == '-') g.Background(Argb(46, 230, 70, 70));
  else if (l.type == '@') g.Background(Argb(30, 80, 140, 255));
  return g;
}

static std::string StatusWord(const FileChange& f) {
  char c = f.conflicted ? '!' : f.untracked() ? 'A' : (f.staged() && f.x != ' ' ? f.x : f.y);
  return std::string(1, c);
}

static Ctl::MenuFlyoutItem MenuItem(const std::wstring& text, std::function<void()> fn) {
  Ctl::MenuFlyoutItem mi;
  mi.Text(text);
  mi.Click([fn](auto&&, auto&&) { fn(); });
  return mi;
}

static UIElement ChangeRow(int i) {
  const FileChange f = G.data.status.files[(size_t)i];
  Ctl::Grid g;
  g.ColumnSpacing(6);
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromPixels(32)); g.ColumnDefinitions().Append(c); }
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromPixels(22)); g.ColumnDefinitions().Append(c); }
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromValueAndType(1, GridUnitType::Star)); g.ColumnDefinitions().Append(c); }
  Ctl::CheckBox cb;
  cb.MinWidth(0);
  cb.IsChecked(f.staged());
  std::string path = f.path;
  cb.Click([cb, path](auto&&, auto&&) {
    bool on = cb.IsChecked().Value();
    if (on) RunOp("ステージ", {{"add", "--", path}}, false);
    else if (G.data.status.noCommits) RunOp("ステージ解除", {{"rm", "--cached", "-r", "--", path}}, false);
    else RunOp("ステージ解除", {{"restore", "--staged", "--", path}}, false);
  });
  Ctl::Grid::SetColumn(cb, 0);
  g.Children().Append(cb);
  auto badge = TB(kgit::ToWide(StatusWord(f)), 12, true);
  badge.HorizontalAlignment(HorizontalAlignment::Center);
  Ctl::Grid::SetColumn(badge, 1);
  g.Children().Append(badge);
  size_t slash = f.path.find_last_of('/');
  std::string name = slash == std::string::npos ? f.path : f.path.substr(slash + 1);
  std::string dir = slash == std::string::npos ? "" : f.path.substr(0, slash + 1);
  Ctl::StackPanel sp;
  sp.Orientation(Ctl::Orientation::Horizontal);
  sp.Spacing(8);
  sp.Children().Append(TB(kgit::ToWide(name), 14));
  sp.Children().Append(TB(kgit::ToWide(dir), 12, false, 0.55));
  Ctl::Grid::SetColumn(sp, 2);
  g.Children().Append(sp);

  // 右クリック
  Ctl::MenuFlyout m;
  bool untr = f.untracked();
  m.Items().Append(MenuItem(untr ? L"ファイルを消す…" : L"変更を破棄…", [f] {
    if (f.untracked()) Confirm("新しいファイルを消す", "「" + f.path + "」を消します。元に戻せません。", "消す", [f] { RunOp("ファイルを消す", {{"clean", "-f", "--", f.path}}); });
    else Confirm("変更を破棄", "「" + f.path + "」の変更を捨てて、最後のコミットの状態に戻します。元に戻せません。", "破棄する",
                 [f] { RunOp("変更を破棄", {{"restore", "--source=HEAD", "--staged", "--worktree", "--", f.path}}); });
  }));
  m.Items().Append(MenuItem(L"エクスプローラーで表示", [f] {
    std::wstring arg = L"/select,\"" + CurW() + L"\\" + kgit::ToWide(f.path) + L"\"";
    for (auto& ch : arg) if (ch == L'/') ch = L'\\';
    ShellExecuteW(nullptr, L"open", L"explorer.exe", arg.c_str(), nullptr, SW_SHOWNORMAL);
  }));
  m.Items().Append(MenuItem(L"パスをコピー", [f] { CopyText(f.path); }));
  m.Items().Append(Ctl::MenuFlyoutSeparator());
  {
    bool isDir = !f.path.empty() && f.path.back() == '/';
    std::string clean = isDir ? f.path.substr(0, f.path.size() - 1) : f.path;
    size_t sl = clean.find_last_of('/');
    std::string nm = sl == std::string::npos ? clean : clean.substr(sl + 1);
    size_t dot = nm.find_last_of('.');
    std::string ext = (dot == std::string::npos || dot == 0) ? "" : nm.substr(dot);
    std::string dr = sl == std::string::npos ? "" : clean.substr(0, sl);
    bool tr = !untr;
    Ctl::MenuFlyoutSubItem sub;
    sub.Text(L"ignore（管理に入れない）");
    auto sitem = [&](const std::string& t, std::function<void()> fn) { sub.Items().Append(MenuItem(kgit::ToWide(t), fn)); };
    sitem(isDir ? "このフォルダーを ignore する" : "このファイルを ignore する", [=] { IgnorePattern("/" + clean + (isDir ? "/" : ""), clean, tr); });
    if (!isDir && !ext.empty()) sitem("拡張子 *" + ext + " のファイルを、すべて ignore する", [=] { IgnorePattern("*" + ext, "*" + ext, tr); });
    if (!dr.empty()) sitem("フォルダー " + dr + "/ ごと ignore する", [=] { IgnorePattern("/" + dr + "/", dr, tr); });
    if (!isDir) sitem("同じ名前（" + nm + "）を、どこでも ignore する", [=] { IgnorePattern(nm, ":(glob)**/" + nm, tr); });
    sub.Items().Append(Ctl::MenuFlyoutSeparator());
    sitem(".gitignore に合うのに追跡中のファイルを、外す…", [] { ApplyIgnoreToTracked(); });
    sitem(".gitignore を開く", [] { OpenGitignore(); });
    m.Items().Append(sub);
    if (tr) m.Items().Append(MenuItem(L"追跡をやめる（ファイルは残す）…", [clean] {
      Confirm("追跡をやめる", "「" + clean + "」を Git の管理から外します。ファイルは手元に残ります。", "追跡をやめる",
              [clean] { RunOp("追跡をやめる", {{"rm", "-r", "--cached", "--", clean}}); });
    }));
  }
  g.ContextFlyout(m);
  g.Tapped([f](auto&&, auto&&) { OpenChangeDiff(f); });
  g.Background(Argb(1, 0, 0, 0));  // 透明な所も、押せるようにする
  return g;
}

static UIElement HistoryRow(int i) {
  const kgit::Commit& c = G.data.commits[(size_t)i];
  Ctl::Grid g;
  g.ColumnSpacing(10);
  { Ctl::ColumnDefinition cd; cd.Width(GridLengthHelper::FromValueAndType(1, GridUnitType::Star)); g.ColumnDefinitions().Append(cd); }
  { Ctl::ColumnDefinition cd; cd.Width(GridLengthHelper::Auto()); g.ColumnDefinitions().Append(cd); }
  Ctl::StackPanel sp;
  sp.Orientation(Ctl::Orientation::Horizontal);
  sp.Spacing(6);
  for (const auto& r : c.refs) {
    Ctl::Border b;
    b.CornerRadius(CornerRadiusHelper::FromUniformRadius(4));
    b.Padding(ThicknessHelper::FromLengths(6, 1, 6, 1));
    b.Background(r.kind == 2 ? Argb(70, 200, 160, 40) : r.kind == 1 ? Argb(60, 90, 140, 255) : Argb(70, 40, 160, 90));
    b.Child(TB(kgit::ToWide((r.head ? "● " : "") + r.name), 12));
    sp.Children().Append(b);
  }
  sp.Children().Append(TB(kgit::ToWide(c.subject), 14));
  Ctl::Grid::SetColumn(sp, 0);
  g.Children().Append(sp);
  auto meta = TB(kgit::ToWide(c.author + "  " + kgit::FormatRelTime(c.time)), 12, false, 0.55);
  Ctl::Grid::SetColumn(meta, 1);
  g.Children().Append(meta);
  std::string hash = c.hash, subj = c.subject;
  g.Tapped([hash, subj](auto&&, auto&&) { OpenDiff(hash.substr(0, 7) + "  " + subj, {"show", "--format=", "-p", "--no-color", hash}); });
  g.Background(Argb(1, 0, 0, 0));
  return g;
}

// ---------------------------------------------------------------- ツールバー
static void SwitchTo(int i) {
  if (i < 0 || i >= (int)G.set.repos.size()) return;
  G.cur = i;
  G.set.active = i;
  ++G.gen;
  G.loaded = false;
  G.data = RepoData();
  G.diffLines.clear();
  g_diff.Set(0);
  G.diffTitle.Text(L"");
  Refresh();
  LoadCur(true);
  if (G.set.fetchOnOpen) {
    int gen = G.gen;
    G.dq.TryEnqueue(winrt::Microsoft::UI::Dispatching::DispatcherQueuePriority::Low, [gen] { if (gen == G.gen) BackgroundFetch(); });
  }
  kg::SaveSettings(G.set);
}

static void AddRepo(const std::string& dir) {
  for (size_t i = 0; i < G.set.repos.size(); ++i) if (G.set.repos[i].path == dir) { SwitchTo((int)i); return; }
  G.set.repos.push_back({dir, true});
  SwitchTo((int)G.set.repos.size() - 1);
}

static void BuildRepoMenu() {
  Ctl::MenuFlyout m;
  for (int i = 0; i < (int)G.set.repos.size(); ++i) {
    m.Items().Append(MenuItem(kgit::ToWide(kg::BaseName(G.set.repos[(size_t)i].path)), [i] { if (i != G.cur) SwitchTo(i); }));
  }
  if (!G.set.repos.empty()) m.Items().Append(Ctl::MenuFlyoutSeparator());
  m.Items().Append(MenuItem(L"フォルダーを開く…", [] { std::string d = PickFolder(); if (!d.empty()) AddRepo(d); }));
  if (G.cur >= 0) {
    m.Items().Append(MenuItem(L"この一覧から外す（フォルダーは消えません）", [] {
      if (G.cur < 0) return;
      G.set.repos.erase(G.set.repos.begin() + G.cur);
      G.cur = -1;
      kg::SaveSettings(G.set);
      if (!G.set.repos.empty()) SwitchTo(0);
      else { G.data = RepoData(); ++G.gen; G.loaded = false; Refresh(); }
    }));
  }
  G.repoBtn.Flyout(m);
}

static void BuildBranchMenu() {
  Ctl::MenuFlyout m;
  for (int kind = 0; kind < 2; ++kind) {
    bool any = false;
    for (const auto& b : G.data.branches) {
      if (b.kind != kind) continue;
      if (!any) {
        Ctl::MenuFlyoutItem h;
        h.Text(kind == 0 ? L"ローカルのブランチ" : L"リモートのブランチ");
        h.IsEnabled(false);
        m.Items().Append(h);
        any = true;
      }
      Ctl::ToggleMenuFlyoutItem mi;
      mi.Text(H(b.name));
      mi.IsChecked(kind == 0 && b.head);
      std::string name = b.name;
      mi.Click([name, kind](auto&&, auto&&) { RunOp("ブランチを切り替え", {kind == 1 ? Cmd{"switch", "--track", name} : Cmd{"switch", name}}); });
      m.Items().Append(mi);
    }
  }
  G.branchBtn.Flyout(m);
}

static void UpdateToolbar() {
  bool has = G.cur >= 0 && G.loaded;
  const auto& st = G.data.status;
  G.repoBtn.Content(box_value(G.cur >= 0 ? H(kg::BaseName(CurPath())) : hstring(L"リポジトリを選ぶ")));
  G.branchBtn.Content(box_value(has ? H(st.detached ? "(detached)" : st.branch) : hstring(L"ブランチ")));
  G.branchBtn.IsEnabled(has);
  std::string big = "Fetch", subText = "リモートを確認します";
  std::string remote = RemoteName();
  int mode = 0;
  if (has) {
    bool published = !st.upstream.empty() && !st.gone;
    if (!published && !G.data.remotes.empty() && !st.detached && !st.noCommits) { mode = 2; big = "ブランチを公開（Push）"; subText = "このブランチは、まだ " + remote + " にありません"; }
    else if (st.behind > 0) { mode = 1; big = "Pull  ↓" + std::to_string(st.behind); subText = st.ahead > 0 ? "手元にも、まだ送っていない ↑" + std::to_string(st.ahead) + " 件があります" : remote + " に新しい変更があります"; }
    else if (st.ahead > 0) { mode = 2; big = "Push  ↑" + std::to_string(st.ahead); subText = "まだ送っていないコミットがあります"; }
    else { big = "Fetch " + remote; subText = G.lastFetch ? "最終 Fetch：" + kgit::FormatRelTime(G.lastFetch) : std::string("まだ Fetch していません"); }
  }
  G.syncMode = mode;
  G.syncMain.Text(H(big));
  G.syncSub.Text(H(subText));
  G.syncBtn.IsEnabled(has && !G.data.remotes.empty());
}

static void Refresh() {
  UpdateToolbar();
  BuildBranchMenu();
  g_changes.Set((int)G.data.status.files.size());
  g_history.Set((int)G.data.commits.size());
  G.commitBtn.IsEnabled(G.loaded && !G.data.status.files.empty());
  if (G.tabs) {
    auto it = G.tabs.Items().GetAt(0).as<Ctl::SelectorBarItem>();
    it.Text(H("変更" + std::string(G.data.status.files.empty() ? "" : "  " + std::to_string(G.data.status.files.size()))));
  }
}

// ---------------------------------------------------------------- 自動 Fetch / Pull
static void ResetAutoTimer() {
  G.nextAuto = G.set.autoMinutes > 0 ? GetTickCount64() + (ULONGLONG)G.set.autoMinutes * 60000ULL : 0;
}

static void AutoSyncNow() {
  if (G.autoRunning) return;
  std::vector<std::string> paths;
  for (const auto& r : G.set.repos) if (r.autoSync) paths.push_back(r.path);
  std::string cur = CurPath();
  if (!cur.empty() && std::find(paths.begin(), paths.end(), cur) == paths.end()) paths.push_back(cur);
  if (paths.empty()) { ResetAutoTimer(); return; }
  G.autoRunning = true;
  bool pull = G.set.autoPull;
  int gen = G.gen;
  auto res = std::make_shared<std::vector<kg::SyncOutcome>>();
  Bg([=] { for (const auto& p : paths) res->push_back(kg::SyncRepo(p, 1, pull)); },
     [=] {
       G.autoRunning = false;
       ResetAutoTimer();
       int updated = 0, failed = 0, behind = 0;
       for (const auto& o : *res) { if (o.updated) ++updated; if (o.failed) ++failed; if (o.behind > 0) ++behind; }
       G.lastFetch = (long long)time(nullptr);
       if (failed) SetStatus("自動同期：" + std::to_string(failed) + " 件で失敗しました（オフラインか、認証が必要かもしれません）", true);
       else if (updated) SetStatus("自動同期：" + std::to_string(updated) + " 件のリポジトリを、最新にしました");
       else if (behind) SetStatus("自動同期：" + std::to_string(behind) + " 件に、新しい変更があります");
       if (gen == G.gen && G.cur >= 0 && !G.busy) LoadCur(true);
     });
}

// ---------------------------------------------------------------- タイトルバーの色
static bool IsDarkEffective() {
  if (G.set.theme == 1) return false;
  if (G.set.theme == 2) return true;
  DWORD v = 1, sz = sizeof v;
  RegGetValueW(HKEY_CURRENT_USER, L"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", L"AppsUseLightTheme", RRF_RT_REG_DWORD, nullptr, &v, &sz);
  return v == 0;
}

static void ApplyCaptionTheme() {
  HWND h = WindowHandle();
  BOOL dark = IsDarkEffective() ? TRUE : FALSE;
  DwmSetWindowAttribute(h, 20 /*DWMWA_USE_IMMERSIVE_DARK_MODE*/, &dark, sizeof dark);
  COLORREF c = dark ? RGB(0x20, 0x20, 0x20) : RGB(0xf3, 0xf3, 0xf3);  // Windows 11：タイトルバーを背景に合わせる
  DwmSetWindowAttribute(h, 35 /*DWMWA_CAPTION_COLOR*/, &c, sizeof c);
}

// ---------------------------------------------------------------- 設定
static fire_and_forget ShowSettings() {
  Ctl::ContentDialog d;
  d.XamlRoot(G.root.XamlRoot());
  d.Title(box_value(L"設定"));
  d.CloseButtonText(L"閉じる");
  Ctl::StackPanel p;
  p.Spacing(12);
  p.MinWidth(460);
  auto combo = [&](const wchar_t* header, std::vector<std::wstring> items, int sel) {
    Ctl::ComboBox c;
    c.Header(box_value(header));
    for (auto& s : items) c.Items().Append(box_value(s));
    c.SelectedIndex(sel);
    p.Children().Append(c);
    return c;
  };
  auto toggle = [&](const wchar_t* header, bool on) {
    Ctl::ToggleSwitch t;
    t.Header(box_value(header));
    t.OnContent(box_value(L"オン"));
    t.OffContent(box_value(L"オフ"));
    t.IsOn(on);
    p.Children().Append(t);
    return t;
  };
  auto theme = combo(L"テーマ", {L"システムに合わせる", L"ライト", L"ダーク"}, G.set.theme);
  static const int kMin[] = {0, 1, 3, 5, 10, 15, 30, 60};
  int idx = 3;
  for (int i = 0; i < 8; ++i) if (kMin[i] == G.set.autoMinutes) idx = i;
  auto interval = combo(L"開いている間の自動 Fetch の間隔", {L"しない", L"1 分ごと", L"3 分ごと", L"5 分ごと", L"10 分ごと", L"15 分ごと", L"30 分ごと", L"60 分ごと"}, idx);
  auto autoPull = toggle(L"新しい変更があれば、安全なときだけ自動で Pull する（手元に変更がなく、早送りできるときだけ）", G.set.autoPull);
  auto startup = toggle(L"Windows の起動時に、バックグラウンドで Fetch と Pull をする", kg::IsStartupRegistered());
  auto fetchOpen = toggle(L"リポジトリを開いたとき、自動で Fetch する", G.set.fetchOnOpen);
  auto pullMode = combo(L"手動の Pull のしかた", {L"早送りだけ（安全）", L"リベース", L"マージ"}, G.set.pullMode);
  p.Children().Append(TB(L"同期するリポジトリ", 14, true));
  std::vector<Ctl::CheckBox> checks;
  for (const auto& r : G.set.repos) {
    Ctl::CheckBox c;
    c.Content(box_value(H(kg::BaseName(r.path) + "   " + r.path)));
    c.IsChecked(r.autoSync);
    p.Children().Append(c);
    checks.push_back(c);
  }
  Ctl::ScrollViewer sv;
  sv.MaxHeight(520);
  sv.Content(p);
  d.Content(sv);
  co_await d.ShowAsync();
  G.set.theme = theme.SelectedIndex();
  G.set.autoMinutes = kMin[std::clamp(interval.SelectedIndex(), 0, 7)];
  G.set.autoPull = autoPull.IsOn();
  G.set.fetchOnOpen = fetchOpen.IsOn();
  G.set.pullMode = std::max(0, pullMode.SelectedIndex());
  for (size_t i = 0; i < checks.size() && i < G.set.repos.size(); ++i) G.set.repos[i].autoSync = checks[i].IsChecked().Value();
  if (startup.IsOn() != kg::IsStartupRegistered()) kg::SetStartupRegistered(startup.IsOn());
  ApplyCaptionTheme();
  G.themeRoot.RequestedTheme(G.set.theme == 1 ? ElementTheme::Light : G.set.theme == 2 ? ElementTheme::Dark : ElementTheme::Default);
  ResetAutoTimer();
  kg::SaveSettings(G.set);
}

// ---------------------------------------------------------------- 画面の組み立て
static void AddRow(Ctl::Grid g, bool autoH) {
  Ctl::RowDefinition r;
  r.Height(autoH ? GridLengthHelper::Auto() : GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  g.RowDefinitions().Append(r);
}

static void AddCol(Ctl::Grid g, GridLength w) {
  Ctl::ColumnDefinition c;
  c.Width(w);
  g.ColumnDefinitions().Append(c);
}

static Ctl::Grid BuildUi() {
  Ctl::Grid root;
  G.root = root;
  AddRow(root, true);
  AddRow(root, false);
  AddRow(root, true);

  // ---- ツールバー
  Ctl::Grid bar;
  bar.Padding(ThicknessHelper::FromLengths(12, 8, 12, 8));
  bar.ColumnSpacing(8);
  AddCol(bar, GridLengthHelper::Auto());
  AddCol(bar, GridLengthHelper::Auto());
  AddCol(bar, GridLengthHelper::Auto());
  AddCol(bar, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  AddCol(bar, GridLengthHelper::Auto());
  G.repoBtn = Ctl::DropDownButton();
  G.repoBtn.MinWidth(180);
  G.repoBtn.Content(box_value(L"リポジトリを選ぶ"));
  Ctl::Grid::SetColumn(G.repoBtn, 0);
  bar.Children().Append(G.repoBtn);
  G.branchBtn = Ctl::DropDownButton();
  G.branchBtn.MinWidth(160);
  G.branchBtn.Content(box_value(L"ブランチ"));
  G.branchBtn.IsEnabled(false);
  Ctl::Grid::SetColumn(G.branchBtn, 1);
  bar.Children().Append(G.branchBtn);
  G.syncBtn = Ctl::Button();
  if (auto s = ResStyle(L"AccentButtonStyle")) G.syncBtn.Style(s);
  Ctl::StackPanel sc;
  G.syncMain = TB(L"Fetch", 14, true);
  G.syncSub = TB(L"リモートを確認します", 11, false, 0.8);
  sc.Children().Append(G.syncMain);
  sc.Children().Append(G.syncSub);
  G.syncBtn.Content(sc);
  G.syncBtn.IsEnabled(false);
  G.syncBtn.Click([](auto&&, auto&&) { if (G.syncMode == 0) DoFetch(); else if (G.syncMode == 1) DoPull(); else DoPush(); });
  Ctl::Grid::SetColumn(G.syncBtn, 2);
  bar.Children().Append(G.syncBtn);
  G.busyRing = Ctl::ProgressRing();
  G.busyRing.Width(20);
  G.busyRing.Height(20);
  G.busyRing.IsActive(false);
  G.busyRing.HorizontalAlignment(HorizontalAlignment::Left);
  Ctl::Grid::SetColumn(G.busyRing, 3);
  bar.Children().Append(G.busyRing);
  Ctl::Button settings;
  Ctl::FontIcon gi;
  gi.Glyph(L"");
  settings.Content(gi);
  settings.Click([](auto&&, auto&&) { ShowSettings(); });
  Ctl::Grid::SetColumn(settings, 4);
  bar.Children().Append(settings);
  Ctl::Grid::SetRow(bar, 0);
  root.Children().Append(bar);
  G.repoBtn.Click([](auto&&, auto&&) { BuildRepoMenu(); G.repoBtn.Flyout().ShowAt(G.repoBtn); });

  // ---- 本体（左：変更/履歴、右：差分）
  Ctl::Grid body;
  body.Padding(ThicknessHelper::FromLengths(12, 0, 12, 0));
  body.ColumnSpacing(12);
  AddCol(body, GridLengthHelper::FromPixels(420));
  AddCol(body, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));

  Ctl::Grid left;
  AddRow(left, true);
  AddRow(left, false);
  G.tabs = Ctl::SelectorBar();
  for (const wchar_t* n : {L"変更", L"履歴"}) {
    Ctl::SelectorBarItem it;
    it.Text(n);
    G.tabs.Items().Append(it);
  }
  G.tabs.SelectedItem(G.tabs.Items().GetAt(0));
  Ctl::Grid::SetRow(G.tabs, 0);
  left.Children().Append(G.tabs);

  g_changes.Init(CompactItemStyle(36, 8));
  g_changes.make = ChangeRow;
  g_history.Init(CompactItemStyle(38, 8));
  g_history.make = HistoryRow;

  G.changesPane = Ctl::Grid();
  AddRow(G.changesPane, false);
  AddRow(G.changesPane, true);
  Ctl::Grid::SetRow(g_changes.lv, 0);
  G.changesPane.Children().Append(g_changes.lv);
  Ctl::StackPanel cp;
  cp.Spacing(6);
  cp.Padding(ThicknessHelper::FromLengths(0, 8, 0, 8));
  G.summary = Ctl::TextBox();
  G.summary.PlaceholderText(L"コミットの要約（1 行目）");
  G.body = Ctl::TextBox();
  G.body.PlaceholderText(L"説明（省略できます）");
  G.body.AcceptsReturn(true);
  G.body.TextWrapping(TextWrapping::Wrap);
  G.body.MinHeight(64);
  G.body.MaxHeight(140);
  G.commitBtn = Ctl::Button();
  G.commitBtn.Content(box_value(L"コミット"));
  G.commitBtn.HorizontalAlignment(HorizontalAlignment::Stretch);
  if (auto s = ResStyle(L"AccentButtonStyle")) G.commitBtn.Style(s);
  G.commitBtn.IsEnabled(false);
  G.commitBtn.Click([](auto&&, auto&&) { DoCommit(); });
  cp.Children().Append(G.summary);
  cp.Children().Append(G.body);
  cp.Children().Append(G.commitBtn);
  Ctl::Grid::SetRow(cp, 1);
  G.changesPane.Children().Append(cp);
  Ctl::Grid::SetRow(G.changesPane, 1);
  Ctl::Grid::SetRow(g_history.lv, 1);
  g_history.lv.Visibility(Visibility::Collapsed);
  left.Children().Append(G.changesPane);
  left.Children().Append(g_history.lv);
  G.tabs.SelectionChanged([](Ctl::SelectorBar const& s, auto&&) {
    uint32_t i = 0;
    s.Items().IndexOf(s.SelectedItem(), i);
    G.changesPane.Visibility(i == 0 ? Visibility::Visible : Visibility::Collapsed);
    g_history.lv.Visibility(i == 1 ? Visibility::Visible : Visibility::Collapsed);
  });
  Ctl::Grid::SetColumn(left, 0);
  body.Children().Append(left);

  Ctl::Grid right;
  AddRow(right, true);
  AddRow(right, false);
  G.diffTitle = TB(L"", 14, true);
  G.diffTitle.Margin(ThicknessHelper::FromLengths(4, 8, 0, 8));
  Ctl::Grid::SetRow(G.diffTitle, 0);
  right.Children().Append(G.diffTitle);
  g_diff.Init(CompactItemStyle(0, 0));
  g_diff.make = DiffRow;
  Ctl::Grid::SetRow(g_diff.lv, 1);
  right.Children().Append(g_diff.lv);
  Ctl::Grid::SetColumn(right, 1);
  body.Children().Append(right);
  Ctl::Grid::SetRow(body, 1);
  root.Children().Append(body);

  // ---- 状態バー
  G.status = TB(L"", 12, false, 0.7);
  G.status.Margin(ThicknessHelper::FromLengths(16, 6, 16, 8));
  Ctl::Grid::SetRow(G.status, 2);
  root.Children().Append(G.status);
  return root;
}

struct App : ApplicationT<App, Markup::IXamlMetadataProvider> {
  XamlTypeInfo::XamlControlsXamlMetaDataProvider provider;

  void OnLaunched(LaunchActivatedEventArgs const&) {
    g_trace.Mark("OnLaunched");
    Resources().MergedDictionaries().Append(Ctl::XamlControlsResources());
    g_trace.Mark("XamlControlsResources");
    G.dq = winrt::Microsoft::UI::Dispatching::DispatcherQueue::GetForCurrentThread();

    G.window = Window();
    G.window.Title(L"KGit");
    g_trace.Mark("Window()");
    G.window.SystemBackdrop(Media::MicaBackdrop());  // Windows 11 の Mica（半透明の素材）
    g_trace.Mark("Mica");
    auto ui = BuildUi();
    g_trace.Mark("BuildUi");
    G.themeRoot = ui;
    ui.RequestedTheme(G.set.theme == 1 ? ElementTheme::Light : G.set.theme == 2 ? ElementTheme::Dark : ElementTheme::Default);
    ApplyCaptionTheme();
    G.window.Content(ui);
    g_trace.Mark("Content");
    G.window.AppWindow().Resize(Windows::Graphics::SizeInt32{G.set.winW, G.set.winH});
    g_trace.Mark("before Activate");
    G.window.Activate();
    g_trace.Mark("Activate");
    G.window.Closed([](auto&&, auto&&) {
      auto aw = G.window.AppWindow();
      G.set.winW = aw.Size().Width;
      G.set.winH = aw.Size().Height;
      kg::SaveSettings(G.set);
    });

    // 窓を出したあとで、リポジトリを読む（起動を待たせない）
    G.dq.TryEnqueue(winrt::Microsoft::UI::Dispatching::DispatcherQueuePriority::Low, [] {
      g_trace.Mark("first idle");
      Refresh();
      if (!G.set.repos.empty()) SwitchTo(std::clamp(G.set.active, 0, (int)G.set.repos.size() - 1));
      ResetAutoTimer();
      G.timer = G.dq.CreateTimer();
      G.timer.Interval(std::chrono::seconds(20));
      G.timer.Tick([](auto&&, auto&&) {
        if (G.set.autoMinutes > 0 && G.nextAuto && !G.autoRunning && !G.busy && GetTickCount64() >= G.nextAuto) AutoSyncNow();
      });
      G.timer.Start();
    });
    if (auto s = _wgetenv(L"KGIT_EXIT_AFTER_SHOW"); s)
      G.dq.TryEnqueue(winrt::Microsoft::UI::Dispatching::DispatcherQueuePriority::Low, [] { g_trace.Mark("exit"); PostQuitMessage(0); });
  }

  Markup::IXamlType GetXamlType(Windows::UI::Xaml::Interop::TypeName const& t) { return provider.GetXamlType(t); }
  Markup::IXamlType GetXamlType(hstring const& n) { return provider.GetXamlType(n); }
  com_array<Markup::XmlnsDefinition> GetXmlnsDefinitions() { return provider.GetXmlnsDefinitions(); }
};

}  // namespace

int WINAPI wWinMain(HINSTANCE hi, HINSTANCE, PWSTR cmdLine, int) {
  if (cmdLine && wcsstr(cmdLine, L"--auto")) return kg::RunAuto(hi);
  g_trace.Mark("wWinMain");
  kgit::InitProcessEnv();
  kg::LoadSettings(G.set);
  if (!G.set.repos.empty()) {
    g_preRepo = G.set.repos[(size_t)std::clamp(G.set.active, 0, (int)G.set.repos.size() - 1)].path;
    std::wstring w = kgit::ToWide(g_preRepo);
    g_pre = std::async(std::launch::async, [w] {
      auto d = std::make_shared<RepoData>();
      kgit::LoadRepo(w, 400, true, *d);
      return d;
    }).share();
  }
  if (FAILED(MddBootstrapInitialize2(::Microsoft::WindowsAppSDK::Release::MajorMinor, ::Microsoft::WindowsAppSDK::Release::VersionTag,
                                     PACKAGE_VERSION{}, MddBootstrapInitializeOptions_OnNoMatch_ShowUI))) {
    return 1;
  }
  g_trace.Mark("Bootstrap");
  init_apartment(apartment_type::single_threaded);
  g_trace.Mark("init_apartment");
  Application::Start([](auto&&) { make<App>(); });
  g_trace.Dump();
  MddBootstrapShutdown();
  return 0;
}
