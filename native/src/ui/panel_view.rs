//! The panel, drawn: everything here is read from [`Panel`], and every press is told to it. What
//! the panel says and does is decided there, and tested there; this only lays it out as
//! `app/src/components` did.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, BoxShadow, ClickEvent, Context, Entity, FontWeight, Hsla, Image, ImageFormat, KeyDownEvent,
    ModifiersChangedEvent, MouseButton, MouseDownEvent, ObjectFit, Pixels, ScrollHandle, SharedString, Stateful, Subscription, Window,
    canvas, div, img, px,
};

use crate::desktop::{Message, Mode, Shot, Spot};
use crate::model_settings::{CUSTOM, PROVIDERS, Said};
use crate::panel::{Answer, Entry, Offer, Page, Panel, Voice, is_spoken};
use crate::preview::{Area, frame_point};
use crate::steps::{step_place, step_title};
use crate::ui::keys::{Held, let_go, modifier, press_of};
use crate::ui::menus::{Minimize, Zoom};
use crate::ui::theme::{Colors, FONT};
use opendive_core::Command;

/// When the panel last lost the keyboard, for the tray icon: see [`crate::place::JUST_LEFT`].
pub type Left = Rc<Cell<Option<Instant>>>;

pub struct PanelView {
    panel: Panel,
    colors: Colors,
    command: Entity<InputState>,
    key: Entity<InputState>,
    address: Entity<InputState>,
    model_name: Entity<InputState>,
    /// How many times the cursor was put in the box, as far as this has done it.
    focused: u64,
    /// The page in front when this last looked.
    page: Option<Page>,
    /// The list of models is open.
    picking: bool,
    /// The picture of the screen, decoded once for each shot.
    picture: Option<(Arc<[u8]>, Arc<Image>)>,
    /// Where the picture was drawn, to find the place that was clicked.
    picture_area: Rc<Cell<Option<Area>>>,
    /// The modifiers held, to say when one was let go.
    held: Held,
    steps: ScrollHandle,
    /// How long the list was, and its status, when this last looked: a new line is scrolled to.
    listed: (usize, &'static str),
    left: Left,
    _subscriptions: Vec<Subscription>,
}

impl PanelView {
    pub fn new(panel: Panel, left: Left, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let command = cx.new(|cx| InputState::new(window, cx));
        let key = cx.new(|cx| InputState::new(window, cx).masked(true));
        let address = cx.new(|cx| InputState::new(window, cx).placeholder("http://localhost:1234/v1"));
        let model_name = cx.new(|cx| InputState::new(window, cx));
        let subscriptions = vec![
            cx.subscribe_in(&command, window, |this, state, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    let line = state.read(cx).value();
                    this.panel.type_line(&line);
                    this.after(window, cx);
                }
                InputEvent::PressEnter { .. } => {
                    this.panel.submit();
                    this.after(window, cx);
                }
                _ => {}
            }),
            cx.subscribe_in(&key, window, |this, state, event: &InputEvent, window, cx| {
                let key = state.read(cx).value();
                this.field(event, window, cx, |settings| settings.write_key(&key));
            }),
            cx.subscribe_in(&address, window, |this, state, event: &InputEvent, window, cx| {
                let address = state.read(cx).value();
                this.field(event, window, cx, |settings| settings.write_address(&address));
            }),
            cx.subscribe_in(&model_name, window, |this, state, event: &InputEvent, window, cx| {
                let name = state.read(cx).value();
                this.field(event, window, cx, |settings| settings.write_model(&name));
            }),
            cx.observe_window_appearance(window, |this, window, cx| {
                this.colors = Colors::of(window.appearance());
                cx.notify();
            }),
            cx.observe_window_activation(window, |this, window, cx| {
                if !window.is_window_active() {
                    this.left.set(Some(Instant::now()));
                    if let Some(settings) = this.panel.settings_mut() {
                        settings.shortcut.blur();
                    }
                    cx.notify();
                }
            }),
        ];
        let mut view = Self {
            panel,
            colors: Colors::of(window.appearance()),
            command,
            key,
            address,
            model_name,
            focused: 0,
            page: None,
            picking: false,
            picture: None,
            picture_area: Rc::default(),
            held: Held::default(),
            steps: ScrollHandle::new(),
            listed: (0, ""),
            left,
            _subscriptions: subscriptions,
        };
        view.after(window, cx);
        view
    }

    /// Something came back from the computer.
    pub fn receive(&mut self, message: Message, window: &mut Window, cx: &mut Context<Self>) {
        self.panel.receive(message);
        self.after(window, cx);
    }

    /// A field of the model settings was written in, or Enter pressed there, which saves.
    fn field(
        &mut self,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
        write: impl FnOnce(&mut crate::model_settings::ModelSettings),
    ) {
        match event {
            InputEvent::Change => {
                if let Some(settings) = self.panel.model_settings_mut() {
                    write(settings);
                }
            }
            InputEvent::PressEnter { .. } => {
                if self.panel.model_settings().is_some_and(|settings| settings.ready()) {
                    self.panel.save_model();
                }
            }
            _ => return,
        }
        self.after(window, cx);
    }

    /// Brings what is drawn by others, the fields and the list, in step with the panel, and draws again.
    fn after(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        set(&self.command, self.panel.line(), window, cx);
        let placeholder = self.panel.placeholder();
        self.command.update(cx, |state, cx| state.set_placeholder(placeholder, window, cx));
        if self.panel.focus() != self.focused {
            self.focused = self.panel.focus();
            self.command.update(cx, |state, cx| state.focus(window, cx));
        }
        let page = self.panel.page();
        if page != self.page {
            self.page = page;
            self.picking = false;
        }
        if let Some(settings) = self.panel.model_settings() {
            let (key, address, name) = (
                settings.key().to_owned(),
                settings.address().to_owned(),
                settings.model_name().to_owned(),
            );
            let key_placeholder = settings.key_placeholder();
            let name_placeholder = settings.model_by_hand().unwrap_or("model-name");
            set(&self.key, &key, window, cx);
            set(&self.address, &address, window, cx);
            set(&self.model_name, &name, window, cx);
            self.key.update(cx, |state, cx| state.set_placeholder(key_placeholder, window, cx));
            self.model_name
                .update(cx, |state, cx| state.set_placeholder(name_placeholder, window, cx));
        }
        if let Some(shot) = self.panel.screen().and_then(|(shot, _, _)| shot)
            && !self.picture.as_ref().is_some_and(|(bytes, _)| Arc::ptr_eq(bytes, &shot.preview))
        {
            let image = Arc::new(Image::from_bytes(ImageFormat::Jpeg, shot.preview.to_vec()));
            self.picture = Some((shot.preview.clone(), image));
        }
        let listed = (self.panel.entries().len(), self.panel.status());
        if listed != self.listed {
            self.listed = listed;
            self.steps.scroll_to_bottom();
        }
        cx.notify();
    }

    fn act(&mut self, window: &mut Window, cx: &mut Context<Self>, act: impl FnOnce(&mut Panel)) {
        act(&mut self.panel);
        self.after(window, cx);
    }

    /// A press handler that tells the panel, then draws again.
    fn on(
        &self,
        cx: &mut Context<Self>,
        act: impl Fn(&mut Panel) + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut gpui_kit::App) + 'static {
        cx.listener(move |this, _: &ClickEvent, window, cx| this.act(window, cx, &act))
    }

    /// Keys, before the field in front has them: Ctrl+Space is the microphone anywhere in the
    /// window, and while the shortcut is waited for every key goes to it.
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let press = press_of(
            &keystroke.key,
            keystroke.key_char.as_deref(),
            held(keystroke.modifiers),
            event.is_held,
        );
        if let Some(settings) = self.panel.settings_mut()
            && settings.shortcut.recording()
        {
            settings.shortcut.key_down(&press);
            cx.stop_propagation();
            return self.after(window, cx);
        }
        if press.code == "Space" && press.ctrl && !press.shift && !press.alt && !press.meta {
            cx.stop_propagation();
            self.act(window, cx, |panel| panel.key_down(&press));
        } else if press.code == "Escape" && self.picking {
            self.picking = false;
            cx.notify();
        }
    }

    fn modifiers_changed(&mut self, event: &ModifiersChangedEvent, window: &mut Window, cx: &mut Context<Self>) {
        let now = held(event.modifiers);
        let gone = let_go(self.held, now);
        self.held = now;
        if let Some(settings) = self.panel.settings_mut()
            && settings.shortcut.recording()
        {
            for name in gone {
                settings.shortcut.key_up(&modifier(name, now));
            }
            self.after(window, cx);
        }
    }

    // What is drawn.

    /// On Windows, a row under the system's title bar for the settings, which macOS has in the app's
    /// menu, and for the newer version.
    fn tool_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors;
        let mut bar = div()
            .id("tool-bar")
            .h(px(40.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .child(div().flex_1());
        if let Some(newer) = self.panel.newer() {
            bar = bar.child(
                div()
                    .id("newer")
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .pl(px(10.))
                    .pr(px(8.))
                    .rounded_full()
                    .bg(c.muted)
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.muted_foreground)
                    .hover(move |style| style.text_color(c.foreground))
                    .on_click(self.on(cx, Panel::get_update))
                    .child(newer),
            );
        }
        let settings_locked = self.panel.settings_locked();
        bar.child(text_button(
            "settings",
            "Settings",
            c,
            !settings_locked,
            self.on(cx, Panel::press_settings),
        ))
    }

    /// The account page, from the app's menu.
    pub fn get_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.act(window, cx, Panel::get_update);
    }

    fn main(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut body = div().flex_1().min_h_0().flex().flex_col().px(px(12.)).pt(px(8.)).pb(px(12.));
        if let Some((shot, looking, aim)) = self.panel.screen() {
            body = body.child(self.screen(shot, looking, aim, cx));
        }
        body = body.child(
            div()
                .id("steps")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.steps)
                .py(px(4.))
                .child(self.step_list()),
        );
        if let Some(answer) = self.panel.answer() {
            body = body.child(self.answer(answer, cx));
        }
        if let Some(offer) = self.panel.offer() {
            body = body.child(self.voice_offer(offer, cx));
        }
        body.child(self.command_box(cx))
    }

    fn screen(&self, shot: Option<&Shot>, looking: bool, aim: Option<Spot>, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors;
        let mut frame = div()
            .id("screen")
            .relative()
            .w_full()
            .aspect_ratio(16. / 9.)
            .flex_shrink_0()
            .overflow_hidden()
            .rounded(px(10.))
            .bg(c.sheet)
            .border_1()
            .border_color(c.border);
        match (shot, &self.picture) {
            (Some(shot), Some((_, image))) => {
                let area = self.picture_area.clone();
                let frame_size = shot.frame;
                frame = frame
                    .child(img(image.clone()).size_full().object_fit(ObjectFit::Fill).cursor_crosshair())
                    // Where the picture is, kept as it is drawn.
                    .child(
                        canvas(move |bounds, _, _| area.set(Some(area_of(bounds))), |_, _, _, _| {})
                            .absolute()
                            .size_full(),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                            let Some(area) = this.picture_area.get() else { return };
                            let pointer = (f64::from(f32::from(event.position.x)), f64::from(f32::from(event.position.y)));
                            if let Some(place) = frame_point(frame_size, area, pointer) {
                                this.act(window, cx, |panel| panel.pick(place));
                            }
                        }),
                    );
                if let Some(aim) = aim {
                    frame = frame.child(aim_mark(aim, c));
                }
                frame = frame.child(
                    div()
                        .id("look-again")
                        .absolute()
                        .right(px(8.))
                        .bottom(px(8.))
                        .h(px(26.))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .rounded(px(7.))
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(Hsla::white())
                        .bg(Hsla::black().opacity(0.55))
                        .hover(|style| style.bg(Hsla::black().opacity(0.7)))
                        .when(looking, |button| button.opacity(0.6))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .when(!looking, |button| button.on_click(self.on(cx, Panel::look)))
                        .child("Look Again"),
                );
            }
            _ => {
                frame = frame.flex().items_center().justify_center().child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(button("look", self.panel.look_label(), true, !looking, c).on_click(self.on(cx, Panel::look)))
                        .child(
                            div()
                                .mt(px(12.))
                                .text_size(px(12.))
                                .text_color(c.muted_foreground)
                                .child("Commands point at places on the picture."),
                        ),
                );
            }
        }
        if looking {
            frame = frame.child(div().absolute().size_full().bg(Hsla::white()).with_animation(
                "looking",
                Animation::new(Duration::from_millis(900)).repeat(),
                |sweep, delta| sweep.opacity(0.18 * (1.0 - (2.0 * delta - 1.0).abs())),
            ));
        }
        let info = div()
            .mt(px(8.))
            .mb(px(4.))
            .px(px(4.))
            .h(px(14.))
            .flex()
            .justify_between()
            .text_size(px(11.))
            .text_color(c.muted_foreground);
        let info = match self.panel.shot_info() {
            Some(about) => info.child(about).child("Click the picture to aim"),
            None => info,
        };
        div().flex_shrink_0().child(frame).child(info)
    }

    fn step_list(&self) -> impl IntoElement {
        let c = self.colors;
        let mut list = div().flex().flex_col().gap(px(2.));
        for entry in self.panel.entries() {
            list = list.child(entry_line(entry, c));
        }
        let status = self.panel.status();
        if !status.is_empty() {
            list = list.child(row().text_color(c.muted_foreground).child(format!("{status}…")));
        }
        list
    }

    fn answer(&self, answer: Answer, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors;
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .pb(px(10.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(12.))
                    .text_color(c.muted_foreground)
                    .child(answer.hint()),
            )
            .child(button("no", "No", false, true, c).on_click(self.on(cx, Panel::press_no)))
            .child(button("yes", "Yes", true, true, c).on_click(self.on(cx, Panel::press_yes)))
    }

    fn voice_offer(&self, offer: Offer, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors;
        let card = div()
            .mb(px(8.))
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .rounded(px(12.))
            .bg(c.surface)
            .border_1()
            .border_color(c.border)
            .text_size(px(12.));
        match offer {
            Offer::Asked => card.child("Whisper speech model, 60 MB. Runs only on this computer.").child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(button("download", "Download", true, true, c).on_click(self.on(cx, Panel::get_voice)))
                    .child(button("not-now", "Not now", false, true, c).on_click(self.on(cx, Panel::leave_voice))),
            ),
            Offer::Fetching(percent) => card.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(format!("Downloading Whisper: {percent}%"))
                            .child(
                                div().h(px(4.)).w_full().rounded_full().bg(c.muted).child(
                                    div()
                                        .h_full()
                                        .rounded_full()
                                        .bg(c.primary)
                                        .w(gpui_kit::relative(percent.min(100) as f32 / 100.)),
                                ),
                            ),
                    )
                    .child(button("cancel", "Cancel", false, true, c).on_click(self.on(cx, Panel::cancel_voice))),
            ),
        }
    }

    fn command_box(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors;
        let panel = &self.panel;
        let voice = panel.voice();
        // The microphone: pressed once to say things instead of writing them, and again to stop.
        let talk = match voice {
            Voice::Off => button("talk", "Talk", false, true, c),
            Voice::Listening => button("talk", "Listening", false, true, c)
                .bg(c.danger)
                .text_color(Hsla::white())
                .hover(move |style| style.bg(c.danger)),
            Voice::Writing => button("talk", "Writing…", false, true, c)
                .bg(c.danger)
                .text_color(Hsla::white())
                .hover(move |style| style.bg(c.danger)),
        }
        .on_click(self.on(cx, Panel::press_talk));
        let mut buttons = div()
            .mt(px(4.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(choice(
                "mode",
                &[(Mode::DryRun, "Dry-run"), (Mode::Drive, "Drive")],
                panel.mode(),
                panel.mode_locked(),
                px(148.).into(),
                px(12.),
                c,
                cx,
                |panel, mode| panel.change_mode(mode),
            ))
            .child(div().flex_1().min_w_0().flex().justify_end().child({
                let model = div()
                    .id("model")
                    .max_w_full()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .rounded(px(6.))
                    .px(px(6.))
                    .py(px(4.))
                    .hover(move |style| style.bg(c.muted))
                    .child(panel.model_label().to_owned());
                let model = if panel.has_model() {
                    model
                        .text_size(px(11.))
                        .text_color(c.ink_quiet)
                        .hover(move |style| style.text_color(c.foreground))
                } else {
                    model.text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(c.primary_text)
                };
                if panel.model_locked() {
                    model
                } else {
                    model.on_click(self.on(cx, Panel::press_model))
                }
            }))
            .child(talk);
        if let Some(can_stop) = panel.stop_button() {
            let stop = button("stop", "Stop", false, can_stop, c);
            buttons = buttons.child(if can_stop {
                stop.on_click(self.on(cx, Panel::press_stop))
            } else {
                stop
            });
        }
        let can_send = panel.can_send();
        let send = button("send", panel.send_label(), true, can_send, c);
        buttons = buttons.child(if can_send {
            send.on_click(self.on(cx, Panel::submit))
        } else {
            send
        });

        let (note, failed) = panel.note();
        let note_color = if failed {
            c.danger
        } else if panel.mode() == Mode::Drive {
            c.warning
        } else {
            c.muted_foreground
        };
        div()
            .flex_shrink_0()
            .child(
                div()
                    .rounded(px(12.))
                    .bg(c.surface)
                    .p(px(8.))
                    .border_1()
                    .border_color(c.border)
                    .child(
                        div()
                            .h(px(36.))
                            .px(px(4.))
                            .flex()
                            .items_center()
                            .text_size(px(13.))
                            .child(Input::new(&self.command).appearance(false).w_full()),
                    )
                    .child(buttons),
            )
            .child(
                div()
                    .mt(px(10.))
                    .px(px(8.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(note_color)
                    .child(note),
            )
    }

    fn page_header(&self, title: &'static str, cx: &mut Context<Self>, back: impl Fn(&mut Panel) + 'static) -> impl IntoElement {
        let c = self.colors;
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .pb(px(8.))
            .child(text_button("back", "Back", c, true, self.on(cx, back)))
            .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).child(title))
    }

    fn settings_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors;
        let Some(settings) = self.panel.settings() else {
            return div().id("settings");
        };
        let model = if self.panel.has_model() {
            self.panel.model_label().to_owned()
        } else {
            "None yet".to_owned()
        };
        let mut card = div()
            .rounded(px(12.))
            .bg(c.surface)
            .border_1()
            .border_color(c.border)
            .overflow_hidden()
            .child(
                div()
                    .id("model-row")
                    .hover(move |style| style.bg(c.muted))
                    .on_click(self.on(cx, Panel::open_model_from_settings))
                    .child(setting_row("Model", &model, "", c).child(div().text_size(px(12.)).text_color(c.primary_text).child("Change…"))),
            );
        let shortcut = &settings.shortcut;
        if shortcut.shown() {
            let mut row = setting_row("Shortcut", "Shows or hides opendive", shortcut.note(), c);
            if shortcut.offers_default() {
                row = row.child(text_button(
                    "default-shortcut",
                    "Use Default",
                    c,
                    true,
                    self.on(cx, |panel| {
                        if let Some(settings) = panel.settings_mut() {
                            settings.shortcut.use_default();
                        }
                    }),
                ));
            }
            if let Some(label) = shortcut.button() {
                row = row.child(button("shortcut", &label, false, true, c).on_click(self.on(cx, |panel| {
                    if let Some(settings) = panel.settings_mut() {
                        settings.shortcut.press();
                    }
                })));
            }
            card = card.child(rule(c)).child(row);
        }
        card = card.child(rule(c)).child(
            setting_row("Log", "Kept on this computer", &settings.log_problem, c)
                .child(button("open-logs", "Open", false, true, c).on_click(self.on(cx, Panel::open_logs))),
        );
        div()
            .id("settings")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(12.))
            .pt(px(8.))
            .pb(px(12.))
            .child(self.page_header("Settings", cx, Panel::back))
            .child(card)
    }

    fn model_page(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors;
        let Some(settings) = self.panel.model_settings() else {
            return div().id("model-settings");
        };
        let busy = settings.is_busy();
        let mut form = div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .rounded(px(12.))
            .bg(c.surface)
            .p(px(16.))
            .border_1()
            .border_color(c.border)
            .child(choice(
                "provider",
                &PROVIDERS,
                settings.provider(),
                busy,
                gpui_kit::relative(1.).into(),
                px(11.),
                c,
                cx,
                |panel, provider| {
                    if let Some(settings) = panel.model_settings_mut() {
                        settings.choose_provider(provider);
                    }
                },
            ));
        if settings.asks_address() {
            form = form.child(labelled("Address", field(&self.address, c)));
        }
        if let Some(program) = settings.program() {
            let mut said = div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .px(px(2.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(c.muted_foreground);
            for line in program.said {
                said = said.child(match line {
                    Said::Text(text) => div().child(text),
                    Said::Typed(typed) => div()
                        .rounded(px(7.))
                        .bg(c.muted)
                        .px(px(8.))
                        .py(px(4.))
                        .text_size(px(11.5))
                        .text_color(c.foreground)
                        .child(typed),
                    Said::Failed(why) => div().text_color(c.danger).child(why),
                });
            }
            let mut block = labelled(program.title, said);
            if program.check_again {
                block = block.child(
                    div()
                        .mt(px(10.))
                        .child(button("check-again", "Check again", false, true, c).on_click(self.on(cx, |panel| {
                            if let Some(settings) = panel.model_settings_mut() {
                                settings.check_again();
                            }
                        }))),
                );
            }
            form = form.child(block);
        } else if settings.asks_key() {
            let mut block = labelled("Key", field(&self.key, c));
            if let Some(hint) = settings.key_hint() {
                block = block.child(hint_line(hint, c));
            }
            form = form.child(block);
        }
        if settings.has_model() {
            let mut block = if settings.asks_address() {
                labelled("Model", field(&self.model_name, c))
            } else {
                labelled("Model", self.model_list(cx))
            };
            if settings.model_by_hand().is_some() {
                block = block.child(div().mt(px(8.)).child(field(&self.model_name, c)));
            }
            if let Some(hint) = settings.model_hint() {
                block = block.child(hint_line(hint, c));
            }
            form = form.child(block);
        }
        let ready = settings.ready();
        let mut actions = div()
            .pt(px(4.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(button("save", "Save", true, ready, c).when(ready, |save| save.on_click(self.on(cx, Panel::save_model))));
        if settings.can_forget() {
            actions = actions
                .child(button("forget", "Forget", false, !busy, c).when(!busy, |forget| forget.on_click(self.on(cx, Panel::forget_model))));
        }
        form = form.child(actions);
        let (note, failed) = settings.note();
        let mut page = div()
            .id("model-settings")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(12.))
            .pt(px(8.))
            .pb(px(12.))
            .child(self.page_header("Model", cx, Panel::leave_model_settings))
            .child(form)
            .child(
                div()
                    .mt(px(10.))
                    .px(px(8.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(if failed { c.danger } else { c.muted_foreground })
                    .child(note.to_owned()),
            );
        if let Some(spent) = settings.spent() {
            page = page.child(
                div()
                    .mt(px(4.))
                    .px(px(8.))
                    .text_size(px(12.))
                    .text_color(c.muted_foreground)
                    .child(spent),
            );
        }
        page
    }

    /// The list of models: the one chosen, and under it, while it is open, the others.
    fn model_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors;
        let Some(settings) = self.panel.model_settings() else {
            return div();
        };
        let picked = settings.picked();
        let choices = settings.choices();
        let shown = choices
            .iter()
            .find(|(value, _)| *value == picked)
            .map_or_else(|| picked.clone(), |(_, label)| label.clone());
        let busy = settings.is_busy();
        let mut list = div().flex().flex_col().child(
            field_box(c)
                .id("model-list")
                .justify_between()
                .when(!busy, |open| {
                    open.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.picking = !this.picking;
                        cx.notify();
                    }))
                })
                .child(div().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().child(shown))
                .child(div().text_color(c.muted_foreground).child("⌄")),
        );
        if self.picking {
            let mut options = div()
                .mt(px(4.))
                .rounded(px(9.))
                .bg(c.surface)
                .border_1()
                .border_color(c.border)
                .py(px(4.))
                .flex()
                .flex_col();
            for (value, label) in choices {
                let chosen = value == picked;
                let value_for_click = value.clone();
                options = options.child(
                    div()
                        .id(SharedString::from(format!("model-{value}")))
                        .px(px(12.))
                        .py(px(6.))
                        .text_size(px(13.))
                        .when(chosen, |option| option.font_weight(FontWeight::SEMIBOLD))
                        .hover(move |style| style.bg(c.muted))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            this.picking = false;
                            let value = value_for_click.clone();
                            this.act(window, cx, |panel| {
                                if let Some(settings) = panel.model_settings_mut() {
                                    settings.pick_model(&value);
                                }
                            });
                        }))
                        .child(if value == CUSTOM { "Custom".to_owned() } else { label }),
                );
            }
            list = list.child(options);
        }
        list
    }
}

impl Render for PanelView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors;
        let page: AnyElement = match self.panel.page() {
            Some(Page::Settings) => self.settings_page(cx).into_any_element(),
            Some(Page::Model) => self.model_page(cx).into_any_element(),
            None => self.main(cx).into_any_element(),
        };
        div()
            .id("panel")
            .size_full()
            .flex()
            .flex_col()
            .bg(c.ground)
            .text_color(c.foreground)
            .font_family(FONT)
            .text_size(px(13.))
            .capture_key_down(cx.listener(Self::key_down))
            .on_modifiers_changed(cx.listener(Self::modifiers_changed))
            .on_action(|_: &Minimize, window, _| window.minimize_window())
            .on_action(|_: &Zoom, window, _| window.zoom_window())
            .when(!cfg!(target_os = "macos"), |panel| panel.child(self.tool_bar(cx)))
            .child(page)
    }
}

// Pieces.

fn set(state: &Entity<InputState>, value: &str, window: &mut Window, cx: &mut Context<PanelView>) {
    if state.read(cx).value() != value {
        let value = value.to_owned();
        state.update(cx, |state, cx| state.set_value(value, window, cx));
    }
}

fn held(modifiers: gpui_kit::Modifiers) -> Held {
    Held {
        ctrl: modifiers.control,
        alt: modifiers.alt,
        shift: modifiers.shift,
        meta: modifiers.platform,
    }
}

fn area_of(bounds: gpui_kit::Bounds<Pixels>) -> Area {
    let number = |pixels: Pixels| f64::from(f32::from(pixels));
    Area {
        left: number(bounds.origin.x),
        top: number(bounds.origin.y),
        width: number(bounds.size.width),
        height: number(bounds.size.height),
    }
}

/// A button that is only its words, as in the system's own toolbars.
fn text_button(
    id: &'static str,
    label: &'static str,
    c: Colors,
    enabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let button = div()
        .id(id)
        .h(px(28.))
        .px(px(8.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .rounded(px(6.))
        .text_size(px(13.))
        .text_color(c.primary_text)
        .whitespace_nowrap()
        .child(label);
    if enabled {
        button.hover(move |style| style.bg(c.muted)).on_click(on_click)
    } else {
        button.opacity(0.4)
    }
}

/// A button: ink for the one main action in view, plain for the rest.
fn button(id: impl Into<SharedString>, label: &str, ink: bool, enabled: bool, c: Colors) -> Stateful<gpui_kit::Div> {
    let id: SharedString = id.into();
    let button = div()
        .id(id)
        .h(px(32.))
        .px(px(12.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .rounded(px(8.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(label.to_owned());
    let button = if ink {
        button
            .bg(c.ink)
            .text_color(c.ink_foreground)
            .when(enabled, |b| b.hover(move |style| style.bg(c.ink_hover)))
    } else {
        button
            .bg(c.surface)
            .text_color(c.foreground)
            .border_1()
            .border_color(c.border)
            .when(enabled, |b| b.hover(move |style| style.bg(c.muted)))
    };
    if enabled { button } else { button.opacity(0.5) }
}

/// A few choices side by side, with the picked one raised.
#[allow(clippy::too_many_arguments)]
fn choice<T: Copy + PartialEq + 'static>(
    id: &'static str,
    options: &[(T, &'static str)],
    value: T,
    disabled: bool,
    width: gpui_kit::Length,
    text: Pixels,
    c: Colors,
    cx: &mut Context<PanelView>,
    change: impl Fn(&mut Panel, T) + Clone + 'static,
) -> impl IntoElement {
    let mut group = div()
        .flex()
        .flex_shrink_0()
        .w(width)
        .p(px(3.))
        .gap(px(2.))
        .rounded(px(9.))
        .bg(c.muted)
        .when(disabled, |group| group.opacity(0.6));
    for (index, (option, label)) in options.iter().copied().enumerate() {
        let picked = option == value;
        let change = change.clone();
        let mut each = div()
            .id((id, index))
            .flex_1()
            .h(px(26.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(6.))
            .text_size(text)
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .child(label);
        each = if picked {
            each.bg(c.surface).text_color(c.foreground).shadow(raised(c))
        } else {
            each.text_color(c.muted_foreground)
        };
        if !disabled && !picked {
            each = each
                .hover(move |style| style.text_color(c.foreground))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.act(window, cx, |panel| change(panel, option))));
        }
        group = group.child(each);
    }
    group
}

fn row() -> gpui_kit::Div {
    div().flex().items_center().gap(px(10.)).px(px(8.)).py(px(4.)).text_size(px(12.5))
}

fn entry_line(entry: &Entry, c: Colors) -> impl IntoElement {
    match entry {
        Entry::Step(step) => {
            let spoken = is_spoken(&step.command);
            // Words for the person stand out: what it ended with, and what it asks.
            let color = match &step.command {
                Command::Done { .. } => c.success,
                Command::Ask { .. } => c.warning,
                _ => c.foreground,
            };
            let title = div()
                .min_w_0()
                .flex_1()
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .child(step_title(&step.command));
            let mut line = row().child(if spoken {
                title
            } else {
                title.overflow_hidden().whitespace_nowrap().text_ellipsis()
            });
            let place = step_place(step);
            if !place.is_empty() {
                line = line.child(div().text_size(px(11.)).text_color(c.muted_foreground).child(place));
            }
            if !spoken {
                let done = div().w(px(44.)).flex().justify_end().text_size(px(11.));
                line = line.child(if step.performed {
                    done.font_weight(FontWeight::MEDIUM).text_color(c.success).child("Done")
                } else {
                    done.text_color(c.muted_foreground).child("Shown")
                });
            }
            line
        }
        Entry::Asked(text) => row().child(
            div()
                .min_w_0()
                .flex_1()
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.warning)
                .child(text.clone()),
        ),
        // The person's own words: what the steps under them are for.
        Entry::Said(text) => row().child(
            div()
                .min_w_0()
                .flex_1()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c.primary_text)
                .child(text.clone()),
        ),
        Entry::Spent(text) => row().child(div().min_w_0().flex_1().text_color(c.muted_foreground).child(text.clone())),
        Entry::Note { text, about } => {
            let mut words = div()
                .min_w_0()
                .flex_1()
                .text_color(c.muted_foreground)
                .child(div().overflow_hidden().whitespace_nowrap().text_ellipsis().child(text.clone()));
            if let Some(about) = about {
                words = words.child(
                    div()
                        .text_size(px(11.5))
                        .line_height(px(15.))
                        .text_color(c.ink_quiet)
                        .child(about.clone()),
                );
            }
            row().child(words)
        }
    }
}

/// Where the last step pointed, marked on the picture. It lands again at each new place.
fn aim_mark(aim: Spot, c: Colors) -> impl IntoElement {
    let left = gpui_kit::relative(aim.x as f32);
    let top = gpui_kit::relative(aim.y as f32);
    div().absolute().left(left).top(top).child(
        div()
            .absolute()
            .left(px(-7.))
            .top(px(-7.))
            .size(px(14.))
            .rounded_full()
            .border_2()
            .border_color(Hsla::white())
            .bg(c.primary)
            .shadow(vec![BoxShadow::new(px(0.), px(2.), Hsla::black().opacity(0.3)).blur_radius(px(6.))])
            .with_animation(
                SharedString::from(format!("aim-{}-{}", aim.x, aim.y)),
                Animation::new(Duration::from_millis(520)),
                |mark, delta| mark.opacity(delta),
            ),
    )
}

/// One setting in the list: its name, a few words about it, what changes it, and what went wrong.
fn setting_row(name: &str, about: &str, problem: &str, c: Colors) -> gpui_kit::Div {
    let mut words = div()
        .min_w_0()
        .flex_1()
        .child(div().text_size(px(12.)).font_weight(FontWeight::MEDIUM).child(name.to_owned()))
        .child(
            div()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(11.5))
                .text_color(c.muted_foreground)
                .child(about.to_owned()),
        );
    if !problem.is_empty() {
        words = words.child(
            div()
                .mt(px(6.))
                .text_size(px(11.5))
                .line_height(px(15.))
                .text_color(c.danger)
                .child(problem.to_owned()),
        );
    }
    div()
        .px(px(16.))
        .py(px(12.))
        .min_h(px(32.))
        .flex()
        .items_center()
        .gap(px(6.))
        .child(words)
}

fn rule(c: Colors) -> impl IntoElement {
    div().h(px(1.)).w_full().bg(c.border)
}

fn labelled(label: &'static str, field: impl IntoElement) -> gpui_kit::Div {
    div()
        .child(
            div()
                .mb(px(6.))
                .px(px(2.))
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .child(label),
        )
        .child(field)
}

fn hint_line(hint: impl Into<SharedString>, c: Colors) -> impl IntoElement {
    div()
        .mt(px(6.))
        .px(px(2.))
        .text_size(px(11.5))
        .text_color(c.muted_foreground)
        .child(hint.into())
}

fn field_box(c: Colors) -> gpui_kit::Div {
    div()
        .h(px(36.))
        .w_full()
        .px(px(12.))
        .flex()
        .items_center()
        .rounded(px(9.))
        .bg(c.muted)
        .border_1()
        .border_color(c.border)
        .text_size(px(13.))
}

fn field(state: &Entity<InputState>, c: Colors) -> impl IntoElement {
    field_box(c).child(Input::new(state).appearance(false).w_full())
}

/// The picked one of a few choices stands a little above the rest.
fn raised(c: Colors) -> Vec<BoxShadow> {
    let shade = if c.dark { 0.4 } else { 0.12 };
    vec![BoxShadow::new(px(0.), px(1.), Hsla::black().opacity(shade)).blur_radius(px(2.))]
}
