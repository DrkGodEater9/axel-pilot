//! Every program in the Start menu, Store apps included.

use windows::core::Result;
use windows::Win32::System::Com::{CoTaskMemFree, IBindCtx};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, SHGetKnownFolderItem,
    KF_FLAG_DEFAULT, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
};

/// `(name, what to open)`. Needs COM, which UI Automation initializes.
pub(crate) fn installed() -> Vec<(String, String)> {
    list().unwrap_or_default()
}

fn list() -> Result<Vec<(String, String)>> {
    let mut apps = Vec::new();
    // SAFETY: shell interfaces used as documented; COM is initialized.
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let items: IEnumShellItems = folder.BindToHandler(None::<&IBindCtx>, &BHID_EnumItems)?;
        loop {
            let mut next = [None];
            items.Next(&mut next, None)?;
            let Some(item) = next[0].take() else { break };
            let name = text(&item, SIGDN_NORMALDISPLAY);
            let id = text(&item, SIGDN_PARENTRELATIVEPARSING);
            if let (Some(name), Some(id)) = (name, id) {
                apps.push((name, format!("shell:AppsFolder\\{id}")));
            }
        }
    }
    Ok(apps)
}

/// # Safety
/// `item` must be a live shell item.
unsafe fn text(item: &IShellItem, kind: SIGDN) -> Option<String> {
    let raw = item.GetDisplayName(kind).ok()?;
    let text = raw.to_string().ok();
    CoTaskMemFree(Some(raw.0.cast_const().cast()));
    text
}
