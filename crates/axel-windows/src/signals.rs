//! State shared by the window, the microphone and the assistant.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Signals {
    /// The person said "pare".
    pub cancel: AtomicBool,
    /// A new request: its first sentence cuts off older speech.
    pub interrupt: AtomicBool,
    /// Duration of the last button search, to measure slow PCs.
    pub search_ms: AtomicU64,
    deaf_until: Mutex<Option<Instant>>,
}

impl Signals {
    /// Stops listening while our own voice is playing, so Axel does not obey itself.
    pub fn deafen_for(&self, text: &str, interrupting: bool) {
        let length = u64::try_from(text.chars().count()).unwrap_or(u64::MAX);
        let time = Duration::from_millis(length.saturating_mul(70).saturating_add(600));
        if let Ok(mut until) = self.deaf_until.lock() {
            // Queued sentences add up.
            let now = Instant::now();
            let start = until
                .filter(|&end| !interrupting && end > now)
                .unwrap_or(now);
            *until = start.checked_add(time);
        }
    }

    pub fn is_deaf(&self) -> bool {
        self.deaf_until
            .lock()
            .is_ok_and(|until| until.is_some_and(|end| Instant::now() < end))
    }

    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}
