#![windows_subsystem = "windows"]

mod app;
mod details;
mod dialogs;
mod table;
mod theme;
mod widgets;

use app::MsiApp;

fn main() -> eframe::Result<()> {
    set_app_user_model_id();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("MSI Mode Manager")
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([1160.0, 660.0])
        .with_resizable(true);
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "MSI Mode Manager",
        options,
        Box::new(|cc| Ok(Box::new(MsiApp::new(cc)))),
    )
}

fn window_icon() -> Option<egui::IconData> {
    let image = image::load_from_memory(include_bytes!("../../../assets/icon.png")).ok()?;
    let image = image.to_rgba8();
    let (width, height) = image.dimensions();
    Some(egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}

fn set_app_user_model_id() {
    use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;

    let id: Vec<u16> = "io.github.1stcorazon.msi-mode-manager\0"
        .encode_utf16()
        .collect();
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(id.as_ptr());
    }
}
