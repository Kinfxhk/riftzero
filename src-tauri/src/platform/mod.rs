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
    _: &[(f64, f64); 4],
) -> Option<[crate::timers::RelicSample; 4]> {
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
