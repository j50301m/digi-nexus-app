//! Whole-card EX13 acceptance and explicitly synthetic source-boundary controls.
use super::{BoxIdx, EffectSource, Sim};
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
fn answer_all(e: &mut Engine, mut choose: impl FnMut(&Decision) -> Answer) {
    for _ in 0..40 {
        let Some(d) = e.decision().cloned() else {
            return;
        };
        let selected = match choose(&d) {
            answer @ Answer::Optional(_) => answer,
            answer => d.kind.selected_answer(answer),
        };
        *e = Engine::restore(
            serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap(),
            e.registry(),
        );
        assert!(!matches!(e.resume(selected), StepResult::Failed(_)));
    }
    panic!("unfinished fixture");
}
fn default_answer(d: &Decision) -> Answer {
    match d.kind.selection_kind() {
        DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
        DecisionKind::ChooseMode { labels, .. } => {
            Answer::Number(if labels.iter().any(|l| l.en == "move") {
                1
            } else {
                0
            })
        }
        DecisionKind::ChooseDigimon { options, .. } => Answer::Iids(vec![options[0]]),
        DecisionKind::ChooseCards { options, .. } => {
            Answer::Indices(vec![0; usize::from(!options.is_empty())])
        }
        DecisionKind::Confirm | DecisionKind::YesNo => Answer::Bool(true),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn whole_ex2_011_bulk_decline_still_asks_for_the_required_sum_targets() {
    let registry = Registry::new(cards::all_cards());
    for chosen in [vec![11], vec![9, 10]] {
        let mut g = game();
        g.players[0].battle = vec![field(1, &["EX2-001", "EX2-011"])];
        g.players[1].battle = vec![
            field(9, &["ST1-03"]),
            field(10, &["ST1-04"]),
            field(11, &["BT1-057"]),
        ];
        g.players[1].security = vec!["BT1-009".into(); 2];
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
        let DecisionKind::ChoosePendingEffect { options } = &e.decision().unwrap().kind else {
            panic!("the two attack effects must await their order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(e.resume(Answer::Number(3)), StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } = &e.decision().unwrap().kind else {
            panic!("bulk decline must still ask the mandatory effect order");
        };
        let top = options
            .iter()
            .position(|option| option.inherited_from.is_none())
            .unwrap();
        assert_eq!(
            e.resume(Answer::Number(top as i32)),
            StepResult::AwaitDecision
        );
        let d = e.decision().cloned().unwrap();
        assert!(matches!(
            &d.kind,
            DecisionKind::ChooseDigimonSumCapped { options, values, dp_cap: 6000, .. }
                if options == &vec![9, 10, 11] && values == &vec![2000, 4000, 6000]
        ));
        e = Engine::restore(
            serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap(),
            &registry,
        );
        assert_eq!(e.resume(Answer::Iids(vec![])), StepResult::AwaitDecision);
        assert_eq!(e.decision(), Some(&d));
        e.resume(Answer::Iids(chosen.clone()));
        answer_all(&mut e, default_answer);
        let survivors: Vec<_> = e.committed().players[1]
            .battle
            .iter()
            .map(|card| card.iid)
            .collect();
        assert_eq!(
            survivors,
            [9, 10, 11]
                .into_iter()
                .filter(|iid| !chosen.contains(iid))
                .collect::<Vec<_>>()
        );
        assert_eq!(e.committed().players[0].hand.len(), 1);
    }
}

#[test]
fn whole_sum_caps_reject_empty_answers_on_dp_cost_and_level_axes() {
    let registry = Registry::new(cards::all_cards());
    for card in ["BT9-094", "BT8-105", "BT17-051"] {
        let mut g = game();
        g.players[0].battle = vec![field(1, &["BT17-010"]), field(2, &["BT14-068"])];
        g.players[0].hand = vec![card.into()];
        g.players[1].battle = vec![field(9, &["BT1-057"]), field(10, &["BT1-073"])];
        let mut e = Engine::new(g, &registry);
        let action = if card == "BT17-051" {
            Action::PlayFromHand { player: 0, idx: 0 }
        } else {
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            }
        };
        assert!(
            legal_actions(e.committed(), &registry)
                .expect("board query settles")
                .contains(&action)
        );
        e.act(action);
        for _ in 0..10 {
            let d = e.decision().cloned().expect("sum decision is reached");
            if matches!(d.kind, DecisionKind::ChooseDigimonSumCapped { .. }) {
                break;
            }
            e.resume(d.kind.selected_answer(default_answer(&d)));
        }
        let d = e.decision().cloned().expect("sum decision");
        assert!(matches!(
            d.kind,
            DecisionKind::ChooseDigimonSumCapped { .. }
        ));
        e = Engine::restore(
            serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap(),
            &registry,
        );
        assert_eq!(
            e.resume(Answer::Iids(vec![])),
            StepResult::AwaitDecision,
            "{card}"
        );
        assert_eq!(e.decision(), Some(&d));
        assert_eq!(e.committed().players[1].battle.len(), 2);
        let selected = if card == "BT17-051" { 10 } else { 9 };
        e.resume(Answer::Iids(vec![selected]));
        answer_all(&mut e, default_answer);
        assert_eq!(
            e.committed().players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![if selected == 9 { 10 } else { 9 }]
        );
    }
}

#[test]
fn whole_sum_cap_without_a_feasible_target_continues_without_a_window() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["BT17-010"])];
    g.players[0].hand = vec!["BT9-094".into()];
    g.players[1].battle = vec![field(9, &["EX2-012"])];
    let mut e = Engine::new(g, &registry);
    e.act(Action::UseOption {
        player: 0,
        hand_idx: 0,
    });
    answer_all(&mut e, |d| {
        assert!(!matches!(
            d.kind.selection_kind(),
            DecisionKind::ChooseDigimonSumCapped { .. }
        ));
        default_answer(d)
    });
    assert_eq!(e.committed().players[1].battle.len(), 1);
    assert_eq!(e.committed().memory, 4);
}

#[test]
fn whole_bt9_014_can_decline_its_optional_sum_deletion() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["BT17-013"])];
    g.players[0].hand = vec!["BT9-014".into()];
    g.players[1].battle = vec![field(9, &["BT1-057"]), field(10, &["BT1-073"])];
    let mut e = Engine::new(g, &registry);
    let action = Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    };
    assert!(
        legal_actions(e.committed(), &registry)
            .expect("board query settles")
            .contains(&action)
    );
    e.act(action);
    let mut saw_optional = false;
    answer_all(&mut e, |d| match d.kind.selection_kind() {
        DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![9, 10]),
        DecisionKind::ChooseDigimonSumCapped { .. } => {
            assert!(matches!(d.kind, DecisionKind::Optional { .. }));
            saw_optional = true;
            Answer::Optional(None)
        }
        _ => default_answer(d),
    });
    assert!(saw_optional);
    assert_eq!(e.committed().players[1].battle.len(), 2);
    assert!(
        e.committed().players[1]
            .battle
            .iter()
            .all(|i| !i.installed().is_empty())
    );
}

#[test]
fn whole_bt15_089_checks_the_final_cap_after_security_reduction_and_bonus() {
    let registry = Registry::new(cards::all_cards());
    for (security, global, deleted) in [(8, false, false), (8, true, true), (9, true, false)] {
        let mut g = game();
        g.players[0].battle = vec![field(1, &["BT1-085"])];
        if global {
            g.players[0].battle.push(field(2, &["EX2-011"]));
        }
        g.players[0].hand = vec!["BT15-089".into()];
        g.players[1].security = vec!["BT1-009".into(); security];
        g.players[1].battle = vec![field(9, &["EX13-007"])];
        let mut e = Engine::new(g, &registry);
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            legal_actions(e.committed(), &registry)
                .expect("board query settles")
                .contains(&action)
        );
        e.act(action);
        answer_all(&mut e, default_answer);
        assert_eq!(e.committed().players[1].battle.is_empty(), deleted);
    }
}

#[test]
fn whole_bt17_013_must_delete_the_target_in_its_increased_cap() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["EX13-007", "EX13-010"])];
    g.players[0].hand = vec!["BT17-013".into()];
    g.players[1].battle = vec![field(9, &["BT1-021"])];
    let mut e = Engine::new(g, &registry);
    let action = Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    };
    assert!(
        legal_actions(e.committed(), &registry)
            .expect("board query settles")
            .contains(&action)
    );
    e.act(action);
    answer_all(&mut e, default_answer);
    assert!(e.committed().players[1].battle.is_empty());
    assert!(!has_keyword(
        e.committed(),
        &registry,
        1,
        Property::SecurityAttack(1)
    ));
}

#[test]
fn whole_bt12_017_increases_only_its_written_numeric_branch() {
    let registry = Registry::new(cards::all_cards());
    for red_tamer in [false, true] {
        let mut g = game();
        let mut stack = vec!["EX13-007", "EX13-010", "BT1-021"];
        if red_tamer {
            stack.insert(0, "BT1-085");
        }
        g.players[0].battle = vec![field(1, &stack)];
        g.players[0].hand = vec!["BT12-017".into()];
        g.players[1].battle = vec![field(9, &[if red_tamer { "EX2-012" } else { "BT1-021" }])];
        let mut e = Engine::new(g, &registry);
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            legal_actions(e.committed(), &registry)
                .expect("board query settles")
                .contains(&action)
        );
        e.act(action);
        answer_all(&mut e, default_answer);
        assert_eq!(
            e.committed().players[1].battle.len(),
            usize::from(red_tamer)
        );
    }
}

#[test]
fn whole_bt17_018_sum_cap_receives_the_inherited_local_increases() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["EX13-007", "EX13-010", "BT1-021", "BT19-015"])];
    g.players[0].hand = vec!["BT17-018".into()];
    g.players[1].battle = vec![field(9, &["EX2-012"]), field(10, &["BT1-057"])];
    let mut e = Engine::new(g, &registry);
    let action = Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    };
    assert!(
        legal_actions(e.committed(), &registry)
            .expect("board query settles")
            .contains(&action)
    );
    e.act(action);
    let mut saw = false;
    answer_all(&mut e, |d| match d.kind.selection_kind() {
        DecisionKind::ChooseDigimonSumCapped { dp_cap, .. } => {
            assert_eq!(*dp_cap, 19000);
            saw = true;
            Answer::Iids(vec![9, 10])
        }
        _ => default_answer(d),
    });
    assert!(saw);
    assert!(e.committed().players[1].battle.is_empty());
}

#[test]
fn whole_ex4_012_stacks_the_written_base_scaling_and_local_increase() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["EX13-007", "EX13-010", "BT1-021"])];
    g.players[0].hand = vec!["EX4-012".into()];
    g.players[1].battle = vec![field(9, &["EX2-012"]), field(10, &["BT1-027"])];
    let mut e = Engine::new(g, &registry);
    let action = Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    };
    assert!(
        legal_actions(e.committed(), &registry)
            .expect("board query settles")
            .contains(&action)
    );
    e.act(action);
    let mut saw = false;
    answer_all(&mut e, |d| match d.kind.selection_kind() {
        DecisionKind::ChooseDigimon { options, .. } => {
            assert_eq!(options, &vec![9, 10]);
            saw = true;
            Answer::Iids(vec![9])
        }
        _ => default_answer(d),
    });
    assert!(saw);
    assert_eq!(
        e.committed().players[1]
            .battle
            .iter()
            .map(|i| i.iid)
            .collect::<Vec<_>>(),
        vec![10]
    );
}

#[test]
fn whole_ex5_013_numeric_deletion_condition_can_pay_with_the_increased_cap() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["EX13-007", "EX13-010", "BT1-021"])];
    g.players[0].hand = vec!["EX5-013".into()];
    g.players[1].battle = vec![field(9, &["BT1-021"])];
    let mut e = Engine::new(g, &registry);
    let action = Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    };
    assert!(
        legal_actions(e.committed(), &registry)
            .expect("board query settles")
            .contains(&action)
    );
    e.act(action);
    answer_all(&mut e, default_answer);
    assert!(e.committed().players[1].battle.is_empty());
    assert!(has_keyword(
        e.committed(),
        &registry,
        1,
        Property::SecurityAttack(1)
    ));
}

#[test]
fn whole_ex7_012_memory_condition_keeps_its_printed_dp_threshold() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["EX13-007", "EX13-010"])];
    g.players[0].hand = vec!["EX7-012".into()];
    g.players[1].battle = vec![field(9, &["BT1-021"])];
    let mut e = Engine::new(g, &registry);
    let action = Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    };
    assert!(
        legal_actions(e.committed(), &registry)
            .expect("board query settles")
            .contains(&action)
    );
    e.act(action);
    answer_all(&mut e, default_answer);
    assert_eq!(e.committed().memory, 8);
    assert_eq!(e.committed().players[1].battle.len(), 1);
}

#[test]
fn synthetic_bt12_014_inherited_deletion_stacks_local_and_global_increases() {
    static SAVE_HOST: CardDef = CardDef {
        number: "T557-SAVE-HOST",
        name: "Save host",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        prints_save: true,
        ..CardDef::EMPTY
    };
    let mut all = cards::all_cards();
    all.push(&SAVE_HOST);
    let registry = Registry::new(all);
    let mut g = game();
    g.players[0].battle = vec![
        field(1, &["EX13-007", "EX13-010", "BT12-014", "T557-SAVE-HOST"]),
        field(2, &["BT9-009", "BT17-010"]),
    ];
    g.players[1].security = vec!["BT1-009".into()];
    g.players[1].battle = vec![field(9, &["BT1-021"])];
    let mut e = Engine::new(g, &registry);
    e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    answer_all(&mut e, default_answer);
    assert!(e.committed().players[1].battle.is_empty());
}

#[test]
fn whole_ex13_007_on_play_and_when_moving_pay_then_read_the_new_trash() {
    let registry = Registry::new(cards::all_cards());
    for moving in [false, true] {
        let mut g = game();
        g.players[0].hand = vec!["BT19-015".into()];
        let action = if moving {
            g.phase = Phase::Breeding;
            g.players[0].breeding = vec![field(1, &["BT1-001", "EX13-007"])];
            Action::AdvancePhase
        } else {
            g.players[0].hand.insert(0, "EX13-007".into());
            Action::PlayFromHand { player: 0, idx: 0 }
        };
        let mut e = Engine::new(g, &registry);
        assert!(
            legal_actions(e.committed(), &registry)
                .expect("board query settles")
                .contains(&action)
        );
        e.act(action);
        answer_all(&mut e, default_answer);
        assert_eq!(e.committed().players[0].hand, vec!["BT19-015"]);
        assert!(e.committed().players[0].trash.is_empty());
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.top().map(String::as_str) == Some("EX13-007"))
        );
    }
}
#[test]
fn whole_ex13_007_can_decline_payment_or_decline_recovery_after_payment() {
    let registry = Registry::new(cards::all_cards());
    for pay in [false, true] {
        let mut g = game();
        g.players[0].hand = vec!["EX13-007".into(), "BT19-015".into()];
        let mut e = Engine::new(g, &registry);
        e.act(Action::PlayFromHand { player: 0, idx: 0 });
        answer_all(&mut e, |d| {
            if !pay && matches!(d.kind, DecisionKind::Optional { .. }) {
                return Answer::Optional(None);
            }
            match d.kind.selection_kind() {
                DecisionKind::ChooseCards { min: 0, .. } => Answer::Indices(vec![]),
                _ => default_answer(d),
            }
        });
        assert_eq!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card == "BT19-015"),
            !pay,
            "pay={pay}, hand={:?}, trash={:?}",
            e.committed().players[0].hand,
            e.committed().players[0].trash
        );
        assert_eq!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card == "BT19-015"),
            pay
        );
    }
}
#[test]
fn whole_ex13_007_recovery_accepts_red_tamers_and_rule_names_but_not_other_cards() {
    let registry = Registry::new(cards::all_cards());
    for recover in ["BT1-085", "EX2-012"] {
        let mut g = game();
        g.players[0].hand = vec!["EX13-007".into(), "BT1-009".into()];
        g.players[0].trash = vec![
            "BT1-085".into(),
            "EX2-012".into(),
            "BT1-087".into(),
            "BT1-015".into(),
            "BT9-094".into(),
        ];
        let mut e = Engine::new(g, &registry);
        e.act(Action::PlayFromHand { player: 0, idx: 0 });
        answer_all(&mut e, |d| match d.kind.selection_kind() {
            DecisionKind::ChooseCards {
                options, min: 0, ..
            } => {
                assert_eq!(options, &vec!["BT1-085".to_string(), "EX2-012".to_string()]);
                Answer::Indices(vec![options.iter().position(|n| n == recover).unwrap()])
            }
            _ => default_answer(d),
        });
        assert_eq!(e.committed().players[0].hand, vec![recover]);
    }
}
#[test]
fn whole_ex13_007_without_a_payable_hand_never_returns_a_card() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].hand = vec!["EX13-007".into()];
    g.players[0].trash = vec!["BT19-015".into()];
    let mut e = Engine::new(g, &registry);
    e.act(Action::PlayFromHand { player: 0, idx: 0 });
    answer_all(&mut e, default_answer);
    assert!(e.committed().players[0].hand.is_empty());
    assert_eq!(e.committed().players[0].trash, vec!["BT19-015"]);
}
#[test]
fn whole_ex13_010_moving_and_digivolving_require_the_target_and_skip_fallback_on_deletion() {
    let registry = Registry::new(cards::all_cards());
    for moving in [false, true] {
        let mut g = game();
        g.players[1].battle = vec![field(9, &["BT1-027"]), field(10, &["BT1-057"])];
        let action = if moving {
            g.phase = Phase::Breeding;
            g.players[0].breeding = vec![field(1, &["EX13-007", "EX13-010"])];
            Action::AdvancePhase
        } else {
            g.players[0].battle = vec![field(1, &["EX13-007"])];
            g.players[0].hand = vec!["EX13-010".into()];
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }
        };
        let mut e = Engine::new(g, &registry);
        e.act(action);
        let mut saw = false;
        answer_all(&mut e, |d| match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon {
                options, min, max, ..
            } => {
                assert_eq!((options, min, max), (&vec![9, 10], &1, &1));
                saw = true;
                Answer::Iids(vec![9])
            }
            _ => default_answer(d),
        });
        assert!(saw);
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert_eq!(effective_dp(e.committed(), &registry, 1), 6000);
        assert!(!has_keyword(e.committed(), &registry, 1, Property::Raid));
    }
}
#[test]
fn whole_ex13_010_no_target_gets_raid_and_dp_for_this_turn_only() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["EX13-007"])];
    g.players[0].hand = vec!["EX13-010".into()];
    let mut e = Engine::new(g, &registry);
    e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    answer_all(&mut e, default_answer);
    assert_eq!(effective_dp(e.committed(), &registry, 1), 9000);
    assert!(has_keyword(e.committed(), &registry, 1, Property::Raid));
    e.act(Action::Pass);
    answer_all(&mut e, default_answer);
    assert_eq!(effective_dp(e.committed(), &registry, 1), 6000);
    assert!(!has_keyword(e.committed(), &registry, 1, Property::Raid));
}
#[test]
fn whole_ex13_010_an_evading_real_target_survives_and_enables_fallback() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["EX13-007"])];
    g.players[0].hand = vec!["EX13-010".into()];
    g.players[1].battle = vec![field(9, &["BT14-021"])];
    let mut e = Engine::new(g, &registry);
    e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 1,
    });
    answer_all(&mut e, default_answer);
    assert!(e.committed().players[1].battle[0].suspended);
    assert_eq!(effective_dp(e.committed(), &registry, 1), 9000);
    assert!(has_keyword(e.committed(), &registry, 1, Property::Raid));
}
#[test]
fn whole_local_bonus_cannot_widen_another_digimons_deletion() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(1, &["EX13-007", "BT17-010"]), field(2, &["BT1-009"])];
    g.players[0].hand = vec!["EX13-010".into()];
    g.players[1].battle = vec![field(9, &["BT1-057"])];
    let mut e = Engine::new(g, &registry);
    e.act(Action::Digivolve {
        player: 0,
        hand_idx: 0,
        target: 2,
    });
    answer_all(&mut e, default_answer);
    assert_eq!(e.committed().players[1].battle.len(), 1);
    assert_eq!(effective_dp(e.committed(), &registry, 2), 9000);
}
#[test]
fn whole_option_receives_global_bonus_but_never_the_local_bonus() {
    let registry = Registry::new(cards::all_cards());
    for global in [false, true] {
        let mut g = game();
        g.players[0].battle = vec![field(1, &["EX13-007", "BT17-010"])];
        if global {
            g.players[0].battle.push(field(2, &["BT9-009", "BT17-010"]));
        }
        g.players[0].hand = vec!["BT9-094".into()];
        g.players[1].battle = vec![field(9, &["BT1-057"]), field(10, &["BT1-073"])];
        let mut e = Engine::new(g, &registry);
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        answer_all(&mut e, |d| match d.kind.selection_kind() {
            DecisionKind::ChooseDigimonSumCapped { dp_cap, .. } => {
                assert_eq!(*dp_cap, 10000 + if global { 1000 } else { 0 });
                Answer::Iids(if global { vec![9, 10] } else { vec![9] })
            }
            _ => default_answer(d),
        });
        assert_eq!(e.committed().players[1].battle.len(), usize::from(!global));
    }
}
#[test]
fn whole_live_dp_reference_stays_at_this_digimons_dp() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![field(
        1,
        &[
            "BT12-001", "EX13-007", "EX13-010", "BT1-021", "BT9-109", "BT9-016",
        ],
    )];
    g.players[1].security = vec!["BT1-009".into()];
    g.players[1].battle = vec![field(9, &["EX2-012"]), field(10, &["BT1-027"])];
    let mut e = Engine::new(g, &registry);
    e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    let mut saw = false;
    answer_all(&mut e, |d| match d.kind.selection_kind() {
        DecisionKind::ChooseDigimon { options, .. } => {
            assert_eq!(options, &vec![10]);
            saw = true;
            Answer::Iids(vec![10])
        }
        _ => default_answer(d),
    });
    assert!(saw);
    assert_eq!(e.committed().players[1].battle[0].iid, 9);
    assert_eq!(effective_dp(e.committed(), &registry, 1), 12000);
}

// Synthetic contexts deliberately disagree in displayed source, acting host and printed program.
fn cap(g: &Game, registry: &Registry, source: Option<EffectSource>, controller: Pid) -> i32 {
    Ctx::new(
        g,
        registry,
        Some(999),
        Some("BT9-094".into()),
        controller,
        crate::LiveEvent::TurnEnded,
        When::Main,
        None,
        None,
        None,
        &[],
        0,
    )
    .with_rules_source(source)
    .dp_deletion_cap_bonus()
}
#[test]
fn synthetic_actual_host_and_source_category_control_local_scope() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![
        field(1, &["EX13-007", "BT17-010"]),
        field(2, &["EX13-010", "BT17-010"]),
        field(3, &["BT12-001", "BT9-009", "BT9-011", "BT17-010"]),
    ];
    g.players[1].battle = vec![field(9, &["EX13-007", "BT17-010"])];
    let base = EffectSource::effect("BT17-010", BoxIdx::Effect(0));
    for host in [1, 2] {
        assert_eq!(
            cap(&g, &registry, Some(base.on_instance(Some(host))), 0),
            5000
        );
    }
    assert_eq!(cap(&g, &registry, Some(base.on_instance(Some(3))), 0), 3000);
    assert_eq!(
        cap(&g, &registry, Some(base.on_instance(Some(404))), 0),
        3000
    );
    assert_eq!(cap(&g, &registry, None, 0), 3000);
    assert_eq!(
        cap(
            &g,
            &registry,
            Some(EffectSource::option_side("BT25-043", BoxIdx::DualOption(0)).on_instance(Some(1))),
            0
        ),
        3000
    );
    assert_eq!(
        cap(
            &g,
            &registry,
            Some(EffectSource::effect("BT1-085", BoxIdx::Effect(0))),
            0
        ),
        3000
    );
    assert_eq!(
        cap(
            &g,
            &registry,
            Some(
                EffectSource::effect("BT12-001", BoxIdx::Effect(0))
                    .on_instance(Some(1))
                    .resolving(When::Main, ActiveAt::Inherited)
            ),
            0
        ),
        5000
    );
    assert_eq!(
        cap(
            &g,
            &registry,
            Some(
                EffectSource::granted("BT13-108", Some(1), BoxIdx::Effect(0)).on_instance(Some(1))
            ),
            0
        ),
        5000
    );
    g.turn = 1;
    assert_eq!(cap(&g, &registry, Some(base.on_instance(Some(1))), 0), 2000);
    assert_eq!(cap(&g, &registry, Some(base.on_instance(Some(9))), 1), 2000);
}
#[test]
fn synthetic_all_ten_existing_provider_scopes_and_live_memory_conditions() {
    let registry = Registry::new(cards::all_cards());
    for (number, amount, local, memory_gate) in [
        ("BT19-007", 2000, true, true),
        ("BT19-009", 2000, true, true),
        ("BT19-011", 3000, true, false),
        ("BT17-008", 2000, true, true),
        ("BT17-010", 2000, true, true),
        ("BT12-001", 1000, false, false),
        ("BT9-009", 1000, false, false),
        ("BT9-011", 1000, false, false),
        ("EX2-010", 1000, false, false),
        ("EX2-011", 2000, false, false),
    ] {
        for memory in [-1, 0, 1] {
            let mut g = game();
            g.memory = memory;
            g.players[0].battle = vec![
                if number == "EX2-011" {
                    field(1, &[number])
                } else {
                    field(1, &[number, "BT17-010"])
                },
                field(2, &["BT1-085"]),
                field(3, &["BT17-010"]),
            ];
            let source = EffectSource::effect("BT17-010", BoxIdx::Effect(0));
            let expected = if memory_gate && memory > 0 { 0 } else { amount };
            assert_eq!(
                cap(&g, &registry, Some(source.on_instance(Some(1))), 0),
                expected,
                "{number} {memory}"
            );
            assert_eq!(
                cap(&g, &registry, Some(source.on_instance(Some(3))), 0),
                if local { 0 } else { amount },
                "other host {number}"
            );
        }
    }
}
#[test]
fn synthetic_source_leaving_and_dormant_grants_keep_the_existing_rules() {
    let registry = Registry::new(cards::all_cards());
    let mut g = game();
    g.players[0].battle = vec![
        field(1, &["EX13-007", "BT17-010"]),
        field(2, &["BT12-001", "BT17-010"]),
    ];
    let by = EffectSource::effect("BT17-010", BoxIdx::Effect(0)).on_instance(Some(1));
    assert_eq!(cap(&g, &registry, Some(by), 0), 3000);
    g.players[0].battle.remove(0);
    assert_eq!(cap(&g, &registry, Some(by), 0), 1000);
    let mut sim = Sim::new(&mut g, &registry, &[]);
    sim.apply_sequence(
        vec![crate::OpData::GrantImmunity {
            targets: vec![2],
            immunity: Immunity::OtherEffectsOfType(CardType::Digimon),
            duration: crate::DurationData::Permanent,
        }],
        Some(EffectSource::effect("BT17-010", BoxIdx::Effect(0)).on_instance(Some(2))),
        0,
        0,
    )
    .unwrap();
    assert_eq!(
        cap(sim.game, &registry, Some(by), 0),
        1000,
        "own inherited global contribution is not barred by other-effects immunity"
    );
}

static ACQUIRED_DONOR: CardDef = CardDef {
    number: "T557-DONOR",
    name: "Cap donor",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let target = ctx.pick_digimon_prompt(
                    crate::FilterData::opponent_digimon()
                        .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
                    false,
                    &crate::decision::prompt::catalog::ex13_010::DELETE,
                )?;
                Ok(target.map_or(crate::OutcomeData::Nothing, |iid| {
                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }])
                }))
            },
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::DpDeletionCapBonus {
                amount: 2000,
                scope: DpDeletionCapScope::ThisDigimon,
            }]
        }),
    }],
    ..CardDef::EMPTY
};
static ACQUIRING_HOST: CardDef = CardDef {
    number: "T557-HOST",
    name: "Cap recipient",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::Always,
        donors: EffectDonors::Names(AbsorbedNames::Exact(&["Cap donor"])),
        subset: EffectSubset::Upper,
    }],
    ..CardDef::EMPTY
};
static LOCAL_AURA: CardDef = CardDef {
    number: "T557-AURA",
    name: "Synthetic local-cap grant",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::DpDeletionCapBonus {
                amount: 2000,
                scope: DpDeletionCapScope::ThisDigimon,
            }]
        }),
    }],
    ..CardDef::EMPTY
};
#[test]
fn synthetic_acquired_program_uses_its_recipient_and_loses_the_moved_donor() {
    let mut definitions = cards::all_cards();
    definitions.extend([&ACQUIRED_DONOR, &ACQUIRING_HOST]);
    let registry = Registry::new(definitions);
    let mut g = game();
    g.players[0].battle = vec![
        field(1, &[ACQUIRED_DONOR.number, ACQUIRING_HOST.number]),
        field(2, &["EX13-007", "BT17-010"]),
        field(3, &["BT12-001", "BT17-010"]),
    ];
    g.players[1].battle = vec![field(9, &["BT1-057"])];
    let mut e = Engine::new(g, &registry);
    assert!(
        legal_actions(e.committed(), &registry)
            .expect("board query settles")
            .contains(&Action::ActivateMain { iid: 1 })
    );
    e.act(Action::ActivateMain { iid: 1 });
    let mut saw = false;
    answer_all(&mut e, |d| match d.kind.selection_kind() {
        DecisionKind::ChooseDigimon { options, .. } => {
            assert_eq!(options, &vec![9]);
            saw = true;
            Answer::Iids(vec![9])
        }
        _ => default_answer(d),
    });
    assert!(saw);
    assert!(e.committed().players[1].battle.is_empty());
    let mut g = e.committed().clone();
    let mut sim = Sim::new(&mut g, &registry, &[]);
    sim.apply_sequence(
        vec![crate::OpData::TrashTopDigivolution { iid: 1, count: 1 }],
        None,
        0,
        0,
    )
    .unwrap();
    assert!(
        !legal_actions(sim.game, &registry)
            .expect("board query settles")
            .contains(&Action::ActivateMain { iid: 1 })
    );
    assert_eq!(
        cap(
            sim.game,
            &registry,
            Some(
                EffectSource::effect(ACQUIRED_DONOR.number, BoxIdx::Effect(0)).on_instance(Some(1))
            ),
            0
        ),
        1000
    );
}
#[test]
fn synthetic_a_granted_local_increase_goes_dormant_and_recovers_after_immunity_expires() {
    let mut definitions = cards::all_cards();
    definitions.push(&LOCAL_AURA);
    let registry = Registry::new(definitions);
    let mut g = game();
    g.players[0].battle = vec![
        field(1, &[LOCAL_AURA.number]),
        field(2, &["BT17-010"]),
        field(3, &["BT12-001", "BT17-010"]),
    ];
    let source = EffectSource::effect("BT17-010", BoxIdx::Effect(0)).on_instance(Some(2));
    assert_eq!(cap(&g, &registry, Some(source), 0), 3000);
    let mut sim = Sim::new(&mut g, &registry, &[]);
    sim.apply_sequence(
        vec![crate::OpData::GrantImmunity {
            targets: vec![2],
            immunity: Immunity::OtherEffectsOfType(CardType::Digimon),
            duration: crate::DurationData::ThisTurn,
        }],
        Some(source),
        0,
        0,
    )
    .unwrap();
    assert_eq!(cap(sim.game, &registry, Some(source), 0), 1000);
    let mut e = Engine::new(g, &registry);
    e.act(Action::Pass);
    answer_all(&mut e, default_answer);
    assert_eq!(
        cap(e.committed(), &registry, Some(source), 0),
        2000,
        "the aura recovers; Your Turn global bonus has ended"
    );
}
