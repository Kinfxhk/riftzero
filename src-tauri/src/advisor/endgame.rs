//! The sixth legendary is an alternative inventory, never a seventh buy.
use super::*;

fn soft_cap(raw: f64) -> f64 {
    if raw > 490. {
        475. + (raw - 490.) * 0.5
    } else if raw > 415. {
        415. + (raw - 415.) * 0.8
    } else {
        raw
    }
}
fn stat(c: &Context, slots: &[u64], field: &str) -> f64 {
    slots
        .iter()
        .map(|id| f(&c.db["item"][id.to_string()][field]))
        .sum()
}
fn movement(c: &Context, slots: &[u64], combat: bool) -> f64 {
    let base = f(&c.champ["baseMs"]);
    let mut flat = stat(c, slots, "ms");
    let mut pct = stat(c, slots, "msPct");
    // Compare equal states. Do not assume takedowns, random transformations,
    // or stacks from hitting a target. Homeguard falls off in combat.
    if c.has_any(&[1305]) {
        flat += 50.;
    }
    if c.has_any(&[1195]) {
        pct += 0.20;
    }
    if c.has_any(&[1105]) && !combat {
        pct += 1.;
    }
    if c.has_any(&[1098]) {
        // Only general ability haste contributes. Ability-specific haste
        // used by the card scoring heuristic is not movement speed.
        let extra = c.live_haste.map_or_else(
            || {
                c.picks
                    .iter()
                    .map(|a| match n(&a["id"]) {
                        1004 => 70.,
                        1068 | 1388 => 60.,
                        1030 => c.ap * 0.30,
                        3132 => 10.,
                        _ => 0.,
                    })
                    .sum()
            },
            |ah| (ah - stat(c, &c.equipped, "haste")).max(0.),
        );
        flat += 0.7 * (stat(c, slots, "haste") + extra);
    }
    if combat {
        let ranged = f(&c.champ["range"]) > 300. && !c.has_any(&[1134]);
        for id in slots {
            match id {
                4629 | 3742 | 3078 | 2524 => flat += 20.,
                3071 => flat += if ranged { 10. } else { 20. },
                4401 => pct += 0.06,
                // 16.24 game overrides 45/30 (Wiki 40/35). Model a quarter fight uptime.
                3142 => pct += 0.25 * if ranged { 0.30 } else { 0.45 },
                2065 => pct += 0.30 * 0.25,
                6631 => pct += 0.45 * 0.6 * 0.5 * 0.3,
                _ => (),
            }
        }
    }
    let raw = (base + flat) * (1. + pct);
    let amp = if n(&c.champ["id"]) == 69 {
        1.05 + 0.018 * (c.level - 1.)
    } else {
        1.
    };
    soft_cap(base + (raw - base) * amp)
}

// One 1200 + 200% AP combo before procs. Percent penetration precedes
// flat penetration. Remaining MR from penetration cannot fall below zero.
fn burst(c: &Context, slots: &[u64]) -> f64 {
    let amp = if slots.contains(&228002) {
        1.5
    } else if slots.contains(&3089) {
        1.3
    } else {
        1.
    };
    let percent = if slots.contains(&3135) {
        0.4
    } else if slots.contains(&3137) {
        0.3
    } else {
        0.
    };
    let flat = slots
        .iter()
        .map(|id| match id {
            3020 => 12.,
            4645 | 4646 => 15.,
            _ => 0.,
        })
        .sum::<f64>();
    let resist = (c.enemy.target_mr * (1. - percent) - flat).max(0.);
    (1200. + 2. * amp * stat(c, slots, "ap")) * 100. / (100. + resist)
}
fn options(style: StyleId, c: &Context) -> &'static [u64] {
    if c.has_any(&[3058]) {
        return &[3302, 6672, 3091, 3153, 6665, 6333, 3072];
    }
    match style {
        Crit => &[3046, 3072, 3139, 3153, 6333, 3814],
        Onhit => &[3091, 6672, 3302, 3153, 3072, 6333, 6665],
        Lethality | UltHaste => &[3142, 6694, 3814, 3161, 6333, 3072],
        ApBurst => &[4646, 3100, 4629, 3157, 3102, 4628],
        ApBurn => &[4629, 4646, 3157, 3102, 4633, 3116],
        Enchanter => &[2065, 3504, 3222, 3107, 6616, 3190],
        Tank if c.enemy.ap_pct >= Some(55) => &[4401, 2504, 6665, 3065, 3742],
        Tank => &[3742, 4401, 6665, 3143, 3065, 2504],
        Bruiser => &[6631, 3071, 6333, 3742, 3156, 3161, 6665],
    }
}
fn inventory_style(c: &Context, gear: &[u64], fallback: StyleId) -> StyleId {
    let mut counts = [0; ALL.len()];
    for &i in gear {
        if let Some(class) = champion_item_style(
            i,
            &c.db["item"][i.to_string()],
            pure_marksman(c.champ),
            n(&c.champ["id"]),
            c.mayhem,
        ) {
            counts[class as usize] += 1;
        }
    }
    ALL.into_iter()
        .max_by_key(|i| counts[*i as usize])
        .filter(|i| counts[*i as usize] > 0)
        .unwrap_or(fallback)
}
pub(super) fn evaluate(
    c: &Context,
    style: StyleId,
    slots: &[u64],
    boot: Option<u64>,
    budget: f64,
    legal: impl Fn(u64) -> bool,
) -> V {
    let style = inventory_style(c, slots, style);
    let elixir = if c.has_any(&[3058]) {
        2140
    } else {
        match style {
            Tank => 2138,
            ApBurst | ApBurn | Enchanter => 2139,
            _ => 2140,
        }
    };
    let anvil = c.mayhem.then_some(6032);
    let keep = |reason: &str| {
        json!({"action":"keep","bootId":boot,"replacementId":null,"requiredGold":0,
        "passiveMsDelta":0.,"combatMsDelta":null,"impactSummary":reason,"reasons":[reason],"consumableId":elixir,"anvilId":anvil})
    };
    let Some(boot) = boot else {
        return keep(tr("裝備已成型，補充藥劑"));
    };
    if boot == 3111 && (c.enemy.hard_cc >= 2 || c.enemy.ap_pct >= Some(60)) {
        return keep(tr("保留魔防與韌性，避免受控時間增加 42.9%"));
    }
    if boot == 3047 && c.enemy.attackers >= 3 {
        return keep(tr("保留 10% 普攻減傷"));
    }
    let kept = slots
        .iter()
        .copied()
        .filter(|id| *id != boot)
        .collect::<Vec<_>>();
    let picks = c.picks.iter().map(|a| n(&a["id"])).collect::<Vec<_>>();
    let price = |id: u64| n(&c.db["item"][id.to_string()]["price"]);
    let before = movement(c, slots, false);
    let engaged = movement(c, slots, true);
    // Compare the same six slots regardless of acquisition order or inferred commitment.

    let combat_index = |gear: &[u64]| {
        let physical = (110. + stat(c, gear, "ad"))
            * (1. + stat(c, gear, "as"))
            * (1.
                + (gear
                    .iter()
                    .map(|i| planner::item_crit(c.db, *i))
                    .sum::<f64>()
                    * c.mult)
                    .min(1.)
                    * if gear.contains(&3031) { 1.3 } else { 1. });
        // BotRK applies separately from critical strikes. Use a mid-fight target
        // at half of 2400 HP when actual remaining health is unknown.
        let ranged = f(&c.champ["range"]) > 300. && !c.has_any(&[1134]);
        let physical = if gear.contains(&3153) {
            physical
                + 12.
                    * botrk_percent(c.mayhem)[usize::from(ranged)] as f64
                    * (1. + stat(c, gear, "as"))
        } else {
            physical
        };
        let magic = burst(c, gear);
        let offense = match style {
            ApBurst | ApBurn | Enchanter => magic,
            Tank => magic + physical,
            _ => physical,
        };
        let buffs = enemy::global(c.champ, c.level, c.mayhem);
        let ratio = c.enemy.ap_pct.unwrap_or(50) as f64 / 100.;
        let hp = 2100. + buffs.hp + stat(c, gear, "hp");
        let armor = 90. + buffs.armor + stat(c, gear, "armor");
        let mr = 55. + buffs.mr + stat(c, gear, "mr");
        let ehp = hp / ((1. - ratio) * 100. / (100. + armor) + ratio * 100. / (100. + mr));
        (offense * (1. + stat(c, gear, "haste") / 300.), ehp)
    };
    let (d0, h0) = combat_index(slots);
    let mut winner = None;
    let mut highest = 0.;
    let blink = c.has_any(&[1026]);
    let burst_mage = boot == 3020 && style == ApBurst;
    for &id in options(style, c) {
        if !items::legendary(id)
            || !legal(id)
            || price(id) == 0
            || price(boot) == 0
            || planner::item_crit(c.db, id) * c.mult > budget + 0.001
            || c.as_capped && planner::attack_speed(&c.db["item"][id.to_string()])
        {
            continue;
        }
        if !items::boot_swap(&kept, id, &picks, c.mayhem) {
            continue;
        }
        let mut swapped = kept.clone();
        swapped.push(id);
        let after = &swapped;
        let passive = movement(c, after, false) - before;
        let combat = movement(c, after, true) - engaged;
        if blink && combat < -0.0001 {
            continue;
        }
        let survival =
            matches!(id, 3157 | 3102) && (c.enemy.attackers >= 3 || c.enemy.hard_cc >= 2);
        if burst_mage
            && id != 4646
            && !survival
            && (c.enemy.target_mr <= 75. || burst(c, after) <= burst(c, slots))
        {
            continue;
        }
        let reason = match id {
            4646 => tr("保留穿透並提高爆發"),
            2065 | 3142 => tr("主動加速可彌補移速損失"),
            4629 | 3161 | 4628 => tr("增加技能加速，強化持續輸出"),
            3046 | 3091 | 3153 | 3302 | 6672 => tr("提高普攻持續輸出"),
            3100 | 6694 => tr("提高技能爆發"),
            _ => tr("提高團戰生存力"),
        };
        let required = price(id).saturating_sub(price(boot) * 7 / 10);
        let (d1, h1) = combat_index(after);
        let dps = 100. * (d1 / d0 - 1.);
        let ehp = 100. * (h1 / h0 - 1.);
        let exposure = match boot {
            3111 => (1. / 0.7 - 1.) * (6. + c.enemy.hard_cc as f64 * 10.),
            3047 => 10. * (0.25 + 0.15 * c.enemy.attackers as f64).min(1.),
            _ => 0.,
        };
        let offensive = match style {
            Tank => 0.25,
            Bruiser | Enchanter => 0.5,
            _ => 0.75,
        };
        let mobility = 0.28 * (passive * 0.55 + combat * 0.45);
        let net = dps * offensive + ehp * (1. - offensive) + mobility
            - exposure
            - required as f64 / 1000.;
        if net <= highest || passive < -38. && combat < -30. {
            continue;
        }
        highest = net;
        let full = slots.iter().all(|i| c.owned.contains(&buy_id(*i)));
        let action = if c.gold.is_some_and(|gold| !full || gold < required) {
            "save"
        } else {
            "swap"
        };
        winner = Some(
            json!({"netValue":net,"damageDeltaPct":dps,"ehpDeltaPct":ehp,"exposureCost":exposure,"action":action,"bootId":boot,"replacementId":id,"requiredGold":required,
            "passiveMsDelta":passive,"combatMsDelta":((combat-passive).abs()>0.0001).then_some(combat),
            "impactSummary":reason,"reasons":[reason],"consumableId":elixir,"anvilId":anvil}),
        );
    }
    if let Some(best) = winner {
        return best;
    }
    keep(if blink {
        tr("保留跑速與額外傷害")
    } else if burst_mage {
        tr("保留法穿，維持爆發傷害")
    } else {
        tr("保留機動性與鞋子效果")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-7, "{a} vs {b}");
    }
    #[test]
    fn movement_recalculates_full_inventories() {
        for (raw, value) in [
            (400., 400.),
            (415., 415.),
            (450., 443.),
            (490., 475.),
            (510., 485.),
        ] {
            check(soft_cap(raw), value);
        }
        let db = &crate::snapshot()["db"];
        let det = json!({"id":69});
        let c = Context::new(db, &det, &json!({"level":18}));
        check(movement(&c, &[3020], false), 396.02);
        let c = Context::new(db, &det, &json!({"level":1}));
        check(movement(&c, &[3020], false), 382.25);
        let det = json!({"id":99});
        let c = Context::new(db, &det, &json!({"picked":[1098]}));
        let base = f(&c.champ["baseMs"]);
        check(
            movement(&c, &[3158, 4646], false),
            soft_cap((base + 45. + 7.) * 1.06),
        );
        check(
            movement(&c, &[4629, 4646], true),
            soft_cap((base + 20. + 17.5) * 1.10),
        );
    }
    #[test]
    fn sorcerer_breakpoints_and_alternatives() {
        let db = &crate::snapshot()["db"];
        let det = json!({"id":99});
        let mut ctx = Context::new(db, &det, &json!({}));
        let mut slots = [6655, 4645, 3089, 3135, 4628, 3020];
        for (mr, keep) in [
            (42., false),
            (42.2, true),
            (60., true),
            (72.6, true),
            (73., false),
        ] {
            ctx.enemy.target_mr = mr;
            slots[5] = 3020;
            let initial = burst(&ctx, &slots);
            slots[5] = 3100;
            assert_eq!(initial > burst(&ctx, &slots), keep);
            slots[5] = 4629;
            assert!(initial > burst(&ctx, &slots));
            slots[5] = 3020;
            let swap = evaluate(&ctx, ApBurst, &slots, Some(3020), 1., |id| {
                health::legal(db, id, true)
            });
            assert!(
                swap["action"] == "keep"
                    || swap["replacementId"] == 4646 && f(&swap["netValue"]) > 0.
            );
            let veto = evaluate(&ctx, ApBurst, &slots, Some(3020), 1., |id| id != 4646);
            assert_eq!(veto["action"], "keep");
        }
        ctx.enemy.target_mr = 100.;
        assert_eq!(
            evaluate(&ctx, ApBurst, &slots, Some(3020), 1., |id| id != 4646)["action"],
            "keep"
        );
        slots[4] = 4646;
        ctx.enemy.target_mr = 60.;
        assert_eq!(
            evaluate(&ctx, ApBurst, &slots, Some(3020), 1., |_| true)["action"],
            "keep"
        );
    }
    #[test]
    fn price_live_affordability_and_boot_guards() {
        let db = &crate::snapshot()["db"];
        let det = json!({"id":222});
        let test = |boot, mut p: V| {
            let slots = [3031, 6676, 3153, 6333, 3814, boot];
            if p["owned"].is_null() {
                p["owned"] = json!(slots);
            }
            let c = Context::new(db, &det, &p);
            evaluate(&c, Crit, &slots, Some(boot), 0.5, |id| {
                health::legal(db, id, c.mayhem)
            })
        };
        let swap = test(3006, json!({}));
        assert_eq!(swap["replacementId"], 3046);
        assert_eq!(swap["requiredGold"], 1880);
        assert_eq!(swap["action"], "swap");
        check(
            f(&swap["passiveMsDelta"]),
            f(&db["champ"]["222"]["baseMs"]) * 0.1 - 45.,
        );
        assert_eq!(
            test(3006, json!({"live":true,"gold":1879}))["action"],
            "save"
        );
        assert_eq!(
            test(3006, json!({"live":true,"gold":1880}))["action"],
            "swap"
        );
        assert_eq!(
            test(3006, json!({"live":true,"gold":4000,"owned":[]}))["action"],
            "save"
        );
        for (boot, p) in [
            (3111, json!({"enemies":[{"id":53},{"id":89}]})),
            (3111, json!({"enemies":[{"id":99}]})),
            (3047, json!({"enemies":[{"id":51},{"id":22},{"id":222}]})),
            (3006, json!({"picked":[1026]})),
        ] {
            assert_eq!(test(boot, p)["action"], "keep");
        }
        assert!(!items::purchase(3026, true) && !items::purchase(3026, false));
    }
}
