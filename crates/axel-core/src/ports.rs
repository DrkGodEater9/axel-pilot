//! What the assistant needs from the computer. Each platform implements these.

use std::time::Duration;

use crate::catalog::App;

/// Part of the screen where a control is looked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    #[default]
    Window,
    Taskbar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideOutcome {
    Clicked,
    Cancelled,
    TimedOut,
    NotFound,
}

pub trait Desktop {
    /// Opens a catalog program or a web address. Returns `false` if Windows could not.
    fn open(&mut self, target: &str) -> bool;

    /// Whether the program has a window on screen, waiting up to `patience` for it.
    fn wait_open(&mut self, app: &App, patience: Duration) -> bool;
}

pub trait Guide {
    /// Looks for a control matching any of `names` for up to `search`, highlights
    /// it and waits for the click. Also reports `Clicked` if the person got the
    /// same result another way, such as with the Windows key.
    fn point_and_wait(&mut self, names: &[String], place: Place, search: Duration) -> GuideOutcome;
}

pub trait Speaker {
    fn say(&mut self, text: &str);
}
