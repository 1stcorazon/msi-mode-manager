use eframe::egui::{self, Align, CursorIcon, Layout, Margin, RichText, Sense, Stroke, Ui, Vec2};
use egui_extras::{Column, TableBuilder};
use msi_core::{Risk, props};

use crate::app::{MsiApp, SortColumn};
use crate::theme::Palette;
use crate::widgets;

pub fn render(app: &mut MsiApp, ui: &mut Ui, palette: Palette) {
    let visible = app.visible_indices();
    let mut new_sort: Option<SortColumn> = None;
    let mut new_selected: Option<String> = None;
    let mut copy_path: Option<String> = None;
    let sort_column = app.sort.column;
    let sort_ascending = app.sort.ascending;
    let selected_id = app.selected.clone();
    let admin = app.admin && !app.loading && app.error.is_none();

    ui.visuals_mut().selection.bg_fill = palette.accent.gamma_multiply(0.07);

    if visible.is_empty() {
        egui::Frame::new()
            .fill(palette.surface)
            .stroke(Stroke::new(1.0, palette.border))
            .corner_radius(8)
            .inner_margin(Margin::symmetric(18, 28))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("No devices match the current filters")
                            .size(16.0)
                            .color(palette.text),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Try clearing the search or selecting All.")
                            .color(palette.muted),
                    );
                });
            });
        return;
    }

    egui::Frame::new()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(8)
        .inner_margin(Margin::same(0))
        .show(ui, |ui| {
            let table = TableBuilder::new(ui)
                .striped(false)
                .sense(Sense::CLICK)
                .resizable(false)
                .cell_layout(Layout::left_to_right(Align::Center))
                .column(Column::exact(18.0))
                .column(Column::remainder().at_least(110.0))
                .column(Column::exact(72.0))
                .column(Column::exact(44.0))
                .column(Column::exact(110.0))
                .column(Column::exact(104.0))
                .column(Column::exact(64.0))
                .column(Column::exact(44.0))
                .min_scrolled_height(0.0);

            {
                let devices = &mut app.devices;
                let limit_buffers = &mut app.limit_buffers;
                let invalid_limits = &mut app.invalid_limits;

                table
                    .header(34.0, |mut header| {
                        header.col(|ui| {
                            ui.label("");
                        });
                        header.col(|ui| {
                            header_button(
                                ui,
                                "DEVICE",
                                SortColumn::Name,
                                sort_column,
                                sort_ascending,
                                &mut new_sort,
                                palette,
                            );
                        });
                        header.col(|ui| {
                            header_button(
                                ui,
                                "IRQ",
                                SortColumn::Irq,
                                sort_column,
                                sort_ascending,
                                &mut new_sort,
                                palette,
                            );
                        });
                        header.col(|ui| {
                            header_button(
                                ui,
                                "MSI",
                                SortColumn::Msi,
                                sort_column,
                                sort_ascending,
                                &mut new_sort,
                                palette,
                            );
                        });
                        header.col(|ui| {
                            header_button(
                                ui,
                                "MODES",
                                SortColumn::Modes,
                                sort_column,
                                sort_ascending,
                                &mut new_sort,
                                palette,
                            );
                        });
                        header.col(|ui| {
                            header_button(
                                ui,
                                "PRIORITY",
                                SortColumn::Priority,
                                sort_column,
                                sort_ascending,
                                &mut new_sort,
                                palette,
                            );
                        });
                        header.col(|ui| {
                            header_button(
                                ui,
                                "LIMIT",
                                SortColumn::Limit,
                                sort_column,
                                sort_ascending,
                                &mut new_sort,
                                palette,
                            );
                        });
                        header.col(|ui| {
                            header_button(
                                ui,
                                "MAX",
                                SortColumn::Max,
                                sort_column,
                                sort_ascending,
                                &mut new_sort,
                                palette,
                            );
                        });
                    })
                    .body(|mut body| {
                        for index in visible {
                            let device = &mut devices[index];
                            let selected = selected_id.as_deref() == Some(&device.info.instance_id);
                            let risk = device.risk();
                            let device_id = device.info.instance_id.clone();

                            body.row(34.0, |mut row| {
                                row.set_selected(selected);
                                row.col(|ui| {
                                    let (rect, dot_response) =
                                        ui.allocate_exact_size(Vec2::splat(18.0), Sense::CLICK);
                                    let dot_response =
                                        dot_response.on_hover_cursor(CursorIcon::PointingHand);
                                    if dot_response.clicked() {
                                        new_selected = Some(device_id.clone());
                                    }
                                    let color = if device.current.msi {
                                        palette.success
                                    } else if device.info.supported_modes & 0b110 != 0 {
                                        palette.muted
                                    } else {
                                        palette.border
                                    };
                                    ui.painter().circle_filled(
                                        rect.center() + Vec2::new(1.0, 0.0),
                                        4.0,
                                        color,
                                    );
                                });

                                row.col(|ui| {
                                    let name_color = if selected {
                                        palette.accent
                                    } else {
                                        palette.text
                                    };
                                    let response = ui
                                        .add(
                                            egui::Label::new(
                                                RichText::new(&device.info.name)
                                                    .color(name_color)
                                                    .size(13.0),
                                            )
                                            .truncate()
                                            .sense(Sense::CLICK),
                                        )
                                        .on_hover_text(&device.info.instance_id)
                                        .on_hover_cursor(CursorIcon::PointingHand);
                                    if response.clicked() {
                                        new_selected = Some(device_id.clone());
                                    }
                                    if response.double_clicked() {
                                        copy_path = Some(device.info.registry_path.clone());
                                    }
                                    if risk == Risk::High {
                                        let marker = widgets::risk_marker(ui, palette.danger)
                                            .on_hover_text(
                                                "Storage, display, or boot-critical system device. Changes can prevent Windows from booting.",
                                            );
                                        if marker.clicked() {
                                            new_selected = Some(device_id.clone());
                                        }
                                    }
                                });

                                row.col(|ui| {
                                    let color = if device.info.irq.iter().any(|irq| *irq < 0) {
                                        palette.success
                                    } else {
                                        palette.muted
                                    };
                                    let response = ui
                                        .add(
                                            egui::Label::new(
                                                RichText::new(props::format_irq_compact(
                                                    &device.info.irq,
                                                ))
                                                .monospace()
                                                .size(11.5)
                                                .color(color),
                                            )
                                            .sense(Sense::CLICK),
                                        )
                                        .on_hover_text(&device.info.irq_text)
                                        .on_hover_cursor(CursorIcon::PointingHand);
                                    if response.clicked() {
                                        new_selected = Some(device_id.clone());
                                    }
                                });

                                row.col(|ui| {
                                    let supports_msi = device.info.supported_modes & 0b110 != 0;
                                    let enabled = admin && supports_msi;
                                    let response = ui
                                        .add_enabled(
                                            enabled,
                                            egui::Checkbox::new(&mut device.current.msi, ""),
                                        )
                                        .on_hover_text(if supports_msi {
                                            "Toggle MSI (Message Signaled Interrupts) for this device"
                                        } else {
                                            "Windows does not report MSI or MSI-X support for this device"
                                        });
                                    response.widget_info(|| {
                                        egui::WidgetInfo::selected(
                                            egui::Role::CheckBox,
                                            enabled,
                                            device.current.msi,
                                            format!("MSI mode for {}", device.info.name),
                                        )
                                    });
                                    if response.clicked() {
                                        new_selected = Some(device_id.clone());
                                    }
                                });

                                row.col(|ui| {
                                    let modes = props::format_interrupt_modes(
                                        device.info.supported_modes,
                                    );
                                    let color = if device.info.supported_modes & 0b110 != 0 {
                                        palette.info
                                    } else {
                                        palette.muted
                                    };
                                    let response = ui
                                        .add(
                                            egui::Label::new(
                                                RichText::new(modes).size(11.5).color(color),
                                            )
                                            .sense(Sense::CLICK),
                                        )
                                        .on_hover_text(
                                            "Interrupt modes reported as supported by the hardware.",
                                        )
                                        .on_hover_cursor(CursorIcon::PointingHand);
                                    if response.clicked() {
                                        new_selected = Some(device_id.clone());
                                    }
                                });

                                row.col(|ui| {
                                    let id = ui.make_persistent_id((
                                        "priority",
                                        &device.info.instance_id,
                                    ));
                                    let mut priority = device.current.priority;
                                    let response = widgets::priority_picker(
                                        ui,
                                        id,
                                        &mut priority,
                                        palette,
                                        admin,
                                    );
                                    device.current.priority = priority;
                                    if response.clicked() {
                                        new_selected = Some(device_id.clone());
                                    }
                                });

                                row.col(|ui| {
                                    let id = &device.info.instance_id;
                                    let buffer = limit_buffers
                                        .entry(id.clone())
                                        .or_insert_with(|| {
                                            device
                                                .current
                                                .limit
                                                .map(|value| value.to_string())
                                                .unwrap_or_default()
                                        });
                                    let invalid = invalid_limits.contains(id);
                                    let mut edit = egui::TextEdit::singleline(buffer)
                                        .desired_width(58.0)
                                        .hint_text("auto")
                                        .margin(Vec2::new(6.0, 4.0))
                                        .text_color(if admin {
                                            palette.text
                                        } else {
                                            palette.disabled_text
                                        });
                                    if invalid {
                                        edit = edit.text_color(palette.danger);
                                    }
                                    let response = ui.add_enabled(admin, edit);
                                    if response.clicked() {
                                        new_selected = Some(device_id.clone());
                                    }
                                    if response.changed() {
                                        let text = buffer.trim().to_owned();
                                        if text.is_empty() {
                                            device.current.limit = None;
                                            invalid_limits.remove(id);
                                        } else {
                                            match text.parse::<u32>() {
                                                Ok(0) => {
                                                    device.current.limit = None;
                                                    buffer.clear();
                                                    invalid_limits.remove(id);
                                                }
                                                Ok(value)
                                                    if value <= 2048
                                                        && device
                                                            .info
                                                            .max_limit
                                                            .is_none_or(|max| {
                                                                max == 0 || value <= max
                                                            }) =>
                                                {
                                                    device.current.limit = Some(value);
                                                    invalid_limits.remove(id);
                                                }
                                                _ => {
                                                    invalid_limits.insert(id.clone());
                                                }
                                            }
                                        }
                                    }
                                    if invalid {
                                        response.on_hover_text(
                                            "Enter a whole number up to the hardware maximum (1-2048), or leave empty for the driver default.",
                                        );
                                    }
                                });

                                row.col(|ui| {
                                    let response = ui
                                        .add(
                                            egui::Label::new(
                                                RichText::new(
                                                    device
                                                        .info
                                                        .max_limit
                                                        .map(|value| value.to_string())
                                                        .unwrap_or_else(|| "—".into()),
                                                )
                                                .monospace()
                                                .size(11.5)
                                                .color(palette.muted),
                                            )
                                            .sense(Sense::CLICK),
                                        )
                                        .on_hover_cursor(CursorIcon::PointingHand);
                                    if response.clicked() {
                                        new_selected = Some(device_id.clone());
                                    }
                                });

                                if row.response().clicked() {
                                    new_selected = Some(device.info.instance_id.clone());
                                }
                            });
                        }
                    });
            }
        });

    if let Some(column) = new_sort {
        if app.sort.column == column {
            app.sort.ascending = !app.sort.ascending;
        } else {
            app.sort.column = column;
            app.sort.ascending = true;
        }
    }
    if let Some(selected) = new_selected {
        app.selected = Some(selected);
    }
    if let Some(path) = copy_path {
        app.copy(ui.ctx(), path);
    }
}

fn header_button(
    ui: &mut Ui,
    label: &str,
    column: SortColumn,
    current: SortColumn,
    ascending: bool,
    clicked: &mut Option<SortColumn>,
    palette: Palette,
) {
    let arrow = if current == column {
        if ascending { " ▲" } else { " ▼" }
    } else {
        ""
    };
    let response = ui.add(
        egui::Button::new(
            RichText::new(format!("{label}{arrow}"))
                .size(10.0)
                .strong()
                .color(palette.muted),
        )
        .frame(false),
    );
    if response.clicked() {
        *clicked = Some(column);
    }
    response.on_hover_cursor(CursorIcon::PointingHand);
}
