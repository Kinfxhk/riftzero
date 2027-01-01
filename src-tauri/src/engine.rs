use crate::{
    App, Shared, advisor,
    data::*,
    lcu::{self, Api, Lcu},
    lockfile,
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
        .map_or(0, |x| n(&x["id"]))
}
fn inventory(p: &V) -> Vec<u64> {
    list(&p["items"])
        .iter()
        .map(|i| n(&i["itemID"]))
        .filter(|i| *i > 0)
        .collect()
}
fn tagged_id(player: &V) -> Option<(&str, &str)> {
    let split = |key: &str| s(&player[key]).trim().split_once('#');
    let game = s(&player["riotIdGameName"]).trim();
    let tag = s(&player["riotIdTagLine"]).trim();
    split("riotId")
        .or_else(|| (!game.is_empty() && !tag.is_empty()).then_some((game, tag)))
        .or_else(|| split("summonerName"))
        .filter(|(name, tag)| !name.is_empty() && !tag.is_empty())
}
fn player_names(player: &V) -> impl Iterator<Item = &str> {
    ["riotIdGameName", "riotId", "summonerName"]
        .into_iter()
        .filter_map(move |key| s(&player[key]).split('#').next())
        .map(str::trim)
        .filter(|name| !name.is_empty())
}
fn live_player<'a>(me: &V, players: &'a [V]) -> Option<&'a V> {
    let identity = tagged_id(me);
    if let Some((name, tag)) = identity
        && let Some(player) = players.iter().find(|p| {
            tagged_id(p).is_some_and(|(other, suffix)| {
                other.eq_ignore_ascii_case(name) && suffix.eq_ignore_ascii_case(tag)
            })
        })
    {
        return Some(player);
    }
    // Older payloads omit tags. A shared display name alone cannot identify the player.
    let mut matches = players.iter().filter(|p| {
        (identity.is_none() || tagged_id(p).is_none())
            && player_names(me).any(|name| player_names(p).any(|x| x.eq_ignore_ascii_case(name)))
    });
    let player = matches.next()?;
    matches.next().is_none().then_some(player)
}
fn live(v: &V, db: &V) -> Option<V> {
    let me = &v["activePlayer"];
    let players = list(&v["allPlayers"]);
    let p = live_player(me, players)?;
    let id = player_id(p, db);
    if id == 0 || !p["team"].is_string() {
        return None;
    }
    let mut enemies = vec![];
    let mut team = vec![];
    for other in players {
        let cid = player_id(other, db);
        if other["team"] != p["team"] {
            enemies.push(json!({"id":cid,"owned":inventory(other)}))
        } else if other != p {
            team.push(cid)
        }
    }
    let stats = &me["championStats"];
    Some(
        json!({"phase":"live","id":id,"team":team,"enemies":enemies,"owned":inventory(p),"gold":f(&me["currentGold"]).floor(),"level":me["level"].as_u64(),"dead":p["isDead"].as_bool(),"time":v["gameData"]["gameTime"].as_f64(),"crit":stats["critChance"].as_f64(),"ap":stats["abilityPower"].as_f64(),"speed":stats["attackSpeed"].as_f64()}),
    )
}
async fn live_data(state: &Shared) -> Option<V> {
    let response = state
        .local
        .get("https://127.0.0.1:2999/liveclientdata/allgamedata")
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
pub async fn monitor(app: App) {
    let state = app.state::<Shared>();
    let wake = Arc::new(Notify::new());
    let mut last = None;
    let mut ws = None::<tokio::task::JoinHandle<()>>;
    let mut prev = V::Null;
    let mut generation = 0;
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
            last = creds.clone();
        }
        let mut frame = json!({"phase":"idle","id":0});
        let mut connected = false;
        let mut tag = String::new();
        let mut queue = None;
        let mut probe = creds.is_none();
        if let Some(c) = &creds {
            let api = Lcu {
                c,
                http: &state.local,
                demo: &state.demo,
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
            connected = identity.is_ok_and(|v| n(&v["summonerId"]) > 0);
            if let Ok(flow) = flow {
                queue = mode(&flow);
                let phase = s(&flow["phase"]);
                probe =
                    matches!(phase, "GameStart" | "InProgress" | "Reconnect") && queue.is_some();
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
        if probe {
            if let Some(v) = live_data(&state).await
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
                frame = data;
                misses = 0;
            } else if prev["phase"] == "live" && misses < 2 {
                misses += 1;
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
        if frame != prev {
            *state.frame.write().await = frame.clone();
            let _ = app.emit_to("main", "match", frame.clone());
            if changed {
                tracing::info!(
                    phase = s(&frame["phase"]),
                    champ = n(&frame["id"]),
                    connected,
                    "session"
                );
                if let Some(tray) = app.tray_by_id("rz") {
                    let _ = tray.set_tooltip(Some(format!(
                        "RiftZero · {}",
                        if connected { "已連線" } else { "待機" }
                    )));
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
        next = (next + Duration::from_millis(1500))
            .max(tokio::time::Instant::now() + Duration::from_millis(100));
        tokio::select! {_=tokio::time::sleep_until(next)=>{},_=wake.notified()=>{sleep(Duration::from_millis(45)).await;next=tokio::time::Instant::now()}}
    }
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
    let mut last_shop = st.writes.lock().await;
    ensure!(!st.demo.load(Ordering::Acquire), "模擬模式不會寫入遊戲");
    let cfg = st.config.read().await.clone();
    let cred = lockfile::discover_lcu(&cfg.folder).context("沒有連接 League Client")?;
    let api = Lcu {
        c: &cred,
        http: &st.local,
        demo: &st.demo,
    };
    let frame = st.frame.read().await.clone();
    if matches!(cmd, "auto" | "pivot" | "runes" | "spells" | "swap" | "shop") {
        ensure!(p["generation"] == frame["generation"], "對戰狀態已更新")
    }
    let mut out = json!({"id":id,"time":chrono::Local::now().format("%H:%M:%S").to_string()});
    if cmd == "tab" {
        lcu::tab(&api).await?;
        out["tab"] = json!("ok");
        return Ok(out);
    }
    if matches!(cmd, "swap" | "auto" | "runes" | "spells") {
        let now = selection(
            &api.ok("GET", "/lol-champ-select/v1/session", V::Null)
                .await?,
        );
        ensure!(
            frame["phase"] == "select" && now["id"] == frame["id"],
            "已離開選角或英雄已更換"
        );
        if cmd == "swap" {
            ensure!(ids(&now["bench"]).contains(&id), "英雄已離開候選區");
            api.ok(
                "POST",
                &format!("/lol-champ-select/v1/session/bench/swap/{id}"),
                V::Null,
            )
            .await?;
            out["swap"] = json!(true);
            return Ok(out);
        }
        ensure!(n(&now["id"]) == id, "英雄已更換")
    }
    if cmd == "pivot" {
        ensure!(
            frame["phase"] == "live" && n(&frame["id"]) == id && cfg.auto_sync,
            "對戰已變更"
        )
    }
    if cmd == "shop" && matches!(s(&frame["phase"]), "select" | "live") && n(&frame["id"]) > 0 {
        ensure!(n(&frame["id"]) == id, "對戰進行中，僅可同步本場英雄出裝");
    }
    let db = st.db.read().await.clone();
    let champion = &db["champ"][id.to_string()];
    let b = &detail[mode];
    let auto = cmd == "auto";
    let name = s(&champion["name"]);
    // A delayed champ-select auto request must never undo a newer manual shop choice.
    if matches!(cmd, "pivot" | "shop")
        || auto && cfg.auto_sync && *last_shop != p["generation"].as_u64()
    {
        let patch = if mode == "mayhem" {
            detail["patch"].as_str().unwrap_or(s(&db["patch"]))
        } else {
            s(&db["dd"])
        };
        let mut inputs = p.clone();
        inputs["offer"] = json!([]);
        if !inputs["team"].is_array() && id == n(&frame["id"]) {
            inputs["team"] = frame["team"].clone();
        }
        let advice = advisor::analyze(&db, &detail, &inputs);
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
                    *last_shop = p["generation"].as_u64();
                }
                out["activeStyle"] = advice["activeStyle"].clone();
                out["method"] = json!(method);
                out["patch"] = json!(patch);
                if cfg.auto_switch_shop_tab {
                    out["tab"] = match lcu::tab(&api).await {
                        Ok(()) => json!("ok"),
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
    if cmd == "runes" || auto && cfg.auto_runes {
        out["runes"] = json!(
            lcu::runes(&api, &b["runes"], name)
                .await
                .map_or_else(|e| e.to_string(), |_| "ok".into())
        )
    }
    if cmd == "spells" || auto && cfg.auto_spells {
        if st.demo.load(Ordering::Acquire) || p["generation"] != st.frame.read().await["generation"]
        {
            return Ok(out);
        }
        let [a, b] = lcu::spells(&ids(&b["spells"]), &cfg.flash);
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
    fn reject_spectator() {
        let db = &crate::snapshot()["db"];
        let mut v = json!({"activePlayer":{"error":"replay"},"allPlayers":[{"team":"ORDER","riotId":"Player#TW2","riotIdGameName":"Player","rawChampionName":"Character_Jinx_Name","championName":"金克絲"}]});
        assert!(live(&v, db).is_none());
        v["activePlayer"]["riotIdGameName"] = json!("Player");
        assert_eq!(live(&v, db).unwrap()["id"], 222)
    }
    #[test]
    fn live_prefers_tagged_identity_and_rejects_ambiguous_names() {
        let db = &crate::snapshot()["db"];
        let mut v = json!({"allPlayers":[
            {"team":"CHAOS","riotId":"Player#TW1","riotIdGameName":"Player",
                "summonerName":"Player","championName":"Lux"},
            {"team":"ORDER","riotIdGameName":"Player","riotIdTagLine":"TW2",
                "summonerName":"Player","championName":"Jinx","items":[{"itemID":3031}]}
        ]});
        for me in [
            json!({"riotId":"Player#TW2","riotIdGameName":"Player","summonerName":"Player"}),
            json!({"riotIdGameName":"Player","riotIdTagLine":"tw2"}),
            json!({"summonerName":"Player#TW2"}),
        ] {
            v["activePlayer"] = me;
            let frame = live(&v, db).unwrap();
            assert_eq!(frame["id"], 222);
            assert_eq!(frame["owned"], json!([3031]));
            assert_eq!(frame["enemies"][0]["id"], 99);
        }
        v["activePlayer"] = json!({"riotIdGameName":"Player"});
        assert!(live(&v, db).is_none());
        v["allPlayers"].as_array_mut().unwrap().pop();
        v["activePlayer"] = json!({"riotId":"Player#TW2"});
        assert!(live(&v, db).is_none());
    }
    #[test]
    fn malformed_live_stats_do_not_reach_numeric_ui_fields() {
        let v = json!({
            "activePlayer":{"summonerName":"Player","level":{},"championStats":{"attackSpeed":"?"}},
            "allPlayers":[{"summonerName":"Player","team":"ORDER","championName":"Jinx"}]
        });
        let frame = live(&v, &crate::snapshot()["db"]).unwrap();
        assert!(frame["speed"].is_null() && frame["level"].is_null());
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
}
