use super::{key, styles::*};
use crate::data::*;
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
            | "phantomweapon"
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
        "jeweledgauntlet"
            | "criticalrhythm"
            | "itscritical"
            | "vulnerability"
            | "soulsiphon"
            | "tankitorleaveit"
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
    if n(&a["mech"]["tags"]) & 1024 != 0
        || n(&a["mech"]["build"]) & 2048 != 0
        || burn_haste(&k)
        || matches!(
            k.as_str(),
            "ultimaterevolution" | "adapt" | "jeweledgauntlet"
        )
    {
        styles.push(UltHaste);
    }
    styles
}
fn base_styles(a: &V) -> Vec<StyleId> {
    let k = key(a);
    let k = k.as_str();
    // Specific mechanics override broad KIWI masks (e.g. Goliath also has an AP amplifier).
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
    let build = n(&a["mech"]["build"]);
    let tags = n(&a["mech"]["tags"]);
    let dv = &a["mech"]["dv"];
    let has = |keys: &[&str]| keys.iter().any(|k| f(&dv[*k]) > 0.);
    let text = s(&a["text"]);
    let mut styles = Vec::with_capacity(4);
    if build & 512 != 0 || has(&["CritChance", "BaseCritChance"]) || text.contains("暴擊率") {
        styles.push(Crit);
    }
    if build & 64 != 0
        || has(&["AttackSpeed", "ASPerStack", "OnHitMod"])
        || text.contains("命中效果")
        || text.contains("攻速")
    {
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
        || text.contains("<scaleHealth>")
        || text.contains("<scaleArmor>")
    {
        styles.push(Tank);
    }
    if build & 8 != 0
        || tags & (2048 | 4096) != 0
        || has(&["HealPower", "HealShieldPower", "ShieldPower"])
        || text.contains("治療與護盾")
    {
        styles.push(Enchanter);
    }
    if build & 32 != 0
        || tags & 2 != 0
        || has(&["AP", "AbilityPower", "APToHasteConversion"])
        || text.contains("<scaleAP>")
        || text.contains("魔攻")
    {
        styles.extend([ApBurst, ApBurn]);
    } else if tags & 512 != 0 || text.contains("灼燒") {
        styles.push(ApBurn);
    }
    if tags & 4 != 0
        || has(&["AD", "AttackDamage"])
        || text.contains("<scaleAD>")
        || text.contains("物攻")
    {
        for id in [Crit, Lethality, Bruiser] {
            if !styles.contains(&id) {
                styles.push(id)
            }
        }
    } else if build & 16 != 0 {
        styles.push(Bruiser);
    }
    if styles.is_empty()
        && (build & 2048 != 0 || has(&["Haste", "AbilityHaste"]) || text.contains("技能加速"))
    {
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
}

pub(super) struct Resolution<'a> {
    pub champ: &'a V,
    pub styles: &'a [Playstyle],
    pub owned: Option<StyleId>,
    pub team: &'a [&'a V],
}

impl Resolution<'_> {
    fn viable(&self, id: StyleId) -> bool {
        self.styles.iter().any(|s| s.id == id)
    }
    fn preferred(&self, options: &[StyleId]) -> StyleId {
        self.styles
            .iter()
            .map(|s| s.id)
            .find(|id| options.contains(id))
            .unwrap_or(options[0])
    }
    fn hard(&self, k: &str) -> Option<StyleId> {
        let c = self.champ;
        match k {
            "adapt" => Some(
                self.styles
                    .iter()
                    .find(|s| {
                        s.curated && (s.id.ap() || s.id == UltHaste && s.core.contains(&3118))
                    })
                    .map_or_else(|| self.preferred(&[ApBurst, ApBurn]), |s| s.id),
            ),
            "escapade" => Some(self.preferred(&[Crit, Lethality, Bruiser])),
            _ if tank_anchor(k)
                && (self.viable(Tank)
                    || role(c, "tank")
                    || role(c, "fighter")
                    || (1..=250).contains(&n(&c["range"]))) =>
            {
                Some(Tank)
            }
            "jeweledgauntlet"
                if magic(c) || self.owned.is_some_and(StyleId::ap) || self.styles[0].id.ap() =>
            {
                Some(ApBurst)
            }
            "dualwield" | "phantomweapon" | "bouncingbees"
                if role(c, "marksman") || self.viable(Onhit) =>
            {
                Some(Onhit)
            }
            _ => None,
        }
    }
    pub fn resolve(&self, picks: &[&V], manual: Option<StyleId>) -> Active {
        let choose = |id, reason: &str, committed| Active {
            id,
            reason: reason.into(),
            committed,
            manual: manual.is_some(),
        };
        if let Some(id) = manual {
            return choose(
                id,
                "手動切換流派",
                self.owned == Some(id) || picks.iter().any(|a| self.hard(&key(a)) == Some(id)),
            );
        }
        for a in picks.iter().rev() {
            if let Some(id) = self.hard(&key(a)) {
                return choose(id, &format!("依已選海克斯鎖定：{}", s(&a["name"])), true);
            }
        }
        if let Some(id) = self.owned {
            return choose(id, "依已買裝備鎖定", true);
        }
        let mut votes = [0; ALL.len()];
        for a in picks {
            let affinities = aug_styles(a);
            for id in affinities.iter().copied() {
                votes[id as usize] += if affinities.len() == 1 { 2 } else { 1 };
            }
        }
        // A role-specific card can unlock a specialist build below the observed
        // cap. Ties still favor a more popular observed cluster.
        let mut consensus = None;
        let mut high = 0;
        let candidates = self
            .styles
            .iter()
            .map(|s| s.id)
            .chain(role(self.champ, "support").then_some(Enchanter))
            .chain(role(self.champ, "marksman").then_some(Onhit))
            .filter(|id| {
                !self
                    .styles
                    .iter()
                    .any(|s| s.id == *id && s.curated && s.share == 0.)
            });
        for id in candidates {
            let score = votes[id as usize];
            if score > high {
                consensus = Some(id);
                high = score;
            }
        }
        if let Some(id) = consensus {
            return choose(id, "已選海克斯契合", false);
        }
        if self.styles.len() >= 2 && !self.team.is_empty() {
            let frontline = self.team.iter().any(|c| {
                role(c, "tank")
                    || ["Vanguard", "Warden", "Juggernaut"]
                        .iter()
                        .any(|tag| s(&c["tags"]).contains(tag))
            });
            if !frontline && self.styles.iter().any(|s| s.id == Tank && s.share >= 0.12) {
                return choose(Tank, "隊伍缺前排", false);
            }
            if self.team.iter().filter(|c| !magic(c)).count() >= 4
                && let Some(ap) = self.styles.iter().find(|s| s.id.ap() && s.share >= 0.12)
            {
                return choose(ap.id, "補隊伍法傷", false);
            }
        }
        choose(self.styles[0].id, "版本主流", false)
    }
}
