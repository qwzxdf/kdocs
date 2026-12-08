#include "encoding.h"

#include <windows.h>

#include <algorithm>
#include <fstream>
#include <sstream>

#include "git.h"

namespace kg {
namespace {

enum Kind { kUtf8, kUtf8Bom, kUtf16, kSjis, kBinary, kUnknown };

bool ReadAll(const std::wstring& p, std::string& out) {
  std::ifstream f(p, std::ios::binary);
  if (!f) return false;
  std::stringstream ss;
  ss << f.rdbuf();
  out = ss.str();
  return true;
}

bool WriteAll(const std::wstring& p, const std::string& s) {
  std::wstring tmp = p + L".kgit.tmp";
  {
    std::ofstream f(tmp, std::ios::binary | std::ios::trunc);
    if (!f) return false;
    f.write(s.data(), (std::streamsize)s.size());
    if (!f) return false;
  }
  return MoveFileExW(tmp.c_str(), p.c_str(), MOVEFILE_REPLACE_EXISTING) != 0;
}

bool ValidUtf8(const std::string& s) {
  if (s.empty()) return true;
  return MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, s.data(), (int)s.size(), nullptr, 0) > 0;
}

std::string WideToUtf8(const std::wstring& w) {
  if (w.empty()) return {};
  int n = WideCharToMultiByte(CP_UTF8, 0, w.data(), (int)w.size(), nullptr, 0, nullptr, nullptr);
  std::string r((size_t)n, '\0');
  WideCharToMultiByte(CP_UTF8, 0, w.data(), (int)w.size(), r.data(), n, nullptr, nullptr);
  return r;
}

// 中身を UTF-8（BOM なし）にして返す。kind に、元の文字コードを入れる。
bool DecodeToUtf8(const std::string& b, Kind& kind, std::string& text) {
  if (b.size() >= 3 && (uint8_t)b[0] == 0xEF && (uint8_t)b[1] == 0xBB && (uint8_t)b[2] == 0xBF) {
    kind = kUtf8Bom;
    text = b.substr(3);
    return ValidUtf8(text) ? true : (kind = kUnknown, false);
  }
  if (b.size() >= 2 && (((uint8_t)b[0] == 0xFF && (uint8_t)b[1] == 0xFE) || ((uint8_t)b[0] == 0xFE && (uint8_t)b[1] == 0xFF))) {
    bool le = (uint8_t)b[0] == 0xFF;
    std::wstring w((b.size() - 2) / 2, L'\0');
    for (size_t i = 0; i < w.size(); ++i) {
      uint8_t lo = (uint8_t)b[2 + i * 2 + (le ? 0 : 1)], hi = (uint8_t)b[2 + i * 2 + (le ? 1 : 0)];
      w[i] = (wchar_t)(lo | (hi << 8));
    }
    kind = kUtf16;
    text = WideToUtf8(w);
    return true;
  }
  if (b.find('\0') != std::string::npos) { kind = kBinary; return false; }
  if (ValidUtf8(b)) { kind = kUtf8; text = b; return true; }
  if (b.empty()) { kind = kUtf8; return true; }
  int n = MultiByteToWideChar(932, MB_ERR_INVALID_CHARS, b.data(), (int)b.size(), nullptr, 0);
  if (n <= 0) { kind = kUnknown; return false; }
  std::wstring w((size_t)n, L'\0');
  MultiByteToWideChar(932, 0, b.data(), (int)b.size(), w.data(), n);
  // Shift_JIS として 確かに読めたかを 確かめる：外字（私用領域）や 置換文字が混ざる、書き戻して元のバイト列に戻らない、ものは 判定しない
  for (wchar_t ch : w) if (ch == 0xFFFD || (ch >= 0xE000 && ch <= 0xF8FF)) { kind = kUnknown; return false; }
  {
    int back = WideCharToMultiByte(932, 0, w.data(), (int)w.size(), nullptr, 0, nullptr, nullptr);
    std::string chk((size_t)std::max(back, 0), '\0');
    if (back > 0) WideCharToMultiByte(932, 0, w.data(), (int)w.size(), chk.data(), back, nullptr, nullptr);
    if (chk != b) { kind = kUnknown; return false; }
  }
  kind = kSjis;
  text = WideToUtf8(w);
  return true;
}

std::string NormalizeEol(const std::string& s, int eol) {
  if (eol == 2) return s;
  std::string o;
  o.reserve(s.size() + s.size() / 16);
  for (size_t i = 0; i < s.size(); ++i) {
    char c = s[i];
    if (c == '\r') {
      if (i + 1 < s.size() && s[i + 1] == '\n') ++i;
      o += eol == 0 ? "\r\n" : "\n";
    } else if (c == '\n') {
      o += eol == 0 ? "\r\n" : "\n";
    } else {
      o += c;
    }
  }
  return o;
}

// xml / svg / html などは 先頭に 文字コードの宣言がある。変換すると 宣言と中身が食い違うので 飛ばす
bool HasEncodingDeclaration(const std::string& path, const std::string& bytes) {
  size_t dot = path.find_last_of('.');
  if (dot == std::string::npos) return false;
  std::string e = path.substr(dot + 1);
  for (auto& c : e) if (c >= 'A' && c <= 'Z') c = (char)(c - 'A' + 'a');
  static const char* k[] = {"xml", "svg", "html", "htm", "xaml", "csproj", "vcxproj", "filters", "props", "targets"};
  bool known = false;
  for (const char* s : k) if (e == s) known = true;
  if (!known) return false;
  std::string head = bytes.substr(0, 512);
  for (auto& c : head) if (c >= 'A' && c <= 'Z') c = (char)(c - 'A' + 'a');
  if (head.find("encoding=") != std::string::npos) {
    // utf-8 の宣言なら 食い違わない
    size_t p = head.find("encoding=");
    std::string v = head.substr(p + 9, 12);
    if (v.find("utf-8") != std::string::npos) return false;
    return true;
  }
  return head.find("charset=") != std::string::npos && head.find("charset=utf-8") == std::string::npos;
}

bool HasNonAscii(const std::string& s) {
  for (unsigned char c : s) if (c >= 0x80) return true;
  return false;
}

bool WantExt(const std::string& path, const std::vector<std::string>& exts) {
  size_t sl = path.find_last_of('/');
  std::string name = sl == std::string::npos ? path : path.substr(sl + 1);
  size_t dot = name.find_last_of('.');
  if (dot == std::string::npos) return false;
  std::string e = name.substr(dot + 1);
  for (auto& c : e) if (c >= 'A' && c <= 'Z') c = (char)(c - 'A' + 'a');
  return std::find(exts.begin(), exts.end(), e) != exts.end();
}

}  // namespace

std::vector<std::string> DefaultTextExts() {
  return {"c", "cc", "cpp", "cxx", "h", "hh", "hpp", "hxx", "inl", "ixx", "cppm", "hlsl", "hlsli", "fx", "fxh", "glsl", "cs", "py",
          "ps1", "sh", "cmake", "md", "txt", "json", "yml", "yaml", "xml", "html", "css", "js", "ts", "ini", "toml",
          "csv", "sln", "vcxproj", "filters", "props", "targets", "def", "iss", "svg"};
}

EncReport ConvertFiles(const std::wstring& repo, const std::vector<std::string>& files, const EncOptions& o, bool apply) {
  EncReport r;
  for (const auto& f : files) {
    if (!WantExt(f, o.exts)) continue;
    std::wstring full = repo + L"\\" + kgit::ToWide(f);
    for (auto& ch : full) if (ch == L'/') ch = L'\\';
    std::string bytes;
    if (!ReadAll(full, bytes)) { ++r.failed; continue; }
    if (bytes.size() > 8u * 1024 * 1024) continue;
    ++r.scanned;
    if (HasEncodingDeclaration(f, bytes)) { ++r.skippedDeclared; continue; }
    Kind kind;
    std::string text;
    if (!DecodeToUtf8(bytes, kind, text)) { (kind == kBinary ? r.skippedBinary : r.skippedUnknown)++; continue; }
    std::string out = NormalizeEol(text, o.eol);
    bool bom = o.target == 1 && HasNonAscii(out);
    if (bom) out = "\xEF\xBB\xBF" + out;
    if (out == bytes) continue;
    ++r.changed;
    if (kind == kSjis) ++r.fromSjis;
    else if (kind == kUtf16) ++r.fromUtf16;
    if (bom && kind != kUtf8Bom) ++r.bomAdded;
    if (!bom && kind == kUtf8Bom) ++r.bomRemoved;
    if (kind != kSjis && kind != kUtf16 && (bom == (kind == kUtf8Bom))) ++r.eolChanged;
    if (r.samples.size() < 15) r.samples.push_back(f);
    if (apply && !WriteAll(full, out)) { ++r.failed; --r.changed; }
  }
  if (apply) {
    auto make = [&](const wchar_t* name, const std::string& body) {
      std::wstring p = repo + L"\\" + name;
      if (GetFileAttributesW(p.c_str()) != INVALID_FILE_ATTRIBUTES) { r.editorconfigNote += std::string(kgit::ToUtf8(name)) + " はすでにあるので そのままにしました。\n"; return; }
      if (WriteAll(p, body)) r.editorconfigNote += std::string(kgit::ToUtf8(name)) + " を作りました。\n";
      else r.editorconfigNote += std::string(kgit::ToUtf8(name)) + " を作れませんでした。\n";
    };
    const char* nl = o.eol == 0 ? "\r\n" : "\n";
    if (o.editorconfig) {
      std::string e = "root = true\n\n[*]\ncharset = ";
      e += o.target == 1 ? "utf-8-bom" : "utf-8";
      e += "\nend_of_line = ";
      e += o.eol == 1 ? "lf" : "crlf";
      e += "\ninsert_final_newline = true\nindent_style = space\nindent_size = 2\n\n[*.md]\ntrim_trailing_whitespace = false\n\n[*.{bat,cmd}]\nend_of_line = crlf\n\n[*.sh]\nend_of_line = lf\n";
      if (o.eol == 0 || o.eol == 2) { std::string c; for (char ch : e) { if (ch == '\n') c += "\r\n"; else c += ch; } e = c; }
      make(L".editorconfig", e);
    }
    if (o.gitattributes) {
      std::string g = std::string("* text=auto eol=") + (o.eol == 1 ? "lf" : "crlf") + nl + "*.sh text eol=lf" + nl + "*.bat text eol=crlf" + nl +
                      "*.png binary" + nl + "*.jpg binary" + nl + "*.zip binary" + nl;
      make(L".gitattributes", g);
    }
  }
  return r;
}

}  // namespace kg
