//! Queue-specific draft model. All rates are fractions except fields marked Pct or Pp.
//! Attribute the actual probability change along the straight path from L0.
use crate::data::{V, f, list, s};
use crate::i18n::tr;
use serde::Serialize;

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Capabilities {
    frontline: usize,
    hard_engage: usize,
    sustained_dps: usize,
    marksman: usize,
    assassin: usize,
    waveclear: usize,
    sustain_peel: usize,
    poke: usize,
    tank_shred: usize,
    anti_ad_tank: usize,
    anti_ap_tank: usize,
    pure_tank_support: usize,
    #[serde(skip)]
    top_shredder: bool,
}

impl Capabilities {
    // Return total damage weight and its magic fraction while counting each kit once.
    fn include(&mut self, id: u64, c: &V) -> (f64, f64) {
        let role = |name: &str| list(&c["roles"]).iter().any(|x| x == name);
        let tags = s(&c["tags"]);
        let primary = s(&c["roles"][0]);
        let marksman = role("marksman") && !role("fighter") && !role("tank")
            || matches!(id, 203 | 104 | 166 | 235);
        let tank = primary == "tank"
            || tags.contains("Vanguard")
            || tags.contains("Warden")
            || matches!(id, 44 | 412 | 497);
        let utility = !marksman
            && (tags.contains("Enchanter")
                || [16, 26, 37, 40, 43, 117, 147, 267, 350, 427, 432, 888, 902].contains(&id));
        let front = tank
            || role("tank")
            || tags.contains("Juggernaut")
            || matches!(id, 82 | 233 | 240 | 254 | 266 | 799);
        let dps = marksman
            || [
                10, 11, 13, 23, 24, 30, 63, 69, 74, 102, 114, 136, 157, 164, 200, 234, 268, 777,
                876, 887,
            ]
            .contains(&id);
        let support = (tank || utility) && !dps;
        self.frontline += usize::from(front);
        self.hard_engage += usize::from(
            tags.contains("Vanguard")
                || [
                    3, 6, 9, 12, 14, 20, 32, 50, 53, 54, 56, 57, 59, 62, 72, 79, 80, 85, 89, 111,
                    113, 120, 127, 131, 150, 154, 233, 240, 254, 412, 421, 497, 516, 518, 526, 555,
                    799, 875,
                ]
                .contains(&id),
        );
        self.sustained_dps += usize::from(dps);
        self.marksman += usize::from(marksman);
        self.assassin += usize::from(primary == "assassin" || matches!(id, 555 | 56 | 131 | 141));
        self.waveclear += usize::from(
            marksman && !matches!(id, 67 | 203 | 235 | 119 | 133)
                || primary == "mage" && f(&c["range"]) >= 400. && !utility
                || [
                    13, 15, 18, 25, 30, 34, 41, 42, 43, 51, 61, 63, 68, 74, 90, 99, 101, 110, 112,
                    115, 126, 127, 134, 136, 143, 147, 161, 163, 222, 268, 498, 800, 893, 901, 910,
                ]
                .contains(&id),
        );
        self.sustain_peel += usize::from(
            utility
                || tags.contains("Warden")
                || matches!(id, 235 | 44 | 201 | 223 | 98 | 78 | 412 | 497 | 12 | 25),
        );
        self.poke += usize::from(
            ["Long Range", "Artillery", "Poke"]
                .iter()
                .any(|k| tags.contains(k))
                || [
                    22, 42, 43, 51, 76, 81, 96, 99, 101, 110, 115, 126, 142, 145, 147, 161, 202,
                    910,
                ]
                .contains(&id),
        );
        let top = matches!(id, 67 | 96 | 63 | 887 | 114);
        self.top_shredder |= top;
        self.tank_shred += usize::from(
            top || [
                11, 28, 31, 32, 48, 68, 69, 82, 90, 110, 122, 136, 141, 145, 161, 164, 200, 254,
                875, 876, 901,
            ]
            .contains(&id),
        );
        self.anti_ad_tank +=
            usize::from([32, 33, 44, 54, 78, 89, 98, 111, 113, 201, 223, 516, 897].contains(&id));
        self.anti_ap_tank +=
            usize::from(matches!(id, 3 | 36 | 57 | 516 | 38 | 223 | 154 | 98 | 31));
        self.pure_tank_support += usize::from(support);
        // Prefer kit damage to adaptive-stat type (e.g. Akali and armor tanks).
        let magic = match id {
            145 | 96 | 55 | 102 | 77 | 17 => 0.55,
            42 | 24 | 106 | 81 | 110 | 777 | 19 | 35 | 901 | 29 => 0.45,
            _ if tags.contains("Mixed") => 0.5,
            _ if tags.contains("Magic")
                || c["damage"] == "Magic"
                || (c["damage"].is_null() && primary == "mage") =>
            {
                1.
            }
            _ => 0.,
        };
        (if support { 0.45 } else { 1. }, magic)
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DamageSplit {
    ad_pct: f64,
    ap_pct: f64,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Factor {
    kind: &'static str,
    label: &'static str,
    delta_pp: f64,
    #[serde(skip)]
    weight: f64,
}
impl Factor {
    fn new(label: &'static str, weight: f64) -> Self {
        Self {
            kind: if weight > 0. { "bonus" } else { "penalty" },
            label,
            delta_pp: 0.,
            weight,
        }
    }
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Team {
    pub estimated_wr: f64,
    naive_avg_wr: f64,
    pub comp_delta_pp: f64,
    pub base_wr: f64,
    pub synergy_pp: f64,
    pub risk_pp: f64,
    reliability: &'static str,
    pub grade: &'static str,
    damage_split: DamageSplit,
    capabilities: Capabilities,
    factors: Vec<Factor>,
    #[serde(skip)]
    log_odds: f64,
}

impl Team {
    pub(crate) fn frontline(&self) -> usize {
        self.capabilities.frontline
    }
}

fn sigmoid(x: f64) -> f64 {
    1. / (1. + (-x).exp())
}
pub(crate) fn individual_wr(champ: &V, mode: &str) -> f64 {
    champ[mode]["winRate"]
        .as_f64()
        .filter(|p| (0.0..=1.0).contains(p))
        .unwrap_or(0.5)
}
fn shrunk(champ: &V, mode: &str) -> f64 {
    let wr = individual_wr(champ, mode);
    let games = f(&champ[mode]["games"]);
    if games > 0. {
        (wr * games + 100.) / (games + 200.)
    } else {
        0.85 * wr + 0.075
    }
}

fn attribute(rows: &mut [Factor], start: f64, end: f64, min: f64) {
    let p = |l: f64| sigmoid(l).clamp(min, 1. - min);
    let slope = if (end - start).abs() > 1e-10 {
        (p(end) - p(start)) / (end - start)
    } else if p(start) == sigmoid(start) {
        p(start) * (1. - p(start))
    } else {
        0.
    };
    for r in rows {
        r.delta_pp = 100. * r.weight * slope;
    }
}
pub(crate) fn evaluate_team(db: &V, mode: &str, ids: &[u64], combo_score: f64, anti: f64) -> Team {
    let mut caps = Capabilities::default();
    let (mut total, mut magic, mut sum, mut log_odds) = (0., 0., 0., 0.);
    for id in ids {
        let c = &db["champ"][id.to_string()];
        let (w, ap) = caps.include(*id, c);
        total += w;
        magic += w * ap;
        let p = shrunk(c, mode);
        sum += individual_wr(c, mode);
        log_odds += 0.72 * (p / (1. - p)).ln();
    }
    let n = ids.len();
    let naive_avg_wr = if n == 0 { 0.5 } else { sum / n as f64 };
    let ap_pct = if total > 0. {
        100. * magic / total
    } else {
        50.
    };
    let ad_pct = 100. - ap_pct;
    let l0 = log_odds;
    let base_wr = sigmoid(l0).clamp(0.25, 0.75);
    let mut factors = Vec::new();
    let mut apply = |label, weight: f64| {
        if weight != 0. {
            log_odds += weight;
            factors.push(Factor::new(label, weight));
        }
    };
    if n >= 3 {
        let mut add = |label, weight: f64| apply(label, weight * n as f64 / 5.);
        if ap_pct < 12. {
            add(tr("純物傷陣 · 敵方堆護甲即克制"), -0.26);
        } else if ap_pct < 22. {
            add(tr("物傷過重 · 缺乏魔法威脅"), -0.12);
        } else if ad_pct < 12. {
            add(tr("純魔傷陣 · 敵方堆魔防即克制"), -0.22);
        } else if ad_pct < 22. {
            add(tr("魔傷過重 · 缺乏物理持續傷"), -0.10);
        } else if (30.0..=70.0).contains(&ap_pct) {
            add(tr("混傷結構均衡"), 0.05);
        }
        if n >= 4 && caps.frontline == 0 {
            add(tr("無前排 · 缺乏扛傷與進場空間"), -0.24);
        }
        if caps.marksman >= 4 {
            add(tr("多射手極脆 · 遭強開易瞬間崩盤"), -0.18);
        } else if caps.frontline + caps.hard_engage + caps.sustain_peel == 0 {
            add(tr("全脆皮零開團零保排"), -0.12);
        }
        if caps.pure_tank_support >= 4 {
            match caps.sustained_dps {
                0 => add(tr("全坦輔無持續輸出 · 難切坦與推塔"), -0.28),
                1 => add(tr("單核輸出 · 唯一 C 位倒下即乏力"), -0.14),
                _ => {}
            }
        }
        if n == 5 && caps.frontline > 0 && caps.hard_engage == 0 {
            add(tr("缺乏先手硬開"), -0.08);
        }
        if caps.assassin >= 3 {
            add(tr("多刺客正面 5v5 團戰乏力"), -0.16);
        }
        if n == 5 && caps.waveclear == 0 {
            add(tr("缺乏遠程清兵線權"), -0.10);
        }
        if caps.frontline > 0
            && caps.hard_engage > 0
            && caps.sustained_dps > 0
            && caps.waveclear > 0
            && (25.0..=75.0).contains(&ap_pct)
        {
            add(tr("前排／開戰／輸出／清兵齊全"), 0.09);
        }
        if caps.sustain_peel > 0 && (caps.marksman > 0 || caps.frontline >= 2) {
            add(tr("保排／續航放大團戰上限"), 0.06);
        }
    }
    apply(tr("技能連招協同"), (0.008 * combo_score).min(0.14));
    apply(tr("技能排斥風險"), -(0.015 * anti).min(0.12));
    let estimated_wr = sigmoid(log_odds).clamp(0.25, 0.75);
    let comp_delta_pp = 100. * (estimated_wr - base_wr);
    attribute(&mut factors, l0, log_odds, 0.25);
    let contribution = |label: &str| {
        factors
            .iter()
            .find(|v| v.label == label)
            .map_or(0., |v| v.delta_pp)
    };
    let grade = if estimated_wr >= 0.55 {
        "S"
    } else if estimated_wr >= 0.515 {
        "A"
    } else if estimated_wr >= 0.485 {
        "B"
    } else if estimated_wr >= 0.445 {
        "C"
    } else {
        "D"
    };
    Team {
        estimated_wr,
        naive_avg_wr,
        comp_delta_pp,
        base_wr,
        synergy_pp: contribution(tr("技能連招協同")),
        risk_pp: -contribution(tr("技能排斥風險")),
        reliability: "uncalibrated",
        grade,
        damage_split: DamageSplit { ad_pct, ap_pct },
        capabilities: caps,
        factors,
        log_odds,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Matchup {
    ally_win_pct: f64,
    interaction_pp: f64,
    enemy_win_pct: f64,
    ally_comp: Team,
    enemy_comp: Team,
    matchup_factors: Vec<Factor>,
    gameplan: &'static str,
}

struct Edge {
    label: &'static str,
    weight: f64,
    press: &'static str,
    defend: &'static str,
}
fn edges(side: &Team, opponent: &Team) -> Vec<Edge> {
    let a = &side.capabilities;
    let b = &opponent.capabilities;
    let mut edges = vec![];
    let mut add = |label, weight, press, defend| {
        edges.push(Edge {
            label,
            weight,
            press,
            defend,
        })
    };
    if (a.hard_engage >= 2 || a.hard_engage >= 1 && a.assassin >= 2) && b.frontline == 0 {
        add(
            tr("強開／突進壓制無前排脆皮"),
            0.14,
            tr("搶草叢視野，六等後先手鎖定落單後排。"),
            tr("分散站位，留位移和控制反打第一波突進。"),
        );
    }
    if opponent.damage_split.ap_pct < 15. && (a.anti_ad_tank > 0 || a.frontline >= 2) {
        add(
            tr("護甲前排完克純物傷陣"),
            0.16,
            tr("前排先補護甲，輪流扛傷讓後排持續輸出。"),
            tr("提早補百分比物穿，繞過護甲前排集火後排。"),
        );
    }
    if opponent.damage_split.ad_pct < 15. && (a.anti_ap_tank > 0 || a.frontline >= 2) {
        add(
            tr("魔防前排克制純魔傷陣"),
            0.14,
            tr("前排先補魔防，吃掉首輪技能後再開團。"),
            tr("優先補魔穿，留爆發抓走位靠前的脆皮。"),
        );
    }
    if b.frontline >= 3 && (a.tank_shred >= 2 || a.top_shredder) {
        add(
            tr("百分比切坦克制多前排"),
            0.14,
            tr("保住切坦主力，由近至遠逐個擊破前排。"),
            tr("避開長時間對磨，留控制集火敵方切坦主力。"),
        );
    }
    if a.frontline >= 2 && b.tank_shred == 0 && b.sustained_dps <= 1 {
        add(
            tr("對手欠切坦火力 · 前排極難處理"),
            0.12,
            tr("前排輪流壓線，逼出敵方技能後再推塔。"),
            tr("先清兵守塔，保住持續輸出位並提早補穿透。"),
        );
    }
    if a.poke >= 3 && b.hard_engage + b.sustain_peel == 0 {
        add(
            tr("長手消耗壓制無開戰無回復"),
            0.12,
            tr("先清兵再遠距消耗，壓低血線才接團。"),
            tr("利用草叢縮短距離，趁敵方技能冷卻時接戰。"),
        );
    }
    if a.hard_engage >= 2 && a.frontline >= 2 && b.poke >= 3 && b.frontline == 0 {
        add(
            tr("硬開前排 6 等後克制純消耗陣"),
            0.10,
            tr("六等前保留血量，等雪球命中再接連控。"),
            tr("六等後避開雪球，保留反開技能掩護撤退。"),
        );
    }
    if a.sustain_peel >= 2 && b.hard_engage + b.assassin == 0 {
        add(
            tr("高續航保排拉長團戰優勢"),
            0.08,
            tr("短換血後靠回復重整，分批交護盾保主力。"),
            tr("等護盾結束再集火同一目標，避免分散消耗。"),
        );
    }
    edges
}
pub(crate) fn evaluate_matchup(ally_comp: Team, enemy_comp: Team) -> Matchup {
    let ours = edges(&ally_comp, &enemy_comp);
    let theirs = edges(&enemy_comp, &ally_comp);
    let sum = |v: &[Edge]| v.iter().map(|e| e.weight).sum::<f64>();
    let l = (ally_comp.log_odds - enemy_comp.log_odds) + (sum(&ours) - sum(&theirs));
    // Round the magnitude once in integer tenths, including at the clamp.
    let favored = (sigmoid(l.abs()) * 1000.).round().min(800.);
    let tenths = if l < 0. { 1000. - favored } else { favored };
    let mut notes = ours
        .iter()
        .map(|e| (e.weight, e.label, e.press))
        .chain(theirs.iter().map(|e| (-e.weight, e.label, e.defend)))
        .collect::<Vec<_>>();
    notes.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    let gameplan = notes
        .first()
        .map_or(tr("先清兵搶草叢視野，等隊友到齊再交關鍵控制。"), |n| n.2);
    let start = ally_comp.log_odds - enemy_comp.log_odds;
    let mut matchup_factors = notes
        .into_iter()
        .map(|(weight, label, _)| Factor::new(label, weight))
        .collect::<Vec<_>>();
    attribute(&mut matchup_factors, start, l, 0.2);
    Matchup {
        interaction_pp: matchup_factors.iter().map(|v| v.delta_pp).sum(),
        ally_win_pct: tenths / 10.,
        enemy_win_pct: (1000. - tenths) / 10.,
        ally_comp,
        enemy_comp,
        matchup_factors,
        gameplan,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{combos::analyze_team, snapshot};
    use serde_json::{json, to_value};

    fn plan(db: &V, team: &[u64], bench: &[u64], enemy: &[u64]) -> V {
        to_value(analyze_team(
            db,
            "mayhem",
            team[0],
            &team[1..],
            bench,
            enemy,
        ))
        .unwrap()
    }
    #[test]
    fn roster_and_shrinkage() {
        let db = &snapshot()["db"];
        for champ in db["champ"].as_object().unwrap().values() {
            for mode in ["mayhem", "aram"] {
                let t = evaluate_team(db, mode, &[champ["id"].as_u64().unwrap()], 0., 0.);
                assert!(t.estimated_wr.is_finite() && t.factors.is_empty());
                assert_eq!(t.damage_split.ap_pct + t.damage_split.ad_pct, 100.);
            }
        }
        let c = json!({"mayhem":{"winRate":0.6,"games":200},"aram":{"winRate":0.6}});
        assert!((shrunk(&c, "mayhem") - 0.55).abs() < 1e-10);
        assert!((shrunk(&c, "aram") - 0.585).abs() < 1e-10);
        assert_eq!(shrunk(&V::Null, "aram"), 0.5);
        let t = evaluate_team(db, "aram", &[51, 21, 222, 22, 111], 0., 0.);
        assert!((t.damage_split.ad_pct - 89.89).abs() < 0.01);
        assert_eq!(t.capabilities.marksman, 4);
        assert_eq!(t.capabilities.hard_engage, 1);
    }
    #[test]
    fn five_marksmen_gain_a_lower_wr_tank() {
        let mut db = snapshot()["db"].clone();
        let team = [236, 51, 222, 21, 22];
        for id in team {
            db["champ"][id.to_string()]["mayhem"] = json!({"winRate":0.535,"games":100000});
        }
        db["champ"]["111"]["mayhem"] = json!({"winRate":0.505,"games":100000});
        let p = plan(&db, &team, &[111], &[]);
        let before = f(&p["teamComp"]["estimatedWr"]);
        let best = &p["benchRanking"][0];
        println!(
            "ADC: {before:.6} -> {} (+{} pp)",
            best["projectedTeamWr"], best["teamWrDeltaPp"]
        );
        assert!(before < 0.47);
        assert_eq!(p["bestId"], 111);
        assert_eq!(best["individualWr"], 0.505);
        assert_eq!(p["shouldSwap"], true);
        assert!(f(&best["teamWrDeltaPp"]) >= 5.);
        assert_eq!(
            f(&best["teamWrDeltaPp"]),
            (f(&best["projectedTeamWr"]) - before) * 100.
        );
    }
    #[test]
    fn demo_swap_matches_recalculated_team_and_uses_offline_details() {
        let seed = snapshot();
        let db = &seed["db"];
        let allies = [51, 22, 21, 236];
        let bench = [54, 57, 223, 69, 99];
        for id in bench {
            assert!(seed["details"][id.to_string()].is_object());
        }
        for mode in ["mayhem", "aram"] {
            let run = || analyze_team(db, mode, 222, &allies, &bench, &[]);
            let p = to_value(run()).unwrap();
            let best = &p["benchRanking"][0];
            let id = best["id"].as_u64().unwrap();
            let after = to_value(analyze_team(db, mode, id, &allies, &[222], &[])).unwrap();
            assert_eq!(p["shouldSwap"], true);
            assert_eq!(after["teamComp"]["estimatedWr"], best["projectedTeamWr"]);
            assert_eq!(after["teamComp"]["grade"], best["projectedGrade"]);
            let start = std::time::Instant::now();
            for _ in 0..100 {
                std::hint::black_box(run());
            }
            println!(
                "Demo {mode}: {} -> {} via {id}, mean {:?} per six-candidate plan",
                p["teamComp"]["estimatedWr"],
                best["projectedTeamWr"],
                start.elapsed() / 100
            );
        }
    }
    #[test]
    fn five_tanks_need_a_carry() {
        let db = &snapshot()["db"];
        let p = plan(db, &[12, 54, 111, 89, 32], &[222], &[]);
        let best = &p["benchRanking"][0];
        println!(
            "Tank: {} -> {} ({} pp)",
            p["teamComp"]["estimatedWr"], best["projectedTeamWr"], best["teamWrDeltaPp"]
        );
        assert_eq!(p["teamComp"]["capabilities"]["sustainedDps"], 0);
        assert!(p["teamComp"]["factors"].to_string().contains("全坦輔"));
        assert_eq!(p["bestId"], 222);
        assert_eq!(p["shouldSwap"], true);
        assert!(f(&best["teamWrDeltaPp"]) >= 5.);
    }
    #[test]
    fn matchup_is_antisymmetric_and_requires_complete_rosters() {
        let db = &snapshot()["db"];
        let a = [222, 54, 61, 157, 432];
        let b = [51, 22, 21, 5, 14];
        let p = plan(db, &a, &[], &b);
        let m = &p["matchup"];
        println!(
            "Demo matchup: {} / {} {} {}",
            m["allyWinPct"], m["enemyWinPct"], m["matchupFactors"], m["gameplan"]
        );
        assert_eq!(m["allyComp"], p["teamComp"]);
        assert!(m["matchupFactors"].to_string().contains("護甲前排"));
        for enemy in [
            &b[..4],
            &[51, 22, 21, 5, 0],
            &[51, 22, 21, 5, 5],
            &[51, 22, 21, 5, 54],
        ] {
            assert!(plan(db, &a, &[], enemy)["matchup"].is_null());
        }
        let mut ids = db["champ"]
            .as_object()
            .unwrap()
            .values()
            .map(|c| c["id"].as_u64().unwrap())
            .collect::<Vec<_>>();
        for _ in 0..ids.len() {
            let a = &ids[..5];
            let b = &ids[5..10];
            let m = &plan(db, a, &[], b)["matchup"];
            let rev = &plan(db, b, &[], a)["matchup"];
            assert_eq!(m["enemyWinPct"], rev["allyWinPct"]);
            assert_eq!(f(&m["allyWinPct"]) + f(&rev["allyWinPct"]), 100.);
            assert!((20.0..=80.0).contains(&f(&m["allyWinPct"])));
            assert!(!s(&m["gameplan"]).is_empty());
            ids.rotate_left(1);
        }
    }
    #[test]
    fn directional_counters_cover_both_resists_dive_shred_poke_and_peel() {
        let db = &snapshot()["db"];
        let team = |ids: &[u64]| evaluate_team(db, "mayhem", ids, 0., 0.);
        let adc = team(&[51, 22, 21, 236, 18]);
        let poke = team(&[99, 101, 115, 161, 910]);
        let tanks = team(&[54, 111, 516, 89, 12]);
        let sustain = team(&[16, 117, 222, 61, 99]);
        let has =
            |a: &Team, b: &Team, label: &str| edges(a, b).iter().any(|e| e.label.contains(label));
        assert!(has(&tanks, &adc, "護甲前排"));
        assert!(has(&tanks, &poke, "魔防前排"));
        assert!(has(&tanks, &poke, "強開／突進"));
        assert!(has(&tanks, &poke, "6 等後"));
        assert!(has(&tanks, &sustain, "欠切坦"));
        assert!(has(&team(&[67, 51, 21, 22, 236]), &tanks, "百分比切坦"));
        assert!(!has(&adc, &tanks, "百分比切坦"));
        assert!(has(&poke, &adc, "長手消耗"));
        assert!(has(&sustain, &adc, "高續航"));
    }
    #[test]
    fn equal_strength_without_factors() {
        let mut db = snapshot()["db"].clone();
        for id in [38, 800, 22, 7, 53] {
            db["champ"][id.to_string()]["mayhem"]["winRate"] = json!(0.53);
        }
        let t = evaluate_team(&db, "mayhem", &[38, 800, 22, 7, 53], 0., 0.);
        assert!(t.factors.is_empty());
        assert_eq!(t.comp_delta_pp, 0.);
        assert!(t.base_wr > t.naive_avg_wr);
    }
    #[test]
    fn partial_teams_and_combo_caps() {
        let db = &snapshot()["db"];
        let t = evaluate_team(db, "mayhem", &[51, 22, 21], 100., 100.);
        assert_eq!(
            t.factors
                .iter()
                .filter(|x| x.label.contains("無前排"))
                .count(),
            0
        );
        for (label, weight) in [
            ("純物傷", -0.26 * 0.6),
            ("技能連招", 0.14),
            ("技能排斥", -0.12),
        ] {
            let v = t.factors.iter().find(|x| x.label.contains(label)).unwrap();
            assert!((v.weight - weight).abs() < 1e-8);
            assert!(
                (t.factors.iter().map(|r| r.delta_pp).sum::<f64>() - t.comp_delta_pp).abs() < 1e-8
            );
        }
    }
}
