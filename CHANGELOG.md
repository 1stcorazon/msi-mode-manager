# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Earlier 0.x builds were pre-release development snapshots and are intentionally
not listed.

## [Unreleased]

## [1.0.0] - 2026-11-28

First public release.

### Added

- Portable single-executable Windows 10/11 x64 application with no installer, service, telemetry, or `AppData` footprint.
- Read-only device listing without elevation, plus an explicit restart-as-administrator flow.
- PCI enumeration through SetupAPI, IRQ parsing through Cfgmgr32, and validated MSI mode, priority, and message-limit editing.
- Timestamped JSON backups, `.reg` undo files, restore, reset, delete, and refresh flows.
- Search, filtering, sorting, and a modified-only view.
- Dark-first Fluent UI with native Windows icons, light theme, high-DPI layout, and keyboard shortcuts.
- Windows UI Automation (AccessKit) support, keyboard focus containment in dialogs, and a close-confirmation prompt for unsaved edits.
- System font fallback for non-Latin device names and Windows installations outside `C:\Windows`.

### Security

- Release workflow actions are pinned to commit SHAs, permissions are read-only by default, and the release job alone receives `contents: write`.
- Releases are built and published by `github-actions[bot]` with the short-lived `GITHUB_TOKEN` and the preinstalled `gh` CLI; the tag, repository, and ZIP checksum are validated before upload.
- Backup JSON is capped in size, schema-checked, PCI-ID-checked, path-checked, and value-validated before restore.
- Restore uses a single in-memory bundle reviewed by the user, creates a pre-restore backup, and refuses unsaved changes.
- Apply and reset preflight live registry values; writes are read back and verified; backup files are written atomically and verified before use.
- Registry values with unsupported types are rejected instead of being silently treated as absent.
- DLL search is restricted to System32; Regedit, folder, and URL launches use absolute system paths.
- Backup folders and delete targets are checked for reparse points and validated before use.

### Reliability

- Partial restore failures are reported per device and trigger a rescan.
- Unreadable or incompatible backup folders are listed with an error and can be deleted after confirmation.
- Live registry values such as `MessageNumberLimit=0` no longer make the pre-write safety backup unreadable.
- The initial window fits the monitor work area at high DPI, and the table/details pane adapt to narrower windows.
- Edits cannot be typed into background controls while a dialog is open, and editors are disabled during a scan.
- A failed scan no longer shows a contradictory “no devices” empty state.
- Unsupported MSI hardware cannot be toggled into MSI mode, and limits above the reported hardware maximum are rejected.
