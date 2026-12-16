//! Showing and hiding the panel with the shortcut or the tray icon.

use opendive_native::place::{Next, next};

#[test]
fn the_window_in_front_is_hidden_and_any_other_is_shown() {
    assert_eq!(next(true, false, false), Next::Hide);
    assert_eq!(next(false, false, false), Next::Focus);
    // Raised during a goal that has since ended: it may be behind other windows by now.
    assert_eq!(next(false, true, false), Next::Focus);
}

#[test]
fn while_a_goal_is_worked_on_the_keyboard_is_left_alone() {
    assert_eq!(next(false, false, true), Next::Raise);
    assert_eq!(next(false, true, true), Next::Hide);
    assert_eq!(next(true, false, true), Next::Hide);
}
