use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, Response, RichText, Stroke, Ui,
    Vec2,
};

use crate::theme::Palette;

pub fn primary_button(ui: &mut Ui, text: &str, palette: Palette, enabled: bool) -> Response {
    let button = egui::Button::new(RichText::new(text).color(palette.accent_text).strong())
        .fill(palette.accent)
        .stroke(Stroke::NONE)
        .corner_radius(6)
        .min_size(Vec2::new(88.0, 30.0));
    ui.add_enabled(enabled, button)
}

pub fn secondary_button(ui: &mut Ui, text: &str, palette: Palette) -> Response {
    let button = egui::Button::new(RichText::new(text).color(palette.text))
        .fill(palette.surface_alt)
        .stroke(Stroke::new(1.0, palette.border))
        .corner_radius(6)
        .min_size(Vec2::new(0.0, 30.0));
    ui.add(button)
}

pub fn ghost_button(ui: &mut Ui, text: &str, palette: Palette) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(palette.muted))
            .frame(false)
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn pill(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(100))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).color(fg).strong());
        })
        .response
}

pub fn risk_marker(ui: &mut Ui, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
    ui.painter()
        .circle_filled(rect.center(), 6.0, color.gamma_multiply(0.16));
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        "!",
        FontId::proportional(9.0),
        color,
    );
    response
}

pub fn key_value(
    ui: &mut Ui,
    label: &str,
    value: &str,
    palette: Palette,
    copy: Option<&mut Vec<String>>,
) {
    ui.add_space(6.0);
    ui.label(RichText::new(label).size(11.0).color(palette.muted));
    ui.horizontal(|ui| {
        ui.add(
            egui::Label::new(RichText::new(value).monospace().color(palette.text))
                .wrap()
                .selectable(true),
        );
        if let Some(copies) = copy {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(RichText::new("Copy").size(10.0).color(palette.accent))
                            .frame(false),
                    )
                    .clicked()
                {
                    copies.push(value.to_owned());
                }
            });
        }
    });
}

pub fn section_title(ui: &mut Ui, text: &str, palette: Palette) {
    ui.add_space(10.0);
    ui.label(
        RichText::new(text.to_uppercase())
            .size(10.5)
            .color(palette.muted)
            .strong(),
    );
    ui.add_space(2.0);
}

pub fn divider(ui: &mut Ui, palette: Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), egui::Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0, palette.border),
    );
}

pub fn risk_color(risk: msi_core::Risk, palette: Palette) -> Color32 {
    match risk {
        msi_core::Risk::Normal => palette.muted,
        msi_core::Risk::Caution => palette.warning,
        msi_core::Risk::High => palette.danger,
    }
}
