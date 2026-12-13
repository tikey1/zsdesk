//! Shell services shared by the file manager (folder picking, item shell verbs,
//! and the sign-in registry value). These were previously hosted in the
//! desktop module; the folder side keeps them after that module was retired.

use std::path::{Path, PathBuf};

use windows::{
    core::{w, Result, PCWSTR},
    Win32::{
        Foundation::HWND,
        System::{
            Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER},
            Ole::IDropTarget,
            Registry::{RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ},
            SystemServices::{SFGAO_FLAGS, SFGAO_GHOSTED},
        },
        UI::{
            Shell::{
                Common::{ITEMIDLIST, STRRET},
                FileOpenDialog, IEnumIDList, IFileOpenDialog, IShellFolder, IShellItem, ILCombine,
                SHBindToParent, SHGetKnownFolderPath, ShellExecuteExW, StrRetToStrW,
                FOLDERID_Desktop, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, KF_FLAG_DEFAULT,
                SEE_MASK_INVOKEIDLIST, SHCONTF_FOLDERS, SHCONTF_INCLUDEHIDDEN, SHCONTF_NONFOLDERS,
                SHGDN_FOREDITING, SHGDN_INFOLDER, SHGDN_NORMAL, SHELLEXECUTEINFOW,
                SIGDN_FILESYSPATH,
            },
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
};

use crate::shell::menu::items_ui_object;

/// The data object for dragging or copying items.
pub fn data_object(owner: HWND, pidls: &[Vec<u8>]) -> Result<windows::Win32::System::Com::IDataObject> {
    items_ui_object(owner, pidls)
}

/// Drop target of a folder item (Shell copy/move semantics).
pub fn item_drop_target(owner: HWND, pidl: &[u8]) -> Result<IDropTarget> {
    items_ui_object(owner, &[pidl.to_vec()])
}

/// Background folder for "新建" / "粘贴" in a folder view.
pub fn folder_for_path(path: &Path) -> Result<IShellFolder> {
    let item: IShellItem = unsafe { crate::shell::shell_item(&zsdesk_core::model::explorer::ShellLocation::Path(path.to_path_buf()))? };
    unsafe { item.BindToHandler(None, &windows::Win32::UI::Shell::BHID_SFObject) }
}

fn display_name(folder: &IShellFolder, child: *const ITEMIDLIST, flags: u32) -> Option<String> {
    let mut value = STRRET::default();
    unsafe { folder.GetDisplayNameOf(child, windows::Win32::UI::Shell::SHGDNF(flags), &mut value) }.ok()?;
    let mut text = windows::core::PWSTR::null();
    unsafe { StrRetToStrW(&mut value, Some(child), &mut text) }.ok()?;
    Some(unsafe { crate::shell::take(text) })
}

/// A SendTo destination. Only the three fields the SendTo menu needs are kept,
/// so this stays independent of the retired desktop module's full `ShellEntry`.
pub struct SendToEntry {
    pub name: String,
    pub pidl: Vec<u8>,
    pub ghosted: bool,
}

/// Enumerates a SendTo folder into destination entries.
///
/// Every entry carries a desktop-absolute PIDL (parent + child combined), which
/// is what the drop target expects. Handing over only the relative child PIDL
/// would resolve against the wrong folder and send to the wrong destination.
pub fn enumerate_sendto_folder(path: &Path) -> Result<Vec<SendToEntry>> {
    let item: IShellItem = unsafe { crate::shell::shell_item(&zsdesk_core::model::explorer::ShellLocation::Path(path.to_path_buf()))? };
    let parent = crate::shell::pidl::item_pidl(&item).unwrap_or_else(|| vec![0, 0]);
    let folder: IShellFolder = unsafe { item.BindToHandler(None, &windows::Win32::UI::Shell::BHID_SFObject)? };
    // Include hidden items so ghosted/desktop.ini entries can be filtered by the caller.
    let flags = (SHCONTF_FOLDERS.0 | SHCONTF_NONFOLDERS.0 | SHCONTF_INCLUDEHIDDEN.0) as u32;
    let mut items = None;
    unsafe { folder.EnumObjects(HWND::default(), flags, &mut items) }.ok()?;
    let Some(items) = items else { return Ok(Vec::new()) };
    let mut entries = Vec::new();
    loop {
        let mut child = [std::ptr::null_mut::<ITEMIDLIST>()];
        let mut fetched = 0u32;
        if unsafe { items.Next(&mut child, Some(&mut fetched)) }.is_err() || fetched == 0 || child[0].is_null() { break; }
        let absolute = unsafe { ILCombine(Some(parent.as_ptr().cast()), Some(child[0])) };
        if !absolute.is_null() {
            let pidl = crate::shell::pidl::pidl_bytes(absolute);
            unsafe { CoTaskMemFree(Some(absolute.cast())) };
            if let Some(name) = display_name(&folder, child[0], SHGDN_NORMAL.0 as u32) {
                let mut attrs = SFGAO_FLAGS(SFGAO_GHOSTED.0);
                let children = [child[0] as *const ITEMIDLIST];
                let _ = unsafe { folder.GetAttributesOf(&children, &mut attrs.0 as *mut u32 as *mut _) };
                let ghosted = attrs.0 & SFGAO_GHOSTED.0 != 0;
                entries.push(SendToEntry { name, pidl, ghosted });
            }
        }
        unsafe { CoTaskMemFree(Some(child[0].cast())) };
        if entries.len() >= 3000 { break; }
    }
    Ok(entries)
}

/// Renames through the parent folder (`IShellFolder::SetNameOf`).
pub fn rename(owner: HWND, pidl: &[u8], name: &str) -> Result<()> {
    let mut last: *mut ITEMIDLIST = std::ptr::null_mut();
    let parent: IShellFolder = unsafe { SHBindToParent(pidl.as_ptr().cast(), Some(&mut last))? };
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let mut out: *mut ITEMIDLIST = std::ptr::null_mut();
    unsafe { parent.SetNameOf(Some(owner), last, PCWSTR(wide.as_ptr()), windows::Win32::UI::Shell::SHGDNF((SHGDN_INFOLDER.0 | SHGDN_FOREDITING.0) as u32), Some(&mut out))? };
    if !out.is_null() { unsafe { CoTaskMemFree(Some(out.cast())) }; }
    Ok(())
}

/// Opens an item with its default verb (works for virtual items too).
pub fn open(owner: HWND, pidl: &[u8], verb: Option<&str>) -> Result<()> {
    let verb: Option<Vec<u16>> = verb.map(|v| v.encode_utf16().chain(Some(0)).collect());
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_INVOKEIDLIST, hwnd: owner,
        lpVerb: verb.as_ref().map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr())), nShow: SW_SHOWNORMAL.0,
        lpIDList: pidl.as_ptr() as *mut _, ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }
}

/// Resolves a Shell known folder to a filesystem path.
pub(crate) fn known_folder(id: &windows::core::GUID) -> Option<PathBuf> {
    let path = unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()? };
    Some(PathBuf::from(unsafe { crate::shell::take(path) }))
}

/// The user's Desktop folder path (a Shell known folder).
pub fn user_desktop() -> Option<PathBuf> {
    known_folder(&FOLDERID_Desktop)
}

/// Folder picker ("选择要映射的文件夹").
pub fn pick_folder(owner: HWND, title: &str) -> Option<PathBuf> {
    let dialog: IFileOpenDialog = unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()? };
    let title: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let options = dialog.GetOptions().ok()?;
        dialog.SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
        let _ = dialog.SetTitle(PCWSTR(title.as_ptr()));
        dialog.Show(Some(owner)).ok()?;
        let item = dialog.GetResult().ok()?;
        let path = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        Some(PathBuf::from(crate::shell::take(path)))
    }
}

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

pub fn autostart_command(value_name: &str) -> Result<Option<String>> {
    let name: Vec<u16> = value_name.encode_utf16().chain(Some(0)).collect();
    let mut size = 0;
    let status = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, PCWSTR(name.as_ptr()), RRF_RT_REG_SZ, None, None, Some(&mut size)) };
    if status.0 == 2 { return Ok(None); }
    status.ok()?;
    if !(2..=65_536).contains(&size) || size % 2 != 0 {
        return Err(windows::core::Error::new(windows::core::HRESULT(0x8007000Du32 as i32), "登录启动项格式无效"));
    }
    let mut buffer = vec![0u16; size as usize / 2 + 1];
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, PCWSTR(name.as_ptr()), RRF_RT_REG_SZ, None,
        Some(buffer.as_mut_ptr().cast()), Some(&mut size)) }.ok()?;
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    Ok(Some(String::from_utf16_lossy(&buffer[..end])))
}

/// Commands include both the absolute executable and explicit profile directory.
/// Extra arguments or another executable/profile never count as owned state.
pub fn autostart_owned(current: &str, expected: &str) -> bool {
    !expected.trim().is_empty() && current.trim().eq_ignore_ascii_case(expected.trim())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AutostartChange { Unchanged, Write, Delete }
fn autostart_change(current: Option<&str>, expected: &str, enabled: bool) -> Result<AutostartChange> {
    if expected.trim().is_empty() || current.is_some_and(|value| !autostart_owned(value, expected)) {
        return Err(windows::core::Error::new(windows::core::HRESULT(0x800700B7u32 as i32), "登录启动项属于另一安装或配置，现有设置已保留"));
    }
    Ok(match (current.is_some(), enabled) {
        (true, false) => AutostartChange::Delete, (false, true) => AutostartChange::Write, _ => AutostartChange::Unchanged,
    })
}

/// Changes only an absent entry or the exact command owned by this installation
/// and profile. Conflicting entries are neither replaced nor removed.
pub fn set_autostart(value_name: &str, expected: &str, enabled: bool) -> Result<()> {
    let current = autostart_command(value_name)?;
    let change = autostart_change(current.as_deref(), expected, enabled)?;
    if change == AutostartChange::Unchanged { return Ok(()); }
    // A second read prevents acting on an entry changed while the menu was open.
    if autostart_command(value_name)? != current {
        return Err(windows::core::Error::new(windows::core::HRESULT(0x800700AAu32 as i32), "登录启动项已变化，请重新打开设置"));
    }
    let name: Vec<u16> = value_name.encode_utf16().chain(Some(0)).collect();
    match change {
        AutostartChange::Write => {
            let data: Vec<u16> = expected.encode_utf16().chain(Some(0)).collect();
            unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, PCWSTR(name.as_ptr()), REG_SZ.0, Some(data.as_ptr().cast()), (data.len() * 2) as u32) }.ok()
        }
        AutostartChange::Delete => unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, PCWSTR(name.as_ptr())) }.ok(),
        AutostartChange::Unchanged => Ok(()),
    }
}

/// Opens an executable or shortcut through the local Windows Shell.
/// Returns `Some` once the request has been submitted (even on error), so the
/// caller does not start the same item a second time.
pub fn try_open_program(path: &Path, verb: Option<&str>) -> Option<Result<()>> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::UI::Shell::ShellExecuteW;
    let ext = path.extension()?;
    if !path.is_absolute()
        || !(ext.eq_ignore_ascii_case("exe") || ext.eq_ignore_ascii_case("lnk"))
        || verb.is_some_and(|value| !value.eq_ignore_ascii_case("open"))
        || !path.is_file()
    {
        return None;
    }
    let file: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // `encode_wide` belongs to OsStr; a plain &str has no such method.
    let operation: Vec<u16> = std::ffi::OsStr::new(verb.unwrap_or("open"))
        .encode_wide()
        .chain(Some(0))
        .collect();
    let launched = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(operation.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // ShellExecuteW returns HINSTANCE: a value > 32 means success, otherwise
    // the value itself is a shell error code. Preserve the Option<Result<()>>
    // contract so the three call sites need no change.
    Some(if launched.0 as isize > 32 {
        Ok(())
    } else {
        Err(windows::core::Error::from_hresult(
            windows::core::HRESULT::from_win32(launched.0 as u32),
        ))
    })
}

#[cfg(test)]
mod autostart_tests {
    use super::*;
    const OWN: &str = r#""C:\Apps\ZSDesk\ZSDesk.exe" --profile-dir "C:\Profiles\Main""#;
    #[test]
    fn only_the_exact_executable_and_profile_can_be_changed() {
        assert_eq!(autostart_change(None, OWN, true).unwrap(), AutostartChange::Write);
        assert_eq!(autostart_change(Some(OWN), OWN, true).unwrap(), AutostartChange::Unchanged);
        assert_eq!(autostart_change(Some(OWN), OWN, false).unwrap(), AutostartChange::Delete);
        assert_eq!(autostart_change(None, OWN, false).unwrap(), AutostartChange::Unchanged);
        assert!(autostart_owned(&OWN.to_ascii_lowercase(), OWN));
        for foreign in [OWN.replace("Main", "Other"), OWN.replace("ZSDesk.exe", "Other.exe"),
            format!("{OWN} --other")] {
            assert!(!autostart_owned(&foreign, OWN));
            assert!(autostart_change(Some(&foreign), OWN, true).is_err());
            assert!(autostart_change(Some(&foreign), OWN, false).is_err());
        }
        assert!(!autostart_owned("", ""));
    }
}
