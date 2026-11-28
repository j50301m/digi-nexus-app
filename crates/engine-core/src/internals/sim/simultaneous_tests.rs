use super::*;

const SUBJECT: CardDef = CardDef {
    number: "BATCH-SUBJECT",
    name: "ブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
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
    )],
    ..CardDef::EMPTY
};
static OBSERVER: CardDef = CardDef {
    number: "BATCH-OBSERVER",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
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
    )],
    ..CardDef::EMPTY
};

fn field(iid: Iid, cards: &[&str], suspended: bool) -> Instance {
    Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
}

#[test]
fn a_single_trigger_condition_counts_a_simultaneous_set_once() {
    let registry = Registry::new(vec![&SUBJECT, &OBSERVER]);
    for simultaneous in [false, true] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.players[0]
            .battle
            .push(field(1, &[OBSERVER.number], false));
        game.players[1].battle.extend([
            field(2, &[SUBJECT.number], false),
            field(3, &[SUBJECT.number], false),
        ]);
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let sequence = if simultaneous {
            vec![crate::OpData::Simultaneous(
                crate::SimultaneousData::Suspend {
                    targets: vec![2, 3],
                },
            )]
        } else {
            vec![
                crate::OpData::Suspend { iid: 2 },
                crate::OpData::Suspend { iid: 3 },
            ]
        };
        sim.apply_sequence(sequence, None, 0, 0).unwrap();
        sim.settle().unwrap();
        assert_eq!(sim.game.memory, if simultaneous { 1 } else { 2 });
    }
}

#[test]
fn reapermon_selects_among_the_simultaneously_unsuspended_digimon() {
    let registry = Registry::new(vec![&SUBJECT, crate::cards::card("EX2-037").unwrap()]);
    for targets in [vec![2, 3], vec![3, 2]] {
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Unsuspend;
        game.players[0].battle.push(field(1, &["EX2-037"], false));
        game.players[1].battle.extend([
            field(2, &[SUBJECT.number, SUBJECT.number], true),
            field(3, &[SUBJECT.number, SUBJECT.number], true),
        ]);
        let answers = [Answer::Iids(vec![3])];
        let mut sim = Sim::new(&mut game, &registry, &answers);
        sim.unsuspend_together(&targets, 0, false).unwrap();
        assert_eq!(sim.game.pending.len(), 1);
        let encoded = serde_json::to_vec(sim.game).unwrap();
        let mut restored: Game = serde_json::from_slice(&encoded).unwrap();
        let mut resumed = Sim::new(&mut restored, &registry, &answers);
        resumed.settle().unwrap();
        assert_eq!(resumed.game.players[1].battle[0].stack.len(), 2);
        assert_eq!(resumed.game.players[1].battle[1].stack.len(), 1);
    }
}

#[test]
fn rina_pays_once_and_invokes_one_effect_across_the_event_members() {
    let registry = Registry::new(vec![&SUBJECT, crate::cards::card("BT11-112").unwrap()]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.players[0].battle.extend([
        field(1, &["BT11-112"], false),
        field(2, &[SUBJECT.number], false),
        field(3, &[SUBJECT.number], false),
    ]);
    game.players[0].deck = vec![SUBJECT.number.into(); 5];
    let answers = [
        Answer::Optional(Some(Box::new(Answer::Bool(true)))),
        Answer::Iids(vec![3]),
    ];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    sim.suspend_together(&[2, 3], None, 0, 0).unwrap();
    sim.settle().unwrap();
    assert!(sim.game.players[0].battle[0].suspended);
    assert_eq!(sim.game.players[0].hand.len(), 1);
}

#[test]
fn dinorexmon_deletes_all_qualifying_members_using_their_suspension_dp() {
    let registry = Registry::new(vec![&SUBJECT, crate::cards::card("BT9-018").unwrap()]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.players[0].battle.push(field(1, &["BT9-018"], false));
    game.players[1].battle.extend([
        field(2, &[SUBJECT.number], false),
        field(3, &[SUBJECT.number], false),
    ]);
    let answers = [Answer::Bool(true)];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    sim.suspend_together(&[2, 3], None, 0, 0).unwrap();
    sim.apply_sequence(
        vec![crate::OpData::ModifyDp {
            iid: 2,
            delta: 4000,
            duration: crate::DurationData::ThisTurn,
        }],
        None,
        0,
        0,
    )
    .unwrap();
    sim.settle().unwrap();
    assert!(sim.game.players[1].battle.is_empty());
    assert_eq!(sim.game.players[1].trash.len(), 2);
}

#[test]
fn duplicate_targets_never_pay_twice_for_one_status_change() {
    let registry = Registry::new(vec![&SUBJECT]);
    for suspended in [false, true] {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(field(1, &[SUBJECT.number], suspended));
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let op = if suspended {
            crate::SimultaneousData::Unsuspend {
                targets: vec![1, 1],
            }
        } else {
            crate::SimultaneousData::Suspend {
                targets: vec![1, 1],
            }
        };
        let applied = sim.apply_sequence(op.into_ops(), None, 0, 0).unwrap();
        assert!(!applied.cost_paid());
        assert_eq!(applied.count(0), 1);
    }
}

#[test]
fn lotosmon_grant_survives_simultaneous_deletion_in_either_order() {
    static FAIRY: CardDef = CardDef {
        number: "BATCH-FAIRY",
        traits: &[crate::TypeTrait::FAIRY],
        effects: &[],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&FAIRY, crate::cards::card("BT10-056").unwrap()]);
    for simultaneous in [false, true] {
        for reversed in [false, true] {
            let mut game = Game::new();
            game.turn = 1;
            game.phase = Phase::Main;
            game.players[0].battle = vec![
                field(1, &["BT10-056"], false),
                field(2, &[FAIRY.number], false),
            ];
            if reversed {
                game.players[0].battle.reverse();
            }
            let targets = if reversed { vec![2, 1] } else { vec![1, 2] };
            let ops = if simultaneous {
                crate::SimultaneousData::Delete { targets }.into_ops()
            } else {
                targets
                    .into_iter()
                    .map(|iid| crate::OpData::Delete { iid })
                    .collect()
            };
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.apply_sequence(ops, None, 1, 0).unwrap();
            let json = serde_json::to_vec(sim.game).unwrap();
            let mut restored: Game = serde_json::from_slice(&json).unwrap();
            let mut resumed = Sim::new(&mut restored, &registry, &[]);
            resumed.settle().unwrap();
            assert!(resumed.game.players[0].battle.is_empty());
            assert_eq!(
                resumed.game.memory,
                if simultaneous || reversed { 2 } else { 0 }
            );
        }
    }
}

#[test]
fn one_prevented_member_does_not_pay_a_full_simultaneous_deletion_cost() {
    static IMMUNE: CardDef = CardDef {
        number: "BATCH-IMMUNE",
        effects: &[],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Immune(Immunity::Deletion)]),
        }],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&SUBJECT, &IMMUNE]);
    let mut game = Game::new();
    game.players[0].battle = vec![
        field(1, &[SUBJECT.number], false),
        field(2, &[IMMUNE.number], false),
    ];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    let applied = sim
        .apply_sequence(
            crate::SimultaneousData::Delete {
                targets: vec![1, 2],
            }
            .into_ops(),
            None,
            0,
            0,
        )
        .unwrap();
    assert!(!applied.cost_paid());
    assert_eq!(applied.count(0), 1);
    assert_eq!(sim.game.players[0].battle.len(), 1);
    assert_eq!(sim.game.players[0].battle[0].iid, 2);
    assert_eq!(
        sim.events
            .iter()
            .filter(|event| matches!(event, ClientEvent::Deleted { .. }))
            .count(),
        1
    );
}

#[test]
fn simultaneous_hand_returns_publish_one_complete_event() {
    static RETURNS: CardDef = CardDef {
        number: "BATCH-RETURNS",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WhenCardReturnedToHand,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    static HAND: CardDef = CardDef {
        number: "BATCH-HAND",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::CardAddedToHand,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&SUBJECT, &RETURNS, &HAND]);
    for targets in [vec![2, 3], vec![3, 2]] {
        let mut game = Game::new();
        game.players[0].battle = vec![field(1, &[RETURNS.number], false)];
        game.players[1].battle = vec![
            field(2, &[SUBJECT.number], false),
            field(3, &[SUBJECT.number], false),
            field(4, &[HAND.number], false),
        ];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.apply_sequence(
            crate::SimultaneousData::ReturnToHand { targets }.into_ops(),
            None,
            0,
            0,
        )
        .unwrap();
        assert_eq!(sim.game.players[1].hand.len(), 2);
        let returns: Vec<_> = sim
            .game
            .pending
            .iter()
            .filter_map(|pe| match &pe.event {
                crate::LiveEvent::CardReturnedToHand { members } => Some(members),
                _ => None,
            })
            .collect();
        assert_eq!(returns.len(), 1);
        assert_eq!(returns[0].len(), 2);
        let additions: Vec<_> = sim
            .game
            .pending
            .iter()
            .filter_map(|pe| match pe.event {
                crate::LiveEvent::CardAddedToHand { player: 1, count } => Some(count),
                _ => None,
            })
            .collect();
        assert_eq!(additions, vec![2]);
    }
}

#[test]
fn an_immediate_reaction_can_protect_a_later_batch_member() {
    static PROTECTOR: CardDef = CardDef {
        number: "BATCH-PROTECTOR",
        effects: &[Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GrantImmunity {
                            targets: vec![ctx.game.test_reference(2)],
                            immunity: Immunity::Deletion,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&SUBJECT, &PROTECTOR]);
    for targets in [vec![1, 2], vec![2, 1]] {
        let mut game = Game::new();
        game.players[0].battle = vec![
            field(1, &[PROTECTOR.number], false),
            field(2, &[SUBJECT.number], false),
        ];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let applied = sim
            .apply_sequence(
                crate::SimultaneousData::Delete { targets }.into_ops(),
                None,
                1,
                0,
            )
            .unwrap();
        assert!(!applied.cost_paid());
        assert_eq!(applied.count(0), 1);
        assert_eq!(sim.game.players[0].battle.len(), 1);
        assert_eq!(sim.game.players[0].battle[0].iid, 2);
    }
}

#[test]
fn nested_sukamon_prevention_cannot_reenter_the_original_effect() {
    let registry = Registry::new(vec![crate::cards::card("BT11-040").unwrap()]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.players[0].battle.extend([
        field(1, &["BT11-040", "BT11-040"], false),
        field(2, &["BT11-040", "BT11-040"], false),
    ]);
    let answers = [
        Answer::Optional(Some(Box::new(Answer::Iids(vec![2])))),
        Answer::Optional(Some(Box::new(Answer::Iids(vec![1])))),
    ];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    sim.delete(1, Cause::Effect, Some(1), None, 0).unwrap();
    assert_eq!(sim.used, answers.len());
    assert!(sim.find_instance(1).is_none());
    assert!(sim.find_instance(2).is_some());
    assert_eq!(sim.game.players[0].trash.len(), 2);
}

#[test]
fn separate_processing_reopens_machinedramon_prevention() {
    static MATERIAL: CardDef = CardDef {
        number: "BATCH-LV5",
        level: CardNumber::new(5),
        ..SUBJECT
    };
    let registry = Registry::new(vec![&MATERIAL, crate::cards::card("EX1-073").unwrap()]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.players[0].battle.push(field(
        1,
        &[
            MATERIAL.number,
            MATERIAL.number,
            MATERIAL.number,
            MATERIAL.number,
            "EX1-073",
        ],
        false,
    ));
    let answers = [
        Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))),
        Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))),
    ];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    let applied = sim
        .apply_sequence(
            vec![
                crate::OpData::Delete { iid: 1 },
                crate::OpData::Delete { iid: 1 },
            ],
            None,
            1,
            0,
        )
        .unwrap();
    assert!(!applied.cost_paid());
    assert_eq!(sim.used, answers.len());
    assert_eq!(sim.game.players[0].battle[0].stack.len(), 1);
    assert_eq!(sim.game.players[0].trash.len(), 4);
}

#[test]
fn decode_remains_pending_after_evade_prevents_the_deletion() {
    static MATERIAL: CardDef = CardDef {
        number: "BATCH-TB",
        traits: &[crate::TypeTrait::TB],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&MATERIAL, crate::cards::card("EX12-036").unwrap()]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.ensure_next_iid(3);
    game.players[0]
        .battle
        .push(field(1, &[MATERIAL.number, "EX12-036"], false));
    let answers = [Answer::Number(0), Answer::Indices(vec![0])];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    assert!(!sim.delete(1, Cause::Effect, Some(1), None, 0).unwrap());
    assert_eq!(sim.used, answers.len());
    assert!(sim.game.players[0].battle[0].suspended);
    assert_eq!(sim.game.players[0].battle[0].stack.len(), 1);
    assert_eq!(
        sim.game.players[0].battle[1].top().map(String::as_str),
        Some(MATERIAL.number)
    );
}

#[test]
fn end_turn_keyword_copies_follow_their_own_inherited_source() {
    static GRANT: CardDef = CardDef {
        number: "BATCH-VORTEX-GRANT",
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            turn: TurnScope::YourTurn,
            scope: Scope::This,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Keyword(Property::Vortex)]),
        }],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&GRANT, &SUBJECT]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.players[0].battle.push(field(
        1,
        &[GRANT.number, GRANT.number, SUBJECT.number],
        false,
    ));
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.queue_end_turn_keywords(0).unwrap();
    assert_eq!(sim.game.pending.len(), 2);
    assert_ne!(sim.game.pending[0].kind, sim.game.pending[1].kind);
    let survivor = sim.game.pending[1].kind.clone();
    assert_eq!(
        sim.pending_effect_view(&sim.game.pending[0])
            .inherited_from
            .as_deref(),
        Some(GRANT.number)
    );
    sim.apply_sequence(
        vec![crate::OpData::TrashDigivolutionAt {
            iid: 1,
            stack_indices: vec![0]
                .into_iter()
                .map(|position| crate::SelectedUnderCardData::test_selected(1, position))
                .collect(),
            count: None,
        }],
        None,
        0,
        0,
    )
    .unwrap();
    sim.prune_dead_pending().unwrap();
    assert_eq!(sim.game.pending.len(), 1);
    assert_eq!(sim.game.pending[0].kind, survivor);
    let restored: Game = serde_json::from_slice(&serde_json::to_vec(sim.game).unwrap()).unwrap();
    assert_eq!(restored.pending[0].kind, survivor);
}

#[test]
fn menoa_pays_with_a_co_leaver_or_an_outside_eosmon_once() {
    static EOSMON: CardDef = CardDef {
        number: "BATCH-EOSMON",
        name: "エオスモン",
        effects: &[],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&EOSMON, crate::cards::card("BT17-092").unwrap()]);
    for sacrifice in [2, 4] {
        for targets in [vec![2, 3], vec![3, 2]] {
            let mut game = Game::new();
            game.turn = 1;
            game.phase = Phase::Main;
            game.players[0].battle = vec![field(1, &["BT17-092"], false)];
            for iid in 2..=4 {
                game.players[0]
                    .battle
                    .push(field(iid, &[EOSMON.number], false));
            }
            let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![
                sacrifice,
            ]))))];
            let mut sim = Sim::new(&mut game, &registry, &answers);
            sim.apply_sequence(
                crate::SimultaneousData::Delete { targets }.into_ops(),
                None,
                1,
                0,
            )
            .unwrap();
            let survivors: Vec<Iid> = sim.game.players[0].battle.iter().map(|i| i.iid).collect();
            assert_eq!(
                survivors,
                if sacrifice == 2 {
                    vec![1, 3, 4]
                } else {
                    vec![1, 2, 3]
                }
            );
            assert_eq!(sim.game.players[0].trash.len(), 1);
        }
    }
}

#[test]
fn queenbeemon_redirects_all_members_including_a_controller_caused_leave() {
    static ROYAL: CardDef = CardDef {
        number: "BATCH-ROYAL",
        traits: &[crate::TypeTrait::ROYAL_BASE],
        effects: &[],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&ROYAL, crate::cards::card("BT19-053").unwrap()]);
    for controller in [0, 1] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.players[0].battle = vec![
            field(1, &["BT19-053"], false),
            field(2, &[ROYAL.number], false),
            field(3, &[ROYAL.number], false),
        ];
        let answers = [Answer::Bool(true), Answer::Indices(vec![0, 1])];
        let mut sim = Sim::new(&mut game, &registry, &answers);
        sim.apply_sequence(
            crate::SimultaneousData::Delete {
                targets: vec![2, 3],
            }
            .into_ops(),
            None,
            controller,
            0,
        )
        .unwrap();
        assert_eq!(sim.game.players[0].battle.len(), 1);
        assert_eq!(sim.game.players[0].security.len(), 2);
        assert!(sim.game.players[0].security.iter().all(|c| c.faceup));
        assert!(sim.game.players[0].trash.is_empty());
    }
}

#[test]
fn mother_eater_places_the_whole_event_set_under_the_breeding_host() {
    static EATER: CardDef = CardDef {
        number: "BATCH-EATER",
        traits: &[crate::TypeTrait::TEST_EATER],
        effects: &[],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&EATER, crate::cards::card("BT22-007").unwrap()]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.players[0]
        .breeding
        .push(field(1, &["BT22-007", "BT22-007"], false));
    game.players[0].battle = vec![
        field(2, &[EATER.number], false),
        field(3, &[EATER.number], false),
    ];
    let answers = [Answer::Bool(true), Answer::Indices(vec![0, 1])];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    sim.apply_sequence(
        crate::SimultaneousData::Delete {
            targets: vec![2, 3],
        }
        .into_ops(),
        None,
        1,
        0,
    )
    .unwrap();
    assert!(sim.game.players[0].battle.is_empty());
    assert!(sim.game.players[0].trash.is_empty());
    assert_eq!(sim.game.players[0].breeding[0].stack.len(), 4);
    assert_eq!(sim.game.used_counts.values().sum::<u8>(), 1);
}

#[test]
fn vilemon_pays_before_choosing_one_member_and_restores_at_every_choice() {
    static DARK: CardDef = CardDef {
        number: "BATCH-DARK",
        traits: &[crate::TypeTrait::DARK_MASTERS],
        effects: &[],
        ..SUBJECT
    };
    static DRIVER: CardDef = CardDef {
        number: "BATCH-DELETE-DRIVER",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(
                        crate::SimultaneousData::Delete {
                            targets: vec![ctx.game.test_reference(2), ctx.game.test_reference(3)],
                        }
                        .into_ops(),
                    ))
                },
            },
        )],
        ..SUBJECT
    };
    let registry = Registry::new(vec![
        &DARK,
        &DRIVER,
        crate::cards::card("BT15-072").unwrap(),
    ]);
    for selected in [2, 3] {
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Main;
        game.memory = -5;
        game.turn_count = 4;
        game.players[0].battle = vec![
            field(1, &["BT15-072"], false),
            field(2, &[DARK.number], false),
            field(3, &[DARK.number], false),
        ];
        game.players[1]
            .battle
            .push(field(10, &[DRIVER.number], false));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 10 }),
            StepResult::AwaitDecision
        );
        engine = Engine::restore(
            serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap()).unwrap(),
            &registry,
        );
        assert_eq!(
            engine.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(
            engine.game().players[0]
                .trash
                .iter()
                .any(|c| c == "BT15-072")
        );
        assert!(
            matches!(&engine.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, .. } if options == &vec![2, 3])
        );
        engine = Engine::restore(
            serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap()).unwrap(),
            &registry,
        );
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![selected])),
            StepResult::Idle
        );
        assert_eq!(
            engine.committed().players[0]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![selected]
        );
        assert_eq!(engine.committed().players[0].trash.len(), 2);
    }
}

#[test]
fn simultaneous_de_digivolution_keeps_the_original_protection_in_either_order() {
    static PROTECTOR: CardDef = CardDef {
        number: "BATCH-PEEL-PROTECTOR",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourOther,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Immune(Immunity::DeDigivolve)]),
        }],
        effects: &[],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&SUBJECT, &PROTECTOR]);
    for targets in [vec![1, 2], vec![2, 1]] {
        let mut game = Game::new();
        game.players[0].battle = vec![
            field(1, &[SUBJECT.number, PROTECTOR.number], false),
            field(2, &[SUBJECT.number, SUBJECT.number], false),
        ];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let applied = sim
            .apply_sequence(
                crate::SimultaneousData::DeDigivolve { targets, max: 1 }.into_ops(),
                None,
                1,
                0,
            )
            .unwrap();
        assert!(!applied.cost_paid());
        assert_eq!(sim.game.players[0].battle[0].stack.len(), 1);
        assert_eq!(sim.game.players[0].battle[1].stack.len(), 2);
    }
}

#[test]
fn decoy_can_pay_with_a_member_of_the_same_deletion_batch() {
    static DECOY: CardDef = CardDef {
        number: "BATCH-CO-DECOY",
        properties: &[Property::Decoy {
            colors: &[Color::Blue],
            traits: &[],
        }],
        effects: &[],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&SUBJECT, &DECOY]);
    for targets in [vec![1, 2], vec![2, 1]] {
        let mut game = Game::new();
        game.players[0].battle = vec![
            field(1, &[DECOY.number], false),
            field(2, &[SUBJECT.number], false),
        ];
        let answers = [Answer::Bool(true)];
        let mut sim = Sim::new(&mut game, &registry, &answers);
        sim.apply_sequence(
            crate::SimultaneousData::Delete { targets }.into_ops(),
            None,
            1,
            0,
        )
        .unwrap();
        assert_eq!(
            sim.game.players[0]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![2]
        );
    }
}

#[test]
fn simultaneous_diaboromon_tokens_trigger_keramon_and_kurisarimon_once() {
    for (inherited, expected_hand, expected_memory) in [("BT2-053", 1, 0), ("BT2-059", 0, 1)] {
        let registry = Registry::new(vec![
            &SUBJECT,
            crate::cards::card(inherited).unwrap(),
            crate::cards::card("BT17-059").unwrap(),
            crate::cards::card("BT2-Diaboromon-Token").unwrap(),
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.next_iid = 10;
        game.players[0]
            .battle
            .push(field(1, &[inherited, "BT17-059"], false));
        game.players[0].deck = vec![SUBJECT.number.into(); 4];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.create_tokens(0, "BT2-Diaboromon-Token", 2, 0, 0)
            .unwrap();
        assert_eq!(sim.game.pending.len(), 1);
        assert_eq!(sim.game.pending[0].event.plays().len(), 2);
        sim.settle().unwrap();
        assert_eq!(sim.game.players[0].hand.len(), expected_hand);
        assert_eq!(sim.game.memory, expected_memory);
    }
}

#[test]
fn arisa_pays_once_then_selects_one_of_the_simultaneously_played_tokens() {
    let registry = Registry::new(vec![
        crate::cards::card("ST19-14").unwrap(),
        crate::cards::card("BT2-Diaboromon-Token").unwrap(),
    ]);
    for selected in [10, 11] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.next_iid = 10;
        game.players[0].battle.push(field(1, &["ST19-14"], false));
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.create_tokens(0, "BT2-Diaboromon-Token", 2, 0, 0)
            .unwrap();
        assert_eq!(sim.game.pending.len(), 1);
        let encoded = serde_json::to_vec(sim.game).unwrap();
        let mut restored = serde_json::from_slice(&encoded).unwrap();
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Iids(vec![selected]),
        ];
        let mut resumed = Sim::new(&mut restored, &registry, &answers);
        resumed.settle().unwrap();
        assert!(resumed.game.players[0].battle[0].suspended);
        for iid in [10, 11] {
            assert_eq!(
                crate::has_keyword(resumed.game, &registry, iid, Property::Rush),
                iid == selected
            );
        }
    }
}

#[test]
fn simultaneous_hand_play_replays_one_complete_entry_event() {
    static PICK: PromptRef = PromptRef::new(
        "Choose 2 cards to play",
        "登場させるカードを2枚選ぶ",
        "選擇 2 張要登場的卡片",
        "选择 2 张要登场的卡牌",
    );
    static DRIVER: CardDef = CardDef {
        number: "BATCH-PLAY-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let indices = ctx.pick_from_cards_prompt(
                        ctx.game.own_hand().iter().cloned().collect(),
                        2,
                        2,
                        &PICK,
                    )?;
                    Ok(crate::OutcomeData::Sequence(
                        crate::SimultaneousData::PlayWithoutPaying {
                            sources: indices
                                .into_iter()
                                .map(|index| crate::PlaySourceData::Zone {
                                    player: ctx.controller,
                                    zone: Zone::Hand,
                                    index,
                                })
                                .collect(),
                            trigger_on_play: true,
                            enters_suspended: false,
                            then_grant: None,
                        }
                        .into_ops(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static WATCHER: CardDef = CardDef {
        number: "BATCH-PLAY-WATCHER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WhenAnyCardPlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    assert_eq!(ctx.event.digimon_plays().count(), 2);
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
    let registry = Registry::new(vec![&DRIVER, &WATCHER, &SUBJECT]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 3;
    game.turn_count = 4;
    game.next_iid = 100;
    game.players[0].hand = vec![SUBJECT.number.into(); 2];
    game.players[0].battle = vec![
        field(1, &[DRIVER.number], false),
        field(2, &[WATCHER.number], false),
    ];
    let mut results = Vec::new();
    for restore in [false, true] {
        let mut engine = Engine::new(game.clone(), &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        if restore {
            engine = Engine::restore(
                serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap()).unwrap(),
                &registry,
            );
        }
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        assert_eq!(engine.committed().memory, 4);
        assert_eq!(engine.committed().players[0].battle.len(), 4);
        assert!(engine.committed().players[0].hand.is_empty());
        results.push(serde_json::to_value(engine.committed()).unwrap());
    }
    assert_eq!(results[0], results[1]);
}

#[test]
fn a_play_lock_entering_with_its_co_member_cannot_block_that_member() {
    static LOCK: CardDef = CardDef {
        number: "BATCH-ENTERING-LOCK",
        effects: &[],
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::NoEffectDigimonPlays,
            condition: None,
        }],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&SUBJECT, &LOCK]);
    for indices in [vec![0, 1], vec![1, 0]] {
        let mut game = Game::new();
        game.players[0].hand = vec![LOCK.number.into(), SUBJECT.number.into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let applied = sim
            .apply_sequence(
                crate::SimultaneousData::PlayWithoutPaying {
                    sources: indices
                        .into_iter()
                        .map(|index| crate::PlaySourceData::Zone {
                            player: 0,
                            zone: Zone::Hand,
                            index,
                        })
                        .collect(),
                    trigger_on_play: true,
                    enters_suspended: false,
                    then_grant: None,
                }
                .into_ops(),
                None,
                0,
                0,
            )
            .unwrap();
        assert_eq!(applied.played().len(), 2);
        assert!(applied.cost_paid());
        assert_eq!(sim.game.players[0].battle.len(), 2);
    }
}

#[test]
fn multi_play_does_not_trigger_yu_amanos_single_card_declaration() {
    let registry = Registry::new(vec![
        &SUBJECT,
        crate::cards::card("BT10-093").unwrap(),
        crate::cards::card("BT10-070").unwrap(),
    ]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.next_iid = 10;
    game.players[0].battle = vec![field(1, &["BT10-070", "BT10-093"], false)];
    game.players[0].hand = vec!["BT10-070".into(), SUBJECT.number.into()];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    let applied = sim
        .apply_sequence(
            crate::SimultaneousData::PlayWithoutPaying {
                sources: (0..2)
                    .map(|index| crate::PlaySourceData::Zone {
                        player: 0,
                        zone: Zone::Hand,
                        index,
                    })
                    .collect(),
                trigger_on_play: false,
                enters_suspended: false,
                then_grant: None,
            }
            .into_ops(),
            None,
            0,
            0,
        )
        .unwrap();
    assert_eq!(applied.played().len(), 2);
    assert_eq!(sim.game.players[0].battle[0].stack.len(), 2);
    assert_eq!(sim.used, 0);
}

#[test]
fn rule_sweep_trims_links_in_the_same_pass_as_zero_dp_deletion() {
    static ZERO: CardDef = CardDef {
        number: "BATCH-ZERO",
        dp: CardNumber::new(0),
        ..SUBJECT
    };
    let registry = Registry::new(vec![&SUBJECT, &ZERO]);
    let mut game = Game::new();
    game.players[0].battle = vec![
        field(1, &[ZERO.number], false),
        field(2, &[SUBJECT.number], false),
    ];
    game.players[0].battle[1].links = vec![SUBJECT.number.into(); 2];
    let answers = [Answer::Indices(vec![0])];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    assert!(sim.rule_check_step().unwrap());
    assert_eq!(sim.game.players[0].battle.len(), 1);
    assert_eq!(sim.game.players[0].battle[0].links.len(), 1);
    assert_eq!(sim.game.players[0].trash.len(), 2);
}

#[test]
fn hand_only_play_reducer_does_not_respond_to_a_trash_play() {
    let registry = Registry::new(vec![
        crate::cards::card("ST20-12").unwrap(),
        crate::cards::card("ST20-02").unwrap(),
    ]);
    for batch in [false, true] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.next_iid = 10;
        game.players[0].battle = vec![field(1, &["ST20-12"], false)];
        game.players[0].trash = vec!["ST20-02".into()];
        let ops = if batch {
            crate::SimultaneousData::PlayWithoutPaying {
                sources: vec![crate::PlaySourceData::Zone {
                    player: 0,
                    zone: Zone::Trash,
                    index: 0,
                }],
                trigger_on_play: false,
                enters_suspended: false,
                then_grant: None,
            }
            .into_ops()
        } else {
            vec![crate::OpData::PlayCardFromZone {
                player: 0,
                zone: Zone::Trash,
                index: 0,
                payment: Payment::WithoutPaying,
                trigger_on_play: false,
                enters_suspended: false,
                then_grant: None,
            }]
        };
        let mut sim = Sim::new(&mut game, &registry, &[]);
        assert_eq!(
            sim.apply_sequence(ops, None, 0, 0).unwrap().played().len(),
            1
        );
        assert_eq!(sim.used, 0);
        assert!(!sim.game.players[0].battle[0].suspended);
    }
}

#[test]
fn mixed_tamer_placement_triggers_once_and_never_names_hidden_cards() {
    static TAMER: CardDef = CardDef {
        number: "BATCH-UNDER-TAMER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::PlacedUnderTamer,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&TAMER, &SUBJECT]);
    let mut game = Game::new();
    game.players[0].battle = vec![field(1, &[TAMER.number], false)];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.emit_under_placed_for_host_faced(
        1,
        0,
        vec![SUBJECT.number.into(); 2],
        2,
        false,
        0,
        crate::UnderPlacementOriginData::default(),
    )
    .unwrap();
    assert_eq!(sim.game.pending.len(), 1);
    match &sim.game.pending[0].event {
        crate::LiveEvent::PlacedUnderTamer {
            cards, face_down, ..
        } => {
            assert_eq!(cards, &[SUBJECT.number, SUBJECT.number]);
            assert_eq!(*face_down, 2);
        }
        event => panic!("unexpected event: {event:?}"),
    }
}

#[test]
fn mixed_zone_under_placement_is_one_event_and_reports_every_actual_card() {
    static WATCHER: CardDef = CardDef {
        number: "BATCH-UNDER-WATCHER",
        effects: &[Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&WATCHER, &SUBJECT]);
    let mut game = Game::new();
    game.players[0].battle = vec![field(1, &[WATCHER.number], false)];
    game.players[0].hand = vec![SUBJECT.number.into(); 2];
    game.players[0].trash = vec![SUBJECT.number.into()];
    let answers = [Answer::Indices(vec![0, 1])];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    let applied = sim
        .apply_sequence(
            crate::SimultaneousData::PlaceCardsUnder {
                order: PlacementOrder::Choose,
                host: 1,
                cards: vec![
                    crate::UnderCardPlacementData::Hand {
                        index: 0,
                        bottom: true,
                    },
                    crate::UnderCardPlacementData::Trash {
                        player: 0,
                        index: 0,
                        bottom: false,
                    },
                    crate::UnderCardPlacementData::Hand {
                        index: 1,
                        bottom: true,
                    },
                    crate::UnderCardPlacementData::Hand {
                        index: 1,
                        bottom: true,
                    },
                ],
            }
            .into_ops(),
            None,
            0,
            0,
        )
        .unwrap();
    assert_eq!(applied.count(0), 3);
    assert!(!applied.cost_paid());
    assert_eq!(sim.game.players[0].battle[0].stack.len(), 4);
    assert_eq!(sim.game.pending.len(), 1);
    assert!(sim.game.players[0].hand.is_empty());
    assert!(sim.game.players[0].trash.is_empty());
}

#[test]
fn token_batch_opens_one_shared_would_play_window_before_either_token_lands() {
    static WATCHER: CardDef = CardDef {
        number: "BATCH-TOKEN-WATCHER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::WouldBePlayed { members } = &ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    assert_eq!(members.len(), 2);
                    assert!(members.iter().all(|m| m.from_zone.is_none()));
                    assert_eq!(ctx.game.battle(0).count(), 1);
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static TOKEN: CardDef = CardDef {
        number: "BATCH-SUBJECT-TOKEN",
        token: true,
        ..SUBJECT
    };
    let registry = Registry::new(vec![&WATCHER, &TOKEN]);
    let mut game = Game::new();
    game.next_iid = 10;
    game.players[0].battle = vec![field(1, &[WATCHER.number], false)];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    let applied = sim
        .apply_sequence(
            vec![crate::OpData::CreateToken {
                player: 0,
                token: TOKEN.number.into(),
                count: 2,
            }],
            None,
            0,
            0,
        )
        .unwrap();
    assert_eq!(applied.played().len(), 2);
    assert_eq!(sim.game.memory, 1);
    assert_eq!(sim.game.players[0].battle.len(), 3);
}

#[test]
fn tactimon_replaces_the_entire_multi_host_trash_once() {
    let registry = Registry::new(vec![crate::cards::card("BT10-084").unwrap(), &SUBJECT]);
    let mut game = Game::new();
    game.turn = 0;
    game.players[1].battle = vec![
        field(
            1,
            &[SUBJECT.number, SUBJECT.number, SUBJECT.number, "BT10-084"],
            false,
        ),
        field(
            2,
            &[
                SUBJECT.number,
                SUBJECT.number,
                SUBJECT.number,
                SUBJECT.number,
            ],
            false,
        ),
        field(
            3,
            &[
                SUBJECT.number,
                SUBJECT.number,
                SUBJECT.number,
                SUBJECT.number,
            ],
            false,
        ),
    ];
    let answers = [Answer::Bool(true)];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    let applied = sim
        .apply_sequence(
            crate::SimultaneousData::TrashDigivolution(crate::DigivolutionTrashData::Top {
                targets: vec![1, 2, 3],
                count: 3,
            })
            .into_ops(),
            Some(EffectSource::effect(SUBJECT.number, BoxIdx::Effect(0))),
            0,
            0,
        )
        .unwrap();
    assert_eq!(applied.count(0), 3);
    assert_eq!(
        sim.game.players[1]
            .battle
            .iter()
            .map(|i| i.stack.len())
            .collect::<Vec<_>>(),
        vec![1, 4, 4]
    );
    assert_eq!(sim.game.players[1].trash.len(), 3);
    assert_eq!(sim.used, 1);
}

#[test]
fn trashing_under_two_hosts_sends_one_broadcast_after_both_piles_change() {
    static WATCHER: CardDef = CardDef {
        number: "BATCH-TRASH-WATCHER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::DigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&WATCHER, &SUBJECT]);
    let mut game = Game::new();
    game.players[0].battle = vec![field(1, &[WATCHER.number], false)];
    game.players[1].battle = vec![
        field(2, &[SUBJECT.number, SUBJECT.number], false),
        field(3, &[SUBJECT.number, SUBJECT.number], false),
    ];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    let applied = sim
        .apply_sequence(
            crate::SimultaneousData::TrashDigivolution(crate::DigivolutionTrashData::Bottom {
                targets: vec![2, 3],
                count: Declared::All,
            })
            .into_ops(),
            None,
            0,
            0,
        )
        .unwrap();
    assert_eq!(applied.trashed_dv(2), 1);
    assert_eq!(applied.trashed_dv(3), 1);
    assert!(applied.trashed_any_dv());
    assert_eq!(sim.game.pending.len(), 1);
    assert!(
        sim.game.players[1]
            .battle
            .iter()
            .all(|i| i.stack.len() == 1)
    );
}

#[test]
fn cross_host_trash_cost_uses_its_total_declaration_without_hiding_partial_results() {
    let registry = Registry::new(vec![&SUBJECT]);
    for count in [Declared::UpTo(2), Declared::Fixed(2)] {
        let mut game = Game::new();
        game.players[1].battle = vec![
            field(2, &[SUBJECT.number, SUBJECT.number], false),
            field(3, &[SUBJECT.number, SUBJECT.number], false),
        ];
        game.players[1].battle[0].buffs.push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::Permanent,
        ));
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let applied = sim
            .apply_sequence(
                crate::SimultaneousData::TrashDigivolution(crate::DigivolutionTrashData::Chosen {
                    cards: vec![
                        crate::SelectedUnderCardData::test_selected(2, 0),
                        crate::SelectedUnderCardData::test_selected(3, 0),
                    ],
                    count: Some(count),
                })
                .into_ops(),
                Some(EffectSource::effect(SUBJECT.number, BoxIdx::Effect(0))),
                0,
                0,
            )
            .unwrap();
        assert_eq!(applied.count(0), 1);
        assert_eq!(applied.trashed_dv(2), 0);
        assert_eq!(applied.trashed_dv(3), 1);
        assert_eq!(applied.cost_paid(), matches!(count, Declared::UpTo(_)));
        assert_eq!(applied.members(0).len(), 2);
        assert!(!applied.members(0)[0].took());
        assert!(applied.members(0)[1].took());
    }
}

#[test]
fn only_newly_trashed_options_trigger_their_own_boxes_and_observers_trigger_once() {
    static OPTION: CardDef = CardDef {
        number: "BATCH-OPTION",
        card_type: CardType::Option,
        effects: &[Effect::new(
            When::OptionTrashedFromBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    static WATCHER: CardDef = CardDef {
        number: "BATCH-OPTION-WATCHER",
        effects: &[Effect::new(
            When::OptionTrashedFromBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&OPTION, &WATCHER]);
    let mut game = Game::new();
    game.players[0].trash.push(OPTION.number.into());
    game.players[0].battle.extend([
        field(1, &[WATCHER.number], false),
        field(2, &[OPTION.number], false).with_effect_placement(),
        field(3, &[OPTION.number], false).with_effect_placement(),
    ]);
    let mut sim = Sim::new(&mut game, &registry, &[]);
    let applied = sim
        .apply_sequence(
            crate::SimultaneousData::TrashOptions {
                targets: vec![2, 3, 2],
            }
            .into_ops(),
            None,
            0,
            0,
        )
        .unwrap();
    assert_eq!(sim.game.pending.len(), 3);
    assert_eq!(
        sim.game
            .pending
            .iter()
            .filter(|p| p.source == OPTION.number)
            .count(),
        2
    );
    assert_eq!(
        sim.game
            .pending
            .iter()
            .filter(|p| p.source == WATCHER.number)
            .count(),
        1
    );
    assert_eq!(sim.game.players[0].trash.len(), 3);
    assert!(!applied.members(0)[2].took());
    for pending in &sim.game.pending {
        let crate::LiveEvent::OptionTrashedFromBattle { members } = &pending.event else {
            panic!("wrong event")
        };
        assert_eq!(members.len(), 2);
    }
}

#[test]
fn security_trash_is_one_event_and_its_card_effects_wait_for_player_order() {
    static SECURITY: CardDef = CardDef {
        number: "BATCH-SECURITY",
        card_type: CardType::Option,
        security_effects_on_effect_trash: true,
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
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
        )],
        ..CardDef::EMPTY
    };
    static WATCHER: CardDef = CardDef {
        number: "BATCH-SECURITY-WATCHER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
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
        )],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&SECURITY, &WATCHER, &SUBJECT]);
    let mut game = Game::new();
    game.players[0]
        .battle
        .push(field(1, &[WATCHER.number], false));
    game.players[0].security = vec![SECURITY.number.into(), SECURITY.number.into()];
    game.players[1].security = vec![SUBJECT.number.into()];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    let applied = sim
        .apply_sequence(
            crate::SimultaneousData::TrashSecurity {
                targets: vec![(0, 2), (1, 2)],
            }
            .into_ops(),
            None,
            0,
            0,
        )
        .unwrap();
    assert_eq!(sim.game.memory, 0, "no effect preempts the pending picker");
    assert_eq!(sim.game.pending.len(), 3);
    assert_eq!(applied.count(0), 3);
    assert!(!applied.cost_paid());
    let watcher = sim
        .game
        .pending
        .iter()
        .find(|p| p.source == WATCHER.number)
        .unwrap();
    assert!(
        matches!(&watcher.event, crate::LiveEvent::SecurityRemoved { players, .. } if players == &[0, 1])
    );
    let arrivals: Vec<_> = sim
        .game
        .pending
        .iter()
        .filter(|p| p.source == SECURITY.number)
        .map(|p| p.origin.clone())
        .collect();
    assert_ne!(arrivals[0], arrivals[1]);
}

#[test]
fn eri_pays_once_and_buffs_every_host_in_a_simultaneous_link_set() {
    static LINK: CardDef = CardDef {
        number: "BATCH-LINK",
        card_type: CardType::Digimon,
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
    static HOST: CardDef = CardDef {
        number: "BATCH-LINK-HOST",
        effects: &[],
        properties: &[Property::LinkPlus(1)],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&LINK, &HOST, crate::cards::card("BT23-079").unwrap()]);
    for reverse in [false, true] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.players[0].battle.extend([
            field(1, &[HOST.number], false),
            field(2, &[HOST.number], false),
            field(3, &["BT23-079"], false),
        ]);
        game.players[0].hand = vec![LINK.number.into(); 3];
        let mut placements = vec![
            crate::LinkPlacementData::Hand { host: 1, index: 0 },
            crate::LinkPlacementData::Hand { host: 2, index: 1 },
            crate::LinkPlacementData::Hand { host: 1, index: 2 },
        ];
        if reverse {
            placements.reverse();
        }
        let answers = [Answer::Optional(Some(Box::new(Answer::Bool(true))))];
        let mut sim = Sim::new(&mut game, &registry, &answers);
        let applied = sim
            .apply_sequence(
                crate::SimultaneousData::LinkWithoutPaying { placements }.into_ops(),
                None,
                0,
                0,
            )
            .unwrap();
        assert!(applied.cost_paid());
        assert!(sim.game.players[0].hand.is_empty());
        assert_eq!(sim.game.pending.len(), 1);
        let crate::LiveEvent::Linked { members } = &sim.game.pending[0].event else {
            panic!("wrong event")
        };
        assert_eq!(members.len(), 3);
        sim.settle().unwrap();
        assert!(sim.game.players[0].battle[2].suspended);
        assert_eq!(sim.read_query(|r| r.effective_dp(1)).unwrap(), 8000);
        assert_eq!(sim.read_query(|r| r.effective_dp(2)).unwrap(), 8000);
    }
}

#[test]
fn tactimon_replacement_preserves_a_fixed_count_when_original_piles_are_short() {
    let registry = Registry::new(vec![&SUBJECT, crate::cards::card("BT10-084").unwrap()]);
    let mut game = Game::new();
    game.turn = 1;
    game.players[0].battle = vec![
        field(1, &[SUBJECT.number, SUBJECT.number, "BT10-084"], false),
        field(2, &[SUBJECT.number, SUBJECT.number], false),
    ];
    let answers = [Answer::Bool(true), Answer::Indices(vec![0, 1])];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    let applied = sim
        .apply_sequence(
            crate::SimultaneousData::TrashDigivolution(crate::DigivolutionTrashData::Chosen {
                cards: vec![crate::SelectedUnderCardData::test_selected(2, 0)],
                count: Some(Declared::Fixed(2)),
            })
            .into_ops(),
            Some(EffectSource::effect(SUBJECT.number, BoxIdx::Effect(0))),
            1,
            0,
        )
        .unwrap();
    assert_eq!(applied.trashed_dv(1), 2);
    assert!(applied.cost_paid());
    assert_eq!(sim.game.players[0].battle[1].stack.len(), 2);
}

#[test]
fn chosen_source_trash_keeps_copy_identity_across_its_immediate_window() {
    static MOVER: CardDef = CardDef {
        number: "BATCH-SOURCE-MOVER",
        card_type: CardType::Digimon,
        effects: &[Effect::new(
            When::WouldTrashDigivolution,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::ReturnDigivolutionCardToHand {
                            card: crate::SelectedUnderCardData::test_selected(
                                ctx.game.test_reference(2),
                                0,
                            ),
                            to_deck_bottom: false,
                        }],
                        |_, _| Ok(crate::OutcomeData::Nothing),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&SUBJECT, &MOVER]);
    for chosen in [0, 1] {
        let mut game = Game::new();
        game.players[0].battle = vec![
            field(1, &[MOVER.number], false),
            field(2, &[SUBJECT.number, SUBJECT.number, SUBJECT.number], false),
        ];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let selected = sim.game.players[0].battle[1].stack[chosen]
            .card
            .identity
            .cid;
        let applied = sim
            .apply_sequence(
                crate::SimultaneousData::TrashDigivolution(crate::DigivolutionTrashData::Chosen {
                    cards: vec![SelectedUnderCard::at(sim.game, 2, chosen)],
                    count: Some(Declared::Fixed(1)),
                })
                .into_ops(),
                None,
                1,
                0,
            )
            .unwrap();
        assert_eq!(applied.trashed_dv(2), usize::from(chosen == 1));
        assert_eq!(sim.game.players[0].hand.len(), 1);
        if chosen == 1 {
            assert_eq!(sim.game.players[0].trash[0].identity.cid, selected);
        } else {
            assert!(sim.game.players[0].trash.is_empty());
        }
    }
}

#[test]
fn simultaneous_dp_logs_read_the_complete_board_not_the_member_prefix() {
    static WATCHER: CardDef = CardDef {
        number: "BATCH-DP-WATCHER",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|ctx| {
                if ctx.game.runtime().effective_dp(ctx.registry.raw(), 2) >= 5000 {
                    vec![Modifier::Dp(1000)]
                } else {
                    vec![]
                }
            }),
        }],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&SUBJECT, &WATCHER]);
    for immunity in [false, true] {
        for targets in [vec![1, 2], vec![2, 1]] {
            let mut game = Game::new();
            game.players[0].battle = vec![
                field(1, &[WATCHER.number], false),
                field(2, &[SUBJECT.number], false),
            ];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            if immunity {
                sim.apply_sequence(
                    crate::SimultaneousData::ModifyDp {
                        targets: vec![1, 2],
                        delta: -1000,
                        duration: crate::DurationData::ThisTurn,
                    }
                    .into_ops(),
                    Some(EffectSource::effect(SUBJECT.number, BoxIdx::Effect(0))),
                    1,
                    0,
                )
                .unwrap();
                sim.events.clear();
            }
            let ops = if immunity {
                vec![crate::OpData::GrantImmunity {
                    targets,
                    immunity: Immunity::OpponentAllEffects,
                    duration: crate::DurationData::ThisTurn,
                }]
            } else {
                crate::SimultaneousData::ModifyDp {
                    targets,
                    delta: 1000,
                    duration: crate::DurationData::ThisTurn,
                }
                .into_ops()
            };
            let applied = sim.apply_sequence(ops, None, 0, 0).unwrap();
            assert!(applied.cost_paid());
            let mut values: Vec<_> = sim
                .events
                .iter()
                .filter_map(|event| {
                    if let ClientEvent::DpChanged { to, .. } = event {
                        *to
                    } else {
                        None
                    }
                })
                .collect();
            values.sort_unstable();
            assert_eq!(values, if immunity { [5000, 6000] } else { [6000, 7000] });
        }
    }
}

#[test]
fn both_hand_trash_trigger_conditions_see_the_completed_batch() {
    static WATCHER: CardDef = CardDef {
        number: "BATCH-HAND-WATCHER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.game.hand_len(1 - ctx.controller) == 5
                })),
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&SUBJECT, &WATCHER]);
    for order in [[0, 1], [1, 0]] {
        let mut game = Game::new();
        for player in 0..2 {
            game.players[player].hand = vec![SUBJECT.number.into(); 6];
            game.players[player]
                .battle
                .push(field(player as Iid + 1, &[WATCHER.number], false));
        }
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let applied = sim
            .apply_sequence(
                crate::SimultaneousData::TrashHands {
                    selections: order.into_iter().map(|p| (p, vec![0])).collect(),
                }
                .into_ops(),
                None,
                0,
                0,
            )
            .unwrap();
        assert!(applied.cost_paid());
        assert_eq!(sim.game.pending.len(), 2);
        assert!(
            sim.game
                .players
                .iter()
                .all(|p| p.hand.len() == 5 && p.trash.len() == 1)
        );
    }
}

#[test]
fn both_security_additions_are_one_event_with_both_owners() {
    static WATCHER: CardDef = CardDef {
        number: "BATCH-SECURITY-ADD-WATCHER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::CardAddedToSecurity,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&SUBJECT, &WATCHER]);
    for targets in [vec![2, 3], vec![3, 2]] {
        let mut game = Game::new();
        game.players[0].battle = vec![
            field(1, &[WATCHER.number], false),
            field(2, &[SUBJECT.number], false),
        ];
        game.players[1]
            .battle
            .push(field(3, &[SUBJECT.number], false));
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.apply_sequence(
            crate::SimultaneousData::FieldToSecurity {
                targets,
                top: true,
                face_up: false,
            }
            .into_ops(),
            None,
            0,
            0,
        )
        .unwrap();
        assert_eq!(sim.game.pending.len(), 1);
        let event = &sim.game.pending[0].event;
        for owner in 0..2 {
            assert_eq!(
                event.security_added_to(owner),
                Some(&SecurityAdd::FaceDown { count: 1 })
            );
        }
    }
}

#[test]
fn an_explicit_repeated_effect_applies_before_asking_for_its_next_target() {
    static DRIVER: CardDef = CardDef {
        number: "BATCH-REPEAT-DP-DRIVER",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    crate::cards::card("BT12-041").unwrap().effects[0]
                        .test_run(ctx)
                        .map(|outcome| ctx.test_expose_outcome(outcome))
                },
            },
        )],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&DRIVER, &SUBJECT]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 5;
    game.players[0].battle.push(field(
        1,
        &[
            SUBJECT.number,
            SUBJECT.number,
            SUBJECT.number,
            SUBJECT.number,
            DRIVER.number,
        ],
        false,
    ));
    game.players[1].battle = vec![
        field(2, &[SUBJECT.number], false),
        field(3, &[SUBJECT.number], false),
    ];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.answer_choice(Answer::Iids(vec![2])),
        StepResult::AwaitDecision
    );
    assert_eq!(crate::effective_dp(engine.game(), &registry, 2), 2000);
    engine = Engine::restore(
        serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap()).unwrap(),
        &registry,
    );
    assert_eq!(
        engine.answer_choice(Answer::Iids(vec![3])),
        StepResult::Idle
    );
    assert_eq!(crate::effective_dp(engine.committed(), &registry, 2), 2000);
    assert_eq!(crate::effective_dp(engine.committed(), &registry, 3), 2000);
}

#[test]
fn a_play_cost_lock_does_not_remove_an_option_use_responder() {
    let registry = Registry::new(vec![
        &SUBJECT,
        crate::cards::card("ST12-03").unwrap(),
        crate::cards::card("BT12-102").unwrap(),
    ]);
    let mut game = Game::new();
    game.players[0].battle.extend([
        field(1, &[SUBJECT.number], false),
        field(2, &[SUBJECT.number], false),
    ]);
    game.players[1].battle.push(field(3, &["ST12-03"], false));
    let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![
        0, 2,
    ]))))];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    assert_eq!(
        sim.poll_would_be_used(0, &"BT12-102".into(), CardZone::Hand, 0)
            .unwrap(),
        3
    );
    assert!(sim.find_instance(1).is_none());
    assert_eq!(sim.game.players[0].battle[0].stack.len(), 2);
}

#[test]
fn printed_cost_modifiers_distinguish_playing_from_using() {
    static DISCOUNT: CardDef = CardDef {
        number: "BATCH-DISCOUNT",
        play_cost: CardNumber::new(8),
        play_cost_mods: &[crate::PlayCostMod { reduction: |_| 3 }],
        ..SUBJECT
    };
    let registry = Registry::new(vec![&DISCOUNT, crate::cards::card("ST12-03").unwrap()]);
    let mut game = Game::new();
    game.players[1].battle.push(field(3, &["ST12-03"], false));
    let reader = Reader::new(&game, &registry);
    assert_eq!(reader.effective_play_cost(0, DISCOUNT.number), Some(8));
    assert_eq!(reader.card_cost_mod_reduction(0, DISCOUNT.number), 3);
}

#[test]
fn a_hidden_trigger_read_restores_the_whole_play_batch_to_its_source() {
    static HIDDEN_OBSERVER: CardDef = CardDef {
        number: "BATCH-HIDDEN-OBSERVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    !ctx.game.own_hand().is_empty()
                })),
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&SUBJECT, &HIDDEN_OBSERVER]);
    for indices in [[0, 2], [2, 0], [0, 1], [1, 0]] {
        let mut game = Game::new();
        game.next_iid = 10;
        game.players[0].trash = vec![SUBJECT.number.into(); 3];
        game.players[1].hand.push(SUBJECT.number.into());
        game.players[1]
            .battle
            .push(field(1, &[HIDDEN_OBSERVER.number], false));
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let original = sim.game.players[0].trash.clone();
        let mut probe = ProbeRun::new(0, 0);
        probe.deep = true;
        sim.probe = Some(probe);
        let result = sim.apply_sequence(
            vec![crate::OpData::Simultaneous(
                crate::SimultaneousData::PlayWithoutPaying {
                    sources: indices
                        .into_iter()
                        .map(|index| crate::PlaySourceData::Zone {
                            player: 0,
                            zone: Zone::Trash,
                            index,
                        })
                        .collect(),
                    trigger_on_play: true,
                    enters_suspended: false,
                    then_grant: None,
                },
            )],
            None,
            0,
            0,
        );
        assert!(result.is_err());
        assert!(sim.game.players[0].battle.is_empty());
        assert_eq!(sim.game.players[0].trash, original);
        assert!(sim.game.pending.is_empty());
        assert!(
            !sim.events
                .iter()
                .any(|event| matches!(event, ClientEvent::Played { .. }))
        );
    }
}

#[test]
fn granted_next_digivolution_and_printed_reducers_share_the_ordering_menu() {
    let registry = Registry::new(vec![
        &SUBJECT,
        crate::cards::card("BT2-045").unwrap(),
        crate::cards::card("BT3-103").unwrap(),
    ]);
    let mut game = Game::new();
    game.players[0].battle.extend([
        field(1, &[SUBJECT.number], false),
        field(2, &[SUBJECT.number], false),
    ]);
    game.next_digisorption_window = Some(crate::state::DigisorptionWindow {
        color: None,
        from_level: None,
        to_level: None,
        reduce: 5,
        source: "BT3-103".into(),
        gate: PROBE_EFFECT.text().clone(),
        pick: PROBE_EFFECT.text().clone(),
        cost: crate::state::DigisorptionCost::SuspendDigimon,
    });
    let mut paused = game.clone();
    let mut sim = Sim::new(&mut paused, &registry, &[]);
    let pause = sim
        .poll_would_digivolve(
            0,
            1,
            &"BT2-045".into(),
            digivolve::DigivolveOrigin::Hand,
            None,
            0,
        )
        .unwrap_err();
    let DecisionKind::ChooseReaction { options, .. } = pause.0.kind else {
        panic!("expected common ordering menu");
    };
    assert_eq!(
        options
            .iter()
            .map(|option| option.card.as_str())
            .collect::<Vec<_>>(),
        ["BT2-045", "BT3-103"]
    );
    let answers = [
        Answer::Number(1),
        Answer::Iids(vec![1]),
        Answer::Bool(true),
        Answer::Iids(vec![2]),
    ];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    assert_eq!(
        sim.poll_would_digivolve(
            0,
            1,
            &"BT2-045".into(),
            digivolve::DigivolveOrigin::Hand,
            None,
            0
        )
        .unwrap(),
        7
    );
    assert!(
        sim.game.players[0]
            .battle
            .iter()
            .all(|instance| instance.suspended)
    );
    assert!(sim.game.next_digisorption_window.is_none());
}

#[test]
fn shinegreymon_option_only_observes_deleted_or_returned_tamers() {
    static TAMER: CardDef = CardDef {
        number: "BATCH-TAMER",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&TAMER, crate::cards::card("BT17-099").unwrap()]);
    for (operation, expected) in [
        (
            crate::SimultaneousData::Delete {
                targets: vec![2, 3],
            },
            1,
        ),
        (
            crate::SimultaneousData::ReturnToHand {
                targets: vec![2, 3],
            },
            1,
        ),
        (
            crate::SimultaneousData::ReturnToDeck {
                targets: vec![2, 3],
                top: false,
            },
            0,
        ),
        (
            crate::SimultaneousData::FieldToSecurity {
                targets: vec![2, 3],
                top: true,
                face_up: false,
            },
            0,
        ),
    ] {
        let mut game = Game::new();
        game.turn_count = 3;
        game.players[0].battle.extend([
            field(1, &["BT17-099"], false).with_effect_placement(),
            field(2, &[TAMER.number], false),
            field(3, &[TAMER.number], false),
        ]);
        let answers = [Answer::Indices(vec![0, 1])];
        let mut sim = Sim::new(&mut game, &registry, &answers);
        sim.apply_sequence(vec![crate::OpData::Simultaneous(operation)], None, 1, 0)
            .unwrap();
        assert_eq!(
            sim.game
                .pending
                .iter()
                .filter(|p| p.source == "BT17-099")
                .count(),
            expected
        );
    }
}

#[test]
fn two_overclocks_cannot_finish_two_attacks_in_one_end_of_turn_window() {
    let registry = Registry::new(vec![
        &SUBJECT,
        crate::cards::card("ST19-12").unwrap(),
        crate::cards::card("ST19-Familiar").unwrap(),
    ]);
    for reverse in [false, true] {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.next_iid = 10;
        game.players[0].battle = vec![
            field(1, &["ST19-12"], false),
            field(2, &["ST19-12"], false),
            field(3, &["ST19-Familiar"], false),
            field(4, &["ST19-Familiar"], false),
        ];
        if reverse {
            game.players[0].battle.swap(0, 1);
        }
        game.players[1].security = vec![SUBJECT.number.into(); 5];
        game.players[1].deck = vec![SUBJECT.number.into(); 3];
        let mut engine = Engine::new(game, &registry);
        let mut result = engine.act(Action::Pass);
        for _ in 0..30 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::ChooseDigimon { options, .. } => {
                    Answer::Iids(vec![*options.iter().find(|&&iid| iid >= 3).unwrap()])
                }
                kind => panic!("unexpected question {kind:?}"),
            };
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            engine.committed().players[1].security.len(),
            4,
            "only the first ordered Overclock can declare an attack"
        );
    }
}

#[test]
fn a_security_or_trash_responder_can_save_either_simultaneous_leaver() {
    for (leaver, responder, security) in
        [("ST22-03", "ST22-10", true), ("BT7-062", "BT17-065", false)]
    {
        let registry = Registry::new(vec![
            crate::cards::card(leaver).unwrap(),
            crate::cards::card(responder).unwrap(),
        ]);
        for targets in [vec![1, 2], vec![2, 1]] {
            let mut game = Game::new();
            game.players[0].battle = vec![field(1, &[leaver], false), field(2, &[leaver], true)];
            if security {
                game.players[0].security.push(responder.into());
                game.players[0].security[0].faceup = true;
            } else {
                game.players[0].trash.push(responder.into());
            }
            let answers = if security {
                vec![
                    Answer::Optional(Some(Box::new(Answer::Bool(true)))),
                    Answer::Iids(vec![2]),
                ]
            } else {
                vec![Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))]
            };
            let mut partial = game.clone();
            let mut paused = Sim::new(&mut partial, &registry, &answers[..usize::from(security)]);
            let question = paused
                .apply_sequence(
                    vec![crate::OpData::Simultaneous(
                        crate::SimultaneousData::Delete {
                            targets: targets.clone(),
                        },
                    )],
                    None,
                    1,
                    0,
                )
                .unwrap_err();
            assert!(
                matches!(question.0.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. }
                if options.len() == 2 && options.contains(&1) && options.contains(&2))
            );
            assert_eq!(paused.game.players[0].battle.len(), 2);
            if security {
                assert!(
                    paused.game.players[0].security.is_empty(),
                    "pay before choosing protection"
                );
            } else {
                assert_eq!(
                    paused.game.players[0].trash.len(),
                    1,
                    "choose before paying evolution"
                );
            }
            let mut sim = Sim::new(&mut game, &registry, &answers);
            sim.apply_sequence(
                vec![crate::OpData::Simultaneous(
                    crate::SimultaneousData::Delete { targets },
                )],
                None,
                1,
                0,
            )
            .unwrap();
            assert!(
                sim.find_instance(1).is_none(),
                "{responder} must not choose the first member"
            );
            assert!(
                sim.find_instance(2).is_some(),
                "{responder} must save the chosen member"
            );
            assert_eq!(
                sim.used,
                answers.len(),
                "the target choice must be consumed"
            );
        }
    }
}

#[test]
fn two_mandalas_can_each_save_a_member_after_the_first_payment_shifts_security() {
    let registry = Registry::new(vec![
        crate::cards::card("ST22-03").unwrap(),
        crate::cards::card("ST22-10").unwrap(),
    ]);
    let mut game = Game::new();
    game.players[0].battle = vec![field(1, &["ST22-03"], false), field(2, &["ST22-03"], true)];
    game.players[0].security = vec![SecCard::up("ST22-10".into()); 2];
    let answers = [
        Answer::Number(0),
        Answer::Iids(vec![2]),
        Answer::Optional(Some(Box::new(Answer::Bool(true)))),
        Answer::Iids(vec![1]),
    ];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    sim.apply_sequence(
        vec![crate::OpData::Simultaneous(
            crate::SimultaneousData::Delete {
                targets: vec![1, 2],
            },
        )],
        None,
        1,
        0,
    )
    .unwrap();
    assert_eq!(sim.game.players[0].battle.len(), 2);
    assert!(sim.game.players[0].security.is_empty());
    assert_eq!(sim.game.players[0].trash.len(), 2);
    assert_eq!(sim.used, answers.len());
}

#[test]
fn suspension_facts_include_all_newly_active_persistent_dp() {
    let registry = Registry::new(vec![
        crate::cards::card("BT1-071").unwrap(),
        crate::cards::card("ST17-02").unwrap(),
        crate::cards::card("BT8-047").unwrap(),
        crate::cards::card("BT9-018").unwrap(),
    ]);
    for inherited in ["ST17-02", "BT8-047"] {
        for targets in [vec![2, 3], vec![3, 2]] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.players[0].battle.push(field(1, &["BT9-018"], false));
            game.players[1].battle.extend([
                field(2, &[inherited, "BT1-071"], false),
                field(3, &[inherited, "BT1-071"], false),
            ]);
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.suspend_together(&targets, None, 0, 0).unwrap();
            sim.settle().unwrap();
            assert_eq!(
                sim.game.players[1].battle.len(),
                2,
                "Both suspended Digimon have 7000 DP with {inherited}"
            );
        }
    }
}

#[test]
fn security_end_turn_and_vortex_share_the_pending_choice() {
    let registry = Registry::new(vec![
        &SUBJECT,
        crate::cards::card("ST18-12").unwrap(),
        crate::cards::card("BT25-039").unwrap(),
        crate::cards::card("BT25-059").unwrap(),
    ]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 2;
    game.players[0].battle.push(field(1, &["ST18-12"], false));
    game.players[1]
        .battle
        .push(field(2, &[SUBJECT.number], true));
    game.players[0]
        .security
        .push(crate::state::SecCard::up("BT25-039".into()));
    game.players[0].hand.push("BT25-059".into());
    let mut engine = Engine::new(game, &registry);
    assert_eq!(engine.act(Action::Pass), StepResult::AwaitDecision);
    let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind else {
        panic!("Security and field effects must share the turn-end ordering menu");
    };
    assert!(
        options
            .iter()
            .any(|o| o.keyword.as_deref() == Some("Vortex"))
    );
    let siren = options.iter().position(|o| o.card == "BT25-039").unwrap();
    assert_eq!(
        engine.answer_choice(Answer::Number(siren as i32)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.decision().unwrap().prompt.source.as_deref(),
        Some("BT25-039")
    );
}

#[test]
fn face_down_security_does_not_trigger_at_turn_end() {
    let registry = Registry::new(vec![crate::cards::card("BT20-052").unwrap()]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 2;
    game.players[1].security.push("BT20-052".into());
    game.players[0].deck = vec!["BT20-052".into(); 5];
    game.players[1].deck = vec!["BT20-052".into(); 5];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(engine.act(Action::Pass), StepResult::Idle);
    assert_eq!(engine.committed().players[1].security.len(), 1);
    assert!(engine.committed().players[1].battle.is_empty());
}

#[test]
fn security_turn_end_copies_keep_their_identity_after_an_earlier_self_play() {
    let registry = Registry::new(vec![crate::cards::card("BT20-052").unwrap()]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 2;
    game.players[1].security = vec![crate::state::SecCard::up("BT20-052".into()); 2];
    for p in &mut game.players {
        p.deck = vec!["BT20-052".into(); 5];
    }
    let mut engine = Engine::new(game, &registry);
    assert_eq!(engine.act(Action::Pass), StepResult::AwaitDecision);
    let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind else {
        panic!("both security copies must be offered");
    };
    assert_eq!(options.len(), 2);
    // The lower copy moves first, shifting the remaining copy's security slot.
    assert_eq!(engine.answer_choice(Answer::Number(1)), StepResult::Idle);
    assert!(engine.committed().players[1].security.is_empty());
    assert_eq!(engine.committed().players[1].battle.len(), 2);
}

#[test]
fn a_security_pending_must_still_be_face_up_when_it_activates() {
    let registry = Registry::new(vec![crate::cards::card("BT20-052").unwrap()]);
    let mut game = Game::new();
    game.players[1]
        .security
        .push(crate::state::SecCard::up("BT20-052".into()));
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.enqueue_security_triggers(
        1,
        &crate::LiveEvent::OpponentTurnEnded,
        When::EndOfOpponentTurn,
        0,
    )
    .unwrap();
    assert_eq!(sim.game.pending.len(), 1);
    sim.game.players[1].security[0].faceup = false;
    sim.prune_dead_pending().unwrap();
    assert!(sim.game.pending.is_empty());
}

#[test]
fn security_shuffle_cancels_only_its_ineligible_pending_and_hides_positions() {
    let registry = Registry::new(vec![crate::cards::card("BT20-052").unwrap()]);
    let mut game = Game::new();
    for player in &mut game.players {
        player.security = vec![crate::state::SecCard::up("BT20-052".into()); 2];
    }
    let mut sim = Sim::new(&mut game, &registry, &[]);
    for owner in 0..2 {
        sim.enqueue_security_triggers(
            owner,
            &crate::LiveEvent::OpponentTurnEnded,
            When::EndOfOpponentTurn,
            0,
        )
        .unwrap();
    }
    let other: Vec<_> = sim.game.pending[2..]
        .iter()
        .map(|pending| (pending.anchor, pending.origin.clone()))
        .collect();
    let tracked = sim
        .decisions
        .information
        .track_public(sim.game, ZoneId::Security(0), 0)
        .unwrap();
    assert_eq!(sim.game.pending.len(), 4);
    assert!(sim.op_shuffle_security(0));
    assert_eq!(sim.decisions.information.tracked_slot(tracked), None);
    assert_eq!(sim.game.pending.len(), 2);
    assert_eq!(
        sim.game
            .pending
            .iter()
            .map(|pending| (pending.anchor, pending.origin.clone()))
            .collect::<Vec<_>>(),
        other
    );
    // Preserve the existing cancellation even if a later processing reveals the source again.
    assert!(sim.op_flip_security_face_up(0, 0).unwrap());
    assert_eq!(sim.game.pending.len(), 2);
}

#[test]
fn mastemon_shuffle_cancels_sirenmon_pending_across_save_and_restore() {
    let registry = Registry::new(
        [
            "ST10-04", "ST10-05", "ST10-12", "ST10-06", "BT25-039", "BT3-056", "ST1-02",
        ]
        .into_iter()
        .map(|number| crate::cards::card(number).unwrap())
        .collect(),
    );
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 2;
    game.rng = 529;
    game.next_iid = 3;
    game.players[0].battle = vec![
        field(1, &["ST10-04", "ST10-05"], false),
        field(2, &["ST10-12"], false),
    ];
    game.players[0].hand = vec!["ST10-06".into(), "BT3-056".into()];
    game.players[0].security = vec![
        crate::state::SecCard::up("BT25-039".into()),
        "ST1-02".into(),
        "ST1-02".into(),
    ];
    for player in &mut game.players {
        player.deck = vec!["ST1-02".into(); 5];
    }
    let mut completed = Vec::new();
    for restore in [false, true] {
        let mut engine = Engine::new(game.clone(), &registry);
        assert_eq!(engine.act(Action::Pass), StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind else {
            panic!("field and face-up security effects must both be pending");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(options[0].inherited_from.as_deref(), Some("ST10-04"));
        assert_eq!(options[1].card, "BT25-039");
        for answer in [
            Answer::Number(0),
            Answer::Indices(vec![0, 1, 2]),
            Answer::Number(1),
        ] {
            if restore {
                let saved = serde_json::to_value(engine.snapshot()).unwrap();
                let decision = engine.decision().cloned();
                engine = Engine::restore(serde_json::from_value(saved.clone()).unwrap(), &registry);
                assert_eq!(engine.decision(), decision.as_ref());
                let _ =
                    crate::legal_actions(engine.game(), &registry).expect("board query settles");
                assert_eq!(serde_json::to_value(engine.snapshot()).unwrap(), saved);
            }
            assert_eq!(engine.answer_choice(answer), StepResult::AwaitDecision);
        }
        assert_eq!(
            engine.decision().unwrap().prompt.source.as_deref(),
            Some("ST10-06")
        );
        assert!(engine.decision().unwrap().prompt.inspection.is_some());
        if restore {
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
        }
        engine.answer_choice(Answer::Bool(false));
        assert_eq!(engine.committed().turn, 1);
        let owner = &engine.committed().players[0];
        assert!(owner.security.iter().all(|card| !card.faceup));
        assert!(owner.hand.iter().any(|card| card == "BT3-056"));
        assert_eq!(owner.battle.len(), 1);
        assert_eq!(owner.battle[0].top().map(String::as_str), Some("ST10-06"));
        let events: Vec<_> = engine
            .completed_steps()
            .iter()
            .flat_map(|step| step.events.iter())
            .collect();
        assert!(
            events
                .iter()
                .any(|event| matches!(event, ClientEvent::SecurityShuffled { player: 0 }))
        );
        assert!(!events.iter().any(|event| matches!(event,
            ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some("BT25-039")
        )));
        completed.push(serde_json::to_value(engine.snapshot()).unwrap());
    }
    assert_eq!(completed[0], completed[1]);
}

#[test]
fn declining_immediate_options_keeps_the_mandatory_reduction() {
    let registry = Registry::new(vec![
        &SUBJECT,
        crate::cards::card("BT11-059").unwrap(),
        crate::cards::card("BT2-088").unwrap(),
    ]);
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.players[0].battle.extend([
        field(1, &[SUBJECT.number], false),
        field(2, &["BT2-088"], false),
    ]);
    let answers = [Answer::Number(2)];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    let reduction = sim
        .poll_would_digivolve(
            0,
            1,
            &"BT11-059".into(),
            digivolve::DigivolveOrigin::Hand,
            None,
            0,
        )
        .unwrap();
    assert_eq!(reduction, 1);
    assert!(!sim.game.players[0].battle[1].suspended);
}

#[test]
fn batch_play_pays_board_costs_and_spends_each_breeding_effect_once() {
    static GREEN: CardDef = CardDef {
        number: "BATCH-GREEN",
        colors: &[Color::Green],
        effects: &[],
        ..SUBJECT
    };
    static TAMER: CardDef = CardDef {
        number: "BATCH-GREEN-TAMER",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static NAMED: CardDef = CardDef {
        number: "BATCH-ARUKENIMON",
        name: "アルケニモン",
        effects: &[],
        ..SUBJECT
    };
    static EATER: CardDef = CardDef {
        number: "BATCH-EATER",
        traits: &[crate::TypeTrait::TEST_EATER],
        effects: &[],
        ..SUBJECT
    };
    static DEMON: CardDef = CardDef {
        number: "BATCH-DEMON",
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        effects: &[],
        ..SUBJECT
    };
    for (responder, played, breeding) in [
        ("BT14-046", &TAMER, false),
        ("BT16-089", &NAMED, false),
        ("BT22-079", &EATER, true),
        ("BT22-080", &EATER, true),
        ("BT23-073", &EATER, true),
        ("EX6-006", &DEMON, true),
    ] {
        let registry = Registry::new(vec![crate::cards::card(responder).unwrap(), played, &GREEN]);
        for reverse in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 4;
            game.next_iid = 20;
            if breeding {
                game.players[0]
                    .breeding
                    .push(field(1, &[responder, GREEN.number], false));
            } else {
                game.players[0].battle.push(field(1, &[responder], false));
            }
            game.players[0]
                .battle
                .push(field(2, &[GREEN.number], false));
            game.players[0].hand = vec![played.number.into(); 2];
            let answers = match responder {
                "BT14-046" => vec![Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
                "BT16-089" | "EX6-006" => {
                    vec![Answer::Optional(Some(Box::new(Answer::Bool(true))))]
                }
                _ => vec![Answer::Bool(true)],
            };
            let mut sim = Sim::new(&mut game, &registry, &answers);
            let indices = if reverse { vec![1, 0] } else { vec![0, 1] };
            let applied = sim
                .apply_sequence(
                    crate::SimultaneousData::PlayWithoutPaying {
                        sources: indices
                            .into_iter()
                            .map(|index| crate::PlaySourceData::Zone {
                                player: 0,
                                zone: Zone::Hand,
                                index,
                            })
                            .collect(),
                        trigger_on_play: false,
                        enters_suspended: false,
                        then_grant: None,
                    }
                    .into_ops(),
                    None,
                    0,
                    0,
                )
                .unwrap();
            assert_eq!(applied.played().len(), 2);
            assert_eq!(sim.used, answers.len(), "{responder}");
            assert_eq!(sim.game.memory, 4);
            if responder == "BT14-046" {
                assert!(
                    sim.game.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap()
                        .suspended
                );
            } else if responder == "BT16-089" {
                assert!(!sim.game.players[0].battle.iter().any(|i| i.iid == 1));
                assert!(sim.game.players[0].trash.iter().any(|c| c == responder));
            }
            if breeding {
                let uses: Vec<_> = sim
                    .game
                    .used_counts()
                    .iter()
                    .filter(|((_, card, _), _)| card == responder)
                    .map(|(_, uses)| *uses)
                    .collect();
                assert_eq!(uses, vec![1]);
            }
        }
    }
}

#[test]
fn simultaneous_xros_permissions_belong_to_each_matching_member() {
    static MATERIAL: CardDef = CardDef {
        number: "BATCH-XROS-MATERIAL",
        name: "シャウトモン",
        effects: &[],
        ..SUBJECT
    };
    const INCOMING: CardDef = CardDef {
        number: "BATCH-XROS-INCOMING",
        traits: &[
            crate::TypeTrait::XROS_HEART,
            crate::TypeTrait::BLUE_FLARE,
            crate::TypeTrait::COMPOSITE,
            crate::TypeTrait::TWILIGHT,
            crate::TypeTrait::BAGRA_ARMY,
        ],
        digixros: &[XrosReq {
            materials: &[XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シャウトモン"]),
                max: 4,
                ..XrosMaterialSpec::EMPTY
            }],
            cost_reduction: 1,
            distinct_numbers: false,
            distinct_names: false,
        }],
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    assert!(
                        matches!(&ctx.event, crate::LiveEvent::Played { play } if play.by_effect)
                    );
                    let count = ctx.event.digixros_material_count().unwrap_or(0);
                    assert_eq!(
                        count,
                        ctx.game
                            .instance(&ctx.self_iid.clone().unwrap())
                            .unwrap()
                            .stack()
                            .len()
                            - 1
                    );
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        )],
        ..SUBJECT
    };
    static OTHER: CardDef = CardDef {
        number: "BATCH-XROS-OTHER",
        traits: &[],
        ..INCOMING
    };
    static DRIVER: CardDef = CardDef {
        number: "BATCH-XROS-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if ctx.game.hand_len(ctx.controller) == 1 {
                        return Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: ctx.controller,
                                zone: Zone::Hand,
                                index: 0,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                enters_suspended: false,
                                then_grant: None,
                            },
                        ]));
                    }
                    Ok(crate::OutcomeData::Sequence(
                        crate::SimultaneousData::PlayWithoutPaying {
                            sources: (0..ctx.game.hand_len(ctx.controller))
                                .map(|index| crate::PlaySourceData::Zone {
                                    player: ctx.controller,
                                    zone: Zone::Hand,
                                    index,
                                })
                                .collect(),
                            trigger_on_play: true,
                            enters_suspended: false,
                            then_grant: None,
                        }
                        .into_ops(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    for (tamer, copies) in [
        ("BT19-079", 1),
        ("BT19-081", 1),
        ("BT19-087", 1),
        ("EX10-064", 1),
        ("BT10-087", 1),
        ("BT10-088", 1),
        ("BT11-095", 1),
        ("EX4-062", 1),
        ("EX10-064", 2),
    ] {
        let trash_allowed = ["BT19-087", "EX10-064", "EX4-062"].contains(&tamer);
        let per_member = copies * if trash_allowed { 2 } else { 1 };
        let unrestricted = ["BT19-079", "BT19-081", "BT19-087", "EX10-064"].contains(&tamer);
        let trait_unrestricted = ["BT10-087", "BT10-088", "BT11-095"].contains(&tamer);
        let registry = Registry::new(vec![
            &DRIVER,
            &INCOMING,
            &OTHER,
            &MATERIAL,
            crate::cards::card(tamer).unwrap(),
        ]);
        for incoming in [
            vec![INCOMING.number],
            vec![INCOMING.number, INCOMING.number],
            vec![INCOMING.number, OTHER.number],
            vec![OTHER.number, INCOMING.number],
        ] {
            for (accept, use_materials) in [(false, false), (true, false), (true, true)] {
                if copies == 2 && !accept {
                    continue;
                }
                let permitted = incoming.len() == 1 || unrestricted;
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.memory = 5;
                game.next_iid = 100;
                game.players[0].hand = incoming.iter().map(|c| (*c).into()).collect();
                game.players[0].battle = vec![
                    field(1, &[DRIVER.number], false),
                    field(
                        2,
                        &[
                            MATERIAL.number,
                            MATERIAL.number,
                            MATERIAL.number,
                            MATERIAL.number,
                            tamer,
                        ],
                        false,
                    ),
                ];
                game.players[0].trash = vec![MATERIAL.number.into(); 4];
                if copies == 2 {
                    game.players[0].battle.push(field(3, &[tamer], false));
                }
                let mut engine = Engine::new(game, &registry);
                let under_cids: Vec<_> = engine.committed().players[0].battle[1]
                    .stack
                    .iter()
                    .take(4)
                    .map(|card| card.card.identity.cid)
                    .collect();
                let trash_cids: Vec<_> = engine.committed().players[0]
                    .trash
                    .iter()
                    .map(|card| card.identity.cid)
                    .collect();
                let mut step = engine.act(Action::ActivateMain { iid: 1 });
                let mut gates = 0;
                let mut picks = 0;
                for _ in 0..12 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().unwrap().clone();
                    let answer = match decision.kind.selection_kind() {
                        DecisionKind::YesNo | DecisionKind::Confirm => {
                            gates += 1;
                            Answer::Bool(accept)
                        }
                        DecisionKind::ChooseMaterials {
                            options,
                            zones,
                            min: min_total,
                            constraints,
                            ..
                        } => {
                            assert_eq!(*min_total, 0);
                            assert_eq!(
                                options.len(),
                                (if trash_allowed { 8 } else { 4 })
                                    - if use_materials { picks * per_member } else { 0 },
                                "selected copies cannot be offered twice"
                            );
                            if trash_allowed {
                                assert!(constraints.limits.iter().any(|limit| {
                                    limit
                                        .indices
                                        .iter()
                                        .all(|&i| zones[i] == CardZone::UnderTamer)
                                        && limit.max == copies
                                }));
                                assert!(constraints.limits.iter().any(|limit| {
                                    limit.indices.iter().all(|&i| zones[i] == CardZone::Trash)
                                        && limit.max == copies
                                }));
                            }
                            let mut selected: Vec<_> = zones
                                .iter()
                                .enumerate()
                                .filter(|(_, zone)| **zone == CardZone::UnderTamer)
                                .take(copies)
                                .map(|(index, _)| index)
                                .collect();
                            if trash_allowed {
                                selected.extend(
                                    zones
                                        .iter()
                                        .enumerate()
                                        .filter(|(_, zone)| **zone == CardZone::Trash)
                                        .take(copies)
                                        .map(|(index, _)| index),
                                );
                            }
                            picks += 1;
                            assert_eq!(
                                engine.answer_choice(Answer::Indices(vec![0, 0])),
                                StepResult::AwaitDecision
                            );
                            assert_eq!(engine.decision(), Some(&decision));
                            Answer::Indices(if use_materials { selected } else { vec![] })
                        }
                        DecisionKind::ChooseReaction { .. } => {
                            gates += 1;
                            Answer::Number(0)
                        }
                        DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                        DecisionKind::OrderCards {
                            constraints,
                            selected,
                            ..
                        } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                        other => panic!("unexpected {other:?}"),
                    };
                    engine = Engine::restore(
                        serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap())
                            .unwrap(),
                        &registry,
                    );
                    step = engine.answer_choice(answer);
                }
                assert_eq!(step, StepResult::Idle, "{tamer}, {incoming:?}, {accept}");
                assert_eq!(gates, copies * usize::from(permitted));
                assert_eq!(
                    picks,
                    if accept && permitted {
                        incoming
                            .iter()
                            .filter(|c| **c == INCOMING.number || trait_unrestricted)
                            .count()
                    } else {
                        0
                    }
                );
                let game = engine.committed();
                assert_eq!(game.memory, 5);
                assert_eq!(game.players[0].battle[1].suspended, accept && permitted);
                assert_eq!(
                    game.players[0].battle[1].stack.len(),
                    5 - if use_materials { picks * copies } else { 0 }
                );
                assert_eq!(
                    game.players[0].trash.len(),
                    4 - if trash_allowed && use_materials {
                        picks * copies
                    } else {
                        0
                    }
                );
                let entered: Vec<_> = game.players[0]
                    .battle
                    .iter()
                    .filter(|i| i.iid >= 100)
                    .collect();
                assert_eq!(entered.len(), incoming.len());
                let mut material_member = 0;
                for (instance, card) in entered.iter().zip(&incoming) {
                    let matched = *card == INCOMING.number || trait_unrestricted;
                    if accept && permitted && matched && use_materials {
                        let start = material_member * copies;
                        let mut expected = under_cids[start..start + copies].to_vec();
                        if trash_allowed {
                            expected.extend_from_slice(&trash_cids[start..start + copies]);
                        }
                        let actual: Vec<_> = instance
                            .stack
                            .iter()
                            .take(instance.under_len())
                            .map(|card| card.card.identity.cid)
                            .collect();
                        expected.reverse();
                        assert_eq!(
                            actual, expected,
                            "each entrant receives its chosen top-first order"
                        );
                        material_member += 1;
                    }
                    assert_eq!(
                        instance.stack.len(),
                        1 + per_member
                            * usize::from(accept && permitted && matched && use_materials)
                    );
                }
            }
        }
    }
}
