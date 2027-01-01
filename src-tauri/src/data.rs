use crate::store::Cache;
use serde_json::{Value, json};
use std::collections::HashMap;
pub type V = Value;
pub fn list(x: &V) -> &[V] {
    x.as_array().map(Vec::as_slice).unwrap_or_default()
}
pub fn s(x: &V) -> &str {
    x.as_str().unwrap_or_default()
}
pub fn n(x: &V) -> u64 {
    x.as_u64().unwrap_or_default()
}
pub fn f(x: &V) -> f64 {
    x.as_f64().unwrap_or_default()
}
/// The shop sells only the base Tear upgrade, even after it evolves in inventory.
pub fn buy_id(id: u64) -> u64 {
    match id {
        3040 => 3003,
        3042 => 3004,
        3121 => 3119,
        _ => id,
    }
}
pub fn buy_ids(x: &V) -> Vec<u64> {
    ids(x).into_iter().map(buy_id).collect()
}
pub fn ids(x: &V) -> Vec<u64> {
    list(x)
        .iter()
        .filter_map(|i| i.as_u64().or_else(|| s(i).parse().ok()))
        .filter(|i| *i > 0)
        .collect()
}
pub fn wiki(raw: &str) -> V {
    let mut map = json!({});
    let mut id = String::new();
    let mut depth = 0;
    for line in raw.lines() {
        let row = line.split("--").next().unwrap_or_default().trim();
        if line.starts_with("  [\"") && row.ends_with('{') {
            id.clear();
            depth = 0;
        }
        let (key, val) = row
            .split_once('=')
            .map(|(k, v)| {
                (
                    k.trim().trim_matches(&['[', ']', '"'][..]),
                    v.trim().trim_end_matches(','),
                )
            })
            .unwrap_or_default();
        if key == "id" && val.parse::<u64>().is_ok() {
            id = val.into();
            map[&id] = json!({"balance":{}});
            continue;
        }
        if id.is_empty() {
            continue;
        }
        if key == "client_tags" || key == "adaptivetype" || key == "role" {
            map[&id][key] = json!(val)
        }
        if key == "aram" && val.starts_with('{') {
            depth = 1;
            continue;
        }
        if depth > 0 {
            if depth == 1
                && matches!(
                    key,
                    "dmg_dealt"
                        | "dmg_taken"
                        | "healing"
                        | "shielding"
                        | "ability_haste"
                        | "tenacity"
                        | "energyregen_mod"
                        | "energy_regen"
                        | "as_scaling"
                        | "total_as"
                )
                && let Ok(v) = val.parse::<f64>()
            {
                map[&id]["balance"][key] = json!(v)
            }
            depth += row.matches('{').count() as i32 - row.matches('}').count() as i32;
        }
    }
    map
}
fn mechanics(bin: &V) -> V {
    let mut map = json!({});
    let Some(obj) = bin.as_object() else {
        return map;
    };
    let spells: HashMap<_, _> = obj
        .iter()
        .filter(|(_, v)| v["mSpell"]["DataValues"].is_array())
        .map(|(k, v)| (k.to_lowercase(), &v["mSpell"]["DataValues"]))
        .collect();
    for a in obj.values().filter(|a| a["AugmentNameId"].is_string()) {
        let mut dv = json!({});
        if let Some(rows) = spells.get(&s(&a["RootSpell"]).to_lowercase()) {
            for d in list(rows) {
                let name = d["name"].as_str().unwrap_or(s(&d["mName"]));
                let v = d["values"][0].as_f64().or(d["mValues"][0].as_f64());
                if !name.is_empty() && v.is_some() {
                    dv[name] = json!(v)
                }
            }
        }
        map[s(&a["AugmentNameId"])] =
            json!({"tags":n(&a["mAugmentTags"]),"build":n(&a["mBuildTags"]),"dv":dv});
    }
    map
}
const BASE: &str = "https://data.dtodo.cn";
const OP: &str = "https://lol-api-champion.op.gg/api/global/champions/aram";
const DD: &str = "https://ddragon.leagueoflegends.com";
const CD: &str = "https://raw.communitydragon.org/latest";
fn version(v: &V) -> bool {
    !s(v).is_empty() && s(v).len() < 24 && s(v).split('.').all(|p| p.parse::<u16>().is_ok())
}
fn data_rows(v: &V) -> bool {
    v["data"][0]["id"].is_number()
}
fn object(v: &V) -> bool {
    v.as_object().is_some_and(|o| !o.is_empty())
}
fn array(v: &V) -> bool {
    !list(v).is_empty()
}
async fn dragon(c: &Cache, ver: &str, key: &str) -> V {
    if ver.is_empty() {
        return V::Null;
    }
    c.get(
        &format!("dd-{ver}-{key}"),
        &format!("{DD}/cdn/{ver}/data/zh_TW/{key}.json"),
        u64::MAX,
        if key == "runesReforged" {
            array
        } else {
            |v| object(&v["data"])
        },
    )
    .await
}
async fn asset(c: &Cache, man: &V, key: &str) -> V {
    let ver = s(&man["dataVersion"]);
    let Some(file) = list(&man["files"])
        .iter()
        .find(|x| x["path"] == format!("{key}.json"))
    else {
        return V::Null;
    };
    let path = s(&file["url"]);
    if !path.starts_with("/api/client/v1/assets/") {
        return V::Null;
    }
    c.get(
        &format!("gg-{ver}-{}", key.replace('/', "-")),
        &format!("{BASE}{path}"),
        u64::MAX,
        if key.starts_with("champions/") {
            |v| v["championId"].is_number() && v["augments"].is_array()
        } else {
            data_rows
        },
    )
    .await
}
pub async fn manifest(c: &Cache) -> V {
    let cfg = c
        .get(
            "config",
            &format!("{BASE}/api/client/v1/config?locale=zh-TW"),
            1800,
            |v| version(&v["dataVersion"]) && s(&v["manifest"]).starts_with("/api/client/v1/data/"),
        )
        .await;
    if cfg.is_null() {
        return V::Null;
    }
    let m = c
        .get(
            &format!("manifest-{}", s(&cfg["dataVersion"])),
            &format!("{BASE}{}", s(&cfg["manifest"])),
            u64::MAX,
            |v| version(&v["dataVersion"]) && array(&v["files"]),
        )
        .await;
    if m["dataVersion"] == cfg["dataVersion"] {
        m
    } else {
        V::Null
    }
}
pub async fn load(c: &Cache) -> (V, V) {
    let gg = async {
        let m = manifest(c).await;
        let (a, b, d, e) = tokio::join!(
            asset(c, &m, "champions"),
            asset(c, &m, "augments"),
            asset(c, &m, "items"),
            asset(c, &m, "summoner-spells")
        );
        (m, a, b, d, e)
    };
    let dd = async {
        let v = c
            .get("versions", &format!("{DD}/api/versions.json"), 10800, |v| {
                version(&v[0])
            })
            .await;
        let key = s(&v[0]);
        let (a, b, d, e) = tokio::join!(
            dragon(c, key, "championFull"),
            dragon(c, key, "item"),
            dragon(c, key, "runesReforged"),
            dragon(c, key, "summoner")
        );
        (v, a, b, d, e)
    };
    let (gg,dd,op,w,kiwi,cherry,cn,en)=tokio::join!(
        gg, dd, c.get("op",OP,10800,data_rows),
        c.get("wiki","https://wiki.leagueoflegends.com/en-us/Module:ChampionData/data?action=raw",43200,object),
        c.get("kiwi","https://raw.communitydragon.org/latest/game/maps/modespecificdata/kiwi.bin.json",86400,|v|v.as_object().is_some_and(|x|x.values().any(|r|r["AugmentNameId"].is_string()))),
        c.get("cherry","https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/zh_tw/v1/cherry-augments.json",86400,array),
        c.get("cherry-cn","https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/zh_cn/v1/cherry-augments.json",86400,array),
        c.get("cherry-en","https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/v1/cherry-augments.json",86400,array)
    );
    let (man, a, b, d, e) = gg;
    let (versions, champ, items, runes, spells) = dd;
    let mut result = catalog([
        &a, &b, &d, &e, &versions, &champ, &items, &runes, &spells, &op, &w, &kiwi, &cherry,
    ]);
    aliases(&mut result, &cn, &en);
    result["gamePatch"] = man["gamePatch"].clone();
    result["mayhemStale"] = json!(c.stale("config").await);
    if c.stale("versions").await {
        result["catalogLive"] = json!(false);
        result["catalogStale"] = json!(true);
    }
    (man, result)
}
fn aliases(db: &mut V, cn: &V, en: &V) {
    for (source, lang) in [(cn, "cn"), (en, "en")] {
        for row in list(source) {
            let id = n(&row["id"]).to_string();
            // Cherry also contains Arena records. Never create KIWI entries by looking up an alias.
            if let Some(a) = db["aug"].get_mut(&id)
                && a.is_object()
                && a["key"] == row["augmentNameId"]
                && !s(&row["nameTRA"]).is_empty()
            {
                a[lang] = row["nameTRA"].clone()
            }
        }
    }
}
// Build from the same DDragon row even for Mayhem-only IDs omitted by the map filter.
fn item_row(key: &str, dd: &V, gg: &V, cdn: &str) -> V {
    let url = format!("{cdn}/item/{key}.png");
    let mut tags = list(&dd["tags"]).to_vec();
    for tag in list(&gg["categories"]) {
        if !tags.contains(tag) {
            tags.push(tag.clone());
        }
    }
    let mut row = json!({
        "id":key.parse::<u64>().ok(),
        "name":gg["name"].as_str().or(dd["name"].as_str()),
        "icon":gg["iconUrl"].as_str().unwrap_or(&url),
        "fallback":url,
        "price":gg["priceTotal"].as_u64().or(dd["gold"]["total"].as_u64()),
        "from":ids(if dd.is_object() {&dd["from"]} else {&gg["from"]}),
        "ha":dd["maps"]["12"]!=false,"purchasable":dd["gold"]["purchasable"]!=false,
        "inStore":dd["inStore"]!=false,"special":dd["specialRecipe"].as_u64(),
        "tags":tags,
        "crit":dd["stats"]["FlatCritChanceMod"]
    });
    for (attr, field) in [
        ("ap", "FlatMagicDamageMod"),
        ("ad", "FlatPhysicalDamageMod"),
        ("as", "PercentAttackSpeedMod"),
        ("hp", "FlatHPPoolMod"),
        ("armor", "FlatArmorMod"),
        ("mr", "FlatSpellBlockMod"),
    ] {
        if f(&dd["stats"][field]) > 0. {
            row[attr] = dd["stats"][field].clone();
        }
    }
    row
}
fn catalog(
    [
        a,
        b,
        d,
        e,
        versions,
        champ,
        items,
        runes,
        spells,
        op,
        w,
        kiwi,
        cherry,
    ]: [&V; 13],
) -> V {
    let ver = s(&versions[0]);
    let cdn = format!("{DD}/cdn/{ver}/img");
    let mut out = json!({"patch":a["dataVersion"],"dd":ver,"champ":{},"aug":{},"item":{},"spell":{},"rune":{}});
    let dd_champs = &champ["data"];
    let live = object(&items["data"]);
    out["catalogLive"] = json!(live);
    for x in list(&a["data"]) {
        let id = n(&x["id"]).to_string();
        let key = s(&x["alias"]);
        out["champ"][&id] = json!({"id":x["id"],"name":x["name"],"alias":key,"title":x["title"],"roles":x["roles"],"icon":x["iconUrl"],"fallback":format!("{cdn}/champion/{key}.png"),"range":dd_champs[key]["stats"]["attackrange"],"mana":dd_champs[key]["partype"],"mayhem":x["stats"],"balance":w[&id]["balance"],"tags":format!("{} {}",s(&w[&id]["client_tags"]),s(&w[&id]["role"])),"damage":s(&w[&id]["adaptivetype"]).trim_matches('"')});
    }
    if let Some(rows) = dd_champs.as_object() {
        for (key, x) in rows {
            let id = s(&x["key"]);
            if !out["champ"][id].is_null() {
                continue;
            }
            let roles = list(&x["tags"])
                .iter()
                .map(|v| s(v).to_lowercase())
                .collect::<Vec<_>>();
            out["champ"][id] = json!({"id":id.parse::<u64>().ok(),"name":x["name"],"alias":key,"title":x["title"],"roles":roles,"icon":format!("{cdn}/champion/{key}.png"),"range":x["stats"]["attackrange"],"mana":x["partype"],"balance":w[id]["balance"],"tags":s(&w[id]["client_tags"]),"damage":s(&w[id]["adaptivetype"]).trim_matches('"')});
        }
    }
    for x in list(&op["data"]) {
        let id = n(&x["id"]).to_string();
        let avg = &x["average_stats"];
        if out["champ"][&id].is_object() {
            out["champ"][&id]["aram"] = json!({"tier":avg["tier_data"]["tier"].as_u64().or(avg["tier"].as_u64()),"winRate":avg["win_rate"],"pickRate":avg["pick_rate"],"games":avg["play"]})
        }
    }
    let mech = mechanics(kiwi);
    for x in list(cherry) {
        let key = s(&x["augmentNameId"]);
        if !mech[key].is_object() || s(&x["nameTRA"]).is_empty() {
            continue;
        }
        let id = n(&x["id"]).to_string();
        let path = s(&x["augmentLargeIconPath"])
            .trim_start_matches("/lol-game-data/assets/")
            .to_lowercase();
        let icon = format!("{CD}/plugins/rcp-be-lol-game-data/global/default/{path}");
        let rarity = match s(&x["rarity"]) {
            "kGold" => 1,
            "kPrismatic" => 2,
            _ => 0,
        };
        out["aug"][&id] = json!({"id":x["id"],"name":x["nameTRA"],"key":key,"rarity":rarity,"icon":icon,"mech":mech[key]});
    }
    for x in list(&b["data"]) {
        if x["enabled"] == false {
            continue;
        }
        let id = n(&x["id"]).to_string();
        let key = s(&x["key"]);
        out["aug"][&id] = json!({"id":x["id"],"name":x["name"],"key":key,"rarity":x["rarity"],"icon":x["iconUrl"],"fallback":out["aug"][&id]["icon"],"text":x["tooltip"].as_str().unwrap_or(s(&x["description"])),"tier":x["stats"]["tier"],"pickRate":x["stats"]["pickRate"],"mech":mech[key]});
    }
    if let Some(rows) = items["data"].as_object() {
        for (key, x) in rows {
            out["item"][key] = item_row(key, x, &V::Null, &cdn);
        }
    }
    for x in list(&d["data"]) {
        let key = n(&x["id"]).to_string();
        if live && !items["data"][&key].is_object() {
            continue;
        }
        out["item"][&key] = item_row(&key, &items["data"][&key], x, &cdn);
    }
    if let Some(rows) = spells["data"].as_object() {
        for (key, x) in rows {
            out["spell"][s(&x["key"])] =
                json!({"name":x["name"],"icon":format!("{cdn}/spell/{key}.png")})
        }
    }
    for x in list(&e["data"]) {
        let id = n(&x["id"]).to_string();
        out["spell"][&id] =
            json!({"name":x["name"],"icon":x["iconUrl"],"fallback":out["spell"][&id]["icon"]})
    }
    for tree in list(runes) {
        for r in
            std::iter::once(tree).chain(list(&tree["slots"]).iter().flat_map(|t| list(&t["runes"])))
        {
            out["rune"][n(&r["id"]).to_string()] =
                json!({"name":r["name"],"icon":format!("{DD}/cdn/img/{}",s(&r["icon"]))})
        }
    }
    out
}
fn rate(row: &V) -> Option<f64> {
    row["winRate"]
        .as_f64()
        .or_else(|| (f(&row["play"]) > 0.).then(|| f(&row["win"]) / f(&row["play"])))
}
pub fn queue_spells(raw: Vec<u64>, mayhem: bool, champ: &V) -> Vec<u64> {
    if !mayhem || raw.len() == 2 && !raw.contains(&3) {
        return raw;
    }
    let melee = matches!(n(&champ["range"]), 1..=250)
        || matches!(s(&champ["roles"][0]), "tank" | "fighter" | "assassin");
    vec![4, if melee { 32 } else { 21 }]
}
pub fn build(gg: &V, op: &V, mayhem: bool, champ: &V) -> V {
    let standard = &op["data"];
    let b = if mayhem {
        gg.get("build")
            .filter(|x| x.is_object())
            .unwrap_or(&gg["builds"][0])
    } else {
        &V::Null
    };
    let mut core: Vec<u64> = list(&b["coreItems"])
        .iter()
        .flat_map(|r| ids(&r["itemIds"]))
        .collect();
    let raw = if core.is_empty() {
        core = ids(&standard["core_items"][0]["ids"]);
        &standard["core_items"][0]
    } else {
        &b["coreItems"][0]
    };
    core.iter_mut().for_each(|id| *id = buy_id(*id));
    let ap = champ["damage"] == "Magic" || champ["roles"][0] == "mage";
    let tank = champ["roles"][0] == "tank";
    let mut starter = ids(&b["startingItems"][0]["itemIds"]);
    if starter.is_empty() {
        starter = ids(&standard["starter_items"][0]["ids"])
    }
    if starter.is_empty() {
        starter = vec![
            if tank {
                2051
            } else if ap {
                3112
            } else {
                2054
            },
            2003,
        ]
    }
    let mut boots = Vec::new();
    let mut boot_wr = None;
    if mayhem {
        for it in list(&gg["items"])
            .iter()
            .filter(|x| x["isBoots"] == true)
            .take(3)
        {
            if boots.is_empty() {
                boot_wr = rate(&it["stats"])
            }
            boots.push(n(&it["id"]))
        }
    }
    if boots.is_empty() {
        boot_wr = rate(&standard["boots"][0]);
        boots = list(&standard["boots"])
            .iter()
            .take(3)
            .flat_map(|x| ids(&x["ids"]))
            .collect()
    }
    if boots.is_empty() && n(&champ["id"]) != 69 {
        boots.push(if tank {
            3111
        } else if ap {
            3020
        } else {
            3006
        })
    }
    let mut late = vec![];
    for it in ["fullItems", "itemExtensions", "situationalItems"]
        .iter()
        .flat_map(|k| list(&b[*k]))
        .chain(list(&standard["last_items"]))
    {
        for id in ids(&it["itemIds"])
            .into_iter()
            .chain(ids(&it["ids"]))
            .chain(it["id"].as_u64())
        {
            let id = buy_id(id);
            if !boots.contains(&id) && !core.contains(&id) && !late.contains(&id) && late.len() < 10
            {
                late.push(id)
            }
        }
    }
    let mut skills = vec![];
    let order = list(&b["skillOrders"][0]["skillKeys"]);
    for key in order {
        if matches!(s(key), "Q" | "W" | "E") && !skills.contains(key) {
            skills.push(key.clone())
        }
    }
    skills.sort_by_key(|key| {
        order
            .iter()
            .enumerate()
            .filter(|(_, v)| v == &key)
            .nth(4)
            .map_or(100, |(i, _)| i)
    });
    if skills.len() != 3 {
        skills = list(&standard["skill_masteries"][0]["ids"]).to_vec()
    }
    let valid = |raw: &V| {
        let pair = ids(raw);
        pair.len() == 2 && !(mayhem && pair.contains(&3))
    };
    let spell = list(&b["summonerSpells"])
        .iter()
        .filter(|x| valid(&x["summonerSpellIds"]))
        .filter(|x| n(&x["queueId"]) == 2400 || x["queueId"].is_null())
        .max_by(|a, b| spell_score(a).total_cmp(&spell_score(b)));
    let mut spells = spell
        .map(|x| ids(&x["summonerSpellIds"]))
        .unwrap_or_default();
    if spells.len() != 2 {
        spells = list(&standard["summoner_spells"])
            .iter()
            .filter(|x| valid(&x["ids"]))
            .max_by(|a, b| spell_score(a).total_cmp(&spell_score(b)))
            .map(|x| ids(&x["ids"]))
            .unwrap_or_default()
    }
    let spells = queue_spells(spells, mayhem, champ);
    let r = &standard["runes"][0];
    let perks = ["primary_rune_ids", "secondary_rune_ids", "stat_mod_ids"]
        .iter()
        .flat_map(|k| ids(&r[*k]))
        .collect::<Vec<_>>();
    let counter = if tank {
        vec![3075, 2502, 3065, 4401]
    } else if ap {
        vec![3165, 3135, 3157, 3102]
    } else {
        vec![3033, 3036, 3156, 3140, 3026]
    };
    json!({"starter":starter,"boots":boots,"bootWr":boot_wr,"core":core,"coreWr":rate(raw),"games":raw["games"].as_u64().or(raw["play"].as_u64()),"single":list(&raw["itemIds"]).len()==1,"late":late,"counter":counter,"skills":skills,"spells":spells,"spellMode":if mayhem{2400}else{450},"runes":{"primaryStyleId":r["primary_page_id"],"subStyleId":r["secondary_page_id"],"selectedPerkIds":perks},"source":if b["coreItems"][0].is_object(){"ARAMGG"}else{"OP.GG"}})
}
fn spell_score(x: &V) -> f64 {
    let count = f(&x["games"]).max(f(&x["play"]));
    (rate(x).unwrap_or(0.5) * count + 125.) / (count + 250.)
        + 0.025 * f(&x["pick_rate"]).max(f(&x["pickRate"]))
}
pub fn detail(gg: &V, op: &V, champ: &V) -> V {
    let mut items: Vec<_> = list(&gg["items"])
        .iter()
        .filter(|it| n(&it["id"]) > 0)
        .map(|it| {
            let st = it.get("stats").unwrap_or(it);
            json!({"id":it["id"],"isBoots":it["isBoots"]==true,
                "winRate":rate(st),"pickRate":f(&st["pickRate"]),"games":n(&st["games"])})
        })
        .collect();
    items.sort_by(|a, b| f(&b["pickRate"]).total_cmp(&f(&a["pickRate"])));
    items.truncate(30);
    let mut stats = json!({});
    for a in list(&gg["augments"]) {
        let st = &a["stats"];
        stats[n(&a["id"]).to_string()] = json!({"winRate":st["winRate"],"games":st["games"],"rank":st["rank"],"total":st["total"],"tier":st["tier"],"pickRate":st["pickRate"]})
    }
    let trios=list(&gg["augmentTrios"]).iter().filter(|r|ids(&r["augmentIds"]).len()==3).map(|r|json!({"ids":r["augmentIds"],"games":r["stats"]["games"],"wr":r["stats"]["winRate"]})).collect::<Vec<_>>();
    let mut aram = build(gg, op, false, champ);
    aram["coreSets"]=V::Array(list(&op["data"]["core_items"]).iter().map(|x|{
        json!({"ids":buy_ids(&x["ids"]),"play":x["play"],"win":x["win"],"pick_rate":x["pick_rate"]})
    }).collect());
    aram["roles"] = op["data"]["summary"]["roles"].clone();
    aram["opPatch"] = op["meta"]["version"].clone();
    json!({"id":champ["id"],"stats":stats,"items":items,"trios":trios,"aram":aram,"mayhem":build(gg,op,true,champ),"patch":gg["dataVersion"]})
}
pub async fn fetch_detail(cache: &Cache, man: &V, champ: &V, background: bool) -> V {
    let id = n(&champ["id"]);
    let path = format!("champions/{id}");
    let opid = format!("op-{id}");
    let url = format!("{OP}/{id}/none");
    let gg = asset(cache, man, &path);
    let op = cache.get(&opid, &url, 21600, |x| object(&x["data"]["summary"]));
    // One HTTP operation per background worker. Foreground requests retain parallel I/O.
    let (gg, op) = if background {
        (gg.await, op.await)
    } else {
        tokio::join!(gg, op)
    };
    let mut value = detail(
        if n(&gg["championId"]) == id {
            &gg
        } else {
            &V::Null
        },
        if n(&op["data"]["summary"]["id"]) == id {
            &op
        } else {
            &V::Null
        },
        champ,
    );
    value["aram"]["stale"] = json!(cache.stale(&opid).await);
    value
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mayhem_filters_exhaust_from_both_sources_and_falls_back_by_role() {
        let gg = json!({"build":{"summonerSpells":[{"summonerSpellIds":[4,3],"winRate":0.9,"games":2000},{"summonerSpellIds":[4,6]}]}});
        let op = json!({"data":{"summoner_spells":[{"ids":[3,4]}]}});
        for (id, other) in [(111, 32), (157, 32), (222, 21), (99, 21), (16, 21)] {
            let c = &crate::snapshot()["db"]["champ"][id.to_string()];
            assert_eq!(build(&gg, &op, true, c)["spells"], json!([4, 6]));
            assert_eq!(build(&gg, &op, false, c)["spells"], json!([3, 4]));
            for fallback in [&op, &V::Null] {
                assert_eq!(
                    build(&V::Null, fallback, true, c)["spells"],
                    json!([4, other])
                );
            }
        }
    }
    #[test]
    fn lua_braces() {
        let x = wiki(
            "  [\"Akali\"] = {\n [\"id\"] = 84,\n [\"aram\"] = {\n [\"dmg_dealt\"] = 1.05,\n [\"energyregen_mod\"] = 1.2,\n },\n [\"urf\"] = {\n [\"dmg_dealt\"] = 2,\n },\n  [\"B\"] = {\n [\"id\"] = 90,",
        );
        assert_eq!(
            x["84"]["balance"],
            json!({"dmg_dealt":1.05,"energyregen_mod":1.2})
        );
        assert_eq!(x["90"]["balance"], json!({}))
    }
    #[test]
    fn unrelated_cherry_aliases_do_not_expand_kiwi_pool() {
        let mut db = json!({"aug":{"1205":{"key":"ARAM_ADAPt"}}});
        let source = json!([
            {"id":1, "augmentNameId":"arena_only","nameTRA":"Other"},
            {"id":1205, "augmentNameId":"ARAM_ADAPt","nameTRA":"ADAPt"}
        ]);
        aliases(&mut db, &V::Null, &source);
        assert_eq!(
            db,
            json!({"aug":{"1205":{"key":"ARAM_ADAPt","en":"ADAPt"}}})
        );
    }
    #[test]
    fn details_keep_the_top_thirty_items_and_boot_flags() {
        let rows = (1..=35)
            .map(|i| {
                json!({"id":i,"isBoots":i==35,
            "stats":{"pickRate":i as f64/100.,"winRate":0.5,"games":123}})
            })
            .collect::<Vec<_>>();
        let d = detail(&json!({"items":rows}), &V::Null, &json!({"id":54}));
        assert_eq!(list(&d["items"]).len(), 30);
        assert_eq!(
            d["items"][0],
            json!({"id":35,"isBoots":true,"pickRate":0.35,"winRate":0.5,"games":123})
        );
        assert_eq!(d["items"][29]["id"], 6);
    }
    #[test]
    fn mayhem_item_metadata_keeps_dragon_stats_and_tags() {
        let dd = json!({"tags":["Boots","Damage"],"stats":{
            "FlatMagicDamageMod":40,"FlatPhysicalDamageMod":30,"PercentAttackSpeedMod":0.3,
            "FlatHPPoolMod":350,"FlatArmorMod":20,"FlatSpellBlockMod":35,"FlatCritChanceMod":0.25}});
        let row = item_row(
            "101",
            &dd,
            &json!({"priceTotal":2400,"categories":["Damage","OnHit"]}),
            "cdn",
        );
        assert_eq!(row["tags"], json!(["Boots", "Damage", "OnHit"]));
        for (k, v) in [
            ("ap", 40.),
            ("ad", 30.),
            ("as", 0.3),
            ("hp", 350.),
            ("armor", 20.),
            ("mr", 35.),
            ("crit", 0.25),
            ("price", 2400.),
        ] {
            assert_eq!(f(&row[k]), v);
        }
    }
    #[test]
    fn snapshot() {
        let Ok(dir) = std::env::var("RZ_FIXTURES") else {
            let seed = crate::snapshot();
            assert!(seed["db"]["champ"].as_object().unwrap().len() >= 170);
            let pool = seed["db"]["aug"].as_object().unwrap();
            assert!(pool.len() >= 234);
            assert!(
                pool.values()
                    .all(|a| a["name"].is_string() && n(&a["id"]) > 0)
            );
            assert_eq!(seed["db"]["aug"]["1205"]["en"], "ADAPt");
            assert!(list(&seed["details"]["222"]["trios"]).len() >= 3);
            for id in [
                "54", "57", "21", "145", "222", "223", "81", "157", "69", "22", "236", "29", "110",
            ] {
                let items = list(&seed["details"][id]["items"]);
                assert!((10..=30).contains(&items.len()));
                assert!(
                    items
                        .windows(2)
                        .all(|pair| f(&pair[0]["pickRate"]) >= f(&pair[1]["pickRate"]))
                );
            }
            assert!(f(&seed["db"]["item"]["3118"]["ap"]) > 0.);
            assert!(f(&seed["db"]["item"]["3084"]["hp"]) > 0.);
            assert_eq!(seed["details"]["222"]["mayhem"]["core"][0], 3031);
            assert_eq!(seed["details"]["222"]["aram"]["core"][0], 3032);
            return;
        };
        let read = |key: &str| std::fs::read_to_string(format!("{dir}/{key}")).unwrap();
        let json = |key: &str| serde_json::from_str::<V>(&read(key)).unwrap();
        let mut db = catalog([
            &json("champions"),
            &json("augments"),
            &json("items"),
            &json("summoner-spells"),
            &json("dd"),
            &json("championFull"),
            &json("item"),
            &json("runesReforged"),
            &json("summoner"),
            &json("op"),
            &wiki(&read("wiki")),
            &json("kiwi"),
            &json("cherry"),
        ]);
        aliases(&mut db, &json("zh_cn"), &json("default"));
        assert!(db["aug"].as_object().unwrap().len() >= 234);
        let mut details = json!({});
        for id in [
            "222", "223", "54", "22", "81", "51", "21", "99", "16", "157", "57", "145", "69",
            "236", "29", "110",
        ] {
            details[id] = detail(&json(id), &json(&format!("op{id}")), &db["champ"][id])
        }
        db["catalogLive"] = json!(false);
        crate::store::atomic(
            std::path::Path::new("snapshot.json"),
            &serde_json::to_vec(&json!({"db":db,"details":details})).unwrap(),
        )
        .unwrap();
    }
    #[test]
    fn check_patch_fixtures() {
        let op = json!({"meta":{"version":"16.24"},"data":{"summary":{"roles":[{"name":"MAGE","stats":{"play":1500,"win_rate":0.51}}]},"core_items":[{"ids":[1,2,3],"play":400,"win":200,"pick_rate":0.2},{"ids":[3,4,5],"play":300,"win":120,"pick_rate":0.1}]}});
        let d = detail(&V::Null, &op, &json!({"id":22}));
        assert_eq!(d["aram"]["coreSets"], op["data"]["core_items"]);
        assert_eq!(d["aram"]["roles"], op["data"]["summary"]["roles"]);
        assert_eq!(d["aram"]["opPatch"], op["meta"]["version"]);
        let Ok(dir) = std::env::var("RZ_HEALTH_FIXTURES") else {
            return;
        };
        let read = |file: &str| {
            serde_json::from_slice::<V>(&std::fs::read(format!("{dir}/{file}.json")).unwrap())
                .unwrap()
        };
        let mut db = crate::snapshot()["db"].clone();
        db["catalogLive"] = json!(true);
        db["item"] = json!({});
        for (key, row) in read("dd")["data"].as_object().unwrap() {
            db["item"][key] = item_row(key, row, &V::Null, "");
        }
        for build in list(&crate::advisor::offmeta::index()) {
            let d = json!({"id":build["champId"]});
            let a = crate::advisor::analyze(&db, &d, &json!({"style":build["style"]}));
            assert_eq!(a["syncAllowed"], true, "{build}");
        }
        let op = read("op22");
        for id in ["22", "54", "29", "35", "236", "21", "222"] {
            let gg = read(id);
            let det = detail(
                &gg,
                if id == "22" { &op } else { &V::Null },
                &db["champ"][id],
            );
            for mode in if id == "22" {
                vec!["mayhem", "aram"]
            } else {
                vec!["mayhem"]
            } {
                let a = crate::advisor::analyze(&db, &det, &json!({"mode":mode}));
                assert_eq!(a["activeStyle"]["health"]["freshness"], "live");
                if gg["dataVersion"] == "16.24.6" {
                    let expected = match id {
                        "54" => "tank",
                        "21" | "35" => "ap_burn",
                        _ => "crit",
                    };
                    assert_eq!(a["activeStyle"]["id"], expected);
                }
                println!(
                    "{id} {mode} {:?} {}",
                    a["activeStyle"]["label"],
                    list(&a["playstyles"])
                        .iter()
                        .map(|r| format!(
                            "{} {} {:.3}",
                            s(&r["label"]),
                            s(&r["health"]["status"]),
                            f(&r["recommendationScore"])
                        ))
                        .collect::<Vec<_>>()
                        .join(" / ")
                );
            }
        }
    }
}
