//! The pointer opendive draws over the screen, with a caption saying what it is doing. It flies to
//! where each step acts, rings when a click really happened, and fades when there is nothing to show.

use std::time::{Duration, Instant};

use opendive_core::{Command, Spot, Step};

use crate::steps::step_title;

/// How long the companion stays after the last step.
pub const REST_AFTER: Duration = Duration::from_secs(4);

/// Past these fractions of the screen, the caption moves to the pointer's other side.
const FLIP_ACROSS: f64 = 0.72;
const FLIP_DOWN: f64 = 0.86;

/// Said under the caption of a step that was only shown.
pub const DRY_RUN: &str = "Dry-run: nothing was touched";

/// Which side of the pointer the caption is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
}

pub struct Companion {
    rest_after: Duration,
    step: Option<Step>,
    /// Where it is. A step with no place, such as typing or waiting, leaves it where it was.
    place: Spot,
    /// Until when it is in sight.
    awake_until: Option<Instant>,
    /// How many clicks really happened: it rings once for each.
    rings: u64,
}

impl Default for Companion {
    fn default() -> Self {
        Self::new(REST_AFTER)
    }
}

impl Companion {
    pub fn new(rest_after: Duration) -> Self {
        Self {
            rest_after,
            step: None,
            place: Spot { x: 0.5, y: 0.55 },
            awake_until: None,
            rings: 0,
        }
    }

    /// A step was planned or done, at `now`. Each step starts the wait again.
    pub fn step(&mut self, step: Step, now: Instant) {
        if let Some(spot) = step.spot {
            self.place = spot;
        }
        if step.performed && matches!(step.command, Command::Click { .. }) {
            self.rings += 1;
        }
        self.step = Some(step);
        self.awake_until = Some(now + self.rest_after);
    }

    /// Whether it is in sight at `now`.
    pub fn awake(&self, now: Instant) -> bool {
        self.awake_until.is_some_and(|until| now < until)
    }

    /// When it goes out of sight, while it is in sight.
    pub fn rests_at(&self) -> Option<Instant> {
        self.awake_until
    }

    /// Where it is, as fractions of the screen's width and height.
    pub fn place(&self) -> Spot {
        self.place
    }

    /// Near the right edge the caption goes to the pointer's left, to stay on the screen.
    pub fn side(&self) -> Side {
        if self.place.x > FLIP_ACROSS { Side::Left } else { Side::Right }
    }

    /// Near the bottom edge the caption rises above the pointer.
    pub fn rises(&self) -> bool {
        self.place.y > FLIP_DOWN
    }

    /// How many times it has rung, so a new ring can be told from the last.
    pub fn rings(&self) -> u64 {
        self.rings
    }

    /// What the step is, and whether it was only shown, once there is a step.
    pub fn caption(&self) -> Option<(String, Option<&'static str>)> {
        let step = self.step.as_ref()?;
        Some((step_title(&step.command), (!step.performed).then_some(DRY_RUN)))
    }
}
