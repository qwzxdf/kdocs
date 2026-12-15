//! 配色（ダークとライト）。`set_light` で切り替える。
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::Rgba;

static LIGHT: AtomicBool = AtomicBool::new(false);

pub fn set_light(b: bool) {
    LIGHT.store(b, Ordering::Relaxed);
}

pub fn is_light() -> bool {
    LIGHT.load(Ordering::Relaxed)
}

/// Windows のアプリのテーマ（ライトか）を調べる。
pub fn system_is_light() -> bool {
    let mut c = std::process::Command::new("reg");
    c.args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "/v", "AppsUseLightTheme"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c.output().map(|o| String::from_utf8_lossy(&o.stdout).contains("0x1")).unwrap_or(false)
}

const fn hex(v: u32) -> Rgba {
    Rgba {
        r: ((v >> 16) & 0xff) as f32 / 255.0,
        g: ((v >> 8) & 0xff) as f32 / 255.0,
        b: (v & 0xff) as f32 / 255.0,
        a: 1.0,
    }
}

macro_rules! color {
    ($name:ident, $dark:expr, $light:expr) => {
        pub fn $name() -> Rgba {
            if LIGHT.load(Ordering::Relaxed) { hex($light) } else { hex($dark) }
        }
    };
}

// 旧版（WinUI 3）の見た目に合わせた配色。背景 → カード → 入力欄の順に明るくなる。
color!(bg, 0x161616, 0xf3f3f3);
color!(panel, 0x1e1e1e, 0xffffff);
color!(panel_hi, 0x272727, 0xf6f6f6);
color!(hover, 0x2d2d2d, 0xeaeaea);
color!(select, 0x26393b, 0xd9eef0);
color!(border, 0x2c2c2c, 0xe0e0e0);
color!(input_bg, 0x272727, 0xfbfbfb);
color!(fg, 0xececec, 0x1a1a1a);
color!(dim, 0x9a9a9a, 0x666666);
color!(accent, 0x62a1a5, 0x0e7c86);
color!(accent_bg, 0x2f6b70, 0x9fd6da);
/// 主ボタンの地と、その上の文字
color!(primary, 0x8ce7ed, 0x0e7c86);
color!(on_primary, 0x00363a, 0xffffff);
color!(add_fg, 0x6ccb5f, 0x1a7f37);
color!(add_bg, 0x1b3324, 0xdafbe1);
color!(del_fg, 0xff7b72, 0xcf222e);
color!(del_bg, 0x3a2226, 0xffebe9);
color!(hunk_bg, 0x232b2c, 0xe3f2f3);
color!(warn, 0xe9c46a, 0x9a6700);
color!(warn_bg, 0x2f2511, 0xfff8c5);
color!(flyout, 0x2b2b2b, 0xfcfcfc);
