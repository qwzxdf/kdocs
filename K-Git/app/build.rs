// exe にアイコンを埋め込む（エクスプローラー・タスクバー・ウィンドウの左上に出る）。
fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=../installer/kgit.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../installer/kgit.ico");
        res.set("ProductName", "K-Git");
        res.set("FileDescription", "K-Git");
        res.compile().expect("アイコンを埋め込めません（Windows SDK の rc.exe が必要です）");
    }
}
