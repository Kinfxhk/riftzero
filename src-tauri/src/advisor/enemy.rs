//! Count enemies, not individual items. Unknown rosters are neutral in champ select.
use super::*;
use serde::Serialize;

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Analysis {
    pub ap_pct: Option<u64>,
    pub large_count: usize,
    pub small_count: usize,
    #[serde(skip)]
    pub high_pen: bool,
    #[serde(skip)]
    pub hard_cc: usize,
    #[serde(skip)]
    pub attackers: usize,
    pub target_mr: f64,
    pub tank_count: usize,
    pub hp_stackers: usize,
    pub armor_stackers: usize,
    pub mr_stackers: usize,
    pub heal_count: usize,
    pub shield_count: usize,
    #[serde(skip)]
    heal: bool,
    #[serde(skip)]
    shield: bool,
    #[serde(skip)]
    resist: bool,
    #[serde(skip)]
    pub giant: bool,
}
#[derive(Serialize)]
pub(super) struct Global {
    pub hp: f64,
    pub armor: f64,
    pub mr: f64,
    pub regen: f64,
}
pub(super) fn global(c: &V, level: f64, mayhem: bool) -> Global {
    let melee = f(&c["range"]) <= 300.;
    // Wiki endpoints are levels 1 and 18. Keep the documented maximum at levels 19–21.
    let t = (level.clamp(1., 18.) - 1.) / 17.;
    let resist = if !mayhem {
        0.
    } else if melee {
        15.
    } else {
        2. + 23. * t
    };
    Global {
        hp: if mayhem {
            20. + t * if melee { 580. } else { 380. }
        } else {
            0.
        },
        armor: resist,
        mr: resist,
        regen: if mayhem { 0.10 } else { 0. },
    }
}
impl Analysis {
    pub fn read(db: &V, p: &V) -> Self {
        let flags = if p["mode"] == "aram" {
            &V::Null
        } else {
            &p["enemyThreats"]
        };
        let mut out = Self {
            target_mr: 60.,
            giant: flags["giant"] == true,
            heal: flags["heal"] == true,
            shield: flags["shield"] == true,
            resist: flags["resist"] == true,
            ..Default::default()
        };
        let (mut magic_weight, mut total) = (0., 0.);
        let mut resistances = Vec::new();
        for e in list(&p["enemies"]).iter().take(5) {
            let id = n(&e["id"]);
            let c = &db["champ"][id.to_string()];
            let tags = s(&c["tags"]);
            let mut hp = false;
            let mut large = [
                3, 6, 12, 14, 31, 33, 36, 48, 50, 53, 54, 57, 58, 72, 75, 77, 79, 82, 89, 106, 111,
                113, 120, 122, 136, 154, 201, 223, 266, 420, 516, 526, 875, 897,
            ]
            .contains(&id);
            let (mut armor, mut mr) = (0., 0.);
            let healers = [
                8, 10, 11, 16, 19, 23, 25, 36, 37, 40, 44, 50, 57, 60, 75, 76, 114, 122, 141, 147,
                517, 106, 5, 203, 235, 266, 267, 350, 420, 432, 497, 887, 902,
            ];
            let shielders = [
                25, 37, 40, 43, 44, 54, 59, 61, 64, 78, 82, 98, 99, 111, 117, 147, 223, 350, 412,
                888, 910, 427, 497, 875, 902,
            ];
            let mut heal = id != 360 && (tags.contains("Healing") || healers.contains(&id));
            let mut shield = id != 3 && (tags.contains("Shield") || shielders.contains(&id));
            out.tank_count += usize::from(
                role(c, "tank") || tags.contains("Vanguard") || tags.contains("Warden"),
            );
            let (mut ap, mut ad) = (0., 0.);
            for item in ids(&e["owned"]) {
                let row = &db["item"][item.to_string()];
                large |= item == 3084;
                out.high_pen |= matches!(item, 3036 | 3033 | 3135 | 3137 | 6694 | 3071);
                hp |= matches!(item, 3084 | 3083 | 2502 | 3119 | 3121 | 3068 | 6664);
                heal |= matches!(
                    item,
                    3072 | 3074 | 3153 | 4633 | 6617 | 3107 | 6616 | 3146 | 2517
                ) || list(&row["tags"]).iter().any(|x| {
                    matches!(
                        s(x),
                        "LifeSteal" | "SpellVamp" | "Omnivamp" | "HealAndShieldPower"
                    )
                });
                shield |= matches!(item, 6673 | 3040 | 3121 | 3053 | 6692 | 3190);
                armor += f(&row["armor"]);
                mr += f(&row["mr"]);
                ap += f(&row["ap"]) / 75.;
                ad += f(&row["ad"]) / 50.;
            }
            out.large_count += usize::from(large);
            out.small_count += usize::from(
                !large
                    && [
                        1, 17, 18, 32, 42, 45, 68, 74, 78, 85, 105, 115, 117, 142, 150, 240, 350,
                        711, 901, 902,
                    ]
                    .contains(&id),
            );
            out.hp_stackers += usize::from(hp);
            out.armor_stackers += usize::from(armor >= 40.);
            out.mr_stackers += usize::from(mr >= 40.);
            out.heal_count += usize::from(heal);
            out.shield_count += usize::from(shield);
            if !c.is_object() && ap + ad == 0. {
                continue;
            }
            let base = if damage_profile(c) == "Mixed" || !c.is_object() {
                0.5
            } else if tags.contains("Magic") || magic(c) {
                0.9
            } else {
                0.1
            };
            // Two completed items carry about as much evidence as the base kit.
            let mix = (2. * base + ap) / (2. + ap + ad);
            out.hard_cc += usize::from(
                tags.contains("Crowd Control")
                    || matches!(
                        id,
                        12 | 25 | 32 | 53 | 57 | 89 | 99 | 111 | 113 | 127 | 143 | 412 | 526
                    ),
            );
            out.attackers += usize::from(
                mix < 0.55
                    && (role(c, "marksman")
                        || matches!(
                            id,
                            2 | 11
                                | 19
                                | 23
                                | 24
                                | 48
                                | 58
                                | 75
                                | 114
                                | 157
                                | 200
                                | 234
                                | 240
                                | 254
                                | 777
                                | 875
                        )
                        || ids(&e["owned"])
                            .iter()
                            .any(|i| matches!(i, 3006 | 3031 | 3124 | 3153 | 6672))),
            );
            let levels = e["level"]
                .as_f64()
                .unwrap_or(18.)
                .clamp(1., if p["mode"] == "aram" { 18. } else { 21. })
                - 1.;
            let natural = f(&c["baseMr"]) + f(&c["mrGrowth"]) * levels * (0.7025 + 0.0175 * levels);
            resistances.push(
                e["mr"]
                    .as_f64()
                    .unwrap_or(natural + mr + global(c, levels + 1., p["mode"] != "aram").mr),
            );
            let impact = ((1. + 0.18 * f(&e["kills"]) + 0.06 * f(&e["assists"]))
                / (1. + 0.08 * f(&e["deaths"])))
            .clamp(0.5, 4.);
            let weight = impact * (1. + f(&e["level"]) / 18.) * (1. + 0.22 * (ap + ad));
            magic_weight += weight * mix;
            total += weight;
        }
        // Use a typical target, so one tank does not dictate a burst mage's swap.
        if !resistances.is_empty() {
            resistances.sort_by(f64::total_cmp);
            out.target_mr = resistances[resistances.len() / 2];
        }
        if total > 0. {
            out.ap_pct = Some((100. * magic_weight / total).round() as u64)
        }
        out
    }
    pub fn known(&self) -> bool {
        self.ap_pct.is_some()
    }
    pub fn bulky(&self) -> bool {
        self.giant || self.tank_count >= 2 || self.hp_stackers > 0
    }
    pub fn fragile(&self) -> bool {
        self.known()
            && !self.giant
            && !self.resist
            && self.tank_count + self.hp_stackers + self.armor_stackers + self.mr_stackers == 0
    }
    pub fn healing(&self) -> bool {
        self.heal || self.heal_count >= 2
    }
    pub fn shields(&self) -> bool {
        self.shield || self.shield_count >= 2
    }
    pub fn high_mr(&self) -> bool {
        self.resist || self.mr_stackers > 0
    }
    pub fn penetrate(&self, ap: bool) -> bool {
        self.bulky()
            || self.resist
            || if ap {
                self.mr_stackers > 0
            } else {
                self.armor_stackers > 0
            }
    }
}
