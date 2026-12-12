//! Install, update and uninstall. Install runs once, elevated through the only UAC prompt
//! the product shows; everything after it runs from the copy under Program Files.
use crate::{policy, reg, task};
use std::{
    fs,
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        Foundation::*,
        Security::{Authorization::ConvertSidToStringSidW, *},
        Storage::FileSystem::*,
        System::{Com::CoTaskMemFree, Threading::*},
        UI::Shell::*,
    },
    core::*,
};

pub const FOLDER: &str = "UAC Maintenance Tray";
pub const EXE: &str = "uac-maintenance-tray.exe";

pub fn install_dir() -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_ProgramFiles, KNOWN_FOLDER_FLAG(0), None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        Some(PathBuf::from(s?).join(FOLDER))
    }
}

pub fn installed_exe() -> Option<PathBuf> {
    install_dir().map(|d| d.join(EXE))
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.as_os_str().to_string_lossy().eq_ignore_ascii_case(&b.as_os_str().to_string_lossy())
}

/// Whether this process is the installed copy.
pub fn is_installed_copy() -> bool {
    match (std::env::current_exe(), installed_exe()) {
        (Ok(me), Some(it)) => same_path(&me, &it),
        _ => false,
    }
}

/// Whether the installed copy holds the same bytes as this one.
pub fn installed_matches_me() -> bool {
    let (Ok(me), Some(it)) = (std::env::current_exe(), installed_exe()) else { return false };
    match (fs::read(me), fs::read(it)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Token {
    /// Running with administrator rights.
    Elevated,
    /// An administrator account running unelevated: it can approve a UAC prompt.
    Admin,
    /// A standard account (or UAC is off): it cannot install.
    Standard,
}

fn token() -> Option<HANDLE> {
    let mut h = HANDLE::default();
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut h).ok()? };
    Some(h)
}

pub fn token_kind() -> Token {
    let Some(h) = token() else { return Token::Standard };
    let mut size = 0u32;
    let (mut elevation, mut kind) = (TOKEN_ELEVATION::default(), TOKEN_ELEVATION_TYPE::default());
    unsafe {
        let elevated = GetTokenInformation(h, TokenElevation, Some(&mut elevation as *mut _ as _), size_of::<TOKEN_ELEVATION>() as u32, &mut size).is_ok()
            && elevation.TokenIsElevated != 0;
        let limited = GetTokenInformation(h, TokenElevationType, Some(&mut kind as *mut _ as _), size_of::<TOKEN_ELEVATION_TYPE>() as u32, &mut size).is_ok()
            && kind == TokenElevationTypeLimited;
        let _ = CloseHandle(h);
        if elevated {
            Token::Elevated
        } else if limited {
            Token::Admin
        } else {
            Token::Standard
        }
    }
}

/// The SID of the account this process runs as, as `S-1-5-…`.
pub fn user_sid() -> Option<String> {
    let h = token()?;
    unsafe {
        let mut size = 0u32;
        let _ = GetTokenInformation(h, TokenUser, None, 0, &mut size);
        let mut buf = vec![0u8; size as usize];
        let ok = GetTokenInformation(h, TokenUser, Some(buf.as_mut_ptr() as _), size, &mut size).is_ok();
        let _ = CloseHandle(h);
        if !ok {
            return None;
        }
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut text = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut text).ok()?;
        let s = text.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(text.0 as _)));
        s
    }
}

/// `--install`: copy, record the choice, register the task, start the tray. Runs elevated.
/// Returns a process exit code: 0 on success.
pub fn install(silent: bool) -> i32 {
    match try_install(silent) {
        Ok(()) => 0,
        Err((step, e)) => {
            crate::log::event(&format!("install failed at {step}: {e}"));
            step
        }
    }
}

fn try_install(silent: bool) -> std::result::Result<(), (i32, Error)> {
    let fail = |step: i32| move |e: Error| (step, e);
    if token_kind() != Token::Elevated {
        return Err((10, E_ACCESSDENIED.into()));
    }
    let dir = install_dir().ok_or((11, Error::from(E_FAIL)))?;
    let target = dir.join(EXE);
    let me = std::env::current_exe().map_err(|_| (12, Error::from(E_FAIL)))?;
    let sid = user_sid().ok_or((13, Error::from(E_FAIL)))?;
    let fresh = !target.exists();
    crate::app::close_running();
    if !same_path(&me, &target) {
        fs::create_dir_all(&dir).map_err(|_| (14, Error::from(E_ACCESSDENIED)))?;
        copy_over(&me, &target).map_err(|_| (15, Error::from(E_ACCESSDENIED)))?;
    }
    let undo = |code: i32| {
        move |e: Error| {
            if fresh {
                let _ = fs::remove_dir_all(install_dir().unwrap_or_default());
            }
            (code, e)
        }
    };
    let logon = !task::exists() || task::starts_at_logon();
    task::register(&target.to_string_lossy(), &sid, logon).map_err(undo(16))?;
    crate::log::event(&format!("installed {} for {sid}", env!("CARGO_PKG_VERSION")));
    policy::set_silent(&mut policy::Registry, silent).map_err(fail(17))?;
    task::run().map_err(fail(18))?;
    Ok(())
}

/// The running exe can't be overwritten, but it can be moved aside.
fn copy_over(from: &Path, to: &Path) -> std::io::Result<()> {
    if to.exists() {
        let old = to.with_extension("old");
        let _ = fs::remove_file(&old);
        fs::rename(to, &old)?;
        schedule_delete(&old);
    }
    fs::copy(from, to).map(|_| ())
}

fn schedule_delete(p: &Path) {
    if fs::remove_file(p).is_err() {
        let w: Vec<u16> = p.as_os_str().to_string_lossy().encode_utf16().chain([0]).collect();
        unsafe {
            let _ = MoveFileExW(PCWSTR(w.as_ptr()), PCWSTR::null(), MOVEFILE_DELAY_UNTIL_REBOOT);
        }
    }
}

/// From the elevated tray: give the policy back, remove the task, the state and the files.
pub fn uninstall() -> Result<()> {
    let mut store = policy::Registry;
    policy::set_silent(&mut store, false)?;
    task::delete()?;
    reg::delete_tree(policy::STATE_KEY)?;
    crate::log::event("uninstalled");
    if let Some(dir) = install_dir() {
        if let Ok(entries) = fs::read_dir(&dir) {
            for e in entries.flatten() {
                schedule_delete(&e.path());
            }
        }
        let w: Vec<u16> = dir.as_os_str().to_string_lossy().encode_utf16().chain([0]).collect();
        unsafe {
            let _ = MoveFileExW(PCWSTR(w.as_ptr()), PCWSTR::null(), MOVEFILE_DELAY_UNTIL_REBOOT);
        }
    }
    Ok(())
}

/// Starts `--install` through `runas`: the UAC prompt. Returns the process to wait on, or
/// `None` when the owner said No.
pub fn elevate_install(silent: bool) -> std::result::Result<Option<HANDLE>, Error> {
    let exe = std::env::current_exe().map_err(|_| Error::from(E_FAIL))?;
    let file: Vec<u16> = exe.as_os_str().to_string_lossy().encode_utf16().chain([0]).collect();
    let args: Vec<u16> = format!("--install --silent {}", if silent { "on" } else { "off" }).encode_utf16().chain([0]).collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: windows::Win32::UI::WindowsAndMessaging::SW_HIDE.0,
        ..Default::default()
    };
    match unsafe { ShellExecuteExW(&mut info) } {
        Ok(()) => Ok(Some(info.hProcess)),
        Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => Ok(None),
        Err(e) => Err(e),
    }
}
