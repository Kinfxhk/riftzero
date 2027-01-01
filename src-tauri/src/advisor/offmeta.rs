//! Immutable build definitions. Resolve augment IDs against the current catalog at evaluation time.
use super::{key, styles::StyleId};
use crate::{data::*, i18n::Locale};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::OnceLock;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Build {
    #[serde(skip_serializing)]
    pub champ_id: u64,
    #[serde(skip_serializing)]
    pub style: StyleId,
    #[serde(skip_serializing)]
    pub title: String,
    pub category: String,
    pub starter: Vec<u64>,
    #[serde(skip_serializing)]
    pub core: Vec<u64>,
    #[serde(skip_serializing)]
    pub late: Vec<u64>,
    #[serde(skip_serializing)]
    pub boots: Vec<u64>,
    pub skills: Vec<String>,
    pub runes: V,
    pub scaling_note: String,
    #[serde(skip_serializing)]
    pub key_augments: Vec<String>,
    #[serde(default, skip_serializing)]
    pub anti_augments: Vec<String>,
}

impl Build {
    pub fn augment_ids(&self, db: &V) -> Vec<u64> {
        let Some(pool) = db["aug"].as_object() else {
            return vec![];
        };
        let by_key = pool
            .values()
            .map(|a| (key(a), n(&a["id"])))
            .collect::<std::collections::HashMap<_, _>>();
        self.key_augments
            .iter()
            .filter_map(|k| by_key.get(k).copied())
            .collect()
    }
}
pub(super) fn catalog() -> &'static [Build] {
    static BUILDS: [OnceLock<Vec<Build>>; 5] = [const { OnceLock::new() }; 5];
    let locale = Locale::current();
    BUILDS[locale as usize].get_or_init(|| {
        let mut builds: Vec<Build> =
            serde_json::from_str(include_str!("offmeta.json")).expect("embedded playstyles");
        if locale != Locale::ZhTw {
            let rows: std::collections::HashMap<String, [String; 4]> =
                serde_json::from_str(include_str!("offmeta_i18n.json"))
                    .expect("playstyle translations");
            for b in &mut builds {
                b.title = rows[&b.title][locale as usize - 1].clone();
                b.scaling_note = rows[&b.scaling_note][locale as usize - 1].clone();
            }
        }
        builds
    })
}
pub(crate) fn index(locale: Locale) -> V {
    locale.run(index_current)
}
fn index_current() -> V {
    V::Array(
        catalog()
            .iter()
            .map(|b| {
                json!({
                    "champId":b.champ_id, "style":b.style, "title":b.title,
                    "category":b.category, "core":b.core, "scalingNote":b.scaling_note
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn catalog_integrity() {
        let mut pairs = HashSet::new();
        let mut champs = HashSet::new();
        let db = &crate::snapshot()["db"];
        for b in catalog() {
            assert!(pairs.insert((b.champ_id, b.style)));
            champs.insert(b.champ_id);
            assert!(db["champ"][b.champ_id.to_string()].is_object());
            assert_eq!(b.augment_ids(db).len(), b.key_augments.len());
            assert_eq!(ids(&b.runes["selectedPerkIds"]).len(), 9);
            assert_ne!(b.runes["primaryStyleId"], b.runes["subStyleId"]);
            assert_eq!(b.core.len(), 3);
            assert_eq!(b.skills.len(), 3);
        }
        assert!(pairs.len() >= 70 && champs.len() >= 60);
        assert_eq!(list(&index(Locale::ZhTw)).len(), pairs.len());
    }
}
