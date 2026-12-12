<p align="center">
  <img src="assets/uac-maintenance-tray.svg" width="144" alt="UAC Maintenance Tray shield logo">
</p>

<h1 align="center">UAC Maintenance Tray</h1>

<p align="center">Approve one prompt at install. After that, Windows stops asking.</p>

<p align="center"><a href="README.zh-CN.md">简体中文说明</a></p>

> [!WARNING]
> With silent elevation on, **any program you run can get administrator rights without a
> prompt**, malware included. Use it only on a machine you alone control.

## What it does

- Turns the UAC administrator consent prompt off (`ConsentPromptBehaviorAdmin = 0`) and
  keeps it off. `EnableLUA` stays on.
- Starts with Windows, already elevated, through a scheduled task: no prompt at logon.
- Puts a shield in the notification area. Click it for one control: a shield switch that
  is the state. Hover any control for what it means; settings (start with Windows, theme,
  language, uninstall) are one tap away.
- Steps aside when someone else changes the setting. If Group Policy, an administrator or
  another tool sets a different value, the tray turns its own switch off and tells you
  instead of fighting back.

One small native exe written in Rust (Win32, Direct2D). No .NET, no service, no
telemetry, no self-update.

## Install

1. Download `uac-maintenance-tray.exe` and `uac-maintenance-tray.exe.sha256` from the
   latest [GitHub Release](https://github.com/Nongfsq/uac-maintenance-tray/releases).
2. Check the hash:

   ```powershell
   (Get-FileHash .\uac-maintenance-tray.exe -Algorithm SHA256).Hash.ToLower()
   ```

3. Run the exe. Setup opens; the *Silent* tile (UAC prompts off) is on by default.
4. Press the **Install** rail and approve the one Windows prompt. Setup closes itself
   when it is done; **Esc** cancels.

Setup copies the exe to `C:\Program Files\UAC Maintenance Tray\` and registers the logon
task. The downloaded file is no longer needed. Running a newer download offers **Update**.

The exe is unsigned, so SmartScreen may warn before setup opens.

## Use

| Shield | Meaning |
|---|---|
| filled, bolt | UAC prompts off |
| outline, dot | UAC prompts on |
| outline, `!` | changed elsewhere |
| outline, slash | UAC disabled (`EnableLUA = 0`), hands off |

Left-click opens the panel, right-click a short menu. **Esc** goes back from settings, then
closes the panel.

## Uninstall

Open the panel, then settings, press the dashed shield, then **Uninstall**. The tray restores the value it
replaced (when it still owns it), removes the logon task and its settings, and the folder
goes at the next restart.

Manual recovery, if the tray is gone: see [Security model](docs/SECURITY-MODEL.md#manual-recovery).

## Build

Rust stable on Windows (MSVC toolchain for release builds):

```powershell
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

Tests never touch the host's UAC policy. Try install and uninstall only in Windows Sandbox
or a disposable VM. Releases come from the `Release` workflow on an annotated tag.

## Documents

- [Security model](docs/SECURITY-MODEL.md)
- [Tray experience: layout and motion](docs/ux/tray-experience.md)
- [Decision 0001: Rust rewrite](docs/decisions/0001-rust-rewrite-silent-elevation.md)
- [Contributing](CONTRIBUTING.md) · [Security policy](SECURITY.md)

## Support

If this project is useful to you, you can buy me a coffee.

<a href="https://buymeacoffee.com/frankmenger"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" height="44"></a>

## License

[MIT](LICENSE). UAC Maintenance Tray is an independent project and is not affiliated with
or endorsed by Microsoft. Windows is a trademark of the Microsoft group of companies.
