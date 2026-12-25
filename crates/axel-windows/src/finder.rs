//! Locates controls through UI Automation.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

use axel_core::ports::{Guide, GuideOutcome, Place};
use axel_core::text::score;
use uiautomation::types::{ControlType, Handle, TreeScope, UIProperty};
use uiautomation::UIAutomation;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, GetForegroundWindow};

use crate::signals::Signals;
use crate::{overlay, wide};

const SEARCH_TIMEOUT: Duration = Duration::from_secs(10);

pub struct WinGuide {
    automation: UIAutomation,
    /// The assistant's own window, which is never searched.
    own_window: HWND,
    signals: Arc<Signals>,
}

impl WinGuide {
    pub(crate) fn new(signals: Arc<Signals>) -> Result<Self, String> {
        let automation = UIAutomation::new().map_err(|e| e.to_string())?;
        Ok(Self {
            automation,
            own_window: std::ptr::null_mut(),
            signals,
        })
    }

    pub(crate) fn set_own_window(&mut self, window: isize) {
        self.own_window = window as HWND;
    }

    fn target_window(&self, place: Place) -> Option<HWND> {
        // SAFETY: the class name is NUL-terminated and outlives the call.
        let window = unsafe {
            match place {
                Place::Window => GetForegroundWindow(),
                Place::Taskbar => FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null()),
            }
        };
        (!window.is_null() && window != self.own_window).then_some(window)
    }

    /// Screen rectangle of the best match inside `window`.
    fn search(&self, window: HWND, names: &[String]) -> uiautomation::Result<Option<RECT>> {
        let root = self
            .automation
            .element_from_handle(Handle::from(window as isize))?;
        // Fetch all properties in one trip: much faster on slow PCs.
        let cache = self.automation.create_cache_request()?;
        for property in [
            UIProperty::Name,
            UIProperty::ControlType,
            UIProperty::IsOffscreen,
            UIProperty::BoundingRectangle,
        ] {
            cache.add_property(property)?;
        }
        let everything = self.automation.create_true_condition()?;
        let mut best: Option<(u8, RECT)> = None;
        for element in root.find_all_build_cache(TreeScope::Descendants, &everything, &cache)? {
            if element.is_cached_offscreen().unwrap_or(true) {
                continue;
            }
            let Ok(name) = element.get_cached_name() else {
                continue;
            };
            let clickable = matches!(
                element.get_cached_control_type(),
                Ok(ControlType::Button
                    | ControlType::MenuItem
                    | ControlType::TabItem
                    | ControlType::Hyperlink
                    | ControlType::ListItem
                    | ControlType::SplitButton)
            );
            let Some(points) = names
                .iter()
                .filter_map(|w| score(&name, w, clickable))
                .max()
            else {
                continue;
            };
            if best.is_some_and(|(previous, _)| previous >= points) {
                continue;
            }
            let Ok(r) = element.get_cached_bounding_rectangle() else {
                continue;
            };
            let rect = RECT {
                left: r.get_left(),
                top: r.get_top(),
                right: r.get_right(),
                bottom: r.get_bottom(),
            };
            if rect.right > rect.left && rect.bottom > rect.top {
                best = Some((points, rect));
            }
        }
        Ok(best.map(|(_, rect)| rect))
    }
}

impl Guide for WinGuide {
    fn point_and_wait(&mut self, names: &[String], place: Place) -> GuideOutcome {
        // The window may still be opening, so keep looking for a while.
        let started = Instant::now();
        while started.elapsed() < SEARCH_TIMEOUT {
            if self.signals.cancelled() {
                return GuideOutcome::Cancelled;
            }
            sleep(Duration::from_millis(500));
            let Some(window) = self.target_window(place) else {
                continue;
            };
            let attempt = Instant::now();
            if let Ok(Some(rect)) = self.search(window, names) {
                let ms = u64::try_from(attempt.elapsed().as_millis()).unwrap_or(u64::MAX);
                self.signals.search_ms.store(ms.max(1), Ordering::Relaxed);
                return overlay::point_at(rect, &self.signals);
            }
        }
        GuideOutcome::NotFound
    }
}
