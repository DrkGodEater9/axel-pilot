//! What the assistant needs from the computer. Each platform implements these.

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
}

pub trait Guide {
    /// Highlights the first control matching any of `names` and waits for the click.
    fn point_and_wait(&mut self, names: &[String], place: Place) -> GuideOutcome;
}

pub trait Speaker {
    fn say(&mut self, text: &str);
}
