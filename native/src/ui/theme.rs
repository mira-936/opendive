//! How the windows look: opendive's own look, the same on every system. Quiet greys with one blue,
//! hairline edges, and cards that sit a little above the window. Light and dark follow the system.
//!
//! One thing is left to the system: a contrast theme. When one is on, its colours take the place of
//! all of these, with solid fills and full edges.

use gpui_kit::{BoxShadow, Hsla, Window, WindowAppearance, point, px};
use opendive_window::look::{self, Palette};

/// The only font: the system's own.
pub const FONT: &str = ".SystemUIFont";

/// Whose conventions the keys and the order of buttons follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Mac,
    Windows,
}

pub const PLATFORM: Platform = if cfg!(target_os = "macos") {
    Platform::Mac
} else {
    Platform::Windows
};

/// Sizes, in points.
#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    /// A button, a pop-up button, the mode switch.
    pub control: f32,
    /// A text field.
    pub field: f32,
    pub radius: f32,
    /// A card: the box to write in, a box of settings, the picture of the screen.
    pub group_radius: f32,
    /// Space either side of a control's words.
    pub pad: f32,
    /// Body text, and the words on controls.
    pub body: f32,
    /// Notes under things.
    pub small: f32,
    /// A page's title.
    pub title: f32,
    /// The ring around what has the keyboard is this wide.
    pub ring: f32,
}

impl Metrics {
    pub const fn new() -> Self {
        Self {
            control: 32.,
            field: 34.,
            radius: 8.,
            group_radius: 14.,
            pad: 12.,
            body: 13.,
            small: 12.,
            title: 15.,
            ring: 2.,
        }
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Colors {
    /// Behind everything.
    pub window: Hsla,
    pub label: Hsla,
    pub secondary: Hsla,
    pub tertiary: Hsla,
    pub separator: Hsla,
    /// A plain button, a pop-up button.
    pub control: Hsla,
    pub control_hover: Hsla,
    pub control_pressed: Hsla,
    /// The edge of a control.
    pub control_edge: Hsla,
    /// A quiet fill: the track of the mode switch, a bar not yet filled.
    pub muted: Hsla,
    /// A card.
    pub group: Hsla,
    pub group_edge: Hsla,
    /// Behind text that is written in.
    pub field: Hsla,
    pub field_edge: Hsla,
    /// The one main button in view: ink, the colour of the text, with the window's colour on it.
    pub ink: Hsla,
    pub ink_hover: Hsla,
    pub on_ink: Hsla,
    /// The one blue: what is being worked on, what is chosen, how far a download is.
    pub accent: Hsla,
    /// The ring around what has the keyboard.
    pub focus: Hsla,
    pub link: Hsla,
    pub danger: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub dark: bool,
    /// A contrast theme is on: solid fills, full edges, no shadows.
    pub contrast: bool,
}

/// Everything a control needs to draw itself.
#[derive(Debug, Clone, Copy)]
pub struct Style {
    pub c: Colors,
    pub m: Metrics,
    pub platform: Platform,
    /// Buttons take the keyboard by Tab too.
    pub keyboard: bool,
    pub reduce_motion: bool,
}

impl Style {
    /// Reads the system's settings as they are now, for this window.
    pub fn read(window: &Window) -> Self {
        let dark = matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark);
        let c = match look::palette(window) {
            Some(palette) if palette.forced => forced(&palette, dark),
            _ => own(dark),
        };
        Self {
            c,
            m: Metrics::new(),
            platform: PLATFORM,
            // macOS gives buttons the keyboard only when Keyboard Navigation is on. Windows always does.
            keyboard: PLATFORM == Platform::Windows || look::full_keyboard_access(),
            reduce_motion: look::reduce_motion(),
        }
    }

    /// Gives the component kit the same look, for what it draws itself: the text fields' words,
    /// caret and selection, the title bar and the window's buttons in it.
    pub fn apply_to_kit(&self, window: &mut Window, cx: &mut gpui_kit::App) {
        use gpui_kit::component::Theme;
        Theme::sync_system_appearance(Some(window), cx);
        let c = self.c;
        let theme = Theme::global_mut(cx);
        theme.foreground = c.label;
        theme.muted_foreground = c.tertiary;
        theme.caret = c.label;
        theme.selection = c.accent.opacity(0.35);
        theme.background = c.window;
        theme.tokens.background = c.window.into();
        theme.title_bar = c.window;
        theme.title_bar_border = Hsla::transparent_black();
        theme.secondary_foreground = c.label;
        theme.secondary_hover = c.control_hover;
        theme.secondary_active = c.control_pressed;
        window.refresh();
    }

    /// The shadow under a card, which lifts it off the window. Dark windows and contrast themes have
    /// none: an edge does it there.
    pub fn lift(&self) -> Vec<BoxShadow> {
        if self.c.dark || self.c.contrast {
            return Vec::new();
        }
        let black = Hsla::black();
        vec![
            BoxShadow::new(px(0.), px(1.), black.opacity(0.05)).blur_radius(px(2.)),
            BoxShadow {
                color: black.opacity(0.10),
                offset: point(px(0.), px(10.)),
                blur_radius: px(24.),
                spread_radius: px(-10.),
                inset: false,
            },
        ]
    }
}

fn hsla([r, g, b, a]: look::Rgba) -> Hsla {
    gpui_kit::Rgba { r, g, b, a }.into()
}

fn rgb(hex: u32) -> Hsla {
    gpui_kit::rgb(hex).into()
}

/// opendive's own colours.
fn own(dark: bool) -> Colors {
    if dark {
        let white = Hsla::white();
        Colors {
            window: rgb(0x08080a),
            label: rgb(0xf5f5f7),
            secondary: rgb(0xa0a0a8),
            tertiary: rgb(0x74747c),
            separator: white.opacity(0.08),
            control: rgb(0x1c1c20),
            control_hover: rgb(0x26262b),
            control_pressed: rgb(0x2e2e34),
            control_edge: white.opacity(0.10),
            muted: rgb(0x0d0d0f),
            group: rgb(0x141417),
            group_edge: white.opacity(0.10),
            field: rgb(0x0d0d0f),
            field_edge: white.opacity(0.12),
            ink: rgb(0xf5f5f7),
            ink_hover: white,
            on_ink: rgb(0x18181b),
            accent: rgb(0x4d76f5),
            focus: rgb(0x84a8ff),
            link: rgb(0x84a8ff),
            danger: rgb(0xff6166),
            success: rgb(0x45d483),
            warning: rgb(0xf7b955),
            dark,
            contrast: false,
        }
    } else {
        let black = Hsla::black();
        Colors {
            window: rgb(0xf1f1f3),
            label: rgb(0x18181b),
            secondary: rgb(0x5f5f67),
            tertiary: rgb(0x8e8e93),
            separator: black.opacity(0.08),
            control: rgb(0xffffff),
            control_hover: rgb(0xf4f4f6),
            control_pressed: rgb(0xeaeaed),
            control_edge: black.opacity(0.12),
            muted: rgb(0xf1f1f3),
            group: rgb(0xffffff),
            group_edge: black.opacity(0.07),
            field: rgb(0xf7f7f8),
            field_edge: black.opacity(0.12),
            ink: rgb(0x18181b),
            ink_hover: rgb(0x2c2c31),
            on_ink: rgb(0xffffff),
            accent: rgb(0x2f5be6),
            focus: rgb(0x2f5be6),
            link: rgb(0x2f5be6),
            danger: rgb(0xd93d42),
            success: rgb(0x208a58),
            warning: rgb(0xa86400),
            dark,
            contrast: false,
        }
    }
}

/// A contrast theme's colours, and no others: solid fills and full edges.
fn forced(palette: &Palette, dark: bool) -> Colors {
    let window = hsla(palette.window);
    let text = hsla(palette.label);
    let accent = hsla(palette.accent);
    Colors {
        window,
        label: text,
        secondary: text,
        tertiary: hsla(palette.tertiary_label),
        separator: hsla(palette.separator),
        control: window,
        control_hover: window,
        control_pressed: window,
        control_edge: text,
        muted: window,
        group: window,
        group_edge: text,
        field: hsla(palette.text_background),
        field_edge: text,
        ink: accent,
        ink_hover: accent,
        on_ink: hsla(palette.on_accent),
        accent,
        focus: text,
        link: hsla(palette.link),
        danger: text,
        success: text,
        warning: text,
        dark,
        contrast: true,
    }
}
