//! The few marks the system's own controls carry, taken from the system: SF Symbols on macOS, drawn
//! by AppKit, and the Segoe Fluent Icons font on Windows. None is shipped with the app.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Hsla, Image, ImageFormat, Window, div, img, px};
use opendive_window::look;

use crate::ui::theme::{PLATFORM, Platform};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Symbol {
    /// Back to the page this one was opened from.
    Back,
    /// On to a page of its own.
    Forward,
    /// A pop-up button's mark.
    PopUp,
    /// Run what is written.
    Run,
    /// Say something to a goal while it runs.
    Say,
    /// The microphone, off.
    Microphone,
    /// The microphone, on.
    MicrophoneOn,
}

impl Symbol {
    /// The name in SF Symbols.
    fn mac(self) -> &'static str {
        match self {
            Self::Back => "chevron.backward",
            Self::Forward => "chevron.forward",
            Self::PopUp => "chevron.up.chevron.down",
            Self::Run => "play.fill",
            Self::Say => "arrow.up",
            Self::Microphone => "mic",
            Self::MicrophoneOn => "mic.fill",
        }
    }

    /// The glyph in Segoe Fluent Icons.
    fn windows(self) -> char {
        match self {
            Self::Back => '\u{E72B}',
            Self::Forward => '\u{E76C}',
            Self::PopUp => '\u{E70D}',
            Self::Run => '\u{E768}',
            Self::Say => '\u{E724}',
            Self::Microphone | Self::MicrophoneOn => '\u{E720}',
        }
    }

    /// Words that stand in where neither is.
    fn plain(self) -> &'static str {
        match self {
            Self::Back => "‹",
            Self::Forward => "›",
            Self::PopUp => "⌄",
            Self::Run => "▶",
            Self::Say => "↑",
            Self::Microphone | Self::MicrophoneOn => "",
        }
    }
}

/// A symbol as asked for: its size, colour, screen scale and weight.
type Asked = (Symbol, u32, [u8; 4], u32, u32);

/// A symbol as drawn: the picture and its size in points, or nothing where the system had none.
type Drawn = Option<(Arc<Image>, f32, f32)>;

/// Drawn symbols, kept: AppKit draws each once for each size, colour and screen scale.
#[derive(Default)]
pub struct Symbols {
    drawn: RefCell<HashMap<Asked, Drawn>>,
}

impl Symbols {
    /// `symbol` at the size of `text` points, in `color`. `weight` is as `NSFontWeight` is.
    pub fn draw(&self, symbol: Symbol, text: f32, weight: f32, color: Hsla, window: &Window) -> AnyElement {
        match PLATFORM {
            Platform::Mac => {
                let scale = window.scale_factor();
                let rgba = color.to_rgb();
                let byte = |part: f32| (part.clamp(0., 1.) * 255.).round() as u8;
                let key = (
                    symbol,
                    text.to_bits(),
                    [byte(rgba.r), byte(rgba.g), byte(rgba.b), byte(rgba.a)],
                    scale.to_bits(),
                    weight.to_bits(),
                );
                let drawn = self
                    .drawn
                    .borrow_mut()
                    .entry(key)
                    .or_insert_with(|| {
                        look::symbol(symbol.mac(), text, weight, [rgba.r, rgba.g, rgba.b, rgba.a], scale)
                            .map(|drawn| (Arc::new(Image::from_bytes(ImageFormat::Png, drawn.png)), drawn.width, drawn.height))
                    })
                    .clone();
                match drawn {
                    Some((image, width, height)) => img(image).w(px(width)).h(px(height)).flex_shrink_0().into_any_element(),
                    None => plain(symbol, text, color),
                }
            }
            Platform::Windows => div()
                .flex_shrink_0()
                .font_family("Segoe Fluent Icons")
                .text_size(px(text))
                .text_color(color)
                .child(symbol.windows().to_string())
                .into_any_element(),
        }
    }
}

fn plain(symbol: Symbol, text: f32, color: Hsla) -> AnyElement {
    div()
        .flex_shrink_0()
        .text_size(px(text))
        .text_color(color)
        .child(symbol.plain())
        .into_any_element()
}
