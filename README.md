# MSI Mode Manager

**A portable, open-source MSI (Message Signaled Interrupts) manager for Windows 10 and 11.**

One executable. No installer. No services. No telemetry. No network client or automatic requests.

[![CI](https://github.com/1stcorazon/msi-mode-manager/actions/workflows/ci.yml/badge.svg)](https://github.com/1stcorazon/msi-mode-manager/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/1stcorazon/msi-mode-manager?display_name=release)](https://github.com/1stcorazon/msi-mode-manager/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform: Windows 10/11 x64](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D4.svg)](#requirements)

> **MSI** here means **Message Signaled Interrupts**. This project is not affiliated with Micro-Star International (MSI), Microsoft, AMD, NVIDIA, or the author of the original MSI Utility v3.

> **This tool changes device interrupt settings.** Read [Safety](docs/safety.md) before applying changes to storage, display, or boot-critical system devices. A reboot is required for changes to take effect.

![MSI Mode Manager in dark mode](docs/images/main-dark.png)

<details>
<summary>Light theme</summary>

![MSI Mode Manager in light mode](docs/images/main-light.png)

</details>

## Why this exists

The original MSI Utility v3 is a small closed-source WinForms tool. This project is an independent Rust rewrite with the same core purpose, plus:

- A modern, readable Windows 11-style interface
- Read-only device listing **without administrator rights**
- Automatic backup and a double-clickable `.reg` undo file before every write
- A single portable executable with no runtime installation
- Source code and a public CI/release pipeline with build-provenance attestations

The original application is not included and its code or assets are not used here.

> **Release status:** v1.0.0, first stable release.

## Features

- Lists PCI devices that expose an `Interrupt Management` registry key
- Shows the current IRQ, hardware interrupt modes, MSI state, priority, current message limit, and maximum limit
- Reads device properties through SetupAPI and IRQ resources through Cfgmgr32
- Enables or disables `MSISupported`
- Sets `MessageNumberLimit` (1–2048, or driver default)
- Sets `DevicePriority` (Undefined, Low, Normal, High)
- Shows raw MSI, priority, and limit values with factual risk labels — no automatic recommendations
- Presents PNP and PCI properties in a dedicated details pane
- Confirmation dialog with a per-device change summary and risk warnings
- Timestamped JSON backup (shown in your Windows regional format) plus a `.reg` undo file before writes
- Restore or delete old backups, or reset a device to the Windows default
- Search, filtering, sorting, and a modified-only view
- Dark-first Fluent UI with animated buttons, a light-theme toggle, native Segoe Fluent Icons, high-DPI awareness, and keyboard shortcuts
- Read-only mode when not elevated; explicit “Restart as administrator”

## Portable by design

End users install nothing:

- One `msi-mode-manager.exe` built with the static MSVC runtime
- No DLLs, installer, WebView2, Node.js, Python, or background service
- No `AppData`/`ProgramData` configuration, logs, or cache
- No telemetry and no network client or automatic requests
- The app writes only the registry values you explicitly apply
- Backups and undo files are created **when you apply, reset, or restore**, next to the executable
- Delete the folder and the app and its backups are gone

Applied MSI settings remain in Windows by design. Use **Restore** or **Reset** before deleting the app if you want to revert them.

See [Portability](docs/portability.md) for the exact footprint. Windows itself may record program execution (Prefetch, Event Log, SmartScreen) and graphics drivers may cache shaders; those are operating-system/driver behaviors outside this app.

## Quick start

1. Download the latest portable ZIP from [Releases](https://github.com/1stcorazon/msi-mode-manager/releases).
2. Extract it to a writable folder, for example `C:\Tools\MSI Mode Manager`.
3. Run `msi-mode-manager.exe`.
4. The app opens in read-only mode. Click **Restart as administrator** to enable editing.
5. Select a device, change MSI mode, priority, or message limit.
6. Click **Apply changes**, review the confirmation, and apply. A backup is created first.
7. Reboot Windows to activate the new interrupt configuration.

To revert: open **Backups**, restore the timestamped backup, or use **Reset overrides** for the selected device. The `undo.reg` file can also be imported in Safe Mode.

## Requirements

- Windows 10 or Windows 11, x64
- Administrator rights **only when applying changes**
- No runtime installation required

Windows 7/8/8.1, ARM64, and 32-bit builds are not currently provided.

## Verify a release

Release artifacts are built and published by GitHub Actions from the tagged source; no maintainer machine uploads them. Every release includes SHA-256 checksums and a GitHub build-provenance attestation. Verify the ZIP before running it:

```powershell
Get-FileHash .\msi-mode-manager-v1.0.0-windows-x64.zip -Algorithm SHA256
```

Or verify the build attestation:

```powershell
gh attestation verify .\msi-mode-manager-v1.0.0-windows-x64.zip --repo 1stcorazon/msi-mode-manager
```

The executable is currently unsigned, so Windows SmartScreen may show a warning. If you prefer, build it yourself from source using the instructions below.

> **Portable elevation note:** the app can restart itself elevated. Keep the executable in a folder that only you can write to, and verify the release checksum before running it. Dependent DLL lookup is restricted to System32, but no application can protect against a replaced executable — that requires code signing or an admin-owned install location.

## Build from source

Prerequisites:

- [Rust](https://rustup.rs/) with the `x86_64-pc-windows-msvc` toolchain
- Visual Studio 2022 Build Tools with **Desktop development with C++** (MSVC + Windows SDK)
- Git

```powershell
git clone https://github.com/1stcorazon/msi-mode-manager.git
cd msi-mode-manager
cargo build --release --locked
```

The portable executable is `target\release\msi-mode-manager.exe`.

Development checks:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo run -p msi-mode-manager
```

The release profile uses LTO, size optimization, symbol stripping, and a statically linked CRT. See [Building](docs/building.md) for details.

## Documentation

- [Changelog](CHANGELOG.md) - release history
- [How it works](docs/how-it-works.md) - MSI vs line-based interrupts, registry keys, reboot behavior
- [Supported devices](docs/supported-devices.md) - what the app can and cannot manage
- [Usage](docs/usage.md) — step-by-step guide
- [Safety](docs/safety.md) — risks, backups, recovery in Safe Mode
- [Portability](docs/portability.md) — exact file and registry footprint
- [Architecture](docs/architecture.md) — modules, Windows APIs, data flow
- [Building](docs/building.md) — toolchain, tests, packaging, release process
- [Troubleshooting](docs/troubleshooting.md)
- [FAQ](docs/faq.md)

## Contributing

Issues and pull requests are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md) first.

The project deliberately has:

- no network dependencies
- no installers or background services
- no writes outside the user-approved MSI registry values and the local backups folder

Changes that violate those constraints need a very good reason and a design discussion.

## License and disclaimer

MIT licensed. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

This software is provided “as is”, without warranty of any kind. Changing interrupt configuration can cause instability, device failures, or a system that does not boot. You are responsible for creating a restore point or backup before using it on critical devices.

Inspired by the original MSI Utility v3 by mbk1969. This project is an independent implementation and is not affiliated with or endorsed by the original author.
