use std::io;

use winreg::RegKey;
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY, KEY_WRITE};

use crate::model::{Device, DeviceChange, MsiSettings, RegistrySnapshot};
use crate::{Error, Result};

pub const ENUM_ROOT: &str = "SYSTEM\\CurrentControlSet\\Enum";
const MSI_KEY: &str = "MessageSignaledInterruptProperties";
const AFFINITY_KEY: &str = "Affinity Policy";

pub fn registry_path(instance_id: &str) -> String {
    format!("HKEY_LOCAL_MACHINE\\{ENUM_ROOT}\\{instance_id}")
}

fn interrupt_management_path(instance_id: &str) -> String {
    format!("{ENUM_ROOT}\\{instance_id}\\Device Parameters\\Interrupt Management")
}

pub fn read_snapshot(instance_id: &str) -> Result<RegistrySnapshot> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let im = hklm.open_subkey_with_flags(
        interrupt_management_path(instance_id),
        KEY_READ | KEY_WOW64_64KEY,
    )?;
    Ok(snapshot_from_interrupt_key(&im))
}

pub(crate) fn snapshot_from_interrupt_key(im: &RegKey) -> RegistrySnapshot {
    let mut snapshot = RegistrySnapshot::default();

    if let Ok(key) = im.open_subkey(MSI_KEY) {
        snapshot.msi_key_present = true;
        snapshot.msisupported = read_dword(&key, "MSISupported");
        snapshot.message_number_limit = read_dword(&key, "MessageNumberLimit");
    }

    if let Ok(key) = im.open_subkey(AFFINITY_KEY) {
        snapshot.affinity_key_present = true;
        snapshot.device_priority = read_dword(&key, "DevicePriority");
    }

    snapshot
}

pub fn build_change_plan(devices: &[Device]) -> Vec<DeviceChange> {
    devices
        .iter()
        .filter(|device| device.dirty())
        .map(|device| DeviceChange {
            instance_id: device.info.instance_id.clone(),
            name: device.info.name.clone(),
            registry_path: device.info.registry_path.clone(),
            before: device.snapshot.clone(),
            after: device.current,
            risk: device.risk(),
        })
        .collect()
}

pub fn apply_change(change: &DeviceChange) -> Result<()> {
    change.after.validate()?;
    if !crate::platform::is_elevated() {
        return Err(Error::NotElevated);
    }

    let current = read_snapshot(&change.instance_id)?;
    if current != change.before {
        return Err(Error::StaleDevice);
    }

    if let Err(error) = apply_change_inner(change) {
        let rollback = restore_snapshot(&change.instance_id, &change.before);
        return match rollback {
            Ok(()) => Err(error),
            Err(rollback_error) => Err(Error::Other(format!(
                "{error}. Rolling back also failed: {rollback_error}"
            ))),
        };
    }

    Ok(())
}

fn apply_change_inner(change: &DeviceChange) -> Result<()> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let im = hklm
        .open_subkey_with_flags(
            interrupt_management_path(&change.instance_id),
            KEY_READ | KEY_WRITE | KEY_WOW64_64KEY,
        )
        .map_err(Error::Registry)?;

    apply_to_interrupt_key(change, &im)
}

pub(crate) fn apply_to_interrupt_key(change: &DeviceChange, im: &RegKey) -> Result<()> {
    let before = &change.before;
    let after = &change.after;

    if after.msi != before.msi() {
        if after.msi {
            let (key, _) = im.create_subkey(MSI_KEY)?;
            key.set_value("MSISupported", &1u32)?;
        } else if before.msi_key_present
            && let Ok(key) = im.open_subkey_with_flags(MSI_KEY, KEY_WRITE)
        {
            key.set_value("MSISupported", &0u32)?;
        }
    }

    if after.limit != before.limit() {
        match after.limit {
            Some(limit) => {
                let (key, _) = im.create_subkey(MSI_KEY)?;
                key.set_value("MessageNumberLimit", &limit)?;
            }
            None => {
                if let Ok(key) = im.open_subkey_with_flags(MSI_KEY, KEY_WRITE) {
                    delete_value_if_exists(&key, "MessageNumberLimit")?;
                }
            }
        }
    }

    if after.priority != before.priority() {
        if after.priority == 0 {
            if let Ok(key) = im.open_subkey_with_flags(AFFINITY_KEY, KEY_WRITE) {
                delete_value_if_exists(&key, "DevicePriority")?;
            }
        } else {
            let (key, _) = im.create_subkey(AFFINITY_KEY)?;
            key.set_value("DevicePriority", &after.priority)?;
        }
    }

    Ok(())
}

/// Restore the exact pre-change values that were captured in a backup.
/// Empty registry keys are intentionally left alone; Windows treats missing
/// values as the driver default.
pub fn restore_snapshot(instance_id: &str, snapshot: &RegistrySnapshot) -> Result<()> {
    if !crate::platform::is_elevated() {
        return Err(Error::NotElevated);
    }

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let im = hklm
        .open_subkey_with_flags(
            interrupt_management_path(instance_id),
            KEY_READ | KEY_WRITE | KEY_WOW64_64KEY,
        )
        .map_err(Error::Registry)?;

    restore_to_interrupt_key(snapshot, &im)
}

pub(crate) fn restore_to_interrupt_key(snapshot: &RegistrySnapshot, im: &RegKey) -> Result<()> {
    let msi_key = match im.open_subkey_with_flags(MSI_KEY, KEY_WRITE) {
        Ok(key) => Some(key),
        Err(_) if snapshot.msisupported.is_some() || snapshot.message_number_limit.is_some() => {
            Some(im.create_subkey(MSI_KEY)?.0)
        }
        Err(_) => None,
    };
    if let Some(key) = msi_key {
        match snapshot.msisupported {
            Some(value) => key.set_value("MSISupported", &value)?,
            None => delete_value_if_exists(&key, "MSISupported")?,
        }
        match snapshot.message_number_limit {
            Some(value) => key.set_value("MessageNumberLimit", &value)?,
            None => delete_value_if_exists(&key, "MessageNumberLimit")?,
        }
    }

    let affinity_key = match im.open_subkey_with_flags(AFFINITY_KEY, KEY_WRITE) {
        Ok(key) => Some(key),
        Err(_) if snapshot.device_priority.is_some() => Some(im.create_subkey(AFFINITY_KEY)?.0),
        Err(_) => None,
    };
    if let Some(key) = affinity_key {
        match snapshot.device_priority {
            Some(value) => key.set_value("DevicePriority", &value)?,
            None => delete_value_if_exists(&key, "DevicePriority")?,
        }
    }

    Ok(())
}

/// Remove the MSI and affinity overrides for one device. Returns the state
/// captured immediately before the reset so it can be backed up.
pub fn reset_device(instance_id: &str) -> Result<RegistrySnapshot> {
    if !crate::platform::is_elevated() {
        return Err(Error::NotElevated);
    }

    let snapshot = read_snapshot(instance_id)?;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let im = hklm
        .open_subkey_with_flags(
            interrupt_management_path(instance_id),
            KEY_READ | KEY_WRITE | KEY_WOW64_64KEY,
        )
        .map_err(Error::Registry)?;

    reset_to_interrupt_key(&im)?;
    Ok(snapshot)
}

pub(crate) fn reset_to_interrupt_key(im: &RegKey) -> Result<()> {
    if let Ok(key) = im.open_subkey_with_flags(MSI_KEY, KEY_WRITE) {
        delete_value_if_exists(&key, "MSISupported")?;
        delete_value_if_exists(&key, "MessageNumberLimit")?;
    }
    if let Ok(key) = im.open_subkey_with_flags(AFFINITY_KEY, KEY_WRITE) {
        delete_value_if_exists(&key, "DevicePriority")?;
    }
    Ok(())
}

pub fn validate_settings(settings: &MsiSettings) -> Result<()> {
    settings.validate()
}

fn read_dword(key: &RegKey, name: &str) -> Option<u32> {
    if let Ok(value) = key.get_value::<u32, _>(name) {
        return Some(value);
    }
    key.get_value::<String, _>(name)
        .ok()
        .and_then(|value| value.trim().parse().ok())
}

fn delete_value_if_exists(key: &RegKey, name: &str) -> io::Result<()> {
    match key.delete_value(name) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_path_is_exact() {
        assert_eq!(
            registry_path("PCI\\VEN_10DE&DEV_2684\\4&1234&0&0008"),
            "HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Enum\\PCI\\VEN_10DE&DEV_2684\\4&1234&0&0008"
        );
    }

    #[test]
    fn snapshot_maps_to_settings() {
        let snapshot = RegistrySnapshot {
            msi_key_present: true,
            msisupported: Some(1),
            message_number_limit: Some(16),
            affinity_key_present: true,
            device_priority: Some(3),
        };
        assert_eq!(
            snapshot.settings(),
            MsiSettings {
                msi: true,
                limit: Some(16),
                priority: 3
            }
        );
    }

    #[test]
    fn invalid_priority_reads_as_undefined() {
        let snapshot = RegistrySnapshot {
            device_priority: Some(99),
            ..Default::default()
        };
        assert_eq!(snapshot.settings().priority, 0);
    }

    #[test]
    fn apply_and_restore_in_isolated_hive() {
        use winreg::enums::HKEY_CURRENT_USER;

        let unique = format!(
            "test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        );
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (tests, _) = hkcu
            .create_subkey("Software\\MSI Mode Manager Tests")
            .expect("create tests root");
        let (root, _) = tests.create_subkey(&unique).expect("create test case");
        let (parameters, _) = root
            .create_subkey("Device Parameters")
            .expect("create parameters key");
        let (interrupts, _) = parameters
            .create_subkey("Interrupt Management")
            .expect("create interrupt key");

        let (msi_key, _) = interrupts.create_subkey(MSI_KEY).expect("create MSI key");
        msi_key
            .set_value("MSISupported", &0u32)
            .expect("seed MSI value");
        drop(msi_key);

        let before = snapshot_from_interrupt_key(&interrupts);
        assert_eq!(before.msisupported, Some(0));

        let change = DeviceChange {
            instance_id: "PCI\\TEST\\0".into(),
            name: "Test device".into(),
            registry_path: "HKEY_LOCAL_MACHINE\\SYSTEM\\test".into(),
            before: before.clone(),
            after: MsiSettings {
                msi: true,
                limit: Some(16),
                priority: 3,
            },
            risk: crate::model::Risk::Normal,
        };

        apply_to_interrupt_key(&change, &interrupts).expect("apply test change");
        let applied = snapshot_from_interrupt_key(&interrupts);
        assert_eq!(applied.msisupported, Some(1));
        assert_eq!(applied.message_number_limit, Some(16));
        assert_eq!(applied.device_priority, Some(3));

        reset_to_interrupt_key(&interrupts).expect("reset test values");
        let reset = snapshot_from_interrupt_key(&interrupts);
        assert_eq!(reset.msisupported, None);
        assert_eq!(reset.message_number_limit, None);
        assert_eq!(reset.device_priority, None);

        restore_to_interrupt_key(&before, &interrupts).expect("restore test snapshot");
        let restored = snapshot_from_interrupt_key(&interrupts);
        assert_eq!(restored.msisupported, Some(0));
        assert_eq!(restored.message_number_limit, None);
        assert_eq!(restored.device_priority, None);

        drop(interrupts);
        drop(parameters);
        drop(root);
        tests.delete_subkey_all(&unique).expect("remove test case");
        let _ = hkcu.delete_subkey("Software\\MSI Mode Manager Tests");
    }
}
