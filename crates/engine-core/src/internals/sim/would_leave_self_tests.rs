use crate::*;

static OBSERVE: PromptRef = PromptRef::new("observe", "observe", "observe", "observe");
static PREVENT: PromptRef = PromptRef::new("prevent", "prevent", "prevent", "prevent");
static BENEFIT: PromptRef = PromptRef::new("benefit", "benefit", "benefit", "benefit");

const fn body(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    }
}

const fn effect(
    when: When,
    active_at: ActiveAt,
    run: fn(&crate::ActivationCtx) -> RunResult,
) -> Effect {
    Effect::new(
        when,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::test_from_active_at(active_at),
            uses_per_turn: 0,
            condition: None,
            run,
        },
    )
}

fn observe(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&OBSERVE)? {
        return Ok(crate::OutcomeData::Nothing);
    }
    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

static FILL: CardDef = body("T-SELF-FILL");
static SELF: CardDef = CardDef {
    effects: &[effect(When::WouldLeaveSelf, ActiveAt::Top, observe)],
    ..body("T-SELF-TOP")
};
static INHERITED: CardDef = CardDef {
    effects: &[effect(When::WouldLeaveSelf, ActiveAt::Inherited, observe)],
    ..body("T-SELF-INHERITED")
};
static LINK: CardDef = CardDef {
    effects: &[effect(When::WouldLeaveSelf, ActiveAt::Link, observe)],
    ..body("T-SELF-LINK")
};
static SHIELD: CardDef = CardDef {
    effects: &[effect(When::WouldLeaveBoard, ActiveAt::Top, |ctx| {
        if !ctx.activation_gate(&PREVENT)? {
            return Ok(crate::OutcomeData::Nothing);
        }
        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
            cost_sequence: vec![crate::OpData::Suspend {
                iid: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
            }],
            replace: crate::ReplaceData::PreventLeaves {
                targets: match &ctx.event {
                    crate::LiveEvent::WouldLeaveBoard { members } => {
                        members.iter().map(|m| m.iid.clone()).collect()
                    }
                    _ => vec![],
                },
            },
        }))
    })],
    ..body("T-SELF-SHIELD")
};
static PAID: CardDef = CardDef {
    effects: &[effect(When::WouldLeaveSelf, ActiveAt::Top, |ctx| {
        if !ctx.activation_gate(&OBSERVE)? {
            return Ok(crate::OutcomeData::Nothing);
        }
        Ok(crate::OutcomeData::paid_sequence(
            vec![crate::OpData::Suspend {
                iid: ctx.game.test_reference(20),
            }],
            |ctx, _| {
                if !ctx.pick_yesno_prompt(&BENEFIT)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        ))
    })],
    ..body("T-SELF-PAID")
};
static RECURSIVE: CardDef = CardDef {
    effects: &[effect(When::WouldLeaveSelf, ActiveAt::Top, |ctx| {
        Ok(crate::OutcomeData::then_sequence(
            vec![crate::OpData::Draw {
                player: ctx.controller,
                n: 1,
            }],
            |ctx, _| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(20),
                    },
                ]))
            },
        ))
    })],
    ..body("T-SELF-RECURSIVE")
};
static KILL: CardDef = CardDef {
    effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(20),
        }]))
    })],
    ..body("T-SELF-KILL")
};
static BOUNCE: CardDef = CardDef {
    effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnToHand {
                iid: ctx.game.test_reference(20),
            },
        ]))
    })],
    ..body("T-SELF-BOUNCE")
};
static DECK: CardDef = CardDef {
    effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnToDeckBottom {
                iid: ctx.game.test_reference(20),
                top: false,
            },
        ]))
    })],
    ..body("T-SELF-DECK")
};
static SECURITY: CardDef = CardDef {
    effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::FieldToSecurity {
                iid: ctx.game.test_reference(20),
                top: true,
                face_up: false,
            },
        ]))
    })],
    ..body("T-SELF-SECURITY")
};
static TWICE: CardDef = CardDef {
    effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
        Ok(crate::OutcomeData::Sequence(
            crate::SimultaneousData::Delete {
                targets: vec![ctx.game.test_reference(20), ctx.game.test_reference(21)],
            }
            .into_ops(),
        ))
    })],
    ..body("T-SELF-TWICE")
};

fn registry() -> Registry {
    Registry::new(vec![
        &FILL, &SELF, &INHERITED, &LINK, &SHIELD, &PAID, &RECURSIVE, &KILL, &BOUNCE, &DECK,
        &SECURITY, &TWICE,
    ])
}

fn instance(iid: Iid, card: &CardDef) -> Instance {
    Instance::new(iid, vec![card.number.into()])
}

fn game(driver: &CardDef, observer: &CardDef, shield: bool) -> Game {
    let mut game = Game::new();
    game.turn = 0;
    game.phase = Phase::Main;
    game.turn_count = 8;
    game.memory = 5;
    game.next_iid = 100;
    game.players[0].battle.push(instance(1, driver));
    game.players[1].battle.push(instance(20, observer));
    if shield {
        game.players[1].battle.push(instance(30, &SHIELD));
    }
    game.players[1].deck = vec![FILL.number.into(); 8];
    game
}

fn choose(engine: &mut Engine<'_>, card: &str) -> StepResult {
    let DecisionKind::ChooseReaction { options } = &engine.decision().unwrap().kind else {
        panic!("expected reaction ordering, got {:?}", engine.decision());
    };
    let index = options
        .iter()
        .position(|option| option.inherited_from.as_deref().unwrap_or(&option.card) == card)
        .unwrap();
    engine.answer_choice(Answer::Number(index as i32))
}

#[test]
fn would_leave_self_survives_prevention_in_either_order_for_every_leave_kind() {
    let registry = registry();
    for driver in [&KILL, &BOUNCE, &DECK, &SECURITY] {
        for self_first in [false, true] {
            let mut engine = Engine::new(game(driver, &SELF, true), &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            let first = if self_first {
                SELF.number
            } else {
                SHIELD.number
            };
            assert_eq!(choose(&mut engine, first), StepResult::AwaitDecision);
            assert_eq!(engine.game().players[1].hand.len(), usize::from(self_first));
            assert_eq!(engine.game().players[1].battle[1].suspended, !self_first);
            assert_eq!(engine.game().players[1].battle.len(), 2);
            engine = Engine::restore(engine.snapshot(), &registry);
            let prompt = engine.decision().unwrap().clone();
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![999])),
                StepResult::AwaitDecision
            );
            assert_eq!(engine.decision(), Some(&prompt));
            assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
            assert_eq!(engine.committed().players[1].hand.len(), 1);
            assert!(engine.committed().players[1].battle[1].suspended);
            assert!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert!(engine.committed().players[1].trash.is_empty());
        }
    }
}

#[test]
fn would_leave_self_unprevented_controls_run_once_before_each_destination() {
    let registry = registry();
    for driver in [&KILL, &BOUNCE, &DECK, &SECURITY] {
        let mut engine = Engine::new(game(driver, &SELF, false), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let player = &engine.committed().players[1];
        assert!(player.battle.is_empty());
        assert_eq!(player.hand.iter().filter(|c| *c == FILL.number).count(), 1);
        match driver.number {
            n if n == KILL.number => assert_eq!(player.trash, vec![SELF.number.to_string()]),
            n if n == BOUNCE.number => assert!(player.hand.iter().any(|c| c == SELF.number)),
            n if n == DECK.number => {
                assert_eq!(
                    player.deck.first().map(|card| card.as_str()),
                    Some(SELF.number)
                )
            }
            _ => assert_eq!(player.security[0].card, SELF.number),
        }
    }
}

#[test]
fn would_leave_self_paid_body_finishes_before_prevention_and_keeps_declined_benefit_cost() {
    let registry = registry();
    let mut engine = Engine::new(game(&KILL, &PAID, true), &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(choose(&mut engine, PAID.number), StepResult::AwaitDecision);
    assert!(engine.game().players[1].battle[0].suspended);
    assert!(!engine.game().players[1].battle[1].suspended);
    assert_eq!(
        engine.decision().unwrap().prompt.label.as_ref().unwrap().en,
        BENEFIT.en
    );
    assert_eq!(
        engine.answer_choice(Answer::Bool(false)),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert!(engine.committed().players[1].battle[0].suspended);
    assert!(engine.committed().players[1].hand.is_empty());
}

#[test]
fn would_leave_self_failed_prevent_cost_does_not_claim_prevention() {
    let registry = registry();
    let mut game = game(&KILL, &SELF, true);
    game.players[1].battle[1].suspended = true;
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose(&mut engine, SHIELD.number),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(engine.committed().players[1].hand.len(), 1);
    assert_eq!(
        engine.committed().players[1].trash,
        vec![SELF.number.to_string()]
    );
}

#[test]
fn would_leave_self_batch_shield_pays_once_and_each_subject_observes() {
    let registry = registry();
    let mut game = game(&TWICE, &SELF, true);
    game.players[1].battle.push(instance(21, &SELF));
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose(&mut engine, SHIELD.number),
        StepResult::AwaitDecision
    );
    assert_eq!(choose(&mut engine, SELF.number), StepResult::AwaitDecision);
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(engine.committed().players[1].hand.len(), 2);
    assert_eq!(engine.committed().players[1].battle.len(), 3);
    assert!(engine.committed().players[1].battle[1].suspended);
}

#[test]
fn would_leave_self_nested_return_does_not_reenter_the_same_observer() {
    let registry = registry();
    let mut engine = Engine::new(game(&KILL, &RECURSIVE, false), &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle
    );
    assert!(engine.committed().players[1].battle.is_empty());
    assert_eq!(
        engine.committed().players[1].hand,
        vec![FILL.number.to_string(), RECURSIVE.number.to_string()]
    );
    assert!(engine.committed().players[1].trash.is_empty());
}

#[test]
fn would_leave_self_inherited_link_and_installed_sources_survive_prevention() {
    let registry = registry();
    for source in [&INHERITED, &LINK, &SELF] {
        let mut game = game(&KILL, &FILL, true);
        let host = &mut game.players[1].battle[0];
        if source.number == INHERITED.number {
            host.stack_mut().insert(0, source.number.into());
        } else if source.number == LINK.number {
            host.links.push(source.number.into());
        } else {
            host.installed.push(Installed {
                display_origin: None,
                id: 0,
                source: source.number.into(),
                effect_idx: 0,
                expires: crate::DurationData::ThisTurn,
                granter: Some(1),
                granted_source: None,
            });
        }
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            choose(&mut engine, SHIELD.number),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(engine.committed().players[1].hand.len(), 1);
        assert!(
            engine.committed().players[1]
                .battle
                .iter()
                .any(|i| i.iid == 20)
        );
    }
}

#[test]
fn would_leave_self_each_inherited_copy_can_activate_once() {
    let registry = registry();
    let mut game = game(&KILL, &FILL, false);
    *game.players[1].battle[0].stack_mut() = vec![
        INHERITED.number.into(),
        INHERITED.number.into(),
        FILL.number.into(),
    ];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose(&mut engine, INHERITED.number),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(engine.committed().players[1].hand.len(), 2);
    assert_eq!(engine.committed().players[1].trash.len(), 3);
}

#[test]
fn would_leave_self_declining_all_preserves_mandatory_work() {
    static MANDATORY: CardDef = CardDef {
        effects: &[effect(When::WouldLeaveSelf, ActiveAt::Inherited, |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                player: ctx.controller,
                n: 2,
            }]))
        })],
        ..body("T-SELF-MANDATORY")
    };
    let registry = Registry::new(vec![&KILL, &SELF, &FILL, &SHIELD, &MANDATORY]);
    let mut game = game(&KILL, &SELF, true);
    game.players[1].battle[0]
        .stack_mut()
        .insert(0, MANDATORY.number.into());
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let DecisionKind::ChooseReaction { options } = &engine.decision().unwrap().kind else {
        panic!("expected reaction ordering");
    };
    assert_eq!(
        engine.answer_choice(Answer::Number(options.len() as i32)),
        StepResult::Idle
    );
    assert_eq!(engine.committed().players[1].hand.len(), 2);
    assert!(!engine.committed().players[1].battle[0].suspended);
    assert_eq!(engine.committed().players[1].trash.len(), 2);
}

#[test]
fn would_leave_self_empty_paid_still_reports_processing_failure() {
    static EMPTY_PAID: CardDef = CardDef {
        effects: &[effect(When::WouldLeaveSelf, ActiveAt::Top, |_| {
            Ok(crate::OutcomeData::paid_sequence(Vec::new(), |ctx, _| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 7,
                }]))
            }))
        })],
        ..body("T-SELF-EMPTY-PAID")
    };
    let registry = Registry::new(vec![&KILL, &FILL, &EMPTY_PAID]);
    let mut engine = Engine::new(game(&KILL, &EMPTY_PAID, false), &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle
    );
    assert!(engine.committed().players[1].hand.is_empty());
    assert!(
        engine
            .events()
            .iter()
            .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. }))
    );
}

#[test]
fn would_leave_self_real_ex5_070_return_then_fresh_security_and_prevent_orders() {
    let proto = crate::cards::card("EX5-070").unwrap();
    let registry = Registry::new(vec![&KILL, &FILL, &SHIELD, proto]);
    for (shield, self_first) in [(false, true), (true, true), (true, false)] {
        let mut game = game(&KILL, &FILL, shield);
        *game.players[1].battle[0].stack_mut() =
            vec![proto.number.into(), FILL.number.into(), FILL.number.into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        if shield {
            assert_eq!(
                choose(
                    &mut engine,
                    if self_first {
                        proto.number
                    } else {
                        SHIELD.number
                    }
                ),
                StepResult::AwaitDecision
            );
        }
        assert!(matches!(
            engine.decision().unwrap().kind,
            DecisionKind::ChooseCards { .. }
        ));
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.game().players[1].hand, vec![FILL.number.to_string()]);
        assert_eq!(
            engine.game().players[1].battle[0].stack(),
            vec![proto.number.to_string(), FILL.number.to_string()]
        );
        assert!(engine.game().players[1].security.is_empty());
        if shield {
            assert_eq!(engine.game().players[1].battle[1].suspended, !self_first);
        }
        engine = Engine::restore(engine.snapshot(), &registry);
        let result = engine.answer_choice(Answer::Indices(vec![0]));
        if shield && self_first {
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(engine.game().players[1].security[0].card, proto.number);
            assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        } else {
            assert_eq!(result, StepResult::Idle);
        }
        let player = &engine.committed().players[1];
        assert_eq!(player.hand, vec![FILL.number.to_string()]);
        assert_eq!(
            (player.security)
                .iter()
                .map(|s| (s.card.number().clone(), s.faceup))
                .collect::<Vec<_>>(),
            ([SecCard::down(proto.number.into())])
                .iter()
                .map(|s| (s.card.number().clone(), s.faceup))
                .collect::<Vec<_>>()
        );
        assert_eq!(player.battle.iter().any(|i| i.iid == 20), shield);
        assert_eq!(player.trash.len(), usize::from(!shield));
    }
}

#[test]
fn would_leave_self_real_ex6_demon_lords_place_before_prevented_or_actual_leave() {
    static GATE: CardDef = CardDef {
        number: "T-SELF-GATE",
        name: "大罪の門",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    for number in ["EX6-056", "EX6-058", "EX6-060", "EX6-061"] {
        let lord = crate::cards::card(number).unwrap();
        let registry = Registry::new(vec![&KILL, &FILL, &SHIELD, &GATE, lord]);
        for shield in [false, true] {
            let mut game = game(&KILL, lord, shield);
            game.players[1].breeding.push(instance(40, &GATE));
            game.players[1].trash.push(lord.number.into());
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            if shield {
                assert_eq!(
                    choose(&mut engine, SHIELD.number),
                    StepResult::AwaitDecision
                );
            }
            assert!(engine.game().players[1].battle.iter().any(|i| i.iid == 20));
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![0])),
                StepResult::Idle
            );
            let player = &engine.committed().players[1];
            assert_eq!(
                player.breeding[0].stack(),
                vec![lord.number.to_string(), GATE.number.to_string()]
            );
            assert_eq!(player.battle.iter().any(|i| i.iid == 20), shield);
            assert_eq!(player.trash.len(), usize::from(!shield));
        }
    }
}

#[test]
fn would_leave_self_prevent_cost_removes_only_that_observer_copy() {
    static STRIP: CardDef = CardDef {
        effects: &[effect(When::WouldLeaveBoard, ActiveAt::Top, |ctx| {
            if !ctx.activation_gate(&PREVENT)? {
                return Ok(crate::OutcomeData::Nothing);
            }
            Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                cost_sequence: vec![crate::OpData::TrashDigivolutionAt {
                    iid: ctx.game.test_reference(20),
                    stack_indices: vec![0]
                        .into_iter()
                        .map(|position| {
                            crate::SelectedUnderCardData::test_selected(
                                ctx.game.test_reference(20),
                                position,
                            )
                        })
                        .collect(),
                    count: None,
                }],
                replace: crate::ReplaceData::PreventLeaves {
                    targets: match &ctx.event {
                        crate::LiveEvent::WouldLeaveBoard { members } => {
                            members.iter().map(|m| m.iid.clone()).collect()
                        }
                        _ => vec![],
                    },
                },
            }))
        })],
        ..body("T-SELF-STRIP")
    };
    let registry = Registry::new(vec![&KILL, &FILL, &INHERITED, &STRIP]);
    for copies in [1, 2] {
        let mut game = game(&KILL, &FILL, false);
        *game.players[1].battle[0].stack_mut() = vec![INHERITED.number.into(); copies];
        game.players[1].battle[0]
            .stack_mut()
            .push(FILL.number.into());
        game.players[1].battle.push(instance(30, &STRIP));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let result = choose(&mut engine, STRIP.number);
        if copies == 2 {
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        } else {
            assert_eq!(result, StepResult::Idle);
        }
        assert_eq!(engine.committed().players[1].hand.len(), copies - 1);
        assert_eq!(
            engine.committed().players[1].trash,
            vec![INHERITED.number.to_string()]
        );
        assert_eq!(
            engine.committed().players[1].battle[0].stack().len(),
            copies
        );
    }
}

#[test]
fn would_leave_self_new_cause_reopens_but_once_per_turn_stays_spent() {
    static AGAIN: CardDef = CardDef {
        effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
            Ok(crate::OutcomeData::then_sequence(
                vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(20),
                }],
                |ctx, _| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(30),
                        },
                    ]))
                },
            ))
        })],
        ..body("T-SELF-AGAIN")
    };
    static CAPPED: CardDef = CardDef {
        effects: &[Effect::new(
            (effect(When::WouldLeaveSelf, ActiveAt::Top, observe)).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 1,
                ..(effect(When::WouldLeaveSelf, ActiveAt::Top, observe)).definition()
            },
        )],
        ..body("T-SELF-CAPPED")
    };
    let registry = Registry::new(vec![&AGAIN, &SELF, &CAPPED, &FILL, &SHIELD]);
    for observer in [&SELF, &CAPPED] {
        let mut engine = Engine::new(game(&AGAIN, observer, true), &registry);
        for attempt in 0..2 {
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            if attempt == 1 && observer.number == CAPPED.number {
                assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
            } else {
                assert_eq!(
                    choose(&mut engine, SHIELD.number),
                    StepResult::AwaitDecision
                );
                assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
            }
            assert!(!engine.committed().players[1].battle[1].suspended);
        }
        assert_eq!(
            engine.committed().players[1].hand.len(),
            if observer.number == CAPPED.number {
                1
            } else {
                2
            }
        );
    }
}

#[test]
fn would_leave_self_and_on_deletion_keep_their_separate_windows() {
    static BOTH: CardDef = CardDef {
        effects: &[
            effect(When::WouldLeaveSelf, ActiveAt::Top, observe),
            effect(When::OnDeletion, ActiveAt::Top, |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 2,
                }]))
            }),
        ],
        ..body("T-SELF-BOTH")
    };
    let registry = Registry::new(vec![&KILL, &BOTH, &SHIELD, &FILL]);
    for prevent in [false, true] {
        let mut engine = Engine::new(game(&KILL, &BOTH, true), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(choose(&mut engine, BOTH.number), StepResult::AwaitDecision);
        assert_eq!(engine.game().players[1].hand.len(), 1);
        assert!(engine.game().players[1].trash.is_empty());
        assert_eq!(
            engine.answer_choice(Answer::Bool(prevent)),
            StepResult::Idle
        );
        assert_eq!(
            engine.committed().players[1].hand.len(),
            if prevent { 1 } else { 3 }
        );
        assert_eq!(
            engine
                .events()
                .iter()
                .filter(|event| matches!(
                    event,
                    ClientEvent::Deleted {
                        card: CardRef { iid: Some(20), .. },
                        ..
                    }
                ))
                .count(),
            usize::from(!prevent)
        );
    }
}

#[test]
fn would_leave_self_actual_decoy_defers_cost_deletion_triggers_until_observer_finishes() {
    static DECOY: CardDef = CardDef {
        properties: &[Property::Decoy {
            colors: &[Color::Red],
            traits: &[],
        }],
        effects: &[effect(When::OnDeletion, ActiveAt::Top, |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                player: ctx.controller,
                n: 2,
            }]))
        })],
        ..body("T-SELF-DECOY")
    };
    let registry = Registry::new(vec![&KILL, &SELF, &FILL, &DECOY]);
    let mut game = game(&KILL, &SELF, false);
    game.players[1].battle.push(instance(30, &DECOY));
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let DecisionKind::ChooseReaction { options } = &engine.decision().unwrap().kind else {
        panic!("expected observer and Decoy ordering");
    };
    let decoy = options
        .iter()
        .position(|option| option.label == ReactionLabel::Keyword("Decoy".to_string()))
        .unwrap();
    assert_eq!(
        engine.answer_choice(Answer::Number(decoy as i32)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.game().players[1].trash,
        vec![DECOY.number.to_string()]
    );
    assert!(engine.game().players[1].hand.is_empty());
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(engine.committed().players[1].battle[0].iid, 20);
    assert_eq!(engine.committed().players[1].hand.len(), 3);
}

#[test]
fn would_leave_self_immunity_has_no_attempt_window_but_battle_does() {
    static IMMUNE: CardDef = CardDef {
        effects: &[effect(When::WouldLeaveSelf, ActiveAt::Top, observe)],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::DeletionByEffects)]
            }),
        }],
        ..body("T-SELF-IMMUNE")
    };
    static ATTACKER: CardDef = CardDef {
        dp: CardNumber::new(12000),
        ..body("T-SELF-ATTACKER")
    };
    let registry = Registry::new(vec![&KILL, &ATTACKER, &IMMUNE, &FILL]);
    let mut engine = Engine::new(game(&KILL, &IMMUNE, false), &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle
    );
    assert!(engine.committed().players[1].hand.is_empty());
    assert_eq!(engine.committed().players[1].battle.len(), 1);
    let mut battle = game(&ATTACKER, &IMMUNE, false);
    battle.players[1].battle[0].suspended = true;
    let mut engine = Engine::new(battle, &registry);
    assert_eq!(
        engine.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        }),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(engine.committed().players[1].hand.len(), 1);
    assert_eq!(
        engine.committed().players[1].trash,
        vec![IMMUNE.number.to_string()]
    );
}

#[test]
fn would_leave_self_nested_siblings_share_the_unresolved_original_window() {
    static OUTER: CardDef = CardDef {
        effects: &[effect(When::WouldLeaveSelf, ActiveAt::Top, |ctx| {
            Ok(crate::OutcomeData::then_sequence(
                vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(21),
                }],
                |ctx, _| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(21),
                    }]))
                },
            ))
        })],
        ..body("T-SELF-OUTER")
    };
    static FREE: CardDef = CardDef {
        effects: &[
            effect(When::WouldLeave, ActiveAt::Top, |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            }),
            effect(When::WouldLeaveSelf, ActiveAt::Top, |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            }),
        ],
        ..body("T-SELF-FREE")
    };
    let registry = Registry::new(vec![&KILL, &OUTER, &FREE, &FILL]);
    let mut game = game(&KILL, &OUTER, false);
    game.players[1].battle.push(instance(21, &FREE));
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    engine = Engine::restore(engine.snapshot(), &registry);
    assert_eq!(engine.answer_choice(Answer::Number(0)), StepResult::Idle);
    assert_eq!(engine.committed().players[1].hand.len(), 1);
    assert_eq!(
        engine.committed().players[1].trash,
        vec![FREE.number.to_string(), OUTER.number.to_string()]
    );
    assert!(engine.committed().players[1].battle.is_empty());
}

#[test]
fn would_leave_self_duplicate_installations_each_activate_even_when_prevented() {
    static GRANT: CardDef = CardDef {
        effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
            Ok(crate::OutcomeData::then_sequence(
                vec![crate::OpData::GrantEffect {
                    targets: vec![ctx.game.test_reference(20), ctx.game.test_reference(20)],
                    source: SELF.number.into(),
                    effect_idx: 0,
                    expires: crate::DurationData::Permanent,
                }],
                |ctx, _| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            ))
        })],
        ..body("T-SELF-GRANT")
    };
    let registry = Registry::new(vec![&GRANT, &SELF, &FILL, &SHIELD]);
    for prevent in [false, true] {
        let mut engine = Engine::new(game(&GRANT, &FILL, prevent), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.game().players[1].battle[0].installed.len(), 2);
        if prevent {
            assert_eq!(
                choose(&mut engine, SHIELD.number),
                StepResult::AwaitDecision
            );
        }
        assert_eq!(choose(&mut engine, SELF.number), StepResult::AwaitDecision);
        engine = Engine::restore(engine.snapshot(), &registry);
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(engine.committed().players[1].hand.len(), 2);
        assert_eq!(
            engine.committed().players[1]
                .battle
                .iter()
                .any(|i| i.iid == 20),
            prevent
        );
    }
}

#[test]
fn would_leave_self_mixed_window_runs_other_empty_paid_and_spends_its_use() {
    static MIXED: CardDef = CardDef {
        effects: &[
            effect(When::WouldLeaveSelf, ActiveAt::Top, |_| {
                Ok(crate::OutcomeData::Nothing)
            }),
            Effect::new(
                (effect(When::WouldBeDeletedSelf, ActiveAt::Top, |_| {
                    Ok(crate::OutcomeData::paid_sequence(vec![], |ctx, _| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 7,
                        }]))
                    }))
                }))
                .timing(),
                EffectBox {
                    turn: TurnScope::Unmarked,
                    uses_per_turn: 1,
                    ..(effect(When::WouldBeDeletedSelf, ActiveAt::Top, |_| {
                        Ok(crate::OutcomeData::paid_sequence(vec![], |ctx, _| {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                                player: ctx.controller,
                                n: 7,
                            }]))
                        }))
                    }))
                    .definition()
                },
            ),
        ],
        ..body("T-SELF-MIXED")
    };
    let registry = Registry::new(vec![&KILL, &MIXED, &FILL]);
    let mut engine = Engine::new(game(&KILL, &MIXED, false), &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle
    );
    assert!(engine.committed().players[1].hand.is_empty());
    assert_eq!(
        engine
            .committed()
            .used_counts()
            .iter()
            .find(|((_, card, index), _)| card == MIXED.number && *index == 1)
            .map(|(_, count)| count),
        Some(&1)
    );
    assert_eq!(
        engine
            .events()
            .iter()
            .filter(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. }))
            .count(),
        1
    );
}

static COPY_OPT: CardDef = CardDef {
    effects: &[Effect::new(
        (effect(When::WouldLeaveSelf, ActiveAt::Inherited, observe)).timing(),
        EffectBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 1,
            ..(effect(When::WouldLeaveSelf, ActiveAt::Inherited, observe)).definition()
        },
    )],
    ..body("T-SELF-COPY-OPT")
};
static REMOVE_COPY: CardDef = CardDef {
    effects: &[effect(When::WouldLeaveSelf, ActiveAt::Top, |ctx| {
        if !ctx.activation_gate(&OBSERVE)? {
            return Ok(crate::OutcomeData::Nothing);
        }
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnDigivolutionCardToHand {
                card: crate::SelectedUnderCardData::test_selected(ctx.game.test_reference(20), 0),
                to_deck_bottom: false,
            },
        ]))
    })],
    ..body("T-SELF-REMOVE-COPY")
};
static AGAIN_COPY: CardDef = CardDef {
    effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
        Ok(crate::OutcomeData::then_sequence(
            vec![crate::OpData::Delete {
                iid: ctx.game.test_reference(20),
            }],
            |ctx, _| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Unsuspend {
                        iid: ctx.game.test_reference(30),
                    },
                ]))
            },
        ))
    })],
    ..body("T-SELF-AGAIN-COPY")
};

fn choose_copy(engine: &mut Engine<'_>, card: &str, nth: usize) -> StepResult {
    let DecisionKind::ChooseReaction { options } = &engine.decision().unwrap().kind else {
        panic!("expected reaction ordering");
    };
    let index = options
        .iter()
        .enumerate()
        .filter(|(_, option)| option.inherited_from.as_deref().unwrap_or(&option.card) == card)
        .nth(nth)
        .unwrap()
        .0;
    engine.answer_choice(Answer::Number(index as i32))
}

#[test]
fn would_leave_self_removing_used_or_unused_opt_copy_preserves_the_other_copy() {
    let registry = Registry::new(vec![&KILL, &FILL, &SHIELD, &COPY_OPT, &REMOVE_COPY]);
    for used_copy in [0, 1] {
        let mut game = game(&KILL, &REMOVE_COPY, true);
        *game.players[1].battle[0].stack_mut() = vec![
            COPY_OPT.number.into(),
            COPY_OPT.number.into(),
            REMOVE_COPY.number.into(),
        ];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            choose_copy(&mut engine, COPY_OPT.number, used_copy),
            StepResult::AwaitDecision
        );
        assert_eq!(
            choose(&mut engine, REMOVE_COPY.number),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.game().players[1].battle[0].stack().len(), 2);
        engine = Engine::restore(engine.snapshot(), &registry);
        if used_copy == 0 {
            assert_eq!(
                choose(&mut engine, SHIELD.number),
                StepResult::AwaitDecision
            );
            assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        } else {
            assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        }
        assert_eq!(
            engine.committed().players[1]
                .hand
                .iter()
                .filter(|c| *c == FILL.number)
                .count(),
            if used_copy == 0 { 2 } else { 1 }
        );
        assert_eq!(
            engine.committed().players[1]
                .hand
                .iter()
                .filter(|c| *c == COPY_OPT.number)
                .count(),
            1
        );
        assert_eq!(
            engine.committed().players[1].battle[0].stack(),
            vec![COPY_OPT.number.to_string(), REMOVE_COPY.number.to_string()]
        );
    }
}

#[test]
fn would_leave_self_opt_copy_use_survives_new_cause_and_serialized_restore() {
    let registry = Registry::new(vec![&AGAIN_COPY, &FILL, &SHIELD, &COPY_OPT, &REMOVE_COPY]);
    let mut game = game(&AGAIN_COPY, &REMOVE_COPY, true);
    *game.players[1].battle[0].stack_mut() = vec![
        COPY_OPT.number.into(),
        COPY_OPT.number.into(),
        REMOVE_COPY.number.into(),
    ];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose(&mut engine, COPY_OPT.number),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose(&mut engine, REMOVE_COPY.number),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose(&mut engine, SHIELD.number),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
    let saved = serde_json::to_string(&engine.snapshot()).unwrap();
    engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose(&mut engine, COPY_OPT.number),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose(&mut engine, SHIELD.number),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
    assert_eq!(
        engine.committed().players[1]
            .hand
            .iter()
            .filter(|c| *c == FILL.number)
            .count(),
        2
    );
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose(&mut engine, SHIELD.number),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
    assert_eq!(
        engine.committed().players[1]
            .hand
            .iter()
            .filter(|c| *c == FILL.number)
            .count(),
        2
    );
}

#[test]
fn would_leave_self_mixed_window_preserves_empty_paid_in_all_replacement_families() {
    for (when, active_at) in [
        (When::WouldBeDeleted, ActiveAt::Top),
        (When::WouldLeaveBoard, ActiveAt::Trash),
        (When::WouldLeave, ActiveAt::Top),
        (When::WouldLeaveBoard, ActiveAt::Top),
        (When::WouldLeaveBoard, ActiveAt::Security),
    ] {
        let empty: &'static CardDef = Box::leak(Box::new(CardDef {
            effects: Box::leak(
                vec![Effect::new(
                    (effect(when, active_at, |_| {
                        Ok(crate::OutcomeData::paid_sequence(vec![], |ctx, _| {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                                player: ctx.controller,
                                n: 7,
                            }]))
                        }))
                    }))
                    .when,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        uses_per_turn: 1,
                        ..(effect(when, active_at, |_| {
                            Ok(crate::OutcomeData::paid_sequence(vec![], |ctx, _| {
                                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                                    player: ctx.controller,
                                    n: 7,
                                }]))
                            }))
                        }))
                        .definition()
                    },
                )]
                .into_boxed_slice(),
            ),
            ..body("T-SELF-OTHER-EMPTY")
        }));
        let registry = Registry::new(vec![&KILL, &FILL, &SELF, empty]);
        let mut game = game(&KILL, &SELF, false);
        match active_at {
            ActiveAt::Trash => game.players[1].trash.push(empty.number.into()),
            ActiveAt::Security => game.players[1]
                .security
                .push(SecCard::up(empty.number.into())),
            _ => game.players[1].battle[0].installed.push(Installed {
                display_origin: None,
                id: 0,
                source: empty.number.into(),
                effect_idx: 0,
                expires: crate::DurationData::Permanent,
                granter: Some(1),
                granted_source: None,
            }),
        }
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert!(engine.committed().players[1].hand.is_empty());
        assert_eq!(
            engine
                .events()
                .iter()
                .filter(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. }))
                .count(),
            1,
            "{when:?} at {active_at:?}"
        );
        assert_eq!(engine.committed().used_counts().values().sum::<u8>(), 1);
        let activated = engine
            .events()
            .iter()
            .position(|event| matches!(event, ClientEvent::EffectActivated { owner: 1, .. }))
            .expect("empty Paid must activate");
        let failed = engine
            .events()
            .iter()
            .position(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. }))
            .unwrap();
        assert!(
            activated < failed,
            "activation must precede payment failure"
        );
    }
}

#[test]
fn would_leave_self_real_bt23_023_unused_copy_survives_ex5_070_return() {
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T-SELF-BLUE")
    };
    let whale = crate::cards::card("BT23-023").unwrap();
    let proto = crate::cards::card("EX5-070").unwrap();
    let registry = Registry::new(vec![&KILL, &FILL, &SHIELD, &BLUE, whale, proto]);
    let mut game = game(&KILL, &FILL, true);
    *game.players[1].battle[0].stack_mut() = vec![
        whale.number.into(),
        whale.number.into(),
        proto.number.into(),
        BLUE.number.into(),
        BLUE.number.into(),
        FILL.number.into(),
    ];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(choose(&mut engine, whale.number), StepResult::AwaitDecision);
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    assert_eq!(choose(&mut engine, proto.number), StepResult::AwaitDecision);
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.game().players[1].hand,
        vec![whale.number.to_string()]
    );
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    engine = Engine::restore(engine.snapshot(), &registry);
    assert_eq!(choose(&mut engine, whale.number), StepResult::AwaitDecision);
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    let player = &engine.committed().players[1];
    assert_eq!(
        player
            .battle
            .iter()
            .filter(|i| i.stack_top().is_some_and(|c| c == BLUE.number))
            .count(),
        2
    );
    assert_eq!(
        player.battle[0].stack(),
        vec![whale.number.to_string(), FILL.number.to_string()]
    );
    assert_eq!(
        (player.security)
            .iter()
            .map(|s| (s.card.number().clone(), s.faceup))
            .collect::<Vec<_>>(),
        ([SecCard::down(proto.number.into())])
            .iter()
            .map(|s| (s.card.number().clone(), s.faceup))
            .collect::<Vec<_>>()
    );
}

#[test]
fn would_leave_self_real_bt20_dna_rescue_has_one_gate_and_a_fresh_survivor() {
    static PARTNER: CardDef = CardDef {
        level: CardNumber::new(5),
        colors: &[Color::Red, Color::Purple],
        ..body("T-SELF-DNA-PARTNER")
    };
    static DNA: CardDef = CardDef {
        name: "インペリアルドラモン：ドラゴンモード",
        level: CardNumber::new(6),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            cost: 0,
        }],
        ..body("T-SELF-DNA")
    };
    for (number, driver) in [("BT20-016", &KILL), ("BT20-074", &BOUNCE)] {
        let rescuer = crate::cards::card(number).unwrap();
        let registry = Registry::new(vec![
            &KILL, &BOUNCE, &FILL, &SHIELD, &PARTNER, &DNA, rescuer,
        ]);
        for (prevent, accept) in [(false, false), (false, true), (true, true)] {
            let mut game = game(driver, rescuer, prevent);
            game.players[1].battle.push(instance(21, &PARTNER));
            game.players[1].hand.push(DNA.number.into());
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            if prevent {
                assert_eq!(
                    choose(&mut engine, SHIELD.number),
                    StepResult::AwaitDecision
                );
            }
            assert!(matches!(
                engine.decision().unwrap().kind,
                DecisionKind::Optional { .. }
            ));
            if accept {
                let DecisionKind::ChooseGrouped {
                    options, groups, ..
                } = engine.decision().unwrap().kind.selection_kind()
                else {
                    panic!("expected DNA selection");
                };
                let answer = crate::cards::common::dna_grouped_answer(
                    options,
                    groups,
                    DNA.number,
                    &[number, PARTNER.number],
                );
                engine = Engine::restore(engine.snapshot(), &registry);
                let result = engine.answer_choice(answer);
                if result == StepResult::AwaitDecision {
                    assert!(matches!(
                        engine.decision().unwrap().kind,
                        DecisionKind::OrderCards { .. }
                    ));
                    assert_eq!(
                        engine.answer_choice(Answer::Indices(vec![0, 1])),
                        StepResult::Idle
                    );
                } else {
                    assert_eq!(result, StepResult::Idle);
                }
                let survivor = engine.committed().players[1]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().is_some_and(|c| c == DNA.number))
                    .unwrap();
                assert_ne!(survivor.iid, 20);
                assert_ne!(survivor.iid, 21);
                assert!(engine.committed().players[1].trash.is_empty());
                assert!(
                    !engine.committed().players[1]
                        .hand
                        .iter()
                        .any(|c| c == number)
                );
            } else {
                assert_eq!(
                    engine.answer_choice(Answer::Bool(false)),
                    StepResult::Idle,
                    "declining once must finish the leave"
                );
                assert!(
                    !engine.committed().players[1]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20)
                );
            }
        }
    }
}

#[test]
fn would_leave_self_expired_installation_does_not_spend_the_surviving_grants_opt() {
    static GRANTED: CardDef = CardDef {
        effects: &[Effect::new(
            (effect(When::WouldLeaveSelf, ActiveAt::Granted, observe)).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 1,
                ..(effect(When::WouldLeaveSelf, ActiveAt::Granted, observe)).definition()
            },
        )],
        ..body("T-SELF-GRANTED-OPT")
    };
    static ATTACKER: CardDef = CardDef {
        dp: CardNumber::new(12000),
        ..body("T-SELF-EXPIRY-ATTACKER")
    };
    let registry = Registry::new(vec![&KILL, &FILL, &SHIELD, &GRANTED, &ATTACKER]);
    for used_copy in [0, 1] {
        let mut game = game(&ATTACKER, &FILL, true);
        game.players[0].battle.push(instance(2, &KILL));
        game.players[1].battle[0].suspended = true;
        for expires in [
            crate::DurationData::UntilEndOfAttack(1),
            crate::DurationData::Permanent,
        ] {
            game.players[1].battle[0].installed.push(Installed {
                display_origin: None,
                id: 0,
                source: GRANTED.number.into(),
                effect_idx: 0,
                expires,
                granter: Some(1),
                granted_source: None,
            });
        }
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20)
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            choose_copy(&mut engine, GRANTED.number, used_copy),
            StepResult::AwaitDecision
        );
        assert_eq!(
            choose(&mut engine, SHIELD.number),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(engine.committed().players[1].battle[0].installed.len(), 1);
        engine = Engine::restore(engine.snapshot(), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        if used_copy == 0 {
            assert_eq!(
                choose(&mut engine, GRANTED.number),
                StepResult::AwaitDecision
            );
        }
        assert!(matches!(
            engine.decision().unwrap().kind,
            DecisionKind::YesNo
        ));
        assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(
            engine.committed().players[1].hand.len(),
            if used_copy == 0 { 2 } else { 1 }
        );
    }
}

#[test]
fn would_leave_self_failed_reserved_play_preserves_the_original_copys_opt() {
    static EXPENSIVE: CardDef = CardDef {
        play_cost: CardNumber::new(20),
        effects: COPY_OPT.effects,
        ..body(COPY_OPT.number)
    };
    static PAY_AND_KILL: CardDef = CardDef {
        effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
            Ok(crate::OutcomeData::then_sequence(
                vec![crate::OpData::PlayUnderCardAsDigimon {
                    card: crate::SelectedUnderCardData::test_selected(
                        ctx.game.test_reference(20),
                        0,
                    ),
                    payment: Payment::PrintedCost { discount: 0 },
                    trigger_on_play: true,
                    then_grant: None,
                }],
                |ctx, _| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            ))
        })],
        ..body("T-SELF-PAY-AND-KILL")
    };
    let registry = Registry::new(vec![&AGAIN_COPY, &PAY_AND_KILL, &FILL, &SHIELD, &EXPENSIVE]);
    let mut game = game(&AGAIN_COPY, &FILL, true);
    game.players[0].battle.push(instance(2, &PAY_AND_KILL));
    game.players[1].battle[0]
        .stack_mut()
        .insert(0, EXPENSIVE.number.into());
    let saved = serde_json::to_string(&game).unwrap();
    let mut engine = Engine::new(serde_json::from_str(&saved).unwrap(), &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        choose(&mut engine, EXPENSIVE.number),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 2 }),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        engine.decision().unwrap().kind,
        DecisionKind::YesNo
    ));
    assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
    assert_eq!(engine.committed().players[1].hand.len(), 1);
    assert_eq!(
        engine.committed().players[1].battle[0].stack(),
        vec![EXPENSIVE.number.to_string(), FILL.number.to_string()]
    );
}

#[test]
fn would_leave_self_copy_limits_reset_on_turn_change() {
    let registry = Registry::new(vec![&AGAIN_COPY, &FILL, &SHIELD, &COPY_OPT]);
    let mut game = game(&AGAIN_COPY, &FILL, true);
    game.players[0].deck = vec![FILL.number.into(); 8];
    game.players[1].battle[0]
        .stack_mut()
        .insert(0, COPY_OPT.number.into());
    let mut engine = Engine::new(game, &registry);
    for turn in 0..2 {
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            choose(&mut engine, COPY_OPT.number),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(
            engine
                .committed()
                .used_counts()
                .iter()
                .find(|((_, card, index), _)| card == COPY_OPT.number && *index == 0)
                .map(|(_, count)| count),
            Some(&1)
        );
        if turn == 0 {
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
        }
    }
    assert_eq!(engine.committed().players[1].hand.len(), 3);
}

#[test]
fn would_leave_self_reinserted_copy_is_new_and_does_not_inherit_a_shifted_copys_use() {
    static RECYCLE: CardDef = CardDef {
        effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
            let returned = usize::from(
                ctx.game
                    .instance(&ctx.game.test_reference(1))
                    .is_some_and(|i| i.suspended()),
            );
            Ok(crate::OutcomeData::then_sequence(
                vec![crate::OpData::ReturnDigivolutionCardToHand {
                    card: crate::SelectedUnderCardData::test_selected(
                        ctx.game.test_reference(20),
                        returned,
                    ),
                    to_deck_bottom: false,
                }],
                |ctx, _| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::PlaceHandCardUnderAsDigivolution {
                            host: ctx.game.test_reference(20),
                            hand_index: 1,
                            bottom: true,
                        }],
                        |ctx, _| {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                iid: ctx.game.test_reference(20),
                            }]))
                        },
                    ))
                },
            ))
        })],
        ..body("T-SELF-RECYCLE")
    };
    for returned in [0, 1] {
        let registry = Registry::new(vec![&AGAIN_COPY, &RECYCLE, &FILL, &SHIELD, &COPY_OPT]);
        let mut game = game(&AGAIN_COPY, &FILL, true);
        game.players[0].battle[0].suspended = returned == 1;
        game.players[0].battle.push(instance(2, &RECYCLE));
        *game.players[1].battle[0].stack_mut() = vec![
            COPY_OPT.number.into(),
            COPY_OPT.number.into(),
            FILL.number.into(),
        ];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            choose(&mut engine, COPY_OPT.number),
            StepResult::AwaitDecision
        );
        assert_eq!(
            choose(&mut engine, SHIELD.number),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            choose(&mut engine, COPY_OPT.number),
            StepResult::AwaitDecision
        );
        if returned == 0 {
            assert_eq!(
                choose(&mut engine, COPY_OPT.number),
                StepResult::AwaitDecision
            );
        }
        assert!(matches!(
            engine.decision().unwrap().kind,
            DecisionKind::YesNo
        ));
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(
            engine.committed().players[1].hand.len(),
            if returned == 0 { 3 } else { 2 }
        );
    }
}

#[test]
fn would_leave_self_timing_alias_spends_the_same_copy_across_causes_and_restore() {
    static ALIASED: CardDef = CardDef {
        effects: {
            static BOX_0: EffectBox = EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(|ctx| match &ctx.event {
                    crate::LiveEvent::WouldLeaveBoard { members } => members
                        .iter()
                        .any(|m| Some(m.iid.clone()) != ctx.self_iid.clone()),
                    _ => true,
                })),
                run: observe,
            };
            &[
                BOX_0.at(When::WouldLeaveBoard),
                BOX_0.at(When::WouldLeaveSelf),
            ]
        },
        ..body("T-SELF-ALIASED-OPT")
    };
    static KILL_OTHER: CardDef = CardDef {
        effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                iid: ctx.game.test_reference(21),
            }]))
        })],
        ..body("T-SELF-KILL-OTHER")
    };
    let registry = Registry::new(vec![&KILL_OTHER, &BOUNCE, &FILL, &ALIASED]);
    for accept_other in [false, true] {
        let mut game = game(&KILL_OTHER, &ALIASED, false);
        game.players[0].battle.push(instance(2, &BOUNCE));
        game.players[1].battle.push(instance(21, &FILL));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Bool(accept_other)),
            StepResult::Idle
        );
        assert_eq!(
            engine.committed().players[1].hand.len(),
            usize::from(accept_other)
        );
        let saved = serde_json::to_string(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
        let result = engine.act(Action::ActivateMain { iid: 2 });
        if accept_other {
            assert_eq!(
                result,
                StepResult::Idle,
                "the alias already spent this copy's OPT"
            );
        } else {
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        }
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(
            engine.committed().players[1].hand,
            vec![FILL.number.to_string(), ALIASED.number.to_string()]
        );
        assert_eq!(engine.committed().used_counts().values().sum::<u8>(), 1);
    }
}

#[test]
fn would_leave_self_rule_link_trim_preserves_the_surviving_copys_opt() {
    static LINK_OPT: CardDef = CardDef {
        effects: &[Effect::new(
            (effect(When::WouldLeaveSelf, ActiveAt::Link, observe)).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 1,
                ..(effect(When::WouldLeaveSelf, ActiveAt::Link, observe)).definition()
            },
        )],
        ..body("T-SELF-LINK-OPT")
    };
    static CAPACITY: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Keyword(Property::LinkPlus(1))]
            }),
        }],
        ..body("T-SELF-LINK-CAPACITY")
    };
    static LOWER_LIMIT: CardDef = CardDef {
        effects: &[effect(When::Main, ActiveAt::Top, |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::ReturnDigivolutionCardToHand {
                    card: crate::SelectedUnderCardData::test_selected(
                        ctx.game.test_reference(20),
                        0,
                    ),
                    to_deck_bottom: false,
                },
            ]))
        })],
        ..body("T-SELF-LOWER-LINK-LIMIT")
    };
    let registry = Registry::new(vec![
        &AGAIN_COPY,
        &LOWER_LIMIT,
        &CAPACITY,
        &LINK_OPT,
        &FILL,
        &SHIELD,
    ]);
    for removed in [0, 1] {
        let mut game = game(&AGAIN_COPY, &FILL, true);
        game.players[0].battle.push(instance(2, &LOWER_LIMIT));
        game.players[1].battle[0]
            .stack_mut()
            .insert(0, CAPACITY.number.into());
        game.players[1].battle[0].links = vec![LINK_OPT.number.into(); 2];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            choose(&mut engine, LINK_OPT.number),
            StepResult::AwaitDecision
        );
        assert_eq!(
            choose(&mut engine, SHIELD.number),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            engine.decision().unwrap().kind,
            DecisionKind::ChooseCards { .. }
        ));
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![removed])),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[1].battle[0].links.len(), 1);
        assert_eq!(
            engine.committed().players[1].trash,
            vec![LINK_OPT.number.to_string()]
        );
        engine = Engine::restore(engine.snapshot(), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        if removed == 0 {
            assert_eq!(
                choose(&mut engine, LINK_OPT.number),
                StepResult::AwaitDecision
            );
        }
        assert!(matches!(
            engine.decision().unwrap().kind,
            DecisionKind::YesNo
        ));
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(
            engine.committed().players[1]
                .hand
                .iter()
                .filter(|c| *c == FILL.number)
                .count(),
            if removed == 0 { 2 } else { 1 }
        );
    }
}
