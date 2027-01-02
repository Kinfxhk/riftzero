use super::*;
use futures_util::{StreamExt, stream};
#[tokio::test]
#[ignore = "uses the live providers and writes an audit snapshot"]
async fn refresh_catalog() {
    let path = std::path::PathBuf::from(std::env::var("RIFT_AUDIT").unwrap());
    let cache = crate::store::Cache::new(path.join("cache")).unwrap();
    let (man, db) = load(&cache, crate::i18n::Locale::ZhTw).await;
    assert_eq!(db["catalogLive"], true);
    assert!(list(&db["fallback"]).is_empty() && db["mayhemStale"] != true);
    let rows = stream::iter(db["champ"].as_object().unwrap().values())
        .map(|c| fetch_detail(&cache, &man, c, false))
        .buffer_unordered(7)
        .collect::<Vec<_>>()
        .await;
    assert_eq!(rows.len(), 173);
    let mut details = json!({});
    for r in rows {
        assert!(
            r["stats"].is_object()
                && !r["stats"].as_object().unwrap().is_empty()
                && !list(&r["aram"]["coreSets"]).is_empty(),
            "{}",
            r["id"]
        );
        let id = n(&r["id"]).to_string();
        details[id] = r;
    }
    std::fs::write(
        path.join("live.json"),
        serde_json::to_vec(&json!({"db":db,"details":details})).unwrap(),
    )
    .unwrap();
}
#[test]
#[ignore = "run on a fresh catalog to measure same-rarity ranking"]
fn calibration() {
    let path = std::path::PathBuf::from(std::env::var("RIFT_AUDIT").unwrap());
    let data: V = serde_json::from_slice(&std::fs::read(path.join("live.json")).unwrap()).unwrap();
    let db = &data["db"];
    for mask in [true, false] {
        let mut groups = [(0usize, 0usize, 0.); 2];
        for det in data["details"].as_object().unwrap().values() {
            let mut train = det.clone();
            // Cross-source holdout: hide every WORLD result, including sample counts.
            if mask {
                for r in train["stats"].as_object_mut().unwrap().values_mut() {
                    for key in ["winRate", "wins", "games"] {
                        r[key] = V::Null;
                    }
                }
                train["trios"] = json!([]);
            }
            let ctx = Context::new(db, &train, &json!({}));
            let mut rows = vec![];
            for (id, st) in det["stats"].as_object().unwrap() {
                let a = &db["aug"][id];
                if !valid_augment(a) {
                    continue;
                }
                if let Some(w) = rate(st) {
                    rows.push((
                        n(&a["rarity"]),
                        n(&st["games"]),
                        w,
                        f(&ctx.score(a)["score"]),
                    ));
                }
            }
            for rarity in 0..3 {
                for (i, min) in [1000, 3000].iter().enumerate() {
                    let valid = rows
                        .iter()
                        .filter(|r| r.0 == rarity && r.1 >= *min)
                        .collect::<Vec<_>>();
                    if valid.len() < 5 {
                        continue;
                    }
                    let best = valid.iter().map(|x| x.2).fold(0., f64::max);
                    let pick = valid.iter().max_by(|a, b| a.3.total_cmp(&b.3)).unwrap().2;
                    groups[i].0 += 1;
                    groups[i].1 += usize::from(best == pick);
                    groups[i].2 += 100. * (best - pick);
                }
            }
        }
        for (i, (count, hits, short)) in groups.iter().enumerate() {
            println!(
                "WORLD masked={mask} min={} hits={hits}/{count} acc={:.5}% regret={:.6}pp",
                [1000, 3000][i],
                *hits as f64 * 100. / *count as f64,
                short / *count as f64
            );
        }
    }
}
#[test]
fn offline_roster() {
    audit_catalog(crate::snapshot());
}
#[test]
#[ignore = "requires refresh_catalog"]
fn live_roster() {
    let path = std::path::PathBuf::from(std::env::var("RIFT_AUDIT").unwrap());
    audit_catalog(
        &serde_json::from_slice(&std::fs::read(path.join("live.json")).unwrap()).unwrap(),
    );
}
fn audit_catalog(data: &V) {
    let db = &data["db"];
    assert_eq!(data["details"].as_object().unwrap().len(), 173);
    for mode in ["aram", "mayhem"] {
        let mut metrics = [0; 9];
        let mut crit = 0;
        let mut explore_diff = 0;
        for (cid, d) in data["details"].as_object().unwrap() {
            let c = Context::new(db, d, &json!({"mode":mode}));
            let b = c.pivot();
            let path = ids(&b["path"]);
            let slots = ids(&b["finalSlots"]);
            let st = c.styles.iter().find(|s| s.id == c.active.id).unwrap();
            let strict = Context::new(db, d, &json!({"mode":mode,"offmeta_policy":"strict"}));
            let owned = Context::new(db, d, &json!({"mode":mode,"owned":slots,"gold":10000}));
            let after = owned.pivot();
            let explore = Context::new(db, d, &json!({"mode":mode,"offmeta_policy":"explore"}));
            explore_diff += usize::from(explore.active.id != st.id);
            crit += usize::from(st.id == Crit);
            let missing = st.id == Crit
                && !slots
                    .iter()
                    .any(|i| matches!(i, 3033 | 3036 | 6694 | 3302 | 3039));
            let late = path.iter().enumerate().any(|(i, id)| {
                i >= 2 && matches!(id, 6657 | 3084 | 3003 | 3004 | 3119 | 6697 | 126697)
                    || i >= 3 && *id == 6676
            });
            let bad = slots.len() != 6
                || slots.iter().enumerate().any(|(i, item)| {
                    !health::legal(db, *item, mode == "mayhem")
                        || items::simulate(&slots[..i], *item, &[], mode == "mayhem").is_none()
                })
                || path.first().is_some_and(|i| matches!(i, 3031 | 3089));
            let starter = ids(&b["starter"]);
            let disconnected = starter.is_empty()
                || starter.iter().any(|id| {
                    !matches!(id, 2003 | 2031 | 2051 | 3112 | 3184 | 3177 | 1001)
                        && !items::component(*id, path[0])
                        && !(*id == 3070 && path.iter().take(2).any(|i| items::component(3070, *i)))
                });
            let diff = b["endgame"] != after["endgame"];
            if diff {
                println!("preview {} vs full {}", b["endgame"], after["endgame"]);
            }
            if let Some(replacement) = b["endgame"]["replacementId"].as_u64() {
                let kept = slots
                    .iter()
                    .copied()
                    .filter(|id| *id != n(&b["endgame"]["bootId"]))
                    .collect::<Vec<_>>();
                assert!(
                    f(&b["endgame"]["netValue"]) > 0.
                        && kept.len() == 5
                        && items::boot_swap(&kept, replacement, &[], mode == "mayhem")
                );
            }
            if mode == "aram" {
                for style in displayed(c.styles.clone(), c.active.id, c.prefs.pin) {
                    assert!(
                        !matches!(style.id, Lethality | Enchanter)
                            || style.health.status != health::HealthStatus::Unobserved,
                        "{cid}"
                    );
                }
            }
            let minor = c.styles.iter().any(|s| s.share > st.share);
            if minor {
                assert_ne!(c.active.reason, tr("版本主流"));
                println!(
                    "secondary {mode} {cid} {:?} {:.3} {} {} {}",
                    st.id, st.share, c.active.reason, st.health.effective_games, st.health.evidence
                );
            }
            for (v, flag) in metrics.iter_mut().zip([
                minor,
                st.share < 0.25,
                st.health.status == health::HealthStatus::Unobserved,
                strict.active.id != st.id,
                b["endgame"]["action"] == "swap",
                bad,
                late,
                missing || disconnected,
                diff,
            ]) {
                *v += usize::from(flag);
            }
            if missing
                || late
                || bad
                || disconnected
                || diff
                || matches!(
                    cid.as_str(),
                    "245" | "268" | "238" | "55" | "202" | "42" | "84" | "38" | "105" | "22"
                )
            {
                println!(
                    "{mode} {cid} {:?} {:.3} {slots:?} {starter:?} pen?{missing} bad?{bad} late?{late} disc?{disconnected} swap {:?}=>{:?} {:?} ",
                    st.id,
                    st.share,
                    b["endgame"]["replacementId"],
                    after["endgame"]["replacementId"],
                    owned.active.id
                );
            }
        }
        println!("{mode} crit {crit}, explore differs {explore_diff}");
        assert_eq!(metrics[5..], [0; 4]);
        assert!(metrics[3] > 0 && explore_diff > 0);
        println!(
            "{mode} minority/low/unobserved/strictDiff/swap/illegal/late/penOrStarter/parity {metrics:?}"
        );
    }
}
fn recommendation(id: u64, p: V) -> V {
    let data = crate::snapshot();
    analyze(&data["db"], &data["details"][id.to_string()], &p)
}

#[test]
fn mainstream_and_counter_integrity() {
    for (id, route) in [
        (245, "ap_burst"),
        (268, "ap_burst"),
        (238, "lethality"),
        (202, "crit"),
        (42, "crit"),
    ] {
        let a = recommendation(id, json!({}));
        assert_eq!(a["activeStyle"]["id"], route, "{id}");
        if route == "ap_burst" {
            let b = recommendation(
                id,
                json!({"enemyThreats":{"heal":true,"shield":true,"resist":true},"enemies":[{"id":16},{"id":54},{"id":57,"owned":[3065,3084]}]}),
            );
            for r in [&a, &b] {
                let path = ids(&r["build"]["path"]);
                assert!(
                    !path
                        .iter()
                        .any(|i| matches!(i, 3153 | 3124 | 3302 | 3033 | 6695)),
                    "{id} {path:?}"
                );
            }
            let path = ids(&b["build"]["path"]);
            assert!(
                path.contains(&3165) && path.contains(&3135),
                "{id} {path:?} {}",
                b["enemyAnalysis"]
            );
        }
    }
    let k = recommendation(55, json!({}));
    assert!(!(k["build"]["path"][0] == 3748 && ids(&k["build"]["starter"]).contains(&3145)));
    for id in [84, 38, 105] {
        assert_eq!(
            recommendation(id, json!({"mode":"aram"}))["activeStyle"]["id"],
            "ap_burst",
            "{id}"
        );
    }
    for id in [45, 141, 222] {
        let path = ids(&recommendation(id, json!({}))["build"]["path"]);
        assert!(!path.iter().skip(2).any(|i| matches!(i, 3003 | 6657 | 3004)));
        assert!(!path.iter().skip(3).any(|i| *i == 6676));
    }
}
#[test]
fn jinx_overflow_and_ldr() {
    let path = ids(&recommendation(222, json!({"picked":[1311]}))["build"]["path"]);
    assert!(path.contains(&3004) && !path.contains(&3110), "{path:?}");
    let a = recommendation(222, json!({"owned":[3036],"enemies":[{"id":16},{"id":8}]}));
    assert!(
        a["enemyAnalysis"]["recommendations"]
            .to_string()
            .contains("6609"),
        "{}",
        a["enemyAnalysis"]
    );
}
#[test]
fn separate_pentakill_and_bonus_slots() {
    let early = recommendation(
        222,
        json!({"headliner":"K/DA","photocards":4,"picked":[1030,3055,1068,1018],"bonus_id":3055,"offer":[1079,1053,1004]}),
    );
    assert_eq!(early["ordinaryRemaining"], 1);
    assert_eq!(early["bonusEquipped"], 1);
    let last = recommendation(
        1,
        json!({"headliner":"Superfans","level":21,"picked":[1030,3150,1068,1018],"offer":[1104]}),
    );
    assert_eq!(last["ordinaryRemaining"], 0);
    assert_eq!(last["bonusOffer"], true);
    assert_eq!(last["cards"][0]["tier"], tr("高聯動三件組"));

    let offer = [1079, 1053, 1004];
    let a = recommendation(222, json!({"picked":[3170,1018,1022,1041],"offer":offer}));
    assert_eq!(a["pickedCount"], 3);
    assert_eq!(a["pentakill"], json!([3170]));
    assert_eq!(
        list(&a["cards"])
            .iter()
            .filter(|v| v["score"].is_number())
            .count(),
        3
    );
    for (band, level, photos, count) in [
        ("Superfans", 20, 0, 4),
        ("Superfans", 21, 0, 5),
        ("K/DA", 12, 4, 5),
        ("K/DA", 12, 3, 4),
    ] {
        let a = recommendation(
            222,
            json!({"picked":[1018,1022,1041,1030],"offer":offer,"headliner":band,"level":level,"photocards":photos}),
        );
        assert_eq!(a["capacity"], count);
        assert_eq!(a["ordinaryRemaining"], 0);
        assert_eq!(list(&a["cards"]).is_empty(), count == 4);
    }
    let a = recommendation(
        222,
        json!({"headliner":"Pentakill","level":18,"pentakill":[3171],"picked":[1018,1022,1041,1030],"offer":[3170,3172,3173]}),
    );
    assert_eq!(a["cards"][2]["upgrade"], true);
    assert!(a["best"].is_null());
    assert_eq!(a["reroll"], false);
}
#[test]
fn last_round_and_reroll_history() {
    let p = json!({"picked":[1030,3055,1068],"offer":[1104]});
    let a = recommendation(1, p.clone());
    let data = crate::snapshot();
    let mut det = data["details"]["1"].clone();
    assert!(
        list(&det["trios"])
            .iter()
            .any(|t| t["ids"] == json!([1030, 1104, 3150]))
    );
    det["trios"] = json!([]);
    let b = analyze(&data["db"], &det, &p);
    assert_eq!(a["cards"][0]["score"], b["cards"][0]["score"]);
    assert!(a["cards"][0]["trio"].is_null());
    assert_ne!(a["cards"][0]["tier"], tr("高聯動三件組"));
    let mut p = json!({"picked":[1030,3055,1068],"offer":[1152,1353,1390]});
    let a = recommendation(106, p.clone());
    assert!(a["best"].is_null() && a["reroll"] == true, "{}", a["cards"]);
    p["rerolled_slots"] = json!([0, 1, 2]);
    assert_eq!(recommendation(106, p)["reroll"], false);
    let a = recommendation(
        106,
        json!({"headliner":"Command Line","offer":[1152,1353,1390]}),
    );
    assert_eq!(a["hackedReroll"], true);
    let b = recommendation(
        106,
        json!({"headliner":"Command Line","offer":[1079,1353,1390],"rerolled_slots":[0],"seen_offer_ids":[1152]}),
    );
    assert_eq!(b["hackedReroll"], false);
    assert_eq!(b["cards"][0]["canReroll"], false);
    let c = recommendation(106, json!({"offer":[1079,1353,1390],"rerolled_slots":[0]}));
    assert_eq!(n(&b["poolSize"]) + 1, n(&c["poolSize"]));
    assert!(!eligible_offer(
        &data["db"]["champ"]["106"],
        &data["db"]["aug"]["1134"]
    ));
}
#[test]
fn champion_specific_caps_and_conflicts() {
    let deft = |speed: f64| {
        recommendation(200, json!({"speed":speed,"offer":[1022]}))["cards"][0]["score"].clone()
    };
    assert_eq!(deft(5.5), deft(1.));
    for (i, value) in [0., 18.75, 37.5].into_iter().enumerate() {
        let owned = &[3031, 3036, 3046, 6676][..i + 2];
        let a = recommendation(23, json!({"owned":owned,"offer":[1047]}));
        assert_eq!(
            f(&a["fury"]["adaptiveAtFull"]),
            value,
            "{owned:?} {}",
            a["fury"]
        );
        assert!(a["cards"][0]["conflict"].is_null());
    }
    for (cid, id) in [(22, 2018), (79, 1004), (81, 3063), (121, 3063), (238, 3063)] {
        let a = recommendation(cid, json!({"offer":[id]}));
        assert!(
            a["cards"][0]["conflict"].is_null(),
            "{cid} {}",
            a["cards"][0]
        );
    }
}
#[test]
fn catalog_and_patch_provenance() {
    let data = crate::snapshot();
    let db = &data["db"];
    let rules = mayhem_rules();
    assert_eq!(rules["patch"], db["gamePatch"]);
    assert_eq!(list(&rules["bands"]).len(), 13);
    for band in list(&rules["bands"]) {
        let request = json!({"headliner":band});
        assert_eq!(recommendation(22, request.clone())["headliner"], *band);
        assert_eq!(
            recommendation(22, json!({"mode":"aram","headliner":band}))["headliner"],
            ""
        );
    }
    assert_eq!(role_keys("FIGHTER|ASSASSIN"), ["fighter", "assassin"]);
    assert_eq!(role_keys("SLAYER|CONTROLLER"), ["assassin", "support"]);
    for r in data["details"].as_object().unwrap().values() {
        assert!(
            list(&r["aram"]["lastItems"])
                .iter()
                .all(|it| it["play"].is_number()
                    && it["win"].is_number()
                    && it["pick_rate"].is_number())
        );
    }
    let rows = rules["changes"].as_object().unwrap();
    assert_eq!(rows.len(), 77);
    assert_eq!(
        rows.values()
            .filter(|r| r["modifiers"].as_object().is_some_and(|m| !m.is_empty()))
            .count(),
        66
    );
    assert_eq!(db["champ"]["22"]["balance"]["dmg_dealt"], 1.05);
    assert_eq!(f(&db["champ"]["22"]["mayhemBalance"]["dmg_dealt"]), 1.);
    let a = db["aug"].as_object().unwrap();
    assert_eq!(a.len(), 241);
    assert_eq!(a.values().filter(|r| valid_augment(r)).count(), 237);
    assert_eq!(
        a.values()
            .filter(|r| !r["mech"]["levelData"].is_null())
            .count(),
        14
    );
    assert_eq!(
        a.values()
            .filter(|r| r["mech"]["curves"]
                .as_object()
                .is_some_and(|v| !v.is_empty()))
            .count(),
        7
    );
    assert_eq!(
        a.values()
            .chain(db["disabledAugments"].as_object().unwrap().values())
            .filter(|v| !s(&v["text"]).is_empty())
            .count(),
        243
    );
    for id in ["2109", "1343", "3176", "3170", "3171", "3172", "3173"] {
        assert!(!valid_augment(&db["aug"][id]));
    }
    for id in ["2134", "2080", "2126"] {
        assert_eq!(db["aug"][id]["availability"], "unobserved");
    }
    let mut stale = [0; 2];
    for r in data["details"].as_object().unwrap().values() {
        for t in r["stats"]
            .as_object()
            .unwrap()
            .values()
            .filter(|r| r["winRateGamePatch"].is_string())
        {
            assert!(t["winRateDate"].is_string() && t["winRateSource"].is_string());
            stale[0] += usize::from(freshness(t, &db["gamePatch"]) == 0.25);
        }
        for t in list(&r["trios"]) {
            assert!(t["date"].is_string() && t["source"].is_string());
            stale[1] += usize::from(freshness(t, &db["gamePatch"]) == 0.25);
        }
    }
    assert_eq!(stale, [755, 46]);
}
#[test]
fn level_and_mode_stats() {
    let db = &crate::snapshot()["db"];
    for id in [84, 10, 33, 412, 44, 516, 53, 89] {
        assert_eq!(
            db["champ"][id.to_string()]["damageProfile"],
            "Magic",
            "{id}"
        );
    }
    assert_eq!(db["champ"]["145"]["damageProfile"], "Mixed");
    let a = recommendation(22, json!({"level":21,"enemies":[{"id":22,"level":21}]}));
    let b = recommendation(
        22,
        json!({"level":21,"mode":"aram","enemies":[{"id":22,"level":21}]}),
    );
    assert_eq!(a["botrkPct"], json!([9, 6]));
    assert_eq!(b["botrkPct"], json!([12, 10]));
    assert_eq!(f(&a["globalStats"]["hp"]), 400.);
    assert_eq!(f(&a["globalStats"]["regen"]), 0.10);
    assert!(
        (f(&a["enemyAnalysis"]["targetMr"])
            - f(&b["enemyAnalysis"]["targetMr"])
            - 25.
            - 1.1 * (20. * 1.0525 - 17.))
            .abs()
            < 1e-6
    );
    assert_eq!(enemy::global(&db["champ"]["245"], 21., true).hp, 600.);
    for (cid, field) in [
        (517, "healCount"),
        (106, "healCount"),
        (5, "healCount"),
        (888, "shieldCount"),
        (910, "shieldCount"),
        (3, "shieldCount"),
        (360, "healCount"),
    ] {
        let a = recommendation(22, json!({"enemies":[{"id":cid}]}));
        assert_eq!(
            a["enemyAnalysis"][field],
            u64::from(!matches!(cid, 3 | 360)),
            "{cid}"
        );
    }
    assert_eq!(
        recommendation(22, json!({"enemies":[{"id":360,"owned":[3072]}]}))["enemyAnalysis"]["healCount"],
        1
    );
}

#[test]
fn attached_rewards_are_slot_specific() {
    let base = recommendation(222, json!({"offer":[1022,1053,1018]}));
    let gold = recommendation(
        222,
        json!({"offer":[1022,1053,1018],"headliner":"Debonair Zed","offer_gold":[750,0,350]}),
    );
    assert_eq!(gold["cards"][0]["gold"], 750);
    assert_eq!(gold["cards"][1]["score"], base["cards"][1]["score"]);
    assert!((f(&gold["cards"][0]["score"]) - f(&base["cards"][0]["score"]) - 6.).abs() < 1e-8);
    let stickers = recommendation(
        222,
        json!({"offer":[1022,1053,1018],"headliner":"HEARTSTEEL","stickers":["Yone"],"collected":["Sett"]}),
    );
    assert_eq!(stickers["cards"][0]["sticker"], "Yone");
    assert_eq!(stickers["stickerHistory"], json!(["Sett"]));
    assert!(stickers["cards"][1]["sticker"].is_null());
}
