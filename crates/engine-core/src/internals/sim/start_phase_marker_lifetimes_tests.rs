use crate::*;

static START_PICK: CardDef = CardDef {
    number: "T-PHASE-PICK",
    name: "Phase pick",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::StartOf(Phase::Unsuspend),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(iid) = ctx.pick_digimon_prompt(
                    InstanceFilter::your_digimon(),
                    false,
                    &crate::decision::prompt::catalog::bt4_108::UNSUSPEND_PICK,
                )?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Unsuspend { iid },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
static AFTER_AUTO: CardDef = CardDef {
    number: "T-PHASE-AFTER",
    name: "After automatic unsuspend",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::WhenUnsuspended,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(
                    ctx.all_digimons(InstanceFilter::your_digimon())
                        .into_iter()
                        .map(|iid| crate::OpData::Unsuspend { iid })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
static START_PLAY: CardDef = CardDef {
    number: "T-PHASE-PLAY",
    name: "Start play",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::StartOf(Phase::Unsuspend),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: true,
                    }],
                    |ctx, _| {
                        Ok(crate::OutcomeData::Sequence(
                            ctx.all_digimons(InstanceFilter::your_digimon())
                                .into_iter()
                                .map(|iid| crate::OpData::Unsuspend { iid })
                                .collect(),
                        ))
                    },
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
static START_END: CardDef = CardDef {
    number: "T-PHASE-END",
    name: "Early handover",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::StartOf(Phase::Unsuspend),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 1 - ctx.controller,
                        delta: 10,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
fn registry() -> Registry {
    Registry::new(vec![
        &START_FUTURE,
        &START_PICK,
        &AFTER_AUTO,
        &START_PLAY,
        &START_END,
        &crate::cards::card_bt3_054::CARD,
        &crate::cards::card_st1_03::CARD,
        &crate::cards::card_st1_12::CARD,
    ])
}
fn game(seat: Pid, tamer: &str) -> Game {
    let mut g = Game::new();
    g.turn = seat;
    g.turn_count = 6;
    g.phase = Phase::Unsuspend;
    g.memory = if seat == 0 { 3 } else { -3 };
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec!["ST1-03".into(); 12];
    }
    g.players[seat]
        .battle
        .push(Instance::new(1, vec![tamer.into()]));
    g.players[seat]
        .battle
        .push(Instance::new(10, vec!["BT3-054".into()]).with_suspended(true));
    g
}
fn player_lock(game: &mut Game, seat: Pid, digimon_only: bool) {
    game.next_unsuspend_phase_locks.push(
        serde_json::from_value(serde_json::json!({
            "player":seat,"digimon_only":digimon_only,"provenance":null
        }))
        .expect("legacy phase lock remains loadable"),
    );
}
fn picked_opening(engine: &mut Engine<'_>, registry: &Registry) {
    assert_eq!(engine.act(Action::OpenTurn), StepResult::AwaitDecision);
    let snapshot = serde_json::to_string(&engine.snapshot()).unwrap();
    let mut restored = Engine::restore(serde_json::from_str(&snapshot).unwrap(), registry);
    let mut cloned = engine.clone();
    assert_eq!(restored.decision(), engine.decision());
    assert_eq!(
        engine.answer_choice(Answer::Iids(vec![10])),
        StepResult::Idle
    );
    assert_eq!(
        restored.answer_choice(Answer::Iids(vec![10])),
        StepResult::Idle
    );
    assert_eq!(
        cloned.answer_choice(Answer::Iids(vec![10])),
        StepResult::Idle
    );
    assert_eq!(
        serde_json::to_value(engine.snapshot()).unwrap(),
        serde_json::to_value(restored.snapshot()).unwrap()
    );
    assert_eq!(
        serde_json::to_value(engine.snapshot()).unwrap(),
        serde_json::to_value(cloned.snapshot()).unwrap()
    );
}
fn unsuspended(engine: &Engine<'_>, iid: Iid) -> bool {
    engine.events().iter().any(
        |ev| matches!(ev,ClientEvent::SuspendChanged {card,suspended:false} if card.iid==Some(iid)),
    )
}
#[test]
fn single_markers_cover_start_effects_with_restore() {
    let registry = registry();
    for seat in [0, 1] {
        for (kind, blocked) in [
            (BuffKind::SkipUnsuspend, true),
            (BuffKind::SkipUnsuspendIfDpAtMost(8000), true),
            (BuffKind::SkipUnsuspendIfDpAtMost(5000), false),
        ] {
            let mut g = game(seat, "T-PHASE-PICK");
            g.players[seat].battle[1]
                .buffs
                .push(Buff::rule(kind, Duration::Permanent));
            let mut engine = Engine::new(g, &registry);
            picked_opening(&mut engine, &registry);
            assert_eq!(
                unsuspended(&engine, 10),
                !blocked,
                "start effects are inside the named phase"
            );
            assert!(
                !engine.game().players[seat].battle[1]
                    .buffs
                    .iter()
                    .any(|b| matches!(
                        b.kind,
                        BuffKind::SkipUnsuspend | BuffKind::SkipUnsuspendIfDpAtMost(_)
                    )),
                "the phase spends all due markers"
            );
        }
    }
}
#[test]
fn player_lock_covers_start_effects_with_restore() {
    let registry = registry();
    for seat in [0, 1] {
        let mut g = game(seat, "T-PHASE-PICK");
        player_lock(&mut g, seat, true);
        let mut engine = Engine::new(g, &registry);
        picked_opening(&mut engine, &registry);
        assert!(
            !unsuspended(&engine, 10),
            "player lock applies before the automatic sweep"
        );
        assert!(engine.game().next_unsuspend_phase_locks.is_empty());
    }
}
#[test]
fn single_marker_covers_after_automatic_reactors() {
    let registry = registry();
    for seat in [0, 1] {
        let mut g = game(seat, "T-PHASE-AFTER");
        g.players[seat].battle[0].suspended = true;
        g.players[seat].battle[1]
            .buffs
            .push(Buff::rule(BuffKind::SkipUnsuspend, Duration::Permanent));
        let mut engine = Engine::new(g, &registry);
        assert_eq!(engine.act(Action::OpenTurn), StepResult::Idle);
        assert!(unsuspended(&engine, 1));
        assert!(
            !unsuspended(&engine, 10),
            "the phase continues through automatic-unsuspend reactors"
        );
    }
}
#[test]
fn player_lock_covers_start_arrivals_and_digimon_only_scope() {
    let registry = registry();
    for seat in [0, 1] {
        for digimon_only in [false, true] {
            for card in ["ST1-03", "ST1-12"] {
                let mut g = game(seat, "T-PHASE-PLAY");
                g.players[seat].battle.pop();
                g.players[seat].hand.push(card.into());
                player_lock(&mut g, seat, digimon_only);
                let mut engine = Engine::new(g, &registry);
                assert_eq!(engine.act(Action::OpenTurn), StepResult::Idle);
                let blocked = !digimon_only || card == "ST1-03";
                assert_eq!(
                    engine.game().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 100)
                        .unwrap()
                        .suspended,
                    blocked
                );
                assert_eq!(unsuspended(&engine, 100), !blocked);
            }
        }
    }
}
#[test]
fn early_handover_spends_due_markers_without_automatic_sweep() {
    let registry = registry();
    for seat in [0, 1] {
        let mut g = game(seat, "T-PHASE-END");
        g.players[seat].battle[1]
            .buffs
            .push(Buff::rule(BuffKind::SkipUnsuspend, Duration::Permanent));
        player_lock(&mut g, seat, true);
        let mut engine = Engine::new(g, &registry);
        assert_eq!(engine.act(Action::OpenTurn), StepResult::Idle);
        assert_eq!(engine.game().turn, 1 - seat);
        assert!(engine.game().next_unsuspend_phase_locks.is_empty());
        assert!(
            engine.game().players[seat].battle[1].buffs.is_empty(),
            "the named phase ended even without its automatic sweep"
        );
    }
}

static START_FUTURE: CardDef = CardDef {
    number: "T-PHASE-FUTURE",
    name: "Next phase while current phase runs",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::StartOf(Phase::Unsuspend),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let mut ops = vec![crate::OpData::SetNextUnsuspendPhaseLock {
                    player: ctx.controller,
                    digimon_only: true,
                    max_dp: None,
                }];
                for iid in ctx.all_digimons(InstanceFilter::your_digimon()) {
                    ops.push(crate::OpData::SkipNextUnsuspend { iid: iid.clone() });
                    ops.push(crate::OpData::Unsuspend { iid });
                }
                Ok(crate::OutcomeData::Sequence(ops))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn new_markers_inside_a_started_phase_wait_for_the_next_phase() {
    let registry = registry();
    for seat in [0, 1] {
        let mut g = game(seat, "T-PHASE-FUTURE");
        g.players[1 - seat]
            .security
            .push(SecCard::down("ST1-12".into()));
        let mut engine = Engine::new(g, &registry);
        assert_eq!(engine.act(Action::OpenTurn), StepResult::Idle);
        assert!(
            !engine.game().players[seat].battle[1].suspended,
            "new restrictions name the next phase, not the current one"
        );
        assert_eq!(engine.game().next_unsuspend_phase_locks.len(), 1);
        assert_eq!(
            engine.game().next_unsuspend_phase_locks[0].phase_turn,
            Some(8)
        );
        let snapshot = serde_json::to_string(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_str(&snapshot).unwrap(), &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 10,
                target: AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(engine.act(Action::Pass), StepResult::Idle);
        assert_eq!(engine.act(Action::Pass), StepResult::Idle);
        assert_eq!(
            (
                engine.game().turn,
                engine.game().turn_count,
                engine.game().phase
            ),
            (seat, 8, Phase::Main)
        );
        assert!(
            engine.game().players[seat].battle[1].suspended,
            "the old marker blocks all processing in its named phase"
        );
        assert_eq!(engine.game().next_unsuspend_phase_locks.len(), 1);
        assert_eq!(
            engine.game().next_unsuspend_phase_locks[0].phase_turn,
            Some(10)
        );
        assert_eq!(engine.game().players[seat].battle[1].buffs.len(), 1);
        assert_eq!(
            engine.game().players[seat].battle[1].buffs[0].duration,
            Duration::UntilEndOfTurnCount(10)
        );
    }
}
