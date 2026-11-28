use crate::*;

fn game() -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 10;
    game.turn_count = 2;
    game.next_iid = 100;
    for side in &mut game.players {
        side.deck = vec!["ST1-03".into(); 20];
    }
    game
}

fn finish<'r>(
    engine: &mut Engine<'r>,
    registry: &'r Registry,
    mut step: StepResult,
    use_materials: bool,
) -> Vec<Answer> {
    let mut tape = Vec::new();
    for _ in 0..60 {
        if step != StepResult::AwaitDecision {
            assert_eq!(step, StepResult::Idle);
            return tape;
        }
        let snapshot = serde_json::to_string(&engine.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_str(&snapshot).unwrap(), registry);
        assert_eq!(restored.decision(), engine.decision());
        *engine = restored;
        let answer = match engine.decision().unwrap().kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseCards { options, min, .. } => {
                Answer::Indices((0..usize::from(*min).max(1).min(options.len())).collect())
            }
            DecisionKind::ChooseMaterials {
                constraints,
                min,
                preview,
                ..
            } => {
                assert!(preview.is_some());
                if use_materials {
                    let count = constraints.capacities.iter().sum::<usize>().max(*min);
                    Answer::Indices(constraints.complete_selection(&[], count).unwrap())
                } else {
                    Answer::Indices(vec![])
                }
            }
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            other => panic!("unexpected question {other:?}"),
        };
        tape.push(answer.clone());
        step = engine.answer_choice(answer);
    }
    panic!("question loop");
}

#[test]
fn real_effect_assembly_prices_and_places_exact_materials_through_replay() {
    let registry = card_registry();
    for use_materials in [false, true] {
        let mut game = game();
        game.players[0]
            .breeding
            .push(Instance::new(1, vec!["EX9-005".into()]));
        game.players[0].hand = vec!["EX9-047".into()];
        game.players[0].trash = vec!["EX9-048".into(); 4];
        let action = Action::ActivateMain { iid: 1 };
        let mut engine = Engine::new(game.clone(), &registry);
        let step = engine.act(action.clone());
        let tape = finish(&mut engine, &registry, step, use_materials);
        let final_game = engine.committed();
        assert_eq!(final_game.memory, if use_materials { 8 } else { 5 });
        assert!(final_game.players[0].breeding.is_empty());
        let stack = final_game.players[0].battle[0].stack();
        assert_eq!(stack.first().map(String::as_str), Some("EX9-005"));
        assert_eq!(stack.last().map(String::as_str), Some("EX9-047"));
        assert_eq!(
            stack.iter().filter(|c| *c == "EX9-048").count(),
            if use_materials { 4 } else { 0 }
        );
        assert_eq!(
            final_game.players[0].trash.len(),
            if use_materials { 0 } else { 4 }
        );
        let mut replay = Engine::new(game, &registry);
        replay.act(action);
        for answer in tape {
            replay.answer_choice(answer);
        }
        assert_eq!(
            serde_json::to_value(replay.committed()).unwrap(),
            serde_json::to_value(final_game).unwrap()
        );
        assert_eq!(replay.events(), engine.events());
    }
}

#[test]
fn real_breeding_play_offers_assembly_and_digixros_without_on_play() {
    let registry = card_registry();
    for target in ["EX9-047", "BT10-061"] {
        let mut game = game();
        game.memory = -3;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["BT16-083".into()]));
        game.players[0].trash = vec!["BT1-001".into()];
        game.players[0].hand = vec![target.into()];
        if target == "EX9-047" {
            game.players[0].trash.extend(vec!["EX9-048".into(); 4]);
        } else {
            game.players[0].hand.extend(vec!["BT10-061".into(); 2]);
        }
        let mut engine = Engine::new(game, &registry);
        let step = engine.act(Action::AdvancePhase);
        finish(&mut engine, &registry, step, true);
        let game = engine.committed();
        assert_eq!(game.players[0].breeding.len(), 1);
        let card = &game.players[0].breeding[0];
        assert!(card.entered_by_effect);
        assert_eq!(card.stack().len(), if target == "EX9-047" { 5 } else { 3 });
        assert_eq!(card.stack_top().map(String::as_str), Some(target));
        assert_eq!(game.memory, -3);
        assert_eq!(
            game.players[0].deck.len(),
            20,
            "BT10-061 On Play must not reveal cards in breeding"
        );
        assert!(!engine.events().iter().any(|event| matches!(event, ClientEvent::Played { card, .. } if card.card.as_deref() == Some(target))));
    }
}

// Synthetic cards isolate entry/payment permutations that no single printed card offers.
const MATERIAL: CardDef = CardDef {
    number: "ASM-PART",
    name: "Assembly part",
    card_type: CardType::Digimon,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};
const TARGET: CardDef = CardDef {
    number: "ASM-TARGET",
    name: "Assembly target",
    card_type: CardType::Digimon,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(7),
    assembly: Some(AssemblyReq {
        discount: 3,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: |d| d.definition().number == MATERIAL.number,
            count: 2,
        }]),
    }),
    ..CardDef::EMPTY
};

fn assembly_game(zone: Zone) -> Game {
    let mut g = game();
    g.players[0].trash = vec![MATERIAL.number.into(); 2];
    match zone {
        Zone::Hand => g.players[0].hand.push(TARGET.number.into()),
        Zone::Trash => g.players[0].trash.insert(1, TARGET.number.into()),
        _ => unreachable!(),
    }
    g
}

#[test]
fn assembly_payment_and_destination_matrix_keeps_physical_sources() {
    static LOCK: CardDef = CardDef {
        number: "ASM-LOCK",
        card_type: CardType::Digimon,
        dp: CardNumber::new(1000),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::PlayCostReduction,
            condition: None,
        }],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&MATERIAL, &TARGET, &LOCK]);
    for zone in [Zone::Hand, Zone::Trash] {
        for breeding in [false, true] {
            for locked in [false, true] {
                for payment in [
                    Payment::FULL,
                    Payment::PrintedCost { discount: 1 },
                    Payment::Specified(3),
                    Payment::WithoutPaying,
                ] {
                    let mut g = assembly_game(zone);
                    if locked {
                        g.players[1]
                            .battle
                            .push(Instance::new(2, vec![LOCK.number.into()]));
                    }
                    let index = usize::from(zone == Zone::Trash);
                    let op = if breeding {
                        match zone {
                            Zone::Hand => crate::OpData::PlayHandCardToBreeding {
                                player: 0,
                                hand_index: index,
                                payment,
                            },
                            Zone::Trash => crate::OpData::PlayTrashCardToBreeding {
                                player: 0,
                                trash_index: index,
                                payment,
                            },
                            _ => unreachable!(),
                        }
                    } else {
                        crate::OpData::PlayCardFromZone {
                            player: 0,
                            zone,
                            index,
                            payment,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        }
                    };
                    let mut probe = g.clone();
                    let mut sim = super::Sim::new(&mut probe, &registry, &[]);
                    let question = sim.apply_op(op.clone(), None, 0, 0).unwrap_err();
                    let DecisionKind::ChooseMaterials {
                        min,
                        optional,
                        preview: Some(preview),
                        ..
                    } = question.0.kind
                    else {
                        panic!("exact material question");
                    };
                    assert_eq!(min, 2);
                    assert!(optional);
                    let expected = match payment {
                        Payment::WithoutPaying => None,
                        Payment::Specified(n) => Some(if locked { n } else { (n - 3).max(0) }),
                        Payment::PrintedCost { discount } => {
                            Some(if locked { 7 } else { 4 - discount })
                        }
                    };
                    assert_eq!(preview.costs[2], expected);
                    assert_eq!(
                        preview.destination,
                        if breeding {
                            Zone::Breeding
                        } else {
                            Zone::BattleArea
                        }
                    );
                    let answers = [Answer::Indices(vec![0, 1])];
                    let mut sim = super::Sim::new(&mut g, &registry, &answers);
                    assert!(sim.apply_op(op, None, 0, 0).unwrap().took());
                    assert_eq!(sim.game.memory, 10 - expected.unwrap_or(0));
                    let side = &sim.game.players[0];
                    let entered = if breeding {
                        &side.breeding[0]
                    } else {
                        &side.battle[0]
                    };
                    assert_eq!(
                        entered.stack(),
                        [MATERIAL.number, MATERIAL.number, TARGET.number]
                    );
                    assert!(side.hand.is_empty() && side.trash.is_empty());
                    assert!(entered.entered_by_effect);
                    if breeding {
                        assert!(
                            sim.events
                                .iter()
                                .all(|e| !matches!(e, ClientEvent::Played { .. }))
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn assembly_batch_reserves_shared_pool_and_emits_one_simultaneous_group() {
    let registry = Registry::new(vec![&MATERIAL, &TARGET]);
    let mut g = assembly_game(Zone::Hand);
    g.players[0].hand.push(TARGET.number.into());
    let answers = [Answer::Indices(vec![0, 1])];
    let mut sim = super::Sim::new(&mut g, &registry, &answers);
    let sources = (0..2)
        .map(|index| crate::PlaySourceData::Zone {
            player: 0,
            zone: Zone::Hand,
            index,
        })
        .collect();
    let reports = sim
        .play_without_paying_together(sources, true, false, None, None, 0, 0)
        .unwrap();
    assert!(reports.iter().all(crate::OpReportData::took));
    assert_eq!(
        sim.game.players[0]
            .battle
            .iter()
            .map(|i| i.stack().len())
            .collect::<Vec<_>>(),
        [3, 1]
    );
    assert!(sim.game.players[0].trash.is_empty());
    assert!(sim.game.players[0].hand.is_empty());
    assert_eq!(sim.game.memory, 10);
    assert_eq!(
        sim.used, 1,
        "the reserved pool must not offer a second Assembly"
    );
}

#[test]
fn insufficient_materials_explain_the_gap_and_do_not_open_an_empty_picker() {
    let registry = Registry::new(vec![&MATERIAL, &TARGET]);
    let mut g = assembly_game(Zone::Hand);
    g.players[0].trash.pop();
    let reader = super::Reader::new(&g, &registry);
    let note = reader
        .assembly_unavailable(0, TARGET.number, CardZone::Hand)
        .unwrap();
    assert!(note.en.contains("requires 2") && note.en.contains("1 available"));
    let mut sim = super::Sim::new(&mut g, &registry, &[]);
    sim.apply_op(
        crate::OpData::PlayCardFromZone {
            player: 0,
            zone: Zone::Hand,
            index: 0,
            payment: Payment::FULL,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        },
        None,
        0,
        0,
    )
    .unwrap();
    assert_eq!(sim.used, 0);
    assert_eq!(sim.game.memory, 3);
    assert_eq!(sim.game.players[0].battle[0].stack(), [TARGET.number]);
    assert_eq!(sim.game.players[0].trash, [MATERIAL.number]);
}

#[test]
fn another_members_leave_cost_cannot_turn_assembly_into_partial_placement() {
    static LEAVER: CardDef = CardDef {
        number: "ASM-LEAVER",
        name: "Leaver",
        card_type: CardType::Digimon,
        dp: CardNumber::new(2000),
        effects: &[Effect::new(
            When::WouldLeave,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                            order: PlacementOrder::Choose,
                            selections: vec![(0, vec![0])],
                            bottom: true,
                        }),
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static XROS: CardDef = CardDef {
        number: "ASM-XROS",
        name: "Xros",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        digixros: &[XrosReq {
            cost_reduction: 1,
            materials: &[XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["Leaver"]),
                ..XrosMaterialSpec::EMPTY
            }],
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&MATERIAL, &TARGET, &LEAVER, &XROS]);
    let mut g = assembly_game(Zone::Hand);
    g.players[0].hand.push(XROS.number.into());
    g.players[0]
        .battle
        .push(Instance::new(1, vec![LEAVER.number.into()]));
    let answers = [Answer::Indices(vec![0, 1]), Answer::Indices(vec![0])];
    let mut sim = super::Sim::new(&mut g, &registry, &answers);
    let sources = (0..2)
        .map(|index| crate::PlaySourceData::Zone {
            player: 0,
            zone: Zone::Hand,
            index,
        })
        .collect();
    let reports = sim
        .play_without_paying_together(sources, true, false, None, None, 0, 0)
        .unwrap();
    assert!(reports.iter().all(crate::OpReportData::took));
    let side = &sim.game.players[0];
    let assembly = side
        .battle
        .iter()
        .find(|i| i.stack_top().map(String::as_str) == Some(TARGET.number))
        .unwrap();
    assert_eq!(assembly.stack(), [TARGET.number]);
    assert_eq!(side.trash, [MATERIAL.number]);
    assert_eq!(
        side.deck.first().map(|c| c.number().as_str()),
        Some(MATERIAL.number)
    );
}

#[test]
fn assembly_rejects_partial_duplicate_and_stale_answers_without_consuming_cards() {
    let registry = Registry::new(vec![&MATERIAL, &TARGET]);
    let mut engine = Engine::new(assembly_game(Zone::Hand), &registry);
    assert_eq!(
        engine.act(Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: vec![]
        }),
        StepResult::AwaitDecision
    );
    for invalid in [vec![0], vec![0, 0], vec![0, 99]] {
        assert_eq!(
            engine.answer_choice(Answer::Indices(invalid)),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            engine.decision().unwrap().kind,
            DecisionKind::ChooseMaterials { min: 2, .. }
        ));
        assert_eq!(engine.committed().players[0].trash.len(), 2);
        assert_eq!(engine.committed().players[0].hand.len(), 1);
        assert_eq!(engine.committed().memory, 10);
    }
    let step = engine.answer_choice(Answer::Indices(vec![0, 1]));
    finish(&mut engine, &registry, step, true);
    assert_eq!(
        engine.committed().players[0].battle[0].stack(),
        [MATERIAL.number, MATERIAL.number, TARGET.number]
    );
    assert_eq!(engine.committed().memory, 6);
}

#[test]
fn real_pomumon_blocks_both_destinations_before_any_material_question() {
    let registry = card_registry();
    for breeding in [false, true] {
        let mut g = game();
        g.players[0].hand.push("EX9-047".into());
        g.players[0].trash = vec!["EX9-048".into(); 4];
        g.players[1]
            .battle
            .push(Instance::new(1, vec!["BT9-047".into()]));
        let mut sim = super::Sim::new(&mut g, &registry, &[]);
        let op = if breeding {
            crate::OpData::PlayHandCardToBreeding {
                player: 0,
                hand_index: 0,
                payment: Payment::WithoutPaying,
            }
        } else {
            crate::OpData::PlayCardFromZone {
                player: 0,
                zone: Zone::Hand,
                index: 0,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }
        };
        assert!(!sim.apply_op(op, None, 0, 0).unwrap().took());
        assert_eq!(sim.used, 0);
        assert_eq!(sim.game.players[0].hand, ["EX9-047"]);
        assert_eq!(sim.game.players[0].trash.len(), 4);
        assert!(sim.game.players[0].battle.is_empty() && sim.game.players[0].breeding.is_empty());
    }
}

#[test]
fn normal_and_effect_xros_share_pricing_and_count_fulfilled_token_placement() {
    static TOKEN: CardDef = CardDef {
        token: true,
        ..MATERIAL
    };
    static XROS: CardDef = CardDef {
        assembly: None,
        play_cost_mods: &[PlayCostMod { reduction: |_| 1 }],
        digixros: &[XrosReq {
            cost_reduction: 2,
            distinct_names: false,
            distinct_numbers: false,
            materials: &[XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["Assembly part"]),
                ..XrosMaterialSpec::EMPTY
            }],
        }],
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..TARGET
    };
    let registry = Registry::new(vec![&TOKEN, &XROS]);
    for by_effect in [false, true] {
        let mut g = game();
        g.players[0].hand.push(XROS.number.into());
        g.players[0]
            .battle
            .push(Instance::new(1, vec![TOKEN.number.into()]));
        let action = Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Battle(1)],
        };
        let preview = super::Reader::new(&g, &registry)
            .action_cost(&action)
            .unwrap();
        assert_eq!(preview, ActionCost { min: 4, max: 4 });
        let answers = [Answer::Indices(vec![0])];
        let mut sim = super::Sim::new(&mut g, &registry, &answers);
        if by_effect {
            sim.apply_op(
                crate::OpData::PlayCardFromZone {
                    player: 0,
                    zone: Zone::Hand,
                    index: 0,
                    payment: Payment::FULL,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                },
                None,
                0,
                0,
            )
            .unwrap();
        } else {
            sim.digixros(0, 0, &[crate::XrosMaterialData::Battle(1)])
                .unwrap();
        }
        assert_eq!(sim.game.memory, 6);
        assert_eq!(sim.game.players[0].battle[0].stack(), [XROS.number]);
        assert!(sim.game.players[0].trash.is_empty());
        assert!(
            sim.game
                .pending
                .iter()
                .any(|p| p.source == XROS.number && p.event.digixros_material_count() == Some(1))
        );
    }
}

#[test]
fn assembly_advisories_belong_to_play_choices_not_discard_choices() {
    let registry = card_registry();
    let mut g = game();
    g.players[0]
        .breeding
        .push(Instance::new(1, vec!["EX9-005".into()]));
    g.players[0].hand = vec!["EX9-047".into(); 13];
    g.players[0].trash = vec!["EX9-048".into(); 3];
    let mut engine = Engine::new(g, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );

    let decision = engine.decision().unwrap();
    assert!(
        matches!(decision.kind.selection_kind(), DecisionKind::ChooseCards { options, .. } if options.len() == 13)
    );
    assert_eq!(decision.prompt.assembly_notes.len(), 1);
    assert_eq!(decision.prompt.assembly_notes[0].0, "EX9-047");
    assert_eq!(decision.prompt.assembly_notes[0].1, CardZone::Hand);
    assert!(
        decision.prompt.assembly_notes[0]
            .2
            .en
            .contains("3 available")
    );

    let mut g = game();
    g.players[0]
        .battle
        .push(Instance::new(1, vec!["ST1-11".into()]));
    g.players[1]
        .battle
        .push(Instance::new(2, vec!["BT2-069".into(), "ST1-03".into()]).with_suspended(true));
    g.players[1].hand = vec!["EX9-047".into()];
    g.players[1].trash = vec!["EX9-048".into(); 3];
    let mut engine = Engine::new(g, &registry);
    let mut step = engine.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Digimon(2),
    });
    let mut saw_discard = false;
    for _ in 0..20 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let decision = engine.decision().unwrap();
        let answer = match decision.kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert!(options.iter().any(|c| c == "EX9-047"));
                assert!(decision.prompt.assembly_notes.is_empty());
                saw_discard = true;
                Answer::Indices(vec![0])
            }
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            kind => panic!("unexpected {kind:?}"),
        };
        step = engine.answer_choice(answer);
    }
    assert!(saw_discard);
}
