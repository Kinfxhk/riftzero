use crate::i18n::tr;
#[cfg(any(windows, test))]
mod matcher;
#[cfg(windows)]
mod ocr_win;
#[cfg(windows)]
pub use ocr_win::*;
#[cfg(not(windows))]
pub fn sample_minimap_relics(
    _: crate::desktop::HudLayout,
    _: &[(f64, f64); 6],
    _: bool,
) -> Option<[crate::timers::RelicSample; 6]> {
    None
}
#[cfg(not(windows))]
pub fn diagnostic(locale: crate::i18n::Locale) -> String {
    locale.translate("Windows 專用 · 可使用模擬預覽").into()
}
#[cfg(not(windows))]
pub fn scan(_: &serde_json::Value, _: bool) -> Result<serde_json::Value, String> {
    Err(tr("僅 Windows 支援螢幕辨識").into())
}
#[cfg(not(windows))]
pub fn viewport() -> Option<(i32, i32, u32, u32)> {
    None
}
#[cfg(not(windows))]
pub fn protect(_: &tauri::WebviewWindow) -> bool {
    true
}

#[cfg(any(windows, test))]
pub fn autostart_command(exe: &std::path::Path) -> String {
    let raw = exe.to_string_lossy();
    let clean = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    format!("\"{clean}\" --autostart")
}

#[cfg(not(windows))]
pub fn sync_autostart(_enabled: bool) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
pub fn sync_autostart(enabled: bool) -> Result<(), String> {
    use windows_sys::Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
        System::Registry::{
            HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, RegCloseKey, RegDeleteValueW,
            RegOpenKeyExW, RegSetValueExW,
        },
    };
    struct Key(HKEY);
    impl Drop for Key {
        fn drop(&mut self) {
            unsafe {
                RegCloseKey(self.0);
            }
        }
    }
    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run\0"
        .encode_utf16()
        .collect();
    let name: Vec<u16> = "RiftZero\0".encode_utf16().collect();
    let mut raw: HKEY = std::ptr::null_mut();
    let open = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut raw,
        )
    };
    if open != ERROR_SUCCESS {
        return Err(tr("無法設定開機自動啟動").into());
    }
    let key = Key(raw);
    if enabled {
        let exe = std::env::current_exe().map_err(|_| tr("無法取得執行檔路徑").to_string())?;
        let mut wide: Vec<u16> = autostart_command(&exe).encode_utf16().collect();
        wide.push(0);
        let bytes_len = (wide.len() * 2) as u32;
        let status = unsafe {
            RegSetValueExW(
                key.0,
                name.as_ptr(),
                0,
                REG_SZ,
                wide.as_ptr() as *const u8,
                bytes_len,
            )
        };
        if status != ERROR_SUCCESS {
            return Err(tr("無法設定開機自動啟動").into());
        }
    } else {
        let status = unsafe { RegDeleteValueW(key.0, name.as_ptr()) };
        if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
            return Err(tr("無法取消開機自動啟動").into());
        }
    }
    Ok(())
}

// The Tauri single-instance plugin normally focuses the existing window. Its Windows
// fallback can continue on ACCESS_DENIED, so also guard startup across integrity levels.
#[cfg(windows)]
pub struct Instance(*mut std::ffi::c_void);
#[cfg(windows)]
impl Instance {
    pub fn claim() -> anyhow::Result<Self> {
        use windows_sys::Win32::{
            Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
            System::Threading::CreateMutexW,
        };
        let name: Vec<u16> = "Local\\app.riftzero.aram.guard\0".encode_utf16().collect();
        let raw = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        if raw.is_null() {
            return Err(std::io::Error::last_os_error().into());
        }
        let guard = Self(raw);
        anyhow::ensure!(
            unsafe { GetLastError() } != ERROR_ALREADY_EXISTS,
            tr("RiftZero 已在執行")
        );
        Ok(guard)
    }
}
#[cfg(windows)]
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}
