use windows_sys::Win32::Foundation::DEVPROPKEY;
use windows_sys::core::GUID;

const fn propkey(fmtid: u128, pid: u32) -> DEVPROPKEY {
    DEVPROPKEY {
        fmtid: GUID::from_u128(fmtid),
        pid,
    }
}

// PNP device properties.
// DEVPKEY_NAME is the localized name Windows uses in UI.
pub const DEVPKEY_NAME: DEVPROPKEY = propkey(0xB725F130_47EF_101A_A5F1_02608C9EEBAC, 10);
pub const DEVPKEY_DEVICE_CLASS: DEVPROPKEY = propkey(0xA45C254E_DF1C_4EFD_8020_67D146A850E0, 9);
pub const DEVPKEY_DEVICE_MANUFACTURER: DEVPROPKEY =
    propkey(0xA45C254E_DF1C_4EFD_8020_67D146A850E0, 13);
pub const DEVPKEY_DEVICE_LOCATION_INFO: DEVPROPKEY =
    propkey(0xA45C254E_DF1C_4EFD_8020_67D146A850E0, 15);
pub const DEVPKEY_DEVICE_PDO_NAME: DEVPROPKEY = propkey(0xA45C254E_DF1C_4EFD_8020_67D146A850E0, 16);
pub const DEVPKEY_DEVICE_INSTANCE_ID: DEVPROPKEY =
    propkey(0x78C34FC8_104A_4ACA_9EA4_524D52996E57, 256);
pub const DEVPKEY_DEVICE_DRIVER_VERSION: DEVPROPKEY =
    propkey(0xA8B865DD_2E3D_4094_AD97_E593A70C75D6, 3);
pub const DEVPKEY_DEVICE_DRIVER_INF_PATH: DEVPROPKEY =
    propkey(0xA8B865DD_2E3D_4094_AD97_E593A70C75D6, 5);
pub const DEVPKEY_DEVICE_DRIVER_PROVIDER: DEVPROPKEY =
    propkey(0xA8B865DD_2E3D_4094_AD97_E593A70C75D6, 9);
pub const DEVPKEY_DEVICE_DRIVER_RANK: DEVPROPKEY =
    propkey(0xA8B865DD_2E3D_4094_AD97_E593A70C75D6, 14);

// PCI device properties.
pub const DEVPKEY_PCI_DEVICE_TYPE: DEVPROPKEY = propkey(0x3AB22E31_8264_4B4E_9AF5_A8D2D8E33E62, 1);
pub const DEVPKEY_PCI_MAX_SPEED: DEVPROPKEY = propkey(0x3AB22E31_8264_4B4E_9AF5_A8D2D8E33E62, 11);
pub const DEVPKEY_PCI_MAX_LANES: DEVPROPKEY = propkey(0x3AB22E31_8264_4B4E_9AF5_A8D2D8E33E62, 12);
pub const DEVPKEY_PCI_INTERRUPT_MODES: DEVPROPKEY =
    propkey(0x3AB22E31_8264_4B4E_9AF5_A8D2D8E33E62, 14);
pub const DEVPKEY_PCI_MAX_MSI_LIMIT: DEVPROPKEY =
    propkey(0x3AB22E31_8264_4B4E_9AF5_A8D2D8E33E62, 15);

pub fn priority_name(value: u32) -> &'static str {
    match value {
        0 => "Undefined",
        1 => "Low",
        2 => "Normal",
        3 => "High",
        _ => "Undefined",
    }
}

pub fn priority_description(value: u32) -> &'static str {
    match value {
        0 => "The device does not require a particular interrupt priority.",
        1 => "The device tolerates higher-than-normal interrupt latency.",
        2 => "The device requires normal interrupt priority.",
        3 => "The device requires low interrupt latency and high-priority interrupts.",
        _ => "",
    }
}

pub fn format_interrupt_modes(raw: u32) -> String {
    if raw == 0 {
        return "Unknown".to_string();
    }

    let mut modes = Vec::new();
    if raw & 1 != 0 {
        modes.push("Line-based");
    }
    if raw & 2 != 0 {
        modes.push("MSI");
    }
    if raw & 4 != 0 {
        modes.push("MSI-X");
    }
    if modes.is_empty() || raw & !7 != 0 {
        modes.push("Unknown");
    }
    modes.join(", ")
}

pub fn format_pci_type(raw: u32) -> String {
    match raw {
        0 => "PCI conventional".into(),
        1 => "PCI-X".into(),
        2 => "PCI Express endpoint".into(),
        3 => "PCI Express legacy endpoint".into(),
        4 => "PCI Express root complex integrated endpoint".into(),
        5 => "PCI Express treated as PCI".into(),
        6 => "PCI conventional bridge".into(),
        7 => "PCI-X bridge".into(),
        8 => "PCI Express root port".into(),
        9 => "PCI Express upstream switch port".into(),
        10 => "PCI Express downstream switch port".into(),
        11 => "PCI Express to PCI-X bridge".into(),
        12 => "PCI-X to PCI Express bridge".into(),
        13 => "PCI Express treated as PCI bridge".into(),
        other => format!("Unknown ({other})"),
    }
}

pub fn format_link_speed(raw: u32) -> String {
    match raw {
        0 => "Unknown".into(),
        1 => "Gen 1 (2.5 GT/s)".into(),
        2 => "Gen 2 (5 GT/s)".into(),
        3 => "Gen 3 (8 GT/s)".into(),
        4 => "Gen 4 (16 GT/s)".into(),
        5 => "Gen 5 (32 GT/s)".into(),
        6 => "Gen 6 (64 GT/s)".into(),
        other => format!("Unknown ({other})"),
    }
}

pub fn format_irq(irqs: &[i32]) -> String {
    if irqs.is_empty() {
        "—".to_string()
    } else {
        irqs.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Compact table version. The details pane always shows the full list.
pub fn format_irq_compact(irqs: &[i32]) -> String {
    match irqs {
        [] => "—".to_string(),
        [only] => only.to_string(),
        [first, second] => format!("{first}, {second}"),
        _ => format!("{}…{}", irqs[0], irqs[irqs.len() - 1]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_are_readable() {
        assert_eq!(format_interrupt_modes(7), "Line-based, MSI, MSI-X");
        assert_eq!(format_interrupt_modes(2), "MSI");
        assert_eq!(format_interrupt_modes(0), "Unknown");
        assert_eq!(format_interrupt_modes(8), "Unknown");
    }

    #[test]
    fn irq_list_is_readable() {
        assert_eq!(format_irq(&[-5, -6]), "-5, -6");
        assert_eq!(format_irq(&[]), "—");
        assert_eq!(format_irq_compact(&[]), "—");
        assert_eq!(format_irq_compact(&[-5]), "-5");
        assert_eq!(format_irq_compact(&[-5, -6]), "-5, -6");
        assert_eq!(format_irq_compact(&[-20, -21, -22]), "-20…-22");
    }

    #[test]
    fn priority_names_match_windows() {
        assert_eq!(priority_name(0), "Undefined");
        assert_eq!(priority_name(3), "High");
    }
}
