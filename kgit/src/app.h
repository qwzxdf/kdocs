#pragma once
#include <windows.h>

#include <string>
#include <vector>

namespace app {

// ---- 通常起動 ----
void Init(HWND hwnd, float dpiScale);
void Frame();
void OnActivate();      // ウィンドウが前面に戻った（状態を読み直す）
void Shutdown();
void AfterFrame();      // 1 フレームを描いたあとに呼ぶ（フォルダ選びなど、メッセージ ループを止める処理）
bool WantsFastFrames(); // 入力欄の点滅などで、短い間隔で描きたいか
bool IsBusy();

// 設定（ウィンドウ位置など。起動時に読む）
struct WindowPlacement {
  int x = CW_USEDEFAULT, y = CW_USEDEFAULT, w = 1360, h = 840;
  bool maximized = false;
};
WindowPlacement LoadWindowPlacement();
void SaveWindowPlacement(const WindowPlacement& p);

// ---- Windows 起動時の自動同期（--auto）----
struct AutoSyncSummary {
  int repos = 0;
  int updated = 0;      // pull で進んだリポジトリ数
  int failed = 0;
  std::vector<std::string> lines;
};
AutoSyncSummary RunAutoSync();

}  // namespace app
