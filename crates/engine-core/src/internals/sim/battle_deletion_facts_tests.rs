//! Simultaneous battle deletions retain the last shared board's effective facts.
//! Official BT16-005 Q2601 / Q2602 / Q2603; these tests drive the public Engine API.

use crate::*;

const PLAIN: CardDef = CardDef {
    number: "T-BATTLE-PLAIN",
    name: "Plain battler",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    ..CardDef::EMPTY
};

static BLOCKER: CardDef = CardDef {
    number: "T-BATTLE-BLOCKER",
    name: "Blocker battler",
    properties: &[Property::Blocker],
    ..PLAIN
};

static NESTED: CardDef = CardDef {
    number: "T-BATTLE-NESTED",
    name: "Nested deletion battler",
    effects: &[Effect::new(
        When::WouldLeave,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let Some(iid) = ctx
                    .all_digimons(crate::FilterData::opponent_digimon())
                    .first()
                    .cloned()
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid,
                }]))
            },
        },
    )],
    ..PLAIN
};

fn instance(iid: Iid, stack: &[&str]) -> Instance {
    Instance::new(iid, stack.iter().map(|card| card.to_string()).collect())
}

fn registry() -> Registry {
    let real = card_registry();
    Registry::new(vec![
        real.get("BT16-005").expect("Dorimon"),
        real.get("BT16-032").expect("Sheepmon with Collision"),
        &PLAIN,
        &BLOCKER,
        &NESTED,
    ])
}

fn board() -> Game {
    let mut game = Game::new();
    game.turn = 0;
    game.phase = Phase::Main;
    game.turn_count = 3;
    game.memory = 3;
    game.next_iid = 50;
    for player in &mut game.players {
        player.deck = vec![PLAIN.number.into(); 5];
        player.security = vec![SecCard::down(PLAIN.number.into())];
    }
    game
}

fn finish_attack(engine: &mut Engine<'_>, target: AttackTarget) {
    let mut step = engine.act(Action::Attack {
        attacker: 1,
        target,
    });
    for _ in 0..30 {
        if step != StepResult::AwaitDecision {
            assert_eq!(step, StepResult::Idle);
            return;
        }
        let answer = match engine
            .decision()
            .expect("pending decision")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(options.contains(&10), "the defending battler can block");
                Answer::Iids(vec![10])
            }
            // Decline Sheepmon's attack-ending effect and Armor Purge.
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            other => panic!("unexpected decision: {other:?}"),
        };
        step = engine.answer_choice(answer);
    }
    panic!("attack did not finish");
}

#[test]
fn collision_double_ko_retains_granted_blocker_for_surviving_dorimon() {
    let registry = registry();
    let mut game = board();
    game.players[0].battle.push(instance(1, &["BT16-032"]));
    game.players[0]
        .battle
        .push(instance(2, &["BT16-005", PLAIN.number]));
    game.players[1].battle.push(instance(10, &[PLAIN.number]));
    let mut engine = Engine::new(game, &registry);
    finish_attack(&mut engine, crate::AttackTargetData::Player);
    assert_eq!(
        engine.committed().memory,
        4,
        "Q2601: the granted Blocker counts"
    );
    assert_eq!(engine.committed().players[0].battle.len(), 1);
    assert!(engine.committed().players[1].battle.is_empty());
}

#[test]
fn dorimon_on_a_simultaneously_deleted_host_cannot_activate() {
    let registry = registry();
    let mut game = board();
    game.players[0]
        .battle
        .push(instance(1, &["BT16-005", "BT16-032"]));
    game.players[1].battle.push(instance(10, &[PLAIN.number]));
    let mut engine = Engine::new(game, &registry);
    finish_attack(&mut engine, crate::AttackTargetData::Player);
    assert_eq!(
        engine.committed().memory,
        3,
        "Q2602: the observer's host is gone"
    );
    assert!(
        engine
            .committed()
            .players
            .iter()
            .all(|player| player.battle.is_empty())
    );
}

#[test]
fn two_blockers_deleted_in_the_same_battle_trigger_dorimon_once() {
    let registry = registry();
    let mut game = board();
    game.players[0].battle.push(instance(1, &[BLOCKER.number]));
    game.players[0]
        .battle
        .push(instance(2, &["BT16-005", PLAIN.number]));
    game.players[1]
        .battle
        .push(instance(10, &[BLOCKER.number]).with_suspended(true));
    let mut engine = Engine::new(game, &registry);
    finish_attack(&mut engine, crate::AttackTargetData::Digimon(10));
    assert_eq!(
        engine.committed().memory,
        4,
        "Q2603: one simultaneous trigger"
    );
    assert_eq!(engine.committed().players[0].battle.len(), 1);
    assert!(engine.committed().players[1].battle.is_empty());
}

#[test]
fn nested_effect_deletion_is_not_reported_again_as_a_battle_deletion() {
    let registry = registry();
    for nested_attacker in [false, true] {
        let mut game = board();
        let (attacker, defender) = if nested_attacker {
            (NESTED.number, PLAIN.number)
        } else {
            (PLAIN.number, NESTED.number)
        };
        game.players[0].battle.push(instance(1, &[attacker]));
        game.players[1]
            .battle
            .push(instance(10, &[defender]).with_suspended(true));
        let mut engine = Engine::new(game, &registry);
        finish_attack(&mut engine, crate::AttackTargetData::Digimon(10));
        let deletes: Vec<_> = engine
            .events()
            .iter()
            .filter_map(|event| match event {
                ClientEvent::Deleted { card, cause, .. } => Some((card.iid, *cause)),
                _ => None,
            })
            .collect();
        let effect_victim = if nested_attacker { 10 } else { 1 };
        let battle_victim = if nested_attacker { 1 } else { 10 };
        assert_eq!(
            deletes,
            vec![
                (Some(effect_victim), Cause::Effect),
                (Some(battle_victim), Cause::Battle),
            ]
        );
        assert!(
            engine
                .committed()
                .players
                .iter()
                .all(|player| player.battle.is_empty())
        );
    }
}

static COUNTERPART_OBSERVER: CardDef = CardDef {
    number: "T-BATTLE-COUNTERPART-OBSERVER",
    name: "Battle observer",
    card_type: CardType::Digimon,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                let wire = ctx
                    .event
                    .clone()
                    .map_references(&mut crate::internals::reference::LowerReferences::new(
                        ctx.game.runtime().raw(),
                    ))
                    .expect("lower test event references");
                let event = serde_json::to_value(wire).expect("serialize frozen deletion facts");
                let matches = event
                    .get("Deleted")
                    .and_then(|e| e.get("members"))
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|members| {
                        members.iter().any(|m| {
                            m["owner"].as_u64() == Some((1 - ctx.controller) as u64)
                                && m["cause"] == "Battle"
                                && m["battle_opponent"]["facts"]["owner"].as_u64()
                                    == Some(ctx.controller as u64)
                        })
                    });
                Ok(if matches {
                    crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }])
                } else {
                    crate::OutcomeData::Nothing
                })
            },
        },
    )],
    ..CardDef::EMPTY
};
#[test]
fn surviving_observers_retain_the_battle_counterpart_when_both_battlers_are_deleted() {
    let registry = Registry::new(vec![&PLAIN, &COUNTERPART_OBSERVER]);
    for seat in 0..2 {
        let mut game = board();
        game.turn = seat;
        game.memory = if seat == 0 { 3 } else { -3 };
        game.players[seat].battle = vec![
            instance(1, &[PLAIN.number]),
            instance(2, &[COUNTERPART_OBSERVER.number]),
        ];
        game.players[1 - seat].battle = vec![instance(10, &[PLAIN.number]).with_suspended(true)];
        let mut engine = Engine::new(game, &registry);
        let step = crate::state_selection_test_support::input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
        );
        assert_eq!(step, StepResult::Idle);
        assert_eq!(engine.committed().players[seat].battle.len(), 1);
        assert!(engine.committed().players[1 - seat].battle.is_empty());
        assert_eq!(
            engine.committed().memory,
            if seat == 0 { 4 } else { -4 },
            "the surviving observer needs the opponent captured before either battler left"
        );
    }
}

static EFFECT_BATTLER: CardDef = CardDef {
    number: "T-BATTLE-COUNTERPART-EFFECT",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let a = ctx
                    .all_digimons(crate::FilterData::your_digimon())
                    .first()
                    .cloned();
                let b = ctx
                    .all_digimons(crate::FilterData::opponent_digimon())
                    .first()
                    .cloned();
                Ok(match (a, b) {
                    (Some(attacker), Some(target)) => {
                        crate::OutcomeData::Sequence(vec![crate::OpData::BattleByEffect {
                            attacker,
                            target,
                            comparison: BattleComparison::Rules,
                        }])
                    }
                    _ => crate::OutcomeData::Nothing,
                })
            },
        },
    )],
    ..CardDef::EMPTY
};
#[test]
fn a_direct_effect_battle_preserves_counterparts_without_becoming_an_effect_deletion() {
    let registry = Registry::new(vec![&PLAIN, &COUNTERPART_OBSERVER, &EFFECT_BATTLER]);
    let mut game = board();
    game.memory = 3;
    game.players[0].battle = vec![
        instance(1, &[PLAIN.number]),
        instance(2, &[COUNTERPART_OBSERVER.number]),
        instance(9, &[EFFECT_BATTLER.number]),
    ];
    game.players[1].battle = vec![instance(10, &[PLAIN.number])];
    let mut engine = Engine::new(game, &registry);
    let step = crate::state_selection_test_support::input(
        &mut engine,
        &registry,
        Ok(Action::ActivateMain { iid: 9 }),
    );
    assert_eq!(step, StepResult::Idle);
    assert_eq!(engine.committed().memory, 4);
    let events = engine.completed_steps()[0]
        .events
        .project(EventViewer::Public);
    let deleted: Vec<_> = events
        .iter()
        .filter_map(|e| {
            if let ClientEvent::Deleted { cause, .. } = e {
                Some(*cause)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(deleted, vec![Cause::Battle, Cause::Battle]);
}

fn check_formal_trade_reactor(source: &str, ally: &str, enemy: &str, top: bool) {
    use crate::state_selection_test_support::{answer, input};
    let registry = card_registry();
    let mut failures = Vec::new();
    for seat in 0..2 {
        for own_turn in [true, false] {
            let mut game = Game::new();
            game.turn = if own_turn { seat } else { 1 - seat };
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = if game.turn == 0 { 3 } else { -3 };
            game.next_iid = 100;
            for p in &mut game.players {
                p.deck = vec!["EX13-007".into(); 8];
                p.security = vec![SecCard::down("BT1-045".into()); 5];
            }
            let observer_stack = if top {
                vec![source]
            } else {
                vec![source, "BT1-084"]
            };
            game.players[seat].battle = vec![
                instance(1, &observer_stack),
                instance(2, &[ally]).with_suspended(!own_turn),
            ];
            game.players[1 - seat].battle = vec![
                instance(20, &[enemy]).with_suspended(own_turn),
                instance(21, &["BT12-089"]).with_suspended(true),
            ];
            let mut engine = Engine::new(game, &registry);
            let mut step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: if own_turn { 2 } else { 20 },
                    target: AttackTarget::Digimon(if own_turn { 20 } else { 2 }),
                }),
            );
            for _ in 0..64 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().unwrap();
                let choice = if d.prompt.intent == PickIntent::Block {
                    Answer::Iids(vec![])
                } else if matches!(d.kind.selection_kind(), DecisionKind::YesNo) {
                    Answer::Bool(false)
                } else if let DecisionKind::ChoosePendingEffect { options } =
                    d.kind.selection_kind()
                {
                    Answer::Number(options.len() as i32)
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut engine, &registry, choice);
            }
            assert_eq!(step, StepResult::Idle, "{source}: {:?}", engine.decision());
            assert!(
                !engine.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2)
            );
            assert!(
                !engine.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert!(
                engine.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
            let fires = source != "BT12-055" || own_turn;
            let actual = if source == "BT20-044" {
                !engine.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 21)
            } else {
                engine.committed().players[1 - seat].security.len() == 4
            };
            if actual != fires {
                failures.push((source, top, seat, own_turn, actual, fires));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "a surviving formal reactor observes an ally trade: {failures:?}"
    );
}

#[test]
fn trade_reactors_breakdramon_top_and_inherited() {
    for top in [true, false] {
        check_formal_trade_reactor("BT20-044", "EX13-018", "EX13-030", top);
    }
}

#[test]
fn trade_reactors_dinobeemon_free_ally_on_your_turn() {
    check_formal_trade_reactor("BT12-055", "BT12-022", "BT1-018", false);
}

#[test]
fn trade_reactors_lamortmon_angoramon_ally_on_either_turn() {
    check_formal_trade_reactor("LM-012", "LM-008", "LM-008", false);
}
