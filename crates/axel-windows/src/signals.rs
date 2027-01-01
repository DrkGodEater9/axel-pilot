//! State shared by the window, the microphone, the voice and the assistant.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axel_core::echo::Echo;
use axel_core::settings::Settings;

/// How long after the button a sentence is taken without the name.
const ATTENTION: Duration = Duration::from_secs(12);

#[derive(Default)]
pub struct Signals {
    /// The person said "pare" or asked for something else.
    pub cancel: AtomicBool,
    /// A new request: its first sentence cuts off older speech.
    pub interrupt: AtomicBool,
    /// Stop speaking now: the person is talking.
    pub hush: AtomicBool,
    /// The assistant is in the middle of a request.
    pub busy: AtomicBool,
    /// The assistant shows as the ball, not as the card.
    pub compact: AtomicBool,
    /// Settings or history are open: what is said is not a command.
    pub configuring: AtomicBool,
    echo: Mutex<Echo>,
    voice: Mutex<Settings>,
    attention: Mutex<Option<Instant>>,
}

impl Signals {
    pub fn saying(&self, text: &str, interrupting: bool) {
        if let Ok(mut echo) = self.echo.lock() {
            echo.saying(text, interrupting, Instant::now());
        }
    }

    pub fn is_own_voice(&self, heard: &str, cancelled: bool) -> bool {
        self.echo
            .lock()
            .is_ok_and(|echo| echo.is_own_voice(heard, cancelled, Instant::now()))
    }

    /// Which service turns speech into text.
    pub fn use_voice(&self, settings: Settings) {
        if let Ok(mut voice) = self.voice.lock() {
            *voice = settings;
        }
    }

    pub fn voice_settings(&self) -> Settings {
        self.voice.lock().map(|v| v.clone()).unwrap_or_default()
    }

    /// The next sentence is for Axel.
    pub fn attend(&self) {
        if let Ok(mut until) = self.attention.lock() {
            *until = Some(Instant::now() + ATTENTION);
        }
    }

    pub fn attending(&self) -> bool {
        self.attention
            .lock()
            .is_ok_and(|until| until.is_some_and(|end| end > Instant::now()))
    }

    pub fn stop_attending(&self) {
        if let Ok(mut until) = self.attention.lock() {
            *until = None;
        }
    }

    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}
