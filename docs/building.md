# Building

## Prerequisites

- Windows 10 or Windows 11, x64
- [Rust](https://rustup.rs/) stable with the `x86_64-pc-windows-msvc` target
- Visual Studio 2022 Build Tools with the **Desktop development with C++** workload
  - MSVC compiler and linker
  - Windows SDK (`rc.exe` is used to embed the icon and version info)
- Git (optional, for cloning)

The end-user executable is self-contained; these requirements are only for development.

## Clone and run

```powershell
git clone https://github.com/1stcorazon/msi-mode-manager.git
cd msi-mode-manager
cargo run -p msi-mode-manager
```

The app is a GUI binary. A debug run writes `target\debug\msi-mode-manager.exe`. Applying changes requires launching it elevated.

## Quality checks

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
```

Unit tests cover formatting, validation, backups, undo-file generation, and apply/restore logic. Registry write tests use a uniquely named, isolated `HKCU\Software\MSI Mode Manager Tests` key that is deleted after the test; they never touch `HKLM`. Do not add tests that write to the real `HKLM` tree without a disposable VM or hive.

## Release build

```powershell
cargo build --release --locked
```

The release profile in `Cargo.toml` enables:

- `opt-level = "s"`
- fat LTO
- one codegen unit
- `panic = "abort"`
- symbol stripping

The workspace config statically links the MSVC CRT:

```toml
[target.x86_64-pc-windows-msvc]
rustflags = [
    "-C", "target-feature=+crt-static",
    "-C", "link-arg=/DEPENDENTLOADFLAG:0x800",
]
```

`/DEPENDENTLOADFLAG:0x800` restricts dependent DLL lookup to System32. At
runtime the app also calls `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`.
Verify the linker flag with `dumpbin /loadconfig` and look for
`0800 Dependent Load Flag`.

The portable executable is:

```
target\release\msi-mode-manager.exe
```

## Packaging a release

The GitHub Actions release workflow does this automatically when a `v*` tag is pushed. It checks out the tagged source, builds and tests it, verifies the static CRT and DLL-load hardening, packages the ZIP, attests provenance, and publishes the release with the short-lived `GITHUB_TOKEN` via `gh`. The manual equivalent is:

```powershell
$version = "1.0.0"
$release = "msi-mode-manager-v$version-windows-x64"
New-Item -ItemType Directory -Force $release | Out-Null
Copy-Item target\release\msi-mode-manager.exe $release\
Copy-Item README.md $release\README.txt
Copy-Item LICENSE $release\
Copy-Item THIRD_PARTY_NOTICES.md $release\
Copy-Item SECURITY.md $release\
Copy-Item CONTRIBUTING.md $release\
Copy-Item CODE_OF_CONDUCT.md $release\
Copy-Item docs $release\docs -Recurse
Compress-Archive -Path $release\* -DestinationPath "$release.zip" -Force
$hash = (Get-FileHash "$release.zip" -Algorithm SHA256).Hash.ToLower()
$checksum = "$hash  $release.zip`n"
[System.IO.File]::WriteAllText(
  (Join-Path (Get-Location) "$release.zip.sha256"),
  $checksum,
  [System.Text.UTF8Encoding]::new($false)
)
```

The release artifact contains no installer, DLLs, runtime bootstrapper, or configuration. It includes the documentation folder so the packaged README links remain resolvable.

## Verifying portability

Check the release executable's imports:

```powershell
& 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\<version>\bin\Hostx64\x64\dumpbin.exe' /dependents target\release\msi-mode-manager.exe
```

Only Windows system DLLs should appear. If a Visual C++ runtime DLL appears, the static CRT flag is not active. `dumpbin /loadconfig` should also report `0800 Dependent Load Flag`.

Manual footprint check:

1. Launch the release exe from a clean folder.
2. Browse and close.
3. Confirm that no files were created next to it and no `%APPDATA%`/`%LOCALAPPDATA%` directory appeared.
4. Apply a test change to a non-critical device; confirm only `backups\` is created.
5. Delete the folder and confirm no startup item, service, or uninstall entry remains.

## Code signing

The project currently publishes unsigned binaries. Windows SmartScreen may warn. Every release includes SHA-256 checksums and GitHub build-provenance attestations. Build from source or verify the published checksum and attestation.

If code signing becomes available (for example through an open-source signing program), it can be added to the release workflow without changing the application architecture.

## Release checklist

- [ ] Version updated in `Cargo.toml` and `CHANGELOG.md`
- [ ] `cargo fmt`, Clippy, tests pass
- [ ] Release build works with static CRT
- [ ] Executable imports only system DLLs
- [ ] Manual read-only and elevated smoke test on Windows 11
- [ ] Apply/backup/restore tested on a non-critical device
- [ ] No files created on launch/exit
- [ ] ZIP contains README, LICENSE, notices, security/contributing files, and docs
- [ ] SHA-256 and provenance attestation published by the GitHub Actions bot
