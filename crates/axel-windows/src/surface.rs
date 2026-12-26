//! Puts a drawing on a layered window, with smooth transparent edges.

use axel_ui::canvas::Canvas;
use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, ULW_ALPHA};

/// A drawing converted once to a Windows bitmap, ready to be shown many times.
pub(crate) struct Surface {
    memory: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    size: SIZE,
}

impl Surface {
    pub(crate) fn new(canvas: &Canvas) -> Option<Self> {
        let (width, height) = (canvas.pixmap.width() as i32, canvas.pixmap.height() as i32);
        // SAFETY: the bitmap is exactly as large as the pixels copied into it;
        // every object created here is released here or in `drop`.
        unsafe {
            let memory = CreateCompatibleDC(std::ptr::null_mut());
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
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(memory);
                return None;
            }
            let source = canvas.pixmap.data();
            let target = std::slice::from_raw_parts_mut(bits.cast::<u8>(), source.len());
            // Windows wants blue first.
            let pixels = target.as_chunks_mut::<4>().0.iter_mut();
            for (to, from) in pixels.zip(source.as_chunks::<4>().0) {
                *to = [from[2], from[1], from[0], from[3]];
            }
            let previous = SelectObject(memory, bitmap);
            Some(Self {
                memory,
                bitmap,
                previous,
                size: SIZE {
                    cx: width,
                    cy: height,
                },
            })
        }
    }

    /// Shows the drawing as the whole content and size of `window`, without moving it.
    pub(crate) fn show(&self, window: HWND, alpha: u8) {
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let origin = POINT { x: 0, y: 0 };
        // SAFETY: the memory context holds a bitmap of `self.size`.
        unsafe {
            UpdateLayeredWindow(
                window,
                std::ptr::null_mut(),
                std::ptr::null(),
                &self.size,
                self.memory,
                &origin,
                0,
                &blend,
                ULW_ALPHA,
            );
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: both were created in `new` and are released once.
        unsafe {
            SelectObject(self.memory, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.memory);
        }
    }
}

pub(crate) fn present(window: HWND, canvas: &Canvas) {
    if let Some(surface) = Surface::new(canvas) {
        surface.show(window, 255);
    }
}
