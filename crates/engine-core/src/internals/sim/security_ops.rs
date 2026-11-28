//! Security-stack ops — adds/trashes/flips/shuffles of the security zone and
//! the field→security moves, plus the security tutors.

use super::*;

use crate::decision::prompt::catalog::engine_sim_security_ops::{
    SECURITY_DECK_TOP_PICK, SECURITY_TRASH_PICK,
};

/// What a security search accepts: any of `any_traits` (empty = any trait) and, when set, one
/// card type (「デジモンカード」).
pub(super) struct SecurityWant<'a> {
    pub(super) any_traits: &'a [String],
    pub(super) card_type: Option<CardType>,
}

impl<'a> Sim<'a> {
    pub(super) fn inspect_own_top(
        &mut self,
        zone: CardZone,
        prompt: &PromptText,
        controller: Pid,
        source: Option<EffectSource<'_>>,
    ) -> Result<OpReport, NeedDecision> {
        let Some(player) = self.game.player(controller) else {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::Failed);
        };
        let (location, count) = match zone {
            CardZone::Deck => (ZoneId::Deck(controller), player.deck.len()),
            CardZone::EggDeck => (ZoneId::EggDeck(controller), player.egg_deck.len()),
            CardZone::Security => (ZoneId::Security(controller), player.security.len()),
            _ => {
                self.refuse(None, FailReason::Malformed);
                return Ok(OpReport::Failed);
            }
        };
        let Some(index) = count.checked_sub(1) else {
            return Ok(OpReport::Failed);
        };
        // Stop a preview before reading the identity, even when there is only one card.
        self.disclose_cards(location, &[index], Recipients::Private(controller))?;
        let card = match zone {
            CardZone::Deck => self.game.players[controller].deck[index].clone(),
            CardZone::EggDeck => self.game.players[controller].egg_deck[index].clone(),
            CardZone::Security => self.game.players[controller].security[index].card.clone(),
            _ => unreachable!(),
        };
        self.events.push_private(PrivateEvent::Inspection {
            viewer: controller,
            player: controller,
            zone: match zone {
                CardZone::Security => InspectionZone::Security,
                CardZone::EggDeck => InspectionZone::EggDeck,
                _ => InspectionZone::Deck,
            },
            cards: vec![card.number().clone()],
        });
        let acknowledged = self.read_answer(
            source.map_or(DecisionScope::default(), |s| s.decision_scope),
            controller,
            None,
            None,
            |answer| matches!(answer, Answer::Indices(indices) if indices.is_empty()).then_some(()),
        );
        if acknowledged.is_none() {
            return Err(NeedDecision::new(Decision {
                chooser: controller,
                kind: DecisionKind::ChooseCards {
                    locations: Vec::new(),
                    options: Vec::new(),
                    min: 0,
                    max: 0,
                    zones: Vec::new(),
                    name_keys: Vec::new(),
                    hidden: Vec::new(),
                    piles: Vec::new(),
                    positions: Vec::new(),
                    allow_none: false,
                },
                prompt: self
                    .effect_prompt(source, PickIntent::Choose, prompt)
                    .with_inspection(zone, &[card.number().clone()], None),
            }));
        }
        if zone == CardZone::EggDeck {
            self.decisions
                .authorize_card_use(self.applying_read_root, location, card.identity);
            Ok(OpReport::InspectedEgg(InspectedEgg {
                owner: controller,
                reference: card.identity,
            }))
        } else {
            Ok(OpReport::Took)
        }
    }

    pub(super) fn reveal_hand_card(
        &mut self,
        player: Pid,
        index: usize,
    ) -> Result<bool, NeedDecision> {
        if !self
            .game
            .players
            .get(player)
            .is_some_and(|p| index < p.hand.len())
        {
            return Ok(false);
        }
        self.disclose_cards(ZoneId::Hand(player), &[index], Recipients::Public)?;
        let card = self.game.players[player].hand[index].clone();
        self.events.push(ClientEvent::Revealed {
            player,
            cards: vec![card.number().clone()],
        });
        Ok(true)
    }

    pub(super) fn reveal_security_card(
        &mut self,
        player: Pid,
        index: usize,
    ) -> Result<bool, NeedDecision> {
        if !self
            .game
            .players
            .get(player)
            .is_some_and(|p| index < p.security.len())
        {
            return Ok(false);
        }
        self.disclose_cards(ZoneId::Security(player), &[index], Recipients::Public)?;
        let card = self.game.players[player].security[index].card.clone();
        // This public identity fact is not an attack check and emits no Security trigger.
        self.events.push(ClientEvent::SecurityChecked {
            attack_id: None,
            player,
            revealed: CardRef::named(card.number().clone()),
        });
        Ok(true)
    }

    /// Consume only a privately inspected slot after its selected identity is publicly disclosed.
    pub(super) fn add_inspected_security_to_hand(
        &mut self,
        batch: RevealBatch,
        index: usize,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            let Some(player) = sim
                .game
                .owned_reveal(batch.0)
                .filter(|held| {
                    held.player == controller
                        && sim.game.players.get(held.player).is_some()
                        && held.security.as_ref().is_some_and(|inspection| {
                            inspection.viewer == controller
                                && inspection.kind
                                    == crate::state::SecurityRevealKind::PrivateInspection
                        })
                })
                .map(|held| held.player)
            else {
                sim.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            };
            if !sim.disclose_inspected_security(batch.0, index)? {
                sim.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            }
            let Some(card) = sim
                .game
                .owned_reveal_slot_mut(batch.0)
                .and_then(Option::as_mut)
                .and_then(|held| held.slots.get_mut(index))
                .and_then(Option::take)
            else {
                sim.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            };
            sim.events.push(ClientEvent::Moved {
                player,
                from: Zone::Security,
                to: Zone::Hand,
                cards: vec![Some(card.number().clone())],
                from_iid: None,
            });
            sim.insert_known_card(
                ZoneId::Hand(player),
                usize::MAX,
                card,
                KnownIdentity::PUBLIC,
            );
            sim.emit_trigger(
                Event::SecurityRemoved {
                    cause: SecurityRemovalCause::EffectOtherRemoval,
                    players: vec![player],
                },
                generation,
            )?;
            sim.enqueue_card_added_to_hand_triggers(player, 1, generation)?;
            Ok(OpReport::counted(CountSubject::Cards, 1, true))
        })
    }

    /// §15-15-3: disclose, move the selected card directly, and shuffle the remainder.
    pub(super) fn reveal_all_security_choose(
        &mut self,
        player: Pid,
        destination: RevealedSecurityDestination,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        if player >= self.game.players.len() || self.game.players[player].security.is_empty() {
            let reason = if self.game.players.get(player).is_none() {
                FailReason::Malformed
            } else {
                FailReason::Gone
            };
            self.refuse(None, reason);
            return Ok(false);
        }
        self.disclose_zone(ZoneId::Security(player), Recipients::Public)?;
        let cards: Vec<CardId> = self.game.players[player]
            .security
            .iter()
            .map(|s| s.card.number().clone())
            .collect();
        self.events.push(ClientEvent::SecurityRevealedAll {
            player,
            cards: cards.clone(),
        });
        let pos = if cards.len() == 1 {
            0
        } else {
            let prompt = match destination {
                RevealedSecurityDestination::Trash => &SECURITY_TRASH_PICK,
                RevealedSecurityDestination::DeckTop => &SECURITY_DECK_TOP_PICK,
            };
            self.ask_mode_labeled(controller, cards, "", prompt)?
        };
        let removed = self.atomic_step(|sim| {
            if destination == RevealedSecurityDestination::DeckTop
                && !sim.deck_accepts_insertion(player)
            {
                return Ok(false);
            }
            let Some((card, known)) = sim.take_known_card(ZoneId::Security(player), pos) else {
                sim.refuse(None, FailReason::Gone);
                return Ok(false);
            };
            let to = match destination {
                RevealedSecurityDestination::Trash => Zone::Trash,
                RevealedSecurityDestination::DeckTop => Zone::DeckTop,
            };
            sim.events.push(ClientEvent::Moved {
                player,
                from: Zone::Security,
                to,
                cards: vec![Some(card.number().clone())],
                from_iid: None,
            });
            let zone = match destination {
                RevealedSecurityDestination::Trash => ZoneId::Trash(player),
                RevealedSecurityDestination::DeckTop => ZoneId::Deck(player),
            };
            sim.insert_known_card(zone, usize::MAX, card, known);
            // Q2010: a revealed card leaves security without being trashed from security.
            sim.emit_trigger(
                Event::SecurityRemoved {
                    cause: SecurityRemovalCause::EffectOtherRemoval,
                    players: vec![player],
                },
                generation,
            )?;
            Ok(true)
        })?;
        // §1-3-2: process the printed remainder even when the selected move is prohibited.
        self.apply_sequence(
            vec![Op::ShuffleSecurity { player }],
            None,
            controller,
            generation,
        )?;
        Ok(removed)
    }

    /// Privately inspect the full security stack, acknowledge an optional take, and publicly
    /// reveal the selected card before adding it to hand. The caller owns conditional Recovery
    /// and the final shuffle. A nonempty inspection always asks, including an all-miss pool.
    pub(super) fn search_security_to_hand(
        &mut self,
        player: Pid,
        want: SecurityWant<'_>,
        prompt: &PromptText,
        controller: Pid,
        generation: u32,
        source: Option<EffectSource<'_>>,
    ) -> Result<bool, NeedDecision> {
        let Some(security) = self.game.players.get(player).map(|p| &p.security) else {
            self.refuse(None, FailReason::Malformed);
            return Ok(false);
        };
        if security.is_empty() {
            self.refuse(None, FailReason::NothingToPlace);
            return Ok(false);
        }
        self.disclose_zone(ZoneId::Security(player), Recipients::Private(controller))?;
        self.events.push_private(PrivateEvent::Inspection {
            viewer: controller,
            player,
            zone: InspectionZone::Security,
            cards: self.game.players[player]
                .security
                .iter()
                .map(|s| s.card.number().clone())
                .collect(),
        });
        let candidates: Vec<usize> = self.game.players[player]
            .security
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                self.registry.get(&s.card).is_some_and(|def| {
                    want.card_type.is_none_or(|t| def.card_type == t)
                        && (want.any_traits.is_empty()
                            || crate::card_def::base_traits(def)
                                .any(|t| want.any_traits.iter().any(|wanted| wanted == t)))
                })
            })
            .map(|(index, _)| index)
            .collect();
        let options: Vec<CardId> = candidates
            .iter()
            .filter_map(|&i| self.game.players[player].security.get(i))
            .map(|s| s.card.number().clone())
            .collect();
        let max = u8::from(!options.is_empty());
        // The mandatory inspection acknowledgement cannot be auto-declined, even when
        // all identities were already known. Taking a card remains optional.
        let chosen = self.read_answer(
            source.map_or(DecisionScope::default(), |s| s.decision_scope),
            controller,
            None,
            None,
            |answer| {
                if let Answer::Indices(indices) = answer
                    && crate::ctx::valid_indices(indices, options.len(), 0, max)
                {
                    Some(indices.clone())
                } else {
                    None
                }
            },
        );
        let Some(chosen) = chosen else {
            let cards: Vec<CardId> = self.game.players[player]
                .security
                .iter()
                .map(|s| s.card.number().clone())
                .collect();
            let label = self
                .effect_prompt(source, PickIntent::Choose, prompt)
                .with_inspection(CardZone::Security, &cards, Some(&candidates));
            return Err(NeedDecision::new(Decision {
                chooser: controller,
                kind: DecisionKind::ChooseCards {
                    locations: Vec::new(),
                    options,
                    min: 0,
                    max,
                    zones: Vec::new(),
                    name_keys: Vec::new(),
                    hidden: Vec::new(),
                    piles: Vec::new(),
                    positions: Vec::new(),
                    allow_none: false,
                },
                prompt: label,
            }));
        };
        let Some(pos) = chosen.first().and_then(|&i| candidates.get(i)).copied() else {
            return Ok(false);
        };
        self.atomic_step(|sim| {
            sim.reveal_security_card(player, pos)?;
            let Some(card) = sim.remove_security_card(player, pos).map(|s| s.card) else {
                return Ok(false);
            };
            sim.events.push(ClientEvent::Moved {
                player,
                from: Zone::Security,
                to: Zone::Hand,
                cards: vec![Some(card.number().clone())],
                from_iid: None,
            });
            sim.insert_known_card(
                ZoneId::Hand(player),
                usize::MAX,
                card,
                KnownIdentity::PUBLIC,
            );
            sim.emit_trigger(
                Event::SecurityRemoved {
                    cause: SecurityRemovalCause::EffectOtherRemoval,
                    players: vec![player],
                },
                generation,
            )?;
            sim.enqueue_card_added_to_hand_triggers(player, 1, generation)?;
            Ok(true)
        })
    }

    /// N9b (ST22-10): the [`Op::TrashThisSecurityCardAt`] executor — trash the security card at
    /// `index` (0 = stack bottom) of `player`'s security stack. Named in the `Moved` fact iff it
    /// lay FACE UP (§3-7: only a face-up security card is public before it lands in the trash);
    /// fires the §13-1-6 `WhenSecurityRemoved` trigger; and — N9c — a card flagged
    /// `security_effects_on_effect_trash` then activates its `[Security]` effects (§15-16
    /// immediate, the effect-trash chain). Out-of-range `player`/`index` = no-op.
    pub(super) fn trash_security_card_at(
        &mut self,
        player: Pid,
        index: usize,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let in_range = self
            .game
            .players
            .get(player)
            .is_some_and(|pl| index < pl.security.len());
        if !in_range {
            let reason = if self.game.players.get(player).is_none() {
                FailReason::Malformed
            } else {
                FailReason::Gone
            };
            self.refuse(None, reason);
            return Ok(false);
        }
        let Some((card, trash_index)) = self.atomic_step(|sim| {
            sim.disclose_cards(ZoneId::Security(player), &[index], Recipients::Public)?;
            let Some(sec) = sim.remove_security_card(player, index) else {
                sim.refuse(None, FailReason::Gone);
                return Ok(None); // defensive (bounded above)
            };
            let public = sec.faceup;
            let card = sec.card;
            let trash_index = sim.game.players[player].trash.len();
            sim.insert_card(ZoneId::Trash(player), usize::MAX, card.clone());
            sim.events.push(ClientEvent::Moved {
                player,
                from: Zone::Security,
                to: Zone::Trash,
                cards: vec![public.then(|| card.number().clone())],
                from_iid: None,
            });
            // M-C §13-1-6: an actual security-count decrease.
            sim.emit_trigger(
                Event::SecurityRemoved {
                    cause: SecurityRemovalCause::EffectTrash,
                    players: vec![player],
                },
                generation,
            )?;
            Ok(Some((card, trash_index)))
        })?
        else {
            return Ok(false);
        };
        if self
            .registry
            .get(&card)
            .is_some_and(|d| d.security_effects_on_effect_trash)
        {
            self.enqueue_security_effects_from_trash(player, trash_index, generation)?;
        }
        Ok(true)
    }

    /// B5 (BT25-039 Sirenmon): the [`Op::PlaceThisSecurityCardUnder`] executor — move the
    /// security card at `(player, index)` under the field Digimon `host` as its BOTTOM digivolution
    /// card (§4-4-2; §8-1-2-7 NOT a digivolution — no `[When Digivolving]`). Removing the slot is a
    /// §13-1-6 security-count decrease → fires `WhenSecurityRemoved` (like
    /// [`Self::trash_security_card_at`]); the landing fires the single under-add choke
    /// (`Event::UnderPlaced` via [`Self::emit_under_placed_typed`]) + a NAMED
    /// [`ClientEvent::DigivolutionAdded`] (the box that emits this op just ran publicly, so the
    /// card's identity is public regardless of its former facing). Fail-closed: an out-of-range
    /// `player`/`index`, or a `host` that isn't a field Digimon (unknown / a Tamer / a facedown
    /// top), is a no-op — the security card stays put (never dropped).
    pub(super) fn place_security_card_under(
        &mut self,
        player: Pid,
        index: usize,
        host: Iid,
        controller: Pid,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            let in_range = sim
                .game
                .players
                .get(player)
                .is_some_and(|pl| index < pl.security.len());
            if !in_range {
                let reason = if sim.game.players.get(player).is_none() {
                    FailReason::Malformed
                } else {
                    FailReason::Gone
                };
                sim.refuse(None, reason);
                return Ok(false);
            }
            // Host validation BEFORE the slot is removed: a §4-3 field Digimon (battle or breeding)
            // including a Digi-Egg or a card that also has another field identity.
            let Some(_) = sim.find_field_instance(host) else {
                sim.refuse(Some(host), FailReason::Gone);
                return Ok(false);
            };
            let host_ok = sim.read_query(|reader| {
                reader
                    .board
                    .live_field_top(reader.registry, host)
                    .is_some_and(|c| c.is_digimon())
            })?;
            if !host_ok {
                sim.refuse(Some(host), FailReason::NotEligible);
                return Ok(false);
            }
            let Some(card) = sim.remove_security_card(player, index).map(|s| s.card) else {
                sim.refuse(None, FailReason::Gone);
                return Ok(false);
            };
            // §13-1-6: an actual security-count decrease (PENDING, resolved at the next §15-4 point).
            sim.emit_trigger(
                Event::SecurityRemoved {
                    cause: SecurityRemovalCause::EffectOtherRemoval,
                    players: vec![player],
                },
                generation,
            )?;
            // Re-find defensively (the emit is an enqueue, not a resolution — the board is unmoved,
            // but the host must never be indexed blind). A vanished host would strand the card:
            // conserve it to its owner's trash (no-panic), mirroring `place_under_as_digivolution`.
            let Some((hp, hzone, hix)) = sim.find_field_instance(host) else {
                sim.insert_card(ZoneId::Trash(player), usize::MAX, card);
                sim.refuse(Some(host), FailReason::Gone);
                return Ok(false);
            };
            let host_top = sim
                .field_stack(hp, hzone, hix)
                .last()
                .and_then(|c| c.face_up().cloned());
            sim.events.push(ClientEvent::DigivolutionAdded {
                from: None,
                host: CardRef {
                    iid: Some(host),
                    card: host_top,
                },
                card: CardRef::named(card.number().clone()),
            });
            // Round 2 (B3): the host's pile is an ATTACHED zone — the insert routes
            // through the one exit/entry so an `Under` anchor into it shifts (ADR 0009 red line 4;
            // the old `field_stack(..).insert(..)` alias was invisible to the guard).
            sim.insert_card(ZoneId::Under(host, UnderPile::Stack), 0, card.clone());
            // §15-5-3 / §15-8-3: the single under-add choke (self `WhenUnderPlaced` + the observer
            // sweeps). ADR-0011: the host gate above only settled that it IS a Digimon — if it is a
            // Tamer at the same time, the under-Tamer side fires too, and the choke decides that.
            sim.emit_under_placed_for_host(
                host,
                controller,
                vec![card],
                false,
                generation,
                placement_origin.clone(),
            )?;
            Ok(true)
        })
    }

    /// The [`Op::ToSecurityFromDeck`] arm of [`Sim::apply_op`].
    pub(super) fn op_to_security_from_deck(
        &mut self,
        player: Pid,
        n: u8,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            // B1: out-of-range pid → no-op (see Op::Draw).
            // M4 (BT9-103): when this add is effect-driven (`source.is_some`) and the
            // adding player is locked, SKIP the add entirely (Q1908: the effect ran, but no card
            // is added). A §13 check / rule add (`source == None`) is never locked.
            if !sim.security_accepts_insertion(player) {
                return Ok(OpReport::counted(CountSubject::Cards, 0, n == 0));
            }
            let mut added: Vec<CardId> = Vec::new();
            if source.is_some() && sim.cant_add_security_by_effect(controller) {
                sim.refuse(None, FailReason::PlayerLocked);
            } else {
                let len = sim.game.players.get(player).map_or(0, |p| p.deck.len());
                let slots = (len.saturating_sub(usize::from(n))..len)
                    .rev()
                    .map(|i| (ZoneId::Deck(player), i))
                    .collect();
                let slots = sim.order_placement_slots(
                    slots,
                    controller,
                    source,
                    PlacementDestination::Security(player),
                )?;
                let cards = sim.take_placement_slots(&slots);
                for (_, card, known) in cards.into_iter().rev() {
                    added.push(card.number().clone());
                    sim.insert_known_card(ZoneId::Security(player), usize::MAX, card, known);
                }
                // "Add N": all N, or the deck ran out (an out-of-range player adds nothing).
                if added.len() != n as usize {
                    let reason = if sim.game.players.get(player).is_none() {
                        FailReason::Malformed
                    } else {
                        FailReason::Gone
                    };
                    sim.refuse(None, reason);
                }
            }
            // Display fact: the actually-added count (face-down → count only). Emitted HERE (not
            // in `post_event`) so an M4-suppressed add logs nothing — `post_event` would blindly
            // report `n` moved even when the add was skipped.
            if !added.is_empty() {
                sim.events.push(ClientEvent::Moved {
                    player,
                    from: Zone::DeckTop,
                    to: Zone::Security,
                    cards: vec![None; added.len()],
                    from_iid: None,
                });
            }
            // M2: ≥1 card actually entered security — fire `CardAddedToSecurity` ONCE
            // (§4-27 batch). An empty deck (or an M4-suppressed add) adds nothing → no fire.
            // N2: the §16-6 face-DOWN facing — count only (round 4).
            if !added.is_empty() {
                sim.emit_trigger(
                    Event::CardAddedToSecurity {
                        members: vec![(player, SecurityAdd::FaceDown { count: added.len() })],
                    },
                    generation,
                )?;
            }
            Ok(OpReport::counted(
                CountSubject::Cards,
                added.len(),
                added.len() == n as usize,
            ))
        })
    }

    pub(super) fn op_trash_security_top(
        &mut self,
        player: Pid,
        n: u8,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        Ok(self
            .trash_security_together(&[(player, n)], generation)?
            .into_iter()
            .next()
            .unwrap_or(OpReport::Failed))
    }

    pub(super) fn trash_security_together(
        &mut self,
        targets: &[(Pid, u8)],
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        self.atomic_step(|sim| {
            let mut reports = vec![OpReport::Failed; targets.len()];
            let mut players = Vec::new();
            let mut arrivals = Vec::new();
            let mut seen = Vec::new();
            for (position, &(player, n)) in targets.iter().enumerate() {
                if player >= 2 || seen.contains(&player) {
                    sim.refuse(None, FailReason::Malformed);
                    continue;
                }
                seen.push(player);
                let mut cards = Vec::new();
                for _ in 0..n {
                    sim.disclose_top(ZoneId::Security(player), Recipients::Public)?;
                    let Some(sec) = sim.pop_security_card(player) else {
                        break;
                    };
                    let index = sim.game.players[player].trash.len();
                    cards.push(Some(sec.card.number().clone()));
                    sim.insert_card(ZoneId::Trash(player), usize::MAX, sec.card);
                    arrivals.push((player, index));
                }
                let actual = cards.len();
                if actual > 0 {
                    players.push(player);
                    sim.events.push(ClientEvent::Moved {
                        player,
                        from: Zone::Security,
                        to: Zone::Trash,
                        cards,
                        from_iid: None,
                    });
                }
                reports[position] =
                    OpReport::counted(CountSubject::Cards, actual, actual == n as usize);
                if actual < n as usize {
                    sim.refuse(None, FailReason::Gone);
                }
            }
            if !players.is_empty() {
                sim.emit_trigger(
                    Event::SecurityRemoved {
                        players,
                        cause: SecurityRemovalCause::EffectTrash,
                    },
                    generation,
                )?;
            }
            for (player, index) in arrivals {
                sim.enqueue_security_effects_from_trash(player, index, generation)?;
            }
            Ok(reports)
        })
    }

    /// The [`Op::ToSecurityFromTrash`] arm of [`Sim::apply_op`].
    #[allow(clippy::too_many_arguments)]
    pub(super) fn op_to_security_from_trash(
        &mut self,
        player: Pid,
        index: usize,
        top: bool,
        face_up: bool,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.place_loose_card_on_security(
            ZoneId::Trash(player),
            index,
            top,
            face_up,
            source,
            controller,
            generation,
        )
    }

    /// Single loose-card placements share rule routing, knowledge and actual-security receipts.
    #[allow(clippy::too_many_arguments)]
    fn place_loose_card_on_security(
        &mut self,
        from: ZoneId,
        index: usize,
        top: bool,
        face_up: bool,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            // BT9-103 Q1909/Q747: the requested action is prohibited before rule redirection.
            if source.is_some() && sim.cant_add_security_by_effect(controller) {
                sim.refuse(None, FailReason::PlayerLocked);
                return Ok(false);
            }
            let (player, from_zone) = match from {
                ZoneId::Hand(player) => (player, Zone::Hand),
                ZoneId::Trash(player) => (player, Zone::Trash),
                _ => {
                    sim.refuse(None, FailReason::Malformed);
                    return Ok(false);
                }
            };
            if sim.game.players.get(player).is_none() {
                sim.refuse(None, FailReason::Malformed);
                return Ok(false);
            }
            sim.probe_read_card(from, index)?;
            let Some(card) = super::zone_exit::card_at(sim.game, from, index) else {
                sim.refuse(None, FailReason::Gone);
                return Ok(false);
            };
            let egg = sim
                .registry
                .get(card)
                .is_some_and(|d| d.card_type == CardType::DigiEgg);
            if !egg && !sim.security_accepts_insertion(player) {
                return Ok(false);
            }
            if face_up && !egg {
                sim.disclose_cards(from, &[index], Recipients::Public)?;
            }
            let Some((card, known)) = sim.take_known_card(from, index) else {
                return Ok(false);
            };
            if egg {
                // §3-1-3-9-2: a Digi-Egg entering a private area other than a deck goes to
                // the Digi-Egg deck bottom. §15-1-9 still fulfills the placement condition.
                sim.insert_routed_card(
                    ZoneId::Security(player),
                    ZoneId::EggDeck(player),
                    0,
                    card,
                    known,
                );
                sim.events.push(ClientEvent::Moved {
                    player,
                    from: from_zone,
                    to: Zone::EggDeck,
                    cards: vec![None],
                    from_iid: None,
                });
                return Ok(true);
            }
            let number = card.number().clone();
            let destination = if top {
                sim.game.players[player].security.len()
            } else {
                0
            };
            sim.insert_security_card(
                player,
                destination,
                if face_up {
                    SecCard::up(card)
                } else {
                    SecCard::down(card)
                },
            );
            sim.decisions
                .information
                .remember(ZoneId::Security(player), destination, known);
            sim.events.push(ClientEvent::Moved {
                player,
                from: from_zone,
                to: Zone::Security,
                cards: vec![face_up.then(|| number.clone())],
                from_iid: None,
            });
            sim.emit_trigger(
                Event::CardAddedToSecurity {
                    members: vec![(player, SecurityAdd::placed(face_up, vec![number]))],
                },
                generation,
            )?;
            Ok(true)
        })
    }

    /// The [`Op::ShuffleSecurity`] arm of [`Sim::apply_op`].
    pub(super) fn op_shuffle_security(&mut self, player: Pid) -> bool {
        if player >= self.game.players.len() {
            self.refuse(None, FailReason::Malformed);
            return false;
        }
        if self.probe_shuffle(ZoneId::Security(player)).is_err() {
            return false;
        }
        // An empty stack has no order to re-randomise: the shuffle is still announced (the
        // display fact is unchanged), but it did nothing.
        let empty = self.game.players[player].security.is_empty();
        if empty {
            self.refuse(None, FailReason::NoChange);
        }
        {
            self.game.shuffle_security(player);
            self.prune_face_down_security_pending(player);
            self.decisions
                .information
                .shuffled(ZoneId::Security(player));
            // Display fact: the stack order was re-randomised (contents unchanged).
            self.events.push(ClientEvent::SecurityShuffled { player });
        }
        !empty
    }

    /// Whether the security-placement condition was fulfilled (§15-1-9 redirects included).
    pub(super) fn op_field_to_security(
        &mut self,
        iid: Iid,
        top: bool,
        face_up: bool,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let reports = self.move_field_together(
            &[iid],
            super::ops::FieldDestination::Security { top, face_up },
            source,
            controller,
            generation,
        )?;
        Ok(reports.first().is_some_and(OpReport::took))
    }

    pub(super) fn move_field_to_security(
        &mut self,
        iid: Iid,
        top: bool,
        face_up: bool,
    ) -> Result<Option<BattleMove>, NeedDecision> {
        let Some((p, ix)) = self.find_instance(iid) else {
            return Ok(None);
        };
        let destination = self.field_card_destination(iid, ZoneId::Security(p));
        if destination == Some(ZoneId::Security(p)) && !self.security_accepts_insertion(p) {
            return Ok(None);
        }
        let known = self.top_known(iid);
        let mut inst = self.remove_battle_instance(p, ix, PileExit::DiscloseUnder)?;
        let mut stack = std::mem::take(&mut inst.stack);
        let Some(card) = stack.pop() else {
            return Ok(None);
        };
        let moved = BattleMove {
            card: card.card.clone(),
            requested: MoveDestination::Zone(ZoneId::Security(p)),
            destination: destination.map(MoveDestination::Zone),
        };
        if let Some(zone) = destination {
            self.events.push(ClientEvent::LeftField {
                reason: Some(LeaveReason::EffectMove),
                card: CardRef {
                    iid: Some(iid),
                    card: (!card.face_down).then(|| card.card.number().clone()),
                },
                to: if zone == ZoneId::EggDeck(p) {
                    Zone::EggDeck
                } else {
                    Zone::Security
                },
                attack_id: self.current_attack_id(),
            });
            self.on_card_leaves_field(&card.card, p);
            if zone == ZoneId::EggDeck(p) {
                self.insert_routed_card(ZoneId::Security(p), zone, 0, card.card, known);
            } else {
                let index = if top {
                    self.game.players[p].security.len()
                } else {
                    0
                };
                self.insert_security_card(
                    p,
                    index,
                    if face_up {
                        SecCard::up(card.card)
                    } else {
                        SecCard::down(card.card)
                    },
                );
                self.decisions.information.remember(zone, index, known);
            }
        } else {
            self.game
                .note_placement(&card.card, PlacementZone::Security(p), true);
        }
        self.trash_left_under_cards(p, stack.into_iter().map(|c| c.card).collect(), inst.links);
        Ok(Some(moved))
    }

    /// The [`Op::FlipSecurityFaceUp`] arm of [`Sim::apply_op`].
    pub(super) fn op_flip_security_face_up(
        &mut self,
        player: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            // N5 (BT20-050/052/055/086; Q4370): flip the topmost FACE-DOWN security
            // card face up. The stack tail is its TOP (`security.push`/`pop` are the §13 check
            // side), so scan tail→head for the first card still face down. Q4370: a TOP card
            // that is already face up is skipped, so the NEXT face-down card down the stack is
            // the one flipped. Out-of-range player / empty / all-face-up = no-op (no panic).
            if let Some(ix) = sim
                .game
                .players
                .get(player)
                .and_then(|p| p.security.iter().rposition(|s| !s.faceup))
                && sim
                    .disclose_cards(ZoneId::Security(player), &[ix], Recipients::Public)
                    .is_err()
            {
                return Ok(false);
            }
            let flipped: Option<CardId> = sim.game.flip_security(player, true);
            // P2-2 (Goal 3): a hidden security card became PUBLIC — emit a rich reveal
            // event naming it (its identity is public once face up, §3-7). A no-op flip
            // (empty / all-face-up) yields `None` → nothing is emitted.
            Ok(if let Some(card) = flipped {
                sim.events.push(ClientEvent::SecurityCardFlippedFaceUp {
                    player,
                    card: CardRef::named(card),
                });
                // NEW-11 (EX11-004 Kapurimon Q5789): a face-down security card became
                // face up — broadcast so the "added ... face up" family reacts to a flip (never the
                // "placed" family). Only fired on a REAL flip (`flipped` is `Some`).
                sim.emit_trigger(Event::SecurityFlippedFaceUp { player }, generation)?;
                true
            } else {
                // Nothing face down to flip (or no such player).
                let reason = if sim.game.players.get(player).is_none() {
                    FailReason::Malformed
                } else {
                    FailReason::NoChange
                };
                sim.refuse(None, reason);
                false
            })
        })
    }

    /// The [`Op::FlipSecurityFaceDown`] arm of [`Sim::apply_op`].
    pub(super) fn op_flip_security_face_down(&mut self, player: Pid) -> bool {
        // N1 (BT23-043/045): the mirror of `Op::FlipSecurityFaceUp` — flip the
        // topmost FACE-UP security card face down (scan tail→head for the first card still
        // face up; an already-face-down top is skipped). Out-of-range player / empty /
        // all-face-down = no-op (no panic). Cost payability is the card layer's job (see
        // the op doc): a no-op flip here must stay silent.
        if let Some(index) = self
            .game
            .players
            .get(player)
            .and_then(|p| p.security.iter().rposition(|s| s.faceup))
        {
            self.decisions.information.remember(
                ZoneId::Security(player),
                index,
                KnownIdentity::PUBLIC,
            );
        }
        let flipped: Option<CardId> = self.game.flip_security(player, false);
        // The card was PUBLIC while face up (§3-7), so the hide event may name it — the
        // symmetric twin of the `SecurityCardFlippedFaceUp` reveal emit above. A no-op flip
        // emits nothing.
        if let Some(card) = flipped {
            self.events.push(ClientEvent::SecurityCardFlippedFaceDown {
                player,
                card: CardRef::named(card),
            });
            true
        } else {
            // Nothing face up to flip (or no such player).
            let reason = if self.game.players.get(player).is_none() {
                FailReason::Malformed
            } else {
                FailReason::NoChange
            };
            self.refuse(None, reason);
            false
        }
    }

    pub(super) fn op_top_card_to_security(
        &mut self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        Ok(self
            .move_stack_tops(
                &[iid],
                1,
                StackTopDestination::Security { top: true },
                source,
                controller,
                generation,
            )?
            .iter()
            .any(OpReport::took))
    }

    /// The [`Op::PlaceHandCardOnSecurityTopFacedown`] arm of [`Sim::apply_op`].
    #[allow(clippy::too_many_arguments)]
    pub(super) fn op_place_hand_card_on_security_top_facedown(
        &mut self,
        player: Pid,
        index: usize,
        bottom: bool,
        face_up: bool,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.place_loose_card_on_security(
            ZoneId::Hand(player),
            index,
            !bottom,
            face_up,
            source,
            controller,
            generation,
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::sim::Sim;
    use crate::sim::ops::events_of;
    use crate::*;

    #[test]
    fn loose_security_egg_redirects_fulfill_placement_without_security_addition() {
        static WATCHER: CardDef = CardDef {
            number: "T-SEC-ROUTE-WATCHER",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::CardAddedToSecurity,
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
        let registry = Registry::new(vec![
            crate::cards::card("EX11-003").unwrap(),
            crate::cards::card("ST1-02").unwrap(),
            &WATCHER,
        ]);
        for from_hand in [false, true] {
            for egg in [false, true] {
                for top in [false, true] {
                    for face_up in [false, true] {
                        for lock in [0, 1, 2] {
                            let mut game = Game::new();
                            let number = if egg { "EX11-003" } else { "ST1-02" };
                            if from_hand {
                                game.players[0].hand = vec![number.into()];
                            } else {
                                game.players[0].trash = vec![number.into()];
                            }
                            game.players[0].security = vec!["ST1-02".into()];
                            game.players[0].egg_deck = vec!["EX11-003".into()];
                            game.players[0]
                                .battle
                                .push(Instance::new(1, vec![WATCHER.number.into()]));
                            game.no_effect_security_adds_for = (lock == 2).then_some(0);
                            game.ensure_card_ids();
                            let copy = if from_hand {
                                game.players[0].hand[0].identity.cid
                            } else {
                                game.players[0].trash[0].identity.cid
                            };
                            let mut sim = Sim::new(&mut game, &registry, &[]);
                            if lock == 1 {
                                sim.begin_security_inspection(0).unwrap();
                            }
                            let op = if from_hand {
                                crate::OpData::PlaceHandCardOnSecurityTopFacedown {
                                    player: 0,
                                    index: 0,
                                    bottom: !top,
                                    face_up,
                                }
                            } else {
                                crate::OpData::ToSecurityFromTrash {
                                    player: 0,
                                    index: 0,
                                    top,
                                    face_up,
                                }
                            };
                            let source = Some(crate::sim::EffectSource::effect(
                                WATCHER.number,
                                crate::sim::BoxIdx::Effect(0),
                            ));
                            let report = sim.apply_sequence(vec![op], source, 0, 0).unwrap();
                            let security_added = !egg && lock == 0;
                            assert_eq!(report.cost_paid(), lock != 2 && (egg || lock == 0));
                            assert_eq!(sim.game.pending.len(), usize::from(security_added));
                            if egg && lock != 2 {
                                assert_eq!(sim.game.players[0].egg_deck[0].identity.cid, copy);
                                let known = sim
                                    .decisions
                                    .information
                                    .capture(sim.game, ZoneId::EggDeck(0), 0)
                                    .unwrap();
                                assert!(known.visible_to(0));
                                assert_eq!(known.is_public(), !from_hand);
                            } else if security_added {
                                let index = usize::from(top);
                                assert_eq!(
                                    sim.game.players[0].security[index].card.identity.cid,
                                    copy
                                );
                                assert_eq!(sim.game.players[0].security[index].faceup, face_up);
                            } else {
                                assert_eq!(
                                    if from_hand {
                                        sim.game.players[0].hand.len()
                                    } else {
                                        sim.game.players[0].trash.len()
                                    },
                                    1
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn field_egg_security_redirect_ignores_only_storage_insertion_lock() {
        let registry = Registry::new(vec![
            crate::cards::card("EX2-007").unwrap(),
            crate::cards::card("ST1-02").unwrap(),
        ]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["EX2-007".into()]));
        game.players[0].security = vec!["ST1-02".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.begin_security_inspection(0).unwrap();
        let moved = sim.move_field_to_security(1, true, true).unwrap().unwrap();
        assert!(matches!(
            moved.destination,
            Some(crate::sim::MoveDestination::Zone(ZoneId::EggDeck(0)))
        ));
        assert!(sim.game.players[0].battle.is_empty());
        assert_eq!(sim.game.players[0].egg_deck, ["EX2-007"]);
        assert!(sim.game.pending.is_empty());
    }

    #[test]
    fn inspected_security_add_reports_actual_move_and_keeps_other_slots_private() {
        static OBSERVER: CardDef = CardDef {
            number: "T-INSPECT-ADD-OBSERVER",
            card_type: CardType::Tamer,
            effects: &[
                Effect::new(
                    When::WhenSecurityRemoved,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |_| Ok(crate::OutcomeData::Nothing),
                    },
                ),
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
            ],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&OBSERVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0]
            .battle
            .push(Instance::new(1, vec![OBSERVER.number.into()]));
        g.players[0].security = vec![
            SecCard::down("A".into()),
            SecCard::down("B".into()),
            SecCard::down("A".into()),
        ];
        g.players[0].deck = vec!["PUBLIC-DECK".into()];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let inspect = sim
            .apply_sequence(
                vec![crate::OpData::InspectSecurity { player: 0 }],
                None,
                0,
                0,
            )
            .unwrap();
        let batch = inspect.reveal_batch(0).unwrap();
        assert_eq!(inspect.count(0), 3);
        assert!(sim.game.players[0].security.is_empty());
        assert_eq!(sim.game.security_count(0), 3);
        assert!(sim.events.iter().all(|event| matches!(event, ClientEvent::CardsInspected { cards, .. } if cards.iter().all(Option::is_none))));
        assert!(sim.game.pending.is_empty());
        let ctx = Ctx::new(
            sim.game,
            &reg,
            None,
            None,
            1,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(ctx.runtime_revealed(batch).is_empty());
        assert!(
            ctx.runtime_picked_inspected_security_card_prompt(batch, &super::SECURITY_TRASH_PICK)
                .unwrap()
                .is_none()
        );
        for (attempt, index, controller) in [
            (batch, 1, 1),
            (batch, usize::MAX, 0),
            (RevealBatch::new(usize::MAX), 0, 0),
        ] {
            let failed = sim
                .apply_sequence(
                    vec![crate::OpData::AddInspectedSecurityToHand {
                        batch: attempt,
                        index,
                    }],
                    None,
                    controller,
                    0,
                )
                .unwrap();
            assert_eq!(failed.count(0), 0);
            assert!(!failed.took_effect(0));
            assert!(!failed.cost_paid());
        }
        assert!(sim.events.iter().all(|event| !matches!(
            event,
            ClientEvent::Revealed { .. } | ClientEvent::Moved { .. }
        )));
        assert!(sim.game.players[0].hand.is_empty());
        assert_eq!(sim.game.security_count(0), 3);
        assert!(sim.game.pending.is_empty());
        let public = sim
            .apply_sequence(
                vec![crate::OpData::BeginReveal { player: 0, n: 1 }],
                None,
                0,
                0,
            )
            .unwrap()
            .reveal_batch(0)
            .unwrap();
        let failed = sim
            .apply_sequence(
                vec![crate::OpData::AddInspectedSecurityToHand {
                    batch: public,
                    index: 0,
                }],
                None,
                0,
                0,
            )
            .unwrap();
        assert!(!failed.cost_paid());
        assert_eq!(failed.count(0), 0);
        assert_eq!(
            sim.game.owned_reveal(public.0).unwrap().slots[0]
                .as_ref()
                .map(|card| card.as_str()),
            Some("PUBLIC-DECK")
        );
        sim.apply_sequence(
            vec![crate::OpData::TrashRevealed { batch: public }],
            None,
            0,
            0,
        )
        .unwrap();
        let before = sim.events.len();
        let added = sim
            .apply_sequence(
                vec![crate::OpData::AddInspectedSecurityToHand { batch, index: 1 }],
                None,
                0,
                0,
            )
            .unwrap();
        assert_eq!(added.count(0), 1);
        assert!(added.took_effect(0));
        assert!(added.cost_paid());
        assert_eq!(sim.game.players[0].hand, ["B"]);
        assert!(sim.game.players[0].security.is_empty());
        assert_eq!(sim.game.security_count(0), 2);
        let events = &sim.events[before..];
        let reveal = events.iter().position(|event| matches!(event, ClientEvent::Revealed { player: 0, cards } if cards == &["B"])).unwrap();
        let moved = events.iter().position(|event| matches!(event, ClientEvent::Moved { player: 0, from: Zone::Security, to: Zone::Hand, cards, .. } if cards == &[Some("B".into())])).unwrap();
        assert!(reveal < moved);
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, ClientEvent::Revealed { .. }))
                .count(),
            1
        );
        assert!(!events.iter().any(|event| matches!(
            event,
            ClientEvent::SecurityChecked { .. } | ClientEvent::SecurityRevealedAll { .. }
        )));
        let held = sim.game.owned_reveal(batch.0).unwrap();
        assert_eq!(
            held.slots
                .iter()
                .map(|c| c.as_ref().map(|c| c.as_str()))
                .collect::<Vec<_>>(),
            [Some("A"), None, Some("A")]
        );
        let known = &held.security.as_ref().unwrap().known;
        assert!(!known[0].is_public());
        assert!(known[1].is_public());
        assert!(!known[2].is_public());
        assert_eq!(sim.game.pending.len(), 2);
        assert_eq!(
            sim.game
                .pending
                .iter()
                .filter(|pending| matches!(&pending.event, crate::LiveEvent::SecurityRemoved { players, .. } if players == &[0]))
                .count(),
            1
        );
        assert_eq!(
            sim.game
                .pending
                .iter()
                .filter(|pending| matches!(
                    pending.event,
                    crate::LiveEvent::CardAddedToHand {
                        player: 0,
                        count: 1,
                        ..
                    }
                ))
                .count(),
            1
        );
        let answers = [Answer::Indices(vec![1])];
        let ctx = Ctx::new(
            sim.game,
            &reg,
            None,
            None,
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        );
        let picked = ctx
            .runtime_picked_inspected_security_card_prompt(batch, &super::SECURITY_TRASH_PICK)
            .unwrap()
            .unwrap();
        assert_eq!(
            picked.index, 2,
            "the compact choice returns its original owned slot"
        );
        assert_eq!(picked.card, "A");
        let repeated = sim
            .apply_sequence(
                vec![crate::OpData::AddInspectedSecurityToHand { batch, index: 1 }],
                None,
                0,
                0,
            )
            .unwrap();
        assert!(!repeated.cost_paid());
        assert!(!repeated.took_effect(0));
        assert_eq!(repeated.count(0), 0);
        assert_eq!(sim.game.players[0].hand, ["B"]);
        assert_eq!(sim.game.pending.len(), 2);
        sim.apply_sequence(
            vec![crate::OpData::FinishSecurityInspection { batch }],
            None,
            0,
            0,
        )
        .unwrap();
        assert!(sim.game.owned_reveals.is_empty());
        assert_eq!(sim.game.players[0].security.len(), 2);
        assert!(
            sim.game.players[0]
                .security
                .iter()
                .all(|card| card.card == "A" && !card.faceup)
        );
        assert_eq!(
            sim.game.pending.len(),
            2,
            "ordinary triggers remain pending through finish"
        );
        assert_eq!(
            sim.events[before..]
                .iter()
                .filter(|event| matches!(event, ClientEvent::Revealed { .. }))
                .count(),
            1
        );
        assert_eq!(
            sim.events[before..]
                .iter()
                .filter(|event| matches!(event, ClientEvent::SecurityShuffled { player: 0 }))
                .count(),
            1
        );
    }

    #[test]
    fn inspected_security_add_preview_stops_before_private_disclosure_or_consumption() {
        let reg = Registry::new(vec![]);
        for faceup in [false, true] {
            let mut g = Game::new();
            g.players[0].security = vec![SecCard {
                card: "SELECTED".into(),
                faceup,
            }];
            let mut sim = Sim::new(&mut g, &reg, &[]);
            let batch = sim
                .apply_sequence(
                    vec![crate::OpData::InspectSecurity { player: 0 }],
                    None,
                    0,
                    0,
                )
                .unwrap()
                .reveal_batch(0)
                .unwrap();
            sim.used = 1;
            sim.probe = Some(crate::sim::ProbeRun::new(0, 0));
            let result = sim.apply_sequence(
                vec![crate::OpData::AddInspectedSecurityToHand { batch, index: 0 }],
                None,
                0,
                0,
            );
            if faceup {
                let applied = result.unwrap();
                assert_eq!(applied.count(0), 1);
                assert!(applied.cost_paid());
                assert_eq!(sim.game.players[0].hand, ["SELECTED"]);
                assert!(
                    sim.decisions
                        .information
                        .capture(sim.game, ZoneId::Hand(0), 0)
                        .unwrap()
                        .is_public()
                );
            } else {
                let need = result.unwrap_err();
                assert_eq!(
                    need.0.prompt.label.unwrap().en,
                    "Preview paused before unknown information"
                );
                assert!(sim.game.players[0].hand.is_empty());
                assert_eq!(sim.game.security_count(0), 1);
                let held = sim.game.owned_reveal(batch.0).unwrap();
                assert_eq!(
                    held.slots[0].as_ref().map(|card| card.as_str()),
                    Some("SELECTED")
                );
                assert!(!held.security.as_ref().unwrap().known[0].is_public());
                assert!(sim.events.iter().all(|event| matches!(event, ClientEvent::CardsInspected { cards, .. } if cards.iter().all(Option::is_none))));
                assert!(sim.game.pending.is_empty());
            }
            assert!(
                !sim.events
                    .iter()
                    .any(|event| matches!(event, ClientEvent::Revealed { .. })),
                "private stops first; face-up was already public"
            );
        }
    }

    #[test]
    fn ex3_029_original_pick_controls_recovery_after_actual_failed_add() {
        static BLUE: CardDef = CardDef {
            number: "T-INSPECT-BLUE",
            colors: &[Color::Blue],
            ..CardDef::EMPTY
        };
        fn context<'a>(game: &'a Game, reg: &'a Registry, card: &'static CardDef) -> Ctx<'a> {
            Ctx::new(
                game,
                reg,
                None,
                Some(card.number.into()),
                0,
                crate::LiveEvent::InvokedOnPlay { iid: 1 },
                When::OnPlay,
                None,
                None,
                None,
                &[],
                0,
            )
        }
        let full = crate::card_registry();
        let card = full.get("EX3-029").unwrap();
        let reg = Registry::new(vec![card, &BLUE]);
        for yellow in [false, true] {
            for deck_available in [false, true] {
                let selected = if yellow { card.number } else { BLUE.number };
                let mut g = Game::new();
                g.players[0].security = vec![
                    SecCard::down(BLUE.number.into()),
                    SecCard::down(selected.into()),
                ];
                if deck_available {
                    g.players[0].deck = vec![BLUE.number.into()];
                }
                let mut sim = Sim::new(&mut g, &reg, &[]);
                let site = crate::sim::RunSite::new(
                    &card.effects[0],
                    None,
                    Some(card.number.into()),
                    0,
                    crate::LiveEvent::InvokedOnPlay { iid: 1 },
                );
                sim.begin_run(&site.scope);
                let crate::OutcomeData::ThenSequence { ops, then } = card.effects[0]
                    .test_run(&crate::ActivationCtx::new(context(sim.game, &reg, card)))
                    .unwrap()
                else {
                    panic!("inspect first")
                };
                let inspected = sim
                    .apply_in_run(&site, |sim| sim.apply_sequence(ops, None, 0, 0))
                    .unwrap();
                let answers = [Answer::Indices(vec![1])];
                let ctx = Ctx::new(
                    sim.game,
                    &reg,
                    None,
                    Some(card.number.into()),
                    0,
                    crate::LiveEvent::InvokedOnPlay { iid: 1 },
                    When::OnPlay,
                    None,
                    None,
                    None,
                    &answers,
                    0,
                );
                let crate::OutcomeData::ThenSequence { ops, then } =
                    then(&ctx, &inspected).unwrap()
                else {
                    panic!("selected add")
                };
                // Consume the exact selected slot first, then execute the card's now-stale add.
                // Both receipts come from real ops; the continuation must retain the original card.
                let already_added = sim
                    .apply_in_run(&site, |sim| sim.apply_sequence(ops.clone(), None, 0, 0))
                    .unwrap();
                assert_eq!(already_added.count(0), 1);
                let failed = sim
                    .apply_in_run(&site, |sim| sim.apply_sequence(ops, None, 0, 0))
                    .unwrap();
                assert_eq!(failed.count(0), 0);
                assert!(!failed.cost_paid());
                let rest = then(&context(sim.game, &reg, card), &failed).unwrap();
                let finish = if yellow {
                    let crate::OutcomeData::ThenSequence { ops, then } = rest else {
                        panic!("yellow still recovers after failed add")
                    };
                    assert!(matches!(
                        ops.as_slice(),
                        [crate::OpData::ToSecurityFromDeck { player: 0, n: 1 }]
                    ));
                    let recovery = sim
                        .apply_in_run(&site, |sim| sim.apply_sequence(ops, None, 0, 0))
                        .unwrap();
                    assert_eq!(recovery.count(0), usize::from(deck_available));
                    then(&context(sim.game, &reg, card), &recovery).unwrap()
                } else {
                    rest
                };
                let crate::OutcomeData::Sequence(ops) = finish else {
                    panic!("finish regardless of recovery receipt")
                };
                assert!(matches!(
                    ops.as_slice(),
                    [crate::OpData::FinishSecurityInspection { .. }]
                ));
                sim.apply_in_run(&site, |sim| sim.apply_sequence(ops, None, 0, 0))
                    .unwrap();
                assert!(sim.game.owned_reveals.is_empty());
                assert_eq!(
                    sim.game.security_count(0),
                    1 + usize::from(yellow && deck_available)
                );
                assert_eq!(sim.game.players[0].hand, [selected]);
                assert_eq!(
                    sim.events
                        .iter()
                        .filter(|event| matches!(
                            event,
                            ClientEvent::SecurityShuffled { player: 0 }
                        ))
                        .count(),
                    1
                );
            }
        }
    }

    // M8 §1-3-10: shuffling the security stack makes public (face-up) cards private FIRST —
    // every card is face down after an `Op::ShuffleSecurity`.
    #[test]
    fn shuffle_security_flips_faceup_cards_facedown() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].security = vec![
            SecCard::up("T-A".into()),
            SecCard::down("T-B".into()),
            SecCard::up("T-C".into()),
        ];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(crate::OpData::ShuffleSecurity { player: 0 }, None, 0, 0)
            .expect("no pause");
        drop(sim);
        assert_eq!(g.players[0].security.len(), 3);
        assert!(
            g.players[0].security.iter().all(|s| !s.faceup),
            "§1-3-10: no card stays face up through a shuffle"
        );
    }

    #[test]
    fn security_check_paths_log_the_card_destination() {
        // §13-1-8-4 trash and the M3 return-to-hand both follow a public SecurityChecked,
        // so the destination move is logged NAMED. (Lens-2 review missed paths.)
        let reg = crate::card_registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 3;
        g.players[0].battle.push(Instance {
            iid: 1,
            stack: vec!["ST1-06".into()],
            links: vec![],
            suspended: false,
            played_this_turn: false,
            installed: vec![],
            buffs: vec![],
            entered_by_effect: false,
            digivolved_by_effect: false,
            entered_turn: 0,
        });
        g.players[1].security = vec!["ST1-03".into()]; // plain Digimon: battles, then trashed
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.attack(
            1,
            crate::AttackTargetData::Player,
            super::AttackFlags::NORMAL,
            0,
        )
        .expect("attack");
        let evs = sim.take_events();
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::SecurityCardMoved {
                    attack_id: Some(1),
                    player: 1,
                    card,
                    to: Zone::Trash,
                    to_iid: None,
                } if card == "ST1-03"
            )),
            "the checked card's trip to the trash is logged: {evs:?}"
        );
    }

    #[test]
    fn placing_the_effect_card_follows_its_lifetime_in_security() {
        let reg = crate::card_registry();
        for remove_effect_card in [false, true] {
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["ST1-03".into()]));
            game.players[0].security = vec![
                SecCard::down("ST1-01".into()),
                SecCard::up("BT25-039".into()),
            ];
            let mut sim = Sim::new(&mut game, &reg, &[]);
            let card = SecurityEffectCard {
                owner: 0,
                reference: sim.game.players[0].security[1].card.identity,
            };
            sim.decisions
                .authorize_card_use(None, ZoneId::Security(0), card.reference);
            let applied = sim
                .apply_sequence(
                    vec![
                        Op::TrashThisSecurityCardAt {
                            player: 0,
                            index: usize::from(remove_effect_card),
                        },
                        Op::PlaceThisSecurityCardUnder { card, host: 1 },
                    ],
                    None,
                    0,
                    0,
                )
                .unwrap();
            assert_eq!(applied.took_effect(1), !remove_effect_card);
            if remove_effect_card {
                assert_eq!(sim.game.players[0].security[0].card, "ST1-01");
                assert_eq!(sim.game.players[0].battle[0].stack.len(), 1);
            } else {
                assert!(sim.game.players[0].security.is_empty());
                assert_eq!(sim.game.players[0].battle[0].stack[0].card, "BT25-039");
            }
        }
    }

    // N9b no-panic: an out-of-range `TrashThisSecurityCardAt` (player or index) is a no-op.
    #[test]
    fn trash_this_security_card_at_out_of_range_is_noop() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].security = vec![SecCard::up("T-A".into())];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        for (player, index) in [(0usize, 5usize), (7, 0)] {
            sim.apply_op(
                crate::OpData::TrashThisSecurityCardAt { player, index },
                None,
                0,
                0,
            )
            .expect("no pause");
        }
        drop(sim);
        assert_eq!(g.players[0].security.len(), 1, "stack untouched");
        assert!(g.players[0].trash.is_empty());
    }

    // N9b: an in-range trash moves the card to the trash, names it iff it lay FACE UP
    // (§3-7 publicity), and fires the §13-1-6 SecurityRemoved trigger machinery.
    #[test]
    fn trash_this_security_card_at_names_only_faceup() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].security = vec![SecCard::down("T-DOWN".into()), SecCard::up("T-UP".into())];
        let evs = events_of(
            &mut g,
            &reg,
            vec![
                crate::OpData::TrashThisSecurityCardAt {
                    player: 0,
                    index: 1,
                },
                crate::OpData::TrashThisSecurityCardAt {
                    player: 0,
                    index: 0,
                },
            ],
        );
        assert!(g.players[0].security.is_empty());
        assert_eq!(
            g.players[0].trash,
            vec!["T-UP".to_string(), "T-DOWN".to_string()]
        );
        let moved: Vec<Vec<Option<CardId>>> = evs
            .into_iter()
            .filter_map(|e| match e {
                ClientEvent::Moved {
                    from: Zone::Security,
                    to: Zone::Trash,
                    cards,
                    ..
                } => Some(cards),
                _ => None,
            })
            .collect();
        assert_eq!(moved.len(), 2);
        assert_eq!(moved[0], vec![Some("T-UP".to_string())], "face-up = named");
        assert_eq!(moved[1], vec![None], "face-down = count only");
    }
}
