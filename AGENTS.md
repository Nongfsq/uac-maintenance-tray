# Repository agent guidance

Project profile: [docs/agents/project-profile.md](docs/agents/project-profile.md)

## Purpose

Maintain a small, auditable Windows tray utility, written in Rust, that after one consent at
install starts elevated at logon and keeps the UAC administrator consent prompt off
(`ConsentPromptBehaviorAdmin = 0`) until the owner turns it back on or uninstalls.
Decision record: [docs/decisions/0001-rust-rewrite-silent-elevation.md](docs/decisions/0001-rust-rewrite-silent-elevation.md).

## Safety invariants

- The only Windows policy value this app writes is `ConsentPromptBehaviorAdmin`. Never
  change `EnableLUA`, Defender, the firewall, or other security controls.
- Never run `--install`, `--uninstall`, or the tray's policy switch during automated tests,
  CI, or host validation. Tests exercise policy rules through the in-memory store.
- A policy value written outside the app always wins: when the observed value differs from
  what the app last wrote, the app turns its own silent mode off and tells the user.
- The only elevation paths are the one-time `runas` install and the logon scheduled task it
  registers. No service, driver, Run-key entry, telemetry, remote download, or self-update.
- The elevated process reads code and settings only from administrator-protected places:
  the exe under `%ProgramFiles%`, state under `HKLM\SOFTWARE\UacMaintenanceTray`, and
  strings compiled into the exe.
- Uninstall restores the saved value when the app still owns the policy, and removes the
  task, the state key, and the install folder.

## Change workflow

- Keep English `README.md` canonical and update `README.zh-CN.md` for the same
  user-visible facts.
- `locales/en.toml` and `locales/zh-CN.toml` carry identical keys (a test enforces it).
  User-visible text lives only there.
- Before every commit: `cargo test --locked` and
  `cargo clippy --all-targets --locked -- -D warnings`.
- Releases come only from the `Release` workflow; archives live in GitHub Releases, never
  in Git history.
- Preserve MIT licensing. Bundled fonts or media need a license record under `assets/`.

## Files and privacy

- Never commit `target/`, logs, diagnostics, registry exports, secrets, certificates, or
  user-specific IDE files.
- `tests/repo_hygiene.rs` rejects tracked files containing user-profile paths, private
  email addresses, tokens, or machine-specific tool locations.
- Treat generated files as disposable; regenerate them from tracked source.
