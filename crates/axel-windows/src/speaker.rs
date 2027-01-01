//! Speaks with the voice installed in Windows (SAPI). Text is always printed too.
//! The voice has its own thread so it can be cut off the moment the person talks.

use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use axel_core::ports::Speaker;
use windows::core::PCWSTR;
use windows::Win32::Media::Speech::{
    ISpVoice, SpVoice, SPF_ASYNC, SPF_IS_NOT_XML, SPF_PURGEBEFORESPEAK,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
};

use crate::signals::Signals;
use crate::wide;
use crate::window::Ui;

pub struct WinSpeaker {
    sentences: Option<Sender<(String, bool)>>,
    thread: Option<JoinHandle<()>>,
    ui: Arc<Ui>,
    signals: Arc<Signals>,
}

impl WinSpeaker {
    pub(crate) fn new(ui: Arc<Ui>, signals: Arc<Signals>) -> Self {
        let (sentences, receiver) = channel();
        let voice_signals = signals.clone();
        Self {
            sentences: Some(sentences),
            thread: Some(thread::spawn(move || speak(receiver, &voice_signals))),
            ui,
            signals,
        }
    }
}

fn speak(sentences: Receiver<(String, bool)>, signals: &Signals) {
    // SAFETY: COM is initialized on this thread and `SpVoice` is a system class.
    let voice: windows::core::Result<ISpVoice> = unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&SpVoice, None, CLSCTX_ALL)
    };
    let Ok(voice) = voice else { return };
    loop {
        if signals.hush.swap(false, Ordering::Relaxed) {
            // SAFETY: a null text with purge only stops the speech.
            let _ = unsafe {
                voice.Speak(
                    PCWSTR::null(),
                    (SPF_ASYNC.0 | SPF_PURGEBEFORESPEAK.0) as u32,
                    None,
                )
            };
        }
        match sentences.recv_timeout(Duration::from_millis(50)) {
            Ok((text, interrupting)) => {
                let buffer = wide(&text);
                let mut flags = SPF_ASYNC.0 | SPF_IS_NOT_XML.0;
                if interrupting {
                    flags |= SPF_PURGEBEFORESPEAK.0;
                }
                // SAFETY: `buffer` is NUL-terminated; SAPI copies it for async speech.
                let _ = unsafe { voice.Speak(PCWSTR(buffer.as_ptr()), flags as u32, None) };
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    // Lets the last sentence finish before the program closes.
    // SAFETY: valid interface.
    let _ = unsafe { voice.WaitUntilDone(8000) };
}

impl Speaker for WinSpeaker {
    fn say(&mut self, text: &str) {
        self.ui.show_said(text);
        let interrupting = self.signals.interrupt.swap(false, Ordering::Relaxed);
        self.signals.saying(text, interrupting);
        if let Some(sentences) = &self.sentences {
            let _ = sentences.send((text.to_owned(), interrupting));
        }
    }
}

impl Drop for WinSpeaker {
    fn drop(&mut self) {
        self.sentences = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
