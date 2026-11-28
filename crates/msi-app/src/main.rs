#![windows_subsystem = "windows"]

mod app;
mod details;
mod dialogs;
mod table;
mod theme;
mod widgets;

use app::MsiApp;

fn main() -> eframe::Result<()> {
    harden_dll_search();
    set_app_user_model_id();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("MSI Mode Manager")
        .with_inner_size(initial_window_size())
        .with_min_inner_size([900.0, 540.0])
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

fn initial_window_size() -> [f32; 2] {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETWORKAREA, SystemParametersInfoW};

    let mut work = RECT::default();
    let ok =
        unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut _ as *mut c_void, 0) };
    if ok == 0 {
        return [1200.0, 760.0];
    }

    let dpi = unsafe { GetDpiForSystem() }.max(96) as f32;
    let scale = 96.0 / dpi;
    let width = ((work.right - work.left) as f32 * scale - 24.0).clamp(900.0, 1280.0);
    let height = ((work.bottom - work.top) as f32 * scale - 48.0).clamp(540.0, 800.0);
    [width, height]
}

fn harden_dll_search() {
    use windows_sys::Win32::System::LibraryLoader::{
        LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories,
    };

    // The app can elevate from a portable, user-writable folder. Restrict the
    // loader's default search path to System32 so a planted DLL next to the
    // executable cannot run with the elevated token.
    unsafe {
        SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
    }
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
