//! Item distribution and champion-specific routes. Each item contributes to one cluster only.
use super::health::{self, StyleHealth};
use super::offmeta::{self, Build};
use crate::data::*;
use StyleId::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum StyleId {
    Crit,
    Onhit,
    Lethality,
    ApBurst,
    ApBurn,
    Tank,
    Bruiser,
    Enchanter,
    UltHaste,
}
pub(super) const ALL: [StyleId; 9] = [
    Crit, Onhit, Lethality, ApBurst, ApBurn, Tank, Bruiser, Enchanter, UltHaste,
];

impl StyleId {
    pub fn label(self) -> &'static str {
        match self {
            Crit => "暴擊射手",
            Onhit => "攻速特效",
            Lethality => "穿甲消耗",
            ApBurst => "AP 爆發",
            ApBurn => "AP 灼燒",
            Tank => "護甲坦克",
            Bruiser => "鬥士續戰",
            Enchanter => "治療護盾",
            UltHaste => "大招冷卻",
        }
    }
    pub fn parse(raw: &str) -> Option<Self> {
        Some(match raw {
            "crit" => Crit,
            "onhit" => Onhit,
            "lethality" => Lethality,
            "ap_burst" => ApBurst,
            "ap_burn" => ApBurn,
            "tank" => Tank,
            "bruiser" => Bruiser,
            "enchanter" => Enchanter,
            "ult_haste" => UltHaste,
            _ => return None,
        })
    }
    pub fn ap(self) -> bool {
        matches!(self, ApBurst | ApBurn)
    }
    pub fn physical(self) -> bool {
        matches!(self, Crit | Onhit | Lethality | Bruiser)
    }
    pub fn anchors(self) -> &'static [u64] {
        match self {
            Crit => &[3031, 6676, 3085, 3036, 3032, 3094, 6673],
            Onhit => &[3153, 3124, 3091, 3302, 3115, 6672, 3087],
            Lethality => &[126697, 6701, 3142, 6696, 6694, 3004, 6695],
            ApBurst => &[3118, 4645, 4646, 3089, 3135, 3157, 3102],
            ApBurn => &[2503, 6653, 3116, 3118, 4645, 3089, 3135],
            Tank => &[3084, 2502, 3075, 3110, 3083, 3065, 6665, 2504],
            Bruiser => &[3078, 3161, 6333, 3071, 3156, 3072, 2517],
            UltHaste => &[3118, 4005, 4628, 6696],
            Enchanter => &[6617, 6616, 3504, 3107, 6621, 6620, 2530],
        }
    }
    pub fn boots(self) -> &'static [u64] {
        match self {
            Tank | Bruiser => &[3047, 3111],
            UltHaste => &[3158, 3020],
            ApBurst | ApBurn => &[3020, 3158],
            Enchanter => &[3158, 3009, 3111],
            Lethality => &[3158, 3008],
            Crit | Onhit => &[3006, 3008],
        }
    }
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Playstyle {
    pub id: StyleId,
    pub label: &'static str,
    pub curated: bool,
    pub offmeta: bool,
    pub key_augments: Vec<u64>,
    #[serde(flatten)]
    pub definition: Option<&'static Build>,
    pub core: Vec<u64>,
    pub late: Vec<u64>,
    pub boots: Vec<u64>,
    pub share: f64,
    win_rate: Option<f64>,
    pub health: StyleHealth,
    pub recommendation_score: Option<f64>,
    #[serde(skip)]
    pub representatives: Vec<u64>,
    #[serde(skip)]
    pub mainstream: bool,
}

pub(super) fn role(champ: &V, name: &str) -> bool {
    list(&champ["roles"]).iter().any(|r| r == name)
}
pub(super) fn magic(champ: &V) -> bool {
    champ["damage"] == "Magic" || (s(&champ["damage"]).is_empty() && champ["roles"][0] == "mage")
}
pub(super) fn pure_marksman(champ: &V) -> bool {
    role(champ, "marksman") && !role(champ, "fighter") && !role(champ, "tank")
}
pub(super) fn champion_item_style(id: u64, it: &V, marksman: bool) -> Option<StyleId> {
    if marksman && matches!(id, 3072 | 2517) {
        Some(Crit)
    } else {
        item_style(id, it)
    }
}
fn tag(it: &V, name: &str) -> bool {
    list(&it["tags"]).iter().any(|t| t == name)
}
pub(super) fn item_style(id: u64, it: &V) -> Option<StyleId> {
    if tag(it, "Boots") || matches!(id, 1001 | 3006 | 3008 | 3009 | 3020 | 3047 | 3111 | 3158) {
        return None;
    }
    Some(match id {
        2503 | 6653 | 3116 => ApBurn,
        3084 | 2502 | 3083 | 6665 | 3075 | 3110 | 3065 | 2504 | 3068 | 3143 | 3121 | 6662
        | 6664 | 4401 => Tank,
        3153 | 3124 | 3091 | 3302 | 3115 | 6672 | 3087 | 2510 => Onhit,
        6697 | 126697 | 6701 | 3142 | 6696 | 6694 | 3004 | 3042 | 6695 | 3814 => Lethality,
        6617 | 6616 | 3504 | 3107 | 6621 | 6620 | 2530 | 3222 | 4005 => Enchanter,
        3031 | 6676 | 3085 | 3036 | 3033 | 3032 | 3094 | 6675 => Crit,
        3118 | 4645 | 4646 | 3089 | 3135 | 3157 | 3102 | 6655 | 3137 => ApBurst,
        3053 | 6610 | 3073 | 3078 | 3161 | 6333 | 3071 | 3156 | 3072 | 2517 => Bruiser,
        _ if f(&it["crit"]) > 0. || tag(it, "CriticalStrike") => Crit,
        _ if tag(it, "HealAndShieldPower") || tag(it, "ManaRegen") && tag(it, "SpellDamage") => {
            Enchanter
        }
        _ if f(&it["as"]) > 0. || tag(it, "AttackSpeed") => Onhit,
        _ if f(&it["ap"]) > 0. || tag(it, "SpellDamage") => ApBurst,
        _ if f(&it["ad"]) > 0. || tag(it, "Damage") => {
            if tag(it, "ArmorPenetration") && f(&it["hp"]) == 0. {
                Lethality
            } else {
                Bruiser
            }
        }
        _ if f(&it["armor"]) + f(&it["mr"]) + f(&it["hp"]) > 0.
            || ["Health", "Armor", "SpellBlock", "MagicResist"]
                .iter()
                .any(|t| tag(it, t)) =>
        {
            Tank
        }
        _ => return None,
    })
}
#[derive(Default)]
struct Group {
    ids: Vec<u64>,
    weight: f64,
    observed: usize,
}
pub(super) fn derive_playstyles(db: &V, det: &V, champ: &V, mayhem: bool) -> Vec<Playstyle> {
    let b = &det[if mayhem { "mayhem" } else { "aram" }];
    let curated = offmeta::catalog()
        .iter()
        .filter(|b| b.champ_id == n(&det["id"]))
        .collect::<Vec<_>>();
    let health = StyleHealth::new(db, det, mayhem);
    let marksman = pure_marksman(champ);
    let mut boots = ids(&b["boots"]);
    let mut groups: [Group; ALL.len()] = Default::default();
    let mut rows = list(&det["items"])
        .iter()
        .filter(|_| mayhem)
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| f(&b["pickRate"]).total_cmp(&f(&a["pickRate"])));
    let mut items = vec![];
    for row in rows {
        let id = n(&row["id"]);
        if id == 0 {
            continue;
        }
        if row["isBoots"] == true {
            if !boots.contains(&id) {
                boots.push(id)
            }
        } else {
            let weight = f(&row["pickRate"]);
            if weight > 0. {
                items.push((id, weight, row));
            }
        }
    }
    // Older details have only a ranked buy list. Use rank as weight, never invent game counts.
    if items.is_empty() {
        items.extend(
            ids(&b["core"])
                .into_iter()
                .chain(ids(&b["late"]))
                .enumerate()
                .map(|(i, id)| (id, 1. / (i + 1) as f64, &V::Null)),
        );
    }
    if !mayhem {
        for row in list(&b["coreSets"]) {
            for id in ids(&row["ids"]) {
                items.push((id, f(&row["pick_rate"]), &V::Null));
            }
        }
    }
    // Shared AP finishers follow the leading AP anchors. A deathcap on a burn build
    // alone is not evidence for another burst playstyle.
    let burn_first = items
        .iter()
        .find_map(|(id, _, _)| item_style(*id, &db["item"][id.to_string()]).filter(|s| s.ap()))
        == Some(ApBurn);
    // Require a defining first purchase and another core piece before pooling hybrid stats.
    let hybrid = curated.iter().find(|b| {
        b.style == UltHaste
            && items.iter().any(|r| r.0 == b.core[0])
            && b.core
                .iter()
                .skip(1)
                .any(|id| items.iter().any(|r| r.0 == *id))
    });
    let mut seen = std::collections::HashSet::new();
    for (id, weight, row) in items {
        if boots.contains(&id)
            || db["item"][id.to_string()]["price"]
                .as_u64()
                .is_some_and(|p| p < 1000)
            || !seen.insert(id)
        {
            continue;
        }
        let Some(mut style) = champion_item_style(id, &db["item"][id.to_string()], marksman) else {
            continue;
        };
        if hybrid.is_some_and(|b| b.core.contains(&id) || id == 6696) {
            style = UltHaste;
        } else if style == ApBurst && burn_first {
            style = ApBurn
        }
        let group = &mut groups[style as usize];
        group.ids.push(id);
        // Compare the three strongest pieces so many situational alternatives don't dominate.
        if group.ids.len() <= 3 {
            group.weight += weight
        }
        if n(&row["games"]) >= 400 && row["winRate"].is_number() {
            group.observed += 1
        }
    }
    if marksman
        && !groups[Bruiser as usize]
            .ids
            .iter()
            .any(|id| matches!(id, 3078 | 3161 | 3071 | 3053 | 6610 | 3073))
    {
        groups[Bruiser as usize] = Group::default();
    }
    let mut ranked = ALL;
    ranked.sort_by(|a, b| {
        groups[*b as usize]
            .weight
            .total_cmp(&groups[*a as usize].weight)
    });
    let top = groups[ranked[0] as usize].weight;
    let mut styles = vec![];
    for id in ranked {
        let g = &groups[id as usize];
        if g.ids.is_empty()
            || (!styles.is_empty()
                && (g.ids.len() < 2 || g.weight < top * 0.04 && g.observed < 2 && mayhem))
        {
            continue;
        }
        let mut path = g.ids.clone();
        if id == ApBurn && !burn_first {
            path.extend_from_slice(&groups[ApBurst as usize].ids);
        }
        if path.len() < 3 {
            for &item in id.anchors() {
                if !path.contains(&item) && db["item"][item.to_string()].is_object() {
                    path.push(item)
                }
                if path.len() >= 3 {
                    break;
                }
            }
        }
        let late = path.split_off(path.len().min(3));
        let mut shoes = boots
            .iter()
            .copied()
            .filter(|i| id.boots().contains(i))
            .collect::<Vec<_>>();
        if shoes.is_empty() && n(&champ["id"]) != 69 {
            shoes.extend(
                id.boots()
                    .iter()
                    .filter(|i| db["item"][i.to_string()].is_object()),
            );
        }
        styles.push(Playstyle {
            id,
            label: id.label(),
            curated: false,
            offmeta: !styles.is_empty(),
            key_augments: vec![],
            definition: None,
            core: path,
            late: late.into_iter().take(8).collect(),
            boots: shoes,
            share: g.weight,
            health: health.clone(),
            recommendation_score: None,
            mainstream: styles.is_empty(),
            // Shared finishers (including Collector, used in both crit and penetration)
            // are poor identifiers of a build even when popular in a later slot.
            representatives: g
                .ids
                .iter()
                .copied()
                .filter(|i| {
                    !matches!(
                        i,
                        3089 | 3135
                            | 3137
                            | 3157
                            | 3102
                            | 3036
                            | 3033
                            | 3072
                            | 2517
                            | 3026
                            | 3165
                            | 6676
                            | 6694
                            | 6695
                            | 3814
                            | 6696
                            | 3156
                    )
                })
                .take(3)
                .collect(),
            win_rate: None,
        });
    }
    if styles.is_empty() {
        let id = if role(champ, "tank") {
            Tank
        } else if role(champ, "marksman") {
            Crit
        } else if role(champ, "support") {
            Enchanter
        } else if magic(champ) {
            ApBurst
        } else {
            Bruiser
        };
        // With no item evidence a role fallback must never impersonate an off-meta build.
        let id = std::iter::once(id)
            .chain(ALL)
            .find(|id| !curated.iter().any(|b| b.style == *id))
            .unwrap_or(id);
        styles.push(Playstyle {
            id,
            label: id.label(),
            curated: false,
            offmeta: false,
            key_augments: vec![],
            definition: None,
            core: ids(&b["core"]),
            late: ids(&b["late"]),
            boots,
            share: 0.,
            health: health.clone(),
            recommendation_score: None,
            mainstream: true,
            representatives: vec![],
            win_rate: None,
        });
    }
    for build in curated {
        let existing = styles.iter().position(|s| s.id == build.style);
        let route = Playstyle {
            id: build.style,
            label: &build.title,
            definition: Some(build),
            curated: true,
            offmeta: existing != Some(0),
            health: health.clone(),
            recommendation_score: None,
            mainstream: existing == Some(0),
            representatives: build.core.clone(),
            key_augments: if mayhem {
                build.augment_ids(db)
            } else {
                vec![]
            },
            core: build.core.clone(),
            late: build.late.clone(),
            boots: build.boots.clone(),
            share: existing.map_or(0., |i| styles[i].share),
            win_rate: None,
        };
        if let Some(i) = existing {
            styles[i] = route
        } else {
            styles.push(route)
        }
    }
    if !mayhem {
        // A late alternative must not change the identity of OP.GG's first core.
        let opener = ids(&b["core"]);
        let overlap = |st: &Playstyle| st.core.iter().filter(|id| opener.contains(id)).count();
        if let Some((index, _)) = styles
            .iter()
            .enumerate()
            .max_by_key(|(_, st)| (overlap(st), st.mainstream))
        {
            for (i, st) in styles.iter_mut().enumerate() {
                st.mainstream = i == index;
            }
        }
    }
    normalize(&mut styles);
    health::evaluate(db, det, champ, mayhem, &mut styles);
    for st in &mut styles {
        st.win_rate = st.health.estimated_wr
    }
    styles
}

// Limit presentation only after resolving the full field, including low-share winners.
pub(super) fn displayed(
    mut styles: Vec<Playstyle>,
    active: StyleId,
    pin: Option<StyleId>,
) -> Vec<Playstyle> {
    let best = styles
        .iter()
        .filter(|s| s.health.auto_eligible)
        .max_by(|a, b| {
            a.recommendation_score
                .unwrap_or_default()
                .total_cmp(&b.recommendation_score.unwrap_or_default())
        })
        .map(|s| s.id);
    while styles.len() > 5 {
        let Some(i) = styles
            .iter()
            .rposition(|s| !s.curated && s.id != active && Some(s.id) != best && Some(s.id) != pin)
        else {
            break;
        };
        styles.remove(i);
    }
    normalize(&mut styles);
    styles
}
fn normalize(styles: &mut [Playstyle]) {
    let total = styles.iter().map(|s| s.share).sum::<f64>();
    if total > 0. {
        for style in styles {
            style.share /= total;
        }
    }
}

pub(super) fn commitment(db: &V, owned: &[u64], styles: &[Playstyle]) -> Option<StyleId> {
    // Two distinct signature items outweigh a generic class vote (e.g. Mandate + Malignance).
    for route in styles.iter().filter(|s| s.curated) {
        let hits = route
            .core
            .iter()
            .chain(route.late.first().filter(|_| route.id == UltHaste))
            .filter(|id| owned.contains(id))
            .count();
        if hits >= 2 {
            return Some(route.id);
        }
    }
    let mut gold = [0.; ALL.len()];
    let ap_route = styles.iter().find(|s| s.curated && s.id.ap());
    let adc = styles.iter().any(|s| {
        s.id == Crit
            && s.core
                .iter()
                .chain(&s.late)
                .any(|id| matches!(id, 3072 | 2517))
    });
    for id in owned {
        let it = &db["item"][id.to_string()];
        let cost = f(&it["price"]);
        if cost < 1000. {
            continue;
        }
        if let Some(mut style) = champion_item_style(*id, it, adc) {
            // An AP bridge purchase counts toward the champion's AP route when
            // it is explicitly listed there, including Nashor's Tooth.
            if let Some(route) = ap_route
                && (matches!(id, 3115 | 3146 | 2510) && route.core.contains(id)
                    || style.ap() && !styles.iter().any(|s| s.id == style))
            {
                style = route.id;
            } else if style == ApBurst
                && styles.iter().any(|s| s.id == ApBurn)
                && !styles.iter().any(|s| s.id == ApBurst)
            {
                style = ApBurn;
            }
            gold[style as usize] += cost;
        }
    }
    let mut ranked = ALL;
    ranked.sort_by(|a, b| gold[*b as usize].total_cmp(&gold[*a as usize]));
    let best = gold[ranked[0] as usize];
    (best >= 2400. && best - gold[ranked[1] as usize] >= 1200.).then_some(ranked[0])
}
