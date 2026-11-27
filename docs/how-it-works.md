# How MSI Mode Manager works

This document explains what the application reads and writes, and why a reboot is needed.

## Line-based interrupts vs MSI

PCI devices can signal the CPU in two ways:

- **Line-based interrupts** use a shared physical IRQ line. Multiple devices can share one line, and the driver may have to check which device raised the interrupt.
- **Message Signaled Interrupts (MSI)** are memory writes to a special address. They are not shared in the same way, can carry multiple messages, and usually reduce interrupt latency and jitter.
- **MSI-X** is an extension that supports more vectors and per-vector configuration.

Windows chooses the mode using the device driver, the INF file, and registry overrides. A device in MSI mode commonly appears with a **negative IRQ number** in tools such as Device Manager. A positive IRQ generally means line-based mode.

## Which devices are listed

The app enumerates this registry branch:

```
HKLM\SYSTEM\CurrentControlSet\Enum\PCI
```

Only devices that contain this key are shown:

```
...\Device Parameters\Interrupt Management
```

Devices reported by Windows as having a problem are skipped. This matches the behavior of the original utility, and avoids offering interrupt edits for devices that are not currently functional.

The app creates a SetupAPI device-info entry for each instance and reads:

- PNP properties: display name, manufacturer, location, instance ID, PDO name, driver version/provider/INF path, driver rank, class
- PCI properties: device type, maximum link speed/lanes, supported interrupt modes, maximum MSI limit
- IRQ resources through Cfgmgr32 (`CM_Get_First_Log_Conf`, `CM_Get_Next_Res_Des`)

## Registry values

The application reads and writes only these values:

### Message Signaled Interrupt Properties

```
HKLM\SYSTEM\CurrentControlSet\Enum\PCI\<hardware-id>\<instance-id>\
  Device Parameters\Interrupt Management\MessageSignaledInterruptProperties
```

| Value | Type | Meaning |
|---|---|---|
| `MSISupported` | `REG_DWORD` | `1` requests MSI mode; `0` requests line-based mode for a device that was previously enabled |
| `MessageNumberLimit` | `REG_DWORD` | Maximum number of MSI messages; `1`–`2048`. Missing means the driver default |

### Affinity Policy

```
...\Device Parameters\Interrupt Management\Affinity Policy
```

| Value | Type | Meaning |
|---|---|---|
| `DevicePriority` | `REG_DWORD` | Interrupt priority: `0` Undefined, `1` Low, `2` Normal, `3` High |

The app does **not** create or modify any other registry values. It does not write application settings, recent files, or `Regedit\LastKey`.

## Apply behavior

When you click **Apply changes**:

1. The app builds a list of changed devices.
2. It re-reads every affected device and aborts if the registry changed since the list was loaded.
3. It creates a timestamped backup in `backups\` next to the executable:
   - `backup.json` for the in-app restore feature
   - `undo.reg` for manual recovery in Safe Mode
4. It writes the requested values.
5. If a write fails partway through a device, it attempts to restore that device's previous values. The backup remains available for a full restore.
6. The UI marks successful rows as saved and shows a reboot notice.

A reboot is required because Windows applies interrupt configuration when the device is initialized. Some devices may update after a disable/enable cycle, but a reboot is the reliable path.

## Disable vs reset

These are intentionally different:

- **Disable MSI** writes `MSISupported = 0`. This is a deliberate override asking Windows to use line-based mode.
- **Reset overrides** deletes `MSISupported`, `MessageNumberLimit`, and `DevicePriority`, returning the device to the driver's default behavior.

Use **Reset** when you want Windows and the driver to decide again. Use **Disable** only when you specifically need line-based mode.

## What this tool does not do

- It does not load a driver or kernel service.
- It does not change device firmware.
- It does not modify INF files.
- It does not expose CPU affinity masks, MSI-X vector routing, or per-message affinity.
- It does not automatically re-apply settings after a driver update.

Driver updates can reset or re-enumerate devices, which may remove the override. Re-run the tool after a major GPU, network, or storage driver update if needed.

## Prior art

The registry semantics are documented by Microsoft:

- [Enabling Message-Signaled Interrupts in the Registry](https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/enabling-message-signaled-interrupts-in-the-registry)
- [Interrupt Affinity and Priority](https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/interrupt-affinity-and-priority)

The original **MSI Utility v3** by mbk1969 inspired this project. No original code or assets are included.
