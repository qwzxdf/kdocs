#pragma once
// リポジトリの文字コード・改行をそろえる（変換前の確認用に、書き込まずに数えることもできる）。
#include <string>
#include <vector>

namespace kg {

struct EncOptions {
  int target = 0;                 // 0 UTF-8（BOM なし）、1 UTF-8（BOM あり。非 ASCII を含むファイルだけ）
  int eol = 0;                    // 0 CRLF、1 LF、2 変えない
  std::vector<std::string> exts;  // 対象の拡張子（小文字、ドットなし）
  bool editorconfig = true;       // .editorconfig を作る（すでにあれば触らない）
  bool gitattributes = false;     // .gitattributes を作る（すでにあれば触らない）
};

struct EncReport {
  int scanned = 0;      // 調べたファイル数
  int changed = 0;      // 変わる（変えた）ファイル数
  int fromSjis = 0;     // Shift_JIS（CP932）から変換
  int fromUtf16 = 0;    // UTF-16 から変換
  int bomAdded = 0, bomRemoved = 0;
  int eolChanged = 0;   // 改行だけが変わる
  int skippedBinary = 0, skippedUnknown = 0, skippedDeclared = 0, failed = 0;
  std::vector<std::string> samples;  // 変わるファイルの例（先頭から）
  std::string editorconfigNote;      // .editorconfig / .gitattributes について
};

// files は、リポジトリからの相対パス（/ 区切り）。apply が false なら、数えるだけ。
EncReport ConvertFiles(const std::wstring& repo, const std::vector<std::string>& files, const EncOptions& o, bool apply);

std::vector<std::string> DefaultTextExts();

}  // namespace kg
