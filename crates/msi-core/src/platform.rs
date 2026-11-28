use std::ffi::c_void;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, SYSTEMTIME};
use windows_sys::Win32::Globalization::{
    DATE_SHORTDATE, GetDateFormatEx, GetTimeFormatEx, TIME_NOSECONDS,
};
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
    if path.is_dir() {
        return open_with_explorer(&format!("\"{}\"", path.display()));
    }
    shell_open(&path.to_string_lossy(), None)
}

pub fn open_url(url: &str) -> crate::Result<()> {
    // Let the medium-integrity Explorer process resolve URL handlers instead
    // of resolving a protocol handler directly from this elevated process.
    open_with_explorer(url)
}

pub fn open_regedit() -> crate::Result<()> {
    let regedit = system_directory()
        .ok_or_else(|| crate::Error::Windows("Cannot locate the Windows directory".into()))?
        .join("regedit.exe");
    shell_open(&regedit.to_string_lossy(), None)
}

fn open_with_explorer(arg: &str) -> crate::Result<()> {
    let explorer = windows_directory()
        .ok_or_else(|| crate::Error::Windows("Cannot locate the Windows directory".into()))?
        .join("explorer.exe");
    shell_open(&explorer.to_string_lossy(), Some(arg))
}

pub fn windows_directory() -> Option<PathBuf> {
    use windows_sys::Win32::System::SystemInformation::GetWindowsDirectoryW;

    let mut buffer = [0u16; 260];
    let length = unsafe { GetWindowsDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) };
    if length == 0 || length as usize >= buffer.len() {
        return None;
    }
    Some(PathBuf::from(String::from_utf16_lossy(
        &buffer[..length as usize],
    )))
}

fn system_directory() -> Option<PathBuf> {
    use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

    let mut buffer = [0u16; 260];
    let length = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) };
    if length == 0 || length as usize >= buffer.len() {
        return None;
    }
    Some(PathBuf::from(String::from_utf16_lossy(
        &buffer[..length as usize],
    )))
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

/// Format a stored `YYYY-MM-DD HH:MM:SS` timestamp using the current Windows
/// user's regional date/time settings.
pub fn format_local_datetime(value: &str) -> String {
    let Some(time) = parse_datetime(value) else {
        return value.to_string();
    };

    unsafe {
        let mut date_buffer = [0u16; 128];
        let mut time_buffer = [0u16; 64];
        let date_len = GetDateFormatEx(
            std::ptr::null(),
            DATE_SHORTDATE,
            &time,
            std::ptr::null(),
            date_buffer.as_mut_ptr(),
            date_buffer.len() as i32,
            std::ptr::null(),
        );
        let time_len = GetTimeFormatEx(
            std::ptr::null(),
            TIME_NOSECONDS,
            &time,
            std::ptr::null(),
            time_buffer.as_mut_ptr(),
            time_buffer.len() as i32,
        );
        if date_len <= 0
            || time_len <= 0
            || date_len as usize > date_buffer.len()
            || time_len as usize > time_buffer.len()
        {
            return value.to_string();
        }

        let date = String::from_utf16_lossy(&date_buffer[..date_len as usize - 1]);
        let clock = String::from_utf16_lossy(&time_buffer[..time_len as usize - 1]);
        format!("{date} {clock}")
    }
}

fn parse_datetime(value: &str) -> Option<SYSTEMTIME> {
    let parts: Vec<u32> = value
        .split(['-', ' ', ':'])
        .filter_map(|part| part.parse::<u32>().ok())
        .collect();
    if parts.len() < 6 {
        return None;
    }

    Some(SYSTEMTIME {
        wYear: u16::try_from(parts[0]).ok()?,
        wMonth: u16::try_from(parts[1]).ok()?,
        wDay: u16::try_from(parts[2]).ok()?,
        wHour: u16::try_from(parts[3]).ok()?,
        wMinute: u16::try_from(parts[4]).ok()?,
        wSecond: u16::try_from(parts[5]).ok()?,
        ..Default::default()
    })
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_datetime_is_passed_through() {
        assert_eq!(format_local_datetime("not a date"), "not a date");
    }

    #[test]
    fn valid_datetime_uses_windows_formatting() {
        let formatted = format_local_datetime("2026-11-28 14:30:00");
        println!("formatted datetime: {formatted}");
        assert!(!formatted.is_empty());
    }
}
