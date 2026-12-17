//! Where the panel goes when the shortcut or the tray icon is pressed. A hidden panel keeps its
//! place, and everything in it goes on.
//!
//! None of this starts, stops or pauses a goal. While one is worked on the panel comes to the front
//! without taking the keyboard: what the goal types must go where it was going.

use std::time::Duration;

/// Pressing the tray icon takes the keyboard from the panel first, and on Windows the icon may be
/// behind an arrow that is pressed before it. A panel that had the keyboard this short a time ago
/// still counts as the window in front.
pub const JUST_LEFT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    Hide,
    /// To the front, with the keyboard.
    Focus,
    /// To the front, without it.
    Raise,
}

/// What a press does to a panel that is `focused`, or was `raised` without the keyboard and not
/// hidden since, while a goal is `working` or not.
pub fn next(focused: bool, raised: bool, working: bool) -> Next {
    match (focused, raised, working) {
        (true, _, _) | (_, true, true) => Next::Hide,
        (_, _, true) => Next::Raise,
        (_, _, false) => Next::Focus,
    }
}
