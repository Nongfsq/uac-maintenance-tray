//! `HKEY_LOCAL_MACHINE` values. The 64-bit view is always used, so a 32-bit build could not
//! read a redirected copy of the policy.
use windows::{
    Win32::{Foundation::*, System::Registry::*},
    core::*,
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn get_dword(key: &str, name: &str) -> Option<u32> {
    let (k, n) = (wide(key), wide(name));
    let (mut value, mut size) = (0u32, 4u32);
    let r = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(k.as_ptr()),
            PCWSTR(n.as_ptr()),
            RRF_RT_REG_DWORD | RRF_SUBKEY_WOW6464KEY,
            None,
            Some(&mut value as *mut _ as _),
            Some(&mut size),
        )
    };
    (r == ERROR_SUCCESS).then_some(value)
}

pub fn get_string(key: &str, name: &str) -> Option<String> {
    let (k, n) = (wide(key), wide(name));
    let mut buf = [0u16; 64];
    let mut size = (buf.len() * 2) as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(k.as_ptr()),
            PCWSTR(n.as_ptr()),
            RRF_RT_REG_SZ | RRF_SUBKEY_WOW6464KEY,
            None,
            Some(buf.as_mut_ptr() as _),
            Some(&mut size),
        )
    };
    if r != ERROR_SUCCESS {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

fn open(key: &str) -> Result<HKEY> {
    let k = wide(key);
    let mut h = HKEY::default();
    unsafe {
        RegCreateKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(k.as_ptr()), None, None, REG_OPTION_NON_VOLATILE, KEY_SET_VALUE | KEY_WOW64_64KEY, None, &mut h, None)
            .ok()?;
    }
    Ok(h)
}

pub fn set_dword(key: &str, name: &str, value: u32) -> Result<()> {
    let h = open(key)?;
    let n = wide(name);
    let r = unsafe { RegSetValueExW(h, PCWSTR(n.as_ptr()), None, REG_DWORD, Some(&value.to_le_bytes())) };
    unsafe {
        let _ = RegCloseKey(h);
    }
    r.ok()
}

pub fn set_string(key: &str, name: &str, value: &str) -> Result<()> {
    let h = open(key)?;
    let n = wide(name);
    let bytes: Vec<u8> = wide(value).iter().flat_map(|c| c.to_le_bytes()).collect();
    let r = unsafe { RegSetValueExW(h, PCWSTR(n.as_ptr()), None, REG_SZ, Some(&bytes)) };
    unsafe {
        let _ = RegCloseKey(h);
    }
    r.ok()
}

pub fn delete_value(key: &str, name: &str) -> Result<()> {
    let (k, n) = (wide(key), wide(name));
    let r = unsafe { RegDeleteKeyValueW(HKEY_LOCAL_MACHINE, PCWSTR(k.as_ptr()), PCWSTR(n.as_ptr())) };
    if r == ERROR_SUCCESS || r == ERROR_FILE_NOT_FOUND { Ok(()) } else { r.ok() }
}

pub fn delete_tree(key: &str) -> Result<()> {
    let k = wide(key);
    let r = unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(k.as_ptr())) };
    if r == ERROR_SUCCESS || r == ERROR_FILE_NOT_FOUND {
        let _ = unsafe { RegDeleteKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(k.as_ptr()), KEY_WOW64_64KEY.0, None) };
        Ok(())
    } else {
        r.ok()
    }
}

/// Blocks until a value under `key` changes; posts `msg` to `hwnd` each time. Runs on its
/// own thread for the life of the process.
pub fn watch(key: &'static str, hwnd: isize, msg: u32) {
    std::thread::spawn(move || unsafe {
        let k = wide(key);
        let mut h = HKEY::default();
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, PCWSTR(k.as_ptr()), None, KEY_NOTIFY | KEY_WOW64_64KEY, &mut h) != ERROR_SUCCESS {
            return;
        }
        while RegNotifyChangeKeyValue(h, false, REG_NOTIFY_CHANGE_LAST_SET, None, false) == ERROR_SUCCESS {
            use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
            if PostMessageW(Some(HWND(hwnd as _)), msg, WPARAM(0), LPARAM(0)).is_err() {
                break;
            }
        }
    });
}
