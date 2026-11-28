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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriorityAdvice {
    /// Keep the driver's current priority; no strong recommendation.
    KeepCurrent,
    /// A commonly used optional tweak, not a universal best value.
    Suggested(u32),
}

impl PriorityAdvice {
    pub fn suggested_value(self) -> Option<u32> {
        match self {
            Self::KeepCurrent => None,
            Self::Suggested(value) => Some(value),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitAdvice {
    /// Keep the driver's current limit; no strong recommendation.
    KeepCurrent,
    /// Remove the override and use the driver default.
    DriverDefault,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recommendation {
    pub kind: DeviceKind,
    pub msi: MsiAdvice,
    pub priority: PriorityAdvice,
    pub limit: LimitAdvice,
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
            limit: match self.limit {
                LimitAdvice::KeepCurrent => current.limit,
                LimitAdvice::DriverDefault => None,
            },
            priority: match self.priority {
                PriorityAdvice::KeepCurrent => current.priority,
                PriorityAdvice::Suggested(value) => value,
            },
        }
    }

    pub fn matches(&self, current: &MsiSettings) -> bool {
        let msi_matches = match self.msi {
            MsiAdvice::Enable => current.msi,
            MsiAdvice::KeepCurrent | MsiAdvice::Unavailable => true,
        };
        let priority_matches = match self.priority {
            PriorityAdvice::KeepCurrent => true,
            PriorityAdvice::Suggested(value) => current.priority == value,
        };
        let limit_matches = match self.limit {
            LimitAdvice::KeepCurrent => true,
            LimitAdvice::DriverDefault => current.limit.is_none(),
        };
        msi_matches && priority_matches && limit_matches
    }

    pub fn msi_text(&self) -> String {
        match self.msi {
            MsiAdvice::Enable => "Enable (Recommended)".into(),
            MsiAdvice::KeepCurrent => "Keep current".into(),
            MsiAdvice::Unavailable => "Not available".into(),
        }
    }

    pub fn priority_text(&self) -> String {
        match self.priority {
            PriorityAdvice::KeepCurrent => "Keep current (no strong recommendation)".into(),
            PriorityAdvice::Suggested(value) => format!(
                "{} (Suggested — test on your system)",
                props::priority_name(value)
            ),
        }
    }

    pub fn limit_text(&self) -> &'static str {
        match self.limit {
            LimitAdvice::KeepCurrent => "Keep current (no strong recommendation)",
            LimitAdvice::DriverDefault => "Driver default (Recommended)",
        }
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
            priority: PriorityAdvice::KeepCurrent,
            limit: LimitAdvice::KeepCurrent,
            reason:
                "Windows reports line-based interrupts only. MSI is not available for this device."
                    .into(),
        };
    }

    match kind {
        DeviceKind::Gpu => Recommendation {
            kind,
            msi: MsiAdvice::Enable,
            priority: PriorityAdvice::Suggested(3),
            limit: LimitAdvice::DriverDefault,
            reason:
                "Display device with MSI/MSI-X support. MSI is recommended. High priority is a common optional GPU tweak, but results vary by system; test it."
                    .into(),
        },
        DeviceKind::Network => Recommendation {
            kind,
            msi: MsiAdvice::Enable,
            priority: PriorityAdvice::KeepCurrent,
            limit: LimitAdvice::DriverDefault,
            reason:
                "Network adapter with MSI/MSI-X support. MSI is recommended; leave the interrupt priority as the driver set it."
                    .into(),
        },
        DeviceKind::Audio => Recommendation {
            kind,
            msi: MsiAdvice::Enable,
            priority: PriorityAdvice::KeepCurrent,
            limit: LimitAdvice::DriverDefault,
            reason:
                "Audio controller with MSI/MSI-X support. MSI is recommended; leave the interrupt priority as the driver set it."
                    .into(),
        },
        DeviceKind::Storage => keep_current(
            kind,
            "Storage device. Keep the current MSI state and interrupt priority. Some community guides suggest High for NVMe, but evidence is mixed; the original MSI Utility author recommends leaving priority unchanged.",
        ),
        DeviceKind::Usb => keep_current(
            kind,
            "USB controller. Keep the current MSI state and priority; no strong evidence that changing them helps, and input devices can be affected.",
        ),
        DeviceKind::Other => keep_current(
            kind,
            "No strong per-device recommendation. Keep the current MSI state and interrupt priority.",
        ),
    }
}

fn keep_current(kind: DeviceKind, reason: &str) -> Recommendation {
    Recommendation {
        kind,
        msi: MsiAdvice::KeepCurrent,
        priority: PriorityAdvice::KeepCurrent,
        limit: LimitAdvice::KeepCurrent,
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
        assert_eq!(recommendation.priority, PriorityAdvice::Suggested(3));
        assert_eq!(recommendation.limit, LimitAdvice::DriverDefault);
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
            let current = MsiSettings {
                msi: false,
                priority: 2,
                limit: None,
            };
            let recommendation = device(name, class, 3, current).recommendation();
            assert_eq!(recommendation.msi, MsiAdvice::Enable);
            assert_eq!(recommendation.priority, PriorityAdvice::KeepCurrent);
            assert_eq!(recommendation.limit, LimitAdvice::DriverDefault);
            assert_eq!(recommendation.settings(current).priority, 2);
        }
    }

    #[test]
    fn storage_keeps_current_msi_and_priority() {
        let current = MsiSettings {
            msi: true,
            priority: 3,
            limit: Some(8),
        };
        let storage = device("Standard NVM Express Controller", "SCSIAdapter", 7, current);
        let recommendation = storage.recommendation();
        assert_eq!(recommendation.msi, MsiAdvice::KeepCurrent);
        assert_eq!(recommendation.priority, PriorityAdvice::KeepCurrent);
        assert_eq!(recommendation.limit, LimitAdvice::KeepCurrent);
        let settings = recommendation.settings(current);
        assert!(settings.msi);
        assert_eq!(settings.priority, 3, "NVMe priority must be preserved");
        assert_eq!(settings.limit, Some(8), "NVMe limit must be preserved");
        assert!(recommendation.matches(&current));
    }

    #[test]
    fn line_only_and_unknown_modes_are_not_forced() {
        let line_only = device("Legacy Device", "Other", 1, MsiSettings::default());
        let recommendation = line_only.recommendation();
        assert_eq!(recommendation.msi, MsiAdvice::Unavailable);
        assert_eq!(recommendation.priority, PriorityAdvice::KeepCurrent);
        assert_eq!(recommendation.limit, LimitAdvice::KeepCurrent);
        assert!(!recommendation.settings(line_only.current).msi);

        let unknown = device("Unknown Device", "Other", 0, MsiSettings::default());
        let recommendation = unknown.recommendation();
        assert_eq!(recommendation.msi, MsiAdvice::KeepCurrent);
        assert_eq!(recommendation.priority, PriorityAdvice::KeepCurrent);
        assert_eq!(recommendation.limit, LimitAdvice::KeepCurrent);
    }
}
