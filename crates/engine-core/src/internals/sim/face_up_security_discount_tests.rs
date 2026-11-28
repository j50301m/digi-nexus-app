//! Synthetic public controls for face-up security immediates, not a whole-card scenario.
use crate::state_selection_test_support::{answer, input};
use crate::*;

static GATE: PromptRef = PromptRef::new(
    "Reduce the digivolution cost?",
    "進化コストを軽減する？",
    "減少進化消耗值？",
    "减少进化费用？",
);
static MODE: PromptRef = PromptRef::new(
    "Choose the digivolution payment for this effect",
    "この効果で進化するときの支払いを選ぶ",
    "選擇效果進化付款",
    "选择效果进化付款",
);
const fn body(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    }
}
const BASE: CardDef = body("T-SEC-WOULD-BASE");
const INTO: CardDef = CardDef {
    level: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(4),
        },
        cost: 3,
    }],
    ..body("T-SEC-WOULD-INTO")
};
const TAMER: CardDef = CardDef {
    card_type: CardType::Tamer,
    level: CardNumber::ABSENT,
    dp: CardNumber::ABSENT,
    ..body("T-SEC-WOULD-TAMER")
};
const TAMER_INTO: CardDef = CardDef {
    digivolve_onto_tamer: &[SpiritEvolution {
        color: Some(Color::Green),
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 4,
        },
        cost: SpiritCost::Memory(3),
        ..SpiritEvolution::EMPTY
    }],
    ..INTO
};
const TREATED_INTO: CardDef = CardDef {
    number: "T-SEC-WOULD-TREATED",
    digivolve_onto_tamer: &[SpiritEvolution {
        color: Some(Color::Green),
        method: TamerEvolutionMethod::TreatAsDigimon { level: 4 },
        cost: SpiritCost::Memory(3),
        ..SpiritEvolution::EMPTY
    }],
    ..INTO
};
fn eligible(ctx: &Ctx) -> bool {
    !ctx.digivolving_digimon_sources().is_empty()
}
const fn security_effect(pay_self: bool, invalidate: bool) -> Effect {
    Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Security,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtActivation(eligible)),
            run: if pay_self {
                |ctx| {
                    let Some((owner, index)) = ctx.security_slot() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    assert_eq!(owner, ctx.controller);
                    if !ctx.activation_gate(&GATE)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::TrashThisSecurityCardAt {
                            player: owner,
                            index,
                        }],
                        replace: crate::ReplaceData::ReduceDigivolveCost(1),
                    }))
                }
            } else if invalidate {
                |ctx| {
                    let Some((owner, _)) = ctx.security_slot() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    assert_eq!(owner, ctx.controller);
                    if !ctx.activation_gate(&GATE)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::Restrict {
                            iid: ctx.game.test_reference(1),
                            restriction: Restriction::Digivolve,
                            duration: crate::DurationData::ThisTurn,
                        }],
                        |_, _| {
                            Ok(crate::OutcomeData::replace(
                                crate::ReplaceData::ReduceDigivolveCost(1),
                            ))
                        },
                    ))
                }
            } else {
                |ctx| {
                    let Some((owner, index)) = ctx.security_slot() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    assert_eq!(owner, ctx.controller);
                    assert!(
                        ctx.game
                            .security_face_up(owner)
                            .any(|(slot, _)| slot == index)
                    );
                    if !ctx.activation_gate(&GATE)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::replace(
                        crate::ReplaceData::ReduceDigivolveCost(1),
                    ))
                }
            },
        },
    )
}
const SECURITY: CardDef = CardDef {
    number: "T-SEC-WOULD-REDUCER",
    card_type: CardType::Option,
    level: CardNumber::ABSENT,
    dp: CardNumber::ABSENT,
    effects: &[security_effect(false, false)],
    ..BASE
};
const SELF_PAY: CardDef = CardDef {
    number: "T-SEC-WOULD-SELF-PAY",
    effects: &[security_effect(true, false)],
    ..SECURITY
};
const INVALIDATE: CardDef = CardDef {
    number: "T-SEC-WOULD-INVALIDATE",
    effects: &[security_effect(false, true)],
    ..SECURITY
};
const FIELD: CardDef = CardDef {
    number: "T-SEC-WOULD-FIELD",
    card_type: CardType::Tamer,
    level: CardNumber::ABSENT,
    dp: CardNumber::ABSENT,
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtActivation(eligible)),
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::replace(
                    crate::ReplaceData::ReduceDigivolveCost(1),
                ))
            },
        },
    )],
    ..BASE
};
const SHIFT: CardDef = CardDef {
    number: "T-SEC-WOULD-SHIFT",
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashThisSecurityCardAt {
                        player: ctx.controller,
                        index: 0,
                    },
                ]))
            },
        },
    )],
    ..FIELD
};
const RETURN: CardDef = CardDef {
    number: "T-SEC-WOULD-RETURN",
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                if !ctx.activation_gate(&GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::TrashThisSecurityCardAt {
                        player: ctx.controller,
                        index: 0,
                    }],
                    |ctx, applied| {
                        assert!(applied.took_effect(0));
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ToSecurityFromTrash {
                                player: ctx.controller,
                                index: ctx.game.trash(ctx.controller).len().saturating_sub(1),
                                top: false,
                                face_up: true,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..FIELD
};
const LOCK: CardDef = CardDef {
    number: "T-SEC-WOULD-LOCK",
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        lock: RuleLock::OpponentDigivolveCostReduction,
        condition: None,
    }],
    ..BASE
};
const EFFECT: CardDef = CardDef {
    number: "T-SEC-WOULD-EFFECT",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let mode = ctx.pick_mode_prompt(
                    &[
                        &PromptRef::position(0),
                        &PromptRef::position(1),
                        &PromptRef::position(2),
                        &PromptRef::position(3),
                        &PromptRef::position(4),
                    ],
                    &MODE,
                )?;
                let controller = if mode == 4 {
                    1 - ctx.controller
                } else {
                    ctx.controller
                };
                let payment = match mode {
                    2 => Payment::Specified(5),
                    3 => Payment::WithoutPaying,
                    _ => Payment::PrintedCost { discount: 0 },
                };
                let target = ctx.game.test_reference(1);
                let requirements = RequirementMode::test_respect();
                let op = if mode == 1 {
                    crate::OpData::EffectDigivolveFromTrash {
                        controller,
                        target,
                        trash_index: 0,
                        payment,
                        requirements,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }
                } else {
                    crate::OpData::EffectDigivolveFromHand {
                        controller,
                        target,
                        hand_index: 0,
                        payment,
                        requirements,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }
                };
                Ok(crate::OutcomeData::Sequence(vec![op]))
            },
        },
    )],
    ..FIELD
};
fn registry() -> Registry {
    Registry::new(vec![
        &BASE,
        &TAMER,
        &TAMER_INTO,
        &TREATED_INTO,
        &SECURITY,
        &SELF_PAY,
        &INVALIDATE,
        &FIELD,
        &SHIFT,
        &RETURN,
        &LOCK,
        &EFFECT,
    ])
}
fn board(controller: usize, card: &CardDef, count: usize) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn = controller;
    game.turn_count = 4;
    game.memory = if controller == 0 { 10 } else { -10 };
    game.next_iid = 50;
    for side in &mut game.players {
        side.deck = vec![BASE.number.into(); 8]
    }
    game.players[controller].battle = [1, 2, 3]
        .into_iter()
        .map(|iid| Instance::new(iid, vec![BASE.number.into()]))
        .collect();
    game.players[controller].hand = vec![TAMER_INTO.number.into(); 3];
    game.players[controller].trash = vec![TAMER_INTO.number.into()];
    game.players[controller].security = vec![SecCard::up(card.number.into()); count];
    game
}
fn evolve<'r>(engine: &mut Engine<'r>, registry: &'r Registry, target: u32) -> StepResult {
    let controller = engine.game().turn;
    input(
        engine,
        registry,
        Ok(Action::Digivolve {
            player: controller,
            hand_idx: 0,
            target,
        }),
    )
}
fn assert_cost(engine: &Engine<'_>, controller: usize, expected: i32) {
    assert_eq!(crate::memory_from(engine.committed(), controller), expected)
}
fn finish_order<'r>(
    engine: &mut Engine<'r>,
    registry: &'r Registry,
    mut result: StepResult,
) -> StepResult {
    for _ in 0..4 {
        if result != StepResult::AwaitDecision {
            break;
        }
        let DecisionKind::OrderCards { selected, .. } =
            engine.decision().unwrap().kind.selection_kind()
        else {
            panic!("only DNA order may follow the reducer")
        };
        result = answer(engine, registry, Answer::Indices(selected.clone()));
    }
    result
}
fn pick_reaction(engine: &Engine<'_>, card: &CardDef) -> Answer {
    let DecisionKind::ChooseReaction { options } = engine.decision().unwrap().kind.selection_kind()
    else {
        panic!("immediate responder order")
    };
    let index = options
        .iter()
        .position(|option| option.card == card.number)
        .unwrap();
    if card.number == SECURITY.number || card.number == SELF_PAY.number {
        assert!(options[index].iid.is_none());
        assert!(
            options[index]
                .copy_position
                .as_ref()
                .unwrap()
                .en
                .contains("Security")
        );
    }
    Answer::Number(index as i32)
}

#[test]
fn only_face_up_security_of_the_evolving_controller_reduces_normal_evolution() {
    let registry = registry();
    for controller in [0, 1] {
        for face_up in [false, true] {
            let mut game = board(controller, &SECURITY, 1);
            game.players[controller].security[0].faceup = face_up;
            game.players[1 - controller].security = vec![SecCard::up(SECURITY.number.into())];
            game.players[controller]
                .battle
                .push(Instance::new(8, vec![SECURITY.number.into()]).with_effect_placement());
            let mut engine = Engine::new(game, &registry);
            let result = evolve(&mut engine, &registry, 1);
            if face_up {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(engine.decision().unwrap().chooser, controller);
                assert_eq!(
                    engine.decision().unwrap().prompt.source.as_deref(),
                    Some(SECURITY.number)
                );
                assert_eq!(
                    answer(&mut engine, &registry, Answer::Bool(true)),
                    StepResult::Idle
                )
            } else {
                assert_eq!(result, StepResult::Idle)
            }
            assert_cost(&engine, controller, if face_up { 8 } else { 7 });
            assert_eq!(
                engine.committed().players[controller].battle[0]
                    .stack()
                    .len(),
                2
            );
            assert_eq!(engine.committed().players[controller].deck.len(), 7);
        }
    }
}
#[test]
fn identical_security_copies_have_independent_once_per_turn_uses() {
    let registry = registry();
    for controller in [0, 1] {
        let mut engine = Engine::new(board(controller, &SECURITY, 2), &registry);
        assert_eq!(evolve(&mut engine, &registry, 1), StepResult::AwaitDecision);
        let selected = pick_reaction(&engine, &SECURITY);
        assert_eq!(
            answer(&mut engine, &registry, selected),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Bool(true)),
            StepResult::Idle
        );
        assert_cost(&engine, controller, 9);
        assert_eq!(evolve(&mut engine, &registry, 2), StepResult::Idle);
        assert_cost(&engine, controller, 6);
        assert_eq!(engine.committed().players[controller].security.len(), 2);
    }
}
#[test]
fn declining_does_not_spend_the_security_copy_or_its_allowance() {
    let registry = registry();
    for controller in [0, 1] {
        let mut engine = Engine::new(board(controller, &SECURITY, 1), &registry);
        assert_eq!(evolve(&mut engine, &registry, 1), StepResult::AwaitDecision);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Bool(false)),
            StepResult::Idle
        );
        assert_cost(&engine, controller, 7);
        assert_eq!(evolve(&mut engine, &registry, 2), StepResult::AwaitDecision);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Bool(true)),
            StepResult::Idle
        );
        assert_cost(&engine, controller, 5);
        assert_eq!(evolve(&mut engine, &registry, 3), StepResult::Idle);
        assert_cost(&engine, controller, 2);
    }
}
#[test]
fn each_security_cost_uses_its_own_copy_after_the_remaining_copy_shifts() {
    let registry = registry();
    for controller in [0, 1] {
        let mut engine = Engine::new(board(controller, &SELF_PAY, 2), &registry);
        assert_eq!(evolve(&mut engine, &registry, 1), StepResult::AwaitDecision);
        let original = engine.game().players[controller]
            .security
            .iter()
            .map(|card| card.card.identity)
            .collect::<Vec<_>>();
        let selected = pick_reaction(&engine, &SELF_PAY);
        assert_eq!(
            answer(&mut engine, &registry, selected),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.game().players[controller]
                .trash
                .last()
                .unwrap()
                .identity
                .cid,
            original[0].cid
        );
        assert_eq!(
            engine.game().players[controller].security[0].card.identity,
            original[1]
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Bool(true)),
            StepResult::Idle
        );
        assert_cost(&engine, controller, 9);
        assert_eq!(
            engine.committed().players[controller]
                .trash
                .last()
                .unwrap()
                .identity
                .cid,
            original[1].cid
        );
        assert!(engine.committed().players[controller].security.is_empty());
        assert_eq!(evolve(&mut engine, &registry, 2), StepResult::Idle);
        assert_cost(&engine, controller, 6);
    }
}
#[test]
fn an_earlier_field_reaction_skips_the_departed_copy_and_keeps_the_reindexed_copy() {
    let registry = registry();
    for controller in [0, 1] {
        let mut game = board(controller, &SECURITY, 2);
        game.players[controller]
            .battle
            .push(Instance::new(8, vec![SHIFT.number.into()]));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(evolve(&mut engine, &registry, 1), StepResult::AwaitDecision);
        let original = engine.game().players[controller]
            .security
            .iter()
            .map(|card| card.card.identity)
            .collect::<Vec<_>>();
        let selected = pick_reaction(&engine, &SHIFT);
        assert_eq!(
            answer(&mut engine, &registry, selected),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.game().players[controller].security[0].card.identity,
            original[1]
        );
        assert_eq!(
            engine.game().players[controller].trash[1].identity.cid,
            original[0].cid
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Bool(true)),
            StepResult::Idle
        );
        assert_cost(&engine, controller, 8);
        assert_eq!(evolve(&mut engine, &registry, 2), StepResult::Idle);
        assert_cost(&engine, controller, 5);
    }
}
#[test]
fn an_earlier_field_reaction_cannot_reactivate_the_same_copy_after_departure_and_return() {
    let registry = registry();
    for controller in [0, 1] {
        let mut game = board(controller, &SECURITY, 1);
        game.players[controller]
            .battle
            .push(Instance::new(8, vec![RETURN.number.into()]));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(evolve(&mut engine, &registry, 1), StepResult::AwaitDecision);
        let original = engine.game().players[controller].security[0].card.identity;
        let selected = pick_reaction(&engine, &RETURN);
        assert_eq!(answer(&mut engine, &registry, selected), StepResult::Idle);
        assert_cost(&engine, controller, 7);
        let returned = &engine.committed().players[controller].security[0];
        assert!(returned.faceup);
        assert_eq!(returned.card.identity.cid, original.cid);
        assert_ne!(returned.card.identity, original);
        assert_eq!(evolve(&mut engine, &registry, 2), StepResult::AwaitDecision);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Bool(true)),
            StepResult::Idle
        );
        assert_cost(&engine, controller, 5);
    }
}
#[test]
fn field_and_security_reducers_share_order_decline_and_reduction_lock() {
    let registry = registry();
    for controller in [0, 1] {
        for decline_all in [false, true] {
            let mut game = board(controller, &SECURITY, 1);
            game.players[controller]
                .battle
                .push(Instance::new(8, vec![FIELD.number.into()]));
            let mut engine = Engine::new(game, &registry);
            assert_eq!(evolve(&mut engine, &registry, 1), StepResult::AwaitDecision);
            let selected = if decline_all {
                let DecisionKind::ChooseReaction { options } =
                    engine.decision().unwrap().kind.selection_kind()
                else {
                    panic!("combined reaction order")
                };
                Answer::Number(options.len() as i32)
            } else {
                pick_reaction(&engine, &SECURITY)
            };
            let result = answer(&mut engine, &registry, selected);
            if decline_all {
                assert_eq!(result, StepResult::Idle)
            } else {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(
                    answer(&mut engine, &registry, Answer::Bool(true)),
                    StepResult::Idle
                )
            }
            assert_cost(&engine, controller, if decline_all { 7 } else { 9 });
        }
    }
    for controller in [0, 1] {
        let mut game = board(controller, &SELF_PAY, 1);
        game.players[1 - controller]
            .battle
            .push(Instance::new(8, vec![LOCK.number.into()]));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(evolve(&mut engine, &registry, 1), StepResult::AwaitDecision);
        assert_eq!(
            answer(&mut engine, &registry, Answer::Bool(true)),
            StepResult::Idle
        );
        assert_cost(&engine, controller, 7);
        assert!(engine.committed().players[controller].security.is_empty());
        assert_eq!(
            engine.committed().players[controller]
                .trash
                .last()
                .unwrap()
                .as_str(),
            SELF_PAY.number
        );
    }
}
#[test]
fn effect_dna_and_tamer_routes_keep_the_same_window_and_payment_contract() {
    let registry = registry();
    for controller in [0, 1] {
        for (mode, expected) in [(0, 8), (1, 8), (2, 6), (3, 10)] {
            let mut game = board(controller, &SECURITY, 1);
            game.players[controller]
                .battle
                .push(Instance::new(9, vec![EFFECT.number.into()]));
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 })),
                StepResult::AwaitDecision
            );
            assert_eq!(
                answer(&mut engine, &registry, Answer::Number(mode)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                answer(&mut engine, &registry, Answer::Bool(true)),
                StepResult::Idle
            );
            assert_cost(&engine, controller, expected);
            assert_eq!(
                engine.committed().players[controller].battle[0]
                    .stack()
                    .len(),
                2
            );
        }
        let mut engine = Engine::new(board(controller, &SECURITY, 1), &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::DnaDigivolve {
                    player: controller,
                    hand_idx: 0,
                    sources: [1, 2]
                })
            ),
            StepResult::AwaitDecision
        );
        let result = answer(&mut engine, &registry, Answer::Bool(true));
        assert_eq!(
            finish_order(&mut engine, &registry, result),
            StepResult::Idle
        );
        assert_cost(&engine, controller, 8);
        for (into, treated) in [(&TAMER_INTO, false), (&TREATED_INTO, true)] {
            let mut game = board(controller, &SECURITY, 1);
            game.players[controller].battle[0] = Instance::new(1, vec![TAMER.number.into()]);
            game.players[controller].hand = vec![into.number.into()];
            let mut engine = Engine::new(game, &registry);
            let result = evolve(&mut engine, &registry, 1);
            if treated {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(
                    answer(&mut engine, &registry, Answer::Bool(true)),
                    StepResult::Idle
                )
            } else {
                assert_eq!(result, StepResult::Idle)
            }
            assert_cost(&engine, controller, if treated { 8 } else { 7 });
        }
    }
}
#[test]
fn inactive_turn_breeding_and_lost_requirements_do_not_get_a_security_discount() {
    let registry = registry();
    for controller in [0, 1] {
        let mut game = board(controller, &SECURITY, 1);
        game.players[controller].breeding = vec![game.players[controller].battle.remove(0)];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(evolve(&mut engine, &registry, 1), StepResult::Idle);
        assert_cost(&engine, controller, 7);
        let mut game = board(controller, &SECURITY, 1);
        game.turn = 1 - controller;
        game.memory = 0;
        game.players[1 - controller]
            .battle
            .push(Instance::new(9, vec![EFFECT.number.into()]));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 })),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Number(4)),
            StepResult::Idle
        );
        assert_cost(&engine, controller, -3);
        for effect in [false, true] {
            let mut game = board(controller, &INVALIDATE, 1);
            if effect {
                game.players[controller]
                    .battle
                    .push(Instance::new(9, vec![EFFECT.number.into()]));
            }
            let mut engine = Engine::new(game, &registry);
            if effect {
                assert_eq!(
                    input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 })),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    answer(&mut engine, &registry, Answer::Number(0)),
                    StepResult::AwaitDecision
                )
            } else {
                assert_eq!(evolve(&mut engine, &registry, 1), StepResult::AwaitDecision)
            }
            let incoming = engine.committed().players[controller]
                .hand
                .iter()
                .map(|card| card.identity.cid)
                .collect::<Vec<_>>();
            assert_eq!(
                answer(&mut engine, &registry, Answer::Bool(true)),
                StepResult::Idle
            );
            assert_cost(&engine, controller, 10);
            assert_eq!(
                engine.committed().players[controller].battle[0]
                    .stack()
                    .len(),
                1
            );
            assert_eq!(
                engine.committed().players[controller]
                    .hand
                    .iter()
                    .map(|card| card.identity.cid)
                    .collect::<Vec<_>>(),
                incoming
            );
            assert_eq!(engine.committed().players[controller].deck.len(), 8);
        }
    }
}
