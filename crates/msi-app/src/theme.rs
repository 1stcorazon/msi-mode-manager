use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
    Vec2,
};

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub dark: bool,
    pub accent: Color32,
}

impl Theme {
    pub fn detect() -> Self {
        // The app intentionally starts in dark mode; the theme toggle remains
        // available without persisting a setting.
        let dark = true;
        let accent = accent_for(dark);
        Self { dark, accent }
    }
}

pub fn accent_for(dark: bool) -> Color32 {
    system_accent(dark)
}

impl Theme {
    pub fn palette(self) -> Palette {
        if self.dark {
            Palette {
                bg: Color32::from_rgb(0x1f, 0x1f, 0x1f),
                surface: Color32::from_rgb(0x26, 0x26, 0x26),
                surface_alt: Color32::from_rgb(0x2d, 0x2d, 0x2d),
                hover: Color32::from_rgb(0x34, 0x34, 0x34),
                border: Color32::from_rgb(0x3a, 0x3a, 0x3a),
                text: Color32::from_rgb(0xf2, 0xf2, 0xf2),
                muted: Color32::from_rgb(0xa4, 0xa4, 0xa4),
                accent: self.accent,
                accent_text: contrast_text(self.accent),
                disabled_bg: Color32::from_rgb(0x2a, 0x2a, 0x2a),
                disabled_border: Color32::from_rgb(0x3a, 0x3a, 0x3a),
                disabled_text: Color32::from_rgb(0x7f, 0x7f, 0x7f),
                success: Color32::from_rgb(0x6c, 0xcb, 0x5f),
                warning: Color32::from_rgb(0xfc, 0xe1, 0x00),
                danger: Color32::from_rgb(0xff, 0x99, 0xa4),
                info: Color32::from_rgb(0x60, 0xcd, 0xcb),
            }
        } else {
            Palette {
                bg: Color32::from_rgb(0xf3, 0xf3, 0xf3),
                surface: Color32::from_rgb(0xff, 0xff, 0xff),
                surface_alt: Color32::from_rgb(0xf8, 0xf8, 0xf8),
                hover: Color32::from_rgb(0xed, 0xed, 0xed),
                border: Color32::from_rgb(0xe2, 0xe2, 0xe2),
                text: Color32::from_rgb(0x1a, 0x1a, 0x1a),
                muted: Color32::from_rgb(0x5f, 0x5f, 0x5f),
                accent: self.accent,
                accent_text: contrast_text(self.accent),
                disabled_bg: Color32::from_rgb(0xf0, 0xf0, 0xf0),
                disabled_border: Color32::from_rgb(0xd9, 0xd9, 0xd9),
                disabled_text: Color32::from_rgb(0x8a, 0x8a, 0x8a),
                success: Color32::from_rgb(0x0f, 0x7b, 0x0f),
                warning: Color32::from_rgb(0x9d, 0x5d, 0x00),
                danger: Color32::from_rgb(0xc4, 0x2b, 0x1c),
                info: Color32::from_rgb(0x00, 0x5f, 0x9e),
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub disabled_bg: Color32,
    pub disabled_border: Color32,
    pub disabled_text: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub info: Color32,
}

pub fn install_fonts(ctx: &egui::Context) {
    // Deliberately do not enable egui's `default_fonts` feature: the app is
    // Windows-only and loads the native UI fonts at runtime, keeping the
    // executable smaller and avoiding bundled font licensing.
    let mut fonts = FontDefinitions::default();
    let fonts_dir = msi_core::platform::windows_directory()
        .map(|windows| windows.join("Fonts"))
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows\Fonts"));

    let body_font = read_first(&[
        fonts_dir.join("segoeui.ttf"),
        fonts_dir.join("arial.ttf"),
        fonts_dir.join("tahoma.ttf"),
    ]);
    if let Some(bytes) = body_font {
        fonts
            .font_data
            .insert("segoe".to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".to_owned());
    }

    let mono_font = read_first(&[fonts_dir.join("consola.ttf"), fonts_dir.join("cour.ttf")]);
    if let Some(bytes) = mono_font {
        fonts
            .font_data
            .insert("consolas".to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "consolas".to_owned());
    }

    let icon_path = [
        fonts_dir.join("SegoeIcons.ttf"),
        fonts_dir.join("segmdl2.ttf"),
    ]
    .into_iter()
    .find(|path| path.exists());
    if let Some(path) = icon_path
        && let Ok(bytes) = std::fs::read(path)
    {
        fonts
            .font_data
            .insert("icons".to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Name("icons".into()))
            .or_default()
            .insert(0, "icons".to_owned());
    }

    ctx.set_fonts(fonts);
}

fn read_first(paths: &[PathBuf]) -> Option<Vec<u8>> {
    paths.iter().find_map(|path| std::fs::read(path).ok())
}

pub fn apply(ctx: &egui::Context, theme: Theme) {
    let palette = theme.palette();
    let mut visuals = if theme.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.dark_mode = theme.dark;
    visuals.panel_fill = palette.bg;
    visuals.window_fill = palette.surface;
    visuals.window_stroke = Stroke::new(1.0, palette.border);
    visuals.extreme_bg_color = palette.surface_alt;
    visuals.faint_bg_color = palette.surface_alt;
    visuals.code_bg_color = palette.surface_alt;
    visuals.text_edit_bg_color = Some(palette.surface_alt);
    visuals.override_text_color = Some(palette.text);
    visuals.hyperlink_color = palette.accent;
    visuals.warn_fg_color = palette.warning;
    visuals.error_fg_color = palette.danger;
    visuals.window_corner_radius = CornerRadius::same(8);
    visuals.menu_corner_radius = CornerRadius::same(8);
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.32);
    visuals.selection.stroke = Stroke::new(1.0, palette.text);

    visuals.widgets.noninteractive.bg_fill = palette.surface;
    visuals.widgets.noninteractive.weak_bg_fill = palette.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = palette.surface_alt;
    visuals.widgets.inactive.weak_bg_fill = palette.surface_alt;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = palette.hover;
    visuals.widgets.hovered.weak_bg_fill = palette.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = palette.accent.gamma_multiply(0.30);
    visuals.widgets.active.weak_bg_fill = palette.accent.gamma_multiply(0.30);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, palette.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.widgets.open.bg_fill = palette.hover;
    visuals.widgets.open.weak_bg_fill = palette.hover;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.open.corner_radius = CornerRadius::same(6);

    let egui_theme = if theme.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    let mut style = (*ctx.style_of(egui_theme)).clone();
    style.visuals = visuals;
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(10.0, 5.0);
    style.spacing.interact_size = Vec2::new(28.0, 28.0);
    style.spacing.combo_width = 100.0;
    style.spacing.indent = 18.0;
    style.animation_time = 0.14;
    style.interaction.selectable_labels = false;
    style.interaction.multi_widget_text_select = false;
    // Reserve space for floating scroll bars instead of letting them cover
    // right-aligned controls such as the copy buttons in the details pane.
    let mut scroll = style.spacing.scroll;
    scroll.floating = true;
    scroll.floating_allocated_width = 10.0;
    scroll.bar_width = 10.0;
    scroll.floating_width = 6.0;
    scroll.bar_inner_margin = 2.0;
    scroll.bar_outer_margin = 0.0;
    style.spacing.scroll = scroll;
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(11.5, FontFamily::Proportional),
    );
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(13.5, FontFamily::Proportional));
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(13.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(19.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.0, FontFamily::Monospace),
    );

    ctx.set_style_of(egui_theme, style);
    ctx.set_theme(if theme.dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
}

pub fn apply_window_effects(ctx: &egui::Context, dark: bool) -> bool {
    use std::ffi::c_void;
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;

    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if dark {
        egui::SystemTheme::Dark
    } else {
        egui::SystemTheme::Light
    }));

    let title = to_wide("MSI Mode Manager");
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    if hwnd.is_null() {
        return false;
    }

    let dark_mode: i32 = i32::from(dark);
    let round: i32 = 2;
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            20,
            &dark_mode as *const _ as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );
        DwmSetWindowAttribute(
            hwnd,
            33,
            &round as *const _ as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );
    }
    true
}

fn system_accent(dark: bool) -> Color32 {
    let fallback = if dark {
        Color32::from_rgb(0x4c, 0xc2, 0xff)
    } else {
        Color32::from_rgb(0x00, 0x67, 0xc0)
    };

    let Some([r, g, b]) = msi_core::platform::system_accent_rgb() else {
        return fallback;
    };
    let accent = Color32::from_rgb(r, g, b);
    let luminance = relative_luminance(accent);
    if (dark && luminance < 0.35) || (!dark && luminance > 0.55) {
        fallback
    } else {
        accent
    }
}

fn contrast_text(color: Color32) -> Color32 {
    if relative_luminance(color) > 0.50 {
        Color32::from_rgb(0x10, 0x10, 0x10)
    } else {
        Color32::WHITE
    }
}

fn relative_luminance(color: Color32) -> f32 {
    0.2126 * color.r() as f32 / 255.0
        + 0.7152 * color.g() as f32 / 255.0
        + 0.0722 * color.b() as f32 / 255.0
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
