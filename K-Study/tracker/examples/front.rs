//! `cargo run -p kstudy-tracker --example front -- <PID>`: そのプロセスの窓を前に出す（動作確認用）。
fn main() {
    #[cfg(windows)]
    {
        let pid: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).expect("PID を渡してください");
        println!("{}", kstudy_tracker::win::bring_to_front(pid));
    }
}
