use eframe::egui::{self, Align, Frame, Layout, Margin, RichText, Stroke, Ui, Vec2};
use msi_core::{DeviceChange, MsiAdvice, Risk, props};

use crate::app::{DetailsTab, Dialog, MsiApp, ToastKind};
use crate::theme::Palette;
use crate::widgets;

pub fn render(app: &mut MsiApp, ui: &mut Ui, palette: Palette) {
    let Some(device) = app.selected_device().cloned() else {
        ui.centered_and_justified(|ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new("Select a device")
                        .size(16.0)
                        .color(palette.text),
                );
                ui.label(
                    RichText::new("Its PNP and PCI details will appear here.").color(palette.muted),
                );
            });
        });
        return;
    };

    let mut copies: Vec<String> = Vec::new();
    let mut open_regedit = false;
    let mut reset = false;
    let mut use_recommended = false;

    let content_width = ui.available_width();
    ui.allocate_ui_with_layout(
        Vec2::new(content_width, 20.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(&device.info.name)
                        .size(15.0)
                        .strong()
                        .color(palette.text),
                )
                .truncate(),
            )
            .on_hover_text(&device.info.name);
        },
    );

    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (label, fg, bg) = match device.risk() {
                Risk::Normal => ("NORMAL", palette.muted, palette.surface_alt),
                Risk::Caution => (
                    "CAUTION",
                    palette.warning,
                    palette.warning.gamma_multiply(0.14),
                ),
                Risk::High => (
                    "HIGH RISK",
                    palette.danger,
                    palette.danger.gamma_multiply(0.14),
                ),
            };
            widgets::pill(ui, label, fg, bg);
            if device.dirty() {
                widgets::pill(
                    ui,
                    "MODIFIED",
                    palette.accent,
                    palette.accent.gamma_multiply(0.16),
                );
            }
        });
    });
    ui.add_space(2.0);
    ui.allocate_ui_with_layout(
        Vec2::new(content_width, 14.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(&device.info.instance_id)
                        .monospace()
                        .size(10.0)
                        .color(palette.muted),
                )
                .truncate(),
            )
            .on_hover_text(&device.info.instance_id);
        },
    );

    ui.add_space(8.0);
    widgets::divider(ui, palette);
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        ui.selectable_value(&mut app.details_tab, DetailsTab::Overview, "Overview");
        ui.selectable_value(&mut app.details_tab, DetailsTab::Pnp, "PNP properties");
        ui.selectable_value(&mut app.details_tab, DetailsTab::Pci, "PCI properties");
    });
    ui.add_space(4.0);

    // The details pane gets a wider scrollbar gutter than the table so the
    // Copy column stays well clear of the scrollbar.
    ui.style_mut().spacing.scroll.floating_allocated_width = 18.0;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            match app.details_tab {
                DetailsTab::Overview => {
                    overview(
                        &device,
                        ui,
                        palette,
                        &mut copies,
                        app.admin,
                        &mut use_recommended,
                    );
                }
                DetailsTab::Pnp => {
                    widgets::section_title(ui, "Device PNP properties", palette);
                    if device.info.pnp_properties.is_empty() {
                        ui.label(
                            RichText::new("No PNP properties reported for this device.")
                                .size(11.5)
                                .color(palette.muted),
                        );
                    } else {
                        for (label, value) in &device.info.pnp_properties {
                            widgets::key_value(ui, label, value, palette, Some(&mut copies));
                        }
                    }
                }
                DetailsTab::Pci => {
                    widgets::section_title(ui, "Device PCI properties", palette);
                    if device.info.pci_properties.is_empty() {
                        ui.label(
                            RichText::new("No PCI properties reported for this device.")
                                .size(11.5)
                                .color(palette.muted),
                        );
                    } else {
                        for (label, value) in &device.info.pci_properties {
                            widgets::key_value(ui, label, value, palette, Some(&mut copies));
                        }
                    }
                }
            }

            ui.add_space(14.0);
            widgets::divider(ui, palette);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if widgets::secondary_button(ui, "Copy registry path", palette).clicked() {
                    copies.push(device.info.registry_path.clone());
                }
                if widgets::ghost_button(ui, "Open Regedit", palette).clicked() {
                    open_regedit = true;
                }
            });
            ui.add_space(4.0);
            let reset_button = egui::Button::new(
                RichText::new("Reset overrides to Windows default")
                    .size(11.5)
                    .color(palette.danger),
            )
            .frame(false);
            if ui
                .add_enabled(app.admin, reset_button)
                .on_hover_text(
                    "Removes MSISupported, MessageNumberLimit, and DevicePriority for this device.",
                )
                .clicked()
            {
                reset = true;
            }
            if !app.admin {
                ui.label(
                    RichText::new("Restart as administrator to reset overrides.")
                        .size(10.5)
                        .color(palette.muted),
                );
            }
        });

    for value in copies {
        app.copy(ui.ctx(), value);
    }
    if open_regedit {
        match msi_core::platform::open_regedit() {
            Ok(()) => app.set_toast("Opened Registry Editor", ToastKind::Info),
            Err(error) => app.set_toast(error.to_string(), ToastKind::Error),
        }
    }
    if reset {
        app.dialog = Dialog::Reset(device.info.instance_id);
    }
    if use_recommended {
        app.apply_recommended_values();
    }
}

fn overview(
    device: &msi_core::Device,
    ui: &mut Ui,
    palette: Palette,
    copies: &mut Vec<String>,
    admin: bool,
    use_recommended: &mut bool,
) {
    let msi_label = if device.current.msi {
        "Enabled"
    } else {
        "Line-based / disabled"
    };
    let (msi_fg, msi_bg) = if device.current.msi {
        (palette.success, palette.success.gamma_multiply(0.12))
    } else {
        (palette.muted, palette.surface_alt)
    };

    Frame::new()
        .fill(msi_bg)
        .corner_radius(6)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("MSI MODE")
                        .size(10.0)
                        .strong()
                        .color(palette.muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(msi_label).strong().color(msi_fg));
                });
            });
        });

    let recommendation = device.recommendation();
    let uses_recommendation = recommendation.matches(&device.current);
    let msi_color = match recommendation.msi {
        MsiAdvice::Enable => palette.success,
        MsiAdvice::KeepCurrent | MsiAdvice::Unavailable => palette.muted,
    };

    ui.add_space(8.0);
    Frame::new()
        .fill(palette.accent.gamma_multiply(0.06))
        .stroke(Stroke::new(1.0, palette.accent.gamma_multiply(0.24)))
        .corner_radius(6)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("GUIDANCE")
                        .size(10.0)
                        .strong()
                        .color(palette.accent),
                );
                widgets::pill(
                    ui,
                    recommendation.kind.label(),
                    palette.info,
                    palette.info.gamma_multiply(0.12),
                );
                if uses_recommendation {
                    widgets::pill(
                        ui,
                        "MATCHES",
                        palette.success,
                        palette.success.gamma_multiply(0.14),
                    );
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!("MSI: {}", recommendation.msi_text()))
                    .size(12.0)
                    .strong()
                    .color(msi_color),
            );
            ui.label(
                RichText::new(format!("Priority: {}", recommendation.priority_text()))
                    .size(11.5)
                    .color(palette.text),
            );
            ui.label(
                RichText::new(format!("Message limit: {}", recommendation.limit_text()))
                    .size(11.5)
                    .color(palette.text),
            );
            ui.add_space(3.0);
            ui.add(
                egui::Label::new(
                    RichText::new(&recommendation.reason)
                        .size(11.0)
                        .color(palette.muted),
                )
                .wrap(),
            );
            ui.add_space(6.0);

            if widgets::accent_outline_button(
                ui,
                widgets::Icon::Check,
                "Use recommended values",
                palette,
                admin && !uses_recommendation,
            )
            .on_hover_text(
                "Stages these settings for the selected device. You still need to review and apply the change.",
            )
            .clicked()
            {
                *use_recommended = true;
            }
            if !admin {
                ui.label(
                    RichText::new("Restart as administrator to stage recommended values.")
                        .size(10.5)
                        .color(palette.muted),
                );
            } else if uses_recommendation {
                ui.label(
                    RichText::new("Current settings match this guidance.")
                        .size(10.5)
                        .color(palette.success),
                );
            }
        });

    ui.add_space(8.0);
    widgets::section_title(ui, "Interrupt configuration", palette);
    widgets::key_value(ui, "IRQ", &device.info.irq_text, palette, Some(copies));
    widgets::key_value(
        ui,
        "Message limit",
        &device
            .current
            .limit
            .map(|value| value.to_string())
            .unwrap_or_else(|| "Driver default".into()),
        palette,
        None,
    );
    widgets::key_value(
        ui,
        "Interrupt priority",
        props::priority_name(device.current.priority),
        palette,
        None,
    );
    widgets::key_value(
        ui,
        "Supported modes",
        &props::format_interrupt_modes(device.info.supported_modes),
        palette,
        None,
    );
    widgets::key_value(
        ui,
        "Max MSI limit",
        &device
            .info
            .max_limit
            .map(|value| value.to_string())
            .unwrap_or_else(|| "Unknown".into()),
        palette,
        None,
    );

    widgets::section_title(ui, "Identity", palette);
    widgets::key_value(
        ui,
        "Instance ID",
        &device.info.instance_id,
        palette,
        Some(copies),
    );
    widgets::key_value(
        ui,
        "Registry path",
        &device.info.registry_path,
        palette,
        Some(copies),
    );
    if let Some(class) = &device.info.device_class {
        widgets::key_value(ui, "Device class", class, palette, None);
    }

    if device.dirty() {
        ui.add_space(10.0);
        Frame::new()
            .fill(palette.accent.gamma_multiply(0.10))
            .stroke(Stroke::new(1.0, palette.accent.gamma_multiply(0.30)))
            .corner_radius(6)
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Pending changes")
                        .strong()
                        .color(palette.accent),
                );
                let change = DeviceChange {
                    instance_id: device.info.instance_id.clone(),
                    name: device.info.name.clone(),
                    registry_path: device.info.registry_path.clone(),
                    before: device.snapshot.clone(),
                    after: device.current,
                    risk: device.risk(),
                };
                for line in change.summary() {
                    ui.label(
                        RichText::new(format!("• {line}"))
                            .size(11.5)
                            .color(palette.text),
                    );
                }
            });
    }

    if device.risk() == Risk::High {
        ui.add_space(10.0);
        Frame::new()
            .fill(palette.danger.gamma_multiply(0.10))
            .stroke(Stroke::new(1.0, palette.danger.gamma_multiply(0.30)))
            .corner_radius(6)
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("High-risk device")
                        .strong()
                        .color(palette.danger),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            "Changing interrupt settings on storage or display devices can cause instability or prevent Windows from booting. The backup is created automatically.",
                        )
                        .size(11.5)
                        .color(palette.text),
                    )
                    .wrap(),
                );
            });
    }

    ui.add_space(10.0);
    ui.label(
        RichText::new("Double-click a device name to copy its registry path.")
            .size(10.5)
            .color(palette.muted),
    );
}
