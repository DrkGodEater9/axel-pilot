//! One window with two shapes: a card with the microphone and a text box, and
//! a ball in the top right corner with a speech bubble. `axel-ui` draws both.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};

use axel_core::command;
use axel_ui::canvas::{load_font, Canvas, Font};
use axel_ui::screens::{self, CardView};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_BACK, VK_RETURN};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::signals::Signals;
use crate::{surface, wide};

const REFRESH: u32 = WM_APP + 1;
const COMPACT: u32 = WM_APP + 2;
const SAID: u32 = WM_APP + 3;
const HIDE_BUBBLE: usize = 1;

/// Something the person typed or said.
pub struct Input {
    pub text: String,
    pub spoken: bool,
}

#[derive(Default)]
struct View {
    typed: String,
    said: String,
    heard: String,
}

/// Handle to the window that other threads may use.
pub struct Ui {
    window: isize,
    view: Mutex<View>,
    bubble: AtomicBool,
    listening: AtomicBool,
    signals: Arc<Signals>,
}

/// The window procedure has no user argument, and there is only one window.
static UI: OnceLock<Arc<Ui>> = OnceLock::new();
static INPUT: OnceLock<Sender<Input>> = OnceLock::new();
static FONT: OnceLock<Font> = OnceLock::new();

impl Ui {
    pub fn window(&self) -> isize {
        self.window
    }

    pub fn show_said(&self, text: &str) {
        self.update(|v| text.clone_into(&mut v.said));
        // Long answers stay on screen longer.
        let reading_ms = 6000 + text.chars().count() * 90;
        // SAFETY: posting to a window is allowed from any thread.
        unsafe { PostMessageW(self.window as HWND, SAID, reading_ms, 0) };
    }

    pub fn show_heard(&self, text: &str) {
        self.update(|v| v.heard = format!("Escuché: {text}"));
    }

    /// The microphone is open; the ball says so.
    pub fn set_listening(&self) {
        self.listening.store(true, Ordering::Relaxed);
        self.post(REFRESH);
    }

    pub fn show_status(&self, text: &str) {
        self.update(|v| text.clone_into(&mut v.said));
    }

    /// Moves to the top right corner to leave the screen free.
    pub fn go_to_corner(&self) {
        self.post(COMPACT);
    }

    pub fn close(&self) {
        self.post(WM_CLOSE);
    }

    fn update(&self, change: impl FnOnce(&mut View)) {
        if let Ok(mut view) = self.view.lock() {
            change(&mut view);
        }
        self.post(REFRESH);
    }

    fn post(&self, message: u32) {
        // SAFETY: posting to a window is allowed from any thread.
        unsafe { PostMessageW(self.window as HWND, message, 0, 0) };
    }
}

unsafe fn work_area() -> RECT {
    let mut area: RECT = std::mem::zeroed();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, std::ptr::addr_of_mut!(area).cast(), 0);
    area
}

/// Pixels per unit of the design: the system zoom, or less on small screens.
fn zoom() -> f32 {
    // SAFETY: no pointers beyond the local rectangle.
    unsafe {
        let area = work_area();
        let dpi = GetDpiForSystem().max(96) as f32 / 96.0;
        dpi.min((area.bottom - area.top) as f32 / screens::CARD.1)
    }
}

/// Segoe UI comes with every supported Windows.
fn system_font() -> Result<Font, String> {
    let windows = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    ["segoeui.ttf", "arial.ttf"]
        .iter()
        .find_map(|file| std::fs::read(format!("{windows}\\Fonts\\{file}")).ok())
        .and_then(load_font)
        .ok_or_else(|| "no encontré una fuente de texto".into())
}

/// Draws the current shape.
fn render(window: HWND, ui: &Ui) {
    let Some(font) = FONT.get() else { return };
    let compact = ui.signals.compact.load(Ordering::Relaxed);
    let (width, height) = if compact {
        screens::FLOATING
    } else {
        screens::CARD
    };
    let Some(mut canvas) = Canvas::new(width, height, zoom()) else {
        return;
    };
    let listening = ui.listening.load(Ordering::Relaxed);
    if let Ok(view) = ui.view.lock() {
        if compact {
            let bubble = ui
                .bubble
                .load(Ordering::Relaxed)
                .then_some(view.said.as_str());
            screens::floating(&mut canvas, font, bubble, listening);
        } else {
            screens::card(
                &mut canvas,
                font,
                &CardView {
                    said: &view.said,
                    heard: &view.heard,
                    listening,
                    typed: &view.typed,
                },
            );
        }
    }
    surface::present(window, &canvas);
}

/// Puts the card in the middle, or the ball in the top right corner.
unsafe fn place(window: HWND, compact: bool) {
    let area = work_area();
    let scale = zoom();
    let (width, height) = if compact {
        screens::FLOATING
    } else {
        screens::CARD
    };
    let (width, height) = ((width * scale) as i32, (height * scale) as i32);
    let (x, y) = if compact {
        (area.right - width, area.top + (50.0 * scale) as i32)
    } else {
        (
            (area.left + area.right - width) / 2,
            (area.top + area.bottom - height) / 2,
        )
    };
    // Never steal the focus from the program the person is using.
    SetWindowPos(
        window,
        HWND_TOPMOST,
        x,
        y,
        0,
        0,
        SWP_NOSIZE | SWP_NOACTIVATE,
    );
}

/// The window and its message loop. Create and run on the main thread.
pub struct Window {
    ui: Arc<Ui>,
}

impl Window {
    pub fn create(input: Sender<Input>, signals: Arc<Signals>) -> Result<Self, String> {
        let class = wide("AxelWindow");
        let title = wide("AxelPilot");
        FONT.set(system_font()?)
            .map_err(|_| "la ventana ya existe")?;
        // SAFETY: the strings outlive the calls; handles are checked before use.
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let mut definition: WNDCLASSW = std::mem::zeroed();
            definition.lpfnWndProc = Some(window_proc);
            definition.hInstance = instance;
            definition.lpszClassName = class.as_ptr();
            definition.hCursor = LoadCursorW(std::ptr::null_mut(), IDC_ARROW);
            RegisterClassW(&definition);

            let window = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            if window.is_null() {
                return Err("no pude crear la ventana".into());
            }

            let ui = Arc::new(Ui {
                window: window as isize,
                view: Mutex::new(View::default()),
                bubble: AtomicBool::new(false),
                listening: AtomicBool::new(false),
                signals,
            });
            UI.set(ui.clone()).map_err(|_| "la ventana ya existe")?;
            INPUT.set(input).map_err(|_| "la ventana ya existe")?;

            render(window, &ui);
            place(window, false);
            ShowWindow(window, SW_SHOW);
            SetForegroundWindow(window);
            Ok(Self { ui })
        }
    }

    pub fn ui(&self) -> Arc<Ui> {
        self.ui.clone()
    }

    /// Returns when the person closes the window.
    pub fn run(&self) {
        // SAFETY: standard message loop on the thread that owns the window.
        unsafe {
            let mut message: MSG = std::mem::zeroed();
            while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

/// A character typed on the card: the text box is drawn, not a Windows control.
fn key(window: HWND, ui: &Ui, code: u32) {
    let mut sent = None;
    if let Ok(mut view) = ui.view.lock() {
        if code == u32::from(VK_RETURN) {
            sent = Some(std::mem::take(&mut view.typed));
        } else if code == u32::from(VK_BACK) {
            view.typed.pop();
        } else if let Some(c) = char::from_u32(code).filter(|c| !c.is_control()) {
            if view.typed.chars().count() < 80 {
                view.typed.push(c);
            }
        }
    }
    render(window, ui);
    let Some(text) = sent.filter(|t| !t.trim().is_empty()) else {
        return;
    };
    // A stop word cannot wait in line behind the step it has to stop.
    if command::is_stop(&text) {
        ui.signals.cancel.store(true, Ordering::Relaxed);
    } else if let Some(input) = INPUT.get() {
        // The assistant thread only ends when the program does.
        let _ = input.send(Input {
            text,
            spoken: false,
        });
    }
}

/// Where the mouse is, in units of the design.
fn point(lparam: LPARAM) -> (f32, f32) {
    let scale = zoom();
    (
        f32::from(lparam as u16 as i16) / scale,
        f32::from((lparam >> 16) as u16 as i16) / scale,
    )
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let Some(ui) = UI.get() else {
        return DefWindowProcW(window, message, wparam, lparam);
    };
    match message {
        REFRESH => render(window, ui),
        COMPACT => {
            if !ui.signals.compact.swap(true, Ordering::Relaxed) {
                render(window, ui);
                place(window, true);
            }
        }
        // Axel said something: open the bubble and start its countdown.
        SAID => {
            ui.bubble.store(true, Ordering::Relaxed);
            render(window, ui);
            let ms = u32::try_from(wparam).unwrap_or(10_000);
            SetTimer(window, HIDE_BUBBLE, ms, None);
        }
        WM_TIMER => {
            KillTimer(window, HIDE_BUBBLE);
            ui.bubble.store(false, Ordering::Relaxed);
            render(window, ui);
        }
        WM_CHAR if !ui.signals.compact.load(Ordering::Relaxed) => key(window, ui, wparam as u32),
        // The top of the card drags it; it has no Windows title bar.
        WM_NCHITTEST => {
            let mut cursor = POINT {
                x: i32::from(lparam as u16 as i16),
                y: i32::from((lparam >> 16) as u16 as i16),
            };
            windows_sys::Win32::Graphics::Gdi::ScreenToClient(window, &mut cursor);
            let (x, y) = (cursor.x as f32 / zoom(), cursor.y as f32 / zoom());
            let title = !ui.signals.compact.load(Ordering::Relaxed)
                && y < 90.0
                && !screens::card_close().contains(x, y);
            return if title { HTCAPTION } else { HTCLIENT } as LRESULT;
        }
        WM_LBUTTONUP => {
            let (x, y) = point(lparam);
            if ui.signals.compact.load(Ordering::Relaxed) {
                if screens::floating_close().contains(x, y) {
                    DestroyWindow(window);
                } else {
                    ui.signals.compact.store(false, Ordering::Relaxed);
                    render(window, ui);
                    place(window, false);
                    SetForegroundWindow(window);
                }
            } else if screens::card_close().contains(x, y) {
                DestroyWindow(window);
            }
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(window, message, wparam, lparam),
    }
    0
}
