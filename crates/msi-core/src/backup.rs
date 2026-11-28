use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

use crate::model::{DeviceChange, MsiSettings, RegistrySnapshot, Risk};
use crate::{Error, Result};

const SCHEMA_VERSION: u32 = 2;
const MIN_COMPATIBLE_SCHEMA: u32 = 1;
const MAX_MANIFEST_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupBundle {
    pub schema_version: u32,
    pub created_at: String,
    pub app_version: String,
    pub changes: Vec<BackupDevice>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupDevice {
    pub instance_id: String,
    pub name: String,
    pub registry_path: String,
    pub before: RegistrySnapshot,
    pub after: MsiSettings,
    pub risk: Risk,
}

#[derive(Clone, Debug)]
pub struct BackupPaths {
    pub directory: PathBuf,
    pub manifest: PathBuf,
    pub undo_reg: PathBuf,
}

#[derive(Clone, Debug)]
pub struct BackupInfo {
    pub directory: PathBuf,
    /// Sortable ISO-like timestamp used for ordering.
    pub created_at: String,
    /// Timestamp formatted with the current Windows regional settings.
    pub created_at_display: String,
    pub device_count: usize,
    pub app_version: String,
    /// Set when the folder exists but its manifest is missing or invalid.
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct RestoreReport {
    pub succeeded: Vec<String>,
    pub failed: Vec<(String, String)>,
}

fn is_reparse_point(path: &Path) -> bool {
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    fs::symlink_metadata(path)
        .map(|metadata| metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
        .unwrap_or(false)
}

pub fn create_backup(app_dir: &Path, changes: &[DeviceChange]) -> Result<BackupPaths> {
    if changes.is_empty() {
        return Err(Error::Validation("There are no changes to back up".into()));
    }

    let root = app_dir.join("backups");
    fs::create_dir_all(&root).map_err(|error| Error::Backup(error.to_string()))?;
    if is_reparse_point(&root) {
        return Err(Error::Backup(
            "The backups folder is a reparse point; refusing to write through it".into(),
        ));
    }

    let (base, created_at) = local_timestamp();
    let mut suffix = 1u64;
    let directory = loop {
        let candidate = if suffix == 1 {
            root.join(&base)
        } else {
            root.join(format!("{base}-{suffix}"))
        };
        match fs::create_dir(&candidate) {
            Ok(()) => break candidate,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                if suffix == u64::MAX {
                    return Err(Error::Backup(
                        "Could not allocate a unique backup folder".into(),
                    ));
                }
                suffix += 1;
            }
            Err(error) => return Err(Error::Backup(error.to_string())),
        }
    };
    if is_reparse_point(&directory) {
        return Err(Error::Backup(
            "The backup folder is a reparse point; refusing to write through it".into(),
        ));
    }

    let bundle = BackupBundle {
        schema_version: SCHEMA_VERSION,
        created_at,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        changes: changes
            .iter()
            .map(|change| BackupDevice {
                instance_id: change.instance_id.clone(),
                name: change.name.clone(),
                registry_path: change.registry_path.clone(),
                before: change.before.clone(),
                after: change.after,
                risk: change.risk,
            })
            .collect(),
    };

    let manifest = directory.join("backup.json");
    let manifest_tmp = directory.join("backup.json.tmp");
    let json = serde_json::to_vec_pretty(&bundle)?;
    write_synced(&manifest_tmp, &json)?;

    let undo_reg = directory.join("undo.reg");
    let undo_tmp = directory.join("undo.reg.tmp");
    write_synced(&undo_tmp, &utf16le_bytes(&undo_reg_contents(&bundle)))?;

    fs::rename(&manifest_tmp, &manifest).map_err(|error| Error::Backup(error.to_string()))?;
    fs::rename(&undo_tmp, &undo_reg).map_err(|error| Error::Backup(error.to_string()))?;

    // Do not let the caller touch the registry until the safety net is
    // readable and structurally valid.
    load_backup(&directory)?;

    Ok(BackupPaths {
        directory,
        manifest,
        undo_reg,
    })
}

pub fn list_backups(app_dir: &Path) -> Vec<BackupInfo> {
    let root = app_dir.join("backups");
    if is_reparse_point(&root) {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };

    // Sort the directory names first so a cap can only hide the oldest
    // backups, never the newest ones.
    let mut directories: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && !is_reparse_point(path))
        .collect();
    directories.sort_by(|left, right| right.file_name().cmp(&left.file_name()));

    let mut backups = Vec::new();
    for path in directories.into_iter().take(1000) {
        match load_backup(&path) {
            Ok(bundle) => backups.push(BackupInfo {
                directory: path,
                created_at_display: crate::platform::format_local_datetime(&bundle.created_at),
                created_at: bundle.created_at,
                device_count: bundle.changes.len(),
                app_version: bundle.app_version,
                error: None,
            }),
            Err(error) => {
                let folder = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "Unreadable backup".into());
                backups.push(BackupInfo {
                    directory: path,
                    created_at: folder.clone(),
                    created_at_display: folder,
                    device_count: 0,
                    app_version: "unknown".into(),
                    error: Some(error.to_string()),
                });
            }
        }
    }
    backups.sort_by(|left, right| right.created_at.cmp(&left.created_at));
    backups
}

pub fn load_backup(directory: &Path) -> Result<BackupBundle> {
    if is_reparse_point(directory) {
        return Err(Error::Backup(
            "Backup folder is a reparse point; refusing to read through it".into(),
        ));
    }
    let manifest = directory.join("backup.json");
    let metadata = fs::metadata(&manifest)?;
    if metadata.len() > MAX_MANIFEST_BYTES {
        return Err(Error::Validation(
            "Backup manifest is too large to load safely".into(),
        ));
    }
    let data = fs::read(&manifest)?;
    let bundle: BackupBundle = serde_json::from_slice(&data)?;
    validate_bundle(&bundle)?;
    Ok(bundle)
}

fn validate_bundle(bundle: &BackupBundle) -> Result<()> {
    if !(MIN_COMPATIBLE_SCHEMA..=SCHEMA_VERSION).contains(&bundle.schema_version) {
        return Err(Error::Validation(
            "Backup uses an unsupported schema version".into(),
        ));
    }
    if bundle.changes.len() > 4096 {
        return Err(Error::Validation(
            "Backup contains too many device entries".into(),
        ));
    }

    let mut seen = HashSet::new();
    for device in &bundle.changes {
        if !crate::registry::is_supported_instance_id(&device.instance_id) {
            return Err(Error::Validation(format!(
                "Backup contains an unsupported device ID: {}",
                device.instance_id
            )));
        }
        if !seen.insert(&device.instance_id) {
            return Err(Error::Validation(
                "Backup contains duplicate device entries".into(),
            ));
        }
        if device.registry_path != crate::registry::registry_path(&device.instance_id) {
            return Err(Error::Validation(
                "Backup contains a mismatched registry path".into(),
            ));
        }
        device.before.validate()?;
        device.after.validate()?;
    }

    Ok(())
}

/// Delete one backup directory from the app's `backups` folder.
///
/// The target is canonicalized and checked against the canonical backup root
/// so a malformed or tampered path can never delete an unrelated directory.
pub fn delete_backup(app_dir: &Path, directory: &Path) -> Result<()> {
    let target = validated_backup_target(app_dir, directory)?;
    // Require a valid backup marker before recursively deleting the folder.
    load_backup(&target)?;
    fs::remove_dir_all(&target).map_err(|error| Error::Backup(error.to_string()))
}

/// Delete a folder that was listed as an unreadable backup.
///
/// The path checks are the same as `delete_backup`, but the manifest is not
/// parsed because it is known to be missing or invalid.
pub fn delete_unreadable_backup(app_dir: &Path, directory: &Path) -> Result<()> {
    let target = validated_backup_target(app_dir, directory)?;
    fs::remove_dir_all(&target).map_err(|error| Error::Backup(error.to_string()))
}

fn validated_backup_target(app_dir: &Path, directory: &Path) -> Result<PathBuf> {
    let raw_root = app_dir.join("backups");
    if is_reparse_point(&raw_root) || is_reparse_point(directory) {
        return Err(Error::Backup(
            "Refusing to delete a backup through a reparse point".into(),
        ));
    }

    let root = raw_root
        .canonicalize()
        .map_err(|error| Error::Backup(error.to_string()))?;
    let target = directory
        .canonicalize()
        .map_err(|error| Error::Backup(error.to_string()))?;

    if target == root || !target.starts_with(&root) {
        return Err(Error::Validation(
            "Refusing to delete a path outside the backups folder".into(),
        ));
    }
    Ok(target)
}

pub fn restore_backup(bundle: &BackupBundle) -> Result<RestoreReport> {
    validate_bundle(bundle)?;
    let mut report = RestoreReport::default();
    for device in &bundle.changes {
        match crate::registry::restore_snapshot(&device.instance_id, &device.before) {
            Ok(()) => report.succeeded.push(device.name.clone()),
            Err(error) => report.failed.push((device.name.clone(), error.to_string())),
        }
    }
    Ok(report)
}

/// Local wall-clock time from Windows, avoiding a third-party time crate.
fn local_timestamp() -> (String, String) {
    let mut time = SYSTEMTIME::default();
    unsafe {
        GetLocalTime(&mut time);
    }
    let folder = format!(
        "{:04}-{:02}-{:02}_{:02}-{:02}-{:02}",
        time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute, time.wSecond
    );
    let display = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute, time.wSecond
    );
    (folder, display)
}

fn write_synced(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = fs::File::create(path).map_err(|error| Error::Backup(error.to_string()))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|error| Error::Backup(error.to_string()))
}

fn utf16le_bytes(contents: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(2 + contents.len() * 2);
    bytes.extend_from_slice(&[0xFF, 0xFE]);
    for word in contents.encode_utf16() {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    bytes
}

pub fn undo_reg_contents(bundle: &BackupBundle) -> String {
    let mut output = String::from("Windows Registry Editor Version 5.00\r\n\r\n");
    output.push_str("; Undo file generated by MSI Mode Manager\r\n");
    output.push_str(&format!("; Created: {}\r\n\r\n", bundle.created_at));

    for device in &bundle.changes {
        output.push_str(&format!("; {}\r\n", sanitize_comment(&device.name)));
        let base = format!(
            "{}\\Device Parameters\\Interrupt Management",
            crate::registry::registry_path(&device.instance_id)
        );

        if device.before.msi_key_present || device.after.msi || device.after.limit.is_some() {
            output.push_str(&format!("[{base}\\MessageSignaledInterruptProperties]\r\n"));
            output.push_str(&dword_line("MSISupported", device.before.msisupported));
            output.push_str(&dword_line(
                "MessageNumberLimit",
                device.before.message_number_limit,
            ));
            output.push_str("\r\n");
        }

        if device.before.affinity_key_present || device.after.priority > 0 {
            output.push_str(&format!("[{base}\\Affinity Policy]\r\n"));
            output.push_str(&dword_line("DevicePriority", device.before.device_priority));
            output.push_str("\r\n");
        }
    }

    output
}

fn dword_line(name: &str, value: Option<u32>) -> String {
    match value {
        Some(value) => format!("\"{name}\"=dword:{value:08x}\r\n"),
        None => format!("\"{name}\"=-\r\n"),
    }
}

fn sanitize_comment(value: &str) -> String {
    value.replace(['\r', '\n'], " ").replace(';', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_bundle() -> BackupBundle {
        BackupBundle {
            schema_version: 1,
            created_at: "2026-01-01 12:00:00".into(),
            app_version: "1.0.0".into(),
            changes: vec![BackupDevice {
                instance_id: "PCI\\VEN_1234&DEV_5678\\1".into(),
                name: "Example GPU".into(),
                registry_path:
                    "HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Enum\\PCI\\VEN_1234&DEV_5678\\1"
                        .into(),
                before: RegistrySnapshot {
                    msi_key_present: true,
                    msisupported: Some(1),
                    message_number_limit: Some(16),
                    affinity_key_present: true,
                    device_priority: Some(3),
                },
                after: MsiSettings {
                    msi: true,
                    limit: Some(32),
                    priority: 2,
                },
                risk: Risk::High,
            }],
        }
    }

    #[test]
    fn undo_file_uses_previous_values() {
        let output = undo_reg_contents(&sample_bundle());
        assert!(output.starts_with("Windows Registry Editor Version 5.00"));
        assert!(output.contains("\"MSISupported\"=dword:00000001"));
        assert!(output.contains("\"MessageNumberLimit\"=dword:00000010"));
        assert!(output.contains("\"DevicePriority\"=dword:00000003"));
        assert!(output.contains("; Example GPU"));
    }

    #[test]
    fn invalid_backups_are_rejected() {
        let mut bundle = sample_bundle();
        bundle.schema_version = 3;
        assert!(validate_bundle(&bundle).is_err());

        let mut bundle = sample_bundle();
        bundle.changes[0].instance_id = "USB\\VID_1234&PID_5678\\1".into();
        assert!(validate_bundle(&bundle).is_err());

        let mut bundle = sample_bundle();
        bundle.changes[0].registry_path =
            "HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Enum\\PCI\\other".into();
        assert!(validate_bundle(&bundle).is_err());

        let mut bundle = sample_bundle();
        bundle.changes[0].before.msisupported = Some(9);
        assert!(validate_bundle(&bundle).is_err());

        let mut bundle = sample_bundle();
        bundle.changes[0].after.limit = Some(0);
        assert!(validate_bundle(&bundle).is_err());

        let mut bundle = sample_bundle();
        bundle.changes.push(bundle.changes[0].clone());
        assert!(validate_bundle(&bundle).is_err());
    }

    #[test]
    fn legacy_zero_message_limit_remains_loadable() {
        let mut bundle = sample_bundle();
        bundle.changes[0].before.message_number_limit = Some(0);
        assert!(validate_bundle(&bundle).is_ok());
    }

    #[test]
    fn undo_path_is_derived_from_the_instance_id() {
        let mut bundle = sample_bundle();
        bundle.changes[0].registry_path = "HKEY_LOCAL_MACHINE\\SOFTWARE\\Unrelated".into();
        let output = undo_reg_contents(&bundle);
        assert!(output.contains(
            "HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Enum\\PCI\\VEN_1234&DEV_5678\\1"
        ));
        assert!(!output.contains("SOFTWARE\\Unrelated"));
    }

    #[test]
    fn missing_values_become_delete_lines() {
        let mut bundle = sample_bundle();
        bundle.changes[0].before.msisupported = None;
        bundle.changes[0].before.message_number_limit = None;
        let output = undo_reg_contents(&bundle);
        assert!(output.contains("\"MSISupported\"=-"));
        assert!(output.contains("\"MessageNumberLimit\"=-"));
    }

    #[test]
    fn undo_removes_values_created_in_a_new_key() {
        let mut bundle = sample_bundle();
        bundle.changes[0].before.msi_key_present = false;
        bundle.changes[0].before.msisupported = None;
        bundle.changes[0].before.message_number_limit = None;
        bundle.changes[0].before.affinity_key_present = false;
        bundle.changes[0].before.device_priority = None;
        bundle.changes[0].after.msi = true;
        bundle.changes[0].after.limit = Some(32);
        bundle.changes[0].after.priority = 3;

        let output = undo_reg_contents(&bundle);
        assert!(output.contains("MessageSignaledInterruptProperties]"));
        assert!(output.contains("\"MSISupported\"=-"));
        assert!(output.contains("\"MessageNumberLimit\"=-"));
        assert!(output.contains("Affinity Policy]"));
        assert!(output.contains("\"DevicePriority\"=-"));
    }

    #[test]
    fn backup_roundtrip_writes_json_and_undo_file() {
        let root = std::env::temp_dir().join(format!(
            "msi-mode-manager-backup-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create test directory");

        let bundle = sample_bundle();
        let device = &bundle.changes[0];
        let change = DeviceChange {
            instance_id: device.instance_id.clone(),
            name: device.name.clone(),
            registry_path: device.registry_path.clone(),
            before: device.before.clone(),
            after: device.after,
            risk: device.risk,
        };

        let paths = create_backup(&root, &[change]).expect("create backup");
        assert!(paths.manifest.exists());
        assert!(paths.undo_reg.exists());

        let backups = list_backups(&root);
        assert_eq!(backups.len(), 1);
        assert_eq!(backups[0].device_count, 1);

        let loaded = load_backup(&backups[0].directory).expect("load backup");
        assert_eq!(loaded.changes[0].name, "Example GPU");

        let undo = fs::read(&paths.undo_reg).expect("read undo file");
        assert_eq!(&undo[..2], &[0xFF, 0xFE]);

        let backup_dir = backups[0].directory.clone();
        delete_backup(&root, &backup_dir).expect("delete backup");
        assert!(!backup_dir.exists());
        assert!(list_backups(&root).is_empty());

        fs::remove_dir_all(&root).expect("clean test directory");
    }

    #[test]
    fn list_reports_unreadable_backup_folders() {
        let root = std::env::temp_dir().join(format!(
            "msi-mode-manager-backup-invalid-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("backups").join("broken")).expect("create broken backup");
        fs::write(
            root.join("backups").join("broken").join("backup.json"),
            b"{",
        )
        .expect("write invalid manifest");

        let backups = list_backups(&root);
        assert_eq!(backups.len(), 1);
        assert!(backups[0].error.is_some());
        delete_unreadable_backup(&root, &backups[0].directory).expect("delete unreadable backup");
        assert!(list_backups(&root).is_empty());

        fs::remove_dir_all(&root).expect("clean test directory");
    }

    #[test]
    fn delete_backup_refuses_paths_outside_the_backup_root() {
        let root = std::env::temp_dir().join(format!(
            "msi-mode-manager-backup-delete-test-{}",
            std::process::id()
        ));
        let outside = std::env::temp_dir().join(format!(
            "msi-mode-manager-outside-delete-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
        fs::create_dir_all(root.join("backups")).expect("create backup root");
        fs::create_dir_all(&outside).expect("create outside directory");

        assert!(delete_backup(&root, &outside).is_err());
        assert!(delete_backup(&root, &root.join("backups")).is_err());
        assert!(outside.exists());
        assert!(root.join("backups").exists());

        fs::remove_dir_all(&root).expect("clean test directory");
        fs::remove_dir_all(&outside).expect("clean outside directory");
    }
}
