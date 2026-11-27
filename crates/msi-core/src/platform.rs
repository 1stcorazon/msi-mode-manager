use std::ffi::c_void;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

pub fn is_elevated() -> bool {
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }

        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut returned = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut _ as *mut c_void,
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        );
        CloseHandle(token);

        ok != 0 && elevation.TokenIsElevated != 0
    }
}

pub fn relaunch_elevated() -> crate::Result<()> {
    let exe = std::env::current_exe()
        .map_err(|error| crate::Error::Other(format!("Cannot locate the executable: {error}")))?;
    let verb = to_wide("runas");
    let file = to_wide(&exe.to_string_lossy());
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };

    if result as isize <= 32 {
        Err(crate::Error::Windows(
            "Administrator elevation was cancelled or could not be started.".into(),
        ))
    } else {
        Ok(())
    }
}

pub fn open_path(path: &Path) -> crate::Result<()> {
    shell_open(&path.to_string_lossy(), None)
}

pub fn open_url(url: &str) -> crate::Result<()> {
    shell_open(url, None)
}

pub fn open_regedit() -> crate::Result<()> {
    shell_open("regedit.exe", None)
}

fn shell_open(target: &str, params: Option<&str>) -> crate::Result<()> {
    let verb = to_wide("open");
    let file = to_wide(target);
    let params = params.map(to_wide);
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            params
                .as_ref()
                .map_or(std::ptr::null(), |value| value.as_ptr()),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };

    if result as isize <= 32 {
        Err(crate::Error::Windows(format!(
            "Windows could not open {target}."
        )))
    } else {
        Ok(())
    }
}

pub fn app_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn backups_dir() -> PathBuf {
    app_dir().join("backups")
}

pub fn system_dark_mode() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
        .and_then(|key| key.get_value::<u32, _>("AppsUseLightTheme"))
        .map(|value| value == 0)
        .unwrap_or(true)
}

pub fn system_accent_rgb() -> Option<[u8; 3]> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let value = hkcu
        .open_subkey("Software\\Microsoft\\Windows\\DWM")
        .and_then(|key| key.get_value::<u32, _>("ColorizationColor"))
        .ok()?;
    Some([
        ((value >> 16) & 0xff) as u8,
        ((value >> 8) & 0xff) as u8,
        (value & 0xff) as u8,
    ])
}

pub fn windows_description() -> String {
    let hklm = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE);
    let current_version = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let build = hklm
        .open_subkey(current_version)
        .and_then(|key| key.get_value::<String, _>("CurrentBuildNumber"))
        .unwrap_or_default();
    let product = hklm
        .open_subkey(current_version)
        .and_then(|key| key.get_value::<String, _>("ProductName"))
        .unwrap_or_else(|_| "Windows".into());

    match build.parse::<u32>() {
        Ok(build) if build >= 22000 => format!(
            "{} 11 (build {})",
            if product.starts_with("Windows") {
                "Windows"
            } else {
                product.as_str()
            },
            build
        ),
        Ok(build) => format!("{product} (build {build})"),
        Err(_) => product,
    }
}

pub fn computer_name() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Unknown".into())
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
