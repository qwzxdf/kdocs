//! K-Study のトラッカー（コンソール版）。状態の変化とセッションの保存を、画面に出す。
//! `kstudy-tracker [秒数] [DBのパス]`。秒数を省くと止めるまで動く。

use std::time::Duration;

use kstudy_core::Config;
use kstudy_store::Store;
use kstudy_tracker::classify::Rules;
use kstudy_tracker::engine::{Engine, Event, Snapshot};

fn fmt(ms: u64) -> String {
    format!("{}:{:02}", ms / 60_000, ms / 1000 % 60)
}

fn show(events: &[Event]) {
    for e in events {
        match e {
            Event::Kind { kind, process, title } => println!("前面: {process} 「{title}」 → {kind:?}"),
            Event::State { state, live } => println!("状態: {state:?}（いまのセッション {}）", fmt(*live)),
            Event::Saved(s) => println!(
                "  → 保存: {} / {} / 数えた時間 {}",
                s.app,
                if s.project.is_empty() { "(プロジェクトなし)" } else { &s.project },
                fmt(s.counted_ms as u64)
            ),
        }
    }
}

#[cfg(windows)]
fn main() {
    use kstudy_tracker::win;

    let limit: Option<u64> = std::env::args().nth(1).and_then(|s| s.parse().ok());
    let db = std::env::args().nth(2).unwrap_or_else(|| kstudy_tracker::default_db_path());
    let store = Store::open(&db).expect("データベースを開けません");
    println!("保存先: {db}");
    let mut engine = Engine::new(Rules::default(), Config::default(), store);
    win::start_keyboard_hook();

    let started = win::now_ms();
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let now = win::now_ms();
        if limit.is_some_and(|l| now >= started + l * 1000) {
            break;
        }
        let snap = Snapshot {
            now,
            foreground: win::foreground().map(|f| (f.process, f.title)),
            last_key: win::last_key_ms(),
            keys: win::key_count(),
            locked: win::is_locked(),
        };
        show(&engine.step(&snap));
    }
    show(&engine.shutdown(win::now_ms()));
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows 専用です");
}
