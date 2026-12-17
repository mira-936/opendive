use std::rc::Rc;

use opendive_native::desktop::{Desktop, Summon};
use opendive_native::fakes::FakeDesktop;
use opendive_native::shortcut::{HELD_ELSEWHERE, KeyPress, ShortcutSetting, TAKEN, keys_of};

fn press(code: &str, key: &str) -> KeyPress {
    KeyPress {
        code: code.to_owned(),
        key: key.to_owned(),
        ..KeyPress::default()
    }
}

fn row(desktop: FakeDesktop) -> (Rc<FakeDesktop>, ShortcutSetting) {
    let desktop = Rc::new(desktop);
    let shared: Rc<dyn Desktop> = desktop.clone();
    (desktop, ShortcutSetting::new(shared, false))
}

#[test]
fn names_the_keys_held_then_the_key() {
    let space = KeyPress {
        ctrl: true,
        shift: true,
        ..press("Space", " ")
    };
    let o = KeyPress {
        alt: true,
        meta: true,
        ..press("KeyO", "o")
    };

    assert_eq!(keys_of(&space, false), "ctrl+shift+Space");
    assert_eq!(keys_of(&o, true), "alt+super+KeyO");
}

#[test]
fn goes_by_the_letter_on_windows_and_by_the_place_of_the_key_on_macos() {
    let pressed = KeyPress {
        alt: true,
        ..press("KeyQ", "a")
    };

    assert_eq!(keys_of(&pressed, false), "alt+KeyA");
    assert_eq!(keys_of(&pressed, true), "alt+KeyQ");
}

#[test]
fn goes_by_the_place_of_a_key_that_writes_no_plain_letter() {
    let pressed = KeyPress {
        ctrl: true,
        alt: true,
        ..press("KeyO", "ó")
    };

    assert_eq!(keys_of(&pressed, false), "ctrl+alt+KeyO");
}

#[test]
fn shows_the_shortcut_with_no_way_back_to_the_default_when_it_is_the_default() {
    let (_, setting) = row(FakeDesktop::default());

    assert!(setting.shown());
    assert_eq!(setting.button().as_deref(), Some("Ctrl+Shift+Space"));
    assert!(!setting.offers_default());
    assert_eq!(setting.note(), "");
}

#[test]
fn says_when_another_program_holds_it() {
    let desktop = FakeDesktop::default();
    *desktop.summon.borrow_mut() = Summon {
        keys: "Ctrl+Shift+Space".to_owned(),
        taken: true,
        usual: true,
    };

    let (_, setting) = row(desktop);

    assert_eq!(setting.note(), TAKEN);
}

#[test]
fn takes_the_keys_pressed_and_goes_back_to_the_default_when_asked() {
    let (desktop, mut setting) = row(FakeDesktop::default());

    setting.press();
    assert_eq!(setting.button().as_deref(), Some("Press keys"));
    setting.key_down(&KeyPress {
        alt: true,
        ..press("AltLeft", "Alt")
    });
    assert!(desktop.sent("setShortcut").is_empty());
    setting.key_down(&KeyPress {
        alt: true,
        ..press("KeyO", "o")
    });

    assert_eq!(desktop.sent("setShortcut"), ["setShortcut alt+KeyO"]);
    assert_eq!(setting.button().as_deref(), Some("alt+KeyO"));
    assert!(setting.offers_default());

    setting.use_default();
    assert_eq!(desktop.sent("setShortcut"), ["setShortcut alt+KeyO", "setShortcut null"]);
    assert_eq!(setting.button().as_deref(), Some("Ctrl+Shift+Space"));
}

#[test]
fn keeps_the_old_keys_and_says_why_when_the_new_ones_are_refused() {
    let desktop = FakeDesktop::default();
    *desktop.no_shortcut.borrow_mut() = "Ctrl+Alt+P is taken by another program.".to_owned();
    let (_, mut setting) = row(desktop);

    setting.press();
    setting.key_down(&KeyPress {
        ctrl: true,
        alt: true,
        ..press("KeyP", "p")
    });

    assert_eq!(setting.note(), "Ctrl+Alt+P is taken by another program.");
    assert_eq!(setting.button().as_deref(), Some("Ctrl+Shift+Space"));
}

#[test]
fn changes_nothing_on_esc_or_when_another_window_is_in_front() {
    let (desktop, mut setting) = row(FakeDesktop::default());

    setting.press();
    setting.key_down(&press("Escape", "Escape"));
    assert_eq!(setting.button().as_deref(), Some("Ctrl+Shift+Space"));

    setting.press();
    setting.blur();
    setting.key_down(&KeyPress {
        alt: true,
        ..press("KeyO", "o")
    });

    assert_eq!(setting.button().as_deref(), Some("Ctrl+Shift+Space"));
    assert!(desktop.sent("setShortcut").is_empty());
}

#[test]
fn takes_esc_held_with_another_key_as_a_shortcut() {
    let (desktop, mut setting) = row(FakeDesktop::default());

    setting.press();
    setting.key_down(&KeyPress {
        ctrl: true,
        ..press("Escape", "Escape")
    });

    assert_eq!(desktop.sent("setShortcut"), ["setShortcut ctrl+Escape"]);
}

#[test]
fn takes_a_key_that_is_held_once() {
    let (desktop, mut setting) = row(FakeDesktop::default());

    setting.press();
    setting.key_down(&KeyPress {
        alt: true,
        repeat: true,
        ..press("KeyO", "o")
    });

    assert!(desktop.sent("setShortcut").is_empty());
    assert!(setting.recording());
}

#[test]
fn is_not_pressed_by_a_shortcut_tried_out_while_it_has_the_focus() {
    let space = KeyPress {
        ctrl: true,
        shift: true,
        ..press("Space", " ")
    };

    assert!(ShortcutSetting::swallows(&space));
    assert!(!ShortcutSetting::swallows(&press("Space", " ")));
}

#[test]
fn says_another_program_may_hold_keys_that_never_arrive_and_goes_on_waiting() {
    let (_, mut setting) = row(FakeDesktop::default());

    setting.press();
    setting.key_down(&KeyPress {
        ctrl: true,
        ..press("ControlLeft", "Control")
    });
    setting.key_up(&press("ControlLeft", "Control"));

    assert_eq!(setting.note(), HELD_ELSEWHERE);
    assert_eq!(setting.button().as_deref(), Some("Press keys"));
}

#[test]
fn says_nothing_of_keys_let_go_while_it_is_not_waiting() {
    let (_, mut setting) = row(FakeDesktop::default());

    setting.key_up(&press("ControlLeft", "Control"));

    assert_eq!(setting.note(), "");
}
