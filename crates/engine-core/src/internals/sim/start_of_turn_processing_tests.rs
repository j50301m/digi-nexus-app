use crate::*;

fn inst(iid: Iid, stack: &[&str], suspended: bool) -> Instance {
    Instance {
        iid,
        stack: stack.iter().map(|c| StackCard::up((*c).into())).collect(),
        links: vec![],
        suspended,
        installed: vec![],
        buffs: vec![],
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

fn opening(turn: Pid, memory: i32, rescued: bool, empty: bool) -> Game {
    let mut g = Game::new();
    g.phase = Phase::Unsuspend;
    g.turn = turn;
    g.turn_count = 2;
    g.memory = if turn == 0 { memory } else { -memory };
    g.next_iid = 20;
    for p in &mut g.players {
        p.deck = vec!["ST1-02".into(); 8];
    }
    if empty {
        g.players[turn].deck.clear();
    }
    g.players[turn].battle.push(if rescued {
        inst(1, &["BT9-109", "BT9-109", "BT9-111"], true)
    } else {
        inst(1, &["ST1-11"], true)
    });
    g.players[1 - turn].battle = vec![
        inst(2, &["EX1-073", "EX5-025"], true),
        inst(3, &["EX5-065"], true),
    ];
    g.players[1 - turn].trash = vec!["EX1-007".into(), "EX1-008".into()];
    g
}

fn restore(e: &Engine<'_>, reg: &Registry) -> Continuation {
    let saved = serde_json::to_string(&e.snapshot()).unwrap();
    let c: Continuation = serde_json::from_str(&saved).unwrap();
    let restored = Engine::restore(c.clone(), reg);
    assert_eq!(restored.decision(), e.decision());
    c
}

fn start_play(e: &mut Engine<'_>) {
    assert_eq!(e.act(Action::OpenTurn), StepResult::AwaitDecision);
    assert_eq!(
        e.decision().unwrap().prompt.source.as_deref(),
        Some("EX5-065")
    );
    assert_eq!(
        crate::cards::common::resume_with_placement_order(e, Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.decision().unwrap().prompt.source.as_deref(),
        Some("EX1-073")
    );
}

#[test]
fn real_start_chain_ends_before_unsuspend_for_both_seats() {
    let reg = card_registry();
    for turn in [0, 1] {
        let mut e = Engine::new(opening(turn, 1, false, true), &reg);
        start_play(&mut e);
        let c = restore(&e, &reg);
        let mut restored = Engine::restore(c, &reg);
        let answer = Answer::Indices(vec![0, 1]);
        assert_eq!(
            crate::cards::common::resume_with_placement_order(&mut e, answer.clone()),
            StepResult::Idle
        );
        assert_eq!(
            crate::cards::common::resume_with_placement_order(&mut restored, answer),
            StepResult::Idle
        );
        assert_eq!(
            serde_json::to_value(e.game()).unwrap(),
            serde_json::to_value(restored.game()).unwrap()
        );
        assert_eq!(e.game().turn, 1 - turn);
        assert_eq!(e.game().phase, Phase::Main);
        assert_eq!(e.game().turn_count, 3);
        assert_eq!(
            e.game().winner(),
            None,
            "the skipped draw must not deck out"
        );
        assert!(e.game().players[turn].battle[0].suspended);
        assert!(e.game().players[turn].hand.is_empty());
        assert!(
            e.game().players[1 - turn]
                .hand
                .iter()
                .any(|c| c == "EX1-073"),
            "scheduled end-of-turn return still resolves"
        );
        let steps = e.completed_steps();
        assert_eq!(steps.len(), 2, "each opening owns exactly one turn");
        assert_eq!((steps[0].actor, steps[0].turn_count), (turn, 2));
        assert_eq!((steps[1].actor, steps[1].turn_count), (1 - turn, 3));
        assert_eq!(steps[0].events.iter().filter(|ev| matches!(ev, ClientEvent::TurnEndBeforeUnsuspend { player } if *player == turn)).count(), 1);
        assert!(
            !steps[0]
                .events
                .iter()
                .any(|ev| matches!(ev, ClientEvent::Drew { player, .. } if *player == turn))
        );
        assert!(!steps[0].events.iter().any(|ev| matches!(ev, ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))));
    }
}

#[test]
fn real_end_effect_resumes_unsuspend_without_repeating_turn_start() {
    let reg = card_registry();
    for turn in [0, 1] {
        let mut e = Engine::new(opening(turn, 1, true, false), &reg);
        start_play(&mut e);
        assert_eq!(
            crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.source.as_deref(),
            Some("BT9-111")
        );
        assert!(e.game().players[turn].battle[0].suspended);
        assert_eq!(e.game().players[turn].hand.len(), 0);
        let c = restore(&e, &reg);
        let mut saved = Engine::restore(c, &reg);
        assert_eq!(
            crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        assert_eq!(
            crate::cards::common::resume_with_placement_order(
                &mut saved,
                Answer::Indices(vec![0, 1])
            ),
            StepResult::Idle
        );
        assert_eq!(
            serde_json::to_value(e.game()).unwrap(),
            serde_json::to_value(saved.game()).unwrap()
        );
        assert_eq!(e.game().turn, turn);
        assert_eq!(e.game().turn_count, 2);
        assert_eq!(e.game().phase, Phase::Main);
        assert!(!e.game().players[turn].battle[0].suspended);
        assert_eq!(e.game().players[turn].hand.len(), 1);
        assert_eq!(e.game().players[turn].battle[0].stack.len(), 1);
        let events = &e.completed_steps()[0].events;
        assert_eq!(events.iter().filter(|ev| matches!(ev, ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some("EX5-065"))).count(), 1);
        let early = events
            .iter()
            .position(|ev| matches!(ev, ClientEvent::TurnEndBeforeUnsuspend { .. }))
            .unwrap();
        let resumed = events
            .iter()
            .position(|ev| matches!(ev, ClientEvent::TurnEndPostponed { .. }))
            .unwrap();
        let unsuspend = events.iter().position(|ev| matches!(ev, ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).unwrap();
        let draw = events
            .iter()
            .position(|ev| matches!(ev, ClientEvent::Drew { player, .. } if *player == turn))
            .unwrap();
        assert!(early < resumed && resumed < unsuspend && unsuspend < draw);
    }
}

#[test]
fn zero_memory_keeps_the_normal_opening_and_no_early_log() {
    let reg = card_registry();
    let mut e = Engine::new(opening(0, 2, false, false), &reg);
    start_play(&mut e);
    assert_eq!(
        crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0, 1])),
        StepResult::Idle
    );
    assert_eq!(e.game().turn, 0);
    assert_eq!(e.game().memory, 0);
    assert_eq!(e.game().players[0].hand.len(), 1);
    assert!(!e.game().players[0].battle[0].suspended);
    assert!(!e.events().iter().any(|ev| matches!(
        ev,
        ClientEvent::TurnEndBeforeUnsuspend { .. } | ClientEvent::TurnEndPostponed { .. }
    )));
}

#[test]
fn declining_the_start_effect_preserves_normal_deck_out() {
    let reg = card_registry();
    let mut e = Engine::new(opening(0, 1, false, true), &reg);
    assert_eq!(e.act(Action::OpenTurn), StepResult::AwaitDecision);
    assert_eq!(
        crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
        StepResult::Idle
    );
    assert_eq!(e.game().winner(), Some(1));
    assert!(!e.game().players[0].battle[0].suspended);
}

#[test]
fn ordinary_main_turn_end_still_postpones_in_main() {
    let reg = card_registry();
    let mut g = opening(0, 1, true, false);
    g.phase = Phase::Main;
    g.memory = -1;
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
    assert_eq!(
        crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0, 1])),
        StepResult::Idle
    );
    assert_eq!(e.game().phase, Phase::Main);
    assert_eq!(e.game().turn, 0);
    assert!(e.game().players[0].battle[0].suspended);
    assert!(e.game().players[0].hand.is_empty());
    assert!(!e.events().iter().any(|ev| matches!(
        ev,
        ClientEvent::TurnEndBeforeUnsuspend { .. } | ClientEvent::TurnEndPostponed { .. }
    )));
}

#[test]
fn turn_end_threshold_uses_the_live_rule_lock() {
    let reg = card_registry();
    let mut g = opening(0, 1, false, false);
    g.players[0].battle[0] = inst(1, &["BT14-081"], true);
    let mut e = Engine::new(g, &reg);
    start_play(&mut e);
    assert_eq!(
        crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0, 1])),
        StepResult::Idle
    );
    assert_eq!(e.game().turn, 0);
    assert_eq!(e.game().memory, -1);
    assert!(!e.game().players[0].battle[0].suspended);
    assert!(
        !e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::TurnEndBeforeUnsuspend { .. }))
    );
}

static START_SWING: CardDef = CardDef {
    number: "START501",
    name: "Start swing",
    card_type: CardType::Tamer,
    effects: &[
        Effect::new(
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
                            delta: 2,
                        },
                    ]))
                },
            },
        ),
        Effect::new(
            When::StartOf(Phase::Unsuspend),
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
        ),
    ],
    ..CardDef::EMPTY
};
static START_WIN: CardDef = CardDef {
    number: "WIN501",
    name: "Start win",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::StartOf(Phase::Unsuspend),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::WinGame {
                    player: ctx.controller,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn all_start_effects_finish_before_testing_memory() {
    let reg = Registry::new(vec![&START_SWING, &crate::cards::card_st1_02::CARD]);
    let mut g = opening(0, 1, false, false);
    g.players[0].battle = vec![inst(1, &["START501"], true)];
    g.players[1].battle.clear();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::OpenTurn), StepResult::AwaitDecision);
    assert!(matches!(
        e.decision().unwrap().kind,
        DecisionKind::ChoosePendingEffect { .. }
    ));
    assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
    assert_eq!(e.game().turn, 0);
    assert_eq!(e.game().memory, 1);
    assert!(!e.game().players[0].battle[0].suspended);
    assert!(
        e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::MemoryChanged { to: -1 }))
    );
    assert!(
        !e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::TurnEndBeforeUnsuspend { .. }))
    );
}

#[test]
fn start_win_stops_before_unsuspend_or_draw() {
    let reg = Registry::new(vec![&START_WIN]);
    let mut g = opening(0, -1, false, true);
    g.players[0].battle = vec![inst(1, &["WIN501"], true)];
    g.players[1].battle.clear();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::OpenTurn), StepResult::Idle);
    assert_eq!(e.game().winner(), Some(0));
    assert!(e.game().players[0].battle[0].suspended);
    assert!(e.game().players[0].hand.is_empty());
    assert!(
        !e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::TurnEndBeforeUnsuspend { .. }))
    );
}

#[test]
fn real_overclock_can_win_before_unsuspending() {
    let reg = card_registry();
    let mut g = opening(0, 1, false, true);
    g.players[0].battle.push(inst(4, &["ST19-12"], false));
    g.players[0].battle.push(inst(5, &["ST19-03"], false));
    let mut e = Engine::new(g, &reg);
    start_play(&mut e);
    assert_eq!(
        crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0, 1])),
        StepResult::AwaitDecision,
        "early end-of-turn still offers Overclock"
    );
    assert_eq!(
        e.decision().unwrap().prompt.source.as_deref(),
        Some("ST19-12")
    );
    assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
    assert_eq!(e.game().winner(), Some(0));
    assert_eq!(
        (e.game().turn, e.game().turn_count, e.game().phase),
        (0, 2, Phase::Unsuspend)
    );
    assert!(e.game().players[0].battle[0].suspended);
    assert!(
        e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
    );
    assert!(
        !e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::Drew { player: 0, .. }))
    );
}

#[test]
fn old_sickness_clears_before_start_effect_decisions() {
    let reg = card_registry();
    let mut g = opening(0, 1, false, false);
    g.players[0].battle[0].suspended = false;
    g.players[0].battle[0].played_this_turn = true;
    g.players[0].battle[0].links.push("ST22-08".into());
    let mut e = Engine::new(g, &reg);
    start_play(&mut e);
    assert!(!e.game().players[0].battle[0].played_this_turn);
    assert_eq!(
        crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0, 1])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        e.decision().unwrap().prompt.source.as_deref(),
        Some("ST1-11"),
        "the linked effect asks through its host"
    );
}

static START_PLAY: CardDef = CardDef {
    number: "PLAY501",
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
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayCardFromZone {
                        player: ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: false,
                        then_grant: None,
                        enters_suspended: true,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn start_played_digimon_keeps_sickness_after_unsuspending() {
    let reg = Registry::new(vec![
        &START_PLAY,
        &crate::cards::card_st1_02::CARD,
        &crate::cards::card_st1_11::CARD,
    ]);
    let mut g = opening(0, 1, false, false);
    g.players[0].battle = vec![inst(1, &["PLAY501"], false)];
    g.players[0].hand.push("ST1-11".into());
    g.players[1].battle.clear();
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::OpenTurn), StepResult::Idle);
    let played = e.game().players[0]
        .battle
        .iter()
        .find(|i| i.iid == 20)
        .unwrap();
    assert!(!played.suspended);
    assert!(played.played_this_turn);
    assert!(
        !legal_actions(e.game(), &reg)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::Attack { attacker: 20, .. }))
    );
}

#[test]
fn puppetmon_phase_lock_consumed_on_early_handover_but_applies_if_resumed() {
    let reg = card_registry();
    for turn in [0, 1] {
        for rescued in [false, true] {
            let mut g = opening(turn, 1, rescued, false);
            g.phase = Phase::Main;
            g.turn = 1 - turn;
            g.memory = if g.turn == 0 { 20 } else { -20 };
            let fixture_turn = g.turn;
            g.players[fixture_turn].hand.push("BT2-049".into());
            let mut e = Engine::new(g, &reg);
            crate::cards::common::act_scripted(
                &mut e,
                Action::PlayFromHand {
                    player: 1 - turn,
                    idx: 0,
                },
                &[Answer::Iids(vec![1])],
            );
            let mut g = e.committed().clone();
            assert_eq!(g.next_unsuspend_phase_locks.len(), 1);
            g.phase = Phase::Unsuspend;
            g.turn = turn;
            g.turn_count += 1;
            g.memory = if turn == 0 { 1 } else { -1 };
            let mut e = Engine::new(g, &reg);
            start_play(&mut e);
            let result = crate::cards::common::resume_with_placement_order(
                &mut e,
                Answer::Indices(vec![0, 1]),
            );
            if rescued {
                assert_eq!(result, StepResult::AwaitDecision);
                let saved = restore(&e, &reg);
                e = Engine::restore(saved, &reg);
                assert_eq!(
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1])
                    ),
                    StepResult::Idle
                );
                assert_eq!(e.game().turn, turn);
                assert!(
                    e.game().players[turn].battle[0].suspended,
                    "the resumed phase still applies Puppetmon's lock"
                );
            } else {
                assert_eq!(result, StepResult::Idle);
                assert_eq!(e.game().turn, 1 - turn);
            }
            assert!(e.game().next_unsuspend_phase_locks.is_empty());
            assert!(
                !player_view(e.game(), turn, &reg)
                    .expect("board query settles")
                    .field_effects
                    .iter()
                    .any(|row| row.kind == "nextUnsuspend")
            );
        }
    }
}
