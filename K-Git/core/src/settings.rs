//! 設定。旧版（C++ / WinUI 3）と同じ `%APPDATA%\KGit\settings.txt` を読み書きする（同じ形式）。
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct RepoEntry {
    pub path: String,
    pub auto_sync: bool,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub repos: Vec<RepoEntry>,
    pub active: usize,
    pub recent: Vec<String>,
    pub clone_dir: String,
    /// 0 システムに合わせる、1 ライト、2 ダーク
    pub theme: u8,
    pub fetch_on_open: bool,
    pub stage_all_if_empty: bool,
    /// 0 早送りのみ、1 リベース、2 マージ
    pub pull_mode: u8,
    /// 開いている間の自動 Fetch の間隔（分）。0 でやらない
    pub auto_minutes: u32,
    pub auto_pull: bool,
    pub notify: bool,
    /// Mica（Windows 11 の素材）の背景
    pub mica: bool,
    pub win: (i32, i32, i32, i32, bool),
    /// このアプリが知らない行（旧版の設定）。書き戻すときに残す
    pub extra: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            repos: Vec::new(),
            active: 0,
            recent: Vec::new(),
            clone_dir: String::new(),
            theme: 0,
            fetch_on_open: true,
            stage_all_if_empty: true,
            pull_mode: 0,
            auto_minutes: 5,
            auto_pull: true,
            notify: true,
            mica: false,
            win: (-1, -1, 1360, 840, false),
            extra: Vec::new(),
        }
    }
}

pub fn data_dir() -> PathBuf {
    let d = match std::env::var_os("KGIT_DATA_DIR") {
        Some(v) => PathBuf::from(v),
        None => PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("KGit"),
    };
    let _ = std::fs::create_dir_all(&d);
    d
}

fn settings_path() -> PathBuf {
    data_dir().join("settings.txt")
}

pub fn parse_settings(text: &str) -> Settings {
    let mut s = Settings::default();
    for line in text.lines() {
        let line = line.trim_start_matches('\u{feff}').trim_end_matches('\r');
        let Some((k, v)) = line.split_once('=') else { continue };
        let num = || v.trim().parse::<i64>().unwrap_or(0);
        match k {
            "repo" => {
                let mut c = v.chars();
                if let (Some(f), Some('|')) = (c.next(), c.next()) {
                    let p: String = v.chars().skip(2).collect();
                    if !p.is_empty() {
                        s.repos.push(RepoEntry { path: p, auto_sync: f == '1' });
                    }
                }
            }
            "active" => s.active = num().max(0) as usize,
            "recent" => {
                if s.recent.len() < 500 {
                    s.recent.push(v.into())
                }
            }
            "cloneDir" => s.clone_dir = v.into(),
            "theme" => s.theme = num().clamp(0, 2) as u8,
            "fetchOnOpen" => s.fetch_on_open = v == "1",
            "micaRs" => s.mica = v == "1",
            "stageAll" => s.stage_all_if_empty = v == "1",
            "pullMode" => s.pull_mode = num().clamp(0, 2) as u8,
            "autoMinutes" => s.auto_minutes = num().clamp(0, 240) as u32,
            "autoPull" => s.auto_pull = v == "1",
            "notify" => s.notify = v == "1",
            "win" => {
                let n: Vec<i32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if n.len() == 5 && n[2] > 400 && n[3] > 300 {
                    s.win = (n[0], n[1], n[2], n[3], n[4] != 0);
                }
            }
            _ => s.extra.push(line.to_string()),
        }
    }
    if s.active >= s.repos.len() {
        s.active = 0;
    }
    s
}

pub fn format_settings(s: &Settings) -> String {
    let b = |v: bool| if v { 1 } else { 0 };
    let mut o = String::new();
    for r in &s.repos {
        o += &format!("repo={}|{}\n", b(r.auto_sync), r.path);
    }
    for r in &s.recent {
        o += &format!("recent={r}\n");
    }
    o += &format!("active={}\ntheme={}\n", s.active, s.theme);
    if !s.clone_dir.is_empty() {
        o += &format!("cloneDir={}\n", s.clone_dir);
    }
    o += &format!(
        "fetchOnOpen={}\nstageAll={}\npullMode={}\nautoMinutes={}\nautoPull={}\nnotify={}\nmicaRs={}\n",
        b(s.fetch_on_open),
        b(s.stage_all_if_empty),
        s.pull_mode,
        s.auto_minutes,
        b(s.auto_pull),
        b(s.notify),
        b(s.mica)
    );
    for l in &s.extra {
        o += l;
        o.push('\n');
    }
    o += &format!("win={},{},{},{},{}\n", s.win.0, s.win.1, s.win.2, s.win.3, b(s.win.4));
    o
}

pub fn load() -> Settings {
    std::fs::read_to_string(settings_path()).map(|t| parse_settings(&t)).unwrap_or_default()
}

/// 一時ファイルに書いてから置き換える（書き込み中に落ちても前の設定が残る）。
pub fn save(s: &Settings) {
    let p = settings_path();
    let tmp = p.with_extension("txt.tmp");
    if std::fs::write(&tmp, format_settings(s)).is_ok() {
        let _ = std::fs::rename(&tmp, &p);
    }
}

pub fn base_name(path: &str) -> String {
    path.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(path).to_string()
}

/// Windows 起動時の自動実行（`HKCU\...\Run` の `KGit`）。`reg.exe` で読み書きする。
pub fn startup_registered() -> bool {
    reg(&["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "KGit"])
}

pub fn set_startup_registered(on: bool) {
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    if on {
        if let Ok(exe) = std::env::current_exe() {
            let v = format!("\"{}\" --auto", exe.display());
            reg(&["add", key, "/v", "KGit", "/t", "REG_SZ", "/d", &v, "/f"]);
        }
    } else {
        reg(&["delete", key, "/v", "KGit", "/f"]);
    }
}

fn reg(args: &[&str]) -> bool {
    let mut c = std::process::Command::new("reg");
    c.args(args).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c.status().map(|s| s.success()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_unknown_keys() {
        let t = "repo=1|C:\\a\\b\nrepo=0|D:\\c\nactive=1\nautoMinutes=9\nlang=1\nwin=10,20,800,600,1\n";
        let s = parse_settings(t);
        assert_eq!(s.repos.len(), 2);
        assert!(!s.repos[1].auto_sync);
        assert_eq!((s.active, s.auto_minutes), (1, 9));
        assert_eq!(s.win, (10, 20, 800, 600, true));
        let o = format_settings(&s);
        assert!(o.contains("lang=1") && o.contains("repo=1|C:\\a\\b"));
        assert_eq!(parse_settings(&o).repos[0].path, "C:\\a\\b");
    }

    #[test]
    fn names() {
        assert_eq!(base_name("C:\\x\\kdocs\\"), "kdocs");
    }
}
