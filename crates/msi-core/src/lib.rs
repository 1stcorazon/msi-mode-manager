//! Core Windows device and registry logic for MSI Mode Manager.
//!
//! The crate is independent of the UI so device enumeration, registry writes,
//! validation, and backups can be tested and reviewed on their own.

#![cfg_attr(not(windows), allow(unused))]

#[cfg(not(windows))]
compile_error!("MSI Mode Manager is a Windows-only application.");

pub mod backup;
pub mod device;
pub mod error;
pub mod model;
pub mod platform;
pub mod props;
pub mod recommendation;
pub mod registry;

pub use backup::{
    BackupBundle, BackupInfo, BackupPaths, RestoreReport, create_backup, delete_backup,
    list_backups, load_backup, restore_backup, undo_reg_contents,
};
pub use device::scan_devices;
pub use error::{Error, Result};
pub use model::{
    ApplyReport, Device, DeviceChange, DeviceInfo, DeviceKind, MsiSettings, RegistrySnapshot, Risk,
    ScanResult,
};
pub use recommendation::{LimitAdvice, MsiAdvice, PriorityAdvice, Recommendation};
pub use registry::{apply_change, build_change_plan, read_snapshot, reset_device};

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
