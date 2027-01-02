use crate::i18n::tr;
use crate::{
    App, Shared, advisor,
    data::*,
    desktop::{Viewport, compute_minimap_layout},
    lcu::{self, Api, Lcu},
    lockfile, platform,
    store::Config,
    timers,
};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::{
    sync::{Arc, atomic::Ordering},
    time::Duration,
};
use tauri::{Emitter, Manager};
use tokio::{sync::Notify, time::sleep};
pub fn mode(v: &V) -> Option<&'static str> {
    let q = &v["gameData"]["queue"];
    let qid = n(&q["id"]);
    let has_mode = |target: &str| {
        [&q["gameMode"], &v["map"]["gameMode"], &v["gameMode"]]
            .iter()
            .any(|x| s(x).eq_ignore_ascii_case(target))
    };
    if (2400..=2499).contains(&qid) || qid == 3270 || has_mode("KIWI") {
        Some("mayhem")
    } else if qid == 450
        || n(&q["mapId"]) == 12
        || n(&v["map"]["id"]) == 12
        || n(&v["mapNumber"]) == 12
        || has_mode("ARAM")
    {
        Some("aram")
    } else {
        None
    }
}
fn selection(v: &V) -> V {
    let local = &v["localPlayerCellId"];
    let mut id = 0;
    let mut team = vec![];
    for p in list(&v["myTeam"]) {
        let cid = n(&p["championId"]);
        if p["cellId"] == *local && local.is_number() {
            id = cid
        } else if cid != 0 {
            team.push(cid)
        }
    }
    let bench = list(&v["benchChampions"])
        .iter()
        .map(|b| n(&b["championId"]))
        .filter(|id| *id > 0)
        .collect::<Vec<_>>();
    json!({"phase":"select","id":id,"team":team,"bench":bench})
}
// Use the gameflow roster only once both teams are complete. Prefer account
// identity over the last selection, which can lag a last-second swap.
fn loading_frame(flow: &V, me: &V, prev: &V, db: &V) -> Option<V> {
    if !matches!(s(&flow["phase"]), "GameStart" | "InProgress" | "Reconnect") {
        return None;
    }
    let data = &flow["gameData"];
    let one = list(&data["teamOne"]);
    let two = list(&data["teamTwo"]);
    if one.len() != 5 || two.len() != 5 {
        return None;
    }
    let mut seen = Vec::with_capacity(10);
    let mut mine = None;
    for p in one.iter().chain(two) {
        let id = n(&p["championId"]);
        if id == 0 || !db["champ"][id.to_string()].is_object() || seen.contains(&id) {
            return None;
        }
        if (n(&me["summonerId"]) > 0 && me["summonerId"] == p["summonerId"])
            || (!s(&me["puuid"]).is_empty() && me["puuid"] == p["puuid"])
        {
            if mine.is_some() {
                return None;
            }
            mine = Some(id);
        }
        seen.push(id);
    }
    let id = mine.unwrap_or_else(|| n(&prev["id"]));
    if !seen.contains(&id) {
        return None;
    }
    let (mut allies, mut opponents) = seen.split_at(5);
    if opponents.contains(&id) {
        std::mem::swap(&mut allies, &mut opponents);
    }
    let team = allies
        .iter()
        .copied()
        .filter(|cid| *cid != id)
        .collect::<Vec<_>>();
    let enemies = opponents
        .iter()
        .map(|cid| json!({"id":cid,"owned":[]}))
        .collect::<Vec<_>>();
    Some(json!({"phase":"live","loading":true,"id":id,"team":team,"enemies":enemies,"owned":[]}))
}
fn strip_raw_champ(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed
        .strip_prefix("game_character_displayname_")
        .or_else(|| trimmed.strip_prefix("GAME_CHARACTER_DISPLAYNAME_"))
    {
        return rest;
    }
    if let Some(rest) = trimmed
        .strip_prefix("Character_")
        .or_else(|| trimmed.strip_prefix("character_"))
    {
        return rest
            .strip_suffix("_Name")
            .or_else(|| rest.strip_suffix("_name"))
            .unwrap_or(rest);
    }
    trimmed
}
fn player_id(player: &V, db: &V) -> u64 {
    let alias = strip_raw_champ(s(&player["rawChampionName"]));
    let name = s(&player["championName"]);
    let compact = name.trim().replace([' ', '.', '\''], "");
    db["champ"]
        .as_object()
        .and_then(|rows| {
            rows.values().find(|x| {
                x["name"] == name
                    || (!alias.is_empty() && s(&x["alias"]).eq_ignore_ascii_case(alias))
                    || (!compact.is_empty() && s(&x["alias"]).eq_ignore_ascii_case(&compact))
            })
        })
        .map(|x| n(&x["id"]))
        .or_else(|| champion_id_for_name(name).filter(|id| db["champ"][id.to_string()].is_object()))
        .unwrap_or_default()
}
fn inventory(p: &V) -> Vec<u64> {
    list(&p["items"])
        .iter()
        .map(|i| n(&i["itemID"]))
        .filter(|i| *i > 0)
        .collect()
}
fn base_riot_name(raw: &str) -> &str {
    raw.split('#').next().unwrap_or("").trim()
}
fn live(v: &V, db: &V) -> Option<V> {
    let me = &v["activePlayer"];
    let players = list(&v["allPlayers"]);
    fn full(player: &V) -> Vec<String> {
        let mut names = Vec::new();
        for field in ["riotId", "summonerName"] {
            let value = s(&player[field]).trim();
            if value
                .split_once('#')
                .is_some_and(|(name, tag)| !name.is_empty() && !tag.is_empty())
            {
                names.push(value.to_ascii_lowercase());
            }
        }
        let name = s(&player["riotIdGameName"]).trim();
        let tag = s(&player["riotIdTagLine"]).trim();
        if !name.is_empty() && !tag.is_empty() {
            names.push(format!("{name}#{tag}").to_ascii_lowercase());
        }
        names
    }
    let exact = full(me);
    let summoner = s(&me["summonerName"]).trim();
    let mut tagged = vec![];
    let mut legacy = vec![];
    for row in players {
        let other = full(row);
        if other.iter().any(|id| exact.contains(id)) {
            tagged.push(row);
        }
        if (exact.is_empty() || other.is_empty())
            && !summoner.is_empty()
            && summoner.eq_ignore_ascii_case(s(&row["summonerName"]).trim())
        {
            legacy.push(row);
        }
    }
    let p = match tagged.as_slice() {
        [only] => *only,
        [] if legacy.len() == 1 => legacy[0],
        [] if legacy.is_empty() => {
            let needle = ["riotIdGameName", "riotId", "summonerName"]
                .into_iter()
                .map(|field| base_riot_name(s(&me[field])))
                .find(|v| !v.is_empty())?;
            let matches = players
                .iter()
                .filter(|row| {
                    ["riotIdGameName", "riotId", "summonerName"]
                        .iter()
                        .any(|field| base_riot_name(s(&row[*field])).eq_ignore_ascii_case(needle))
                })
                .collect::<Vec<_>>();
            if matches.len() != 1 || !exact.is_empty() && !full(matches[0]).is_empty() {
                return None;
            }
            matches[0]
        }
        _ => return None,
    };
    let id = player_id(p, db);
    if id == 0 || !p["team"].is_string() {
        return None;
    }
    let mut enemies = vec![];
    let mut allies = vec![];
    let mut team = vec![];
    for other in players {
        let cid = player_id(other, db);
        if std::ptr::eq(other, p) {
            continue;
        }
        let member = json!({
            "id":cid, "owned":inventory(other), "level":other["level"],
            "kills":other["scores"]["kills"], "deaths":other["scores"]["deaths"],
            "assists":other["scores"]["assists"]
        });
        if other["team"] != p["team"] {
            enemies.push(member);
        } else {
            team.push(cid);
            allies.push(member);
        }
    }
    let stats = &me["championStats"];
    let game_time = f(&v["gameData"]["gameTime"]);
    let started = list(&v["events"]["Events"])
        .iter()
        .any(|e| s(&e["EventName"]) == "GameStart")
        || game_time > 1.0;
    let loading = !started;
    Some(
        json!({"phase":"live","loading":loading,"haste":stats["abilityHaste"],"id":id,"team":team,"allies":allies,"enemies":enemies,"owned":inventory(p),"gold":f(&me["currentGold"]).floor(),"level":me["level"],"dead":p["isDead"],"time":v["gameData"]["gameTime"],"crit":stats["critChance"],"ap":stats["abilityPower"],"speed":stats["attackSpeed"]}),
    )
}
// The first Live Client response can contain just the active player.
// Preserve the validated LCU matchup until the roster or spawn arrives.
fn with_loading_roster(mut frame: V, loading: Option<V>) -> V {
    if frame["loading"] == true
        && let Some(roster) = loading.filter(|r| r["id"] == frame["id"])
        && (list(&frame["team"]).len() != 4
            || list(&frame["enemies"]).len() != 5
            || list(&frame["team"]).iter().any(|id| n(id) == 0)
            || list(&frame["enemies"]).iter().any(|e| n(&e["id"]) == 0))
    {
        frame["team"] = roster["team"].clone();
        frame["enemies"] = roster["enemies"].clone();
        frame["allies"] = V::Null;
    }
    frame
}
fn timer_events(frame: &V, data: &mut V) -> Option<V> {
    (frame["loading"] == false).then(|| {
        data.pointer_mut("/events/Events")
            .map(V::take)
            .unwrap_or_default()
    })
}
async fn live_data(state: &Shared) -> Option<V> {
    let response = state
        .local
        .get(format!(
            "https://{}:2999/liveclientdata/allgamedata",
            std::net::Ipv4Addr::LOCALHOST
        ))
        .timeout(Duration::from_millis(1800))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    response.json().await.ok()
}
// The write generation changes on loading and reconnect too. Retain a manual
// playstyle across those transitions, but never across matches or swaps.
fn match_scope(prev: &V, frame: &V, generation: u64) -> u64 {
    if prev["id"] == frame["id"]
        && prev["mode"] == frame["mode"]
        && (prev["phase"] == frame["phase"]
            || prev["phase"] == "select" && frame["phase"] == "live")
    {
        prev["matchScope"].as_u64().unwrap_or(generation)
    } else {
        generation
    }
}
fn minimap_prefs(cfg: &Config, (scale, left): (f64, bool)) -> (f64, bool) {
    let scale = if cfg.minimap_scale_override > 0. {
        cfg.minimap_scale_override.clamp(0.6, 3.)
    } else {
        scale
    };
    (
        scale,
        match cfg.minimap_flip.as_str() {
            "right" => false,
            "left" => true,
            _ => left,
        },
    )
}

#[tauri::command]
pub async fn trigger_relic(app: App, slot: String) -> Result<(), String> {
    let state = app.state::<Shared>();
    let mut frame = state.frame.write().await;
    if state.demo.load(Ordering::Acquire)
        || frame["phase"] != "live"
        || !frame["timers"].is_object()
    {
        return Err(tr("目前沒有進行中的對戰").into());
    }
    frame["timers"] = state.timers.lock().await.trigger(&slot)?;
    app.emit_to("main", "match", &*frame)
        .map_err(|e| e.to_string())
}

pub async fn monitor(app: App) {
    let state = app.state::<Shared>();
    let wake = Arc::new(Notify::new());
    let mut last = None;
    let mut ws = None::<tokio::task::JoinHandle<()>>;
    let mut prev = V::Null;
    let mut generation = 0;
    let mut prefs = (1., false);
    let mut read_prefs_at = tokio::time::Instant::now();
    let mut misses = 0;
    let mut accepted = false;
    let mut next = tokio::time::Instant::now();
    loop {
        let cfg = state.config.read().await.clone();
        let creds = lockfile::discover_lcu(&cfg.folder);
        if last != creds {
            if let Some(task) = ws.take() {
                task.abort()
            }
            if let Some(c) = creds.clone() {
                ws = Some(tokio::spawn(lcu::websocket(c, wake.clone())));
                tokio::time::sleep(Duration::from_millis(60)).await
            }
            read_prefs_at = tokio::time::Instant::now();
            last = creds.clone();
        }
        let mut frame = json!({"phase":"idle","id":0});
        let mut connected = false;
        let mut tag = String::new();
        let mut queue = None;
        let mut loading = None;
        let mut probe = creds.is_none();
        if let Some(c) = &creds {
            let api = Lcu {
                c,
                http: &state.local,
            };
            let (identity, flow) = tokio::join!(
                api.ok("GET", "/lol-summoner/v1/current-summoner", V::Null),
                api.ok("GET", "/lol-gameflow/v1/session", V::Null)
            );
            if let Ok(me) = &identity {
                tag = s(&me["gameName"]).to_owned();
                if !s(&me["tagLine"]).is_empty() {
                    tag.push('#');
                    tag.push_str(s(&me["tagLine"]));
                }
            }
            connected = identity.as_ref().is_ok_and(|v| n(&v["summonerId"]) > 0);
            if let Ok(flow) = flow {
                queue = mode(&flow);
                let phase = s(&flow["phase"]);
                probe =
                    matches!(phase, "GameStart" | "InProgress" | "Reconnect") && queue.is_some();
                if probe {
                    loading = loading_frame(
                        &flow,
                        identity.as_ref().unwrap_or(&V::Null),
                        &prev,
                        &*state.db.read().await,
                    );
                }
                if phase != "ReadyCheck" {
                    accepted = false
                }
                if connected && queue.is_some() {
                    if phase == "ChampSelect"
                        && let Ok(v) = api.ok("GET", "/lol-champ-select/v1/session", V::Null).await
                    {
                        frame = selection(&v)
                    }
                    if phase == "ReadyCheck"
                        && cfg.auto_accept
                        && !accepted
                        && !state.demo.load(Ordering::Acquire)
                    {
                        accepted = api
                            .ok("POST", "/lol-matchmaking/v1/ready-check/accept", V::Null)
                            .await
                            .is_ok();
                    }
                }
            } else {
                probe = !connected
            }
        }
        let mut events = None;
        if probe {
            if let Some(mut v) = live_data(&state).await
                && let Some(m) = {
                    let live_mode = mode(&v["gameData"]);
                    if live_mode == Some("mayhem") {
                        Some("mayhem")
                    } else {
                        queue.or(live_mode)
                    }
                }
                && let Some(data) = live(&v, &*state.db.read().await)
            {
                queue = Some(m);
                frame = with_loading_roster(data, loading);
                events = timer_events(&frame, &mut v);
                misses = 0;
            } else if let Some(data) = loading
                .filter(|_| prev["phase"] != "live" || prev["loading"] == true || misses >= 2)
            {
                frame = data;
                misses = 0;
            } else if prev["phase"] == "live"
                && (misses < 2 || prev["loading"] == true && queue.is_some())
            {
                misses = (misses + 1).min(2);
                frame = prev.clone();
                queue = Some(if prev["mode"] == "aram" {
                    "aram"
                } else {
                    "mayhem"
                });
            } else if connected && queue.is_some() && prev["phase"] == "select" {
                // Keep champ-select view stable during loading screen until :2999 comes online.
                frame = prev.clone();
            }
        } else {
            misses = 0
        }
        frame["tag"] = json!(tag);
        frame["connected"] = json!(connected);
        frame["mode"] = json!(queue.unwrap_or("mayhem"));
        let changed = frame["phase"] != prev["phase"]
            || frame["id"] != prev["id"]
            || frame["mode"] != prev["mode"]
            || frame["connected"] != prev["connected"];
        if changed {
            generation += 1
        }
        frame["generation"] = json!(generation);
        frame["matchScope"] = json!(match_scope(&prev, &frame, generation));
        let tea = frame["mode"] == "mayhem"
            && state.tea_scope.load(Ordering::Acquire) == n(&frame["matchScope"])
            && n(&frame["matchScope"]) > 0;
        let observation = events.map(|events| {
            if tokio::time::Instant::now() >= read_prefs_at {
                let dir = creds
                    .as_ref()
                    .map(|c| c.install_dir.clone())
                    .unwrap_or_else(|| cfg.folder.trim().into());
                prefs = if dir.as_os_str().is_empty() {
                    (1., false)
                } else {
                    lcu::read_minimap_prefs(&dir)
                };
                read_prefs_at = tokio::time::Instant::now() + Duration::from_secs(5);
            }
            let (scale, left) = minimap_prefs(&cfg, prefs);
            let now = f(&frame["time"]);
            let samples = if cfg.minimap_timers
                && now >= 105.
                && !state.demo.load(Ordering::Acquire)
            {
                platform::viewport().and_then(|(x, y, w, h)| {
                    let rect = compute_minimap_layout(Viewport { x, y, w, h }, 1., scale, left);
                    platform::sample_minimap_relics(rect, &timers::profile(&cfg.map_profile), tea)
                })
            } else {
                None
            };
            (events, now, samples, (scale, left))
        });
        {
            // Serialize ticks and manual corrections in the same lock order.
            let mut published = state.frame.write().await;
            if let Some((events, now, samples, prefs)) = observation {
                let mut timers = state.timers.lock().await;
                timers.configure(&cfg.map_profile, tea);
                frame["timers"] =
                    timers.tick(n(&frame["matchScope"]), now, &events, samples, prefs);
            } else if frame["timers"].is_object() {
                state.timers.lock().await.miss();
                frame["timers"] = published["timers"].clone();
            }
            if *published != frame {
                *published = frame.clone();
                let _ = app.emit_to("main", "match", &frame);
            }
        }
        if frame != prev {
            if changed {
                tracing::info!(
                    phase = s(&frame["phase"]),
                    champ = n(&frame["id"]),
                    connected,
                    "session"
                );
                if let Some(tray) = app.tray_by_id("rz") {
                    let _ = tray.set_tooltip(Some(crate::tray_title(connected)));
                }
                if frame["phase"] == "select" && n(&frame["id"]) > 0 && connected {
                    let app = app.clone();
                    let request = json!({"id":frame["id"],"mode":frame["mode"],"generation":generation,"style":"auto","team":frame["team"]});
                    tokio::spawn(async move {
                        sleep(Duration::from_millis(250)).await;
                        let state = app.state::<Shared>();
                        if state.demo.load(Ordering::Acquire)
                            || n(&state.frame.read().await["generation"]) != generation
                        {
                            return;
                        }
                        let id = n(&request["id"]);
                        let r = perform(&state, "auto", request)
                            .await
                            .unwrap_or_else(|e| json!({"error":e.to_string(),"id":id}));
                        if n(&state.frame.read().await["generation"]) == generation {
                            let _ = app.emit_to("main", "action", r);
                        }
                    });
                }
            }
            prev = frame;
        }
        next = (next
            + Duration::from_millis(if prev["loading"] == true {
                350
            } else if prev["timers"].is_object() {
                1000
            } else {
                1500
            }))
        .max(tokio::time::Instant::now() + Duration::from_millis(100));
        tokio::select! {_=tokio::time::sleep_until(next)=>{},_=wake.notified()=>{sleep(Duration::from_millis(45)).await;next=tokio::time::Instant::now()}}
    }
}
#[derive(Default)]
pub(crate) struct ManualWrites {
    shop: Option<u64>,
    runes: Option<u64>,
}
fn effective_runes<'a>(advice: &'a V, b: &'a V) -> &'a V {
    let runes = &advice["build"]["runes"];
    if lcu::valid_runes(runes) {
        runes
    } else {
        &b["runes"]
    }
}

fn checked_advice(db: &V, detail: &V, mut inputs: V, cfg: &crate::store::Config) -> Result<V> {
    let mode = if inputs["mode"] == "aram" {
        "aram"
    } else {
        "mayhem"
    };
    let key = format!("{mode}:{}", n(&detail["id"]));
    inputs["offmeta_policy"] = json!(cfg.offmeta_policy);
    inputs["custom_style"] = json!(cfg.custom_styles.get(&key));
    let advice = advisor::analyze(db, detail, &inputs);
    ensure!(
        advice["syncAllowed"] == true && advice["activeStyle"]["health"]["syncAllowed"] == true,
        tr("核心裝備已失效，無法同步此流派")
    );
    Ok(advice)
}

pub async fn perform(st: &Shared, cmd: &str, p: V) -> Result<V> {
    let id = n(&p["id"]);
    let mode = if p["mode"] == "aram" {
        "aram"
    } else {
        "mayhem"
    };
    let detail = if matches!(cmd, "auto" | "shop" | "pivot" | "runes" | "spells") {
        st.detail(id).await
    } else {
        Arc::new(V::Null)
    };
    let mut writes = st.writes.lock().await;
    ensure!(!st.demo.load(Ordering::Acquire), tr("模擬模式不會寫入遊戲"));
    let cfg = st.config.read().await.clone();
    let cred = lockfile::discover_lcu(&cfg.folder).context(tr("沒有連接 League Client"))?;
    let api = Lcu {
        c: &cred,
        http: &st.local,
    };
    let frame = st.frame.read().await.clone();
    if matches!(cmd, "auto" | "pivot" | "runes" | "spells" | "swap" | "shop") {
        ensure!(p["generation"] == frame["generation"], tr("對戰狀態已更新"))
    }
    let mut out = json!({"id":id,"time":chrono::Local::now().format("%H:%M:%S").to_string()});
    if cmd == "tab" {
        let mode = lcu::tab(&api, Some(cred.install_dir.as_path())).await?;
        out["tab"] = json!(mode);
        return Ok(out);
    }
    if matches!(cmd, "swap" | "auto" | "runes" | "spells") {
        let now = selection(
            &api.ok("GET", "/lol-champ-select/v1/session", V::Null)
                .await?,
        );
        ensure!(
            frame["phase"] == "select" && now["id"] == frame["id"],
            tr("已離開選角或英雄已更換")
        );
        if cmd == "swap" {
            ensure!(ids(&now["bench"]).contains(&id), tr("英雄已離開候選區"));
            api.ok(
                "POST",
                &format!("/lol-champ-select/v1/session/bench/swap/{id}"),
                V::Null,
            )
            .await?;
            out["swap"] = json!(true);
            return Ok(out);
        }
        ensure!(n(&now["id"]) == id, tr("英雄已更換"))
    }
    if cmd == "pivot" {
        ensure!(
            frame["phase"] == "live" && n(&frame["id"]) == id && cfg.auto_sync,
            tr("對戰已變更")
        )
    }
    if cmd == "shop" && matches!(s(&frame["phase"]), "select" | "live") && n(&frame["id"]) > 0 {
        ensure!(
            n(&frame["id"]) == id,
            tr("對戰進行中，僅可同步本場英雄出裝")
        );
    }
    let db = st.db.read().await.clone();
    let champion = &db["champ"][id.to_string()];
    let b = &detail[mode];
    let auto = cmd == "auto";
    let name = s(&champion["name"]);
    let mut inputs = p.clone();
    inputs["offer"] = json!([]);
    if !inputs["team"].is_array() && id == n(&frame["id"]) {
        inputs["team"] = frame["team"].clone();
    }
    if id == n(&frame["id"]) && matches!(s(&frame["phase"]), "select" | "live") {
        ensure!(frame["mode"] == mode, tr("對戰模式已更新"));
        if frame["phase"] == "live" {
            inputs["live"] = json!(true);
            for k in [
                "owned", "ap", "speed", "crit", "enemies", "gold", "level", "haste",
            ] {
                inputs[k] = frame[k].clone()
            }
        }
    }
    let advice = checked_advice(&db, &detail, inputs, &cfg)?;
    // A delayed champ-select auto request must never undo a newer manual shop choice.
    if matches!(cmd, "pivot" | "shop")
        || auto && cfg.auto_sync && writes.shop != p["generation"].as_u64()
    {
        let patch = if mode == "mayhem" {
            detail["patch"].as_str().unwrap_or(s(&db["patch"]))
        } else {
            s(&db["dd"])
        };
        let attempt = async {
            let set = lcu::item_set(champion, mode, patch, b, &advice)?;
            let user = api
                .ok("GET", "/lol-summoner/v1/current-summoner", V::Null)
                .await?;
            lcu::sync(&api, n(&user["summonerId"]), set).await
        }
        .await;
        match attempt {
            Ok(method) => {
                if cmd == "shop" {
                    writes.shop = p["generation"].as_u64();
                }
                out["activeStyle"] = advice["activeStyle"].clone();
                out["method"] = json!(method);
                out["patch"] = json!(patch);
                if cfg.auto_switch_shop_tab {
                    out["tab"] = match lcu::tab(&api, Some(cred.install_dir.as_path())).await {
                        Ok(mode) => json!(mode),
                        Err(e) => {
                            tracing::warn!(%e,"shop tab");
                            json!(e.to_string())
                        }
                    }
                }
            }
            Err(e) => out["error"] = json!(e.to_string()),
        }
    }
    if st.demo.load(Ordering::Acquire)
        || auto && p["generation"] != st.frame.read().await["generation"]
    {
        return Ok(out);
    }
    if cmd == "runes" || auto && cfg.auto_runes && writes.runes != p["generation"].as_u64() {
        let result = async {
            let user = api
                .ok("GET", "/lol-summoner/v1/current-summoner", V::Null)
                .await?;
            lcu::runes(
                &api,
                effective_runes(&advice, b),
                name,
                &st.dir,
                n(&user["summonerId"]),
            )
            .await
        }
        .await;
        if cmd == "runes" && result.is_ok() {
            writes.runes = p["generation"].as_u64();
        }
        out["runes"] = json!(result.map_or_else(|e| e.to_string(), |_| "ok".into()));
    }
    if cmd == "spells" || auto && cfg.auto_spells {
        if st.demo.load(Ordering::Acquire) || p["generation"] != st.frame.read().await["generation"]
        {
            return Ok(out);
        }
        let pair = queue_spells(ids(&b["spells"]), mode == "mayhem", champion);
        let [a, b] = lcu::spells(&pair, &cfg.flash);
        out["spells"] = json!(
            api.ok(
                "PATCH",
                "/lol-champ-select/v1/session/my-selection",
                json!({"spell1Id":a,"spell2Id":b})
            )
            .await
            .map_or_else(|e| e.to_string(), |_| "ok".into())
        )
    }
    tracing::info!(cmd,id,result=%out,"LCU");
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimap_defaults_and_overrides() {
        let mut cfg: Config = serde_json::from_value(json!({"shop_hud":false})).unwrap();
        assert!(cfg.minimap_timers);
        assert_eq!(minimap_prefs(&cfg, (0.85, true)), (0.85, true));
        cfg.minimap_flip = "right".into();
        cfg.minimap_scale_override = 4.;
        assert_eq!(minimap_prefs(&cfg, (1., true)), (3., false));
        cfg.minimap_flip = "left".into();
        cfg.minimap_scale_override = 0.4;
        assert_eq!(minimap_prefs(&cfg, (2., false)), (0.6, true));
    }

    #[test]
    fn use_matching_page_or_fallback_on_incomplete_data() {
        let seed = crate::snapshot();
        let d = &seed["details"]["236"];
        for mode in ["aram", "mayhem"] {
            let mut a = advisor::analyze(&seed["db"], d, &json!({"style":"ap_burst","mode":mode}));
            assert_eq!(effective_runes(&a, &d[mode]), &a["activeStyle"]["runes"]);
            a["build"]["runes"]["selectedPerkIds"] = json!([1, 2]);
            assert_eq!(effective_runes(&a, &d[mode]), &d[mode]["runes"]);
        }
    }
    #[test]
    fn style_scope_survives_loading_but_not_a_new_game_or_swap() {
        let from = json!({"phase":"select","id":54,"mode":"mayhem","matchScope":5});
        let live = json!({"phase":"live","id":54,"mode":"mayhem","matchScope":5});
        assert_eq!(match_scope(&from, &live, 6), 5);
        assert_eq!(match_scope(&live, &from, 7), 7);
        assert_eq!(
            match_scope(&from, &json!({"phase":"select","id":57,"mode":"mayhem"}), 8),
            8
        );
    }
    #[test]
    fn modes() {
        assert_eq!(
            mode(&json!({"gameData":{"queue":{"id":2400}}})),
            Some("mayhem")
        );
        assert_eq!(
            mode(&json!({"gameData":{"queue":{"id":2403}}})),
            Some("mayhem")
        );
        assert_eq!(
            mode(&json!({"gameMode":"kiwi","mapNumber":12})),
            Some("mayhem")
        );
        assert_eq!(mode(&json!({"map":{"id":12}})), Some("aram"));
        assert_eq!(mode(&json!({"gameData":{"queue":{"id":420}}})), None)
    }
    #[test]
    fn loading_waits_for_start_before_ticking() {
        let mut timers = timers::Timers::default();
        for (time, start, loading) in [
            (0., false, true),
            (1., false, true),
            (0., true, false),
            (1.01, false, false),
        ] {
            let mut v = json!({"gameData":{"gameTime":time},"events":{"Events":[{"EventName":if start {"GameStart"}else{"Other"}}]},
                "activePlayer":{"riotId":"fixture"},"allPlayers":[{"team":"ORDER","riotId":"fixture","rawChampionName":"Character_Jinx_Name"}]});
            let mut frame = live(&v, &crate::snapshot()["db"]).unwrap();
            assert_eq!(frame["loading"], loading);
            let roster = json!({"id":222,"team":[1,2,3,4],"enemies":[{"id":5},{"id":6},{"id":7},{"id":8},{"id":9}]});
            frame = with_loading_roster(frame, Some(roster));
            assert_eq!(list(&frame["team"]).len() == 4, loading);
            assert_eq!(list(&frame["enemies"]).len() == 5, loading);
            if let Some(events) = timer_events(&frame, &mut v) {
                frame["timers"] = timers.tick(1, time, &events, None, (1., false));
            }
            assert_eq!(frame.get("timers").is_none(), loading);
        }
    }
    #[test]
    fn live_ally_and_enemy_scores_and_inventory() {
        let v = json!({"activePlayer":{"riotId":"fixture"},"allPlayers":[
          {"team":"ORDER","riotId":"fixture","rawChampionName":"Character_Jinx_Name"},
          {"team":"ORDER","rawChampionName":"Character_Ashe_Name","items":[{"itemID":3006},{"itemID":3031}],"level":14,"scores":{"kills":5,"deaths":3,"assists":12}},
          {"team":"CHAOS","rawChampionName":"Character_Lux_Name","items":[{"itemID":3089}],"level":13,"scores":{"kills":8,"deaths":2,"assists":11}}
        ]});
        let frame = live(&v, &crate::snapshot()["db"]).unwrap();
        assert_eq!(frame["team"], json!([22]));
        assert_eq!(
            frame["allies"],
            json!([{"id":22,"level":14,"owned":[3006,3031],"kills":5,"deaths":3,"assists":12}])
        );
        assert_eq!(
            frame["enemies"],
            json!([{"id":99,"level":13,"owned":[3089],"kills":8,"deaths":2,"assists":11}])
        );
    }
    #[test]
    fn tagged_player_beats_earlier_namesake_and_ambiguity_fails_closed() {
        let db = &crate::snapshot()["db"];
        let mut v = json!({"activePlayer":{"riotId":"Ace#HK2","riotIdGameName":"Ace"},"allPlayers":[
        {"team":"CHAOS","riotId":"Ace#HK1","riotIdGameName":"Ace","championName":"Lux","items":[{"itemID":3089}]},
        {"team":"ORDER","riotId":"Ace#HK2","riotIdGameName":"Ace","championName":"Jinx","items":[{"itemID":3031}]}]});
        let frame = live(&v, db).unwrap();
        assert_eq!(frame["id"], 222);
        assert_eq!(frame["owned"], json!([3031]));
        assert_eq!(frame["enemies"][0]["id"], 99);
        v["allPlayers"][1]["riotId"] = V::Null;
        v["allPlayers"][1]["riotIdTagLine"] = json!("HK2");
        v["activePlayer"] = json!({"riotIdGameName":"Ace","riotIdTagLine":"HK2"});
        assert_eq!(live(&v, db).unwrap()["id"], 222);
        v["activePlayer"] = json!({"riotIdGameName":"Ace"});
        assert!(live(&v, db).is_none());
        let mut wrong = v.clone();
        wrong["allPlayers"].as_array_mut().unwrap().pop();
        wrong["activePlayer"] = json!({"riotId":"Ace#HK2"});
        assert!(live(&wrong, db).is_none());
        v["allPlayers"][0]["riotId"] = json!("Ace#HK2");
        v["activePlayer"] = json!({"riotId":"Ace#HK2"});
        assert!(live(&v, db).is_none());
    }
    #[test]
    fn reject_spectator() {
        let db = &crate::snapshot()["db"];
        let mut v = json!({"activePlayer":{"error":"replay"},"allPlayers":[{"team":"ORDER","riotId":"fixture","riotIdGameName":"Player","rawChampionName":"Character_Jinx_Name","championName":"金克絲"}]});
        assert!(live(&v, db).is_none());
        v["activePlayer"]["riotIdGameName"] = json!("Player");
        assert_eq!(live(&v, db).unwrap()["id"], 222)
    }
    #[test]
    fn loading_requires_two_complete_teams_and_resolves_both_sides() {
        let db = &crate::snapshot()["db"];
        let roster = |ids: [u64; 5]| ids.map(|id| json!({"championId":id}));
        let mut flow = json!({"phase":"GameStart","gameData":{"teamOne":roster([54,61,157,432,222]),"teamTwo":roster([51,22,21,5,14])}});
        flow["gameData"]["teamTwo"][0]["summonerId"] = json!(7);
        flow["gameData"]["teamOne"][1]["puuid"] = json!("local");
        let prev = json!({"id":222});
        let loading = |v: &V, me: V| loading_frame(v, &me, &prev, db).unwrap();
        let frame = loading(&flow, json!({"summonerId":7}));
        assert_eq!(frame["phase"], "live");
        assert_eq!(frame["loading"], true);
        assert_eq!(frame["team"], json!([22, 21, 5, 14]));
        assert_eq!(list(&frame["enemies"]).len(), 5);
        assert_eq!(frame["enemies"][0], json!({"id":54,"owned":[]}));
        flow["phase"] = json!("Reconnect");
        assert_eq!(loading(&flow, json!({"puuid":"local"}))["id"], 61);
        flow["phase"] = json!("InProgress");
        assert_eq!(loading(&flow, V::Null)["id"], 222);
        assert!(loading_frame(&flow, &V::Null, &V::Null, db).is_none());
        for unknown in [0, 9999, 222] {
            flow["gameData"]["teamTwo"][0]["championId"] = json!(unknown);
            assert!(loading_frame(&flow, &V::Null, &prev, db).is_none());
        }
        flow["gameData"]["teamTwo"] = V::Null;
        assert!(loading_frame(&flow, &V::Null, &prev, db).is_none());
    }
    #[test]
    fn bench() {
        let v = selection(
            &json!({"localPlayerCellId":1,"myTeam":[{"cellId":0,"championId":54},{"cellId":1,"championId":222}],"benchChampions":[{"championId":99}]}),
        );
        assert_eq!(v["id"], 222);
        assert_eq!(v["bench"], json!([99]));
        assert_eq!(v["team"], json!([54]))
    }

    #[test]
    fn backend_uses_saved_preferences_and_blocks_removed_cores() {
        let seed = crate::snapshot();
        let mut db = seed["db"].clone();
        db["catalogLive"] = json!(true);
        let d = &seed["details"]["22"];
        let mut cfg = crate::store::Config::default();
        cfg.custom_styles
            .insert("mayhem:22".into(), "ult_haste".into());
        let pinned = checked_advice(&db, d, json!({"custom_style":"crit"}), &cfg).unwrap();
        assert_eq!(pinned["activeStyle"]["id"], "ult_haste");
        assert_ne!(
            checked_advice(&db, d, json!({"mode":"aram"}), &cfg).unwrap()["activeStyle"]["id"],
            "ult_haste"
        );
        cfg.custom_styles.clear();
        assert_eq!(
            checked_advice(&db, d, json!({}), &cfg).unwrap()["activeStyle"]["id"],
            "crit"
        );
        let p = json!({"style":"ult_haste"});
        db["item"].as_object_mut().unwrap().remove("2503");
        let a = checked_advice(&db, d, p.clone(), &cfg).unwrap();
        assert!(!ids(&a["build"]["late"]).contains(&2503));
        db["item"].as_object_mut().unwrap().remove("6696");
        let invalid = advisor::analyze(&db, d, &p);
        assert_eq!(invalid["activeStyle"]["health"]["status"], "invalid");
        assert_eq!(invalid["syncAllowed"], false);
        assert!(checked_advice(&db, d, p.clone(), &cfg).is_err());
        cfg.custom_styles
            .insert("mayhem:22".into(), "ult_haste".into());
        assert_ne!(
            checked_advice(&db, d, json!({}), &cfg).unwrap()["activeStyle"]["id"],
            "ult_haste"
        );
        db["catalogLive"] = json!(false);
        assert!(checked_advice(&db, d, p, &cfg).is_err());
    }
}
