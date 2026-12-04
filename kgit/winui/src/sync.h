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
};

SyncOutcome SyncRepo(const std::string& repoPath, int attempts, bool pull);

// Windows 起動時の --auto。ウィンドウなしで同期して、更新か失敗があれば通知を出す。
int RunAuto(void* hInstance);

}  // namespace kg
