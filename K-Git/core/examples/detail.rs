fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = kgit_core::parse::load_commit_detail(std::path::Path::new(&a[1]), &a[2]);
    match d {
        Some(d) => println!("parent={} files={:?}", d.parent, d.files.iter().map(|f| (f.st, f.path.clone())).collect::<Vec<_>>()),
        None => println!("None"),
    }
}
