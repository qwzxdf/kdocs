//! K-Study のトレイ常駐版。タスクバー右下（通知領域）にアイコンを出して、裏で計測を続ける。
//! 画面は出さない。アイコンの色で状態を示す: 緑＝入力中、黄＝思考中、灰＝停止。

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
fn main() {
    use std::time::{Duration, Instant};

    use kstudy_core::{Config, State};
    use kstudy_store::Store;
    use kstudy_tracker::classify::Rules;
    use kstudy_tracker::engine::{Engine, Event, Snapshot};
    use kstudy_tracker::win;
    use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    /// 常駐のアイコン（32×32）: アプリのアイコンの右下に、状態の色の点を重ねる。
    /// 土台は `assets/make_icon.py` が作る生の RGBA（32×32×4 バイト）。
    fn icon(rgb: (u8, u8, u8)) -> Icon {
        const BASE: &[u8] = include_bytes!("../../../assets/tray32.rgba");
        let n = 32i32;
        let mut px = BASE.to_vec();
        // 右下の点: 中心 (24, 24)、半径 7.5。白い縁を 1.5 だけつけて、青い背景でも見えるようにする
        for y in 0..n {
            for x in 0..n {
                let (dx, dy) = (x as f32 - 24.0, y as f32 - 24.0);
                let d = (dx * dx + dy * dy).sqrt();
                let i = ((y * n + x) * 4) as usize;
                if d <= 6.0 {
                    px[i..i + 4].copy_from_slice(&[rgb.0, rgb.1, rgb.2, 255]);
                } else if d <= 7.5 {
                    px[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
                }
            }
        }
        Icon::from_rgba(px, n as u32, n as u32).expect("アイコン")
    }
    let color = |s: State| match s {
        State::Active => (60, 190, 100),
        State::Thinking => (235, 190, 60),
        State::Idle => (140, 140, 150),
    };
    let fmt = |ms: i64| format!("{}時間{:02}分", ms / 3_600_000, ms / 60_000 % 60);

    let Some(_guard) = win::single_instance("Local\\K-Study-Tray") else {
        return; // すでに動いている
    };

    let db = kstudy_tracker::default_db_path();
    let store = Store::open(&db).expect("データベースを開けません");
    // 計測のしきい値は固定（入力中 10 秒、思考中 180 秒、余白 60 秒、AI を見ているときは 2 倍）。
    let config = Config::default();
    let mut engine = Engine::new(Rules::default(), config, store);
    win::start_keyboard_hook();
    // ログインしていれば、裏で同期と状態の送信を続ける。
    let shared = kstudy_tracker::cloud::new_shared();
    kstudy_tracker::cloud::spawn(db.clone(), shared.clone());

    // 初めて起動したときは、Windows 起動時の自動起動に登録する（開発中のビルドは登録しない）。
    {
        let s = engine.store();
        // 開発中のビルドは、登録も「初期化済み」の記録もしない（あとで入れた本番のビルドが、登録できなくなるため）。
        if s.setting("autostart_init").ok().flatten().is_none() && !kstudy_tracker::autostart::is_dev_build() {
            if let Ok(exe) = std::env::current_exe() {
                kstudy_tracker::autostart::enable(&exe);
            }
            let _ = s.set_setting("autostart_init", "1");
        }
    }

    let menu = Menu::new();
    let open_item = MenuItem::new("K-Study を開く", true, None);
    let autostart_item =
        CheckMenuItem::new("Windows 起動時に自動で始める", true, kstudy_tracker::autostart::is_enabled(), None);
    let today_item = MenuItem::new("今日: 0時間00分", false, None);
    let state_item = MenuItem::new("状態: 停止", false, None);
    let pause_item = MenuItem::new("一時停止", true, None);
    let quit_item = MenuItem::new("終了", true, None);
    menu.append_items(&[
        &open_item,
        &PredefinedMenuItem::separator(),
        &today_item,
        &state_item,
        &PredefinedMenuItem::separator(),
        &pause_item,
        &autostart_item,
        &PredefinedMenuItem::separator(),
        &quit_item,
    ])
    .unwrap();

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false) // 左クリックは画面を開く。メニューは右クリック
        .with_tooltip("K-Study")
        .with_icon(icon(color(State::Idle)))
        .build()
        .expect("トレイのアイコン");

    // 画面（kstudy-ui.exe）。トレイのアイコンを押すと開く。開いていれば、前に出す。
    let mut ui: Option<std::process::Child> = None;
    let open_ui = |ui: &mut Option<std::process::Child>| {
        if let Some(child) = ui.as_mut() {
            if matches!(child.try_wait(), Ok(None)) {
                if win::bring_to_front(child.id()) {
                    return;
                }
            }
        }
        if let Some(exe) = kstudy_tracker::autostart::tray_exe().map(|p| p.with_file_name("kstudy-ui.exe")) {
            *ui = std::process::Command::new(exe).spawn().ok();
        }
    };

    // `--open` を付けて起動すると、すぐ画面も開く（スタートメニューやインストール直後に使う）。
    if std::env::args().any(|a| a == "--open") {
        open_ui(&mut ui);
    }

    let mut paused = false;
    let mut last_state = State::Idle;
    let mut last_refresh = Instant::now() - Duration::from_secs(60);
    let mut last_live_write = Instant::now();
    let mut saved_today: i64 = 0;
    let mut dirty = true; // 保存が起きたら、今日の合計を読み直す

    'main: loop {
        win::pump_messages();
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                open_ui(&mut ui);
            }
        }
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == quit_item.id() {
                break 'main;
            }
            if ev.id == open_item.id() {
                open_ui(&mut ui);
            }
            if ev.id == autostart_item.id() {
                // チェックの表示は、押した時点で切り替わっている。その状態に合わせて登録・解除する。
                if autostart_item.is_checked() {
                    if let Ok(exe) = std::env::current_exe() {
                        kstudy_tracker::autostart::enable(&exe);
                    }
                } else {
                    kstudy_tracker::autostart::disable();
                }
            }
            if ev.id == pause_item.id() {
                paused = !paused;
                pause_item.set_text(if paused { "再開" } else { "一時停止" });
            }
        }

        let now = win::now_ms();
        let snap = Snapshot {
            now,
            foreground: win::foreground().map(|f| (f.process, f.title)),
            last_key: win::last_key_ms(),
            keys: win::key_count(),
            // 一時停止中は、ロック中と同じ扱い（数えない）。
            locked: paused || win::is_locked(),
        };
        for e in engine.step(&snap) {
            if matches!(e, Event::Saved(_)) {
                dirty = true;
            }
        }

        let (state, live) = engine.live(now);
        // 画面に「いま数えている」を見せるため、毎秒、状態と計測中の時間を書き出す。
        if last_live_write.elapsed() >= Duration::from_secs(1) {
            last_live_write = Instant::now();
            let name = match state {
                State::Active => "active",
                State::Thinking => "thinking",
                State::Idle => "idle",
            };
            kstudy_tracker::write_live(name, live as i64, engine.live_keys(), now as i64);
            // 友達に送る分も、同じ値に更新する
            if let Ok(mut g) = shared.lock() {
                g.live_ms = live as i64;
                g.live_keys = engine.live_keys();
            }
        }
        if state != last_state {
            last_state = state;
            if let Ok(mut g) = shared.lock() {
                let name = match state {
                    State::Active => "active",
                    State::Thinking => "thinking",
                    State::Idle => "idle",
                };
                {
                    g.state = name.to_string();
                    g.since = now as i64;
                }
            }
            let _ = tray.set_icon(Some(icon(color(state))));
            state_item.set_text(match state {
                State::Active => "状態: 入力中",
                State::Thinking => "状態: 思考中",
                State::Idle => "状態: 停止",
            });
        }

        // 今日の合計は、保存済みの分 + いまのセッション。表示は 5 秒に 1 回だけ更新する。
        if last_refresh.elapsed() >= Duration::from_secs(5) {
            last_refresh = Instant::now();
            if dirty {
                let tz = win::tz_offset_ms();
                let today_start = (now as i64 + tz).div_euclid(86_400_000) * 86_400_000 - tz;
                saved_today = engine
                    .store()
                    .daily_totals(today_start, today_start + 86_400_000, tz)
                    .map(|v| v.iter().map(|d| d.counted_ms).sum())
                    .unwrap_or(0);
                dirty = false;
            }
            let total = saved_today + live as i64;
            let text = format!("今日: {}", fmt(total));
            today_item.set_text(&text);
            let _ = tray.set_tooltip(Some(format!("K-Study  {text}")));
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    let _ = engine.shutdown(win::now_ms());
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows 専用です");
}
