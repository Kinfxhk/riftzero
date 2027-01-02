//! All offer and build math is pure. The desktop and both overlays consume the same result.
use crate::data::*;
use crate::i18n::tr;
use serde_json::json;
use std::collections::HashSet;
mod affinity;
mod augments;
mod endgame;
mod enemy;
mod health;
pub(crate) mod items;
pub(crate) mod offmeta;
mod planner;
mod styles;
use StyleId::*;
use affinity::*;
use styles::*;

fn key(a: &V) -> String {
    let k = s(&a["key"])
        .trim_start_matches("ARAM_")
        .to_ascii_lowercase();
    match (n(&a["id"]), k.as_str()) {
        (1134, _) => "drawyoursword".into(),
        (1115, _) => "scopiestweapons".into(),
        (1071, _) => "scopierweapons".into(),
        (1170, _) => "scopedweapons".into(),
        (3049, _) | (_, "armoredimpact") => "armorcrash".into(),
        (1353, _) => "tankengine".into(),
        (1041, _) => "goliath".into(),
        (1095, "") => "jeweledgauntlet".into(),
        (1152, _) => "quest_steelyourheart".into(),
        (_, "phantomweapon") => "etherealweapon".into(),
        (_, "stackosaurusrex") => "stacksaurus".into(),
        _ => k,
    }
}
fn cap_effect(a: &V) -> f64 {
    // Symphony has ASCap=10 and RangeBonus=50 in KIWI only. Neither is confirmed at runtime.
    if n(&a["id"]) == 1079 {
        return 0.;
    }
    f(&a["mech"]["dv"]["ASCap"])
}
fn botrk_percent(mayhem: bool) -> [u64; 2] {
    if mayhem { [9, 6] } else { [12, 10] }
}
fn speed_cap(mayhem: bool, picks: &[&V]) -> f64 {
    picks
        .iter()
        .map(|p| cap_effect(p))
        .fold(if mayhem { 5. } else { 3. }, f64::max)
}
fn crit(a: &V, ap: f64) -> f64 {
    let dv = &a["mech"]["dv"];
    let (base, ratio) = match key(a).as_str() {
        "doubletap" | "jeweledbracelet" | "twinfire" => (0.25, 0.),
        "itscritical" => (0.5, 0.),
        "jeweledgauntlet" => (0.25, 0.00045),
        "zealot" => (0.25, 0.0005),
        "tankitorleaveit" | "soulsiphon" | "criticalrhythm" | "vulnerability" => (0.25, 0.),
        _ => (0., 0.),
    };
    dv["CritChance"]
        .as_f64()
        .or(dv["CrtiChance"].as_f64())
        .or(dv["BaseCritChance"].as_f64())
        .unwrap_or(base)
        + ap * dv["CritAPRatio"]
            .as_f64()
            .or(dv["CritConverRatio"].as_f64())
            .unwrap_or(ratio)
}
fn family(a: &V, b: &V) -> Option<&'static str> {
    let (first, second) = (n(&a["id"]), n(&b["id"]));
    if augments::ultimate_conflict(first, second) || augments::partnership(first, second).is_some()
    {
        return None;
    }
    // The explicit range partnership replaces the generic basic-attack bonus.
    if matches!(
        (n(&a["id"]), n(&b["id"])),
        (1134, 1115 | 1071 | 1170) | (1115 | 1071 | 1170, 1134)
    ) {
        return None;
    }
    let bits = n(&a["mech"]["tags"]) & n(&b["mech"]["tags"]);
    for (bit, name) in [
        (64, tr("雪球開戰")),
        (1024, tr("大招連鎖")),
        (32, tr("位移")),
        (16, tr("硬控")),
        (4096, tr("治療")),
        (2048, tr("護盾")),
        (512, tr("灼燒")),
        (8, tr("魔力")),
        (2, tr("魔攻")),
        (4, tr("物攻")),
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
        (512, tr("暴擊")),
        (64, tr("普攻")),
        (2048, tr("技能加速")),
        (256, tr("坦度")),
        (32, tr("法術")),
        (16, tr("近戰")),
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
            let note = crate::i18n::render("{0}連動", &[format_args!("{}", label)]);
            if !notes.contains(&note) {
                notes.push(note)
            }
            points
        })
        .sum()
}

// (melee range, synergy points), in increasing rarity.
fn scope_bonus(k: &str) -> Option<(u64, u8)> {
    match k {
        "scopedweapons" => Some((75, 6)),
        "scopierweapons" => Some((150, 10)),
        "scopiestweapons" => Some((250, 14)),
        _ => None,
    }
}
fn sword_note(cid: u64) -> Option<&'static str> {
    Some(match cid {
        360 => tr("貼臉爆發吃滿近戰死舞 30%＋免費吸血"),
        51 => tr("650 滿檔雙倍屬性＋夾子爆頭維持 1300 射程"),
        523 => tr("斷魄近身吸血，折鏡貼身加快回收飛輪"),
        81 => tr("Q 維持 1200 射程並吃近戰特效"),
        42 => tr("飛彈保留遠距消耗，近身 E 接普攻吃高物攻"),
        104 => tr("貼臉散彈爆發吃滿近戰死舞 30%＋免費吸血"),
        110 => tr("Q 遠距消耗，殞落每擊造成當前生命 9%（近戰）／6%（遠程）傷害"),
        6 => tr("W 維持固定 350 射程＋解鎖近戰死舞／血手"),
        119 => tr("接斧強化普攻吃高物攻與吸血，貼身換血"),
        29 => tr("R 仍額外 +300 射程，開大後再現身輸出"),
        4 => tr("遠程風箏／黃牌失靈 · 拔劍風險極高"),
        96 => tr("W 輸出距離縮短，失去遠程風箏空間 · 拔劍風險極高"),
        429 => tr("跳躍風箏空間受限 · 拔劍風險極高"),
        145 => tr("普攻疊電漿需貼身，難以安全風箏 · 拔劍風險極高"),
        _ => return None,
    })
}
fn melee_note(cid: u64) -> Option<(&'static str, bool)> {
    let note = match cid {
        23 => tr("質變射程 · 大招 5 秒無法被風箏，暴擊無限刷 E"),
        48 => tr("質變射程 · Q 強化普攻隨射程延伸，站樁啃咬"),
        75 => tr("質變射程 · Q 汲魂痛擊隨射程延伸（最高 425–650）"),
        164 => tr("質變射程 · Q2 真傷隨射程延伸，遠距安全換血"),
        904 => tr("質變射程 · 近戰普攻型輸出核心，拉滿輸出空間"),
        157 | 777 | 82 | 875 | 895 | 234 | 122 | 56 => {
            return Some((tr("技能距離不隨普攻延伸 · 實戰偏向娛樂"), true));
        }
        _ => return None,
    };
    Some((note, false))
}

fn freshness(row: &V, patch: &V) -> f64 {
    let version = row["winRateGamePatch"]
        .as_str()
        .unwrap_or(s(&row["gamePatch"]));
    if version.is_empty() {
        return 0.65;
    }
    if version == patch.as_str().unwrap_or("16.24") {
        1.
    } else {
        0.25
    }
}
// Each target champion belongs to one of five deterministic holdout folds.
// Aggregate only OTHER folds. Center each source row on that champion's baseline.
// This prior is independent of the target champion's uploaded outcomes.
fn population_prior(cid: u64, id: u64) -> f64 {
    type Fold = std::collections::HashMap<u64, (f64, f64)>;
    static PRIORS: std::sync::OnceLock<[Fold; 5]> = std::sync::OnceLock::new();
    let tables = PRIORS.get_or_init(|| {
        let snap = crate::snapshot();
        let mut folds: [Fold; 5] = Default::default();
        for (champ, d) in snap["details"].as_object().unwrap() {
            let base = f(&snap["db"]["champ"][champ]["mayhem"]["winRate"]);
            for (key, r) in d["stats"].as_object().unwrap() {
                let Some(wr) = rate(r) else { continue };
                let games = f(&r["games"]);
                let weight = freshness(r, &snap["db"]["gamePatch"]) * games / (games + 1000.);
                for (fold, table) in folds.iter_mut().enumerate() {
                    if n(&d["id"]) % 5 == fold as u64 {
                        continue;
                    }
                    let entry = table.entry(key.parse().unwrap()).or_default();
                    entry.0 += (wr - base).clamp(-0.15, 0.15) * weight;
                    entry.1 += weight;
                }
            }
        }
        folds
    });
    tables[cid as usize % 5]
        .get(&id)
        .map_or(0., |(sum, weight)| sum / (weight + 8.))
}
fn eligible_offer(champ: &V, a: &V) -> bool {
    valid_augment(a) && !(n(&a["id"]) == 1134 && (1.0..=300.).contains(&f(&champ["range"])))
}
#[derive(Clone)]
struct Context<'a> {
    db: &'a V,
    det: &'a V,
    champ: &'a V,
    base: f64,
    capacity: usize,
    ordinary_used: usize,
    bonus_offer: bool,
    offered: HashSet<u64>,
    band: String,
    history: HashSet<u64>,
    picks: Vec<&'a V>,
    owned: Vec<u64>,
    equipped: Vec<u64>,
    ap: f64,
    mult: f64,
    used: f64,
    estimated_crit: f64,
    limit: f64,
    as_cap: f64,
    as_capped: bool,
    aug_haste: f64,
    styles: Vec<Playstyle>,
    active: Active,
    team: Vec<&'a V>,
    commitment: Option<StyleId>,
    mayhem: bool,
    speed: f64,
    level: f64,
    gold: Option<u64>,
    live_haste: Option<f64>,
    manual: Option<StyleId>,
    prefs: Preferences,
    enemy: enemy::Analysis,
}
impl<'a> Context<'a> {
    fn new(db: &'a V, det: &'a V, p: &V) -> Self {
        let champ = &db["champ"][n(&det["id"]).to_string()];
        let base = champ["mayhem"]["winRate"].as_f64().unwrap_or(0.5);
        let mut seen = HashSet::new();
        let mayhem = p["mode"] != "aram";
        let band = if mayhem && list(&mayhem_rules()["bands"]).contains(&p["headliner"]) {
            s(&p["headliner"])
        } else {
            ""
        };
        let capacity = 4 + usize::from(
            (band == "K/DA" && n(&p["photocards"]) >= 4)
                || (band == "Superfans" && n(&p["level"]) >= 21),
        );
        let picks = ids(&p["picked"])
            .into_iter()
            .filter(|id| mayhem && seen.insert(*id))
            .filter_map(|id| db["aug"].get(id.to_string()))
            .filter(|a| valid_augment(a))
            .take(capacity)
            .collect::<Vec<_>>();
        // K/DA can grant its bonus before the level-15 selection.
        let bonus_used =
            capacity == 5 && (picks.len() == 5 || picks.iter().any(|a| a["id"] == p["bonus_id"]));
        let ordinary_used = picks.len() - usize::from(bonus_used);
        let bonus_offer =
            capacity == 5 && !bonus_used && (ordinary_used == 4 || p["bonus_offer"] == true);
        let owned = buy_ids(&p["owned"]);
        let styles = derive_playstyles(db, det, champ, mayhem);
        let mut commitment = commitment(db, &owned, &styles, n(&champ["id"]), mayhem);
        // A hybrid opener can belong to a different class from its ordered core.
        // Buying that opener should not switch the next two purchases.
        let hybrid = match n(&champ["id"]) {
            157 | 777 if owned.contains(&3153) => Some(Crit),
            81 if owned.contains(&3078) => Some(Bruiser),
            50 | 82 if owned.iter().any(|i| matches!(i, 6657 | 4633)) => Some(ApBurst),
            _ => None,
        };
        if hybrid.is_some_and(|id| {
            styles
                .iter()
                .any(|st| st.id == id && st.health.sync_allowed)
        }) {
            commitment = hybrid;
        }
        let team = if commitment.is_some() {
            vec![]
        } else {
            ids(&p["team"])
                .into_iter()
                .filter_map(|id| db["champ"].get(id.to_string()))
                .collect()
        };
        let manual = StyleId::parse(s(&p["style"]));
        let prefs = Preferences {
            pin: StyleId::parse(s(&p["custom_style"])),
            strict: p["offmeta_policy"] == "strict",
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
        let limit = 1.;
        let gear = owned
            .iter()
            .map(|id| planner::item_crit(db, *id))
            .sum::<f64>();
        let estimate = (gear + picks.iter().map(|x| crit(x, ap)).sum::<f64>()) * mult;
        let live = f(&p["crit"]);
        let live = if live > 1.5 { live / 100. } else { live };
        let used = if fury { estimate } else { estimate.max(live) };
        let aug_haste = picks.iter().map(|a| augments::haste(&key(a), ap)).sum();
        let as_cap = if n(&champ["id"]) == 200 {
            9999.
        } else {
            speed_cap(mayhem, &picks)
        };
        let as_capped = f(&p["speed"]) >= as_cap - 0.1;
        Self {
            db,
            capacity,
            ordinary_used,
            bonus_offer,
            offered: ids(&p["offer"]).into_iter().collect(),
            band: band.into(),
            history: ids(&p["seen_offer_ids"]).into_iter().collect(),
            det,
            champ,
            base,
            picks,
            owned,
            equipped: ids(&p["owned"]),
            ap,
            mult,
            used,
            estimated_crit: estimate,
            limit,
            as_cap,
            as_capped,
            aug_haste,
            styles,
            active,
            team,
            commitment,
            mayhem,
            manual,
            prefs,
            speed: f(&p["speed"]),
            level: p["level"]
                .as_f64()
                .unwrap_or(18.)
                .clamp(1., if mayhem { 21. } else { 18. }),
            gold: p["live"]
                .as_bool()
                .unwrap_or(p["phase"] == "live" || p["gold"].is_number())
                .then(|| f(&p["gold"]) as u64),
            live_haste: p["haste"].as_f64(),
            enemy: enemy::Analysis::read(db, p),
        }
    }
    fn has_any(&self, ids: &[u64]) -> bool {
        self.picks.iter().any(|p| ids.contains(&n(&p["id"])))
    }
    fn score(&self, a: &V) -> V {
        let id = n(&a["id"]);
        let st = &self.det["stats"][id.to_string()];
        let k = key(a);
        // Tencent tier and rank form one bounded prior. WORLD uploads replace it as precision grows.
        let games = if rate(st).is_some() {
            f(&st["games"])
        } else {
            0.
        };
        let fresh = freshness(st, &self.db["gamePatch"]);
        let confidence = fresh * games / (games + 400.);
        let delta = rate(st).unwrap_or(self.base) - self.base;
        let mut prior = 0.;
        if n(&st["tier"]) > 0 {
            prior += (3. - f(&st["tier"])) * 3.
        }
        if n(&st["total"]) > 0 && n(&st["rank"]) > 0 {
            prior += (0.5 - f(&st["rank"]) / f(&st["total"])) * 10.
        }
        if st["source"] == "tencent" && self.db["gamePatch"] == "16.24" {
            prior = prior * 0.35 + 300. * population_prior(n(&self.champ["id"]), id);
        }
        let empirical = 54.
            + fresh * shrink(self.base + delta, self.base, games) * 2.75
            + prior * (1. - confidence);
        let fit_weight = 0.32 * (1. - confidence);
        let mut score = empirical;
        let mask = n(&a["mech"]["build"]);
        if mask != 0 {
            score += fit_weight * if mask & fit(self.champ) != 0 { 6. } else { -9. }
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
            score += if self.active.committed {
                12.
            } else {
                7. * fit_weight
            };
            notes.push(crate::i18n::render(
                "契合{0}",
                &[format_args!("{}", style.label())],
            ));
        } else if (self.active.committed || self.active.manual)
            && !affinity.is_empty()
            && !matches!(k.as_str(), "adapt" | "escapade")
            && (affinity.iter().all(|id| id.ap()) && !style.ap() && style != Enchanter
                || affinity.iter().all(|id| id.physical()) && !style.physical() && !converts
                || affinity == [Tank] && style != Bruiser
                || affinity == [Enchanter] && style.physical())
        {
            score -= if self.active.committed { 18. } else { 14. };
            notes.push(tr("與目前出裝不合").into())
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
            score += 5. * fit_weight;
            notes.push(tr("首輪成型").into());
        }
        if self
            .picks
            .iter()
            .any(|p| augments::ultimate_conflict(id, n(&p["id"])))
        {
            let warning = tr("基本功夫禁用大招，無法觸發大招效果");
            return json!({"id":id,"score":(score-40.).clamp(0.,100.),"tier":tr("避雷"),"synergy":false,"notes":[warning],"conflict":warning,"trio":null,"games":st["games"],"rank":st["rank"],"total":st["total"]});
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
                    && self.compatible_trio(set, Some(id))
                    && f(&t["wr"]) > self.base
                    && n(&t["games"]) >= 100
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
            let g = f(&t["games"]);
            let lower = (f(&t["wr"]) - self.base - 0.82 / g.sqrt()).max(0.);
            score += (if count == 2 { 12. } else { 3. }) * freshness(t, &self.db["gamePatch"]) * g
                / (g + 300.)
                * (lower / 0.08).min(1.);
            notes.insert(
                0,
                crate::i18n::render("實戰組合 {0}/3", &[format_args!("{}", count + 1)]),
            )
        }
        let add = crit(a, self.ap) * self.mult;
        if add > 0. {
            notes.push(crate::i18n::render(
                "暴擊 +{0}%",
                &[format_args!("{:.0}", 100. * add)],
            ));
            if self.mayhem && self.mult == 1. && self.used + add > 1.001 {
                let excess = (self.used + add - 1.).min(add);
                notes.push(tr("海克斯模式 · 超過 100% 的暴擊轉為適性之力").into());
                // Discount only the converted portion. Adaptive stats retain value.
                score -= 6. * excess / add;
            } else if self.used + add > self.limit + 0.001 {
                notes.push(if self.mult == 2. {
                    tr("溢出轉物攻").into()
                } else {
                    tr("暴擊溢出").into()
                });
                score -= if self.mult == 2. { 3. } else { 18. };
                if self.used >= self.limit && k == "itscritical" && self.mult == 1. {
                    conflict = Some(tr("暴擊已滿"))
                }
            }
        }
        if self.as_capped {
            if cap_effect(a) > self.as_cap {
                score += 3.;
            } else if a["mech"]["dv"]["AttackSpeed"].is_number()
                || matches!(k.as_str(), "deft" | "tapdancer" | "zealot")
            {
                score -= 20.;
                notes.push(crate::i18n::render(
                    "攻速接近 {0} 上限",
                    &[format_args!("{:.1}", self.as_cap)],
                ))
            }
        }
        if self.picks.len() >= 3
            && (k.starts_with("quest_")
                || matches!(k.as_str(), "stacksaurus" | "phenomenalevil" | "tankengine"))
        {
            conflict = Some(tr("末輪疊層時間短"));
            score -= 32.
        }
        if matches!(k.as_str(), "overflow" | "mindtomatter")
            && self.champ["mana"].is_string()
            && !uses_mana(self.champ)
        {
            conflict = Some(tr("英雄無魔力條"));
            score -= 40.
        }
        if self.picks.iter().any(|x| {
            matches!(
                (key(x).as_str(), k.as_str()),
                ("adapt", "escapade") | ("escapade", "adapt")
            )
        }) {
            conflict = Some(tr("轉換方向互斥"));
            score -= 40.
        }
        let route = self
            .styles
            .iter()
            .find(|s| !self.active.conversion && s.id == style);
        if route.is_some_and(|s| s.key_augments.contains(&id)) {
            score += 2. * confidence * (delta / 0.03).clamp(0., 1.);
            notes.push(tr("流派核心海克斯").into());
        }
        if let Some((penalty, warning)) = augments::conflict(self, id) {
            score -= penalty;
            conflict = Some(warning);
        } else if !(id == 1004 && n(&self.champ["id"]) == 79)
            && route
                .and_then(|s| s.definition)
                .is_some_and(|b| b.anti_augments.contains(&k))
        {
            score -= 45.;
            conflict = Some(tr("與流派核心機制衝突"));
        }
        let pair = self
            .picks
            .iter()
            .filter_map(|p| augments::partnership(id, n(&p["id"])))
            .max_by_key(|p| p.0);
        if let Some((bonus, _, note)) = pair {
            score += f64::from(bonus);
            synergy = true;
            notes.insert(0, note.into());
        }
        if let Some((points, note)) = augments::mechanic(self, id) {
            score += if points > 0. {
                points * fit_weight
            } else {
                points
            };
            notes.insert(0, note.into());
        }
        if let Some((penalty, note)) = augments::haste_penalty(self, &k) {
            score -= penalty;
            notes.insert(0, note.into());
        }

        if k == "adapt" {
            notes.push(tr("物攻→魔攻（AD轉AP · 搭魔劍／精進）").into());
        } else if k == "escapade" {
            if role(self.champ, "mage")
                && magic(self.champ)
                && !matches!(n(&self.champ["id"]), 4 | 10 | 42 | 55 | 81 | 84 | 145)
            {
                notes.insert(0, tr("魔攻→物攻（AP清零 · 純法師僅普攻受惠）").into());
            } else {
                notes.push(tr("魔攻→物攻（AP清零轉AD · 轉普攻／混傷）").into());
            }
        }
        if id == 1195 {
            let tier = match self.enemy.large_count {
                _ if self.enemy.giant => Some((12., tr("針對敵方大體型／變大 · 最高 +25–30%"))),
                2.. => Some((12., tr("針對敵方大體型／變大 · 最高 +25–30%"))),
                1 => Some((4., tr("含大體型目標 · 穩定 +15–25%"))),
                _ if !self.enemy.known() => None,
                _ if self.enemy.small_count >= 3 => Some((-6., tr("多小型目標 · 體型增傷約 +10%"))),
                _ => Some((0., tr("按體型分級 · 中型目標仍享 +15% 與 20% 跑速"))),
            };
            if let Some((delta, note)) = tier {
                score += delta;
                notes.insert(0, note.into());
            }
        }
        let cid = n(&self.champ["id"]);
        let sword = k == "drawyoursword";
        let scope = scope_bonus(&k);

        if sword || scope.is_some() {
            let range = f(&self.champ["range"]);
            if sword {
                let mult = 1. + ((range - 500.) / 150.).clamp(0., 1.);
                notes.insert(
                    0,
                    crate::i18n::render(
                        "近戰 200 射程 · 物攻／生命 +{0}% · 攻速／跑速／吸血 +{1}%",
                        &[
                            format_args!("{:.0}", 24. * mult),
                            format_args!("{:.0}", 20. * mult),
                        ],
                    ),
                );
                if let Some(note) = sword_note(cid) {
                    notes.insert(0, note.into());
                }
            } else if range > 0.
                && range <= 300.
                && let Some((note, trap)) = melee_note(cid)
            {
                notes.insert(0, note.into());
                if trap
                    && (n(&st["games"]) == 0
                        || rate(st).is_none()
                        || self.det["mayhemOffline"] == true
                        || self.det["offline"] == true)
                {
                    score -= 4.;
                }
            }
            let scopes = self.picks.iter().filter_map(|p| scope_bonus(&key(p)));
            // When picking the sword last, count each range increase but award
            // only the strongest partnership once.
            let bonus = if sword {
                scopes.clone().map(|(_, pts)| pts).max()
            } else if self.picks.iter().any(|p| key(p) == "drawyoursword") {
                scope.map(|(_, pts)| pts)
            } else {
                None
            };
            if let Some(pts) = bonus {
                let distance = 200 + scopes.chain(scope).map(|(r, _)| r).sum::<u64>();

                synergy = true;
                score += f64::from(pts);
                notes.insert(
                    0,
                    crate::i18n::render(
                        "拔劍＋射程聯動 · 保留滿額近戰加成且恢復射程（{0}）",
                        &[format_args!("{}", distance)],
                    ),
                );
            }
        }
        if games >= 1000. && fresh == 1. && delta < -0.015 {
            score = score.min(empirical + if self.active.committed { 3. } else { 2. });
        }
        let complete = trio.is_some_and(|t| {
            list(&t["ids"])
                .iter()
                .all(|i| *i == id || self.picks.iter().any(|a| a["id"] == *i))
        });
        let tier = if conflict.is_some() {
            tr("避雷")
        } else if complete {
            tr("高聯動三件組")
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
    // A partial trio must still be possible after taking the offered card.
    fn compatible_trio(&self, ids: &[V], current: Option<u64>) -> bool {
        let missing = ids
            .iter()
            .filter(|i| !self.picks.iter().any(|p| p["id"] == **i));
        if missing.clone().count()
            > 4usize.saturating_sub(self.ordinary_used)
                + usize::from(self.bonus_offer && current.is_some())
            || missing.clone().any(|i| {
                !eligible_offer(self.champ, &self.db["aug"][n(i).to_string()])
                    || self.history.contains(&n(i))
                    || (current != Some(n(i)) && self.offered.contains(&n(i)))
            })
        {
            return false;
        }
        !ids.iter().any(|id| {
            ids.iter()
                .any(|other| augments::ultimate_conflict(n(id), n(other)))
                || self
                    .picks
                    .iter()
                    .any(|p| augments::ultimate_conflict(n(id), n(&p["id"])))
        })
    }
    fn pivot(&self) -> V {
        planner::build_plan(self)
    }
    fn active_style(&self, plan: &V) -> V {
        let mut active = if let Some(style) = self
            .styles
            .iter()
            .find(|s| !self.active.conversion && s.id == self.active.id)
        {
            json!(style)
        } else {
            let label = if self.active.conversion {
                tr("轉換出裝")
            } else {
                self.active.id.label()
            };
            json!({"id":self.active.id,"label":label,"conversion":self.active.conversion,
                "curated":false,"offmeta":false,"share":0.,"winRate":null,
                "health":health::StyleHealth::new(self.db,self.det,self.mayhem)})
        };
        if list(&plan["path"]).is_empty() {
            active["health"]["syncAllowed"] = json!(false);
        }
        active["mode"] = json!(if self.active.manual { "manual" } else { "auto" });
        active["reason"] = json!(self.active.reason);
        active
    }
    fn route(&self, card: &'a V) -> V {
        if self.picks.len() >= self.capacity || !self.mayhem || !valid_augment(card) {
            return V::Null;
        }
        // Clone only the compact inputs. No recursive offer evaluations or database copies.
        let mut sim = self.clone();
        sim.picks.push(card);
        sim.ordinary_used += usize::from(!self.bonus_offer);
        sim.bonus_offer = false;
        sim.aug_haste += augments::haste(&key(card), self.ap);
        sim.used = self
            .used
            .max(self.estimated_crit + crit(card, self.ap) * self.mult);
        sim.as_cap = self.as_cap.max(speed_cap(sim.mayhem, &sim.picks));
        sim.as_capped = self.speed >= sim.as_cap - 0.1;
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
        let plan = sim.pivot();
        let path = ids(&plan["path"]);
        let core = path
            .iter()
            .filter(|id| !self.owned.contains(id))
            .take(3)
            .copied()
            .collect::<Vec<_>>();
        let names = core
            .iter()
            .take(2)
            .map(|id| s(&self.db["item"][id.to_string()]["name"]))
            .filter(|v| !v.is_empty())
            .collect::<Vec<_>>();
        let preview = sim.active_style(&plan);
        let label = s(&preview["label"]);
        let mut summary = format!("{}{}", if switched { tr("轉") } else { tr("維持") }, label);
        if !names.is_empty() {
            summary.push_str(&crate::i18n::render(
                " · 優先{0}",
                &[format_args!("{}", names.join("／"))],
            ))
        }
        let picked = |id: &V| sim.picks.iter().any(|a| a["id"] == *id);
        let mut targets = vec![];
        if sim.ordinary_used < 4 {
            let mut trios = list(&self.det["trios"])
                .iter()
                .filter(|t| {
                    let trio = list(&t["ids"]);
                    trio.len() == 3
                        && trio.contains(&card["id"])
                        && n(&t["games"]) > 0
                        && sim.compatible_trio(trio, None)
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
                        && valid_augment(&self.db["aug"][n(id).to_string()])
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
    let reroll = !ordered.is_empty()
        && (best.is_none()
            || ordered.len() >= 3 && best.is_some_and(|v| f(&v["score"]) < threshold));
    let tie = best.is_some_and(|v| {
        ordered
            .get(1)
            .is_some_and(|w| w["conflict"].is_null() && f(&v["score"]) - f(&w["score"]) <= 1.5)
    });
    json!({"cards":cards,"best":best.map(|c|&c["id"]),"tie":tie,"reroll":reroll,"threshold":threshold})
}
pub(crate) fn health_summary(db: &V, det: &V, mayhem: bool) -> V {
    crate::i18n::Locale::parse(s(&db["locale"])).run(|| summary(db, det, mayhem))
}
fn summary(db: &V, det: &V, mayhem: bool) -> V {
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
    let locale = crate::i18n::Locale::parse(p["locale"].as_str().unwrap_or(s(&db["locale"])));
    locale.run(|| {
        if locale != crate::i18n::Locale::parse(s(&db["locale"])) {
            let mut translated = db.clone();
            crate::data::localize(&mut translated, locale);
            analyze_local(&translated, det, p)
        } else {
            analyze_local(db, det, p)
        }
    })
}
fn analyze_local(db: &V, det: &V, p: &V) -> V {
    let ctx = Context::new(db, det, p);
    let picked = ids(&p["picked"]);
    let mut seen = picked.iter().copied().collect::<HashSet<_>>();
    let upgrade_offer = ctx.mayhem && ids(&p["offer"]).iter().any(|id| matches!(id, 3170..=3173));
    let mut upgrades = vec![];
    for id in picked.iter().copied().chain(ids(&p["pentakill"])) {
        if ctx.mayhem
            && (3170..=3173).contains(&id)
            && !upgrades.contains(&id)
            && (upgrades.is_empty() && id != 3173 || upgrades.len() == 1 && ctx.level >= 18.)
        {
            upgrades.push(id);
        }
    }
    let mut rarity = None;
    let mut cards = Vec::new();
    if ctx.mayhem && (upgrade_offer || ctx.picks.len() < ctx.capacity) {
        for (index, raw) in list(&p["offer"]).iter().take(4).enumerate() {
            // Missing OCR slots reserve their physical index and hotkey.
            let id = n(raw);
            let a = &db["aug"][id.to_string()];
            if id == 0 || !seen.insert(id) || a["id"] != id {
                cards.push(V::Null);
                continue;
            }
            if upgrade_offer {
                let allowed = if upgrades.is_empty() {
                    id != 3173
                } else {
                    upgrades.len() == 1 && ctx.level >= 18.
                };
                if allowed && (3170..=3173).contains(&id) && !upgrades.contains(&id) {
                    let key = ["Q", "W", "E", "R"][(id - 3170) as usize];
                    cards.push(json!({"id":id,"tier":key,"score":0,"notes":["+20 AH · +10%"],"upgrade":true,"canReroll":false}));
                } else {
                    cards.push(V::Null);
                }
                continue;
            }
            if !valid_augment(a) {
                cards.push(V::Null);
                continue;
            }
            let can_reroll = !list(&p["rerolled_slots"]).contains(&json!(index));
            if can_reroll && rarity.is_none() {
                rarity = a["rarity"].as_u64();
            }
            let mut card = ctx.score(a);
            card["route"] = ctx.route(a);
            // Heuristic utility points. Attached rewards never change a hard conflict.
            let mut bonus = 0.;
            if ctx.band == "Debonair Zed"
                && let gold @ (200 | 350 | 500 | 750) = n(&p["offer_gold"][index])
            {
                card["gold"] = json!(gold);
                bonus = gold as f64 / 125.;
            }
            if ctx.band == "HEARTSTEEL" {
                let sticker = s(&p["stickers"][index]);
                bonus = match sticker {
                    "Aphelios" | "K’Sante" | "Ezreal" => 5.,
                    "Kayn" | "Sett" => 3.,
                    "Yone" => {
                        if ctx.as_capped {
                            2.
                        } else {
                            5.
                        }
                    }
                    _ => 0.,
                };
                if bonus > 0. {
                    card["sticker"] = json!(sticker);
                }
            }
            card["score"] = json!((f(&card["score"]) + bonus).min(100.));
            card["canReroll"] = json!(can_reroll);
            cards.push(card);
        }
    }
    let mut pool = Vec::new();
    if let (Some(offer_rarity), Some(augs)) = (rarity, db["aug"].as_object()) {
        let hacked = ctx.band == "Command Line" && list(&p["rerolled_slots"]).is_empty();
        let target = if hacked {
            (offer_rarity + 1).min(2)
        } else {
            offer_rarity
        };
        for a in augs.values() {
            let id = n(&a["id"]);
            if a["rarity"] == target
                && id != 0
                && eligible_offer(ctx.champ, a)
                && !seen.contains(&id)
                && !ctx.history.contains(&id)
            {
                pool.push(f(&ctx.score(a)["score"]));
            }
        }
    }
    let count = pool.len();
    let mut out = verdict(&cards, pool);
    out["poolSize"] = json!(count);
    let hacked = ctx.band == "Command Line"
        && list(&p["rerolled_slots"]).is_empty()
        && rarity.is_some_and(|r| r < 2);
    let remaining = cards.iter().any(|c| c["canReroll"] == true);
    if !remaining {
        out["reroll"] = json!(false);
    }
    if upgrade_offer {
        out["best"] = V::Null;
        out["tie"] = json!(false);
        out["reroll"] = json!(false);
    }
    out["hackedReroll"] = json!(hacked);
    out["headliner"] = json!(ctx.band);
    out["stickerHistory"] = p["collected"].clone();
    out["capacity"] = json!(ctx.capacity);
    out["ordinaryRemaining"] = json!(4usize.saturating_sub(ctx.ordinary_used));
    out["bonusOffer"] = json!(ctx.bonus_offer);
    out["bonusEquipped"] = json!(ctx.picks.len() - ctx.ordinary_used);
    out["pentakill"] = json!(upgrades);
    if n(&ctx.champ["id"]) == 23 {
        let max = ctx.used + 0.5;
        out["fury"] = json!({"minCrit":ctx.used,"maxCrit":max,"adaptiveAtFull":if ctx.mayhem{75.*(max-1.).max(0.)}else{0.}});
    }
    out["botrkPct"] = json!(botrk_percent(ctx.mayhem));
    out["globalStats"] = json!(enemy::global(ctx.champ, ctx.level, ctx.mayhem));
    out["rarity"] = json!(rarity);
    out["build"] = ctx.pivot();
    out["enemyAnalysis"] = json!(ctx.enemy);
    out["enemyAnalysis"]["recommendations"] = out["build"]
        .as_object_mut()
        .unwrap()
        .remove("recommendations")
        .unwrap_or_else(|| json!([]));
    out["pickedCount"] = json!(ctx.picks.len());
    out["activeStyle"] = ctx.active_style(&out["build"]);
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
    fn sword_pivots_by_class_and_preserves_openers() {
        for (cid, expected) in [
            (360, vec![6333, 6692, 3053]),
            (6, vec![6333, 6610, 3748, 3053]),
            (81, vec![6333, 6610, 3748]),
            (104, vec![6333, 6610, 3748]),
            (110, vec![3153, 6333, 6672]),
            (29, vec![3153, 6333, 6672]),
            (51, vec![6333, 6673, 3031, 3072]),
            (523, vec![6333, 6673, 3031, 3072]),
        ] {
            let db = &crate::snapshot()["db"];
            let det = json!({"id":cid,"aram":{"core":[3032,3085,3031]},"mayhem":{"core":[3032,3085,3031]}});
            let a = analyze(db, &det, &json!({"picked":[1134],"style":"crit"}));
            let path = ids(&a["build"]["path"]);
            assert_eq!(path.first(), Some(&3032), "{cid} {path:?}");
            assert!(path[1..].starts_with(&expected), "{cid} {path:?}");
            assert!(!path.contains(&3085));
            assert!(s(&a["build"]["notes"][0]).contains("移除颶風箭"));
            let normal = analyze(db, &det, &json!({"mode":"aram","picked":[1134]}));
            assert!(ids(&normal["build"]["path"]).contains(&3085));
        }
    }

    #[test]
    fn sword_range_exodia_both_orders_and_all_tiers() {
        let db = &crate::snapshot()["db"];
        let det = json!({"id":51});
        for (scope, range, bonus) in [(1115, "450", 14.), (1071, "350", 10.), (1170, "275", 6.)] {
            for (picked, offer) in [(scope, 1134), (1134, scope)] {
                let card = &db["aug"][offer.to_string()];
                let base = Context::new(db, &det, &json!({})).score(card);
                let paired = Context::new(db, &det, &json!({"picked":[picked]})).score(card);
                assert_ne!(paired["tier"], "高聯動三件組");
                assert_eq!(paired["synergy"], true);
                assert!(paired["trio"].is_null());
                assert!(s(&paired["notes"][0]).contains("拔劍＋射程聯動"));
                assert!(s(&paired["notes"][0]).contains(range));
                assert!((f(&paired["score"]) - f(&base["score"]) - bonus).abs() < 1e-7);
            }
        }
    }

    #[test]
    fn sword_tactical_notes_and_risks() {
        let db = &crate::snapshot()["db"];
        for (cid, hint) in [
            (360, "30%"),
            (51, "1300"),
            (523, "飛輪"),
            (81, "1200"),
            (42, "飛彈"),
            (104, "散彈"),
            (110, "9%"),
            (6, "350"),
            (119, "接斧"),
            (29, "+300"),
            (4, "黃牌"),
            (96, "風險極高"),
            (429, "風險極高"),
            (145, "風險極高"),
        ] {
            let det = json!({"id":cid});
            let c = Context::new(db, &det, &json!({})).score(&db["aug"]["1134"]);
            assert!(s(&c["notes"][0]).contains(hint), "{cid} {c}");
            if cid == 51 {
                assert!(s(&c["notes"][1]).contains("48%"));
                assert!(s(&c["notes"][1]).contains("40%"));
            }
        }
    }

    #[test]
    fn melee_range_breakpoints_and_offline_traps() {
        let db = &crate::snapshot()["db"];
        for cid in [
            23, 48, 904, 75, 164, 157, 777, 82, 875, 895, 234, 122, 56, 51,
        ] {
            for id in ["1115", "1071", "1170"] {
                let det = json!({"id":cid,"stats":{id:{"games":1000,"winRate":0.5}}});
                let mut offline = det.clone();
                offline["mayhemOffline"] = json!(true);
                let score = |d| Context::new(db, d, &json!({})).score(&db["aug"][id]);
                let live = score(&det);
                let note = s(&live["notes"][0]);
                match cid {
                    51 => assert!(!note.contains("質變射程") && !note.contains("技能距離")),
                    23 | 48 | 904 | 75 | 164 => assert!(note.contains("質變射程")),
                    _ => {
                        assert!(note.contains("技能距離不隨普攻延伸"));
                        assert_eq!(f(&live["score"]) - f(&score(&offline)["score"]), 4.);
                    }
                }
            }
        }
    }

    #[test]
    fn real_trio_preserves_order() {
        let v = run(json!({"picked":[1071],"offer":[1047,1081,1225,1002],"crit":1.0}));
        assert_ne!(v["cards"][1]["tier"], "高聯動三件組");
        assert!(v["cards"][0]["conflict"].is_null());
        assert_ne!(v["best"], 1047);
        assert_eq!(v["cards"][3]["id"], 1002);
        assert_eq!(v["reroll"], false)
    }
    #[test]
    fn no_raw_exodia() {
        let v = run(json!({"offer":[1081,1071]}));
        assert_ne!(v["cards"][0]["tier"], "高聯動三件組");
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
        for (id, c) in [
            (2010, 0.25),
            (3123, 0.25),
            (1415, 0.25),
            (1047, 0.5),
            (1048, 0.34),
            (2009, 0.35),
        ] {
            assert!((crit(&crate::snapshot()["db"]["aug"][id.to_string()], 200.) - c).abs() < 1e-6)
        }
    }
    #[test]
    fn fury_and_double() {
        let db = &crate::snapshot()["db"];
        for id in [157, 777, 23] {
            let d = json!({"id":id});
            let c = Context::new(db, &d, &json!({"picked":[1047],"crit":0.9}));
            assert_eq!(c.used, if id == 23 { 0.5 } else { c.limit })
        }
    }
    #[test]
    fn axis_fallback() {
        let a = json!({"mech":{"tags":128,"build":512}});
        assert_eq!(family(&a, &a), Some("暴擊"))
    }
    #[test]
    fn attack_speed_and_quest() {
        let mut p = json!({"offer":[1022,1079,1152],"picked":[1071,1002,1048]});
        let a = run(p.clone());
        p["speed"] = json!(4.95);
        let b = run(p);
        assert!(f(&a["cards"][0]["score"]) > f(&b["cards"][0]["score"]));
        assert!(f(&a["cards"][1]["score"]) >= f(&b["cards"][1]["score"]));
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
        assert_eq!(open["cards"][0]["conflict"], "禁用大絕衝突");
        for id in ["crit", "onhit"] {
            assert!(f(&style(&open, id)["share"]) > 0.)
        }
        let core = n(&ult["keyAugments"][0]);
        let owned = champ(22, json!({"owned":[3118,4628],"offer":[core]}));
        assert_eq!(owned["activeStyle"]["id"], "ult_haste");
        assert_eq!(owned["activeStyle"]["reason"], "依已買裝備延續");
        assert!(ids(&owned["build"]["path"]).starts_with(&[3118, 4628, 6696]));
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
            json!({"picked":[1205],"custom_style":"ap_burst"}),
            json!({"style":"ap_burst","owned":[3031]}),
            json!({"mode":"aram","style":"ap_burst"}),
        ] {
            let out = champ(236, input);
            assert_eq!(out["activeStyle"]["label"], ap["label"]);
            assert_eq!(out["build"]["skills"], json!(["W", "E", "Q"]));
            assert_eq!(out["build"]["core"][0], 6655);
            assert!(!ids(&out["build"]["core"]).contains(&3118));
            assert_eq!(out["build"]["boots"][0], ap["boots"][0]);
            for field in ["starter", "skills", "runes"] {
                assert_eq!(out["build"][field], ap[field])
            }
        }
        assert_eq!(
            champ(236, json!({"picked":[1205],"style":"crit"}))["activeStyle"]["id"],
            "crit"
        );
    }
    #[test]
    fn explicit_pins_can_select_curated_routes_even_without_detail_stats() {
        let seed = crate::snapshot();
        for id in [236, 29, 110, 145, 22, 221, 24, 107, 5, 106, 10] {
            let d = &seed["details"][id.to_string()];
            let bare = json!({"id":id});
            let v = analyze(
                &seed["db"],
                if d.is_null() { &bare } else { d },
                &json!({"picked":[1205],"custom_style":offmeta::catalog().iter().find(|b|b.champ_id==id && (b.style.ap()||b.style==UltHaste)).unwrap().style}),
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
                    &json!({"style":entry.style,"mode":mode,"speed":5.0,"crit":1.0,"picked":[1002]}),
                );
                assert_eq!(out["activeStyle"]["label"], entry.title);
                assert_eq!(out["activeStyle"]["reason"], "手動切換流派");
                for i in ids(&out["build"]["path"]) {
                    let row = &seed["db"]["item"][i.to_string()];
                    assert_eq!(planner::item_crit(&seed["db"], i), 0.);
                    assert_eq!(f(&row["as"]), 0.);
                    assert!(!list(&row["tags"]).contains(&json!("AttackSpeed")));
                }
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
                assert!((1..=3).contains(&list(&st["core"]).len()));
                assert!(f(&st["winRate"]) > 0.);
                for id in ids(&st["core"]).into_iter().chain(ids(&st["late"])) {
                    let actual = champion_item_style(
                        id,
                        &crate::snapshot()["db"]["item"][id.to_string()],
                        pure_marksman(&crate::snapshot()["db"]["champ"][cid.to_string()]),
                        cid,
                        true,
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
        assert!(ids(&aram["build"]["path"]).starts_with(&[3084, 3119, 3065]));
    }
    #[test]
    fn investment_requires_both_thresholds_and_ignores_boots_and_small_parts() {
        let mut db = crate::snapshot()["db"].clone();
        let det = &crate::snapshot()["details"]["54"];
        let styles = derive_playstyles(&db, det, &db["champ"]["54"], true);
        db["item"]["3084"]["price"] = json!(2400);
        db["item"]["3118"]["price"] = json!(1200);
        assert_eq!(
            commitment(&db, &[3084, 3118, 3006], &styles, 54, true),
            Some(Tank)
        );
        assert_eq!(commitment(&db, &[3084], &[], 54, true), None);
        db["item"]["3118"]["price"] = json!(1201);
        assert_eq!(commitment(&db, &[3084, 3118], &styles, 54, true), None);
        db["item"]["3084"]["price"] = json!(2399);
        for owned in [vec![3084], vec![1038, 1038], vec![3006, 3006]] {
            assert_eq!(commitment(&db, &owned, &styles, 54, true), None);
        }
    }
    #[test]
    fn ownership_changes_scoring_and_resolver_priority() {
        let open = champ(54, json!({"offer":[3049,1097]}));
        let tank = champ(54, json!({"owned":[3084,3047],"offer":[3049,1097]}));
        assert_eq!(open["activeStyle"]["reason"], "較高估算替代流派");
        assert_eq!(tank["activeStyle"]["reason"], "依已買裝備延續");
        assert_eq!(tank["cards"][0]["notes"][0], "契合護甲坦克");
        assert_eq!(tank["cards"][1]["notes"][0], "與目前出裝不合");
        assert!(f(&tank["cards"][0]["score"]) >= f(&open["cards"][0]["score"]));
        assert!(f(&tank["cards"][1]["score"]) < f(&open["cards"][1]["score"]));
        let partial = champ(54, json!({"team":[22,51,222,21],"owned":[3118,3084]}));
        assert_eq!(partial["activeStyle"]["reason"], "隊伍缺前排");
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
        // #1–3 and #7 are unavailable. P65 of [54,57,60] is 57.
        let out = analyze(&db, &det, &json!({"picked":[7],"offer":[0,1,2,3]}));
        assert_eq!(out["rarity"], 0);
        assert_eq!(out["threshold"], 57.);
        assert_eq!(out["reroll"], true);
        let mixed = analyze(&db, &det, &json!({"offer":[999,8,1,2]}));
        assert_eq!(mixed["rarity"], 2);
        assert_eq!(mixed["threshold"], 60.);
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
            json!([3118, 4645, 3089])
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
        let d =
            json!({"id":222,"trios":[{"ids":[1,2,3],"wr":0.8,"games":300,"gamePatch":"16.24"}]});
        let mut db = db.clone();
        for id in 1..=3 {
            db["aug"][id.to_string()] = json!({"id":id,"name":"T","rarity":1});
        }
        for (picks, bonus) in [(vec![], 0.), (vec![1], 1.5), (vec![1, 2], 6.)] {
            let p = json!({"picked":picks});
            let c = Context::new(&db, &d, &p).score(&db["aug"]["3"]);
            assert_eq!(f(&c["score"]), 54. + bonus);
            assert_eq!(c["tier"] == "高聯動三件組", bonus == 6.);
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
            "ap_burst"
        );
        assert_ne!(
            champ(54, json!({"picked":[1095]}))["activeStyle"]["id"],
            "enchanter"
        );
        for id in [1095, 3039, 1037] {
            assert_eq!(champ(16, json!({"picked":[id]}))["build"]["path"][0], 6617);
        }
        let capped = run(json!({"speed":4.95,"picked":[1225]}));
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
        assert_ne!(bare["activeStyle"]["health"]["status"], "unobserved");
        d["aram"]["coreSets"] = json!([{"ids":[3032,3085,3153],"win":300,"play":500},{"ids":[3118,4628,6696],"win":190,"play":500}]);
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

#[cfg(test)]
mod audit;

#[cfg(test)]
mod release;
