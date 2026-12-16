//! The colours of the panel and the overlay: the system's own greys for windows and controls, light
//! or dark as the system is, with the one blue of `app/src/styles/tokens.css`.

use gpui_kit::{Hsla, WindowAppearance, rgb, rgba};

/// The only font: the system's own.
pub const FONT: &str = ".SystemUIFont";

#[derive(Debug, Clone, Copy)]
pub struct Colors {
    /// The window.
    pub ground: Hsla,
    /// What sits on it, such as the picture of the screen.
    pub sheet: Hsla,
    /// Cards: the command box, the settings.
    pub surface: Hsla,
    /// A quiet panel: fields, the plate of a choice.
    pub muted: Hsla,
    pub foreground: Hsla,
    pub muted_foreground: Hsla,
    pub ink_quiet: Hsla,
    pub border: Hsla,
    /// The one main button in view.
    pub ink: Hsla,
    pub ink_hover: Hsla,
    pub ink_foreground: Hsla,
    /// For filled backgrounds, with white on it.
    pub primary: Hsla,
    pub primary_soft: Hsla,
    /// For blue words.
    pub primary_text: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    pub danger_soft: Hsla,
    pub dark: bool,
}

impl Colors {
    pub fn of(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
        }
    }

    fn light() -> Self {
        Self {
            ground: rgb(0xececec).into(),
            sheet: rgb(0xf5f5f5).into(),
            surface: rgb(0xffffff).into(),
            muted: rgb(0xe4e4e6).into(),
            foreground: rgb(0x18181b).into(),
            muted_foreground: rgb(0x6e6e76).into(),
            ink_quiet: rgb(0x8e8e93).into(),
            border: rgba(0x0000001a).into(),
            ink: rgb(0x18181b).into(),
            ink_hover: rgb(0x27272a).into(),
            ink_foreground: rgb(0xffffff).into(),
            primary: rgb(0x2f5be6).into(),
            primary_soft: rgb(0xeef2fe).into(),
            primary_text: rgb(0x2f5be6).into(),
            success: rgb(0x208a58).into(),
            warning: rgb(0xb26a00).into(),
            danger: rgb(0xd93d42).into(),
            danger_soft: rgb(0xfdecec).into(),
            dark: false,
        }
    }

    fn dark() -> Self {
        Self {
            ground: rgb(0x1e1e1e).into(),
            sheet: rgb(0x262626).into(),
            surface: rgb(0x2a2a2a).into(),
            muted: rgb(0x353537).into(),
            foreground: rgb(0xf5f5f7).into(),
            muted_foreground: rgb(0x909096).into(),
            ink_quiet: rgb(0x7c7c82).into(),
            border: rgba(0xffffff1f).into(),
            ink: rgb(0xf5f5f7).into(),
            ink_hover: rgb(0xffffff).into(),
            ink_foreground: rgb(0x18181b).into(),
            primary: rgb(0x3b66f0).into(),
            primary_soft: rgb(0x22304f).into(),
            primary_text: rgb(0x84a8ff).into(),
            success: rgb(0x45d483).into(),
            warning: rgb(0xf7b955).into(),
            danger: rgb(0xff6166).into(),
            danger_soft: rgb(0x3a1e1f).into(),
            dark: true,
        }
    }
}
