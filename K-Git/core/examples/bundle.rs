use std::path::Path;
use std::time::Instant;
fn main() {
    let repo = std::env::args().nth(1).unwrap();
    let out = std::process::Command::new("git").current_dir(&repo).args(["rev-list", "--max-count=6", "HEAD"]).output().unwrap();
    let mut hs: Vec<String> = String::from_utf8_lossy(&out.stdout).lines().map(String::from).collect();
    let root = std::process::Command::new("git").current_dir(&repo).args(["rev-list", "--max-parents=0", "HEAD"]).output().unwrap();
    hs.extend(String::from_utf8_lossy(&root.stdout).lines().take(1).map(String::from));
    for h in hs {
        let t = Instant::now();
        let r = kgit_core::parse::load_commit_bundle(Path::new(&repo), &h, false);
        match r {
            Some((d, l)) => println!("{} files={} first_diff_lines={} parent={} {:?}", &h[..8], d.files.len(), l.len(), d.parent.len(), t.elapsed()),
            None => println!("{} FAILED", &h[..8]),
        }
    }
}
