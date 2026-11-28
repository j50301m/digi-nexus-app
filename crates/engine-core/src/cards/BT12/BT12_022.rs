//! BT12-022 ExVeemon（エクスブイモン） — Blue Digimon, Lv.4, DP 4000, play cost 4, Champion, [Mythical Dragon], Free.
//! Digivolve: Blue/Green Lv.3: Cost 2.
//! Effect: [Your Turn] When this Digimon would DNA digivolve into a green Digimon card, gain 1 memory.
//! Inherited: [Your Turn] While this Digimon has [Imperialdramon] in its name or the [Free] trait, it
//!            gains ＜Jamming＞.
//! Security: (none)

use crate::card_query::catalog::bt12_022 as query;
use crate::cards::prelude::*;

fn would_dna_into_green_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::WouldDigivolve {
        iid,
        ref into,
        dna: true,
        ..
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid)
        || !ctx
            .registry
            .get(into)
            .is_some_and(|d| d.printed_colors().contains(&Color::Green))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Inherited ＜Jamming＞ grant: the carrier (self) gains ＜Jamming＞ while its top name contains
/// [Imperialdramon] OR it carries the [Free] trait. Reads only static card facts (name/trait).
fn inherited_jamming_condition(pctx: &PersistentCtx) -> bool {
    let Some(def) = pctx.this_card() else {
        return false;
    };
    // §2-3-2: [Free] is the attribute cell, which is a trait like the type cell — `base_traits` answers it.
    def.matches_name(&query::PRINTED_1)
        || crate::card_query::catalog::bt12_022::TRAIT_EXACT_1.matches(&def)
}

pub static CARD: CardDef = CardDef {
    number: "BT12-022",
    name: "エクスブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this Digimon would DNA digivolve into a green Digimon card, gain 1 memory.",
            "【自分のターン】このデジモンが緑のデジモンカードにジョグレス進化するとき、メモリー+1。",
            "【我方回合】此數碼寶貝合體進化成綠色數碼寶貝卡時，記憶體+1。",
            "【我方的回合】当此数码宝贝将要合步进化成绿色数码宝贝卡牌时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_dna_into_green_gain_memory(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_jamming_condition,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green DNA result the source DNA-digivolves into.
    static GREEN_DNA: CardDef = CardDef {
        number: "T-GDNA",
        name: "GreenDnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // A blue (non-green) DNA result.
    static BLUE_DNA: CardDef = CardDef {
        number: "T-BDNA",
        name: "BlueDnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.6 host so ExVeemon's inherited ＜Jamming＞ persistent is live.
    static HOST_IMP: CardDef = CardDef {
        number: "T-HIMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static HOST_PLAIN: CardDef = CardDef {
        number: "T-HPL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: ExVeemon DNA-digivolves into a GREEN card → +1 memory.
    #[test]
    fn dna_into_green_gains_memory() {
        let reg = Registry::new(vec![&CARD, &GREEN_DNA, &GREEN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT12-022"])); // blue Lv.4 source (ExVeemon)
        g.players[0].battle.push(inst(2, &["T-G4"])); // green Lv.4 source
        g.players[0].hand = vec!["T-GDNA".into()];
        g.players[0].deck = vec!["T-G4".into()]; // §8-2-3 draw
        let before = e_mem(&g);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            1,
            "+1 memory for green DNA result"
        );
    }

    // [Your Turn]: ExVeemon DNA-digivolves into a BLUE card → no memory gain.
    #[test]
    fn dna_into_blue_no_memory() {
        let reg = Registry::new(vec![&CARD, &BLUE_DNA, &GREEN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT12-022"]));
        g.players[0].battle.push(inst(2, &["T-G4"]));
        g.players[0].hand = vec!["T-BDNA".into()];
        g.players[0].deck = vec!["T-G4".into()];
        let before = e_mem(&g);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            0,
            "blue DNA result → no memory"
        );
    }

    fn e_mem(g: &Game) -> i32 {
        crate::memory_from(g, 0)
    }

    // Inherited ＜Jamming＞: a host whose name contains [Imperialdramon] with ExVeemon under it grants
    // the host ＜Jamming＞; a plain host does NOT.
    #[test]
    fn inherited_grants_jamming_to_imperialdramon_host() {
        let reg = Registry::new(vec![&CARD, &HOST_IMP, &HOST_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-022", "T-HIMP"])); // Imperialdramon host
        g.players[0].battle.push(inst(2, &["BT12-022", "T-HPL"])); // plain host
        let e = Engine::new(g, &reg);
        crate::persistent_test_support::assert_keyword_outcome(
            e.committed(),
            &reg,
            1,
            Property::Jamming,
            true,
        );
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Jamming),
            "Imperialdramon-named host gains ＜Jamming＞"
        );
        assert!(
            !crate::has_keyword(e.committed(), &reg, 2, Property::Jamming),
            "plain host does NOT gain ＜Jamming＞"
        );
    }

    // The [Free] branch: a host carrying the §2-6 Free ATTRIBUTE (no "Free" digi-type, no
    // Imperialdramon name) also gains ＜Jamming＞ — a trait-only predicate whiffs on it.
    #[test]
    fn inherited_grants_jamming_to_free_attribute_host() {
        static HOST_FREE: CardDef = CardDef {
            number: "T-HFR",
            name: "Freehostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            attribute: Attribute::Free,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST_FREE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-022", "T-HFR"]));
        let e = Engine::new(g, &reg);
        crate::persistent_test_support::assert_keyword_outcome(
            e.committed(),
            &reg,
            1,
            Property::Jamming,
            true,
        );
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Jamming),
            "Free-ATTRIBUTE host gains ＜Jamming＞"
        );
    }
    // Two actual source Tops act before payment; the ordinary field/incoming pools act once.
    #[test]
    fn dna_would_effects_follow_chosen_order_and_each_pool_runs_once() {
        static PICK: PromptRef =
            PromptRef::new("Continue DNA?", "続ける？", "繼續合體？", "继续合步？");
        static OBSERVER: CardDef = CardDef {
            number: "T-DNA-OBSERVER",
            name: "Observer",
            card_type: CardType::Tamer,
            colors: &[Color::White],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.pick_yesno_prompt(&PICK)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static BLUE4: CardDef = CardDef {
            number: "T-DNA-BLUE4",
            name: "Blue source",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-DNA-BOTH",
            name: "DNA result",
            card_type: CardType::Digimon,
            colors: &[Color::Blue, Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            dna: GREEN_DNA.dna,
            effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt12_050::CARD,
            &OBSERVER,
            &BLUE4,
            &INTO,
            &GREEN4,
        ]);
        for buried in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.next_iid = 100;
            g.players[0].battle.push(inst(
                1,
                if buried {
                    &["BT12-022", "T-DNA-BLUE4"]
                } else {
                    &["BT12-022"]
                },
            ));
            g.players[0].battle.push(inst(2, &["BT12-050"]));
            g.players[0].battle.push(inst(3, &[OBSERVER.number]));
            g.players[0].hand = vec![INTO.number.into()];
            g.players[0].deck = vec![GREEN4.number.into(); 3];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::DnaDigivolve {
                    player: 0,
                    hand_idx: 0,
                    sources: [1, 2]
                }),
                StepResult::AwaitDecision
            );
            while matches!(
                e.decision().map(|d| &d.kind),
                Some(DecisionKind::ChooseReaction { .. })
            ) {
                assert_eq!(
                    e.answer_choice(Answer::Number(0)),
                    StepResult::AwaitDecision
                );
            }
            let gained = if buried { 1 } else { 2 };
            assert_eq!(
                e.game().memory,
                gained,
                "source Top gains happen before the ordinary responder"
            );
            assert!(e.game().players[0].battle.iter().any(|i| i.iid == 1));
            assert!(e.game().players[0].battle.iter().any(|i| i.iid == 2));
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(PICK.text())
            );
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![999])),
                StepResult::AwaitDecision
            );
            let snapshot =
                serde_json::from_str(&serde_json::to_string(&e.snapshot()).unwrap()).unwrap();
            let mut e = Engine::restore(snapshot, &reg);
            assert_eq!(
                e.game().memory,
                gained,
                "restore must not repeat source processing"
            );
            assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
            assert_eq!(
                e.committed().memory,
                gained + 2,
                "each other-field and incoming program runs once"
            );
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .filter(|i| i.iid == 100)
                    .count(),
                1
            );
            assert_eq!(
                e.committed().players[0].hand,
                vec![GREEN4.number.to_string()]
            );
        }
    }
}
