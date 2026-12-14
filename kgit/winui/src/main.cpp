// KGit（WinUI 3 版）。コードだけで UI を組む（XAML ファイルは使わない）。
//   kgit_winui.exe          通常起動
//   kgit_winui.exe --auto   Windows 起動時の自動同期（ウィンドウなし）
//
// 速さのための方針
//   - 窓を出してから、リポジトリを読む（Bootstrap と並べて、git を先に走らせる）
//   - git・ファイルの読み書き・差分の解析は、全部ワーカー スレッドで行い、UI スレッドは描くだけ
//   - 一覧は仮想化して、見えている行だけ UI を作る。メニューは、開くときに作る
#include <windows.h>
#include <dwmapi.h>
#include <shellapi.h>
#include <shobjidl.h>
#include <unknwn.h>

#include <winrt/Windows.ApplicationModel.DataTransfer.h>
#include <winrt/Windows.Foundation.Collections.h>
#include <winrt/Windows.Foundation.h>
#include <winrt/Windows.Graphics.h>
#include <winrt/Windows.Media.Core.h>
#include <winrt/Windows.Storage.h>
#include <winrt/Windows.System.h>
#include <winrt/Windows.UI.h>
#include <winrt/Microsoft.UI.Dispatching.h>
#include <winrt/Microsoft.UI.Input.h>
#include <winrt/Microsoft.UI.Text.h>
#include <winrt/Microsoft.UI.Windowing.h>
#include <winrt/Microsoft.UI.Xaml.Controls.Primitives.h>
#include <winrt/Microsoft.UI.Xaml.Controls.h>
#include <winrt/Microsoft.UI.Xaml.Documents.h>
#include <winrt/Microsoft.UI.Xaml.Input.h>
#include <winrt/Microsoft.UI.Xaml.Markup.h>
#include <winrt/Microsoft.UI.Xaml.Media.Imaging.h>
#include <winrt/Microsoft.UI.Xaml.Media.h>
#include <winrt/Microsoft.UI.Xaml.Shapes.h>
#include <winrt/Microsoft.UI.Xaml.XamlTypeInfo.h>
#include <winrt/Microsoft.UI.Xaml.h>

#include <MddBootstrap.h>
#include <WindowsAppSDK-VersionInfo.h>
#include <microsoft.ui.xaml.window.h>

#include <algorithm>
#include <bcrypt.h>

#include "github.h"
#include <cstdlib>
#include <ctime>
#include <cwchar>
#include <fstream>
#include <atomic>
#include <functional>
#include <future>
#include <map>
#include <filesystem>
#include <shlobj.h>
#include <set>
#include <memory>
#include <sstream>
#include <thread>

#include "encoding.h"
#include "git.h"
#include "settings.h"
#include "repoconfig.h"
#include "sync.h"

using namespace winrt;
using namespace winrt::Microsoft::UI::Xaml;
namespace Ctl = winrt::Microsoft::UI::Xaml::Controls;
namespace Media = winrt::Microsoft::UI::Xaml::Media;
namespace Shp = winrt::Microsoft::UI::Xaml::Shapes;
namespace Inp = winrt::Microsoft::UI::Xaml::Input;
namespace DT = winrt::Windows::ApplicationModel::DataTransfer;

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

// 表示の言語（English のとき 日本語の文字列を 英語に置き換える。登録していない文字列は そのまま）
static int g_lang = 0;
static const std::pair<const wchar_t*, const wchar_t*> kEn[] = {
    {L"ファイル", L"File"},
    {L"リポジトリ", L"Repository"},
    {L"ブランチ", L"Branch"},
    {L"スタッシュ", L"Stash"},
    {L"表示", L"View"},
    {L"ツール", L"Tools"},
    {L"ヘルプ", L"Help"},
    {L"設定…", L"Settings…"},
    {L"終了", L"Exit"},
    {L"フェッチ", L"Fetch"},
    {L"プル", L"Pull"},
    {L"プッシュ", L"Push"},
    {L"コミット タイトル", L"Commit title"},
    {L"説明", L"Description"},
    {L"直前のコミットを修正する（amend）", L"Amend the last commit"},
    {L"コミットして プッシュ", L"Commit and Push"},
    {L"コミット", L"Commit"},
    {L"変更", L"Changes"},
    {L"履歴", L"History"},
    {L"すべて", L"All"},
    {L"ファイル名で絞り込み（Ctrl+F）", L"Filter by file name (Ctrl+F)"},
    {L"ステージ済み（コミットされる）", L"Staged (will be committed)"},
    {L"変更（まだコミットされない）", L"Unstaged (not committed yet)"},
    {L"競合を解決する", L"Resolve conflicts"},
    {L"差分を表示します", L"Shows the diff"},
    {L"左の一覧から ファイルやコミットを選んでください", L"Pick a file or commit on the left"},
    {L"左右に並べる", L"Side by side"},
    {L"空白を無視", L"Ignore whitespace"},
    {L"編集", L"Edit"},
    {L"選んでください", L"Choose one"},
    {L"リモートを確認します", L"Checks the remote"},
    {L"差分を左右に並べる", L"Show diff side by side"},
    {L"差分で空白を無視する", L"Ignore whitespace in diffs"},
    {L"更新して読み直す（F5）", L"Refresh (F5)"},
    {L"エクスプローラーで開く", L"Open in Explorer"},
    {L"ターミナルで開く", L"Open in terminal"},
    {L"Web で開く（GitHub など）", L"Open on the web (GitHub etc.)"},
    {L"履歴を検索…（メッセージ・作者・コード）", L"Search history… (message, author, code)"},
    {L"ファイルの履歴…", L"File history…"},
    {L"blame（行ごとの作者）…", L"Blame (author per line)…"},
    {L"操作の記録（reflog）", L"Operation log (reflog)"},
    {L".gitignore を開く", L"Open .gitignore"},
    {L".editorconfig を開く", L"Open .editorconfig"},
    {L".gitattributes を開く", L"Open .gitattributes"},
    {L"文字コード・改行をそろえる（.editorconfig）…", L"Normalize encoding and line endings…"},
    {L"変更をスタッシュにしまう…", L"Stash changes…"},
    {L"しまった変更（スタッシュ）", L"Stashed changes"},
    {L"適用（一覧には残す）", L"Apply (keep in list)"},
    {L"ポップ（戻して 一覧から消す）", L"Pop (apply and remove)"},
    {L"捨てる…", L"Drop…"},
    {L"（しまった変更は ありません）", L"(no stashes)"},
    {L"（リポジトリを開くと使えます）", L"(open a repository to use this)"},
    {L"直前のコミットを取り消す（変更は残す）…", L"Undo the last commit (keep changes)…"},
    {L"実行した git のログ", L"Log of git commands run"},
    {L"新しいブランチ…", L"New branch…"},
    {L"タグを付ける…", L"Add a tag…"},
    {L"フォルダーを開く…（Ctrl+O）", L"Open folder… (Ctrl+O)"},
    {L"リモートからクローン…", L"Clone from remote…"},
    {L"フォルダーを選んで 新しく作る（git init）…", L"Create new in a folder (git init)…"},
    {L"サインアウト", L"Sign out"},
    {L"GitHub にログイン", L"Sign in to GitHub"},
    {L"外観", L"Appearance"},
    {L"テーマ", L"Theme"},
    {L"システムに合わせる", L"Follow system"},
    {L"ライト", L"Light"},
    {L"ダーク", L"Dark"},
    {L"アクセントカラー", L"Accent color"},
    {L"ボタンや選択の色です", L"Color of buttons and selections"},
    {L"背景の素材", L"Window material"},
    {L"ウィンドウの背景の質感です", L"Texture of the window background"},
    {L"言語", L"Language"},
    {L"表示の言語です（変えたら 再起動すると 全体に反映されます）", L"Display language (restart to apply everywhere)"},
    {L"ブランチの切り替え・作成・マージ", L"Switch, create and merge branches"},
};
static std::wstring Tr(const std::wstring& ja) {
  if (g_lang != 1 || ja.empty()) return ja;
  static std::unordered_map<std::wstring, std::wstring> map;
  if (map.empty()) for (const auto& e : kEn) map.emplace(e.first, e.second);
  auto it = map.find(ja);
  return it == map.end() ? ja : it->second;
}
static hstring H(const std::string& s) { return hstring(Tr(kgit::ToWide(s))); }
static std::wstring W(const std::string& s) { return Tr(kgit::ToWide(s)); }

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

  // 自動 フェッチ / プル
  bool autoRunning = false;
  ULONGLONG nextAuto = 0;
  winrt::Microsoft::UI::Dispatching::DispatcherQueueTimer timer{nullptr};

  // 画面部品
  Ctl::DropDownButton repoBtn{nullptr}, branchBtn{nullptr};
  Ctl::Button syncBtn{nullptr}, moreBtn{nullptr}, mainBtn{nullptr}, toMainBtn{nullptr};
  Ctl::TextBlock syncMain{nullptr}, syncSub{nullptr}, mainBtnMain{nullptr}, toMainMain{nullptr}, mainBtnSub{nullptr}, toMainSub{nullptr};
  Ctl::FontIcon syncIcon{nullptr};
  Ctl::TextBlock status{nullptr};
  Ctl::ProgressBar busyBar{nullptr};
  Ctl::SelectorBar tabs{nullptr};
  Ctl::Grid changesPane{nullptr}, historyPane{nullptr};
  Ctl::Grid cfilesPane{nullptr};            // コミットの変更ファイル（GitHub Desktop の、真ん中の列）
  Ctl::StackPanel cInfo{nullptr};
  Ctl::TextBlock cCount{nullptr};
  Ctl::ScrollViewer binPane{nullptr};  // 画像・動画・バイナリのプレビュー
  Ctl::InfoBar banner{nullptr};
  Ctl::CheckBox stageAll{nullptr}, amend{nullptr};
  Ctl::TextBox cSearch{nullptr}, hSearch{nullptr};
  Ctl::TextBox summary{nullptr}, body{nullptr};
  Ctl::Button commitBtn{nullptr}, commitPushBtn{nullptr}, commitMergeBtn{nullptr};
  Ctl::TextBlock diffTitle{nullptr};
  Ctl::Primitives::ToggleButton wsBtn{nullptr};
  Ctl::Primitives::ToggleButton sbsBtn{nullptr};
  std::vector<kgit::DiffLine> diffLines;
  std::function<void()> lastDiff;
  bool diffIgnoreWs = false;
  std::string cFilter, hFilter;
  std::vector<int> cIdx, hIdx;
  std::vector<std::string> log;
  Ctl::StackPanel toasts{nullptr};
  Ctl::StackPanel cEmpty{nullptr}, hEmpty{nullptr}, dEmpty{nullptr};
  Ctl::TextBlock cEmptyTitle{nullptr}, cEmptySub{nullptr};
  Ctl::TextBlock diffAdd{nullptr}, diffDel{nullptr}, counter{nullptr}, commitText{nullptr};
  std::string selHash;
  std::map<std::string, std::pair<int, int>> numstat;
  std::map<std::string, std::pair<int, int>> hstat;  // 履歴：コミットごとの +/- の行数
  Ctl::Grid resolver{nullptr}, dhead{nullptr}, editor{nullptr};
  Ctl::RichEditBox editBox{nullptr};
  Ctl::Button editBtn{nullptr}, saveBtn{nullptr}, closeEditBtn{nullptr};
  bool editable = false;
  int paneMode = 0;  // 0 差分、1 競合の解決、2 直接編集
  std::map<std::string, std::set<std::string>> seenPaths;  // リポジトリごとの、見たことのある変更ファイル
  std::map<int, std::string> pend;  // 差分の上で直接書き換えた行（新しい側の行番号 → 新しい文字列）
  std::string pendPath;             // その行がある、ファイル
  std::string editEol = "\n";
  bool editBom = false;
  std::string lastFailSig;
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

static std::string g_ghLogin, g_ghToken;  // GitHub のサインイン（トークンは DPAPI で暗号化して保存）
static std::string CurPath() { return G.cur >= 0 && G.cur < (int)G.set.repos.size() ? G.set.repos[(size_t)G.cur].path : std::string(); }
static std::wstring CurW() { return W(CurPath()); }

// 処理中の表示：ボタンの下の細いバーと 右のリング
static void SetBusyUI(bool on) {
  if (G.busyBar) { G.busyBar.IsIndeterminate(on); G.busyBar.Visibility(on ? Visibility::Visible : Visibility::Collapsed); }
}

static void SetStatus(const std::string& t, bool err = false) {
  if (!G.status) return;
  G.status.Text(H(t));
  G.status.Opacity(err ? 1.0 : 0.7);
  // 5 秒たったら 消す（進行中の「…」や「n / m」は 次の更新まで残す）
  static int gen = 0;
  int my = ++gen;
  bool progress = t.empty() || t.size() >= 3 && t.compare(t.size() - 3, 3, "…") == 0 || t.find(" / ") != std::string::npos;
  if (progress) return;
  winrt::Microsoft::UI::Xaml::DispatcherTimer tm;
  tm.Interval(std::chrono::seconds(5));
  tm.Tick([tm, my](auto&&, auto&&) {
    tm.Stop();
    if (my == gen && G.status) G.status.Text(L"");
  });
  tm.Start();
}

// 設定の書き込みは、ワーカーで行う（UI を止めない）
static void SaveSettingsAsync() {
  kg::Settings copy = G.set;
  std::thread([copy] { kg::SaveSettings(copy); }).detach();
}

static Ctl::TextBlock TB(const std::wstring& t, double size = 14, bool bold = false, double opacity = 1.0) {
  Ctl::TextBlock b;
  b.Text(Tr(t));
  b.FontSize(size);
  if (bold) b.FontWeight(winrt::Microsoft::UI::Text::FontWeights::SemiBold());
  b.Opacity(opacity);
  b.TextTrimming(TextTrimming::CharacterEllipsis);
  b.VerticalAlignment(VerticalAlignment::Center);
  return b;
}

static Ctl::FontIcon Icon(const wchar_t* glyph, double size = 16) {
  Ctl::FontIcon i;
  i.Glyph(glyph);
  i.FontSize(size);
  return i;
}

// アイコンと文字を並べたボタンの中身
static Ctl::StackPanel IconText(const wchar_t* glyph, const std::wstring& text) {
  Ctl::StackPanel sp;
  sp.Orientation(Ctl::Orientation::Horizontal);
  sp.Spacing(8);
  sp.Children().Append(Icon(glyph, 14));
  sp.Children().Append(TB(text, 14));
  return sp;
}

static Media::SolidColorBrush Argb(uint8_t a, uint8_t r, uint8_t g, uint8_t b) {
  return Media::SolidColorBrush(winrt::Windows::UI::ColorHelper::FromArgb(a, r, g, b));
}

// 角丸のカード（背景から浮かせる面）。色はテーマに合わせて自動で変わる
static Ctl::Border Card(UIElement child) {
  auto b = Markup::XamlReader::Load(
      L"<Border xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' CornerRadius='8' BorderThickness='1' Padding='8'"
      L" Background='{ThemeResource CardBackgroundFillColorDefaultBrush}' BorderBrush='{ThemeResource CardStrokeColorDefaultBrush}'/>").as<Ctl::Border>();
  b.Child(child);
  return b;
}

// 上に小さな見出し、下に名前の 2 行（ツールバーのボタン用）
static Ctl::StackPanel TwoLine(const wchar_t* glyph, const std::wstring& caption, const std::wstring& text, Ctl::TextBlock* textOut = nullptr) {
  Ctl::StackPanel sp;
  sp.Orientation(Ctl::Orientation::Horizontal);
  sp.Spacing(10);
  sp.Children().Append(Icon(glyph, 18));
  Ctl::StackPanel v;
  v.Children().Append(TB(caption, 12, false, 0.7));
  auto t = TB(text, 14, true);
  v.Children().Append(t);
  if (textOut) *textOut = t;
  sp.Children().Append(v);
  return sp;
}

// 空のときに出す案内（大きなアイコンと 2 行）
static Ctl::StackPanel EmptyState(const wchar_t* glyph, const std::wstring& title, const std::wstring& sub, Ctl::TextBlock* titleOut = nullptr, Ctl::TextBlock* subOut = nullptr) {
  Ctl::StackPanel sp;
  sp.HorizontalAlignment(HorizontalAlignment::Center);
  sp.VerticalAlignment(VerticalAlignment::Center);
  sp.Spacing(8);
  sp.IsHitTestVisible(false);
  auto ic = Icon(glyph, 40);
  ic.Opacity(0.35);
  ic.HorizontalAlignment(HorizontalAlignment::Center);
  sp.Children().Append(ic);
  auto t = TB(title, 15, true, 0.8);
  t.HorizontalAlignment(HorizontalAlignment::Center);
  auto u = TB(sub, 12, false, 0.55);
  u.TextWrapping(TextWrapping::Wrap);
  u.TextTrimming(TextTrimming::None);
  u.TextAlignment(TextAlignment::Center);
  u.MaxWidth(300);
  sp.Children().Append(t);
  sp.Children().Append(u);
  if (titleOut) *titleOut = t;
  if (subOut) *subOut = u;
  return sp;
}

static Style ResStyle(const wchar_t* key) {
  try { return Application::Current().Resources().Lookup(box_value(key)).as<Style>(); } catch (...) { return nullptr; }
}

static Ctl::MenuFlyoutItem MenuItem(const std::wstring& text, std::function<void()> fn, const wchar_t* glyph = nullptr) {
  Ctl::MenuFlyoutItem mi;
  mi.Text(Tr(text));
  if (glyph) mi.Icon(Icon(glyph));
  mi.Click([fn](auto&&, auto&&) { fn(); });
  return mi;
}

// メニューの中身は、開くときに初めて作る（行を作るたびに作らない）
static void LazyMenu(Ctl::MenuFlyout m, std::function<void(Ctl::MenuFlyout)> fill) {
  m.Opening([fill](winrt::Windows::Foundation::IInspectable const& s, auto&&) {
    auto mm = s.as<Ctl::MenuFlyout>();
    if (mm.Items().Size() == 0) fill(mm);
  });
}

static fire_and_forget Dialog(hstring title, hstring text, hstring ok, std::function<void()> yes, std::function<void()> closed = {}) {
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
  if (closed) closed();  // 閉じ終わったあと（次の案内を出すときに使う）
}

static void Confirm(const std::string& title, const std::string& text, const std::string& ok, std::function<void()> yes, std::function<void()> closed = {}) {
  Dialog(H(title), H(text), H(ok), std::move(yes), std::move(closed));
}

static void Message(const std::string& title, const std::string& text) { Dialog(H(title), H(text), L"", nullptr); }

// 1 行の入力を求める
static fire_and_forget InputDialog(std::wstring title, std::wstring header, std::wstring placeholder, std::wstring ok,
                                   std::function<void(std::string)> fn) {
  Ctl::ContentDialog d;
  d.XamlRoot(G.root.XamlRoot());
  d.Title(box_value(title));
  Ctl::TextBox tb;
  tb.Header(box_value(header));
  tb.PlaceholderText(placeholder);
  tb.MinWidth(380);
  d.Content(tb);
  d.PrimaryButtonText(ok);
  d.CloseButtonText(L"キャンセル");
  d.DefaultButton(Ctl::ContentDialogButton::Primary);
  auto r = co_await d.ShowAsync();
  std::string v = kgit::Trim(kgit::ToUtf8(std::wstring(tb.Text())));
  if (r == Ctl::ContentDialogResult::Primary && !v.empty()) fn(v);
}

static void CopyText(const std::string& s) {
  DT::DataPackage dp;
  dp.SetText(H(s));
  DT::Clipboard::SetContent(dp);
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

static std::string Lower(std::string s) {
  for (auto& c : s) if (c >= 'A' && c <= 'Z') c = (char)(c - 'A' + 'a');
  return s;
}

// 仮想化された一覧（見えている行だけ、行の UI を作る）
struct VList {
  Ctl::ListView lv{nullptr};
  std::function<UIElement(int)> make;
  std::function<void(int)> onSelect;
  bool suppress = false;
  void Init(Style itemStyle, bool selectable = false, bool multi = false) {
    lv = Ctl::ListView();
    lv.SelectionMode(selectable ? (multi ? Ctl::ListViewSelectionMode::Extended : Ctl::ListViewSelectionMode::Single) : Ctl::ListViewSelectionMode::None);
    if (selectable) lv.SelectionChanged([this](auto&&, auto&&) {
      if (lv.SelectedItems().Size() > 1) return;  // Shift で範囲を選んでいる間は 差分を開き直さない
      int i = lv.SelectedIndex();
      if (!suppress && i >= 0 && onSelect) onSelect(i);
    });
    if (itemStyle) lv.ItemContainerStyle(itemStyle);
    // 行の出入りで ふわっと出る遷移（Entrance・AddDelete・Reposition）を 使わない
    if (auto t = lv.ItemContainerTransitions()) t.Clear();
    lv.Transitions(nullptr);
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
  // 一覧の件数（中身は 0 から n-1 の番号だけ）。作り直さずに 末尾を足し引きするので スクロールの位置が保たれる
  Windows::Foundation::Collections::IObservableVector<winrt::Windows::Foundation::IInspectable> items{nullptr};
  void RefreshVisible(int n) {
    auto panel = lv.ItemsPanelRoot();
    if (!panel) return;
    for (auto c : panel.Children()) {
      auto item = c.try_as<Ctl::ListViewItem>();
      if (!item) continue;
      auto host = item.ContentTemplateRoot().try_as<Ctl::ContentControl>();
      if (!host) continue;
      int i = lv.IndexFromContainer(item);
      host.Content(i >= 0 && i < n ? make(i) : nullptr);
    }
  }
  void Set(int n, int select = -1) {
    suppress = true;  // 選択が変わっても 差分を開き直さない
    bool replaced = false;
    if (!items) {
      items = winrt::single_threaded_observable_vector<winrt::Windows::Foundation::IInspectable>();
      lv.ItemsSource(items);
    }
    int cur = (int)items.Size();
    if (std::abs(n - cur) > 200) {  // 大きく変わるときは 一括で入れ替える
      std::vector<winrt::Windows::Foundation::IInspectable> v;
      v.reserve((size_t)n);
      for (int i = 0; i < n; ++i) v.push_back(box_value(i));
      items.ReplaceAll(v);
      replaced = true;
    } else {
      while (cur < n) items.Append(box_value(cur++));
      while (cur > n) { items.RemoveAtEnd(); --cur; }
    }
    if (!replaced) RefreshVisible(n);
    if (select >= 0 && select < n) { if (lv.SelectedIndex() != select) lv.SelectedIndex(select); }
    else if (lv.SelectedIndex() >= 0) lv.SelectedIndex(-1);
    suppress = false;
  }
};
static VList g_changes, g_history, g_diff;
struct SbsRow { int full = -1; int l = -1, r = -1; };
static std::vector<SbsRow> g_sbs;
static std::vector<int> g_sbsOf;

// コミットを選んだときの、変更ファイルの一覧（ファイルごとの差分）
struct CSeg { char st = 'M'; std::string path; int add = 0, del = 0; std::vector<kgit::DiffLine> lines; };
static std::vector<CSeg> g_csegs;
static VList g_cfiles;
static bool g_commitMode = false;
static void SetCommitMode(bool on) {
  g_commitMode = on;
  if (G.cfilesPane) G.cfilesPane.Visibility(on ? Visibility::Visible : Visibility::Collapsed);
  g_diff.lv.Margin(ThicknessHelper::FromLengths(on ? 284 : 0, 0, 0, 0));
}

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
static void RebuildChanges();
static void RebuildHistory();
static int g_changeSel = -1, g_histSel = -1;  // 左の一覧で 選ばれている行（なければ -1）

static bool g_refreshPending = false, g_refreshFull = false;  // 処理中に 変更が来たら 終わったあとで 読み直す（取りこぼさない）
static bool g_suppressAutoStage = false;                       // コミット前の確認では 新しいファイルを自動でステージせず g_lastFresh に控える
static std::vector<std::string> g_lastFresh;
static std::vector<std::string> g_forgetSeen;  // 次の RunOp が終わったとき 見た印を消すファイル（コミットに入れたもの）
static bool g_forgetSeenAll = false;
static void KickNumstat();
static void KickHistStats();
static void KickAvatars();
static void KickDefaultBranch();
static UIElement HistoryRow(int i);
static void RunOp(const std::string& label, std::vector<Cmd> cmds, bool full = true, std::function<void()> after = {});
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
  KickNumstat();
  if (full) { KickHistStats(); KickAvatars(); KickDefaultBranch(); }
  // 初めて見る変更ファイルは、チェックを入れた状態（ステージ済み）にする。外したファイルは、そのまま残る
  if (G.cur >= 0 && !G.data.status.rebasing && !G.data.status.merging) {
    auto& seen = G.seenPaths[CurPath()];
    bool conflict = false;
    std::vector<std::string> fresh;
    for (const auto& f : G.data.status.files) {
      if (f.conflicted) conflict = true;
      // 見たことの印は、あとで付ける（処理中や競合中に付けると、チェックが入らないまま 二度と入れ直されない）
      if (!seen.count(f.path) && (f.unstaged() || f.untracked())) fresh.push_back(f.path);
      else if (!seen.count(f.path)) seen.insert(f.path);  // すでにステージ済みなど 入れる必要がないもの
    }
    // 一覧から消えた（コミットされた・戻した）ファイルは、忘れる。あとでまた変えたら、新しい変更として扱う
    for (auto it = seen.begin(); it != seen.end();) {
      bool there = false;
      for (const auto& f : G.data.status.files) if (f.path == *it) { there = true; break; }
      it = there ? std::next(it) : seen.erase(it);
    }
    if (!conflict && !fresh.empty() && g_suppressAutoStage) {
      g_lastFresh = fresh;  // 見た印は付けない（警告で止まったり 失敗したりしても 次の更新で チェックが入る）
    } else if (!conflict && !fresh.empty() && !G.busy) {
      for (const auto& p : fresh) seen.insert(p);
      Cmd c = {"add", "--"};
      for (const auto& p : fresh) c.push_back(p);
      if (fresh.size() > 200) c = {"add", "-A"};
      RunOp("ステージ", {c}, false);
    }
  }
}

// 変更ファイルごとの +/- の行数（一覧に出す）。取れたら、一覧だけを描き直す
static void KickNumstat() {
  if (G.cur < 0 || G.data.status.files.empty()) { if (!G.numstat.empty()) { G.numstat.clear(); } return; }
  int gen = G.gen;
  std::wstring path = CurW();
  bool noCommits = G.data.status.noCommits;
  auto res = std::make_shared<GitResult>();
  Bg([=] { *res = kgit::RunGit(path, {"diff", noCommits ? "--cached" : "HEAD", "--numstat", "--no-color"}); },
     [=] {
       if (gen != G.gen) return;
       std::map<std::string, std::pair<int, int>> m;
       for (const auto& line : kgit::SplitLines(res->out)) {
         size_t t1 = line.find('\t'), t2 = t1 == std::string::npos ? t1 : line.find('\t', t1 + 1);
         if (t2 == std::string::npos) continue;
         m[line.substr(t2 + 1)] = {atoi(line.substr(0, t1).c_str()), atoi(line.substr(t1 + 1, t2 - t1 - 1).c_str())};
       }
       if (m != G.numstat) { G.numstat = std::move(m); RebuildChanges(); }
     });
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

// 変更を読み直す。処理中なら 終わってから読む
static void RequestRefresh(bool full) {
  if (G.cur < 0) return;
  if (G.busy) { g_refreshPending = true; g_refreshFull = g_refreshFull || full; return; }
  LoadCur(full);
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
       else SetStatus("自動の フェッチ に失敗しました（オフラインか 認証が必要かもしれません）", true);
     });
}

static std::function<void(const std::string&)> g_failHook;  // 次の RunOp が失敗したとき 1 回だけ 使う（既定のエラー表示の代わり）
static void RunOp(const std::string& label, std::vector<Cmd> cmds, bool full, std::function<void()> after) {
  if (G.cur < 0 || G.busy) return;
  G.busy = true;
  SetBusyUI(true);
  SetStatus(label + "…");
  int gen = G.gen, seq = ++G.seq;
  std::wstring path = CurW();
  auto data = std::make_shared<RepoData>();
  auto fail = std::make_shared<std::string>();
  auto fetched = std::make_shared<bool>(false);
  auto logs = std::make_shared<std::vector<std::string>>();
  Bg([=] {
       for (const auto& c : cmds) {
         GitResult r = kgit::RunGit(path, c);
         logs->push_back(kgit::CommandLine(c) + "\n" + kgit::Trim(r.out + (r.err.empty() ? "" : "\n" + r.err)));
         if (!r.ok()) { *fail = kgit::Trim(r.err.empty() ? r.out : r.err); if (fail->empty()) *fail = "git " + c[0] + " が失敗しました"; break; }
         if (c[0] == "fetch") *fetched = true;
       }
       kgit::LoadRepo(path, 400, full, *data);
     },
     [=] {
       G.busy = false;
       SetBusyUI(false);
       for (auto& l : *logs) G.log.push_back(l);
       if (G.log.size() > 300) G.log.erase(G.log.begin(), G.log.begin() + 100);
       if (gen != G.gen) return;
       if (*fetched) G.lastFetch = (long long)time(nullptr);
       {  // コミットに入れたファイルは 見た印を忘れる（プッシュ中などに また変わっても「新しい変更」として チェックが入る）
         auto& seen = G.seenPaths[CurPath()];
         if (g_forgetSeenAll) seen.clear();
         for (const auto& p : g_forgetSeen) seen.erase(p);
         g_forgetSeen.clear();
         g_forgetSeenAll = false;
       }
       ApplyData(data, full, seq);
       if (g_refreshPending) { bool f = g_refreshFull; g_refreshPending = g_refreshFull = false; LoadCur(f); }
       auto hook = std::move(g_failHook);
       g_failHook = nullptr;
       if (!fail->empty()) {
         SetStatus(label + "に失敗しました", true);
         if (hook) hook(*fail); else Message(label + "に失敗しました", *fail);
       }
       else { SetStatus(label + "が終わりました"); if (after) after(); }
     });
}

static std::string RemoteName() {
  for (const auto& r : G.data.remotes) if (r == "origin") return r;
  return G.data.remotes.empty() ? std::string("origin") : G.data.remotes[0];
}

static std::string DefaultBranchName();
// main の新しい変更を いまのブランチへ取り込む（フェッチ してから merge。競合したら 案内する）
static void DoMergeMain() {
  std::string br = G.data.status.branch, tg = DefaultBranchName(), rem = RemoteName();
  if (G.cur < 0 || br.empty() || G.data.status.detached || br == tg || G.data.remotes.empty()) return;
  std::string body = "「" + rem + "/" + tg + "」の新しい変更を「" + br + "」へ取り込みます（merge）。" + std::string(1, 10) + "まだコミットしていない変更があるときは 先にコミットすると安全です。" + std::string(1, 10) + "同じ場所を別々に変えていると 競合します。そのときは 解決のしかたを案内します。";
  Confirm(tg + " から取り込む", body, "取り込む", [br, tg, rem] {
    g_failHook = [br, tg](const std::string& err) {
      if (G.data.status.merging || G.data.status.ConflictCount() > 0) {
        Dialog(L"競合しました（取り込みの途中です）",
               H("「" + tg + "」の変更を「" + br + "」へ取り込むときに 同じ場所を別々に変えたファイルがありました。" + std::string(1, 10) + std::string(1, 10) +
                 "・直すとき：変更の一覧の「競合を解決する」のファイルを開いて 手元の版・相手の版・両方 を選び ステージして「コミット」します。" + std::string(1, 10) +
                 "・やめるとき：下のボタンで 取り込みを取り消して 元の状態に戻します。"),
               L"取り込みをやめる", [] { RunOp("取り込みを取り消す", {{"merge", "--abort"}}); });
        return;
      }
      Message("取り込めませんでした", err);
    };
    RunOp(tg + " から取り込む", {{"fetch", rem, tg}, {"merge", "--no-edit", rem + "/" + tg}});
  });
}

static void DoFetch() { RunOp("フェッチ", {{"fetch", "--all", "--prune"}}); }
static void DoPull() {
  if (G.data.status.upstream.empty()) { Message("プル できません", "このブランチには 取り込み元（追跡先）が決まっていません。\n先に プッシュ すると 送り先が設定されます。"); return; }
  Cmd c = G.set.pullMode == 0 ? Cmd{"pull", "--ff-only"} : G.set.pullMode == 1 ? Cmd{"pull", "--rebase"} : Cmd{"pull", "--no-rebase", "--no-edit"};
  RunOp("プル", {c});
}
static Cmd PushCmd() {
  if (!G.data.status.upstream.empty() && !G.data.status.gone) return {"push"};
  return {"push", "-u", RemoteName(), "HEAD"};
}
static void DoPush() {
  if (G.data.status.detached) { Message("プッシュ できません", "いまは どのブランチにもいない状態（detached HEAD）です。"); return; }
  if (G.data.remotes.empty()) { Message("プッシュ できません", "このリポジトリには リモートが登録されていません。"); return; }
  RunOp("プッシュ", {PushCmd()});
}

// 既定のブランチ（main が優先。なければ master）。リモートにしかなくても 見つかる
static std::map<std::string, std::string> g_defBranch;  // リポジトリごとの 既定のブランチ（origin/HEAD が指す名前。分かったときだけ）
static std::string DefaultBranchName() {
  {
    auto it = g_defBranch.find(CurPath());
    if (it != g_defBranch.end() && !it->second.empty()) return it->second;
  }
  bool hasMain = false, hasMaster = false;
  for (const auto& b : G.data.branches) {
    if (b.kind == 2) continue;
    std::string n = b.name;
    if (b.kind == 1) { size_t sl = n.find('/'); if (sl != std::string::npos) n = n.substr(sl + 1); }
    if (n == "main") hasMain = true;
    if (n == "master") hasMaster = true;
  }
  return hasMain || !hasMaster ? "main" : "master";
}

// マージ中に失敗したとき：競合なら 説明して 選ばせる。それ以外は main に取り残されないよう 元のブランチへ戻す
static void MergeFailed(const std::string& branch, const std::string& target, const std::string& err) {
  if (G.data.status.merging || G.data.status.ConflictCount() > 0) {
    Dialog(L"競合しました（マージの途中です）",
           H("「" + branch + "」を " + target + " に取り込むときに 同じ場所を別々に変えたファイルがありました。\n\n"
             "いまは " + target + " の上で マージの途中です。\n"
             "・このまま直すとき：変更の一覧の「競合を解決する」のファイルを開いて 手元の版・相手の版・両方 を選び ステージして「コミット」します。そのあと「プッシュ」で " + target + " を送り 「ブランチ」メニューで「" + branch + "」へ戻ります。\n"
             "・やめるとき：下のボタンを押すと マージを取り消して「" + branch + "」へ戻ります（コミットと プッシュ 済みの分は そのままです）。"),
           H("マージをやめて 元に戻す"), [branch] { RunOp("マージを取り消す", {{"merge", "--abort"}, {"switch", branch}}); });
    return;
  }
  Message("main にマージできませんでした", err + "\n\n" + branch + " のコミットと プッシュ までは 済んでいます。");
  if (G.data.status.branch == target && branch != target) RunOp("元のブランチへ戻す", {{"switch", branch}});
}

static bool g_guardSkip = false;  // 「そのまま コミット」を選んだとき 1 回だけ 警告を飛ばす
static bool g_mergeMode = false;  // 「コミットして プッシュ して main にマージ」から呼ばれたとき
static std::string DefaultBranchName();
static void MergeFailed(const std::string& branch, const std::string& target, const std::string& err);
static void DoCommit(bool andPush);
static void CommitGuardCheck(bool andPush, bool& handled);
static bool g_commitFresh = false;  // 直前に 変更を読み直した（DoCommit の 2 回目）
static void DoCommit(bool andPush) {
  if (G.cur < 0 || !G.loaded) return;
  if (G.busy) { SetStatus("別の処理が終わるまで お待ちください（もう一度 コミットを押してください）", true); g_commitFresh = false; return; }
  if (!g_commitFresh) {
    // コミットの前に 変更を読み直す（見張りが取りこぼした変更が 一覧になくて コミットから漏れるのを防ぐ）
    int gen = G.gen, seq = ++G.seq;
    std::wstring path = CurW();
    auto data = std::make_shared<RepoData>();
    SetStatus("変更を確認しています…");
    Bg([=] { kgit::LoadRepo(path, 0, false, *data); },
       [=] {
         if (gen != G.gen) return;
         g_lastFresh.clear();
         g_suppressAutoStage = true;
         ApplyData(data, false, seq);
         g_suppressAutoStage = false;
         g_commitFresh = true;
         DoCommit(andPush);
         g_commitFresh = false;
       });
    return;
  }
  g_commitFresh = false;
  if (!andPush) g_mergeMode = false;
  std::string sum = kgit::Trim(kgit::ToUtf8(std::wstring(G.summary.Text())));
  std::string body = kgit::Trim(kgit::ToUtf8(std::wstring(G.body.Text())));
  bool amend = G.amend.IsChecked().Value();
  if (sum.empty() && !amend) sum = "Commit";  // 無題のときは、「Commit」という名前で作る
  bool anyStaged = false, anyChange = false;
  for (const auto& f : G.data.status.files) {
    if (f.conflicted) { SetStatus("競合が残っています。先に解決してください", true); return; }
    anyChange = true;
    if (f.staged()) anyStaged = true;
  }
  const std::vector<std::string> freshFiles = std::move(g_lastFresh);
  g_lastFresh.clear();
  {  // 中間ファイルが入っていたら 先に 警告する（そのままコミットを選ぶと 1 回だけ飛ばす）
    bool handled = false;
    if (g_guardSkip) g_guardSkip = false;
    else CommitGuardCheck(andPush, handled);
    if (handled) return;
  }
  std::vector<Cmd> cmds;
  if (anyStaged) {  // ステージしたあとに また変わったファイル（MM）は 最新の内容で ステージし直す（しないと 古い内容だけが入り 新しい分が 変更として残る）
    Cmd a = {"add", "--"};
    for (const auto& f : G.data.status.files) if (f.staged() && f.unstaged()) a.push_back(f.path);
    if (a.size() > 2) cmds.push_back(a);
  }
  if (anyStaged && !freshFiles.empty()) {  // 新しく見つかったファイルも 同じコミットに入れる（新しい変更は 初めからチェック済みの扱い）
    Cmd a = {"add", "--"};
    for (const auto& f : freshFiles) a.push_back(f);
    if (freshFiles.size() > 200) a = {"add", "-A"};
    cmds.push_back(a);
  }
  if (!anyStaged) {
    if (!anyChange && !amend && !g_mergeMode) { SetStatus("コミットする変更がありません", true); return; }
    if (anyChange && !G.set.stageAllIfEmpty) { SetStatus("ステージされた変更がありません。チェックを入れてください", true); return; }
    if (anyChange) cmds.push_back({"add", "-A"});
  }
  Cmd c = {"commit"};
  if (amend) c.push_back("--amend");
  if (sum.empty()) c.push_back("--no-edit");
  else { c.push_back("-m"); c.push_back(sum); }
  if (!sum.empty() && !body.empty()) { c.push_back("-m"); c.push_back(body); }
  if (anyChange || amend) cmds.push_back(c);  // 変更がないときは（マージだけのとき）コミットを作らない
  g_forgetSeen.clear();
  g_forgetSeenAll = false;
  if (anyChange || amend) {  // このコミットに入るファイル（ステージ済み + 新しく見つけたもの。全部ステージするときは すべて）
    if (!anyStaged) g_forgetSeenAll = true;
    else {
      for (const auto& f : G.data.status.files) if (f.staged()) g_forgetSeen.push_back(f.path);
      for (const auto& f : freshFiles) g_forgetSeen.push_back(f);
    }
  }
  bool merge = g_mergeMode && andPush;
  g_mergeMode = false;
  if (andPush) {
    if (G.data.remotes.empty()) { SetStatus("リモートが登録されていないので プッシュ はできません", true); return; }
    cmds.push_back(PushCmd());
  }
  std::string branch = G.data.status.branch, target = DefaultBranchName();
  if (merge) {
    if (G.data.status.detached || branch.empty() || branch == target) { SetStatus("このブランチでは main にマージできません", true); return; }
    std::string rem = RemoteName();
    cmds.push_back({"fetch", rem, target});                    // main の最新を取る
    cmds.push_back({"switch", target});                        // main へ移る（手元になければ リモートから作る）
    cmds.push_back({"merge", "--ff-only", rem + "/" + target});  // 手元の main を リモートに合わせる（食い違うときは ここで止まる）
    cmds.push_back({"merge", "--no-edit", branch});            // 作業ブランチを main に取り込む（競合はここで起きる）
    cmds.push_back({"push", rem, target});                     // main を プッシュ する
    cmds.push_back({"switch", branch});                        // 元のブランチへ戻る
    g_failHook = [branch, target](const std::string& err) { MergeFailed(branch, target, err); };
  }
  RunOp(merge ? "コミットして プッシュ して " + target + " にマージ" : andPush ? "コミットして プッシュ" : "コミット", cmds, true, [] { G.summary.Text(L""); G.body.Text(L""); G.amend.IsChecked(false); });
}
// いまのブランチを main へマージする（コミット済みの分。プッシュ → main を更新 → merge → main を プッシュ → 元のブランチへ戻る）
static void DoMergeToMain() {
  if (G.cur < 0 || !G.loaded) return;
  std::string br = G.data.status.branch, tg = DefaultBranchName();
  if (G.data.status.detached || br.empty() || br == tg || G.data.remotes.empty()) return;
  if (!G.data.status.files.empty()) {
    Message("先にコミットしてください", "まだコミットしていない変更があります。いまのままでは main へ移るときに ぶつかることがあります。" + std::string(1, 10) + "コミット欄の「" + tg + " にマージ」なら コミットからまとめてできます。");
    return;
  }
  Confirm(tg + " にマージ",
          "1. 「" + br + "」を プッシュ します。" + std::string(1, 10) + "2. " + tg + " を最新にして「" + br + "」を取り込みます。" + std::string(1, 10) + "3. " + tg + " を プッシュ して「" + br + "」へ戻ります。" + std::string(1, 10) + std::string(1, 10) + "競合したときは 途中で止まって 解決のしかたを案内します。",
          "マージする", [] { g_mergeMode = true; DoCommit(true); });
}



// ---------------------------------------------------------------- .gitignore（ファイルの読み書きは、ワーカーで）
static std::vector<std::string> SplitNul(const std::string& s) {
  std::vector<std::string> v;
  std::string cur;
  for (char c : s) { if (c == '\0') { if (!cur.empty()) v.push_back(cur); cur.clear(); } else cur += c; }
  if (!cur.empty()) v.push_back(cur);
  return v;
}

// 行を足す。すでに同じ行があれば false
static bool AppendGitignore(const std::wstring& dir, const std::string& pattern) {
  std::wstring path = dir + L"\\.gitignore";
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

static void OfferUntrack(const std::vector<std::string>& files, const std::string& head, const Cmd& rm) {
  LoadCur(true);
  if (files.empty()) return;
  std::string d = head + "\nGit の管理から外します（ファイルは手元に残ります）。\n\n";
  for (size_t i = 0; i < files.size() && i < 8; ++i) d += "  " + files[i] + "\n";
  if (files.size() > 8) d += "  …ほか " + std::to_string(files.size() - 8) + " 件\n";
  Confirm("追跡をやめる", d, "追跡をやめる", [rm] { RunOp("追跡をやめる", {rm}); });
}

static void IgnorePattern(const std::string& pattern, const std::string& pathspec, bool tracked) {
  int gen = G.gen;
  std::wstring path = CurW();
  auto added = std::make_shared<bool>(false);
  auto res = std::make_shared<GitResult>();
  Bg([=] {
       *added = AppendGitignore(path, pattern);
       if (tracked) *res = kgit::RunGit(path, {"ls-files", "-z", "--", pathspec});
     },
     [=] {
       SetStatus(*added ? "「" + pattern + "」を .gitignore に足しました" : "「" + pattern + "」は すでに .gitignore にあります");
       if (gen != G.gen) return;
       if (!tracked) { LoadCur(true); return; }
       auto files = SplitNul(res->out);
       OfferUntrack(files, "「" + pattern + "」を .gitignore に足しました。\nでも すでに追跡されている " + std::to_string(files.size()) + " 件は .gitignore だけでは外れません。",
                    {"rm", "-r", "--cached", "--ignore-unmatch", "--", pathspec});
     });
}

// 読み取り専用の調べもの（reflog・検索・ファイルの履歴）。結果を 文字で見せる
static void ShowGitText(const std::string& title, const Cmd& cmd, const std::string& emptyMsg) {
  int gen = G.gen;
  auto res = std::make_shared<GitResult>();
  std::wstring path = CurW();
  SetStatus(title + " を調べています…");
  Bg([=] { *res = kgit::RunGit(path, cmd); },
     [=] {
       if (gen != G.gen) return;
       SetStatus("");
       if (!res->ok()) { Message(title, "調べられませんでした。\n" + res->err); return; }
       std::string out = res->out;
       if (out.empty()) { Message(title, emptyMsg); return; }
       if (out.size() > 60000) out = out.substr(0, 60000) + "\n…（長いので ここまでです）";
       Message(title, out);
     });
}

static void ShowReflog() {
  ShowGitText("操作の記録（reflog）— 消えたコミットを探せます", {"reflog", "-n", "200", "--date=format:%Y-%m-%d %H:%M", "--format=%h  %gd  %gs  (%cd)", "--no-color"}, "記録がありません");
}

static void SearchHistory() {
  InputDialog(L"履歴を検索", L"メッセージ・作者・コードの変更から探します", L"例：バグ  /  作者名  /  関数名", L"検索", [](std::string q) {
    if (q.empty()) return;
    // 3 とおりで探して 1 つに並べる（メッセージ・作者・コードの増減）
    int gen = G.gen;
    auto out = std::make_shared<std::string>();
    std::wstring path = CurW();
    Bg([=] {
         const char* fmt = "--format=%h  %ad  %an  %s";
         Cmd base = {"log", "--all", "-n", "100", "--date=short", fmt, "--no-color", "-i"};
         auto run = [&](std::vector<std::string> extra) { Cmd c = base; c.insert(c.end(), extra.begin(), extra.end()); return kgit::RunGit(path, c).out; };
         std::string m = run({"--grep=" + q, "--fixed-strings"}), a = run({"--author=" + q});
         Cmd c2 = {"log", "--all", "-n", "100", "--date=short", fmt, "--no-color", "-S" + q};
         std::string sres = kgit::RunGit(path, c2).out;
         if (!m.empty()) *out += "【メッセージに含む】\n" + m + "\n";
         if (!a.empty()) *out += "【作者】\n" + a + "\n";
         if (!sres.empty()) *out += "【コードにその文字列が 増えた・減った】\n" + sres + "\n";
       },
       [=] {
         if (gen != G.gen) return;
         Message("履歴の検索：" + q, out->empty() ? "見つかりませんでした" : *out);
       });
  });
}

static void ShowFileHistory() {
  InputDialog(L"ファイルの履歴", L"リポジトリからの相対パス", L"src/main.cpp", L"見る", [](std::string f) {
    if (f.empty()) return;
    ShowGitText("履歴：" + f, {"log", "--follow", "-n", "100", "--date=short", "--format=%h  %ad  %an  %s", "--no-color", "--", f}, "そのファイルの履歴は ありません");
  });
}

static void ShowBlame() {
  InputDialog(L"blame（行ごとの作者）", L"リポジトリからの相対パス", L"src/main.cpp", L"見る", [](std::string f) {
    if (f.empty()) return;
    ShowGitText("blame：" + f, {"blame", "-w", "--date=short", "--no-color", "--", f}, "blame できませんでした");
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
       if (files.empty()) { SetStatus(".gitignore に合うのに追跡されているファイルは ありません"); return; }
       Cmd c = {"rm", "-r", "--cached", "--ignore-unmatch", "--"};
       for (const auto& f : files) c.push_back(f);
       OfferUntrack(files, ".gitignore に合うのに まだ追跡されているファイルが " + std::to_string(files.size()) + " 件あります。", c);
     });
}

static void OpenGitignore() {
  std::wstring dir = CurW();
  Bg([=] {
       std::wstring p = dir + L"\\.gitignore";
       if (GetFileAttributesW(p.c_str()) == INVALID_FILE_ATTRIBUTES) std::ofstream(p, std::ios::binary).put('\n');
     },
     [=] { ShellExecuteW(nullptr, L"open", (dir + L"\\.gitignore").c_str(), nullptr, nullptr, SW_SHOWNORMAL); });
}

// リポジトリの直下の設定ファイル（.editorconfig や .gitattributes）を開く。なければ 空のファイルを作ってから開く
static void OpenRepoFile(const wchar_t* name) {
  std::wstring dir = CurW();
  std::wstring file = name;
  Bg([=] {
       std::wstring p = dir + L"\\" + file;
       if (GetFileAttributesW(p.c_str()) == INVALID_FILE_ATTRIBUTES) std::ofstream(p, std::ios::binary).put('\n');
     },
     [=] { ShellExecuteW(nullptr, L"open", (dir + L"\\" + file).c_str(), nullptr, nullptr, SW_SHOWNORMAL); });
}

static std::wstring EnvW(const wchar_t* n);
static std::wstring WinPath(std::wstring p);
// ---------------------------------------------------------------- コミット前の「中間ファイル」の警告
struct Susp {
  std::string path;     // コミットに入るファイル（フォルダーなら末尾が /）
  std::string pattern;  // .gitignore に足す行の案
  std::string why;      // 何の中間ファイルか
};

// （Debug / debug は 警告しない: 自作の出力や 置き場に使うことがあるため）
// パスの途中のフォルダー名が これなら ビルドの生成物や エディターの作業用フォルダーとみなす
static const char* kJunkDirs[] = {".vs", "obj", "ipch", "Release", "x64", "x86", "node_modules", "__pycache__", ".gradle", "Intermediate", "DerivedDataCache", ".idea", ".cache"};
static const char* kJunkExts[] = {"obj", "o", "pdb", "ilk", "idb", "pch", "ipch", "tlog", "lastbuildstate", "exp", "pyc", "class", "suo", "user", "tmp", "temp", "log", "cache", "bak", "swp", "sdf", "opensdf", "aps"};
static const char* kJunkNames[] = {".DS_Store", "Thumbs.db", "desktop.ini", ".VC.db", ".VC.opendb"};

// 外部ライブラリを x64/Debug などに置いて共有することがあるので dll と lib は 警告しない
static bool IsSharedLib(const std::string& path) {
  size_t dot = path.find_last_of('.');
  if (dot == std::string::npos) return false;
  std::string e = Lower(path.substr(dot + 1));
  return e == "dll" || e == "lib";
}
// フォルダーの中身が dll と lib だけなら true（空でも true）
static bool OnlySharedLibs(const std::wstring& dir) {
  std::error_code ec;
  int n = 0;
  for (std::filesystem::recursive_directory_iterator it(std::filesystem::path(WinPath(dir)), std::filesystem::directory_options::skip_permission_denied, ec), end; !ec && it != end; it.increment(ec)) {
    if (!it->is_regular_file(ec)) continue;
    std::wstring e = it->path().extension().wstring();
    for (auto& ch : e) ch = (wchar_t)towlower(ch);
    if (e != L".dll" && e != L".lib") return false;
    if (++n > 5000) return false;
  }
  return true;
}

static std::vector<Susp> FindSuspects(const std::vector<std::string>& paths, const std::wstring& repo) {
  std::vector<Susp> out;
  for (const auto& p0 : paths) {
    bool isDir = !p0.empty() && p0.back() == '/';
    std::string p = isDir ? p0.substr(0, p0.size() - 1) : p0;
    if (!isDir && IsSharedLib(p)) continue;
    if (isDir && OnlySharedLibs(repo + L"\\" + W(p))) continue;
    std::vector<std::string> seg;
    {
      size_t a = 0;
      for (;;) {
        size_t b = p.find('/', a);
        seg.push_back(p.substr(a, b == std::string::npos ? std::string::npos : b - a));
        if (b == std::string::npos) break;
        a = b + 1;
      }
    }
    size_t dirCount = isDir ? seg.size() : seg.size() - 1;  // 末尾が ファイル名のときは 除く
    bool hit = false;
    for (size_t i = 0; i < dirCount && !hit; ++i)
      for (const char* j : kJunkDirs)
        if (seg[i] == j) { out.push_back({p0, std::string(j) + "/", "ビルドの途中でできるフォルダー・作業用のフォルダー"}); hit = true; break; }
    if (hit || isDir) continue;
    const std::string& name = seg.back();
    for (const char* n : kJunkNames)
      if (name == n) { out.push_back({p0, name, "OS やツールが 勝手に作るファイル"}); hit = true; break; }
    if (hit) continue;
    size_t dot = name.find_last_of('.');
    if (dot != std::string::npos && dot > 0) {
      std::string e = Lower(name.substr(dot + 1));
      for (const char* x : kJunkExts)
        if (e == x) { out.push_back({p0, "*." + e, "ビルドの途中でできるファイル・一時ファイル"}); hit = true; break; }
    }
    if (hit) continue;
    WIN32_FILE_ATTRIBUTE_DATA fa{};  // 大きすぎるファイル（GitHub は 100 MB を超えると プッシュ を断る）
    if (GetFileAttributesExW(WinPath(repo + L"\\" + W(p0)).c_str(), GetFileExInfoStandard, &fa)) {
      unsigned long long sz = ((unsigned long long)fa.nFileSizeHigh << 32) | fa.nFileSizeLow;
      if (sz >= 50ull * 1024 * 1024) out.push_back({p0, "/" + p0, "50 MB を超える大きなファイル（100 MB を超えると GitHub は プッシュ を断ります）"});
    }
  }
  return out;
}


// .gitignore に行を足して 追跡から外し 本当に ignore されたかを 確かめる。
// 後ろの行ほど 優先される。「!」で始まる例外や 親フォルダーの除外が 邪魔をしていたら 理由を返す
static std::string ApplyGuardIgnore(const std::wstring& repo, const std::vector<std::string>& patterns, const std::vector<std::string>& files, int& untracked) {
  for (const auto& p : patterns) AppendGitignore(repo, p);
  kgit::RunGit(repo, {"add", "--", ".gitignore"});  // .gitignore の変更も 同じコミットに入れる
  if (!files.empty()) {
    for (size_t i = 0; i < files.size(); i += 100) {
      Cmd rm = {"rm", "-r", "-q", "--cached", "--ignore-unmatch", "--"};
      for (size_t k = i; k < files.size() && k < i + 100; ++k) rm.push_back(files[k]);
      kgit::RunGit(repo, rm);
    }
  }
  {  // すでに追跡されていて 新しい ignore に当たるファイルも 追跡から外す（外さないと 以前のコミットのまま 残り続ける）
    auto tracked = SplitNul(kgit::RunGit(repo, {"ls-files", "-z", "-c", "-i", "--exclude-standard"}).out);
    untracked = (int)tracked.size();
    for (size_t i = 0; i < tracked.size(); i += 100) {
      Cmd rm = {"rm", "-r", "-q", "--cached", "--ignore-unmatch", "--"};
      for (size_t k = i; k < tracked.size() && k < i + 100; ++k) rm.push_back(tracked[k]);
      kgit::RunGit(repo, rm);
    }
  }
  std::string problems;
  int shown = 0;
  for (size_t i = 0; i < files.size() && i < 200; i += 50) {
    Cmd ci = {"check-ignore", "-v", "-n", "--no-index", "--"};
    for (size_t k = i; k < files.size() && k < i + 50; ++k) ci.push_back(files[k]);
    for (const auto& line : kgit::SplitLines(kgit::RunGit(repo, ci).out)) {
      size_t tab = line.find('\t');
      if (tab == std::string::npos) continue;
      std::string left = line.substr(0, tab), file = line.substr(tab + 1);
      std::string rule;
      bool ignored = true;
      if (!left.empty() && left[0] == ':') ignored = false;  // どの規則にも 当たらない
      else {
        // 「ファイル:行番号:パターン」の パターンを取り出す
        for (size_t c = 0; c + 1 < left.size(); ++c) {
          if (left[c] != ':') continue;
          size_t d = c + 1;
          while (d < left.size() && isdigit((unsigned char)left[d])) ++d;
          if (d > c + 1 && d < left.size() && left[d] == ':') { rule = left.substr(d + 1); if (!rule.empty() && rule[0] == '!') ignored = false; left = left.substr(0, d); break; }
        }
      }
      if (ignored || shown >= 8) continue;
      ++shown;
      problems += "  " + file + "\n";
      problems += rule.empty() ? "    → どの行にも当たっていません\n" : "    → 「" + rule + "」（" + left + "）が優先して ignore を打ち消しています\n";
    }
  }
  return problems;
}

static void DoCommit(bool andPush);

static fire_and_forget ShowCommitGuard(std::vector<Susp> sus, bool andPush) {
  // パターンごとに まとめる
  std::vector<std::string> pats;
  std::map<std::string, std::vector<const Susp*>> groups;
  for (const auto& s : sus) {
    if (!groups.count(s.pattern)) pats.push_back(s.pattern);
    groups[s.pattern].push_back(&s);
  }
  Ctl::ContentDialog d;
  d.XamlRoot(G.root.XamlRoot());
  d.Title(box_value(L"中間ファイルが含まれています"));
  Ctl::StackPanel p;
  p.Spacing(10);
  p.Width(540);
  auto intro = TB(L"このコミットには ビルドの途中でできるファイルや 一時ファイルのように見えるものが入っています。リポジトリを重くしたり 他の人の環境と競合したりするので 普通は コミットしません。「ignore」に足すと 次から変更の一覧にも出なくなります。", 13, false, 0.85);
  intro.TextWrapping(TextWrapping::Wrap);
  intro.TextTrimming(TextTrimming::None);
  p.Children().Append(intro);
  Ctl::StackPanel list;
  list.Spacing(8);
  std::vector<Ctl::CheckBox> boxes;
  for (const auto& pat : pats) {
    const auto& v = groups[pat];
    Ctl::CheckBox cb;
    cb.IsChecked(true);
    Ctl::StackPanel sp;
    sp.Spacing(2);
    auto head = TB(W(pat + "   " + std::to_string(v.size()) + " 件"), 13, true);
    sp.Children().Append(head);
    sp.Children().Append(TB(W(v[0]->why), 11, false, 0.6));
    std::string ex;
    for (size_t i = 0; i < v.size() && i < 4; ++i) ex += (i ? "\n" : "") + v[i]->path;
    if (v.size() > 4) ex += "\n…ほか " + std::to_string(v.size() - 4) + " 件";
    auto t = TB(W(ex), 11, false, 0.55);
    t.FontFamily(Media::FontFamily(L"Consolas"));
    sp.Children().Append(t);
    cb.Content(sp);
    list.Children().Append(cb);
    boxes.push_back(cb);
  }
  Ctl::ScrollViewer sv;
  sv.MaxHeight(280);
  sv.Content(list);
  p.Children().Append(sv);
  Ctl::TextBox extra;
  extra.Header(box_value(L"ほかに ignore に足す行（1 行に 1 つ。例: *.tmp や /Saved/）"));
  extra.AcceptsReturn(true);
  extra.MinHeight(56);
  p.Children().Append(extra);
  auto note = TB(L"「ignore する」は チェックした行を .gitignore の最後に足して コミットします（後ろの行ほど優先されます）。「無視する」は 今回だけ そのままコミットします（次のコミットでは また警告します）。すでに追跡しているファイルは 追跡も外します（手元のファイルは残ります）。足したあとに「!」で始まる例外の行や 親フォルダーの除外のせいで ignore できないときは その理由を 教えます。", 11, false, 0.6);
  note.TextWrapping(TextWrapping::Wrap);
  note.TextTrimming(TextTrimming::None);
  p.Children().Append(note);
  Ctl::HyperlinkButton open;
  open.Content(box_value(L".gitignore を開く"));
  open.Click([](auto&&, auto&&) { OpenGitignore(); });
  p.Children().Append(open);
  d.Content(p);
  d.PrimaryButtonText(L"ignore する（推奨）");  // .gitignore に足して 外してから コミットする
  d.SecondaryButtonText(L"無視する");           // 今回だけ 警告せずに コミットする（次回は また警告する）
  d.DefaultButton(Ctl::ContentDialogButton::Primary);
  auto r = co_await d.ShowAsync();
  if (r == Ctl::ContentDialogResult::Secondary) { g_guardSkip = true; DoCommit(andPush); co_return; }
  if (r != Ctl::ContentDialogResult::Primary) co_return;
  std::vector<std::string> chosenPats, files;
  for (size_t i = 0; i < pats.size(); ++i) {
    if (!boxes[i].IsChecked().Value()) continue;
    chosenPats.push_back(pats[i]);
    for (const auto* s : groups[pats[i]]) files.push_back(s->path);
  }
  for (const auto& line : kgit::SplitLines(kgit::ToUtf8(std::wstring(extra.Text())))) {
    std::string t = kgit::Trim(line);
    if (!t.empty()) chosenPats.push_back(t);
  }
  int gen = G.gen;
  std::wstring repo = CurW();
  auto problems = std::make_shared<std::string>();
  auto untracked = std::make_shared<int>(0);
  SetBusyUI(true);
  Bg([=] { *problems = ApplyGuardIgnore(repo, chosenPats, files, *untracked); },
     [=] {
       SetBusyUI(false);
       if (gen != G.gen) return;
       LoadCur(true);
       if (!problems->empty()) {
         Message("ignore できなかったファイルがあります", "次のファイルは .gitignore に行を足しても ignore されません。\n\n" + *problems +
                 "\n.gitignore を開いて「!」の行や 親フォルダーの行を 直してから もう一度 コミットしてください。");
         return;
       }
       SetStatus(".gitignore に " + std::to_string(chosenPats.size()) + " 行を足し 追跡から " + std::to_string(*untracked) + " 件を外しました（手元のファイルは残ります）");
       g_guardSkip = true;
       DoCommit(andPush);
     });
}

static void CommitGuardCheck(bool andPush, bool& handled) {
  std::vector<std::string> paths;
  bool anyStaged = false;
  for (const auto& f : G.data.status.files) if (f.staged()) anyStaged = true;
  for (const auto& f : G.data.status.files) {
    if (anyStaged ? f.staged() : G.set.stageAllIfEmpty) paths.push_back(f.path);
  }
  if (paths.size() > 20000) return;
  auto sus = FindSuspects(paths, CurW());
  if (sus.empty()) return;
  handled = true;
  ShowCommitGuard(std::move(sus), andPush);
}

// ---------------------------------------------------------------- 画像・動画・バイナリのプレビュー
enum class Kind { Text, Image, Video, Audio };
static Kind KindOf(std::string path) {
  size_t dot = path.find_last_of('.');
  if (dot == std::string::npos) return Kind::Text;
  std::string e = Lower(path.substr(dot + 1));
  for (const char* x : {"png", "jpg", "jpeg", "gif", "bmp", "webp", "ico", "tif", "tiff"}) if (e == x) return Kind::Image;
  for (const char* x : {"mp4", "m4v", "mov", "webm", "avi", "mkv", "wmv"}) if (e == x) return Kind::Video;
  for (const char* x : {"wav", "mp3", "ogg", "oga", "flac", "m4a", "aac", "wma", "opus", "aif", "aiff"}) if (e == x) return Kind::Audio;
  return Kind::Text;
}

struct PrevSide {
  std::wstring file;  // 取り出したファイル（なければ空）
  unsigned long long size = 0;
  std::string hex;    // 画像・動画でないときの 先頭の 16 進ダンプ
};
static int g_prevTok = 0;

static void HidePreview() {
  if (G.binPane) G.binPane.Visibility(Visibility::Collapsed);
  if (g_diff.lv && G.paneMode == 0) g_diff.lv.Visibility(Visibility::Visible);
}

static std::string SizeText(unsigned long long n) {
  char b[48];
  if (n >= 1024ull * 1024) snprintf(b, sizeof b, "%.1f MB", (double)n / (1024.0 * 1024.0));
  else if (n >= 1024) snprintf(b, sizeof b, "%.1f KB", (double)n / 1024.0);
  else snprintf(b, sizeof b, "%llu バイト", n);
  return b;
}

static std::string HexDump(const std::wstring& file) {
  std::ifstream in(file, std::ios::binary);
  std::string buf(512, '\0');
  in.read(buf.data(), (std::streamsize)buf.size());
  buf.resize((size_t)in.gcount());
  std::string out;
  for (size_t i = 0; i < buf.size(); i += 16) {
    char line[16];
    snprintf(line, sizeof line, "%08zx  ", i);
    out += line;
    std::string asc;
    for (size_t k = 0; k < 16; ++k) {
      if (i + k < buf.size()) {
        unsigned char c = (unsigned char)buf[i + k];
        snprintf(line, sizeof line, "%02x ", c);
        out += line;
        asc += (c >= 32 && c < 127) ? (char)c : '.';
      } else out += "   ";
    }
    out += " " + asc + "\n";
  }
  return out;
}

// 変更前と変更後を 並べて見せる。hash が空なら 作業中の変更（HEAD と 作業フォルダー）
static void ShowPreview(const std::string& rel, const std::string& hash, bool autoplay = false) {
  if (G.cur < 0 || !G.binPane) return;
  int tok = ++g_prevTok;
  int gen = G.gen;
  std::wstring repo = CurW();
  bool noCommits = G.data.status.noCommits;
  Kind kind = KindOf(rel);
  auto sides = std::make_shared<std::array<PrevSide, 2>>();  // 0 変更前 1 変更後
  Bg([=] {
       std::wstring tmp = EnvW(L"TEMP") + L"\\KGit\\preview";
       { std::error_code ec; std::filesystem::create_directories(tmp, ec); }
       size_t dot = rel.find_last_of('.');
       std::wstring ext = dot == std::string::npos ? L"" : W(rel.substr(dot));
       auto extract = [&](const std::string& spec, const wchar_t* tag) {
         PrevSide s;
         auto r = kgit::RunGit(repo, {"show", spec});
         if (!r.ok()) return s;
         s.file = tmp + L"\\" + std::to_wstring(tok) + tag + ext;
         std::ofstream o(s.file, std::ios::binary | std::ios::trunc);
         o.write(r.out.data(), (std::streamsize)r.out.size());
         s.size = r.out.size();
         return s;
       };
       if (hash.empty()) {
         if (!noCommits) (*sides)[0] = extract("HEAD:" + rel, L"_old");
         std::wstring wf = WinPath(repo + L"\\" + W(rel));
         WIN32_FILE_ATTRIBUTE_DATA fa{};
         if (GetFileAttributesExW(wf.c_str(), GetFileExInfoStandard, &fa)) {
           (*sides)[1].file = wf;
           (*sides)[1].size = ((unsigned long long)fa.nFileSizeHigh << 32) | fa.nFileSizeLow;
         }
       } else {
         (*sides)[0] = extract(hash + "^:" + rel, L"_old");
         (*sides)[1] = extract(hash + ":" + rel, L"_new");
       }
       if (kind == Kind::Text)
         for (auto& s : *sides) if (!s.file.empty()) s.hex = HexDump(s.file);
     },
     [=] {
       if (tok != g_prevTok || gen != G.gen) return;
       g_diff.lv.Visibility(Visibility::Collapsed);
       G.dEmpty.Visibility(Visibility::Collapsed);
       G.binPane.Margin(ThicknessHelper::FromLengths(g_commitMode ? 284 : 0, 0, 0, 0));
       G.binPane.Visibility(Visibility::Visible);
       Ctl::StackPanel root;
       root.Spacing(14);
       root.Padding(ThicknessHelper::FromUniformLength(16));
       const wchar_t* what = kind == Kind::Image ? L"画像" : kind == Kind::Video ? L"動画" : kind == Kind::Audio ? L"音声" : L"バイナリファイル";
       root.Children().Append(TB(std::wstring(what) + L"の変更（テキストの差分は ありません）", 13, true, 0.8));
       Ctl::Grid cols;
       cols.ColumnSpacing(16);
       int nCol = 0;
       int lastK = (*sides)[1].file.empty() ? 0 : 1;  // 自動で鳴らすのは 新しいほう
       for (int k = 0; k < 2; ++k) {
         const PrevSide& s = (*sides)[(size_t)k];
         if (s.file.empty()) continue;
         { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromValueAndType(1, GridUnitType::Star)); cols.ColumnDefinitions().Append(c); }
         Ctl::StackPanel col;
         col.Spacing(8);
         bool both = !(*sides)[0].file.empty() && !(*sides)[1].file.empty();
         std::wstring label = k == 0 ? L"変更前" : (*sides)[0].file.empty() ? L"追加" : L"変更後";
         if (!both && k == 0) label = L"削除";
         col.Children().Append(TB(label, 12, true, 0.65));
         auto info = TB(W(SizeText(s.size)), 12, false, 0.55);
         if (kind == Kind::Image) {
           Ctl::Image img;
           img.Stretch(Media::Stretch::Uniform);
           img.MaxHeight(520);
           Media::Imaging::BitmapImage bi;
           std::wstring u = L"file:///" + WinPath(s.file);
           for (auto& ch : u) if (ch == L'\\') ch = L'/';
           bi.ImageOpened([info, bi, s](auto&&, auto&&) {
             info.Text(W(SizeText(s.size)) + L"   " + std::to_wstring(bi.PixelWidth()) + L" × " + std::to_wstring(bi.PixelHeight()));
           });
           bi.UriSource(winrt::Windows::Foundation::Uri(u));
           img.Source(bi);
           col.Children().Append(img);
         } else if (kind == Kind::Audio) {
           // 音声は エディターの中で そのまま鳴らす（変更前と変更後を 聴き比べられる）
           Ctl::MediaPlayerElement mp;
           mp.AreTransportControlsEnabled(true);
           mp.AutoPlay(autoplay && k == lastK);
           mp.MinHeight(110);
           std::wstring u = L"file:///" + WinPath(s.file);
           for (auto& ch : u) if (ch == L'\\') ch = L'/';
           mp.Source(winrt::Windows::Media::Core::MediaSource::CreateFromUri(winrt::Windows::Foundation::Uri(u)));
           col.Children().Append(mp);
         } else if (kind == Kind::Video) {
           Ctl::MediaPlayerElement mp;
           mp.AreTransportControlsEnabled(true);
           mp.MaxHeight(420);
           std::wstring u = L"file:///" + WinPath(s.file);
           for (auto& ch : u) if (ch == L'\\') ch = L'/';
           mp.Source(winrt::Windows::Media::Core::MediaSource::CreateFromUri(winrt::Windows::Foundation::Uri(u)));
           col.Children().Append(mp);
         } else {
           auto hx = TB(W(s.hex), 12);
           hx.FontFamily(Media::FontFamily(L"Consolas"));
           hx.IsTextSelectionEnabled(true);
           hx.TextWrapping(TextWrapping::NoWrap);
           Ctl::ScrollViewer hsv;
           hsv.HorizontalScrollBarVisibility(Ctl::ScrollBarVisibility::Auto);
           hsv.Content(hx);
           col.Children().Append(hsv);
         }
         col.Children().Append(info);
         Ctl::Grid::SetColumn(col, nCol++);
         cols.Children().Append(col);
       }
       if (nCol == 0) cols.Children().Append(TB(L"中身を取り出せませんでした", 13, false, 0.6));
       root.Children().Append(cols);
       if (kind == Kind::Text) root.Children().Append(TB(L"先頭の 512 バイトを 16 進で表示しています", 11, false, 0.5));
       G.binPane.Content(root);
     });
}

// ---------------------------------------------------------------- 差分（取得も解析も、ワーカーで）
static void LeaveSpecial();
static void ApplyDiffView();
static void OpenDiffWith(const std::string& title, std::function<std::vector<kgit::DiffLine>(const std::wstring&)> produce) {
  if (G.cur < 0) return;
  LeaveSpecial();
  SetCommitMode(false);
  G.diffTitle.Text(H(title));
  int gen = G.gen;
  std::wstring path = CurW();
  auto lines = std::make_shared<std::vector<kgit::DiffLine>>();
  Bg([=] { *lines = produce(path); },
     [=] {
       if (gen != G.gen) return;
       G.diffLines = std::move(*lines);
       if (G.diffLines.size() == 1 && G.diffLines[0].text.rfind("バイナリ ファイル", 0) == 0 && !G.selPath.empty() && G.selHash.empty()) {
         ShowPreview(G.selPath, "");  // バイナリは 16 進で 一応見せる
         return;
       }
       if (G.diffLines.empty()) {
         kgit::DiffLine l;
         l.type = 'h';
         l.text = "（差分はありません。バイナリのときは テキストの差分として表示できません）";
         G.diffLines.push_back(l);
       }
       ApplyDiffView();
       int a = 0, d = 0;
       for (const auto& l : G.diffLines) { if (l.type == '+') ++a; else if (l.type == '-') ++d; }
       G.diffAdd.Text(a ? L"+" + std::to_wstring(a) : L"");
       G.diffDel.Text(d ? L"\u2212" + std::to_wstring(d) : L"");
       G.dEmpty.Visibility(Visibility::Collapsed);
     });
}

static void OpenDiff(const std::string& title, Cmd cmd) {
  bool ws = G.diffIgnoreWs;
  G.lastDiff = [title, cmd] { OpenDiff(title, cmd); };
  if (ws && !cmd.empty()) cmd.insert(cmd.begin() + 1, "-w");
  OpenDiffWith(title, [cmd](const std::wstring& p) { return kgit::ParseDiff(kgit::RunGit(p, cmd).out, 20000); });
}

static bool SaveInlineNow();
static void OpenChangeDiff(const FileChange& f) {
  if (!G.pend.empty()) { if (SaveInlineNow()) SetStatus("書き換えた行を保存しました"); else G.pend.clear(); }
  G.pendPath = f.path;
  G.selPath = f.path;
  G.selHash.clear();
  G.editable = !f.path.empty() && f.path.back() != '/';
  if (G.editable && KindOf(f.path) != Kind::Text) {  // 画像・動画は プレビューで見せる
    G.editable = false;
    G.lastDiff = [f] { OpenChangeDiff(f); };
    LeaveSpecial();
    SetCommitMode(false);
    G.dEmpty.Visibility(Visibility::Collapsed);
    G.diffTitle.Text(H(f.path));
    G.diffAdd.Text(L"");
    G.diffDel.Text(L"");
    ShowPreview(f.path, "");
    return;
  }
  if (f.untracked()) OpenDiff(f.path, {"diff", "--no-index", "--no-color", "--", "NUL", f.path});
  else OpenDiff(f.path, {"diff", G.data.status.noCommits ? "--cached" : "HEAD", "--no-color", "--", f.path});
}

// ---------------------------------------------------------------- ファイルの種類のアイコン（拡張子から 色と 短い文字の札を その場で作る）
struct FtInfo { const wchar_t* label; uint32_t color; };
static const std::map<std::string, FtInfo>& FtTable() {
  static const std::map<std::string, FtInfo> t = {
    // C / C++ / C# / シェーダー
    {"cpp", {L"C++", 0x00599C}}, {"cc", {L"C++", 0x00599C}}, {"cxx", {L"C++", 0x00599C}}, {"c++", {L"C++", 0x00599C}}, {"ixx", {L"C++", 0x00599C}}, {"cppm", {L"C++", 0x00599C}},
    {"c", {L"C", 0x5C6BC0}}, {"h", {L"H", 0x8E6FD8}}, {"hpp", {L"H++", 0x8E6FD8}}, {"hh", {L"H", 0x8E6FD8}}, {"hxx", {L"H++", 0x8E6FD8}}, {"inl", {L"INL", 0x8E6FD8}}, {"ipp", {L"INL", 0x8E6FD8}},
    {"cs", {L"C#", 0x68217A}}, {"csx", {L"C#", 0x68217A}}, {"vb", {L"VB", 0x945DB7}}, {"fs", {L"F#", 0x378BBA}},
    {"hlsl", {L"HLS", 0x2E9E9E}}, {"hlsli", {L"HLS", 0x2E9E9E}}, {"fx", {L"FX", 0x2E9E9E}}, {"fxh", {L"FX", 0x2E9E9E}}, {"cso", {L"CSO", 0x607D8B}}, {"glsl", {L"GLS", 0x5586A4}}, {"vert", {L"VS", 0x5586A4}}, {"frag", {L"PS", 0x5586A4}}, {"geom", {L"GS", 0x5586A4}}, {"comp", {L"CS", 0x5586A4}}, {"wgsl", {L"WGS", 0x5586A4}}, {"metal", {L"MTL", 0x5586A4}}, {"cu", {L"CU", 0x76B900}}, {"cuh", {L"CU", 0x76B900}}, {"spv", {L"SPV", 0x607D8B}}, {"shader", {L"SHD", 0x2E9E9E}},
    // プロジェクト・ビルド
    {"sln", {L"SLN", 0x854CC7}}, {"vcxproj", {L"VC", 0x854CC7}}, {"csproj", {L"CSP", 0x854CC7}}, {"props", {L"PRP", 0x854CC7}}, {"targets", {L"TGT", 0x854CC7}}, {"filters", {L"FLT", 0x854CC7}}, {"vcxitems", {L"VC", 0x854CC7}}, {"slnx", {L"SLN", 0x854CC7}}, {"user", {L"USR", 0x854CC7}},
    {"cmake", {L"CMK", 0x3F8F3F}}, {"mk", {L"MK", 0x6D4C41}}, {"mak", {L"MK", 0x6D4C41}}, {"gradle", {L"GRD", 0x02303A}}, {"pro", {L"QT", 0x41CD52}}, {"ninja", {L"NJ", 0x6D4C41}}, {"iss", {L"ISS", 0x6D4C41}}, {"msix", {L"PKG", 0x607D8B}}, {"vsix", {L"VSX", 0x854CC7}}, {"nuspec", {L"NUG", 0x004880}},
    // スクリプト・言語
    {"py", {L"PY", 0x3776AB}}, {"pyw", {L"PY", 0x3776AB}}, {"ipynb", {L"NB", 0xF37726}}, {"js", {L"JS", 0xF0DB4F}}, {"mjs", {L"JS", 0xF0DB4F}}, {"cjs", {L"JS", 0xF0DB4F}}, {"jsx", {L"JSX", 0x61DAFB}}, {"ts", {L"TS", 0x3178C6}}, {"tsx", {L"TSX", 0x3178C6}}, {"vue", {L"VUE", 0x41B883}}, {"svelte", {L"SV", 0xFF3E00}},
    {"java", {L"JV", 0xE76F00}}, {"kt", {L"KT", 0x7F52FF}}, {"kts", {L"KT", 0x7F52FF}}, {"scala", {L"SC", 0xDC322F}}, {"go", {L"GO", 0x00ADD8}}, {"rs", {L"RS", 0xDEA584}}, {"rb", {L"RB", 0xCC342D}}, {"php", {L"PHP", 0x777BB4}}, {"swift", {L"SW", 0xF05138}}, {"dart", {L"DT", 0x0175C2}}, {"lua", {L"LUA", 0x000080}}, {"pl", {L"PL", 0x39457E}}, {"r", {L"R", 0x276DC3}}, {"zig", {L"ZIG", 0xF7A41D}}, {"nim", {L"NIM", 0xFFE953}}, {"hs", {L"HS", 0x5D4F85}}, {"ex", {L"EX", 0x6E4A7E}}, {"erl", {L"ERL", 0xA90533}}, {"clj", {L"CLJ", 0x5881D8}}, {"asm", {L"ASM", 0x6E4C13}}, {"s", {L"ASM", 0x6E4C13}}, {"gd", {L"GD", 0x478CBF}}, {"sql", {L"SQL", 0xE38C00}},
    {"bat", {L"BAT", 0x4D4D4D}}, {"cmd", {L"CMD", 0x4D4D4D}}, {"ps1", {L"PS", 0x012456}}, {"psm1", {L"PS", 0x012456}}, {"sh", {L"SH", 0x4EAA25}}, {"bash", {L"SH", 0x4EAA25}}, {"zsh", {L"SH", 0x4EAA25}}, {"vbs", {L"VBS", 0x4D4D4D}},
    // データ・設定
    {"json", {L"{}", 0xCBCB41}}, {"jsonc", {L"{}", 0xCBCB41}}, {"json5", {L"{}", 0xCBCB41}}, {"yaml", {L"YML", 0xCB171E}}, {"yml", {L"YML", 0xCB171E}}, {"toml", {L"TML", 0x9C4221}}, {"ini", {L"INI", 0x6D8086}}, {"cfg", {L"CFG", 0x6D8086}}, {"conf", {L"CFG", 0x6D8086}}, {"config", {L"CFG", 0x6D8086}}, {"editorconfig", {L"CFG", 0x6D8086}}, {"env", {L"ENV", 0x6D8086}}, {"properties", {L"PRP", 0x6D8086}}, {"reg", {L"REG", 0x6D8086}},
    {"xml", {L"XML", 0xE37933}}, {"xaml", {L"XAM", 0x0C7BD4}}, {"axml", {L"XML", 0xE37933}}, {"plist", {L"PLT", 0x6D8086}}, {"xsd", {L"XSD", 0xE37933}}, {"xsl", {L"XSL", 0xE37933}}, {"resx", {L"RSX", 0xE37933}}, {"rc", {L"RC", 0x6D8086}}, {"idl", {L"IDL", 0x6D8086}}, {"def", {L"DEF", 0x6D8086}}, {"manifest", {L"MNF", 0x6D8086}}, {"appxmanifest", {L"MNF", 0x6D8086}}, {"vsixmanifest", {L"MNF", 0x6D8086}},
    {"csv", {L"CSV", 0x217346}}, {"tsv", {L"TSV", 0x217346}}, {"db", {L"DB", 0x607D8B}}, {"sqlite", {L"DB", 0x607D8B}}, {"proto", {L"PB", 0x4285F4}}, {"lock", {L"LCK", 0x78909C}}, {"map", {L"MAP", 0x78909C}}, {"pch", {L"PCH", 0x78909C}}, {"ilk", {L"ILK", 0x78909C}}, {"tlog", {L"LOG", 0x78909C}},
    // 文書
    {"md", {L"MD", 0x519ABA}}, {"markdown", {L"MD", 0x519ABA}}, {"txt", {L"TXT", 0x78909C}}, {"log", {L"LOG", 0x78909C}}, {"rtf", {L"RTF", 0x2B579A}}, {"tex", {L"TEX", 0x3D6117}}, {"rst", {L"RST", 0x78909C}}, {"adoc", {L"ADC", 0xE40046}},
    {"html", {L"HTM", 0xE34C26}}, {"htm", {L"HTM", 0xE34C26}}, {"css", {L"CSS", 0x264DE4}}, {"scss", {L"SCS", 0xCD6799}}, {"sass", {L"SAS", 0xCD6799}}, {"less", {L"LES", 0x1D365D}},
    {"pdf", {L"PDF", 0xE53935}}, {"doc", {L"DOC", 0x2B579A}}, {"docx", {L"DOC", 0x2B579A}}, {"xls", {L"XLS", 0x217346}}, {"xlsx", {L"XLS", 0x217346}}, {"xlsm", {L"XLS", 0x217346}}, {"ppt", {L"PPT", 0xD24726}}, {"pptx", {L"PPT", 0xD24726}}, {"odt", {L"ODT", 0x2B579A}}, {"epub", {L"EPB", 0x78909C}},
    // 画像
    {"png", {L"PNG", 0x26A69A}}, {"jpg", {L"JPG", 0x26A69A}}, {"jpeg", {L"JPG", 0x26A69A}}, {"gif", {L"GIF", 0x26A69A}}, {"bmp", {L"BMP", 0x26A69A}}, {"webp", {L"WBP", 0x26A69A}}, {"tga", {L"TGA", 0x26A69A}}, {"dds", {L"DDS", 0x26A69A}}, {"hdr", {L"HDR", 0x26A69A}}, {"exr", {L"EXR", 0x26A69A}}, {"tif", {L"TIF", 0x26A69A}}, {"tiff", {L"TIF", 0x26A69A}}, {"ico", {L"ICO", 0x26A69A}}, {"cur", {L"CUR", 0x26A69A}}, {"svg", {L"SVG", 0xFFB13B}}, {"psd", {L"PSD", 0x31A8FF}}, {"ai", {L"AI", 0xFF9A00}}, {"xcf", {L"XCF", 0x5C5543}}, {"kra", {L"KRA", 0x3BABFF}}, {"clip", {L"CLP", 0x26A69A}}, {"ktx", {L"KTX", 0x26A69A}}, {"ktx2", {L"KTX", 0x26A69A}}, {"astc", {L"AST", 0x26A69A}}, {"avif", {L"AVF", 0x26A69A}}, {"heic", {L"HEI", 0x26A69A}}, {"pic", {L"PIC", 0x26A69A}},
    // 3D・ゲーム
    {"fbx", {L"FBX", 0xFF7043}}, {"gltf", {L"GLT", 0x66BB6A}}, {"glb", {L"GLB", 0x66BB6A}}, {"obj", {L"OBJ", 0xEC6B8F}}, {"mtl", {L"MTL", 0xEC6B8F}}, {"mdl", {L"MDL", 0xAB47BC}}, {"dae", {L"DAE", 0xFF7043}}, {"blend", {L"BLD", 0xEA7600}}, {"3ds", {L"3DS", 0xFF7043}}, {"max", {L"MAX", 0x0696D7}}, {"ma", {L"MA", 0x37A5CC}}, {"mb", {L"MB", 0x37A5CC}}, {"stl", {L"STL", 0xEC6B8F}}, {"ply", {L"PLY", 0xEC6B8F}}, {"usd", {L"USD", 0x76B900}}, {"usda", {L"USD", 0x76B900}}, {"usdc", {L"USD", 0x76B900}}, {"usdz", {L"USZ", 0x76B900}}, {"abc", {L"ABC", 0xFF7043}}, {"vrm", {L"VRM", 0x66BB6A}}, {"pmx", {L"PMX", 0xAB47BC}}, {"pmd", {L"PMD", 0xAB47BC}}, {"vmd", {L"VMD", 0xAB47BC}}, {"vpd", {L"VPD", 0xAB47BC}}, {"x", {L"X", 0xAB47BC}}, {"mqo", {L"MQO", 0xAB47BC}}, {"bvh", {L"BVH", 0xFF7043}}, {"anim", {L"ANM", 0xFF7043}}, {"skel", {L"SKL", 0xFF7043}}, {"smd", {L"SMD", 0xFF7043}}, {"md2", {L"MD2", 0xFF7043}}, {"md5mesh", {L"MD5", 0xFF7043}}, {"3mf", {L"3MF", 0xEC6B8F}}, {"lwo", {L"LWO", 0xEC6B8F}}, {"c4d", {L"C4D", 0x011A6A}}, {"hip", {L"HIP", 0xFF4713}}, {"ztl", {L"ZTL", 0xEC6B8F}}, {"spp", {L"SPP", 0x26A69A}}, {"sbsar", {L"SBS", 0x26A69A}},
    {"unity", {L"UNT", 0x607D8B}}, {"prefab", {L"PRF", 0x607D8B}}, {"asset", {L"AST", 0x607D8B}}, {"meta", {L"MET", 0x78909C}}, {"mat", {L"MAT", 0x607D8B}}, {"controller", {L"CTL", 0x607D8B}}, {"uasset", {L"UE", 0x607D8B}}, {"umap", {L"UE", 0x607D8B}}, {"uproject", {L"UE", 0x607D8B}}, {"tscn", {L"SCN", 0x478CBF}}, {"tres", {L"RES", 0x478CBF}}, {"scene", {L"SCN", 0x607D8B}}, {"level", {L"LVL", 0x607D8B}}, {"tmx", {L"TMX", 0x8BC34A}}, {"tsx2", {L"TSX", 0x8BC34A}}, {"ldtk", {L"LDK", 0x8BC34A}}, {"pak", {L"PAK", 0x78909C}}, {"wad", {L"WAD", 0x78909C}}, {"bank", {L"BNK", 0xAB47BC}},
    // 音・動画・フォント
    {"wav", {L"WAV", 0xAB47BC}}, {"mp3", {L"MP3", 0xAB47BC}}, {"ogg", {L"OGG", 0xAB47BC}}, {"flac", {L"FLC", 0xAB47BC}}, {"aac", {L"AAC", 0xAB47BC}}, {"m4a", {L"M4A", 0xAB47BC}}, {"wma", {L"WMA", 0xAB47BC}}, {"aif", {L"AIF", 0xAB47BC}}, {"aiff", {L"AIF", 0xAB47BC}}, {"opus", {L"OPS", 0xAB47BC}}, {"mid", {L"MID", 0xAB47BC}}, {"midi", {L"MID", 0xAB47BC}}, {"xm", {L"XM", 0xAB47BC}}, {"mod", {L"MOD", 0xAB47BC}}, {"it", {L"IT", 0xAB47BC}}, {"fsb", {L"FSB", 0xAB47BC}}, {"ksound", {L"KSD", 0xAB47BC}},
    {"mp4", {L"MP4", 0xEF5350}}, {"mov", {L"MOV", 0xEF5350}}, {"avi", {L"AVI", 0xEF5350}}, {"mkv", {L"MKV", 0xEF5350}}, {"webm", {L"WBM", 0xEF5350}}, {"wmv", {L"WMV", 0xEF5350}}, {"flv", {L"FLV", 0xEF5350}}, {"m4v", {L"M4V", 0xEF5350}}, {"mpg", {L"MPG", 0xEF5350}}, {"mpeg", {L"MPG", 0xEF5350}}, {"bik", {L"BIK", 0xEF5350}}, {"usm", {L"USM", 0xEF5350}},
    {"ttf", {L"TTF", 0x8D6E63}}, {"otf", {L"OTF", 0x8D6E63}}, {"woff", {L"WFF", 0x8D6E63}}, {"woff2", {L"WF2", 0x8D6E63}}, {"fnt", {L"FNT", 0x8D6E63}}, {"ttc", {L"TTC", 0x8D6E63}},
    // 実行ファイル・アーカイブ
    {"exe", {L"EXE", 0x5E6AD2}}, {"dll", {L"DLL", 0x5E6AD2}}, {"lib", {L"LIB", 0x5E6AD2}}, {"pdb", {L"PDB", 0x78909C}}, {"so", {L"SO", 0x5E6AD2}}, {"a", {L"A", 0x5E6AD2}}, {"o", {L"O", 0x5E6AD2}}, {"dylib", {L"DYL", 0x5E6AD2}}, {"sys", {L"SYS", 0x5E6AD2}}, {"msi", {L"MSI", 0x5E6AD2}}, {"apk", {L"APK", 0x3DDC84}}, {"ipa", {L"IPA", 0x607D8B}}, {"jar", {L"JAR", 0xE76F00}}, {"wasm", {L"WSM", 0x654FF0}}, {"bin", {L"BIN", 0x78909C}}, {"dat", {L"DAT", 0x78909C}}, {"dmp", {L"DMP", 0x78909C}}, {"res", {L"RES", 0x78909C}}, {"tmp", {L"TMP", 0x78909C}}, {"bak", {L"BAK", 0x78909C}},
    {"zip", {L"ZIP", 0xF9A825}}, {"7z", {L"7Z", 0xF9A825}}, {"rar", {L"RAR", 0xF9A825}}, {"tar", {L"TAR", 0xF9A825}}, {"gz", {L"GZ", 0xF9A825}}, {"bz2", {L"BZ2", 0xF9A825}}, {"xz", {L"XZ", 0xF9A825}}, {"zst", {L"ZST", 0xF9A825}}, {"cab", {L"CAB", 0xF9A825}}, {"lz4", {L"LZ4", 0xF9A825}}, {"pkg", {L"PKG", 0xF9A825}},
    // Git など
    {"gitignore", {L"GIT", 0xF05133}}, {"gitattributes", {L"GIT", 0xF05133}}, {"gitmodules", {L"GIT", 0xF05133}}, {"gitkeep", {L"GIT", 0xF05133}}, {"patch", {L"PTH", 0xF05133}}, {"diff", {L"DIF", 0xF05133}},
    {"clang-format", {L"CF", 0x6D8086}}, {"clang-tidy", {L"CT", 0x6D8086}}, {"license", {L"LIC", 0x78909C}}, {"dockerfile", {L"DK", 0x2496ED}}, {"dockerignore", {L"DK", 0x2496ED}}, {"vcxproj.user", {L"USR", 0x854CC7}},
  };
  return t;
}

// ファイル名から アイコン（角丸の札。フォルダーは 黄色いフォルダー）を作る
static UIElement FileTypeIcon(const std::string& path) {
  bool dir = !path.empty() && path.back() == '/';
  if (dir) {
    auto f = Icon(L"\uE8B7", 16);
    f.Foreground(Argb(255, 229, 170, 40));
    f.Width(26);
    f.VerticalAlignment(VerticalAlignment::Center);
    return f;
  }
  size_t sl = path.find_last_of('/');
  std::string name = Lower(sl == std::string::npos ? path : path.substr(sl + 1));
  std::string ext;
  size_t dot = name.find_last_of('.');
  if (dot != std::string::npos) ext = name.substr(dot + 1);
  if (name == "cmakelists.txt") ext = "cmake";
  else if (name == "makefile" || name == "gnumakefile") ext = "mk";
  else if (name == "dockerfile") ext = "dockerfile";
  else if (name == "license" || name == "license.txt" || name == "license.md" || name == "copying") ext = "license";
  else if (name.size() > 1 && name[0] == '.' && dot == 0) ext = name.substr(1);  // .gitignore など
  const auto& tb = FtTable();
  auto it = tb.find(ext);
  std::wstring label;
  uint32_t color = 0x78909C;
  if (it != tb.end()) { label = it->second.label; color = it->second.color; }
  else if (!ext.empty()) { label = W(ext).substr(0, 3); for (auto& c : label) c = (wchar_t)towupper(c); }
  else label = L"\u00b7";
  // 明るい色には 黒い字、暗い色には 白い字
  int r = (color >> 16) & 255, g = (color >> 8) & 255, b = color & 255;
  bool light = (r * 299 + g * 587 + b * 114) / 1000 > 170;
  Ctl::Border bd;
  bd.Width(26);
  bd.Height(18);
  bd.CornerRadius(CornerRadiusHelper::FromUniformRadius(4));
  bd.Background(Argb(255, (uint8_t)r, (uint8_t)g, (uint8_t)b));
  bd.VerticalAlignment(VerticalAlignment::Center);
  auto t = TB(label, 9, true);
  t.TextTrimming(TextTrimming::None);
  t.HorizontalAlignment(HorizontalAlignment::Center);
  t.Foreground(light ? Argb(255, 30, 30, 30) : Argb(255, 255, 255, 255));
  bd.Child(t);
  Ctl::ToolTipService::SetToolTip(bd, box_value(ext.empty() ? L"拡張子なし" : W("." + ext)));
  return bd;
}

static UIElement StatusBadge(const FileChange& f);
static void OpenChangedFile(const std::string& rel, const std::string& hash);
static void RevealInExplorer(const std::string& rel);
static UIElement CFileRow(int i) {
  const CSeg& sg = g_csegs[(size_t)i];
  FileChange fc;
  fc.x = sg.st;
  fc.y = ' ';
  fc.path = sg.path;
  Ctl::Grid g;
  g.Height(30);
  g.ColumnSpacing(6);
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromValueAndType(1, GridUnitType::Star)); g.ColumnDefinitions().Append(c); }
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::Auto()); g.ColumnDefinitions().Append(c); }
  size_t slash = sg.path.find_last_of('/');
  std::string name = slash == std::string::npos ? sg.path : sg.path.substr(slash + 1);
  std::string dir = slash == std::string::npos ? "" : sg.path.substr(0, slash + 1);
  // 先頭のフォルダーは薄く、ファイル名は濃く（長いときは、フォルダーのほうを省く）
  Ctl::Grid names;
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromValueAndType(1, GridUnitType::Auto)); names.ColumnDefinitions().Append(c); }
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::Auto()); names.ColumnDefinitions().Append(c); }
  auto nm = TB(W(name), 13, true);
  nm.TextTrimming(TextTrimming::CharacterEllipsis);
  nm.VerticalAlignment(VerticalAlignment::Center);
  Ctl::StackPanel sp;
  sp.Orientation(Ctl::Orientation::Horizontal);
  sp.VerticalAlignment(VerticalAlignment::Center);
  { auto fi = FileTypeIcon(sg.path); fi.as<FrameworkElement>().Margin(ThicknessHelper::FromLengths(0, 0, 6, 0)); sp.Children().Append(fi); }
  sp.Children().Append(nm);
  if (!dir.empty()) {
    auto d = TB(W(dir), 11, false, 0.5);
    d.Margin(ThicknessHelper::FromLengths(6, 0, 0, 0));
    d.TextTrimming(TextTrimming::CharacterEllipsis);
    d.MaxWidth(110);
    sp.Children().Append(d);
  }
  Ctl::ToolTipService::SetToolTip(g, box_value(W(sg.path)));
  Ctl::Grid::SetColumn(sp, 0);
  g.Children().Append(sp);
  auto badge = StatusBadge(fc);
  Ctl::Grid::SetColumn(badge.as<FrameworkElement>(), 1);
  g.Children().Append(badge);
  g.Background(Argb(1, 0, 0, 0));
  {
    std::string rel = sg.path, hash = G.selHash;
    g.DoubleTapped([rel, hash](auto&&, auto&&) { OpenChangedFile(rel, hash); });
    Ctl::MenuFlyout m;
    m.Items().Append(MenuItem(KindOf(rel) == Kind::Audio ? L"再生する（ダブルクリック）" : L"開く（ダブルクリック）", [rel, hash] { OpenChangedFile(rel, hash); }, L""));
    m.Items().Append(MenuItem(L"エクスプローラーで開く", [rel] { RevealInExplorer(rel); }, L""));
    m.Items().Append(MenuItem(L"パスをコピー", [rel] { CopyText(rel); }, L""));
    g.ContextFlyout(m);
  }
  return g;
}

static void ShowCommitFile(int i) {
  if (i < 0 || i >= (int)g_csegs.size()) return;
  const CSeg& sg = g_csegs[(size_t)i];
  G.diffLines = sg.lines;
  if (KindOf(sg.path) != Kind::Text || (sg.lines.size() == 1 && sg.lines[0].text.rfind("バイナリ ファイル", 0) == 0)) {
    ShowPreview(sg.path, G.selHash);
    return;
  }
  HidePreview();
  if (G.diffLines.empty()) {
    kgit::DiffLine l;
    l.type = 'h';
    l.text = "（差分はありません。バイナリのときは テキストの差分として表示できません）";
    G.diffLines.push_back(l);
  }
  ApplyDiffView();
  G.dEmpty.Visibility(Visibility::Collapsed);
}

// コミットの情報欄：題名（大きく）→ 概要（本文）→ コミット ID・作者・日時（ラベル付き）
static void FillCommitInfo(const kgit::CommitDetail& det, const std::string& hash, const std::string& subj) {
  auto p = G.cInfo;
  p.Children().Clear();
  std::string msg = det.ok ? kgit::Trim(det.message) : "";
  std::string title = subj, body;
  if (!msg.empty()) {
    size_t nl = msg.find('\n');
    title = kgit::Trim(msg.substr(0, nl));
    if (nl != std::string::npos) body = kgit::Trim(msg.substr(nl + 1));
  }
  auto wrap = [](Ctl::TextBlock t) { t.TextWrapping(TextWrapping::Wrap); t.TextTrimming(TextTrimming::None); t.IsTextSelectionEnabled(true); return t; };
  p.Children().Append(wrap(TB(W(title), 15, true)));
  if (!body.empty()) {
    Ctl::ScrollViewer sv;
    sv.MaxHeight(110);
    sv.Content(wrap(TB(W(body), 12, false, 0.75)));
    p.Children().Append(sv);
  }
  Ctl::Border line;
  line.Height(1);
  line.Background(Argb(50, 128, 128, 128));
  line.Margin(ThicknessHelper::FromLengths(0, 4, 0, 2));
  p.Children().Append(line);
  auto row = [&](const wchar_t* label, UIElement v) {
    Ctl::Grid g;
    g.ColumnSpacing(8);
    { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromPixels(62)); g.ColumnDefinitions().Append(c); }
    { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromValueAndType(1, GridUnitType::Star)); g.ColumnDefinitions().Append(c); }
    auto l = TB(label, 11, false, 0.5);
    l.VerticalAlignment(VerticalAlignment::Center);
    Ctl::Grid::SetColumn(l, 0);
    g.Children().Append(l);
    Ctl::Grid::SetColumn(v.as<FrameworkElement>(), 1);
    g.Children().Append(v);
    p.Children().Append(g);
  };
  {  // コミット ID：短い形を枠で囲む。押すと、完全な ID をコピーする
    Ctl::StackPanel sp;
    sp.Orientation(Ctl::Orientation::Horizontal);
    Ctl::Border chip;
    chip.CornerRadius(CornerRadiusHelper::FromUniformRadius(4));
    chip.Padding(ThicknessHelper::FromLengths(7, 2, 7, 2));
    chip.Background(Argb(40, 128, 128, 128));
    auto id = TB(W(hash.substr(0, 7)), 12, true);
    id.FontFamily(Media::FontFamily(L"Consolas"));
    chip.Child(id);
    Ctl::ToolTipService::SetToolTip(chip, box_value(H(hash + "\n押すと 完全な ID をコピーします")));
    chip.Tapped([hash](auto&&, auto&&) { CopyText(hash); SetStatus("コミット ID をコピーしました"); });
    sp.Children().Append(chip);
    row(L"コミット ID", sp);
  }
  if (det.ok) {
    Ctl::StackPanel who;
    who.Children().Append(TB(W(det.author), 13, true));
    who.Children().Append(TB(W(det.email), 11, false, 0.5));
    row(L"作者", who);
    row(L"日時", TB(W(det.date), 12, false, 0.85));
  }
}

static void OpenCommit(const std::string& hash, const std::string& subj) {
  if (!G.pend.empty()) { if (!SaveInlineNow()) G.pend.clear(); }
  if (G.cur < 0) return;
  G.selHash = hash;
  G.selPath.clear();
  G.editable = false;
  bool ws = G.diffIgnoreWs;
  G.lastDiff = [hash, subj] { OpenCommit(hash, subj); };
  LeaveSpecial();
  SetCommitMode(true);
  G.diffTitle.Text(H(subj));  // コミット ID は、左の情報欄に出す
  int gen = G.gen;
  std::wstring path = CurW();
  auto det = std::make_shared<kgit::CommitDetail>();
  auto segs = std::make_shared<std::vector<CSeg>>();
  Bg([=] {
       kgit::LoadCommitDetail(path, hash, *det);
       Cmd c = {"show", "--format=", "-p", "--no-color", hash};
       if (ws) c.insert(c.begin() + 1, "-w");
       std::string text = kgit::RunGit(path, c).out;
       std::vector<std::string> cur;
       std::string curPath;
       auto flush = [&] {
         if (cur.empty()) return;
         std::string joined;
         for (const auto& ln : cur) joined += ln + '\n';
         CSeg sg;
         sg.path = curPath;
         sg.st = 'M';
         for (const auto& f : det->files) if (f.path == curPath) sg.st = f.st;
         sg.lines = kgit::ParseDiff(joined, 20000);
         for (const auto& l : sg.lines) { if (l.type == '+') ++sg.add; else if (l.type == '-') ++sg.del; }
         segs->push_back(std::move(sg));
         cur.clear();
       };
       for (const auto& ln : kgit::SplitLines(text)) {
         if (ln.rfind("diff --git ", 0) == 0) {
           flush();
           size_t b = ln.rfind(" b/");
           curPath = b == std::string::npos ? ln : ln.substr(b + 3);
         }
         cur.push_back(ln);
       }
       flush();
     },
     [=] {
       if (gen != G.gen || hash != G.selHash) return;
       g_csegs = std::move(*segs);
       int ta = 0, td = 0;
       for (const auto& sg : g_csegs) { ta += sg.add; td += sg.del; }
       G.diffAdd.Text(ta ? L"+" + std::to_wstring(ta) : L"");
       G.diffDel.Text(td ? L"\u2212" + std::to_wstring(td) : L"");
       FillCommitInfo(*det, hash, subj);
       G.cCount.Text(std::to_wstring(g_csegs.size()) + L" 件の変更ファイル");
       g_cfiles.Set((int)g_csegs.size(), g_csegs.empty() ? -1 : 0);
       if (g_csegs.empty()) { G.diffLines.clear(); ApplyDiffView(); G.dEmpty.Visibility(Visibility::Visible); }
       else ShowCommitFile(0);
     });
}

// ---------------------------------------------------------------- 作者のアイコン
static std::string Md5Hex(const std::string& in) {
  BCRYPT_ALG_HANDLE alg = nullptr;
  BCRYPT_HASH_HANDLE h = nullptr;
  std::string out;
  if (BCryptOpenAlgorithmProvider(&alg, BCRYPT_MD5_ALGORITHM, nullptr, 0) == 0) {
    unsigned char dig[16] = {};
    if (BCryptCreateHash(alg, &h, nullptr, 0, nullptr, 0, 0) == 0) {
      BCryptHashData(h, (PUCHAR)in.data(), (ULONG)in.size(), 0);
      BCryptFinishHash(h, dig, 16, 0);
      BCryptDestroyHash(h);
      static const char* hex = "0123456789abcdef";
      for (unsigned char b : dig) { out += hex[b >> 4]; out += hex[b & 15]; }
    }
    BCryptCloseAlgorithmProvider(alg, 0);
  }
  return out;
}

// メールアドレスから、アイコンの URL を決める。GitHub の noreply アドレスはユーザー名を取り出して github.com の画像、
// それ以外は Gravatar（登録がなければ 404 になるので、頭文字の丸のまま）
static std::wstring AvatarUrl(const std::string& emailRaw) {
  std::string e = Lower(kgit::Trim(emailRaw));
  if (e.empty()) return L"";
  const std::string nr = "@users.noreply.github.com";
  if (e.size() > nr.size() && e.compare(e.size() - nr.size(), nr.size(), nr) == 0) {
    std::string user = e.substr(0, e.size() - nr.size());
    size_t plus = user.find('+');
    if (plus != std::string::npos) user = user.substr(plus + 1);
    if (user.empty() || user.find_first_of("/?#& ") != std::string::npos) return L"";
    return L"https://github.com/" + W(user) + L".png?size=48";
  }
  return L"https://www.gravatar.com/avatar/" + W(Md5Hex(e)) + L"?s=48&d=404";
}

// ---------------------------------------------------------------- コードの色（Viasfora / VS Dark+・Light+ に合わせる）
static bool IsDarkEffective();
namespace syn {
enum K { Plain, Keyword, Control, Type, Func, Macro, Var, Str, Num, Comment, Pre, Rb0, Rb1, Rb2 };
struct Pal { uint32_t c[14]; };
// 順番は enum K。Plain は 0（指定しない）
static const Pal kDark = {{0, 0x569cd6, 0xd8a0df, 0x4ec9b0, 0xdcdcaa, 0xbd63c5, 0x9cdcfe, 0xd69d85, 0xb5cea8, 0x57a64a, 0x9b9b9b, 0xffd700, 0xda70d6, 0x179fff}};
static const Pal kLight = {{0, 0x0000ff, 0x8f08c4, 0x2b91af, 0x74531f, 0x6f008a, 0x1f377f, 0xa31515, 0x000000, 0x008000, 0x808080, 0xc99a00, 0xb03bb0, 0x0b6fd6}};
static bool In(const std::wstring& w, std::initializer_list<const wchar_t*> l) { for (auto s : l) if (w == s) return true; return false; }
static bool IsControl(const std::wstring& w) {
  return In(w, {L"if", L"else", L"for", L"while", L"do", L"switch", L"case", L"default", L"break", L"continue", L"return", L"goto", L"try", L"catch", L"throw", L"co_return", L"co_yield", L"co_await", L"foreach", L"yield", L"await", L"finally"});
}
static bool IsKeyword(const std::wstring& w) {
  return In(w, {L"class", L"struct", L"enum", L"union", L"namespace", L"using", L"typedef", L"template", L"typename", L"const", L"constexpr", L"consteval", L"constinit", L"static", L"extern", L"inline", L"virtual", L"override", L"final", L"explicit", L"public", L"private", L"protected", L"new", L"delete", L"this", L"operator", L"sizeof", L"alignof", L"decltype", L"auto", L"void", L"bool", L"char", L"short", L"int", L"long", L"float", L"double", L"unsigned", L"signed", L"true", L"false", L"nullptr", L"null", L"volatile", L"mutable", L"noexcept", L"concept", L"requires", L"static_cast", L"dynamic_cast", L"reinterpret_cast", L"const_cast", L"var", L"string", L"object", L"interface", L"abstract", L"sealed", L"readonly", L"async", L"def", L"function", L"let", L"import", L"from", L"export", L"in", L"is", L"as", L"not", L"and", L"or", L"None", L"True", L"False", L"self", L"cbuffer", L"float2", L"float3", L"float4", L"uint", L"matrix", L"register"});
}
static bool IdStart(wchar_t c) { return (c >= L'A' && c <= L'Z') || (c >= L'a' && c <= L'z') || c == L'_' || c > 0x7f; }
static bool IdChar(wchar_t c) { return IdStart(c) || (c >= L'0' && c <= L'9'); }
}  // namespace syn

// 1 行を トークンに分けて cb(始まり, 終わり, 種類) を呼ぶ（Plain は呼ばない）。inBlock は /* */ の途中かどうか（行をまたぐ。差分では nullptr）
static void TokenizeLine(const std::wstring& s, bool* inBlock, const std::function<void(size_t, size_t, syn::K)>& cb) {
  using namespace syn;
  size_t n = s.size(), i = 0, first = s.find_first_not_of(L" "+std::wstring(1, L'\t'));
  if (inBlock && *inBlock) {
    size_t e = s.find(L"*/");
    if (e == std::wstring::npos) { if (n) cb(0, n, Comment); return; }
    cb(0, e + 2, Comment);
    *inBlock = false;
    i = e + 2;
  } else if (first != std::wstring::npos) {
    if (s[first] == L'#') { cb(0, n, Pre); return; }
    if (!inBlock && (s[first] == L'*' || s.compare(first, 2, L"/*") == 0)) { cb(0, n, Comment); return; }  // 差分では 行頭の * や /* を 複数行コメントの続きとみなす（足した近似）
  }
  int depth = 0;
  while (i < n) {
    wchar_t c = s[i];
    if (c == L'/' && i + 1 < n && s[i + 1] == L'/') { cb(i, n, Comment); return; }
    if (c == L'/' && i + 1 < n && s[i + 1] == L'*') {
      size_t e = s.find(L"*/", i + 2);
      if (e == std::wstring::npos) { cb(i, n, Comment); if (inBlock) *inBlock = true; return; }
      cb(i, e + 2, Comment); i = e + 2; continue;
    }
    if (c == L'"' || c == L'\'') {
      size_t j = i + 1;
      while (j < n && s[j] != c) { if (s[j] == L'\\') ++j; ++j; }
      j = std::min(j + 1, n);
      cb(i, j, Str); i = j; continue;
    }
    if (c >= L'0' && c <= L'9') {
      size_t j = i;
      while (j < n && (IdChar(s[j]) || s[j] == L'.' || s[j] == L'\'')) ++j;
      cb(i, j, Num); i = j; continue;
    }
    if (IdStart(c)) {
      size_t j = i;
      while (j < n && IdChar(s[j])) ++j;
      std::wstring w = s.substr(i, j - i);
      size_t k = j;
      while (k < n && s[k] == L' ') ++k;
      bool call = k < n && s[k] == L'(';
      bool allCaps = w.size() > 1 && std::all_of(w.begin(), w.end(), [](wchar_t x) { return (x >= L'A' && x <= L'Z') || x == L'_' || (x >= L'0' && x <= L'9'); });
      K kind = Var;
      if (IsControl(w)) kind = Control;
      else if (IsKeyword(w)) kind = Keyword;
      else if (allCaps) kind = Macro;
      else if (call) kind = Func;
      else if (w.size() > 2 && w.compare(w.size() - 2, 2, L"_t") == 0) kind = Type;
      else if (w[0] >= L'A' && w[0] <= L'Z') kind = Type;
      cb(i, j, kind); i = j; continue;
    }
    if (c == L'(' || c == L'[' || c == L'{') { cb(i, i + 1, (K)(Rb0 + depth % 3)); ++depth; ++i; continue; }
    if (c == L')' || c == L']' || c == L'}') { if (depth > 0) --depth; cb(i, i + 1, (K)(Rb0 + depth % 3)); ++i; continue; }
    ++i;
  }
}

static uint32_t SynRgb(syn::K k) { return (IsDarkEffective() ? syn::kDark : syn::kLight).c[k]; }

// 1 行のコードを、色つきの Run に分けて TextBlock へ入れる。括弧の色は、その行の中の入れ子の深さで決める
static void Colorize(Ctl::TextBlock& tb, const std::wstring& prefix, const std::wstring& s) {
  auto inl = tb.Inlines();
  auto emit = [&](const std::wstring& txt, syn::K k) {
    if (txt.empty()) return;
    winrt::Microsoft::UI::Xaml::Documents::Run r;
    r.Text(winrt::hstring(txt));
    if (k != syn::Plain) { uint32_t v = SynRgb(k); r.Foreground(Argb(255, (uint8_t)(v >> 16), (uint8_t)(v >> 8), (uint8_t)v)); }
    inl.Append(r);
  };
  emit(prefix, syn::Plain);
  size_t at = 0;
  TokenizeLine(s, nullptr, [&](size_t a, size_t b, syn::K k) { if (a > at) emit(s.substr(at, a - at), syn::Plain); emit(s.substr(a, b - a), k); at = b; });
  if (at < s.size()) emit(s.substr(at), syn::Plain);
}

// ---------------------------------------------------------------- 行の組み立て
static void UpdateSaveBtn();
static UIElement StatusBadge(const FileChange& f);
static UIElement FileLine(const kgit::DiffLine& l, bool summary) {
  std::vector<std::string> f;
  { std::stringstream ss(l.text); std::string t; while (std::getline(ss, t, '\t')) f.push_back(t); }
  while (f.size() < 4) f.push_back("");
  FileChange fc;
  fc.x = f[0].empty() ? 'M' : f[0][0];
  fc.y = ' ';
  fc.path = f[1];
  Ctl::Grid g;
  g.ColumnSpacing(10);
  g.Height(summary ? 32 : 30);
  g.Padding(ThicknessHelper::FromLengths(8, 0, 8, 0));
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::Auto()); g.ColumnDefinitions().Append(c); }
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromValueAndType(1, GridUnitType::Star)); g.ColumnDefinitions().Append(c); }
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::Auto()); g.ColumnDefinitions().Append(c); }
  auto badge = StatusBadge(fc);
  Ctl::Grid::SetColumn(badge.as<FrameworkElement>(), 0);
  g.Children().Append(badge);
  size_t slash = f[1].find_last_of('/');
  std::string name = slash == std::string::npos ? f[1] : f[1].substr(slash + 1);
  std::string dir = slash == std::string::npos ? "" : f[1].substr(0, slash + 1);
  Ctl::StackPanel sp;
  sp.Orientation(Ctl::Orientation::Horizontal);
  sp.Spacing(8);
  sp.VerticalAlignment(VerticalAlignment::Center);
  sp.Children().Append(FileTypeIcon(f[1]));
  sp.Children().Append(TB(W(name), 14, true));
  if (!dir.empty()) sp.Children().Append(TB(W(dir), 11, false, 0.55));
  Ctl::Grid::SetColumn(sp, 1);
  g.Children().Append(sp);
  Ctl::StackPanel st;
  st.Orientation(Ctl::Orientation::Horizontal);
  st.Spacing(8);
  st.VerticalAlignment(VerticalAlignment::Center);
  if (f[2] != "0") { auto t = TB(W("+" + f[2]), 12, true); t.Foreground(Argb(255, 60, 190, 100)); st.Children().Append(t); }
  if (f[3] != "0") { auto t = TB(W("−" + f[3]), 12, true); t.Foreground(Argb(255, 230, 80, 70)); st.Children().Append(t); }
  Ctl::Grid::SetColumn(st, 2);
  g.Children().Append(st);
  if (summary) {
    int target = l.newNo;
    g.Background(Argb(1, 0, 0, 0));
    g.Tapped([target](auto&&, auto&&) { g_diff.lv.ScrollIntoView(box_value(G.set.sideBySide && target < (int)g_sbsOf.size() ? g_sbsOf[(size_t)target] : target), Ctl::ScrollIntoViewAlignment::Leading); });
    Ctl::ToolTipService::SetToolTip(g, box_value(L"クリックで この差分へ移動します"));
  } else {
    g.Background(Argb(40, 128, 128, 128));
    g.Margin(ThicknessHelper::FromLengths(0, 8, 0, 2));
  }
  return g;
}

static void UpdateSaveBtn();
static UIElement DiffRow(int i) {
  const auto& l = G.diffLines[(size_t)i];
  if (l.type == 'S' || l.type == 'F') return FileLine(l, l.type == 'S');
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
  if (l.type != '@' && l.type != 'h') {
    Ctl::Border gut;  // 行番号の列は、少し濃くする
    gut.Background(Argb(28, 128, 128, 128));
    Ctl::Grid::SetColumn(gut, 0);
    Ctl::Grid::SetColumnSpan(gut, 2);
    g.Children().Append(gut);
    if (l.type == '+' || l.type == '-') {
      Ctl::Border bar;  // 追加・削除の行の左端に、色の帯を付ける
      bar.Width(3);
      bar.HorizontalAlignment(HorizontalAlignment::Left);
      bar.Background(l.type == '+' ? Argb(255, 60, 190, 100) : Argb(255, 230, 80, 70));
      Ctl::Grid::SetColumn(bar, 0);
      g.Children().Append(bar);
    }
    num(l.oldNo, 0);
    num(l.newNo, 1);
  }
  std::string prefix = l.type == '+' ? "+ " : l.type == '-' ? "- " : "  ";
  bool plain = l.type == '@' || l.type == 'h';
  auto t = TB(plain ? W(l.text) : L"", 13, l.type == '@');
  if (!plain) Colorize(t, W(prefix), W(l.text));
  t.FontFamily(mono);
  t.TextTrimming(TextTrimming::None);
  t.TextWrapping(TextWrapping::NoWrap);
  t.IsTextSelectionEnabled(true);
  if (l.type == 'h') { t.FontFamily(Media::FontFamily(L"Segoe UI Variable")); t.FontSize(13); }
  Ctl::Grid::SetColumn(t, l.type == 'h' ? 0 : 2);
  if (l.type == 'h') Ctl::Grid::SetColumnSpan(t, 3);
  g.Children().Append(t);
  // 二段がまえの編集（1 段目）：作業中の変更の行を クリックすると、その場で 1 行だけ書き換えられる。
  // ファイル全体を直したいときは 2 段目の「編集」ボタン（全体エディター）を使う
  if ((l.type == '+' || l.type == ' ') && l.newNo > 0 && G.editable && G.selHash.empty() && !G.set.sideBySide) {
    int no = l.newNo;
    std::string orig = l.text;
    auto pit = G.pend.find(no);
    if (pit != G.pend.end()) { t.Text(L""); t.Inlines().Clear(); Colorize(t, W(prefix), W(pit->second)); }
    Ctl::ToolTipService::SetToolTip(g, box_value(L"クリックで この行を書き換えます（Enter で確定 Esc で取り消し。Ctrl+S で保存）"));
    g.Tapped([g, t, no, orig, prefix, mono](auto&&, auto&&) {
      for (auto c : g.Children()) if (c.try_as<Ctl::TextBox>()) return;  // もう編集中
      auto cur = G.pend.find(no);
      std::string now = cur != G.pend.end() ? cur->second : orig;
      Ctl::TextBox tb;
      tb.Text(W(now));
      tb.FontFamily(mono);
      tb.FontSize(13);
      tb.MinHeight(0);
      tb.Padding(ThicknessHelper::FromLengths(4, 0, 4, 0));
      tb.IsSpellCheckEnabled(false);
      tb.AcceptsReturn(false);
      Ctl::Grid::SetColumn(tb, 2);
      t.Visibility(Visibility::Collapsed);
      g.Children().Append(tb);
      auto done = std::make_shared<bool>(false);
      auto finish = [g, t, tb, no, orig, prefix, done](bool commit) {
        if (*done) return;
        *done = true;
        std::string txt = commit ? kgit::ToUtf8(std::wstring(tb.Text())) : std::string();
        for (auto& ch : txt) if (ch == '\r' || ch == '\n') ch = ' ';
        std::string shown = orig;
        if (commit) {
          if (txt != orig) G.pend[no] = txt; else G.pend.erase(no);
        }
        auto it = G.pend.find(no);
        if (it != G.pend.end()) shown = it->second;
        Ctl::TextBlock tt = t;
        tt.Inlines().Clear();
        Colorize(tt, W(prefix), W(shown));
        tt.Visibility(Visibility::Visible);
        uint32_t k = 0;
        if (g.Children().IndexOf(tb, k)) g.Children().RemoveAt(k);
        UpdateSaveBtn();
      };
      tb.LostFocus([finish](auto&&, auto&&) { finish(true); });
      tb.KeyDown([finish](auto&&, Input::KeyRoutedEventArgs const& e) {
        if (e.Key() == winrt::Windows::System::VirtualKey::Enter) { e.Handled(true); finish(true); }
        else if (e.Key() == winrt::Windows::System::VirtualKey::Escape) { e.Handled(true); finish(false); }
      });
      tb.Focus(FocusState::Programmatic);
      tb.SelectAll();
    });
  }
  if (l.type == '+') g.Background(Argb(46, 60, 190, 80));
  else if (l.type == '-') g.Background(Argb(46, 230, 70, 70));
  else if (l.type == '@') g.Background(Argb(30, 80, 140, 255));
  return g;
}

// ---------------------------------------------------------------- 左右に並べる差分
// 連続する「−」と「+」の塊を、上から順に左右へ対にする（数が違えば、足りない側は空欄）
static void BuildSbs() {
  g_sbs.clear();
  g_sbsOf.assign(G.diffLines.size(), 0);
  size_t n = G.diffLines.size();
  for (size_t i = 0; i < n;) {
    char t = G.diffLines[i].type;
    if (t == '-' || t == '+') {
      std::vector<int> dels, adds;
      size_t j = i;
      while (j < n && G.diffLines[j].type == '-') dels.push_back((int)j++);
      while (j < n && G.diffLines[j].type == '+') adds.push_back((int)j++);
      size_t m = std::max(dels.size(), adds.size());
      for (size_t k = 0; k < m; ++k) {
        SbsRow r;
        if (k < dels.size()) r.l = dels[k];
        if (k < adds.size()) r.r = adds[k];
        if (k < dels.size()) g_sbsOf[(size_t)dels[k]] = (int)g_sbs.size();
        if (k < adds.size()) g_sbsOf[(size_t)adds[k]] = (int)g_sbs.size();
        g_sbs.push_back(r);
      }
      i = j;
      continue;
    }
    SbsRow r;
    if (t == ' ') { r.l = r.r = (int)i; } else r.full = (int)i;
    g_sbsOf[i] = (int)g_sbs.size();
    g_sbs.push_back(r);
    ++i;
  }
}

static UIElement FileLine(const kgit::DiffLine& l, bool summary);
static UIElement DiffRow(int i);
static UIElement SbsRowView(int idx) {
  const SbsRow& sr = g_sbs[(size_t)idx];
  if (sr.full >= 0) return DiffRow(sr.full);
  Ctl::Grid g;
  auto col = [&](double w, bool star) {
    Ctl::ColumnDefinition c;
    c.Width(star ? GridLengthHelper::FromValueAndType(1, GridUnitType::Star) : GridLengthHelper::FromPixels(w));
    g.ColumnDefinitions().Append(c);
  };
  col(44, false); col(0, true); col(1, false); col(44, false); col(0, true);
  Media::FontFamily mono(L"Consolas");
  auto side = [&](int li, int c0, bool left) {
    Ctl::Border bg;
    Ctl::Grid::SetColumn(bg, c0);
    Ctl::Grid::SetColumnSpan(bg, 2);
    if (li >= 0) {
      const auto& l = G.diffLines[(size_t)li];
      if (l.type == '+') bg.Background(Argb(46, 60, 190, 80));
      else if (l.type == '-') bg.Background(Argb(46, 230, 70, 70));
      auto num = TB(std::to_wstring(left ? l.oldNo : l.newNo), 12, false, 0.5);
      num.FontFamily(mono);
      num.HorizontalAlignment(HorizontalAlignment::Right);
      num.Margin(ThicknessHelper::FromLengths(0, 0, 8, 0));
      Ctl::Grid::SetColumn(num, c0);
      auto t = TB(L"", 13);
      Colorize(t, L"", W(l.text));
      t.FontFamily(mono);
      t.TextTrimming(TextTrimming::None);
      t.TextWrapping(TextWrapping::NoWrap);
      t.IsTextSelectionEnabled(true);
      t.Margin(ThicknessHelper::FromLengths(4, 0, 0, 0));
      Ctl::Grid::SetColumn(t, c0 + 1);
      g.Children().Append(bg);
      g.Children().Append(num);
      g.Children().Append(t);
    } else {
      bg.Background(Argb(18, 128, 128, 128));  // 相手側にだけある行のとき、こちらは空欄
      g.Children().Append(bg);
    }
  };
  side(sr.l, 0, true);
  Ctl::Border sep;
  sep.Background(Argb(60, 128, 128, 128));
  Ctl::Grid::SetColumn(sep, 2);
  g.Children().Append(sep);
  side(sr.r, 3, false);
  return g;
}

static void ApplyDiffView() {
  if (G.set.sideBySide) { BuildSbs(); g_diff.Set((int)g_sbs.size()); }
  else g_diff.Set((int)G.diffLines.size());
}

static std::string StatusWord(const FileChange& f) {
  char c = f.conflicted ? '!' : f.untracked() ? 'A' : (f.staged() && f.x != ' ' ? f.x : f.y);
  return std::string(1, c);
}

// 状態を、色つきの小さなアイコンで見せる（追加は緑、変更は黄、削除は赤、改名は青、競合は赤の警告）
static UIElement StatusBadge(const FileChange& f) {
  char c = StatusWord(f)[0];
  const wchar_t* glyph = L"\uE70F";
  uint8_t r = 229, g = 170, b = 40;
  if (c == 'A' || c == '?') { glyph = L"\uE710"; r = 60; g = 190; b = 100; }
  else if (c == 'D') { glyph = L"\uE738"; r = 230; g = 80; b = 70; }
  else if (c == 'R' || c == 'C') { glyph = L"\uE8AB"; r = 76; g = 139; b = 245; }
  else if (c == '!') { glyph = L"\uE7BA"; r = 232; g = 80; b = 60; }
  Ctl::Border bd;
  bd.Width(22);
  bd.Height(22);
  bd.CornerRadius(CornerRadiusHelper::FromUniformRadius(5));
  bd.Background(Argb(46, r, g, b));
  auto ic = Icon(glyph, 12);
  ic.Foreground(Argb(255, r, g, b));
  ic.HorizontalAlignment(HorizontalAlignment::Center);
  ic.VerticalAlignment(VerticalAlignment::Center);
  bd.Child(ic);
  return bd;
}

// ---- ファイルを、外のエディターで開く（既定は VS Code）
static std::wstring WinPath(std::wstring p) {
  for (auto& ch : p) if (ch == L'/') ch = L'\\';
  return p;
}
static std::wstring FileOf(const std::string& rel) { return WinPath(CurW() + L"\\" + W(rel)); }

static std::wstring EnvW(const wchar_t* n) {
  wchar_t b[MAX_PATH * 2];
  DWORD k = GetEnvironmentVariableW(n, b, (DWORD)std::size(b));
  return k > 0 && k < std::size(b) ? std::wstring(b, k) : L"";
}

// VS Code の本体（Code.exe）を探す。ユーザー単位のインストールと、全ユーザーのインストールを見る
static std::wstring FindVSCode() {
  for (const std::wstring& c : {EnvW(L"LOCALAPPDATA") + L"\\Programs\\Microsoft VS Code\\Code.exe",
                                EnvW(L"ProgramFiles") + L"\\Microsoft VS Code\\Code.exe"})
    if (GetFileAttributesW(c.c_str()) != INVALID_FILE_ATTRIBUTES) return c;
  return L"";
}

// Visual Studio の本体（devenv.exe）を、vswhere で探す
static std::wstring FindDevenv() {
  std::wstring vw = EnvW(L"ProgramFiles(x86)") + L"\\Microsoft Visual Studio\\Installer\\vswhere.exe";
  if (GetFileAttributesW(vw.c_str()) == INVALID_FILE_ATTRIBUTES) return L"";
  SECURITY_ATTRIBUTES sa{sizeof sa, nullptr, TRUE};
  HANDLE rd = nullptr, wr = nullptr;
  if (!CreatePipe(&rd, &wr, &sa, 0)) return L"";
  SetHandleInformation(rd, HANDLE_FLAG_INHERIT, 0);
  STARTUPINFOW si{};
  si.cb = sizeof si;
  si.dwFlags = STARTF_USESTDHANDLES;
  si.hStdOutput = wr;
  si.hStdError = wr;
  PROCESS_INFORMATION pi{};
  std::wstring cmd = L"\"" + vw + L"\" -latest -prerelease -property productPath";
  std::string out;
  if (CreateProcessW(nullptr, cmd.data(), nullptr, nullptr, TRUE, CREATE_NO_WINDOW, nullptr, nullptr, &si, &pi)) {
    CloseHandle(wr);
    wr = nullptr;
    char buf[512];
    DWORD got = 0;
    while (ReadFile(rd, buf, sizeof buf, &got, nullptr) && got) out.append(buf, got);
    WaitForSingleObject(pi.hProcess, 5000);
    CloseHandle(pi.hProcess);
    CloseHandle(pi.hThread);
  }
  if (wr) CloseHandle(wr);
  CloseHandle(rd);
  out = kgit::Trim(out);
  return out.empty() ? L"" : W(out);
}

static void OpenInVSCode(const std::string& rel) {
  std::wstring exe = FindVSCode();
  if (exe.empty()) {  // 見つからないときは、PATH の code（code.cmd）に任せる
    ShellExecuteW(nullptr, L"open", L"cmd.exe", (L"/c code \"" + FileOf(rel) + L"\"").c_str(), nullptr, SW_HIDE);
    return;
  }
  ShellExecuteW(nullptr, L"open", exe.c_str(), (L"\"" + FileOf(rel) + L"\"").c_str(), nullptr, SW_SHOWNORMAL);
}

static void RevealInExplorer(const std::string& rel) {
  std::wstring f = FileOf(rel);
  while (f.size() > 3 && f.back() == L'\\') f.pop_back();  // フォルダー（末尾が /）の 余分な区切りを除く
  std::wstring arg = L"/select,\"" + f + L"\"";
  ShellExecuteW(nullptr, L"open", L"explorer.exe", arg.c_str(), nullptr, SW_SHOWNORMAL);
}

// ダブルクリック：音声は エディターの中で鳴らす。テキストは VS Code。そのほか（画像・動画など）は 関連づけられたアプリで開く。
// hash が空でなければ コミットの中のファイル（音声はそのコミットの版を鳴らす）
static void OpenChangedFile(const std::string& rel, const std::string& hash) {
  if (rel.empty()) return;
  if (rel.back() == '/') { ShellExecuteW(nullptr, L"open", FileOf(rel).c_str(), nullptr, nullptr, SW_SHOWNORMAL); return; }
  if (KindOf(rel) == Kind::Audio) { ShowPreview(rel, hash, true); return; }
  std::error_code ec;
  if (!std::filesystem::exists(std::filesystem::path(FileOf(rel)), ec)) { SetStatus("いまの作業フォルダーには このファイルが ありません", true); return; }
  if (KindOf(rel) == Kind::Text) OpenInVSCode(rel);
  else ShellExecuteW(nullptr, L"open", FileOf(rel).c_str(), nullptr, nullptr, SW_SHOWNORMAL);
}

static void OpenInVS(const std::string& rel) {
  std::wstring exe = FindDevenv();
  if (exe.empty()) { SetStatus("Visual Studio が見つかりませんでした", true); return; }
  ShellExecuteW(nullptr, L"open", exe.c_str(), (L"/Edit \"" + FileOf(rel) + L"\"").c_str(), nullptr, SW_SHOWNORMAL);
}

// Shift で選んだ複数の変更を、まとめて破棄する（追跡中は HEAD に戻し 新しいファイルは消す）
static void DiscardMany(const std::vector<FileChange>& fs) {
  std::vector<std::string> tracked, fresh;
  for (const auto& x : fs) (x.untracked() ? fresh : tracked).push_back(x.path);
  std::string body = std::to_string(fs.size()) + " 件の変更を捨てます。";
  if (!fresh.empty()) body += "\n新しいファイル " + std::to_string(fresh.size()) + " 件は 消えます。";
  body += "\n捨てた変更は スタッシュ（メニューの「スタッシュ」）に残るので あとから戻せます。";
  Confirm("選んだ変更を破棄", body, "すべて破棄する", [tracked, fresh] {
    // スタッシュに しまうと 作業フォルダーから消える ＝ 破棄と同じ。しかも スタッシュ から戻せる
    std::vector<std::string> a = {"stash", "push", "--include-untracked", "-m", "破棄した変更（KGit の自動バックアップ）", "--"};
    a.insert(a.end(), tracked.begin(), tracked.end());
    a.insert(a.end(), fresh.begin(), fresh.end());
    RunOp("変更を破棄", {a});
  });
}

static void FillChangeMenu(Ctl::MenuFlyout m, const FileChange& f, int row = -1) {
  if (row >= 0 && g_changes.lv.SelectedItems().Size() > 1) {  // 複数を選んだ行の上で 右クリックしたとき
    std::vector<FileChange> sel;
    bool inSel = false;
    for (auto it : g_changes.lv.SelectedItems()) {
      int k = unbox_value<int>(it);
      if (k == row) inSel = true;
      if (k >= 0 && k < (int)G.cIdx.size() && G.cIdx[(size_t)k] >= 0) {
        const auto& x = G.data.status.files[(size_t)G.cIdx[(size_t)k]];
        if (!x.conflicted) sel.push_back(x);
      }
    }
    if (inSel && sel.size() > 1) {
      m.Items().Append(MenuItem(W("選んだ " + std::to_string(sel.size()) + " 件の変更を破棄…"), [sel] { DiscardMany(sel); }, L""));
      return;
    }
  }
  bool untr = f.untracked();
  if (f.conflicted) {
    m.Items().Append(MenuItem(L"手元の版を使う（ours）", [f] { RunOp("手元の版を採用", {{"checkout", "--ours", "--", f.path}, {"add", "--", f.path}}); }, L""));
    m.Items().Append(MenuItem(L"相手の版を使う（theirs）", [f] { RunOp("相手の版を採用", {{"checkout", "--theirs", "--", f.path}, {"add", "--", f.path}}); }, L""));
    m.Items().Append(MenuItem(L"解決済みにする（いまのファイルのまま）", [f] { RunOp("解決済みにする", {{"add", "--", f.path}}); }, L""));
    m.Items().Append(Ctl::MenuFlyoutSeparator());
  }
  m.Items().Append(MenuItem(untr ? L"ファイルを消す…" : L"変更を破棄…", [f] {
    const std::string keep = "\n捨てた変更は スタッシュ（メニューの「スタッシュ」）に残るので あとから戻せます。";
    Cmd bk = {"stash", "push", "--include-untracked", "-m", "破棄した変更（KGit の自動バックアップ）", "--", f.path};
    if (f.untracked()) Confirm("新しいファイルを消す", "「" + f.path + "」を消します。" + keep, "消す", [bk] { RunOp("ファイルを消す", {bk}); });
    else if (f.conflicted) Confirm("変更を破棄", "「" + f.path + "」の変更を捨てて 最後のコミットの状態に戻します。競合中のファイルは 元に戻せません。", "破棄する",
                 [f] { RunOp("変更を破棄", {{"restore", "--source=HEAD", "--staged", "--worktree", "--", f.path}}); });
    else Confirm("変更を破棄", "「" + f.path + "」の変更を捨てて 最後のコミットの状態に戻します。" + keep, "破棄する", [bk] { RunOp("変更を破棄", {bk}); });
  }, L""));
  if (!f.path.empty() && f.path.back() != '/') {
    m.Items().Append(MenuItem(KindOf(f.path) == Kind::Audio ? L"再生する（ダブルクリック）" : L"開く（ダブルクリック）", [f] { OpenChangedFile(f.path, ""); }, L""));
    m.Items().Append(MenuItem(L"VS Code で開く", [f] { OpenInVSCode(f.path); }, L""));
    m.Items().Append(MenuItem(L"Visual Studio で開く", [f] { OpenInVS(f.path); }, L""));
  }
  m.Items().Append(MenuItem(L"エクスプローラーで開く", [f] { RevealInExplorer(f.path); }, L""));
  m.Items().Append(MenuItem(L"パスをコピー", [f] { CopyText(f.path); }, L""));
  if (!untr) m.Items().Append(MenuItem(L"このファイルの履歴を見る", [f] {
    G.editable = false;
    OpenDiff(f.path + "（履歴）", {"log", "-p", "--follow", "-n", "30", "--no-color", "--format=%n%h  %an  %ad  %s", "--date=short", "--", f.path});
  }, L""));
  m.Items().Append(Ctl::MenuFlyoutSeparator());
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
  sub.Icon(Icon(L""));
  auto sitem = [&](const std::string& t, std::function<void()> fn) { sub.Items().Append(MenuItem(W(t), fn)); };
  sitem(isDir ? "このフォルダーを ignore する" : "このファイルを ignore する", [=] { IgnorePattern("/" + clean + (isDir ? "/" : ""), clean, tr); });
  if (!isDir && !ext.empty()) sitem("拡張子 *" + ext + " のファイルを すべて ignore する", [=] { IgnorePattern("*" + ext, "*" + ext, tr); });
  if (!dr.empty()) sitem("フォルダー " + dr + "/ ごと ignore する", [=] { IgnorePattern("/" + dr + "/", dr, tr); });
  if (!isDir) sitem("同じ名前（" + nm + "）を どこでも ignore する", [=] { IgnorePattern(nm, ":(glob)**/" + nm, tr); });
  sub.Items().Append(Ctl::MenuFlyoutSeparator());
  sitem(".gitignore に合うのに追跡中のファイルを 外す…", [] { ApplyIgnoreToTracked(); });
  sitem(".gitignore を開く", [] { OpenGitignore(); });
  m.Items().Append(sub);
  if (tr) m.Items().Append(MenuItem(L"追跡をやめる（ファイルは残す）…", [clean] {
    Confirm("追跡をやめる", "「" + clean + "」を Git の管理から外します。ファイルは手元に残ります。", "追跡をやめる",
            [clean] { RunOp("追跡をやめる", {{"rm", "-r", "--cached", "--", clean}}); });
  }, L""));
}

static bool fs_conflicted(int idx) { return G.data.status.files[(size_t)idx].conflicted; }
static UIElement ChangeRow(int i) {
  int code = G.cIdx[(size_t)i];
  if (code < 0) {  // グループの見出し（競合だけ）
    int n = 0;
    for (size_t k = (size_t)i + 1; k < G.cIdx.size() && G.cIdx[k] >= 0; ++k) ++n;
    static const wchar_t* names[3] = {L"競合を解決する", L"ステージ済み（コミットされる）", L"変更（まだコミットされない）"};
    static const uint8_t tone[3][3] = {{232, 80, 60}, {60, 190, 100}, {229, 170, 40}};
    int gi = -code - 1;
    Ctl::StackPanel h;
    h.Orientation(Ctl::Orientation::Horizontal);
    h.Spacing(8);
    h.Height(26);
    h.VerticalAlignment(VerticalAlignment::Bottom);
    Ctl::Border dot;
    dot.Width(8);
    dot.Height(8);
    dot.CornerRadius(CornerRadiusHelper::FromUniformRadius(4));
    dot.Background(Argb(255, tone[gi][0], tone[gi][1], tone[gi][2]));
    dot.VerticalAlignment(VerticalAlignment::Center);
    h.Children().Append(dot);
    h.Children().Append(TB(names[gi], 12, true, 0.75));
    Ctl::Border cnt;
    cnt.CornerRadius(CornerRadiusHelper::FromUniformRadius(8));
    cnt.Padding(ThicknessHelper::FromLengths(7, 0, 7, 1));
    cnt.Background(Argb(40, 128, 128, 128));
    cnt.Child(TB(std::to_wstring(n), 11, true, 0.8));
    cnt.VerticalAlignment(VerticalAlignment::Center);
    h.Children().Append(cnt);
    h.Margin(ThicknessHelper::FromLengths(4, 0, 0, 2));
    return h;
  }
  const FileChange f = G.data.status.files[(size_t)code];
  Ctl::Grid g;
  g.Height(32);
  g.ColumnSpacing(6);
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromPixels(32)); g.ColumnDefinitions().Append(c); }
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromPixels(22)); g.ColumnDefinitions().Append(c); }
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::FromValueAndType(1, GridUnitType::Star)); g.ColumnDefinitions().Append(c); }
  { Ctl::ColumnDefinition c; c.Width(GridLengthHelper::Auto()); g.ColumnDefinitions().Append(c); }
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
  auto badge = StatusBadge(f);
  Ctl::Grid::SetColumn(badge.as<FrameworkElement>(), 1);
  g.Children().Append(badge);
  // フォルダー（末尾が /）でも、名前が空にならないようにする
  std::string full = f.path;
  while (!full.empty() && full.back() == '/') full.pop_back();
  size_t slash = full.find_last_of('/');
  std::string name = slash == std::string::npos ? full : full.substr(slash + 1);
  if (!f.path.empty() && f.path.back() == '/') name += "/";
  std::string dir = slash == std::string::npos ? "" : full.substr(0, slash + 1);
  // 上の段にファイル名、下の段にフォルダー
  Ctl::StackPanel sp;
  sp.Orientation(Ctl::Orientation::Horizontal);
  sp.Spacing(8);
  sp.VerticalAlignment(VerticalAlignment::Center);
  sp.Children().Append(FileTypeIcon(f.path));
  sp.Children().Append(TB(W(name), 14, true));
  if (!dir.empty()) sp.Children().Append(TB(W(dir), 12, false, 0.55));
  Ctl::Grid::SetColumn(sp, 2);
  g.Children().Append(sp);
  auto ns = G.numstat.find(f.path);
  if (ns != G.numstat.end()) {
    Ctl::StackPanel st;
    st.Orientation(Ctl::Orientation::Horizontal);
    st.Spacing(6);
    st.VerticalAlignment(VerticalAlignment::Center);
    if (ns->second.first > 0) { auto t = TB(L"+" + std::to_wstring(ns->second.first), 12, true); t.Foreground(Argb(255, 60, 190, 100)); st.Children().Append(t); }
    if (ns->second.second > 0) { auto t = TB(L"\u2212" + std::to_wstring(ns->second.second), 12, true); t.Foreground(Argb(255, 230, 80, 70)); st.Children().Append(t); }
    Ctl::Grid::SetColumn(st, 3);
    g.Children().Append(st);
  }

  Ctl::MenuFlyout m;
  m.Opening([f, i](winrt::Windows::Foundation::IInspectable const& sd, auto&&) {  // 選択の状態で 中身が変わるので 毎回作り直す
    auto mm = sd.as<Ctl::MenuFlyout>();
    mm.Items().Clear();
    FillChangeMenu(mm, f, i);
  });
  g.ContextFlyout(m);
  g.Background(Argb(1, 0, 0, 0));  // 透明な所も、押せるようにする
  if (!f.path.empty() && f.path.back() != '/') g.DoubleTapped([path](auto&&, auto&&) { OpenChangedFile(path, ""); });  // 既定は VS Code
  return g;
}

// コミットグラフ（レーンの線と、コミットの丸）
static Media::SolidColorBrush LaneBrush(int c) {
  static const uint32_t pal[8] = {0x4c8bf5, 0x3fb97a, 0xe5a628, 0xe0584f, 0xa078d8, 0x2fb5b0, 0xe67e22, 0xd16ba5};
  uint32_t v = pal[c & 7];
  return Argb(255, (v >> 16) & 255, (v >> 8) & 255, v & 255);
}

static UIElement GraphCell(const kgit::Commit& c, int lanes) {
  const double lw = 14, h = 30;
  Ctl::Canvas cv;
  cv.Width(lanes * lw + 6);
  cv.Height(h);
  for (const auto& sg : c.segs) {
    Shp::Line ln;
    ln.X1(sg.x0 * lw + lw / 2 + 3);
    ln.X2(sg.x1 * lw + lw / 2 + 3);
    ln.Y1(sg.y0 * h / 2);
    ln.Y2(sg.y1 * h / 2);
    ln.Stroke(LaneBrush(sg.color));
    ln.StrokeThickness(2);
    cv.Children().Append(ln);
  }
  Shp::Ellipse e;
  e.Width(9);
  e.Height(9);
  e.Fill(LaneBrush(c.colColor));
  Ctl::Canvas::SetLeft(e, c.col * lw + lw / 2 + 3 - 4.5);
  Ctl::Canvas::SetTop(e, h / 2 - 4.5);
  cv.Children().Append(e);
  return cv;
}

// GitHub Desktop と同じ「Undo」：まだ プッシュ していない 直前のコミットを 取り消して 変更を作業フォルダーに戻し メッセージを コミット欄へ戻す
static Ctl::Grid g_undoBar{nullptr};
static Ctl::TextBlock g_undoText{nullptr};
static void UndoLastCommit() {
  if (G.cur < 0 || G.busy || G.data.commits.empty()) return;
  const kgit::Commit hc = G.data.commits[0];
  std::wstring path = CurW();
  auto msg = std::make_shared<std::string>();
  Bg([=] { *msg = kgit::Trim(kgit::RunGit(path, {"log", "-1", "--format=%B"}).out); },
     [=] {
       std::string subj = *msg, body;
       size_t nl = subj.find(char(10));
       if (nl != std::string::npos) { body = kgit::Trim(subj.substr(nl + 1)); subj = kgit::Trim(subj.substr(0, nl)); }
       Cmd c = hc.parents.empty() ? Cmd{"update-ref", "-d", "HEAD"} : Cmd{"reset", "--soft", "HEAD~1"};
       RunOp("コミットを取り消す", {c}, true, [subj, body] { G.summary.Text(W(subj)); G.body.Text(W(body)); });
     });
}

static void FillCommitMenu(Ctl::MenuFlyout m, const std::string& hash) {
  m.Items().Append(MenuItem(L"ハッシュをコピー", [hash] { CopyText(hash); }, L""));
  m.Items().Append(MenuItem(L"このコミットに切り替える（detached）", [hash] { RunOp("コミットに切り替え", {{"switch", "--detach", hash}}); }, L""));
  m.Items().Append(MenuItem(L"ここから新しいブランチを作る…", [hash] {
    InputDialog(L"新しいブランチ", L"ブランチの名前", L"feature/xxx", L"作る", [hash](std::string n) { RunOp("ブランチを作成", {{"switch", "-c", n, hash}}); });
  }, L""));
  m.Items().Append(MenuItem(L"タグを付ける…", [hash] {
    InputDialog(L"タグを付ける", L"タグの名前", L"v1.0.0", L"付ける", [hash](std::string n) { RunOp("タグを付ける", {{"tag", n, hash}}); });
  }, L""));
  m.Items().Append(Ctl::MenuFlyoutSeparator());
  m.Items().Append(MenuItem(L"チェリーピック（このコミットだけコピー）", [hash] { RunOp("チェリーピック", {{"cherry-pick", hash}}); }, L""));
  m.Items().Append(MenuItem(L"打ち消すコミットを作る（リバート）", [hash] { RunOp("リバート", {{"revert", "--no-edit", hash}}); }, L""));
  Ctl::MenuFlyoutSubItem rs;
  rs.Text(L"ここまで戻す（リセット）");
  rs.Icon(Icon(L""));
  rs.Items().Append(MenuItem(L"soft：コミットだけ取り消す", [hash] { RunOp("リセット（soft）", {{"reset", "--soft", hash}}); }));
  rs.Items().Append(MenuItem(L"mixed：コミットとステージを取り消す", [hash] { RunOp("リセット（mixed）", {{"reset", "--mixed", hash}}); }));
  rs.Items().Append(MenuItem(L"hard：変更も全部捨てる…", [hash] {
    Confirm("リセット（hard）", "作業中の変更も全部捨てて このコミットの状態に戻します。元に戻せません。", "戻す", [hash] { RunOp("リセット（hard）", {{"reset", "--hard", hash}}); });
  }));
  m.Items().Append(rs);
}

// 履歴の各コミットの +/- の行数。一覧を先に出して あとから取り 表示中の行だけ差し替える
static void KickHistStats() {
  if (G.cur < 0 || G.data.commits.empty()) return;
  int gen = G.gen;
  std::wstring path = CurW();
  int n = (int)G.data.commits.size();
  auto res = std::make_shared<GitResult>();
  Bg([=] {
       *res = kgit::RunGit(path, {"log", "--exclude=refs/stash", "--all", "--topo-order", "-n", std::to_string(n), "--shortstat", "--no-color", "--format=%x01%H"});
     },
     [=] {
       if (gen != G.gen) return;
       std::map<std::string, std::pair<int, int>> m;
       std::string cur;
       for (const auto& line : kgit::SplitLines(res->out)) {
         if (!line.empty() && line[0] == '\x01') { cur = line.substr(1); continue; }
         if (cur.empty() || line.find("changed") == std::string::npos) continue;
         auto num = [&](const char* word) {  // 「12 insertions(+)」の 12 を読む
           size_t p = line.find(word);
           if (p == std::string::npos) return 0;
           size_t e = p;
           while (e > 0 && line[e - 1] == ' ') --e;
           size_t b = e;
           while (b > 0 && isdigit((unsigned char)line[b - 1])) --b;
           return atoi(line.substr(b, e - b).c_str());
         };
         m[cur] = {num(" insertion"), num(" deletion")};
       }
       G.hstat = std::move(m);
       for (int i = 0; i < (int)G.hIdx.size(); ++i) {  // 作ってある行だけ 描き直す
         auto it = g_history.lv.ContainerFromIndex(i).try_as<Ctl::ListViewItem>();
         if (!it) continue;
         if (auto host = it.ContentTemplateRoot().try_as<Ctl::ContentControl>()) host.Content(HistoryRow(i));
       }
     });
}

// GitHub のリポジトリなら API で「メール → アイコン」を集める（Gravatar にない人も アイコンが出る）
// 既定のブランチの名前を リモートの HEAD から調べる（main でも master でも develop でも 正しく動かすため）
static void KickDefaultBranch() {
  if (G.cur < 0) return;
  std::string path = CurPath();
  if (g_defBranch.count(path)) return;
  g_defBranch[path] = "";  // 調べ中（二重に走らせない）
  auto name = std::make_shared<std::string>();
  Bg([path, name] {
       auto r = kgit::RunGit(kgit::ToWide(path), {"symbolic-ref", "--short", "refs/remotes/origin/HEAD"});  // 例：origin/main
       if (r.ok()) { std::string v = kgit::Trim(r.out); size_t sl = v.find('/'); if (sl != std::string::npos) *name = v.substr(sl + 1); }
     },
     [path, name] { g_defBranch[path] = *name; if (!name->empty() && path == CurPath()) Refresh(); });
}

static std::map<std::string, std::string> g_avatarOf;
static std::set<std::string> g_avatarDone;
static void KickAvatars() {
  if (G.cur < 0 || !G.set.avatars) return;
  std::string path = CurPath();
  if (g_avatarDone.count(path)) return;
  g_avatarDone.insert(path);
  std::string token = g_ghToken;
  int gen = G.gen;
  auto res = std::make_shared<std::vector<std::pair<std::string, std::string>>>();
  Bg([path, token, res] {
       auto u = kgit::RunGit(kgit::ToWide(path), {"remote", "get-url", "origin"});
       if (!u.ok()) return;
       std::string url = kgit::Trim(u.out);
       size_t h = url.find("github.com");
       if (h == std::string::npos) return;
       std::string rest = url.substr(h + 10);
       while (!rest.empty() && (rest[0] == '/' || rest[0] == ':')) rest.erase(0, 1);
       if (rest.size() > 4 && rest.compare(rest.size() - 4, 4, ".git") == 0) rest.resize(rest.size() - 4);
       while (!rest.empty() && rest.back() == '/') rest.pop_back();
       size_t sl = rest.find('/');
       if (sl == std::string::npos) return;
       gh::CommitAvatars(token, rest.substr(0, sl), rest.substr(sl + 1), *res);
     },
     [gen, res] {
       if (res->empty()) return;
       for (auto& [e, u] : *res) g_avatarOf[Lower(e)] = u;
       if (gen == G.gen) RebuildHistory();
     });
}

static UIElement HistoryRow(int i) {
  const kgit::Commit& c = G.data.commits[(size_t)G.hIdx[(size_t)i]];
  bool graph = G.hFilter.empty();
  int lanes = std::clamp(G.data.maxLanes, 1, 12);
  Ctl::Grid g;
  g.ColumnSpacing(8);
  { Ctl::ColumnDefinition cd; cd.Width(GridLengthHelper::Auto()); g.ColumnDefinitions().Append(cd); }
  { Ctl::ColumnDefinition cd; cd.Width(GridLengthHelper::Auto()); g.ColumnDefinitions().Append(cd); }
  { Ctl::ColumnDefinition cd; cd.Width(GridLengthHelper::FromValueAndType(1, GridUnitType::Star)); g.ColumnDefinitions().Append(cd); }
  { Ctl::ColumnDefinition cd; cd.Width(GridLengthHelper::Auto()); g.ColumnDefinitions().Append(cd); }
  {
    // 作者の頭文字の丸（色は名前から決める）
    unsigned h = 0;
    for (unsigned char ch : c.author) h = h * 31 + ch;
    Ctl::Border av;
    av.Width(24);
    av.Height(24);
    av.CornerRadius(CornerRadiusHelper::FromUniformRadius(12));
    av.Background(LaneBrush((int)(h % 8)));
    std::wstring ini = c.author.empty() ? L"?" : W(c.author).substr(0, 1);
    auto it = TB(ini, 12, true);
    it.Foreground(Argb(255, 255, 255, 255));
    it.HorizontalAlignment(HorizontalAlignment::Center);
    av.Child(it);
    // 写真は、取れたときだけ、頭文字の丸と差し替える（取れなければ、頭文字のまま）
    std::wstring url;
    if (G.set.avatars) {
      auto ga = g_avatarOf.find(Lower(kgit::Trim(c.email)));  // GitHub の API で分かったアイコンを 先に使う
      url = ga != g_avatarOf.end() ? W(ga->second + (ga->second.find('?') == std::string::npos ? "?s=48" : "&s=48")) : AvatarUrl(c.email);
    }
    if (!url.empty()) {
      Media::Imaging::BitmapImage bi;
      bi.DecodePixelWidth(48);
      Media::ImageBrush ib;
      ib.ImageSource(bi);
      ib.Stretch(Media::Stretch::UniformToFill);
      bi.ImageOpened([av, ib, it](auto&&, auto&&) { av.Background(ib); it.Visibility(Visibility::Collapsed); });
      // 画面の木に入っていない BitmapImage は 読み込まれないことがあるので、見えない Image に持たせる
      Ctl::Image hold;
      hold.Width(1);
      hold.Height(1);
      hold.Opacity(0.01);
      hold.Source(bi);
      Ctl::Grid box;
      av.Child(nullptr);  // it は すでに av の中なので 先に外す
      box.Children().Append(it);
      box.Children().Append(hold);
      av.Child(box);
      bi.UriSource(winrt::Windows::Foundation::Uri(url));
    }
    av.VerticalAlignment(VerticalAlignment::Center);
    Ctl::Grid::SetColumn(av, 1);
    g.Children().Append(av);
  }
  if (graph) {
    auto gc = GraphCell(c, lanes);
    {  // 線の上に マウスを置くと「どのブランチの流れか」を出す（開いたときに git で調べる）
      Ctl::ToolTip tt;
      auto body = TB(L"調べています…", 12);
      body.TextWrapping(TextWrapping::Wrap);
      body.TextTrimming(TextTrimming::None);
      body.MaxWidth(360);
      tt.Content(body);
      std::string hash = c.hash;
      std::string marks;
      for (const auto& r : c.refs) marks += (marks.empty() ? "" : "  ") + r.name;
      auto done = std::make_shared<bool>(false);
      tt.Opened([body, hash, marks, done](auto&&, auto&&) {
        if (*done) return;
        *done = true;
        auto txt = std::make_shared<std::string>();
        std::wstring path = CurW();
        Bg([hash, path, txt] {
             auto r = kgit::RunGit(path, {"branch", "-a", "--contains", hash, "--format=%(refname:short)"});
             int n = 0;
             for (auto l : kgit::SplitLines(r.out)) {
               l = kgit::Trim(l);
               if (l.empty() || l.find("HEAD") != std::string::npos) continue;
               if (n++ < 8) *txt += (txt->empty() ? "" : "  ") + l;
             }
             if (n > 8) *txt += " ほか " + std::to_string(n - 8) + " 件";
           },
           [body, hash, marks, txt] {
             std::string t = "コミット " + hash.substr(0, 8);
             if (!marks.empty()) t += std::string(1, 10) + "このコミットの印：" + marks;
             t += std::string(1, 10) + "このコミットを含むブランチ：" + (txt->empty() ? "（なし）" : *txt);
             body.Text(W(t));
           });
      });
      Ctl::ToolTipService::SetToolTip(gc, tt);
    }
    Ctl::Grid::SetColumn(gc.as<FrameworkElement>(), 0);
    g.Children().Append(gc);
  }
  Ctl::StackPanel sp;
  sp.Orientation(Ctl::Orientation::Horizontal);
  sp.Spacing(6);
  sp.VerticalAlignment(VerticalAlignment::Center);
  for (const auto& r : c.refs) {
    Ctl::Border b;
    b.CornerRadius(CornerRadiusHelper::FromUniformRadius(4));
    b.Padding(ThicknessHelper::FromLengths(6, 1, 6, 1));
    b.Background(r.kind == 2 ? Argb(70, 200, 160, 40) : r.kind == 1 ? Argb(60, 90, 140, 255) : Argb(70, 40, 160, 90));
    Ctl::StackPanel inner;
    inner.Orientation(Ctl::Orientation::Horizontal);
    inner.Spacing(4);
    inner.Children().Append(Icon(r.kind == 2 ? L"" : r.kind == 1 ? L"" : L"", 11));
    inner.Children().Append(TB(W((r.head ? "● " : "") + r.name), 12));
    b.Child(inner);
    sp.Children().Append(b);
  }
  sp.Children().Append(TB(W(c.subject), 14));
  Ctl::Grid::SetColumn(sp, 2);
  g.Children().Append(sp);
  Ctl::StackPanel meta;  // 右端：+N −M と 経過時間
  meta.Orientation(Ctl::Orientation::Horizontal);
  meta.Spacing(8);
  meta.VerticalAlignment(VerticalAlignment::Center);
  auto hs = G.hstat.find(c.hash);
  if (hs != G.hstat.end()) {
    if (hs->second.first > 0) { auto t = TB(L"+" + std::to_wstring(hs->second.first), 12, true); t.Foreground(Argb(255, 60, 190, 100)); meta.Children().Append(t); }
    if (hs->second.second > 0) { auto t = TB(L"−" + std::to_wstring(hs->second.second), 12, true); t.Foreground(Argb(255, 230, 80, 70)); meta.Children().Append(t); }
  }
  meta.Children().Append(TB(W(kgit::FormatRelTime(c.time)), 12, false, 0.55));
  Ctl::Grid::SetColumn(meta, 3);
  g.Children().Append(meta);
  std::string hash = c.hash;
  Ctl::MenuFlyout m;
  LazyMenu(m, [hash](Ctl::MenuFlyout mm) { FillCommitMenu(mm, hash); });
  g.ContextFlyout(m);
  g.Background(Argb(1, 0, 0, 0));
  return g;
}

// ---------------------------------------------------------------- 一覧の絞り込み
static void RebuildChanges() {
  const auto& fs = G.data.status.files;
  {  // 見た目に効くものが 前と同じなら 作り直さない（ファイルの監視で 何度も呼ばれるため）
    size_t h = std::hash<std::string>()(G.cFilter + "|" + G.selPath);
    auto mix = [&](size_t v) { h ^= v + 0x9e3779b97f4a7c15ULL + (h << 6) + (h >> 2); };
    mix((size_t)G.gen); mix((size_t)(G.cur + 2)); mix(G.loaded ? 1 : 0);
    for (const auto& f : fs) { mix(std::hash<std::string>()(f.path)); mix((size_t)(unsigned char)f.x * 256 + (unsigned char)f.y); }
    for (const auto& [k, v] : G.numstat) { mix(std::hash<std::string>()(k)); mix((size_t)v.first * 1000003 + (size_t)v.second); }
    static size_t last = 0;
    static bool has = false;
    if (has && last == h) return;
    last = h; has = true;
  }
  G.cIdx.clear();
  // 競合だけ 見出しを付けて先頭に置く（見出しは負の値）。ほかは 1 つの一覧にして ファイル名の順に並べる
  // （チェックの有無で 並べ替えない。チェックが入っているものが コミットされる）
  for (int grp = 0; grp < 2; ++grp) {
    std::vector<int> part;
    for (int i = 0; i < (int)fs.size(); ++i) {
      const auto& f = fs[(size_t)i];
      int g = f.conflicted ? 0 : 1;
      if (g != grp) continue;
      if (G.cFilter.empty() || Lower(f.path).find(G.cFilter) != std::string::npos) part.push_back(i);
    }
    if (part.empty()) continue;
    std::stable_sort(part.begin(), part.end(), [&](int a, int b) { return fs[(size_t)a].path < fs[(size_t)b].path; });
    if (grp == 0) G.cIdx.push_back(-1);
    G.cIdx.insert(G.cIdx.end(), part.begin(), part.end());
  }
  int sel = -1;
  for (int i = 0; i < (int)G.cIdx.size(); ++i) if (G.cIdx[(size_t)i] >= 0 && fs[(size_t)G.cIdx[(size_t)i]].path == G.selPath) { sel = i; break; }
  g_changes.Set((int)G.cIdx.size(), sel);
  g_changeSel = sel;
  bool empty = G.cIdx.empty();
  G.cEmpty.Visibility(empty && (G.loaded || G.cur < 0) ? Visibility::Visible : Visibility::Collapsed);
  if (G.cur < 0) { G.cEmptyTitle.Text(L"リポジトリがありません"); G.cEmptySub.Text(L"上の「リポジトリ」からフォルダーを開くか クローンしてください。フォルダーをここにドロップしても追加できます"); }
  else if (!G.cFilter.empty()) { G.cEmptyTitle.Text(L"一致するファイルがありません"); G.cEmptySub.Text(L"絞り込みの文字を変えてみてください"); }
  else { G.cEmptyTitle.Text(L"変更はありません"); G.cEmptySub.Text(L"作業ツリーはきれいです。ファイルを編集すると ここに出ます"); }
}

static void RebuildHistory() {
  const auto& cs = G.data.commits;
  {  // 前と同じなら 作り直さない（経過時間の表示は 1 分ごとに更新する）
    size_t h = std::hash<std::string>()(G.hFilter + "|" + G.selHash + "|" + (cs.empty() ? "" : cs.front().hash));
    auto mix = [&](size_t v) { h ^= v + 0x9e3779b97f4a7c15ULL + (h << 6) + (h >> 2); };
    mix((size_t)G.gen); mix(cs.size()); mix(G.hstat.size()); mix(g_avatarOf.size()); mix(G.loaded ? 1 : 0); mix((size_t)(time(nullptr) / 60));
    mix(G.data.branches.size());
    for (const auto& c : cs) for (const auto& r : c.refs) mix(std::hash<std::string>()(r.name));
    static size_t last = 0;
    static bool has = false;
    if (has && last == h) return;
    last = h; has = true;
  }
  G.hIdx.clear();
  for (int i = 0; i < (int)cs.size(); ++i) {
    if (!G.hFilter.empty()) {
      const auto& c = cs[(size_t)i];
      std::string hay = Lower(c.subject + " " + c.author + " " + c.hash);
      for (const auto& r : c.refs) hay += " " + Lower(r.name);
      if (hay.find(G.hFilter) == std::string::npos) continue;
    }
    G.hIdx.push_back(i);
  }
  int sel = -1;
  for (int i = 0; i < (int)G.hIdx.size(); ++i) if (cs[(size_t)G.hIdx[(size_t)i]].hash == G.selHash) { sel = i; break; }
  g_history.Set((int)G.hIdx.size(), sel);
  g_histSel = sel;
  G.hEmpty.Visibility(G.hIdx.empty() && G.loaded ? Visibility::Visible : Visibility::Collapsed);
}

// ---------------------------------------------------------------- リポジトリの切り替え
static std::string g_cloningPath;  // クローン中のフォルダー（まだ中身がないので 読み込みや自動同期は しない）
static bool g_startup = false;  // 起動の最初の切り替え。このあと全リポジトリの同期が走るので 開いた時の フェッチ は省く
static void SwitchTo(int i, bool load = true) {
  if (i < 0 || i >= (int)G.set.repos.size()) return;
  G.cur = i;
  G.set.active = i;
  {  // 最近開いたものとして、先頭に置く（3 つまで）
    auto& rc = G.set.recent;
    const std::string p = G.set.repos[(size_t)i].path;
    rc.erase(std::remove(rc.begin(), rc.end(), p), rc.end());
    rc.insert(rc.begin(), p);
    if (rc.size() > 500) rc.resize(500);
  }
  ++G.gen;
  G.loaded = false;
  G.data = RepoData();
  G.diffLines.clear();
  G.lastDiff = nullptr;
  G.selPath.clear();
  G.selHash.clear();
  G.numstat.clear();
  G.hstat.clear();
  G.editable = false;
  LeaveSpecial();
  g_diff.Set(0);
  G.diffTitle.Text(L"");
  G.diffAdd.Text(L"");
  G.diffDel.Text(L"");
  G.dEmpty.Visibility(Visibility::Visible);
  Refresh();
  if (!load) { SaveSettingsAsync(); return; }
  LoadCur(true);
  if (G.set.fetchOnOpen && !g_startup) {
    int gen = G.gen;
    G.dq.TryEnqueue(winrt::Microsoft::UI::Dispatching::DispatcherQueuePriority::Low, [gen] { if (gen == G.gen) BackgroundFetch(); });
  }
  SaveSettingsAsync();
}

static void AddRepo(const std::string& dir) {
  for (size_t i = 0; i < G.set.repos.size(); ++i) if (G.set.repos[i].path == dir) { SwitchTo((int)i); return; }
  G.set.repos.push_back({dir, true});
  SwitchTo((int)G.set.repos.size() - 1);
}

static void StartClone();
static void AutoSyncNow();
static void AddRow(Ctl::Grid g, bool autoH);
static void AddCol(Ctl::Grid g, GridLength w);
// ---------------------------------------------------------------- リポジトリの一覧（GitHub Desktop のように、開いて絞り込む）
static std::string DefaultCloneDir() {
  if (!G.set.cloneDir.empty()) return G.set.cloneDir;
  PWSTR p = nullptr;
  std::wstring d;
  if (SUCCEEDED(SHGetKnownFolderPath(FOLDERID_Documents, 0, nullptr, &p))) d = p;
  CoTaskMemFree(p);
  return kgit::ToUtf8(d + L"\\GitHub");  // 既定は「ドキュメント\GitHub」
}

static void RebuildMenuBar();
// 「GitHub フォルダー」の中の、.git を持つフォルダーを すべてリポジトリとして足す。戻り値は 足した数
static int ImportGitHubFolder(const std::string& root) {
  namespace fs = std::filesystem;
  std::error_code ec;
  std::vector<std::string> found;
  for (fs::directory_iterator it(fs::path(kgit::ToWide(root)), ec), end; !ec && it != end; it.increment(ec)) {
    if (!it->is_directory(ec)) continue;
    if (!fs::exists(it->path() / L".git", ec)) continue;
    found.push_back(kgit::ToUtf8(it->path().wstring()));
  }
  std::sort(found.begin(), found.end());
  int added = 0;
  for (const auto& d : found) {
    bool have = false;
    for (const auto& r : G.set.repos) if (r.path == d) { have = true; break; }
    if (!have) { G.set.repos.push_back({d, true}); ++added; }
  }
  G.set.cloneDir = root;  // ここが 以後のクローン先にもなる
  bool wasEmpty = G.cur < 0;
  SaveSettingsAsync();
  if (added > 0 && wasEmpty) SwitchTo(0);
  else if (added > 0) RebuildMenuBar();
  return added;
}

static void PickGitHubFolder() {
  std::string d = PickFolder();
  if (d.empty()) return;
  int n = ImportGitHubFolder(d);
  Message("GitHub フォルダーを設定しました", n > 0 ? std::to_string(n) + " 件のリポジトリを 一覧に足しました。" : "この中に .git のあるフォルダーは 見つかりませんでした。");
}

// クローン（URL と、置く場所）
static fire_and_forget CloneDialog(std::string prefill = "", bool useToken = false) {
  Ctl::ContentDialog d;
  d.XamlRoot(G.root.XamlRoot());
  d.Title(box_value(L"リモートからクローン"));
  Ctl::StackPanel p;
  p.Spacing(10);
  p.MinWidth(480);
  Ctl::TextBox url;
  url.Header(box_value(L"リポジトリの URL"));
  url.PlaceholderText(L"https://github.com/user/repo.git");
  if (!prefill.empty()) url.Text(H(prefill));
  Ctl::TextBox dir;
  dir.Header(box_value(L"置き場所（この中に リポジトリの名前のフォルダーができます）"));
  dir.Text(H(DefaultCloneDir()));
  Ctl::Button browse;
  browse.Content(IconText(L"", L"参照…"));
  browse.Click([dir](auto&&, auto&&) { std::string f = PickFolder(); if (!f.empty()) dir.Text(H(f)); });
  p.Children().Append(url);
  p.Children().Append(dir);
  p.Children().Append(browse);
  d.Content(p);
  d.PrimaryButtonText(L"クローン");
  d.CloseButtonText(L"キャンセル");
  d.DefaultButton(Ctl::ContentDialogButton::Primary);
  auto r = co_await d.ShowAsync();
  if (r != Ctl::ContentDialogResult::Primary) co_return;
  std::string u = kgit::Trim(kgit::ToUtf8(std::wstring(url.Text())));
  std::string base = kgit::Trim(kgit::ToUtf8(std::wstring(dir.Text())));
  if (u.empty() || base.empty()) { SetStatus("URL と置き場所を入れてください", true); co_return; }
  std::string name = u;
  while (!name.empty() && (name.back() == '/' || name.back() == '\\')) name.pop_back();
  if (name.size() > 4 && name.substr(name.size() - 4) == ".git") name.resize(name.size() - 4);
  size_t sl = name.find_last_of("/\\:");
  if (sl != std::string::npos) name = name.substr(sl + 1);
  std::string target = base + "\\" + name;
  { std::error_code ec; std::filesystem::create_directories(W(base), ec); }  // 置き場所がまだ無ければ作る
  G.set.cloneDir = base;  // 次からの既定にする
  SaveSettingsAsync();
  SetBusyUI(true);
  SetStatus("クローンしています…");
  // 新しいリポジトリへ先に移って 読み込み中の表示にする（終わったら 本当に読み込む）
  int prevCur = G.cur;
  std::string prevPath = CurPath();
  bool added = true;
  int idx = -1;
  for (size_t i = 0; i < G.set.repos.size(); ++i) if (G.set.repos[i].path == target) { idx = (int)i; added = false; break; }
  if (added) { G.set.repos.push_back({target, true}); idx = (int)G.set.repos.size() - 1; }
  g_cloningPath = target;
  SwitchTo(idx, false);
  auto res = std::make_shared<GitResult>();
  std::string token = useToken ? g_ghToken : std::string();
  Bg([=] {
       Cmd c = {"clone", u, target};
       // トークンは、このクローンの間だけ HTTP ヘッダーで渡す（リモートの URL にも、設定にも残さない）
       if (!token.empty()) c = {"-c", "http.extraheader=AUTHORIZATION: basic " + gh::Base64("x-access-token:" + token), "clone", u, target};
       *res = kgit::RunGit(W(base), c);
     },
     [=] {
       SetBusyUI(false);
       g_cloningPath.clear();
       if (res->ok()) { SetStatus("クローンが終わりました"); AddRepo(target); }
       else {
         SetStatus("クローンに失敗しました", true);
         if (added) {  // 足した行を 取り除いて 元のリポジトリへ戻る
           for (size_t k = 0; k < G.set.repos.size(); ++k) if (G.set.repos[k].path == target) { G.set.repos.erase(G.set.repos.begin() + (long)k); break; }
           int back = -1;
           for (size_t k = 0; k < G.set.repos.size(); ++k) if (G.set.repos[k].path == prevPath) { back = (int)k; break; }
           if (back >= 0) SwitchTo(back);
           else if (!G.set.repos.empty() && prevCur >= 0) SwitchTo(0);
           else { G.cur = -1; G.data = RepoData(); ++G.gen; G.loaded = false; Refresh(); SaveSettingsAsync(); }
         }
         Message("クローンに失敗しました", kgit::Trim(res->err.empty() ? res->out : res->err)); }
     });
}

static void NewRepo() {
  std::string d = PickFolder();
  if (d.empty()) return;
  auto res = std::make_shared<GitResult>();
  Bg([=] { *res = kgit::RunGit(W(d), {"init"}); },
     [=] { if (res->ok()) AddRepo(d); else Message("git init に失敗しました", kgit::Trim(res->err)); });
}

static void ShowLog() {
  std::string all;
  for (const auto& l : G.log) all += "$ " + l + "\n\n";
  if (all.empty()) all = "（まだ 実行した git のコマンドはありません）";
  Dialog(L"実行した git のログ", H(all), L"", nullptr);
}

static std::string WebUrl(std::string u) {
  u = kgit::Trim(u);
  if (u.size() > 4 && u.substr(u.size() - 4) == ".git") u.resize(u.size() - 4);
  if (u.rfind("git@", 0) == 0) { size_t c = u.find(':'); if (c != std::string::npos) return "https://" + u.substr(4, c - 4) + "/" + u.substr(c + 1); }
  if (u.rfind("ssh://git@", 0) == 0) return "https://" + u.substr(10);
  return u;
}

static void OpenRemoteOnWeb() {
  if (G.data.remotes.empty()) { SetStatus("リモートが登録されていません", true); return; }
  std::wstring path = CurW();
  std::string remote = RemoteName();
  auto res = std::make_shared<GitResult>();
  Bg([=] { *res = kgit::RunGit(path, {"remote", "get-url", remote}); },
     [=] {
       if (!res->ok()) { SetStatus("リモートの URL を読めませんでした", true); return; }
       ShellExecuteW(nullptr, L"open", W(WebUrl(res->out)).c_str(), nullptr, nullptr, SW_SHOWNORMAL);
     });
}

static void OpenTerminal() {
  std::wstring dir = CurW();
  std::wstring arg = L"-d \"" + dir + L"\"";
  HINSTANCE r = ShellExecuteW(nullptr, L"open", L"wt.exe", arg.c_str(), nullptr, SW_SHOWNORMAL);
  if ((INT_PTR)r <= 32) ShellExecuteW(nullptr, L"open", L"cmd.exe", (L"/K cd /d \"" + dir + L"\"").c_str(), nullptr, SW_SHOWNORMAL);
}

template <class M>
static void FillRepoMenu(M m) {
  std::vector<int> ord;
  for (const auto& p : G.set.recent) for (int k = 0; k < (int)G.set.repos.size(); ++k) if (G.set.repos[(size_t)k].path == p && std::find(ord.begin(), ord.end(), k) == ord.end()) ord.push_back(k);
  for (int k = 0; k < (int)G.set.repos.size(); ++k) if (std::find(ord.begin(), ord.end(), k) == ord.end()) ord.push_back(k);
  for (int i : ord) {
    m.Items().Append(MenuItem(W(kg::BaseName(G.set.repos[(size_t)i].path)), [i] { if (i != G.cur) SwitchTo(i); }, i == G.cur ? L"" : L""));
  }
  if (!G.set.repos.empty()) m.Items().Append(Ctl::MenuFlyoutSeparator());
  m.Items().Append(MenuItem(L"フォルダーを開く…（Ctrl+O）", [] { std::string d = PickFolder(); if (!d.empty()) AddRepo(d); }, L""));
  m.Items().Append(MenuItem(L"リモートからクローン…", [] { StartClone(); }, L""));
  if (G.set.repos.size() > 1) m.Items().Append(MenuItem(L"すべてのリポジトリを同期（フェッチ と プル）", [] { AutoSyncNow(); }, L""));
  m.Items().Append(MenuItem(L"GitHub フォルダーを選んで まとめて追加…", [] { PickGitHubFolder(); }, L""));
  m.Items().Append(MenuItem(L"フォルダーを選んで 新しく作る（git init）…", [] { NewRepo(); }, L""));
  if (G.cur >= 0) {
    m.Items().Append(Ctl::MenuFlyoutSeparator());
    m.Items().Append(MenuItem(L"この一覧から外す（フォルダーは消えません）", [] {
      if (G.cur < 0) return;
      G.set.repos.erase(G.set.repos.begin() + G.cur);
      G.cur = -1;
      SaveSettingsAsync();
      if (!G.set.repos.empty()) SwitchTo(0);
      else { G.data = RepoData(); ++G.gen; G.loaded = false; Refresh(); }
    }, L""));
  }
}
// 一覧から外す（フォルダーは消さない）。開いているものを外したときは、先頭のものに切り替える
static void RemoveRepoAt(int i) {
  if (i < 0 || i >= (int)G.set.repos.size()) return;
  std::string path = G.set.repos[(size_t)i].path;
  G.set.repos.erase(G.set.repos.begin() + i);
  auto& rc = G.set.recent;
  rc.erase(std::remove(rc.begin(), rc.end(), path), rc.end());
  if (i == G.cur) {
    G.cur = -1;
    SaveSettingsAsync();
    if (!G.set.repos.empty()) SwitchTo(0);
    else { G.data = RepoData(); ++G.gen; G.loaded = false; Refresh(); }
    return;
  }
  if (i < G.cur) { --G.cur; G.set.active = G.cur; }
  SaveSettingsAsync();
}

// フォルダーごと、ごみ箱へ移す（元に戻せる）。一覧からも外す
static void TrashRepoAt(int i) {
  if (i < 0 || i >= (int)G.set.repos.size()) return;
  std::string path = G.set.repos[(size_t)i].path;
  Confirm("フォルダーごと ごみ箱へ移す",
          "「" + path + "」を 中のファイルをすべて含めて ごみ箱へ移します。\n\n.git の中の履歴も消えます。まだ プッシュ していないコミットは リモートにないので ごみ箱から戻さないかぎり失われます。",
          "ごみ箱へ移す", [path] {
            auto ok = std::make_shared<bool>(false);
            Bg([=] {
                 std::wstring from = W(path);
                 while (!from.empty() && (from.back() == L'\\' || from.back() == L'/')) from.pop_back();
                 from.push_back(L'\0');  // SHFileOperation は、二重の終端が要る
                 SHFILEOPSTRUCTW op{};
                 op.wFunc = FO_DELETE;
                 op.pFrom = from.c_str();
                 op.fFlags = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI;
                 *ok = SHFileOperationW(&op) == 0 && !op.fAnyOperationsAborted;
               },
               [=] {
                 if (!*ok) { Message("ごみ箱へ移せませんでした", "別のアプリがフォルダーを開いていないか確かめてください。"); return; }
                 for (int k = 0; k < (int)G.set.repos.size(); ++k)
                   if (G.set.repos[(size_t)k].path == path) { RemoveRepoAt(k); break; }
                 SetStatus("ごみ箱へ移しました");
               });
          });
}

static std::string LowerAscii(std::string s) {
  for (auto& c : s) if (c >= 'A' && c <= 'Z') c = (char)(c + 32);
  return s;
}

static std::map<std::string, std::pair<int, int>> g_repoCnt;      // リポジトリごとの {変更ファイル数, プル できる数}（前回数えた値）
static std::map<std::string, Ctl::StackPanel> g_repoBadges;       // いま出ている行の 丸（0 番目が変更数、1 番目が プル 数）
static void ApplyBadges(const Ctl::StackPanel& h, int chg, int pull) {
  auto b0 = h.Children().GetAt(0).as<Ctl::Border>();
  b0.Child().as<Ctl::TextBlock>().Text(std::to_wstring(chg));
  b0.Visibility(chg > 0 ? Visibility::Visible : Visibility::Collapsed);
  auto b1 = h.Children().GetAt(1).as<Ctl::Border>();
  b1.Child().as<Ctl::StackPanel>().Children().GetAt(1).as<Ctl::TextBlock>().Text(std::to_wstring(pull));
  b1.Visibility(pull > 0 ? Visibility::Visible : Visibility::Collapsed);
}
// 一覧を開いたとき すべてのリポジトリの変更ファイル数と プル できる数を 裏で数えて 丸を更新する（プル 数は 前回の フェッチ の結果から）
static void CountRepoChanges() {
  for (const auto& r : G.set.repos) {
    std::string path = r.path;
    auto n = std::make_shared<std::pair<int, int>>(-1, 0);
    Bg([path, n] {
      auto res = kgit::RunGit(kgit::ToWide(path), {"status", "--porcelain", "--untracked-files=normal"});
      if (!res.ok()) return;
      int c = 0;
      for (const auto& l : kgit::SplitLines(res.out)) if (!l.empty()) ++c;
      n->first = c;
      auto pr = kgit::RunGit(kgit::ToWide(path), {"rev-list", "--count", "HEAD..@{u}"});  // 追跡先がなければ 失敗（0 のまま）
      if (pr.ok()) n->second = std::atoi(kgit::Trim(pr.out).c_str());
    }, [path, n] {
      if (n->first < 0) return;
      g_repoCnt[path] = *n;
      auto it = g_repoBadges.find(path);
      if (it == g_repoBadges.end()) return;
      try { ApplyBadges(it->second, n->first, n->second); } catch (...) {}
    });
  }
}

static void ShowRepoPanel() {
  Ctl::Flyout f;
  f.Placement(Ctl::Primitives::FlyoutPlacementMode::BottomEdgeAlignedLeft);
  Ctl::Grid root;
  root.Width(340);
  root.RowSpacing(8);
  AddRow(root, true);
  AddRow(root, false);
  Ctl::Grid top;
  top.ColumnSpacing(8);
  AddCol(top, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  AddCol(top, GridLengthHelper::Auto());
  Ctl::TextBox filter;
  filter.PlaceholderText(L"絞り込み");
  Ctl::Grid::SetColumn(filter, 0);
  top.Children().Append(filter);
  Ctl::DropDownButton add;
  add.Content(box_value(L"追加"));
  {
    Ctl::MenuFlyout am;
    am.Items().Append(MenuItem(L"フォルダーを開く…（Ctrl+O）", [f] { f.Hide(); std::string d = PickFolder(); if (!d.empty()) AddRepo(d); }, L""));
    am.Items().Append(MenuItem(L"リモートからクローン…", [f] { f.Hide(); StartClone(); }, L""));
    am.Items().Append(MenuItem(L"フォルダーを選んで 新しく作る（git init）…", [f] { f.Hide(); NewRepo(); }, L""));
    am.Items().Append(Ctl::MenuFlyoutSeparator());
    am.Items().Append(MenuItem(L"クローンの既定の置き場所を変える…", [f] {
      f.Hide();
      std::string d = PickFolder();
      if (!d.empty()) { G.set.cloneDir = d; SaveSettingsAsync(); SetStatus("クローンの既定の置き場所：" + d); }
    }, L""));
    add.Flyout(am);
  }
  Ctl::Grid::SetColumn(add, 1);
  top.Children().Append(add);
  root.Children().Append(top);
  Ctl::ScrollViewer sv;
  sv.MaxHeight(440);
  sv.VerticalScrollBarVisibility(Ctl::ScrollBarVisibility::Auto);
  Ctl::StackPanel list;
  sv.Content(list);
  Ctl::Grid::SetRow(sv, 1);
  root.Children().Append(sv);

  auto head = [&](const std::string& t) {
    auto h = TB(W(t), 12, true, 0.6);
    h.Margin(ThicknessHelper::FromLengths(8, 10, 0, 2));
    list.Children().Append(h);
  };
  auto row = [f, list](int i) {
    const std::string path = G.set.repos[(size_t)i].path;
    Ctl::Button b;
    b.HorizontalAlignment(HorizontalAlignment::Stretch);
    b.HorizontalContentAlignment(HorizontalAlignment::Left);
    b.BorderThickness(ThicknessHelper::FromUniformLength(0));
    b.Padding(ThicknessHelper::FromLengths(10, 7, 10, 7));
    b.Background(Argb(i == G.cur ? 46 : 0, 128, 128, 128));
    Ctl::Grid sp;
    sp.ColumnSpacing(10);
    AddCol(sp, GridLengthHelper::Auto());
    AddCol(sp, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
    AddCol(sp, GridLengthHelper::Auto());
    auto ic = Icon(L"", 14);
    ic.VerticalAlignment(VerticalAlignment::Center);
    Ctl::Grid::SetColumn(ic, 0);
    sp.Children().Append(ic);
    auto nm = TB(W(kg::BaseName(path)), 14, i == G.cur);
    Ctl::Grid::SetColumn(nm, 1);
    sp.Children().Append(nm);
    // 右端に 2 つの丸：黄色＝ローカルで変更のあるファイル数、青＝プル できる数（数えるのは あとから）
    Ctl::StackPanel badges;
    badges.Orientation(Ctl::Orientation::Horizontal);
    badges.Spacing(6);
    badges.VerticalAlignment(VerticalAlignment::Center);
    {
      Ctl::Border chg;
      chg.MinWidth(22);
      chg.Height(22);
      chg.CornerRadius(CornerRadiusHelper::FromUniformRadius(11));
      chg.Padding(ThicknessHelper::FromLengths(6, 0, 6, 0));
      chg.Background(Argb(255, 229, 170, 40));
      auto bt = TB(L"", 12, true);
      bt.Foreground(Argb(255, 30, 30, 30));
      bt.HorizontalAlignment(HorizontalAlignment::Center);
      chg.Child(bt);
      chg.Visibility(Visibility::Collapsed);
      Ctl::ToolTipService::SetToolTip(chg, box_value(L"ローカルで変更のあるファイルの数"));
      badges.Children().Append(chg);
      Ctl::Border pl;
      pl.MinWidth(22);
      pl.Height(22);
      pl.CornerRadius(CornerRadiusHelper::FromUniformRadius(11));
      pl.Padding(ThicknessHelper::FromLengths(6, 0, 7, 0));
      pl.Background(Argb(255, 76, 139, 245));
      Ctl::StackPanel inner;
      inner.Orientation(Ctl::Orientation::Horizontal);
      inner.Spacing(3);
      inner.VerticalAlignment(VerticalAlignment::Center);
      auto dl = Icon(L"", 10);  // 下向きの矢印（プル）
      dl.Foreground(Argb(255, 255, 255, 255));
      inner.Children().Append(dl);
      auto pt = TB(L"", 12, true);
      pt.Foreground(Argb(255, 255, 255, 255));
      inner.Children().Append(pt);
      pl.Child(inner);
      pl.Visibility(Visibility::Collapsed);
      Ctl::ToolTipService::SetToolTip(pl, box_value(L"プル できる新しいコミットの数（前回の フェッチ の結果）"));
      badges.Children().Append(pl);
    }
    Ctl::Grid::SetColumn(badges, 2);
    sp.Children().Append(badges);
    g_repoBadges[path] = badges;
    {
      auto it = g_repoCnt.find(path);
      if (it != g_repoCnt.end()) ApplyBadges(badges, it->second.first, it->second.second);
    }
    b.Content(sp);
    Ctl::ToolTipService::SetToolTip(b, box_value(H(path)));
    b.Click([f, path](auto&&, auto&&) {
      f.Hide();
      for (int k = 0; k < (int)G.set.repos.size(); ++k)
        if (G.set.repos[(size_t)k].path == path) { if (k != G.cur) SwitchTo(k); break; }
    });
    Ctl::MenuFlyout m;
    m.Items().Append(MenuItem(L"この一覧から外す（フォルダーは消えません）", [f, path] {
      f.Hide();
      for (int k = 0; k < (int)G.set.repos.size(); ++k) if (G.set.repos[(size_t)k].path == path) { RemoveRepoAt(k); break; }
    }, L""));
    m.Items().Append(MenuItem(L"エクスプローラーで開く", [path] { ShellExecuteW(nullptr, L"open", W(path).c_str(), nullptr, nullptr, SW_SHOWNORMAL); }, L""));
    m.Items().Append(MenuItem(L"パスをコピー", [path] { CopyText(path); }, L""));
    m.Items().Append(Ctl::MenuFlyoutSeparator());
    m.Items().Append(MenuItem(L"フォルダーごと ごみ箱へ移す…", [f, path] {
      f.Hide();
      for (int k = 0; k < (int)G.set.repos.size(); ++k) if (G.set.repos[(size_t)k].path == path) { TrashRepoAt(k); break; }
    }, L""));
    b.ContextFlyout(m);
    return b;
  };
  auto build = [=](std::string q) {
    list.Children().Clear();
    g_repoBadges.clear();
    q = LowerAscii(q);
    auto match = [&](int i) { return q.empty() || LowerAscii(kg::BaseName(G.set.repos[(size_t)i].path)).find(q) != std::string::npos; };
    auto idxOf = [&](const std::string& p) { for (int k = 0; k < (int)G.set.repos.size(); ++k) if (G.set.repos[(size_t)k].path == p) return k; return -1; };
    bool any = false;
    // 最後に見た順に並べる。まだ開いていないものは、そのあとに名前順で並べる
    std::vector<int> order;
    std::vector<bool> used(G.set.repos.size(), false);
    for (const auto& p : G.set.recent) { int k = idxOf(p); if (k >= 0 && !used[(size_t)k]) { used[(size_t)k] = true; order.push_back(k); } }
    std::vector<int> rest;
    for (int k = 0; k < (int)G.set.repos.size(); ++k) if (!used[(size_t)k]) rest.push_back(k);
    std::sort(rest.begin(), rest.end(), [](int a, int b) { return LowerAscii(kg::BaseName(G.set.repos[(size_t)a].path)) < LowerAscii(kg::BaseName(G.set.repos[(size_t)b].path)); });
    order.insert(order.end(), rest.begin(), rest.end());
    for (int k : order) if (match(k)) { list.Children().Append(row(k)); any = true; }
    if (!any) list.Children().Append(TB(L"見つかりません", 13, false, 0.55));
  };
  build("");
  CountRepoChanges();
  f.Closed([](auto&&, auto&&) { g_repoBadges.clear(); });
  filter.TextChanged([build, filter](auto&&, auto&&) { build(kgit::ToUtf8(std::wstring(filter.Text()))); });
  f.Opened([filter](auto&&, auto&&) { filter.Focus(FocusState::Programmatic); });
  f.Content(root);
  Ctl::Primitives::FlyoutShowOptions o;
  o.Placement(Ctl::Primitives::FlyoutPlacementMode::BottomEdgeAlignedLeft);
  f.ShowAt(G.repoBtn, o);
}


// ブランチのメニューは、開くときに作る（ブランチが多くても、読み込みを遅くしない）
template <class M>
static void FillBranchMenu(M m) {
  // GitHub Desktop と同じ並び：既定のブランチを先頭に、あとは更新が新しい順。
  // 同じ名前のローカルがあるリモート（origin/xxx）は、重複するので出さない
  {
    std::set<std::string> locals;
    for (const auto& b : G.data.branches)
      if (b.kind == 0) locals.insert(b.name);
    auto isDefault = [&](const kgit::BranchInfo& b) {
      for (const char* cand : {"main", "master"}) {
        if (locals.count(cand)) return b.kind == 0 && b.name == cand;
        if (b.kind == 1 && b.name == std::string("origin/") + cand) return true;
      }
      return false;
    };
    std::vector<const kgit::BranchInfo*> def, rest;
    for (const auto& b : G.data.branches) {
      if (b.kind == 2) continue;
      if (b.kind == 1) {
        size_t sl = b.name.find('/');
        if (sl != std::string::npos && locals.count(b.name.substr(sl + 1))) continue;
      }
      (isDefault(b) ? def : rest).push_back(&b);
    }
    std::stable_sort(rest.begin(), rest.end(), [](auto* a, auto* b) { return a->time > b->time; });
    auto add = [&](const kgit::BranchInfo& b) {
      Ctl::ToggleMenuFlyoutItem mi;
      mi.Text(H(b.name));
      mi.IsChecked(b.kind == 0 && b.head);
      if (b.time > 0) mi.KeyboardAcceleratorTextOverride(H(kgit::FormatRelTime(b.time)));
      std::string name = b.name;
      int kind = b.kind;
      mi.Click([name, kind](auto&&, auto&&) { RunOp("ブランチを切り替え", {kind == 1 ? Cmd{"switch", "--track", name} : Cmd{"switch", name}}); });
      m.Items().Append(mi);
    };
    auto head = [&](const wchar_t* t) {
      Ctl::MenuFlyoutItem h;
      h.Text(t);
      h.IsEnabled(false);
      m.Items().Append(h);
    };
    if (!def.empty()) { head(L"既定のブランチ"); for (auto* b : def) add(*b); }
    if (!rest.empty()) { head(L"ほかのブランチ（更新が新しい順）"); for (auto* b : rest) add(*b); }
  }
  m.Items().Append(Ctl::MenuFlyoutSeparator());
  m.Items().Append(MenuItem(L"新しいブランチ…", [] {
    InputDialog(L"新しいブランチ", L"ブランチの名前", L"feature/xxx", L"作って切り替える", [](std::string n) { RunOp("ブランチを作成", {{"switch", "-c", n}}); });
  }, L""));
  Ctl::MenuFlyoutSubItem merge, del;
  merge.Text(L"今のブランチに マージする");
  merge.Icon(Icon(L""));
  del.Text(L"ブランチを削除");
  del.Icon(Icon(L""));
  for (const auto& b : G.data.branches) {
    if (b.kind != 0 || b.head) continue;
    std::string name = b.name;
    merge.Items().Append(MenuItem(W(name), [name] {
      Confirm("マージ", "「" + name + "」を いまのブランチに取り込みます。", "マージする", [name] { RunOp("マージ", {{"merge", "--no-edit", name}}); });
    }));
    del.Items().Append(MenuItem(W(name), [name] {
      Confirm("ブランチを削除", "手元のブランチ「" + name + "」を消します。マージしていない変更があるときは 消せません。", "消す",
              [name] { RunOp("ブランチを削除", {{"branch", "-d", name}}); });
    }));
  }
  if (merge.Items().Size() > 0) { m.Items().Append(merge); m.Items().Append(del); }
  // main（なければ master）以外のブランチにいるときは、main の最新を取り込む近道を出す
  {
    std::string cur, def;
    for (const auto& b : G.data.branches)
      if (b.kind == 0 && b.head) cur = b.name;
    for (const char* cand : {"main", "master"}) {
      for (const auto& b : G.data.branches)
        if (b.kind == 1 && b.name == std::string("origin/") + cand) { def = cand; break; }
      if (!def.empty()) break;
    }
    if (!def.empty() && !cur.empty() && cur != def) {
      m.Items().Append(Ctl::MenuFlyoutSeparator());
      std::string up = "origin/" + def;
      m.Items().Append(MenuItem(W(def + " の最新を このブランチに取り込む（マージ）"), [def, up, cur] {
        Confirm(def + " を取り込む", "origin から " + def + " を取得して 「" + cur + "」にマージします。", "取り込む",
                [def, up] { RunOp(def + " を取り込み", {{"fetch", "origin", def}, {"merge", "--no-edit", up}}); });
      }, L""));
      m.Items().Append(MenuItem(W(def + " の最新の上に このブランチを載せ替える（リベース）"), [def, up, cur] {
        Confirm("リベース", "origin から " + def + " を取得して 「" + cur + "」の変更を その上に載せ替えます。コミットの履歴が書き換わります。", "リベースする",
                [def, up] { RunOp(def + " にリベース", {{"fetch", "origin", def}, {"rebase", up}}); });
      }, L""));
    }
  }
  m.Items().Append(MenuItem(L"タグを付ける…", [] {
    InputDialog(L"タグを付ける", L"タグの名前", L"v1.0.0", L"付ける", [](std::string n) { RunOp("タグを付ける", {{"tag", n}}); });
  }, L""));
}
static void BuildBranchMenu() {
  Ctl::MenuFlyout m;
  FillBranchMenu(m);
  m.Placement(Ctl::Primitives::FlyoutPlacementMode::BottomEdgeAlignedLeft);  // 下に開く
  G.branchBtn.Flyout(m);
}

// 文字コード・改行をそろえる（まず数えて、確認してから書き換える）
static fire_and_forget EncodingDialog() {
  if (G.cur < 0) co_return;
  Ctl::ContentDialog d;
  d.XamlRoot(G.root.XamlRoot());
  d.Title(box_value(L"文字コード・改行をそろえる"));
  Ctl::StackPanel p;
  p.Spacing(12);
  p.MinWidth(480);
  p.Children().Append(TB(L"このリポジトリのテキストファイルを まとめて変換します。Shift_JIS・UTF-16 は 自動で見分けて UTF-8 にします。実行する前に 変わるファイル数を確認できます。", 13, false, 0.8));
  Ctl::TextBlock note = p.Children().GetAt(0).as<Ctl::TextBlock>();
  note.TextWrapping(TextWrapping::Wrap);
  note.TextTrimming(TextTrimming::None);
  Ctl::ComboBox enc;
  enc.Header(box_value(L"文字コード"));
  enc.Items().Append(box_value(L"UTF-8（BOM なし）"));
  enc.Items().Append(box_value(L"UTF-8（BOM あり。日本語などを含むファイルだけ）"));
  enc.SelectedIndex(0);
  Ctl::ComboBox eol;
  eol.Header(box_value(L"改行"));
  eol.Items().Append(box_value(L"CRLF（Windows）"));
  eol.Items().Append(box_value(L"LF"));
  eol.Items().Append(box_value(L"変えない"));
  eol.SelectedIndex(0);
  Ctl::TextBox exts;
  exts.Header(box_value(L"対象の拡張子（空白で区切る）"));
  exts.AcceptsReturn(true);
  exts.TextWrapping(TextWrapping::Wrap);
  exts.MaxHeight(110);
  std::wstring ex;
  for (const auto& e : kg::DefaultTextExts()) ex += W(e) + L" ";
  exts.Text(ex);
  Ctl::CheckBox ec, ga;
  ec.Content(box_value(L".editorconfig を作る（すでにあれば触りません）"));
  ec.IsChecked(true);
  ga.Content(box_value(L".gitattributes も作る（改行の自動変換 text=auto）"));
  p.Children().Append(enc);
  p.Children().Append(eol);
  p.Children().Append(exts);
  p.Children().Append(ec);
  p.Children().Append(ga);
  Ctl::ScrollViewer sv;
  sv.MaxHeight(560);
  sv.Content(p);
  d.Content(sv);
  d.PrimaryButtonText(L"変わるファイルを調べる");
  d.CloseButtonText(L"キャンセル");
  d.DefaultButton(Ctl::ContentDialogButton::Primary);
  auto r = co_await d.ShowAsync();
  if (r != Ctl::ContentDialogResult::Primary) co_return;

  auto opt = std::make_shared<kg::EncOptions>();
  opt->target = enc.SelectedIndex();
  opt->eol = eol.SelectedIndex();
  opt->editorconfig = ec.IsChecked().Value();
  opt->gitattributes = ga.IsChecked().Value();
  std::stringstream ss(kgit::ToUtf8(std::wstring(exts.Text())));
  for (std::string e; ss >> e;) { while (!e.empty() && (e[0] == '.' || e[0] == '*')) e.erase(0, 1); if (!e.empty()) opt->exts.push_back(Lower(e)); }
  std::wstring path = CurW();
  int gen = G.gen;
  SetBusyUI(true);
  SetStatus("ファイルを調べています…");
  auto rep = std::make_shared<kg::EncReport>();
  auto files = std::make_shared<std::vector<std::string>>();
  Bg([=] {
       auto ls = kgit::RunGit(path, {"ls-files", "-z", "-c", "-o", "--exclude-standard"});
       *files = SplitNul(ls.out);
       *rep = kg::ConvertFiles(path, *files, *opt, false);
     },
     [=] {
       SetBusyUI(false);
       SetStatus("");
       if (gen != G.gen) return;
       std::string t = std::to_string(rep->scanned) + " 個のファイルを調べました。\n";
       if (rep->changed == 0) {
         t += "変わるファイルはありません。";
         if (opt->editorconfig || opt->gitattributes) t += "\n（.editorconfig などの作成だけ 続けて実行できます）";
       } else {
         t += std::to_string(rep->changed) + " 個が変わります。\n";
         if (rep->fromSjis) t += "  Shift_JIS から変換: " + std::to_string(rep->fromSjis) + "\n";
         if (rep->fromUtf16) t += "  UTF-16 から変換: " + std::to_string(rep->fromUtf16) + "\n";
         if (rep->bomAdded) t += "  BOM を付ける: " + std::to_string(rep->bomAdded) + "\n";
         if (rep->bomRemoved) t += "  BOM を外す: " + std::to_string(rep->bomRemoved) + "\n";
         if (rep->eolChanged) t += "  改行だけが変わる: " + std::to_string(rep->eolChanged) + "\n";
         t += "\n例:\n";
         for (const auto& s : rep->samples) t += "  " + s + "\n";
       }
       if (rep->skippedUnknown) t += "\n文字コードを判定できず 飛ばしたファイル: " + std::to_string(rep->skippedUnknown);
       if (rep->skippedDeclared) t += "\n文字コードの宣言（encoding= や charset=）があるため 飛ばしたファイル: " + std::to_string(rep->skippedDeclared);
       if (rep->skippedBinary) t += "\nバイナリとして飛ばしたファイル: " + std::to_string(rep->skippedBinary);
       t += "\n\n書き換えたあとも git の変更として見えます。元に戻すときは 変更を破棄できます。";
       Confirm("変換する前の確認", t, "変換する", [=] {
         SetBusyUI(true);
         SetStatus("変換しています…");
         auto done = std::make_shared<kg::EncReport>();
         Bg([=] { *done = kg::ConvertFiles(path, *files, *opt, true); },
            [=] {
              SetBusyUI(false);
              std::string m = std::to_string(done->changed) + " 個のファイルを変換しました。" + (done->failed ? "（書けなかったファイル: " + std::to_string(done->failed) + "）" : "");
              SetStatus(m);
              if (!done->editorconfigNote.empty()) Message("文字コード・改行", m + "\n\n" + done->editorconfigNote);
              if (gen == G.gen) LoadCur(true);
            });
       });
     });
}

// 「スタッシュ」メニュー
template <class M>
static void FillStashMenu(M m) {
  bool has = G.cur >= 0 && G.loaded;
  if (!has) { m.Items().Append(MenuItem(L"（リポジトリを開くと使えます）", [] {}, L"")); return; }
  m.Items().Append(MenuItem(L"変更をスタッシュにしまう…", [] {
    InputDialog(L"スタッシュにしまう", L"メモ（省略できます）", L"作業の途中", L"しまう", [](std::string n) { RunOp("スタッシュ", {{"stash", "push", "-u", "-m", n}}); });
  }, L""));
  if (has && !G.data.stashes.empty()) {
    Ctl::MenuFlyoutSubItem st;
    st.Text(Tr(L"しまった変更（スタッシュ）"));
    st.Icon(Icon(L""));
    for (const auto& s : G.data.stashes) {
      Ctl::MenuFlyoutSubItem one;
      one.Text(W(s.subject.empty() ? s.ref : s.subject));
      std::string ref = s.ref;
      one.Items().Append(MenuItem(L"適用（一覧には残す）", [ref] { RunOp("スタッシュを適用", {{"stash", "apply", ref}}); }));
      one.Items().Append(MenuItem(L"ポップ（戻して 一覧から消す）", [ref] { RunOp("スタッシュをポップ", {{"stash", "pop", ref}}); }));
      one.Items().Append(MenuItem(L"捨てる…", [ref] { Confirm("スタッシュを捨てる", "しまった変更を 捨てます。元に戻せません。", "捨てる", [ref] { RunOp("スタッシュを捨てる", {{"stash", "drop", ref}}); }); }));
      st.Items().Append(one);
    }
    m.Items().Append(st);
  }
  if (G.data.stashes.empty()) { auto e = MenuItem(L"（しまった変更は ありません）", [] {}, L""); e.IsEnabled(false); m.Items().Append(e); }
}

// 「…」メニュー
template <class M>
static void FillMoreMenu(M m) {
  bool has = G.cur >= 0 && G.loaded;
  m.Items().Append(MenuItem(L"更新して読み直す（F5）", [] { LoadCur(true); }, L""));
  m.Items().Append(Ctl::MenuFlyoutSeparator());
  m.Items().Append(MenuItem(L"実行した git のログ", [] { ShowLog(); }, L""));
}
static void BuildMoreMenu() {
  Ctl::MenuFlyout m;
  FillMoreMenu(m);
  m.Placement(Ctl::Primitives::FlyoutPlacementMode::BottomEdgeAlignedLeft);  // 下に開く
  G.moreBtn.Flyout(m);
}

// 競合・マージ中の帯
static void UpdateBanner() {
  const auto& st = G.data.status;
  std::string op = st.rebasing ? "rebase" : st.merging ? "merge" : st.picking ? "cherry-pick" : st.reverting ? "revert" : "";
  int n = st.ConflictCount();
  bool show = G.loaded && (!op.empty() || n > 0);
  G.banner.IsOpen(show);
  if (!show) return;
  std::string name = op == "rebase" ? "リベース中" : op == "merge" ? "マージ中" : op == "cherry-pick" ? "チェリーピック中" : op == "revert" ? "リバート中" : "競合があります";
  G.banner.Title(H(name));
  G.banner.Message(H(n > 0 ? std::to_string(n) + " 件の競合があります。ファイルを右クリックして 解決してください" : "競合は解決済みです。続行してください"));
  Ctl::StackPanel sp;
  sp.Orientation(Ctl::Orientation::Horizontal);
  sp.Spacing(8);
  if (!op.empty()) {
    Ctl::Button cont, abort;
    cont.Content(IconText(L"", L"続行"));
    abort.Content(IconText(L"", L"中止"));
    cont.IsEnabled(n == 0);
    cont.Click([op](auto&&, auto&&) { RunOp("続行", {op == "merge" ? Cmd{"commit", "--no-edit"} : Cmd{op, "--continue"}}); });
    abort.Click([op](auto&&, auto&&) { Confirm("中止", "いまの操作を中止して 始める前の状態に戻します。", "中止する", [op] { RunOp("中止", {{op, "--abort"}}); }); });
    sp.Children().Append(cont);
    sp.Children().Append(abort);
  }
  G.banner.ActionButton(nullptr);
  G.banner.Content(sp);
}

static void UpdateToolbar() {
  bool has = G.cur >= 0 && G.loaded;
  const auto& st = G.data.status;
  G.repoBtn.Content(TwoLine(L"\uE8F1", L"リポジトリ", G.cur >= 0 ? W(kg::BaseName(CurPath())) : L"選んでください"));
  G.branchBtn.Content(TwoLine(L"\uE81E", L"ブランチ", has ? W(st.detached ? "(detached)" : st.branch) : L"—"));
  if (G.commitText) G.commitText.Text(has && !st.detached ? W(st.branch) + L" にコミット" : L"コミット");
  G.branchBtn.IsEnabled(has);
  std::string big = "フェッチ", sub = "リモートを確認します";
  const wchar_t* glyph = L"";  // 同期
  std::string remote = RemoteName();
  int mode = 0;
  if (has) {
    bool published = !st.upstream.empty() && !st.gone;
    if (!published && !G.data.remotes.empty() && !st.detached && !st.noCommits) { mode = 2; glyph = L""; big = "ブランチを公開（プッシュ）"; sub = "このブランチは まだ " + remote + " にありません"; }
    else if (st.behind > 0) { mode = 1; glyph = L""; big = "プル  ↓" + std::to_string(st.behind); sub = st.ahead > 0 ? "手元にも まだ送っていない ↑" + std::to_string(st.ahead) + " 件があります" : remote + " に新しい変更があります"; }
    else if (st.ahead > 0) { mode = 2; glyph = L""; big = "プッシュ  ↑" + std::to_string(st.ahead); sub = "まだ送っていないコミットがあります"; }
    else { big = "フェッチ " + remote; sub = G.lastFetch ? "最終 フェッチ：" + kgit::FormatRelTime(G.lastFetch) : std::string("まだ フェッチ していません"); }
  }
  G.syncMode = mode;
  G.syncIcon.Glyph(glyph);
  G.syncMain.Text(H(big));
  G.syncSub.Text(H(sub));
  G.syncBtn.IsEnabled(has && !G.data.remotes.empty());
  {  // main 以外のブランチにいるときだけ「main から取り込む」を出す
    std::string tg = DefaultBranchName();
    bool other = has && !st.detached && !st.branch.empty() && st.branch != tg && !G.data.remotes.empty() && !st.noCommits;
    G.mainBtn.Visibility(other ? Visibility::Visible : Visibility::Collapsed);
    G.mainBtn.IsEnabled(other && !st.InTrouble());
    G.toMainBtn.Visibility(other ? Visibility::Visible : Visibility::Collapsed);
    G.toMainBtn.IsEnabled(other && !st.InTrouble());
    if (other) { G.mainBtnMain.Text(H(tg + " から取り込む")); G.toMainMain.Text(H(tg + " にマージ")); G.mainBtnSub.Text(H(tg + " → " + st.branch)); G.toMainSub.Text(H(st.branch + " → " + tg)); }
  }
  G.moreBtn.IsEnabled(G.cur >= 0);
}

// ---------------------------------------------------------------- メニューバー（GitHub Desktop と同じ並び）
static bool g_wipeRequested = false;
// ユーザー データ（設定・サインイン・通知）を すべて消して 起動し直す。初回起動の流れを 試せる
static void WipeUserData() {
  std::error_code ec;
  std::filesystem::path dir(kg::DataDir());
  for (std::filesystem::directory_iterator it(dir, ec), end; !ec && it != end; it.increment(ec)) std::filesystem::remove_all(it->path(), ec);
  if (kg::IsStartupRegistered()) kg::SetStartupRegistered(false);
  wchar_t exe[MAX_PATH] = {};
  GetModuleFileNameW(nullptr, exe, MAX_PATH);
  STARTUPINFOW si{sizeof si};
  PROCESS_INFORMATION pi{};
  std::wstring cmd = L"" + std::wstring(1, L'"') + exe + std::wstring(1, L'"');
  if (CreateProcessW(nullptr, cmd.data(), nullptr, nullptr, FALSE, 0, nullptr, nullptr, &si, &pi)) { CloseHandle(pi.hThread); CloseHandle(pi.hProcess); }
  TerminateProcess(GetCurrentProcess(), 0);  // 終了時の設定の保存を 通さない（消したデータが 書き戻される）
}

static fire_and_forget ShowSettings();
static fire_and_forget ShowRepoSettings();
static void RebuildMenuBar();
static Ctl::TextBox SearchBox(const wchar_t* hint);
// ---------------------------------------------------------------- GitHub にサインイン（OAuth の Device Flow）
static void SignIn();
// フォルダーを選ぶダイアログ（パス欄と「…」。フォルダーが実在するときだけ OK が押せる）
static fire_and_forget FolderDialog(std::wstring title, std::wstring text, std::string initial, std::wstring ok, std::function<void(std::string)> yes, std::function<void()> closed) {
  Ctl::ContentDialog d;
  d.XamlRoot(G.root.XamlRoot());
  d.Title(box_value(winrt::hstring(title)));
  Ctl::StackPanel p;
  p.Spacing(12);
  p.MinWidth(480);
  auto t = TB(text, 13, false, 0.85);
  t.TextWrapping(TextWrapping::Wrap);
  t.TextTrimming(TextTrimming::None);
  p.Children().Append(t);
  Ctl::Grid row;
  row.ColumnSpacing(8);
  AddCol(row, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  AddCol(row, GridLengthHelper::Auto());
  Ctl::TextBox path;
  path.Text(W(initial));
  Ctl::Grid::SetColumn(path, 0);
  row.Children().Append(path);
  Ctl::Button br;
  br.Content(box_value(L"…"));
  br.MinWidth(44);
  Ctl::Grid::SetColumn(br, 1);
  row.Children().Append(br);
  p.Children().Append(row);
  auto note = TB(L"", 12, false, 0.7);
  p.Children().Append(note);
  d.Content(p);
  d.PrimaryButtonText(winrt::hstring(ok));
  d.CloseButtonText(L"キャンセル");
  d.DefaultButton(Ctl::ContentDialogButton::Primary);
  auto check = [path, note, d] {
    std::error_code ec;
    std::string v = kgit::Trim(kgit::ToUtf8(std::wstring(path.Text())));
    bool okDir = !v.empty() && std::filesystem::is_directory(std::filesystem::path(kgit::ToWide(v)), ec);
    d.IsPrimaryButtonEnabled(okDir);
    note.Text(okDir ? L"" : L"このフォルダーは見つかりません");
  };
  path.TextChanged([check](auto&&, auto&&) { check(); });
  br.Click([path](auto&&, auto&&) { std::string f = PickFolder(); if (!f.empty()) path.Text(W(f)); });
  check();
  auto r = co_await d.ShowAsync();
  if (r == Ctl::ContentDialogResult::Primary) yes(kgit::Trim(kgit::ToUtf8(std::wstring(path.Text()))));
  if (closed) closed();
}

static fire_and_forget ShowDeviceDialog(std::shared_ptr<gh::DeviceCode> dc, std::string clientId) {
  Ctl::ContentDialog d;
  d.XamlRoot(G.root.XamlRoot());
  d.Title(box_value(L"GitHub にサインイン"));
  Ctl::StackPanel p;
  p.Spacing(12);
  p.MinWidth(460);
  auto msg = TB(L"ブラウザーで GitHub の画面が開きます。下の手順のとおりに進めてください。承認されると このダイアログは自動で閉じます。", 13, false, 0.85);
  msg.TextWrapping(TextWrapping::Wrap);
  msg.TextTrimming(TextTrimming::None);
  p.Children().Append(msg);
  Ctl::StackPanel codeBox;
  codeBox.Orientation(Ctl::Orientation::Horizontal);
  codeBox.HorizontalAlignment(HorizontalAlignment::Center);
  codeBox.Spacing(12);
  codeBox.Children().Append(TB(L"入力するコード", 12, false, 0.6));
  auto code = TB(W(dc->userCode), 30, true);
  code.FontFamily(Media::FontFamily(L"Consolas"));
  code.IsTextSelectionEnabled(true);
  codeBox.Children().Append(code);
  p.Children().Append(codeBox);
  // 手順を 画像つきで 1 つずつ見せる（画像は exe の隣の guide フォルダー）
  static const wchar_t* files[4] = {L"login-1-device.png", L"login-2-code.png", L"login-3-approve.png", L"login-4-sudo.png"};
  static const wchar_t* caps[4] = {
    L"手順 1　GitHub の画面で「続ける」を押します",
    L"手順 2　上の「入力するコード」を入力して「続ける」を押します",
    L"手順 3　場所と時刻が自分のものか確かめて 緑のボタンを押します",
    L"手順 4（出たときだけ）　本人確認です。認証アプリの 6 桁の数字を入れて「確認する」を押します"};
  wchar_t exe[MAX_PATH] = {};
  GetModuleFileNameW(nullptr, exe, MAX_PATH);
  std::wstring dir = exe;
  dir = dir.substr(0, dir.find_last_of(L'\\'));
  if (!std::filesystem::exists(dir + L"\\guide")) dir += L"\\..";  // 開発中は build の 1 つ上
  auto step = std::make_shared<int>(0);
  auto cap = TB(caps[0], 13, true);
  cap.TextWrapping(TextWrapping::Wrap);
  cap.TextTrimming(TextTrimming::None);
  Ctl::Image img;
  img.Width(440);
  img.Stretch(Media::Stretch::Uniform);
  Ctl::ScrollViewer isv;
  isv.MaxHeight(330);
  isv.VerticalScrollBarVisibility(Ctl::ScrollBarVisibility::Auto);
  isv.Content(img);
  Ctl::Button prev, next;
  prev.Content(box_value(L"前の手順"));
  next.Content(box_value(L"次の手順"));
  auto show = [=] {
    cap.Text(caps[*step]);
    Media::Imaging::BitmapImage bi;
    bi.UriSource(winrt::Windows::Foundation::Uri(winrt::hstring(dir + L"\\guide\\" + files[*step])));
    img.Source(bi);
    prev.IsEnabled(*step > 0);
    next.IsEnabled(*step < 3);
  };
  prev.Click([=](auto&&, auto&&) { if (*step > 0) { --*step; show(); } });
  next.Click([=](auto&&, auto&&) { if (*step < 3) { ++*step; show(); } });
  Ctl::StackPanel nav;
  nav.Orientation(Ctl::Orientation::Horizontal);
  nav.Spacing(8);
  nav.HorizontalAlignment(HorizontalAlignment::Right);
  nav.Children().Append(prev);
  nav.Children().Append(next);
  p.Children().Append(cap);
  p.Children().Append(isv);
  p.Children().Append(nav);
  show();
  auto url = TB(W(dc->verifyUri), 12, false, 0.6);
  url.HorizontalAlignment(HorizontalAlignment::Center);
  p.Children().Append(url);
  d.Content(p);
  d.PrimaryButtonText(L"ブラウザーを開く（コードをコピー）");
  d.CloseButtonText(L"キャンセル");
  std::string uri = dc->verifyUri, ucode = dc->userCode;
  d.PrimaryButtonClick([uri, ucode](auto&&, Ctl::ContentDialogButtonClickEventArgs const& a) {
    a.Cancel(true);  // 押しても閉じない（承認を待つ）
    CopyText(ucode);
    ShellExecuteW(nullptr, L"open", W(uri).c_str(), nullptr, nullptr, SW_SHOWNORMAL);
  });
  CopyText(ucode);
  ShellExecuteW(nullptr, L"open", W(uri).c_str(), nullptr, nullptr, SW_SHOWNORMAL);

  auto cancel = std::make_shared<std::atomic<bool>>(false);
  auto dq = G.dq;
  std::thread([=] {
    ULONGLONG until = GetTickCount64() + (ULONGLONG)dc->expires * 1000;
    int interval = std::max(dc->interval, 5);
    while (!*cancel && GetTickCount64() < until) {
      for (int i = 0; i < interval * 5 && !*cancel; ++i) Sleep(200);
      if (*cancel) break;
      std::string tok, err;
      int r = gh::PollToken(clientId, dc->deviceCode, tok, err);
      if (r == 2) interval += 5;
      if (r == 1) {
        std::string login, e2;
        bool ok = gh::GetUser(tok, login, e2);
        dq.TryEnqueue([=] {
          d.Hide();
          if (!ok) { Message("サインインに失敗しました", e2); return; }
          g_ghToken = tok;
          g_ghLogin = login;
          gh::SaveToken(login, tok);
          g_avatarDone.clear();
          KickAvatars();  // サインインしたら アイコンを集め直す
          RebuildMenuBar();
          SetStatus("GitHub に「" + login + "」でサインインしました");
        });
        return;
      }
      if (r < 0) {
        dq.TryEnqueue([=] { d.Hide(); Message("サインインに失敗しました", err); });
        return;
      }
    }
  }).detach();
  co_await d.ShowAsync();
  *cancel = true;
}

static void SignIn() {
  std::string id = G.set.ghClientId;
  if (id.empty()) {
    InputDialog(L"OAuth App の Client ID",
                L"github.com/settings/developers で OAuth App を作り（「Enable Device Flow」をオン） その Client ID を貼ってください",
                L"Ov23li...", L"保存してサインイン", [](std::string v) {
                  G.set.ghClientId = kgit::Trim(v);
                  if (G.set.ghClientId.empty()) return;
                  SaveSettingsAsync();
                  SignIn();
                });
    return;
  }
  auto dc = std::make_shared<gh::DeviceCode>();
  SetBusyUI(true);
  Bg([=] { *dc = gh::StartDevice(id); },
     [=] {
       SetBusyUI(false);
       if (!dc->ok) { Message("サインインを始められません", dc->error); return; }
       ShowDeviceDialog(dc, id);
     });
}

static fire_and_forget ShowRepoPicker(std::shared_ptr<std::vector<gh::Repo>> repos) {
  Ctl::ContentDialog d;
  d.XamlRoot(G.root.XamlRoot());
  d.Title(box_value(H("GitHub のリポジトリ（" + g_ghLogin + "）")));
  Ctl::StackPanel p;
  p.Spacing(8);
  p.MinWidth(560);
  auto search = SearchBox(L"名前で絞り込み");
  p.Children().Append(search);
  Ctl::ListView lv;
  lv.Height(380);
  lv.SelectionMode(Ctl::ListViewSelectionMode::Single);
  p.Children().Append(lv);
  auto shown = std::make_shared<std::vector<int>>();
  auto fill = [=] {
    std::string f = Lower(kgit::ToUtf8(std::wstring(search.Text())));
    lv.Items().Clear();
    shown->clear();
    for (int i = 0; i < (int)repos->size(); ++i) {
      const auto& r = (*repos)[(size_t)i];
      if (!f.empty() && Lower(r.fullName).find(f) == std::string::npos) continue;
      shown->push_back(i);
      lv.Items().Append(box_value(H((r.priv ? "🔒 " : "     ") + r.fullName)));
    }
  };
  fill();
  search.TextChanged([fill](auto&&, auto&&) { fill(); });
  d.Content(p);
  d.PrimaryButtonText(L"クローン…");
  d.SecondaryButtonText(L"URL を入力…");  // 一覧にないリポジトリは、URL で
  d.CloseButtonText(L"キャンセル");
  auto r = co_await d.ShowAsync();
  if (r == Ctl::ContentDialogResult::Secondary) { CloneDialog(); co_return; }
  int sel = lv.SelectedIndex();
  if (r != Ctl::ContentDialogResult::Primary || sel < 0 || sel >= (int)shown->size()) co_return;
  CloneDialog((*repos)[(size_t)(*shown)[(size_t)sel]].cloneUrl, true);
}

static void OpenRepoPicker() {
  if (g_ghToken.empty()) { SignIn(); return; }
  auto repos = std::make_shared<std::vector<gh::Repo>>();
  auto err = std::make_shared<std::string>();
  auto ok = std::make_shared<bool>(false);
  std::string token = g_ghToken;
  SetBusyUI(true);
  SetStatus("GitHub のリポジトリの一覧を取得しています…");
  Bg([=] { *ok = gh::ListRepos(token, *repos, *err); },
     [=] {
       SetBusyUI(false);
       if (!*ok) { SetStatus("一覧を取得できませんでした", true); Message("GitHub", *err); return; }
       SetStatus(std::to_string(repos->size()) + " 件のリポジトリがあります");
       ShowRepoPicker(repos);
     });
}

static bool g_ghLoaded = false;
// 「リモートからクローン」：GitHub にサインイン済みなら一覧から選び、そうでなければ URL を入力する
static void StartClone() {
  if (!g_ghLoaded) { g_ghLoaded = true; gh::LoadToken(g_ghLogin, g_ghToken); }
  if (!g_ghToken.empty()) OpenRepoPicker();
  else CloneDialog();
}

static Ctl::MenuBar g_menuBar{nullptr};
static Ctl::MenuBarItem g_mFile{nullptr}, g_mRepo{nullptr}, g_mBranch{nullptr}, g_mStash{nullptr}, g_mView{nullptr}, g_mTools{nullptr}, g_mLogin{nullptr}, g_mHelp{nullptr};
// 「ログイン」は項目を持たない。押すと、サインインしていなければすぐサインインを始め、
// サインイン中なら、そのときだけメニューを作って開く
static void OnLoginClick() {
  if (g_ghToken.empty()) { SignIn(); return; }
  Ctl::MenuFlyout m;
  auto who = MenuItem(W("「" + g_ghLogin + "」でサインイン中"), [] {}, L"");
  who.IsEnabled(false);
  m.Items().Append(who);
  m.Items().Append(Ctl::MenuFlyoutSeparator());
  m.Items().Append(MenuItem(L"GitHub のリポジトリの一覧から開く…", [] { OpenRepoPicker(); }, L""));
  m.Items().Append(MenuItem(L"サインアウト", [] {
    gh::ClearToken();
    g_ghToken.clear();
    g_ghLogin.clear();
    RebuildMenuBar();
    SetStatus("サインアウトしました");
  }, L""));
  m.Items().Append(Ctl::MenuFlyoutSeparator());
  m.Items().Append(MenuItem(L"Client ID を変更…（上級者向け）", [] {
    InputDialog(L"OAuth App の Client ID", L"自分の OAuth App を使うときだけ変更します（空欄で KGit の既定に戻します）", L"Ov23li...", L"保存", [](std::string v) {
      G.set.ghClientId = kgit::Trim(v);
      if (G.set.ghClientId.empty()) G.set.ghClientId = kg::Settings().ghClientId;
      SaveSettingsAsync();
    });
  }, L""));
  m.ShowAt(g_mLogin);
}
// MenuBarItem の Items().Clear() は、中身が残ることがある（開くたびに項目が増える）。1 つずつ消す
static void ClearMenu(Ctl::MenuBarItem const& it) {
  auto items = it.Items();
  while (items.Size() > 0) items.RemoveAtEnd();
}
static void RebuildMenuBar() {
  if (!g_menuBar) return;
  bool has = G.cur >= 0 && G.loaded;
  ClearMenu(g_mFile);
  FillRepoMenu(g_mFile);
  g_mFile.Items().Append(Ctl::MenuFlyoutSeparator());
  g_mFile.Items().Append(MenuItem(L"設定…", [] { ShowSettings(); }, L""));
  g_mFile.Items().Append(MenuItem(L"終了", [] { G.window.Close(); }, L""));
  ClearMenu(g_mRepo);
  if (has) {
    g_mRepo.Items().Append(MenuItem(L"フェッチ", [] { DoFetch(); }, L""));
    g_mRepo.Items().Append(MenuItem(L"プル", [] { DoPull(); }, L""));
    g_mRepo.Items().Append(MenuItem(L"プッシュ", [] { DoPush(); }, L""));
    g_mRepo.Items().Append(Ctl::MenuFlyoutSeparator());
  }
  FillMoreMenu(g_mRepo);
  ClearMenu(g_mBranch);
  if (has) FillBranchMenu(g_mBranch);
  else g_mBranch.Items().Append(MenuItem(L"（リポジトリを開くと使えます）", [] {}, L""));
  ClearMenu(g_mStash);
  FillStashMenu(g_mStash);
  ClearMenu(g_mView);
  {
    Ctl::ToggleMenuFlyoutItem t;
    t.Text(L"差分を左右に並べる");
    t.IsChecked(G.set.sideBySide);
    t.Click([](auto&&, auto&&) {
      G.set.sideBySide = !G.set.sideBySide;
      if (G.sbsBtn) G.sbsBtn.IsChecked(G.set.sideBySide);
      ApplyDiffView();
      SaveSettingsAsync();
    });
    g_mView.Items().Append(t);
    Ctl::ToggleMenuFlyoutItem w;
    w.Text(L"差分で空白を無視する");
    w.IsChecked(G.diffIgnoreWs);
    w.Click([](auto&&, auto&&) {
      G.diffIgnoreWs = !G.diffIgnoreWs;
      if (G.wsBtn) G.wsBtn.IsChecked(G.diffIgnoreWs);
      if (G.lastDiff) G.lastDiff();
    });
    g_mView.Items().Append(w);
  }
  g_mView.Items().Append(Ctl::MenuFlyoutSeparator());
  g_mView.Items().Append(MenuItem(L"更新して読み直す（F5）", [] { LoadCur(true); }, L""));
  ClearMenu(g_mTools);
  if (has) {
    g_mTools.Items().Append(MenuItem(L"エクスプローラーで開く", [] { if (G.cur >= 0) ShellExecuteW(nullptr, L"open", CurW().c_str(), nullptr, nullptr, SW_SHOWNORMAL); }, L""));
    g_mTools.Items().Append(MenuItem(L"ターミナルで開く", [] { if (G.cur >= 0) OpenTerminal(); }, L""));
    g_mTools.Items().Append(MenuItem(L"Web で開く（GitHub など）", [] { OpenRemoteOnWeb(); }, L""));
    g_mTools.Items().Append(Ctl::MenuFlyoutSeparator());
    g_mTools.Items().Append(MenuItem(L"履歴を検索…（メッセージ・作者・コード）", [] { if (G.cur >= 0) SearchHistory(); }, L""));
    g_mTools.Items().Append(MenuItem(L"ファイルの履歴…", [] { if (G.cur >= 0) ShowFileHistory(); }, L""));
    g_mTools.Items().Append(MenuItem(L"blame（行ごとの作者）…", [] { if (G.cur >= 0) ShowBlame(); }, L""));
    g_mTools.Items().Append(MenuItem(L"操作の記録（reflog）", [] { if (G.cur >= 0) ShowReflog(); }, L""));
    g_mTools.Items().Append(Ctl::MenuFlyoutSeparator());
    g_mTools.Items().Append(MenuItem(L"このリポジトリの設定…（.gitignore・.editorconfig・.gitattributes）", [] { if (G.cur >= 0) ShowRepoSettings(); }, L""));
    g_mTools.Items().Append(Ctl::MenuFlyoutSeparator());
    g_mTools.Items().Append(MenuItem(L".gitignore を開く", [] { if (G.cur >= 0) OpenGitignore(); }, L""));
    g_mTools.Items().Append(MenuItem(L".editorconfig を開く", [] { if (G.cur >= 0) OpenRepoFile(L".editorconfig"); }, L""));
    g_mTools.Items().Append(MenuItem(L".gitattributes を開く", [] { if (G.cur >= 0) OpenRepoFile(L".gitattributes"); }, L""));
    g_mTools.Items().Append(MenuItem(L".gitignore に合うのに追跡中のファイルを 外す…", [] { if (G.cur >= 0) ApplyIgnoreToTracked(); }, L""));
    g_mTools.Items().Append(Ctl::MenuFlyoutSeparator());
    g_mTools.Items().Append(MenuItem(L"文字コード・改行をそろえる（.editorconfig）…", [] { EncodingDialog(); }, L""));
  } else {
    g_mTools.Items().Append(MenuItem(L"（リポジトリを開くと使えます）", [] {}, L""));
  }
  if (!g_ghLoaded) { g_ghLoaded = true; gh::LoadToken(g_ghLogin, g_ghToken); }
  g_mLogin.Title(g_ghToken.empty() ? Tr(L"GitHub にログイン") : L"GitHub: " + W(g_ghLogin));  // サインイン中は、ユーザー名を出す
  ClearMenu(g_mHelp);
  g_mHelp.Items().Append(MenuItem(L"実行した git のログ", [] { ShowLog(); }, L""));
}

// 左の一覧（変更か 履歴）で 何も選ばれていないときは 右のファイル・差分を 出さない
static void ClearRightIfNoSelection() {
  if (G.paneMode != 0 || !G.tabs) return;  // 競合の解決や 全体編集の最中は 触らない
  uint32_t ti = 0;
  G.tabs.Items().IndexOf(G.tabs.SelectedItem(), ti);
  bool none = ti == 1 ? g_histSel < 0 : g_changeSel < 0;
  if (!none) return;
  if (G.selPath.empty() && G.selHash.empty() && G.diffLines.empty() && !g_commitMode) return;
  ++g_prevTok;  // 読み込み中のプレビューも 取り消す
  G.selPath.clear();
  G.selHash.clear();
  G.editable = false;
  G.pend.clear();
  G.lastDiff = nullptr;
  G.diffLines.clear();
  LeaveSpecial();
  SetCommitMode(false);
  g_diff.Set(0);
  G.diffTitle.Text(L"");
  G.diffAdd.Text(L"");
  G.diffDel.Text(L"");
  G.dEmpty.Visibility(Visibility::Visible);
  UpdateSaveBtn();
}

// ---------------------------------------------------------------- ファイルの監視（外での変更を 自動で反映する）
// 開いているリポジトリのフォルダーを ReadDirectoryChangesW で見張る。
// 変化が落ち着いてから（0.4 秒）読み直す。続く変化（ビルドなど）では 1.5 秒より短い間隔では読まない
struct RepoWatcher {
  HANDLE dir = INVALID_HANDLE_VALUE;
  HANDLE stopEv = nullptr;
  std::shared_ptr<std::atomic<bool>> alive = std::make_shared<std::atomic<bool>>(true);
  std::string path;
};
static std::shared_ptr<RepoWatcher> g_watch;

static void StopWatcher() {
  if (!g_watch) return;
  g_watch->alive->store(false);
  SetEvent(g_watch->stopEv);  // スレッドが ハンドルを閉じて 終わる
  g_watch.reset();
}

static void StartWatcher(const std::string& repo) {
  auto w = std::make_shared<RepoWatcher>();
  w->path = repo;
  std::wstring wp = W(repo);
  w->dir = CreateFileW(wp.c_str(), FILE_LIST_DIRECTORY, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr, OPEN_EXISTING,
                       FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED, nullptr);
  if (w->dir == INVALID_HANDLE_VALUE) return;
  w->stopEv = CreateEventW(nullptr, TRUE, FALSE, nullptr);
  g_watch = w;
  int gen = G.gen;
  auto dq = G.dq;
  std::thread([w, gen, dq] {
    HANDLE ioEv = CreateEventW(nullptr, TRUE, FALSE, nullptr);
    std::vector<char> buf(64 * 1024);
    OVERLAPPED ov{};
    bool dirty = false, needFull = false;
    ULONGLONG lastFire = 0;
    auto issue = [&] {
      ResetEvent(ioEv);
      ov = OVERLAPPED{};
      ov.hEvent = ioEv;
      return ReadDirectoryChangesW(w->dir, buf.data(), (DWORD)buf.size(), TRUE,
                                   FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME | FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_SIZE,
                                   nullptr, &ov, nullptr) != 0;
    };
    bool pending = issue();
    while (pending && w->alive->load()) {
      HANDLE hs[2] = {ioEv, w->stopEv};
      DWORD wait = WaitForMultipleObjects(2, hs, FALSE, dirty ? 400 : INFINITE);
      if (wait == WAIT_OBJECT_0 + 1) break;
      if (wait == WAIT_OBJECT_0) {
        DWORD n = 0;
        if (!GetOverlappedResult(w->dir, &ov, &n, FALSE)) break;
        if (n == 0) { dirty = true; needFull = true; }  // 溢れた（取りこぼした）ので 全部読み直す
        else {
          for (size_t off = 0;;) {
            auto* fi = (FILE_NOTIFY_INFORMATION*)(buf.data() + off);
            std::wstring name(fi->FileName, fi->FileNameLength / sizeof(wchar_t));
            bool inGit = name == L".git" || name.rfind(L".git\\", 0) == 0;
            if (!inGit) dirty = true;
            else {
              std::wstring in = name.size() > 5 ? name.substr(5) : L"";
              bool lock = in.size() >= 5 && in.compare(in.size() - 5, 5, L".lock") == 0;
              if (!lock && (in == L"index" || in == L"HEAD" || in == L"MERGE_HEAD" || in == L"CHERRY_PICK_HEAD" || in == L"REVERT_HEAD" ||
                            in.rfind(L"refs\\", 0) == 0 || in == L"packed-refs" || in == L"rebase-merge" || in == L"rebase-apply")) {
                dirty = true;
                if (in != L"index") needFull = true;  // ブランチやコミットが 動いた
              }
            }
            if (fi->NextEntryOffset == 0) break;
            off += fi->NextEntryOffset;
          }
        }
        pending = issue();
      } else if (wait == WAIT_TIMEOUT && dirty) {
        ULONGLONG now = GetTickCount64();
        if (now - lastFire < 1500) { Sleep(100); continue; }  // 短い間隔では 読まない
        lastFire = now;
        bool full = needFull;
        dirty = needFull = false;
        dq.TryEnqueue([w, gen, full] {
          if (!w->alive->load() || gen != G.gen || G.cur < 0) return;
          RequestRefresh(full);
        });
      }
    }
    CancelIo(w->dir);
    CloseHandle(w->dir);
    CloseHandle(w->stopEv);
    CloseHandle(ioEv);
  }).detach();
}

// 開いているリポジトリが変わったら 見張る先を替える（Refresh から毎回呼ぶ。同じなら 何もしない）
static void SyncWatcher() {
  std::string p = CurPath();
  if (!p.empty() && (p == g_cloningPath || !std::filesystem::exists(std::filesystem::path(W(p)) / L".git"))) p.clear();
  if (g_watch && g_watch->path == p && g_watch->alive->load()) return;
  if (!g_watch && p.empty()) return;
  StopWatcher();
  if (!p.empty()) StartWatcher(p);
}

static void Refresh() {
  SyncWatcher();
  UpdateToolbar();
  UpdateBanner();
  RebuildChanges();
  RebuildHistory();
  ClearRightIfNoSelection();
  const auto& fs = G.data.status.files;
  bool all = !fs.empty();
  for (const auto& f : fs) if (!f.staged()) { all = false; break; }
  G.stageAll.IsChecked(all);
  G.stageAll.IsEnabled(G.loaded && !fs.empty());
  G.commitBtn.IsEnabled(G.loaded && (!fs.empty() || G.amend.IsChecked().Value()));
  G.commitPushBtn.IsEnabled(G.commitBtn.IsEnabled() && !G.data.remotes.empty());
  if (g_undoBar) {  // 直前のコミットが まだ プッシュ されていないときだけ Undo を出す（マージ・リベース中は出さない）
    const auto& stt = G.data.status;
    bool can = G.loaded && !stt.detached && !stt.InTrouble() && !G.data.commits.empty() && G.data.commits[0].parents.size() <= 1 &&
               (stt.upstream.empty() || stt.gone || stt.ahead > 0);
    g_undoBar.Visibility(can ? Visibility::Visible : Visibility::Collapsed);
    if (can) g_undoText.Text(W("コミットしました：" + G.data.commits[0].subject));
  }
  {  // main 以外のブランチにいるときだけ「main にマージ」を出す（変更がなく プッシュ 済みのものを取り込むだけでも押せる）
    bool onOther = G.loaded && !G.data.status.detached && !G.data.status.branch.empty() && G.data.status.branch != DefaultBranchName();
    G.commitMergeBtn.Visibility(onOther ? Visibility::Visible : Visibility::Collapsed);
    G.commitMergeBtn.IsEnabled(onOther && !G.data.remotes.empty() && !G.data.status.InTrouble());
    if (onOther) G.commitMergeBtn.Content().as<Ctl::StackPanel>().Children().GetAt(1).as<Ctl::TextBlock>().Text(H(DefaultBranchName() + " にマージ"));
  }
  if (G.tabs) {
    auto it = G.tabs.Items().GetAt(0).as<Ctl::SelectorBarItem>();
    it.Text(H("変更" + std::string(fs.empty() ? "" : "  " + std::to_string(fs.size()))));
  }
  RebuildMenuBar();
}

// ---------------------------------------------------------------- アプリ内の通知（右下に積む）
static void Toast(Ctl::InfoBarSeverity sev, const std::string& title, const std::string& msg, const std::string& repoPath) {
  if (!G.toasts) return;
  Ctl::InfoBar b;
  b.Severity(sev);
  b.Title(H(title));
  std::string shown = msg.rfind(title + ": ", 0) == 0 ? msg.substr(title.size() + 2) : msg;  // 題と重なる先頭を省く
  b.Message(H(shown));
  b.IsClosable(true);
  b.IsOpen(true);
  b.Margin(ThicknessHelper::FromLengths(0, 6, 0, 0));
  if (!repoPath.empty()) {
    Ctl::Button open;
    open.Content(IconText(L"", L"このリポジトリを開く"));
    open.Click([b, repoPath](auto&&, auto&&) {
      for (size_t i = 0; i < G.set.repos.size(); ++i) if (G.set.repos[i].path == repoPath) { SwitchTo((int)i); break; }
      b.IsOpen(false);
    });
    b.Content(open);
  }
  b.Closed([](Ctl::InfoBar const& s, auto&&) {
    uint32_t i = 0;
    if (G.toasts.Children().IndexOf(s, i)) G.toasts.Children().RemoveAt(i);
  });
  G.toasts.Children().Append(b);
  {  // 5 秒で 自動的に閉じる
    winrt::Microsoft::UI::Xaml::DispatcherTimer tm;
    tm.Interval(std::chrono::seconds(5));
    tm.Tick([tm, b](auto&&, auto&&) { tm.Stop(); b.IsOpen(false); });
    tm.Start();
  }
  while (G.toasts.Children().Size() > 5) G.toasts.Children().RemoveAt(0);
}

// ---------------------------------------------------------------- 通知センター（だれかの プッシュ を ためておく）
struct Note {
  long long time = 0;
  std::string repoPath, tip, text;  // tip: 通知した時点の 相手側の先頭コミット（同じ内容を 2 回 通知しない）
  bool read = false;
};
static std::vector<Note> g_notes;
static Ctl::Grid g_bell{nullptr};
static Ctl::Border g_bellBadge{nullptr};

static std::wstring NotesPath() { return kg::DataDir() + L"\\notifications.txt"; }

static void SaveNotes() {
  std::ofstream f(NotesPath(), std::ios::binary | std::ios::trunc);
  for (const auto& n : g_notes) {
    std::string t = n.text;
    for (auto& c : t) if (c == '\n') c = '\x1e';
    f << n.time << '\x1f' << n.repoPath << '\x1f' << n.tip << '\x1f' << (n.read ? 1 : 0) << '\x1f' << t << '\n';
  }
}

static void LoadNotes() {
  std::ifstream f(NotesPath(), std::ios::binary);
  std::string line;
  while (std::getline(f, line)) {
    std::vector<std::string> v;
    for (size_t a = 0;;) {
      size_t b = line.find('\x1f', a);
      v.push_back(line.substr(a, b == std::string::npos ? std::string::npos : b - a));
      if (b == std::string::npos) break;
      a = b + 1;
    }
    if (v.size() < 5) continue;
    Note n;
    n.time = atoll(v[0].c_str());
    n.repoPath = v[1];
    n.tip = v[2];
    n.read = v[3] == "1";
    n.text = v[4];
    for (auto& c : n.text) if (c == '\x1e') c = '\n';
    g_notes.push_back(std::move(n));
  }
}

static void UpdateBell() {
  if (!g_bell) return;
  int unread = 0;
  for (const auto& n : g_notes) if (!n.read) ++unread;
  g_bellBadge.Visibility(unread ? Visibility::Visible : Visibility::Collapsed);
}

static void AddNote(const std::string& repoPath, const std::string& tip, const std::string& text) {
  for (const auto& n : g_notes) if (n.repoPath == repoPath && n.tip == tip && !tip.empty()) return;  // もう通知した
  Note n;
  n.time = (long long)time(nullptr);
  n.repoPath = repoPath;
  n.tip = tip;
  n.text = text;
  g_notes.insert(g_notes.begin(), std::move(n));
  if (g_notes.size() > 100) g_notes.resize(100);
  SaveNotes();
  UpdateBell();
}

static void ShowNotes() {
  Ctl::Flyout f;
  f.Placement(Ctl::Primitives::FlyoutPlacementMode::BottomEdgeAlignedRight);
  Ctl::Grid root;
  root.Width(380);
  root.RowSpacing(8);
  AddRow(root, true);
  AddRow(root, false);
  Ctl::Grid top;
  AddCol(top, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  AddCol(top, GridLengthHelper::Auto());
  top.Children().Append(TB(L"通知", 16, true));
  Ctl::StackPanel btns;
  btns.Orientation(Ctl::Orientation::Horizontal);
  btns.Spacing(6);
  Ctl::HyperlinkButton allRead, clear;
  allRead.Content(box_value(L"すべて既読"));
  clear.Content(box_value(L"消去"));
  btns.Children().Append(allRead);
  btns.Children().Append(clear);
  Ctl::Grid::SetColumn(btns, 1);
  top.Children().Append(btns);
  root.Children().Append(top);
  Ctl::ScrollViewer sv;
  sv.MaxHeight(460);
  Ctl::StackPanel list;
  list.Spacing(6);
  sv.Content(list);
  Ctl::Grid::SetRow(sv, 1);
  root.Children().Append(sv);
  auto build = std::make_shared<std::function<void()>>();
  *build = [f, list, build] {
    list.Children().Clear();
    if (g_notes.empty()) { list.Children().Append(TB(L"通知はありません。だれかが プッシュ すると ここにたまります", 12, false, 0.6)); return; }
    for (size_t i = 0; i < g_notes.size(); ++i) {
      const Note& n = g_notes[i];
      Ctl::Button b;
      b.HorizontalAlignment(HorizontalAlignment::Stretch);
      b.HorizontalContentAlignment(HorizontalAlignment::Left);
      b.Padding(ThicknessHelper::FromLengths(10, 8, 10, 8));
      b.Background(Argb(n.read ? 0 : 36, 76, 139, 245));
      Ctl::StackPanel sp;
      sp.Spacing(2);
      Ctl::StackPanel hd;
      hd.Orientation(Ctl::Orientation::Horizontal);
      hd.Spacing(8);
      if (!n.read) {
        Ctl::Border dot;
        dot.Width(8);
        dot.Height(8);
        dot.CornerRadius(CornerRadiusHelper::FromUniformRadius(4));
        dot.Background(Argb(255, 76, 139, 245));
        dot.VerticalAlignment(VerticalAlignment::Center);
        hd.Children().Append(dot);
      }
      hd.Children().Append(TB(W(kg::BaseName(n.repoPath)), 14, true));
      hd.Children().Append(TB(W(kgit::FormatRelTime(n.time)), 11, false, 0.55));
      sp.Children().Append(hd);
      auto t = TB(W(n.text), 12, false, 0.8);
      t.TextWrapping(TextWrapping::Wrap);
      t.TextTrimming(TextTrimming::None);
      t.MaxWidth(330);
      sp.Children().Append(t);
      b.Content(sp);
      std::string path = n.repoPath;
      b.Click([f, path, i](auto&&, auto&&) {
        if (i < g_notes.size()) g_notes[i].read = true;
        SaveNotes();
        UpdateBell();
        f.Hide();
        for (size_t k = 0; k < G.set.repos.size(); ++k)
          if (G.set.repos[k].path == path) {
            if ((int)k != G.cur) SwitchTo((int)k);
            G.tabs.SelectedItem(G.tabs.Items().GetAt(1));  // 履歴を開く
            break;
          }
      });
      list.Children().Append(b);
    }
  };
  (*build)();
  allRead.Click([build](auto&&, auto&&) { for (auto& n : g_notes) n.read = true; SaveNotes(); UpdateBell(); (*build)(); });
  clear.Click([build](auto&&, auto&&) { g_notes.clear(); SaveNotes(); UpdateBell(); (*build)(); });
  f.Content(root);
  f.Closed([](auto&&, auto&&) { for (auto& n : g_notes) n.read = true; SaveNotes(); UpdateBell(); });  // 開いて見たら 既読にする
  Ctl::Primitives::FlyoutShowOptions o;
  o.Placement(Ctl::Primitives::FlyoutPlacementMode::BottomEdgeAlignedRight);
  f.ShowAt(g_bell, o);
}

// ---------------------------------------------------------------- 自動 フェッチ / プル
static void ResetAutoTimer() {
  G.nextAuto = G.set.autoMinutes > 0 ? GetTickCount64() + (ULONGLONG)G.set.autoMinutes * 60000ULL : 0;
}

static void AutoSyncNow() {
  if (G.autoRunning) return;
  std::vector<std::string> paths;
  for (const auto& r : G.set.repos) {
    if (!r.autoSync || r.path == g_cloningPath) continue;
    std::error_code fec;  // リポジトリではない（.git がない）フォルダーは 同期の対象にしない
    if (!std::filesystem::exists(std::filesystem::path(W(r.path)) / L".git", fec)) continue;
    paths.push_back(r.path);
  }
  std::string cur = CurPath();
  if (!cur.empty() && std::find(paths.begin(), paths.end(), cur) == paths.end()) paths.push_back(cur);
  if (paths.empty()) { ResetAutoTimer(); return; }
  G.autoRunning = true;
  bool pull = G.set.autoPull;
  int gen = G.gen;
  auto res = std::make_shared<std::vector<kg::SyncOutcome>>();
  // リポジトリごとに 並べて走らせる。同時に走る数は 6 本までに絞り（git を何十個も一度に起動しない）終わった順に 進み具合を出す
  auto total = (int)paths.size();
  res->resize(paths.size());
  auto doneCnt = std::make_shared<std::atomic<int>>(0);
  auto next = std::make_shared<std::atomic<size_t>>(0);
  auto dq = G.dq;
  SetStatus("自動同期：" + std::to_string(total) + " 件のリポジトリを 確認しています（0 / " + std::to_string(total) + "）");
  Bg([=] {
       auto worker = [=] {
         for (;;) {
           size_t i = next->fetch_add(1);
           if (i >= paths.size()) break;
           (*res)[i] = kg::SyncRepo(paths[i], 1, pull);  // 各スロットに 自分だけが書くので 排他は要らない
           int n = ++*doneCnt;
           dq.TryEnqueue([n, total, gen] { if (gen == G.gen || true) SetStatus("自動同期：" + std::to_string(total) + " 件を 確認しています（" + std::to_string(n) + " / " + std::to_string(total) + "）"); });
         }
       };
       std::vector<std::thread> th;
       size_t workers = std::min<size_t>(6, paths.size());
       for (size_t k = 0; k < workers; ++k) th.emplace_back(worker);
       for (auto& t : th) t.join();
     },
     [=] {
       G.autoRunning = false;
       ResetAutoTimer();
       int updated = 0, failed = 0, behind = 0;
       for (const auto& o : *res) { if (o.updated) ++updated; if (o.failed) ++failed; if (o.behind > 0) ++behind; }
       G.lastFetch = (long long)time(nullptr);
       if (failed) SetStatus("自動同期：" + std::to_string(failed) + " 件で失敗しました（オフラインか 認証が必要かもしれません）", true);
       else if (updated) SetStatus("自動同期：" + std::to_string(updated) + " 件のリポジトリを 最新にしました");
       else if (behind) SetStatus("自動同期：" + std::to_string(behind) + " 件に 新しい変更があります");
       // アプリ内の通知：変更があったリポジトリと、新しく失敗したものだけ
       std::string failSig;
       for (const auto& o : *res) {
         if (o.failed) failSig += o.path + "|";
         else if (o.updated) {  // 通知は プル で取り込んだものだけ（「フェッチ だけにしました」などは出さない）
           if (G.set.notify) Toast(Ctl::InfoBarSeverity::Success, kg::BaseName(o.path), o.line, o.path);
           std::string txt = o.line.rfind(kg::BaseName(o.path) + ": ", 0) == 0 ? o.line.substr(kg::BaseName(o.path).size() + 2) : o.line;
           if (!o.commits.empty()) txt += "\n" + o.commits;
           if (G.set.notify) AddNote(o.path, o.tip, txt);
         }
       }
       G.lastFailSig = failSig;
       if (gen == G.gen && G.cur >= 0 && !G.busy) LoadCur(true);
     });
}

// ---------------------------------------------------------------- タイトルバーの色
static bool IsDarkEffective() {
  if (G.set.theme == 1) return false;
  if (G.set.theme == 2) return true;
  DWORD v = 1, sz = sizeof v;
  RegGetValueW(HKEY_CURRENT_USER, L"Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", L"AppsUseLightTheme", RRF_RT_REG_DWORD, nullptr, &v, &sz);
  return v == 0;
}

static void ApplyCaptionTheme() {
  HWND h = WindowHandle();
  BOOL dark = IsDarkEffective() ? TRUE : FALSE;
  DwmSetWindowAttribute(h, 20 /*DWMWA_USE_IMMERSIVE_DARK_MODE*/, &dark, sizeof dark);
  COLORREF c = dark ? RGB(0x20, 0x20, 0x20) : RGB(0xf3, 0xf3, 0xf3);  // Windows 11：タイトルバーを背景に合わせる
  DwmSetWindowAttribute(h, 35 /*DWMWA_CAPTION_COLOR*/, &c, sizeof c);
}

// アクセントカラーと 背景の素材（Mica など）を 設定どおりにする
static const struct { const wchar_t* name; uint32_t rgb; } kAccents[] = {
    {L"システムに合わせる", 0},     {L"ブルー", 0x0F6CBD},   {L"シアン", 0x00829B},   {L"グリーン", 0x107C10}, {L"ライム", 0x6B8E23},
    {L"イエロー", 0xC19C00},         {L"オレンジ", 0xCA5010}, {L"レッド", 0xC42B1C},   {L"ピンク", 0xC239B3},   {L"パープル", 0x7160E8},
    {L"インディゴ", 0x4F52B2},       {L"ティール", 0x038387}, {L"グレー", 0x69797E}};
static void ApplyAppearance() {
  if (!G.themeRoot) return;
  auto res = G.themeRoot.Resources();
  static const wchar_t* keys[] = {L"SystemAccentColor", L"SystemAccentColorDark1", L"SystemAccentColorDark2", L"SystemAccentColorDark3",
                                  L"SystemAccentColorLight1", L"SystemAccentColorLight2", L"SystemAccentColorLight3"};
  for (auto k : keys) { if (res.HasKey(box_value(k))) res.Remove(box_value(k)); }
  int a = std::clamp(G.set.accent, 0, 12);
  if (a > 0) {
    uint32_t rgb = kAccents[a].rgb;
    int r = (rgb >> 16) & 255, g = (rgb >> 8) & 255, b = rgb & 255;
    auto mix = [&](double t) {  // t > 0 は白へ t < 0 は黒へ
      auto f = [&](int v) { return (uint8_t)std::clamp((int)(t >= 0 ? v + (255 - v) * t : v * (1 + t)), 0, 255); };
      return winrt::Windows::UI::ColorHelper::FromArgb(255, f(r), f(g), f(b));
    };
    const double steps[] = {0.0, -0.15, -0.3, -0.45, 0.2, 0.4, 0.6};
    for (int i = 0; i < 7; ++i) res.Insert(box_value(keys[i]), box_value(mix(steps[i])));
  }
  // 色を 子の要素に 反映させ直す（テーマを 一度 切り替えてから 戻す）
  ElementTheme want = G.set.theme == 1 ? ElementTheme::Light : G.set.theme == 2 ? ElementTheme::Dark : ElementTheme::Default;
  G.themeRoot.RequestedTheme(want == ElementTheme::Dark ? ElementTheme::Light : ElementTheme::Dark);
  G.themeRoot.RequestedTheme(want);
  switch (G.set.backdrop) {
    case 1: { Media::MicaBackdrop m; m.Kind(winrt::Microsoft::UI::Composition::SystemBackdrops::MicaKind::BaseAlt); G.window.SystemBackdrop(m); break; }
    case 2: G.window.SystemBackdrop(Media::DesktopAcrylicBackdrop()); break;
    case 3: G.window.SystemBackdrop(nullptr); break;
    default: G.window.SystemBackdrop(Media::MicaBackdrop()); break;
  }
}

// ---------------------------------------------------------------- リポジトリの設定（.gitignore・.editorconfig・.gitattributes）
namespace {
// 選択肢（画面に出す名前と、ファイルに書く値の組）
struct Choice {
  Ctl::ComboBox cb;
  std::vector<std::string> vals;
  std::string Value() const {
    int i = cb.SelectedIndex();
    return i >= 0 && i < (int)vals.size() ? vals[(size_t)i] : "";
  }
};

std::shared_ptr<Choice> MakeChoice(const std::vector<std::pair<std::wstring, std::string>>& items, const std::string& cur) {
  auto c = std::make_shared<Choice>();
  c->cb.MinWidth(200);
  int sel = 0;
  bool hit = false;
  for (size_t i = 0; i < items.size(); ++i) {
    c->cb.Items().Append(box_value(items[i].first));
    c->vals.push_back(items[i].second);
    if (items[i].second == cur) { sel = (int)i; hit = true; }
  }
  if (!hit && !cur.empty()) {  // ファイルに ある値が 選択肢にないときは そのまま残す
    c->cb.Items().Append(box_value(W(cur) + L"（いまの値）"));
    c->vals.push_back(cur);
    sel = (int)items.size();
  }
  c->cb.SelectedIndex(sel);
  return c;
}

// 1 行：左に題と説明、右に部品
UIElement RcRow(const std::wstring& title, const std::wstring& desc, UIElement ctl) {
  Ctl::Grid g;
  g.Padding(ThicknessHelper::FromLengths(14, 10, 14, 10));
  g.ColumnSpacing(14);
  AddCol(g, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  AddCol(g, GridLengthHelper::Auto());
  Ctl::StackPanel t;
  t.Spacing(2);
  t.VerticalAlignment(VerticalAlignment::Center);
  t.Children().Append(TB(title, 14));
  if (!desc.empty()) {
    auto s = TB(desc, 12, false, 0.65);
    s.TextWrapping(TextWrapping::Wrap);
    s.TextTrimming(TextTrimming::None);
    t.Children().Append(s);
  }
  Ctl::Grid::SetColumn(t, 0);
  g.Children().Append(t);
  ctl.as<FrameworkElement>().VerticalAlignment(VerticalAlignment::Center);
  Ctl::Grid::SetColumn(ctl.as<FrameworkElement>(), 1);
  g.Children().Append(ctl);
  return g;
}

// 行を まとめる枠（行のあいだに 細い線）
UIElement RcCard(const std::vector<UIElement>& rows) {
  Ctl::Border card;
  card.CornerRadius(CornerRadiusHelper::FromUniformRadius(8));
  card.Background(Argb(16, 128, 128, 128));
  card.BorderBrush(Argb(40, 128, 128, 128));
  card.BorderThickness(ThicknessHelper::FromUniformLength(1));
  Ctl::StackPanel inner;
  for (size_t i = 0; i < rows.size(); ++i) {
    if (i) {
      Ctl::Border line;
      line.Height(1);
      line.Background(Argb(36, 128, 128, 128));
      inner.Children().Append(line);
    }
    inner.Children().Append(rows[i]);
  }
  card.Child(inner);
  return card;
}

Ctl::TextBlock RcNote(const std::wstring& t) {
  auto n = TB(t, 12, false, 0.7);
  n.TextWrapping(TextWrapping::Wrap);
  n.TextTrimming(TextTrimming::None);
  return n;
}

// 空白・カンマ・改行で区切った拡張子の並び（"*.psd" や ".psd" も受ける）
std::vector<std::string> ParseExts(const std::string& text) {
  std::vector<std::string> v;
  std::string cur;
  auto flush = [&] {
    while (!cur.empty() && (cur[0] == '*' || cur[0] == '.')) cur.erase(0, 1);
    for (auto& ch : cur) ch = (char)tolower((unsigned char)ch);
    if (!cur.empty() && std::find(v.begin(), v.end(), cur) == v.end()) v.push_back(cur);
    cur.clear();
  };
  for (char ch : text) {
    if (ch == ' ' || ch == ',' || ch == 10 || ch == 13 || ch == 9 || ch == ';') flush();
    else cur.push_back(ch);
  }
  flush();
  return v;
}

std::string JoinExts(const std::vector<std::string>& v) {
  std::string s;
  for (const auto& e : v) s += (s.empty() ? "" : " ") + e;
  return s;
}

// .editorconfig の 1 つの節（[*] や [*.cs]）の 画面部品
struct EcProps {
  std::shared_ptr<Choice> charset, eol, style, size, tabw, finalNl, trim, maxLen;
};

EcProps MakeEcProps(const kg::EditorConfig& ec, const std::string& g) {
  EcProps p;
  p.charset = MakeChoice({{L"指定しない", ""}, {L"UTF-8（BOM なし）", "utf-8"}, {L"UTF-8（BOM あり）", "utf-8-bom"}, {L"UTF-16 LE", "utf-16le"}, {L"UTF-16 BE", "utf-16be"}, {L"Latin-1", "latin1"}}, ec.Get(g, "charset"));
  p.eol = MakeChoice({{L"指定しない", ""}, {L"LF（\\n）", "lf"}, {L"CRLF（\\r\\n）", "crlf"}, {L"CR（\\r）", "cr"}}, ec.Get(g, "end_of_line"));
  p.style = MakeChoice({{L"指定しない", ""}, {L"スペース", "space"}, {L"タブ", "tab"}}, ec.Get(g, "indent_style"));
  p.size = MakeChoice({{L"指定しない", ""}, {L"2", "2"}, {L"3", "3"}, {L"4", "4"}, {L"8", "8"}, {L"タブ幅と同じ", "tab"}}, ec.Get(g, "indent_size"));
  p.tabw = MakeChoice({{L"指定しない", ""}, {L"2", "2"}, {L"4", "4"}, {L"8", "8"}}, ec.Get(g, "tab_width"));
  p.finalNl = MakeChoice({{L"指定しない", ""}, {L"入れる", "true"}, {L"入れない", "false"}}, ec.Get(g, "insert_final_newline"));
  p.trim = MakeChoice({{L"指定しない", ""}, {L"取る", "true"}, {L"取らない", "false"}}, ec.Get(g, "trim_trailing_whitespace"));
  p.maxLen = MakeChoice({{L"指定しない", ""}, {L"80", "80"}, {L"100", "100"}, {L"120", "120"}, {L"160", "160"}, {L"制限しない", "off"}}, ec.Get(g, "max_line_length"));
  return p;
}

UIElement EcPropsUi(const EcProps& p) {
  return RcCard({RcRow(L"文字コード", L"charset。ファイルを保存するときの文字コード", p.charset->cb),
                 RcRow(L"改行", L"end_of_line。行の終わりの文字", p.eol->cb),
                 RcRow(L"字下げの種類", L"indent_style。タブかスペースか", p.style->cb),
                 RcRow(L"字下げの幅", L"indent_size。1 段で 何文字ぶん下げるか", p.size->cb),
                 RcRow(L"タブの幅", L"tab_width。タブ 1 つを 何文字分に見せるか", p.tabw->cb),
                 RcRow(L"末尾に空の行", L"insert_final_newline。ファイルの最後に 改行を入れる", p.finalNl->cb),
                 RcRow(L"行末の空白", L"trim_trailing_whitespace。行の終わりの空白を 保存のとき取る", p.trim->cb),
                 RcRow(L"1 行の長さ", L"max_line_length。これを超えると 折り返しの目安になる", p.maxLen->cb)});
}

void ApplyEcProps(kg::EditorConfig& ec, const std::string& g, const EcProps& p) {
  ec.Set(g, "charset", p.charset->Value());
  ec.Set(g, "end_of_line", p.eol->Value());
  ec.Set(g, "indent_style", p.style->Value());
  ec.Set(g, "indent_size", p.size->Value());
  ec.Set(g, "tab_width", p.tabw->Value());
  ec.Set(g, "insert_final_newline", p.finalNl->Value());
  ec.Set(g, "trim_trailing_whitespace", p.trim->Value());
  ec.Set(g, "max_line_length", p.maxLen->Value());
}

struct EcSec {
  std::string glob;
  bool removed = false;
  EcProps props;
};
}  // namespace

static fire_and_forget ShowRepoSettings() {
  if (G.cur < 0) co_return;
  try {
  const std::wstring repo = CurW();
  const std::wstring ecPath = repo + L"\\.editorconfig";

  Ctl::ContentDialog d;
  d.XamlRoot(G.root.XamlRoot());
  d.Title(box_value(L"このリポジトリの設定"));
  d.PrimaryButtonText(L"保存");
  d.CloseButtonText(L"キャンセル");
  d.DefaultButton(Ctl::ContentDialogButton::Primary);

  auto ec = std::make_shared<kg::EditorConfig>(kg::EditorConfig::Load(ecPath));
  auto ign = kg::ReadIgnore(repo);
  auto at = kg::ReadAttrs(repo);

  // タブ（Pivot は 重いので 自前：ボタンの列と 重ねたページ）
  Ctl::Grid pv;
  AddRow(pv, true);
  AddRow(pv, true);
  Ctl::StackPanel tabRow;
  tabRow.Orientation(Ctl::Orientation::Horizontal);
  tabRow.Spacing(6);
  tabRow.Margin(ThicknessHelper::FromLengths(0, 0, 0, 8));
  Ctl::Grid::SetRow(tabRow, 0);
  pv.Children().Append(tabRow);
  auto pages = std::make_shared<std::vector<Ctl::ScrollViewer>>();
  auto heads = std::make_shared<std::vector<Ctl::Button>>();
  auto showTab = [pages, heads](size_t k) {
    for (size_t i = 0; i < pages->size(); ++i) {
      (*pages)[i].Visibility(i == k ? Visibility::Visible : Visibility::Collapsed);
      if (auto sty = ResStyle(i == k ? L"AccentButtonStyle" : L"DefaultButtonStyle")) (*heads)[i].Style(sty);
    }
  };
  auto tab = [&](const wchar_t* head, Ctl::StackPanel body) {
    Ctl::ScrollViewer sv;
    sv.Height(450);
    sv.Width(500);
    body.Spacing(12);
    body.Padding(ThicknessHelper::FromLengths(0, 4, 16, 8));
    body.Width(484);
    sv.Content(body);
    Ctl::Grid::SetRow(sv, 1);
    pv.Children().Append(sv);
    Ctl::Button hb;
    hb.Content(box_value(Tr(head)));
    size_t k = pages->size();
    hb.Click([showTab, k](auto&&, auto&&) { showTab(k); });
    tabRow.Children().Append(hb);
    pages->push_back(sv);
    heads->push_back(hb);
  };

  // ---- 1. 無視するもの（.gitignore）
  std::vector<std::pair<std::string, Ctl::CheckBox>> tplBoxes;
  Ctl::TextBox customBox;
  {
    Ctl::StackPanel b;
    b.Children().Append(RcNote(L"使っている道具を選ぶと ビルドの成果物やキャッシュなど 管理しなくていいファイルを .gitignore に書きます。KGit が書くのは「KGit managed」の印の内側だけで ほかの行は そのまま残ります。"));
    Ctl::Grid grid;
    grid.ColumnSpacing(12);
    AddCol(grid, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
    AddCol(grid, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
    const auto& tps = kg::IgnoreTemplates();
    for (size_t i = 0; i < (tps.size() + 1) / 2; ++i) AddRow(grid, true);
    for (size_t i = 0; i < tps.size(); ++i) {
      Ctl::CheckBox cb;
      cb.Content(box_value(W(tps[i].title)));
      cb.IsChecked(ign.templates.count(tps[i].id) > 0);
      Ctl::Grid::SetColumn(cb, (int)(i % 2));
      Ctl::Grid::SetRow(cb, (int)(i / 2));
      grid.Children().Append(cb);
      tplBoxes.push_back({tps[i].id, cb});
    }
    b.Children().Append(RcCard({grid}));
    customBox.AcceptsReturn(true);
    customBox.TextWrapping(TextWrapping::Wrap);
    customBox.MinHeight(90);
    customBox.Header(box_value(L"そのほかに無視するもの（1 行に 1 つ。例：*.tmp  /  Saved/  /  secrets.json）"));
    std::string cu;
    for (const auto& c : ign.custom) cu += c + "\r";
    customBox.Text(W(cu));
    b.Children().Append(customBox);
    b.Children().Append(RcNote(L"すでに追跡されているファイルは .gitignore に書いても Git の管理から外れません。保存したあと 該当するファイルがあれば 外すかどうかを案内します。"));
    tab(L"無視するもの", b);
  }

// ---- 2. エディターの設定（.editorconfig）
  EcProps globalProps = MakeEcProps(*ec, "*");
  std::vector<std::shared_ptr<EcSec>> secs;
  Ctl::StackPanel secList;
  secList.Spacing(8);
  auto addSec = [ec, &secs, &secList](const std::string& glob) {
    auto s = std::make_shared<EcSec>();
    s->glob = glob;
    s->props = MakeEcProps(*ec, glob);
    Ctl::Expander ex;
    ex.HorizontalAlignment(HorizontalAlignment::Stretch);
    ex.HorizontalContentAlignment(HorizontalAlignment::Stretch);
    ex.Header(box_value(W(glob)));
    Ctl::StackPanel inner;
    inner.Spacing(8);
    inner.Children().Append(EcPropsUi(s->props));
    Ctl::Button rm;
    rm.Content(box_value(L"この種類の設定を削除"));
    rm.Click([s, ex](auto&&, auto&&) { s->removed = true; ex.Visibility(Visibility::Collapsed); });
    inner.Children().Append(rm);
    ex.Content(inner);
    secList.Children().Append(ex);
    secs.push_back(s);
  };
  {
    Ctl::StackPanel b;
    b.Children().Append(RcNote(L"エディター（Visual Studio・VS Code・Rider など）が 保存するときに守る決まりです。プロジェクトに入れておくと 人が変わっても そろいます。「指定しない」の項目は ファイルに書きません。"));
    b.Children().Append(TB(L"すべてのファイル（[*]）", 13, true, 0.8));
    b.Children().Append(EcPropsUi(globalProps));
    b.Children().Append(TB(L"ファイルの種類ごとの上書き", 13, true, 0.8));
    b.Children().Append(RcNote(L"種類によって 決まりを変えたいときに足します（例：*.cs だけ スペース 4 つ Makefile だけ タブ）。"));
    for (const auto& g : ec->Sections()) if (g != "*") addSec(g);
    b.Children().Append(secList);
    Ctl::Grid addRow;
    addRow.ColumnSpacing(8);
    AddCol(addRow, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
    AddCol(addRow, GridLengthHelper::Auto());
    Ctl::ComboBox globBox;
    globBox.IsEditable(true);
    globBox.HorizontalAlignment(HorizontalAlignment::Stretch);
    globBox.PlaceholderText(L"対象（例：*.cs）");
    for (const wchar_t* g : {L"*.cs", L"*.{cpp,h,hpp}", L"*.{hlsl,hlsli}", L"*.{json,yml,yaml}", L"*.md", L"*.{bat,cmd}", L"*.sh", L"*.py", L"Makefile"}) globBox.Items().Append(box_value(g));
    Ctl::Grid::SetColumn(globBox, 0);
    addRow.Children().Append(globBox);
    Ctl::Button addBtn;
    addBtn.Content(box_value(L"追加"));
    addBtn.Click([ec, &secs, addSec, globBox](auto&&, auto&&) {
      std::string g = kgit::Trim(kgit::ToUtf8(std::wstring(globBox.Text())));
      if (g.empty() || g == "*") return;
      for (const auto& s : secs) if (!s->removed && s->glob == g) return;
      addSec(g);
      globBox.Text(L"");
    });
    Ctl::Grid::SetColumn(addBtn, 1);
    addRow.Children().Append(addBtn);
    b.Children().Append(addRow);
    tab(L"エディターの設定", b);
  }

// ---- 3. 改行・大きなファイル（.gitattributes）
  auto eolChoice = MakeChoice({{L"指定しない", "0"}, {L"OS に合わせる（text=auto）", "1"}, {L"LF に統一", "2"}, {L"CRLF に統一", "3"}}, std::to_string(at.eol));
  Ctl::ToggleSwitch batSw, shSw;
  for (auto* t : {&batSw, &shSw}) { t->OnContent(box_value(L"")); t->OffContent(box_value(L"")); t->MinWidth(0); }
  batSw.IsOn(at.batCrlf);
  shSw.IsOn(at.shLf);
  Ctl::TextBox binBox;
  binBox.MinWidth(200);
  binBox.Text(W(JoinExts(at.binary)));
  binBox.PlaceholderText(L"例：png jpg ico");
  static const char* kLfsPresets[] = {"psd", "fbx", "blend", "tga", "dds", "exr", "wav", "mp3", "ogg", "mp4", "zip", "7z", "unitypackage", "uasset", "umap", "ttf", "png", "jpg"};
  std::vector<std::pair<std::string, Ctl::CheckBox>> lfsBoxes;
  Ctl::TextBox lfsOther;
  {
    Ctl::StackPanel b;
    b.Children().Append(RcNote(L"Git が 改行をどう扱うかと 画像や音のような大きなファイルの扱いを決めます。.gitattributes に書きます（KGit が書くのは「KGit managed」の印の内側だけです）。"));
    b.Children().Append(TB(L"改行", 13, true, 0.8));
    b.Children().Append(RcCard({RcRow(L"改行の統一", L"チェックアウト・コミットのときの 改行の扱い。Windows と Mac が混ざるチームは LF に統一が安全です", eolChoice->cb),
                                RcRow(L".bat と .cmd は CRLF", L"バッチファイルは CRLF でないと 動かないことがあります", batSw),
                                RcRow(L".sh は LF", L"シェルスクリプトは CRLF だと 動かなくなります", shSw)}));
    b.Children().Append(TB(L"バイナリとして扱う拡張子", 13, true, 0.8));
    b.Children().Append(RcCard({RcRow(L"拡張子", L"文字として比べたり 改行を変えたりしません。空白で区切って書きます", binBox)}));
    b.Children().Append(TB(L"大きなファイル（Git LFS）", 13, true, 0.8));
    b.Children().Append(RcNote(L"LFS にすると 本体は別の場所に置かれ リポジトリが重くなりません。あとから入れても 過去のコミットの分は 軽くなりません。"));
    Ctl::Grid grid;
    grid.ColumnSpacing(8);
    for (int i = 0; i < 3; ++i) AddCol(grid, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
    size_t n = sizeof(kLfsPresets) / sizeof(kLfsPresets[0]);
    for (size_t i = 0; i < (n + 2) / 3; ++i) AddRow(grid, true);
    std::vector<std::string> shown;
    for (size_t i = 0; i < n; ++i) {
      Ctl::CheckBox cb;
      cb.Content(box_value(W(std::string(".") + kLfsPresets[i])));
      bool on = std::find(at.lfs.begin(), at.lfs.end(), kLfsPresets[i]) != at.lfs.end();
      cb.IsChecked(on);
      Ctl::Grid::SetColumn(cb, (int)(i % 3));
      Ctl::Grid::SetRow(cb, (int)(i / 3));
      grid.Children().Append(cb);
      lfsBoxes.push_back({kLfsPresets[i], cb});
      shown.push_back(kLfsPresets[i]);
    }
    b.Children().Append(RcCard({grid}));
    std::vector<std::string> others;
    for (const auto& e : at.lfs) if (std::find(shown.begin(), shown.end(), e) == shown.end()) others.push_back(e);
    lfsOther.Header(box_value(L"そのほかの拡張子（空白で区切る）"));
    lfsOther.Text(W(JoinExts(others)));
    b.Children().Append(lfsOther);
    tab(L"改行・大きなファイル", b);
  }

  showTab(0);
  d.Content(pv);
  auto r = co_await d.ShowAsync();
  if (r != Ctl::ContentDialogResult::Primary) co_return;
  if (G.cur < 0 || CurW() != repo) co_return;  // 開いているリポジトリが 変わっていたら 何もしない

  // ---- 書き出す
  std::string report;
  {  // .gitignore
    kg::IgnoreState st;
    for (const auto& tb : tplBoxes) if (tb.second.IsChecked().Value()) st.templates.insert(tb.first);
    std::string cu = kgit::ToUtf8(std::wstring(customBox.Text()));
    std::string cur;
    for (char ch : cu + std::string(1, 10)) {
      if (ch == 10 || ch == 13) { std::string t = kgit::Trim(cur); if (!t.empty()) st.custom.push_back(t); cur.clear(); }
      else cur.push_back(ch);
    }
    int lines = 0;
    if (kg::WriteIgnore(repo, st, &lines)) report += ".gitignore を更新しました（" + std::to_string(lines) + " 行）\n";
  }
  {  // .editorconfig
    ApplyEcProps(*ec, "*", globalProps);
    for (const auto& s : secs) {
      if (s->removed) ec->RemoveSection(s->glob);
      else ApplyEcProps(*ec, s->glob, s->props);
    }
    bool anySection = !ec->Sections().empty();
    if ((ec->existed() || anySection) && ec->Save(ecPath)) report += ".editorconfig を更新しました\n";
  }
  bool needLfs = false;
  {  // .gitattributes
    kg::AttrState st;
    st.eol = atoi(eolChoice->Value().c_str());
    st.batCrlf = batSw.IsOn();
    st.shLf = shSw.IsOn();
    st.binary = ParseExts(kgit::ToUtf8(std::wstring(binBox.Text())));
    for (const auto& lb : lfsBoxes) if (lb.second.IsChecked().Value()) st.lfs.push_back(lb.first);
    for (const auto& e : ParseExts(kgit::ToUtf8(std::wstring(lfsOther.Text())))) if (std::find(st.lfs.begin(), st.lfs.end(), e) == st.lfs.end()) st.lfs.push_back(e);
    needLfs = !st.lfs.empty();
    if (kg::WriteAttrs(repo, st)) report += ".gitattributes を更新しました\n";
  }
  if (report.empty()) { SetStatus("設定は 変わりませんでした"); co_return; }
  SetStatus(kgit::Trim(report));
  if (needLfs) {
    int gen = G.gen;
    auto res = std::make_shared<GitResult>();
    Bg([=] {
         *res = kgit::RunGit(repo, {"lfs", "install", "--local"});
       },
       [=] {
         if (gen != G.gen) return;
         if (!res->ok()) Message("Git LFS を使えるようにできませんでした", "Git LFS が入っていないようです。https://git-lfs.com から入れてください。入れるまで LFS の指定は 効きません。\n\n" + res->err);
       });
  }
  LoadCur(true);
  ApplyIgnoreToTracked();  // .gitignore に合うのに 追跡されているファイルがあれば 外すか 尋ねる
  } catch (winrt::hresult_error const& e) {
    std::ofstream f(std::string(getenv("TEMP")) + "/kgit_rc.log", std::ios::app);
    f << std::hex << (unsigned)e.code() << " " << kgit::ToUtf8(std::wstring(e.message())) << std::endl;
    Message("設定を開けませんでした", kgit::ToUtf8(std::wstring(e.message())));
  }
}

// ---------------------------------------------------------------- 設定
static fire_and_forget ShowSettings() {
  Ctl::ContentDialog d;
  d.XamlRoot(G.root.XamlRoot());
  d.Title(box_value(L"設定"));
  d.CloseButtonText(L"閉じる");
  Ctl::StackPanel p;
  p.Spacing(18);
  p.Width(490);
  // 1 行：左に「題と説明」、右に「操作する部品」
  auto settingRow = [](const wchar_t* title0, const wchar_t* desc0, UIElement ctl) {
    std::wstring title = Tr(title0), desc = Tr(desc0);
    Ctl::Grid g;
    g.Padding(ThicknessHelper::FromLengths(16, 12, 16, 12));
    g.ColumnSpacing(16);
    AddCol(g, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
    AddCol(g, GridLengthHelper::Auto());
    Ctl::StackPanel t;
    t.Spacing(2);
    t.VerticalAlignment(VerticalAlignment::Center);
    t.Children().Append(TB(title, 14));
    if (!desc.empty()) {
      auto s = TB(desc, 12, false, 0.6);
      s.TextWrapping(TextWrapping::Wrap);
      s.TextTrimming(TextTrimming::None);
      t.Children().Append(s);
    }
    Ctl::Grid::SetColumn(t, 0);
    g.Children().Append(t);
    ctl.as<FrameworkElement>().VerticalAlignment(VerticalAlignment::Center);
    Ctl::Grid::SetColumn(ctl.as<FrameworkElement>(), 1);
    g.Children().Append(ctl);
    return g;
  };
  // 見出しと カード（行のあいだに 細い線）
  auto section = [&](const wchar_t* name, std::vector<UIElement> rows) {
    Ctl::StackPanel s;
    s.Spacing(6);
    auto h = TB(name, 13, true, 0.7);
    h.Margin(ThicknessHelper::FromLengths(4, 0, 0, 0));
    s.Children().Append(h);
    Ctl::Border card;
    card.CornerRadius(CornerRadiusHelper::FromUniformRadius(8));
    card.Background(Argb(16, 128, 128, 128));
    card.BorderBrush(Argb(40, 128, 128, 128));
    card.BorderThickness(ThicknessHelper::FromUniformLength(1));
    Ctl::StackPanel inner;
    for (size_t i = 0; i < rows.size(); ++i) {
      if (i) {
        Ctl::Border line;
        line.Height(1);
        line.Background(Argb(36, 128, 128, 128));
        inner.Children().Append(line);
      }
      inner.Children().Append(rows[i]);
    }
    card.Child(inner);
    s.Children().Append(card);
    p.Children().Append(s);
  };
  auto combo = [](std::vector<std::wstring> items, int sel) {
    Ctl::ComboBox c;
    c.MinWidth(180);
    for (auto& s : items) c.Items().Append(box_value(s));
    c.SelectedIndex(sel);
    return c;
  };
  auto toggle = [](bool on) {
    Ctl::ToggleSwitch t;
    t.OnContent(box_value(L""));
    t.OffContent(box_value(L""));
    t.MinWidth(0);
    t.IsOn(on);
    return t;
  };
  static const int kMin[] = {0, 1, 3, 5, 10, 15, 30, 60};
  int idx = 3;
  for (int i = 0; i < 8; ++i) if (kMin[i] == G.set.autoMinutes) idx = i;
  auto theme = combo({L"システムに合わせる", L"ライト", L"ダーク"}, G.set.theme);
  auto interval = combo({L"しない", L"1 分ごと", L"3 分ごと", L"5 分ごと", L"10 分ごと", L"15 分ごと", L"30 分ごと", L"60 分ごと"}, idx);
  auto autoPull = toggle(G.set.autoPull);
  auto startup = toggle(kg::IsStartupRegistered());
  auto fetchOpen = toggle(G.set.fetchOnOpen);
  auto notify = toggle(G.set.notify);
  auto avatars = toggle(G.set.avatars);
  auto stageAll = toggle(G.set.stageAllIfEmpty);
  auto pullMode = combo({L"早送りだけ（安全）", L"リベース", L"マージ"}, G.set.pullMode);

  auto accent = combo({kAccents[0].name, kAccents[1].name, kAccents[2].name, kAccents[3].name, kAccents[4].name, kAccents[5].name, kAccents[6].name,
                       kAccents[7].name, kAccents[8].name, kAccents[9].name, kAccents[10].name, kAccents[11].name, kAccents[12].name}, G.set.accent);
  auto backdrop = combo({L"Mica（既定）", L"Mica Alt（濃い）", L"アクリル（すりガラス）", L"なし（単色）"}, G.set.backdrop);
  auto lang = combo({L"日本語", L"English"}, G.set.lang);
  section(L"外観", {settingRow(L"言語", L"表示の言語です（変えたら 再起動すると 全体に反映されます）", lang), settingRow(L"テーマ", L"", theme), settingRow(L"アクセントカラー", L"ボタンや選択の色です", accent),
                    settingRow(L"背景の素材", L"ウィンドウの背景の質感です", backdrop)});
  section(L"自動の同期", {
    settingRow(L"自動 フェッチ の間隔", L"アプリを開いている間 リモートの新しい変更を確かめます", interval),
    settingRow(L"自動で プル する", L"手元に変更がなく 早送りできるときだけ 取り込みます", autoPull),
    settingRow(L"リポジトリを開いたとき フェッチ する", L"", fetchOpen),
    settingRow(L"Windows の起動時にも 同期する", L"バックグラウンドで フェッチ と プル をします", startup)});
  // 同期するリポジトリ
  std::vector<Ctl::CheckBox> checks;
  {
    Ctl::StackPanel rl;
    rl.Spacing(2);
    for (const auto& r : G.set.repos) {
      Ctl::CheckBox c;
      Ctl::StackPanel sp;
      sp.Orientation(Ctl::Orientation::Horizontal);
      sp.Spacing(10);
      sp.Children().Append(TB(W(kg::BaseName(r.path)), 14));
      sp.Children().Append(TB(W(r.path), 11, false, 0.5));
      c.Content(sp);
      c.IsChecked(r.autoSync);
      rl.Children().Append(c);
      checks.push_back(c);
    }
    if (G.set.repos.empty()) rl.Children().Append(TB(L"リポジトリがありません", 12, false, 0.6));
    Ctl::ScrollViewer rsv;
    rsv.MaxHeight(150);
    rsv.Content(rl);
    Ctl::Grid g;
    g.Padding(ThicknessHelper::FromLengths(16, 12, 16, 12));
    Ctl::StackPanel box;
    box.Spacing(6);
    box.Children().Append(TB(L"自動で同期するリポジトリ", 14));
    box.Children().Append(rsv);
    g.Children().Append(box);
    section(L"同期するリポジトリ", {g});
  }
  section(L"コミットと プル", {
    settingRow(L"ステージが空のとき すべてを対象にする", L"チェックがひとつもなくても コミットを押せば 変更すべてを入れます", stageAll),
    settingRow(L"手動の プル のしかた", L"", pullMode)});
  section(L"表示", {settingRow(L"コミットした人のアイコン", L"メールアドレスから GitHub / Gravatar へ問い合わせて 取ってきます", avatars)});
  section(L"通知", {settingRow(L"だれかの プッシュ を ためる", L"ツールバーのベルに 未読の数を出します", notify)});
  {
    Ctl::Button chg;
    chg.Content(box_value(L"変更…"));
    auto path = TB(W(DefaultCloneDir()), 12, false, 0.7);
    path.TextTrimming(TextTrimming::CharacterEllipsis);
    path.MaxWidth(150);
    chg.Click([path](auto&&, auto&&) {
      std::string dir = PickFolder();
      if (dir.empty()) return;
      G.set.cloneDir = dir;
      path.Text(W(dir));
      SaveSettingsAsync();
    });
    Ctl::StackPanel c;
    c.Orientation(Ctl::Orientation::Horizontal);
    c.Spacing(10);
    c.Children().Append(path);
    c.Children().Append(chg);
    section(L"クローン", {settingRow(L"クローンの置き場所", L"リモートからクローンするとき 最初に入る場所です", c)});
  }
  {
    Ctl::Button wipe;
    wipe.Content(box_value(L"削除して やり直す…"));
    wipe.Click([d](auto&&, auto&&) { g_wipeRequested = true; d.Hide(); });
    section(L"ユーザー データ", {settingRow(L"ユーザー データを削除", L"設定・サインイン・通知を消して 初回起動の状態から やり直します（リポジトリのフォルダーは消えません）", wipe)});
  }
  Ctl::ScrollViewer sv;
  sv.MaxHeight(560);
  sv.Content(p);
  d.Content(sv);
  co_await d.ShowAsync();
  if (g_wipeRequested) {
    g_wipeRequested = false;
    Confirm("ユーザー データを削除しますか？", "設定・GitHub のサインイン・通知を すべて消して KGit を起動し直します。リポジトリのフォルダーは 消えません。", "削除して 起動し直す", [] { WipeUserData(); });
    co_return;
  }
  G.set.theme = theme.SelectedIndex();
  G.set.lang = std::max(0, lang.SelectedIndex());
  G.set.accent = std::max(0, accent.SelectedIndex());
  G.set.backdrop = std::max(0, backdrop.SelectedIndex());
  G.set.autoMinutes = kMin[std::clamp(interval.SelectedIndex(), 0, 7)];
  G.set.autoPull = autoPull.IsOn();
  G.set.fetchOnOpen = fetchOpen.IsOn();
  G.set.notify = notify.IsOn();
  if (g_bell) g_bell.Visibility(G.set.notify ? Visibility::Visible : Visibility::Collapsed);
  { bool was = G.set.avatars; G.set.avatars = avatars.IsOn(); if (was != G.set.avatars) RebuildHistory(); }
  G.set.stageAllIfEmpty = stageAll.IsOn();
  G.set.pullMode = std::max(0, pullMode.SelectedIndex());
  for (size_t i = 0; i < checks.size() && i < G.set.repos.size(); ++i) G.set.repos[i].autoSync = checks[i].IsChecked().Value();
  if (startup.IsOn() != kg::IsStartupRegistered()) kg::SetStartupRegistered(startup.IsOn());
  ApplyCaptionTheme();
  ApplyAppearance();
  ResetAutoTimer();
  SaveSettingsAsync();
}

// ---------------------------------------------------------------- フォルダーのドラッグ＆ドロップ
static fire_and_forget OnDrop(DragEventArgs e) {
  auto def = e.GetDeferral();
  if (e.DataView().Contains(DT::StandardDataFormats::StorageItems())) {
    auto items = co_await e.DataView().GetStorageItemsAsync();
    for (auto const& it : items) {
      if (it.IsOfType(winrt::Windows::Storage::StorageItemTypes::Folder)) AddRepo(kgit::ToUtf8(std::wstring(it.Path())));
    }
  }
  def.Complete();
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

static Ctl::TextBox SearchBox(const wchar_t* hint) {
  Ctl::TextBox t;
  t.PlaceholderText(hint);
  t.Margin(ThicknessHelper::FromLengths(0, 4, 0, 4));
  return t;
}

static void Accel(Ctl::Grid root, winrt::Windows::System::VirtualKey key, winrt::Windows::System::VirtualKeyModifiers mod, std::function<void()> fn) {
  Inp::KeyboardAccelerator a;
  a.Key(key);
  a.Modifiers(mod);
  a.Invoked([fn](auto&&, Inp::KeyboardAcceleratorInvokedEventArgs const& e) { fn(); e.Handled(true); });
  root.KeyboardAccelerators().Append(a);
}

// ---------------------------------------------------------------- ファイルの読み書きと、画面の文字との変換
static bool ValidUtf8Bytes(const std::string& s) {
  return s.empty() || MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, s.data(), (int)s.size(), nullptr, 0) > 0;
}

// 0 成功、1 読めない、2 UTF-8 ではない、3 大きすぎる
static int ReadUtf8File(const std::wstring& path, std::string& text, bool& bom) {
  std::ifstream in(path, std::ios::binary);
  if (!in) return 1;
  std::stringstream ss;
  ss << in.rdbuf();
  text = ss.str();
  if (text.size() > 2u * 1024 * 1024) return 3;
  bom = text.size() >= 3 && (uint8_t)text[0] == 0xEF && (uint8_t)text[1] == 0xBB && (uint8_t)text[2] == 0xBF;
  if (bom) text.erase(0, 3);
  return ValidUtf8Bytes(text) ? 0 : 2;
}

static bool WriteFileBytes(const std::wstring& path, const std::string& bytes) {
  std::wstring tmp = path + L".kgit.tmp";
  {
    std::ofstream o(tmp, std::ios::binary | std::ios::trunc);
    if (!o) return false;
    o.write(bytes.data(), (std::streamsize)bytes.size());
    if (!o) return false;
  }
  return MoveFileExW(tmp.c_str(), path.c_str(), MOVEFILE_REPLACE_EXISTING) != 0;
}

static std::wstring FullPath(const std::string& rel) {
  std::wstring p = CurW() + L"\\" + W(rel);
  for (auto& c : p) if (c == L'/') c = L'\\';
  return p;
}

// TextBox の改行は \r。ファイルの改行（CRLF か LF）と、行き来させる
static std::wstring ToUi(const std::string& utf8) {
  std::wstring w = W(utf8), o;
  o.reserve(w.size());
  for (size_t i = 0; i < w.size(); ++i) {
    if (w[i] == L'\r' && i + 1 < w.size() && w[i + 1] == L'\n') { o += L'\r'; ++i; }
    else if (w[i] == L'\n') o += L'\r';
    else o += w[i];
  }
  return o;
}

static std::string FromUi(const std::wstring& w, const std::string& eol, bool finalEol) {
  std::string u = kgit::ToUtf8(w), o;
  o.reserve(u.size() + u.size() / 20);
  for (size_t i = 0; i < u.size(); ++i) {
    if (u[i] == '\r' && i + 1 < u.size() && u[i + 1] == '\n') ++i;
    if (u[i] == '\r' || u[i] == '\n') o += eol; else o += u[i];
  }
  if (finalEol && !o.empty() && o.compare(o.size() - eol.size(), eol.size(), eol) != 0) o += eol;
  return o;
}

static std::string DetectEol(const std::string& t) { return t.find("\r\n") != std::string::npos ? "\r\n" : "\n"; }

// ---------------------------------------------------------------- 右の欄の切り替え（差分・競合の解決・直接編集）
static void SetPane(int mode) {
  G.paneMode = mode;
  if (G.binPane) G.binPane.Visibility(Visibility::Collapsed);
  bool diff = mode == 0, res = mode == 1, edit = mode == 2;
  G.resolver.Visibility(res ? Visibility::Visible : Visibility::Collapsed);
  G.dhead.Visibility(res ? Visibility::Collapsed : Visibility::Visible);
  g_diff.lv.Visibility(diff ? Visibility::Visible : Visibility::Collapsed);
  // 何かを選んでいるあいだは「選んでください」を出さない（読み込み中・プレビュー中に一瞬出る不具合の元）
  G.dEmpty.Visibility(diff && G.diffLines.empty() && G.selPath.empty() && G.selHash.empty() ? Visibility::Visible : Visibility::Collapsed);
  if (G.cfilesPane) G.cfilesPane.Visibility(diff && g_commitMode ? Visibility::Visible : Visibility::Collapsed);
  g_diff.lv.Margin(ThicknessHelper::FromLengths(diff && g_commitMode ? 284 : 0, 0, 0, 0));
  G.editor.Visibility(edit ? Visibility::Visible : Visibility::Collapsed);
  G.wsBtn.Visibility(diff ? Visibility::Visible : Visibility::Collapsed);
  G.sbsBtn.Visibility(diff ? Visibility::Visible : Visibility::Collapsed);
  G.editBtn.Visibility(diff && G.editable ? Visibility::Visible : Visibility::Collapsed);
  G.saveBtn.Visibility(edit || (diff && !G.pend.empty()) ? Visibility::Visible : Visibility::Collapsed);
  G.closeEditBtn.Visibility(edit ? Visibility::Visible : Visibility::Collapsed);
}

static void LeaveSpecial() { SetPane(0); }
static void UpdateSaveBtn() { G.saveBtn.Visibility(G.paneMode == 2 || (G.paneMode == 0 && !G.pend.empty()) ? Visibility::Visible : Visibility::Collapsed); }

// 直接編集の欄の色づけ（RichEditBox の文字に 色を付ける。/* */ は行をまたいで追う）
static std::wstring g_editColored;
static std::wstring EditText() {
  winrt::hstring h;
  G.editBox.Document().GetText(winrt::Microsoft::UI::Text::TextGetOptions::None, h);
  std::wstring t = h.c_str();
  if (!t.empty() && t.back() == L'\r') t.pop_back();  // RichEditBox は 末尾に 改行を 1 つ 足して返す
  return t;
}
static void ColorizeEditor() {
  std::wstring t = EditText();
  g_editColored = t;
  size_t n = t.size();
  if (n > 300000) return;  // 大きすぎるファイルは 色を付けない（重くなる）
  auto doc = G.editBox.Document();
  auto rgb = [](uint32_t v) { return winrt::Windows::UI::ColorHelper::FromArgb(255, (uint8_t)(v >> 16), (uint8_t)(v >> 8), (uint8_t)v); };
  doc.BatchDisplayUpdates();
  doc.GetRange(0, (int32_t)n + 1).CharacterFormat().ForegroundColor(IsDarkEffective() ? rgb(0xdcdcdc) : rgb(0x1e1e1e));
  bool inBlock = false;
  size_t pos = 0;
  while (pos <= n) {
    size_t e = t.find(L'\r', pos);
    if (e == std::wstring::npos) e = n;
    std::wstring line = t.substr(pos, e - pos);
    TokenizeLine(line, &inBlock, [&](size_t a, size_t b, syn::K k) { doc.GetRange((int32_t)(pos + a), (int32_t)(pos + b)).CharacterFormat().ForegroundColor(rgb(SynRgb(k))); });
    pos = e + 1;
  }
  doc.ApplyDisplayUpdates();
}

static void OpenEditor() {
  if (G.cur < 0 || G.selPath.empty() || !G.editable) return;
  if (!G.pend.empty()) { if (SaveInlineNow()) SetStatus("書き換えた行を保存しました"); else G.pend.clear(); }  // 1 段目で書き換えた行を 先に書き戻す
  std::wstring full = FullPath(G.selPath);
  std::string rel = G.selPath;
  int gen = G.gen;
  auto text = std::make_shared<std::string>();
  auto bom = std::make_shared<bool>(false);
  auto st = std::make_shared<int>(0);
  Bg([=] { *st = ReadUtf8File(full, *text, *bom); },
     [=] {
       if (gen != G.gen || rel != G.selPath) return;
       if (*st == 1) { SetStatus("ファイルを読めませんでした", true); return; }
       if (*st == 2) { Message("直接編集できません", "このファイルは UTF-8 ではありません。先に「文字コード・改行をそろえる」で UTF-8 に変換してください。"); return; }
       if (*st == 3) { Message("直接編集できません", "ファイルが大きすぎます（2MB まで）。エディターで開いてください。"); return; }
       G.editEol = DetectEol(*text);
       G.editBom = *bom;
       G.diffTitle.Text(H(rel + "（編集中）"));
       G.diffAdd.Text(L"");
       G.diffDel.Text(L"");
       SetPane(2);
       G.editBox.Document().SetText(winrt::Microsoft::UI::Text::TextSetOptions::None, winrt::hstring(ToUi(*text)));
       ColorizeEditor();
       G.editBox.Document().Selection().SetRange(0, 0);
       G.editBox.Focus(FocusState::Programmatic);
     });
}

// 差分の上で書き換えた行を、ファイルに書き戻す（行数は変わらない。改行・BOM は、元のまま）
static bool SaveInlineNow() {
  if (G.pend.empty() || G.pendPath.empty()) return true;
  std::wstring full = FullPath(G.pendPath);
  std::string text;
  bool bom = false;
  if (ReadUtf8File(full, text, bom) != 0) return false;
  std::string out;
  size_t pos = 0;
  int no = 1;
  while (pos < text.size()) {
    size_t e = text.find('\n', pos);
    size_t end = e == std::string::npos ? text.size() : e;
    size_t cr = (end > pos && text[end - 1] == '\n') ? 1 : 0;
    auto it = G.pend.find(no);
    if (it != G.pend.end()) out += it->second; else out.append(text, pos, end - cr - pos);
    out.append(text, end - cr, (e == std::string::npos ? end : e + 1) - (end - cr));
    pos = e == std::string::npos ? text.size() : e + 1;
    ++no;
  }
  if (bom) out = "\xEF\xBB\xBF" + out;
  if (!WriteFileBytes(full, out)) return false;
  G.pend.clear();
  return true;
}

static void SaveEditor() {
  if (G.paneMode == 0 && !G.pend.empty()) {
    if (!SaveInlineNow()) { Message("保存できませんでした", "ファイルを書き込めませんでした。別のアプリで開いていないか確かめてください。"); return; }
    SetStatus("保存しました");
    UpdateSaveBtn();
    if (G.lastDiff) G.lastDiff();
    LoadCur(true);
    return;
  }
  if (G.paneMode != 2 || G.selPath.empty()) return;
  std::wstring full = FullPath(G.selPath);
  std::string bytes = FromUi(EditText(), G.editEol, true);
  if (G.editBom) bytes = "\xEF\xBB\xBF" + bytes;
  int gen = G.gen;
  auto ok = std::make_shared<bool>(false);
  Bg([=] { *ok = WriteFileBytes(full, bytes); },
     [=] {
       if (!*ok) { Message("保存できませんでした", "ファイルを書き込めませんでした。別のアプリで開いていないか確かめてください。"); return; }
       SetStatus("保存しました");
       if (gen != G.gen) return;
       if (G.lastDiff) G.lastDiff(); else LeaveSpecial();
       LoadCur(true);
     });
}

// ---------------------------------------------------------------- 競合の解決エディター
struct MSeg {
  bool conflict = false;
  std::string text;                  // 競合のない部分
  std::string ours, theirs, base;    // 競合の、手元・相手・共通の祖先（diff3 のとき）
  std::string oursLabel, theirsLabel;
  int choice = 0;                    // 0 未解決、1 手元、2 相手、3 手元→相手、4 相手→手元、5 手で編集
  std::string result;
};

static std::vector<std::string> LinesKeep(const std::string& s) {
  std::vector<std::string> v;
  size_t p = 0;
  while (p < s.size()) {
    size_t e = s.find('\n', p);
    if (e == std::string::npos) { v.push_back(s.substr(p)); break; }
    v.push_back(s.substr(p, e - p + 1));
    p = e + 1;
  }
  return v;
}

static std::string StripEol(std::string l) {
  while (!l.empty() && (l.back() == '\n' || l.back() == '\r')) l.pop_back();
  return l;
}

// 競合マーカー（<<<<<<< ======= >>>>>>>）を、ブロックに分ける。壊れていたり、競合がなければ false
static bool ParseConflicts(const std::string& text, std::vector<MSeg>& out) {
  int state = 0, n = 0;  // 0 普通、1 手元、2 祖先、3 相手
  std::string normal;
  MSeg cf;
  for (const auto& line : LinesKeep(text)) {
    std::string t = StripEol(line);
    if (state == 0) {
      if (t.rfind("<<<<<<<", 0) == 0) {
        if (!normal.empty()) { MSeg s; s.text = normal; out.push_back(s); normal.clear(); }
        cf = MSeg();
        cf.conflict = true;
        cf.oursLabel = kgit::Trim(t.substr(7));
        state = 1;
      } else normal += line;
    } else if (state == 1 || state == 2) {
      if (state == 1 && t.rfind("|||||||", 0) == 0) state = 2;
      else if (t == "=======") state = 3;
      else (state == 1 ? cf.ours : cf.base) += line;
    } else {
      if (t.rfind(">>>>>>>", 0) == 0) { cf.theirsLabel = kgit::Trim(t.substr(7)); out.push_back(cf); ++n; state = 0; }
      else cf.theirs += line;
    }
  }
  if (state != 0) return false;
  if (!normal.empty()) { MSeg s; s.text = normal; out.push_back(s); }
  return n > 0;
}

static Ctl::TextBlock Mono(const std::wstring& t, double size = 12.5) {
  Ctl::TextBlock b;
  b.Text(t);
  b.FontFamily(Media::FontFamily(L"Consolas"));
  b.FontSize(size);
  b.TextWrapping(TextWrapping::Wrap);
  b.IsTextSelectionEnabled(true);
  return b;
}

// 競合のない部分は、競合のすぐ近くの数行だけ見せる（残りは「⋯ n 行」）
static UIElement ContextView(const std::string& text, bool first, bool last) {
  auto lines = LinesKeep(text);
  const size_t keep = 3;
  std::wstring out;
  auto add = [&](size_t a, size_t b) { for (size_t i = a; i < b; ++i) out += W(StripEol(lines[i])) + L"\r"; };
  if (first && last) add(0, lines.size());
  else if (first) { if (lines.size() > keep) { out += L"⋯ " + std::to_wstring(lines.size() - keep) + L" 行\r"; add(lines.size() - keep, lines.size()); } else add(0, lines.size()); }
  else if (last) { add(0, std::min(keep, lines.size())); if (lines.size() > keep) out += L"⋯ " + std::to_wstring(lines.size() - keep) + L" 行\r"; }
  else if (lines.size() > keep * 2) { add(0, keep); out += L"⋯ " + std::to_wstring(lines.size() - keep * 2) + L" 行\r"; add(lines.size() - keep, lines.size()); }
  else add(0, lines.size());
  if (!out.empty()) out.pop_back();
  auto t = Mono(out, 12);
  t.Opacity(0.55);
  t.IsTextSelectionEnabled(false);
  t.Margin(ThicknessHelper::FromLengths(8, 0, 8, 0));
  return t;
}

static UIElement SidePanel(const std::wstring& label, const std::string& text, uint8_t r, uint8_t g, uint8_t b) {
  Ctl::Border bd;
  bd.CornerRadius(CornerRadiusHelper::FromUniformRadius(6));
  bd.Padding(ThicknessHelper::FromLengths(10, 8, 10, 8));
  bd.Background(Argb(34, r, g, b));
  bd.BorderBrush(Argb(120, r, g, b));
  bd.BorderThickness(ThicknessHelper::FromLengths(3, 0, 0, 0));
  Ctl::StackPanel sp;
  sp.Spacing(4);
  auto h = TB(label, 12, true);
  h.Foreground(Argb(255, r, g, b));
  sp.Children().Append(h);
  std::wstring ui = ToUi(text);
  if (!ui.empty() && ui.back() == L'\r') ui.pop_back();
  auto body = Mono(ui.empty() ? L"（空）" : ui);
  if (ui.empty()) body.Opacity(0.5);
  sp.Children().Append(body);
  bd.Child(sp);
  return bd;
}

static void OpenResolver(const FileChange& f) {
  if (G.cur < 0) return;
  G.selPath = f.path;
  G.selHash.clear();
  G.editable = false;
  int gen = G.gen;
  std::wstring full = FullPath(f.path);
  std::string rel = f.path;
  auto text = std::make_shared<std::string>();
  auto bom = std::make_shared<bool>(false);
  auto st = std::make_shared<int>(0);
  auto segs = std::make_shared<std::vector<MSeg>>();
  Bg([=] {
       *st = ReadUtf8File(full, *text, *bom);
       if (*st == 0 && !ParseConflicts(*text, *segs)) *st = 4;
     },
     [=] {
       if (gen != G.gen || rel != G.selPath) return;
       if (*st != 0) {
         SetStatus(*st == 4 ? "この競合は マーカーがありません（削除と変更の食い違いなど）。右クリックで 手元か相手を選んでください" :
                              "この競合は 画面では解決できません（UTF-8 ではないか 大きすぎます）。右クリックで 手元か相手を選んでください", true);
         OpenChangeDiff(f);
         return;
       }
       std::string eol = DetectEol(*text);
       bool hasBom = *bom;
       int total = 0;
       for (const auto& s : *segs) if (s.conflict) ++total;

       auto res = G.resolver;
       res.Children().Clear();
       res.RowDefinitions().Clear();
       AddRow(res, true);
       AddRow(res, false);
       AddRow(res, true);

       // 見出し
       Ctl::StackPanel head;
       head.Margin(ThicknessHelper::FromLengths(8, 8, 8, 8));
       head.Spacing(2);
       head.Children().Append(TB(W(rel) + L"　競合 " + std::to_wstring(total) + L" 件", 15, true));
       auto hint = TB(L"左（手元）と右（相手）を見比べて 採用するボタンを押してください。「結果」の欄は 直接書き換えられます。", 12, false, 0.65);
       hint.TextWrapping(TextWrapping::Wrap);
       hint.TextTrimming(TextTrimming::None);
       head.Children().Append(hint);
       Ctl::Grid::SetRow(head, 0);
       res.Children().Append(head);

       // 下の帯（未解決の数と、まとめての操作、保存）
       Ctl::Grid foot;
       foot.Margin(ThicknessHelper::FromLengths(8, 8, 8, 8));
       foot.ColumnSpacing(8);
       AddCol(foot, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
       AddCol(foot, GridLengthHelper::Auto());
       Ctl::TextBlock info = TB(L"", 13, true);
       Ctl::Grid::SetColumn(info, 0);
       foot.Children().Append(info);
       Ctl::StackPanel fb;
       fb.Orientation(Ctl::Orientation::Horizontal);
       fb.Spacing(8);
       Ctl::Button allOurs, allTheirs, cancel, save;
       allOurs.Content(IconText(L"\uE73E", L"すべて手元"));
       allTheirs.Content(IconText(L"\uE73E", L"すべて相手"));
       cancel.Content(IconText(L"\uE711", L"あとにする"));
       save.Content(IconText(L"\uE74E", L"保存して解決済みにする"));
       if (auto sty = ResStyle(L"AccentButtonStyle")) save.Style(sty);
       fb.Children().Append(allOurs);
       fb.Children().Append(allTheirs);
       fb.Children().Append(cancel);
       fb.Children().Append(save);
       Ctl::Grid::SetColumn(fb, 1);
       foot.Children().Append(fb);
       Ctl::Grid::SetRow(foot, 2);
       res.Children().Append(foot);

       auto refreshFoot = std::make_shared<std::function<void()>>();
       *refreshFoot = [=] {
         int un = 0;
         for (const auto& s : *segs) if (s.conflict && s.choice == 0) ++un;
         info.Text(un ? L"未解決 " + std::to_wstring(un) + L" 件" : L"すべて解決しました");
         save.IsEnabled(un == 0);
       };
       auto setters = std::make_shared<std::vector<std::function<void(int)>>>();

       // 本体（ブロックを順に並べる）
       Ctl::StackPanel list;
       list.Spacing(10);
       list.Margin(ThicknessHelper::FromLengths(8, 0, 8, 0));
       int ci = 0;
       for (size_t k = 0; k < segs->size(); ++k) {
         const MSeg& sg = (*segs)[k];
         if (!sg.conflict) { list.Children().Append(ContextView(sg.text, k == 0, k + 1 == segs->size())); continue; }
         ++ci;
         Ctl::StackPanel blk;
         blk.Spacing(8);
         Ctl::Grid hd;
         AddCol(hd, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
         AddCol(hd, GridLengthHelper::Auto());
         auto title = TB(L"競合 " + std::to_wstring(ci) + L" / " + std::to_wstring(total), 14, true);
         auto state = TB(L"未解決", 12, true);
         state.Foreground(Argb(255, 232, 160, 40));
         Ctl::Grid::SetColumn(state, 1);
         hd.Children().Append(title);
         hd.Children().Append(state);
         blk.Children().Append(hd);
         Ctl::Grid two;
         two.ColumnSpacing(8);
         AddCol(two, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
         AddCol(two, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
         auto left = SidePanel(L"手元（ours）" + (sg.oursLabel.empty() ? std::wstring() : L"  " + W(sg.oursLabel)), sg.ours, 60, 190, 100);
         auto right = SidePanel(L"相手（theirs）" + (sg.theirsLabel.empty() ? std::wstring() : L"  " + W(sg.theirsLabel)), sg.theirs, 76, 139, 245);
         Ctl::Grid::SetColumn(left.as<FrameworkElement>(), 0);
         Ctl::Grid::SetColumn(right.as<FrameworkElement>(), 1);
         two.Children().Append(left);
         two.Children().Append(right);
         blk.Children().Append(two);

         Ctl::TextBox box;
         box.Header(box_value(L"結果（直接書き換えられます）"));
         box.PlaceholderText(L"上のボタンで選ぶか ここに直接書いてください");
         box.AcceptsReturn(true);
         box.TextWrapping(TextWrapping::NoWrap);
         box.FontFamily(Media::FontFamily(L"Consolas"));
         box.FontSize(12.5);
         box.MinHeight(56);
         box.MaxHeight(260);
         box.IsSpellCheckEnabled(false);
         Ctl::ScrollViewer::SetHorizontalScrollBarVisibility(box, Ctl::ScrollBarVisibility::Auto);
         Ctl::ScrollViewer::SetVerticalScrollBarVisibility(box, Ctl::ScrollBarVisibility::Auto);
         auto prog = std::make_shared<bool>(false);
         auto apply = [=](int ch) {
           MSeg& s = (*segs)[k];
           s.choice = ch;
           s.result = ch == 1 ? s.ours : ch == 2 ? s.theirs : ch == 3 ? s.ours + s.theirs : s.theirs + s.ours;
           *prog = true;
           std::wstring ui = ToUi(s.result);
           if (!ui.empty() && ui.back() == L'\r') ui.pop_back();
           box.Text(ui);
           *prog = false;
           static const wchar_t* names[] = {L"未解決", L"手元を採用", L"相手を採用", L"両方（手元 → 相手）", L"両方（相手 → 手元）", L"手で編集"};
           state.Text(names[ch]);
           state.Foreground(Argb(255, 60, 190, 100));
           (*refreshFoot)();
         };
         box.TextChanged([=](auto&&, auto&&) {
           if (*prog) return;
           MSeg& s = (*segs)[k];
           s.choice = 5;
           s.result = FromUi(std::wstring(box.Text()), eol, true);
           state.Text(L"手で編集");
           state.Foreground(Argb(255, 60, 190, 100));
           (*refreshFoot)();
         });
         setters->push_back(apply);

         Ctl::StackPanel btns;
         btns.Orientation(Ctl::Orientation::Horizontal);
         btns.Spacing(8);
         const wchar_t* labels[4] = {L"手元を採用", L"相手を採用", L"両方（手元 → 相手）", L"両方（相手 → 手元）"};
         for (int c = 0; c < 4; ++c) {
           Ctl::Button b;
           b.Content(box_value(labels[c]));
           b.Click([apply, c](auto&&, auto&&) { apply(c + 1); });
           btns.Children().Append(b);
         }
         blk.Children().Append(btns);
         blk.Children().Append(box);
         list.Children().Append(Card(blk));
       }
       Ctl::ScrollViewer sv;
       sv.Content(list);
       Ctl::Grid::SetRow(sv, 1);
       res.Children().Append(sv);

       allOurs.Click([=](auto&&, auto&&) { for (auto& fn : *setters) fn(1); });
       allTheirs.Click([=](auto&&, auto&&) { for (auto& fn : *setters) fn(2); });
       cancel.Click([](auto&&, auto&&) { LeaveSpecial(); });
       save.Click([=](auto&&, auto&&) {
         std::string out;
         for (const auto& s : *segs) out += s.conflict ? s.result : s.text;
         if (hasBom) out = "\xEF\xBB\xBF" + out;
         auto ok = std::make_shared<bool>(false);
         Bg([=] { *ok = WriteFileBytes(full, out); },
            [=] {
              if (!*ok) { Message("保存できませんでした", "ファイルを書き込めませんでした。別のアプリで開いていないか確かめてください。"); return; }
              LeaveSpecial();
              G.selPath.clear();
              RunOp("解決済みにする", {{"add", "--", rel}});
            });
       });
       (*refreshFoot)();
       SetPane(1);
     });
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
  AddCol(bar, GridLengthHelper::Auto());
  AddCol(bar, GridLengthHelper::Auto());
  G.repoBtn = Ctl::DropDownButton();
  G.repoBtn.MinWidth(200);
  G.repoBtn.Content(TwoLine(L"\uE8F1", L"リポジトリ", L"選んでください"));
  Ctl::ToolTipService::SetToolTip(G.repoBtn, box_value(L"リポジトリの切り替え・追加"));
  Ctl::Grid::SetColumn(G.repoBtn, 0);
  bar.Children().Append(G.repoBtn);
  G.branchBtn = Ctl::DropDownButton();
  G.branchBtn.MinWidth(180);
  G.branchBtn.Content(TwoLine(L"\uE81E", L"ブランチ", L"—"));
  G.branchBtn.IsEnabled(false);
  Ctl::ToolTipService::SetToolTip(G.branchBtn, box_value(L"ブランチの切り替え・作成・マージ"));
  Ctl::Grid::SetColumn(G.branchBtn, 1);
  bar.Children().Append(G.branchBtn);
  G.syncBtn = Ctl::Button();
  if (auto s = ResStyle(L"DefaultButtonStyle")) G.syncBtn.Style(s);
  Ctl::StackPanel sc;
  sc.Orientation(Ctl::Orientation::Horizontal);
  sc.Spacing(10);
  G.syncIcon = Icon(L"", 18);
  sc.Children().Append(G.syncIcon);
  Ctl::StackPanel st2;
  G.syncMain = TB(L"フェッチ", 14, true);
  G.syncSub = TB(L"リモートを確認します", 12, false, 0.8);
  st2.Children().Append(G.syncMain);
  st2.Children().Append(G.syncSub);
  sc.Children().Append(st2);
  G.syncBtn.Content(sc);
  G.syncBtn.IsEnabled(false);
  G.syncBtn.Click([](auto&&, auto&&) { if (G.syncMode == 0) DoFetch(); else if (G.syncMode == 1) DoPull(); else DoPush(); });
  G.mainBtn = Ctl::Button();
  {
    Ctl::StackPanel st3;
    st3.Spacing(1);
    G.mainBtnMain = TB(L"main から取り込む", 14, true);
    st3.Children().Append(G.mainBtnMain);
    G.mainBtnSub = TB(L"main → ブランチ", 11, false, 0.8);
    st3.Children().Append(G.mainBtnSub);
    G.mainBtn.Content(st3);
  }
  G.mainBtn.Visibility(Visibility::Collapsed);
  Ctl::ToolTipService::SetToolTip(G.mainBtn, box_value(L"リモートの main を取ってきて このブランチへ merge します"));
  G.mainBtn.Click([](auto&&, auto&&) { DoMergeMain(); });
  G.toMainBtn = Ctl::Button();
  {
    Ctl::StackPanel st4;
    st4.Spacing(1);
    G.toMainMain = TB(L"main にマージ", 14, true);
    st4.Children().Append(G.toMainMain);
    G.toMainSub = TB(L"ブランチ → main", 11, false, 0.8);
    st4.Children().Append(G.toMainSub);
    G.toMainBtn.Content(st4);
  }
  G.toMainBtn.Visibility(Visibility::Collapsed);
  Ctl::ToolTipService::SetToolTip(G.toMainBtn, box_value(L"このブランチを プッシュ して main へ merge し main も プッシュ します（コミット済みの分）"));
  G.toMainBtn.Click([](auto&&, auto&&) { DoMergeToMain(); });
  Ctl::StackPanel syncRow;
  syncRow.Orientation(Ctl::Orientation::Horizontal);
  syncRow.Spacing(8);
  syncRow.Children().Append(G.syncBtn);
  syncRow.Children().Append(G.mainBtn);
  syncRow.Children().Append(G.toMainBtn);
  G.busyBar = Ctl::ProgressBar();
  G.busyBar.Height(3);
  G.busyBar.MinHeight(3);
  G.busyBar.Margin(ThicknessHelper::FromLengths(0, 3, 0, 0));
  G.busyBar.Visibility(Visibility::Collapsed);
  Ctl::StackPanel syncCol;
  syncCol.VerticalAlignment(VerticalAlignment::Center);
  syncCol.Children().Append(syncRow);
  syncCol.Children().Append(G.busyBar);
  Ctl::Grid::SetColumn(syncCol, 2);
  bar.Children().Append(syncCol);
  SetBusyUI(false);
  G.moreBtn = Ctl::Button();
  G.moreBtn.Content(Icon(L""));
  G.moreBtn.IsEnabled(false);
  Ctl::ToolTipService::SetToolTip(G.moreBtn, box_value(L"そのほかの操作（スタッシュ Web で開く ログなど）"));
  Ctl::Grid::SetColumn(G.moreBtn, 4);
  G.moreBtn.Visibility(Visibility::Collapsed);  // 中身は メニューバーへ移した
  bar.Children().Append(G.moreBtn);
  // 通知（ベル）：未読の数を 赤い丸で出す
  {
    g_bell = Ctl::Grid();
    Ctl::Button bellBtn;
    bellBtn.Content(Icon(L""));
    Ctl::ToolTipService::SetToolTip(bellBtn, box_value(L"通知（だれかの プッシュ など）"));
    bellBtn.Click([](auto&&, auto&&) { ShowNotes(); });
    g_bell.Children().Append(bellBtn);
    g_bellBadge = Ctl::Border();
    g_bellBadge.Background(Argb(255, 232, 70, 60));
    g_bellBadge.CornerRadius(CornerRadiusHelper::FromUniformRadius(8));
    g_bellBadge.Width(10);  // 数字は出さず 赤い点だけ
    g_bellBadge.Height(10);
    g_bellBadge.HorizontalAlignment(HorizontalAlignment::Right);
    g_bellBadge.VerticalAlignment(VerticalAlignment::Top);
    g_bellBadge.Margin(ThicknessHelper::FromLengths(0, 2, 2, 0));
    g_bellBadge.IsHitTestVisible(false);
    g_bellBadge.Visibility(Visibility::Collapsed);
    g_bell.Children().Append(g_bellBadge);
    LoadNotes();
    UpdateBell();
    g_bell.Visibility(G.set.notify ? Visibility::Visible : Visibility::Collapsed);
    Ctl::Grid::SetColumn(g_bell, 5);
    bar.Children().Append(g_bell);
  }
  Ctl::Button settings;
  settings.Content(Icon(L""));
  Ctl::ToolTipService::SetToolTip(settings, box_value(L"設定（Ctrl+,）"));
  settings.Click([](auto&&, auto&&) { ShowSettings(); });
  Ctl::Grid::SetColumn(settings, 6);
  bar.Children().Append(settings);
  Ctl::Grid::SetRow(bar, 0);
  root.Children().Append(bar);
  G.repoBtn.Click([](auto&&, auto&&) { ShowRepoPanel(); });
  G.moreBtn.Click([](auto&&, auto&&) { BuildMoreMenu(); { Ctl::Primitives::FlyoutShowOptions o; o.Placement(Ctl::Primitives::FlyoutPlacementMode::BottomEdgeAlignedLeft); G.moreBtn.Flyout().ShowAt(G.moreBtn, o); } });
  G.branchBtn.Click([](auto&&, auto&&) { BuildBranchMenu(); { Ctl::Primitives::FlyoutShowOptions o; o.Placement(Ctl::Primitives::FlyoutPlacementMode::BottomEdgeAlignedLeft); G.branchBtn.Flyout().ShowAt(G.branchBtn, o); } });

  // ---- 本体（左：変更/履歴、右：差分）
  Ctl::Grid body;
  body.Padding(ThicknessHelper::FromLengths(12, 0, 12, 0));
  body.ColumnSpacing(0);
  AddCol(body, GridLengthHelper::FromPixels(460));
  AddCol(body, GridLengthHelper::FromPixels(12));
  AddCol(body, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));

  Ctl::Grid left;
  AddRow(left, true);   // タブ
  AddRow(left, true);   // 競合の帯
  AddRow(left, false);  // 一覧
  G.tabs = Ctl::SelectorBar();
  {
    Ctl::SelectorBarItem a, b;
    a.Text(L"変更");
    a.Icon(Icon(L"", 14));
    b.Text(L"履歴");
    b.Icon(Icon(L"", 14));
    G.tabs.Items().Append(a);
    G.tabs.Items().Append(b);
  }
  G.tabs.SelectedItem(G.tabs.Items().GetAt(0));
  Ctl::Grid::SetRow(G.tabs, 0);
  left.Children().Append(G.tabs);

  G.banner = Ctl::InfoBar();
  G.banner.Severity(Ctl::InfoBarSeverity::Warning);
  G.banner.IsClosable(false);
  G.banner.IsOpen(false);
  G.banner.Margin(ThicknessHelper::FromLengths(0, 4, 0, 4));
  Ctl::Grid::SetRow(G.banner, 1);
  left.Children().Append(G.banner);

  g_changes.Init(CompactItemStyle(0, 8), true, true);
  g_changes.make = ChangeRow;
  g_changes.onSelect = [](int i) {
    if (i >= (int)G.cIdx.size() || G.cIdx[(size_t)i] < 0) return;
    const auto& f = G.data.status.files[(size_t)G.cIdx[(size_t)i]];
    if (f.conflicted) OpenResolver(f); else OpenChangeDiff(f);
  };
  g_history.Init(CompactItemStyle(0, 4), true);
  g_history.make = HistoryRow;
  g_history.onSelect = [](int i) {
    if (i >= (int)G.hIdx.size()) return;
    const auto& c = G.data.commits[(size_t)G.hIdx[(size_t)i]];
    OpenCommit(c.hash, c.subject);
  };
  G.cEmpty = EmptyState(L"\uE73E", L"変更はありません", L"", &G.cEmptyTitle, &G.cEmptySub);
  G.hEmpty = EmptyState(L"\uE81C", L"履歴がありません", L"最初のコミットを作ると ここに出ます");
  G.dEmpty = EmptyState(L"\uE8A5", L"差分を表示します", L"左の一覧から ファイルやコミットを選んでください");
  G.cEmpty.Visibility(Visibility::Collapsed);
  G.hEmpty.Visibility(Visibility::Collapsed);

  // 変更：絞り込みと「すべて」、一覧、コミット欄
  G.changesPane = Ctl::Grid();
  AddRow(G.changesPane, true);
  AddRow(G.changesPane, false);
  AddRow(G.changesPane, true);
  Ctl::Grid chead;
  chead.ColumnSpacing(8);
  AddCol(chead, GridLengthHelper::Auto());
  AddCol(chead, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  G.stageAll = Ctl::CheckBox();
  G.stageAll.Content(box_value(L"すべて"));
  G.stageAll.IsEnabled(false);
  G.stageAll.Click([](auto&&, auto&&) {
    if (G.stageAll.IsChecked().Value()) RunOp("すべてステージ", {{"add", "-A"}}, false);
    else RunOp("ステージを全部解除", {{"reset", "-q"}}, false);
  });
  Ctl::Grid::SetColumn(G.stageAll, 0);
  chead.Children().Append(G.stageAll);
  G.cSearch = SearchBox(L"ファイル名で絞り込み（Ctrl+F）");
  G.cSearch.TextChanged([](auto&&, auto&&) { G.cFilter = Lower(kgit::ToUtf8(std::wstring(G.cSearch.Text()))); RebuildChanges(); });
  Ctl::Grid::SetColumn(G.cSearch, 1);
  chead.Children().Append(G.cSearch);
  Ctl::Grid::SetRow(chead, 0);
  G.changesPane.Children().Append(chead);
  Ctl::Grid::SetRow(g_changes.lv, 1);
  G.changesPane.Children().Append(g_changes.lv);
  Ctl::Grid::SetRow(G.cEmpty, 1);
  G.changesPane.Children().Append(G.cEmpty);
  Ctl::StackPanel cp;
  cp.Spacing(6);
  cp.Padding(ThicknessHelper::FromLengths(0, 8, 0, 8));
  G.summary = Ctl::TextBox();
  G.summary.PlaceholderText(Tr(L"コミット タイトル"));
  G.body = Ctl::TextBox();
  G.body.PlaceholderText(Tr(L"説明"));
  G.body.AcceptsReturn(true);
  G.body.TextWrapping(TextWrapping::Wrap);
  G.body.MinHeight(88);
  G.body.MaxHeight(200);
  for (auto tb : {G.summary, G.body}) {
    tb.BorderBrush(Argb(110, 128, 128, 128));
    tb.BorderThickness(ThicknessHelper::FromUniformLength(1));
    tb.CornerRadius(CornerRadiusHelper::FromUniformRadius(6));
  }
  G.amend = Ctl::CheckBox();
  G.amend.Content(box_value(Tr(L"直前のコミットを修正する（amend）")));
  G.amend.Click([](auto&&, auto&&) { Refresh(); });
  Ctl::Grid btns;
  btns.ColumnSpacing(8);
  AddCol(btns, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  AddCol(btns, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  AddCol(btns, GridLengthHelper::Auto());
  G.commitBtn = Ctl::Button();
  {
    Ctl::StackPanel sp;
    sp.Orientation(Ctl::Orientation::Horizontal);
    sp.Spacing(8);
    sp.Children().Append(Icon(L"\uE73E", 14));
    G.commitText = TB(L"コミット", 14);
    sp.Children().Append(G.commitText);
    G.commitBtn.Content(sp);
  }
  G.commitBtn.HorizontalAlignment(HorizontalAlignment::Stretch);
  if (auto s = ResStyle(L"AccentButtonStyle")) G.commitBtn.Style(s);
  G.commitBtn.IsEnabled(false);
  Ctl::ToolTipService::SetToolTip(G.commitBtn, box_value(L"Ctrl+Enter"));
  G.commitBtn.Click([](auto&&, auto&&) { DoCommit(false); });
  G.commitPushBtn = Ctl::Button();
  G.commitPushBtn.Content(IconText(L"", L"コミットして プッシュ"));
  G.commitPushBtn.HorizontalAlignment(HorizontalAlignment::Stretch);
  G.commitPushBtn.IsEnabled(false);
  G.commitPushBtn.Click([](auto&&, auto&&) { g_mergeMode = false; DoCommit(true); });
  G.commitMergeBtn = Ctl::Button();
  G.commitMergeBtn.Content(IconText(L"\uE8AB", L"main にマージ"));
  G.commitMergeBtn.Visibility(Visibility::Collapsed);
  Ctl::ToolTipService::SetToolTip(G.commitMergeBtn, box_value(L"コミットして プッシュ したあと このブランチを main に取り込み main も プッシュ します（競合したときは 解決の案内が出ます）"));
  G.commitMergeBtn.Click([](auto&&, auto&&) {
    std::string br = G.data.status.branch, tg = DefaultBranchName();
    Confirm("コミットして プッシュ して " + tg + " にマージ",
            "1. 変更をコミットして「" + br + "」を プッシュ します。" + std::string(1, 10) + "2. " + tg + " を最新にして「" + br + "」を取り込みます。" + std::string(1, 10) + "3. " + tg + " を プッシュ して「" + br + "」へ戻ります。" + std::string(1, 10) + std::string(1, 10) + "競合したときは 途中で止まって 解決のしかたを案内します。",
            "実行する", [] { g_mergeMode = true; DoCommit(true); });
  });
  Ctl::Grid::SetColumn(G.commitBtn, 0);
  Ctl::Grid::SetColumn(G.commitPushBtn, 1);
  Ctl::Grid::SetColumn(G.commitMergeBtn, 2);
  btns.Children().Append(G.commitBtn);
  btns.Children().Append(G.commitPushBtn);
  btns.Children().Append(G.commitMergeBtn);
  cp.Children().Append(G.summary);
  cp.Children().Append(G.body);
  Ctl::Grid amendRow;
  AddCol(amendRow, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  AddCol(amendRow, GridLengthHelper::Auto());
  Ctl::Grid::SetColumn(G.amend, 0);
  amendRow.Children().Append(G.amend);
  G.counter = TB(L"0 / 72", 12, false, 0.65);
  Ctl::Grid::SetColumn(G.counter, 1);
  amendRow.Children().Append(G.counter);
  G.summary.TextChanged([](auto&&, auto&&) {
    int n = (int)std::wstring(G.summary.Text()).size();
    G.counter.Text(std::to_wstring(n) + L" / 72");
    G.counter.Opacity(n > 72 ? 1.0 : 0.65);
    if (n > 72) G.counter.Foreground(Argb(255, 232, 160, 40));
    else G.counter.ClearValue(Ctl::TextBlock::ForegroundProperty());
  });
  cp.Children().Append(amendRow);
  cp.Children().Append(btns);
  {  // コミットの直後に出る「Undo」（GitHub Desktop と同じ位置）
    g_undoBar = Ctl::Grid();
    g_undoBar.ColumnSpacing(8);
    g_undoBar.Padding(ThicknessHelper::FromLengths(10, 6, 6, 6));
    g_undoBar.CornerRadius(CornerRadiusHelper::FromUniformRadius(6));
    g_undoBar.Background(Argb(30, 128, 128, 128));
    AddCol(g_undoBar, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
    AddCol(g_undoBar, GridLengthHelper::Auto());
    g_undoText = TB(L"", 12, false, 0.85);
    g_undoText.TextTrimming(TextTrimming::CharacterEllipsis);
    g_undoText.VerticalAlignment(VerticalAlignment::Center);
    Ctl::Grid::SetColumn(g_undoText, 0);
    g_undoBar.Children().Append(g_undoText);
    Ctl::Button ub;
    ub.Content(IconText(L"", L"Undo"));
    Ctl::ToolTipService::SetToolTip(ub, box_value(L"このコミットを取り消して 変更を戻します（プッシュ する前だけ）"));
    ub.Click([](auto&&, auto&&) { UndoLastCommit(); });
    Ctl::Grid::SetColumn(ub, 1);
    g_undoBar.Children().Append(ub);
    g_undoBar.Visibility(Visibility::Collapsed);
    cp.Children().Append(g_undoBar);
  }
  Ctl::Grid::SetRow(cp, 2);
  G.changesPane.Children().Append(cp);
  Ctl::Grid::SetRow(G.changesPane, 2);
  left.Children().Append(G.changesPane);

  // 履歴：絞り込みと、一覧
  G.historyPane = Ctl::Grid();
  AddRow(G.historyPane, true);
  AddRow(G.historyPane, false);
  G.hSearch = SearchBox(L"メッセージ・作者・ブランチ名で絞り込み");
  G.hSearch.TextChanged([](auto&&, auto&&) { G.hFilter = Lower(kgit::ToUtf8(std::wstring(G.hSearch.Text()))); RebuildHistory(); });
  Ctl::Grid::SetRow(G.hSearch, 0);
  G.historyPane.Children().Append(G.hSearch);
  Ctl::Grid::SetRow(g_history.lv, 1);
  G.historyPane.Children().Append(g_history.lv);
  Ctl::Grid::SetRow(G.hEmpty, 1);
  G.historyPane.Children().Append(G.hEmpty);
  G.historyPane.Visibility(Visibility::Collapsed);
  Ctl::Grid::SetRow(G.historyPane, 2);
  left.Children().Append(G.historyPane);
  G.tabs.SelectionChanged([](Ctl::SelectorBar const& s, auto&&) {
    uint32_t i = 0;
    s.Items().IndexOf(s.SelectedItem(), i);
    G.changesPane.Visibility(i == 0 ? Visibility::Visible : Visibility::Collapsed);
    G.historyPane.Visibility(i == 1 ? Visibility::Visible : Visibility::Collapsed);
    if (i == 0) {  // 変更に戻ったら、右の差分を 変更一覧の一番上のファイルにする（履歴の差分のままにしない）
      for (size_t k = 0; k < G.cIdx.size(); ++k) {
        if (G.cIdx[k] < 0) continue;
        g_changes.lv.SelectedIndex((int)k);
        if (g_changes.onSelect) g_changes.onSelect((int)k);  // すでにその行が選ばれていても 開き直す
        break;
      }
    }
    if (i == 1 && g_history.lv.Items().Size() > 0) {  // 履歴を開いたら、一番上のコミットにフォーカスする
      g_history.lv.SelectedIndex(0);
      g_history.lv.ScrollIntoView(box_value(0));
      G.dq.TryEnqueue([] {
        if (auto c = g_history.lv.ContainerFromIndex(0).try_as<Ctl::Control>()) c.Focus(FocusState::Programmatic);
      });
    }
  });
  auto leftCard = Card(left);
  Ctl::Grid::SetColumn(leftCard, 0);
  body.Children().Append(leftCard);
  // 幅を変えられる仕切り（ドラッグ）
  Ctl::Border split;
  split.Background(Argb(1, 0, 0, 0));
  Ctl::Border line;
  line.Width(3);
  line.CornerRadius(CornerRadiusHelper::FromUniformRadius(2));
  line.HorizontalAlignment(HorizontalAlignment::Center);
  line.Margin(ThicknessHelper::FromLengths(0, 200, 0, 200));
  line.Background(Argb(0, 128, 128, 128));
  split.Child(line);
  auto drag = std::make_shared<std::pair<double, double>>(0, 0);
  split.PointerEntered([line](auto&&, auto&&) { line.Background(Argb(110, 128, 128, 128)); });
  split.PointerExited([line](auto&&, auto&&) { line.Background(Argb(0, 128, 128, 128)); });
  split.PointerPressed([body, drag, split](auto&&, Inp::PointerRoutedEventArgs const& e) {
    split.CapturePointer(e.Pointer());
    drag->first = e.GetCurrentPoint(nullptr).Position().X;
    drag->second = body.ColumnDefinitions().GetAt(0).ActualWidth();
  });
  split.PointerMoved([body, drag, split](auto&&, Inp::PointerRoutedEventArgs const& e) {
    if (!e.GetCurrentPoint(split).Properties().IsLeftButtonPressed()) return;
    double w = drag->second + (e.GetCurrentPoint(nullptr).Position().X - drag->first);
    double total = body.ActualWidth();
    body.ColumnDefinitions().GetAt(0).Width(GridLengthHelper::FromPixels(std::clamp(w, 300.0, std::max(320.0, total - 360.0))));
  });
  split.PointerReleased([split](auto&&, Inp::PointerRoutedEventArgs const& e) { split.ReleasePointerCapture(e.Pointer()); });
  Ctl::Grid::SetColumn(split, 1);
  body.Children().Append(split);

  // 右：差分
  Ctl::Grid right;
  AddRow(right, true);
  AddRow(right, false);
  Ctl::Grid dhead;
  AddCol(dhead, GridLengthHelper::FromValueAndType(1, GridUnitType::Star));
  AddCol(dhead, GridLengthHelper::Auto());
  G.diffTitle = TB(L"", 14, true);
  G.diffAdd = TB(L"", 13, true);
  G.diffAdd.Foreground(Argb(255, 60, 190, 100));
  G.diffDel = TB(L"", 13, true);
  G.diffDel.Foreground(Argb(255, 230, 80, 70));
  Ctl::StackPanel dtitle;
  dtitle.Orientation(Ctl::Orientation::Horizontal);
  dtitle.Spacing(12);
  dtitle.Margin(ThicknessHelper::FromLengths(4, 8, 0, 8));
  dtitle.Children().Append(G.diffTitle);
  dtitle.Children().Append(G.diffAdd);
  dtitle.Children().Append(G.diffDel);
  Ctl::Grid::SetColumn(dtitle, 0);
  dhead.Children().Append(dtitle);
  G.wsBtn = Ctl::Primitives::ToggleButton();
  G.wsBtn.Content(IconText(L"", L"空白を無視"));
  G.wsBtn.Click([](auto&&, auto&&) { G.diffIgnoreWs = G.wsBtn.IsChecked().Value(); if (G.lastDiff) G.lastDiff(); });
  G.dhead = dhead;
  G.editBtn = Ctl::Button();
  G.editBtn.Content(IconText(L"\uE70F", L"編集"));
  Ctl::ToolTipService::SetToolTip(G.editBtn, box_value(L"ファイル全体を ここで直接書き換えます（1 行だけなら 差分の行を クリック）"));
  G.editBtn.Visibility(Visibility::Collapsed);
  G.editBtn.Click([](auto&&, auto&&) { OpenEditor(); });
  G.saveBtn = Ctl::Button();
  G.saveBtn.Content(IconText(L"\uE74E", L"保存（Ctrl+S）"));
  if (auto st = ResStyle(L"AccentButtonStyle")) G.saveBtn.Style(st);
  G.saveBtn.Visibility(Visibility::Collapsed);
  G.saveBtn.Click([](auto&&, auto&&) { SaveEditor(); });
  G.closeEditBtn = Ctl::Button();
  G.closeEditBtn.Content(IconText(L"\uE711", L"編集をやめる"));
  G.closeEditBtn.Visibility(Visibility::Collapsed);
  G.closeEditBtn.Click([](auto&&, auto&&) { if (G.lastDiff) G.lastDiff(); else LeaveSpecial(); });
  Ctl::StackPanel dbtns;
  dbtns.Orientation(Ctl::Orientation::Horizontal);
  dbtns.Spacing(8);
  dbtns.Children().Append(G.editBtn);
  dbtns.Children().Append(G.saveBtn);
  dbtns.Children().Append(G.closeEditBtn);
  G.sbsBtn = Ctl::Primitives::ToggleButton();
  G.sbsBtn.Content(IconText(L"\uE8A0", L"左右に並べる"));
  G.sbsBtn.IsChecked(G.set.sideBySide);
  Ctl::ToolTipService::SetToolTip(G.sbsBtn, box_value(L"差分を 変更前（左）と変更後（右）に並べて見ます"));
  G.sbsBtn.Click([](auto&&, auto&&) { G.set.sideBySide = G.sbsBtn.IsChecked().Value(); ApplyDiffView(); SaveSettingsAsync(); });
  dbtns.Children().Append(G.sbsBtn);
  dbtns.Children().Append(G.wsBtn);
  Ctl::Grid::SetColumn(dbtns, 1);
  dhead.Children().Append(dbtns);
  Ctl::Grid::SetRow(dhead, 0);
  right.Children().Append(dhead);
  g_diff.Init(CompactItemStyle(0, 0));
  g_diff.make = [](int i) -> UIElement { return G.set.sideBySide ? SbsRowView(i) : DiffRow(i); };
  Ctl::Grid::SetRow(g_diff.lv, 1);
  right.Children().Append(g_diff.lv);
  // コミットの変更ファイル（差分の左に重ねる列）
  {
    G.cfilesPane = Ctl::Grid();
    G.cfilesPane.Width(280);
    G.cfilesPane.HorizontalAlignment(HorizontalAlignment::Left);
    G.cfilesPane.Visibility(Visibility::Collapsed);
    G.cfilesPane.Transitions(nullptr);
    if (auto t = G.cfilesPane.ChildrenTransitions()) t.Clear();
    AddRow(G.cfilesPane, true);
    AddRow(G.cfilesPane, true);
    AddRow(G.cfilesPane, false);
    G.cInfo = Ctl::StackPanel();
    G.cInfo.Spacing(6);
    G.cInfo.Margin(ThicknessHelper::FromLengths(10, 4, 12, 8));
    Ctl::Grid::SetRow(G.cInfo, 0);
    G.cfilesPane.Children().Append(G.cInfo);
    G.cCount = TB(L"", 12, true, 0.8);
    G.cCount.Margin(ThicknessHelper::FromLengths(8, 4, 8, 6));
    Ctl::Grid::SetRow(G.cCount, 1);
    G.cfilesPane.Children().Append(G.cCount);
    g_cfiles.Init(CompactItemStyle(0, 4), true);
    g_cfiles.make = CFileRow;
    g_cfiles.onSelect = [](int i) { ShowCommitFile(i); };
    Ctl::Grid::SetRow(g_cfiles.lv, 2);
    G.cfilesPane.Children().Append(g_cfiles.lv);
    Ctl::Border sep;
    sep.Width(1);
    sep.HorizontalAlignment(HorizontalAlignment::Right);
    sep.Background(Argb(50, 128, 128, 128));
    Ctl::Grid::SetRow(sep, 0);
    Ctl::Grid::SetRowSpan(sep, 3);
    G.cfilesPane.Children().Append(sep);
    Ctl::Grid::SetRow(G.cfilesPane, 1);
    right.Children().Append(G.cfilesPane);
  }
  Ctl::Grid::SetRow(G.dEmpty, 1);
  right.Children().Append(G.dEmpty);
  G.binPane = Ctl::ScrollViewer();
  G.binPane.Visibility(Visibility::Collapsed);
  Ctl::Grid::SetRow(G.binPane, 1);
  right.Children().Append(G.binPane);
  // 直接編集（差分の代わりに、ファイルの中身を書き換える）
  G.editor = Ctl::Grid();
  G.editBox = Ctl::RichEditBox();
  G.editBox.TextWrapping(TextWrapping::NoWrap);
  G.editBox.FontFamily(Media::FontFamily(L"Consolas"));
  G.editBox.FontSize(13);
  G.editBox.IsSpellCheckEnabled(false);
  G.editBox.IsTextPredictionEnabled(false);
  G.editBox.DisabledFormattingAccelerators(Ctl::DisabledFormattingAccelerators::All);  // Ctrl+B などの 書式の操作を 止める
  Ctl::ScrollViewer::SetHorizontalScrollBarVisibility(G.editBox, Ctl::ScrollBarVisibility::Auto);
  Ctl::ScrollViewer::SetVerticalScrollBarVisibility(G.editBox, Ctl::ScrollBarVisibility::Auto);
  {  // 打つのが止まって少し待ったら 色を付け直す（色を付ける操作で 起きる TextChanged は 文字が同じなので 無視する）
    auto tm = G.dq.CreateTimer();
    tm.Interval(std::chrono::milliseconds(500));
    tm.IsRepeating(false);
    tm.Tick([](auto&&, auto&&) { if (G.paneMode == 2) ColorizeEditor(); });
    static auto keepEdTimer = tm;
    G.editBox.TextChanged([](auto&&, auto&&) {
      if (G.paneMode != 2 || EditText() == g_editColored) return;
      keepEdTimer.Stop();
      keepEdTimer.Start();
    });
  }
  G.editor.Children().Append(G.editBox);
  G.editor.Visibility(Visibility::Collapsed);
  Ctl::Grid::SetRow(G.editor, 1);
  right.Children().Append(G.editor);
  // 競合の解決（差分と編集の欄ぜんぶに重ねる）
  G.resolver = Ctl::Grid();
  G.resolver.Visibility(Visibility::Collapsed);
  Ctl::Grid::SetRow(G.resolver, 0);
  Ctl::Grid::SetRowSpan(G.resolver, 2);
  right.Children().Append(G.resolver);
  auto rightCard = Card(right);
  Ctl::Grid::SetColumn(rightCard, 2);
  body.Children().Append(rightCard);
  Ctl::Grid::SetRow(body, 1);
  root.Children().Append(body);

  // 通知（本体の右下に重ねる）
  G.toasts = Ctl::StackPanel();
  G.toasts.Width(400);
  G.toasts.HorizontalAlignment(HorizontalAlignment::Right);
  G.toasts.VerticalAlignment(VerticalAlignment::Bottom);
  G.toasts.Margin(ThicknessHelper::FromLengths(0, 0, 16, 8));
  Ctl::Grid::SetRow(G.toasts, 1);
  root.Children().Append(G.toasts);

  // ---- 状態バー
  G.status = TB(L"", 13, false, 0.8);
  G.status.Margin(ThicknessHelper::FromLengths(16, 6, 16, 8));
  Ctl::Grid::SetRow(G.status, 2);
  root.Children().Append(G.status);

  // ---- ショートカットと、フォルダーのドロップ
  using winrt::Windows::System::VirtualKey;
  using winrt::Windows::System::VirtualKeyModifiers;
  Accel(root, VirtualKey::Enter, VirtualKeyModifiers::Control, [] { DoCommit(false); });
  Accel(root, VirtualKey::F5, VirtualKeyModifiers::None, [] { LoadCur(true); });
  Accel(root, VirtualKey::S, VirtualKeyModifiers::Control, [] { if (G.paneMode == 2 || (G.paneMode == 0 && !G.pend.empty())) SaveEditor(); });
  Accel(root, VirtualKey::O, VirtualKeyModifiers::Control, [] { std::string d = PickFolder(); if (!d.empty()) AddRepo(d); });
  Accel(root, VirtualKey::F, VirtualKeyModifiers::Control, [] {
    uint32_t i = 0;
    G.tabs.Items().IndexOf(G.tabs.SelectedItem(), i);
    (i == 0 ? G.cSearch : G.hSearch).Focus(FocusState::Programmatic);
  });
  Accel(root, static_cast<VirtualKey>(0xBC) /*,*/, VirtualKeyModifiers::Control, [] { ShowSettings(); });
  root.AllowDrop(true);
  root.DragOver([](auto&&, DragEventArgs const& e) { e.AcceptedOperation(DT::DataPackageOperation::Copy); });
  root.Drop([](auto&&, DragEventArgs const& e) { OnDrop(e); });
  // 一番上に、メニューバーを置く
  g_menuBar = Ctl::MenuBar();
  auto mk = [&](const wchar_t* t) { Ctl::MenuBarItem it; it.Title(Tr(t)); g_menuBar.Items().Append(it); return it; };
  g_mFile = mk(L"ファイル");
  g_mRepo = mk(L"リポジトリ");
  g_mBranch = mk(L"ブランチ");
  g_mStash = mk(L"スタッシュ");
  g_mView = mk(L"表示");
  g_mTools = mk(L"ツール");
  g_mLogin = mk(L"ログイン");
  g_mLogin.Tapped([](auto&&, auto&&) { OnLoginClick(); });
  g_mHelp = mk(L"ヘルプ");
  RebuildMenuBar();
  Ctl::Grid shell;
  AddRow(shell, true);
  AddRow(shell, false);
  Ctl::Grid::SetRow(g_menuBar, 0);
  Ctl::Grid::SetRow(root, 1);
  shell.Children().Append(g_menuBar);
  shell.Children().Append(root);
  return shell;
}

struct App : ApplicationT<App, Markup::IXamlMetadataProvider> {
  XamlTypeInfo::XamlControlsXamlMetaDataProvider provider;

  void OnLaunched(LaunchActivatedEventArgs const&) {
    g_trace.Mark("OnLaunched");
    Resources().MergedDictionaries().Append(Ctl::XamlControlsResources());
    G.dq = winrt::Microsoft::UI::Dispatching::DispatcherQueue::GetForCurrentThread();
    g_lang = G.set.lang;

    G.window = Window();
    G.window.Title(L"KGit");
    g_trace.Mark("Window()");
    G.window.SystemBackdrop(G.set.backdrop == 3 ? nullptr : Media::MicaBackdrop());  // Windows 11 の Mica（半透明の素材）。設定の背景は 起動後に反映
    auto ui = BuildUi();
    g_trace.Mark("BuildUi");
    G.themeRoot = ui;
    ui.RequestedTheme(G.set.theme == 1 ? ElementTheme::Light : G.set.theme == 2 ? ElementTheme::Dark : ElementTheme::Default);
    ApplyCaptionTheme();
    G.window.Content(ui);
    if (G.set.accent != 0 || G.set.backdrop != 0) ApplyAppearance();
    G.window.AppWindow().Resize(winrt::Windows::Graphics::SizeInt32{G.set.winW, G.set.winH});
    g_trace.Mark("before Activate");
    G.window.Activate();
    g_trace.Mark("Activate");
    G.window.Activated([](auto&&, winrt::Microsoft::UI::Xaml::WindowActivatedEventArgs const& e) {
      // KGit に戻ってきたら 開いているリポジトリの変更を すべて読み直す（見張りの取りこぼし対策）。登録した全リポジトリの変更数も数え直す
      if (e.WindowActivationState() == winrt::Microsoft::UI::Xaml::WindowActivationState::Deactivated) return;
      if (G.cur < 0 || !G.loaded) return;
      RequestRefresh(false);
      CountRepoChanges();
    });
    G.window.Closed([](auto&&, auto&&) {
      auto aw = G.window.AppWindow();
      G.set.winW = aw.Size().Width;
      G.set.winH = aw.Size().Height;
      kg::SaveSettings(G.set);  // 終了時だけは、書き終わるのを待つ
    });

    // 窓を出したあとで、リポジトリを読む（起動を待たせない）
    G.dq.TryEnqueue(winrt::Microsoft::UI::Dispatching::DispatcherQueuePriority::Low, [] {
      g_trace.Mark("first idle");
      // リポジトリがあれば SwitchTo の中で Refresh する（空の状態を 先に描かない）
      g_startup = G.set.autoMinutes > 0;
      if (G.set.repos.empty()) Refresh();
      else SwitchTo(std::clamp(G.set.active, 0, (int)G.set.repos.size() - 1));
      g_startup = false;
      ResetAutoTimer();
      // 初回起動だけ、GitHub へのサインインを案内する（サインイン済みなら出さない）
      if (!G.set.loginAsked) {
        G.set.loginAsked = true;
        SaveSettingsAsync();
        std::string gh = DefaultCloneDir();
        std::error_code fec;
        auto askLogin = [] {
          if (g_ghToken.empty())
            Confirm("GitHub にサインインしますか？",
                    "サインインすると 自分のリポジトリを一覧から選んでクローンできます。\nあとから メニューバーの「ログイン」でもできます。",
                    "サインイン", [] { SignIn(); });
        };
        if (G.set.repos.empty() && std::filesystem::is_directory(std::filesystem::path(kgit::ToWide(gh)), fec)) {
          FolderDialog(L"GitHub ディレクトリを選んでください",
                       L"この中にある フォルダーを すべてリポジトリとして 一覧に足します（.git があるものだけ）。以後の クローン先にもなります。",
                       gh, L"このフォルダーを使う",
                       [](std::string dir) { int n = ImportGitHubFolder(dir); SetStatus(std::to_string(n) + " 件のリポジトリを 足しました"); }, askLogin);  // 閉じ終わったら サインインの案内
        } else askLogin();
      }
      // 表示の準備が終わった直後に、全リポジトリを 1 回同期する（待ち時間なし。次からは 設定の間隔）
      if (G.set.autoMinutes > 0)
        G.dq.TryEnqueue(winrt::Microsoft::UI::Dispatching::DispatcherQueuePriority::Low, [] { if (!G.autoRunning) AutoSyncNow(); });
      G.timer = G.dq.CreateTimer();
      G.timer.Interval(std::chrono::seconds(30));  // 次の同期までは 数分あるので 頻繁に見に来ない
      G.timer.Tick([](auto&&, auto&&) {
        if (G.set.autoMinutes > 0 && G.nextAuto && !G.autoRunning && !G.busy && GetTickCount64() >= G.nextAuto) AutoSyncNow();
      });
      G.timer.Start();
      // テスト用：KGIT_TEST_TAB=history で、履歴タブを開いて起動する
      wchar_t t[32];
      if (GetEnvironmentVariableW(L"KGIT_TEST_TAB", t, 32) && wcscmp(t, L"history") == 0) G.tabs.SelectedItem(G.tabs.Items().GetAt(1));
      // テスト用：KGIT_TEST_FILE=ファイル名 で、変更のそのファイルを 3 秒後に開く
      wchar_t tf[260];
      if (GetEnvironmentVariableW(L"KGIT_TEST_REPOPANEL", tf, 260)) {  // テスト用：リポジトリ一覧を開く
        auto tm = G.dq.CreateTimer();
        tm.Interval(std::chrono::seconds(2));
        tm.IsRepeating(false);
        tm.Tick([](auto&&, auto&&) { ShowRepoPanel(); });
        tm.Start();
        static auto keep5 = tm;
      }
      if (GetEnvironmentVariableW(L"KGIT_TEST_SETTINGS", tf, 260)) {  // テスト用：設定を開く
        auto tm = G.dq.CreateTimer();
        tm.Interval(std::chrono::seconds(2));
        tm.IsRepeating(false);
        tm.Tick([](auto&&, auto&&) { ShowSettings(); });
        tm.Start();
        static auto keep4 = tm;
      }
      if (GetEnvironmentVariableW(L"KGIT_TEST_NOTE", tf, 260)) {  // テスト用：通知を 2 件足して ベルを開く
        AddNote(CurPath(), "t1", "2 件の更新を取り込みました\nyusei: ライティングを直した\nDela: Fix ui");
        AddNote(CurPath(), "t2", "1 件の新しい変更があります\nyamamoto: 画像を追加");
        g_notes[1].read = true;
        UpdateBell();
        auto tm = G.dq.CreateTimer();
        tm.Interval(std::chrono::seconds(2));
        tm.IsRepeating(false);
        tm.Tick([](auto&&, auto&&) { ShowNotes(); });
        tm.Start();
        static auto keep3 = tm;
      }
      if (GetEnvironmentVariableW(L"KGIT_TEST_COMMIT", tf, 260)) {  // テスト用：3 秒後に コミットを押す
        auto tm = G.dq.CreateTimer();
        tm.Interval(std::chrono::seconds(3));
        tm.IsRepeating(false);
        tm.Tick([](auto&&, auto&&) { DoCommit(false); });
        tm.Start();
        static auto keep2 = tm;
      }
      if (GetEnvironmentVariableW(L"KGIT_TEST_FILE", tf, 260)) {
        std::string want = kgit::ToUtf8(tf);
        auto tm = G.dq.CreateTimer();
        tm.Interval(std::chrono::seconds(3));
        tm.IsRepeating(false);
        tm.Tick([want](auto&&, auto&&) {
          for (const auto& f : G.data.status.files) if (f.path == want) { OpenChangeDiff(f); break; }
          if (_wgetenv(L"KGIT_TEST_EDIT")) G.dq.TryEnqueue([] { OpenEditor(); });  // テスト用：続けて 直接編集を開く
        });
        tm.Start();
        static auto keep = tm;
      }
    });
    if (auto s = _wgetenv(L"KGIT_EXIT_AFTER_SHOW"); s)
      G.dq.TryEnqueue(winrt::Microsoft::UI::Dispatching::DispatcherQueuePriority::Low, [] { g_trace.Mark("exit"); PostQuitMessage(0); });
  }

  Markup::IXamlType GetXamlType(winrt::Windows::UI::Xaml::Interop::TypeName const& t) { return provider.GetXamlType(t); }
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
