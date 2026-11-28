//! Fixed top-card batches share ordering, protection and zone lifecycle.
use super::*;

impl Sim<'_> {
    pub(super) fn move_stack_tops(
        &mut self,
        targets: &[Iid],
        count: u8,
        destination: StackTopDestination,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let mut ready = Vec::new();
        let mut seen = Vec::new();
        // Q7081: the last card is never a stacked card. Freeze every stack before moving any.
        for &iid in targets {
            if seen.contains(&iid) {
                continue;
            }
            seen.push(iid);
            let op = Op::MoveStackTop {
                iid,
                count,
                destination,
            };
            if matches!(
                self.checkpoint(&op, source, controller, generation)?,
                Checked::DidNotRun(_)
            ) {
                continue;
            }
            let Some((owner, _, _)) = self.find_field_instance(iid) else {
                self.refuse(Some(iid), FailReason::Gone);
                continue;
            };
            if matches!(destination, StackTopDestination::Security { .. })
                && source.is_some()
                && self.cant_add_security_by_effect(controller)
            {
                self.refuse(Some(iid), FailReason::PlayerLocked);
                continue;
            }
            let zone = ZoneId::Under(iid, UnderPile::Stack);
            let len = super::zone_exit::zone_len(self.game, zone).unwrap_or(0);
            let take = usize::from(count).min(len.saturating_sub(1));
            if take == 0 {
                self.refuse(Some(iid), FailReason::NothingToActOn);
                continue;
            }
            let mut slots = Vec::new();
            for index in (len.saturating_sub(take)..len).rev() {
                self.probe_read_card(zone, index)?;
                let Some(card) = super::zone_exit::card_at(self.game, zone, index) else {
                    continue;
                };
                let egg = self
                    .registry
                    .get(card)
                    .is_some_and(|d| d.card_type == CardType::DigiEgg);
                let requested = match destination {
                    StackTopDestination::Hand => ZoneId::Hand(owner),
                    StackTopDestination::Deck { .. } => ZoneId::Deck(owner),
                    StackTopDestination::Security { .. } => ZoneId::Security(owner),
                };
                let to = if egg {
                    ZoneId::EggDeck(owner)
                } else {
                    requested
                };
                if matches!(to, ZoneId::Deck(_)) && !self.deck_accepts_insertion(owner)
                    || matches!(to, ZoneId::Security(_)) && !self.security_accepts_insertion(owner)
                {
                    continue;
                }
                slots.push((index, requested, to));
            }
            ready.push((iid, owner, usize::from(count), slots));
        }
        let mut orders = Vec::new();
        for (_, _, _, slots) in &ready {
            for &(_, _, to) in slots {
                if orders.iter().any(|(z, _)| *z == to) || matches!(to, ZoneId::Hand(_)) {
                    continue;
                }
                let all = ready
                    .iter()
                    .flat_map(|(iid, _, _, slots)| {
                        slots
                            .iter()
                            .filter(move |(_, _, z)| *z == to)
                            .map(move |(index, _, _)| {
                                (ZoneId::Under(*iid, UnderPile::Stack), *index)
                            })
                    })
                    .collect();
                let top = matches!(
                    destination,
                    StackTopDestination::Deck { top: true }
                        | StackTopDestination::Security { top: true }
                );
                let dest = match to {
                    ZoneId::Deck(p) if top => PlacementDestination::DeckTop(p),
                    ZoneId::Deck(p) => PlacementDestination::DeckBottom(p),
                    ZoneId::EggDeck(p)
                        if matches!(destination, StackTopDestination::Deck { top: true }) =>
                    {
                        PlacementDestination::EggDeckTop(p)
                    }
                    ZoneId::EggDeck(p) => PlacementDestination::EggDeckBottom(p),
                    ZoneId::Security(p) => PlacementDestination::Security(p),
                    _ => continue,
                };
                orders.push((
                    to,
                    self.resolve_placement_copies(
                        all,
                        controller,
                        source,
                        dest,
                        PlacementOrder::Choose,
                    )?,
                ));
            }
        }
        // §4-19-5: simultaneous Overflow belongs to the turn player first.
        ready.sort_by_key(|(_, owner, _, _)| *owner != self.game.turn);
        self.atomic_step(|sim| {
            let mut actual = Vec::new();
            let mut hand_added = [0usize; 2];
            let mut security_added = [0usize; 2];
            for (iid, owner, requested_count, slots) in ready {
                let mut moved = 0;
                for (index, requested, to) in slots {
                    let Some((card, known)) =
                        sim.take_known_card(ZoneId::Under(iid, UnderPile::Stack), index)
                    else {
                        continue;
                    };
                    sim.on_card_leaves_field(&card, owner);
                    moved += 1;
                    if sim.registry.get(&card).is_some_and(|d| d.token) {
                        sim.game.note_placement(
                            &card,
                            PlacementZone::from_zone(requested, owner),
                            true,
                        );
                        continue;
                    }
                    let top = match (to, destination) {
                        (ZoneId::Hand(_), _) => true,
                        (ZoneId::Deck(_), StackTopDestination::Deck { top }) => top,
                        (ZoneId::EggDeck(_), StackTopDestination::Deck { top }) => top,
                        (ZoneId::Security(_), StackTopDestination::Security { top }) => top,
                        _ => false,
                    };
                    sim.insert_routed_card(
                        requested,
                        to,
                        if top { usize::MAX } else { 0 },
                        card,
                        known,
                    );
                    let zone = match to {
                        ZoneId::Hand(p) => {
                            if let Some(n) = hand_added.get_mut(p) {
                                *n += 1;
                            }
                            Zone::Hand
                        }
                        ZoneId::Security(p) => {
                            if let Some(n) = security_added.get_mut(p) {
                                *n += 1;
                            }
                            Zone::Security
                        }
                        ZoneId::EggDeck(_) => Zone::EggDeck,
                        _ if top => Zone::DeckTop,
                        _ => Zone::DeckBottom,
                    };
                    sim.events.push(ClientEvent::Moved {
                        player: owner,
                        from: Zone::BattleArea,
                        to: zone,
                        cards: vec![None],
                        from_iid: Some(iid),
                    });
                }
                actual.push((
                    iid,
                    OpReport::counted(CountSubject::Cards, moved, moved == requested_count),
                ));
            }
            for (zone, order) in orders {
                sim.arrange_placed_cards(zone, &order);
            }
            for (player, count) in hand_added.into_iter().enumerate() {
                if count > 0 {
                    sim.enqueue_card_added_to_hand_triggers(player, count, generation)?;
                }
            }
            let members = security_added
                .into_iter()
                .enumerate()
                .filter(|(_, n)| *n > 0)
                .map(|(p, count)| (p, SecurityAdd::FaceDown { count }))
                .collect::<Vec<_>>();
            if !members.is_empty() {
                sim.emit_trigger(Event::CardAddedToSecurity { members }, generation)?;
            }
            Ok(targets
                .iter()
                .map(|iid| {
                    actual
                        .iter()
                        .position(|(id, _)| id == iid)
                        .map_or(OpReport::Failed, |index| actual.remove(index).1)
                })
                .collect())
        })
    }

    pub(super) fn security_top_to_deck_bottom(
        &mut self,
        player: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            if sim.game.players.get(player).is_none() {
                sim.refuse(None, FailReason::Malformed);
                return Ok(OpReport::Failed);
            }
            if !sim.deck_accepts_insertion(player) {
                return Ok(OpReport::Failed);
            }
            // Q7132: no inspection or reveal between the two hidden areas.
            let Some((card, known)) = sim.take_known_top(ZoneId::Security(player)) else {
                sim.refuse(None, FailReason::NothingToActOn);
                return Ok(OpReport::Failed);
            };
            let egg = sim
                .registry
                .get(&card)
                .is_some_and(|d| d.card_type == CardType::DigiEgg);
            sim.insert_routed_card(
                ZoneId::Deck(player),
                if egg {
                    ZoneId::EggDeck(player)
                } else {
                    ZoneId::Deck(player)
                },
                0,
                card,
                known,
            );
            sim.events.push(ClientEvent::Moved {
                player,
                from: Zone::Security,
                to: if egg { Zone::EggDeck } else { Zone::DeckBottom },
                cards: vec![None],
                from_iid: None,
            });
            sim.emit_trigger(
                Event::SecurityRemoved {
                    cause: SecurityRemovalCause::EffectOtherRemoval,
                    players: vec![player],
                },
                generation,
            )?;
            Ok(OpReport::counted(CountSubject::Cards, 1, true))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static CARD: CardDef = CardDef {
        number: "T554-D",
        name: "T554-D",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T554-T",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T554-O",
        card_type: CardType::Option,
        ..CardDef::EMPTY
    };

    fn fixture(lengths: &[usize]) -> (Game, Registry) {
        let reg = Registry::new(vec![&CARD, &TAMER, &OPTION]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.players[1].battle = lengths
            .iter()
            .enumerate()
            .map(|(i, &n)| Instance::new(i as Iid + 1, vec![CARD.number.into(); n]))
            .collect();
        g.ensure_card_ids();
        (g, reg)
    }

    #[test]
    fn fixed_top_five_across_stacks_retains_last_and_orders_physical_copies() {
        let (mut g, reg) = fixture(&[7, 4, 1]);
        let original = g.clone();
        let ids = [1, 2, 3];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let pending = sim
            .move_stack_tops(&ids, 5, StackTopDestination::Deck { top: true }, None, 0, 0)
            .unwrap_err();
        assert_eq!(pending.0.chooser, 0);
        let DecisionKind::OrderCards { options, .. } = &pending.0.kind else {
            panic!("expected order")
        };
        assert_eq!(options.len(), 8);
        assert_eq!(
            serde_json::to_value(&sim.game.players[1].battle).unwrap(),
            serde_json::to_value(&original.players[1].battle).unwrap()
        );
        drop(sim);
        let answers = [Answer::Indices((0..8).rev().collect())];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        sim.move_stack_tops(&ids, 5, StackTopDestination::Deck { top: true }, None, 0, 0)
            .unwrap();
        assert_eq!(
            sim.game.players[1]
                .battle
                .iter()
                .map(|i| i.stack.len())
                .collect::<Vec<_>>(),
            vec![2, 1, 1]
        );
        let desired: Vec<_> = original.players[1]
            .battle
            .iter()
            .take(2)
            .flat_map(|i| {
                i.stack
                    .iter()
                    .rev()
                    .take(5.min(i.stack.len() - 1))
                    .map(|s| s.card.identity.cid)
            })
            .rev()
            .collect();
        let actual: Vec<_> = sim.game.players[1]
            .deck
            .iter()
            .rev()
            .map(|c| c.identity.cid)
            .collect();
        assert_eq!(actual, desired);
        assert!(sim.game.players[1].trash.is_empty());
    }

    #[test]
    fn zero_or_lone_stack_does_not_open_order_or_remove_any_card() {
        for (length, count) in [(7, 0), (1, 5), (0, 5)] {
            let (mut g, reg) = fixture(&[length]);
            let mut sim = Sim::new(&mut g, &reg, &[]);
            let reports = sim
                .move_stack_tops(
                    &[1],
                    count,
                    StackTopDestination::Deck { top: true },
                    None,
                    0,
                    0,
                )
                .unwrap();
            assert!(!reports.iter().any(crate::OpReportData::took));
            assert_eq!(sim.game.players[1].battle[0].stack.len(), length);
            assert!(sim.game.players[1].deck.is_empty());
        }
    }

    #[test]
    fn blind_security_return_retains_copy_and_never_discloses_identity() {
        let (mut g, reg) = fixture(&[]);
        g.players[1]
            .security
            .push(SecCard::down(CARD.number.into()));
        g.ensure_card_ids();
        let id = g.players[1].security[0].card.identity.cid;
        let mut sim = Sim::new(&mut g, &reg, &[]);
        assert!(
            sim.apply_op(
                crate::OpData::SecurityTopToDeckBottom { player: 1 },
                None,
                0,
                0
            )
            .unwrap()
            .took()
        );
        assert!(sim.game.players[1].security.is_empty());
        assert_eq!(sim.game.players[1].deck[0].identity.cid, id);
        assert!(
            !serde_json::to_string(&sim.events)
                .unwrap()
                .contains(CARD.number)
        );
    }

    #[test]
    fn security_placement_under_tamer_is_facedown_and_observed_without_identity() {
        let (mut g, reg) = fixture(&[]);
        g.players[0]
            .battle
            .push(Instance::new(9, vec![TAMER.number.into()]));
        g.players[0]
            .security
            .push(SecCard::down(CARD.number.into()));
        g.ensure_card_ids();
        let id = g.players[0].security[0].card.identity.cid;
        let mut sim = Sim::new(&mut g, &reg, &[]);
        assert!(
            sim.apply_op(
                crate::OpData::PlaceFacedownAsDigivolution {
                    player: 0,
                    host: 9,
                    source: FacedownSource::SecurityTop
                },
                None,
                0,
                0
            )
            .unwrap()
            .took()
        );
        let slot = &sim.game.players[0].battle[0].stack[0];
        assert!(slot.face_down);
        assert_eq!(slot.card.identity.cid, id);
        assert!(sim.game.players[0].security.is_empty());
        assert!(
            sim.events
                .iter()
                .any(|e| matches!(e, ClientEvent::DigivolutionAdded { .. }))
        );
        assert!(
            !serde_json::to_string(&sim.events)
                .unwrap()
                .contains(CARD.number)
        );
    }

    #[test]
    fn field_link_and_trash_share_one_placement_and_keep_selected_order() {
        let (mut g, reg) = fixture(&[]);
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![OPTION.number.into()]),
            Instance::new(3, vec![CARD.number.into()]),
        ];
        g.players[0].battle[2].links.push(TAMER.number.into());
        g.players[0].trash.push(OPTION.number.into());
        g.ensure_card_ids();
        let selected = vec![
            g.players[0].battle[1].stack[0].card.identity.cid,
            g.players[0].battle[2].links[0].identity.cid,
            g.players[0].trash[0].identity.cid,
        ];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let report = sim
            .apply_op(
                crate::OpData::Simultaneous(crate::SimultaneousData::PlaceCardsUnder {
                    order: PlacementOrder::Selected,
                    host: 1,
                    cards: vec![
                        crate::UnderCardPlacementData::Field { iid: 2 },
                        crate::UnderCardPlacementData::Link {
                            source: 3,
                            index: 0,
                        },
                        crate::UnderCardPlacementData::Trash {
                            player: 0,
                            index: 0,
                            bottom: true,
                        },
                    ],
                }),
                None,
                0,
                0,
            )
            .unwrap();
        assert!(report.took());
        let host = sim.game.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap();
        assert_eq!(
            host.stack
                .iter()
                .rev()
                .skip(1)
                .map(|s| s.card.identity.cid)
                .collect::<Vec<_>>(),
            selected
        );
        assert!(
            sim.game.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .links
                .is_empty()
        );
        assert!(sim.game.players[0].trash.is_empty());
    }
    #[test]
    fn top_returns_honor_stack_protection_but_security_placement_does_not_return() {
        for destination in [
            StackTopDestination::Hand,
            StackTopDestination::Deck { top: true },
            StackTopDestination::Security { top: false },
        ] {
            let (mut g, reg) = fixture(&[2, 2]);
            let by = EffectSource::effect(CARD.number, BoxIdx::Effect(0));
            let mut sim = Sim::new(&mut g, &reg, &[]);
            sim.apply_op(
                crate::OpData::GrantImmunity {
                    targets: vec![1],
                    immunity: Immunity::StackReturnByOpponentEffects,
                    duration: crate::DurationData::Permanent,
                },
                Some(by),
                1,
                0,
            )
            .unwrap();
            let reports = sim
                .move_stack_tops(&[1], 1, destination, Some(by), 0, 0)
                .unwrap();
            let security = matches!(destination, StackTopDestination::Security { .. });
            assert_eq!(reports.iter().any(crate::OpReportData::took), security);
            assert_eq!(
                sim.game.players[1].battle[0].stack.len(),
                if security { 1 } else { 2 }
            );
            if security {
                assert_eq!(sim.game.players[1].security.len(), 1);
            }
        }
    }

    #[test]
    fn link_subject_ignores_source_host_immunity_but_respects_destination() {
        for protected_destination in [false, true] {
            let (mut g, reg) = fixture(&[1, 1]);
            g.players[1].battle[0].links.push(CARD.number.into());
            g.ensure_card_ids();
            let by = EffectSource::effect(CARD.number, BoxIdx::Effect(0));
            let mut sim = Sim::new(&mut g, &reg, &[]);
            sim.apply_op(
                crate::OpData::GrantImmunity {
                    targets: vec![if protected_destination { 2 } else { 1 }],
                    immunity: Immunity::OpponentAllEffects,
                    duration: crate::DurationData::Permanent,
                },
                Some(by),
                1,
                0,
            )
            .unwrap();
            let report = sim
                .apply_op(
                    crate::OpData::PlaceSelectedLinkUnder {
                        source: 1,
                        index: 0,
                        host: 2,
                    },
                    Some(by),
                    0,
                    0,
                )
                .unwrap();
            assert_eq!(report.took(), !protected_destination);
            assert_eq!(
                sim.game.players[1].battle[0].links.len(),
                usize::from(protected_destination)
            );
        }
    }
    #[test]
    fn partial_top_batch_reports_actual_count_without_claiming_payment_complete() {
        let (mut g, reg) = fixture(&[4]);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let report = sim
            .move_stack_tops(&[1], 5, StackTopDestination::Hand, None, 0, 0)
            .unwrap();
        assert_eq!(
            report.iter().map(crate::OpReportData::count).sum::<usize>(),
            3
        );
        assert!(!report[0].took());
    }
    #[test]
    fn repeated_top_target_never_counts_a_copy_twice() {
        let (mut g, reg) = fixture(&[2]);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let report = sim
            .move_stack_tops(&[1, 1], 1, StackTopDestination::Hand, None, 0, 0)
            .unwrap();
        assert_eq!(
            report.iter().map(crate::OpReportData::count).sum::<usize>(),
            1
        );
        assert_eq!(sim.game.players[1].hand.len(), 1);
    }
}
