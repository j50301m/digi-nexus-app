use crate::*;

const BAGRA: CardDef = CardDef {
    number: "T-OFFER-BAGRA",
    name: "Bagra",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::BAGRA_ARMY],
    ..CardDef::EMPTY
};

fn board(count: usize) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 3;
    game.memory = 10;
    game.next_iid = 100;
    game.players[0].hand = vec!["BT10-084".into()];
    game.players[0].trash = vec![BAGRA.number.into(); count];
    for side in &mut game.players {
        side.deck = vec![BAGRA.number.into(); 10];
        side.security = vec![BAGRA.number.into(); 5];
    }
    game
}

#[test]
fn optional_selection_fixed_count_is_atomic_and_replayable() {
    let catalog = card_registry();
    let registry = Registry::new(vec![catalog.get("BT10-084").unwrap(), &BAGRA]);
    for count in [1, 2, 3] {
        let mut engine = Engine::new(board(count), &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let decision = engine.decision().unwrap().clone();
        let DecisionKind::Optional { selection } = &decision.kind else {
            panic!("expected a single optional selection: {decision:?}");
        };
        let cap = count.min(2) as u8;
        assert!(
            matches!(**selection, DecisionKind::ChooseCards { min, max, .. } if min == cap && max == cap)
        );
        assert_eq!(decision.prompt.intent, PickIntent::MayActivate);
        assert!(!decision.prompt.counter_window);
        assert_eq!(
            engine.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![99]))))),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision().unwrap(), &decision);
        if count > 1 {
            assert_eq!(
                engine.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))),
                StepResult::AwaitDecision
            );
            assert_eq!(engine.decision().unwrap(), &decision);
        }
        let tape = serde_json::to_string(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_str(&tape).unwrap(), &registry);
        assert_eq!(restored.decision(), engine.decision());
        assert_eq!(restored.resume(Answer::Optional(None)), StepResult::Idle);
        assert_eq!(restored.committed().players[0].battle.len(), 1);
        assert_eq!(restored.committed().players[0].trash.len(), count);
        assert_eq!(
            engine.resume(Answer::Optional(Some(Box::new(Answer::Indices(
                (0..usize::from(cap)).collect()
            ))))),
            StepResult::Idle
        );
        assert_eq!(
            engine.committed().players[0].battle.len(),
            1 + usize::from(cap)
        );
        assert_eq!(
            engine.committed().players[0].trash.len(),
            count - usize::from(cap)
        );
    }
}

static PICK: PromptRef = PromptRef::fixture(PromptText::new(
    "Choose a card",
    "カードを選ぶ",
    "選擇卡片",
    "选择卡片",
));
static STEP: CardDef = CardDef {
    number: "T-OPTIONAL-STEP",
    name: "Optional step",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let selected = ctx.optional_selection(&PICK, |ctx| {
                    ctx.pick_from_cards_prompt(vec![BAGRA.number.into()], 0, 1, &PICK)
                })?;
                let delta = match selected {
                    None => 1,
                    Some(cards) if cards.is_empty() => 2,
                    Some(_) => 3,
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn main_board(card: &str) -> Game {
    let mut game = board(0);
    game.memory = 0;
    game.players[0].hand.clear();
    game.players[0]
        .battle
        .push(Instance::new(1, vec![card.into()]));
    game
}

#[test]
fn declined_step_and_accepted_empty_selection_keep_distinct_independent_tails() {
    let registry = Registry::new(vec![&STEP, &BAGRA]);
    for (answer, memory) in [
        (Answer::Optional(None), 1),
        (Answer::Optional(Some(Box::new(Answer::Indices(vec![])))), 2),
        (
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            3,
        ),
    ] {
        let mut engine = Engine::new(main_board(STEP.number), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let decision = engine.decision().unwrap().clone();
        assert_eq!(decision.prompt.intent, PickIntent::OptionalStep);
        assert_eq!(
            engine.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![99]))))),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision(), Some(&decision));
        assert_eq!(engine.resume(answer), StepResult::Idle);
        assert_eq!(engine.committed().memory, memory);
        assert!(
            !legal_actions(engine.committed(), &registry)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the already activated effect uses its once-per-turn allowance even when its optional step is declined"
        );
    }
}

static FIXED: CardDef = CardDef {
    number: "T-OPTIONAL-FIXED",
    name: "Fixed processing",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                ctx.activate_selection(&PICK, |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                })
                .map(|result| result.unwrap_or(crate::OutcomeData::Nothing))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn fixed_processing_still_requires_explicit_confirmation_or_decline() {
    let registry = Registry::new(vec![&FIXED, &BAGRA]);
    for accept in [false, true] {
        let mut engine = Engine::new(main_board(FIXED.number), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            engine.decision().unwrap().kind.selection_kind(),
            DecisionKind::Confirm
        ));
        assert_eq!(engine.committed().memory, 0);
        let answer = Answer::Optional(accept.then(|| Box::new(Answer::Bool(true))));
        assert_eq!(engine.resume(answer), StepResult::Idle);
        assert_eq!(engine.committed().memory, i32::from(accept));
    }
}

#[test]
fn security_inspection_waits_for_permission_before_showing_candidates() {
    let catalog = card_registry();
    let registry = Registry::new(vec![catalog.get("BT11-042").unwrap(), &BAGRA]);
    let mut game = main_board(BAGRA.number);
    game.memory = 5;
    game.players[0].hand.push("BT11-042".into());
    game.players[0].security = vec![
        SecCard::down("BT11-042".into()),
        SecCard::down(BAGRA.number.into()),
    ];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1
        }),
        StepResult::AwaitDecision
    );
    let decision = engine.decision().unwrap();
    assert_eq!(decision.kind, DecisionKind::YesNo);
    assert!(decision.prompt.revealed.is_empty());
    assert_eq!(engine.resume(Answer::Bool(true)), StepResult::AwaitDecision);
    let decision = engine.decision().unwrap();
    assert!(matches!(decision.kind, DecisionKind::ChooseCards { .. }));
    assert_eq!(decision.chooser, 0);
    assert!(decision.prompt.inspection.is_some());
}

static KILLER: CardDef = CardDef {
    number: "T-CHOICE-KILLER",
    name: "Killer",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(1),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static HYBRID: CardDef = CardDef {
    number: "T-CHOICE-HYBRID",
    name: "Hybrid",
    form: Form::Hybrid,
    ..BAGRA
};
static TAMER: CardDef = CardDef {
    number: "T-CHOICE-TAMER",
    name: "Tamer",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn declining_beowolfmons_play_still_offers_the_whole_placement_cost() {
    let catalog = card_registry();
    let registry = Registry::new(vec![
        catalog.get("AD1-015").unwrap(),
        &KILLER,
        &HYBRID,
        &TAMER,
        &BAGRA,
    ]);
    let mut game = main_board("AD1-015");
    game.turn = 1;
    game.memory = -5;
    game.players[0]
        .battle
        .push(Instance::new(2, vec![TAMER.number.into()]));
    game.players[0].hand = vec![HYBRID.number.into(), TAMER.number.into()];
    game.players[1].hand = vec![KILLER.number.into()];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::PlayFromHand { player: 1, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        engine.decision().unwrap().kind.selection_kind(),
        DecisionKind::ChooseCards { .. }
    ));
    assert_eq!(
        engine.resume(Answer::Optional(None)),
        StepResult::AwaitDecision
    );
    let decision = engine.decision().unwrap().clone();
    let DecisionKind::ChooseMaterials {
        options,
        requirements,
        ..
    } = decision.kind.selection_kind()
    else {
        panic!("{decision:?}");
    };
    assert_eq!(
        options,
        &vec![HYBRID.number.to_string(), TAMER.number.to_string()]
    );
    assert_eq!(requirements.len(), 2);
    assert_eq!(
        engine.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.decision(), Some(&decision));
    assert_eq!(
        engine.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![
            0, 1
        ]))))),
        StepResult::Idle
    );
    assert_eq!(
        engine.committed().players[0].battle.len(),
        1,
        "the declined Tamer was not played"
    );
    assert_eq!(
        engine.committed().players[0].battle[0].stack(),
        vec![HYBRID.number, TAMER.number]
    );
    assert_eq!(
        engine.committed().players[0].hand.len(),
        3,
        "the other Tamer remains in hand, followed by Draw 2"
    );
}

static BLUE: CardDef = CardDef {
    number: "T-CHOICE-BLUE",
    colors: &[Color::Blue],
    ..BAGRA
};
static GREEN: CardDef = CardDef {
    number: "T-CHOICE-GREEN",
    colors: &[Color::Green],
    ..BAGRA
};
static PARTITION: CardDef = CardDef {
    number: "T-CHOICE-PARTITION",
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
    ..BAGRA
};

#[test]
fn partition_selects_both_printed_roles_at_once_or_declines_the_whole_set() {
    let registry = Registry::new(vec![&PARTITION, &BLUE, &GREEN, &BAGRA, &KILLER]);
    for decline in [false, true] {
        let mut game = board(0);
        game.turn = 1;
        game.memory = -5;
        game.players[0].hand.clear();
        game.players[0].battle.push(Instance::new(
            1,
            vec![
                BLUE.number.into(),
                GREEN.number.into(),
                PARTITION.number.into(),
            ],
        ));
        game.players[1].hand = vec![KILLER.number.into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::AwaitDecision
        );
        let decision = engine.decision().unwrap().clone();
        assert!(matches!(
            decision.kind,
            DecisionKind::ChooseMaterials {
                min: 2,
                optional: true,
                ..
            }
        ));
        assert_eq!(
            engine.resume(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision(), Some(&decision));
        assert_eq!(
            engine.resume(Answer::Indices(if decline { vec![] } else { vec![0, 1] })),
            StepResult::Idle
        );
        assert_eq!(
            engine.committed().players[0].battle.len(),
            if decline { 0 } else { 2 }
        );
    }
}

static TOP: PromptRef = PromptRef::fixture(PromptText::new("Top", "上", "上方", "上方"));
static BOTTOM: PromptRef = PromptRef::fixture(PromptText::new("Bottom", "下", "下方", "下方"));
static PLACER: CardDef = CardDef {
    number: "T-CHOICE-PLACER",
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &EffectStage::By(CostClause {
                clause: CostClauseId::By(0),
                offer: CostOffer::Optional(&PICK),
                payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
                    distinct_numbers: false,
                    sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
                    accept: |_| true,
                    count: CostCardCount::OptionalExact(2),
                    pick: CostMixedCardPick::Together(&PICK),
                    host: CostPlacementHost::OwnDigimon(&PICK),
                    position: CostPlacementPosition::Choose {
                        prompt: &PICK,
                        top: &TOP,
                        bottom: &BOTTOM,
                    },
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                }),
            }),
        },
    )],
    ..BAGRA
};

#[test]
fn placement_confirms_cards_destination_and_each_position_in_one_answer() {
    let registry = Registry::new(vec![&PLACER, &BLUE, &GREEN]);
    let mut game = main_board(PLACER.number);
    game.players[0].hand = vec![BLUE.number.into()];
    game.players[0].trash = vec![GREEN.number.into()];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let decision = engine.decision().unwrap().clone();
    let DecisionKind::ChooseMaterials { options, min, .. } = decision.kind.selection_kind() else {
        panic!("{decision:?}");
    };
    assert_eq!(*min, 3);
    assert_eq!(
        options,
        &vec![
            BLUE.number.to_string(),
            GREEN.number.into(),
            BLUE.number.into(),
            GREEN.number.into(),
            PLACER.number.into()
        ]
    );
    for invalid in [vec![], vec![0, 2, 4], vec![0, 1], vec![0, 1, 2, 4]] {
        assert_eq!(
            engine.resume(Answer::Optional(Some(Box::new(Answer::Indices(invalid))))),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision(), Some(&decision));
        assert_eq!(engine.committed().players[0].battle[0].stack().len(), 1);
    }
    assert_eq!(
        engine.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![
            0, 3, 4
        ]))))),
        StepResult::Idle
    );
    assert_eq!(
        engine.committed().players[0].battle[0].stack(),
        vec![GREEN.number, BLUE.number, PLACER.number]
    );
    assert_eq!(engine.committed().memory, 1);
    assert!(engine.committed().players[0].hand.is_empty());
    assert!(engine.committed().players[0].trash.is_empty());
}

fn optional_memory(ctx: &ActivationCtx) -> RunResult {
    ctx.activate_selection(&PICK, |ctx| {
        ctx.pick_from_cards_prompt(ctx.game.own_hand().to_vec(), 1, 1, &PICK)?;
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(crate::OutcomeData::Nothing))
}
static TWO_OFFERS: CardDef = CardDef {
    number: "T-CHOICE-TWO-OFFERS",
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: optional_memory,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: optional_memory,
            },
        ),
    ],
    ..BAGRA
};

#[test]
fn pending_menu_acceptance_and_batch_skip_use_the_same_optional_scope() {
    let registry = Registry::new(vec![&TWO_OFFERS, &BAGRA]);
    let mut game = board(0);
    game.players[0].hand = vec![
        TWO_OFFERS.number.into(),
        BAGRA.number.into(),
        BAGRA.number.into(),
    ];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind else {
        panic!("pending menu");
    };
    assert_eq!(options.len(), 2);
    let mut skipped = Engine::restore(engine.snapshot(), &registry);
    assert_eq!(skipped.resume(Answer::Number(3)), StepResult::AwaitDecision);
    assert_eq!(skipped.resume(Answer::Number(2)), StepResult::Idle);
    assert_eq!(skipped.committed().memory, 6);
    assert_eq!(engine.resume(Answer::Number(0)), StepResult::AwaitDecision);
    let selected = engine.decision().unwrap().clone();
    assert!(matches!(
        selected.kind,
        DecisionKind::ChooseCards { min: 1, max: 1, .. }
    ));
    assert_eq!(
        engine.resume(Answer::Indices(vec![99])),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.decision(), Some(&selected));
    let mut restored = Engine::restore(engine.snapshot(), &registry);
    assert_eq!(restored.decision(), Some(&selected));
    assert_eq!(
        restored.resume(Answer::Indices(vec![1])),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        restored.decision().unwrap().kind,
        DecisionKind::Optional { .. }
    ));
    assert_eq!(restored.resume(Answer::Optional(None)), StepResult::Idle);
    assert_eq!(restored.committed().memory, 7);
}

static DISTINCT_PLACER: CardDef = CardDef {
    number: "T-DISTINCT-NUMBERS",
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(CostClause {
                clause: CostClauseId::By(0),
                offer: CostOffer::Optional(&PICK),
                payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
                    distinct_numbers: true,
                    sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
                    accept: |_| true,
                    count: CostCardCount::OptionalExact(2),
                    pick: CostMixedCardPick::Together(&PICK),
                    host: CostPlacementHost::This,
                    position: CostPlacementPosition::Bottom,
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                }),
            }),
        },
    )],
    ..BAGRA
};

#[test]
fn distinct_number_cost_checks_availability_and_rejects_an_alias_pair() {
    let mut cards = crate::cards::all_cards();
    cards.push(&DISTINCT_PLACER);
    let registry = Registry::new(cards);
    let mut game = main_board(DISTINCT_PLACER.number);
    game.players[0].hand = vec!["RB1-004".into(), "P-009".into()];
    let mut engine = Engine::new(game.clone(), &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle
    );
    assert_eq!(engine.committed().memory, 0);
    assert_eq!(engine.committed().players[0].hand.len(), 2);
    game.players[0].hand.push("ST1-03".into());
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let decision = engine.decision().unwrap().clone();
    assert_eq!(
        engine.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![
            0, 1
        ]))))),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.decision(), Some(&decision));
    assert_eq!(
        engine.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![
            0, 2
        ]))))),
        StepResult::Idle
    );
    assert_eq!(engine.committed().memory, 1);
    assert_eq!(
        engine.committed().players[0].hand,
        vec!["P-009".to_string()]
    );
    assert!(
        engine.committed().players[0].battle[0]
            .stack()
            .contains(&"RB1-004".to_string())
    );
}
