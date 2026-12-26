//! Settings and history in the person's own folder. The AI key is encrypted
//! with Windows (DPAPI), so copying the file to another account is useless.

use std::path::PathBuf;

use axel_core::history::History;
use axel_core::settings::Settings;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

fn folder() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|data| PathBuf::from(data).join("AxelPilot"))
}

pub(crate) fn load() -> Settings {
    let text = folder().and_then(|f| std::fs::read_to_string(f.join("settings.toml")).ok());
    let mut settings = Settings::from_text(&text.unwrap_or_default());
    settings.key = unseal(&settings.sealed_key).unwrap_or_default();
    settings
}

pub(crate) fn save(settings: &mut Settings) -> Result<(), String> {
    let failed = "No pude guardar la configuración";
    settings.sealed_key = if settings.key.is_empty() {
        String::new()
    } else {
        seal(&settings.key).ok_or(failed)?
    };
    let folder = folder().ok_or(failed)?;
    std::fs::create_dir_all(&folder).map_err(|_| failed)?;
    std::fs::write(folder.join("settings.toml"), settings.to_text()).map_err(|_| failed)?;
    Ok(())
}

/// The whole history file, whether or not new sentences are being kept.
pub(crate) fn history() -> History {
    History::new(folder().map(|f| f.join("history.jsonl")))
}

fn seal(secret: &str) -> Option<String> {
    let sealed = crypt(secret.as_bytes(), true)?;
    Some(sealed.iter().map(|b| format!("{b:02x}")).collect())
}

fn unseal(hex: &str) -> Option<String> {
    let bytes: Option<Vec<u8>> = (0..hex.len())
        .step_by(2)
        .map(|i| {
            hex.get(i..i + 2)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        })
        .collect();
    String::from_utf8(crypt(&bytes.filter(|b| !b.is_empty())?, false)?).ok()
}

fn crypt(data: &[u8], protect: bool) -> Option<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(data.len()).ok()?,
        pbData: data.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: std::ptr::null_mut(),
    };
    // SAFETY: the input outlives the call, which only reads it; the output is
    // allocated by Windows and freed here.
    unsafe {
        let ok = if protect {
            CryptProtectData(
                &input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        };
        if ok == 0 || output.pbData.is_null() {
            return None;
        }
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(output.pbData.cast());
        Some(bytes)
    }
}
