//! The opendive desktop app drawn with GPUI.
//!
//! Nothing is decided here. `opendive-core` decides what a command does and `opendive-platform`
//! does it to the real computer. This crate shows it, in windows drawn without a webview.
//!
//! What the panel says and chooses is kept apart from the drawing, so tests read it with no window.

pub mod desktop;
pub mod preview;
pub mod spent;
pub mod steps;
