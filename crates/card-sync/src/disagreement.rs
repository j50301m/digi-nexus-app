//! Self-consistency check across the faces of one card number.
//!
//! Every face of a number is the same card — same number, same text, same stats — so a
//! disagreement between two of them is a data-entry error on the official site, and which face
//! carries it (a typo on the newer print, or an errata the older page never got) is a question
//! only a human with the physical card can answer. This module therefore never picks a winner.
//! It lists, and the crawl prints the list.
//!
//! Writing only the unmarked face (`repo::card::upsert_core`) is the DEFAULT that keeps a typo
//! from winning silently; it is not a claim about which face is true. See `ADR-0006 in docs/architecture.md`.

use domain::{CardCore, Color, DigivolveRequirement, ParsedCard, PrintIdentity};
use std::collections::BTreeMap;
use std::fmt;

/// One language-neutral field on which two faces of the same card number disagree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disagreement {
    pub card_number: String,
    /// Which `CardCore` field differs (`colors`, `level`, `digivolve_requirements`, …).
    pub field: &'static str,
    /// The face the pipeline writes from — the unmarked one where the crawl saw one.
    pub baseline: PrintIdentity,
    pub baseline_value: String,
    /// The site's own `Errata Card` link on that face's page. Carried per face because it says
    /// WHICH printing holds the correction, which the errata index alone cannot.
    pub baseline_errata: bool,
    pub other: PrintIdentity,
    pub other_value: String,
    pub other_errata: bool,
}

impl fmt::Display for Disagreement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {}: {} = {:?}, {} = {:?}",
            self.card_number,
            self.field,
            self.baseline.label(),
            self.baseline_value,
            self.other.label(),
            self.other_value,
        )
    }
}

/// Compare every face of each card number and report each field they disagree on.
///
/// The baseline is the first unmarked face the crawl saw, because that is the face whose values
/// actually reach the database. A number with no unmarked face at all is still compared — its
/// tagged faces can disagree with each other — with the first face as the baseline, and the
/// report says which face that was.
///
/// Output is sorted by card number (faces in encounter order within a number) so two runs over
/// the same pages produce the same list.
pub fn disagreements(cards: &[ParsedCard]) -> Vec<Disagreement> {
    let mut by_number: BTreeMap<&str, Vec<&ParsedCard>> = BTreeMap::new();
    for card in cards {
        by_number
            .entry(card.core.card_number.as_str())
            .or_default()
            .push(card);
    }

    let mut out = Vec::new();
    for (number, faces) in by_number {
        let baseline_at = faces
            .iter()
            .position(|f| f.print.defines_the_card())
            .unwrap_or(0);
        let Some(baseline) = faces.get(baseline_at) else {
            continue;
        };
        let base_fields = core_fields(&baseline.core);
        for (i, face) in faces.iter().enumerate() {
            if i == baseline_at {
                continue;
            }
            for ((field, base_value), (_, other_value)) in
                base_fields.iter().zip(core_fields(&face.core))
            {
                if *base_value == other_value {
                    continue;
                }
                out.push(Disagreement {
                    card_number: number.to_string(),
                    field,
                    baseline: baseline.print,
                    baseline_value: base_value.clone(),
                    baseline_errata: baseline.errata_marked,
                    other: face.print,
                    other_value,
                    other_errata: face.errata_marked,
                });
            }
        }
    }
    out
}

/// Every language-neutral field rendered as `(name, value)`, in a fixed order so the two sides
/// of a comparison line up positionally. `card_number` is excluded — it is the grouping key.
fn core_fields(core: &CardCore) -> Vec<(&'static str, String)> {
    vec![
        ("colors", render_colors(&core.colors)),
        ("card_type", core.card_type.as_str().to_string()),
        ("level", render_num(core.level)),
        ("dp", render_num(core.dp)),
        ("play_cost", render_num(core.play_cost)),
        ("attribute", render_text(core.attribute.as_deref())),
        ("form", render_text(core.form.as_deref())),
        (
            "digivolve_requirements",
            render_digivolve(&core.digivolve_requirements),
        ),
    ]
}

const ABSENT: &str = "-";

fn render_colors(colors: &[Color]) -> String {
    if colors.is_empty() {
        return ABSENT.to_string();
    }
    colors
        .iter()
        .map(|c| c.as_str())
        .collect::<Vec<_>>()
        .join("/")
}

fn render_num(v: Option<i32>) -> String {
    v.map_or_else(|| ABSENT.to_string(), |n| n.to_string())
}

fn render_text(v: Option<&str>) -> String {
    v.unwrap_or(ABSENT).to_string()
}

fn render_digivolve(reqs: &[DigivolveRequirement]) -> String {
    if reqs.is_empty() {
        return ABSENT.to_string();
    }
    reqs.iter()
        .map(|r| {
            format!(
                "{} Lv.{} cost {}",
                render_colors(&r.colors),
                render_num(r.level),
                render_num(r.cost)
            )
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{CardLocalization, CardType};

    fn face(number: &str, print: PrintIdentity, core: CardCore) -> ParsedCard {
        ParsedCard {
            core,
            print,
            errata_marked: false,
            localization: CardLocalization {
                language: "en".to_string(),
                parallel_id: print.parallel_index(),
                rarity: None,
                name: number.to_string(),
                effect: None,
                inherited_effect: None,
                security_effect: None,
                digi_types: vec![],
                image_path: None,
                source_url: None,
            },
            image_src: None,
        }
    }

    fn core(number: &str) -> CardCore {
        CardCore {
            card_number: number.to_string(),
            colors: vec![Color::Black, Color::Yellow],
            card_type: CardType::Digimon,
            level: Some(6),
            dp: Some(11000),
            play_cost: Some(12),
            attribute: Some("Virus".to_string()),
            form: Some("Mega".to_string()),
            digivolve_requirements: vec![DigivolveRequirement {
                colors: vec![Color::Black, Color::Yellow],
                level: Some(5),
                cost: Some(4),
            }],
        }
    }

    /// The EX4-050 shape: the tagged face prints BlackGreen where the unmarked face prints
    /// BlackYellow. Both the colour list and the digivolve line must be reported, naming which
    /// face said what.
    #[test]
    fn a_tagged_face_that_contradicts_the_unmarked_one_is_reported() {
        let unmarked = face("EX4-050", PrintIdentity::Unmarked, core("EX4-050"));
        let mut wrong = core("EX4-050");
        wrong.colors = vec![Color::Black, Color::Green];
        wrong.digivolve_requirements = vec![DigivolveRequirement {
            colors: vec![Color::Black, Color::Green],
            level: Some(5),
            cost: Some(4),
        }];
        let tagged = face("EX4-050", PrintIdentity::Tagged(2), wrong);

        let found = disagreements(&[unmarked, tagged]);
        let fields: Vec<&str> = found.iter().map(|d| d.field).collect();
        assert_eq!(
            fields,
            vec!["colors", "digivolve_requirements"],
            "{found:?}"
        );
        let colors = &found[0];
        assert_eq!(colors.baseline, PrintIdentity::Unmarked);
        assert_eq!(colors.baseline_value, "black/yellow");
        assert_eq!(colors.other, PrintIdentity::Tagged(2));
        assert_eq!(colors.other_value, "black/green");
    }

    /// The false-positive guard: faces that agree produce nothing. Without this, a detector
    /// that returned every pair would "find" all 4289 cards and mean nothing.
    #[test]
    fn faces_that_agree_are_not_reported() {
        let a = face("BT18-007", PrintIdentity::Unmarked, core("BT18-007"));
        let b = face("BT18-007", PrintIdentity::Tagged(1), core("BT18-007"));
        let c = face("BT18-007", PrintIdentity::Tagged(2), core("BT18-007"));
        assert_eq!(disagreements(&[a, b, c]), vec![]);
    }

    /// The ST20-11_P1 shape: the tagged face's digivolve cell has no cost number at all. The
    /// report must show that as unreadable, not as the legal free digivolution "cost 0" — the
    /// disguise that made four earlier specs misdiagnose this whole class.
    #[test]
    fn a_missing_cost_on_the_tagged_face_is_a_disagreement() {
        let unmarked = face("ST20-11", PrintIdentity::Unmarked, core("ST20-11"));
        let mut blank = core("ST20-11");
        blank.digivolve_requirements = vec![DigivolveRequirement {
            colors: vec![Color::Black, Color::Yellow],
            level: Some(5),
            cost: None,
        }];
        let found = disagreements(&[unmarked, face("ST20-11", PrintIdentity::Tagged(1), blank)]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].field, "digivolve_requirements");
        assert!(found[0].baseline_value.ends_with("cost 4"));
        assert!(
            found[0].other_value.ends_with("cost -"),
            "an unreadable cost must not render as a number: {:?}",
            found[0].other_value
        );
    }

    /// A cost the site really prints as 0 and an unreadable one are different facts, and the
    /// report has to keep them apart — otherwise the fix above buys nothing downstream.
    #[test]
    fn a_printed_zero_cost_and_an_unreadable_one_are_not_the_same_value() {
        let mut zero = core("BT11-068");
        zero.digivolve_requirements = vec![DigivolveRequirement {
            colors: vec![Color::Black, Color::Green],
            level: Some(4),
            cost: Some(0),
        }];
        let mut unreadable = core("BT11-068");
        unreadable.digivolve_requirements = vec![DigivolveRequirement {
            colors: vec![Color::Black, Color::Green],
            level: Some(4),
            cost: None,
        }];
        let found = disagreements(&[
            face("BT11-068", PrintIdentity::Unmarked, zero),
            face("BT11-068", PrintIdentity::Tagged(1), unreadable),
        ]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].baseline_value.ends_with("cost 0"));
        assert!(found[0].other_value.ends_with("cost -"));
    }

    /// Different numbers are different cards — never compared with each other.
    #[test]
    fn faces_of_different_numbers_are_not_compared() {
        let a = face("BT1-001", PrintIdentity::Unmarked, core("BT1-001"));
        let mut other = core("BT1-002");
        other.level = Some(3);
        let b = face("BT1-002", PrintIdentity::Unmarked, other);
        assert_eq!(disagreements(&[a, b]), vec![]);
    }

    /// With no unmarked face the comparison still runs, and the report names the face it used
    /// as the baseline instead of implying an unmarked one existed.
    #[test]
    fn tagged_faces_are_compared_when_no_unmarked_face_was_seen() {
        let a = face("P-001", PrintIdentity::Tagged(1), core("P-001"));
        let mut b_core = core("P-001");
        b_core.level = Some(7);
        let b = face("P-001", PrintIdentity::Tagged(2), b_core);
        let found = disagreements(&[a, b]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].field, "level");
        assert_eq!(found[0].baseline, PrintIdentity::Tagged(1));
        assert_eq!(found[0].baseline_value, "6");
        assert_eq!(found[0].other_value, "7");
    }
}
