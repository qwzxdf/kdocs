//! 配色（ダーク）。
use gpui::Rgba;

const fn hex(v: u32) -> Rgba {
    Rgba {
        r: ((v >> 16) & 0xff) as f32 / 255.0,
        g: ((v >> 8) & 0xff) as f32 / 255.0,
        b: (v & 0xff) as f32 / 255.0,
        a: 1.0,
    }
}

pub const BG: Rgba = hex(0x1b1d21);
pub const PANEL: Rgba = hex(0x22252a);
pub const PANEL_HI: Rgba = hex(0x2c3036);
pub const HOVER: Rgba = hex(0x2a2e35);
pub const SELECT: Rgba = hex(0x2f3b52);
pub const BORDER: Rgba = hex(0x333840);
pub const INPUT_BG: Rgba = hex(0x16181b);
pub const TEXT: Rgba = hex(0xe6e8eb);
pub const DIM: Rgba = hex(0x8b929c);
pub const ACCENT: Rgba = hex(0x4c8bf5);
pub const ACCENT_BG: Rgba = hex(0x2f5fb8);
pub const ADD_FG: Rgba = hex(0x7ee787);
pub const ADD_BG: Rgba = hex(0x1d3326);
pub const DEL_FG: Rgba = hex(0xff7b72);
pub const DEL_BG: Rgba = hex(0x3d2226);
pub const HUNK_BG: Rgba = hex(0x20283a);
pub const WARN: Rgba = hex(0xe5aa28);
pub const WARN_BG: Rgba = hex(0x3a3118);
