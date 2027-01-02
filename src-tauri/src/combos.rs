//! Offline team planner. T=0 is the named setup event, usually the hit,
//! not the start of travel. A plan is advice, never a game action.
use crate::i18n::tr;
mod catalog;
pub(crate) mod decisions;
use crate::comp;
use crate::data::{V, list, s};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::OnceLock};

#[derive(Default, Deserialize)]
#[serde(default)]
struct Spell {
    cast_s: f64,
    delay_s: f64,
    arm_s: f64,
    duration_s: f64,
    max_s: f64,
    rank_one_max_s: f64,
    impact_s: f64,
    stun_s: f64,
    hold_s: f64,
    pull_s: f64,
    cooldown_s: f64,
    speed: f64,
    leash_units: u32,
    slow_pct: u32,
    isolated_pct: u32,
}
impl Spell {
    fn lead(&self) -> f64 {
        // Some templates give total time from button press including the cast.
        if self.impact_s > 0. {
            self.impact_s
        } else {
            self.cast_s + self.delay_s + self.arm_s
        }
    }
}
fn spell(key: &str) -> &'static Spell {
    static SPELLS: OnceLock<HashMap<String, Spell>> = OnceLock::new();
    &SPELLS.get_or_init(|| {
        serde_json::from_str(include_str!("combos/spells.json")).expect("verified spell data")
    })[key]
}

// A cue can precede the cast, and a cast can precede the effect. A spell's
// later phases retain their relative timing even in the simultaneous baseline.
#[derive(Clone, Copy, Debug)]
struct Effect {
    impact: f64,
    offset: f64,
    duration: f64,
}
impl Effect {
    fn at(impact: f64, duration: f64) -> Self {
        Self {
            impact,
            offset: 0.,
            duration,
        }
    }
    fn phase(mut self, offset: f64) -> Self {
        self.offset = offset;
        self
    }
}
fn union_s(effects: &[Effect], simultaneous: bool) -> f64 {
    let mut intervals = effects
        .iter()
        .filter(|e| e.duration > 0.)
        .map(|e| {
            let start = e.offset + if simultaneous { 0. } else { e.impact };
            (start, start + e.duration)
        })
        .collect::<Vec<_>>();
    intervals.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut end = f64::NEG_INFINITY;
    let mut total = 0.;
    for (left, right) in intervals {
        total += (right - left.max(end)).max(0.);
        end = end.max(right);
    }
    total
}
fn cast_cue(window: f64, lead: f64, margin: f64) -> f64 {
    (window - lead - margin).max(0.)
}
fn solve_channel_coverage(lockdown_s: f64, channel_s: f64) -> f64 {
    if channel_s <= 0.0 {
        return 0.0;
    }
    (lockdown_s / channel_s * 100.0).clamp(0.0, 100.0)
}
fn solve_precast_lead(delay_s: f64, engage_travel_s: f64) -> f64 {
    engage_travel_s - delay_s
}
fn round(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}
fn stamp(t: f64) -> String {
    let t = round(t);
    format!("T{:+.2}s", if t == 0. { 0. } else { t })
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Step {
    #[serde(skip)]
    time: f64,
    at: String,
    champ_id: u64,
    cc_types: Vec<catalog::Control>,
    transient_airborne_s: Option<f64>,
    timestamp_kind: &'static str,
    skill: &'static str,
    note: String,
}
fn step(time: f64, champ_id: u64, skill: &'static str, note: impl Into<String>) -> Step {
    Step {
        time,
        at: stamp(time),
        champ_id,
        skill,
        cc_types: catalog::typed(champ_id, skill),
        transient_airborne_s: (champ_id == 412 && skill == "Q").then_some(0.4),
        timestamp_kind: if time < 0. {
            "cast"
        } else if time == 0. {
            "setup"
        } else {
            "cue"
        },
        note: note.into(),
    }
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Combo {
    family: &'static str,
    headline: String,
    steps: Vec<Step>,
    timing: String,
    #[serde(skip)]
    effects: Vec<Effect>,
    total_cc_s: f64,
    breaker_at: Option<f64>,
    gain_s: f64,
    coverage_pct: Option<f64>,
    reliability: f64,
    weight: f64,
}
impl Combo {
    fn involves(&self, id: u64) -> bool {
        self.steps.iter().any(|x| x.champ_id == id)
    }
    fn value(&self) -> f64 {
        self.weight * self.reliability
    }
    // Favor actual extension and channel alignment when choosing the execution
    // strip. Composition scoring deliberately uses only the mechanical weights.
    fn execution_value(&self) -> f64 {
        self.value()
            + self.reliability * (self.gain_s * 2.0 + self.coverage_pct.unwrap_or_default() / 50.0)
    }
    fn cc(&mut self, effects: &[Effect]) {
        let total = union_s(effects, false);
        self.total_cc_s = round(total);
        self.gain_s = round((total - union_s(effects, true)).max(0.));
        self.effects = effects.to_vec();
    }
}
#[derive(Clone, Serialize)]
struct Warning {
    family: &'static str,
    ids: [u64; 2],
    note: String,
    penalty: f64,
}

struct Fight<'a> {
    db: &'a V,
    team: Vec<u64>,
    combos: Vec<Combo>,
    warnings: Vec<Warning>,
}
impl Fight<'_> {
    fn has(&self, id: u64) -> bool {
        self.team.contains(&id)
    }
    fn name(&self, id: u64) -> &str {
        s(&self.db["champ"][id.to_string()]["name"])
    }
    fn add(
        &mut self,
        family: &'static str,
        weight: f64,
        reliability: f64,
        timing: impl Into<String>,
        mut steps: Vec<Step>,
    ) -> &mut Combo {
        // A candidate is a complete, compatible sequence. Do not concatenate
        // independent pair scores (which could reuse a spell or a target).
        debug_assert!((2..=4).contains(&steps.len()));
        debug_assert!(steps.iter().enumerate().all(|(i, x)| {
            self.has(x.champ_id)
                && !steps[..i]
                    .iter()
                    .any(|y| y.champ_id == x.champ_id && y.skill == x.skill)
        }));
        steps.sort_by(|a, b| a.time.total_cmp(&b.time));
        let headline = steps
            .iter()
            .map(|x| format!("{} {}", self.name(x.champ_id), x.skill))
            .collect::<Vec<_>>()
            .join(" → ");
        self.combos.push(Combo {
            family,
            headline,
            steps,
            timing: timing.into(),
            breaker_at: None,
            effects: Vec::new(),
            total_cc_s: 0.,
            gain_s: 0.,
            coverage_pct: None,
            weight,
            reliability,
        });
        self.combos.last_mut().unwrap()
    }
    fn warn(&mut self, family: &'static str, ids: [u64; 2], penalty: f64, note: impl Into<String>) {
        self.warnings.push(Warning {
            family,
            ids,
            penalty,
            note: note.into(),
        });
    }
}

#[derive(Serialize)]
struct Breakdown {
    base: f64,
    comp: f64,
    combo: f64,
    anti: f64,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Ranking {
    projected_team_wr: f64,
    team_wr_delta_pp: f64,
    individual_wr: f64,
    projected_grade: &'static str,
    id: u64,
    total_score: f64,
    delta_vs_current: f64,
    breakdown: Breakdown,
    reasons: Vec<&'static str>,
    combos: Vec<Combo>,
    warnings: Vec<Warning>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeamPlan {
    decisions: Vec<decisions::MatchDecision>,
    team_comp: Option<comp::Team>,
    matchup: Option<comp::Matchup>,
    timeline: Option<Combo>,
    active_combos: Vec<Combo>,
    anti_warnings: Vec<Warning>,
    bench_ranking: Vec<Ranking>,
    best_id: u64,
    should_swap: bool,
}

fn traits(champ: &V) -> [bool; 6] {
    let id = champ["id"].as_u64().unwrap_or_default();
    let tags = s(&champ["tags"]);
    let has = |words: &[&str]| words.iter().any(|word| tags.contains(word));
    let ap = crate::data::damage_profile(champ) == "Magic"
        || (s(&champ["damage"]).is_empty() && champ["roles"][0] == "mage");
    [
        ap,
        !ap && crate::data::damage_profile(champ) != "Mixed",
        list(&champ["roles"]).iter().any(|r| r == "tank")
            || has(&["Juggernaut", "Warden", "Vanguard"]),
        has(&["Initiator", "Vanguard", "Diver"]),
        has(&["Long Range", "Artillery", "Poke"]) || matches!(id, 22 | 81 | 51 | 110 | 126),
        has(&["Enchanter", "Ally Healing"])
            || matches!(id, 16 | 37 | 267 | 350 | 40 | 235 | 44 | 902),
    ]
}

fn composition(db: &V, allies: &[u64], candidate: &V) -> Vec<&'static str> {
    let mut counts = [0; 6];
    for id in allies {
        for (i, has) in traits(&db["champ"][id.to_string()]).iter().enumerate() {
            counts[i] += i32::from(*has);
        }
    }

    let mut reasons = vec![];
    for (i, has) in traits(candidate).iter().enumerate() {
        if *has && counts[i] == 0 {
            reasons.push(
                [
                    tr("補法傷"),
                    tr("補物傷"),
                    tr("補前排"),
                    tr("補開戰"),
                    tr("補消耗"),
                    tr("補回復"),
                ][i],
            );
        }
        if *has && i < 2 && counts[i] + i32::from(*has) >= 4 {
            reasons.push([tr("法傷過多"), tr("物傷過多")][i]);
        }
    }
    reasons
}
fn combo_score(values: impl Iterator<Item = f64>) -> f64 {
    let mut v: Vec<_> = values.collect();
    v.sort_by(|a, b| b.total_cmp(a));
    round(
        v.into_iter()
            .zip([1., 0.55, 0.25, 0.10])
            .map(|(v, m)| v * m)
            .sum::<f64>()
            .min(22.),
    )
}

// A team gets credit for one Oathsworn. Keep every alternative available
// for the decision list, but use only the top pairing in the projected score.
fn compatible(combos: &[Combo]) -> impl Iterator<Item = &Combo> + Clone {
    let mut bound = false;
    combos
        .iter()
        .filter(move |c| c.family != "oath" || !std::mem::replace(&mut bound, true))
}

// Merge overlaps before integrating the trailing seven seconds. Concurrent
// disables never count twice. Stop the executable chain on the first cleanse.
fn apply_breaker(c: &mut Combo) {
    if c.total_cc_s < 5. {
        return;
    }
    let mut segments = Vec::<(f64, f64)>::new();
    let mut starts = c
        .effects
        .iter()
        .map(|e| (e.impact + e.offset, e.duration))
        .collect::<Vec<_>>();
    starts.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (t, len) in starts {
        if let Some(last) = segments.last_mut()
            && last.1 >= t
        {
            last.1 = last.1.max(t + len);
        } else {
            segments.push((t, t + len));
        }
    }
    let mut previous = 0.;
    for &(a, b) in &segments {
        let exposure = |t: f64| {
            segments
                .iter()
                .map(|(l, r)| (r.min(t) - l.max(t - 7.)).max(0.))
                .sum::<f64>()
        };
        if exposure(b) >= 5. - 1e-9 {
            let (mut lo, mut hi) = (a, b);
            for _ in 0..42 {
                let mid = (lo + hi) / 2.;
                if exposure(mid) >= 5. - 1e-9 {
                    hi = mid
                } else {
                    lo = mid
                }
            }
            c.breaker_at = Some(round(hi));
            c.total_cc_s = round(previous + hi - a);
            c.gain_s = round((c.total_cc_s - union_s(&c.effects, true)).max(0.));
            c.timing = format!(
                "{} · {}",
                stamp(hi),
                tr("連控解除 · 免控 3 秒，韌性疊加 3.25 秒")
            );
            c.steps.retain(|step| step.time < hi);
            return;
        }
        previous += b - a;
    }
}
fn evaluate_roster<'a>(db: &'a V, mode: &str, mut team: Vec<u64>) -> (Fight<'a>, comp::Team) {
    team.sort_unstable();
    let mut fight = Fight {
        db,
        team,
        combos: vec![],
        warnings: vec![],
    };
    catalog::evaluate(&mut fight);
    if mode == "mayhem" {
        for c in &mut fight.combos {
            apply_breaker(c);
        }
    }
    fight.combos.sort_by(|a, b| b.value().total_cmp(&a.value()));
    let combo = combo_score(compatible(&fight.combos).map(Combo::value));
    let anti = fight.warnings.iter().map(|w| w.penalty).sum();
    let projection = comp::evaluate_team(db, mode, &fight.team, combo, anti);
    (fight, projection)
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct TeamRequest {
    locale: Option<String>,
    mode: String,
    my_id: u64,
    team: Vec<u64>,
    bench: Vec<u64>,
    enemies: Vec<u64>,
    phase: String,
    allies: Vec<decisions::AllyState>,
    time: Option<f64>,
    level: Option<u64>,
    owned: Vec<u64>,
}

#[cfg(test)]
pub(crate) fn analyze_team(
    db: &V,
    mode: &str,
    my_id: u64,
    team_ids: &[u64],
    bench_ids: &[u64],
    enemies: &[u64],
) -> TeamPlan {
    plan_match(
        db,
        &TeamRequest {
            mode: mode.into(),
            my_id,
            team: team_ids.to_vec(),
            bench: bench_ids.to_vec(),
            enemies: enemies.to_vec(),
            ..Default::default()
        },
    )
}

pub(crate) fn plan_match(db: &V, request: &TeamRequest) -> TeamPlan {
    let locale = crate::i18n::Locale::parse(request.locale.as_deref().unwrap_or(s(&db["locale"])));
    locale.run(|| {
        if locale != crate::i18n::Locale::parse(s(&db["locale"])) {
            let mut translated = db.clone();
            crate::data::localize(&mut translated, locale);
            plan_local(&translated, request)
        } else {
            plan_local(db, request)
        }
    })
}
fn plan_local(db: &V, request: &TeamRequest) -> TeamPlan {
    let (mode, my_id, team_ids, bench_ids, enemies) = (
        request.mode.as_str(),
        request.my_id,
        &request.team,
        &request.bench,
        &request.enemies,
    );
    let known = |id: &u64| *id > 0 && db["champ"][id.to_string()].is_object();
    let mut allies: Vec<_> = team_ids
        .iter()
        .copied()
        .filter(known)
        .filter(|id| *id != my_id)
        .collect();
    allies.sort_unstable();
    allies.dedup();
    allies.truncate(4);
    let mut team_comp = None;
    let mut active_combos = vec![];
    let mut anti_warnings = vec![];
    let mut bench_ranking: Vec<Ranking> = vec![];
    for id in std::iter::once(my_id)
        .chain(bench_ids.iter().copied())
        .filter(known)
    {
        if allies.contains(&id) || bench_ranking.iter().any(|r| r.id == id) {
            continue;
        }
        let mut team = allies.clone();
        team.push(id);
        let (fight, projection) = evaluate_roster(db, mode, team);
        let candidate = &db["champ"][id.to_string()];
        let reasons = composition(db, &allies, candidate);
        let unlocked = compatible(&fight.combos).filter(|x| x.involves(id));
        let base = 100. * (projection.base_wr - 0.5);
        let combo = projection.synergy_pp;
        let anti = projection.risk_pp;
        let comp = projection.comp_delta_pp - combo + anti;
        let total_score = 100. * projection.estimated_wr;
        bench_ranking.push(Ranking {
            projected_team_wr: projection.estimated_wr,
            team_wr_delta_pp: 0.,
            individual_wr: comp::individual_wr(candidate, mode),
            projected_grade: projection.grade,
            id,
            total_score,
            delta_vs_current: 0.,
            breakdown: Breakdown {
                base,
                comp,
                combo,
                anti,
            },
            reasons,
            combos: unlocked.take(2).cloned().collect(),
            warnings: fight.warnings.clone(),
        });
        if id == my_id {
            team_comp = Some(projection);
            active_combos = fight.combos;
            anti_warnings = fight.warnings;
        }
    }
    let current = bench_ranking
        .iter()
        .find(|r| r.id == my_id)
        .map(|r| r.total_score);
    // Keep the incumbent when projections tie.
    bench_ranking.sort_by(|a, b| {
        b.projected_team_wr
            .total_cmp(&a.projected_team_wr)
            .then_with(|| (b.id == my_id).cmp(&(a.id == my_id)))
            .then_with(|| a.id.cmp(&b.id))
    });
    for r in &mut bench_ranking {
        if let Some(t) = &team_comp {
            r.team_wr_delta_pp = (r.projected_team_wr - t.estimated_wr) * 100.;
        }
        r.delta_vs_current = round(r.total_score - current.unwrap_or(r.total_score));
    }
    let best_id = bench_ranking.first().map_or(my_id, |r| r.id);
    let should_swap = best_id != my_id
        && bench_ranking
            .first()
            .is_some_and(|r| r.team_wr_delta_pp >= 1.5);
    let timeline = compatible(&active_combos)
        .max_by(|a, b| a.execution_value().total_cmp(&b.execution_value()))
        .cloned();
    let matchup = team_comp.as_ref().and_then(|ours| {
        if allies.len() != 4
            || enemies.len() != 5
            || enemies.iter().enumerate().any(|(i, id)| {
                !known(id) || enemies[..i].contains(id) || allies.contains(id) || *id == my_id
            })
        {
            return None;
        }
        let (_, theirs) = evaluate_roster(db, mode, enemies.to_vec());
        Some(comp::evaluate_matchup(ours.clone(), theirs))
    });
    TeamPlan {
        decisions: decisions::advise(db, request, &allies, team_comp.as_ref(), &active_combos),
        team_comp,
        matchup,
        timeline,
        active_combos,
        anti_warnings,
        bench_ranking,
        best_id,
        should_swap,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot;
    use serde_json::json;
    #[test]
    fn control_types_and_breaker() {
        use catalog::{Control::*, typed};
        assert_eq!(typed(412, "Q"), [Stun, TransientAirborne]);
        assert_eq!(typed(32, "R"), [Knockdown, Stun]);
        assert_eq!(typed(89, tr("R 中心")), [Stun]);
        assert_eq!(typed(85, tr("被動")), [Stun]);
        assert_eq!(typed(90, "R"), [Suppression]);
        assert_eq!(typed(157, "R"), [Suspension]);
        assert_eq!(typed(54, "R"), [Knockup]);
        assert_eq!(typed(25, "Q"), [Root]);
        assert_eq!(typed(79, "R"), [Knockback]);
        let zone = pair(&[89, 68], "zone");
        assert_eq!(zone.steps[0].timestamp_kind, "cast");
        near(zone.steps[0].time, -0.75);
        assert_eq!(zone.steps[1].timestamp_kind, "impact");
        near(zone.steps[1].time, 0.);
        let mut c = pair(&[90, 157, 360], "samira-bridge");
        assert!(c.timing.contains("Q3"));
        c.cc(&[Effect::at(0., 3.), Effect::at(2., 4.)]);
        let classic = c.clone();
        apply_breaker(&mut c);
        near(classic.total_cc_s, 6.);
        near(c.total_cc_s, 5.);
        assert_eq!(c.breaker_at, Some(5.));
        assert!(c.timing.contains("3 秒"));
        let mut spaced = classic;
        spaced.cc(&[Effect::at(0., 3.), Effect::at(6., 3.)]);
        apply_breaker(&mut spaced);
        assert!(spaced.breaker_at.is_none());
    }
    #[test]
    fn projected_bench_consistency_3000() {
        let db = &snapshot()["db"];
        let mut pool = db["champ"]
            .as_object()
            .unwrap()
            .values()
            .map(|c| crate::data::n(&c["id"]))
            .collect::<Vec<_>>();
        let allies = [22, 51, 222, 202];
        for id in [84, 10, 33, 412, 44, 516, 53, 89] {
            let explanations = composition(db, &allies, &db["champ"][id.to_string()]);
            assert!(explanations.contains(&tr("補法傷")));
            assert!(!explanations.contains(&tr("物傷過多")));
        }
        let mut seed = 20270103u64;
        for mode in ["aram", "mayhem"] {
            let mut zero = 0;
            for _ in 0..1500 {
                for i in 0..13 {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let j = i + (seed >> 32) as usize % (pool.len() - i);
                    pool.swap(i, j);
                }
                let p = analyze_team(db, mode, pool[0], &pool[1..5], &pool[10..13], &pool[5..10]);
                let t = p.team_comp.unwrap();
                assert!(p.matchup.is_some());
                near(t.comp_delta_pp, 100. * (t.estimated_wr - t.base_wr));
                let factors = serde_json::to_value(&t).unwrap();
                let rows = list(&factors["factors"]);
                if rows.is_empty() {
                    zero += 1;
                    near(t.comp_delta_pp, 0.);
                }
                near(
                    rows.iter().map(|v| crate::data::f(&v["deltaPp"])).sum(),
                    t.comp_delta_pp,
                );
                assert_eq!(p.bench_ranking.len(), 4);
                let mut last = 101.;
                for r in &p.bench_ranking {
                    let b = &r.breakdown;
                    near(r.total_score, 100. * r.projected_team_wr);
                    near(r.total_score, 50. + b.base + b.comp + b.combo - b.anti);
                    near(r.total_score - t.estimated_wr * 100., r.team_wr_delta_pp);
                    assert!(last >= r.total_score);
                    assert!(r.team_wr_delta_pp * r.delta_vs_current >= 0.);
                    last = r.total_score;
                }
            }
            println!("{mode} 1500 teams, 6000 projections, {zero} factor-free teams");
            assert!(zero > 0);
        }
    }
    fn plan(team: &[u64]) -> TeamPlan {
        analyze_team(&snapshot()["db"], "mayhem", team[0], &team[1..], &[], &[])
    }
    fn pair(team: &[u64], family: &str) -> Combo {
        plan(team)
            .active_combos
            .into_iter()
            .find(|x| x.family == family)
            .unwrap_or_else(|| panic!("{team:?} missing {family}"))
    }
    fn near(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-8, "{actual} != {expected}");
    }

    #[test]
    fn chain_extends_instead_of_overlapping() {
        near(cast_cue(1.5, 0., 0.15), 1.35);
        near(cast_cue(0.5, 1., 0.15), 0.);
        let effects = [Effect::at(0., 1.5), Effect::at(1.35, 1.)];
        near(union_s(&effects, false), 2.35);
        near(union_s(&effects, true), 1.5);
        near(
            union_s(
                &[
                    Effect::at(3., 1.),
                    Effect::at(0., 1.5),
                    Effect::at(0.2, 0.1),
                ],
                false,
            ),
            2.5,
        );
        let t = plan(&[54, 157]).timeline.unwrap();
        assert_eq!(t.steps[1].at, "T+1.35s");
        near(t.total_cc_s, 2.35);
        near(t.gain_s, 0.85);
    }
    #[test]
    fn each_bard_followup_uses_its_own_lead() {
        for (id, offset) in [
            (51, 1.20),
            (222, 1.55),
            (45, 1.70),
            (99, 1.45),
            (9, 0.95),
            (21, 2.449),
            (68, 1.70),
            (61, 1.95),
            (63, 1.575),
            (115, 0.833),
            (41, 2.2),
        ] {
            let t = pair(&[432, id], "stasis");
            near(t.steps[1].time, offset);
            if matches!(id, 51 | 222) {
                near(t.total_cc_s, 4.);
                near(t.gain_s, 1.5);
            }
        }
    }
    #[test]
    fn coverage_and_signed_precast() {
        near(solve_channel_coverage(1.5, 3.), 50.);
        near(solve_channel_coverage(3.5, 3.), 100.);
        near(solve_channel_coverage(-1., 2.), 0.);
        near(solve_channel_coverage(1., 0.), 0.);
        near(solve_precast_lead(spell("44R").lead(), 1.25), -1.5);
        near(solve_precast_lead(spell("61R").lead(), 0.25), -0.25);
        assert_eq!(pair(&[44, 11], "radiance").steps[0].at, "T-1.50s");
        assert_eq!(pair(&[32, 21], "zone").coverage_pct, Some(50.));
        let zone = pair(&[59, 21], "zone");
        assert_eq!(zone.coverage_pct, Some(100.));
        near(zone.total_cc_s, 0.);
        assert_eq!(zone.steps[0].at, "T+0.00s");
    }
    #[test]
    fn empowered_attack_on_root_requires_an_airborne_source_for_yasuo() {
        let p = pair(&[25, 360], "daredevil");
        assert_eq!(p.total_cc_s, 2.);
        assert_eq!(p.gain_s, 0.);
        assert!(p.timing.contains("不會擊飛"));
        let t = plan(&[25, 360, 157]).timeline.unwrap();
        assert_eq!(t.family, "samira-bridge");
        assert_eq!(
            t.steps
                .iter()
                .map(|s| (s.champ_id, s.skill))
                .collect::<Vec<_>>(),
            [(25, "Q"), (157, "Q3 命中"), (360, "被動"), (157, "R")]
        );
        assert!(t.timing.contains("Q3"));
        let airborne = plan(&[54, 360, 157]).timeline.unwrap();
        assert_eq!(
            airborne
                .steps
                .iter()
                .map(|x| x.champ_id)
                .collect::<Vec<_>>(),
            [54, 360, 157]
        );
        near(airborne.total_cc_s, 2.7);
        near(airborne.gain_s, 1.2);
    }
    #[test]
    fn ball_delivery_has_no_phantom_cc_or_reused_spell() {
        let t = plan(&[157, 61, 54, 432, 17]).timeline.unwrap();
        assert_eq!(t.family, "shockwave-bridge");
        assert_eq!(
            t.steps
                .iter()
                .map(|x| (x.champ_id, x.skill, x.at.as_str()))
                .collect::<Vec<_>>(),
            [
                (61, "E", "T-0.20s"),
                (54, "R", "T+0.00s"),
                (61, "R", "T+0.00s"),
                (157, "R", "T+1.35s")
            ]
        );
        near(t.total_cc_s, 2.35);
        near(t.gain_s, 0.85);
        assert!(t.steps[2].note.contains("1225"));
        assert!(pair(&[61, 54], "ball").timing.contains("1355"));
    }
    #[test]
    fn poison_providers_share_twin_fang() {
        for id in [17, 27, 29] {
            let c = pair(&[69, id], "poison");
            assert!(c.steps[1].note.contains("0.125s"));
            assert!(c.steps[1].note.contains("0.75s"));
        }
        assert!(plan(&[69, 63]).active_combos.is_empty());
    }
    #[test]
    fn devour_exception_is_specific_to_lucian() {
        let p = plan(&[223, 236, 20]);
        assert_eq!(p.active_combos.len(), 1);
        assert_eq!(p.active_combos[0].family, "devour");
        assert_eq!(p.anti_warnings[0].ids, [223, 20]);
        assert!(p.anti_warnings[0].note.contains("無法吞下"));
        near(p.anti_warnings[0].penalty, 2.);
    }
    #[test]
    fn saves_sleep_stasis_and_displacement() {
        for (a, b, family, cost) in [
            (888, 26, "revive", 3.),
            (142, 22, "wake", 2.),
            (432, 54, "stasis-burst", 4.),
            (79, 21, "displacement", 3.),
        ] {
            let p = plan(&[a, b]);
            assert_eq!(p.anti_warnings[0].family, family);
            near(p.anti_warnings[0].penalty, cost);
            if a == 142 {
                assert!(p.anti_warnings[0].note.contains("持續傷害不會喚醒"));
            }
        }
        let p = plan(&[432, 54, 32, 85, 61]);
        assert_eq!(p.anti_warnings.len(), 4);
        near(
            p.bench_ranking[0].breakdown.anti,
            p.team_comp.unwrap().risk_pp,
        );
    }
    #[test]
    fn micro_terrain_and_simultaneous_upgrades() {
        for id in [48, 34, 163] {
            let p = pair(&[id, 157], "last-breath");
            near(p.reliability, 0.45);
            assert!(p.timing.contains("0.25s"));
        }
        assert!(pair(&[34, 246], "terrain").timing.contains("連接橋牆"));
        assert!(pair(&[34, 142], "terrain").timing.contains("人造地形"));
        assert!(pair(&[147, 22], "beat-drop").timing.contains("定身"));
        assert!(pair(&[147, 27], "beat-drop").timing.contains("暈眩"));
        assert_eq!(pair(&[147, 25], "beat-drop").steps[0].at, "T-0.75s");
    }
    #[test]
    fn oath_pick_save_and_braum_windows() {
        near(pair(&[429, 32], "oath").total_cc_s, 2.35);
        assert_eq!(pair(&[53, 51], "pick").steps[0].at, "T-0.65s");
        assert!(pair(&[201, 236], "concussive").timing.contains("第 4 層"));
        assert_eq!(pair(&[117, 222], "protect").steps[0].skill, "E");
        assert!(pair(&[142, 99], "sleep").timing.contains("3.65s"));
    }
    #[test]
    fn weights_sorted_diminishing_and_capped() {
        near(combo_score([2., 6., 4., 10., 1.].into_iter()), 14.5);
        near(combo_score([20., 16., 10., 10.].into_iter()), 22.);
        near(combo_score(std::iter::empty()), 0.);
    }
    #[test]
    fn bench_scores_candidate_only_and_deduplicates() {
        let p = analyze_team(
            &snapshot()["db"],
            "mayhem",
            222,
            &[54, 61, 432, 17, 222, 17],
            &[157, 51, 69, 223, 21, 157, 0, 9999, 54],
            &[],
        );
        assert_eq!(p.best_id, 157);
        assert!(p.should_swap);
        assert_eq!(p.bench_ranking.len(), 6);
        assert_eq!(p.timeline.unwrap().family, "shockwave-trap");
        assert_eq!(p.anti_warnings.len(), 2);
        let current = p
            .bench_ranking
            .iter()
            .find(|r| r.id == 222)
            .unwrap()
            .total_score;
        for r in &p.bench_ranking {
            let d = &r.breakdown;
            near(r.total_score, 50. + d.base + d.comp + d.combo - d.anti);
            near(r.delta_vs_current, round(r.total_score - current));
            assert!(r.combos.len() <= 2 && r.combos.iter().all(|c| c.involves(r.id)));
            if r.id == 223 {
                assert!(d.combo >= 0.);
            }
            if r.id == 69 {
                assert!(r.combos.iter().any(|c| c.family == "poison"));
            }
            if r.id == 157 {
                assert!(d.combo > 0.);
            }
        }
    }
    #[test]
    fn swap_threshold_modes_and_ties() {
        let db = json!({"champ":{"1":{"id":1,"aram":{"tier":3}},"2":{"id":2,"aram":{"tier":2},"mayhem":{"winRate":0.51}},"3":{"id":3}}});
        let p = analyze_team(&db, "aram", 1, &[], &[2], &[]);
        near(p.bench_ranking[1].delta_vs_current, 0.);
        assert_eq!(p.best_id, 1);
        assert!(!p.should_swap);
        let m = analyze_team(&db, "mayhem", 1, &[], &[2], &[]);
        assert_eq!(m.best_id, 2);
        assert!(!m.should_swap);
        let t = analyze_team(&db, "mayhem", 3, &[], &[1], &[]);
        assert_eq!(t.best_id, 3);
        assert!(t.timeline.is_none());
    }
    #[test]
    fn composition_and_balance() {
        let db = &snapshot()["db"];
        for id in [54, 84, 10] {
            let r = composition(db, &[22, 81, 51, 21], &db["champ"][id.to_string()]);
            assert!(r.contains(&"補法傷") && !r.contains(&"物傷過多"));
        }
    }
    #[test]
    fn frontend_contract_and_order_independence() {
        let data = serde_json::to_value(plan(&[157, 54, 61, 432])).unwrap();
        assert_eq!(
            data,
            serde_json::to_value(plan(&[157, 432, 61, 54])).unwrap()
        );
        for field in ["activeCombos", "antiWarnings", "benchRanking", "decisions"] {
            assert!(data[field].is_array());
        }
        assert_eq!(data["timeline"]["steps"][1]["champId"], 54);
        assert_eq!(data["timeline"]["gainS"], 0.85);
        assert!(data["benchRanking"][0]["totalScore"].is_number());
        assert!(data["shouldSwap"].is_boolean());
    }

    #[test]
    fn measured_impact_intervals_cover_all_phases() {
        for (ids, family, total, gain) in [
            ([429, 54], "oath", 2.35, 0.85),
            ([432, 61], "stasis", 3.25, 0.75),
            ([518, 360], "daredevil", 1.35, 0.),
            ([25, 147], "beat-drop", 2., 0.),
        ] {
            let result = pair(&ids, family);
            near(result.total_cc_s, total);
            near(result.gain_s, gain);
        }
        let stasis = pair(&[432, 61], "stasis");
        near(stasis.steps[1].time, 1.95);
        near(stasis.effects[1].impact, 2.5);
        near(pair(&[518, 360], "daredevil").effects[2].impact, 0.45);
    }
    // Independent oracle: split the line at every boundary and add only
    // occupied elementary segments. No assumptions about ordering or overlap.
    fn check_intervals(combo: &Combo) {
        let measure = |mash: bool| {
            let intervals = combo
                .effects
                .iter()
                .map(|e| {
                    let t = e.offset + if mash { 0. } else { e.impact };
                    assert!(t.is_finite() && e.duration >= 0.);
                    (t, t + e.duration)
                })
                .collect::<Vec<_>>();
            let mut edges = intervals
                .iter()
                .flat_map(|(l, r)| [*l, *r])
                .collect::<Vec<_>>();
            edges.sort_by(f64::total_cmp);
            edges
                .windows(2)
                .filter(|w| intervals.iter().any(|(l, r)| *l <= w[0] && *r >= w[1]))
                .map(|w| w[1] - w[0])
                .sum::<f64>()
        };
        let total = measure(false);
        assert!(
            (total - combo.total_cc_s).abs() <= 0.005001,
            "{}",
            combo.family
        );
        assert!(
            (total - measure(true) - combo.gain_s).abs() <= 0.005001,
            "{}",
            combo.family
        );
    }
    #[test]
    fn every_triple_uses_the_union_of_its_actual_impacts() {
        let db = &snapshot()["db"];
        let mut roster = db["champ"]
            .as_object()
            .unwrap()
            .keys()
            .map(|k| k.parse::<u64>().unwrap())
            .collect::<Vec<_>>();
        roster.sort_unstable();
        let mut tested = 0;
        let mut triples = 0;
        let mut fight = Fight {
            db,
            team: vec![0; 3],
            combos: vec![],
            warnings: vec![],
        };
        for (i, &a) in roster.iter().enumerate() {
            for (j, &b) in roster.iter().enumerate().skip(i + 1) {
                for &c in &roster[j + 1..] {
                    fight.team.copy_from_slice(&[a, b, c]);
                    fight.combos.clear();
                    fight.warnings.clear();
                    catalog::evaluate(&mut fight);
                    for combo in &fight.combos {
                        check_intervals(combo);
                        assert!(combo.steps.windows(2).all(|w| w[0].time <= w[1].time));
                        triples += usize::from(fight.team.iter().all(|id| combo.involves(*id)));
                    }
                    tested += 1;
                }
            }
        }
        assert_eq!((tested, triples), (848046, 38));
        println!("{tested} triples, {triples} three-champion timelines, 0 interval violations");
    }
    #[test]
    fn entire_snapshot_pair_catalog_is_consistent() {
        use std::collections::BTreeSet;
        let ids = snapshot()["db"]["champ"]
            .as_object()
            .unwrap()
            .keys()
            .map(|k| k.parse::<u64>().unwrap())
            .collect::<Vec<_>>();
        let mut families = BTreeSet::new();
        let mut conflicts = BTreeSet::new();
        let mut rules = 0;
        let mut pairs = 0;
        for (i, a) in ids.iter().enumerate() {
            for b in &ids[i + 1..] {
                pairs += 1;
                let p = plan(&[*a, *b]);
                for combo in p.active_combos {
                    check_intervals(&combo);
                    assert!(combo.involves(*a) && combo.involves(*b));
                    assert!(combo.steps.windows(2).all(|s| s[0].time <= s[1].time));
                    assert!(combo.gain_s >= 0. && combo.total_cc_s >= combo.gain_s);
                    assert!(
                        combo
                            .coverage_pct
                            .is_none_or(|c| (0.0..=100.0).contains(&c))
                    );
                    assert!((0.0..=1.0).contains(&combo.reliability));
                    families.insert(combo.family);
                    rules += 1;
                }
                conflicts.extend(p.anti_warnings.into_iter().map(|w| w.family));
            }
        }
        println!(
            "{rules} pair rules, {} families, {} warning families",
            families.len(),
            conflicts.len()
        );
        assert_eq!(pairs, 14878);
        assert_eq!(rules, 425);
        assert_eq!(families.len(), 15);
        assert_eq!(conflicts.len(), 6);
        assert!(conflicts.contains("oath-anti"));
    }
}
