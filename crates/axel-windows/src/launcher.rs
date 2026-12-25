use std::ptr::null;

use axel_core::ports::Desktop;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::wide;

pub struct WinDesktop;

impl Desktop for WinDesktop {
    fn open(&mut self, target: &str) -> bool {
        let verb = wide("open");
        let target = wide(target);
        // SAFETY: both strings are NUL-terminated and outlive the call.
        let code = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                target.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            )
        };
        // Documented contract: values above 32 mean success.
        code as usize > 32
    }
}
