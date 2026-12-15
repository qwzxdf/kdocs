//! K-Study の常駐部分。前面のウィンドウとキー入力の時刻を見て、`kstudy-core` に渡す。

#[cfg(windows)]
pub mod autostart;
pub mod classify;
pub mod cloud;
pub mod engine;

#[cfg(windows)]
pub mod win;

/// 既定のデータベースの場所（`%LOCALAPPDATA%\K-Study\kstudy.db`）。フォルダーは、なければ作る。
pub fn default_db_path() -> String {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    let dir = std::path::Path::new(&base).join("K-Study");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("kstudy.db").to_string_lossy().into_owned()
}

/// 計測中の状態の置き場（`%LOCALAPPDATA%\K-Study\live.txt`）。常駐側が毎秒書き、画面が毎秒読む。
fn live_path() -> std::path::PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    std::path::Path::new(&base).join("K-Study").join("live.txt")
}

/// いま計測中のセッションの、表示用の状態。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Live {
    /// "active"（入力中）/ "thinking"（思考中）/ "idle"（止まっている）
    pub state: String,
    /// いまのセッションで、ここまでに数えた時間（ミリ秒。保存前の分）。
    pub counted_ms: i64,
    /// いまのセッションで、ここまでの打鍵数（保存前の分）。
    pub keys: i64,
}

/// 常駐側が呼ぶ。`state counted_ms keys 書いた時刻` の 1 行を書く。
pub fn write_live(state: &str, counted_ms: i64, keys: i64, now_ms: i64) {
    let _ = std::fs::write(live_path(), format!("{state} {counted_ms} {keys} {now_ms}"));
}

/// 画面が呼ぶ。書かれてから 4 秒以上たっていたら、常駐側が止まっているので `None`。
pub fn read_live(now_ms: i64) -> Option<Live> {
    parse_live(&std::fs::read_to_string(live_path()).ok()?, now_ms)
}

fn parse_live(text: &str, now_ms: i64) -> Option<Live> {
    let mut it = text.split_whitespace();
    let state = it.next()?.to_string();
    let counted_ms: i64 = it.next()?.parse().ok()?;
    let keys: i64 = it.next()?.parse().ok()?;
    let at: i64 = it.next()?.parse().ok()?;
    if now_ms - at > 4_000 || !["active", "thinking", "idle"].contains(&state.as_str()) {
        return None;
    }
    Some(Live { state, counted_ms, keys })
}

#[cfg(test)]
mod live_tests {
    use super::*;

    #[test]
    fn 新しい書き込みだけを読む() {
        assert_eq!(parse_live("active 5000 42 1000", 2000), Some(Live { state: "active".into(), counted_ms: 5000, keys: 42 }));
        assert_eq!(parse_live("active 5000 42 1000", 9000), None); // 4 秒より古い
        assert_eq!(parse_live("hacking 5000 42 1000", 1500), None);
        assert_eq!(parse_live("", 1500), None);
    }
}
