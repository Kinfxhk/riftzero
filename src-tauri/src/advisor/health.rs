//! Compare like-for-like purchase samples. No match counts are added across item slots.
use super::styles::{Playstyle, StyleId::*};
use crate::data::*;
use crate::i18n::tr;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Strong,
    Viable,
    Weak,
    Unobserved,
    Invalid,
}
use HealthStatus::*;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Freshness {
    Live,
    Snapshot,
    Stale,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleHealth {
    pub status: HealthStatus,
    pub label: String,
    pub freshness: Freshness,
    pub patch: String,
    pub queue: u32,
    pub estimated_wr: Option<f64>,
    pub effective_games: u64,
    pub evidence: String,
    pub role_share: Option<f64>,
    pub delta_baseline: Option<f64>,
    pub delta_best: Option<f64>,
    pub auto_eligible: bool,
    pub sync_allowed: bool,
    pub summary: String,
}
fn patch(raw: &str) -> String {
    raw.split('.').take(2).collect::<Vec<_>>().join(".")
}
impl StyleHealth {
    pub fn new(db: &V, det: &V, mayhem: bool) -> Self {
        let source = if mayhem {
            &det["patch"]
        } else {
            &det["aram"]["opPatch"]
        };
        let current = patch(db["dd"].as_str().unwrap_or(s(&db["gamePatch"])));
        let version = patch(s(source));
        let stale = db["catalogStale"] == true
            || if mayhem {
                db["mayhemStale"] == true
                    || det["patch"].is_string()
                        && db["patch"].is_string()
                        && det["patch"] != db["patch"]
            } else {
                det["aram"]["stale"] == true
            };
        let offline = if mayhem {
            det["mayhemOffline"] == true
        } else {
            det["aram"]["offline"] == true
        };
        let freshness = if stale || !current.is_empty() && !version.is_empty() && current != version
        {
            Freshness::Stale
        } else if offline || db["catalogLive"] != true || version.is_empty() {
            Freshness::Snapshot
        } else {
            Freshness::Live
        };
        let mut h = Self {
            status: Unobserved,
            label: String::new(),
            freshness,
            patch: if version.is_empty() { current } else { version },
            queue: if mayhem { 2400 } else { 450 },
            estimated_wr: None,
            effective_games: 0,
            evidence: if mayhem { "item" } else { "none" }.into(),
            role_share: None,
            delta_baseline: None,
            delta_best: None,
            auto_eligible: false,
            sync_allowed: true,
            summary: String::new(),
        };
        h.set(Unobserved);
        h
    }
    fn set(&mut self, status: HealthStatus) {
        self.status = status;
        self.sync_allowed = status != Invalid;
        self.auto_eligible = matches!(status, Strong | Viable);
        let (label, summary) = match status {
            Strong => (tr("版本強勢"), tr("本版表現估算高於主流")),
            Viable => (tr("本版可用"), tr("本版表現估算接近主流或更佳")),
            Weak => (tr("本版偏弱"), tr("本版偏弱 · 估算低於主流")),
            Unobserved if self.queue == 450 => (tr("未觀測"), tr("450 暫無足夠流派樣本")),
            Unobserved => (tr("未觀測"), tr("暫無足夠流派樣本")),
            Invalid => (tr("裝備已失效"), tr("核心裝備無法在咆嘯深淵購買")),
        };
        self.label = label.into();
        self.summary = summary.into();
    }
}

pub(super) fn legal(db: &V, id: u64, mayhem: bool) -> bool {
    let id = buy_id(id);
    let row = &db["item"][id.to_string()];
    super::items::purchase(id, mayhem)
        && row.is_object()
        && row["ha"] != false
        && row["purchasable"] != false
        && row["inStore"] != false
}

#[derive(Clone, Copy)]
struct Sample {
    rate: f64,
    games: u64,
    anchor: bool,
}
#[derive(Clone, Copy)]
struct Estimate {
    mu: f64,
    sigma: f64,
}
impl Sample {
    fn shrink(self, b: f64) -> Estimate {
        let count = self.games as f64;
        let mu = (count * self.rate + 400. * b) / (count + 400.);
        Estimate {
            mu,
            sigma: (mu * (1. - mu) / (count + 401.) + 0.005_f64.powi(2)).sqrt(),
        }
    }
}
fn mayhem_sample(det: &V, style: &Playstyle) -> Option<Sample> {
    let mut reps = style.representatives.clone();
    // Collector can support a crit anchor when no second dedicated crit piece exists.
    if !style.curated && style.id == Crit && reps.len() == 1 && style.core.contains(&6676) {
        reps.push(6676)
    }
    let mut hits = reps.iter().filter_map(|id| {
        let row = list(&det["items"])
            .iter()
            .find(|x| buy_id(n(&x["id"])) == *id && n(&x["games"]) > 0)?;
        let wr = row["winRate"].as_f64()?;
        (0.0..=1.)
            .contains(&wr)
            .then_some((*id, wr, n(&row["games"])))
    });
    let (id, r1, n1) = hits.next()?;
    if let Some((_, r2, n2)) = hits.next() {
        Some(Sample {
            rate: (r1 + r2) / 2.,
            games: n1.min(n2).min(20000),
            anchor: false,
        })
    } else if style.curated
        && style.core.first() == Some(&id)
        && matches!(id, 3084 | 3118 | 3153)
        && n1 >= 1500
    {
        Some(Sample {
            rate: r1,
            games: (n1 / 2).min(10000),
            anchor: true,
        })
    } else {
        None
    }
}
fn classify(h: &mut StyleHealth, s: Sample, b: f64, best: Option<Estimate>) -> Option<Estimate> {
    h.effective_games = s.games;
    if s.games < 400 && h.evidence != "core" {
        return None;
    }
    let e = s.shrink(b);
    let gap = best.map_or(0., |v| v.mu - e.mu);
    let significant = best.is_some_and(|v| gap > 1.64 * (e.sigma + v.sigma));
    let weak = b - e.mu >= 0.025 || gap >= 0.0225 && significant;
    if s.anchor && !(weak && gap >= 0.04 && s.games >= 750) {
        return None;
    }
    h.estimated_wr = Some(e.mu);
    h.delta_baseline = Some(100. * (e.mu - b));
    h.delta_best = best.map(|_| -100. * gap);
    h.set(if weak {
        Weak
    } else if !s.anchor
        && h.freshness == Freshness::Live
        && s.games >= 1000
        && e.mu - b >= 0.015
        && gap <= 0.015
        && e.mu - b > 1.64 * e.sigma
    {
        Strong
    } else {
        Viable
    });
    Some(e)
}

// Standard ARAM compares completed cores only to other completed cores.
// Role rates have a different denominator and never enter the core average.
fn standard(aram: &V, style: &mut Playstyle) -> Option<Estimate> {
    let mut all = (0., 0);
    let mut matched = (0., 0);
    for row in list(&aram["coreSets"]) {
        let play = n(&row["play"]);
        let Some(wins) = rate(row).map(|r| r * play as f64) else {
            continue;
        };
        all.0 += wins;
        all.1 += play;
        if buy_ids(&row["ids"])
            .iter()
            .filter(|i| style.core.contains(i))
            .count()
            >= 2
        {
            matched.0 += wins;
            matched.1 += play;
        }
    }
    let role = match style.id {
        Crit | Onhit => "marksman",
        ApBurn | ApBurst => "mage",
        Tank => "tank",
        Bruiser => "fighter",
        Enchanter => "support",
        Lethality => "assassin",
        UltHaste if style.core.contains(&3118) => "mage",
        UltHaste => "marksman",
    };
    let roles = list(&aram["roles"])
        .iter()
        .filter_map(|row| {
            let stats = row.get("stats").unwrap_or(row);
            let games = n(&stats["play"]);
            let rate = stats["win_rate"].as_f64()?;
            (games >= 1000 && (0.0..=1.).contains(&rate)).then_some((
                s(&row["name"]),
                Sample {
                    rate,
                    games,
                    anchor: false,
                },
            ))
        })
        .collect::<Vec<_>>();
    let h = &mut style.health;
    let mut estimate = None;
    if matched.1 >= 12 {
        h.evidence = "core".into();
        estimate = classify(
            h,
            Sample {
                rate: matched.0 / matched.1 as f64,
                games: matched.1,
                anchor: false,
            },
            all.0 / all.1 as f64,
            None,
        );
    }
    if let Some((name, sample)) = roles
        .iter()
        .filter(|(k, _)| role_keys(k).iter().any(|name| name == role))
        .max_by_key(|(_, s)| s.games)
    {
        let b = roles
            .iter()
            .map(|(_, s)| s.rate * s.games as f64)
            .sum::<f64>()
            / roles.iter().map(|(_, s)| s.games).sum::<u64>() as f64;
        let best = roles
            .iter()
            .map(|(_, s)| s.shrink(b))
            .max_by(|x, y| x.mu.total_cmp(&y.mu));
        let rows = list(&aram["roles"]);
        let total_games = rows
            .iter()
            .map(|row| n(&row.get("stats").unwrap_or(row)["play"]))
            .sum::<u64>();
        h.role_share = rows
            .iter()
            .find(|row| s(&row["name"]) == *name)
            .and_then(|row| row["stats"]["role_rate"].as_f64())
            .or(Some(sample.games as f64 / total_games as f64));
        let mut signal = h.clone();
        signal.evidence = "role".into();
        let role_est = classify(&mut signal, *sample, b, best);
        if signal.status == Weak || estimate.is_none() || matched.1 < 100 {
            signal.summary.push_str(tr(" · 450 定位參考"));
            *h = signal;
            estimate = role_est;
        }
    }
    // Last-item rows overlap. Use conservative support only and never infer a build WR.
    if estimate.is_none() {
        let mut hits = list(&aram["lastItems"])
            .iter()
            .filter(|r| style.core.contains(&n(&r["id"])) && rate(r).is_some())
            .map(|r| n(&r["play"]))
            .collect::<Vec<_>>();
        hits.sort_unstable_by(|a, b| b.cmp(a));
        if let Some(&count) = hits.get(1).filter(|g| **g >= 100) {
            h.set(Viable);
            h.evidence = "item".into();
            h.effective_games = count;
            h.summary = tr("單件裝備樣本 · 無整套勝率").into();
            h.auto_eligible = false;
        }
    }
    estimate
}

pub(super) fn evaluate(db: &V, det: &V, champ: &V, mayhem: bool, styles: &mut [Playstyle]) {
    for st in styles.iter_mut() {
        st.late.retain(|id| legal(db, *id, mayhem));
        st.boots.retain(|id| legal(db, *id, mayhem));
        if st.core.iter().any(|id| !legal(db, *id, mayhem)) {
            st.health.set(Invalid)
        }
    }
    let samples = styles
        .iter()
        .map(|st| {
            if mayhem && st.health.sync_allowed {
                mayhem_sample(det, st)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let observed = samples
        .iter()
        .zip(styles.iter())
        .filter_map(|(sample, st)| {
            sample
                .filter(|s| !s.anchor && s.games >= 400)
                .map(|s| (s, st.share))
        })
        .collect::<Vec<_>>();
    let total = observed.iter().map(|(_, w)| w).sum::<f64>();
    let baseline = if !mayhem {
        None
    } else if observed.len() >= 2 {
        (total > 0.).then(|| observed.iter().map(|(s, w)| s.rate * w).sum::<f64>() / total)
    } else {
        champ["mayhem"]["winRate"]
            .as_f64()
            .filter(|v| (0.0..=1.).contains(v))
    };
    let best = baseline.and_then(|b| {
        observed
            .iter()
            .filter(|(s, _)| s.games >= 1000)
            .filter(|(_, share)| *share >= 0.08)
            .map(|(s, _)| s.shrink(b))
            .max_by(|a, b| a.mu.total_cmp(&b.mu))
    });

    for (st, sample) in styles.iter_mut().zip(samples) {
        if !st.health.sync_allowed {
            continue;
        }
        let estimate = if !mayhem {
            standard(&det["aram"], st)
        } else if let (Some(sample), Some(b)) = (sample, baseline) {
            classify(&mut st.health, sample, b, best)
        } else {
            None
        };
        st.health.auto_eligible &= st.share >= 0.08;
        st.recommendation_score = estimate.map(|e| 100. * (e.mu - e.sigma));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn tear_evolutions_require_legal_precursors() {
        for (id, base) in [(3040, 3003), (3121, 3119), (3042, 3004), (2530, 2526)] {
            let mut db = json!({"catalogLive":true,"item":{}});
            db["item"][id.to_string()] = json!({"purchasable":false,"inStore":false,"from":[]});
            assert!(!legal(&db, id, true));
            db["item"][base.to_string()] = json!({"purchasable":true,"ha":true});
            assert!(legal(&db, id, true));
            db["item"][base.to_string()]["ha"] = json!(false);
            assert!(!legal(&db, id, true));
        }
    }
}
