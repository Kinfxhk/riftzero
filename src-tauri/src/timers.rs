//! Game-clock only. A missed poll must not advance a timer or count as a pickup.
use crate::data::{V, list, s};
use crate::i18n::tr;
use serde_json::json;

pub const RELIC_COORDS: [(f64, f64); 6] = [
    (0.382, 0.695),
    (0.485, 0.610),
    (0.560, 0.545),
    (0.695, 0.382),
    (0.16, 0.84),
    (0.84, 0.16),
];
const SLOTS: [&str; 6] = [
    "blue_inner",
    "blue_outer",
    "red_outer",
    "red_inner",
    "blue_base",
    "red_base",
];
const SPAWN: [f64; 6] = [150., 105., 105., 150., 0., 0.];
// Normalized candidate locations. The alternate skins and tea icons still need
// capture calibration. Manual corrections use the same slots and game clock.
pub fn profile(map: &str) -> [(f64, f64); 6] {
    match map {
        "bridge" => [
            (0.37, 0.69),
            (0.47, 0.60),
            (0.57, 0.53),
            (0.69, 0.37),
            (0.16, 0.84),
            (0.84, 0.16),
        ],
        "koeshin" => [
            (0.39, 0.70),
            (0.49, 0.61),
            (0.55, 0.54),
            (0.70, 0.39),
            (0.17, 0.83),
            (0.83, 0.17),
        ],
        _ => RELIC_COORDS,
    }
}
const RESPAWN: f64 = 92.5;
// Provisional. Wave acceleration after 18 min needs live timing. Events override this estimate.
const INHIB_RESPAWN: f64 = 250.;

#[cfg_attr(not(any(windows, test)), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelicSample {
    Ready,
    Cooldown,
    Occluded,
}

#[cfg(any(windows, test))]
pub fn sample_bgra(buf: &[u8], coords: &[(f64, f64); 6], tea: bool) -> Option<[RelicSample; 6]> {
    if buf.len() != 256 * 256 * 4 {
        return None;
    }
    Some(coords.map(|(u, v)| {
        let x = (u * 256.).round().clamp(7., 249.) as usize - 7;
        let y = (v * 256.).round().clamp(7., 249.) as usize - 7;
        classify_patch(
            tea,
            (0..196).map(|i| {
                let start = 4 * ((y + i / 14) * 256 + x + i % 14);
                [buf[start + 2], buf[start + 1], buf[start]]
            }),
        )
    }))
}

#[cfg(any(windows, test))]
fn classify_patch(tea: bool, pixels: impl Iterator<Item = [u8; 3]>) -> RelicSample {
    let (mut green, mut ring) = (0, 0);
    for [r, g, b] in pixels {
        if tea && r > 180 && g > 130 && r.abs_diff(g) < 65 && b < 110 {
            green += 1;
        } else if (r > 170 && r.saturating_sub(g.max(b)) > 65)
            || (b > 170 && b.saturating_sub(r) > 80 && b.saturating_sub(g) > 35)
        {
            ring += 1;
        } else if g > 115 && g.saturating_sub(b) > 20 && r < 210 {
            green += 1;
        }
    }
    if ring >= 5 {
        RelicSample::Occluded
    } else if green >= 6 {
        RelicSample::Ready
    } else {
        RelicSample::Cooldown
    }
}

#[derive(Default, Clone, Copy)]
struct Relic {
    until: f64,
    seen_ready: bool,
    absent: bool,
}
impl Relic {
    fn observe(&mut self, now: f64, sample: Option<RelicSample>) {
        match sample {
            Some(RelicSample::Ready) if self.until - now < 22. => {
                *self = Self {
                    seen_ready: true,
                    ..Self::default()
                };
            }
            Some(RelicSample::Cooldown) if self.seen_ready && now >= self.until => {
                if self.absent {
                    *self = Self {
                        until: now + RESPAWN,
                        ..Self::default()
                    };
                } else {
                    self.absent = true;
                }
            }
            _ => self.absent = false,
        }
    }
}

// Riot has used three spellings: Barracks_T1_C1, Inhib_T100_L1_P1_<hash>
// and Inhib_TOrder_L1_P1_<hash>_0.
fn inhib_team(id: &str) -> Option<usize> {
    id.split('_')
        .find_map(|part| match part.to_ascii_lowercase().as_str() {
            "t1" | "t100" | "torder" => Some(0),
            "t2" | "t200" | "tchaos" => Some(1),
            _ => None,
        })
}

// Rebuild both deadlines from the complete Live Client event history. At equal
// timestamps, a respawn closes the kill before the history is projected.
fn inhibitors(events: &V, now: f64) -> [f64; 2] {
    let mut changes = Vec::new();
    for e in list(events) {
        let name = s(&e["EventName"]);
        let kind = match name {
            "InhibKilled" => 0,
            "InhibRespawningSoon" => 1,
            "InhibRespawned" => 2,
            _ => continue,
        };
        let Some(at) = e["EventTime"].as_f64().filter(|t| *t >= 0. && *t <= now) else {
            continue;
        };
        let Some(team) = [name, "InhibKilled", "Inhibitor", "InhibRespawned"]
            .iter()
            .find_map(|k| inhib_team(s(&e[*k])))
        else {
            continue;
        };
        changes.push((at, kind, team));
    }
    changes.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut until = [0.; 2];
    for (at, kind, team) in changes {
        let deadline = &mut until[team];
        match kind {
            0 => *deadline = at + INHIB_RESPAWN,
            1 if *deadline <= at || *deadline - at > 16. => *deadline = at + 15.,
            2 => *deadline = 0.,
            _ => {}
        }
    }
    until
}

#[derive(Default)]
pub struct Timers {
    map: String,
    tea: bool,
    match_generation: u64,
    now: f64,
    relics: [Relic; 6],
    inhibs: [f64; 2],
    prefs: (f64, bool),
}
impl Timers {
    pub fn configure(&mut self, map: &str, tea: bool) {
        if self.map != map || self.tea != tea {
            self.map = map.to_owned();
            self.tea = tea;
            for r in &mut self.relics {
                r.seen_ready = false;
                r.absent = false;
            }
        }
    }
    pub fn tick(
        &mut self,
        generation: u64,
        now: f64,
        events: &V,
        samples: Option<[RelicSample; 6]>,
        prefs: (f64, bool),
    ) -> V {
        if generation != self.match_generation || now + 5. < self.now {
            *self = Self {
                map: self.map.clone(),
                tea: self.tea,
                match_generation: generation,
                ..Self::default()
            };
        }
        self.now = now;
        self.inhibs = inhibitors(events, now);
        for (i, relic) in self
            .relics
            .iter_mut()
            .take(if self.tea { 6 } else { 4 })
            .enumerate()
        {
            if prefs != self.prefs {
                relic.seen_ready = false;
                relic.absent = false;
            }
            if now >= SPAWN[i] {
                relic.observe(now, samples.map(|x| x[i]));
            }
        }
        self.prefs = prefs;
        self.payload()
    }

    pub fn miss(&mut self) {
        for relic in &mut self.relics {
            relic.absent = false;
        }
    }

    pub fn trigger(&mut self, slot: &str) -> Result<V, String> {
        let index = SLOTS
            .iter()
            .take(if self.tea { 6 } else { 4 })
            .position(|s| *s == slot.trim_start_matches("relic_"))
            .ok_or(tr("未知補血包"))?;
        if self.now < SPAWN[index] {
            return Err(tr("補血包尚未首次生成").into());
        }
        let relic = &mut self.relics[index];
        *relic = if relic.until > self.now {
            Relic::default()
        } else {
            Relic {
                until: self.now + RESPAWN,
                ..Relic::default()
            }
        };
        Ok(self.payload())
    }

    fn payload(&self) -> V {
        let inhibs = [
            ("inhib_blue", 0.245, 0.755, self.inhibs[0]),
            ("inhib_red", 0.760, 0.255, self.inhibs[1]),
        ]
        .map(|(key, u, v, until)| {
            let remaining = (until - self.now).max(0.);
            let state = if remaining > 0. {
                "respawning"
            } else {
                "alive"
            };
            json!({"key":key,"u":u,"v":v,"remaining":remaining,"state":state})
        });
        let positions = profile(&self.map);
        let relics = (0..if self.tea{6}else{4}).map(|i| {
            let (u, v) = positions[i];
            let remaining = (self.relics[i].until.max(SPAWN[i]) - self.now).max(0.);
            let state = if self.now < SPAWN[i] {
                "initial"
            } else if remaining > 0. {
                "respawning"
            } else {
                "ready"
            };
            json!({"key":format!("relic_{}",SLOTS[i]),"slot":SLOTS[i],"u":u,"v":v,"remaining":remaining,"state":state})
        }).collect::<Vec<_>>();
        json!({"inhibs":inhibs,"relics":relics,"minimapScale":self.prefs.0,"flipLeft":self.prefs.1})
    }
}

#[cfg(test)]
mod tests {
    use super::{RelicSample::*, *};

    fn observe(t: &mut Timers, now: f64, sample: Option<RelicSample>) -> V {
        t.tick(1, now, &V::Null, sample.map(|s| [s; 6]), (1., false))
    }

    #[test]
    fn both_inhibitors_replay_from_event_time_not_poll_time() {
        let events = json!([
            {"EventName":"InhibKilled","InhibKilled":"Barracks_T2_C1","EventTime":110.5},
            {"EventName":"InhibRespawned","InhibRespawned":"Barracks_T1_C1","EventTime":99},
            {"EventName":"InhibKilled","InhibKilled":"Barracks_T1_C1","EventTime":100},
            {"EventName":"InhibKilled","InhibKilled":"unknown","EventTime":101},
            {"EventName":"InhibRespawned","InhibRespawned":"Barracks_T2_C1","EventTime":350}
        ]);
        let mut t = Timers::default();
        let first = t.tick(1, 110.5, &events, None, (0.85, true));
        assert_eq!(first["minimapScale"], 0.85);
        assert_eq!(first["flipLeft"], true);
        assert_eq!(first["inhibs"][0]["remaining"], 239.5);
        assert_eq!(first["inhibs"][1]["remaining"], 250.);
        assert_eq!(t.tick(1, 110.5, &events, None, (0.85, true)), first);
        let end = t.tick(1, 350., &events, None, (1., false));
        assert!(list(&end["inhibs"]).iter().all(|i| i["state"] == "alive"));
    }
    #[test]
    fn current_inhibitor_ids_and_aram_respawn_time() {
        let events = json!([
            {"EventName":"InhibKilled","InhibKilled":"Inhib_TOrder_L1_P1_196971597_0","EventTime":553},
            {"EventName":"InhibKilled","InhibKilled":"Inhib_TChaos_L1_P1_1931666598_0","EventTime":600}
        ]);
        assert_eq!(inhibitors(&events, 600.), [803., 850.]);
        assert_eq!(inhib_team("Inhib_T100_L1_P1_1"), Some(0));
        assert_eq!(inhib_team("Inhib_T200_L1_P1_1931666598"), Some(1));
        assert_eq!(inhib_team("Barracks_T2_C1"), Some(1));
        assert_eq!(inhib_team("Inhib_L1_P1"), None);
    }
    #[test]
    fn soon_repairs_missing_and_out_of_sync_deadlines_only() {
        let mut events = json!([
            {"EventName":"InhibRespawningSoon","InhibRespawningSoon":"Barracks_T2_C1","EventTime":300},
            {"EventName":"InhibRespawningSoon","InhibKilled":"Barracks_T1_C1","EventTime":305},
            {"EventName":"InhibKilled","InhibKilled":"Barracks_T1_C1","EventTime":200}
        ]);
        assert_eq!(inhibitors(&events, 307.), [320., 315.]);
        events[2]["EventTime"] = json!(71);
        assert_eq!(inhibitors(&events, 307.), [321., 315.]);
    }
    #[test]
    fn first_spawn_and_manual_correction() {
        let mut t = Timers::default();
        let start = observe(&mut t, 0., None);
        for (i, at) in SPAWN.iter().take(4).enumerate() {
            assert_eq!(start["relics"][i]["state"], "initial");
            assert_eq!(start["relics"][i]["remaining"], *at);
        }
        let mid = observe(&mut t, 105., None);
        assert_eq!(mid["relics"][0]["remaining"], 45.);
        assert_eq!(mid["relics"][2]["state"], "ready");
        assert!(t.trigger("red_inner").is_err());
        assert!(t.trigger("other").is_err());
        observe(&mut t, 150., None);
        for (i, slot) in SLOTS.iter().take(4).enumerate() {
            let v = t.trigger(slot).unwrap();
            assert_eq!(v["relics"][i]["remaining"], 92.5);
            assert_eq!(v["relics"][i]["state"], "respawning");
            assert_eq!(t.trigger(slot).unwrap()["relics"][i]["state"], "ready");
        }
    }
    #[test]
    fn two_absences_require_ready_and_unobstructed_consecutive_frames() {
        let mut t = Timers::default();
        for (i, sample) in [
            Some(Cooldown),
            Some(Cooldown),
            Some(Ready),
            Some(Cooldown),
            Some(Occluded),
            Some(Cooldown),
            None,
            Some(Cooldown),
        ]
        .into_iter()
        .enumerate()
        {
            let v = observe(&mut t, 200. + i as f64, sample);
            assert_eq!(v["relics"][1]["state"], "ready");
        }
        let v = t.tick(
            1,
            208.,
            &V::Null,
            Some([Ready, Cooldown, Occluded, Ready, Occluded, Occluded]),
            (1., false),
        );
        assert_eq!(v["relics"][1]["remaining"], 92.5);
        assert_eq!(v["relics"][2]["state"], "ready");
        assert_eq!(
            observe(&mut t, 278.5, Some(Ready))["relics"][1]["remaining"],
            22.
        );
        assert_eq!(
            observe(&mut t, 279., Some(Ready))["relics"][1]["state"],
            "ready"
        );
    }
    #[test]
    fn match_clock_reset_and_expiry() {
        let mut t = Timers::default();
        observe(&mut t, 160., None);
        t.trigger("red_outer").unwrap();
        assert_eq!(observe(&mut t, 252.5, None)["relics"][2]["state"], "ready");
        t.trigger("red_outer").unwrap();
        assert_eq!(observe(&mut t, 1., None)["relics"][2]["remaining"], 104.);
        observe(&mut t, 200., None);
        t.trigger("blue_outer").unwrap();
        assert_eq!(
            t.tick(2, 201., &V::Null, None, (1., false))["relics"][1]["state"],
            "ready"
        );
    }
    #[test]
    fn rotating_profiles_and_tea() {
        let mut t = Timers::default();
        assert_ne!(profile("bridge"), profile("koeshin"));
        for map in ["abyss", "bridge", "koeshin"] {
            t.configure(map, true);
            let result = t.tick(1, 200., &V::Null, None, (1., false));
            assert_eq!(list(&result["relics"]).len(), 6);
            assert_eq!(result["relics"][0]["u"], profile(map)[0].0);
        }
        assert_eq!(
            t.trigger("blue_base").unwrap()["relics"][4]["remaining"],
            92.5
        );
        assert_eq!(classify_patch(true, [[225, 185, 50]; 6].into_iter()), Ready);
        t.configure("abyss", false);
        assert!(t.trigger("red_base").is_err());
    }
    #[test]
    fn sample_four_top_down_bgra_patches() {
        let mut pixels = vec![0; 256 * 256 * 4];
        assert!(sample_bgra(&pixels[..4096], &RELIC_COORDS, false).is_none());
        for ((u, v), bgr) in RELIC_COORDS.into_iter().zip([
            [30, 195, 135],
            [12, 42, 245],
            [250, 100, 10],
            [80, 80, 80],
        ]) {
            let x = (u * 256.).round() as usize;
            let y = (v * 256.).round() as usize;
            for offset in 0..6 {
                let start = ((y + offset) * 256 + x) * 4;
                pixels[start..start + 3].copy_from_slice(&bgr);
            }
        }
        assert_eq!(
            sample_bgra(&pixels, &RELIC_COORDS, false),
            Some([Ready, Occluded, Occluded, Cooldown, Cooldown, Cooldown])
        );
    }

    #[test]
    fn green_cross_and_portrait_ring_thresholds() {
        let mut patch = [[125, 125, 125]; 196];
        assert_eq!(classify_patch(false, patch.into_iter()), Cooldown);
        patch[..6].fill([165, 209, 42]);
        assert_eq!(classify_patch(false, patch.into_iter()), Ready);
        for color in [[224, 64, 46], [30, 105, 222]] {
            patch[10..15].fill(color);
            assert_eq!(classify_patch(false, patch.into_iter()), Occluded);
        }
    }
}
