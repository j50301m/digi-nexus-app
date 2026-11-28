//! Placement order, information boundaries and replay controls.
use super::*;

fn board() -> Game {
    let mut game = Game::new();
    game.phase = Phase::Main;
    game.memory = 10;
    game.turn_count = 2;
    game.next_iid = 10;
    game.players[0]
        .battle
        .push(Instance::new(1, vec!["ST1-12".into()]));
    game
}

#[test]
fn loose_source_order_is_independent_of_removal_indices_and_destination_end() {
    let registry = crate::card_registry();
    for bottom in [false, true] {
        let mut game = board();
        game.players[0].trash = vec!["ST1-02".into(), "ST1-03".into(), "ST1-02".into()];
        game.players[0].deck = vec!["ST1-04".into()];
        game.ensure_card_ids();
        let original: Vec<_> = game.players[0]
            .trash
            .iter()
            .map(|c| c.identity.cid)
            .collect();
        let answers = [Answer::Indices(vec![1, 0, 2])];
        let mut sim = Sim::new(&mut game, &registry, &answers);
        let report = sim
            .return_trash_to_deck_together(
                vec![(0, vec![2, 0, 1])],
                bottom,
                None,
                1,
                PlacementOrder::Choose,
            )
            .unwrap();
        assert_eq!(report.count(), 3);
        assert!(report.took());
        let copies: Vec<_> = sim.game.players[0]
            .deck
            .iter()
            .filter(|c| c.number() != "ST1-04")
            .map(|c| c.identity.cid)
            .collect();
        assert_eq!(copies, [original[1], original[2], original[0]]);
        assert_eq!(
            sim.game.players[0].deck[if bottom { 3 } else { 0 }],
            "ST1-04"
        );
        assert!(
            matches!(&sim.events[0], ClientEvent::Revealed {player:1,cards} if cards == &["ST1-02", "ST1-02", "ST1-03"])
        );
    }
}

#[test]
fn hidden_order_uses_anonymous_slots_and_never_acquires_identities() {
    let registry = crate::card_registry();
    let mut game = board();
    game.players[1].deck = vec!["ST1-02".into(), "ST1-03".into()];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    let before = sim
        .decisions
        .information
        .capture(sim.game, ZoneId::Deck(1), 0)
        .unwrap();
    let pending = sim
        .order_placement_slots(
            vec![(ZoneId::Deck(1), 1), (ZoneId::Deck(1), 0)],
            0,
            None,
            PlacementDestination::Security(1),
        )
        .unwrap_err();
    assert_eq!(pending.0.chooser, 0);
    assert!(pending.0.prompt.revealed.is_empty());
    let DecisionKind::OrderCards {
        options, selected, ..
    } = pending.0.kind
    else {
        panic!("order required")
    };
    assert_eq!(options, ["", ""]);
    assert_eq!(selected, [0, 1]);
    assert_eq!(
        sim.decisions
            .information
            .capture(sim.game, ZoneId::Deck(1), 0)
            .unwrap(),
        before
    );
    assert!(sim.events.is_empty());
    assert_eq!(sim.game.players[1].deck.len(), 2);
}

#[test]
fn field_and_loose_cards_share_one_order_before_any_card_moves() {
    let registry = crate::card_registry();
    let mut game = board();
    game.players[0].trash = vec!["ST1-02".into(), "ST1-03".into()];
    game.players[0]
        .battle
        .push(Instance::new(2, vec!["ST1-04".into()]));
    let selected = vec![
        crate::UnderCardPlacementData::Trash {
            player: 0,
            index: 1,
            bottom: true,
        },
        crate::UnderCardPlacementData::Field { iid: 2 },
        crate::UnderCardPlacementData::Trash {
            player: 0,
            index: 0,
            bottom: true,
        },
    ];
    let mut sim = Sim::new(&mut game, &registry, &[]);
    let pending = sim
        .place_cards_under_together(1, selected.clone(), None, 0, 0, PlacementOrder::Choose)
        .unwrap_err();
    let DecisionKind::OrderCards { options, .. } = pending.0.kind else {
        panic!("order required")
    };
    assert_eq!(options, ["ST1-03", "ST1-04", "ST1-02"]);
    assert_eq!(sim.game.players[0].trash.len(), 2);
    assert_eq!(sim.game.players[0].battle.len(), 2);
    assert_eq!(sim.game.players[0].battle[0].stack.len(), 1);
    assert!(sim.events.is_empty());
    drop(sim);
    let answers = [Answer::Indices(vec![2, 0, 1])];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    sim.place_cards_under_together(1, selected, None, 0, 0, PlacementOrder::Choose)
        .unwrap();
    assert_eq!(
        sim.game.players[0].battle[0].stack(),
        ["ST1-04", "ST1-03", "ST1-02", "ST1-12"]
    );
    assert!(sim.game.players[0].trash.is_empty());
    assert!(
        matches!(&sim.events[0], ClientEvent::Revealed {cards,..} if cards == &["ST1-02", "ST1-03", "ST1-04"])
    );
}

#[test]
fn trash_to_facedown_reveals_order_before_placement_and_keeps_faces_down() {
    let registry = crate::card_registry();
    let mut game = board();
    game.players[0].trash = vec!["ST1-02".into(), "ST1-03".into()];
    let answers = [Answer::Indices(vec![1, 0])];
    let mut sim = Sim::new(&mut game, &registry, &answers);
    assert!(
        sim.op_place_facedown_as_digivolution(
            0,
            1,
            FacedownSource::Trash {
                order: PlacementOrder::Choose,
                indices: vec![0, 1]
            },
            0,
            0,
            None
        )
        .unwrap()
    );
    assert!(
        matches!(&sim.events[0], ClientEvent::Revealed {cards,..} if cards == &["ST1-03", "ST1-02"])
    );
    let stack = &sim.game.players[0].battle[0].stack;
    assert_eq!(stack[0].card, "ST1-02");
    assert_eq!(stack[1].card, "ST1-03");
    assert!(stack[..2].iter().all(|card| card.face_down));
}

#[test]
fn same_zone_permutation_keeps_faces_knowledge_and_copy_generation() {
    let registry = crate::card_registry();
    let mut game = board();
    game.players[0].security = vec![SecCard::down("ST1-02".into()), SecCard::up("ST1-02".into())];
    game.ensure_card_ids();
    let originals: Vec<_> = game.players[0]
        .security
        .iter()
        .map(|c| c.card.identity)
        .collect();
    let mut sim = Sim::new(&mut game, &registry, &[]);
    sim.decisions
        .information
        .remember(ZoneId::Security(0), 0, KnownIdentity::PUBLIC);
    let tracked = sim
        .decisions
        .information
        .track_public(sim.game, ZoneId::Security(0), 0)
        .unwrap();
    assert!(sim.reorder_zone_slots(ZoneId::Security(0), &[0, 1]));
    assert_eq!(
        sim.decisions.information.tracked_slot(tracked),
        Some((ZoneId::Security(0), 1))
    );
    let security = &sim.game.players[0].security;
    assert_eq!(security[0].card.identity, originals[1]);
    assert_eq!(security[1].card.identity, originals[0]);
    assert!(security[0].faceup);
    assert!(!security[1].faceup);
    assert!(
        sim.decisions
            .information
            .capture(sim.game, ZoneId::Security(0), 1)
            .unwrap()
            .is_public()
    );
    assert!(sim.events.is_empty());
    assert!(!sim.reorder_zone_slots(ZoneId::Security(0), &[0, 0]));
}

static RETURNER: CardDef = CardDef {
    number: "T-453-RETURNER",
    card_type: CardType::Tamer,
    play_cost: CardNumber::new(1),
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                        order: PlacementOrder::Choose,
                        selections: vec![(1, vec![1, 0])],
                        bottom: false,
                    }),
                ]))
            },
        },
    )],
    ..CardDef::EMPTY
};
#[test]
fn controller_orders_opponents_cards_and_rejected_answer_restores_without_partial_placement() {
    let registry = Registry::new(vec![&RETURNER]);
    let mut game = board();
    game.players[0].battle.clear();
    game.players[0].hand = vec![RETURNER.number.into()];
    game.players[1].trash = vec![RETURNER.number.into(), RETURNER.number.into()];
    game.ensure_card_ids();
    let originals: Vec<_> = game.players[1]
        .trash
        .iter()
        .map(|c| c.identity.cid)
        .collect();
    let mut engine = Engine::new(game, &registry);
    assert_eq!(
        engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(engine.decision().unwrap().chooser, 0);
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![0, 0])),
        StepResult::AwaitDecision
    );
    let snapshot = serde_json::to_vec(&engine.snapshot()).unwrap();
    let mut restored = Engine::restore(serde_json::from_slice(&snapshot).unwrap(), &registry);
    assert_eq!(
        serde_json::to_value(engine.decision()).unwrap(),
        serde_json::to_value(restored.decision()).unwrap()
    );
    for e in [&mut engine, &mut restored] {
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 0])),
            StepResult::Idle
        );
        assert!(e.committed().players[1].trash.is_empty());
        let copies: Vec<_> = e.committed().players[1]
            .deck
            .iter()
            .map(|c| c.identity.cid)
            .collect();
        assert_eq!(copies, [originals[1], originals[0]]);
    }
    assert_eq!(
        serde_json::to_value(engine.committed()).unwrap(),
        serde_json::to_value(restored.committed()).unwrap()
    );
}

#[test]
fn apocalymon_orders_field_and_trash_together_before_staging_including_spiral_mountain() {
    let registry = crate::card_registry();
    for field in ["BT15-031", "EX10-072"] {
        let mut game = board();
        game.players[0].battle = vec![Instance::new(1, vec![field.into()])];
        game.players[0].hand = vec!["BT15-102".into()];
        game.players[0].trash = vec!["BT15-079".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseCards { options, max, .. } if options == &[field, "BT15-079"] && *max >= 2),
            "{field}: both source areas are selectable together"
        );
        assert_eq!(
            engine.decision().unwrap().prompt.selection_order,
            vec![0, 1]
        );
        assert!(engine.game().players[0].battle.iter().any(|i| i.iid == 1));
        assert_eq!(engine.game().players[0].trash.len(), 1);
        assert!(engine.game().pending_play_under_cards.is_empty());
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![1, 0])),
            StepResult::Idle
        );
        let played = engine.committed().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|c| c == "BT15-102"))
            .unwrap();
        assert_eq!(played.stack(), &[field, "BT15-079", "BT15-102"]);
        assert_eq!(engine.committed().memory, 3);
    }
}

#[test]
fn restricted_hand_returns_disclose_identity_and_order_but_unrestricted_returns_stay_private() {
    let registry = crate::card_registry();
    for reveal in [false, true] {
        let mut game = board();
        game.players[0].hand = vec!["ST1-02".into(), "ST1-03".into()];
        let answers = [Answer::Indices(vec![1, 0])];
        let mut sim = Sim::new(&mut game, &registry, &answers);
        let sources = [0, 1]
            .map(|i| {
                if reveal {
                    DeckReturnSource::RevealedHand(i)
                } else {
                    DeckReturnSource::Hand(i)
                }
            })
            .to_vec();
        sim.return_cards_to_deck_top(0, sources, None, 0, PlacementOrder::Choose)
            .unwrap();
        let public: Vec<_> = sim
            .events
            .iter()
            .filter_map(|event| match event {
                ClientEvent::Revealed { cards, .. } => Some(cards.clone()),
                _ => None,
            })
            .collect();
        if reveal {
            assert_eq!(public.last().unwrap(), &["ST1-03", "ST1-02"]);
            assert!(matches!(
                sim.events.first(),
                Some(ClientEvent::Revealed { .. })
            ));
        } else {
            assert!(public.is_empty());
        }
        assert_eq!(
            sim.game.players[0]
                .deck
                .iter()
                .map(|c| c.number().as_str())
                .collect::<Vec<_>>(),
            ["ST1-02", "ST1-03"]
        );
        assert_eq!(
            sim.decisions
                .information
                .capture(sim.game, ZoneId::Deck(0), 1)
                .unwrap()
                .is_public(),
            reveal
        );
    }
}

static TRASH_PAYING_PROTECTOR: CardDef = CardDef {
    number: "T-453-PROTECTOR",
    card_type: CardType::Digimon,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    effects: &[Effect::new(
        When::WouldLeave,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![crate::OpData::Simultaneous(
                        crate::SimultaneousData::ReturnTrashToDeck {
                            order: PlacementOrder::Choose,
                            selections: vec![(0, vec![0])],
                            bottom: true,
                        },
                    )],
                    replace: crate::ReplaceData::PreventLeave,
                }))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[test]
fn leave_replacement_cannot_substitute_another_trash_card_for_the_selected_copy() {
    let registry = Registry::new(vec![&TRASH_PAYING_PROTECTOR]);
    for staged in [false, true] {
        let mut game = board();
        game.players[0]
            .battle
            .push(Instance::new(2, vec![TRASH_PAYING_PROTECTOR.number.into()]));
        game.players[0].trash = vec!["ST1-02".into(), "ST1-03".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        if staged {
            let report = sim
                .stage_play_cards_together(
                    0,
                    vec![PlayStageSource::Battle(2), PlayStageSource::Trash(0)],
                    None,
                    0,
                    0,
                    PlacementOrder::Choose,
                )
                .unwrap();
            assert!(!report.took());
            assert!(sim.game.pending_play_under_cards.is_empty());
        } else {
            sim.place_cards_under_together(
                1,
                vec![
                    crate::UnderCardPlacementData::Field { iid: 2 },
                    crate::UnderCardPlacementData::Trash {
                        player: 0,
                        index: 0,
                        bottom: true,
                    },
                ],
                None,
                0,
                0,
                PlacementOrder::Choose,
            )
            .unwrap();
            assert_eq!(sim.game.players[0].battle[0].stack().len(), 1);
        }
        assert_eq!(sim.game.players[0].trash, ["ST1-03"]);
        assert_eq!(sim.game.players[0].deck, ["ST1-02"]);
        assert!(sim.game.players[0].battle.iter().any(|i| i.iid == 2));
    }
}

#[test]
fn placement_prompts_name_the_destination_owner_in_all_languages() {
    let registry = crate::card_registry();
    for owner in [0, 1] {
        let mut game = board();
        game.players[owner].trash = vec!["ST1-02".into(), "ST1-03".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let pending = sim
            .return_trash_to_deck_together(
                vec![(owner, vec![0, 1])],
                true,
                None,
                0,
                PlacementOrder::Choose,
            )
            .unwrap_err();
        let label = pending.0.prompt.label.unwrap();
        if owner == 0 {
            assert_eq!(label.en, "Your deck bottom: order top to bottom");
            assert_eq!(label.ja, "自分のデッキの下：上から順に並べる");
            assert_eq!(label.zh_hant, "我方卡組下面：由上到下排列");
            assert_eq!(label.zh_hans, "我方卡组最下方：从上到下排列");
        } else {
            assert_eq!(label.en, "Opponent's deck bottom: order top to bottom");
            assert_eq!(label.ja, "相手のデッキの下：上から順に並べる");
            assert_eq!(label.zh_hant, "對方卡組下面：由上到下排列");
            assert_eq!(label.zh_hans, "对方卡组最下方：从上到下排列");
        }
    }
}
