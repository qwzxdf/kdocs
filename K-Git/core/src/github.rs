//! GitHub のサインイン（デバイスフロー）とリポジトリの作成。
//! 通信は Windows 10 以降に入っている `curl.exe` で行う（追加の通信ライブラリを持たないため）。
//! トークンは Windows のユーザーごとの暗号化（DPAPI）で `github.dat` に保存する。旧版と同じ形式。
use std::process::{Command, Stdio};

use serde_json::Value;

/// 旧版が使っている OAuth App の Client ID（公開してよい値。秘密ではない）。
pub const DEFAULT_CLIENT_ID: &str = "Ov23li97O2KT2orKgBRj";

/// サインインが無効になっているときの説明。
pub const EXPIRED: &str = "サインインの期限が切れています。もう一度サインインしてください";

#[derive(Debug, Clone, Default)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verify_uri: String,
    pub interval: u64,
    pub expires: u64,
}

pub enum Poll {
    Token(String),
    Pending,
    SlowDown,
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct Created {
    pub clone_url: String,
    pub html_url: String,
}

fn curl(args: &[&str], body: Option<&str>, headers: &[String]) -> Result<(u32, String), String> {
    let mut c = Command::new("curl.exe");
    c.args(["-sS", "--max-time", "30", "-w", "\n%{http_code}"]);
    for h in headers {
        c.args(["-H", h]);
    }
    c.args(args);
    if body.is_some() {
        c.args(["--data-binary", "@-"]);
    }
    c.stdin(if body.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let mut child = c.spawn().map_err(|_| "curl.exe を起動できませんでした".to_string())?;
    if let (Some(b), Some(mut si)) = (body, child.stdin.take()) {
        use std::io::Write;
        let _ = si.write_all(b.as_bytes());
    }
    let o = child.wait_with_output().map_err(|e| e.to_string())?;
    if !o.status.success() {
        let e = String::from_utf8_lossy(&o.stderr).trim().to_string();
        return Err(if e.is_empty() { "GitHub に接続できませんでした".into() } else { format!("GitHub に接続できませんでした（{e}）") });
    }
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    let (text, code) = out.rsplit_once('\n').unwrap_or((&out, "0"));
    Ok((code.trim().parse().unwrap_or(0), text.to_string()))
}

fn json_headers() -> Vec<String> {
    vec!["Accept: application/json".into(), "Content-Type: application/x-www-form-urlencoded".into()]
}

fn api_headers(token: &str) -> Vec<String> {
    vec![
        "Accept: application/vnd.github+json".into(),
        format!("Authorization: Bearer {token}"),
        "X-GitHub-Api-Version: 2022-11-28".into(),
        "User-Agent: KGit".into(),
        "Content-Type: application/json".into(),
    ]
}

pub fn start_device(client_id: &str) -> Result<DeviceCode, String> {
    let body = format!("client_id={client_id}&scope=repo");
    let (st, r) = curl(&["-X", "POST", "https://github.com/login/device/code"], Some(&body), &json_headers())?;
    let v: Value = serde_json::from_str(&r).unwrap_or(Value::Null);
    if st != 200 {
        let m = v["error_description"].as_str().unwrap_or("GitHub に拒否されました（Client ID と OAuth App の「Enable Device Flow」を確かめてください）");
        return Err(m.to_string());
    }
    Ok(DeviceCode {
        device_code: v["device_code"].as_str().unwrap_or("").into(),
        user_code: v["user_code"].as_str().unwrap_or("").into(),
        verify_uri: v["verification_uri"].as_str().unwrap_or("https://github.com/login/device").into(),
        interval: v["interval"].as_u64().unwrap_or(5),
        expires: v["expires_in"].as_u64().unwrap_or(900),
    })
}

pub fn poll_token(client_id: &str, device_code: &str) -> Poll {
    let body = format!("client_id={client_id}&device_code={device_code}&grant_type=urn:ietf:params:oauth:grant-type:device_code");
    let Ok((_, r)) = curl(&["-X", "POST", "https://github.com/login/oauth/access_token"], Some(&body), &json_headers()) else {
        return Poll::Pending; // 一時的な通信の失敗は、次の回に任せる
    };
    let v: Value = serde_json::from_str(&r).unwrap_or(Value::Null);
    if let Some(t) = v["access_token"].as_str().filter(|t| !t.is_empty()) {
        return Poll::Token(t.to_string());
    }
    match v["error"].as_str().unwrap_or("") {
        "authorization_pending" | "" => Poll::Pending,
        "slow_down" => Poll::SlowDown,
        "expired_token" => Poll::Failed("コードの有効期限が切れました".into()),
        "access_denied" => Poll::Failed("承認がキャンセルされました".into()),
        e => Poll::Failed(e.to_string()),
    }
}

pub fn get_user(token: &str) -> Result<String, String> {
    let (st, r) = curl(&["https://api.github.com/user"], None, &api_headers(token))?;
    let v: Value = serde_json::from_str(&r).unwrap_or(Value::Null);
    match (st, v["login"].as_str()) {
        (200, Some(l)) => Ok(l.to_string()),
        (401, _) => Err(EXPIRED.into()),
        _ => Err(format!("ユーザーを読めませんでした（{st}）")),
    }
}

/// 自分のアカウントに、新しいリポジトリを作る。
pub fn create_repo(token: &str, name: &str, private: bool) -> Result<Created, String> {
    let body = serde_json::json!({ "name": name, "private": private }).to_string();
    let (st, r) = curl(&["-X", "POST", "https://api.github.com/user/repos"], Some(&body), &api_headers(token))?;
    let v: Value = serde_json::from_str(&r).unwrap_or(Value::Null);
    if st == 201 {
        return Ok(Created { clone_url: v["clone_url"].as_str().unwrap_or("").into(), html_url: v["html_url"].as_str().unwrap_or("").into() });
    }
    if st == 401 {
        return Err(EXPIRED.into());
    }
    let mut msg = v["message"].as_str().unwrap_or("作成に失敗しました").to_string();
    if let Some(e) = v["errors"][0]["message"].as_str() {
        msg = match e {
            "name already exists on this account" => "同じ名前のリポジトリが、すでにあります".to_string(),
            _ => format!("{msg}（{e}）"),
        };
    }
    Err(format!("{msg}（{st}）"))
}

/// git に渡す、トークン入りの HTTP ヘッダー（リモートの URL にも設定にも残さない）。
pub fn auth_header_arg(token: &str) -> String {
    format!("http.extraheader=AUTHORIZATION: basic {}", base64(&format!("x-access-token:{token}")))
}

pub fn base64(s: &str) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let b = s.as_bytes();
    let mut o = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        o.push(T[(n >> 18) as usize & 63] as char);
        o.push(T[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        o.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    o
}

fn token_path() -> std::path::PathBuf {
    crate::settings::data_dir().join("github.dat")
}

#[cfg(windows)]
fn protect(data: &[u8], encrypt: bool) -> Option<Vec<u8>> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CryptProtectData, CryptUnprotectData};
    unsafe {
        let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        let ok = if encrypt {
            let desc: Vec<u16> = "KGit GitHub token\0".encode_utf16().collect();
            CryptProtectData(&input, desc.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, &mut out)
        } else {
            CryptUnprotectData(&input, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, &mut out)
        };
        if ok == 0 || out.pbData.is_null() {
            return None;
        }
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData as _);
        Some(v)
    }
}

#[cfg(not(windows))]
fn protect(data: &[u8], _encrypt: bool) -> Option<Vec<u8>> {
    Some(data.to_vec())
}

pub fn save_token(login: &str, token: &str) {
    if let Some(enc) = protect(format!("{login}\n{token}").as_bytes(), true) {
        let _ = std::fs::write(token_path(), enc);
    }
}

/// 保存したサインイン（ユーザー名, トークン）。
pub fn load_token() -> Option<(String, String)> {
    let enc = std::fs::read(token_path()).ok().filter(|e| !e.is_empty())?;
    let plain = String::from_utf8(protect(&enc, false)?).ok()?;
    let (login, token) = plain.split_once('\n')?;
    (!token.is_empty()).then(|| (login.to_string(), token.to_string()))
}

pub fn clear_token() {
    let _ = std::fs::remove_file(token_path());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_known_values() {
        assert_eq!(base64("x-access-token:abc"), "eC1hY2Nlc3MtdG9rZW46YWJj");
        assert_eq!(base64("a"), "YQ==");
        assert_eq!(base64("ab"), "YWI=");
    }

    #[test]
    fn token_roundtrip_via_dpapi() {
        let d = std::env::temp_dir().join("kgit-gh-test");
        let _ = std::fs::create_dir_all(&d);
        // data_dir は環境変数で差し替える
        unsafe { std::env::set_var("KGIT_DATA_DIR", &d) };
        save_token("user", "tok123");
        assert_eq!(load_token(), Some(("user".to_string(), "tok123".to_string())));
        clear_token();
        assert_eq!(load_token(), None);
    }
}
