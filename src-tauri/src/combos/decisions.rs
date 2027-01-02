//! Advisory only. Live Client Data exposes items, not completed bindings,
//! transformations, Masterwork recipients or evolution choices.
use super::{Combo, Fight, TeamRequest, catalog, comp, spell};
use crate::data::{V, list, n, s};
use crate::i18n::tr;
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct AllyState {
    id: u64,
    owned: Vec<u64>,
    level: Option<u64>,
    kills: Option<u64>,
    deaths: Option<u64>,
    assists: Option<u64>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DecisionOption {
    key: String,
    champ_id: Option<u64>,
    label: String,
    grade: &'static str,
    score: f64,
    recommended: bool,
    avoid: bool,
    ready: Option<bool>,
    reason: String,
    combo_headline: Option<String>,
    combo_timing: Option<String>,
}

impl DecisionOption {
    fn choice(key: &str, label: &str, score: f64, reason: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            champ_id: None,
            label: label.into(),
            grade: if score >= 95. {
                "S+"
            } else if score >= 85. {
                "S"
            } else if score >= 70. {
                "A"
            } else {
                "B"
            },
            score,
            recommended: false,
            avoid: false,
            ready: None,
            reason: reason.into(),
            combo_headline: None,
            combo_timing: None,
        }
    }

    fn ally(c: &V, score: f64, reason: impl Into<String>) -> Self {
        let id = n(&c["id"]);
        Self {
            champ_id: Some(id),
            ..Self::choice(&id.to_string(), s(&c["name"]), score, reason)
        }
    }

    fn trap(c: &V, reason: &str) -> Self {
        Self {
            avoid: true,
            grade: tr("避雷"),
            ..Self::ally(c, 0., reason)
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MatchDecision {
    kind: &'static str,
    lock_badge: &'static str,
    title: String,
    subtitle: String,
    urgent: bool,
    hud_callout: Option<String>,
    options: Vec<DecisionOption>,
    warning: Option<String>,
}

impl MatchDecision {
    fn ranked(
        kind: &'static str,
        lock_badge: &'static str,
        title: &str,
        subtitle: impl Into<String>,
        mut options: Vec<DecisionOption>,
    ) -> Self {
        // Only Ornn provides readiness. Confirmed items beat missing telemetry.
        options.sort_by(|a, b| {
            (b.ready == Some(true))
                .cmp(&(a.ready == Some(true)))
                .then_with(|| b.score.total_cmp(&a.score))
        });
        if let Some(first) = options.first_mut() {
            first.recommended = !first.avoid;
        }
        Self {
            kind,
            lock_badge,
            title: title.into(),
            subtitle: subtitle.into(),
            options,
            urgent: false,
            hud_callout: None,
            warning: None,
        }
    }
    fn best(&self) -> Option<&DecisionOption> {
        self.options.first().filter(|o| o.recommended)
    }
}

impl TeamRequest {
    fn live(&self) -> bool {
        self.phase == "live"
    }
    fn before(&self, end: f64) -> bool {
        self.live() && self.time.is_some_and(|t| t >= 0. && t < end)
    }
}

const SAVE_SCORE: f64 = 45.;
const SAVE: &str = "保命／淨化控場用，勿把後排丟進敵陣";
pub(super) fn oath_score(id: u64, c: &V) -> f64 {
    let range = n(&c["range"]);
    match id {
        518 | 44 => 100.,
        32 | 12 | 85 | 526 | 72 => 97.,
        53 | 54 | 111 | 89 | 62 | 131 => 92.,
        _ if catalog::OATH.contains(&id) => 86.,
        _ if (1..=250).contains(&range) => {
            if super::traits(c)[2] {
                82.
            } else {
                74.
            }
        }
        _ if (251..450).contains(&range) => 61.,
        _ => SAVE_SCORE,
    }
}
fn oath(db: &V, req: &TeamRequest, allies: &[u64], combos: &[Combo]) -> MatchDecision {
    let sylas = req.my_id == 517;
    let mut warnings = Vec::new();
    let mut stolen = Fight {
        db,
        team: vec![517],
        combos: vec![],
        warnings: vec![],
    };
    let mut options = vec![];
    for &id in allies {
        let c = &db["champ"][id.to_string()];
        if id == 350 {
            options.push(DecisionOption::trap(
                c,
                tr("強烈避雷：附身下難觸發 W 雙標記，R 投出毫無坦度與團控"),
            ));
            continue;
        }
        // Data Dragon spells FiddleSticks as Fiddlesticks. The shipped
        // 16.24.1 snapshot therefore lacks his 480-unit base range.
        let range = c["range"].as_u64().unwrap_or(if id == 9 { 480 } else { 0 });
        let special = catalog::OATH.contains(&id);
        let score = oath_score(id, c);
        let reason = match (range, special) {
            (0, _) => tr(SAVE).into(),
            (1..=250, _) => crate::i18n::render(
                "貼身落點 {0}，撞擊後立即接控或追擊",
                &[format_args!("{}", range)],
            ),
            (450.., true) => crate::i18n::render(
                "回彈至 {0}，靠預開或遠距技能接戰",
                &[format_args!("{}", range)],
            ),
            (450.., false) => crate::i18n::render(
                "回彈至 {0}，{1}",
                &[format_args!("{}", range), format_args!("{}", tr(SAVE))],
            ),
            _ => crate::i18n::render("落點距離 {0}，先確認技能範圍", &[format_args!("{}", range)]),
        };
        let mut o = DecisionOption::ally(c, score, reason);
        let combo = if sylas && special {
            stolen.team.push(id);
            catalog::kalista(&mut stolen, 517, id);
            stolen.combos.last()
        } else {
            combos.iter().find(|x| x.family == "oath" && x.involves(id))
        };
        if let Some(combo) = combo {
            o.combo_headline = Some(combo.headline.clone());
            o.combo_timing = Some(combo.timing.clone());
        }
        let channel = match id {
            3 | 98 | 80 | 4 => Some(tr("R 引導中無法施放命運呼喚")),
            9 | 20 | 55 => Some(tr("R 引導中施放會延至引導結束才收回")),
            _ => None,
        };
        if let Some(note) = channel {
            warnings.push(format!("{} {note}", o.label));
        }
        options.push(o);
    }
    let (kind, title, item) = if sylas {
        (
            "sylas_spear",
            tr("偷取命運呼喚 · 誓約者"),
            tr("敵方有克黎思妲，3:00 前在商店以 0g 購買漆黑長矛（3600）結誓，才能使用偷來的 R"),
        )
    } else {
        (
            "kalista_oath",
            tr("漆黑長矛 · 誓約者綁定推薦"),
            tr("漆黑長矛（3599）僅在 3:00 前可花 0g 重購改綁"),
        )
    };
    let mut d = MatchDecision::ranked(
        kind,
        tr("3:00 後永久鎖定"),
        title,
        crate::i18n::render(
            "{0}。R 淨化並收納至多 {1}s，擊飛 1／1.5／2s，落點距最近命中者為搭檔基礎射程。",
            &[
                format_args!("{}", item),
                format_args!("{:.0}", spell("429R").hold_s),
            ],
        ),
        options,
    );
    let best = d.best();
    let save = best.is_some_and(|o| o.score == SAVE_SCORE);
    if save {
        warnings.insert(0, tr(SAVE).to_string());
    }
    if !warnings.is_empty() {
        d.warning = Some(warnings.join("；"));
    }
    if req.before(180.) {
        let held = req.owned.contains(&if sylas { 3600 } else { 3599 });
        d.urgent = sylas || held;
        let action = if sylas && !held {
            tr("0g 買矛結誓")
        } else if held {
            tr("立即結誓")
        } else {
            tr("可改綁")
        };
        let strategy = if save { tr("保命用") } else { "" };
        d.hud_callout = Some(match d.best() {
            Some(o) => crate::i18n::render(
                "3:00 前{0} · {1}{2}",
                &[
                    format_args!("{}", action),
                    format_args!("{}", o.label),
                    format_args!("{}", strategy),
                ],
            ),
            None => tr("3:00 前選誓約者 · 避開悠咪").into(),
        });
    }
    d
}

fn role(c: &V, role: &str) -> bool {
    list(&c["roles"]).iter().any(|v| v == role)
}
fn ornn(db: &V, req: &TeamRequest, allies: &[u64]) -> MatchDecision {
    let options = allies
        .iter()
        .map(|&id| {
            let c = &db["champ"][id.to_string()];
            let (mut score, why) = if role(c, "marksman")
                || s(&c["tags"]).contains("Hypercarry")
                || matches!(id, 13 | 45 | 69 | 136 | 268 | 887)
            {
                (93.0_f64, tr("後期核心，優先放大持續輸出"))
            } else if matches!(id, 11 | 24 | 75 | 114 | 157 | 200 | 777) {
                (87., tr("成長型鬥士，兼顧傷害與續戰"))
            } else if matches!(s(&c["roles"][0]), "mage" | "fighter" | "assassin") {
                (78., tr("升級主力裝備，補足團戰傷害"))
            } else {
                (62., tr("坦輔次順位，補強前排與保排"))
            };
            let mut reason = why.to_string();
            let ready = req
                .allies
                .iter()
                .find(|a| req.live() && a.id == id)
                .map(|a| {
                    // Keep inventory order. The first eligible slot wins.
                    let first = a
                        .owned
                        .iter()
                        .find(|id| crate::advisor::items::masterwork(**id))
                        .map(|id| &db["item"][id.to_string()]);
                    if let Some(item) = first {
                        reason = format!("{} · {why}", s(&item["name"]));
                    } else {
                        score -= 45.;
                    }
                    let lead = a.kills.unwrap_or(0) as f64 + a.assists.unwrap_or(0) as f64 * 0.3
                        - a.deaths.unwrap_or(0) as f64;
                    score += (lead + a.level.unwrap_or(0) as f64 * 0.1).clamp(-5., 7.);
                    first.is_some()
                });
            DecisionOption {
                ready,
                ..DecisionOption::ally(c, super::round(score), reason)
            }
        })
        .collect();
    let mut d = MatchDecision::ranked(
        "ornn_upgrade",
        tr("每人限一次 · 永久"),
        tr("活體鍛造 · 傑作升級順序"),
        tr(
            "Lv 14–17 每級一人，升級首件合資格傳說裝（+1,000g 屬性）。每次額外雙防與生命再增 4%，上限 30%。請跳過已升級者。",
        ),
        options,
    );
    if req.live() && matches!(req.level, Some(14..=17)) {
        d.urgent = true;
        d.hud_callout = Some(match d.best() {
            Some(o) if o.ready == Some(true) => crate::i18n::render(
                "優先鍛造 {0} · 跳過已升級者",
                &[format_args!("{}", o.label)],
            ),
            Some(o) if o.ready == Some(false) => {
                crate::i18n::render("{0} 待出傳說裝 · 留意鍛造", &[format_args!("{}", o.label)])
            }
            _ => tr("鍛造前確認首件傳說裝").into(),
        });
    }
    d
}

fn yuumi(db: &V, req: &TeamRequest, allies: &[u64]) -> MatchDecision {
    let options = allies
        .iter()
        .map(|&id| {
            let c = &db["champ"][id.to_string()];
            let tags = s(&c["tags"]);
            if tags.contains("Artillery") || matches!(id, 101 | 115 | 161 | 99) {
                return DecisionOption::trap(c, tr("遠程消耗少普攻，難觸發摯友命中特效"));
            }
            let (score, why) = if matches!(id, 10 | 11 | 29 | 67 | 96 | 145 | 222 | 221 | 523 | 895)
                || tags.contains("Hypercarry") && tags.contains("Auto-attack")
            {
                (98., tr("攻速核心，普攻頻繁觸發命中治療與額外魔傷"))
            } else if matches!(id, 23 | 24 | 39 | 157 | 200 | 236 | 360 | 777)
                || tags.contains("Diver")
            {
                (90., tr("突進核心，護盾加速進場，R 跟進續戰"))
            } else if role(c, "marksman") || tags.contains("Auto-attack") {
                (83., tr("普攻輸出，善用攻速增益與命中治療"))
            } else {
                (55., tr("普攻收益有限，優先附身持續輸出核心"))
            };
            DecisionOption::ally(c, score, why)
        })
        .collect();
    let mut d = MatchDecision::ranked(
        "yuumi_best_friend",
        tr("摯友長駐綁定"),
        tr("貓咪摯友 · 第一波兵就附身"),
        tr(
            "附身時搭檔擊殺英雄或小兵會永久累積友誼，最高者成為摯友，後期難改。W 命中治療、E 加攻速、Q 附加命中魔傷，R 用游標導引治療波。",
        ),
        options,
    );
    if d.options.iter().any(|o| o.avoid) {
        d.warning = Some(tr("避開少普攻的砲台法師，別把第一波友誼疊錯人。").into())
    }
    if req.before(120.) {
        d.hud_callout = Some(d.best().map_or_else(
            || tr("第一波兵優先找普攻核心").into(),
            |o| crate::i18n::render("第一波兵附身 {0} · 疊摯友", &[format_args!("{}", o.label)]),
        ));
    }
    d
}

#[derive(Clone, Copy)]
struct Opposition {
    heavy: usize,
    targeted: bool,
}
fn opposition(db: &V, req: &TeamRequest) -> Option<Opposition> {
    let ids = &req.enemies;
    if ids.len() != 5
        || ids
            .iter()
            .enumerate()
            .any(|(i, id)| ids[..i].contains(id) || !db["champ"][id.to_string()].is_object())
    {
        return None;
    }
    let heavy = ids
        .iter()
        .filter(|id| {
            let c = &db["champ"][id.to_string()];
            matches!(n(&c["range"]), 1..=300)
                || role(c, "tank")
                || role(c, "fighter")
                || s(&c["tags"]).contains("Juggernaut")
        })
        .count();
    Some(Opposition {
        heavy,
        targeted: ids
            .iter()
            .any(|id| matches!(id, 1 | 4 | 9 | 13 | 33 | 57 | 80 | 90 | 111 | 127 | 254)),
    })
}
fn kayn(req: &TeamRequest, enemy: Option<Opposition>, front: usize) -> MatchDecision {
    let (red, blue, context) = if let Some(e) = enemy {
        let shift = (e.heavy as f64 - 2.5) * 8. + if front == 0 { 9. } else { 0. };
        (
            80. + shift.min(20.),
            80. - shift,
            crate::i18n::render(
                "敵方近戰／坦鬥 {0}，遠程脆皮 {1}，我方前排 {2}。",
                &[
                    format_args!("{}", e.heavy),
                    format_args!("{}", 5 - e.heavy),
                    format_args!("{}", front),
                ],
            ),
        )
    } else {
        (80., 80., tr("等待敵方五人名單，先看變身條件。").to_string())
    };
    let mut d = MatchDecision::ranked(
        "kayn_form",
        tr("全場永久變身"),
        tr("冥血鐮刀 · 變身方向"),
        crate::i18n::render(
            "{0}傷害近戰收紅魂，打遠程收藍魂。回基地選定後無法改變。",
            &[format_args!("{}", context)],
        ),
        vec![
            DecisionOption::choice(
                "rhaast",
                tr("紅凱 · 冥血族裔"),
                red,
                tr("近戰坦鬥多或己方缺前排，走鬥士續戰，擊飛護後排"),
            ),
            DecisionOption::choice(
                "shadow_assassin",
                tr("藍凱 · 暗影刺客"),
                blue,
                tr("遠程脆皮多且有隊友開戰，走穿甲消耗，側翼切後排"),
            ),
        ],
    );
    if enemy.is_none() {
        d.options[0].recommended = false;
    }
    if req.before(600.) && matches!(req.level, Some(1..=10)) {
        d.hud_callout = Some(
            match d.best().map(|o| o.key.as_str()) {
                Some("rhaast") => tr("紅凱 · 打近戰收紅魂，鬥士續戰"),
                Some(_) => tr("藍凱 · 打遠程收藍魂，穿甲消耗"),
                None => tr("打近戰收紅魂 · 打遠程收藍魂"),
            }
            .into(),
        );
    }
    d
}
fn khazix(req: &TeamRequest, enemy: Option<Opposition>) -> MatchDecision {
    let (second, third, why) = match enemy {
        Some(e) if e.heavy >= 4 => ("R", "Q", tr("近戰突進密集，先隱身拉扯，落單才用 Q 反打")),
        Some(e) if e.targeted || e.heavy >= 2 => (
            "R",
            "E",
            tr("有指定控制或纏鬥多，先隱身避開鎖定，再跳躍收割"),
        ),
        _ => ("E", "R", tr("遠程脆皮多時，跳躍重置追擊，再靠隱身撤出")),
    };
    let w = spell("121W");
    let mut d = MatchDecision::ranked(
        "khazix_evolve",
        tr("永久不可逆進化"),
        tr("虛空突襲 · 四選三"),
        crate::i18n::render(
            "Lv 6／11／16 各選一次。ARAM 先進化 W，三叉群緩 {0}%，孤立 {1}%。",
            &[
                format_args!("{}", w.slow_pct),
                format_args!("{}", w.isolated_pct),
            ],
        ),
        vec![DecisionOption::choice(
            &format!("W-{second}-{third}"),
            &format!("Lv6 W → Lv11 {second} → Lv16 {third}"),
            95.,
            why,
        )],
    );
    d.warning = Some(tr("別盲選 Lv 6 Q：單線 5v5 敵人常貼隊友與兵線，難觸發孤立。").into());
    if req.live() && (req.before(45.) || matches!(req.level, Some(6 | 11 | 16))) {
        d.urgent = matches!(req.level, Some(6 | 11 | 16));
        d.hud_callout = Some(crate::i18n::render(
            "進化 · 6 W → 11 {0} → 16 {1}",
            &[format_args!("{}", second), format_args!("{}", third)],
        ));
    }
    d
}

pub(super) fn advise(
    db: &V,
    req: &TeamRequest,
    allies: &[u64],
    team: Option<&comp::Team>,
    combos: &[Combo],
) -> Vec<MatchDecision> {
    let Some(team) = team else { return vec![] };
    vec![match req.my_id {
        429 => oath(db, req, allies, combos),
        517 if req.enemies.contains(&429) => oath(db, req, allies, combos),
        516 => ornn(db, req, allies),
        350 => yuumi(db, req, allies),
        141 => kayn(req, opposition(db, req), team.frontline()),
        121 => khazix(req, opposition(db, req)),
        _ => return vec![],
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{combos::plan_match, snapshot};
    use serde_json::{from_value, json, to_value};

    fn request(id: u64) -> TeamRequest {
        TeamRequest {
            my_id: id,
            mode: "aram".into(),
            phase: "live".into(),
            time: Some(1.),
            level: Some(3),
            team: vec![32, 518, 350, 53],
            enemies: vec![429, 22, 51, 99, 115],
            ..Default::default()
        }
    }
    fn decide(req: &TeamRequest) -> MatchDecision {
        let mut p = plan_match(&snapshot()["db"], req);
        assert_eq!(p.decisions.len(), 1);
        p.decisions.pop().unwrap()
    }
    #[test]
    fn old_request_and_unrelated_champions_are_quiet() {
        let db = &snapshot()["db"];
        let old: TeamRequest = from_value(json!({"mode":"aram","myId":429,"team":[32]})).unwrap();
        let d = to_value(decide(&old)).unwrap();
        assert!(d["hudCallout"].is_null());
        assert_eq!(d["options"][0]["champId"], 32);
        assert!(d["options"][0]["comboTiming"].is_string());
        for c in db["champ"].as_object().unwrap().values() {
            let id = n(&c["id"]);
            if !matches!(id, 429 | 517 | 516 | 350 | 141 | 121) {
                assert!(plan_match(db, &request(id)).decisions.is_empty());
            }
        }
    }
    #[test]
    fn oath_matches_catalog_and_only_one_binding_counts() {
        let p = plan_match(&snapshot()["db"], &request(429));
        let d = &p.decisions[0];
        assert_eq!(d.best().unwrap().champ_id, Some(518));
        assert!(
            d.best()
                .unwrap()
                .combo_timing
                .as_ref()
                .unwrap()
                .contains("T-1.25s")
        );
        let trap = d.options.last().unwrap();
        assert!(trap.avoid && !trap.recommended && trap.champ_id == Some(350));
        assert!(trap.reason.contains("雙標記") && trap.combo_headline.is_none());
        assert!(
            p.anti_warnings
                .iter()
                .any(|w| w.family == "oath-anti" && w.penalty == 0.5)
        );
        for o in &d.options[..3] {
            let c = p
                .active_combos
                .iter()
                .find(|c| c.family == "oath" && c.involves(o.champ_id.unwrap()))
                .unwrap();
            assert_eq!(o.combo_headline.as_ref(), Some(&c.headline));
            assert_eq!(o.combo_timing.as_ref(), Some(&c.timing));
        }
        assert_eq!(
            super::super::compatible(&p.active_combos)
                .filter(|c| c.family == "oath")
                .count(),
            1
        );
        let mut r = request(429);
        r.team = vec![350];
        assert!(decide(&r).best().is_none());
    }
    #[test]
    fn all_oath_partners_have_execution_cues_for_both_casters() {
        assert_eq!(catalog::OATH.len(), 25);
        for id in [429, 517] {
            let mut r = request(id);
            for &partner in catalog::OATH {
                r.team = vec![partner];
                let d = decide(&r);
                let o = d.best().unwrap();
                let headline = o.combo_headline.as_ref().unwrap();
                let timing = o.combo_timing.as_ref().unwrap();
                assert!(headline.contains(&o.label) && timing.contains("T+0.00s"));
                if id == 517 {
                    assert!(headline.contains("偷取") && !headline.contains("克黎思妲"));
                }
                match partner {
                    32 => assert!(timing.contains("T+0.60s") && timing.contains("2.35s")),
                    44 => assert!(timing.contains("T-1.50s") && timing.contains("不可指定")),
                    53 => {
                        assert!(headline.ends_with("E 命中 → R → Q"));
                        assert!(timing.contains("原位") && !timing.contains("跨屏"));
                    }
                    _ => {}
                }
            }
        }
    }
    #[test]
    fn range_fallback_and_channel_guards() {
        let mut r = request(429);
        r.team = vec![51, 222, 99, 115];
        let d = decide(&r);
        assert_eq!(d.warning.as_deref(), Some(SAVE));
        assert!(d.options.iter().all(|o| o.reason.contains(SAVE)));
        assert!(d.best().unwrap().reason.contains("650"));
        r.team[3] = 11;
        assert_eq!(decide(&r).best().unwrap().champ_id, Some(11));
        for (id, phrase) in [
            (3, "無法"),
            (98, "無法"),
            (80, "無法"),
            (4, "無法"),
            (9, "延至"),
            (20, "延至"),
            (55, "延至"),
        ] {
            r.team = vec![id];
            let d = decide(&r);
            assert!(d.warning.unwrap().contains(phrase));
            if id == 9 {
                assert!(d.options[0].reason.contains("480"));
            }
        }
    }
    #[test]
    fn spear_ownership_and_enemy_condition() {
        let mut k = request(429);
        let d = decide(&k);
        assert!(!d.urgent && d.hud_callout.unwrap().contains("可改綁"));
        k.owned.push(3599);
        assert!(decide(&k).urgent);
        let mut r = request(517);
        let d = decide(&r);
        assert!(d.urgent && d.subtitle.contains("3600") && d.hud_callout.unwrap().contains("0g"));
        r.owned.push(3600);
        assert!(!decide(&r).hud_callout.unwrap().contains("買矛"));
        r.enemies.clear();
        assert!(plan_match(&snapshot()["db"], &r).decisions.is_empty());
    }
    #[test]
    fn ornn_orders_by_readiness_then_scaling_and_scores() {
        let mut r = request(516);
        r.level = Some(14);
        r.team = vec![222, 22, 32, 16];
        assert!(decide(&r).options.iter().all(|o| o.ready.is_none()));
        r.allies = from_value(json!([
            {"id":222,"owned":[3006,1037],"kills":8},
            {"id":22,"owned":[1001,3031,3089],"kills":1},
            {"id":32,"owned":[3084],"kills":10},
            {"id":16,"owned":[],"level":null,"deaths":null}
        ]))
        .unwrap();
        let d = decide(&r);
        assert_eq!(
            d.options
                .iter()
                .map(|o| o.champ_id.unwrap())
                .collect::<Vec<_>>(),
            [22, 32, 222, 16]
        );
        assert_eq!(d.best().unwrap().ready, Some(true));
        assert!(
            d.best()
                .unwrap()
                .reason
                .contains(s(&snapshot()["db"]["item"]["3031"]["name"]))
        );
        assert_eq!(d.options[2].ready, Some(false));
        assert!(d.hud_callout.unwrap().contains("艾希"));
        r.allies[0].owned = vec![3031];
        assert_eq!(decide(&r).best().unwrap().champ_id, Some(222));
        for id in [3003, 3004, 3119, 2526, 3006, 3184, 1038, 2003, 226668] {
            assert!(!crate::advisor::items::masterwork(id));
        }
        for id in [3040, 3042, 3121, 2530, 3031] {
            assert!(crate::advisor::items::masterwork(id));
        }
        r.team = vec![222, 99];
        r.allies = from_value(json!([{"id":222,"owned":[3004]},{"id":99,"owned":[3089]}])).unwrap();
        assert_eq!(decide(&r).best().unwrap().champ_id, Some(99));
        r.allies[0].owned = vec![3004, 3031, 3089];
        assert!(
            decide(&r)
                .best()
                .unwrap()
                .reason
                .contains(s(&snapshot()["db"]["item"]["3031"]["name"]))
        );
    }
    #[test]
    fn kayn_waits_for_five_and_accounts_for_missing_frontline() {
        let mut r = request(141);
        assert_eq!(decide(&r).best().unwrap().key, "shadow_assassin");
        r.enemies = vec![32, 54, 89, 72, 516];
        assert_eq!(decide(&r).best().unwrap().key, "rhaast");
        r.enemies = vec![54, 89, 22, 51, 115];
        assert_eq!(decide(&r).best().unwrap().key, "shadow_assassin");
        r.team = vec![222, 101, 99, 16];
        assert_eq!(decide(&r).best().unwrap().key, "rhaast");
        r.enemies.pop();
        assert!(decide(&r).best().is_none());
    }
    #[test]
    fn yuumi_values_on_hit_and_dive_over_artillery() {
        let mut r = request(350);
        r.team = vec![96, 39, 101, 99];
        let d = decide(&r);
        assert_eq!(d.best().unwrap().champ_id, Some(96));
        assert_eq!(d.options[1].champ_id, Some(39));
        assert!(d.options[2..].iter().all(|o| o.avoid));
        r.team = vec![101, 99, 115, 161];
        assert!(decide(&r).best().is_none());
    }
    #[test]
    fn khazix_does_not_assume_isolation() {
        let mut r = request(121);
        for (enemies, order) in [
            (vec![], "W-E-R"),
            (vec![51, 22, 115, 222, 99], "W-E-R"),
            (vec![51, 22, 115, 222, 90], "W-R-E"),
            (vec![32, 54, 89, 72, 516], "W-R-Q"),
        ] {
            r.enemies = enemies;
            let d = decide(&r);
            assert_eq!(d.best().unwrap().key, order);
            assert!(d.warning.unwrap().contains("孤立"));
            assert!(d.subtitle.contains("40%") && d.subtitle.contains("60%"));
        }
    }
    #[test]
    fn reminders_expire_at_exact_time_and_level_boundaries() {
        for id in [429, 517, 516, 350, 141, 121] {
            let mut r = request(id);
            for phase in ["loading", "select"] {
                r.phase = phase.into();
                r.level = Some(14);
                assert!(decide(&r).hud_callout.is_none());
            }
            r.phase = "live".into();
            for level in [3, 6, 7, 10, 11, 12, 13, 14, 15, 16, 17, 18] {
                r.level = Some(level);
                for t in [0., 44.99, 45., 119.99, 120., 179.99, 180., 599.99, 600.] {
                    r.time = Some(t);
                    let d = decide(&r);
                    let expected = match id {
                        429 | 517 => t < 180.,
                        516 => (14..=17).contains(&level),
                        350 => t < 120.,
                        141 => level < 11 && t < 600.,
                        _ => t < 45. || matches!(level, 6 | 11 | 16),
                    };
                    assert_eq!(d.hud_callout.is_some(), expected, "{id} {level} {t}");
                    assert!(!d.urgent || expected);
                    assert!(d.hud_callout.is_none_or(|h| h.chars().count() <= 34));
                    assert!(d.options.iter().all(|o| (0. ..=100.).contains(&o.score)));
                }
            }
        }
    }
}
