use crate::*;

const CARD: CardDef = CardDef {
    number: "L432-CARD",
    name: "素材",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    ..CardDef::EMPTY
};
static GATE: PromptRef =
    PromptRef::new("Prevent leaving?", "離れない？", "防止離場？", "防止离场？");
const PREVENT: CardDef = CardDef {
    number: "L432-PREVENT",
    name: "素材",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::WouldLeave,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                Ok(if ctx.activation_gate(&GATE)? {
                    crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![],
                        replace: crate::ReplaceData::PreventLeave,
                    })
                } else {
                    crate::OutcomeData::Nothing
                })
            },
        },
    )],
    ..CardDef::EMPTY
};
static DRIVER: CardDef = CardDef {
    number: "L432-DRIVER",
    name: "実行",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(2),
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let op = match ctx.self_iid.clone() {
                    Some(expected_instance)
                        if expected_instance.eq(&ctx.game.test_reference(1)) =>
                    {
                        crate::OpData::PlaceUnderAsDigivolution {
                            source: ctx.game.test_reference(100),
                            host: ctx.game.test_reference(101),
                        }
                    }
                    Some(expected_instance)
                        if expected_instance.eq(&ctx.game.test_reference(2)) =>
                    {
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(100),
                        }
                    }
                    Some(expected_instance)
                        if expected_instance.eq(&ctx.game.test_reference(3)) =>
                    {
                        crate::OpData::ReturnToDeckBottom {
                            iid: ctx.game.test_reference(100),
                            top: false,
                        }
                    }
                    Some(expected_instance)
                        if expected_instance.eq(&ctx.game.test_reference(4)) =>
                    {
                        crate::OpData::FieldToSecurity {
                            iid: ctx.game.test_reference(100),
                            top: false,
                            face_up: false,
                        }
                    }
                    _ => crate::OpData::Delete {
                        iid: ctx.game.test_reference(100),
                    },
                };
                Ok(crate::OutcomeData::then_sequence(vec![op], |ctx, _| {
                    // After-leave effects must wait until this effect finishes.
                    assert!(ctx.game.security_len(1) >= 3);
                    Ok(crate::OutcomeData::Nothing)
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};
static XROS: CardDef = CardDef {
    number: "L432-XROS",
    name: "合体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(8),
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["素材"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["素材"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 3,
        distinct_names: false,
        distinct_numbers: false,
    }],
    ..CardDef::EMPTY
};
fn instance(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.into()])
}
fn game() -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 8;
    g.next_iid = 200;
    for p in &mut g.players {
        p.deck = vec![CARD.number.into(); 10];
        p.security = vec![CARD.number.into(); 3];
    }
    g
}
fn run(g: Game, reg: &Registry, action: Action, prevent: bool, restore: bool) -> Game {
    run_with_restore_count(g, reg, action, prevent, restore).0
}
fn run_with_restore_count(
    g: Game,
    reg: &Registry,
    action: Action,
    prevent: bool,
    restore: bool,
) -> (Game, usize) {
    let mut restored = 0;
    let mut e = Engine::new(g, reg);
    let mut step = e.act(action);
    for _ in 0..40 {
        if step != StepResult::AwaitDecision {
            break;
        }
        if restore {
            let wire = serde_json::to_string(&e.snapshot()).unwrap();
            e = Engine::restore(serde_json::from_str(&wire).unwrap(), reg);
            restored += 1;
        }
        let answer = match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(prevent),
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            DecisionKind::ChooseReaction { .. } => Answer::Number(0),
            other => panic!("unexpected decision: {other:?}"),
        };
        step = e.answer_choice(answer);
    }
    assert_eq!(step, StepResult::Idle);
    (e.committed().clone(), restored)
}

#[test]
fn actual_leaves_queue_ad1025_after_the_resolving_effect() {
    let reg = Registry::new(vec![&CARD, &DRIVER, crate::cards::card("AD1-025").unwrap()]);
    for driver in 1..=5 {
        let mut g = game();
        g.players[0].battle = vec![instance(driver, DRIVER.number), instance(20, "AD1-025")];
        g.players[1].battle = vec![instance(100, CARD.number), instance(101, CARD.number)];
        let g = run(g, &reg, Action::ActivateMain { iid: driver }, false, true);
        assert!(!g.players[1].battle.iter().any(|c| c.iid == 100));
        assert_eq!(
            g.players[1].security.len(),
            if driver == 4 { 3 } else { 2 },
            "route {driver}"
        );
    }
}

#[test]
fn prevented_under_placement_keeps_the_card_and_never_notifies_ad1025() {
    let reg = Registry::new(vec![
        &CARD,
        &DRIVER,
        &PREVENT,
        crate::cards::card("AD1-025").unwrap(),
    ]);
    let mut g = game();
    g.players[0].battle = vec![instance(1, DRIVER.number), instance(20, "AD1-025")];
    g.players[1].battle = vec![instance(100, PREVENT.number), instance(101, CARD.number)];
    let plain = run(
        g.clone(),
        &reg,
        Action::ActivateMain { iid: 1 },
        true,
        false,
    );
    let restored = run(g, &reg, Action::ActivateMain { iid: 1 }, true, true);
    assert_eq!(
        serde_json::to_value(&plain).unwrap(),
        serde_json::to_value(&restored).unwrap()
    );
    assert_eq!(plain.players[1].battle.len(), 2);
    assert_eq!(plain.players[1].security.len(), 3);
}

#[test]
fn non_deletion_protection_blocks_every_move_but_not_deletion() {
    let reg = Registry::new(vec![&CARD, &DRIVER, crate::cards::card("AD1-025").unwrap()]);
    for driver in 1..=5 {
        let mut g = game();
        let mut victim = instance(100, CARD.number);
        victim.buffs.push(Buff::rule(
            BuffKind::Immune(Immunity::NonDeletionLeave),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle = vec![instance(driver, DRIVER.number), instance(20, "AD1-025")];
        g.players[1].battle = vec![victim, instance(101, CARD.number)];
        let g = run(g, &reg, Action::ActivateMain { iid: driver }, false, false);
        assert_eq!(g.players[1].battle.len(), if driver == 5 { 1 } else { 2 });
    }
}

#[test]
fn xros_uses_only_successful_materials_without_reselecting() {
    let reg = Registry::new(vec![&CARD, &PREVENT, &XROS]);
    let mut g = game();
    g.players[0].hand = vec![XROS.number.into(), CARD.number.into()];
    g.players[0].battle = vec![instance(100, PREVENT.number)];
    let action = Action::DigiXros {
        player: 0,
        hand_idx: 0,
        materials: vec![
            crate::XrosMaterialData::Battle(100),
            crate::XrosMaterialData::Hand(1),
        ],
    };
    let plain = run(g.clone(), &reg, action.clone(), true, false);
    let restored = run(g, &reg, action, true, true);
    assert_eq!(
        serde_json::to_value(&plain).unwrap(),
        serde_json::to_value(&restored).unwrap()
    );
    assert_eq!(
        plain.memory, 3,
        "8 cost minus one successful material's 3 discount"
    );
    assert_eq!(plain.players[0].battle.len(), 2);
    assert_eq!(
        plain.players[0]
            .battle
            .iter()
            .find(|c| c.iid != 100)
            .unwrap()
            .stack
            .len(),
        2
    );
}

#[test]
fn xros_failed_quote_trashes_only_the_materials_that_left() {
    let reg = Registry::new(vec![&CARD, &XROS]);
    let mut g = game();
    g.memory = -6;
    g.players[0].hand = vec![XROS.number.into(), CARD.number.into()];
    let mut material = instance(100, CARD.number);
    material.buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::NonDeletionLeave),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle = vec![material];
    let g = run(
        g,
        &reg,
        Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(100),
                crate::XrosMaterialData::Hand(1),
            ],
        },
        true,
        true,
    );
    assert_eq!(g.memory, -6);
    assert_eq!(g.players[0].hand, [XROS.number]);
    assert_eq!(g.players[0].trash, [CARD.number]);
    assert_eq!(g.players[0].battle.len(), 1);
    assert_eq!(g.players[0].battle[0].iid, 100);
}

static LINKER: CardDef = CardDef {
    number: "L432-LINK",
    link: Some(LinkReq {
        cost: 2,

        min_level: None,
        traits: &[],
        name: None,
        name_exact: None,
        in_text: None,
    }),
    ..PREVENT
};

#[test]
fn battle_link_opens_leave_after_payment_and_restores_every_pause() {
    let reg = Registry::new(vec![&CARD, &LINKER, crate::cards::card("AD1-025").unwrap()]);
    for prevent in [false, true] {
        let mut g = game();
        g.players[0].battle = vec![instance(100, LINKER.number), instance(101, CARD.number)];
        g.players[1].battle = vec![instance(20, "AD1-025")];
        let action = Action::Link {
            player: 0,
            source: LinkSource::Battle { battle: 100 },
            target: 101,
        };
        let plain = run(g.clone(), &reg, action.clone(), prevent, false);
        let restored = run(g, &reg, action, prevent, true);
        assert_eq!(
            serde_json::to_value(&plain).unwrap(),
            serde_json::to_value(&restored).unwrap()
        );
        assert_eq!(plain.memory, 6);
        assert_eq!(
            plain.players[0].battle.iter().any(|c| c.iid == 100),
            prevent
        );
        assert_eq!(
            plain.players[0]
                .battle
                .iter()
                .find(|c| c.iid == 101)
                .unwrap()
                .links
                .len(),
            usize::from(!prevent)
        );
        assert_eq!(plain.players[0].security.len(), if prevent { 3 } else { 2 });
    }
}

static TOKEN: CardDef = CardDef {
    number: "L432-TOKEN",
    token: true,
    ..CARD
};
static EGG: CardDef = CardDef {
    number: "L432-EGG",
    card_type: CardType::DigiEgg,
    ..CARD
};
static RETURN_COST: CardDef = CardDef {
    number: "L432-COST",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(100),
                    }],
                    |_, _| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: 0,
                                delta: 1,
                            },
                        ]))
                    },
                ))
            },
        },
    )],
    ..CARD
};

#[test]
fn token_and_egg_redirection_fulfill_return_cost_without_adding_a_hand_card() {
    let reg = Registry::new(vec![&CARD, &TOKEN, &EGG, &RETURN_COST]);
    for card in [&TOKEN, &EGG] {
        let mut g = game();
        g.players[0].battle = vec![instance(1, RETURN_COST.number), instance(100, card.number)];
        let g = run(g, &reg, Action::ActivateMain { iid: 1 }, false, true);
        assert_eq!(g.memory, 9);
        assert!(g.players[0].hand.is_empty());
        assert_eq!(g.players[0].battle.len(), 1);
        assert_eq!(
            g.players[0].egg_deck.len(),
            usize::from(card.card_type == CardType::DigiEgg)
        );
    }
}

static PLACER: CardDef = CardDef {
    number: "L432-PLACER",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    match ctx.self_iid.clone() {
                        Some(expected_instance)
                            if expected_instance.eq(&ctx.game.test_reference(1)) =>
                        {
                            crate::OpData::PlaceHandCardUnderAsDigivolution {
                                host: ctx.game.test_reference(101),
                                hand_index: 0,
                                bottom: true,
                            }
                        }
                        Some(expected_instance)
                            if expected_instance.eq(&ctx.game.test_reference(2)) =>
                        {
                            crate::OpData::PlaceTrashCardsUnder {
                                order: PlacementOrder::Choose,
                                player: 0,
                                host: ctx.game.test_reference(101),
                                indices: vec![0],
                                below_top: false,
                            }
                        }
                        Some(expected_instance)
                            if expected_instance.eq(&ctx.game.test_reference(3)) =>
                        {
                            crate::OpData::PlaceFacedownAsDigivolution {
                                player: 0,
                                host: ctx.game.test_reference(101),
                                source: FacedownSource::DeckTop,
                            }
                        }
                        Some(expected_instance)
                            if expected_instance.eq(&ctx.game.test_reference(4)) =>
                        {
                            crate::OpData::PlaceThisSecurityCardUnder {
                                card: ctx
                                    .fixture_security_card(0, 0)
                                    .expect("prepared Security card"),
                                host: ctx.game.test_reference(101),
                            }
                        }
                        Some(expected_instance)
                            if expected_instance.eq(&ctx.game.test_reference(5)) =>
                        {
                            crate::OpData::RevealEggDeckTopUnderHost {
                                host: ctx.game.test_reference(101),
                            }
                        }
                        _ => crate::OpData::PlaceUnderAsDigivolution {
                            source: ctx.game.test_reference(100),
                            host: ctx.game.test_reference(101),
                        },
                    },
                ]))
            },
        },
    )],
    ..CARD
};

#[test]
fn real_under_placed_effect_observes_hand_trash_deck_security_egg_and_battle() {
    let reg = Registry::new(vec![
        &CARD,
        &EGG,
        &PLACER,
        crate::cards::card("EX6-040").unwrap(),
    ]);
    for route in 1..=6 {
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![CARD.number.into()];
        g.players[0].egg_deck = vec![EGG.number.into()];
        g.players[0].battle = vec![
            instance(route, PLACER.number),
            instance(100, CARD.number),
            instance(101, "EX6-040"),
        ];
        let g = run(g, &reg, Action::ActivateMain { iid: route }, false, true);
        assert_eq!(
            g.players[0]
                .battle
                .iter()
                .find(|c| c.iid == 101)
                .unwrap()
                .stack
                .len(),
            2,
            "route {route}"
        );
        assert!(
            crate::has_keyword(&g, &reg, 101, Property::Blocker),
            "route {route}"
        );
        assert!(
            crate::has_keyword(&g, &reg, 101, Property::Reboot),
            "route {route}"
        );
    }
}

static STAGED: CardDef = CardDef {
    number: "L432-STAGED",
    play_cost: CardNumber::new(8),
    effects: &[Effect::hand(
        HandTiming::WouldBePlayed,
        EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::StagePlayBattleCardUnder {
                        source: ctx.game.test_reference(100),
                    }],
                    replace: crate::ReplaceData::ReducePlayCost(4),
                }))
            },
        },
    )],
    ..CARD
};

#[test]
fn staged_battle_material_pays_only_when_the_leave_completes() {
    let reg = Registry::new(vec![&CARD, &PREVENT, &STAGED]);
    for prevent in [false, true] {
        let mut g = game();
        g.players[0].hand = vec![STAGED.number.into()];
        g.players[0].battle = vec![instance(100, PREVENT.number)];
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        let plain = run(g.clone(), &reg, action.clone(), prevent, false);
        let restored = run(g, &reg, action, prevent, true);
        assert_eq!(
            serde_json::to_value(&plain).unwrap(),
            serde_json::to_value(&restored).unwrap()
        );
        assert_eq!(plain.memory, if prevent { 0 } else { 4 });
        assert_eq!(
            plain.players[0].battle.iter().any(|c| c.iid == 100),
            prevent
        );
        assert_eq!(
            plain.players[0]
                .battle
                .iter()
                .find(|c| c.iid != 100)
                .unwrap()
                .stack
                .len(),
            if prevent { 1 } else { 2 }
        );
        assert!(plain.pending_play_under_cards.is_empty());
    }
}

static DNA: CardDef = CardDef {
    number: "L432-DNA",
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(3),
        },
        right: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(3),
        },
        cost: 0,
    }],
    ..CARD
};

#[test]
fn dna_reuses_physical_removal_without_opening_a_leave_window() {
    let reg = Registry::new(vec![
        &CARD,
        &PREVENT,
        &DNA,
        crate::cards::card("AD1-025").unwrap(),
    ]);
    let mut g = game();
    g.players[0].hand = vec![DNA.number.into()];
    g.players[0].battle = vec![instance(100, PREVENT.number), instance(101, CARD.number)];
    g.players[1].battle = vec![instance(20, "AD1-025")];
    let g = run(
        g,
        &reg,
        Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [100, 101],
        },
        true,
        true,
    );
    assert_eq!(g.players[0].battle.len(), 1);
    assert_eq!(g.players[0].battle[0].stack.len(), 3);
    assert_eq!(g.players[0].security.len(), 3);
}

#[test]
fn return_protection_does_not_expand_to_under_placement() {
    let reg = Registry::new(vec![&CARD, &DRIVER]);
    let mut g = game();
    let mut victim = instance(100, CARD.number);
    victim.buffs.push(Buff::rule(
        BuffKind::Immune(Immunity::ReturnByEffects),
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle = vec![instance(1, DRIVER.number)];
    g.players[1].battle = vec![victim, instance(101, CARD.number)];
    let g = run(g, &reg, Action::ActivateMain { iid: 1 }, false, true);
    assert_eq!(g.players[1].battle.len(), 1);
    assert_eq!(g.players[1].battle[0].stack.len(), 2);
}

static LATE_WARD: CardDef = CardDef {
    number: "L432-WARD",
    effects: &[Effect::new(
        When::WouldLeaveSelf,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GrantImmunity {
                        targets: vec![ctx.game.test_reference(100)],
                        immunity: Immunity::NonDeletionLeave,
                        duration: crate::DurationData::ThisTurn,
                    },
                ]))
            },
        },
    )],
    ..CARD
};

#[test]
fn protection_gained_inside_the_leave_window_is_read_before_moving() {
    let reg = Registry::new(vec![&CARD, &DRIVER, &LATE_WARD]);
    let mut g = game();
    g.players[0].battle = vec![instance(1, DRIVER.number)];
    g.players[1].battle = vec![instance(100, LATE_WARD.number), instance(101, CARD.number)];
    let g = run(g, &reg, Action::ActivateMain { iid: 1 }, false, true);
    assert_eq!(g.players[1].battle.len(), 2);
    assert_eq!(g.players[1].battle[1].stack.len(), 1);
}

static PLAY_LOCK_GATE: PromptRef = PromptRef::new(
    "Play Pillomon?",
    "ピロモンを登場させる？",
    "登場睡魔獸？",
    "登场睡魔兽？",
);
static PLAY_LOCK: CardDef = CardDef {
    number: "L432-PLAY-LOCK",
    effects: &[Effect::new(
        When::WouldLeaveSelf,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                if !ctx.pick_yesno_prompt(&PLAY_LOCK_GATE)? {
                    return Ok(crate::OutcomeData::Nothing);
                }
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayCardFromZone {
                        payment: Payment::WithoutPaying,
                        player: 0,
                        zone: Zone::Hand,
                        index: 0,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                ]))
            },
        },
    )],
    ..CARD
};
static EFFECT_XROS: CardDef = CardDef {
    number: "L432-EFFECT-XROS",
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DigiXrosFromTrash {
                        player: 0,
                        trash_idx: 0,
                        materials: vec![crate::XrosMaterialData::Battle(
                            ctx.game.test_reference(100),
                        )],
                    },
                ]))
            },
        },
    )],
    ..CARD
};

#[test]
fn material_leave_reactions_can_block_effect_play_but_not_normal_play() {
    let reg = Registry::new(vec![
        &CARD,
        &XROS,
        &PLAY_LOCK,
        &EFFECT_XROS,
        crate::cards::card("BT9-033").unwrap(),
    ]);
    for by_effect in [false, true] {
        let mut g = game();
        g.players[0].battle = vec![
            instance(1, EFFECT_XROS.number),
            instance(100, PLAY_LOCK.number),
        ];
        g.players[0].hand = vec!["BT9-033".into()];
        let action = if by_effect {
            g.players[0].trash = vec![XROS.number.into()];
            Action::ActivateMain { iid: 1 }
        } else {
            g.players[0].hand.insert(0, XROS.number.into());
            Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: vec![crate::XrosMaterialData::Battle(100)],
            }
        };
        let plain = run(g.clone(), &reg, action.clone(), true, false);
        let (restored, restore_count) = run_with_restore_count(g, &reg, action, true, true);
        assert!(restore_count > 0);
        assert_eq!(
            serde_json::to_value(&plain).unwrap(),
            serde_json::to_value(&restored).unwrap()
        );
        assert!(
            plain.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == "BT9-033"))
        );
        assert_eq!(
            plain.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == XROS.number)),
            !by_effect
        );
        assert_eq!(plain.memory, if by_effect { 8 } else { 3 });
        assert_eq!(plain.players[0].trash.len(), if by_effect { 2 } else { 0 });
        assert!(!plain.players[0].battle.iter().any(|i| i.iid == 100));
    }
}

#[test]
fn greyknightsmon_does_not_play_sources_when_placed_under_another_card() {
    let reg = Registry::new(vec![
        &CARD,
        &DRIVER,
        crate::cards::card("EX4-020").unwrap(),
        crate::cards::card("EX4-021").unwrap(),
    ]);
    let mut g = game();
    g.players[0].battle = vec![instance(1, DRIVER.number)];
    g.players[1].battle = vec![
        Instance::new(100, vec!["EX4-020".into(), "EX4-021".into()]),
        instance(101, CARD.number),
    ];
    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
    let g = e.committed();
    assert_eq!(g.players[1].battle.len(), 1);
    assert_eq!(g.players[1].battle[0].stack[0].card, "EX4-021");
    assert_eq!(g.players[1].trash.len(), 1);
    assert_eq!(g.players[1].trash[0], "EX4-020");
}

#[test]
fn xros_materials_leave_as_one_event_with_both_original_members() {
    static WATCHER: CardDef = CardDef {
        number: "BATCH-MATERIAL-WATCHER",
        effects: &[Effect::new(
            When::AnyLeftBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::LeftBattle { members } = &ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    assert_eq!(members.len(), 2);
                    assert!(members.iter().all(|m| m.kind == LeaveKind::PlacedUnderCard));
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CARD
    };
    let registry = Registry::new(vec![&CARD, &XROS, &WATCHER]);
    for targets in [[100, 101], [101, 100]] {
        let mut g = game();
        g.players[0].hand = vec![XROS.number.into()];
        g.players[0].battle = vec![
            instance(100, CARD.number),
            instance(101, CARD.number),
            instance(102, WATCHER.number),
        ];
        let result = run(
            g,
            &registry,
            Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: targets
                    .into_iter()
                    .map(crate::XrosMaterialData::Battle)
                    .collect(),
            },
            false,
            true,
        );
        assert_eq!(result.players[0].hand.len(), 1);
        assert_eq!(result.memory, 6);
    }
}
