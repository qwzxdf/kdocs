#include "settings.h"

#include <windows.h>
#include <shlobj.h>

#include <algorithm>
#include <filesystem>
#include <fstream>

#include "git.h"

namespace kg {

std::wstring DataDir() {
  std::wstring dir;
  wchar_t over[MAX_PATH];
  // テスト用：KGIT_DATA_DIR があれば、そこを設定の置き場にする
  if (GetEnvironmentVariableW(L"KGIT_DATA_DIR", over, MAX_PATH) > 0) {
    dir = over;
  } else {
    PWSTR p = nullptr;
    if (SUCCEEDED(SHGetKnownFolderPath(FOLDERID_RoamingAppData, 0, nullptr, &p))) dir = p;
    CoTaskMemFree(p);
    dir += L"\\KGit";
  }
  std::error_code ec;
  std::filesystem::create_directories(dir, ec);
  return dir;
}

static std::wstring SettingsPath() { return DataDir() + L"\\settings.txt"; }

void LoadSettings(Settings& s) {
  std::ifstream f(SettingsPath());
  std::string line;
  while (std::getline(f, line)) {
    if (line.size() >= 3 && (unsigned char)line[0] == 0xEF && (unsigned char)line[1] == 0xBB && (unsigned char)line[2] == 0xBF) line.erase(0, 3);
    if (!line.empty() && line.back() == '\r') line.pop_back();
    size_t eq = line.find('=');
    if (eq == std::string::npos) continue;
    std::string k = line.substr(0, eq), v = line.substr(eq + 1);
    if (k == "repo" && v.size() > 2 && v[1] == '|') s.repos.push_back({v.substr(2), v[0] == '1'});
    else if (k == "active") s.active = atoi(v.c_str());
    else if (k == "recent") { if (s.recent.size() < 500) s.recent.push_back(v); }
    else if (k == "cloneDir") s.cloneDir = v;
    else if (k == "theme") s.theme = std::clamp(atoi(v.c_str()), 0, 2);
    else if (k == "lang") s.lang = std::clamp(atoi(v.c_str()), 0, 1);
    else if (k == "accent") s.accent = std::clamp(atoi(v.c_str()), 0, 12);
    else if (k == "backdrop") s.backdrop = std::clamp(atoi(v.c_str()), 0, 3);
    else if (k == "fetchOnOpen") s.fetchOnOpen = v == "1";
    else if (k == "stageAll") s.stageAllIfEmpty = v == "1";
    else if (k == "pullMode") s.pullMode = std::clamp(atoi(v.c_str()), 0, 2);
    else if (k == "autoMinutes") s.autoMinutes = std::clamp(atoi(v.c_str()), 0, 240);
    else if (k == "autoPull") s.autoPull = v == "1";
    else if (k == "avatars") s.avatars = v == "1";
    else if (k == "sideBySide") s.sideBySide = v == "1";
    else if (k == "ghClientId") s.ghClientId = v;
    else if (k == "notify") s.notify = v == "1";
    else if (k == "loginAsked") s.loginAsked = v == "1";
    else if (k == "win") {
      int x, y, w, h, m;
      if (sscanf_s(v.c_str(), "%d,%d,%d,%d,%d", &x, &y, &w, &h, &m) == 5 && w > 400 && h > 300) {
        s.winX = x; s.winY = y; s.winW = w; s.winH = h; s.maximized = m != 0;
      }
    }
  }
}

void SaveSettings(const Settings& s) {
  // 一時ファイルに書いてから置き換える（書き込み中に落ちても 前の設定が残る）
  std::wstring finalPath = SettingsPath();
  std::wstring tmpPath = finalPath + L".tmp";
  {
  std::ofstream f(tmpPath, std::ios::trunc);
  for (const auto& r : s.repos) f << "repo=" << (r.autoSync ? '1' : '0') << '|' << r.path << "\n";
  for (const auto& r : s.recent) f << "recent=" << r << "\n";
  f << "active=" << s.active << "\n";
  f << "theme=" << s.theme << "\n";
  f << "lang=" << s.lang << "\n";
  f << "accent=" << s.accent << "\n";
  f << "backdrop=" << s.backdrop << "\n";
  f << "fetchOnOpen="<< (s.fetchOnOpen ? 1 : 0) << "\n";
  f << "stageAll=" << (s.stageAllIfEmpty ? 1 : 0) << "\n";
  f << "pullMode=" << s.pullMode << "\n";
  f << "autoMinutes=" << s.autoMinutes << "\n";
  f << "autoPull=" << (s.autoPull ? 1 : 0) << "\n";
  f << "avatars=" << (s.avatars ? 1 : 0) << "\n";
  f << "sideBySide=" << (s.sideBySide ? 1 : 0) << "\n";
  f << "notify=" << (s.notify ? 1 : 0) << "\n";
  f << "loginAsked=" << (s.loginAsked ? 1 : 0) << "\n";
  if (!s.ghClientId.empty()) f << "ghClientId=" << s.ghClientId << "\n";
  f << "win=" << s.winX << ',' << s.winY << ',' << s.winW << ',' << s.winH << ',' << (s.maximized ? 1 : 0) << "\n";
  f.flush();
  if (!f) { f.close(); DeleteFileW(tmpPath.c_str()); return; }
  }
  MoveFileExW(tmpPath.c_str(), finalPath.c_str(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH);
}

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

std::string BaseName(const std::string& path) {
  std::string p = path;
  while (!p.empty() && (p.back() == '\\' || p.back() == '/')) p.pop_back();
  size_t i = p.find_last_of("\\/");
  return i == std::string::npos ? p : p.substr(i + 1);
}

}  // namespace kg
