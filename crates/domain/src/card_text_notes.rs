//! Official revision notes attached to reviewed printed text, without changing that text.

use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RevisionKind {
    RuleConversion,
    DrawMemoryOrder,
    Ex4_073Repeat,
    #[serde(rename = "lm_020_immunity")]
    Lm020Immunity,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevisionNote {
    pub kind: RevisionKind,
    pub source_url: String,
}

/// Whole printed main field or a specific registered effect; never infer scope from wording.
pub enum TextScope<'a> {
    MainField,
    Effect(&'a str),
}

#[derive(Debug, PartialEq, Eq)]
pub struct UnreviewedText;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    kind: RevisionKind,
    effect_ids: Vec<String>,
    current_languages: Vec<String>,
    snapshots: BTreeMap<String, Snapshot>,
    #[serde(default)]
    alternate_prints: BTreeMap<String, Vec<ReviewedPrint>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    printed: String,
    effects: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewedPrint {
    printed: String,
    current: bool,
}

fn catalog() -> &'static BTreeMap<String, Record> {
    static CATALOG: OnceLock<BTreeMap<String, Record>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!("../data/card-text-notes.json"))
            .expect("reviewed card revision catalog")
    })
}

/// Unknown changed text fails closed so a later crawl cannot inherit an obsolete explanation.
pub fn note_for(
    number: &str,
    language: &str,
    scope: TextScope<'_>,
    text: Option<&str>,
) -> Result<Option<RevisionNote>, UnreviewedText> {
    let Some(record) = catalog().get(number) else {
        return Ok(None);
    };
    if let TextScope::Effect(id) = scope
        && !record.effect_ids.iter().any(|known| known == id)
    {
        return Ok(None);
    }
    let snapshot = record.snapshots.get(language).ok_or(UnreviewedText)?;
    let current =
        if matches!(scope, TextScope::MainField) && text != Some(snapshot.printed.as_str()) {
            record
                .alternate_prints
                .get(language)
                .and_then(|prints| {
                    prints
                        .iter()
                        .find(|print| Some(print.printed.as_str()) == text)
                })
                .ok_or(UnreviewedText)?
                .current
        } else {
            let expected = match scope {
                TextScope::MainField => Some(snapshot.printed.as_str()),
                TextScope::Effect(id) => snapshot.effects.get(id).map(String::as_str),
            };
            if expected.is_none() || expected != text {
                return Err(UnreviewedText);
            }
            record.current_languages.iter().any(|lang| lang == language)
        };
    Ok((!current).then(|| RevisionNote {
        kind: record.kind,
        source_url: "https://digimoncard.com/rule/revised/".into(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_or_missing_text_does_not_receive_a_stale_note() {
        for text in [None, Some("a newer official printing")] {
            assert_eq!(
                note_for("BT9-092", "en", TextScope::MainField, text),
                Err(UnreviewedText)
            );
        }
        assert_eq!(
            note_for("BT1-001", "en", TextScope::MainField, None),
            Ok(None)
        );
    }

    #[test]
    fn only_the_revised_effect_receives_the_note() {
        let snapshot = &catalog()["BT9-092"].snapshots["en"];
        assert_eq!(
            note_for(
                "BT9-092",
                "en",
                TextScope::Effect("main-r0"),
                Some("reveal cards")
            ),
            Ok(None)
        );
        let text = &snapshot.effects["main-r1"];
        assert_eq!(
            note_for("BT9-092", "en", TextScope::Effect("main-r1"), Some(text))
                .unwrap()
                .unwrap()
                .kind,
            RevisionKind::DrawMemoryOrder
        );
        assert_eq!(
            note_for(
                "BT9-092",
                "en",
                TextScope::Effect("main-r1"),
                Some("changed")
            ),
            Err(UnreviewedText)
        );
    }

    #[test]
    fn already_revised_languages_do_not_show_an_old_text_note() {
        for lang in ["en", "ja", "zh-Hant", "zh-Hans"] {
            let text = &catalog()["EX4-072"].snapshots[lang].printed;
            assert_eq!(
                note_for("EX4-072", lang, TextScope::MainField, Some(text))
                    .unwrap()
                    .is_some(),
                lang == "zh-Hans"
            );
        }
    }

    #[test]
    fn alternate_prints_follow_their_actual_wording() {
        for (number, language, text, needs_note) in [
            (
                "BT6-084",
                "ja",
                "【登場時】メモリー+1。【お互いのターン】名称に「ハックモン」を含むか特徴に「ロイヤルナイツ」を持つ自分のデジモン全てをDP+2000。※カード名に「シスタモン シエル」を持つカードとしても扱う※属性に「データ種」を持つカードとしても扱う",
                true,
            ),
            (
                "RB1-006",
                "en",
                "[Your Turn] While you have a red Tamer, this Digimon can also attack your opponent's unsuspended Digimon.※Card Number: Also treated as [P-058]. A deck may not have more than 4 total copies of this and [P-058].",
                true,
            ),
            (
                "BT9-092",
                "ja",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「X抗体」を持つデジモンカードとオプションカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。【自分のターン】自分のデジモンが特徴に「X抗体」を持つ同じLv.のデジモンに進化したとき、このテイマーをレストさせることで、メモリー+1し、≪1ドロー≫。",
                true,
            ),
            (
                "RB1-006",
                "ja",
                "【自分のターン】赤の自分のテイマーがいる間、このデジモンはアクティブ状態の相手のデジモンにもアタックできる。〈ルール〉カードナンバー:「P-058」としても扱い、デッキに「P-058」とあわせて4枚まで入れられる。",
                false,
            ),
            (
                "BT9-092",
                "ja",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「X抗体」を持つデジモンカード1枚と特徴に「X抗体」を持つオプションカード1枚を手札に加える。残りはデッキの下に戻す。【自分のターン】自分のデジモンが特徴に「X抗体」を持つ同じLv.のデジモンに進化したとき、このテイマーをレストさせることで、≪1ドロー≫し、メモリー+1。",
                false,
            ),
        ] {
            assert_eq!(
                note_for(number, language, TextScope::MainField, Some(text))
                    .expect("reviewed alternate print")
                    .is_some(),
                needs_note,
                "{number}/{language}"
            );
        }
    }

    #[test]
    fn reviewed_catalog_matches_the_offline_corpus() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../storage/cards.jsonl");
        let corpus = std::fs::read_to_string(path).expect("official card corpus");
        let cards: BTreeMap<String, serde_json::Value> = corpus
            .lines()
            .map(|line| {
                let card: serde_json::Value = serde_json::from_str(line).unwrap();
                (card["card_number"].as_str().unwrap().to_owned(), card)
            })
            .collect();
        for (number, record) in catalog() {
            let locs = cards[number]["localizations"].as_object().unwrap();
            assert_eq!(
                record.snapshots.len(),
                locs.len(),
                "{number}: review new languages"
            );
            for (lang, snapshot) in &record.snapshots {
                assert_eq!(
                    Some(snapshot.printed.as_str()),
                    locs[lang]["effect"].as_str(),
                    "{number}/{lang}: review revised source before refreshing snapshots"
                );
                assert_eq!(snapshot.effects.len(), record.effect_ids.len());
                for id in &record.effect_ids {
                    assert!(!snapshot.effects[id].is_empty());
                }
                assert_eq!(
                    note_for(number, lang, TextScope::MainField, Some(&snapshot.printed))
                        .unwrap()
                        .is_some(),
                    !record.current_languages.contains(lang)
                );
            }
            for (lang, prints) in &record.alternate_prints {
                let mut texts =
                    std::collections::BTreeSet::from([record.snapshots[lang].printed.as_str()]);
                for print in prints {
                    assert!(!print.printed.is_empty());
                    assert!(
                        texts.insert(&print.printed),
                        "{number}/{lang}: duplicate print"
                    );
                    assert_eq!(
                        note_for(number, lang, TextScope::MainField, Some(&print.printed))
                            .unwrap()
                            .is_some(),
                        !print.current
                    );
                }
            }
            for lang in &record.current_languages {
                assert!(record.snapshots.contains_key(lang));
            }
        }
    }
}
