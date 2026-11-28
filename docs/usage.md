# Usage

## 1. Run the portable app

Extract the release ZIP somewhere writable, for example:

```
C:\Tools\MSI Mode Manager\
  msi-mode-manager.exe
  README.txt
  LICENSE
```

Double-click `msi-mode-manager.exe`.

The app starts in **dark mode** and in **read-only mode**. It can read and display devices without administrator rights, but it cannot edit them. The amber **Read-only** badge and banner show this state. The sun/moon button in the header switches to light mode for the current session.

### Enabling editing

Click **Restart as administrator** in the banner. Windows shows a UAC prompt. After approval, the app restarts with an **Administrator** badge and the table controls become editable.

No service is installed and no helper process stays running. The elevated app is the same single executable.

## 2. Find a device

Use the search box to filter by:

- device name
- PCI instance ID
- driver/provider text
- PNP property values

The filter chips count:

- **All** — every listed device
- **MSI capable** — devices whose hardware reports MSI/MSI-X support or that currently use MSI
- **Modified** — rows with unsaved changes
- **High risk** — storage/display class devices

Click a column header to sort. Click a device name to select it and view its details.

Double-click a device name to copy its full registry path. The details pane also has a **Copy registry path** button.

## 3. Read the columns

| Column | Meaning |
|---|---|
| Device | Display name from Windows |
| IRQ | Interrupt number. Negative values indicate MSI mode; multiple values are shown compactly (hover for the full list) |
| MSI | Currently requested MSI state (`MSISupported`) |
| Modes | Interrupt modes reported as supported by the hardware |
| Priority | `DevicePriority`: Undefined, Low, Normal, High |
| Limit | `MessageNumberLimit`; empty means driver default |
| Max | Maximum MSI limit reported by the hardware |

## 4. Use the recommendations

When a device is selected, the details pane shows a **Guidance** card with:

- suggested MSI state
- suggested interrupt priority, if there is one
- suggested message limit (or keep current)
- a one-line explanation

`(Recommended)` is used only for well-supported advice. A GPU priority is marked **High (Suggested)** because results vary. Network, audio, storage, USB, and other devices show **Keep current** for priority; the app does not claim that High or Undefined is universally better for NVMe.

Click **Use recommended values** to stage the guidance for the selected device. This does **not** write anything; it only fills in the pending settings. For “keep current” priorities, the current value is preserved. Review and click **Apply changes**.

Guidance is advisory and generic. See [Recommendations](recommendations.md) for the full policy and evidence.

## 5. Edit settings

With administrator mode enabled:

- Toggle the **MSI** checkbox to request MSI or line-based mode.
- Choose a **Priority**.
- Enter a **Limit** from 1 to 2048, or leave it empty for the driver default. `0` is treated as empty.

Invalid limits are highlighted in red and block **Apply changes**.

The details pane shows the pending change summary before you apply.

## 6. Apply changes

Click **Apply changes**. A confirmation dialog lists every affected device and the exact settings that will change. High-risk devices are marked.

When you confirm:

1. A backup and `undo.reg` are written to `backups\` next to the executable.
2. Only the changed values are written.
3. Successfully applied rows are marked as saved.
4. A **Reboot required** notice appears in the status bar.

**Reboot Windows** to activate the new interrupt configuration.

If a device changed since the scan, the app refuses to overwrite it and asks you to refresh. This prevents silently clobbering a change made by Device Manager or another tool.

## 7. Revert

### Restore a backup

Open **Backups** and choose a timestamped backup. The dialog lists the devices in the backup. Click **Restore** and reboot.

### Delete a backup

Open **Backups**, click **Delete** next to a backup, and confirm. This permanently removes that backup folder and its `undo.reg`; registry settings that were already applied are not changed. Deleting backups does not require administrator rights when the app folder is writable.

Use the refresh button in the Backups dialog to reload the list after adding or removing folders in Explorer.

### Reset one device

Select the device and click **Reset overrides to Windows default** in the details pane. This removes:

- `MSISupported`
- `MessageNumberLimit`
- `DevicePriority`

A backup is created first.

### Manual undo

Each backup contains `undo.reg`, a standard Registry Editor file. Double-click it (or import it in Safe Mode) to restore the previous values. See [Safety](safety.md).

## 8. Read-only mode

You can use the app indefinitely in read-only mode to inspect devices, search, copy registry paths, and review backups. Editing requires elevation because Windows protects the `HKLM\SYSTEM\CurrentControlSet\Enum` tree.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+R` | Refresh device list |
| `Ctrl+F` | Focus search |
| `Ctrl+Enter` | Open Apply dialog when there are changes |
| `Esc` | Close the current dialog |

Refreshing with unsaved changes asks for confirmation first.

## Files created

The app creates files only when you apply or reset:

```
backups\<timestamp>\backup.json
backups\<timestamp>\undo.reg
```

No configuration, logs, cache, or `AppData` files are created. See [Portability](portability.md).
