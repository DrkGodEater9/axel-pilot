use std::ptr::null;
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

use axel_core::catalog::App;
use axel_core::ports::{Desktop, GuideOutcome};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::signals::Signals;
use crate::{apps, overlay, running, wide};

pub struct WinDesktop {
    pub(crate) signals: Arc<Signals>,
}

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

    fn installed(&mut self) -> Vec<(String, String)> {
        apps::installed()
    }

    fn wait_open(&mut self, app: &App, patience: Duration) -> GuideOutcome {
        let started = Instant::now();
        loop {
            if running::is_on_screen(&app.target, &app.name) {
                return GuideOutcome::Clicked;
            }
            if self.signals.cancelled() || overlay::key_down(VK_ESCAPE) {
                return GuideOutcome::Cancelled;
            }
            if started.elapsed() >= patience {
                return GuideOutcome::TimedOut;
            }
            sleep(Duration::from_millis(500));
        }
    }
}
