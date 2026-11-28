//! Resolve reviewed text overlays before any card detail or battle display is delivered.

use crate::error::{ApiError, unreviewed_card_text};

use engine_core::{TextField, TextOrigin};
use entity::card_localizations::Model;
use std::collections::BTreeMap;

pub(super) struct Localization {
    pub loc: Model,
    pub origins: BTreeMap<TextField, TextOrigin>,
}

fn text(loc: &Model, field: TextField) -> Option<&str> {
    match field {
        TextField::Effect => loc.effect.as_deref(),
        TextField::InheritedEffect => loc.inherited_effect.as_deref(),
        TextField::SecurityEffect => loc.security_effect.as_deref(),
    }
}

fn base<'a>(locs: &'a [Model], language: &str) -> Option<&'a Model> {
    locs.iter()
        .find(|loc| loc.language == language && loc.parallel_id == 0)
        .or_else(|| locs.iter().find(|loc| loc.language == language))
}

pub(super) fn resolve(number: &str, locs: Vec<Model>) -> Result<Vec<Localization>, ApiError> {
    let records = engine_core::reviewed_card_texts(number).map_err(|_| unreviewed_card_text())?;
    for record in &records {
        let source = base(&locs, &record.source_language).and_then(|loc| text(loc, record.field));
        record
            .validate(
                base(&locs, &record.language).and_then(|loc| text(loc, record.field)),
                source,
            )
            .map_err(|_| unreviewed_card_text())?;
        for loc in locs
            .iter()
            .filter(|loc| loc.language == record.source_language)
        {
            record
                .validate_source_print(loc.parallel_id, text(loc, record.field))
                .map_err(|_| unreviewed_card_text())?;
        }
        for loc in locs.iter().filter(|loc| loc.language == record.language) {
            record
                .validate_print(loc.parallel_id, text(loc, record.field), source)
                .map_err(|_| unreviewed_card_text())?;
        }
    }
    let mut resolved: Vec<_> = locs
        .iter()
        .cloned()
        .map(|loc| Localization {
            loc,
            origins: BTreeMap::new(),
        })
        .collect();
    for record in records {
        if !resolved
            .iter()
            .any(|entry| entry.loc.language == record.language)
        {
            let Some(mut loc) = base(&locs, &record.source_language).cloned() else {
                return Err(unreviewed_card_text());
            };
            loc.language = record.language.clone();
            loc.parallel_id = 0;
            loc.effect = None;
            loc.inherited_effect = None;
            loc.security_effect = None;
            resolved.push(Localization {
                loc,
                origins: BTreeMap::new(),
            });
        }
        for entry in resolved
            .iter_mut()
            .filter(|entry| entry.loc.language == record.language)
        {
            if record.official_prints.contains(&entry.loc.parallel_id) {
                continue;
            }
            if let Some(metadata) = &record.localization {
                entry.loc.name = metadata.name.clone();
                entry.loc.rarity = Some(metadata.rarity.clone());
                entry.loc.digi_types = serde_json::json!(metadata.digi_types);
            }
            match record.field {
                TextField::Effect => entry.loc.effect = record.text.clone(),
                TextField::InheritedEffect => entry.loc.inherited_effect = record.text.clone(),
                TextField::SecurityEffect => entry.loc.security_effect = record.text.clone(),
            }
            if let Some(origin) = &record.origin {
                entry.origins.insert(record.field, origin.clone());
            }
        }
    }
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(number: &str) -> Vec<Model> {
        let card: serde_json::Value =
            include_str!("../../../engine-core/data/text-sources/reviewed-corpus/cards.jsonl")
                .lines()
                .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
                .find(|card| card["card_number"] == number)
                .unwrap();
        card["localizations"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(language, loc)| Model {
                id: 0,
                card_number: number.into(),
                language: language.clone(),
                parallel_id: 0,
                name: loc["name"].as_str().unwrap().into(),
                effect: loc["effect"].as_str().map(str::to_owned),
                inherited_effect: loc["inherited_effect"].as_str().map(str::to_owned),
                security_effect: loc["security_effect"].as_str().map(str::to_owned),
                digi_types: loc["digi_types"].clone(),
                rarity: loc["rarity"].as_str().map(str::to_owned),
                image_path: None,
                source_url: None,
            })
            .collect()
    }

    #[test]
    fn true_representatives_share_reviewed_text_and_origin_without_marking_official_text() {
        for (number, field) in [
            ("P-009", TextField::InheritedEffect),
            ("P-010", TextField::Effect),
            ("P-058", TextField::Effect),
        ] {
            let resolved = resolve(number, fixture(number)).unwrap();
            let translated = resolved
                .iter()
                .find(|entry| entry.loc.language == "zh-Hant")
                .unwrap();
            assert!(text(&translated.loc, field).is_some_and(|text| !text.is_empty()));
            assert!(matches!(
                translated.origins[&field],
                TextOrigin::UnofficialTranslation { .. }
            ));
            let official = resolved
                .iter()
                .find(|entry| entry.loc.language == "ja")
                .unwrap();
            assert!(official.origins.is_empty());
            assert_eq!(translated.loc.parallel_id, 0);
            assert!(!translated.loc.name.is_empty());
        }
        let resolved = resolve("P-058", fixture("P-058")).unwrap();
        let english = resolved
            .iter()
            .find(|entry| entry.loc.language == "en")
            .unwrap();
        assert!(matches!(
            english.origins[&TextField::Effect],
            TextOrigin::OfficialCorrection { .. }
        ));
        assert!(english.loc.effect.as_deref().unwrap().contains("red Tamer"));
    }

    #[test]
    fn official_corrections_and_reviewed_existing_prints_share_the_full_field_resolver() {
        for (number, language, field) in [
            ("EX10-016", "en", TextField::Effect),
            ("BT12-030", "ja", TextField::Effect),
            ("BT25-085", "zh-Hant", TextField::Effect),
            ("BT7-090", "zh-Hans", TextField::SecurityEffect),
        ] {
            let records = engine_core::reviewed_card_texts(number).unwrap();
            let record = records
                .iter()
                .find(|r| r.language == language && r.field == field)
                .unwrap();
            assert!(matches!(
                record.origin,
                Some(TextOrigin::OfficialCorrection { .. })
            ));
            let locs: Vec<Model> = serde_json::from_str::<Vec<serde_json::Value>>(include_str!(
                "fixtures/legacy-print.json"
            ))
            .unwrap()
            .into_iter()
            .filter(|loc| loc["card_number"] == number)
            .map(|loc| Model {
                id: 0,
                card_number: number.into(),
                language: loc["language"].as_str().unwrap().into(),
                parallel_id: loc["parallel_id"].as_i64().unwrap() as i32,
                name: number.into(),
                effect: loc["effect"].as_str().map(str::to_owned),
                inherited_effect: loc["inherited_effect"].as_str().map(str::to_owned),
                security_effect: loc["security_effect"].as_str().map(str::to_owned),
                digi_types: serde_json::json!([]),
                rarity: None,
                image_path: None,
                source_url: None,
            })
            .collect();
            for resolved in resolve(number, locs)
                .unwrap()
                .iter()
                .filter(|r| r.loc.language == language)
            {
                assert_eq!(text(&resolved.loc, field), record.text.as_deref());
            }
        }
        let records = engine_core::reviewed_card_texts("BT12-030").unwrap();
        let record = records
            .iter()
            .find(|r| r.language == "ja" && r.field == TextField::Effect)
            .unwrap();
        assert!(!record.corpus_prints.is_empty());
        let (parallel_id, raw) = record.corpus_prints.iter().next().unwrap();
        assert!(
            record
                .validate_print(*parallel_id, Some(raw), Some(&record.source_corpus))
                .is_ok()
        );
        assert!(
            record
                .validate_print(*parallel_id, Some("changed"), Some(&record.source_corpus))
                .is_err()
        );
        assert!(
            record
                .validate_print(999, Some(raw), Some(&record.source_corpus))
                .is_err()
        );
    }

    #[test]
    fn changed_or_new_source_prints_require_review_without_rejecting_known_variants() {
        let source = fixture("P-009");
        let mut alternate = base(&source, "ja").unwrap().clone();
        alternate.parallel_id = 1;
        let mut unchanged = source.clone();
        unchanged.push(alternate.clone());
        assert!(resolve("P-009", unchanged).is_ok());
        alternate.inherited_effect = Some("new official source text".into());
        let mut changed = source;
        changed.push(alternate);
        assert!(resolve("P-009", changed).is_err());

        let mut source = fixture("LM-020");
        let prints: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("fixtures/legacy-print.json")).unwrap();
        for language in ["en", "zh-Hans"] {
            let raw = prints
                .iter()
                .find(|loc| {
                    loc["card_number"] == "LM-020"
                        && loc["language"] == language
                        && loc["parallel_id"] == 1
                })
                .unwrap();
            let mut alternate = base(&source, language).unwrap().clone();
            alternate.parallel_id = 1;
            alternate.effect = raw["effect"].as_str().map(str::to_owned);
            source.push(alternate);
        }
        let resolved = resolve("LM-020", source.clone()).unwrap();
        for language in ["en", "zh-Hans"] {
            let original = base(&source, language).unwrap();
            let raw = source
                .iter()
                .find(|loc| loc.language == language && loc.parallel_id == 1)
                .unwrap();
            let official = resolved
                .iter()
                .find(|entry| entry.loc.language == language && entry.loc.parallel_id == 1)
                .unwrap();
            assert_eq!(official.loc.effect, raw.effect);
            assert!(official.origins.is_empty());
            let translated = resolved
                .iter()
                .find(|entry| entry.loc.language == language && entry.loc.parallel_id == 0)
                .unwrap();
            assert_ne!(translated.loc.effect, original.effect);
            assert!(matches!(
                translated.origins[&TextField::Effect],
                TextOrigin::UnofficialTranslation { .. }
            ));
        }
        let records = engine_core::reviewed_card_texts("LM-020").unwrap();
        let record = records
            .iter()
            .find(|r| r.source_language == "ja" && r.field == TextField::Effect)
            .unwrap();
        let raw: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("fixtures/legacy-print.json")).unwrap();
        let print = raw
            .iter()
            .find(|loc| {
                loc["card_number"] == "LM-020" && loc["language"] == "ja" && loc["parallel_id"] == 1
            })
            .unwrap();
        let mut alternate = base(&source, "ja").unwrap().clone();
        alternate.parallel_id = 1;
        alternate.effect = print["effect"].as_str().map(str::to_owned);
        let mut known = source.clone();
        known.push(alternate.clone());
        assert!(resolve("LM-020", known).is_ok());
        assert!(
            record
                .validate_source_print(1, alternate.effect.as_deref())
                .is_ok()
        );
        alternate.effect = Some("changed known source print".into());
        let mut changed = source;
        changed.push(alternate);
        assert!(resolve("LM-020", changed).is_err());
    }

    #[test]
    fn changed_source_or_new_official_print_requires_review_even_for_previously_empty_boxes() {
        let mut source = fixture("P-009");
        source
            .iter_mut()
            .find(|loc| loc.language == "ja")
            .unwrap()
            .inherited_effect = Some("changed".into());
        assert_eq!(
            resolve("P-009", source).err().unwrap().0,
            axum::http::StatusCode::CONFLICT
        );
        let mut locs = fixture("P-009");
        let mut new_print = locs[0].clone();
        new_print.language = "zh-Hant".into();
        new_print.parallel_id = 1;
        new_print.inherited_effect = None;
        new_print.security_effect = Some("new official text".into());
        locs.push(new_print);
        assert_eq!(
            resolve("P-009", locs).err().unwrap().0,
            axum::http::StatusCode::CONFLICT
        );
    }
}
