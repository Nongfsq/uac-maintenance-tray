# 0001 Rust rewrite with elevated autostart and silent elevation

Status: accepted (2026-12-12, owner)

## Context

Version 1.x is a .NET 10 WinForms tray that switches `ConsentPromptBehaviorAdmin` to `0`
for a few hours and restores it through a SYSTEM scheduled task. Every switch shows a UAC
prompt, the tray never starts on its own, registry and task work goes through generated
PowerShell, and there are no tests. The owner wants:

- the program written entirely in Rust, with design, architecture and performance modeled
  on the sibling project frun (Win32 + Direct2D/DirectWrite, one small exe, no runtime);
- the tray to start at Windows logon as administrator without a prompt (option A);
- UAC to stop prompting by default, permanently (option B);
- anything that is not good to be rewritten or deleted rather than kept.

## Decision

1. **Stack.** One Rust crate on the `windows` crate (0.62), Direct2D/DirectWrite drawing,
   DWM backdrop and corners, no web view, no async runtime, no .NET. Release profile as
   frun: `opt-level = "s"`, LTO, one codegen unit, `panic = "abort"`, strip.
2. **Install once, then never prompt.** The first run shows a setup panel. Pressing
   Install starts the same exe with `runas` and `--install`: the only UAC prompt the
   product ever shows. The install copies the exe to
   `%ProgramFiles%\UAC Maintenance Tray\`, writes state under
   `HKLM\SOFTWARE\UacMaintenanceTray`, and registers the scheduled task
   `UAC Maintenance Tray` (logon trigger for the installing user, `RunLevel Highest`,
   interactive token, no time limit; the user may read and run it but not change it).
3. **A: elevated tray.** The task starts the tray elevated at every logon. Launching the
   installed exe by hand runs the task instead of prompting, or summons the running tray.
4. **B: silent elevation on by default.** The elevated tray keeps
   `ConsentPromptBehaviorAdmin = 0` while *Silent elevation* is on, and saves the value it
   replaced. Turning it off writes the saved value back (default `5`).
5. **A later choice made elsewhere wins.** The tray records that it wrote `0`. If it then
   observes another value (Group Policy, an administrator, another tool), it does not
   write again: it turns its own silent mode off and says so. This replaces 1.x's
   token-bound restore task with the same guarantee and no second elevated process.
6. **Deleted, not ported:** the timed maintenance mode and its SYSTEM restore task, the
   PowerShell runner, external JSON language packs (an elevated process must not read
   user-writable files), WinForms, .NET runtime notices, `Build-Release.ps1` and
   `Test-PublicRepo.ps1` (replaced by the release workflow and `tests/repo_hygiene.rs`).
7. **Not copied from frun:** the HKCU `Run` key (cannot start an elevated program) and
   self-update (would be a network-fed elevated code path).
8. **Uninstall** from the tray: restore the saved value if this app still owns the policy,
   delete the task and the state key, and remove the install folder at the next restart.

## Consequences

- With silent elevation on, any program running under this administrator account can gain
  administrator rights without a prompt, malware included. `EnableLUA` stays on, so
  programs still start unelevated and standard accounts are unaffected. README and
  `docs/SECURITY-MODEL.md` state this plainly.
- The exe that the elevated task runs must live where only administrators can write;
  the install never points the task at the downloaded copy.
- Domain Group Policy can override the value; the tray reports what Windows actually has.
- Tests cover the policy rules, task XML, locales and repository hygiene through pure
  functions and an in-memory store; nothing in tests or CI writes the real policy.
