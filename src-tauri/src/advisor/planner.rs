//! Plan in completed-item slots. Purchases, card simulations and the LCU all use this order.
use super::*;
use crate::i18n::tr;

#[derive(PartialEq, Eq)]
enum SlotRole {
    OpenerMana,
    OpenerCombat,
    AmplifierMid,
    CritCapstone,
    ApCapstone,
    PercentPen,
    SituationalDefense,
    Flexible,
}
use SlotRole::*;
const ON_HIT: &[u64] = &[3153, 3091, 3124, 3115];
fn damage_over_haste(c: &Context) -> bool {
    c.aug_haste >= 60.
        && !c.has_any(&[3060])
        && matches!(c.active.id, ApBurst | ApBurn | Crit | Lethality)
}
const ADC: &[u64] = &[3032, 6676, 3153, 6672, 3087, 3508];
const FIGHTER: &[u64] = &[3078, 6692, 6610, 6631, 3074, 3748, 3071, 4633, 3084];
fn timing(id: u64) -> SlotRole {
    match id {
        6655 | 2503 | 3118 | 3003 | 6657 => OpenerMana,
        3031 => CritCapstone,
        3089 => ApCapstone,
        3036 | 3033 | 3135 | 3137 | 6694 => PercentPen,
        3157 | 3102 | 3156 | 3814 | 6673 => SituationalDefense,
        4645 | 4646 | 6653 | 3116 | 3085 | 6675 | 6333 | 3075 | 3110 | 3065 | 2502 => AmplifierMid,
        _ if ADC.contains(&id) || FIGHTER.contains(&id) => OpenerCombat,
        _ => Flexible,
    }
}
fn chapter(id: u64) -> bool {
    matches!(id, 6655 | 2503 | 3118)
}
pub(super) fn item_crit(db: &V, id: u64) -> f64 {
    // Yun Tal's stacked crit is missing from Data Dragon's flat stats.
    db["item"][id.to_string()]["crit"]
        .as_f64()
        .filter(|v| *v > 0.)
        .unwrap_or(if matches!(id, 3032 | 123430) {
            0.25
        } else {
            0.
        })
}
pub(super) fn attack_speed(row: &V) -> bool {
    f(&row["as"]) > 0. || list(&row["tags"]).iter().any(|x| x == "AttackSpeed")
}

// Lower priorities win ties. A delayed target stays queued when another rule occupies its slot.
#[derive(Default)]
struct Queue {
    targets: Vec<(usize, u8, u64)>,
    notes: Vec<String>,
    recommendations: Vec<V>,
}
impl Queue {
    fn schedule(&mut self, start: usize, priority: u8, items: &[u64]) {
        for (i, id) in items.iter().enumerate() {
            self.targets.push((start + i, priority, *id));
        }
    }
    fn counter(&mut self, kind: &str, label: &str, items: &[u64], reason: &str) {
        self.notes.push(reason.to_string());
        self.recommendations
            .push(json!({"kind":kind,"label":label,"items":items,"reason":reason}));
    }
    fn upgrades(&mut self, c: &Context, style: StyleId, base: &[u64], completed: usize) {
        let mana = uses_mana(c.champ);
        let owned = |id| c.owned.contains(&id);
        for a in &c.picks {
            if items::quest_done(n(&a["id"]), &c.owned) {
                continue;
            }
            let (slot, items, note) = match key(a).as_str() {
                "upgrade_ie" if !owned(3031) => {
                    if c.used >= 0.5
                        || completed > 0 && c.owned.iter().any(|id| item_crit(c.db, *id) > 0.)
                    {
                        (1, vec![3031], tr("升級無盡 · 立即補無盡之刃"))
                    } else {
                        let opener = if c.picks.iter().any(|p| key(p) == "upgrade_collector") {
                            6676
                        } else {
                            base.iter()
                                .copied()
                                .find(|i| {
                                    matches!(i, 3032 | 6676 | 3508)
                                        && !owned(*i)
                                        && (!c.as_capped || *i != 3032)
                                })
                                .unwrap_or(6676)
                        };
                        (
                            1,
                            vec![opener, 3031],
                            tr("升級無盡 · 首件暴擊後第2件鎖定無盡"),
                        )
                    }
                }
                "upgrade_collector" => (1, vec![6676], tr("升級蒐集者 · 優先累積金幣")),
                "quest_steelyourheart" if !c.has_any(&[3063, 1325]) => (
                    1,
                    vec![3084],
                    if completed >= 3 || c.picks.len() >= 4 {
                        tr("心鋼任務 · 後期疊層時間短")
                    } else {
                        tr("心鋼任務 · 提早累積生命")
                    },
                ),
                // Deathcap never opens. Manaless users can immediately buy the other quest piece.
                "quest_woogletswitchcap" if !mana => {
                    (1, vec![3157, 3089], tr("烏莉特的法帽 · 沙漏後補死帽"))
                }
                "quest_woogletswitchcap" => (2, vec![3089, 3157], tr("烏莉特的法帽 · 死帽與沙漏")),
                "upgrade_zh" => (2, vec![3157], tr("升級中婭 · 第2件沙漏")),
                "upgrade_immolate" if !owned(3068) && !owned(6664) => (
                    1,
                    vec![if c.enemy.ap_pct >= Some(60) {
                        6664
                    } else {
                        3068
                    }],
                    tr("升級獻祭 · 提早累積金幣"),
                ),
                "quest_voidimmolation" => {
                    (1, vec![3068, 6664], tr("伊卡西亞殞落 · 日炎與虛偽光彩"))
                }
                "upgrade_swordofblossom"
                    if items::completed(124011)
                        && c.db["item"]["124011"]["ha"] != false
                        && c.db["item"]["124011"]["purchasable"] != false
                        && health::legal(c.db, 124011, c.mayhem) =>
                {
                    (1, vec![124011], tr("升級破曉綻放之劍"))
                }
                "upgrade_sheen" => (
                    1,
                    vec![match style {
                        Tank => 6662,
                        ApBurn | ApBurst | Enchanter => 3100,
                        _ => 3078,
                    }],
                    tr("升級閃耀劍 · 依流派配搭"),
                ),
                "upgrade_ravenous" => (1, vec![3074], tr("升級狂怒九頭蛇")),
                "quest_ultrahydra" => (
                    1,
                    vec![3074, 6698, 3748],
                    tr("究極九頭蛇 · 狂怒、瀆神與泰坦"),
                ),
                "upgrade_sunderedsky" => (1, vec![6610], tr("升級突破天際")),
                "upgrade_deathdance" => (2, vec![6333], tr("升級死亡之舞 · 第2件死舞")),
                "upgrade_stormsurge" => (if mana { 2 } else { 1 }, vec![4646], tr("升級雷霆風暴")),
                _ => continue,
            };
            let unowned = items.into_iter().filter(|i| !owned(*i)).collect::<Vec<_>>();
            if !unowned.is_empty() {
                self.notes.push(note.into());
                self.schedule(slot, 0, &unowned);
            }
        }
    }
    fn counters(&mut self, c: &Context, style: StyleId, boots: &mut Vec<u64>) {
        let e = &c.enemy;
        let ap = style.ap();
        let grievous = match style {
            Crit | Onhit if c.owned.contains(&3036) => 6609,
            Crit | Onhit => 3033,
            Tank => 3075,
            ApBurst | ApBurn | Enchanter => 3165,
            _ => 6609,
        };
        if e.penetrate(ap) {
            let id = match style {
                Crit if e.healing() => grievous,
                Crit => 3036,
                Onhit => 3153,
                Bruiser => 3071,
                ApBurn | ApBurst if e.high_mr() => 3135,
                ApBurn | ApBurst => 6653,
                Lethality => 6694,
                _ => 0,
            };
            if id > 0 {
                self.schedule(3, 1, &[id]);
                self.counter(
                    "tank",
                    tr("切坦"),
                    &[id],
                    if c.has_any(&[1084, 1028]) && id == 3135 && e.high_mr() {
                        tr("敵方魔防高，即使已有穿透海克斯，仍建議第 3 件出虛空之杖")
                    } else {
                        tr("針對敵方多坦、疊血或雙防 · 第3件提前切坦")
                    },
                );
            }
        }
        if e.healing() {
            self.schedule(3, 1, &[grievous]);
            self.counter(
                "heal",
                tr("重傷"),
                &[grievous],
                if style == Crit && grievous == 3033 {
                    tr("敵方高回復 · 以致死宣告取代多明尼克")
                } else {
                    tr("敵方高回復 · 提早補重傷")
                },
            );
        }
        if e.shields() && style.physical() {
            self.schedule(3, 1, &[6695]);
            self.counter(
                "shield",
                tr("厚盾"),
                &[6695],
                tr("敵方厚盾 · 推薦巨蛇鋒牙破盾"),
            );
        }
        if matches!(style, Tank | Bruiser)
            && let Some(pct) = e.ap_pct.filter(|p| *p >= 70 || *p <= 30)
        {
            let (boot, def, reason) = if pct >= 70 {
                (
                    3111,
                    if style == Tank { 2504 } else { 3156 },
                    crate::i18n::render(
                        "敵方高魔傷 ({0}%) · 優先水星靴與魔防",
                        &[format_args!("{}", pct)],
                    ),
                )
            } else {
                (
                    3047,
                    if style == Tank { 3143 } else { 6333 },
                    crate::i18n::render(
                        "敵方高物傷 ({0}%) · 優先鋼蓋與物防",
                        &[format_args!("{}", 100 - pct)],
                    ),
                )
            };
            boots.retain(|i| *i != boot);
            boots.insert(0, boot);
            self.schedule(3, 1, &[def]);
            self.counter("defense", tr("抗性"), &[boot, def], &reason);
        }
        if e.fragile() && !matches!(style, Tank | Enchanter) && !e.healing() {
            self.counter(
                "burst",
                tr("延後穿透"),
                &[],
                tr("敵方無坦／無疊血 · 延後百分比穿透，優先爆發"),
            );
        }
    }
    fn conversions(&mut self, c: &Context, style: StyleId, boots: &mut Vec<u64>) {
        let cid = n(&c.champ["id"]);
        let picked = |id| c.has_any(&[id]);
        let caster = style.ap() || style == Enchanter;
        let hybrid = style == Onhit
            && (magic(c.champ) || matches!(cid, 10 | 17 | 29 | 55 | 110 | 145 | 268 | 887));
        let mut prefer = |boot| {
            boots.retain(|i| *i != boot);
            boots.insert(0, boot);
        };
        if picked(3060) {
            prefer(3158);
            if caster {
                // Keep one Chapter in the opening core. A second high-haste
                // Chapter is worthwhile later only for the damage conversion.
                let opener = if c.active.id == UltHaste && !picked(1004) {
                    3118
                } else {
                    2503
                };
                self.schedule(1, 2, &[opener, 4628]);
                if !uses_mana(c.champ) {
                    self.schedule(1, 2, &[4628]);
                }
                self.schedule(4, 2, &[if opener == 3118 { 2503 } else { 3118 }]);
                self.schedule(3, 2, &[3100]);
            } else {
                self.schedule(1, 2, &[3161, 3071, 6696]);
            }
            self.notes
                .insert(0, tr("一片歌手 · 每10加速+7.5%傷，極致堆技能加速").into());
        } else if damage_over_haste(c) {
            prefer(if style.ap() {
                3020
            } else if c.as_capped {
                3008
            } else {
                3006
            });
            if style.ap() {
                self.schedule(2, 2, &[4645, 3089]);
            } else {
                if style == Lethality {
                    self.schedule(1, 3, &[6676]);
                }
                self.schedule(2, 2, &[3031]);
            }
            self.notes
                .insert(0, tr("海克斯已提供高技能加速 · 裝備改堆直傷與穿透").into());
        }
        if picked(3058) {
            self.schedule(1, 1, ON_HIT);
            self.notes
                .push(tr("搔癢怪獸 · 每點額外物攻轉 1.75% 攻速，改堆命中效果").into());
        }
        if picked(3018) && style.physical() {
            if !picked(3060) {
                prefer(3006);
            }
            self.schedule(1, 2, &[3032, 3031, 6676, 3094]);
            self.schedule(1, 3, &[6676]);
            self.notes
                .push(tr("狂暴一擊 · 75% 攻速轉暴傷，每 1% 攻速換 0.67% 暴傷").into());
        }
        if picked(1079) && matches!(style, Crit | Onhit | Bruiser) {
            self.schedule(
                1,
                3,
                if style == Crit {
                    &[3032, 3153, 3124]
                } else {
                    &[3153, 3124, 3032]
                },
            );
            self.notes.push(tr("戰爭交響曲 · 攻速上限提高至 10").into());
        }
        if picked(2018) && (caster || hybrid) {
            self.schedule(2, 2, &[3115]);
            self.notes.push(tr("純粹法師 · 攻速全轉技能加速").into());
        }
        if (picked(3016) || picked(1058)) && style.physical() {
            if style == Crit && matches!(cid, 157 | 777) && picked(1058) {
                self.schedule(1, 2, &[3153, 123430, 3031, 3124]);
            } else {
                self.schedule(1, 2, &[3124, 3153, 3091]);
                if picked(1058) {
                    self.schedule(2, 2, &[3115]);
                }
            }
            if picked(3016) && picked(1134) {
                self.notes
                    .push(tr("拔劍近戰化 · 三度傷害由 3% 翻倍至 6% 最大生命真傷").into());
            }
        }
        if c.has_any(&[1225, 1087, 2010])
            && (matches!(style, Onhit | Crit) || matches!(cid, 19 | 240 | 233 | 200 | 23 | 2))
        {
            self.schedule(1, 2, &[3153, 3124, 6672]);
        }
        if picked(1081) {
            self.notes
                .push(tr("輕舞飛揚 · 普攻疊跑速，跑速再轉攻速").into());
        }
        if picked(1029) {
            let items = if style == Tank {
                [3084, 3748]
            } else if caster || hybrid {
                [3115, 3100]
            } else {
                [3153, 3078]
            };
            self.schedule(1, 2, &items);
            self.notes
                .push(tr("幻影武器 · 技能觸發命中效果，每個目標冷卻 1 秒").into());
        }
        if picked(1129) && (caster || hybrid) {
            self.schedule(1, 2, &[3115, 3100, 3089]);
        }
        if picked(1054) && !matches!(style, Tank | Enchanter) {
            self.schedule(1, 2, &[3115, 3124, 3146, 3089]);
        }
        if picked(3059) {
            self.schedule(
                1,
                2,
                &[3003, if style == ApBurn { 2503 } else { 6655 }, 6657, 3089],
            );
            self.notes
                .push(tr("沒有魔力也沒問題 · 每 10 道具魔力轉 1 AP，再提高 15% 總魔攻").into());
        }
        if picked(3063) && (style == Lethality || role(c.champ, "assassin")) {
            self.notes
                .push(tr("額外生命轉物理致命 · 可搭夜色緣界").into());
        }
        if picked(3051) && uses_mana(c.champ) {
            let tear = match style {
                Tank | Bruiser => 3119,
                Crit | Onhit | Lethality => 3004,
                _ => 3003,
            };
            self.schedule(
                1,
                2,
                &[
                    tear,
                    if matches!(style, Crit | Onhit | Lethality) {
                        3508
                    } else {
                        3110
                    },
                ],
            );
        }
        if picked(1015) {
            match style {
                Tank | Bruiser => self.schedule(1, 2, &[3083, 3065, 2502]),
                Enchanter => self.schedule(1, 2, &[6617, 6621]),
                _ => {}
            }
        }
        if picked(1324) {
            self.schedule(1, 2, &[6665, 3110, 3065, 3190]);
        }
        if picked(1092) {
            match style {
                ApBurn | ApBurst => self.schedule(1, 2, &[2503, 4645, 6653]),
                Tank | Bruiser => self.schedule(1, 2, &[3068, 6664]),
                _ => {}
            }
        }
        if picked(2127) {
            self.notes
                .push(tr("大師鑄造 · +45% 道具與海克斯傷害").into());
        }
        if picked(3123) {
            if style.ap() {
                self.schedule(2, 2, &[4645, 3089]);
                self.schedule(4, 3, &[3031]);
            }
            if style == Crit {
                self.schedule(2, 2, &[3031]);
            }
            self.notes
                .push(tr("寶石手鍊 · 大絕可暴擊，黯影之炎與無盡放大爆發").into());
        }
        if picked(1332) {
            self.schedule(1, 2, &[4633, 3003, 3065]);
        }
        if c.has_any(&[1084, 1028]) && !c.enemy.penetrate(style.ap()) && !c.enemy.fragile() {
            self.notes
                .push(tr("海克斯已含百分比穿透／削防 · 可延後穿透裝").into());
        }
    }
    fn synergies(&mut self, c: &Context, style: StyleId, base: &[u64]) {
        let keys = c.picks.iter().map(|a| key(a)).collect::<Vec<_>>();
        let has = |v: &str| keys.iter().any(|k| k == v);
        let mana = uses_mana(c.champ);
        if has("drawyoursword") {
            let melee: &[u64] = match n(&c.champ["id"]) {
                6 | 81 | 104 => &[6333, 6610, 3748, 3053],
                360 | 42 => &[6333, 6692, 3053],
                110 | 29 | 145 | 67 => &[3153, 6333, 6672],
                51 | 523 | 119 | 18 | 236 => &[6333, 6673, 3031, 3072],
                _ if style == Onhit => &[3153, 6333, 6672],
                _ if style == Crit => &[6333, 6673, 3031, 3072],
                _ if style.physical() => &[6333, 6692, 3053],
                _ => &[],
            };
            self.schedule(2, 2, melee);
            self.notes.insert(
                0,
                tr("拔劍吧 · 死舞延緩 30% 傷害，殞落近戰 9%／遠程 6%，移除颶風箭").into(),
            );
        }
        if mana && (has("overflow") || has("mindtomatter")) {
            self.schedule(
                1,
                2,
                match style {
                    Tank | Bruiser => &[3119, 3110],
                    Crit | Onhit | Lethality => &[3004, 3508],
                    ApBurn => &[2503, 3003],
                    _ => &[3003, 6657],
                },
            );
            self.notes.push(tr("最大魔力連動 · 提早補魔力裝").into());
        }
        // The current KIWI catalogue calls 1048 Jeweled Gauntlet and 1095
        // Windspeaker. Keep the legacy AP order without granting 1095 crit.
        if style.ap() && (has("jeweledgauntlet") || mana && c.picks.iter().any(|a| a["id"] == 1095))
        {
            if has("jeweledgauntlet") && has("adapt") {
                // Math-verified (Patch 16.24): ADAPt converts IE's 75 AD into +143.75 AP,
                // adds +31.5% spell crit and raises spell crit 145% -> 175% (beating Deathcap at 200-650 AP).
                self.schedule(2, 2, &[3031, 3089]);
                self.notes
                    .push(tr("物攻→魔攻＋寶石手套 · 無盡直轉 144 AP 且技暴 175%").into());
            } else {
                self.schedule(2, 2, &[4645, 3089]);
                if has("jeweledgauntlet") {
                    // Late slot 4-5 capstone once prior AP > ~550 (IE's +25% crit & 175% mult turn positive).
                    self.schedule(4, 3, &[3031]);
                    self.notes
                        .push(tr("寶石手套 · 先黯影與死帽，第4–5件補無盡技暴 175%").into());
                } else {
                    self.notes.push(tr("魔力裝後補黯影與死帽").into());
                }
            }
        }
        if has("apexinventor") {
            let (start, items): (_, &[_]) = match style {
                Tank => (1, &[3084, 2502, 3119]),
                Bruiser => (1, &[6692, 6610, 3053]),
                Enchanter => (1, &[3107, 3222]),
                Crit | Onhit => (3, &[6673]),
                Lethality => (1, &[3142, 3814]),
                _ if mana => (1, &[6655, 3157]),
                _ => (2, &[3157]),
            };
            self.schedule(start, 2, items);
            self.notes.push(tr("頂尖發明家 · 裝備冷卻").into());
        }
        if style.ap() && has("adapt") {
            if mana && c.active.conversion && !role(c.champ, "mage") {
                self.schedule(1, 2, &[3004, 3161, 3089])
            } else if !has("jeweledgauntlet") {
                self.schedule(3, 2, &[3089, 3161])
            }
            self.notes.push(tr("靈活轉換（物攻→魔攻 · AD轉AP）").into());
        }
        if style.physical() && has("escapade") {
            if style == Onhit
                || role(c.champ, "marksman")
                    && base.iter().any(|i| matches!(i, 3153 | 3124 | 3085 | 6672))
            {
                self.schedule(1, 2, &[3115]);
            }
            self.schedule(3, 2, &[3157]);
            self.notes
                .push(tr("轉換惡作劇（魔攻→物攻 · AP清零轉AD）").into());
        }
        if style == Crit && c.used >= 0.5 && base.contains(&3031) {
            self.schedule(1, 2, &[3031]);
        }
        if style == Tank && keys.iter().any(|k| tank_anchor(k)) {
            self.schedule(1, 3, &[3084, 2502, 3075]);
        }
        if style == Onhit && keys.iter().any(|k| on_hit(k)) {
            self.schedule(1, 3, &[3153, 3124, 3091]);
        }
        if style == ApBurn && !has("onehitwonder") && keys.iter().any(|k| burn_haste(k)) {
            if mana {
                self.schedule(1, 3, &[2503])
            }
            self.schedule(2, 2, &[6653]);
        }
        if has("backtobasics") {
            if mana && base.contains(&3118) && !has("onehitwonder") {
                self.schedule(1, 2, &[6655])
            }
            self.notes.push(tr("基本功夫 · 移除大招裝備").into());
        }
    }
}

fn compatible(style: StyleId, op: &[u64], db: &V) -> bool {
    let Some(first) = op.first() else {
        return false;
    };
    let opening = item_style(*first, &db["item"][first.to_string()]);
    opening == Some(style)
        || opening.is_some_and(|s| {
            s.ap() && style.ap() || matches!(s, Crit | Onhit) && matches!(style, Crit | Onhit)
        })
        || style == Tank
            && op
                .iter()
                .filter(|i| item_style(**i, &db["item"][i.to_string()]) == Some(Tank))
                .count()
                >= 2
}

// The chosen route and scheduled purchases always take precedence. Revisit
// them after each fallback, e.g. when an opener unlocks a delayed capstone.
fn finishers(c: &Context, style: StyleId, queue: &V) -> Vec<u64> {
    if c.has_any(&[3058]) {
        return vec![
            3153, 3091, 3124, 3115, 6672, 3302, 6665, 6333, 3072, 3139, 3814, 3065, 3143,
        ];
    }
    let mut exact = Vec::new();
    let mut shared = Vec::new();
    for id in buy_ids(&queue["late"]).into_iter().chain(
        list(&c.det["items"])
            .iter()
            .filter(|_| c.mayhem)
            .map(|i| buy_id(n(&i["id"]))),
    ) {
        let Some(class) = champion_item_style(
            id,
            &c.db["item"][id.to_string()],
            pure_marksman(c.champ),
            n(&c.champ["id"]),
            c.mayhem,
        ) else {
            continue;
        };
        if class == style {
            exact.push(id);
        } else if style.ap() && class.ap()
            || matches!(style, Crit | Onhit) && matches!(class, Crit | Onhit)
            || matches!(style, Bruiser | Lethality) && matches!(id, 6333 | 3814 | 3156 | 3161)
        {
            shared.push(id);
        }
    }
    exact.extend(shared);
    // Multipliers and sustain, then composition-specific defenses.
    let multiplier: &[u64] = match style {
        Crit => &[3036, 3072, 3153],
        Onhit => &[3153, 3124, 3302, 3072],
        ApBurst | ApBurn => &[3135, 3089, 4633],
        Lethality | UltHaste => &[6694, 3814],
        Bruiser => &[3071, 6610],
        Tank => &[6665, 2502],
        Enchanter => &[6617, 6621],
    };
    exact.extend(multiplier);
    if let Some(ap) = c.enemy.ap_pct {
        exact.push(match style {
            Tank => {
                if ap >= 50 {
                    4401
                } else {
                    3143
                }
            }
            Enchanter => {
                if ap >= 50 {
                    3222
                } else {
                    3190
                }
            }
            ApBurn | ApBurst => {
                if ap >= 50 {
                    3102
                } else {
                    3157
                }
            }
            _ => {
                if ap >= 50 {
                    3156
                } else {
                    6333
                }
            }
        });
    }
    // Patch-pinned candidates still have to pass live shop, cap, timing,
    // conversion, queue, recipe and exclusivity checks at purchase time.
    let catalog: &[u64] = match style {
        Crit => &[
            6676, 3032, 3031, 3139, 6333, 3156, 3091, 3814, 6665, 6692, 3143,
        ],
        Onhit => &[6672, 3091, 3115, 3139, 6333, 3156, 3814, 6665, 6692, 3143],
        Lethality | UltHaste => &[3142, 6692, 6696, 6676, 3161, 6333, 3156, 3072, 3139],
        Bruiser => &[3078, 3161, 6333, 3156, 3053, 3072, 3814, 6665, 3065, 3143],
        ApBurst => &[6655, 4645, 4646, 3157, 3102, 4629, 3100, 4628, 3152, 3165],
        ApBurn => &[2503, 6653, 3116, 4629, 3157, 3102, 4645, 4628, 3165],
        Tank => &[3068, 6664, 3143, 4401, 3065, 3075, 3742, 3190, 2504],
        Enchanter => &[3107, 3504, 6616, 3222, 2065, 3190, 4005, 6620, 3109],
    };
    exact.extend(catalog);
    exact
}

pub(super) fn build_plan(c: &Context) -> V {
    let b = &c.det[if c.mayhem { "mayhem" } else { "aram" }];
    let route = c
        .styles
        .iter()
        .find(|s| !c.active.conversion && s.id == c.active.id);
    let standard =
        !c.mayhem && route.is_some_and(|r| r.mainstream) && !c.active.manual && !c.active.pinned;
    let recipe = route.filter(|_| !standard).and_then(|s| s.definition);
    let style = match c.active.id {
        UltHaste if route.is_some_and(|s| s.core.contains(&3118)) => ApBurst,
        UltHaste => Lethality,
        id => id,
    };
    let observed_items = if c.mayhem { list(&c.det["items"]) } else { &[] };
    let op = buy_ids(&c.det["aram"]["core"])
        .into_iter()
        .filter(|i| items::completed(*i))
        .collect::<Vec<_>>();
    let mut base = vec![];
    if standard || recipe.is_none() && compatible(style, &op, c.db) {
        base.extend(&op);
    }
    if let Some(r) = route {
        base.extend(&r.core);
        base.extend(&r.late);
    }
    if recipe.is_none() {
        for i in buy_ids(&b["core"]).into_iter().chain(buy_ids(&b["late"])) {
            let group = champion_item_style(
                i,
                &c.db["item"][i.to_string()],
                pure_marksman(c.champ),
                n(&c.champ["id"]),
                c.mayhem,
            );
            if group == Some(style)
                || style.ap() && group.is_some_and(StyleId::ap)
                || matches!(style, Crit | Onhit) && matches!(group, Some(Crit | Onhit))
            {
                base.push(i)
            }
        }
        let observed =
            |id| base.contains(&id) || observed_items.iter().any(|it| buy_id(n(&it["id"])) == id);
        // The ordered mage triple often has two interchangeable burst amplifiers.
        // Keep the opener and first amplifier, then take the observed capstone.
        let cid = n(&c.champ["id"]);
        let spike = match cid {
            99 | 134 | 61 | 103
                if style.ap() && base.len() > 2 && matches!(base[1], 4645 | 4646) =>
            {
                Some((2, 3089))
            }
            122 | 266 if style == Bruiser => Some((1, 6333)),
            157 | 777 if style == Crit => Some((3, 6333)),
            _ => None,
        };
        if let Some((at, id)) = spike
            && observed(id)
        {
            base.insert(at.min(base.len()), id)
        }
    }
    // A conversion or a bought hybrid piece may not have a separate style
    // cluster. Only recover items that the champion actually uses.
    if route.is_none() {
        for row in observed_items {
            let id = buy_id(n(&row["id"]));
            let class = champion_item_style(
                id,
                &c.db["item"][id.to_string()],
                pure_marksman(c.champ),
                n(&c.champ["id"]),
                c.mayhem,
            );
            if class == Some(style) || style.ap() && class.is_some_and(StyleId::ap) {
                base.push(id);
            }
        }
    }
    // A full stat conversion can leave the observed pool without a legal
    // opener. Append compatible purchases behind the champion's own items.
    if c.active.conversion {
        if style.ap() {
            base.extend([3100, 4645, 3089]);
        } else {
            base.extend([6676, 3031, 3153]);
        }
    }
    let mana = uses_mana(c.champ);
    let mage = mana && style.ap() && role(c.champ, "mage");
    if mage && !base.iter().any(|i| timing(*i) == OpenerMana) {
        // A curated damage core may leave mana to a different cluster. Recover
        // that champion's observed opener without introducing a generic anchor.
        if let Some(opener) = op
            .iter()
            .copied()
            .chain(observed_items.iter().map(|r| buy_id(n(&r["id"]))))
            .find(|id| timing(*id) == OpenerMana && health::legal(c.db, *id, c.mayhem))
        {
            base.insert(0, opener);
        }
    }
    let mut boots = route.map_or_else(|| style.boots().to_vec(), |r| r.boots.clone());
    let mut q = Queue::default();
    if c.mayhem && style == Crit && matches!(n(&c.champ["id"]), 157 | 777) {
        let observed =
            |id| base.contains(&id) || list(&c.det["items"]).iter().any(|r| n(&r["id"]) == id);
        if observed(123430) && health::legal(c.db, 123430, c.mayhem) && items::completed(123430) {
            let prefix = [3153, 123430, 6333, 3031]
                .into_iter()
                .filter(|i| observed(*i))
                .collect::<Vec<_>>();
            base.splice(..0, prefix);
        }
    }
    let picks = c.picks.iter().map(|a| n(&a["id"])).collect::<Vec<_>>();
    let simulate = |stock: &[u64], id| items::simulate(stock, id, &picks, c.mayhem);
    let completed = c.owned.iter().filter(|i| items::completed(**i)).count();
    // Pure on-hit conversion removes the AD value of upgrades and counters.
    // Suppress their callouts along with the incompatible purchases.
    let tickle = c.has_any(&[3058]);
    if !tickle {
        q.upgrades(c, style, &base, completed);
        q.counters(c, style, &mut boots);
        if style == Crit
            && !c.enemy.healing()
            && !c
                .owned
                .iter()
                .any(|i| matches!(i, 3033 | 3036 | 6694 | 3302))
        {
            q.schedule(
                if c.mult == 2. { 5 } else { 4 },
                3,
                &[if c.mult == 2. { 6694 } else { 3036 }],
            );
        }
    }
    if c.enemy.fragile()
        && !c.enemy.healing()
        && let Some(id) = base.iter().find(|i| matches!(i, 3036 | 3135 | 6694 | 3137))
    {
        q.schedule(4, 1, &[*id]);
    }
    q.synergies(c, style, &base);
    q.conversions(c, style, &mut boots);
    let has = |k: &str| c.picks.iter().any(|a| key(a) == k);
    let sword = has("drawyoursword");
    let stack_mana = has("overflow") || has("mindtomatter");
    let no_ult = has("backtobasics");
    let one_hit_wonder = has("onehitwonder");
    let no_hp = c.has_any(&[3063, 1325]);
    let mana_ap = c.has_any(&[3059]);
    let legal = |id| {
        id != 3041
            && !(style.ap()
                && matches!(id, 3153 | 3124 | 3302 | 3033 | 6695)
                && !tickle
                && !c.has_any(&[1134, 1206, 1054]))
            && !(style == Crit && id == 3071 && !one_hit_wonder && !c.owned.contains(&3071))
            && !(sword && id == 3085)
            && health::legal(c.db, id, c.mayhem)
            && !(no_ult && matches!(id, 3118 | 6696 | 3073))
            && !(no_hp && matches!(id, 3084 | 3083))
            && (mana
                || mana_ap && matches!(id, 3003 | 6657 | 6655 | 2503 | 3118)
                || !matches!(
                    id,
                    2526 | 3004 | 3003 | 3119 | 3110 | 6657 | 6655 | 2503 | 3118
                ))
            && !(id == 3036 && c.enemy.healing())
    };
    let mut candidates = Vec::new();
    for id in base.iter().copied().chain(q.targets.iter().map(|t| t.2)) {
        if !candidates.contains(&id)
            && items::completed(id)
            && legal(id)
            && (!tickle || ON_HIT.contains(&id))
        {
            candidates.push(id);
        }
    }
    boots.extend(style.boots());
    boots.extend([3158, 3009, 3111, 3047]);
    if c.as_capped {
        q.notes.push(crate::i18n::render(
            if tickle {
                "攻速接近 {0} 上限 · 僅取裝備命中效果"
            } else {
                "攻速接近 {0} 上限"
            },
            &[format_args!("{:.1}", c.as_cap)],
        ));
        boots.retain(|i| !attack_speed(&c.db["item"][i.to_string()]));
    }
    let equipped = c.owned.iter().copied().find(|i| items::tier_two(*i));
    let desired = boots
        .iter()
        .copied()
        .find(|i| items::tier_two(*i) && legal(*i));
    boots.retain(|i| {
        items::tier_two(*i) && legal(*i) && simulate(&c.owned, *i).is_some_and(|p| p.fits)
    });
    boots.truncate(1);
    let mut budget = (c.limit - c.used).max(0.);
    if c.used > 0. || c.limit < 1. {
        q.notes.push(crate::i18n::render(
            "暴擊空間 {0}%{1}",
            &[
                format_args!("{:.0}", budget * 100.),
                format_args!(
                    "{}",
                    if c.limit < 1. {
                        tr(" · 預留怒氣")
                    } else if c.mult == 2. {
                        tr(" · 雙倍暴擊")
                    } else {
                        ""
                    }
                ),
            ],
        ));
    }
    if n(&c.champ["id"]) == 23 && c.mayhem {
        q.notes.push(crate::i18n::render(
            "滿怒暴擊 {0}% · 溢出轉 {1} 適性之力",
            &[
                format_args!("{:.0}", 100. * (c.used + 0.5).min(1.)),
                format_args!("{:.2}", 75. * (c.used - 0.5).max(0.)),
            ],
        ));
    }
    if c.used > c.limit + 0.001 {
        q.notes.push(if c.mult == 2. {
            tr("額外暴擊轉物攻").into()
        } else {
            crate::i18n::render(
                "預估暴擊溢出 {0}%",
                &[format_args!("{:.0}", (c.used - c.limit) * 100.)],
            )
        });
    }
    let mut path = Vec::new();
    // Reserve the recommended boot slot (including a possible 1001 upgrade)
    // before simulating the completed-item path.
    let mut taken = boots
        .first()
        .and_then(|id| simulate(&c.owned, *id))
        .map_or_else(|| c.owned.clone(), |tx| tx.inventory);
    for id in &c.owned {
        if candidates.contains(id) && !path.contains(id) {
            path.push(*id)
        }
    }
    let marginal = |id, tx: &items::Purchase| {
        (item_crit(c.db, id) - tx.consumed.iter().map(|i| item_crit(c.db, *i)).sum::<f64>())
            * c.mult
    };
    let fallback = std::cell::OnceCell::new();
    let mut slot = completed + 1;
    let mut used = c.used;
    let mut crit_ready = c.owned.iter().any(|i| item_crit(c.db, *i) > 0.);
    // A component-filled live inventory may need to combine first. Still
    // leave a final slot for the boot even when it cannot be bought yet.
    let boot = equipped
        .or_else(|| boots.first().copied())
        .or_else(|| desired.filter(|_| completed < 6));
    let legendary_slots = 6 - usize::from(boot.is_some());
    while taken.iter().filter(|i| items::completed(**i)).count() < legendary_slots {
        let possible = |id: u64, relax: bool| {
            let Some(tx) = simulate(&taken, id) else {
                return false;
            };
            if slot > 2
                && (matches!(id, 6657 | 3084 | 6697 | 126697)
                    || matches!(id, 3004 | 3003 | 3119 | 2526) && !c.owned.contains(&3070))
                || slot > 3 && id == 6676
            {
                return false;
            }
            if !tx.fits || path.contains(&id) {
                return false;
            }
            let cost = marginal(id, &tx);
            let row = &c.db["item"][id.to_string()];
            // Reserve the last crit increment for requested penetration or anti-heal.
            let reserved = q.targets.iter().any(|(at, _, target)| {
                *at > slot
                    && matches!(target, 3033 | 3036)
                    && candidates.contains(target)
                    && !taken.contains(target)
            });
            if reserved
                && !matches!(id, 3031 | 3033 | 3036)
                && cost > 0.
                && budget <= 0.25 * c.mult
                && !q
                    .targets
                    .iter()
                    .any(|(_, p, target)| *p == 0 && *target == id)
            {
                return false;
            }
            if taken.contains(&id)
                // Tickle Monster is buying these four items for their on-hit
                // effects. The AS cap would otherwise remove its entire path.
                || c.as_capped && !(tickle && ON_HIT.contains(&id)) && attack_speed(row)
                || cost > budget + 0.001
                || !stack_mana
                    && chapter(id)
                    && !(one_hit_wonder && slot >= 4 && matches!(id, 2503 | 3118))
                    && taken.iter().any(|i| chapter(*i))
            {
                return false;
            }
            match timing(id) {
                ApCapstone => slot >= 3 || slot == 2 && has("quest_woogletswitchcap"),
                CritCapstone => {
                    used >= 0.5
                        || slot >= 2 && crit_ready
                        || style.ap()
                            && (has("jeweledgauntlet") && has("adapt") && slot >= 2
                                || c.has_any(&[1048, 3123]) && slot >= 4)
                }
                PercentPen => {
                    slot >= if c.enemy.fragile() && !(id == 3033 && c.enemy.healing()) {
                        4
                    } else {
                        3
                    }
                }
                SituationalDefense => {
                    relax || slot >= 2 || id == 3157 && !mana && has("quest_woogletswitchcap")
                }
                AmplifierMid if id == 4646 && !mana && has("upgrade_stormsurge") => true,
                AmplifierMid if matches!(id, 6653 | 3116) && !mana => true,
                AmplifierMid => relax || slot >= 2,
                _ => true,
            }
        };
        let forced = q
            .targets
            .iter()
            .filter(|(start, _, id)| {
                *start <= slot && candidates.contains(id) && possible(*id, false)
            })
            .min_by_key(|(start, priority, _)| (*priority, *start))
            .copied();
        let preferred = |id: &u64| {
            if mage {
                timing(*id) == OpenerMana
            } else if matches!(style, Crit | Onhit) {
                ADC.contains(id)
            } else {
                style == Bruiser && FIGHTER.contains(id)
            }
        };
        let opener = if slot == 1 {
            base.iter()
                .find(|i| preferred(i) && candidates.contains(i) && possible(**i, false))
                .copied()
        } else {
            None
        };
        let next = forced
            .map(|t| t.2)
            .or(opener)
            .or_else(|| {
                base.iter()
                    .copied()
                    .find(|i| candidates.contains(i) && possible(*i, false))
            })
            .or_else(|| {
                // Only relax slot-two amplifiers/defenses in the selected route.
                if slot != 1 {
                    return None;
                }
                base.iter()
                    .copied()
                    .find(|i| candidates.contains(i) && possible(*i, true))
            })
            .or_else(|| {
                fallback
                    .get_or_init(|| finishers(c, style, b))
                    .iter()
                    .copied()
                    .find(|id| items::completed(*id) && legal(*id) && possible(*id, false))
            });
        let Some(id) = next else { break };
        let tx = simulate(&taken, id).expect("admitted purchase");
        let cost = marginal(id, &tx);
        budget -= cost;
        used += cost;
        crit_ready |= cost > 0.;
        taken = tx.inventory;
        path.push(id);
        slot += 1;
    }
    if c.mayhem && style == Crit && matches!(n(&c.champ["id"]), 157 | 777) && path.contains(&123430)
    {
        q.notes.push(tr("海克斯雙倍暴擊 · 殞落之祭高頻洗盾").into());
    }
    // Keep immediate purchases capacity-safe. Temporary components or
    // starters can block today's buys but must not erase the final target.
    let mut purchases = c
        .owned
        .iter()
        .copied()
        .filter(|i| items::completed(*i))
        .collect::<Vec<_>>();
    purchases.extend(path.iter().copied().filter(|id| !c.owned.contains(id)));
    let timing = boot.map(|id| {
        let early = match id {
            3158 => matches!(c.active.id, Enchanter | UltHaste),
            3111 => c.enemy.hard_cc >= 2 || c.enemy.ap_pct >= Some(70),
            3047 => c.enemy.attackers >= 3 || c.enemy.ap_pct.is_some_and(|v| v <= 30),
            _ => false,
        };
        let after = usize::from(!early && !purchases.is_empty());
        purchases.insert(after, id);
        let reason = if after == 0 {
            tr("優先取得機動性與功能")
        } else {
            tr("首件核心裝後升級鞋子")
        };
        json!({"itemId":id,"afterLegendary":after,"reason":reason})
    });
    let mut final_slots = c
        .owned
        .iter()
        .copied()
        .filter(|i| items::completed(*i) || items::tier_two(*i))
        .collect::<Vec<_>>();
    for &id in &purchases {
        if !c.owned.contains(&id)
            && let Some(tx) = simulate(&final_slots, id)
            && tx.fits
        {
            final_slots = tx.inventory;
        }
    }
    // A projection beyond blocked slots is informational only and never
    // appended to the LCU's immediately executable path.
    if final_slots.len() < 6
        && taken
            .iter()
            .any(|i| !items::completed(*i) && !items::tier_two(*i))
    {
        for &id in fallback.get_or_init(|| finishers(c, style, b)) {
            if final_slots.len() == 6 {
                break;
            }
            let cost = item_crit(c.db, id) * c.mult;
            if items::completed(id)
                && legal(id)
                && !purchases.contains(&id)
                && cost <= budget + 0.001
                && !(c.as_capped && attack_speed(&c.db["item"][id.to_string()]))
                && !(chapter(id) && final_slots.iter().any(|i| chapter(*i)))
                && let Some(tx) = simulate(&final_slots, id)
                && tx.fits
            {
                purchases.push(id);
                final_slots = tx.inventory;
                budget -= cost;
            }
        }
    }
    // Purchase IDs stay canonical for the LCU. Preserve already evolved
    // equipment in the inventory shown to the player.
    for slot in &mut final_slots {
        if let Some(&actual) = c
            .equipped
            .iter()
            .find(|id| items::completed(**id) && buy_id(**id) == *slot)
        {
            *slot = actual;
        }
    }
    let endgame = endgame::evaluate(c, style, &final_slots, boot, budget, legal);
    let (core, late) = path.split_at(path.len().min(3));
    let mut counter = match style {
        Tank => vec![3075, 3110, 3065, 4401],
        ApBurst | ApBurn => vec![3165, 3135, 3157, 3102],
        Enchanter => vec![3222, 3107, 6621],
        _ => vec![3033, 3036, 3156, 3139, 3814],
    };
    for item in q
        .recommendations
        .iter()
        .flat_map(|r| ids(&r["items"]))
        .rev()
    {
        counter.retain(|i| *i != item);
        counter.insert(0, item);
    }
    // Keep situational options separate from immediate buys. An option
    // already scheduled can still explain a threat, but exclude its rivals.
    let mut alternatives = taken.clone();
    counter.retain(|i| {
        if !legal(*i) || c.owned.contains(i) || items::boot(*i) {
            return false;
        }
        if taken.contains(i) {
            return true;
        }
        if let Some(tx) = simulate(&alternatives, *i) {
            alternatives = tx.inventory;
            true
        } else {
            false
        }
    });
    q.recommendations.retain_mut(|r| {
        let raw = ids(&r["items"]);
        if raw.is_empty() {
            return true;
        }
        let kept = raw
            .into_iter()
            .filter(|i| counter.contains(i) || boots.contains(i))
            .collect::<Vec<_>>();
        if kept.is_empty() {
            q.notes.retain(|note| note != s(&r["reason"]));
            return false;
        }
        r["items"] = json!(kept);
        true
    });
    let starter = recipe
        .map_or_else(|| buy_ids(&b["starter"]), |r| r.starter.clone())
        .into_iter()
        .filter(|i| legal(*i))
        .collect::<Vec<_>>();
    let mut starter = starter;
    if let Some(&first) = core.first() {
        starter.retain(|id| {
            matches!(id, 2003 | 2031 | 2051 | 3112 | 3184 | 3177 | 1001)
                || items::component(*id, first)
                || *id == 3070 && core.iter().take(2).any(|i| items::component(3070, *i))
        });
        if !starter.iter().any(|id| !matches!(id, 2003 | 2031)) {
            starter = ids(&c.db["item"][first.to_string()]["from"])
                .into_iter()
                .filter(|id| {
                    legal(*id)
                        && items::component(*id, first)
                        && n(&c.db["item"][id.to_string()]["price"]) <= 1400
                })
                .max_by_key(|id| n(&c.db["item"][id.to_string()]["price"]))
                .into_iter()
                .collect();
        }
    }
    let starter = items::opening(starter, &c.owned, &picks, c.mayhem);
    json!({"bootTiming":timing,"purchaseSteps":purchases,"finalSlots":final_slots,"endgame":endgame,"owned":c.owned,"questPicks":picks,"starter":starter,"skills":recipe.map_or_else(||b["skills"].clone(),|r|json!(r.skills)),
        "runes":recipe.map_or(&b["runes"],|r|&r.runes),"core":core,"late":late,"path":path,"boots":boots,"counter":counter,
        "decisions":decisions(c,style,&path),"notes":q.notes,"recommendations":q.recommendations,"crit":c.used,"capped":c.as_capped})
}

#[derive(serde::Serialize)]
struct Decision {
    kind: &'static str,
    title: &'static str,
    rule: &'static str,
}
fn decisions(c: &Context, style: StyleId, path: &[u64]) -> Vec<Decision> {
    let has = |items: &[u64]| items.iter().any(|id| path.contains(id));
    let has_aug = |target: &str| c.picks.iter().any(|a| key(a) == target);
    let mut cards = Vec::with_capacity(3);
    let mut add = |kind, title, rule| {
        if cards.len() < 3 {
            cards.push(Decision { kind, title, rule });
        }
    };
    if has_aug("onehitwonder") {
        add(
            "breakpoint",
            tr("一片歌手 · 加速轉乘算增傷"),
            tr("指定技能不再縮短冷卻，每 10 點技能加速改為提高 7.5% 傷害。優先加速鞋與高加速裝。"),
        );
    } else if damage_over_haste(c) {
        add(
            "breakpoint",
            tr("加速邊際效益"),
            tr(
                "已有 60 加速時，再加 20 點最多提高 12.5% 施放頻率。受施法時間與資源限制，優先直傷、穿透或暴擊乘算增傷。",
            ),
        );
    }
    if style.ap() && has_aug("adapt") && has_aug("jeweledgauntlet") {
        add(
            "breakpoint",
            tr("物攻→魔攻＋寶石手套"),
            tr("無盡可轉 144 AP 兼技暴 175%，200–650 AP 區間甚至勝過死帽，第 2–3 件即成神裝"),
        );
    } else if style.ap() && has_aug("adapt") {
        add(
            "bias",
            tr("靈活轉換（物攻→魔攻）"),
            tr("無寶石手套時勿出無盡（暴擊浪費），優先魔劍（167 AP）／死帽／精進之矛"),
        );
    } else if style.ap() && has_aug("jeweledgauntlet") {
        add(
            "breakpoint",
            tr("寶石手套與無盡時機"),
            tr("前 3 件必先法力／黯影／死帽；第 4–5 件（AP >550）補無盡技暴 175% 效益轉正"),
        );
    } else if has_aug("escapade") {
        add(
            "breakpoint",
            tr("轉換惡作劇（魔攻→物攻）"),
            tr("AP 轉 AD · 無盡暴擊倍率 200% → 230%（單次暴擊 +15%，總輸出視暴擊率與 AD 而定）"),
        );
    }
    if has(&[3084]) {
        add(
            "queue",
            tr("心之鋼模式倍率"),
            if c.mayhem {
                tr("海克斯 2400 疊層轉換 10%（經典僅 5%），搭鋼化任務收益翻倍")
            } else {
                tr("經典 450 疊層轉換僅 5% 且無雙防，逆風或對面多百分比傷慎首出")
            },
        );
    }
    if c.enemy.healing() || has(&[3165, 6609, 3075, 3033]) {
        add(
            "antiheal",
            tr("重創節奏"),
            tr("800G 重創小件已具完整 40% 減療，前期先卡散件保核心裝，後期再合大件"),
        );
    }
    if matches!(style, Tank | Bruiser)
        && (c.enemy.high_pen || c.enemy.ap_pct.is_some_and(|p| p <= 30 || p >= 70))
    {
        add(
            "breakpoint",
            tr("血抗配比"),
            tr("雙防無 200 遞減上限；對面出 35% 穿透時提高生命值預算比例效益最佳"),
        );
    }
    if has(&[6676, 3036, 3033]) {
        add(
            "breakpoint",
            tr("收集者 vs 穿透"),
            tr("Lv11 +500血：護甲 >64 選多明尼克（吃不到斬殺線 >41 即勝收集者）；高回復改致死宣告"),
        );
    }
    if has(&[3089, 3135, 3137]) {
        add(
            "breakpoint",
            tr("死帽 vs 虛空杖"),
            tr(
                "已有 100 AP 時，以 500 + 2 AP 的高基傷技能為例，魔抗約 90 以上虛空杖較強。高 AP 係數技能可優先死帽。",
            ),
        );
    }
    if has(&[4645, 4646]) {
        add(
            "breakpoint",
            tr("黯影 vs 雷霆"),
            tr("目標低於 40% 血黯影之炎領先；最大生命 >2,165 時雷霆風暴單套難觸發"),
        );
    }
    if has(&[6697, 126697, 6676]) {
        add(
            "bias",
            tr("順風偏誤提醒"),
            tr("狂妄／收集者原始勝率含「贏先買」倖存偏誤，逆風或對面多前排優先穿透／核心"),
        );
    }
    cards
}
