//! The small window: microphone in the middle, text box at the bottom.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};

use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SetFocus, VK_RETURN};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::signals::Signals;
use crate::wide;

const REFRESH: u32 = WM_APP + 1;
const COMPACT: u32 = WM_APP + 2;

const BACKGROUND: COLORREF = rgb(14, 18, 30);
const NEON: COLORREF = rgb(0, 255, 255);
const TEXT: COLORREF = rgb(235, 240, 250);
const MUTED: COLORREF = rgb(140, 155, 180);

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

/// Something the person typed or said.
pub struct Input {
    pub text: String,
    pub spoken: bool,
}

#[derive(Default)]
struct View {
    status: String,
    said: String,
    heard: String,
}

/// Handle to the window that other threads may use.
pub struct Ui {
    window: isize,
    view: Mutex<View>,
    compact: AtomicBool,
    signals: Arc<Signals>,
}

/// The window procedure has no user argument, and there is only one window.
static UI: OnceLock<Arc<Ui>> = OnceLock::new();
static INPUT: OnceLock<Sender<Input>> = OnceLock::new();

impl Ui {
    pub fn window(&self) -> isize {
        self.window
    }

    pub fn show_said(&self, text: &str) {
        self.update(|v| text.clone_into(&mut v.said));
    }

    pub fn show_heard(&self, text: &str) {
        self.update(|v| v.heard = format!("Escuché: {text}"));
    }

    pub fn show_status(&self, text: &str) {
        self.update(|v| text.clone_into(&mut v.status));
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

/// Sizes are written for 100 % zoom and scaled to the screen.
fn scale(value: i32) -> i32 {
    // SAFETY: no arguments.
    let dpi = unsafe { GetDpiForSystem() };
    value * i32::try_from(dpi).unwrap_or(96) / 96
}

/// The window and its message loop. Create and run on the main thread.
pub struct Window {
    ui: Arc<Ui>,
    edit: HWND,
}

impl Window {
    pub fn create(input: Sender<Input>, signals: Arc<Signals>) -> Result<Self, String> {
        let class = wide("AxelWindow");
        let title = wide("AxelPilot");
        let edit_class = wide("EDIT");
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
                WS_EX_TOPMOST,
                class.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN,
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
            let edit = CreateWindowExW(
                0,
                edit_class.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | ES_AUTOHSCROLL as u32,
                0,
                0,
                0,
                0,
                window,
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            SendMessageW(edit, WM_SETFONT, font(18, 400) as WPARAM, 1);

            let ui = Arc::new(Ui {
                window: window as isize,
                view: Mutex::new(View::default()),
                compact: AtomicBool::new(false),
                signals,
            });
            UI.set(ui.clone()).map_err(|_| "la ventana ya existe")?;
            INPUT.set(input).map_err(|_| "la ventana ya existe")?;

            place(window, false);
            layout(window);
            ShowWindow(window, SW_SHOW);
            SetForegroundWindow(window);
            SetFocus(edit);
            Ok(Self { ui, edit })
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
                if message.hwnd == self.edit
                    && message.message == WM_KEYDOWN
                    && message.wParam == usize::from(VK_RETURN)
                {
                    submit(self.edit);
                    continue;
                }
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

unsafe fn submit(edit: HWND) {
    let mut buffer = [0u16; 256];
    let length = GetWindowTextW(edit, buffer.as_mut_ptr(), 256);
    let length = usize::try_from(length).unwrap_or(0);
    let text = String::from_utf16_lossy(&buffer[..length]);
    if text.trim().is_empty() {
        return;
    }
    SetWindowTextW(edit, [0u16].as_ptr());
    if let Some(input) = INPUT.get() {
        // The assistant thread only ends when the program does.
        let _ = input.send(Input {
            text,
            spoken: false,
        });
    }
}

/// Centre of the screen, or small in the top right corner.
unsafe fn place(window: HWND, compact: bool) {
    let mut area: RECT = std::mem::zeroed();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, std::ptr::addr_of_mut!(area).cast(), 0);
    let (width, height) = if compact {
        (scale(280), scale(300))
    } else {
        (scale(440), scale(520))
    };
    let (x, y) = if compact {
        (area.right - width - scale(8), area.top + scale(8))
    } else {
        (
            (area.left + area.right - width) / 2,
            (area.top + area.bottom - height) / 2,
        )
    };
    // Never steal the focus from the program the person is using.
    SetWindowPos(window, HWND_TOPMOST, x, y, width, height, SWP_NOACTIVATE);
}

unsafe fn font(size: i32, weight: i32) -> HFONT {
    let mut logical: LOGFONTW = std::mem::zeroed();
    logical.lfHeight = -scale(size);
    logical.lfWeight = weight;
    for (slot, unit) in logical.lfFaceName.iter_mut().zip(wide("Segoe UI")) {
        *slot = unit;
    }
    CreateFontIndirectW(&logical)
}

unsafe fn text(dc: HDC, value: &str, mut area: RECT, size: i32, colour: COLORREF) {
    let font = font(size, 400);
    let previous = SelectObject(dc, font);
    SetTextColor(dc, colour);
    let value = wide(value);
    DrawTextW(
        dc,
        value.as_ptr(),
        -1,
        &mut area,
        DT_CENTER | DT_WORDBREAK | DT_NOPREFIX,
    );
    SelectObject(dc, previous);
    DeleteObject(font);
}

/// A neon circle with a microphone inside.
unsafe fn microphone(dc: HDC, x: i32, y: i32, radius: i32) {
    let pen = CreatePen(PS_SOLID, scale(4), NEON);
    let previous_pen = SelectObject(dc, pen);
    let previous_brush = SelectObject(dc, GetStockObject(NULL_BRUSH));
    Ellipse(dc, x - radius, y - radius, x + radius, y + radius);

    let u = radius / 8;
    // Capsule.
    RoundRect(dc, x - 2 * u, y - 5 * u, x + 2 * u, y + u, 4 * u, 4 * u);
    // Cradle, stem and base.
    Arc(
        dc,
        x - 3 * u,
        y - 3 * u,
        x + 3 * u,
        y + 3 * u,
        x - 3 * u,
        y,
        x + 3 * u,
        y,
    );
    MoveToEx(dc, x, y + 3 * u, std::ptr::null_mut());
    LineTo(dc, x, y + 5 * u);
    MoveToEx(dc, x - 2 * u, y + 5 * u, std::ptr::null_mut());
    LineTo(dc, x + 2 * u, y + 5 * u);

    SelectObject(dc, previous_brush);
    SelectObject(dc, previous_pen);
    DeleteObject(pen);
}

unsafe fn paint(window: HWND, ui: &Ui) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let dc = BeginPaint(window, &mut ps);
    let mut client: RECT = std::mem::zeroed();
    GetClientRect(window, &mut client);
    let brush = CreateSolidBrush(BACKGROUND);
    FillRect(dc, &client, brush);
    DeleteObject(brush);
    SetBkMode(dc, TRANSPARENT as _);

    let compact = ui.compact.load(Ordering::Relaxed);
    let margin = scale(14);
    let row = |top: i32, bottom: i32| RECT {
        left: margin,
        top,
        right: client.right - margin,
        bottom,
    };
    let radius = scale(if compact { 36 } else { 80 });
    let centre = scale(if compact { 46 } else { 130 });
    microphone(dc, client.right / 2, centre, radius);

    if let Ok(view) = ui.view.lock() {
        let mut top = centre + radius + margin;
        text(dc, &view.status, row(top, top + scale(40)), 14, NEON);
        top += scale(42);
        let bottom = client.bottom - scale(98);
        let size = if compact { 15 } else { 20 };
        text(dc, &view.said, row(top, bottom), size, TEXT);
        text(dc, &view.heard, row(bottom, bottom + scale(36)), 13, MUTED);
    }
    let ms = ui.signals.search_ms.load(Ordering::Relaxed);
    if ms > 0 {
        let area = row(client.bottom - scale(18), client.bottom);
        text(dc, &format!("búsqueda: {ms} ms"), area, 11, MUTED);
    }
    EndPaint(window, &ps);
}

unsafe fn layout(window: HWND) {
    let edit = GetWindow(window, GW_CHILD);
    let mut client: RECT = std::mem::zeroed();
    GetClientRect(window, &mut client);
    let margin = scale(14);
    MoveWindow(
        edit,
        margin,
        client.bottom - scale(54),
        client.right - 2 * margin,
        scale(32),
        1,
    );
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match (message, UI.get()) {
        (WM_PAINT, Some(ui)) => paint(window, ui),
        (WM_SIZE, _) => layout(window),
        (REFRESH, _) => {
            InvalidateRect(window, std::ptr::null(), 0);
        }
        (COMPACT, Some(ui)) => {
            ui.compact.store(true, Ordering::Relaxed);
            place(window, true);
            InvalidateRect(window, std::ptr::null(), 0);
        }
        // Clicking the small window brings it back to the middle.
        (WM_LBUTTONUP, Some(ui)) => {
            if ui.compact.swap(false, Ordering::Relaxed) {
                place(window, false);
                InvalidateRect(window, std::ptr::null(), 0);
            }
        }
        (WM_DESTROY, _) => PostQuitMessage(0),
        _ => return DefWindowProcW(window, message, wparam, lparam),
    }
    0
}
