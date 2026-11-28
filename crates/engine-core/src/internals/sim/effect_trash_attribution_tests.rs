use crate::cards::prelude::{Op, Outcome, RevealRoute};
use crate::state_selection_test_support::{answer, input};
use crate::*;

const fn body(number: &'static str, card_type: CardType) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    }
}
static REVEAL_PICK: PromptRef = PromptRef::fixture(PromptText::new(
    "Choose a revealed card",
    "公開したカードを選ぶ",
    "選擇公開的卡片",
    "选择公开的卡牌",
));
static REVEALER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::then_sequence(
                    vec![Op::BeginReveal {
                        player: ctx.controller,
                        n: 3,
                    }],
                    |ctx, applied| {
                        let Some(batch) = applied.reveal_batch(0) else {
                            return Ok(Outcome::Nothing);
                        };
                        let revealed = ctx.revealed(&batch);
                        let taken = crate::cards::common::pick_cards_from_revealed_where(
                            ctx,
                            &revealed,
                            |_| true,
                            1,
                            1,
                            &REVEAL_PICK,
                        )?;
                        Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                            batch,
                            routes: vec![RevealRoute::Hand(taken)],
                            rest: RevealRemainder::DeckBottom,
                        }]))
                    },
                ))
            },
        },
    )],
    ..body("T585-REVEALER", CardType::Digimon)
};
static BREED_TRASH: CardDef = CardDef {
    main_in_breeding: true,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![
                    Op::TrashBottomFacedownDigivolution {
                        iid: ctx.game.test_reference(1),
                    },
                ]))
            },
        },
    )],
    ..body("T585-BREED-TRASH", CardType::Digimon)
};
static FILL: CardDef = body("T585-FILL", CardType::Digimon);
static HOST: CardDef = body("T585-HOST", CardType::Digimon);
static TAMER: CardDef = body("T585-TAMER", CardType::Tamer);
static EGG: CardDef = body("T585-EGG", CardType::DigiEgg);
static WATCH: CardDef = CardDef {
    effects: &[Effect::new(
        When::CardPlacedInZone,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(|ctx| {
                ctx.event.placements().iter().any(|p| {
                    p.trashed_facedown_digivolution()
                        .is_some_and(|(_, owner)| owner == ctx.controller)
                })
            })),
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..body("T585-WATCH", CardType::Digimon)
};
static WATCH2: CardDef = CardDef {
    effects: &[Effect::new(
        When::CardPlacedInZone,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(|ctx| {
                ctx.event.placements().iter().any(|p| {
                    p.trashed_facedown_digivolution()
                        .is_some_and(|(_, owner)| owner == ctx.controller)
                })
            })),
            run: |_| Ok(Outcome::Nothing),
        },
    )],
    ..body("T585-WATCH2", CardType::Digimon)
};
static TRASH: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                    iid: ctx.game.test_reference(1),
                    count: Declared::Fixed(1),
                }]))
            },
        },
    )],
    ..body("T585-TRASH", CardType::Digimon)
};
static TRASH_STORED: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::TrashUnderTamerFacedownBottom {
                    tamer: ctx.game.test_reference(1),
                }]))
            },
        },
    )],
    ..body("T585-STORED", CardType::Digimon)
};
static DELETE: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        },
    )],
    ..body("T585-DELETE", CardType::Digimon)
};
static TWO: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                    iid: ctx.game.test_reference(1),
                    count: Declared::Fixed(2),
                }]))
            },
        },
    )],
    ..body("T585-TWO", CardType::Digimon)
};
static BLOCKED: CardDef = CardDef {
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Immune(Immunity::OpponentAllEffects)],
        },
    }],
    ..body("T585-BLOCKED", CardType::Digimon)
};

fn registry() -> Registry {
    Registry::new(vec![
        &FILL,
        &BREED_TRASH,
        &REVEALER,
        &HOST,
        &TAMER,
        &EGG,
        &WATCH,
        &WATCH2,
        &TRASH,
        &TRASH_STORED,
        &DELETE,
        &TWO,
        &BLOCKED,
    ])
}
fn setup(
    owner: Pid,
    actor: Pid,
    top: &CardDef,
    down: bool,
    count: usize,
    action: &CardDef,
) -> Game {
    let mut g = Game::new();
    g.turn = actor;
    g.phase = Phase::Main;
    g.turn_count = 4;
    g.memory = if actor == 0 { 10 } else { -10 };
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec![FILL.number.into(); 10];
        p.security = vec![SecCard::down(FILL.number.into()); 3];
    }
    let host = if down {
        Instance::new(1, vec![top.number.into()])
            .with_facedown_digivolution(vec![FILL.number.into(); count])
    } else {
        let mut cards = vec![FILL.number.into(); count];
        cards.push(top.number.into());
        Instance::new(1, cards)
    };
    g.players[owner].battle = vec![
        host,
        Instance::new(2, vec![WATCH.number.into()]),
        Instance::new(3, vec![WATCH2.number.into()]),
    ];
    g.players[actor]
        .battle
        .push(Instance::new(20, vec![action.number.into()]));
    g
}
fn finish<'r>(e: &mut Engine<'r>, reg: &'r Registry, mut step: StepResult) {
    for _ in 0..20 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let d = e.decision().expect("actual public pause");
        let a = match &d.kind {
            DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
            DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } => {
                let indices = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&indices, &indices)
                        .expect("valid full order"),
                )
            }
            _ => crate::card_test_choices::first_complete_selection(&d.kind),
        };
        step = answer(e, reg, a);
    }
    assert_eq!(step, StepResult::Idle);
}
fn actual_receipts(e: &Engine<'_>) -> Vec<CardPlacement> {
    e.game()
        .pending
        .iter()
        .filter(|p| p.source == WATCH.number)
        .flat_map(|p| p.event.placements().iter().cloned())
        .collect()
}

#[test]
fn effect_trash_preserves_original_face_host_and_owner_at_both_seats_and_from_either_actor() {
    let r = registry();
    for owner in 0..2 {
        for actor in 0..2 {
            for down in [false, true] {
                let mut e = Engine::new(setup(owner, actor, &HOST, down, 1, &TRASH), &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                let recorded = actual_receipts(&e);
                finish(&mut e, &r, step);
                assert_eq!(
                    e.committed().players[owner].deck.len(),
                    10 - usize::from(down)
                );
                if down {
                    let receipt = recorded
                        .into_iter()
                        .find(|p| p.trashed_facedown_digivolution().is_some())
                        .expect("actual positive receipt before resolving pending effects");
                    assert_eq!(receipt.trashed_facedown_digivolution(), Some((1, owner)));
                } else {
                    assert!(recorded.is_empty());
                }
                assert_eq!(e.committed().players[owner].trash.len(), 1);
            }
        }
    }
}

#[test]
fn a_two_card_batch_is_one_trigger_and_legacy_receipts_keep_the_conservative_unknown() {
    let r = registry();
    for owner in 0..2 {
        let mut e = Engine::new(setup(owner, owner, &HOST, true, 2, &TWO), &r);
        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
        let saved = serde_json::to_value(e.game()).expect("actual paused game JSON");
        let receipts = actual_receipts(&e)
            .into_iter()
            .filter(|p| p.trashed_facedown_digivolution().is_some())
            .collect::<Vec<_>>();
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[owner].deck.len(), 9);
        assert_eq!(e.committed().players[owner].trash.len(), 2);
        assert_eq!(receipts.len(), 2);
        let restored: Game =
            serde_json::from_value(saved.clone()).expect("actual paused game restore");
        assert!(
            restored
                .pending
                .iter()
                .filter(|p| p.source == WATCH.number)
                .flat_map(|p| p.event.placements())
                .all(|p| p.trashed_facedown_digivolution() == Some((1, owner)))
        );
        fn retire_fact(value: &mut serde_json::Value) {
            match value {
                serde_json::Value::Object(map) => {
                    map.remove("facedown_digivolution");
                    for v in map.values_mut() {
                        retire_fact(v);
                    }
                }
                serde_json::Value::Array(a) => {
                    for v in a {
                        retire_fact(v);
                    }
                }
                _ => {}
            }
        }
        let mut old = saved;
        retire_fact(&mut old);
        let legacy: Game = serde_json::from_value(old).expect("old paused Game restore");
        assert!(
            legacy
                .pending
                .iter()
                .flat_map(|p| p.event.placements())
                .all(|p| p.trashed_facedown_digivolution().is_none())
        );
    }
}

#[test]
fn stored_tamer_rule_residue_and_blocked_trash_never_claim_a_facedown_digivolution_effect() {
    let r = registry();
    for owner in 0..2 {
        for (top, action, actor) in [
            (&TAMER, &TRASH_STORED, owner),
            (&HOST, &DELETE, owner),
            (&BLOCKED, &TRASH, 1 - owner),
        ] {
            let mut e = Engine::new(setup(owner, actor, top, true, 1, action), &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step);
            assert_eq!(e.committed().players[owner].deck.len(), 10);
            assert!(
                actual_receipts(&e)
                    .into_iter()
                    .all(|p| p.trashed_facedown_digivolution().is_none())
            );
        }
    }
}

#[test]
fn an_actual_saved_positive_event_requires_effect_cause_actual_trash_and_original_face() {
    let r = registry();
    for owner in 0..2 {
        let mut e = Engine::new(setup(owner, owner, &HOST, true, 1, &TRASH), &r);
        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
        assert_eq!(step, StepResult::AwaitDecision);
        let saved = serde_json::to_value(e.game()).expect("actual paused event");
        for factor in ["action", "rule", "deemed", "deck"] {
            fn change(value: &mut serde_json::Value, factor: &str, owner: Pid) -> usize {
                let mut changed = 0;
                match value {
                    serde_json::Value::Object(map) => {
                        if map.get("facedown_digivolution") == Some(&serde_json::Value::Bool(true))
                        {
                            match factor {
                                "action" => {
                                    map.insert("cause".into(), serde_json::json!("Action"));
                                }
                                "rule" => {
                                    map.insert("cause".into(), serde_json::json!("Rule"));
                                }
                                "deemed" => {
                                    map.insert("deemed".into(), serde_json::json!(true));
                                }
                                "deck" => {
                                    map.insert("to".into(), serde_json::json!({"Deck":owner}));
                                }
                                _ => unreachable!(),
                            };
                            changed += 1;
                        }
                        for v in map.values_mut() {
                            changed += change(v, factor, owner);
                        }
                    }
                    serde_json::Value::Array(rows) => {
                        for v in rows {
                            changed += change(v, factor, owner);
                        }
                    }
                    _ => {}
                }
                changed
            }
            let mut altered = saved.clone();
            assert!(change(&mut altered, factor, owner) > 0);
            let restored: Game = serde_json::from_value(altered)
                .expect("trusted Game restore with changed public event facts");
            let receipts = restored
                .pending
                .iter()
                .filter(|p| p.source == WATCH.number)
                .flat_map(|p| p.event.placements())
                .collect::<Vec<_>>();
            assert!(!receipts.is_empty());
            assert!(
                receipts
                    .iter()
                    .all(|p| p.trashed_facedown_digivolution().is_none()),
                "{factor}"
            );
        }
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[owner].deck.len(), 9);
    }
}
#[test]
fn a_field_digi_egg_uses_the_existing_field_digimon_category() {
    let r = registry();
    for owner in 0..2 {
        let mut e = Engine::new(setup(owner, owner, &EGG, true, 1, &TRASH), &r);
        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
        assert!(!actual_receipts(&e).is_empty());
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[owner].deck.len(), 9);
    }
}

#[test]
fn an_old_public_reveal_pause_restores_departures_without_the_new_fact() {
    let r = registry();
    for owner in 0..2 {
        let mut g = setup(owner, owner, &HOST, false, 1, &REVEALER);
        g.players[owner].battle.retain(|i| i.iid == 20);
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
        assert_eq!(step, StepResult::AwaitDecision);
        assert!(
            e.game()
                .owned_reveals
                .iter()
                .flatten()
                .any(|batch| !batch.slots.is_empty())
        );
        let saved = serde_json::to_value(e.game()).expect("actual publicly paused reveal");
        fn retire(value: &mut serde_json::Value) -> usize {
            let mut changed = 0;
            match value {
                serde_json::Value::Object(map) => {
                    changed += usize::from(map.remove("facedown_digivolution").is_some());
                    for v in map.values_mut() {
                        changed += retire(v);
                    }
                }
                serde_json::Value::Array(rows) => {
                    for v in rows {
                        changed += retire(v);
                    }
                }
                _ => {}
            }
            changed
        }
        let mut old = saved.clone();
        assert!(retire(&mut old) > 0);
        let restored: Game = serde_json::from_value(old)
            .expect("old revealed CardInstance departure defaults to unknown");
        assert!(restored == *e.game());
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[owner].hand.len(), 1);
        assert_eq!(e.committed().players[owner].deck.len(), 9);
    }
}

#[test]
fn a_public_breeding_trash_request_is_refused_and_cannot_trigger_a_battle_observer() {
    let r = registry();
    for owner in 0..2 {
        let mut g = setup(owner, owner, &HOST, true, 1, &TRASH);
        g.players[owner].battle.retain(|i| i.iid == 2 || i.iid == 3);
        g.players[owner].breeding = vec![
            Instance::new(1, vec![BREED_TRASH.number.into()])
                .with_facedown_digivolution(vec![FILL.number.into()]),
        ];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 1 }));
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[owner].trash.len(), 0);
        assert_eq!(
            e.committed().players[owner].breeding[0]
                .face_down_ids()
                .len(),
            1
        );
        assert_eq!(e.committed().players[owner].deck.len(), 10);
        assert_eq!(e.committed().players[owner].hand.len(), 0);
        assert!(
            e.refusals()
                .iter()
                .any(|r| r.reason == FailReason::NotEligible)
        );
    }
}
