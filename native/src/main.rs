//! Opens opendive: the panel, the overlay and the tray icon.

// A release build on Windows has no console window behind it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    opendive_native::shell::run();
}
