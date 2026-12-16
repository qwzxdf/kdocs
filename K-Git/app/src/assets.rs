//! 画面のアイコン（SVG）を、実行ファイルへ埋め込む。
use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

pub struct Assets;

const ICONS: &[(&str, &[u8])] = &[
    ("icons/bell.svg", include_bytes!("../assets/icons/bell.svg")),
    ("icons/gear.svg", include_bytes!("../assets/icons/gear.svg")),
    ("icons/file.svg", include_bytes!("../assets/icons/file.svg")),
    ("icons/pencil.svg", include_bytes!("../assets/icons/pencil.svg")),
    ("icons/history.svg", include_bytes!("../assets/icons/history.svg")),
    ("icons/repo.svg", include_bytes!("../assets/icons/repo.svg")),
    ("icons/branch.svg", include_bytes!("../assets/icons/branch.svg")),
    ("icons/tag.svg", include_bytes!("../assets/icons/tag.svg")),
    ("icons/cloud.svg", include_bytes!("../assets/icons/cloud.svg")),
    ("icons/upload.svg", include_bytes!("../assets/icons/upload.svg")),
    ("icons/download.svg", include_bytes!("../assets/icons/download.svg")),
    ("icons/refresh.svg", include_bytes!("../assets/icons/refresh.svg")),
    ("icons/chevron.svg", include_bytes!("../assets/icons/chevron.svg")),
    ("icons/check.svg", include_bytes!("../assets/icons/check.svg")),
    ("icons/minus.svg", include_bytes!("../assets/icons/minus.svg")),
    ("icons/plus.svg", include_bytes!("../assets/icons/plus.svg")),
    ("icons/arrow.svg", include_bytes!("../assets/icons/arrow.svg")),
    ("icons/alert.svg", include_bytes!("../assets/icons/alert.svg")),
    ("icons/play.svg", include_bytes!("../assets/icons/play.svg")),
    ("icons/close.svg", include_bytes!("../assets/icons/close.svg")),
    ("icons/undo.svg", include_bytes!("../assets/icons/undo.svg")),
    ("icons/save.svg", include_bytes!("../assets/icons/save.svg")),
    ("icons/swap.svg", include_bytes!("../assets/icons/swap.svg")),
    ("icons/pilcrow.svg", include_bytes!("../assets/icons/pilcrow.svg")),
];

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(ICONS.iter().find(|(p, _)| *p == path).map(|(_, b)| Cow::Borrowed(*b)))
    }
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(ICONS.iter().filter(|(p, _)| p.starts_with(path)).map(|(p, _)| SharedString::from(*p)).collect())
    }
}
