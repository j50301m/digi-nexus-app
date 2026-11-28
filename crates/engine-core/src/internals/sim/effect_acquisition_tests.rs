//! Synthetic cards below are mechanism controls, not implementations of BT26-032/060/080.
use crate::card_query::NameRef;
use crate::*;

fn game(stack: &[&str]) -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 2;
    game.memory = 10;
    game.next_iid = 20;
    game.players[0].battle = vec![Instance::new(
        1,
        stack.iter().map(|c| (*c).into()).collect(),
    )];
    for player in &mut game.players {
        player.deck = vec!["ST1-03".into(); 20];
        player.security = vec![SecCard::down("ST1-03".into()); 5];
    }
    game
}

fn settle(engine: &mut Engine<'_>, result: StepResult) {
    settle_with_reaction(engine, result, -1);
}
fn settle_with_reaction(engine: &mut Engine<'_>, mut result: StepResult, reaction: i32) {
    for _ in 0..30 {
        if result == StepResult::Idle {
            return;
        }
        assert_eq!(result, StepResult::AwaitDecision);
        let answer = match engine.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { .. } | DecisionKind::ChooseMode { .. } => {
                Answer::Number(0)
            }
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseDigimon { options, .. } => Answer::Iids(vec![options[0]]),
            DecisionKind::ChooseReaction { .. } => Answer::Number(reaction),
            other => panic!("unexpected decision: {other:?}"),
        };
        result = engine.resume(engine.decision().unwrap().kind.selected_answer(answer));
    }
    panic!("resolution did not settle");
}

static DONOR_NAME: NameRef = NameRef::test_exact("ドナー");
static DONOR: CardDef = CardDef {
    number: "T-ACQ-DONOR",
    name: "ドナー",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    properties: &[
        Property::Blocker,
        Property::DigiBurst(2),
        Property::Digisorption(2),
        Property::Succession {
            name: &DONOR_NAME,
            level: None,
        },
    ],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(2000)]),
        },
    ],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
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
        },
    )],
    ..CardDef::EMPTY
};
static HIGHER: CardDef = CardDef {
    number: "T-ACQ-HIGHER",
    dp: CardNumber::new(11000),
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..DONOR
};
static WRONG_NAME: CardDef = CardDef {
    number: "T-ACQ-WRONG",
    name: "ドナーX",
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..DONOR
};
static WRONG_LEVEL: CardDef = CardDef {
    number: "T-ACQ-LV5",
    level: CardNumber::new(5),
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..DONOR
};
static ALIAS: CardDef = CardDef {
    number: "T-ACQ-ALIAS",
    name: "別名",
    also_named: &["ドナー"],
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..DONOR
};
static HOST: CardDef = CardDef {
    number: "T-ACQ-HOST",
    name: "キャリア",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(7),
    dp: CardNumber::new(10000),
    properties: &[Property::Succession {
        name: &DONOR_NAME,
        level: Some(6),
    }],
    ..CardDef::EMPTY
};

#[test]
fn topmost_matching_source_excludes_other_names_levels_and_facedown_cards() {
    let registry = Registry::new(vec![
        &DONOR,
        &HIGHER,
        &WRONG_NAME,
        &WRONG_LEVEL,
        &ALIAS,
        &HOST,
    ]);
    for above in ["T-ACQ-WRONG", "T-ACQ-LV5"] {
        let state = game(&["T-ACQ-DONOR", above, "T-ACQ-HOST"]);
        assert!(
            legal_actions(&state, &registry)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
        );
        assert_eq!(
            player_view(&state, 0, &registry)
                .expect("board query settles")
                .players[0]
                .battle[0]
                .effective_dp,
            Some(15000)
        );
    }
    let state = game(&["T-ACQ-DONOR", "T-ACQ-HIGHER", "T-ACQ-HOST"]);
    assert_eq!(
        player_view(&state, 0, &registry)
            .expect("board query settles")
            .players[0]
            .battle[0]
            .effective_dp,
        Some(15000),
        "only one upper +1000, each printed inherited +2000"
    );
    let state = game(&["T-ACQ-ALIAS", "T-ACQ-HOST"]);
    assert_eq!(
        player_view(&state, 0, &registry)
            .expect("board query settles")
            .players[0]
            .battle[0]
            .effective_dp,
        Some(13000),
        "Rule name participates in matching, not effect copying"
    );
    let mut state = game(&["T-ACQ-DONOR", "T-ACQ-HOST"]);
    state.players[0].battle[0].stack[0].face_down = true;
    assert_eq!(
        player_view(&state, 0, &registry)
            .expect("board query settles")
            .players[0]
            .battle[0]
            .effective_dp,
        Some(10000)
    );
    assert!(
        !legal_actions(&state, &registry)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
    );
}

#[test]
fn spent_physical_source_stays_spent_when_covered_then_revealed_again() {
    let registry = Registry::new(vec![
        &DONOR,
        &HIGHER,
        &HOST,
        crate::cards::all_cards()
            .into_iter()
            .find(|c| c.number == "ST1-03")
            .unwrap(),
    ]);
    let mut engine = Engine::new(game(&["T-ACQ-DONOR", "T-ACQ-HOST"]), &registry);
    let result = engine.act(Action::ActivateMain { iid: 1 });
    settle(&mut engine, result);
    assert_eq!(engine.committed().players[0].hand.len(), 1);
    assert!(
        !legal_actions(engine.committed(), &registry)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
    );
    let mut state = engine.committed().clone();
    state.players[0].battle[0]
        .stack
        .insert(1, StackCard::up("T-ACQ-HIGHER".into()));
    let mut engine = Engine::new(state, &registry);
    let result = engine.act(Action::ActivateMain { iid: 1 });
    settle(&mut engine, result);
    assert_eq!(
        engine.committed().players[0].hand.len(),
        2,
        "different physical donor has its own OPT"
    );
    let mut state = engine.committed().clone();
    state.players[0].battle[0].stack.remove(1);
    let saved = serde_json::to_vec(&Engine::new(state, &registry).snapshot()).unwrap();
    let restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
    assert!(
        !legal_actions(restored.committed(), &registry)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
        "restoring the old source does not reset its OPT"
    );
}

static TURN_DONOR: CardDef = CardDef {
    number: "T-ACQ-TURNS",
    name: "ターン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    traits: &[crate::TypeTrait::BAGRA_ARMY],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 4,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};
static TURN_HOST: CardDef = CardDef {
    number: "T-ACQ-TURNHOST",
    colors: &[Color::Purple],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(6),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    properties: &[],
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        donors: EffectDonors::Traits {
            traits: &["バグラ軍"],
            level: Some(6),
        },
        subset: EffectSubset::AllTurns,
    }],
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..HOST
};
#[test]
fn explicit_all_turns_is_independent_of_trigger_timing() {
    let mut cards = crate::cards::all_cards();
    cards.extend([&TURN_DONOR, &TURN_HOST]);
    let registry = Registry::new(cards);
    let mut state = game(&["T-ACQ-TURNS"]);
    state.players[0].hand = vec!["T-ACQ-TURNHOST".into()];
    let mut engine = Engine::new(state, &registry);
    let result = engine.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    settle(&mut engine, result);
    assert_eq!(
        engine.committed().players[0].hand.len(),
        2,
        "evolution draw plus gained explicit All Turns effect"
    );
    let result = engine.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    settle(&mut engine, result);
    assert_eq!(
        engine.committed().players[0].hand.len(),
        2,
        "Your Turn suspension effect must not be acquired"
    );
}

#[test]
fn named_absorption_keeps_upper_passives_and_two_physical_copies() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut state = game(&["BT9-023", "BT10-011", "BT10-011"]);
    state.players[0].battle[0].played_this_turn = false;
    assert!(
        player_view(&state, 0, &registry)
            .expect("board query settles")
            .players[0]
            .battle[0]
            .modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::Restrict(tag) if tag == "Unblockable")),
        "Gammamon upper Your Turn protection is acquired"
    );
    let state = game(&["BT8-008", "BT10-011", "BT10-011"]);
    let view = player_view(&state, 0, &registry).expect("board query settles");
    assert!(
        view.players[0].battle[0]
            .acquired_effects
            .iter()
            .any(|row| row.source == "BT8-008" && row.copies == 2)
    );
    let state = game(&["BT24-101", "BT24-101", "BT26-103"]);
    let view = player_view(&state, 0, &registry).expect("board query settles");
    assert_eq!(view.players[0].battle[0].acquired_effects.len(), 1);
    assert_eq!(view.players[0].battle[0].acquired_effects[0].position, 2);
}

#[test]
fn gained_gammamon_route_uses_its_actual_donor() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut state = game(&["BT21-010", "BT10-011", "BT21-028"]);
    state.players[0].hand = vec!["BT21-028".into()];
    state.players[0].security.truncate(2);
    let actions = legal_actions(&state, &registry).expect("board query settles");
    assert!(
        actions.iter().any(|action| matches!(
            action,
            Action::Digivolve {
                hand_idx: 0,
                target: 1,
                ..
            }
        )),
        "gained Gammamon effect supplies a Siriusmon route"
    );
    let mut engine = Engine::new(state, &registry);
    let result = engine.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    settle(&mut engine, result);
    assert_eq!(
        engine.committed().players[0].battle[0]
            .stack
            .last()
            .unwrap()
            .card
            .as_str(),
        "BT21-028"
    );
    assert_eq!(engine.committed().memory, 6);
}

static SUSPEND_DONOR: CardDef = CardDef {
    number: "T-ACQ-OLD",
    name: "ドナー",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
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
    )],
    ..CardDef::EMPTY
};
static SWAPPING_HOST: CardDef = CardDef {
    number: "T-ACQ-SWAP",
    name: "キャリア",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    properties: &[Property::Succession {
        name: &DONOR_NAME,
        level: Some(6),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceHandCardUnderAsDigivolution {
                        host: ctx
                            .self_iid
                            .clone()
                            .unwrap_or_else(|| ctx.game.test_reference(0)),
                        hand_index: 0,
                        bottom: false,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
#[test]
fn pending_old_source_is_lost_and_the_new_source_does_not_retroactively_trigger() {
    let mut cards = crate::cards::all_cards();
    cards.extend([&SUSPEND_DONOR, &SWAPPING_HOST]);
    let registry = Registry::new(cards);
    let mut state = game(&["T-ACQ-OLD", "T-ACQ-SWAP"]);
    state.players[0].hand = vec!["T-ACQ-OLD".into()];
    let mut engine = Engine::new(state, &registry);
    assert_eq!(
        engine.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::AwaitDecision
    );
    assert!(matches!(
        engine.decision().unwrap().kind,
        DecisionKind::ChoosePendingEffect { .. }
    ));
    let result = engine.resume(Answer::Number(0));
    settle(&mut engine, result);
    assert_eq!(
        engine.committed().memory,
        10,
        "Q1940 / §15-4-4: neither the lost old box nor the newly acquired box activates"
    );
    assert_eq!(engine.committed().players[0].battle[0].stack.len(), 3);
    assert!(engine.committed().players[0].hand.is_empty());
}

#[test]
fn succession_selectors_use_exact_names_and_level_scoped_contains() {
    static CERES: NameRef = NameRef::test_exact("ケレスモン");
    static BACCHUS: NameRef = NameRef::test_exact("バッカスモン");
    static CHRONO: NameRef = NameRef::test_contains("クロノモン");
    static CERES_CARD: CardDef = CardDef {
        number: "T-CERES",
        name: "ケレスモン",
        level: CardNumber::new(6),
        properties: &[Property::Blocker],
        card_type: CardType::Digimon,
        dp: CardNumber::new(12000),
        ..CardDef::EMPTY
    };
    static BACCHUS_CARD: CardDef = CardDef {
        number: "T-BACCHUS",
        name: "バッカスモン",
        level: CardNumber::new(6),
        properties: &[Property::Blocker],
        card_type: CardType::Digimon,
        dp: CardNumber::new(12000),
        ..CardDef::EMPTY
    };
    static CHRONO_CARD: CardDef = CardDef {
        number: "T-CHRONO",
        name: "クロノモン：ホーリーモード",
        level: CardNumber::new(6),
        properties: &[Property::Blocker],
        card_type: CardType::Digimon,
        dp: CardNumber::new(12000),
        ..CardDef::EMPTY
    };
    static CERES_HOST: CardDef = CardDef {
        number: "T-CERES-HOST",
        name: "キャリア",
        card_type: CardType::Digimon,
        dp: CardNumber::new(16000),
        properties: &[Property::Succession {
            name: &CERES,
            level: None,
        }],
        ..CardDef::EMPTY
    };
    static BACCHUS_HOST: CardDef = CardDef {
        number: "T-BACCHUS-HOST",
        name: "キャリア",
        card_type: CardType::Digimon,
        dp: CardNumber::new(16000),
        properties: &[Property::Succession {
            name: &BACCHUS,
            level: None,
        }],
        ..CardDef::EMPTY
    };
    static CHRONO_HOST: CardDef = CardDef {
        number: "T-CHRONO-HOST",
        name: "キャリア",
        card_type: CardType::Digimon,
        dp: CardNumber::new(16000),
        properties: &[Property::Succession {
            name: &CHRONO,
            level: Some(6),
        }],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![
        &CERES_CARD,
        &BACCHUS_CARD,
        &CHRONO_CARD,
        &CERES_HOST,
        &BACCHUS_HOST,
        &CHRONO_HOST,
    ]);
    for (donor, host) in [
        ("T-CERES", "T-CERES-HOST"),
        ("T-BACCHUS", "T-BACCHUS-HOST"),
        ("T-CHRONO", "T-CHRONO-HOST"),
    ] {
        let mut state = game(&[donor, host]);
        state.turn = 1;
        state.memory = 0;
        state.players[1].battle = vec![Instance::new(2, vec![donor.into()])];
        let mut engine = Engine::new(state, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options.contains(&1)),
            "acquired Blocker must offer the carrier"
        );
    }
}

#[test]
fn homeros_invokes_the_gained_jupitermon_box_with_actor_and_donor_provenance() {
    let registry = Registry::new(crate::cards::all_cards());
    let mut state = game(&["BT24-101", "BT26-103"]);
    state.players[0]
        .battle
        .push(Instance::new(3, vec!["BT24-102".into()]));
    state.players[1]
        .battle
        .push(Instance::new(2, vec!["ST1-06".into()]));
    let mut engine = Engine::new(state, &registry);
    let mut result = engine.act(Action::Pass);
    let mut saw_donor = false;
    for _ in 0..30 {
        if result == StepResult::Idle {
            break;
        }
        let decision = engine.decision().unwrap();
        if decision
            .prompt
            .effect_ref
            .as_ref()
            .is_some_and(|reference| reference.card == "BT24-101")
        {
            saw_donor = true;
            assert_eq!(decision.prompt.source.as_deref(), Some("BT26-103"));
            assert_eq!(decision.prompt.invoked_from.as_deref(), Some("BT24-101"));
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            let restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            assert_eq!(restored.decision(), engine.decision());
        }
        let answer = match decision.kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseDigimon { options, .. } => Answer::Iids(vec![options[0]]),
            DecisionKind::ChooseMode { .. } | DecisionKind::ChoosePendingEffect { .. } => {
                Answer::Number(0)
            }
            DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            other => panic!("unexpected {other:?}"),
        };
        result = engine.resume(engine.decision().unwrap().kind.selected_answer(answer));
    }
    assert_eq!(result, StepResult::Idle);
    assert!(
        saw_donor,
        "Q6945: Homeros can invoke the On Play box gained through Succession"
    );
}

#[test]
fn acquired_destination_limits_intersect_in_legal_evolution_actions() {
    let registry = Registry::new(crate::cards::all_cards());
    for (under, legal) in [
        (vec!["EX10-035"], vec![0]),
        (vec!["BT15-066"], vec![0, 1]),
        (vec!["EX10-035", "BT15-066"], vec![0]),
    ] {
        let mut stack = under;
        stack.push("BT12-072");
        let mut state = game(&stack);
        state.players[0].hand = vec!["BT15-102".into(), "BT5-111".into(), "BT26-103".into()];
        let actions = legal_actions(&state, &registry).expect("board query settles");
        for hand_index in 0..3 {
            assert_eq!(
                actions.iter().any(|a| matches!(a,
                    Action::Digivolve { target: 1, hand_idx: index, .. } if *index == hand_index
                )),
                legal.contains(&hand_index),
                "{stack:?}, target {hand_index}"
            );
        }
    }
}

#[test]
fn acquisition_excludes_ace_and_dual_rules_but_exposes_actual_keywords() {
    let registry = Registry::new(crate::cards::all_cards());
    let state = game(&["EX12-059", "BT12-072"]);
    assert!(crate::state::has_keyword(
        &state,
        &registry,
        1,
        Property::Reboot
    ));
    assert!(!crate::state::has_keyword(
        &state,
        &registry,
        1,
        Property::Overflow(4)
    ));
    let view = player_view(&state, 0, &registry).expect("board query settles");
    let acquired = &view.players[0].battle[0].acquired_effects;
    assert!(
        acquired
            .iter()
            .flat_map(|g| &g.effects)
            .any(|r| r.id == "upper-review")
    );
    let set = crate::card_def::EffectSet {
        definition: &DONOR,
        subset: EffectSubset::Upper,
    };
    assert!(
        !set.properties()
            .any(|(_, p)| matches!(p, Property::Succession { .. }))
    );
    static RULES: CardDef = CardDef {
        properties: &[
            Property::Overflow(4),
            Property::ArtsDigivolve,
            Property::Blocker,
        ],
        ..CardDef::EMPTY
    };
    let set = crate::card_def::EffectSet {
        definition: &RULES,
        subset: EffectSubset::Upper,
    };
    assert_eq!(
        set.properties().collect::<Vec<_>>(),
        vec![(2, Property::Blocker)]
    );
}

static MIDDLE: CardDef = CardDef {
    number: "T-ACQ-MIDDLE",
    name: "Middle",
    card_type: CardType::Digimon,
    dp: CardNumber::new(10000),
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        donors: EffectDonors::Names(AbsorbedNames::Exact(&["ドナー"])),
        subset: EffectSubset::Upper,
    }],
    ..CardDef::EMPTY
};
static PATH_HOST: CardDef = CardDef {
    number: "T-ACQ-PATH",
    name: "Paths",
    card_type: CardType::Digimon,
    dp: CardNumber::new(10000),
    effect_acquisitions: &[
        EffectAcquisition {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            donors: EffectDonors::Names(AbsorbedNames::Exact(&["Middle"])),
            subset: EffectSubset::Upper,
        },
        EffectAcquisition {
            active_at: ActiveAt::Inherited,
            turn: TurnScope::Always,
            donors: EffectDonors::Names(AbsorbedNames::Exact(&["Middle"])),
            subset: EffectSubset::Upper,
        },
    ],
    ..CardDef::EMPTY
};

#[test]
fn nested_acquisition_keeps_independent_allowances_across_save_and_source_loss() {
    let mut cards = crate::cards::all_cards();
    cards.extend([&DONOR, &MIDDLE, &PATH_HOST]);
    let registry = Registry::new(cards);
    let mut engine = Engine::new(
        game(&["T-ACQ-DONOR", "T-ACQ-MIDDLE", "T-ACQ-PATH", "T-ACQ-PATH"]),
        &registry,
    );
    for expected in 1..=2 {
        let result = engine.act(Action::ActivateMain { iid: 1 });
        settle(&mut engine, result);
        assert_eq!(engine.committed().players[0].hand.len(), expected);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
    }
    assert!(
        !legal_actions(engine.committed(), &registry)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
    );
    let mut state = engine.committed().clone();
    state.players[0].battle[0].stack.remove(1);
    assert!(
        !legal_actions(&state, &registry)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
    );
}

static MATERIAL_HOST: CardDef = CardDef {
    number: "T-ACQ-MATERIAL",
    name: "Material",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        donors: EffectDonors::Names(AbsorbedNames::Exact(&[
            "オメガシャウトモン",
            "ウイングドラモン",
            "ドナー",
        ])),
        subset: EffectSubset::Upper,
    }],
    ..CardDef::EMPTY
};

fn material_registry() -> Registry {
    let mut cards = crate::cards::all_cards();
    cards.extend([&MATERIAL_HOST, &DONOR]);
    Registry::new(cards)
}
#[test]
fn acquired_xros_alias_uses_the_live_upper_effect() {
    let registry = material_registry();
    let state = game(&["BT11-015", "T-ACQ-MATERIAL"]);
    let host = crate::state::FieldCard::at(&state, &registry, 1)
        .unwrap()
        .into_card();
    assert!(crate::card_def::RawCardFacts::xros_alias_is(
        &host,
        "シャウトモン"
    ));
}
#[test]
fn acquired_dna_treatment_uses_the_live_upper_effect() {
    let registry = material_registry();
    let mut state = game(&["BT20-025", "T-ACQ-MATERIAL"]);
    state.players[0]
        .battle
        .push(Instance::new(2, vec!["BT20-042".into()]));
    state.players[0].hand = vec!["EX3-074".into()];
    let sim = super::Sim::new(&mut state, &registry, &[]);
    assert_eq!(sim.reader().dna_cost_core(0, 0, [1, 2]), Some(0));
}
#[test]
fn acquired_detection_keywords_use_the_live_upper_effect() {
    let registry = material_registry();
    let state = game(&[DONOR.number, MATERIAL_HOST.number]);
    let host = crate::state::FieldCard::at(&state, &registry, 1).unwrap();
    assert!(crate::has_digiburst(&host));
    assert!(crate::has_digisorption(&host));
}

static MAIN_BURST_HOST: CardDef = CardDef {
    number: "T-ACQ-MAIN-BURST",
    properties: &[],
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        donors: EffectDonors::Names(AbsorbedNames::Exact(&["ライズグレイモン", "ドナー"])),
        subset: EffectSubset::Main,
    }],
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..HOST
};

#[test]
fn acquired_main_burst_keeps_its_keyword_and_budmon_bonus() {
    let mut cards = crate::cards::all_cards();
    cards.push(&MAIN_BURST_HOST);
    let registry = Registry::new(cards);
    let mut state = game(&["BT4-004", "BT4-017", MAIN_BURST_HOST.number]);
    state.players[0].hand = vec!["BT1-085".into()];
    let mut engine = Engine::new(state, &registry);
    // Q1151/1152: possession, not whether the burst can currently be paid.
    assert_eq!(
        player_view(engine.committed(), 0, &registry)
            .expect("board query settles")
            .players[0]
            .battle[0]
            .effective_dp,
        Some(11000)
    );
    assert!(crate::state::has_keyword(
        engine.committed(),
        &registry,
        1,
        Property::DigiBurst(2)
    ));
    let mut result = engine.act(Action::ActivateMain { iid: 1 });
    for _ in 0..10 {
        if result == StepResult::Idle {
            break;
        }
        assert_eq!(result, StepResult::AwaitDecision);
        let decision = engine.decision().unwrap();
        let answer = match decision.kind.selection_kind() {
            DecisionKind::ChooseCards { min, .. } => {
                Answer::Indices((0..usize::from((*min).max(1))).collect())
            }
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            other => panic!("unexpected burst decision: {other:?}"),
        };
        result = engine.resume(decision.kind.selected_answer(answer));
    }
    assert_eq!(result, StepResult::Idle);
    assert!(
        engine.committed().players[0]
            .battle
            .iter()
            .any(|instance| instance.top().is_some_and(|card| card == "BT1-085"))
    );
    assert_eq!(engine.committed().players[0].battle[0].stack.len(), 1);
    assert_eq!(
        player_view(engine.committed(), 0, &registry)
            .expect("board query settles")
            .players[0]
            .battle[0]
            .effective_dp,
        Some(10000)
    );
    let mut state = game(&["BT4-004", "BT4-017", MAIN_BURST_HOST.number]);
    state.players[0].battle[0].stack[1].face_down = true;
    assert_eq!(
        player_view(&state, 0, &registry)
            .expect("board query settles")
            .players[0]
            .battle[0]
            .effective_dp,
        Some(10000)
    );
}

#[test]
fn acquired_main_does_not_take_unrelated_donor_icons() {
    let registry = Registry::new(vec![&DONOR, &MAIN_BURST_HOST]);
    let state = game(&[DONOR.number, MAIN_BURST_HOST.number]);
    let host = crate::state::FieldCard::at(&state, &registry, 1).unwrap();
    assert!(!crate::has_digiburst(&host));
    assert!(!crate::has_digisorption(&host));
    assert!(!crate::state::has_keyword(
        &state,
        &registry,
        1,
        Property::Blocker
    ));
    assert!(
        legal_actions(&state, &registry)
            .expect("board query settles")
            .iter()
            .any(|action| matches!(action, Action::ActivateMain { iid: 1 }))
    );
}

static VARIABLE_BURST_HOST: CardDef = CardDef {
    number: "T-ACQ-VARIABLE-BURST",
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        donors: EffectDonors::Names(AbsorbedNames::Exact(&["ラセンモン"])),
        subset: EffectSubset::Main,
    }],
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..MAIN_BURST_HOST
};
static VARIABLE_BURST_FOE: CardDef = CardDef {
    number: "T-ACQ-BURST-FOE",
    name: "Target",
    dp: CardNumber::new(20000),
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(6),
    play_cost: CardNumber::new(12),
    ..CardDef::EMPTY
};

#[test]
fn acquired_variable_burst_keeps_its_keyword_actual_payment_and_source_loss() {
    let mut cards = crate::cards::all_cards();
    cards.extend([&VARIABLE_BURST_HOST, &VARIABLE_BURST_FOE]);
    let registry = Registry::new(cards);
    for count in [1, 2] {
        let mut state = game(&["BT4-004", "BT7-040", VARIABLE_BURST_HOST.number]);
        state.players[1].battle = vec![Instance::new(2, vec![VARIABLE_BURST_FOE.number.into()])];
        assert!(crate::state::has_keyword(
            &state,
            &registry,
            1,
            Property::DigiBurst(4)
        ));
        assert_eq!(crate::effective_dp(&state, &registry, 1), 11000);
        let mut engine = Engine::new(state, &registry);
        let mut result = engine.act(Action::ActivateMain { iid: 1 });
        for _ in 0..10 {
            if result == StepResult::Idle {
                break;
            }
            assert_eq!(result, StepResult::AwaitDecision);
            let decision = engine.decision().unwrap();
            let answer = match decision.kind.selection_kind() {
                DecisionKind::ChooseNumber { min, max, .. } => {
                    assert_eq!((*min, *max), (1, 2));
                    Answer::Number(count)
                }
                DecisionKind::ChooseCards { min, max, .. } => {
                    assert_eq!((*min, *max), (count as u8, count as u8));
                    Answer::Indices(if count == 1 { vec![1] } else { vec![0, 1] })
                }
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![2]),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected variable burst decision: {other:?}"),
            };
            result = engine.resume(decision.kind.selected_answer(answer));
        }
        assert_eq!(result, StepResult::Idle);
        let state = engine.committed();
        assert_eq!(
            crate::effective_dp(state, &registry, 2),
            20000 - 3000 * count
        );
        assert_eq!(
            state.players[0].battle[0].stack.len() - 1,
            2 - count as usize
        );
        assert_eq!(crate::effective_dp(state, &registry, 1), 10000);
        assert!(!crate::state::has_keyword(
            state,
            &registry,
            1,
            Property::DigiBurst(4)
        ));
        assert!(
            !legal_actions(state, &registry)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
    }
}

macro_rules! burst_zone_donor {
    ($number:literal, $location:expr) => {
        CardDef {
            number: $number,
            properties: &[Property::DigiBurst(2)],
            effects: &[Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: $location,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &EffectStage::By(CostClause {
                        clause: CostClauseId::DigiBurst,
                        offer: CostOffer::Required,
                        payment: CostPlan::One(CostPart::DigiBurst {
                            count: 2,
                            may_decline: false,
                        }),
                        benefit: &EffectStage::Process(|_, _| Ok(crate::OutcomeData::Nothing)),
                    }),
                },
            )],
            assembly: None,
            burst: None,
            link: None,
            dual: None,
            ..DONOR
        }
    };
}
static BURST_ZONE_DONORS: &[CardDef] = &[
    burst_zone_donor!("T-ACQ-BURST-HAND", EffectLocation::TestHand),
    burst_zone_donor!("T-ACQ-BURST-TRASH", EffectLocation::Trash),
    burst_zone_donor!("T-ACQ-BURST-INHERITED", EffectLocation::Inherited),
    burst_zone_donor!("T-ACQ-BURST-LINK", EffectLocation::Link),
    burst_zone_donor!("T-ACQ-BURST-SECURITY", EffectLocation::Security),
    burst_zone_donor!("T-ACQ-BURST-GRANTED", EffectLocation::Granted),
];

#[test]
fn acquired_burst_possession_is_separate_from_the_zone_that_can_activate_it() {
    for (index, donor) in BURST_ZONE_DONORS.iter().enumerate() {
        let registry = Registry::new(vec![donor, &MAIN_BURST_HOST]);
        let state = game(&[donor.number, MAIN_BURST_HOST.number]);
        assert_eq!(
            crate::state::has_keyword(&state, &registry, 1, Property::DigiBurst(2)),
            index < 2,
            "{}",
            donor.number
        );
        if index < 2 {
            assert!(
                !legal_actions(&state, &registry)
                    .expect("board query settles")
                    .contains(&Action::ActivateMain { iid: 1 })
            );
        }
    }
}

static MIXED_BURST_DONOR: CardDef = CardDef {
    number: "T-ACQ-MIXED-BURST",
    properties: &[
        Property::DigiBurst(2),
        Property::DigiBurst(3),
        Property::Blocker,
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::DigiBurst,
                    offer: CostOffer::Required,
                    payment: CostPlan::One(CostPart::DigiBurst {
                        count: 2,
                        may_decline: false,
                    }),
                    benefit: &EffectStage::Process(|_, _| Ok(crate::OutcomeData::Nothing)),
                }),
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::DigiBurst,
                    offer: CostOffer::Required,
                    payment: CostPlan::One(CostPart::DigiBurst {
                        count: 3,
                        may_decline: false,
                    }),
                    benefit: &EffectStage::Process(|_, _| Ok(crate::OutcomeData::Nothing)),
                }),
            },
        ),
    ],
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..DONOR
};

#[test]
fn acquired_burst_count_and_turn_subset_follow_the_same_box() {
    for (subset, expected) in [
        (EffectSubset::Main, vec![Property::DigiBurst(2)]),
        (EffectSubset::AllTurns, vec![Property::DigiBurst(3)]),
        (
            EffectSubset::Upper,
            vec![
                Property::DigiBurst(2),
                Property::DigiBurst(3),
                Property::Blocker,
            ],
        ),
    ] {
        let set = crate::card_def::EffectSet {
            definition: &MIXED_BURST_DONOR,
            subset,
        };
        assert_eq!(
            set.properties()
                .map(|(_, property)| property)
                .collect::<Vec<_>>(),
            expected
        );
    }
}

static OPTION_DONOR: CardDef = CardDef {
    number: "T-ACQ-OPTION",
    name: "ドナー",
    card_type: CardType::Option,
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, _| true),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![
                Modifier::Dp(-1000),
                Modifier::Keyword(Property::SecurityAttack(-1)),
            ]
        }),
    }],
    granted_board_effects: &[BoardEffectGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        side: GrantSide::Opponents,
        recipient: |_| true,
        grant_effect_idx: 0,
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Granted,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static IMMUNE_OPTION: CardDef = CardDef {
    number: "T-ACQ-IMM-OPTION",
    name: "Immune Option effects",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentOptionEffects)]
        }),
    }],
    ..CardDef::EMPTY
};
static IMMUNE_DIGIMON: CardDef = CardDef {
    number: "T-ACQ-IMM-DIGIMON",
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
        }),
    }],
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..IMMUNE_OPTION
};
static TYPE_HOST: CardDef = CardDef {
    number: "T-ACQ-TYPE",
    name: "Effect actor",
    card_type: CardType::Digimon,
    dp: CardNumber::new(10000),
    colors: &[Color::Red],
    level: CardNumber::new(6),
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        donors: EffectDonors::Names(AbsorbedNames::Exact(&["ドナー"])),
        subset: EffectSubset::Upper,
    }],
    ..CardDef::EMPTY
};
#[test]
fn acquired_persistent_keyword_and_board_grants_use_the_actual_granter_type() {
    let mut cards = crate::cards::all_cards();
    cards.extend([&OPTION_DONOR, &TYPE_HOST, &IMMUNE_OPTION, &IMMUNE_DIGIMON]);
    let registry = Registry::new(cards);
    for (recipient, expected_dp, expected_draw) in [
        (IMMUNE_OPTION.number, 9000, 1),
        (IMMUNE_DIGIMON.number, 10000, 0),
    ] {
        let mut state = game(&[OPTION_DONOR.number, TYPE_HOST.number]);
        state.turn = 1;
        state.memory = -10;
        state.players[1].battle = vec![Instance::new(2, vec![recipient.into()])];
        assert_eq!(
            crate::state::effective_dp(&state, &registry, 2),
            expected_dp
        );
        assert_eq!(
            crate::state::has_keyword(&state, &registry, 2, Property::SecurityAttack(-1)),
            expected_draw == 1
        );
        let mut engine = Engine::new(state, &registry);
        let result = engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        settle(&mut engine, result);
        assert_eq!(engine.committed().players[1].hand.len(), expected_draw);
    }
}

fn reviewed_passive_binding_is_valid(
    card: &'static CardDef,
    binding: PassiveEffectRef,
    section: EffectSection,
) -> bool {
    let active_at = match binding {
        PassiveEffectRef::Persistent(index) => {
            card.persistent.get(index).map(|entry| entry.active_at)
        }
        PassiveEffectRef::BattleMod(index) => {
            card.battle_mods.get(index).map(|entry| entry.active_at)
        }
        PassiveEffectRef::SecurityMod(index) => {
            card.security_mods.get(index).map(|entry| entry.active_at)
        }
        PassiveEffectRef::DigivolveGrant(index) => card
            .digivolve_grants
            .get(index)
            .map(|entry| entry.active_at),
        PassiveEffectRef::DigivolveCostMod(index) => card
            .digivolve_cost_mods
            .get(index)
            .map(|entry| entry.active_at),
        PassiveEffectRef::Rule(index) => card.rules.get(index).map(|entry| entry.active_at),
        PassiveEffectRef::BoardGrant(index) => card
            .granted_board_effects
            .get(index)
            .map(|entry| entry.active_at),
        PassiveEffectRef::Acquisition(index) => card
            .effect_acquisitions
            .get(index)
            .map(|entry| entry.active_at),
        PassiveEffectRef::Property(index) => {
            // A printed rule keyword stays visible without becoming acquirable.
            return section == EffectSection::Main && card.properties.get(index).is_some();
        }
        PassiveEffectRef::DigivolveInto(_)
        | PassiveEffectRef::XrosAlias(_)
        | PassiveEffectRef::DnaTreatAs(_)
        | PassiveEffectRef::LowLevelStackNames(_)
        | PassiveEffectRef::SecurityAttackerRestriction(_) => Some(ActiveAt::Top),
    };
    let expected = match active_at {
        // A face-up security aura is an upper printed box, not a security-check effect.
        Some(ActiveAt::Top | ActiveAt::Security) => EffectSection::Main,
        Some(ActiveAt::Inherited) => EffectSection::Inherited,
        _ => return false,
    };
    section == expected
        && crate::card_def::EffectSet {
            definition: card,
            subset: EffectSubset::Upper,
        }
        .includes_passive(binding)
}

#[test]
fn passive_bindings_keep_inherited_security_mods_in_their_printed_section() {
    let card = &crate::cards::card_p_120::CARD;
    let binding = PassiveEffectRef::SecurityMod(0);
    assert!(reviewed_passive_binding_is_valid(
        card,
        binding,
        EffectSection::Inherited
    ));
    assert!(!reviewed_passive_binding_is_valid(
        card,
        binding,
        EffectSection::Main
    ));
    assert!(!reviewed_passive_binding_is_valid(
        card,
        binding,
        EffectSection::Security
    ));
    assert!(!reviewed_passive_binding_is_valid(
        card,
        PassiveEffectRef::SecurityMod(1),
        EffectSection::Inherited
    ));
}

#[test]
fn printed_rule_keywords_remain_bindable_without_becoming_acquirable() {
    for card in [
        &crate::cards::card_ex13_065::CARD,
        &crate::cards::card_ex13_066::CARD,
    ] {
        let index = card
            .properties
            .iter()
            .position(|property| matches!(property, Property::ArtsDigivolve))
            .expect("printed Arts Digivolve");
        let binding = PassiveEffectRef::Property(index);
        assert!(reviewed_passive_binding_is_valid(
            card,
            binding,
            EffectSection::Main
        ));
        for section in [EffectSection::Inherited, EffectSection::Security] {
            assert!(!reviewed_passive_binding_is_valid(card, binding, section));
        }
        assert!(!reviewed_passive_binding_is_valid(
            card,
            PassiveEffectRef::Property(card.properties.len()),
            EffectSection::Main
        ));
        let upper = crate::card_def::EffectSet {
            definition: card,
            subset: EffectSubset::Upper,
        };
        assert!(!upper.includes_passive(binding));
        assert!(upper.includes_passive(PassiveEffectRef::Property(0)));
    }
}

#[test]
fn reviewed_passive_bindings_are_valid_and_every_upper_acquisition_is_present() {
    for card in crate::cards::all_cards() {
        for text in card.effect_texts {
            for binding in text.passive {
                assert!(
                    reviewed_passive_binding_is_valid(card, *binding, text.section),
                    "{}#{} invalid {binding:?} in {:?}",
                    card.number,
                    text.id,
                    text.section
                );
            }
        }
        for (index, acquisition) in card.effect_acquisitions.iter().enumerate() {
            if acquisition.active_at != ActiveAt::Top {
                continue;
            }
            assert!(
                card.effect_texts
                    .iter()
                    .any(|text| text.section == EffectSection::Main
                        && text.passive.contains(&PassiveEffectRef::Acquisition(index))),
                "{}: missing acquisition text {index}",
                card.number
            );
        }
    }
}

#[test]
fn reviewed_passive_bindings_reject_wrong_sections_and_missing_entries() {
    let remote = &crate::cards::card_bt26_100::CARD;
    for index in 0..2 {
        let binding = PassiveEffectRef::Persistent(index);
        assert!(reviewed_passive_binding_is_valid(
            remote,
            binding,
            EffectSection::Main
        ));
        for section in [EffectSection::Inherited, EffectSection::Security] {
            assert!(!reviewed_passive_binding_is_valid(remote, binding, section));
        }
    }
    assert!(!reviewed_passive_binding_is_valid(
        remote,
        PassiveEffectRef::Persistent(2),
        EffectSection::Main,
    ));
    for card in [
        &crate::cards::card_p_029::CARD,
        &crate::cards::card_p_030::CARD,
    ] {
        assert!(reviewed_passive_binding_is_valid(
            card,
            PassiveEffectRef::DigivolveCostMod(0),
            EffectSection::Inherited,
        ));
        assert!(!reviewed_passive_binding_is_valid(
            card,
            PassiveEffectRef::DigivolveCostMod(0),
            EffectSection::Main,
        ));
        assert!(!reviewed_passive_binding_is_valid(
            card,
            PassiveEffectRef::DigivolveCostMod(99),
            EffectSection::Inherited,
        ));
    }
    assert!(reviewed_passive_binding_is_valid(
        &DONOR,
        PassiveEffectRef::Persistent(0),
        EffectSection::Main,
    ));
    assert!(reviewed_passive_binding_is_valid(
        &DONOR,
        PassiveEffectRef::Persistent(1),
        EffectSection::Inherited,
    ));
    for (binding, section) in [
        (PassiveEffectRef::Persistent(0), EffectSection::Inherited),
        (PassiveEffectRef::Persistent(1), EffectSection::Main),
        (PassiveEffectRef::Persistent(2), EffectSection::Main),
        (PassiveEffectRef::Persistent(2), EffectSection::Inherited),
        (PassiveEffectRef::Property(0), EffectSection::Inherited),
        (PassiveEffectRef::Property(99), EffectSection::Main),
        (PassiveEffectRef::Acquisition(0), EffectSection::Main),
    ] {
        assert!(
            !reviewed_passive_binding_is_valid(&DONOR, binding, section),
            "accepted invalid {binding:?} in {section:?}"
        );
    }
}

static REVIEW_PASSIVE_DONOR: CardDef = CardDef {
    number: "T-ACQ-PASSIVE-TEXT",
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-passive",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "[All Turns] This Digimon gets +1000 DP.",
                "[All Turns] This Digimon gets +1000 DP.",
                "[All Turns] This Digimon gets +1000 DP.",
                "[All Turns] This Digimon gets +1000 DP.",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(1)],
            id: "inherited-passive",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "[All Turns] This Digimon gets +2000 DP.",
                "[All Turns] This Digimon gets +2000 DP.",
                "[All Turns] This Digimon gets +2000 DP.",
                "[All Turns] This Digimon gets +2000 DP.",
            ),
        },
    ],
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..DONOR
};

#[test]
fn reviewed_inherited_passive_text_does_not_become_an_acquired_upper_effect() {
    for subset in [EffectSubset::Upper, EffectSubset::AllTurns] {
        let set = crate::card_def::EffectSet {
            definition: &REVIEW_PASSIVE_DONOR,
            subset,
        };
        let text = set.text_refs();
        assert_eq!(text.len(), 1);
        assert_eq!(text[0].id, "main-passive");
    }
    let registry = Registry::new(vec![&REVIEW_PASSIVE_DONOR, &HOST]);
    let state = game(&[REVIEW_PASSIVE_DONOR.number, HOST.number]);
    let view = player_view(&state, 0, &registry).expect("board query settles");
    assert_eq!(
        view.players[0].battle[0].effective_dp,
        Some(13000),
        "one acquired upper +1000 and one ordinary inherited +2000"
    );
}

static REVIEW_UPPER_HOST: CardDef = CardDef {
    number: "T-ACQ-REVIEW-UPPER",
    name: "Synthetic upper selector",
    card_type: CardType::Digimon,
    dp: CardNumber::new(10000),
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        donors: EffectDonors::Names(AbsorbedNames::Contains(&[""])),
        subset: EffectSubset::Upper,
    }],
    ..CardDef::EMPTY
};
static REVIEW_ALL_HOST: CardDef = CardDef {
    number: "T-ACQ-REVIEW-ALL",
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        donors: EffectDonors::Names(AbsorbedNames::Contains(&[""])),
        subset: EffectSubset::AllTurns,
    }],
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..REVIEW_UPPER_HOST
};
static DELETE_DRIVER: CardDef = CardDef {
    number: "T-ACQ-DELETE",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            active_at: EffectLocation::Top,
            turn: TurnScope::Unmarked,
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
static MILL_DRIVER: CardDef = CardDef {
    number: "T-ACQ-MILL",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            active_at: EffectLocation::Top,
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashTopDeck { player: 0, n: 1 },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
fn review_registry() -> Registry {
    let mut cards = crate::cards::all_cards();
    cards.extend([
        &REVIEW_UPPER_HOST,
        &REVIEW_ALL_HOST,
        &DELETE_DRIVER,
        &MILL_DRIVER,
    ]);
    Registry::new(cards)
}

#[test]
fn acquired_upper_flags_preserve_the_printed_turn_and_text() {
    let registry = review_registry();
    for host in [REVIEW_UPPER_HOST.number, REVIEW_ALL_HOST.number] {
        for turn in [0, 1] {
            let mut state = game(&["ST1-03", "BT17-102", host]);
            state.turn = turn;
            let name = NameRef::test_exact("アグモン");
            assert!(name.matches(&crate::FieldCard::at(&state, &registry, 1).unwrap()));
            assert!(
                player_view(&state, 0, &registry)
                    .expect("board query settles")
                    .players[0]
                    .battle[0]
                    .acquired_effects
                    .iter()
                    .flat_map(|group| &group.effects)
                    .any(|r| r.id == "upper-review2")
            );
            let mut state = game(&["BT10-042", host]);
            state.turn = turn;
            let live = crate::FieldCard::at(&state, &registry, 1).unwrap();
            assert_eq!(
                live.cant_be_attacked_by_security_attacker(),
                host == REVIEW_UPPER_HOST.number && turn == 1
            );
        }
    }
}

#[test]
fn acquired_self_deletion_reaction_resolves_before_departure() {
    let registry = review_registry();
    for host in [REVIEW_UPPER_HOST.number, REVIEW_ALL_HOST.number] {
        let mut state = game(&["BT12-072", host]);
        state.players[1].battle = vec![Instance::new(3, vec![DELETE_DRIVER.number.into()])];
        state.turn = 1;
        state.memory = -10;
        let mut engine = Engine::new(state, &registry);
        let mut result = engine.act(Action::ActivateMain { iid: 3 });
        if result == StepResult::AwaitDecision
            && matches!(
                engine.decision().unwrap().kind.selection_kind(),
                DecisionKind::ChooseReaction { .. }
            )
        {
            let saved = engine.snapshot();
            engine = Engine::restore(saved, &registry);
            result = engine.resume(Answer::Number(0));
        }
        settle(&mut engine, result);
        assert!(engine.committed().players[0].battle.is_empty());
        assert_eq!(engine.committed().players[1].security.len(), 4);
    }
}

#[test]
fn acquired_deck_trash_reactors_keep_subset_and_opt() {
    let registry = review_registry();
    for host in [REVIEW_UPPER_HOST.number, REVIEW_ALL_HOST.number] {
        let mut state = game(&["ST14-08", host]);
        state.memory = 5;
        state.players[0].trash = vec!["ST1-03".into(); 9];
        state.players[0]
            .battle
            .push(Instance::new(3, vec![MILL_DRIVER.number.into()]));
        let mut engine = Engine::new(state, &registry);
        for _ in 0..2 {
            let result = engine.act(Action::ActivateMain { iid: 3 });
            settle(&mut engine, result);
            assert_eq!(engine.committed().memory, 6);
            assert_eq!(
                crate::state::has_keyword(
                    engine.committed(),
                    &registry,
                    1,
                    Property::SecurityAttack(1)
                ),
                host == REVIEW_UPPER_HOST.number
            );
        }
    }
}

#[test]
fn acquired_other_field_digivolve_reducer_suspends_the_carrier() {
    let registry = review_registry();
    for host in [REVIEW_UPPER_HOST.number, REVIEW_ALL_HOST.number] {
        let mut state = game(&["BT2-088", host]);
        state.players[0]
            .battle
            .push(Instance::new(2, vec!["ST1-03".into()]));
        state.players[0].hand = vec!["BT1-016".into()];
        let cost = registry.get("BT1-016").unwrap().digivolve[0].cost;
        let mut engine = Engine::new(state, &registry);
        let result = engine.act(Action::Digivolve {
            target: 2,
            hand_idx: 0,
            player: 0,
        });
        settle(&mut engine, result);
        assert_eq!(
            engine.committed().players[0].battle[0].suspended,
            host == REVIEW_UPPER_HOST.number
        );
        assert_eq!(
            engine.committed().memory,
            10 - cost + i32::from(host == REVIEW_UPPER_HOST.number)
        );
    }
}

#[test]
fn acquired_own_security_reactor_plays_deva_only_from_upper() {
    let registry = review_registry();
    let deva = crate::cards::all_cards()
        .into_iter()
        .find(|card| {
            card.number.starts_with("EX5-") && card.traits.iter().any(|t| t.as_str() == "デーヴァ")
        })
        .unwrap()
        .number;
    for host in [REVIEW_UPPER_HOST.number, REVIEW_ALL_HOST.number] {
        let mut state = game(&["EX5-053", host]);
        state.turn = 1;
        state.memory = -10;
        state.players[0].security = vec![SecCard::down(deva.into())];
        state.players[1].battle = vec![Instance::new(2, vec!["ST1-03".into()])];
        let mut engine = Engine::new(state, &registry);
        let result = engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        settle(&mut engine, result);
        assert_eq!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|inst| inst.top().is_some_and(|card| card == deva)),
            host == REVIEW_UPPER_HOST.number
        );
        assert!(engine.committed().players[0].security.is_empty());
    }
}

static DEPARTED_OPTION_DONOR: CardDef = CardDef {
    number: "T-ACQ-DEPARTED-OPTION",
    name: "ドナー",
    card_type: CardType::Option,
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            active_at: EffectLocation::Top,
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ModifyDp {
                        iid: ctx.game.test_reference(2),
                        delta: -1000,
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static BY_OPTION_DONOR: CardDef = CardDef {
    number: "T-ACQ-BY-OPTION",
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            active_at: EffectLocation::Top,
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(CostClause {
                clause: CostClauseId::By(0),
                offer: CostOffer::Required,
                payment: CostPlan::One(CostPart::DeleteSelf),
                benefit: &EffectStage::Process(|ctx, _| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: ctx.game.test_reference(2),
                            delta: -1000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                }),
            }),
        },
    )],
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..DEPARTED_OPTION_DONOR
};
#[test]
fn acquired_departed_actor_keeps_its_own_type_for_deletion_and_paid_tail() {
    let mut cards = crate::cards::all_cards();
    cards.extend([
        &DEPARTED_OPTION_DONOR,
        &BY_OPTION_DONOR,
        &TYPE_HOST,
        &DELETE_DRIVER,
        &IMMUNE_OPTION,
        &IMMUNE_DIGIMON,
    ]);
    let registry = Registry::new(cards);
    for donor in [DEPARTED_OPTION_DONOR.number, BY_OPTION_DONOR.number] {
        for (recipient, expected_dp) in
            [(IMMUNE_OPTION.number, 9000), (IMMUNE_DIGIMON.number, 10000)]
        {
            let mut state = game(&[donor, TYPE_HOST.number]);
            state.players[1].battle = vec![
                Instance::new(2, vec![recipient.into()]),
                Instance::new(3, vec![DELETE_DRIVER.number.into()]),
            ];
            let action = if donor == BY_OPTION_DONOR.number {
                Action::ActivateMain { iid: 1 }
            } else {
                state.turn = 1;
                state.memory = -10;
                Action::ActivateMain { iid: 3 }
            };
            let mut engine = Engine::new(state, &registry);
            let result = engine.act(action);
            settle(&mut engine, result);
            assert!(engine.committed().players[0].battle.is_empty());
            assert_eq!(
                crate::state::effective_dp(engine.committed(), &registry, 2),
                expected_dp,
                "{donor}/{recipient}"
            );
        }
    }
}

#[test]
fn acquired_native_keywords_have_four_language_text_without_rule_icons() {
    let registry = review_registry();
    for (number, keywords) in [
        ("BT16-014", vec![Property::Raid]),
        ("BT22-078", vec![Property::Rush]),
        (
            "BT26-103",
            vec![Property::Piercing, Property::Reboot, Property::Blocker],
        ),
    ] {
        let state = game(&[number, REVIEW_UPPER_HOST.number]);
        for keyword in keywords {
            assert!(crate::state::has_keyword(&state, &registry, 1, keyword));
        }
        let card = registry.get(number).unwrap();
        let text = card
            .effect_texts
            .iter()
            .find(|text| text.id == "upper-review2")
            .unwrap();
        for content in [
            &text.text.en,
            &text.text.ja,
            &text.text.zh_hant,
            &text.text.zh_hans,
        ] {
            assert!(!content.is_empty());
            assert!(
                !content.contains("Succession")
                    && !content.contains("継承")
                    && !content.contains("繼承")
                    && !content.contains("继承")
            );
        }
        assert!(
            player_view(&state, 0, &registry)
                .expect("board query settles")
                .players[0]
                .battle[0]
                .acquired_effects
                .iter()
                .flat_map(|g| &g.effects)
                .any(|reference| reference.id == "upper-review2")
        );
    }
}

#[test]
fn acquired_zone_text_is_held_without_activating_outside_that_zone() {
    let registry = Registry::new(crate::cards::all_cards());
    for (donor, text_id) in [("EX12-059", "main-2"), ("EX10-035", "main-1")] {
        let state = game(&[donor, "BT12-072"]);
        let refs: Vec<_> = player_view(&state, 0, &registry)
            .expect("board query settles")
            .players[0]
            .battle[0]
            .acquired_effects
            .iter()
            .flat_map(|group| group.effects.clone())
            .collect();
        let reference = refs
            .iter()
            .find(|r| r.card == donor && r.id == text_id)
            .unwrap();
        let text = registry
            .get(&reference.card)
            .unwrap()
            .effect_texts
            .iter()
            .find(|text| text.id == reference.id)
            .unwrap();
        for content in [
            &text.text.en,
            &text.text.ja,
            &text.text.zh_hant,
            &text.text.zh_hans,
        ] {
            assert!(!content.is_empty());
        }
        assert!(
            !legal_actions(&state, &registry)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let mut state = state;
        state.turn = 1;
        state.memory = -10;
        state.players[1].battle = vec![Instance::new(2, vec!["ST1-03".into()])];
        let mut engine = Engine::new(state, &registry);
        let result = engine.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        assert!(
            engine.decision().is_none_or(|decision| !matches!(
                decision.kind.selection_kind(),
                DecisionKind::ChooseCards { .. }
            )),
            "a gained Hand Counter never becomes a field Counter"
        );
        settle(&mut engine, result);
        assert!(engine.committed().players[0].hand.is_empty());
    }
}

const fn remote_draw(when: When) -> Effect {
    Effect::new(
        when,
        EffectBox {
            active_at: EffectLocation::Granted,
            turn: TurnScope::Always,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )
}
const fn remote_grant(index: usize) -> BoardEffectGrant {
    BoardEffectGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        side: GrantSide::YourOther,
        recipient: |card| card.is_level(3),
        grant_effect_idx: index,
    }
}
static REMOTE_DONOR: CardDef = CardDef {
    number: "T-ACQ-REMOTE",
    name: "ドナー",
    card_type: CardType::Option,
    granted_board_effects: &[
        remote_grant(0),
        remote_grant(1),
        remote_grant(2),
        remote_grant(3),
        remote_grant(4),
    ],
    effects: &[
        remote_draw(When::WhenTrashedFromDeck),
        remote_draw(When::WhenOwnSecurityChecked),
        remote_draw(When::WouldBeDeletedSelf),
        remote_draw(When::WouldLeaveSelf),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                active_at: EffectLocation::Granted,
                turn: TurnScope::Always,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::ModifyDp {
                            iid: ctx.game.test_reference(4),
                            delta: -1000,
                            duration: crate::DurationData::ThisTurn,
                        }],
                        replace: crate::ReplaceData::ReduceDigivolveCost(1),
                    }))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};
static REMOTE_DELETE_DRIVER: CardDef = CardDef {
    number: "T-ACQ-REMOTE-DELETE",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            active_at: EffectLocation::Top,
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(2),
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};
fn remote_registry() -> Registry {
    let mut cards = crate::cards::all_cards();
    cards.extend([
        &REMOTE_DONOR,
        &REMOTE_DELETE_DRIVER,
        &MILL_DRIVER,
        &TYPE_HOST,
        &IMMUNE_OPTION,
        &IMMUNE_DIGIMON,
        &REMOTE_DEPARTING_DONOR,
        &REMOTE_PAID_DONOR,
    ]);
    Registry::new(cards)
}
fn remote_game() -> Game {
    let mut state = game(&[REMOTE_DONOR.number, TYPE_HOST.number]);
    state.players[0]
        .battle
        .push(Instance::new(2, vec!["ST1-03".into()]));
    state.players[0]
        .battle
        .push(Instance::new(3, vec![MILL_DRIVER.number.into()]));
    state
}
#[test]
fn acquired_remote_grants_reach_deck_trash_and_security_checks() {
    let registry = remote_registry();
    let mut engine = Engine::new(remote_game(), &registry);
    let result = engine.act(Action::ActivateMain { iid: 3 });
    settle(&mut engine, result);
    assert_eq!(engine.committed().players[0].hand.len(), 1);
    let mut state = remote_game();
    state.turn = 1;
    state.memory = -10;
    state.players[1]
        .battle
        .push(Instance::new(4, vec!["ST1-03".into()]));
    let mut engine = Engine::new(state, &registry);
    let result = engine.act(Action::Attack {
        attacker: 4,
        target: crate::AttackTargetData::Player,
    });
    settle(&mut engine, result);
    assert_eq!(engine.committed().players[0].hand.len(), 1);
}
#[test]
fn acquired_remote_grants_reach_both_self_leave_timings() {
    let registry = remote_registry();
    let mut state = remote_game();
    state.players[0].battle[2] = Instance::new(3, vec![REMOTE_DELETE_DRIVER.number.into()]);
    let mut engine = Engine::new(state, &registry);
    let result = engine.act(Action::ActivateMain { iid: 3 });
    settle_with_reaction(&mut engine, result, 0);
    assert_eq!(engine.committed().players[0].hand.len(), 2);
    assert!(
        engine.committed().players[0]
            .battle
            .iter()
            .all(|inst| inst.iid != 2)
    );
}
#[test]
fn acquired_remote_reducer_keeps_the_actual_granter_source() {
    let registry = remote_registry();
    for (immune, expected) in [(IMMUNE_OPTION.number, 9000), (IMMUNE_DIGIMON.number, 10000)] {
        let mut state = remote_game();
        state.players[0].hand = vec!["BT1-016".into()];
        state.players[1].battle = vec![Instance::new(4, vec![immune.into()])];
        let mut engine = Engine::new(state, &registry);
        let result = engine.act(Action::Digivolve {
            player: 0,
            target: 2,
            hand_idx: 0,
        });
        settle(&mut engine, result);
        assert_eq!(
            crate::state::effective_dp(engine.committed(), &registry, 4),
            expected
        );
        let base = registry.get("BT1-016").unwrap().digivolve[0].cost;
        assert_eq!(
            engine.committed().memory,
            10 - base + i32::from(expected == 9000)
        );
    }
}
static REMOTE_DEPARTING_DONOR: CardDef = CardDef {
    number: "T-ACQ-REMOTE-DEPARTING",
    name: "ドナー",
    card_type: CardType::Option,
    granted_board_effects: &[remote_grant(0)],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            active_at: EffectLocation::Granted,
            turn: TurnScope::Always,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    },
                    crate::OpData::ModifyDp {
                        iid: ctx.game.test_reference(4),
                        delta: -1000,
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
#[test]
fn acquired_remote_granter_category_survives_its_departure() {
    let registry = remote_registry();
    for donor in [REMOTE_DEPARTING_DONOR.number, REMOTE_PAID_DONOR.number] {
        for (immune, expected) in [(IMMUNE_OPTION.number, 9000), (IMMUNE_DIGIMON.number, 10000)] {
            let mut state = game(&[donor, TYPE_HOST.number]);
            state.players[0]
                .battle
                .push(Instance::new(2, vec!["ST1-03".into()]));
            state.players[1]
                .battle
                .push(Instance::new(4, vec![immune.into()]));
            let mut engine = Engine::new(state, &registry);
            let result = engine.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            });
            settle(&mut engine, result);
            assert!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .all(|inst| inst.iid != 1)
            );
            assert_eq!(
                crate::state::effective_dp(engine.committed(), &registry, 4),
                expected
            );
        }
    }
}

static DELETE_GRANTER_PROMPT: PromptRef = PromptRef::new(
    "Delete the granting card",
    "付与したカードを消滅させる",
    "消滅授予效果的卡片",
    "消灭赋予效果的卡牌",
);
static REMOTE_PAID_DONOR: CardDef = CardDef {
    number: "T-ACQ-REMOTE-PAID",
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            active_at: EffectLocation::Granted,
            turn: TurnScope::Always,
            uses_per_turn: 1,
            condition: None,
            stages: &EffectStage::By(CostClause {
                clause: CostClauseId::By(0),
                offer: CostOffer::Required,
                payment: CostPlan::One(CostPart::DeleteField {
                    candidates: |ctx| {
                        ctx.all_digimons(crate::FilterData::your_digimon())
                            .into_iter()
                            .filter(|iid| *iid == ctx.game.test_reference(1))
                            .collect()
                    },
                    may_decline: false,
                    prompt: &DELETE_GRANTER_PROMPT,
                    read: None,
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: ctx.game.test_reference(4),
                            delta: -1000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                }),
            }),
        },
    )],
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..REMOTE_DEPARTING_DONOR
};

static TYPE_TAMER_HOST: CardDef = CardDef {
    number: "T-ACQ-TAMER-TYPE",
    card_type: CardType::Tamer,
    assembly: None,
    burst: None,
    link: None,
    dual: None,
    ..TYPE_HOST
};

fn remote_dp_op() -> Op {
    crate::OpData::ModifyDp {
        iid: 4,
        delta: -1000,
        duration: crate::DurationData::ThisTurn,
    }
}
fn remote_immediate_body(ctx: &ActivationCtx<'_>) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        ctx.test_expose_op(remote_dp_op()),
    ]))
}
fn remote_immediate_cost(ctx: &ActivationCtx<'_>) -> RunResult {
    let replace = match &ctx.event {
        crate::LiveEvent::WouldBePlayed { .. } => crate::ReplaceData::ReducePlayCost(1),
        crate::LiveEvent::WouldBeUsed { .. } => crate::ReplaceData::ReduceUseCost(1),
        crate::LiveEvent::WouldLink { .. } => crate::ReplaceData::ReduceLinkCost(1),
        crate::LiveEvent::WouldLeaveBoard { members } => crate::ReplaceData::PreventLeaves {
            targets: members.iter().map(|member| member.iid.clone()).collect(),
        },
        _ => crate::ReplaceData::PreventLeave,
    };
    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
        cost_sequence: vec![ctx.test_expose_op(remote_dp_op())],
        replace,
    }))
}
static REMOTE_TRASH_DRIVER: CardDef = CardDef {
    number: "T-ACQ-REMOTE-TRASH",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            active_at: EffectLocation::Top,
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashTopDigivolution {
                        iid: ctx.game.test_reference(3),
                        count: 1,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static REMOTE_LINKER: CardDef = CardDef {
    number: "T-ACQ-REMOTE-LINKER",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    link: Some(LinkReq {
        min_level: None,
        traits: &[],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    ..CardDef::EMPTY
};
static REMOTE_OPTION: CardDef = CardDef {
    number: "T-ACQ-REMOTE-OPTION",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    ..CardDef::EMPTY
};
fn window_registry(when: When, run: fn(&ActivationCtx<'_>) -> RunResult) -> Registry {
    let effects = Box::leak(
        vec![Effect::new(
            when,
            EffectBox {
                active_at: EffectLocation::Granted,
                turn: TurnScope::Always,
                uses_per_turn: 1,
                condition: None,
                run,
            },
        )]
        .into_boxed_slice(),
    );
    let donor = Box::leak(Box::new(CardDef {
        number: "T-ACQ-REMOTE-WINDOW",
        effects,
        granted_board_effects: REMOTE_SINGLE_GRANT,
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..REMOTE_DONOR
    }));
    let mut cards = crate::cards::all_cards();
    cards.extend([
        &*donor,
        &TYPE_HOST,
        &TYPE_TAMER_HOST,
        &IMMUNE_OPTION,
        &IMMUNE_DIGIMON,
        &REMOTE_DELETE_DRIVER,
        &REMOTE_TRASH_DRIVER,
        &REMOTE_LINKER,
        &REMOTE_OPTION,
    ]);
    Registry::new(cards)
}
fn window_action(when: When, immune: &str) -> (Game, Action) {
    let mut state = game(&["T-ACQ-REMOTE-WINDOW", TYPE_HOST.number]);
    state.players[0]
        .battle
        .push(Instance::new(2, vec!["ST1-03".into()]));
    state.players[0].battle.push(Instance::new(
        3,
        vec!["ST1-03".into(), REMOTE_DELETE_DRIVER.number.into()],
    ));
    state.players[1]
        .battle
        .push(Instance::new(4, vec![immune.into()]));
    let action = match when {
        When::WouldBePlayed => {
            state.players[0].hand = vec!["ST1-03".into()];
            Action::PlayFromHand { player: 0, idx: 0 }
        }
        When::WouldBeUsed => {
            state.players[0].hand = vec![REMOTE_OPTION.number.into()];
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            }
        }
        When::WouldLink => {
            state.players[0].hand = vec![REMOTE_LINKER.number.into()];
            Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 2,
            }
        }
        When::WouldTrashDigivolution => {
            state.players[0]
                .battle
                .push(Instance::new(5, vec![REMOTE_TRASH_DRIVER.number.into()]));
            Action::ActivateMain { iid: 5 }
        }
        _ => Action::ActivateMain { iid: 3 },
    };
    (state, action)
}
#[test]
fn acquired_remote_immediate_bodies_use_recipient_in_every_window() {
    for when in [
        When::WouldBePlayed,
        When::WouldBeUsed,
        When::WouldLink,
        When::WouldBeDeleted,
        When::WouldLeave,
        When::WouldLeaveBoard,
        When::WouldTrashDigivolution,
    ] {
        let registry = window_registry(when, remote_immediate_body);
        for host in [TYPE_HOST.number, TYPE_TAMER_HOST.number] {
            for (immune, expected) in [(IMMUNE_OPTION.number, 9000), (IMMUNE_DIGIMON.number, 10000)]
            {
                let (mut state, action) = window_action(when, immune);
                state.players[0].battle[0].stack[1] = host.into();
                let mut engine = Engine::new(state, &registry);
                let result = engine.act(action);
                settle_with_reaction(&mut engine, result, 0);
                assert_eq!(
                    crate::state::effective_dp(engine.committed(), &registry, 4),
                    expected,
                    "{when:?} ordinary body"
                );
            }
        }
    }
}
#[test]
fn acquired_remote_immediate_costs_use_recipient_in_every_window() {
    for when in [
        When::WouldBePlayed,
        When::WouldBeUsed,
        When::WouldLink,
        When::WouldBeDeleted,
        When::WouldLeave,
        When::WouldLeaveBoard,
        When::WouldTrashDigivolution,
    ] {
        let registry = window_registry(when, remote_immediate_cost);
        for host in [TYPE_HOST.number, TYPE_TAMER_HOST.number] {
            for (immune, expected) in [(IMMUNE_OPTION.number, 9000), (IMMUNE_DIGIMON.number, 10000)]
            {
                let (mut state, action) = window_action(when, immune);
                state.players[0].battle[0].stack[1] = host.into();
                let mut engine = Engine::new(state, &registry);
                let result = engine.act(action);
                settle_with_reaction(&mut engine, result, 0);
                assert_eq!(
                    crate::state::effective_dp(engine.committed(), &registry, 4),
                    expected,
                    "{when:?} payment"
                );
            }
        }
    }
}

static REMOTE_BATCH_DELETE: CardDef = CardDef {
    number: "T-ACQ-REMOTE-BATCH-DELETE",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            active_at: EffectLocation::Top,
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Simultaneous(crate::SimultaneousData::Delete {
                        targets: vec![ctx.game.test_reference(1), ctx.game.test_reference(2)],
                    }),
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static REMOTE_PENDING_PROMPT: PromptRef = PromptRef::new(
    "Resolve the granted effect",
    "付与効果を解決",
    "處理授予效果",
    "处理赋予效果",
);
fn paused_remote_dp(ctx: &ActivationCtx<'_>) -> RunResult {
    ctx.pick_mode_prompt(
        &[&REMOTE_PENDING_PROMPT, &REMOTE_PENDING_PROMPT],
        &REMOTE_PENDING_PROMPT,
    )?;
    Ok(crate::OutcomeData::Sequence(vec![
        ctx.test_expose_op(remote_dp_op()),
    ]))
}
#[test]
fn acquired_remote_on_deletion_keeps_predeparture_source_across_restore() {
    let mut cards = crate::cards::all_cards();
    let donor = Box::leak(Box::new(CardDef {
        number: "T-ACQ-REMOTE-WINDOW",
        effects: Box::leak(
            vec![Effect::new(
                When::OnDeletion,
                EffectBox {
                    active_at: EffectLocation::Granted,
                    turn: TurnScope::Always,
                    uses_per_turn: 1,
                    condition: None,
                    run: paused_remote_dp,
                },
            )]
            .into_boxed_slice(),
        ),
        granted_board_effects: REMOTE_SINGLE_GRANT,
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..REMOTE_DONOR
    }));
    cards.extend([
        &*donor,
        &TYPE_HOST,
        &IMMUNE_OPTION,
        &IMMUNE_DIGIMON,
        &REMOTE_BATCH_DELETE,
    ]);
    let registry = Registry::new(cards);
    for (immune, expected) in [(IMMUNE_OPTION.number, 9000), (IMMUNE_DIGIMON.number, 10000)] {
        let (mut state, _) = window_action(When::WouldBeDeleted, immune);
        state.players[0].battle[2] = Instance::new(3, vec![REMOTE_BATCH_DELETE.number.into()]);
        let mut engine = Engine::new(state, &registry);
        let mut result = engine.act(Action::ActivateMain { iid: 3 });
        let mut restored = false;
        for _ in 0..10 {
            if result == StepResult::Idle {
                break;
            }
            let decision = engine.decision().unwrap();
            if matches!(
                decision.kind.selection_kind(),
                DecisionKind::ChooseMode { .. }
            ) {
                engine = Engine::restore(engine.snapshot(), &registry);
                restored = true;
                result = engine.resume(Answer::Number(0));
            } else {
                let answer = decision.kind.selected_answer(Answer::Bool(true));
                result = engine.resume(answer);
            }
        }
        assert!(restored);
        assert_eq!(result, StepResult::Idle);
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .all(|inst| ![1, 2].contains(&inst.iid))
        );
        assert_eq!(
            crate::state::effective_dp(engine.committed(), &registry, 4),
            expected
        );
    }
}

const REMOTE_SINGLE_GRANT: &[BoardEffectGrant] = &[remote_grant(0)];

fn install_remote_body(ctx: &ActivationCtx<'_>) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::GrantEffect {
            targets: vec![ctx.game.test_reference(2)],
            source: "T-ACQ-REMOTE-INSTALL".into(),
            effect_idx: 1,
            expires: crate::DurationData::Permanent,
        },
    ]))
}
fn install_remote_aura(ctx: &ActivationCtx<'_>) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::AddTimedAura {
            suspended: None,
            recipient: None,
            controller: ctx.controller,
            dp: 0,
            keyword: None,
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            max_digivolution_cards: None,
            min_level: Some(3),
            max_level: Some(3),
            required_trait: None,
            effect: Some(("T-ACQ-REMOTE-INSTALL".into(), 1)),
            side: AuraSide::Own,
            duration: crate::DurationData::Permanent,
            immunity: None,
        },
    ]))
}
fn installed_registry(aura: bool) -> Registry {
    let donor = Box::leak(Box::new(CardDef {
        number: "T-ACQ-REMOTE-INSTALL",
        effects: Box::leak(
            vec![
                Effect::new(
                    When::Main,
                    EffectBox {
                        active_at: EffectLocation::Top,
                        turn: TurnScope::Unmarked,
                        uses_per_turn: 0,
                        condition: None,
                        run: if aura {
                            install_remote_aura
                        } else {
                            install_remote_body
                        },
                    },
                ),
                Effect::new(
                    When::WhenAttacking,
                    EffectBox {
                        active_at: EffectLocation::Granted,
                        turn: TurnScope::Always,
                        uses_per_turn: 1,
                        condition: None,
                        run: remote_immediate_body,
                    },
                ),
            ]
            .into_boxed_slice(),
        ),
        granted_board_effects: &[],
        assembly: None,
        burst: None,
        link: None,
        dual: None,
        ..REMOTE_DONOR
    }));
    let mut cards = crate::cards::all_cards();
    cards.extend([
        &*donor,
        &TYPE_HOST,
        &IMMUNE_OPTION,
        &IMMUNE_DIGIMON,
        &DELETE_DRIVER,
    ]);
    Registry::new(cards)
}
#[test]
fn acquired_installed_grant_keeps_source_across_restore_and_departure() {
    check_stored_remote_grant(false);
}
#[test]
fn acquired_timed_aura_keeps_source_across_restore_and_departure() {
    check_stored_remote_grant(true);
}
fn check_stored_remote_grant(aura: bool) {
    let registry = installed_registry(aura);
    for departed in [false, true] {
        for (immune, expected) in [(IMMUNE_OPTION.number, 9000), (IMMUNE_DIGIMON.number, 10000)] {
            let mut state = game(&["T-ACQ-REMOTE-INSTALL", TYPE_HOST.number]);
            state.players[0]
                .battle
                .push(Instance::new(2, vec!["ST1-03".into()]));
            state.players[0]
                .battle
                .push(Instance::new(3, vec![DELETE_DRIVER.number.into()]));
            state.players[1]
                .battle
                .push(Instance::new(4, vec![immune.into()]));
            let mut engine = Engine::new(state, &registry);
            let result = engine.act(Action::ActivateMain { iid: 1 });
            settle(&mut engine, result);
            if departed {
                let result = engine.act(Action::ActivateMain { iid: 3 });
                settle(&mut engine, result);
            }
            let bytes = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&bytes).unwrap(), &registry);
            let result = engine.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            });
            settle(&mut engine, result);
            assert_eq!(
                crate::state::effective_dp(engine.committed(), &registry, 4),
                expected,
                "aura={aura}, departed={departed}"
            );
        }
    }
}

#[test]
fn saved_remote_pending_keeps_source_after_granter_departure() {
    let registry = window_registry(When::OnDeletion, remote_immediate_body);
    for (immune, expected) in [(IMMUNE_OPTION.number, 9000), (IMMUNE_DIGIMON.number, 10000)] {
        let (state, _) = window_action(When::WouldBeDeleted, immune);
        let mut state = Engine::new(state, &registry).committed().clone();
        let mut responders = Vec::new();
        super::Reader::on(crate::Board::full(&state, state.turn), &registry)
            .collect_field_responders(
                When::OnDeletion,
                When::OnDeletion.category(),
                Some(2),
                &mut responders,
            );
        assert_eq!(responders.len(), 1);
        let facts = crate::state::CardAtEvent::capture(&state, &registry, 2).unwrap();
        let mut pending = responders
            .remove(0)
            .into_pending(crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 2,
                    owner: 0,
                    top: "ST1-03".into(),
                    cause: Cause::Effect,
                    facts: Some(facts),
                    by: None,
                    had_digivolution: false,
                    digivolution_cards: vec![],
                }],
            });
        pending.iid = None;
        pending.owned_scan = false;
        assert!(pending.granted_source.is_some());
        state.pending.push(pending);
        state.players[0]
            .battle
            .retain(|instance| ![1, 2].contains(&instance.iid));
        let bytes = serde_json::to_vec(&state).unwrap();
        let saved: Game = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            saved.pending[0].granted_source,
            state.pending[0].granted_source
        );
        let mut engine = Engine::new(saved, &registry);
        let result = engine.act(Action::ActivateMain { iid: 3 });
        settle(&mut engine, result);
        assert_eq!(
            crate::state::effective_dp(engine.committed(), &registry, 4),
            expected
        );
    }
}
