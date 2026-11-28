# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Portable Rust/egui rewrite of the MSI mode utility
- Read-only device listing without elevation
- Explicit restart-as-administrator flow
- PCI device enumeration through SetupAPI and IRQ parsing through Cfgmgr32
- MSI mode, message limit, and interrupt priority editing
- Timestamped JSON backups and `.reg` undo files
- Backup restore and reset-to-default flows
- Search, filtering, sorting, and a modified-only view
- Raw MSI, priority, and limit editing with factual risk labels
- Dark-first Fluent UI with animated hover/press button states, native icons, Segoe UI, high-DPI layout, subtle full-row selection
- Documentation for supported devices and safety
- Single-executable static-CRT release with no installer or services
- Documentation, CI, and release workflow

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

## [0.1.0] - TBD

First public preview.
