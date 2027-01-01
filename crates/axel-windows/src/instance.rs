//! Only one Axel at a time: two would both listen and both act.

use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};

use crate::wide;
use crate::window::SHOW_CARD;

/// If Axel is already open, brings that one forward.
pub(crate) fn already_running() -> bool {
    let name = wide("AxelPilotRunning");
    // SAFETY: the strings are NUL-terminated. The mutex is never closed on
    // purpose: Windows releases it when the program ends.
    unsafe {
        CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if GetLastError() != ERROR_ALREADY_EXISTS {
            return false;
        }
        let window = FindWindowW(wide("AxelWindow").as_ptr(), std::ptr::null());
        if !window.is_null() {
            PostMessageW(window, SHOW_CARD, 0, 0);
        }
    }
    true
}
