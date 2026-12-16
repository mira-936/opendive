//! The pictures the windows draw, in the app itself. There is one: the companion's pointer, drawn
//! twice, its white edge and its dark middle. Everything else is words. Whatever a component asks
//! for comes from the kit.

use std::borrow::Cow;

use gpui_kit::{AssetSource, SharedString};

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        &[$((concat!("icons/", $name, ".svg"), include_bytes!(concat!("../../icons/", $name, ".svg")))),*]
    };
}

const ICONS: &[(&str, &[u8])] = icons!["pointer-edge", "pointer-fill"];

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
