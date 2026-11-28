# Supported devices

MSI Mode Manager is **vendor-agnostic** and has no hardware whitelist. It works with the standard Windows PCI device tree and the standard MSI registry values.

## What appears in the list

A device appears when all of these are true:

1. It is a PCI device under `HKLM\SYSTEM\CurrentControlSet\Enum\PCI`.
2. It has a `Device Parameters\Interrupt Management` key.
3. Windows does not report it as having a device problem.

This typically includes:

- GPUs from AMD, NVIDIA, Intel, and others
- PCI audio controllers (Realtek, AMD, Intel, etc.)
- Ethernet and Wi-Fi adapters
- NVMe, SATA, RAID, and other storage controllers
- USB host controllers
- PCIe bridges and chipset devices

## What is not listed

- Non-PCI devices
- Audio endpoints that sit behind a PCI controller (the controller is listed, the endpoint is not)
- Devices without an `Interrupt Management` key
- Devices Windows marks as having a problem
- Devices hidden behind a proprietary/non-standard driver interface
- 32-bit Windows and ARM64 builds

## Does it support every GPU or audio device?

Not automatically. The app can display and edit the standard MSI values for any listed device, but:

- The hardware/driver must actually support MSI or MSI-X.
- Windows must expose the device and its interrupt management key.
- Some devices are line-based only. The app cannot force MSI on unsupported hardware.
- Some drivers ignore or override the registry values.
- Vendor-specific quirks are not detected.

The **Supported modes** column shows what Windows reports. If it says line-based only, MSI cannot be enabled through this tool. If it says unknown, the app avoids making a strong recommendation.

## Recommendations are generic

The recommendation engine uses device class/name and reported MSI support. It does not parse vendor INF files or maintain a per-model database. Treat recommendations as a sensible starting point, not a guarantee.

## Driver updates

A driver update can re-enumerate a device or reset its interrupt configuration. Refresh the app after a major GPU, chipset, network, or storage driver update.

## Windows support

- Windows 10/11 x64
- Administrator rights are required only to apply changes
- The app itself is portable and needs no install

See [Recommendations](recommendations.md) and [Safety](safety.md).
