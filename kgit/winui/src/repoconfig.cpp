#include "repoconfig.h"

#include <windows.h>

#include <algorithm>
#include <fstream>
#include <sstream>

namespace kg {

static const char* kBegin = "# >>> KGit managed >>>";
static const char* kEnd = "# <<< KGit managed <<<";

// ---------------------------------------------------------------- 共通
std::string ReadTextFile(const std::wstring& path) {
  std::ifstream in(path, std::ios::binary);
  std::stringstream ss;
  ss << in.rdbuf();
  std::string t = ss.str();
  if (t.size() >= 3 && (unsigned char)t[0] == 0xEF && (unsigned char)t[1] == 0xBB && (unsigned char)t[2] == 0xBF) t.erase(0, 3);  // BOM は読み飛ばす
  return t;
}

bool WriteTextFile(const std::wstring& path, const std::string& text) {
  std::wstring tmp = path + L".kgit.tmp";
  {
    std::ofstream out(tmp, std::ios::binary | std::ios::trunc);
    if (!out) return false;
    out.write(text.data(), (std::streamsize)text.size());
    out.flush();
    if (!out) { out.close(); DeleteFileW(tmp.c_str()); return false; }
  }
  if (!MoveFileExW(tmp.c_str(), path.c_str(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)) { DeleteFileW(tmp.c_str()); return false; }
  return true;
}

static std::string DetectEol(const std::string& t) { return t.find("\r\n") != std::string::npos ? "\r\n" : (t.find('\n') != std::string::npos ? "\n" : "\r\n"); }

static std::vector<std::string> SplitLines(const std::string& t) {
  std::vector<std::string> v;
  size_t pos = 0;
  while (pos < t.size()) {
    size_t e = t.find('\n', pos);
    std::string l = t.substr(pos, e == std::string::npos ? std::string::npos : e - pos);
    if (!l.empty() && l.back() == '\r') l.pop_back();
    v.push_back(l);
    if (e == std::string::npos) break;
    pos = e + 1;
  }
  return v;
}

static std::string Trim(const std::string& s) {
  size_t a = s.find_first_not_of(" \t\r\n"), b = s.find_last_not_of(" \t\r\n");
  return a == std::string::npos ? "" : s.substr(a, b - a + 1);
}

static std::string Lower(std::string s) {
  for (auto& c : s) c = (char)tolower((unsigned char)c);
  return s;
}

// 管理ブロックの中身を取り出す（なければ found = false）
static std::vector<std::string> ReadBlock(const std::string& text, bool* found) {
  auto lines = SplitLines(text);
  std::vector<std::string> in;
  bool inside = false, ok = false;
  for (const auto& l : lines) {
    if (Trim(l) == kBegin) { inside = true; ok = true; continue; }
    if (Trim(l) == kEnd) { inside = false; continue; }
    if (inside) in.push_back(l);
  }
  if (found) *found = ok;
  return in;
}

// 管理ブロックを content（行のリスト）で置き換える。なければ末尾に足す。content が空ならブロックごと消す
static bool ReplaceBlock(const std::wstring& path, const std::vector<std::string>& content) {
  std::string text = ReadTextFile(path);
  std::string eol = DetectEol(text);
  auto lines = SplitLines(text);
  std::vector<std::string> out;
  bool inside = false, placed = false;
  auto emit = [&] {
    if (content.empty() || placed) return;
    out.push_back(kBegin);
    for (const auto& c : content) out.push_back(c);
    out.push_back(kEnd);
    placed = true;
  };
  for (const auto& l : lines) {
    if (Trim(l) == kBegin) { inside = true; emit(); continue; }
    if (Trim(l) == kEnd) { inside = false; continue; }
    if (!inside) out.push_back(l);
  }
  if (!placed && !content.empty()) {
    while (!out.empty() && Trim(out.back()).empty()) out.pop_back();
    if (!out.empty()) out.push_back("");
    emit();
  }
  std::string res;
  for (const auto& l : out) res += l + eol;
  if (res == text) return false;
  if (res.empty() && text.empty()) return false;
  return WriteTextFile(path, res);
}

// ---------------------------------------------------------------- .gitignore のテンプレート
const std::vector<IgnoreTemplate>& IgnoreTemplates() {
  static const std::vector<IgnoreTemplate> t = {
      {"vs", "Visual Studio / C++",
       ".vs/\nx64/\nx86/\nDebug/\nRelease/\n[Bb]in/\n[Oo]bj/\n*.user\n*.suo\n*.sdf\n*.opensdf\n*.ipch\n*.pdb\n*.obj\n*.ilk\n*.idb\n*.tlog\n*.log\n*.VC.db\n*.VC.opendb\nenc_temp_folder/\nCMakeFiles/\nCMakeCache.txt\nbuild/\nout/"},
      {"unity", "Unity",
       "[Ll]ibrary/\n[Tt]emp/\n[Oo]bj/\n[Bb]uild/\n[Bb]uilds/\n[Ll]ogs/\n[Uu]ser[Ss]ettings/\n[Mm]emoryCaptures/\n*.csproj\n*.sln\n*.pidb\n*.booproj\n*.svd\n*.pdb\n*.mdb\n*.opendb\n*.VC.db\n*.apk\n*.aab\n*.unitypackage\ncrashlytics-build.properties\nsysinfo.txt"},
      {"unreal", "Unreal Engine",
       "Binaries/\nBuild/\nDerivedDataCache/\nIntermediate/\nSaved/\n.vs/\n*.VC.db\n*.opensdf\n*.opendb\n*.sdf\n*.sln\n*.suo\n*.xcodeproj\n*.xcworkspace"},
      {"godot", "Godot", ".godot/\n.import/\n*.translation\nexport.cfg\nexport_presets.cfg\n.mono/\ndata_*/\nmono_crash.*.json"},
      {"blender", "Blender", "*.blend1\n*.blend2\n*.blend@\n__pycache__/\nrender/\nrenders/"},
      {"dotnet", ".NET / C#", "[Bb]in/\n[Oo]bj/\n*.user\n*.suo\n.vs/\npackages/\n*.nupkg\nproject.lock.json\n*.log"},
      {"node", "Node.js", "node_modules/\nnpm-debug.log*\nyarn-error.log*\n.npm/\n.eslintcache\ndist/\n.env\n.env.local\ncoverage/"},
      {"python", "Python", "__pycache__/\n*.py[cod]\n*.egg-info/\n.venv/\nvenv/\nenv/\n.pytest_cache/\n.mypy_cache/\n.ipynb_checkpoints/\ndist/\nbuild/\n.env"},
      {"rust", "Rust", "target/\n**/*.rs.bk"},
      {"java", "Java / Gradle", "*.class\n*.jar\n*.war\n.gradle/\nbuild/\nout/\n*.iml\nhs_err_pid*"},
      {"windows", "Windows のごみ", "Thumbs.db\nehthumbs.db\nDesktop.ini\n$RECYCLE.BIN/\n*.lnk"},
      {"macos", "macOS のごみ", ".DS_Store\n.AppleDouble\n.LSOverride\n._*\n.Spotlight-V100\n.Trashes"},
      {"vscode", "VS Code", ".vscode/*\n!.vscode/settings.json\n!.vscode/tasks.json\n!.vscode/launch.json\n!.vscode/extensions.json\n*.code-workspace"},
      {"jetbrains", "JetBrains（Rider など）", ".idea/\n*.iml\n*.ipr\n*.iws\ncmake-build-*/"},
  };
  return t;
}

IgnoreState ReadIgnore(const std::wstring& repo) {
  IgnoreState st;
  bool found = false;
  auto block = ReadBlock(ReadTextFile(repo + L"\\.gitignore"), &found);
  bool custom = false;
  for (const auto& l : block) {
    std::string t = Trim(l);
    if (t.rfind("# [template] ", 0) == 0) { st.templates.insert(t.substr(13)); custom = false; continue; }
    if (t == "# [custom]") { custom = true; continue; }
    if (custom && !t.empty()) st.custom.push_back(t);
  }
  return st;
}

bool WriteIgnore(const std::wstring& repo, const IgnoreState& st, int* addedLines) {
  std::vector<std::string> content;
  for (const auto& tp : IgnoreTemplates()) {
    if (!st.templates.count(tp.id)) continue;
    content.push_back(std::string("# [template] ") + tp.id);
    for (const auto& l : SplitLines(tp.patterns)) content.push_back(l);
  }
  if (!st.custom.empty()) {
    content.push_back("# [custom]");
    for (const auto& c : st.custom) content.push_back(c);
  }
  if (addedLines) *addedLines = (int)content.size();
  return ReplaceBlock(repo + L"\\.gitignore", content);
}

// ---------------------------------------------------------------- .editorconfig
EditorConfig EditorConfig::Load(const std::wstring& path) {
  EditorConfig e;
  DWORD a = GetFileAttributesW(path.c_str());
  e.existed_ = a != INVALID_FILE_ATTRIBUTES;
  e.original_ = e.existed_ ? ReadTextFile(path) : "";
  if (e.existed_) { e.eol_ = DetectEol(e.original_); e.lines_ = SplitLines(e.original_); }
  else e.lines_ = {"root = true"};
  return e;
}

bool EditorConfig::Save(const std::wstring& path) const {
  std::string res;
  for (const auto& l : lines_) res += l + eol_;
  if (existed_ && res == original_) return false;
  return WriteTextFile(path, res);
}

static bool IsSectionLine(const std::string& l, std::string* name = nullptr) {
  std::string t = Trim(l);
  if (t.size() >= 2 && t.front() == '[' && t.back() == ']') {
    if (name) *name = t.substr(1, t.size() - 2);
    return true;
  }
  return false;
}

EditorConfig::Range EditorConfig::Find(const std::string& glob) const {
  if (glob.empty()) {  // 先頭（最初の [ の前まで）
    int e = 0;
    while (e < (int)lines_.size() && !IsSectionLine(lines_[(size_t)e])) ++e;
    return {0, e, true};
  }
  for (int i = 0; i < (int)lines_.size(); ++i) {
    std::string n;
    if (IsSectionLine(lines_[(size_t)i], &n) && n == glob) {
      int e = i + 1;
      while (e < (int)lines_.size() && !IsSectionLine(lines_[(size_t)e])) ++e;
      return {i + 1, e, true};
    }
  }
  return {0, 0, false};
}

std::vector<std::string> EditorConfig::Sections() const {
  std::vector<std::string> v;
  for (const auto& l : lines_) {
    std::string n;
    if (IsSectionLine(l, &n) && std::find(v.begin(), v.end(), n) == v.end()) v.push_back(n);
  }
  return v;
}

bool EditorConfig::HasSection(const std::string& glob) const { return Find(glob).ok; }

void EditorConfig::AddSection(const std::string& glob) {
  if (HasSection(glob)) return;
  while (!lines_.empty() && Trim(lines_.back()).empty()) lines_.pop_back();
  if (!lines_.empty()) lines_.push_back("");
  lines_.push_back("[" + glob + "]");
}

void EditorConfig::RemoveSection(const std::string& glob) {
  auto r = Find(glob);
  if (!r.ok || glob.empty()) return;
  int b = r.begin - 1, e = r.end;
  while (e < (int)lines_.size() && false) ++e;
  lines_.erase(lines_.begin() + b, lines_.begin() + e);
  while (!lines_.empty() && Trim(lines_.back()).empty()) lines_.pop_back();
}

static bool KeyOf(const std::string& line, std::string* key, std::string* val) {
  std::string t = Trim(line);
  if (t.empty() || t[0] == '#' || t[0] == ';') return false;
  size_t eq = t.find('=');
  if (eq == std::string::npos) return false;
  *key = Lower(Trim(t.substr(0, eq)));
  *val = Trim(t.substr(eq + 1));
  return true;
}

std::string EditorConfig::Get(const std::string& glob, const std::string& key) const {
  auto r = Find(glob);
  if (!r.ok) return "";
  std::string k = Lower(key);
  for (int i = r.begin; i < r.end; ++i) {
    std::string kk, vv;
    if (KeyOf(lines_[(size_t)i], &kk, &vv) && kk == k) return vv;
  }
  return "";
}

void EditorConfig::Set(const std::string& glob, const std::string& key, const std::string& value) {
  if (!glob.empty() && !HasSection(glob)) { if (value.empty()) return; AddSection(glob); }
  auto r = Find(glob);
  std::string k = Lower(key);
  for (int i = r.begin; i < r.end; ++i) {
    std::string kk, vv;
    if (KeyOf(lines_[(size_t)i], &kk, &vv) && kk == k) {
      if (value.empty()) lines_.erase(lines_.begin() + i);
      else lines_[(size_t)i] = key + " = " + value;
      return;
    }
  }
  if (value.empty()) return;
  int at = r.end;  // 末尾の空行の手前に入れる
  while (at > r.begin && Trim(lines_[(size_t)at - 1]).empty()) --at;
  lines_.insert(lines_.begin() + at, key + " = " + value);
}

// ---------------------------------------------------------------- .gitattributes
static std::string ExtOf(const std::string& pattern) {  // "*.psd" → "psd"
  if (pattern.size() > 2 && pattern[0] == '*' && pattern[1] == '.') return pattern.substr(2);
  return "";
}

AttrState ReadAttrs(const std::wstring& repo) {
  AttrState st;
  bool found = false;
  auto block = ReadBlock(ReadTextFile(repo + L"\\.gitattributes"), &found);
  for (const auto& l : block) {
    std::string t = Trim(l);
    if (t.empty() || t[0] == '#') continue;
    std::istringstream is(t);
    std::string pat, rest, w;
    is >> pat;
    while (is >> w) rest += (rest.empty() ? "" : " ") + w;
    if (pat == "*") {
      if (rest.find("eol=lf") != std::string::npos) st.eol = 2;
      else if (rest.find("eol=crlf") != std::string::npos) st.eol = 3;
      else if (rest.find("text=auto") != std::string::npos) st.eol = 1;
    } else if (pat == "*.bat" || pat == "*.cmd") {
      if (rest.find("eol=crlf") != std::string::npos) st.batCrlf = true;
    } else if (pat == "*.sh") {
      if (rest.find("eol=lf") != std::string::npos) st.shLf = true;
    } else if (rest.find("filter=lfs") != std::string::npos) {
      if (!ExtOf(pat).empty()) st.lfs.push_back(ExtOf(pat));
    } else if (rest == "binary") {
      if (!ExtOf(pat).empty()) st.binary.push_back(ExtOf(pat));
    }
  }
  return st;
}

bool WriteAttrs(const std::wstring& repo, const AttrState& st) {
  std::vector<std::string> c;
  if (st.eol == 1) c.push_back("* text=auto");
  else if (st.eol == 2) c.push_back("* text=auto eol=lf");
  else if (st.eol == 3) c.push_back("* text=auto eol=crlf");
  if (st.batCrlf) { c.push_back("*.bat text eol=crlf"); c.push_back("*.cmd text eol=crlf"); }
  if (st.shLf) c.push_back("*.sh text eol=lf");
  for (const auto& e : st.binary) c.push_back("*." + e + " binary");
  for (const auto& e : st.lfs) c.push_back("*." + e + " filter=lfs diff=lfs merge=lfs -text");
  return ReplaceBlock(repo + L"\\.gitattributes", c);
}

}  // namespace kg
