use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::sync::Mutex;
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub locale: String,
    pub check_updates: bool,
    pub dismissed_version: String,
    pub offmeta_policy: String,
    pub custom_styles: std::collections::BTreeMap<String, String>,
    pub folder: String,
    pub flash: String,
    pub auto_sync: bool,
    pub auto_switch_shop_tab: bool,
    pub auto_runes: bool,
    pub auto_spells: bool,
    pub auto_accept: bool,
    pub watch: bool,
    pub shop_hud: bool,
    #[serde(default = "yes")]
    pub loading_hud: bool,
    pub minimap_timers: bool,
    pub map_profile: String,
    pub minimap_flip: String,
    pub minimap_scale_override: f64,
    pub overlay_mode: String,
    pub overlay_anchor: String,
    pub overlay_scale: f64,
    pub overlay_opacity: f64,
    pub tray: bool,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default)]
    pub start_minimized: bool,
    pub light: bool,
    pub scan_key: String,
    pub hud_key: String,
    pub guide_key: String,
    pub interact_key: String,
}
fn yes() -> bool {
    true
}
impl Default for Config {
    fn default() -> Self {
        Self {
            locale: "zh-TW".into(),
            check_updates: true,
            dismissed_version: String::new(),
            offmeta_policy: "balanced".into(),
            custom_styles: Default::default(),
            folder: String::new(),
            flash: "F".into(),
            auto_sync: true,
            auto_switch_shop_tab: true,
            auto_runes: true,
            auto_spells: true,
            auto_accept: false,
            watch: true,
            shop_hud: true,
            loading_hud: true,
            minimap_timers: true,
            map_profile: "abyss".into(),
            minimap_flip: "auto".into(),
            minimap_scale_override: 0.,
            overlay_mode: "smart".into(),
            overlay_anchor: "top_left".into(),
            overlay_scale: 1.,
            overlay_opacity: 0.88,
            tray: true,
            auto_start: false,
            start_minimized: false,
            light: false,
            scan_key: "F8".into(),
            hud_key: "Alt+B".into(),
            guide_key: "Alt+H".into(),
            interact_key: "Alt+I".into(),
        }
    }
}
pub fn atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().context("missing directory")?;
    fs::create_dir_all(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
impl Config {
    pub fn read(dir: &Path) -> Self {
        fs::read(dir.join("config.json"))
            .ok()
            .and_then(|s| serde_json::from_slice(&s).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, dir: &Path) -> Result<()> {
        let p = dir.join("config.json");
        if p.exists() {
            let raw = fs::read(&p)?;
            if serde_json::from_slice::<Self>(&raw).is_err() {
                atomic(
                    &dir.join(format!(
                        "config-{}.bak",
                        chrono::Utc::now().timestamp_micros()
                    )),
                    &raw,
                )?;
            }
        }
        atomic(&p, &serde_json::to_vec_pretty(self)?)
    }
}
/// Private write receipts are separate from frontend-editable preferences.
/// A missing or unreadable receipt grants no permission to update a page.
#[derive(Serialize, Deserialize)]
pub struct RunePage {
    pub id: u64,
    pub name: String,
}
impl RunePage {
    pub fn read(dir: &Path, sid: u64) -> Option<Self> {
        serde_json::from_slice(&fs::read(dir.join(format!("rune-{sid}.json"))).ok()?).ok()
    }
    pub fn save(&self, dir: &Path, sid: u64) -> Result<()> {
        atomic(
            &dir.join(format!("rune-{sid}.json")),
            &serde_json::to_vec(self)?,
        )
    }
}
pub struct Cache {
    dir: PathBuf,
    http: reqwest::Client,
    locks: Mutex<HashMap<String, Arc<Mutex<Option<std::time::Instant>>>>>,
}
impl Cache {
    pub fn new(dir: PathBuf) -> Result<Self> {
        Ok(Self {
            dir,
            http: reqwest::Client::builder()
                .user_agent(concat!(
                    "RiftZero/",
                    env!("CARGO_PKG_VERSION"),
                    " (ARAM desktop)"
                ))
                .connect_timeout(Duration::from_secs(4))
                .timeout(Duration::from_secs(18))
                .build()?,
            locks: Mutex::default(),
        })
    }
    pub async fn stale(&self, file: &str) -> bool {
        let lock = self.locks.lock().await.get(file).cloned();
        if let Some(lock) = lock {
            return lock.lock().await.is_some();
        }
        false
    }
    pub async fn get(&self, file: &str, url: &str, ttl: u64, valid: fn(&Value) -> bool) -> Value {
        let lock = self
            .locks
            .lock()
            .await
            .entry(file.into())
            .or_default()
            .clone();
        let mut negative = lock.lock().await;
        let path = self.dir.join(format!("{file}.json"));
        let cached = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .filter(valid);
        let age = path
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .unwrap_or(Duration::MAX);
        if (cached.is_some() && age.as_secs() < ttl)
            || negative.is_some_and(|t| t.elapsed().as_secs() < 90)
        {
            return cached.unwrap_or_default();
        }
        let download = async {
            let bytes = self
                .http
                .get(url)
                .send()
                .await?
                .error_for_status()?
                .bytes()
                .await?;
            let value = if file == "wiki" {
                crate::data::wiki(std::str::from_utf8(&bytes)?)
            } else {
                serde_json::from_slice(&bytes)?
            };
            let value = if file.starts_with("tooltips-") {
                // Keep only augment descriptions in the on-disk cache.
                Value::Object(
                    value["entries"]
                        .as_object()
                        .context("missing game strings")?
                        .iter()
                        .filter(|(k, _)| {
                            k.starts_with("kiwi_")
                                || k.starts_with("cherry_")
                                || k.as_str() == "item_keyword_onhit"
                                || k.starts_with("augment_")
                                || k.starts_with("aram_")
                                || k.ends_with("_desc")
                                || k.ends_with("_description")
                        })
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect(),
                )
            } else {
                value
            };
            ensure!(valid(&value), "invalid schema");
            if let Err(e) = atomic(&path, &serde_json::to_vec(&value)?) {
                tracing::warn!(%e,"cache write")
            }
            Ok::<_, anyhow::Error>(value)
        }
        .await;
        match download {
            Ok(v) => {
                *negative = None;
                v
            }
            Err(e) => {
                tracing::warn!(file,%e,"source unavailable");
                *negative = Some(std::time::Instant::now());
                cached.unwrap_or_default()
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_overlay_defaults() {
        let c: Config =
            serde_json::from_str(r#"{"flash":"D","shop_hud":false,"hud_key":"Alt+M"}"#).unwrap();
        assert_eq!(c.locale, "zh-TW");
        assert_eq!(c.offmeta_policy, "balanced");
        assert!(c.check_updates && c.dismissed_version.is_empty());
        assert!(c.custom_styles.is_empty());
        assert!(!c.shop_hud);
        assert!(c.loading_hud);
        assert!(!c.auto_start);
        assert!(!c.start_minimized);
        assert_eq!(c.hud_key, "Alt+M");
        assert_eq!(c.overlay_mode, "smart");
        assert_eq!(c.overlay_anchor, "top_left");
        assert_eq!(c.overlay_scale, 1.);
        assert_eq!(c.overlay_opacity, 0.88);
    }
    #[test]
    fn corrupt_backup_and_defaults() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path();
        atomic(&path.join("config.json"), b"{").unwrap();
        let c = Config::read(path);
        assert!(!c.auto_accept && c.auto_switch_shop_tab);
        c.save(path).unwrap();
        assert!(
            fs::read_dir(path)
                .unwrap()
                .flatten()
                .any(|p| fs::read(p.path()).unwrap() == b"{")
        );
        let c: Config = serde_json::from_str(r#"{"flash":"D"}"#).unwrap();
        assert!(c.tray);
    }
    #[tokio::test]
    async fn truncated_cache_is_not_data() {
        let d = tempfile::tempdir().unwrap();
        atomic(&d.path().join("a.json"), b"{").unwrap();
        let cache = Cache::new(d.path().to_owned()).unwrap();
        assert_eq!(
            cache.get("a", "bad", 999, Value::is_object).await,
            Value::Null
        )
    }
}
