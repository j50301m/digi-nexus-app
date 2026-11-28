//! Synthetic payment fixtures use public engine actions; they are not partial real cards.
use crate::decision::prompt::catalog::ex13_071::{HOST, LEVEL4, LEVEL5, PAY};
use crate::*;

const fn body(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    }
}
fn reward(ctx: &Ctx, _: &StageInput) -> RunResult {
    Ok(crate::OutcomeData::Sequence(vec![
        crate::OpData::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
    ]))
}
macro_rules! payment {
    ($name:ident, $plan:expr) => {
        static $name: CardDef = CardDef {
            effects: &[Effect::staged(
                When::Main,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &EffectStage::By(CostClause {
                        clause: CostClauseId::By(0),
                        offer: CostOffer::Required,
                        payment: $plan,
                        benefit: &EffectStage::Process(reward),
                    }),
                },
            )],
            ..body(concat!("T549-", stringify!($name)))
        };
    };
}
payment!(
    TRASHES,
    CostPlan::One(CostPart::ReturnTrashesToDeckBottom {
        count: 3,
        accept: |_| true,
        prompt: &PAY
    })
);
payment!(
    SECURITY,
    CostPlan::One(CostPart::ReturnOwnSecurityTopToDeckBottom)
);
payment!(
    UNDER,
    CostPlan::One(CostPart::PlaceBattleLinkTrashUnder {
        count: 6,
        accept: |_| true,
        host: CostPlacementHost::This,
        prompt: &PAY
    })
);
payment!(
    STORED,
    CostPlan::Either {
        first: (&LEVEL4, AlternativeCost::DeleteSelf),
        second: (
            &LEVEL5,
            AlternativeCost::TrashOwnTamerStored {
                count: StoredAlternativeCount::Two
            }
        ),
        prompt: &PAY
    }
);
payment!(
    SEC_OR_STORED,
    CostPlan::Either {
        first: (&LEVEL4, AlternativeCost::TrashOwnSecurityTop),
        second: (
            &LEVEL5,
            AlternativeCost::TrashOwnTamerStored {
                count: StoredAlternativeCount::One
            }
        ),
        prompt: &PAY
    }
);
payment!(
    HAND,
    CostPlan::Either {
        first: (
            &LEVEL4,
            AlternativeCost::TrashHand {
                accept: |_, _| true
            }
        ),
        second: (
            &HOST,
            AlternativeCost::PlaceOwnHandFacedownUnder {
                destinations: |ctx| ctx
                    .all_digimons(crate::FilterData::your_digimon().card_type(CardType::Tamer))
            }
        ),
        prompt: &PAY
    }
);
payment!(
    EVOLVE,
    CostPlan::One(CostPart::Digivolve {
        host: CostPlacementHost::This,
        card: CostEvolutionCard::HandOrTrash {
            accept: |_| true,
            prompt: &PAY
        },
        payment: &Payment::WithoutPaying,
    })
);
payment!(
    EVOLVE_HOST,
    CostPlan::One(CostPart::Digivolve {
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx
                .all_digimons(crate::FilterData::your_digimon().exclude(ctx.self_iid.clone())),
            prompt: &HOST,
            auto_single: false,
        },
        card: CostEvolutionCard::HandOrTrash {
            accept: |_| true,
            prompt: &PAY
        },
        payment: &Payment::WithoutPaying,
    })
);
payment!(
    PAIR_SELF,
    CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
        first: CostTrashCard {
            accept: |_| true,
            prompt: &LEVEL4,
            auto_single: false
        },
        second: CostTrashCard {
            accept: |_| true,
            prompt: &LEVEL5,
            auto_single: false
        },
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx
                .all_digimons(crate::FilterData::your_digimon().exclude(ctx.self_iid.clone())),
            prompt: &HOST,
            auto_single: false,
        },
        host_first: false,
        include_self: true,
    })
);
static EVOLUTION: CardDef = CardDef {
    level: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    ..body("T549-EVOLUTION")
};
static MATERIAL: CardDef = body("T549-MATERIAL");
static TAMER: CardDef = CardDef {
    card_type: CardType::Tamer,
    dp: CardNumber::ABSENT,
    level: CardNumber::ABSENT,
    ..body("T549-TAMER")
};

fn setup(user: &CardDef) -> (Game, Registry) {
    let mut definitions = cards::all_cards();
    definitions.extend([
        &EVOLVE,
        &EVOLVE_HOST,
        &PAIR_SELF,
        &EVOLUTION,
        &TRASHES,
        &SECURITY,
        &UNDER,
        &STORED,
        &SEC_OR_STORED,
        &HAND,
        &MATERIAL,
        &TAMER,
    ]);
    let mut players = [Player::default(), Player::default()];
    for player in &mut players {
        player.deck = vec![MATERIAL.number.into(); 6];
        player.security = vec![SecCard::down(MATERIAL.number.into()); 3];
    }
    players[0]
        .battle
        .push(Instance::new(1, vec![user.number.into()]));
    let mut game = Game::from_players(players);
    game.phase = Phase::Main;
    game.turn_count = 3;
    game.memory = 5;
    game.ensure_next_iid(100);
    (game, Registry::new(definitions))
}
fn saved<'r>(engine: &Engine<'r>, registry: &'r Registry) -> Engine<'r> {
    Engine::restore(
        serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap(),
        registry,
    )
}

#[test]
fn both_trashes_share_exact_count_and_replay_preserves_owner_and_order() {
    let (mut game, registry) = setup(&TRASHES);
    game.players[0].trash = vec!["BT1-046".into(), "BT1-051".into()];
    game.players[1].trash = vec!["BT1-058".into(), "BT3-043".into()];
    let mut engine = Engine::new(game.clone(), &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let DecisionKind::ChooseGrouped {
        options,
        groups,
        min_total,
        zone_limits,
        ..
    } = &engine.decision().unwrap().kind
    else {
        panic!("shared sources");
    };
    assert_eq!(options, &["BT1-046", "BT1-051", "BT1-058", "BT3-043"]);
    assert_eq!(*min_total, 3);
    assert_eq!(zone_limits[0].max, 3);
    assert_eq!(groups[0].eligible, vec![0, 1]);
    assert_eq!(groups[1].eligible, vec![2, 3]);
    for bad in [vec![0, 1], vec![0, 1, 2, 3], vec![0, 0, 2]] {
        assert_eq!(
            engine.resume(Answer::Indices(bad)),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.game().memory, 5);
    }
    engine = saved(&engine, &registry);
    assert_eq!(
        engine.resume(Answer::Indices(vec![3, 0, 2])),
        StepResult::Idle
    );
    assert_eq!(engine.game().memory, 6);
    assert_eq!(engine.game().players[0].trash, vec!["BT1-051"]);
    assert_eq!(&engine.game().players[1].deck[..2], &["BT1-058", "BT3-043"]);
    let mut replay = Engine::new(game, &registry);
    replay.act(Action::ActivateMain { iid: 1 });
    replay.resume(Answer::Indices(vec![3, 0, 2]));
    assert_eq!(
        serde_json::to_value(engine.game()).unwrap(),
        serde_json::to_value(replay.game()).unwrap()
    );
}

#[test]
fn unavailable_exact_sources_do_not_offer_payment() {
    for user in [&TRASHES, &UNDER] {
        let (game, registry) = setup(user);
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle
        );
        assert!(engine.decision().is_none());
        assert_eq!(engine.game().memory, 5);
    }
}

#[test]
fn security_top_return_is_blind_and_returns_to_bottom() {
    let (mut game, registry) = setup(&SECURITY);
    game.players[0].security = vec![SecCard::down("BT3-043".into())];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle
    );
    assert!(engine.game().players[0].security.is_empty());
    assert_eq!(engine.game().players[0].deck[0], "BT3-043");
    assert_eq!(engine.game().memory, 6);
    assert!(
        !serde_json::to_string(&engine.event_log().project(EventViewer::Public))
            .unwrap()
            .contains("BT3-043")
    );
}

#[test]
fn six_materials_share_battle_link_and_trash_without_consuming_host() {
    let (mut game, registry) = setup(&UNDER);
    game.players[0]
        .battle
        .push(Instance::new(2, vec![MATERIAL.number.into()]).with_links(vec!["BT1-046".into()]));
    game.players[0].trash = vec![
        "BT1-051".into(),
        "BT1-058".into(),
        "BT3-043".into(),
        MATERIAL.number.into(),
    ];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let DecisionKind::ChooseMaterials {
        options,
        zones,
        locations,
        ..
    } = &engine.decision().unwrap().kind
    else {
        panic!("mixed six");
    };
    assert_eq!(options.len(), 6);
    assert_eq!(
        zones,
        &[
            CardZone::Battle,
            CardZone::Link,
            CardZone::Trash,
            CardZone::Trash,
            CardZone::Trash,
            CardZone::Trash
        ]
    );
    assert_eq!(
        locations[1],
        Some(crate::PickLocationData {
            iid: 2,
            position: Some(0)
        })
    );
    assert_eq!(
        engine.resume(Answer::Indices(vec![0, 1, 2, 3, 4])),
        StepResult::AwaitDecision
    );
    engine = saved(&engine, &registry);
    assert_eq!(
        engine.resume(Answer::Indices(vec![5, 4, 3, 2, 1, 0])),
        StepResult::Idle
    );
    assert_eq!(engine.game().memory, 6);
    assert_eq!(engine.game().players[0].battle.len(), 1);
    assert!(engine.game().players[0].trash.is_empty());
    let stack = engine.game().players[0].battle[0].slots();
    assert_eq!(stack.len(), 7);
    assert_eq!(stack.last().unwrap().card.number(), UNDER.number);
    assert_eq!(
        stack
            .iter()
            .map(|c| c.card.number().as_str())
            .collect::<Vec<_>>(),
        vec![
            MATERIAL.number,
            "BT1-046",
            "BT1-051",
            "BT1-058",
            "BT3-043",
            MATERIAL.number,
            UNDER.number
        ]
    );
}

#[test]
fn stored_two_route_requires_bottom_prefix_and_hides_decision_from_opponent() {
    let (mut game, registry) = setup(&STORED);
    game.players[0].battle.push(
        Instance::new(2, vec![TAMER.number.into()]).with_stored_facedown(vec![
            "BT1-046".into(),
            "BT1-051".into(),
            "BT3-043".into(),
        ]),
    );
    let mut engine = Engine::new(game, &registry);
    engine.act(Action::ActivateMain { iid: 1 });
    let DecisionKind::ChooseGrouped {
        options,
        combos,
        locations,
        ..
    } = &engine.decision().unwrap().kind
    else {
        panic!("routes")
    };
    assert_eq!(options, &[STORED.number, "BT3-043", "BT1-051"]);
    assert_eq!(combos, &[vec![0], vec![1, 2]]);
    assert_eq!(locations[2].as_ref().unwrap().position, Some(1));
    let private = serde_json::to_string(
        &player_view(engine.game(), 1, &registry).expect("board query settles"),
    )
    .unwrap();
    assert!(!private.contains("BT1-046"));
    assert!(!private.contains("BT1-051"));
    for bad in [vec![1], vec![0, 1], vec![0, 1, 2]] {
        assert_eq!(
            engine.resume(Answer::Indices(bad)),
            StepResult::AwaitDecision
        )
    }
    engine = saved(&engine, &registry);
    assert_eq!(engine.resume(Answer::Indices(vec![2, 1])), StepResult::Idle);
    assert_eq!(engine.game().players[0].trash, vec!["BT3-043", "BT1-051"]);
    assert_eq!(engine.game().players[0].battle[1].face_down_ids().len(), 1);
    assert_eq!(engine.game().memory, 6);
}

#[test]
fn stored_security_and_hand_destination_are_complete_alternative_routes() {
    let (mut game, registry) = setup(&SEC_OR_STORED);
    game.players[0].battle.push(
        Instance::new(2, vec![TAMER.number.into()]).with_stored_facedown(vec!["BT1-046".into()]),
    );
    let mut engine = Engine::new(game, &registry);
    engine.act(Action::ActivateMain { iid: 1 });
    let DecisionKind::ChooseGrouped { options, .. } = &engine.decision().unwrap().kind else {
        panic!("blind security")
    };
    assert_eq!(options[0], crate::decision::HIDDEN_OPTION);
    assert_eq!(
        engine.resume(Answer::Indices(vec![0, 1])),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.resume(Answer::Indices(vec![0])), StepResult::Idle);
    assert_eq!(engine.game().players[0].security.len(), 2);
    for place in [false, true] {
        let (mut game, registry) = setup(&HAND);
        game.players[0].hand = vec!["BT1-046".into()];
        game.players[0]
            .battle
            .push(Instance::new(2, vec![TAMER.number.into()]));
        let mut engine = Engine::new(game, &registry);
        engine.act(Action::ActivateMain { iid: 1 });
        let DecisionKind::ChooseGrouped {
            options, combos, ..
        } = &engine.decision().unwrap().kind
        else {
            panic!("hand routes")
        };
        assert_eq!(options.len(), 3);
        assert_eq!(combos, &[vec![0], vec![1, 2]]);
        assert_eq!(
            engine.resume(Answer::Indices(vec![1])),
            StepResult::AwaitDecision
        );
        engine = saved(&engine, &registry);
        assert_eq!(
            engine.resume(Answer::Indices(if place { vec![1, 2] } else { vec![0] })),
            StepResult::Idle
        );
        assert!(engine.game().players[0].hand.is_empty());
        assert_eq!(engine.game().memory, 6);
        assert_eq!(
            engine.game().players[0].battle[1].face_down_ids().len(),
            usize::from(place)
        );
        assert_eq!(engine.game().players[0].trash.len(), usize::from(!place));
    }
}

static GUARD: CardDef = CardDef {
    effects: &[Effect::new(
        When::WouldLeave,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::replace(
                    crate::ReplaceData::PreventLeave,
                ))
            },
        },
    )],
    ..body("T549-GUARD")
};
payment!(
    TOP_SECURITY,
    CostPlan::One(CostPart::FieldTopToSecurity {
        host: CostPlacementHost::This,
        bottom: true
    })
);
#[test]
fn partial_material_payment_keeps_actual_movements_and_withholds_benefit() {
    let (mut game, base) = setup(&UNDER);
    let mut defs = cards::all_cards();
    defs.extend([&UNDER, &GUARD, &MATERIAL]);
    let registry = Registry::new(defs);
    drop(base);
    game.players[0].battle.push(
        Instance::new(
            2,
            vec![
                MATERIAL.number.into(),
                MATERIAL.number.into(),
                GUARD.number.into(),
            ],
        )
        .with_links(vec!["BT1-046".into()]),
    );
    game.players[0].trash = vec![
        "BT1-051".into(),
        "BT1-058".into(),
        "BT3-043".into(),
        MATERIAL.number.into(),
    ];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.resume(Answer::Indices(vec![0, 1, 2, 3, 4, 5])),
        StepResult::Idle
    );
    assert_eq!(engine.game().memory, 5);
    assert_eq!(engine.game().players[0].battle.len(), 2);
    assert_eq!(engine.game().players[0].battle[0].stack().len(), 6);
    assert_eq!(engine.game().players[0].battle[1].stack().len(), 3);
    assert!(engine.game().players[0].battle[1].links().is_empty());
    assert!(engine.game().players[0].trash.is_empty());
}
#[test]
fn top_to_security_cost_keeps_the_remaining_stack_on_the_field() {
    let (mut game, base) = setup(&TOP_SECURITY);
    let registry = Registry::new(vec![&TOP_SECURITY, &MATERIAL]);
    drop(base);
    game.players[0].battle[0] =
        Instance::new(1, vec![MATERIAL.number.into(), TOP_SECURITY.number.into()]);
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle
    );
    assert_eq!(engine.game().memory, 6);
    assert_eq!(
        engine.game().players[0].battle[0].stack(),
        vec![MATERIAL.number]
    );
    assert_eq!(
        engine.game().players[0].security[0].card.number(),
        TOP_SECURITY.number
    );
    assert!(engine.game().players[0].trash.is_empty());
}

#[test]
fn returned_digi_egg_counts_as_paid_and_goes_to_its_owners_egg_deck() {
    let (mut game, registry) = setup(&TRASHES);
    game.players[0].trash = vec!["ST1-01".into(), "BT1-046".into()];
    game.players[1].trash = vec!["BT1-051".into()];
    let mut engine = Engine::new(game, &registry);
    engine.act(Action::ActivateMain { iid: 1 });
    assert_eq!(
        engine.resume(Answer::Indices(vec![0, 1, 2])),
        StepResult::Idle
    );
    assert_eq!(engine.game().memory, 6);
    assert_eq!(engine.game().players[0].egg_deck[0], "ST1-01");
    assert!(!engine.game().players[0].deck.iter().any(|c| c == "ST1-01"));
}

payment!(
    LIVE_COLOR,
    CostPlan::One(CostPart::PlaceBattleLinkTrashUnder {
        count: 6,
        accept: |card| card.has_color(Color::Red),
        host: CostPlacementHost::This,
        prompt: &PAY
    })
);
static RED: CardDef = CardDef {
    colors: &[Color::Red],
    ..body("T549-RED")
};
#[test]
fn mixed_materials_read_current_field_colors_and_loose_printed_colors() {
    for changed in [false, true] {
        let (mut game, base) = setup(&LIVE_COLOR);
        let mut definitions = cards::all_cards();
        definitions.extend([&LIVE_COLOR, &RED, &MATERIAL]);
        let registry = Registry::new(definitions);
        drop(base);
        let mut field = Instance::new(2, vec![MATERIAL.number.into()]);
        if changed {
            field = field.with_buffs(vec![Buff::rule(
                BuffKind::OverrideCardInfo {
                    name: None,
                    colors: vec![Color::Red],
                    base_dp: None,
                },
                crate::DurationData::Permanent,
            )]);
        }
        game.players[0].battle.push(field);
        game.players[0].trash = vec![RED.number.into(); 5];
        let mut engine = Engine::new(game, &registry);
        if changed {
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.resume(Answer::Indices((0..6).collect())),
                StepResult::Idle
            );
            assert_eq!(engine.game().memory, 6);
        } else {
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::Idle
            );
            assert_eq!(engine.game().memory, 5);
        }
    }
}
#[test]
fn immune_host_does_not_protect_its_independent_link_cards() {
    let (mut game, registry) = setup(&UNDER);
    game.players[0].battle.push(
        Instance::new(2, vec![MATERIAL.number.into()])
            .with_links(vec![MATERIAL.number.into()])
            .with_buffs(vec![Buff::rule(
                BuffKind::Immune(Immunity::OtherEffectsOfType(CardType::Digimon)),
                crate::DurationData::Permanent,
            )]),
    );
    game.players[0].trash = vec![MATERIAL.number.into(); 5];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    let DecisionKind::ChooseMaterials { zones, .. } = &engine.decision().unwrap().kind else {
        panic!("link sources")
    };
    assert_eq!(
        zones,
        &[
            CardZone::Link,
            CardZone::Trash,
            CardZone::Trash,
            CardZone::Trash,
            CardZone::Trash,
            CardZone::Trash
        ]
    );
    assert_eq!(
        engine.resume(Answer::Indices((0..6).collect())),
        StepResult::Idle
    );
    assert_eq!(engine.game().memory, 6);
    assert_eq!(engine.game().players[0].battle[1].stack().len(), 1);
    assert!(engine.game().players[0].battle[1].links().is_empty());
}

#[test]
fn prohibited_field_departure_cannot_supply_a_sixth_material() {
    let (mut game, registry) = setup(&UNDER);
    game.players[0].battle.push(
        Instance::new(2, vec![MATERIAL.number.into()])
            .with_links(vec![MATERIAL.number.into(); 1])
            .with_buffs(vec![Buff::rule(
                BuffKind::Immune(Immunity::NonDeletionLeave),
                crate::DurationData::Permanent,
            )]),
    );
    game.players[0].trash = vec![MATERIAL.number.into(); 4];
    let mut engine = Engine::new(game, &registry);
    let result = engine.act(Action::ActivateMain { iid: 1 });
    assert_eq!(result, StepResult::Idle, "{:?}", engine.decision());
    assert!(engine.decision().is_none());
    assert_eq!(engine.game().memory, 5);
}

#[test]
fn evolution_payment_combines_hand_and_trash_with_the_compatible_host() {
    for explicit_host in [false, true] {
        for from_trash in [false, true] {
            let (mut game, registry) = setup(if explicit_host { &EVOLVE_HOST } else { &EVOLVE });
            if explicit_host {
                game.players[0]
                    .battle
                    .push(Instance::new(2, vec![MATERIAL.number.into()]));
            }
            game.players[0].hand = vec![EVOLUTION.number.into()];
            game.players[0].trash = vec![EVOLUTION.number.into()];
            let original = game.clone();
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            let kind = &engine.decision().unwrap().kind;
            let zones = match kind {
                DecisionKind::ChooseCards { zones, .. }
                | DecisionKind::ChooseGrouped { zones, .. } => zones,
                _ => panic!("shared sources"),
            };
            assert_eq!(&zones[..2], &[CardZone::Hand, CardZone::Trash]);
            let answer = if explicit_host {
                Answer::Indices(vec![usize::from(from_trash), 2])
            } else {
                Answer::Indices(vec![usize::from(from_trash)])
            };
            engine = saved(&engine, &registry);
            assert_eq!(engine.resume(answer.clone()), StepResult::Idle);
            assert_eq!(engine.game().memory, 6);
            let target = usize::from(explicit_host);
            assert_eq!(
                engine.game().players[0].battle[target].stack_top().unwrap(),
                EVOLUTION.number
            );
            assert_eq!(
                engine.game().players[0].trash.len(),
                usize::from(!from_trash)
            );
            assert_eq!(
                engine.game().players[0].hand.len(),
                1 + usize::from(from_trash)
            );
            let mut replay = Engine::new(original, &registry);
            replay.act(Action::ActivateMain { iid: 1 });
            replay.resume(answer);
            assert_eq!(
                serde_json::to_value(engine.game()).unwrap(),
                serde_json::to_value(replay.game()).unwrap()
            );
        }
    }
}

#[test]
fn free_evolution_payment_still_requires_a_legal_source_from_either_zone() {
    let (mut game, registry) = setup(&EVOLVE);
    game.players[0].battle[0] =
        Instance::new(1, vec![EVOLVE.number.into()]).with_buffs(vec![Buff::rule(
            BuffKind::OverrideCardInfo {
                name: None,
                colors: vec![Color::Red],
                base_dp: None,
            },
            crate::DurationData::Permanent,
        )]);
    game.players[0].hand = vec![EVOLUTION.number.into()];
    game.players[0].trash = vec![EVOLUTION.number.into()];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::Idle
    );
    assert!(engine.decision().is_none());
    assert_eq!(engine.game().memory, 5);
}

#[test]
fn include_self_requires_the_source_to_be_able_to_leave() {
    for protected in [false, true] {
        let (mut game, registry) = setup(&PAIR_SELF);
        if protected {
            game.players[0].battle[0] =
                Instance::new(1, vec![PAIR_SELF.number.into()]).with_buffs(vec![Buff::rule(
                    BuffKind::Immune(Immunity::NonDeletionLeave),
                    crate::DurationData::Permanent,
                )]);
        }
        game.players[0]
            .battle
            .push(Instance::new(2, vec![MATERIAL.number.into()]));
        game.players[0].trash = vec![MATERIAL.number.into(); 2];
        let mut engine = Engine::new(game, &registry);
        let result = engine.act(Action::ActivateMain { iid: 1 });
        if protected {
            assert_eq!(result, StepResult::Idle);
            assert!(engine.decision().is_none());
            assert_eq!(engine.game().players[0].trash.len(), 2);
            assert_eq!(engine.game().memory, 5);
        } else {
            assert_eq!(result, StepResult::AwaitDecision);
            engine = saved(&engine, &registry);
            assert_eq!(
                crate::cards::common::resume_with_placement_order(
                    &mut engine,
                    Answer::Indices(vec![0, 1, 2, 3]),
                ),
                StepResult::Idle
            );
            assert_eq!(engine.game().players[0].battle.len(), 1);
            assert_eq!(engine.game().players[0].battle[0].stack().len(), 4);
            assert!(engine.game().players[0].trash.is_empty());
            assert_eq!(engine.game().memory, 6);
        }
    }
}

#[test]
fn include_self_partial_payment_keeps_trash_moves_without_reward() {
    static PROTECT_SOURCE: CardDef = CardDef {
        effects: &[Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::replace(
                        crate::ReplaceData::PreventLeaves {
                            targets: vec![ctx.game.test_reference(1)],
                        },
                    ))
                },
            },
        )],
        ..body("T549-PROTECT-SOURCE")
    };
    let (mut game, _) = setup(&PAIR_SELF);
    let registry = Registry::new(vec![&PAIR_SELF, &MATERIAL, &PROTECT_SOURCE]);
    game.players[0].battle.extend([
        Instance::new(2, vec![MATERIAL.number.into()]),
        Instance::new(3, vec![PROTECT_SOURCE.number.into()]),
    ]);
    game.players[0].trash = vec![MATERIAL.number.into(); 2];
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::ActivateMain { iid: 1 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        crate::cards::common::resume_with_placement_order(
            &mut engine,
            Answer::Indices(vec![0, 1, 2, 3])
        ),
        StepResult::Idle,
    );
    assert_eq!(engine.game().players[0].battle.len(), 3);
    assert_eq!(engine.game().players[0].battle[0].stack().len(), 1);
    assert_eq!(engine.game().players[0].battle[1].stack().len(), 3);
    assert!(engine.game().players[0].trash.is_empty());
    assert_eq!(engine.game().memory, 5);
}
