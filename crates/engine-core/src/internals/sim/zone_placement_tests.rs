//! Synthetic mechanism controls; printed-card acceptance is tested in P_048.
use super::*;

thread_local! {
    static OBSERVED: std::cell::RefCell<Vec<crate::CardPlacementReceipt<crate::CardIdentities>>> = const { std::cell::RefCell::new(Vec::new()) };
}

const fn observer(when: When) -> Effect {
    Effect::new(
        when,
        EffectBox {
            active_at: EffectLocation::Top,
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                OBSERVED.with(|facts| facts.borrow_mut().extend_from_slice(ctx.event.placements()));
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )
}

static WATCHER: CardDef = CardDef {
    number: "PLACEMENT-WATCHER",
    name: "Placement watcher",
    card_type: CardType::Digimon,
    dp: CardNumber::new(9000),
    level: CardNumber::new(4),
    effects: &[observer(When::CardPlacedInZone)],
    ..CardDef::EMPTY
};
static TOKEN: CardDef = CardDef {
    number: "PLACEMENT-TOKEN",
    name: "Placement token",
    token: true,
    card_type: CardType::Digimon,
    dp: CardNumber::new(6000),
    level: CardNumber::new(3),
    ..CardDef::EMPTY
};
static STORED_WATCHER: CardDef = CardDef {
    number: "PLACEMENT-STORED-WATCHER",
    name: "Stored watcher",
    card_type: CardType::Digimon,
    dp: CardNumber::new(9000),
    level: CardNumber::new(4),
    effects: &[observer(When::AnyUnderTamerTrashed)],
    ..CardDef::EMPTY
};

fn registry() -> Registry {
    let mut cards = crate::cards::all_cards();
    cards.extend([&WATCHER, &TOKEN, &STORED_WATCHER]);
    Registry::new(cards)
}
fn board() -> Game {
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 2;
    g.memory = 10;
    g.next_iid = 30;
    for p in &mut g.players {
        p.deck = vec!["ST1-03".into(); 8];
        p.security = vec![SecCard::down("ST1-03".into()); 3];
    }
    g.players[0]
        .battle
        .push(Instance::new(1, vec![WATCHER.number.into()]));
    g
}
fn source() -> Option<EffectSource<'static>> {
    Some(EffectSource::effect(WATCHER.number, BoxIdx::Effect(0)))
}
fn receipts(g: &Game) -> Vec<CardPlacement> {
    g.pending
        .iter()
        .filter(|p| p.source == WATCHER.number)
        .flat_map(|p| p.event.placements().iter().cloned())
        .collect()
}

#[test]
fn trash_return_batch_preserves_all_members_and_one_delivery_across_save() {
    let reg = registry();
    let mut g = board();
    g.players[0].trash = vec!["ST1-03".into(), "ST1-06".into(), "ST1-09".into()];
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.apply_op(
        crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
            selections: vec![(0, vec![2, 0, 1])],
            bottom: true,
            order: PlacementOrder::Selected,
        }),
        source(),
        0,
        4,
    )
    .unwrap();
    drop(sim);
    assert_eq!(g.pending.len(), 1);
    let facts = receipts(&g);
    assert_eq!(facts.len(), 3);
    for fact in &facts {
        assert!(fact.returned_from_trash(0));
        assert!(fact.increases_deck_by(0));
        assert!(!fact.increases_deck_by(1));
        assert!(!fact.deemed());
    }
    let saved = serde_json::to_vec(&g).unwrap();
    let restored: Game = serde_json::from_slice(&saved).unwrap();
    assert_eq!(receipts(&restored), facts);
    assert_eq!(restored.pending.len(), 1);
    assert!(restored.placements.is_empty());
}

#[test]
fn token_destinations_are_observed_without_a_recoverable_card() {
    let reg = registry();
    for (op, expected) in [
        (crate::OpData::Delete { iid: 2 }, PlacementZone::Trash(1)),
        (
            crate::OpData::ReturnToHand { iid: 2 },
            PlacementZone::Hand(1),
        ),
        (
            crate::OpData::ReturnToDeckBottom { iid: 2, top: false },
            PlacementZone::Deck(1),
        ),
        (
            crate::OpData::ReturnToDeckBottom { iid: 2, top: true },
            PlacementZone::Deck(1),
        ),
        (
            crate::OpData::FieldToSecurity {
                iid: 2,
                top: true,
                face_up: false,
            },
            crate::PlacementZoneData::Security(1),
        ),
        (
            crate::OpData::PlaceUnderAsDigivolution { source: 2, host: 1 },
            PlacementZone::Under { owner: 0, host: 1 },
        ),
    ] {
        let mut g = board();
        g.players[1]
            .battle
            .push(Instance::new(2, vec![TOKEN.number.into()]));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(op, source(), 0, 0).unwrap();
        drop(sim);
        let facts = receipts(&g);
        assert_eq!(facts.len(), 1, "{expected:?}");
        assert_eq!(facts[0].from(), crate::PlacementZoneData::Battle(1));
        assert_eq!(facts[0].to(), expected);
        assert!(facts[0].deemed());
        assert!(!facts[0].increases_deck_by(0));
        assert!(
            !crate::LiveEvent::CardsPlaced {
                members: facts.clone()
            }
            .placement_timings()
            .contains(&(When::DeckIncreased, None))
        );
        assert_eq!(facts[0].by_effect().unwrap().controller, 0);
        assert!(g.players[1].battle.is_empty());
        assert!(g.players.iter().all(|p| p.trash.is_empty()
            && p.hand.is_empty()
            && p.deck.len() == 8
            && p.security.len() == 3));
        assert_eq!(g.players[0].battle[0].stack().len(), 1);
    }
}

#[test]
fn reveal_return_and_reordering_are_not_deck_increases() {
    let reg = registry();
    let mut g = board();
    let mut sim = Sim::new(&mut g, &reg, &[]);
    let batch = sim.begin_owned_deck_reveal(0, 2).unwrap();
    sim.apply_op(
        crate::OpData::ReturnRevealedOrdered {
            batch: RevealBatch::new(batch),
            to_top_offsets: Vec::new(),
            to_bottom_offsets: vec![DeckOffset(0), DeckOffset(1)],
        },
        source(),
        0,
        0,
    )
    .unwrap();
    drop(sim);
    assert!(receipts(&g).is_empty());
    assert_eq!(g.players[0].deck.len(), 8);
}

#[test]
fn all_stored_trash_paths_broadcast_but_tamer_departure_residue_does_not() {
    let reg = registry();
    for whole_host in [false, true] {
        let mut g = board();
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["ST1-03".into(), "BT1-085".into()]));
        g.players[0]
            .battle
            .push(Instance::new(3, vec![STORED_WATCHER.number.into()]));
        g.players[1]
            .battle
            .push(Instance::new(4, vec![STORED_WATCHER.number.into()]));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        if whole_host {
            sim.apply_op(crate::OpData::ReturnToHand { iid: 2 }, source(), 0, 0)
                .unwrap();
        } else {
            let card = SelectedUnderCard::at(sim.game, 2, 0);
            sim.apply_op(
                crate::OpData::TrashDigivolutionAt {
                    iid: 2,
                    stack_indices: vec![card],
                    count: None,
                },
                source(),
                0,
                0,
            )
            .unwrap();
        }
        drop(sim);
        assert_eq!(
            g.pending
                .iter()
                .filter(|p| p.source == STORED_WATCHER.number)
                .count(),
            if whole_host { 0 } else { 2 }
        );
        let stored: Vec<_> = receipts(&g)
            .iter()
            .filter_map(CardPlacement::trashed_under_tamer)
            .collect();
        assert_eq!(stored, if whole_host { vec![] } else { vec![(2, 0)] });
    }
}

#[test]
fn deck_increase_uses_the_effect_controller_for_either_deck_even_with_zero_net_growth() {
    let reg = registry();
    for player in [0, 1] {
        for controller in [0, 1] {
            let mut g = board();
            let mut sim = Sim::new(&mut g, &reg, &[]);
            sim.apply_op(
                crate::OpData::Draw { player, n: 1 },
                source(),
                controller,
                0,
            )
            .unwrap();
            sim.apply_op(
                crate::OpData::ReturnHandToDeckTop { player, index: 0 },
                source(),
                controller,
                0,
            )
            .unwrap();
            drop(sim);
            assert_eq!(g.players[player].deck.len(), 8);
            let facts: Vec<_> = receipts(&g)
                .into_iter()
                .filter(|f| matches!(f.to(), PlacementZone::Deck(_)))
                .collect();
            assert_eq!(facts.len(), 1);
            assert!(facts[0].increases_deck_by(controller));
            assert!(!facts[0].increases_deck_by(1 - controller));
            assert!(!facts[0].returned_from_trash(player));
        }
    }
}

#[test]
fn returning_own_trash_is_turn_scoped_and_limited_once_per_copy() {
    let reg = registry();
    for turn in [0, 1] {
        for trash_owner in [0, 1] {
            let mut g = board();
            g.turn = turn;
            g.memory = 0;
            g.players[0].battle.clear();
            g.players[0]
                .battle
                .push(Instance::new(2, vec!["P-048".into()]));
            g.players[trash_owner].trash = vec!["ST1-03".into(); 2];
            for _ in 0..2 {
                let mut sim = Sim::new(&mut g, &reg, &[]);
                sim.apply_op(
                    crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                        selections: vec![(trash_owner, vec![0])],
                        bottom: true,
                        order: PlacementOrder::Selected,
                    }),
                    source(),
                    1,
                    0,
                )
                .unwrap();
                sim.settle().unwrap();
            }
            assert_eq!(g.memory, i32::from(turn == 0 && trash_owner == 0));
            assert!(g.players[trash_owner].trash.is_empty());
        }
    }
}

#[test]
fn rule_trashing_stored_cards_records_the_placement_without_an_effect_trash_trigger() {
    let reg = registry();
    let mut g = board();
    g.players[0]
        .battle
        .push(Instance::new(2, vec!["ST1-03".into(), "BT1-085".into()]));
    g.players[0]
        .battle
        .push(Instance::new(3, vec![STORED_WATCHER.number.into()]));
    let mut sim = Sim::new(&mut g, &reg, &[]);
    let card = SelectedUnderCard::at(sim.game, 2, 0);
    sim.apply_op(
        crate::OpData::TrashDigivolutionAt {
            iid: 2,
            stack_indices: vec![card],
            count: None,
        },
        None,
        0,
        0,
    )
    .unwrap();
    drop(sim);
    assert_eq!(receipts(&g).len(), 1);
    assert!(receipts(&g)[0].trashed_under_tamer().is_none());
    assert!(g.pending.iter().all(|p| p.source != STORED_WATCHER.number));
}

#[test]
fn redirected_eggs_keep_the_deemed_destination_without_increasing_it() {
    let reg = registry();
    let mut fixture = board();
    fixture.players[1]
        .battle
        .push(Instance::new(2, vec!["ST1-01".into()]));
    fixture.players[1]
        .battle
        .push(Instance::new(3, vec!["ST1-01".into(), "ST1-03".into()]));
    fixture.players[1].trash.push("ST1-01".into());
    fixture.players[1].hand.push("ST1-01".into());
    fixture.players[1].deck[0] = "ST1-01".into();
    fixture.players[1].security[0] = SecCard::down("ST1-01".into());
    let under = SelectedUnderCard::at(&fixture, 3, 0);
    for (op, requested) in [
        (
            crate::OpData::ReturnToHand { iid: 2 },
            PlacementZone::Hand(1),
        ),
        (
            crate::OpData::ReturnToDeckBottom { iid: 2, top: false },
            PlacementZone::Deck(1),
        ),
        (
            crate::OpData::FieldToSecurity {
                iid: 2,
                top: true,
                face_up: false,
            },
            crate::PlacementZoneData::Security(1),
        ),
        (
            crate::OpData::ReturnDigivolutionCardToHand {
                card: under,
                to_deck_bottom: false,
            },
            PlacementZone::Hand(1),
        ),
        (
            crate::OpData::ReturnDigivolutionCardToHand {
                card: under,
                to_deck_bottom: true,
            },
            PlacementZone::Deck(1),
        ),
        (
            crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                order: PlacementOrder::Selected,
                host: 3,
                cards: crate::UnderCardSetData::Chosen(vec![under]),
            },
            PlacementZone::Deck(1),
        ),
        (
            crate::OpData::Simultaneous(
                crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                    order: PlacementOrder::Selected,
                    host: 3,
                    cards: vec![under],
                    bottom: false,
                },
            ),
            crate::PlacementZoneData::Security(1),
        ),
        (
            crate::OpData::ToSecurityFromTrash {
                player: 1,
                index: 0,
                top: true,
                face_up: false,
            },
            crate::PlacementZoneData::Security(1),
        ),
        (
            crate::OpData::PlaceHandCardOnSecurityTopFacedown {
                player: 1,
                index: 0,
                bottom: false,
                face_up: false,
            },
            crate::PlacementZoneData::Security(1),
        ),
        (
            crate::OpData::MoveToHand {
                player: 1,
                zone: CardZone::Trash,
                indices: vec![0],
            },
            PlacementZone::Hand(1),
        ),
        (
            crate::OpData::MoveToHand {
                player: 1,
                zone: CardZone::Deck,
                indices: vec![0],
            },
            PlacementZone::Hand(1),
        ),
        (
            crate::OpData::MoveToHand {
                player: 1,
                zone: CardZone::Security,
                indices: vec![0],
            },
            PlacementZone::Hand(1),
        ),
        (
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                selections: vec![(1, vec![0])],
                bottom: false,
                order: PlacementOrder::Selected,
            }),
            PlacementZone::Deck(1),
        ),
    ] {
        let mut g = fixture.clone();
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(op, source(), 0, 0).unwrap();
        drop(sim);
        let facts = receipts(&g);
        assert_eq!(facts.len(), 2);
        assert!(facts.iter().any(|f| f.to() == requested && f.deemed()));
        assert!(
            facts
                .iter()
                .any(|f| f.to() == PlacementZone::EggDeck(1) && !f.deemed())
        );
        assert!(facts.iter().all(|f| !f.increases_deck_by(0)));
        assert_eq!(g.players[1].egg_deck.len(), 1);
    }
}

#[test]
fn egg_return_to_requested_deck_triggers_p048_but_explicit_egg_deck_return_does_not() {
    let reg = registry();
    for (op, expected) in [
        (
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                selections: vec![(0, vec![0])],
                bottom: true,
                order: PlacementOrder::Selected,
            }),
            1,
        ),
        (
            crate::OpData::ReturnDigiEggsToBottom {
                order: PlacementOrder::Selected,
                player: 0,
                sources: vec![crate::DigiEggReturnSourceData::Trash(0)],
                count: Declared::Fixed(1),
            },
            0,
        ),
    ] {
        let mut g = board();
        g.memory = 0;
        g.players[0].trash.push("ST1-01".into());
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["P-048".into()]));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(op, source(), 0, 0).unwrap();
        sim.game.pending.retain(|p| p.source != WATCHER.number);
        sim.settle().unwrap();
        drop(sim);
        assert_eq!(g.memory, expected);
        assert_eq!(g.players[0].egg_deck.len(), 1);
        assert_eq!(g.players[0].deck.len(), 8);
    }
}

#[test]
fn yoshino_explicit_egg_deck_return_does_not_trigger_p048() {
    let reg = registry();
    let mut g = board();
    g.players[0].battle = vec![Instance::new(2, vec!["P-048".into()])];
    g.players[0].hand.push("BT4-095".into());
    g.players[0].trash.push("ST1-01".into());
    let mut engine = Engine::new(g, &reg);
    assert_eq!(
        engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
        StepResult::AwaitDecision
    );
    assert_eq!(
        engine.answer_choice(Answer::Indices(vec![0])),
        StepResult::Idle
    );
    assert_eq!(engine.committed().memory, 7);
    assert_eq!(engine.committed().players[0].egg_deck.len(), 1);
}

#[test]
fn a_new_evolution_top_lands_in_its_hosts_field_zone() {
    let reg = registry();
    for zone in [FieldZone::Battle, FieldZone::Breeding] {
        let mut g = board();
        match zone {
            FieldZone::Battle => g.players[0]
                .battle
                .push(Instance::new(2, vec!["ST1-03".into()])),
            FieldZone::Breeding => g.players[0]
                .breeding
                .push(Instance::new(2, vec!["ST1-03".into()])),
        }
        g.players[0].hand.push("ST1-07".into());
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_with_placements(PlacementCause::Action, 0, |sim| {
            let card = sim.remove_top_card(ZoneId::Hand(0)).unwrap();
            sim.do_digivolve_stack(0, card, 2, false, false, false, 0)
        })
        .unwrap();
        drop(sim);
        let facts = receipts(&g);
        let moved = facts
            .iter()
            .find(|f| f.from() == PlacementZone::Hand(0))
            .unwrap();
        assert_eq!(moved.to(), PlacementZone::field(0, zone));
        assert!(!matches!(moved.to(), PlacementZone::Under { .. }));
    }
}

#[test]
fn hidden_placement_cards_use_the_observed_board_and_face_down_cards_have_no_information() {
    let reg = registry();
    for face_down in [false, true] {
        let mut g = board();
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["BT1-085".into()]));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let by = sim.capture_effect_event(source().unwrap(), 0).unwrap();
        sim.apply_with_placements(PlacementCause::Effect(by), 0, |sim| {
            let card = sim.remove_top_card(ZoneId::Deck(0)).unwrap();
            if face_down {
                sim.insert_stack_card(2, 0, StackCard::down(card));
            } else {
                sim.insert_card(ZoneId::Hand(0), 0, card);
            }
            Ok(())
        })
        .unwrap();
        drop(sim);
        let facts = receipts(&g);
        assert_eq!(facts.len(), 1);
        let other = crate::Board::full(&g, 1);
        assert!(facts[0].card(other, &reg).is_none());
        assert_eq!(
            facts[0].card(crate::Board::full(&g, 0), &reg).is_some(),
            !face_down
        );
        let reads = crate::state::ProbeReads::new(1, 0, 1, true);
        let observed = other.with_probe_reads(Some(&reads));
        assert!(facts[0].card(observed, &reg).is_none());
        assert_eq!(reads.stopped.get(), !face_down);
        let reads = crate::state::ProbeReads::new(1, 0, 1, true);
        let owner_during_opponent_preview =
            crate::Board::full(&g, 0).with_probe_reads(Some(&reads));
        assert!(facts[0].card(owner_during_opponent_preview, &reg).is_none());
        assert_eq!(reads.stopped.get(), !face_down);
    }
}

#[test]
fn scheduled_play_and_burst_publish_before_processing_returns() {
    let reg = registry();
    for burst in [false, true] {
        let mut g = board();
        g.players[0].trash.push("ST1-03".into());
        if burst {
            g.players[0]
                .battle
                .push(Instance::new(2, vec!["ST1-03".into(), "ST1-07".into()]));
        }
        let answers = [Answer::Indices(vec![0])];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        let by = sim
            .capture_effect_event(EffectSource::effect("EX4-058", BoxIdx::Effect(0)), 0)
            .unwrap();
        let processing = if burst {
            PendingProcessing::Burst {
                iid: 2,
                controller: 0,
                origin: None,
            }
        } else {
            PendingProcessing::Play(FuturePlay {
                controller: 0,
                when_turn_count: 2,
                card: reg.get("ST1-03").unwrap().name.into(),
                from_zones: vec![Zone::Trash],
                mandatory: true,
                source: Some("EX4-058".into()),
                by: Some(by),
            })
        };
        sim.game.turn = 1;
        match processing {
            PendingProcessing::Burst { iid, .. } => sim.game.burst_pending.push(iid.into()),
            PendingProcessing::Play(play) => sim.game.pending_future_play.push(play),
            _ => unreachable!(),
        }
        sim.queue_end_turn_processing().unwrap();
        let pending = sim.game.pending.pop().unwrap();
        sim.run_pending_processing(&pending, None).unwrap();
        assert!(sim.game.placements.is_empty());
        drop(sim);
        let facts = receipts(&g);
        assert_eq!(facts.len(), 1);
        if burst {
            assert!(matches!(facts[0].cause(), PlacementCause::Rule));
        } else {
            assert_eq!(facts[0].by_effect().unwrap().source, "EX4-058");
        }
    }
}

#[test]
fn a_deferred_security_play_keeps_its_security_effect_source() {
    let reg = registry();
    let mut g = board();
    g.players[1].security = vec![SecCard::down("ST7-06".into())];
    OBSERVED.with(|facts| facts.borrow_mut().clear());
    let mut sim = Sim::new(&mut g, &reg, &[]);
    sim.security_check(1, 1).unwrap();
    assert!(sim.game.placements.is_empty());
    OBSERVED.with(|facts| {
        let facts = facts.borrow();
        let entry = facts
            .iter()
            .find(|f| {
                f.from() == crate::PlacementZoneData::Security(1)
                    && f.to() == crate::PlacementZoneData::Battle(1)
            })
            .unwrap();
        let by = entry.by_effect().unwrap();
        assert_eq!(by.source, "ST7-06");
        assert_eq!(by.controller, 1);
    });
}
