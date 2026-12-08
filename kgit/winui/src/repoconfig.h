#pragma once
// リポジトリの設定ファイル（.gitignore・.editorconfig・.gitattributes）を 画面から読み書きするための部分。
// .gitignore と .gitattributes は「KGit が管理する範囲」を目印のコメントで囲んで書く（外側の手書きの行は そのまま残す）。
// .editorconfig は 行ごとに保持して 該当の行だけ書き換える（コメントや 知らない項目も残る）。
#include <set>
#include <string>
#include <vector>

namespace kg {

// ---------------------------------------------------------------- .gitignore
struct IgnoreTemplate {
  const char* id;        // 内部の名前（ブロックの中の目印にも使う）
  const char* title;     // 画面に出す名前
  const char* patterns;  // 改行で区切った パターン
};
const std::vector<IgnoreTemplate>& IgnoreTemplates();

struct IgnoreState {
  std::set<std::string> templates;  // 選んだテンプレートの id
  std::vector<std::string> custom;  // 追加のパターン
};
IgnoreState ReadIgnore(const std::wstring& repo);
// 書き込む。ファイルの中身が変わったら true。added には 足した行数の目安を入れる
bool WriteIgnore(const std::wstring& repo, const IgnoreState& st, int* addedLines = nullptr);

// ---------------------------------------------------------------- .editorconfig
class EditorConfig {
 public:
  static EditorConfig Load(const std::wstring& path);  // なければ 空の（root = true だけの）設定
  bool Save(const std::wstring& path) const;           // 変わったときだけ書く。書いたら true
  bool existed() const { return existed_; }

  std::vector<std::string> Sections() const;  // [..] の中身の一覧（先頭の root 部分は含まない）
  bool HasSection(const std::string& glob) const;
  void AddSection(const std::string& glob);
  void RemoveSection(const std::string& glob);
  // glob が空なら 先頭（[ の前）の部分。値が空文字なら 項目を消す
  std::string Get(const std::string& glob, const std::string& key) const;
  void Set(const std::string& glob, const std::string& key, const std::string& value);

 private:
  struct Range { int begin, end; bool ok; };  // [begin, end) の行
  Range Find(const std::string& glob) const;
  std::vector<std::string> lines_;
  std::string eol_ = "\r\n";
  bool existed_ = false;
  std::string original_;
};

// ---------------------------------------------------------------- .gitattributes
struct AttrState {
  int eol = 0;                      // 0 指定しない、1 text=auto（OS に合わせる）、2 LF に統一、3 CRLF に統一
  bool batCrlf = false;             // .bat と .cmd は CRLF
  bool shLf = false;                // .sh は LF
  std::vector<std::string> binary;  // バイナリとして扱う拡張子（ドットなし）
  std::vector<std::string> lfs;     // Git LFS で扱う拡張子
};
AttrState ReadAttrs(const std::wstring& repo);
bool WriteAttrs(const std::wstring& repo, const AttrState& st);

// ---------------------------------------------------------------- 共通
std::string ReadTextFile(const std::wstring& path);
bool WriteTextFile(const std::wstring& path, const std::string& text);  // 一時ファイル経由で置き換える

}  // namespace kg
