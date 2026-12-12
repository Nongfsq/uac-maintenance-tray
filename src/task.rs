//! The logon task: the only way the tray gets administrator rights without a prompt.
//! Registered once by the elevated install; the user may read and run it, not change it.
use windows::{
    Win32::System::{Com::*, TaskScheduler::*, Variant::VARIANT},
    core::*,
};

pub const NAME: &str = "UAC Maintenance Tray";

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The task definition. `logon` adds the sign-in trigger; without it the task only runs
/// on demand (when the installed exe is opened by hand).
pub fn xml(exe: &str, sid: &str, logon: bool) -> String {
    let (exe, sid) = (escape(exe), escape(sid));
    let trigger = if logon { format!("<LogonTrigger><Enabled>true</Enabled><Delay>PT2S</Delay><UserId>{sid}</UserId></LogonTrigger>") } else { String::new() };
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
<RegistrationInfo><Author>UAC Maintenance Tray</Author><Description>Starts UAC Maintenance Tray as administrator.</Description></RegistrationInfo>
<Triggers>{trigger}</Triggers>
<Principals><Principal id="Author"><UserId>{sid}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><AllowHardTerminate>true</AllowHardTerminate><StartWhenAvailable>false</StartWhenAvailable><AllowStartOnDemand>true</AllowStartOnDemand><Enabled>true</Enabled><ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>4</Priority><IdleSettings><StopOnIdleEnd>false</StopOnIdleEnd><RestartOnIdle>false</RestartOnIdle></IdleSettings></Settings>
<Actions Context="Author"><Exec><Command>"{exe}"</Command><Arguments>--tray</Arguments></Exec></Actions>
</Task>"#
    )
}

/// Administrators and SYSTEM own the task; the user may read and run it.
pub fn sddl(sid: &str) -> String {
    format!("D:P(A;;FA;;;BA)(A;;FA;;;SY)(A;;GRGX;;;{sid})")
}

fn folder() -> Result<ITaskFolder> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        service.Connect(&VARIANT::default(), &VARIANT::default(), &VARIANT::default(), &VARIANT::default())?;
        service.GetFolder(&BSTR::from("\\"))
    }
}

pub fn register(exe: &str, sid: &str, logon: bool) -> Result<()> {
    unsafe {
        folder()?.RegisterTask(
            &BSTR::from(NAME),
            &BSTR::from(xml(exe, sid, logon)),
            TASK_CREATE_OR_UPDATE.0,
            &VARIANT::default(),
            &VARIANT::default(),
            TASK_LOGON_INTERACTIVE_TOKEN,
            &VARIANT::from(sddl(sid).as_str()),
        )?;
    }
    Ok(())
}

fn get() -> Result<IRegisteredTask> {
    unsafe { folder()?.GetTask(&BSTR::from(NAME)) }
}

pub fn exists() -> bool {
    get().is_ok()
}

/// Whether the sign-in trigger is present.
pub fn starts_at_logon() -> bool {
    (|| -> Result<bool> {
        let triggers = unsafe { get()?.Definition()?.Triggers()? };
        let mut n = 0;
        unsafe { triggers.Count(&mut n)? };
        Ok(n > 0)
    })()
    .unwrap_or(false)
}

/// Starts the tray through the task: elevated, without a prompt.
pub fn run() -> Result<()> {
    unsafe { get()?.Run(&VARIANT::default()).map(|_| ()) }
}

pub fn delete() -> Result<()> {
    match unsafe { folder()?.DeleteTask(&BSTR::from(NAME), 0) } {
        Err(e) if e.code() == windows::Win32::Foundation::ERROR_FILE_NOT_FOUND.to_hresult() => Ok(()),
        r => r,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_task_runs_the_installed_exe_elevated_for_one_user() {
        let x = xml(r"C:\Program Files\UAC Maintenance Tray\uac-maintenance-tray.exe", "S-1-5-21-1-2-3-1001", true);
        assert!(x.contains(r#"<Command>"C:\Program Files\UAC Maintenance Tray\uac-maintenance-tray.exe"</Command>"#));
        assert!(x.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(x.contains("<LogonType>InteractiveToken</LogonType>"));
        assert!(x.contains("<LogonTrigger><Enabled>true</Enabled><Delay>PT2S</Delay><UserId>S-1-5-21-1-2-3-1001</UserId>"));
        assert!(x.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(x.contains("<Arguments>--tray</Arguments>"));
    }

    #[test]
    fn without_autostart_the_task_has_no_trigger() {
        let x = xml(r"C:\x.exe", "S-1-5-21-1", false);
        assert!(x.contains("<Triggers></Triggers>"));
        assert!(x.contains("<AllowStartOnDemand>true</AllowStartOnDemand>"));
    }

    #[test]
    fn paths_are_escaped() {
        let x = xml(r#"C:\a&b<c>"d.exe"#, "S-1", true);
        assert!(x.contains(r#"C:\a&amp;b&lt;c&gt;&quot;d.exe"#));
    }

    #[test]
    fn the_user_may_run_but_not_change_the_task() {
        assert_eq!(sddl("S-1-5-21-9"), "D:P(A;;FA;;;BA)(A;;FA;;;SY)(A;;GRGX;;;S-1-5-21-9)");
    }
}
