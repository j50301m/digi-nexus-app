//! §4-28-1 / §17-1-3-2-2: placement belongs to a physical top card's field lifetime.
use crate::*;

fn registry() -> Registry {
    Registry::new(crate::cards::all_cards())
}

fn inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|card| (*card).into()).collect())
}

fn game() -> Game {
    let mut g = Game::new();
    g.turn_count = 2;
    g.memory = 10;
    g.ensure_next_iid(100);
    for p in &mut g.players {
        p.deck = vec!["ST1-02".into(); 30];
        p.security = vec![SecCard::down("ST1-02".into()); 5];
    }
    g
}

fn finish(e: &mut Engine, mut step: StepResult, target: Option<Iid>, peel: i32) {
    for _ in 0..64 {
        if step != StepResult::AwaitDecision {
            assert_eq!(step, StepResult::Idle);
            return;
        }
        let decision = e.decision().expect("awaiting a decision");
        let answer = match decision.kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                target
                    .filter(|iid| options.contains(iid))
                    .into_iter()
                    .chain(options.iter().copied().filter(|iid| Some(*iid) != target))
                    .take(usize::from((*min).max(1)))
                    .collect(),
            ),
            DecisionKind::ChooseCards { options, min, .. } => {
                Answer::Indices((0..usize::from(*min).min(options.len())).collect())
            }
            DecisionKind::ChooseMaterials { min, .. } => Answer::Indices((0..*min).collect()),
            DecisionKind::ChooseNumber { min, max, .. } => Answer::Number(peel.clamp(*min, *max)),
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseMode { .. } => Answer::Number(0),
            _ => Answer::Bool(true),
        };
        step = e.answer_choice(answer);
    }
    assert_eq!(step, StepResult::Idle, "decision replay did not finish");
}

fn drive(e: &mut Engine, action: Action, target: Option<Iid>, peel: i32) {
    let step = e.act(action);
    finish(e, step, target, peel);
}

fn restored<'r>(e: &Engine, reg: &'r Registry) -> Engine<'r> {
    let json = serde_json::to_string(&e.snapshot()).expect("serialize continuation");
    Engine::restore(
        serde_json::from_str(&json).expect("restore continuation"),
        reg,
    )
}

#[test]
fn actual_option_placement_survives_save_and_a_later_cost_question() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle = vec![inst(1, &["BT19-064"]), inst(2, &["ST1-03"])];
    g.players[0].hand = vec!["BT7-092".into()];
    let mut e = Engine::new(g, &reg);
    drive(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
        Some(2),
        1,
    );
    let option = e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.top().is_some_and(|c| c == "BT7-092"))
        .expect("placed Option")
        .iid;
    assert!(
        crate::query_board(e.committed(), 0, |board| board
            .is_battle_option(&reg, option))
        .expect("board query settles")
    );
    let mut e = restored(&e, &reg);
    assert!(
        crate::query_board(e.committed(), 0, |board| board
            .is_battle_option(&reg, option))
        .expect("board query settles")
    );
    let step = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(
        step,
        StepResult::AwaitDecision,
        "actual Justimon cost is offered"
    );
    let mut e = restored(&e, &reg);
    finish(&mut e, step, Some(option), 1);
    assert!(
        e.committed().players[0]
            .trash
            .iter()
            .any(|c| c == "BT7-092")
    );
    assert!(
        !e.committed().players[0]
            .battle
            .iter()
            .any(|i| i.iid == option)
    );
    assert!(
        !e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Justimon")
            .suspended
    );
}

#[test]
fn an_unmarked_option_top_is_not_promoted_when_a_run_starts() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle = vec![inst(1, &["BT19-064"]), inst(2, &["BT7-092"])];
    let e = Engine::new(g, &reg);
    assert!(
        !crate::query_board(e.committed(), 0, |board| board.is_battle_option(&reg, 2))
            .expect("board query settles")
    );
    let mut e = restored(&e, &reg);
    assert!(
        !crate::query_board(e.committed(), 0, |board| board.is_battle_option(&reg, 2))
            .expect("board query settles")
    );
    drive(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        None,
        1,
    );
    assert!(
        e.committed().players[0]
            .trash
            .iter()
            .any(|c| c == "BT7-092")
    );
    assert!(
        e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Justimon")
            .suspended,
        "a surfaced Option cannot pay Justimon's unsuspend cost"
    );
    assert!(e.events().iter().any(|event| matches!(event,
        ClientEvent::LeftField { reason: Some(LeaveReason::OptionOnTop), card, .. } if card.iid == Some(2))));
}

#[test]
fn actual_delay_keeps_placement_across_turns_and_restore() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle = vec![inst(1, &["ST1-03"])];
    g.players[0].hand = vec!["BT7-092".into()];
    let mut e = Engine::new(g, &reg);
    drive(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
        Some(1),
        1,
    );
    let option = e.committed().players[0]
        .battle
        .iter()
        .find(|i| i.top().is_some_and(|c| c == "BT7-092"))
        .expect("placed Option")
        .iid;
    drive(&mut e, Action::Pass, None, 1);
    drive(&mut e, Action::Pass, None, 1);
    let mut e = restored(&e, &reg);
    let memory = e.committed().memory;
    drive(&mut e, Action::ActivateMain { iid: option }, None, 1);
    assert_eq!(e.committed().memory, memory + 2);
    assert!(
        e.committed().players[0]
            .trash
            .iter()
            .any(|c| c == "BT7-092")
    );
}

#[test]
fn actual_dna_then_de_digivolve_cleans_the_option_and_under_card_without_joe() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle = vec![inst(1, &["ST1-07"]), inst(2, &["ST4-08"])];
    g.players[0].hand = vec!["BT9-109".into(), "BT8-084".into()];
    g.players[1].battle = vec![inst(10, &["BT2-085"]), inst(11, &["ST5-14"])];
    g.players[1].hand = vec!["BT5-105".into()];
    let mut e = Engine::new(g, &reg);
    drive(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
        Some(1),
        1,
    );
    drive(
        &mut e,
        Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        },
        None,
        1,
    );
    let pile = e.committed().players[0].battle.first().expect("Kimeramon");
    let host = pile.iid;
    assert_eq!(pile.stack(), vec!["ST4-08", "BT9-109", "ST1-07", "BT8-084"]);
    drive(&mut e, Action::Pass, None, 1);
    assert_eq!(e.committed().turn, 1);
    assert!(
        crate::legal_actions(e.committed(), &reg)
            .expect("board query settles")
            .contains(&Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
        "turn {} phase {:?} memory {} hand {:?}",
        e.committed().turn,
        e.committed().phase,
        e.committed().memory,
        e.committed().players[1].hand
    );
    drive(
        &mut e,
        Action::UseOption {
            player: 1,
            hand_idx: 0,
        },
        Some(host),
        2,
    );
    assert!(
        !e.committed().players[0]
            .battle
            .iter()
            .any(|i| i.iid == host),
        "Flare board {:?}; events {:?}",
        e.committed().players[0]
            .battle
            .iter()
            .map(|i| i.stack())
            .collect::<Vec<_>>(),
        e.events()
    );
    for card in ["BT9-109", "ST4-08"] {
        assert!(e.committed().players[0].trash.iter().any(|c| c == card));
    }
    assert!(!e.events().iter().any(|event| matches!(event,
        ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some("BT2-085"))));
    assert!(e.events().iter().any(|event| matches!(event,
        ClientEvent::LeftField { reason: Some(LeaveReason::OptionOnTop), card, .. } if card.iid == Some(host))));
}

#[test]
fn actual_burst_de_digivolved_same_turn_cleans_option_in_the_end_turn_commit() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle = vec![inst(1, &["BT13-031"]), inst(2, &["BT13-097"])];
    g.players[0].hand = vec!["BT9-109".into(), "BT13-033".into()];
    g.players[1].security = vec![SecCard::down("BT5-105".into())];
    let mut e = Engine::new(g, &reg);
    drive(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
        Some(1),
        1,
    );
    drive(
        &mut e,
        Action::BurstDigivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
            tamer: 2,
        },
        None,
        1,
    );
    assert_eq!(
        e.committed().players[0]
            .battle
            .first()
            .expect("burst")
            .stack(),
        vec!["BT9-109", "BT13-031", "BT13-033"]
    );
    drive(
        &mut e,
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        },
        Some(1),
        1,
    );
    assert_eq!(
        e.committed().players[0]
            .battle
            .first()
            .expect("base after de-digivolve")
            .stack(),
        vec!["BT9-109", "BT13-031"]
    );
    let mut e = restored(&e, &reg);
    drive(&mut e, Action::Pass, None, 1);
    let ended = e
        .completed_steps()
        .iter()
        .find(|step| step.action == Some(Action::Pass))
        .expect("end-turn commit");
    assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 1));
    assert!(
        e.committed().players[0]
            .trash
            .iter()
            .any(|c| c == "BT9-109")
    );
    assert!(ended.events.iter().any(|event| matches!(event,
        ClientEvent::LeftField { reason: Some(LeaveReason::OptionOnTop), card, .. } if card.iid == Some(1))));
}

#[test]
fn actual_magnamon_dp_prevention_surfaces_and_cleans_option_with_its_under_card() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle = vec![inst(1, &["BT9-044"]), inst(2, &["ST1-03"])];
    g.players[0].hand = vec!["BT9-109".into(), "BT10-094".into(), "BT8-008".into()];
    g.players[1].battle = vec![inst(10, &["ST3-12"])];
    g.players[1].hand = vec!["BT6-101".into()];
    let mut e = Engine::new(g, &reg);
    drive(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
        Some(1),
        1,
    );
    drive(
        &mut e,
        Action::UseOption {
            player: 0,
            hand_idx: 0,
        },
        Some(1),
        1,
    );
    assert_eq!(
        e.committed().players[0]
            .battle
            .first()
            .expect("Magnamon")
            .stack(),
        vec!["BT8-008", "BT9-109", "BT9-044"]
    );
    drive(&mut e, Action::Pass, None, 1);
    drive(
        &mut e,
        Action::UseOption {
            player: 1,
            hand_idx: 0,
        },
        Some(1),
        1,
    );
    assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 1));
    for card in ["BT8-008", "BT9-109"] {
        assert!(e.committed().players[0].trash.iter().any(|c| c == card));
    }
    assert!(
        e.committed().players[0]
            .security
            .iter()
            .any(|s| s.card == "BT9-044")
    );
    assert!(e.events().iter().any(|event| matches!(event,
        ClientEvent::LeftField { reason: Some(LeaveReason::OptionOnTop), card, .. } if card.iid == Some(1))));
}

#[test]
fn option_trash_executor_rejects_wrong_category_zone_and_provenance() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle = vec![
        inst(1, &["ST1-03"]),
        inst(2, &["BT2-085"]),
        inst(3, &["BT7-092"]),
        Instance::new(4, vec!["BT7-092".into()]).with_effect_placement(),
    ];
    g.players[0].breeding = vec![Instance::new(5, vec!["BT7-092".into()]).with_effect_placement()];
    let mut sim = super::Sim::new(&mut g, &reg, &[]);
    for iid in [1, 2, 3, 5, 99] {
        let before = sim.game.clone();
        assert_eq!(
            sim.apply_op(crate::OpData::TrashOptionInBattle { iid }, None, 0, 0)
                .unwrap(),
            crate::OpReportData::Failed
        );
        assert!(sim.game.board_eq(&before));
    }
    assert_eq!(
        sim.apply_op(crate::OpData::TrashOptionInBattle { iid: 4 }, None, 0, 0)
            .unwrap(),
        crate::OpReportData::Took
    );
    assert!(sim.game.players[0].trash.iter().any(|c| c == "BT7-092"));
}

#[test]
fn placement_proof_is_bound_to_the_physical_top_and_its_field_position() {
    use crate::internals::zone_placement::PlacementZone;
    let reg = registry();
    let mut g = game();
    g.players[0].battle = vec![Instance::new(1, vec!["BT7-092".into()]).with_effect_placement()];
    g.ensure_card_ids();
    let card = g.players[0].battle[0].stack.last().unwrap().card.clone();
    assert!(
        crate::query_board(&g, 0, |board| board.is_battle_option(&reg, 1))
            .expect("board query settles")
    );
    let retained = g.arrive_card(card.clone(), PlacementZone::Battle(0), true);
    assert!(
        retained.effect_placed,
        "return to a cancelled reservation keeps proof"
    );
    for destination in [
        PlacementZone::Under { owner: 0, host: 2 },
        PlacementZone::Link { owner: 0, host: 2 },
        PlacementZone::Hand(0),
        PlacementZone::Trash(0),
        PlacementZone::Security(0),
        PlacementZone::Outside,
    ] {
        let moved = g.arrive_card(card.clone(), destination, true);
        assert!(!moved.effect_placed, "{destination:?}");
    }
    g.players[0].battle[0].stack[0].face_down = true;
    assert!(
        !crate::query_board(&g, 0, |board| board.is_battle_option(&reg, 1))
            .expect("board query settles")
    );
    g.players[0].battle[0].stack[0].face_down = false;
    crate::internals::state::zones::insert_stack_at(&mut g, 1, 1, StackCard::up("ST1-03".into()));
    assert!(
        !crate::query_board(&g, 0, |board| board.is_battle_option(&reg, 1))
            .expect("board query settles"),
        "proof never transfers to another physical top"
    );
    crate::internals::state::zones::remove_top(&mut g, ZoneId::Under(1, UnderPile::Stack));
    assert!(
        !crate::query_board(&g, 0, |board| board.is_battle_option(&reg, 1))
            .expect("board query settles"),
        "uncovering never restores old placement proof"
    );
    let mut snapshot = serde_json::to_value(&card).unwrap();
    snapshot.as_object_mut().unwrap().remove("effect_placed");
    assert!(
        serde_json::from_value::<CardInstance>(snapshot).is_err(),
        "old saves cannot infer placement from the top"
    );
}

#[test]
fn normal_dual_digivolution_remains_a_digimon_and_cannot_pay_option_trash() {
    let reg = registry();
    let mut g = game();
    g.players[0].battle = vec![inst(1, &["ST3-09"])];
    g.players[0].hand = vec!["BT25-043".into()];
    let mut e = Engine::new(g, &reg);
    drive(
        &mut e,
        Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        },
        None,
        1,
    );
    assert!(
        crate::query_board(e.committed(), 0, |board| {
            board
                .live_top(&reg, 1)
                .is_some_and(|top| top.is_digimon() && !top.is_option())
        })
        .expect("board query settles")
    );
    assert!(
        !crate::query_board(e.committed(), 0, |board| board.is_battle_option(&reg, 1))
            .expect("board query settles")
    );
    assert!(
        !e.committed().players[0]
            .trash
            .iter()
            .any(|c| c == "BT25-043")
    );
}

#[test]
fn simultaneous_option_trash_rejects_invalid_members_and_keeps_one_valid_batch() {
    static WATCHER: CardDef = CardDef {
        number: "OPTION-PLACEMENT-WATCHER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::OptionTrashedFromBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    let mut cards = crate::cards::all_cards();
    cards.push(&WATCHER);
    let reg = Registry::new(cards);
    let mut g = game();
    g.players[0].battle = vec![
        inst(1, &["ST1-03"]),
        inst(2, &["BT2-085"]),
        inst(3, &["BT7-092"]),
        inst(4, &["BT25-043"]),
        Instance::new(5, vec!["BT7-092".into()]).with_effect_placement(),
        Instance::new(6, vec!["BT7-092".into()]).with_effect_placement(),
        inst(7, &[WATCHER.number]),
    ];
    g.players[0].breeding = vec![Instance::new(8, vec!["BT7-092".into()]).with_effect_placement()];
    let mut sim = super::Sim::new(&mut g, &reg, &[]);
    let applied = sim
        .apply_sequence(
            crate::SimultaneousData::TrashOptions {
                targets: vec![1, 2, 3, 4, 5, 6, 8, 99],
            }
            .into_ops(),
            None,
            0,
            0,
        )
        .unwrap();
    assert_eq!(
        applied.members(0),
        &[
            crate::OpReportData::Failed,
            crate::OpReportData::Failed,
            crate::OpReportData::Failed,
            crate::OpReportData::Failed,
            crate::OpReportData::Took,
            crate::OpReportData::Took,
            crate::OpReportData::Failed,
            crate::OpReportData::Failed,
        ]
    );
    assert_eq!(
        sim.game.players[0]
            .battle
            .iter()
            .map(|i| i.iid)
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 7]
    );
    assert_eq!(sim.game.players[0].breeding[0].iid, 8);
    assert_eq!(sim.game.players[0].trash.len(), 2);
    assert_eq!(sim.game.pending.len(), 1);
    let crate::LiveEvent::OptionTrashedFromBattle { members } = &sim.game.pending[0].event else {
        panic!("expected one simultaneous Option event");
    };
    assert_eq!(members.len(), 2);
}
