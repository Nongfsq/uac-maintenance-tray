//! A short record of what the elevated process changed, kept beside the installed exe
//! where only administrators can write. Nothing else is logged; nothing leaves the machine.
use std::{fs, io::Write, path::PathBuf};

const CAP: u64 = 64 * 1024;

fn path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    // Only the installed copy logs; a downloaded copy running setup leaves no trace.
    (exe.parent()? == crate::install::install_dir()?.as_path()).then(|| exe.with_file_name("events.log"))
}

pub fn event(line: &str) {
    if cfg!(test) {
        return;
    }
    let Some(path) = path() else { return };
    if fs::metadata(&path).is_ok_and(|m| m.len() > CAP)
        && let Ok(text) = fs::read_to_string(&path)
    {
        let keep = &text[text.len() / 2..];
        let start = keep.find('\n').map_or(0, |i| i + 1);
        let _ = fs::write(&path, &keep[start..]);
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{} {line}", stamp());
    }
}

fn stamp() -> String {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}
