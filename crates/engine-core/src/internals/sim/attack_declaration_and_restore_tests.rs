use crate::*;

fn inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|c| (*c).into()).collect())
}
fn board() -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec!["ST1-03".into(); 10];
        p.security = vec!["ST1-03".into(); 5];
    }
    g
}
fn attack(attacker: Iid, target: AttackTarget) -> Action {
    Action::Attack { attacker, target }
}
fn legal(g: &Game, reg: &Registry, attacker: Iid, target: AttackTarget) -> bool {
    legal_actions(g, reg)
        .expect("board query settles")
        .contains(&attack(attacker, target))
}

#[test]
fn myotismon_grants_only_retaliation_allies_and_level_four_or_lower() {
    let reg = card_registry();
    let mut g = board();
    g.players[0].battle = vec![
        inst(1, &["EX1-061", "EX1-063"]),
        inst(2, &["BT2-074"]),
        inst(3, &["ST1-03"]),
    ];
    g.players[1].battle = vec![
        inst(10, &["ST1-03"]),
        inst(11, &["ST1-07"]),
        inst(12, &["ST1-09"]),
    ];
    for a in [1, 2] {
        assert!(legal(&g, &reg, a, crate::AttackTargetData::Digimon(10)));
        assert!(legal(&g, &reg, a, crate::AttackTargetData::Digimon(11)));
        assert!(!legal(&g, &reg, a, crate::AttackTargetData::Digimon(12)));
    }
    assert!(!legal(&g, &reg, 3, crate::AttackTargetData::Digimon(10)));
    let view = player_view(&g, 0, &reg).expect("board query settles");
    assert!(
        view.players[0].battle[1]
            .modifiers
            .iter()
            .any(|m| matches!(m, ModifierView::AttackUnsuspendedLevelAtMost(4)))
    );
    let mut engine = Engine::new(g.clone(), &reg);
    assert_eq!(
        engine.act(attack(2, crate::AttackTargetData::Digimon(11))),
        StepResult::Idle
    );
    assert!(
        !engine.committed().players[1]
            .battle
            .iter()
            .any(|i| i.iid == 11)
    );
    // A granted keyword is live too, not just a printed icon.
    g.players[0].battle[2].buffs.push(Buff::rule(
        BuffKind::Keyword(Kw::Retaliation),
        crate::DurationData::ThisTurn,
    ));
    assert!(legal(&g, &reg, 3, crate::AttackTargetData::Digimon(11)));
    g.players[0].battle[2].buffs.clear();
    assert!(!legal(&g, &reg, 3, crate::AttackTargetData::Digimon(11)));
    // The source host's name gates the grant, independently of the recipient's name.
    g.players[0].battle[0] = inst(1, &["EX1-061", "ST1-09"]);
    assert!(!legal(&g, &reg, 2, crate::AttackTargetData::Digimon(11)));
    g.players[0].battle[0] = inst(1, &["EX1-061"]);
    assert!(!legal(&g, &reg, 2, crate::AttackTargetData::Digimon(11)));
    g.players[0].battle[0] = inst(1, &["EX1-061", "EX1-063"]);
    g.turn = 1;
    assert!(
        !collect_modifiers(&g, &reg, 2)
            .iter()
            .any(|m| matches!(m, Modifier::AttackUnsuspended(_)))
    );
}

#[test]
fn both_dinomon_restrict_declaration_but_honor_source_state_and_immunity() {
    let reg = card_registry();
    for card in ["EX8-016", "EX11-011"] {
        let mut g = board();
        g.players[0].battle = vec![inst(1, &["BT8-018"]), inst(2, &["ST1-12"])];
        g.players[1].battle = vec![
            inst(10, &[card]).with_suspended(true),
            inst(11, &["ST1-03"]),
        ];
        assert!(
            !collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::OnlyAttackSuspended))
        );
        assert!(!legal(&g, &reg, 1, crate::AttackTargetData::Player));
        assert!(!legal(&g, &reg, 1, crate::AttackTargetData::Digimon(11)));
        assert!(legal(&g, &reg, 1, crate::AttackTargetData::Digimon(10)));
        let mut engine = Engine::new(g.clone(), &reg);
        engine.act(attack(1, crate::AttackTargetData::Digimon(11)));
        assert!(!engine.committed().players[0].battle[0].suspended);
        assert!(!engine.refusals().is_empty());
        g.players[1].battle[0].suspended = false;
        assert!(legal(&g, &reg, 1, crate::AttackTargetData::Digimon(11)));
        assert!(legal(&g, &reg, 1, crate::AttackTargetData::Player));
        g.players[1].battle[0].suspended = true;
        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentAllEffects),
            crate::DurationData::ThisTurn,
        ));
        assert!(legal(&g, &reg, 1, crate::AttackTargetData::Digimon(11)));
        assert!(legal(&g, &reg, 1, crate::AttackTargetData::Player));
    }
}

#[test]
fn dinomon_allows_raid_after_a_legal_declaration_and_restore() {
    let reg = card_registry();
    let mut g = board();
    // BT11-017 has Raid; a suspended low-DP target opens the declaration.
    g.players[0].battle = vec![inst(1, &["BT11-017"])];
    g.players[1].battle = vec![
        inst(10, &["EX8-016"]).with_suspended(true),
        inst(11, &["ST1-03"]).with_suspended(true),
        inst(12, &["ST1-07"]),
    ];
    let mut engine = Engine::new(g, &reg);
    assert_eq!(
        engine.act(attack(1, crate::AttackTargetData::Digimon(11))),
        StepResult::AwaitDecision
    );
    let bytes = serde_json::to_vec(&engine.snapshot()).unwrap();
    let mut engine = Engine::restore(serde_json::from_slice(&bytes).unwrap(), &reg);
    let mut saw_raid = false;
    for _ in 0..20 {
        let Some(d) = engine.decision() else { break };
        let answer = match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } if options.contains(&12) => {
                saw_raid = true;
                Answer::Iids(vec![12])
            }
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ => Answer::Iids(vec![]),
        };
        engine.answer_choice(answer);
    }
    assert!(saw_raid);
    assert!(engine.decision().is_none());
    assert!(
        engine
            .events()
            .iter()
            .any(|e| matches!(e, ClientEvent::AttackDeclared { switched: true, .. }))
    );
    assert!(
        !engine.committed().players[1]
            .battle
            .iter()
            .any(|i| i.iid == 12)
    );
    assert!(
        engine.committed().players[1]
            .battle
            .iter()
            .any(|i| i.iid == 11)
    );
}

#[test]
fn execute_cannot_offer_unsuspended_targets_through_dinomon() {
    let reg = card_registry();
    for suspended in [true, false] {
        let mut g = board();
        g.players[0].battle = vec![inst(1, &["BT20-072"])];
        // A second turn player Digimon keeps the game going if Execute is declined.
        g.players[1].battle = vec![
            inst(10, &["EX8-016"]).with_suspended(suspended),
            inst(11, &["ST1-03"]),
        ];
        let mut engine = Engine::new(g, &reg);
        let result = engine.act(Action::Pass);
        assert_eq!(result, StepResult::AwaitDecision);
        let DecisionKind::ChooseMode {
            target_iids,
            labels,
            ..
        } = &engine.decision().unwrap().kind
        else {
            panic!("expected Execute target choice")
        };
        assert_eq!(target_iids.contains(&Some(11)), !suspended);
        assert!(target_iids.contains(&Some(10)));
        assert_eq!(labels.iter().any(|l| l.en == "player"), !suspended);
    }
}

#[test]
fn a_real_redirect_cannot_change_target_after_blastmon_deletes_the_attacker() {
    let reg = card_registry();
    let mut g = board();
    g.players[0].battle = vec![inst(1, &["ST1-03"])];
    g.players[1].battle = vec![
        inst(10, &["ST1-03", "BT10-070"]),
        inst(11, &["BT20-053", "ST1-09"]),
    ];
    let mut engine = Engine::new(g, &reg);
    assert_eq!(
        engine.act(attack(1, crate::AttackTargetData::Player)),
        StepResult::AwaitDecision
    );
    let mut saw_redirect_after_deletion = false;
    for _ in 0..20 {
        let Some(decision) = engine.decision() else {
            break;
        };
        let answer = match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(
                options
                    .iter()
                    .position(|o| o.card == "BT10-070")
                    .unwrap_or(options.len()) as i32,
            ),
            DecisionKind::YesNo | DecisionKind::Confirm => {
                if !engine.game().players[0].battle.iter().any(|i| i.iid == 1) {
                    saw_redirect_after_deletion = true;
                }
                Answer::Bool(true)
            }
            DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
            DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
            kind => panic!("unexpected decision: {kind:?}"),
        };
        let bytes = serde_json::to_vec(&engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_slice(&bytes).unwrap(), &reg);
        engine.answer_choice(answer);
    }
    assert!(engine.decision().is_none());
    assert!(saw_redirect_after_deletion);
    assert!(engine.committed().players[0].battle.is_empty());
    assert_eq!(engine.committed().players[1].security.len(), 5);
    assert!(
        engine
            .refusals()
            .iter()
            .any(|r| r.reason == FailReason::Prohibited)
    );
    assert!(
        !engine
            .events()
            .iter()
            .any(|e| matches!(e, ClientEvent::AttackDeclared { switched: true, .. }))
    );
}
