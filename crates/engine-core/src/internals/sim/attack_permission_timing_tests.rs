//! Each end-of-turn keyword waives only its own printed attack restriction.
use crate::cards::prelude::{Op, Outcome};
use crate::state_selection_test_support::{answer, input, instance};
use crate::*;
const fn body(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    }
}
static VORTEX: CardDef = CardDef {
    properties: &[Property::Vortex],
    ..body("T587-VORTEX")
};
static ENGAGE: CardDef = CardDef {
    properties: &[Property::Engage],
    ..body("T587-ENGAGE")
};
static ENGAGE_RUSH: CardDef = CardDef {
    properties: &[Property::Engage, Property::Rush],
    ..body("T587-ENGAGE-RUSH")
};
static EXECUTE: CardDef = CardDef {
    properties: &[Property::Execute],
    ..body("T587-EXECUTE")
};
static EXECUTE_RUSH: CardDef = CardDef {
    properties: &[Property::Execute, Property::Rush],
    ..body("T587-EXECUTE-RUSH")
};
static OVERCLOCK: CardDef = CardDef {
    properties: &[Property::Overclock {
        trait_: "パペット型",
    }],
    ..body("T587-OVERCLOCK")
};
static OVERCLOCK_RUSH: CardDef = CardDef {
    properties: &[
        Property::Overclock {
            trait_: "パペット型",
        },
        Property::Rush,
    ],
    ..body("T587-OVERCLOCK-RUSH")
};
static FILL: CardDef = CardDef {
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    ..body("T587-FILL")
};
static PUPPET: CardDef = CardDef {
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    traits: &[TypeTrait::PUPPET],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    ..body("T587-PUPPET")
};
fn registry() -> Registry {
    Registry::new(vec![
        &VORTEX,
        &ENGAGE,
        &ENGAGE_RUSH,
        &EXECUTE,
        &EXECUTE_RUSH,
        &OVERCLOCK,
        &OVERCLOCK_RUSH,
        &FILL,
        &PUPPET,
    ])
}
fn game(owner: Pid) -> Game {
    let mut g = Game::new();
    g.turn = owner;
    g.phase = Phase::Main;
    g.turn_count = 5;
    g.memory = if owner == 0 { 10 } else { -10 };
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec![FILL.number.into(); 12];
        p.security = vec![SecCard::down(FILL.number.into()); 5];
    }
    g
}
fn settle<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, target: Option<Iid>) {
    for _ in 0..32 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let d = e.decision().expect("actual keyword question");
        let requested = match d.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
            DecisionKind::ChooseMode {
                labels,
                decline,
                target_iids,
            } => {
                let index = if let Some(wanted) = target {
                    target_iids.iter().position(|id| *id == Some(wanted))
                } else {
                    (0..labels.len()).find(|i| {
                        Some(*i) != *decline && target_iids.get(*i).is_none_or(Option::is_none)
                    })
                };
                Answer::Number(index.expect("offered requested attack target") as i32)
            }
            DecisionKind::ChooseDigimon { options, .. } => Answer::Iids(vec![
                if let Some(wanted) = target.filter(|id| options.contains(id)) {
                    wanted
                } else {
                    *options.first().expect("actual fee/target option")
                },
            ]),
            _ => crate::card_test_choices::first_complete_selection(&d.kind),
        };
        step = answer(e, r, requested);
    }
    assert_eq!(step, StepResult::Idle, "remaining {:?}", e.decision());
}
#[test]
fn actual_play_turn_is_preserved_for_engage_execute_and_overclock_but_rush_and_vortex_work() {
    let r = registry();
    for owner in [0, 1] {
        for (card, family, rush) in [
            (&ENGAGE, "engage", false),
            (&ENGAGE_RUSH, "engage", true),
            (&EXECUTE, "execute", false),
            (&EXECUTE_RUSH, "execute", true),
            (&OVERCLOCK, "overclock", false),
            (&OVERCLOCK_RUSH, "overclock", true),
            (&VORTEX, "vortex", false),
        ] {
            for newly_played in [false, true] {
                let mut g = game(owner);
                g.players[owner].battle = vec![instance(2, &[PUPPET.number], false)];
                g.players[1 - owner].battle = vec![instance(20, &[FILL.number], true)];
                if newly_played {
                    g.players[owner].hand = vec![card.number.into()];
                } else {
                    g.players[owner]
                        .battle
                        .push(instance(1, &[card.number], false));
                }
                let mut e = Engine::new(g, &r);
                if newly_played {
                    assert_eq!(
                        input(
                            &mut e,
                            &r,
                            Ok(Action::PlayFromHand {
                                player: owner,
                                idx: 0
                            })
                        ),
                        StepResult::Idle
                    );
                }
                let iid = if newly_played { 100 } else { 1 };
                let allowed = !newly_played || rush || family == "vortex";
                let step = input(&mut e, &r, Ok(Action::Pass));
                if newly_played && !rush && matches!(family, "engage" | "execute") {
                    assert_eq!(
                        step,
                        StepResult::Idle,
                        "an illegal attack has no target choice"
                    );
                }
                settle(&mut e, &r, step, (family == "vortex").then_some(20));
                assert_eq!(e.committed().turn, 1 - owner);
                assert_eq!(
                    e.committed().players[owner].hand.len(),
                    usize::from(family == "overclock")
                );
                assert_eq!(
                    e.committed().players[1 - owner].security.len(),
                    if family != "vortex" && allowed { 4 } else { 5 },
                    "{family} new={newly_played} rush={rush}"
                );
                assert_eq!(
                    e.committed().players[1 - owner]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20),
                    !(family == "vortex" && allowed)
                );
                assert_eq!(
                    e.committed().players[owner]
                        .battle
                        .iter()
                        .any(|i| i.iid == iid),
                    !(family == "execute" && allowed)
                );
                assert_eq!(
                    e.committed().players[owner]
                        .battle
                        .iter()
                        .any(|i| i.iid == 2),
                    family != "overclock",
                    "a legal sacrifice can be paid even when the attack cannot follow"
                );
            }
        }
    }
}
#[test]
fn overclock_can_attack_while_already_suspended_without_suspending_again() {
    let r = registry();
    for owner in [0, 1] {
        let mut g = game(owner);
        g.players[owner].battle = vec![
            instance(1, &[OVERCLOCK.number], true),
            instance(2, &[PUPPET.number], false),
        ];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::Pass));
        settle(&mut e, &r, step, None);
        assert_eq!(e.committed().players[1 - owner].security.len(), 4);
        assert!(
            e.committed().players[owner]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Overclock carrier")
                .suspended
        );
        assert!(
            !e.committed().players[owner]
                .battle
                .iter()
                .any(|i| i.iid == 2)
        );
    }
}
#[test]
fn ordinary_suspended_attacks_remain_unavailable_for_engage_execute_and_vortex() {
    let r = registry();
    for owner in [0, 1] {
        for card in [&ENGAGE, &EXECUTE, &VORTEX] {
            let mut g = game(owner);
            g.players[owner].battle = vec![instance(1, &[card.number], true)];
            g.players[1 - owner].battle = vec![instance(20, &[FILL.number], true)];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::Pass));
            settle(&mut e, &r, step, Some(20));
            assert_eq!(e.committed().players[1 - owner].security.len(), 5);
            assert!(
                e.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert!(
                e.committed().players[owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
        }
    }
}

#[test]
fn overclock_cost_can_trigger_on_deletion_even_when_attacking_players_is_prohibited() {
    let r = registry();
    for owner in [0, 1] {
        let mut g = game(owner);
        let mut carrier = instance(1, &[OVERCLOCK.number], false);
        carrier.buffs.push(Buff::rule(
            BuffKind::Restrict(Restriction::AttackPlayers),
            DurationData::ThisTurn,
        ));
        g.players[owner].battle = vec![carrier, instance(2, &[PUPPET.number], false)];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::Pass));
        settle(&mut e, &r, step, None);
        assert_eq!(e.committed().players[1 - owner].security.len(), 5);
        assert!(
            !e.committed().players[owner]
                .battle
                .iter()
                .any(|i| i.iid == 2)
        );
        assert_eq!(e.committed().players[owner].hand.len(), 1);
        assert!(
            !e.committed().players[owner]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("carrier")
                .suspended
        );
    }
}
#[test]
fn overclock_cost_excludes_known_deletion_protection_but_accepts_battle_and_opponent_only_protection()
 {
    let r = registry();
    for owner in [0, 1] {
        for immunity in [
            Immunity::Deletion,
            Immunity::DeletionByEffects,
            Immunity::DeletionInBattle,
            Immunity::DeletionByOpponentEffects,
        ] {
            let protected = matches!(immunity, Immunity::Deletion | Immunity::DeletionByEffects);
            let mut g = game(owner);
            let mut fee = instance(2, &[PUPPET.number], false);
            fee.buffs.push(Buff::rule(
                BuffKind::Immune(immunity),
                DurationData::ThisTurn,
            ));
            g.players[owner].battle = vec![instance(1, &[OVERCLOCK.number], false), fee];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::Pass));
            if protected {
                assert_eq!(step, StepResult::Idle, "known unpayable cost never offered");
            }
            settle(&mut e, &r, step, None);
            assert_eq!(
                e.committed().players[1 - owner].security.len(),
                if protected { 5 } else { 4 }
            );
            assert_eq!(
                e.committed().players[owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2),
                protected
            );
            assert_eq!(
                e.committed().players[owner].hand.len(),
                usize::from(!protected)
            );
        }
    }
}

static REPLACEMENT_FEE: CardDef = CardDef {
    traits: &[TypeTrait::PUPPET],
    effects: &[Effect::new(
        When::WouldBeDeleted,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(Outcome::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..body("T587-REPLACEMENT-FEE")
};
#[test]
fn overclock_requires_actual_payment_when_a_legal_sacrifice_is_replaced() {
    let r = Registry::new(vec![&OVERCLOCK, &REPLACEMENT_FEE, &FILL]);
    for owner in [0, 1] {
        let mut g = game(owner);
        g.players[owner].battle = vec![
            instance(1, &[OVERCLOCK.number], false),
            instance(2, &[REPLACEMENT_FEE.number], false),
        ];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::Pass));
        assert_eq!(step, StepResult::AwaitDecision);
        settle(&mut e, &r, step, None);
        assert_eq!(e.committed().players[1 - owner].security.len(), 5);
        assert!(
            e.committed().players[owner]
                .battle
                .iter()
                .any(|i| i.iid == 2)
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
        );
    }
}
#[test]
fn formal_familiar_cost_triggers_even_after_ankylomon_prohibits_the_player_attack() {
    let all = crate::card_registry();
    let r = Registry::new(vec![
        all.get("ST19-12").expect("formal Overclock"),
        all.get("ST19-Familiar").expect("formal token"),
        all.get("BT16-053").expect("formal restriction"),
        &FILL,
    ]);
    for owner in [0, 1] {
        let opponent = 1 - owner;
        let mut g = game(opponent);
        g.players[owner].battle = vec![
            instance(1, &["ST19-12"], false),
            instance(2, &["ST19-Familiar"], false),
        ];
        g.players[opponent].hand = vec!["BT16-053".into()];
        g.players[opponent].battle = vec![instance(20, &[FILL.number], false)];
        let mut e = Engine::new(g, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::PlayFromHand {
                player: opponent,
                idx: 0,
            }),
        );
        settle(&mut e, &r, step, Some(1));
        assert!(
            e.committed().players[owner]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("carrier")
                .buffs
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::AttackPlayers)))
        );
        let step = input(&mut e, &r, Ok(Action::Pass));
        settle(&mut e, &r, step, None);
        assert_eq!(e.committed().turn, owner);
        let step = input(&mut e, &r, Ok(Action::Pass));
        settle(&mut e, &r, step, Some(20));
        assert!(
            !e.committed().players[owner]
                .battle
                .iter()
                .any(|i| i.iid == 2)
        );
        assert!(
            !e.committed().players[opponent]
                .battle
                .iter()
                .any(|i| i.iid == 20),
            "actual Familiar on-deletion -3000 defeats the 1000-DP enemy"
        );
        assert_eq!(e.committed().players[opponent].security.len(), 5);
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
        );
        assert!(
            e.committed().players[owner].trash.is_empty(),
            "token leaves the game"
        );
    }
}
#[test]
fn execute_alone_can_target_an_unsuspended_enemy_and_its_permission_does_not_leak_to_normal_attacks()
 {
    let r = registry();
    for owner in [0, 1] {
        for card in [&ENGAGE, &EXECUTE, &VORTEX] {
            let mut g = game(owner);
            g.players[owner].battle = vec![instance(1, &[card.number], false)];
            g.players[1 - owner].battle = vec![instance(20, &[FILL.number], false)];
            assert!(
                !crate::legal_actions(&g, &r)
                    .expect("normal actions")
                    .contains(&Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Digimon(20)
                    })
            );
            let mut e = Engine::new(g, &r);
            let mut step = input(&mut e, &r, Ok(Action::Pass));
            if card.number == EXECUTE.number {
                settle(&mut e, &r, step, Some(20));
            } else {
                for _ in 0..16 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("ordinary EOT");
                    if let DecisionKind::ChooseMode { target_iids, .. } = d.kind.selection_kind() {
                        assert!(!target_iids.contains(&Some(20)));
                    }
                    let a = match d.kind.selection_kind() {
                        DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                        DecisionKind::ChooseMode { decline, .. } => {
                            Answer::Number(decline.expect("declinable") as i32)
                        }
                        _ => crate::card_test_choices::first_complete_selection(&d.kind),
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
            }
            assert_eq!(
                e.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20),
                card.number != EXECUTE.number
            );
            assert_eq!(
                e.committed().players[owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1),
                card.number != EXECUTE.number
            );
            assert_eq!(e.committed().players[1 - owner].security.len(), 5);
        }
    }
}
#[test]
fn end_turn_keywords_keep_attack_restrictions_and_only_overclock_ignores_suspend_restrictions() {
    let r = registry();
    for owner in [0, 1] {
        for card in [&ENGAGE, &EXECUTE, &VORTEX, &OVERCLOCK] {
            for restriction in [Restriction::Attack, Restriction::Suspend] {
                let allowed =
                    card.number == OVERCLOCK.number && restriction == Restriction::Suspend;
                let mut g = game(owner);
                let mut carrier = instance(1, &[card.number], false);
                carrier.buffs.push(Buff::rule(
                    BuffKind::Restrict(restriction),
                    DurationData::ThisTurn,
                ));
                g.players[owner].battle = vec![carrier, instance(2, &[PUPPET.number], false)];
                g.players[1 - owner].battle = vec![instance(20, &[FILL.number], true)];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::Pass));
                settle(&mut e, &r, step, None);
                assert_eq!(
                    e.committed().players[1 - owner].security.len(),
                    if allowed { 4 } else { 5 }
                );
                assert!(
                    e.committed().players[1 - owner]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20)
                );
                assert_eq!(
                    e.committed().players[owner]
                        .battle
                        .iter()
                        .any(|i| i.iid == 2),
                    card.number != OVERCLOCK.number
                );
            }
        }
    }
}

#[test]
fn overclock_cost_respects_its_actual_source_category_on_either_side() {
    let r = registry();
    for owner in [0, 1] {
        for category in [CardType::Digimon, CardType::Option] {
            let protected = category == CardType::Digimon;
            let mut g = game(owner);
            let mut fee = instance(2, &[PUPPET.number], false);
            fee.buffs.push(Buff::rule(
                BuffKind::Immune(Immunity::OtherEffectsOfType(category)),
                DurationData::ThisTurn,
            ));
            g.players[owner].battle = vec![instance(1, &[OVERCLOCK.number], false), fee];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::Pass));
            if protected {
                assert_eq!(
                    step,
                    StepResult::Idle,
                    "unaffected cost has no payment choice"
                );
            }
            settle(&mut e, &r, step, None);
            assert_eq!(
                e.committed().players[1 - owner].security.len(),
                if protected { 5 } else { 4 }
            );
            assert_eq!(
                e.committed().players[owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2),
                protected
            );
        }
    }
}
static DELETE_SELF: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Delete {
                    iid: ctx.self_iid.clone().expect("test actor"),
                }]))
            },
        },
    )],
    ..body("T587-DELETE-SELF")
};
static DELETE_OTHER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Delete {
                    iid: ctx.game.test_reference(2),
                }]))
            },
        },
    )],
    ..body("T587-DELETE-OTHER")
};
#[test]
fn shared_deletion_checks_own_and_opponent_source_immunity_but_self_source_remains_effective() {
    let r = Registry::new(vec![&DELETE_SELF, &DELETE_OTHER, &FILL]);
    for owner in [0, 1] {
        for self_source in [false, true] {
            for opponent in [false, true] {
                for category in [CardType::Digimon, CardType::Option] {
                    if self_source && opponent {
                        continue;
                    }
                    let actor = if opponent { 1 - owner } else { owner };
                    let actor_iid = if self_source { 2 } else { 1 };
                    let mut g = game(actor);
                    let mut target = instance(
                        2,
                        &[if self_source {
                            DELETE_SELF.number
                        } else {
                            FILL.number
                        }],
                        false,
                    );
                    target.buffs.push(Buff::rule(
                        BuffKind::Immune(Immunity::OtherEffectsOfType(category)),
                        DurationData::ThisTurn,
                    ));
                    g.players[owner].battle.push(target);
                    if !self_source {
                        g.players[actor]
                            .battle
                            .push(instance(1, &[DELETE_OTHER.number], false));
                    }
                    let mut e = Engine::new(g, &r);
                    assert_eq!(
                        input(&mut e, &r, Ok(Action::ActivateMain { iid: actor_iid })),
                        StepResult::Idle
                    );
                    let protected = !self_source && category == CardType::Digimon;
                    assert_eq!(
                        e.committed().players[owner]
                            .battle
                            .iter()
                            .any(|i| i.iid == 2),
                        protected,
                        "self={self_source} opponent={opponent} category={category:?}"
                    );
                }
            }
        }
    }
}
#[test]
fn overclock_payment_question_explains_attack_limits_in_all_four_languages() {
    let r = registry();
    let mut g = game(0);
    let mut carrier = instance(1, &[OVERCLOCK.number], false);
    carrier.played_this_turn = true;
    g.players[0].battle = vec![carrier, instance(2, &[PUPPET.number], false)];
    let mut e = Engine::new(g, &r);
    assert_eq!(
        input(&mut e, &r, Ok(Action::Pass)),
        StepResult::AwaitDecision
    );
    let p = &e
        .decision()
        .expect("payment choice")
        .prompt
        .label
        .as_ref()
        .expect("keyword wording");
    assert!(p.en.contains("even if you cannot attack"));
    assert!(p.ja.contains("アタックできない場合でも"));
    assert!(p.zh_hant.contains("即使無法攻擊"));
    assert!(p.zh_hans.contains("即使无法攻击"));
    settle(&mut e, &r, StepResult::AwaitDecision, None);
    assert_eq!(e.committed().players[1].security.len(), 5);
}
