//! Opens the opendive panel.

use gpui_kit::{App, Bounds, WindowBounds, WindowOptions, div, prelude::*, px, size};

struct Panel;

impl Render for Panel {
    fn render(&mut self, _window: &mut gpui_kit::Window, _cx: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div().size_full().child("opendive")
    }
}

fn main() {
    gpui_kit::application().run(|cx: &mut App| {
        gpui_kit::init(cx);
        let bounds = Bounds::centered(None, size(px(400.), px(560.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Panel)).detach_and_log_err(cx);
        cx.activate(true);
    });
}
