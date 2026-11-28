use std::path::{Path, PathBuf};

use eframe::egui::{self, Align, Frame, Layout, Margin, RichText, Sense, Stroke, Vec2};
use msi_core::{Risk, build_change_plan, load_backup};

use crate::app::{Dialog, MsiApp};
use crate::theme::Palette;
use crate::widgets;

pub fn render(app: &mut MsiApp, ctx: &egui::Context, palette: Palette) {
    match app.dialog.clone() {
        Dialog::None => {}
        Dialog::Apply => apply_dialog(app, ctx, palette),
        Dialog::Backups => backups_dialog(app, ctx, palette),
        Dialog::About => about_dialog(app, ctx, palette),
        Dialog::Reset(instance_id) => reset_dialog(app, ctx, palette, &instance_id),
        Dialog::Restore(path) => restore_dialog(app, ctx, palette, &path),
        Dialog::DeleteBackup(path) => delete_backup_dialog(app, ctx, palette, &path),
        Dialog::DiscardRefresh => discard_dialog(app, ctx, palette),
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
            RichText::new("Apply or reset a change to create one automatically.")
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

    egui::Modal::new(egui::Id::unique("apply-changes")).show(ctx, |ui| {
        ui.set_min_width(560.0);
        ui.label(
            RichText::new("Apply interrupt changes?")
                .size(18.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "{} device{} will be written to the Windows registry.",
                changes.len(),
                if changes.len() == 1 { "" } else { "s" }
            ))
            .color(palette.muted),
        );
        ui.add_space(10.0);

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
                    "A high-risk storage or display device is included. Create a restore point before rebooting.",
                )
                .size(11.5)
                .color(palette.danger),
            );
        }

        dialog_actions(ui, |ui| {
            if widgets::primary_button(ui, "Apply changes", palette, app.admin).clicked() {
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
    let mut restore: Option<PathBuf> = None;
    let mut delete: Option<PathBuf> = None;

    egui::Modal::new(egui::Id::unique("backups")).show(ctx, |ui| {
        ui.set_min_width(560.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Backups")
                        .size(18.0)
                        .strong()
                        .color(palette.text),
                );
                ui.label(
                    RichText::new("Timestamped backups live next to the executable.")
                        .color(palette.muted),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, widgets::Icon::Refresh, palette, true)
                    .on_hover_text("Reload the backup list")
                    .clicked()
                {
                    refresh = true;
                }
            });
        });
        ui.add_space(10.0);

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
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if widgets::primary_button(
                                                        ui, "Restore", palette, app.admin,
                                                    )
                                                    .clicked()
                                                    {
                                                        restore = Some(backup.directory.clone());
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
                                                        delete = Some(backup.directory.clone());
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
            if widgets::ghost_button(ui, "Open backups folder", palette).clicked() {
                open_folder = true;
            }
        });
    });

    if refresh {
        app.backups = msi_core::list_backups(&msi_core::platform::app_dir());
        app.dialog = Dialog::Backups;
    } else if let Some(path) = delete {
        app.dialog = Dialog::DeleteBackup(path);
    } else if let Some(path) = restore {
        app.dialog = Dialog::Restore(path);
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
        ui.label(
            RichText::new("Reset overrides?")
                .size(18.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "Remove MSISupported, MessageNumberLimit, and DevicePriority for \"{}\".",
                device.info.name
            ))
            .color(palette.text),
        );
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "Windows will use the driver's default interrupt configuration after a reboot. A backup is created first.",
            )
            .color(palette.muted),
        );
        dialog_actions(ui, |ui| {
            let reset = egui::Button::new(
                RichText::new("Reset device")
                    .color(palette.danger)
                    .strong(),
            )
            .fill(palette.danger.gamma_multiply(0.12))
            .stroke(Stroke::new(1.0, palette.danger.gamma_multiply(0.4)))
            .corner_radius(6)
            .min_size(egui::Vec2::new(100.0, 30.0));
            if ui.add(reset).clicked() {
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

fn restore_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette, path: &Path) {
    let bundle = match load_backup(path) {
        Ok(bundle) => bundle,
        Err(error) => {
            app.dialog = Dialog::Error(format!("Could not read that backup:\n\n{error}"));
            return;
        }
    };
    let mut confirm = false;
    let mut cancel = false;

    egui::Modal::new(egui::Id::unique("restore-backup")).show(ctx, |ui| {
        ui.set_min_width(520.0);
        ui.label(
            RichText::new("Restore backup?")
                .size(18.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "{} · {} device{} · app {}",
                msi_core::platform::format_local_datetime(&bundle.created_at),
                bundle.changes.len(),
                if bundle.changes.len() == 1 { "" } else { "s" },
                bundle.app_version
            ))
            .color(palette.muted),
        );
        ui.add_space(8.0);
        if bundle.changes.is_empty() {
            ui.label(
                RichText::new("This backup contains no device changes.")
                    .size(12.0)
                    .color(palette.muted),
            );
        } else {
            egui::ScrollArea::vertical()
                .max_height(180.0)
                .show(ui, |ui| {
                    for device in &bundle.changes {
                        ui.label(
                            RichText::new(format!("• {}", device.name))
                                .size(12.0)
                                .color(palette.text),
                        );
                    }
                });
        }
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "The previous registry values will be written back. Reboot to activate the restored interrupt configuration.",
            )
            .size(11.5)
            .color(palette.muted),
        );
        dialog_actions(ui, |ui| {
            if widgets::primary_button(ui, "Restore", palette, app.admin).clicked() {
                confirm = true;
            }
            if widgets::secondary_button(ui, "Cancel", palette).clicked() {
                cancel = true;
            }
        });
    });

    if confirm {
        app.restore_backup(path, ctx);
    } else if cancel {
        app.dialog = Dialog::None;
    }
}

fn delete_backup_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette, path: &Path) {
    let bundle = match load_backup(path) {
        Ok(bundle) => bundle,
        Err(error) => {
            app.dialog = Dialog::Error(format!("Could not read that backup:\n\n{error}"));
            return;
        }
    };
    let mut confirm = false;
    let mut cancel = false;

    egui::Modal::new(egui::Id::unique("delete-backup")).show(ctx, |ui| {
        ui.set_min_width(500.0);
        ui.label(
            RichText::new("Delete this backup?")
                .size(18.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "{} · {} device{} · app {}",
                msi_core::platform::format_local_datetime(&bundle.created_at),
                bundle.changes.len(),
                if bundle.changes.len() == 1 { "" } else { "s" },
                bundle.app_version
            ))
            .color(palette.muted),
        );
        ui.add_space(10.0);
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
        app.delete_backup(path, ctx);
    } else if cancel {
        app.backups = msi_core::list_backups(&msi_core::platform::app_dir());
        app.dialog = Dialog::Backups;
    }
}

fn discard_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette) {
    let mut discard = false;
    let mut cancel = false;
    egui::Modal::new(egui::Id::unique("discard-refresh")).show(ctx, |ui| {
        ui.set_min_width(440.0);
        ui.label(
            RichText::new("Discard unsaved changes?")
                .size(18.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "Refreshing will re-read the registry and discard the edits you have not applied.",
            )
            .color(palette.muted),
        );
        dialog_actions(ui, |ui| {
            if widgets::primary_button(ui, "Discard and refresh", palette, true).clicked() {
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

fn about_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette) {
    let mut close = false;
    let mut copy_diagnostics = false;

    egui::Modal::new(egui::Id::unique("about")).show(ctx, |ui| {
        ui.set_min_width(520.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("MSI Mode Manager")
                    .size(20.0)
                    .strong()
                    .color(palette.text),
            );
            widgets::pill(
                ui,
                &format!("v{}", env!("CARGO_PKG_VERSION")),
                palette.accent,
                palette.accent.gamma_multiply(0.14),
            );
        });
        ui.label(
            RichText::new("Portable, open-source Message Signaled Interrupts manager for Windows 11.")
                .color(palette.muted),
        );
        ui.add_space(10.0);
        widgets::divider(ui, palette);
        ui.add_space(10.0);

        Frame::new()
            .fill(palette.surface_alt)
            .corner_radius(6)
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(
                        "No installer. No services. No telemetry. No network access. No AppData footprint.",
                    )
                    .size(11.5)
                    .color(palette.success),
                );
                ui.label(
                    RichText::new(
                        "Only the MSI registry values you apply are changed. Backups and undo files stay next to the executable.",
                    )
                    .size(11.5)
                    .color(palette.text),
                );
            });

        ui.add_space(10.0);
        ui.label(
            RichText::new(
                "MIT licensed. Inspired by the original MSI Utility v3; not affiliated with Micro-Star International, Microsoft, AMD, NVIDIA, or the original author.",
            )
            .size(11.0)
            .color(palette.muted),
        );
        ui.add_space(6.0);
        ui.hyperlink_to(
            "github.com/1stcorazon/msi-mode-manager",
            "https://github.com/1stcorazon/msi-mode-manager",
        );
        dialog_actions(ui, |ui| {
            if widgets::secondary_button(ui, "Close", palette).clicked() {
                close = true;
            }
            if widgets::ghost_button(ui, "Copy diagnostics", palette).clicked() {
                copy_diagnostics = true;
            }
        });
    });

    if copy_diagnostics {
        app.copy_diagnostics(ctx);
    } else if close {
        app.dialog = Dialog::None;
    }
}

fn error_dialog(app: &mut MsiApp, ctx: &egui::Context, palette: Palette, message: &str) {
    let mut close = false;
    egui::Modal::new(egui::Id::unique("error")).show(ctx, |ui| {
        ui.set_min_width(480.0);
        ui.label(
            RichText::new("Something went wrong")
                .size(18.0)
                .strong()
                .color(palette.danger),
        );
        ui.add_space(6.0);
        ui.label(RichText::new(message).color(palette.text));
        dialog_actions(ui, |ui| {
            if widgets::primary_button(ui, "Close", palette, true).clicked() {
                close = true;
            }
            if widgets::ghost_button(ui, "Copy details", palette).clicked() {
                app.copy(ctx, message.to_owned());
            }
        });
    });
    if close {
        app.dialog = Dialog::None;
    }
}
