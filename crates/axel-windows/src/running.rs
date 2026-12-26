//! Which programs are on screen right now.

use windows_sys::Win32::Foundation::{CloseHandle, HWND};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Programs that show the Start menu and its search box.
const START_MENU: &[&str] = &["startmenuexperiencehost", "searchhost", "searchapp"];

/// Lower-case name of the program that owns `window`, without ".exe".
fn program(window: HWND) -> String {
    let mut buffer = [0u16; 512];
    let mut length = buffer.len() as u32;
    // SAFETY: the buffer and its length match; the handle is closed here.
    unsafe {
        let mut id = 0;
        GetWindowThreadProcessId(window, &mut id);
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
        if process.is_null() {
            return String::new();
        }
        let ok = QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut length);
        CloseHandle(process);
        if ok == 0 {
            return String::new();
        }
    }
    let path = String::from_utf16_lossy(&buffer[..length as usize]).to_lowercase();
    let file = path.rsplit('\\').next().unwrap_or_default();
    file.strip_suffix(".exe").unwrap_or(file).to_owned()
}

fn title(window: HWND) -> String {
    let mut buffer = [0u16; 256];
    // SAFETY: the buffer and its length match.
    let length = unsafe { GetWindowTextW(window, buffer.as_mut_ptr(), buffer.len() as i32) };
    String::from_utf16_lossy(&buffer[..length.max(0) as usize])
}

pub(crate) fn start_menu_open() -> bool {
    // SAFETY: no arguments; a null result is handled by `program`.
    let front = unsafe { GetForegroundWindow() };
    START_MENU.contains(&program(front).as_str())
}

/// Whether an ordinary window of the program is visible.
pub(crate) fn is_on_screen(target: &str, name: &str) -> bool {
    let name = name.to_lowercase();
    let squashed = name.replace(' ', "");
    // Installed apps have no executable name to compare, so guess it from the name.
    let is_program = |program: &str| {
        program.eq_ignore_ascii_case(target)
            || program == squashed
            || name
                .split(' ')
                .any(|word| word.len() >= 3 && word == program)
    };
    let ending = format!(" - {name}");
    // SAFETY: walking the window list only reads handles owned by Windows.
    unsafe {
        let mut window = GetTopWindow(std::ptr::null_mut());
        while !window.is_null() {
            let mut cloaked = 0u32;
            DwmGetWindowAttribute(
                window,
                DWMWA_CLOAKED as u32,
                std::ptr::addr_of_mut!(cloaked).cast(),
                4,
            );
            if IsWindowVisible(window) != 0 && cloaked == 0 {
                let title = title(window).to_lowercase();
                // Store apps such as Calculator only reveal themselves by title.
                if !title.is_empty()
                    && (title == name || title.ends_with(&ending) || is_program(&program(window)))
                {
                    return true;
                }
            }
            window = GetWindow(window, GW_HWNDNEXT);
        }
    }
    false
}
