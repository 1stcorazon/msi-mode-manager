# Architecture

MSI Mode Manager is a small Rust workspace with a testable core library and an egui desktop binary.

```
crates/
  msi-core/     Windows device, registry, and backup logic
  msi-app/      egui user interface
```

## Data flow

```
                 +-------------------+
                 |     msi-app       |
                 |  egui + theme     |
                 +---------+---------+
                           |
                 Tauri-free function calls
                           |
                 +---------v---------+
                 |     msi-core      |
                 | devices / registry|
                 | backups / platform|
                 +----+---------+----+
                      |         |
             SetupAPI/Cfgmgr32  winreg
                      |         |
                 Windows PCI   HKLM Enum tree
```

The UI never writes registry values directly. It builds a change plan, asks the core to create a backup, then asks the core to apply individual changes. The core re-reads the current registry state before writing and refuses stale changes.

## `msi-core`

| Module | Responsibility |
|---|---|
| `device.rs` | Enumerates `HKLM\SYSTEM\CurrentControlSet\Enum\PCI`, opens device-info entries with SetupAPI, reads PNP/PCI properties, parses IRQ descriptors with Cfgmgr32 |
| `registry.rs` | Reads and writes `MessageSignaledInterruptProperties` and `Affinity Policy`, applies per-device changes, resets values, restores snapshots |
| `props.rs` | Windows property keys, interrupt mode/priority formatting, IRQ summaries |
| `model.rs` | `Device`, `MsiSettings`, `RegistrySnapshot`, device classification, risk labels |
| `backup.rs` | Timestamped JSON backups, `.reg` undo generation, validated backup listing/loading/restoring/deleting |
| `platform.rs` | Elevation checks, self-elevation, shell open/regedit, theme/accent detection, app directory |
| `error.rs` | Typed errors for the UI and logs-free diagnostics |

### Device enumeration

The app intentionally lists only devices with an `Interrupt Management` key, matching the original utility's scope. It skips devices with `DN_HAS_PROBLEM`.

For each instance, `SetupDiOpenDeviceInfoW` produces a device-info set. Properties are retrieved with `SetupDiGetDevicePropertyW`. IRQ resources are read through `CM_Get_First_Log_Conf` and `CM_Get_Next_Res_Des`. The x64 `IRQ_DES_64` layout is used; negative allocated IRQ numbers indicate MSI mode.

### Registry writes

Only these paths are touched:

```
...\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties
...\Device Parameters\Interrupt Management\Affinity Policy
```

The core validates values, verifies the device still matches the snapshot, creates a backup before mutation, writes only the changed values, and attempts a rollback if a device write fails.

## `msi-app`

| Module | Responsibility |
|---|---|
| `main.rs` | Window creation, app user model ID, icon, eframe entry point |
| `app.rs` | Application state, scanning thread, toolbar, status bar, shortcuts, apply/restore orchestration |
| `theme.rs` | Fluent-inspired dark/light palette, Segoe UI and Segoe Fluent Icons font loading, DWM title-bar/corner effects |
| `table.rs` | Fixed-column device table, full-row selection, sorting, inline MSI/priority/limit editors, custom priority picker |
| `details.rs` | Overview / PNP / PCI tabs, copy actions, reset button |
| `dialogs.rs` | Apply confirmation, backups, restore, reset, discard-refresh, about, errors |
| `widgets.rs` | Reusable Fluent-style buttons, native icon helpers, custom priority picker, pills, key/value rows, risk marker |

Device scanning runs on a worker thread so the UI stays responsive. No background thread or process remains when the window closes.

## Windows APIs used

- `setupapi.dll` — device info sets and device properties
- `cfgmgr32.dll` — device status and IRQ resource descriptors
- `advapi32.dll` — access token elevation check
- `dwmapi.dll` — dark title bar and rounded native window corners
- `shell32.dll` — open folder/URL, launch Regedit, relaunch elevated
- `user32.dll` — locate the main window for DWM effects
- Registry through the `winreg` crate

No kernel driver, COM server, or Windows service is involved.

## Security and privacy model

- No network client dependencies; CI denies common HTTP crates
- No telemetry
- Registry commands accept only validated PCI instance IDs; backups are schema-checked, value-checked, size-capped, and rejected if they contain mismatched paths or duplicate devices
- Apply and reset preflight the live registry before writing; restore verifies the selected bundle and creates a backup of the current state
- Backups are written before registry mutation and read back before use
- The UI runs as the invoking user; elevation is requested explicitly only when needed
- Dependency DLL lookup is restricted to System32, and shell/Regedit actions use absolute system paths
- The release executable is built by GitHub Actions with provenance attestation

## Testing strategy

- Pure unit tests for formatting, validation, backup serialization, and undo generation
- Apply/restore logic is tested against an isolated, uniquely named `HKCU\Software\MSI Mode Manager Tests` key; tests never touch `HKLM`
- Manual hardware testing uses a non-critical device and a restore point
- Release checks verify the executable imports only system DLLs and that launch/exit creates no application data

This separation keeps the dangerous Windows-specific behavior small, reviewable, and independent of the UI.
