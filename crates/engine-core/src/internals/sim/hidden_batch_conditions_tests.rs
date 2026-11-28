//! Real-card integration cases and explicitly synthetic batch mechanism controls.
use super::*;

fn real_game(card: &str, base: &str, security: &[&str], takumi: bool) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 10;
    game.turn_count = 3;
    game.next_iid = 10;
    game.players[0].hand = vec![card.into()];
    game.players[0]
        .battle
        .push(Instance::new(1, vec![base.into()]));
    if takumi {
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["BT5-091".into()]));
    }
    game.players[0].security = security
        .iter()
        .map(|c| SecCard::down((*c).into()))
        .collect();
    game.players[0].deck = (["ST1-02", "ST1-03", "ST1-04"].map(String::from).to_vec())
        .into_iter()
        .map(Into::into)
        .collect();
    game.players[1].deck = vec!["ST1-02".into(); 4];
    game.players[1].security = vec![SecCard::down("ST1-02".into()); 2];
    game
}
fn evolve(engine: &mut Engine) {
    let action = Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    };
    assert!(
        crate::legal_actions(engine.game(), &Registry::new(crate::cards::all_cards()))
            .expect("board query settles")
            .contains(&action)
    );
    assert_eq!(engine.act(action), StepResult::AwaitDecision);
}
fn pending_len(engine: &Engine) -> usize {
    match engine.decision().unwrap().kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { options } => options.len(),
        other => panic!("expected pending ordering, got {other:?}"),
    }
}
fn choose_pending(engine: &mut Engine, card: &str) -> StepResult {
    let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind else {
        panic!("pending picker")
    };
    let index = options
        .iter()
        .position(|option| option.card == card)
        .unwrap();
    engine.answer_choice(Answer::Number(index as i32))
}

#[test]
fn batch_real_bt6_skip_preserves_order_and_mandatory_delete() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut game = real_game("BT6-017", "ST1-08", &["ST3-05", "ST1-02"], true);
    game.players[0].hand.push("BT6-095".into());
    game.players[1].battle = vec![
        Instance::new(3, vec!["ST1-03".into()]),
        Instance::new(4, vec!["ST1-04".into()]),
    ];
    let mut engine = Engine::new(game, &registry);
    evolve(&mut engine);
    let n = pending_len(&engine);
    assert_eq!(n, 2);
    assert_eq!(
        engine.answer_choice(Answer::Number(n as i32 + 1)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        pending_len(&engine),
        2,
        "decline does not choose resolution order"
    );
    let prompt = serde_json::to_value(&engine.decision().unwrap().prompt).unwrap();
    assert_eq!(
        prompt["pending_skip"],
        serde_json::json!({"active":true,"can_skip":false})
    );
    assert_eq!(
        choose_pending(&mut engine, "BT6-017"),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        engine.decision().unwrap().kind,
        DecisionKind::ChooseDigimon { min: 1, .. }
    ));
    assert_eq!(
        engine.answer_choice(Answer::Iids(vec![3])),
        StepResult::Idle
    );
    assert!(
        engine.game().players[0]
            .hand
            .iter()
            .any(|card| card == "BT6-095")
    );
    assert!(
        !engine.game().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .unwrap()
            .suspended
    );
    assert_eq!(engine.game().players[1].battle.len(), 1);
}

#[test]
fn batch_real_bt18_private_view_revokes_remaining_takumi_decline() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut engine = Engine::new(
        real_game("BT18-037", "ST3-04", &["BT18-037", "ST1-02"], true),
        &registry,
    );
    evolve(&mut engine);
    let n = pending_len(&engine);
    assert_eq!(
        engine.answer_choice(Answer::Number(n as i32 + 1)),
        StepResult::AwaitDecision
    );
    assert_eq!(pending_len(&engine), 2);
    assert_eq!(
        choose_pending(&mut engine, "BT18-037"),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        engine.decision().unwrap().kind,
        DecisionKind::ChooseCards { min: 0, max: 1, .. }
    ));
    let prompt = serde_json::to_value(&engine.decision().unwrap().prompt).unwrap();
    assert_eq!(prompt["inspection"]["cards"].as_array().unwrap().len(), 2);
    assert_eq!(
        engine.decision().unwrap().prompt.timing,
        Some(EffectTiming::OnDigivolve)
    );
    assert_eq!(engine.decision().unwrap().prompt.source_iid, Some(1));
    assert_eq!(engine.decision().unwrap().prompt.inherited_from, None);
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.decision().unwrap().kind.selection_kind(),
        &DecisionKind::Confirm
    );
    assert_eq!(
        engine.decision().unwrap().prompt.source.as_deref(),
        Some("BT5-091")
    );
    assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
}

#[test]
fn search_real_bt11_miss_still_offers_view_then_acknowledgement() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut engine = Engine::new(
        real_game("BT11-042", "ST3-06", &["ST1-02"], false),
        &registry,
    );
    evolve(&mut engine);
    assert_eq!(engine.decision().unwrap().kind, DecisionKind::YesNo);
    assert_eq!(
        engine.answer_choice(Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert!(
        matches!(&engine.decision().unwrap().kind, DecisionKind::ChooseCards {options, min:0,max:0,..} if options.is_empty())
    );
    let prompt = serde_json::to_value(&engine.decision().unwrap().prompt).unwrap();
    assert_eq!(prompt["inspection"]["cards"].as_array().unwrap().len(), 1);
    assert_eq!(
        engine.decision().unwrap().prompt.timing,
        Some(EffectTiming::OnDigivolve)
    );
    assert_eq!(engine.decision().unwrap().prompt.source_iid, Some(1));
    assert_eq!(engine.decision().unwrap().prompt.inherited_from, None);
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![])),
        StepResult::Idle
    );
    assert_eq!(engine.game().players[0].security.len(), 1);
    assert_eq!(
        engine.game().players[0].deck.len(),
        2,
        "only the digivolution bonus draw"
    );
}

// Synthetic bodies isolate independent optional questions after real mandatory work.
static OPTIONAL: PromptRef = PromptRef::new("Optional step?", "任意？", "可選處理？", "可选处理？");
const SYNTH: CardDef = CardDef {
    number: "T-473-BATCH",
    name: "Synthetic batch",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    ..CardDef::EMPTY
};
const REACT: Effect = Effect::new(
    When::WhenTamerPlayed,
    EffectBox {
        turn: TurnScope::Unmarked,
        active_at: EffectLocation::Top,
        uses_per_turn: 0,
        condition: None,
        run: |_| Ok(crate::OutcomeData::Nothing),
    },
);
static TRIGGER: CardDef = CardDef {
    number: "T-473-TRIGGER",
    card_type: CardType::Tamer,
    play_cost: CardNumber::new(0),
    ..SYNTH
};
static SIBLING: CardDef = CardDef {
    number: "T-473-SIBLING",
    effects: &[Effect::new(
        (REACT).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            run: |ctx| {
                if ctx.activation_gate(&OPTIONAL)? {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 20,
                        },
                    ]))
                } else {
                    Ok(crate::OutcomeData::Nothing)
                }
            },
            ..(REACT).definition()
        },
    )],
    ..SYNTH
};
fn synthetic_game() -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 5;
    game.next_iid = 10;
    game.players[0].hand.push(TRIGGER.number.into());
    game.players[0].battle = vec![
        Instance::new(1, vec![SYNTH.number.into()]),
        Instance::new(2, vec![SIBLING.number.into()]),
    ];
    game
}
fn skip_and_choose_synthetic(engine: &mut Engine) -> StepResult {
    assert_eq!(
        engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(pending_len(engine), 2);
    assert_eq!(
        engine.answer_choice(Answer::Number(3)),
        StepResult::AwaitDecision
    );
    assert_eq!(pending_len(engine), 2);
    choose_pending(engine, SYNTH.number)
}

#[test]
fn batch_synthetic_then_declines_independent_tail_after_mandatory_work() {
    static THEN: CardDef = CardDef {
        effects: &[Effect::new(
            (REACT).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |_| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        }],
                        |ctx, _| {
                            let first = ctx.pick_yesno_prompt(&OPTIONAL)?;
                            let second = ctx.pick_yesno_prompt(&OPTIONAL)?;
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: 0,
                                    delta: if first || second { 10 } else { 2 },
                                },
                            ]))
                        },
                    ))
                },
                ..(REACT).definition()
            },
        )],
        ..SYNTH
    };
    let registry = Registry::new(vec![&THEN, &SIBLING, &TRIGGER]);
    let mut engine = Engine::new(synthetic_game(), &registry);
    assert_eq!(skip_and_choose_synthetic(&mut engine), StepResult::Idle);
    assert_eq!(
        engine.game().memory,
        8,
        "both mandatory gains remain; all three optional parts decline"
    );
}

#[test]
fn batch_synthetic_paid_tail_inherits_sequence_authority() {
    static PAID: CardDef = CardDef {
        effects: &[Effect::new(
            (REACT).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |ctx| {
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(1),
                        }],
                        |ctx, _| {
                            if ctx.pick_yesno_prompt(&OPTIONAL)? {
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::GainMemory {
                                        player: 0,
                                        delta: 10,
                                    },
                                ]))
                            } else {
                                Ok(crate::OutcomeData::Nothing)
                            }
                        },
                    ))
                },
                ..(REACT).definition()
            },
        )],
        ..SYNTH
    };
    let registry = Registry::new(vec![&PAID, &SIBLING, &TRIGGER]);
    let mut engine = Engine::new(synthetic_game(), &registry);
    assert_eq!(skip_and_choose_synthetic(&mut engine), StepResult::Idle);
    assert_eq!(engine.game().memory, 5);
    assert!(
        engine.game().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap()
            .suspended
    );
}

#[test]
fn batch_synthetic_cross_seat_optional_still_asks() {
    static FOREIGN: CardDef = CardDef {
        effects: &[Effect::new(
            (REACT).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |ctx| {
                    let own = ctx.pick_yesno_prompt(&OPTIONAL)?;
                    let foreign = ctx.pick_yesno_for_prompt(1, &OPTIONAL)?;
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: if own {
                                10
                            } else if foreign {
                                2
                            } else {
                                1
                            },
                        },
                    ]))
                },
                ..(REACT).definition()
            },
        )],
        ..SYNTH
    };
    let registry = Registry::new(vec![&FOREIGN, &SIBLING, &TRIGGER]);
    let mut engine = Engine::new(synthetic_game(), &registry);
    assert_eq!(
        skip_and_choose_synthetic(&mut engine),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.decision().unwrap().chooser, 1);
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(engine.game().memory, 7);
}

#[test]
fn batch_synthetic_restore_and_repeated_skip_preserve_ordering() {
    static OTHER: CardDef = CardDef {
        effects: SIBLING.effects,
        ..SYNTH
    };
    let registry = Registry::new(vec![&OTHER, &SIBLING, &TRIGGER]);
    let mut engine = Engine::new(synthetic_game(), &registry);
    assert_eq!(
        engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.answer_choice(Answer::Number(3)),
        StepResult::AwaitDecision
    );
    let snapshot = engine.snapshot();
    let serialized = serde_json::to_string(&snapshot).unwrap();
    let mut restored = Engine::restore(serde_json::from_str(&serialized).unwrap(), &registry);
    assert_eq!(restored.decision(), engine.decision());
    assert_eq!(
        restored.answer_choice(Answer::Number(3)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        restored.snapshot().answers,
        snapshot.answers,
        "repeated skip is rejected, not appended as a no-op"
    );
    assert_eq!(pending_len(&restored), 2);
    assert_eq!(restored.answer_choice(Answer::Number(2)), StepResult::Idle);
    assert_eq!(
        restored.game().memory,
        5,
        "default order must preserve the prior decline"
    );
}

#[test]
fn batch_real_bt17_independent_optional_parts_skip_together() {
    // The killer and second batch member are synthetic; BT17-028's Q2776 body is real.
    static KILL: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
                ..(REACT).definition()
            },
        )],
        ..SYNTH
    };
    static OTHER: CardDef = CardDef {
        effects: &[Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                run: SIBLING.effects[0].definition().run,
                ..(REACT).definition()
            },
        )],
        number: SIBLING.number,
        ..SYNTH
    };
    let mut cards = crate::cards::all_cards();
    cards.extend([&KILL, &OTHER]);
    let registry = Registry::new(cards);
    let mut game = synthetic_game();
    game.players[0].hand = vec!["ST1-12".into()];
    game.players[0].trash = vec!["ST1-12".into()];
    game.players[0]
        .battle
        .push(Instance::new(10, vec!["BT17-028".into()]));
    game.next_iid = 20;
    let mut engine = Engine::new(game.clone(), &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let n = pending_len(&engine);
    assert_eq!(
        engine.answer_choice(Answer::Number(n as i32 + 1)),
        StepResult::AwaitDecision
    );
    assert_eq!(choose_pending(&mut engine, "BT17-028"), StepResult::Idle);
    assert_eq!(engine.game().players[0].hand, vec!["ST1-12".to_string()]);
    assert_eq!(engine.game().players[0].battle.len(), 2);
    assert!(
        engine.game().players[0]
            .trash
            .iter()
            .any(|card| card == "ST1-12")
    );
    assert_eq!(engine.game().memory, 5);

    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose_pending(&mut engine, "BT17-028"),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![])),
        StepResult::AwaitDecision
    );
    assert!(
        matches!(
            engine.decision().unwrap().kind,
            DecisionKind::ChooseCards { min: 0, .. }
        ),
        "Q2776: decline returning, still choose whether to play"
    );
    assert!(matches!(
        engine.decision().unwrap().kind,
        DecisionKind::ChooseCards { .. }
    ));
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
    assert!(engine.game().players[0].hand.is_empty());
    assert_eq!(engine.game().players[0].battle.len(), 3);
}

/// Synthetic move/disclosure control: a new batch is declined AFTER the public reveal.
/// A known card returning to a private zone must retain knowledge, including duplicate copies.
#[test]
fn known_public_route_then_new_skip_draw_only_revokes_on_unknown_copy() {
    let registry = crate::card_registry();
    let mut game = Game::new();
    game.players[0].deck = vec!["ST1-03".into(), "ST1-03".into()];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    let batch = RevealBatch::new(sim.begin_owned_deck_reveal(0, 1).unwrap());
    sim.return_owned_revealed(batch, &[DeckOffset(0)], None, 0, None)
        .unwrap();
    let scope = DecisionScope::pending(0, 91);
    sim.decisions.cover(0, &[91, 92]);
    sim.op_draw(0, 1, None, 0).unwrap();
    assert!(
        sim.decisions.covers(scope, 0),
        "drawing the just-revealed top copy must retain the new decline"
    );
    sim.op_draw(0, 1, None, 0).unwrap();
    assert!(
        !sim.decisions.covers(scope, 0),
        "the distinct unrevealed copy acquires new information"
    );
    assert!(
        !sim.decisions.covers(DecisionScope::pending(0, 92), 0),
        "new information revokes all remaining covered sequences for the recipient"
    );
}

/// Synthetic recipient controls through real movement operations, not display metadata.
#[test]
fn information_draw_recovery_mill_and_empty_move_are_distinct() {
    let registry = crate::card_registry();
    for operation in 0..4 {
        let mut game = Game::new();
        game.players[0].deck = vec!["ST1-03".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.decisions.cover(0, &[11, 12]);
        sim.decisions.cover(1, &[21]);
        match operation {
            0 => {
                sim.op_draw(0, 1, None, 0).unwrap();
            }
            1 => {
                sim.op_to_security_from_deck(0, 1, None, 0, 0).unwrap();
            }
            2 => {
                sim.op_trash_top_deck(0, 1, None, 0, 0).unwrap();
            }
            _ => {
                sim.op_draw(0, 0, None, 0).unwrap();
                sim.op_move_to_hand(0, CardZone::Deck, vec![9], None, 0, 0)
                    .unwrap();
            }
        }
        assert_eq!(
            sim.decisions.covers(DecisionScope::pending(0, 11), 0),
            operation == 1 || operation == 3,
            "recipient, operation {operation}"
        );
        assert_eq!(
            sim.decisions.covers(DecisionScope::pending(0, 12), 0),
            operation == 1 || operation == 3,
            "all covered, operation {operation}"
        );
        assert_eq!(
            sim.decisions.covers(DecisionScope::pending(1, 21), 1),
            operation != 2,
            "opponent, operation {operation}"
        );
    }
}

#[test]
fn private_security_to_hand_then_discard_is_new_only_to_opponent() {
    let registry = crate::card_registry();
    let mut game = Game::new();
    game.players[0].security = vec![SecCard::down("ST1-03".into())];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.op_move_to_hand(0, CardZone::Security, vec![0], None, 0, 0)
        .unwrap();
    sim.decisions.cover(0, &[11]);
    sim.decisions.cover(1, &[21]);
    sim.op_trash_from_hand(0, vec![0], 0).unwrap();
    assert!(sim.decisions.covers(DecisionScope::pending(0, 11), 0));
    assert!(!sim.decisions.covers(DecisionScope::pending(1, 21), 1));
}

#[test]
fn public_return_to_hand_then_discard_preserves_both_new_declines() {
    let registry = crate::card_registry();
    let mut game = Game::new();
    game.players[0].deck = vec!["ST1-03".into()];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    let batch = RevealBatch::new(sim.begin_owned_deck_reveal(0, 1).unwrap());
    sim.return_owned_revealed(batch, &[DeckOffset(0)], None, 0, None)
        .unwrap();
    sim.op_draw(0, 1, None, 0).unwrap();
    sim.decisions.cover(0, &[11]);
    sim.decisions.cover(1, &[21]);
    sim.op_trash_from_hand(0, vec![0], 0).unwrap();
    assert!(sim.decisions.covers(DecisionScope::pending(0, 11), 0));
    assert!(sim.decisions.covers(DecisionScope::pending(1, 21), 1));
}

#[test]
fn batch_synthetic_op_attack_inherits_decline_scope() {
    static ATTACK: CardDef = CardDef {
        effects: &[Effect::new(
            (REACT).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::EndOfTurnAttack {
                            attacker: ctx.self_iid.clone().expect("field source"),
                            suspend: true,
                        },
                    ]))
                },
                ..(REACT).definition()
            },
        )],
        ..SYNTH
    };
    let registry = Registry::new(vec![&ATTACK, &SIBLING, &TRIGGER]);
    let mut engine = Engine::new(synthetic_game(), &registry);
    assert_eq!(skip_and_choose_synthetic(&mut engine), StepResult::Idle);
    assert_eq!(
        engine.game().winner(),
        None,
        "a declined attack must not attack an unguarded player"
    );
    assert!(!engine.game().players[0].battle[0].suspended);
}

/// Synthetic Ctx capability cases: disclosure precedes filtering and optional autoanswers.
#[test]
fn ctx_private_zone_helpers_deliver_before_empty_or_declined_pick() {
    let registry = crate::card_registry();
    for helper in 0..3 {
        for chooser in 0..2 {
            let mut game = Game::new();
            game.players[0].security = vec![SecCard::down("ST1-03".into())];
            let decisions = DecisionState::default();
            decisions.cover(0, &[11]);
            decisions.cover(1, &[21]);
            let ctx = Ctx::new(
                &game,
                &registry,
                None,
                Some("T-473".into()),
                0,
                crate::LiveEvent::TurnEnded,
                When::Main,
                None,
                None,
                None,
                &[],
                0,
            )
            .with_decisions(
                &decisions,
                DecisionScope::pending(chooser, if chooser == 0 { 11 } else { 21 }),
            );
            let result = match helper {
                0 => ctx.pick_zone_cards_for(
                    chooser,
                    0,
                    CardZone::Security,
                    CardFilter::any()
                        .any_traits(const { &[&crate::TraitRef::test_exact("天使型")] }),
                    0,
                    1,
                ),
                1 => ctx.pick_cards_for(chooser, 0, CardZone::Security, 0, 1),
                _ if chooser == 0 => ctx
                    .pick_zone_card_where_gated(
                        0,
                        CardZone::Security,
                        CardFilter::any(),
                        &[ctx.game.test_reference(1)],
                        |_, _| false,
                        &OPTIONAL,
                        &OPTIONAL,
                        &OPTIONAL,
                    )
                    .map(|v| v.into_iter().map(|(_, ix)| ix).collect()),
                _ => continue,
            };
            if chooser != 0 {
                assert!(
                    result.unwrap().is_empty(),
                    "no other player's private security options"
                );
                assert!(decisions.take_inspections().is_empty());
                assert!(decisions.covers(DecisionScope::pending(chooser, 21), chooser));
                continue;
            }
            let decision = result
                .expect_err("even an all-miss private inspection must be presented")
                .0;
            assert_eq!(decision.chooser, chooser);
            assert!(decision.prompt.revealed.is_empty());
            let inspection = decision.prompt.inspection.expect("private display");
            assert_eq!(inspection.cards[0].card, "ST1-03");
            assert!(
                !decisions.covers(
                    DecisionScope::pending(chooser, if chooser == 0 { 11 } else { 21 }),
                    chooser
                ),
                "actual recipient acquires before the pick"
            );
            let other = 1 - chooser;
            assert!(
                decisions.covers(
                    DecisionScope::pending(other, if other == 0 { 11 } else { 21 }),
                    other
                ),
                "only the recipient acquires"
            );
        }
    }
}

#[test]
fn ctx_known_own_hand_pick_keeps_decline_without_inspection() {
    let registry = crate::card_registry();
    let mut game = Game::new();
    game.players[0].hand = vec!["ST1-03".into()];
    let decisions = DecisionState::default();
    let scope = DecisionScope::pending(0, 11);
    decisions.cover(0, &[11]);
    let ctx = Ctx::new(
        &game,
        &registry,
        None,
        Some("T-473".into()),
        0,
        crate::LiveEvent::TurnEnded,
        When::Main,
        None,
        None,
        None,
        &[],
        0,
    )
    .with_decisions(&decisions, scope);
    assert_eq!(
        ctx.pick_cards_for(0, 0, CardZone::Hand, 0, 1).unwrap(),
        Vec::<usize>::new()
    );
    assert!(decisions.covers(scope, 0));
    assert_eq!(ctx.cursor(), 0);
}

#[test]
fn hidden_attachments_becoming_trash_disclose_only_unknown_recipients() {
    let registry = crate::card_registry();
    for hidden in [false, true] {
        let mut game = Game::new();
        let mut instance = Instance::new(1, vec!["ST1-03".into()]);
        if hidden {
            instance.set_stored_facedown(vec!["ST1-04".into()]);
        }
        game.players[0].battle.push(instance);
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.decisions.cover(0, &[11]);
        sim.decisions.cover(1, &[21]);
        sim.remove_battle_instance(0, 0, PileExit::Disclose)
            .expect("exit");
        assert!(
            sim.decisions.covers(DecisionScope::pending(0, 11), 0),
            "owner knew their stored card"
        );
        assert_eq!(
            sim.decisions.covers(DecisionScope::pending(1, 21), 1),
            !hidden,
            "only a hidden attachment adds information"
        );
    }
}

#[test]
fn play_declaration_from_hand_acquires_for_opponent_before_reactions() {
    let registry = crate::card_registry();
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 10;
    game.players[0].hand = vec!["ST1-03".into()];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.decisions.cover(0, &[11]);
    sim.decisions.cover(1, &[21]);
    sim.play_from_hand(0, 0).expect("simple legal play");
    assert!(sim.decisions.covers(DecisionScope::pending(0, 11), 0));
    assert!(!sim.decisions.covers(DecisionScope::pending(1, 21), 1));
}

/// Synthetic execution seams, using ordinary printed cards for the source stacks.
#[test]
fn digivolution_declaration_discloses_hand_only_to_unknown_opponent() {
    static DNA: CardDef = CardDef {
        number: "T-473-DNA-DECLARATION",
        name: "DNA declaration control",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(3),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(3),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    let printed = crate::card_registry();
    let registry = Registry::new(vec![
        &DNA,
        printed.get("ST1-03").unwrap(),
        printed.get("ST1-04").unwrap(),
        printed.get("ST1-06").unwrap(),
    ]);
    for mode in 0..3 {
        for already_public in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 10;
            game.next_iid = 10;
            game.players[0].battle = vec![
                Instance::new(1, vec!["ST1-03".into()]),
                Instance::new(2, vec!["ST1-04".into()]),
            ];
            game.players[0].hand = vec![if mode == 2 {
                DNA.number.into()
            } else {
                "ST1-06".into()
            }];
            let answers = [Answer::Indices(vec![0, 1])];
            let mut sim = Sim::new(&mut game, &registry, if mode == 2 { &answers } else { &[] });
            if already_public {
                sim.decisions
                    .information
                    .remember(ZoneId::Hand(0), 0, KnownIdentity::PUBLIC);
            }
            sim.decisions.cover(0, &[11]);
            sim.decisions.cover(1, &[21]);
            match mode {
                0 => assert!(sim.digivolve(0, 0, 1, false).unwrap()),
                1 => assert!(
                    sim.effect_digivolve(
                        0,
                        1,
                        ZoneId::Hand(0),
                        0,
                        Payment::Specified(2),
                        &RequirementMode::IGNORE_ALL,
                        LineScope::PrintedRequirements,
                        None,
                        None,
                        0,
                    )
                    .unwrap()
                ),
                _ => assert!(
                    sim.do_dna_digivolve(0, 0, [1, 2], 0, true, None, DecisionScope::default(), 0)
                        .unwrap()
                        .is_some()
                ),
            }
            assert!(
                sim.decisions.covers(DecisionScope::pending(0, 11), 0),
                "owner knew the hand and no card was drawn"
            );
            assert_eq!(
                sim.decisions.covers(DecisionScope::pending(1, 21), 1),
                already_public,
                "declaration mode {mode}"
            );
        }
    }
}

/// Synthetic inherited Op prompt; BT18's actual inherited Draw has no decision of its own.
#[test]
fn op_prompt_preserves_inherited_bt18_origin_on_its_host() {
    let registry = crate::card_registry();
    let mut game = Game::new();
    game.players[0]
        .battle
        .push(Instance::new(7, vec!["BT18-037".into(), "ST3-09".into()]));
    let sim = Sim::new(&mut game, &registry, &[]);
    let mut source = EffectSource::effect("BT18-037", BoxIdx::Effect(1));
    source.inherited = true;
    source.iid = Some(7);
    source.when = Some(When::WhenAttacking);
    let prompt = sim.effect_prompt(Some(source), PickIntent::Choose, &OPTIONAL);
    assert_eq!(prompt.source.as_deref(), Some("ST3-09"));
    assert_eq!(prompt.source_iid, Some(7));
    assert_eq!(prompt.inherited_from.as_deref(), Some("BT18-037"));
    assert_eq!(prompt.timing, Some(EffectTiming::WhenAttacking));
}

/// Synthetic lawful private-view callers; known cards still need the required view step.
#[test]
fn ctx_inspection_keeps_required_multiple_sum_and_gate_shapes() {
    let registry = crate::card_registry();
    for helper in 0..3 {
        for known in [false, true] {
            if known && helper != 0 {
                continue;
            }
            let mut game = Game::new();
            game.players[0].security = vec![
                SecCard::down("ST1-03".into()),
                SecCard::down("ST1-04".into()),
            ];
            let decisions = DecisionState::default();
            if known {
                decisions.disclose(&game, ZoneId::Security(0), &[0, 1], Recipients::Private(0));
            }
            decisions.cover(0, &[11]);
            let ctx = Ctx::new(
                &game,
                &registry,
                None,
                Some("T-473".into()),
                0,
                crate::LiveEvent::TurnEnded,
                When::Main,
                None,
                None,
                None,
                &[],
                0,
            )
            .with_decisions(&decisions, DecisionScope::pending(0, 11));
            let result = match helper {
                0 => ctx.pick_cards_for(0, 0, CardZone::Security, 2, 2),
                1 => ctx.pick_cards_sum_capped_play_cost_prompt(
                    0,
                    CardZone::Security,
                    CardFilter::any(),
                    10,
                    &OPTIONAL,
                ),
                _ => ctx
                    .pick_zone_card_where_gated(
                        0,
                        CardZone::Security,
                        CardFilter::any(),
                        &[ctx.game.test_reference(1)],
                        |_, _| true,
                        &OPTIONAL,
                        &OPTIONAL,
                        &OPTIONAL,
                    )
                    .map(|v| v.into_iter().map(|(_, ix)| ix).collect()),
            };
            let decision = result.expect_err("mandatory private view is delivered even when the identities were already known").0;
            match (helper, &decision.kind) {
                (0, DecisionKind::ChooseCards { min: 2, max: 2, .. })
                | (1, DecisionKind::ChooseCardsSumCapped { cap: 10, .. })
                | (2, DecisionKind::YesNo) => {}
                _ => panic!(
                    "inspection must preserve the original question: {:?}",
                    decision.kind
                ),
            }
            assert_eq!(decision.prompt.inspection.unwrap().cards.len(), 2);
            assert!(decision.prompt.revealed.is_empty());
            assert_eq!(
                decisions.covers(DecisionScope::pending(0, 11), 0),
                known,
                "presenting known cards does not revoke a newer decline"
            );
        }
    }
}

#[test]
fn real_bt10_public_reveal_pairs_stay_equal_until_required_cost_is_paid() {
    let registry = crate::card_registry();
    let mut before_reveal = Vec::new();
    let mut after_reveal = Vec::new();
    for second in ["ST1-03", "ST2-13"] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.players[0].battle = vec![Instance::new(1, vec!["ST1-10".into(), "BT10-086".into()])];
        game.players[0].deck = vec!["ST1-02".into(); 3];
        game.players[1].deck = vec!["ST1-02".into(); 4];
        game.players[1].security =
            vec![SecCard::down("ST1-02".into()), SecCard::down(second.into())];
        game.players[1].battle = vec![Instance::new(2, vec!["ST1-10".into()]).with_suspended(true)];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            engine.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        let gate = engine.decision().unwrap().clone();
        assert!(matches!(
            engine.decision().unwrap().kind.selection_kind(),
            DecisionKind::ChooseCards { min: 1, max: 1, .. }
        ));
        before_reveal.push((
            gate,
            engine.decision().unwrap().clone(),
            serde_json::to_value(engine.events()).unwrap(),
        ));
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let decision = engine.decision().unwrap();
        assert_eq!(decision.chooser, 0);
        assert!(matches!(decision.kind, DecisionKind::ChooseMode { .. }));
        assert!(
            decision.prompt.inspection.is_none(),
            "this reveal is public"
        );
        assert!(
            engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::SecurityRevealedAll { .. }))
        );
        after_reveal.push(decision.clone());
        assert_eq!(engine.answer_choice(Answer::Number(0)), StepResult::Idle);
    }
    assert_eq!(before_reveal[0], before_reveal[1]);
    assert_ne!(after_reveal[0], after_reveal[1]);
}

/// Synthetic once-per-turn A creates C with uncapped B's exact pending key.
#[test]
fn new_same_key_trigger_is_not_covered_and_only_actor_draw_revokes_old_batch() {
    fn spawn(mode: usize) -> RunResult {
        let mut ops = vec![crate::OpData::PlayCardFromZone {
            player: 0,
            zone: Zone::Trash,
            index: 0,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }];
        if mode > 0 {
            ops.push(crate::OpData::Draw {
                player: mode - 1,
                n: 1,
            });
        }
        Ok(crate::OutcomeData::then_sequence(ops, |ctx, _| {
            let accepted = ctx.pick_yesno_prompt(&OPTIONAL)?;
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::GainMemory {
                    player: 0,
                    delta: if accepted { 1 } else { 0 },
                },
            ]))
        }))
    }
    const PUBLIC: CardDef = CardDef {
        effects: &[Effect::new(
            (REACT).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 1,
                run: |_| spawn(0),
                ..(REACT).definition()
            },
        )],
        ..SYNTH
    };
    const OWN: CardDef = CardDef {
        effects: &[Effect::new(
            (REACT).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 1,
                run: |_| spawn(1),
                ..(REACT).definition()
            },
        )],
        ..SYNTH
    };
    const OTHER: CardDef = CardDef {
        effects: &[Effect::new(
            (REACT).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 1,
                run: |_| spawn(2),
                ..(REACT).definition()
            },
        )],
        ..SYNTH
    };
    for (mode, source) in [&PUBLIC, &OWN, &OTHER].into_iter().enumerate() {
        let registry = Registry::new(vec![source, &SIBLING, &TRIGGER]);
        let mut game = synthetic_game();
        game.players[0].trash = vec![TRIGGER.number.into()];
        game.players[0].deck = vec![TRIGGER.number.into(); 2];
        game.players[1].deck = vec![TRIGGER.number.into(); 2];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            skip_and_choose_synthetic(&mut engine),
            StepResult::AwaitDecision
        );
        if mode == 1 {
            assert_eq!(
                engine.decision().unwrap().prompt.source.as_deref(),
                Some(SYNTH.number)
            );
            assert_eq!(
                engine.answer_choice(Answer::Bool(false)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.decision().unwrap().prompt.source.as_deref(),
                Some(SIBLING.number)
            );
            assert_eq!(
                engine.answer_choice(Answer::Bool(false)),
                StepResult::AwaitDecision
            );
        }
        assert_eq!(
            engine.decision().unwrap().prompt.source.as_deref(),
            Some(SIBLING.number)
        );
        assert_eq!(engine.decision().unwrap().kind, DecisionKind::YesNo);
        assert_eq!(
            engine.game().memory,
            5,
            "covered A/B optional work was not performed"
        );
        assert_eq!(
            engine.answer_choice(Answer::Bool(true)),
            StepResult::Idle,
            "only the new C remains, mode {mode}"
        );
        assert_eq!(
            engine.game().memory,
            10,
            "new C performs its gain up to the memory limit"
        );
    }
}

fn information_fixture() -> Game {
    let mut game = Game::new();
    game.players[0].battle = vec![
        Instance::new(1, vec!["BT5-091".into()]),
        Instance::new(2, vec!["ST1-03".into(), "ST1-06".into()]),
    ];
    game.players[1].battle = vec![Instance::new(3, vec!["ST1-03".into()])];
    game
}
fn cover_both(sim: &Sim<'_>) {
    sim.decisions.cover(0, &[11]);
    sim.decisions.cover(1, &[21]);
}
fn assert_covered(sim: &Sim<'_>, seats: [bool; 2]) {
    assert_eq!(
        sim.decisions.covers(DecisionScope::pending(0, 11), 0),
        seats[0],
        "seat 0"
    );
    assert_eq!(
        sim.decisions.covers(DecisionScope::pending(1, 21), 1),
        seats[1],
        "seat 1"
    );
}

/// Synthetic semantic seam: the view already exposes the stored card to its owner.
#[test]
fn deck_to_stored_under_discloses_only_to_owner() {
    let registry = crate::card_registry();
    for known in [false, true] {
        let mut game = information_fixture();
        game.players[0].deck = vec!["ST1-04".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        if known {
            sim.decisions
                .information
                .remember(ZoneId::Deck(0), 0, KnownIdentity::PUBLIC);
        }
        cover_both(&sim);
        assert!(
            sim.op_place_under_tamer_facedown_from_deck_top(
                1,
                0,
                crate::UnderPlacementOriginData::default()
            )
            .unwrap()
        );
        assert_covered(&sim, [known, true]);
        assert_eq!(sim.game.players[0].battle[0].stored_facedown(), ["ST1-04"]);
    }
}

/// Synthetic cross-seat source and host: viewing belongs to the host owner.
#[test]
fn deck_to_facedown_digivolution_discloses_to_host_owner() {
    let registry = crate::card_registry();
    let mut game = information_fixture();
    game.players[0].deck = vec!["ST1-04".into()];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    cover_both(&sim);
    assert!(
        sim.op_place_facedown_as_digivolution(0, 3, FacedownSource::DeckTop, 0, 0, None)
            .unwrap()
    );
    assert_covered(&sim, [true, false]);
    assert_eq!(
        sim.game.players[1].battle[0].facedown_digivolution(),
        ["ST1-04"]
    );
}

#[test]
fn stored_under_trash_discloses_unknown_opponent() {
    let registry = crate::card_registry();
    let mut game = information_fixture();
    game.players[0].battle[0].set_stored_facedown(vec!["ST1-04".into()]);
    let mut sim = Sim::new(&mut game, &registry, &[]);
    cover_both(&sim);
    assert!(
        sim.op_trash_under_tamer_facedown_bottom(1, None, 0)
            .unwrap()
    );
    assert_covered(&sim, [true, false]);
}

#[test]
fn facedown_digivolution_trash_discloses_unknown_opponent() {
    let registry = crate::card_registry();
    let mut game = information_fixture();
    game.players[0].battle[1].set_facedown_digivolution(vec!["ST1-04".into()]);
    let mut sim = Sim::new(&mut game, &registry, &[]);
    cover_both(&sim);
    assert!(
        sim.op_trash_bottom_facedown_digivolution(2, None, 0)
            .unwrap()
    );
    assert_covered(&sim, [true, false]);
}

#[test]
fn direct_security_top_trash_discloses_both_recipients() {
    let registry = crate::card_registry();
    let mut game = information_fixture();
    game.players[0].security = vec![SecCard::down("ST1-04".into())];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    cover_both(&sim);
    sim.op_trash_security_top(0, 1, 0).unwrap();
    assert_covered(&sim, [false, false]);
}

#[test]
fn public_trash_to_security_then_new_skip_flip_keeps_known_identity() {
    let registry = crate::card_registry();
    for top in [false, true] {
        let mut game = information_fixture();
        game.players[0].trash = vec!["ST1-04".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        assert!(
            sim.op_to_security_from_trash(0, 0, top, false, None, 0, 0)
                .unwrap()
        );
        cover_both(&sim);
        assert!(sim.op_flip_security_face_up(0, 0).unwrap());
        assert_covered(&sim, [true, true]);
    }
}

#[test]
fn public_field_to_security_then_new_skip_flip_keeps_known_identity() {
    let registry = crate::card_registry();
    let mut game = information_fixture();
    let mut sim = Sim::new(&mut game, &registry, &[]);
    assert!(sim.op_top_card_to_security(2, None, 0, 0).unwrap());
    cover_both(&sim);
    assert!(sim.op_flip_security_face_up(0, 0).unwrap());
    assert_covered(&sim, [true, true]);
}

#[test]
fn known_placements_then_new_skip_under_trash_keep_both_recipients() {
    let registry = crate::card_registry();
    for route in 0..3 {
        let mut game = information_fixture();
        if route == 1 {
            *game.players[0].battle[1].stack_mut() = vec!["ST1-16".into()];
        }
        game.players[0].hand = vec!["ST1-04".into()];
        game.players[0].trash = vec!["ST1-04".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        match route {
            0 => {
                sim.decisions
                    .information
                    .remember(ZoneId::Hand(0), 0, KnownIdentity::PUBLIC);
                assert!(
                    sim.op_place_under_tamer_facedown_from_hand(
                        1,
                        0,
                        0,
                        crate::UnderPlacementOriginData::default()
                    )
                    .unwrap()
                );
            }
            1 => assert!(
                sim.move_battle_card_under_tamer_facedown(
                    2,
                    1,
                    0,
                    0,
                    crate::UnderPlacementOriginData::default()
                )
                .unwrap()
            ),
            _ => assert!(
                sim.op_place_facedown_as_digivolution(
                    0,
                    2,
                    FacedownSource::Trash {
                        order: PlacementOrder::Choose,
                        indices: vec![0]
                    },
                    0,
                    0,
                    None
                )
                .unwrap()
            ),
        }
        cover_both(&sim);
        if route == 2 {
            assert!(
                sim.op_trash_bottom_facedown_digivolution(2, None, 0)
                    .unwrap()
            );
        } else {
            assert!(
                sim.op_trash_under_tamer_facedown_bottom(1, None, 0)
                    .unwrap()
            );
        }
        assert_covered(&sim, [true, true]);
    }
}

#[test]
fn empty_or_invalid_hidden_under_moves_do_not_acquire() {
    let registry = crate::card_registry();
    let mut game = information_fixture();
    let mut sim = Sim::new(&mut game, &registry, &[]);
    cover_both(&sim);
    assert!(
        !sim.op_place_under_tamer_facedown_from_deck_top(
            1,
            0,
            crate::UnderPlacementOriginData::default()
        )
        .unwrap()
    );
    assert!(
        !sim.op_place_under_tamer_facedown_from_hand(
            1,
            0,
            0,
            crate::UnderPlacementOriginData::default()
        )
        .unwrap()
    );
    assert!(
        !sim.op_place_facedown_as_digivolution(0, 99, FacedownSource::DeckTop, 0, 0, None)
            .unwrap()
    );
    assert!(
        !sim.op_trash_under_tamer_facedown_bottom(1, None, 0)
            .unwrap()
    );
    assert!(
        !sim.op_trash_bottom_facedown_digivolution(2, None, 0)
            .unwrap()
    );
    sim.op_trash_security_top(0, 1, 0).unwrap();
    assert_covered(&sim, [true, true]);
}

#[test]
fn public_under_or_trash_to_deck_then_draw_keeps_both_new_declines() {
    let registry = crate::card_registry();
    for route in 0..4 {
        let mut game = information_fixture();
        game.players[0].trash = vec!["ST1-04".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        match route {
            0 | 1 => {
                sim.return_trash_to_deck_together(
                    vec![(0, vec![0])],
                    route == 1,
                    None,
                    0,
                    PlacementOrder::Choose,
                )
                .unwrap();
            }
            2 => {
                sim.return_digivolution_card_to_hand(2, 0, true, 0).unwrap();
            }
            _ => {
                assert_eq!(
                    sim.return_digivolution_cards_to_deck_bottom(
                        2,
                        vec![0],
                        0,
                        None,
                        0,
                        PlacementOrder::Choose,
                    )
                    .unwrap(),
                    1
                );
            }
        }
        assert_eq!(sim.game.players[0].deck.len(), 1, "route {route}");
        cover_both(&sim);
        sim.op_draw(0, 1, None, 0).unwrap();
        assert_covered(&sim, [true, true]);
    }
}

#[test]
fn public_under_to_hand_then_discard_keeps_both_new_declines() {
    let registry = crate::card_registry();
    for top in [false, true] {
        let mut game = information_fixture();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        if top {
            assert!(
                sim.apply_op(crate::OpData::ReturnTopOfStackToHand { iid: 2 }, None, 0, 0)
                    .unwrap()
                    .took()
            );
        } else {
            sim.return_digivolution_card_to_hand(2, 0, false, 0)
                .unwrap();
        }
        assert_eq!(sim.game.players[0].hand.len(), 1);
        cover_both(&sim);
        sim.op_trash_from_hand(0, vec![0], 0).unwrap();
        assert_covered(&sim, [true, true]);
    }
}

#[test]
fn whole_field_or_under_to_security_retains_public_receipt() {
    let registry = crate::card_registry();
    for whole in [false, true] {
        let mut game = information_fixture();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        if whole {
            assert!(
                sim.op_field_to_security(2, true, false, None, 0, 0)
                    .unwrap()
            );
        } else {
            assert!(
                !sim.place_digivolution_cards_on_security(
                    2,
                    vec![0],
                    false,
                    None,
                    0,
                    0,
                    PlacementOrder::Choose,
                )
                .unwrap()
                .is_empty()
            );
        }
        cover_both(&sim);
        assert!(sim.op_flip_security_face_up(0, 0).unwrap());
        assert_covered(&sim, [true, true]);
    }
}

#[test]
fn hand_to_public_under_discloses_only_unknown_opponent() {
    let registry = crate::card_registry();
    for route in 0..3 {
        let mut game = information_fixture();
        game.players[0].hand = vec!["ST1-04".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        cover_both(&sim);
        match route {
            0 => {
                sim.op_place_under_tamer_from_hand(1, vec![0], 0, None, 0)
                    .unwrap();
            }
            1 => assert!(
                sim.op_place_hand_card_under_as_digivolution(
                    2,
                    0,
                    true,
                    0,
                    0,
                    crate::UnderPlacementOriginData::default()
                )
                .unwrap()
            ),
            _ => assert!(
                sim.op_blind_place_opponent_hand_card_under(
                    2,
                    1,
                    0,
                    crate::UnderPlacementOriginData::default()
                )
                .unwrap()
            ),
        }
        assert!(sim.game.players[0].hand.is_empty());
        assert_covered(&sim, [true, false]);
    }
}

#[test]
fn real_ex10_public_under_revokes_takumi_decline() {
    let registry = crate::card_registry();
    let mut game = real_game("EX10-059", "ST6-13", &[], true);
    game.players[1].battle = vec![
        Instance::new(3, vec!["ST1-03".into()]),
        Instance::new(4, vec!["ST1-04".into()]),
    ];
    game.players[1].hand = vec!["ST2-13".into()];
    let mut engine = Engine::new(game, &registry);
    evolve(&mut engine);
    let n = pending_len(&engine);
    assert_eq!(
        engine.answer_choice(Answer::Number(n as i32 + 1)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose_pending(&mut engine, "EX10-059"),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        engine.decision().unwrap().kind,
        DecisionKind::ChooseDigimon { min: 1, .. }
    ));
    assert_eq!(
        engine.answer_choice(Answer::Iids(vec![3])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.decision().unwrap().prompt.source.as_deref(),
        Some("BT5-091")
    );
    assert_eq!(
        engine.decision().unwrap().kind.selection_kind(),
        &DecisionKind::Confirm
    );
    assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
    assert_eq!(engine.game().players[1].battle[0].stack()[0], "ST2-13");
}

/// Synthetic return trip: equal card numbers must not share a receipt.
#[test]
fn trash_return_receipt_does_not_cover_unknown_duplicate() {
    let registry = crate::card_registry();
    for bottom in [false, true] {
        let mut game = information_fixture();
        game.players[0].deck = vec!["ST1-04".into()];
        game.players[0].trash = vec!["ST1-04".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.return_trash_to_deck_together(
            vec![(0, vec![0])],
            bottom,
            None,
            0,
            PlacementOrder::Choose,
        )
        .unwrap();
        cover_both(&sim);
        sim.op_draw(0, 1, None, 0).unwrap();
        assert_covered(&sim, [!bottom, true]);
        cover_both(&sim);
        sim.op_draw(0, 1, None, 0).unwrap();
        assert_covered(&sim, [bottom, true]);
    }
}

/// Synthetic capability controls; a probe or rejected placement is not a disclosure.
#[test]
fn public_under_known_invalid_immune_and_probe_controls() {
    static SHIELDED: CardDef = CardDef {
        number: "T-473-SHIELDED",
        name: "Shielded host",
        card_type: CardType::Digimon,
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };
    let mut cards = crate::cards::all_cards();
    cards.push(&SHIELDED);
    let registry = Registry::new(cards);
    for mode in 0..6 {
        let mut game = information_fixture();
        game.players[1].hand = vec!["ST2-13".into()];
        if mode == 3 {
            game.players[1].hand.clear();
        }
        if mode == 4 {
            *game.players[1].battle[0].stack_mut() = vec![SHIELDED.number.into()];
        }
        let mut sim = Sim::new(&mut game, &registry, &[]);
        if mode == 0 {
            sim.decisions
                .information
                .remember(ZoneId::Hand(1), 0, KnownIdentity::PUBLIC);
        }
        if mode == 5 {
            sim.probe = Some(ProbeRun::new(0, 0));
            sim.used = 1;
        }
        cover_both(&sim);
        match mode {
            0 => assert!(
                sim.op_blind_place_opponent_hand_card_under(
                    3,
                    0,
                    0,
                    crate::UnderPlacementOriginData::default()
                )
                .unwrap()
            ),
            1 => assert!(
                !sim.op_place_hand_card_under_as_digivolution(
                    3,
                    99,
                    false,
                    0,
                    0,
                    crate::UnderPlacementOriginData::default()
                )
                .unwrap()
            ),
            2 => assert!(
                !sim.op_blind_place_opponent_hand_card_under(
                    99,
                    0,
                    0,
                    crate::UnderPlacementOriginData::default()
                )
                .unwrap()
            ),
            3 => assert!(
                !sim.op_blind_place_opponent_hand_card_under(
                    3,
                    0,
                    0,
                    crate::UnderPlacementOriginData::default()
                )
                .unwrap()
            ),
            4 => {
                sim.apply_sequence(
                    vec![crate::OpData::BlindPlaceOpponentHandCardUnder { host: 3 }],
                    Some(EffectSource::effect("EX10-059", BoxIdx::Effect(0))),
                    0,
                    0,
                )
                .unwrap();
                assert_eq!(sim.game.players[1].hand.len(), 1);
            }
            _ => {
                assert!(
                    sim.op_blind_place_opponent_hand_card_under(
                        3,
                        0,
                        0,
                        crate::UnderPlacementOriginData::default()
                    )
                    .is_err()
                );
                assert_eq!(sim.game.players[1].hand.len(), 1);
                assert!(sim.events.is_empty());
            }
        }
        assert_covered(&sim, [true, true]);
    }
}

/// Synthetic egg routes exercise the same public receipt, including a new skip after return.
#[test]
fn egg_public_moves_disclose_only_unknown_copy() {
    let registry = crate::card_registry();
    for route in 0..3 {
        for known in [false, true] {
            let mut game = information_fixture();
            if known {
                game.players[0].trash = vec!["ST1-01".into()];
            } else {
                game.players[0].egg_deck = vec!["ST1-01".into()];
            }
            let mut sim = Sim::new(&mut game, &registry, &[]);
            if known {
                sim.return_trash_to_deck_together(
                    vec![(0, vec![0])],
                    true,
                    None,
                    0,
                    PlacementOrder::Choose,
                )
                .unwrap();
            }
            cover_both(&sim);
            match route {
                0 => {
                    assert!(sim.try_hatch(0).unwrap().is_some());
                }
                1 => assert!(
                    sim.reveal_egg_deck_top_under_host(
                        2,
                        0,
                        0,
                        crate::UnderPlacementOriginData::default()
                    )
                    .unwrap()
                ),
                _ => assert!(
                    sim.place_egg_deck_top_as_top_digivolution(
                        2,
                        0,
                        0,
                        crate::UnderPlacementOriginData::default()
                    )
                    .unwrap()
                ),
            }
            assert_covered(&sim, [known, known]);
        }
    }
}

/// Synthetic public declaration controls: the non-owner learns only on a legal move.
fn public_hand_declaration(route: u8) {
    static OPTION: CardDef = CardDef {
        number: "T-473-OPTION",
        name: "Public Option",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static LINKER: CardDef = CardDef {
        number: "T-473-LINKER",
        name: "Public Link",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    let mut cards = crate::cards::all_cards();
    cards.extend([&OPTION, &LINKER]);
    let registry = Registry::new(cards);
    for known in [false, true] {
        let mut game = information_fixture();
        game.turn = 1;
        game.phase = Phase::Main;
        game.players[1].hand = vec![if route < 3 {
            OPTION.number.into()
        } else {
            LINKER.number.into()
        }];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        if known {
            sim.decisions
                .information
                .remember(ZoneId::Hand(1), 0, KnownIdentity::PUBLIC);
        }
        cover_both(&sim);
        match route {
            0 => sim.use_option(1, 0).unwrap(),
            1 => assert!(
                sim.use_option_free(
                    1,
                    crate::OptionUseSourceData::Hand(0),
                    Payment::WithoutPaying,
                    false,
                    false,
                    0,
                )
                .unwrap()
            ),
            2 => {
                sim.place_option_from_hand_in_battle(1, 0, 0).unwrap();
            }
            3 => sim.link(1, LinkSource::Hand(0), 3).unwrap(),
            _ => assert!(
                sim.link_card_with_payment(
                    3,
                    crate::LinkCardSourceData::Hand(0),
                    Payment::PrintedCost { discount: 0 },
                    Some(0),
                    0
                )
                .unwrap()
            ),
        }
        assert!(sim.game.players[1].hand.is_empty(), "route {route}");
        assert_covered(&sim, [known, true]);
    }
}
#[test]
fn option_use_delivers_actual_hand_identity() {
    public_hand_declaration(0);
}
#[test]
fn effect_option_use_delivers_actual_hand_identity() {
    public_hand_declaration(1);
}
#[test]
fn option_placement_delivers_actual_hand_identity() {
    public_hand_declaration(2);
}
#[test]
fn link_delivers_actual_hand_identity() {
    public_hand_declaration(3);
}
#[test]
fn effect_link_delivers_actual_hand_identity() {
    public_hand_declaration(4);
}

/// Synthetic effect-driven hatch followed by a tail; the warning must stop before both.
#[test]
fn hatch_probe_stops_before_effect_tail() {
    let registry = crate::card_registry();
    let mut game = information_fixture();
    game.players[0].egg_deck = vec!["ST1-01".into()];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.probe = Some(ProbeRun::new(0, 0));
    sim.used = 1;
    cover_both(&sim);
    assert!(
        sim.apply_sequence(
            vec![
                crate::OpData::HatchDigiEgg { player: 0 },
                crate::OpData::GainMemory {
                    player: 0,
                    delta: 5
                }
            ],
            Some(EffectSource::effect("BT1-089", BoxIdx::Effect(1))),
            0,
            0
        )
        .is_err()
    );
    assert!(sim.game.players[0].breeding.is_empty());
    assert_eq!(sim.game.players[0].egg_deck, vec!["ST1-01"]);
    assert_eq!(sim.game.memory, 0);
    assert!(sim.events.is_empty());
    assert_covered(&sim, [true, true]);
}

/// Synthetic A/B reactions around BT3-099's real security-return handler, not a real-card combo.
fn security_return_batch(index: usize, duplicate: bool, revoked: bool) {
    fn discard(index: usize) -> RunResult {
        Ok(crate::OutcomeData::then_sequence(
            vec![crate::OpData::TrashFromHand {
                player: 1,
                indices: vec![index],
            }],
            |ctx, _| {
                if ctx.pick_yesno_prompt(&OPTIONAL)? {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                } else {
                    Ok(crate::OutcomeData::Nothing)
                }
            },
        ))
    }
    static A0: CardDef = CardDef {
        number: "T-473-RETURN-A0",
        effects: &[Effect::new(
            When::OpponentCardAddedToHand,
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |_| discard(0),
                ..(REACT).definition()
            },
        )],
        ..SYNTH
    };
    static A1: CardDef = CardDef {
        number: "T-473-RETURN-A1",
        effects: &[Effect::new(
            When::OpponentCardAddedToHand,
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |_| discard(1),
                ..(REACT).definition()
            },
        )],
        ..SYNTH
    };
    static B: CardDef = CardDef {
        number: "T-473-RETURN-B",
        effects: &[Effect::new(
            When::OpponentCardAddedToHand,
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |ctx| {
                    if ctx.activation_gate(&OPTIONAL)? {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: 0,
                                delta: 2,
                            },
                        ]))
                    } else {
                        Ok(crate::OutcomeData::Nothing)
                    }
                },
                ..(REACT).definition()
            },
        )],
        ..SYNTH
    };
    let mut cards = crate::cards::all_cards();
    cards.extend([&A0, &A1, &B]);
    let registry = Registry::new(cards);
    let a = if index == 0 { &A0 } else { &A1 };
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 3;
    game.turn_count = 3;
    game.next_iid = 10;
    game.players[0].battle = vec![
        Instance::new(1, vec![a.number.into()]),
        Instance::new(2, vec![B.number.into()]),
    ];
    game.players[1].security = vec![SecCard::down("BT3-099".into())];
    if duplicate {
        game.players[1].hand = vec!["BT3-099".into()];
    }
    let mut engine = Engine::new(game, &registry);
    let attack = Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    };
    assert!(
        crate::legal_actions(engine.game(), &registry)
            .expect("board query settles")
            .contains(&attack)
    );
    assert_eq!(engine.act(attack), StepResult::AwaitDecision);
    assert_eq!(
        pending_len(&engine),
        2,
        "both opponent hand-add reactors were queued"
    );
    assert_eq!(
        engine.game().players[1].hand.len(),
        if duplicate { 2 } else { 1 }
    );
    assert!(engine.game().players[1].security.is_empty());
    assert_eq!(
        engine.answer_choice(Answer::Number(3)),
        StepResult::AwaitDecision
    );
    let result = choose_pending(&mut engine, a.number);
    if revoked {
        assert_eq!(
            result,
            StepResult::AwaitDecision,
            "unknown other copy must revoke A and B"
        );
        assert_eq!(
            engine.decision().unwrap().prompt.source.as_deref(),
            Some(a.number)
        );
        assert_eq!(engine.decision().unwrap().kind, DecisionKind::YesNo);
        assert_eq!(
            engine.answer_choice(Answer::Bool(false)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().prompt.source.as_deref(),
            Some(B.number)
        );
        assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
    } else {
        assert_eq!(
            result,
            StepResult::Idle,
            "discarding the returned known copy preserves both declines"
        );
    }
    assert_eq!(engine.game().memory, 3, "neither optional tail executed");
    assert_eq!(engine.game().players[1].trash, vec!["BT3-099"]);
    assert_eq!(engine.game().players[1].hand.len(), usize::from(duplicate));
}

#[test]
fn security_return_known_singleton_preserves_batch_decline() {
    security_return_batch(0, false, false);
}
#[test]
fn security_return_known_copy_beside_duplicate_preserves_batch_decline() {
    security_return_batch(1, true, false);
}
#[test]
fn security_return_does_not_cover_unknown_duplicate() {
    security_return_batch(0, true, true);
}
