# Portability and footprint

MSI Mode Manager is designed to be a **true portable utility**: copy the executable, run it, and delete it when you are done.

## What is in the release

The release artifact is a ZIP containing:

```
msi-mode-manager.exe
README.txt
LICENSE
THIRD_PARTY_NOTICES.md
SECURITY.md
CONTRIBUTING.md
CODE_OF_CONDUCT.md
docs\
```

There is no installer, MSI package, service, driver, scheduled task, startup entry, shell extension, tray icon, or updater.

The executable is built with:

- the static MSVC runtime (`+crt-static`)
- LTO and symbol stripping
- no WebView2, Node.js, Python, or .NET runtime dependency
- only standard Windows system DLLs

## What is written at runtime

| Action | Files | Registry |
|---|---|---|
| Launch | none | none |
| Browse, search, filter, select, copy | none | none |
| Open Regedit | none (Regedit may write its own last-key state) | none written by this app |
| Apply changes | `backups\<timestamp>\backup.json` and `undo.reg` next to the exe | only the approved MSI values |
| Reset a device | same backup files | deletes the approved MSI values |
| Restore a backup | new backup of the current state | writes the backed-up values |
| Exit | none | none |

The app does not create or use:

- `%APPDATA%`
- `%LOCALAPPDATA%`
- `%PROGRAMDATA%`
- a configuration file
- a log file
- a cache
- a recent-files list
- a `Regedit\LastKey` value

Window size, theme, search, and selections are not persisted. The app starts in **dark mode** with default window geometry on every launch.

## Backups are the only app-created files

A backup is created **when you apply, reset, or restore**, never on launch. It lives next to the executable:

```
backups\
  2026-11-28_14-30-00\
    backup.json
    undo.reg
```

Deleting the app folder removes the app and all backups. If you delete only the executable, the `backups\` folder remains; remove it separately if you want a clean directory.

If the folder is read-only, the app refuses to apply changes because it cannot create the safety backup. Move the executable to a writable folder or choose a different location.

## Applied MSI settings are intentional system changes

The app does not remove MSI registry values when it closes. Those values are the whole point of the tool. Deleting the app does not revert them.

Before removing the app:

1. Open **Backups** and restore the previous state, or
2. Select each changed device and use **Reset overrides**, or
3. Import the generated `undo.reg` files.

## Operating-system traces

No normal Windows application can be completely invisible to the operating system. Windows and device drivers may record execution through mechanisms such as:

- Prefetch files
- Event Viewer application/system logs
- SmartScreen reputation
- GPU shader caches
- Amcache/AppCompat databases
- Antivirus or EDR telemetry

These are OS/driver behaviors outside the app's control. The guarantee here is narrower and precise: **MSI Mode Manager creates no application data, configuration, cache, logs, services, or background processes.**

## How to verify

1. Launch the app and close it.
2. Check that no `MSI Mode Manager` folder appeared under `%APPDATA%` or `%LOCALAPPDATA%`.
3. Check the app folder: there should be no files until you apply a change.
4. Apply a change and confirm that only `backups\` appeared.
5. Delete the folder and confirm that no shortcut, service, startup item, or uninstall entry remains.

You can also build from source and inspect the code; the complete repository is the source of truth.
