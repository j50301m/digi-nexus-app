use crate::{Answer, DecisionKind, Engine, Instance, Registry, StepResult};

pub(crate) fn instance(iid: crate::Iid, stack: &[&str], suspended: bool) -> Instance {
    Instance::new(iid, stack.iter().map(|card| (*card).to_string()).collect())
        .with_suspended(suspended)
}

fn equal_live(left: &Engine<'_>, right: &Engine<'_>, registry: &Registry) {
    assert_eq!(
        serde_json::to_value(left.snapshot()).expect("serialize continuation"),
        serde_json::to_value(right.snapshot()).expect("serialize continuation")
    );
    assert_eq!(
        serde_json::to_value(left.game()).expect("serialize preview"),
        serde_json::to_value(right.game()).expect("serialize preview")
    );
    assert_eq!(left.decision(), right.decision());
    assert_eq!(left.notes(), right.notes());
    assert_eq!(left.refusals(), right.refusals());
    for seat in [0, 1] {
        assert_eq!(
            serde_json::to_value(
                crate::player_view(left.game(), seat, registry).expect("seat view")
            )
            .expect("serialize seat view"),
            serde_json::to_value(
                crate::player_view(right.game(), seat, registry).expect("seat view")
            )
            .expect("serialize seat view")
        );
        assert_eq!(
            left.event_log().project(crate::EventViewer::Seat(seat)),
            right.event_log().project(crate::EventViewer::Seat(seat))
        );
    }
}

pub(crate) fn equal(left: &Engine<'_>, right: &Engine<'_>, registry: &Registry) {
    equal_live(left, right, registry);
    assert_eq!(left.completed_steps().len(), right.completed_steps().len());
    for (left, right) in left.completed_steps().iter().zip(right.completed_steps()) {
        assert_eq!(left.action, right.action);
        assert_eq!(left.actor, right.actor);
        assert_eq!(left.turn_count, right.turn_count);
        assert_eq!(left.notes, right.notes);
        assert_eq!(left.refusals, right.refusals);
        for seat in [0, 1] {
            assert_eq!(
                left.events.project(crate::EventViewer::Seat(seat)),
                right.events.project(crate::EventViewer::Seat(seat))
            );
        }
    }
}

pub(crate) fn input<'r>(
    engine: &mut Engine<'r>,
    registry: &'r Registry,
    input: Result<crate::Action, crate::Answer>,
) -> StepResult {
    let mut cloned = engine.clone();
    let saved = serde_json::to_vec(&engine.snapshot()).expect("serialize continuation");
    let mut restored = Engine::restore(
        serde_json::from_slice(&saved).expect("deserialize continuation"),
        registry,
    );
    if input.is_err() {
        assert!(engine.decision().is_some(), "answer an actual pause");
        // Prior input receipts are not part of the restored continuation.
        equal_live(engine, &cloned, registry);
        equal_live(engine, &restored, registry);
    } else if let Ok(action) = &input {
        assert!(engine.decision().is_none(), "action starts from idle");
        assert!(
            crate::legal_actions(engine.game(), registry)
                .expect("legal actions")
                .contains(action),
            "submit only an offered public action: {action:?}"
        );
    }
    let prefixes = [0, 1].map(|seat| engine.event_log().project(crate::EventViewer::Seat(seat)));
    let note_prefix = engine.notes().to_vec();
    let refusal_prefix = engine.refusals().to_vec();
    let run = |engine: &mut Engine<'r>| match &input {
        Ok(action) => engine.act(action.clone()),
        Err(answer) => engine.resume(answer.clone()),
    };
    let result = run(engine);
    assert_eq!(result, run(&mut cloned));
    assert_eq!(result, run(&mut restored));
    equal(engine, &cloned, registry);
    equal(engine, &restored, registry);
    if input.is_err() {
        for seat in [0, 1] {
            let events = engine.completed_steps().first().map_or_else(
                || engine.event_log().project(crate::EventViewer::Seat(seat)),
                |step| step.events.project(crate::EventViewer::Seat(seat)),
            );
            assert!(events.starts_with(&prefixes[seat]));
        }
        let notes = engine
            .completed_steps()
            .first()
            .map_or(engine.notes(), |step| &step.notes);
        let refusals = engine
            .completed_steps()
            .first()
            .map_or(engine.refusals(), |step| &step.refusals);
        assert!(notes.starts_with(&note_prefix));
        assert!(refusals.starts_with(&refusal_prefix));
    }
    result
}

pub(crate) fn answer<'r>(
    engine: &mut Engine<'r>,
    registry: &'r Registry,
    requested: Answer,
) -> StepResult {
    let decision = engine.decision().expect("actual pause before answering");
    let answer = match requested {
        answer @ Answer::Optional(_) => answer,
        Answer::Bool(false) if matches!(decision.kind, DecisionKind::Optional { .. }) => {
            Answer::Optional(None)
        }
        answer => decision.kind.selected_answer(answer),
    };
    input(engine, registry, Err(answer))
}

pub(crate) fn printed_keyword_battles(card: &'static crate::CardDef, expected: &[crate::Property]) {
    use crate::cards::prelude::*;
    assert_eq!(card.properties, expected);
    static FILL: CardDef = CardDef {
        number: "T-KEYWORD-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    static LARGE: CardDef = CardDef {
        number: "T-KEYWORD-LARGE",
        name: "Large",
        card_type: CardType::Digimon,
        level: CardNumber::new(7),
        dp: CardNumber::new(30000),
        ..CardDef::EMPTY
    };
    static RAID_TARGET: CardDef = CardDef {
        number: "T-KEYWORD-RAID-TARGET",
        name: "Raid target",
        card_type: CardType::Digimon,
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        ..CardDef::EMPTY
    };
    static PIERCING_TARGET: CardDef = CardDef {
        number: "T-KEYWORD-PIERCING-TARGET",
        name: "Piercing target",
        card_type: CardType::Digimon,
        level: CardNumber::new(5),
        dp: CardNumber::new(13000),
        ..CardDef::EMPTY
    };
    static SAFE: CardDef = CardDef {
        number: "T-KEYWORD-SECURITY",
        name: "Safe security",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.ensure_next_iid(100);
        for p in &mut game.players {
            p.deck = vec![FILL.number.into(); 24];
            p.security = vec![SecCard::down(SAFE.number.into()); 5];
        }
        game
    }
    fn settle<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        block: bool,
        replacement: bool,
        raid: bool,
    ) -> Vec<ClientEvent> {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = engine.decision().unwrap();
            let a = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(if block { vec![1] } else { vec![] })
            } else if d.prompt.counter_window {
                Answer::Indices(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if raid {
                    options
                        .iter()
                        .position(|o| o.keyword.as_deref() == Some("Raid"))
                        .unwrap_or(options.len())
                } else {
                    options.len()
                } as i32)
            } else if let DecisionKind::ChooseReaction { options } = &d.kind {
                Answer::Number(if replacement { 0 } else { options.len() } as i32)
            } else if raid
                && d.prompt.label.as_ref()
                    == Some(
                        crate::decision::prompt::catalog::engine_sim_attack::RAID_RETARGET.text(),
                    )
            {
                Answer::Iids(vec![20])
            } else if matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if matches!(d.kind, DecisionKind::YesNo) {
                Answer::Bool(replacement)
            } else if let DecisionKind::ChooseMode {
                decline: Some(decline),
                ..
            } = d.kind.selection_kind()
            {
                Answer::Number(*decline as i32)
            } else if let DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } = d.kind.selection_kind()
            {
                Answer::Iids(if raid {
                    options.iter().take(1).copied().collect()
                } else if *min == 0 || *allow_none {
                    vec![]
                } else {
                    options.iter().take(usize::from(*min)).copied().collect()
                })
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(engine, registry, a);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
        engine
            .completed_steps()
            .iter()
            .flat_map(|s| s.events.project(EventViewer::Public))
            .collect()
    }
    let registry = Registry::new(vec![card, &FILL, &LARGE, &SAFE, &RAID_TARGET]);
    if expected.iter().any(|p| matches!(p, Property::Blocker)) {
        let mut game = setup();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle = vec![Instance::new(1, vec![card.number.into()])];
        game.players[1].battle = vec![Instance::new(20, vec![LARGE.number.into()])];
        let mut engine = Engine::new(game, &registry);
        let step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
        );
        let events = settle(&mut engine, &registry, step, true, false, false);
        assert!(
            !engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
        assert_eq!(engine.committed().players[0].security.len(), 5);
        assert!(events.iter().any(
            |e| matches!(e,ClientEvent::Deleted{card,cause:Cause::Battle,..} if card.iid==Some(1))
        ));
    }
    if expected.iter().any(|p| {
        matches!(
            p,
            Property::ArmorPurge | Property::Barrier | Property::Jamming
        )
    }) {
        for accept in [false, true] {
            let mut game = setup();
            game.players[0].battle = vec![Instance::new(
                1,
                vec![FILL.number.into(), card.number.into()],
            )];
            let jamming = expected.iter().any(|p| matches!(p, Property::Jamming));
            if jamming {
                game.players[1].security[4] = SecCard::down(LARGE.number.into());
            } else {
                game.players[1].battle =
                    vec![Instance::new(20, vec![LARGE.number.into()]).with_suspended(true)];
            }
            let mut engine = Engine::new(game, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: if jamming {
                        crate::AttackTargetData::Player
                    } else {
                        crate::AttackTargetData::Digimon(20)
                    },
                }),
            );
            settle(&mut engine, &registry, step, false, accept, false);
            let host = engine.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1);
            assert_eq!(host.is_some(), jamming || accept);
            if accept && !jamming {
                if expected.iter().any(|p| matches!(p, Property::ArmorPurge)) {
                    assert_eq!(
                        host.unwrap().stack_top().map(String::as_str),
                        Some(FILL.number)
                    );
                    assert_eq!(engine.committed().players[0].security.len(), 5);
                } else {
                    assert_eq!(
                        host.unwrap().stack_top().map(String::as_str),
                        Some(card.number)
                    );
                    assert_eq!(engine.committed().players[0].security.len(), 4);
                }
            }
        }
    }
    if expected
        .iter()
        .any(|p| matches!(p, Property::Raid | Property::Piercing))
    {
        let piercing = expected.iter().any(|p| matches!(p, Property::Piercing));
        let target = if piercing {
            &PIERCING_TARGET
        } else {
            &RAID_TARGET
        };
        let registry = Registry::new(vec![card, &FILL, &LARGE, &SAFE, target]);
        let mut game = setup();
        game.players[0].battle = vec![Instance::new(1, vec![card.number.into()])];
        game.players[1].battle = vec![Instance::new(20, vec![target.number.into()])];
        let mut engine = Engine::new(game, &registry);
        let step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
        );
        let events = settle(&mut engine, &registry, step, false, false, true);
        assert!(engine.committed().players[1].battle.is_empty());
        assert!(events.iter().any(
            |e| matches!(e,ClientEvent::Deleted{card,cause:Cause::Battle,..} if card.iid==Some(20))
        ));
        assert_eq!(
            engine.committed().players[1].security.len(),
            if piercing || expected.iter().any(|p| matches!(p, Property::Progress)) {
                4
            } else {
                5
            }
        );
    }
    static DELETE: CardDef = CardDef {
        number: "T-KEYWORD-DELETE",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::opponent_digimon())
                            .into_iter()
                            .map(|iid| Op::Delete { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static COUNTER: CardDef = CardDef {
        number: "T-KEYWORD-COUNTER",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::Counter,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::opponent_digimon())
                            .into_iter()
                            .map(|iid| Op::Delete { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    if expected.iter().any(|p| matches!(p, Property::Evade)) {
        let registry = Registry::new(vec![card, &FILL, &SAFE, &DELETE]);
        for accept in [false, true] {
            let mut game = setup();
            game.turn = 1;
            game.memory = -10;
            game.players[0].battle = vec![Instance::new(1, vec![card.number.into()])];
            game.players[1].battle = vec![Instance::new(9, vec![DELETE.number.into()])];
            let mut engine = Engine::new(game, &registry);
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 9 }));
            settle(&mut engine, &registry, step, false, accept, false);
            assert_eq!(
                engine.committed().players[0].battle.len(),
                usize::from(accept)
            );
            if accept {
                assert!(engine.committed().players[0].battle[0].suspended);
            }
        }
    }
    if expected.iter().any(|p| matches!(p, Property::Progress)) {
        let registry = Registry::new(vec![card, &FILL, &SAFE, &COUNTER]);
        let mut game = setup();
        game.players[0].battle = vec![Instance::new(1, vec![card.number.into()])];
        game.players[1].battle = vec![Instance::new(20, vec![COUNTER.number.into()])];
        let mut engine = Engine::new(game, &registry);
        let mut step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
        );
        let mut saw_counter = false;
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = engine.decision().unwrap();
            let a = if d.prompt.counter_window {
                saw_counter = true;
                Answer::Indices(vec![0])
            } else if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(options.len() as i32)
            } else if let DecisionKind::ChooseDigimon { .. } = d.kind.selection_kind() {
                Answer::Iids(vec![])
            } else if matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(&mut engine, &registry, a);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(saw_counter);
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
        assert_eq!(engine.committed().players[1].security.len(), 3);
    }
}

pub(crate) fn printed_timing_route(card: &'static crate::CardDef, timing: crate::EffectTiming) {
    use crate::cards::prelude::*;
    static SUPPORT: CardDef = CardDef {
        number: "T-TIMING-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WHITE_HUCK: CardDef = CardDef {
        number: "T-TIMING-WHITE-HUCK",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HUCK_OPTION: CardDef = CardDef {
        number: "T-TIMING-HUCK-OPTION",
        name: "ハックモン",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static VEEDRAMON_TAMER: CardDef = CardDef {
        number: "T-TIMING-VEEDRAMON-TAMER",
        name: "ブイドラモン",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        number: "T-TIMING-ENEMY",
        name: "Enemy",
        card_type: CardType::Digimon,
        level: CardNumber::new(7),
        dp: CardNumber::new(40000),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-TIMING-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![
        card,
        &SUPPORT,
        &ENEMY,
        &SEC,
        &WHITE_HUCK,
        &HUCK_OPTION,
        &VEEDRAMON_TAMER,
    ]);
    for seat in 0..2 {
        let mut game = Game::new();
        game.turn = seat;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if seat == 0 { 10 } else { -10 };
        game.ensure_next_iid(100);
        for p in &mut game.players {
            p.deck = vec![SUPPORT.number.into(); 24];
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game.players[seat].hand = vec![
            SUPPORT.number.into(),
            WHITE_HUCK.number.into(),
            HUCK_OPTION.number.into(),
            VEEDRAMON_TAMER.number.into(),
        ];
        game.players[1 - seat].battle = vec![
            Instance::new(20, vec![SUPPORT.number.into(), ENEMY.number.into()]),
            Instance::new(21, vec![ENEMY.number.into()]),
        ];
        let action = if timing == EffectTiming::OnPlay {
            game.players[seat].hand.insert(0, card.number.into());
            Action::PlayFromHand {
                player: seat,
                idx: 0,
            }
        } else {
            game.players[seat].battle = vec![Instance::new(
                1,
                vec![SUPPORT.number.into(), card.number.into()],
            )];
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }
        };
        let mut engine = Engine::new(game, &registry);
        let mut step = input(&mut engine, &registry, Ok(action));
        for _ in 0..96 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = engine.decision().unwrap();
            let a = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if d.prompt.counter_window {
                Answer::Indices(vec![])
            } else if let DecisionKind::ChoosePendingEffect { .. } = &d.kind {
                Answer::Number(0)
            } else if d.prompt.label.as_ref()
                == Some(crate::decision::prompt::catalog::engine_sim_attack::RAID_RETARGET.text())
            {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = d.kind.selection_kind()
            {
                Answer::Number((0..labels.len()).find(|i| Some(*i) != *decline).unwrap() as i32)
            } else if let DecisionKind::OrderCards {
                selected,
                constraints,
                ..
            } = &d.kind
            {
                Answer::Indices(constraints.complete_order(selected, selected).unwrap())
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(&mut engine, &registry, a);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
        let events: Vec<_> = engine
            .completed_steps()
            .iter()
            .flat_map(|s| s.events.project(EventViewer::Public))
            .collect();
        assert!(events.iter().any(|e|matches!(e,ClientEvent::EffectActivated{effect_ref:Some(reference),timing:Some(actual),..}if reference.card==card.number&&*actual==timing)),"{}/{timing:?}: {events:?}",card.number);
    }
}
