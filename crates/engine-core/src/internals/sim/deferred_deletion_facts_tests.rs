use crate::*;

static FILLER: CardDef = CardDef {
    number: "DEFERRED-FILLER",
    name: "Deferred filler",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(3),
    dp: CardNumber::new(20000),
    play_cost: CardNumber::new(0),
    ..CardDef::EMPTY
};

static REMOVE_ACTOR: CardDef = CardDef {
    number: "DEFERRED-REMOVE",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(0),
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                iid: ctx.game.test_reference(1),
            }]))
        },
    })],
    ..CardDef::EMPTY
};

static FUTURE_SCHEDULER: CardDef = CardDef {
    number: "DEFERRED-FUTURE",
    name: "Future scheduler",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(0),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ScheduleFutureLeave {
                        repeat: false,
                        iid: ctx.game.test_reference(2),
                        when_turn_count: ctx.game.turn_count() + 1,
                        kind: FutureLeaveKind::Delete,
                        at: FutureLeaveAt::OpponentTurnEnd,
                    },
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn registry() -> Registry {
    let real = card_registry();
    Registry::new(vec![
        real.get("BT16-061").unwrap(),
        real.get("BT15-079").unwrap(),
        real.get("EX10-061").unwrap(),
        real.get("BT16-051").unwrap(),
        real.get("BT23-025").unwrap(),
        &FILLER,
        &REMOVE_ACTOR,
        &FUTURE_SCHEDULER,
    ])
}

fn game() -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.turn_count = 3;
    game.memory = 10;
    game.next_iid = 100;
    for player in &mut game.players {
        player.deck = vec![FILLER.number.into(); 12];
    }
    game
}

fn restore(engine: &mut Engine<'_>) {
    let registry = engine.registry();
    let wire = serde_json::to_string(&engine.snapshot()).unwrap();
    *engine = Engine::restore(serde_json::from_str(&wire).unwrap(), registry);
}

fn drive(engine: &mut Engine<'_>, mut result: StepResult) {
    for _ in 0..60 {
        if result != StepResult::AwaitDecision {
            break;
        }
        let answer = match engine.decision().unwrap().kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect(),
            ),
            DecisionKind::ChooseCards { min, .. } => {
                Answer::Indices((0..usize::from((*min).max(1))).collect())
            }
            DecisionKind::ChooseGrouped { .. } => Answer::Indices(vec![0]),
            DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
            kind => panic!("unexpected decision {kind:?}"),
        };
        restore(engine);
        result = engine.answer_choice(answer);
    }
    assert_eq!(result, StepResult::Idle);
}

fn act(engine: &mut Engine<'_>, action: Action) {
    let result = engine.act(action);
    drive(engine, result);
}

fn evolved_apocalymon(registry: &Registry) -> Engine<'_> {
    let mut game = game();
    game.players[0]
        .battle
        .push(Instance::new(1, vec!["BT16-061".into()]));
    game.players[0].hand = vec![
        "BT15-079".into(),
        "EX10-061".into(),
        REMOVE_ACTOR.number.into(),
    ];
    game.players[0].trash = vec!["BT16-051".into()];
    let mut engine = Engine::new(game, registry);
    act(
        &mut engine,
        Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        },
    );
    act(
        &mut engine,
        Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        },
    );
    let scheduled = &engine.committed().pending_eot_deletes[0];
    let effect = scheduled.by.as_ref().expect("the scheduling effect");
    assert_eq!(effect.actor, Some(1));
    assert!(effect.printed_source_is("EX10-061"));
    assert_eq!(effect.controller, 0);
    assert!(
        engine.committed().players[0]
            .battle
            .iter()
            .any(|card| card.stack_top().is_some_and(|top| top == "BT15-079"))
    );
    restore(&mut engine);
    engine
}

#[test]
fn real_apocalymon_deferred_delete_credits_its_inherited_host_after_restore() {
    let reg = registry();
    let mut engine = evolved_apocalymon(&reg);
    act(&mut engine, Action::Pass);
    assert!(
        engine.committed().players[0]
            .battle
            .iter()
            .any(|card| card.stack_top().is_some_and(|top| top == "BT16-051")),
        "the original host's BT16-061 inherited effect plays Dorumon"
    );
    assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::Deleted { card, by: Some(source), .. } if card.card.as_deref() == Some("BT15-079") && source == "EX10-061")));
}

#[test]
fn departed_apocalymon_keeps_deletion_source_without_ghost_host_trigger() {
    let reg = registry();
    let mut engine = evolved_apocalymon(&reg);
    let hand_idx = engine.committed().players[0]
        .hand
        .iter()
        .position(|card| card == REMOVE_ACTOR.number)
        .unwrap();
    act(
        &mut engine,
        Action::UseOption {
            player: 0,
            hand_idx,
        },
    );
    assert!(
        !engine.committed().players[0]
            .battle
            .iter()
            .any(|card| card.iid == 1)
    );
    restore(&mut engine);
    act(&mut engine, Action::Pass);
    assert!(
        !engine.committed().players[0]
            .battle
            .iter()
            .any(|card| card.stack_top().is_some_and(|top| top == "BT16-051"))
    );
    assert!(
        engine.committed().players[0]
            .trash
            .iter()
            .any(|card| card == "BT16-051")
    );
    assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::Deleted { card, by: Some(source), .. } if card.card.as_deref() == Some("BT15-079") && source == "EX10-061")));
}

#[test]
fn future_leave_credits_its_original_host_across_two_restored_turns() {
    let reg = registry();
    let mut game = game();
    game.players[0]
        .battle
        .push(Instance::new(1, vec!["BT16-061".into()]));
    game.players[0]
        .battle
        .push(Instance::new(2, vec![FILLER.number.into()]));
    game.players[0].hand = vec![FUTURE_SCHEDULER.number.into()];
    game.players[0].trash = vec!["BT16-051".into()];
    let mut engine = Engine::new(game, &reg);
    act(
        &mut engine,
        Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        },
    );
    restore(&mut engine);
    act(&mut engine, Action::Pass);
    assert_eq!(engine.committed().turn, 1);
    assert!(
        engine.committed().players[0]
            .battle
            .iter()
            .any(|card| card.iid == 2)
    );
    restore(&mut engine);
    act(&mut engine, Action::Pass);
    assert!(
        !engine.committed().players[0]
            .battle
            .iter()
            .any(|card| card.iid == 2)
    );
    assert!(
        engine.committed().players[0]
            .battle
            .iter()
            .any(|card| card.stack_top().is_some_and(|top| top == "BT16-051"))
    );
}

#[test]
fn security_deferred_delete_keeps_its_security_source_after_restore() {
    let reg = registry();
    let mut game = game();
    game.players[0]
        .battle
        .push(Instance::new(1, vec![FILLER.number.into()]));
    game.players[1].security = vec!["BT23-025".into()];
    let mut engine = Engine::new(game, &reg);
    act(
        &mut engine,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
    );
    restore(&mut engine);
    act(&mut engine, Action::Pass);
    assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::Deleted { card, by: Some(source), .. } if card.card.as_deref() == Some("BT23-025") && source == "BT23-025")));
}
