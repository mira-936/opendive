//! The mouse and keyboard, with what macOS only allows on the main thread done there.

use opendive_core::{Button, DesktopError, Input, Key, Point};
use opendive_platform::SystemInput;

/// [`SystemInput`], with keys pressed and words typed from the main thread. A letter is pressed by
/// looking it up in the keyboard layout, and macOS ends an app that asks for the layout from any
/// other thread. The thread that asked waits until it is done.
#[derive(Debug, Clone, Copy, Default)]
pub struct MainInput;

impl Input for MainInput {
    fn move_to(&mut self, at: Point) -> Result<(), DesktopError> {
        SystemInput.move_to(at)
    }

    fn pointer(&mut self) -> Result<Point, DesktopError> {
        SystemInput.pointer()
    }

    fn click(&mut self, button: Button) -> Result<(), DesktopError> {
        SystemInput.click(button)
    }

    fn drag(&mut self, from: Point, to: Point) -> Result<(), DesktopError> {
        SystemInput.drag(from, to)
    }

    fn scroll(&mut self, dx: i32, dy: i32) -> Result<(), DesktopError> {
        SystemInput.scroll(dx, dy)
    }

    fn type_text(&mut self, text: &str) -> Result<(), DesktopError> {
        opendive_window::on_main(|| SystemInput.type_text(text))
    }

    fn press(&mut self, keys: &[Key]) -> Result<(), DesktopError> {
        opendive_window::on_main(|| SystemInput.press(keys))
    }
}
