//! The app's menus on macOS, where every app has them: Settings and Quit in the app's own menu, the
//! usual Edit menu for the fields, and the Window menu. Windows has none: the same is in the panel
//! and the tray icon there.

use gpui_kit::component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
use gpui_kit::{Action, App, KeyBinding, Menu, MenuItem, OsAction, SystemMenuType};

use crate::system::{Choice, Signal, Signals};

gpui_kit::actions!(
    opendive,
    [
        /// Shows the panel with its settings open.
        OpenSettings,
        /// Opens the account page, where the newer version is.
        GetUpdate,
        Quit,
        Hide,
        HideOthers,
        ShowAll,
        Minimize,
        Zoom,
        CloseWindow,
    ]
);

/// Takes the menus' actions and their keys. What they ask for goes to `signals`, as the tray's does.
pub fn start(signals: &Signals, cx: &mut App) {
    choose::<OpenSettings>(signals, Choice::Settings, cx);
    choose::<GetUpdate>(signals, Choice::Update, cx);
    // Closing the panel ends the app, and with it whatever it was doing.
    choose::<Quit>(signals, Choice::Quit, cx);
    choose::<CloseWindow>(signals, Choice::Quit, cx);
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.bind_keys([
        KeyBinding::new("cmd-,", OpenSettings, None),
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("alt-cmd-h", HideOthers, None),
        KeyBinding::new("cmd-m", Minimize, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
    ]);
    set(None, cx);
}

fn choose<A: Action>(signals: &Signals, choice: Choice, cx: &mut App) {
    let signals = signals.clone();
    cx.on_action(move |_: &A, _| signals.send(Signal::Choose(choice)));
}

/// Puts the menus up, with the newer version in the app's menu once there is one.
pub fn set(newer: Option<&str>, cx: &mut App) {
    let mut app = vec![MenuItem::action("Settings…", OpenSettings), MenuItem::separator()];
    if let Some(newer) = newer {
        app.push(MenuItem::action(format!("Get opendive {newer}…"), GetUpdate));
        app.push(MenuItem::separator());
    }
    app.extend([
        MenuItem::os_submenu("Services", SystemMenuType::Services),
        MenuItem::separator(),
        MenuItem::action("Hide opendive", Hide),
        MenuItem::action("Hide Others", HideOthers),
        MenuItem::action("Show All", ShowAll),
        MenuItem::separator(),
        MenuItem::action("Quit opendive", Quit),
    ]);
    cx.set_menus([
        Menu {
            name: "opendive".into(),
            items: app,
            disabled: false,
        },
        Menu {
            name: "Edit".into(),
            items: vec![
                MenuItem::os_action("Undo", Undo, OsAction::Undo),
                MenuItem::os_action("Redo", Redo, OsAction::Redo),
                MenuItem::separator(),
                MenuItem::os_action("Cut", Cut, OsAction::Cut),
                MenuItem::os_action("Copy", Copy, OsAction::Copy),
                MenuItem::os_action("Paste", Paste, OsAction::Paste),
                MenuItem::os_action("Select All", SelectAll, OsAction::SelectAll),
            ],
            disabled: false,
        },
        Menu {
            name: "Window".into(),
            items: vec![
                MenuItem::action("Minimize", Minimize),
                MenuItem::action("Zoom", Zoom),
                MenuItem::separator(),
                MenuItem::action("Close", CloseWindow),
            ],
            disabled: false,
        },
    ]);
}
