use super::*;
use engine_core::{
    Continuation, Engine, GameResult, Registry, StepResult, card_registry, legal_actions,
    player_view,
};
use std::time::{Duration, Instant};

use crate::test_corpus::{RESPONSE_CASES, reported_positions, response_target};

#[test]
fn reported_game_replays() {
    let reg = card_registry();
    let positions = reported_positions(&reg);
    assert!(positions.iter().any(|(index, _)| *index == 90));
    for (index, cont) in positions {
        let engine = Engine::restore_without_frames(cont, &reg);
        println!(
            "input={index} turn={} battle={} legal={} decision={}",
            engine.game().turn_count,
            engine
                .game()
                .players
                .iter()
                .map(|p| p.battle.len())
                .sum::<usize>(),
            legal_actions(engine.committed(), &reg).unwrap().len(),
            engine.decision().is_some()
        );
    }
}

#[test]
#[ignore = "host-dependent debug latency acceptance; run without competing builds"]
fn reported_expert_latency() {
    let reg = card_registry();
    let index: usize = std::env::var("BOT_CASE")
        .unwrap_or_else(|_| "90".into())
        .parse()
        .unwrap();
    let (_, cont) = reported_positions(&reg)
        .into_iter()
        .find(|(i, _)| *i == index)
        .expect("corpus index");
    let elapsed = measure_response(&reg, index, cont);
    let target = response_target(index);
    assert!(
        elapsed <= target,
        "response {index} exceeded {target:?}: {elapsed:?}"
    );
}

fn benchmark_brain(mode: &str, battle_cards: usize) -> Box<dyn BotBrain> {
    match mode {
        "production" => make_brain(Difficulty::Expert, battle_cards),
        "work-only" => Box::new(SearchBot::expert()),
        "hard" => make_brain(Difficulty::Hard, battle_cards),
        "medium" => make_brain(Difficulty::Medium, battle_cards),
        "clock-4s" => Box::new(SearchBot::expert().with_time_limit(Duration::from_secs(4))),
        "clock-9s" => Box::new(SearchBot::expert().with_time_limit(Duration::from_secs(9))),
        "depth-2" => Box::new(
            SearchBot::expert()
                .with_benchmark_depth(2)
                .with_time_limit(crate::search::DRIVE_TIME_LIMIT),
        ),
        "samples-2" => Box::new(
            SearchBot::with_config(8000, 2).with_time_limit(crate::search::DRIVE_TIME_LIMIT),
        ),
        _ => panic!("unknown benchmark mode: {mode}"),
    }
}

fn measure_response(reg: &Registry, index: usize, cont: Continuation) -> Duration {
    let mut engine = Engine::restore_without_frames(cont, reg);
    let mode = std::env::var("BOT_BENCH_MODE").unwrap_or_else(|_| "production".into());
    let brain = benchmark_brain(
        &mode,
        engine
            .game()
            .players
            .iter()
            .map(|player| player.battle.len())
            .sum(),
    );
    SEARCH_STATS.with(|stats| stats.set((0, 0, 0)));
    let start = Instant::now();
    let mut steps = 0;
    let export = std::env::var_os("BOT_BENCH_OUTPUT");
    let mut observed_steps = Vec::new();
    loop {
        let chooser = engine
            .decision()
            .map(|d| d.chooser)
            .unwrap_or(engine.committed().turn);
        if chooser != 1 || engine.game().result.is_some() {
            break;
        }
        steps += 1;
        assert!(steps <= 300, "drive did not yield");
        let cont = engine.snapshot();
        let view = player_view(engine.game(), 1, reg).unwrap();
        let legal = legal_actions(engine.committed(), reg).unwrap();
        let input = match engine.decision() {
            Some(decision) => BotInput::Answer {
                view: &view,
                decision,
            },
            None => BotInput::Act {
                view: &view,
                legal: &legal,
            },
        };
        let mut rng = SplitMix64::seeded(668 ^ index as u64 ^ steps);
        let then = Instant::now();
        let choice = brain
            .decide_with_cont(input, Some(&cont), reg, &mut rng)
            .expect("legal bot choice");
        println!(
            "input={index} step={steps} think_ms={:.3} choice={choice:?}",
            then.elapsed().as_secs_f64() * 1000.
        );
        let chosen = export.as_ref().map(|_| match &choice {
            BotChoice::Act(action) => serde_json::json!({ "Act": action }),
            BotChoice::Answer(answer) => serde_json::json!({ "Resume": answer }),
        });
        let result = match choice {
            BotChoice::Act(a) => engine.act(a),
            BotChoice::Answer(a) => engine.resume(a),
        };
        if export.is_some() {
            observed_steps.push(serde_json::json!({
                "choice": chosen,
                "rng_next": rng.next_u64(),
                "continuation": engine.snapshot(),
                "view": player_view(engine.game(), 1, reg).unwrap(),
                "legal": legal_actions(engine.committed(), reg).unwrap(),
            }));
        }

        assert!(!matches!(result, StepResult::Failed(_)), "{result:?}");
        assert_ne!(
            serde_json::to_value(&cont).unwrap(),
            serde_json::to_value(engine.snapshot()).unwrap(),
            "no progress"
        );
    }
    let elapsed = start.elapsed();
    if let Some(directory) = export {
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(
            directory.join(format!("case-{index}.json")),
            serde_json::to_vec(&observed_steps).unwrap(),
        )
        .unwrap();
    }

    println!(
        "mode={mode} debug={} search_stats={:?}",
        cfg!(debug_assertions),
        SEARCH_STATS.with(|stats| stats.get())
    );
    println!(
        "input={index} drive_ms={:.3} steps={steps}",
        elapsed.as_secs_f64() * 1000.
    );
    elapsed
}

#[test]
#[ignore = "phase timing probe for the fixed real-card corpus"]
fn reported_node_costs() {
    let reg = card_registry();
    let (_, cont) = reported_positions(&reg)
        .into_iter()
        .find(|(i, _)| *i == 90)
        .unwrap();
    let engine = Engine::restore_without_frames(cont.clone(), &reg);
    let legal = legal_actions(engine.committed(), &reg).unwrap();
    let mut restore = Duration::ZERO;
    let mut views = Duration::ZERO;
    let mut actions = Duration::ZERO;
    let mut snapshots = Duration::ZERO;
    for _ in 0..3 {
        for action in &legal {
            let mut next = cont.clone();
            next.in_flight = Some(action.clone());
            next.answers.clear();
            let start = Instant::now();
            let e = Engine::restore_without_frames(next, &reg);
            restore += start.elapsed();
            let start = Instant::now();
            let _ = player_view(e.game(), 1, &reg).unwrap();
            views += start.elapsed();
            let start = Instant::now();
            if e.decision().is_none() && e.game().result.is_none() && e.committed().turn == 1 {
                let _ = legal_actions(e.committed(), &reg).unwrap();
            }
            actions += start.elapsed();
            let start = Instant::now();
            let _ = e.snapshot();
            snapshots += start.elapsed();
        }
    }
    println!(
        "edges={} restore={restore:?} views={views:?} actions={actions:?} snapshot={snapshots:?}",
        legal.len() * 3
    );
}

thread_local! {
    static SEARCH_STATS: std::cell::Cell<(u32, u32, u32)> = const { std::cell::Cell::new((0, 0, 0)) };
}

pub(crate) fn record_search(replays: u32, chose: bool) {
    SEARCH_STATS.with(|stats| {
        let (used, choices, worlds) = stats.get();
        stats.set((used + replays, choices + u32::from(chose), worlds));
    });
}

#[test]
#[ignore = "measure all fixed response cases; prints breaches without hiding the remaining cases"]
fn real_card_response_measurements() {
    let reg = card_registry();
    let positions = reported_positions(&reg);
    for (index, _) in RESPONSE_CASES {
        let (_, cont) = positions.iter().find(|(i, _)| *i == index).unwrap();
        let elapsed = measure_response(&reg, index, cont.clone());
        println!(
            "case={index} target_ms={} within_target={}",
            response_target(index).as_millis(),
            elapsed <= response_target(index)
        );
    }
}

fn tactic_engine(registry: &Registry, seat: usize, combo: bool) -> Engine<'_> {
    let mut game = engine_core::Game::new();
    game.turn = seat;
    game.phase = engine_core::Phase::Main;
    game.turn_count = 2;
    game.memory = if seat == 0 { 10 } else { -10 };
    let mut players = game.players.clone();
    for player in &mut players {
        player.deck = ["ST1-03", "ST1-04", "ST1-07", "ST1-08"]
            .into_iter()
            .flat_map(|card| std::iter::repeat_n(card.into(), 2))
            .collect();
    }
    if combo {
        players[seat].hand = vec!["BT19-020".into()];
    } else {
        players[seat]
            .battle
            .push(engine_core::Instance::new(7, vec!["ST1-03".into()]));
    }
    let game = game.with_players(players);
    Engine::restore_without_frames(
        Continuation {
            committed: game,
            in_flight: None,
            answers: vec![],
            pregame: None,
        },
        registry,
    )
}

fn tactic_choice(
    engine: &Engine<'_>,
    registry: &Registry,
    brain: &dyn BotBrain,
    seed: u64,
) -> BotChoice {
    let cont = engine.snapshot();
    let seat = engine
        .decision()
        .map(|d| d.chooser)
        .unwrap_or(engine.committed().turn);
    let view = player_view(engine.game(), seat, registry).unwrap();
    let legal = legal_actions(engine.committed(), registry).unwrap();
    let input = match engine.decision() {
        Some(decision) => BotInput::Answer {
            view: &view,
            decision,
        },
        None => BotInput::Act {
            view: &view,
            legal: &legal,
        },
    };
    brain
        .decide_with_cont(input, Some(&cont), registry, &mut SplitMix64::seeded(seed))
        .unwrap()
}

#[test]
fn real_card_immediate_and_rush_combo_wins_from_both_seats() {
    let registry = card_registry();
    for seat in 0..2 {
        for combo in [false, true] {
            let mut engine = tactic_engine(&registry, seat, combo);
            let brain = tactical_brain(&engine);
            for step in 0..12 {
                if engine.game().result.is_some() {
                    break;
                }
                let choice = tactic_choice(&engine, &registry, brain.as_ref(), 73 ^ step);
                if step == 0 {
                    if combo {
                        assert!(
                            matches!(
                                choice,
                                BotChoice::Act(engine_core::Action::PlayFromHand { .. })
                            ),
                            "{choice:?}"
                        );
                    } else {
                        assert!(
                            matches!(choice, BotChoice::Act(engine_core::Action::Attack { .. })),
                            "{choice:?}"
                        );
                    }
                }
                let result = match choice {
                    BotChoice::Act(action) => engine.act(action),
                    BotChoice::Answer(answer) => engine.resume(answer),
                };
                assert!(!matches!(result, StepResult::Failed(_)), "{result:?}");
            }
            assert_eq!(
                engine.game().result,
                Some(GameResult::Win { player: seat }),
                "seat={seat} combo={combo}"
            );
        }
    }
}

#[test]
fn real_card_blocker_prevents_an_otherwise_lethal_attack_from_both_seats() {
    let registry = card_registry();
    for defender in 0..2 {
        let attacker = 1 - defender;
        let mut engine = tactic_engine(&registry, attacker, false);
        let mut cont = engine.snapshot();
        let mut players = cont.committed.players.clone();
        players[defender]
            .battle
            .push(engine_core::Instance::new(8, vec!["ST2-07".into()]));
        cont.committed = cont.committed.with_players(players);
        engine = Engine::restore_without_frames(cont, &registry);
        assert!(
            legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&engine_core::Action::Attack {
                    attacker: 7,
                    target: engine_core::AttackTarget::Player
                })
        );
        engine.act(engine_core::Action::Attack {
            attacker: 7,
            target: engine_core::AttackTarget::Player,
        });
        let brain = tactical_brain(&engine);
        for step in 0..12 {
            let Some(decision) = engine.decision() else {
                break;
            };
            assert_eq!(decision.chooser, defender);
            let choice = tactic_choice(&engine, &registry, brain.as_ref(), 91 ^ step);
            let BotChoice::Answer(answer) = choice else {
                panic!("expected defensive answer");
            };
            assert!(!matches!(engine.resume(answer), StepResult::Failed(_)));
        }
        assert_eq!(engine.game().result, None);
        assert!(
            engine.game().players[attacker].battle.is_empty(),
            "the blocker must defeat the attacker"
        );
        assert_eq!(engine.game().players[defender].battle.len(), 1);
    }
}

#[test]
fn real_card_three_action_rush_win_survives_an_attractive_expensive_play() {
    let registry = card_registry();
    for seat in 0..2 {
        let mut engine = tactic_engine(&registry, seat, true);
        let mut cont = engine.snapshot();
        let mut players = cont.committed.players.clone();
        players[seat].hand = vec!["ST4-15".into(), "BT19-020".into(), "ST1-11".into()];
        players[seat]
            .battle
            .push(engine_core::Instance::new(20, vec!["ST4-14".into()]));
        players[1 - seat]
            .battle
            .push(engine_core::Instance::new(21, vec!["ST2-07".into()]));
        cont.committed = cont.committed.with_players(players);
        engine = Engine::restore_without_frames(cont, &registry);
        let brain = tactical_brain(&engine);
        for step in 0..30 {
            if engine.game().result.is_some() {
                break;
            }
            let chooser = engine
                .decision()
                .map(|d| d.chooser)
                .unwrap_or(engine.committed().turn);
            let choice = if chooser == seat {
                tactic_choice(&engine, &registry, brain.as_ref(), 177 ^ step)
            } else {
                tactic_choice(&engine, &registry, &HeuristicBot, 177 ^ step)
            };
            let result = match choice {
                BotChoice::Act(action) => engine.act(action),
                BotChoice::Answer(answer) => engine.resume(answer),
            };
            assert!(!matches!(result, StepResult::Failed(_)), "{result:?}");
            if engine.game().turn != seat && engine.decision().is_none() {
                break;
            }
        }
        assert_eq!(
            engine.game().result,
            Some(GameResult::Win { player: seat }),
            "seat={seat}"
        );
    }
}

fn tactical_brain(engine: &Engine<'_>) -> Box<dyn BotBrain> {
    match std::env::var("BOT_BENCH_MODE") {
        Ok(mode) => benchmark_brain(
            &mode,
            engine
                .game()
                .players
                .iter()
                .map(|player| player.battle.len())
                .sum(),
        ),
        Err(_) => Box::new(SearchBot::expert()),
    }
}

pub(crate) fn record_world() {
    SEARCH_STATS.with(|stats| {
        let (used, choices, worlds) = stats.get();
        stats.set((used, choices, worlds + 1));
    });
}
