//! Synthetic cross-role fixtures; real-card coverage is in EX13-036.
use crate::cards::prelude::ops_or_nothing;
use crate::*;
const DIGIMON: CardDef = CardDef {
    card_type: CardType::Digimon,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    ..CardDef::EMPTY
};
static MATERIAL: CardDef = CardDef {
    number: "T550-MATERIAL",
    ..DIGIMON
};
static COVER: CardDef = CardDef {
    number: "T550-COVER",
    ..DIGIMON
};
fn invoke(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::ActivateOwnSecurityEffectBox {
            iid: ctx.game.test_reference(1),
        },
    ]))
}
fn child(ctx: &Ctx) -> RunResult {
    assert!(matches!(&(ctx.event), crate::LiveEvent::InvokedSecurity {
            iid: expected_instance_0
        } if expected_instance_0.eq(&ctx.game.test_reference(1))));
    assert_eq!(ctx.self_iid.clone(), Some(ctx.game.test_reference(1)));
    let iid = ctx.pick_digimon_prompt(
        crate::FilterData::opponent_digimon(),
        false,
        &crate::decision::prompt::catalog::ex13_036::REDUCE,
    )?;
    Ok(ops_or_nothing(
        iid.map(|iid| crate::OpData::Delete { iid })
            .into_iter()
            .collect(),
    ))
}
static SHARED: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| child(ctx),
};
static ACTOR: CardDef = CardDef {
    number: "T550-ACTOR",
    effects: &[SHARED.at_security()],
    ..DIGIMON
};
static DRIVER: CardDef = CardDef {
    number: "T550-DRIVER",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| invoke(ctx),
        },
    )],
    ..CardDef::EMPTY
};
static OBSERVER: CardDef = CardDef {
    number: "T550-OBSERVER",
    card_type: CardType::Tamer,
    effects: &[
        Effect::new(
            When::WhenOwnSecurityChecked,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 7,
                        },
                    ]))
                },
            },
        ),
        Effect::new(
            When::AnyPlayedOrAnyDigivolved,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 7,
                        },
                    ]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};
static MULTIPLE: CardDef = CardDef {
    number: "T550-MULTIPLE",
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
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
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 2,
                        },
                    ]))
                },
            },
        ),
    ],
    ..DIGIMON
};
static LEAVING: CardDef = CardDef {
    number: "T550-LEAVING",
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(me) = ctx.self_iid.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::Delete { iid: me.clone() }],
                    |ctx, _| {
                        let iid = ctx.pick_digimon_prompt(
                            crate::FilterData::opponent_digimon(),
                            false,
                            &crate::decision::prompt::catalog::ex13_036::REDUCE,
                        )?;
                        Ok(ops_or_nothing(
                            iid.map(|iid| crate::OpData::Delete { iid })
                                .into_iter()
                                .collect(),
                        ))
                    },
                ))
            },
        },
    )],
    ..DIGIMON
};
static IMMUNE: CardDef = CardDef {
    number: "T550-IMMUNE",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GrantImmunity {
                        targets: vec![ctx.game.test_reference(2)],
                        immunity: Immunity::OpponentDigimonEffects,
                        duration: crate::DurationData::ThisTurn,
                    },
                    crate::OpData::ActivateOwnSecurityEffectBox {
                        iid: ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    card_type: CardType::Tamer,
    ..CardDef::EMPTY
};
static TWINS: CardDef = CardDef {
    number: "T550-TWINS",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ActivateOwnSecurityEffectBox {
                        iid: ctx.game.test_reference(1),
                    },
                    crate::OpData::ActivateOwnSecurityEffectBox {
                        iid: ctx.game.test_reference(3),
                    },
                ]))
            },
        },
    )],
    card_type: CardType::Tamer,
    ..CardDef::EMPTY
};
static ONCE: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    },
};
static CAPPED: CardDef = CardDef {
    number: "T550-CAPPED",
    effects: &[ONCE.at(When::Main), ONCE.at_security()],
    ..DIGIMON
};
static OPTIONAL: CardDef = CardDef {
    number: "T550-OPTIONAL",
    effects: &[Effect::staged(
        When::Security,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(CostClause {
                clause: CostClauseId::By(0),
                offer: CostOffer::Optional(&crate::decision::prompt::catalog::ex13_036::PAY),
                payment: CostPlan::One(CostPart::TrashSecurityTop {
                    opponent: false,
                    count: 1,
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                }),
            }),
        },
    )],
    ..DIGIMON
};
fn setup(actor: &'static CardDef, driver: &'static CardDef) -> (Game, Registry) {
    let registry = Registry::new(vec![actor, driver, &MATERIAL, &COVER, &OBSERVER]);
    let mut players = [Player::default(), Player::default()];
    for p in &mut players {
        p.deck = vec![MATERIAL.number.into(); 8];
        p.security = vec![SecCard::down(MATERIAL.number.into()); 3];
    }
    players[0].battle = vec![
        Instance::new(1, vec![actor.number.into()]),
        Instance::new(9, vec![driver.number.into()]),
        Instance::new(8, vec![OBSERVER.number.into()]),
    ];
    players[1].battle = vec![Instance::new(2, vec![MATERIAL.number.into()])];
    let mut game = Game::from_players(players);
    game.phase = Phase::Main;
    game.memory = 5;
    game.turn_count = 3;
    game.ensure_next_iid(100);
    (game, registry)
}
fn restore_answer<'a>(engine: &mut Engine<'a>, registry: &'a Registry, answer: Answer) {
    let snap = serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap();
    let restored = Engine::restore(snap, registry);
    assert_eq!(restored.decision(), engine.decision());
    *engine = restored;
    let before = engine.decision().cloned();
    assert!(!matches!(
        engine.answer_choice(answer),
        StepResult::Failed(_)
    ));
    assert_ne!(engine.decision(), before.as_ref());
}
#[test]
fn security_role_invokes_inline_with_child_pick_and_no_check_observer() {
    let (game, registry) = setup(&ACTOR, &DRIVER);
    let initial = game.clone();
    let mut engine = Engine::new(game, &registry);
    engine.act(Action::ActivateMain { iid: 9 });
    let decision = engine.decision().unwrap();
    assert!(matches!(
        decision.kind.selection_kind(),
        DecisionKind::ChooseDigimon { .. }
    ));
    assert_eq!(decision.prompt.source.as_deref(), Some(ACTOR.number));
    restore_answer(&mut engine, &registry, Answer::Iids(vec![2]));
    assert!(engine.game().players[1].battle.is_empty());
    assert_eq!(engine.game().memory, 5);
    assert_eq!(engine.game().players[0].security.len(), 3);
    let log = engine.event_log().project(EventViewer::Public);
    assert!(
        !log.iter()
            .any(|e| matches!(e, ClientEvent::SecurityChecked { .. }))
    );
    let mut replay = Engine::new(initial, &registry);
    replay.act(Action::ActivateMain { iid: 9 });
    replay.answer_choice(Answer::Iids(vec![2]));
    assert_eq!(
        serde_json::to_value(replay.snapshot()).unwrap(),
        serde_json::to_value(engine.snapshot()).unwrap()
    );
}
#[test]
fn absent_buried_facedown_and_suppressed_boxes_do_not_run() {
    for variant in 0..5 {
        let (mut game, registry) = setup(&ACTOR, &DRIVER);
        match variant {
            0 => game.players[0].battle.remove(0),
            1 => {
                game.players[0].battle[0]
                    .stack_mut()
                    .push(COVER.number.into());
                Instance::new(100, vec![])
            }
            2 => {
                game.players[0].battle[0].stack_mut()[0] = StackCard::down(ACTOR.number.into());
                Instance::new(100, vec![])
            }
            3 => {
                game.security_effects_suppressed_by = Some(1);
                Instance::new(100, vec![])
            }
            _ => {
                let instance = game.players[0].battle.remove(0);
                game.players[0].breeding.push(instance);
                Instance::new(100, vec![])
            }
        };
        let mut engine = Engine::new(game, &registry);
        engine.act(Action::ActivateMain { iid: 9 });
        assert!(engine.decision().is_none());
        assert_eq!(engine.game().players[1].battle.len(), 1);
        assert_eq!(engine.game().memory, 5);
    }
}
#[test]
fn multiple_security_boxes_choose_exactly_one_and_restore() {
    for mode in 0..2 {
        let (game, registry) = setup(&MULTIPLE, &DRIVER);
        let mut engine = Engine::new(game, &registry);
        engine.act(Action::ActivateMain { iid: 9 });
        assert!(matches!(
            engine.decision().unwrap().kind.selection_kind(),
            DecisionKind::ChooseMode { .. }
        ));
        restore_answer(&mut engine, &registry, Answer::Number(mode));
        assert_eq!(engine.game().memory, 6 + mode);
    }
}
#[test]
fn shared_allowance_tracks_box_and_physical_copy() {
    let (game, registry) = setup(&CAPPED, &DRIVER);
    let mut engine = Engine::new(game, &registry);
    engine.act(Action::ActivateMain { iid: 1 });
    assert_eq!(engine.game().players[0].hand.len(), 1);
    engine.act(Action::ActivateMain { iid: 9 });
    assert!(engine.decision().is_none());
    assert_eq!(engine.game().players[0].hand.len(), 1);
    let (mut game, registry) = setup(&CAPPED, &TWINS);
    game.players[0]
        .battle
        .push(Instance::new(3, vec![CAPPED.number.into()]));
    let mut engine = Engine::new(game, &registry);
    engine.act(Action::ActivateMain { iid: 9 });
    assert_eq!(engine.game().players[0].hand.len(), 2);
}
#[test]
fn invoked_optional_cost_can_decline_a_mandatory_invoker() {
    let (game, registry) = setup(&OPTIONAL, &DRIVER);
    let mut engine = Engine::new(game, &registry);
    engine.act(Action::ActivateMain { iid: 9 });
    restore_answer(&mut engine, &registry, Answer::Bool(false));
    assert_eq!(engine.game().players[0].security.len(), 3);
    assert!(engine.game().players[0].hand.is_empty());
}
#[test]
fn source_remains_a_digimon_effect_after_its_own_removal() {
    for actor in [&ACTOR, &LEAVING] {
        let (game, registry) = setup(actor, &IMMUNE);
        let mut engine = Engine::new(game, &registry);
        engine.act(Action::ActivateMain { iid: 9 });
        restore_answer(&mut engine, &registry, Answer::Iids(vec![2]));
        assert_eq!(engine.game().players[1].battle.len(), 1);
        if actor.number == LEAVING.number {
            assert!(!engine.game().players[0].battle.iter().any(|i| i.iid == 1));
        }
    }
}
