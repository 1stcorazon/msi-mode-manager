# Recommendations

MSI Mode Manager includes **advisory** guidance based on the device class/name and the MSI/MSI-X support Windows reports.

They are **not vendor-certified**, and they are never applied automatically. **Use recommended values** only stages settings for the selected device; the normal Apply confirmation and backup still run.

## The policy

| Device type | MSI | Interrupt priority | Message limit |
|---|---|---|---|
| GPU / display, MSI supported | Enable (Recommended) | **High (Suggested — test)** | Driver default (Recommended) |
| Network, MSI supported | Enable (Recommended) | Keep current | Driver default |
| Audio controller, MSI supported | Enable (Recommended) | Keep current | Driver default |
| Storage (NVMe/SATA/RAID) | Keep current | **Keep current — no strong recommendation** | Keep current |
| USB controller | Keep current | Keep current | Keep current |
| Other / unknown | Keep current | Keep current | Keep current |
| Windows reports line-based only | Not available; keep current | Keep current | Keep current |
| Windows reports no interrupt modes | Keep current | Keep current | Keep current |

`(Recommended)` is used only where the advice is reasonably well supported. `(Suggested)` marks a common optional tweak. “Keep current” means the app will not overwrite the driver’s value.

## Important: NVMe priority is not a universal “High” or “Undefined”

Some community guides recommend setting NVMe interrupt priority to **High**. Others recommend leaving it alone or setting **Undefined**. There is no Microsoft-documented per-device best value, and the evidence is mixed:

- Microsoft documents what `IRQ_PRIORITY` means, but not which value is best for a specific device. It is a hint used to assign IRQLs; drivers may not honor a change.
  - [IRQ_PRIORITY documentation](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/ne-wdm-_irq_priority)
- The original MSI Utility author recommends leaving interrupt priorities as they are, because the mechanics are unclear and drivers may ignore the value. In a stutter troubleshooting thread he specifically suggested setting **Standard NVM Express Controller to Undefined**.
  - [Guru3D MSI Utility thread](https://forums.guru3d.com/threads/windows-line-based-vs-message-signaled-based-interrupts-msi-tool.378044/page-92)
- Experienced users in DPC-latency threads often recommend not touching priority/limit because drivers implement them when needed.
  - [ElevenForum DPC latency thread](https://www.elevenforum.com/t/dpc-latency-issues-causing-audio-pops-stuttering-videos-and-gaming.14743/)
- Independent tuning write-ups warn that priority/affinity values depend on the exact hardware and should be measured rather than copied.
  - [Lumin Tweaks: MSI Mode and Interrupts](https://lumintweaks.com/guides/msi-mode-interrupts)

Some YouTube and PC-optimization guides do recommend High for NVMe/GPU. Those are community experiments, not universal best practices. This app therefore **does not label an NVMe priority as recommended**. If you want to experiment, change one device at a time, benchmark, and keep a restore point.

## Why these values

### Undefined

`DevicePriority = 0` means “no particular priority.” Windows and the driver choose the default. It usually maps to Normal internally.

### Normal

`DevicePriority = 2` is an explicit normal-priority request. It is usually similar to Undefined but overrides the driver's policy. It is not a general performance improvement.

### High

`DevicePriority = 3` requests the lowest latency. It is a **Suggested** optional tweak for a GPU, where frame delivery can be sensitive to interrupt latency. Results vary by system; test it. High on network/audio/storage can create contention and is not recommended as a default.

### Low

`DevicePriority = 1` means the device tolerates higher latency. It is not a performance recommendation and is not suggested by this app.

### Message limit

`MessageNumberLimit` is the maximum number of MSI messages. Driver default is the conservative choice for GPU/network/audio. Storage, USB, and other devices keep their current limit because the original MSI Utility author also advises leaving driver-managed limits alone. Custom limits are advanced MSI-X tuning and can reduce stability or performance if chosen incorrectly.

## Device classification

The engine uses both the Windows device class and the display name:

- **GPU** — class `Display`, or names containing NVIDIA/GeForce/Radeon/Graphics/Arc.
- **Network** — class `Net`, or names containing Ethernet/Wi-Fi/Wireless/Network.
- **Audio** — class `Media`, or names containing Audio/Sound/HD Audio. Some audio controllers report class `System`, so the name is needed.
- **Storage** — class `SCSIAdapter`/`HDC`/`DiskDrive`/`Volume`, or names containing NVMe/SATA/RAID/AHCI/SSD.
- **USB** — class `USB`, or names containing USB/xHCI.
- **Other** — everything else.

## Safety

- Recommendations are advisory and may not match a specific vendor's quirks.
- Storage devices are deliberately marked “keep current”; do not toggle them just because the hardware reports MSI support.
- Test one device at a time and create a restore point first.
- If a change makes a device unstable, restore the backup from `backups\` or use **Reset overrides**.
- A reboot is required for changes to take effect.

See [Safety](safety.md) and [Supported devices](supported-devices.md).
