#include <windows.h>

#include <dwmapi.h>
#include <shellapi.h>

#include <algorithm>
#include <cmath>
#include <cstring>

#ifdef small
#undef small  // rpcndr.h のマクロ（char）。変数名に使うため
#endif

#include "help.h"
#include "imgui_internal.h"
#include "state.h"

namespace app {

// ================================================================ 配色

struct Theme {
  ImU32 bg, panel, panel2, line, text, dim, accent, accentText, add, del, addBg, delBg, hunkBg, sel, hover;
  ImU32 remote, tag;
  ImU32 pal[8];
};
static Theme T;

static ImU32 Rgb(unsigned v, int a = 255) { return IM_COL32((v >> 16) & 255, (v >> 8) & 255, v & 255, a); }
static ImVec4 V4(ImU32 c) { return ImGui::ColorConvertU32ToFloat4(c); }
static ImU32 Alpha(ImU32 c, float a) { return (c & 0x00FFFFFF) | ((ImU32)(a * 255.0f) << 24); }
static float D(float v) { return v * S.dpi; }

void ApplyTheme(bool dark) {
  if (dark) {
    // Fluent（Windows 11）のダーク：中立の灰色と、システムの水色のアクセント。
    T.bg = Rgb(0x202020); T.panel = Rgb(0x2a2a2a); T.panel2 = Rgb(0x343434); T.line = Rgb(0x404040);
    T.text = Rgb(0xf5f5f5); T.dim = Rgb(0xa6a6a6); T.accent = Rgb(0x60cdff); T.accentText = Rgb(0x000000);
    T.add = Rgb(0x6ccb5f); T.del = Rgb(0xff99a4);
    T.addBg = Rgb(0x6ccb5f, 32); T.delBg = Rgb(0xff99a4, 34); T.hunkBg = Rgb(0x60cdff, 26);
    T.sel = Rgb(0x60cdff, 46); T.hover = Rgb(0xffffff, 16);
    T.remote = Rgb(0x78b4ff); T.tag = Rgb(0xe8c76a);
    unsigned p[8] = {0x60cdff, 0x6ccb5f, 0xff99a4, 0xfce100, 0xc8a2ff, 0x58d6c8, 0xffb86c, 0xf1707b};
    for (int i = 0; i < 8; ++i) T.pal[i] = Rgb(p[i]);
  } else {
    T.bg = Rgb(0xf3f3f3); T.panel = Rgb(0xfbfbfb); T.panel2 = Rgb(0xf0f0f0); T.line = Rgb(0xdcdcdc);
    T.text = Rgb(0x1a1a1a); T.dim = Rgb(0x5f5f5f); T.accent = Rgb(0x0067c0); T.accentText = Rgb(0xffffff);
    T.add = Rgb(0x0f7b0f); T.del = Rgb(0xc42b1c);
    T.addBg = Rgb(0x0f7b0f, 28); T.delBg = Rgb(0xc42b1c, 28); T.hunkBg = Rgb(0x0067c0, 22);
    T.sel = Rgb(0x0067c0, 40); T.hover = Rgb(0x000000, 14);
    T.remote = Rgb(0x0067c0); T.tag = Rgb(0x9d5d00);
    unsigned p[8] = {0x0067c0, 0x0f7b0f, 0xc42b1c, 0x9d5d00, 0x8764b8, 0x00828a, 0xca5010, 0xc239b3};
    for (int i = 0; i < 8; ++i) T.pal[i] = Rgb(p[i]);
  }
  ImGuiStyle& st = ImGui::GetStyle();
  st.WindowPadding = ImVec2(D(12), D(10));
  st.FramePadding = ImVec2(D(11), D(5));
  st.ItemSpacing = ImVec2(D(8), D(6));
  st.ItemInnerSpacing = ImVec2(D(6), D(4));
  st.ScrollbarSize = D(10);
  st.GrabMinSize = D(10);
  // Fluent の角丸：コントロール 4px、ポップアップ・ダイアログ 8px
  st.WindowRounding = D(8);
  st.ChildRounding = D(4);
  st.FrameRounding = D(4);
  st.PopupRounding = D(8);
  st.ScrollbarRounding = D(6);
  st.GrabRounding = D(4);
  st.TabRounding = D(4);
  st.WindowBorderSize = 1;
  st.ChildBorderSize = 0;
  st.FrameBorderSize = 1;  // ボタンや入力欄に、細い縁（Fluent のコントロールの縁）
  st.PopupBorderSize = 1;
  st.SelectableTextAlign = ImVec2(0, 0.5f);
  ImVec4* c = st.Colors;
  auto mix = [](ImU32 a, ImU32 b, float t) {
    ImVec4 x = ImGui::ColorConvertU32ToFloat4(a), y = ImGui::ColorConvertU32ToFloat4(b);
    return ImVec4(x.x + (y.x - x.x) * t, x.y + (y.y - x.y) * t, x.z + (y.z - x.z) * t, 1.0f);
  };
  ImU32 white = Rgb(0xffffff), black = Rgb(0x000000);
  c[ImGuiCol_Text] = V4(T.text);
  c[ImGuiCol_TextDisabled] = V4(T.dim);
  c[ImGuiCol_WindowBg] = V4(T.panel);
  c[ImGuiCol_ChildBg] = V4(T.panel);
  c[ImGuiCol_PopupBg] = V4(dark ? Rgb(0x2c2c2c) : Rgb(0xfcfcfc));
  c[ImGuiCol_Border] = V4(T.line);
  c[ImGuiCol_FrameBg] = ImVec4(mix(T.panel, dark ? white : black, 0.06f));
  c[ImGuiCol_FrameBgHovered] = ImVec4(mix(T.panel, dark ? white : black, 0.10f));
  c[ImGuiCol_FrameBgActive] = V4(T.panel);
  c[ImGuiCol_TitleBg] = V4(T.panel);
  c[ImGuiCol_TitleBgActive] = V4(T.panel);
  c[ImGuiCol_Button] = ImVec4(mix(T.panel, dark ? white : black, dark ? 0.08f : 0.03f));
  c[ImGuiCol_ButtonHovered] = ImVec4(mix(T.panel, dark ? white : black, dark ? 0.13f : 0.07f));
  c[ImGuiCol_ButtonActive] = ImVec4(mix(T.panel, dark ? white : black, dark ? 0.05f : 0.05f));
  c[ImGuiCol_Header] = V4(T.sel);
  c[ImGuiCol_HeaderHovered] = V4(dark ? Rgb(0xffffff, 20) : Rgb(0x000000, 14));
  c[ImGuiCol_HeaderActive] = V4(Alpha(T.accent, 0.3f));
  c[ImGuiCol_Separator] = V4(T.line);
  c[ImGuiCol_CheckMark] = V4(T.accent);
  c[ImGuiCol_SliderGrab] = V4(T.accent);
  c[ImGuiCol_SliderGrabActive] = V4(Alpha(T.accent, 0.8f));
  c[ImGuiCol_ScrollbarBg] = V4(Rgb(0, 0));
  c[ImGuiCol_ScrollbarGrab] = V4(dark ? Rgb(0xffffff, 60) : Rgb(0x000000, 60));
  c[ImGuiCol_ScrollbarGrabHovered] = V4(dark ? Rgb(0xffffff, 100) : Rgb(0x000000, 100));
  c[ImGuiCol_ScrollbarGrabActive] = V4(dark ? Rgb(0xffffff, 140) : Rgb(0x000000, 140));
  c[ImGuiCol_Tab] = V4(Rgb(0, 0));
  c[ImGuiCol_TabHovered] = V4(T.hover);
  c[ImGuiCol_TabSelected] = V4(T.panel2);
  c[ImGuiCol_TabSelectedOverline] = V4(T.accent);
  c[ImGuiCol_TabDimmed] = V4(Rgb(0, 0));
  c[ImGuiCol_TabDimmedSelected] = V4(T.panel2);
  c[ImGuiCol_TextSelectedBg] = V4(Alpha(T.accent, 0.35f));
  c[ImGuiCol_ModalWindowDimBg] = V4(Rgb(0, dark ? 140 : 90));
  c[ImGuiCol_NavCursor] = V4(Alpha(T.accent, 0.8f));
  ApplyWindowTheme();
}

void ApplyWindowTheme() {
  if (!S.hwnd) return;
  BOOL dark = S.set.dark ? TRUE : FALSE;
  DwmSetWindowAttribute(S.hwnd, 20 /*DWMWA_USE_IMMERSIVE_DARK_MODE*/, &dark, sizeof dark);
  // Windows 11：タイトル バーを、背景と同じ色にする（Windows 10 では無視される）
  ImVec4 b = V4(T.bg);
  COLORREF col = RGB((int)(b.x * 255 + 0.5f), (int)(b.y * 255 + 0.5f), (int)(b.z * 255 + 0.5f));
  DwmSetWindowAttribute(S.hwnd, 35 /*DWMWA_CAPTION_COLOR*/, &col, sizeof col);
}

void ClearColor(float c[4]) {
  ImVec4 b = V4(T.bg);
  c[0] = b.x; c[1] = b.y; c[2] = b.z; c[3] = 1.0f;
}

void LoadFonts(float dpi) {
  ImGuiIO& io = ImGui::GetIO();
  wchar_t win[MAX_PATH] = {};
  GetWindowsDirectoryW(win, MAX_PATH);
  std::string dir = ToUtf8(win) + "\\Fonts\\";
  auto exists = [](const std::string& p) { return GetFileAttributesW(ToWide(p).c_str()) != INVALID_FILE_ATTRIBUTES; };
  std::string jp, jpBold;
  for (const char* n : {"YuGothM.ttc", "meiryo.ttc", "msgothic.ttc"}) {
    if (exists(dir + n)) { jp = dir + n; break; }
  }
  jpBold = exists(dir + "YuGothB.ttc") ? dir + "YuGothB.ttc" : jp;
  // Fluent の文字は Segoe UI。日本語は、足りない字を游ゴシックで補う（マージ）
  std::string seg = dir + "segoeui.ttf", segB = dir + "segoeuib.ttf";
  bool hasSeg = exists(seg);
  float size = S.set.fontSize;
  auto load = [&](const std::string& latin, const std::string& jpFile) -> ImFont* {
    ImFont* f = nullptr;
    if (hasSeg && exists(latin)) {
      f = io.Fonts->AddFontFromFileTTF(latin.c_str(), size);
      if (!jpFile.empty()) {
        ImFontConfig m;
        m.MergeMode = true;
        io.Fonts->AddFontFromFileTTF(jpFile.c_str(), size, &m);
      }
    } else if (!jpFile.empty()) {
      f = io.Fonts->AddFontFromFileTTF(jpFile.c_str(), size);
    }
    return f;
  };
  if (jp.empty() && !hasSeg) {
    S.font = S.bold = S.mono = io.Fonts->AddFontDefault();
  } else {
    S.font = load(seg, jp);
    S.bold = load(segB, jpBold);
    std::string consola = dir + "consola.ttf";
    if (exists(consola)) {
      S.mono = io.Fonts->AddFontFromFileTTF(consola.c_str(), size);
      if (!jp.empty()) {
        ImFontConfig m;
        m.MergeMode = true;
        io.Fonts->AddFontFromFileTTF(jp.c_str(), size, &m);
      }
    } else {
      S.mono = S.font;
    }
  }
  io.FontDefault = S.font;
  ImGui::GetStyle().FontSizeBase = size;
  ImGui::GetStyle().FontScaleDpi = dpi;
}

// ================================================================ 小さな部品

static bool Btn(const char* label, bool enabled = true, bool primary = false, ImVec2 size = ImVec2(0, 0)) {
  if (!enabled) ImGui::BeginDisabled();
  if (primary) {
    ImGui::PushStyleColor(ImGuiCol_Button, V4(T.accent));
    ImGui::PushStyleColor(ImGuiCol_ButtonHovered, V4(Alpha(T.accent, 0.88f)));
    ImGui::PushStyleColor(ImGuiCol_ButtonActive, V4(Alpha(T.accent, 0.75f)));
    ImGui::PushStyleColor(ImGuiCol_Text, V4(T.accentText));
  }
  if (primary) ImGui::PushStyleVar(ImGuiStyleVar_FrameBorderSize, 0);
  bool r = ImGui::Button(label, size);
  if (primary) { ImGui::PopStyleVar(); ImGui::PopStyleColor(4); }
  if (!enabled) ImGui::EndDisabled();
  return r;
}

// 「？」ボタン。押すと、その操作の説明が出る。
static void Help(const char* key) {
  ImGui::PushID(key);
  float fh = ImGui::GetFrameHeight();
  float d = fh * 0.74f;
  // 当たり判定は行の高さいっぱいにして、丸だけを小さく描く（同じ行の高さにそろえるため）
  ImGui::InvisibleButton("?", ImVec2(d + D(2), fh));
  bool hov = ImGui::IsItemHovered();
  if (ImGui::IsItemClicked()) { S.openHelp = true; S.helpKey = key; }
  ImVec2 mn = ImGui::GetItemRectMin(), mx = ImGui::GetItemRectMax();
  ImVec2 c((mn.x + mx.x) * 0.5f, (mn.y + mx.y) * 0.5f);
  ImDrawList* dl = ImGui::GetWindowDrawList();
  if (hov) dl->AddCircleFilled(c, d * 0.5f, T.sel);
  dl->AddCircle(c, d * 0.5f, hov ? T.accent : T.line, 0, D(1.2f));
  ImVec2 ts = ImGui::CalcTextSize("?");
  dl->AddText(ImVec2(c.x - ts.x * 0.5f, c.y - ts.y * 0.5f), hov ? T.accent : T.dim, "?");
  if (hov) ImGui::SetTooltip("これは何をするの？");
  ImGui::PopID();
}

static void Spinner(float r) {
  ImVec2 p = ImGui::GetCursorScreenPos();
  float h = ImGui::GetTextLineHeight();
  ImVec2 c(p.x + r + 2, p.y + h * 0.5f);
  ImDrawList* dl = ImGui::GetWindowDrawList();
  float t = (float)ImGui::GetTime() * 5.0f;
  dl->PathClear();
  dl->PathArcTo(c, r, t, t + 4.4f, 20);
  dl->PathStroke(T.accent, 0, D(2));
  ImGui::Dummy(ImVec2(r * 2 + 6, h));
}

static void CopyText(const std::string& s) { ImGui::SetClipboardText(s.c_str()); }

static void OpenInShell(const std::string& rel) {
  std::wstring full = ToWide(CurrentPath()) + L"\\" + ToWide(rel);
  ShellExecuteW(S.hwnd, L"open", full.c_str(), nullptr, nullptr, SW_SHOWNORMAL);
}

static void RevealInExplorer(const std::string& rel) {
  if (rel.empty()) {
    ShellExecuteW(S.hwnd, L"open", ToWide(CurrentPath()).c_str(), nullptr, nullptr, SW_SHOWNORMAL);
    return;
  }
  std::wstring full = ToWide(CurrentPath()) + L"\\" + ToWide(rel);
  std::wstring arg = L"/select,\"" + full + L"\"";
  ShellExecuteW(S.hwnd, L"open", L"explorer.exe", arg.c_str(), nullptr, SW_SHOWNORMAL);
}

static std::string ShortHash(const std::string& h) { return h.substr(0, 7); }

static ImU32 StatusColor(char st) {
  switch (st) {
    case 'A': case '?': return T.add;
    case 'D': return T.del;
    case 'R': case 'C': return T.remote;
    case 'U': return T.del;
    default: return T.accent;
  }
}

static void Badge(char st) {
  char b[2] = {st == '?' ? 'U' : st, 0};
  ImGui::PushStyleColor(ImGuiCol_Text, V4(StatusColor(st)));
  ImGui::PushFont(S.bold, 0.0f);
  ImGui::TextUnformatted(b);
  ImGui::PopFont();
  ImGui::PopStyleColor();
}

static PendingOp MakeOp(const std::string& title, const char* help, const std::string& detail, std::vector<Cmd> cmds,
                        bool danger = false, const char* okLabel = "実行") {
  PendingOp op;
  op.title = title;
  op.helpKey = help;
  op.detail = detail;
  op.cmds = std::move(cmds);
  op.danger = danger;
  op.okLabel = okLabel;
  return op;
}

static std::string CurBranch() { return S.data.status.detached ? std::string("HEAD") : S.data.status.branch; }

static std::string RemoteOf(const std::string& remoteBranch) {
  size_t i = remoteBranch.find('/');
  return i == std::string::npos ? std::string("origin") : remoteBranch.substr(0, i);
}

// ================================================================ メニュー（ブランチ・コミット共通）

// target: ブランチ名かコミットのハッシュ。label: 画面に出す名前。
static void TargetMenu(const std::string& target, const std::string& label, bool isCommit, int refKind) {
  std::string cur = CurBranch();
  bool busy = S.busy;
  if (busy) ImGui::BeginDisabled();
  if (isCommit) {
    if (ImGui::MenuItem("このコミットに切り替える（detached）"))
      Confirm(MakeOp("チェックアウト", "checkout",
                     "コミット " + label + " の状態に、作業中のファイルを切り替えます。\nどのブランチにもいない状態（detached HEAD）になります。",
                     {{"switch", "--detach", target}}, false, "切り替える"));
  } else if (refKind == 1) {
    if (ImGui::MenuItem("チェックアウト（追跡するブランチを作る）"))
      Confirm(MakeOp("チェックアウト", "checkout",
                     "リモートの「" + label + "」を元に、同じ名前のローカルのブランチを作って、そこへ切り替えます。",
                     {{"switch", "--track", target}}, false, "切り替える"));
  } else {
    if (ImGui::MenuItem("チェックアウト（切り替える）"))
      Confirm(MakeOp("チェックアウト", "checkout", "ブランチ「" + label + "」に、作業中のファイルを切り替えます。",
                     {{"switch", target}}, false, "切り替える"));
  }
  ImGui::Separator();
  if (ImGui::MenuItem("ここから新しいブランチを作る…")) {
    S.branchStart = target;
    S.branchName[0] = 0;
    S.branchSwitch = true;
    S.openNewBranch = true;
  }
  if (ImGui::MenuItem("タグを付ける…")) {
    S.tagTarget = target;
    S.tagName[0] = 0;
    S.openTag = true;
  }
  ImGui::Separator();
  bool onSelf = !isCommit && refKind == 0 && target == cur;
  if (onSelf) ImGui::BeginDisabled();
  if (ImGui::MenuItem("今のブランチにマージする"))
    Confirm(MakeOp("マージ", "merge",
                   "「" + label + "」の変更を、今のブランチ「" + cur + "」に取り込みます。\n履歴が分かれていれば、マージコミットが作られます。",
                   {{"merge", target}}, false, "マージする"));
  if (ImGui::MenuItem("今のブランチを、これの上にリベースする"))
    Confirm(MakeOp("リベース", "rebase",
                   "今のブランチ「" + cur + "」のコミットを、「" + label + "」の先頭に付け替えます。\nコミットのハッシュが変わります。push 済みのブランチには使わないでください。",
                   {{"rebase", target}}, true, "リベースする"));
  if (onSelf) ImGui::EndDisabled();
  if (isCommit) {
    if (ImGui::MenuItem("チェリーピック（このコミットだけコピー）"))
      Confirm(MakeOp("チェリーピック", "cherrypick",
                     "コミット " + label + " の変更だけを、今のブランチ「" + cur + "」にコピーして、新しいコミットを作ります。",
                     {{"cherry-pick", target}}, false, "コピーする"));
    if (ImGui::MenuItem("打ち消すコミットを作る（リバート）"))
      Confirm(MakeOp("リバート", "revert",
                     "コミット " + label + " の変更を打ち消す、新しいコミットを作ります。履歴は消えません。",
                     {{"revert", "--no-edit", target}}, false, "打ち消す"));
  }
  ImGui::Separator();
  if (ImGui::BeginMenu("ここまで戻す（リセット）")) {
    if (ImGui::MenuItem("soft：コミットだけ取り消す"))
      Confirm(MakeOp("リセット（soft）", "reset",
                     "今のブランチを「" + label + "」の位置まで戻します。\nコミットは取り消されますが、変更はステージされた状態で残ります。",
                     {{"reset", "--soft", target}}, false, "戻す"));
    if (ImGui::MenuItem("mixed：コミットとステージを取り消す"))
      Confirm(MakeOp("リセット（mixed）", "reset",
                     "今のブランチを「" + label + "」の位置まで戻します。\nコミットとステージは取り消されますが、ファイルの変更は残ります。",
                     {{"reset", "--mixed", target}}, false, "戻す"));
    if (ImGui::MenuItem("hard：変更も全部捨てる"))
      Confirm(MakeOp("リセット（hard）", "reset",
                     "今のブランチを「" + label + "」の位置まで戻して、ファイルも、その時点の状態に戻します。\nコミットしていない変更も、すべて消えます。元に戻せません。",
                     {{"reset", "--hard", target}}, true, "すべて捨てて戻す"));
    ImGui::EndMenu();
  }
  if (!isCommit && refKind == 0 && !onSelf) {
    ImGui::Separator();
    if (ImGui::MenuItem("ブランチを消す"))
      Confirm(MakeOp("ブランチを消す", "delbranch",
                     "ブランチ「" + label + "」を消します。マージされていないコミットがあると、Git が止めます。",
                     {{"branch", "-d", target}}, true, "消す"));
    if (ImGui::MenuItem("ブランチを強制的に消す"))
      Confirm(MakeOp("ブランチを強制的に消す", "delbranch",
                     "ブランチ「" + label + "」を、マージされていなくても消します。\nそのブランチにしかないコミットは、見つけられなくなります。",
                     {{"branch", "-D", target}}, true, "強制的に消す"));
  }
  if (refKind == 1) {
    ImGui::Separator();
    std::string remote = RemoteOf(target);
    std::string rest = target.substr(std::min(target.size(), remote.size() + 1));
    if (ImGui::MenuItem("リモートのブランチを消す"))
      Confirm(MakeOp("リモートのブランチを消す", "delbranch",
                     "リモート「" + remote + "」から、ブランチ「" + rest + "」を消します。ほかの人にも影響します。",
                     {{"push", remote, "--delete", rest}}, true, "リモートから消す"));
  }
  if (refKind == 2) {
    ImGui::Separator();
    if (ImGui::MenuItem("タグをリモートに送る"))
      Confirm(MakeOp("タグを送る", "tag", "タグ「" + label + "」を、リモートに送ります。",
                     {{"push", S.data.remotes.empty() ? std::string("origin") : S.data.remotes[0], target}}, false, "送る"));
    if (ImGui::MenuItem("タグを消す（手元だけ）"))
      Confirm(MakeOp("タグを消す", "tag", "手元のタグ「" + label + "」を消します。リモートのタグは消えません。",
                     {{"tag", "-d", target}}, true, "消す"));
  }
  if (busy) ImGui::EndDisabled();
}

// ================================================================ GitHub Desktop と同じ配置
//
//  ┌────────────────────────────────────────────────────────────┐
//  │ [現在のリポジトリ ▼] [現在のブランチ ▼] [Fetch / Pull / Push]   設定 │  ← ツールバー
//  ├──────────────┬─────────────────────────────────────────────┤
//  │ 変更 | 履歴   │                                             │
//  │ ファイル一覧   │   差分（または、コミットの詳細）              │
//  │ コミット欄     │                                             │
//  └──────────────┴─────────────────────────────────────────────┘

static std::string RemoteNameUi() {
  for (const auto& r : S.data.remotes) if (r == "origin") return r;
  return S.data.remotes.empty() ? std::string("origin") : S.data.remotes[0];
}

// ツールバーの大きいボタン。2 行（小さい文字と大きい文字）で、押すと背景が明るくなる。
static bool ToolbarButton(const char* id, const std::string& small, const std::string& big, float w, float h,
                          bool enabled, bool arrow, bool smallFirst, ImU32 bigColor = 0) {
  ImGui::PushID(id);
  ImVec2 p = ImGui::GetCursorScreenPos();
  if (!enabled) ImGui::BeginDisabled();
  bool clicked = ImGui::InvisibleButton("##b", ImVec2(w, h));
  if (!enabled) ImGui::EndDisabled();
  bool hov = ImGui::IsItemHovered() && enabled;
  ImDrawList* dl = ImGui::GetWindowDrawList();
  if (hov || ImGui::IsItemActive()) dl->AddRectFilled(p, ImVec2(p.x + w, p.y + h), T.hover, D(6));
  float fs = ImGui::GetFontSize();
  float sfs = fs * 0.78f;
  float padX = D(12);
  ImU32 tc = bigColor ? bigColor : (enabled ? T.text : T.dim);
  dl->PushClipRect(p, ImVec2(p.x + w - (arrow ? D(26) : D(4)), p.y + h), true);
  if (small.empty()) {
    dl->AddText(S.bold, fs, ImVec2(p.x + padX, p.y + (h - fs) * 0.5f), tc, big.c_str());
  } else {
    float y1 = p.y + (h - (fs + sfs + D(2))) * 0.5f;
    float yBig = smallFirst ? y1 + sfs + D(2) : y1;
    float ySmall = smallFirst ? y1 : y1 + fs + D(2);
    dl->AddText(S.font, sfs, ImVec2(p.x + padX, ySmall), T.dim, small.c_str());
    dl->AddText(S.bold, fs, ImVec2(p.x + padX, yBig), tc, big.c_str());
  }
  dl->PopClipRect();
  if (arrow) {
    ImVec2 c(p.x + w - D(15), p.y + h * 0.5f);
    float r = D(4);
    dl->AddTriangleFilled(ImVec2(c.x - r, c.y - r * 0.5f), ImVec2(c.x + r, c.y - r * 0.5f), ImVec2(c.x, c.y + r * 0.7f), T.dim);
  }
  ImGui::PopID();
  return clicked && enabled;
}

static void DrawRepoPopup(ImVec2 anchor) {
  ImGui::SetNextWindowPos(anchor);
  ImGui::SetNextWindowSize(ImVec2(D(360), D(440)));
  if (!ImGui::BeginPopup("##repomenu")) return;
  static char filter[128];
  if (ImGui::IsWindowAppearing()) { filter[0] = 0; ImGui::SetKeyboardFocusHere(); }
  ImGui::SetNextItemWidth(-1);
  ImGui::InputTextWithHint("##rf", "リポジトリを探す", filter, sizeof filter);
  std::string f = filter;
  std::transform(f.begin(), f.end(), f.begin(), [](unsigned char c) { return (char)std::tolower(c); });
  float footer = ImGui::GetFrameHeightWithSpacing() * 1.2f + D(8);
  ImGui::BeginChild("##replist", ImVec2(0, -footer));
  int removeIdx = -1;
  for (int i = 0; i < (int)S.set.repos.size(); ++i) {
    const std::string& path = S.set.repos[(size_t)i].path;
    std::string name = BaseName(path);
    std::string l = name;
    std::transform(l.begin(), l.end(), l.begin(), [](unsigned char c) { return (char)std::tolower(c); });
    if (!f.empty() && l.find(f) == std::string::npos) continue;
    ImGui::PushID(i);
    float rowH = ImGui::GetFontSize() * 2.5f;
    ImVec2 p = ImGui::GetCursorScreenPos();
    if (ImGui::Selectable("##r", i == S.cur, 0, ImVec2(0, rowH))) {
      if (i != S.cur) SwitchTo(i);
      ImGui::CloseCurrentPopup();
    }
    ImDrawList* dl = ImGui::GetWindowDrawList();
    dl->PushClipRect(p, ImVec2(p.x + ImGui::GetContentRegionAvail().x, p.y + rowH), true);
    dl->AddText(S.bold, ImGui::GetFontSize(), ImVec2(p.x + D(8), p.y + D(4)), i == S.cur ? T.accent : T.text, name.c_str());
    dl->AddText(S.font, ImGui::GetFontSize() * 0.8f, ImVec2(p.x + D(8), p.y + ImGui::GetFontSize() * 1.35f + D(2)), T.dim, path.c_str());
    dl->PopClipRect();
    if (ImGui::BeginPopupContextItem("ctx")) {
      if (ImGui::MenuItem("エクスプローラーで開く")) ShellExecuteW(S.hwnd, L"open", ToWide(path).c_str(), nullptr, nullptr, SW_SHOWNORMAL);
      if (ImGui::MenuItem("一覧から外す（フォルダーは消えません）")) removeIdx = i;
      ImGui::EndPopup();
    }
    ImGui::PopID();
  }
  if (S.set.repos.empty()) ImGui::TextDisabled("まだリポジトリがありません。");
  ImGui::EndChild();
  ImGui::Separator();
  if (ImGui::Button("フォルダーを開く")) { ImGui::CloseCurrentPopup(); Defer([] { std::string d = PickFolder(S.hwnd); if (!d.empty()) AddRepo(d, true); }); }
  ImGui::SameLine();
  if (ImGui::Button("クローン")) { ImGui::CloseCurrentPopup(); S.openClone = true; }
  ImGui::SameLine();
  if (ImGui::Button("新規作成")) { ImGui::CloseCurrentPopup(); Defer([] { std::string d = PickFolder(S.hwnd); if (!d.empty()) InitRepo(d); }); }
  ImGui::EndPopup();
  if (removeIdx >= 0) CloseTab(removeIdx);
}

static void DrawBranchPopup(ImVec2 anchor) {
  ImGui::SetNextWindowPos(anchor);
  ImGui::SetNextWindowSize(ImVec2(D(360), D(480)));
  if (!ImGui::BeginPopup("##branchmenu")) return;
  if (ImGui::IsWindowAppearing()) { S.branchFilter[0] = 0; ImGui::SetKeyboardFocusHere(); }
  ImGui::SetNextItemWidth(-1);
  ImGui::InputTextWithHint("##bf", "ブランチを探す", S.branchFilter, sizeof S.branchFilter);
  std::string f = S.branchFilter;
  std::transform(f.begin(), f.end(), f.begin(), [](unsigned char c) { return (char)std::tolower(c); });
  auto match = [&](const std::string& n) {
    if (f.empty()) return true;
    std::string l = n;
    std::transform(l.begin(), l.end(), l.begin(), [](unsigned char c) { return (char)std::tolower(c); });
    return l.find(f) != std::string::npos;
  };
  float footer = ImGui::GetFrameHeightWithSpacing() + D(30);
  ImGui::BeginChild("##brlist", ImVec2(0, -footer));
  for (int kind = 0; kind < 2; ++kind) {
    bool any = false;
    for (const auto& b : S.data.branches) if (b.kind == kind && match(b.name)) any = true;
    if (!any) continue;
    ImGui::PushFont(S.bold, 0.0f);
    ImGui::TextDisabled("%s", kind == 0 ? "ローカルのブランチ" : "リモートのブランチ");
    ImGui::PopFont();
    for (const auto& b : S.data.branches) {
      if (b.kind != kind || !match(b.name)) continue;
      ImGui::PushID(b.name.c_str());
      bool cur = kind == 0 && b.head;
      if (cur) ImGui::PushStyleColor(ImGuiCol_Text, V4(T.accent));
      std::string label = (cur ? "✓ " : "    ") + b.name;
      if (ImGui::Selectable(label.c_str(), cur)) {
        if (!cur && !S.busy) {
          RunOp("ブランチを切り替え", {kind == 1 ? Cmd{"switch", "--track", b.name} : Cmd{"switch", b.name}});
        }
        ImGui::CloseCurrentPopup();
      }
      if (cur) ImGui::PopStyleColor();
      if (ImGui::BeginPopupContextItem("ctx")) {
        TargetMenu(b.name, b.name, false, kind);
        ImGui::EndPopup();
      }
      ImGui::PopID();
    }
    ImGui::Spacing();
  }
  ImGui::EndChild();
  ImGui::Separator();
  ImGui::TextDisabled("右クリックで、マージ・リベースなどができます");
  if (ImGui::Button("新しいブランチ…")) {
    ImGui::CloseCurrentPopup();
    S.branchStart.clear();
    S.branchName[0] = 0;
    S.branchSwitch = true;
    S.openNewBranch = true;
  }
  ImGui::SameLine(0, D(4));
  Help("branch");
  ImGui::EndPopup();
}

static void DrawToolbar() {
  float fs = ImGui::GetFontSize();
  float H = fs * 2.7f;
  ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.panel));
  ImGui::PushStyleVar(ImGuiStyleVar_WindowPadding, ImVec2(D(8), D(6)));
  ImGui::BeginChild("##toolbar", ImVec2(0, H + D(12)), ImGuiChildFlags_AlwaysUseWindowPadding, ImGuiWindowFlags_NoScrollbar);
  bool has = S.cur >= 0 && S.loaded && S.loadError.empty();
  const RepoStatus& st = S.data.status;

  // 現在のリポジトリ
  std::string repoName = S.cur >= 0 ? BaseName(CurrentPath()) : std::string("リポジトリを選ぶ");
  if (ToolbarButton("repo", "現在のリポジトリ", repoName, D(250), H, true, true, true)) ImGui::OpenPopup("##repomenu");
  ImVec2 rmin = ImGui::GetItemRectMin(), rmax = ImGui::GetItemRectMax();
  DrawRepoPopup(ImVec2(rmin.x, rmax.y + D(2)));
  ImGui::SameLine(0, D(2));

  // 現在のブランチ
  if (ToolbarButton("branch", "現在のブランチ", has ? CurBranch() : std::string("-"), D(240), H, has, true, true))
    ImGui::OpenPopup("##branchmenu");
  ImVec2 bmin = ImGui::GetItemRectMin(), bmax = ImGui::GetItemRectMax();
  DrawBranchPopup(ImVec2(bmin.x, bmax.y + D(2)));
  ImGui::SameLine(0, D(2));

  // Fetch / Pull / Push（いまやるべきものに、自動で切り替わる）
  int mode = 0;
  std::string big = "Fetch", small = "リモートを確認します";
  std::string remote = RemoteNameUi();
  if (has) {
    bool published = !st.upstream.empty() && !st.gone;
    if (!published && !S.data.remotes.empty() && !st.detached && !st.noCommits) {
      mode = 2;
      big = "ブランチを公開（Push）";
      small = "このブランチは、まだ " + remote + " にありません";
    } else if (st.behind > 0) {
      mode = 1;
      big = "Pull  ↓" + std::to_string(st.behind);
      small = st.ahead > 0 ? "手元にも、まだ送っていない ↑" + std::to_string(st.ahead) + " 件があります" : remote + " に新しい変更があります";
    } else if (st.ahead > 0) {
      mode = 2;
      big = "Push  ↑" + std::to_string(st.ahead);
      small = "まだ送っていないコミットがあります";
    } else {
      big = "Fetch " + remote;
      small = S.lastFetch ? "最終 Fetch：" + FormatRelTime(S.lastFetch) : std::string("まだ Fetch していません");
    }
  }
  if (S.busy) { big = "実行中…"; small = S.busyLabel; }
  bool canSync = has && !S.busy && !S.data.remotes.empty();
  if (ToolbarButton("sync", small, big, D(290), H, canSync, false, false, mode ? T.accent : 0)) {
    if (mode == 0) DoFetch();
    else if (mode == 1) DoPull();
    else DoPush();
  }
  ImGui::SameLine(0, D(4));
  Help(mode == 0 ? "fetch" : mode == 1 ? "pull" : "push");

  float setW = D(76);
  ImGui::SameLine(ImGui::GetWindowWidth() - setW - D(10));
  if (ToolbarButton("settings", "", "設定", setW, H, true, false, false)) S.openSettings = true;

  ImGui::EndChild();
  ImGui::PopStyleVar();
  ImGui::PopStyleColor();
}

// ---------------------------------------------------------------- 左：サイドバー

static void SetTab(int t) {
  if (S.tab == t) return;
  S.tab = t;
  CloseDiff();
  if (t == 1 && !S.data.commits.empty()) SelectCommit(S.selHash.empty() ? S.data.commits[0].hash : S.selHash);
}

static void DrawSidebarTabs(float w) {
  float h = ImGui::GetFontSize() * 2.3f;
  const char* names[2] = {"変更", "履歴"};
  std::string labels[2] = {std::string(names[0]) + (S.data.status.files.empty() ? "" : "  " + std::to_string(S.data.status.files.size())), names[1]};
  ImVec2 p0 = ImGui::GetCursorScreenPos();
  ImDrawList* dl = ImGui::GetWindowDrawList();
  float tw = w / 2;
  for (int i = 0; i < 2; ++i) {
    ImGui::PushID(i);
    ImGui::SetCursorScreenPos(ImVec2(p0.x + tw * (float)i, p0.y));
    if (ImGui::InvisibleButton("##t", ImVec2(tw, h))) SetTab(i);
    bool hov = ImGui::IsItemHovered();
    ImVec2 mn = ImGui::GetItemRectMin();
    bool act = S.tab == i;
    ImVec2 ts = ImGui::CalcTextSize(labels[i].c_str());
    dl->AddText(act ? S.bold : S.font, ImGui::GetFontSize(), ImVec2(mn.x + (tw - ts.x) * 0.5f, mn.y + (h - ts.y) * 0.5f),
                act ? T.text : (hov ? T.text : T.dim), labels[i].c_str());
    if (act) dl->AddRectFilled(ImVec2(mn.x + tw * 0.5f - D(16), mn.y + h - D(3)), ImVec2(mn.x + tw * 0.5f + D(16), mn.y + h), T.accent, D(2));
    ImGui::PopID();
  }
  dl->AddLine(ImVec2(p0.x, p0.y + h), ImVec2(p0.x + w, p0.y + h), T.line);
  ImGui::SetCursorScreenPos(ImVec2(p0.x, p0.y + h + D(1)));
}

static void StatusIcon(ImDrawList* dl, ImVec2 c, char st) {
  float r = D(8);
  ImU32 col = StatusColor(st);
  dl->AddRectFilled(ImVec2(c.x - r, c.y - r), ImVec2(c.x + r, c.y + r), Alpha(col, 0.2f), D(4));
  dl->AddRect(ImVec2(c.x - r, c.y - r), ImVec2(c.x + r, c.y + r), col, D(4), 0, D(1.2f));
  char b[2] = {st == '?' ? 'A' : st, 0};
  ImVec2 ts = ImGui::CalcTextSize(b);
  dl->AddText(S.bold, ImGui::GetFontSize() * 0.72f, ImVec2(c.x - ts.x * 0.36f, c.y - ts.y * 0.36f), col, b);
}

static void DiscardOp(const FileChange& f) {
  if (f.untracked())
    Confirm(MakeOp("新しいファイルを消す", "discard", "「" + f.path + "」は、まだ Git の管理に入っていないファイルです。\nファイルそのものを消します。元に戻せません。",
                   {{"clean", "-f", "--", f.path}}, true, "消す"));
  else
    Confirm(MakeOp("変更を破棄", "discard", "「" + f.path + "」の変更を捨てて、最後にコミットした状態に戻します。\n元に戻せません。",
                   {{"restore", "--source=HEAD", "--staged", "--worktree", "--", f.path}}, true, "破棄する"));
}

static void OpenChangeDiff(const FileChange& f) {
  DiffRequest rq;
  rq.kind = f.untracked() ? DiffRequest::Untracked : (S.data.status.noCommits ? DiffRequest::Staged : DiffRequest::Head);
  rq.path = f.path;
  OpenDiff(rq, f.path);
}

static void ChangeRow(const FileChange& f) {
  ImGui::PushID(f.path.c_str());
  float fs = ImGui::GetFontSize();
  float rowH = fs * 1.9f;
  ImVec2 top = ImGui::GetCursorScreenPos();
  float rowW = ImGui::GetContentRegionAvail().x;
  bool sel = S.diff.open && S.diff.title == f.path;
  // 行全体を押せる領域にして、チェックボックスは、その上に重ねる
  if (ImGui::Selectable("##f", sel, ImGuiSelectableFlags_AllowOverlap, ImVec2(rowW, rowH))) OpenChangeDiff(f);
  if (ImGui::BeginPopupContextItem("ctx")) {
    if (ImGui::MenuItem(f.untracked() ? "ファイルを消す…" : "変更を破棄…")) DiscardOp(f);
    if (ImGui::MenuItem("エディターで開く")) OpenInShell(f.path);
    if (ImGui::MenuItem("エクスプローラーで表示")) RevealInExplorer(f.path);
    if (ImGui::MenuItem("パスをコピー")) CopyText(f.path);
    ImGui::Separator();
    {
      size_t sl = f.path.find_last_of('/', f.path.size() > 1 ? f.path.size() - 2 : 0);
      bool isDir = !f.path.empty() && f.path.back() == '/';
      std::string clean = isDir ? f.path.substr(0, f.path.size() - 1) : f.path;
      std::string name = clean.substr(clean.find_last_of('/') == std::string::npos ? 0 : clean.find_last_of('/') + 1);
      size_t dot = name.find_last_of('.');
      std::string ext = (dot == std::string::npos || dot == 0) ? std::string() : name.substr(dot);
      size_t ds = clean.find_last_of('/');
      std::string dir = ds == std::string::npos ? std::string() : clean.substr(0, ds);
      (void)sl;
      bool tr = !f.untracked();
      if (ImGui::BeginMenu("ignore（管理に入れない）")) {
        if (ImGui::MenuItem(isDir ? "このフォルダーを ignore する" : "このファイルを ignore する"))
          IgnorePattern("/" + clean + (isDir ? "/" : ""), clean, tr);
        if (!isDir && !ext.empty() && ImGui::MenuItem(("拡張子 *" + ext + " のファイルを、すべて ignore する").c_str()))
          IgnorePattern("*" + ext, "*" + ext, tr);
        if (!dir.empty() && ImGui::MenuItem(("フォルダー " + dir + "/ ごと ignore する").c_str()))
          IgnorePattern("/" + dir + "/", dir, tr);
        if (!isDir && ImGui::MenuItem(("同じ名前（" + name + "）を、どこでも ignore する").c_str()))
          IgnorePattern(name, ":(glob)**/" + name, tr);
        ImGui::Separator();
        if (ImGui::MenuItem(".gitignore に合うのに追跡中のファイルを、外す…")) ApplyIgnoreToTracked();
        if (ImGui::MenuItem(".gitignore を開く")) OpenGitignore();
        ImGui::EndMenu();
      }
      if (tr && ImGui::MenuItem("追跡をやめる（ファイルは残す）…"))
        Confirm(MakeOp("追跡をやめる", "ignore", "「" + f.path + "」を Git の管理から外します。\nファイルは手元に残ります。", {{"rm", "-r", "--cached", "--", clean}}, false, "追跡をやめる"));
    }
    ImGui::EndPopup();
  }
  ImDrawList* dl = ImGui::GetWindowDrawList();
  size_t slash = f.path.find_last_of('/');
  std::string name = slash == std::string::npos ? f.path : f.path.substr(slash + 1);
  std::string dir = slash == std::string::npos ? "" : f.path.substr(0, slash + 1);
  float textX = top.x + D(42);
  dl->PushClipRect(top, ImVec2(top.x + rowW - D(30), top.y + rowH), true);
  float ty = top.y + (rowH - fs) * 0.5f;
  dl->AddText(ImVec2(textX, ty), T.text, name.c_str());
  dl->AddText(ImVec2(textX + ImGui::CalcTextSize(name.c_str()).x + D(8), ty), T.dim, dir.c_str());
  dl->PopClipRect();
  char badge = f.staged() && f.x != ' ' ? f.x : (f.untracked() ? 'A' : f.y);
  StatusIcon(dl, ImVec2(top.x + rowW - D(16), top.y + rowH * 0.5f), badge);

  bool chk = f.staged();
  ImGui::PushStyleVar(ImGuiStyleVar_FramePadding, ImVec2(D(3), D(3)));
  float fh = ImGui::GetFrameHeight();
  ImGui::SetCursorScreenPos(ImVec2(top.x + D(12), top.y + (rowH - fh) * 0.5f));
  if (ImGui::Checkbox("##c", &chk)) {
    if (f.staged()) RunOp("ステージを外す", {{"restore", "--staged", "--", f.path}}, false, true);
    else RunOp("ステージ", {{"add", "--", f.path}}, false, true);
  }
  ImGui::PopStyleVar();
  ImGui::SetCursorScreenPos(ImVec2(top.x, top.y + rowH));
  ImGui::Dummy(ImVec2(0, 0));
  ImGui::PopID();
}

static void DrawChangesSidebar(float w, float h) {
  const RepoStatus& st = S.data.status;
  std::vector<const FileChange*> conf, files;
  int nStaged = 0;
  for (const auto& f : st.files) {
    if (f.conflicted) { conf.push_back(&f); continue; }
    files.push_back(&f);
    if (f.staged()) ++nStaged;
  }
  float boxH = D(236);

  // ヘッダー：すべて選ぶチェック、件数、「…」
  ImGui::SetCursorPos(ImVec2(D(10), ImGui::GetCursorPosY() + D(8)));
  bool all = !files.empty() && nStaged == (int)files.size();
  bool some = nStaged > 0 && !all;
  ImGui::PushStyleVar(ImGuiStyleVar_FramePadding, ImVec2(D(3), D(3)));
  if (some) ImGui::PushItemFlag(ImGuiItemFlags_MixedValue, true);
  bool allChk = all;
  if (ImGui::Checkbox("##all", &allChk) && !files.empty()) {
    if (all) RunOp("ステージを外す", {{"restore", "--staged", "--", "."}}, false, true);
    else RunOp("ステージ", {{"add", "-A"}}, false, true);
  }
  if (some) ImGui::PopItemFlag();
  ImGui::PopStyleVar();
  ImGui::SameLine(0, D(8));
  ImGui::AlignTextToFramePadding();
  ImGui::PushFont(S.bold, 0.0f);
  ImGui::Text("%d 件の変更", (int)files.size());
  ImGui::PopFont();
  ImGui::SameLine(0, D(6));
  Help("stage");
  float menuW = ImGui::CalcTextSize("スタッシュ").x + D(24);
  ImGui::SameLine(w - menuW - D(10));
  if (ImGui::SmallButton("スタッシュ")) ImGui::OpenPopup("##stashmenu");
  if (ImGui::BeginPopup("##stashmenu")) {
    if (ImGui::MenuItem("変更をスタッシュにしまう…", nullptr, false, !st.files.empty() && !S.busy)) {
      S.stashMsg[0] = 0;
      S.stashUntracked = false;
      S.openStash = true;
    }
    ImGui::Separator();
    if (S.data.stashes.empty()) ImGui::TextDisabled("しまってある変更は、ありません");
    for (const auto& s : S.data.stashes) {
      if (ImGui::BeginMenu(s.subject.c_str())) {
        if (ImGui::MenuItem("適用（一覧には残す）"))
          Confirm(MakeOp("スタッシュを適用", "stash", "しまってあった変更を、作業中のファイルに戻します。一覧には残ります。",
                         {{"stash", "apply", s.ref}}, false, "適用する"));
        if (ImGui::MenuItem("ポップ（戻して一覧から消す）"))
          Confirm(MakeOp("スタッシュをポップ", "stash", "しまってあった変更を、作業中のファイルに戻して、一覧から消します。",
                         {{"stash", "pop", s.ref}}, false, "戻す"));
        if (ImGui::MenuItem("捨てる"))
          Confirm(MakeOp("スタッシュを捨てる", "stash", "しまってあった変更を捨てます。元に戻せません。",
                         {{"stash", "drop", s.ref}}, true, "捨てる"));
        ImGui::EndMenu();
      }
    }
    ImGui::EndPopup();
  }
  ImGui::Separator();

  ImGui::BeginChild("##files", ImVec2(0, h - ImGui::GetCursorPosY() - boxH), false);
  if (!conf.empty()) {
    ImGui::SetCursorPosX(D(12));
    ImGui::PushFont(S.bold, 0.0f);
    ImGui::TextColored(V4(T.del), "競合しているファイル  %d", (int)conf.size());
    ImGui::PopFont();
    ImGui::SameLine(0, D(8));
    Help("conflict");
    ImGui::SetCursorPosX(D(12));
    ImGui::PushTextWrapPos(w - D(12));
    ImGui::TextWrapped("同じ場所を、あなたと相手が別々に変えています。");
    ImGui::PopTextWrapPos();
    ImGui::SetCursorPosX(D(12));
    if (Btn("競合を解決する", !S.busy, true)) OpenResolve(false, false);
    for (const auto* f : conf) {
      ImGui::SetCursorPosX(D(12));
      ImGui::TextColored(V4(T.del), "U");
      ImGui::SameLine();
      ImGui::TextUnformatted(f->path.c_str());
    }
    ImGui::Separator();
  }
  if (files.empty() && conf.empty()) {
    ImGui::SetCursorPos(ImVec2(D(16), D(24)));
    ImGui::TextDisabled("変更はありません");
  }
  for (const auto* f : files) ChangeRow(*f);
  ImGui::EndChild();

  // コミット欄
  ImGui::Separator();
  ImGui::SetCursorPosX(D(12));
  ImGui::Dummy(ImVec2(0, D(2)));
  ImGui::SetCursorPosX(D(12));
  ImGui::SetNextItemWidth(w - D(24));
  ImGui::InputTextWithHint("##sum", "要約（必須）", S.summary, sizeof S.summary);
  ImGui::SetCursorPosX(D(12));
  ImGui::InputTextMultiline("##body", S.body, sizeof S.body, ImVec2(w - D(24), D(56)));
  if (S.body[0] == 0 && !ImGui::IsItemActive()) {
    ImVec2 mn = ImGui::GetItemRectMin();
    ImGui::GetWindowDrawList()->AddText(ImVec2(mn.x + D(10), mn.y + D(6)), T.dim, "説明（なくても大丈夫）");
  }
  ImGui::SetCursorPosX(D(12));
  ImGui::Checkbox("直前のコミットを直す", &S.amend);
  ImGui::SameLine(0, D(6));
  Help("amend");
  bool anyFiles = !st.files.empty();
  bool canCommit = !S.busy && (anyFiles || S.amend) && (Trim(S.summary).size() > 0 || S.amend);
  float bw = w - D(24) - D(34);
  std::string cl = nStaged > 0 ? CurBranch() + " にコミット（" + std::to_string(nStaged) + "）" : CurBranch() + " にコミット";
  ImGui::SetCursorPosX(D(12));
  if (Btn(cl.c_str(), canCommit, true, ImVec2(bw, 0))) DoCommit(false);
  ImGui::SameLine(0, D(4));
  Help("commit");
  ImGui::SetCursorPosX(D(12));
  if (Btn("コミットしてプッシュ", canCommit, false, ImVec2(bw, 0))) DoCommit(true);
  ImGui::SameLine(0, D(4));
  Help("commitpush");
  std::string note;
  if (nStaged == 0 && !files.empty() && S.set.stageAllIfEmpty) note = "チェックが 1 つもないので、変更 " + std::to_string(files.size()) + " 件すべてを、コミットします。";
  else if (nStaged == 0 && !files.empty()) note = "コミットに入れるファイルに、チェックを入れてください。";
  if (!note.empty()) {
    ImGui::SetCursorPosX(D(12));
    ImGui::PushTextWrapPos(w - D(12));
    ImGui::TextDisabled("%s", note.c_str());
    ImGui::PopTextWrapPos();
  }
}

static float DrawChip(ImDrawList* dl, ImVec2 pos, const RefLabel& r, float h, float maxX) {
  ImU32 fg = r.kind == 2 ? T.tag : r.kind == 1 ? T.remote : T.accent;
  std::string t = r.name;
  float sfs = ImGui::GetFontSize() * 0.82f;
  ImVec2 ts = ImGui::CalcTextSize(t.c_str());
  ts.x *= 0.82f;
  float w = ts.x + D(12);
  if (pos.x + w > maxX) return 0;
  bool solid = r.head && r.kind == 0;
  dl->AddRectFilled(pos, ImVec2(pos.x + w, pos.y + h), solid ? fg : Alpha(fg, 0.2f), D(4));
  dl->AddText(S.font, sfs, ImVec2(pos.x + D(6), pos.y + (h - sfs) * 0.5f), solid ? T.accentText : fg, t.c_str());
  return w + D(4);
}

static void DrawHistorySidebar(float w, float h) {
  const auto& cs = S.data.commits;
  if (cs.empty()) {
    ImGui::SetCursorPos(ImVec2(D(16), D(24)));
    ImGui::TextDisabled("まだコミットがありません");
    return;
  }
  bool hasMore = (int)cs.size() >= S.nCommits;
  int total = (int)cs.size() + (hasMore ? 1 : 0);
  float fs = ImGui::GetFontSize();
  float rowH = fs * 2.9f;
  ImGui::BeginChild("##hlist", ImVec2(0, 0), false);
  ImGui::PushStyleVar(ImGuiStyleVar_ItemSpacing, ImVec2(0, 0));
  ImGuiListClipper clip;
  clip.Begin(total, rowH);
  ImDrawList* dl = ImGui::GetWindowDrawList();
  while (clip.Step()) {
    for (int i = clip.DisplayStart; i < clip.DisplayEnd; ++i) {
      ImGui::PushID(i);
      ImVec2 p = ImGui::GetCursorScreenPos();
      float rw = ImGui::GetContentRegionAvail().x;
      if (i >= (int)cs.size()) {
        if (ImGui::Selectable("##more", false, 0, ImVec2(0, rowH))) { S.nCommits += 1500; Reload(true); }
        dl->AddText(ImVec2(p.x + D(14), p.y + (rowH - fs) * 0.5f), T.dim, "さらに古いコミットを読み込む");
      } else {
        const Commit& c = cs[(size_t)i];
        bool selected = S.sel == Sel::Commit && S.selHash == c.hash;
        if (ImGui::Selectable("##row", selected, 0, ImVec2(0, rowH))) SelectCommit(c.hash);
        if (ImGui::IsItemClicked(ImGuiMouseButton_Right)) SelectCommit(c.hash);
        if (selected) dl->AddRectFilled(p, ImVec2(p.x + D(3), p.y + rowH), T.accent);
        dl->PushClipRect(p, ImVec2(p.x + rw - D(8), p.y + rowH), true);
        dl->AddText(ImVec2(p.x + D(14), p.y + rowH * 0.5f - fs * 1.05f), T.text, c.subject.c_str());
        std::string meta = c.author + " · " + FormatRelTime(c.time);
        float y2 = p.y + rowH * 0.5f + fs * 0.12f;
        dl->AddText(S.font, fs * 0.84f, ImVec2(p.x + D(14), y2), T.dim, meta.c_str());
        float x = p.x + D(14) + ImGui::CalcTextSize(meta.c_str()).x * 0.84f + D(8);
        for (const auto& r : c.refs) {
          if (r.name == "HEAD" && c.refs.size() > 1) continue;
          float cw = DrawChip(dl, ImVec2(x, y2 - D(1)), r, fs * 1.15f, p.x + rw - D(8));
          if (cw == 0) break;
          x += cw;
        }
        dl->PopClipRect();
        dl->AddLine(ImVec2(p.x, p.y + rowH), ImVec2(p.x + rw, p.y + rowH), Alpha(T.line, 0.5f));
        if (ImGui::BeginPopupContextItem("ctx")) {
          TargetMenu(c.hash, ShortHash(c.hash), true, 0);
          ImGui::Separator();
          if (ImGui::MenuItem("ハッシュをコピー")) CopyText(c.hash);
          ImGui::EndPopup();
        }
      }
      ImGui::PopID();
    }
  }
  ImGui::PopStyleVar();
  ImGui::EndChild();
  (void)w;
  (void)h;
}

static void DrawSidebar(float w, float h) {
  ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.panel));
  ImGui::PushStyleVar(ImGuiStyleVar_WindowPadding, ImVec2(0, 0));
  ImGui::BeginChild("##side", ImVec2(w, h), false, ImGuiWindowFlags_NoScrollbar);
  if (S.cur >= 0 && S.loaded && S.loadError.empty()) {
    DrawSidebarTabs(w);
    float rest = h - ImGui::GetCursorPosY();
    if (S.tab == 0) DrawChangesSidebar(w, rest);
    else DrawHistorySidebar(w, rest);
  }
  ImGui::EndChild();
  ImGui::PopStyleVar();
  ImGui::PopStyleColor();
}

// ---------------------------------------------------------------- 右：差分

static void DrawDiff(float w, float h) {
  ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.panel));
  ImGui::BeginChild("##diff", ImVec2(w, h), ImGuiChildFlags_AlwaysUseWindowPadding, ImGuiWindowFlags_NoScrollbar);
  ImGui::PushFont(S.bold, 0.0f);
  ImGui::AlignTextToFramePadding();
  ImGui::TextUnformatted(S.diff.title.c_str());
  ImGui::PopFont();
  ImGui::SameLine();
  ImGui::AlignTextToFramePadding();
  if (!S.diff.loading) {
    ImGui::TextColored(V4(T.add), "+%d", S.diff.add);
    ImGui::SameLine();
    ImGui::TextColored(V4(T.del), "−%d", S.diff.del);
  }
  ImGui::Separator();
  if (S.diff.loading) {
    Spinner(D(7));
    ImGui::SameLine();
    ImGui::TextDisabled("差分を読み込み中…");
  } else if (S.diff.lines.empty()) {
    ImGui::TextDisabled("%s", S.diff.note.c_str());
  } else {
    ImGui::PushFont(S.mono, S.set.fontSize * 0.94f);
    ImGui::BeginChild("##difflines", ImVec2(0, 0), false, ImGuiWindowFlags_HorizontalScrollbar);
    float lh = ImGui::GetTextLineHeightWithSpacing();
    float numW = ImGui::CalcTextSize("00000").x + D(6);
    ImGui::PushStyleVar(ImGuiStyleVar_ItemSpacing, ImVec2(0, 0));
    ImGuiListClipper clip;
    clip.Begin((int)S.diff.lines.size(), lh);
    ImDrawList* dl = ImGui::GetWindowDrawList();
    float maxW = ImGui::GetContentRegionAvail().x;
    while (clip.Step()) {
      for (int i = clip.DisplayStart; i < clip.DisplayEnd; ++i) {
        const DiffLine& l = S.diff.lines[(size_t)i];
        ImVec2 p = ImGui::GetCursorScreenPos();
        ImGui::Dummy(ImVec2(maxW, lh));
        ImU32 bg = 0, fg = T.text;
        if (l.type == '+') bg = T.addBg;
        else if (l.type == '-') bg = T.delBg;
        else if (l.type == '@') { bg = T.hunkBg; fg = T.accent; }
        else if (l.type == 'h') fg = T.dim;
        if (bg) dl->AddRectFilled(p, ImVec2(p.x + std::max(maxW, 4000.0f), p.y + lh), bg);
        char num[32];
        if (l.type == '+' || l.type == '-' || l.type == ' ') {
          if (l.oldNo) { snprintf(num, sizeof num, "%5d", l.oldNo); dl->AddText(p, T.dim, num); }
          if (l.newNo) { snprintf(num, sizeof num, "%5d", l.newNo); dl->AddText(ImVec2(p.x + numW, p.y), T.dim, num); }
          const char* mark = l.type == '+' ? "+" : l.type == '-' ? "−" : " ";
          dl->AddText(ImVec2(p.x + numW * 2 + D(4), p.y), l.type == '+' ? T.add : l.type == '-' ? T.del : T.dim, mark);
          dl->AddText(ImVec2(p.x + numW * 2 + D(20), p.y), fg, l.text.c_str());
        } else {
          dl->AddText(ImVec2(p.x + D(6), p.y), fg, l.text.c_str());
        }
      }
    }
    ImGui::PopStyleVar();
    ImGui::EndChild();
    ImGui::PopFont();
  }
  ImGui::EndChild();
  ImGui::PopStyleColor();
}

// 変更が 1 つもないとき（GitHub Desktop の「No local changes」にあたる画面）
static void DrawNoChanges(float w, float h) {
  const RepoStatus& st = S.data.status;
  ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.panel));
  ImGui::BeginChild("##nochange", ImVec2(w, h), false);
  float cw = std::min(w - D(60), D(560));
  float x0 = (w - cw) * 0.5f;
  ImGui::SetCursorPos(ImVec2(x0, D(60)));
  ImGui::PushFont(S.bold, S.set.fontSize * 1.6f);
  ImGui::TextUnformatted("変更はありません");
  ImGui::PopFont();
  ImGui::SetCursorPosX(x0);
  ImGui::PushTextWrapPos(x0 + cw);
  ImGui::TextDisabled("作業中のファイルは、最後のコミットと同じです。次にできることを、いくつか挙げます。");
  ImGui::PopTextWrapPos();
  ImGui::Dummy(ImVec2(0, D(16)));

  auto card = [&](const char* title, const std::string& text, const char* button, std::function<void()> fn, bool primary) {
    ImGui::SetCursorPosX(x0);
    ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.panel2));
    ImGui::BeginChild(title, ImVec2(cw, D(86)), ImGuiChildFlags_AlwaysUseWindowPadding | ImGuiChildFlags_Borders);
    ImGui::PushFont(S.bold, 0.0f);
    ImGui::TextUnformatted(title);
    ImGui::PopFont();
    ImGui::PushTextWrapPos(cw - D(190));
    ImGui::TextDisabled("%s", text.c_str());
    ImGui::PopTextWrapPos();
    ImGui::SameLine(cw - D(170));
    ImGui::SetCursorPosY(D(26));
    if (Btn(button, !S.busy, primary, ImVec2(D(150), 0))) fn();
    ImGui::EndChild();
    ImGui::PopStyleColor();
    ImGui::Dummy(ImVec2(0, D(8)));
  };
  if (st.behind > 0)
    card("リモートの変更を取り込む", "リモートに、" + std::to_string(st.behind) + " 件の新しいコミットがあります。", "Pull", [] { DoPull(); }, true);
  if (st.ahead > 0)
    card("コミットをリモートに送る", "まだ送っていないコミットが、" + std::to_string(st.ahead) + " 件あります。", "Push", [] { DoPush(); }, st.behind == 0);
  if (st.ahead == 0 && st.behind == 0)
    card("リモートを確認する", "ほかの人が push していないか、見に行きます。作業中のファイルは変わりません。", "Fetch", [] { DoFetch(); }, true);
  card("エディターで開く", "このリポジトリのフォルダーを、関連付けられたアプリで開きます。", "開く", [] { OpenInShell(""); }, false);
  card("エクスプローラーで表示", "このリポジトリのフォルダーを、エクスプローラーで開きます。", "表示", [] { RevealInExplorer(""); }, false);
  ImGui::EndChild();
  ImGui::PopStyleColor();
}

// リポジトリが 1 つも登録されていないとき（GitHub Desktop の「Let's get started!」）
static void DrawWelcome(float w, float h) {
  ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.panel));
  ImGui::BeginChild("##welcome", ImVec2(w, h), false);
  float cw = std::min(w - D(60), D(520));
  float x0 = (w - cw) * 0.5f;
  ImGui::SetCursorPos(ImVec2(x0, D(90)));
  ImGui::PushFont(S.bold, S.set.fontSize * 1.8f);
  ImGui::TextUnformatted("はじめましょう");
  ImGui::PopFont();
  ImGui::SetCursorPosX(x0);
  ImGui::PushTextWrapPos(x0 + cw);
  ImGui::TextDisabled("リポジトリを追加すると、変更の確認、コミット、リモートとのやり取りが、この画面でできます。");
  ImGui::PopTextWrapPos();
  ImGui::Dummy(ImVec2(0, D(18)));
  ImGui::SetCursorPosX(x0);
  if (Btn("手元のフォルダーを追加", true, true, ImVec2(cw, D(40)))) Defer([] { std::string d = PickFolder(S.hwnd); if (!d.empty()) AddRepo(d, true); });
  ImGui::SetCursorPosX(x0);
  if (Btn("リモートからクローン", true, false, ImVec2(cw - D(34), D(40)))) S.openClone = true;
  ImGui::SameLine(0, D(4));
  Help("clone");
  ImGui::SetCursorPosX(x0);
  if (Btn("新しく作る（git init）", true, false, ImVec2(cw, D(40)))) Defer([] { std::string d = PickFolder(S.hwnd); if (!d.empty()) InitRepo(d); });
  ImGui::EndChild();
  ImGui::PopStyleColor();
}

static void DrawHistoryMain(float w, float h) {
  const Commit* c = nullptr;
  for (const auto& x : S.data.commits) if (x.hash == S.selHash) { c = &x; break; }
  ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.panel));
  ImGui::BeginChild("##hmain", ImVec2(w, h), ImGuiChildFlags_AlwaysUseWindowPadding, ImGuiWindowFlags_NoScrollbar);
  if (!c) { ImGui::TextDisabled("左の一覧から、コミットを選んでください。"); ImGui::EndChild(); ImGui::PopStyleColor(); return; }
  ImGui::PushFont(S.bold, S.set.fontSize * 1.2f);
  ImGui::PushTextWrapPos(w - D(30));
  ImGui::TextWrapped("%s", c->subject.c_str());
  ImGui::PopTextWrapPos();
  ImGui::PopFont();
  ImGui::PushFont(S.mono, S.set.fontSize * 0.92f);
  ImGui::TextColored(V4(T.accent), "%s", ShortHash(c->hash).c_str());
  ImGui::PopFont();
  ImGui::SameLine();
  if (ImGui::SmallButton("コピー")) CopyText(c->hash);
  if (S.detailLoading) {
    ImGui::SameLine();
    Spinner(D(7));
  } else if (S.detail.ok) {
    ImGui::SameLine(0, D(12));
    ImGui::TextDisabled("%s  <%s>   %s", S.detail.author.c_str(), S.detail.email.c_str(), S.detail.date.c_str());
    if (c->parents.size() > 1) { ImGui::SameLine(0, D(10)); ImGui::TextColored(V4(T.accent), "マージコミット"); }
    // 件名の行を除いた、本文
    std::string body = S.detail.message;
    size_t nl = body.find('\n');
    body = nl == std::string::npos ? "" : Trim(body.substr(nl + 1));
    if (!body.empty()) {
      ImGui::PushTextWrapPos(w - D(30));
      ImGui::TextWrapped("%s", body.c_str());
      ImGui::PopTextWrapPos();
    }
  }
  ImGui::Separator();
  if (!S.detail.ok) {
    ImGui::EndChild();
    ImGui::PopStyleColor();
    return;
  }
  // 変わったファイルの一覧と、差分
  std::string suffix = "（" + ShortHash(c->hash) + "）";
  bool valid = S.diff.open && S.diff.title.size() >= suffix.size() && S.diff.title.compare(S.diff.title.size() - suffix.size(), suffix.size(), suffix) == 0;
  if (!valid && !S.detail.files.empty()) {
    const FileEntry& f = S.detail.files[0];
    DiffRequest rq;
    rq.kind = DiffRequest::CommitDiff;
    rq.hash = c->hash;
    rq.parent = S.detail.parent;
    rq.path = f.path;
    rq.orig = f.orig;
    OpenDiff(rq, f.path + suffix);
  }
  float listW = std::min(D(300), w * 0.35f);
  ImGui::BeginChild("##hfiles", ImVec2(listW, 0), false);
  ImGui::PushFont(S.bold, 0.0f);
  ImGui::Text("変わったファイル  %d", (int)S.detail.files.size());
  ImGui::PopFont();
  for (const auto& f : S.detail.files) {
    ImGui::PushID(f.path.c_str());
    float rowH = ImGui::GetFontSize() * 1.9f;
    ImVec2 p = ImGui::GetCursorScreenPos();
    float rowW = ImGui::GetContentRegionAvail().x;
    std::string title = f.path + suffix;
    if (ImGui::Selectable("##f", S.diff.open && S.diff.title == title, 0, ImVec2(rowW, rowH))) {
      DiffRequest rq;
      rq.kind = DiffRequest::CommitDiff;
      rq.hash = c->hash;
      rq.parent = S.detail.parent;
      rq.path = f.path;
      rq.orig = f.orig;
      OpenDiff(rq, title);
    }
    ImDrawList* dl = ImGui::GetWindowDrawList();
    size_t slash = f.path.find_last_of('/');
    std::string name = slash == std::string::npos ? f.path : f.path.substr(slash + 1);
    std::string dir = slash == std::string::npos ? "" : f.path.substr(0, slash + 1);
    float ty = p.y + (rowH - ImGui::GetFontSize()) * 0.5f;
    dl->PushClipRect(p, ImVec2(p.x + rowW - D(30), p.y + rowH), true);
    dl->AddText(ImVec2(p.x + D(4), ty), T.text, name.c_str());
    dl->AddText(ImVec2(p.x + D(4) + ImGui::CalcTextSize(name.c_str()).x + D(8), ty), T.dim, dir.c_str());
    dl->PopClipRect();
    StatusIcon(dl, ImVec2(p.x + rowW - D(16), p.y + rowH * 0.5f), f.st);
    if (ImGui::BeginPopupContextItem("ctx")) {
      if (ImGui::MenuItem("パスをコピー")) CopyText(f.path);
      ImGui::EndPopup();
    }
    ImGui::PopID();
  }
  ImGui::EndChild();
  ImGui::SameLine(0, D(8));
  if (S.diff.open) DrawDiff(0, 0);
  ImGui::EndChild();
  ImGui::PopStyleColor();
}

static void DrawMain(float w, float h) {
  if (S.cur < 0) { DrawWelcome(w, h); return; }
  if (!S.loadError.empty()) {
    ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.panel));
    ImGui::BeginChild("##err0", ImVec2(w, h), false);
    ImGui::SetCursorPos(ImVec2(D(40), D(60)));
    ImGui::TextColored(V4(T.del), "このフォルダーを開けませんでした");
    ImGui::SetCursorPosX(D(40));
    ImGui::TextWrapped("%s", S.loadError.c_str());
    ImGui::EndChild();
    ImGui::PopStyleColor();
    return;
  }
  if (!S.loaded) {
    ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.panel));
    ImGui::BeginChild("##loading", ImVec2(w, h), false);
    ImGui::SetCursorPos(ImVec2(D(30), D(30)));
    Spinner(D(7));
    ImGui::SameLine();
    ImGui::TextDisabled("読み込み中…");
    ImGui::EndChild();
    ImGui::PopStyleColor();
    return;
  }
  if (S.tab == 1) { DrawHistoryMain(w, h); return; }
  // 「変更」タブ：最初のファイルの差分を、自動で出す
  std::vector<const FileChange*> files;
  for (const auto& f : S.data.status.files) if (!f.conflicted) files.push_back(&f);
  if (files.empty()) {
    if (S.diff.open) CloseDiff();
    DrawNoChanges(w, h);
    return;
  }
  bool valid = false;
  for (const auto* f : files) if (S.diff.open && S.diff.title == f->path) valid = true;
  if (!valid) OpenChangeDiff(*files[0]);
  DrawDiff(w, h);
}

// ================================================================ 下：ログと状態バー

static void DrawLog(float h) {
  ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.bg));
  ImGui::BeginChild("##log", ImVec2(0, h), ImGuiChildFlags_AlwaysUseWindowPadding);
  ImGui::TextDisabled("実行した git のコマンド（画面の操作が、実際にはこのコマンドになっています）");
  ImGui::PushFont(S.mono, S.set.fontSize * 0.92f);
  for (const auto& e : S.log) {
    ImGui::TextColored(V4(e.code == 0 ? T.accent : T.del), "$ %s", e.cmd.c_str());
    if (!e.out.empty()) {
      ImGui::PushStyleColor(ImGuiCol_Text, V4(T.dim));
      ImGui::TextWrapped("%s", e.out.c_str());
      ImGui::PopStyleColor();
    }
  }
  ImGui::PopFont();
  if (S.logScrollEnd) { ImGui::SetScrollHereY(1.0f); S.logScrollEnd = false; }
  ImGui::EndChild();
  ImGui::PopStyleColor();
}

static void DrawStatusBar() {
  ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.bg));
  ImGui::PushStyleVar(ImGuiStyleVar_WindowPadding, ImVec2(D(12), D(4)));
  ImGui::BeginChild("##status", ImVec2(0, ImGui::GetFrameHeight() + D(2)), ImGuiChildFlags_AlwaysUseWindowPadding,
                    ImGuiWindowFlags_NoScrollbar);
  ImGui::AlignTextToFramePadding();
  if (S.busy) {
    Spinner(D(6));
    ImGui::SameLine();
    ImGui::Text("%s を実行しています…", S.busyLabel.c_str());
  } else if (S.fetching) {
    Spinner(D(6));
    ImGui::SameLine();
    ImGui::TextDisabled("リモートを確認しています…");
  } else if (S.loading && !S.loaded) {
    Spinner(D(6));
    ImGui::SameLine();
    ImGui::TextDisabled("読み込み中…");
  } else if (ImGui::GetTime() < S.statusUntil) {
    ImGui::TextColored(V4(S.statusErr ? T.del : T.add), "%s", S.statusText.c_str());
  } else if (S.cur >= 0 && S.loaded) {
    ImGui::TextDisabled("%s", CurrentPath().c_str());
  }
  const char* logLabel = S.set.showLog ? "ログを閉じる" : "ログ";
  float lw = ImGui::CalcTextSize(logLabel).x + D(20);
  ImGui::SameLine(ImGui::GetWindowWidth() - lw - D(12));
  if (ImGui::SmallButton(logLabel)) { S.set.showLog = !S.set.showLog; S.logScrollEnd = true; SaveSettings(); }
  ImGui::EndChild();
  ImGui::PopStyleVar();
  ImGui::PopStyleColor();
}

// ================================================================ ダイアログ

static bool BeginModal(const char* name, bool* request, float w, float h, bool* pOpen = nullptr) {
  if (*request) { ImGui::OpenPopup(name); *request = false; }
  ImGui::SetNextWindowPos(ImGui::GetMainViewport()->GetCenter(), ImGuiCond_Appearing, ImVec2(0.5f, 0.5f));
  ImGui::SetNextWindowSize(ImVec2(D(w), h > 0 ? D(h) : 0), ImGuiCond_Appearing);
  return ImGui::BeginPopupModal(name, pOpen, ImGuiWindowFlags_NoSavedSettings);
}

static void Paragraphs(const char* body) {
  std::string s = body;
  size_t i = 0;
  while (i < s.size()) {
    size_t j = s.find("\n\n", i);
    std::string para = s.substr(i, j == std::string::npos ? std::string::npos : j - i);
    if (!para.empty()) { ImGui::TextWrapped("%s", para.c_str()); ImGui::Spacing(); }
    if (j == std::string::npos) break;
    i = j + 2;
  }
}

static void CommandBox(const std::string& text, float maxH = 0) {
  ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.bg));
  int lines = 1;
  for (char c : text) if (c == '\n') ++lines;
  float h = maxH > 0 ? maxH : lines * ImGui::GetTextLineHeightWithSpacing() + D(16);
  ImGui::BeginChild("##cmdbox", ImVec2(0, h), ImGuiChildFlags_AlwaysUseWindowPadding);
  ImGui::PushFont(S.mono, S.set.fontSize * 0.94f);
  ImGui::TextColored(V4(T.accent), "%s", text.c_str());
  ImGui::PopFont();
  ImGui::EndChild();
  ImGui::PopStyleColor();
}

static void DrawHelpPopup() {
  if (S.openHelp) { ImGui::OpenPopup("ヘルプ"); S.openHelp = false; }
  ImGui::SetNextWindowPos(ImGui::GetMainViewport()->GetCenter(), ImGuiCond_Appearing, ImVec2(0.5f, 0.5f));
  ImGui::SetNextWindowSize(ImVec2(D(560), 0), ImGuiCond_Appearing);
  bool open = true;
  if (ImGui::BeginPopupModal("ヘルプ", &open, ImGuiWindowFlags_NoSavedSettings | ImGuiWindowFlags_NoTitleBar)) {
    const HelpEntry* h = FindHelp(S.helpKey.c_str());
    if (h) {
      ImGui::PushFont(S.bold, S.set.fontSize * 1.25f);
      ImGui::TextColored(V4(T.accent), "%s", h->title);
      ImGui::PopFont();
      ImGui::Spacing();
      ImGui::PushTextWrapPos(D(530));
      Paragraphs(h->body);
      ImGui::PopTextWrapPos();
      ImGui::TextDisabled("実際に実行されるコマンド");
      CommandBox(h->command);
      if (h->caution) {
        ImGui::Spacing();
        ImGui::PushStyleColor(ImGuiCol_Text, V4(T.del));
        ImGui::PushTextWrapPos(D(530));
        ImGui::TextWrapped("気をつけること：%s", h->caution);
        ImGui::PopTextWrapPos();
        ImGui::PopStyleColor();
      }
    } else {
      ImGui::TextUnformatted("この項目の説明は、まだありません。");
    }
    ImGui::Spacing();
    if (ImGui::Button("閉じる", ImVec2(D(100), 0)) || ImGui::IsKeyPressed(ImGuiKey_Escape)) ImGui::CloseCurrentPopup();
    ImGui::EndPopup();
  }
}

static void DrawConfirmPopup() {
  if (BeginModal("確認", &S.openConfirm, 520, 0)) {
    const PendingOp& op = S.pending;
    ImGui::PushFont(S.bold, S.set.fontSize * 1.15f);
    ImGui::TextUnformatted(op.title.c_str());
    ImGui::PopFont();
    ImGui::SameLine(0, D(8));
    Help(op.helpKey.c_str());
    ImGui::Spacing();
    ImGui::PushTextWrapPos(D(490));
    ImGui::TextWrapped("%s", op.detail.c_str());
    ImGui::PopTextWrapPos();
    ImGui::Spacing();
    ImGui::TextDisabled("実行するコマンド");
    std::string cmds;
    for (size_t i = 0; i < op.cmds.size(); ++i) cmds += (i ? "\n" : "") + CommandLine(op.cmds[i]);
    CommandBox(cmds);
    ImGui::Spacing();
    if (op.danger) {
      ImGui::PushStyleColor(ImGuiCol_Button, V4(T.del));
      ImGui::PushStyleColor(ImGuiCol_Text, V4(Rgb(0xffffff)));
    }
    bool go = ImGui::Button(op.okLabel.c_str(), ImVec2(D(150), 0));
    if (op.danger) ImGui::PopStyleColor(2);
    ImGui::SameLine();
    bool cancel = ImGui::Button("やめる", ImVec2(D(100), 0)) || ImGui::IsKeyPressed(ImGuiKey_Escape);
    if (go) {
      PendingOp copy = op;
      ImGui::CloseCurrentPopup();
      RunOp(copy.title, copy.cmds);
    } else if (cancel) {
      ImGui::CloseCurrentPopup();
    }
    ImGui::EndPopup();
  }
}

static void DrawNewBranchPopup() {
  bool appearing = S.openNewBranch;
  if (BeginModal("ブランチを作る", &S.openNewBranch, 480, 0)) {
    if (appearing || ImGui::IsWindowAppearing()) ImGui::SetKeyboardFocusHere();
    ImGui::PushFont(S.bold, S.set.fontSize * 1.15f);
    ImGui::TextUnformatted("ブランチを作る");
    ImGui::PopFont();
    ImGui::SameLine(0, D(8));
    Help("branch");
    ImGui::Spacing();
    ImGui::TextDisabled("名前（空白は使えません。feature/xxx のように / で区切れます）");
    ImGui::SetNextItemWidth(-1);
    bool enter = ImGui::InputText("##bn", S.branchName, sizeof S.branchName, ImGuiInputTextFlags_EnterReturnsTrue);
    ImGui::TextDisabled("作り始める場所： %s", S.branchStart.empty() ? ("いまの位置（" + CurBranch() + "）").c_str() : ShortHash(S.branchStart).c_str());
    ImGui::Checkbox("作ってすぐ、そのブランチに切り替える", &S.branchSwitch);
    ImGui::Spacing();
    std::string name = Trim(S.branchName);
    bool bad = name.empty() || name.find(' ') != std::string::npos;
    if (Btn("作る", !bad, true, ImVec2(D(110), 0)) || (enter && !bad)) {
      Cmd c = S.branchSwitch ? Cmd{"switch", "-c", name} : Cmd{"branch", name};
      if (!S.branchStart.empty()) c.push_back(S.branchStart);
      ImGui::CloseCurrentPopup();
      RunOp("ブランチを作る", {c});
    }
    ImGui::SameLine();
    if (ImGui::Button("やめる", ImVec2(D(100), 0)) || ImGui::IsKeyPressed(ImGuiKey_Escape)) ImGui::CloseCurrentPopup();
    ImGui::EndPopup();
  }
}

static void DrawTagPopup() {
  if (BeginModal("タグを付ける", &S.openTag, 440, 0)) {
    if (ImGui::IsWindowAppearing()) ImGui::SetKeyboardFocusHere();
    ImGui::PushFont(S.bold, S.set.fontSize * 1.15f);
    ImGui::TextUnformatted("タグを付ける");
    ImGui::PopFont();
    ImGui::SameLine(0, D(8));
    Help("tag");
    ImGui::Spacing();
    ImGui::TextDisabled("タグの名前（例：v1.0）");
    ImGui::SetNextItemWidth(-1);
    bool enter = ImGui::InputText("##tn", S.tagName, sizeof S.tagName, ImGuiInputTextFlags_EnterReturnsTrue);
    ImGui::TextDisabled("付ける場所： %s", ShortHash(S.tagTarget).c_str());
    ImGui::Spacing();
    std::string name = Trim(S.tagName);
    bool bad = name.empty() || name.find(' ') != std::string::npos;
    if (Btn("付ける", !bad, true, ImVec2(D(110), 0)) || (enter && !bad)) {
      ImGui::CloseCurrentPopup();
      RunOp("タグを付ける", {{"tag", name, S.tagTarget}});
    }
    ImGui::SameLine();
    if (ImGui::Button("やめる", ImVec2(D(100), 0)) || ImGui::IsKeyPressed(ImGuiKey_Escape)) ImGui::CloseCurrentPopup();
    ImGui::EndPopup();
  }
}

static void DrawStashPopup() {
  if (BeginModal("スタッシュ", &S.openStash, 460, 0)) {
    if (ImGui::IsWindowAppearing()) ImGui::SetKeyboardFocusHere();
    ImGui::PushFont(S.bold, S.set.fontSize * 1.15f);
    ImGui::TextUnformatted("変更をしまう（スタッシュ）");
    ImGui::PopFont();
    ImGui::SameLine(0, D(8));
    Help("stash");
    ImGui::Spacing();
    ImGui::TextDisabled("メモ（なくても大丈夫）");
    ImGui::SetNextItemWidth(-1);
    bool enter = ImGui::InputText("##sm", S.stashMsg, sizeof S.stashMsg, ImGuiInputTextFlags_EnterReturnsTrue);
    ImGui::Checkbox("新しいファイル（未追跡）も含める", &S.stashUntracked);
    ImGui::Spacing();
    if (Btn("しまう", true, true, ImVec2(D(110), 0)) || enter) {
      Cmd c = {"stash", "push"};
      if (S.stashUntracked) c.push_back("-u");
      std::string m = Trim(S.stashMsg);
      if (!m.empty()) { c.push_back("-m"); c.push_back(m); }
      ImGui::CloseCurrentPopup();
      RunOp("スタッシュ", {c});
    }
    ImGui::SameLine();
    if (ImGui::Button("やめる", ImVec2(D(100), 0)) || ImGui::IsKeyPressed(ImGuiKey_Escape)) ImGui::CloseCurrentPopup();
    ImGui::EndPopup();
  }
}

static void DrawClonePopup() {
  if (BeginModal("クローン", &S.openClone, 560, 0)) {
    ImGui::PushFont(S.bold, S.set.fontSize * 1.15f);
    ImGui::TextUnformatted("リモートから、クローンする");
    ImGui::PopFont();
    ImGui::SameLine(0, D(8));
    Help("clone");
    ImGui::Spacing();
    ImGui::TextDisabled("リポジトリの URL");
    ImGui::SetNextItemWidth(-1);
    ImGui::InputTextWithHint("##cu", "https://github.com/ユーザー/リポジトリ.git", S.cloneUrl, sizeof S.cloneUrl);
    ImGui::TextDisabled("保存するフォルダー（この中に、リポジトリ名のフォルダーができます）");
    ImGui::SetNextItemWidth(-D(90));
    ImGui::InputText("##cd", S.cloneDir, sizeof S.cloneDir);
    ImGui::SameLine();
    if (ImGui::Button("選ぶ…", ImVec2(D(80), 0))) Defer([] { std::string d = PickFolder(S.hwnd); if (!d.empty()) snprintf(S.cloneDir, sizeof S.cloneDir, "%s", d.c_str()); });
    ImGui::Spacing();
    if (Btn("クローンする", !S.busy, true, ImVec2(D(140), 0))) { ImGui::CloseCurrentPopup(); CloneRepo(); }
    ImGui::SameLine();
    if (ImGui::Button("やめる", ImVec2(D(100), 0)) || ImGui::IsKeyPressed(ImGuiKey_Escape)) ImGui::CloseCurrentPopup();
    ImGui::EndPopup();
  }
}

static void DrawErrorPopup() {
  if (BeginModal("うまくいきませんでした", &S.openError, 560, 0)) {
    ImGui::PushFont(S.bold, S.set.fontSize * 1.15f);
    ImGui::TextColored(V4(T.del), "%s", S.errorTitle.c_str());
    ImGui::PopFont();
    ImGui::Spacing();
    if (!S.errorHint.empty()) {
      ImGui::PushTextWrapPos(D(530));
      ImGui::TextWrapped("%s", S.errorHint.c_str());
      ImGui::PopTextWrapPos();
      ImGui::Spacing();
    }
    ImGui::TextDisabled("Git からのメッセージ");
    ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.bg));
    ImGui::BeginChild("##err", ImVec2(0, D(130)), ImGuiChildFlags_AlwaysUseWindowPadding);
    ImGui::PushFont(S.mono, S.set.fontSize * 0.92f);
    ImGui::TextWrapped("%s", S.errorText.c_str());
    ImGui::PopFont();
    ImGui::EndChild();
    ImGui::PopStyleColor();
    ImGui::Spacing();
    if (ImGui::Button("閉じる", ImVec2(D(100), 0)) || ImGui::IsKeyPressed(ImGuiKey_Escape)) ImGui::CloseCurrentPopup();
    ImGui::SameLine();
    if (ImGui::Button("メッセージをコピー")) CopyText(S.errorText);
    ImGui::EndPopup();
  }
}

static void DrawSettingsPopup() {
  if (BeginModal("設定", &S.openSettings, 620, 560)) {
    ImGui::PushFont(S.bold, S.set.fontSize * 1.15f);
    ImGui::TextUnformatted("設定");
    ImGui::PopFont();
    ImGui::Spacing();
    bool changed = false;
    int theme = S.set.dark ? 0 : 1;
    ImGui::TextDisabled("見た目");
    if (ImGui::RadioButton("ダーク", theme == 0)) { S.set.dark = true; ApplyTheme(true); changed = true; }
    ImGui::SameLine();
    if (ImGui::RadioButton("ライト", theme == 1)) { S.set.dark = false; ApplyTheme(false); changed = true; }
    ImGui::SetNextItemWidth(D(200));
    if (ImGui::SliderFloat("文字の大きさ", &S.set.fontSize, 13.0f, 24.0f, "%.0f")) {
      ImGui::GetStyle().FontSizeBase = S.set.fontSize;
      changed = true;
    }
    ImGui::Separator();
    ImGui::TextDisabled("動き");
    changed |= ImGui::Checkbox("リポジトリを開いたとき、自動で Fetch する", &S.set.fetchOnOpen);
    ImGui::TextDisabled("開いている間の自動 Fetch / Pull");
    {
      static const int kMin[] = {0, 1, 3, 5, 10, 15, 30, 60};
      int idx = 3;
      for (int i = 0; i < 8; ++i) if (kMin[i] == S.set.autoMinutes) idx = i;
      std::string cur = S.set.autoMinutes == 0 ? "しない" : std::to_string(S.set.autoMinutes) + " 分ごと";
      ImGui::SetNextItemWidth(D(150));
      if (ImGui::BeginCombo("間隔", cur.c_str())) {
        for (int i = 0; i < 8; ++i) {
          std::string l = kMin[i] == 0 ? "しない" : std::to_string(kMin[i]) + " 分ごと";
          if (ImGui::Selectable(l.c_str(), i == idx)) { S.set.autoMinutes = kMin[i]; ResetAutoTimer(); changed = true; }
        }
        ImGui::EndCombo();
      }
      ImGui::BeginDisabled(S.set.autoMinutes == 0);
      changed |= ImGui::Checkbox("新しい変更があれば、安全なときだけ自動で Pull する", &S.set.autoPull);
      ImGui::EndDisabled();
      ImGui::TextDisabled("Pull は「手元に変更がなく、早送りできるとき」だけ行います。登録したリポジトリすべてが対象です。");
      ImGui::BeginDisabled(S.autoRunning || S.set.repos.empty());
      if (Btn("いま実行")) AutoSyncNow();
      ImGui::EndDisabled();
      ImGui::SameLine();
      if (S.autoRunning) ImGui::TextDisabled("実行中…");
      else if (S.lastAuto) ImGui::TextDisabled("最終 %s：%s", FormatRelTime(S.lastAuto).c_str(), S.autoText.c_str());
    }
    changed |= ImGui::Checkbox("ステージが空のとき、コミットは変更をすべて対象にする", &S.set.stageAllIfEmpty);
    ImGui::TextDisabled("Pull のしかた");
    changed |= ImGui::RadioButton("早送りだけ（安全）", &S.set.pullMode, 0);
    ImGui::SameLine();
    changed |= ImGui::RadioButton("リベース", &S.set.pullMode, 1);
    ImGui::SameLine();
    changed |= ImGui::RadioButton("マージ", &S.set.pullMode, 2);
    ImGui::Separator();
    ImGui::TextDisabled("Windows 起動時の自動同期");
    ImGui::SameLine(0, D(6));
    Help("autosync");
    bool startup = IsStartupRegistered();
    if (ImGui::Checkbox("Windows を起動したら、バックグラウンドで Fetch と Pull をする", &startup)) SetStartupRegistered(startup);
    ImGui::TextDisabled("同期するリポジトリ");
    ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.bg));
    ImGui::BeginChild("##syncrepos", ImVec2(0, D(100)), ImGuiChildFlags_AlwaysUseWindowPadding);
    for (size_t i = 0; i < S.set.repos.size(); ++i) {
      ImGui::PushID((int)i);
      changed |= ImGui::Checkbox((BaseName(S.set.repos[i].path) + "   " + S.set.repos[i].path).c_str(), &S.set.repos[i].autoSync);
      ImGui::PopID();
    }
    if (S.set.repos.empty()) ImGui::TextDisabled("まだリポジトリがありません。");
    ImGui::EndChild();
    ImGui::PopStyleColor();
    ImGui::TextDisabled("前回までの自動同期の記録");
    ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.bg));
    ImGui::BeginChild("##synclog", ImVec2(0, D(110)), ImGuiChildFlags_AlwaysUseWindowPadding);
    ImGui::PushFont(S.mono, S.set.fontSize * 0.9f);
    ImGui::TextWrapped("%s", S.autoSyncLog.empty() ? "（まだ記録がありません）" : S.autoSyncLog.c_str());
    ImGui::PopFont();
    ImGui::SetScrollHereY(1.0f);
    ImGui::EndChild();
    ImGui::PopStyleColor();
    if (changed) SaveSettings();
    ImGui::Spacing();
    if (ImGui::Button("閉じる", ImVec2(D(100), 0)) || ImGui::IsKeyPressed(ImGuiKey_Escape)) ImGui::CloseCurrentPopup();
    ImGui::EndPopup();
  }
}

static void DrawAddMenu() {
  if (S.openAddMenu) { ImGui::OpenPopup("##addmenu"); S.openAddMenu = false; }
  if (ImGui::BeginPopup("##addmenu")) {
    if (ImGui::MenuItem("フォルダーを開く…")) Defer([] { std::string d = PickFolder(S.hwnd); if (!d.empty()) AddRepo(d, true); });
    if (ImGui::MenuItem("リモートからクローン…")) S.openClone = true;
    if (ImGui::MenuItem("フォルダーを選んで、新しく作る（git init）…"))
      Defer([] { std::string d = PickFolder(S.hwnd); if (!d.empty()) InitRepo(d); });
    ImGui::EndPopup();
  }
}

// ---------------------------------------------------------------- 競合の解決ダイアログ

static bool IsDeleteConflict(const FileChange& f) {
  auto is = [&](char a, char b) { return f.x == a && f.y == b; };
  return is('D', 'U') || is('U', 'D') || is('A', 'U') || is('U', 'A') || is('D', 'D');
}

static void DrawResolve() {
  if (S.rs.requestOpen) { ImGui::OpenPopup("競合の解決"); S.rs.requestOpen = false; }
  ImGui::SetNextWindowPos(ImGui::GetMainViewport()->GetCenter(), ImGuiCond_Appearing, ImVec2(0.5f, 0.5f));
  ImGui::SetNextWindowSize(ImVec2(D(780), D(640)), ImGuiCond_Appearing);
  bool open = S.rs.open;
  if (!ImGui::BeginPopupModal("競合の解決", &open, ImGuiWindowFlags_NoSavedSettings)) return;
  if (!open) S.rs.open = false;
  if (!S.rs.open) { ImGui::CloseCurrentPopup(); ImGui::EndPopup(); return; }
  const RepoStatus& st = S.data.status;
  bool busy = S.busy;
  ResolveState& rs = S.rs;

  if (rs.mode == 1 && !st.InTrouble() && !busy) {
    // 解決が済んで、続ける操作も終わっている
    rs.open = false;
    ImGui::CloseCurrentPopup();
    ImGui::EndPopup();
    return;
  }

  if (rs.mode == 0) {
    ImGui::PushFont(S.bold, S.set.fontSize * 1.2f);
    ImGui::TextColored(V4(T.accent), rs.wasPush ? "push できませんでした" : "履歴が分かれています");
    ImGui::PopFont();
    ImGui::SameLine(0, D(8));
    Help("diverged");
    ImGui::PushTextWrapPos(D(750));
    ImGui::TextWrapped(rs.wasPush
                           ? "あなたが作業している間に、ほかの人が「%s」に push していました。そのまま送ると相手のコミットが消えてしまうので、Git が止めました。先に相手の変更を取り込んでから、もう一度送ります。"
                           : "手元の「%s」と、リモートの履歴が、別々に進んでいます。早送りでは取り込めないので、取り込み方を選んでください。",
                       CurBranch().c_str());
    ImGui::PopTextWrapPos();
    ImGui::Spacing();
    float colW = (ImGui::GetContentRegionAvail().x - D(10)) * 0.5f;
    auto box = [&](const char* title, const std::vector<std::string>& lines, ImU32 col) {
      ImGui::BeginGroup();
      ImGui::TextColored(V4(col), "%s  %d", title, (int)lines.size());
      ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.bg));
      ImGui::BeginChild(title, ImVec2(colW, D(110)), ImGuiChildFlags_AlwaysUseWindowPadding);
      if (rs.loadingLists) ImGui::TextDisabled("調べています…");
      for (const auto& l : lines) ImGui::TextUnformatted(l.c_str());
      if (!rs.loadingLists && lines.empty()) ImGui::TextDisabled("（なし）");
      ImGui::EndChild();
      ImGui::PopStyleColor();
      ImGui::EndGroup();
    };
    box("相手だけにあるコミット", rs.incoming, T.remote);
    ImGui::SameLine(0, D(10));
    box("あなただけにあるコミット", rs.outgoing, T.accent);
    ImGui::Spacing();

    std::string tail = rs.wasPush ? "\ngit push" : "";
    float bw = ImGui::GetContentRegionAvail().x;
    if (Btn("リベースして取り込む（おすすめ）", !busy, true, ImVec2(bw, 0))) {
      std::vector<Cmd> c = {{"pull", "--rebase"}};
      if (rs.wasPush) c.push_back(PushCmd());
      ResolveRun("リベースで取り込む", c);
    }
    ImGui::PushStyleColor(ImGuiCol_Text, V4(T.dim));
    ImGui::TextWrapped("自分のコミットを、相手の変更の後ろに付け替えます。履歴が 1 本になります。   git pull --rebase%s", rs.wasPush ? " → git push" : "");
    ImGui::PopStyleColor();
    ImGui::Spacing();
    if (Btn("マージして取り込む", !busy, false, ImVec2(bw, 0))) {
      std::vector<Cmd> c = {{"pull", "--no-rebase", "--no-edit"}};
      if (rs.wasPush) c.push_back(PushCmd());
      ResolveRun("マージで取り込む", c);
    }
    ImGui::PushStyleColor(ImGuiCol_Text, V4(T.dim));
    ImGui::TextWrapped("2 つの流れを合流させる、マージコミットを作ります。履歴は分かれたまま残ります。   git pull --no-rebase%s", rs.wasPush ? " → git push" : "");
    ImGui::PopStyleColor();
    ImGui::Spacing();
    if (ImGui::Button("いまは何もしない", ImVec2(bw, 0))) { rs.open = false; }
  } else {
    const char* what = st.rebasing ? "リベース" : st.merging ? "マージ" : st.picking ? "チェリーピック" : st.reverting ? "リバート" : "取り込み";
    ImGui::PushFont(S.bold, S.set.fontSize * 1.2f);
    ImGui::TextColored(V4(T.del), "競合を解決します（%s の途中）", what);
    ImGui::PopFont();
    ImGui::SameLine(0, D(8));
    Help("conflict");
    ImGui::PushTextWrapPos(D(750));
    ImGui::TextWrapped("同じ場所を、あなたと相手が別々に変えたファイルです。1 つずつ、どちらを残すかを選んでください。ファイルを自分で直したときは、直したあとに「解決済みにする」を押します。");
    ImGui::PopTextWrapPos();
    ImGui::Spacing();
    ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.bg));
    ImGui::BeginChild("##conflicts", ImVec2(0, D(170)), ImGuiChildFlags_AlwaysUseWindowPadding);
    int remain = 0;
    for (const auto& f : st.files) {
      if (!f.conflicted) continue;
      ++remain;
      ImGui::PushID(f.path.c_str());
      ImGui::TextColored(V4(T.del), "U");
      ImGui::SameLine();
      ImGui::TextUnformatted(f.path.c_str());
      ImGui::Indent(D(20));
      if (IsDeleteConflict(f)) {
        if (Btn("ファイルを残す", !busy)) ResolveFile(f, 2);
        ImGui::SameLine();
        if (Btn("ファイルを削除する", !busy)) ResolveFile(f, 3);
      } else {
        if (Btn("自分の変更を使う", !busy)) ResolveFile(f, 0);
        ImGui::SameLine();
        if (Btn("相手の変更を使う", !busy)) ResolveFile(f, 1);
        ImGui::SameLine();
        if (ImGui::Button("エディターで開く")) OpenInShell(f.path);
        ImGui::SameLine();
        if (Btn("解決済みにする", !busy)) ResolveFile(f, 2);
      }
      ImGui::Unindent(D(20));
      ImGui::Spacing();
      ImGui::PopID();
    }
    if (remain == 0) ImGui::TextColored(V4(T.add), "すべてのファイルを解決しました。「続ける」を押してください。");
    ImGui::EndChild();
    ImGui::PopStyleColor();
    ImGui::Spacing();
    bool canContinue = remain == 0 && !busy;
    std::string cl = rs.wasPush ? "続ける（そのあと push）" : "続ける";
    if (Btn(cl.c_str(), canContinue, true, ImVec2(D(240), 0))) ResolveContinue();
    ImGui::SameLine();
    if (Btn("中止して、元に戻す", !busy)) ResolveAbort();
    ImGui::SameLine();
    ImGui::TextDisabled("（%s の途中までの作業を捨てます）", what);
  }

  ImGui::Spacing();
  ImGui::Separator();
  ImGui::TextDisabled("実行の記録");
  ImGui::PushStyleColor(ImGuiCol_ChildBg, V4(T.bg));
  ImGui::BeginChild("##rsout", ImVec2(0, -ImGui::GetFrameHeightWithSpacing() - D(4)), ImGuiChildFlags_AlwaysUseWindowPadding);
  ImGui::PushFont(S.mono, S.set.fontSize * 0.92f);
  ImGui::TextWrapped("%s", rs.output.empty() ? "（ここに、実行した git のコマンドと結果が出ます）" : rs.output.c_str());
  if (busy) ImGui::TextDisabled("実行中…");
  ImGui::PopFont();
  if (rs.output.size() != (size_t)ImGui::GetStateStorage()->GetInt(ImGui::GetID("lastlen"), 0)) {
    ImGui::SetScrollHereY(1.0f);
    ImGui::GetStateStorage()->SetInt(ImGui::GetID("lastlen"), (int)rs.output.size());
  }
  ImGui::EndChild();
  ImGui::PopStyleColor();
  ImGui::SetNextItemWidth(-D(90));
  bool enter = ImGui::InputTextWithHint("##rscmd", "自分でコマンドを実行する（git は省略できます）  例: status", rs.cmd, sizeof rs.cmd,
                                        ImGuiInputTextFlags_EnterReturnsTrue);
  ImGui::SameLine();
  if ((Btn("実行", !busy, false, ImVec2(D(80), 0)) || enter) && !busy) ResolveCustom();
  ImGui::EndPopup();
}

// ================================================================ 全体

void DrawUI() {
  ImGuiViewport* vp = ImGui::GetMainViewport();
  ImGui::SetNextWindowPos(vp->WorkPos);
  ImGui::SetNextWindowSize(vp->WorkSize);
  ImGui::PushStyleVar(ImGuiStyleVar_WindowPadding, ImVec2(0, 0));
  ImGui::PushStyleVar(ImGuiStyleVar_WindowRounding, 0);
  ImGui::PushStyleVar(ImGuiStyleVar_WindowBorderSize, 0);
  ImGui::PushStyleVar(ImGuiStyleVar_ItemSpacing, ImVec2(0, 0));
  ImGui::PushStyleColor(ImGuiCol_WindowBg, V4(T.bg));
  ImGui::Begin("##root", nullptr,
               ImGuiWindowFlags_NoDecoration | ImGuiWindowFlags_NoMove | ImGuiWindowFlags_NoSavedSettings |
                   ImGuiWindowFlags_NoBringToFrontOnFocus | ImGuiWindowFlags_NoNav);
  ImGui::PopStyleVar(4);
  ImGui::PopStyleColor();

  if (ImGui::IsKeyPressed(ImGuiKey_F5) && S.cur >= 0 && !S.busy) Reload(true);

  DrawToolbar();
  float logH = S.set.showLog ? D(170) : 0;
  float statusH = ImGui::GetFrameHeight() + D(2);
  float bodyH = ImGui::GetContentRegionAvail().y - statusH - logH;
  float total = ImGui::GetContentRegionAvail().x;
  float spl = D(6);
  S.leftW = std::clamp(S.leftW, D(280), total * 0.5f);

  DrawSidebar(S.leftW, bodyH);
  ImGui::SameLine(0, 0);
  ImGui::InvisibleButton("##split", ImVec2(spl, bodyH));
  if (ImGui::IsItemHovered() || ImGui::IsItemActive()) ImGui::SetMouseCursor(ImGuiMouseCursor_ResizeEW);
  if (ImGui::IsItemActive()) S.leftW += ImGui::GetIO().MouseDelta.x;
  if (ImGui::IsItemDeactivated()) SaveSettings();
  ImGui::SameLine(0, 0);
  DrawMain(total - S.leftW - spl, bodyH);
  if (S.set.showLog) DrawLog(logH);
  DrawStatusBar();
  ImGui::End();

  DrawHelpPopup();
  DrawConfirmPopup();
  DrawNewBranchPopup();
  DrawTagPopup();
  DrawStashPopup();
  DrawClonePopup();
  DrawSettingsPopup();
  DrawErrorPopup();
  DrawResolve();
}

}  // namespace app
