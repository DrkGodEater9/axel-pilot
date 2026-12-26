//! Reading text the person copied, to paste an AI key.

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;

/// Longer than any key; a whole document is not wanted.
const MOST: usize = 1000;

pub(crate) fn text(window: HWND) -> Option<String> {
    // SAFETY: the clipboard is closed again; its memory is only read while
    // locked and never past the terminating zero.
    unsafe {
        if OpenClipboard(window) == 0 {
            return None;
        }
        let mut text = None;
        let data = GetClipboardData(u32::from(CF_UNICODETEXT));
        if !data.is_null() {
            let start = GlobalLock(data) as *const u16;
            if !start.is_null() {
                let mut length = 0;
                while length < MOST && *start.add(length) != 0 {
                    length += 1;
                }
                let units = std::slice::from_raw_parts(start, length);
                text = Some(String::from_utf16_lossy(units));
                GlobalUnlock(data);
            }
        }
        CloseClipboard();
        text
    }
}
