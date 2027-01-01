use crate::{
    App, Shared,
    data::*,
    platform::{self, ScanSource},
    store::Config,
};
use serde_json::json;
use std::sync::atomic::Ordering;
use tauri::{Emitter, Manager, PhysicalPosition, PhysicalSize};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
pub fn start_scan(app: &App, source: ScanSource) {
    let light = source == ScanSource::Auto;
    let st = app.state::<Shared>();
    if st.demo.load(Ordering::Acquire) || st.scanning.swap(true, Ordering::AcqRel) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let st = app.state::<Shared>();
        let frame = st.frame.read().await.clone();
        if frame["phase"] == "live" && frame["mode"] == "mayhem" {
            let db = st.db.read().await.clone();
            let found =
                tauri::async_runtime::spawn_blocking(move || platform::scan(&db, source)).await;
            if frame["generation"] == st.frame.read().await["generation"]
                && !st.demo.load(Ordering::Acquire)
            {
                let result = match found {
                    Ok(Ok(x)) => x,
                    Ok(Err(e)) => json!({"error":e}),
                    Err(e) => json!({"error":e.to_string()}),
                };
                let _ = app.emit_to(
                    "main",
                    "scan",
                    json!({"result":result,"auto":light,"generation":frame["generation"]}),
                );
            }
        } else if !light {
            let _ = app.emit_to("main", "notice", "請在海克斯大亂鬥對戰中掃描");
        }
        st.scanning.store(false, Ordering::Release);
    });
}
#[tauri::command]
pub fn scan(app: App, light: bool) {
    start_scan(
        &app,
        if light {
            ScanSource::Auto
        } else {
            ScanSource::Button
        },
    )
}
fn bind(app: &App, key: &str, event: &'static str) -> Result<(), String> {
    let chord = key.parse::<Shortcut>().map_err(|e| e.to_string())?;
    app.global_shortcut()
        .on_shortcut(chord, move |app, _, ev| {
            if ev.state() == ShortcutState::Pressed {
                if event == "scan" {
                    start_scan(app, ScanSource::Hotkey)
                } else {
                    if event == "guide" {
                        crate::show(app);
                    }
                    let _ = app.emit_to("main", "key", event);
                }
            }
        })
        .map_err(|e| format!("{key} · {e}"))
}
pub fn base_keys(app: &App, c: &Config) -> Vec<String> {
    let mut warnings = Vec::new();
    for (key, ev) in [
        (&c.scan_key, "scan"),
        (&c.hud_key, "shop"),
        (&c.guide_key, "guide"),
    ] {
        if let Err(e) = bind(app, key, ev) {
            warnings.push(e);
        }
    }
    warnings
}
const CONFIRM: [(&str, &str); 4] = [
    ("Alt+1", "1"),
    ("Alt+2", "2"),
    ("Alt+3", "3"),
    ("Alt+4", "4"),
];
pub fn offer_keys(app: &App, key: &str, old: usize, new: usize) {
    if old == new {
        return;
    }
    let g = app.global_shortcut();
    if old > 0 {
        for (k, _) in CONFIRM
            .iter()
            .take(old)
            .copied()
            .chain([("Alt+Escape", "dismiss"), (key, "interactive")])
        {
            let _ = g.unregister(k);
        }
    }
    if new > 0 {
        for (k, e) in CONFIRM
            .iter()
            .take(new)
            .copied()
            .chain([("Alt+Escape", "dismiss"), (key, "interactive")])
        {
            if let Err(msg) = bind(app, k, e) {
                let _ = app.emit_to("main", "notice", msg);
            }
        }
    }
}
#[tauri::command]
pub async fn hud(app: App, label: String, payload: V, interactive: bool) -> Result<(), String> {
    let st = app.state::<Shared>();
    let is_cards = label == "overlay-augment";
    if !is_cards && label != "overlay-shop" {
        return Err("未知視窗".into());
    }
    let win = app.get_webview_window(&label).ok_or("找不到浮窗")?;
    let mut hud = st.hud.lock().await;
    if is_cards {
        let count = list(&payload["cards"]).len().min(4);
        let old = st.count.swap(count, Ordering::AcqRel);
        offer_keys(&app, &st.config.read().await.interact_key, old, count);
    }
    let old = &hud[&label];
    let was_hidden = old.is_null();
    if payload.is_null() {
        hud[&label] = V::Null;
        hud[format!("{label}_rect")] = V::Null;
        let _ = win.set_ignore_cursor_events(true);
        return win.hide().map_err(|e| e.to_string());
    }
    let view = platform::viewport().or_else(|| {
        win.primary_monitor().ok().flatten().map(|m| {
            (
                m.position().x,
                m.position().y,
                m.size().width,
                m.size().height,
            )
        })
    });
    let rect_key = format!("{label}_rect");
    let rect_val = view
        .map(|(x, y, w, h)| json!([x, y, w, h]))
        .unwrap_or(V::Null);
    let rect_changed = hud[&rect_key] != rect_val;
    if !is_cards && old == &payload && !rect_changed {
        return Ok(());
    }
    let pass = !is_cards || !interactive;
    let _ = win.set_ignore_cursor_events(pass);
    if (was_hidden || is_cards || rect_changed)
        && let Some((x, y, w, h)) = view
    {
        if is_cards {
            // Align directly above the in-game card titles in the game client rect.
            let width = ((h as f64 * 1.18).min(w as f64)).max(320.) as u32;
            let height = ((h as f64 * 0.18).clamp(136., 270.)) as u32;
            let dx = (w.saturating_sub(width)) / 2;
            let dy = (h as f64 * 0.13) as i32;
            let _ = win.set_position(PhysicalPosition::new(x + dx as i32, y + dy));
            let _ = win.set_size(PhysicalSize::new(width, height));
        } else {
            // Move first so scale_factor reflects the game monitor on mixed-DPI setups.
            let init_x = x + ((w as f64 * 0.012).clamp(12., 36.)) as i32;
            let init_y = y + (h as f64 * 0.22) as i32;
            let _ = win.set_position(PhysicalPosition::new(init_x, init_y));
            let scale = win.scale_factor().unwrap_or(1.).clamp(1., 3.);
            let width = ((344. * scale).min(w as f64 * 0.34)).max(280.) as u32;
            let height = ((390. * scale).min(h as f64 * 0.62)).max(280.) as u32;
            let _ = win.set_size(PhysicalSize::new(width, height));
        }
        hud[&rect_key] = rect_val;
    }
    hud[&label] = payload.clone();
    app.emit_to(label.as_str(), label.as_str(), payload)
        .map_err(|e| e.to_string())?;
    if was_hidden {
        win.show().map_err(|e| e.to_string())?;
        let ok = platform::protect(&win);
        st.capture_safe.store(ok, Ordering::Release);
    }
    Ok(())
}
#[tauri::command]
pub async fn read_hud(
    win: tauri::WebviewWindow,
    state: tauri::State<'_, Shared>,
) -> Result<V, String> {
    Ok(state.hud.lock().await[win.label()].clone())
}
#[tauri::command]
pub fn key(app: App, event: String) {
    let _ = app.emit_to("main", "key", event);
}
