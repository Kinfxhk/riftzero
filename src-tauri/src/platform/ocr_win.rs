use crate::i18n::tr;
use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, ClientToScreen, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, GetDC, GetMonitorInfoW, HALFTONE,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow, ReleaseDC, SRCCOPY, SelectObject,
    SetBrushOrgEx, SetStretchBltMode, StretchBlt,
};
fn capture_center_band_bgra(light: bool) -> Result<(Vec<u8>, i32, i32), String> {
    let vr = game_rect(false).ok_or(tr("找不到執行中的遊戲視窗（或已最小化）"))?;
    let vw = vr.right - vr.left;
    let vh = vr.bottom - vr.top;
    if vw <= 0 || vh <= 0 {
        return Err(tr("無法取得遊戲視窗解析度").into());
    }

    // OCR centres and the crown plates must use the same horizontal reference.
    let band_w = crate::desktop::compute_augment_layout(
        crate::desktop::Viewport {
            x: 0,
            y: 0,
            w: vw as u32,
            h: vh as u32,
        },
        1.,
        1.,
    )
    .w as i32;
    let src_x = vr.left + ((vw - band_w) / 2).max(0);
    let src_y = vr.top + (vh as f32 * 0.16) as i32;
    let src_w = band_w.max(320).min(vw);
    let src_h = ((vh as f32 * if light { 0.42 } else { 0.52 }) as i32)
        .max(200)
        .min((vh - (src_y - vr.top)).max(1));

    let scale = if src_w > 1600 {
        1600.0 / src_w as f32
    } else {
        1.0
    };
    let dst_w = ((src_w as f32 * scale) as i32).max(640);
    let dst_h = ((src_h as f32 * scale) as i32).max(280);

    capture_bgra(src_x, src_y, src_w, src_h, dst_w, dst_h)
}

pub fn sample_minimap_relics(
    rect: crate::desktop::HudLayout,
    coords: &[(f64, f64); 6],
    tea: bool,
) -> Option<[crate::timers::RelicSample; 6]> {
    let game = game_rect(true)?;
    if rect.x < game.left
        || rect.y < game.top
        || rect.x + rect.w as i32 > game.right
        || rect.y + rect.h as i32 > game.bottom
    {
        return None;
    }
    let (buf, _, _) = capture_bgra(rect.x, rect.y, rect.w as i32, rect.h as i32, 256, 256).ok()?;
    crate::timers::sample_bgra(&buf, coords, tea)
}

fn capture_bgra(
    src_x: i32,
    src_y: i32,
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> Result<(Vec<u8>, i32, i32), String> {
    unsafe {
        let hdc_screen = GetDC(std::ptr::null_mut());
        if hdc_screen.is_null() {
            return Err(tr("GetDC 失敗").into());
        }
        let hdc_mem = CreateCompatibleDC(hdc_screen);
        if hdc_mem.is_null() {
            ReleaseDC(std::ptr::null_mut(), hdc_screen);
            return Err(tr("CreateCompatibleDC 失敗").into());
        }

        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = dst_w;
        bi.bmiHeader.biHeight = -dst_h; // top-down BGRA
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB;

        let mut bits_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        let hbm = CreateDIBSection(
            hdc_mem,
            &bi,
            DIB_RGB_COLORS,
            &mut bits_ptr,
            std::ptr::null_mut(),
            0,
        );
        if hbm.is_null() || bits_ptr.is_null() {
            if !hbm.is_null() {
                DeleteObject(hbm);
            }
            DeleteDC(hdc_mem);
            ReleaseDC(std::ptr::null_mut(), hdc_screen);
            return Err(tr("CreateDIBSection 失敗").into());
        }

        let old = SelectObject(hdc_mem, hbm);
        SetStretchBltMode(hdc_mem, HALFTONE);
        SetBrushOrgEx(hdc_mem, 0, 0, std::ptr::null_mut());
        let ok = StretchBlt(
            hdc_mem, 0, 0, dst_w, dst_h, hdc_screen, src_x, src_y, src_w, src_h, SRCCOPY,
        );
        let _ = GdiFlush();

        let byte_len = (dst_w * dst_h * 4) as usize;
        let mut buf = vec![0u8; byte_len];
        if ok != 0 {
            std::ptr::copy_nonoverlapping(bits_ptr as *const u8, buf.as_mut_ptr(), byte_len);
        }

        SelectObject(hdc_mem, old);
        DeleteObject(hbm);
        DeleteDC(hdc_mem);
        ReleaseDC(std::ptr::null_mut(), hdc_screen);

        if ok == 0 {
            return Err(tr("螢幕擷取失敗").into());
        }

        let mut any_non_black = false;
        let step = (byte_len / 4 / 512).max(1) * 4;
        let mut idx = 0;
        while idx + 2 < byte_len {
            if buf[idx] > 3 || buf[idx + 1] > 3 || buf[idx + 2] > 3 {
                any_non_black = true;
                break;
            }
            idx += step;
        }
        if !any_non_black {
            return Err(tr("偵測到獨佔全螢幕，請切換為「無邊框視窗」").into());
        }

        Ok((buf, dst_w, dst_h))
    }
}

use super::matcher::{Word, cluster};
use serde_json::Value;
use std::ptr::null;
use windows::{
    Globalization::Language,
    Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Storage::Streams::DataWriter,
    Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize},
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn game_rect(require_foreground: bool) -> Option<RECT> {
    unsafe {
        let cls: Vec<_> = "RiotWindowClass\0".encode_utf16().collect();
        let win = FindWindowW(cls.as_ptr(), null());
        if win.is_null() || IsIconic(win) != 0 {
            return None;
        }
        if require_foreground && GetForegroundWindow() != win {
            return None;
        }
        // Prefer exact game client rect so windowed & borderless modes on any monitor align accurately.
        let mut cr: RECT = std::mem::zeroed();
        if GetClientRect(win, &mut cr) != 0
            && (cr.right - cr.left) >= 320
            && (cr.bottom - cr.top) >= 200
        {
            let mut tl = POINT {
                x: cr.left,
                y: cr.top,
            };
            let mut br = POINT {
                x: cr.right,
                y: cr.bottom,
            };
            if ClientToScreen(win, &mut tl) != 0 && ClientToScreen(win, &mut br) != 0 {
                return Some(RECT {
                    left: tl.x,
                    top: tl.y,
                    right: br.x,
                    bottom: br.y,
                });
            }
        }
        let monitor = MonitorFromWindow(win, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return None;
        }
        Some(info.rcMonitor)
    }
}

pub fn viewport() -> Option<(i32, i32, u32, u32)> {
    game_rect(false).map(|r| {
        (
            r.left,
            r.top,
            (r.right - r.left).max(0) as u32,
            (r.bottom - r.top).max(0) as u32,
        )
    })
}

/// Excludes overlay windows from OS screen capture so OCR never reads RiftZero's own HUD.
/// Never mutates WS_EX_LAYERED/WS_EX_TRANSPARENT behind Tauri/WebView2 (`set_ignore_cursor_events` owns click-through).
pub fn protect(w: &tauri::WebviewWindow) -> bool {
    if w.label() == "main" {
        return true;
    }
    let Ok(h) = w.hwnd() else { return false };
    unsafe { SetWindowDisplayAffinity(h.0 as _, WDA_EXCLUDEFROMCAPTURE) != 0 }
}

struct Com(bool);
impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() }
        }
    }
}
fn init() -> Com {
    Com(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() })
}
fn create_engines(preferred_locale: crate::i18n::Locale) -> Vec<(&'static str, OcrEngine)> {
    let mut tags = crate::i18n::Locale::ALL.map(|l| l.tag());
    tags.sort_by_key(|tag| *tag != preferred_locale.tag());
    tags.into_iter()
        .filter_map(|tag| {
            let lang = Language::CreateLanguage(&tag.into()).ok()?;
            if !OcrEngine::IsLanguageSupported(&lang).ok()? {
                return None;
            }
            Some((tag, OcrEngine::TryCreateFromLanguage(&lang).ok()?))
        })
        .collect()
}
pub fn diagnostic(locale: crate::i18n::Locale) -> String {
    let _com = init();
    let engines = create_engines(locale);
    let labels = engines.iter().map(|x| x.0).collect::<Vec<_>>();
    if !labels.contains(&locale.tag()) {
        format!(
            "{} · Add-WindowsCapability -Online -Name Language.OCR~~~{}~0.0.1.0",
            locale.translate("缺少 Windows OCR 語言包，請參閱設定"),
            locale.tag()
        )
    } else {
        labels.join(" / ")
    }
}
fn recognize(
    engine: &OcrEngine,
    bmp: &SoftwareBitmap,
    w: i32,
    h: i32,
) -> windows::core::Result<Vec<Word>> {
    let lines = engine.RecognizeAsync(bmp)?.join()?.Lines()?;
    let mut out = vec![];
    for i in 0..lines.Size()? {
        let words = lines.GetAt(i)?.Words()?;
        for j in 0..words.Size()? {
            let word = words.GetAt(j)?;
            let r = word.BoundingRect()?;
            out.push(Word {
                text: word.Text()?.to_string_lossy(),
                x: (r.X + r.Width / 2.) / w as f32,
                y: (r.Y + r.Height / 2.) / h as f32,
                h: r.Height / h as f32,
            });
        }
    }
    Ok(out)
}
pub fn scan(db: &Value, light: bool) -> Result<Value, String> {
    let (bytes, w, h) = capture_center_band_bgra(light)?;
    let _com = init();
    let engines = create_engines(crate::i18n::Locale::parse(crate::data::s(&db["locale"])));
    if engines.is_empty() {
        return Err(tr("缺少 Windows OCR 語言包，請參閱設定").into());
    }
    let err = |e: windows::core::Error| e.to_string();
    let writer = DataWriter::new().map_err(err)?;
    writer.WriteBytes(&bytes).map_err(err)?;
    let buf = writer.DetachBuffer().map_err(err)?;
    let bmp = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
        &buf,
        BitmapPixelFormat::Bgra8,
        w,
        h,
        BitmapAlphaMode::Ignore,
    )
    .map_err(err)?;
    let mut best = Value::Null;
    let mut count = 0;
    for (_, engine) in &engines {
        let matched = cluster(&recognize(engine, &bmp, w, h).map_err(err)?, db);
        let hits = crate::data::ids(&matched["offer"]).len();
        if hits > count {
            count = hits;
            best = matched
        }
        if count >= 3 {
            break;
        }
    }
    Ok(best)
}
