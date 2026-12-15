//! 前面のウィンドウが、勉強の対象（エディター）か、AI アシスタントか、それ以外かを分ける。
//! OS に依存しない純粋な関数なので、ウィンドウの名前をそのまま渡してテストできる。

/// 前面のウィンドウの種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// 勉強の対象（Visual Studio、VS Code など）。ここでのキー入力を数える。
    Target,
    /// AI アシスタント（Claude、ChatGPT、Gemini、Copilot）。見ている間は、思考中の上限を延ばす。
    Assistant,
    /// それ以外。
    Other,
}

/// 判定のルール。名前は、大文字と小文字を区別せずに比べる。
#[derive(Debug, Clone)]
pub struct Rules {
    /// 勉強の対象にするプロセス名。
    pub targets: Vec<String>,
    /// AI アシスタントのアプリのプロセス名（ブラウザではないもの）。
    pub assistant_apps: Vec<String>,
    /// ブラウザのプロセス名。タイトルに `assistant_titles` が含まれていたら、AI アシスタントとみなす。
    pub browsers: Vec<String>,
    /// ブラウザのタイトルに含まれていたら、AI アシスタントとみなす語。
    pub assistant_titles: Vec<String>,
}

impl Default for Rules {
    fn default() -> Self {
        let v = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect();
        Self {
            targets: v(&["devenv.exe", "Code.exe"]),
            assistant_apps: v(&["Claude.exe", "ChatGPT.exe", "Copilot.exe"]),
            browsers: v(&[
                "chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "vivaldi.exe", "opera.exe",
            ]),
            assistant_titles: v(&["ChatGPT", "Gemini", "Claude", "Copilot"]),
        }
    }
}

fn contains_ci(list: &[String], name: &str) -> bool {
    list.iter().any(|s| s.eq_ignore_ascii_case(name))
}

impl Rules {
    /// プロセス名（例: `devenv.exe`）とウィンドウのタイトルから、種類を決める。
    /// 対象のエディターを先に判定する。VS Code のタイトルに「Copilot」が入っていても、エディターとして扱う。
    pub fn classify(&self, process: &str, title: &str) -> Kind {
        if contains_ci(&self.targets, process) {
            return Kind::Target;
        }
        if contains_ci(&self.assistant_apps, process) {
            return Kind::Assistant;
        }
        if contains_ci(&self.browsers, process) {
            let lower = title.to_lowercase();
            if self.assistant_titles.iter().any(|w| lower.contains(&w.to_lowercase())) {
                return Kind::Assistant;
            }
        }
        Kind::Other
    }
}

/// ウィンドウのタイトルから、プロジェクトの名前を取り出す。取れなければ空。
///
/// - Visual Studio: 「ソリューション - ファイル - Microsoft Visual Studio」（実機で確かめた形）→ 先頭の部分
/// - VS Code: 「ファイル - フォルダー - Visual Studio Code」→ 後ろから 2 番目の部分。
///   ファイルを開いていないときの「フォルダー - Visual Studio Code」は先頭の部分。
///   VS Code の形は、まだ実機では確かめていない（一般的な形からの推測）。
pub fn project_hint(process: &str, title: &str) -> String {
    let parts: Vec<&str> = title.split(" - ").map(str::trim).filter(|s| !s.is_empty()).collect();
    if process.eq_ignore_ascii_case("devenv.exe") {
        // 末尾の「Microsoft Visual Studio」を除いた先頭
        return match parts.as_slice() {
            [] => String::new(),
            [only] if only.contains("Visual Studio") => String::new(),
            [first, ..] => first.to_string(),
        };
    }
    if process.eq_ignore_ascii_case("Code.exe") {
        let body: Vec<&str> = parts.iter().copied().filter(|p| !p.contains("Visual Studio Code")).collect();
        return match body.as_slice() {
            [] => String::new(),
            [only] => only.to_string(),
            [.., folder] => folder.to_string(),
        };
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn エディターは対象() {
        let r = Rules::default();
        assert_eq!(r.classify("devenv.exe", "MyGame - Microsoft Visual Studio"), Kind::Target);
        assert_eq!(r.classify("Code.exe", "main.rs - kdocs - Visual Studio Code"), Kind::Target);
        assert_eq!(r.classify("DEVENV.EXE", ""), Kind::Target); // 大文字小文字は区別しない
    }

    #[test]
    fn エディターのタイトルにaiの名前があっても対象() {
        let r = Rules::default();
        assert_eq!(r.classify("Code.exe", "Copilot Chat - Visual Studio Code"), Kind::Target);
    }

    #[test]
    fn aiのアプリはアシスタント() {
        let r = Rules::default();
        assert_eq!(r.classify("Claude.exe", "Claude"), Kind::Assistant);
    }

    #[test]
    fn ブラウザはタイトルで見分ける() {
        let r = Rules::default();
        assert_eq!(r.classify("chrome.exe", "ChatGPT - Google Chrome"), Kind::Assistant);
        assert_eq!(r.classify("msedge.exe", "gemini.google.com - Microsoft Edge"), Kind::Assistant);
        assert_eq!(r.classify("firefox.exe", "Rust 言語 - Mozilla Firefox"), Kind::Other);
    }

    #[test]
    fn ブラウザ以外はタイトルに語があっても対象外() {
        let r = Rules::default();
        assert_eq!(r.classify("notepad.exe", "Claude のメモ"), Kind::Other);
    }

    #[test]
    fn プロジェクト名はタイトルから取る() {
        assert_eq!(project_hint("devenv.exe", "Prest - Scene.cpp* - Microsoft Visual Studio"), "Prest");
        assert_eq!(project_hint("devenv.exe", "Microsoft Visual Studio"), "");
        assert_eq!(project_hint("Code.exe", "main.rs - kdocs - Visual Studio Code"), "kdocs");
        assert_eq!(project_hint("Code.exe", "kdocs - Visual Studio Code"), "kdocs");
        assert_eq!(project_hint("Code.exe", "Visual Studio Code"), "");
        assert_eq!(project_hint("notepad.exe", "a - b"), "");
    }
}
