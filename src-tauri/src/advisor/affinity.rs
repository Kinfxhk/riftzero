use super::{augments, key, styles::*};
use crate::data::*;
use crate::i18n::tr;
use StyleId::*;

pub(super) fn burn_haste(k: &str) -> bool {
    matches!(
        k,
        "infernalconduit"
            | "magicmissile"
            | "recursion"
            | "eureka"
            | "skilledsniper"
            | "purist_caster"
            | "backtobasics"
    )
}
pub(super) fn on_hit(k: &str) -> bool {
    matches!(
        k,
        "dualwield"
            | "etherealweapon"
            | "bouncingbees"
            | "bees"
            | "doubletap"
            | "tapdancer"
            | "weaponofdestiny"
    )
}
pub(super) fn spell_crit(k: &str) -> bool {
    matches!(
        k,
        "jeweledgauntlet" | "criticalrhythm" | "itscritical" | "soulsiphon" | "tankitorleaveit"
    )
}
pub(super) fn tank_anchor(k: &str) -> bool {
    matches!(
        k,
        "quest_steelyourheart" | "armorcrash" | "tankengine" | "goliath"
    )
}
pub(super) fn aug_styles(a: &V) -> Vec<StyleId> {
    let mut styles = base_styles(a);
    let k = key(a);
    if !styles.contains(&UltHaste)
        && k != "backtobasics"
        && (n(&a["mech"]["tags"]) & 1024 != 0
            || n(&a["mech"]["build"]) & 2048 != 0
            || burn_haste(&k)
            || matches!(
                k.as_str(),
                "ultimaterevolution" | "adapt" | "jeweledgauntlet"
            ))
    {
        styles.push(UltHaste);
    }
    styles
}
fn base_styles(a: &V) -> Vec<StyleId> {
    let k = key(a);
    let k = k.as_str();
    // Specific mechanics override broad KIWI masks (e.g. Goliath also has an AP amplifier).
    match k {
        "etherealweapon" => return vec![Onhit, ApBurn, ApBurst, Bruiser, Tank, Crit, Lethality],
        "vulnerability" => return vec![Crit, ApBurn, ApBurst, Tank, Bruiser],
        "dualwield" | "doubletap" | "typhoon" => return vec![Onhit, Crit],
        "ticklemonster" => return vec![Onhit],
        "purist_caster" | "nomananoproblem" => return vec![ApBurn, ApBurst, Enchanter],
        "circleofdeath" | "proteinshake" => return vec![Tank, Bruiser, Enchanter],
        "giftofthedrowned" => return vec![Lethality, Crit],
        "marksmage" => return vec![ApBurst, ApBurn, Onhit],
        "upgrade_ie" | "upgrade_collector" => return vec![Crit],
        "upgrade_zh" | "upgrade_stormsurge" | "quest_woogletswitchcap" => {
            return vec![ApBurst, ApBurn];
        }
        "upgrade_immolate" | "quest_voidimmolation" => return vec![Tank],
        "upgrade_ravenous" | "quest_ultrahydra" | "upgrade_sunderedsky" | "upgrade_deathdance" => {
            return vec![Bruiser];
        }
        _ => {}
    }
    if tank_anchor(k) {
        return vec![Tank];
    }
    if on_hit(k) {
        return vec![Onhit];
    }
    if burn_haste(k) {
        return vec![ApBurn, ApBurst];
    }
    if k == "jeweledgauntlet" {
        return vec![ApBurst, ApBurn, Crit];
    }
    if spell_crit(k) {
        return vec![Crit];
    }
    match k {
        "adapt" | "phenomenalevil" | "archmage" => return vec![ApBurst, ApBurn],
        "escapade" => return vec![Crit, Lethality, Bruiser],
        "windspeakersblessing" | "salvation" | "firstaidkit" | "criticalhealing" => {
            return vec![Enchanter];
        }
        _ => {}
    }
    if let Some(class) = augments::classify(n(&a["id"])) {
        return class.styles().to_vec();
    }
    let build = n(&a["mech"]["build"]);
    let tags = n(&a["mech"]["tags"]);
    let dv = &a["mech"]["dv"];
    let has = |keys: &[&str]| keys.iter().any(|k| f(&dv[*k]) > 0.);
    let mut styles = Vec::with_capacity(4);
    if build & 512 != 0 || has(&["CritChance", "CrtiChance", "BaseCritChance"]) {
        styles.push(Crit);
    }
    if build & 64 != 0 || has(&["AttackSpeed", "ASPerStack", "OnHitMod"]) {
        styles.push(Onhit);
        if !styles.contains(&Crit) {
            styles.push(Crit);
        }
    }
    if build & 256 != 0
        || has(&[
            "Health",
            "MaxHealth",
            "HealthAmp",
            "Armor",
            "ArmorPercent",
            "MagicResist",
        ])
    {
        styles.push(Tank);
    }
    if build & 8 != 0
        || tags & (2048 | 4096) != 0
        || has(&["HealPower", "HealShieldPower", "ShieldPower"])
    {
        styles.push(Enchanter);
    }
    if build & 32 != 0 || tags & 2 != 0 || has(&["AP", "AbilityPower", "APToHasteConversion"]) {
        styles.extend([ApBurst, ApBurn]);
    } else if tags & 512 != 0 {
        styles.push(ApBurn);
    }
    if tags & 4 != 0 || has(&["AD", "AttackDamage"]) {
        for id in [Crit, Lethality, Bruiser] {
            if !styles.contains(&id) {
                styles.push(id)
            }
        }
    } else if build & 16 != 0 {
        styles.push(Bruiser);
    }
    if styles.is_empty() && (build & 2048 != 0 || has(&["Haste", "AbilityHaste"])) {
        styles.extend([ApBurn, ApBurst, Lethality, Enchanter]);
    }
    styles
}

#[derive(Clone)]
pub(super) struct Active {
    pub id: StyleId,
    pub reason: String,
    pub manual: bool,
    pub committed: bool,
    pub conversion: bool,
    pub pinned: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Preferences {
    pub pin: Option<StyleId>,
    pub explore: bool,
    pub strict: bool,
}
pub(super) struct Resolution<'a> {
    pub champ: &'a V,
    pub styles: &'a [Playstyle],
    pub owned: Option<StyleId>,
    pub team: &'a [&'a V],
    pub prefs: Preferences,
}
impl Resolution<'_> {
    fn allowed(&self, id: StyleId) -> bool {
        self.styles
            .iter()
            .any(|s| s.id == id && s.health.sync_allowed)
    }
    fn eligible(&self, st: &Playstyle) -> bool {
        st.health.auto_eligible && (!self.prefs.strict || st.mainstream)
            || self.prefs.explore && st.health.sync_allowed && st.share >= 0.08
    }
    fn best(&self, filter: impl Fn(&Playstyle) -> bool) -> Option<StyleId> {
        self.styles
            .iter()
            .filter(|s| filter(s))
            .max_by(|a, b| {
                a.recommendation_score
                    .unwrap_or_default()
                    .total_cmp(&b.recommendation_score.unwrap_or_default())
                    .then(a.share.total_cmp(&b.share))
            })
            .map(|s| s.id)
    }
    fn hard(&self, k: &str) -> Option<StyleId> {
        let compatible = |s: &Playstyle| match k {
            "adapt" => s.id.ap() || s.id == UltHaste && s.core.contains(&3118),
            "escapade" => s.id.physical(),
            _ if tank_anchor(k) => s.id == Tank,
            "jeweledgauntlet" => s.id.ap() && (magic(self.champ) || s.mainstream),
            "dualwield" | "bouncingbees" | "ticklemonster" => s.id == Onhit,
            "bigshot" => s.id == Crit,
            _ => false,
        };
        if k == "adapt"
            && self.prefs.explore
            && let Some(id) = self.best(|s| s.curated && self.eligible(s) && compatible(s))
        {
            return Some(id);
        }
        self.best(|s| self.eligible(s) && compatible(s))
    }
    pub fn resolve(&self, picks: &[&V], manual: Option<StyleId>) -> Active {
        let choose = |id, reason: &str, committed| Active {
            id,
            reason: reason.into(),
            committed,
            manual: false,
            pinned: false,
            conversion: false,
        };
        // A forced invalid choice remains visible with syncAllowed=false. Never
        // substitute an unrelated shop page for an explicit request.
        if let Some(id) = manual.filter(|id| self.styles.iter().any(|s| s.id == *id)) {
            let reason = if self.allowed(id) {
                tr("手動切換流派")
            } else {
                tr("裝備已失效，無法同步")
            };
            return Active {
                manual: true,
                ..choose(
                    id,
                    reason,
                    self.owned == Some(id) || picks.iter().any(|a| self.hard(&key(a)) == Some(id)),
                )
            };
        }
        if let Some(id) = self.prefs.pin.filter(|id| self.allowed(*id)) {
            return Active {
                pinned: true,
                ..choose(id, tr("你的自訂預設"), true)
            };
        }
        if let Some(id) = self.owned.filter(|id| {
            self.styles
                .iter()
                .any(|s| s.id == *id && s.health.sync_allowed)
        }) {
            return choose(id, tr("依已買裝備延續"), true);
        }
        for a in picks.iter().rev() {
            let k = key(a);
            if let Some(id) = self.hard(&k) {
                return choose(
                    id,
                    &crate::i18n::render(
                        "依已選海克斯鎖定：{0}",
                        &[format_args!("{}", s(&a["name"]))],
                    ),
                    true,
                );
            }
            if matches!(k.as_str(), "adapt" | "escapade") {
                return Active {
                    conversion: true,
                    ..choose(
                        if k == "adapt" { ApBurst } else { Crit },
                        tr("轉換裝備 · 對應流派偏弱或樣本不足"),
                        true,
                    )
                };
            }
        }
        let mut votes = [0; ALL.len()];
        for a in picks {
            let affinities = aug_styles(a);
            for id in &affinities {
                votes[*id as usize] += if affinities.len() == 1 { 2 } else { 1 }
            }
        }
        let high = self
            .styles
            .iter()
            .filter(|s| self.eligible(s))
            .map(|s| votes[s.id as usize])
            .max()
            .unwrap_or_default();
        if high > 0
            && let Some(id) = self.best(|s| self.eligible(s) && votes[s.id as usize] == high)
        {
            return choose(id, tr("已選海克斯契合"), false);
        }
        if self.styles.len() >= 2 && !self.team.is_empty() {
            let frontline = self.team.iter().any(|c| {
                role(c, "tank")
                    || ["Vanguard", "Warden", "Juggernaut"]
                        .iter()
                        .any(|tag| s(&c["tags"]).contains(tag))
            });
            if !frontline
                && self
                    .styles
                    .iter()
                    .any(|s| s.id == Tank && self.eligible(s) && s.share >= 0.12)
            {
                return choose(Tank, tr("隊伍缺前排"), false);
            }
            if self.team.iter().filter(|c| !magic(c)).count() >= 4
                && let Some(ap) = self.best(|s| s.id.ap() && self.eligible(s) && s.share >= 0.12)
            {
                return choose(ap, tr("補隊伍法傷"), false);
            }
        }
        // Hybrid kits split the same observed build across several item classes.
        // Prefer its defining opener when that class is viable this patch.
        let anchor = match n(&self.champ["id"]) {
            81 | 122 | 266 => Some(Bruiser),
            50 | 82 => Some(ApBurst),
            157 | 777 => Some(Crit),
            _ => None,
        };
        let main = self
            .styles
            .iter()
            .filter(|s| s.health.sync_allowed)
            .max_by(|a, b| {
                a.share
                    .total_cmp(&b.share)
                    .then(a.mainstream.cmp(&b.mainstream))
            })
            .unwrap_or(&self.styles[0]);
        let weak = main.health.status == super::health::HealthStatus::Weak;
        let supported = |s: &Playstyle| {
            if self.prefs.strict || s.id == main.id || !s.health.auto_eligible {
                return false;
            }
            let comparable = s.health.evidence == main.health.evidence;
            let gain = s
                .recommendation_score
                .zip(main.recommendation_score)
                .map_or(0., |(a, b)| a - b);
            let minimum = if self.prefs.explore {
                0.12
            } else if weak
                && s.health.queue == 2400
                && s.health.effective_games >= 5000
                && gain > 2.
            {
                0.15
            } else if weak {
                0.25
            } else {
                0.33
            };
            s.share >= minimum
                && s.share
                    >= main.share
                        * if self.prefs.explore {
                            0.15
                        } else if weak {
                            0.25
                        } else {
                            0.5
                        }
                && s.health.effective_games >= 1000
                && s.health.role_share.is_none_or(|v| v >= 0.25)
                && comparable
                && gain
                    > if self.prefs.explore {
                        0.75
                    } else if weak {
                        1.
                    } else {
                        3.
                    }
        };
        let alt = self.best(supported);
        if !self.prefs.strict
            && let Some(id) = self.best(|st| {
                Some(st.id) == anchor
                    && st.id != main.id
                    && st.health.auto_eligible
                    && st.share >= 0.08
                    && st.health.effective_games >= 1000
            })
        {
            return choose(id, tr("英雄核心裝備"), false);
        }
        if let Some(id) = alt {
            return choose(id, tr("較高估算替代流派"), false);
        }
        choose(
            main.id,
            if main.share > 0. {
                tr("版本主流")
            } else {
                tr("英雄核心裝備")
            },
            false,
        )
    }
}
