//! The neon frame: a transparent, click-through window drawn over a control.

use std::thread::sleep;
use std::time::{Duration, Instant};

use axel_core::ports::GuideOutcome;
use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, FrameRect, InflateRect,
    PtInRect, PAINTSTRUCT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_ESCAPE, VK_LBUTTON, VK_RBUTTON,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::signals::Signals;
use crate::wide;

/// Space between the control and the outer edge of the glow, in pixels.
const MARGIN: i32 = 14;
const WAIT: Duration = Duration::from_secs(30);

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

/// Colour that Windows renders as fully transparent.
const TRANSPARENT: COLORREF = rgb(1, 2, 3);
/// Outer to inner, two pixels each.
const GLOW: [COLORREF; 6] = [
    rgb(0, 70, 110),
    rgb(0, 140, 200),
    rgb(0, 255, 255),
    rgb(220, 255, 255),
    rgb(0, 255, 255),
    rgb(0, 140, 200),
];

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message != WM_PAINT {
        return DefWindowProcW(window, message, wparam, lparam);
    }
    let mut paint: PAINTSTRUCT = std::mem::zeroed();
    let dc = BeginPaint(window, &mut paint);
    let mut area: RECT = std::mem::zeroed();
    GetClientRect(window, &mut area);
    let background = CreateSolidBrush(TRANSPARENT);
    FillRect(dc, &area, background);
    DeleteObject(background);
    for colour in GLOW {
        let brush = CreateSolidBrush(colour);
        for _ in 0..2 {
            FrameRect(dc, &area, brush);
            InflateRect(&mut area, -1, -1);
        }
        DeleteObject(brush);
    }
    EndPaint(window, &paint);
    0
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

        let window = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            target.left - MARGIN,
            target.top - MARGIN,
            target.right - target.left + 2 * MARGIN,
            target.bottom - target.top + 2 * MARGIN,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        );
        if window.is_null() {
            return GuideOutcome::NotFound;
        }
        SetLayeredWindowAttributes(window, TRANSPARENT, 255, LWA_COLORKEY | LWA_ALPHA);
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
            // Gentle blink.
            let alpha = if (started.elapsed().as_millis() / 500).is_multiple_of(2) {
                255
            } else {
                170
            };
            // Redraw only when the blink changes.
            if alpha != shown {
                SetLayeredWindowAttributes(window, TRANSPARENT, alpha, LWA_COLORKEY | LWA_ALPHA);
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
            sleep(Duration::from_millis(20));
        }
        DestroyWindow(window);
        outcome
    }
}
