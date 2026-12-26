//! Puts a drawing on a layered window, with smooth transparent edges.

use axel_ui::canvas::Canvas;
use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, ULW_ALPHA};

fn blend(alpha: u8) -> BLENDFUNCTION {
    BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: alpha,
        AlphaFormat: AC_SRC_ALPHA as u8,
    }
}

/// Shows `canvas` as the whole content and size of `window`, without moving it.
pub(crate) fn present(window: HWND, canvas: &Canvas) {
    let (width, height) = (canvas.pixmap.width() as i32, canvas.pixmap.height() as i32);
    // SAFETY: the bitmap is exactly as large as the pixels copied into it, and
    // every GDI object created here is released here.
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let memory = CreateCompatibleDC(screen);
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        // Negative: rows go from top to bottom.
        info.bmiHeader.biHeight = -height;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(
            memory,
            &info,
            DIB_RGB_COLORS,
            &mut bits,
            std::ptr::null_mut(),
            0,
        );
        if !bitmap.is_null() && !bits.is_null() {
            let source = canvas.pixmap.data();
            let target = std::slice::from_raw_parts_mut(bits.cast::<u8>(), source.len());
            // Windows wants blue first.
            let pixels = target.as_chunks_mut::<4>().0.iter_mut();
            for (to, from) in pixels.zip(source.as_chunks::<4>().0) {
                *to = [from[2], from[1], from[0], from[3]];
            }
            let previous = SelectObject(memory, bitmap);
            let size = SIZE {
                cx: width,
                cy: height,
            };
            let origin = POINT { x: 0, y: 0 };
            UpdateLayeredWindow(
                window,
                screen,
                std::ptr::null(),
                &size,
                memory,
                &origin,
                0,
                &blend(255),
                ULW_ALPHA,
            );
            SelectObject(memory, previous);
        }
        DeleteObject(bitmap);
        DeleteDC(memory);
        ReleaseDC(std::ptr::null_mut(), screen);
    }
}

/// Fades what is already shown, without drawing it again.
pub(crate) fn fade(window: HWND, alpha: u8) {
    // SAFETY: null surfaces mean "keep the content".
    unsafe {
        UpdateLayeredWindow(
            window,
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null(),
            0,
            &blend(alpha),
            ULW_ALPHA,
        );
    }
}
