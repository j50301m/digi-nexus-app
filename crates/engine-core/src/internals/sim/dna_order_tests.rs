//! Public-engine checks for DNA material assignment and whole-stack ordering.
use crate::*;

const MATERIAL: CardDef = CardDef {
    card_type: CardType::Digimon,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    ..CardDef::EMPTY
};
static BLUE: CardDef = CardDef {
    number: "ORDER-BLUE",
    name: "Blue Material",
    colors: &[Color::Blue],
    ..MATERIAL
};
static GREEN: CardDef = CardDef {
    number: "ORDER-GREEN",
    name: "Green Material",
    colors: &[Color::Green],
    ..MATERIAL
};
const DUAL: CardDef = CardDef {
    number: "ORDER-DUAL",
    name: "Dual Material",
    also_named: &["Blue Material", "Green Material"],
    colors: &[Color::Blue, Color::Green],
    ..MATERIAL
};
static LOWER_A: CardDef = CardDef {
    number: "ORDER-LOW-A",
    ..MATERIAL
};
static LOWER_B: CardDef = CardDef {
    number: "ORDER-LOW-B",
    ..MATERIAL
};
const INTO: CardDef = CardDef {
    number: "ORDER-INTO",
    blast_dna: Some(["Blue Material", "Green Material"]),
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(4),
        },
        cost: 3,
    }],
    ..MATERIAL
};
const MAIN: Effect = Effect::option_use(EffectProgram {
    turn: TurnScope::Unmarked,
    uses_per_turn: 0,
    condition: None,
    run: |_| Ok(crate::OutcomeData::Nothing),
});
const PROBE: CardDef = CardDef {
    card_type: CardType::Option,
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};
static EFFECT: CardDef = CardDef {
    number: "ORDER-EFFECT",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DnaDigivolve {
                        hand_idx: 0,
                        sources: [ctx.game.test_reference(2), ctx.game.test_reference(1)],
                        then: None,
                    },
                ]))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static TRASH: CardDef = CardDef {
    number: "ORDER-TRASH",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DnaDigivolveFromTrash {
                        trash_idx: 0,
                        sources: [ctx.game.test_reference(2), ctx.game.test_reference(1)],
                    },
                ]))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static MIXED: CardDef = CardDef {
    number: "ORDER-MIXED",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DnaDigivolveMixedZone {
                        hand_index: 0,
                        sources: [
                            crate::DnaSourceData::Trash(0),
                            crate::DnaSourceData::Field(ctx.game.test_reference(1)),
                        ],
                    },
                ]))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
static BLAST: CardDef = CardDef {
    number: "ORDER-BLAST",
    effects: &[Effect::new(
        (MAIN).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::BlastDnaDigivolve {
                        hand_index: 0,
                        field_source: ctx.game.test_reference(1),
                        hand_source: 1,
                    },
                ]))
            },
            ..(MAIN).definition()
        },
    )],
    ..PROBE
};
fn registry() -> Registry {
    Registry::new(vec![
        &BLUE, &GREEN, &DUAL, &LOWER_A, &LOWER_B, &INTO, &EFFECT, &TRASH, &MIXED, &BLAST,
    ])
}
fn board(dual: bool) -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.memory = 8;
    g.next_iid = 10;
    g.players[0].battle = vec![
        Instance::new(
            1,
            vec![
                LOWER_A.number.into(),
                if dual { DUAL.number } else { BLUE.number }.into(),
            ],
        ),
        Instance::new(
            2,
            vec![
                LOWER_B.number.into(),
                if dual { DUAL.number } else { GREEN.number }.into(),
            ],
        ),
    ];
    g.players[0].hand = vec![INTO.number.into()];
    g.players[0].deck = vec![LOWER_A.number.into(); 4];
    g
}
fn restore(e: &mut Engine<'_>) {
    let wire = serde_json::to_vec(&e.snapshot()).unwrap();
    *e = Engine::restore(serde_json::from_slice(&wire).unwrap(), e.registry());
}
fn finish(e: &mut Engine<'_>, mut step: StepResult, order: Option<Vec<usize>>) -> usize {
    let mut ordered = 0;
    for _ in 0..30 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let answer = match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::OrderCards { .. } => {
                ordered += 1;
                assert_eq!(e.game().memory, 8, "ordering happens before payment");
                Answer::Indices(order.clone().expect("unexpected ordering question"))
            }
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            kind => panic!("unexpected {kind:?}"),
        };
        restore(e);
        step = e.answer_choice(answer);
    }
    assert_eq!(step, StepResult::Idle);
    ordered
}
fn dna_stack(e: &Engine<'_>) -> Vec<String> {
    e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.stack_top().map(String::as_str) == Some(INTO.number))
        .expect("DNA result")
        .stack()
}
fn route(g: &mut Game, route: usize) -> Action {
    match route {
        0 => Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [2, 1],
        },
        _ => {
            let card = match route {
                1 => &EFFECT,
                2 => {
                    g.players[0].trash = g.players[0].hand.drain(..).collect();
                    &TRASH
                }
                3 | 4 => {
                    let material = g.players[0].battle.remove(1).stack_top().unwrap().clone();
                    if route == 3 {
                        g.players[0].trash = vec![material.into()];
                        &MIXED
                    } else {
                        g.players[0].hand.push(material.into());
                        &BLAST
                    }
                }
                _ => unreachable!(),
            };
            let hand_idx = g.players[0].hand.len();
            g.players[0].hand.push(card.number.into());
            Action::UseOption {
                player: 0,
                hand_idx,
            }
        }
    }
}
#[test]
fn every_dna_route_assigns_asymmetric_materials_and_preserves_each_stack() {
    let reg = registry();
    for mode in 0..5 {
        let mut g = board(false);
        let action = route(&mut g, mode);
        let mut e = Engine::new(g, &reg);
        let step = e.act(action);
        assert_eq!(finish(&mut e, step, None), 0);
        let mut expected = if mode < 3 {
            vec![LOWER_B.number, GREEN.number]
        } else {
            vec![GREEN.number]
        };
        expected.extend([LOWER_A.number, BLUE.number, INTO.number]);
        assert_eq!(dna_stack(&e), expected, "route {mode}");
        assert_eq!(e.committed().memory, if mode == 4 { 8 } else { 5 });
        assert_eq!(
            e.committed().players[0].deck.len(),
            3,
            "exactly one digivolution draw"
        );
    }
}
#[test]
fn every_dna_route_offers_both_legal_stack_orders_and_restores_the_choice() {
    let reg = registry();
    for mode in 0..5 {
        for order in [vec![0, 1], vec![1, 0]] {
            let mut g = board(true);
            let action = route(&mut g, mode);
            let mut e = Engine::new(g, &reg);
            let step = e.act(action);
            assert_eq!(finish(&mut e, step, Some(order.clone())), 1);
            // All routes deliberately supply B first and A second.
            let a = vec![LOWER_A.number, DUAL.number];
            let b = if mode < 3 {
                vec![LOWER_B.number, DUAL.number]
            } else {
                vec![DUAL.number]
            };
            let mut expected = if order[0] == 0 {
                [a, b].concat()
            } else {
                [b, a].concat()
            };
            expected.push(INTO.number);
            assert_eq!(dna_stack(&e), expected, "route {mode}, {order:?}");
        }
    }
}
#[test]
fn dna_material_set_is_listed_once_and_duplicate_order_answers_do_not_commit() {
    let reg = registry();
    let g = board(true);
    let actions: Vec<_> = legal_actions(&g, &reg)
        .expect("board query settles")
        .into_iter()
        .filter(|a| matches!(a, Action::DnaDigivolve { .. }))
        .collect();
    assert_eq!(actions.len(), 1);
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(actions[0].clone()), StepResult::AwaitDecision);
    assert!(matches!(
        e.decision().unwrap().kind,
        DecisionKind::OrderCards { .. }
    ));
    let before = serde_json::to_value(e.committed()).unwrap();
    let _ = e.answer_choice(Answer::Indices(vec![0, 0]));
    assert_eq!(serde_json::to_value(e.committed()).unwrap(), before);
    restore(&mut e);
    let step = e.answer_choice(Answer::Indices(vec![1, 0]));
    finish(&mut e, step, None);
    assert_eq!(
        dna_stack(&e),
        vec![
            LOWER_A.number,
            DUAL.number,
            LOWER_B.number,
            DUAL.number,
            INTO.number
        ]
    );
}

#[test]
fn named_slots_determine_order_even_when_both_materials_match_both_colours() {
    static A: CardDef = CardDef {
        number: "NAMED-A",
        name: "Alpha",
        ..DUAL
    };
    static B: CardDef = CardDef {
        number: "NAMED-B",
        name: "Beta",
        ..DUAL
    };
    static NAMED: CardDef = CardDef {
        dna_card_reqs: &[[Some(DnaCardReq::Is("Alpha")), Some(DnaCardReq::Is("Beta"))]],
        ..INTO
    };
    let reg = Registry::new(vec![&A, &B, &NAMED, &LOWER_A, &LOWER_B]);
    let mut g = board(true);
    g.players[0].battle = vec![
        Instance::new(1, vec![LOWER_A.number.into(), A.number.into()]),
        Instance::new(2, vec![LOWER_B.number.into(), B.number.into()]),
    ];
    let mut e = Engine::new(g, &reg);
    let step = e.act(Action::DnaDigivolve {
        player: 0,
        hand_idx: 0,
        sources: [2, 1],
    });
    assert_eq!(finish(&mut e, step, None), 0);
    assert_eq!(
        dna_stack(&e),
        [
            LOWER_B.number,
            B.number,
            LOWER_A.number,
            A.number,
            INTO.number
        ]
    );
}

#[test]
fn order_uses_live_materials_after_would_changes_both_tops() {
    static PEEL: CardDef = CardDef {
        effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(1),
                        max: 1,
                    },
                    crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(2),
                        max: 1,
                    },
                ]))
            },
        })],
        ..INTO
    };
    let reg = Registry::new(vec![&BLUE, &GREEN, &PEEL, &LOWER_A]);
    let mut g = board(false);
    g.players[0].battle = vec![
        Instance::new(1, vec![GREEN.number.into(), BLUE.number.into()]),
        Instance::new(2, vec![BLUE.number.into(), GREEN.number.into()]),
    ];
    let mut e = Engine::new(g, &reg);
    let step = e.act(Action::DnaDigivolve {
        player: 0,
        hand_idx: 0,
        sources: [1, 2],
    });
    finish(&mut e, step, None);
    assert_eq!(dna_stack(&e), [GREEN.number, BLUE.number, INTO.number]);
    assert_eq!(e.committed().players[0].trash, [BLUE.number, GREEN.number]);
    assert_eq!(e.committed().memory, 5);
}

#[test]
fn partition_reserves_the_dual_colour_card_for_the_slot_only_it_can_fill() {
    static PART: CardDef = CardDef {
        number: "ORDER-PART",
        properties: &[Property::Partition {
            specs: &[
                PartitionSpec {
                    colors: &[Color::Blue],
                    level: Some(4),
                    name: None,
                },
                PartitionSpec {
                    colors: &[Color::Green],
                    level: Some(4),
                    name: None,
                },
            ],
        }],
        ..MATERIAL
    };
    static DELETE: CardDef = CardDef {
        number: "ORDER-DELETE",
        effects: &[Effect::new(
            (MAIN).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
                ..(MAIN).definition()
            },
        )],
        ..PROBE
    };
    let reg = Registry::new(vec![&PART, &DELETE, &DUAL, &BLUE]);
    let mut g = board(false);
    g.players[0].battle = vec![Instance::new(
        1,
        vec![DUAL.number.into(), BLUE.number.into(), PART.number.into()],
    )];
    g.players[1].hand = vec![DELETE.number.into()];
    g.turn = 1;
    let mut e = Engine::new(g, &reg);
    let mut step = e.act(Action::UseOption {
        player: 1,
        hand_idx: 0,
    });
    let mut choices = vec![];
    while step == StepResult::AwaitDecision {
        let answer = match e.decision().unwrap().kind.selection_kind().clone() {
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseMaterials {
                options,
                constraints,
                min,
                ..
            } => {
                assert_eq!(min, 2);
                let selected = constraints
                    .complete_selection(&[], min)
                    .expect("distinct assignment for both printed roles");
                assert_eq!(selected.len(), 2);
                choices.extend(selected.iter().map(|&index| options[index].clone()));
                Answer::Indices(selected)
            }
            other => panic!("unexpected {other:?}"),
        };
        restore(&mut e);
        step = e.answer_choice(answer);
    }
    assert_eq!(step, StepResult::Idle);
    choices.sort();
    assert_eq!(
        choices,
        [BLUE.number, DUAL.number],
        "both physical cards were selected together"
    );
    let mut played: Vec<_> = e.committed().players[0]
        .battle
        .iter()
        .map(|i| i.stack_top().unwrap().as_str())
        .collect();
    played.sort();
    assert_eq!(played, [BLUE.number, DUAL.number]);
    assert_eq!(e.committed().players[0].trash, [PART.number]);
}
