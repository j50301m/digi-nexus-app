//! Effect DNA choices must satisfy the same qualification as their eventual operation.
use crate::state_selection_test_support::{answer, input, instance};
use crate::*;

fn board(owner: Pid, legal_partner: bool, locked: Option<usize>) -> Game {
    let mut game = Game::new();
    game.turn = owner;
    game.phase = Phase::Main;
    game.turn_count = 4;
    game.next_iid = 100;
    for player in [0, 1] {
        game.players[player].deck = vec!["ST1-03".into(); 12];
        game.players[player].security = vec!["ST1-03".into(); 5];
    }
    game.players[owner].battle = vec![
        instance(1, &["ST10-04", "ST10-05"], true),
        instance(2, &["ST10-10"], false),
    ];
    if legal_partner {
        game.players[owner]
            .battle
            .push(instance(3, &["ST10-11"], true));
    }
    if let Some(index) = locked {
        game.players[owner].battle[index].buffs.push(Buff::rule(
            BuffKind::Restrict(Restriction::Digivolve),
            crate::DurationData::ThisTurn,
        ));
    }
    game.players[owner].hand = vec!["ST9-05".into(), "ST10-06".into()];
    game
}

fn is_dna_window(engine: &Engine<'_>) -> bool {
    engine.decision().is_some_and(|decision| {
        decision
            .prompt
            .effect_ref
            .as_ref()
            .is_some_and(|effect| effect.card == "ST10-04")
            && matches!(
                decision.kind.selection_kind(),
                DecisionKind::ChooseGrouped { .. }
            )
    })
}

#[test]
fn original_st10_level_four_pair_is_never_offered() {
    let registry = card_registry();
    for owner in [0, 1] {
        let mut engine = Engine::new(board(owner, false, None), &registry);
        input(&mut engine, &registry, Ok(Action::Pass));
        assert!(
            !is_dna_window(&engine),
            "an invalid Lv.4 pair must not open the DNA window"
        );
        assert_eq!(engine.game().players[owner].hand.len(), 2);
        assert_eq!(engine.game().players[owner].battle.len(), 2);
    }
}

#[test]
fn original_st10_prunes_dead_targets_and_partners_and_can_cancel() {
    let registry = card_registry();
    for owner in [0, 1] {
        let mut engine = Engine::new(board(owner, true, None), &registry);
        input(&mut engine, &registry, Ok(Action::Pass));
        assert!(is_dna_window(&engine));
        let DecisionKind::ChooseGrouped {
            options, combos, ..
        } = engine.decision().unwrap().kind.selection_kind()
        else {
            panic!("DNA set")
        };
        assert_eq!(options, &["ST10-06", "ST10-05", "ST10-11"]);
        assert_eq!(combos, &[vec![0, 1, 2]]);
        answer(&mut engine, &registry, Answer::Optional(None));
        assert!(!is_dna_window(&engine));
        assert_eq!(engine.game().players[owner].battle.len(), 3);
        assert_eq!(engine.game().players[owner].hand.len(), 2);
    }
}

#[test]
fn original_st10_legal_pair_finishes_with_printed_source_order() {
    let registry = card_registry();
    for owner in [0, 1] {
        for reverse in [false, true] {
            let mut game = board(owner, true, None);
            if reverse {
                game.players[owner].battle[0] = instance(1, &["ST10-04", "ST10-11"], true);
                game.players[owner].battle[2] = instance(3, &["ST10-05"], true);
            }
            let mut engine = Engine::new(game, &registry);
            input(&mut engine, &registry, Ok(Action::Pass));
            assert!(is_dna_window(&engine));
            answer(&mut engine, &registry, Answer::Indices(vec![0, 1, 2]));
            finish_optional(&mut engine, &registry, owner);
            let result = engine.game().players[owner]
                .battle
                .iter()
                .find(|instance| instance.stack_top().map(String::as_str) == Some("ST10-06"))
                .expect("legal DNA resolved");
            let expected = if reverse {
                vec!["ST10-04", "ST10-11", "ST10-05", "ST10-06"]
            } else {
                vec!["ST10-11", "ST10-04", "ST10-05", "ST10-06"]
            };
            assert_eq!(result.stack(), expected.as_slice());
            assert!(!result.suspended);
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 2)
            );
            assert!(
                !engine.game().players[owner]
                    .hand
                    .iter()
                    .any(|card| card.as_str() == "ST10-06")
            );
        }
    }
}

#[test]
fn original_st10_respects_either_sources_digivolution_lock() {
    let registry = card_registry();
    for owner in [0, 1] {
        for locked in [0, 2] {
            let mut engine = Engine::new(board(owner, true, Some(locked)), &registry);
            input(&mut engine, &registry, Ok(Action::Pass));
            assert!(
                !is_dna_window(&engine),
                "locked source {locked} must prevent the DNA offer"
            );
            assert_eq!(engine.game().players[owner].battle.len(), 3);
        }
    }
}

fn selector(
    ctx: &crate::cards::prelude::Ctx,
    zone: CardZone,
    mixed: bool,
    allow: bool,
) -> crate::cards::prelude::RunResult {
    use crate::cards::prelude::{DnaSourceCand, DnaSourceSlots, Filter};
    let field = ctx.all_digimons(Filter::your_digimon());
    let sources = if mixed {
        DnaSourceSlots::Slots {
            slots: [
                field.into_iter().map(DnaSourceCand::Field).collect(),
                vec![DnaSourceCand::Zone {
                    zone: CardZone::Trash,
                    index: 0,
                    card: "ST10-11".into(),
                }],
            ],
            headings: [
                crate::decision::prompt::catalog::common::GROUP_THIS_DIGIMON.clone(),
                crate::decision::prompt::catalog::common::GROUP_YOUR_OTHER_DIGIMON.clone(),
            ],
        }
    } else {
        DnaSourceSlots::pool(field)
    };
    ctx.pick_dna_set_prompt(
        DnaTargetSlot {
            zone,
            candidates: vec![(0, "ST10-06".into())],
        },
        sources,
        Some(&|_, _, _| allow),
        &PromptRef::position(0),
    )?;
    Ok(crate::OutcomeData::Nothing)
}
const fn driver(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    }
}
static FIELD: CardDef = CardDef {
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| selector(ctx, CardZone::Hand, false, true),
    })],
    ..driver("T564-FIELD")
};
static TRASH: CardDef = CardDef {
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| selector(ctx, CardZone::Trash, false, true),
    })],
    ..driver("T564-TRASH")
};
static MIXED: CardDef = CardDef {
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| selector(ctx, CardZone::Hand, true, true),
    })],
    ..driver("T564-MIXED")
};
static DENY: CardDef = CardDef {
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| selector(ctx, CardZone::Hand, false, false),
    })],
    ..driver("T564-DENY")
};

#[test]
fn shared_selector_qualifies_hand_trash_and_mixed_sets_and_preserves_extra_checks() {
    let registry = Registry::new(vec![
        &FIELD,
        &TRASH,
        &MIXED,
        &DENY,
        &crate::cards::card_st10_04::CARD,
        &crate::cards::card_st10_05::CARD,
        &crate::cards::card_st10_06::CARD,
        &crate::cards::card_st10_10::CARD,
        &crate::cards::card_st10_11::CARD,
        &crate::cards::card_st1_03::CARD,
    ]);
    let mut mismatches = Vec::new();
    for driver in [&FIELD, &TRASH, &MIXED, &DENY] {
        for legal in [false, true] {
            let mut game = board(0, false, None);
            let partner = if legal { "ST10-11" } else { "ST10-10" };
            game.memory = 10;
            game.players[0].battle = vec![instance(1, &["ST10-05"], false)];
            if driver.number == MIXED.number {
                game.players[0].trash = vec![partner.into()];
            } else {
                game.players[0].battle.push(instance(2, &[partner], false));
            }
            if driver.number == TRASH.number {
                game.players[0].trash = vec!["ST10-06".into()];
                game.players[0].hand = vec!["ST1-03".into(), driver.number.into()];
            } else {
                game.players[0].hand = vec!["ST10-06".into(), driver.number.into()];
            }
            let mut engine = Engine::new(game, &registry);
            input(
                &mut engine,
                &registry,
                Ok(Action::UseOption {
                    player: 0,
                    hand_idx: 1,
                }),
            );
            let offered = engine.decision().is_some_and(|decision| {
                matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseGrouped { .. }
                )
            });
            if offered != (legal && driver.number != DENY.number) {
                mismatches.push(format!("{} legal={legal} offered={offered}", driver.number));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "shared DNA qualification mismatches: {mismatches:?}"
    );
}

fn finish_optional<'r>(engine: &mut Engine<'r>, registry: &'r Registry, owner: Pid) {
    for _ in 0..8 {
        let Some(decision) = engine.decision().cloned() else {
            break;
        };
        if engine.game().turn != owner {
            break;
        }
        let choice = if matches!(decision.kind, DecisionKind::Optional { .. }) {
            Answer::Optional(None)
        } else {
            match decision.kind.selection_kind() {
                DecisionKind::ChooseCards { options, .. } if options.is_empty() => {
                    Answer::Indices(vec![])
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
                other => panic!("unexpected follow-up: {other:?}"),
            }
        };
        answer(engine, registry, choice);
    }
}

#[test]
fn same_number_dna_partners_keep_their_own_field_location_and_pile() {
    let registry = card_registry();
    for owner in [0, 1] {
        for partner in [3, 4] {
            let mut game = board(owner, true, None);
            game.players[owner]
                .battle
                .push(instance(4, &["ST10-10", "ST10-11"], false));
            let mut engine = Engine::new(game, &registry);
            input(&mut engine, &registry, Ok(Action::Pass));
            let DecisionKind::ChooseGrouped {
                options,
                locations,
                combos,
                ..
            } = engine.decision().unwrap().kind.selection_kind()
            else {
                panic!("DNA set")
            };
            assert_eq!(options, &["ST10-06", "ST10-05", "ST10-11", "ST10-11"]);
            assert_eq!(combos, &[vec![0, 1, 2], vec![0, 1, 3]]);
            assert_eq!(
                locations
                    .iter()
                    .map(|location| location.as_ref().map(|location| location.iid))
                    .collect::<Vec<_>>(),
                vec![None, Some(1), Some(3), Some(4)],
                "same-number partners need their own field locations"
            );
            assert!(
                locations
                    .iter()
                    .flatten()
                    .all(|location| location.position.is_none())
            );
            answer(
                &mut engine,
                &registry,
                Answer::Indices(vec![0, 1, if partner == 3 { 2 } else { 3 }]),
            );
            finish_optional(&mut engine, &registry, owner);
            let result = engine.game().players[owner]
                .battle
                .iter()
                .find(|instance| instance.stack_top().map(String::as_str) == Some("ST10-06"))
                .expect("chosen partner DNA resolved");
            let expected = if partner == 3 {
                vec!["ST10-11", "ST10-04", "ST10-05", "ST10-06"]
            } else {
                vec!["ST10-10", "ST10-11", "ST10-04", "ST10-05", "ST10-06"]
            };
            assert_eq!(result.stack(), expected.as_slice());
            let other = if partner == 3 { 4 } else { 3 };
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == other)
            );
            assert!(
                !engine.game().players[owner]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == partner)
            );
        }
    }
}
