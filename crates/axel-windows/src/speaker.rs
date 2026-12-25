//! Speaks with the voice installed in Windows (SAPI). Text is always printed too.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use axel_core::ports::Speaker;
use windows::core::PCWSTR;
use windows::Win32::Media::Speech::{
    ISpVoice, SpVoice, SPF_ASYNC, SPF_IS_NOT_XML, SPF_PURGEBEFORESPEAK,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

use crate::signals::Signals;
use crate::wide;
use crate::window::Ui;

pub struct WinSpeaker {
    voice: Option<ISpVoice>,
    ui: Arc<Ui>,
    signals: Arc<Signals>,
}

impl WinSpeaker {
    /// Create after the guide, which initializes COM.
    pub(crate) fn new(ui: Arc<Ui>, signals: Arc<Signals>) -> Self {
        // SAFETY: COM is initialized and `SpVoice` is a system class.
        let voice = unsafe { CoCreateInstance(&SpVoice, None, CLSCTX_ALL) };
        Self {
            voice: voice.ok(),
            ui,
            signals,
        }
    }

    /// Lets the last sentence finish before the program closes.
    pub fn finish(&self) {
        if let Some(voice) = &self.voice {
            // SAFETY: valid interface.
            let _ = unsafe { voice.WaitUntilDone(8000) };
        }
    }
}

impl Speaker for WinSpeaker {
    fn say(&mut self, text: &str) {
        self.ui.show_said(text);
        let interrupting = self.signals.interrupt.swap(false, Ordering::Relaxed);
        self.signals.deafen_for(text, interrupting);
        if let Some(voice) = &self.voice {
            let buffer = wide(text);
            let mut flags = SPF_ASYNC.0 | SPF_IS_NOT_XML.0;
            if interrupting {
                flags |= SPF_PURGEBEFORESPEAK.0;
            }
            // SAFETY: `buffer` is NUL-terminated; SAPI copies it for async speech.
            let _ = unsafe { voice.Speak(PCWSTR(buffer.as_ptr()), flags as u32, None) };
        }
    }
}

impl Drop for WinSpeaker {
    fn drop(&mut self) {
        self.finish();
    }
}
