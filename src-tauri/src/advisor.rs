//! All offer and build math is pure. The desktop and both overlays consume the same result.
use crate::data::*;
use serde_json::json;
use std::collections::HashSet;
mod affinity;
mod health;
pub(crate) mod offmeta;
mod styles;
use StyleId::*;
use affinity::*;
use styles::*;

fn key(a: &V) -> String {
    let k = s(&a["key"])
        .trim_start_matches("ARAM_")
        .to_ascii_lowercase();
    match (n(&a["id"]), k.as_str()) {
        (3049, _) | (_, "armoredimpact") => "armorcrash".into(),
        (1353, _) => "tankengine".into(),
        (1041, _) => "goliath".into(),
        (1152, _) => "quest_steelyourheart".into(),
        (_, "etherealweapon") => "phantomweapon".into(),
        (_, "stackosaurusrex") => "stacksaurus".into(),
        _ => k,
    }
}
fn uncaps(a: &V) -> bool {
    matches!(key(a).as_str(), "getexcited" | "criticalrhythm")
}
fn crit(a: &V, ap: f64) -> f64 {
    let dv = &a["mech"]["dv"];
    let (base, ratio) = match key(a).as_str() {
        "doubletap" => return 0.,
        "itscritical" => (0.5, 0.),
        "jeweledgauntlet" => (0.25, 0.00045),
        "zealot" => (0.25, 0.0005),
        "tankitorleaveit" | "soulsiphon" | "criticalrhythm" | "vulnerability" => (0.25, 0.),
        _ => (0., 0.),
    };
    dv["CritChance"]
        .as_f64()
        .or(dv["BaseCritChance"].as_f64())
        .unwrap_or(base)
        + ap * dv["CritAPRatio"]
            .as_f64()
            .or(dv["CritConverRatio"].as_f64())
            .unwrap_or(ratio)
}
fn family(a: &V, b: &V) -> Option<&'static str> {
    let bits = n(&a["mech"]["tags"]) & n(&b["mech"]["tags"]);
    for (bit, name) in [
        (64, "雪球開戰"),
        (1024, "大招連鎖"),
        (32, "位移"),
        (16, "硬控"),
        (4096, "治療"),
        (2048, "護盾"),
        (512, "灼燒"),
        (8, "魔力"),
        (2, "魔攻"),
        (4, "物攻"),
    ] {
        if bits & bit != 0 {
            return Some(name);
        }
    }
    let axes = |x: &V| {
        let mut mask = n(&x["mech"]["build"]);
        let dv = &x["mech"]["dv"];
        if dv["AttackSpeed"].is_number() || dv["ASPerStack"].is_number() {
            mask |= 64
        }
        if crit(x, 0.) > 0. {
            mask |= 512
        }
        if dv["Haste"].is_number() {
            mask |= 2048
        }
        mask
    };
    let common = axes(a) & axes(b);
    [
        (512, "暴擊"),
        (64, "普攻"),
        (2048, "技能加速"),
        (256, "坦度"),
        (32, "法術"),
        (16, "近戰"),
    ]
    .into_iter()
    .find(|(b, _)| common & b != 0)
    .map(|(_, name)| name)
}
fn fit(champ: &V) -> u64 {
    list(&champ["roles"]).iter().fold(1024, |v, r| {
        v | match s(r) {
            "mage" => 32 | 128 | 2048,
            "marksman" => 64 | 512 | 128,
            "assassin" => 2 | 16 | 2048,
            "fighter" => 16 | 256 | 64,
            "tank" => 256 | 16,
            "support" => 8 | 2048 | 256,
            _ => 0,
        }
    })
}
fn shrink(wr: f64, baseline: f64, games: f64) -> f64 {
    (wr - baseline) * 160. * games / (games + 250.)
}
fn generic_synergy(a: &V, picks: &[&V], notes: &mut Vec<String>) -> f64 {
    picks
        .iter()
        .filter_map(|other| family(a, other))
        .zip([7., 4., 1.])
        .map(|(label, points)| {
            let note = format!("{label}連動");
            if !notes.contains(&note) {
                notes.push(note)
            }
            points
        })
        .sum()
}

#[derive(Clone)]
struct Context<'a> {
    db: &'a V,
    det: &'a V,
    champ: &'a V,
    base: f64,
    picks: Vec<&'a V>,
    owned: Vec<u64>,
    ap: f64,
    mult: f64,
    used: f64,
    limit: f64,
    as_capped: bool,
    styles: Vec<Playstyle>,
    active: Active,
    team: Vec<&'a V>,
    commitment: Option<StyleId>,
    mayhem: bool,
    speed: f64,
    manual: Option<StyleId>,
    prefs: Preferences,
}
impl<'a> Context<'a> {
    fn new(db: &'a V, det: &'a V, p: &V) -> Self {
        let champ = &db["champ"][n(&det["id"]).to_string()];
        let base = champ["mayhem"]["winRate"].as_f64().unwrap_or(0.5);
        let mut seen = HashSet::new();
        let mayhem = p["mode"] != "aram";
        let picks = ids(&p["picked"])
            .into_iter()
            .filter(|id| mayhem && seen.insert(*id))
            .filter_map(|id| db["aug"].get(id.to_string()))
            .take(4)
            .collect::<Vec<_>>();
        let owned = ids(&p["owned"]);
        // The team tie-breaker is for champ select and the pre-build phase only.
        let invested = owned.iter().any(|id| {
            let it = &db["item"][id.to_string()];
            f(&it["price"]) >= 1000. && item_style(*id, it).is_some()
        });
        let team = if invested {
            vec![]
        } else {
            ids(&p["team"])
                .into_iter()
                .filter_map(|id| db["champ"].get(id.to_string()))
                .collect()
        };
        let styles = derive_playstyles(db, det, champ, mayhem);
        let commitment = commitment(db, &owned, &styles);
        let manual = StyleId::parse(s(&p["style"]));
        let prefs = Preferences {
            pin: StyleId::parse(s(&p["custom_style"])),
            explore: p["offmeta_policy"] == "explore",
        };
        let active = Resolution {
            prefs,
            champ,
            styles: &styles,
            owned: commitment,
            team: &team,
        }
        .resolve(&picks, manual);
        let ap = f(&p["ap"]);
        let mult = if matches!(n(&champ["id"]), 157 | 777) {
            2.
        } else {
            1.
        };
        let fury = n(&champ["id"]) == 23;
        let limit = if fury { 0.5 } else { 1. };
        let gear = owned
            .iter()
            .map(|id| f(&db["item"][id.to_string()]["crit"]))
            .sum::<f64>();
        let estimate = (gear + picks.iter().map(|x| crit(x, ap)).sum::<f64>()) * mult;
        let live = f(&p["crit"]);
        let live = if live > 1.5 { live / 100. } else { live };
        let used = if fury { estimate } else { estimate.max(live) };
        let as_capped = f(&p["speed"]) >= 2.4 && !picks.iter().any(|x| uncaps(x));
        Self {
            db,
            det,
            champ,
            base,
            picks,
            owned,
            ap,
            mult,
            used,
            limit,
            as_capped,
            styles,
            active,
            team,
            commitment,
            mayhem,
            manual,
            prefs,
            speed: f(&p["speed"]),
        }
    }
    fn score(&self, a: &V) -> V {
        let id = n(&a["id"]);
        let st = &self.det["stats"][id.to_string()];
        let k = key(a);
        let mut score = 54.
            + shrink(
                st["winRate"].as_f64().unwrap_or(self.base),
                self.base,
                f(&st["games"]),
            );
        if n(&st["tier"]) > 0 {
            score += (3. - f(&st["tier"])) * 2.5
        }
        if n(&st["total"]) > 0 {
            score += (0.5 - f(&st["rank"]) / f(&st["total"])) * 8.
        }
        let mask = n(&a["mech"]["build"]);
        if mask != 0 {
            score += if mask & fit(self.champ) != 0 { 6. } else { -9. }
        }
        let mut notes = Vec::new();
        let mut conflict = None;
        let affinity = aug_styles(a);
        let style = self.active.id;
        let converts = self
            .picks
            .iter()
            .any(|x| matches!(key(x).as_str(), "adapt" | "escapade" | "jeweledgauntlet"));
        if affinity.contains(&style) {
            score += if self.active.committed { 12. } else { 7. };
            notes.push(format!("契合{}", style.label()));
        } else if (self.active.committed || self.active.manual)
            && !affinity.is_empty()
            && !matches!(k.as_str(), "adapt" | "escapade")
            && (affinity.iter().all(|id| id.ap()) && !style.ap() && style != Enchanter
                || affinity.iter().all(|id| id.physical()) && !style.physical() && !converts
                || affinity == [Tank] && style != Bruiser
                || affinity == [Enchanter] && style.physical())
        {
            score -= if self.active.committed { 18. } else { 14. };
            notes.push("與目前出裝不合".into())
        }
        if self.picks.is_empty()
            && matches!(
                k.as_str(),
                "quest_steelyourheart"
                    | "tankengine"
                    | "phenomenalevil"
                    | "stacksaurus"
                    | "adapt"
                    | "escapade"
            )
        {
            score += 5.;
            notes.push("首輪成型".into());
        }
        let generic = generic_synergy(a, &self.picks, &mut notes);
        score += generic;
        let mut synergy = generic > 0.;
        let trio = list(&self.det["trios"])
            .iter()
            .filter(|t| {
                let set = list(&t["ids"]);
                set.len() == 3
                    && set.contains(&a["id"])
                    && set[0] != set[1]
                    && set[1] != set[2]
                    && set[0] != set[2]
                    && f(&t["wr"]) > self.base
                    && n(&t["games"]) >= 10
                    && self.picks.iter().any(|p| set.contains(&p["id"]))
            })
            .max_by_key(|t| {
                self.picks
                    .iter()
                    .filter(|p| list(&t["ids"]).contains(&p["id"]))
                    .count()
            });
        if let Some(t) = trio {
            let count = self
                .picks
                .iter()
                .filter(|p| list(&t["ids"]).contains(&p["id"]))
                .count();
            synergy = true;
            score += if count == 2 { 26. } else { 16. };
            notes.insert(0, format!("實戰組合 {}/3", count + 1))
        }
        let add = crit(a, self.ap) * self.mult;
        if add > 0. {
            notes.push(format!("暴擊 +{:.0}%", 100. * add));
            if self.used + add > self.limit + 0.001 {
                notes.push(if self.mult == 2. {
                    "溢出轉物攻".into()
                } else {
                    "暴擊溢出".into()
                });
                score -= if self.mult == 2. { 3. } else { 18. };
                if self.used >= self.limit && k == "itscritical" && self.mult == 1. {
                    conflict = Some("暴擊已滿")
                }
            }
        }
        if self.as_capped {
            if uncaps(a) {
                score += 15.;
                notes.push("解除攻速上限".into())
            } else if a["mech"]["dv"]["AttackSpeed"].is_number()
                || matches!(k.as_str(), "deft" | "tapdancer" | "zealot")
            {
                score -= 20.;
                notes.push("攻速接近 2.5".into())
            }
        }
        if self.picks.len() >= 3
            && (k.starts_with("quest_")
                || matches!(k.as_str(), "stacksaurus" | "phenomenalevil" | "tankengine"))
        {
            conflict = Some("末輪疊層時間短");
            score -= 32.
        }
        if matches!(k.as_str(), "overflow" | "mindtomatter")
            && self.champ["mana"].is_string()
            && self.champ["mana"] != "魔力"
        {
            conflict = Some("英雄無魔力條");
            score -= 40.
        }
        if self.picks.iter().any(|x| {
            matches!(
                (key(x).as_str(), k.as_str()),
                ("adapt", "escapade") | ("escapade", "adapt")
            )
        }) {
            conflict = Some("轉換方向互斥");
            score -= 40.
        }
        let route = self
            .styles
            .iter()
            .find(|s| !self.active.conversion && s.id == style);
        if route.is_some_and(|s| s.key_augments.contains(&id)) {
            score += 6.;
            notes.push("流派核心海克斯".into());
            synergy = true;
        }
        if style == UltHaste && k == "backtobasics"
            || route
                .and_then(|s| s.definition)
                .is_some_and(|b| b.anti_augments.contains(&k))
        {
            score -= 45.;
            conflict = Some("禁用大招，與大招流衝突");
        }
        let tier = if conflict.is_some() {
            "避雷"
        } else if trio.is_some() {
            "EXODIA"
        } else if score >= 80. {
            "S+"
        } else if score >= 70. {
            "S"
        } else if score >= 60. {
            "A"
        } else if score >= 48. {
            "B"
        } else {
            "C"
        };
        json!({"id":id,"score":score.clamp(0.,100.),"tier":tier,"synergy":synergy,"notes":notes,"conflict":conflict,"trio":trio.map(|t|&t["ids"]),"games":st["games"],"rank":st["rank"],"total":st["total"]})
    }
    fn pivot(&self) -> V {
        let mut build = self.raw_build();
        for key in ["starter", "core", "late", "path", "boots", "counter"] {
            if let Some(items) = build[key].as_array_mut() {
                items.retain(|id| health::legal(self.db, n(id)));
            }
        }
        build
    }
    fn raw_build(&self) -> V {
        let b = &self.det[if self.mayhem { "mayhem" } else { "aram" }];
        let mut plan = vec![];
        let mut notes = Vec::new();
        let keys = self.picks.iter().map(|x| key(x)).collect::<Vec<_>>();
        let has = |name: &str| keys.iter().any(|k| k == name);
        let style = self.active.id;
        let selected = self
            .styles
            .iter()
            .find(|x| !self.active.conversion && x.id == style);
        let mut boots = ids(&b["boots"]);
        let counter = match style {
            Tank => vec![3075, 3110, 3065, 4401],
            UltHaste if selected.is_some_and(|s| s.core.contains(&3118)) => {
                vec![3165, 3135, 3157, 3102]
            }
            ApBurst | ApBurn => vec![3165, 3135, 3157, 3102],
            Enchanter => vec![3222, 3107, 6621],
            _ => vec![3033, 3036, 3156, 3139, 3814],
        };
        // Keep situational purchase order for mainstream AP auto builds.
        // Explicit choices, conversions and hybrid recipes always keep their exact order.
        let standard_opener = !self.mayhem
            && selected.is_some_and(|s| s.mainstream)
            && !list(&b["core"]).is_empty()
            && (!selected.is_some_and(|s| s.curated)
                || !self.active.manual && !self.active.committed);
        let situational = self.mayhem
            && !self.active.pinned
            && !self.active.manual
            && style.ap()
            && !has("adapt")
            && selected.is_some_and(|s| !s.offmeta && s.share > 0.)
            && (has("apexinventor") || has("jeweledgauntlet"));
        if let Some(route) = selected
            && let Some(recipe) = route.definition
            && !situational
            && !standard_opener
        {
            let path = route.core.iter().chain(&route.late).collect::<Vec<_>>();
            return json!({"starter":recipe.starter,"core":route.core,"late":route.late,"path":path,
                "boots":route.boots,"skills":recipe.skills,"runes":recipe.runes,"counter":counter,
                "notes":[],"crit":self.used,"capped":self.as_capped});
        }
        if standard_opener {
            // Preserve the observed standard opener (sometimes Tear + three completed
            // items), then use only extensions and boots matching the selected style.
            plan.extend(ids(&b["core"]));
            if let Some(route) = selected {
                boots = route.boots.clone();
                plan.extend(&route.core);
                plan.extend(&route.late);
            }
        } else {
            if let Some(route) = selected {
                boots = route.boots.clone()
            } else if n(&self.champ["id"]) != 69 {
                boots = style.boots().to_vec()
            }
            if style == Tank && keys.iter().any(|k| tank_anchor(k)) {
                plan.extend([3084, 2502, 3075, 3110, 3083, 3065, 6665]);
                notes.push("坦克路線 · 生命與雙防".to_owned());
            }
            // Converted stats are intentional exceptions to normal class boundaries.
            if style.ap() && has("adapt") {
                if has("quest_steelyourheart") && !self.active.manual {
                    plan.push(3084);
                    notes.push("心鋼任務 · 提早累積生命".into());
                }
                plan.extend([3004, 3161, 3089, 3135]);
                notes.push("靈活轉換 · 物攻轉魔攻，第三件放大魔攻".into());
            }
            if style.physical() && has("escapade") {
                plan.extend([3115, 3157, 3036]);
                notes.push("轉換惡作劇 · 魔攻轉物攻".into());
            }
            if style.ap() && has("jeweledgauntlet") {
                plan.extend([4645, 3089, 3135]);
                notes.push("寶石手套 · 法術暴擊與魔穿".into());
            }
            if style.ap() && keys.iter().any(|k| burn_haste(k)) {
                if style == ApBurn || !self.active.manual && !self.active.committed {
                    plan.extend([2503, 6653]);
                }
                plan.extend([3118, 4645, 3089, 3135]);
                notes.push("持續法傷 · 技能加速與魔穿".into());
            }
            if has("apexinventor") {
                let items: &[u64] = match style {
                    ApBurst | ApBurn | UltHaste => &[3157, 3102],
                    Tank => &[3084, 2502],
                    Enchanter => &[3107, 3222],
                    Lethality => &[3142, 3814],
                    Bruiser => &[3078, 3156],
                    Crit => &[6673],
                    Onhit => &[3087],
                };
                plan.extend_from_slice(items);
                notes.push("頂尖發明家 · 裝備冷卻".into());
            }
            if style == Onhit && keys.iter().any(|k| on_hit(k)) {
                plan.extend([3153, 3124, 3091]);
                notes.push("普攻命中特效路線".into());
            }
            if style == Crit && keys.iter().any(|k| spell_crit(k)) {
                plan.extend([3031, 6676, 3036]);
                notes.push("暴擊路線 · 依剩餘空間調整".into());
            }
            if style == Enchanter
                && self
                    .picks
                    .iter()
                    .any(|a| aug_styles(a).contains(&Enchanter))
            {
                plan.extend([6617, 3107, 6616, 3504, 6621]);
                notes.push("治療護盾 · 強化團隊續航".into());
            }
            if style == Crit && self.used >= self.limit {
                // Keep a real, non-critical first purchase if one is already recommended.
                plan.extend(
                    ids(&b["core"]).into_iter().filter(|id| {
                        item_style(*id, &self.db["item"][id.to_string()]) == Some(Onhit)
                    }),
                );
            }
            if let Some(route) = selected {
                plan.extend(&route.core);
                plan.extend(&route.late);
            }
            if !plan.is_empty()
                || !list(&b["core"]).is_empty()
                || self.mayhem && !list(&self.det["items"]).is_empty()
            {
                if selected.is_none() || plan.len() < 5 || self.as_capped {
                    plan.extend_from_slice(style.anchors());
                }
                if style == Crit || style == Onhit && self.as_capped {
                    plan.extend([3072, 3156, 6333, 3026, 2517]);
                }
            }
        }
        if self.as_capped {
            notes.push("攻速接近 2.5 上限".into());
            boots.retain(|id| f(&self.db["item"][id.to_string()]["as"]) == 0.);
        }
        let mut budget = (self.limit - self.used).max(0.);
        if self.used > 0. || self.limit < 1. {
            notes.push(format!(
                "暴擊空間 {:.0}%{}",
                budget * 100.,
                if self.limit < 1. {
                    " · 預留怒氣"
                } else if self.mult == 2. {
                    " · 雙倍暴擊"
                } else {
                    ""
                }
            ))
        }
        if self.used > self.limit + 0.001 {
            notes.push(if self.mult == 2. {
                "額外暴擊轉物攻".into()
            } else {
                format!("預估暴擊溢出 {:.0}%", (self.used - self.limit) * 100.)
            });
        }
        let mut seen = HashSet::new();
        let mut path = vec![];
        for id in plan {
            if !seen.insert(id) {
                continue;
            }
            let it = &self.db["item"][id.to_string()];
            if !self.owned.contains(&id) {
                if self.as_capped
                    && (f(&it["as"]) > 0. || list(&it["tags"]).iter().any(|x| x == "AttackSpeed"))
                {
                    continue;
                }
                let cost = f(&it["crit"]) * self.mult;
                if cost > 0. && self.mult == 1. && budget <= 0.001 {
                    continue;
                }
                budget = (budget - cost).max(0.);
            }
            path.push(id);
            if path.len() == 11 {
                break;
            }
        }
        let slots = if standard_opener {
            list(&b["core"]).len()
        } else {
            3
        };
        let (core, late) = path.split_at(path.len().min(slots));
        let recipe = selected
            .filter(|_| !standard_opener)
            .and_then(|s| s.definition);
        json!({"starter":recipe.map_or_else(||b["starter"].clone(),|r|json!(r.starter)),
            "skills":recipe.map_or_else(||b["skills"].clone(),|r|json!(r.skills)),
            "runes":recipe.map_or(&b["runes"],|r|&r.runes),
            "core":core,"late":late,"path":path,"boots":boots,"counter":counter,"notes":notes,"crit":self.used,"capped":self.as_capped})
    }

    fn active_style(&self) -> V {
        let mut active = if let Some(style) = self
            .styles
            .iter()
            .find(|s| !self.active.conversion && s.id == self.active.id)
        {
            json!(style)
        } else {
            let label = if self.active.conversion {
                "轉換出裝"
            } else {
                self.active.id.label()
            };
            json!({"id":self.active.id,"label":label,"conversion":self.active.conversion,
                "curated":false,"offmeta":false,"share":0.,"winRate":null,
                "health":health::StyleHealth::new(self.db,self.det,self.mayhem)})
        };
        active["mode"] = json!(if self.active.manual { "manual" } else { "auto" });
        active["reason"] = json!(self.active.reason);
        active
    }
    fn route(&self, card: &'a V) -> V {
        // Clone only the compact inputs. No recursive offer evaluations or database copies.
        let mut sim = self.clone();
        sim.picks.push(card);
        sim.used += crit(card, self.ap) * self.mult;
        sim.as_capped = self.speed >= 2.4 && !sim.picks.iter().any(|p| uncaps(p));
        sim.active = Resolution {
            prefs: self.prefs,
            champ: self.champ,
            styles: &self.styles,
            owned: self.commitment,
            team: &self.team,
        }
        .resolve(&sim.picks, self.manual);
        let switched =
            sim.active.id != self.active.id || sim.active.conversion != self.active.conversion;
        let path = ids(&sim.pivot()["path"]);
        let core = path
            .iter()
            .filter(|id| !self.owned.contains(id))
            .chain(path.iter().filter(|id| self.owned.contains(id)))
            .take(3)
            .copied()
            .collect::<Vec<_>>();
        let names = core
            .iter()
            .take(2)
            .map(|id| s(&self.db["item"][id.to_string()]["name"]))
            .filter(|v| !v.is_empty())
            .collect::<Vec<_>>();
        let preview = sim.active_style();
        let label = s(&preview["label"]);
        let mut summary = format!("{}{}", if switched { "轉" } else { "維持" }, label);
        if !names.is_empty() {
            summary.push_str(&format!(" · 優先{}", names.join("／")))
        }
        let picked = |id: &V| sim.picks.iter().any(|a| a["id"] == *id);
        let mut targets = vec![];
        if sim.picks.len() < 4 {
            let mut trios = list(&self.det["trios"])
                .iter()
                .filter(|t| {
                    let trio = list(&t["ids"]);
                    trio.len() == 3 && trio.contains(&card["id"]) && n(&t["games"]) > 0
                })
                .collect::<Vec<_>>();
            trios.sort_by_key(|t| {
                std::cmp::Reverse((
                    list(&t["ids"]).iter().filter(|id| picked(id)).count(),
                    n(&t["games"]),
                ))
            });
            for t in trios {
                for id in list(&t["ids"]) {
                    if !picked(id)
                        && !targets.contains(&n(id))
                        && self.db["aug"][n(id).to_string()].is_object()
                    {
                        targets.push(n(id));
                    }
                    if targets.len() == 2 {
                        break;
                    }
                }
                if targets.len() == 2 {
                    break;
                }
            }
        }
        json!({"styleId":sim.active.id,"styleLabel":label,"health":preview["health"],"reason":sim.active.reason,"switched":switched,
            "core":core,"summary":summary,"nextTargets":targets})
    }
}
fn verdict(cards: &[V], mut pool: Vec<f64>) -> V {
    pool.sort_by(f64::total_cmp);
    let threshold = pool
        .get(pool.len().saturating_sub(1) * 65 / 100)
        .copied()
        .unwrap_or(0.);
    let mut ordered = cards
        .iter()
        .filter(|c| n(&c["id"]) != 0)
        .collect::<Vec<_>>();
    ordered.sort_by(|a, b| {
        a["conflict"]
            .is_string()
            .cmp(&b["conflict"].is_string())
            .then(f(&b["score"]).total_cmp(&f(&a["score"])))
    });
    let best = ordered.first().filter(|v| v["conflict"].is_null());
    let reroll = ordered.len() >= 3
        && best.is_some_and(|v| f(&v["score"]) < threshold && v["synergy"] != true);
    let tie = best.is_some_and(|v| {
        ordered
            .get(1)
            .is_some_and(|w| w["conflict"].is_null() && f(&v["score"]) - f(&w["score"]) <= 1.5)
    });
    json!({"cards":cards,"best":best.map(|c|&c["id"]),"tie":tie,"reroll":reroll,"threshold":threshold})
}
pub(crate) fn health_summary(db: &V, det: &V, mayhem: bool) -> V {
    let mut out = json!({});
    let champ = &db["champ"][n(&det["id"]).to_string()];
    for style in derive_playstyles(db, det, champ, mayhem)
        .into_iter()
        .filter(|s| s.curated)
    {
        out[s(&json!(style.id))] = json!(style.health);
    }
    out
}
pub fn analyze(db: &V, det: &V, p: &V) -> V {
    let ctx = Context::new(db, det, p);
    let picked = ids(&p["picked"]);
    let mut seen = picked.iter().copied().collect::<HashSet<_>>();
    let mut rarity = None;
    let cards = list(&p["offer"])
        .iter()
        .take(if ctx.mayhem { 4 } else { 0 })
        .map(|raw| {
            let id = n(raw);
            let a = &db["aug"][id.to_string()];
            if id == 0 || !seen.insert(id) || !a["name"].is_string() || a["id"] != id {
                return V::Null;
            }
            if rarity.is_none() {
                rarity = a["rarity"].as_u64()
            }
            let mut card = ctx.score(a);
            card["route"] = ctx.route(a);
            card
        })
        .collect::<Vec<_>>();
    let mut pool = Vec::new();
    if let (Some(offer_rarity), Some(augs)) = (rarity, db["aug"].as_object()) {
        for a in augs.values() {
            let id = n(&a["id"]);
            if a["rarity"] == offer_rarity
                && id != 0
                && a["name"].is_string()
                && !picked.contains(&id)
            {
                pool.push(f(&ctx.score(a)["score"]));
            }
        }
    }
    let mut out = verdict(&cards, pool);
    out["rarity"] = json!(rarity);
    out["build"] = ctx.pivot();
    out["activeStyle"] = ctx.active_style();
    out["syncAllowed"] = out["activeStyle"]["health"]["syncAllowed"].clone();
    out["playstyles"] = json!(displayed(ctx.styles, ctx.active.id, ctx.prefs.pin));
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run(p: V) -> V {
        let data = crate::snapshot();
        analyze(&data["db"], &data["details"]["222"], &p)
    }
    #[test]
    fn real_trio_preserves_order() {
        let v = run(json!({"picked":[1071],"offer":[1047,1081,1225,1002],"crit":1.0}));
        assert_eq!(v["cards"][1]["tier"], "EXODIA");
        assert_eq!(v["cards"][0]["tier"], "避雷");
        assert_ne!(v["best"], 1047);
        assert_eq!(v["cards"][3]["id"], 1002);
        assert_eq!(v["reroll"], false)
    }
    #[test]
    fn no_raw_exodia() {
        let v = run(json!({"offer":[1081,1071]}));
        assert_ne!(v["cards"][0]["tier"], "EXODIA");
        assert_eq!(v["reroll"], false)
    }
    #[test]
    fn conflict_loses() {
        let v = verdict(
            &[
                json!({"id":1,"conflict":"bad","score":100}),
                json!({"id":2,"score":5}),
            ],
            vec![20.],
        );
        assert_eq!(v["best"], 2);
        assert_eq!(v["reroll"], false)
    }
    #[test]
    fn all_conflicts_no_winner() {
        assert!(verdict(&[json!({"id":1,"conflict":"bad"})], vec![])["best"].is_null())
    }
    #[test]
    fn percentile_and_tie() {
        let cards = [
            json!({"id":1,"score":50}),
            json!({"id":2,"score":51}),
            json!({"id":3,"score":40}),
        ];
        let v = verdict(&cards, (0..101).map(f64::from).collect());
        assert_eq!(v["threshold"], 65.);
        assert_eq!(v["tie"], true);
        assert_eq!(v["reroll"], true)
    }
    #[test]
    fn crit_math() {
        for (id, c) in [(2010, 0.), (1047, 0.5), (1048, 0.34), (2009, 0.35)] {
            assert!((crit(&crate::snapshot()["db"]["aug"][id.to_string()], 200.) - c).abs() < 1e-6)
        }
    }
    #[test]
    fn fury_and_double() {
        let db = &crate::snapshot()["db"];
        for id in [157, 777, 23] {
            let d = json!({"id":id});
            let c = Context::new(db, &d, &json!({"picked":[1047],"crit":0.9}));
            assert_eq!(c.used, c.limit)
        }
    }
    #[test]
    fn axis_fallback() {
        let a = json!({"mech":{"tags":128,"build":512}});
        assert_eq!(family(&a, &a), Some("暴擊"))
    }
    #[test]
    fn attack_speed_and_quest() {
        let mut p = json!({"offer":[1022,1328,1152],"picked":[1071,1002,1048]});
        let a = run(p.clone());
        p["speed"] = json!(2.45);
        let b = run(p);
        assert!(f(&a["cards"][0]["score"]) > f(&b["cards"][0]["score"]));
        assert!(f(&a["cards"][1]["score"]) < f(&b["cards"][1]["score"]));
        assert_eq!(b["cards"][2]["tier"], "避雷")
    }
    #[test]
    fn cap_keeps_noncrit_core() {
        let mut det = crate::snapshot()["details"]["222"].clone();
        det["mayhem"]["core"] = json!([3153, 3031]);
        let r = analyze(&crate::snapshot()["db"], &det, &json!({"crit":1}));
        assert_eq!(r["build"]["path"][0], 3153);
        assert!(!ids(&r["build"]["path"]).contains(&3031))
    }

    #[test]
    fn pick_cannot_complete_itself() {
        let v = run(json!({"picked":[1071],"offer":[1071,1081,1081]}));
        assert!(v["cards"][0].is_null() && v["cards"][2].is_null());
        assert_eq!(v["reroll"], false);
    }
    #[test]
    fn conversion_and_heartsteel_order() {
        let v = run(json!({"picked":[1205,1152]}));
        assert_eq!(&ids(&v["build"]["path"])[0..4], &[3084, 3004, 3161, 3089]);
    }
    #[test]
    fn smaller_samples_shrink_more() {
        assert!(shrink(0.6, 0.5, 40.) < shrink(0.6, 0.5, 3000.));
        assert_eq!(shrink(1., 0.5, 0.), 0.);
    }
    fn champ(id: u64, p: V) -> V {
        let seed = crate::snapshot();
        analyze(&seed["db"], &seed["details"][id.to_string()], &p)
    }
    fn style<'a>(v: &'a V, id: &str) -> &'a V {
        list(&v["playstyles"])
            .iter()
            .find(|x| x["id"] == id)
            .unwrap_or_else(|| panic!("missing {id}: {}", v["playstyles"]))
    }

    #[test]
    fn hybrid_ultimate_is_observed_and_scores_keys_and_conflicts() {
        let open = champ(22, json!({"style":"ult_haste","offer":[1004]}));
        let ult = style(&open, "ult_haste");
        assert_eq!(ult["label"], "主R大招流");
        assert!(f(&ult["share"]) > 0. && ult["winRate"].is_number());
        assert_eq!(open["activeStyle"]["id"], "ult_haste");
        assert_eq!(open["activeStyle"]["offmeta"], false);
        assert_eq!(open["cards"][0]["tier"], "避雷");
        assert_eq!(open["cards"][0]["conflict"], "禁用大招，與大招流衝突");
        for id in ["crit", "onhit"] {
            assert!(f(&style(&open, id)["share"]) > 0.)
        }
        let core = n(&ult["keyAugments"][0]);
        let owned = champ(22, json!({"owned":[3118,4005],"offer":[core]}));
        assert_eq!(owned["activeStyle"]["id"], "ult_haste");
        assert_eq!(owned["activeStyle"]["reason"], "依已買裝備延續");
        assert!(ids(&owned["build"]["path"]).starts_with(&[3118, 4005, 4628, 6696]));
        assert!(list(&owned["cards"][0]["notes"]).contains(&json!("流派核心海克斯")));
        assert!(aug_styles(&json!({"mech":{"tags":1024}})).contains(&UltHaste));
        assert!(aug_styles(&json!({"mech":{"build":2048}})).contains(&UltHaste));
    }
    #[test]
    fn lucian_niche_requires_intent_and_keeps_whole_page() {
        let open = champ(236, json!({"team":[22,21,222,51]}));
        assert_eq!(open["activeStyle"]["id"], "crit");
        assert_eq!(open["activeStyle"]["reason"], "版本主流");
        assert!(
            !list(&open["playstyles"])
                .iter()
                .any(|s| s["id"] == "bruiser")
        );
        let ap = style(&open, "ap_burst");
        assert_eq!(ap["share"], 0.);
        assert!(ap["winRate"].is_null());
        assert_eq!(ap["label"], "AP W消耗流");
        for input in [
            json!({"owned":[6655]}),
            json!({"picked":[1205],"offmeta_policy":"explore"}),
            json!({"style":"ap_burst","owned":[3031]}),
            json!({"mode":"aram","style":"ap_burst"}),
        ] {
            let out = champ(236, input);
            assert_eq!(out["activeStyle"]["label"], ap["label"]);
            assert_eq!(out["build"]["skills"], json!(["W", "E", "Q"]));
            for field in ["core", "late", "boots", "starter", "skills", "runes"] {
                assert_eq!(out["build"][field], ap[field])
            }
        }
        assert_eq!(
            champ(236, json!({"picked":[1205],"style":"crit"}))["activeStyle"]["id"],
            "crit"
        );
    }
    #[test]
    fn adapt_selects_curated_routes_even_without_detail_stats() {
        let seed = crate::snapshot();
        for id in [236, 29, 110, 145, 22, 221, 24, 107, 5, 106, 10] {
            let d = &seed["details"][id.to_string()];
            let bare = json!({"id":id});
            let v = analyze(
                &seed["db"],
                if d.is_null() { &bare } else { d },
                &json!({"picked":[1205],"offmeta_policy":"explore"}),
            );
            assert_eq!(v["activeStyle"]["curated"], true, "{id}");
            assert!(list(&v["playstyles"]).len() <= 5);
            if matches!(id, 29 | 110 | 5 | 106 | 10) {
                assert_eq!(v["build"]["path"][0], 3115)
            }
        }
    }
    #[test]
    fn every_catalog_choice_is_reachable_in_both_queues() {
        let seed = crate::snapshot();
        for entry in offmeta::catalog() {
            let bare = json!({"id":entry.champ_id});
            let det = seed["details"]
                .get(entry.champ_id.to_string())
                .unwrap_or(&bare);
            for mode in ["mayhem", "aram"] {
                let out = analyze(
                    &seed["db"],
                    det,
                    &json!({"style":entry.style,"mode":mode,"speed":2.5,"crit":1.0,"picked":[1002]}),
                );
                assert_eq!(out["activeStyle"]["label"], entry.title);
                assert_eq!(out["activeStyle"]["reason"], "手動切換流派");
                assert_eq!(out["build"]["core"], json!(entry.core));
                assert_eq!(out["build"]["late"], json!(entry.late));
                assert_eq!(out["build"]["runes"], entry.runes);
                assert!(list(&out["playstyles"]).len() <= 5);
                let auto = analyze(&seed["db"], det, &json!({"mode":mode}));
                assert!(
                    auto["activeStyle"]["curated"] != true || f(&auto["activeStyle"]["share"]) > 0.
                );
            }
        }
    }
    #[test]
    fn niche_threshold_and_cap_preserve_curated_slots() {
        let seed = crate::snapshot();
        let rows = [3031, 6676, 3153, 3124, 6694, 3814, 3084, 3075, 6617, 3107]
            .into_iter()
            .enumerate()
            .map(|(i, id)| json!({"id":id,"pickRate":if i<2 {1.} else {0.04}}))
            .collect::<Vec<_>>();
        let out = analyze(&seed["db"], &json!({"id":236,"items":rows}), &json!({}));
        assert_eq!(list(&out["playstyles"]).len(), 5);
        assert_eq!(style(&out, "ap_burst")["curated"], true);
        assert_eq!(out["activeStyle"]["id"], "crit");
    }
    #[test]
    fn snapshot_clustering_is_pure_and_deterministic() {
        for (cid, classes) in [
            (54, vec!["ap_burst", "tank"]),
            (57, vec!["tank", "ap_burn"]),
            (21, vec!["ap_burn", "crit"]),
            (145, vec!["ap_burst", "onhit"]),
            (16, vec!["enchanter"]),
            (222, vec!["crit", "onhit"]),
        ] {
            let v = champ(cid, json!({}));
            let styles = list(&v["playstyles"]);
            assert!((1..=5).contains(&styles.len()));
            assert!((styles.iter().map(|s| f(&s["share"])).sum::<f64>() - 1.).abs() < 1e-8);
            assert_eq!(v, champ(cid, json!({})));
            for class in classes {
                let st = style(&v, class);
                assert_eq!(list(&st["core"]).len(), 3);
                assert!(f(&st["winRate"]) > 0.);
                for id in ids(&st["core"]).into_iter().chain(ids(&st["late"])) {
                    let actual = champion_item_style(
                        id,
                        &crate::snapshot()["db"]["item"][id.to_string()],
                        pure_marksman(&crate::snapshot()["db"]["champ"][cid.to_string()]),
                    )
                    .unwrap();
                    assert!(
                        Some(actual) == StyleId::parse(class)
                            || class == "ap_burn" && actual == ApBurst,
                        "{cid} {class}: {id}"
                    );
                }
            }
        }
        let m = champ(54, json!({}));
        assert_eq!(style(&m, "ap_burst")["core"], json!([3118, 4645, 4646]));
        assert_eq!(style(&m, "tank")["core"], json!([3084, 2502, 3075]));
        assert_eq!(
            style(&champ(57, json!({})), "ap_burn")["core"],
            json!([6653, 2503, 3118])
        );
        let j = run(json!({}));
        assert_eq!(j["playstyles"][0]["id"], "crit");
        assert_eq!(j["playstyles"][0]["core"], json!([3031, 6676, 3085]));
    }
    #[test]
    fn legacy_item_fallback_and_standard_aram() {
        let db = &crate::snapshot()["db"];
        let mut det = crate::snapshot()["details"]["57"].clone();
        det.as_object_mut().unwrap().remove("items");
        let v = analyze(db, &det, &json!({}));
        assert!(!ids(&style(&v, "tank")["core"]).contains(&6653));
        assert!(!ids(&style(&v, "ap_burn")["core"]).contains(&3084));
        let aram = analyze(
            db,
            &det,
            &json!({"mode":"aram","style":"tank","picked":[3049]}),
        );
        assert_eq!(aram["activeStyle"]["id"], "tank");
        assert!(ids(&aram["build"]["path"]).starts_with(&ids(&det["aram"]["core"])));
    }
    #[test]
    fn investment_requires_both_thresholds_and_ignores_boots_and_small_parts() {
        let db = json!({"item":{
            "1":{"price":2400,"armor":50},"2":{"price":1200,"ap":30},
            "3":{"price":1201,"ap":40},"4":{"price":2400,"tags":["Boots"],"ap":100},
            "5":{"price":999,"armor":10},"6":{"price":2399,"hp":500}
        }});
        assert_eq!(commitment(&db, &[1, 2, 4], &[]), Some(Tank));
        for items in [vec![1, 3], vec![6], vec![5, 5, 5], vec![4]] {
            assert_eq!(commitment(&db, &items, &[]), None)
        }
    }
    #[test]
    fn ownership_changes_scoring_and_resolver_priority() {
        let open = champ(54, json!({"offer":[3049,1097]}));
        let tank = champ(54, json!({"owned":[3084,3047],"offer":[3049,1097]}));
        assert_eq!(open["activeStyle"]["reason"], "版本主流");
        assert_eq!(tank["activeStyle"]["reason"], "依已買裝備延續");
        assert_eq!(tank["cards"][0]["notes"][0], "契合護甲坦克");
        assert_eq!(tank["cards"][1]["notes"][0], "與目前出裝不合");
        assert!(f(&tank["cards"][0]["score"]) > f(&open["cards"][0]["score"]));
        assert!(f(&tank["cards"][1]["score"]) < f(&open["cards"][1]["score"]));
        let partial = champ(54, json!({"team":[22,51,222,21],"owned":[3118,3084]}));
        assert_eq!(partial["activeStyle"]["reason"], "版本主流");
        let gap = champ(54, json!({"team":[22,51,222,21]}));
        assert_eq!(gap["activeStyle"]["reason"], "隊伍缺前排");
        let ap = champ(21, json!({"team":[22,51,222,81]}));
        assert_eq!(ap["activeStyle"]["reason"], "補隊伍法傷");
        let voted = champ(54, json!({"team":[22,51,222,21],"picked":[1097]}));
        assert_eq!(voted["activeStyle"]["id"], "tank");
        let owned = champ(54, json!({"picked":[1097],"owned":[3084]}));
        assert_eq!(owned["activeStyle"]["id"], "tank");
        for id in [3049, 1041, 1353, 1152] {
            let invested = champ(54, json!({"picked":[id],"owned":[3118]}));
            assert_eq!(invested["activeStyle"]["id"], "ap_burst");
            let v = champ(54, json!({"picked":[id]}));
            assert_eq!(v["activeStyle"]["id"], "tank");
            assert!(
                s(&v["activeStyle"]["reason"])
                    .contains(s(&crate::snapshot()["db"]["aug"][id.to_string()]["name"]))
            );
            assert!(ids(&v["build"]["path"]).starts_with(&[3084, 2502, 3075]));
            assert!(!ids(&v["build"]["path"]).contains(&3118));
        }
        let locked = champ(
            54,
            json!({"style":"ap_burst","picked":[3049],"owned":[3084],"offer":[1097]}),
        );
        assert_eq!(locked["activeStyle"]["reason"], "手動切換流派");
        assert_eq!(locked["cards"][0]["notes"][0], "契合AP 爆發");
        assert!(!ids(&locked["build"]["path"]).contains(&3084));
    }
    #[test]
    fn same_rarity_pool_excludes_picked_even_after_unmatched_slots() {
        let mut db = json!({"champ":{"54":{"id":54}},"aug":{}});
        let mut det = json!({"id":54,"stats":{}});
        for id in 1..=16 {
            db["aug"][id.to_string()] = json!({"id":id,"name":"test","rarity":if id<=7 {0}else{2}});
            det["stats"][id.to_string()] = json!({"tier":match id {1..=3|7=>5,4=>3,5=>2,_=>1}});
        }
        // Six eligible scores [49,49,49,54,56.5,59] yield P65=54. Keeping #7 gives
        // 49. Including the nine other-rarity entries instead gives 59.
        let out = analyze(&db, &det, &json!({"picked":[7],"offer":[0,1,2,3]}));
        assert_eq!(out["rarity"], 0);
        assert_eq!(out["threshold"], 54.);
        assert_eq!(out["reroll"], true);
        let mixed = analyze(&db, &det, &json!({"offer":[999,8,1,2]}));
        assert_eq!(mixed["rarity"], 2);
        assert_eq!(mixed["threshold"], 59.);
        assert_eq!(mixed["cards"][2]["id"], 1);
        let empty = analyze(&db, &det, &json!({"offer":[0]}));
        assert!(empty["rarity"].is_null());
        assert_eq!(empty["reroll"], false);
    }
    #[test]
    fn simulations_are_independent_and_only_suggest_real_unpicked_partners() {
        let v = champ(54, json!({"offer":[3049,1048,3049,99999]}));
        assert_eq!(v["activeStyle"]["id"], "tank");
        let tank = &v["cards"][0]["route"];
        let ap = &v["cards"][1]["route"];
        assert_eq!(tank["switched"], false);
        assert_eq!(tank["styleId"], "tank");
        assert_eq!(tank["core"], json!([3084, 2502, 3075]));
        assert_eq!(ap["switched"], false);
        assert_eq!(ap["core"], json!([3084, 2502, 3075]));
        let explore = champ(54, json!({"offmeta_policy":"explore","offer":[1048]}));
        assert_eq!(
            explore["cards"][0]["route"]["core"],
            json!([4645, 3089, 3135])
        );
        assert!(s(&tank["summary"]).contains("維持護甲坦克"));
        assert!(v["cards"][2].is_null() && v["cards"][3].is_null());
        assert_eq!(tank["nextTargets"], json!([3263, 3265]));
        let follow = champ(54, json!({"owned":[3084],"picked":[3263],"offer":[3049]}));
        let r = &follow["cards"][0]["route"];
        assert_eq!(r["core"][0], 2502);
        assert_eq!(r["nextTargets"][0], 3265);
        assert!(!ids(&r["nextTargets"]).contains(&3263));
        let manual = champ(54, json!({"style":"tank","offer":[1048,1205]}));
        assert_eq!(manual["cards"][0]["route"]["styleId"], "tank");
        assert_eq!(manual["cards"][1]["route"]["styleId"], "tank");
    }
    #[test]
    fn family_caps_and_real_trios_remain_distinct() {
        let a = json!({"mech":{"tags":64}});
        for (count, points) in [0., 7., 11., 12., 12.].into_iter().enumerate() {
            assert_eq!(generic_synergy(&a, &vec![&a; count], &mut vec![]), points);
        }
        let seed = crate::snapshot();
        let db = &seed["db"];
        let d = json!({"id":222,"trios":[{"ids":[1,2,3],"wr":0.8,"games":50}]});
        let mut db = db.clone();
        for id in 1..=3 {
            db["aug"][id.to_string()] = json!({"id":id,"name":"T","rarity":1});
        }
        for (picks, bonus) in [(vec![], 0.), (vec![1], 16.), (vec![1, 2], 26.)] {
            let p = json!({"picked":picks});
            let c = Context::new(&db, &d, &p).score(&db["aug"]["3"]);
            assert_eq!(f(&c["score"]), 54. + bonus);
            assert_eq!(c["tier"] == "EXODIA", bonus > 0.);
        }
    }
    #[test]
    fn additional_pivots_and_caps() {
        for id in [1045, 1133, 1068, 1030, 1113, 2018, 1004] {
            assert!(
                ids(&champ(21, json!({"picked":[id]}))["build"]["path"]).starts_with(&[2503, 6653])
            );
        }
        for id in [1029, 3048, 3086, 1225, 2010, 1081, 3081] {
            assert_eq!(run(json!({"picked":[id]}))["build"]["path"][0], 3153);
        }
        assert_eq!(
            champ(99, json!({"picked":[1095]}))["activeStyle"]["id"],
            "enchanter"
        );
        assert_ne!(
            champ(54, json!({"picked":[1095]}))["activeStyle"]["id"],
            "enchanter"
        );
        for id in [1095, 3039, 1037] {
            assert_eq!(champ(16, json!({"picked":[id]}))["build"]["path"][0], 6617);
        }
        let capped = run(json!({"speed":2.5,"picked":[1225]}));
        for id in ids(&capped["build"]["path"]) {
            assert_eq!(
                f(&crate::snapshot()["db"]["item"][id.to_string()]["as"]),
                0.
            );
        }
        assert_eq!(
            run(json!({"speed":2.5,"picked":[1225,1328]}))["build"]["path"][0],
            3153
        );
        assert_eq!(
            champ(54, json!({"picked":[1002]}))["build"]["path"][0],
            3084
        );
        assert_eq!(run(json!({"picked":[1206]}))["build"]["path"][0], 3115);
    }
    #[test]
    fn quest_timing_and_four_card_analysis() {
        let first = champ(54, json!({"offer":[1152]}));
        assert!(
            list(&first["cards"][0]["notes"])
                .iter()
                .any(|x| x == "首輪成型")
        );
        let p = json!({"picked":[3263,3265,2076],"offer":[1152,3049,1048,1097],"owned":[3084],"team":[21,51,22,222]});
        let last = champ(54, p.clone());
        assert_eq!(last["cards"][0]["tier"], "避雷");
        assert!(
            list(&last["cards"])
                .iter()
                .all(|c| list(&c["route"]["core"]).len() == 3)
        );
        if std::env::var_os("RZ_BENCH").is_some() {
            let seed = crate::snapshot();
            let start = std::time::Instant::now();
            for _ in 0..200 {
                std::hint::black_box(analyze(&seed["db"], &seed["details"]["54"], &p));
            }
            let mean = start.elapsed() / 200;
            println!("Mean four-card analyze: {mean:?}");
            assert!(mean < std::time::Duration::from_millis(5));
        }
    }

    #[test]
    fn win_first_and_pin_priority() {
        for (id, winner) in [
            (22, "crit"),
            (54, "tank"),
            (29, "crit"),
            (222, "crit"),
            (236, "crit"),
            (21, "ap_burn"),
        ] {
            let a = champ(id, json!({}));
            assert_eq!(a["activeStyle"]["id"], winner, "{id}");
            assert_eq!(a["activeStyle"]["health"]["autoEligible"], true);
            assert_eq!(a["activeStyle"]["health"]["freshness"], "snapshot");
        }
        let ashe = champ(22, json!({}));
        assert_eq!(style(&ashe, "ult_haste")["health"]["status"], "weak");
        assert_eq!(style(&ashe, "ult_haste")["health"]["effectiveGames"], 20000);
        let custom = champ(
            22,
            json!({"custom_style":"ult_haste","owned":[3031],"offer":[1205]}),
        );
        assert_eq!(custom["activeStyle"]["reason"], "你的自訂預設");
        assert_eq!(custom["activeStyle"]["health"]["status"], "weak");
        assert_eq!(custom["syncAllowed"], true);
        assert_eq!(custom["cards"][0]["route"]["styleId"], "ult_haste");
        assert_eq!(
            champ(22, json!({"style":"crit","custom_style":"ult_haste"}))["activeStyle"]["id"],
            "crit"
        );
        assert_eq!(
            style(&champ(236, json!({})), "ap_burst")["health"]["status"],
            "unobserved"
        );
    }
    #[test]
    fn adapt_matches_preview_in_all_policies() {
        for policy in ["balanced", "strict", "explore"] {
            let a = champ(29, json!({"offmeta_policy":policy,"offer":[1205]}));
            let b = champ(29, json!({"offmeta_policy":policy,"picked":[1205]}));
            let route = &a["cards"][0]["route"];
            assert_eq!(route["core"], b["build"]["core"]);
            assert_eq!(route["styleLabel"], b["activeStyle"]["label"]);
            assert_eq!(route["health"], b["activeStyle"]["health"]);
            if policy == "explore" {
                assert_eq!(route["health"]["status"], "weak");
                assert_eq!(route["core"][0], 3115);
            } else {
                assert_eq!(route["core"][0], 3004);
                assert_ne!(route["styleLabel"], "AP E毒爆");
            }
        }
    }
    #[test]
    fn standard_core_and_roles_are_isolated() {
        let seed = crate::snapshot();
        let mut d = seed["details"]["22"].clone();
        let p = json!({"mode":"aram","picked":[1205],"offer":[1048]});
        let bare = analyze(&seed["db"], &d, &p);
        assert_eq!(bare["build"]["core"], d["aram"]["core"]);
        assert_eq!(bare["activeStyle"]["health"]["status"], "unobserved");
        d["aram"]["coreSets"] = json!([{"ids":[3032,3085,3153],"win":300,"play":500},{"ids":[3118,4005,4628],"win":190,"play":500}]);
        let a = analyze(&seed["db"], &d, &p);
        assert_eq!(style(&a, "ult_haste")["health"]["status"], "weak");
        assert_eq!(a["activeStyle"]["health"]["queue"], 450);
        d["aram"]["coreSets"] = json!([]);
        d["aram"]["roles"] = json!([{"name":"MARKSMAN","stats":{"play":137384,"win_rate":0.546}},{"name":"MAGE","stats":{"play":34615,"win_rate":0.429}}]);
        let a = analyze(&seed["db"], &d, &p);
        assert_eq!(style(&a, "ult_haste")["health"]["status"], "weak");
        assert_eq!(style(&a, "ult_haste")["keyAugments"], json!([]));
        d["items"] = json!([]);
        assert_eq!(a, analyze(&seed["db"], &d, &json!({"mode":"aram"})));
    }
    #[test]
    fn strong_ap_and_patch_freshness() {
        let mut db = crate::snapshot()["db"].clone();
        db["catalogLive"] = json!(true);
        let mut d = json!({"id":35,"patch":db["patch"],"items":[
            {"id":6676,"pickRate":0.63,"winRate":0.433,"games":40000},
            {"id":3031,"pickRate":0.62,"winRate":0.444,"games":34000},
            {"id":3085,"pickRate":0.58,"winRate":0.448,"games":25000},
            {"id":2503,"pickRate":0.4,"winRate":0.551,"games":19000},
            {"id":6653,"pickRate":0.3,"winRate":0.538,"games":7000},
            {"id":3118,"pickRate":0.2,"winRate":0.9,"games":12000}
        ]});
        let a = analyze(&db, &d, &json!({}));
        let h = &a["activeStyle"]["health"];
        assert_eq!(h["status"], "strong");
        assert_eq!(h["effectiveGames"], 7000);
        assert!(f(&h["estimatedWr"]) < 0.545);
        d["patch"] = json!("15.2.1");
        let a = analyze(&db, &d, &json!({}));
        assert_eq!(a["activeStyle"]["health"]["freshness"], "stale");
        assert_eq!(a["activeStyle"]["health"]["status"], "viable");
    }
    #[test]
    fn one_anchor_only_supplies_negative_evidence() {
        let db = &crate::snapshot()["db"];
        let mut d = json!({"id":105,"items":[
            {"id":3118,"winRate":0.54,"games":8000,"pickRate":0.6},
            {"id":4645,"winRate":0.53,"games":6000,"pickRate":0.4},
            {"id":3084,"winRate":0.39,"games":1500,"pickRate":0.15}
        ]});
        let check = |d: &V| health_summary(db, d, true)["tank"].clone();
        assert_eq!(check(&d)["effectiveGames"], 750);
        assert_eq!(check(&d)["status"], "weak");
        d["items"][2]["winRate"] = json!(0.75);
        assert_eq!(check(&d)["status"], "unobserved");
    }
}
