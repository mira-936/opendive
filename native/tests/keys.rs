//! Keys as GPUI names them, read as the panel reads them: where the key is and what it writes.

use opendive_native::hotkeys::{label, read};
use opendive_native::shortcut::keys_of;
use opendive_native::ui::keys::{Held, code_of, let_go, modifier, press_of};

const CTRL_ALT: Held = Held {
    ctrl: true,
    alt: true,
    shift: false,
    meta: false,
};

#[test]
fn keys_are_named_where_they_are_on_a_us_keyboard() {
    for (key, code) in [
        ("o", "KeyO"),
        ("1", "Digit1"),
        ("!", "Digit1"),
        (")", "Digit0"),
        ("space", "Space"),
        ("f9", "F9"),
        ("f24", "F24"),
        ("up", "ArrowUp"),
        ("pagedown", "PageDown"),
        ("-", "Minus"),
        ("?", "Slash"),
        ("`", "Backquote"),
    ] {
        assert_eq!(code_of(key), code, "{key}");
    }
}

#[test]
fn a_press_says_what_the_key_writes_or_is_called() {
    assert_eq!(press_of("space", Some(" "), Held::default(), false).key, " ");
    assert_eq!(press_of("escape", None, Held::default(), false).key, "Escape");
    // Option and a letter writes another letter on a Mac: the key is still the letter.
    assert_eq!(press_of("s", Some("ß"), CTRL_ALT, false).key, "s");
    assert!(press_of("a", None, Held::default(), true).repeat);
}

#[test]
fn ctrl_space_is_the_microphone_whatever_the_field_would_write() {
    let press = press_of(
        "space",
        Some(" "),
        Held {
            ctrl: true,
            ..Held::default()
        },
        false,
    );
    assert_eq!((press.code.as_str(), press.ctrl, press.shift), ("Space", true, false));
}

#[test]
fn keys_pressed_in_the_settings_become_a_shortcut_the_app_can_hold() {
    for mac in [false, true] {
        let press = press_of("o", Some("o"), CTRL_ALT, false);
        let shortcut = read(&keys_of(&press, mac), mac).expect("a shortcut");
        assert_eq!(label(shortcut, mac), if mac { "Ctrl+Option+O" } else { "Ctrl+Alt+O" });
    }
    let f9 = press_of(
        "f9",
        None,
        Held {
            ctrl: true,
            ..Held::default()
        },
        false,
    );
    assert_eq!(label(read(&keys_of(&f9, false), false).unwrap(), false), "Ctrl+F9");
}

#[test]
fn only_the_modifiers_let_go_are_told() {
    let none = Held::default();
    assert_eq!(let_go(CTRL_ALT, none), ["Control", "Alt"]);
    assert_eq!(let_go(CTRL_ALT, Held { ctrl: true, ..none }), ["Alt"]);
    assert!(let_go(none, CTRL_ALT).is_empty());
    assert!(modifier("Control", none).is_modifier());
}
