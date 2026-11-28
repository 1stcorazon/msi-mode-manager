# Troubleshooting

## The app opens in read-only mode

This is intentional. Windows protects the `HKLM\SYSTEM\CurrentControlSet\Enum` registry tree. Use **Restart as administrator** in the yellow banner.

If UAC is cancelled or blocked by policy, the app stays read-only.

## “Requested registry access is not allowed”

The app needs administrator rights to write the MSI values. Restart as administrator. Unlike the original utility, read-only listing should work without elevation.

## No devices are listed

The app only shows devices with:

```
HKLM\SYSTEM\CurrentControlSet\Enum\PCI\<...>\Device Parameters\Interrupt Management
```

and it skips devices that Windows reports as having a problem. Some systems expose few or no such devices. This does not mean the app is broken.

Use **Copy diagnostics** from the About dialog if you want to report the counts.

## A device is missing after a driver update

Driver updates can re-enumerate a device or replace its instance key. Refresh the list and configure the new instance if it appears.

## “The device changed since it was loaded”

Another program or Windows changed the device's registry state after the scan. Refresh, review the new values, and apply again. The app refuses to overwrite unseen changes.

## Changes do not seem to take effect

Reboot Windows. Interrupt configuration is applied during device initialization. A disable/enable cycle in Device Manager may work for some devices, but a reboot is reliable.

## The backup could not be created

The app refuses to write without a backup. Common causes:

- The executable is in `Program Files` or another read-only/protected folder.
- The drive is full or read-only.
- Antivirus/EDR blocks writes to the app folder.

Move the app to a writable folder such as `C:\Tools\MSI Mode Manager` and try again.

## Windows does not boot after a change

See [Safety](safety.md) for recovery steps. Use Safe Mode, the portable app from a USB drive, or the `undo.reg` file from the backup folder.

## SmartScreen or antivirus warning

The executable is currently unsigned. Options:

- Verify the SHA-256 checksum and GitHub provenance attestation.
- Build from source.
- Submit the file to your antivirus vendor as a false positive.

The app has no network code, no installer, no service, and no telemetry.

## Registry path for manual inspection

Select a device and click **Copy registry path**. It looks like:

```
HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Enum\PCI\VEN_...\...\Device Parameters\Interrupt Management
```

Paste it into Registry Editor's address bar. **Open Regedit** launches the editor but does not programmatically set its last-key value.

## The app window is too small / columns are clipped

The minimum window size is 1160 × 660. Resize the window; the table columns and details pane are intentionally fixed to avoid accidental drag handles. If the layout is clipped at a very small size, maximize the window or use 100% display scaling.

## High-DPI / scaling issues

The app is per-monitor DPI aware and uses Segoe UI plus the system Fluent icon font. If text looks too large or small, check Windows display scaling. Report a screenshot and your scaling percentage if you find a layout issue.

## Windows 7/8.1 or ARM64

Only Windows 10/11 x64 is currently built; release validation is performed on Windows 11. The code uses modern SetupAPI/Cfgmgr32 APIs and is not packaged for other targets.
