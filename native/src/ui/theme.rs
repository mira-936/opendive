//! How the windows look, as the system they run on wants: its colours, read from it where it gives
//! them, and the sizes and behaviour of its own controls.
//!
//! On macOS every colour comes from the system's named colours, so the accent the person chose, light
//! and dark, and Increase Contrast are all followed. The fills of controls, which AppKit has no named
//! colour for, are the label colour thinned as AppKit's own push buttons are (measured on macOS 26).
//! On Windows the colours are those of Fluent 2, with the accent from Settings and a contrast theme's
//! colours in its place when one is on.

use gpui_kit::{Hsla, Rgba, Window, WindowAppearance};
use opendive_window::look::{self, Palette};

/// The only font: the system's own.
pub const FONT: &str = ".SystemUIFont";

/// Whose conventions the controls follow.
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

/// Sizes, in points, of the system's own controls and text.
#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    /// A push button, a pop-up button, a segmented control.
    pub control: f32,
    /// A text field.
    pub field: f32,
    pub radius: f32,
    /// A box of settings, the picture of the screen.
    pub group_radius: f32,
    /// Space either side of a control's words.
    pub pad: f32,
    /// Body text, and the words on controls.
    pub body: f32,
    /// Notes under things.
    pub small: f32,
    /// A page's title.
    pub title: f32,
    /// The pointer over a control changes it. macOS controls answer a press only.
    pub hover: bool,
    /// Pressing a control again with the keyboard is announced by a ring this wide around it.
    pub ring: f32,
}

impl Metrics {
    pub const fn of(platform: Platform) -> Self {
        match platform {
            // AppKit's large size: 28 points tall (macOS 26), with text a point over the regular 13, as
            // a panel read at a glance wants.
            Platform::Mac => Self {
                control: 28.,
                field: 28.,
                radius: 7.,
                group_radius: 10.,
                pad: 13.,
                body: 14.,
                small: 12.,
                title: 17.,
                hover: false,
                ring: 3.,
            },
            // WinUI: 32 tall, 4 round, Body 14 and Caption 12, Subtitle 20.
            Platform::Windows => Self {
                control: 32.,
                field: 32.,
                radius: 4.,
                group_radius: 8.,
                pad: 12.,
                body: 14.,
                small: 12.,
                title: 20.,
                hover: true,
                ring: 2.,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Colors {
    /// Behind everything; `None` where the system draws the window's background itself.
    pub window: Option<Hsla>,
    pub label: Hsla,
    pub secondary: Hsla,
    pub tertiary: Hsla,
    pub separator: Hsla,
    /// A push button, a pop-up button, the track of a segmented control.
    pub control: Hsla,
    pub control_hover: Hsla,
    pub control_pressed: Hsla,
    /// The edge of a control, where it has one.
    pub control_edge: Hsla,
    /// A box of settings.
    pub group: Hsla,
    pub group_edge: Hsla,
    /// Behind text that is written in.
    pub field: Hsla,
    pub field_edge: Hsla,
    /// The one main button, and what is chosen.
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub accent_pressed: Hsla,
    pub on_accent: Hsla,
    /// The ring around what has the keyboard.
    pub focus: Hsla,
    /// Inside the ring on Windows, which draws two.
    pub focus_inner: Hsla,
    pub link: Hsla,
    pub danger: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub dark: bool,
    /// Controls get edges, as the system's do when contrast is raised.
    pub contrast: bool,
}

/// Everything a control needs to draw itself as the system's would.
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
        let contrast = look::increase_contrast();
        let palette = look::palette(window);
        let c = match (PLATFORM, palette) {
            (_, Some(palette)) if palette.forced => forced(&palette, dark),
            (Platform::Mac, Some(palette)) => mac(&palette, dark, contrast),
            _ => fluent(dark, look::accent_fill(dark).map(hsla)),
        };
        Self {
            c,
            m: Metrics::of(PLATFORM),
            platform: PLATFORM,
            keyboard: look::full_keyboard_access(),
            reduce_motion: look::reduce_motion(),
        }
    }
}

impl Style {
    /// Gives the component kit the same look, for what it draws itself: the text fields' words,
    /// caret and selection, and the window's background, which is left to the system where it draws it.
    pub fn apply_to_kit(&self, window: &mut Window, cx: &mut gpui_kit::App) {
        use gpui_kit::component::Theme;
        Theme::sync_system_appearance(Some(window), cx);
        let c = self.c;
        let theme = Theme::global_mut(cx);
        theme.foreground = c.label;
        theme.muted_foreground = c.secondary;
        theme.caret = c.accent;
        theme.selection = c.accent.opacity(0.35);
        theme.tokens.background = c.window.unwrap_or_else(Hsla::transparent_black).into();
        window.refresh();
    }
}

fn hsla([r, g, b, a]: look::Rgba) -> Hsla {
    Rgba { r, g, b, a }.into()
}

/// `color` at this opacity.
fn thin(color: Hsla, alpha: f32) -> Hsla {
    color.opacity(alpha)
}

/// `color` darker by `amount`, from 0 to 1, as a pressed fill.
fn darker(color: Hsla, amount: f32) -> Hsla {
    Hsla {
        l: color.l * (1. - amount),
        ..color
    }
}

/// White or black as the text is: the ink controls are tinted with.
fn ink(dark: bool) -> Hsla {
    if dark { Hsla::white() } else { Hsla::black() }
}

fn mac(palette: &Palette, dark: bool, contrast: bool) -> Colors {
    let ink = ink(dark);
    let accent = hsla(palette.accent);
    let edge = if contrast { thin(ink, 0.5) } else { Hsla::transparent_black() };
    Colors {
        window: None,
        label: hsla(palette.label),
        secondary: hsla(palette.secondary_label),
        tertiary: hsla(palette.tertiary_label),
        separator: hsla(palette.separator),
        // As AppKit's push buttons are drawn on a window: 10% white in dark, 6% black in light.
        control: thin(ink, if dark { 0.10 } else { 0.06 }),
        control_hover: thin(ink, if dark { 0.10 } else { 0.06 }),
        control_pressed: thin(ink, if dark { 0.18 } else { 0.12 }),
        control_edge: edge,
        group: thin(ink, if dark { 0.04 } else { 0.025 }),
        group_edge: edge,
        field: hsla(palette.text_background),
        field_edge: if contrast {
            thin(ink, 0.5)
        } else {
            thin(ink, if dark { 0.10 } else { 0.07 })
        },
        accent,
        accent_hover: accent,
        accent_pressed: darker(accent, 0.15),
        on_accent: hsla(palette.on_accent),
        focus: hsla(palette.focus),
        focus_inner: Hsla::transparent_black(),
        link: hsla(palette.link),
        danger: hsla(palette.red),
        success: hsla(palette.green),
        warning: hsla(palette.orange),
        dark,
        contrast,
    }
}

/// Fluent 2's colours, from WinUI's theme resources.
fn fluent(dark: bool, accent: Option<Hsla>) -> Colors {
    let rgba = |hex: u32| -> Hsla { gpui_kit::rgba(hex).into() };
    let accent = accent.unwrap_or_else(|| if dark { rgba(0x60cdffff) } else { rgba(0x005fb8ff) });
    if dark {
        Colors {
            window: Some(rgba(0x202020ff)),
            label: rgba(0xffffffff),
            secondary: rgba(0xffffffc5),
            tertiary: rgba(0xffffff87),
            separator: rgba(0xffffff15),
            control: rgba(0xffffff0f),
            control_hover: rgba(0xffffff15),
            control_pressed: rgba(0xffffff08),
            control_edge: rgba(0xffffff12),
            group: rgba(0xffffff0d),
            group_edge: rgba(0x00000019),
            field: rgba(0xffffff0f),
            field_edge: rgba(0xffffff12),
            accent,
            accent_hover: thin(accent, 0.9),
            accent_pressed: thin(accent, 0.8),
            on_accent: rgba(0x000000ff),
            focus: rgba(0xffffffff),
            focus_inner: rgba(0x000000b3),
            link: accent,
            danger: rgba(0xff99a4ff),
            success: rgba(0x6ccb5fff),
            warning: rgba(0xfce100ff),
            dark,
            contrast: false,
        }
    } else {
        Colors {
            window: Some(rgba(0xf3f3f3ff)),
            label: rgba(0x000000e4),
            secondary: rgba(0x0000009e),
            tertiary: rgba(0x00000072),
            separator: rgba(0x00000014),
            control: rgba(0xffffffb3),
            control_hover: rgba(0xf9f9f980),
            control_pressed: rgba(0xf9f9f94d),
            control_edge: rgba(0x0000001a),
            group: rgba(0xffffffb3),
            group_edge: rgba(0x0000000f),
            field: rgba(0xffffffb3),
            field_edge: rgba(0x0000001a),
            accent,
            accent_hover: thin(accent, 0.9),
            accent_pressed: thin(accent, 0.8),
            on_accent: rgba(0xffffffff),
            focus: rgba(0x000000e4),
            focus_inner: rgba(0xffffffff),
            link: accent,
            danger: rgba(0xc42b1cff),
            success: rgba(0x0f7b0fff),
            warning: rgba(0x9d5d00ff),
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
        window: Some(window),
        label: text,
        secondary: text,
        tertiary: hsla(palette.tertiary_label),
        separator: hsla(palette.separator),
        control: window,
        control_hover: window,
        control_pressed: window,
        control_edge: text,
        group: window,
        group_edge: text,
        field: hsla(palette.text_background),
        field_edge: text,
        accent,
        accent_hover: accent,
        accent_pressed: accent,
        on_accent: hsla(palette.on_accent),
        focus: text,
        focus_inner: window,
        link: hsla(palette.link),
        danger: text,
        success: text,
        warning: text,
        dark,
        contrast: true,
    }
}
