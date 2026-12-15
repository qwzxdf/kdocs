//! Windows 起動時の自動起動。`HKCU\Software\Microsoft\Windows\CurrentVersion\Run` に登録する（管理者権限は要らない）。
//! レジストリの API を直接呼ばず、`reg.exe` を窓なしで呼ぶ。インストーラーも同じ場所・同じ名前（`K-Study`）に書く。

use std::os::windows::process::CommandExt;
use std::process::Command;

const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "K-Study";
/// コンソールの窓を出さない（`CREATE_NO_WINDOW`）。
const NO_WINDOW: u32 = 0x0800_0000;

fn reg(args: &[&str]) -> bool {
    Command::new("reg").args(args).creation_flags(NO_WINDOW).output().is_ok_and(|o| o.status.success())
}

/// 自動起動に登録しているか。
pub fn is_enabled() -> bool {
    reg(&["query", KEY, "/v", NAME])
}

/// 自動起動に登録する。`exe` は、常駐側（`kstudy-tray.exe`）のフルパス。
pub fn enable(exe: &std::path::Path) -> bool {
    let value = format!("\"{}\"", exe.display());
    reg(&["add", KEY, "/v", NAME, "/t", "REG_SZ", "/d", &value, "/f"])
}

pub fn disable() -> bool {
    // 登録がなくても失敗するだけなので、結果は気にしない。
    reg(&["delete", KEY, "/v", NAME, "/f"]);
    true
}

/// 常駐側の実行ファイル（このアプリと同じフォルダーにある `kstudy-tray.exe`）。
pub fn tray_exe() -> Option<std::path::PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("kstudy-tray.exe"))
}

/// 開発中のビルド（`target` フォルダー）かどうか。開発用のパスを、自動起動に登録しないための判定。
pub fn is_dev_build() -> bool {
    std::env::current_exe().map(|p| p.to_string_lossy().to_lowercase().contains("\\target\\")).unwrap_or(false)
}
