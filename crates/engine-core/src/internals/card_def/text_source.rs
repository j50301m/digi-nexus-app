//! Reviewed text sources shared by card details and registered effect quotations.

use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextField {
    Effect,
    InheritedEffect,
    SecurityEffect,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextReference {
    pub card: String,
    pub language: String,
    pub field: TextField,
    pub source_url: String,
    pub source_sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TextOrigin {
    OfficialCorrection {
        reference: TextReference,
    },
    UnofficialTranslation {
        reference: TextReference,
        reviewed_by: String,
        reviewed_at: String,
        text_sha256: String,
    },
}

#[derive(Clone, Debug, Deserialize)]
pub struct ReviewedCardText {
    pub number: String,
    pub language: String,
    pub field: TextField,
    pub corpus_text: String,
    #[serde(default)]
    pub corpus_prints: BTreeMap<i32, String>,
    #[serde(default)]
    pub official_prints: BTreeSet<i32>,
    pub text: Option<String>,
    pub origin: Option<TextOrigin>,
    pub source_language: String,
    pub source_corpus: String,
    #[serde(default)]
    pub source_corpus_prints: BTreeMap<i32, String>,
    pub localization: Option<ReviewedLocalization>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ReviewedLocalization {
    pub name: String,
    pub digi_types: Vec<String>,
    pub rarity: String,
}

#[derive(Debug, Deserialize, Default)]
struct Catalog {
    fields: Vec<ReviewedCardText>,
    effects: BTreeMap<String, BTreeMap<String, BTreeMap<String, TextOrigin>>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreviewedCardText;

fn catalog() -> Result<&'static Catalog, UnreviewedCardText> {
    static CATALOG: OnceLock<Result<Catalog, UnreviewedCardText>> = OnceLock::new();
    CATALOG
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../../data/card-text-sources.json"))
                .map_err(|_| UnreviewedCardText)
        })
        .as_ref()
        .map_err(Clone::clone)
}

pub fn reviewed_card_texts(
    number: &str,
) -> Result<Vec<&'static ReviewedCardText>, UnreviewedCardText> {
    Ok(catalog()?
        .fields
        .iter()
        .filter(|record| record.number == number)
        .collect())
}

impl ReviewedCardText {
    /// A new official localization or changed source must be reviewed before replacing this overlay.
    pub fn validate(
        &self,
        corpus: Option<&str>,
        source: Option<&str>,
    ) -> Result<(), UnreviewedCardText> {
        self.validate_print(0, corpus, source)
    }

    pub fn validate_source_print(
        &self,
        parallel_id: i32,
        source: Option<&str>,
    ) -> Result<(), UnreviewedCardText> {
        let expected = self
            .source_corpus_prints
            .get(&parallel_id)
            .unwrap_or(&self.source_corpus);
        if source.unwrap_or_default() != expected {
            return Err(UnreviewedCardText);
        }
        Ok(())
    }

    pub fn validate_print(
        &self,
        parallel_id: i32,
        corpus: Option<&str>,
        source: Option<&str>,
    ) -> Result<(), UnreviewedCardText> {
        let expected = self
            .corpus_prints
            .get(&parallel_id)
            .unwrap_or(&self.corpus_text);
        if corpus.unwrap_or_default() != expected
            || source.unwrap_or_default() != self.source_corpus
        {
            return Err(UnreviewedCardText);
        }
        Ok(())
    }
}

impl super::EffectText {
    /// The binding supplies the source card/field; borrowed text keeps its original provenance.
    pub fn origin(
        &self,
        card: &str,
        language: &str,
    ) -> Result<Option<TextOrigin>, UnreviewedCardText> {
        Ok(catalog()?
            .effects
            .get(card)
            .and_then(|effects| effects.get(self.id))
            .and_then(|languages| languages.get(language))
            .cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previously_reviewed_translations_keep_their_japanese_reference_in_registered_effects() {
        let registry = crate::card_registry();
        for number in [
            "ST6-04", "BT17-100", "BT23-044", "BT23-067", "EX3-057", "BT2-104",
        ] {
            let card = registry.get(number).unwrap();
            assert!(card.effect_texts.iter().any(|effect| matches!(
                effect.origin(number, "zh-Hant").unwrap(),
                Some(TextOrigin::UnofficialTranslation { reference, .. }) if reference.card == number && reference.language == "ja"
            )), "{number}");
        }
    }

    #[test]
    fn reviewed_translation_rejects_changed_source_and_new_official_text() {
        let records = reviewed_card_texts("P-009").unwrap();
        let record = records
            .iter()
            .find(|r| r.field == TextField::InheritedEffect)
            .unwrap();
        assert!(matches!(
            record.origin,
            Some(TextOrigin::UnofficialTranslation { .. })
        ));
        assert_eq!(record.validate(None, Some(&record.source_corpus)), Ok(()));
        assert_eq!(
            record.validate(None, Some("changed official source")),
            Err(UnreviewedCardText)
        );
        assert_eq!(
            record.validate(
                Some("new official translation"),
                Some(&record.source_corpus)
            ),
            Err(UnreviewedCardText)
        );
        assert!(reviewed_card_texts("BT1-001").unwrap().is_empty());
    }
}
