//! Synthetic information-assignment fixtures; no partial real-card implementations.
use crate::*;

const PART: CardDef = CardDef {
    card_type: CardType::Digimon,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};
macro_rules! part {
    ($name:ident, $level:expr, $colors:expr) => {
        static $name: CardDef = CardDef {
            number: concat!("T548-", stringify!($name)),
            name: stringify!($name),
            level: $level,
            colors: $colors,
            ..PART
        };
    };
}
part!(L2, CardNumber::new(2), &[Color::Red]);
part!(L3, CardNumber::new(3), &[Color::Red]);
part!(L4, CardNumber::new(4), &[Color::Blue]);
part!(L5, CardNumber::new(5), &[Color::Yellow]);
part!(L6, CardNumber::new(6), &[Color::Green]);
part!(NO_LEVEL, CardDef::EMPTY.level, &[Color::Black]);
part!(RED, CardNumber::new(3), &[Color::Red]);
part!(BLUE, CardNumber::new(3), &[Color::Blue]);
part!(YELLOW, CardNumber::new(3), &[Color::Yellow]);
part!(GREEN, CardNumber::new(3), &[Color::Green]);
part!(BLACK, CardNumber::new(3), &[Color::Black]);
part!(PURPLE, CardNumber::new(3), &[Color::Purple]);
part!(WHITE, CardNumber::new(3), &[Color::White]);
part!(RB, CardNumber::new(3), &[Color::Red, Color::Blue]);
part!(YG, CardNumber::new(3), &[Color::Yellow, Color::Green]);
part!(BP, CardNumber::new(3), &[Color::Black, Color::Purple]);
part!(COLORLESS, CardNumber::new(3), &[]);
const RESULT: CardDef = CardDef {
    number: "T548-LEVELS",
    name: "Synthetic levels",
    level: CardNumber::new(6),
    colors: &[Color::White],
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    assembly: Some(AssemblyReq {
        discount: 4,
        distinct_names: false,
        materials: AssemblyMaterials::DifferentLevels {
            count: 2,
            is: |_| true,
            max_level: Some(5),
        },
    }),
    ..PART
};
static LEVELS: CardDef = RESULT;
static COLORS: CardDef = CardDef {
    number: "T548-COLORS",
    name: "Synthetic colors",
    assembly: Some(AssemblyReq {
        discount: 8,
        distinct_names: false,
        materials: AssemblyMaterials::DifferentColors {
            count: 6,
            is: |_| true,
        },
    }),
    ..RESULT
};
static ADDITIONAL: CardDef = CardDef {
    number: "T548-ADDITIONAL",
    name: "Synthetic additional level",
    assembly_treat_as: &[AssemblyTreatAs {
        target_name: "Synthetic levels",
        level: 4,
    }],
    ..PART
};
static OTHER: CardDef = CardDef {
    number: "T548-OTHER",
    name: "Other levels",
    ..RESULT
};

static FOUR: CardDef = CardDef {
    number: "T548-FOUR",
    assembly: Some(AssemblyReq {
        discount: 6,
        distinct_names: false,
        materials: AssemblyMaterials::DifferentLevels {
            count: 4,
            is: |c| c.printed_play_cost().matches(|cost| cost <= 2),
            max_level: None,
        },
    }),
    ..RESULT
};
static FIVE: CardDef = CardDef {
    number: "T548-FIVE",
    assembly: Some(AssemblyReq {
        discount: 5,
        distinct_names: false,
        materials: AssemblyMaterials::DifferentLevels {
            count: 5,
            is: |c| c.printed_play_cost().matches(|cost| cost <= 2),
            max_level: None,
        },
    }),
    ..RESULT
};
static WRONG: CardDef = CardDef {
    number: "T548-WRONG",
    play_cost: CardNumber::new(3),
    level: CardNumber::new(6),
    colors: &[Color::Green],
    ..PART
};
const PLAY_BASE: CardDef = CardDef {
    number: "T548-PLAY-HAND",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static PLAY_HAND: CardDef = PLAY_BASE;
static PLAY_TRASH: CardDef = CardDef {
    number: "T548-PLAY-TRASH",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Trash,
                        index: 0,
                        payment: Payment::FULL,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                ]))
            },
        },
    )],
    ..PLAY_BASE
};
static WOULD: CardDef = CardDef {
    number: "T548-WOULD",
    effects: &[Effect::new(
        When::WouldBePlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                static GATE: PromptRef = PromptRef::new(
                    "Trash a hand card before play?",
                    "登場前に手札を破棄する？",
                    "登場前廢除手牌？",
                    "登场前丢弃手牌？",
                );
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::TrashFromHand {
                        player: ctx.controller,
                        indices: vec![0],
                    }],
                    replace: crate::ReplaceData::ReducePlayCost(0),
                }))
            },
        },
    )],
    ..PLAY_BASE
};

fn registry() -> Registry {
    Registry::new(vec![
        &FOUR,
        &FIVE,
        &WRONG,
        &PLAY_HAND,
        &PLAY_TRASH,
        &WOULD,
        &LEVELS,
        &COLORS,
        &OTHER,
        &ADDITIONAL,
        &L2,
        &L3,
        &L4,
        &L5,
        &L6,
        &NO_LEVEL,
        &RED,
        &BLUE,
        &YELLOW,
        &GREEN,
        &BLACK,
        &PURPLE,
        &WHITE,
        &RB,
        &YG,
        &BP,
        &COLORLESS,
        &crate::cards::card_st12_03::CARD,
    ])
}
fn game(result: &CardDef, trash: &[&CardDef]) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 2;
    game.memory = 10;
    game.next_iid = 100;
    game.players[0].hand = vec![result.number.into()];
    game.players[0].trash = trash.iter().map(|card| card.number.into()).collect();
    game
}
fn action(indices: Vec<usize>) -> Action {
    Action::Assembly {
        player: 0,
        hand_idx: 0,
        trash_indices: indices,
    }
}
fn restored<'r>(engine: &Engine<'r>, registry: &'r Registry) -> Engine<'r> {
    let result = Engine::restore(
        serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap(),
        registry,
    );
    assert_eq!(result.decision(), engine.decision());
    result
}
#[test]
fn levels_choose_any_two_existing_levels_in_one_ordered_window() {
    let registry = registry();
    for pair in [&[&L2, &L4][..], &[&L2, &L5], &[&L3, &L5], &[&L4, &L5]] {
        for order in [vec![0, 1], vec![1, 0]] {
            let original = game(&LEVELS, pair);
            let mut engine = Engine::new(original.clone(), &registry);
            assert!(
                legal_actions(&original, &registry)
                    .expect("board query settles")
                    .contains(&action(vec![]))
            );
            assert_eq!(engine.act(action(vec![])), StepResult::AwaitDecision);
            assert_eq!(
                engine.decision().unwrap().prompt.selection_order,
                vec![0, 1]
            );
            assert!(matches!(
                engine.decision().unwrap().kind,
                DecisionKind::ChooseMaterials {
                    min: 2,
                    optional: true,
                    ..
                }
            ));
            assert!(engine.game().players[0].battle.is_empty());
            engine = restored(&engine, &registry);
            assert_eq!(
                engine.answer_choice(Answer::Indices(order.clone())),
                StepResult::Idle
            );
            let expected: Vec<_> = order
                .iter()
                .rev()
                .map(|&index| pair[index].number.to_owned())
                .chain(std::iter::once(LEVELS.number.to_owned()))
                .collect();
            assert_eq!(engine.game().players[0].battle[0].stack(), expected);
            assert_eq!(engine.game().memory, 2);
            assert!(engine.game().players[0].trash.is_empty());
            let mut replay = Engine::new(original, &registry);
            replay.act(action(vec![]));
            replay.answer_choice(Answer::Indices(order));
            assert_eq!(
                serde_json::to_value(engine.game()).unwrap(),
                serde_json::to_value(replay.game()).unwrap()
            );
            assert_eq!(engine.events(), replay.events());
        }
    }
}
#[test]
fn level_duplicates_absent_values_and_upper_bound_are_not_materials() {
    let registry = registry();
    for trash in [&[&L3, &L3][..], &[&L3, &NO_LEVEL], &[&L3, &L6]] {
        let original = game(&LEVELS, trash);
        assert!(
            !legal_actions(&original, &registry)
                .expect("board query settles")
                .contains(&action(vec![]))
        );
        let mut engine = Engine::new(original.clone(), &registry);
        let before = engine.game().players[0].trash.to_vec();
        assert_eq!(engine.act(action(vec![0, 1])), StepResult::Idle);
        assert_eq!(engine.game().players[0].trash, before);
        assert!(engine.game().players[0].battle.is_empty());
    }
    let mut engine = Engine::new(game(&LEVELS, &[&L3, &L3, &L5, &NO_LEVEL, &L6]), &registry);
    assert_eq!(engine.act(action(vec![])), StepResult::AwaitDecision);
    let DecisionKind::ChooseMaterials {
        options,
        constraints,
        min,
        ..
    } = engine.decision().unwrap().kind.selection_kind()
    else {
        panic!("materials")
    };
    assert_eq!(options, &[L3.number, L3.number, L5.number]);
    assert_eq!(*min, 2);
    assert_eq!(constraints.complete_selection(&[0], 2), Some(vec![0, 2]));
    assert!(!constraints.selection_complete(&[0, 1], 2));
    assert!(!constraints.selection_complete(&[0, 1, 2], 2));
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![0, 1])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![0, 2])),
        StepResult::Idle
    );
}
#[test]
fn additional_level_is_a_choice_scoped_to_the_named_assembly_result() {
    let registry = registry();
    for (result, possible) in [(&LEVELS, true), (&OTHER, false)] {
        let original = game(result, &[&L3, &ADDITIONAL]);
        assert_eq!(
            legal_actions(&original, &registry)
                .expect("board query settles")
                .contains(&action(vec![])),
            possible
        );
        let mut engine = Engine::new(original, &registry);
        assert_eq!(engine.act(action(vec![0, 1])), StepResult::Idle);
        assert_eq!(engine.game().players[0].battle.len(), usize::from(possible));
    }
}
#[test]
fn any_six_of_seven_colors_and_any_material_order_are_legal() {
    let registry = registry();
    let all = [&RED, &BLUE, &YELLOW, &GREEN, &BLACK, &PURPLE, &WHITE];
    for omitted in 0..7 {
        let trash: Vec<_> = all
            .iter()
            .enumerate()
            .filter_map(|(index, &card)| (index != omitted).then_some(card))
            .collect();
        let mut engine = Engine::new(game(&COLORS, &trash), &registry);
        assert_eq!(engine.act(action(vec![])), StepResult::AwaitDecision);
        assert_eq!(
            engine.decision().unwrap().prompt.selection_order,
            vec![0, 1, 2, 3, 4, 5]
        );
        engine = restored(&engine, &registry);
        let order = vec![5, 0, 4, 1, 3, 2];
        assert_eq!(
            engine.answer_choice(Answer::Indices(order.clone())),
            StepResult::Idle
        );
        let expected: Vec<_> = order
            .into_iter()
            .rev()
            .map(|index| trash[index].number.to_owned())
            .chain(std::iter::once(COLORS.number.to_owned()))
            .collect();
        assert_eq!(engine.game().players[0].battle[0].stack(), expected);
        assert_eq!(engine.game().memory, 6);
    }
}
#[test]
fn overlapping_colors_can_reassign_but_global_color_count_is_insufficient() {
    let registry = registry();
    let mut engine = Engine::new(
        game(&COLORS, &[&RB, &RED, &YELLOW, &GREEN, &BLACK, &PURPLE]),
        &registry,
    );
    assert_eq!(engine.act(action(vec![])), StepResult::AwaitDecision);
    let DecisionKind::ChooseMaterials { constraints, .. } =
        engine.decision().unwrap().kind.selection_kind()
    else {
        panic!("materials")
    };
    assert!(constraints.selection_complete(&[0, 1, 2, 3, 4, 5], 6));
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![0, 1, 5, 4, 3, 2])),
        StepResult::Idle
    );
    let original = game(&COLORS, &[&RB, &RB, &RB, &YG, &BP, &WHITE]);
    assert!(
        !legal_actions(&original, &registry)
            .expect("board query settles")
            .contains(&action(vec![])),
        "seven colors still have a three-cards/two-colors deficit"
    );
    let mut engine = Engine::new(original.clone(), &registry);
    let before = engine.game().players[0].trash.to_vec();
    assert_eq!(engine.act(action(vec![0, 1, 2, 3, 4, 5])), StepResult::Idle);
    assert_eq!(engine.game().players[0].trash, before);
}
#[test]
fn colorless_duplicates_and_partial_material_sets_cannot_complete() {
    let registry = registry();
    for trash in [
        &[&RED, &BLUE, &YELLOW, &GREEN, &BLACK, &COLORLESS][..],
        &[&RED, &RED, &YELLOW, &GREEN, &BLACK, &WHITE],
    ] {
        let original = game(&COLORS, trash);
        assert!(
            !legal_actions(&original, &registry)
                .expect("board query settles")
                .contains(&action(vec![]))
        );
    }
    let mut engine = Engine::new(
        game(
            &COLORS,
            &[&RED, &BLUE, &YELLOW, &GREEN, &BLACK, &PURPLE, &WHITE],
        ),
        &registry,
    );
    assert_eq!(engine.act(action(vec![])), StepResult::AwaitDecision);
    for selected in [
        vec![0, 1, 2, 3, 4],
        vec![0, 0, 1, 2, 3, 4],
        vec![0, 1, 2, 3, 4, 5, 6],
    ] {
        assert_eq!(
            engine.answer_choice(Answer::Indices(selected)),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.game().players[0].trash.len(), 7);
        assert!(engine.game().players[0].battle.is_empty());
    }
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![])),
        StepResult::Idle
    );
    assert_eq!(engine.game().memory, -2);
    assert_eq!(engine.game().players[0].battle[0].stack().len(), 1);
    assert_eq!(engine.game().players[0].trash.len(), 7);
}
#[test]
fn reduction_lock_keeps_matching_materials_but_charges_full_cost() {
    let registry = registry();
    let mut original = game(&LEVELS, &[&L3, &L5]);
    original.players[1]
        .battle
        .push(Instance::new(1, vec!["ST12-03".into()]));
    let mut engine = Engine::new(original, &registry);
    assert_eq!(engine.act(action(vec![1, 0])), StepResult::Idle);
    assert_eq!(engine.game().memory, -2);
    assert_eq!(engine.game().players[0].battle[0].stack().len(), 3);
}

#[test]
fn four_and_five_levels_enforce_predicate_and_exact_count() {
    let r = registry();
    for (result, parts) in [
        (&FOUR, vec![&L2, &L3, &L5, &L6]),
        (&FIVE, vec![&L2, &L3, &L4, &L5, &L6]),
    ] {
        let mut e = Engine::new(game(result, &parts), &r);
        assert_eq!(e.act(action(vec![])), StepResult::AwaitDecision);
        let DecisionKind::ChooseMaterials { min, options, .. } = &e.decision().unwrap().kind else {
            panic!("exact set")
        };
        assert_eq!(*min, parts.len());
        assert_eq!(options.len(), parts.len());
        let order: Vec<_> = (0..parts.len()).rev().collect();
        e = restored(&e, &r);
        assert_eq!(e.answer_choice(Answer::Indices(order)), StepResult::Idle);
        assert_eq!(
            e.game().players[0].battle[0].stack(),
            parts
                .iter()
                .map(|p| p.number.to_owned())
                .chain(std::iter::once(result.number.to_owned()))
                .collect::<Vec<_>>()
        );
        let bad = if parts.len() == 4 {
            vec![&L2, &L3, &L5, &WRONG]
        } else {
            vec![&L2, &L3, &L4, &L5, &WRONG]
        };
        let mut e = Engine::new(game(result, &bad), &r);
        assert_eq!(e.act(action((0..parts.len()).collect())), StepResult::Idle);
        assert!(e.game().players[0].battle.is_empty());
        assert_eq!(e.game().memory, 10);
    }
}
#[test]
fn effect_play_from_hand_and_trash_share_optional_materials_and_ordering() {
    let r = registry();
    for (trigger, from_trash, cost) in [(&PLAY_HAND, false, 0), (&PLAY_TRASH, true, 8)] {
        let mut g = game(&LEVELS, &[&L3, &L5]);
        if from_trash {
            g.players[0].hand.clear();
            g.players[0].trash.insert(0, LEVELS.number.into());
        }
        g.players[0]
            .battle
            .push(Instance::new(1, vec![trigger.number.into()]));
        let original = g.clone();
        let mut e = Engine::new(g, &r);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseMaterials {
            options,
            preview: Some(preview),
            ..
        } = &e.decision().unwrap().kind
        else {
            panic!("effect material selection")
        };
        assert_eq!(options, &[L3.number, L5.number]);
        assert_eq!(preview.costs[2], if cost == 0 { None } else { Some(cost) });
        e = restored(&e, &r);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 0])),
            StepResult::Idle
        );
        assert_eq!(e.game().memory, 10 - cost);
        assert_eq!(
            e.game().players[0].battle[1].stack(),
            [L3.number, L5.number, LEVELS.number]
        );
        assert!(e.game().players[0].battle[1].entered_by_effect);
        let mut replay = Engine::new(original, &r);
        replay.act(Action::ActivateMain { iid: 1 });
        replay.answer_choice(Answer::Indices(vec![1, 0]));
        assert_eq!(
            serde_json::to_value(e.game()).unwrap(),
            serde_json::to_value(replay.game()).unwrap()
        );
        assert_eq!(e.events(), replay.events());
    }
}
#[test]
fn would_window_adds_a_fresh_level_before_the_single_material_decision() {
    let r = registry();
    let mut g = game(&LEVELS, &[&L3, &L5]);
    g.players[0].hand.push(L4.number.into());
    g.players[0]
        .battle
        .push(Instance::new(1, vec![WOULD.number.into()]));
    let original = g.clone();
    let mut e = Engine::new(g, &r);
    assert_eq!(e.act(action(vec![])), StepResult::AwaitDecision);
    e = restored(&e, &r);
    assert_eq!(
        e.answer_choice(Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    let DecisionKind::ChooseMaterials { options, .. } = &e.decision().unwrap().kind else {
        panic!("fresh pool")
    };
    assert_eq!(options, &[L3.number, L5.number, L4.number]);
    e = restored(&e, &r);
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![2, 0])),
        StepResult::Idle
    );
    assert_eq!(
        e.game().players[0].battle[1].stack(),
        [L3.number, L4.number, LEVELS.number]
    );
    assert_eq!(e.game().players[0].trash, [L5.number]);
    assert_eq!(e.game().memory, 2);
    let mut replay = Engine::new(original, &r);
    replay.act(action(vec![]));
    replay.answer_choice(Answer::Bool(true));
    replay.answer_choice(Answer::Indices(vec![2, 0]));
    assert_eq!(
        serde_json::to_value(e.game()).unwrap(),
        serde_json::to_value(replay.game()).unwrap()
    );
    assert_eq!(e.events(), replay.events());
}
