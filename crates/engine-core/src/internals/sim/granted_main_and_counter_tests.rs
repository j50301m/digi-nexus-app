//! Held activation boxes retain grant identity, allowance and immunity at every entry point.
use crate::*;

const fn digimon(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    }
}
fn gain(ctx: &Ctx) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
    ]))
}
const fn granted(when: When) -> Effect {
    Effect::new(
        when,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Granted,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| gain(ctx),
        },
    )
}
static HOST: CardDef = digimon("T433-HOST");
static DONOR: CardDef = CardDef {
    effects: &[
        granted(When::Main),
        granted(When::Counter),
        Effect::new(
            (granted(When::Counter)).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                condition: Some(EffectCondition::AtActivation(|ctx| ctx.game.memory() < 0)),
                ..(granted(When::Counter)).definition()
            },
        ),
        Effect::new(
            (granted(When::Counter)).timing(),
            EffectBox {
                turn: TurnScope::Unmarked,
                run: |_| Ok(crate::OutcomeData::Nothing),
                ..(granted(When::Counter)).definition()
            },
        ),
    ],
    ..digimon("T433-DONOR")
};
static IMMUNE: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| {
            vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
        }),
    }],
    ..digimon("T433-IMMUNE")
};
static SEC: CardDef = CardDef {
    number: "T433-SEC",
    name: "T433-SEC",
    card_type: CardType::Tamer,
    ..CardDef::EMPTY
};
fn instance(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.into()])
}
fn grant(host: &mut Instance, id: u64, idx: usize, granter: Pid) {
    host.installed.push(Installed {
        display_origin: None,
        id,
        granter: Some(granter),
        granted_source: None,
        source: "T433-DONOR".into(),
        effect_idx: idx,
        expires: crate::DurationData::Permanent,
    });
}
fn game(host: &str, owner: Pid) -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 5;
    g.next_iid = 100;
    g.players[owner].battle.push(instance(1, host));
    g.players[1 - owner].battle.push(instance(2, "T433-HOST"));
    for p in &mut g.players {
        p.deck = vec!["T433-SEC".into(); 10];
        p.security = vec!["T433-SEC".into(); 5];
    }
    g
}
fn registry() -> Registry {
    Registry::new(vec![&HOST, &DONOR, &IMMUNE, &SEC])
}

#[test]
fn installed_main_is_legal_and_spends_each_grants_own_allowance() {
    let reg = registry();
    let mut g = game("T433-HOST", 0);
    grant(&mut g.players[0].battle[0], 1, 0, 0);
    grant(&mut g.players[0].battle[0], 2, 0, 0);
    let action = Action::ActivateMain { iid: 1 };
    assert!(
        legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&action)
    );
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(action.clone()), StepResult::AwaitDecision);
    assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
    assert_eq!(e.committed().memory, 6, "one Main box per action");
    assert!(
        legal_actions(e.committed(), &reg)
            .expect("board query settles")
            .contains(&action)
    );
    assert_eq!(e.act(action.clone()), StepResult::Idle);
    assert_eq!(e.committed().memory, 7);
    assert!(
        !legal_actions(e.committed(), &reg)
            .expect("board query settles")
            .contains(&action)
    );
    let restored = serde_json::from_slice(&serde_json::to_vec(&e.snapshot()).unwrap()).unwrap();
    let mut e = Engine::restore(restored, &reg);
    e.act(action);
    assert_eq!(e.committed().memory, 7);
}

#[test]
fn installed_main_is_silenced_only_for_the_immune_opponent_grant() {
    let reg = registry();
    for granter in [0, 1] {
        let mut g = game("T433-IMMUNE", 0);
        grant(&mut g.players[0].battle[0], 1, 0, granter);
        let action = Action::ActivateMain { iid: 1 };
        assert_eq!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action),
            granter == 0
        );
        let mut e = Engine::new(g, &reg);
        e.act(action);
        assert_eq!(e.committed().memory, if granter == 0 { 6 } else { 5 });
    }
}

#[test]
fn counter_choose_one_granted_box_restore_and_exhaust_only_that_copy() {
    let reg = registry();
    let mut g = game("T433-HOST", 1);
    grant(&mut g.players[1].battle[0], 1, 1, 1);
    grant(&mut g.players[1].battle[0], 2, 1, 1);
    let mut e = Engine::new(g, &reg);
    e.act(Action::Attack {
        attacker: 2,
        target: crate::AttackTargetData::Player,
    });
    assert!(
        matches!(&e.decision().unwrap().kind, DecisionKind::ChooseCards { options, .. } if options.len() == 1)
    );
    e.answer_choice(Answer::Indices(vec![0]));
    assert!(
        matches!(&e.decision().unwrap().kind, DecisionKind::ChooseMode { labels, .. } if labels.len() == 2)
    );
    let snapshot = serde_json::from_slice(&serde_json::to_vec(&e.snapshot()).unwrap()).unwrap();
    let mut e = Engine::restore(snapshot, &reg);
    assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
    assert_eq!(e.committed().memory, 4, "one counter, not both");
    // A second attack can still use the other granted copy.
    let mut g = e.committed().clone();
    g.players[0].battle[0].suspended = false;
    let mut e = Engine::new(g, &reg);
    e.act(Action::Attack {
        attacker: 2,
        target: crate::AttackTargetData::Player,
    });
    assert!(matches!(
        &e.decision().unwrap().kind,
        DecisionKind::ChooseCards { .. }
    ));
    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
    assert_eq!(e.committed().memory, 3);
}

#[test]
fn counter_grant_immunity_is_checked_before_offer() {
    let reg = registry();
    for granter in [0, 1] {
        let mut g = game("T433-IMMUNE", 1);
        grant(&mut g.players[1].battle[0], 1, 1, granter);
        let mut e = Engine::new(g, &reg);
        let result = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        if granter == 0 {
            assert_eq!(result, StepResult::Idle);
            assert_eq!(e.committed().memory, 5);
        } else {
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
            assert_eq!(e.committed().memory, 4);
        }
    }
}

#[test]
fn counter_declaration_conditions_filter_both_offer_and_box_selection() {
    let reg = registry();
    for has_legal_box in [false, true] {
        let mut g = game("T433-HOST", 1);
        grant(&mut g.players[1].battle[0], 1, 2, 1);
        if has_legal_box {
            grant(&mut g.players[1].battle[0], 2, 1, 1);
        }
        let mut e = Engine::new(g, &reg);
        let result = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        if has_legal_box {
            assert_eq!(result, StepResult::AwaitDecision);
            // No second choice: the condition-failed box cannot be declared.
            assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
            assert_eq!(e.committed().memory, 4);
        } else {
            assert_eq!(result, StepResult::Idle);
            assert_eq!(e.committed().memory, 5);
        }
    }
}

#[test]
fn mixed_counter_boxes_warn_only_the_inert_box_and_keep_it_choosable() {
    let reg = registry();
    let mut g = game("T433-HOST", 1);
    grant(&mut g.players[1].battle[0], 1, 1, 1);
    grant(&mut g.players[1].battle[0], 2, 3, 1);
    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player
        }),
        StepResult::AwaitDecision
    );
    assert!(e.decision().unwrap().prompt.counter_window);
    assert!(matches!(
        e.decision().unwrap().kind.selection_kind(),
        DecisionKind::ChooseCards { .. }
    ));
    assert!(e.decision().unwrap().prompt.warnings.is_empty());
    assert_eq!(
        e.answer_choice(Answer::Indices(vec![0])),
        StepResult::AwaitDecision
    );
    let prompt = &e.decision().unwrap().prompt;
    assert_eq!(prompt.intent, PickIntent::MayActivate);
    assert!(prompt.counter_window);
    assert!(matches!(
        e.decision().unwrap().kind.selection_kind(),
        DecisionKind::ChooseMode { .. }
    ));
    assert!(prompt.warnings.iter().any(|w| w.option == Some(1)
        && matches!(
            w.kind,
            WarningKind::NoEffect(NoEffectReason::ResolvesToNothing)
        )));
    assert!(!prompt.warnings.iter().any(|w| w.option == Some(0)));
    assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
    assert_eq!(
        e.committed().memory,
        5,
        "the legal inert Counter consumed this attack's choice"
    );
}
