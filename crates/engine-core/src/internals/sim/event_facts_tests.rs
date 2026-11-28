use crate::*;

const fn digimon(number: &'static str, level: u8, dp: i32) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(level),
        dp: CardNumber::new(dp),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    }
}
static FILLER: CardDef = digimon("EF-FILLER", 3, 1000);
fn game() -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.memory = 10;
    g.turn_count = 3;
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec![FILLER.number.into(); 10];
        p.security = vec![FILLER.number.into(); 3];
    }
    g
}
fn inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
}
fn run(g: Game, reg: &Registry, action: Action, restore: bool) -> Game {
    let mut e = Engine::new(g, reg);
    let mut step = e.act(action);
    for _ in 0..80 {
        if step != StepResult::AwaitDecision {
            break;
        }
        if restore {
            let expected = e.decision().cloned();
            let wire = serde_json::to_string(&e.snapshot()).unwrap();
            let continuation: Continuation = serde_json::from_str(&wire).unwrap();
            e = Engine::restore(continuation, reg);
            assert_eq!(e.decision(), expected.as_ref());
        }
        let answer = match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            } => Answer::Indices(
                constraints
                    .complete_order(selected, selected)
                    .expect("legal placement order"),
            ),
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect(),
            ),
            DecisionKind::ChooseCards { min, .. } => {
                Answer::Indices((0..usize::from((*min).max(1))).collect())
            }
            DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
            kind => panic!("unexpected decision {kind:?}"),
        };
        step = e.answer_choice(answer);
    }
    assert_eq!(step, StepResult::Idle);
    e.committed().clone()
}
fn attack(iid: Iid) -> Action {
    Action::Attack {
        attacker: iid,
        target: crate::AttackTargetData::Player,
    }
}
fn free_evolve<I: crate::IdentityFamily>(
    target: I::Instance,
    hand_index: usize,
) -> crate::OpData<I> {
    crate::OpData::EffectDigivolveFromHand {
        controller: 0,
        target,
        hand_index,
        payment: Payment::WithoutPaying,
        requirements: RequirementMode::IGNORE_ALL,
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }
}

#[test]
fn vb_attack_eligibility_survives_evolution_but_benefit_uses_current_level_and_continuation() {
    static ATTACKER: CardDef = CardDef {
        traits: &[crate::TypeTrait::VB],
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![free_evolve(
                        ctx.self_iid.clone().unwrap(),
                        0,
                    )]))
                },
            },
        )],
        ..digimon("EF-VB5", 5, 7000)
    };
    static NON_VB6: CardDef = digimon("EF-NONVB6", 6, 12000);
    static HAND6: CardDef = CardDef {
        traits: &[crate::TypeTrait::VB],
        ..digimon("EF-HAND6", 6, 10000)
    };
    static HAND5: CardDef = CardDef {
        traits: &[crate::TypeTrait::VB],
        ..digimon("EF-HAND5", 5, 7000)
    };
    let reg = Registry::new(vec![
        &FILLER,
        &ATTACKER,
        &NON_VB6,
        &HAND6,
        &HAND5,
        card_registry().get("EX12-069").unwrap(),
    ]);
    let mut g = game();
    g.players[0].battle.push(inst(1, &[ATTACKER.number]));
    g.players[0].security = vec![SecCard::up("EX12-069".into())];
    g.players[0].hand = vec![
        NON_VB6.number.into(),
        HAND5.number.into(),
        HAND6.number.into(),
    ];
    let direct = run(g.clone(), &reg, attack(1), false);
    let resumed = run(g, &reg, attack(1), true);
    assert_eq!(
        serde_json::to_value(&direct).unwrap(),
        serde_json::to_value(&resumed).unwrap()
    );
    assert!(
        direct.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|c| c == HAND6.number))
    );
    assert!(direct.players[0].hand.iter().any(|c| c == HAND5.number));
}

#[test]
fn attack_dp_is_captured_after_suspension_and_before_attack_effects() {
    static UP: CardDef = CardDef {
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: ctx.self_iid.clone().unwrap(),
                            delta: 3000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-UP", 6, 12000)
    };
    static DOWN: CardDef = CardDef {
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: ctx.self_iid.clone().unwrap(),
                            delta: -3000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-DOWN", 6, 13000)
    };
    static MARS: CardDef = CardDef {
        name: "マルスモン",
        digivolve: &[DigivolveReq {
            level: Some(5),
            colors: &[Color::Red],
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..digimon("EF-MARS", 6, 12000)
    };
    let reg = Registry::new(vec![
        &FILLER,
        &UP,
        &DOWN,
        &MARS,
        card_registry().get("BT25-016").unwrap(),
    ]);
    for (attacker, evolves) in [(&UP, false), (&DOWN, true)] {
        let mut g = game();
        g.players[0].battle = vec![inst(1, &["BT25-016"]), inst(2, &[attacker.number])];
        g.players[0].hand = vec![MARS.number.into()];
        let result = run(g, &reg, attack(2), false);
        assert_eq!(
            result.players[0].battle[0]
                .stack_top()
                .is_some_and(|c| c == MARS.number),
            evolves
        );
    }
}

#[test]
fn mastemon_uses_play_level_after_the_played_card_leaves() {
    static LEAVER: CardDef = CardDef {
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.self_iid.clone().unwrap(),
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-LEAVER", 4, 4000)
    };
    static PLAYER: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: 0,
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-PLAYER", 3, 1000)
    };
    static FOUR: CardDef = digimon("EF-FOUR", 4, 4000);
    static FIVE: CardDef = digimon("EF-FIVE", 5, 5000);
    let reg = Registry::new(vec![
        &FILLER,
        &LEAVER,
        &PLAYER,
        &FOUR,
        &FIVE,
        card_registry().get("ST10-06").unwrap(),
    ]);
    let mut g = game();
    g.players[0].battle = vec![inst(1, &[PLAYER.number]), inst(2, &["ST10-06"])];
    g.players[0].hand = vec![LEAVER.number.into()];
    g.players[1].battle = vec![inst(10, &[FIVE.number]), inst(11, &[FOUR.number])];
    let result = run(g, &reg, Action::ActivateMain { iid: 1 }, true);
    assert!(result.players[0].hand.iter().any(|c| c == LEAVER.number));
    assert_eq!(result.players[1].battle.len(), 1);
    assert_eq!(result.players[1].battle[0].iid, 10);
}

#[test]
fn deletion_reads_effective_colors_before_the_host_leaves() {
    static DYING: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::AddColor {
                            targets: vec![ctx.self_iid.clone().unwrap()],
                            colors: vec![Color::Purple],
                            duration: crate::DurationData::ThisTurn,
                        },
                        crate::OpData::Delete {
                            iid: ctx.self_iid.clone().unwrap(),
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-DYING", 5, 7000)
    };
    for inherited in ["BT9-074", "BT9-076"] {
        let reg = Registry::new(vec![
            &FILLER,
            &DYING,
            card_registry().get(inherited).unwrap(),
        ]);
        let mut g = game();
        g.memory = 0;
        g.players[0].battle = vec![inst(1, &[inherited, DYING.number])];
        let result = run(g, &reg, Action::ActivateMain { iid: 1 }, false);
        assert_eq!(result.memory, 2, "{inherited} counts the added color");
    }
}

#[test]
fn rasenmon_trashing_effect_uses_inherited_actor_and_pre_trash_name() {
    static HOST: CardDef = CardDef {
        name: "ラセンモン",
        ..digimon("EF-RASEN", 6, 11000)
    };
    static TRASHER: CardDef = CardDef {
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.self_iid.clone().unwrap(),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.self_iid.clone().unwrap(),
                                        position,
                                    )
                                })
                                .collect(),
                            count: None,
                        },
                        crate::OpData::OverrideCardInfo {
                            targets: vec![ctx.self_iid.clone().unwrap()],
                            name: Some(crate::NameOverride::test_name("Changed")),
                            colors: vec![],
                            base_dp: None,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-DONOR", 3, 1000)
    };
    let reg = Registry::new(vec![
        &FILLER,
        &HOST,
        &TRASHER,
        card_registry().get("BT8-081").unwrap(),
    ]);
    let mut g = game();
    g.players[0].battle = vec![inst(1, &["BT8-081", TRASHER.number, HOST.number])];
    let result = run(g, &reg, attack(1), true);
    assert!(!result.players[0].battle[0].suspended);
    assert_eq!(effective_dp(&result, &reg, 1), 14000);
}

#[test]
fn another_impmon_milled_by_impmon_does_not_chain() {
    static MILLER: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashTopDeck { player: 0, n: 1 },
                    ]))
                },
            },
        )],
        ..digimon("EF-MILLER", 3, 1000)
    };
    let reg = Registry::new(vec![
        &FILLER,
        &MILLER,
        card_registry().get("EX2-039").unwrap(),
    ]);
    let mut g = game();
    g.players[0].battle = vec![inst(1, &[MILLER.number])];
    g.players[0]
        .deck
        .extend(["EX2-039".into(), "EX2-039".into()]);
    let result = run(g, &reg, Action::ActivateMain { iid: 1 }, true);
    assert_eq!(result.players[0].deck.len(), 8);
    assert_eq!(
        result.players[0]
            .trash
            .iter()
            .filter(|c| *c == "EX2-039")
            .count(),
        2
    );
}

#[test]
fn dorugreymon_credits_top_inherited_granted_absorbed_and_battle_but_not_dp_zero() {
    fn delete(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(10),
        }]))
    }
    static TOP: CardDef = CardDef {
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete(ctx),
            },
        )],
        ..digimon("EF-TOP", 6, 12000)
    };
    static UNDER: CardDef = CardDef {
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete(ctx),
            },
        )],
        ..digimon("EF-UNDER", 3, 1000)
    };
    static GRANTED: CardDef = CardDef {
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete(ctx),
            },
        )],
        ..digimon("EF-GRANTED", 3, 1000)
    };
    static HOST: CardDef = digimon("EF-HOST", 6, 12000);
    static ABSORBER: CardDef = CardDef {
        effect_acquisitions: &[EffectAcquisition {
            turn: TurnScope::Unmarked,
            subset: EffectSubset::Upper,
            active_at: ActiveAt::Top,
            donors: EffectDonors::Names(AbsorbedNames::Exact(&["EF-TOP"])),
        }],
        ..digimon("EF-ABSORB", 6, 12000)
    };
    static DP: CardDef = CardDef {
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyDp {
                            iid: ctx.game.test_reference(10),
                            delta: -10000,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-DP", 6, 12000)
    };
    static REWARD: CardDef = CardDef {
        traits: &[crate::TypeTrait::SOC],
        ..digimon("EF-REWARD", 3, 2000)
    };
    static GRANTER: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GrantEffect {
                            targets: vec![ctx.game.test_reference(1)],
                            source: "EF-GRANTED".into(),
                            effect_idx: 0,
                            expires: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-GRANTER", 3, 1000)
    };
    let reg = Registry::new(vec![
        &FILLER,
        &TOP,
        &UNDER,
        &GRANTED,
        &HOST,
        &ABSORBER,
        &DP,
        &REWARD,
        &GRANTER,
        card_registry().get("BT16-061").unwrap(),
    ]);
    for mode in 0..6 {
        let mut g = game();
        let cards = match mode {
            0 => vec!["BT16-061", TOP.number],
            1 => vec!["BT16-061", UNDER.number, HOST.number],
            3 => vec!["BT16-061", TOP.number, ABSORBER.number],
            5 => vec!["BT16-061", DP.number],
            _ => vec!["BT16-061", HOST.number],
        };
        g.players[0].battle = vec![inst(1, &cards)];
        g.players[0].trash = vec![REWARD.number.into()];
        let mut victim = inst(10, &[FILLER.number]);
        victim.suspended = true;
        g.players[1].battle = vec![victim];
        if mode == 2 {
            g.players[0].battle.push(inst(2, &[GRANTER.number]));
            g = run(g, &reg, Action::ActivateMain { iid: 2 }, false);
        }
        let action = if mode == 4 {
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }
        } else {
            attack(1)
        };
        let result = run(g, &reg, action, true);
        assert!(result.players[1].battle.is_empty());
        assert_eq!(
            result.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == REWARD.number)),
            mode != 5,
            "source mode {mode}"
        );
    }
}

#[test]
fn keyword_suspension_counts_as_effect_but_attack_declaration_does_not() {
    static ALLIANCE: CardDef = CardDef {
        properties: &[Property::Alliance],
        ..digimon("EF-ALLIANCE", 5, 7000)
    };
    static EVADE: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GrantKeyword {
                            targets: vec![ctx.game.test_reference(10)],
                            keyword: Kw::Evade,
                            duration: crate::DurationData::ThisTurn,
                        },
                        crate::OpData::Delete {
                            iid: ctx.game.test_reference(10),
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-EVADE", 3, 1000)
    };
    let muchomon = card_registry().get("ST18-05").unwrap();
    let reg = Registry::new(vec![&FILLER, &ALLIANCE, &EVADE, muchomon]);
    for mode in 0..3 {
        let mut g = game();
        if mode == 2 {
            g.players[1].security.clear();
        }
        let (player, iid, action) = match mode {
            0 => {
                g.players[0].battle =
                    vec![inst(1, &[ALLIANCE.number]), inst(2, &[muchomon.number])];
                (0, 2, attack(1))
            }
            1 => {
                g.players[0].battle = vec![inst(1, &[EVADE.number])];
                g.players[1].battle = vec![inst(10, &[muchomon.number])];
                (1, 10, Action::ActivateMain { iid: 1 })
            }
            _ => {
                g.players[0].battle = vec![inst(1, &[muchomon.number])];
                (0, 1, attack(1))
            }
        };
        let result = run(g, &reg, action, false);
        assert!(
            result.players[player]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .unwrap_or_else(|| panic!("mode {mode}: {:?}", result.players[player].trash))
                .suspended
        );
        assert_eq!(
            effective_dp(&result, &reg, iid),
            muchomon.dp.raw().unwrap() + if mode < 2 { 3000 } else { 0 }
        );
    }
}

#[test]
fn rule_residue_does_not_trigger_joe_or_effect_trash_reactions() {
    static RETURN: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(10),
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-RETURN", 3, 1000)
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..digimon("EF-DELETE", 3, 1000)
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashBottomDigivolution {
                            iid: ctx.game.test_reference(10),
                            count: Declared::Fixed(1),
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-TRASH", 3, 1000)
    };
    let reg = Registry::new(vec![
        &FILLER,
        &RETURN,
        &DELETE,
        &TRASH,
        card_registry().get("BT2-085").unwrap(),
        card_registry().get("BT10-006").unwrap(),
    ]);
    for action in [&RETURN, &DELETE, &TRASH] {
        let mut g = game();
        g.memory = 0;
        g.players[0].battle = vec![inst(1, &[action.number]), inst(2, &["BT2-085"])];
        g.players[1].battle = vec![inst(10, &["BT10-006", FILLER.number])];
        let result = run(g, &reg, Action::ActivateMain { iid: 1 }, false);
        assert_eq!(
            result.players[0].battle[1].suspended,
            action.number == TRASH.number
        );
        assert_eq!(
            result.players[1].deck.len(),
            if action.number == TRASH.number { 9 } else { 10 }
        );
    }
}

#[test]
fn matt_counts_a_tamer_only_while_it_is_also_a_digimon() {
    static TAMER: CardDef = CardDef {
        number: "EF-TAMER",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static ORDINARY: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(3),
                    }]))
                },
            },
        )],
        ..digimon("EF-ORDINARY", 3, 1000)
    };
    static TREATED: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TreatTamerAsDigimon {
                            iid: ctx.game.test_reference(3),
                            dp: 3000,
                            duration: crate::DurationData::ThisTurn,
                        },
                        crate::OpData::Delete {
                            iid: ctx.game.test_reference(3),
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-TREATED", 3, 1000)
    };
    let reg = Registry::new(vec![
        &FILLER,
        &TAMER,
        &ORDINARY,
        &TREATED,
        card_registry().get("ST6-14").unwrap(),
    ]);
    for (source, expected) in [(&ORDINARY, false), (&TREATED, true)] {
        let mut g = game();
        g.memory = 0;
        g.players[0].battle = vec![
            inst(1, &[source.number]),
            inst(2, &["ST6-14"]),
            inst(3, &[TAMER.number]),
        ];
        let result = run(g, &reg, Action::ActivateMain { iid: 1 }, false);
        assert_eq!(result.players[0].battle[1].suspended, expected);
        assert_eq!(result.memory, i32::from(expected));
    }
}

#[test]
fn rika_keeps_attack_name_but_reads_current_level_and_suspend_cost() {
    static RENAMON: CardDef = CardDef {
        name: "レナモン",
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![free_evolve(
                        ctx.self_iid.clone().unwrap(),
                        0,
                    )]))
                },
            },
        )],
        ..digimon("EF-RENAMON", 3, 2000)
    };
    static OTHER: CardDef = digimon("EF-OTHER5", 5, 9000);
    static LOCK: CardDef = CardDef {
        name: "レナモン",
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Restrict {
                            iid: ctx.game.test_reference(2),
                            restriction: Restriction::Suspend,
                            duration: crate::DurationData::ThisTurn,
                        },
                        free_evolve(ctx.self_iid.clone().unwrap(), 0),
                    ]))
                },
            },
        )],
        ..digimon("EF-LOCK3", 3, 2000)
    };
    static OPTION: CardDef = CardDef {
        number: "EF-PLUGIN",
        name: "Plugin",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::PLUG_IN],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: 0,
                    n: 2,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![
        &FILLER,
        &RENAMON,
        &OTHER,
        &LOCK,
        &OPTION,
        card_registry().get("ST22-07").unwrap(),
    ]);
    for (source, paid) in [(&RENAMON, true), (&LOCK, false)] {
        let mut g = game();
        g.players[0].battle = vec![
            inst(1, &[source.number]),
            inst(2, &[OPTION.number, "ST22-07"]),
        ];
        g.players[0].hand = vec![OTHER.number.into()];
        let result = run(g, &reg, attack(1), true);
        assert_eq!(result.players[0].battle[1].suspended, paid);
        assert_eq!(result.players[0].deck.len(), if paid { 7 } else { 9 });
        assert_eq!(
            result.players[0].battle[1].stack().len(),
            if paid { 1 } else { 2 }
        );
    }
}

#[test]
fn darkknightmon_plays_its_former_copies_not_identical_cards_already_in_trash() {
    static SKULL: CardDef = CardDef {
        name: "スカルナイトモン",
        ..digimon("EF-SKULL", 4, 4000)
    };
    static AXE: CardDef = CardDef {
        name: "デッドリーアックスモン",
        ..digimon("EF-AXE", 4, 4000)
    };
    static KILLER: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..digimon("EF-KILLER", 3, 1000)
    };
    let reg = Registry::new(vec![
        &FILLER,
        &SKULL,
        &AXE,
        &KILLER,
        card_registry().get("BT7-063").unwrap(),
    ]);
    let mut g = game();
    g.players[0].battle = vec![
        inst(1, &[KILLER.number]),
        inst(2, &[SKULL.number, AXE.number, "BT7-063"]),
    ];
    g.players[0].trash = vec![SKULL.number.into(), AXE.number.into()];
    // Engine setup assigns IDs; equality of the public card values proves which copies stayed.
    let initialized = Engine::new(g, &reg).committed().clone();
    let old_trash = initialized.players[0].trash.clone();
    let result = run(initialized, &reg, Action::ActivateMain { iid: 1 }, true);
    assert_eq!(&result.players[0].trash[..2], old_trash.as_slice());
    assert_eq!(result.players[0].battle.len(), 3);
}

#[test]
fn actual_tamer_evolution_lines_distinguish_direct_and_treated_digimon() {
    static TAMER: CardDef = CardDef {
        number: "EF-TAKUYA",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static HYBRID: CardDef = CardDef {
        form: Form::Hybrid,
        ..digimon("EF-HYBRID", 4, 4000)
    };
    static OBSERVER: CardDef = CardDef {
        number: "EF-DID",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WhenYouDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    assert!(matches!(
                        ctx.event,
                        crate::LiveEvent::Digivolved {
                            source_was_digimon: true,
                            ..
                        }
                    ));
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 2,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![
        &FILLER,
        &TAMER,
        &HYBRID,
        &OBSERVER,
        card_registry().get("AD1-002").unwrap(),
        card_registry().get("BT7-112").unwrap(),
    ]);
    for (card, drawn) in [("AD1-002", 1), ("BT7-112", 3)] {
        let mut g = game();
        g.players[0].battle = vec![
            inst(1, &[HYBRID.number, HYBRID.number, TAMER.number]),
            inst(2, &[OBSERVER.number]),
        ];
        g.players[0].hand = vec![card.into()];
        g.players[0].trash = vec![HYBRID.number.into(); 10];
        let result = run(
            g,
            &reg,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            true,
        );
        assert_eq!(
            result.players[0].battle[0].stack_top().map(String::as_str),
            Some(card)
        );
        assert_eq!(result.players[0].hand.len(), drawn, "{card}");
    }
}

#[test]
fn dragomon_uses_play_level_after_the_opponents_played_card_leaves() {
    static LEAVER: CardDef = CardDef {
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.self_iid.clone().unwrap(),
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-OPP-LEAVER", 4, 4000)
    };
    static PLAYER: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: 1,
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..digimon("EF-OPP-PLAYER", 3, 1000)
    };
    static FOUR: CardDef = CardDef {
        colors: &[Color::Purple],
        ..digimon("EF-PURPLE4", 4, 4000)
    };
    static FIVE: CardDef = CardDef {
        colors: &[Color::Purple],
        ..digimon("EF-PURPLE5", 5, 6000)
    };
    let reg = Registry::new(vec![
        &FILLER,
        &LEAVER,
        &PLAYER,
        &FOUR,
        &FIVE,
        card_registry().get("EX5-060").unwrap(),
    ]);
    let mut g = game();
    g.turn = 1;
    g.memory = 0;
    g.players[1].battle = vec![inst(1, &[PLAYER.number])];
    g.players[1].hand = vec![LEAVER.number.into()];
    g.players[0].battle = vec![inst(2, &["EX5-060"])];
    g.players[0].trash = vec![FIVE.number.into(), FOUR.number.into()];
    let result = run(g, &reg, Action::ActivateMain { iid: 1 }, true);
    assert!(result.players[1].hand.iter().any(|c| c == LEAVER.number));
    assert!(
        result.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|c| c == FOUR.number))
    );
    assert!(result.players[0].trash.iter().any(|c| c == FIVE.number));
}

#[test]
fn invoked_on_deletion_reads_the_living_hosts_effective_name() {
    let real = card_registry();
    let reg = Registry::new(vec![
        &FILLER,
        real.get("BT11-036").unwrap(),
        real.get("ST3-05").unwrap(),
        real.get("BT4-017").unwrap(),
        real.get("BT11-016").unwrap(),
    ]);
    let mut g = game();
    let mut host = inst(1, &["BT11-036", "ST3-05", "BT4-017", "BT11-016"]);
    // BT11-043's lasting information change; the legal evolution line retains Chuumon.
    host.buffs.push(Buff::rule(
        BuffKind::OverrideCardInfo {
            name: Some("スカモン".into()),
            colors: vec![Color::White],
            base_dp: Some(3000),
        },
        crate::DurationData::ThisTurn,
    ));
    g.players[0].battle.push(host);
    g.players[0].battle.push(inst(2, &[FILLER.number]));
    g.players[0].trash.push("BT11-036".into());
    let mut e = Engine::new(g, &reg);
    let mut step = e.act(attack(2));
    let mut chose_inherited = false;
    for _ in 0..30 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let wire = serde_json::to_string(&e.snapshot()).unwrap();
        e = Engine::restore(serde_json::from_str(&wire).unwrap(), &reg);
        let answer = match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseMode { labels, .. } => {
                let at = labels
                    .iter()
                    .position(|label| label.en.starts_with("BT11-036 · "))
                    .unwrap();
                chose_inherited = true;
                Answer::Number(at as i32)
            }
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
            other => panic!("unexpected decision: {other:?}"),
        };
        step = e.answer_choice(answer);
    }
    assert_eq!(step, StepResult::Idle);
    assert!(chose_inherited);
    assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1));
    assert!(e.committed().players[0].battle.iter().any(|i| {
        i.iid != 1
            && i.suspended
            && i.stack
                .last()
                .and_then(StackCard::face_up)
                .is_some_and(|c| c == "BT11-036")
    }));
}

#[cfg(test)]
mod rule_check_windows {
    use super::*;

    fn finish(
        engine: &mut Engine<'_>,
        mut step: StepResult,
        preference: &[&str],
    ) -> Vec<Vec<PendingEffectView>> {
        let mut menus = Vec::new();
        for _ in 0..30 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    menus.push(options.clone());
                    let chosen = preference
                        .iter()
                        .find_map(|card| options.iter().position(|p| p.card == *card))
                        .unwrap_or(0);
                    Answer::Number(chosen as i32)
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected decision: {other:?}"),
            };
            let registry = engine.registry();
            let wire = serde_json::to_string(&engine.snapshot()).unwrap();
            *engine = Engine::restore(serde_json::from_str(&wire).unwrap(), registry);
            step = engine.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
        menus
    }

    fn draw(ctx: &Ctx, n: u8) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
            player: ctx.controller,
            n,
        }]))
    }

    #[test]
    fn rule_checks_wait_for_the_whole_then_effect_to_restore_dp() {
        static HOST: CardDef = CardDef {
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let iid = ctx.self_iid.clone().unwrap();
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::ModifyDp {
                                iid: iid.clone(),
                                delta: -4000,
                                duration: crate::DurationData::ThisTurn,
                            }],
                            move |ctx, _| {
                                // §17-1-2-2: reaching zero inside one effect is not a rule-check boundary.
                                assert_eq!(ctx.dp(&iid), 0);
                                assert!(ctx.game.instance(&iid).is_some());
                                Ok(crate::OutcomeData::Sequence(vec![
                                    crate::OpData::ModifyDp {
                                        iid,
                                        delta: 4000,
                                        duration: crate::DurationData::ThisTurn,
                                    },
                                    crate::OpData::Draw { player: 0, n: 1 },
                                ]))
                            },
                        ))
                    },
                },
            )],
            ..digimon("EF-THEN-RESTORES-DP", 4, 4000)
        };
        let registry = Registry::new(vec![&FILLER, &HOST]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &[HOST.number]));
        let mut engine = Engine::new(g, &registry);
        let step = engine.act(Action::ActivateMain { iid: 1 });
        finish(&mut engine, step, &[]);
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1)
        );
        assert_eq!(engine.committed().players[0].hand.len(), 1);
        assert!(
            !engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Deleted { .. }))
        );
    }

    #[test]
    fn a_rule_deleted_pending_host_stops_but_its_play_observer_keeps_eligibility() {
        static VICTIM: CardDef = CardDef {
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| draw(ctx, 7),
                },
            )],
            ..digimon("EF-PENDING-VICTIM", 4, 4000)
        };
        static REDUCER: CardDef = CardDef {
            effects: &[Effect::new(
                When::WhenPlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let [play] = ctx.event.plays() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        let iid = &play.iid;
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: iid.clone(),
                                delta: -4000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..digimon("EF-PENDING-REDUCER", 6, 12000)
        };
        static OBSERVER: CardDef = CardDef {
            effects: &[Effect::new(
                When::WhenPlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: Some(EffectCondition::AtTrigger(|ctx| {
                        ctx.event
                            .digimon_plays()
                            .any(|play| ctx.level(&play.iid) == 4)
                    })),
                    run: |ctx| draw(ctx, 1),
                },
            )],
            ..digimon("EF-PENDING-OBSERVER", 6, 12000)
        };
        let registry = Registry::new(vec![&FILLER, &VICTIM, &REDUCER, &OBSERVER]);
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[REDUCER.number]), inst(2, &[OBSERVER.number])];
        g.players[0].hand.push(VICTIM.number.into());
        let mut engine = Engine::new(g, &registry);
        let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        let menus = finish(&mut engine, step, &[REDUCER.number, OBSERVER.number]);
        assert!(
            menus
                .first()
                .unwrap()
                .iter()
                .any(|p| p.card == REDUCER.number)
        );
        assert_eq!(
            engine.committed().players[0].hand.len(),
            1,
            "only the qualified observer draws"
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|c| c == VICTIM.number)
        );
        assert!(!engine.events().iter().any(|event| matches!(event,
            ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some(VICTIM.number))));
    }

    #[test]
    fn a_zero_dp_entrants_deletion_and_play_observer_share_the_ordering_window() {
        static ZERO: CardDef = CardDef {
            effects: &[
                Effect::new(
                    When::OnPlay,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| draw(ctx, 7),
                    },
                ),
                Effect::new(
                    When::OnDeletion,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| draw(ctx, 2),
                    },
                ),
            ],
            ..digimon("EF-ZERO-ENTRANT", 4, 0)
        };
        static OBSERVER: CardDef = CardDef {
            effects: &[Effect::new(
                When::WhenPlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| draw(ctx, 1),
                },
            )],
            ..digimon("EF-ZERO-OBSERVER", 6, 12000)
        };
        let registry = Registry::new(vec![&FILLER, &ZERO, &OBSERVER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &[OBSERVER.number]));
        g.players[0].hand.push(ZERO.number.into());
        let mut engine = Engine::new(g, &registry);
        let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        let menus = finish(&mut engine, step, &[OBSERVER.number]);
        let first = menus
            .first()
            .expect("§15-4-3-3 lets the player order both effects");
        assert!(
            first
                .iter()
                .any(|p| p.card == ZERO.number && p.iid.is_none())
        );
        assert!(first.iter().any(|p| p.card == OBSERVER.number));
        let draws: Vec<_> = engine
            .events()
            .iter()
            .filter_map(|e| match e {
                ClientEvent::Drew { n, .. } => Some(*n),
                _ => None,
            })
            .collect();
        assert_eq!(
            draws,
            vec![1, 2],
            "the observer can precede On Deletion; On Play cannot activate"
        );
    }

    #[test]
    fn rule_deletion_derived_from_one_effect_precedes_older_pending_effects() {
        static STARTER: CardDef = CardDef {
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(3),
                                delta: -4000,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..digimon("EF-DERIVED-STARTER", 4, 4000)
        };
        static VICTIM: CardDef = CardDef {
            effects: &[Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| draw(ctx, 1),
                },
            )],
            ..digimon("EF-DERIVED-VICTIM", 4, 4000)
        };
        static OBSERVER: CardDef = CardDef {
            effects: &[Effect::new(
                When::WhenPlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| draw(ctx, 2),
                },
            )],
            ..digimon("EF-DERIVED-OBSERVER", 6, 12000)
        };
        let registry = Registry::new(vec![&FILLER, &STARTER, &VICTIM, &OBSERVER]);
        let mut g = game();
        g.players[0].battle = vec![inst(2, &[OBSERVER.number]), inst(3, &[VICTIM.number])];
        g.players[0].hand.push(STARTER.number.into());
        let mut engine = Engine::new(g, &registry);
        let step = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        let menus = finish(&mut engine, step, &[STARTER.number, OBSERVER.number]);
        assert!(
            menus
                .first()
                .unwrap()
                .iter()
                .any(|p| p.card == STARTER.number)
        );
        // Prefer the older observer whenever offered; the derived effect must preempt that choice.
        let draws: Vec<_> = engine
            .events()
            .iter()
            .filter_map(|e| match e {
                ClientEvent::Drew { n, .. } => Some(*n),
                _ => None,
            })
            .collect();
        assert_eq!(draws, vec![1, 2]);
    }
}
