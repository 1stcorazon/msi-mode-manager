use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Margin, Pos2, Response,
    RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};

use crate::theme::Palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    AccentOutline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Sun,
    Moon,
    Shield,
    Lock,
    Refresh,
    Archive,
    Info,
    Check,
}

pub fn primary_button(ui: &mut Ui, text: &str, palette: Palette, enabled: bool) -> Response {
    animated_button(
        ui,
        text,
        None,
        ButtonKind::Primary,
        palette,
        enabled,
        false,
        30.0,
        6,
        88.0,
        13.0,
    )
}

pub fn secondary_button(ui: &mut Ui, text: &str, palette: Palette) -> Response {
    animated_button(
        ui,
        text,
        None,
        ButtonKind::Secondary,
        palette,
        true,
        false,
        30.0,
        6,
        0.0,
        13.0,
    )
}

pub fn ghost_button(ui: &mut Ui, text: &str, palette: Palette) -> Response {
    animated_button(
        ui,
        text,
        None,
        ButtonKind::Ghost,
        palette,
        true,
        false,
        28.0,
        6,
        0.0,
        13.0,
    )
}

pub fn primary_icon_button(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    palette: Palette,
    enabled: bool,
) -> Response {
    animated_button(
        ui,
        text,
        Some(icon),
        ButtonKind::Primary,
        palette,
        enabled,
        false,
        30.0,
        6,
        88.0,
        13.0,
    )
}

pub fn secondary_icon_button(ui: &mut Ui, icon: Icon, text: &str, palette: Palette) -> Response {
    animated_button(
        ui,
        text,
        Some(icon),
        ButtonKind::Secondary,
        palette,
        true,
        false,
        30.0,
        6,
        0.0,
        13.0,
    )
}

pub fn ghost_icon_button(ui: &mut Ui, icon: Icon, text: &str, palette: Palette) -> Response {
    animated_button(
        ui,
        text,
        Some(icon),
        ButtonKind::Ghost,
        palette,
        true,
        false,
        28.0,
        6,
        0.0,
        13.0,
    )
}

pub fn icon_button(ui: &mut Ui, icon: Icon, palette: Palette, enabled: bool) -> Response {
    animated_button(
        ui,
        "",
        Some(icon),
        ButtonKind::Ghost,
        palette,
        enabled,
        false,
        30.0,
        6,
        30.0,
        13.0,
    )
}

pub fn accent_outline_button(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    palette: Palette,
    enabled: bool,
) -> Response {
    animated_button(
        ui,
        text,
        Some(icon),
        ButtonKind::AccentOutline,
        palette,
        enabled,
        false,
        28.0,
        6,
        0.0,
        12.0,
    )
}

pub fn filter_chip(ui: &mut Ui, text: &str, selected: bool, palette: Palette) -> Response {
    animated_button(
        ui,
        text,
        None,
        if selected {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        },
        palette,
        true,
        selected,
        26.0,
        100,
        0.0,
        11.5,
    )
}

#[allow(clippy::too_many_arguments)]
fn animated_button(
    ui: &mut Ui,
    label: &str,
    icon: Option<Icon>,
    kind: ButtonKind,
    palette: Palette,
    enabled: bool,
    selected: bool,
    height: f32,
    corner: u8,
    min_width: f32,
    font_size: f32,
) -> Response {
    let font = FontId::proportional(font_size);
    let text_width = if label.is_empty() {
        0.0
    } else {
        ui.painter()
            .layout_no_wrap(label.to_owned(), font.clone(), palette.text)
            .size()
            .x
    };
    let icon_width = if icon.is_some() { 16.0 } else { 0.0 };
    let icon_gap = if icon.is_some() && !label.is_empty() {
        6.0
    } else {
        0.0
    };
    let padding = if height < 28.0 { 10.0 } else { 14.0 };
    let width = if label.is_empty() {
        height
    } else {
        (text_width + icon_width + icon_gap + padding * 2.0).max(min_width)
    };

    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), sense);

    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let hover_t = if enabled {
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), hovered, 0.14)
    } else {
        0.0
    };
    let press_t = if enabled {
        ui.ctx()
            .animate_bool_with_time(response.id.with("press"), pressed, 0.06)
    } else {
        0.0
    };

    let (base, hover, mut text_color, border) = if !enabled {
        (
            palette.disabled_bg,
            palette.disabled_bg,
            palette.disabled_text,
            Some(palette.disabled_border),
        )
    } else {
        match kind {
            ButtonKind::Primary => (
                palette.accent,
                mix(palette.accent, Color32::WHITE, 0.12),
                palette.accent_text,
                None,
            ),
            ButtonKind::Secondary => (
                palette.surface_alt,
                palette.hover,
                palette.text,
                Some(palette.border),
            ),
            ButtonKind::Ghost => (
                with_alpha(palette.surface_alt, 0.0),
                palette.surface_alt,
                mix(palette.muted, palette.text, hover_t),
                None,
            ),
            ButtonKind::AccentOutline => (
                with_alpha(palette.accent, 0.08),
                with_alpha(palette.accent, 0.18),
                palette.accent,
                Some(with_alpha(palette.accent, 0.35)),
            ),
        }
    };

    if enabled && selected {
        text_color = palette.accent_text;
    }

    let fill = mix(base, hover, hover_t);
    let fill = if press_t > 0.0 {
        let press_color = match kind {
            ButtonKind::Primary => Color32::BLACK,
            ButtonKind::Secondary | ButtonKind::Ghost | ButtonKind::AccentOutline => palette.accent,
        };
        mix(fill, press_color, 0.10 * press_t)
    } else {
        fill
    };

    let draw_rect = rect.expand(hover_t * 0.5).shrink(press_t * 0.8).shrink(0.5);
    let corner = CornerRadius::same(corner);
    ui.painter().rect_filled(draw_rect, corner, fill);
    if let Some(border) = border {
        let border = mix(border, palette.accent, hover_t * 0.45);
        ui.painter().rect_stroke(
            draw_rect,
            corner,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
    }

    let icon_width = if icon.is_some() { 16.0 } else { 0.0 };
    let content_width = icon_width + icon_gap + text_width;
    let left = draw_rect.center().x - content_width * 0.5;
    let center_y = draw_rect.center().y;

    if let Some(icon) = icon {
        paint_icon(
            ui.painter(),
            Pos2::new(left + icon_width * 0.5, center_y),
            14.0,
            text_color,
            icon,
        );
    }
    if !label.is_empty() {
        ui.painter().text(
            Pos2::new(left + icon_width + icon_gap, center_y),
            Align2::LEFT_CENTER,
            label,
            font,
            text_color,
        );
    }

    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

pub fn status_badge(
    ui: &mut Ui,
    label: &str,
    icon: Icon,
    fg: Color32,
    bg: Color32,
    border: Color32,
) -> Response {
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(100))
        .inner_margin(Margin::symmetric(9, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
                paint_icon(ui.painter(), rect.center(), 13.0, fg, icon);
                ui.label(RichText::new(label).size(11.0).strong().color(fg));
            });
        })
        .response
}

pub fn paint_icon(painter: &egui::Painter, center: Pos2, size: f32, color: Color32, icon: Icon) {
    let stroke = Stroke::new(1.6, color);
    let thin = Stroke::new(1.3, color);

    match icon {
        Icon::Sun => {
            let radius = size * 0.20;
            painter.circle_filled(center, radius, color);
            for index in 0..8 {
                let angle = index as f32 * std::f32::consts::TAU / 8.0;
                let direction = Vec2::new(angle.cos(), angle.sin());
                painter.line_segment(
                    [
                        center + direction * (size * 0.30),
                        center + direction * (size * 0.46),
                    ],
                    thin,
                );
            }
        }
        Icon::Moon => {
            let radius = size * 0.40;
            painter.circle_stroke(center, radius, stroke);
            let mut points = Vec::with_capacity(15);
            for index in 0..=12 {
                let angle =
                    -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * index as f32 / 12.0;
                points.push(center + Vec2::new(angle.cos(), angle.sin()) * radius);
            }
            points.push(center);
            painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
        }
        Icon::Shield => {
            let w = size * 0.34;
            let h = size * 0.45;
            let points = vec![
                center + Vec2::new(-w, -h),
                center + Vec2::new(w, -h),
                center + Vec2::new(w, h * 0.15),
                center + Vec2::new(0.0, h),
                center + Vec2::new(-w, h * 0.15),
            ];
            painter.add(Shape::convex_polygon(points, Color32::TRANSPARENT, stroke));
            painter.line_segment(
                [
                    center + Vec2::new(-w * 0.42, 0.0),
                    center + Vec2::new(-w * 0.05, h * 0.35),
                ],
                thin,
            );
            painter.line_segment(
                [
                    center + Vec2::new(-w * 0.05, h * 0.35),
                    center + Vec2::new(w * 0.50, -h * 0.30),
                ],
                thin,
            );
        }
        Icon::Lock => {
            let body = egui::Rect::from_center_size(
                center + Vec2::new(0.0, size * 0.16),
                Vec2::new(size * 0.60, size * 0.44),
            );
            painter.rect_filled(body, 1.5, color);
            let shackle_center = center + Vec2::new(0.0, -size * 0.10);
            let radius = size * 0.22;
            let mut points = Vec::with_capacity(13);
            for index in 0..=12 {
                let angle = std::f32::consts::PI + std::f32::consts::PI * index as f32 / 12.0;
                points.push(shackle_center + Vec2::new(angle.cos(), angle.sin()) * radius);
            }
            painter.add(Shape::line(points, thin));
        }
        Icon::Refresh => {
            let radius = size * 0.38;
            let start = -0.8;
            let end = 4.2;
            let mut points = Vec::with_capacity(19);
            for index in 0..=18 {
                let angle = start + (end - start) * index as f32 / 18.0;
                points.push(center + Vec2::new(angle.cos(), angle.sin()) * radius);
            }
            painter.add(Shape::line(points, stroke));
            let end_point = center + Vec2::new(end.cos(), end.sin()) * radius;
            let tangent = Vec2::new(-end.sin(), end.cos());
            let normal = Vec2::new(-tangent.y, tangent.x);
            painter.add(Shape::convex_polygon(
                vec![
                    end_point + tangent * 2.2,
                    end_point - tangent * 2.2 + normal * 2.8,
                    end_point - tangent * 2.2 - normal * 2.8,
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Archive => {
            let rect = egui::Rect::from_center_size(center, Vec2::new(size * 0.76, size * 0.64));
            painter.rect_stroke(rect, CornerRadius::same(2), thin, StrokeKind::Inside);
            let lid_y = rect.top() + rect.height() * 0.30;
            painter.line_segment(
                [
                    Pos2::new(rect.left(), lid_y),
                    Pos2::new(rect.right(), lid_y),
                ],
                thin,
            );
            let handle = egui::Rect::from_center_size(
                Pos2::new(center.x, rect.top() + rect.height() * 0.15),
                Vec2::new(size * 0.22, size * 0.10),
            );
            painter.rect_stroke(handle, CornerRadius::same(1), thin, StrokeKind::Inside);
        }
        Icon::Info => {
            painter.circle_stroke(center, size * 0.40, stroke);
            painter.circle_filled(center + Vec2::new(0.0, -size * 0.18), 1.3, color);
            painter.line_segment(
                [
                    center + Vec2::new(0.0, -size * 0.04),
                    center + Vec2::new(0.0, size * 0.22),
                ],
                thin,
            );
        }
        Icon::Check => {
            painter.line_segment(
                [
                    center + Vec2::new(-size * 0.32, 0.0),
                    center + Vec2::new(-size * 0.08, size * 0.23),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    center + Vec2::new(-size * 0.08, size * 0.23),
                    center + Vec2::new(size * 0.36, -size * 0.24),
                ],
                stroke,
            );
        }
    }
}

pub fn risk_marker(ui: &mut Ui, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::click());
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

pub fn key_value(
    ui: &mut Ui,
    label: &str,
    value: &str,
    palette: Palette,
    copy: Option<&mut Vec<String>>,
) {
    ui.add_space(6.0);
    ui.label(RichText::new(label).size(11.0).color(palette.muted));

    let available = ui.available_width();
    let copy_width = if copy.is_some() { 44.0 } else { 0.0 };
    let item_spacing = ui.spacing().item_spacing.x;
    let gap = if copy.is_some() { item_spacing } else { 0.0 };
    let value_width = (available - copy_width - gap).max(60.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(value_width, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_min_width(value_width);
                ui.set_max_width(value_width);
                ui.add(
                    egui::Label::new(RichText::new(value).monospace().color(palette.text))
                        .wrap()
                        .selectable(true),
                );
            },
        );

        if let Some(copies) = copy {
            ui.allocate_ui_with_layout(
                Vec2::new(copy_width, 0.0),
                egui::Layout::top_down(egui::Align::RIGHT),
                |ui| {
                    ui.set_min_width(copy_width);
                    ui.set_max_width(copy_width);
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Copy").size(10.0).color(palette.accent),
                            )
                            .frame(false),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        copies.push(value.to_owned());
                    }
                },
            );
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

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t) as u8;
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

fn with_alpha(color: Color32, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (alpha.clamp(0.0, 1.0) * 255.0) as u8,
    )
}
