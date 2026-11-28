use crate::PromptText;
use serde::{Deserialize, Serialize};

/// A printed effect's identity, independent of its runtime registration order.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EffectRef {
    pub card: String,
    pub id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectSection {
    Main,
    Inherited,
    Security,
    Link,
    Granted,
}

/// Typed upper effects that are read rather than registered at a trigger timing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassiveEffectRef {
    Property(usize),
    Persistent(usize),
    BattleMod(usize),
    SecurityMod(usize),
    DigivolveGrant(usize),
    DigivolveCostMod(usize),
    Rule(usize),
    BoardGrant(usize),
    Acquisition(usize),
    DigivolveInto(usize),
    XrosAlias(usize),
    DnaTreatAs(usize),
    LowLevelStackNames(usize),
    SecurityAttackerRestriction(usize),
}

/// Several timing registrations may implement the same printed effect.
pub struct EffectText {
    pub passive: &'static [PassiveEffectRef],
    pub id: &'static str,
    pub registrations: &'static [usize],
    pub section: EffectSection,
    /// Printed timing, zone and frequency headers, imported with the exact text.
    pub heading: Option<PromptText>,
    pub text: PromptText,
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    fn printed_timings(when: crate::When) -> &'static [&'static str] {
        use crate::When;
        match when {
            When::OnPlay => &["登場時"],
            When::OnPlayOrDigivolving => &["登場時", "進化時"],
            When::WhenDigivolving => &["進化時"],
            When::WhenAttacking => &["アタック時"],
            When::OnDeletion => &["消滅時"],
            When::WhenMoving => &["移動時"],
            When::Main => &["メイン"],
            When::Counter => &["カウンター"],
            When::WhenDigivolvingOrAttacking => &["進化時", "アタック時"],
            When::WhenPlayedOrAttacking => &["登場時", "アタック時"],
            When::WhenPlayedDigivolvingOrAttacking => &["登場時", "進化時", "アタック時"],
            When::WhenDigivolvingOrEndOfAttack => &["進化時", "アタック終了時"],
            _ => &[],
        }
    }

    #[test]
    fn effect_turn_declarations_match_the_reviewed_printed_heading() {
        let mut mismatches = Vec::new();
        for card in crate::cards::all_cards() {
            for text in card.effect_texts {
                let heading = text.heading.as_ref().map_or("", |h| h.ja.as_ref());
                let expected = if ["【お互いのターン】", "〖お互いのターン〗"]
                    .iter()
                    .any(|tag| heading.contains(tag))
                {
                    crate::TurnScope::Always
                } else if ["【自分のターン】", "〖自分のターン〗"]
                    .iter()
                    .any(|tag| heading.contains(tag))
                {
                    crate::TurnScope::YourTurn
                } else if ["【相手のターン】", "〖相手のターン〗"]
                    .iter()
                    .any(|tag| heading.contains(tag))
                {
                    crate::TurnScope::OpponentTurn
                } else {
                    crate::TurnScope::Unmarked
                };
                for &index in text.registrations {
                    if let Some(effect) = card
                        .effects
                        .iter()
                        .chain(card.dual.iter().flat_map(|dual| dual.option_effect))
                        .nth(index)
                        && effect.turn != expected
                    {
                        mismatches.push(format!(
                            "{}/{} registration {index}: {:?} != {:?}",
                            card.number, text.id, effect.turn, expected
                        ));
                    }
                }
            }
        }
        assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    }

    #[test]
    fn unheaded_effects_do_not_borrow_the_next_printed_effect() {
        let cards = crate::cards::all_cards();
        for (number, other) in [
            ("BT10-052", 1),
            ("BT11-059", 1),
            ("BT14-100", 1),
            ("EX10-037", 1),
            ("EX6-039", 1),
        ] {
            let card = cards.iter().find(|card| card.number == number).unwrap();
            let reference = card.effect_ref(0).expect("unheaded effect has an identity");
            assert_ne!(Some(reference.clone()), card.effect_ref(other), "{number}");
            let text = card
                .effect_texts
                .iter()
                .find(|text| text.id == reference.id)
                .unwrap();
            assert!(text.heading.is_none(), "{number}: no printed timing header");
        }
    }

    #[test]
    fn printed_effect_bindings_reference_unique_existing_registrations() {
        let mut count = 0;
        for card in crate::cards::all_cards() {
            let mut ids = HashSet::new();
            let mut registrations = HashSet::new();
            let registration_count = card.effects.len()
                + card
                    .dual
                    .as_ref()
                    .map_or(0, |dual| dual.option_effect.len());
            for effect in card.effect_texts {
                count += 1;
                assert!(
                    !effect.id.is_empty() && ids.insert(effect.id),
                    "{}: duplicate effect ID",
                    card.number
                );
                assert!(
                    !effect.registrations.is_empty() || !effect.passive.is_empty(),
                    "{}/{}: no registration",
                    card.number,
                    effect.id
                );
                let programs: Vec<_> = effect
                    .registrations
                    .iter()
                    .filter_map(|index| {
                        card.effects
                            .iter()
                            .chain(
                                card.dual
                                    .as_ref()
                                    .into_iter()
                                    .flat_map(|dual| dual.option_effect),
                            )
                            .nth(*index)
                    })
                    .collect();
                if let Some(first) = programs.first()
                    && programs.iter().any(|program| program.uses_per_turn != 0)
                {
                    assert!(
                        programs
                            .iter()
                            .skip(1)
                            .all(|other| first.shares_box_with(other)),
                        "{}/{}: limited timing aliases must belong to the same effect box",
                        card.number,
                        effect.id
                    );
                }
                for program in &programs {
                    if program.active_at == crate::ActiveAt::Link {
                        assert_eq!(
                            effect.section,
                            super::EffectSection::Link,
                            "{}/{}: link registration must quote the link effect",
                            card.number,
                            effect.id
                        );
                    }
                }
                if matches!(
                    effect.section,
                    super::EffectSection::Main | super::EffectSection::Inherited
                ) {
                    for program in &programs {
                        // Runtime observers and keyword bodies need not print an event header.
                        let has_event_header = effect.heading.as_ref().is_some_and(|heading| {
                            [
                                "登場時",
                                "進化時",
                                "アタック時",
                                "消滅時",
                                "移動時",
                                "メイン",
                                "カウンター",
                            ]
                            .iter()
                            .any(|timing| {
                                heading.ja.contains(&format!("【{timing}】"))
                                    || heading.ja.contains(&format!("〖{timing}〗"))
                            })
                        });
                        if !has_event_header {
                            continue;
                        }
                        for required in printed_timings(program.when) {
                            assert!(
                                effect.heading.as_ref().is_some_and(|heading| heading
                                    .ja
                                    .contains(&format!("【{required}】"))
                                    || heading.ja.contains(&format!("〖{required}〗"))),
                                "{}/{}: {:?} needs its own printed timing header",
                                card.number,
                                effect.id,
                                program.when
                            );
                        }
                    }
                }
                assert!(
                    !(programs
                        .iter()
                        .any(|program| program.when == crate::When::WhenPlayedOrYouDigivolve)
                        && programs.iter().any(|program| matches!(
                            program.when,
                            crate::When::OnPlay | crate::When::WhenDigivolving
                        ))),
                    "{}/{}: a field observer is not this card's own play/digivolve effect",
                    card.number,
                    effect.id
                );
                for registration in effect.registrations {
                    assert!(
                        *registration < registration_count,
                        "{}/{}: invalid registration {registration}",
                        card.number,
                        effect.id
                    );
                    assert!(
                        registrations.insert(registration),
                        "{}: registration {registration} has multiple printed identities",
                        card.number
                    );
                    if effect.section == super::EffectSection::Security {
                        let program = card
                            .effects
                            .iter()
                            .chain(
                                card.dual
                                    .as_ref()
                                    .into_iter()
                                    .flat_map(|dual| dual.option_effect),
                            )
                            .nth(*registration)
                            .unwrap();
                        assert!(
                            matches!(
                                program.when,
                                crate::When::Security | crate::When::SecurityEndOfBattle
                            ) || (program.active_at == crate::ActiveAt::Granted
                                && programs.iter().any(|origin| {
                                    matches!(
                                        origin.when,
                                        crate::When::Security | crate::When::SecurityEndOfBattle
                                    )
                                })),
                            "{}/{}: an effect active in security is not necessarily a printed Security effect",
                            card.number,
                            effect.id
                        );
                    }
                }
                for text in [&effect.text] {
                    for language in [&text.en, &text.ja, &text.zh_hant, &text.zh_hans] {
                        assert!(
                            !language.trim().is_empty(),
                            "{}/{}: missing translation",
                            card.number,
                            effect.id
                        );
                    }
                }
            }
            assert_eq!(
                registrations.len(),
                registration_count,
                "{}: every effect registration needs reviewed text",
                card.number
            );
        }
        assert!(count >= 1017, "effect bindings unexpectedly disappeared");
    }
}
