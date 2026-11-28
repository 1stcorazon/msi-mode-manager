# FAQ

## Is this the same as the original MSI Utility v3?

It is an independent Rust rewrite of the same idea. It reads and writes the same core registry values and follows the same device scope (PCI devices with an `Interrupt Management` key), but the UI, code, backups, elevation model, and safety features are new. No original code or assets are included.

## What does MSI stand for here?

**Message Signaled Interrupts.** It is unrelated to Micro-Star International (MSI), the motherboard and GPU vendor.

## Is it safe?

It is as safe as changing interrupt settings can be. The app backs up every affected device and refuses to write when it cannot create a backup, but a bad MSI configuration can still destabilize a device or prevent booting. Read [Safety](safety.md), create a restore point, and test on a non-critical device first.

## Do I need to install anything?

No. The release is a portable ZIP with one executable. There is no installer, service, driver, or runtime.

## Does it run in the background?

No. There is no service, tray icon, startup entry, scheduled task, or updater. When you close the window, the process exits.

## Does it phone home?

No. The app has no telemetry and no network client. The About dialog can open the GitHub page in your browser, but that is a user-initiated shell action, not a network request from the app.

## What files does it create?

Only a timestamped `backups\` folder next to the executable, and only when you apply or reset changes. It contains `backup.json` and `undo.reg`. There is no config, log, cache, or AppData folder.

## Why does it need administrator rights?

The MSI settings live under `HKLM\SYSTEM\CurrentControlSet\Enum`, which standard users cannot write. Reading works without elevation, so the app starts read-only and only asks for elevation when you want to edit.

## Why is the IRQ negative?

Windows represents MSI interrupts with negative IRQ values in these APIs. A positive value is generally line-based. Multiple values mean the device has multiple interrupt resources.

## What do the recommendations mean?

The app gives advisory per-device guidance based on the device type and the MSI/MSI-X support Windows reports:

- GPU: MSI enabled, priority **High (Suggested — test)**
- Network/audio: MSI enabled, priority **keep current**
- Storage/NVMe/USB/other: keep the current MSI state, priority, and message limit
- GPU/network/audio message limit: driver default (Recommended)

`(Recommended)` is reserved for well-supported advice. GPU High is marked **Suggested** because results vary. The app deliberately does **not** recommend a specific NVMe priority: some guides suggest High, while the original MSI Utility author recommends leaving it as-is. See [Recommendations](recommendations.md).

## Does it support every GPU or audio device?

Vendor-wise, yes: AMD, NVIDIA, Intel, and other PCI GPUs/audio controllers can appear. Device-wise, not automatically: the device must be PCI, expose an `Interrupt Management` key, and Windows must report MSI/MSI-X support. Non-PCI devices, audio endpoints, problem devices, and hardware that only supports line-based interrupts are not usable with MSI. See [Supported devices](supported-devices.md).

## Should I set NVMe priority to High?

There is no universally correct answer. Some community guides recommend it; others (including the original MSI Utility author) recommend leaving the driver's priority alone. Microsoft documents the meaning of the priority value but not a per-device best value. The app therefore preserves the current NVMe priority instead of labeling High or Undefined as recommended. If you experiment, test one device at a time and keep a restore point.

## Why is a GPU or NVMe drive marked high risk?

Those devices are often required to boot Windows or initialize the display. A bad interrupt configuration can cause a black screen, storage errors, or a boot failure. The app still allows it, but warns and creates a backup.

## Do I need to reboot?

Yes. Windows applies the interrupt configuration during device initialization. Disabling/enabling a device in Device Manager may work sometimes, but a reboot is the reliable path.

## Will settings survive a driver update?

Not always. Driver updates can reset or re-enumerate devices. Re-run the tool after a major update if needed.

## Does it support Windows 10?

The code targets Windows 10/11 x64. It is developed and tested on Windows 11. Windows 10 should work because the APIs and registry semantics are the same, but it is not part of the current release test matrix.

## Does it support ARM64 or 32-bit Windows?

Not currently. The release is x64.

## Can I see the source?

Yes. The entire application is in this repository under the MIT license. The release workflow builds from source and publishes a provenance attestation.

## Why is the executable unsigned?

Code-signing certificates cost money and require an identity verification process. The project publishes SHA-256 checksums and GitHub build attestations instead. You can always build from source. If an open-source signing option becomes available, it can be added to the release workflow.

## Can I use it commercially?

The MIT license permits commercial use, modification, and redistribution, provided the copyright/license notice is retained. The software comes with no warranty. Do not imply endorsement by Microsoft, AMD, NVIDIA, Micro-Star, or the original author.

## Why does the app not remember my window size or theme?

Persistence would require a config file or registry entry, which conflicts with the no-trace portable design. The app starts in **dark mode** with default window geometry every run. Use the sun/moon button in the header to switch themes for the current session.
