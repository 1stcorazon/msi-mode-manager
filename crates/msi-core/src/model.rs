use serde::{Deserialize, Serialize};

/// Editable settings stored in the device's Interrupt Management key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MsiSettings {
    pub msi: bool,
    pub limit: Option<u32>,
    pub priority: u32,
}

impl MsiSettings {
    pub fn validate(&self) -> crate::Result<()> {
        if self.priority > 3 {
            return Err(crate::Error::Validation(
                "Interrupt priority must be between Undefined and High".into(),
            ));
        }
        if let Some(limit) = self.limit
            && limit > 2048
        {
            return Err(crate::Error::Validation(
                "Message number limit must be between 1 and 2048".into(),
            ));
        }
        Ok(())
    }
}

/// Raw state read from the registry, preserving "value absent" versus zero.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistrySnapshot {
    pub msi_key_present: bool,
    pub msisupported: Option<u32>,
    pub message_number_limit: Option<u32>,
    pub affinity_key_present: bool,
    pub device_priority: Option<u32>,
}

impl RegistrySnapshot {
    pub fn msi(&self) -> bool {
        self.msisupported == Some(1)
    }

    pub fn limit(&self) -> Option<u32> {
        self.message_number_limit
    }

    pub fn priority(&self) -> u32 {
        self.device_priority
            .filter(|value| *value <= 3)
            .unwrap_or(0)
    }

    pub fn settings(&self) -> MsiSettings {
        MsiSettings {
            msi: self.msi(),
            limit: self.limit(),
            priority: self.priority(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub instance_id: String,
    pub registry_path: String,
    pub name: String,
    pub irq: Vec<i32>,
    pub irq_text: String,
    pub supported_modes: u32,
    pub max_limit: Option<u32>,
    pub device_class: Option<String>,
    pub pnp_properties: Vec<(String, String)>,
    pub pci_properties: Vec<(String, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceKind {
    Gpu,
    Network,
    Audio,
    Storage,
    Usb,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Risk {
    Normal,
    Caution,
    High,
}

impl Risk {
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Caution => "Caution",
            Self::High => "High risk",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Device {
    pub info: DeviceInfo,
    pub snapshot: RegistrySnapshot,
    pub original: MsiSettings,
    pub current: MsiSettings,
}

impl Device {
    pub fn dirty(&self) -> bool {
        self.current != self.original
    }

    pub fn mark_saved(&mut self) {
        self.original = self.current;
        self.snapshot.msisupported = if self.current.msi {
            Some(1)
        } else if self.snapshot.msisupported.is_some() {
            Some(0)
        } else {
            None
        };
        self.snapshot.message_number_limit = self.current.limit;
        self.snapshot.device_priority = if self.current.priority == 0 {
            None
        } else {
            Some(self.current.priority)
        };
        if self.current.msi || self.current.limit.is_some() {
            self.snapshot.msi_key_present = true;
        }
        if self.current.priority > 0 {
            self.snapshot.affinity_key_present = true;
        }
    }

    pub fn kind(&self) -> DeviceKind {
        classify_device(self.info.device_class.as_deref(), &self.info.name)
    }

    pub fn risk(&self) -> Risk {
        match self.kind() {
            DeviceKind::Gpu | DeviceKind::Storage => Risk::High,
            DeviceKind::Network | DeviceKind::Audio => Risk::Caution,
            DeviceKind::Usb | DeviceKind::Other => Risk::Normal,
        }
    }
}

fn classify_device(class: Option<&str>, name: &str) -> DeviceKind {
    let class = class.unwrap_or_default().to_ascii_lowercase();
    let name = name.to_ascii_lowercase();

    let has = |needles: &[&str]| needles.iter().any(|needle| name.contains(needle));

    if class == "display"
        || has(&[
            "nvidia",
            "geforce",
            "radeon",
            "graphics",
            "arc a",
            "intel arc",
        ])
    {
        DeviceKind::Gpu
    } else if matches!(
        class.as_str(),
        "scsiadapter" | "hdc" | "diskdrive" | "volume" | "storagevolume"
    ) || has(&["nvme", "sata", "raid", "ahci", "ssd", "storage controller"])
    {
        DeviceKind::Storage
    } else if class == "net" || has(&["ethernet", "wi-fi", "wifi", "wireless", "network"]) {
        DeviceKind::Network
    } else if class == "media" || has(&["audio", "sound", "hdaudio", "high definition audio"]) {
        DeviceKind::Audio
    } else if class == "usb" || has(&["usb", "xhci"]) {
        DeviceKind::Usb
    } else {
        DeviceKind::Other
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeviceChange {
    pub instance_id: String,
    pub name: String,
    pub registry_path: String,
    pub before: RegistrySnapshot,
    pub after: MsiSettings,
    pub risk: Risk,
}

impl DeviceChange {
    pub fn summary(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if self.after.msi != self.before.msi() {
            lines.push(format!(
                "MSI mode: {} -> {}",
                if self.before.msi() {
                    "enabled"
                } else {
                    "disabled"
                },
                if self.after.msi {
                    "enabled"
                } else {
                    "disabled"
                }
            ));
        }
        if self.after.limit != self.before.limit() {
            lines.push(format!(
                "Message limit: {} -> {}",
                format_limit(self.before.limit()),
                format_limit(self.after.limit)
            ));
        }
        if self.after.priority != self.before.priority() {
            lines.push(format!(
                "Priority: {} -> {}",
                crate::props::priority_name(self.before.priority()),
                crate::props::priority_name(self.after.priority)
            ));
        }
        lines
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ScanResult {
    pub devices: Vec<Device>,
    pub skipped_no_interrupt_key: usize,
    pub skipped_problem: usize,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ApplyReport {
    pub succeeded: Vec<String>,
    pub failed: Vec<(String, String)>,
    pub backup_dir: Option<std::path::PathBuf>,
}

fn format_limit(value: Option<u32>) -> String {
    match value {
        Some(value) => value.to_string(),
        None => "driver default".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_devices_used_for_risk_labels() {
        assert_eq!(
            classify_device(Some("Display"), "AMD Radeon RX 7700 XT"),
            DeviceKind::Gpu
        );
        assert_eq!(
            classify_device(Some("SCSIAdapter"), "Standard NVM Express Controller"),
            DeviceKind::Storage
        );
        assert_eq!(
            classify_device(Some("Net"), "Intel Ethernet Controller"),
            DeviceKind::Network
        );
        assert_eq!(
            classify_device(Some("Media"), "High Definition Audio Controller"),
            DeviceKind::Audio
        );
        assert_eq!(
            classify_device(Some("USB"), "AMD USB 3.10 Host Controller"),
            DeviceKind::Usb
        );
        assert_eq!(
            classify_device(Some("Unknown"), "Some Device"),
            DeviceKind::Other
        );
    }
}
