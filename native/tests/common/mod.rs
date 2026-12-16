//! The panel on a fake computer, for tests: what a person does, and everything the computer
//! answered, told to the panel in order before the test looks.

#![allow(dead_code)]

use std::rc::Rc;

use opendive_core::{Ending, Mode};
use opendive_native::desktop::{Desktop, Opening, Progress, Spent};
use opendive_native::fakes::FakeDesktop;
use opendive_native::model_settings::ModelSettings;
use opendive_native::panel::Panel;
use opendive_native::shortcut::KeyPress;

pub const DRY_RUN: &str = "Dry-run shows where it would act. Nothing is clicked or typed.";

pub struct Window {
    pub desktop: Rc<FakeDesktop>,
    pub panel: Panel,
}

/// Opens the panel on `desktop`, and lets it hear its first answers.
pub fn start(desktop: FakeDesktop) -> Window {
    let desktop = Rc::new(desktop);
    let shared: Rc<dyn Desktop> = desktop.clone();
    let panel = Panel::new(shared, false);
    let mut window = Window { desktop, panel };
    window.settle();
    window
}

/// The panel on a fake computer as it comes.
pub fn open() -> Window {
    start(FakeDesktop::default())
}

impl Window {
    /// Tells the panel everything the computer has answered so far.
    pub fn settle(&mut self) {
        while let Some(message) = self.desktop.next_message() {
            self.panel.receive(message);
        }
    }

    pub fn sent(&self, prefix: &str) -> Vec<String> {
        self.desktop.sent(prefix)
    }

    pub fn requests(&self) -> Vec<String> {
        self.desktop.requests.borrow().clone()
    }

    /// Writes in the box.
    pub fn type_line(&mut self, line: &str) {
        self.panel.type_line(line);
    }

    /// Writes in the box and sends it.
    pub fn run(&mut self, line: &str) {
        self.panel.type_line(line);
        self.submit();
    }

    pub fn submit(&mut self) {
        self.panel.submit();
        self.settle();
    }

    pub fn look(&mut self) {
        self.panel.look();
        self.settle();
    }

    pub fn change_mode(&mut self, mode: Mode) {
        self.panel.change_mode(mode);
        self.settle();
    }

    pub fn tell(&mut self, progress: Progress) {
        self.desktop.tell(progress);
        self.settle();
    }

    pub fn asking(&mut self, turn: usize) {
        self.tell(Progress::Asking { turn, esc: true });
    }

    pub fn finish(&mut self, ending: Ending) {
        self.desktop.finish(ending);
        self.settle();
    }

    pub fn fail(&mut self, reason: &str) {
        self.desktop.fail(reason);
        self.settle();
    }

    pub fn say(&mut self, words: &str) {
        self.desktop.say(words);
        self.settle();
    }

    pub fn opened(&mut self, opening: Opening) {
        self.desktop.open(opening);
        self.settle();
    }

    /// What it cost, in cents, and everything spent so far.
    pub fn pay(&mut self, cents: f64, all: f64) {
        self.tell(Progress::Spent {
            spent: Spent {
                dollars: cents / 100.0,
                tokens: 0,
            },
            total: Spent {
                dollars: all / 100.0,
                tokens: 0,
            },
        });
    }

    pub fn press_talk(&mut self) {
        self.panel.press_talk();
        self.settle();
    }

    pub fn press_yes(&mut self) {
        self.panel.press_yes();
        self.settle();
    }

    pub fn press_no(&mut self) {
        self.panel.press_no();
        self.settle();
    }

    pub fn press_stop(&mut self) {
        self.panel.press_stop();
        self.settle();
    }

    pub fn key_down(&mut self, press: &KeyPress) {
        self.panel.key_down(press);
        self.settle();
    }

    pub fn note(&self) -> String {
        self.panel.note().0
    }

    pub fn alert(&self) -> bool {
        self.panel.note().1
    }

    pub fn list(&self) -> Vec<String> {
        self.panel.list()
    }

    pub fn line(&self) -> String {
        self.panel.line().to_owned()
    }

    /// The model settings, while they are open.
    pub fn model_page(&self) -> &ModelSettings {
        self.panel.model_settings().expect("the model settings are open")
    }

    /// Does something on the model settings, and lets the panel hear what came of it.
    pub fn on_model_page(&mut self, work: impl FnOnce(&mut ModelSettings)) {
        work(self.panel.model_settings_mut().expect("the model settings are open"));
        self.settle();
    }

    pub fn press_model(&mut self) {
        self.panel.press_model();
        self.settle();
    }

    pub fn save_model(&mut self) {
        self.panel.save_model();
        self.settle();
    }
}

/// Ctrl+Space, pressed.
pub fn ctrl_space() -> KeyPress {
    KeyPress {
        code: "Space".to_owned(),
        key: " ".to_owned(),
        ctrl: true,
        ..KeyPress::default()
    }
}

pub fn strings(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|line| (*line).to_owned()).collect()
}
