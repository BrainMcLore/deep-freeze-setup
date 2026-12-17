use std::path::Path;
use windows::{
    core::{w, Interface, Result, GUID, HSTRING},
    Win32::{System::Com::*, UI::Shell::*},
};

unsafe fn create(dir: &Path, folder: &GUID) -> Result<()> {
    let path = SHGetKnownFolderPath(folder, KF_FLAG_CREATE, None)?;
    let base = path.to_string();
    CoTaskMemFree(Some(path.0.cast()));
    let base = std::path::PathBuf::from(base?);
    let file = base.join("Deep Freeze.lnk");
    let existed = file.exists();
    let dest = HSTRING::from(file.as_os_str());
    let exe = HSTRING::from(dir.join(super::EXE).as_os_str());
    let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
    link.SetPath(&exe)?;
    link.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
    link.SetDescription(w!("Deep Freeze Launcher - Minecraft 26.4mods"))?;
    link.SetIconLocation(&exe, 0)?;
    let persist: IPersistFile = link.cast()?;
    persist.Save(&dest, true)?;
    SHChangeNotify(
        if existed {
            SHCNE_UPDATEITEM
        } else {
            SHCNE_CREATE
        },
        SHCNF_PATHW,
        Some(dest.as_ptr().cast()),
        None,
    );
    let old = base.join("Deep Freeze Local.lnk");
    if old.is_file() {
        let legacy: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let stored: IPersistFile = legacy.cast()?;
        let path = HSTRING::from(old.as_os_str());
        let mut buf = [0u16; 1024];
        if stored.Load(&path, STGM_READ).is_ok()
            && legacy.GetPath(&mut buf, std::ptr::null_mut(), 0).is_ok()
        {
            let value = String::from_utf16_lossy(
                &buf[..buf.iter().position(|x| *x == 0).unwrap_or(buf.len())],
            );
            if value.eq_ignore_ascii_case(&dir.join("DeepFreezeLocal.exe").to_string_lossy())
                && std::fs::remove_file(old).is_ok()
            {
                SHChangeNotify(SHCNE_DELETE, SHCNF_PATHW, Some(path.as_ptr().cast()), None);
            }
        }
    }
    Ok(())
}
pub fn install(dir: &Path) -> bool {
    if !dir.join(super::EXE).is_file() {
        return false;
    }
    let dir = dir.to_owned();
    std::thread::spawn(move || unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
            return false;
        }
        let start = create(&dir, &FOLDERID_Programs);
        let desk = create(&dir, &FOLDERID_Desktop);
        CoUninitialize();
        start.is_ok() && desk.is_ok()
    })
    .join()
    .unwrap_or(false)
}
