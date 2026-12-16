//! The pictures the windows draw, in the app itself: Lucide icons (see `icons/LICENSE-LUCIDE`), the
//! logo and the companion's pointer. Whatever else a component asks for comes from the kit.

use std::borrow::Cow;

use gpui_kit::{AssetSource, SharedString};

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        &[$((concat!("icons/", $name, ".svg"), include_bytes!(concat!("../../icons/", $name, ".svg")))),*]
    };
}

const ICONS: &[(&str, &[u8])] = icons![
    "app-window",
    "arrow-left",
    "arrow-up",
    "arrow-up-right",
    "check",
    "chevron-down",
    "chevron-right",
    "circle-question-mark",
    "circle-slash",
    "coins",
    "corner-down-right",
    "hand-grab",
    "keyboard",
    "loader-circle",
    "logo-pointer",
    "mic",
    "minus",
    "mouse",
    "mouse-pointer-2",
    "mouse-pointer-click",
    "pointer-edge",
    "pointer-fill",
    "rotate-ccw",
    "scan-eye",
    "settings",
    "square-filled",
    "timer",
    "x",
];

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        match ICONS.iter().find(|(name, _)| *name == path) {
            Some((_, bytes)) => Ok(Some(Cow::Borrowed(bytes))),
            None => gpui_kit::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        let mut names: Vec<SharedString> = ICONS
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| SharedString::new_static(name))
            .collect();
        names.extend(gpui_kit::assets::Assets.list(path)?);
        Ok(names)
    }
}

/// The path of one of the icons above, as `svg().path` takes it.
pub fn icon(name: &str) -> SharedString {
    format!("icons/{name}.svg").into()
}
