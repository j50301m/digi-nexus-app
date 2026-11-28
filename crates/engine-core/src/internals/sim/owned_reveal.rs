//! In-flight public reveals and private Security inspections owned until their routing completes.

use super::digivolve::DigivolveOrigin;
use super::*;
use crate::state::OwnedReveal;

impl<'a> Sim<'a> {
    pub(super) fn route_owned_revealed(
        &mut self,
        batch: RevealBatch,
        routes: Vec<RevealRoute>,
        source: Option<EffectSource<'_>>,
        rest: RevealRemainder,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            let Some(held) = sim.game.owned_deck_reveal(batch.0) else {
                sim.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            };
            let requested = held.requested;
            let revealed = held.slots.len();
            let mut to_hand = 0;
            for route in routes {
                match route {
                    RevealRoute::Hand(offsets) => {
                        if offsets.is_empty() {
                            continue;
                        }
                        to_hand += sim
                            .move_owned_revealed(
                                batch,
                                offsets,
                                CardZone::Hand,
                                controller,
                                generation,
                                source,
                            )?
                            .count();
                    }
                    RevealRoute::Trash(offsets) => {
                        if offsets.is_empty() {
                            continue;
                        }
                        sim.move_owned_revealed(
                            batch,
                            offsets,
                            CardZone::Trash,
                            controller,
                            generation,
                            source,
                        )?;
                    }
                    RevealRoute::Security(offsets) => {
                        if offsets.is_empty() {
                            continue;
                        }
                        sim.move_owned_revealed(
                            batch,
                            offsets,
                            CardZone::Security,
                            controller,
                            generation,
                            source,
                        )?;
                    }
                    RevealRoute::Under {
                        host,
                        offsets,
                        face_down,
                        tamer_only,
                    } => {
                        if offsets.is_empty() {
                            continue;
                        }
                        if !tamer_only || sim.read_query(|r| r.is_tamer_top(host))? {
                            sim.place_owned_revealed_under(
                                batch, offsets, host, false, face_down, controller, generation,
                                source,
                            )?;
                        }
                    }
                }
            }
            match rest {
                RevealRemainder::Hand => {
                    let remaining: Vec<_> = sim
                        .game
                        .owned_deck_reveal(batch.0)
                        .into_iter()
                        .flat_map(|b| b.slots.iter().enumerate())
                        .filter_map(|(i, c)| c.as_ref().map(|_| DeckOffset(i)))
                        .collect();
                    if !remaining.is_empty() {
                        to_hand += sim
                            .move_owned_revealed(
                                batch,
                                remaining,
                                CardZone::Hand,
                                controller,
                                generation,
                                source,
                            )?
                            .count();
                    }
                    sim.finish_owned_deck_reveal(batch.0, Zone::DeckBottom);
                }
                RevealRemainder::Trash => sim.finish_owned_deck_reveal(batch.0, Zone::Trash),
                RevealRemainder::DeckTop => {
                    let top = sim
                        .game
                        .owned_deck_reveal(batch.0)
                        .into_iter()
                        .flat_map(|b| b.slots.iter().enumerate())
                        .filter_map(|(i, c)| c.as_ref().map(|_| DeckOffset(i)))
                        .collect::<Vec<_>>();
                    sim.return_owned_revealed(batch, &top, None, controller, source)?;
                }
                RevealRemainder::DeckBottom => {
                    sim.return_owned_revealed(batch, &[], None, controller, source)?;
                }
            }
            let complete = revealed > 0 && revealed == requested;
            if !complete {
                sim.refuse(None, FailReason::Gone);
            }
            Ok(OpReport::Revealed {
                revealed,
                to_hand,
                complete,
            })
        })
    }

    /// §15-15-3: another effect cannot add to a zone whose entire contents are being revealed.
    /// Unknown provenance is not permission. The same run may perform its printed routing.
    pub(super) fn deck_accepts_insertion(&mut self, player: Pid) -> bool {
        let blocked = self
            .game
            .players
            .get(player)
            .is_some_and(|side| side.deck.is_empty())
            && self.game.owned_reveals.iter().flatten().any(|batch| {
                batch.player == player
                    && batch.security.is_none()
                    && !batch.from_hand
                    && batch.slots.iter().any(Option::is_some)
                    && !(batch.root.is_some() && batch.root == self.applying_read_root)
            });
        if blocked {
            self.refuse(None, FailReason::Prohibited);
        }
        !blocked
    }

    /// Public disclosure may pause a preview. Do not remove anything until it succeeds.
    pub(super) fn begin_owned_deck_reveal(
        &mut self,
        player: Pid,
        requested: u8,
    ) -> Result<usize, NeedDecision> {
        // Reserve before disclosing or moving any card. Exhausted/malformed handles fail closed.
        let Some(handle) = self
            .game
            .owned_reveal_base
            .checked_add(self.game.owned_reveals.len())
            .filter(|handle| *handle < usize::MAX)
        else {
            self.refuse(None, FailReason::Malformed);
            return Ok(usize::MAX);
        };
        let Some(side) = self.game.players.get(player) else {
            self.refuse(None, FailReason::Malformed);
            return Ok(usize::MAX);
        };
        let available = side.deck.len();
        let count = available.min(usize::from(requested));
        let indices: Vec<_> = (available - count..available).collect();
        self.disclose_cards(ZoneId::Deck(player), &indices, Recipients::Public)?;
        let cards: Vec<_> = (0..count)
            .filter_map(|_| self.remove_top_card(ZoneId::Deck(player)))
            .collect();
        if !cards.is_empty() {
            self.events.push(ClientEvent::Revealed {
                player,
                cards: card_numbers(&cards),
            });
        }
        self.game.owned_reveals.push(Some(OwnedReveal {
            requested: usize::from(requested),
            root: self.applying_read_root,
            player,
            slots: cards.into_iter().map(Some).collect(),
            security: None,
            from_hand: false,
        }));
        Ok(handle)
    }

    pub(super) fn begin_owned_hand_reveal(
        &mut self,
        player: Pid,
        index: usize,
    ) -> Result<OpReport, NeedDecision> {
        let Some(handle) = self
            .game
            .owned_reveal_base
            .checked_add(self.game.owned_reveals.len())
            .filter(|handle| *handle < usize::MAX)
        else {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::Failed);
        };
        // Reuse the public disclosure boundary before removing the selected card.
        if !self.reveal_hand_card(player, index)? {
            self.refuse(None, FailReason::Gone);
            return Ok(OpReport::Failed);
        }
        let Some(card) = self.remove_card(ZoneId::Hand(player), index) else {
            self.refuse(None, FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        self.game.owned_reveals.push(Some(OwnedReveal {
            requested: 1,
            root: self.applying_read_root,
            player,
            slots: vec![Some(card)],
            from_hand: true,
            security: None,
        }));
        Ok(OpReport::HandRevealed(RevealedHandCard::new(handle)))
    }

    pub(super) fn place_revealed_hand_on_security(
        &mut self,
        card: RevealedHandCard,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            if !sim.game.owned_reveal(card.0).is_some_and(|batch| {
                batch.from_hand && batch.security.is_none() && batch.player == controller
            }) {
                sim.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            }
            let placed = sim.move_owned_public_cards(
                card.0,
                vec![DeckOffset(0)],
                CardZone::Security,
                controller,
                generation,
                None,
            )?;
            // Q3464: an unplaced revealed card is trashed by rule, not from hand by an effect.
            sim.finish_owned_public_reveal(card.0, Zone::Trash);
            Ok(placed)
        })
    }

    pub(super) fn security_accepts_insertion(&mut self, player: Pid) -> bool {
        let blocked = self
            .game
            .players
            .get(player)
            .is_some_and(|side| side.security.is_empty())
            && self.game.owned_reveals.iter().flatten().any(|batch| {
                batch.player == player
                    && batch.security.is_some()
                    && batch.slots.iter().any(Option::is_some)
                    && !(batch.root.is_some() && batch.root == self.applying_read_root)
            });
        if blocked {
            self.refuse(None, FailReason::Prohibited);
        }
        !blocked
    }

    pub(super) fn begin_public_security_reveal(
        &mut self,
        player: Pid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            let Some(index) = sim
                .game
                .players
                .get(player)
                .and_then(|side| side.security.len().checked_sub(1))
            else {
                sim.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            };
            let handle = sim.hold_security_cards(player, index, 1, Recipients::Public)?;
            let Some(batch) = sim
                .game
                .owned_reveal_slot_mut(handle)
                .and_then(Option::as_mut)
            else {
                return Ok(OpReport::Failed);
            };
            let Some(metadata) = batch.security.as_mut() else {
                return Ok(OpReport::Failed);
            };
            metadata.kind = crate::state::SecurityRevealKind::PublicSingle;
            let Some(card) = batch.slots.first().and_then(Option::as_ref) else {
                return Ok(OpReport::Failed);
            };
            sim.events.push(ClientEvent::SecurityCardPubliclyRevealed {
                player,
                card: CardRef::named(card.number().clone()),
                source: source.map(|s| CardRef {
                    card: Some(s.card.to_owned()),
                    iid: s.iid,
                }),
                controller,
                effect_ref: source.and_then(|s| s.effect_ref(sim.registry)),
            });
            Ok(OpReport::SecurityRevealed(RevealedCardReceipt::new(handle)))
        })
    }

    pub(super) fn return_public_security_reveal(
        &mut self,
        card: RevealedCardReceipt,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<OpReport, NeedDecision> {
        let Some(held) = self
            .game
            .owned_public_security(card.0)
            .filter(|held| held.root.is_some() && held.root == self.applying_read_root)
        else {
            self.refuse(None, FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        let player = held.player;
        let Some(batch) = self
            .game
            .owned_reveal_slot_mut(card.0)
            .and_then(Option::take)
        else {
            return Ok(OpReport::Failed);
        };
        let Some(card) = batch.slots.into_iter().next().flatten() else {
            return Ok(OpReport::Failed);
        };
        self.events
            .push(ClientEvent::RevealedSecurityReturnedFaceDown {
                player,
                card: CardRef::named(card.number().clone()),
                source: source.map(|s| CardRef {
                    card: Some(s.card.to_owned()),
                    iid: s.iid,
                }),
                controller,
                effect_ref: source.and_then(|s| s.effect_ref(self.registry)),
            });
        let index = self.game.players[player].security.len();
        self.insert_security_card(
            player,
            index,
            SecCard {
                card,
                faceup: false,
            },
        );
        self.decisions
            .information
            .remember(ZoneId::Security(player), index, KnownIdentity::PUBLIC);
        self.release_finished_reveal_interval();
        Ok(OpReport::Took)
    }

    /// End-of-scope representation cleanup is not the unexecuted printed return.
    pub(super) fn finish_public_security_holds(&mut self, root: Option<usize>) {
        let handles: Vec<_> = self
            .game
            .owned_reveals
            .iter()
            .enumerate()
            .filter_map(|(offset, held)| {
                let held = held.as_ref()?;
                (held.root == root
                    && held.security.as_ref().is_some_and(|meta| {
                        meta.kind == crate::state::SecurityRevealKind::PublicSingle
                    }))
                .then(|| self.game.owned_reveal_base.checked_add(offset))
                .flatten()
            })
            .collect();
        for handle in handles {
            self.restore_security_hold(handle);
        }
    }

    /// A private inspection retains source count without exposing cards to zone operations.
    pub(super) fn begin_security_inspection(&mut self, player: Pid) -> Result<usize, NeedDecision> {
        let count = self
            .game
            .players
            .get(player)
            .map_or(0, |side| side.security.len());
        let handle = self.hold_security_cards(player, 0, count, Recipients::Private(player))?;
        if let Some(batch) = self.game.owned_reveal(handle)
            && !batch.slots.is_empty()
        {
            self.events.push_private(PrivateEvent::Inspection {
                viewer: player,
                player,
                zone: InspectionZone::Security,
                cards: batch
                    .slots
                    .iter()
                    .filter_map(|card| card.as_ref().map(|card| card.number().clone()))
                    .collect(),
            });
        }
        Ok(handle)
    }

    pub(super) fn hold_security_cards(
        &mut self,
        player: Pid,
        start: usize,
        count: usize,
        recipients: Recipients,
    ) -> Result<usize, NeedDecision> {
        let Some(handle) = self
            .game
            .owned_reveal_base
            .checked_add(self.game.owned_reveals.len())
            .filter(|handle| *handle < usize::MAX)
        else {
            self.refuse(None, FailReason::Malformed);
            return Ok(usize::MAX);
        };
        let Some(side) = self.game.players.get(player) else {
            self.refuse(None, FailReason::Malformed);
            return Ok(usize::MAX);
        };
        let end = start.saturating_add(count).min(side.security.len());
        let indices: Vec<_> = (start..end).collect();
        self.disclose_cards(ZoneId::Security(player), &indices, recipients)?;
        let mut cards = Vec::new();
        let mut faces = Vec::new();
        let mut known = Vec::new();
        for index in indices.into_iter().rev() {
            let faceup = self.game.players[player].security[index].faceup;
            if let Some((card, knowledge)) = self.take_known_card(ZoneId::Security(player), index) {
                cards.push(Some(card));
                faces.push(faceup);
                known.push(knowledge);
            }
        }
        cards.reverse();
        faces.reverse();
        known.reverse();
        self.game.owned_reveals.push(Some(OwnedReveal {
            requested: cards.len(),
            root: self.applying_read_root,
            player,
            slots: cards,
            from_hand: false,
            security: Some(crate::state::OwnedSecurityInspection {
                kind: crate::state::SecurityRevealKind::PrivateInspection,
                viewer: player,
                known,
                faces,
                return_at: start,
            }),
        }));
        Ok(handle)
    }

    pub(super) fn disclose_inspected_security(
        &mut self,
        handle: usize,
        offset: usize,
    ) -> Result<bool, NeedDecision> {
        let Some(batch) = self.game.owned_reveal(handle) else {
            return Ok(false);
        };
        let Some(inspection) = &batch.security else {
            return Ok(false);
        };
        if inspection.kind != crate::state::SecurityRevealKind::PrivateInspection {
            return Ok(false);
        }
        let Some(known) = inspection.known.get(offset) else {
            return Ok(false);
        };
        let Some(card) = batch.slots.get(offset).and_then(Option::as_ref).cloned() else {
            return Ok(false);
        };
        let player = batch.player;
        let already_faceup = inspection.faces.get(offset).copied().unwrap_or(false);
        if !known.is_public() && self.probe_reads_active() {
            self.probe_stop_unknown(self.apply_frames.last().copied())?;
        }
        let Some(known) = self
            .game
            .owned_reveal_slot_mut(handle)
            .and_then(Option::as_mut)
            .and_then(|batch| batch.security.as_mut())
            .and_then(|inspection| inspection.known.get_mut(offset))
        else {
            return Ok(false);
        };
        let acquired = known.make_public();
        for seat in 0..2 {
            if acquired & (1 << seat) != 0 {
                self.decisions.acquired(seat);
            }
        }
        if !already_faceup {
            self.events.push(ClientEvent::Revealed {
                player,
                cards: vec![card.number().clone()],
            });
        }
        Ok(true)
    }

    pub(super) fn finish_security_inspection(&mut self, handle: usize, shuffle: bool) -> bool {
        let Some(player) = self
            .game
            .owned_reveal(handle)
            .filter(|batch| {
                batch.security.as_ref().is_some_and(|meta| {
                    meta.kind == crate::state::SecurityRevealKind::PrivateInspection
                }) && self.game.players.get(batch.player).is_some()
            })
            .map(|batch| batch.player)
        else {
            self.refuse(None, FailReason::Gone);
            return false;
        };
        let restored = self.restore_security_hold(handle);
        if restored && shuffle {
            self.op_shuffle_security(player);
        }
        restored
    }

    fn restore_security_hold(&mut self, handle: usize) -> bool {
        if !self.game.owned_reveal(handle).is_some_and(|batch| {
            batch.security.is_some() && self.game.players.get(batch.player).is_some()
        }) {
            return false;
        }
        let Some(batch) = self
            .game
            .owned_reveal_slot_mut(handle)
            .and_then(Option::take)
        else {
            return false;
        };
        let Some(inspection) = batch.security else {
            return false;
        };
        let player = batch.player;
        let mut index = inspection
            .return_at
            .min(self.game.players[player].security.len());
        for (offset, card) in batch.slots.into_iter().enumerate() {
            let Some(card) = card else {
                continue;
            };
            self.insert_security_card(
                player,
                index,
                SecCard {
                    card,
                    faceup: inspection.faces.get(offset).copied().unwrap_or(false),
                },
            );
            if let Some(known) = inspection.known.get(offset) {
                self.decisions
                    .information
                    .remember(ZoneId::Security(player), index, *known);
            }
            index += 1;
        }
        self.release_finished_reveal_interval();
        true
    }

    fn release_finished_reveal_interval(&mut self) {
        if self.game.owned_reveals.iter().all(Option::is_none) {
            self.game.owned_reveal_base = self
                .game
                .owned_reveal_base
                .saturating_add(self.game.owned_reveals.len());
            self.game.owned_reveals.clear();
        }
    }

    pub(super) fn owned_revealed_card(
        &self,
        handle: usize,
        offset: usize,
    ) -> Option<&CardInstance> {
        self.game
            .owned_deck_reveal(handle)?
            .slots
            .get(offset)?
            .as_ref()
    }

    /// Call only after validating the destination. A failed move leaves the same slot available.
    pub(super) fn take_owned_revealed_card(
        &mut self,
        handle: usize,
        offset: usize,
    ) -> Option<CardInstance> {
        self.game.owned_deck_reveal(handle)?;
        self.take_owned_public_card(handle, offset)
    }

    /// Internal routing after the caller has validated its receipt's source and destination.
    fn take_owned_public_card(&mut self, handle: usize, offset: usize) -> Option<CardInstance> {
        let batch = self.game.owned_reveal_slot_mut(handle)?.as_mut()?;
        if batch.security.is_some() {
            return None;
        }
        batch.slots.get_mut(offset)?.take()
    }

    pub(super) fn return_owned_revealed(
        &mut self,
        batch: RevealBatch,
        to_top_offsets: &[DeckOffset],
        ordered_bottom: Option<&[DeckOffset]>,
        chooser: Pid,
        source: Option<EffectSource<'_>>,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            let Some(owned) = sim.game.owned_deck_reveal(batch.0) else {
                sim.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            };
            let player = owned.player;
            let remaining: Vec<_> = owned
                .slots
                .iter()
                .enumerate()
                .filter_map(|(i, card)| card.as_ref().map(|c| (i, c.number().clone())))
                .collect();
            let (top, bottom) = if let Some(bottom) = ordered_bottom {
                let mut selected: Vec<_> =
                    to_top_offsets.iter().chain(bottom).map(|i| i.0).collect();
                selected.sort_unstable();
                let expected: Vec<_> = remaining.iter().map(|(i, _)| *i).collect();
                if selected != expected {
                    sim.refuse(None, FailReason::Malformed);
                    return Ok(OpReport::Failed);
                }
                (
                    to_top_offsets.iter().map(|i| i.0).collect(),
                    bottom.iter().map(|i| i.0).collect(),
                )
            } else {
                let (mut top, bottom): (Vec<_>, Vec<_>) = remaining
                    .into_iter()
                    .partition(|(i, _)| to_top_offsets.contains(&DeckOffset(*i)));
                top.sort_by_key(|(i, _)| to_top_offsets.iter().position(|offset| offset.0 == *i));
                // Ask before consuming any slot, so a pause retains the entire physical batch.
                (
                    sim.order_placement_cards(
                        top,
                        chooser,
                        source,
                        PlacementDestination::DeckTop(player),
                        CardZone::Deck,
                    )?,
                    sim.order_placement_cards(
                        bottom,
                        chooser,
                        source,
                        PlacementDestination::DeckBottom(player),
                        CardZone::Deck,
                    )?,
                )
            };
            let actual = top.len() + bottom.len();
            for (offsets, destination, index) in [
                (top, Zone::DeckTop, usize::MAX),
                (bottom, Zone::DeckBottom, 0),
            ] {
                let cards: Vec<_> = offsets
                    .into_iter()
                    .filter_map(|i| sim.take_owned_revealed_card(batch.0, i))
                    .collect();
                if !cards.is_empty() {
                    sim.events.push(ClientEvent::Moved {
                        player,
                        from: Zone::DeckTop,
                        to: destination,
                        cards: cards.iter().map(|c| Some(c.number().clone())).collect(),
                        from_iid: None,
                    });
                }
                // The answer is top first in both destinations.
                if destination == Zone::DeckBottom {
                    for card in cards {
                        sim.insert_known_card(
                            ZoneId::Deck(player),
                            index,
                            card,
                            KnownIdentity::PUBLIC,
                        );
                    }
                } else {
                    for card in cards.into_iter().rev() {
                        sim.insert_known_card(
                            ZoneId::Deck(player),
                            index,
                            card,
                            KnownIdentity::PUBLIC,
                        );
                    }
                }
            }
            sim.finish_owned_deck_reveal(batch.0, Zone::DeckBottom);
            Ok(OpReport::counted(CountSubject::Cards, actual, true))
        })
    }

    pub(super) fn move_owned_revealed(
        &mut self,
        batch: RevealBatch,
        offsets: Vec<DeckOffset>,
        destination: CardZone,
        controller: Pid,
        generation: u32,
        source: Option<EffectSource<'_>>,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            if sim.game.owned_deck_reveal(batch.0).is_none() {
                sim.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            }
            sim.move_owned_public_cards(
                batch.0,
                offsets,
                destination,
                controller,
                generation,
                source,
            )
        })
    }

    /// Both public sources share destination checks only after their receipt has been validated.
    fn move_owned_public_cards(
        &mut self,
        handle: usize,
        mut offsets: Vec<DeckOffset>,
        destination: CardZone,
        controller: Pid,
        generation: u32,
        source: Option<EffectSource<'_>>,
    ) -> Result<OpReport, NeedDecision> {
        let Some(owned) = self
            .game
            .owned_reveal(handle)
            .filter(|batch| batch.security.is_none())
        else {
            self.refuse(None, FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        let player = owned.player;
        let from = if owned.from_hand {
            Zone::Hand
        } else {
            Zone::DeckTop
        };
        if self.game.players.get(player).is_none() {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::Failed);
        }
        let (zone, to) = match destination {
            CardZone::Hand => (ZoneId::Hand(player), Zone::Hand),
            CardZone::Trash => (ZoneId::Trash(player), Zone::Trash),
            CardZone::Security => {
                if self.cant_add_security_by_effect(controller) {
                    self.refuse(None, FailReason::PlayerLocked);
                    return Ok(OpReport::Failed);
                }
                if !self.security_accepts_insertion(player) {
                    return Ok(OpReport::Failed);
                }
                (ZoneId::Security(player), Zone::Security)
            }
            _ => {
                self.refuse(None, FailReason::Malformed);
                return Ok(OpReport::Failed);
            }
        };
        let mut seen = std::collections::HashSet::new();
        offsets.retain(|offset| seen.insert(offset.0));
        let requested = offsets.len();
        if destination == CardZone::Security {
            let cards = offsets
                .iter()
                .filter_map(|offset| {
                    self.game
                        .owned_reveal(handle)
                        .and_then(|b| b.slots.get(offset.0))
                        .and_then(Option::as_ref)
                        .map(|c| (offset.0, c.number().clone()))
                })
                .collect();
            offsets = self
                .order_placement_cards(
                    cards,
                    controller,
                    source,
                    PlacementDestination::Security(player),
                    if from == Zone::Hand {
                        CardZone::Hand
                    } else {
                        CardZone::Deck
                    },
                )?
                .into_iter()
                .rev()
                .map(DeckOffset)
                .collect();
        }
        let cards: Vec<_> = offsets
            .into_iter()
            .filter_map(|offset| self.take_owned_public_card(handle, offset.0))
            .collect();
        let actual = cards.len();
        if actual > 0 {
            self.events.push(ClientEvent::Moved {
                player,
                from,
                to,
                cards: cards
                    .iter()
                    .map(|card| Some(card.number().clone()))
                    .collect(),
                from_iid: None,
            });
            for card in cards {
                self.insert_known_card(zone, usize::MAX, card, KnownIdentity::PUBLIC);
            }
            match destination {
                CardZone::Hand => {
                    self.enqueue_card_added_to_hand_triggers(player, actual, generation)?
                }
                CardZone::Security => self.emit_trigger(
                    Event::CardAddedToSecurity {
                        members: vec![(player, SecurityAdd::FaceDown { count: actual })],
                    },
                    generation,
                )?,
                _ => {}
            }
        }
        let complete = requested > 0 && actual == requested;
        if !complete {
            self.refuse(None, FailReason::Gone);
        }
        Ok(OpReport::counted(CountSubject::Cards, actual, complete))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn place_owned_revealed_under(
        &mut self,
        batch: RevealBatch,
        mut offsets: Vec<DeckOffset>,
        host: Iid,
        below_top: bool,
        face_down: bool,
        controller: Pid,
        generation: u32,
        source: Option<EffectSource<'_>>,
    ) -> Result<OpReport, NeedDecision> {
        let placement_origin = self.capture_under_placement_origin(source, controller)?;
        self.atomic_step(|sim| {
            let Some(owned) = sim.game.owned_deck_reveal(batch.0) else {
                sim.refuse(Some(host), FailReason::Gone);
                return Ok(OpReport::Failed);
            };
            let player = owned.player;
            let Some((owner, zone, index)) = sim.find_field_instance(host) else {
                sim.refuse(Some(host), FailReason::Gone);
                return Ok(OpReport::Failed);
            };
            if owner != player {
                sim.refuse(Some(host), FailReason::NotEligible);
                return Ok(OpReport::Failed);
            }
            // Check the host before taking any public slot. No processing or question lies between
            // validation and insertion; failed placement leaves the same batch available for its rest.
            let stack = match zone {
                FieldZone::Battle => &sim.game.players[owner].battle[index].stack,
                FieldZone::Breeding => &sim.game.players[owner].breeding[index].stack,
            };
            let top = stack.last().and_then(StackCard::face_up).cloned();
            let insert_at = if below_top {
                stack.len().saturating_sub(1)
            } else {
                0
            };
            let mut seen = std::collections::BTreeSet::new();
            offsets.retain(|offset| seen.insert(*offset));
            let requested = offsets.len();
            let cards = offsets
                .iter()
                .filter_map(|offset| {
                    sim.owned_revealed_card(batch.0, offset.0)
                        .map(|c| (offset.0, c.number().clone()))
                })
                .collect();
            let offsets = sim.order_placement_cards(
                cards,
                controller,
                source,
                PlacementDestination::Under,
                CardZone::Deck,
            )?;
            let mut placed = Vec::new();
            for offset in offsets {
                let Some(card) = sim.take_owned_revealed_card(batch.0, offset) else {
                    continue;
                };
                if face_down {
                    sim.insert_known_stack_card(
                        host,
                        0,
                        StackCard::down(card.clone()),
                        KnownIdentity::PUBLIC,
                    );
                } else {
                    sim.insert_card(
                        ZoneId::Under(host, UnderPile::Stack),
                        insert_at,
                        card.clone(),
                    );
                }
                sim.events.push(ClientEvent::DigivolutionAdded {
                    from: None,
                    host: CardRef {
                        iid: Some(host),
                        card: top.clone(),
                    },
                    card: CardRef::named(card.number().clone()),
                });
                placed.push(card);
            }
            let actual = placed.len();
            let complete = requested > 0 && actual == requested;
            if !complete {
                sim.refuse(Some(host), FailReason::NothingToPlace);
            }
            if actual > 0 {
                if face_down {
                    sim.emit_under_placed_for_host_faced(
                        host,
                        controller,
                        vec![],
                        actual,
                        false,
                        generation,
                        placement_origin.clone(),
                    )?;
                } else {
                    sim.emit_under_placed_for_host(
                        host,
                        controller,
                        placed,
                        false,
                        generation,
                        placement_origin.clone(),
                    )?;
                }
            }
            Ok(OpReport::counted(CountSubject::Cards, actual, complete))
        })
    }

    pub(super) fn digivolve_owned_revealed(
        &mut self,
        batch: RevealBatch,
        offset: DeckOffset,
        target: Iid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some(owned) = self.game.owned_deck_reveal(batch.0) else {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(false);
        };
        let player = owned.player;
        let Some((owner, _)) = self.find_instance(target) else {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(false);
        };
        if owner != player {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(false);
        }
        if self.read_op_query(|reader| reader.restricted(target, Restriction::Digivolve))?
            || self.read_query(|reader| reader.digivolve_locked_by_breeding(player))?
        {
            self.refuse(Some(target), FailReason::Prohibited);
            return Ok(false);
        }
        let Some(card) = self.owned_revealed_card(batch.0, offset.0).cloned() else {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(false);
        };
        if !self
            .registry
            .get(&card)
            .is_some_and(|into| into.card_type == CardType::Digimon)
            || !self.read_op_query(|reader| {
                reader.public_card_digivolution_qualified(
                    player,
                    target,
                    &card,
                    DigivolveOrigin::Revealed,
                )
            })?
        {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(false);
        }
        // §8-1-2-4: skipping payment does not skip ordinary Would processing. A revealed
        // card must not activate hand-only effects or consume a hand-only Digisorption window.
        self.poll_would_digivolve(
            player,
            target,
            &card,
            DigivolveOrigin::Revealed,
            None,
            generation,
        )?;
        if self.game.result.is_some() {
            return Ok(false);
        }
        // §8-1-2-6: an unconsumed incoming card stays in its public batch if evolution fails.
        if self.find_instance(target).is_none() {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(false);
        }
        if self.read_query(|reader| reader.restricted(target, Restriction::Digivolve))?
            || self.read_query(|reader| reader.digivolve_locked_by_breeding(player))?
        {
            self.refuse(Some(target), FailReason::Prohibited);
            return Ok(false);
        }
        if !self.read_query(|reader| {
            reader.public_card_digivolution_qualified(
                player,
                target,
                &card,
                DigivolveOrigin::Revealed,
            )
        })? {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(false);
        }
        let Some(card) = self.take_owned_revealed_card(batch.0, offset.0) else {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(false);
        };
        self.do_digivolve_stack(player, card, target, false, true, false, generation)
    }

    /// The resolving run's own return is routing, not another effect adding to the source zone.
    pub(super) fn finish_owned_deck_reveal(&mut self, handle: usize, destination: Zone) {
        if self.game.owned_deck_reveal(handle).is_none() {
            self.refuse(None, FailReason::NotEligible);
            return;
        }
        self.finish_owned_public_reveal(handle, destination);
    }

    fn finish_owned_public_reveal(&mut self, handle: usize, destination: Zone) {
        if self
            .game
            .owned_reveal(handle)
            .is_some_and(|batch| batch.security.is_some())
        {
            self.refuse(None, FailReason::NotEligible);
            return;
        }
        let Some(batch) = self
            .game
            .owned_reveal_slot_mut(handle)
            .and_then(Option::take)
        else {
            return;
        };
        let cards: Vec<_> = batch.slots.into_iter().flatten().collect();
        if !cards.is_empty() {
            self.events.push(ClientEvent::Moved {
                player: batch.player,
                from: if batch.from_hand {
                    Zone::Hand
                } else {
                    Zone::DeckTop
                },
                to: destination,
                cards: cards
                    .iter()
                    .map(|card| Some(card.number().clone()))
                    .collect(),
                from_iid: None,
            });
        }
        match destination {
            Zone::Trash => {
                for card in cards {
                    self.insert_card(ZoneId::Trash(batch.player), usize::MAX, card);
                }
            }
            Zone::DeckTop => {
                for card in cards.into_iter().rev() {
                    self.insert_known_card(
                        ZoneId::Deck(batch.player),
                        usize::MAX,
                        card,
                        KnownIdentity::PUBLIC,
                    );
                }
            }
            Zone::DeckBottom => {
                for card in cards.into_iter().rev() {
                    self.insert_known_card(
                        ZoneId::Deck(batch.player),
                        0,
                        card,
                        KnownIdentity::PUBLIC,
                    );
                }
            }
            _ => unreachable!("owned deck remainder must name a deck or trash destination"),
        }
        // Retain holes while any nested/outer batch lives. Once the interval completes,
        // release its storage and advance the base so stale handles can never alias a new batch.
        self.release_finished_reveal_interval();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn inspected_security_play_notifies_the_new_kari() {
        let registry = Registry::new(cards::all_cards());
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.next_iid = 100;
        game.memory = 10;
        for player in &mut game.players {
            player.deck = vec!["ST1-02".into(); 20];
            player.security = vec!["ST1-02".into(); 3];
        }
        game.players[0].security = vec!["BT15-084".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let batch = sim.begin_security_inspection(0).unwrap();
        assert!(
            sim.play_owned_card(
                RevealBatch::new(batch),
                0,
                Payment::WithoutPaying,
                true,
                true,
                false,
                0
            )
            .unwrap()
            .took()
        );
        assert!(
            sim.game
                .pending
                .iter()
                .any(|pending| pending.source == "BT15-084"
                    && matches!(pending.event, crate::LiveEvent::SecurityRemoved { .. })),
            "Q6240: removal observers include the newly entered Tamer"
        );
    }

    use super::*;

    static EFFECT: Effect = Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        },
    );

    fn site(sim: &mut Sim<'_>) -> RunSite {
        let site = RunSite::new(
            &EFFECT,
            None,
            None,
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
        );
        sim.begin_run(&site.scope);
        site
    }

    #[test]
    fn forged_deck_receipts_cannot_read_pay_for_or_route_owned_hand_cards() {
        static HOST: CardDef = CardDef {
            number: "T-RECEIPT-HOST",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        };
        static DIGIMON: CardDef = CardDef {
            number: "T-RECEIPT-DIGIMON",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            digivolve: &[DigivolveReq {
                colors: &[Color::Yellow],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static OPTION: CardDef = CardDef {
            number: "T-RECEIPT-OPTION",
            card_type: CardType::Option,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(3),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&HOST, &DIGIMON, &OPTION]);
        for held in [&DIGIMON, &OPTION] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 6;
            game.next_iid = 10;
            game.players[0]
                .battle
                .push(Instance::new(1, vec![HOST.number.into()]));
            game.players[0].hand = vec![held.number.into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let receipt = sim
                .apply_sequence(
                    vec![crate::OpData::BeginHandReveal {
                        player: 0,
                        index: 0,
                    }],
                    None,
                    0,
                    0,
                )
                .unwrap()
                .revealed_hand_card(0)
                .unwrap();
            // Internal routing still rejects a handle from the wrong reveal kind.
            let batch = RevealBatch::new(receipt.0);
            let before = serde_json::to_value(&*sim.game).unwrap();
            assert!(crate::revealed::owned_revealed_cards(sim.game, &registry, batch).is_empty());
            assert!(sim.owned_revealed_card(batch.0, 0).is_none());
            assert!(sim.take_owned_revealed_card(batch.0, 0).is_none());
            sim.finish_owned_deck_reveal(batch.0, Zone::Trash);
            assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
            let mut ops = vec![
                crate::OpData::ReturnRevealed {
                    batch,
                    to_top_offsets: vec![],
                },
                crate::OpData::ReturnRevealed {
                    batch,
                    to_top_offsets: vec![DeckOffset(0)],
                },
                crate::OpData::TrashRevealed { batch },
                crate::OpData::AddRevealedToHand {
                    batch,
                    offsets: vec![DeckOffset(0)],
                },
                crate::OpData::TrashSelectedRevealed {
                    batch,
                    offsets: vec![DeckOffset(0)],
                },
                crate::OpData::PlaceRevealedOnSecurity {
                    batch,
                    offsets: vec![DeckOffset(0)],
                },
                crate::OpData::PlaceRevealedUnder {
                    batch,
                    offsets: vec![DeckOffset(0)],
                    host: 1,
                    below_top: true,
                },
            ];
            if held.card_type == CardType::Digimon {
                ops.extend([
                    crate::OpData::PlayRevealedCard {
                        batch,
                        offset: DeckOffset(0),
                        trigger_on_play: true,
                        enters_suspended: false,
                    },
                    crate::OpData::PlayRevealedCardWithPayment {
                        batch,
                        offset: DeckOffset(0),
                        payment: Payment::PrintedCost { discount: 0 },
                        trigger_on_play: true,
                        enters_suspended: false,
                    },
                    crate::OpData::DigivolveRevealed {
                        batch,
                        offset: DeckOffset(0),
                        target: 1,
                    },
                ]);
            } else {
                ops.push(crate::OpData::UseOptionFree {
                    player: 0,
                    source: crate::OptionUseSourceData::Revealed {
                        batch,
                        offset: DeckOffset(0),
                    },
                    payment: Payment::PrintedCost { discount: 0 },
                    used_to_security: false,
                    waive_color: false,
                });
            }
            for op in ops {
                let mut draft = sim.game.clone();
                let mut rejected = Sim::new(&mut draft, &registry, &[]);
                let report = rejected
                    .apply_sequence(vec![op.clone()], None, 0, 0)
                    .unwrap();
                assert!(!report.took_effect(0), "forged receipt accepted by {op:?}");
                assert_eq!(report.count(0), 0, "{op:?}");
                assert_eq!(
                    serde_json::to_value(&*rejected.game).unwrap(),
                    before,
                    "{op:?}"
                );
                assert!(rejected.events.is_empty(), "{op:?}");

                // The corresponding real deck receipt must still execute the same operation.
                let mut deck_game = Game::new();
                deck_game.phase = Phase::Main;
                deck_game.memory = 6;
                deck_game.next_iid = 10;
                deck_game.players[0]
                    .battle
                    .push(Instance::new(1, vec![HOST.number.into()]));
                deck_game.players[0].deck = vec![held.number.into()];
                let mut deck = Sim::new(&mut deck_game, &registry, &[]);
                let real = deck.begin_owned_deck_reveal(0, 1).unwrap();
                assert_eq!(real, batch.0);
                let report = deck.apply_sequence(vec![op.clone()], None, 0, 0).unwrap();
                assert!(
                    report.took_effect(0),
                    "valid deck receipt rejected by {op:?}"
                );

                for blocked in [false, true] {
                    let mut draft = rejected.game.clone();
                    draft.no_effect_security_adds_for = blocked.then_some(0);
                    let mut valid = Sim::new(&mut draft, &registry, &[]);
                    let placed = valid
                        .apply_sequence(
                            vec![crate::OpData::PlaceRevealedHandOnSecurity { card: receipt }],
                            None,
                            0,
                            0,
                        )
                        .unwrap();
                    assert_eq!(placed.took_effect(0), !blocked);
                    assert!(valid.game.owned_reveals.is_empty());
                    assert_eq!(valid.game.hand_count(0), 0);
                    assert!(valid.game.players[0].deck.is_empty());
                    if blocked {
                        assert_eq!(valid.game.players[0].trash, [held.number]);
                        assert!(valid.game.players[0].security.is_empty());
                    } else {
                        assert_eq!(valid.game.players[0].security[0].card, held.number);
                        assert!(!valid.game.players[0].security[0].faceup);
                        assert!(valid.game.players[0].trash.is_empty());
                    }
                }
            }
        }
    }

    #[test]
    fn owned_hand_reveal_receipt_keeps_counts_and_routes_once_after_restore() {
        let registry = Registry::new(vec![]);
        for blocked in [false, true] {
            let mut game = Game::new();
            game.players[0].hand = vec!["OTHER".into(), "HELD".into()];
            game.no_effect_security_adds_for = blocked.then_some(0);
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let revealed = sim
                .apply_sequence(
                    vec![crate::OpData::BeginHandReveal {
                        player: 0,
                        index: 1,
                    }],
                    None,
                    0,
                    0,
                )
                .unwrap();
            assert!(revealed.cost_paid());
            assert_eq!(revealed.count(0), 1);
            assert!(
                revealed.reveal_batch(0).is_none(),
                "not a deck-reveal capability"
            );
            let card = revealed.revealed_hand_card(0).unwrap();
            assert_eq!(sim.game.players[0].hand, ["OTHER"]);
            assert_eq!(sim.game.hand_count(0), 2);
            assert_eq!(sim.game.deck_count(0), 0);
            for seat in [0, 1] {
                let view = player_view(sim.game, seat, &registry).unwrap();
                assert_eq!(view.players[0].hand_count(), 2);
                assert_eq!(view.players[0].hand_count, Some(2));
            }
            assert!(
                sim.deck_accepts_insertion(0),
                "held hand cards do not lock the deck"
            );
            assert!(matches!(
                player_view(sim.game, 1, &registry)
                    .expect("board query settles")
                    .players[0]
                    .hand,
                HandView::Hidden { count: 2 }
            ));
            assert!(matches!(sim.events.as_slice(),
                [ClientEvent::Revealed { player: 0, cards }] if cards == &["HELD"]));

            let mut restored: Game =
                serde_json::from_str(&serde_json::to_string(sim.game).unwrap()).unwrap();
            let mut sim = Sim::new(&mut restored, &registry, &[]);
            // The original hand slot no longer identifies the held card.
            sim.game.players[0].hand.insert(0, "NEW".into());
            let placed = sim
                .apply_sequence(
                    vec![crate::OpData::PlaceRevealedHandOnSecurity { card }],
                    None,
                    0,
                    0,
                )
                .unwrap();
            assert_eq!(placed.took_effect(0), !blocked);
            assert_eq!(placed.count(0), usize::from(!blocked));
            assert_eq!(sim.game.players[0].hand, ["NEW", "OTHER"]);
            assert_eq!(sim.game.hand_count(0), 2);
            assert_eq!(sim.game.deck_count(0), 0);
            assert!(sim.game.owned_reveals.is_empty());
            if blocked {
                assert!(sim.game.players[0].security.is_empty());
                assert_eq!(sim.game.players[0].trash, ["HELD"]);
            } else {
                assert_eq!(sim.game.players[0].security[0].card, "HELD");
                assert!(!sim.game.players[0].security[0].faceup);
                assert!(sim.game.players[0].trash.is_empty());
            }
            let event_count = sim.events.len();
            let stale = sim
                .apply_sequence(
                    vec![crate::OpData::PlaceRevealedHandOnSecurity { card }],
                    None,
                    0,
                    0,
                )
                .unwrap();
            assert!(!stale.took_effect(0));
            assert_eq!(sim.events.len(), event_count);
        }
    }

    #[test]
    fn owned_hand_reveal_rejects_missing_or_unowned_cards_without_disclosure() {
        let registry = Registry::new(vec![]);
        for (player, index) in [(0, 1), (1, 0), (2, 0)] {
            let mut game = Game::new();
            game.players[0].hand = vec!["OWN".into()];
            game.players[1].hand = vec!["OTHER".into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let result = sim
                .apply_sequence(
                    vec![crate::OpData::BeginHandReveal { player, index }],
                    None,
                    0,
                    0,
                )
                .unwrap();
            assert!(!result.cost_paid());
            assert!(result.revealed_hand_card(0).is_none());
            assert!(sim.events.is_empty());
            assert!(sim.game.owned_reveals.is_empty());
            assert_eq!(sim.game.players[0].hand, ["OWN"]);
            assert_eq!(sim.game.players[1].hand, ["OTHER"]);
        }
    }

    #[test]
    fn inspected_security_failed_would_retains_incoming_and_does_not_leave_a_discount() {
        static SOURCE: CardDef = CardDef {
            number: "T-INSPECT-SOURCE",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    condition: None,
                    uses_per_turn: 0,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.self_iid.clone().expect("field source"),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-INSPECT-INTO",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Yellow],
                level: Some(3),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE, &INTO]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![SOURCE.number.into()]));
        game.players[0]
            .security
            .push(SecCard::down(INTO.number.into()));
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let inspected = sim
            .apply_sequence(
                vec![crate::OpData::InspectSecurity { player: 0 }],
                None,
                0,
                0,
            )
            .unwrap();
        let batch = inspected.reveal_batch(0).unwrap();
        let result = sim
            .apply_sequence(
                vec![crate::OpData::DigivolveInspectedSecurity {
                    batch,
                    index: 0,
                    target: 1,
                    payment: Payment::PrintedCost { discount: 2 },
                }],
                None,
                0,
                0,
            )
            .unwrap();
        assert!(!result.took_effect(0));
        assert!(sim.game.players[0].battle.is_empty());
        assert_eq!(sim.game.players[0].trash, [SOURCE.number]);
        assert_eq!(sim.game.security_count(0), 1);
        assert_eq!(sim.game.memory, 5);
        assert_eq!(sim.game.next_digivolve_discount, 0);
        sim.apply_sequence(
            vec![crate::OpData::FinishSecurityInspection { batch }],
            None,
            0,
            0,
        )
        .unwrap();
        assert_eq!(sim.game.players[0].security[0].card, INTO.number);
        assert!(!sim.game.players[0].security[0].faceup);
        assert!(sim.game.owned_reveals.is_empty());
    }

    #[test]
    fn inspected_security_keeps_count_faces_and_knowledge_without_public_deck_aliases() {
        let registry = Registry::new(vec![]);
        let mut game = Game::new();
        game.players[0].security = vec![
            SecCard::up("PUBLIC".into()),
            SecCard::down("PRIVATE".into()),
        ];
        game.players[0].deck = vec!["DRAW".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let outer = site(&mut sim);
        let batch = sim
            .apply_in_run(&outer, |sim| sim.begin_security_inspection(0))
            .unwrap();
        assert!(sim.game.players[0].security.is_empty());
        assert_eq!(sim.game.security_count(0), 2);
        assert_eq!(sim.game.deck_count(0), 1);
        for viewer in 0..2 {
            let view = player_view(sim.game, viewer, &registry).expect("board query settles");
            assert_eq!(view.players[0].security_count, 2);
            assert_eq!(view.players[0].security_faceup.len(), 1);
            assert_eq!(view.players[0].security_faceup[0].card, "PUBLIC");
            assert_eq!(view.players[0].security_faceup[0].from_top, 1);
            assert!(view.players[0].security_full.is_none());
        }
        assert!(
            sim.events.iter().all(|event| matches!(event, ClientEvent::CardsInspected { cards, .. } if cards.iter().all(Option::is_none))),
            "inspection records only a count publicly, without revealing or moving cards"
        );
        assert!(sim.owned_revealed_card(batch, 0).is_none());
        sim.finish_owned_deck_reveal(batch, Zone::Trash);
        assert_eq!(sim.game.security_count(0), 2);
        let restored: Game =
            serde_json::from_str(&serde_json::to_string(sim.game).unwrap()).unwrap();
        assert!(sim.game.board_eq(&restored));
        *sim.game = restored;
        assert!(sim.finish_security_inspection(batch, false));
        assert_eq!(sim.game.players[0].security[0].card, "PUBLIC");
        assert!(sim.game.players[0].security[0].faceup);
        assert_eq!(sim.game.players[0].security[1].card, "PRIVATE");
        assert!(!sim.game.players[0].security[1].faceup);
        assert!(sim.game.owned_reveals.is_empty());
        let later = sim.begin_security_inspection(0).unwrap();
        assert!(!sim.finish_security_inspection(batch, true));
        assert_eq!(sim.game.security_count(0), 2);
        assert!(sim.finish_security_inspection(later, true));
        assert!(sim.game.players[0].security.iter().all(|card| !card.faceup));
    }

    #[test]
    fn inspected_security_foreign_addition_keeps_source_and_empty_inspection_does_not_lock() {
        let registry = Registry::new(vec![]);
        for empty in [false, true] {
            let mut game = Game::new();
            if !empty {
                game.players[0].security.push(SecCard::down("S".into()));
            }
            game.players[0].hand.push("H".into());
            game.players[0].deck.push("D".into());
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let outer = site(&mut sim);
            let batch = sim
                .apply_in_run(&outer, |sim| sim.begin_security_inspection(0))
                .unwrap();
            let child = site(&mut sim);
            let report = sim
                .apply_in_run(&child, |sim| {
                    sim.apply_sequence(
                        vec![crate::OpData::PlaceHandCardOnSecurityTopFacedown {
                            player: 0,
                            index: 0,
                            bottom: true,
                            face_up: false,
                        }],
                        None,
                        0,
                        0,
                    )
                })
                .unwrap();
            assert_eq!(report.took_effect(0), empty);
            assert_eq!(sim.game.players[0].hand.is_empty(), empty);
            if !empty {
                let same = sim
                    .apply_in_run(&outer, |sim| {
                        sim.apply_sequence(
                            vec![crate::OpData::ToSecurityFromDeck { player: 0, n: 1 }],
                            None,
                            0,
                            0,
                        )
                    })
                    .unwrap();
                assert!(same.took_effect(0));
                assert_eq!(sim.game.security_count(0), 2);
                let foreign = sim
                    .apply_in_run(&child, |sim| {
                        sim.apply_sequence(
                            vec![crate::OpData::PlaceHandCardOnSecurityTopFacedown {
                                player: 0,
                                index: 0,
                                bottom: true,
                                face_up: false,
                            }],
                            None,
                            0,
                            0,
                        )
                    })
                    .unwrap();
                assert!(
                    foreign.took_effect(0),
                    "a new uninspected card ends the whole-area insertion lock"
                );
            }
            assert!(sim.finish_security_inspection(batch, true));
            assert!(sim.game.players[0].hand.is_empty());
            assert_eq!(sim.game.security_count(0), if empty { 1 } else { 3 });
            assert!(sim.game.players[0].trash.is_empty());
        }
    }

    #[test]
    fn owned_reveal_slots_counts_and_nested_batches_roundtrip() {
        let registry = Registry::new(vec![]);
        let mut game = Game::new();
        game.players[0].deck = vec!["A".into(), "A".into(), "B".into()];
        game.players[1].deck = vec!["C".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let outer = site(&mut sim);
        let batch = sim
            .apply_in_run(&outer, |sim| sim.begin_owned_deck_reveal(0, 3))
            .unwrap();
        assert_eq!(sim.game.deck_count(0), 3);
        assert!(sim.game.players[0].deck.is_empty());
        assert_eq!(
            player_view(sim.game, 1, &registry)
                .expect("board query settles")
                .players[0]
                .deck_count,
            3
        );
        assert_eq!(
            sim.take_owned_revealed_card(batch, 1)
                .as_ref()
                .map(|card| card.as_str()),
            Some("A")
        );
        assert_eq!(sim.game.deck_count(0), 2);
        assert!(sim.owned_revealed_card(batch, 1).is_none());
        assert_eq!(
            sim.owned_revealed_card(batch, 2).map(|card| card.as_str()),
            Some("A")
        );
        let child = site(&mut sim);
        let nested = sim
            .apply_in_run(&child, |sim| sim.begin_owned_deck_reveal(1, 1))
            .unwrap();
        let json = serde_json::to_string(sim.game).unwrap();
        let restored: Game = serde_json::from_str(&json).unwrap();
        assert!(sim.game.board_eq(&restored));
        *sim.game = restored;
        sim.finish_owned_deck_reveal(nested, Zone::Trash);
        assert_eq!(
            sim.owned_revealed_card(batch, 0).map(|card| card.as_str()),
            Some("B")
        );
        sim.finish_owned_deck_reveal(batch, Zone::DeckBottom);
        assert_eq!(sim.game.players[0].deck, ["B", "A"]);
        assert_eq!(sim.game.players[1].trash, ["C"]);
        assert!(sim.game.owned_reveals.is_empty());
    }

    #[test]
    fn owned_reveal_finished_handle_cannot_read_or_trash_a_later_batch() {
        let registry = Registry::new(vec![]);
        for keep_outer in [false, true] {
            let mut game = Game::new();
            game.players[0].deck = vec!["B".into(), "A".into()];
            game.players[1].deck = vec!["OUTER".into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let outer = if keep_outer {
                Some(sim.begin_owned_deck_reveal(1, 1).unwrap())
            } else {
                None
            };
            let a = sim.begin_owned_deck_reveal(0, 1).unwrap();
            sim.finish_owned_deck_reveal(a, Zone::Trash);
            let b = sim.begin_owned_deck_reveal(0, 1).unwrap();
            assert_ne!(a, b);
            let restored: Game =
                serde_json::from_str(&serde_json::to_string(sim.game).unwrap()).unwrap();
            assert!(sim.game.board_eq(&restored));
            *sim.game = restored;
            assert!(sim.owned_revealed_card(a, 0).is_none());
            assert!(
                crate::internals::revealed::owned_revealed_cards(
                    sim.game,
                    &registry,
                    RevealBatch::new(a)
                )
                .is_empty()
            );
            let result = sim
                .apply_sequence(
                    vec![crate::OpData::TrashRevealed {
                        batch: RevealBatch::new(a),
                    }],
                    None,
                    0,
                    0,
                )
                .unwrap();
            assert!(!result.took_effect(0));
            assert_eq!(
                sim.owned_revealed_card(b, 0).map(|card| card.as_str()),
                Some("B")
            );
            assert_eq!(sim.game.players[0].trash, ["A"]);
            sim.finish_owned_deck_reveal(b, Zone::DeckBottom);
            if let Some(outer) = outer {
                assert_eq!(
                    sim.owned_revealed_card(outer, 0).map(|card| card.as_str()),
                    Some("OUTER")
                );
                sim.finish_owned_deck_reveal(outer, Zone::DeckBottom);
            }
            assert!(
                sim.game.owned_reveals.is_empty(),
                "completed intervals release storage"
            );
            assert_eq!(sim.game.players[0].deck, ["B"]);
        }
    }

    #[test]
    fn owned_reveal_exhausted_handle_does_not_move_or_disclose_cards() {
        let registry = Registry::new(vec![]);
        let mut game = Game::new();
        game.owned_reveal_base = usize::MAX;
        game.players[0].deck.push("A".into());
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let applied = sim
            .apply_sequence(
                vec![crate::OpData::BeginReveal { player: 0, n: 1 }],
                None,
                0,
                0,
            )
            .unwrap();
        assert!(applied.reveal_batch(0).is_none());
        assert!(!applied.took_effect(0));
        assert_eq!(sim.game.players[0].deck, ["A"]);
        assert!(sim.game.owned_reveals.is_empty());
        assert!(
            !sim.events
                .iter()
                .any(|event| matches!(event, ClientEvent::Revealed { .. }))
        );
    }

    #[test]
    fn owned_reveal_allocator_only_change_does_not_repeat_zero_dp_rule_check() {
        static SHIELD: CardDef = CardDef {
            number: "T-EMPTY-REVEAL-SHIELD",
            name: "Empty reveal shield",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(0),
            effects: &[Effect::new(
                When::WouldLeave,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::BeginReveal {
                                player: ctx.controller,
                                n: 0,
                            }],
                            |_, applied| {
                                let Some(batch) = applied.reveal_batch(0) else {
                                    return Ok(crate::OutcomeData::Nothing);
                                };
                                Ok(crate::OutcomeData::then_sequence(
                                    vec![crate::OpData::ReturnRevealed {
                                        batch,
                                        to_top_offsets: vec![],
                                    }],
                                    |_, _| {
                                        Ok(crate::OutcomeData::Prevent(
                                            crate::PendingReplacementData {
                                                cost_sequence: vec![],
                                                replace: crate::ReplaceData::PreventLeave,
                                            },
                                        ))
                                    },
                                ))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SHIELD]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![SHIELD.number.into()]));
        game.ensure_card_ids();
        let before = game.clone();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        assert!(!sim.rule_check_step().unwrap());
        assert_eq!(
            sim.game.owned_reveal_base, 1,
            "the shield actually finished a batch"
        );
        assert!(
            before.board_eq(sim.game),
            "allocator progress is not board progress"
        );
        assert_ne!(
            serde_json::to_value(&before).unwrap(),
            serde_json::to_value(&*sim.game).unwrap()
        );
        sim.settle().unwrap();
        assert_eq!(
            sim.game.owned_reveal_base, 2,
            "one sweep, no repeated no-progress checks"
        );
        assert_eq!(sim.game.players[0].battle.len(), 1);
        assert!(sim.game.owned_reveals.is_empty());
        let batch = sim.begin_owned_deck_reveal(0, 0).unwrap();
        assert!(
            !before.board_eq(sim.game),
            "live batch state still participates in equality"
        );
        sim.finish_owned_deck_reveal(batch, Zone::DeckBottom);
        assert!(before.board_eq(sim.game));
    }

    #[test]
    fn owned_reveal_moves_report_actual_counts_and_preserve_blocked_slots() {
        static OBSERVER: CardDef = CardDef {
            number: "T-OWNED-ADD-OBSERVER",
            name: "Owned add observer",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            effects: &[
                Effect::new(
                    When::CardAddedToHand,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| Ok(crate::OutcomeData::Nothing),
                    },
                ),
                Effect::new(
                    When::CardAddedToSecurity,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| Ok(crate::OutcomeData::Nothing),
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&OBSERVER]);
        for security in [false, true] {
            for available in 0..=2 {
                for locked in [false, true] {
                    let mut game = Game::new();
                    game.players[0].deck = (0..available)
                        .map(|i| format!("R{i}"))
                        .map(Into::into)
                        .collect();
                    game.players[0]
                        .battle
                        .push(Instance::new(1, vec![OBSERVER.number.into()]));
                    if locked {
                        game.no_effect_security_adds_for = Some(0);
                    }
                    let answers = [Answer::Indices(vec![0, 1])];
                    let mut sim = Sim::new(&mut game, &registry, &answers);
                    let handle = sim.begin_owned_deck_reveal(0, 2).unwrap();
                    let batch = RevealBatch::new(handle);
                    let offsets = vec![DeckOffset(0), DeckOffset(1), DeckOffset(1)];
                    let op = if security {
                        crate::OpData::PlaceRevealedOnSecurity { batch, offsets }
                    } else {
                        crate::OpData::AddRevealedToHand { batch, offsets }
                    };
                    let applied = sim.apply_sequence(vec![op], None, 0, 0).unwrap();
                    let actual = if security && locked { 0 } else { available };
                    assert_eq!(applied.count(0), actual);
                    assert_eq!(applied.cost_paid(), actual == 2);
                    assert_eq!(
                        sim.game.players[0].hand.len(),
                        if security { 0 } else { actual }
                    );
                    assert_eq!(
                        sim.game.players[0].security.len(),
                        if security { actual } else { 0 }
                    );
                    assert!(sim.game.players[0].security.iter().all(|card| !card.faceup));
                    assert_eq!(
                        sim.game.pending.len(),
                        usize::from(actual > 0),
                        "one actual addition batch, never one trigger per card or an empty trigger"
                    );
                    if let Some(pending) = sim.game.pending.first() {
                        assert!(
                            matches!(&pending.event,
                            crate::LiveEvent::CardAddedToHand { count, .. } if *count == actual)
                                || matches!(pending.event.security_added_to(0), Some(SecurityAdd::FaceDown { count }) if *count == actual)
                        );
                    }
                    sim.finish_owned_deck_reveal(handle, Zone::Trash);
                    assert_eq!(sim.game.players[0].trash.len(), available - actual);
                    assert!(sim.game.owned_reveals.is_empty());
                }
            }
        }
    }

    #[test]
    fn owned_reveal_move_partial_cost_blocks_paid_but_then_continues() {
        let registry = Registry::new(vec![]);
        for paid in [false, true] {
            let mut game = Game::new();
            game.players[0].deck.push("R".into());
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let run = site(&mut sim);
            let handle = sim.begin_owned_deck_reveal(0, 1).unwrap();
            let ops = vec![crate::OpData::AddRevealedToHand {
                batch: RevealBatch::new(handle),
                offsets: vec![DeckOffset(0), DeckOffset(99)],
            }];
            let then = |_: &Ctx, applied: &Applied| {
                assert_eq!(applied.count(0), 1);
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    },
                ]))
            };
            let outcome = if paid {
                crate::OutcomeData::paid_sequence(ops, then)
            } else {
                crate::OutcomeData::then_sequence(ops, then)
            };
            sim.resolve_and_apply(outcome, &run, |sim, ops| {
                sim.apply_sequence(ops, None, 0, 0)
            })
            .unwrap();
            assert_eq!(sim.game.players[0].hand, ["R"]);
            assert_eq!(sim.game.memory, i32::from(!paid));
            sim.finish_owned_deck_reveal(handle, Zone::DeckBottom);
        }
    }

    #[test]
    fn selected_owned_routes_preserve_holes_and_report_partial_payment() {
        static CARD: CardDef = CardDef {
            number: "T-OWNED-UNDER",
            name: "Owned host",
            card_type: CardType::Digimon,
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        for under in [false, true] {
            for paid in [false, true] {
                let mut game = Game::new();
                game.players[0].deck = vec![CARD.number.into(); 3];
                game.players[0]
                    .battle
                    .push(Instance::new(1, vec![CARD.number.into()]));
                let answers = [Answer::Indices(vec![0, 1])];
                let mut sim = Sim::new(&mut game, &registry, &answers);
                let run = site(&mut sim);
                let handle = sim.begin_owned_deck_reveal(0, 3).unwrap();
                let batch = RevealBatch::new(handle);
                sim.apply_sequence(
                    vec![crate::OpData::AddRevealedToHand {
                        batch,
                        offsets: vec![DeckOffset(1)],
                    }],
                    None,
                    0,
                    0,
                )
                .unwrap();
                // The middle slot is gone; serialize before addressing the original outer slots.
                *sim.game =
                    serde_json::from_str(&serde_json::to_string(sim.game).unwrap()).unwrap();
                let offsets = vec![DeckOffset(0), DeckOffset(1), DeckOffset(2)];
                let op = if under {
                    crate::OpData::PlaceRevealedUnder {
                        batch,
                        offsets,
                        host: 1,
                        below_top: false,
                    }
                } else {
                    crate::OpData::TrashSelectedRevealed { batch, offsets }
                };
                let tail = |_: &Ctx, applied: &Applied| {
                    assert_eq!(applied.count(0), 2);
                    assert!(!applied.cost_paid());
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ]))
                };
                let outcome = if paid {
                    crate::OutcomeData::paid_sequence(vec![op], tail)
                } else {
                    crate::OutcomeData::then_sequence(vec![op], tail)
                };
                sim.resolve_and_apply(outcome, &run, |sim, ops| {
                    sim.apply_sequence(ops, None, 0, 0)
                })
                .unwrap();
                assert_eq!(sim.game.memory, i32::from(!paid));
                assert_eq!(sim.game.players[0].hand, [CARD.number]);
                assert_eq!(sim.game.players[0].trash.len(), if under { 0 } else { 2 });
                assert_eq!(
                    sim.game.players[0].battle[0].stack().len(),
                    if under { 3 } else { 1 }
                );
                assert_eq!(
                    sim.events
                        .iter()
                        .filter(|e| matches!(e, ClientEvent::DigivolutionAdded { .. }))
                        .count(),
                    if under { 2 } else { 0 }
                );
                sim.finish_owned_deck_reveal(handle, Zone::DeckBottom);
                assert!(sim.game.players[0].deck.is_empty());
            }
        }
    }

    #[test]
    fn owned_under_invalid_host_keeps_slots_for_rest_and_stale_handle_cannot_take_new_cards() {
        static CARD: CardDef = CardDef {
            number: "T-OWNED-UNDER-HOST",
            name: "Owned host",
            card_type: CardType::Digimon,
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        for host in [99, 2] {
            let mut game = Game::new();
            game.players[0].deck = vec![CARD.number.into(); 2];
            game.players[0]
                .battle
                .push(Instance::new(1, vec![CARD.number.into()]));
            game.players[1]
                .battle
                .push(Instance::new(2, vec![CARD.number.into()]));
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let handle = sim.begin_owned_deck_reveal(0, 1).unwrap();
            let old = RevealBatch::new(handle);
            let applied = sim
                .apply_sequence(
                    vec![crate::OpData::PlaceRevealedUnder {
                        batch: old,
                        offsets: vec![DeckOffset(0)],
                        host,
                        below_top: false,
                    }],
                    None,
                    0,
                    0,
                )
                .unwrap();
            assert_eq!(applied.count(0), 0);
            assert!(sim.owned_revealed_card(handle, 0).is_some());
            sim.finish_owned_deck_reveal(handle, Zone::Trash);
            let new = sim.begin_owned_deck_reveal(0, 1).unwrap();
            for op in [
                crate::OpData::TrashSelectedRevealed {
                    batch: old,
                    offsets: vec![DeckOffset(0)],
                },
                crate::OpData::PlaceRevealedUnder {
                    batch: old,
                    offsets: vec![DeckOffset(0)],
                    host: 1,
                    below_top: false,
                },
            ] {
                assert!(
                    !sim.apply_sequence(vec![op], None, 0, 0)
                        .unwrap()
                        .cost_paid()
                );
                assert!(sim.owned_revealed_card(new, 0).is_some());
            }
            sim.finish_owned_deck_reveal(new, Zone::DeckBottom);
            assert_eq!(sim.game.players[0].trash, [CARD.number]);
            assert_eq!(sim.game.players[0].deck, [CARD.number]);
            assert_eq!(sim.game.players[0].battle[0].stack(), [CARD.number]);
        }
    }

    #[test]
    fn owned_batch_stays_outside_drawable_deck_through_synchronous_would() {
        static PUBLIC: CardDef = CardDef {
            number: "T-HELD-PUBLIC",
            name: "Public",
            ..CardDef::EMPTY
        };
        static UNREVEALED: CardDef = CardDef {
            number: "T-HELD-UNREVEALED",
            name: "Unrevealed",
            ..CardDef::EMPTY
        };
        static VICTIM: CardDef = CardDef {
            number: "T-HELD-VICTIM",
            name: "Victim",
            card_type: CardType::Digimon,
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            effects: &[Effect::new(
                When::WouldBeDeletedSelf,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&PUBLIC, &UNREVEALED, &VICTIM]);
        let mut game = Game::new();
        game.players[0].deck = vec![
            UNREVEALED.number.into(),
            PUBLIC.number.into(),
            PUBLIC.number.into(),
            PUBLIC.number.into(),
        ];
        game.players[0]
            .battle
            .push(Instance::new(1, vec![VICTIM.number.into()]));
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let run = site(&mut sim);
        let handle = sim
            .apply_in_run(&run, |sim| sim.begin_owned_deck_reveal(0, 3))
            .unwrap();
        let batch = RevealBatch::new(handle);
        let result = sim
            .apply_in_run(&run, |sim| {
                sim.apply_sequence(vec![crate::OpData::Delete { iid: 1 }], None, 0, 0)
            })
            .unwrap();
        assert_eq!(result.deleted_count(), 1);
        assert_eq!(sim.game.players[0].hand, [UNREVEALED.number]);
        assert!(sim.game.players[0].deck.is_empty());
        assert_eq!(
            sim.game
                .owned_reveal(handle)
                .unwrap()
                .slots
                .iter()
                .flatten()
                .count(),
            3
        );
        let result = sim
            .apply_sequence(vec![crate::OpData::TrashRevealed { batch }], None, 0, 0)
            .unwrap();
        assert_eq!(result.count(0), 3);
        assert_eq!(
            sim.game.players[0]
                .trash
                .iter()
                .filter(|c| *c == PUBLIC.number)
                .count(),
            3
        );
        assert!(sim.game.owned_reveals.is_empty());
    }

    #[test]
    fn owned_reveal_all_seven_foreign_insertions_leave_sources_intact() {
        let registry = Registry::new(vec![]);
        let ops = [
            crate::OpData::ReturnHandToDeckTop {
                player: 0,
                index: 0,
            },
            crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                order: PlacementOrder::Choose,
                selections: vec![(0, vec![0])],
                bottom: false,
            }),
            crate::OpData::PlaceCardsOnDeckBottom {
                order: PlacementOrder::Choose,
                player: 0,
                cards: vec![(Zone::Hand, 0)],
            },
            crate::OpData::BlindReturnOpponentHandToDeckBottom {
                chooser: 1,
                keep: 0,
            },
            crate::OpData::ReturnToDeckBottom { iid: 1, top: false },
            crate::OpData::ReturnDigivolutionCardToHand {
                card: crate::SelectedUnderCardData::test_selected(1, 0),
                to_deck_bottom: true,
            },
            crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                order: PlacementOrder::Choose,
                host: 1,
                cards: crate::UnderCardSetData::Chosen(
                    vec![0]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(1, position))
                        .collect(),
                ),
            },
        ];
        for (index, op) in ops.into_iter().enumerate() {
            let mut game = Game::new();
            game.players[0].deck = vec!["R".into()];
            game.players[0].hand = vec!["H".into()];
            game.players[0].trash = vec!["T".into()];
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["U".into(), "D".into()]));
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let outer = site(&mut sim);
            sim.apply_in_run(&outer, |sim| sim.begin_owned_deck_reveal(0, 1))
                .unwrap();
            let before = sim.game.clone();
            let child = site(&mut sim);
            let report = sim
                .apply_in_run(&child, |sim| {
                    sim.apply_sequence(vec![op], None, if index == 3 { 1 } else { 0 }, 0)
                })
                .unwrap();
            assert!(!report.cost_paid(), "insertion {index}");
            assert_eq!(report.count(0), 0, "insertion {index}");
            assert!(
                sim.game.board_eq(&before),
                "insertion {index} consumed its source"
            );
            assert_eq!(sim.applying_read_root, None);
        }
    }

    #[test]
    fn owned_reveal_same_root_then_can_insert_but_foreign_and_unknown_cannot() {
        let registry = Registry::new(vec![]);
        let mut game = Game::new();
        game.players[0].deck = vec!["R".into()];
        game.players[0].hand = vec!["H".into()];
        game.players[0].trash = vec!["T".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let outer = site(&mut sim);
        let batch = sim
            .apply_in_run(&outer, |sim| sim.begin_owned_deck_reveal(0, 1))
            .unwrap();
        assert!(!sim.op_return_hand_to_deck_top(0, 0));
        sim.resolve_and_apply(
            crate::OutcomeData::then_sequence(
                vec![crate::OpData::ReturnHandToDeckTop {
                    player: 0,
                    index: 0,
                }],
                |_, applied| {
                    assert!(applied.cost_paid());
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck {
                            order: PlacementOrder::Choose,
                            selections: vec![(0, vec![0])],
                            bottom: false,
                        }),
                    ]))
                },
            ),
            &outer,
            |sim, ops| sim.apply_sequence(ops, None, 0, 0),
        )
        .unwrap();
        assert_eq!(sim.game.players[0].deck, ["H", "T"]);
        sim.finish_owned_deck_reveal(batch, Zone::DeckBottom);
        assert_eq!(sim.game.players[0].deck, ["R", "H", "T"]);
        assert!(sim.game.owned_reveals.is_empty());
    }
    #[test]
    fn owned_reveal_empty_or_fully_routed_batch_does_not_lock_insertion() {
        let registry = Registry::new(vec![]);
        for initially_empty in [false, true] {
            let mut game = Game::new();
            if !initially_empty {
                game.players[0].deck.push("R".into());
            }
            game.players[0].hand.push("H".into());
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let outer = site(&mut sim);
            let batch = sim
                .apply_in_run(&outer, |sim| sim.begin_owned_deck_reveal(0, 3))
                .unwrap();
            if !initially_empty {
                let card = sim.take_owned_revealed_card(batch, 0).unwrap();
                sim.game.players[0].trash.push(card);
            }
            let child = site(&mut sim);
            assert!(
                sim.apply_in_run(&child, |sim| Ok(sim.op_return_hand_to_deck_top(0, 0)))
                    .unwrap()
            );
            assert_eq!(sim.game.players[0].deck, ["H"]);
            sim.finish_owned_deck_reveal(batch, Zone::DeckBottom);
            assert!(sim.game.owned_reveals.is_empty());
        }
    }
    static CHILD_QUESTION: PromptRef =
        PromptRef::new("Child gain?", "子効果？", "子效果？", "子效果？");
    static CHILD: CardDef = CardDef {
        number: "T-OWNED-CHILD",
        name: "Owned child",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        effects: &[
            Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::Simultaneous(
                            crate::SimultaneousData::ReturnTrashToDeck {
                                order: PlacementOrder::Choose,
                                selections: vec![(0, vec![0])],
                                bottom: false,
                            },
                        )],
                        |_, _| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: 0,
                                    delta: 5,
                                },
                            ]))
                        },
                    ))
                },
            }),
            Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(if ctx.choose_yesno_prompt(&CHILD_QUESTION)? {
                        crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        }])
                    } else {
                        crate::OutcomeData::Nothing
                    })
                },
            }),
        ],
        ..CardDef::EMPTY
    };
    static OUTER: CardDef = CardDef {
        number: "T-OWNED-OUTER",
        name: "Owned outer",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::BeginReveal { player: 0, n: 3 }],
                        |_, applied| {
                            let batch = applied.reveal_batch(0).unwrap();
                            Ok(crate::OutcomeData::then_sequence(
                                vec![crate::OpData::UseOptionFree {
                                    player: 0,
                                    source: crate::OptionUseSourceData::Revealed {
                                        batch: batch.clone(),
                                        offset: DeckOffset(1),
                                    },
                                    payment: Payment::WithoutPaying,
                                    used_to_security: false,
                                    waive_color: false,
                                }],
                                move |_, applied| {
                                    assert!(applied.took_effect(0));
                                    assert_eq!(
                                        applied.reports().len(),
                                        1,
                                        "child reports stay in their batch"
                                    );
                                    Ok(crate::OutcomeData::then_sequence(
                                        vec![crate::OpData::ReturnHandToDeckTop {
                                            player: 0,
                                            index: 0,
                                        }],
                                        move |_, applied| {
                                            assert!(
                                                applied.cost_paid(),
                                                "the outer Then retains its root"
                                            );
                                            Ok(crate::OutcomeData::Sequence(vec![
                                                crate::OpData::ReturnRevealed {
                                                    batch,
                                                    to_top_offsets: vec![],
                                                },
                                            ]))
                                        },
                                    ))
                                },
                            ))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn owned_nested_option_paid_block_then_restore_invalid_and_last_no() {
        // Synthetic engine fixture, not a claim about any printed card's ruling.
        let registry = Registry::new(vec![&OUTER, &CHILD]);
        for answer in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 2;
            game.players[0]
                .battle
                .push(Instance::new(1, vec![OUTER.number.into()]));
            game.players[0].deck = vec!["B".into(), CHILD.number.into(), "A".into()];
            game.players[0].hand = vec!["H".into()];
            game.players[0].trash = vec!["X".into()];
            let mut engine = Engine::new(game, &registry);
            let action = Action::ActivateMain { iid: 1 };
            assert!(
                legal_actions(engine.committed(), &registry)
                    .expect("board query settles")
                    .contains(&action)
            );
            assert_eq!(engine.act(action), StepResult::AwaitDecision);
            assert_eq!(engine.decision().unwrap().kind, DecisionKind::YesNo);
            assert_eq!(
                engine.game().memory,
                2,
                "the child's unpaid +5 cannot happen"
            );
            // §9-1-5: the first Main already resolved before the second Main asks.
            assert_eq!(engine.game().players[0].trash, ["X", CHILD.number]);
            assert_eq!(engine.game().deck_count(0), 2);
            assert!(engine.game().players[0].deck.is_empty());
            let before = serde_json::to_string(engine.game()).unwrap();
            let snapshot = serde_json::to_string(&engine.snapshot()).unwrap();
            assert_eq!(
                engine.answer_choice(Answer::Number(999)),
                StepResult::AwaitDecision
            );
            assert_eq!(serde_json::to_string(engine.game()).unwrap(), before);
            let mut restored = Engine::restore(serde_json::from_str(&snapshot).unwrap(), &registry);
            assert_eq!(
                crate::cards::common::resume_with_reveal_order(&mut engine, Answer::Bool(answer)),
                StepResult::Idle
            );
            assert_eq!(
                crate::cards::common::resume_with_reveal_order(&mut restored, Answer::Bool(answer)),
                StepResult::Idle
            );
            assert!(engine.committed().board_eq(restored.committed()));
            assert_eq!(engine.events(), restored.events());
            assert_eq!(engine.committed().players[0].deck, ["B", "A", "H"]);
            assert_eq!(engine.committed().players[0].trash, ["X", CHILD.number]);
            assert_eq!(engine.committed().memory, 2 + i32::from(answer));
            assert!(engine.committed().owned_reveals.is_empty());
        }
    }

    static MARKER: CardDef = CardDef {
        number: "T-OWNED-MARKER",
        name: "Owned marker",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::then_sequence(
                    vec![
                        crate::OpData::Draw { player: 0, n: 1 },
                        crate::OpData::PlaceThisOptionInBattle,
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                    ],
                    |ctx, applied| {
                        assert_eq!(applied.reports().len(), 3);
                        assert!(!applied.took_effect(0), "empty draw remains report zero");
                        let iid = applied.played()[0].clone();
                        assert!(
                            ctx.game.instance(&iid).is_some(),
                            "marker already landed before Then"
                        );
                        assert!(matches!(
                            applied.reports()[1],
                            crate::OpReportData::Played(_)
                        ));
                        assert!(applied.took_effect(2));
                        Ok(if ctx.choose_yesno_prompt(&CHILD_QUESTION)? {
                            crate::OutcomeData::then_sequence(
                                vec![crate::OpData::PlaceThisCardFaceUpOnSecurity],
                                |_, applied| {
                                    assert!(
                                        !applied.took_effect(0),
                                        "a second marker cannot clone a used card"
                                    );
                                    Ok(crate::OutcomeData::Nothing)
                                },
                            )
                        } else {
                            crate::OutcomeData::Nothing
                        })
                    },
                ))
            },
        })],
        ..CardDef::EMPTY
    };

    #[test]
    fn owned_option_marker_has_actual_landing_and_original_report_index() {
        let registry = Registry::new(vec![&OUTER, &MARKER]);
        for answer in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 2;
            game.next_iid = 10;
            game.players[0]
                .battle
                .push(Instance::new(1, vec![OUTER.number.into()]));
            game.players[0].hand.push(MARKER.number.into());
            let mut engine = Engine::new(game, &registry);
            let action = Action::UseOption {
                player: 0,
                hand_idx: 0,
            };
            assert!(
                legal_actions(engine.committed(), &registry)
                    .expect("board query settles")
                    .contains(&action)
            );
            assert_eq!(engine.act(action), StepResult::AwaitDecision);
            assert_eq!(engine.game().players[0].battle.len(), 2);
            let snapshot = serde_json::to_string(&engine.snapshot()).unwrap();
            let mut restored = Engine::restore(serde_json::from_str(&snapshot).unwrap(), &registry);
            assert_eq!(engine.answer_choice(Answer::Bool(answer)), StepResult::Idle);
            assert_eq!(
                restored.answer_choice(Answer::Bool(answer)),
                StepResult::Idle
            );
            assert!(engine.committed().board_eq(restored.committed()));
            assert_eq!(engine.events(), restored.events());
            assert_eq!(engine.committed().players[0].battle.len(), 2);
            assert!(engine.committed().players[0].security.is_empty());
            assert!(engine.committed().players[0].trash.is_empty());
            assert_eq!(engine.committed().memory, 3);
        }
    }
    /// A− inference from §15-15-3-3/-4; synthetic state transition, not a printed-card counterexample.
    #[test]
    fn owned_partial_reveal_becomes_all_after_unrevealed_draw() {
        let registry = Registry::new(vec![]);
        let mut game = Game::new();
        game.players[0].deck = (["U", "C", "B", "A"].map(String::from).to_vec())
            .into_iter()
            .map(Into::into)
            .collect();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let outer = site(&mut sim);
        let batch = sim
            .apply_in_run(&outer, |sim| sim.begin_owned_deck_reveal(0, 3))
            .unwrap();
        assert!(
            sim.deck_accepts_insertion(0),
            "an unrevealed card still exists"
        );
        assert!(
            sim.apply_sequence(vec![crate::OpData::Draw { player: 0, n: 1 }], None, 0, 0)
                .unwrap()
                .cost_paid()
        );
        assert_eq!(sim.game.players[0].hand, ["U"]);
        let child = site(&mut sim);
        let report = sim
            .apply_in_run(&child, |sim| {
                sim.apply_sequence(
                    vec![crate::OpData::ReturnHandToDeckTop {
                        player: 0,
                        index: 0,
                    }],
                    None,
                    0,
                    0,
                )
            })
            .unwrap();
        assert!(!report.cost_paid());
        assert_eq!(report.count(0), 0);
        assert_eq!(sim.game.players[0].hand, ["U"]);
        sim.finish_owned_deck_reveal(batch, Zone::DeckBottom);
    }

    /// The converse A− boundary: a same-root insertion makes the area no longer all revealed.
    #[test]
    fn owned_same_root_add_reopens_deck_to_foreign_insertion() {
        let registry = Registry::new(vec![]);
        let mut game = Game::new();
        game.players[0].deck.push("A".into());
        game.players[0].hand.push("U".into());
        game.players[0].trash.push("X".into());
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let outer = site(&mut sim);
        let batch = sim
            .apply_in_run(&outer, |sim| sim.begin_owned_deck_reveal(0, 1))
            .unwrap();
        assert!(!sim.deck_accepts_insertion(0));
        assert!(
            sim.apply_in_run(&outer, |sim| Ok(sim.op_return_hand_to_deck_top(0, 0)))
                .unwrap()
        );
        let child = site(&mut sim);
        assert!(
            sim.apply_in_run(&child, |sim| sim.apply_sequence(
                vec![crate::OpData::Simultaneous(
                    crate::SimultaneousData::ReturnTrashToDeck {
                        order: PlacementOrder::Choose,
                        selections: vec![(0, vec![0])],
                        bottom: false
                    }
                )],
                None,
                0,
                0
            ))
            .unwrap()
            .cost_paid()
        );
        assert_eq!(sim.game.players[0].deck, ["U", "X"]);
        assert!(sim.game.players[0].trash.is_empty());
        sim.finish_owned_deck_reveal(batch, Zone::DeckBottom);
        assert_eq!(sim.game.players[0].deck, ["A", "U", "X"]);
    }

    #[test]
    fn owned_reveal_would_prevent_cost_has_foreign_root() {
        static PROTECTED: CardDef = CardDef {
            number: "T-OWNED-PREVENT",
            name: "Owned prevent",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            effects: &[Effect::new(
                When::WouldLeave,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::ReturnHandToDeckTop {
                                player: 0,
                                index: 0,
                            }],
                            replace: crate::ReplaceData::PreventLeave,
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&PROTECTED]);
        let mut game = Game::new();
        game.players[0].deck.push("R".into());
        game.players[0].hand.push("H".into());
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["T-OWNED-PREVENT".into()]));
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let outer = site(&mut sim);
        let batch = sim
            .apply_in_run(&outer, |sim| sim.begin_owned_deck_reveal(0, 1))
            .unwrap();
        let applied = sim
            .apply_in_run(&outer, |sim| {
                sim.apply_sequence(vec![crate::OpData::Delete { iid: 1 }], None, 1, 0)
            })
            .unwrap();
        assert!(
            applied.deleted(1),
            "another effect's unpaid prevent cannot stop deletion"
        );
        assert_eq!(sim.game.players[0].hand, ["H"]);
        assert!(sim.game.players[0].deck.is_empty());
        assert!(sim.game.players[0].battle.is_empty());
        assert_eq!(sim.applying_read_root, None);
        assert!(
            sim.apply_in_run(&outer, |sim| Ok(sim.op_return_hand_to_deck_top(0, 0)))
                .unwrap(),
            "the responder restores the parent root"
        );
        sim.finish_owned_deck_reveal(batch, Zone::DeckBottom);
    }
    #[test]
    fn revealed_digivolve_runs_field_would_and_keeps_failed_card_owned() {
        const BASE: CardDef = CardDef {
            number: "T-OWNED-BASE",
            name: "Owned base",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-OWNED-INTO",
            name: "Owned into",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 3,
                traits: &[],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            }],
            effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 7,
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let runs: [fn(&crate::ActivationCtx) -> RunResult; 3] = [
            |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    },
                ]))
            },
            |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
            |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    },
                ]))
            },
        ];
        for (mode, run) in runs.into_iter().enumerate() {
            let effects = Box::leak(Box::new([Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run,
                },
            )]));
            let base = Box::leak(Box::new(CardDef { effects, ..BASE }));
            let registry = Registry::new(vec![base, &INTO]);
            let mut game = Game::new();
            game.players[0].deck.push("T-OWNED-INTO".into());
            let mut source = Instance::new(1, vec!["T-OWNED-BASE".into()]);
            if mode == 2 {
                source.buffs.push(Buff::rule(
                    BuffKind::Restrict(Restriction::Digivolve),
                    crate::DurationData::ThisTurn,
                ));
            }
            game.players[0].battle.push(source);
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let outer = site(&mut sim);
            let batch = sim
                .apply_in_run(&outer, |sim| sim.begin_owned_deck_reveal(0, 1))
                .unwrap();
            let result = sim
                .apply_in_run(&outer, |sim| {
                    sim.apply_sequence(
                        vec![crate::OpData::DigivolveRevealed {
                            batch: RevealBatch::new(batch),
                            offset: DeckOffset(0),
                            target: 1,
                        }],
                        None,
                        0,
                        0,
                    )
                })
                .unwrap();
            assert_eq!(result.took_effect(0), mode == 0);
            assert_eq!(
                sim.game.memory,
                if mode == 0 { 1 } else { 0 },
                "free digivolution still runs field Would, never hand-only effects"
            );
            assert_eq!(sim.owned_revealed_card(batch, 0).is_some(), mode != 0);
            assert!(
                !sim.game.players[0]
                    .trash
                    .iter()
                    .any(|c| c == "T-OWNED-INTO")
            );
            sim.finish_owned_deck_reveal(batch, Zone::DeckBottom);
            assert_eq!(sim.game.players[0].deck.len(), usize::from(mode != 0));
            assert_eq!(sim.game.players[0].battle.len(), usize::from(mode != 1));
        }
    }
    #[test]
    fn owned_play_uses_exact_slots_and_reports_only_actual_instances() {
        static TAMER: CardDef = CardDef {
            number: "T-58-TAMER",
            name: "Owned Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::ABSENT,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&TAMER]);
        let mut game = Game::new();
        game.next_iid = 10;
        game.players[0].deck = vec![TAMER.number.into(); 3];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let batch = RevealBatch::new(sim.begin_owned_deck_reveal(0, 3).unwrap());
        sim.apply_sequence(
            vec![crate::OpData::AddRevealedToHand {
                batch,
                offsets: vec![DeckOffset(1)],
            }],
            None,
            0,
            0,
        )
        .unwrap();
        let play = |offset| crate::OpData::PlayRevealedCard {
            batch,
            offset: DeckOffset(offset),
            trigger_on_play: true,
            enters_suspended: false,
        };
        let report = sim.apply_sequence(vec![play(2)], None, 0, 0).unwrap();
        assert_eq!(report.played(), vec![10]);
        assert!(report.cost_paid());
        assert_eq!(sim.game.players[0].hand, [TAMER.number]);
        let repeated = sim.apply_sequence(vec![play(2)], None, 0, 0).unwrap();
        assert!(repeated.played().is_empty());
        assert!(!repeated.cost_paid());
        sim.game.cant_play_tamer_by_effect = Some(0);
        let blocked = sim.apply_sequence(vec![play(0)], None, 0, 0).unwrap();
        assert!(blocked.played().is_empty());
        assert!(!blocked.cost_paid());
        assert_eq!(
            sim.owned_revealed_card(batch.0, 0)
                .map(|card| card.as_str()),
            Some(TAMER.number)
        );
        *sim.game = serde_json::from_str(&serde_json::to_string(sim.game).unwrap()).unwrap();
        sim.game.cant_play_tamer_by_effect = None;
        let report = sim.apply_sequence(vec![play(0)], None, 0, 0).unwrap();
        assert_eq!(report.played(), vec![11]);
        sim.finish_owned_deck_reveal(batch.0, Zone::DeckBottom);
        assert!(sim.game.players[0].deck.is_empty());
        assert_eq!(sim.game.players[0].battle.len(), 2);
        assert_eq!(sim.game.memory, 0, "missing cost stays without payment");
        assert!(sim.game.owned_reveals.is_empty());
    }
    fn public_security_ctx<'a>(
        game: &'a Game,
        registry: &'a Registry,
        root: Option<usize>,
    ) -> Ctx<'a> {
        Ctx::new(
            game,
            registry,
            None,
            None,
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        )
        .with_read_root(root)
    }

    #[test]
    fn public_security_top_receipt_keeps_count_order_copy_and_original_below_face() {
        let registry = Registry::new(cards::all_cards());
        for top_face_up in [false, true] {
            let mut game = Game::new();
            game.players[1].security = vec![
                SecCard::up("ST1-03".into()),
                SecCard {
                    card: "ST1-03".into(),
                    faceup: top_face_up,
                },
            ];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let outer = site(&mut sim);
            let original = sim.game.players[1].security.clone();
            let applied = sim
                .apply_in_run(&outer, |sim| {
                    sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
                })
                .unwrap();
            assert!(applied.took_effect(0));
            assert_eq!(applied.count(0), 1);
            assert!(applied.revealed_hand_card(0).is_none());
            assert!(applied.reveal_batch(0).is_none());
            let receipt = applied.revealed_security_card(0).unwrap();
            assert_eq!(sim.game.security_count(1), 2);
            assert_eq!(sim.game.players[1].security, [original[0].clone()]);
            assert!(
                sim.game.owned_public_security(receipt.0).is_some(),
                "a successful public reveal must issue a publicly readable single receipt"
            );
            let held = sim.game.owned_public_security(receipt.0).unwrap();
            assert_eq!(
                held.slots[0].as_ref().unwrap().identity,
                original[1].card.identity
            );
            let exposed = crate::internals::reference::exposed(receipt.map_references(
                &mut crate::internals::reference::ExposeReferences::new(sim.game),
            ));
            assert_eq!(
                public_security_ctx(sim.game, &registry, outer.read_root())
                    .revealed_security_card_type(&exposed),
                Some(CardType::Digimon)
            );
            for viewer in 0..2 {
                let view = player_view(sim.game, viewer, &registry).unwrap();
                assert_eq!(view.players[1].security_count, 2);
                assert_eq!(view.players[1].security_faceup.len(), 1);
                assert_eq!(view.players[1].security_faceup[0].from_top, 1);
            }
            assert!(matches!(
                sim.events.as_slice(),
                [ClientEvent::SecurityCardPubliclyRevealed { player: 1, .. }]
            ));
            let returned = sim
                .apply_in_run(&outer, |sim| {
                    sim.apply_sequence(
                        vec![Op::ReturnRevealedSecurity { card: receipt }],
                        None,
                        0,
                        0,
                    )
                })
                .unwrap();
            assert!(returned.took_effect(0));
            assert_eq!(sim.game.security_count(1), 2);
            assert_eq!(sim.game.players[1].security[0], original[0]);
            assert_eq!(
                sim.game.players[1].security[1].card.identity,
                original[1].card.identity
            );
            assert!(!sim.game.players[1].security[1].faceup);
            assert!(sim.game.owned_reveals.is_empty());
            assert!(sim.game.pending.is_empty());
            assert_eq!(
                public_security_ctx(sim.game, &registry, outer.read_root())
                    .revealed_security_card_type(&exposed),
                None
            );
            assert!(matches!(
                sim.events.last(),
                Some(ClientEvent::RevealedSecurityReturnedFaceDown { player: 1, .. })
            ));
        }
    }

    #[test]
    fn public_security_receipt_rejects_private_hand_deck_consumed_and_foreign_roots() {
        let registry = Registry::new(cards::all_cards());
        for origin in ["hand", "deck", "private", "public"] {
            let mut game = Game::new();
            game.players[0].hand = vec!["ST1-03".into()];
            game.players[0].deck = vec!["ST1-03".into()];
            game.players[0].security = vec!["ST1-03".into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let outer = site(&mut sim);
            let applied = sim
                .apply_in_run(&outer, |sim| {
                    sim.apply_sequence(
                        vec![match origin {
                            "hand" => Op::BeginHandReveal {
                                player: 0,
                                index: 0,
                            },
                            "deck" => Op::BeginReveal { player: 0, n: 1 },
                            "private" => Op::InspectSecurity { player: 0 },
                            _ => Op::BeginSecurityReveal { player: 0 },
                        }],
                        None,
                        0,
                        0,
                    )
                })
                .unwrap();
            let handle = match origin {
                "hand" => applied.revealed_hand_card(0).unwrap().0,
                "public" => applied.revealed_security_card(0).unwrap().0,
                _ => applied.reveal_batch(0).unwrap().0,
            };
            if origin == "private" {
                assert!(sim.disclose_inspected_security(handle, 0).unwrap());
            }
            let receipt = RevealedCardReceipt::new(handle);
            let exposed = crate::internals::reference::exposed(receipt.map_references(
                &mut crate::internals::reference::ExposeReferences::new(sim.game),
            ));
            let ctx = public_security_ctx(sim.game, &registry, outer.read_root());
            assert_eq!(
                ctx.revealed_security_card_type(&exposed),
                (origin == "public").then_some(CardType::Digimon),
                "{origin}"
            );
            if origin == "public" {
                assert!(ctx.runtime_revealed(RevealBatch::new(handle)).is_empty());
                assert!(
                    ctx.runtime_picked_inspected_security_card_prompt(
                        RevealBatch::new(handle),
                        &CHILD_QUESTION
                    )
                    .unwrap()
                    .is_none()
                );
                assert!(
                    !sim.apply_in_run(&outer, |sim| sim.apply_sequence(
                        vec![Op::PlaceRevealedHandOnSecurity { card: receipt }],
                        None,
                        0,
                        0
                    ))
                    .unwrap()
                    .took_effect(0)
                );
                assert!(
                    !sim.play_owned_card(
                        RevealBatch::new(handle),
                        0,
                        Payment::WithoutPaying,
                        true,
                        true,
                        false,
                        0
                    )
                    .unwrap()
                    .took()
                );
                assert!(!sim.disclose_inspected_security(handle, 0).unwrap());
                assert!(!sim.finish_security_inspection(handle, true));
                let child = site(&mut sim);
                let rejected = sim
                    .apply_in_run(&child, |sim| {
                        sim.apply_sequence(
                            vec![Op::ReturnRevealedSecurity { card: receipt }],
                            None,
                            0,
                            0,
                        )
                    })
                    .unwrap();
                assert!(!rejected.took_effect(0));
                assert!(sim.game.owned_public_security(handle).is_some());
                let restored = sim
                    .apply_in_run(&outer, |sim| {
                        sim.apply_sequence(
                            vec![Op::ReturnRevealedSecurity { card: receipt }],
                            None,
                            0,
                            0,
                        )
                    })
                    .unwrap();
                assert!(restored.took_effect(0));
                let stale = sim
                    .apply_in_run(&outer, |sim| {
                        sim.apply_sequence(
                            vec![Op::ReturnRevealedSecurity { card: receipt }],
                            None,
                            0,
                            0,
                        )
                    })
                    .unwrap();
                assert!(!stale.took_effect(0));
                let again = sim
                    .apply_in_run(&outer, |sim| {
                        sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 0 }], None, 0, 0)
                    })
                    .unwrap();
                assert_ne!(again.revealed_security_card(0).unwrap().0, handle);
                assert_eq!(
                    public_security_ctx(sim.game, &registry, outer.read_root())
                        .revealed_security_card_type(&exposed),
                    None
                );
            } else {
                let before = serde_json::to_value(&*sim.game).unwrap();
                let rejected = sim
                    .apply_in_run(&outer, |sim| {
                        sim.apply_sequence(
                            vec![Op::ReturnRevealedSecurity { card: receipt }],
                            None,
                            0,
                            0,
                        )
                    })
                    .unwrap();
                assert!(!rejected.took_effect(0));
                assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
            }
        }
    }

    #[test]
    fn public_security_type_does_not_upgrade_a_foreign_game_reference() {
        let registry = Registry::new(cards::all_cards());
        let mut game = Game::new();
        game.players[1].security = vec!["ST1-03".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let outer = site(&mut sim);
        let applied = sim
            .apply_in_run(&outer, |sim| {
                sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
            })
            .unwrap();
        let exposed = crate::internals::reference::exposed(
            applied.revealed_security_card(0).unwrap().map_references(
                &mut crate::internals::reference::ExposeReferences::new(sim.game),
            ),
        );
        let foreign = Game::new();
        let fault = std::cell::Cell::new(None);
        assert_eq!(
            public_security_ctx(&foreign, &registry, outer.read_root())
                .with_read_fault(Some(&fault))
                .revealed_security_card_type(&exposed),
            None
        );
        assert_eq!(fault.get(), Some(EngineFault::InvalidCardIdentity));
        assert!(
            sim.game
                .owned_public_security(applied.revealed_security_card(0).unwrap().0)
                .is_some()
        );
    }

    #[test]
    fn public_security_cleanup_restores_original_shape_without_claiming_printed_return() {
        let registry = Registry::new(cards::all_cards());
        let mut game = Game::new();
        game.players[1].security = vec![SecCard::up("ST1-03".into())];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let outer = site(&mut sim);
        let original = sim.game.players[1].security.clone();
        sim.apply_in_run(&outer, |sim| {
            sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
        })
        .unwrap();
        assert_eq!(sim.game.security_count(1), 1);
        assert!(sim.game.players[1].security.is_empty());
        let events = sim.events.clone();
        let child = site(&mut sim);
        sim.finish_scope(&child.scope, Ok(())).unwrap();
        assert!(sim.game.players[1].security.is_empty());
        sim.finish_scope(&outer.scope, Ok(())).unwrap();
        assert_eq!(sim.game.players[1].security, original);
        assert!(sim.game.owned_reveals.is_empty());
        assert_eq!(sim.events, events);
    }

    #[test]
    fn public_security_single_all_source_insertion_is_locked_for_other_runs_only() {
        let registry = Registry::new(cards::all_cards());
        for count in [1, 2] {
            let mut game = Game::new();
            game.players[1].security = vec!["ST1-03".into(); count];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let outer = site(&mut sim);
            sim.apply_in_run(&outer, |sim| {
                sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
            })
            .unwrap();
            assert_eq!(sim.security_accepts_insertion(1), count > 1);
            let child = site(&mut sim);
            assert_eq!(
                sim.apply_in_run(&child, |sim| Ok(sim.security_accepts_insertion(1)))
                    .unwrap(),
                count > 1
            );
            assert!(
                sim.apply_in_run(&outer, |sim| Ok(sim.security_accepts_insertion(1)))
                    .unwrap()
            );
            assert_eq!(sim.game.security_count(1), count);
        }
    }

    #[test]
    fn security_receipt_metadata_loads_old_private_saves_and_preserves_hand_wire() {
        let old = serde_json::json!({ "viewer": 0, "known": [], "faces": [], "return_at": 0 });
        let metadata: crate::state::OwnedSecurityInspection = serde_json::from_value(old).unwrap();
        assert_eq!(
            metadata.kind,
            crate::state::SecurityRevealKind::PrivateInspection
        );
        let hand = OpReport::HandRevealed(RevealedHandCard::new(7));
        assert_eq!(hand.loop_value(), serde_json::json!(["HandRevealed", 7]));
        let new = OpReport::SecurityRevealed(RevealedCardReceipt::new(8));
        assert_eq!(new.loop_value(), serde_json::json!(["SecurityRevealed", 8]));
    }
    // Shared mechanism fixtures intentionally add a decision/terminal before printed routing.
    static SECURITY_PAUSE_HOST: CardDef = CardDef {
        number: "T-PUBLIC-SECURITY-PAUSE",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::BeginSecurityReveal { player: 1 }],
                        |ctx, applied| {
                            let Some(receipt) = applied.revealed_security_card(0) else {
                                return Ok(crate::OutcomeData::Nothing);
                            };
                            assert_eq!(ctx.game.security_len(1), 2);
                            assert_eq!(
                                ctx.revealed_security_card_type(&receipt),
                                Some(CardType::Digimon)
                            );
                            let draw = ctx.choose_yesno_prompt(&CHILD_QUESTION)?;
                            Ok(crate::OutcomeData::Sequence(if draw {
                                vec![
                                    crate::OpData::Draw { player: 0, n: 1 },
                                    crate::OpData::ReturnRevealedSecurity { card: receipt },
                                ]
                            } else {
                                vec![crate::OpData::ReturnRevealedSecurity { card: receipt }]
                            }))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    static SECURITY_TERMINAL_HOST: CardDef = CardDef {
        number: "T-PUBLIC-SECURITY-TERMINAL",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::BeginSecurityReveal { player: 1 }],
                        |_, applied| {
                            let receipt = applied
                                .revealed_security_card(0)
                                .expect("publicly held card");
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::WinGame { player: 0 },
                                crate::OpData::Draw { player: 0, n: 1 },
                                crate::OpData::ReturnRevealedSecurity { card: receipt },
                            ]))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn public_security_engine_game(host: &CardDef) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.next_iid = 2;
        game.players[0].battle = vec![Instance::new(1, vec![host.number.into()])];
        game.players[0].deck = vec!["ST1-03".into()];
        game.players[1].security = vec![SecCard::up("ST1-03".into()), SecCard::up("ST1-03".into())];
        game
    }

    #[test]
    fn public_security_pause_two_seat_snapshot_resume_keeps_actual_copy_and_events() {
        let mut cards = cards::all_cards();
        cards.push(&SECURITY_PAUSE_HOST);
        let registry = Registry::new(cards);
        for draw in [false, true] {
            let mut engine =
                Engine::new(public_security_engine_game(&SECURITY_PAUSE_HOST), &registry);
            let initial = engine.committed().players[1].security.clone();
            let action = Action::ActivateMain { iid: 1 };
            assert!(
                legal_actions(engine.committed(), &registry)
                    .unwrap()
                    .contains(&action)
            );
            assert_eq!(engine.act(action), StepResult::AwaitDecision);
            assert_eq!(engine.decision().unwrap().kind, DecisionKind::YesNo);
            assert_eq!(engine.game().security_count(1), 2);
            assert_eq!(engine.game().players[1].security.len(), 1);
            let serialized = serde_json::to_string(&engine.snapshot()).unwrap();
            let mut restored =
                Engine::restore(serde_json::from_str(&serialized).unwrap(), &registry);
            for viewer in 0..2 {
                assert_eq!(
                    serde_json::to_value(player_view(engine.game(), viewer, &registry).unwrap())
                        .unwrap(),
                    serde_json::to_value(player_view(restored.game(), viewer, &registry).unwrap())
                        .unwrap()
                );
            }
            assert_eq!(engine.decision(), restored.decision());
            assert_eq!(engine.events(), restored.events());
            assert_eq!(engine.answer_choice(Answer::Bool(draw)), StepResult::Idle);
            assert_eq!(restored.answer_choice(Answer::Bool(draw)), StepResult::Idle);
            assert!(engine.committed().board_eq(restored.committed()));
            assert_eq!(engine.events(), restored.events());
            assert_eq!(engine.committed().players[0].hand.len(), usize::from(draw));
            assert_eq!(engine.committed().players[1].security[0], initial[0]);
            assert_eq!(
                engine.committed().players[1].security[1].card.identity,
                initial[1].card.identity
            );
            assert!(!engine.committed().players[1].security[1].faceup);
            assert!(engine.committed().owned_reveals.is_empty());
            assert!(engine.events().iter().any(|event| matches!(
                event,
                ClientEvent::SecurityCardPubliclyRevealed { player: 1, .. }
            )));
            assert!(engine.events().iter().any(|event| matches!(
                event,
                ClientEvent::RevealedSecurityReturnedFaceDown { player: 1, .. }
            )));
        }
    }

    #[test]
    fn public_security_true_terminal_preserves_prefix_and_restores_without_future_game_steps() {
        let mut cards = cards::all_cards();
        cards.push(&SECURITY_TERMINAL_HOST);
        let registry = Registry::new(cards);
        let mut engine = Engine::new(
            public_security_engine_game(&SECURITY_TERMINAL_HOST),
            &registry,
        );
        let original = engine.committed().players[1].security.clone();
        let action = Action::ActivateMain { iid: 1 };
        assert!(
            legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&action)
        );
        engine.act(action);
        assert_eq!(engine.committed().winner(), Some(0));
        assert!(engine.committed().players[0].hand.is_empty());
        assert_eq!(engine.committed().players[1].security, original);
        assert!(engine.committed().owned_reveals.is_empty());
        assert!(engine.events().iter().any(|event| matches!(
            event,
            ClientEvent::SecurityCardPubliclyRevealed { player: 1, .. }
        )));
        assert!(!engine.events().iter().any(|event| matches!(
            event,
            ClientEvent::RevealedSecurityReturnedFaceDown { .. }
                | ClientEvent::Drew { .. }
                | ClientEvent::SecurityCardFlippedFaceDown { .. }
        )));
    }
    #[test]
    fn public_security_unknown_preview_stops_before_receipt_identity_or_suffix() {
        let registry = Registry::new(cards::all_cards());
        for viewer in 0..2 {
            let mut game = Game::new();
            game.memory = 6;
            game.players[1].security = vec!["ST1-03".into()];
            game.ensure_card_ids();
            let before = serde_json::to_value(&game).unwrap();
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.used = 1;
            sim.probe = Some(ProbeRun::new(viewer, 0));
            let result = sim.apply_sequence(
                vec![
                    Op::GainMemory {
                        player: 0,
                        delta: 1,
                    },
                    Op::BeginSecurityReveal { player: 1 },
                    Op::Draw { player: 0, n: 1 },
                ],
                None,
                0,
                0,
            );
            assert!(result.is_err());
            assert_eq!(
                result.err().unwrap().0.prompt.label.as_ref().unwrap().en,
                "Preview paused before unknown information"
            );
            assert_eq!(sim.game.memory, 7);
            assert_eq!(sim.events.len(), 1);
            assert!(sim.game.owned_reveals.is_empty());
            sim.game.memory = 6;
            assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
        }
    }

    #[test]
    fn public_security_printed_type_reads_only_actual_top_and_fails_closed_without_registry() {
        let registry = Registry::new(cards::all_cards());
        for (number, expected) in [
            ("ST1-03", Some(CardType::Digimon)),
            ("ST1-12", Some(CardType::Tamer)),
            ("ST1-13", Some(CardType::Option)),
            ("ST1-01", Some(CardType::DigiEgg)),
            ("T-MISSING-PUBLIC", None),
        ] {
            let mut game = Game::new();
            game.players[1].security = vec!["ST1-03".into(), number.into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let outer = site(&mut sim);
            let applied = sim
                .apply_in_run(&outer, |sim| {
                    sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
                })
                .unwrap();
            let receipt = applied.revealed_security_card(0).unwrap();
            let exposed = crate::internals::reference::exposed(receipt.map_references(
                &mut crate::internals::reference::ExposeReferences::new(sim.game),
            ));
            assert_eq!(
                public_security_ctx(sim.game, &registry, outer.read_root())
                    .revealed_security_card_type(&exposed),
                expected,
                "{number}"
            );
            assert_eq!(sim.game.security_count(1), 2);
            assert_eq!(sim.game.players[1].security[0].card, "ST1-03");
            assert!(
                sim.apply_in_run(&outer, |sim| sim.apply_sequence(
                    vec![Op::ReturnRevealedSecurity { card: receipt }],
                    None,
                    0,
                    0
                ))
                .unwrap()
                .took_effect(0)
            );
            assert_eq!(sim.game.players[1].security[1].card, number);
        }
    }

    #[test]
    fn public_security_held_face_up_body_stops_while_below_body_remains_active() {
        let registry = Registry::new(cards::all_cards());
        for below_up in [false, true] {
            let mut game = Game::new();
            game.turn = 0;
            game.players[1].battle = vec![Instance::new(1, vec!["BT19-052".into()])];
            game.players[1].security = vec![
                SecCard {
                    card: "BT19-052".into(),
                    faceup: below_up,
                },
                SecCard::up("BT19-052".into()),
            ];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            assert!(sim.board(0).has_keyword(&registry, 1, Property::Blocker));
            let outer = site(&mut sim);
            let applied = sim
                .apply_in_run(&outer, |sim| {
                    sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
                })
                .unwrap();
            assert_eq!(
                sim.board(0).has_keyword(&registry, 1, Property::Blocker),
                below_up
            );
            let receipt = applied.revealed_security_card(0).unwrap();
            assert!(
                sim.apply_in_run(&outer, |sim| sim.apply_sequence(
                    vec![Op::ReturnRevealedSecurity { card: receipt }],
                    None,
                    0,
                    0
                ))
                .unwrap()
                .took_effect(0)
            );
            assert_eq!(
                sim.board(0).has_keyword(&registry, 1, Property::Blocker),
                below_up
            );
            assert_eq!(sim.game.players[1].security[0].faceup, below_up);
            assert!(!sim.game.players[1].security[1].faceup);
        }
    }

    const PUBLIC_FAULT_HOST_DEF: CardDef = CardDef {
        number: "T-PUBLIC-SECURITY-FAULT",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        dp: CardNumber::new(5000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let me = ctx.self_iid.clone().expect("field actor");
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::BeginSecurityReveal { player: 1 }],
                        move |_, applied| {
                            let receipt = applied.revealed_security_card(0).expect("public single");
                            let me = me.clone();
                            Ok(crate::OutcomeData::then_sequence(
                                vec![crate::OpData::Suspend { iid: me.clone() }],
                                move |ctx, _| {
                                    let _ = ctx.dp(&me);
                                    Ok(crate::OutcomeData::Sequence(vec![
                                        crate::OpData::Draw { player: 0, n: 1 },
                                        crate::OpData::ReturnRevealedSecurity { card: receipt },
                                    ]))
                                },
                            ))
                        },
                    ))
                },
            },
        )],
        persistent: &[
            Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|ctx| {
                    let suspended = ctx
                        .game
                        .instance(ctx.self_iid.as_ref().unwrap())
                        .is_some_and(|card| card.suspended());
                    if !suspended
                        || ctx.has_keyword(ctx.self_iid.as_ref().unwrap(), Property::Blocker)
                    {
                        vec![Modifier::base_dp(3000)]
                    } else {
                        vec![]
                    }
                }),
            },
            Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpThresholdKeyword {
                    min_dp: 4000,
                    grants: &[Property::Blocker],
                },
            },
        ],
        ..CardDef::EMPTY
    };
    static PUBLIC_FAULT_HOST: CardDef = PUBLIC_FAULT_HOST_DEF;
    static PUBLIC_SETTLING_HOST: CardDef = CardDef {
        number: "T-PUBLIC-SECURITY-SETTLING",
        persistent: &[],
        ..PUBLIC_FAULT_HOST_DEF
    };

    #[test]
    fn public_security_query_fault_discards_public_hold_and_future_draw_return_draft() {
        let mut cards = cards::all_cards();
        cards.extend([&PUBLIC_FAULT_HOST, &PUBLIC_SETTLING_HOST]);
        let registry = Registry::new(cards);
        for fails in [false, true] {
            let host = if fails {
                &PUBLIC_FAULT_HOST
            } else {
                &PUBLIC_SETTLING_HOST
            };
            let mut engine = Engine::new(public_security_engine_game(host), &registry);
            let before = serde_json::to_value(engine.committed()).unwrap();
            let action = Action::ActivateMain { iid: 1 };
            assert!(
                legal_actions(engine.committed(), &registry)
                    .unwrap()
                    .contains(&action)
            );
            let result = engine.act(action);
            if fails {
                assert!(
                    matches!(
                        result,
                        StepResult::Failed(EngineFault::PersistentReadDidNotSettle { iid: 1 })
                    ),
                    "{result:?}"
                );
                assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
                assert!(engine.events().is_empty());
                assert!(engine.committed().owned_reveals.is_empty());
            } else {
                assert_eq!(result, StepResult::Idle);
                assert_eq!(engine.committed().players[0].hand.len(), 1);
                assert!(
                    !engine.committed().players[1]
                        .security
                        .last()
                        .unwrap()
                        .faceup
                );
                assert!(engine.events().iter().any(|event| matches!(
                    event,
                    ClientEvent::RevealedSecurityReturnedFaceDown { .. }
                )));
            }
        }
    }
    #[test]
    fn public_security_deferred_child_completion_restores_only_its_own_hold() {
        let registry = Registry::new(cards::all_cards());
        let mut game = Game::new();
        game.players[0].security = vec![SecCard::up("ST1-03".into())];
        game.players[1].security = vec![SecCard::up("ST1-03".into())];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let outer = site(&mut sim);
        let held = sim
            .apply_in_run(&outer, |sim| {
                sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
            })
            .unwrap()
            .revealed_security_card(0)
            .unwrap();
        let child = site(&mut sim).deferred();
        sim.resolve_and_apply(
            Outcome::Sequence(vec![Op::BeginSecurityReveal { player: 0 }]),
            &child,
            |sim, ops| sim.apply_sequence(ops, None, 0, 0),
        )
        .unwrap();
        assert_eq!(sim.game.players[0].security.len(), 1);
        assert!(sim.game.players[0].security[0].faceup);
        assert!(sim.game.players[1].security.is_empty());
        assert_eq!(sim.game.security_count(1), 1);
        assert!(sim.game.owned_public_security(held.0).is_some());
        assert!(
            !sim.events
                .iter()
                .any(|event| matches!(event, ClientEvent::RevealedSecurityReturnedFaceDown { .. }))
        );
        assert!(
            sim.apply_in_run(&outer, |sim| sim.apply_sequence(
                vec![Op::ReturnRevealedSecurity { card: held }],
                None,
                0,
                0
            ))
            .unwrap()
            .took_effect(0)
        );
    }
    #[test]
    fn public_security_exhausted_allocator_leaves_the_unrevealed_zone_untouched() {
        let registry = Registry::new(cards::all_cards());
        let mut game = Game::new();
        game.owned_reveal_base = usize::MAX;
        game.players[1].security = vec!["ST1-03".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let original = sim.game.players[1].security.clone();
        let outer = site(&mut sim);
        let applied = sim
            .apply_in_run(&outer, |sim| {
                sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
            })
            .unwrap();
        assert!(applied.revealed_security_card(0).is_none());
        assert!(!applied.took_effect(0));
        assert_eq!(applied.count(0), 0);
        assert_eq!(sim.game.players[1].security, original);
        assert!(sim.game.owned_reveals.is_empty());
        assert!(sim.events.is_empty());
    }

    #[test]
    fn public_security_malformed_metadata_and_unknown_root_cannot_read_or_consume() {
        // Saved-state robustness controls; card programs cannot mutate receipt metadata.
        let registry = Registry::new(cards::all_cards());
        for malformed in [
            "known",
            "face",
            "viewer",
            "owner",
            "requested",
            "root",
            "consumed",
        ] {
            let mut game = Game::new();
            game.players[1].security = vec!["ST1-03".into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let outer = site(&mut sim);
            let applied = sim
                .apply_in_run(&outer, |sim| {
                    sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
                })
                .unwrap();
            let receipt = applied.revealed_security_card(0).unwrap();
            let exposed = crate::internals::reference::exposed(receipt.map_references(
                &mut crate::internals::reference::ExposeReferences::new(sim.game),
            ));
            assert_eq!(
                public_security_ctx(sim.game, &registry, outer.read_root())
                    .revealed_security_card_type(&exposed),
                Some(CardType::Digimon)
            );
            assert_eq!(
                public_security_ctx(sim.game, &registry, None)
                    .revealed_security_card_type(&exposed),
                None
            );
            let child = site(&mut sim);
            assert_eq!(
                public_security_ctx(sim.game, &registry, child.read_root())
                    .revealed_security_card_type(&exposed),
                None
            );
            let held = sim
                .game
                .owned_reveal_slot_mut(receipt.0)
                .unwrap()
                .as_mut()
                .unwrap();
            match malformed {
                "known" => held.security.as_mut().unwrap().known.clear(),
                "face" => held.security.as_mut().unwrap().faces.clear(),
                "viewer" => held.security.as_mut().unwrap().viewer = 0,
                "owner" => held.player = usize::MAX,
                "requested" => held.requested = 2,
                "root" => held.root = None,
                _ => held.slots[0] = None,
            }
            let before = serde_json::to_value(&*sim.game).unwrap();
            let prior_events = sim.events.clone();
            assert_eq!(
                public_security_ctx(sim.game, &registry, outer.read_root())
                    .revealed_security_card_type(&exposed),
                None,
                "{malformed}"
            );
            let returned = sim
                .apply_in_run(&outer, |sim| {
                    sim.apply_sequence(
                        vec![Op::ReturnRevealedSecurity { card: receipt }],
                        None,
                        0,
                        0,
                    )
                })
                .unwrap();
            assert!(!returned.took_effect(0), "{malformed}");
            assert_eq!(
                serde_json::to_value(&*sim.game).unwrap(),
                before,
                "{malformed}"
            );
            assert_eq!(sim.events, prior_events, "{malformed}");
        }
    }
    fn security_chain_boundary(
        stop: bool,
        paid: bool,
    ) -> crate::RunResultData<crate::CardIdentities> {
        Ok(crate::OutcomeData::then_sequence(
            vec![crate::OpData::BeginSecurityReveal { player: 1 }],
            move |_, applied| {
                let receipt = applied
                    .revealed_security_card(0)
                    .expect("actual public top");
                let ops = vec![if stop {
                    crate::OpData::WinGame { player: 0 }
                } else {
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    }
                }];
                let then = move |ctx: &Ctx, _: &crate::AppliedData<crate::CardIdentities>| {
                    let draw = ctx.choose_yesno_prompt(&CHILD_QUESTION)?;
                    Ok(crate::OutcomeData::Sequence(if draw {
                        vec![
                            crate::OpData::Draw { player: 0, n: 1 },
                            crate::OpData::ReturnRevealedSecurity { card: receipt },
                        ]
                    } else {
                        vec![crate::OpData::ReturnRevealedSecurity { card: receipt }]
                    }))
                };
                Ok(if paid {
                    crate::OutcomeData::paid_sequence(ops, then)
                } else {
                    crate::OutcomeData::then_sequence(ops, then)
                })
            },
        ))
    }

    const SECURITY_CHAIN_DEF: CardDef = CardDef {
        number: "T-SECURITY-TERMINAL-THEN",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        dp: CardNumber::new(2000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| security_chain_boundary(true, false),
            },
        )],
        ..CardDef::EMPTY
    };
    static SECURITY_TERMINAL_THEN: CardDef = SECURITY_CHAIN_DEF;
    static SECURITY_TERMINAL_PAID: CardDef = CardDef {
        number: "T-SECURITY-TERMINAL-PAID",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| security_chain_boundary(true, true),
            },
        )],
        ..SECURITY_CHAIN_DEF
    };
    static SECURITY_LIVE_THEN: CardDef = CardDef {
        number: "T-SECURITY-LIVE-THEN",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| security_chain_boundary(false, false),
            },
        )],
        ..SECURITY_CHAIN_DEF
    };
    static SECURITY_LIVE_PAID: CardDef = CardDef {
        number: "T-SECURITY-LIVE-PAID",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| security_chain_boundary(false, true),
            },
        )],
        ..SECURITY_CHAIN_DEF
    };

    #[test]
    fn public_security_terminal_then_and_paid_callbacks_do_not_ask_after_the_verdict() {
        let mut cards = cards::all_cards();
        cards.extend([
            &SECURITY_TERMINAL_THEN,
            &SECURITY_TERMINAL_PAID,
            &SECURITY_LIVE_THEN,
            &SECURITY_LIVE_PAID,
        ]);
        let registry = Registry::new(cards);
        for (host, terminal) in [
            (&SECURITY_TERMINAL_THEN, true),
            (&SECURITY_TERMINAL_PAID, true),
            (&SECURITY_LIVE_THEN, false),
            (&SECURITY_LIVE_PAID, false),
        ] {
            let mut engine = Engine::new(public_security_engine_game(host), &registry);
            let original = engine.committed().players[1].security.clone();
            let action = Action::ActivateMain { iid: 1 };
            assert!(
                legal_actions(engine.committed(), &registry)
                    .unwrap()
                    .contains(&action)
            );
            let result = engine.act(action);
            if terminal {
                assert_eq!(engine.committed().winner(), Some(0));
                assert_ne!(result, StepResult::AwaitDecision);
                assert!(engine.decision().is_none());
                assert_eq!(engine.committed().players[1].security, original);
                assert!(engine.committed().players[0].hand.is_empty());
                assert!(!engine.events().iter().any(|event| matches!(
                    event,
                    ClientEvent::RevealedSecurityReturnedFaceDown { .. } | ClientEvent::Drew { .. }
                )));
            } else {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(engine.decision().unwrap().kind, DecisionKind::YesNo);
                assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
                assert_eq!(engine.committed().winner(), None);
                assert_eq!(engine.committed().players[0].hand.len(), 1);
                assert!(
                    !engine.committed().players[1]
                        .security
                        .last()
                        .unwrap()
                        .faceup
                );
                assert!(engine.events().iter().any(|event| matches!(
                    event,
                    ClientEvent::RevealedSecurityReturnedFaceDown { .. }
                )));
            }
            assert!(engine.committed().owned_reveals.is_empty());
        }
    }

    static TERMINAL_LEAVE_VICTIM: CardDef = CardDef {
        number: "T-SECURITY-TERMINAL-LEAVE-VICTIM",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::WinGame {
                        player: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    static TERMINAL_LEAVE_SENTINEL: CardDef = CardDef {
        number: "T-SECURITY-TERMINAL-LEAVE-SENTINEL",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };

    #[test]
    fn public_security_terminal_inside_simultaneous_would_keeps_the_whole_group_uncommitted() {
        let registry = Registry::new(vec![&TERMINAL_LEAVE_VICTIM, &TERMINAL_LEAVE_SENTINEL]);
        for terminal in [false, true] {
            for deletion in [false, true] {
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.memory = 5;
                let first = if terminal {
                    &TERMINAL_LEAVE_VICTIM
                } else {
                    &TERMINAL_LEAVE_SENTINEL
                };
                game.players[1].battle = vec![
                    Instance::new(1, vec![first.number.into()]),
                    Instance::new(2, vec![TERMINAL_LEAVE_SENTINEL.number.into()]),
                ];
                game.players[0].deck = vec![TERMINAL_LEAVE_SENTINEL.number.into()];
                let mut sim = Sim::new(&mut game, &registry, &[]);
                let op = if deletion {
                    Simultaneous::Delete {
                        targets: vec![1, 2],
                    }
                } else {
                    Simultaneous::ReturnToHand {
                        targets: vec![1, 2],
                    }
                };
                let applied = sim
                    .apply_sequence(
                        vec![Op::Simultaneous(op), Op::Draw { player: 0, n: 1 }],
                        None,
                        0,
                        0,
                    )
                    .unwrap();
                assert_eq!(sim.game.winner(), terminal.then_some(1));
                assert_eq!(applied.reports().len(), if terminal { 1 } else { 2 });
                assert_eq!(applied.took_effect(0), !terminal);
                assert_eq!(
                    sim.game.players[1].battle.len(),
                    if terminal { 2 } else { 0 }
                );
                assert_eq!(sim.game.players[0].hand.len(), usize::from(!terminal));
                if terminal {
                    assert!(!sim.events.iter().any(|event| matches!(
                        event,
                        ClientEvent::Deleted { .. }
                            | ClientEvent::LeftField { .. }
                            | ClientEvent::Drew { .. }
                    )));
                }
            }
        }
    }
    fn terminal_payment_reaction(stop: bool) -> crate::RunResultData<crate::CardIdentities> {
        Ok(crate::OutcomeData::Sequence(vec![if stop {
            crate::OpData::WinGame { player: 0 }
        } else {
            crate::OpData::GainMemory {
                player: 0,
                delta: 1,
            }
        }]))
    }
    const PAYMENT_WATCHER_DEF: CardDef = CardDef {
        number: "T-TERMINAL-PAYMENT-WATCHER",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[
            Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| terminal_payment_reaction(true),
                },
            ),
            Effect::new(
                When::WouldBeUsed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| terminal_payment_reaction(true),
                },
            ),
            Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| terminal_payment_reaction(true),
                },
            ),
            Effect::new(
                When::WouldLink,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| terminal_payment_reaction(true),
                },
            ),
        ],
        ..CardDef::EMPTY
    };
    static TERMINAL_PAYMENT_WATCHER: CardDef = PAYMENT_WATCHER_DEF;
    static LIVE_PAYMENT_WATCHER: CardDef = CardDef {
        number: "T-LIVE-PAYMENT-WATCHER",
        effects: &[
            Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| terminal_payment_reaction(false),
                },
            ),
            Effect::new(
                When::WouldBeUsed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| terminal_payment_reaction(false),
                },
            ),
            Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| terminal_payment_reaction(false),
                },
            ),
            Effect::new(
                When::WouldLink,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| terminal_payment_reaction(false),
                },
            ),
        ],
        ..PAYMENT_WATCHER_DEF
    };
    static TERMINAL_PAYMENT_INCOMING: CardDef = CardDef {
        number: "T-TERMINAL-PAYMENT-INCOMING",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        link: Some(LinkReq {
            cost: 1,
            ..LinkReq::EMPTY
        }),
        ..CardDef::EMPTY
    };
    static TERMINAL_PAYMENT_OPTION: CardDef = CardDef {
        number: "T-TERMINAL-PAYMENT-OPTION",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 2,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    static TERMINAL_PAYMENT_TOKEN: CardDef = CardDef {
        number: "T-TERMINAL-PAYMENT-TOKEN",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        dp: CardNumber::new(1000),
        token: true,
        ..CardDef::EMPTY
    };

    #[test]
    fn public_security_terminal_payment_preparation_stops_play_use_digivolve_and_link() {
        // Legal shared operations with synthetic immediate responders, not formal card credit.
        let registry = Registry::new(vec![
            &TERMINAL_PAYMENT_WATCHER,
            &LIVE_PAYMENT_WATCHER,
            &TERMINAL_PAYMENT_INCOMING,
            &TERMINAL_PAYMENT_OPTION,
            &TERMINAL_PAYMENT_TOKEN,
        ]);
        for terminal in [false, true] {
            for kind in [
                "play",
                "use",
                "digivolve",
                "link",
                "batch-play",
                "batch-link",
                "token",
            ] {
                let watcher = if terminal {
                    &TERMINAL_PAYMENT_WATCHER
                } else {
                    &LIVE_PAYMENT_WATCHER
                };
                let incoming = if kind == "use" {
                    &TERMINAL_PAYMENT_OPTION
                } else {
                    &TERMINAL_PAYMENT_INCOMING
                };
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.memory = 6;
                game.next_iid = 10;
                game.players[0].battle = vec![Instance::new(1, vec![watcher.number.into()])];
                game.players[0].hand = vec![incoming.number.into()];
                game.players[0].deck = vec![TERMINAL_PAYMENT_INCOMING.number.into(); 2];
                game.players[1].security =
                    vec![SecCard::up(TERMINAL_PAYMENT_INCOMING.number.into())];
                let mut sim = Sim::new(&mut game, &registry, &[]);
                let outer = site(&mut sim);
                let original = sim.game.players[1].security.clone();
                let original_hand = sim.game.players[0].hand.clone();
                let revealed = sim
                    .apply_in_run(&outer, |sim| {
                        sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
                    })
                    .unwrap()
                    .revealed_security_card(0)
                    .unwrap();
                let op = match kind {
                    "play" => Op::PlayCardFromZone {
                        player: 0,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::FULL,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                    "use" => Op::UseOptionFree {
                        player: 0,
                        source: OptionUseSource::Hand(0),
                        payment: Payment::FULL,
                        used_to_security: false,
                        waive_color: false,
                    },
                    "digivolve" => Op::EffectDigivolveFromHand {
                        controller: 0,
                        target: 1,
                        hand_index: 0,
                        payment: Payment::FULL,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                    "link" => Op::LinkCardWithPayment {
                        host: 1,
                        source: LinkCardSource::Hand(0),
                        payment: Payment::FULL,
                    },
                    "batch-play" => Op::Simultaneous(Simultaneous::PlayWithoutPaying {
                        sources: vec![PlaySource::Zone {
                            player: 0,
                            zone: Zone::Hand,
                            index: 0,
                        }],
                        trigger_on_play: true,
                        enters_suspended: false,
                        then_grant: None,
                    }),
                    "token" => Op::CreateToken {
                        player: 0,
                        token: TERMINAL_PAYMENT_TOKEN.number.into(),
                        count: 2,
                    },
                    _ => Op::Simultaneous(Simultaneous::LinkWithoutPaying {
                        placements: vec![LinkPlacement::Hand { host: 1, index: 0 }],
                    }),
                };
                let report = sim
                    .apply_in_run(&outer, |sim| sim.apply_sequence(vec![op], None, 0, 0))
                    .unwrap();
                if terminal {
                    assert_eq!(sim.game.winner(), Some(0), "{kind}");
                    assert_eq!(sim.game.memory, 6, "{kind}: no charge after verdict");
                    assert_eq!(
                        sim.game.players[0].hand, original_hand,
                        "{kind}: same incoming copy restored"
                    );
                    assert_eq!(sim.game.players[0].battle.len(), 1, "{kind}");
                    assert_eq!(sim.game.players[0].battle[0].stack().len(), 1, "{kind}");
                    assert!(sim.game.players[0].battle[0].links.is_empty(), "{kind}");
                    assert!(!report.took_effect(0), "{kind}");
                    assert!(
                        !sim.events.iter().any(|event| matches!(
                            event,
                            ClientEvent::Played { .. }
                                | ClientEvent::Digivolved { .. }
                                | ClientEvent::LinkAdded { .. }
                                | ClientEvent::Drew { .. }
                        )),
                        "{kind}"
                    );
                    sim.finish_scope(&outer.scope, Ok(())).unwrap();
                    assert_eq!(sim.game.players[1].security, original);
                    assert!(!sim.events.iter().any(|event| matches!(
                        event,
                        ClientEvent::RevealedSecurityReturnedFaceDown { .. }
                    )));
                } else {
                    assert_eq!(sim.game.winner(), None, "{kind}");
                    assert!(report.took_effect(0), "{kind}");
                    assert!(
                        sim.apply_in_run(&outer, |sim| sim.apply_sequence(
                            vec![Op::ReturnRevealedSecurity { card: revealed }],
                            None,
                            0,
                            0
                        ))
                        .unwrap()
                        .took_effect(0)
                    );
                    assert!(!sim.game.players[1].security[0].faceup);
                }
                assert!(sim.game.owned_reveals.is_empty());
            }
        }
    }
    #[test]
    fn public_security_terminal_digivolve_does_not_poll_the_remaining_digisorption_window() {
        let registry = Registry::new(vec![
            &TERMINAL_PAYMENT_WATCHER,
            &LIVE_PAYMENT_WATCHER,
            &TERMINAL_PAYMENT_INCOMING,
        ]);
        for terminal in [false, true] {
            let watcher = if terminal {
                &TERMINAL_PAYMENT_WATCHER
            } else {
                &LIVE_PAYMENT_WATCHER
            };
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 6;
            game.players[0].battle = vec![Instance::new(1, vec![watcher.number.into()])];
            game.players[0].hand = vec![
                TERMINAL_PAYMENT_INCOMING.number.into(),
                TERMINAL_PAYMENT_INCOMING.number.into(),
            ];
            game.players[0].deck = vec![TERMINAL_PAYMENT_INCOMING.number.into()];
            game.players[1].security = vec![SecCard::up(TERMINAL_PAYMENT_INCOMING.number.into())];
            game.next_digisorption_window = Some(crate::state::DigisorptionWindow {
                color: None,
                from_level: None,
                to_level: None,
                reduce: 1,
                source: watcher.number.into(),
                gate: CHILD_QUESTION.text().clone(),
                pick: CHILD_QUESTION.text().clone(),
                cost: crate::state::DigisorptionCost::TrashHandDigimonMatchingColor,
            });
            // Select the real first immediate responder, leaving the optional window for later.
            let answers = [Answer::Number(0)];
            let mut sim = Sim::new(&mut game, &registry, &answers);
            let outer = site(&mut sim);
            sim.apply_in_run(&outer, |sim| {
                sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
            })
            .unwrap();
            let result = sim.apply_in_run(&outer, |sim| {
                sim.apply_sequence(
                    vec![Op::EffectDigivolveFromHand {
                        controller: 0,
                        target: 1,
                        hand_index: 0,
                        payment: Payment::FULL,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }],
                    None,
                    0,
                    0,
                )
            });
            if terminal {
                assert!(
                    result.is_ok(),
                    "a terminal verdict cannot ask the remaining Digisorption question"
                );
                assert_eq!(sim.game.winner(), Some(0));
                assert_eq!(sim.game.players[0].hand.len(), 2);
                assert_eq!(sim.game.memory, 6);
                assert_eq!(sim.game.players[0].battle[0].stack().len(), 1);
                sim.finish_scope(&outer.scope, Ok(())).unwrap();
                assert!(sim.game.players[1].security[0].faceup);
                assert!(!sim.events.iter().any(|event| matches!(
                    event,
                    ClientEvent::Digivolved { .. }
                        | ClientEvent::Drew { .. }
                        | ClientEvent::RevealedSecurityReturnedFaceDown { .. }
                )));
            } else {
                let question =
                    result.expect_err("the live declaration still asks its optional window");
                assert_eq!(question.0.kind, DecisionKind::YesNo);
                assert_eq!(sim.game.winner(), None);
            }
        }
    }
    fn terminal_replacement_cost(
        ctx: &Ctx,
        replace: crate::ReplaceData<crate::CardIdentities>,
    ) -> crate::RunResultData<crate::CardIdentities> {
        let Some(victim) = ctx
            .game
            .battle(ctx.controller)
            .find(|card| ctx.self_iid.as_ref() != Some(&card.reference()))
        else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
            cost_sequence: vec![
                crate::OpData::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                },
                crate::OpData::Delete {
                    iid: victim.reference(),
                },
            ],
            replace,
        }))
    }
    static TERMINAL_COST_WATCHER: CardDef = CardDef {
        number: "T-TERMINAL-COST-WATCHER",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[
            Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        terminal_replacement_cost(ctx, crate::ReplaceData::ReducePlayCost(1))
                    },
                },
            ),
            Effect::new(
                When::WouldBeUsed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| terminal_replacement_cost(ctx, crate::ReplaceData::ReduceUseCost(1)),
                },
            ),
            Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        terminal_replacement_cost(ctx, crate::ReplaceData::ReduceDigivolveCost(1))
                    },
                },
            ),
            Effect::new(
                When::WouldLink,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        terminal_replacement_cost(ctx, crate::ReplaceData::ReduceLinkCost(1))
                    },
                },
            ),
            Effect::new(
                When::WouldTrashDeck,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let crate::CardEvent::WouldTrashDeck { batch, .. } = &ctx.event else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        terminal_replacement_cost(
                            ctx,
                            crate::ReplaceData::DeckTrash {
                                cards: batch.cards().to_vec(),
                                destination: DeckTrashDestination::Keep,
                            },
                        )
                    },
                },
            ),
        ],
        ..CardDef::EMPTY
    };

    #[test]
    fn public_security_terminal_replacement_cost_keeps_prefix_and_never_reports_unmet_or_reduction()
    {
        let registry = Registry::new(vec![
            &TERMINAL_COST_WATCHER,
            &TERMINAL_LEAVE_VICTIM,
            &TERMINAL_LEAVE_SENTINEL,
            &TERMINAL_PAYMENT_INCOMING,
            &TERMINAL_PAYMENT_OPTION,
        ]);
        for terminal in [false, true] {
            for kind in ["play", "use", "digivolve", "link", "deck", "leave-cost"] {
                let victim = if terminal {
                    &TERMINAL_LEAVE_VICTIM
                } else {
                    &TERMINAL_LEAVE_SENTINEL
                };
                let incoming = if kind == "use" {
                    &TERMINAL_PAYMENT_OPTION
                } else {
                    &TERMINAL_PAYMENT_INCOMING
                };
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.memory = 6;
                game.next_iid = 10;
                game.players[0].battle = vec![
                    Instance::new(1, vec![TERMINAL_COST_WATCHER.number.into()]),
                    Instance::new(2, vec![victim.number.into()]),
                ];
                game.players[0].hand = vec![incoming.number.into()];
                game.players[0].deck = vec![TERMINAL_PAYMENT_INCOMING.number.into(); 2];
                game.players[1].security =
                    vec![SecCard::up(TERMINAL_PAYMENT_INCOMING.number.into())];
                let mut sim = Sim::new(&mut game, &registry, &[]);
                let outer = site(&mut sim);
                let original_hand = sim.game.players[0].hand.clone();
                let original_deck = sim.game.players[0].deck.clone();
                let revealed = sim
                    .apply_in_run(&outer, |sim| {
                        sim.apply_sequence(vec![Op::BeginSecurityReveal { player: 1 }], None, 0, 0)
                    })
                    .unwrap()
                    .revealed_security_card(0)
                    .unwrap();
                let took = if kind == "leave-cost" {
                    sim.apply_in_run(&outer, |sim| {
                        sim.pay_prevent_cost(
                            vec![
                                Op::GainMemory {
                                    player: 0,
                                    delta: 1,
                                },
                                Op::Delete { iid: 2 },
                            ],
                            EffectSource::effect(TERMINAL_COST_WATCHER.number, BoxIdx::Effect(0))
                                .acting_as(Some(1), None),
                            0,
                            0,
                        )
                    })
                    .unwrap()
                } else {
                    let op = match kind {
                        "play" => Op::PlayCardFromZone {
                            player: 0,
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::FULL,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                        "use" => Op::UseOptionFree {
                            player: 0,
                            source: OptionUseSource::Hand(0),
                            payment: Payment::FULL,
                            used_to_security: false,
                            waive_color: false,
                        },
                        "digivolve" => Op::EffectDigivolveFromHand {
                            controller: 0,
                            target: 1,
                            hand_index: 0,
                            payment: Payment::FULL,
                            requirements: RequirementMode::RESPECT,
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        },
                        "link" => Op::LinkCardWithPayment {
                            host: 1,
                            source: LinkCardSource::Hand(0),
                            payment: Payment::FULL,
                        },
                        _ => Op::TrashTopDeck { player: 0, n: 1 },
                    };
                    sim.apply_in_run(&outer, |sim| sim.apply_sequence(vec![op], None, 0, 0))
                        .unwrap()
                        .took_effect(0)
                };
                assert!(
                    sim.events
                        .iter()
                        .any(|event| matches!(event, ClientEvent::MemoryChanged { .. })),
                    "{kind}: actual cost prefix remains"
                );
                if terminal {
                    assert_eq!(sim.game.winner(), Some(1), "{kind}");
                    assert_eq!(
                        sim.game.memory, 7,
                        "{kind}: only actual cost prefix, no later price"
                    );
                    assert_eq!(sim.game.players[0].hand, original_hand, "{kind}");
                    assert_eq!(sim.game.players[0].deck, original_deck, "{kind}");
                    assert_eq!(sim.game.players[0].battle.len(), 2, "{kind}");
                    assert!(!took, "{kind}");
                    let victim_activation = sim.events.iter().rposition(|event| matches!(event, ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some(TERMINAL_LEAVE_VICTIM.number))).expect("real Would Win activation prefix");
                    let memory_prefix = sim
                        .events
                        .iter()
                        .position(|event| matches!(event, ClientEvent::MemoryChanged { .. }))
                        .unwrap();
                    assert!(memory_prefix < victim_activation, "{kind}: prefix order");
                    assert!(
                        !sim.events
                            .iter()
                            .skip(victim_activation + 1)
                            .any(|event| matches!(
                                event,
                                ClientEvent::EffectActivated { .. }
                                    | ClientEvent::ProcessingConditionUnmet { .. }
                                    | ClientEvent::PaidForNothing { .. }
                                    | ClientEvent::Played { .. }
                                    | ClientEvent::Digivolved { .. }
                                    | ClientEvent::LinkAdded { .. }
                                    | ClientEvent::Drew { .. }
                                    | ClientEvent::Moved { .. }
                            )),
                        "{kind}: no post-verdict suffix"
                    );
                    sim.finish_scope(&outer.scope, Ok(())).unwrap();
                    assert!(sim.game.players[1].security[0].faceup);
                } else {
                    assert_eq!(sim.game.winner(), None, "{kind}");
                    // Keeping a replaced deck member never claims an actual trash.
                    assert_eq!(took, kind != "deck", "{kind}");
                    assert!(sim.game.players[0].battle.iter().all(|card| card.iid != 2));
                    assert!(
                        sim.events
                            .iter()
                            .any(|event| matches!(event, ClientEvent::Deleted { .. }))
                    );
                    assert!(
                        sim.apply_in_run(&outer, |sim| sim.apply_sequence(
                            vec![Op::ReturnRevealedSecurity { card: revealed }],
                            None,
                            0,
                            0
                        ))
                        .unwrap()
                        .took_effect(0)
                    );
                }
                assert!(sim.game.owned_reveals.is_empty());
            }
        }
    }
    static TERMINAL_BENEFIT_HOST: CardDef = CardDef {
        number: "T-TERMINAL-BENEFIT-HOST",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let me = ctx.self_iid.clone().expect("real actor");
                    let victim = ctx
                        .game
                        .battle(ctx.controller)
                        .find(|card| Some(&card.reference()) != ctx.self_iid.as_ref())
                        .expect("other own fixture")
                        .reference();
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::BeginSecurityReveal { player: 1 }],
                        move |_, applied| {
                            assert!(applied.revealed_security_card(0).is_some());
                            Ok(crate::OutcomeData::paid_sequence(
                                vec![crate::OpData::Suspend { iid: me }],
                                move |_, paid| {
                                    assert!(
                                        paid.cost_paid(),
                                        "real suspension fully paid the By cost"
                                    );
                                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: victim,
                                    }]))
                                },
                            ))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static IMMUNE_BENEFIT_VICTIM: CardDef = CardDef {
        number: "T-IMMUNE-BENEFIT-VICTIM",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::DeletionByEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn public_security_terminal_final_paid_benefit_does_not_create_paid_for_nothing() {
        let registry = Registry::new(vec![
            &TERMINAL_BENEFIT_HOST,
            &TERMINAL_LEAVE_VICTIM,
            &IMMUNE_BENEFIT_VICTIM,
            &TERMINAL_LEAVE_SENTINEL,
        ]);
        for (victim, terminal, useless) in [
            (&TERMINAL_LEAVE_VICTIM, true, false),
            (&IMMUNE_BENEFIT_VICTIM, false, true),
            (&TERMINAL_LEAVE_SENTINEL, false, false),
        ] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 6;
            game.players[0].battle = vec![
                Instance::new(1, vec![TERMINAL_BENEFIT_HOST.number.into()]),
                Instance::new(2, vec![victim.number.into()]),
            ];
            game.players[1].security = vec![SecCard::up(TERMINAL_LEAVE_SENTINEL.number.into())];
            let mut engine = Engine::new(game, &registry);
            let original = engine.committed().players[1].security.clone();
            let action = Action::ActivateMain { iid: 1 };
            assert!(
                legal_actions(engine.committed(), &registry)
                    .unwrap()
                    .contains(&action)
            );
            let result = engine.act(action);
            assert_ne!(result, StepResult::AwaitDecision);
            assert_eq!(engine.committed().winner(), terminal.then_some(1));
            assert!(
                engine.committed().players[0].battle[0].suspended,
                "the real By prefix remains"
            );
            assert_eq!(
                engine.committed().players[1].security,
                original,
                "unfinished public hold canonical cleanup"
            );
            assert!(engine.committed().owned_reveals.is_empty());
            assert!(
                engine
                    .events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::SecurityCardPubliclyRevealed { .. }))
            );
            assert!(engine.events().iter().any(|event| matches!(
                event,
                ClientEvent::SuspendChanged {
                    suspended: true,
                    ..
                }
            )));
            assert_eq!(
                engine
                    .events()
                    .iter()
                    .filter(|event| matches!(event, ClientEvent::PaidForNothing { .. }))
                    .count(),
                usize::from(useless)
            );
            assert_eq!(
                engine
                    .notes()
                    .iter()
                    .filter(|note| note.kind == crate::NoteKind::PaidForNothing)
                    .count(),
                usize::from(useless)
            );
            if terminal {
                let win_prefix = engine.events().iter().rposition(|event| matches!(event, ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some(TERMINAL_LEAVE_VICTIM.number))).expect("real Would Win prefix");
                assert!(
                    !engine
                        .events()
                        .iter()
                        .skip(win_prefix + 1)
                        .any(|event| matches!(
                            event,
                            ClientEvent::PaidForNothing { .. }
                                | ClientEvent::ProcessingConditionUnmet { .. }
                                | ClientEvent::Deleted { .. }
                                | ClientEvent::RevealedSecurityReturnedFaceDown { .. }
                        ))
                );
                assert!(!engine.notes().iter().any(|note| matches!(
                    note.kind,
                    crate::NoteKind::PaidForNothing | crate::NoteKind::ChoiceDidNothing
                )));
            }
        }
    }
    fn terminal_marker_body(
        ctx: &Ctx,
        marker: crate::OpData<crate::CardIdentities>,
        placed_first: bool,
    ) -> crate::RunResultData<crate::CardIdentities> {
        let victim = ctx
            .game
            .battle(ctx.controller)
            .last()
            .expect("actual fixture victim")
            .reference();
        let mut ops = vec![crate::OpData::BeginSecurityReveal {
            player: 1 - ctx.controller,
        }];
        if placed_first {
            ops.push(marker);
            ops.push(crate::OpData::Delete { iid: victim });
        } else {
            ops.push(crate::OpData::Delete { iid: victim });
            ops.push(marker);
        }
        ops.push(crate::OpData::Draw {
            player: ctx.controller,
            n: 1,
        });
        Ok(crate::OutcomeData::Sequence(ops))
    }
    fn terminal_marker_second_main(ctx: &Ctx) -> crate::RunResultData<crate::CardIdentities> {
        Ok(if ctx.choose_yesno_prompt(&CHILD_QUESTION)? {
            crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                player: ctx.controller,
                delta: 2,
            }])
        } else {
            crate::OutcomeData::Nothing
        })
    }
    const TERMINAL_MARKER_OPTION_DEF: CardDef = CardDef {
        number: "T-TERMINAL-MARKER-OPTION",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        link: Some(LinkReq {
            cost: 0,
            ..LinkReq::EMPTY
        }),
        effects: &[
            Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    terminal_marker_body(ctx, crate::OpData::PlaceThisCardFaceUpOnSecurity, false)
                },
            }),
            Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| terminal_marker_second_main(ctx),
            }),
        ],
        ..CardDef::EMPTY
    };
    static TERMINAL_MARKER_OPTION: CardDef = TERMINAL_MARKER_OPTION_DEF;
    static TERMINAL_LINK_OPTION: CardDef = CardDef {
        number: "T-TERMINAL-LINK-OPTION",
        effects: &[
            Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let host = ctx
                        .game
                        .battle(ctx.controller)
                        .next()
                        .expect("real host")
                        .reference();
                    terminal_marker_body(ctx, crate::OpData::LinkThisCard { target: host }, false)
                },
            }),
            Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| terminal_marker_second_main(ctx),
            }),
        ],
        ..TERMINAL_MARKER_OPTION_DEF
    };
    static TERMINAL_PREFIX_OPTION: CardDef = CardDef {
        number: "T-TERMINAL-PREFIX-OPTION",
        effects: &[
            Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    terminal_marker_body(ctx, crate::OpData::PlaceThisCardFaceUpOnSecurity, true)
                },
            }),
            Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| terminal_marker_second_main(ctx),
            }),
        ],
        ..TERMINAL_MARKER_OPTION_DEF
    };

    #[test]
    fn public_security_terminal_option_markers_do_not_bypass_stops_or_drop_the_actual_option() {
        let registry = Registry::new(vec![
            &TERMINAL_MARKER_OPTION,
            &TERMINAL_LINK_OPTION,
            &TERMINAL_PREFIX_OPTION,
            &TERMINAL_BENEFIT_HOST,
            &TERMINAL_LEAVE_VICTIM,
            &TERMINAL_LEAVE_SENTINEL,
        ]);
        for terminal in [false, true] {
            for option in [
                &TERMINAL_MARKER_OPTION,
                &TERMINAL_LINK_OPTION,
                &TERMINAL_PREFIX_OPTION,
            ] {
                let victim = if terminal {
                    &TERMINAL_LEAVE_VICTIM
                } else {
                    &TERMINAL_LEAVE_SENTINEL
                };
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.memory = 6;
                game.next_iid = 10;
                game.players[0].battle = vec![
                    Instance::new(1, vec![TERMINAL_BENEFIT_HOST.number.into()]),
                    Instance::new(2, vec![victim.number.into()]),
                ];
                game.players[0].hand = vec![option.number.into()];
                game.players[0].deck = vec![TERMINAL_LEAVE_SENTINEL.number.into(); 2];
                game.players[1].security = vec![SecCard::up(TERMINAL_LEAVE_SENTINEL.number.into())];
                let mut engine = Engine::new(game, &registry);
                let original_hand = engine.committed().players[0].hand.clone();
                let original_security = engine.committed().players[1].security.clone();
                let action = Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                };
                assert!(
                    legal_actions(engine.committed(), &registry)
                        .unwrap()
                        .contains(&action)
                );
                let result = engine.act(action);
                if terminal {
                    assert_ne!(result, StepResult::AwaitDecision, "future Main cannot ask");
                    assert_eq!(engine.committed().winner(), Some(1));
                    assert_eq!(engine.committed().memory, 5, "actual use payment stands");
                    assert_eq!(
                        engine.committed().players[0].deck.len(),
                        2,
                        "future Draw is skipped"
                    );
                    assert!(
                        engine.committed().players[0].trash.is_empty(),
                        "cancelled routing cannot trash the Option"
                    );
                    assert!(
                        engine.committed().players[0].battle[0].links.is_empty(),
                        "cancelled Link marker cannot attach"
                    );
                    if option.number == TERMINAL_PREFIX_OPTION.number {
                        assert!(engine.committed().players[0].hand.is_empty());
                        assert_eq!(engine.committed().players[0].security.len(), 1);
                        assert_eq!(
                            engine.committed().players[0].security[0].card.identity.cid,
                            original_hand[0].identity.cid
                        );
                        assert!(engine.committed().players[0].security[0].faceup);
                    } else {
                        assert_eq!(
                            engine.committed().players[0].hand,
                            original_hand,
                            "same physical Option canonical source"
                        );
                        assert!(engine.committed().players[0].security.is_empty());
                    }
                    assert!(!engine.events().iter().any(|event| matches!(
                        event,
                        ClientEvent::Drew { .. } | ClientEvent::LinkAdded { .. }
                    )));
                } else {
                    assert_eq!(
                        result,
                        StepResult::AwaitDecision,
                        "normal second Main still asks"
                    );
                    let snapshot = serde_json::to_string(&engine.snapshot()).unwrap();
                    let mut restored =
                        Engine::restore(serde_json::from_str(&snapshot).unwrap(), &registry);
                    assert_eq!(engine.decision(), restored.decision());
                    for seat in 0..2 {
                        assert_eq!(
                            engine.event_log().project(crate::EventViewer::Seat(seat)),
                            restored.event_log().project(crate::EventViewer::Seat(seat)),
                            "pending public event prefix survives restore",
                        );
                        assert_eq!(
                            serde_json::to_value(
                                player_view(engine.game(), seat, &registry).unwrap()
                            )
                            .unwrap(),
                            serde_json::to_value(
                                player_view(restored.game(), seat, &registry).unwrap()
                            )
                            .unwrap()
                        );
                    }
                    assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
                    assert_eq!(
                        restored.answer_choice(Answer::Bool(false)),
                        StepResult::Idle
                    );
                    assert!(engine.committed().board_eq(restored.committed()));
                    assert_eq!(engine.events(), restored.events());
                    assert_eq!(engine.committed().winner(), None);
                    assert_eq!(engine.committed().players[0].deck.len(), 1);
                    if option.number == TERMINAL_LINK_OPTION.number {
                        assert_eq!(engine.committed().players[0].battle[0].links.len(), 1);
                        assert_eq!(
                            engine.committed().players[0].battle[0].links[0]
                                .identity
                                .cid,
                            original_hand[0].identity.cid
                        );
                    } else {
                        assert_eq!(engine.committed().players[0].security.len(), 1);
                        assert_eq!(
                            engine.committed().players[0].security[0].card.identity.cid,
                            original_hand[0].identity.cid
                        );
                    }
                }
                assert_eq!(engine.committed().players[1].security, original_security);
                assert!(engine.committed().owned_reveals.is_empty());
            }
        }
    }

    const TERMINAL_MARKER_SECURITY_DEF: CardDef = CardDef {
        number: "T-TERMINAL-MARKER-SECURITY",
        card_type: CardType::Option,
        colors: &[Color::Black],
        link: Some(LinkReq {
            cost: 0,
            ..LinkReq::EMPTY
        }),
        effects: &[
            Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        terminal_marker_body(ctx, crate::OpData::ReturnThisSecurityCard, false)
                    },
                },
            ),
            Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let _ = ctx.choose_yesno_prompt(&CHILD_QUESTION)?;
                        Ok(crate::OutcomeData::Nothing)
                    },
                },
            ),
        ],
        ..CardDef::EMPTY
    };
    static TERMINAL_MARKER_SECURITY: CardDef = TERMINAL_MARKER_SECURITY_DEF;
    static TERMINAL_BATTLE_SECURITY: CardDef = CardDef {
        number: "T-TERMINAL-BATTLE-SECURITY",
        effects: &[
            Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        terminal_marker_body(ctx, crate::OpData::PlaceThisOptionInBattle, false)
                    },
                },
            ),
            Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let _ = ctx.choose_yesno_prompt(&CHILD_QUESTION)?;
                        Ok(crate::OutcomeData::Nothing)
                    },
                },
            ),
        ],
        ..TERMINAL_MARKER_SECURITY_DEF
    };
    static TERMINAL_LINK_SECURITY: CardDef = CardDef {
        number: "T-TERMINAL-LINK-SECURITY",
        effects: &[
            Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let host = ctx
                            .game
                            .battle(ctx.controller)
                            .next()
                            .expect("real host")
                            .reference();
                        terminal_marker_body(
                            ctx,
                            crate::OpData::LinkThisCard { target: host },
                            false,
                        )
                    },
                },
            ),
            Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let _ = ctx.choose_yesno_prompt(&CHILD_QUESTION)?;
                        Ok(crate::OutcomeData::Nothing)
                    },
                },
            ),
        ],
        ..TERMINAL_MARKER_SECURITY_DEF
    };

    static TERMINAL_PREFIX_SECURITY: CardDef = CardDef {
        number: "T-TERMINAL-PREFIX-SECURITY",
        effects: &[
            Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        terminal_marker_body(ctx, crate::OpData::ReturnThisSecurityCard, true)
                    },
                },
            ),
            Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let _ = ctx.choose_yesno_prompt(&CHILD_QUESTION)?;
                        Ok(crate::OutcomeData::Nothing)
                    },
                },
            ),
        ],
        ..TERMINAL_MARKER_SECURITY_DEF
    };

    #[test]
    fn public_security_terminal_checked_markers_preserve_original_copy_face_and_position() {
        let registry = Registry::new(vec![
            &TERMINAL_MARKER_SECURITY,
            &TERMINAL_BATTLE_SECURITY,
            &TERMINAL_LINK_SECURITY,
            &TERMINAL_PREFIX_SECURITY,
            &TERMINAL_BENEFIT_HOST,
            &TERMINAL_LEAVE_VICTIM,
            &TERMINAL_LEAVE_SENTINEL,
        ]);
        for terminal in [false, true] {
            for faceup in [false, true] {
                for checked in [
                    &TERMINAL_MARKER_SECURITY,
                    &TERMINAL_BATTLE_SECURITY,
                    &TERMINAL_LINK_SECURITY,
                    &TERMINAL_PREFIX_SECURITY,
                ] {
                    let victim = if terminal {
                        &TERMINAL_LEAVE_VICTIM
                    } else {
                        &TERMINAL_LEAVE_SENTINEL
                    };
                    let mut game = Game::new();
                    game.phase = Phase::Main;
                    game.turn = 1;
                    game.memory = -6;
                    game.next_iid = 10;
                    game.players[0].battle = vec![
                        Instance::new(1, vec![TERMINAL_BENEFIT_HOST.number.into()]),
                        Instance::new(2, vec![victim.number.into()]),
                    ];
                    game.players[1].battle = vec![Instance::new(
                        3,
                        vec![TERMINAL_LEAVE_SENTINEL.number.into()],
                    )];
                    game.players[0].security = vec![
                        SecCard::up(TERMINAL_LEAVE_SENTINEL.number.into()),
                        SecCard {
                            card: checked.number.into(),
                            faceup,
                        },
                    ];
                    game.players[1].security =
                        vec![SecCard::up(TERMINAL_LEAVE_SENTINEL.number.into())];
                    game.players[0].deck = vec![TERMINAL_LEAVE_SENTINEL.number.into()];
                    let mut engine = Engine::new(game, &registry);
                    let original = engine.committed().players[0].security.clone();
                    let action = Action::Attack {
                        attacker: 3,
                        target: AttackTarget::Player,
                    };
                    assert!(
                        legal_actions(engine.committed(), &registry)
                            .unwrap()
                            .contains(&action)
                    );
                    let result = engine.act(action);
                    if !terminal {
                        assert_eq!(result, StepResult::AwaitDecision);
                        let snapshot = serde_json::to_string(&engine.snapshot()).unwrap();
                        let mut restored =
                            Engine::restore(serde_json::from_str(&snapshot).unwrap(), &registry);
                        assert_eq!(engine.decision(), restored.decision());
                        for seat in 0..2 {
                            assert_eq!(
                                engine.event_log().project(crate::EventViewer::Seat(seat)),
                                restored.event_log().project(crate::EventViewer::Seat(seat)),
                                "pending public event prefix survives restore",
                            );
                            assert_eq!(
                                serde_json::to_value(
                                    player_view(engine.game(), seat, &registry).unwrap()
                                )
                                .unwrap(),
                                serde_json::to_value(
                                    player_view(restored.game(), seat, &registry).unwrap()
                                )
                                .unwrap()
                            );
                        }
                        engine.answer_choice(Answer::Bool(false));
                        restored.answer_choice(Answer::Bool(false));
                        assert!(engine.committed().board_eq(restored.committed()));
                        assert_eq!(engine.events(), restored.events());
                    } else {
                        assert_ne!(result, StepResult::AwaitDecision);
                    }
                    assert_eq!(engine.committed().winner(), terminal.then_some(1));
                    if terminal {
                        if checked.number == TERMINAL_PREFIX_SECURITY.number {
                            assert_eq!(
                                engine.committed().players[0].security,
                                [original[0].clone()]
                            );
                            assert_eq!(engine.committed().players[0].hand.len(), 1);
                            assert_eq!(
                                engine.committed().players[0].hand[0].identity.cid,
                                original[1].card.identity.cid
                            );
                        } else {
                            assert_eq!(engine.committed().players[0].security, original);
                            assert!(engine.committed().players[0].hand.is_empty());
                        }
                        assert!(engine.committed().players[0].trash.is_empty());
                        assert_eq!(engine.committed().players[0].battle.len(), 2);
                        assert!(engine.committed().players[0].battle[0].links.is_empty());
                        assert_eq!(engine.committed().players[0].deck.len(), 1);
                        assert!(!engine.events().iter().any(|event| matches!(
                            event,
                            ClientEvent::Drew { .. } | ClientEvent::LinkAdded { .. }
                        )));
                        if checked.number != TERMINAL_PREFIX_SECURITY.number {
                            assert!(!engine.events().iter().any(|event| matches!(
                                event,
                                ClientEvent::SecurityCardMoved { .. }
                            )));
                        } else {
                            assert!(engine.events().iter().any(|event| matches!(
                                event,
                                ClientEvent::SecurityCardMoved { .. }
                            )));
                        }
                    } else {
                        assert_eq!(engine.committed().players[0].security.len(), 1);
                        assert_eq!(engine.committed().players[0].deck.len(), 0);
                        if checked.number == TERMINAL_MARKER_SECURITY.number
                            || checked.number == TERMINAL_PREFIX_SECURITY.number
                        {
                            assert_eq!(
                                engine.committed().players[0]
                                    .hand
                                    .iter()
                                    .filter(|card| card.number() == checked.number)
                                    .count(),
                                1
                            );
                        } else if checked.number == TERMINAL_BATTLE_SECURITY.number {
                            assert!(engine.committed().players[0].battle.iter().any(|card| {
                                card.top().is_some_and(|card| card == checked.number)
                            }));
                        } else {
                            assert_eq!(engine.committed().players[0].battle[0].links.len(), 1);
                        }
                    }
                    assert!(engine.committed().owned_reveals.is_empty());
                }
            }
        }
    }
    #[test]
    fn public_security_terminal_option_from_reveal_preserves_the_original_held_deck_slot() {
        let registry = Registry::new(vec![
            &TERMINAL_MARKER_OPTION,
            &TERMINAL_BENEFIT_HOST,
            &TERMINAL_LEAVE_VICTIM,
            &TERMINAL_LEAVE_SENTINEL,
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 6;
        game.players[0].battle = vec![
            Instance::new(1, vec![TERMINAL_BENEFIT_HOST.number.into()]),
            Instance::new(2, vec![TERMINAL_LEAVE_VICTIM.number.into()]),
        ];
        game.players[0].deck = vec![
            TERMINAL_LEAVE_SENTINEL.number.into(),
            TERMINAL_MARKER_OPTION.number.into(),
        ];
        game.players[1].security = vec![SecCard::up(TERMINAL_LEAVE_SENTINEL.number.into())];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let original = sim.game.players[0].deck.clone();
        let outer = site(&mut sim);
        let batch = sim
            .apply_in_run(&outer, |sim| {
                sim.apply_sequence(vec![Op::BeginReveal { player: 0, n: 1 }], None, 0, 0)
            })
            .unwrap()
            .reveal_batch(0)
            .unwrap();
        let original_held = sim.game.owned_deck_reveal(batch.0).unwrap().slots[0]
            .as_ref()
            .unwrap()
            .clone();
        assert_eq!(original_held.identity, original[1].identity);
        let result = sim.apply_in_run(&outer, |sim| {
            sim.apply_sequence(
                vec![Op::UseOptionFree {
                    player: 0,
                    source: OptionUseSource::Revealed {
                        batch,
                        offset: DeckOffset(0),
                    },
                    payment: Payment::FULL,
                    used_to_security: false,
                    waive_color: false,
                }],
                None,
                0,
                0,
            )
        });
        assert!(result.is_ok(), "no future Main question after Would Win");
        assert_eq!(sim.game.winner(), Some(1));
        assert_eq!(sim.game.memory, 5);
        assert_eq!(sim.game.players[0].deck, [original[0].clone()]);
        assert_eq!(sim.game.deck_count(0), 2);
        assert_eq!(
            sim.game.owned_deck_reveal(batch.0).unwrap().slots[0]
                .as_ref()
                .unwrap(),
            &original_held
        );
        assert!(sim.game.players[0].hand.is_empty());
        assert!(sim.game.players[0].trash.is_empty());
        assert!(sim.game.players[0].security.is_empty());
        assert!(sim.game.pending_play_under_cards.is_empty());
    }

    static TERMINAL_EMIT_OBSERVER: CardDef = CardDef {
        number: "T-TERMINAL-EMIT-OBSERVER",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::StartOf(Phase::Main),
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

    #[test]
    fn public_security_terminal_shared_publication_does_not_queue_new_responders() {
        let registry = Registry::new(vec![&TERMINAL_EMIT_OBSERVER]);
        for terminal in [false, true] {
            let mut game = Game::new();
            game.players[0].battle =
                vec![Instance::new(1, vec![TERMINAL_EMIT_OBSERVER.number.into()])];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            if terminal {
                assert!(
                    sim.apply_sequence(vec![Op::WinGame { player: 0 }], None, 0, 0)
                        .unwrap()
                        .took_effect(0)
                );
            }
            let order = sim.game.persistent_order.clone();
            let events = sim.events.clone();
            sim.emit_trigger(crate::LiveEvent::PhaseStarted(Phase::Main), 0)
                .unwrap();
            assert_eq!(sim.game.pending.len(), usize::from(!terminal));
            if terminal {
                assert_eq!(sim.game.persistent_order, order);
                assert_eq!(sim.events, events);
                assert!(sim.take_fault().is_none());
            }
        }
    }
    fn security_played_option_main(ctx: &Ctx) -> crate::RunResultData<crate::CardIdentities> {
        let victim = ctx
            .game
            .battle(ctx.controller)
            .last()
            .expect("real fixture victim")
            .reference();
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::BeginSecurityReveal {
                player: 1 - ctx.controller,
            },
            crate::OpData::Delete { iid: victim },
            crate::OpData::Draw {
                player: ctx.controller,
                n: 1,
            },
        ]))
    }
    static SECURITY_PLAYED_OPTION: CardDef = CardDef {
        number: "T-SECURITY-PLAYED-OPTION",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        effects: &[
            Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayThisSecurityCard,
                        ]))
                    },
                },
            ),
            Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_played_option_main(ctx),
            }),
            Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| terminal_marker_second_main(ctx),
            }),
        ],
        ..CardDef::EMPTY
    };
    static EFFECT_PLAY_OPTION_HOST: CardDef = CardDef {
        number: "T-EFFECT-PLAY-OPTION-HOST",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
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
        ..CardDef::EMPTY
    };

    #[test]
    fn public_security_terminal_effect_played_option_skips_later_main_and_canonical_restores_all_sources()
     {
        let registry = Registry::new(vec![
            &SECURITY_PLAYED_OPTION,
            &EFFECT_PLAY_OPTION_HOST,
            &TERMINAL_LEAVE_VICTIM,
            &TERMINAL_LEAVE_SENTINEL,
        ]);
        for terminal in [false, true] {
            for mode in ["check", "field-security", "hand-effect"] {
                let victim = if terminal {
                    &TERMINAL_LEAVE_VICTIM
                } else {
                    &TERMINAL_LEAVE_SENTINEL
                };
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.turn = usize::from(mode == "check");
                game.memory = if mode == "check" { -6 } else { 6 };
                game.next_iid = 10;
                game.players[0].battle = vec![
                    Instance::new(1, vec![EFFECT_PLAY_OPTION_HOST.number.into()]),
                    Instance::new(2, vec![victim.number.into()]),
                ];
                game.players[1].battle = vec![Instance::new(
                    3,
                    vec![TERMINAL_LEAVE_SENTINEL.number.into()],
                )];
                game.players[0].deck = vec![TERMINAL_LEAVE_SENTINEL.number.into(); 2];
                game.players[1].security = vec![SecCard::up(TERMINAL_LEAVE_SENTINEL.number.into())];
                if mode == "hand-effect" {
                    game.players[0].hand = vec![SECURITY_PLAYED_OPTION.number.into()];
                } else {
                    game.players[0].security = vec![
                        SecCard::up(TERMINAL_LEAVE_SENTINEL.number.into()),
                        SecCard::up(SECURITY_PLAYED_OPTION.number.into()),
                    ];
                }
                let mut engine = Engine::new(game, &registry);
                let original_hand = engine.committed().players[0].hand.clone();
                let original_security = engine.committed().players[0].security.clone();
                if mode == "field-security" {
                    // A valid engine-issued face-up security source goes through the same shared choke.
                    let mut state = engine.committed().clone();
                    let answers = [Answer::Bool(false)];
                    let mut sim = Sim::new(&mut state, &registry, &answers);
                    let report = sim
                        .apply_sequence(
                            vec![Op::PlaySecurityCardSelf {
                                player: 0,
                                index: 1,
                            }],
                            None,
                            0,
                            0,
                        )
                        .unwrap();
                    assert_eq!(sim.game.winner(), terminal.then_some(1));
                    if terminal {
                        assert!(!report.took_effect(0));
                        assert_eq!(sim.game.players[0].security, original_security);
                        assert!(sim.game.players[0].trash.is_empty());
                        assert_eq!(sim.game.players[0].deck.len(), 2);
                        assert!(!sim.events.iter().any(|event| matches!(
                            event,
                            ClientEvent::Drew { .. } | ClientEvent::SecurityCardMoved { .. }
                        )));
                    } else {
                        assert!(report.took_effect(0));
                        assert_eq!(sim.game.players[0].security.len(), 1);
                        assert_eq!(
                            sim.game.players[0]
                                .trash
                                .iter()
                                .filter(|card| card.number() == SECURITY_PLAYED_OPTION.number)
                                .count(),
                            1
                        );
                    }
                    continue;
                }
                let action = if mode == "check" {
                    Action::Attack {
                        attacker: 3,
                        target: AttackTarget::Player,
                    }
                } else {
                    Action::ActivateMain { iid: 1 }
                };
                assert!(
                    legal_actions(engine.committed(), &registry)
                        .unwrap()
                        .contains(&action)
                );
                let result = engine.act(action);
                if terminal {
                    assert_ne!(result, StepResult::AwaitDecision);
                    assert_eq!(engine.committed().winner(), Some(1));
                    assert_eq!(engine.committed().players[0].hand, original_hand);
                    assert_eq!(engine.committed().players[0].security, original_security);
                    assert!(engine.committed().players[0].trash.is_empty());
                    assert_eq!(engine.committed().players[0].deck.len(), 2);
                    assert!(!engine.events().iter().any(|event| matches!(
                        event,
                        ClientEvent::Drew { .. } | ClientEvent::SecurityCardMoved { .. }
                    )));
                } else {
                    assert_eq!(result, StepResult::AwaitDecision);
                    let snapshot = serde_json::to_string(&engine.snapshot()).unwrap();
                    let mut restored =
                        Engine::restore(serde_json::from_str(&snapshot).unwrap(), &registry);
                    assert_eq!(engine.decision(), restored.decision());
                    for seat in 0..2 {
                        assert_eq!(
                            engine.event_log().project(crate::EventViewer::Seat(seat)),
                            restored.event_log().project(crate::EventViewer::Seat(seat)),
                            "pending public event prefix survives restore",
                        );
                        assert_eq!(
                            serde_json::to_value(
                                player_view(engine.game(), seat, &registry).unwrap()
                            )
                            .unwrap(),
                            serde_json::to_value(
                                player_view(restored.game(), seat, &registry).unwrap()
                            )
                            .unwrap()
                        );
                    }
                    assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
                    assert_eq!(
                        restored.answer_choice(Answer::Bool(false)),
                        StepResult::Idle
                    );
                    assert!(engine.committed().board_eq(restored.committed()));
                    assert_eq!(engine.events(), restored.events());
                    assert_eq!(engine.committed().winner(), None);
                    assert_eq!(engine.committed().players[0].deck.len(), 1);
                    assert_eq!(
                        engine.committed().players[0]
                            .trash
                            .iter()
                            .filter(|card| card.number() == SECURITY_PLAYED_OPTION.number)
                            .count(),
                        1
                    );
                }
                assert!(engine.committed().owned_reveals.is_empty());
            }
        }
    }
}
