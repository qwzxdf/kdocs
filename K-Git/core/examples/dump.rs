fn main() {
    let p = std::env::args().nth(1).unwrap_or(".".into());
    let t = std::time::Instant::now();
    match kgit_core::parse::load_repo(std::path::Path::new(&p), 200, true) {
        Ok(d) => println!("{} 件のコミット / ブランチ {} / 変更 {} / レーン {} / {:?}",
            d.commits.len(), d.branches.len(), d.status.files.len(), d.max_lanes, t.elapsed()),
        Err(e) => println!("エラー: {e}"),
    }
}
