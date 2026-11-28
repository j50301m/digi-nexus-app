use super::*;

fn registry() -> Registry {
    use crate::cards::{card_bt25_036, card_bt25_052, card_bt25_056, card_st1_02};
    Registry::new(vec![
        &card_bt25_036::CARD,
        &card_bt25_052::CARD,
        &card_bt25_056::CARD,
        &card_st1_02::CARD,
    ])
}

fn board(player: Pid) -> Game {
    let mut game = Game::new();
    game.turn = player;
    game.phase = Phase::Main;
    game.turn_count = 6;
    game.memory = if player == 0 { 10 } else { -10 };
    game.next_iid = 20;
    for iid in [1, 2] {
        let mut host = Instance::new(iid, vec!["BT25-052".into()]);
        host.links.push("BT25-036".into());
        game.players[player].battle.push(host);
    }
    game.players[player].hand.push("BT25-056".into());
    game.players[player].deck = vec!["ST1-02".into(); 5];
    game
}

#[test]
fn app_fusion_offers_and_prices_only_the_materials_own_host() {
    let registry = registry();
    for player in [0, 1] {
        let game = board(player);
        let offered: Vec<_> = crate::legal_actions(&game, &registry)
            .unwrap()
            .into_iter()
            .filter(|a| matches!(a, Action::AppFusion { .. }))
            .collect();
        for target in [1, 2] {
            for link_from in [1, 2] {
                let action = Action::AppFusion {
                    player,
                    hand_idx: 0,
                    target,
                    link_from,
                };
                assert_eq!(offered.contains(&action), target == link_from);
                assert_eq!(
                    crate::action_costs(&game, &registry, &[action]).unwrap(),
                    vec![if target == link_from {
                        Some(ActionCost::exact(0))
                    } else {
                        None
                    }]
                );
            }
        }
    }
}

#[test]
fn app_fusion_direct_cross_host_action_keeps_every_card_and_cost() {
    let registry = registry();
    for player in [0, 1] {
        for (target, link_from) in [(1, 2), (2, 1)] {
            let engine = Engine::new(board(player), &registry);
            let snapshot: Continuation =
                serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap();
            let mut restored = Engine::restore(snapshot, &registry);
            let mut cloned = engine.clone();
            for engine in [&mut cloned, &mut restored] {
                let before = serde_json::to_value(engine.committed()).unwrap();
                assert_eq!(
                    engine.act(Action::AppFusion {
                        player,
                        hand_idx: 0,
                        target,
                        link_from,
                    }),
                    StepResult::Idle
                );
                assert!(engine.decision().is_none());
                assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
            }
        }
    }
}

#[test]
fn app_fusion_real_same_host_action_draws_and_restores_without_using_its_neighbor() {
    let registry = registry();
    for player in [0, 1] {
        for target in [1, 2] {
            let mut engine = Engine::new(board(player), &registry);
            assert_eq!(
                engine.act(Action::AppFusion {
                    player,
                    hand_idx: 0,
                    target,
                    link_from: target,
                }),
                StepResult::AwaitDecision
            );
            let snapshot: Continuation =
                serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap();
            let mut restored = Engine::restore(snapshot, &registry);
            let mut cloned = engine.clone();
            for engine in [&mut engine, &mut restored, &mut cloned] {
                assert!(matches!(
                    engine.decision().unwrap().kind,
                    DecisionKind::Optional { .. }
                ));
                assert_eq!(
                    engine.answer_choice(Answer::Optional(None)),
                    StepResult::Idle
                );
                let game = engine.committed();
                let host = game.players[player]
                    .battle
                    .iter()
                    .find(|i| i.iid == target)
                    .unwrap();
                assert_eq!(host.stack(), ["BT25-052", "BT25-036", "BT25-056"]);
                assert!(host.links.is_empty());
                let neighbor = game.players[player]
                    .battle
                    .iter()
                    .find(|i| i.iid != target)
                    .unwrap();
                assert_eq!(neighbor.stack(), ["BT25-052"]);
                assert_eq!(neighbor.links, ["BT25-036"]);
                assert_eq!(game.players[player].hand, ["ST1-02"]);
                assert_eq!(game.players[player].deck.len(), 4);
                assert!(game.players[player].trash.is_empty());
                assert_eq!(game.memory, if player == 0 { 10 } else { -10 });
            }
            assert_eq!(
                serde_json::to_value(engine.committed()).unwrap(),
                serde_json::to_value(restored.committed()).unwrap()
            );
            assert_eq!(
                serde_json::to_value(engine.committed()).unwrap(),
                serde_json::to_value(cloned.committed()).unwrap()
            );
        }
    }
}

#[test]
fn app_fusion_cross_host_hand_and_trash_effects_refuse_without_starting_preparation() {
    let registry = registry();
    for player in [0, 1] {
        for trash in [false, true] {
            let mut game = board(player);
            let source = if trash {
                game.players[player].trash = std::mem::take(&mut game.players[player].hand);
                AppFuseSource::Trash { trash: 0 }
            } else {
                AppFuseSource::Hand(0)
            };
            game.ensure_card_ids();
            let before = serde_json::to_value(&game).unwrap();
            assert!(!Sim::effect_app_fusion_allows(
                crate::Board::full(&game, player),
                &registry,
                source,
                1,
                2,
                None
            ));
            let mut sim = Sim::new(&mut game, &registry, &[]);
            assert!(!sim.app_fusion_by_effect(player, source, 1, 2, 0).unwrap());
            assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
            assert_eq!(sim.refusals.len(), 1);
            assert!(sim.events.is_empty());
        }
    }
}

#[test]
fn app_fusion_public_host_mismatch_does_not_read_hidden_materials() {
    let registry = registry();
    for player in [0, 1] {
        for entry in 0..3 {
            let mut game = board(player);
            game.ensure_card_ids();
            let before = serde_json::to_value(&game).unwrap();
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.used = 1;
            sim.probe = Some(ProbeRun::new(1 - player, 0));
            let result = match entry {
                0 => sim
                    .read_query(|reader| reader.app_fusion_match(player, 0, 1, 2))
                    .map(|v| assert!(v.is_none())),
                1 => sim.app_fusion(player, 0, 1, 2),
                _ => sim
                    .app_fusion_by_effect(player, AppFuseSource::Hand(0), 1, 2, 0)
                    .map(|applied| assert!(!applied)),
            };
            assert!(
                result.is_ok(),
                "publicly invalid request must not stop on hidden information: {result:?}"
            );
            assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
        }
    }
}
