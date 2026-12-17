//! 自分の更新の確認。GitHub のリリース（タグが `kgit-v<版>`）に、`KGit-Setup-<版>.exe` が付いていれば、新しい版とみなす。
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Debug, Clone)]
pub struct Update {
    pub version: String,
    pub url: String,
}

const RELEASES: &str = "https://api.github.com/repos/qwzxdf/kdocs/releases?per_page=30";

fn curl_cmd() -> Command {
    let mut c = Command::new("curl.exe");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// "0.2.10" → [0, 2, 10]。読めない部分は 0 として比べる。
fn parse_ver(v: &str) -> Vec<u32> {
    v.split('.').map(|p| p.trim().parse().unwrap_or(0)).collect()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let (a, b) = (parse_ver(latest), parse_ver(current));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    false
}

/// リリースの一覧（JSON）から、いちばん新しい K-Git の版を選ぶ。
pub fn pick_latest(json: &str, current: &str) -> Option<Update> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let mut best: Option<Update> = None;
    for r in v.as_array()? {
        if r["draft"].as_bool().unwrap_or(false) || r["prerelease"].as_bool().unwrap_or(false) {
            continue;
        }
        let Some(ver) = r["tag_name"].as_str().and_then(|t| t.strip_prefix("kgit-v")) else { continue };
        let url = r["assets"].as_array().and_then(|a| {
            a.iter().find_map(|x| {
                let n = x["name"].as_str()?;
                (n.starts_with("KGit-Setup-") && n.ends_with(".exe")).then(|| x["browser_download_url"].as_str().map(str::to_string)).flatten()
            })
        });
        let Some(url) = url else { continue };
        if is_newer(ver, current) && best.as_ref().is_none_or(|b| is_newer(ver, &b.version)) {
            best = Some(Update { version: ver.to_string(), url });
        }
    }
    best
}

/// 新しい版があれば返す。ネットワークに繋がらないときは Err。
pub fn check(current: &str) -> Result<Option<Update>, String> {
    let o = curl_cmd()
        .args(["-sS", "--max-time", "20", "-H", "Accept: application/vnd.github+json", "-H", "User-Agent: KGit", RELEASES])
        .stdin(Stdio::null())
        .output()
        .map_err(|_| "curl.exe を起動できませんでした".to_string())?;
    if !o.status.success() {
        return Err("更新の確認で接続できませんでした".into());
    }
    Ok(pick_latest(&String::from_utf8_lossy(&o.stdout), current))
}

/// インストーラーを一時フォルダーに落として、静かに実行する（実行中の K-Git は、インストーラーが閉じる）。
pub fn download_and_run(u: &Update) -> Result<(), String> {
    // 取得先は https://github.com/ 以下だけ（リリースの JSON の中身をそのまま信用しない）
    if !u.url.starts_with("https://github.com/qwzxdf/kdocs/releases/download/") {
        return Err("更新の取得先が想定と違います".into());
    }
    let mut p: PathBuf = std::env::temp_dir();
    p.push(format!("KGit-Setup-{}.exe", u.version));
    let ok = curl_cmd()
        .args(["-sS", "-L", "--max-time", "300", "-o"])
        .arg(&p)
        .arg(&u.url)
        .stdin(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok || std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0) < 1_000_000 {
        return Err("更新のダウンロードに失敗しました".into());
    }
    Command::new(&p)
        .args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS", "/RESTARTAPPLICATIONS"])
        .spawn()
        .map_err(|e| format!("インストーラーを起動できませんでした（{e}）"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert!(is_newer("0.2.1", "0.2.0"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("0.1.9", "0.2.0"));
    }

    #[test]
    fn picks_highest_kgit_release() {
        let j = r#"[
          {"tag_name":"kstudy-v9.0.0","assets":[{"name":"K-Study-Setup-9.0.0.exe","browser_download_url":"https://x/s.exe"}]},
          {"tag_name":"kgit-v0.2.1","assets":[{"name":"KGit-Setup-0.2.1.exe","browser_download_url":"https://github.com/qwzxdf/kdocs/releases/download/kgit-v0.2.1/KGit-Setup-0.2.1.exe"}]},
          {"tag_name":"kgit-v0.2.2","draft":true,"assets":[{"name":"KGit-Setup-0.2.2.exe","browser_download_url":"https://x/d.exe"}]},
          {"tag_name":"kgit-v0.1.0","assets":[]}
        ]"#;
        let u = pick_latest(j, "0.2.0").unwrap();
        assert_eq!(u.version, "0.2.1");
        assert!(pick_latest(j, "0.2.1").is_none());
    }
}
