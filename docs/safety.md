# Safety

**Changing interrupt settings can make a device unstable or prevent Windows from booting.** This is true for the original MSI Utility and for this rewrite.

The app is designed to make recovery easy, but it cannot eliminate the underlying risk.

## Read this before applying changes

1. Create a Windows System Restore point.
2. Prefer testing on a non-critical device first, such as an audio or USB controller.
3. Be especially careful with:
   - display adapters / GPUs
   - NVMe, SATA, RAID, and other storage controllers
   - chipset and PCIe root-port devices
   - devices that are required to boot Windows
4. Keep the portable app and its `backups\` folder on a USB drive or another drive if possible.
5. Do not apply several risky changes at once. Change one device, reboot, and verify stability.

The apply dialog shows a **HIGH RISK** marker for storage and display classes. That is a warning, not a guarantee.

## What can go wrong

- A GPU driver timeout, black screen, or display reset
- Network disconnects or a NIC that stops working
- Storage controller errors or a device that is not detected
- Audio dropouts or crackling
- A boot failure if a boot-critical device's interrupt configuration is incompatible

Most issues are resolved by restoring the previous values and rebooting. Some devices may require Safe Mode.

## Automatic backups

Before writing, the app creates a timestamped folder next to the executable:

```
backups\
  2026-11-28_14-30-00\
    backup.json
    undo.reg
```

- `backup.json` is used by **Backups → Restore**.
- `undo.reg` is a standard Registry Editor file that restores the previous values. It is useful if the app cannot start or Windows is in Safe Mode.

The backup contains the affected device names, instance IDs, registry values, and the applied settings. It never leaves your computer and is not transmitted anywhere.

If the app's folder is read-only, the backup cannot be created. The app will refuse to apply changes rather than write without a safety net. Move the app to a writable folder.

## Restoring

### From the app

Open **Backups**, choose the timestamped backup, and confirm **Restore**. A new backup of the current state is created first. Reboot afterward.

### With `undo.reg`

1. Boot into Safe Mode if necessary.
2. Locate the backup folder.
3. Double-click `undo.reg`.
4. Approve the UAC prompt and the Registry Editor confirmation.
5. Reboot.

### Reset a single device

Select the device and choose **Reset overrides to Windows default**. This deletes:

- `MSISupported`
- `MessageNumberLimit`
- `DevicePriority`

The driver's default behavior returns after a reboot. A backup is still created first.

## If Windows does not boot

1. Boot into **Safe Mode** (or Windows Recovery Environment).
2. Run the portable app from a USB drive, or import the `undo.reg` file from the backup folder.
3. If you cannot reach the desktop, use Windows Recovery Environment's Registry Editor or System Restore.
4. If the device is a storage controller, you may need to use Windows Recovery Environment to load the SYSTEM hive and remove the values manually.

Keep a backup of the `undo.reg` file outside the app folder if you plan to change boot-critical devices.

## Emergency manual paths

The affected key is under:

```
HKLM\SYSTEM\CurrentControlSet\Enum\PCI\<hardware-id>\<instance-id>\
  Device Parameters\Interrupt Management
```

Removing `MessageSignaledInterruptProperties\MSISupported` and `MessageNumberLimit`, and `Affinity Policy\DevicePriority`, returns the device to its driver default.

Do not delete the entire `Interrupt Management` key unless you know what else it contains.

## No warranty

The software is provided under the MIT license, without warranty. You are responsible for backing up your system and for any changes you make.
