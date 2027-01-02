use crate::advisor::items;
use crate::i18n::tr;
use crate::{data::*, lockfile::LcuCredentials, store};
use anyhow::{Context, Result, bail, ensure};
use futures_util::{SinkExt, StreamExt};
use rustls::{
    DigitallySignedStruct, Error, SignatureScheme,
    client::{
        WebPkiServerVerifier,
        danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    },
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use serde_json::json;
use std::{path::Path, sync::Arc, time::Duration};
use tokio_tungstenite::{
    Connector, connect_async_tls_with_config,
    tungstenite::{Message, client::IntoClientRequest},
};

// Only for the two loopback services. Authenticate the chain against Riot's CA,
// since the dynamically issued local certificate need not name the loopback IP.
#[derive(Debug)]
struct LocalRiot {
    roots: Arc<rustls::RootCertStore>,
    sig: Arc<WebPkiServerVerifier>,
}
impl ServerCertVerifier for LocalRiot {
    fn verify_server_cert(
        &self,
        end: &CertificateDer<'_>,
        inter: &[CertificateDer<'_>],
        name: &ServerName<'_>,
        _: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        if *name != ServerName::from(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)) {
            return Err(Error::General("loopback only".into()));
        }
        let cert = rustls::server::ParsedCertificate::try_from(end)?;
        rustls::client::verify_server_cert_signed_by_trust_anchor(
            &cert,
            &self.roots,
            inter,
            now,
            provider().signature_verification_algorithms.all,
        )?;
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.sig.verify_tls12_signature(m, c, d)
    }
    fn verify_tls13_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.sig.verify_tls13_signature(m, c, d)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.sig.supported_verify_schemes()
    }
}
// Keep the same ring provider used by reqwest on both cross and native builds.
// rustls 0.23 marks the ring constructor deprecated because it lacks PQ groups.
#[allow(deprecated)]
pub fn provider() -> rustls::crypto::CryptoProvider {
    rustls::crypto::ring::default_provider()
}
pub fn tls() -> Result<rustls::ClientConfig> {
    let mut roots = rustls::RootCertStore::empty();
    for cert in rustls_pemfile::certs(&mut &include_bytes!("../riotgames.pem")[..]) {
        roots.add(cert?)?
    }
    let roots = Arc::new(roots);
    let sig =
        WebPkiServerVerifier::builder_with_provider(roots.clone(), Arc::new(provider())).build()?;
    Ok(
        rustls::ClientConfig::builder_with_provider(Arc::new(provider()))
            .with_safe_default_protocol_versions()?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(LocalRiot { roots, sig }))
            .with_no_client_auth(),
    )
}
pub fn local_http() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(3))
        .use_preconfigured_tls(tls()?)
        .build()?)
}
pub async fn websocket(c: LcuCredentials, wake: Arc<tokio::sync::Notify>) {
    let mut delay = 1;
    loop {
        let connect = async {
            let mut req = c.ws_url().into_client_request()?;
            req.headers_mut()
                .insert("Authorization", c.auth_header().parse()?);
            let (mut stream, _) = connect_async_tls_with_config(
                req,
                None,
                true,
                Some(Connector::Rustls(Arc::new(tls()?))),
            )
            .await?;
            stream
                .send(Message::text(r#"[5,"OnJsonApiEvent"]"#))
                .await?;
            wake.notify_one();
            while let Some(msg) = stream.next().await {
                let m = msg?;
                if !m.is_text() {
                    continue;
                }
                delay = 1;
                let t = m.to_text()?;
                if t.contains("/lol-gameflow/v1/")
                    || t.contains("/lol-champ-select/v1/session")
                    || t.contains("ready-check")
                {
                    wake.notify_one()
                }
            }
            Ok::<_, anyhow::Error>(())
        };
        if let Err(e) = connect.await {
            tracing::debug!(%e,"LCU WebSocket")
        }
        tokio::time::sleep(Duration::from_secs(delay)).await;
        delay = (delay * 2).min(60);
    }
}
pub struct Lcu<'a> {
    pub c: &'a LcuCredentials,
    pub http: &'a reqwest::Client,
}
pub trait Api {
    fn call(
        &self,
        method: &str,
        path: &str,
        body: V,
    ) -> impl Future<Output = Result<(u16, V)>> + Send;
    fn ok(&self, method: &str, path: &str, body: V) -> impl Future<Output = Result<V>> + Send
    where
        Self: Sync,
    {
        async move {
            let (code, data) = self.call(method, path, body).await?;
            ensure!(
                (200..300).contains(&code),
                "LCU {method} {path} · HTTP {code}"
            );
            Ok(data)
        }
    }
}
impl Api for Lcu<'_> {
    async fn call(&self, method: &str, path: &str, body: V) -> Result<(u16, V)> {
        let mut r = self
            .http
            .request(method.parse()?, format!("{}{path}", self.c.base_url()))
            .header("Authorization", self.c.auth_header());
        if !body.is_null() {
            r = r.json(&body)
        }
        let resp = r.send().await?;
        let code = resp.status().as_u16();
        let data = resp.bytes().await?;
        Ok((code, serde_json::from_slice(&data).unwrap_or_default()))
    }
}
pub fn spells(raw: &[u64], flash: &str) -> [u64; 2] {
    let other = raw
        .iter()
        .copied()
        .find(|i| matches!(i, 1 | 3 | 6 | 7 | 13 | 14 | 21 | 32))
        .unwrap_or(32);
    if flash == "D" { [4, other] } else { [other, 4] }
}
fn block(label: String, items: Vec<u64>) -> V {
    let mut a: Vec<V> = vec![];
    for id in items {
        let key = id.to_string();
        if let Some(item) = a.iter_mut().find(|x| x["id"] == key) {
            item["count"] = json!(n(&item["count"]) + 1)
        } else {
            a.push(json!({"id":key,"count":1}))
        }
    }
    json!({"type":label,"items":a})
}
pub fn item_set(champ: &V, mode: &str, patch: &str, b: &V, advice: &V) -> Result<V> {
    ensure!(
        advice["syncAllowed"] != false && advice["activeStyle"]["health"]["syncAllowed"] != false,
        tr("核心裝備已失效")
    );
    let cid = n(&champ["id"]);
    ensure!(
        cid > 0
            && (!list(&b["core"]).is_empty()
                || advice["activeStyle"]["curated"] == true
                    && !list(&advice["build"]["core"]).is_empty()),
        tr("暫無可靠出裝，未寫入商店")
    );
    let name = s(&champ["name"]);
    let path = ids(&advice["build"]["path"]);
    let active = &advice["activeStyle"];
    let label = if !s(&active["label"]).is_empty() {
        s(&active["label"])
    } else if mode == "mayhem" {
        tr("海克斯大亂鬥")
    } else {
        tr("隨機單中")
    };
    let projected = |field: &str| {
        let v = &advice["build"][field];
        if v.is_array() { v } else { &b[field] }
    };
    let skills = list(projected("skills"))
        .iter()
        .map(s)
        .collect::<Vec<_>>()
        .join(" > ");
    let mut core = ids(projected("core"));
    let mut late = ids(projected("late"));
    let adapted =
        active["curated"] == true || (!path.is_empty() && !path.starts_with(&ids(&b["core"])));
    if !path.is_empty() && !advice["build"]["core"].is_array() {
        core = path.iter().take(3).copied().collect();
        late = path.iter().skip(3).take(8).copied().collect();
    }
    // Also guard callers exporting an older cached build with no projection.
    let mayhem = mode == "mayhem";
    let owned = buy_ids(&advice["build"]["owned"]);
    let picks = ids(&advice["build"]["questPicks"]);
    let boots = buy_ids(projected("boots"))
        .into_iter()
        .filter(|i| {
            items::boot(*i) && items::simulate(&owned, *i, &picks, mayhem).is_some_and(|p| p.fits)
        })
        .take(1)
        .collect::<Vec<_>>();
    let mut stock = boots
        .first()
        .and_then(|id| items::simulate(&owned, *id, &picks, mayhem))
        .map_or_else(|| owned.clone(), |tx| tx.inventory);
    let mut emitted = Vec::new();
    for section in [&mut core, &mut late] {
        section.iter_mut().for_each(|id| *id = buy_id(*id));
        section.retain(|id| {
            if !items::legendary(*id) || !items::purchase(*id, mayhem) || emitted.contains(id) {
                return false;
            }
            if !owned.contains(id) {
                let Some(tx) = items::simulate(&stock, *id, &picks, mayhem) else {
                    return false;
                };
                if !tx.fits {
                    return false;
                }
                stock = tx.inventory;
            }
            emitted.push(*id);
            true
        });
    }
    ensure!(!core.is_empty(), tr("暫無可靠出裝，未寫入商店"));
    let mut counter = Vec::new();
    for id in buy_ids(projected("counter")) {
        if items::boot(id) || owned.contains(&id) || counter.contains(&id) {
            continue;
        }
        if !stock.contains(&id) {
            let Some(tx) = items::simulate(&stock, id, &picks, mayhem) else {
                continue;
            };
            stock = tx.inventory;
        }
        counter.push(id);
    }
    let starter = items::opening(ids(projected("starter")), &owned, &picks, mayhem);
    let boot = b["bootWr"]
        .as_f64()
        .filter(|_| boots.first() == ids(&b["boots"]).first())
        .map(|x| format!(" ({:.1}%)", x * 100.))
        .unwrap_or_default();
    let stat = if adapted {
        tr(" · 動態調整").into()
    } else if let Some(w) = b["coreWr"].as_f64() {
        crate::i18n::render(
            " ({0}勝率 {1}% · {2}場)",
            &[
                format_args!(
                    "{}",
                    if b["single"] == true {
                        tr("熱門裝備參考 · ")
                    } else {
                        ""
                    }
                ),
                format_args!("{:.1}", w * 100.),
                format_args!("{}", n(&b["games"])),
            ],
        )
    } else {
        String::new()
    };
    let mut core_label =
        crate::i18n::render("③ 建議出裝順序 Core Build{0}", &[format_args!("{}", stat)]);
    if starter.is_empty() && !skills.is_empty() {
        core_label.push_str(&format!(" · {skills}"));
    }
    let mut blocks = vec![
        block(
            crate::i18n::render(
                "① 起手裝備 (1400G) · 技能主點 {0}",
                &[format_args!("{}", skills)],
            ),
            starter,
        ),
        block(
            crate::i18n::render("② 推薦鞋子{0}", &[format_args!("{}", boot)]),
            boots,
        ),
        block(core_label, core),
        block(tr("④ 後期成型與延伸裝備").into(), late),
        block(tr("⑤ 局勢針對裝（重傷 / 穿透 / 保命）").into(), counter),
    ];
    let end = &advice["build"]["endgame"];
    if end.is_object() {
        let mut options = Vec::new();
        let id = n(&end["replacementId"]);
        let kept = buy_ids(&advice["build"]["finalSlots"])
            .into_iter()
            .filter(|i| items::completed(*i))
            .collect::<Vec<_>>();
        if matches!(s(&end["action"]), "swap" | "save")
            && items::boot_swap(&kept, id, &picks, mayhem)
        {
            options.push(id);
        }
        let elixir = n(&end["consumableId"]);
        if matches!(elixir, 2138..=2140) && items::purchase(elixir, mayhem) {
            options.push(elixir);
        }
        // Auto-consumed stat rolls are intentionally outside the gear catalogue.
        if mayhem && end["anvilId"] == 6032 {
            options.push(6032);
        }
        blocks.push(block(tr("⑥ 滿裝換鞋 / 藥劑").into(), options));
    }
    Ok(
        json!({"uid":"riftzero-aram-current","title":format!("[RiftZero] {name} · {label} {patch}"),"associatedChampions":[cid],"associatedMaps":[12,11],"map":"any","mode":"any","sortrank":-1,"sortRank":-1,"startedFrom":"blank","type":"custom","preferredItemSlots":[],"blocks":blocks.into_iter().filter(|b|!list(&b["items"]).is_empty()).collect::<Vec<_>>() }),
    )
}
fn managed(set: &V) -> bool {
    let uid = s(&set["uid"]);
    uid == "riftzero-aram-current"
        || uid
            .strip_prefix("riftzero-aram-fallback-")
            .is_some_and(|raw| {
                raw.parse::<u64>()
                    .is_ok_and(|n| n > 0 && n.to_string() == raw)
            })
}
fn merge(mut old: V, set: &V) -> Result<V> {
    let sets = old
        .get_mut("itemSets")
        .and_then(V::as_array_mut)
        .context(tr("無法確認原有配置，已停止寫入"))?;
    sets.retain(|i| !managed(i));
    sets.insert(0, set.clone());
    old["timestamp"] = json!(chrono::Utc::now().timestamp_millis());
    Ok(old)
}
fn item_id_str(v: &V) -> String {
    v.as_str()
        .map(str::to_owned)
        .or_else(|| v.as_u64().map(|x| x.to_string()))
        .unwrap_or_default()
}
fn block_shape(x: &V) -> Vec<Vec<(String, u64)>> {
    list(&x["blocks"])
        .iter()
        .map(|b| {
            list(&b["items"])
                .iter()
                .map(|it| (item_id_str(&it["id"]), n(&it["count"]).max(1)))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
}
fn matches_written(x: &V, set: &V) -> bool {
    let cid = n(&set["associatedChampions"][0]);
    let same_id = managed(x) && x["uid"] == set["uid"] && x["title"] == set["title"];
    let champs = ids(&x["associatedChampions"]);
    let maps = ids(&x["associatedMaps"]);
    same_id
        && champs.contains(&cid)
        && (maps.is_empty() || maps.contains(&12))
        && list(&x["blocks"])
            .iter()
            .map(|b| &b["type"])
            .eq(list(&set["blocks"]).iter().map(|b| &b["type"]))
        && block_shape(x) == block_shape(set)
}
pub async fn sync(api: &(impl Api + Sync), sid: u64, mut set: V) -> Result<&'static str> {
    ensure!(sid > 0, tr("尚未登入"));
    let url = format!("/lol-item-sets/v1/item-sets/{sid}/sets");
    let old = api
        .ok("GET", &url, V::Null)
        .await
        .context(tr("讀取裝備配置失敗，已中止同步"))?;
    let existing_sets = list(&old["itemSets"]).to_vec();
    // Read-back must also account for personal sets, including large libraries using POST.
    let personal = existing_sets
        .iter()
        .filter(|x| !managed(x))
        .map(|x| (s(&x["uid"]).to_owned(), s(&x["title"]).to_owned()))
        .collect::<Vec<_>>();
    let merged = merge(old, &set)?;
    let (code, _) = api.call("PUT", &url, merged).await?;
    let method = match code {
        200..=299 => "PUT",
        413 => {
            let cid = n(&set["associatedChampions"][0]);
            set["uid"] = json!(format!("riftzero-aram-fallback-{cid}"));
            if existing_sets
                .iter()
                .any(|x| managed(x) && matches_written(x, &set))
            {
                return Ok("EXISTING");
            }
            if existing_sets
                .iter()
                .any(|x| managed(x) && ids(&x["associatedChampions"]).contains(&cid))
            {
                bail!(tr(
                    "雲端裝備庫過大且已有舊版 RiftZero 配置，請先於客戶端刪除部分舊裝備頁"
                ));
            }
            api.ok("POST", &url, set.clone()).await?;
            "POST"
        }
        _ => bail!(
            "{}",
            crate::i18n::render("裝備同步失敗 · HTTP {0}", &[format_args!("{}", code)])
        ),
    };
    let fresh = api.ok("GET", &url, V::Null).await?;
    let mut remaining = list(&fresh["itemSets"])
        .iter()
        .filter(|x| !managed(x))
        .collect::<Vec<_>>();
    for (uid, title) in personal {
        let i = remaining
            .iter()
            .position(|x| {
                if uid.is_empty() {
                    x["title"] == title
                } else {
                    x["uid"] == uid
                }
            })
            .context(tr("回讀時缺少原有個人配置，請檢查客戶端"))?;
        remaining.swap_remove(i);
    }
    ensure!(
        list(&fresh["itemSets"])
            .iter()
            .any(|x| matches_written(x, &set)),
        tr("無法回讀核實配置，請手動檢查商店")
    );
    Ok(method)
}
fn parse_tab(v: &V) -> Option<(u64, bool)> {
    if let Some(n) = v.as_u64() {
        Some((n, false))
    } else {
        v.as_str()
            .and_then(|x| x.trim().parse::<u64>().ok())
            .map(|s| (s, true))
    }
}
/// Read only the game HUD section. Missing or invalid individual values fall
/// back to game.cfg, without depending on the shop-tab write path.
pub fn read_minimap_prefs(install_dir: &Path) -> (f64, bool) {
    let dir = install_dir.join("Config");
    let mut scale = None;
    let mut flip = None;
    let mut apply = |k: &str, value: &str| {
        let v = value.trim().trim_matches('"');
        if k.trim().eq_ignore_ascii_case("MinimapScale") {
            if let Ok(x) = v.parse::<f64>()
                && x.is_finite()
            {
                scale = Some(x.clamp(0., 3.5));
            }
        } else if k.trim().eq_ignore_ascii_case("FlipMiniMap") {
            match v.to_ascii_lowercase().as_str() {
                "true" | "1" => flip = Some(true),
                "false" | "0" => flip = Some(false),
                _ => {}
            }
        }
    };
    if let Ok(raw) = std::fs::read_to_string(dir.join("game.cfg")) {
        let mut hud = false;
        for line in raw.trim_start_matches('\u{feff}').lines().map(str::trim) {
            if line.starts_with('[') {
                hud = line.eq_ignore_ascii_case("[HUD]");
            } else if hud && let Some((k, v)) = line.split_once('=') {
                apply(k, v);
            }
        }
    }
    if let Ok(raw) = std::fs::read_to_string(dir.join("PersistedSettings.json"))
        && let Ok(doc) = serde_json::from_str::<V>(raw.trim_start_matches('\u{feff}'))
    {
        for setting in list(&doc["files"])
            .iter()
            .filter(|f| s(&f["name"]).eq_ignore_ascii_case("Game.cfg"))
            .flat_map(|f| list(&f["sections"]))
            .filter(|sec| s(&sec["name"]).eq_ignore_ascii_case("HUD"))
            .flat_map(|sec| list(&sec["settings"]))
        {
            apply(s(&setting["name"]), &setting["value"].to_string());
        }
    }
    (scale.unwrap_or(1.), flip.unwrap_or(false))
}

fn patch_persisted_settings(path: &Path) -> Result<bool> {
    if !path.exists() {
        return Ok(false);
    }
    ensure!(
        !std::fs::metadata(path)?.permissions().readonly(),
        tr("PersistedSettings.json 為唯讀，無法自動切換商店分頁")
    );
    let raw = std::fs::read_to_string(path).context(tr("無法讀取 PersistedSettings.json"))?;
    let mut doc: V = serde_json::from_str(&raw).context(tr("PersistedSettings.json 格式異常"))?;
    let files = doc
        .get_mut("files")
        .and_then(V::as_array_mut)
        .context(tr("PersistedSettings.json 缺少 files 欄位"))?;
    let game_cfg = files
        .iter_mut()
        .find(|f| s(&f["name"]).eq_ignore_ascii_case("Game.cfg"))
        .context(tr("PersistedSettings.json 缺少 Game.cfg 區塊"))?;
    let sections = game_cfg
        .get_mut("sections")
        .and_then(V::as_array_mut)
        .context(tr("PersistedSettings.json 缺少 sections 欄位"))?;
    let shop = if let Some(sec) = sections
        .iter_mut()
        .find(|sec| s(&sec["name"]) == "ItemShop")
    {
        sec
    } else {
        sections.push(json!({"name":"ItemShop","settings":[]}));
        sections.last_mut().unwrap()
    };
    let settings = shop
        .get_mut("settings")
        .and_then(V::as_array_mut)
        .context(tr("ItemShop 缺少 settings 欄位"))?;
    let mut changed = false;
    if let Some(entry) = settings
        .iter_mut()
        .find(|st| s(&st["name"]) == "CurrentTab")
    {
        if s(&entry["value"]) != "2" {
            entry["value"] = json!("2");
            changed = true;
        }
    } else {
        settings.push(json!({"name":"CurrentTab","value":"2"}));
        changed = true;
    }
    if changed {
        let out = serde_json::to_string_pretty(&doc)?;
        store::atomic(path, out.as_bytes()).context(tr("寫入 PersistedSettings.json 失敗"))?;
        let verify: V = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        let ok = list(&verify["files"])
            .iter()
            .find(|f| s(&f["name"]).eq_ignore_ascii_case("Game.cfg"))
            .and_then(|f| {
                list(&f["sections"])
                    .iter()
                    .find(|sec| s(&sec["name"]) == "ItemShop")
            })
            .and_then(|sec| {
                list(&sec["settings"])
                    .iter()
                    .find(|st| s(&st["name"]) == "CurrentTab")
            })
            .is_some_and(|st| s(&st["value"]) == "2");
        ensure!(ok, tr("PersistedSettings.json 回讀驗證失敗"));
    }
    Ok(true)
}
fn patch_game_cfg(path: &Path) -> Result<bool> {
    if !path.exists() {
        return Ok(false);
    }
    ensure!(
        !std::fs::metadata(path)?.permissions().readonly(),
        tr("game.cfg 為唯讀，無法自動切換商店分頁")
    );
    let raw = std::fs::read_to_string(path).context(tr("無法讀取 game.cfg"))?;
    let eol = if raw.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = raw.lines().map(str::to_owned).collect();
    let mut in_shop = false;
    let mut saw_shop = false;
    let mut insert_at = None;
    let mut found_key = false;
    let mut changed = false;
    for (idx, line) in lines.iter_mut().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_shop && !found_key {
                insert_at = Some(idx);
            }
            in_shop = trimmed.eq_ignore_ascii_case("[ItemShop]");
            saw_shop |= in_shop;
            continue;
        }
        if in_shop
            && let Some((k, v)) = trimmed.split_once('=')
            && k.trim().eq_ignore_ascii_case("CurrentTab")
        {
            found_key = true;
            if v.trim() != "2" {
                *line = "CurrentTab=2".into();
                changed = true;
            }
            break;
        }
    }
    if !found_key {
        changed = true;
        if let Some(pos) = insert_at {
            lines.insert(pos, "CurrentTab=2".into());
        } else if saw_shop {
            lines.push("CurrentTab=2".into());
        } else {
            if !lines.is_empty() && !lines.last().unwrap().is_empty() {
                lines.push(String::new());
            }
            lines.push("[ItemShop]".into());
            lines.push("CurrentTab=2".into());
        }
    }
    if changed {
        let mut out = lines.join(eol);
        if raw.ends_with('\n') || !out.is_empty() {
            out.push_str(eol);
        }
        store::atomic(path, out.as_bytes()).context(tr("寫入 game.cfg 失敗"))?;
        let verify = std::fs::read_to_string(path)?;
        let mut in_s = false;
        let ok = verify.lines().any(|l| {
            let t = l.trim();
            if t.starts_with('[') && t.ends_with(']') {
                in_s = t.eq_ignore_ascii_case("[ItemShop]");
                false
            } else {
                in_s && t.split_once('=').is_some_and(|(k, v)| {
                    k.trim().eq_ignore_ascii_case("CurrentTab") && v.trim() == "2"
                })
            }
        });
        ensure!(ok, tr("game.cfg 回讀驗證失敗"));
    }
    Ok(true)
}
pub async fn tab(api: &(impl Api + Sync), install_dir: Option<&Path>) -> Result<&'static str> {
    let url = "/lol-game-settings/v1/game-settings";
    let old = api.ok("GET", url, V::Null).await?;
    if let Some((current, as_str)) = parse_tab(&old["ItemShop"]["CurrentTab"]) {
        if current != 2 {
            let target = if as_str { json!("2") } else { json!(2) };
            api.ok("PATCH", url, json!({"ItemShop":{"CurrentTab":target}}))
                .await?;
            api.ok("POST", "/lol-game-settings/v1/save", json!({}))
                .await?;
            let saved = api.ok("GET", url, V::Null).await?;
            let verified = parse_tab(&saved["ItemShop"]["CurrentTab"]).map(|(n, _)| n);
            ensure!(
                verified == Some(2),
                tr("客戶端未保留自訂裝備分頁，請手動切換")
            );
        }
        return Ok("ok");
    }
    let dir = install_dir.context(tr("客戶端未公開 CurrentTab，請手動切到自訂裝備"))?;
    let cfg_dir = dir.join("Config");
    let persisted = patch_persisted_settings(&cfg_dir.join("PersistedSettings.json"))?;
    let game_cfg = patch_game_cfg(&cfg_dir.join("game.cfg"))?;
    ensure!(
        persisted || game_cfg,
        tr("客戶端未公開 CurrentTab 且找不到本機設定檔，請手動切到自訂裝備")
    );
    Ok("local")
}
pub fn valid_runes(rune: &V) -> bool {
    list(&rune["selectedPerkIds"]).len() == 9
        && list(&rune["selectedPerkIds"]).iter().all(|v| n(v) > 0)
        && n(&rune["primaryStyleId"]) > 0
        && n(&rune["subStyleId"]) > 0
        && rune["primaryStyleId"] != rune["subStyleId"]
}
pub async fn runes(
    api: &(impl Api + Sync),
    rune: &V,
    name: &str,
    dir: &Path,
    sid: u64,
) -> Result<()> {
    ensure!(sid > 0, tr("尚未登入"));
    let receipt = store::RunePage::read(dir, sid);
    ensure!(valid_runes(rune), tr("符文資料不完整"));
    let url = "/lol-perks/v1/pages";
    let pages = api.ok("GET", url, V::Null).await?;
    let arr = pages.as_array().context(tr("無法讀取符文頁"))?;
    let mut page = rune.clone();
    let generated = format!("[RiftZero] {name}");
    page["name"] = json!(generated);
    page["current"] = json!(true);
    let id = if let Some(id) = arr
        .iter()
        .find(|p| {
            p["isEditable"] == true
                && receipt
                    .as_ref()
                    .is_some_and(|r| r.id > 0 && p["id"] == r.id && p["name"] == r.name)
        })
        .and_then(|p| p["id"].as_u64())
    {
        api.ok("PUT", &format!("{url}/{id}"), page).await?;
        id
    } else {
        let inv = api.ok("GET", "/lol-perks/v1/inventory", V::Null).await?;
        ensure!(
            n(&inv["ownedPageCount"])
                > arr.iter().filter(|p| p["isEditable"] == true).count() as u64,
            tr("符文頁已滿或容量未知，請預留一頁")
        );
        let new = api.ok("POST", url, page).await?;
        new["id"].as_u64().context(tr("未回傳新增符文頁編號"))?
    };
    ensure!(id > 0, tr("未回傳新增符文頁編號"));
    store::RunePage {
        id,
        name: generated,
    }
    .save(dir, sid)?;
    api.ok("PUT", "/lol-perks/v1/currentpage", json!(id))
        .await?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::Mutex;
    #[derive(Default)]
    struct Mock {
        results: Mutex<VecDeque<(u16, V)>>,
        requests: Mutex<Vec<(String, String, V)>>,
    }
    impl Mock {
        fn new(r: Vec<(u16, V)>) -> Self {
            Self {
                results: Mutex::new(r.into()),
                ..Default::default()
            }
        }
        fn calls(&self) -> Vec<(String, String, V)> {
            self.requests
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone()
        }
    }
    impl Api for Mock {
        async fn call(&self, m: &str, p: &str, b: V) -> Result<(u16, V)> {
            self.requests
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push((m.into(), p.into(), b));
            self.results
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .pop_front()
                .context("transport error")
        }
    }
    #[test]
    fn hud_prefs_are_read_only_and_fallback_per_setting() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("Config");
        std::fs::create_dir(&dir).unwrap();
        let read = || read_minimap_prefs(root.path());
        assert_eq!(read(), (1., false));
        let ini = "[HUD]\nMinimapScale=2.25\nFlipMiniMap=1\n[General]\nMinimapScale=0";
        std::fs::write(dir.join("game.cfg"), ini).unwrap();
        assert_eq!(read(), (2.25, true));
        let doc = dir.join("PersistedSettings.json");
        std::fs::write(&doc, "broken").unwrap();
        assert_eq!(read(), (2.25, true));
        for (value, expected) in [
            (json!("0.85"), 0.85),
            (json!(6), 3.5),
            (json!(-1), 0.),
            (json!("NaN"), 2.25),
        ] {
            let raw = json!({"files":[{"name":"Game.cfg","sections":[{"name":"HUD","settings":[
                {"name":"MinimapScale","value":value},{"name":"FlipMiniMap","value":false}
            ]}]}]})
            .to_string();
            std::fs::write(&doc, &raw).unwrap();
            assert_eq!(read(), (expected, false));
            assert_eq!(std::fs::read_to_string(&doc).unwrap(), raw);
        }
        assert_eq!(std::fs::read_to_string(dir.join("game.cfg")).unwrap(), ini);
    }
    fn sample() -> V {
        let x = crate::snapshot();
        item_set(
            &x["db"]["champ"]["222"],
            "mayhem",
            "16.24",
            &x["details"]["222"]["mayhem"],
            &V::Null,
        )
        .unwrap()
    }

    #[test]
    fn hybrid_shop_in_both_queues() {
        let seed = crate::snapshot();
        let det = &seed["details"]["22"];
        for mode in ["aram", "mayhem"] {
            let a = crate::advisor::analyze(
                &seed["db"],
                det,
                &json!({"mode":mode,"style":"ult_haste"}),
            );
            let set = item_set(&seed["db"]["champ"]["22"], mode, "16.24", &det[mode], &a).unwrap();
            assert_eq!(set["title"], "[RiftZero] 艾希 · 主R大招流 16.24");
            assert!(s(&set["blocks"][0]["type"]).contains("W > Q > E"));
            for (i, field) in ["starter", "boots", "core", "late", "counter"]
                .iter()
                .enumerate()
            {
                let actual = block_shape(&set)[i]
                    .iter()
                    .map(|x| x.0.parse::<u64>().unwrap())
                    .collect::<Vec<_>>();
                assert_eq!(actual, ids(&a["build"][*field]));
            }
        }
    }
    #[test]
    fn endgame_block_validates_queue_and_replacement() {
        let seed = crate::snapshot();
        let d = &seed["details"]["222"];
        for mode in ["aram", "mayhem"] {
            let mut a = crate::advisor::analyze(&seed["db"], d, &json!({"mode":mode}));
            let block = |a: &V| {
                let set =
                    item_set(&seed["db"]["champ"]["222"], mode, "16.24", &d[mode], a).unwrap();
                let last = list(&set["blocks"]).last().unwrap();
                assert_eq!(last["type"], "⑥ 滿裝換鞋 / 藥劑");
                list(&last["items"])
                    .iter()
                    .map(|row| s(&row["id"]).parse::<u64>().unwrap())
                    .collect::<Vec<_>>()
            };
            let end = &a["build"]["endgame"];
            let ids = block(&a);
            assert!(ids.contains(&2140));
            assert_eq!(ids.contains(&6032), mode == "mayhem");
            if end["action"] == "keep" {
                assert_eq!(ids[0], 2140);
            } else {
                assert_eq!(ids[0], n(&end["replacementId"]));
            }
            for banned in [3026, n(&a["build"]["path"][0])] {
                a["build"]["endgame"]["replacementId"] = json!(banned);
                assert!(!block(&a).contains(&banned));
            }
        }
    }
    #[test]
    fn style_controls_shop_title_core_boots_and_extensions() {
        let seed = crate::snapshot();
        let db = &seed["db"];
        let det = &seed["details"]["54"];
        for p in [
            json!({"style":"tank"}),
            json!({"style":"auto","team":[21,22,51,222]}),
            json!({"picked":[3049]}),
        ] {
            let advice = crate::advisor::analyze(db, det, &p);
            let set = item_set(
                &db["champ"]["54"],
                "mayhem",
                "16.24",
                &det["mayhem"],
                &advice,
            )
            .unwrap();
            assert_eq!(set["title"], "[RiftZero] 墨菲特 · 護甲坦克 16.24");
            let shape = block_shape(&set);
            let ids_at = |i: usize| {
                shape[i]
                    .iter()
                    .map(|x| x.0.parse::<u64>().unwrap())
                    .collect::<Vec<_>>()
            };
            assert_eq!(ids_at(1), ids(&advice["build"]["boots"]));
            assert!(!ids_at(1).contains(&3020));
            assert_eq!(ids_at(2), vec![3084, 2502, 3075]);
            assert_eq!(ids_at(3), ids(&advice["build"]["path"])[3..]);
            assert!(!ids_at(3).contains(&3118));
        }
    }
    #[test]
    fn riot_ca() {
        assert!(tls().is_ok())
    }
    #[test]
    fn flash() {
        assert_eq!(spells(&[6, 4], "D"), [4, 6]);
        assert_eq!(spells(&[4, 11], "F"), [32, 4]);
        assert_eq!(spells(&[12, 4], "D"), [4, 32])
    }
    #[test]
    fn preserves_sets() {
        let a = sample();
        let m=merge(json!({"itemSets":[{"uid":"riftzero-old"},{"title":"[RiftZero] X"},{"title":"My [RiftZero]"}],"accountId":123}),&a).unwrap();
        assert_eq!(m["accountId"], 123);
        assert_eq!(list(&m["itemSets"]).len(), 4);
        assert_eq!(m["itemSets"][0], a);
        assert_eq!(a["associatedMaps"], json!([12, 11]));
        assert_eq!(list(&a["blocks"]).len(), 5);
        assert_eq!(a["blocks"][0]["items"][1]["count"], 2)
    }
    #[tokio::test]
    async fn personal_titles_and_unknown_uids_survive_and_stale_labels_fail_413() {
        let set = sample();
        let personal = json!({"uid":"mine","title":"[RiftZero] my custom"});
        let old = json!({"itemSets":[personal,{"uid":"riftzero-aram-fallback-mine"},{"uid":"riftzero-aram-fallback-22"},set]});
        let merged = merge(old, &set).unwrap();
        assert_eq!(list(&merged["itemSets"]).len(), 3);
        assert_eq!(merged["itemSets"][1], personal);
        assert_eq!(merged["itemSets"][2]["uid"], "riftzero-aram-fallback-mine");
        let mut fallback = set.clone();
        fallback["uid"] = json!("riftzero-aram-fallback-222");
        for field in ["title", "skills"] {
            let mut stale = fallback.clone();
            if field == "title" {
                stale["title"] = json!("[RiftZero] old")
            } else {
                stale["blocks"][0]["type"] = json!("old WQE")
            }
            assert!(!matches_written(&stale, &fallback));
            let api = Mock::new(vec![
                (200, json!({"itemSets":[stale,personal]})),
                (413, V::Null),
            ]);
            assert!(sync(&api, 3, set.clone()).await.is_err());
            assert_eq!(api.calls().len(), 2);
        }
    }
    #[test]
    fn export_filters_cached_exclusivity_queue_and_tear_ids() {
        let seed = crate::snapshot();
        let b = json!({"starter":[3184,2003],"boots":[3006,3020],"core":[2530,3003,3302],"late":[3033,3135,123430,3074,3748],"counter":[3156,3036,3137]});
        let set = item_set(
            &seed["db"]["champ"]["222"],
            "aram",
            "16.24",
            &b,
            &json!({"build":{"owned":[6673]}}),
        )
        .unwrap();
        let flat = block_shape(&set)
            .into_iter()
            .flatten()
            .map(|i| i.0.parse::<u64>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(flat, vec![3184, 2003, 3006, 2526, 3302, 3074]);
        let minimal = json!({"core":[3031],"skills":["W","Q","E"]});
        let no_starter = item_set(
            &seed["db"]["champ"]["222"],
            "aram",
            "16.24",
            &minimal,
            &V::Null,
        )
        .unwrap();
        assert!(s(&no_starter["blocks"][0]["type"]).contains("W > Q > E"));
    }
    #[tokio::test]
    async fn renamed_or_untracked_pages_are_never_reused() {
        let dir = tempfile::tempdir().unwrap();
        let rune = &crate::snapshot()["details"]["222"]["mayhem"]["runes"];
        let api = Mock::new(vec![
            (
                200,
                json!([{"id":8,"isEditable":true,"name":"[RiftZero] mine"}]),
            ),
            (200, json!({"ownedPageCount":2})),
            (200, json!({"id":9})),
            (200, V::Null),
        ]);
        runes(&api, rune, "X", dir.path(), 1).await.unwrap();
        assert_eq!(api.calls()[2].0, "POST");
        assert_eq!(store::RunePage::read(dir.path(), 1).unwrap().id, 9);
        assert!(store::RunePage::read(dir.path(), 2).is_none());
        let api = Mock::new(vec![
            (
                200,
                json!([{"id":9,"isEditable":true,"name":"[RiftZero] renamed"}]),
            ),
            (200, json!({"ownedPageCount":1})),
        ]);
        assert!(runes(&api, rune, "Y", dir.path(), 1).await.is_err());
        assert!(api.calls().iter().all(|c| c.0 == "GET"));
    }
    #[tokio::test]
    async fn abort_without_get() {
        for r in [
            vec![],
            vec![(503, json!({"itemSets":[]}))],
            vec![(200, json!({}))],
            vec![(200, json!({"itemSets":{}}))],
        ] {
            let api = Mock::new(r);
            assert!(sync(&api, 1, sample()).await.is_err());
            assert_eq!(api.calls().len(), 1)
        }
    }
    #[tokio::test]
    async fn fallback_413() {
        let mut set = sample();
        set["uid"] = json!("riftzero-aram-fallback-222");
        let api = Mock::new(vec![
            (200, json!({"itemSets":[]})),
            (413, V::Null),
            (201, V::Null),
            (200, json!({"itemSets":[set]})),
        ]);
        assert_eq!(sync(&api, 3, sample()).await.unwrap(), "POST");
        assert_eq!(api.calls()[2].2, set);
        assert_eq!(api.calls()[3].0, "GET")
    }
    #[tokio::test]
    async fn stale_verification() {
        let api = Mock::new(vec![
            (200, json!({"itemSets":[]})),
            (204, V::Null),
            (200, json!({"itemSets":[]})),
        ]);
        assert!(sync(&api, 3, sample()).await.is_err())
    }
    #[tokio::test]
    async fn patch() {
        let api = Mock::new(vec![
            (200, json!({"ItemShop":{"CurrentTab":0}})),
            (204, V::Null),
            (204, V::Null),
            (200, json!({"ItemShop":{"CurrentTab":2}})),
        ]);
        assert_eq!(tab(&api, None).await.unwrap(), "ok");
        assert_eq!(api.calls()[1].2, json!({"ItemShop":{"CurrentTab":2}}));
        assert!(api.calls()[2].1.ends_with("/save"));
        assert_eq!(api.calls()[2].2, json!({}));
    }
    #[tokio::test]
    async fn patch_string_tab() {
        let api = Mock::new(vec![
            (200, json!({"ItemShop":{"CurrentTab":"0"}})),
            (204, V::Null),
            (204, V::Null),
            (200, json!({"ItemShop":{"CurrentTab":"2"}})),
        ]);
        assert_eq!(tab(&api, None).await.unwrap(), "ok");
        assert_eq!(api.calls()[1].2, json!({"ItemShop":{"CurrentTab":"2"}}));
        assert_eq!(api.calls()[2].2, json!({}));
    }
    #[tokio::test]
    async fn lost_personal_set_prevents_success_badge() {
        let api = Mock::new(vec![
            (200, json!({"itemSets":[{"uid":"mine","title":"Personal"}]})),
            (204, V::Null),
            (200, json!({"itemSets":[sample()]})),
        ]);
        let err = sync(&api, 3, sample()).await.unwrap_err();
        assert!(err.to_string().contains("個人配置"));
        assert_eq!(api.calls().len(), 3);
    }
    #[tokio::test]
    async fn unpersisted_tab_is_not_reported_as_ready() {
        let old = json!({"ItemShop":{"CurrentTab":0}});
        let api = Mock::new(vec![
            (200, old.clone()),
            (204, V::Null),
            (204, V::Null),
            (200, old),
        ]);
        assert!(tab(&api, None).await.is_err());
        assert_eq!(api.calls()[3].0, "GET")
    }
    #[tokio::test]
    async fn unsupported_and_already_set() {
        for v in [json!({}), json!({"ItemShop":{"CurrentTab":2}})] {
            let api = Mock::new(vec![(200, v.clone())]);
            assert_eq!(tab(&api, None).await.is_ok(), v["ItemShop"].is_object());
            assert_eq!(api.calls().len(), 1)
        }
    }
    #[tokio::test]
    async fn tab_falls_back_to_local_persisted_and_game_cfg() {
        let tmp = std::env::temp_dir().join(format!("rz-tab-test-{}", std::process::id()));
        let cfg = tmp.join("Config");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&cfg).unwrap();
        let persisted = cfg.join("PersistedSettings.json");
        let game_cfg = cfg.join("game.cfg");
        std::fs::write(
            &persisted,
            serde_json::to_string_pretty(&json!({
                "files": [{
                    "name": "Game.cfg",
                    "sections": [
                        {"name": "HUD", "settings": [{"name": "ShopScale", "value": "0.5"}]},
                        {"name": "ItemShop", "settings": [
                            {"name": "NativeOffsetX", "value": "0.08"},
                            {"name": "CurrentTab", "value": "0"}
                        ]}
                    ]
                }]
            }))
            .unwrap(),
        )
        .unwrap();
        std::fs::write(
            &game_cfg,
            "[General]\r\nWidth=3840\r\n[ItemShop]\r\nNativeOffsetX=0.08\r\nCurrentTab=0\r\n[HUD]\r\nScale=1\r\n",
        )
        .unwrap();
        let api = Mock::new(vec![(200, json!({"HUD": {}, "General": {}}))]);
        assert_eq!(tab(&api, Some(&tmp)).await.unwrap(), "local");
        let after_json: V =
            serde_json::from_str(&std::fs::read_to_string(&persisted).unwrap()).unwrap();
        assert_eq!(
            after_json["files"][0]["sections"][1]["settings"][1]["value"],
            "2"
        );
        assert_eq!(
            after_json["files"][0]["sections"][0]["settings"][0]["value"],
            "0.5"
        );
        let after_cfg = std::fs::read_to_string(&game_cfg).unwrap();
        assert!(after_cfg.contains("CurrentTab=2\r\n"));
        assert!(after_cfg.contains("Width=3840\r\n"));
        let _ = std::fs::remove_dir_all(&tmp);
    }
    #[tokio::test]
    async fn tab_creates_missing_itemshop_section_in_local_configs() {
        let tmp = std::env::temp_dir().join(format!("rz-tab-create-{}", std::process::id()));
        let cfg = tmp.join("Config");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&cfg).unwrap();
        std::fs::write(
            cfg.join("PersistedSettings.json"),
            r#"{"files":[{"name":"Game.cfg","sections":[]}]}"#,
        )
        .unwrap();
        std::fs::write(cfg.join("game.cfg"), "[General]\nWidth=1920\n").unwrap();
        let api = Mock::new(vec![(200, json!({}))]);
        assert_eq!(tab(&api, Some(&tmp)).await.unwrap(), "local");
        let after_cfg = std::fs::read_to_string(cfg.join("game.cfg")).unwrap();
        assert!(after_cfg.contains("[ItemShop]\nCurrentTab=2\n"));
        let after_json: V = serde_json::from_str(
            &std::fs::read_to_string(cfg.join("PersistedSettings.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            after_json["files"][0]["sections"][0]["settings"][0]["value"],
            "2"
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }
    #[tokio::test]
    async fn full_pages_never_delete() {
        let dir = tempfile::tempdir().unwrap();
        let api = Mock::new(vec![
            (200, json!([{"name":"mine","isEditable":true}])),
            (200, json!({"ownedPageCount":1})),
        ]);
        assert!(
            runes(
                &api,
                &crate::snapshot()["details"]["222"]["mayhem"]["runes"],
                "X",
                dir.path(),
                1
            )
            .await
            .is_err()
        );
        assert!(api.calls().iter().all(|x| x.0 == "GET"))
    }
    #[tokio::test]
    async fn reuse_page() {
        let dir = tempfile::tempdir().unwrap();
        store::RunePage {
            id: 8,
            name: "[RiftZero]".into(),
        }
        .save(dir.path(), 1)
        .unwrap();
        let api = Mock::new(vec![
            (200, json!([{"name":"[RiftZero]","isEditable":true,"id":8}])),
            (200, V::Null),
            (200, V::Null),
        ]);
        runes(
            &api,
            &crate::snapshot()["details"]["222"]["mayhem"]["runes"],
            "X",
            dir.path(),
            1,
        )
        .await
        .unwrap();
        assert!(api.calls()[1].1.ends_with("/8"));
        assert_eq!(api.calls()[2].2, 8)
    }

    #[tokio::test]
    async fn put_verifies_current_champion_and_maps() {
        let mut wrong = sample();
        wrong["associatedMaps"] = json!([11]);
        for (set, success) in [(sample(), true), (wrong, false)] {
            let api = Mock::new(vec![
                (200, json!({"itemSets":[{"title":"personal"}]})),
                (204, V::Null),
                (200, json!({"itemSets":[set,{"title":"personal"}]})),
            ]);
            assert_eq!(sync(&api, 3, sample()).await.is_ok(), success);
            let calls = api.calls();
            assert_eq!(calls[1].0, "PUT");
            assert_eq!(calls[1].2["itemSets"][1]["title"], "personal");
        }
    }
    #[tokio::test]
    async fn failed_put_never_posts_unless_413() {
        let api = Mock::new(vec![(200, json!({"itemSets":[]})), (500, V::Null)]);
        assert!(sync(&api, 3, sample()).await.is_err());
        assert_eq!(api.calls().len(), 2)
    }
    #[tokio::test]
    async fn rune_update_failure_cannot_delete() {
        let dir = tempfile::tempdir().unwrap();
        store::RunePage {
            id: 8,
            name: "[RiftZero]".into(),
        }
        .save(dir.path(), 1)
        .unwrap();
        let api = Mock::new(vec![
            (200, json!([{"name":"[RiftZero]","isEditable":true,"id":8}])),
            (503, V::Null),
        ]);
        assert!(
            runes(
                &api,
                &crate::snapshot()["details"]["222"]["aram"]["runes"],
                "X",
                dir.path(),
                1
            )
            .await
            .is_err()
        );
        assert_eq!(api.calls().len(), 2);
        assert_eq!(api.calls()[1].0, "PUT")
    }
}
