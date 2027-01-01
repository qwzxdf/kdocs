#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! K-Git: 起動が速い日本語の Git クライアント（Rust + GPUI）。

mod app;
mod assets;
mod editor;
mod help;
mod input;
mod syntax;
mod theme;
mod toast;
mod views;

use gpui::{App, Bounds, KeyBinding, WindowBounds, WindowOptions, prelude::*, px, size};
use kgit_core::parse::format_datetime;
use kgit_core::settings;
use kgit_core::sync::sync_all;

use app::KGit;
use views::*;

/// `--auto`: 窓を出さずに、登録したリポジトリを Fetch / Pull して、更新があれば通知する。
fn run_auto() {
    let s = settings::load();
    let paths: Vec<String> = s.repos.iter().filter(|r| r.auto_sync).map(|r| r.path.clone()).collect();
    let out = sync_all(&paths, 4, s.auto_pull);
    let log = settings::data_dir().join("autosync.log");
    if std::fs::metadata(&log).map(|m| m.len() > 64 * 1024).unwrap_or(false) {
        let _ = std::fs::remove_file(&log);
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let mut text = format!("{}  自動同期（{} 件）\n", format_datetime(now), paths.len());
    for o in &out {
        text += &format!("  {}\n", o.line);
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log) {
        let _ = f.write_all(text.as_bytes());
    }
    let updated = out.iter().filter(|o| o.updated).count();
    let failed = out.iter().filter(|o| o.failed).count();
    if s.notify && (updated > 0 || failed > 0) {
        let mut msg = String::new();
        if updated > 0 {
            msg += &format!("{updated} 件のリポジトリを最新にしました。\n");
        }
        if failed > 0 {
            msg += &format!("{failed} 件でうまくいきませんでした。\n");
        }
        for o in out.iter().filter(|o| o.updated || o.failed).take(2) {
            msg += &format!("{}\n", o.line);
        }
        toast::show("KGit  自動同期", &msg);
    }
}

fn main() {
    if std::env::args().any(|a| a == "--auto") {
        run_auto();
        return;
    }
    gpui_platform::application().with_assets(assets::Assets).run(|cx: &mut App| {
        input::bind_keys(cx);
        editor::bind_keys(cx);
        cx.bind_keys([
            KeyBinding::new("ctrl-enter", DoCommit, Some("Root")),
            KeyBinding::new("f5", Refresh, Some("Root")),
            KeyBinding::new("ctrl-o", OpenFolder, Some("Root")),
            KeyBinding::new("ctrl-f", FocusFilter, Some("Root")),
            KeyBinding::new("ctrl-,", OpenSettings, Some("Root")),
            KeyBinding::new("escape", CloseDialog, Some("Root")),
            KeyBinding::new("enter", Submit, Some("Root")),
        ]);
        let st = settings::load();
        let bounds = Bounds::centered(None, size(px(st.win.2.clamp(900, 3000) as f32), px(st.win.3.clamp(600, 2000) as f32)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions { title: Some("K-Git".into()), ..Default::default() }),
                window_background: if st.mica { gpui::WindowBackgroundAppearance::MicaBackdrop } else { gpui::WindowBackgroundAppearance::Opaque },
                ..Default::default()
            },
            |window, cx| {
                let v = cx.new(KGit::new);
                let h = v.read(cx).msg.read(cx).focus_handle.clone();
                window.focus(&h, cx);
                // 差分の画面で書きかけのものは、閉じる前に保存する（保存できなければ閉じない）
                let w = v.downgrade();
                window.on_window_should_close(cx, move |_, cx| w.update(cx, |v, cx| v.flush_inline(cx)).unwrap_or(true));
                v
            },
        )
        .detach();
        cx.activate(true);
    });
}
