use std::sync::Arc;

use eframe::egui::{self, Align, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use msi_core::{Risk, build_change_plan, load_backup};

use crate::app::{BackupSelection, Dialog, MsiApp, ToastKind};
use crate::theme::Palette;
use crate::widgets;

pub fn render(app: &mut MsiApp, ctx: &egui::Context, palette: Palette) {
    match app.dialog.clone() {
        Dialog::None => {}
        Dialog::Apply => apply_dialog(app, ctx, palette),
        Dialog::Backups => backups_dialog(app, ctx, palette),
        Dialog::About => about_dialog(app, ctx, palette),
        Dialog::Reset(instance_id) => reset_dialog(app, ctx, palette, &instance_id),
        Dialog::Restore(selection) => restore_dialog(app, ctx, palette, &selection),
        Dialog::DeleteBackup(selection) => delete_backup_dialog(app, ctx, palette, &selection),
        Dialog::DeleteUnreadableBackup(directory) => {
            delete_unreadable_backup_dialog(app, ctx, palette, &directory)
        }
        Dialog::DiscardRefresh => discard_dialog(app, ctx, palette),
        Dialog::ConfirmExit => confirm_exit_dialog(app, ctx, palette),
        Dialog::Error(message) => error_dialog(app, ctx, palette, &message),
    }
}

/// Keep dialog actions on a content-sized row instead of letting the layout
/// stretch them to the bottom of an otherwise short modal.
fn dialog_actions(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), add_contents);
    });
}

fn dialog_header(
    ui: &mut egui::Ui,
    palette: Palette,
    icon: widgets::Icon,
    accent: egui::Color32,
    title: &str,
    subtitle: Option<&str>,
) {
    ui.horizontal(|ui| {
        let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
        ui.painter()
            .circle_filled(icon_rect.center(), 21.0, accent.gamma_multiply(0.12));
        widgets::paint_icon(ui.painter(), icon_rect.center(), 19.0, accent, icon);
        ui.add_space(5.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(19.0).strong().color(palette.text));
            if let Some(subtitle) = subtitle {
                ui.label(RichText::new(subtitle).size(12.0).color(palette.muted));
            }
        });
    });
    ui.add_space(12.0);
    widgets::divider(ui, palette);
    ui.add_space(8.0);
}

fn backups_empty_state(ui: &mut egui::Ui, palette: Palette) {
    ui.add_space(32.0);
    ui.vertical_centered(|ui| {
        let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
        ui.painter().circle_filled(
            icon_rect.center(),
            21.0,
            palette.accent.gamma_multiply(0.12),
        );
        widgets::paint_icon(
            ui.painter(),
            icon_rect.center(),
            19.0,
            palette.accent,
            widgets::Icon::Folder,
        );
        ui.add_space(9.0);
        ui.label(
            RichText::new("No backups yet")
                .size(14.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(2.0);
        ui.label(
            RichText::new("Apply, reset, or restore a change to create one automatically.")
                .size(12.0)
                .color(palette.muted),
        );
    });
}

fn apply_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette) {
    let changes = build_change_plan(&app.devices);
    if changes.is_empty() {
        app.dialog = Dialog::None;
        return;
    }
    let mut confirm = false;
    let mut cancel = false;
    let subtitle = format!(
        "{} device{} will be written to the Windows registry.",
        changes.len(),
        if changes.len() == 1 { "" } else { "s" }
    );

    egui::Modal::new(egui::Id::unique("apply-changes")).show(ctx, |ui| {
        ui.set_min_width(560.0);
        ui.set_max_width(560.0);
        dialog_header(
            ui,
            palette,
            widgets::Icon::Check,
            palette.accent,
            "Apply interrupt changes?",
            Some(&subtitle),
        );

        egui::ScrollArea::vertical()
            .max_height(280.0)
            .show(ui, |ui| {
                for change in &changes {
                    Frame::new()
                        .fill(palette.surface_alt)
                        .stroke(Stroke::new(1.0, palette.border))
                        .corner_radius(6)
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(&change.name)
                                        .strong()
                                        .color(palette.text),
                                );
                                if change.risk != Risk::Normal {
                                    widgets::pill(
                                        ui,
                                        change.risk.label(),
                                        widgets::risk_color(change.risk, palette),
                                        widgets::risk_color(change.risk, palette)
                                            .gamma_multiply(0.14),
                                    );
                                }
                            });
                            for line in change.summary() {
                                ui.label(
                                    RichText::new(format!("• {line}"))
                                        .size(11.5)
                                        .color(palette.muted),
                                );
                            }
                        });
                    ui.add_space(4.0);
                }
            });

        ui.add_space(8.0);
        Frame::new()
            .fill(palette.accent.gamma_multiply(0.08))
            .corner_radius(6)
            .inner_margin(Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(
                        "A timestamped backup and undo.reg file will be saved in the app's backups folder first.",
                    )
                    .size(11.5)
                    .color(palette.text),
                );
            });

        if changes.iter().any(|change| change.risk == Risk::High) {
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "A high-risk storage, display, or boot-critical system device is included. Create a restore point before rebooting.",
                )
                .size(11.5)
                .color(palette.danger),
            );
        }

        dialog_actions(ui, |ui| {
            if widgets::primary_icon_button(
                ui,
                widgets::Icon::Check,
                "Apply changes",
                palette,
                app.admin,
            )
            .clicked()
            {
                confirm = true;
            }
            if widgets::secondary_button(ui, "Cancel", palette).clicked() {
                cancel = true;
            }
        });
    });

    if confirm {
        app.apply_changes(ctx);
    } else if cancel {
        app.dialog = Dialog::None;
    }
}

fn backups_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette) {
    let mut close = false;
    let mut open_folder = false;
    let mut refresh = false;
    let mut load_error: Option<String> = None;
    let mut restore: Option<BackupSelection> = None;
    let mut delete: Option<BackupSelection> = None;
    let mut delete_unreadable: Option<std::path::PathBuf> = None;

    egui::Modal::new(egui::Id::unique("backups")).show(ctx, |ui| {
        ui.set_min_width(560.0);
        ui.set_max_width(560.0);
        dialog_header(
            ui,
            palette,
            widgets::Icon::Folder,
            palette.accent,
            "Backups",
            Some("Timestamped backups stored next to the executable."),
        );

        Frame::new()
            .fill(palette.bg)
            .stroke(Stroke::new(1.0, palette.border))
            .corner_radius(8)
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                ui.set_min_height(160.0);
                if app.backups.is_empty() {
                    backups_empty_state(ui, palette);
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(300.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for backup in &app.backups {
                                Frame::new()
                                    .fill(palette.surface_alt)
                                    .stroke(Stroke::new(1.0, palette.border))
                                    .corner_radius(6)
                                    .inner_margin(Margin::symmetric(10, 8))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    RichText::new(&backup.created_at_display)
                                                        .strong()
                                                        .color(palette.text),
                                                );
                                                if let Some(error) = &backup.error {
                                                    ui.label(
                                                        RichText::new("Unreadable backup")
                                                            .size(11.0)
                                                            .color(palette.warning),
                                                    )
                                                    .on_hover_text(error);
                                                } else {
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{} device{} · MSI Mode Manager {}",
                                                            backup.device_count,
                                                            if backup.device_count == 1 {
                                                                ""
                                                            } else {
                                                                "s"
                                                            },
                                                            backup.app_version
                                                        ))
                                                        .size(11.0)
                                                        .color(palette.muted),
                                                    );
                                                }
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if widgets::primary_icon_button(
                                                        ui,
                                                        widgets::Icon::Undo,
                                                        "Restore",
                                                        palette,
                                                        app.admin && backup.error.is_none(),
                                                    )
                                                    .clicked()
                                                    {
                                                        match load_backup(&backup.directory) {
                                                            Ok(bundle) => {
                                                                restore = Some(BackupSelection {
                                                                    directory: backup.directory.clone(),
                                                                    bundle: Arc::new(bundle),
                                                                });
                                                            }
                                                            Err(error) => {
                                                                load_error = Some(format!(
                                                                    "Could not read that backup:\n\n{error}"
                                                                ));
                                                            }
                                                        }
                                                    }
                                                    if widgets::danger_icon_button(
                                                        ui,
                                                        widgets::Icon::Delete,
                                                        "Delete",
                                                        palette,
                                                    )
                                                    .on_hover_text(
                                                        "Delete this backup and its undo.reg file",
                                                    )
                                                    .clicked()
                                                    {
                                                        if backup.error.is_some() {
                                                            delete_unreadable =
                                                                Some(backup.directory.clone());
                                                        } else {
                                                            match load_backup(&backup.directory) {
                                                                Ok(bundle) => {
                                                                    delete = Some(BackupSelection {
                                                                        directory: backup
                                                                            .directory
                                                                            .clone(),
                                                                        bundle: Arc::new(bundle),
                                                                    });
                                                                }
                                                                Err(error) => {
                                                                    load_error = Some(format!(
                                                                        "Could not read that backup:\n\n{error}"
                                                                    ));
                                                                }
                                                            }
                                                        }
                                                    }
                                                },
                                            );
                                        });
                                    });
                                ui.add_space(4.0);
                            }
                        });
                }
            });

        if !app.admin && !app.backups.is_empty() {
            ui.add_space(8.0);
            ui.label(
                RichText::new("Restore requires administrator rights.")
                    .size(11.0)
                    .color(palette.warning),
            );
        }

        dialog_actions(ui, |ui| {
            if widgets::secondary_button(ui, "Close", palette).clicked() {
                close = true;
            }
            if widgets::secondary_icon_button(ui, widgets::Icon::Folder, "Open folder", palette)
                .on_hover_text("Open the backups folder in Explorer")
                .clicked()
            {
                open_folder = true;
            }
            if widgets::secondary_icon_button(ui, widgets::Icon::Refresh, "Refresh", palette)
                .on_hover_text("Reload the backup list")
                .clicked()
            {
                refresh = true;
            }
        });
    });

    if let Some(error) = load_error {
        app.dialog = Dialog::Error(error);
    } else if refresh {
        app.reload_backups();
        app.dialog = Dialog::Backups;
    } else if let Some(selection) = delete {
        app.dialog = Dialog::DeleteBackup(selection);
    } else if let Some(directory) = delete_unreadable {
        app.dialog = Dialog::DeleteUnreadableBackup(directory);
    } else if let Some(selection) = restore {
        app.dialog = Dialog::Restore(selection);
    } else if open_folder {
        app.open_backups_folder();
    } else if close {
        app.dialog = Dialog::None;
    }
}

fn reset_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette, instance_id: &str) {
    let Some(device) = app
        .devices
        .iter()
        .find(|device| device.info.instance_id == instance_id)
        .cloned()
    else {
        app.dialog = Dialog::None;
        return;
    };
    let mut confirm = false;
    let mut cancel = false;

    egui::Modal::new(egui::Id::unique("reset-device")).show(ctx, |ui| {
        ui.set_min_width(500.0);
        ui.set_max_width(500.0);
        dialog_header(
            ui,
            palette,
            widgets::Icon::Warning,
            palette.warning,
            "Reset overrides?",
            Some(&device.info.name),
        );
        ui.label(
            RichText::new(
                "This removes MSISupported, MessageNumberLimit, and DevicePriority for this device.",
            )
            .color(palette.text),
        );
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "Windows will use the driver's default interrupt configuration after a reboot. A backup is created first.",
            )
            .color(palette.muted),
        );
        let other_dirty = app
            .devices
            .iter()
            .filter(|live| live.dirty() && live.info.instance_id != instance_id)
            .count();
        if other_dirty > 0 || app.loading {
            ui.add_space(8.0);
            ui.label(
                RichText::new(if app.loading {
                    "Wait for the device scan to finish before resetting."
                } else {
                    "Apply or discard unsaved changes on the other devices before resetting this one."
                })
                .size(11.5)
                .color(palette.warning),
            );
        }
        dialog_actions(ui, |ui| {
            if widgets::danger_icon_button(
                ui,
                widgets::Icon::Undo,
                "Reset device",
                palette,
            )
            .clicked()
                && other_dirty == 0
                && !app.loading
            {
                confirm = true;
            }
            if widgets::secondary_button(ui, "Cancel", palette).clicked() {
                cancel = true;
            }
        });
    });

    if confirm {
        app.reset_selected(instance_id, ctx);
    } else if cancel {
        app.dialog = Dialog::None;
    }
}

fn restore_dialog(
    app: &mut MsiApp,
    ctx: &egui::Context,
    palette: Palette,
    selection: &BackupSelection,
) {
    let bundle = &selection.bundle;
    let mut confirm = false;
    let mut cancel = false;
    let subtitle = format!(
        "{} · {} device{} · app {}",
        msi_core::platform::format_local_datetime(&bundle.created_at),
        bundle.changes.len(),
        if bundle.changes.len() == 1 { "" } else { "s" },
        bundle.app_version
    );

    egui::Modal::new(egui::Id::unique("restore-backup")).show(ctx, |ui| {
        ui.set_min_width(520.0);
        ui.set_max_width(520.0);
        dialog_header(
            ui,
            palette,
            widgets::Icon::Undo,
            palette.accent,
            "Restore backup?",
            Some(&subtitle),
        );
        if bundle.changes.is_empty() {
            ui.label(
                RichText::new("This backup contains no device changes.")
                    .size(12.0)
                    .color(palette.muted),
            );
        } else {
            egui::ScrollArea::vertical()
                .max_height(210.0)
                .show(ui, |ui| {
                    for device in &bundle.changes {
                        let live = app
                            .devices
                            .iter()
                            .find(|live| live.info.instance_id == device.instance_id);
                        let name = live
                            .map(|live| live.info.name.as_str())
                            .unwrap_or(&device.name);
                        ui.horizontal(|ui| {
                            let risk_color = widgets::risk_color(device.risk, palette);
                            widgets::pill(
                                ui,
                                device.risk.label(),
                                risk_color,
                                risk_color.gamma_multiply(0.14),
                            );
                            ui.label(RichText::new(name).size(12.0).color(palette.text));
                            if live.is_none() {
                                ui.label(
                                    RichText::new("(not present)")
                                        .size(11.0)
                                        .color(palette.warning),
                                );
                            }
                        });
                    }
                });
        }
        if app.loading {
            ui.add_space(8.0);
            ui.label(
                RichText::new("Wait for the device scan to finish before restoring.")
                    .size(11.5)
                    .color(palette.warning),
            );
        } else if app.dirty_count() > 0 {
            ui.add_space(8.0);
            ui.label(
                RichText::new("Apply or discard your unsaved changes before restoring.")
                    .size(11.5)
                    .color(palette.warning),
            );
        }
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "A backup of the current state is created first, then the previous registry values are written back. Reboot to activate the restored interrupt configuration.",
            )
            .size(11.5)
            .color(palette.muted),
        );
        dialog_actions(ui, |ui| {
            if widgets::primary_icon_button(
                ui,
                widgets::Icon::Undo,
                "Restore",
                palette,
                app.admin
                    && !bundle.changes.is_empty()
                    && app.dirty_count() == 0
                    && !app.loading,
            )
            .clicked()
            {
                confirm = true;
            }
            if widgets::secondary_button(ui, "Cancel", palette).clicked() {
                cancel = true;
            }
        });
    });

    if confirm {
        app.restore_backup(selection, ctx);
    } else if cancel {
        app.dialog = Dialog::None;
    }
}

fn delete_backup_dialog(
    app: &mut MsiApp,
    ctx: &egui::Context,
    palette: Palette,
    selection: &BackupSelection,
) {
    let bundle = &selection.bundle;
    let mut confirm = false;
    let mut cancel = false;
    let subtitle = format!(
        "{} · {} device{} · app {}",
        msi_core::platform::format_local_datetime(&bundle.created_at),
        bundle.changes.len(),
        if bundle.changes.len() == 1 { "" } else { "s" },
        bundle.app_version
    );

    egui::Modal::new(egui::Id::unique("delete-backup")).show(ctx, |ui| {
        ui.set_min_width(500.0);
        ui.set_max_width(500.0);
        dialog_header(
            ui,
            palette,
            widgets::Icon::Delete,
            palette.danger,
            "Delete backup?",
            Some(&subtitle),
        );
        Frame::new()
            .fill(palette.danger.gamma_multiply(0.08))
            .corner_radius(6)
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(
                        "This permanently deletes the backup folder and its undo.reg file. This cannot be undone.",
                    )
                    .size(12.0)
                    .color(palette.danger),
                );
            });
        ui.add_space(6.0);
        ui.label(
            RichText::new("Registry changes that were already applied are not changed.")
                .size(11.5)
                .color(palette.muted),
        );
        dialog_actions(ui, |ui| {
            if widgets::danger_icon_button(
                ui,
                widgets::Icon::Delete,
                "Delete backup",
                palette,
            )
            .clicked()
            {
                confirm = true;
            }
            if widgets::secondary_button(ui, "Cancel", palette).clicked() {
                cancel = true;
            }
        });
    });

    if confirm {
        app.delete_backup(&selection.directory, ctx);
    } else if cancel {
        app.reload_backups();
        app.dialog = Dialog::Backups;
    }
}

fn delete_unreadable_backup_dialog(
    app: &mut MsiApp,
    ctx: &egui::Context,
    palette: Palette,
    directory: &std::path::Path,
) {
    let mut confirm = false;
    let mut cancel = false;
    let folder = directory
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| directory.display().to_string());
    egui::Modal::new(egui::Id::unique("delete-unreadable-backup")).show(ctx, |ui| {
        ui.set_min_width(500.0);
        ui.set_max_width(500.0);
        dialog_header(
            ui,
            palette,
            widgets::Icon::Delete,
            palette.danger,
            "Delete unreadable backup?",
            Some(&folder),
        );
        ui.label(
            RichText::new(
                "This backup could not be read, so its contents cannot be restored. Deleting removes its folder and any undo file. This cannot be undone.",
            )
            .size(12.0)
            .color(palette.text),
        );
        dialog_actions(ui, |ui| {
            if widgets::danger_icon_button(
                ui,
                widgets::Icon::Delete,
                "Delete folder",
                palette,
            )
            .clicked()
            {
                confirm = true;
            }
            if widgets::secondary_button(ui, "Cancel", palette).clicked() {
                cancel = true;
            }
        });
    });

    if confirm {
        app.delete_unreadable_backup(directory, ctx);
    } else if cancel {
        app.reload_backups();
        app.dialog = Dialog::Backups;
    }
}

fn discard_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette) {
    let mut discard = false;
    let mut cancel = false;
    egui::Modal::new(egui::Id::unique("discard-refresh")).show(ctx, |ui| {
        ui.set_min_width(440.0);
        ui.set_max_width(440.0);
        dialog_header(
            ui,
            palette,
            widgets::Icon::Refresh,
            palette.warning,
            "Discard unsaved changes?",
            Some("The device list will be reloaded from Windows."),
        );
        ui.label(
            RichText::new(
                "Refreshing will re-read the registry and discard the edits you have not applied.",
            )
            .color(palette.muted),
        );
        dialog_actions(ui, |ui| {
            if widgets::danger_icon_button(
                ui,
                widgets::Icon::Refresh,
                "Discard and refresh",
                palette,
            )
            .clicked()
            {
                discard = true;
            }
            if widgets::secondary_button(ui, "Cancel", palette).clicked() {
                cancel = true;
            }
        });
    });
    if discard {
        app.dialog = Dialog::None;
        app.start_scan();
    } else if cancel {
        app.dialog = Dialog::None;
    }
}

fn confirm_exit_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette) {
    let mut discard = false;
    let mut cancel = false;
    let dirty = app.dirty_count();
    egui::Modal::new(egui::Id::unique("confirm-exit")).show(ctx, |ui| {
        ui.set_min_width(440.0);
        ui.set_max_width(440.0);
        dialog_header(
            ui,
            palette,
            widgets::Icon::Warning,
            palette.warning,
            "Discard unsaved changes?",
            Some("The app will close."),
        );
        ui.label(
            RichText::new(format!(
                "{dirty} device{} {} edits that have not been applied. Closing now discards them.",
                if dirty == 1 { "" } else { "s" },
                if dirty == 1 { "has" } else { "have" }
            ))
            .color(palette.muted),
        );
        dialog_actions(ui, |ui| {
            if widgets::danger_icon_button(ui, widgets::Icon::Close, "Discard and exit", palette)
                .clicked()
            {
                discard = true;
            }
            if widgets::secondary_button(ui, "Keep editing", palette).clicked() {
                cancel = true;
            }
        });
    });
    if discard {
        app.allow_close = true;
        app.dialog = Dialog::None;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    } else if cancel {
        app.dialog = Dialog::None;
    }
}

fn about_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette) {
    const REPOSITORY: &str = "https://github.com/1stcorazon/msi-mode-manager";
    let mut close = false;
    let mut copy_diagnostics = false;
    let mut open_repository = false;

    egui::Modal::new(egui::Id::unique("about")).show(ctx, |ui| {
        ui.set_min_width(560.0);
        ui.set_max_width(560.0);
        dialog_header(
            ui,
            palette,
            widgets::Icon::Info,
            palette.accent,
            "MSI Mode Manager",
            Some("Message Signaled Interrupts manager for Windows 10 and 11"),
        );
        ui.label(
            RichText::new(
                "A portable utility for inspecting PCI interrupt configuration and editing MSI mode, interrupt priority, and message limits.",
            )
            .color(palette.text),
        );
        ui.add_space(12.0);

        Frame::new()
            .fill(palette.surface_alt)
            .stroke(Stroke::new(1.0, palette.border))
            .corner_radius(8)
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                egui::Grid::new("about-metadata")
                    .num_columns(2)
                    .spacing([28.0, 7.0])
                    .min_col_width(84.0)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("Version")
                                .size(11.5)
                                .color(palette.muted),
                        );
                        ui.label(
                            RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                .size(12.0)
                                .color(palette.text),
                        );
                        ui.end_row();

                        ui.label(
                            RichText::new("License")
                                .size(11.5)
                                .color(palette.muted),
                        );
                        ui.label(RichText::new("MIT").size(12.0).color(palette.text));
                        ui.end_row();

                        ui.label(
                            RichText::new("Platform")
                                .size(11.5)
                                .color(palette.muted),
                        );
                        ui.label(
                            RichText::new("Windows 10 / 11 x64")
                                .size(12.0)
                                .color(palette.text),
                        );
                        ui.end_row();

                        ui.label(
                            RichText::new("Backups")
                                .size(11.5)
                                .color(palette.muted),
                        );
                        ui.label(
                            RichText::new("Next to the executable")
                                .size(12.0)
                                .color(palette.text),
                        );
                        ui.end_row();

                        ui.label(
                            RichText::new("Repository")
                                .size(11.5)
                                .color(palette.muted),
                        );
                        if ui
                            .hyperlink_to(
                                RichText::new("github.com/1stcorazon/msi-mode-manager")
                                    .size(12.0),
                                REPOSITORY,
                            )
                            .clicked()
                        {
                            open_repository = true;
                        }
                        ui.end_row();
                    });
            });

        ui.add_space(12.0);
        ui.label(
            RichText::new(
                "No telemetry, services, or AppData files. The app changes only the registry values you apply; backups stay next to the executable.",
            )
            .size(11.5)
            .color(palette.muted),
        );
        ui.add_space(10.0);
        widgets::divider(ui, palette);
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "Independent open-source project. Not affiliated with Micro-Star International, Microsoft, AMD, NVIDIA, or the original MSI Utility author.",
            )
            .size(10.5)
            .color(palette.muted),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new("© 2026 the MSI Mode Manager contributors.")
                .size(10.5)
                .color(palette.muted),
        );
        dialog_actions(ui, |ui| {
            if widgets::primary_button(ui, "Close", palette, true).clicked() {
                close = true;
            }
            if widgets::secondary_icon_button(
                ui,
                widgets::Icon::Copy,
                "Copy diagnostics",
                palette,
            )
            .clicked()
            {
                copy_diagnostics = true;
            }
            if widgets::secondary_icon_button(
                ui,
                widgets::Icon::Link,
                "GitHub",
                palette,
            )
            .on_hover_text(REPOSITORY)
            .clicked()
            {
                open_repository = true;
            }
        });
    });

    if copy_diagnostics {
        app.copy_diagnostics(ctx);
    }
    if open_repository && let Err(error) = msi_core::platform::open_url(REPOSITORY) {
        app.set_toast(error.to_string(), ToastKind::Error);
    }
    if close {
        app.dialog = Dialog::None;
    }
}

fn error_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette, message: &str) {
    let mut close = false;
    egui::Modal::new(egui::Id::unique("error")).show(ctx, |ui| {
        ui.set_min_width(480.0);
        ui.set_max_width(520.0);
        dialog_header(
            ui,
            palette,
            widgets::Icon::Warning,
            palette.danger,
            "Something went wrong",
            None,
        );
        egui::ScrollArea::vertical()
            .max_height(260.0)
            .show(ui, |ui| {
                ui.label(RichText::new(message).color(palette.text));
            });
        dialog_actions(ui, |ui| {
            if widgets::primary_button(ui, "Close", palette, true).clicked() {
                close = true;
            }
            if widgets::secondary_icon_button(ui, widgets::Icon::Copy, "Copy details", palette)
                .clicked()
            {
                app.copy(ctx, message.to_owned());
            }
        });
    });
    if close {
        app.dialog = Dialog::None;
    }
}
