//! Rulings that the official site's own UNMARKED face carries the error.
//!
//! Writing only the unmarked face (`ADR-0006 in docs/architecture.md`) is the DEFAULT that keeps a typo on a
//! reprint from winning silently; it is not a claim that the unmarked face is true. Both faces
//! are the same card, so a disagreement is always a data-entry error on the site, and it points
//! the other way whenever the newer printing carries a correction the older page never got.
//! When a human rules that way round, the next crawl would write the wrong value straight back
//! unless the ruling lives somewhere the crawl reads — this file.
//!
//! The corrections are applied after parsing and before writing, so the database, the dump, the
//! search index and the card detail page are all right from one place. Correcting only the
//! hand-written engine card file and silencing the audit leaves the value the PLAYER sees wrong:
//! card detail reads the database. Apply the correction before persistence.
//!
//! Every entry records what the site prints as well as what it should print, and a crawl that
//! finds the site printing anything else says so and fails. An exception list nobody re-checks
//! turns into decoration (`ADR-0004 in docs/architecture.md`), and the way this one goes stale is the site quietly
//! fixing its own page.

use domain::{CardCore, CardType, Color, DigivolveRequirement};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::LazyLock;

const DATA: &str = include_str!("../data/print_overrides.json");

/// The committed rulings (see `data/print_overrides.json`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Overrides {
    #[serde(rename = "overrides")]
    entries: Vec<PrintOverride>,
}

/// One ruling: on this card and field, the site is wrong.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrintOverride {
    pub card_number: String,
    /// The date a human ruled it (YYYY-MM-DD).
    pub ruled: String,
    /// What they ruled FROM — an official URL or Q&A id. Not decoration: it is the whole
    /// difference between a later reader re-checking a ruling and re-deriving it.
    pub source: String,
    /// Why the site's page is the wrong one, in a sentence.
    pub why: String,
    #[serde(flatten)]
    pub correction: Correction,
}

impl PrintOverride {
    /// Identity for "has this entry ever fired" bookkeeping — one ruling per card per field.
    pub fn key(&self) -> String {
        match &self.correction {
            // A localized column can be wrong in one language and right in another, so the ruling
            // is per language and so is its bookkeeping identity.
            Correction::DigiTypes { language, .. }
            | Correction::InheritedEffect { language, .. }
            | Correction::SecurityEffect { language, .. } => {
                format!(
                    "{} {}({language})",
                    self.card_number,
                    self.correction.field_name()
                )
            }
            _ => format!("{} {}", self.card_number, self.correction.field_name()),
        }
    }

    /// The language this ruling is about, for the localized column; `None` for the neutral ones,
    /// which one row carries for all four languages.
    pub fn language(&self) -> Option<&str> {
        match &self.correction {
            Correction::DigiTypes { language, .. }
            | Correction::InheritedEffect { language, .. }
            | Correction::SecurityEffect { language, .. } => Some(language),
            _ => None,
        }
    }
}

/// Which field is corrected, the value it should hold, and the value the site prints.
///
/// Typed per field rather than a free-form string: a misspelt field name is then a parse error
/// on the whole file instead of an entry that silently matches nothing. The variants mirror
/// `disagreement::core_fields`, so anything the disagreement report can name, a ruling can fix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "field", rename_all = "snake_case")]
pub enum Correction {
    Colors {
        value: Vec<Color>,
        site_value: Vec<Color>,
    },
    CardType {
        value: CardType,
        site_value: CardType,
    },
    Level {
        value: Option<i32>,
        site_value: Option<i32>,
    },
    Dp {
        value: Option<i32>,
        site_value: Option<i32>,
    },
    PlayCost {
        value: Option<i32>,
        site_value: Option<i32>,
    },
    Attribute {
        value: Option<String>,
        site_value: Option<String>,
    },
    Form {
        value: Option<String>,
        site_value: Option<String>,
    },
    DigivolveRequirements {
        value: Vec<DigivolveRequirement>,
        site_value: Vec<DigivolveRequirement>,
    },
    /// Localized types, optionally limited to specific printings.
    DigiTypes {
        language: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parallel_ids: Option<Vec<i32>>,
        value: Vec<String>,
        site_value: Vec<String>,
    },
    /// Text corrections name the affected printings; later faces may use different wording.
    InheritedEffect {
        language: String,
        parallel_ids: Vec<i32>,
        value: Option<String>,
        site_value: Option<String>,
    },
    SecurityEffect {
        language: String,
        parallel_ids: Vec<i32>,
        value: Option<String>,
        site_value: Option<String>,
    },
}

/// What happened when a ruling met the crawled card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The site printed what the ruling says it prints, and the ruled value is now in place.
    Corrected,
    /// The site now prints the ruled value itself. The entry has stopped being a correction and
    /// has to be deleted — this is how an unchecked list would start decaying.
    SiteAgreesNow,
    /// The site prints neither value. The page moved under the ruling, so its premise no longer
    /// holds and a human has to look again.
    SiteMoved,
}

/// One ruling as it met one crawled face.
#[derive(Debug, Clone)]
pub struct Applied<'a> {
    pub entry: &'a PrintOverride,
    settled: Settled,
}

impl Applied<'_> {
    pub fn outcome(&self) -> Outcome {
        self.settled.outcome
    }

    /// Does this ruling need a human to look at it again before the next crawl?
    pub fn in_doubt(&self) -> bool {
        !matches!(self.settled.outcome, Outcome::Corrected)
    }

    /// Does the entry change anything at all, or does it "correct" the site's value to itself?
    /// Independent of what this particular crawl found.
    pub fn corrects_something(&self) -> bool {
        self.settled.corrects
    }
}

impl fmt::Display for Applied<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let e = self.entry;
        let field = e.correction.field_name();
        let s = &self.settled;
        let provenance = format!("ruled {} from {}", e.ruled, e.source);
        match s.outcome {
            Outcome::Corrected => write!(
                f,
                "{} {field}: {} -> {} ({provenance})",
                e.card_number, s.site, s.ruled
            ),
            Outcome::SiteAgreesNow => write!(
                f,
                "{} {field}: the site now prints {} itself, so this ruling corrects nothing and \
                 must be deleted ({provenance})",
                e.card_number, s.ruled
            ),
            Outcome::SiteMoved => write!(
                f,
                "{} {field}: the site prints {}, not the {} this ruling was made against — \
                 recheck it before the {} below is trusted ({provenance})",
                e.card_number, s.found, s.site, s.ruled
            ),
        }
    }
}

impl Overrides {
    /// Build from a known list — the injection point for tests, and for anything that must not
    /// depend on what the committed file happens to hold today.
    pub fn from_entries(entries: Vec<PrintOverride>) -> Self {
        Self { entries }
    }

    pub fn entries(&self) -> &[PrintOverride] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Apply every ruling recorded for this card to a core about to be written.
    ///
    /// The ruled value is installed whatever the site says, including the `SiteMoved` case: the
    /// ruling is about the physical card, and the page is the thing being distrusted. What a
    /// surprising page changes is whether a human is asked to look again, which is what the
    /// returned outcomes carry.
    pub fn apply(&self, core: &mut CardCore) -> Vec<Applied<'_>> {
        let number = core.card_number.clone();
        let mut out = Vec::new();
        for entry in self
            .entries
            .iter()
            .filter(|e| e.card_number == number && e.correction.corrects_core())
        {
            let settled = entry.correction.apply_to(core);
            out.push(Applied { entry, settled });
        }
        out
    }

    /// The localized half of [`Self::apply`]: rulings for this card, language and printing.
    /// Split from `apply` because the two are written by different repo calls (`upsert_core` vs `upsert_localization`) and gated by different things — but both are
    /// booked into the same summary, so one stale ruling anywhere still stops the run.
    pub fn apply_localization(
        &self,
        number: &str,
        loc: &mut domain::CardLocalization,
    ) -> Vec<Applied<'_>> {
        let mut out = Vec::new();
        for entry in self
            .entries
            .iter()
            .filter(|e| e.card_number == number && e.language().is_some_and(|l| l == loc.language))
        {
            let settled = match &entry.correction {
                Correction::DigiTypes {
                    parallel_ids,
                    value,
                    site_value,
                    ..
                } if parallel_ids
                    .as_ref()
                    .is_none_or(|ids| ids.contains(&loc.parallel_id)) =>
                {
                    settle(&mut loc.digi_types, value, site_value)
                }
                Correction::InheritedEffect {
                    parallel_ids,
                    value,
                    site_value,
                    ..
                } if parallel_ids.contains(&loc.parallel_id) => {
                    settle(&mut loc.inherited_effect, value, site_value)
                }
                Correction::SecurityEffect {
                    parallel_ids,
                    value,
                    site_value,
                    ..
                } if parallel_ids.contains(&loc.parallel_id) => {
                    settle(&mut loc.security_effect, value, site_value)
                }
                _ => continue,
            };
            out.push(Applied { entry, settled });
        }
        out
    }
}

/// The committed rulings, parsed once.
///
/// An unparsable file is an error rather than an empty list: applying no rulings would put
/// values a human has already corrected back in front of players, and it would do it silently.
/// A misspelt FIELD name is already a parse error (the typed [`Correction`] enum sees to it). A
/// misspelt LANGUAGE would not be: [`judges_entry`](crate::sync) would never select the entry under
/// any `--lang`, and [`Overrides::apply_localization`] would never match a real localization — a
/// ruling that is neither applied nor ever reported unused. Same failure the typed enum exists to
/// stop, so it gets the same treatment.
///
/// A free function rather than a closure inside [`committed`] so a test can feed it a bad entry;
/// `committed` only ever sees the committed file, which is (and must stay) valid.
fn reject_unknown_languages(entries: &[PrintOverride]) -> Result<(), String> {
    const CODES: [&str; 4] = ["en", "ja", "zh-Hant", "zh-Hans"];
    for e in entries {
        if let Some(lang) = e.language()
            && !CODES.contains(&lang)
        {
            return Err(format!(
                "{}: {lang:?} is not a language this crawl has ({CODES:?}) — a ruling scoped to a \
                 language nothing produces would never fire and never be reported unused",
                e.key()
            ));
        }
    }
    Ok(())
}

pub fn committed() -> Result<&'static Overrides, &'static str> {
    static PARSED: LazyLock<Result<Overrides, String>> = LazyLock::new(|| {
        let parsed: Overrides = serde_json::from_str(DATA).map_err(|e| e.to_string())?;
        reject_unknown_languages(&parsed.entries)?;
        Ok(parsed)
    });
    PARSED.as_ref().map_err(String::as_str)
}

/// The three renderings a report line needs, produced by the same pass that writes the value.
#[derive(Debug, Clone)]
struct Settled {
    outcome: Outcome,
    /// The value the ruling installs.
    ruled: String,
    /// The value the ruling says the site prints.
    site: String,
    /// What the site actually printed this time.
    found: String,
    /// Whether the ruled value and the site's value are different at all.
    corrects: bool,
}

impl Correction {
    /// The corrected field, using the domain column name.
    pub fn field_name(&self) -> &'static str {
        match self {
            Correction::Colors { .. } => "colors",
            Correction::CardType { .. } => "card_type",
            Correction::Level { .. } => "level",
            Correction::Dp { .. } => "dp",
            Correction::PlayCost { .. } => "play_cost",
            Correction::Attribute { .. } => "attribute",
            Correction::Form { .. } => "form",
            Correction::DigivolveRequirements { .. } => "digivolve_requirements",
            Correction::DigiTypes { .. } => "digi_types",
            Correction::InheritedEffect { .. } => "inherited_effect",
            Correction::SecurityEffect { .. } => "security_effect",
        }
    }

    fn apply_to(&self, core: &mut CardCore) -> Settled {
        match self {
            Correction::Colors { value, site_value } => settle(&mut core.colors, value, site_value),
            Correction::CardType { value, site_value } => {
                settle(&mut core.card_type, value, site_value)
            }
            Correction::Level { value, site_value } => settle(&mut core.level, value, site_value),
            Correction::Dp { value, site_value } => settle(&mut core.dp, value, site_value),
            Correction::PlayCost { value, site_value } => {
                settle(&mut core.play_cost, value, site_value)
            }
            Correction::Attribute { value, site_value } => {
                settle(&mut core.attribute, value, site_value)
            }
            Correction::Form { value, site_value } => settle(&mut core.form, value, site_value),
            Correction::DigivolveRequirements { value, site_value } => {
                settle(&mut core.digivolve_requirements, value, site_value)
            }
            // Not a `CardCore` field — `Overrides::apply` never routes one here.
            Correction::DigiTypes { .. }
            | Correction::InheritedEffect { .. }
            | Correction::SecurityEffect { .. } => {
                unreachable!("localized correction cannot reach CardCore")
            }
        }
    }

    /// Whether this ruling corrects the language-neutral row or a localized column.
    fn corrects_core(&self) -> bool {
        !matches!(
            self,
            Correction::DigiTypes { .. }
                | Correction::InheritedEffect { .. }
                | Correction::SecurityEffect { .. }
        )
    }
}

/// Install `value`, and say what the field held before it was installed.
///
/// "The site already agrees" is tested BEFORE "the site prints what the ruling expected", so a
/// nonsense entry claiming to correct a value to itself reads as stale rather than as working.
fn settle<T: Clone + PartialEq + fmt::Debug>(slot: &mut T, value: &T, site_value: &T) -> Settled {
    let outcome = if *slot == *value {
        Outcome::SiteAgreesNow
    } else if *slot == *site_value {
        Outcome::Corrected
    } else {
        Outcome::SiteMoved
    };
    let settled = Settled {
        outcome,
        ruled: format!("{value:?}"),
        site: format!("{site_value:?}"),
        found: format!("{slot:?}"),
        corrects: *value != *site_value,
    };
    *slot = value.clone();
    settled
}

#[cfg(test)]
mod tests {
    use super::*;

    fn core(number: &str) -> CardCore {
        CardCore {
            card_number: number.to_string(),
            colors: vec![Color::Yellow],
            card_type: CardType::Digimon,
            level: Some(6),
            dp: Some(12000),
            play_cost: Some(12),
            attribute: Some("Virus".to_string()),
            form: Some("Mega".to_string()),
            digivolve_requirements: vec![DigivolveRequirement {
                colors: vec![Color::Yellow],
                level: Some(5),
                cost: Some(4),
            }],
        }
    }

    fn loc(number: &str, language: &str, digi_types: &[&str]) -> domain::CardLocalization {
        domain::CardLocalization {
            language: language.to_string(),
            parallel_id: 0,
            name: number.to_string(),
            effect: None,
            inherited_effect: None,
            security_effect: None,
            digi_types: digi_types.iter().map(|t| t.to_string()).collect(),
            rarity: None,
            image_path: None,
            source_url: None,
        }
    }

    fn digi_types_ruling(number: &str, language: &str) -> PrintOverride {
        PrintOverride {
            card_number: number.to_string(),
            ruled: "2026-08-22".into(),
            source: "https://example.invalid/card.png".into(),
            why: "the printed type cell".into(),
            correction: Correction::DigiTypes {
                parallel_ids: None,
                language: language.to_string(),
                value: vec!["Unknown".into()],
                site_value: vec!["Unidentified".into()],
            },
        }
    }

    /// The localized column is corrected only in the language the ruling names — the case
    /// `BT12-057` forced, where the EN page swapped two cells and the JA page did not.
    #[test]
    fn a_digi_types_ruling_corrects_only_the_language_it_names() {
        let o = Overrides::from_entries(vec![digi_types_ruling("BT12-057", "en")]);

        let mut en = loc("BT12-057", "en", &["Unidentified"]);
        let applied = o.apply_localization("BT12-057", &mut en);
        assert_eq!(applied.len(), 1);
        assert_eq!(applied[0].outcome(), Outcome::Corrected);
        assert_eq!(en.digi_types, vec!["Unknown".to_string()]);

        // The JA page already prints the right cell, so no ruling names it and nothing is touched.
        let mut ja = loc("BT12-057", "ja", &["\u{4e0d}\u{660e}"]);
        assert!(o.apply_localization("BT12-057", &mut ja).is_empty());
        assert_eq!(ja.digi_types, vec!["\u{4e0d}\u{660e}".to_string()]);

        // And another card in the same language is left alone.
        let mut other = loc("BT12-058", "en", &["Unidentified"]);
        assert!(o.apply_localization("BT12-058", &mut other).is_empty());
    }

    /// A localized ruling never reaches `CardCore`, and a neutral ruling never reaches a
    /// localization — the two apply sites are written by different repo calls.
    #[test]
    fn the_two_halves_do_not_cross() {
        let o = Overrides::from_entries(vec![
            digi_types_ruling("BT12-057", "en"),
            level_ruling("BT12-057", 7, 6),
        ]);
        let mut c = core("BT12-057");
        let on_core = o.apply(&mut c);
        assert_eq!(on_core.len(), 1, "only the level ruling touches the core");
        assert_eq!(c.level, Some(7));

        let mut en = loc("BT12-057", "en", &["Unidentified"]);
        let on_loc = o.apply_localization("BT12-057", &mut en);
        assert_eq!(
            on_loc.len(),
            1,
            "only the digi_types ruling touches the localization"
        );
    }

    #[test]
    fn type_corrections_accept_legacy_scope_and_honor_explicit_printings() {
        let legacy = serde_json::to_value(Overrides::from_entries(vec![digi_types_ruling(
            "TEST", "en",
        )]))
        .unwrap();
        assert!(legacy["overrides"][0].get("parallel_ids").is_none());
        for (scope, expected) in [
            (None, [true, true, true, true, true]),
            (Some(vec![2, 3]), [false, false, true, true, false]),
            (Some(vec![]), [false, false, false, false, false]),
        ] {
            let mut input = legacy.clone();
            if let Some(ids) = &scope {
                input["overrides"][0]["parallel_ids"] = serde_json::json!(ids);
            }
            let overrides: Overrides = serde_json::from_value(input).unwrap();
            for id in 0..5 {
                let mut face = loc("TEST", "en", &["Unidentified"]);
                face.parallel_id = id;
                let applies = expected[id as usize];
                let applied = overrides.apply_localization("TEST", &mut face);
                assert_eq!(applied.len(), usize::from(applies));
                assert_eq!(
                    face.digi_types,
                    [if applies { "Unknown" } else { "Unidentified" }]
                );
            }
        }
    }

    fn level_ruling(number: &str, value: i32, site_value: i32) -> PrintOverride {
        PrintOverride {
            card_number: number.to_string(),
            ruled: "2026-08-21".to_string(),
            source: "https://world.digimoncard.com/rule/errata_card/index.php".to_string(),
            why: "the tagged face carries the corrected printing".to_string(),
            correction: Correction::Level {
                value: Some(value),
                site_value: Some(site_value),
            },
        }
    }

    /// The whole point: the value a human ruled reaches the row that is about to be written, so
    /// the dump, the search index and the card detail page all carry it.
    #[test]
    fn a_ruling_replaces_the_value_the_site_prints() {
        let overrides = Overrides::from_entries(vec![level_ruling("BT10-112", 7, 6)]);
        let mut card = core("BT10-112");
        let applied = overrides.apply(&mut card);
        assert_eq!(card.level, Some(7));
        assert_eq!(applied.len(), 1);
        assert_eq!(applied[0].outcome(), Outcome::Corrected);
        assert!(!applied[0].in_doubt());
        assert!(
            applied[0]
                .to_string()
                .contains("ruled 2026-08-21 from https://"),
            "a report line carries its provenance: {}",
            applied[0]
        );
    }

    /// A ruling only touches the card it names.
    #[test]
    fn a_ruling_leaves_every_other_card_alone() {
        let overrides = Overrides::from_entries(vec![level_ruling("BT10-112", 7, 6)]);
        let mut other = core("EX7-030");
        assert!(overrides.apply(&mut other).is_empty());
        assert_eq!(other, core("EX7-030"));
    }

    /// The staleness check, which is the reason the entry records what the site prints at all.
    /// When Bandai fixes its own page the entry stops being a correction, and an exception list
    /// nobody re-checks is how a fixed bug gets re-frozen into the data.
    #[test]
    fn a_ruling_the_site_has_caught_up_with_is_reported_as_stale() {
        let overrides = Overrides::from_entries(vec![level_ruling("BT10-112", 7, 6)]);
        let mut fixed = core("BT10-112");
        fixed.level = Some(7); // the site now prints the ruled value itself
        let applied = overrides.apply(&mut fixed);
        assert_eq!(applied[0].outcome(), Outcome::SiteAgreesNow);
        assert!(applied[0].in_doubt());
        assert!(
            applied[0].to_string().contains("must be deleted"),
            "{}",
            applied[0]
        );
        assert_eq!(fixed.level, Some(7), "the ruled value still stands");
    }

    /// A page that moved to a THIRD value is not the same finding as a page that got fixed: the
    /// ruling was made against a printing that is no longer there, so its premise is gone even
    /// though its conclusion may still be right. The ruled value is applied meanwhile.
    #[test]
    fn a_ruling_whose_page_moved_is_reported_and_still_applied() {
        let overrides = Overrides::from_entries(vec![level_ruling("BT10-112", 7, 6)]);
        let mut moved = core("BT10-112");
        moved.level = Some(5);
        let applied = overrides.apply(&mut moved);
        assert_eq!(applied[0].outcome(), Outcome::SiteMoved);
        assert!(applied[0].in_doubt());
        assert!(
            applied[0].to_string().contains("recheck it"),
            "{}",
            applied[0]
        );
        assert_eq!(moved.level, Some(7));
    }

    /// Every neutral field a disagreement can be reported on can also be ruled on, and each one
    /// lands in its own column. Enumerated rather than sampled: a variant wired to the wrong
    /// field would be silent, and would corrupt exactly the data this file exists to fix.
    #[test]
    fn every_correctable_field_writes_its_own_column() {
        /// Reads back the column a variant is supposed to have written.
        type Wrote = Box<dyn Fn(&CardCore) -> bool>;
        let base = core("X-1");
        let cases: Vec<(Correction, Wrote)> = vec![
            (
                Correction::Colors {
                    value: vec![Color::Black],
                    site_value: vec![Color::Yellow],
                },
                Box::new(|c: &CardCore| c.colors == vec![Color::Black]),
            ),
            (
                Correction::CardType {
                    value: CardType::Tamer,
                    site_value: CardType::Digimon,
                },
                Box::new(|c: &CardCore| c.card_type == CardType::Tamer),
            ),
            (
                Correction::Level {
                    value: Some(7),
                    site_value: Some(6),
                },
                Box::new(|c: &CardCore| c.level == Some(7)),
            ),
            (
                Correction::Dp {
                    value: Some(15000),
                    site_value: Some(12000),
                },
                Box::new(|c: &CardCore| c.dp == Some(15000)),
            ),
            (
                Correction::PlayCost {
                    value: Some(3),
                    site_value: Some(12),
                },
                Box::new(|c: &CardCore| c.play_cost == Some(3)),
            ),
            (
                Correction::Attribute {
                    value: Some("Data".to_string()),
                    site_value: Some("Virus".to_string()),
                },
                Box::new(|c: &CardCore| c.attribute.as_deref() == Some("Data")),
            ),
            (
                Correction::Form {
                    value: Some("Ultimate".to_string()),
                    site_value: Some("Mega".to_string()),
                },
                Box::new(|c: &CardCore| c.form.as_deref() == Some("Ultimate")),
            ),
            (
                Correction::DigivolveRequirements {
                    value: vec![],
                    site_value: base.digivolve_requirements.clone(),
                },
                Box::new(|c: &CardCore| c.digivolve_requirements.is_empty()),
            ),
        ];
        for (correction, holds) in cases {
            let field = correction.field_name();
            let overrides = Overrides::from_entries(vec![PrintOverride {
                card_number: "X-1".to_string(),
                ruled: "2026-08-21".to_string(),
                source: "official".to_string(),
                why: "test".to_string(),
                correction,
            }]);
            let mut card = base.clone();
            let applied = overrides.apply(&mut card);
            assert_eq!(applied[0].outcome(), Outcome::Corrected, "{field}");
            assert!(holds(&card), "{field} was not written: {card:?}");
        }
    }

    /// A field name the `CardCore` does not have fails the whole file rather than becoming an
    /// entry that quietly matches nothing — the way a typo in an exception list usually hides.
    #[test]
    fn a_field_name_that_does_not_exist_is_a_parse_error() {
        let bad = r#"{"overrides":[{"card_number":"BT10-112","field":"levl","value":7,
                       "site_value":6,"ruled":"2026-08-21","source":"x","why":"y"}]}"#;
        assert!(serde_json::from_str::<Overrides>(bad).is_err());
        // …and so does an entry with no stated source, which would be a ruling nobody can check.
        let sourceless = r#"{"overrides":[{"card_number":"BT10-112","field":"level","value":7,
                             "site_value":6,"ruled":"2026-08-21","why":"y"}]}"#;
        assert!(serde_json::from_str::<Overrides>(sourceless).is_err());
        // The shape the file is written in does parse.
        let good = r#"{"overrides":[{"card_number":"BT10-112","field":"level","value":7,
                       "site_value":6,"ruled":"2026-08-21","source":"x","why":"y"}]}"#;
        let parsed = serde_json::from_str::<Overrides>(good).expect("the documented shape parses");
        assert_eq!(parsed.entries()[0].key(), "BT10-112 level");
    }

    /// The language half of the parse gate, which the committed file cannot exercise — it is
    /// valid, and must stay so. Delete the `CODES` check in `reject_unknown_languages` and this
    /// goes red; nothing else does.
    #[test]
    fn a_ruling_scoped_to_a_language_the_crawl_does_not_have_is_a_parse_error() {
        let typo = PrintOverride {
            card_number: "BT12-057".to_string(),
            ruled: "2026-08-22".to_string(),
            source: "https://world.digimoncard.com/cards/detail/x".to_string(),
            why: "the EN page swapped the attribute and type cells".to_string(),
            correction: Correction::DigiTypes {
                parallel_ids: None,
                language: "eng".to_string(),
                value: vec!["Unknown".to_string()],
                site_value: vec!["Unidentified".to_string()],
            },
        };
        let err = reject_unknown_languages(std::slice::from_ref(&typo))
            .expect_err("\"eng\" is not a language this crawl produces");
        assert!(
            err.contains("BT12-057 digi_types(eng)") && err.contains("not a language"),
            "the error must name the entry and say why: {err}"
        );
        // The same ruling with the real code is accepted — otherwise this test would pass even if
        // the check rejected everything.
        let mut ok = typo;
        ok.correction = Correction::DigiTypes {
            parallel_ids: None,
            language: "en".to_string(),
            value: vec!["Unknown".to_string()],
            site_value: vec!["Unidentified".to_string()],
        };
        assert!(reject_unknown_languages(std::slice::from_ref(&ok)).is_ok());
    }

    /// The committed file itself. An entry whose ruled value equals the value it says the site
    /// prints corrects nothing, so it can never be committed; that check is cheap and offline,
    /// while "does the SITE still print it" can only be answered by a crawl (`sync::run` fails
    /// on the outcomes above).
    #[test]
    fn the_committed_file_parses_and_no_entry_corrects_a_value_to_itself() {
        let overrides = committed().expect("data/print_overrides.json parses");
        // Keeps the language guard in `committed` from being vacuous: it only bites on entries
        // `language()` answers for. If a refactor made
        // `language()` return `None` for a localized ruling, the guard would silently stop
        // checking anything and this is the line that notices.
        assert!(
            overrides.entries().iter().any(|e| e.language().is_some()),
            "no ruling names a language any more — `reject_unknown_languages` now checks nothing. \
             (Deliberately `any`, not a count: a second localized ruling is a data change and must \
             not turn this red for a reason the test is not about.)"
        );
        for entry in overrides.entries() {
            assert!(
                !entry.source.trim().is_empty(),
                "{} has no source",
                entry.key()
            );
            assert!(
                !entry.why.trim().is_empty(),
                "{} has no reason",
                entry.key()
            );
        }
        for entry in overrides.entries() {
            let mut probe = core(&entry.card_number);
            for applied in overrides.apply(&mut probe) {
                assert!(
                    applied.corrects_something(),
                    "{} rules the site's own value: it corrects nothing",
                    applied.entry.key()
                );
            }
        }
    }
}
