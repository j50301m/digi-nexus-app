use crate::cards::prelude::*;
use crate::state_selection_test_support::{answer, input};

static FILL: CardDef = CardDef {
    number: "T588-FILL",
    name: "Fill",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    ..CardDef::EMPTY
};
static ALLY: CardDef = CardDef {
    number: "T588-ALLY",
    name: "Ally",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    ..CardDef::EMPTY
};
static SECURITY: CardDef = CardDef {
    number: "T588-SECURITY",
    name: "Security Tamer",
    card_type: CardType::Tamer,
    ..CardDef::EMPTY
};
static EVOLVING_ATTACKER: CardDef = CardDef {
    number: "T588-EVOLVING",
    name: "Evolving attacker",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |target| {
                    Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
                        controller: ctx.controller,
                        target,
                        trash_index: 0,
                        payment: Payment::WithoutPaying,
                        requirements: crate::effect_evolution::EvolutionRef::test_mode(
                            crate::RequirementMode::RESPECT,
                        )
                        .mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }])
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};

fn game(seat: Pid) -> Game {
    let mut game = Game::new();
    game.turn = seat;
    game.phase = Phase::Main;
    game.turn_count = 5;
    game.memory = if seat == 0 { 5 } else { -5 };
    game.next_iid = 100;
    for player in &mut game.players {
        player.deck = vec![FILL.number.into(); 12];
        player.security = vec![SecCard::down(SECURITY.number.into()); 5];
    }
    game
}

fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, mut step: StepResult) {
    for _ in 0..48 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let decision = engine.decision().expect("actual attack decision");
        let choice = if decision.prompt.intent == PickIntent::Block {
            Answer::Iids(vec![])
        } else if matches!(decision.kind, DecisionKind::ChoosePendingEffect { .. }) {
            Answer::Number(0)
        } else {
            crate::card_test_choices::first_complete_selection(&decision.kind)
        };
        step = answer(engine, registry, choice);
    }
    assert_eq!(step, StepResult::Idle);
}

#[test]
fn q7089_formal_p209_gained_after_declaration_cannot_use_alliance_on_this_attack() {
    let registry = Registry::new(vec![
        &FILL,
        &ALLY,
        &SECURITY,
        &EVOLVING_ATTACKER,
        &crate::cards::card_p_209::CARD,
    ]);
    for seat in 0..2 {
        let mut state = game(seat);
        state.players[seat].battle = vec![
            Instance::new(1, vec![EVOLVING_ATTACKER.number.into()]),
            Instance::new(2, vec![ALLY.number.into()]),
        ];
        state.players[seat].trash = vec!["P-209".into()];
        let mut engine = Engine::new(state, &registry);
        assert!(!crate::has_keyword(
            engine.game(),
            &registry,
            1,
            Property::Alliance
        ));
        let step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
        );
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[seat].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("P-209")
        );
        assert!(crate::has_keyword(
            engine.game(),
            &registry,
            1,
            Property::Alliance
        ));
        assert!(
            !engine.committed().players[seat].battle[1].suspended,
            "new Alliance must wait for a later attack"
        );
        assert_eq!(engine.committed().players[1 - seat].security.len(), 4);
    }
}

static LATE_ALLIANCE: CardDef = CardDef {
    number: "T588-LATE-ALLIANCE",
    name: "Late Alliance",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |target| {
                    Outcome::Sequence(vec![Op::GrantKeyword {
                        targets: vec![target],
                        keyword: Kw::Alliance,
                        duration: Duration::ThisTurn,
                    }])
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
static LATE_RAID: CardDef = CardDef {
    number: "T588-LATE-RAID",
    name: "Late Raid",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |target| {
                    Outcome::Sequence(vec![Op::GrantKeyword {
                        targets: vec![target],
                        keyword: Kw::Raid,
                        duration: Duration::ThisTurn,
                    }])
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
static RAID: CardDef = CardDef {
    number: "T588-RAID",
    name: "Raid",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    properties: &[Property::Raid],
    ..CardDef::EMPTY
};
static EVOLVING_ALLIANCE: CardDef = CardDef {
    number: "T588-EVOLVING-ALLIANCE",
    name: "Evolving Alliance",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    properties: &[Property::Alliance],
    effects: EVOLVING_ATTACKER.effects,
    ..CardDef::EMPTY
};
static ENEMY: CardDef = CardDef {
    number: "T588-ENEMY",
    name: "Enemy",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    ..CardDef::EMPTY
};

#[test]
fn attack_effect_grants_do_not_create_a_late_alliance_or_raid_trigger() {
    let registry = Registry::new(vec![
        &FILL,
        &ALLY,
        &SECURITY,
        &LATE_ALLIANCE,
        &LATE_RAID,
        &ENEMY,
    ]);
    for seat in 0..2 {
        for source in [LATE_ALLIANCE.number, LATE_RAID.number] {
            let mut state = game(seat);
            state.players[seat].battle = vec![
                Instance::new(1, vec![source.into()]),
                Instance::new(2, vec![ALLY.number.into()]),
            ];
            state.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
            let mut engine = Engine::new(state, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step);
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                1,
                if source == LATE_ALLIANCE.number {
                    Property::Alliance
                } else {
                    Property::Raid
                }
            ));
            assert!(!engine.committed().players[seat].battle[1].suspended);
            assert_eq!(engine.committed().players[1 - seat].security.len(), 4);
            assert_eq!(engine.committed().players[1 - seat].battle.len(), 1);
        }
    }
}

#[test]
fn printed_alliance_and_raid_still_process_their_real_payment_and_target() {
    let registry = Registry::new(vec![
        &FILL,
        &ALLY,
        &SECURITY,
        &RAID,
        &ENEMY,
        &crate::cards::card_p_209::CARD,
    ]);
    for seat in 0..2 {
        for raid in [false, true] {
            let mut state = game(seat);
            state.players[seat].battle = vec![
                Instance::new(
                    1,
                    vec![if raid {
                        RAID.number.into()
                    } else {
                        "P-209".into()
                    }],
                ),
                Instance::new(2, vec![ALLY.number.into()]),
            ];
            state.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
            let mut engine = Engine::new(state, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step);
            assert_eq!(engine.committed().players[seat].battle[1].suspended, !raid);
            assert_eq!(
                engine.committed().players[1 - seat].security.len(),
                if raid { 5 } else { 3 }
            );
            assert_eq!(
                engine.committed().players[1 - seat].battle.len(),
                usize::from(!raid)
            );
        }
    }
}

#[test]
fn the_player_can_choose_alliance_before_evolution_or_lose_the_original_source_by_evolving_first() {
    let registry = Registry::new(vec![
        &FILL,
        &ALLY,
        &SECURITY,
        &EVOLVING_ALLIANCE,
        &crate::cards::card_p_209::CARD,
    ]);
    for seat in 0..2 {
        for alliance_first in [false, true] {
            let mut state = game(seat);
            state.players[seat].battle = vec![
                Instance::new(1, vec![EVOLVING_ALLIANCE.number.into()]),
                Instance::new(2, vec![ALLY.number.into()]),
            ];
            state.players[seat].trash = vec!["P-209".into()];
            let mut engine = Engine::new(state, &registry);
            let mut step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            let mut ordered = false;
            for _ in 0..48 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let decision = engine.decision().expect("actual ordered attack effects");
                let choice = if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                    ordered = true;
                    let index = options
                        .iter()
                        .position(|option| {
                            (option.keyword.as_deref() == Some("Alliance")) == alliance_first
                        })
                        .expect("named original effect or keyword");
                    Answer::Number(index as i32)
                } else if decision.prompt.intent == PickIntent::Block {
                    Answer::Iids(vec![])
                } else {
                    crate::card_test_choices::first_complete_selection(&decision.kind)
                };
                step = answer(&mut engine, &registry, choice);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(ordered);
            assert_eq!(
                engine.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some("P-209")
            );
            assert_eq!(
                engine.committed().players[seat].battle[1].suspended,
                alliance_first
            );
            assert_eq!(
                engine.committed().players[1 - seat].security.len(),
                if alliance_first { 3 } else { 4 }
            );
        }
    }
}

static LATE_EXTRA: CardDef = CardDef {
    number: "T588-LATE-EXTRA",
    name: "Late extra",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    properties: &[Property::Alliance],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |target| {
                    Outcome::Sequence(vec![Op::GrantAllianceExtra {
                        targets: vec![target],
                        count: 1,
                        duration: Duration::ThisTurn,
                    }])
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
static READY: CardDef = CardDef {
    number: "T588-READY",
    name: "Ready",
    card_type: CardType::Tamer,
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(
                    (1..=4)
                        .map(|iid| Op::Unsuspend {
                            iid: ctx.game.test_reference(iid),
                        })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};
static TAOMON: CardDef = CardDef {
    number: "T588-TAOMON",
    name: "タオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    ..CardDef::EMPTY
};

#[test]
fn an_extra_copy_gained_during_the_attack_waits_but_remains_available_for_the_next_attack() {
    let registry = Registry::new(vec![&FILL, &ALLY, &SECURITY, &LATE_EXTRA, &READY]);
    for seat in 0..2 {
        let mut state = game(seat);
        state.players[seat].battle = vec![
            Instance::new(1, vec![LATE_EXTRA.number.into()]),
            Instance::new(2, vec![ALLY.number.into()]),
            Instance::new(3, vec![ALLY.number.into()]),
            Instance::new(10, vec![READY.number.into()]),
        ];
        let mut engine = Engine::new(state, &registry);
        let step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
        );
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[seat].battle[1].suspended);
        assert!(!engine.committed().players[seat].battle[2].suspended);
        assert_eq!(engine.committed().players[1 - seat].security.len(), 3);
        let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 10 }));
        finish(&mut engine, &registry, step);
        let step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
        );
        finish(&mut engine, &registry, step);
        assert!(engine.committed().players[seat].battle[1].suspended);
        assert!(engine.committed().players[seat].battle[2].suspended);
        assert_eq!(engine.committed().players[1 - seat].security.len(), 0);
        let step = input(&mut engine, &registry, Ok(Action::Pass));
        finish(&mut engine, &registry, step);
        assert_eq!(engine.committed().turn, 1 - seat);
        assert!(
            !engine.committed().players[seat].battle[0]
                .buffs
                .iter()
                .any(|b| matches!(b.kind, crate::BuffKind::AllianceExtra(_))),
            "the extra copies expire when their turn ends"
        );
    }
}

#[test]
fn formal_trinity_copies_allow_assistant_derived_dp_before_the_next_copy_and_last_for_the_turn() {
    let registry = Registry::new(vec![
        &FILL,
        &ALLY,
        &SECURITY,
        &READY,
        &TAOMON,
        &crate::cards::card_bt19_091::CARD,
        &crate::cards::card_ex4_057::CARD,
        &crate::cards::card_ex4_033::CARD,
        &crate::cards::card_bt19_wargrowlmontoken::CARD,
        &crate::cards::card_bt19_rapidmontoken::CARD,
        &crate::cards::card_bt19_taomontoken::CARD,
    ]);
    for seat in 0..2 {
        let mut state = game(seat);
        state.memory = if seat == 0 { 10 } else { -10 };
        state.players[seat].hand = vec!["BT19-091".into()];
        state.players[seat].battle = vec![
            Instance::new(1, vec!["EX4-057".into()]),
            Instance::new(2, vec!["EX4-033".into()]),
            Instance::new(3, vec![ALLY.number.into()]),
            Instance::new(4, vec![TAOMON.number.into()]),
            Instance::new(10, vec![READY.number.into()]),
        ];
        state.players[1 - seat].security = vec![SecCard::down(SECURITY.number.into()); 10];
        let mut engine = Engine::new(state, &registry);
        let mut step = input(
            &mut engine,
            &registry,
            Ok(Action::UseOption {
                player: seat,
                hand_idx: 0,
            }),
        );
        let mut payments = 0;
        let mut derived = false;
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().expect("actual Trinity attack");
            let choice = if matches!(decision.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if decision.prompt.label.as_ref()
                == Some(&crate::decision::prompt::catalog::bt19_091::ALLIANCE_PICK)
            {
                Answer::Iids(vec![1])
            } else if decision.prompt.label.as_ref()
                == Some(&crate::decision::prompt::catalog::ex4_033::BUFF_PROMPT)
            {
                assert_eq!(
                    payments, 1,
                    "derived Assistant effect must precede the second copy"
                );
                derived = true;
                Answer::Iids(vec![3])
            } else if decision.prompt.intent == PickIntent::MayActivate {
                let target = [2, 3, 4][payments];
                payments += 1;
                if payments == 2 {
                    assert!(derived);
                    assert_eq!(crate::effective_dp(engine.game(), &registry, 3), 11000);
                }
                Answer::Iids(vec![target])
            } else if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(&mut engine, &registry, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            payments, 3,
            "printed Alliance plus two turn-long granted copies"
        );
        assert_eq!(engine.committed().players[1 - seat].security.len(), 6);
        let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 10 }));
        finish(&mut engine, &registry, step);
        let mut step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
        );
        let mut payments = 0;
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().expect("actual second attack");
            let choice = if matches!(decision.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if decision.prompt.label.as_ref()
                == Some(&crate::decision::prompt::catalog::ex4_033::BUFF_PROMPT)
            {
                Answer::Iids(vec![3])
            } else if decision.prompt.intent == PickIntent::MayActivate {
                let target = [2, 3, 4][payments];
                payments += 1;
                Answer::Iids(vec![target])
            } else if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(&mut engine, &registry, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(payments, 3, "all copies remain for the second attack");
        assert_eq!(engine.committed().players[1 - seat].security.len(), 2);
    }
}

static LOSS_REGAIN: CardDef = CardDef {
    number: "T588-LOSS-REGAIN",
    name: "Controlled ordinary evolutions",
    card_type: CardType::Digimon,
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |target| {
                    Outcome::Sequence(vec![
                        Op::EffectDigivolveFromHand {
                            controller: ctx.controller,
                            target: target.clone(),
                            hand_index: 0,
                            payment: Payment::WithoutPaying,
                            requirements: crate::effect_evolution::EvolutionRef::test_mode(
                                crate::RequirementMode::RESPECT,
                            )
                            .mode(),
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        },
                        Op::EffectDigivolveFromHand {
                            controller: ctx.controller,
                            target,
                            hand_index: 0,
                            payment: Payment::WithoutPaying,
                            requirements: crate::effect_evolution::EvolutionRef::test_mode(
                                crate::RequirementMode::RESPECT,
                            )
                            .mode(),
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        },
                    ])
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
static IMMUNE_ALLY: CardDef = CardDef {
    number: "T588-IMMUNE-ALLY",
    name: "Other Digimon effects immunity",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(3),
    dp: CardNumber::new(7000),
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Immune(Immunity::OtherEffectsOfType(
                CardType::Digimon,
            ))],
        },
    }],
    ..CardDef::EMPTY
};

#[test]
fn a_persistent_attack_keyword_lost_then_regained_inside_one_effect_cannot_revive_its_old_pending()
{
    let registry = Registry::new(vec![
        &FILL,
        &ALLY,
        &SECURITY,
        &LOSS_REGAIN,
        &crate::cards::card_bt26_038::CARD,
        &crate::cards::card_bt26_043::CARD,
        &crate::cards::card_bt26_047::CARD,
        &crate::cards::card_bt26_045::CARD,
    ]);
    for seat in 0..2 {
        let mut state = game(seat);
        state.players[seat].battle = vec![
            Instance::new(1, vec![LOSS_REGAIN.number.into(), "BT26-038".into()]),
            Instance::new(2, vec![ALLY.number.into()]),
            Instance::new(3, vec!["BT26-045".into()]),
        ];
        state.players[seat].hand = vec!["BT26-043".into(), "BT26-047".into()];
        let mut engine = Engine::new(state, &registry);
        assert!(crate::has_keyword(
            engine.game(),
            &registry,
            1,
            Property::Alliance
        ));
        let mut step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
        );
        let mut selected_control = false;
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().expect("actual original attack window");
            let choice = if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                let index = if selected_control {
                    0
                } else {
                    selected_control = true;
                    options
                        .iter()
                        .position(|o| o.inherited_from.as_deref() == Some(LOSS_REGAIN.number))
                        .expect("controlled ordinary evolutions first")
                };
                Answer::Number(index as i32)
            } else if matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(&mut engine, &registry, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(selected_control);
        assert_eq!(
            engine.committed().players[seat].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("BT26-047")
        );
        assert!(crate::has_keyword(
            engine.game(),
            &registry,
            1,
            Property::Alliance
        ));
        assert!(
            !engine.committed().players[seat].battle[1].suspended,
            "the lost declaration copy cannot be revived by the same aura"
        );
        assert_eq!(engine.committed().players[1 - seat].security.len(), 4);
    }
}

#[test]
fn alliance_cannot_pay_with_a_digimon_unaffected_by_this_other_digimon_source() {
    let registry = Registry::new(vec![
        &FILL,
        &ALLY,
        &IMMUNE_ALLY,
        &SECURITY,
        &crate::cards::card_p_209::CARD,
    ]);
    for seat in 0..2 {
        for case in 0..5 {
            let blocked = matches!(case, 1 | 4);
            let mut state = game(seat);
            state.players[seat].battle = vec![
                Instance::new(1, vec!["P-209".into()]),
                Instance::new(
                    2,
                    vec![if case == 1 {
                        IMMUNE_ALLY.number.into()
                    } else {
                        ALLY.number.into()
                    }],
                ),
            ];
            match case {
                2 | 3 => state.players[seat].battle[1].buffs.push(crate::Buff::rule(
                    crate::BuffKind::Immune(if case == 2 {
                        Immunity::OtherEffectsOfType(CardType::Option)
                    } else {
                        Immunity::OpponentDigimonEffects
                    }),
                    crate::DurationData::Permanent,
                )),
                4 => state.players[seat].battle[1].buffs.push(crate::Buff::rule(
                    crate::BuffKind::Restrict(Restriction::Suspend),
                    crate::DurationData::Permanent,
                )),
                _ => {}
            }
            let mut engine = Engine::new(state, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            if blocked {
                assert_eq!(
                    step,
                    StepResult::Idle,
                    "an unpayable optional cost is not offered"
                );
            }
            finish(&mut engine, &registry, step);
            assert_eq!(
                engine.committed().players[seat].battle[1].suspended,
                !blocked
            );
            assert_eq!(
                engine.committed().players[1 - seat].security.len(),
                if blocked { 4 } else { 3 }
            );
        }
    }
}

static SUSPENDED_REDUCER: CardDef = CardDef {
    number: "T588-SUSPENDED-REDUCER",
    name: "Suspended DP reducer",
    card_type: CardType::Tamer,
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, instance| instance.suspended()),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(-5000)],
        },
    }],
    ..CardDef::EMPTY
};
static DATA_TAMER: CardDef = CardDef {
    number: "T588-DATA-TAMER",
    name: "Data Squad Tamer",
    card_type: CardType::Tamer,
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::DATA_SQUAD],
    ..CardDef::EMPTY
};
static AVIAN: CardDef = CardDef {
    number: "T588-AVIAN",
    name: "Avian",
    card_type: CardType::Digimon,
    play_cost: CardNumber::new(3),
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    traits: &[TypeTrait::AVIAN],
    ..CardDef::EMPTY
};

#[test]
fn alliance_suspension_and_its_rule_deletion_share_the_turn_players_first_window() {
    let registry = Registry::new(vec![
        &FILL,
        &SECURITY,
        &SUSPENDED_REDUCER,
        &DATA_TAMER,
        &AVIAN,
        &crate::cards::card_p_209::CARD,
        &crate::cards::card_ex4_033::CARD,
        &crate::cards::card_bt26_005::CARD,
        &crate::cards::card_bt26_049::CARD,
    ]);
    for seat in 0..2 {
        let mut state = game(seat);
        state.players[seat].battle = vec![
            Instance::new(1, vec!["P-209".into()]),
            Instance::new(2, vec!["BT26-005".into(), "EX4-033".into()]),
            Instance::new(3, vec![DATA_TAMER.number.into()]),
        ];
        state.players[seat].battle[2]
            .stack
            .insert(0, StackCard::down(FILL.number.into()));
        state.players[seat].trash = vec![AVIAN.number.into()];
        state.players[1 - seat].battle = vec![
            Instance::new(20, vec!["BT26-049".into()]),
            Instance::new(21, vec![SUSPENDED_REDUCER.number.into()]),
        ];
        state.players[1 - seat].hand = vec![DATA_TAMER.number.into()];
        let mut engine = Engine::new(state, &registry);
        let mut step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
        );
        for _ in 0..8 {
            assert_eq!(step, StepResult::AwaitDecision);
            let decision = engine.decision().expect("the actual Alliance payment path");
            if decision.prompt.intent == PickIntent::MayActivate {
                break;
            }
            let choice = match &decision.kind {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChoosePendingEffect { options } => Answer::Number(
                    options
                        .iter()
                        .position(|o| o.keyword.as_deref() == Some("Alliance"))
                        .expect("the declared Alliance copy") as i32,
                ),
                other => panic!("unexpected pre-payment decision: {other:?}"),
            };
            step = answer(&mut engine, &registry, choice);
        }
        assert_eq!(
            engine.decision().unwrap().prompt.intent,
            PickIntent::MayActivate
        );
        let step = answer(&mut engine, &registry, Answer::Iids(vec![2]));
        assert_eq!(step, StepResult::AwaitDecision);
        let first = engine
            .decision()
            .expect("the rule-deletion and suspension reactions");
        assert_eq!(
            first.chooser, seat,
            "Pinamon is the turn player's simultaneous reaction"
        );
        finish(&mut engine, &registry, step);
        assert!(
            engine.committed().players[seat]
                .battle
                .iter()
                .all(|i| i.iid != 2)
        );
        assert_eq!(engine.committed().players[1 - seat].security.len(), 3);
    }
}

#[test]
fn extra_alliance_legacy_ids_are_repaired_above_existing_grants_and_survive_restore() {
    let registry = Registry::new(vec![&FILL, &SECURITY]);
    for seat in 0..2 {
        let mut state = game(seat);
        state.players[seat].battle = vec![Instance::new(1, vec![FILL.number.into()])];
        let mut existing = crate::Buff::rule(
            crate::BuffKind::Keyword(Kw::Alliance),
            crate::DurationData::ThisTurn,
        );
        existing.keyword_id = 77;
        state.players[seat].battle[0].buffs = vec![
            existing,
            crate::Buff::rule(
                crate::BuffKind::AllianceExtra(2),
                crate::DurationData::ThisTurn,
            ),
            crate::Buff::rule(
                crate::BuffKind::AllianceExtra(1),
                crate::DurationData::ThisTurn,
            ),
        ];
        state.next_grant_id = 5;
        let mut engine = Engine::new(state, &registry);
        let ids: Vec<_> = engine.committed().players[seat].battle[0]
            .buffs
            .iter()
            .map(|b| b.keyword_id)
            .collect();
        assert_eq!(ids, vec![77, 78, 79]);
        assert_eq!(engine.committed().next_grant_id, 80);
        let copies: Vec<_> =
            crate::state::keyword_abilities(crate::Board::full(engine.game(), seat), &registry, 1)
                .into_iter()
                .filter(|a| a.property == Property::Alliance)
                .map(|a| a.copy)
                .collect();
        assert_eq!(
            copies,
            vec![
                crate::state::KeywordCopy::Buff {
                    host: 1,
                    id: 77,
                    index: 0
                },
                crate::state::KeywordCopy::Buff {
                    host: 1,
                    id: 78,
                    index: 0
                },
                crate::state::KeywordCopy::Buff {
                    host: 1,
                    id: 78,
                    index: 1
                },
                crate::state::KeywordCopy::Buff {
                    host: 1,
                    id: 79,
                    index: 0
                },
            ]
        );
        let step = input(
            &mut engine,
            &registry,
            Ok(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
        );
        finish(&mut engine, &registry, step);
        assert_eq!(
            engine.committed().players[seat].battle[0]
                .buffs
                .iter()
                .filter(|b| matches!(b.kind, crate::BuffKind::AllianceExtra(_)))
                .count(),
            2
        );
    }
}

#[test]
fn extra_alliance_duplicate_or_exhausted_grant_identity_fails_without_committing() {
    let registry = Registry::new(vec![&FILL, &SECURITY]);
    for seat in 0..2 {
        for exhausted in [false, true] {
            let mut state = game(seat);
            state.players[seat].battle = vec![Instance::new(1, vec![FILL.number.into()])];
            let mut first = crate::Buff::rule(
                crate::BuffKind::AllianceExtra(1),
                crate::DurationData::ThisTurn,
            );
            first.keyword_id = if exhausted { u64::MAX } else { 12 };
            state.players[seat].battle[0].buffs = vec![first.clone(), first];
            let mut engine = Engine::new(state, &registry);
            let before = serde_json::to_value(engine.committed()).unwrap();
            let snapshot = serde_json::to_vec(&engine.snapshot()).unwrap();
            let mut restored =
                Engine::restore(serde_json::from_slice(&snapshot).unwrap(), &registry);
            let action = Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            };
            assert_eq!(
                engine.act(action.clone()),
                StepResult::Failed(crate::EngineFault::InvalidCardIdentity)
            );
            assert_eq!(
                restored.act(action),
                StepResult::Failed(crate::EngineFault::InvalidCardIdentity)
            );
            assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
            assert_eq!(serde_json::to_value(restored.committed()).unwrap(), before);
            assert!(engine.events().is_empty());
        }
    }
}

#[test]
fn legacy_buff_copy_defaults_its_ordinal_and_attack_keywords_map_all_identity_references() {
    use crate::internals::loop_references::{LoopReference, ReferenceGraph};
    use crate::state::{KeywordCopy, PendingKind};
    let legacy: KeywordCopy = serde_json::from_str(r#"{"Buff":{"host":5,"id":17}}"#).unwrap();
    assert_eq!(
        legacy,
        KeywordCopy::Buff {
            host: 5,
            id: 17,
            index: 0
        }
    );
    for raid in [false, true] {
        for index in [0, 1] {
            let copy = KeywordCopy::Buff {
                host: 5,
                id: 17,
                index,
            };
            let kind = if raid {
                PendingKind::Raid {
                    attack_id: 29,
                    copy,
                    active_at: ActiveAt::Granted,
                }
            } else {
                PendingKind::Alliance {
                    attack_id: 29,
                    copy,
                    active_at: ActiveAt::Granted,
                }
            };
            assert_eq!(
                ReferenceGraph::capture(&kind).unwrap().occurrences,
                vec![
                    LoopReference::Attack(29),
                    LoopReference::Instance(5),
                    LoopReference::Grant(17)
                ]
            );
            let saved = serde_json::to_value(&kind).unwrap();
            assert_eq!(
                serde_json::from_value::<PendingKind>(saved.clone()).unwrap(),
                kind
            );
            assert_eq!(
                saved[if raid { "Raid" } else { "Alliance" }]["copy"]["Buff"]["index"],
                index
            );
        }
    }
}

static DECLARATION_AURA: CardDef = CardDef {
    number: "T588-DECLARATION-AURA",
    name: "Suspended recipient Alliance",
    card_type: CardType::Tamer,
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourInstanceMatching(|_, instance| instance.suspended()),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Alliance)],
        },
    }],
    ..CardDef::EMPTY
};
#[test]
fn attack_declaration_suspension_can_establish_the_captured_persistent_keyword() {
    let registry = Registry::new(vec![&FILL, &ALLY, &SECURITY, &DECLARATION_AURA]);
    for seat in 0..2 {
        for aura in [false, true] {
            let mut state = game(seat);
            state.players[seat].battle = vec![
                Instance::new(1, vec![FILL.number.into()]),
                Instance::new(2, vec![ALLY.number.into()]),
            ];
            if aura {
                state.players[seat]
                    .battle
                    .push(Instance::new(3, vec![DECLARATION_AURA.number.into()]));
            }
            let mut engine = Engine::new(state, &registry);
            assert!(!crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Alliance
            ));
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step);
            assert_eq!(engine.committed().players[seat].battle[1].suspended, aura);
            assert_eq!(
                engine.committed().players[1 - seat].security.len(),
                if aura { 3 } else { 4 }
            );
        }
    }
}
static PARENT_TAIL: CardDef = CardDef {
    number: "T588-PARENT-TAIL",
    name: "Controlled effect attack with a later grant",
    card_type: CardType::Digimon,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |me| {
                    Outcome::Sequence(vec![
                        Op::ForceAttack {
                            attacker: me.clone(),
                            end_of_turn: false,
                            suspend: true,
                            digimon_only: false,
                        },
                        Op::GrantKeyword {
                            targets: vec![me.clone()],
                            keyword: Kw::Alliance,
                            duration: Duration::ThisTurn,
                        },
                        Op::GrantKeyword {
                            targets: vec![me],
                            keyword: Kw::Raid,
                            duration: Duration::ThisTurn,
                        },
                        Op::Draw {
                            player: ctx.controller,
                            n: 1,
                        },
                    ])
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
#[test]
fn an_effect_attack_captures_its_original_copy_before_its_parent_tail_grants_new_keywords() {
    let registry = Registry::new(vec![&FILL, &ALLY, &SECURITY, &PARENT_TAIL, &ENEMY]);
    for seat in 0..2 {
        for held in [false, true] {
            let mut state = game(seat);
            state.players[seat].battle = vec![
                Instance::new(1, vec![PARENT_TAIL.number.into()]),
                Instance::new(2, vec![ALLY.number.into()]),
            ];
            if held {
                state.players[seat].battle[0].buffs.push(crate::Buff::rule(
                    crate::BuffKind::Keyword(Kw::Alliance),
                    crate::DurationData::ThisTurn,
                ));
            }
            state.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
            let mut engine = Engine::new(state, &registry);
            let step = input(&mut engine, &registry, Ok(Action::ActivateMain { iid: 1 }));
            finish(&mut engine, &registry, step);
            assert_eq!(engine.committed().players[seat].battle[1].suspended, held);
            assert_eq!(
                engine.committed().players[1 - seat].security.len(),
                if held { 3 } else { 4 }
            );
            assert_eq!(
                engine.committed().players[1 - seat].battle.len(),
                1,
                "the parent's late Raid cannot retarget this attack"
            );
            assert_eq!(
                engine.committed().players[seat].hand.len(),
                1,
                "the parent tail actually ran"
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Alliance
            ));
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Raid
            ));
        }
    }
}
static REPLACING_GRANT: CardDef = CardDef {
    number: "T588-REPLACING-GRANT",
    name: "Controlled source dormancy and replacement",
    card_type: CardType::Digimon,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if ctx.game.own_hand().is_empty() {
                    return Ok(Outcome::Nothing);
                }
                Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |me| {
                    Outcome::Sequence(vec![
                        Op::GrantImmunity {
                            targets: vec![me.clone()],
                            immunity: Immunity::OpponentOptionEffects,
                            duration: Duration::ThisTurn,
                        },
                        Op::GrantKeyword {
                            targets: vec![me],
                            keyword: Kw::Alliance,
                            duration: Duration::ThisTurn,
                        },
                    ])
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
#[test]
fn a_new_same_name_grant_cannot_replace_the_declarations_now_dormant_original_source() {
    let registry = Registry::new(vec![&FILL, &ALLY, &SECURITY, &REPLACING_GRANT]);
    for seat in 0..2 {
        for replace in [false, true] {
            let mut state = game(seat);
            state.players[seat].battle = vec![
                Instance::new(1, vec![REPLACING_GRANT.number.into()]),
                Instance::new(2, vec![ALLY.number.into()]),
            ];
            state.players[seat].battle[0]
                .buffs
                .push(crate::Buff::from_effect(
                    crate::BuffKind::Keyword(Kw::Alliance),
                    crate::DurationData::ThisTurn,
                    Some(crate::EffectProvenance {
                        source_iid: None,
                        granter: 1 - seat,
                        source_types: crate::EffectTypeSet::of(crate::EffectType::Option),
                    }),
                ));
            if replace {
                state.players[seat].hand = vec![FILL.number.into()];
            }
            let mut engine = Engine::new(state, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut engine, &registry, step);
            assert_eq!(
                engine.committed().players[seat].battle[1].suspended,
                !replace
            );
            assert_eq!(
                engine.committed().players[1 - seat].security.len(),
                if replace { 4 } else { 3 }
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Alliance
            ));
            if replace {
                let grants: Vec<_> = engine.committed().players[seat].battle[0]
                    .buffs
                    .iter()
                    .filter(|b| matches!(b.kind, crate::BuffKind::Keyword(Kw::Alliance)))
                    .map(|b| b.keyword_id)
                    .collect();
                assert_eq!(grants.len(), 2);
                assert_ne!(grants[0], grants[1]);
            }
        }
    }
}

#[test]
fn skipped_attack_keyword_batch_has_no_payment_or_retarget_questions_but_keeps_the_attack() {
    let registry = Registry::new(vec![&FILL, &ALLY, &SECURITY, &LATE_EXTRA, &RAID, &ENEMY]);
    for seat in 0..2 {
        for raid in [false, true] {
            let mut state = game(seat);
            state.players[seat].battle = vec![
                Instance::new(
                    1,
                    vec![if raid { RAID.number } else { LATE_EXTRA.number }.into()],
                ),
                Instance::new(2, vec![ALLY.number.into()]),
            ];
            state.players[seat].battle[0].buffs.push(crate::Buff::rule(
                crate::BuffKind::Keyword(if raid { Kw::Raid } else { Kw::Alliance }),
                crate::DurationData::ThisTurn,
            ));
            state.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
            let mut engine = Engine::new(state, &registry);
            let step = input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            assert_eq!(step, StepResult::AwaitDecision);
            let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind
            else {
                panic!("actual keyword batch")
            };
            let size = options.len();
            let step = answer(&mut engine, &registry, Answer::Number(size as i32 + 1));
            assert_eq!(
                step,
                StepResult::AwaitDecision,
                "skipping optional activation does not choose the order"
            );
            let step = answer(&mut engine, &registry, Answer::Number(size as i32));
            assert_eq!(
                step,
                StepResult::Idle,
                "default order must respect the skipped keyword batch"
            );
            assert!(!engine.committed().players[seat].battle[1].suspended);
            assert_eq!(engine.committed().players[1 - seat].battle.len(), 1);
            assert_eq!(engine.committed().players[1 - seat].security.len(), 4);
        }
    }
}

#[test]
fn skipped_end_turn_keyword_batch_has_no_attack_or_payment_questions() {
    static ENDERS: CardDef = CardDef {
        number: "T588-ENDERS",
        name: "Controlled end-turn keywords",
        card_type: CardType::Digimon,
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        properties: &[
            Property::Vortex,
            Property::Overclock {
                trait_: "パペット型",
            },
            Property::Execute,
            Property::Engage,
        ],
        ..CardDef::EMPTY
    };
    let registry = Registry::new(vec![&FILL, &SECURITY, &ENDERS, &ENEMY]);
    for seat in 0..2 {
        let mut state = game(seat);
        state.players[seat].battle = vec![Instance::new(1, vec![ENDERS.number.into()])];
        state.players[1 - seat].battle =
            vec![Instance::new(20, vec![ENEMY.number.into()]).with_suspended(true)];
        let mut engine = Engine::new(state, &registry);
        let step = input(&mut engine, &registry, Ok(Action::Pass));
        assert_eq!(step, StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind else {
            panic!("actual four keyword batch")
        };
        assert_eq!(options.len(), 4);
        let size = options.len();
        let step = answer(&mut engine, &registry, Answer::Number(size as i32 + 1));
        assert_eq!(step, StepResult::AwaitDecision);
        let step = answer(&mut engine, &registry, Answer::Number(size as i32));
        assert_eq!(step, StepResult::Idle);
        assert_eq!(engine.committed().turn, 1 - seat);
        assert_eq!(engine.committed().players[seat].battle.len(), 1);
        assert_eq!(engine.committed().players[1 - seat].battle.len(), 1);
        assert_eq!(engine.committed().players[1 - seat].security.len(), 5);
    }
}
