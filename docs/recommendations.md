# Recommendations

MSI Mode Manager includes **advisory** recommendations for each device. They are based on the device class/name and the MSI/MSI-X support that Windows reports.

They are **not vendor-certified**, and they are never applied automatically. The **Use recommended values** button only stages the settings for the selected device; the normal Apply confirmation and backup still run.

## The policy

| Device type | MSI | Interrupt priority | Message limit |
|---|---|---|---|
| GPU / display, MSI supported | Enable | **High** | Driver default |
| Network, MSI supported | Enable | **Undefined** | Driver default |
| Audio controller, MSI supported | Enable | **Undefined** | Driver default |
| Storage (NVMe/SATA/RAID) | Keep current | **Undefined** | Driver default |
| USB controller | Keep current | **Undefined** | Driver default |
| Other / unknown | Keep current | **Undefined** | Driver default |
| Windows reports line-based only | Not available; keep current | **Undefined** | Driver default |
| Windows reports no interrupt modes | Keep current | **Undefined** | Driver default |

## Why these values

### Undefined

`DevicePriority = 0` means “no particular priority.” Windows and the driver choose the default. This is the safest setting for most devices.

### Normal

`DevicePriority = 2` is an explicit request for normal priority. It is usually functionally similar to Undefined, but it overrides the driver's policy. It is not a general performance improvement.

### High

`DevicePriority = 3` is for latency-critical devices. It is recommended for a GPU because frame delivery can be sensitive to interrupt latency. Using High on a network, audio, or storage controller can create contention and is not recommended by default.

### Low

`DevicePriority = 1` means the device tolerates higher latency. It is not a performance recommendation and is not suggested by this app.

### Message limit

`MessageNumberLimit` is the maximum number of MSI messages. The driver default is usually the right choice. Custom limits are advanced tuning for specific MSI-X workloads and can reduce stability or performance if chosen incorrectly. The app recommends **driver default** for every device.

## Device classification

The engine uses both the Windows device class and the display name:

- **GPU** — class `Display`, or names containing NVIDIA/GeForce/Radeon/Graphics/Arc.
- **Network** — class `Net`, or names containing Ethernet/Wi-Fi/Wireless/Network.
- **Audio** — class `Media`, or names containing Audio/Sound/HD Audio. This is necessary because some audio controllers report class `System`.
- **Storage** — class `SCSIAdapter`/`HDC`/`DiskDrive`/`Volume`, or names containing NVMe/SATA/RAID/AHCI/SSD.
- **USB** — class `USB`, or names containing USB/xHCI.
- **Other** — everything else.

## Safety

- Recommendations are advisory and may not match a specific vendor's quirks.
- Storage devices are deliberately marked “keep current”; do not toggle them just because the hardware reports MSI support.
- Test one device at a time and create a restore point first.
- If a recommendation makes a device unstable, restore the backup from `backups\` or use **Reset overrides**.
- A reboot is required for changes to take effect.

See [Safety](safety.md) and [Supported devices](supported-devices.md).
