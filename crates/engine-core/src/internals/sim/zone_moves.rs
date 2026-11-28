//! Non-field zone moves — routing loose cards between hand, deck, trash and the
//! egg deck (no battle-area instance involved): to-hand tutors, hand/deck/trash
//! returns, mills and the revealed deck-bottom placement.

use super::*;

struct DeckReturnSlots {
    cards: Vec<(ZoneId, usize)>,
    eggs: Vec<(ZoneId, usize)>,
}

impl<'a> Sim<'a> {
    fn deck_return_destination(&self, player: Pid, card: &CardInstance) -> ZoneId {
        if self
            .registry
            .get(card)
            .is_some_and(|def| def.card_type == CardType::DigiEgg)
        {
            ZoneId::EggDeck(player)
        } else {
            ZoneId::Deck(player)
        }
    }

    fn deck_return_slots(
        &mut self,
        player: Pid,
        slots: &[(ZoneId, usize)],
    ) -> Result<Option<DeckReturnSlots>, NeedDecision> {
        let mut destinations = DeckReturnSlots {
            cards: Vec::new(),
            eggs: Vec::new(),
        };
        for &(zone, index) in slots {
            self.probe_read_card(zone, index)?;
            let Some(card) = super::zone_exit::card_at(self.game, zone, index) else {
                continue;
            };
            if self.deck_return_destination(player, card) == ZoneId::EggDeck(player) {
                destinations.eggs.push((zone, index));
            } else {
                destinations.cards.push((zone, index));
            }
        }
        // §3-1-3-9: redirected eggs do not enter a deck held by another reveal.
        if !destinations.cards.is_empty() && !self.deck_accepts_insertion(player) {
            return Ok(None);
        }
        Ok(Some(destinations))
    }

    /// GG2 (BT13-033 MirageGaogamon:BM `[When Attacking]`): return cards from the OPPONENT
    /// of `chooser` to the BOTTOM of their deck WITHOUT looking, until that opponent has `keep` cards
    /// left in hand (Q2285/2286). The chooser picks positionally over blind slots — the engine takes
    /// from the FRONT of the opponent's hand `Vec` (faces never reach the chooser; the move is silent,
    /// count-only). No-op if the opponent already has ≤ `keep` cards or `chooser` is out of range.
    pub(super) fn blind_return_opponent_hand_to_deck_bottom(
        &mut self,
        chooser: Pid,
        keep: usize,
        source: Option<EffectSource<'_>>,
    ) -> Result<OpReport, NeedDecision> {
        if chooser >= 2 {
            return Ok(OpReport::Failed);
        }
        let opp = 1 - chooser;
        if !self.deck_accepts_insertion(opp) {
            return Ok(OpReport::Failed);
        }
        self.atomic_step(|sim| {
            let n = sim.game.players[opp].hand.len().saturating_sub(keep);
            let slots = sim.order_placement_slots(
                (0..n).map(|i| (ZoneId::Hand(opp), i)).collect(),
                chooser,
                source,
                PlacementDestination::DeckBottom(opp),
            )?;
            let moved = sim.take_placement_slots(&slots);
            for (_, card, known) in &moved {
                sim.insert_known_card(ZoneId::Deck(opp), 0, card.clone(), *known);
            }
            if !moved.is_empty() {
                sim.events.push(ClientEvent::Moved {
                    player: opp,
                    from: Zone::Hand,
                    to: Zone::DeckBottom,
                    cards: vec![None; moved.len()],
                    from_iid: None,
                });
            } else {
                sim.refuse(None, FailReason::NoChange);
            }
            Ok(OpReport::counted(
                CountSubject::Cards,
                moved.len(),
                !moved.is_empty(),
            ))
        })
    }

    /// The [`Op::MoveToHand`] arm of [`Sim::apply_op`].
    pub(super) fn op_move_to_hand(
        &mut self,
        player: Pid,
        zone: CardZone,
        mut indices: Vec<usize>,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            let mut unique = Vec::new();
            indices.retain(|i| {
                if unique.contains(i) {
                    false
                } else {
                    unique.push(*i);
                    true
                }
            });
            let requested = indices.len();
            let (zid, from) = match zone {
                CardZone::Hand => (ZoneId::Hand(player), Zone::Hand),
                CardZone::Trash => (ZoneId::Trash(player), Zone::Trash),
                CardZone::Deck => (ZoneId::Deck(player), Zone::DeckTop),
                CardZone::Security => (ZoneId::Security(player), Zone::Security),
                _ => return Ok(OpReport::Failed),
            };
            let mut eggs = Vec::new();
            let mut hand = Vec::new();
            for i in indices {
                sim.probe_read_card(zid, i)?;
                let Some(card) = super::zone_exit::card_at(sim.game, zid, i) else {
                    continue;
                };
                if sim
                    .registry
                    .get(card)
                    .is_some_and(|d| d.card_type == CardType::DigiEgg)
                {
                    eggs.push((zid, i));
                } else {
                    hand.push((zid, i));
                }
            }
            // Only the redirected Digi-Egg deck is ordered. Hand cards remain freely arranged.
            let mut slots = sim.order_placement_slots(
                eggs,
                controller,
                source,
                PlacementDestination::EggDeckBottom(player),
            )?;
            hand.sort_unstable_by_key(|slot| std::cmp::Reverse(slot.1));
            slots.extend(hand);
            for &(zone, index) in &slots {
                sim.disclose_cards(zone, &[index], Recipients::Private(player))?;
            }
            let publicity: Vec<_> = slots
                .iter()
                .map(|&(_, index)| match zone {
                    CardZone::Security => sim.game.players[player].security[index].faceup,
                    CardZone::Deck => false,
                    _ => true,
                })
                .collect();
            let cards = sim.take_placement_slots(&slots);
            let removed = cards.len();
            let mut moved = Vec::new();
            let mut egg_count = 0;
            for ((_, card, known), public) in cards.into_iter().zip(publicity) {
                if sim
                    .registry
                    .get(&card)
                    .is_some_and(|d| d.card_type == CardType::DigiEgg)
                {
                    sim.insert_routed_card(
                        ZoneId::Hand(player),
                        ZoneId::EggDeck(player),
                        0,
                        card,
                        known,
                    );
                    egg_count += 1;
                } else {
                    moved.push(public.then(|| card.number().clone()));
                    sim.insert_known_card(ZoneId::Hand(player), usize::MAX, card, known);
                }
            }
            // Source removal and destination addition are different facts after rule routing.
            if zone == CardZone::Security && removed > 0 {
                sim.emit_trigger(
                    Event::SecurityRemoved {
                        cause: SecurityRemovalCause::EffectOtherRemoval,
                        players: vec![player],
                    },
                    generation,
                )?;
            }
            let actual = moved.len();
            let complete = requested > 0 && removed == requested;
            if removed < requested {
                let reason = if sim.game.players.get(player).is_none() {
                    FailReason::Malformed
                } else {
                    FailReason::Gone
                };
                sim.refuse(None, reason);
            }
            if egg_count > 0 {
                sim.events.push(ClientEvent::Moved {
                    player,
                    from,
                    to: Zone::EggDeck,
                    cards: vec![None; egg_count],
                    from_iid: None,
                });
            }
            if actual > 0 {
                sim.events.push(ClientEvent::Moved {
                    player,
                    from,
                    to: Zone::Hand,
                    cards: moved,
                    from_iid: None,
                });
            }
            if source.is_some() && zone != CardZone::Hand && actual > 0 {
                sim.enqueue_card_added_to_hand_triggers(player, actual, generation)?;
            }
            // §: a public search of a private deck shuffles it afterwards so the
            // remaining order stays hidden. Split the `Game` borrow (rng vs deck).
            // The shuffle advances `game.rng`, which only commits when the whole
            // action returns `Ok` — so the replay model re-runs from the same
            // `committed.rng` each `advance()` and produces an identical order
            // across pause/resume.
            if zone == CardZone::Deck {
                if sim.probe_shuffle(ZoneId::Deck(player)).is_err() {
                    return Ok(OpReport::Failed);
                }
                sim.game.shuffle_deck(player);
                sim.decisions.information.shuffled(ZoneId::Deck(player));
            }
            Ok(OpReport::counted(CountSubject::Cards, removed, complete))
        })
    }

    pub(super) fn op_trash_from_hand(
        &mut self,
        player: Pid,
        indices: Vec<usize>,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        Ok(self
            .trash_hands_together(vec![(player, indices)], generation)?
            .into_iter()
            .next()
            .unwrap_or(OpReport::Failed))
    }

    pub(super) fn trash_hands_together(
        &mut self,
        selections: Vec<(Pid, Vec<usize>)>,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        self.atomic_step(|sim| {
            let mut reports = vec![OpReport::Failed; selections.len()];
            let mut batches = Vec::new();
            let mut owners = Vec::new();
            for (position, (player, mut indices)) in selections.into_iter().enumerate() {
                if player >= sim.game.players.len() || owners.contains(&player) {
                    sim.refuse(None, FailReason::Malformed);
                    continue;
                }
                owners.push(player);
                indices.sort_unstable();
                indices.dedup();
                let requested = indices.len();
                let mut removed = Vec::new();
                for index in indices.into_iter().rev() {
                    sim.disclose_cards(ZoneId::Hand(player), &[index], Recipients::Public)?;
                    if let Some(card) = sim.remove_card(ZoneId::Hand(player), index) {
                        let number = card.number().clone();
                        sim.insert_card(ZoneId::Trash(player), usize::MAX, card);
                        let slot = sim.game.players[player].trash.len().saturating_sub(1);
                        removed.push((number, slot));
                    }
                }
                let complete = requested > 0 && removed.len() == requested;
                if !complete {
                    sim.refuse(None, FailReason::Gone);
                }
                reports[position] = OpReport::TrashedHandCards {
                    cards: removed.iter().map(|(card, _)| card.clone()).collect(),
                    complete,
                };
                if !removed.is_empty() {
                    batches.push((player, removed));
                }
            }
            for (player, removed) in batches {
                sim.events.push(ClientEvent::Moved {
                    player,
                    from: Zone::Hand,
                    to: Zone::Trash,
                    cards: removed.iter().map(|(card, _)| Some(card.clone())).collect(),
                    from_iid: None,
                });
                // Own-hand and opponent-hand conditions are distinct timings.
                sim.enqueue_hand_trashed_triggers(player, &removed, generation)?;
            }
            Ok(reports)
        })
    }

    pub(super) fn return_cards_to_deck_top(
        &mut self,
        player: Pid,
        cards: Vec<DeckReturnSource>,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        order: PlacementOrder,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        self.atomic_step(|sim| {
            let requested = cards.len();
            let slots: Vec<_> = cards
                .iter()
                .map(|card| match card {
                    DeckReturnSource::Hand(i) | DeckReturnSource::RevealedHand(i) => {
                        (ZoneId::Hand(player), *i)
                    }
                    DeckReturnSource::Trash(i) => (ZoneId::Trash(player), *i),
                })
                .collect();
            let Some(destinations) = sim.deck_return_slots(player, &slots)? else {
                return Ok(vec![OpReport::Failed]);
            };
            for card in &cards {
                if let DeckReturnSource::RevealedHand(index) = card {
                    sim.disclose_cards(ZoneId::Hand(player), &[*index], Recipients::Public)?;
                    if let Some(card) =
                        super::zone_exit::card_at(sim.game, ZoneId::Hand(player), *index)
                    {
                        sim.events.push(ClientEvent::Revealed {
                            player,
                            cards: vec![card.number().clone()],
                        });
                    }
                }
            }
            let mut slots = sim.resolve_placement_slots(
                destinations.eggs,
                controller,
                source,
                PlacementDestination::EggDeckTop(player),
                order,
            )?;
            slots.extend(sim.resolve_placement_slots(
                destinations.cards,
                controller,
                source,
                PlacementDestination::DeckTop(player),
                order,
            )?);
            let cards = sim.take_placement_slots(&slots);
            for (zone, card, known) in cards.iter().rev() {
                let destination = sim.deck_return_destination(player, card);
                let egg = destination == ZoneId::EggDeck(player);
                sim.insert_routed_card(
                    ZoneId::Deck(player),
                    destination,
                    usize::MAX,
                    card.clone(),
                    *known,
                );
                sim.events.push(ClientEvent::Moved {
                    player,
                    from: if matches!(zone, ZoneId::Hand(_)) {
                        Zone::Hand
                    } else {
                        Zone::Trash
                    },
                    to: if egg { Zone::EggDeck } else { Zone::DeckTop },
                    cards: vec![None],
                    from_iid: None,
                });
            }
            Ok(vec![OpReport::counted(
                CountSubject::Cards,
                cards.len(),
                requested > 0 && cards.len() == requested,
            )])
        })
    }

    /// The [`Op::ReturnHandToDeckTop`] arm of [`Sim::apply_op`].
    pub(super) fn op_return_hand_to_deck_top(&mut self, player: Pid, index: usize) -> bool {
        if !self.deck_accepts_insertion(player) {
            return false;
        }
        let moved = match self.take_known_card(ZoneId::Hand(player), index) {
            Some((card, known)) => {
                self.insert_known_card(ZoneId::Deck(player), usize::MAX, card, known);
                true
            }
            None => false,
        };
        // Display fact (only on an actual move): a hand card went to the deck top.
        // Count only — the deck top is hidden, so the card is not named.
        if moved {
            self.events.push(ClientEvent::Moved {
                player,
                from: Zone::Hand,
                to: Zone::DeckTop,
                cards: vec![None],
                from_iid: None,
            });
        } else {
            let reason = if self.game.players.get(player).is_none() {
                FailReason::Malformed
            } else {
                FailReason::Gone
            };
            self.refuse(None, reason);
        }
        moved
    }

    pub(super) fn return_trash_to_deck_together(
        &mut self,
        selections: Vec<(Pid, Vec<usize>)>,
        bottom: bool,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        order: PlacementOrder,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            let requested = selections
                .iter()
                .flat_map(|(p, indices)| indices.iter().map(|&i| (*p, i)))
                .collect::<std::collections::BTreeSet<_>>()
                .len();
            let mut players: Vec<(Pid, Vec<usize>)> = Vec::new();
            for (player, indices) in selections {
                if let Some((_, cards)) = players.iter_mut().find(|(p, _)| *p == player) {
                    cards.extend(indices);
                } else {
                    players.push((player, indices));
                }
            }
            let mut slots = Vec::new();
            let mut blocked = false;
            for (player, indices) in players {
                let Some(side) = sim.game.players.get(player) else {
                    sim.refuse(None, FailReason::Malformed);
                    blocked = true;
                    continue;
                };
                // §3-1-3-9: eggs follow the specified end of the Digi-Egg deck.
                let (eggs, mut cards): (Vec<_>, Vec<_>) = indices.into_iter().partition(|&i| {
                    side.trash
                        .get(i)
                        .and_then(|card| sim.registry.get(card))
                        .is_some_and(|def| def.card_type == CardType::DigiEgg)
                });
                if !cards.is_empty() && !sim.deck_accepts_insertion(player) {
                    cards.clear();
                    blocked = true;
                }
                // All destinations use original trash slots until every order is answered.
                for (indices, destination) in [
                    (
                        eggs,
                        if bottom {
                            PlacementDestination::EggDeckBottom(player)
                        } else {
                            PlacementDestination::EggDeckTop(player)
                        },
                    ),
                    (
                        cards,
                        if bottom {
                            PlacementDestination::DeckBottom(player)
                        } else {
                            PlacementDestination::DeckTop(player)
                        },
                    ),
                ] {
                    slots.extend(
                        sim.resolve_placement_slots(
                            indices
                                .into_iter()
                                .map(|i| (ZoneId::Trash(player), i))
                                .collect(),
                            controller,
                            source,
                            destination,
                            order,
                        )?,
                    );
                }
            }
            let moved = sim.take_placement_slots(&slots);
            let mut counts = [[0usize; 2]; 2];
            for (from, card, known) in if bottom {
                moved.iter().collect::<Vec<_>>()
            } else {
                moved.iter().rev().collect()
            } {
                let ZoneId::Trash(player) = *from else {
                    continue;
                };
                let destination = sim.deck_return_destination(player, card);
                let egg = destination == ZoneId::EggDeck(player);
                sim.insert_routed_card(
                    ZoneId::Deck(player),
                    destination,
                    if bottom { 0 } else { usize::MAX },
                    card.clone(),
                    *known,
                );
                counts[player][usize::from(egg)] += 1;
            }
            let complete = requested > 0 && moved.len() == requested;
            if !complete && !blocked {
                sim.refuse(None, FailReason::Gone);
            }
            for (player, [cards, eggs]) in counts.into_iter().enumerate() {
                for (to, count) in [
                    (Zone::EggDeck, eggs),
                    (
                        if bottom {
                            Zone::DeckBottom
                        } else {
                            Zone::DeckTop
                        },
                        cards,
                    ),
                ] {
                    if count > 0 {
                        sim.events.push(ClientEvent::Moved {
                            player,
                            from: Zone::Trash,
                            to,
                            cards: vec![None; count],
                            from_iid: None,
                        });
                    }
                }
            }
            Ok(OpReport::ReturnedCards {
                cards: moved
                    .into_iter()
                    .map(|(_, c, _)| c.number().clone())
                    .collect(),
                complete,
            })
        })
    }

    /// Validate the whole cost before removal: a specified return cannot be paid in part.
    pub(super) fn op_return_digi_eggs_to_bottom(
        &mut self,
        player: Pid,
        mut sources: Vec<DigiEggReturnSource>,
        count: Declared,
        controller: Pid,
        effect: Option<EffectSource<'_>>,
        order: PlacementOrder,
    ) -> Result<OpReport, NeedDecision> {
        let requested = sources.len();
        let selected = sources.clone();
        sources.sort_unstable();
        sources.dedup();
        let valid = player == controller
            && self.game.players.get(player).is_some()
            && !matches!(count, Declared::All)
            && requested == count.declared() as usize
            && count.complete(requested)
            && sources.len() == requested
            && sources.iter().all(|source| {
                let card = match *source {
                    DigiEggReturnSource::Trash(index) => self
                        .game
                        .players
                        .get(player)
                        .and_then(|pl| pl.trash.get(index)),
                    DigiEggReturnSource::Digivolution { card } => {
                        let host = card.host;
                        let Some(stack_index) = card.resolve(self.game) else {
                            return false;
                        };
                        let Some((owner, ix)) = self.find_instance(host) else {
                            return false;
                        };
                        if owner != player
                            || !self
                                .board(self.game.turn)
                                .live_top(self.registry, host)
                                .is_some_and(|d| d.is_digimon())
                        {
                            return false;
                        }
                        self.game
                            .players
                            .get(owner)
                            .and_then(|pl| pl.battle.get(ix))
                            .filter(|inst| stack_index < inst.stack.len().saturating_sub(1))
                            .and_then(|inst| inst.stack.get(stack_index))
                            .filter(|slot| !slot.face_down)
                            .map(|slot| &slot.card)
                    }
                };
                card.and_then(|c| self.registry.get(c))
                    .is_some_and(|d| d.card_type == CardType::DigiEgg)
            });
        if !valid {
            self.refuse(None, FailReason::NothingToActOn);
            return Ok(OpReport::counted(CountSubject::Cards, 0, false));
        }
        let mut protected = Vec::new();
        for card in &sources {
            if let DigiEggReturnSource::Digivolution { card } = card
                && !protected.contains(&card.host)
                && self
                    .read_op_query(|r| r.immune_to_stack_return(card.host, effect, controller))?
            {
                protected.push(card.host);
                if let Some(effect) = effect {
                    self.say_unaffected(self.card_ref(card.host), effect);
                }
                self.refuse(Some(card.host), FailReason::Immune);
            }
        }
        sources.retain(|source| !matches!(source, DigiEggReturnSource::Digivolution { card } if protected.contains(&card.host)));
        let slots = selected
            .iter()
            .filter(|source| sources.contains(source))
            .filter_map(|source| match *source {
                DigiEggReturnSource::Trash(index) => Some((ZoneId::Trash(player), index)),
                DigiEggReturnSource::Digivolution { card } => card
                    .resolve(self.game)
                    .map(|index| (ZoneId::Under(card.host, UnderPile::Stack), index)),
            })
            .collect();
        let order = self.resolve_placement_slots(
            slots,
            controller,
            effect,
            PlacementDestination::EggDeckBottom(player),
            order,
        )?;
        let order: Vec<_> = order
            .into_iter()
            .filter_map(|(zone, index)| match zone {
                ZoneId::Trash(_) => Some(DigiEggReturnSource::Trash(index)),
                ZoneId::Under(host, _) => sources.iter().copied().find(|source| matches!(source,
                    DigiEggReturnSource::Digivolution { card } if card.host == host && card.resolve(self.game) == Some(index))),
                _ => None,
            })
            .collect();
        let mut removed = Vec::new();
        // Reverse slot order preserves every selected index within each source pile.
        for source in sources.into_iter().rev() {
            let (zone, from, host) = match source {
                DigiEggReturnSource::Trash(_) => (ZoneId::Trash(player), Zone::Trash, None),
                DigiEggReturnSource::Digivolution { card } => (
                    ZoneId::Under(card.host, UnderPile::Stack),
                    Zone::BattleArea,
                    Some(card.host),
                ),
            };
            let index = match source {
                DigiEggReturnSource::Trash(index) => index,
                DigiEggReturnSource::Digivolution { card } => match card.resolve(self.game) {
                    Some(position) => position,
                    None => continue,
                },
            };
            if let Some(card) = self.remove_card(zone, index) {
                if host.is_some() {
                    self.on_card_leaves_field(&card, player);
                }
                removed.push((source, card, from, host));
            }
        }
        // Place the chosen top-first order independently of removal order.
        for source in order {
            if let Some((_, card, from, host)) = removed.iter().find(|(s, _, _, _)| *s == source) {
                self.insert_known_card(
                    ZoneId::EggDeck(player),
                    0,
                    card.clone(),
                    KnownIdentity::PUBLIC,
                );
                self.events.push(ClientEvent::Moved {
                    player,
                    from: *from,
                    to: Zone::EggDeck,
                    cards: vec![None],
                    from_iid: *host,
                });
            }
        }
        Ok(OpReport::counted(
            CountSubject::Cards,
            removed.len(),
            count.complete(removed.len()),
        ))
    }

    /// The [`Op::PlaceCardsOnDeckBottom`] arm of [`Sim::apply_op`].
    pub(super) fn op_place_cards_on_deck_bottom(
        &mut self,
        player: Pid,
        cards: Vec<(Zone, usize)>,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        order: PlacementOrder,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            let requested = cards.len();
            let slots: Vec<_> = cards
                .into_iter()
                .filter_map(|(zone, i)| match zone {
                    Zone::Hand => Some((ZoneId::Hand(player), i)),
                    Zone::Trash => Some((ZoneId::Trash(player), i)),
                    _ => None,
                })
                .collect();
            let Some(destinations) = sim.deck_return_slots(player, &slots)? else {
                return Ok(OpReport::Failed);
            };
            // Q1691: this effect reveals selected hand cards as well as the trash cards.
            for &(zone, i) in &slots {
                sim.disclose_cards(zone, &[i], Recipients::Public)?;
            }
            let mut slots = sim.resolve_placement_slots(
                destinations.eggs,
                controller,
                source,
                PlacementDestination::EggDeckBottom(player),
                order,
            )?;
            slots.extend(sim.resolve_placement_slots(
                destinations.cards,
                controller,
                source,
                PlacementDestination::DeckBottom(player),
                order,
            )?);
            let moved = sim.take_placement_slots(&slots);
            for (zone, card, known) in &moved {
                let destination = sim.deck_return_destination(player, card);
                let egg = destination == ZoneId::EggDeck(player);
                sim.insert_routed_card(ZoneId::Deck(player), destination, 0, card.clone(), *known);
                sim.events.push(ClientEvent::Moved {
                    player,
                    from: if matches!(zone, ZoneId::Hand(_)) {
                        Zone::Hand
                    } else {
                        Zone::Trash
                    },
                    to: if egg { Zone::EggDeck } else { Zone::DeckBottom },
                    cards: vec![Some(card.number().clone())],
                    from_iid: None,
                });
            }
            if moved.len() == 1 {
                sim.events.push(ClientEvent::Revealed {
                    player,
                    cards: moved.iter().map(|(_, c, _)| c.number().clone()).collect(),
                });
            }
            let complete = requested > 0 && moved.len() == requested;
            if !complete {
                sim.refuse(None, FailReason::Gone);
            }
            Ok(OpReport::counted(
                CountSubject::Cards,
                moved.len(),
                complete,
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::sim::Sim;
    use crate::sim::ops::events_of;
    use crate::*;

    #[test]
    fn hand_trash_receipt_reports_only_cards_that_moved_in_each_batch() {
        let registry = Registry::new(vec![]);
        for indices in [vec![1], vec![1, 9], vec![1, 1], vec![]] {
            let mut game = Game::new();
            game.players[0].hand = vec!["T-LEFT".into(), "T-PAID".into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let applied = sim
                .apply_sequence(
                    vec![crate::OpData::TrashFromHand {
                        player: 0,
                        indices: indices.clone(),
                    }],
                    None,
                    0,
                    0,
                )
                .unwrap();
            let moved = !indices.is_empty();
            assert_eq!(applied.count(0), usize::from(moved));
            assert_eq!(applied.took_effect(0), moved && !indices.contains(&9));
            assert_eq!(
                applied
                    .trashed_hand_cards()
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
                if moved { vec!["T-PAID"] } else { vec![] }
            );
            assert_eq!(sim.game.players[0].hand.len(), if moved { 1 } else { 2 });
        }
    }

    // M8 / hidden-info guard: a `Moved{to: Hand}` event is shared by BOTH seats,
    // so a card moved from a HIDDEN source (deck / face-down security) must carry no
    // identity (count only); a public source (trash) or a FACE-UP security card keeps the
    // name. Revert the guard (name every moved card via the destination-hand tail) and the
    // deck/face-down assertions fail.
    #[test]
    fn moved_to_hand_event_hides_hidden_source_identities() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].deck = vec!["T-DECK".into()];
        g.players[0].trash = vec!["T-TRASH".into()];
        g.players[0].security = vec![SecCard::down("T-DOWN".into()), SecCard::up("T-UP".into())];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        for (zone, indices) in [
            (CardZone::Deck, vec![0]),
            (CardZone::Trash, vec![0]),
            (CardZone::Security, vec![0, 1]),
        ] {
            sim.apply_op(
                crate::OpData::MoveToHand {
                    player: 0,
                    zone,
                    indices,
                },
                None,
                0,
                0,
            )
            .expect("no pause");
        }
        let moved: Vec<Vec<Option<CardId>>> = sim
            .take_events()
            .into_iter()
            .filter_map(|e| match e {
                ClientEvent::Moved { cards, .. } => Some(cards),
                _ => None,
            })
            .collect();
        assert_eq!(moved.len(), 3);
        assert_eq!(moved[0], vec![None], "deck source is hidden");
        assert_eq!(
            moved[1],
            vec![Some("T-TRASH".to_string())],
            "trash source is public"
        );
        // Security indices removed high→low: tail (face-up T-UP) first, then T-DOWN.
        assert_eq!(
            moved[2],
            vec![Some("T-UP".to_string()), None],
            "face-up security is public, face-down hidden"
        );
        drop(sim);
        assert_eq!(
            g.players[0].hand.len(),
            4,
            "all four cards reached the hand"
        );
    }

    // §3-1-3-3: a simultaneous security decrease has one trigger timing.
    static SEC_LISTENER: CardDef = CardDef {
        number: "T-LISTEN",
        name: "Listenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: 0,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn move_to_hand_from_security_fires_security_removed() {
        let reg = Registry::new(vec![&SEC_LISTENER]);
        let mut g = Game::new();
        g.players[0].battle.push(Instance {
            iid: 1,
            stack: vec!["T-LISTEN".into()],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        g.players[0].security = vec!["T-A".into(), "T-B".into()];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::MoveToHand {
                player: 0,
                zone: CardZone::Security,
                indices: vec![0, 1],
            },
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(
            g.pending.len(),
            1,
            "one WhenSecurityRemoved timing for the whole batch"
        );
        assert!(g.pending.iter().all(
            |p| matches!(&p.event, crate::LiveEvent::SecurityRemoved { players, .. } if players == &[0])
        ));
    }

    #[test]
    fn move_to_hand_names_by_source_publicity() {
        // Privacy follows the SOURCE: trash→hand may name the card (both players knew it);
        // deck→hand (a tutor) must stay count-only or it leaks the searched card.
        // (Revert the source-based naming in post_event → the deck case fails.)
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].trash = vec!["T-A".into()];
        g.players[0].deck = vec!["T-B".into()];
        let evs = events_of(
            &mut g,
            &reg,
            vec![
                crate::OpData::MoveToHand {
                    player: 0,
                    zone: CardZone::Trash,
                    indices: vec![0],
                },
                crate::OpData::MoveToHand {
                    player: 0,
                    zone: CardZone::Deck,
                    indices: vec![0],
                },
            ],
        );
        let moves: Vec<_> = evs
            .iter()
            .filter_map(|e| match e {
                ClientEvent::Moved { from, cards, .. } => Some((from, cards.clone())),
                _ => None,
            })
            .collect();
        assert_eq!(moves.len(), 2, "both moves logged: {evs:?}");
        assert_eq!(
            moves[0].1,
            vec![Some("T-A".to_string())],
            "public trash source → named"
        );
        assert_eq!(moves[1].1, vec![None], "private deck source → count only");
    }
}

#[cfg(test)]
mod mixed_egg_return_tests {
    use super::*;

    #[test]
    fn hand_return_batch_orders_egg_redirects_and_fulfills_return_condition() {
        let registry = Registry::new(vec![&EGG_A, &EGG_B, &HOST]);
        let mut original = Game::new();
        original.players[1].trash =
            vec![EGG_A.number.into(), HOST.number.into(), EGG_B.number.into()];
        original.ensure_card_ids();
        let copies = original.players[1].trash.clone();
        let selection = vec![2, 1, 0];
        let mut game = original.clone();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let NeedDecision(question) = sim
            .op_move_to_hand(1, CardZone::Trash, selection.clone(), None, 0, 0)
            .unwrap_err();
        assert_eq!(question.chooser, 0);
        let DecisionKind::OrderCards { options, .. } = question.kind else {
            panic!("order");
        };
        assert_eq!(options, vec![EGG_B.number, EGG_A.number]);
        assert_eq!(
            serde_json::to_value(&*sim.game).unwrap(),
            serde_json::to_value(&original).unwrap()
        );
        let answers = [Answer::Indices(vec![0, 1])];
        let mut game = original;
        let mut sim = Sim::new(&mut game, &registry, &answers);
        let report = sim
            .op_move_to_hand(1, CardZone::Trash, selection, None, 0, 0)
            .unwrap();
        assert_eq!(report.count(), 3);
        assert!(report.took());
        assert_eq!(
            sim.game.players[1].hand[0].identity.cid,
            copies[1].identity.cid
        );
        assert_eq!(
            sim.game.players[1]
                .egg_deck
                .iter()
                .map(|c| c.identity.cid)
                .collect::<Vec<_>>(),
            vec![copies[0].identity.cid, copies[2].identity.cid]
        );
        assert!(sim.events.iter().any(|e| matches!(e, ClientEvent::Revealed { cards, .. } if cards == &vec![EGG_B.number, EGG_A.number])));
        assert!(sim.events.iter().any(|e| matches!(e, ClientEvent::Moved { to: Zone::EggDeck, cards, .. } if cards == &vec![None, None])));
    }

    #[test]
    fn redirected_hand_return_reports_success_but_only_real_hand_additions_trigger() {
        static WATCHER: CardDef = CardDef {
            number: "T-HAND-ROUTE-WATCHER",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::CardAddedToHand,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&EGG_A, &HOST, &WATCHER]);
        for include_normal in [false, true] {
            let mut game = Game::new();
            game.players[0].trash = vec![EGG_A.number.into(), HOST.number.into()];
            game.players[0]
                .battle
                .push(Instance::new(1, vec![WATCHER.number.into()]));
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let selection = if include_normal { vec![0, 1] } else { vec![0] };
            let source = Some(EffectSource::effect(WATCHER.number, BoxIdx::Effect(0)));
            let report = sim
                .op_move_to_hand(0, CardZone::Trash, selection, source, 0, 0)
                .unwrap();
            assert!(report.took());
            assert_eq!(report.count(), 1 + usize::from(include_normal));
            assert_eq!(sim.game.pending.len(), usize::from(include_normal));
            if include_normal {
                assert!(matches!(
                    sim.game.pending[0].event,
                    crate::LiveEvent::CardAddedToHand {
                        player: 0,
                        count: 1
                    }
                ));
            }
        }
    }

    #[test]
    fn private_hand_return_probe_stops_before_reading_destination_card_type() {
        let registry = Registry::new(vec![&EGG_A, &HOST]);
        for card in [EGG_A.number, HOST.number] {
            let mut game = Game::new();
            game.players[1].security = vec![card.into()];
            game.ensure_card_ids();
            let original = serde_json::to_value(&game).unwrap();
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let mut probe = ProbeRun::new(0, 0);
            probe.hidden_stop = true;
            probe.read_stop = true;
            probe.deep = true;
            sim.probe = Some(probe);
            assert!(
                sim.op_move_to_hand(1, CardZone::Security, vec![0], None, 0, 0)
                    .is_err()
            );
            assert_eq!(serde_json::to_value(&*sim.game).unwrap(), original);
            assert!(sim.events.is_empty());
        }
    }

    static MOVE_AFTER_PAYMENT: PromptRef = PromptRef::new(
        "Move after payment?",
        "支払い後に移動？",
        "付款後移動？",
        "付款后移动？",
    );
    static EGG_A: CardDef = CardDef {
        number: "T-RETURN-EGG-A",
        name: "Egg A",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static EGG_B: CardDef = CardDef {
        number: "T-RETURN-EGG-B",
        name: "Egg B",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-RETURN-HOST",
        name: "Return Host",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PAYER: CardDef = CardDef {
        number: "T-RETURN-PAYER",
        name: "Return Payer",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::ReturnDigiEggsToBottom {
                            order: PlacementOrder::Choose,
                            player: ctx.controller,
                            sources: vec![
                                crate::DigiEggReturnSourceData::Trash(0),
                                crate::DigiEggReturnSourceData::Trash(1),
                                crate::DigiEggReturnSourceData::Trash(2),
                                crate::DigiEggReturnSourceData::Digivolution {
                                    card: crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(2),
                                        1,
                                    ),
                                },
                            ],
                            count: Declared::Fixed(4),
                        }],
                        |ctx, applied| {
                            assert_eq!(applied.count(0), 4);
                            if !ctx.pick_yesno_prompt(&MOVE_AFTER_PAYMENT)? {
                                return Ok(crate::OutcomeData::Nothing);
                            }
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::MoveBreedingToBattle {
                                    player: ctx.controller,
                                },
                            ]))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn fixture() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].deck = vec![HOST.number.into(); 5];
        g.players[1].deck = vec![HOST.number.into(); 5];
        g.players[0]
            .battle
            .push(Instance::new(1, vec![PAYER.number.into()]));
        g.players[0].battle.push(Instance::new(
            2,
            vec![HOST.number.into(), EGG_B.number.into(), HOST.number.into()],
        ));
        g.players[0]
            .breeding
            .push(Instance::new(3, vec![HOST.number.into()]));
        g.players[0].trash = vec![EGG_A.number.into(); 3];
        g.players[0].egg_deck = vec![EGG_B.number.into()];
        g
    }

    #[test]
    fn mixed_egg_return_paid_places_four_at_bottom_before_breeding_move() {
        let reg = Registry::new(vec![&PAYER, &HOST, &EGG_A, &EGG_B]);
        let mut e = Engine::new(fixture(), &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision()
                .expect("paid continuation")
                .prompt
                .label
                .as_ref(),
            Some(MOVE_AFTER_PAYMENT.text())
        );
        assert_eq!(
            e.game().players[0].egg_deck,
            vec![
                EGG_B.number,
                EGG_A.number,
                EGG_A.number,
                EGG_A.number,
                EGG_B.number
            ]
        );
        assert!(e.game().players[0].trash.is_empty());
        assert_eq!(
            e.game().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("source host")
                .stack(),
            &[HOST.number, HOST.number]
        );
        assert_eq!(e.game().players[0].breeding.len(), 1);
        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 3));
        assert_eq!(
            crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            StepResult::Idle
        );
        assert!(e.committed().players[0].breeding.is_empty());
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 3));
        assert_eq!(e.committed().players[0].egg_deck.len(), 5);
    }

    #[test]
    fn mixed_egg_return_short_or_face_down_cost_never_moves_or_partially_returns() {
        let reg = Registry::new(vec![&PAYER, &HOST, &EGG_A, &EGG_B]);
        for face_down in [false, true] {
            let mut g = fixture();
            g.players[0].battle[1] = Instance::new(2, vec![HOST.number.into()]);
            if face_down {
                g.players[0].battle[1] = Instance::new(2, vec![HOST.number.into()])
                    .with_facedown_digivolution(vec![EGG_B.number.into()]);
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
            assert_eq!(
                e.committed().players[0].trash,
                vec![EGG_A.number.to_string(); 3]
            );
            assert_eq!(e.committed().players[0].egg_deck, vec![EGG_B.number]);
            assert_eq!(e.committed().players[0].breeding.len(), 1);
            assert_eq!(
                e.committed().players[0].battle[1]
                    .facedown_digivolution()
                    .len(),
                usize::from(face_down)
            );
            assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 3));
        }
    }

    #[test]
    fn mixed_egg_return_rejects_duplicate_opponent_and_active_top_slots() {
        let reg = Registry::new(vec![&PAYER, &HOST, &EGG_A, &EGG_B]);
        let invalid = [
            vec![crate::DigiEggReturnSourceData::Trash(0); 4],
            vec![
                crate::DigiEggReturnSourceData::Trash(0),
                crate::DigiEggReturnSourceData::Trash(1),
                crate::DigiEggReturnSourceData::Trash(2),
                crate::DigiEggReturnSourceData::Digivolution {
                    card: crate::SelectedUnderCardData::test_selected(10, 0),
                },
            ],
            vec![
                crate::DigiEggReturnSourceData::Trash(0),
                crate::DigiEggReturnSourceData::Trash(1),
                crate::DigiEggReturnSourceData::Trash(2),
                crate::DigiEggReturnSourceData::Digivolution {
                    card: crate::SelectedUnderCardData::test_selected(2, 2),
                },
            ],
        ];
        for sources in invalid {
            let mut g = fixture();
            g.players[1].battle.push(Instance::new(
                10,
                vec![EGG_B.number.into(), HOST.number.into()],
            ));
            let mut sim = Sim::new(&mut g, &reg, &[]);
            let report = sim
                .op_return_digi_eggs_to_bottom(
                    0,
                    sources,
                    Declared::Fixed(4),
                    0,
                    None,
                    PlacementOrder::Choose,
                )
                .unwrap();
            assert_eq!(report.count(), 0);
            assert!(!report.took());
            assert_eq!(sim.game.players[0].trash.len(), 3);
            assert_eq!(sim.game.players[0].egg_deck, vec![EGG_B.number]);
            assert_eq!(sim.game.players[0].battle[1].stack().len(), 3);
            assert_eq!(sim.game.players[1].battle[0].stack().len(), 2);
        }
    }
    #[test]
    fn trash_return_batch_preserves_click_order_copies_and_both_deck_ends() {
        let reg = Registry::new(vec![&EGG_A, &EGG_B, &HOST, &PAYER]);
        for (order, selection) in [
            (PlacementOrder::Choose, vec![2, 3, 0, 1, 3]),
            (PlacementOrder::Selected, vec![0, 3, 2, 1, 3]),
        ] {
            for bottom in [false, true] {
                let mut g = Game::new();
                g.players[1].trash = vec![
                    EGG_A.number.into(),
                    HOST.number.into(),
                    EGG_B.number.into(),
                    PAYER.number.into(),
                    HOST.number.into(),
                ];
                g.players[1].deck = vec![HOST.number.into()];
                g.players[1].egg_deck = vec![EGG_A.number.into()];
                g.ensure_card_ids();
                let originals = g.players[1].trash.clone();

                for answers in [vec![], vec![Answer::Indices(vec![1, 0])]]
                    .into_iter()
                    .filter(|_| order == PlacementOrder::Choose)
                {
                    let mut draft = g.clone();
                    let mut sim = Sim::new(&mut draft, &reg, &answers);
                    let NeedDecision(question) = sim
                        .return_trash_to_deck_together(
                            vec![(1, selection.clone())],
                            bottom,
                            None,
                            0,
                            order,
                        )
                        .unwrap_err();
                    assert_eq!(question.chooser, 0);
                    let DecisionKind::OrderCards { options, .. } = question.kind else {
                        panic!("placement order");
                    };
                    assert_eq!(
                        options,
                        if answers.is_empty() {
                            vec![EGG_B.number, EGG_A.number]
                        } else {
                            vec![PAYER.number, HOST.number]
                        }
                    );
                    assert_eq!(
                        serde_json::to_value(&*sim.game).unwrap(),
                        serde_json::to_value(&g).unwrap()
                    );
                    assert!(
                        !sim.events
                            .iter()
                            .any(|e| matches!(e, ClientEvent::Moved { .. }))
                    );
                }
                let answers = if order == PlacementOrder::Choose {
                    vec![Answer::Indices(vec![1, 0]), Answer::Indices(vec![0, 1])]
                } else {
                    vec![]
                };
                let mut sim = Sim::new(&mut g, &reg, &answers);
                let report = sim
                    .return_trash_to_deck_together(
                        vec![(1, selection.clone())],
                        bottom,
                        None,
                        0,
                        order,
                    )
                    .unwrap();
                assert!(report.took());
                assert_eq!(report.count(), 4);
                let side = &sim.game.players[1];
                assert_eq!(side.trash, vec![originals[4].clone()]);
                let returned_deck = if bottom {
                    &side.deck[..2]
                } else {
                    &side.deck[1..]
                };
                let returned_eggs = if bottom {
                    &side.egg_deck[..2]
                } else {
                    &side.egg_deck[1..]
                };
                assert_eq!(
                    returned_deck
                        .iter()
                        .map(|c| c.identity.cid)
                        .collect::<Vec<_>>(),
                    vec![originals[1].identity.cid, originals[3].identity.cid]
                );
                assert_eq!(
                    returned_eggs
                        .iter()
                        .map(|c| c.identity.cid)
                        .collect::<Vec<_>>(),
                    vec![originals[2].identity.cid, originals[0].identity.cid]
                );
                let reveals: Vec<_> = sim
                    .events
                    .iter()
                    .filter_map(|e| match e {
                        ClientEvent::Revealed { cards, .. } => Some(cards.clone()),
                        _ => None,
                    })
                    .collect();
                assert_eq!(
                    reveals,
                    vec![
                        vec![EGG_A.number, EGG_B.number],
                        vec![PAYER.number, HOST.number]
                    ]
                );
            }
        }
    }

    #[test]
    fn trash_return_batch_keeps_egg_routing_when_main_deck_is_locked() {
        let reg = Registry::new(vec![&EGG_A, &HOST]);
        let mut g = Game::new();
        g.players[0].trash = vec![EGG_A.number.into(), HOST.number.into()];
        g.players[0].deck = vec![HOST.number.into()];
        g.ensure_card_ids();
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.begin_owned_deck_reveal(0, 1).unwrap();
        let report = sim
            .return_trash_to_deck_together(
                vec![(0, vec![0, 1])],
                true,
                None,
                0,
                PlacementOrder::Choose,
            )
            .unwrap();
        assert_eq!(report.count(), 1);
        assert!(!report.took());
        assert_eq!(sim.game.players[0].trash, [HOST.number]);
        assert_eq!(sim.game.players[0].egg_deck, [EGG_A.number]);
        assert!(sim.game.players[0].deck.is_empty());

        let mut g = Game::new();
        g.players[0].trash = vec![HOST.number.into()];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let report = sim
            .return_trash_to_deck_together(
                vec![(0, vec![0, 99])],
                false,
                None,
                0,
                PlacementOrder::Choose,
            )
            .unwrap();
        assert_eq!(report.count(), 1);
        assert!(!report.took());
        assert_eq!(sim.game.players[0].deck, [HOST.number]);
    }

    #[test]
    fn field_egg_returns_follow_the_requested_deck_end() {
        let mother = &crate::cards::card_ex2_007::CARD;
        let reg = Registry::new(vec![mother, &EGG_A]);
        for top in [false, true] {
            let mut g = Game::new();
            g.players[0].battle = vec![
                Instance::new(1, vec![mother.number.into()]),
                Instance::new(2, vec![mother.number.into()]),
            ];
            g.players[0].egg_deck = vec![EGG_A.number.into()];
            g.ensure_card_ids();
            let original = g.players[0]
                .battle
                .iter()
                .map(|i| i.stack[0].card.identity.cid)
                .collect::<Vec<_>>();
            let old = g.players[0].egg_deck[0].identity.cid;
            let mut draft = g.clone();
            let mut sim = Sim::new(&mut draft, &reg, &[]);
            let ops = crate::SimultaneousData::ReturnToDeck {
                targets: vec![1, 2],
                top,
            }
            .into_ops();
            let NeedDecision(question) = sim.apply_sequence(ops.clone(), None, 0, 0).unwrap_err();
            let prompt = serde_json::to_string(&question.prompt).unwrap();
            assert!(prompt.contains(if top {
                "Digi-Egg deck top"
            } else {
                "Digi-Egg deck bottom"
            }));
            assert_eq!(sim.game.players[0].battle.len(), 2);
            let answers = [Answer::Indices(vec![1, 0])];
            let mut sim = Sim::new(&mut g, &reg, &answers);
            assert!(sim.apply_sequence(ops, None, 0, 0).unwrap().cost_paid());
            assert!(sim.game.players[0].battle.is_empty());
            let expected = if top {
                vec![old, original[0], original[1]]
            } else {
                vec![original[0], original[1], old]
            };
            assert_eq!(
                sim.game.players[0]
                    .egg_deck
                    .iter()
                    .map(|c| c.identity.cid)
                    .collect::<Vec<_>>(),
                expected
            );
        }
    }
}
