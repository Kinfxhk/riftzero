//! Eligible spells and tactical preferences. Timings are read from spells.json.
//! Reliability, input margins and example distances are planner assumptions.
use super::*;

const REACT: f64 = 0.15;
const ARM: f64 = 0.05;
const PROJECTILE_DISTANCE: f64 = 600.;
const SAFE_LEASH: u32 = 1225;
const BALL_DISTANCE: f64 = 370.;

type Move = (u64, &'static str, &'static str);
const AIR: &[Move] = &[
    (54, "R", "54R"),
    (131, "R", "131R"),
    (12, "Q", "12Q"),
    (61, "R", "61R"),
    (62, "R", "62R"),
    (516, "R2", "516R"),
    (201, "R", "201R"),
    (111, "R", "111R"),
    (429, "R", "429R"),
    (31, "Q", "31Q"),
    (154, "E", "154E"),
    (79, "R", "79R"),
    (40, "Q", "40Q"),
    (59, "EQ", "59Q"),
    (64, "R", "64R"),
    (518, "R", "518R"),
    (53, "E", "53E"),
    (497, "W", "497W"),
    (14, "Q", "14Q"),
    (3, "R", "3R"),
    (777, "R", "777R"),
    (254, "R", "254R"),
    (5, "Q3", "5Q"),
    (143, "R", "143R"),
    (268, "R", "268R"),
    (267, "R", "267R"),
    (50, "E2", "50E"),
    (526, "W", "526W"),
    (897, "Q3", "897Q"),
    (48, "E", "48E"),
    (34, "W", "34W"),
    (163, "R", "163R"),
    (83, "W", "83W"),
];
const ROOTS: &[Move] = &[
    (25, "Q", "25Q"),
    (99, "Q", "99Q"),
    (32, "R", "32R"),
    (89, "R 中心", "89R"),
    (51, "W", "51W"),
    (222, "E", "222E"),
    (412, "Q", "412Q"),
    (90, "R", "90R"),
    (85, "被動", "85P"),
];
const CARRIERS: &[u64] = &[
    54, 131, 59, 56, 107, 154, 12, 62, 120, 32, 89, 254, 64, 98, 3, 157, 164, 84, 91, 80,
];
const DIVERS: &[u64] = &[
    11, 360, 55, 131, 895, 157, 777, 24, 200, 233, 2, 23, 39, 85, 50,
];
pub(super) const OATH: &[u64] = &[
    32, 12, 518, 85, 54, 89, 111, 526, 3, 44, 201, 497, 72, 516, 154, 57, 79, 53, 412, 223, 131,
    127, 50, 62, 875,
];
const CARRIES: &[u64] = &[96, 222, 29, 67, 523, 221, 10, 11, 122, 120, 75];

fn ability(table: &[Move], id: u64) -> Option<(&'static str, &'static Spell)> {
    table
        .iter()
        .find(|x| x.0 == id)
        .map(|&(_, skill, key)| (skill, spell(key)))
}
fn skill(table: &[(u64, &'static str)], id: u64) -> Option<&'static str> {
    table.iter().find(|x| x.0 == id).map(|x| x.1)
}

pub(super) fn evaluate(f: &mut Fight<'_>) {
    for i in 0..f.team.len() {
        let a = f.team[i];
        airborne(f, a);
        if f.has(61) && CARRIERS.contains(&a) {
            delivery(f, a);
        }
        for j in 0..f.team.len() {
            let b = f.team[j];
            if a == b {
                continue;
            }
            match a {
                432 => bard(f, b),
                44 if DIVERS.contains(&b) => taric(f, b),
                429 if OATH.contains(&b) => kalista(f, a, b),
                236 if b == 223 => {
                    let r = spell("236R").duration_s;
                    f.add(
                        "devour",
                        10.,
                        0.92,
                        format!("引導開始後吞入 · {r:.2}s"),
                        vec![
                            step(0., 236, "R", "先瞄準，再開始掃射"),
                            step(
                                REACT,
                                223,
                                "R",
                                format!("吞入最多 {:.2}s，不中斷掃射", spell("223R").duration_s),
                            ),
                        ],
                    );
                }
                142 => sleep(f, b),
                201 => braum(f, b),
                _ => {}
            }
            if b == 69 {
                poison(f, a);
            }
            if b == 147 {
                beat_drop(f, a);
            }
            terrain(f, a, b);
            zone(f, a, b);
            save(f, a, b);
            pick(f, a, b);
            warnings(f, a, b);
        }
    }
}

fn airborne(f: &mut Fight<'_>, id: u64) {
    let air = ability(AIR, id);
    let Some((key, setup)) = air.or_else(|| ability(ROOTS, id)) else {
        return;
    };
    let micro = matches!(id, 48 | 34 | 163 | 83);
    // A displacement with unknown duration must be caught on contact.
    // Orianna's 0.75s stun is not the length of the pull.
    let hit = if matches!(id, 61 | 131) {
        0.
    } else {
        setup.duration_s
    };
    let cue = match id {
        61 => format!("拉動瞬間接技，暈眩 {:.2}s", setup.duration_s),
        131 => format!(
            "拉動約至多 {:.2}s，{:.2}s 後引爆",
            setup.duration_s, setup.delay_s
        ),
        516 => "鎖定第二段首名命中者".into(),
        62 => "兩次旋轉各可擊飛一次".into(),
        201 => format!(
            "近身 {:.2}s，首名遠端上限 {:.2}–{:.2}s",
            hit, setup.rank_one_max_s, setup.max_s
        ),
        111 => format!("沿途擊飛 {:.2}s，主目標最高 {:.2}s", hit, setup.max_s),
        14 => "蓄力至少 1 秒，確認擊飛".into(),
        518 => format!("蓄力 {:.2}s，擊飛後暈 {:.2}s", setup.delay_s, setup.stun_s),
        429 => "以誓約者落點為準".into(),
        48 | 34 | 163 | 83 => "地形必須直接推動敵人".into(),
        _ if hit == 0. => "看準位移瞬間".into(),
        _ if air.is_some() => format!("擊飛命中 · {hit:.2}s"),
        _ => format!("定身命中 · {hit:.2}s"),
    };
    let start = step(0., id, key, cue);
    let yas = spell("157R");
    if air.is_some() && f.has(157) {
        let c = solve_chain_cc(hit, yas.lead(), yas.duration_s, REACT);
        let (timing, reliability) = if micro {
            ("0.25s 極短窗口 · 預判位移".into(), 0.45)
        } else if hit == 0. {
            ("位移一開始即接".into(), 0.7)
        } else {
            (
                format!("{} · 落地前 {:.2}s", stamp(c.optimal_offset_s), REACT),
                0.95,
            )
        };
        let pair = f.add(
            "last-breath",
            12.,
            reliability,
            timing,
            vec![
                start.clone(),
                step(c.optimal_offset_s, 157, "R", "目標仍在空中才接大"),
            ],
        );
        if hit > 0. {
            pair.chain(c);
        } else {
            pair.cc(yas.duration_s, 0.);
        }
    }
    if !f.has(360) {
        return;
    }
    // Any immobilization enables the volley. Only an airborne champion can
    // receive the 0.5s re-knockup. Never convert a bare root into airborne CC.
    let ext = spell("360P").duration_s;
    let can_extend = air.is_some() && hit > 0.;
    let first = solve_chain_cc(hit, 0., ext, REACT);
    let at = if can_extend {
        first.optimal_offset_s
    } else {
        0.
    };
    let note = if air.is_some() {
        format!("子彈須在空中命中，續擊飛 {ext:.2}s")
    } else {
        "僅強化普攻，定身本身不會擊飛".into()
    };
    let attack = step(at, 360, "被動", note);
    let pair = f.add(
        "daredevil",
        8.,
        if micro { 0.45 } else { 0.85 },
        format!("{} · {}", stamp(at), attack.note),
        vec![start.clone(), attack.clone()],
    );
    if can_extend {
        pair.chain(first);
    }
    if !f.has(157) {
        return;
    }
    let mut steps = vec![start];
    let end = if can_extend {
        steps.push(attack);
        first.effective_cc_s
    } else if air.is_none() {
        // A root-only lineup needs another launch. Require a prepared Yasuo
        // tornado and show its HIT (the cast time varies with attack speed).
        let q = solve_chain_cc(hit, 0., spell("157Q").duration_s, REACT);
        steps.push(step(
            q.optimal_offset_s,
            157,
            "Q3 命中",
            "須預先蓄風，定身不會觸發擊飛",
        ));
        let airborne = solve_chain_cc(q.effective_cc_s, 0., ext, REACT);
        steps.push(step(
            airborne.optimal_offset_s,
            360,
            "被動",
            "趁旋風擊飛時命中",
        ));
        airborne.effective_cc_s
    } else {
        return;
    };
    let last = solve_chain_cc(end, yas.lead(), yas.duration_s, REACT);
    steps.push(step(last.optimal_offset_s, 157, "R", "確認續擊飛才接大"));
    let timing = if can_extend {
        "空中接被動"
    } else {
        "須先備妥 Q3 擊飛"
    };
    f.add(
        "samira-bridge",
        17.,
        if can_extend { 0.84 } else { 0.66 },
        format!("{timing} · {} 接 R", stamp(last.optimal_offset_s)),
        steps,
    )
    .cc(
        last.effective_cc_s,
        last.effective_cc_s - hit.max(yas.duration_s),
    );
}

fn delivery(f: &mut Fight<'_>, id: u64) {
    let e = spell("61E");
    let r = spell("61R");
    let leash = spell("61P").leash_units;
    let travel = BALL_DISTANCE / e.speed;
    let lead = solve_precast_lead(r.lead(), 0.25);
    let precast = if matches!(id, 54 | 32 | 59 | 254) {
        0.
    } else {
        lead
    };
    let attach = step(
        precast - travel,
        61,
        "E",
        format!("相距 {BALL_DISTANCE}，進場或無法指定前先掛球"),
    );
    let dive = step(
        0.,
        id,
        match id {
            54 | 32 | 3 | 254 | 120 | 56 | 98 | 80 | 164 => "R",
            59 => "EQ",
            12 => "W",
            154 | 131 | 89 | 157 => "E",
            _ => "進場",
        },
        "進場命中，確認球已附身",
    );
    let wave = step(
        precast,
        61,
        "R",
        format!("建議 {SAFE_LEASH} 內按 R，{:.2}s 後在載體處引爆", r.lead()),
    );
    let timing = format!(
        "牽引約 {leash}，越界前按 R · 剩 0.25s 位移可於 {} 預唱",
        stamp(lead)
    );
    let base = f.add(
        "ball",
        11.,
        0.9,
        timing,
        vec![attach.clone(), dive.clone(), wave.clone()],
    );
    let lock = match id {
        54 => spell("54R").duration_s,
        32 => spell("32R").duration_s,
        59 => spell("59Q").duration_s,
        254 => spell("254R").duration_s,
        _ => 0.,
    };
    // Count the union of overlapping CC, never sum the whole stun twice.
    let end = if lock >= r.lead() {
        lock.max(r.lead() + r.duration_s)
    } else {
        r.duration_s
    };
    base.cc(end, end - lock.max(r.duration_s));
    if id != 54 {
        return;
    }
    if f.has(157) {
        let y = spell("157R");
        let c = solve_chain_cc(lock, y.lead(), y.duration_s, REACT);
        f.add(
            "shockwave-bridge",
            18.,
            0.93,
            format!("{} 接犽宿 R · 控制重疊只計一次", stamp(c.optimal_offset_s)),
            vec![
                attach.clone(),
                dive.clone(),
                wave.clone(),
                step(
                    c.optimal_offset_s,
                    157,
                    "R",
                    format!("擊飛結束前 {REACT:.2}s 接大"),
                ),
            ],
        )
        .chain(c);
    }
    for (trap, key, slug) in [(222, "E", "222E"), (51, "W", "51W")] {
        if !f.has(trap) {
            continue;
        }
        let w = spell(slug);
        let c = solve_chain_cc(end, w.lead(), w.duration_s, ARM);
        f.add(
            "shockwave-trap",
            15.,
            0.86,
            format!("{} 預置 · 接落點", stamp(c.optimal_offset_s)),
            vec![
                attach.clone(),
                dive.clone(),
                wave.clone(),
                step(
                    c.optimal_offset_s,
                    trap,
                    key,
                    format!("預判聚怪落點，{:.2}s 後生效", w.lead()),
                ),
            ],
        )
        .chain(c);
    }
}

fn bard(f: &mut Fight<'_>, id: u64) {
    let Some((skill, w)) = ability(
        &[
            (51, "W", "51W"),
            (222, "E", "222E"),
            (45, "E", "45E"),
            (99, "R", "99R"),
            (9, "R", "9R"),
            (21, "R", "21R"),
            (68, "R", "68R"),
            (61, "R", "61R"),
            (63, "W", "63W"),
            (115, "R", "115R"),
            (41, "R", "41R"),
        ],
        id,
    ) else {
        return;
    };
    let r = spell("432R");
    let trap = matches!(id, 51 | 222);
    let extra = if trap || id == 61 { w.duration_s } else { 0. };
    let c = solve_chain_cc(r.duration_s, w.lead(), extra, ARM);
    let offset = c.optimal_offset_s;
    let timing = match id {
        51 | 222 => {
            // Late setup is only a zoning option. It cannot guarantee a root
            // immediately on exit because the trap has not finished arming.
            let last_zone = offset + if id == 51 { 0.65 } else { 0.55 };
            format!(
                "{}–+{last_zone:.2}s 預置 · 超過 +{:.2}s 有空檔",
                stamp(offset),
                r.duration_s - w.lead()
            )
        }
        45 => format!("{} 用邊緣封路 · 圈維持 {:.2}s", stamp(offset), w.duration_s),
        115 => format!(
            "{} 預備 · 近距 {:.3}s，最遠 {:.2}s 須提前",
            stamp(offset),
            w.lead(),
            w.max_s
        ),
        68 => format!("{} 鋪火 · {:.2}s 展開", stamp(offset), w.lead()),
        9 | 21 | 41 => format!("{} 預唱 · 結束時覆蓋落點", stamp(offset)),
        _ => format!(
            "{} 預備 · {} 施放，避免打進凝滯",
            stamp(offset),
            stamp(offset + ARM)
        ),
    };
    let note = match id {
        51 | 222 => format!("腳下預置，{:.2}s 啟動，定身 {:.2}s", w.lead(), w.duration_s),
        45 => "讓籠邊接觸目標，圈內不暈".into(),
        9 => format!("引導 {:.2}s，風暴持續 {:.2}s", w.lead(), w.duration_s),
        115 => format!("2700 內 {} 施放，遠距須提前", stamp(offset + ARM)),
        68 | 21 | 41 => "對準解除位置，持續覆蓋".into(),
        _ => format!("預備後等 {ARM:.2}s 再施放，解除時命中"),
    };
    let combo = f.add(
        "stasis",
        if trap { 12. } else { 10. },
        if trap { 0.96 } else { 0.8 },
        timing,
        vec![
            step(
                0.,
                432,
                "R 命中",
                format!(
                    "施法至命中約 {:.2}–{:.2}s，凝滯 {:.2}s 不可淨化",
                    r.lead(),
                    r.cast_s + r.max_s,
                    r.duration_s
                ),
            ),
            step(offset, id, skill, note),
        ],
    );
    if extra > 0. {
        combo.chain(c);
    } else {
        combo.cc(r.duration_s, 0.);
    }
}

fn taric(f: &mut Fight<'_>, id: u64) {
    let r = spell("44R");
    let dive = 1.25;
    let at = solve_precast_lead(r.lead(), dive);
    f.add(
        "radiance",
        10.,
        0.86,
        format!("{} 開 R · 預計進場 {dive:.2}s", stamp(at)),
        vec![
            step(at, 44, "W → R", format!("先連線，R 延遲 {:.2}s", r.lead())),
            step(
                0.,
                id,
                "進場",
                format!("深入後享有 {:.2}s 無敵", r.duration_s),
            ),
        ],
    );
}
// T=0 is collision. For dashes, missiles and auto attacks, cue the hit
// instead of pretending that an unknown travel time is a fixed cast time.
pub(super) fn kalista(f: &mut Fight<'_>, caster: u64, id: u64) {
    let r = spell("429R");
    let end = r.duration_s - REACT;
    let mut chain = None;
    let mut follow = |key| {
        let p = spell(key);
        let c = solve_chain_cc(r.duration_s, p.lead(), p.duration_s, REACT);
        chain = Some(c);
        c.optimal_offset_s
    };
    let (at, skill, cue) = match id {
        32 => (follow("32R"), "R", "貼身群暈，留 Q 追擊".into()),
        12 => (follow("12Q"), "Q", "原地續擊飛，別先 W 撞散".into()),
        518 => (
            -spell("518R").delay_s,
            "R 預蓄",
            format!(
                "先蓄再收，撞擊時起跳，凝滯可接續，落地暈 {:.2}s",
                spell("518R").stun_s
            ),
        ),
        44 => {
            let p = spell("44R");
            // Start 1.5s before contact, so invulnerability covers the counterattack.
            let at = solve_precast_lead(p.lead(), 1.25);
            (
                at,
                "W → R",
                format!(
                    "先連線再收，{} 無敵（不可指定仍生效）",
                    stamp(at + p.lead())
                ),
            )
        }
        85 => (
            -r.pull_s - spell("85R").cast_s,
            "R 預開",
            format!(
                "先開再收，立即投出，位移免控，雷暴持續 {:.0}s",
                spell("85R").duration_s
            ),
        ),
        54 => (
            end,
            "R 命中",
            format!("按距離提早起步，再擊飛 {:.2}s", spell("54R").duration_s),
        ),
        89 => (follow("89R"), "R 中心", "瞄準落點中心群暈，再 Q".into()),
        111 => (0., "普攻 → R", "先定身，鎖後排，沿途擊飛".into()),
        526 => (
            0.,
            "W",
            format!("騎乘時砸落，暈 {:.2}s，接 R 聚敵", spell("526W").stun_s),
        ),
        3 => (
            0.,
            "W 蓄力",
            format!(
                "落地蓄嘲諷，{end:.2}s 放開銜接，蓄滿需 {:.2}s",
                spell("3W").delay_s
            ),
        ),
        201 => (follow("201R"), "R", "近身接裂地，普攻疊被動".into()),
        497 => (
            0.,
            "W",
            format!("回跳人群，抵達後 {:.2}s 擊飛", spell("497W").delay_s),
        ),
        72 => (follow("72R"), "R", "朝密集處壓制，帶回隊友火力圈".into()),
        516 => (0., "Q → E", "先立柱，撞柱或橋牆擊飛，再接 R".into()),
        154 => (
            0.,
            "E 短跳",
            format!("短跳回落點，至少暈 {:.2}s，再 R", spell("154E").duration_s),
        ),
        57 => (
            end,
            "W 命中",
            format!(
                "貼身綁住 {:.2}–{:.2}s，再 Q 回推",
                spell("57W").duration_s,
                spell("57W").max_s
            ),
        ),
        79 => (0., "E → R", "撞停後往己方炸回，避開隊友範圍技".into()),
        53 => (
            end,
            "E 命中 → R → Q",
            format!(
                "擊飛後範圍沉默 {:.2}s，再鉤逃兵，移動中 Q 只拉向原位",
                spell("53R").duration_s
            ),
        ),
        412 => (0., "E → Q", "回彈後朝己方刷回，接鉤鎖人".into()),
        223 => (
            0.,
            "普攻 → Q",
            format!("先疊被動，滿層 Q 暈 {:.2}s", spell("223Q").stun_s),
        ),
        131 => (
            end - spell("131R").cast_s,
            "R",
            format!("聚敵後 {:.2}s 引爆，留 E 追擊", spell("131R").delay_s),
        ),
        127 => (follow("127R"), "R 對敵", "回彈後鎖核心，勿誤按自保".into()),
        50 => (0., "R → E", "回彈後開大，E 命中再拉回".into()),
        62 => (follow("62R"), "R", "第一轉續擊飛，第二轉追位移".into()),
        875 => (
            end - spell("875E").cast_s,
            "E",
            format!("前後各拉到敵人才暈 {:.2}s", spell("875E").duration_s),
        ),
        _ => return,
    };
    let hit = if caster == 517 {
        "偷取 R 命中"
    } else {
        "R 命中"
    };
    let mut timing = format!("{} {skill} · {cue} · T+0.00s 撞擊", stamp(at));
    if let Some(c) = chain {
        timing.push_str(&format!(" · 一級 R 連控 {:.2}s", c.effective_cc_s));
    }
    let plan = f.add(
        "oath",
        decisions::oath_score(id, &f.db["champ"][id.to_string()]) / 10.,
        0.84,
        timing,
        vec![
            step(
                0.,
                caster,
                hit,
                format!("先結誓，最多收納 {:.0}s，撞擊為零點", r.hold_s),
            ),
            step(at, id, skill, cue),
        ],
    );
    if let Some(c) = chain {
        plan.chain(c)
    } else {
        plan.cc(r.duration_s, 0.)
    }
}

fn poison(f: &mut Fight<'_>, id: u64) {
    let Some((key, p)) = ability(
        &[(17, "E / R", "17E"), (27, "Q", "27Q"), (29, "被動", "29P")],
        id,
    ) else {
        return;
    };
    let e = spell("69E");
    let transit = PROJECTILE_DISTANCE / e.speed;
    let casts = ((p.duration_s - e.cast_s - transit) / e.cooldown_s).ceil() as u32;
    f.add(
        "poison",
        11.,
        0.96,
        format!(
            "中毒 {:.0}s · 相距 {PROJECTILE_DISTANCE} 可命中約 {casts} 次 E",
            p.duration_s
        ),
        vec![
            step(0., id, key, "先讓同一目標中毒"),
            step(
                0.,
                69,
                "E",
                format!(
                    "施法 {:.3}s，基礎冷卻 {:.2}s，命中時須有毒",
                    e.cast_s, e.cooldown_s
                ),
            ),
        ],
    );
}
fn beat_drop(f: &mut Fight<'_>, id: u64) {
    let hard = skill(
        &[
            (99, "Q"),
            (25, "Q"),
            (69, "W"),
            (27, "W"),
            (32, "R"),
            (518, "R"),
            (143, "E"),
            (89, "R 中心"),
            (111, "R"),
            (45, "E 邊緣"),
            (90, "R"),
        ],
        id,
    );
    let slow = skill(
        &[
            (22, "普攻"),
            (75, "W"),
            (48, "E"),
            (27, "W"),
            (63, "R 點燃目標"),
            (143, "藤蔓"),
            (26, "E"),
            (43, "Q"),
            (96, "E"),
            (21, "E"),
            (34, "R"),
            (68, "R"),
            (90, "冰杖減速"),
            (50, "W"),
        ],
        id,
    );
    let Some(key) = hard.or(slow) else { return };
    let result = if hard.is_some() { "暈眩" } else { "定身" };
    let alternate = match id {
        27 => "膠地同時緩速與禁足，",
        143 => "藤蔓緩速可定身，E 命中可",
        90 => "冰杖緩速可定身，R 壓制可",
        _ => "",
    };
    let e = spell("147E");
    let lead = e.cast_s + PROJECTILE_DISTANCE / e.speed;
    f.add(
        "beat-drop",
        8.,
        0.82,
        format!(
            "同時命中先判隊友控制 · {alternate}{result} {:.2}–{:.2}s",
            e.duration_s, e.max_s
        ),
        vec![
            step(
                -lead,
                147,
                "E",
                format!("相距 {PROJECTILE_DISTANCE:.0}，預留 {lead:.2}s"),
            ),
            step(0., id, key, format!("與音波同時命中，升級為{result}")),
        ],
    )
    .cc(e.duration_s, 0.);
}
fn terrain(f: &mut Fight<'_>, a: u64, b: u64) {
    let Some(wall) = skill(&[(34, "W"), (59, "R"), (48, "E"), (83, "W"), (163, "R")], a) else {
        return;
    };
    let (key, cue) = match b {
        67 => ("E", "把目標釘上牆"),
        78 => ("E", "順著牆面法線衝撞"),
        516 => ("E", "撞牆擊飛附近目標"),
        432 => ("Q", "穿過敵人後命中牆體"),
        142 => ("E", "穿越一段人造地形延長氣泡距離"),
        246 => ("R", "人造牆須連接橋牆，震波才會沿橋牆擴散"),
        _ => return,
    };
    f.add(
        "terrain",
        8.,
        0.7,
        cue,
        vec![
            step(0., a, wall, "先在目標身後造牆"),
            step(REACT, b, key, cue),
        ],
    );
}
fn sleep(f: &mut Fight<'_>, id: u64) {
    let Some(key) = skill(
        &[
            (76, "Q"),
            (126, "EQ"),
            (51, "R"),
            (202, "R"),
            (99, "R"),
            (110, "Q"),
            (81, "R"),
            (101, "R"),
            (145, "W"),
        ],
        id,
    ) else {
        return;
    };
    let e = spell("142E");
    let wake = e.delay_s + e.duration_s;
    let at = if id == 99 {
        e.delay_s + REACT - spell("99R").lead()
    } else {
        e.delay_s + REACT
    };
    f.add(
        "sleep",
        9.,
        0.84,
        format!("命中 +{:.2}–{wake:.2}s · 持續傷害不喚醒", e.delay_s),
        vec![
            step(
                0.,
                142,
                "E 命中",
                format!("先嗜睡 {:.2}s，再睡眠 {:.2}s", e.delay_s, e.duration_s),
            ),
            step(
                at,
                id,
                key,
                if id == 99 {
                    "預唱光束，入睡後命中"
                } else {
                    "此為命中時點，須提前蓄力並扣除飛行時間"
                },
            ),
        ],
    );
}
fn braum(f: &mut Fight<'_>, id: u64) {
    let Some(key) = skill(
        &[
            (236, "被動"),
            (22, "Q"),
            (29, "普攻"),
            (18, "Q"),
            (81, "Q"),
            (11, "被動"),
            (145, "E"),
            (6, "W"),
            (166, "被動"),
            (200, "普攻"),
        ],
        id,
    ) else {
        return;
    };
    let p = spell("201P");
    f.add(
        "concussive",
        8.,
        0.88,
        format!("第 4 層暈眩 {:.2}–{:.2}s", p.duration_s, p.max_s),
        vec![
            step(0., 201, "Q / 普攻", "先掛第一層"),
            step(REACT, id, key, "連續普攻或命中附帶效果，補齊三層"),
        ],
    );
}
fn zone(f: &mut Fight<'_>, a: u64, b: u64) {
    let (setup, lock) = match a {
        59 => ("R", spell("59R").duration_s),
        32 => ("R", spell("32R").duration_s),
        89 => ("R 中心", spell("89R").duration_s),
        45 => ("E", spell("45E").duration_s),
        526 => ("W", spell("526W").stun_s),
        518 => ("R", spell("518R").duration_s + spell("518R").stun_s),
        888 => ("R", spell("888R").duration_s),
        85 => ("被動", spell("85P").duration_s),
        _ => return,
    };
    let Some((key, damage)) = ability(
        &[
            (21, "R", "21R"),
            (68, "R", "68R"),
            (63, "W → 被動", "63W"),
            (9, "R", "9R"),
            (161, "R", "161R"),
            (115, "R", "115R"),
            (41, "R", "41R"),
            (112, "R", "112R"),
            (61, "R", "61R"),
            (55, "R", "55R"),
            (360, "R", "360R"),
            (29, "R", "29R"),
        ],
        b,
    ) else {
        return;
    };
    // For a single burst, measure whether the lead fits inside the lock.
    // For a persistent effect, align its first tick to impact by pre-casting.
    let burst = matches!(b, 61 | 115);
    let span = match b {
        61 | 115 => damage.lead(),
        63 => spell("63P").duration_s,
        41 => 3. * 2. + 2. * 0.25, // first to last hit of four clusters
        _ => damage.duration_s,
    };
    let coverage = solve_channel_coverage(lock, span);
    let at = if burst {
        (lock - damage.lead() - ARM).min(0.)
    } else {
        -damage.lead()
    };
    let region = matches!(a, 59 | 45 | 888);
    let label = if region { "區域限制" } else { "控制" };
    let note = if region {
        "敵人仍可能移動，區域覆蓋不保證命中"
    } else {
        "看準控制生效，對準同一目標"
    };
    let cue = if b == 360 {
        "須先達 S 評級"
    } else if b == 115 {
        "以 2700 內落點為準"
    } else if burst {
        "命中前置時間"
    } else {
        "對齊首段輸出"
    };
    let combo = f.add(
        "zone",
        8. + coverage * 0.035,
        if region { 0.8 } else { 0.9 },
        format!("{label} {lock:.2}s · {cue} {span:.2}s"),
        vec![step(0., a, setup, note), step(at, b, key, cue)],
    );
    combo.coverage_pct = Some(round(coverage));
    if !region {
        combo.cc(lock, 0.);
    }
}

fn save(f: &mut Fight<'_>, a: u64, b: u64) {
    if !CARRIES.contains(&b) {
        return;
    }
    let (key, tip) = match a {
        117 => ("E", "護盾先擋第一輪傷害"),
        902 => ("W", "用治療區增加射程"),
        888 => ("W", "瀕死前給予救援，集中火力拿擊殺或助攻"),
        26 => ("R", "致命傷害前掛上復活"),
        43 => ("E", "加速護盾協助拉開距離"),
        40 => ("E", "護盾加攻擊力"),
        16 => ("W", "承傷後補血"),
        350 => ("E", "附身後用護盾及攻速保護輸出"),
        _ => return,
    };
    f.add(
        "protect",
        7.,
        0.85,
        tip,
        vec![
            step(0., a, key, tip),
            step(REACT, b, "輸出", "利用保護窗口集火"),
        ],
    );
}
fn pick(f: &mut Fight<'_>, a: u64, b: u64) {
    let Some((_, hook)) = ability(
        &[
            (53, "Q", "53Q"),
            (412, "Q", "412Q"),
            (111, "Q", "111Q"),
            (555, "Q", "555Q"),
        ],
        a,
    ) else {
        return;
    };
    let Some((key, follow)) = ability(
        &[
            (51, "W", "51W"),
            (222, "E", "222E"),
            (25, "Q", "25Q"),
            (99, "Q", "99Q"),
            (45, "E", "45E"),
        ],
        b,
    ) else {
        return;
    };
    let lead = follow.lead()
        + if follow.speed > 0. {
            PROJECTILE_DISTANCE / follow.speed
        } else {
            0.
        };
    let root = if b == 45 {
        follow.stun_s
    } else {
        follow.duration_s
    };
    let chain = solve_chain_cc(hook.duration_s, lead, root, ARM);
    let at = if hook.duration_s > 0. {
        hook.duration_s - lead - ARM
    } else {
        -lead
    };
    let note = if b == 45 {
        "籠邊對準拉回落點"
    } else if follow.speed > 0. {
        "以相距 600 計算飛行時間"
    } else {
        "在預計落點預埋陷阱"
    };
    let c = f.add(
        "pick",
        9.,
        if at < 0. { 0.64 } else { 0.86 },
        format!("{} · 預留 {lead:.2}s", stamp(at)),
        vec![
            step(
                0.,
                a,
                "Q",
                if a == 555 {
                    "以拉回落點為零點"
                } else {
                    "以鉤子命中為零點"
                },
            ),
            step(at, b, key, note),
        ],
    );
    if hook.duration_s > 0. {
        c.chain(chain);
    } else {
        c.cc(root, 0.);
    }
}

fn warnings(f: &mut Fight<'_>, a: u64, b: u64) {
    let ids = [a, b];
    match (a, b) {
        (429, 350) => f.warn(
            "oath-anti",
            ids,
            0.5,
            "誓約者避開悠咪，附身難觸發 W 雙標記，請改綁其他隊友。",
        ),
        (432, 54 | 32 | 61 | 30 | 55 | 85) => f.warn(
            "stasis-burst",
            ids,
            4.,
            format!("巴德 R 避開{}已交大的目標，勿讓爆發打進凝滯。", f.name(b)),
        ),
        (888, 26) => f.warn(
            "revive",
            ids,
            3.,
            format!(
                "睿娜妲 W 與極靈 R 各持續 {:.0}s，救援先觸發。錯開施放，復活需 {:.0}s。",
                spell("888W").duration_s,
                spell("26R").delay_s
            ),
        ),
        (223, 20) => f.warn(
            "devour-channel",
            ids,
            2.,
            format!(
                "貪啃奇 R 無法吞下正在引導 R 的努努，須等最多 {:.0}s。",
                spell("20R").duration_s
            ),
        ),
        (142, 22 | 222 | 236 | 29) => f.warn(
            "wake",
            ids,
            2.,
            format!(
                "{}先停普攻，讓重擊喚醒柔依 E。持續傷害不會喚醒。",
                f.name(b)
            ),
        ),
        (79 | 40 | 18 | 78 | 64, 9 | 21 | 68 | 85 | 32) => f.warn(
            "displacement",
            ids,
            3.,
            format!("{}別把敵人擊退到{}大招範圍外。", f.name(a), f.name(b)),
        ),
        _ => {}
    }
}
