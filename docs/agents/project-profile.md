# Project profile

Project data for agent Skills. `AGENTS.md` rules outrank it.

## Commands

- Validate (default gate): `cargo test --locked` and
  `cargo clippy --all-targets --locked -- -D warnings`
- Format: `cargo fmt --check`
- Release build: the `Release` workflow (MSVC, `cargo build --release --locked`,
  SHA-256 sidecar). A local release build needs the MSVC Build Tools; the GNU toolchain
  is enough for check, test and clippy.
- Never run: `--install`, `--uninstall`, or the tray's policy switch outside a disposable
  VM or Windows Sandbox.

## Locations

- Decisions: `docs/decisions/NNNN-<slug>.md`
- Experience spec and motion tokens: `docs/design/experience.md`; design-canvas sources in
  `docs/design/boards/`; screenshots rendered by the UI test in `docs/design/screenshots/`
- Renovation dossiers: `docs/renovation/`
- Runtime performance records: `docs/performance/`
- Release notes: `docs/releases/`
- Code quality standard: `docs/quality.md`

## Vocabulary

- *Silent elevation*: `ConsentPromptBehaviorAdmin = 0`, set by this app.
- *Owned*: the app wrote the current value and has not seen another value since.
- *Elevated tray*: the tray process started by the logon task with highest privileges.

## Maintenance

- Build cache: `target/` (ignored); clean with `cargo clean`.
- Script performance: no project scripts; Cargo picks its own job count. Not applicable.
