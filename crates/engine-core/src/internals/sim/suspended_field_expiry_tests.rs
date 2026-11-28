//! Public controls for a live suspended Digimon/Tamer period restriction.
use crate::state_selection_test_support::{answer, input};
use crate::*;

const fn body(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    }
}
static FILL: CardDef = body("T583-FILL");
static TAMER: CardDef = CardDef {
    card_type: CardType::Tamer,
    level: CardNumber::ABSENT,
    dp: CardNumber::ABSENT,
    ..body("T583-TAMER")
};
static INTO: CardDef = CardDef {
    level: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 1,
        ..DigivolveReq::EMPTY
    }],
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Red),
        cost: SpiritCost::Memory(1),
        names: &[],
        ..SpiritEvolution::EMPTY
    }],
    ..body("T583-INTO")
};
static LOCK: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(OutcomeData::Sequence(
                    [Restriction::Digivolve, Restriction::Unsuspend]
                        .into_iter()
                        .map(|restriction| OpData::AddTimedFieldRestriction {
                            controller: ctx.controller,
                            restriction,
                            side: AuraSide::Opponent,
                            recipient: FieldRecipient::Suspended,
                            duration: DurationData::UntilEndOfOpponentsNextTurn,
                        })
                        .collect(),
                ))
            },
        },
    )],
    effect_texts: &[EffectText {
        id: "lock",
        registrations: &[0],
        passive: &[],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "Your opponent's suspended Digimon and Tamers can't digivolve or unsuspend until their turn ends.",
            "相手のターン終了まで、レスト状態の相手のデジモンとテイマーは進化できず、アクティブにならない。",
            "在對方回合結束前，休息的對方數碼寶貝與馴獸師不能進化或置為活動狀態。",
            "直到对方的回合结束，休息的对方数码宝贝与驯兽师不能进化或转换为活跃状态。",
        ),
    }],
    ..body("T583-LOCK")
};
static SUSPEND: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(OutcomeData::Sequence(
                    ctx.game
                        .battle(ctx.controller)
                        .map(|inst| OpData::Suspend { iid: inst.iid() })
                        .collect(),
                ))
            },
        },
    )],
    ..body("T583-SUSPEND")
};
static UNSUSPEND: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(OutcomeData::Sequence(
                    ctx.game
                        .battle(ctx.controller)
                        .map(|inst| OpData::Unsuspend { iid: inst.iid() })
                        .collect(),
                ))
            },
        },
    )],
    ..body("T583-UNSUSPEND")
};

static RETURN_SOURCE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(OutcomeData::Sequence(vec![OpData::ReturnToHand {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        },
    )],
    ..body("T583-RETURN")
};
static OPTION: CardDef = CardDef {
    card_type: CardType::Option,
    ..body("T583-OPTION")
};

fn registry() -> Registry {
    Registry::new(vec![
        &FILL,
        &TAMER,
        &INTO,
        &LOCK,
        &SUSPEND,
        &UNSUSPEND,
        &RETURN_SOURCE,
        &OPTION,
    ])
}
fn game(controller: Pid) -> Game {
    let mut g = Game::new();
    g.turn = controller;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = if controller == 0 { 10 } else { -10 };
    g.next_iid = 100;
    for player in &mut g.players {
        player.deck = vec![FILL.number.into(); 20];
        player.security = vec![SecCard::down(FILL.number.into()); 5];
    }
    g.players[controller].battle = vec![Instance::new(1, vec![LOCK.number.into()])];
    let opponent = 1 - controller;
    g.players[opponent].battle = vec![
        Instance::new(10, vec![FILL.number.into()]),
        Instance::new(11, vec![TAMER.number.into()]),
        Instance::new(12, vec![FILL.number.into()]),
        Instance::new(13, vec![TAMER.number.into()]),
        Instance::new(20, vec![SUSPEND.number.into()]),
        Instance::new(21, vec![UNSUSPEND.number.into()]),
    ];
    g.players[opponent].battle[0].suspended = true;
    g.players[opponent].battle[1].suspended = true;
    g.players[opponent].hand = vec![INTO.number.into(), FILL.number.into(), TAMER.number.into()];
    g
}
fn drive<'r>(e: &mut Engine<'r>, r: &'r Registry, action: Action) {
    let mut step = input(e, r, Ok(action));
    for _ in 0..32 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let choice =
            crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind);
        step = answer(e, r, choice);
    }
    assert_eq!(step, StepResult::Idle);
}
fn suspended(e: &Engine<'_>, owner: Pid, iid: Iid) -> bool {
    e.committed().players[owner]
        .battle
        .iter()
        .find(|i| i.iid == iid)
        .unwrap()
        .suspended
}
fn restricted(g: &Game, r: &Registry, iid: Iid, restriction: Restriction) -> bool {
    let board = CardBoard::test_full(g, g.turn);
    board.restricted(r, &board.test_reference(iid), restriction)
}

#[test]
fn mixed_live_recipients_follow_later_suspension_arrivals_and_turn_expiry_at_both_seats() {
    let r = registry();
    for controller in 0..2 {
        let opponent = 1 - controller;
        let mut e = Engine::new(game(controller), &r);
        drive(&mut e, &r, Action::ActivateMain { iid: 1 });
        for iid in [10, 11] {
            assert!(restricted(e.committed(), &r, iid, Restriction::Digivolve));
        }
        for iid in [1, 12, 13] {
            assert!(!restricted(e.committed(), &r, iid, Restriction::Digivolve));
        }
        drive(&mut e, &r, Action::Pass);
        assert_eq!(e.committed().turn, opponent);
        for iid in [10, 11] {
            assert!(suspended(&e, opponent, iid));
        }
        let legal = legal_actions(e.committed(), &r).unwrap();
        for iid in [10, 11] {
            assert!(!legal.contains(&Action::Digivolve {
                player: opponent,
                hand_idx: 0,
                target: iid
            }));
        }
        for iid in [12, 13] {
            assert!(legal.contains(&Action::Digivolve {
                player: opponent,
                hand_idx: 0,
                target: iid
            }));
        }
        drive(
            &mut e,
            &r,
            Action::PlayFromHand {
                player: opponent,
                idx: 1,
            },
        );
        let late = e.committed().players[opponent].battle.last().unwrap().iid;
        drive(
            &mut e,
            &r,
            Action::PlayFromHand {
                player: opponent,
                idx: 1,
            },
        );
        let late_tamer = e.committed().players[opponent].battle.last().unwrap().iid;
        assert_ne!(late, late_tamer);
        assert!(!restricted(
            e.committed(),
            &r,
            late_tamer,
            Restriction::Digivolve
        ));
        assert!(!restricted(e.committed(), &r, late, Restriction::Digivolve));
        drive(&mut e, &r, Action::ActivateMain { iid: 20 });
        for iid in [10, 11, 12, 13, late, late_tamer] {
            assert!(restricted(e.committed(), &r, iid, Restriction::Digivolve));
        }
        drive(&mut e, &r, Action::ActivateMain { iid: 21 });
        for iid in [10, 11, 12, 13, late, late_tamer] {
            assert!(suspended(&e, opponent, iid));
        }
        drive(&mut e, &r, Action::Pass);
        assert!(e.committed().timed_field_restrictions.is_empty());
        for iid in [10, 11, 12, 13, late, late_tamer] {
            assert!(!restricted(e.committed(), &r, iid, Restriction::Digivolve));
        }
    }
}

#[test]
fn current_state_and_immunity_change_rule_checks_and_card_chips_together() {
    let r = registry();
    for controller in 0..2 {
        let opponent = 1 - controller;
        let mut e = Engine::new(game(controller), &r);
        drive(&mut e, &r, Action::ActivateMain { iid: 1 });
        let mut g = e.committed().clone();
        g.players[opponent].battle[0].suspended = false;
        g.players[opponent].battle[1].buffs.push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentDigimonEffects),
            DurationData::ThisTurn,
        ));
        let e = Engine::new(g, &r);
        for iid in [10, 11] {
            assert!(!restricted(e.committed(), &r, iid, Restriction::Digivolve));
        }
        for viewer in 0..2 {
            let view = player_view(e.committed(), viewer, &r).unwrap();
            for iid in [10, 11] {
                let card = view.players[opponent]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid)
                    .unwrap();
                assert!(!card.modifiers.iter().any(
                    |m| matches!(m, ModifierView::Restrict(v) if v=="Digivolve" || v=="Unsuspend")
                ));
            }
            assert_eq!(view.field_effects.len(), 2);
            assert!(view.field_effects.iter().all(|f| {
                f.subject == "field"
                    && f.conditions
                        .iter()
                        .any(|c| matches!(c, FieldEffectCondition::Suspended(true)))
            }));
            assert!(view.field_effects.iter().all(|f| {
                f.origin
                    .as_ref()
                    .is_some_and(|o| o.controller == Some(controller) && o.card == LOCK.number)
            }));
        }
        let mut g = e.committed().clone();
        g.players[opponent].battle[0].suspended = true;
        g.players[opponent].battle[1].buffs.clear();
        for iid in [10, 11] {
            assert!(restricted(&g, &r, iid, Restriction::Digivolve));
        }
    }
}

#[test]
fn suspended_recipient_round_trips_and_omitted_legacy_recipient_remains_all() {
    let r = registry();
    let mut e = Engine::new(game(0), &r);
    drive(&mut e, &r, Action::ActivateMain { iid: 1 });
    let restored = Engine::restore(e.snapshot(), &r);
    assert!(
        restored
            .committed()
            .timed_field_restrictions
            .iter()
            .all(|l| l.recipient == FieldRecipient::Suspended)
    );
    assert!(restricted(
        restored.committed(),
        &r,
        10,
        Restriction::Digivolve
    ));
    assert!(!restricted(
        restored.committed(),
        &r,
        12,
        Restriction::Digivolve
    ));
    let mut saved = serde_json::to_value(restored.committed()).unwrap();
    for lock in saved["timed_field_restrictions"].as_array_mut().unwrap() {
        lock.as_object_mut().unwrap().remove("recipient");
    }
    let legacy: Game = serde_json::from_value(saved).unwrap();
    assert!(
        legacy
            .timed_field_restrictions
            .iter()
            .all(|l| l.recipient == FieldRecipient::All)
    );
    assert!(restricted(&legacy, &r, 12, Restriction::Digivolve));
    let mut tamers = legacy;
    for lock in &mut tamers.timed_field_restrictions {
        lock.recipient = FieldRecipient::Tamer;
    }
    assert!(!restricted(&tamers, &r, 12, Restriction::Digivolve));
    assert!(restricted(&tamers, &r, 13, Restriction::Digivolve));
}

#[test]
fn a_source_leaving_the_field_does_not_remove_the_registered_period() {
    let r = registry();
    for controller in 0..2 {
        let opponent = 1 - controller;
        let mut g = game(controller);
        g.players[controller]
            .battle
            .push(Instance::new(2, vec![RETURN_SOURCE.number.into()]));
        let mut e = Engine::new(g, &r);
        drive(&mut e, &r, Action::ActivateMain { iid: 1 });
        drive(&mut e, &r, Action::ActivateMain { iid: 2 });
        assert!(
            e.committed().players[controller]
                .hand
                .iter()
                .any(|c| c == LOCK.number)
        );
        assert_eq!(e.committed().timed_field_restrictions.len(), 2);
        assert!(restricted(e.committed(), &r, 10, Restriction::Unsuspend));
        let mut e = Engine::restore(e.snapshot(), &r);
        drive(&mut e, &r, Action::Pass);
        for iid in [10, 11] {
            assert!(suspended(&e, opponent, iid));
        }
        let view = player_view(e.committed(), opponent, &r).unwrap();
        assert!(view.field_effects.iter().all(|f| {
            f.origin
                .as_ref()
                .is_some_and(|o| o.card == LOCK.number && o.controller == Some(controller))
        }));
    }
}

#[test]
fn the_recipient_predicate_excludes_breeding_and_options_and_keeps_own_side_semantics() {
    let r = registry();
    let mut e = Engine::new(game(0), &r);
    drive(&mut e, &r, Action::ActivateMain { iid: 1 });
    let mut g = e.committed().clone();
    g.players[1].breeding = vec![Instance::new(30, vec![FILL.number.into()])];
    let mut option = Instance::new(31, vec![OPTION.number.into()]).with_effect_placement();
    option.suspended = true;
    g.players[1].battle.push(option);
    for iid in [30, 31] {
        assert!(!restricted(&g, &r, iid, Restriction::Digivolve));
    }
    g.players[0].battle[0].suspended = true;
    for lock in &mut g.timed_field_restrictions {
        lock.side = AuraSide::Own;
    }
    assert!(restricted(&g, &r, 1, Restriction::Digivolve));
    assert!(!restricted(&g, &r, 10, Restriction::Digivolve));
}

#[test]
fn active_digimon_and_tamer_controls_actually_digivolve_while_the_period_is_present() {
    let r = registry();
    for controller in 0..2 {
        for target in [12, 13] {
            let opponent = 1 - controller;
            let mut e = Engine::new(game(controller), &r);
            drive(&mut e, &r, Action::ActivateMain { iid: 1 });
            drive(&mut e, &r, Action::Pass);
            drive(
                &mut e,
                &r,
                Action::Digivolve {
                    player: opponent,
                    hand_idx: 0,
                    target,
                },
            );
            assert_eq!(
                e.committed().players[opponent]
                    .battle
                    .iter()
                    .find(|i| i.iid == target)
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some(INTO.number)
            );
            assert_eq!(e.committed().timed_field_restrictions.len(), 2);
            assert!(restricted(e.committed(), &r, 10, Restriction::Digivolve));
        }
    }
}
