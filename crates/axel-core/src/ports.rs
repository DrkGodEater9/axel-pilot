//! What the assistant needs from the computer. Each platform implements these.

use std::time::Duration;

use crate::brain::Turn;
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

    /// Programs in the Start menu, as `(name, what to open)`.
    fn installed(&mut self) -> Vec<(String, String)>;

    /// Waits up to `patience` for the program to show a window. `Clicked` means
    /// it is on screen, however the person opened it.
    fn wait_open(&mut self, app: &App, patience: Duration) -> GuideOutcome;
}

pub trait Guide {
    /// Looks for a control matching any of `names` for up to `search`, highlights
    /// it and waits for the click. Also reports `Clicked` if the person got the
    /// same result another way, such as with the Windows key.
    fn point_and_wait(&mut self, names: &[String], place: Place, search: Duration) -> GuideOutcome;
}

pub trait Screen {
    /// Names of the buttons and menus the person can see right now.
    fn visible_buttons(&mut self) -> Vec<String>;

    /// Whether the person asked to stop what is being done.
    fn cancelled(&self) -> bool {
        false
    }
}

/// A language model reached with the person's own key.
pub trait Model {
    /// Whether the person has set it up.
    fn ready(&self) -> bool;

    fn complete(&mut self, system: &str, turns: &[Turn]) -> Result<String, String>;
}

pub trait Speaker {
    fn say(&mut self, text: &str);
}
