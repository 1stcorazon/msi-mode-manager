# Contributing

Thanks for helping improve MSI Mode Manager.

## Design principles

Please keep these constraints in mind:

1. **Portable** — one executable, no installer, no runtime dependency, no background service.
2. **No trace** — no AppData/ProgramData config, no logs, no telemetry, no network.
3. **Safe** — never write without a backup; never accept arbitrary registry paths from the UI; re-read state before writing.
4. **Transparent** — small core, documented Windows APIs, readable UI code.

Changes that add network calls, installers, background processes, or persistent app data should start with a design discussion in an issue.

## Development setup

Prerequisites:

- Windows 10/11 x64
- Rust stable with `x86_64-pc-windows-msvc`
- Visual Studio 2022 Build Tools with the Desktop C++ workload

See [docs/building.md](docs/building.md).

## Before opening a pull request

```powershell
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo build --release --locked
```

Please also test the UI at 100% and 125% display scaling if your change affects layout.

## Registry safety

- Do not add tests that write to the real `HKLM` registry.
- Unit tests may use a uniquely named, cleaned-up `HKCU` key; never leave test keys behind.
- Test apply/restore only on a disposable Windows VM or a non-critical device with a restore point.
- Any new write path must go through `msi-core::registry`, validate the device instance, and create a backup first.
- Never accept a raw registry path from the front-end/UI.

## Code style

- Keep Windows-specific unsafe code isolated in small, documented functions.
- Prefer typed structs over stringly state in `msi-core`.
- Document non-obvious Win32 return values and resource cleanup.
- Keep UI code free of direct registry or SetupAPI calls.
- Use conventional commit messages where practical (`feat:`, `fix:`, `docs:`, `refactor:`).

## Reporting bugs

Use the issue template and include:

- Windows version and build
- App version
- Device name/class (not a full serial number)
- Whether you were running as administrator
- Steps to reproduce
- Crash/error text or a screenshot

Do **not** attach a full registry export containing unrelated system data. A small snippet of the affected `Interrupt Management` key is enough.

## Security issues

Please report security-sensitive issues privately as described in [SECURITY.md](SECURITY.md), not in a public issue.

## License

By contributing, you agree that your contribution is licensed under the MIT license used by this project.
