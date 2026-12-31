//! Item distribution and champion-specific routes. Each item contributes to one cluster only.
use crate::data::*;
use StyleId::*;
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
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
}
pub(super) const ALL: [StyleId; 8] = [
    Crit, Onhit, Lethality, ApBurst, ApBurn, Tank, Bruiser, Enchanter,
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
            Enchanter => &[6617, 6616, 3504, 3107, 6621, 6620, 2530],
        }
    }
    pub fn boots(self) -> &'static [u64] {
        match self {
            Tank | Bruiser => &[3047, 3111],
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
    label: &'static str,
    pub core: Vec<u64>,
    pub late: Vec<u64>,
    pub boots: Vec<u64>,
    share: f64,
    win_rate: Option<f64>,
}

pub(super) fn role(champ: &V, name: &str) -> bool {
    list(&champ["roles"]).iter().any(|r| r == name)
}
pub(super) fn magic(champ: &V) -> bool {
    champ["damage"] == "Magic" || (s(&champ["damage"]).is_empty() && champ["roles"][0] == "mage")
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
        3078 | 3161 | 6333 | 3071 | 3156 | 3072 | 2517 => Bruiser,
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
    wins: f64,
    games: f64,
}
pub(super) fn derive_playstyles(db: &V, det: &V, champ: &V) -> Vec<Playstyle> {
    let b = &det["mayhem"];
    let mut boots = ids(&b["boots"]);
    let mut groups: [Group; 8] = Default::default();
    let mut rows = list(&det["items"]).iter().collect::<Vec<_>>();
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
            items.push((id, f(&row["pickRate"]), row));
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
    // Shared AP finishers follow the leading AP anchors. A deathcap on a burn build
    // alone is not evidence for another burst playstyle.
    let burn_first = items
        .iter()
        .find_map(|(id, _, _)| item_style(*id, &db["item"][id.to_string()]).filter(|s| s.ap()))
        == Some(ApBurn);
    let mut seen = std::collections::HashSet::new();
    for (id, weight, row) in items {
        if boots.contains(&id) || !seen.insert(id) {
            continue;
        }
        let Some(mut style) = item_style(id, &db["item"][id.to_string()]) else {
            continue;
        };
        if style == ApBurst && burn_first {
            style = ApBurn
        }
        let group = &mut groups[style as usize];
        group.ids.push(id);
        // Compare the three strongest pieces so many situational alternatives don't dominate.
        if group.ids.len() <= 3 {
            group.weight += weight
        }
        if let Some(rate) = row["winRate"].as_f64() {
            group.wins += rate * f(&row["games"]);
            group.games += f(&row["games"]);
        }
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
        if g.ids.is_empty() || (!styles.is_empty() && (g.ids.len() < 2 || g.weight < top * 0.10)) {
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
            core: path,
            late: late.into_iter().take(8).collect(),
            boots: shoes,
            share: g.weight,
            win_rate: if g.games > 0. {
                Some(g.wins / g.games)
            } else {
                None
            },
        });
        if styles.len() == 3 {
            break;
        }
    }
    let total = styles.iter().map(|s| s.share).sum::<f64>();
    let count = styles.len();
    for style in &mut styles {
        style.share = if total > 0. {
            style.share / total
        } else {
            1. / count as f64
        };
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
        styles.push(Playstyle {
            id,
            label: id.label(),
            core: ids(&b["core"]),
            late: ids(&b["late"]),
            boots,
            share: 1.,
            win_rate: None,
        });
    }
    styles
}

pub(super) fn commitment(db: &V, owned: &[u64], styles: &[Playstyle]) -> Option<StyleId> {
    let mut gold = [0.; 8];
    for id in owned {
        let it = &db["item"][id.to_string()];
        let cost = f(&it["price"]);
        if cost < 1000. {
            continue;
        }
        if let Some(mut style) = item_style(*id, it) {
            if style == ApBurst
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
