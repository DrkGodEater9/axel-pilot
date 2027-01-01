//! Windows side of AxelPilot. On other systems this crate is empty.
#![cfg(windows)]

mod aec;
mod app;
mod apps;
mod clipboard;
mod finder;
mod instance;
mod launcher;
mod overlay;
mod running;
mod signals;
mod speaker;
mod store;
mod surface;
mod voice;
mod window;

pub use app::run;

use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

/// Call once at start so the neon frame lands correctly on zoomed screens.
fn enable_high_dpi() {
    // SAFETY: takes a predefined constant and no pointers.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

/// NUL-terminated UTF-16, as Win32 expects.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}
