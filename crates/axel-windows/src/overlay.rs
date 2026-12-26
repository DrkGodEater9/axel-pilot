//! The neon frame: a transparent, click-through window drawn over a control.

use std::thread::sleep;
use std::time::{Duration, Instant};

use axel_core::ports::GuideOutcome;
use axel_ui::canvas::{Area, Canvas};
use axel_ui::screens;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::PtInRect;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_ESCAPE, VK_LBUTTON, VK_RBUTTON,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::signals::Signals;
use crate::surface::Surface;
use crate::wide;

const WAIT: Duration = Duration::from_secs(30);

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(window, message, wparam, lparam)
}

pub(crate) fn key_down(key: u16) -> bool {
    // SAFETY: no pointers involved.
    unsafe { GetAsyncKeyState(i32::from(key)) < 0 }
}

/// Shows the frame until the person clicks inside `target`, presses Esc or time runs out.
pub(crate) fn point_at(target: RECT, signals: &Signals, done: &dyn Fn() -> bool) -> GuideOutcome {
    let class = wide("AxelNeon");
    // SAFETY: `class` outlives every use; the window is created, pumped and
    // destroyed on this thread.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let mut definition: WNDCLASSW = std::mem::zeroed();
        definition.lpfnWndProc = Some(window_proc);
        definition.hInstance = instance;
        definition.lpszClassName = class.as_ptr();
        RegisterClassW(&definition); // Fails harmlessly once registered.

        // The glow needs room around the control.
        let dpi = GetDpiForSystem().max(96) as f32 / 96.0;
        let margin = (24.0 * dpi) as i32;
        let (width, height) = (
            target.right - target.left + 2 * margin,
            target.bottom - target.top + 2 * margin,
        );
        let window = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            target.left - margin,
            target.top - margin,
            width,
            height,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        if window.is_null() {
            return GuideOutcome::NotFound;
        }
        let Some(mut frame) = Canvas::new(width as f32 / dpi, height as f32 / dpi, dpi) else {
            DestroyWindow(window);
            return GuideOutcome::NotFound;
        };
        let inner = Area::new(
            margin as f32 / dpi,
            margin as f32 / dpi,
            (target.right - target.left) as f32 / dpi,
            (target.bottom - target.top) as f32 / dpi,
        );
        frame.halo(inner, 8.0, screens::ACCENT, 1.0);
        let Some(glow) = Surface::new(&frame) else {
            DestroyWindow(window);
            return GuideOutcome::NotFound;
        };
        glow.show(window, 255);
        ShowWindow(window, SW_SHOWNOACTIVATE);

        // Left-handed people may have swapped the mouse buttons.
        let button = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
            VK_RBUTTON
        } else {
            VK_LBUTTON
        };
        let mut was_down = key_down(button);
        let started = Instant::now();
        let mut outcome = GuideOutcome::TimedOut;
        let mut shown = 255;
        let mut checked = Instant::now();
        while started.elapsed() < WAIT {
            let mut message: MSG = std::mem::zeroed();
            while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&message);
            }
            // A slow breathing pulse; only the opacity changes.
            let phase = (started.elapsed().as_millis() % 1600) as f32 / 1600.0;
            let alpha = (195.0 + 60.0 * (phase * std::f32::consts::TAU).cos()) as u8;
            if alpha != shown {
                glow.show(window, alpha);
                shown = alpha;
            }

            let down = key_down(button);
            let mut cursor = POINT { x: 0, y: 0 };
            GetCursorPos(&mut cursor);
            if down && !was_down && PtInRect(&target, cursor) != 0 {
                outcome = GuideOutcome::Clicked;
                break;
            }
            if key_down(VK_ESCAPE) || signals.cancelled() {
                outcome = GuideOutcome::Cancelled;
                break;
            }
            was_down = down;
            // Not on every frame: asking Windows about programs costs a little.
            if checked.elapsed() >= Duration::from_millis(300) {
                checked = Instant::now();
                if done() {
                    outcome = GuideOutcome::Clicked;
                    break;
                }
            }
            sleep(Duration::from_millis(30));
        }
        DestroyWindow(window);
        outcome
    }
}
