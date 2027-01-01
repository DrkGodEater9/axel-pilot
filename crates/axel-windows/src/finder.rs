//! Locates controls through UI Automation.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

use axel_core::ports::{Guide, GuideOutcome, Place, Screen};
use axel_core::text::score;
use uiautomation::types::{ControlType, Handle, TreeScope, UIProperty};
use uiautomation::variants::Variant;
use uiautomation::UIAutomation;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::signals::Signals;
use crate::{overlay, running, wide};

const MOST_BUTTONS: usize = 80;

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
                Place::Window => {
                    let front = GetForegroundWindow();
                    if front.is_null() || front == self.own_window {
                        let behind = self.window_behind();
                        if !behind.is_null() {
                            SetForegroundWindow(behind);
                        }
                        behind
                    } else {
                        front
                    }
                }
                Place::Taskbar => FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null()),
            }
        };
        (!window.is_null() && window != self.own_window).then_some(window)
    }

    /// The program the person was using: the highest ordinary window that is not ours.
    unsafe fn window_behind(&self) -> HWND {
        let mut window = GetTopWindow(std::ptr::null_mut());
        while !window.is_null() {
            let style = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
            let mut cloaked = 0u32;
            DwmGetWindowAttribute(
                window,
                DWMWA_CLOAKED as u32,
                std::ptr::addr_of_mut!(cloaked).cast(),
                4,
            );
            if window != self.own_window
                && IsWindowVisible(window) != 0
                && IsIconic(window) == 0
                && cloaked == 0
                && style & (WS_EX_TOPMOST | WS_EX_TOOLWINDOW) == 0
                && GetWindowTextLengthW(window) > 0
            {
                break;
            }
            window = GetWindow(window, GW_HWNDNEXT);
        }
        window
    }

    /// Moves the ball to the bottom when its bubble would hide the control.
    fn make_room(&self, target: &RECT) {
        // SAFETY: our own window; the rectangles are local.
        unsafe {
            let window = self.own_window;
            if !self.signals.compact.load(Ordering::Relaxed) {
                return;
            }
            let mut area: RECT = std::mem::zeroed();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, std::ptr::addr_of_mut!(area).cast(), 0);
            let mut own: RECT = std::mem::zeroed();
            GetWindowRect(window, &mut own);
            let height = own.bottom - own.top;
            let top = area.top + 60 * GetDpiForSystem() as i32 / 96;
            let covers = own.left < target.right
                && target.left < own.right
                && top < target.bottom
                && target.top < top + height;
            let y = if covers { area.bottom - height } else { top };
            SetWindowPos(
                window,
                HWND_TOPMOST,
                own.left,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    /// Whether what the highlighted button would do has already happened.
    fn already_done(names: &[String], place: Place) -> impl Fn() -> bool {
        let start = place == Place::Taskbar && names.iter().any(|n| n == "Inicio");
        move || start && running::start_menu_open()
    }

    /// Buttons and menus of the window the person is using. Lists, links and
    /// text are left out: they often hold private things such as mail.
    fn buttons(&self, window: HWND) -> uiautomation::Result<Vec<String>> {
        let root = self
            .automation
            .element_from_handle(Handle::from(window as isize))?;
        let cache = self.automation.create_cache_request()?;
        for property in [UIProperty::Name, UIProperty::ControlType] {
            cache.add_property(property)?;
        }
        let visible = self.automation.create_property_condition(
            UIProperty::IsOffscreen,
            Variant::from(false),
            None,
        )?;
        let mut names: Vec<String> = Vec::new();
        for element in root.find_all_build_cache(TreeScope::Descendants, &visible, &cache)? {
            let longest = match element.get_cached_control_type() {
                Ok(ControlType::Button | ControlType::MenuItem | ControlType::SplitButton) => 40,
                // Browser tabs are titles of pages; ribbon tabs are one word.
                Ok(ControlType::TabItem) => 20,
                _ => continue,
            };
            let Ok(name) = element.get_cached_name() else {
                continue;
            };
            let name = name.trim();
            if !name.is_empty()
                && name.chars().count() <= longest
                && !names.iter().any(|n| n == name)
            {
                names.push(name.to_owned());
                if names.len() == MOST_BUTTONS {
                    break;
                }
            }
        }
        Ok(names)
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
            UIProperty::BoundingRectangle,
        ] {
            cache.add_property(property)?;
        }
        // Let Windows drop hidden controls, so less data crosses processes.
        let visible = self.automation.create_property_condition(
            UIProperty::IsOffscreen,
            Variant::from(false),
            None,
        )?;
        let mut best: Option<(u8, RECT)> = None;
        for element in root.find_all_build_cache(TreeScope::Descendants, &visible, &cache)? {
            let Ok(name) = element.get_cached_name() else {
                continue;
            };
            let kind = element.get_cached_control_type();
            // Text boxes and documents contain whatever the person wrote.
            if matches!(kind, Ok(ControlType::Edit | ControlType::Document)) {
                continue;
            }
            let clickable = matches!(
                kind,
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
    fn point_and_wait(&mut self, names: &[String], place: Place, search: Duration) -> GuideOutcome {
        let done = Self::already_done(names, place);
        // The window may still be opening, so keep looking for a while.
        let started = Instant::now();
        // A short first pause lets the last click take effect.
        let mut pause = Duration::from_millis(100);
        while started.elapsed() < search {
            if self.signals.cancelled() || overlay::key_down(VK_ESCAPE) {
                return GuideOutcome::Cancelled;
            }
            sleep(pause);
            if done() {
                return GuideOutcome::Clicked;
            }
            pause = Duration::from_millis(400);
            let Some(window) = self.target_window(place) else {
                continue;
            };
            if let Ok(Some(rect)) = self.search(window, names) {
                self.make_room(&rect);
                return overlay::point_at(rect, &self.signals, &done);
            }
        }
        GuideOutcome::NotFound
    }
}

impl Screen for WinGuide {
    fn cancelled(&self) -> bool {
        self.signals.cancelled()
    }

    fn visible_buttons(&mut self) -> Vec<String> {
        self.target_window(Place::Window)
            .and_then(|window| self.buttons(window).ok())
            .unwrap_or_default()
    }
}
