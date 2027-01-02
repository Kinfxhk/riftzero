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
fn audit_plan(db: &V, plan: &V, aug: u64, cid: &str) {
    let banned: &[u64] = match aug {
        1134 => &[3085],
        1004 => &[3118, 6696, 3073],
        3063 | 1325 => &[3084, 3083],
        _ => &[],
    };
    assert!(!list(&plan["path"]).is_empty(), "empty {cid}/{aug}");
    for field in ["starter", "boots", "core", "late", "counter", "path"] {
        let mut seen = HashSet::new();
        for id in ids(&plan[field]) {
            assert!(
                db["item"][id.to_string()].is_object()
                    && health::legal(db, id, true)
                    && !banned.contains(&id),
                "invalid {cid}/{aug} {field} {id}"
            );
            if field != "starter" {
                assert!(seen.insert(id), "duplicate {cid}/{aug} {field} {id}");
            }
            if field == "path" {
                assert!(
                    f(&db["item"][id.to_string()]["price"]) >= 2000.
                        && !matches!(id, 3070 | 3134 | 3040 | 3042 | 3121 | 2530),
                    "invalid purchase {cid}/{aug} {id}"
                );
            }
        }
    }
}

#[test]
fn roster_audit() {
    let seed = crate::snapshot();
    let db = &seed["db"];
    let dir = std::env::var("RZ_AUDIT_DIR").ok();
    let mut simulations = 0;
    let mut enabled = 0;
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
        let share = f(&ctx.active_style(&ctx.pivot())["share"]);
        let low = share < 0.08 && share > 0.;
        let traps = [30, 134, 84, 68].contains(&n(&champ["id"])) && path.contains(&3031);
        let adapt = ids(&Context::new(db, &det, &json!({"picked":[1205]})).pivot()["path"]);
        let bad = !uses_mana(champ) && adapt.contains(&3004);
        let first = path.first().copied().unwrap_or_default();
        let evolved = path.iter().any(|i| matches!(i, 3040 | 3042 | 3121 | 2530));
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
            let id = n(&a["id"]);
            let preview = ids(&route["core"]);
            let after = Context::new(db, &det, &json!({"picked":[id]}));
            let plan = after.pivot();
            audit_legality(&after, &plan);
            if !valid_augment(a) {
                assert!(matches!(id, 3170..=3173));
                assert!(route.is_null());
                assert_eq!(ids(&plan["path"]), path);
                audit_plan(db, &plan, id, cid);
                continue;
            }
            enabled += 1;
            assert_eq!(route["core"], plan["core"], "preview {cid}/{id}");
            audit_plan(db, &plan, id, cid);
            assert_ne!(preview.first(), Some(&3089), "{cid} {}", a["id"]);
            assert!(
                !preview
                    .iter()
                    .any(|i| matches!(i, 3070 | 3134 | 3040 | 3042 | 3121 | 2530))
            );
            assert!(uses_mana(champ) || !preview.contains(&3004));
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
    assert_eq!(db["aug"].as_object().unwrap().len(), 241);
    assert_eq!(simulations, 41693);
    assert_eq!(enabled, 41001);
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
fn classifications_and_sparse_observation_priority() {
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
    let build = &analyze(db, &det, &json!({}))["build"];
    assert_eq!(build["core"][0], 6655);
    assert_eq!(ids(&build["finalSlots"]).len(), 6);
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
        assert!(!p.contains(&3118) && !p.contains(&6696) && !p.contains(&3073));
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
            (score(&r) - score(&base)).round(),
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
        let mut original = run(precursor);
        assert!(ids(&r["build"]["finalSlots"]).contains(&evolved));
        assert!(ids(&original["build"]["finalSlots"]).contains(&precursor));
        original["build"]["finalSlots"] = r["build"]["finalSlots"].clone();
        assert_eq!(r, original);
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
    for term in ["90", "500 + 2 AP", "高 AP 係數", "40%", "2,165"] {
        assert!(mage.contains(term), "{mage}");
    }
    let ashe = path(22, json!({"style":"ult_haste"}));
    assert!(ashe.starts_with(&[3118, 4628, 6696]) && !ashe.contains(&4005));
    assert!(!health::legal(&crate::snapshot()["db"], 3041, true));
}

#[test]
fn every_curated_route_handles_every_augment() {
    let db = &crate::snapshot()["db"];
    assert_eq!(offmeta::catalog().len(), 81);
    for build in offmeta::catalog() {
        let cid = build.champ_id;
        let det = fixture(cid);
        for a in db["aug"].as_object().unwrap().values() {
            let id = n(&a["id"]);
            let ctx = Context::new(db, &det, &json!({"style":build.style,"picked":[id]}));
            assert_eq!(ctx.active.id, build.style, "{cid}/{id}");
            let plan = ctx.pivot();
            audit_legality(&ctx, &plan);
            assert_eq!(plan["runes"], build.runes);
            audit_plan(db, &plan, id, &cid.to_string());
        }
    }
}

#[test]
fn symphony_and_dynamic_uncaps_and_crit_typo() {
    let db = &crate::snapshot()["db"];
    let d = fixture(222);
    let c = Context::new(
        db,
        &d,
        &json!({"picked":[1079],"speed":4.95,"style":"crit"}),
    );
    assert!(c.as_capped);
    assert_eq!(c.as_cap, 5.);
    assert_eq!(
        speed_cap(true, &[&json!({"mech":{"dv":{"ASCap":6.0}}})]),
        6.0
    );
    assert_eq!(
        speed_cap(true, &[&json!({"mech":{"dv":{"ASCap":2.5}}})]),
        5.0
    );
    assert_eq!(crit(&json!({"mech":{"dv":{"CrtiChance":0.3}}}), 0.), 0.3);
    assert_eq!(
        result(222, json!({"picked":[2010,1415,3123]}))["build"]["crit"],
        0.75
    );
}

#[test]
fn basics_blocks_ult_routes_and_all_three_items() {
    for cid in [
        36, 17, 23, 30, 54, 32, 85, 9, 360, 10, 44, 203, 26, 888, 518, 55,
    ] {
        let out = result(cid, json!({"offer":[1004]}));
        assert_eq!(out["cards"][0]["conflict"], "禁用大絕衝突", "{cid}");
    }
    let out = result(
        22,
        json!({"style":"ult_haste","picked":[1004,3060],"owned":[3118,6696,3073]}),
    );
    audit_plan(&crate::snapshot()["db"], &out["build"], 1004, "22");
}

#[test]
fn carry_haste_breakpoints_and_preview() {
    let db = &crate::snapshot()["db"];
    let d = fixture(99);
    for (picked, total, penalty) in [
        (vec![1068], 60., 12.),
        (vec![1068, 1103], 110., 16.),
        (vec![1030], 120., 16.),
    ] {
        let mut c = Context::new(
            db,
            &d,
            &json!({"picked":picked,"style":"ap_burst","ap":400}),
        );
        assert_eq!(c.aug_haste, total);
        let card = c.score(&db["aug"]["1150"]);
        assert!(s(&card["notes"][0]).contains("空有CD冇力"));
        let build = c.pivot();
        assert_eq!(build["boots"][0], 3020);
        assert_eq!(build["decisions"][0]["title"], "加速邊際效益");
        assert!(ids(&build["core"]).ends_with(&[4645, 3089]));
        c.aug_haste = 0.;
        let baseline = c.score(&db["aug"]["1150"]);
        assert!((f(&baseline["score"]) - f(&card["score"]) - penalty).abs() < 1e-6);
    }
    let c = Context::new(db, &d, &json!({"style":"ap_burst"}));
    assert_eq!(
        c.route(&db["aug"]["1068"])["core"],
        result(99, json!({"style":"ap_burst","picked":[1068]}))["build"]["core"]
    );
    let adc = result(222, json!({"style":"crit","picked":[1068],"offer":[1150]}));
    assert_eq!(adc["build"]["boots"][0], 3006);
    assert!(ids(&adc["build"]["core"]).contains(&3031));
    assert!(s(&adc["cards"][0]["notes"][0]).contains("邊際遞減"));
    let open = result(222, json!({"style":"crit","offer":[1068]}));
    assert!(s(&open["cards"][0]["notes"][0]).contains("純減CD"));
}

#[test]
fn utility_haste_and_kit_exceptions() {
    for (cid, aug) in [
        (37, 1103),
        (35, 1150),
        (22, 2087),
        (246, 2123),
        (30, 1088),
        (23, 1088),
        (85, 1088),
        (54, 1088),
        (21, 1113),
        (45, 1030),
        (103, 1030),
        (1, 1030),
    ] {
        let card = &result(cid, json!({"picked":[1068],"offer":[aug]}))["cards"][0];
        assert!(
            !card["notes"].to_string().contains("邊際遞減"),
            "{cid}/{aug}"
        );
    }
    for a in [3060, 1045, 1098] {
        let card = &result(99, json!({"picked":[1068,a],"offer":[1103]}))["cards"][0];
        assert!(!card["notes"].to_string().contains("邊際遞減"));
    }
}

#[test]
fn one_hit_wonder_reverses_haste_priority() {
    for (cid, style, items) in [
        (99, "ap_burst", vec![2503, 4628]),
        (22, "ult_haste", vec![3118, 4628]),
        (222, "crit", vec![3161, 3071, 6696]),
    ] {
        let out = result(
            cid,
            json!({"style":style,"picked":[3060,1068],"offer":[1103]}),
        );
        let b = &out["build"];
        assert_eq!(b["boots"][0], 3158);
        if style != "crit" {
            for item in [2503, 3118, 4628] {
                assert!(ids(&b["path"]).contains(&item), "{cid} {item} {b}");
            }
        }
        assert!(ids(&b["core"]).starts_with(&items), "{cid} {b}");
        assert!(s(&b["decisions"][0]["title"]).contains("一片歌手"));
        assert!(!b["decisions"].to_string().contains("邊際效益"));
        assert_ne!(out["cards"][0]["tier"], "高聯動三件組");
    }
}

#[test]
fn attack_speed_conversions_and_conflicts() {
    for cid in [236, 41, 110, 22] {
        let out = result(cid, json!({"offer":[3018]}));
        let note = s(&out["cards"][0]["notes"][0]);
        assert!(note.contains(if matches!(cid, 236 | 41) {
            "吃滿暴傷"
        } else {
            "沒收75%"
        }));
        let b = &result(cid, json!({"picked":[3018]}))["build"];
        assert!(ids(&b["path"]).starts_with(&[3032, 3031]));
        assert_eq!(b["boots"][0], 3006);
    }
    for cid in [157, 777, 119, 202, 266] {
        let out = result(cid, json!({"offer":[3058]}));
        assert_eq!(out["cards"][0]["conflict"], "沒收全部額外物攻", "{cid}");
        assert_eq!(
            path(cid, json!({"picked":[3058,1336]})),
            [3153, 3091, 3124, 3115, 6672]
        );
    }
    for cid in [887, 268, 222] {
        let out = result(cid, json!({"offer":[2018]}));
        assert_eq!(out["cards"][0]["conflict"], "沒收全部攻速", "{cid}");
    }
    assert!(path(99, json!({"picked":[2018]})).contains(&3115));
}

#[test]
fn explicit_exodia_is_symmetric_and_conflicts_win() {
    for (a, b) in [
        (1058, 1225),
        (3016, 1225),
        (3016, 1029),
        (1058, 1029),
        (1058, 1087),
        (3016, 2010),
        (2018, 1022),
        (2018, 3085),
        (2018, 3060),
        (3060, 1030),
        (3051, 1311),
        (1092, 2127),
        (1092, 1045),
        (2127, 1036),
    ] {
        for (pick, offer) in [(a, b), (b, a)] {
            let out = result(
                99,
                json!({"style":"ap_burst","picked":[pick],"offer":[offer]}),
            );
            assert_ne!(out["cards"][0]["tier"], "高聯動三件組", "{pick}/{offer}");
            assert_eq!(out["cards"][0]["synergy"], true);
        }
    }
    let adc = result(222, json!({"style":"crit","picked":[1022],"offer":[2018]}));
    assert_eq!(adc["cards"][0]["tier"], "避雷");
    for id in [1058, 3016] {
        assert!(path(11, json!({"picked":[id]})).starts_with(&[3124, 3153]));
    }
    for id in [157, 777] {
        assert!(
            path(id, json!({"style":"crit","picked":[1058]})).starts_with(&[3153, 123430, 3031])
        );
    }
    for (p, expected) in [(vec![], "3%"), (vec![1134], "6%")] {
        let card = &result(202, json!({"picked":p,"offer":[3016]}))["cards"][0];
        assert!(s(&card["notes"][0]).contains(expected));
    }
}

#[test]
fn cross_class_and_conversion_purchases() {
    for (cid, style, aug, prefix) in [
        (17, "ap_burn", 1029, vec![3115, 3100]),
        (55, "ap_burst", 1029, vec![3115, 3100]),
        (54, "tank", 1029, vec![3084, 3748]),
        (122, "bruiser", 1029, vec![3153, 3078]),
        (29, "ap_burst", 1129, vec![3115, 3100, 3089]),
        (24, "ap_burst", 1054, vec![3115, 3124, 3146, 3089]),
        (8, "ap_burst", 3059, vec![3003, 6655]),
        (13, "ap_burst", 3051, vec![3003, 3110]),
        (36, "tank", 1015, vec![3083, 3065, 2502]),
        (16, "enchanter", 1015, vec![6617, 6621]),
        (44, "tank", 1324, vec![6665, 3110, 3065, 3190]),
        (17, "ap_burn", 1092, vec![2503, 4645, 6653]),
        (54, "tank", 1092, vec![3068]),
        (99, "ap_burst", 3123, vec![6655, 4645, 3089, 3031]),
        (50, "ap_burst", 1332, vec![4633, 3003, 3065]),
    ] {
        let got = path(cid, json!({"style":style,"picked":[aug]}));
        assert!(got.starts_with(&prefix), "{cid}/{aug} {got:?}");
    }
    for aug in [1084, 1028] {
        let out = result(54, json!({"picked":[aug]}));
        assert!(out["build"]["notes"].to_string().contains("可延後穿透裝"));
    }
}

#[test]
fn hp_conflicts_override_quests_and_tank_pivots() {
    for aug in [3063, 1325] {
        for cid in [36, 54] {
            let out = result(cid, json!({"style":"tank","offer":[aug]}));
            assert_eq!(out["cards"][0]["tier"], "避雷");
            let picked = result(cid, json!({"style":"tank","picked":[1152,1029,1015,aug]}));
            audit_plan(
                &crate::snapshot()["db"],
                &picked["build"],
                aug,
                &cid.to_string(),
            );
        }
        let out = result(
            99,
            json!({"style":"ap_burst","picked":[1041],"offer":[aug]}),
        );
        assert_eq!(out["cards"][0]["tier"], "避雷");
    }
}

#[test]
fn capped_tickle_monster_preserves_on_hit_effects_only() {
    let out = result(157, json!({"picked":[3058],"speed":4.95,"style":"crit"}));
    let b = &out["build"];
    assert_eq!(b["capped"], true);
    assert_eq!(b["path"], json!([3153, 3091, 3124, 3115, 6665]));
    assert!(!ids(&b["boots"]).contains(&3006));
    assert!(b["notes"].to_string().contains("僅取裝備命中效果"));
}

#[test]
fn five_locales_preserve_roster_scores_and_builds() {
    use crate::i18n::Locale;
    let mut expected = None;
    for locale in Locale::ALL {
        let mut db = crate::snapshot()["db"].clone();
        localize(&mut db, locale);
        let mut results = std::collections::BTreeMap::new();
        for (id, champ) in db["champ"].as_object().unwrap() {
            let detail = fixture(n(&champ["id"]));
            let analysis = analyze(
                &db,
                &detail,
                &json!({
                    "id":champ["id"],"mode":"mayhem","locale":locale.tag(),
                    "picked":[1205],"offer":[1134,1041,1095,1115]
                }),
            );
            let cards = list(&analysis["cards"]);
            assert_eq!(cards.len(), 4);
            assert!(
                cards
                    .iter()
                    .all(|c| c["score"].is_number() && c["route"]["core"].is_array())
            );
            let build = &analysis["build"];
            assert!(!list(&build["path"]).is_empty());
            if matches!(locale, Locale::EnUs | Locale::KoKr) {
                assert!(
                    !analysis
                        .to_string()
                        .chars()
                        .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
                    "{locale:?} {id}: {analysis}"
                );
            }
            let scores = cards
                .iter()
                .map(|c| json!([c["score"], c["route"]["core"]]))
                .collect::<Vec<_>>();
            results.insert(
                id.clone(),
                json!([
                    uses_mana(champ),
                    analysis["best"],
                    analysis["threshold"],
                    scores,
                    build["core"],
                    build["late"],
                    build["path"],
                    analysis["activeStyle"]["id"]
                ]),
            );
        }
        assert_eq!(results.len(), 173);
        if let Some(ref base) = expected {
            for (id, actual) in &results {
                assert_eq!(
                    std::collections::BTreeMap::get(base, id),
                    Some(actual),
                    "{locale:?} {id}"
                );
            }
        } else {
            expected = Some(results);
        }
    }
}

// Independent group oracle. Read the raw member lists instead of the shop's
// inverted index and replay the plan against the entire real inventory.
fn audit_legality(ctx: &Context, plan: &V) {
    use std::sync::LazyLock;
    static META: LazyLock<V> =
        LazyLock::new(|| serde_json::from_str(include_str!("item-groups.json")).unwrap());
    static PAIRS: LazyLock<HashSet<(u64, u64)>> = LazyLock::new(|| {
        let mut out = HashSet::new();
        for members in META["groups"].as_object().unwrap().values() {
            let row = ids(members);
            for &a in &row {
                for &b in &row {
                    out.insert((a, b));
                }
            }
        }
        out
    });
    let path = ids(&plan["path"]);
    let active = ctx.active_style(plan);
    let cid = n(&ctx.champ["id"]);
    assert!(
        !path.is_empty() || active["health"]["syncAllowed"] == false,
        "empty sync {cid}"
    );
    assert_eq!(path, [ids(&plan["core"]), ids(&plan["late"])].concat());
    let picks = ctx.picks.iter().map(|a| n(&a["id"])).collect::<Vec<_>>();
    assert_eq!(
        ids(&plan["finalSlots"]).len(),
        6,
        "{cid} {:?} {plan}",
        ctx.owned
    );
    if ctx.owned.is_empty() {
        let mut inventory = vec![];
        let steps = ids(&plan["purchaseSteps"]);
        assert_eq!(
            steps[n(&plan["bootTiming"]["afterLegendary"]) as usize],
            n(&plan["bootTiming"]["itemId"])
        );
        for id in steps {
            assert!(health::legal(ctx.db, id, ctx.mayhem) && id != 3026);
            let tx = items::simulate(&inventory, id, &picks, ctx.mayhem)
                .expect("legal chronological purchase");
            assert!(tx.fits);
            inventory = tx.inventory;
        }
        assert_eq!(inventory, ids(&plan["finalSlots"]));
        assert_eq!(inventory.len(), 6, "{cid} {picks:?}: {plan}");
        assert_eq!(inventory.iter().filter(|i| items::tier_two(**i)).count(), 1);
        assert_eq!(
            inventory.iter().filter(|i| items::completed(**i)).count(),
            5
        );
        let end = &plan["endgame"];
        assert_eq!(end["anvilId"] == 6032, ctx.mayhem);
        assert!(matches!(n(&end["consumableId"]), 2138..=2140));
        if let Some(id) = end["replacementId"].as_u64() {
            assert!(health::legal(ctx.db, id, ctx.mayhem) && items::legendary(id) && id != 3026);
            inventory.retain(|i| !items::tier_two(*i));
            assert!(inventory.iter().all(|i| !PAIRS.contains(&(*i, id))));
            let tx = items::simulate(&inventory, id, &picks, ctx.mayhem).unwrap();
            assert!(tx.fits && tx.inventory.len() == 6 && tx.inventory.contains(&id));
        }
    }
    let mut stock = ctx.owned.clone();
    let mut opening = stock.clone();
    for field in ["starter", "boots", "path", "counter"] {
        for id in ids(&plan[field]) {
            assert!(
                META["special"][id.to_string()].is_null() && id != 2530,
                "special {cid}/{id}"
            );
            assert!(
                health::legal(ctx.db, id, ctx.mayhem),
                "invalid purchase {cid}/{id}"
            );
            assert!(
                ctx.mayhem || !list(&META["mayhemOnly"]).contains(&json!(id)),
                "queue 450 {cid}/{id}"
            );
            if field == "starter" {
                if !opening.contains(&id) {
                    opening = items::simulate(&opening, id, &picks, ctx.mayhem)
                        .expect("illegal starter group")
                        .inventory;
                } else {
                    assert!(id == 2003 || !PAIRS.contains(&(id, id)));
                }
                continue;
            }
            if stock.contains(&id) {
                assert!(
                    field == "path" && ctx.owned.contains(&id)
                        || field == "counter" && path.contains(&id)
                );
                continue;
            }
            let tx = items::simulate(&stock, id, &picks, ctx.mayhem)
                .unwrap_or_else(|| panic!("illegal {cid} {field} {id} after {stock:?} {picks:?}"));
            if matches!(field, "boots" | "path") {
                assert!(tx.fits && tx.inventory.len() <= 6, "{cid} {stock:?} {id}");
            }
            for &other in &stock {
                if tx.consumed.contains(&other) || !PAIRS.contains(&(other, id)) {
                    continue;
                }
                let assembling = list(&META["quests"]).iter().any(|q| {
                    let parts = ids(&q["parts"]);
                    picks.contains(&n(&q["pick"]))
                        && !stock.contains(&n(&q["reward"]))
                        && parts.contains(&id)
                        && parts.contains(&other)
                });
                assert!(
                    assembling,
                    "exclusive collision {cid} {field} {id} with {other}"
                );
            }
            stock = tx.inventory;
        }
    }
}

#[test]
fn classic_and_owned_inventory_sweeps() {
    let db = &crate::snapshot()["db"];
    let meta: V = serde_json::from_str(include_str!("item-groups.json")).unwrap();
    let mut inventory = ids(&meta["legendary"]);
    inventory.extend([
        1001, 1018, 1037, 1038, 1042, 1053, 1058, 3006, 3020, 3047, 3057, 3070, 3077, 3111, 3155,
        3158, 3184, 3802, 3803, 4630, 4632, 6660, 3035, 226668, 223069, 228002,
    ]);
    assert_eq!(inventory.iter().collect::<HashSet<_>>().len(), 138);
    let mut cases = 0;
    for champ in db["champ"].as_object().unwrap().values() {
        let id = n(&champ["id"]);
        let det = fixture(id);
        for style in std::iter::once(V::Null).chain(
            offmeta::catalog()
                .iter()
                .filter(|b| b.champ_id == id)
                .map(|b| json!(b.style)),
        ) {
            let ctx = Context::new(db, &det, &json!({"mode":"aram","style":style}));
            audit_legality(&ctx, &ctx.pivot());
            cases += 1;
        }
        for mode in ["aram", "mayhem"] {
            for item in &inventory {
                let ctx = Context::new(
                    db,
                    &det,
                    &json!({"owned":[item],"mode":mode,"enemyThreats":{"resist":true,"heal":true,"shield":true}}),
                );
                audit_legality(&ctx, &ctx.pivot());
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 48002);
    println!("47,748 owned states and 254 Classic routes passed");
}

#[test]
fn group_exclusions_include_components_and_dual_membership() {
    assert!(!items::purchase(2421, true));
    assert_eq!(buy_id(2421), 2420);
    assert_eq!(
        items::simulate(&[buy_id(2421)], 3157, &[], true)
            .unwrap()
            .inventory,
        [3157]
    );
    for (a, b) in [
        (3074, 3748),
        (3074, 6631),
        (3068, 6664),
        (3078, 3508),
        (3100, 6662),
        (3033, 3302),
        (3071, 3036),
        (3302, 3135),
        (8010, 3135),
        (3102, 3814),
        (3053, 3156),
        (6673, 3156),
        (3040, 3156),
        (3003, 6673),
        (2526, 3004),
        (2530, 3119),
        (3006, 3111),
    ] {
        for (owned, target) in [(a, b), (b, a)] {
            assert!(
                items::simulate(&[buy_id(owned)], buy_id(target), &[], true).is_none(),
                "{owned}/{target}"
            );
        }
    }
    for (part, target) in [
        (3077, 3074),
        (6660, 6664),
        (3155, 3156),
        (3070, 2526),
        (3057, 3100),
        (3035, 3033),
        (1001, 3006),
    ] {
        assert_eq!(
            items::simulate(&[part], target, &[], true)
                .unwrap()
                .inventory,
            [target]
        );
    }
    for (cid, p) in [
        (54, json!({"picked":[1092]})),
        (236, json!({"picked":[1029]})),
        (48, json!({})),
        (110, json!({"style":"onhit","enemyThreats":{"heal":true}})),
        (99, json!({"owned":[8010],"enemyThreats":{"resist":true}})),
        (236, json!({"mode":"aram","owned":[3053]})),
        (222, json!({"owned":[6673],"style":"crit"})),
    ] {
        let det = fixture(cid);
        let ctx = Context::new(&crate::snapshot()["db"], &det, &p);
        audit_legality(&ctx, &ctx.pivot());
    }
}
#[test]
fn quest_rewards_end_assembly_even_if_cards_are_missing() {
    for (cid, pick, reward, parts) in [
        (266, 2141, 226668, vec![3074, 6698, 3748]),
        (223, 1361, 223069, vec![3068, 6664]),
        (99, 1156, 228002, vec![3089, 3157]),
    ] {
        let mut stock = vec![];
        for &part in &parts {
            let tx = items::simulate(&stock, part, &[pick], true).unwrap();
            stock = tx.inventory;
        }
        assert_eq!(stock, [reward]);
        let partial = path(cid, json!({"picked":[pick],"owned":[parts[0]]}));
        assert!(
            parts[1..].iter().all(|i| partial.contains(i)),
            "{partial:?}"
        );
        for picked in [vec![pick], vec![]] {
            let a = result(cid, json!({"picked":picked,"owned":[reward]}));
            for field in ["path", "counter"] {
                assert!(ids(&a["build"][field]).iter().all(|i| !parts.contains(i)));
            }
        }
    }
    assert!(items::simulate(&[226668], 6631, &[2141], true).is_none());
    assert!(items::simulate(&[3074], 6631, &[2141], true).is_none());
    assert!(items::simulate(&[3074], 6698, &[2141], false).is_none());
}
#[test]
fn queue_caps_and_symphony_are_numeric_limits() {
    let det = fixture(222);
    let db = &crate::snapshot()["db"];
    for (mode, picks, cap) in [
        ("aram", vec![], 3.),
        ("mayhem", vec![], 5.),
        ("mayhem", vec![1322, 1328], 5.),
        ("mayhem", vec![1079], 5.),
    ] {
        for delta in [0.11, 0.1, 0.] {
            let ctx = Context::new(
                db,
                &det,
                &json!({"mode":mode,"speed":cap-delta,"picked":picks}),
            );
            assert_eq!(ctx.as_cap, cap);
            assert_eq!(ctx.as_capped, delta <= 0.1);
            if ctx.as_capped {
                assert!(
                    ctx.pivot()["notes"]
                        .to_string()
                        .contains(&format!("{cap:.1}"))
                );
            }
        }
    }
    for offer in [[1007, 1022, 1025], [1001, 1048, 1225]] {
        let at = |speed| {
            analyze(
                db,
                &crate::snapshot()["details"]["222"],
                &json!({"offer":offer,"speed":speed}),
            )
        };
        assert_eq!(at(2.5)["best"], at(2.39)["best"]);
        assert!(at(2.5)["best"].is_number());
        assert_eq!(at(2.5)["cards"], at(2.39)["cards"]);
    }
}
#[test]
fn component_crit_is_consumed_and_mayhem_overflow_retains_value() {
    let p = json!({"owned":[3032,3085,6676,1018],"picked":[1336]});
    let b = &result(222, p)["build"];
    assert!((f(&b["crit"]) - 0.90).abs() < 0.0001);
    assert_eq!(
        ids(&b["path"])
            .into_iter()
            .find(|i| ![3032, 3085, 6676].contains(i)),
        Some(3031)
    );
    let a = result(222, json!({"offer":[1047],"crit":1.}));
    assert_eq!(a["best"], 1047);
    assert!(a["cards"][0]["conflict"].is_null());
    assert!(a["cards"][0]["notes"].to_string().contains("適性之力"));
}
#[test]
fn ultimate_dependencies_disable_tag_pair_and_trio_credit_both_ways() {
    let db = &crate::snapshot()["db"];
    let mut det = fixture(99);
    let expected = [
        1011, 1088, 1112, 1194, 1211, 1344, 1349, 1413, 3053, 3055, 3118, 3123, 3159,
    ];
    let mut checked = 0;
    for card in db["aug"].as_object().unwrap().values() {
        let id = n(&card["id"]);
        assert_eq!(augments::requires_ultimate(id), expected.contains(&id));
        if !augments::requires_ultimate(id) {
            continue;
        }
        checked += 1;
        assert_eq!(family(card, &db["aug"]["1004"]), None);
        det["trios"] = json!([{"ids":[1004,id,1001],"games":100,"wr":0.99}]);
        for (picked, offer) in [(1004, id), (id, 1004)] {
            let partial = Context::new(db, &det, &json!({"picked":[picked]}));
            assert!(partial.score(&db["aug"]["1001"])["trio"].is_null());
            assert_eq!(partial.route(&db["aug"]["1001"])["nextTargets"], json!([]));
            let c = Context::new(db, &det, &json!({"picked":[picked,1001]}))
                .score(&db["aug"][offer.to_string()]);
            assert_eq!(c["synergy"], false);
            assert_eq!(c["tier"], "避雷");
            assert!(c["trio"].is_null() && c["conflict"].is_string());
        }
    }
    assert_eq!(checked, expected.len());
    assert!(result(99, json!({"picked":[1004],"offer":[1088,1011,1349]}))["best"].is_null());
}
#[test]
fn supported_commitment_and_delayed_openers() {
    let jinx = result(222, json!({"owned":[1038,1038]}));
    assert_eq!(jinx["activeStyle"]["id"], "crit");
    assert!(!list(&jinx["build"]["path"]).is_empty());
    let yas = result(157, json!({"mode":"aram","owned":[3089]}));
    assert!(!ids(&yas["build"]["path"]).contains(&123430));
    let db = &crate::snapshot()["db"];
    let diana = analyze(
        db,
        &json!({"id":131,"aram":{"core":[4646,4645,3157],"late":[]}}),
        &json!({"mode":"aram"}),
    );
    assert_eq!(diana["build"]["path"][0], 4646);
    let empty = analyze(
        db,
        &json!({"id":131,"aram":{"core":[3089,3135]}}),
        &json!({"mode":"aram"}),
    );
    assert_eq!(ids(&empty["build"]["finalSlots"]).len(), 6);
    assert!(!matches!(n(&empty["build"]["path"][0]), 3089 | 3135));
    assert_eq!(empty["syncAllowed"], true);
}
#[test]
fn real_slots_and_manual_caster_styles() {
    let pending = [3068, 1038, 1018, 1042, 3057, 1058];
    assert!(!items::simulate(&pending, 6664, &[1361], true).unwrap().fits);
    assert_eq!(
        items::opening(vec![1001, 3070, 2003, 2003], &[3006, 3003], &[], true),
        [2003, 2003]
    );
    let owned = [3032, 3085, 3031, 6676, 3072, 3006];
    let a = result(
        222,
        json!({"crit":1,"gold":3100,"owned":owned,"offer":[3016]}),
    );
    assert!(ids(&a["build"]["path"]).iter().all(|i| owned.contains(i)));
    assert_eq!(a["cards"][0]["route"]["core"], json!([]));
    for (cid, style) in [(99, "ap_burst"), (17, "ap_burn"), (16, "enchanter")] {
        for pick in [3016, 3018] {
            let r = result(cid, json!({"style":style,"picked":[pick]}));
            assert_eq!(r["activeStyle"]["id"], style);
            assert!(!ids(&r["build"]["boots"]).contains(&3006));
            assert!(!matches!(
                n(&r["build"]["path"][0]),
                3032 | 3124 | 3153 | 6676
            ));
        }
    }
}

#[test]
fn missing_ranks_and_invalid_cards_do_not_change_the_reroll_pool() {
    let mut db = crate::snapshot()["db"].clone();
    let mut d = fixture(99);
    let score = |d: &V| Context::new(&db, d, &json!({})).score(&db["aug"]["1004"])["score"].clone();
    let neutral = score(&d);
    d["stats"] = json!({"1004":{"total":100,"games":500}});
    assert_eq!(score(&d), neutral);
    d["stats"]["1004"]["rank"] = json!(1);
    assert!(f(&score(&d)) > f(&neutral));
    d["stats"]["1004"]["total"] = json!(0);
    assert_eq!(score(&d), neutral);
    d["stats"]["1004"]["win_rate"] = json!(0.6);
    assert!(f(&score(&d)) > f(&neutral));
    let d = fixture(222);
    let a = analyze(&db, &d, &json!({"offer":[3176]}));
    assert!(a["best"].is_null() && a["cards"][0].is_null());
    assert_eq!(a["threshold"], 0.);
    db["aug"] = json!({"1001":db["aug"]["1001"]});
    let before = analyze(&db, &d, &json!({"offer":[1001]}));
    db["aug"]["10"] = json!({"id":10,"key":"valid","name":"  ","rarity":2});
    db["aug"]["11"] =
        json!({"id":11,"key":"GoH_PentakillAug_Generic","name":"template","rarity":2});
    db["aug"]["12"] = json!({"id":12,"name":"disabled","enabled":false,"rarity":2});
    let after = analyze(&db, &d, &json!({"offer":[1001,10,11,12]}));
    assert_eq!(before["threshold"], after["threshold"]);
    assert!(list(&after["cards"])[1..].iter().all(V::is_null));
}
#[test]
fn manaless_recipes_match_health_and_projection() {
    let db = &crate::snapshot()["db"];
    for id in [102, 107] {
        let d = fixture(id);
        for mode in ["aram", "mayhem"] {
            let c = Context::new(db, &d, &json!({"mode":mode,"style":"ap_burst"}));
            let route = c.styles.iter().find(|s| s.id == ApBurst).unwrap();
            let recipe = route.definition.unwrap();
            let b = c.pivot();
            assert_eq!(recipe.core, route.representatives);
            assert_eq!(recipe.core, ids(&b["core"]));
            assert_eq!(recipe.runes, b["runes"]);
            let runes = ids(&b["runes"]["selectedPerkIds"]);
            assert!(!runes.contains(&8226));
            if id == 102 {
                assert_eq!(runes[1], 8224)
            }
            assert!(
                ids(&b["path"])
                    .iter()
                    .all(|i| !matches!(i, 2503 | 3118 | 6655 | 3003))
            );
        }
    }
}
#[test]
fn presentation_preserves_full_denominator() {
    for id in [23, 77] {
        let d = fixture(id);
        let c = Context::new(&crate::snapshot()["db"], &d, &json!({}));
        let visible = displayed(c.styles.clone(), c.active.id, None);
        assert!(visible.len() < c.styles.len());
        for row in visible {
            assert_eq!(
                row.share,
                c.styles.iter().find(|r| r.id == row.id).unwrap().share
            );
        }
    }
}
#[test]
fn manual_threats_never_fabricate_observations() {
    let flags = json!({"giant":true,"resist":true,"heal":true,"shield":true});
    let enemies =
        [99, 51, 16, 222, 57].map(|id| json!({"id":id,"owned":[3084,3110,3065,3156,3153,6673]}));
    for (roster, expected) in [(json!(enemies), 5), (json!([]), 0)] {
        let r = result(
            110,
            json!({"style":"onhit","enemies":roster,"enemyThreats":flags}),
        );
        let enemy = &r["enemyAnalysis"];
        for field in [
            "largeCount",
            "hpStackers",
            "armorStackers",
            "mrStackers",
            "healCount",
            "shieldCount",
        ] {
            assert_eq!(enemy[field], expected, "{field}");
        }
        for kind in ["tank", "heal", "shield"] {
            assert!(
                list(&enemy["recommendations"])
                    .iter()
                    .any(|r| r["kind"] == kind),
                "{kind} {enemy}"
            );
        }
    }
}
#[test]
fn penetration_override_and_damage_notes_are_localized() {
    let p = json!({"picked":[1084],"style":"ap_burst","enemyThreats":{"resist":true}});
    let out = result(99, p);
    assert_eq!(out["build"]["path"][2], 3135);
    let notes = out["build"]["notes"].to_string();
    assert!(!notes.contains("延後穿透"));
    assert!(notes.contains("敵方魔防高"));
    for locale in crate::i18n::Locale::ALL {
        locale.run(|| {
            let note = sword_note(110).unwrap();
            assert!(note.contains("9%") && note.contains("6%"));
            let db = &crate::snapshot()["db"];
            let d = fixture(110);
            let b = Context::new(db, &d, &json!({"picked":[1134]})).pivot();
            let text = b["notes"].to_string();
            assert!(text.contains("9%") && text.contains("6%"));
            let d = fixture(99);
            let b = Context::new(db, &d, &json!({"style":"ap_burst"})).pivot();
            let rules = b["decisions"].to_string();
            assert!(rules.contains("500") && rules.contains("90"));
        });
    }
}
#[test]
fn four_accepted_picks_close_every_preview() {
    let p = json!({"picked":[1001,1002,1004,1005],"offer":[3058]});
    let r = result(222, p.clone());
    assert_eq!(r["pickedCount"], 4);
    assert!(r["best"].is_null() && list(&r["cards"]).is_empty());
    let db = &crate::snapshot()["db"];
    let d = fixture(222);
    let c = Context::new(db, &d, &p);
    assert!(c.route(&db["aug"]["3058"]).is_null());
    assert_eq!(
        r["build"],
        result(222, json!({"picked":[1001,1002,1004,1005,3058]}))["build"]
    );
}

#[test]
fn six_slots_all_queues_styles_and_saturation() {
    let db = &crate::snapshot()["db"];
    let (mut base, mut curated, mut derived) = (0, 0, 0);
    for champ in db["champ"].as_object().unwrap().values() {
        let id = n(&champ["id"]);
        let det = fixture(id);
        for mode in ["aram", "mayhem"] {
            let auto = Context::new(db, &det, &json!({"mode":mode}));
            audit_legality(&auto, &auto.pivot());
            base += 1;
            for route in &auto.styles {
                let ctx = Context::new(db, &det, &json!({"mode":mode,"style":route.id}));
                audit_legality(&ctx, &ctx.pivot());
                derived += 1;
            }
            for recipe in offmeta::catalog().iter().filter(|b| b.champ_id == id) {
                let ctx = Context::new(db, &det, &json!({"mode":mode,"style":recipe.style}));
                assert_eq!(ctx.active.id, recipe.style);
                audit_legality(&ctx, &ctx.pivot());
                curated += 1;
            }
        }
        for params in [
            json!({"speed":5.}),
            json!({"crit":1.}),
            json!({"picked":[3058],"speed":5.}),
            json!({"picked":[1047]}),
            json!({"picked":[1205]}),
            json!({"picked":[1206]}),
        ] {
            let ctx = Context::new(db, &det, &params);
            let plan = ctx.pivot();
            audit_legality(&ctx, &plan);
            if matches!(id, 157 | 777) && params["picked"][0] == 1047 {
                assert!(
                    ids(&plan["path"])
                        .iter()
                        .all(|i| planner::item_crit(db, *i) == 0.)
                );
            }
        }
    }
    assert_eq!((base, curated), (346, 162));
    println!(
        "Six-slot routes: {base} automatic, {curated} curated, {derived} derived, 1038 saturation and conversion cases"
    );
    assert!(uses_mana(&db["champ"]["9"]));
    assert_eq!(
        db["champ"]
            .as_object()
            .unwrap()
            .values()
            .filter(|c| uses_mana(c))
            .count(),
        145
    );
    for (id, pick, reward, count) in [
        (266, 2141, 226668, 8),
        (54, 1361, 223069, 7),
        (99, 1156, 228002, 7),
    ] {
        let plan = &result(id, json!({"picked":[pick]}))["build"];
        assert!(ids(&plan["finalSlots"]).contains(&reward));
        assert_eq!(ids(&plan["purchaseSteps"]).len(), count);
    }
    let pending = result(
        222,
        json!({"owned":[3031,6676,3085,1037,1053,3035],"crit":0.75}),
    );
    assert_eq!(ids(&pending["build"]["finalSlots"]).len(), 6);
    assert!(pending["build"]["bootTiming"].is_object());
    let cass = result(69, json!({}));
    assert_eq!(ids(&cass["build"]["boots"]).len(), 1);
    assert!(cass["build"]["endgame"].is_object());
    let six = result(69, json!({"owned":[6655,4645,3089,3135,4628,4646]}));
    assert!(six["build"]["bootTiming"].is_null());
    assert_eq!(ids(&six["build"]["finalSlots"]).len(), 6);
}
