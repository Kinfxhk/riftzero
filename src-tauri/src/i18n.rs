//! Native notifications follow the selected desktop language. Pure calculations
//! scope their own locale, so concurrent requests never alter one another.
use std::{
    collections::HashMap,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    ZhTw,
    ZhCn,
    EnUs,
    KoKr,
    JaJp,
}

static DESKTOP: AtomicUsize = AtomicUsize::new(0);
tokio::task_local! { static REQUEST: Locale; }

impl Locale {
    pub const ALL: [Self; 5] = [Self::ZhTw, Self::ZhCn, Self::EnUs, Self::KoKr, Self::JaJp];
    pub fn parse(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|l| l.tag() == value)
            .unwrap_or_default()
    }
    pub fn tag(self) -> &'static str {
        ["zh-TW", "zh-CN", "en-US", "ko-KR", "ja-JP"][self as usize]
    }
    pub fn dragon(self) -> &'static str {
        ["zh_TW", "zh_CN", "en_US", "ko_KR", "ja_JP"][self as usize]
    }
    pub fn community(self) -> &'static str {
        ["zh_tw", "zh_cn", "default", "ko_kr", "ja_jp"][self as usize]
    }
    pub fn alias(self) -> &'static str {
        ["tw", "cn", "en", "ko", "ja"][self as usize]
    }
    pub fn select(self) {
        DESKTOP.store(self as usize, Ordering::Release)
    }
    pub fn current() -> Self {
        REQUEST
            .try_with(|v| *v)
            .unwrap_or_else(|_| Self::ALL[DESKTOP.load(Ordering::Acquire)])
    }
    pub fn run<R>(self, f: impl FnOnce() -> R) -> R {
        REQUEST.sync_scope(self, f)
    }
    pub fn translate(self, key: &'static str) -> &'static str {
        if self == Self::ZhTw {
            return key;
        }
        static MESSAGES: OnceLock<HashMap<String, [String; 4]>> = OnceLock::new();
        let rows = MESSAGES.get_or_init(|| {
            serde_json::from_str(include_str!("messages.json")).expect("translation catalog")
        });
        &rows[key][self as usize - 1]
    }
}
pub fn tr(key: &'static str) -> &'static str {
    Locale::current().translate(key)
}

// Values are formatted by Rust at the call site. Translations may reorder
// numbered fields without changing precision or interpreting user-supplied text.
pub fn render(key: &'static str, values: &[std::fmt::Arguments<'_>]) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    let mut parts = tr(key).split('{');
    out.push_str(parts.next().unwrap_or_default());
    for part in parts {
        let (index, tail) = part.split_once('}').expect("translation placeholder");
        let i: usize = index.parse().expect("field number");
        out.write_fmt(values[i]).unwrap();
        out.push_str(tail);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{advisor, combos, data::*, snapshot};
    use serde_json::json;

    fn check_text(locale: Locale, value: &V) {
        if matches!(locale, Locale::EnUs | Locale::KoKr) {
            let text = value.to_string();
            assert!(
                !text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
                "{locale:?} {text}"
            );
        }
    }
    #[test]
    fn locale_and_resource_parsing() {
        assert_eq!(Locale::parse("unknown"), Locale::ZhTw);
        for (locale, resource) in Locale::ALL
            .into_iter()
            .zip(["魔力", "法力", "Mana", "마나", "マナ"])
        {
            assert_eq!(Locale::parse(locale.tag()), locale);
            assert!(uses_mana(&json!({"mana":resource})));
        }
        assert!(uses_mana(&json!({"usesMana":true})));
        assert!(!uses_mana(&json!({"mana":"Energy"})));
    }
    #[test]
    fn bundled_official_catalog_and_cross_language_names() {
        let old: crate::store::Config = serde_json::from_str("{}").unwrap();
        assert_eq!(old.locale, "zh-TW");
        for locale in Locale::ALL {
            let mut db = snapshot()["db"].clone();
            localize(&mut db, locale);
            for (id, c) in db["champ"].as_object().unwrap() {
                assert_eq!(champion_id_for_name(s(&c["name"])), id.parse().ok());
                assert!(c["usesMana"].is_boolean());
                check_text(locale, &c["title"]);
            }
            for a in db["aug"].as_object().unwrap().values() {
                assert_eq!(a["name"], a[locale.alias()]);
                assert!(!s(&a["text"]).is_empty());
                check_text(locale, &a["text"]);
                for alias in Locale::ALL {
                    assert!(!s(&a[alias.alias()]).is_empty());
                }
            }
            for kind in ["aug", "champ", "item", "spell", "rune"] {
                for row in db[kind].as_object().unwrap().values() {
                    assert!(!s(&row["name"]).is_empty());
                    check_text(locale, &row["name"]);
                }
            }
        }
    }
    #[test]
    fn translations_complete_and_keep_fields() {
        for raw in [
            include_str!("messages.json"),
            include_str!("advisor/offmeta_i18n.json"),
        ] {
            let rows: HashMap<String, [String; 4]> = serde_json::from_str(raw).unwrap();
            for (key, row) in rows {
                for (locale, text) in Locale::ALL[1..].iter().zip(row) {
                    check_text(*locale, &json!(text));
                    assert!(!text.trim().is_empty() && !text.contains("???"), "{key}");
                    let count = key.matches('{').count();
                    assert_eq!(count, text.matches('{').count(), "{key}");
                    for i in 0..count {
                        assert!(text.contains(&format!("{{{i}}}")), "{key} {text}");
                    }
                }
            }
        }
    }
    #[test]
    fn identical_math_and_localized_output() {
        let mut baseline = None;
        for lang in Locale::ALL {
            let mut db = snapshot()["db"].clone();
            localize(&mut db, lang);
            let mut scores = vec![];
            let index = advisor::offmeta::index(lang);
            assert_eq!(list(&index).len(), 81);
            check_text(lang, &index);
            for (id, det) in snapshot()["details"].as_object().unwrap() {
                for mode in ["mayhem", "aram"] {
                    let health = advisor::health_summary(&db, det, mode == "mayhem");
                    check_text(lang, &health);
                    let result = advisor::analyze(
                        &db,
                        det,
                        &json!({"id":det["id"],"mode":mode,"locale":lang.tag(),"picked":[1205],"offer":[1134,1041,1095,1115],"enemies":[{"id":22},{"id":16},{"id":54}]}),
                    );
                    check_text(lang, &result);
                    let cards = list(&result["cards"])
                        .iter()
                        .map(|c| json!([c["score"], c["route"]["core"]]))
                        .collect::<Vec<_>>();
                    let styles = list(&result["playstyles"])
                        .iter()
                        .map(|st| {
                            json!([
                                st["id"],
                                st["health"]["estimatedWr"],
                                st["recommendationScore"]
                            ])
                        })
                        .collect::<Vec<_>>();
                    scores.push(json!([
                        id,
                        cards,
                        result["best"],
                        result["threshold"],
                        result["build"]["core"],
                        result["build"]["late"],
                        result["activeStyle"]["id"],
                        styles
                    ]));
                }
            }
            for me in [429, 517, 516, 141, 350, 121, 157] {
                let team = [54, 61, 32, 222];
                let enemies = [429, 22, 51, 99, 115];
                let plan = json!(combos::analyze_team(
                    &db,
                    "aram",
                    me,
                    &team,
                    &[44, 131, 111],
                    &enemies
                ));
                check_text(lang, &plan);
                assert!(plan["teamComp"]["estimatedWr"].is_number());
                assert!(plan["bestId"].is_number());
                let live=json!(combos::plan_match(&db,&serde_json::from_value(json!({"myId":me,"team":team,"enemies":enemies,"mode":"aram","phase":"live","time":1,"level":14,"locale":lang.tag()})).unwrap()));
                check_text(lang, &live);
                if me != 157 {
                    assert_eq!(list(&live["decisions"]).len(), 1);
                }
                scores.push(json!([
                    plan["teamComp"]["estimatedWr"],
                    plan["bestId"],
                    live["decisions"][0]["options"][0]["key"],
                    plan["matchup"]["allyWinPct"],
                    plan["benchRanking"][0]["totalScore"]
                ]));
            }
            if let Some(ref expected) = baseline {
                assert_eq!(expected, &scores, "{lang:?}");
            } else {
                baseline = Some(scores);
            }
        }
    }
}
