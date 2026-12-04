#pragma once
// 1 つのリポジトリの Fetch と、安全なときだけの Pull（--ff-only）。
#include <string>
#include <vector>

namespace kg {

struct SyncOutcome {
  std::string line;
  std::string path;
  bool updated = false, failed = false;
  int behind = 0;
  std::string tip;      // 相手側の先頭コミット（同じ内容を 2 回 通知しないための目印）
  std::string commits;  // 新しいコミットの「作者: 題名」（最大 5 行）
};

SyncOutcome SyncRepo(const std::string& repoPath, int attempts, bool pull);

// Windows 起動時の --auto。ウィンドウなしで同期して、更新か失敗があれば通知を出す。
int RunAuto(void* hInstance);

}  // namespace kg
