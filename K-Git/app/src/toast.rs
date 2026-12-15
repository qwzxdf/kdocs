//! Windows の通知（バルーン）。`powershell` の NotifyIcon を使う。
//! 本文はリモートから来た文字列を含むので、コマンドラインに埋め込まず環境変数で渡す。
use std::process::{Command, Stdio};

/// 既定のブラウザーで URL を開く。
pub fn open_url(url: &str) {
    let mut c = std::process::Command::new("cmd");
    c.args(["/C", "start", "", url]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let _ = c.spawn();
}

pub fn show(title: &str, text: &str) {
    let script = "Add-Type -AssemblyName System.Windows.Forms; Add-Type -AssemblyName System.Drawing; \
        $n = New-Object System.Windows.Forms.NotifyIcon; $n.Icon = [System.Drawing.SystemIcons]::Information; \
        $n.Visible = $true; $n.ShowBalloonTip(9000, $env:KGIT_TOAST_TITLE, $env:KGIT_TOAST_TEXT, 'Info'); \
        Start-Sleep -Seconds 10; $n.Dispose()";
    let mut c = Command::new("powershell");
    c.args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", script])
        .env("KGIT_TOAST_TITLE", title)
        .env("KGIT_TOAST_TEXT", text)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let _ = c.spawn();
}
