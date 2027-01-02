#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod i18n;
use i18n::{Locale, tr};
mod advisor;
mod combos;
mod comp;
mod data;
mod desktop;
mod engine;
mod lcu;
mod lockfile;
mod platform;
mod store;
mod timers;
mod updates;
use data::*;
use desktop::*;
use serde_json::json;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Instant,
};
use store::{Cache, Config};
use tauri::{
    Emitter, Manager, State,
    menu::MenuBuilder,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_global_shortcut::GlobalShortcutExt;
use tokio::sync::{Mutex, RwLock};
type App = tauri::AppHandle;
type Details = HashMap<u64, (Instant, Arc<V>)>;
#[derive(Hash, Eq, PartialEq)]
struct HealthKey {
    queue: u32,
    patch: String,
    version: String,
    id: u64,
    catalog: String,
    algorithm: u8,
    locale: String,
}
impl HealthKey {
    fn new(db: &V, id: u64, mayhem: bool) -> Self {
        Self {
            queue: if mayhem { 2400 } else { 450 },
            patch: s(&db["gamePatch"]).into(),
            version: s(&db["patch"]).into(),
            id,
            catalog: format!("{}-{}", s(&db["dd"]), db["catalogLive"]),
            algorithm: 1,
            locale: s(&db["locale"]).into(),
        }
    }
}
struct Shared {
    dir: PathBuf,
    cache: Cache,
    update_lock: Mutex<()>,
    local: reqwest::Client,
    config: RwLock<Config>,
    db: RwLock<Arc<V>>,
    manifest: RwLock<Arc<V>>,
    details: RwLock<Details>,
    health: RwLock<HashMap<HealthKey, (Instant, V)>>,
    loading: Mutex<HashMap<u64, Arc<Mutex<()>>>>,
    explorer: tokio::sync::watch::Sender<String>,
    workers: tokio::sync::Semaphore,
    frame: RwLock<V>,
    timers: Mutex<timers::Timers>,
    tea_scope: std::sync::atomic::AtomicU64,
    // Serialize writes and retain manual overrides until the selection changes.
    writes: Mutex<engine::ManualWrites>,
    demo: AtomicBool,
    capture_safe: AtomicBool,
    tray_enabled: AtomicBool,
    hotkey_warnings: RwLock<Vec<String>>,
    scanning: AtomicBool,
    count: AtomicUsize,
    hud: Mutex<V>,
}
fn snapshot() -> &'static serde_json::Value {
    static DB: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    DB.get_or_init(|| {
        serde_json::from_str(include_str!("../snapshot.json")).expect("embedded snapshot")
    })
}
impl Shared {
    async fn detail(&self, id: u64) -> Arc<V> {
        self.load_detail(id, false).await
    }
    async fn load_detail(&self, id: u64, background: bool) -> Arc<V> {
        let lock = self.loading.lock().await.entry(id).or_default().clone();
        let _loading = lock.lock().await;
        if self.demo.load(Ordering::Acquire) && snapshot()["details"][id.to_string()].is_object() {
            let mut d = snapshot()["details"][id.to_string()].clone();
            d["mayhemOffline"] = json!(true);
            d["aram"]["offline"] = json!(true);
            return Arc::new(d);
        }
        if let Some((t, d)) = self.details.read().await.get(&id)
            && *t > Instant::now()
        {
            return d.clone();
        }
        let db = self.db.read().await.clone();
        let mut man = self.manifest.read().await.clone();
        if man.is_null() {
            man = Arc::new(data::manifest(&self.cache).await)
        }
        let mut v =
            data::fetch_detail(&self.cache, &man, &db["champ"][id.to_string()], background).await;
        let bundled = &snapshot()["details"][id.to_string()];
        if bundled.is_object() {
            if !object_stats(&v) && list(&v["items"]).is_empty() {
                for k in ["stats", "trios", "items", "mayhem", "patch"] {
                    v[k] = bundled[k].clone()
                }
                v["mayhemOffline"] = json!(true);
                v["offline"] = json!(true)
            }
            if list(&v["aram"]["core"]).is_empty() {
                let data = v["aram"].take();
                v["aram"] = bundled["aram"].clone();
                for key in ["roles", "coreSets", "opPatch", "stale"] {
                    if !data[key].is_null() && data[key].as_array().is_none_or(|v| !v.is_empty()) {
                        v["aram"][key] = data[key].clone()
                    }
                }
                v["aram"]["offline"] = json!(true);
                v["offline"] = json!(true)
            }
        }
        let current = self.db.read().await;
        if !Arc::ptr_eq(&db, &*current) {
            return Arc::new(v);
        }
        let ttl =
            if object_stats(&v) && v["offline"] != true && !list(&v["aram"]["core"]).is_empty() {
                1800
            } else {
                90
            };
        let expires = Instant::now() + std::time::Duration::from_secs(ttl);
        for mayhem in [true, false] {
            let summary = advisor::health_summary(&db, &v, mayhem);
            self.health
                .write()
                .await
                .insert(HealthKey::new(&db, id, mayhem), (expires, summary));
        }
        let d = Arc::new(v);
        self.details.write().await.insert(id, (expires, d.clone()));
        d
    }
}
fn object_stats(d: &V) -> bool {
    d["stats"].as_object().is_some_and(|m| !m.is_empty())
}
async fn refresh(app: App) {
    let st = app.state::<Shared>();
    let locale = Locale::parse(&st.config.read().await.locale);
    let (m, mut db) = data::load(&st.cache, locale).await;
    let mut seed = snapshot()["db"].clone();
    data::localize(&mut seed, locale);
    let mut fallback = list(&db["fallback"])
        .iter()
        .map(s)
        .map(str::to_owned)
        .collect::<Vec<_>>();
    for k in [
        "patch",
        "gamePatch",
        "dd",
        "champ",
        "aug",
        "item",
        "rune",
        "spell",
    ] {
        if db[k].is_null() || db[k] == "" || db[k].as_object().is_some_and(|obj| obj.is_empty()) {
            db[k] = seed[k].clone();
            fallback.push(k.into())
        }
    }
    let live_items = db["catalogLive"] == true || db["catalogStale"] == true;
    for k in ["champ", "aug", "item", "rune", "spell"] {
        if k == "item" && live_items {
            continue;
        }
        if let Some(rows) = db[k].as_object_mut() {
            for (id, row) in rows {
                let original = &seed[k][id];
                if k == "champ" && row["balance"].is_null() {
                    row["mayhemBalance"] = original["mayhemBalance"].clone();
                }
                for attr in match k {
                    "champ" => &[
                        "mayhem",
                        "aram",
                        "damage",
                        "adaptiveType",
                        "damageProfile",
                        "mayhemBalance",
                        "mayhemNotes",
                        "balance",
                        "tags",
                        "mana",
                        "usesMana",
                        "range",
                        "baseMs",
                        "baseMr",
                        "mrGrowth",
                    ][..],
                    "aug" => &[
                        "mech", "text", "tier", "pickRate", "tw", "cn", "en", "ko", "ja",
                    ][..],
                    "item" => &[
                        "crit", "ap", "ad", "as", "hp", "armor", "mr", "tags", "ms", "msPct",
                        "haste",
                    ][..],
                    _ => &[][..],
                } {
                    if (row[*attr].is_null() || row[*attr] == "") && !original[*attr].is_null() {
                        row[*attr] = original[*attr].clone()
                    }
                }
            }
        }
    }
    db["fallback"] = json!(fallback);
    let cfg = st.config.read().await;
    if cfg.locale != locale.tag() {
        return;
    }
    *st.manifest.write().await = Arc::new(m);
    {
        let mut current = st.db.write().await;
        *current = Arc::new(db);
        st.details.write().await.clear();
        st.health.write().await.clear();
    }
    let _ = app.emit_to("main", "refresh", ());
}
#[tauri::command]
async fn bootstrap(state: State<'_, Shared>) -> Result<V, String> {
    let cfg = state.config.read().await.clone();
    let frame = state.frame.read().await.clone();
    let ok = state.capture_safe.load(Ordering::Acquire);
    let warnings = state.hotkey_warnings.read().await.clone();
    let locale = Locale::parse(&cfg.locale);
    let lang = tauri::async_runtime::spawn_blocking(move || platform::diagnostic(locale))
        .await
        .unwrap_or_else(|e| e.to_string());
    Ok(
        json!({"appVersion":env!("CARGO_PKG_VERSION"),"config":cfg,"frame":frame,"ocr":lang,"capture":ok,"offmetaIndex":advisor::offmeta::index(locale),"warnings":warnings}),
    )
}
#[tauri::command]
async fn catalog(state: State<'_, Shared>) -> Result<Arc<V>, String> {
    Ok(state.db.read().await.clone())
}
#[tauri::command]
async fn detail(state: State<'_, Shared>, id: u64) -> Result<Arc<V>, String> {
    Ok(state.detail(id).await)
}
#[tauri::command]
async fn health_cache(
    state: State<'_, Shared>,
    mode: String,
    session: String,
    ids: Vec<u64>,
    action: String,
) -> Result<V, String> {
    // A browse session owns only its own cancellation signal. Dropping a worker
    // drops its pending request, without interrupting any foreground evaluation.
    if action == "cancel" {
        state.explorer.send_if_modified(|current| {
            if *current == session {
                current.clear();
                true
            } else {
                false
            }
        });
        return Ok(V::Null);
    }
    let mayhem = mode == "mayhem";
    let db = state.db.read().await.clone();
    let mut result = json!({});
    if action == "cached" {
        state.explorer.send_replace(session);
        let cache = state.health.read().await;
        for id in ids {
            if let Some((until, summary)) = cache.get(&HealthKey::new(&db, id, mayhem))
                && *until > Instant::now()
            {
                result[id.to_string()] = summary.clone();
            }
        }
        return Ok(result);
    }
    let mut cancel = state.explorer.subscribe();
    if *cancel.borrow() != session {
        return Ok(result);
    }
    let id = *ids.first().ok_or(tr("缺少英雄"))?;
    if !db["champ"][id.to_string()].is_object() {
        return Err(tr("找不到英雄").into());
    }
    tokio::select! {
        biased;
        _=cancel.changed()=>{},
        summary=async {
            let _permit=state.workers.acquire().await.expect("explorer semaphore");
            let d=state.load_detail(id,true).await;
            let cache=state.health.read().await;
            cache.get(&HealthKey::new(&db,id,mayhem)).map(|(_,v)|v.clone()).unwrap_or_else(||advisor::health_summary(&db,&d,mayhem))
        }=>result[id.to_string()]=summary,
    }
    Ok(result)
}
#[tauri::command]
async fn evaluate(state: State<'_, Shared>, p: V) -> Result<V, String> {
    if p["match_timer"] == true {
        let frame = state.frame.read().await;
        if frame["generation"] == p["generation"] && frame["id"] == p["id"] {
            state.tea_scope.store(
                if p["headliner"] == "Cafe Cuties" {
                    n(&frame["matchScope"])
                } else {
                    0
                },
                Ordering::Release,
            );
        }
    }
    let det = state.detail(n(&p["id"])).await;
    let db = state.db.read().await.clone();
    tauri::async_runtime::spawn_blocking(move || advisor::analyze(&db, &det, &p))
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
async fn team_plan(
    state: State<'_, Shared>,
    p: combos::TeamRequest,
) -> Result<combos::TeamPlan, String> {
    let db = state.db.read().await.clone();
    Ok(combos::plan_match(&db, &p))
}
#[tauri::command]
async fn action(state: State<'_, Shared>, cmd: String, p: V) -> Result<V, String> {
    engine::perform(&state, &cmd, p)
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
async fn demo(state: State<'_, Shared>, on: bool) -> Result<(), String> {
    state.demo.store(on, Ordering::Release);
    Ok(())
}
#[tauri::command]
async fn save(app: App, mut config: Config) -> Result<(), String> {
    let st = app.state::<Shared>();
    let mut prev = st.config.write().await;
    let locale = Locale::parse(&config.locale);
    config.locale = locale.tag().into();
    let changed = prev.locale != config.locale;
    if prev.scan_key != config.scan_key
        || prev.guide_key != config.guide_key
        || prev.hud_key != config.hud_key
        || prev.interact_key != config.interact_key
    {
        app.global_shortcut()
            .unregister_all()
            .map_err(|e| e.to_string())?;
        let count = st.count.load(Ordering::Acquire);
        let warns = base_keys(&app, &config);
        if !warns.is_empty() {
            let _ = app.global_shortcut().unregister_all();
            let _ = base_keys(&app, &prev);
            offer_keys(&app, &prev.interact_key, 0, count);
            return Err(warns.join(" · "));
        }
        *st.hotkey_warnings.write().await = Vec::new();
        offer_keys(&app, &config.interact_key, 0, count)
    }
    if prev.auto_start != config.auto_start {
        platform::sync_autostart(config.auto_start)?;
    }
    config.save(&st.dir).map_err(|e| e.to_string())?;
    st.tray_enabled.store(config.tray, Ordering::Release);
    *prev = config;
    if changed {
        locale.select();
        {
            let mut db = st.db.write().await;
            data::localize(Arc::make_mut(&mut db), locale);
            st.details.write().await.clear();
            st.health.write().await.clear();
            st.explorer.send_replace(String::new());
        }
        if let Some(tray) = app.tray_by_id("rz") {
            if let Ok(menu) = tray_menu(&app) {
                let _ = tray.set_menu(Some(menu));
            }
            let connected = st.frame.read().await["connected"] == true;
            let _ = tray.set_tooltip(Some(tray_title(connected)));
        }
        let _ = app.emit_to("main", "refresh", ());
        tauri::async_runtime::spawn(refresh(app.clone()));
    }
    Ok(())
}
#[tauri::command]
async fn export_log(state: State<'_, Shared>, logs: Vec<String>) -> Result<String, String> {
    let file = state.dir.join(format!(
        "diagnostics-{}.txt",
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    ));
    store::atomic(&file, logs.join("\n").as_bytes()).map_err(|e| e.to_string())?;
    Ok(file.display().to_string())
}
fn tray_menu(app: &App) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    MenuBuilder::new(app)
        .text("open", tr("開啟 RiftZero"))
        .text("exit", tr("結束"))
        .build()
}
fn tray_title(connected: bool) -> String {
    format!(
        "RiftZero · {}",
        if connected {
            tr("已連線")
        } else {
            tr("待機")
        }
    )
}
fn should_start_minimized<I, S>(config: &Config, args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut force_show = false;
    let mut force_hide = false;
    for arg in args {
        match arg.as_ref() {
            "--show" => force_show = true,
            "--autostart" | "--minimized" => force_hide = true,
            _ => {}
        }
    }
    if force_show {
        false
    } else {
        force_hide || config.start_minimized
    }
}
fn should_show_on_second_instance<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut force_show = false;
    let mut background = false;
    for arg in args {
        match arg.as_ref() {
            "--show" => force_show = true,
            "--autostart" | "--minimized" => background = true,
            _ => {}
        }
    }
    force_show || !background
}
fn show(app: &App) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}
#[tauri::command]
fn ui_error(err: String) {
    tracing::error!(%err,"UI");
}
fn default_data_dir() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library/Application Support"))
        .unwrap_or_else(std::env::temp_dir);
    #[cfg(not(any(windows, target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("app.riftzero.aram").join("riftzero_data")
}

fn main() {
    let _ = lcu::provider().install_default();
    let dir = default_data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let mut config = Config::read(&dir);
    let locale = Locale::parse(&config.locale);
    config.locale = locale.tag().into();
    locale.select();
    let mut db = snapshot()["db"].clone();
    data::localize(&mut db, locale);
    db["fallback"] = json!(["snapshot"]);
    db["catalogLive"] = json!(false);
    let cache = Cache::new(dir.join("cache")).expect("cache directory");
    let local = lcu::local_http().expect("local TLS client");
    let shared = Shared {
        dir: dir.clone(),
        cache,
        update_lock: Mutex::new(()),
        config: RwLock::new(config.clone()),
        db: RwLock::new(Arc::new(db)),
        manifest: Default::default(),
        details: Default::default(),
        health: Default::default(),
        loading: Default::default(),
        explorer: tokio::sync::watch::channel(String::new()).0,
        workers: tokio::sync::Semaphore::new(2),
        local,
        tea_scope: Default::default(),
        timers: Default::default(),
        frame: RwLock::new(json!({"phase":"idle","id":0,"mode":"mayhem"})),
        demo: AtomicBool::new(false),
        writes: Default::default(),
        capture_safe: AtomicBool::new(true),
        tray_enabled: AtomicBool::new(config.tray),
        hotkey_warnings: RwLock::new(Vec::new()),
        scanning: Default::default(),
        count: Default::default(),
        hud: Mutex::new(json!({})),
    };

    tauri::Builder::default()
        .manage(shared)
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if should_show_on_second_instance(args.iter().skip(1)) {
                show(app);
            }
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(move |a| {
            let app = a.handle().clone();
            #[cfg(windows)]
            {
                let guard = platform::Instance::claim()?;
                // The OS closes this process-lifetime mutex when the application exits.
                std::mem::forget(guard);
            }
            let sink = tracing_appender::rolling::Builder::new()
                .rotation(tracing_appender::rolling::Rotation::DAILY)
                .filename_prefix("events")
                .max_log_files(5)
                .build(&dir)?;
            let _ = tracing_subscriber::fmt()
                .with_ansi(false)
                .with_writer(sink)
                .try_init();
            let crash = dir.join("crash.log");
            let handle = app.clone();
            std::panic::set_hook(Box::new(move |info| {
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open(&crash)
                {
                    let _ = writeln!(f, "{} {info}", chrono::Local::now());
                }
                let _ = handle.remove_tray_by_id("rz");
            }));
            for (label, w) in app.webview_windows() {
                if label != "main" {
                    let _ = w.set_ignore_cursor_events(true);
                    let _ = platform::protect(&w);
                }
            }
            if let Some(win) = app.get_webview_window("main") {
                if let Some(monitor) = win.current_monitor()?.or(win.primary_monitor()?) {
                    let dpi = monitor.scale_factor();
                    let area = monitor.work_area();
                    let work = area.size.to_logical::<f64>(dpi);
                    let (w, h) = fit_main_window(work.width, work.height);
                    // set_size controls the client, work_area includes the window frame.
                    let outer = win.outer_size()?;
                    let inner = win.inner_size()?;
                    let border_w = outer.width.saturating_sub(inner.width) as f64 / dpi;
                    let border_h = outer.height.saturating_sub(inner.height) as f64 / dpi;
                    let w = w.min(work.width - border_w);
                    let h = h.min(work.height - border_h);
                    if w < 880. || h < 580. {
                        win.set_min_size(Some(tauri::LogicalSize::new(w.min(880.), h.min(580.))))?;
                    }
                    win.set_size(tauri::LogicalSize::new(w, h))?;
                    let size = win.outer_size()?;
                    win.set_position(tauri::PhysicalPosition::new(
                        area.position.x + (area.size.width.saturating_sub(size.width) / 2) as i32,
                        area.position.y + (area.size.height.saturating_sub(size.height) / 2) as i32,
                    ))?;
                }
                if !should_start_minimized(&config, std::env::args().skip(1)) {
                    win.show()?;
                }
            }
            if config.auto_start
                && let Err(e) = platform::sync_autostart(true)
            {
                tracing::warn!(%e, "autostart");
            }
            let menu = tray_menu(&app)?;
            TrayIconBuilder::with_id("rz")
                .icon(tauri::image::Image::from_bytes(include_bytes!(
                    "../icons/32x32.png"
                ))?)
                .tooltip(tray_title(false))
                .menu(&menu)
                .on_tray_icon_event(|tray, event| match event {
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                    | TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    } => show(tray.app_handle()),
                    _ => {}
                })
                .on_menu_event(|a, e| match e.id.as_ref() {
                    "open" => show(a),
                    "exit" => a.exit(0),
                    _ => {}
                })
                .build(&app)?;
            let warns = base_keys(&app, &config);
            if !warns.is_empty() {
                tracing::warn!(?warns, "hotkeys");
                let app_w = app.clone();
                tauri::async_runtime::spawn(async move {
                    *app_w.state::<Shared>().hotkey_warnings.write().await = warns;
                });
            }
            tauri::async_runtime::spawn(updates::startup(app.clone()));
            tauri::async_runtime::spawn(engine::monitor(app.clone()));
            tauri::async_runtime::spawn(async move {
                loop {
                    refresh(app.clone()).await;
                    tokio::time::sleep(std::time::Duration::from_secs(10800)).await
                }
            });
            Ok(())
        })
        .on_window_event(|w, event| {
            if w.label() == "main"
                && let tauri::WindowEvent::CloseRequested { api, .. } = event
            {
                if w.state::<Shared>().tray_enabled.load(Ordering::Acquire) {
                    api.prevent_close();
                    let _ = w.hide();
                } else {
                    w.app_handle().exit(0)
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            ui_error,
            bootstrap,
            updates::update_status,
            updates::check_updates_now,
            updates::open_release_url,
            catalog,
            detail,
            health_cache,
            evaluate,
            team_plan,
            action,
            engine::trigger_relic,
            save,
            demo,
            export_log,
            scan,
            hud,
            read_hud,
            key
        ])
        .run(tauri::generate_context!())
        .expect("RiftZero startup");
}

#[cfg(test)]
mod startup_tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn startup_visibility_flags() {
        let mut cfg = Config::default();
        assert!(!should_start_minimized(&cfg, Vec::<&str>::new()));
        assert!(should_start_minimized(&cfg, ["--autostart"]));
        assert!(should_start_minimized(&cfg, ["--minimized"]));
        assert!(!should_start_minimized(&cfg, ["--autostart", "--show"]));
        cfg.start_minimized = true;
        assert!(should_start_minimized(&cfg, Vec::<&str>::new()));
        assert!(!should_start_minimized(&cfg, ["--show"]));
    }

    #[test]
    fn second_instance_restores_for_normal_launch_only() {
        assert!(should_show_on_second_instance(Vec::<&str>::new()));
        assert!(!should_show_on_second_instance(["--autostart"]));
        assert!(!should_show_on_second_instance(["--minimized"]));
        assert!(should_show_on_second_instance(["--autostart", "--show"]));
    }

    #[test]
    fn autostart_command_strips_extended_prefix() {
        assert_eq!(
            platform::autostart_command(Path::new(r"\\?\C:\Apps\RiftZero\riftzero.exe")),
            r#""C:\Apps\RiftZero\riftzero.exe" --autostart"#
        );
        assert_eq!(
            platform::autostart_command(Path::new(r"C:\Program Files\RiftZero\riftzero.exe")),
            r#""C:\Program Files\RiftZero\riftzero.exe" --autostart"#
        );
    }
}
