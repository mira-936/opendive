//! The system's controls, drawn as the system draws them, from [`Style`]: push buttons, a segmented
//! control, pop-up buttons, text fields, links, a back button and boxes of settings.
//!
//! On macOS they answer a press and not the pointer passing over them, and take the keyboard by Tab
//! only when Keyboard Navigation is on, as AppKit's do. On Windows they light up under the pointer and
//! always take the keyboard, as WinUI's do. Each is named to assistive technology by its role and its
//! words, and a press by the keyboard or by VoiceOver presses it as a click does.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::{ObservedElement, TestSupportExt};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Sizable, Size};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, BoxShadow, ClickEvent, Div, ElementId, Entity, FocusHandle, Hsla, Pixels, Role, SharedString, Stateful,
    StyleRefinement, Toggled, Window, canvas, div, px,
};

use crate::ui::symbols::{Symbol, Symbols};
use crate::ui::theme::{Platform, Style};

/// What a click does.
pub type Listener = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Where a control was drawn, kept as it is drawn, for a menu that opens over it.
pub type Area = Rc<Cell<Option<Bounds<Pixels>>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Plain,
    /// The one main action in view: the accent colour, and Return.
    Default,
    /// Something that is on and can be stopped, as the microphone: red.
    Live,
}

/// The ring around what has the keyboard: one of the focus colour on macOS, and on Windows two, the
/// outer in the text colour and the inner in the window's.
fn ring(s: Style) -> impl FnOnce(StyleRefinement) -> StyleRefinement {
    move |style| {
        let outer = BoxShadow::new(px(0.), px(0.), s.c.focus).spread_radius(px(s.m.ring + 1.));
        let shadows = match s.platform {
            Platform::Mac => vec![BoxShadow::new(px(0.), px(0.), s.c.focus).spread_radius(px(s.m.ring))],
            Platform::Windows => vec![outer, BoxShadow::new(px(0.), px(0.), s.c.focus_inner).spread_radius(px(1.))],
        };
        style.shadow(shadows)
    }
}

/// Takes the keyboard by Tab where the system's controls do, with the ring when it has it.
fn focusable(element: Control, focus: Option<&FocusHandle>, s: Style) -> Control {
    match focus {
        Some(handle) if s.keyboard => element.track_focus(&handle.clone().tab_stop(true)).focus_visible(ring(s)),
        _ => element,
    }
}

/// A control as the panel builds it. Tests built with the kit's test support find it by its id, and
/// read its role, name and place; in the app it is the plain element.
pub type Control = ObservedElement<Stateful<Div>>;

/// The plate every push button, pop-up button and segment sits on.
fn plate(id: ElementId, s: Style) -> Control {
    div()
        .id(id)
        .test_support()
        .h(px(s.m.control))
        .flex()
        .flex_shrink_0()
        .items_center()
        .rounded(px(s.m.radius))
        .text_size(px(s.m.body))
        .whitespace_nowrap()
        .when(s.c.contrast || s.platform == Platform::Windows, |plate| {
            plate.border_1().border_color(s.c.control_edge)
        })
}

/// A push button. A disabled one is drawn faint and takes no press.
pub fn push_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: Kind,
    enabled: bool,
    s: Style,
    focus: Option<&FocusHandle>,
) -> Control {
    button(id.into(), label.into(), None, kind, enabled, s, focus)
}

/// A push button with the system's mark before its words, as Run and Talk have.
#[allow(clippy::too_many_arguments)]
pub fn marked_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    mark: Symbol,
    kind: Kind,
    enabled: bool,
    s: Style,
    focus: Option<&FocusHandle>,
    symbols: &Symbols,
    window: &Window,
) -> Control {
    button(id.into(), label.into(), Some((mark, symbols, window)), kind, enabled, s, focus)
}

fn button(
    id: ElementId,
    label: SharedString,
    mark: Option<(Symbol, &Symbols, &Window)>,
    kind: Kind,
    enabled: bool,
    s: Style,
    focus: Option<&FocusHandle>,
) -> Control {
    let c = s.c;
    let (fill, hover, pressed, text) = match kind {
        Kind::Plain => (c.control, c.control_hover, c.control_pressed, c.label),
        Kind::Default => (c.accent, c.accent_hover, c.accent_pressed, c.on_accent),
        Kind::Live => (c.danger, c.danger.opacity(0.9), c.danger.opacity(0.8), Hsla::white()),
    };
    let ink = if enabled { text } else { c.tertiary };
    // A mark is the size of the words beside it on macOS, and 16 pixels on Windows, as Fluent's are.
    let (size, gap) = match s.platform {
        Platform::Mac => (s.m.body - 1., 4.),
        Platform::Windows => (16., 8.),
    };
    let button = plate(id, s)
        .px(px(s.m.pad))
        .justify_center()
        .gap(px(gap))
        .role(Role::Button)
        .aria_label(label.clone())
        .when_some(mark, |button, (mark, symbols, window)| {
            button.child(symbols.draw(mark, size, 0., ink, window))
        })
        .child(label);
    if !enabled {
        return button.bg(c.control.opacity(0.5)).text_color(ink);
    }
    let button = button
        .bg(fill)
        .text_color(text)
        .when(kind != Kind::Plain, |button| button.border_color(fill))
        .when(s.m.hover, |button| button.hover(move |style| style.bg(hover)))
        .active(move |style| style.bg(pressed));
    focusable(button, focus, s)
}

/// A few choices side by side, one of them picked. Each part is as wide as the others. `focus` and
/// `change` have one of each for every choice, in order.
#[allow(clippy::too_many_arguments)]
pub fn segmented<T: Copy + PartialEq + 'static>(
    id: &'static str,
    label: &'static str,
    options: &[(T, &'static str)],
    value: T,
    enabled: bool,
    width: f32,
    s: Style,
    focus: Vec<Option<FocusHandle>>,
    mut change: Vec<Listener>,
) -> Control {
    let c = s.c;
    let mut group = plate(id.into(), s)
        .w(px(width))
        .bg(c.control)
        .role(Role::RadioGroup)
        .aria_label(label)
        .when(!enabled, |group| group.opacity(0.5));
    let picked_at = options.iter().position(|(option, _)| *option == value);
    change.truncate(options.len());
    let mut change = change.into_iter();
    for (index, (option, words)) in options.iter().copied().enumerate() {
        let pressed = change.next();
        let picked = option == value;
        // A line between two parts that are not picked, as AppKit draws it.
        if index > 0 && !picked && picked_at != Some(index - 1) && s.platform == Platform::Mac {
            group = group.child(div().w(px(1.)).h(px(s.m.control * 0.5)).bg(c.separator));
        }
        let part = div()
            .id((id, index))
            .test_support()
            .flex_1()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(s.m.radius))
            .role(Role::RadioButton)
            .aria_label(words)
            .aria_toggled(if picked { Toggled::True } else { Toggled::False })
            .aria_selected(picked)
            .child(words);
        let part = match (picked, s.platform) {
            (true, Platform::Mac) => part.bg(c.accent).text_color(c.on_accent),
            // WinUI marks the picked one with a raised plate and a short bar of the accent under it.
            (true, Platform::Windows) => part.relative().bg(c.control_hover).text_color(c.label).child(
                div()
                    .absolute()
                    .bottom(px(3.))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(div().w(px(16.)).h(px(3.)).rounded_full().bg(c.accent)),
            ),
            (false, Platform::Mac) => part.text_color(c.label),
            (false, Platform::Windows) => part.text_color(c.secondary),
        };
        let part = if let (true, false, Some(pressed)) = (enabled, picked, pressed) {
            focusable(
                part.when(s.m.hover, |part| part.hover(move |style| style.bg(c.control_hover)))
                    .active(move |style| style.bg(c.control_pressed))
                    .on_click(pressed),
                focus.get(index).and_then(Option::as_ref),
                s,
            )
        } else {
            part
        };
        group = group.child(part);
    }
    group
}

/// A pop-up button: what is chosen, and the mark that a menu of the others opens from it. Where it
/// was drawn is kept in `area`, for the menu.
#[allow(clippy::too_many_arguments)]
pub fn pop_up_button(
    id: &'static str,
    label: &'static str,
    shown: impl Into<SharedString>,
    enabled: bool,
    s: Style,
    focus: Option<&FocusHandle>,
    area: &Area,
    symbols: &Symbols,
    window: &Window,
) -> Control {
    let c = s.c;
    let shown: SharedString = shown.into();
    let text = if enabled { c.label } else { c.tertiary };
    let mark = match s.platform {
        Platform::Mac => symbols.draw(Symbol::PopUp, 9., 0.3, text, window),
        Platform::Windows => symbols.draw(Symbol::PopUp, 12., 0., c.secondary, window),
    };
    let area = area.clone();
    let button = plate(id.into(), s)
        .relative()
        .min_w_0()
        .gap(px(8.))
        .pl(px(s.m.pad))
        .pr(px(if s.platform == Platform::Mac { 7. } else { 11. }))
        .justify_between()
        .bg(if enabled { c.control } else { c.control.opacity(0.5) })
        .text_color(text)
        .role(Role::ComboBox)
        .aria_label(label)
        .aria_expanded(false)
        .aria_description(shown.clone())
        .child(
            canvas(move |bounds, _, _| area.set(Some(bounds)), |_, _, _, _| {})
                .absolute()
                .size_full(),
        )
        .child(div().min_w_0().overflow_hidden().text_ellipsis().child(shown))
        .child(mark);
    if !enabled {
        return button;
    }
    let button = button
        .when(s.m.hover, |button| button.hover(move |style| style.bg(c.control_hover)))
        .active(move |style| style.bg(c.control_pressed));
    focusable(button, focus, s)
}

/// A field to write in, named `label` to assistive technology.
pub fn text_field(state: &Entity<InputState>, label: &'static str, focused: bool, s: Style) -> Div {
    let c = s.c;
    let field = div()
        .relative()
        .h(px(s.m.field))
        .w_full()
        .min_w_0()
        // The kit's own inset is 4 at its smallest; with this the words start where the system's do:
        // 6 points in on macOS, 11 on Windows.
        .px(px(if s.platform == Platform::Mac { 2. } else { 7. }))
        .flex()
        .items_center()
        .rounded(px(s.m.radius))
        .bg(c.field)
        .border_1()
        .border_color(c.field_edge)
        .text_size(px(s.m.body))
        .child(
            Input::new(state)
                .appearance(false)
                .with_size(Size::XSmall)
                .text_size(px(s.m.body))
                .aria_label(label)
                .w_full(),
        );
    if !focused {
        return field;
    }
    match s.platform {
        Platform::Mac => field.shadow(vec![BoxShadow::new(px(0.), px(0.), c.focus).spread_radius(px(s.m.ring))]),
        // WinUI marks the field that has the keyboard with the accent along its bottom edge.
        Platform::Windows => field.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(-1.))
                .h(px(2.))
                .rounded_b(px(s.m.radius))
                .bg(c.accent),
        ),
    }
}

/// Words that open something, in the link colour.
pub fn link(id: &'static str, label: impl Into<SharedString>, s: Style, focus: Option<&FocusHandle>) -> Control {
    let label: SharedString = label.into();
    let element = div()
        .id(id)
        .test_support()
        .h(px(s.m.control))
        .flex()
        .items_center()
        .whitespace_nowrap()
        .text_size(px(s.m.body))
        .text_color(s.c.link)
        .role(Role::Link)
        .aria_label(label.clone())
        .when(s.m.hover, |element| element.hover(|style| style.underline()))
        .active(|style| style.opacity(0.7))
        .child(label);
    focusable(element, focus, s)
}

/// Words that are a button without a plate, as a toolbar's are: quiet until pressed.
pub fn quiet_button(id: &'static str, label: impl Into<SharedString>, s: Style, focus: Option<&FocusHandle>) -> Control {
    let label: SharedString = label.into();
    let c = s.c;
    let element = div()
        .id(id)
        .test_support()
        .h(px(s.m.control))
        .min_w_0()
        .px(px(6.))
        .flex()
        .items_center()
        .rounded(px(s.m.radius))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_size(px(s.m.small))
        .text_color(c.secondary)
        .role(Role::Button)
        .aria_label(label.clone())
        .when(s.m.hover, |element| element.hover(move |style| style.bg(c.control_hover)))
        .active(move |style| style.text_color(c.label))
        .child(label);
    focusable(element, focus, s)
}

/// Back to the page this one was opened from: the system's back mark, named "Back".
pub fn back_button(s: Style, focus: Option<&FocusHandle>, symbols: &Symbols, window: &Window) -> Control {
    let c = s.c;
    let button = div()
        .id("back")
        .test_support()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(px(s.m.radius))
        .role(Role::Button)
        .aria_label("Back")
        .aria_keyshortcuts(if s.platform == Platform::Mac {
            "Escape Meta+["
        } else {
            "Escape Alt+ArrowLeft"
        });
    let button = match s.platform {
        Platform::Mac => button
            .size(px(s.m.control + 4.))
            .bg(c.control)
            .when(c.contrast, |button| button.border_1().border_color(c.control_edge))
            .active(move |style| style.bg(c.control_pressed))
            .child(symbols.draw(Symbol::Back, s.m.body, 0.3, c.label, window)),
        // WinUI's back button: no plate until the pointer is over it.
        Platform::Windows => button
            .w(px(40.))
            .h(px(s.m.control))
            .hover(move |style| style.bg(c.control_hover))
            .active(move |style| style.bg(c.control_pressed))
            .child(symbols.draw(Symbol::Back, 16., 0., c.label, window)),
    };
    focusable(button, focus, s)
}

/// A box of settings.
pub fn group(s: Style) -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(s.m.group_radius))
        .bg(s.c.group)
        .when(s.platform == Platform::Windows || s.c.contrast, |group| {
            group.border_1().border_color(s.c.group_edge)
        })
}

/// The line between two rows of a box, from where the words start.
pub fn rule(s: Style) -> impl IntoElement {
    div().h(px(1.)).mx(px(12.)).bg(s.c.separator)
}

/// A row of a box: its name, with a few words about it under, and its controls at the end.
pub fn row(name: impl Into<SharedString>, about: Option<SharedString>, s: Style) -> Div {
    let mut words = div()
        .min_w_0()
        .flex_1()
        .flex()
        .flex_col()
        .child(div().text_size(px(s.m.body)).child(name.into()));
    if let Some(about) = about {
        words = words.child(div().text_size(px(s.m.small)).text_color(s.c.secondary).child(about));
    }
    div()
        .min_h(px(s.m.control + 16.))
        .px(px(12.))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(words)
}

/// Words under a control, about it.
pub fn note(text: impl Into<SharedString>, color: Hsla, s: Style) -> Div {
    div()
        .text_size(px(s.m.small))
        .line_height(px(s.m.small + 4.))
        .text_color(color)
        .child(text.into())
}

/// A page's title.
pub fn title(text: &'static str, s: Style) -> AnyElement {
    div()
        .id("title")
        .test_support()
        .role(Role::Heading)
        .aria_level(1)
        .aria_label(text)
        .text_size(px(s.m.title))
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .child(text)
        .into_any_element()
}
