//! Speaks with the voice installed in Windows (SAPI). Text is always printed too.

use axel_core::ports::Speaker;
use windows::core::PCWSTR;
use windows::Win32::Media::Speech::{
    ISpVoice, SpVoice, SPF_ASYNC, SPF_IS_NOT_XML, SPF_PURGEBEFORESPEAK,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

use crate::wide;

pub struct WinSpeaker(Option<ISpVoice>);

impl WinSpeaker {
    /// Create after [`crate::WinGuide`], which initializes COM.
    pub fn new() -> Self {
        // SAFETY: COM is initialized and `SpVoice` is a system class.
        let voice = unsafe { CoCreateInstance(&SpVoice, None, CLSCTX_ALL) };
        Self(voice.ok())
    }

    /// Lets the last sentence finish before the program closes.
    pub fn finish(&self) {
        if let Some(voice) = &self.0 {
            // SAFETY: valid interface.
            let _ = unsafe { voice.WaitUntilDone(5000) };
        }
    }
}

impl Default for WinSpeaker {
    fn default() -> Self {
        Self::new()
    }
}

impl Speaker for WinSpeaker {
    fn say(&mut self, text: &str) {
        println!("Axel: {text}");
        if let Some(voice) = &self.0 {
            let buffer = wide(text);
            let flags = SPF_ASYNC.0 | SPF_PURGEBEFORESPEAK.0 | SPF_IS_NOT_XML.0;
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
