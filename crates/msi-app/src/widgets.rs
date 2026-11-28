use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Margin, Pos2,
    Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use msi_core::props;

use crate::theme::Palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Sun,
    Moon,
    Shield,
    Lock,
    Refresh,
    Folder,
    Info,
    Check,
    Close,
    ChevronDown,
    Delete,
    Warning,
    Copy,
    Link,
    Undo,
}

impl Icon {
    pub fn accessible_name(self) -> &'static str {
        match self {
            Self::Sun => "Light theme",
            Self::Moon => "Dark theme",
            Self::Shield => "Administrator",
            Self::Lock => "Locked",
            Self::Refresh => "Refresh",
            Self::Folder => "Open folder",
            Self::Info => "Information",
            Self::Check => "Confirm",
            Self::Close => "Close",
            Self::ChevronDown => "Expand",
            Self::Delete => "Delete",
            Self::Warning => "Warning",
            Self::Copy => "Copy",
            Self::Link => "Open link",
            Self::Undo => "Restore",
        }
    }

    pub fn glyph(self) -> &'static str {
        match self {
            // Segoe Fluent Icons / Segoe MDL2 Assets codepoints.
            Self::Sun => "\u{E706}",
            Self::Moon => "\u{E708}",
            Self::Shield => "\u{EA18}",
            Self::Lock => "\u{E72E}",
            Self::Refresh => "\u{E72C}",
            Self::Folder => "\u{E8B7}",
            Self::Info => "\u{E946}",
            Self::Check => "\u{E73E}",
            Self::Close => "\u{E711}",
            Self::ChevronDown => "\u{E70D}",
            Self::Delete => "\u{E74D}",
            Self::Warning => "\u{E7BA}",
            Self::Copy => "\u{E8C8}",
            Self::Link => "\u{E71B}",
            Self::Undo => "\u{E7A7}",
        }
    }
}

pub fn icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

/// Compact priority dropdown used inside the device table.
///
/// This is intentionally custom instead of `egui::ComboBox`: the default
/// combo popup takes its width from the button and clipped its right-hand
/// rounded corners.
pub fn priority_picker(
    ui: &mut Ui,
    id: egui::Id,
    value: &mut u32,
    palette: Palette,
    enabled: bool,
) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(
        Vec2::new(100.0, 28.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if enabled {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }

    let popup_id = id.with("popup");
    let open = enabled && egui::Popup::is_id_open(ui.ctx(), popup_id);
    let hover = if enabled {
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12)
    } else {
        0.0
    };
    let fill = if !enabled {
        palette.surface_alt
    } else if open {
        palette.hover
    } else {
        palette.surface_alt.lerp_to_gamma(palette.hover, hover)
    };
    let border = if open { palette.accent } else { palette.border };
    let text_color = if enabled {
        palette.text
    } else {
        palette.disabled_text
    };

    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(6),
        fill,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    painter.text(
        Pos2::new(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        props::priority_name(*value),
        FontId::proportional(12.0),
        text_color,
    );
    painter.text(
        Pos2::new(rect.right() - 12.0, rect.center().y),
        Align2::CENTER_CENTER,
        Icon::ChevronDown.glyph(),
        icon_font(10.0),
        if enabled {
            palette.muted
        } else {
            palette.disabled_text
        },
    );

    if enabled {
        let mut chosen = None;
        egui::Popup::menu(&response)
            .id(popup_id)
            .width(168.0)
            .show(|ui| {
                ui.set_min_width(168.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                for candidate in 0..=3 {
                    let label = props::priority_name(candidate);
                    let selected = candidate == *value;
                    let (row_rect, row) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
                    let row = row.on_hover_cursor(CursorIcon::PointingHand);
                    if selected {
                        ui.painter().rect_filled(
                            row_rect,
                            CornerRadius::same(4),
                            palette.accent.gamma_multiply(0.16),
                        );
                    } else if row.hovered() {
                        ui.painter()
                            .rect_filled(row_rect, CornerRadius::same(4), palette.hover);
                    }
                    if selected {
                        ui.painter().text(
                            Pos2::new(row_rect.left() + 13.0, row_rect.center().y),
                            Align2::CENTER_CENTER,
                            Icon::Check.glyph(),
                            icon_font(11.0),
                            palette.accent,
                        );
                    }
                    ui.painter().text(
                        Pos2::new(row_rect.left() + 26.0, row_rect.center().y),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::proportional(12.5),
                        palette.text,
                    );
                    if row.clicked() {
                        chosen = Some(candidate);
                    }
                }
            });
        if let Some(candidate) = chosen {
            *value = candidate;
            egui::Popup::close_id(ui.ctx(), popup_id);
        }
    }

    response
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

pub fn danger_icon_button(ui: &mut Ui, icon: Icon, text: &str, palette: Palette) -> Response {
    animated_button(
        ui,
        text,
        Some(icon),
        ButtonKind::Danger,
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
    let accessible_label = if label.is_empty() {
        icon.map(Icon::accessible_name).unwrap_or("Button")
    } else {
        label
    };
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, accessible_label));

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
            ButtonKind::Danger => (
                palette.danger.gamma_multiply(0.10),
                palette.danger.gamma_multiply(0.18),
                palette.danger,
                Some(palette.danger.gamma_multiply(0.35)),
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
            ButtonKind::Secondary | ButtonKind::Ghost => palette.accent,
            ButtonKind::Danger => palette.danger,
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
    painter.text(
        center,
        Align2::CENTER_CENTER,
        icon.glyph(),
        icon_font(size),
        color,
    );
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

#[cfg(test)]
mod tests {
    use eframe::egui::{self, Event, Id, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};

    use super::*;
    use crate::theme::Theme;

    #[test]
    fn priority_popup_opens_on_click() {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        let palette = Theme {
            dark: true,
            accent: Color32::from_rgb(0x4c, 0xc2, 0xff),
        }
        .palette();

        let mut value = 3;
        let mut button_rect = Rect::NOTHING;
        let mut popup_id = Id::NULL;
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))),
            time: Some(0.0),
            ..Default::default()
        };

        fn draw(
            ctx: &egui::Context,
            raw: RawInput,
            value: &mut u32,
            button_rect: &mut Rect,
            popup_id: &mut Id,
            palette: Palette,
        ) {
            let mut output = ctx.run_ui(raw, |ui| {
                let id = ui.make_persistent_id("priority-test");
                *popup_id = id.with("popup");
                let response = priority_picker(ui, id, value, palette, true);
                *button_rect = response.rect;
            });
            output.textures_delta.clear();
        }

        draw(
            &ctx,
            raw.clone(),
            &mut value,
            &mut button_rect,
            &mut popup_id,
            palette,
        );

        let pos = button_rect.center();
        raw.time = Some(0.1);
        raw.events = vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ];
        draw(
            &ctx,
            raw.clone(),
            &mut value,
            &mut button_rect,
            &mut popup_id,
            palette,
        );

        raw.time = Some(0.2);
        raw.events = vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }];
        draw(
            &ctx,
            raw.clone(),
            &mut value,
            &mut button_rect,
            &mut popup_id,
            palette,
        );

        raw.time = Some(0.3);
        raw.events.clear();
        draw(
            &ctx,
            raw.clone(),
            &mut value,
            &mut button_rect,
            &mut popup_id,
            palette,
        );

        raw.time = Some(0.4);
        draw(
            &ctx,
            raw.clone(),
            &mut value,
            &mut button_rect,
            &mut popup_id,
            palette,
        );

        assert!(
            egui::Popup::is_id_open(&ctx, popup_id),
            "clicking the picker should open its popup"
        );
        let popup_rect = ctx
            .read_response(popup_id)
            .expect("popup area should exist")
            .rect;
        assert!(popup_rect.top() >= button_rect.bottom());

        // Pick "Low" (the second row), which is 28 px below the first.
        let item_pos = Pos2::new(
            popup_rect.left() + 50.0,
            popup_rect.top() + 6.0 + 26.0 + 2.0 + 13.0,
        );
        raw.time = Some(0.5);
        raw.events = vec![
            Event::PointerMoved(item_pos),
            Event::PointerButton {
                pos: item_pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ];
        draw(
            &ctx,
            raw.clone(),
            &mut value,
            &mut button_rect,
            &mut popup_id,
            palette,
        );

        raw.time = Some(0.6);
        raw.events = vec![Event::PointerButton {
            pos: item_pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }];
        draw(
            &ctx,
            raw.clone(),
            &mut value,
            &mut button_rect,
            &mut popup_id,
            palette,
        );

        raw.time = Some(0.7);
        raw.events.clear();
        draw(
            &ctx,
            raw,
            &mut value,
            &mut button_rect,
            &mut popup_id,
            palette,
        );

        assert_eq!(value, 1, "selecting Low should update the value");
        assert!(
            !egui::Popup::is_id_open(&ctx, popup_id),
            "selecting a priority should close the popup"
        );
    }
}
