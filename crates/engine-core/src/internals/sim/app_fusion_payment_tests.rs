use super::*;

static COST: PromptRef = PromptRef::new(
    "Pay the reduction cost?",
    "軽減コストを支払う？",
    "支付減費成本？",
    "支付减费成本？",
);
static AFTER: PromptRef = PromptRef::new(
    "Continue after the cost?",
    "コスト後に続ける？",
    "成本後繼續？",
    "成本后继续？",
);
static TAIL: PromptRef =
    PromptRef::new("Gain 1 memory?", "メモリー+1？", "記憶體+1？", "内存值+1？");
const fn body(number: &'static str, name: &'static str) -> CardDef {
    CardDef {
        number,
        name,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    }
}
// Possible host tops retain ＜Link +2＞ so §17 overflow choices do not obscure payment tests.
static BASE: CardDef = CardDef {
    properties: &[Property::LinkPlus(2)],
    ..body("T-AF-BASE", "App source")
};
static LINK: CardDef = body("T-AF-LINK", "App material");
static COPY: CardDef = body("T-AF-COPY", "App material");
static OTHER: CardDef = CardDef {
    properties: &[Property::LinkPlus(2)],
    ..body("T-AF-OTHER", "Other material")
};
static INTO: CardDef = CardDef {
    properties: &[Property::LinkPlus(2)],
    app_fusion: &[
        AppFusionReq {
            from_name: "App source",
            link_card: "App material",
            cost: 11,
        },
        AppFusionReq {
            from_name: "Other material",
            link_card: "App material",
            cost: 0,
        },
    ],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    ..body("T-AF-INTO", "App destination")
};
fn after(ctx: &Ctx, _: &crate::AppliedData<crate::CardIdentities>) -> RunResult {
    let _ = ctx.pick_yesno_prompt(&AFTER)?;
    Ok(crate::OutcomeData::Nothing)
}
static REDUCER: CardDef = CardDef {
    number: "T-AF-REDUCER",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.pick_yesno_prompt(&COST)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(3),
                    }],
                    |ctx, _| {
                        let _ = ctx.pick_yesno_prompt(&AFTER)?;
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![],
                            replace: crate::ReplaceData::ReduceDigivolveCost(2),
                        }))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
static SHIFT: CardDef = CardDef {
    number: "T-AF-SHIFT",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.pick_yesno_prompt(&COST)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashLinkAt {
                        iid: ctx.game.test_reference(1),
                        index: 0,
                    }],
                    after,
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
static REMOVE: CardDef = CardDef {
    number: "T-AF-REMOVE",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.pick_yesno_prompt(&COST)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::TrashLinkAt {
                        iid: ctx.game.test_reference(1),
                        index: 1,
                    }],
                    after,
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
static DELETE: CardDef = CardDef {
    number: "T-AF-DELETE",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.pick_yesno_prompt(&COST)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }],
                    after,
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
static CHANGE: CardDef = CardDef {
    number: "T-AF-CHANGE",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if !ctx.pick_yesno_prompt(&COST)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::PlaceOwnTopStackAsBottomDigivolution {
                        iid: ctx.game.test_reference(1),
                    }],
                    after,
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
static HIDDEN: CardDef = CardDef {
    number: "T-AF-HIDDEN",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }],
                    |ctx, _| {
                        let _ = ctx.pick_yesno_prompt(&AFTER)?;
                        Ok(crate::OutcomeData::Nothing)
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
static OPPONENT: CardDef = CardDef {
    number: "T-AF-OPPONENT",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let _ = ctx.pick_yesno_for_prompt(1 - ctx.controller, &AFTER)?;
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..CardDef::EMPTY
};
static LOCK: CardDef = CardDef {
    number: "T-AF-LOCK",
    card_type: CardType::Tamer,
    rules: &[RuleEffect {
        active_at: ActiveAt::Top,
        turn: TurnScope::OpponentTurn,
        lock: RuleLock::OpponentDigivolveCostReduction,
        condition: RuleEffect::UNCONDITIONAL,
    }],
    ..CardDef::EMPTY
};
static SURCHARGE: CardDef = CardDef {
    opponent_digivolve_surcharge: 1,
    ..body("T-AF-SURCHARGE", "Surcharge material")
};
static DRIVER: CardDef = CardDef {
    number: "T-AF-DRIVER",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let source = if ctx.game.own_hand().iter().any(|card| card == INTO.number) {
                    AppFuseSource::Hand(1)
                } else {
                    AppFuseSource::Trash { trash: 1 }
                };
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::AppFusionByEffect {
                        player: ctx.controller,
                        target: ctx.game.test_reference(1),
                        source,
                        link_from: ctx.game.test_reference(1),
                    }],
                    |ctx, _| {
                        Ok(crate::OutcomeData::Sequence(
                            if ctx.pick_yesno_prompt(&TAIL)? {
                                vec![crate::OpData::GainMemory {
                                    player: ctx.controller,
                                    delta: 1,
                                }]
                            } else {
                                vec![]
                            },
                        ))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
fn registry() -> Registry {
    Registry::new(vec![
        &BASE, &LINK, &COPY, &OTHER, &INTO, &REDUCER, &SHIFT, &REMOVE, &DELETE, &CHANGE, &HIDDEN,
        &OPPONENT, &DRIVER, &LOCK, &SURCHARGE,
    ])
}
fn board(observer: Option<&CardDef>, trash: bool, player: Pid, memory: i32) -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn = player;
    g.turn_count = 5;
    g.memory = if player == 0 { memory } else { -memory };
    g.next_iid = 20;
    g.players[player].battle = vec![
        Instance::new(1, vec![BASE.number.into()]),
        Instance::new(2, vec![BASE.number.into()]),
        Instance::new(4, vec![DRIVER.number.into()]),
    ];
    g.players[player].battle[0].links =
        vec![OTHER.number.into(), LINK.number.into(), COPY.number.into()];
    if let Some(observer) = observer {
        g.players[player]
            .battle
            .push(Instance::new(3, vec![observer.number.into()]));
    }
    g.players[player].hand = vec![OTHER.number.into()];
    g.players[player].trash = vec![OTHER.number.into()];
    if trash {
        g.players[player].trash.push(INTO.number.into());
    } else {
        g.players[player].hand.push(INTO.number.into());
    }
    g.players[0].deck = vec![OTHER.number.into(); 5];
    g.players[1].deck = vec![OTHER.number.into(); 5];
    g
}
fn source(trash: bool) -> AppFuseSource {
    if trash {
        AppFuseSource::Trash { trash: 1 }
    } else {
        AppFuseSource::Hand(1)
    }
}

#[test]
fn app_fusion_initial_proof_uses_native_cost_origin_payer_and_unknown() {
    let reg = registry();
    for player in [0, 1] {
        for trash in [false, true] {
            let g = board(None, trash, player, 0);
            let before = serde_json::to_value(&g).unwrap();
            assert!(!Sim::effect_app_fusion_allows(
                crate::Board::full(&g, player),
                &reg,
                source(trash),
                1,
                1,
                None
            ));
            if !trash {
                assert!(
                    Sim::effect_hand_digivolution_allows(
                        crate::Board::full(&g, player),
                        &reg,
                        1,
                        1,
                        Payment::FULL,
                        None
                    ),
                    "ordinary zero line cannot pay AppFusion eleven"
                );
                assert!(!Sim::declaration_payment_allows(
                    &g,
                    &reg,
                    &Action::AppFusion {
                        player,
                        hand_idx: 1,
                        target: 1,
                        link_from: 1
                    }
                ));
            }
            assert!(!Sim::effect_app_fusion_allows(
                crate::Board::full(&g, 1 - player),
                &reg,
                source(trash),
                1,
                1,
                None
            ));
            assert_eq!(serde_json::to_value(&g).unwrap(), before);
            for observer in [&REDUCER, &HIDDEN, &OPPONENT] {
                let mut g = board(Some(observer), trash, player, 0);
                assert!(Sim::effect_app_fusion_allows(
                    crate::Board::full(&g, player),
                    &reg,
                    source(trash),
                    1,
                    1,
                    None
                ));
                if observer.number == REDUCER.number {
                    g.players[player].battle.last_mut().unwrap().suspended = true;
                    assert!(
                        !Sim::effect_app_fusion_allows(
                            crate::Board::full(&g, player),
                            &reg,
                            source(trash),
                            1,
                            1,
                            None
                        ),
                        "failed Suspend must not earn a reduction"
                    );
                }
            }
        }
    }
}

#[test]
fn app_fusion_action_and_effect_prepare_before_materials_pay_once_and_restore() {
    let reg = registry();
    for effect in [false, true] {
        let mut e = Engine::new(board(Some(&REDUCER), false, 0, 9), &reg);
        let action = if effect {
            Action::ActivateMain { iid: 4 }
        } else {
            Action::AppFusion {
                player: 0,
                hand_idx: 1,
                target: 1,
                link_from: 1,
            }
        };
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(COST.text())
        );
        assert_eq!(e.game().players[0].battle[0].stack(), [BASE.number]);
        assert_eq!(
            e.game().players[0].battle[0].links,
            [OTHER.number, LINK.number, COPY.number]
        );
        assert!(
            !e.game().players[0]
                .hand
                .iter()
                .any(|card| card.number() == INTO.number)
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(AFTER.text())
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        );
        assert_eq!(e.game().memory, 9);
        let mut restored = Engine::restore(e.snapshot(), &reg);
        for engine in [&mut e, &mut restored] {
            let r = engine.answer_choice(Answer::Bool(false));
            if effect {
                assert_eq!(r, StepResult::AwaitDecision);
                assert_eq!(
                    engine.decision().unwrap().prompt.label.as_ref(),
                    Some(TAIL.text())
                );
                assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
            } else {
                assert_eq!(r, StepResult::Idle);
            }
            let g = engine.committed();
            assert_eq!(g.memory, 0);
            assert_eq!(
                g.players[0].battle[0].stack(),
                [BASE.number, LINK.number, INTO.number]
            );
            assert_eq!(g.players[0].battle[0].links, [OTHER.number, COPY.number]);
            assert_eq!(g.players[0].hand, [OTHER.number, OTHER.number]);
            assert_eq!(g.players[0].deck.len(), 4);
        }
        assert_eq!(
            serde_json::to_value(e.committed()).unwrap(),
            serde_json::to_value(restored.committed()).unwrap()
        );
    }
}

#[test]
fn app_fusion_original_link_survives_shift_but_cannot_be_rebound_after_paid_cost() {
    let reg = registry();
    for observer in [&SHIFT, &REMOVE, &DELETE, &CHANGE] {
        for trash in [false, true] {
            let mut g = board(Some(observer), trash, 0, 10);
            g.next_digivolve_discount = 4;
            if observer.number == CHANGE.number {
                g.players[0].battle[0]
                    .stack_mut()
                    .insert(0, OTHER.number.into());
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 4 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(COST.text())
            );
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(AFTER.text())
            );
            e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                e.answer_choice(Answer::Bool(false)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(TAIL.text())
            );
            assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
            let g = e.committed();
            if observer.number == SHIFT.number {
                assert_eq!(
                    g.players[0].battle[0].stack(),
                    [BASE.number, LINK.number, INTO.number]
                );
                assert_eq!(g.players[0].battle[0].links, [COPY.number]);
                assert_eq!(g.memory, 3);
                assert_eq!(g.next_digivolve_discount, 0);
            } else {
                assert!(
                    g.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .is_none_or(|i| i.stack_top().is_some_and(|card| card != INTO.number))
                );
                assert_eq!(
                    g.players[0]
                        .hand
                        .iter()
                        .any(|card| card.number() == INTO.number),
                    !trash
                );
                assert_eq!(
                    g.players[0]
                        .trash
                        .iter()
                        .any(|card| card.number() == INTO.number),
                    trash
                );
                if observer.number != DELETE.number {
                    assert!(
                        g.players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .links
                            .iter()
                            .any(|card| card.number() == COPY.number)
                    );
                } else {
                    assert!(!g.players[0].battle.iter().any(|i| i.iid == 1));
                }
                assert_eq!(g.memory, 10);
                assert_eq!(g.next_digivolve_discount, 4);
            }
        }
    }
}

#[test]
fn app_fusion_failed_would_cost_pays_full_price_and_unpayable_keeps_materials() {
    let reg = registry();
    for trash in [false, true] {
        for memory in [0, 10] {
            let mut g = board(Some(&REDUCER), trash, 0, memory);
            g.players[0].battle.last_mut().unwrap().suspended = true;
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 4 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(COST.text())
            );
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(TAIL.text())
            );
            e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
            let g = e.committed();
            assert_eq!(g.memory, if memory == 0 { 0 } else { -1 });
            assert_eq!(
                g.players[0].battle[0]
                    .stack()
                    .last()
                    .is_some_and(|card| card == INTO.number),
                memory == 10
            );
            assert_eq!(
                g.players[0].battle[0]
                    .links
                    .iter()
                    .any(|card| card.number() == LINK.number),
                memory == 0
            );
            assert_eq!(
                g.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == INTO.number),
                !trash && memory == 0
            );
            assert_eq!(
                g.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == INTO.number),
                trash && memory == 0
            );
            assert_eq!(g.players[0].deck.len(), if memory == 0 { 5 } else { 4 });
        }
    }
}

#[test]
fn app_fusion_native_payment_keeps_unpayable_one_shots_and_player_one_conservation() {
    let reg = registry();
    for player in [0, 1] {
        for trash in [false, true] {
            for memory in [-10, 10] {
                let mut g = board(None, trash, player, memory);
                g.next_digivolve_discount = 4;
                let mut sim = Sim::new(&mut g, &reg, &[]);
                assert_eq!(
                    sim.app_fusion_by_effect(player, source(trash), 1, 1, 0)
                        .unwrap(),
                    memory == 10
                );
                assert_eq!(
                    crate::memory_from(&*sim.game, player),
                    if memory == 10 { 3 } else { -10 }
                );
                assert_eq!(
                    sim.game.next_digivolve_discount,
                    if memory == 10 { 0 } else { 4 }
                );
                assert_eq!(
                    sim.game.players[player].battle[0]
                        .links
                        .iter()
                        .any(|card| card.number() == LINK.number),
                    memory == -10
                );
                assert_eq!(
                    sim.game.players[player]
                        .hand
                        .iter()
                        .any(|card| card.number() == INTO.number),
                    !trash && memory == -10
                );
                assert_eq!(
                    sim.game.players[player]
                        .trash
                        .iter()
                        .any(|card| card.number() == INTO.number),
                    trash && memory == -10
                );
                if memory == -10 {
                    let zone = if trash {
                        ZoneId::Trash(player)
                    } else {
                        ZoneId::Hand(player)
                    };
                    assert!(
                        sim.decisions
                            .information
                            .capture(&*sim.game, zone, 1)
                            .is_some_and(|identity| identity.is_public()),
                        "failed revealed source stays known"
                    );
                }
            }
        }
    }
}

#[test]
fn app_fusion_prices_increases_and_suppression_on_the_actual_board() {
    let reg = registry();
    for player in [0, 1] {
        for trash in [false, true] {
            let mut g = board(Some(&REDUCER), trash, player, 0);
            g.next_digivolve_discount = 4;
            g.players[1 - player]
                .battle
                .push(Instance::new(9, vec![LOCK.number.into()]));
            assert!(
                !Sim::effect_app_fusion_allows(
                    crate::Board::full(&g, player),
                    &reg,
                    source(trash),
                    1,
                    1,
                    None
                ),
                "native reduction and stored discount cannot pay through the lock"
            );
            let answers = [Answer::Bool(true), Answer::Bool(false)];
            let mut sim = Sim::new(&mut g, &reg, &answers);
            assert!(
                !sim.app_fusion_by_effect(player, source(trash), 1, 1, 0)
                    .unwrap()
            );
            assert_eq!(crate::memory_from(&*sim.game, player), 0);
            assert!(
                sim.game.players[player]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .unwrap()
                    .suspended
            );
            assert_eq!(
                sim.game.players[player]
                    .hand
                    .iter()
                    .any(|card| card.number() == INTO.number),
                !trash
            );
            assert_eq!(
                sim.game.players[player]
                    .trash
                    .iter()
                    .any(|card| card.number() == INTO.number),
                trash
            );
            assert_eq!(sim.game.next_digivolve_discount, 4);
            drop(sim);
            for memory in [1, 2] {
                let mut g = board(None, trash, player, memory);
                g.players[1 - player].battle.push(Instance::new(
                    9,
                    vec![SURCHARGE.number.into(), BASE.number.into()],
                ));
                assert_eq!(
                    Sim::effect_app_fusion_allows(
                        crate::Board::full(&g, player),
                        &reg,
                        source(trash),
                        1,
                        1,
                        None
                    ),
                    memory == 2
                );
                let mut sim = Sim::new(&mut g, &reg, &[]);
                assert_eq!(
                    sim.app_fusion_by_effect(player, source(trash), 1, 1, 0)
                        .unwrap(),
                    memory == 2
                );
                assert_eq!(
                    crate::memory_from(&*sim.game, player),
                    if memory == 2 { -10 } else { 1 }
                );
            }
        }
    }
}
