//! Windows の API。前面のウィンドウの取得と、キー入力の時刻の記録。
//! キーの種類や文字は見ない。取るのは「押された時刻」だけ。

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{CloseHandle, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::StationsAndDesktops::{CloseDesktop, DESKTOP_CONTROL_FLAGS, DESKTOP_SWITCHDESKTOP, OpenInputDesktop};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetMessageW, GetWindowTextW, GetWindowThreadProcessId,
    HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, SetWindowsHookExW, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYUP,
    WM_SYSKEYDOWN,
};
use windows::core::PWSTR;

/// 前面のウィンドウ。
#[derive(Debug, Clone)]
pub struct Foreground {
    /// プロセス名（例: `devenv.exe`）。
    pub process: String,
    /// ウィンドウのタイトル。
    pub title: String,
}

/// 前面のウィンドウを取る。取れないとき（権限が足りない、デスクトップなど）は `None`。
pub fn foreground() -> Option<Foreground> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut title_buf = [0u16; 512];
        let n = GetWindowTextW(hwnd, &mut title_buf);
        let title = String::from_utf16_lossy(&title_buf[..n.max(0) as usize]);

        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let process_handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut path_buf = [0u16; 1024];
        let mut len = path_buf.len() as u32;
        let result = QueryFullProcessImageNameW(
            process_handle,
            PROCESS_NAME_WIN32,
            PWSTR(path_buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(process_handle);
        result.ok()?;
        let path = String::from_utf16_lossy(&path_buf[..len as usize]);
        let process = path.rsplit('\\').next().unwrap_or("").to_string();
        Some(Foreground { process, title })
    }
}

/// 最後にキーが押された時刻（UNIX 時刻のミリ秒）。0 は「まだ押されていない」。
static LAST_KEY: AtomicU64 = AtomicU64::new(0);

/// 起動してから押されたキーの回数（打鍵数）。長押しの繰り返しと、修飾キーだけの押下は数えない。
static KEY_COUNT: AtomicU64 = AtomicU64::new(0);

/// いま押しっぱなしのキー（仮想キーコードごと）。キーを離すまでの 2 回目以降の押下（オートリピート）を、数えないため。
static KEY_DOWN: [std::sync::atomic::AtomicBool; 256] = [const { std::sync::atomic::AtomicBool::new(false) }; 256];

/// 起動してからの打鍵数。2 回の差が、その間の打鍵数。
pub fn key_count() -> u64 {
    KEY_COUNT.load(Ordering::Relaxed)
}

/// Shift・Ctrl・Alt・Win だけを押したときは、文字を打ったとは言えないので数えない。
fn is_modifier(vk: u32) -> bool {
    matches!(vk, 0x10 | 0x11 | 0x12 | 0xA0..=0xA5 | 0x5B | 0x5C)
}

/// いまの時刻（UNIX 時刻のミリ秒）。`kstudy-core` と保存に渡す時刻の基準。
/// スリープをまたいでも進む時計なので、眠っていた時間を、あとから見つけられる。
pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// 最後にキーが押された時刻。まだなければ `None`。
pub fn last_key_ms() -> Option<u64> {
    match LAST_KEY.load(Ordering::Relaxed) {
        0 => None,
        v => Some(v),
    }
}

/// 画面がロックされているか。ロック中は、入力用のデスクトップを開けない。
pub fn is_locked() -> bool {
    unsafe {
        match OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_SWITCHDESKTOP) {
            Ok(desktop) => {
                let _ = CloseDesktop(desktop);
                false
            }
            Err(_) => true,
        }
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // code が 0 未満のときは、何もせずに次へ渡す決まり。
    if code >= 0 {
        let message = wparam.0 as u32;
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        let vk = (info.vkCode & 0xFF) as usize;
        if message == WM_KEYDOWN || message == WM_SYSKEYDOWN {
            // 他のプログラムが送り込んだ入力（自動入力ツールなど）は、人が打ったものではないので数えない。
            if info.flags.0 & LLKHF_INJECTED.0 == 0 {
                LAST_KEY.store(now_ms(), Ordering::Relaxed);
                // 離すまでの 2 回目以降（オートリピート）と、修飾キーだけの押下は、打鍵数に入れない
                if !KEY_DOWN[vk].swap(true, Ordering::Relaxed) && !is_modifier(info.vkCode) {
                    KEY_COUNT.fetch_add(1, Ordering::Relaxed);
                }
            }
        } else if message == WM_KEYUP || message == WM_SYSKEYUP {
            KEY_DOWN[vk].store(false, Ordering::Relaxed);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// キーボードのフックを、専用のスレッドで始める。フックの関数は軽く保つ（時刻を 1 つ書くだけ）。
pub fn start_keyboard_hook() {
    std::thread::spawn(|| unsafe {
        let module = GetModuleHandleW(None).expect("GetModuleHandleW");
        let hook: HHOOK = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), Some(module.into()), 0)
            .expect("SetWindowsHookExW");
        let _ = hook;
        // フックを生かし続けるには、このスレッドでメッセージを回し続ける必要がある。
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {}
    });
}

/// 現地時間と UTC のずれ（ミリ秒。日本なら +9 時間）。夏時間も含める。
pub fn tz_offset_ms() -> i64 {
    use windows::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
    unsafe {
        let mut tz = TIME_ZONE_INFORMATION::default();
        let id = GetTimeZoneInformation(&mut tz);
        // Bias は「UTC = 現地 + Bias」（分）。夏時間のときは DaylightBias を足す。
        let extra = if id == 2 { tz.DaylightBias } else { tz.StandardBias };
        -((tz.Bias + extra) as i64) * 60_000
    }
}

/// 同じアプリを 2 つ起動させない。すでに動いていたら `false`。
/// 返した `HANDLE` は、アプリが終わるまで持ち続ける（捨てると、また起動できてしまう）。
pub fn single_instance(name: &str) -> Option<windows::Win32::Foundation::HANDLE> {
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::core::HSTRING;
    unsafe {
        let handle = CreateMutexW(None, false, &HSTRING::from(name)).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return None;
        }
        Some(handle)
    }
}

/// たまっているウィンドウのメッセージを処理する。トレイのアイコンがクリックを受けるのに必要。
pub fn pump_messages() {
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, PM_REMOVE, PeekMessageW, TranslateMessage};
    unsafe {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// 指定したプロセスの窓を、前に出す（最小化されていたら戻す）。窓が見つかれば `true`。
pub fn bring_to_front(pid: u32) -> bool {
    use windows::Win32::Foundation::HWND;
    use windows::core::BOOL;
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, IsWindowVisible, SW_RESTORE, SetForegroundWindow, ShowWindow};

    struct Search {
        pid: u32,
        found: Option<HWND>,
    }
    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let search = unsafe { &mut *(lparam.0 as *mut Search) };
        let mut window_pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut window_pid)) };
        if window_pid == search.pid && unsafe { IsWindowVisible(hwnd) }.as_bool() {
            search.found = Some(hwnd);
            return BOOL(0); // 見つかったので、探すのをやめる
        }
        BOOL(1)
    }
    let mut search = Search { pid, found: None };
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut search as *mut Search as isize));
        match search.found {
            Some(hwnd) => {
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
                true
            }
            None => false,
        }
    }
}
