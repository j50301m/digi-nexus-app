use crate::*;

fn inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|c| (*c).into()).collect())
}
fn board(memory: i32) -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = memory;
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec!["ST1-03".into(); 10];
        p.security = vec!["ST1-03".into(); 5];
    }
    g
}
fn restore(engine: &Engine<'_>) -> Continuation {
    serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap()).unwrap()
}
fn default_answer(d: &Decision) -> Answer {
    match d.kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
        DecisionKind::ChooseCards { min, .. } => Answer::Indices((0..usize::from(*min)).collect()),
        DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
        DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![]),
        kind => panic!("unexpected decision: {kind:?}"),
    }
}

#[test]
fn zeig_permission_belongs_to_blitz_declaration_and_survives_restore() {
    let reg = card_registry();
    for memory in [1, 2, 5] {
        let mut g = board(memory);
        g.players[0].battle = vec![inst(1, &["BT5-017"])];
        g.players[0].hand = vec!["BT5-019".into()];
        g.players[1].battle = vec![inst(10, &["ST1-09"])];
        let mut e = Engine::new(g, &reg);
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut offered = false;
        for _ in 0..20 {
            let Some(d) = e.decision() else { break };
            let answer = match d.kind.selection_kind() {
                DecisionKind::ChooseMode { target_iids, .. } => {
                    assert_eq!(memory, 1);
                    offered = true;
                    let index = target_iids
                        .iter()
                        .position(|i| *i == Some(10))
                        .expect("active target allowed only by Blitz");
                    Answer::Number(index as i32)
                }
                _ => default_answer(d),
            };
            e = Engine::restore(restore(&e), &reg);
            e.answer_choice(answer);
        }
        assert!(e.decision().is_none());
        assert_eq!(offered, memory == 1);
        if offered {
            assert!(e.committed().players[1].trash.iter().any(|c| c == "ST1-09"));
            assert!(e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::AttackDeclared {
                    by_blitz: true,
                    switched: false,
                    ..
                }
            )));
            assert_eq!(e.committed().turn, 1);
        } else {
            assert_eq!(e.committed().memory, memory - 2);
            let action = Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            };
            assert!(
                !legal_actions(e.committed(), &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            e.act(action);
            assert!(!e.refusals().is_empty());
            assert!(!e.committed().players[0].battle[0].suspended);
        }
    }
}

#[test]
fn keyword_possession_keeps_security_bonus_without_granting_an_attack_window() {
    let reg = card_registry();
    let mut g = board(5);
    g.players[0].battle = vec![inst(1, &["BT5-014", "BT5-017", "BT5-019"])];
    g.players[1].battle = vec![inst(10, &["ST1-09"])];
    let view = player_view(&g, 0, &reg).expect("board query settles");
    assert!(
        !view.players[0].battle[0]
            .modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::Restrict(s) if s == "AttackUnsuspended"))
    );
    let mut e = Engine::new(g.clone(), &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player
        }),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].security.len(), 3);
    g.memory = -1;
    assert!(
        !legal_actions(&g, &reg)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::Attack { .. }))
    );
    let mut e = Engine::new(g, &reg);
    e.act(Action::Pass);
    assert_eq!(e.committed().turn, 1);
}

#[test]
fn unsuspending_during_blitz_does_not_offer_another_main_attack() {
    let reg = card_registry();
    let mut g = board(3);
    g.players[0].battle = vec![inst(1, &["BT5-017"])];
    g.players[0].hand = vec!["BT5-086".into()];
    let mut e = Engine::new(g, &reg);
    e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    let mut offers = 0;
    for _ in 0..15 {
        let Some(d) = e.decision() else { break };
        let answer = match d.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(
                options
                    .iter()
                    .position(|o| o.effect_ref.as_ref().is_some_and(|r| r.id == "main-1"))
                    .unwrap_or(options.len()) as i32,
            ),
            DecisionKind::ChooseMode { labels, .. } => {
                offers += 1;
                Answer::Number(labels.iter().position(|l| l.en == "player").unwrap() as i32)
            }
            _ => default_answer(d),
        };
        e = Engine::restore(restore(&e), &reg);
        e.answer_choice(answer);
    }
    assert_eq!(offers, 1);
    assert!(e.decision().is_none());
    assert_eq!(e.committed().turn, 1);
    assert!(!e.committed().players[0].battle[0].suspended);
    assert_eq!(e.committed().players[1].security.len(), 4);
}

#[test]
fn raid_memory_return_does_not_cancel_an_already_declared_blitz() {
    let reg = card_registry();
    let mut g = board(3);
    g.players[0].battle = vec![inst(1, &["ST1-09"]), inst(2, &["ST1-12"])];
    g.players[0].hand = vec!["BT11-017".into()];
    g.players[1].battle = vec![inst(10, &["ST1-07"])];
    let mut e = Engine::new(g, &reg);
    e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    let mut declared = false;
    for _ in 0..15 {
        let Some(d) = e.decision() else { break };
        let answer = match d.kind.selection_kind() {
            DecisionKind::ChooseMode { labels, .. } => {
                declared = true;
                Answer::Number(labels.iter().position(|l| l.en == "player").unwrap() as i32)
            }
            DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                Answer::Iids(vec![10])
            }
            _ => default_answer(d),
        };
        e = Engine::restore(restore(&e), &reg);
        e.answer_choice(answer);
    }
    assert!(declared);
    assert!(e.decision().is_none());
    assert_eq!(e.committed().turn, 0);
    assert_eq!(e.committed().memory, 0);
    assert!(e.committed().players[1].trash.iter().any(|c| c == "ST1-07"));
}

#[test]
fn ordinary_effect_attack_does_not_borrow_the_blitz_permission() {
    let reg = card_registry();
    let mut g = board(10);
    g.players[0].battle = vec![inst(1, &["BT5-017", "BT5-019"]), inst(2, &["ST4-14"])];
    g.players[0].hand = vec!["BT11-104".into()];
    g.players[1].battle = vec![
        inst(10, &["ST1-09"]),
        inst(11, &["ST1-03"]).with_suspended(true),
    ];
    let mut e = Engine::new(g, &reg);
    e.act(Action::UseOption {
        player: 0,
        hand_idx: 0,
    });
    let mut picked_target = false;
    for _ in 0..12 {
        let Some(d) = e.decision() else { break };
        let answer = match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                Answer::Iids(vec![1])
            }
            DecisionKind::ChooseDigimon { options, .. } => {
                assert!(!options.contains(&10));
                assert!(options.contains(&11));
                picked_target = true;
                Answer::Iids(vec![11])
            }
            _ => default_answer(d),
        };
        e = Engine::restore(restore(&e), &reg);
        e.answer_choice(answer);
    }
    assert!(picked_target);
    assert!(e.decision().is_none());
    assert!(e.events().iter().any(|ev| matches!(
        ev,
        ClientEvent::AttackDeclared {
            by_blitz: false,
            switched: false,
            ..
        }
    )));
    assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    assert!(e.committed().players[1].trash.iter().any(|c| c == "ST1-03"));
}

#[test]
fn dinomon_restriction_wins_over_blitz_and_declining_finishes_the_turn() {
    let reg = card_registry();
    let mut g = board(1);
    g.players[0].battle = vec![inst(1, &["BT5-017"])];
    g.players[0].hand = vec!["BT5-019".into()];
    g.players[1].battle = vec![
        inst(10, &["ST1-09"]),
        inst(11, &["EX8-016"]).with_suspended(true),
    ];
    let mut e = Engine::new(g, &reg);
    e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    let mut offered = false;
    for _ in 0..12 {
        let Some(d) = e.decision() else { break };
        let answer = match d.kind.selection_kind() {
            DecisionKind::ChooseMode {
                target_iids,
                labels,
                ..
            } => {
                assert!(!target_iids.contains(&Some(10)));
                assert!(target_iids.contains(&Some(11)));
                assert!(!labels.iter().any(|l| l.en == "player"));
                offered = true;
                Answer::Number(0)
            }
            _ => default_answer(d),
        };
        e = Engine::restore(restore(&e), &reg);
        e.answer_choice(answer);
    }
    assert!(offered);
    assert!(e.decision().is_none());
    assert_eq!(e.committed().turn, 1);
    assert!(!e.committed().players[0].battle[0].suspended);
    assert!(
        !e.events()
            .iter()
            .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
    );
}

#[test]
fn copied_blitz_keeps_its_processing_and_possession() {
    let reg = card_registry();
    let mut g = board(1);
    g.players[0].battle = vec![inst(1, &["BT5-014", "BT8-013"])];
    g.players[0].hand = vec!["BT10-011".into()];
    let mut e = Engine::new(g, &reg);
    e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    let mut offered = false;
    for _ in 0..12 {
        let Some(d) = e.decision() else { break };
        let answer = match d.kind.selection_kind() {
            DecisionKind::ChooseMode { .. } if d.prompt.intent == PickIntent::DigivolveCost => {
                Answer::Number(0)
            }
            DecisionKind::ChooseMode { labels, .. } => {
                offered = true;
                Answer::Number(labels.iter().position(|l| l.en == "player").unwrap() as i32)
            }
            _ => default_answer(d),
        };
        e = Engine::restore(restore(&e), &reg);
        e.answer_choice(answer);
    }
    assert!(offered);
    assert!(e.decision().is_none());
    assert_eq!(e.committed().players[1].security.len(), 3);
    assert_eq!(e.committed().turn, 1);
}
