//! Shared movement controls; synthetic arrangements are distinct from P-143's formal tests.
use super::*;

fn registry() -> Registry {
    Registry::new(crate::cards::all_cards())
}
fn game(reg: &Registry) -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 20;
    let mut inst = Instance::new(1, vec!["ST18-01".into(), "ST17-08".into(), "P-143".into()]);
    inst.suspended = true;
    inst.links.push("EX10-003".into());
    g.players[0].battle.push(inst);
    for p in &mut g.players {
        p.deck = vec!["ST18-03".into(); 8];
    }
    Engine::new(g, reg).committed().clone()
}
fn source() -> Option<EffectSource<'static>> {
    Some(EffectSource::effect("P-143", BoxIdx::Effect(0)))
}
fn move_in(sim: &mut Sim) -> crate::OpReport {
    sim.apply_op(
        crate::OpData::MoveBattleInstanceToBreeding { iid: 1 },
        source(),
        0,
        0,
    )
    .unwrap()
}

#[test]
fn whole_entity_cards_grants_and_usage_survive_both_directions_and_save() {
    let reg = registry();
    let mut g = game(&reg);
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 1,
            delta: 2000,
            duration: crate::DurationData::UntilEndOfTurnCount(8),
        },
        source(),
        0,
        0,
    )
    .unwrap();
    sim.apply_op(
        crate::OpData::GrantEffect {
            targets: vec![1],
            source: "EX6-070".into(),
            effect_idx: 1,
            expires: crate::DurationData::UntilEndOfTurnCount(8),
        },
        source(),
        0,
        0,
    )
    .unwrap();
    sim.emit_turn_player_trigger(crate::LiveEvent::TurnEnded)
        .unwrap();
    let before = sim.game.players[0].battle[0].clone();
    let uses = sim.game.used_counts.clone();
    let memory = sim.game.memory;
    move_in(&mut sim);
    assert!(sim.game.players[0].breeding[0] == before);
    assert_eq!(sim.game.memory, memory, "ACE's Overflow is not processed");
    assert_eq!(sim.game.used_counts, uses);
    assert!(
        sim.game.pending.iter().all(|p| p.iid != Some(1)),
        "no pending activation crosses the move"
    );
    assert_eq!(effective_dp(sim.game, &reg, 1), 5000);
    assert!(sim.game.players[0].breeding[0].suspended);
    drop(sim);
    let save = serde_json::to_vec(&g).unwrap();
    let mut restored: Game = serde_json::from_slice(&save).unwrap();
    let mut sim = Sim::new(&mut restored, &reg, &[]);
    sim.apply_op(
        crate::OpData::MoveBreedingInstanceToBattle { iid: 1 },
        source(),
        0,
        0,
    )
    .unwrap();
    assert!(sim.game.players[0].battle[0] == before);
    assert_eq!(sim.game.used_counts, uses);
    assert_eq!(effective_dp(sim.game, &reg, 1), 7000);
}

#[test]
fn breeding_expires_buffs_and_grants_instead_of_reviving_them_after_move_out() {
    let reg = registry();
    let mut g = game(&reg);
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ModifyDp {
            iid: 1,
            delta: 2000,
            duration: crate::DurationData::ThisTurn,
        },
        source(),
        0,
        0,
    )
    .unwrap();
    sim.apply_op(
        crate::OpData::GrantEffect {
            targets: vec![1],
            source: "EX6-070".into(),
            effect_idx: 1,
            expires: crate::DurationData::ThisTurn,
        },
        source(),
        0,
        0,
    )
    .unwrap();
    move_in(&mut sim);
    sim.clear_expiring_buffs(2);
    assert!(sim.game.players[0].breeding[0].buffs().is_empty());
    assert!(sim.game.players[0].breeding[0].installed().is_empty());
    sim.apply_op(
        crate::OpData::MoveBreedingInstanceToBattle { iid: 1 },
        source(),
        0,
        0,
    )
    .unwrap();
    assert_eq!(effective_dp(sim.game, &reg, 1), 5000);
    sim.emit_turn_player_trigger(crate::LiveEvent::TurnEnded)
        .unwrap();
    assert!(sim.game.pending.iter().all(|p| p.source != "EX6-070"));
}

#[test]
fn return_checks_capacity_dp_presence_and_executor_move_lock_at_live_dp() {
    let reg = registry();
    for case in 0..5 {
        let mut g = game(&reg);
        match case {
            0 => g.players[0]
                .breeding
                .push(Instance::new(2, vec!["ST18-01".into()])),
            1 => g.players[0].battle[0] = Instance::new(1, vec!["BT1-089".into()]),
            2..=4 => {
                g.cant_move_digimon_under_dp_by_effect = Some((if case == 4 { 1 } else { 0 }, 6000))
            }
            _ => unreachable!(),
        }
        let mut sim = Sim::new(&mut g, &reg, &[]);
        if case == 3 {
            sim.apply_op(
                crate::OpData::ModifyDp {
                    iid: 1,
                    delta: 2000,
                    duration: crate::DurationData::ThisTurn,
                },
                source(),
                0,
                0,
            )
            .unwrap();
        }
        let report = move_in(&mut sim);
        assert_eq!(matches!(report, crate::OpReportData::Failed), case < 3);
        assert_eq!(sim.game.players[0].battle.is_empty(), case >= 3);
    }
    let mut g = game(&reg);
    let mut sim = Sim::new(&mut g, &reg, &[]);
    assert!(matches!(
        sim.apply_op(
            crate::OpData::MoveBattleInstanceToBreeding { iid: 999 },
            source(),
            0,
            0
        )
        .unwrap(),
        crate::OpReportData::Failed
    ));
}

#[test]
fn breeding_rule_unsuspends_and_consumes_dormant_skip_markers() {
    let reg = registry();
    let mut g = game(&reg);
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_op(crate::OpData::SkipNextUnsuspend { iid: 1 }, source(), 0, 0)
        .unwrap();
    move_in(&mut sim);
    sim.game.turn_count += 2;
    sim.game.phase = Phase::Unsuspend;
    sim.advance_phase().unwrap();
    assert!(!sim.game.players[0].breeding[0].suspended);
    assert!(sim.game.players[0].breeding[0].buffs().is_empty());
    assert!(sim.events.iter().all(|ev| !matches!(
        ev,
        ClientEvent::SuspendChanged {
            suspended: false,
            ..
        }
    )));
}

#[test]
fn future_processing_keeps_not_due_effects_but_does_not_catch_up_missed_timing() {
    let reg = registry();
    let mut g = game(&reg);
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::ScheduleFutureLeave {
            iid: 1,
            at: FutureLeaveAt::OwnTurnEnd,
            kind: FutureLeaveKind::ReturnTopToHand,
            repeat: false,
            when_turn_count: 4,
        },
        source(),
        0,
        0,
    )
    .unwrap();
    move_in(&mut sim);
    // The upcoming opponent's end is not the scheduled own-turn timing.
    sim.game.turn = 1;
    sim.game.turn_count = 3;
    sim.queue_end_turn_processing().unwrap();
    assert_eq!(sim.game.pending_future_leaves.len(), 1);
    sim.game.turn = 0;
    sim.game.turn_count = 4;
    sim.queue_end_turn_processing().unwrap();
    assert!(sim.game.pending_future_leaves.is_empty());
    sim.settle().unwrap();
    assert_eq!(sim.game.players[0].breeding[0].iid, 1);
    assert!(sim.game.players[0].hand.is_empty());
    sim.apply_op(
        crate::OpData::MoveBreedingInstanceToBattle { iid: 1 },
        source(),
        0,
        0,
    )
    .unwrap();
    sim.queue_end_turn_processing().unwrap();
    assert!(
        sim.game
            .pending
            .iter()
            .all(|p| p.kind != PendingKind::Processing)
    );
}

#[test]
fn same_turn_raise_keeps_the_actual_once_per_turn_use() {
    let reg = registry();
    let mut g = game(&reg);
    let answers = [Answer::Bool(true)];
    let mut sim = Sim::new(&mut g, &reg, &answers);
    sim.emit_turn_player_trigger(crate::LiveEvent::TurnEnded)
        .unwrap();
    sim.settle().unwrap();
    assert_eq!(sim.game.players[0].breeding[0].iid, 1);
    assert!(!sim.game.used_counts.is_empty());
    let used = sim.game.used_counts.clone();
    sim.apply_op(
        crate::OpData::MoveBreedingInstanceToBattle { iid: 1 },
        source(),
        0,
        0,
    )
    .unwrap();
    sim.emit_turn_player_trigger(crate::LiveEvent::TurnEnded)
        .unwrap();
    sim.settle().unwrap();
    assert_eq!(sim.game.players[0].battle[0].iid, 1);
    assert!(sim.game.players[0].breeding.is_empty());
    assert_eq!(sim.game.used_counts, used);
}

#[test]
fn moving_the_source_does_not_cancel_already_scheduled_memory_processing() {
    let reg = registry();
    let mut g = game(&reg);
    g.memory = 5;
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::GainMemoryAtEndOfTurn {
            player: 0,
            delta: 1,
        },
        source().map(|s| s.on_instance(Some(1))),
        0,
        0,
    )
    .unwrap();
    sim.queue_end_turn_processing().unwrap();
    assert!(
        sim.game
            .pending
            .iter()
            .any(|p| p.iid == Some(1) && p.kind == PendingKind::Processing)
    );
    move_in(&mut sim);
    let memory = sim.game.memory;
    sim.settle().unwrap();
    assert_eq!(sim.game.memory, memory + 1);
}

#[test]
fn non_deletion_leave_and_opponent_effect_immunity_block_the_return() {
    let reg = registry();
    for (immunity, executor) in [
        (Immunity::NonDeletionLeave, 0),
        (Immunity::OpponentAllEffects, 1),
    ] {
        let mut g = game(&reg);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::GrantImmunity {
                targets: vec![1],
                immunity,
                duration: crate::DurationData::ThisTurn,
            },
            source(),
            0,
            0,
        )
        .unwrap();
        let report = sim
            .apply_op(
                crate::OpData::MoveBattleInstanceToBreeding { iid: 1 },
                source(),
                executor,
                0,
            )
            .unwrap();
        assert!(matches!(report, crate::OpReportData::Failed));
        assert_eq!(sim.game.players[0].battle[0].iid, 1);
        assert!(sim.game.players[0].breeding.is_empty());
    }
}

#[test]
fn preview_keeps_a_completed_leave_reaction_before_unknown_information() {
    static REACTOR: CardDef = CardDef {
        number: "MOVEMENT-REACTOR",
        name: "MOVEMENT-REACTOR",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        dp: CardNumber::new(5000),
        level: CardNumber::new(4),
        effects: &[Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                        crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let mut cards = crate::cards::all_cards();
    cards.push(&REACTOR);
    let reg = Registry::new(cards);
    let mut g = game(&reg);
    g.memory = 5;
    g.players[0].battle[0] = Instance::new(1, vec![REACTOR.number.into()]);
    let answers = [Answer::Number(0), Answer::Number(0)];
    let mut sim = Sim::new(&mut g, &reg, &answers);
    sim.used = 1;
    sim.probe = Some(ProbeRun::new(0, 0));
    let result = sim.apply_op(
        crate::OpData::MoveBattleInstanceToBreeding { iid: 1 },
        source(),
        0,
        0,
    );
    assert!(result.is_err());
    assert!(sim.probe.as_ref().unwrap().hidden_exit);
    assert_eq!(sim.game.memory, 6, "keep the completed reaction prefix");
    assert_eq!(sim.game.players[0].battle[0].iid, 1);
    assert!(sim.game.players[0].breeding.is_empty());
}

#[test]
fn return_rechecks_breeding_after_an_immediate_reaction_occupies_it() {
    static REACTOR: CardDef = CardDef {
        number: "MOVEMENT-HATCH-REACTOR",
        name: "MOVEMENT-HATCH-REACTOR",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        dp: CardNumber::new(5000),
        level: CardNumber::new(4),
        effects: &[Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::HatchDigiEgg {
                            player: ctx.controller,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let mut cards = crate::cards::all_cards();
    cards.push(&REACTOR);
    let reg = Registry::new(cards);
    let mut g = game(&reg);
    g.players[0].battle[0] = Instance::new(1, vec![REACTOR.number.into()]);
    g.players[0].egg_deck.push("ST18-01".into());
    let answers = [Answer::Number(0)];
    let mut sim = Sim::new(&mut g, &reg, &answers);
    assert!(matches!(move_in(&mut sim), crate::OpReportData::Failed));
    assert_eq!(sim.game.players[0].battle[0].iid, 1);
    assert_eq!(sim.game.players[0].breeding.len(), 1);
    assert_eq!(
        sim.game.players[0].breeding[0].top().map(String::as_str),
        Some("ST18-01")
    );
    assert!(sim.game.players[0].egg_deck.is_empty());
}
