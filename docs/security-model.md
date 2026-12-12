# Security model

Decision record: [0001 Rust rewrite with elevated autostart and silent elevation](decisions/0001-rust-rewrite-silent-elevation.md).

## What the product does to Windows

With *Silent elevation* on, the app sets
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System\ConsentPromptBehaviorAdmin`
to `0`: an administrator's elevation requests succeed without a consent prompt. `EnableLUA`
stays on, so programs still start unelevated and must ask; they just are not asked back.
Any program the user runs, including malware, can then obtain administrator rights
silently. That is the intended effect. Setup marks the *Silent* choice with a risk chip whose
bubble says so, and the README opens with the warning.

The app writes no other policy value. It never touches `EnableLUA`, Defender, the
firewall, SmartScreen, or execution policy.

## Elevation paths

There are exactly two:

1. **Install.** Setup runs unelevated. Install starts the same exe with the `runas` verb
   and `--install --silent on|off`: one standard UAC prompt the user approves or declines.
2. **The logon task** `UAC Maintenance Tray`, registered by that install:
   - logon trigger for the installing user only, 2 s delay;
   - `RunLevel HighestAvailable`, interactive token, no time limit;
   - runs `%ProgramFiles%\UAC Maintenance Tray\uac-maintenance-tray.exe --tray`;
   - security descriptor `D:P(A;;FA;;;BA)(A;;FA;;;SY)(A;;GRGX;;;<user SID>)`: the user may
     read and run the task, only administrators and SYSTEM may change it.

Launching the installed exe by hand runs that task (no prompt) or brings up the running
tray. There is no service, driver, Run-key entry, self-update, remote download, or
telemetry.

## What the elevated process trusts

The elevated tray reads code and settings only from places a standard user cannot write:

- its exe, under `%ProgramFiles%`;
- its state, under `HKLM\SOFTWARE\UacMaintenanceTray` (`WantSilent`, `Owned`, `Original`,
  `Theme`, `Language`);
- strings compiled into the exe (no language packs on disk).

It appends short event lines to `events.log` beside the exe (64 KiB cap). Nothing is sent
anywhere.

## Who owns the policy value

The tray records whether it wrote the current value (`Owned`) and the value it replaced
(`Original`). A watcher reacts to every change of the policy key:

| Observed | Tray does |
|---|---|
| `EnableLUA = 0` (UAC disabled) | nothing; it never writes while UAC is off |
| it owns the value and sees anything but `0` | stops owning it, turns its own switch off, notifies the user; never writes it back |
| switch on, value not yet `0` | writes `0`, saves the replaced value |
| switch on, value already `0` | adopts it, remembers no original (turning off restores the default `5`) |
| switch off while owning | writes the saved value back, or `5` |

So a later choice made by Group Policy, an administrator, or another tool always wins.
These rules are a pure function covered by unit tests against an in-memory store.

## Uninstall

Uninstall, from the tray's settings page, runs in the elevated tray:

1. if the app still owns the value, writes the saved value back;
2. deletes the logon task;
3. deletes `HKLM\SOFTWARE\UacMaintenanceTray`;
4. schedules the install folder for deletion at the next restart (a running exe cannot
   delete itself).

## Manual recovery

If the tray is gone and prompts are still off, from an elevated PowerShell:

```powershell
Set-ItemProperty -LiteralPath 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' -Name ConsentPromptBehaviorAdmin -Type DWord -Value 5
Unregister-ScheduledTask -TaskName 'UAC Maintenance Tray' -Confirm:$false -ErrorAction SilentlyContinue
Remove-Item -LiteralPath 'HKLM:\SOFTWARE\UacMaintenanceTray' -Recurse -Force -ErrorAction SilentlyContinue
```

`5` is the Windows default for administrators; an organization may use another value.

## Testing

Automated tests and CI never install, uninstall, or switch the policy on the host. Run
those only in Windows Sandbox or a disposable VM.
