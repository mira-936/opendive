//! The icon in the tray, or in the menu bar on macOS. A press shows or hides the panel, and its
//! menu does the rest when the shortcut is taken or the panel is hidden.

use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::log;
use crate::system::{Choice, Signal, Signals};

const SHOW: &str = "show";
const STOP: &str = "stop";
const SETTINGS: &str = "settings";
const QUIT: &str = "quit";

/// The icon, held for as long as it is shown.
pub struct TrayMenu {
    _icon: TrayIcon,
    stop: MenuItem,
    settings: MenuItem,
}

impl TrayMenu {
    /// Puts the icon up. What is pressed goes to `signals`. Nothing when the system has no tray: the
    /// panel and the shortcut are still there.
    pub fn open(signals: &Signals) -> Option<Self> {
        let item = |id: &str, text: &str, enabled| MenuItem::with_id(id, text, enabled, None);
        let stop = item(STOP, "Stop", false);
        let settings = item(SETTINGS, "Settings", true);
        let built = Menu::with_items(&[&item(SHOW, "Show", true), &stop, &settings, &item(QUIT, "Quit", true)])
            .map_err(|error| error.to_string())
            .and_then(|menu| {
                let icon = icon().ok_or("its picture could not be read")?;
                TrayIconBuilder::new()
                    .with_tooltip("Opendive")
                    .with_menu(Box::new(menu))
                    .with_menu_on_left_click(false)
                    .with_icon(icon)
                    // macOS colours it as the menu bar's other icons are, light or dark.
                    .with_icon_as_template(cfg!(target_os = "macos"))
                    .build()
                    .map_err(|error| error.to_string())
            });
        let icon = match built {
            Ok(icon) => icon,
            Err(error) => {
                log::write(&format!("the tray icon could not be shown: {error}"));
                return None;
            }
        };
        let menu_signals = signals.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let choice = match event.id().as_ref() {
                SHOW => Choice::Show,
                STOP => Choice::Stop,
                SETTINGS => Choice::Settings,
                QUIT => Choice::Quit,
                _ => return,
            };
            menu_signals.send(Signal::Choose(choice));
        }));
        let icon_signals = signals.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                icon_signals.send(Signal::Choose(Choice::Toggle));
            }
        }));
        Some(Self {
            _icon: icon,
            stop,
            settings,
        })
    }

    /// A goal started or ended. Only while one is worked on is there something to stop, and only the
    /// rest of the time can the settings be changed.
    pub fn working(&self, working: bool) {
        self.stop.set_enabled(working);
        self.settings.set_enabled(!working);
    }
}

/// The app's own icon, drawn twice as finely for screens that show it so. On macOS it is a template:
/// one colour, which the menu bar fills in. Windows shows the app's icon in colour.
fn icon() -> Option<Icon> {
    let bytes: &[u8] = if cfg!(target_os = "macos") {
        include_bytes!("../icons/tray-template@2x.png")
    } else {
        include_bytes!("../icons/tray@2x.png")
    };
    let picture = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = picture.dimensions();
    Icon::from_rgba(picture.into_raw(), width, height).ok()
}
