//! 配色（ダークとライト）。`set_light` で切り替える。
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::Rgba;

static LIGHT: AtomicBool = AtomicBool::new(false);
static MICA: AtomicBool = AtomicBool::new(false);

/// Mica（Windows 11 の素材）。オンのときは、背景を透明にして、パネルを半透明の白で重ねる。
pub fn set_mica(b: bool) {
    MICA.store(b, Ordering::Relaxed);
}

pub fn is_mica() -> bool {
    MICA.load(Ordering::Relaxed)
}

fn white(a: f32) -> Rgba {
    Rgba { r: 1.0, g: 1.0, b: 1.0, a }
}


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
pub fn bg() -> Rgba {
    let light = LIGHT.load(Ordering::Relaxed);
    if MICA.load(Ordering::Relaxed) {
        if light { Rgba{r:0.,g:0.,b:0.,a:0.} } else { Rgba{r:0.,g:0.,b:0.,a:0.} }
    } else if light {
        hex(0xf3f3f3)
    } else {
        hex(0x161616)
    }
}
pub fn panel() -> Rgba {
    let light = LIGHT.load(Ordering::Relaxed);
    if MICA.load(Ordering::Relaxed) {
        if light { white(0.55) } else { white(0.045) }
    } else if light {
        hex(0xffffff)
    } else {
        hex(0x1e1e1e)
    }
}
pub fn panel_hi() -> Rgba {
    let light = LIGHT.load(Ordering::Relaxed);
    if MICA.load(Ordering::Relaxed) {
        if light { white(0.75) } else { white(0.075) }
    } else if light {
        hex(0xf6f6f6)
    } else {
        hex(0x272727)
    }
}
pub fn hover() -> Rgba {
    let light = LIGHT.load(Ordering::Relaxed);
    if MICA.load(Ordering::Relaxed) {
        if light { Rgba{r:0.,g:0.,b:0.,a:0.08} } else { white(0.13) }
    } else if light {
        hex(0xe2e2e2)
    } else {
        hex(0x3b3b3b)
    }
}
color!(select, 0x26393b, 0xd9eef0);
color!(border, 0x2c2c2c, 0xe0e0e0);
pub fn input_bg() -> Rgba {
    let light = LIGHT.load(Ordering::Relaxed);
    if MICA.load(Ordering::Relaxed) {
        if light { white(0.8) } else { white(0.07) }
    } else if light {
        hex(0xfbfbfb)
    } else {
        hex(0x272727)
    }
}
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

/// 構文の色（VS Dark+ / Light+ に近い色）。
pub fn tok_color(t: crate::syntax::Tok) -> Rgba {
    use crate::syntax::Tok::*;
    let light = LIGHT.load(Ordering::Relaxed);
    hex(match (t, light) {
        (Plain, _) => return fg(),
        (Keyword, false) => 0x569cd6,
        (Keyword, true) => 0x0000ff,
        (Control, false) => 0xc586c0,
        (Control, true) => 0xaf00db,
        (Type, false) => 0x4ec9b0,
        (Type, true) => 0x267f99,
        (Func, false) => 0xdcdcaa,
        (Func, true) => 0x795e26,
        (Str, false) => 0xce9178,
        (Str, true) => 0xa31515,
        (Num, false) => 0xb5cea8,
        (Num, true) => 0x098658,
        (Comment, false) => 0x6a9955,
        (Comment, true) => 0x008000,
        (Preproc, false) => 0x9b9b9b,
        (Preproc, true) => 0x6f6f6f,
    })
}
