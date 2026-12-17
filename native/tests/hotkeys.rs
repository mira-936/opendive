//! Which keys can show the panel from any program, and how they are named in the settings.

use opendive_native::hotkeys::{label, read, usual};

fn refused(keys: &str, mac: bool) -> &'static str {
    read(keys, mac).expect_err(keys)
}

#[test]
fn the_usual_shortcut_is_allowed_everywhere_and_survives_being_saved() {
    for mac in [false, true] {
        assert_eq!(read(&usual().to_string(), mac), Ok(usual()));
        assert_eq!(read("ctrl+shift+Space", mac), Ok(usual()));
        assert_eq!(label(usual(), mac), "Ctrl+Shift+Space");
    }
}

#[test]
fn keys_are_named_as_they_are_on_the_keyboard() {
    let named = |keys: &str, mac| label(read(keys, mac).unwrap(), mac);

    assert_eq!(named("shift+alt+KeyO", false), "Alt+Shift+O");
    assert_eq!(named("ctrl+Digit1", false), "Ctrl+1");
    assert_eq!(named("alt+ArrowUp", false), "Alt+Up");
    assert_eq!(named("ctrl+alt+F9", false), "Ctrl+Alt+F9");
    assert_eq!(named("super+alt+KeyO", true), "Option+Cmd+O");
}

#[test]
fn a_shortcut_needs_a_modifier_other_than_shift() {
    for keys in ["KeyO", "Space", "shift+KeyO", "F9"] {
        assert_eq!(refused(keys, false), "Please include Ctrl or Alt.");
    }
}

#[test]
fn esc_and_the_microphone_key_stay_what_they_are() {
    for mac in [false, true] {
        for keys in ["Escape", "ctrl+Escape", "ctrl+alt+Escape"] {
            assert_eq!(refused(keys, mac), "Esc is used to stop a task.");
        }
        assert_eq!(refused("ctrl+Space", mac), "Ctrl+Space is used for the microphone.");
    }
}

#[test]
fn what_the_system_needs_is_refused() {
    for keys in [
        "super+KeyO",
        "alt+F4",
        "alt+Tab",
        "alt+shift+Tab",
        "ctrl+alt+Delete",
        "ctrl+KeyC",
        "ctrl+KeyV",
    ] {
        assert_eq!(refused(keys, false), "That shortcut is used by Windows.", "{keys}");
    }
    for keys in [
        "super+Space",
        "super+Tab",
        "super+KeyQ",
        "super+KeyC",
        "super+shift+Digit4",
        "ctrl+alt+Space",
    ] {
        assert_eq!(refused(keys, true), "That shortcut is used by macOS.", "{keys}");
    }
    assert!(read("ctrl+alt+Space", false).is_ok());
    assert!(read("super+shift+KeyO", true).is_ok());
}

#[test]
fn what_is_not_a_shortcut_is_refused() {
    for keys in ["", "ctrl+", "ctrl+shift", "ctrl+Nothing", "ctrl+KeyA+KeyB"] {
        assert_eq!(refused(keys, false), "That key can't be used.", "{keys}");
    }
}

/// What the settings record from a key press is what is read back as the shortcut.
#[test]
fn keys_recorded_in_the_settings_are_read_as_the_same_shortcut() {
    use opendive_native::shortcut::{KeyPress, keys_of};

    let press = KeyPress {
        code: "KeyO".into(),
        key: "o".into(),
        ctrl: true,
        alt: true,
        ..KeyPress::default()
    };
    let keys = keys_of(&press, false);
    assert_eq!(label(read(&keys, false).unwrap(), false), "Ctrl+Alt+O");
}
