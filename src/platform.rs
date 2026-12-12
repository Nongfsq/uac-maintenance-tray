//! Small pieces of Windows: theme, accent, reduced motion, monitors, popup windows and icons.
use crate::gfx::Color;
use std::mem::size_of;
use windows::{
    Win32::{
        Foundation::*,
        Globalization::GetUserDefaultUILanguage,
        Graphics::{Dwm::*, Gdi::*},
        System::{LibraryLoader::GetModuleHandleW, Registry::*},
        UI::{Controls::MARGINS, HiDpi::*, WindowsAndMessaging::*},
    },
    core::*,
};

const PERSONALIZE: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");

pub fn system_is_chinese() -> bool {
    unsafe { GetUserDefaultUILanguage() & 0x3FF == 0x04 }
}

fn hkcu_dword(key: PCWSTR, name: PCWSTR) -> Option<u32> {
    let (mut value, mut size) = (0u32, size_of::<u32>() as u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_DWORD, None, Some(&mut value as *mut _ as _), Some(&mut size)) }.ok().ok().map(|_| value)
}

/// Apps in light mode (Settings > Personalization > Colors).
pub fn apps_light() -> bool {
    hkcu_dword(PERSONALIZE, w!("AppsUseLightTheme")).is_some_and(|v| v != 0)
}

/// The taskbar's own mode, which the tray icon must contrast with.
pub fn taskbar_light() -> bool {
    hkcu_dword(PERSONALIZE, w!("SystemUsesLightTheme")).is_some_and(|v| v != 0)
}

/// The accent colour: a lighter step on dark surfaces, a darker one on light, as Windows does.
pub fn system_accent(dark: bool) -> Option<Color> {
    let (mut palette, mut size) = ([0u8; 32], 32u32);
    let ok = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent"),
            w!("AccentPalette"),
            RRF_RT_REG_BINARY,
            None,
            Some(palette.as_mut_ptr() as _),
            Some(&mut size),
        )
        .is_ok()
    };
    let at = if dark { 4 } else { 16 };
    (ok && size == 32).then(|| Color(palette[at] as f32 / 255.0, palette[at + 1] as f32 / 255.0, palette[at + 2] as f32 / 255.0, 1.0))
}

/// Settings > Accessibility > Visual effects > Animation effects is off.
pub fn reduced_motion() -> bool {
    let mut on = BOOL(1);
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as _), Default::default());
    }
    !on.as_bool()
}

pub struct Screen {
    pub work: RECT,
    pub full: RECT,
    pub scale: f32,
}

/// The monitor under the pointer, or the primary one.
pub fn screen(primary: bool) -> Screen {
    unsafe {
        let mut pt = POINT::default();
        if !primary {
            let _ = GetCursorPos(&mut pt);
        }
        let mon = MonitorFromPoint(pt, if primary { MONITOR_DEFAULTTOPRIMARY } else { MONITOR_DEFAULTTONEAREST });
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(mon, &mut mi);
        let (mut dx, mut dy) = (96u32, 96u32);
        let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        Screen { work: mi.rcWork, full: mi.rcMonitor, scale: dx as f32 / 96.0 }
    }
}

pub fn dpi_aware() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

/// A borderless window drawn by the app, with the system's acrylic backdrop, rounded
/// corners and shadow. `tool` keeps it off the taskbar.
pub fn popup(class: PCWSTR, proc: WNDPROC, tool: bool) -> Result<HWND> {
    unsafe {
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: proc,
            hInstance: inst,
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: LoadIconW(Some(inst), PCWSTR(1 as _)).unwrap_or_default(),
            ..Default::default()
        });
        let ex = if tool { WS_EX_TOOLWINDOW | WS_EX_TOPMOST } else { WS_EX_APPWINDOW };
        let hwnd = CreateWindowExW(ex, class, w!("UAC Maintenance Tray"), WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX, 0, 0, 0, 0, None, None, Some(inst), None)?;
        let v = DWMSBT_TRANSIENTWINDOW.0;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_SYSTEMBACKDROP_TYPE, &v as *const _ as _, 4);
        let round = DWMWCP_ROUND.0;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as _, 4);
        let _ = DwmExtendFrameIntoClientArea(hwnd, &MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 });
        Ok(hwnd)
    }
}

pub fn set_dark(hwnd: HWND, dark: bool) {
    let v = dark as i32;
    unsafe {
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &v as *const _ as _, 4);
    }
}

/// Lets a message from an unelevated process through to an elevated window.
pub fn allow_message(hwnd: HWND, msg: u32) {
    unsafe {
        let _ = ChangeWindowMessageFilterEx(hwnd, msg, MSGFLT_ALLOW, None);
    }
}

/// An icon from straight-alpha BGRA pixels, top row first.
pub fn make_icon(size: u32, bgra: &[u8]) -> HICON {
    unsafe {
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size as i32,
                biHeight: -(size as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let Ok(color) = CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else { return HICON::default() };
        std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
        let mask = CreateBitmap(size as i32, size as i32, 1, 1, None);
        let info = ICONINFO { fIcon: TRUE, hbmMask: mask, hbmColor: color, ..Default::default() };
        let icon = CreateIconIndirect(&info).unwrap_or_default();
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
        icon
    }
}

pub fn small_icon_size() -> u32 {
    unsafe { GetSystemMetrics(SM_CXSMICON).max(16) as u32 }
}
