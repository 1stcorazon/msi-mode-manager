use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Color32, Frame, Layout, Margin, RichText, Stroke, TextEdit, Ui, Vec2,
};
use msi_core::{
    Device, DeviceChange, MsiSettings, Risk, ScanResult, build_change_plan, create_backup,
    read_snapshot, restore_backup, scan_devices,
};

use crate::dialogs;
use crate::table;
use crate::theme::{self, Palette, Theme};
use crate::widgets;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    MsiCapable,
    Modified,
    HighRisk,
}

impl Filter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::MsiCapable => "MSI capable",
            Self::Modified => "Modified",
            Self::HighRisk => "High risk",
        }
    }

    pub fn matches(self, device: &Device) -> bool {
        match self {
            Self::All => true,
            Self::MsiCapable => {
                device.current.msi
                    || device.info.supported_modes & 0b110 != 0
                    || device.original.msi
            }
            Self::Modified => device.dirty(),
            Self::HighRisk => device.risk() == Risk::High,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Irq,
    Msi,
    Modes,
    Priority,
    Limit,
    Max,
}

#[derive(Clone, Copy, Debug)]
pub struct SortState {
    pub column: SortColumn,
    pub ascending: bool,
}

impl Default for SortState {
    fn default() -> Self {
        Self {
            column: SortColumn::Name,
            ascending: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DetailsTab {
    #[default]
    Overview,
    Pnp,
    Pci,
}

#[derive(Clone, Debug)]
pub struct BackupSelection {
    pub directory: PathBuf,
    pub bundle: Arc<msi_core::BackupBundle>,
}

#[derive(Clone, Debug, Default)]
pub enum Dialog {
    #[default]
    None,
    Apply,
    Backups,
    About,
    Reset(String),
    Restore(BackupSelection),
    DeleteBackup(BackupSelection),
    DeleteUnreadableBackup(PathBuf),
    DiscardRefresh,
    ConfirmExit,
    Error(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
    pub created: Instant,
}

pub struct MsiApp {
    pub devices: Vec<Device>,
    pub selected: Option<String>,
    pub search: String,
    pub filter: Filter,
    pub sort: SortState,
    pub details_tab: DetailsTab,
    pub limit_buffers: HashMap<String, String>,
    pub invalid_limits: HashSet<String>,
    pub admin: bool,
    pub loading: bool,
    pub error: Option<String>,
    pub warnings: Vec<String>,
    pub skipped_no_interrupt: usize,
    pub skipped_problem: usize,
    pub theme: Theme,
    pub dialog: Dialog,
    pub backups: Vec<msi_core::BackupInfo>,
    pub toast: Option<Toast>,
    pub pending_reboot: bool,
    pub last_backup: Option<PathBuf>,
    pub focus_search: bool,
    pub logo: Option<egui::TextureHandle>,
    pub allow_close: bool,
    dialog_was_open: bool,
    pending_rescan: bool,
    scan_rx: Option<Receiver<msi_core::Result<ScanResult>>>,
}

impl MsiApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        let theme = debug_theme(Theme::detect());
        theme::apply(&cc.egui_ctx, theme);

        let admin = msi_core::platform::is_elevated();
        #[cfg(debug_assertions)]
        let admin = admin || std::env::var_os("MSI_MODE_MANAGER_ADMIN_PREVIEW").is_some();

        let logo = image::load_from_memory(include_bytes!("../../../assets/icon.png"))
            .ok()
            .map(|image| {
                let image = image.to_rgba8();
                let size = [image.width() as usize, image.height() as usize];
                let color = egui::ColorImage::from_rgba_unmultiplied(size, &image.into_raw());
                cc.egui_ctx
                    .load_texture("app-logo", color, egui::TextureOptions::LINEAR)
            });

        let mut app = Self {
            devices: Vec::new(),
            selected: None,
            search: String::new(),
            filter: Filter::All,
            sort: SortState::default(),
            details_tab: DetailsTab::default(),
            limit_buffers: HashMap::new(),
            invalid_limits: HashSet::new(),
            admin,
            loading: false,
            error: None,
            warnings: Vec::new(),
            skipped_no_interrupt: 0,
            skipped_problem: 0,
            theme,
            dialog: Dialog::None,
            backups: Vec::new(),
            toast: None,
            pending_reboot: false,
            last_backup: msi_core::list_backups(&msi_core::platform::app_dir())
                .iter()
                .find(|backup| backup.error.is_none())
                .map(|backup| backup.directory.clone()),
            focus_search: false,
            logo,
            allow_close: false,
            dialog_was_open: false,
            pending_rescan: false,
            scan_rx: None,
        };
        app.start_scan();

        #[cfg(debug_assertions)]
        if let Ok(dialog) = std::env::var("MSI_MODE_MANAGER_DIALOG") {
            app.dialog = match dialog.as_str() {
                "about" => Dialog::About,
                "backups" => {
                    app.backups = msi_core::list_backups(&msi_core::platform::app_dir());
                    Dialog::Backups
                }
                "delete" => {
                    app.backups = msi_core::list_backups(&msi_core::platform::app_dir());
                    app.backups
                        .first()
                        .and_then(|backup| {
                            msi_core::load_backup(&backup.directory)
                                .ok()
                                .map(|bundle| {
                                Dialog::DeleteBackup(BackupSelection {
                                    directory: backup.directory.clone(),
                                    bundle: Arc::new(bundle),
                                })
                            })
                        })
                        .unwrap_or(Dialog::Backups)
                }
                "error" => Dialog::Error(
                    "The requested operation could not be completed.\n\nThis is an example error dialog used to review the layout."
                        .into(),
                ),
                _ => Dialog::None,
            };
        }

        #[cfg(debug_assertions)]
        if let Ok(tab) = std::env::var("MSI_MODE_MANAGER_TAB") {
            app.details_tab = match tab.to_ascii_lowercase().as_str() {
                "pnp" => DetailsTab::Pnp,
                "pci" => DetailsTab::Pci,
                _ => DetailsTab::Overview,
            };
        }

        #[cfg(debug_assertions)]
        if std::env::var_os("MSI_MODE_MANAGER_TOAST").is_some() {
            app.set_toast(
                "Example notification. You can dismiss this with the X.",
                ToastKind::Info,
            );
        }

        app
    }

    pub fn palette(&self) -> Palette {
        self.theme.palette()
    }

    pub fn request_refresh(&mut self) {
        if self.dirty_count() > 0 {
            self.dialog = Dialog::DiscardRefresh;
        } else {
            self.start_scan();
        }
    }

    pub fn start_scan(&mut self) {
        if self.loading {
            self.pending_rescan = true;
            return;
        }
        self.loading = true;
        self.error = None;
        let (sender, receiver) = mpsc::channel();
        self.scan_rx = Some(receiver);
        std::thread::spawn(move || {
            let _ = sender.send(scan_devices());
        });
    }

    fn poll_scan(&mut self, ctx: &egui::Context) {
        let Some(receiver) = self.scan_rx.as_ref() else {
            return;
        };

        match receiver.try_recv() {
            Ok(Ok(scan)) => {
                self.scan_rx = None;
                self.loading = false;
                self.error = None;
                self.warnings = scan.warnings.clone();
                self.skipped_no_interrupt = scan.skipped_no_interrupt_key;
                self.skipped_problem = scan.skipped_problem;
                self.apply_scan(scan);
            }
            Ok(Err(error)) => {
                self.scan_rx = None;
                self.loading = false;
                self.error = Some(error.to_string());
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            Err(TryRecvError::Disconnected) => {
                self.scan_rx = None;
                self.loading = false;
                self.error = Some("Device scan stopped unexpectedly".into());
            }
        }

        if self.pending_rescan && !self.loading {
            self.pending_rescan = false;
            self.start_scan();
        }
    }

    fn apply_scan(&mut self, scan: ScanResult) {
        self.devices = scan.devices;
        self.limit_buffers.clear();
        self.invalid_limits.clear();

        for device in &self.devices {
            let id = device.info.instance_id.clone();
            self.limit_buffers.insert(
                id.clone(),
                device
                    .current
                    .limit
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
            );
            if let Some(limit) = device.current.limit
                && !(1..=2048).contains(&limit)
            {
                self.invalid_limits.insert(id);
            }
        }

        let still_present = self.selected.as_ref().is_some_and(|selected| {
            self.devices
                .iter()
                .any(|device| &device.info.instance_id == selected)
        });
        if !still_present {
            self.selected = self
                .devices
                .first()
                .map(|device| device.info.instance_id.clone());
        }

        #[cfg(debug_assertions)]
        if let Ok(needle) = std::env::var("MSI_MODE_MANAGER_SELECT") {
            let needle = needle.to_ascii_lowercase();
            if let Some(device) = self
                .devices
                .iter()
                .find(|device| device.info.name.to_ascii_lowercase().contains(&needle))
            {
                self.selected = Some(device.info.instance_id.clone());
            }
        }
    }

    pub fn selected_device(&self) -> Option<&Device> {
        let selected = self.selected.as_ref()?;
        self.devices
            .iter()
            .find(|device| &device.info.instance_id == selected)
    }

    pub fn dirty_count(&self) -> usize {
        self.devices.iter().filter(|device| device.dirty()).count()
    }

    pub fn visible_indices(&self) -> Vec<usize> {
        let search = self.search.trim().to_ascii_lowercase();
        let mut indices: Vec<usize> = self
            .devices
            .iter()
            .enumerate()
            .filter(|(_, device)| {
                self.filter.matches(device)
                    && (search.is_empty()
                        || device.info.name.to_ascii_lowercase().contains(&search)
                        || device
                            .info
                            .instance_id
                            .to_ascii_lowercase()
                            .contains(&search)
                        || device
                            .info
                            .pnp_properties
                            .iter()
                            .any(|(_, value)| value.to_ascii_lowercase().contains(&search)))
            })
            .map(|(index, _)| index)
            .collect();

        let ascending = self.sort.ascending;
        indices.sort_by(|left, right| {
            let left = &self.devices[*left];
            let right = &self.devices[*right];
            let ordering = match self.sort.column {
                SortColumn::Name => left
                    .info
                    .name
                    .to_ascii_lowercase()
                    .cmp(&right.info.name.to_ascii_lowercase()),
                SortColumn::Irq => left.info.irq.first().cmp(&right.info.irq.first()),
                SortColumn::Msi => left.current.msi.cmp(&right.current.msi),
                SortColumn::Modes => left.info.supported_modes.cmp(&right.info.supported_modes),
                SortColumn::Priority => left.current.priority.cmp(&right.current.priority),
                SortColumn::Limit => left.current.limit.cmp(&right.current.limit),
                SortColumn::Max => left.info.max_limit.cmp(&right.info.max_limit),
            };
            if ascending {
                ordering
            } else {
                ordering.reverse()
            }
        });
        indices
    }

    pub fn set_toast(&mut self, text: impl Into<String>, kind: ToastKind) {
        self.toast = Some(Toast {
            text: text.into(),
            kind,
            created: Instant::now(),
        });
    }

    pub fn copy(&mut self, ctx: &egui::Context, text: String) {
        ctx.copy_text(text);
        self.set_toast("Copied to clipboard", ToastKind::Info);
    }

    pub fn copy_diagnostics(&mut self, ctx: &egui::Context) {
        let selected = self
            .selected_device()
            .map(|device| format!("{} ({})", device.info.name, device.info.instance_id))
            .unwrap_or_else(|| "none".into());
        let diagnostics = format!(
            "MSI Mode Manager {}\nWindows: {}\nComputer: {}\nAdministrator: {}\nDevices: {}\nVisible: {}\nModified: {}\nSelected: {}\nSkipped (no interrupt key): {}\nSkipped (problem): {}\nWarnings: {}\nLast error: {}",
            env!("CARGO_PKG_VERSION"),
            msi_core::platform::windows_description(),
            msi_core::platform::computer_name(),
            self.admin,
            self.devices.len(),
            self.visible_indices().len(),
            self.dirty_count(),
            selected,
            self.skipped_no_interrupt,
            self.skipped_problem,
            self.warnings.len(),
            self.error.as_deref().unwrap_or("none"),
        );
        ctx.copy_text(diagnostics);
        self.set_toast("Diagnostics copied to clipboard", ToastKind::Info);
    }

    pub fn open_backups_folder(&mut self) {
        let directory = msi_core::platform::backups_dir();
        let _ = std::fs::create_dir_all(&directory);
        if let Err(error) = msi_core::platform::open_path(&directory) {
            self.set_toast(error.to_string(), ToastKind::Error);
        }
    }

    pub fn reload_backups(&mut self) {
        self.backups = msi_core::list_backups(&msi_core::platform::app_dir());
        if self.last_backup.as_ref().is_none_or(|path| !path.exists()) {
            self.last_backup = self
                .backups
                .iter()
                .find(|backup| backup.error.is_none())
                .map(|backup| backup.directory.clone());
        }
    }

    pub fn apply_changes(&mut self, ctx: &egui::Context) {
        if !self.admin {
            self.set_toast(
                "Restart as administrator to apply changes",
                ToastKind::Error,
            );
            return;
        }
        if !self.invalid_limits.is_empty() {
            self.set_toast(
                "Fix the highlighted message limits before applying",
                ToastKind::Error,
            );
            return;
        }
        if self.loading {
            self.set_toast(
                "Wait for the device scan to finish before applying",
                ToastKind::Error,
            );
            return;
        }

        let changes = build_change_plan(&self.devices);
        if changes.is_empty() {
            self.dialog = Dialog::None;
            return;
        }

        // Re-read every device before creating the backup. This prevents a
        // multi-device apply from writing the first devices and then failing
        // stale on a later one.
        for change in &changes {
            match read_snapshot(&change.instance_id) {
                Ok(current) if current == change.before => {}
                Ok(_) => {
                    self.dialog = Dialog::Error(format!(
                        "The registry changed for {} since the scan. Refresh the device list, review the values, and apply again.",
                        change.name
                    ));
                    return;
                }
                Err(error) => {
                    self.dialog = Dialog::Error(format!(
                        "Could not re-read {} before applying:\n\n{error}",
                        change.name
                    ));
                    return;
                }
            }
        }

        let backup_paths = match create_backup(&msi_core::platform::app_dir(), &changes) {
            Ok(paths) => paths,
            Err(error) => {
                self.dialog = Dialog::Error(format!(
                    "The changes were not applied because the backup could not be created.\n\n{error}\n\nMove the app to a writable folder or choose a writable location."
                ));
                return;
            }
        };

        let mut succeeded = 0usize;
        let mut failures = Vec::new();
        for change in &changes {
            match msi_core::apply_change(change) {
                Ok(()) => {
                    succeeded += 1;
                    if let Some(device) = self
                        .devices
                        .iter_mut()
                        .find(|device| device.info.instance_id == change.instance_id)
                    {
                        device.mark_saved();
                    }
                }
                Err(error) => failures.push((change.name.clone(), error.to_string())),
            }
        }

        self.last_backup = Some(backup_paths.directory.clone());
        self.dialog = Dialog::None;
        if succeeded > 0 {
            self.pending_reboot = true;
        }

        if failures.is_empty() {
            self.set_toast(
                format!(
                    "Applied {succeeded} change{}. Reboot to activate.",
                    if succeeded == 1 { "" } else { "s" }
                ),
                ToastKind::Success,
            );
        } else {
            self.set_toast(
                format!(
                    "Applied {succeeded} device(s); {} failed. Backup saved.",
                    failures.len()
                ),
                ToastKind::Error,
            );
            self.dialog = Dialog::Error(format!(
                "Some changes failed:\n\n{}",
                failures
                    .iter()
                    .map(|(name, error)| format!("• {name}: {error}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
        }

        ctx.request_repaint();
    }

    pub fn reset_selected(&mut self, instance_id: &str, ctx: &egui::Context) {
        if !self.admin {
            self.set_toast(
                "Restart as administrator to reset a device",
                ToastKind::Error,
            );
            return;
        }
        if self.loading {
            self.dialog = Dialog::Error(
                "Wait for the device scan to finish before resetting a device.".into(),
            );
            return;
        }
        if self
            .devices
            .iter()
            .any(|device| device.info.instance_id != instance_id && device.dirty())
        {
            self.dialog = Dialog::Error(
                "Apply or discard unsaved changes on the other devices before resetting this one."
                    .into(),
            );
            return;
        }
        let Some(device) = self
            .devices
            .iter()
            .find(|device| device.info.instance_id == instance_id)
            .cloned()
        else {
            self.dialog = Dialog::None;
            return;
        };

        let live_snapshot = match read_snapshot(instance_id) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                self.dialog = Dialog::Error(format!(
                    "Could not read the current values before resetting:\n\n{error}"
                ));
                return;
            }
        };
        let change = DeviceChange {
            instance_id: device.info.instance_id.clone(),
            name: device.info.name.clone(),
            registry_path: device.info.registry_path.clone(),
            before: live_snapshot,
            after: MsiSettings::default(),
            risk: device.risk(),
        };
        let backup_paths = match create_backup(&msi_core::platform::app_dir(), &[change]) {
            Ok(paths) => paths,
            Err(error) => {
                self.dialog = Dialog::Error(format!(
                    "Reset was not performed because the backup could not be created.\n\n{error}"
                ));
                return;
            }
        };

        let backup_dir = backup_paths.directory;
        match msi_core::reset_device(instance_id) {
            Ok(_) => {
                self.last_backup = Some(backup_dir);
                self.pending_reboot = true;
                self.dialog = Dialog::None;
                self.set_toast("Device reset to Windows default", ToastKind::Success);
                self.start_scan();
                ctx.request_repaint();
            }
            Err(error) => {
                self.last_backup = Some(backup_dir);
                self.dialog = Dialog::Error(format!(
                    "The reset failed, but the current state was backed up.\n\n{error}"
                ));
            }
        }
    }

    pub fn restore_backup(&mut self, selection: &BackupSelection, ctx: &egui::Context) {
        if !self.admin {
            self.set_toast(
                "Restart as administrator to restore a backup",
                ToastKind::Error,
            );
            return;
        }
        if self.loading {
            self.dialog = Dialog::Error(
                "Wait for the device scan to finish before restoring a backup.".into(),
            );
            return;
        }
        if self.dirty_count() > 0 {
            self.dialog = Dialog::Error(
                "Apply or discard your unsaved changes before restoring a backup.".into(),
            );
            return;
        }

        let bundle = selection.bundle.as_ref();
        let mut changes = Vec::with_capacity(bundle.changes.len());
        for backup_device in &bundle.changes {
            let Some(device) = self
                .devices
                .iter()
                .find(|device| device.info.instance_id == backup_device.instance_id)
            else {
                self.dialog = Dialog::Error(format!(
                    "Could not restore that backup because this device is no longer present:\n\n{}",
                    backup_device.name
                ));
                return;
            };
            let live_snapshot = match read_snapshot(&backup_device.instance_id) {
                Ok(snapshot) => snapshot,
                Err(error) => {
                    self.dialog = Dialog::Error(format!(
                        "Could not read the current values for {} before restoring:\n\n{error}",
                        backup_device.name
                    ));
                    return;
                }
            };
            changes.push(DeviceChange {
                instance_id: device.info.instance_id.clone(),
                name: device.info.name.clone(),
                registry_path: device.info.registry_path.clone(),
                after: live_snapshot.settings(),
                before: live_snapshot,
                risk: device.risk(),
            });
        }

        let backup_paths = if changes.is_empty() {
            None
        } else {
            match create_backup(&msi_core::platform::app_dir(), &changes) {
                Ok(paths) => Some(paths),
                Err(error) => {
                    self.dialog = Dialog::Error(format!(
                        "The restore was not performed because the current state could not be backed up.\n\n{error}"
                    ));
                    return;
                }
            }
        };

        match restore_backup(bundle) {
            Ok(report) => {
                if let Some(paths) = backup_paths {
                    self.last_backup = Some(paths.directory);
                }
                self.dialog = Dialog::None;
                if !report.succeeded.is_empty() {
                    self.pending_reboot = true;
                    self.start_scan();
                }
                if report.failed.is_empty() {
                    self.set_toast(
                        format!(
                            "Restored {} device(s). Reboot to activate.",
                            report.succeeded.len()
                        ),
                        ToastKind::Success,
                    );
                } else {
                    self.set_toast(
                        format!(
                            "Restored {} device(s); {} failed",
                            report.succeeded.len(),
                            report.failed.len()
                        ),
                        ToastKind::Error,
                    );
                    self.dialog = Dialog::Error(format!(
                        "Some devices could not be restored:\n\n{}",
                        report
                            .failed
                            .iter()
                            .map(|(name, error)| format!("• {name}: {error}"))
                            .collect::<Vec<_>>()
                            .join("\n")
                    ));
                }
                ctx.request_repaint();
            }
            Err(error) => {
                self.dialog = Dialog::Error(format!("Could not restore that backup:\n\n{error}"));
            }
        }
    }

    pub fn delete_backup(&mut self, path: &std::path::Path, ctx: &egui::Context) {
        match msi_core::delete_backup(&msi_core::platform::app_dir(), path) {
            Ok(()) => {
                self.reload_backups();
                self.dialog = Dialog::Backups;
                self.set_toast("Backup deleted", ToastKind::Info);
                ctx.request_repaint();
            }
            Err(error) => {
                self.dialog = Dialog::Error(format!("Could not delete that backup:\n\n{error}"));
            }
        }
    }

    pub fn delete_unreadable_backup(&mut self, path: &std::path::Path, ctx: &egui::Context) {
        match msi_core::delete_unreadable_backup(&msi_core::platform::app_dir(), path) {
            Ok(()) => {
                self.reload_backups();
                self.dialog = Dialog::Backups;
                self.set_toast("Backup folder deleted", ToastKind::Info);
                ctx.request_repaint();
            }
            Err(error) => {
                self.dialog =
                    Dialog::Error(format!("Could not delete that backup folder:\n\n{error}"));
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let dialog_open = !matches!(self.dialog, Dialog::None);
        let (refresh, search, apply, escape) = ctx.input(|input| {
            (
                input.key_pressed(egui::Key::R) && input.modifiers.ctrl,
                input.key_pressed(egui::Key::F) && input.modifiers.ctrl,
                input.key_pressed(egui::Key::Enter) && input.modifiers.ctrl,
                input.key_pressed(egui::Key::Escape),
            )
        });

        if !dialog_open && refresh {
            self.request_refresh();
        }
        if !dialog_open && search {
            self.focus_search = true;
        }
        if !dialog_open
            && apply
            && self.admin
            && !self.loading
            && self.dirty_count() > 0
            && self.invalid_limits.is_empty()
            && self.error.is_none()
        {
            self.dialog = Dialog::Apply;
        }
        if !dialog_open && apply && self.admin && self.dirty_count() > 0 {
            if !self.invalid_limits.is_empty() {
                self.set_toast(
                    "Fix the highlighted message limits before applying",
                    ToastKind::Error,
                );
            } else if self.error.is_some() {
                self.set_toast(
                    "Refresh the device list and resolve the scan error before applying",
                    ToastKind::Error,
                );
            } else if self.loading {
                self.set_toast(
                    "Wait for the device scan to finish before applying",
                    ToastKind::Error,
                );
            }
        }
        if escape {
            self.dialog = Dialog::None;
        }
    }

    fn render_top(&mut self, ui: &mut Ui, palette: Palette) {
        egui::Panel::top("top")
            .frame(
                Frame::new()
                    .fill(palette.surface)
                    .inner_margin(Margin::symmetric(18, 12)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    logo(ui, palette, self.logo.as_ref());
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("MSI Mode Manager")
                                .size(18.0)
                                .strong()
                                .color(palette.text),
                        );
                        ui.label(
                            RichText::new("Message Signaled Interrupts for Windows")
                                .size(11.0)
                                .color(palette.muted),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let theme_icon = if self.theme.dark {
                            widgets::Icon::Sun
                        } else {
                            widgets::Icon::Moon
                        };
                        if widgets::icon_button(ui, theme_icon, palette, true)
                            .on_hover_text(if self.theme.dark {
                                "Switch to light theme"
                            } else {
                                "Switch to dark theme"
                            })
                            .clicked()
                        {
                            self.theme.dark = !self.theme.dark;
                            self.theme.accent = theme::accent_for(self.theme.dark);
                            theme::apply(ui.ctx(), self.theme);
                        }
                        if widgets::secondary_icon_button(
                            ui,
                            widgets::Icon::Folder,
                            "Backups",
                            palette,
                        )
                        .clicked()
                        {
                            self.reload_backups();
                            self.dialog = Dialog::Backups;
                        }
                        if widgets::ghost_icon_button(
                            ui,
                            widgets::Icon::Info,
                            "About",
                            palette,
                        )
                        .clicked()
                        {
                            self.dialog = Dialog::About;
                        }

                        if self.admin {
                            widgets::status_badge(
                                ui,
                                "Administrator",
                                widgets::Icon::Shield,
                                palette.success,
                                palette.success.gamma_multiply(0.12),
                                palette.success.gamma_multiply(0.30),
                            );
                        } else {
                            widgets::status_badge(
                                ui,
                                "Read-only",
                                widgets::Icon::Lock,
                                palette.warning,
                                palette.warning.gamma_multiply(0.12),
                                palette.warning.gamma_multiply(0.30),
                            );
                        }
                    });
                });

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    let response = ui.add(
                        TextEdit::singleline(&mut self.search)
                            .hint_text("Search device, instance ID, driver...")
                            .desired_width(270.0)
                            .margin(Vec2::new(9.0, 5.0)),
                    );
                    if self.focus_search {
                        response.request_focus();
                        self.focus_search = false;
                    }
                    if !self.search.is_empty()
                        && ui
                            .add(
                                egui::Button::new(RichText::new("×").color(palette.muted))
                                    .frame(false),
                            )
                            .clicked()
                    {
                        self.search.clear();
                    }

                    ui.add_space(6.0);

                    for filter in [
                        Filter::All,
                        Filter::MsiCapable,
                        Filter::Modified,
                        Filter::HighRisk,
                    ] {
                        let count = self
                            .devices
                            .iter()
                            .filter(|device| filter.matches(device))
                            .count();
                        let label = format!("{} {}", filter.label(), count);
                        let response =
                            widgets::filter_chip(ui, &label, self.filter == filter, palette);
                        let response = if filter == Filter::MsiCapable {
                            response.on_hover_text(
                                "Devices whose hardware reports MSI/MSI-X support or that currently use MSI. The app cannot force MSI on unsupported hardware.",
                            )
                        } else {
                            response
                        };
                        if response.clicked() {
                            self.filter = filter;
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let apply_enabled = self.admin
                            && self.dirty_count() > 0
                            && self.invalid_limits.is_empty()
                            && self.error.is_none()
                            && !self.loading;
                        if widgets::primary_icon_button(
                            ui,
                            widgets::Icon::Check,
                            "Apply changes",
                            palette,
                            apply_enabled,
                        )
                        .clicked()
                        {
                            self.dialog = Dialog::Apply;
                        }
                        if widgets::secondary_icon_button(
                            ui,
                            widgets::Icon::Refresh,
                            "Refresh",
                            palette,
                        )
                        .clicked()
                        {
                            self.request_refresh();
                        }
                    });
                });
            });
    }

    fn render_bottom(&mut self, ui: &mut Ui, palette: Palette) {
        egui::Panel::bottom("status")
            .exact_size(34.0)
            .frame(
                Frame::new()
                    .fill(palette.surface_alt)
                    .inner_margin(Margin::symmetric(18, 7)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if self.loading {
                        ui.add(egui::Spinner::new().size(14.0));
                        ui.label(
                            RichText::new("Scanning PCI devices...")
                                .size(11.5)
                                .color(palette.muted),
                        );
                    } else {
                        let visible = self.visible_indices().len();
                        ui.label(
                            RichText::new(format!(
                                "{} devices · {} shown · {} modified",
                                self.devices.len(),
                                visible,
                                self.dirty_count()
                            ))
                            .size(11.5)
                            .color(palette.muted),
                        );
                        if !self.invalid_limits.is_empty() {
                            ui.label(
                                RichText::new(format!(
                                    "· {} invalid limit{}",
                                    self.invalid_limits.len(),
                                    if self.invalid_limits.len() == 1 { "" } else { "s" }
                                ))
                                .size(11.5)
                                .color(palette.danger),
                            )
                            .on_hover_text(
                                "Fix the highlighted message limits before applying",
                            );
                        }
                        let issue_count = self.warnings.len() + self.skipped_problem;
                        if issue_count > 0 {
                            let response = ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("· {issue_count} scan issue{}", if issue_count == 1 { "" } else { "s" }))
                                            .size(11.5)
                                            .color(palette.warning),
                                    )
                                    .frame(false),
                                )
                                .on_hover_text("Show scan warnings and skipped devices");
                            if response.clicked() {
                                let mut details = self.warnings.clone();
                                if self.skipped_problem > 0 {
                                    details.push(format!(
                                        "{} device(s) were skipped because Windows reported a problem code.",
                                        self.skipped_problem
                                    ));
                                }
                                self.dialog = Dialog::Error(format!(
                                    "Scan warnings:\n\n{}",
                                    details
                                        .iter()
                                        .map(|warning| format!("• {warning}"))
                                        .collect::<Vec<_>>()
                                        .join("\n")
                                ));
                            }
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.pending_reboot {
                            ui.label(
                                RichText::new("Reboot required to activate changes")
                                    .size(11.5)
                                    .color(palette.warning)
                                    .strong(),
                            );
                        } else if let Some(backup) = &self.last_backup
                            && backup.exists()
                            && ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Last backup")
                                            .size(11.0)
                                            .color(palette.accent),
                                    )
                                    .frame(false),
                                )
                                .on_hover_text(format!(
                                    "Open the Backups dialog\n{}",
                                    backup.display()
                                ))
                                .clicked()
                        {
                            self.reload_backups();
                            self.dialog = Dialog::Backups;
                        }
                    });
                });
            });
    }

    fn render_admin_banner(&mut self, ui: &mut Ui, palette: Palette) {
        if self.admin {
            return;
        }

        Frame::new()
            .fill(palette.warning.gamma_multiply(0.12))
            .stroke(Stroke::new(1.0, palette.warning.gamma_multiply(0.35)))
            .corner_radius(6)
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Read-only mode")
                            .strong()
                            .color(palette.warning),
                    );
                    ui.label(
                        RichText::new(
                            "Restart as administrator to change MSI, priority, or message limits.",
                        )
                        .color(palette.text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::secondary_icon_button(
                            ui,
                            widgets::Icon::Shield,
                            "Restart as administrator",
                            palette,
                        )
                        .clicked()
                        {
                            match msi_core::platform::relaunch_elevated() {
                                Ok(()) => {
                                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                                Err(error) => {
                                    self.set_toast(error.to_string(), ToastKind::Error);
                                }
                            }
                        }
                    });
                });
            });
        ui.add_space(8.0);
    }

    fn render_central(&mut self, ui: &mut Ui, palette: Palette) {
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(palette.bg)
                    .inner_margin(Margin::symmetric(14, 10)),
            )
            .show(ui, |ui| {
                self.render_admin_banner(ui, palette);
                let scan_error = self.error.clone();
                if let Some(error) = scan_error {
                    Frame::new()
                        .fill(palette.danger.gamma_multiply(0.10))
                        .stroke(Stroke::new(1.0, palette.danger.gamma_multiply(0.35)))
                        .corner_radius(6)
                        .inner_margin(Margin::symmetric(12, 10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Could not read devices")
                                        .strong()
                                        .color(palette.danger),
                                );
                                ui.label(RichText::new(&error).color(palette.text));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if widgets::secondary_button(ui, "Try again", palette).clicked()
                                    {
                                        self.start_scan();
                                    }
                                });
                            });
                        });
                    ui.add_space(8.0);
                }

                if self.loading && self.devices.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.spinner();
                            ui.add_space(8.0);
                            ui.label(RichText::new("Scanning PCI devices...").color(palette.muted));
                        });
                    });
                } else if self.devices.is_empty() && self.error.is_none() {
                    ui.centered_and_justified(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("No MSI-capable PCI devices found")
                                    .size(16.0)
                                    .color(palette.text),
                            );
                            ui.label(
                                RichText::new(
                                    "Only devices with an Interrupt Management key are shown.",
                                )
                                .color(palette.muted),
                            );
                        });
                    });
                } else if self.devices.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            RichText::new("Fix the scan error above and try again.")
                                .color(palette.muted),
                        );
                    });
                } else {
                    table::render(self, ui, palette);
                }
            });
    }

    fn render_details(&mut self, ui: &mut Ui, palette: Palette) {
        let viewport_width = ui.ctx().content_rect().width();
        let details_width = if viewport_width < 1100.0 {
            285.0
        } else if viewport_width < 1250.0 {
            330.0
        } else {
            370.0
        };
        egui::Panel::right("details")
            .resizable(true)
            .default_size(details_width)
            .min_size(280.0)
            .max_size(420.0)
            .frame(
                Frame::new()
                    .fill(palette.surface)
                    .inner_margin(Margin::symmetric(16, 12)),
            )
            .show(ui, |ui| {
                crate::details::render(self, ui, palette);
            });
    }

    fn render_toast(&mut self, ctx: &egui::Context, palette: Palette) {
        let Some(toast) = self.toast.clone() else {
            return;
        };
        if toast.created.elapsed() > Duration::from_secs(5) {
            self.toast = None;
            return;
        }

        let color = match toast.kind {
            ToastKind::Success => palette.success,
            ToastKind::Error => palette.danger,
            ToastKind::Info => palette.accent,
        };
        let mut dismiss = false;

        egui::Area::new(egui::Id::unique("toast"))
            .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -46.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(palette.surface)
                    .stroke(Stroke::new(1.0, palette.border))
                    .corner_radius(8)
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 4],
                        blur: 16,
                        spread: 0,
                        color: Color32::from_black_alpha(60),
                    })
                    .inner_margin(Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.set_max_width(440.0);
                        let font = egui::TextStyle::Body.resolve(ui.style());
                        let galley =
                            ui.painter()
                                .layout(toast.text.clone(), font, palette.text, 360.0);
                        let row_height = galley.size().y.max(24.0);
                        let content_width = 16.0 + galley.size().x + 8.0 + 24.0;
                        let (rect, _) = ui.allocate_exact_size(
                            Vec2::new(content_width, row_height),
                            egui::Sense::hover(),
                        );

                        let painter = ui.painter();
                        let center_y = rect.center().y;
                        painter.circle_filled(egui::pos2(rect.left() + 8.0, center_y), 4.0, color);
                        painter.galley(
                            egui::pos2(rect.left() + 16.0, center_y - galley.size().y / 2.0),
                            galley,
                            palette.text,
                        );

                        let close_rect = egui::Rect::from_center_size(
                            egui::pos2(rect.right() - 12.0, center_y),
                            Vec2::splat(24.0),
                        );
                        let close = ui.interact(
                            close_rect,
                            ui.scope_id().with("toast-close"),
                            egui::Sense::click(),
                        );
                        if close.hovered() {
                            painter.circle_filled(close_rect.center(), 11.0, palette.hover);
                        }
                        painter.text(
                            close_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            widgets::Icon::Close.glyph(),
                            widgets::icon_font(12.0),
                            if close.hovered() {
                                palette.text
                            } else {
                                palette.muted
                            },
                        );
                        if close.on_hover_text("Dismiss").clicked() {
                            dismiss = true;
                        }
                    });
            });

        if dismiss {
            self.toast = None;
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }
}

#[cfg(debug_assertions)]
fn debug_theme(mut theme: Theme) -> Theme {
    if let Ok(value) = std::env::var("MSI_MODE_MANAGER_THEME") {
        match value.to_ascii_lowercase().as_str() {
            "light" => theme.dark = false,
            "dark" => theme.dark = true,
            _ => {}
        }
    }
    theme
}

#[cfg(not(debug_assertions))]
fn debug_theme(theme: Theme) -> Theme {
    theme
}

impl eframe::App for MsiApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_scan(&ctx);
        self.handle_shortcuts(&ctx);

        // Closing the window must not silently discard staged edits. Keep the
        // close request pending while the confirmation modal is open.
        if ctx.input(|input| input.viewport().close_requested()) && !self.allow_close {
            let dirty = self.dirty_count();
            if dirty > 0 {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.dialog = Dialog::ConfirmExit;
            }
        }

        // A previously focused background control must not keep receiving
        // typing while a modal is open.
        let dialog_open = !matches!(self.dialog, Dialog::None);
        if dialog_open && !self.dialog_was_open {
            ctx.memory_mut(|memory| memory.stop_text_input());
        }
        self.dialog_was_open = dialog_open;

        theme::apply_window_effects(&ctx, self.theme.dark);

        let palette = self.palette();
        self.render_top(ui, palette);
        self.render_bottom(ui, palette);
        self.render_details(ui, palette);
        self.render_central(ui, palette);
        dialogs::render(self, &ctx, palette);
        self.render_toast(&ctx, palette);
    }
}

fn logo(ui: &mut Ui, palette: Palette, logo: Option<&egui::TextureHandle>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), egui::Sense::hover());
    if let Some(texture) = logo {
        ui.painter().image(
            texture.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        ui.painter().rect_filled(rect, 8.0, palette.surface_alt);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "M",
            egui::FontId::proportional(17.0),
            palette.accent,
        );
    }
    ui.add_space(10.0);
}
