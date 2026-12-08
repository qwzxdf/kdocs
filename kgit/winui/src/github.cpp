#include "github.h"

#include <windows.h>
#include <winhttp.h>
#include <wincrypt.h>

#include <fstream>
#include <sstream>

#include "settings.h"

namespace gh {

static std::wstring Wide(const std::string& s) {
  if (s.empty()) return L"";
  int n = MultiByteToWideChar(CP_UTF8, 0, s.data(), (int)s.size(), nullptr, 0);
  std::wstring w((size_t)n, L'\0');
  MultiByteToWideChar(CP_UTF8, 0, s.data(), (int)s.size(), w.data(), n);
  return w;
}

// 1 回の HTTPS 通信。status に HTTP のコード、戻り値に本文
static std::string Http(const wchar_t* method, const wchar_t* host, const std::wstring& path, const std::wstring& headers,
                        const std::string& body, int& status) {
  status = 0;
  std::string out;
  HINTERNET ses = WinHttpOpen(L"KGit", WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, nullptr, nullptr, 0);
  if (!ses) return out;
  WinHttpSetTimeouts(ses, 10000, 10000, 15000, 30000);
  HINTERNET con = WinHttpConnect(ses, host, INTERNET_DEFAULT_HTTPS_PORT, 0);
  HINTERNET req = con ? WinHttpOpenRequest(con, method, path.c_str(), nullptr, WINHTTP_NO_REFERER, WINHTTP_DEFAULT_ACCEPT_TYPES, WINHTTP_FLAG_SECURE) : nullptr;
  if (req) {
    BOOL ok = WinHttpSendRequest(req, headers.c_str(), (DWORD)-1L, body.empty() ? WINHTTP_NO_REQUEST_DATA : (LPVOID)body.data(),
                                 (DWORD)body.size(), (DWORD)body.size(), 0);
    if (ok) ok = WinHttpReceiveResponse(req, nullptr);
    if (ok) {
      DWORD code = 0, sz = sizeof(code);
      WinHttpQueryHeaders(req, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_HEADER_NAME_BY_INDEX, &code, &sz, WINHTTP_NO_HEADER_INDEX);
      status = (int)code;
      for (;;) {
        DWORD avail = 0;
        if (!WinHttpQueryDataAvailable(req, &avail) || avail == 0) break;
        std::string buf(avail, '\0');
        DWORD got = 0;
        if (!WinHttpReadData(req, buf.data(), avail, &got) || got == 0) break;
        out.append(buf, 0, got);
      }
    }
  }
  if (req) WinHttpCloseHandle(req);
  if (con) WinHttpCloseHandle(con);
  WinHttpCloseHandle(ses);
  return out;
}

// ---- 最小限の JSON 読み取り（必要な値だけを、キーで探す）
static size_t KeyPos(const std::string& j, const std::string& key, size_t from = 0) {
  std::string k = "\"" + key + "\"";
  size_t p = j.find(k, from);
  if (p == std::string::npos) return p;
  p += k.size();
  while (p < j.size() && (j[p] == ' ' || j[p] == ':' || j[p] == '\n' || j[p] == '\r' || j[p] == '\t')) ++p;
  return p;
}

static std::string JStr(const std::string& j, const std::string& key, size_t from = 0, size_t to = std::string::npos) {
  size_t p = KeyPos(j, key, from);
  if (p == std::string::npos || p >= j.size() || j[p] != '"' || p >= to) return "";
  std::string s;
  auto hex4 = [&](size_t at, unsigned& v) {
    if (at + 4 > j.size()) return false;
    v = 0;
    for (size_t i = at; i < at + 4; ++i) {
      char ch = j[i];
      v <<= 4;
      if (ch >= '0' && ch <= '9') v |= (unsigned)(ch - '0');
      else if (ch >= 'a' && ch <= 'f') v |= (unsigned)(ch - 'a' + 10);
      else if (ch >= 'A' && ch <= 'F') v |= (unsigned)(ch - 'A' + 10);
      else return false;
    }
    return true;
  };
  auto putUtf8 = [&](unsigned cp) {
    if (cp < 0x80) s += (char)cp;
    else if (cp < 0x800) { s += (char)(0xC0 | (cp >> 6)); s += (char)(0x80 | (cp & 0x3F)); }
    else if (cp < 0x10000) { s += (char)(0xE0 | (cp >> 12)); s += (char)(0x80 | ((cp >> 6) & 0x3F)); s += (char)(0x80 | (cp & 0x3F)); }
    else { s += (char)(0xF0 | (cp >> 18)); s += (char)(0x80 | ((cp >> 12) & 0x3F)); s += (char)(0x80 | ((cp >> 6) & 0x3F)); s += (char)(0x80 | (cp & 0x3F)); }
  };
  for (++p; p < j.size() && j[p] != '"'; ++p) {
    if (j[p] == '\\' && p + 1 < j.size()) {
      ++p;
      char e = j[p];
      if (e == 'u') {  // \uXXXX（サロゲートペアは 2 つ続けて 1 文字にする）
        unsigned cp = 0;
        if (hex4(p + 1, cp)) {
          p += 4;
          if (cp >= 0xD800 && cp < 0xDC00 && p + 6 < j.size() && j[p + 1] == '\\' && j[p + 2] == 'u') {
            unsigned lo = 0;
            if (hex4(p + 3, lo) && lo >= 0xDC00 && lo < 0xE000) { cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00); p += 6; }
          }
          putUtf8(cp);
        }
      } else {
        s += e == 'n' ? '\n' : e == 't' ? '\t' : e == 'r' ? '\r' : e;
      }
    } else s += j[p];
  }
  return s;
}

static int JInt(const std::string& j, const std::string& key, int def) {
  size_t p = KeyPos(j, key);
  if (p == std::string::npos || p >= j.size() || !(isdigit((unsigned char)j[p]))) return def;
  return atoi(j.c_str() + p);
}

static std::wstring JsonHeaders() { return L"Accept: application/json\r\nContent-Type: application/x-www-form-urlencoded\r\n"; }

DeviceCode StartDevice(const std::string& clientId) {
  DeviceCode d;
  int st = 0;
  std::string r = Http(L"POST", L"github.com", L"/login/device/code", JsonHeaders(), "client_id=" + clientId + "&scope=repo", st);
  if (st != 200) {
    d.error = r.empty() ? "GitHub に接続できませんでした" : JStr(r, "error_description");
    if (d.error.empty()) d.error = "GitHub に拒否されました（Client ID と OAuth App の「Enable Device Flow」を確かめてください）";
    return d;
  }
  d.deviceCode = JStr(r, "device_code");
  d.userCode = JStr(r, "user_code");
  d.verifyUri = JStr(r, "verification_uri");
  d.interval = JInt(r, "interval", 5);
  d.expires = JInt(r, "expires_in", 900);
  d.ok = !d.deviceCode.empty() && !d.userCode.empty();
  if (!d.ok) d.error = "GitHub からの応答を読めませんでした";
  return d;
}

int PollToken(const std::string& clientId, const std::string& deviceCode, std::string& token, std::string& err) {
  int st = 0;
  std::string r = Http(L"POST", L"github.com", L"/login/oauth/access_token", JsonHeaders(),
                       "client_id=" + clientId + "&device_code=" + deviceCode + "&grant_type=urn:ietf:params:oauth:grant-type:device_code", st);
  token = JStr(r, "access_token");
  if (!token.empty()) return 1;
  std::string e = JStr(r, "error");
  if (e == "authorization_pending") return 0;
  if (e == "slow_down") return 2;
  if (e.empty() && st == 0) return 0;  // 一時的な通信の失敗は、次の回に任せる
  err = e == "expired_token" ? "コードの有効期限が切れました" : e == "access_denied" ? "承認がキャンセルされました" : (e.empty() ? "サインインに失敗しました" : e);
  return -1;
}

static std::wstring AuthHeaders(const std::string& token) {
  return L"Accept: application/vnd.github+json\r\nAuthorization: Bearer " + Wide(token) + L"\r\nX-GitHub-Api-Version: 2022-11-28\r\n";
}

bool GetUser(const std::string& token, std::string& login, std::string& err) {
  int st = 0;
  std::string r = Http(L"GET", L"api.github.com", L"/user", AuthHeaders(token), "", st);
  if (st != 200) { err = st == 401 ? "トークンが無効です" : "ユーザー情報を取得できませんでした"; return false; }
  login = JStr(r, "login");
  return !login.empty();
}

bool ListRepos(const std::string& token, std::vector<Repo>& out, std::string& err) {
  out.clear();
  for (int page = 1; page <= 10; ++page) {
    int st = 0;
    std::string r = Http(L"GET", L"api.github.com",
                         L"/user/repos?per_page=100&sort=pushed&affiliation=owner,collaborator,organization_member&page=" + std::to_wstring(page),
                         AuthHeaders(token), "", st);
    if (st != 200) { err = st == 401 ? "サインインの期限が切れました。もう一度サインインしてください" : "リポジトリの一覧を取得できませんでした"; return false; }
    int found = 0;
    size_t p = 0;
    for (;;) {
      size_t a = KeyPos(r, "full_name", p);
      if (a == std::string::npos) break;
      size_t next = KeyPos(r, "full_name", a + 1);
      size_t end = next == std::string::npos ? r.size() : next;
      Repo rp;
      rp.fullName = JStr(r, "full_name", p, end);
      rp.cloneUrl = JStr(r, "clone_url", a, end);
      size_t pv = KeyPos(r, "private", a);
      rp.priv = pv != std::string::npos && pv < end && r.compare(pv, 4, "true") == 0;
      if (!rp.fullName.empty() && !rp.cloneUrl.empty()) { out.push_back(rp); ++found; }
      if (next == std::string::npos) break;
      p = a + 1;
    }
    if (found < 100) break;
  }
  return true;
}

// 次のコミットの始まり（node_id が C_ で始まる所）を探す。見つからなければ npos
static size_t NextCommit(const std::string& r, size_t from) {
  for (;;) {
    size_t v = KeyPos(r, "node_id", from);
    if (v == std::string::npos) return v;
    if (r.compare(v, 3, "\"C_") == 0) return v;
    from = v;
  }
}

void CommitAvatars(const std::string& token, const std::string& owner, const std::string& repo, std::vector<std::pair<std::string, std::string>>& out) {
  out.clear();
  std::wstring hdr = token.empty() ? L"Accept: application/vnd.github+json\r\n" : AuthHeaders(token);
  for (int page = 1; page <= 3; ++page) {
    int st = 0;
    std::string r = Http(L"GET", L"api.github.com", L"/repos/" + Wide(owner) + L"/" + Wide(repo) + L"/commits?per_page=100&page=" + std::to_wstring(page), hdr, "", st);
    if (st != 200) return;
    // コミットごとに区切る（コミットの node_id は C_ で始まる）
    size_t p = 0;
    int found = 0;
    for (;;) {
      size_t a = NextCommit(r, p);
      if (a == std::string::npos) break;
      size_t b = NextCommit(r, a + 1);
      size_t end = b == std::string::npos ? r.size() : b;
      ++found;
      std::string email = JStr(r, "email", a, end);
      size_t cu = r.find("\"comments_url\"", a);
      if (!email.empty() && cu != std::string::npos && cu < end) {
        size_t au = KeyPos(r, "author", cu);  // 上の階層の author（GitHub のアカウント。ひも付いていなければ null）
        if (au != std::string::npos && au < end && r[au] == '{') {
          std::string url = JStr(r, "avatar_url", au, end);
          if (!url.empty()) out.push_back({email, url});
        }
      }
      if (b == std::string::npos) break;
      p = b;
    }
    if (found < 100) break;
  }
}

// ---- トークンの保存
static std::wstring TokenPath() { return kg::DataDir() + L"\\github.dat"; }

void SaveToken(const std::string& login, const std::string& token) {
  std::string plain = login + "\n" + token;
  DATA_BLOB in{(DWORD)plain.size(), (BYTE*)plain.data()}, out{};
  if (!CryptProtectData(&in, L"KGit GitHub token", nullptr, nullptr, nullptr, 0, &out)) return;
  std::ofstream f(TokenPath(), std::ios::binary | std::ios::trunc);
  f.write((const char*)out.pbData, out.cbData);
  LocalFree(out.pbData);
}

bool LoadToken(std::string& login, std::string& token) {
  std::ifstream f(TokenPath(), std::ios::binary);
  if (!f) return false;
  std::stringstream ss;
  ss << f.rdbuf();
  std::string enc = ss.str();
  if (enc.empty()) return false;
  DATA_BLOB in{(DWORD)enc.size(), (BYTE*)enc.data()}, out{};
  if (!CryptUnprotectData(&in, nullptr, nullptr, nullptr, nullptr, 0, &out)) return false;
  std::string plain((const char*)out.pbData, out.cbData);
  LocalFree(out.pbData);
  size_t nl = plain.find('\n');
  if (nl == std::string::npos) return false;
  login = plain.substr(0, nl);
  token = plain.substr(nl + 1);
  return !token.empty();
}

void ClearToken() { DeleteFileW(TokenPath().c_str()); }

std::string Base64(const std::string& s) {
  static const char* t = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  std::string o;
  size_t i = 0;
  for (; i + 2 < s.size(); i += 3) {
    unsigned v = ((unsigned char)s[i] << 16) | ((unsigned char)s[i + 1] << 8) | (unsigned char)s[i + 2];
    o += t[v >> 18]; o += t[(v >> 12) & 63]; o += t[(v >> 6) & 63]; o += t[v & 63];
  }
  if (i + 1 == s.size()) {
    unsigned v = (unsigned char)s[i] << 16;
    o += t[v >> 18]; o += t[(v >> 12) & 63]; o += "==";
  } else if (i + 2 == s.size()) {
    unsigned v = ((unsigned char)s[i] << 16) | ((unsigned char)s[i + 1] << 8);
    o += t[v >> 18]; o += t[(v >> 12) & 63]; o += t[(v >> 6) & 63]; o += '=';
  }
  return o;
}

}  // namespace gh
