//! Read-only release checks. Only the user can request a browser launch.
use crate::i18n::tr;
use crate::{App, Shared, data::*, store::atomic};
use anyhow::{Context, Result, ensure};
use reqwest::{
    StatusCode,
    header::{ETAG, IF_NONE_MATCH},
};
use semver::Version;
use serde_json::json;
use std::{path::Path, time::Duration};
use tauri::{Emitter, Manager, State};

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/Kinfxhk/riftzero/releases/latest";
const TAG: &str = "https://github.com/Kinfxhk/riftzero/releases/tag/";
const TTL: i64 = 24 * 60 * 60;

fn stable(tag: &str) -> Option<Version> {
    let v = Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;
    v.pre.is_empty().then_some(v)
}
fn release_url(url: &str) -> Option<Version> {
    // Parsing the entire suffix as SemVer excludes shell metacharacters, redirects,
    // query strings, traversal, userinfo and URL-encoded delimiters.
    stable(url.strip_prefix(TAG)?)
}
fn status(cache: &V) -> V {
    let r = &cache["release"];
    let checked = &cache["checkedAt"];
    let mut value = json!({"available":false,"checkedAt":checked});
    if r["draft"] == false
        && r["prerelease"] == false
        && let Some(version) = stable(s(&r["tag_name"]))
        && release_url(s(&r["html_url"])).as_ref() == Some(&version)
        && version
            .cmp_precedence(&Version::parse(CURRENT).expect("package version"))
            .is_gt()
    {
        value["available"] = json!(true);
        value["latest"] = json!(version.to_string());
        value["url"] = r["html_url"].clone();
        value["headline"] = json!(s(&r["name"]).chars().take(120).collect::<String>());
    }
    value
}
fn load(dir: &Path) -> V {
    std::fs::read(dir.join("update_cache.json"))
        .ok()
        .and_then(|raw| serde_json::from_slice(&raw).ok())
        .unwrap_or_default()
}
fn fresh(cache: &V, now: i64) -> bool {
    cache["checkedAt"]
        .as_i64()
        .is_some_and(|t| (0..TTL).contains(&now.saturating_sub(t)))
        && cache["release"].is_object()
}
async fn check_update(st: &Shared, force: bool) -> Result<V> {
    let _guard = st.update_lock.lock().await;
    let mut cache = load(&st.dir);
    let now = chrono::Utc::now().timestamp();
    if !force && fresh(&cache, now) {
        return Ok(status(&cache));
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(format!("RiftZero/{CURRENT}"))
        .build()?;
    let mut request = client.get(API);
    if let Some(etag) = cache["etag"].as_str() {
        request = request.header(IF_NONE_MATCH, etag)
    }
    let response = request.send().await?;
    if response.status() == StatusCode::NOT_MODIFIED {
        ensure!(cache["release"].is_object(), "missing cached release");
    } else {
        ensure!(response.status() == StatusCode::OK, "release unavailable");
        let etag = response
            .headers()
            .get(ETAG)
            .and_then(|h| h.to_str().ok())
            .map(String::from);
        let r = response.json::<V>().await?;
        let tag = s(&r["tag_name"]);
        let url = s(&r["html_url"]);
        ensure!(
            r["draft"].is_boolean() && r["prerelease"].is_boolean() && !tag.is_empty(),
            "invalid release"
        );
        if r["draft"] == false && r["prerelease"] == false {
            let version = Version::parse(tag.trim_start_matches('v'))?;
            if version.pre.is_empty() {
                ensure!(release_url(url) == Some(version), "invalid release link")
            }
        }
        cache = json!({"etag":etag,"release":{"tag_name":tag,"html_url":url,"name":r["name"],"draft":r["draft"],"prerelease":r["prerelease"]}});
    }
    cache["checkedAt"] = json!(now);
    atomic(
        &st.dir.join("update_cache.json"),
        &serde_json::to_vec(&cache)?,
    )?;
    Ok(status(&cache))
}
async fn check(st: &Shared, force: bool) -> V {
    match check_update(st, force).await {
        Ok(value) => value,
        Err(_) => {
            let mut value = status(&load(&st.dir));
            value["error"] = json!(true);
            value
        }
    }
}
pub async fn startup(app: App) {
    tokio::time::sleep(Duration::from_secs(3)).await;
    let st = app.state::<Shared>();
    if st.config.read().await.check_updates {
        let result = check(&st, false).await;
        let _ = app.emit_to("main", "update", result);
    }
}
#[tauri::command]
pub fn update_status(state: State<'_, Shared>) -> V {
    status(&load(&state.dir))
}
#[tauri::command]
pub async fn check_updates_now(state: State<'_, Shared>) -> Result<V, String> {
    Ok(check(&state, true).await)
}
#[tauri::command]
pub async fn open_release_url(url: String) -> Result<(), String> {
    release_url(&url)
        .context(tr("無效的版本連結"))
        .map_err(|e| e.to_string())?;
    #[cfg(windows)]
    let mut command = {
        use std::os::windows::process::CommandExt;
        let mut cmd = std::process::Command::new("cmd.exe");
        cmd.creation_flags(0x08000000)
            .args(["/D", "/C", "start", ""]);
        cmd
    };
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(not(any(windows, target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    let result = tauri::async_runtime::spawn_blocking(move || command.arg(url).status())
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    if result.success() {
        Ok(())
    } else {
        Err(tr("未能開啟版本頁面").into())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_release_and_cache_expiry() {
        let mut cache = json!({"checkedAt":100,"release":{"draft":false,"prerelease":false}});
        assert!(fresh(&cache, 100 + TTL - 1));
        assert!(!fresh(&cache, 100 + TTL));
        assert!(!fresh(&cache, 99));
        let current = Version::parse(CURRENT).unwrap();
        let next = format!("v{}.{}.{}", current.major, current.minor, current.patch + 1);
        for (tag, ok) in [
            ("v2.5.99", false),
            ("v2.6.0", false),
            ("2.6.0+build", false),
            (CURRENT, false),
            (next.as_str(), true),
            ("3.0.0-beta.2", false),
            ("v10.0.0", true),
        ] {
            cache["release"]["tag_name"] = json!(tag);
            cache["release"]["html_url"] = json!(format!("{TAG}{tag}"));
            assert_eq!(status(&cache)["available"], ok);
        }
        for flag in ["draft", "prerelease"] {
            cache["release"][flag] = json!(true);
            assert_eq!(status(&cache)["available"], false);
            cache["release"][flag] = json!(false);
        }
    }
    #[test]
    fn only_literal_github_tag_urls() {
        assert!(release_url(&format!("{TAG}v2.10.1")).is_some());
        for bad in [
            "https://github.com.evil/Kinfxhk/riftzero/releases/tag/v3.0.0",
            "http://github.com/Kinfxhk/riftzero/releases/tag/v3.0.0",
            "https://github.com/Kinfxhk/other/releases/tag/v3.0.0",
            "file:///example",
        ] {
            assert!(release_url(bad).is_none())
        }
        for suffix in [
            "../v3.0.0",
            "v3.0.0?next=evil",
            "v3.0.0&calc",
            "v3.0.0%0a",
            "v3.0.0#x",
            "v3.0.0\n",
            "v3.0",
        ] {
            assert!(release_url(&format!("{TAG}{suffix}")).is_none())
        }
    }
}
