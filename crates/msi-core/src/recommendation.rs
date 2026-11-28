use crate::model::{Device, DeviceKind, MsiSettings};
use crate::props;

/// Advisory MSI recommendation. This is never applied automatically.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsiAdvice {
    /// Enabling MSI is likely beneficial and the hardware reports support.
    Enable,
    /// Keep the current value; no strong recommendation either way.
    KeepCurrent,
    /// Windows reports no MSI/MSI-X support for the device.
    Unavailable,
}

impl MsiAdvice {
    pub fn label(self) -> &'static str {
        match self {
            Self::Enable => "Enable",
            Self::KeepCurrent => "Keep current",
            Self::Unavailable => "Not available",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recommendation {
    pub kind: DeviceKind,
    pub msi: MsiAdvice,
    pub priority: u32,
    pub limit: Option<u32>,
    pub reason: String,
}

impl Recommendation {
    /// Produce the settings that would realize this recommendation without
    /// changing the MSI value when the advice is "keep current".
    pub fn settings(&self, current: MsiSettings) -> MsiSettings {
        MsiSettings {
            msi: match self.msi {
                MsiAdvice::Enable => true,
                MsiAdvice::KeepCurrent | MsiAdvice::Unavailable => current.msi,
            },
            limit: self.limit,
            priority: self.priority,
        }
    }

    pub fn matches(&self, current: &MsiSettings) -> bool {
        let msi_matches = match self.msi {
            MsiAdvice::Enable => current.msi,
            MsiAdvice::KeepCurrent | MsiAdvice::Unavailable => true,
        };
        msi_matches && current.priority == self.priority && current.limit == self.limit
    }

    pub fn msi_text(&self) -> String {
        match self.msi {
            MsiAdvice::Enable => "Enable (Recommended)".into(),
            MsiAdvice::KeepCurrent => "Keep current".into(),
            MsiAdvice::Unavailable => "Not available".into(),
        }
    }

    pub fn priority_text(&self) -> String {
        format!("{} (Recommended)", props::priority_name(self.priority))
    }

    pub fn limit_text(&self) -> &'static str {
        "Driver default (Recommended)"
    }
}

pub fn recommend(device: &Device) -> Recommendation {
    let kind = device.kind();
    let modes = device.info.supported_modes;

    if modes == 0 {
        return keep_current(
            kind,
            "Windows did not report the device's interrupt modes. No automatic recommendation.",
        );
    }

    if modes & 0b110 == 0 {
        return Recommendation {
            kind,
            msi: MsiAdvice::Unavailable,
            priority: 0,
            limit: None,
            reason:
                "Windows reports line-based interrupts only. MSI is not available for this device."
                    .into(),
        };
    }

    match kind {
        DeviceKind::Gpu => Recommendation {
            kind,
            msi: MsiAdvice::Enable,
            priority: 3,
            limit: None,
            reason:
                "Display device with MSI/MSI-X support. Enable MSI and use High interrupt priority for lower latency."
                    .into(),
        },
        DeviceKind::Network => Recommendation {
            kind,
            msi: MsiAdvice::Enable,
            priority: 0,
            limit: None,
            reason:
                "Network adapter with MSI/MSI-X support. MSI is generally recommended; leave the interrupt priority to the driver default."
                    .into(),
        },
        DeviceKind::Audio => Recommendation {
            kind,
            msi: MsiAdvice::Enable,
            priority: 0,
            limit: None,
            reason:
                "Audio controller with MSI/MSI-X support. MSI is generally recommended; leave the interrupt priority to the driver default."
                    .into(),
        },
        DeviceKind::Storage => keep_current(
            kind,
            "Storage device. Keep the current MSI state; interrupt changes here can prevent Windows from booting.",
        ),
        DeviceKind::Usb => keep_current(
            kind,
            "USB controller. Keep the current MSI state; priority changes are rarely useful and can affect input devices.",
        ),
        DeviceKind::Other => keep_current(
            kind,
            "No strong per-device recommendation. Keep the current MSI state and use the driver default priority.",
        ),
    }
}

fn keep_current(kind: DeviceKind, reason: &str) -> Recommendation {
    Recommendation {
        kind,
        msi: MsiAdvice::KeepCurrent,
        priority: 0,
        limit: None,
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Device, DeviceInfo, MsiSettings, RegistrySnapshot};

    fn device(name: &str, class: &str, modes: u32, current: MsiSettings) -> Device {
        Device {
            info: DeviceInfo {
                instance_id: "PCI\\TEST\\0".into(),
                registry_path: "HKEY_LOCAL_MACHINE\\SYSTEM\\test".into(),
                name: name.into(),
                supported_modes: modes,
                device_class: Some(class.into()),
                ..Default::default()
            },
            snapshot: RegistrySnapshot::default(),
            original: current,
            current,
        }
    }

    #[test]
    fn classifies_gpu_audio_storage_network_and_usb() {
        let gpu = device(
            "AMD Radeon RX 7700 XT",
            "Display",
            3,
            MsiSettings::default(),
        );
        assert_eq!(gpu.kind(), DeviceKind::Gpu);

        let audio = device(
            "High Definition Audio Controller",
            "System",
            3,
            MsiSettings::default(),
        );
        assert_eq!(audio.kind(), DeviceKind::Audio);

        let nvme = device(
            "Standard NVM Express Controller",
            "SCSIAdapter",
            7,
            MsiSettings::default(),
        );
        assert_eq!(nvme.kind(), DeviceKind::Storage);

        let nic = device(
            "Intel(R) Ethernet Controller (3) I225-V",
            "Net",
            7,
            MsiSettings::default(),
        );
        assert_eq!(nic.kind(), DeviceKind::Network);

        let usb = device(
            "AMD USB 3.10 eXtensible Host Controller",
            "USB",
            7,
            MsiSettings::default(),
        );
        assert_eq!(usb.kind(), DeviceKind::Usb);
    }

    #[test]
    fn gpu_gets_msi_and_high_priority() {
        let gpu = device(
            "AMD Radeon RX 7700 XT",
            "Display",
            3,
            MsiSettings::default(),
        );
        let recommendation = gpu.recommendation();
        assert_eq!(recommendation.msi, MsiAdvice::Enable);
        assert_eq!(recommendation.priority, 3);
        assert_eq!(recommendation.limit, None);
        assert_eq!(
            recommendation.settings(gpu.current),
            MsiSettings {
                msi: true,
                priority: 3,
                limit: None
            }
        );
        assert!(!recommendation.matches(&gpu.current));
        assert!(recommendation.matches(&recommendation.settings(gpu.current)));
    }

    #[test]
    fn network_and_audio_keep_priority_default() {
        for (name, class) in [
            ("Intel(R) Wi-Fi 6 AX200", "Net"),
            ("High Definition Audio Controller", "System"),
        ] {
            let recommendation = device(name, class, 3, MsiSettings::default()).recommendation();
            assert_eq!(recommendation.msi, MsiAdvice::Enable);
            assert_eq!(recommendation.priority, 0);
        }
    }

    #[test]
    fn storage_keeps_current_msi_state() {
        let current = MsiSettings {
            msi: true,
            priority: 3,
            limit: Some(8),
        };
        let storage = device("Standard NVM Express Controller", "SCSIAdapter", 7, current);
        let recommendation = storage.recommendation();
        assert_eq!(recommendation.msi, MsiAdvice::KeepCurrent);
        assert!(recommendation.settings(current).msi);
        assert_eq!(recommendation.priority, 0);
        assert!(!recommendation.matches(&current));
    }

    #[test]
    fn line_only_and_unknown_modes_are_not_forced() {
        let line_only = device("Legacy Device", "Other", 1, MsiSettings::default());
        let recommendation = line_only.recommendation();
        assert_eq!(recommendation.msi, MsiAdvice::Unavailable);
        assert!(!recommendation.settings(line_only.current).msi);

        let unknown = device("Unknown Device", "Other", 0, MsiSettings::default());
        let recommendation = unknown.recommendation();
        assert_eq!(recommendation.msi, MsiAdvice::KeepCurrent);
    }
}
