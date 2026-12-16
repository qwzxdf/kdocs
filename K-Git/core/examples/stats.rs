fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = std::time::Instant::now();
    let r = kgit_core::parse::load_commit_stats(std::path::Path::new(&a[1]), 0, 400);
    println!("{} 件 {:?}", r.len(), t.elapsed());
}
