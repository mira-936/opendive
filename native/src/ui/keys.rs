//! Keys as GPUI names them, turned into what the panel's state reads: where the key is on a US
//! keyboard, as a browser names it, and what it writes.

use crate::shortcut::KeyPress;

/// Which keys are held with the one pressed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Held {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// Command on a Mac, the Windows key elsewhere.
    pub meta: bool,
}

/// A key pressed: `key` is GPUI's name for it, such as "o", "space" or "f9", and `typed` what it
/// would have written. `repeat`: it is held, and says so again.
pub fn press_of(key: &str, typed: Option<&str>, held: Held, repeat: bool) -> KeyPress {
    KeyPress {
        code: code_of(key),
        key: name_of(key, typed),
        ctrl: held.ctrl,
        alt: held.alt,
        shift: held.shift,
        meta: held.meta,
        repeat,
    }
}

/// A modifier let go, such as "Control": only those come when another program holds the keys.
pub fn modifier(name: &str, held: Held) -> KeyPress {
    KeyPress {
        code: format!("{name}Left"),
        key: name.to_owned(),
        ctrl: held.ctrl,
        alt: held.alt,
        shift: held.shift,
        meta: held.meta,
        repeat: false,
    }
}

/// The modifiers held before and not after.
pub fn let_go(before: Held, after: Held) -> Vec<&'static str> {
    [
        (before.ctrl && !after.ctrl, "Control"),
        (before.alt && !after.alt, "Alt"),
        (before.shift && !after.shift, "Shift"),
        (before.meta && !after.meta, "Meta"),
    ]
    .into_iter()
    .filter(|(gone, _)| *gone)
    .map(|(_, name)| name)
    .collect()
}

/// What the key is called, as a browser says it: "Escape", " ", "o".
fn name_of(key: &str, typed: Option<&str>) -> String {
    let named = match key {
        "space" => " ",
        "escape" => "Escape",
        "enter" => "Enter",
        "tab" => "Tab",
        "backspace" => "Backspace",
        "delete" => "Delete",
        "up" => "ArrowUp",
        "down" => "ArrowDown",
        "left" => "ArrowLeft",
        "right" => "ArrowRight",
        _ => "",
    };
    if !named.is_empty() {
        return named.to_owned();
    }
    if let Some(number) = function_key(key) {
        return format!("F{number}");
    }
    match typed {
        Some(typed) if !typed.is_empty() && key.chars().count() != 1 => typed.to_owned(),
        _ => key.to_owned(),
    }
}

/// Where the key is, by the name a US keyboard gives it: "KeyO", "Digit1", "Space", "F9".
pub fn code_of(key: &str) -> String {
    if let Some(number) = function_key(key) {
        return format!("F{number}");
    }
    let mut letters = key.chars();
    if let (Some(letter), None) = (letters.next(), letters.next()) {
        if letter.is_ascii_alphabetic() {
            return format!("Key{}", letter.to_ascii_uppercase());
        }
        if letter.is_ascii_digit() {
            return format!("Digit{letter}");
        }
        // The same keys with Shift, which some keyboards report instead.
        let shifted = "!@#$%^&*()";
        if let Some(at) = shifted.find(letter) {
            return format!("Digit{}", (at + 1) % 10);
        }
        let punctuation = [
            ("-_", "Minus"),
            ("=+", "Equal"),
            ("[{", "BracketLeft"),
            ("]}", "BracketRight"),
            ("\\|", "Backslash"),
            (";:", "Semicolon"),
            ("'\"", "Quote"),
            (",<", "Comma"),
            (".>", "Period"),
            ("/?", "Slash"),
            ("`~", "Backquote"),
        ];
        if let Some((_, code)) = punctuation.iter().find(|(keys, _)| keys.contains(letter)) {
            return (*code).to_owned();
        }
    }
    match key {
        "space" => "Space",
        "enter" => "Enter",
        "escape" => "Escape",
        "tab" => "Tab",
        "backspace" => "Backspace",
        "delete" => "Delete",
        "insert" => "Insert",
        "home" => "Home",
        "end" => "End",
        "pageup" => "PageUp",
        "pagedown" => "PageDown",
        "up" => "ArrowUp",
        "down" => "ArrowDown",
        "left" => "ArrowLeft",
        "right" => "ArrowRight",
        other => other,
    }
    .to_owned()
}

fn function_key(key: &str) -> Option<u8> {
    let number: u8 = key.strip_prefix('f')?.parse().ok()?;
    (1..=24).contains(&number).then_some(number)
}
