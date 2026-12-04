#pragma once

struct HelpEntry {
  const char* key;
  const char* title;
  const char* body;     // 段落は空行で区切る
  const char* command;  // 実際に実行される git のコマンド（学習用）
  const char* caution;  // 気をつけること（なければ nullptr）
};

const HelpEntry* FindHelp(const char* key);
