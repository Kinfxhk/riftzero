use super::*;
// Compact ARAMGG 16.24.6 and OP.GG 16.24 test data. Each row holds champion ID,
// ordered core, and (item ID, pick rate, win rate, games) observations.
fn fixture(id: u64) -> V {
    static ROWS: std::sync::OnceLock<V> = std::sync::OnceLock::new();
    let rows = ROWS.get_or_init(|| serde_json::from_str(include_str!("roster.test.json")).unwrap());
    let row = list(rows).iter().find(|r| r[0] == id).unwrap();
    let items = list(&row[2])
        .iter()
        .map(|i| json!({"id":i[0],"pickRate":i[1],"winRate":i[2],"games":i[3]}))
        .collect::<Vec<_>>();
    json!({"id":id,"items":items,"aram":{"core":row[1]},"patch":"16.24.6"})
}
#[test]
fn roster_audit() {
    let seed = crate::snapshot();
    let db = &seed["db"];
    let dir = std::env::var("RZ_AUDIT_DIR").ok();
    let mut simulations = 0;
    let mut counts = [0usize; 9];
    for (cid, champ) in db["champ"].as_object().unwrap() {
        let det = if let Some(folder) = &dir {
            let read = |key: &str| {
                serde_json::from_slice::<V>(&std::fs::read(format!("{folder}/{key}.json")).unwrap())
                    .unwrap()
            };
            let gg = read(cid);
            let op = read(&format!("op{cid}"));
            assert_eq!(gg["championId"], champ["id"]);
            assert_eq!(op["data"]["summary"]["id"], champ["id"]);
            detail(&gg, &op, champ)
        } else {
            fixture(n(&champ["id"]))
        };
        let ctx = Context::new(db, &det, &json!({}));
        let path = ids(&ctx.pivot()["path"]);
        let share = f(&ctx.active_style()["share"]);
        let low = share < 0.08 && share > 0.;
        let traps = [30, 134, 84, 68].contains(&n(&champ["id"])) && path.contains(&3031);
        let adapt = ids(&Context::new(db, &det, &json!({"picked":[1205]})).pivot()["path"]);
        let bad = champ["mana"] != "魔力" && adapt.contains(&3004);
        let first = path.first().copied().unwrap_or_default();
        let evolved = path.iter().any(|i| matches!(i, 3040 | 3042 | 3121));
        let doubles = path
            .iter()
            .take(3)
            .filter(|i| matches!(i, 6655 | 2503 | 3118))
            .count()
            > 1;
        let lowelig = ctx
            .styles
            .iter()
            .any(|st| st.health.auto_eligible && st.share < 0.08);
        for (c, b) in counts.iter_mut().zip([
            low,
            lowelig,
            traps,
            bad,
            evolved,
            doubles,
            first == 3031,
            first == 3089,
            first == 6333,
        ]) {
            *c += usize::from(b)
        }
        assert!(!path.is_empty(), "{cid}");
        assert!(ctx.active.id != Enchanter || cid != "99");
        for a in db["aug"].as_object().unwrap().values() {
            simulations += 1;
            let route = ctx.route(a);
            assert!(!ids(&route["core"]).contains(&3041));
            let preview = ids(&route["core"]);
            if a["id"] == 1134 {
                assert!(!preview.contains(&3085), "{cid}");
                let plan = Context::new(db, &det, &json!({"picked":[1134]})).pivot();
                for field in ["starter", "boots", "core", "late", "counter", "path"] {
                    assert!(!ids(&plan[field]).contains(&3085), "{cid} {field}");
                }
            }
            assert_ne!(preview.first(), Some(&3089), "{cid} {}", a["id"]);
            assert!(
                !preview
                    .iter()
                    .any(|i| matches!(i, 3070 | 3134 | 3040 | 3042 | 3121))
            );
            assert!(champ["mana"] == "魔力" || !preview.contains(&3004));
            if !matches!(n(&a["id"]), 1311 | 1056) {
                assert!(
                    preview
                        .iter()
                        .filter(|i| matches!(i, 6655 | 2503 | 3118))
                        .count()
                        <= 1
                );
            }
        }
    }
    assert_eq!(db["champ"].as_object().unwrap().len(), 173);
    assert_eq!(db["aug"].as_object().unwrap().len(), 244);
    assert_eq!(simulations, 42212);
    assert_eq!(counts, [0; 9]);
    println!(
        "RESULTS low winners/low eligible champs/IE traps/manaless adapt/evolved/double chapter/IE first/DC first/DD first {counts:?}"
    );
}

fn result(id: u64, p: V) -> V {
    analyze(&crate::snapshot()["db"], &fixture(id), &p)
}
fn path(id: u64, p: V) -> Vec<u64> {
    ids(&result(id, p)["build"]["path"])
}
#[test]
fn classifications_and_observed_only() {
    for (id, style) in [
        (123430, ApBurst),
        (6657, ApBurst),
        (3003, ApBurst),
        (3040, ApBurst),
        (3004, Lethality),
        (3042, Lethality),
        (3119, Tank),
        (3121, Tank),
    ] {
        assert_eq!(
            item_style(id, &crate::snapshot()["db"]["item"][id.to_string()]),
            Some(style)
        );
    }
    let db = &crate::snapshot()["db"];
    let det = json!({"id":99,"items":[{"id":6655,"pickRate":1.}]});
    assert_eq!(
        analyze(db, &det, &json!({}))["build"]["core"],
        json!([6655])
    );
}
#[test]
fn ordered_opgg_cores() {
    for (id, core) in [
        (99, vec![6655, 4646, 3089]),
        (134, vec![6655, 4646, 3089]),
        (61, vec![6655, 4646, 3089]),
        (103, vec![6655, 4646, 3089]),
        (222, vec![3032, 3085, 3031]),
        (81, vec![3078, 3004, 3161]),
        (157, vec![3153, 123430, 6333, 3031]),
        (777, vec![3153, 123430, 6333, 3031]),
        (82, vec![4633, 3116, 3065]),
        (122, vec![3078, 6333]),
        (266, vec![6692, 6333]),
        (50, vec![6657, 3116, 3065]),
    ] {
        let got = path(id, json!({}));
        assert!(got.starts_with(&core), "{id} {got:?}");
    }
}
#[test]
fn upgrade_locks_and_timing() {
    for (id, aug, expected) in [
        (222, 1336, vec![3032, 3031]),
        (222, 1320, vec![6676]),
        (54, 1152, vec![3084]),
        (99, 1156, vec![6655, 3089, 3157]),
        (8, 1156, vec![3157, 3089]),
        (99, 1318, vec![6655, 3157]),
        (54, 1319, vec![3068]),
        (54, 1361, vec![3068, 6664]),
        (16, 1379, vec![124011]),
        (99, 1996, vec![3100]),
        (222, 1996, vec![3078]),
        (54, 1996, vec![6662]),
        (266, 2140, vec![3074]),
        (266, 2141, vec![3074, 6698, 3748]),
        (122, 2143, vec![6610]),
        (122, 2157, vec![3078, 6333]),
        (99, 3150, vec![6655, 4646]),
        (8, 3150, vec![4646]),
    ] {
        let got = path(id, json!({"picked":[aug]}));
        assert!(got.starts_with(&expected), "{id} {aug}: {got:?}");
        let sim = result(id, json!({"offer":[aug]}));
        assert_eq!(
            ids(&sim["cards"][0]["route"]["core"]),
            got.iter().copied().take(3).collect::<Vec<_>>()
        );
    }
    assert_eq!(
        path(54, json!({"picked":[1319],"enemies":[{"id":99}]}))[0],
        6664
    );
    assert_eq!(path(222, json!({"picked":[1047]}))[0], 3031);
    for p in [
        json!({"owned":[3032]}),
        json!({"owned":[6676]}),
        json!({"picked":[1047]}),
        json!({"crit":0.5}),
    ] {
        let mut input = p;
        input["offer"] = json!([1336]);
        assert_eq!(result(222, input)["cards"][0]["route"]["core"][0], 3031);
    }
    let r = result(54, json!({"owned":[3084,2502,3075],"picked":[1152]}));
    assert!(ids(&r["build"]["path"]).contains(&3084));
    let late = result(54, json!({"owned":[3065,2502,3075],"picked":[1152]}));
    assert!(s(&late["build"]["notes"][0]).contains("後期"));
}
#[test]
fn generic_conversions_and_mana() {
    for aug in [1311, 1056] {
        assert!(
            path(99, json!({"picked":[aug]}))
                .iter()
                .take(2)
                .all(|i| matches!(i, 3003 | 6657 | 2503 | 3118))
        );
    }
    for id in [8, 82, 84, 55, 68, 85] {
        assert!(!path(id, json!({"picked":[1205]})).contains(&3004));
    }
    for id in [238, 122, 266] {
        assert!(!path(id, json!({"picked":[1206]})).contains(&3115));
    }
    for id in [99, 134, 61, 103] {
        assert!(path(id, json!({"picked":[1095]})).starts_with(&[6655, 4645, 3089]));
        let jg = path(id, json!({"picked":[1048]}));
        assert!(jg.starts_with(&[6655, 4645, 3089]), "{id} {jg:?}");
        // Pure Jeweled Gauntlet unlocks IE only as late slot 4-5 capstone, never slots 1-3.
        assert!(!jg[..3].contains(&3031), "{id} {jg:?}");
        assert!(jg[3..].contains(&3031), "{id} {jg:?}");
        // ADAPt ONLY (no Jeweled Gauntlet) keeps IE out of mage builds.
        let adapt_only = result(id, json!({"picked":[1205]}));
        assert!(!ids(&adapt_only["build"]["path"]).contains(&3031));
        assert!(
            list(&adapt_only["build"]["decisions"])
                .iter()
                .any(|d| s(&d["title"]).contains("物攻→魔攻"))
        );
        // ADAPt + Jeweled Gauntlet unlocks IE immediately in core slot 2/3 after opener.
        let combo = path(id, json!({"picked":[1205, 1048]}));
        assert!(combo.starts_with(&[6655, 3031, 3089]), "{id} {combo:?}");
        assert!(path(id, json!({"picked":[1002]})).starts_with(&[6655, 3157]));
    }
    let esc_warn = result(99, json!({"offer":[1206]}));
    assert!(
        list(&esc_warn["cards"][0]["notes"])
            .iter()
            .any(|n| s(n).contains("魔攻→物攻") && s(n).contains("AP清零"))
    );
    for id in [22, 30, 238] {
        let p = path(id, json!({"picked":[1004]}));
        assert!(!p.contains(&3118) && !p.contains(&6696));
    }
}
#[test]
fn enemy_scores_and_threats() {
    let check = |extras: V| {
        let mut p = extras;
        p["offer"] = json!([1195]);
        result(222, p)
    };
    let base = check(json!({}));
    let score = |r: &V| f(&r["cards"][0]["score"]);
    let soft = check(json!({"enemies":[{"id":51}]}));
    assert_eq!(score(&base), score(&soft));
    assert!(s(&soft["cards"][0]["notes"][0]).contains("中型"));
    for (ids, delta) in [(&[31][..], 4.), (&[17, 18, 45], -6.), (&[245, 51, 222], 0.)] {
        let enemies = ids.iter().map(|id| json!({"id":id})).collect::<Vec<_>>();
        assert_eq!(
            score(&check(json!({"enemies":enemies}))) - score(&base),
            delta
        );
    }
    for id in [222, 99] {
        let p = path(id, json!({"enemies":[{"id":51}]}));
        assert!(!p[..3].iter().any(|i| matches!(i, 3036 | 3135 | 6694)));
        assert!(matches!(p[3], 3036 | 3135));
    }
    for p in [
        json!({"enemies":[{"id":51,"owned":[3084]}]}),
        json!({"enemies":[{"id":54},{"id":57}]}),
        json!({"enemyThreats":{"giant":true}}),
    ] {
        let r = check(p.clone());
        assert_eq!(
            score(&r) - score(&base),
            if p["enemies"][0]["id"] == 51 { 4. } else { 12. }
        );
        assert_eq!(r["build"]["core"][2], 3036);
        assert_eq!(path(99, p)[2], 6653);
    }
    let r = check(json!({"enemies":[{"id":16},{"id":8}]}));
    assert_eq!(r["build"]["core"][2], 3033);
    assert!(!ids(&r["build"]["path"]).contains(&3036));
    assert_eq!(path(99, json!({"enemyThreats":{"resist":true}}))[2], 3135);
    assert_eq!(path(222, json!({"enemyThreats":{"shield":true}}))[2], 6695);
    assert_eq!(
        path(
            222,
            json!({"enemies":[{"id":51,"owned":[6673]},{"id":81,"owned":[3040]}]})
        )[2],
        6695
    );
    let r = check(
        json!({"enemies":[{"id":51,"deaths":8},{"id":99,"kills":14,"assists":5,"level":16,"owned":[3089]}]}),
    );
    assert!(n(&r["enemyAnalysis"]["apPct"]) >= 70);
    for (id, boot, def) in [(134, 3111, 2504), (51, 3047, 3143)] {
        let r = result(54, json!({"style":"tank","enemies":[{"id":id}]}));
        assert_eq!(r["build"]["boots"][0], boot);
        assert_eq!(r["build"]["core"][2], def);
    }
}
#[test]
fn curated_counters_and_upgrades() {
    assert_eq!(
        path(236, json!({"style":"ap_burst","picked":[1318]}))[1],
        3157
    );
    assert_eq!(
        path(
            236,
            json!({"style":"ap_burst","enemyThreats":{"heal":true}})
        )[2],
        3165
    );
    assert_eq!(
        path(
            222,
            json!({"style":"lethality","enemyThreats":{"shield":true}})
        )[2],
        6695
    );
}
#[test]
fn tear_equivalence_in_preview_and_plan() {
    for (id, precursor, evolved) in [(69, 3003, 3040), (81, 3004, 3042), (57, 3119, 3121)] {
        let run = |item: u64| result(id, json!({"owned":[item],"offer":[1002]}));
        let r = run(evolved);
        assert_eq!(r, run(precursor));
        assert!(!ids(&r["cards"][0]["route"]["core"]).contains(&precursor));
        assert!(!ids(&r["build"]["path"]).contains(&evolved));
    }
}
#[test]
fn owned_hybrid_openers_continue_and_upgrades_combine() {
    for (id, owned, next) in [
        (157, 3153, 123430),
        (777, 3153, 123430),
        (81, 3078, 3004),
        (50, 6657, 3116),
        (82, 4633, 3116),
    ] {
        let r = path(id, json!({"owned":[owned]}));
        assert_eq!(r.iter().find(|i| **i != owned), Some(&next), "{id}: {r:?}");
    }
    assert!(path(222, json!({"picked":[1336,1320]})).starts_with(&[6676, 3031]));
    let r = result(222, json!({"crit":0.5,"offer":[1047]}));
    assert_eq!(
        r["cards"][0]["route"]["core"],
        result(222, json!({"crit":0.5,"picked":[1047]}))["build"]["core"]
    );
}
#[test]
fn blossom_requires_a_purchasable_catalog_entry() {
    let mut db = crate::snapshot()["db"].clone();
    db["item"]["124011"]["purchasable"] = json!(false);
    let out = analyze(&db, &fixture(16), &json!({"picked":[1379]}));
    assert!(!ids(&out["build"]["path"]).contains(&124011));
}

#[test]
fn rite_is_a_mayhem_crit_anchor_only_for_the_wind_brothers() {
    let db = &crate::snapshot()["db"];
    assert_eq!(planner::item_crit(db, 123430), 0.25);
    assert_eq!(planner::item_crit(&V::Null, 123430), 0.25);
    for champ in db["champ"].as_object().unwrap().values() {
        let cid = n(&champ["id"]);
        for mayhem in [false, true] {
            let expected = if mayhem && matches!(cid, 157 | 777) {
                Crit
            } else {
                ApBurst
            };
            assert_eq!(
                champion_item_style(
                    123430,
                    &db["item"]["123430"],
                    pure_marksman(champ),
                    cid,
                    mayhem
                ),
                Some(expected)
            );
        }
    }
    for cid in [157, 777] {
        let build = &result(cid, json!({"owned":[3153,123430]}))["build"];
        assert_eq!(build["crit"], 0.5);
        let items = ids(&build["path"]);
        assert!(items.contains(&3031));
        assert_eq!(
            items
                .iter()
                .map(|id| planner::item_crit(db, *id))
                .sum::<f64>(),
            0.5
        );
        assert!(!path(cid, json!({"mode":"aram"})).contains(&123430));
    }
    for cid in [30, 134, 84, 68] {
        assert!(!path(cid, json!({})).contains(&3031));
    }
}

#[test]
fn decision_cards_match_path_and_queue() {
    let checks = |id, p: V| {
        let result = result(id, p);
        let cards = list(&result["build"]["decisions"]);
        assert!(!cards.is_empty() && cards.len() <= 3);
        cards
            .iter()
            .map(|v| s(&v["rule"]))
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert!(checks(54, json!({"style":"tank","picked":[1152]})).contains("10%"));
    let classic = analyze(
        &crate::snapshot()["db"],
        &json!({"id":54,"aram":{"core":[3084,2502,3075]}}),
        &json!({"mode":"aram","style":"tank"}),
    );
    assert!(s(&classic["build"]["decisions"][0]["rule"]).contains("經典 450"));
    assert!(
        checks(
            54,
            json!({"style":"tank","enemies":[{"id":51,"owned":[3036]}]})
        )
        .contains("35%")
    );
    let adc = checks(222, json!({"picked":[1320],"enemyThreats":{"heal":true}}));
    for term in ["800G", "40%", ">64", ">41", "偏誤"] {
        assert!(adc.contains(term), "{adc}");
    }
    let mage = checks(99, json!({}));
    for term in [">90", "40%", "2,165"] {
        assert!(mage.contains(term), "{mage}");
    }
    let ashe = path(22, json!({"style":"ult_haste"}));
    assert!(ashe.starts_with(&[3118, 4628, 6696]) && !ashe.contains(&4005));
    assert!(!health::legal(&crate::snapshot()["db"], 3041));
}
