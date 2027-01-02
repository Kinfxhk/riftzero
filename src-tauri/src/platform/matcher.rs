fn map_cjk_variant(c: char) -> char {
    match c {
        '悪' | '恶' => '惡',
        '撃' | '击' => '擊',
        '剣' | '剑' => '劍',
        '竜' | '龙' => '龍',
        '気' | '气' => '氣',
        '効' => '效',
        '発' | '发' => '發',
        '対' | '对' => '對',
        '転' | '转' => '轉',
        '変' | '变' => '變',
        '戦' | '战' => '戰',
        '体' => '體',
        '実' | '实' => '實',
        '覚' | '觉' => '覺',
        '霊' | '灵' => '靈',
        '獣' | '兽' => '獸',
        '鉄' | '铁' => '鐵',
        '黒' => '黑',
        '壊' | '坏' => '壞',
        '広' | '广' => '廣',
        '応' | '应' => '應',
        '圧' | '压' => '壓',
        '焼' | '烧' => '燒',
        '薬' | '药' => '藥',
        '辺' | '边' => '邊',
        '帰' | '归' => '歸',
        '団' | '团' => '團',
        '図' | '图' => '圖',
        '国' => '國',
        '声' => '聲',
        '学' => '學',
        '宝' => '寶',
        '専' | '专' => '專',
        '従' | '从' => '從',
        '歓' | '欢' => '歡',
        '残' => '殘',
        '満' | '满' => '滿',
        '杀' => '殺',
        '无' => '無',
        '双' => '雙',
        '护' => '護',
        '伤' => '傷',
        '终' => '終',
        '极' => '極',
        '闪' => '閃',
        '惧' => '懼',
        '赎' => '贖',
        '灭' => '滅',
        '圣' => '聖',
        '钢' => '鋼',
        '风' => '風',
        '电' => '電',
        '头' => '頭',
        '飞' => '飛',
        '饮' => '飲',
        '驱' => '驅',
        '验' => '驗',
        '点' => '點',
        '锁' => '鎖',
        '闘' | '斗' => '鬥',
        '経' | '经' => '經',
        '総' | '总' => '總',
        '続' | '续' => '續',
        '触' => '觸',
        '証' | '证' => '證',
        '読' | '读' => '讀',
        '軽' | '轻' => '輕',
        '连' => '連',
        '选' => '選',
        '还' => '還',
        '砕' | '碎' => '碎',
        '礼' => '禮',
        '称' => '稱',
        '脳' | '脑' => '腦',
        '臓' | '脏' => '臟',
        '観' | '观' => '觀',
        _ => c,
    }
}

use crate::data::*;
use serde_json::json;
fn norm(t: &str) -> String {
    t.chars()
        .filter(|c| c.is_alphanumeric())
        .map(map_cjk_variant)
        .flat_map(char::to_lowercase)
        .collect()
}
pub struct Word {
    pub x: f32,
    pub y: f32,
    pub h: f32,
    pub text: String,
}
fn quality(line: &str, name: &str) -> f32 {
    let m = line.chars().count();
    let l = name.chars().count();
    if l < 2 || !(2..=36).contains(&m) {
        return 0.;
    }
    if line == name {
        return 1.;
    }
    if l == 2 {
        return 0.;
    }
    if m.abs_diff(l) <= 2 {
        let distance = strsim::damerau_levenshtein(line, name);
        if distance == 1 {
            return 0.92;
        }
        if distance == 2 && l >= 6 {
            return 0.83;
        }
    }
    if m >= l && l * 5 >= m * 3 && line.contains(name) {
        return 0.79;
    }
    0.
}
fn identify(line: &str, names: &[(u64, String)]) -> (u64, f32) {
    let line = norm(line);
    let mut best = (0, 0., 0);
    for (id, name) in names {
        // The official Korean Pentakill R label is a single syllable. Require an
        // exact line and corroboration by a second upgrade in this layout.
        let q = if *id == 3173 && line == "둠" && name == &line {
            1.
        } else {
            quality(&line, name)
        };
        let len = name.chars().count();
        if q > best.1 || (q > 0. && q == best.1 && len > best.2) {
            best = (*id, q, len)
        }
    }
    (best.0, best.1)
}
// All word coordinates are fractions of the cropped band, not screen width.
// Fit both layouts, retaining missing columns and measuring actual title centers.
pub fn cluster(words: &[Word], db: &V) -> V {
    let mut names = vec![];
    if let Some(rows) = db["aug"].as_object() {
        for a in rows.values() {
            for field in ["name", "tw", "cn", "en", "ko", "ja"] {
                if let Some(label) = a[field].as_str() {
                    names.push((n(&a["id"]), norm(label)))
                }
            }
        }
    }
    let mut best = 0.;
    let mut result = json!({"offer":[],"centers":[]});
    let mut hits = std::collections::HashMap::new();
    for count in [3usize, 4] {
        for gap in (18..=if count == 3 { 40 } else { 31 }).step_by(2) {
            let pitch = gap as f32 / 100.;
            let centers = (0..count)
                .map(|i| 0.5 + (i as f32 - (count - 1) as f32 / 2.) * pitch)
                .collect::<Vec<_>>();
            let mut positions = centers.clone();
            let mut cols = vec![Vec::new(); count];
            for w in words
                .iter()
                .filter(|w| w.h > 0.009 && w.x.is_finite() && w.y.is_finite())
            {
                let i = ((w.x - centers[0]) / pitch).round();
                if i >= 0. && i < count as f32 {
                    cols[i as usize].push(w)
                }
            }
            let mut offer = vec![0; count];
            let mut merit = 0.;
            for (i, col) in cols.iter_mut().enumerate() {
                col.sort_by(|a, b| a.y.total_cmp(&b.y));
                let mut rows: Vec<Vec<&Word>> = vec![];
                for &word in col.iter() {
                    if let Some(row) = rows.last_mut()
                        && (word.y - row[0].y).abs() < word.h.max(row[0].h) * 0.65
                    {
                        row.push(word)
                    } else {
                        rows.push(vec![word])
                    }
                }
                let height = |row: &Vec<&Word>| row.iter().fold(0f32, |h, w| h.max(w.h));
                rows.sort_by(|a, b| height(b).total_cmp(&height(a)));
                let mut column_best = 0.;
                for row in rows.iter_mut().take(3) {
                    row.sort_by(|a, b| a.x.total_cmp(&b.x));
                    let line = row.iter().map(|w| w.text.as_str()).collect::<String>();
                    let (id, q) = *hits
                        .entry(line.clone())
                        .or_insert_with(|| identify(&line, &names));
                    if id == 0 || offer.contains(&id) {
                        continue;
                    }
                    let x = (row[0].x + row[row.len() - 1].x) / 2.;
                    let quality =
                        q + height(row) * 5. - (x - centers[i]).abs() * 2. - row[0].y * 0.10;
                    if quality > column_best {
                        offer[i] = id;
                        positions[i] = x;
                        column_best = quality
                    }
                }
                merit += column_best;
            }
            let upgrades = offer
                .iter()
                .filter(|&&id| matches!(id, 3170..=3173))
                .count();
            if upgrades > 0 {
                for id in &mut offer {
                    if matches!(*id, 3170..=3173) != (upgrades >= 2) {
                        *id = 0;
                    }
                }
                if !offer.iter().any(|&id| id != 0) {
                    continue;
                }
            }
            if merit > best {
                best = merit;
                result = json!({"offer":offer,"centers":positions})
            }
        }
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_names_require_full_line() {
        for name in [
            "殘忍", "衝鋒", "火狐", "狂躁", "巨人", "飲血", "溢流", "回春", "虹吸", "恐懼", "颱風",
            "牙仙", "斗內", "針插", "豪豬", "崛起", "救贖", "躍回", "雪爆", "音障", "果斷",
        ] {
            assert_eq!(quality(&norm(name), &norm(name)), 1.);
            assert_eq!(quality(&norm(&format!("造成{name}效果")), &norm(name)), 0.);
            assert_eq!(quality(&norm(&format!("大{name}")), &norm(name)), 0.)
        }
    }
    #[test]
    fn longer_names_win() {
        for (a, b, c) in [
            ("巨人", "巨人殺手", "巨人殺乎"),
            ("虹吸", "靈魂虹吸", "靈魄虹吸"),
            ("能力值", "能力值堆起來", "能力值堆起未"),
            ("能力值", "能力值堆堆堆起來", "能力值堆堆堆起未"),
            ("死亡之舞", "升級死亡之舞", "昇級死亡之舞"),
        ] {
            assert_eq!(identify(c, &[(1, a.into()), (2, b.into())]).0, 2)
        }
    }
    #[test]
    fn variants_transpose() {
        assert_eq!(norm("【恶】《悪》_・"), "惡惡");
        assert!(quality("雙流刀", "雙刀流") > 0.);
        assert!(quality("靈一光閃", "靈光一閃") > 0.);
        assert_eq!(quality("一二刀", "雙刀流"), 0.)
    }
    #[test]
    fn physical_order_all_aspects() {
        for n in [3usize, 4] {
            for (w, h) in [
                (1920., 1080.),
                (3360., 1440.),
                (5120., 1440.),
                (3840., 2160.),
            ] {
                let mut words = vec![];
                for (i, name) in ["巨人", "虹吸", "靈魂虹吸", "死亡之舞"]
                    .iter()
                    .take(n)
                    .enumerate()
                {
                    let x = w / 2. + (i as f32 - (n - 1) as f32 / 2.) * h * 0.30;
                    for (j, c) in name.chars().enumerate() {
                        words.push(Word {
                            x: (x - w / 2.) / (h * 1.12) + 0.5 + j as f32 * 0.012,
                            y: 0.25,
                            h: 0.06,
                            text: c.to_string(),
                        })
                    }
                    words.push(Word {
                        x: (x - w / 2.) / (h * 1.12) + 0.5,
                        y: 0.52,
                        h: 0.02,
                        text: "恐懼".into(),
                    })
                }
                let db = &crate::snapshot()["db"];
                let v = cluster(&words, db);
                let titles = ids(&v["offer"])
                    .into_iter()
                    .map(|i| s(&db["aug"][i.to_string()]["name"]))
                    .collect::<Vec<_>>();
                assert_eq!(titles, ["巨人", "虹吸", "靈魂虹吸", "死亡之舞"][..n]);
            }
        }
    }
}

#[test]
fn five_official_ocr_languages() {
    use crate::i18n::Locale;
    let mut db = crate::snapshot()["db"].clone();
    localize(&mut db, Locale::JaJp);
    for locale in Locale::ALL {
        for offer in [[1205, 1041, 1095], [3170, 3171, 3172], [3170, 3172, 3173]] {
            let words = offer
                .into_iter()
                .enumerate()
                .map(|(i, id)| Word {
                    x: 0.22 + i as f32 * 0.28,
                    y: 0.25,
                    h: 0.06,
                    text: s(&db["aug"][id.to_string()][locale.alias()]).into(),
                })
                .collect::<Vec<_>>();
            assert_eq!(ids(&cluster(&words, &db)["offer"]), offer, "{locale:?}");
        }
    }
}
