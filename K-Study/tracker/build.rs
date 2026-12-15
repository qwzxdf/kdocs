// exe にアイコンとバージョン情報を埋め込む（エクスプローラー・タスクバー・ショートカットに出る）。
fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=../assets/kstudy.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/kstudy.ico");
        res.set("ProductName", "K-Study");
        res.set("FileDescription", "K-Study");
        res.compile().expect("アイコンを埋め込めません（Windows SDK の rc.exe が必要です）");
    }
}
