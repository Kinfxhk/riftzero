//! KIWI semantic families. Unknown future IDs fall back to the live catalog masks.
use super::*;
use crate::i18n::tr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AugmentClass {
    TankCc,
    Health,
    Resist,
    HealShield,
    SummonerSnowball,
    DashMobility,
    Movement,
    SpellAutoProc,
    OnHit,
    AttackSpeed,
    CritChance,
    SpellCrit,
    StatAnvilRandom,
    UltTrigger,
    ExecuteBurst,
    SustainedCombat,
    DesignatedSkill,
    AbilityHaste,
    MagicDamage,
    PhysicalDamage,
    Conversion,
    Mana,
    ItemDamage,
    ItemQuest,
    Burn,
    Summons,
    Universal,
}

pub(super) fn classify(id: u64) -> Option<AugmentClass> {
    use AugmentClass::*;
    Some(match id {
        1018 | 1044 | 1136 | 1149 | 1323 | 1375 | 1421 | 2032 | 2077 | 2078 | 2115 => TankCc,
        1013 | 1020 | 1025 | 1041 | 1152 | 1181 | 1353 | 3053 | 3129 | 3262 => Health,
        1001 | 1057 | 2076 | 2138 | 2139 | 3049 | 3263 | 3264 | 3265 => Resist,
        1005 | 1015 | 1037 | 1076 | 1095 | 1118 | 1141 | 1314 | 1324 | 1331 | 1420 | 2004
        | 2104 | 2133 | 2144 | 3025 | 3039 | 3149 | 3163 => HealShield,
        1116 | 1187 | 1329 | 1347 | 1348 | 1358 | 1386 | 1392 | 1401 | 2080 | 2088 | 2119
        | 3004 | 3071 | 3079 => SummonerSnowball,
        1019 | 1027 | 1063 | 1073 | 1310 | 1315 | 2064 | 2099 | 2109 => DashMobility,
        1026 | 1098 | 1105 | 1195 | 1305 | 1308 | 1333 | 1373 | 2026 | 2125 => Movement,
        1029 | 1046 | 1061 | 1072 | 1129 | 1416 | 2005 | 3048 | 3078 | 3086 | 3088 => SpellAutoProc,
        1006 | 1051 | 1058 | 1074 | 1087 | 1225 | 2010 | 2016 | 3016 | 3052 | 3058 | 3116 => OnHit,
        1022 | 1071 | 1079 | 1081 | 1115 | 1170 | 1322 | 2096 | 2135 | 3085 | 3131 => AttackSpeed,
        1047 | 1077 | 1080 | 1328 | 2009 | 3018 => CritChance,
        1048 | 1092 | 1415 | 3123 => SpellCrit,
        1062 | 1237 | 1238 | 1243 | 1337 | 1402 | 1403 | 1404 | 12317 => StatAnvilRandom,
        1011 | 1088 | 1112 | 1194 | 1211 | 1344 | 1349 | 1413 | 3055 | 3118 => UltTrigger,
        1038 | 1084 | 1325 | 1326 | 2083 | 2103 | 3159 => ExecuteBurst,
        1028 | 1060 | 1067 | 1138 | 1332 | 2043 | 2091 | 2098 | 2107 | 2132 | 3134 => {
            SustainedCombat
        }
        1214 | 2054 | 2055 | 2062 | 2065 | 2072 | 2073 | 2102 | 2111 | 2116 | 2129 | 2131
        | 2134 | 2136 | 3060 | 3075 | 3170 | 3171 | 3172 | 3173 | 3176 => DesignatedSkill,
        1030 | 1068 | 1103 | 1113 | 1150 | 1151 | 1388 | 2087 | 2100 | 2123 | 2126 => AbilityHaste,
        1097 | 1133 | 1180 | 1390 | 3094 => MagicDamage,
        1007 | 1134 | 3063 => PhysicalDamage,
        1004 | 1054 | 1205 | 1206 | 2018 | 3059 => Conversion,
        1056 | 1311 | 3036 | 3051 => Mana,
        1002 | 2127 | 3081 => ItemDamage,
        1154 | 1156 | 1318 | 1319 | 1320 | 1336 | 1343 | 1361 | 1379 | 1996 | 2140 | 2141
        | 2143 | 2157 | 3150 => ItemQuest,
        1036 | 1045 => Burn,
        1104 => Summons,
        1034 | 1053 | 1204 | 1301 | 1335 | 1384 | 1389 | 3121 | 3132 => Universal,
        _ => return None,
    })
}

impl AugmentClass {
    pub(super) fn styles(self) -> &'static [StyleId] {
        use AugmentClass::*;
        match self {
            TankCc | Resist | Health => &[Tank, Bruiser],
            HealShield => &[Enchanter],
            SummonerSnowball => &[Tank, Bruiser, Lethality],
            DashMobility => &[Bruiser, Lethality, ApBurst],
            Movement => &[Onhit, Crit, Bruiser, ApBurn],
            SpellAutoProc => &[Onhit, ApBurst, ApBurn, Bruiser],
            OnHit | AttackSpeed => &[Onhit, Crit, Bruiser],
            CritChance => &[Crit],
            SpellCrit => &[Crit, ApBurst, ApBurn, UltHaste],
            UltTrigger => &[UltHaste],
            ExecuteBurst => &[Lethality, ApBurst, Crit],
            SustainedCombat => &[Bruiser, Tank, Onhit, ApBurn],
            DesignatedSkill => &[ApBurst, ApBurn, Lethality, Bruiser],
            AbilityHaste => &[ApBurst, ApBurn, Enchanter, UltHaste, Lethality],
            MagicDamage => &[ApBurst, ApBurn],
            PhysicalDamage => &[Lethality, Crit, Bruiser],
            Conversion => &[Onhit, Bruiser, ApBurst, ApBurn],
            Mana => &[ApBurst, ApBurn, Enchanter, Tank],
            ItemDamage => &[Tank, ApBurn, Onhit, Bruiser],
            Burn => &[ApBurn, Onhit],
            Summons => &[ApBurn, ApBurst, Bruiser, Enchanter],
            StatAnvilRandom | Universal | ItemQuest => &ALL,
        }
    }
}

// Effective general haste, discounted for skill-specific and conditional effects.
pub(super) fn haste(k: &str, ap: f64) -> f64 {
    match k {
        "recursion" | "specializedrecursion" => 60.,
        "infiniterecursion" => 75.,
        "backtobasics" => 70.,
        "eureka" => (ap * 0.30).max(40.),
        "purist_caster" | "breadandbutter" | "breadandjam" | "breadandcheese" => 50.,
        "dashing" | "archmage" | "overloaded" => 45.,
        "ultimateawakening" | "skilledsniper" => 40.,
        "ultimaterecursion" => 25.,
        _ => 0.,
    }
}

fn haste_utility(champ: u64, style: StyleId) -> bool {
    matches!(style, Enchanter | Tank | UltHaste)
        || matches!(
            champ,
            35 | 26
                | 412
                | 43
                | 37
                | 902
                | 40
                | 427
                | 497
                | 267
                | 16
                | 117
                | 25
                | 147
                | 888
                | 432
                | 3
                | 57
                | 111
                | 89
                | 12
                | 53
                | 526
                | 44
                | 201
                | 72
        )
}

pub(super) fn haste_penalty(c: &Context, k: &str) -> Option<(f64, &'static str)> {
    let cid = n(&c.champ["id"]);
    let style = c.active.id;
    if !matches!(
        k,
        "recursion"
            | "infiniterecursion"
            | "eureka"
            | "breadandbutter"
            | "breadandjam"
            | "breadandcheese"
            | "dashing"
            | "ultimateawakening"
            | "ultimaterevolution"
            | "ultimaterecursion"
            | "archmage"
            | "overloaded"
            | "skilledsniper"
            | "specializedrecursion"
    ) || haste_utility(cid, style)
        || matches!(
            (cid, k),
            (22, "archmage")
                | (246, "overloaded")
                | (30 | 23 | 85 | 54, "ultimaterevolution")
                | (21, "skilledsniper")
                | (35 | 45 | 103 | 1, "eureka")
        )
        || c.has_any(&[3060, 1045, 1098])
    {
        return None;
    }
    if c.aug_haste >= 60. {
        Some((
            if c.aug_haste >= 110. { 16. } else { 12. },
            tr("加速邊際遞減 · 缺乘算增傷，易變空有CD冇力"),
        ))
    } else if matches!(style, Crit | Onhit) {
        Some((10., tr("普攻輸出缺增傷 · 純減CD效益偏低")))
    } else {
        None
    }
}

// A pair is unordered. Use its strongest explicit bonus once, instead of also
// awarding a generic shared-tag bonus for the same partner.
pub(super) fn partnership(a: u64, b: u64) -> Option<(u8, bool, &'static str)> {
    for pair in [(a, b), (b, a)] {
        let bonus = match pair {
            (3051, 1311) => (16, true, tr("溢流加倍耗魔 · 藍色屏障疊盾")),
            (1058 | 3016, 1225 | 1087 | 2010 | 1029) => {
                (14, true, tr("額外命中 · 加快三擊與技能回轉"))
            }
            (2018, 1022 | 3085 | 3060) => (12, true, tr("純粹法師 · 攻速轉加速連動")),
            (3060, 1030 | 1068 | 1388 | 1103 | 1150 | 1151) => {
                (12, true, tr("一片歌手 · 加速轉乘算增傷"))
            }
            (1092, 2127) | (1092 | 2127, 1045 | 1036) => (12, true, tr("道具與持續傷害連動")),
            (1081, 1026 | 1098) => (10, false, tr("跑速轉攻速 · 持續疊層")),
            (1129, 1022 | 1081 | 1225) => (10, false, tr("攻速放大普攻魔攻附傷")),
            (3016, 1134) => (10, false, tr("拔劍近戰化 · 三擊真傷由 3% 翻倍至 6%")),
            (1018 | 1323 | 1149 | 1375, 1018 | 1323 | 1149 | 1375) if a != b => {
                (8, false, tr("硬控連動"))
            }
            _ => continue,
        };
        return Some(bonus);
    }
    None
}

// Riot 26.21/26.22 identify Mosh Monster, Jeweled Bracelet and RISE
// as ultimate modifiers. Their generic client text says "designated ability".
pub(super) fn requires_ultimate(id: u64) -> bool {
    matches!(id, 3053 | 3123 | 3159) || classify(id) == Some(AugmentClass::UltTrigger)
}
pub(super) fn ultimate_conflict(a: u64, b: u64) -> bool {
    a == 1004 && requires_ultimate(b) || b == 1004 && requires_ultimate(a)
}
pub(super) fn conflict(c: &Context, id: u64) -> Option<(f64, &'static str)> {
    let cid = n(&c.champ["id"]);
    let style = c.active.id;
    let frontline = matches!(style, Tank | Bruiser);
    let hp = c.has_any(&[1041, 1353, 1152]);
    match id {
        1004 if style == UltHaste
            || matches!(
                cid,
                36 | 17 | 23 | 30 | 54 | 32 | 85 | 9 | 360 | 10 | 44 | 203 | 26 | 888 | 518 | 55
            ) =>
        {
            Some((22., tr("禁用大絕衝突")))
        }
        3058 if matches!(style, Crit | Lethality | Bruiser)
            || matches!(cid, 157 | 777 | 233 | 39 | 119 | 202) =>
        {
            Some((18., tr("沒收全部額外物攻")))
        }
        2018 if matches!(style, Crit | Onhit) || matches!(cid, 887 | 164 | 268 | 10 | 11 | 200) => {
            Some((22., tr("沒收全部攻速")))
        }
        3063 if frontline
            || hp
            || c.has_any(&[3084])
            || c.owned.contains(&3084)
            || matches!(cid, 36 | 412 | 102 | 516 | 14 | 31) =>
        {
            Some((24., tr("沒收額外生命 · 坦克禁用")))
        }
        1325 if frontline || hp || c.has_any(&[1324]) || c.owned.contains(&3084) => {
            Some((20., tr("血量鎖死 70% · 坦裝衝突")))
        }
        1041 | 1353 | 1152 if c.has_any(&[3063, 1325]) => {
            Some((20., tr("生命加成與已選海克斯衝突")))
        }
        _ => None,
    }
}

pub(super) fn mechanic(c: &Context, id: u64) -> Option<(f64, &'static str)> {
    let cid = n(&c.champ["id"]);
    let style = c.active.id;
    let melee = c.has_any(&[1134]) || (1.0..=300.).contains(&f(&c.champ["range"]));
    Some(match id {
        1079 if matches!(style, Onhit | Crit | Bruiser)
            || matches!(cid, 23 | 254 | 895 | 164 | 2) =>
        {
            (10., tr("攻速上限提高至 10 · 普攻疊層"))
        }
        3018 if matches!(cid, 236 | 41 | 166 | 901) => (8., tr("技能／雙槍暴擊 · 吃滿暴傷轉換")),
        3018 if matches!(cid, 110 | 22 | 23 | 96 | 67 | 429) => {
            (-14., tr("沒收75%攻速 · 僅適合技能暴擊／雙槍"))
        }
        2018 if !matches!(cid, 887 | 164 | 268 | 10 | 11 | 200)
            && !matches!(style, Crit | Onhit)
            && (style.ap()
                || matches!(style, Enchanter | UltHaste)
                || matches!(cid, 35 | 126 | 37 | 40)) =>
        {
            (10., tr("純粹法師 · 攻速全轉技能加速"))
        }
        3016 if melee || matches!(cid, 55 | 5 | 19 | 11 | 200 | 106 | 83) => {
            (10., tr("近戰 6% 最大生命真傷"))
        }
        3016 if matches!(cid, 104 | 119 | 202) => (-12., tr("遠程減半為 3% · 僅高頻命中佳")),
        3016 => (0., tr("遠程 3% 最大生命真傷")),
        1058 if matches!(
            cid,
            106 | 114 | 777 | 157 | 120 | 11 | 24 | 5 | 19 | 200 | 39 | 77
        ) =>
        {
            (12., tr("命中縮短基礎CD 1.25s"))
        }
        1029 if matches!(
            cid,
            17 | 234 | 55 | 10 | 805 | 105 | 4 | 245 | 131 | 63 | 876
        ) =>
        {
            (10., tr("技能觸發命中效果"))
        }
        1129 if matches!(
            cid,
            268 | 10 | 517 | 432 | 887 | 17 | 4 | 518 | 85 | 131 | 145 | 29 | 110
        ) =>
        {
            (10., tr("普攻附 75% AP 物傷"))
        }
        1054 if matches!(
            cid,
            5 | 804 | 10 | 106 | 24 | 145 | 55 | 81 | 42 | 110 | 29 | 77 | 102
        ) =>
        {
            (10., tr("普攻疊AP · 技能疊AD"))
        }
        3059 if style.ap()
            || style == Enchanter
            || matches!(cid, 432 | 35 | 9 | 876 | 13 | 38 | 103) =>
        {
            (8., tr("道具魔力直轉 AP +15% 總魔攻"))
        }
        3063 if !matches!(style, Tank | Bruiser)
            && (matches!(style, Lethality | Crit) || matches!(cid, 29 | 895 | 23 | 119 | 166))
            && conflict(c, id).is_none() =>
        {
            (8., tr("額外生命轉物理致命 · 強化爆發"))
        }
        3051 if matches!(cid, 246 | 38 | 44 | 120 | 13 | 34 | 96 | 69) => {
            (10., tr("高耗魔換 800 疊層護盾"))
        }
        1015 if matches!(cid, 421 | 36 | 154 | 19 | 50 | 266 | 8 | 57 | 16 | 37 | 267) => {
            (12., tr("治療 70% 轉魔傷"))
        }
        1324 if matches!(
            cid,
            235 | 44 | 432 | 497 | 12 | 223 | 72 | 19 | 57 | 154 | 106 | 77
        ) =>
        {
            (10., tr("雙防直轉高倍率治護"))
        }
        1324 if matches!(cid, 99 | 61 | 350) => (-10., tr("缺雙防裝 · 效益偏低")),
        3060 if matches!(cid, 246 | 126 | 26 | 163 | 266) => (10., tr("單招爆發 · 加速轉乘算增傷")),
        3060 if matches!(cid, 23 | 223 | 498) => (-12., tr("普攻為主 · 缺單招爆發")),
        1092 if matches!(cid, 236 | 41 | 63 | 876 | 17 | 90 | 143) => {
            (10., tr("道具與持續傷害可暴擊"))
        }
        2127 if matches!(cid, 33 | 55 | 497 | 89 | 154) => (10., tr("道具與海克斯傷害 +45%")),
        3123 if style == UltHaste || matches!(cid, 30 | 54 | 21 | 99 | 518 | 85 | 9 | 41) => {
            (10., tr("大絕暴擊 · 放大爆發"))
        }
        1325 => (0., tr("全場高風險 · 僅安全長手考慮")),
        1332 if matches!(cid, 8 | 27 | 50 | 127 | 1 | 98) => {
            (10., tr("低血增魔攻、跑速與全能吸血"))
        }
        1018 | 1323 | 1149 | 1375 if style == Tank => (10., tr("硬控開戰連動")),
        1104 if matches!(cid, 35 | 268 | 143 | 74 | 90 | 83 | 427) => {
            (12., tr("召喚物生命與傷害提升 40%"))
        }
        1214 if matches!(cid, 86 | 55 | 119 | 141 | 62 | 360) => (12., tr("旋轉技能加速與增傷")),
        3131 if matches!(cid, 23 | 2 | 133 | 221) => (12., tr("低血普攻加速與吸血")),
        1389 | 1053 => (10., tr("全流派強勢加成")),
        _ => return None,
    })
}

#[test]
fn all_244_augments_classified() {
    let pool = crate::snapshot()["db"]["aug"].as_object().unwrap();
    assert_eq!(pool.len(), 244);
    for (id, a) in pool {
        assert_eq!(id, &n(&a["id"]).to_string());
        assert!(classify(n(&a["id"])).is_some(), "{id} {}", a["key"]);
        assert!(!aug_styles(a).is_empty(), "{id}");
    }
    assert_eq!(classify(0), None);
}
