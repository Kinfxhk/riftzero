use crate::i18n::Locale;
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
pub(crate) use crate::advisor::items::buy_id;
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
        let mut curves = json!({});
        let mut params = json!({});
        if let Some(root) = obj.get(s(&a["RootSpell"])) {
            let spell = &root["mSpell"];
            for key in [
                "cooldownTime",
                "castRange",
                "mEffectAmount",
                "mSpellCalculations",
            ] {
                if !spell[key].is_null() {
                    params[key] = spell[key].clone();
                }
            }
        }
        if let Some(rows) = spells.get(&s(&a["RootSpell"]).to_lowercase()) {
            for d in list(rows) {
                let name = d["name"].as_str().unwrap_or(s(&d["mName"]));
                let v = d["values"][0].as_f64().or(d["mValues"][0].as_f64());
                if !name.is_empty() && v.is_some() {
                    let series = d.get("values").unwrap_or(&d["mValues"]);
                    if list(series).iter().any(|n| n.as_f64() != v) {
                        curves[name] = series.clone();
                    }
                    dv[name] = json!(v)
                }
            }
        }
        // Resolve only closed-form expressions without client-only counters.
        let mut resolved = json!({});
        if let Some(calcs) = params["mSpellCalculations"].as_object() {
            for (name, calc) in calcs {
                let [term] = list(&calc["mFormulaParts"]) else {
                    continue;
                };
                let mut pair = if let Some(value) = term["mNumber"].as_f64() {
                    [
                        value,
                        value * calc["mRangedMultiplier"]["mNumber"].as_f64().unwrap_or(1.),
                    ]
                } else if let (Some(low), Some(high)) =
                    (term["mStartValue"].as_f64(), term["mEndValue"].as_f64())
                {
                    [low, high]
                } else if term["__type"] == "NamedDataValueCalculationPart"
                    && let Some(key) = term["mDataValue"].as_str()
                    && let Some(value) = dv[key].as_f64()
                {
                    let series = list(&curves[key]);
                    [
                        series.iter().map(f).fold(value, f64::min),
                        series.iter().map(f).fold(value, f64::max),
                    ]
                } else {
                    continue;
                };
                if !calc["mMultiplier"].is_null() {
                    let Some(scale) = calc["mMultiplier"]["mNumber"].as_f64() else {
                        continue;
                    };
                    pair = pair.map(|v| v * scale);
                }
                if calc["mDisplayAsPercent"] == true {
                    pair = pair.map(|v| v * 100.);
                }
                resolved[name] = json!({"values":pair,"percent":calc["mDisplayAsPercent"]==true});
            }
        }
        map[s(&a["AugmentNameId"])] = json!({"tags":n(&a["mAugmentTags"]),"build":n(&a["mBuildTags"]),"dv":dv,"curves":curves,"resolved":resolved,"parameters":params,"levelData":a["AugmentLevelData"],"enabled":a["Enabled"]!=false});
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
async fn dragon(c: &Cache, ver: &str, key: &str, locale: Locale) -> V {
    let dd_locale = locale.dragon();
    if ver.is_empty() {
        return V::Null;
    }
    c.get(
        &format!("dd-{ver}-{dd_locale}-{key}"),
        &format!("{DD}/cdn/{ver}/data/{dd_locale}/{key}.json"),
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
pub fn uses_mana(champ: &V) -> bool {
    champ["usesMana"] == true || mana_resource(s(&champ["mana"]))
}
fn mana_resource(resource: &str) -> bool {
    matches!(resource, "Mana" | "魔力" | "法力" | "마나" | "マナ")
}

async fn cherry_data(c: &Cache, locale: Locale) -> V {
    let region = locale.community();
    c.get(
        &format!("cherry-{region}"),
        &format!("{CD}/plugins/rcp-be-lol-game-data/global/{region}/v1/cherry-augments.json"),
        86400,
        array,
    )
    .await
}

// The bundled name and tooltip tables are generated by scripts/riot-locales.mjs.
// Use them immediately on startup or a language change, even without network access.
fn riot_tables() -> &'static V {
    static TABLES: std::sync::OnceLock<V> = std::sync::OnceLock::new();
    TABLES.get_or_init(|| {
        serde_json::from_str(include_str!("../riot-locales.json")).expect("Riot display data")
    })
}
// The game client can use a different language from the desktop.
pub fn champion_id_for_name(name: &str) -> Option<u64> {
    static IDS: std::sync::OnceLock<HashMap<&'static str, u64>> = std::sync::OnceLock::new();
    if name.is_empty() {
        return None;
    }
    IDS.get_or_init(|| {
        let mut ids = HashMap::new();
        for locale in Locale::ALL {
            if let Some(champs) = riot_tables()[locale.tag()]["champ"].as_object() {
                for (id, champ) in champs {
                    if let Ok(id) = id.parse() {
                        ids.insert(s(&champ["name"]), id);
                    }
                }
            }
        }
        ids
    })
    .get(name)
    .copied()
}
pub fn damage_profile(c: &V) -> &str {
    if let Some(p) = c["damageProfile"].as_str() {
        return p;
    }
    let tags = s(&c["tags"]);
    if n(&c["id"]) == 145 || tags.contains("Mixed") {
        "Mixed"
    } else if tags.contains("Magic") {
        "Magic"
    } else if tags.contains("Physical") {
        "Physical"
    } else {
        s(&c["damage"])
    }
}
pub fn mayhem_rules() -> &'static V {
    static RULES: std::sync::OnceLock<V> = std::sync::OnceLock::new();
    RULES.get_or_init(|| {
        serde_json::from_str(include_str!("../../data/mayhem.json")).expect("Mayhem catalog")
    })
}
fn enrich(db: &mut V) {
    if let Some(rows) = db["champ"].as_object_mut() {
        for (id, c) in rows {
            c["adaptiveType"] = c["damage"].clone();
            c["damageProfile"] = json!(damage_profile(c));
            c["damage"] = c["damageProfile"].clone();
            let rule = &mayhem_rules()["changes"][id];
            let mut balance = c["balance"].as_object().cloned().unwrap_or_default();
            if let Some(fields) = rule["modifiers"].as_object() {
                balance.extend(fields.clone());
            }
            c["mayhemBalance"] = json!(balance);
            c["mayhemNotes"] = rule["abilities"].clone();
        }
    }
}
pub fn localize(db: &mut V, locale: Locale) {
    let tables = riot_tables();
    let local = &tables[locale.tag()];
    for kind in ["champ", "aug", "item", "rune", "spell"] {
        if let Some(rows) = db[kind].as_object_mut() {
            for (id, row) in rows {
                if let Some(fields) = local[kind][id].as_object() {
                    for (field, value) in fields {
                        row[field] = value.clone();
                    }
                }
                if kind == "champ" {
                    row["usesMana"] = json!(mana_resource(s(&row["mana"])));
                }
                if kind == "aug" {
                    for lang in Locale::ALL {
                        if let Some(name) = tables[lang.tag()]["aug"][id]["name"].as_str() {
                            row[lang.alias()] = json!(name);
                        }
                    }
                }
            }
        }
    }
    db["locale"] = json!(locale.tag());
}

pub async fn load(c: &Cache, locale: Locale) -> (V, V) {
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
            dragon(c, key, "championFull", locale),
            dragon(c, key, "item", locale),
            dragon(c, key, "runesReforged", locale),
            dragon(c, key, "summoner", locale)
        );
        (v, a, b, d, e)
    };
    let (gg, dd, op, w, kiwi, sources, strings) = tokio::join!(
        gg,
        dd,
        c.get("op", OP, 10800, data_rows),
        c.get(
            "wiki",
            "https://wiki.leagueoflegends.com/en-us/Module:ChampionData/data?action=raw",
            43200,
            object
        ),
        c.get(
            "kiwi",
            "https://raw.communitydragon.org/latest/game/maps/modespecificdata/kiwi.bin.json",
            86400,
            |v| v
                .as_object()
                .is_some_and(|x| x.values().any(|r| r["AugmentNameId"].is_string()))
        ),
        futures_util::future::join_all(Locale::ALL.map(|l| cherry_data(c, l))),
        tooltip_data(c, locale)
    );
    let (man, a, b, d, e) = gg;
    let cherry = &sources[locale as usize];
    let (versions, champ, items, runes, spells) = dd;
    let mut result = catalog([
        &a, &b, &d, &e, &versions, &champ, &items, &runes, &spells, &op, &w, &kiwi, cherry,
    ]);
    // Preserve current patch data when available. Bundled fields fill missing sources only.
    let mut fallback = crate::snapshot()["db"].clone();
    localize(&mut fallback, locale);
    let mut missing_sources = Vec::new();
    for (kind, missing) in [
        ("champ", !object(&champ["data"])),
        ("item", !object(&items["data"])),
        ("rune", !array(&runes)),
        ("spell", !object(&spells["data"])),
    ] {
        if missing {
            result[kind] = fallback[kind].clone();
            missing_sources.push(kind);
        }
    }
    if !object(&result["aug"]) {
        result["aug"] = fallback["aug"].clone();
        missing_sources.push("aug");
    }
    for (id, a) in result["aug"].as_object_mut().unwrap() {
        let bundled = &fallback["aug"][id];
        if a["key"] == bundled["key"] {
            for field in ["tw", "cn", "en", "ko", "ja", "name", "text"] {
                a[field] = bundled[field].clone();
            }
        }
    }
    for (lang, source) in Locale::ALL.into_iter().zip(&sources) {
        aliases(&mut result, source, lang, locale, &kiwi, &strings);
    }
    // Keep disabled descriptions in the reference archive only. Never send them to ordinary pickers.
    let mut disabled = json!({});
    if let Some(rows) = result["aug"].as_object_mut() {
        rows.retain(|id, a| {
            if a["mech"]["enabled"] == false || matches!(id.as_str(), "2109" | "1343") {
                disabled[id] = a.clone();
                false
            } else {
                true
            }
        });
    }
    result["disabledAugments"] = disabled;
    result["fallback"] = json!(missing_sources);
    result["locale"] = json!(locale.tag());
    result["gamePatch"] = man["gamePatch"].clone();
    result["mayhemStale"] = json!(c.stale("config").await);
    if c.stale("versions").await {
        result["catalogLive"] = json!(false);
        result["catalogStale"] = json!(true);
    }
    (man, result)
}
// Some patches omit desc from cherry-augments. Resolve Riot's exact KIWI
// DescriptionTra key against the game string table instead of translating it.
async fn tooltip_data(c: &Cache, locale: Locale) -> V {
    let region = locale.dragon().to_ascii_lowercase();
    c.get(
        &format!("tooltips-{region}"),
        &format!("{CD}/game/{region}/data/menu/{region}/lol.stringtable.json"),
        86400,
        object,
    )
    .await
}
fn aliases(db: &mut V, source: &V, lang: Locale, active: Locale, kiwi: &V, strings: &V) {
    let keys: HashMap<_, _> = kiwi
        .as_object()
        .into_iter()
        .flat_map(|o| o.values())
        .filter(|v| v["DescriptionTra"].is_string())
        .map(|v| {
            (
                s(&v["AugmentNameId"]),
                s(&v["DescriptionTra"]).to_ascii_lowercase(),
            )
        })
        .collect();
    for row in list(source) {
        let id = n(&row["id"]).to_string();
        if let Some(a) = db["aug"].get_mut(&id)
            && a.is_object()
            && a["key"] == row["augmentNameId"]
            && !s(&row["nameTRA"]).is_empty()
        {
            a[lang.alias()] = row["nameTRA"].clone();
            if lang == active {
                a["name"] = row["nameTRA"].clone();
                if let Some(desc) = row["desc"]
                    .as_str()
                    .filter(|d| !d.is_empty())
                    .or_else(|| strings[keys.get(s(&a["key"]))?].as_str())
                {
                    let mut text = desc.to_owned();
                    if let Some(keyword) = strings["item_keyword_onhit"].as_str() {
                        text = text.replace("{{ Item_Keyword_OnHit }}", keyword);
                    }
                    a["text"] = json!(text);
                }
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
    // Some disabled Riot rows have no display string in any language.
    let name = if dd.is_object() {
        s(&dd["name"])
    } else {
        s(&gg["name"])
    };
    let mut row = json!({
        "id":key.parse::<u64>().ok(),
        "name":if name.is_empty(){format!("#{key}")}else{name.to_owned()},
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
        ("ms", "FlatMovementSpeedMod"),
        ("msPct", "PercentMovementSpeedMod"),
    ] {
        if f(&dd["stats"][field]) > 0. {
            row[attr] = dd["stats"][field].clone();
        }
    }
    // Ability haste is absent from Data Dragon's numeric stats. The pinned
    // catalogue is language independent, unlike lines of localized tooltip HTML.
    if let Some(ah) = crate::snapshot()["db"]["item"][key]["haste"].as_u64() {
        row["haste"] = json!(ah);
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
    // Riot and ARAMGG do not always agree on alias capitalization.
    let dd_by_id: HashMap<_, _> = dd_champs
        .as_object()
        .into_iter()
        .flat_map(|rows| rows.values())
        .map(|row| (s(&row["key"]), row))
        .collect();
    let live = object(&items["data"]);
    out["catalogLive"] = json!(live);
    for x in list(&a["data"]) {
        let id = n(&x["id"]).to_string();
        let dd = dd_by_id.get(id.as_str()).copied().unwrap_or(&V::Null);
        let key = dd["id"].as_str().unwrap_or_else(|| s(&x["alias"]));
        out["champ"][&id] = json!({"id":x["id"],"name":dd["name"].as_str().or(x["name"].as_str()),"alias":key,"title":dd["title"].as_str().or(x["title"].as_str()),"roles":x["roles"],"icon":x["iconUrl"],"fallback":format!("{cdn}/champion/{key}.png"),"baseMs":dd["stats"]["movespeed"],"baseMr":dd["stats"]["spellblock"],"mrGrowth":dd["stats"]["spellblockperlevel"],"range":dd["stats"]["attackrange"],"mana":dd["partype"],"usesMana":mana_resource(s(&dd["partype"])),"mayhem":x["stats"],"balance":w[&id]["balance"],"tags":format!("{} {}",s(&w[&id]["client_tags"]),s(&w[&id]["role"])),"damage":s(&w[&id]["adaptivetype"]).trim_matches('"')});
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
            out["champ"][id] = json!({"id":id.parse::<u64>().ok(),"name":x["name"],"alias":key,"title":x["title"],"roles":roles,"icon":format!("{cdn}/champion/{key}.png"),"baseMs":x["stats"]["movespeed"],"baseMr":x["stats"]["spellblock"],"mrGrowth":x["stats"]["spellblockperlevel"],"range":x["stats"]["attackrange"],"mana":x["partype"],"usesMana":mana_resource(s(&x["partype"])),"balance":w[id]["balance"],"tags":s(&w[id]["client_tags"]),"damage":s(&w[id]["adaptivetype"]).trim_matches('"')});
        }
    }
    for x in list(&op["data"]) {
        let id = n(&x["id"]).to_string();
        let avg = &x["average_stats"];
        if out["champ"][&id].is_object() {
            out["champ"][&id]["aram"] = json!({"tier":avg["tier_data"]["tier"].as_u64().or(avg["tier"].as_u64()),"winRate":avg["win_rate"],"pickRate":avg["pick_rate"],"games":avg["play"]})
        }
    }
    enrich(&mut out);
    let mech = mechanics(kiwi);
    for x in list(cherry) {
        let key = s(&x["augmentNameId"]);
        if !mech[key].is_object() || x["enabled"] == false || !valid_name(key, s(&x["nameTRA"])) {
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
        if matches!(n(&x["id"]), 3170..=3173) {
            continue;
        }
        if !valid_augment(x) {
            if let Some(rows) = out["aug"].as_object_mut() {
                rows.remove(&n(&x["id"]).to_string());
            }
            continue;
        }
        let id = n(&x["id"]).to_string();
        let key = s(&x["key"]);
        out["aug"][&id] = json!({"id":x["id"],"name":x["name"],"key":key,"rarity":x["rarity"],"icon":x["iconUrl"],"fallback":out["aug"][&id]["icon"],"text":x["tooltip"].as_str().unwrap_or(s(&x["description"])),"tier":x["stats"]["tier"],"pickRate":x["stats"]["pickRate"],"mech":mech[key]});
    }
    if let Some(rows) = out["aug"].as_object_mut() {
        rows.retain(|id, _| id != "3176");
        for (id, a) in rows {
            a["availability"] = json!(
                if matches!(id.as_str(), "3170" | "3171" | "3172" | "3173") {
                    "upgrade"
                } else if a["tier"].is_null() {
                    "unobserved"
                } else {
                    "observed"
                }
            );
        }
    }
    if let Some(rows) = items["data"].as_object() {
        for (key, x) in rows {
            out["item"][key] = item_row(key, x, &V::Null, &cdn);
        }
    }
    for x in list(&d["data"]) {
        let key = n(&x["id"]).to_string();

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
        out["spell"][&id] = json!({"name":out["spell"][&id]["name"].as_str().or(x["name"].as_str()),"icon":x["iconUrl"],"fallback":out["spell"][&id]["icon"]})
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
pub fn valid_augment(a: &V) -> bool {
    !matches!(n(&a["id"]), 1343 | 2109 | 3170..=3173 | 3176)
        && a["mech"]["enabled"] != false
        && a["enabled"] != false
        && valid_name(s(&a["key"]), s(&a["name"]))
}
fn valid_name(key: &str, name: &str) -> bool {
    !name.trim().is_empty() && !key.to_ascii_lowercase().ends_with("_generic")
}
pub fn rate(row: &V) -> Option<f64> {
    row["winRate"]
        .as_f64()
        .or_else(|| row["win_rate"].as_f64())
        .or_else(|| Some(row["win"].as_f64()? / row["play"].as_f64()?))
        .filter(|v| (0.0..=1.0).contains(v))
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
                3184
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
pub fn role_keys(raw: &str) -> Vec<String> {
    raw.split('|')
        .map(|part| match part.trim().to_ascii_lowercase().as_str() {
            "controller" => "support".into(),
            "slayer" => "assassin".into(),
            k => k.into(),
        })
        .collect()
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
        stats[n(&a["id"]).to_string()] = st.clone()
    }
    let trios = list(&gg["augmentTrios"])
        .iter()
        .filter(|r| ids(&r["augmentIds"]).len() == 3)
        .map(|r| {
            let mut t = r["stats"].clone();
            t["ids"] = r["augmentIds"].clone();
            t["wr"] = r["stats"]["winRate"].clone();
            t
        })
        .collect::<Vec<_>>();
    let mut aram = build(gg, op, false, champ);
    aram["coreSets"]=V::Array(list(&op["data"]["core_items"]).iter().map(|x|{
        let mut row=json!({"ids":buy_ids(&x["ids"]),"play":x["play"],"win":x["win"],"pick_rate":x["pick_rate"]});
        if x["win_rate"].is_number(){row["win_rate"]=x["win_rate"].clone()}
        row
    }).collect());
    aram["roles"] = op["data"]["summary"]["roles"].clone();
    aram["lastItems"]=V::Array(list(&op["data"]["last_items"]).iter().filter_map(|r|{
        let single=buy_ids(&r["ids"]);
        (single.len()==1).then(||json!({"id":single[0],"play":r["play"],"win":r["win"],"pick_rate":r["pick_rate"]}))
    }).collect());
    if let Some(roles) = aram["roles"].as_array_mut() {
        for row in roles {
            row["normalized"] = json!(role_keys(s(&row["name"])));
        }
    }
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
        aliases(
            &mut db,
            &source,
            Locale::EnUs,
            Locale::ZhTw,
            &V::Null,
            &V::Null,
        );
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
        for (k, l) in [("zh_cn", Locale::ZhCn), ("default", Locale::EnUs)] {
            aliases(&mut db, &json(k), l, Locale::ZhTw, &V::Null, &V::Null);
        }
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
    fn fallback_starter_and_rates_use_real_evidence() {
        let champ = json!({"id":119,"roles":["marksman"]});
        for mayhem in [false, true] {
            assert_eq!(
                build(&V::Null, &V::Null, mayhem, &champ)["starter"],
                json!([3184, 2003])
            );
        }
        let rows =
            json!([{"ids":[4,6],"play":1000,"win_rate":0.60},{"ids":[4,21],"play":1000,"win":450}]);
        let d = detail(
            &V::Null,
            &json!({"data":{"summoner_spells":rows,"core_items":rows}}),
            &champ,
        );
        assert_eq!(d["aram"]["spells"], json!([4, 6]));
        assert_eq!(d["aram"]["coreWr"], 0.6);
        assert_eq!(rate(&d["aram"]["coreSets"][0]), Some(0.6));
        assert_eq!(rate(&json!({"play":1000})), None);
        assert_eq!(rate(&json!({"play":1000,"win":0})), Some(0.));
    }
    #[test]
    fn check_patch_fixtures() {
        let op = json!({"meta":{"version":"16.24"},"data":{"summary":{"roles":[{"name":"MAGE","stats":{"play":1500,"win_rate":0.51}}]},"core_items":[{"ids":[1,2,3],"play":400,"win":200,"pick_rate":0.2},{"ids":[3,4,5],"play":300,"win":120,"pick_rate":0.1}]}});
        let d = detail(&V::Null, &op, &json!({"id":22}));
        assert_eq!(d["aram"]["coreSets"], op["data"]["core_items"]);
        assert_eq!(d["aram"]["roles"][0]["normalized"], json!(["mage"]));
        assert_eq!(
            d["aram"]["roles"][0]["stats"],
            op["data"]["summary"]["roles"][0]["stats"]
        );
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
        for build in list(&crate::advisor::offmeta::index(Locale::ZhTw)) {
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
