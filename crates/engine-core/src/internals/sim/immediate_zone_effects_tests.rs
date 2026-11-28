use super::digivolve::DigivolveOrigin;
use super::*;

static PICK: PromptRef = PromptRef::new("Continue?", "続けますか？", "繼續？", "继续？");
const BODY: CardDef = CardDef {
    number: "T-NQ",
    name: "T-NQ",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static FILL: CardDef = CardDef {
    number: "T-FILL",
    name: "T-FILL",
    ..BODY
};
const fn effect(when: When, at: ActiveAt, run: fn(&crate::ActivationCtx) -> RunResult) -> Effect {
    Effect::new(
        when,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::test_from_active_at(at),
            uses_per_turn: 1,
            condition: None,
            run,
        },
    )
}
fn gain<I: crate::IdentityFamily>(delta: i32) -> crate::OpData<I> {
    crate::OpData::GainMemory { player: 0, delta }
}
fn ask_gain(ctx: &crate::ActivationCtx) -> RunResult {
    ctx.pick_yesno_prompt(&PICK)?;
    Ok(crate::OutcomeData::Sequence(vec![gain(1)]))
}
fn board() -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.next_iid = 10;
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["T-NQ".into()]));
    g.players[0].hand.push("T-FILL".into());
    g
}
fn probe(
    initial: &Game,
    registry: &Registry,
    call: impl Fn(&mut Sim<'_>) -> Result<(), NeedDecision>,
) -> (Game, Vec<ClientEvent>) {
    let mut actual = initial.clone();
    let mut sim = Sim::new(&mut actual, registry, &[]);
    assert!(call(&mut sim).is_err(), "the real run must ask");
    let scope = sim.asking_read_scope;
    assert!(
        scope.is_some(),
        "actual execution records its question's scope"
    );
    let mut game = initial.clone();
    let answers = [Answer::Bool(true)];
    let mut sim = Sim::new(&mut game, registry, &answers);
    sim.probe = Some(ProbeRun::new(0, 0));
    sim.probe.as_mut().unwrap().asking_read_scope = scope;
    let pause = call(&mut sim).unwrap_err();
    assert_eq!(pause.0.prompt.label.as_ref().unwrap().en, PROBE_EFFECT.en);
    assert!(sim.take_fault().is_none());
    sim.restore_probe_siblings();
    let events = sim.take_events();
    (game, events.to_vec())
}

#[test]
fn main_selects_one_box_and_restores_its_inner_question_in_all_three_zones() {
    static FIELD: CardDef = CardDef {
        effects: &[
            effect(When::Main, ActiveAt::Top, ask_gain),
            effect(When::Main, ActiveAt::Top, |_| {
                Ok(crate::OutcomeData::Sequence(vec![gain(8)]))
            }),
        ],
        ..BODY
    };
    static HAND: CardDef = CardDef {
        effects: &[
            effect(When::Main, ActiveAt::Hand, ask_gain),
            effect(When::Main, ActiveAt::Hand, |_| {
                Ok(crate::OutcomeData::Sequence(vec![gain(8)]))
            }),
        ],
        ..BODY
    };
    static TRASH: CardDef = CardDef {
        effects: &[
            effect(When::Main, ActiveAt::Trash, ask_gain),
            effect(When::Main, ActiveAt::Trash, |_| {
                Ok(crate::OutcomeData::Sequence(vec![gain(8)]))
            }),
        ],
        ..BODY
    };
    for (card, action) in [
        (&FIELD, Action::ActivateMain { iid: 1 }),
        (
            &HAND,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 1,
            },
        ),
        (
            &TRASH,
            Action::ActivateTrashMain {
                player: 0,
                trash_idx: 0,
            },
        ),
    ] {
        let registry = Registry::new(vec![card, &FILL]);
        let mut initial = board();
        initial.players[0].hand.push("T-NQ".into());
        initial.players[0].trash.push("T-NQ".into());
        let mut e = Engine::new(initial, &registry);
        assert_eq!(e.act(action.clone()), StepResult::AwaitDecision);
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        let snapshot = serde_json::from_slice(&serde_json::to_vec(&e.snapshot()).unwrap()).unwrap();
        let mut e = Engine::restore(snapshot, &registry);
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(e.committed().memory, 1, "the other box was not declared");
        assert_eq!(e.act(action), StepResult::Idle);
        assert_eq!(e.committed().memory, 9, "the other box remains available");
    }
}

#[test]
fn replacement_child_keeps_cost_and_use_without_resuming_parent() {
    static REPLACER: CardDef = CardDef {
        effects: &[effect(When::WouldBeDeleted, ActiveAt::Top, |ctx| {
            ctx.pick_yesno_prompt(&PICK)?;
            Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                cost_sequence: vec![crate::OpData::TrashFromHand {
                    player: 0,
                    indices: vec![0],
                }],
                replace: crate::ReplaceData::PreventLeave,
            }))
        })],
        ..BODY
    };
    let registry = Registry::new(vec![&REPLACER, &FILL]);
    let initial = board();
    let call = |s: &mut Sim<'_>| {
        s.apply_sequence(vec![crate::OpData::Delete { iid: 1 }, gain(8)], None, 0, 0)
            .map(|_| ())
    };
    let (preview, events) = probe(&initial, &registry, call);
    assert!(preview.players[0].hand.is_empty());
    assert_eq!(preview.players[0].trash, ["T-FILL"]);
    assert_eq!(preview.players[0].battle.len(), 1);
    assert_eq!(preview.memory, 0);
    assert_eq!(preview.used_counts.values().sum::<u8>(), 1);
    assert!(events.iter().any(|e| matches!(
        e,
        ClientEvent::EffectActivated {
            timing: Some(EffectTiming::Prevent),
            ..
        }
    )));
    let mut live = initial;
    let answers = [Answer::Bool(true)];
    let mut sim = Sim::new(&mut live, &registry, &answers);
    assert!(call(&mut sim).is_ok());
    assert_eq!(sim.game.memory, 8);
}

#[test]
fn leave_observer_child_stops_before_the_actual_deletion() {
    static OBSERVER: CardDef = CardDef {
        effects: &[effect(When::WouldLeaveSelf, ActiveAt::Top, ask_gain)],
        ..BODY
    };
    let registry = Registry::new(vec![&OBSERVER, &FILL]);
    let (preview, _) = probe(&board(), &registry, |s| {
        s.apply_sequence(vec![crate::OpData::Delete { iid: 1 }, gain(8)], None, 0, 0)
            .map(|_| ())
    });
    assert_eq!(preview.memory, 1);
    assert_eq!(
        preview.players[0].battle.len(),
        1,
        "the observer did not cause its parent's deletion"
    );
}

#[test]
fn four_reducer_windows_finish_after_the_cost_and_before_the_parent() {
    static PLAY: CardDef = CardDef {
        effects: &[effect(When::WouldBePlayed, ActiveAt::Top, |ctx| {
            reducer(ctx, crate::ReplaceData::ReducePlayCost(3))
        })],
        ..BODY
    };
    static USE: CardDef = CardDef {
        effects: &[effect(When::WouldBeUsed, ActiveAt::Top, |ctx| {
            reducer(ctx, crate::ReplaceData::ReduceUseCost(3))
        })],
        ..BODY
    };
    static DIGIVOLVE: CardDef = CardDef {
        effects: &[effect(When::WouldDigivolve, ActiveAt::Top, |ctx| {
            reducer(ctx, crate::ReplaceData::ReduceDigivolveCost(3))
        })],
        ..BODY
    };
    static LINK: CardDef = CardDef {
        effects: &[effect(When::WouldLink, ActiveAt::Top, |ctx| {
            reducer(ctx, crate::ReplaceData::ReduceLinkCost(3))
        })],
        ..BODY
    };
    fn reducer(ctx: &Ctx, replace: crate::ReplaceData<crate::CardIdentities>) -> RunResult {
        ctx.pick_yesno_prompt(&PICK)?;
        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
            cost_sequence: vec![crate::OpData::Suspend {
                iid: ctx.game.test_reference(1),
            }],
            replace,
        }))
    }
    for (kind, card) in [&PLAY, &USE, &DIGIVOLVE, &LINK].into_iter().enumerate() {
        let registry = Registry::new(vec![card, &FILL]);
        let call = |s: &mut Sim<'_>| match kind {
            0 => s.poll_would_be_played(0, &"T-FILL".into(), 0),
            1 => s.poll_would_be_used(0, &"T-FILL".into(), CardZone::Hand, 0),
            2 => s.poll_would_digivolve(0, 1, &"T-FILL".into(), DigivolveOrigin::Hand, None, 0),
            _ => s.poll_would_link(1, &"T-FILL".into(), 0),
        };
        let mut initial = board();
        let (preview, events) = probe(&initial, &registry, |s| call(s).map(|_| ()));
        assert!(preview.players[0].battle[0].suspended);
        assert_eq!(preview.used_counts.values().sum::<u8>(), 1);
        assert!(events.iter().any(|e| matches!(
            e,
            ClientEvent::SuspendChanged {
                suspended: true,
                ..
            }
        )));
        let answers = [Answer::Bool(true)];
        let mut sim = Sim::new(&mut initial, &registry, &answers);
        assert_eq!(
            call(&mut sim).unwrap(),
            3,
            "real reducer returns its achieved reduction"
        );
    }
}

fn marker_card(
    when: When,
    card_type: CardType,
    run: fn(&crate::ActivationCtx) -> RunResult,
) -> &'static CardDef {
    let active_at = if when == When::Main && card_type == CardType::Option {
        ActiveAt::Hand
    } else {
        ActiveAt::Top
    };
    let effects = Box::leak(Box::new([
        effect(when, active_at, run),
        effect(when, active_at, |_| {
            Ok(crate::OutcomeData::Sequence(vec![gain(8)]))
        }),
    ]));
    Box::leak(Box::new(CardDef {
        card_type,
        effects,
        ..BODY
    }))
}

fn ask_marker(ctx: &Ctx, ops: Vec<crate::OpData<crate::CardIdentities>>) -> RunResult {
    ctx.pick_yesno_prompt(&PICK)?;
    Ok(crate::OutcomeData::Sequence(ops))
}

#[test]
fn option_immediate_markers_land_with_facts_before_the_next_box() {
    let runs: [fn(&crate::ActivationCtx) -> RunResult; 6] = [
        |ctx| ask_marker(ctx, vec![crate::OpData::PlaceThisOptionInBattle]),
        |ctx| ask_marker(ctx, vec![crate::OpData::PlaceThisCardFaceUpOnSecurity]),
        |ctx| {
            ask_marker(
                ctx,
                vec![crate::OpData::PlaceThisCardFaceUpOnSecurityBottom],
            )
        },
        |ctx| ask_marker(ctx, vec![crate::OpData::PlaceThisCardFaceDownOnSecurity]),
        |ctx| {
            ask_marker(
                ctx,
                vec![crate::OpData::PlaceThisOptionUnderDigimon {
                    host: ctx.game.test_reference(1),
                }],
            )
        },
        |ctx| {
            ask_marker(
                ctx,
                vec![crate::OpData::PlaceThisCardFaceDownOnSecurityBottom],
            )
        },
    ];
    for (kind, run) in runs.into_iter().enumerate() {
        let card = marker_card(When::Main, CardType::Option, run);
        let registry = Registry::new(vec![card, &FILL]);
        let mut initial = board();
        *initial.players[0].battle[0].stack_mut() = vec!["T-FILL".into()];
        initial.players[0].security = vec![SecCard::up("T-FILL".into())];
        let (preview, events) = probe(&initial, &registry, |s| {
            s.use_option_card(
                0,
                "T-NQ".into(),
                false,
                crate::OptionUseFacts::new(CardNumber::new(0)),
            )
        });
        assert_eq!(preview.memory, 0, "the second box is outside this question");
        assert!(!preview.players[0].trash.iter().any(|c| c == "T-NQ"));
        match kind {
            0 => {
                assert_eq!(preview.players[0].battle.len(), 2);
                assert!(events.iter().any(|event| matches!(event,
                    ClientEvent::Played { card, .. } if card.card.as_deref() == Some("T-NQ"))));
            }
            1..=3 | 5 => {
                let security = &preview.players[0].security;
                assert_eq!(security.len(), 2);
                let slot = if kind == 2 || kind == 5 { 0 } else { 1 };
                assert_eq!(security[slot].card, "T-NQ");
                assert_eq!(security[slot].faceup, kind != 3 && kind != 5);
                assert!(events.iter().any(|event| matches!(
                    event,
                    ClientEvent::Moved {
                        to: Zone::Security,
                        ..
                    }
                )));
            }
            4 => {
                assert_eq!(preview.players[0].battle[0].stack(), ["T-NQ", "T-FILL"]);
                assert!(
                    events
                        .iter()
                        .any(|event| matches!(event, ClientEvent::DigivolutionAdded { .. }))
                );
            }
            _ => unreachable!(),
        }
        let answers = [Answer::Bool(true)];
        let mut sim = Sim::new(&mut initial, &registry, &answers);
        assert!(
            sim.use_option_card(
                0,
                "T-NQ".into(),
                false,
                crate::OptionUseFacts::new(CardNumber::new(0))
            )
            .is_ok()
        );
        assert_eq!(sim.game.memory, 8, "real use retains its complete box loop");
    }
}

#[test]
fn security_immediate_and_deferred_markers_stop_at_their_own_box() {
    let runs: [fn(&crate::ActivationCtx) -> RunResult; 5] = [
        |ctx| ask_marker(ctx, vec![crate::OpData::PlaceThisOptionInBattle]),
        |ctx| ask_marker(ctx, vec![crate::OpData::PlayThisSecurityCard]),
        |ctx| ask_marker(ctx, vec![crate::OpData::ReturnThisSecurityCard]),
        |ctx| {
            ask_marker(
                ctx,
                vec![
                    crate::OpData::PlayThisSecurityCardEndOfBattle,
                    crate::OpData::DeleteThisSecurityCardAtEndOfTurn,
                ],
            )
        },
        |ctx| ask_marker(ctx, vec![crate::OpData::DigivolveThisSecurityCard]),
    ];
    for (kind, run) in runs.into_iter().enumerate() {
        let card_type = if kind == 0 {
            CardType::Option
        } else {
            CardType::Digimon
        };
        let card = marker_card(When::Security, card_type, run);
        let registry = Registry::new(vec![card, &FILL]);
        let mut initial = board();
        *initial.players[0].battle[0].stack_mut() = vec!["T-FILL".into()];
        let (preview, events) = probe(&initial, &registry, |s| {
            s.run_security_effect(&("T-NQ").into(), 0, 1, When::Security)
                .map(|_| ())
        });
        assert_eq!(preview.memory, 0);
        assert!(preview.players[0].trash.is_empty());
        assert!(
            preview.pending_eot_deletes.is_empty(),
            "deferred play has no future iid yet"
        );
        match kind {
            0 | 1 => {
                assert_eq!(preview.players[0].battle.len(), 2);
                assert!(events.iter().any(|event| matches!(
                    event,
                    ClientEvent::SecurityCardMoved {
                        to: Zone::BattleArea,
                        ..
                    }
                )));
            }
            2 => {
                assert_eq!(
                    preview.players[0].hand.last().map(|card| card.as_str()),
                    Some("T-NQ")
                );
                assert!(events.iter().any(|event| matches!(
                    event,
                    ClientEvent::SecurityCardMoved { to: Zone::Hand, .. }
                )));
            }
            3 | 4 => {
                assert_eq!(preview.players[0].battle.len(), 1);
                assert_eq!(preview.players[0].battle[0].stack(), ["T-FILL"]);
                assert!(!events.iter().any(|event| matches!(
                    event,
                    ClientEvent::Played { .. } | ClientEvent::SecurityCardMoved { .. }
                )));
            }
            _ => unreachable!(),
        }
        let answers = [Answer::Bool(true)];
        let mut sim = Sim::new(&mut initial, &registry, &answers);
        let resolve = sim
            .run_security_effect(&("T-NQ").into(), 0, 1, When::Security)
            .unwrap();
        assert_eq!(
            sim.game.memory, 8,
            "real security resolution keeps its next box"
        );
        assert!(match kind {
            0..=2 => matches!(resolve, SecResolve::ConsumedNow),
            3 => matches!(
                resolve,
                SecResolve::PlayAfterBattle {
                    delete_by: Some(_),
                    ..
                }
            ),
            4 => matches!(resolve, SecResolve::DigivolveAfterBattle { .. }),
            _ => false,
        });
    }
}

#[test]
fn played_option_main_stops_before_the_next_box_and_container_cleanup() {
    let card = marker_card(When::Main, CardType::Option, ask_gain);
    let registry = Registry::new(vec![card, &FILL]);
    let mut initial = board();
    *initial.players[0].battle[0].stack_mut() = vec!["T-FILL".into()];
    let (preview, _) = probe(&initial, &registry, |s| {
        s.enter_played_card(
            0,
            &"T-NQ".into(),
            None,
            Payment::WithoutPaying,
            true,
            false,
            0,
        )
        .map(|_| ())
    });
    assert_eq!(preview.memory, 1);
    assert!(preview.players[0].trash.is_empty());
    let answers = [Answer::Bool(true)];
    let mut sim = Sim::new(&mut initial, &registry, &answers);
    assert!(
        sim.enter_played_card(
            0,
            &"T-NQ".into(),
            None,
            Payment::WithoutPaying,
            true,
            false,
            0
        )
        .is_ok()
    );
    assert_eq!(sim.game.memory, 9);
    assert_eq!(sim.game.players[0].trash, ["T-NQ"]);
}

#[test]
fn option_placement_settles_its_descendant_without_pending_siblings() {
    static LISTENER: CardDef = CardDef {
        effects: &[
            effect(When::OptionPlacedInBattle, ActiveAt::Top, |_| {
                Ok(crate::OutcomeData::Sequence(vec![gain(2)]))
            }),
            effect(When::OnPlay, ActiveAt::Top, |_| {
                Ok(crate::OutcomeData::Sequence(vec![gain(4)]))
            }),
        ],
        number: "T-FILL",
        name: "T-FILL",
        ..BODY
    };
    let card = marker_card(When::Main, CardType::Option, |ctx| {
        ask_marker(ctx, vec![crate::OpData::PlaceThisOptionInBattle])
    });
    let registry = Registry::new(vec![card, &LISTENER]);
    let mut initial = board();
    *initial.players[0].battle[0].stack_mut() = vec!["T-FILL".into()];
    initial.pending.push(PendingEffect {
        display_grant: None,
        processing: None,
        prior_position: None,
        origin: None,
        sequence: 1,
        iid: Some(1),
        source: "T-FILL".into(),
        effect_idx: 1,
        controller: 0,
        event: crate::LiveEvent::InvokedOnPlay { iid: 1 },
        generation: 0,
        owned_scan: false,
        added_timing: None,
        granter: None,
        granted_source: None,
        anchor: None,
        kind: PendingKind::Effect,
    });
    let (preview, _) = probe(&initial, &registry, |s| {
        s.use_option_card(
            0,
            "T-NQ".into(),
            false,
            crate::OptionUseFacts::new(CardNumber::new(0)),
        )
    });
    assert_eq!(
        preview.memory, 2,
        "only the placement's new descendant resolves"
    );
    assert_eq!(preview.pending, initial.pending);
    assert_eq!(preview.players[0].battle.len(), 2);
}

#[test]
fn earlier_main_marker_has_already_landed_once_at_the_asking_box() {
    for when in [When::Main, When::Security] {
        let active_at = if when == When::Main {
            ActiveAt::Hand
        } else {
            ActiveAt::Security
        };
        let effects = Box::leak(Box::new([
            effect(when, active_at, |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisOptionInBattle,
                ]))
            }),
            effect(when, active_at, ask_gain),
        ]));
        let card = Box::leak(Box::new(CardDef {
            effects,
            card_type: CardType::Option,
            ..BODY
        }));
        let registry = Registry::new(vec![card, &FILL]);
        let mut initial = board();
        *initial.players[0].battle[0].stack_mut() = vec!["T-FILL".into()];
        let call = |s: &mut Sim<'_>| {
            if when == When::Main {
                s.use_option_card(
                    0,
                    "T-NQ".into(),
                    false,
                    crate::OptionUseFacts::new(CardNumber::new(0)),
                )
            } else {
                s.run_security_effect(&("T-NQ").into(), 0, 1, when)
                    .map(|_| ())
            }
        };
        let (preview, events) = probe(&initial, &registry, call);
        assert_eq!(preview.memory, 1);
        // Both containers land at the original marker; a later question cannot defer
        // or redeem the already consumed card again.
        assert_eq!(preview.players[0].battle.len(), 2);
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, ClientEvent::Played { .. }))
                .count(),
            1
        );
        let answers = [Answer::Bool(true)];
        let mut sim = Sim::new(&mut initial, &registry, &answers);
        assert!(call(&mut sim).is_ok());
        assert_eq!(sim.game.memory, 1);
        assert_eq!(sim.game.players[0].battle.len(), 2);
    }
}

#[test]
fn security_marker_lands_before_then_and_is_consumed_once() {
    static MARKER: CardDef = CardDef {
        number: "T-SEC-MARKER",
        name: "Security marker",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[effect(When::Security, ActiveAt::Security, |ctx| {
            let player = ctx.controller;
            Ok(crate::OutcomeData::then_sequence(
                vec![
                    crate::OpData::Draw { player, n: 1 },
                    crate::OpData::PlaceThisOptionInBattle,
                    crate::OpData::GainMemory { player, delta: 1 },
                ],
                move |ctx, applied| {
                    assert_eq!(applied.reports().len(), 3);
                    assert!(!applied.took_effect(0));
                    let iid = applied
                        .played()
                        .first()
                        .cloned()
                        .expect("marker returns actual instance");
                    assert!(
                        ctx.game.instance(&iid).is_some(),
                        "actual placement precedes Then"
                    );
                    assert!(matches!(
                        applied.reports()[1],
                        crate::OpReportData::Played(_)
                    ));
                    assert!(applied.took_effect(2));
                    if !ctx.pick_yesno_prompt(&PICK)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::PlaceThisOptionInBattle],
                        |_, again| {
                            assert!(
                                !again.took_effect(0),
                                "already consumed marker cannot duplicate"
                            );
                            Ok(crate::OutcomeData::Nothing)
                        },
                    ))
                },
            ))
        })],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&MARKER, &FILL]);
    for answer in [false, true] {
        let mut game = board();
        game.memory = 5;
        *game.players[0].battle[0].stack_mut() = vec![FILL.number.into()];
        game.players[1].security = vec![MARKER.number.into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision().unwrap().chooser, 1);
        assert_eq!(engine.game().players[1].battle.len(), 1);
        let before = serde_json::to_value(engine.game()).unwrap();
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        assert_eq!(serde_json::to_value(engine.game()).unwrap(), before);
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        assert_eq!(engine.answer_choice(Answer::Bool(answer)), StepResult::Idle);
        assert_eq!(
            restored.answer_choice(Answer::Bool(answer)),
            StepResult::Idle
        );
        assert!(engine.committed().board_eq(restored.committed()));
        assert_eq!(engine.events(), restored.events());
        assert_eq!(engine.committed().players[1].battle.len(), 1);
        assert!(engine.committed().players[1].security.is_empty());
        assert!(engine.committed().players[1].trash.is_empty());
        assert_eq!(engine.committed().memory, 4);
        assert_eq!(
            engine
                .events()
                .iter()
                .filter(|event| matches!(event, ClientEvent::Played { player: 1, .. }))
                .count(),
            1
        );
    }
}

#[test]
fn bottom_marker_keeps_report_slots_restore_and_failed_landing() {
    static MARKER: CardDef = CardDef {
        number: "T-BOTTOM",
        name: "Bottom marker",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[effect(When::Main, ActiveAt::Hand, |ctx| {
            let player = ctx.controller;
            Ok(crate::OutcomeData::then_sequence(
                vec![
                    crate::OpData::Draw { player, n: 1 },
                    crate::OpData::PlaceThisCardFaceDownOnSecurityBottom,
                    crate::OpData::GainMemory { player, delta: 1 },
                ],
                |ctx, applied| {
                    assert_eq!(applied.reports().len(), 3);
                    assert!(!applied.took_effect(0));
                    assert_eq!(applied.took_effect(1), ctx.game.security_len(0) == 3);
                    assert!(applied.took_effect(2));
                    if !ctx.pick_yesno_prompt(&PICK)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::PlaceThisCardFaceDownOnSecurityBottom],
                        |_, second| {
                            assert!(!second.took_effect(0));
                            Ok(crate::OutcomeData::Nothing)
                        },
                    ))
                },
            ))
        })],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&MARKER, &FILL]);
    for locked in [false, true] {
        for answer in [false, true] {
            let mut game = board();
            game.memory = 5;
            *game.players[0].battle[0].stack_mut() = vec![FILL.number.into()];
            game.players[0].hand = vec![MARKER.number.into()];
            game.players[0].security = vec![SecCard::down(FILL.number.into()); 2];
            game.no_effect_security_adds_for = locked.then_some(0);
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            let before = serde_json::to_value(engine.game()).unwrap();
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            assert_eq!(
                engine.answer_choice(Answer::Iids(vec![999])),
                StepResult::AwaitDecision
            );
            assert_eq!(serde_json::to_value(engine.game()).unwrap(), before);
            let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            assert_eq!(engine.answer_choice(Answer::Bool(answer)), StepResult::Idle);
            assert_eq!(
                restored.answer_choice(Answer::Bool(answer)),
                StepResult::Idle
            );
            assert!(engine.committed().board_eq(restored.committed()));
            assert_eq!(engine.events(), restored.events());
            let player = &engine.committed().players[0];
            assert!(player.hand.is_empty());
            assert_eq!(
                player
                    .trash
                    .iter()
                    .any(|card| card.number() == &MARKER.number.to_string()),
                locked
            );
            let expected = if locked {
                vec![FILL.number, FILL.number]
            } else {
                vec![MARKER.number, FILL.number, FILL.number]
            };
            assert_eq!(
                player
                    .security
                    .iter()
                    .map(|card| card.card.as_str())
                    .collect::<Vec<_>>(),
                expected
            );
            assert!(player.security.iter().all(|card| !card.faceup));
            assert_eq!(engine.committed().memory, 6);
        }
    }
}
