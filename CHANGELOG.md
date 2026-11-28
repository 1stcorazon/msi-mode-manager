# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.0.0] - 2026-11-28

First stable public release. It includes the portable Rust/egui implementation,
the recommendation-free raw-value UI, the redesigned dialogs, and the
release-hardening changes below.

### Added

- Read-only device listing without elevation and an explicit restart-as-administrator flow.
- PCI enumeration through SetupAPI, IRQ parsing through Cfgmgr32, and validated MSI/priority/limit editing.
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
- Apply/reset preflight live registry values; writes are read back and verified; backup files are written atomically and verified before use.
- Registry values with unsupported types are rejected instead of being silently treated as absent.
- DLL search is restricted to System32; Regedit, folder, and URL launches use absolute system paths.
- Backup folders and delete targets are checked for reparse points and validated before use.

### Fixed

- Restore partial failures are reported per device and trigger a rescan.
- The status-bar “Last backup” link opens the Backups dialog and updates when a backup is deleted externally.
- Unreadable or incompatible backup folders are listed with an error and can be deleted after confirmation.
- Modal action rows and empty backup/property states no longer leave broken vertical gaps.
- The GitHub link and button open the repository correctly.
- The initial window fits the monitor work area at high DPI, and the table/details pane adapt to narrower windows.
- Edits cannot be typed into background controls while a dialog is open, and editors are disabled during a scan.
- Live registry values such as `MessageNumberLimit=0` no longer make the pre-write safety backup unreadable.
- A failed scan no longer shows a contradictory “no devices” empty state.
- Unsupported MSI hardware cannot be toggled into MSI mode, and limits above the reported hardware maximum are rejected.

## [0.2.0] - 2026-11-28

### Changed

- Removed per-device recommendations, the Guidance card, suggested priority labels, and the recommendations documentation. The app now presents raw values and factual risk labels only.
- Redesigned dialog headers with icon badges, clearer titles/subtitles, and consistent spacing.
- Reworked the About dialog with version, license, platform, backup location, and repository information.
- "Open folder" in Backups is now an outlined button with a folder icon.
- Backup refresh, diagnostics copy, and repository actions now use outlined icon buttons.

### Fixed

- The GitHub repository link (and GitHub button) now opens in the default browser.

## [0.1.5] - 2026-11-28

### Added

- Delete action for individual backups, with a confirmation dialog and a warning that applied registry settings are unchanged.
- Refresh action in the Backups dialog to reload the list after changing the folder in Explorer.

### Fixed

- The Backups dialog keeps a stable, properly padded list area when there are no backups and no longer stretches its footer across empty space.
- Dialog action rows now size to their buttons instead of filling the remaining modal height.
- The PNP/PCI property tabs show an empty-state message instead of a blank section.

## [0.1.4] - 2026-11-28

### Changed

- New app icon: a bold M with a cyan signal pulse on the app’s charcoal tile, with a dedicated simplified 16 px rendition.
- The same mark is now used in the title bar, taskbar, Explorer icon, and the in-app header.

## [0.1.3] - 2026-11-28

### Changed

- Priority guidance is now conservative: network/audio/storage/USB/other devices keep their current priority; GPU High is labeled **Suggested**, not Recommended.
- The NVMe priority is no longer labeled recommended in either direction; documentation explains the conflicting evidence.
- The details card is labeled **Guidance** and shows **Matches** instead of implying an applied recommendation.
- Disabled buttons now use neutral theme-aware colors instead of a faded accent fill, fixing the light-theme Apply button.
- Toolbar and status icons now use the native Segoe Fluent Icons font instead of custom-painted glyphs.
- Notifications can be dismissed with a close button, and the status dot is vertically centered with the text.
- Backup timestamps use the current Windows regional date and time format.
- The priority dropdown is custom-drawn so its popup has full rounded corners and enough width for `High (Suggested)`.

## [0.1.2] - 2026-11-28

### Fixed

- Long device names no longer widen/clip the details panel.
- Long PNP/registry values wrap in a fixed value column; the Copy column can no longer overlap the text.
- The details scrollbar reserves a wider gutter and stays clear of Copy.
- Row selection is now handled explicitly for the name, status dot, IRQ, modes, priority, limit, MSI, max, and risk marker.

## [0.1.1] - 2026-11-28

### Fixed

- Clipboard copy now actually writes to the Windows clipboard (enabled the eframe clipboard integration).
- The details-pane scrollbar reserves layout space and no longer covers the Copy buttons.
- Removed the accidental column/details resize grab handles and text-selection cursor in the device table.

### Changed

- Dark mode is the startup default.
- Animated hover/press states and painted icons for the main toolbar, status badges, and recommendation action.

## [0.1.0] - 2026-11-28

First public preview.
