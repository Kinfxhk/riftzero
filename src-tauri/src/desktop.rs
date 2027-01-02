use crate::i18n::tr;
use crate::{App, Shared, data::*, platform, store::Config};
use serde_json::json;
use std::sync::atomic::Ordering;
use tauri::{Emitter, Manager, PhysicalPosition, PhysicalSize};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct HudLayout {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub css_w: f64,
    pub css_h: f64,
    pub ui_scale: f64,
    pub compact: bool,
}

impl HudLayout {
    fn physical(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self {
            x,
            y,
            w,
            h,
            css_w: w.into(),
            css_h: h.into(),
            ui_scale: 1.,
            compact: false,
        }
    }

    // DPI changes only logical units. The game coordinates stay physical.
    fn at_dpi(mut self, dpi: f64, shop: Option<(bool, bool)>) -> Self {
        self.css_w = self.w as f64 / dpi;
        self.css_h = self.h as f64 / dpi;
        self.ui_scale = match shop {
            None => (self.css_h / 166.).clamp(0.72, 2.05),
            Some((collapsed, bottom)) => {
                let (w, h) = match (collapsed, bottom) {
                    (true, true) => (232., 46.),
                    (true, false) => (232., 48.),
                    (false, true) => (252., 190.),
                    (false, false) => (316., 224.),
                };
                (self.css_w / w).min(self.css_h / h)
            }
        };
        self.compact = match shop {
            None => self.css_h < 128. || self.css_w < 960.,
            Some(_) => self.ui_scale < 0.85,
        };
        self
    }
}

pub fn compute_loading_layout(v: Viewport, dpi: f64, scale: f64) -> HudLayout {
    let vh = f64::from(v.h);
    let vw = f64::from(v.w);
    let w = (vh * 0.68 * 16. / 9.).min(vw * 0.72).round() as u32;
    let h = (vh * (0.105 * scale).clamp(0.095, 0.115)).round() as u32;
    let mut layout = HudLayout::physical(
        v.x + ((v.w - w) / 2) as i32,
        v.y + ((v.h - h) / 2) as i32,
        w,
        h,
    )
    .at_dpi(dpi, None);
    layout.ui_scale = (layout.css_h / 112.).min(layout.css_w / 1180.);
    layout.compact = layout.css_h < 90.;
    layout
}
pub fn compute_augment_layout(v: Viewport, dpi: f64, scale: f64) -> HudLayout {
    let (vw, vh) = (v.w as f64, v.h as f64);
    let w = (vh * 1.16).min(vw * 0.96).max(320.).round() as u32;
    let (top, height) = if v.h <= 800 {
        (0.012, 0.160)
    } else {
        (0.016, 0.154)
    };
    // Round the safe limits inward, even at the largest user setting.
    let dy = (vh * top).ceil() as u32;
    let target = (height * scale.clamp(0.85, 1.15)).clamp(0.132, 0.162);
    let h = ((vh * target).round() as u32).min(((vh * 0.174).floor() as u32).saturating_sub(dy));
    let w = w.min(v.w);
    HudLayout::physical(v.x + ((v.w - w) / 2) as i32, v.y + dy as i32, w, h).at_dpi(dpi, None)
}

pub fn compute_minimap_layout(
    v: Viewport,
    dpi: f64,
    minimap_scale: f64,
    flip_left: bool,
) -> HudLayout {
    let (vw, vh) = (v.w as f64, v.h as f64);
    let margin = (vh * 0.0115).round();
    let ratio = 0.190 + 0.052 * minimap_scale.clamp(0., 3.5);
    let side = (vh * ratio.clamp(0.16, 0.48)).min(vw * 0.38).round();
    let x = if flip_left {
        margin
    } else {
        vw - margin - side
    };
    HudLayout::physical(
        v.x + x as i32,
        v.y + (vh - margin - side) as i32,
        side as u32,
        side as u32,
    )
    .at_dpi(dpi, None)
}

pub fn compute_shop_layout(
    v: Viewport,
    dpi: f64,
    scale: f64,
    anchor: &str,
    collapsed: bool,
) -> HudLayout {
    // Reserve the largest map until live preferences are available.
    shop_with_map(v, dpi, scale, anchor, collapsed, 3.5)
}

fn bottom_gap(v: Viewport, dpi: f64, map_scale: f64) -> (f64, f64) {
    let (vw, vh) = (v.w as f64, v.h as f64);
    let left = (vw * 0.5 + vh * 0.352).ceil();
    let map = compute_minimap_layout(v, dpi, map_scale, false);
    let right = ((map.x - v.x) as f64 - (vh * 0.006).ceil()).min((vw - vh * 0.304).floor());
    (left, right - left)
}
fn effective_anchor(v: Viewport, dpi: f64, map_scale: f64, anchor: &str) -> &str {
    if anchor == "bottom_hud" && bottom_gap(v, dpi, map_scale).1 < 96. {
        "top_left"
    } else {
        anchor
    }
}

fn shop_with_map(
    v: Viewport,
    dpi: f64,
    scale: f64,
    anchor: &str,
    collapsed: bool,
    map_scale: f64,
) -> HudLayout {
    let (vw, vh) = (v.w as f64, v.h as f64);
    let s = vh / 1080. * scale.clamp(0.85, 1.15);
    if anchor == "bottom_left" {
        // Bottom-left pocket beside the Mayhem augment slots / champion portrait (ideal when chat is off).
        let margin = (vw * 0.008).ceil();
        let max_w = (vw * 0.5 - vh * 0.565 - margin).floor().max(150.);
        let bottom_pad = (vh * 0.010).ceil();
        let (mut w, mut h) = if collapsed {
            (
                (232. * s).round().max(168.).min(max_w),
                (48. * s).round().max(36.).min((vh * 0.068).floor()),
            )
        } else {
            (
                (316. * s).round().max(216.).min(max_w),
                (224. * s).round().max(154.).min((vh * 0.25).floor()),
            )
        };
        w = w.min(max_w).max(0.);
        if collapsed && w > 0. {
            h = h.min((vw * vh * 0.01 / w).ceil() - 1.);
        }
        let dy = (vh - bottom_pad - h).max((vh * 0.74).ceil());
        return HudLayout::physical(v.x + margin as i32, v.y + dy as i32, w as u32, h as u32)
            .at_dpi(dpi, Some((collapsed, false)));
    }
    if anchor == "bottom_hud" {
        // Pocket between the bottom-center item/gold HUD and bottom-right minimap controls.
        let (gap_left, gap_w) = bottom_gap(v, dpi, map_scale);
        if gap_w < 96. {
            return compute_shop_layout(v, dpi, scale, "top_left", collapsed);
        }
        let bottom_pad = (vh * 0.010).ceil();
        let (mut w, mut h) = if collapsed {
            (
                (232. * s).round().max(156.).min(gap_w),
                (46. * s).round().max(34.).min((vh * 0.062).floor()),
            )
        } else {
            (
                (248. * s).round().max(162.).min(gap_w),
                (182. * s).round().max(120.).min((vh * 0.21).floor()),
            )
        };
        w = w.min(gap_w).max(0.);
        if collapsed && w > 0. {
            h = h.min((vw * vh * 0.01 / w).ceil() - 1.);
        }
        // Center on 16:9; on ultrawide, dock right beside the item/gold bar for minimal eye travel.
        let dx = if gap_w > w * 1.6 {
            gap_left + (vh * 0.012).round()
        } else {
            gap_left + ((gap_w - w) / 2.).floor()
        };
        let dy = (vh - bottom_pad - h).max((vh * 0.77).ceil());
        return HudLayout::physical(v.x + dx as i32, v.y + dy as i32, w as u32, h as u32)
            .at_dpi(dpi, Some((collapsed, true)));
    }
    let margin = (vw * 0.008).ceil();
    let (w, h) = if collapsed {
        (
            (232. * s).round().max(184.).min((vw * 0.21).floor()),
            (48. * s).round().max(40.).min((vh * 0.068).floor()),
        )
    } else {
        (
            (316. * s).round().max(248.).min((vw * 0.225).floor()),
            (224. * s).round().max(178.).min((vh * 0.30).floor()),
        )
    };
    // Keep narrow windowed games inside the gutter too.
    let w = w.min((vw * 0.23).floor() - margin).max(0.);
    let h = if collapsed && w > 0. {
        h.min((vw * vh * 0.01 / w).ceil() - 1.)
    } else {
        h
    };
    let dx = if anchor == "top_right" {
        vw - w - margin
    } else {
        margin
    };
    let dy = if anchor == "mid_left" {
        (vh * 0.24).round().min((vh * 0.56).floor() - h)
    } else {
        (vh * 0.105).ceil()
    };
    HudLayout::physical(v.x + dx as i32, v.y + dy as i32, w as u32, h as u32)
        .at_dpi(dpi, Some((collapsed, false)))
}

pub fn fit_main_window(work_w: f64, work_h: f64) -> (f64, f64) {
    if work_w <= 1320. || work_h <= 740. {
        return (
            (work_w - 24.).clamp(880., 1220.),
            (work_h - 20.).clamp(580., 656.),
        );
    }
    let (w, h, pad) = if work_w <= 2000. {
        (1280., 820., 24.)
    } else if work_w <= 2700. {
        (1520., 960., 24.)
    } else {
        (1760., 1080., 32.)
    };
    ((work_w - pad).min(w), (work_h - pad).min(h))
}

pub fn start_scan(app: &App, light: bool) {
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
                tauri::async_runtime::spawn_blocking(move || platform::scan(&db, light)).await;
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
            let _ = app.emit_to("main", "notice", tr("請在海克斯大亂鬥對戰中掃描"));
        }
        st.scanning.store(false, Ordering::Release);
    });
}
#[tauri::command]
pub fn scan(app: App, light: bool) {
    start_scan(&app, light)
}
fn bind(app: &App, key: &str, event: &'static str) -> Result<(), String> {
    let chord = key.parse::<Shortcut>().map_err(|e| e.to_string())?;
    app.global_shortcut()
        .on_shortcut(chord, move |app, _, ev| {
            if ev.state() == ShortcutState::Pressed {
                if event == "scan" {
                    start_scan(app, false)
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
    let is_map = label == "overlay-minimap";
    let loading = label == "overlay-loading";
    if !loading && !is_cards && !is_map && label != "overlay-shop" {
        return Err(tr("未知視窗").into());
    }
    let win = app.get_webview_window(&label).ok_or(tr("找不到浮窗"))?;
    let mut hud = st.hud.lock().await;
    // An in-flight webview update may arrive after the spawn boundary.
    // Revalidate against the current native frame before showing a window.
    let payload = if !payload.is_null() && !st.demo.load(Ordering::Acquire) {
        let current = st.frame.read().await;
        if current["phase"] != "live" || loading != (current["loading"] == true) {
            V::Null
        } else {
            payload
        }
    } else {
        payload
    };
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
    let (x, y, w, h) = view.ok_or(tr("無法取得螢幕範圍"))?;
    let viewport = Viewport { x, y, w, h };
    let cfg = st.config.read().await.clone();
    let collapsed = !is_cards && payload["collapsed"] == true;
    let map = if is_map {
        &payload
    } else {
        &payload["minimap"]
    };
    let flip = map["flipLeft"] == true;
    let map_scale = map["minimapScale"].as_f64().unwrap_or(1.);
    let anchor = if flip && cfg.overlay_anchor == "bottom_left" {
        "bottom_hud"
    } else {
        cfg.overlay_anchor.as_str()
    };
    let mut dpi = win.scale_factor().unwrap_or(1.);
    let anchor = if is_cards || is_map || loading {
        anchor
    } else {
        effective_anchor(viewport, dpi, if flip { 1. } else { map_scale }, anchor)
    };
    let scale = cfg.overlay_scale;
    let rect_key = format!("{label}_rect");
    let rect = json!([x, y, w, h, collapsed, anchor, scale, map_scale, flip]);
    let previous = &hud[&rect_key];
    let changed = was_hidden || previous["rect"] != rect || previous["dpi"] != dpi;
    let mut layout = if loading {
        compute_loading_layout(viewport, dpi, scale)
    } else if is_cards {
        compute_augment_layout(viewport, dpi, scale)
    } else if is_map {
        compute_minimap_layout(viewport, dpi, map_scale, flip)
    } else {
        shop_with_map(
            viewport,
            dpi,
            scale,
            anchor,
            collapsed,
            if flip { 1. } else { map_scale },
        )
    };
    if changed {
        // Move first: WebView2 adopts the destination monitor's DPI on move.
        win.set_position(PhysicalPosition::new(layout.x, layout.y))
            .map_err(|e| e.to_string())?;
        dpi = win.scale_factor().unwrap_or(dpi);
        layout = if loading {
            compute_loading_layout(viewport, dpi, scale)
        } else {
            layout.at_dpi(
                dpi,
                (!is_cards && !is_map).then_some((collapsed, anchor == "bottom_hud")),
            )
        };
        win.set_size(PhysicalSize::new(layout.w, layout.h))
            .map_err(|e| e.to_string())?;
    }
    let mut payload = payload;
    payload["hudMeta"] = json!({
        "uiScale":layout.ui_scale, "compact":layout.compact,
        "opacity":cfg.overlay_opacity.clamp(0.75,1.), "anchor":anchor, "collapsed":collapsed,
    });
    if !changed && old == &payload {
        return Ok(());
    }
    win.set_ignore_cursor_events(!is_cards || !interactive)
        .map_err(|e| e.to_string())?;
    app.emit_to(label.as_str(), label.as_str(), &payload)
        .map_err(|e| e.to_string())?;
    if was_hidden {
        win.show().map_err(|e| e.to_string())?;
        let ok = platform::protect(&win);
        st.capture_safe.store(ok, Ordering::Release);
    }
    hud[rect_key] = json!({"rect":rect,"dpi":dpi});
    hud[&label] = payload;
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

#[cfg(test)]
mod tests {
    use super::*;

    const MATRIX: [(u32, u32, f64); 12] = [
        (1280, 720, 1.),
        (1280, 720, 1.25),
        (1920, 1080, 1.),
        (1920, 1080, 1.25),
        (1920, 1080, 1.5),
        (2560, 1440, 1.),
        (2560, 1440, 1.25),
        (2560, 1440, 1.5),
        (3840, 2160, 1.),
        (3840, 2160, 1.5),
        (3840, 2160, 2.),
        (3440, 1440, 1.),
    ];
    #[test]
    fn loading_seam_across_monitors() {
        for (w, h, dpi) in MATRIX {
            let v = Viewport {
                x: -3840,
                y: 230,
                w,
                h,
            };
            for scale in [0.85, 1., 1.15] {
                let r = compute_loading_layout(v, dpi, scale);
                assert!((2 * (r.x - v.x) + r.w as i32 - w as i32).abs() <= 1);
                assert!((2 * (r.y - v.y) + r.h as i32 - h as i32).abs() <= 1);
                assert!((0.094..=0.116).contains(&(r.h as f64 / h as f64)));
                assert!(r.w as f64 <= w as f64 * 0.72 + 0.5);
                assert_eq!(r.css_w, r.w as f64 / dpi);
                assert!(
                    112. * r.ui_scale <= r.css_h + 0.001 && 1180. * r.ui_scale <= r.css_w + 0.001
                );
            }
        }
    }
    #[test]
    fn minimap_and_shop_do_not_intersect() {
        for (w, h, dpi) in MATRIX {
            let v = Viewport {
                x: -3840,
                y: -300,
                w,
                h,
            };
            for scale in [0., 0.5, 0.85, 1., 2., 3., 3.5] {
                for left in [false, true] {
                    let m = compute_minimap_layout(v, dpi, scale, left);
                    assert_eq!(m.w, m.h);
                    assert_eq!(m.css_w, m.w as f64 / dpi);
                    assert_eq!(m.w, (h as f64 * (0.190 + 0.052 * scale)).round() as u32);
                    let margin = (h as f64 * 0.0115).round() as i32;
                    assert_eq!(m.y + m.h as i32, v.y + h as i32 - margin);
                    assert_eq!(
                        m.x - v.x,
                        if left {
                            margin
                        } else {
                            (w - m.w) as i32 - margin
                        }
                    );
                    for size in [0.85, 1., 1.15] {
                        for collapsed in [false, true] {
                            for shop in [
                                compute_shop_layout(v, dpi, size, "bottom_hud", collapsed),
                                shop_with_map(
                                    v,
                                    dpi,
                                    size,
                                    "bottom_hud",
                                    collapsed,
                                    if left { 1. } else { scale },
                                ),
                            ] {
                                assert!(
                                    shop.x + shop.w as i32 <= m.x || m.x + m.w as i32 <= shop.x,
                                    "{m:?} {shop:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn crown_strip() {
        for (w, h, dpi) in MATRIX {
            let v = Viewport {
                x: -3840,
                y: -300,
                w,
                h,
            };
            for scale in [0.85, 1., 1.15] {
                let a = compute_augment_layout(v, dpi, scale);
                let top = (a.y - v.y) as f64;
                assert!(top >= 0.012 * h as f64 && top + a.h as f64 <= 0.174 * h as f64);
                assert!((2 * (a.x - v.x) + a.w as i32 - w as i32).abs() <= 1);
                assert_eq!(a.w, (h as f64 * 1.16).round() as u32);
                assert_eq!(a.css_w, a.w as f64 / dpi);
                assert_eq!(a.css_h, a.h as f64 / dpi);
                assert_eq!(a.ui_scale, (a.css_h / 166.).clamp(0.72, 2.05));
                assert!(h != 2160 || a.h > 270);
                if h == 720 {
                    assert!(a.compact);
                }
                if scale == 1. {
                    println!(
                        "{w}x{h}@{dpi} crown {},{} {}x{} css {:.2}x{:.2} scale {:.4}",
                        a.x - v.x,
                        top,
                        a.w,
                        a.h,
                        a.css_w,
                        a.css_h,
                        a.ui_scale
                    );
                }
            }
        }
    }

    #[test]
    fn shop_safe_zones() {
        for (w, h, dpi) in MATRIX {
            let v = Viewport {
                x: -1920,
                y: 150,
                w,
                h,
            };
            for scale in [0.85, 1., 1.15] {
                for anchor in [
                    "top_left",
                    "top_right",
                    "mid_left",
                    "bottom_left",
                    "bottom_hud",
                ] {
                    for collapsed in [false, true] {
                        let a = compute_shop_layout(v, dpi, scale, anchor, collapsed);
                        let px = (a.x - v.x) as f64;
                        let py = (a.y - v.y) as f64;
                        let pr = px + a.w as f64;
                        let pb = py + a.h as f64;
                        let x = px / w as f64;
                        let y = py / h as f64;
                        let r = pr / w as f64;
                        let b = pb / h as f64;
                        if anchor == "bottom_left" {
                            // Strictly left of the bottom-center augment/portrait HUD and below left team frames.
                            let hud_left = (w as f64 * 0.5 - h as f64 * 0.565) / w as f64;
                            assert!(x >= 0.008 && pr <= w as f64 * 0.5 - h as f64 * 0.565 + 0.5);
                            assert!(y >= 0.74 && b <= 0.995, "{v:?} {a:?}");
                            for (left, top, right, bottom) in [
                                (0.005, 0.005, 0.17, 0.095),
                                (0., 0.14, 0.05, 0.48), // optional left-side team frames
                                (hud_left, 0.80, 0.72, 1.),
                                (0.78, 0.55, 1., 1.),
                            ] {
                                assert!(
                                    r <= left + 1e-6
                                        || x >= right - 1e-6
                                        || b <= top + 1e-6
                                        || y >= bottom - 1e-6,
                                    "{v:?} {a:?} {anchor}"
                                );
                            }
                        } else if anchor == "bottom_hud" {
                            // Strictly inside the pocket between the bottom-center HUD and minimap controls.
                            let hud_right = (w as f64 * 0.5 + h as f64 * 0.352) / w as f64;
                            let map_left = (w as f64 - h as f64 * 0.304) / w as f64;
                            assert!(px >= w as f64 * 0.5 + h as f64 * 0.352, "{v:?} {a:?}");
                            assert!(pr <= w as f64 - h as f64 * 0.304 + 0.5, "{v:?} {a:?}");
                            assert!(y >= 0.77 && b <= 0.995, "{v:?} {a:?}");
                            for (left, top, right, bottom) in [
                                (0.005, 0.005, 0.17, 0.095),
                                (0.78, 0., 1., 0.10),
                                (0.005, 0.58, 0.30, 0.82),
                                (0.22, 0.80, hud_right, 1.),
                                (map_left, 0.70, 1., 1.),
                            ] {
                                assert!(
                                    r <= left + 1e-6
                                        || x >= right - 1e-6
                                        || b <= top + 1e-6
                                        || y >= bottom - 1e-6,
                                    "{v:?} {a:?} {anchor}"
                                );
                            }
                        } else {
                            assert!(x >= 0.008 && r <= 0.992 && y >= 0.105);
                            if anchor == "top_right" {
                                assert!(x >= 0.77 && b <= 0.41);
                            } else {
                                assert!(r <= 0.23 && b <= 0.56);
                            }
                            assert_eq!(y >= 0.23, anchor == "mid_left");
                            for (left, top, right, bottom) in [
                                (0.005, 0.005, 0.17, 0.095),
                                (0.78, 0., 1., 0.10), // target, KDA
                                (0.81, 0.42, 0.995, 0.60),
                                (0.005, 0.58, 0.30, 0.82), // notices, chat
                                (0.22, 0.80, 0.72, 1.),
                                (0.78, 0.55, 1., 1.),     // abilities, map
                                (0.24, 0.18, 0.76, 0.80), // bridge
                            ] {
                                assert!(
                                    r <= left || x >= right || b <= top || y >= bottom,
                                    "{v:?} {a:?} {anchor}"
                                );
                            }
                        }
                        if collapsed {
                            assert!(100 * a.w * a.h < w * h);
                        }
                        let (base_w, base_h) = match (collapsed, anchor == "bottom_hud") {
                            (true, true) => (232., 46.),
                            (true, false) => (232., 48.),
                            (false, true) => (252., 190.),
                            (false, false) => (316., 224.),
                        };
                        assert!(
                            a.ui_scale > 0.
                                && a.ui_scale * base_w <= a.css_w + 1e-6
                                && a.ui_scale * base_h <= a.css_h + 1e-6
                        );
                        if scale == 1. && anchor == "top_left" {
                            let (drawer, pill) = match h {
                                720 => ((248, 178), (184, 40)),
                                1080 => ((316, 224), (232, 48)),
                                1440 => ((421, 299), (309, 64)),
                                _ => ((632, 448), (464, 96)),
                            };
                            assert_eq!((a.w, a.h), if collapsed { pill } else { drawer });
                            println!(
                                "{w}x{h}@{dpi} pill={collapsed} {},{} {}x{} scale {:.4}",
                                a.x - v.x,
                                a.y - v.y,
                                a.w,
                                a.h,
                                a.ui_scale
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn narrow_bottom_fallback_keeps_scale_after_monitor_move() {
        let v = Viewport {
            x: 0,
            y: 0,
            w: 1024,
            h: 768,
        };
        let anchor = effective_anchor(v, 1., 1., "bottom_hud");
        assert_eq!(anchor, "top_left");
        let layout = shop_with_map(v, 1., 1., "bottom_hud", false, 1.);
        let moved = layout.at_dpi(1., Some((false, anchor == "bottom_hud")));
        assert_eq!((moved.x, moved.y, moved.w, moved.h), (9, 81, 226, 178));
        assert!(moved.compact && (moved.ui_scale - 0.715190).abs() < 0.00001);
        assert_eq!(layout.ui_scale, moved.ui_scale);
    }
    #[test]
    fn desktop_work_area() {
        for (width, height, expected) in [
            (1280., 680., (1220., 656.)),
            (1366., 728., (1220., 656.)),
            (1024., 650., (1000., 630.)),
            (1920., 1040., (1280., 820.)),
            (1600., 800., (1280., 776.)),
            (2560., 1400., (1520., 960.)),
            (3840., 2120., (1760., 1080.)),
            (3440., 1000., (1760., 968.)),
        ] {
            assert_eq!(fit_main_window(width, height), expected);
        }
    }
}
