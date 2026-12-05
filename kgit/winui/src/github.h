#pragma once
// GitHub へのサインイン（OAuth の Device Flow）と、リポジトリ一覧の取得。
// 通信は WinHTTP、トークンの保存は DPAPI（Windows のユーザーに結びついた暗号化）。
#include <string>
#include <vector>

namespace gh {

struct DeviceCode {
  bool ok = false;
  std::string deviceCode, userCode, verifyUri, error;
  int interval = 5;   // 確認の間隔（秒）
  int expires = 900;  // コードの有効期間（秒）
};
DeviceCode StartDevice(const std::string& clientId);

// 承認されたかを 1 回確かめる。0: まだ、1: できた（token に入る）、2: 間隔を延ばす、-1: 失敗（err に理由）
int PollToken(const std::string& clientId, const std::string& deviceCode, std::string& token, std::string& err);

bool GetUser(const std::string& token, std::string& login, std::string& err);

struct Repo {
  std::string fullName;  // owner/name
  std::string cloneUrl;
  bool priv = false;
};
bool ListRepos(const std::string& token, std::vector<Repo>& out, std::string& err);

// 直近のコミットから「メールアドレス → GitHub のアイコン URL」を集める（メールが非公開でも 同じ人のアイコンが分かる）。token は空でもよい
void CommitAvatars(const std::string& token, const std::string& owner, const std::string& repo, std::vector<std::pair<std::string, std::string>>& out);

// トークンの保存（%APPDATA%\KGit\github.dat。DPAPI で暗号化）
void SaveToken(const std::string& login, const std::string& token);
bool LoadToken(std::string& login, std::string& token);
void ClearToken();

std::string Base64(const std::string& s);

}  // namespace gh
