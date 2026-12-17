//! The overlay, drawn: the companion's pointer and its caption over the whole screen, and nothing
//! else. Where it is and what it says are [`Companion`]'s; this only moves it there smoothly, as
//! `app/src/styles/overlay.css` did.

use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{BoxShadow, Context, FontWeight, Hsla, Task, Window, div, px, rgb, svg};

use crate::companion::{Companion, Side};
use crate::desktop::{Spot, Step};
use crate::ui::assets::icon;
use crate::ui::theme::FONT;

/// How long it takes to fly to a new place.
const FLIGHT: Duration = Duration::from_millis(620);
/// How long it takes to show, and to fade.
const FADE: Duration = Duration::from_millis(300);
/// How long a ring from a click lasts.
const RING: Duration = Duration::from_millis(620);

pub struct OverlayView {
    companion: Companion,
    /// Where it flew from, and when it set off.
    from: Spot,
    set_off: Instant,
    /// When it last woke, and when the last ring started.
    woke: Option<Instant>,
    rang: Option<Instant>,
    rings: u64,
    /// Draws again as it comes to rest, which starts it fading.
    rest: Option<Task<()>>,
}

impl OverlayView {
    pub fn new(companion: Companion) -> Self {
        let place = companion.place();
        Self {
            companion,
            from: place,
            set_off: Instant::now(),
            woke: None,
            rang: None,
            rings: 0,
            rest: None,
        }
    }

    /// A step, before it is carried out or after.
    pub fn step(&mut self, step: Step, cx: &mut Context<Self>) {
        let now = Instant::now();
        let was_awake = self.companion.awake(now);
        self.from = self.place_at(now);
        self.set_off = now;
        self.companion.step(step, now);
        if !was_awake {
            self.woke = Some(now);
        }
        if self.companion.rings() != self.rings {
            self.rings = self.companion.rings();
            self.rang = Some(now);
        }
        if let Some(rests_at) = self.companion.rests_at() {
            // It is woken as it comes to rest, not after: that drawing finds it fading, and asks for the next ones itself.
            let wait = rests_at.saturating_duration_since(now);
            self.rest = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            }));
        }
        cx.notify();
    }

    /// Where it is on its way, as a share of the screen.
    fn place_at(&self, now: Instant) -> Spot {
        let to = self.companion.place();
        let done = ease(now.saturating_duration_since(self.set_off).as_secs_f64() / FLIGHT.as_secs_f64());
        Spot {
            x: self.from.x + (to.x - self.from.x) * done,
            y: self.from.y + (to.y - self.from.y) * done,
        }
    }

    /// How much of it is in sight, and whether that is still changing.
    fn shown_at(&self, now: Instant) -> (f32, bool) {
        let fading = |since: Instant| (now.saturating_duration_since(since).as_secs_f32() / FADE.as_secs_f32()).min(1.);
        if self.companion.awake(now) {
            let shown = self.woke.map_or(1., fading);
            (shown, shown < 1.)
        } else {
            let gone = self.companion.rests_at().map_or(1., fading);
            (1. - gone, gone < 1.)
        }
    }
}

/// Quick to start, soft to land.
fn ease(done: f64) -> f64 {
    let done = done.clamp(0., 1.);
    1. - (1. - done).powi(3)
}

impl Render for OverlayView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let screen = window.viewport_size();
        let (shown, fading) = self.shown_at(now);
        // When the system asks for less movement, it is at each new place at once, and a click's ring
        // fades where it is instead of spreading.
        let still = cx.reduce_motion();
        let flying = !still && now.saturating_duration_since(self.set_off) < FLIGHT;
        let ringing = self.rang.is_some_and(|rang| now.saturating_duration_since(rang) < RING);
        if flying || fading || ringing {
            window.request_animation_frame();
        }
        let root = div().size_full().font_family(FONT);
        if shown <= 0. {
            return root;
        }
        let place = if still { self.companion.place() } else { self.place_at(now) };
        let x = f32::from(screen.width) * place.x as f32;
        let y = f32::from(screen.height) * place.y as f32;
        // The tip of the pointer is the box's corner, pulled back by the gap the drawing leaves.
        let mut companion = div().absolute().left(px(x)).top(px(y)).opacity(shown).child(
            div()
                .absolute()
                .left(px(-2.))
                .top(px(-2.))
                .size(px(26.))
                .child(svg().path(icon("pointer-edge")).absolute().size(px(26.)).text_color(Hsla::white()))
                .child(svg().path(icon("pointer-fill")).absolute().size(px(26.)).text_color(rgb(0x18181b))),
        );
        if let Some(rang) = self.rang.filter(|_| ringing) {
            let done = ease(now.saturating_duration_since(rang).as_secs_f64() / RING.as_secs_f64()) as f32;
            let size = if still { 36. } else { 36. * (0.3 + 1.3 * done) };
            companion = companion.child(
                div()
                    .absolute()
                    .left(px(-size / 2.))
                    .top(px(-size / 2.))
                    .size(px(size))
                    .rounded_full()
                    .border_2()
                    .border_color(rgb(0x2f5be6))
                    .opacity(0.9 * (1. - done)),
            );
        }
        if let Some((title, dry_run)) = self.companion.caption() {
            let mut caption = div()
                .absolute()
                .max_w(px(420.))
                .px(px(14.))
                .py(px(9.))
                .rounded(px(14.))
                .bg(rgb(0xffffff))
                .text_color(rgb(0x18181b))
                .text_size(px(17.))
                .line_height(px(22.))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .shadow(vec![
                    BoxShadow::new(px(0.), px(0.), Hsla::black().opacity(0.12)).spread_radius(px(0.5)),
                    BoxShadow::new(px(0.), px(2.), Hsla::black().opacity(0.08)).blur_radius(px(4.)),
                    BoxShadow::new(px(0.), px(14.), Hsla::black().opacity(0.35))
                        .blur_radius(px(32.))
                        .spread_radius(px(-10.)),
                ])
                .child(title);
            if let Some(dry_run) = dry_run {
                caption = caption.child(
                    div()
                        .mt(px(1.))
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(rgb(0x6e6e76))
                        .child(dry_run),
                );
            }
            // Near the right or bottom edge it goes to the other side, to stay on the screen.
            caption = match self.companion.side() {
                Side::Right => caption.left(px(26.)),
                Side::Left => caption.right(px(-16.)),
            };
            caption = if self.companion.rises() {
                caption.bottom(px(-16.))
            } else {
                caption.top(px(22.))
            };
            companion = companion.child(caption);
        }
        root.child(companion)
    }
}
