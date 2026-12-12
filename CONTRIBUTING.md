# Contributing

Contributions are welcome through focused issues and pull requests.

1. Read [AGENTS.md](AGENTS.md): its safety invariants bind human contributors too. The app
   writes only `ConsentPromptBehaviorAdmin`, elevates only through install and its logon
   task, and lets a value written elsewhere win.
2. Before submitting, run `cargo test --locked` and
   `cargo clippy --all-targets --locked -- -D warnings`.
3. Never run `--install`, `--uninstall`, or the tray's switch on CI or your everyday
   machine. Use Windows Sandbox or a disposable VM.
4. User-visible text lives only in `locales/en.toml` and `locales/zh-CN.toml`, with the same
   keys. Keep it short: a label, not a sentence. Update both READMEs for the same facts.
5. Do not commit build output, logs, registry exports, credentials, certificates, or
   release binaries.

By contributing, you agree that your contribution is licensed under the MIT License.
