<p align="center">
  <img src="assets/uac-maintenance-tray.svg" width="128" alt="UAC Maintenance Tray shield logo">
</p>

<h1 align="center">UAC Maintenance Tray</h1>

<p align="center">Approve one prompt at install. After that, Windows stops asking.</p>

<p align="center"><a href="README.zh-CN.md">简体中文</a></p>

<p align="center">
  <img src="docs/design/screenshots/panel-silent-en.png" width="360" alt="The tray panel: one shield switch, on, labelled Silent, beside a settings tile">
</p>

> [!WARNING]
> With silent elevation on, **any program you run can get administrator rights without a
> prompt**, malware included. Use it only on a machine you alone control.

## What changes

- **One prompt, once.** Setup asks Windows a single time. From then on, an administrator's
  elevation requests go through without the consent dialog
  (`ConsentPromptBehaviorAdmin = 0`). `EnableLUA` stays on, so programs still start
  unelevated and still have to ask.
- **Already running when you sign in.** A scheduled task starts the tray elevated at logon,
  with no prompt. Opening the app again brings up the running tray instead of asking.
- **One switch is the whole interface.** Click the shield in the notification area: the
  switch's position, colour and mark are the state. Hover anything for a one-line bubble;
  everything else is on the settings page.
- **Your other tools win.** If Group Policy, an administrator or another program sets a
  different value, the tray does not write it back. It turns its own switch off and tells
  you.

## The shield

| | State |
|---|---|
| <img src="docs/design/screenshots/panel-silent-en.png" width="300" alt="Silent"> | **Silent.** Prompts are off, and the tray keeps them off. |
| <img src="docs/design/screenshots/panel-ask-en.png" width="300" alt="Ask"> | **Ask.** Prompts are on. Press the switch to silence them. |
| <img src="docs/design/screenshots/panel-changed-en.png" width="300" alt="Reverted"> | **Reverted.** Something else changed the value. The tray stepped aside; press to take it back. |
| <img src="docs/design/screenshots/panel-uac-off-en.png" width="300" alt="UAC disabled"> | **UAC disabled.** `EnableLUA = 0`. Nothing to do, so the tray does nothing. |

The tray icon carries the same mark. Left-click opens the panel, right-click a short menu.
**Esc** goes back from settings, then closes the panel.

<img src="docs/design/screenshots/panel-settings-en.png" width="360" alt="Settings: start with Windows, theme, language, a legend of the four states, uninstall and quit">

Settings: start with Windows, theme, language (follow Windows, English, Chinese), a legend
of the four states, and uninstall and quit at the bottom.

## Install

1. Download `uac-maintenance-tray.exe` and `uac-maintenance-tray.exe.sha256` from the
   latest [release](https://github.com/Nongfsq/uac-maintenance-tray/releases/latest).
2. Check the hash matches the `.sha256` file:

   ```powershell
   (Get-FileHash .\uac-maintenance-tray.exe -Algorithm SHA256).Hash.ToLower()
   ```

3. Run the exe. *Silent* is chosen by default; press its tile for *Ask* instead.
4. Press **Install** and approve the Windows prompt.

<img src="docs/design/screenshots/setup-form-en.png" width="440" alt="Setup: Program Files, Logon and Silent tiles above the Install rail">

Setup copies the exe to `C:\Program Files\UAC Maintenance Tray\`, registers the logon task,
and closes itself. The download is no longer needed; running a newer one offers **Update**.
**Esc** cancels. The exe is unsigned, so SmartScreen may warn first.

### Coming from 1.x

1.x was a separate .NET app with a timed maintenance mode. Quit it, and end maintenance mode
if it is running, before installing 2.0; then delete its folder. If a 1.x restore task
(`UacMaintenanceTray-AutoRestore`) still puts the prompt back later, 2.0 shows *Reverted*;
press the switch once to take the setting back.

## Uninstall

Open the panel, then settings, press the dashed shield and confirm **Uninstall**. The tray
puts back the value it replaced (if the value is still its own), removes the logon task and
its settings, and the folder goes at the next restart.

If the tray is gone and prompts are still off, see
[manual recovery](docs/security-model.md#manual-recovery).

## What it will and won't touch

- It writes one Windows policy value, `ConsentPromptBehaviorAdmin`. Never `EnableLUA`,
  Defender, the firewall or SmartScreen.
- It elevates in exactly two ways: the install prompt, and the logon task that install
  registers. No service, driver, Run-key entry or self-update.
- The elevated tray reads code and settings only from places a standard user cannot write:
  `Program Files`, `HKLM\SOFTWARE\UacMaintenanceTray`, and strings built into the exe.
- It sends nothing anywhere. It keeps a short event log beside the exe.

Details: [security model](docs/security-model.md).

## Build

One Rust crate on the `windows` crate: Win32, Direct2D and DirectWrite, no runtime.

```powershell
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

Tests never touch the host's UAC policy; they also render every screen to
`target/ui-shots/`. Try install and uninstall only in Windows Sandbox or a disposable VM.
Releases are built by the `Release` workflow from an annotated tag.

## Documents

- [Security model](docs/security-model.md): what the app does to Windows, and recovery
- [Experience](docs/design/experience.md): layout, glyphs and motion
- [Decision 0001](docs/decisions/0001-rust-rewrite-silent-elevation.md): why 2.0 is a Rust rewrite
- [All documents](docs/README.md) · [Contributing](CONTRIBUTING.md) · [Security policy](SECURITY.md)

## Support

If this project is useful to you, you can buy me a coffee.

<a href="https://buymeacoffee.com/frankmenger"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" height="44"></a>

## License

[MIT](LICENSE). UAC Maintenance Tray is an independent project and is not affiliated with
or endorsed by Microsoft. Windows is a trademark of the Microsoft group of companies.
