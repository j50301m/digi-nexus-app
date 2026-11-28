//! Whole-card controls for simultaneous and derived trigger windows.
use crate::*;

fn field(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|card| (*card).into()).collect())
}
fn game() -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 10;
    game.turn_count = 3;
    game.ensure_next_iid(100);
    game.players[0].deck = vec!["BT1-009".into(); 8];
    game.players[1].deck = vec!["BT1-009".into(); 8];
    game
}
fn answer(e: &mut Engine, answer: Answer) -> StepResult {
    let decision = e.decision().cloned().expect("fixture decision");
    let registry = e.registry();
    *e = Engine::restore(
        serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap(),
        registry,
    );
    assert_eq!(e.decision(), Some(&decision));
    let selected = if matches!(answer, Answer::Optional(_)) {
        answer
    } else {
        decision.kind.selected_answer(answer)
    };
    e.resume(selected)
}
fn pending(e: &Engine, card: &str) -> usize {
    pending_count(e, card, 2)
}
fn pending_count(e: &Engine, card: &str, count: usize) -> usize {
    let DecisionKind::ChoosePendingEffect { options } = &e.decision().unwrap().kind else {
        panic!("a shared trigger window is required: {:?}", e.decision());
    };
    assert_eq!(
        options.len(),
        count,
        "all named effects belong to one window"
    );
    options
        .iter()
        .position(|option| {
            option.keyword.is_none()
                && (option.card == card || option.inherited_from.as_deref() == Some(card))
        })
        .unwrap()
}

#[test]
fn baihumon_security_play_draws_before_the_waiting_dynasmon_recovers() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["BT1-009"])];
    g.players[1].battle = vec![field(9, &["EX5-053"]), field(10, &["BT6-044"])];
    g.players[1].breeding = vec![field(11, &["BT3-006"])];
    g.players[1].security = vec!["EX5-038".into()];
    g.players[1].deck = vec!["ST1-04".into(), "ST1-03".into(), "BT1-009".into()];
    let mut e = Engine::new(g, &registry);
    let action = Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    };
    assert!(
        legal_actions(e.committed(), &registry)
            .expect("board query settles")
            .contains(&action)
    );
    assert_eq!(e.act(action), StepResult::AwaitDecision);
    let baihu = pending(&e, "EX5-053");
    assert_eq!(
        answer(&mut e, Answer::Number(baihu as i32)),
        StepResult::Idle
    );
    assert_eq!(e.committed().players[1].hand.len(), 1);
    assert_eq!(e.committed().players[1].security[0].card, "ST1-03");
    assert_eq!(e.committed().players[1].hand[0], "BT1-009");
    assert!(
        e.committed().players[1]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|c| c == "EX5-038"))
    );
    assert!(e.committed().players[1].trash.is_empty());
}

#[test]
fn overclock_familiar_deletion_and_cendrillmon_attack_share_the_official_window() {
    let registry = Registry::new(cards::all_cards());
    for token_first in [false, true] {
        let mut g = game();
        g.players[0].battle = vec![field(1, &["EX7-030"]), field(2, &["ST19-Familiar"])];
        g.players[1].battle = vec![field(9, &["BT1-057"])];
        g.players[1].security = vec!["BT1-009".into()];
        let mut e = Engine::new(g, &registry);
        assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
        assert!(
            matches!(e.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &vec![2])
        );
        assert_eq!(
            answer(&mut e, Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        let first = pending(
            &e,
            if token_first {
                "ST19-Familiar"
            } else {
                "EX7-030"
            },
        );
        assert_eq!(
            answer(&mut e, Answer::Number(first as i32)),
            StepResult::AwaitDecision
        );
        assert!(!matches!(
            answer(&mut e, Answer::Iids(vec![9])),
            StepResult::Failed(_)
        ));
        if token_first {
            assert_eq!(effective_dp(e.game(), &registry, 9), 3000);
            assert!(
                e.decision().is_some(),
                "the attack effect still chooses its target"
            );
            answer(&mut e, Answer::Iids(vec![9]));
        }
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 9));
        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 2));
    }
}

#[test]
fn arukenimon_play_and_deletion_share_a_window_and_allow_both_outcomes() {
    let registry = Registry::new(cards::all_cards());
    for egg_first in [false, true] {
        let mut g = game();
        g.players[0].battle = vec![field(1, &["BT3-006", "BT3-086"])];
        g.players[0].trash = vec!["BT2-075".into(); 4];
        g.players[0].hand = vec!["BT8-083".into(), "BT2-075".into()];
        g.players[1].battle = vec![field(9, &["BT1-009"])];
        g.players[1].security = vec!["BT1-009".into()];
        let mut e = Engine::new(g, &registry);
        let action = Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            legal_actions(e.committed(), &registry)
                .expect("board query settles")
                .contains(&action)
        );
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        assert_eq!(
            answer(&mut e, Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut e, Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let first = pending(&e, if egg_first { "BT3-006" } else { "BT8-083" });
        assert_eq!(
            answer(&mut e, Answer::Number(first as i32)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut e, Answer::Indices(vec![0])),
            if egg_first {
                StepResult::AwaitDecision
            } else {
                StepResult::Idle
            }
        );
        if egg_first {
            assert_eq!(answer(&mut e, Answer::Iids(vec![9])), StepResult::Idle);
        }
        assert_eq!(
            e.committed().players[1].security.len(),
            usize::from(!egg_first)
        );
        assert_eq!(
            e.committed().players[1].battle.len(),
            usize::from(!egg_first)
        );
        assert_eq!(e.committed().players[0].hand[0], "BT1-009");
        assert_eq!(e.committed().memory, 7);
    }
}

fn source<'a>(e: &'a Engine<'_>) -> &'a str {
    e.decision().unwrap().prompt.source.as_deref().unwrap()
}

#[test]
fn sheepmon_ends_a_raid_before_counter_or_battle() {
    let registry = Registry::new(cards::all_cards());
    for counter in [false, true] {
        let mut g = game();
        g.players[0].battle = vec![field(1, &["BT11-017"])];
        g.players[1].battle = vec![field(9, &["BT16-032"])];
        g.players[1].security = vec!["BT1-009".into()];
        if counter {
            g.players[1].hand = vec!["BT14-037".into()];
        }
        let mut e = Engine::new(g, &registry);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut e, Answer::Iids(vec![9])),
            StepResult::AwaitDecision
        );
        assert_eq!(source(&e), "BT16-032");
        assert_eq!(answer(&mut e, Answer::Bool(true)), StepResult::Idle);
        assert!(e.committed().current_attack().is_none());
        assert_eq!(
            e.committed().players[1].battle[0].stack_top().unwrap(),
            "BT16-032"
        );
        assert!(e.committed().players[1].trash.is_empty());
        assert_eq!(e.committed().players[1].security.len(), 1);
        assert_eq!(e.committed().players[1].hand.len(), usize::from(counter));
    }
}

#[test]
fn angewomons_placed_option_derives_before_the_waiting_tsunomon_draw() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["ST3-07"]), field(2, &["EX4-003", "BT2-055"])];
    g.players[0].hand = vec!["EX3-034".into(), "EX3-069".into()];
    g.players[1].battle = vec![field(9, &["ST1-07"])];
    let mut e = Engine::new(g, &registry);
    assert_eq!(
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1
        }),
        StepResult::AwaitDecision
    );
    let choice = pending(&e, "EX3-034");
    assert_eq!(
        answer(&mut e, Answer::Number(choice as i32)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        answer(&mut e, Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        answer(&mut e, Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        source(&e),
        "EX3-034",
        "the placement derives before the older draw"
    );
    assert!(matches!(
        e.decision().unwrap().kind.selection_kind(),
        DecisionKind::ChooseDigimon { .. }
    ));
    assert_eq!(answer(&mut e, Answer::Iids(vec![9])), StepResult::Idle);
    assert_eq!(effective_dp(e.committed(), &registry, 9), 1000);
    assert_eq!(
        e.committed().players[0].hand.len(),
        2,
        "only evolution and Tsunomon draw; Q3411"
    );
    assert!(
        e.committed().players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|card| card == "EX3-069"))
    );
}

#[test]
fn effect_digixros_material_leave_and_on_play_share_the_derived_window() {
    let registry = Registry::new(cards::all_cards());
    for yuu_first in [false, true] {
        let mut g = game();
        g.players[0].battle = vec![field(1, &["BT10-082", "BT19-010"]), field(2, &["BT10-093"])];
        g.players[0].hand = vec!["BT10-015".into(), "BT10-082".into()];
        g.players[0].trash = vec!["BT10-111".into(), "BT10-009".into()];
        let mut e = Engine::new(g, &registry);
        assert_eq!(
            e.act(Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: vec![crate::XrosMaterialData::Hand(1)]
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(source(&e), "BT10-015");
        assert_eq!(
            answer(&mut e, Answer::Optional(None)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            answer(&mut e, Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseMaterials { locations, .. } =
            e.decision().unwrap().kind.selection_kind()
        else {
            panic!(
                "effect play must offer DigiXros materials: {:?}",
                e.decision()
            );
        };
        let material = locations
            .iter()
            .position(|location| location.as_ref().is_some_and(|location| location.iid == 1))
            .unwrap();
        assert_eq!(
            answer(&mut e, Answer::Indices(vec![material])),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(e.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseMaterials { options, .. } if options == &vec!["BT10-082".to_owned(), "BT10-093".to_owned()]),
            "the leaving X4 chooses its source and destination: {:?}",
            e.decision()
        );
        assert_eq!(
            answer(&mut e, Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        let first = pending(&e, if yuu_first { "BT10-093" } else { "BT10-111" });
        let step = answer(&mut e, Answer::Number(first as i32));
        assert_eq!(step, StepResult::AwaitDecision);
        assert_eq!(source(&e), "BT10-111");
        assert_eq!(answer(&mut e, Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(e.committed().memory, 2);
        assert_eq!(e.committed().players[0].hand.len(), 2);
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack_bottom()
                .unwrap(),
            "BT10-082"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|card| card == "BT10-111"))
        );
    }
}

#[test]
fn king_devices_trash_placement_derives_before_the_waiting_shoto_effect() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![
        field(1, &["BT19-062"]),
        field(2, &["BT19-098"]).with_effect_placement(),
        field(3, &["BT23-053"]),
        field(4, &["ST18-14"]),
    ];
    g.players[0].hand = vec!["BT19-062".into()];
    g.players[0].trash = vec!["BT19-093".into()];
    g.players[1].battle = vec![field(9, &["ST1-07"])];
    g.players[1].battle[0].suspended = true;
    g.players[1].security = vec!["BT1-009".into()];
    let mut e = Engine::new(g, &registry);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9)
        }),
        StepResult::AwaitDecision
    );
    let choice = pending(&e, "BT19-062");
    assert_eq!(
        answer(&mut e, Answer::Number(choice as i32)),
        StepResult::AwaitDecision
    );
    assert_eq!(source(&e), "BT19-062");
    assert_eq!(
        answer(&mut e, Answer::Iids(vec![2])),
        StepResult::AwaitDecision
    );
    assert_eq!(source(&e), "BT19-098");
    assert_eq!(
        answer(&mut e, Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        source(&e),
        "BT23-053",
        "the trash placement derives ahead of the older Shoto effect"
    );
    assert_eq!(
        answer(&mut e, Answer::Optional(None)),
        StepResult::AwaitDecision
    );
    assert_eq!(source(&e), "ST18-14");
    assert_eq!(answer(&mut e, Answer::Optional(None)), StepResult::Idle);
    assert_eq!(e.committed().players[0].hand.len(), 1);
    assert!(
        e.committed().players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|card| card == "BT19-093"))
    );
    assert_eq!(e.committed().players[1].trash.len(), 1);
}

#[test]
fn shoto_switch_triggers_tai_before_omnimon_can_end_the_attack() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![
        field(1, &["ST1-03"]),
        field(2, &["ST18-14"]),
        field(3, &["ST15-14"]),
    ];
    g.players[1].battle = vec![
        field(9, &["ST1-07"]),
        field(10, &["ST1-03", "ST1-07", "BT5-111"]),
    ];
    g.players[1].battle[0].suspended = true;
    g.players[1].security = vec!["BT1-009".into()];
    let mut e = Engine::new(g, &registry);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9)
        }),
        StepResult::AwaitDecision
    );
    assert_eq!(source(&e), "ST18-14");
    assert_eq!(
        answer(&mut e, Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert_eq!(answer(&mut e, Answer::Number(1)), StepResult::AwaitDecision);
    assert_eq!(
        source(&e),
        "ST15-14",
        "the target change derives ahead of the older opponent attack effect"
    );
    assert_eq!(
        answer(&mut e, Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        answer(&mut e, Answer::Iids(vec![1])),
        StepResult::AwaitDecision
    );
    assert_eq!(source(&e), "BT5-111");
    assert_eq!(
        answer(&mut e, Answer::Indices(vec![0, 1])),
        StepResult::Idle
    );
    assert!(e.committed().players[0].battle[2].suspended);
    assert_eq!(e.committed().players[0].hand.len(), 1);
    assert_eq!(effective_dp(e.committed(), &registry, 1), 4000);
    assert_eq!(e.committed().players[1].trash.len(), 2);
    assert_eq!(e.committed().players[1].security.len(), 1);
    let tai = e.events().iter().position(|event| matches!(event, ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some("ST15-14"))).unwrap();
    let omni = e.events().iter().position(|event| matches!(event, ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some("BT5-111"))).unwrap();
    assert!(tai < omni);
    assert!(e.committed().current_attack().is_none());
}

#[test]
fn shoto_and_cherrymon_returning_to_the_declared_target_still_trigger_each_switch() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![
        field(1, &["ST1-03"]),
        field(2, &["ST18-14"]),
        field(3, &["ST15-14"]),
    ];
    g.players[1].battle = vec![field(9, &["ST1-07"]), field(10, &["BT10-052"])];
    g.players[1].battle[0].suspended = true;
    g.players[1].security = vec!["BT1-009".into()];
    let mut e = Engine::new(g, &registry);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9)
        }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        answer(&mut e, Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert_eq!(answer(&mut e, Answer::Number(1)), StepResult::AwaitDecision);
    assert_eq!(source(&e), "ST15-14");
    assert_eq!(
        answer(&mut e, Answer::Optional(None)),
        StepResult::AwaitDecision
    );
    assert_eq!(source(&e), "BT10-052");
    assert_eq!(
        answer(&mut e, Answer::Iids(vec![9])),
        StepResult::AwaitDecision
    );
    assert_eq!(
        source(&e),
        "ST15-14",
        "declining the first switch does not erase the second trigger"
    );
    assert_eq!(
        answer(&mut e, Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert_eq!(answer(&mut e, Answer::Iids(vec![1])), StepResult::Idle);
    assert_eq!(e.committed().players[0].hand.len(), 1);
    let targets: Vec<_> = e
        .events()
        .iter()
        .filter_map(|event| match event {
            ClientEvent::AttackDeclared {
                target, switched, ..
            } => Some((target.as_ref().and_then(|t| t.iid), *switched)),
            _ => None,
        })
        .collect();
    assert_eq!(
        targets,
        vec![(Some(9), false), (None, true), (Some(9), true)]
    );
}

#[test]
fn ciels_evolution_and_alices_deletion_offer_both_children_in_one_window() {
    let registry = Registry::new(cards::all_cards());
    for egg_first in [false, true] {
        let mut g = game();
        g.players[0].battle = vec![
            field(1, &["ST1-09"]),
            field(2, &["BT3-006", "ST6-03"]),
            field(3, &["EX2-064"]),
        ];
        g.players[0].hand = vec!["BT10-085".into(), "BT12-018".into()];
        g.players[1].battle = vec![field(9, &["ST1-03"])];
        g.players[1].security = vec!["BT1-009".into()];
        let mut e = Engine::new(g, &registry);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(source(&e), "BT10-085");
        assert_eq!(
            answer(&mut e, Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(source(&e), "EX2-064");
        assert_eq!(
            answer(&mut e, Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } = &e.decision().unwrap().kind else {
            panic!(
                "the body must complete before its children resolve: {:?}",
                e.decision()
            );
        };
        assert_eq!(
            options.len(),
            3,
            "Gallantmon, DemiMeramon and Ciel share the unfinished body"
        );
        let first = options
            .iter()
            .position(|option| {
                if egg_first {
                    option.inherited_from.as_deref() == Some("BT3-006")
                } else {
                    option.card == "BT12-018"
                }
            })
            .unwrap();
        assert_eq!(
            answer(&mut e, Answer::Number(first as i32)),
            StepResult::AwaitDecision
        );
        if egg_first {
            assert_eq!(
                answer(&mut e, Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            let gallant = pending(&e, "BT12-018");
            assert_eq!(
                answer(&mut e, Answer::Number(gallant as i32)),
                StepResult::AwaitDecision
            );
            assert_eq!(answer(&mut e, Answer::Iids(vec![9])), StepResult::Idle);
        } else {
            assert_eq!(
                answer(&mut e, Answer::Iids(vec![9])),
                StepResult::AwaitDecision
            );
            let egg = pending(&e, "BT3-006");
            assert_eq!(
                answer(&mut e, Answer::Number(egg as i32)),
                StepResult::AwaitDecision
            );
            assert_eq!(answer(&mut e, Answer::Indices(vec![0])), StepResult::Idle);
        }
        assert_eq!(e.committed().players[0].battle.len(), 3);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("BT12-018")
        );
        assert_eq!(e.committed().players[0].hand.len(), 1);
        assert_eq!(e.committed().memory, 6);
        assert!(e.committed().players[1].battle.is_empty());
    }
}

#[test]
fn opposing_tai_switch_trigger_precedes_the_turn_players_waiting_attack_effect() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["BT12-018"]), field(2, &["ST18-14"])];
    g.players[1].battle = vec![field(9, &["ST1-07"]), field(10, &["ST15-14"])];
    g.players[1].battle[0].suspended = true;
    g.players[1].security = vec!["BT1-009".into()];
    let mut e = Engine::new(g, &registry);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9)
        }),
        StepResult::AwaitDecision
    );
    let shoto = pending_count(&e, "ST18-14", 3);
    assert_eq!(
        answer(&mut e, Answer::Number(shoto as i32)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        answer(&mut e, Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert_eq!(e.decision().unwrap().chooser, 1);
    assert_eq!(
        source(&e),
        "ST15-14",
        "a derived opponent trigger precedes the turn player's older effect (§15-4-5-3)"
    );
    assert_eq!(
        answer(&mut e, Answer::Bool(true)),
        StepResult::AwaitDecision
    );
    assert_eq!(
        answer(&mut e, Answer::Iids(vec![9])),
        StepResult::AwaitDecision
    );
    let gallant = pending(&e, "BT12-018");
    assert_eq!(
        answer(&mut e, Answer::Number(gallant as i32)),
        StepResult::AwaitDecision
    );
    assert_eq!(source(&e), "BT12-018");
    assert_eq!(e.game().players[1].hand.len(), 1);
    assert_eq!(answer(&mut e, Answer::Iids(vec![9])), StepResult::Idle);
    assert_eq!(e.committed().players[1].hand.len(), 1);
    assert_eq!(e.committed().players[1].security.len(), 0);
}
