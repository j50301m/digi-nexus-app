//! Under-card placement ops — digivolution-card and under-Tamer stack surgery:
//! place/trash/return of cards under a host, the face-down stores, and playing
//! cards back out from under a host.

use super::*;
use crate::ctx::CHOSEN_TRASH_PICK;
use crate::ctx::DIGIBURST_TRASH_PICK;

/// An actual move, retaining only information which was already public.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct UnderCardMoved {
    pub owner: Pid,
    pub destination: CardDestination,
    pub public_card: Option<CardId>,
}

struct UnderPlacement {
    placed: bool,
    /// Actual public cards placed.
    placed_ids: Vec<CardInstance>,
}

impl UnderPlacement {
    /// Nothing placed (an unknown host / out-of-range index).
    const NONE: UnderPlacement = UnderPlacement {
        placed: false,
        placed_ids: Vec::new(),
    };
}

// The keyword cost and ordinary chosen trash use distinct player prompts.

// §16-12: declare only a number the target can supply.
use crate::decision::prompt::catalog::engine_sim_under_cards::DE_DIGIVOLVE_DECLARE;

/// Everything a named-under-card question needs that its executor cannot derive: the referrer
/// §2-3-1-2 reads the name FOR (the rule is symmetric, so a collision name needs one), the card the
/// window names as its source, and the card-authored label. The first two come from the running
/// effect, the third from the op — all three are the ASKING card's, which is why they travel
/// together. `referrer` / `card` are empty when the op reached its executor without a source.
pub(super) struct NamedPick {
    referrer: Option<&'static CardDef>,
    card: String,
    label: PromptText,
}

impl NamedPick {
    pub(super) fn of(
        registry: &Registry,
        source: Option<EffectSource<'_>>,
        label: PromptText,
    ) -> Self {
        NamedPick {
            referrer: source.and_then(|s| registry.get(s.card)),
            card: source.map(|s| s.card.to_string()).unwrap_or_default(),
            label,
        }
    }
}

impl<'a> Sim<'a> {
    pub(super) fn trash_digivolution_together(
        &mut self,
        trash: DigivolutionTrash,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let processing_count = match &trash {
            DigivolutionTrash::Chosen { count, .. } => *count,
            _ => None,
        };
        let (operations, shape): (Vec<(Iid, Op, Declared)>, _) = match trash {
            DigivolutionTrash::Bottom { targets, count } => (
                targets
                    .into_iter()
                    .map(|iid| (iid, Op::TrashBottomDigivolution { iid, count }, count))
                    .collect(),
                TrashDigivolutionShape::Bottom(count),
            ),
            DigivolutionTrash::Top { targets, count } => (
                targets
                    .into_iter()
                    .map(|iid| {
                        (
                            iid,
                            Op::TrashTopDigivolution { iid, count },
                            Declared::Fixed(count),
                        )
                    })
                    .collect(),
                TrashDigivolutionShape::Top(count),
            ),
            DigivolutionTrash::Chosen { cards, .. } => {
                let mut groups: Vec<(Iid, Vec<SelectedUnderCard>)> = Vec::new();
                for card in cards {
                    if let Some((_, selected)) =
                        groups.iter_mut().find(|(host, _)| *host == card.host)
                    {
                        if !selected.contains(&card) {
                            selected.push(card);
                        }
                    } else {
                        groups.push((card.host, vec![card]));
                    }
                }
                let requested = match processing_count {
                    Some(Declared::Fixed(n)) => Declared::Fixed(n),
                    _ => Declared::Fixed(
                        u8::try_from(groups.iter().map(|(_, cards)| cards.len()).sum::<usize>())
                            .unwrap_or(u8::MAX),
                    ),
                };
                let operations = groups
                    .into_iter()
                    .map(|(iid, stack_indices)| {
                        let local =
                            Declared::Fixed(u8::try_from(stack_indices.len()).unwrap_or(u8::MAX));
                        (
                            iid,
                            Op::TrashDigivolutionAt {
                                iid,
                                stack_indices,
                                count: None,
                            },
                            local,
                        )
                    })
                    .collect();
                (operations, TrashDigivolutionShape::Choose(requested))
            }
        };
        let mut reports = vec![OpReport::Failed; operations.len()];
        let mut eligible = Vec::new();
        let mut targets = Vec::new();
        for (position, (iid, op, count)) in operations.into_iter().enumerate() {
            if targets.contains(&iid) {
                continue;
            }
            if let Checked::DidNotRun(report) =
                self.checkpoint_before_redirect(&op, source, controller, generation)?
            {
                reports[position] = report;
            } else {
                targets.push(iid);
                eligible.push((position, iid, op, count));
            }
        }
        if !source.is_some_and(|s| s.overwrite_processing)
            && let Some((host, actual)) =
                self.poll_would_trash_digivolution(&targets, shape, generation)?
        {
            for iid in targets {
                self.refuse(Some(iid), FailReason::Prevented);
            }
            let declared = match shape {
                TrashDigivolutionShape::Bottom(n) | TrashDigivolutionShape::Choose(n) => n,
                TrashDigivolutionShape::Top(n) => Declared::Fixed(n),
            };
            return Ok(OpReport::simultaneous(vec![OpReport::counted(
                CountSubject::DigivolutionCards { host },
                actual,
                processing_count.unwrap_or(declared).complete(actual),
            )]));
        }
        let mut ready = Vec::new();
        for (position, iid, op, count) in eligible {
            match self.checkpoint_after_redirect(&op, source, controller, generation)? {
                Checked::RunOn(open, _) => {
                    ready.push((position, iid, open, count));
                }
                Checked::DidNotRun(report) => reports[position] = report,
                _ => {}
            }
        }
        ready.sort_by_key(|(_, iid, ..)| {
            self.find_instance(*iid)
                .is_none_or(|(owner, _)| owner != self.game.turn)
        });
        let by = source
            .map(|s| self.capture_effect_event(s, controller))
            .transpose()?;
        // Freeze every host before any member loses an inherited trait-granting card.
        let ready = ready
            .into_iter()
            .map(|(position, iid, open, count)| {
                Ok((
                    position,
                    iid,
                    open,
                    count,
                    self.capture_digivolution_host(iid)?,
                ))
            })
            .collect::<Result<Vec<_>, NeedDecision>>()?;
        self.atomic_step(|sim| {
            let mut noted = Vec::new();
            for (position, iid, open, count, source_host) in ready {
                let Some((owner, index)) = sim.find_instance(iid) else {
                    continue;
                };
                let valid: Vec<_> = open
                    .into_iter()
                    .filter(|slot| *slot < sim.game.players[owner].battle[index].under_len())
                    .collect();
                sim.disclose_cards(
                    ZoneId::Under(iid, UnderPile::Stack),
                    &valid,
                    Recipients::Public,
                )?;
                let mut removed = sim.take_stack_positions(owner, index, &valid);
                if matches!(shape, TrashDigivolutionShape::Bottom(_)) {
                    removed.reverse();
                }
                let actual = removed.len();
                let remaining = sim.game.players[owner].battle[index]
                    .stack
                    .len()
                    .saturating_sub(1);
                reports[position] = OpReport::counted(
                    CountSubject::DigivolutionCards { host: iid },
                    actual,
                    count.complete_with(actual, remaining),
                );
                if !removed.is_empty() {
                    sim.events.push(ClientEvent::StackTrashed {
                        card: sim.card_ref(iid),
                        cards: card_numbers(&removed),
                        de_digivolve: false,
                    });
                }
                let slots = sim.trash_or_remove_stack(owner, removed.clone());
                if let Some(source_host) = source_host {
                    noted.extend(
                        removed
                            .into_iter()
                            .zip(slots)
                            .map(|(card, slot)| (iid, source_host.clone(), card, slot)),
                    );
                }
            }
            sim.note_digivolution_card_batch(&noted, by, generation)?;
            let complete = processing_count.map_or_else(
                || !reports.is_empty() && reports.iter().all(OpReport::took),
                |count| count.complete(reports.iter().map(OpReport::count).sum()),
            );
            Ok(OpReport::Simultaneous {
                members: reports,
                complete,
            })
        })
    }

    pub(super) fn place_cards_under_together(
        &mut self,
        host: Iid,
        cards: Vec<UnderCardPlacement>,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
        order: PlacementOrder,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let placement_origin = self.capture_under_placement_origin(source, controller)?;
        let mut reports = vec![OpReport::Failed; cards.len()];
        let Some((owner, _, _)) = self.find_field_instance(host) else {
            self.refuse(Some(host), FailReason::Gone);
            return Ok(reports);
        };
        if cards.iter().any(|c| {
            matches!(
                c,
                UnderCardPlacement::Field { .. }
                    | UnderCardPlacement::EggDeckTop { .. }
                    | UnderCardPlacement::Link { .. }
            )
        }) {
            return self
                .place_field_and_loose_under(host, cards, source, controller, generation, order);
        }
        let mut ready = Vec::new();
        let mut seen = Vec::new();
        for (position, card) in cards.into_iter().enumerate() {
            let (zone, index, op) = match card {
                UnderCardPlacement::Field { .. }
                | UnderCardPlacement::EggDeckTop { .. }
                | UnderCardPlacement::Link { .. } => {
                    continue;
                }
                UnderCardPlacement::Under { card, bottom } => {
                    let Some(index) =
                        self.selected_under_position(card, FailReason::NothingToPlace)
                    else {
                        continue;
                    };
                    if card.host() == host {
                        self.refuse(Some(host), FailReason::NotEligible);
                        continue;
                    }
                    (
                        ZoneId::Under(card.host(), UnderPile::Stack),
                        index,
                        Op::PlaceUnderTamerStackCardUnderDigimon {
                            card,
                            dest_host: host,
                            bottom,
                        },
                    )
                }
                UnderCardPlacement::Hand { index, bottom } => (
                    ZoneId::Hand(owner),
                    index,
                    Op::PlaceHandCardUnderAsDigivolution {
                        host,
                        hand_index: index,
                        bottom,
                    },
                ),
                UnderCardPlacement::Trash {
                    player,
                    index,
                    bottom,
                } => (
                    ZoneId::Trash(player),
                    index,
                    Op::PlaceTrashCardsUnder {
                        order: PlacementOrder::Choose,
                        player,
                        host,
                        indices: vec![index],
                        below_top: !bottom,
                    },
                ),
            };
            if seen.contains(&(zone, index)) {
                self.refuse(Some(host), FailReason::NotEligible);
                continue;
            }
            seen.push((zone, index));
            let Some(copy) = super::zone_exit::card_ref_at(self.game, zone, index) else {
                continue;
            };
            if !matches!(
                self.checkpoint(&op, source, controller, generation)?,
                Checked::DidNotRun(_)
            ) {
                ready.push((position, card, zone, copy));
            }
        }
        let mut orders = Vec::new();
        for bottom in [false, true] {
            let slots = ready
                .iter()
                .filter_map(|(_, card, zone, copy)| {
                    let placed_bottom = match card {
                        UnderCardPlacement::Hand { bottom, .. }
                        | UnderCardPlacement::Trash { bottom, .. }
                        | UnderCardPlacement::Under { bottom, .. } => *bottom,
                        _ => return None,
                    };
                    if placed_bottom != bottom {
                        return None;
                    }
                    (0..super::zone_exit::zone_len(self.game, *zone).unwrap_or(0))
                        .find(|&index| {
                            super::zone_exit::card_ref_at(self.game, *zone, index) == Some(*copy)
                        })
                        .map(|index| (*zone, index))
                })
                .collect::<Vec<_>>();
            for &(zone, i) in &slots {
                self.disclose_cards(zone, &[i], Recipients::Public)?;
            }
            orders.push(self.resolve_placement_copies(
                slots,
                controller,
                source,
                PlacementDestination::Under,
                order,
            )?);
        }
        // Remove higher slots first; no placement may change another selected source.
        ready.sort_by_key(|(_, card, _, _)| match card {
            UnderCardPlacement::Field { .. }
            | UnderCardPlacement::EggDeckTop { .. }
            | UnderCardPlacement::Link { .. } => (2, 0, std::cmp::Reverse(0)),
            UnderCardPlacement::Under { card, .. } => {
                (2, card.host() as usize, std::cmp::Reverse(card.position()))
            }
            UnderCardPlacement::Hand { index, .. } => (0, owner, std::cmp::Reverse(*index)),
            UnderCardPlacement::Trash { player, index, .. } => {
                (1, *player, std::cmp::Reverse(*index))
            }
        });
        self.atomic_step(|sim| {
            let mut placed = Vec::new();
            for (position, card, zone, copy) in ready {
                let Some(index) = (0..super::zone_exit::zone_len(sim.game, zone).unwrap_or(0))
                    .find(|&index| {
                        super::zone_exit::card_ref_at(sim.game, zone, index) == Some(copy)
                    })
                else {
                    sim.refuse(Some(host), FailReason::NothingToPlace);
                    continue;
                };
                let placement = match card {
                    UnderCardPlacement::Field { .. }
                    | UnderCardPlacement::EggDeckTop { .. }
                    | UnderCardPlacement::Link { .. } => {
                        continue;
                    }
                    UnderCardPlacement::Under { card, bottom } => {
                        let moved = sim.place_under_tamer_card_under_digimon(
                            card.host(),
                            index,
                            host,
                            bottom,
                        );
                        UnderPlacement {
                            placed: moved.is_some(),
                            placed_ids: moved.into_iter().map(|slot| slot.card).collect(),
                        }
                    }
                    UnderCardPlacement::Hand { bottom, .. } => {
                        sim.place_hand_card_under_as_digivolution(host, index, bottom)?
                    }
                    UnderCardPlacement::Trash { player, bottom, .. } => {
                        sim.place_trash_cards_under(player, host, vec![index], !bottom)
                    }
                };
                if placement.placed {
                    reports[position] = OpReport::PlacedCards {
                        host,
                        cards: card_numbers(&placement.placed_ids),
                        complete: true,
                    };
                    placed.extend(placement.placed_ids);
                } else {
                    sim.refuse(Some(host), FailReason::NothingToPlace);
                }
            }
            for copies in orders {
                sim.arrange_placed_cards(ZoneId::Under(host, UnderPile::Stack), &copies);
            }
            if !placed.is_empty() {
                sim.emit_under_placed_for_host(
                    host,
                    controller,
                    placed,
                    false,
                    generation,
                    placement_origin.clone(),
                )?;
            }
            Ok(reports)
        })
    }

    fn place_field_and_loose_under(
        &mut self,
        host: Iid,
        cards: Vec<UnderCardPlacement>,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
        order: PlacementOrder,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let Some((owner, _, _)) = self.find_field_instance(host) else {
            return Ok(vec![OpReport::Failed]);
        };
        let mut targets = Vec::new();
        let mut slots = Vec::new();
        let mut preference = Vec::new();
        let mut requested = 0;
        for card in cards {
            let slot = match card {
                UnderCardPlacement::Under { card, bottom: true } => {
                    let Some(index) =
                        self.selected_under_position(card, FailReason::NothingToPlace)
                    else {
                        continue;
                    };
                    (ZoneId::Under(card.host(), UnderPile::Stack), index)
                }
                UnderCardPlacement::Link { source, index } => {
                    (ZoneId::Under(source, UnderPile::Links), index)
                }
                UnderCardPlacement::Field { iid } => {
                    if !targets.contains(&iid) {
                        targets.push(iid);
                        if let Some((p, zone, i)) = self.find_field_instance(iid) {
                            let inst = match zone {
                                FieldZone::Battle => &self.game.players[p].battle[i],
                                FieldZone::Breeding => &self.game.players[p].breeding[i],
                            };
                            preference.extend(inst.stack.last().map(|s| s.card.identity));
                        }
                    }
                    continue;
                }
                UnderCardPlacement::EggDeckTop { player } => {
                    let Some(index) = self
                        .game
                        .players
                        .get(player)
                        .and_then(|p| p.egg_deck.len().checked_sub(1))
                    else {
                        continue;
                    };
                    self.disclose_cards(ZoneId::EggDeck(player), &[index], Recipients::Public)?;
                    if let Some(card) =
                        super::zone_exit::card_at(self.game, ZoneId::EggDeck(player), index)
                    {
                        self.events.push(ClientEvent::Revealed {
                            player,
                            cards: vec![card.number().clone()],
                        });
                    }
                    (ZoneId::EggDeck(player), index)
                }
                UnderCardPlacement::Hand {
                    index,
                    bottom: true,
                } => (ZoneId::Hand(owner), index),
                UnderCardPlacement::Trash {
                    player,
                    index,
                    bottom: true,
                } => (ZoneId::Trash(player), index),
                _ => {
                    return Ok(vec![OpReport::Failed]);
                }
            };
            requested += 1;
            let (zone, index) = slot;
            let op = match zone {
                ZoneId::Under(tamer, UnderPile::Stack) => {
                    Op::PlaceUnderTamerStackCardUnderDigimon {
                        card: SelectedUnderCard::at(self.game, tamer, index),
                        dest_host: host,
                        bottom: true,
                    }
                }
                ZoneId::Under(source, UnderPile::Links) => Op::PlaceSelectedLinkUnder {
                    source,
                    index,
                    host,
                },
                ZoneId::Hand(_) => Op::PlaceHandCardUnderAsDigivolution {
                    host,
                    hand_index: index,
                    bottom: true,
                },
                ZoneId::Trash(player) => Op::PlaceTrashCardsUnder {
                    order: PlacementOrder::Choose,
                    player,
                    host,
                    indices: vec![index],
                    below_top: false,
                },
                _ => Op::RevealEggDeckTopUnderHost { host },
            };
            if !slots.contains(&slot)
                && !matches!(
                    self.checkpoint(&op, source, controller, generation)?,
                    Checked::DidNotRun(_)
                )
            {
                if let Some(id) = super::zone_exit::card_ref_at(self.game, zone, index) {
                    preference.push(id);
                }
                slots.push(slot);
            }
        }
        self.move_field_with_under_cards(
            &targets,
            super::ops::FieldDestination::Under { host },
            source,
            controller,
            generation,
            Some(super::ops::UnderPlacementExtras {
                order,
                slots,
                preference,
                requested,
            }),
        )
    }

    /// Q5145: only the top is placed; the former under-cards are trashed.
    pub(super) fn place_under_as_digivolution(
        &mut self,
        source: Iid,
        host: Iid,
        effect: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let mut placement_origin = self.capture_under_placement_origin(effect, controller)?;
        if self.find_instance(source).is_some() {
            let reports = self.move_field_together(
                &[source],
                super::ops::FieldDestination::Under { host },
                effect,
                controller,
                generation,
            )?;
            return Ok(reports.into_iter().next().unwrap_or(OpReport::Failed));
        }
        if source == host || self.find_field_instance(host).is_none() {
            return Ok(OpReport::Failed);
        }
        if matches!(
            self.checkpoint(
                &Op::PlaceUnderAsDigivolution { source, host },
                effect,
                controller,
                generation
            )?,
            Checked::DidNotRun(_)
        ) {
            return Ok(OpReport::Failed);
        }
        self.atomic_step(|sim| {
            let facts = sim.capture_card_at_event(source)?;
            let Some((moved, face_down)) = sim.move_field_under(source, host)? else {
                return Ok(OpReport::Failed);
            };
            if moved.destination.is_some() {
                placement_origin.field_tops.extend(facts.clone());
                sim.emit_under_placed_for_host_faced(
                    host,
                    controller,
                    if face_down {
                        Vec::new()
                    } else {
                        vec![moved.card.clone()]
                    },
                    usize::from(face_down),
                    false,
                    generation,
                    placement_origin.clone(),
                )?;
            }
            Ok(if moved.fulfills() {
                OpReport::LeftField {
                    iid: source,
                    facts: facts.map(Box::new),
                }
            } else {
                OpReport::Failed
            })
        })
    }

    pub(super) fn move_field_under(
        &mut self,
        source: Iid,
        host: Iid,
    ) -> Result<Option<(BattleMove, bool)>, NeedDecision> {
        if self.find_field_instance(host).is_none() {
            self.refuse(Some(host), FailReason::Gone);
            return Ok(None);
        }
        let Some((owner, zone, ix)) = self.find_field_instance(source) else {
            self.refuse(Some(source), FailReason::Gone);
            return Ok(None);
        };
        let known = self.top_known(source);
        let mut inst = match zone {
            FieldZone::Battle => self.remove_battle_instance(owner, ix, PileExit::DiscloseUnder)?,
            FieldZone::Breeding => {
                self.remove_breeding_instance(owner, ix, PileExit::DiscloseUnder)?
            }
        };
        let mut stack = std::mem::take(&mut inst.stack);
        let Some(top) = stack.pop() else {
            return Ok(None);
        };
        let destination = (!self.registry.get(&top.card).is_some_and(|d| d.token))
            .then_some(ZoneId::Under(host, UnderPile::Stack));
        let moved = BattleMove {
            card: top.card.clone(),
            requested: MoveDestination::Zone(ZoneId::Under(host, UnderPile::Stack)),
            destination: destination.map(MoveDestination::Zone),
        };
        self.trash_left_under_cards(
            owner,
            stack.into_iter().map(|c| c.card).collect(),
            inst.links,
        );
        let face_down = top.face_down;
        if destination.is_some() {
            let host_ref = self.read_query(|r| r.card_ref(host))?;
            self.events.push(ClientEvent::DigivolutionAdded {
                from: None,
                host: host_ref,
                card: if face_down {
                    CardRef::hidden()
                } else {
                    CardRef::named(top.card.number().clone())
                },
            });
            self.insert_known_stack_card(host, 0, top, known);
        } else if let Some((host_owner, _, _)) = self.find_field_instance(host) {
            self.game.note_placement(
                &top.card,
                PlacementZone::Under {
                    owner: host_owner,
                    host,
                },
                true,
            );
        }
        Ok(Some((moved, face_down)))
    }

    /// GG1 (BT13-007 King Drasil_7D6 box3): reveal the TOP card of `controller`'s Digi-Egg
    /// deck and place it as the BOTTOM digivolution card (index 0) of `host`. Q2265: a card PLACED
    /// from the egg deck under a host is NOT "processed" (it never leaves play — no ＜Overflow＞, no
    /// `[On Play]`), so it goes straight onto the stack. The host is resolved via `find_field_instance`
    /// (BATTLE first, then BREEDING) so a breeding-area King Drasil is a valid host. The reveal is
    /// public — a NAMED `DigivolutionAdded` + the host's `When::WhenUnderPlaced` trigger fire, like
    /// every place-under op. No-op for an unknown host or an empty egg deck.
    pub(super) fn reveal_egg_deck_top_under_host(
        &mut self,
        host: Iid,
        controller: Pid,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            // §4-4-2 BOTTOM digivolution card (index 0).
            sim.place_egg_deck_top_at(
                host,
                controller,
                generation,
                false,
                placement_origin.clone(),
            )
        })
    }

    /// (BT22-007 Mother Eater): place the TOP card of `controller`'s Digi-Egg deck as the
    /// TOP digivolution card of `host` (the position just under the host's own top card). The card's
    /// `run` already looked at + gated the egg-deck top to a chosen [Mother Eater]; this op just moves
    /// it — same public reveal + under-placed emit as [`Self::reveal_egg_deck_top_under_host`], only
    /// the insert slot differs. No-op for an unknown host or an empty egg deck (never dropped).
    pub(super) fn place_egg_deck_top_as_top_digivolution(
        &mut self,
        host: Iid,
        controller: Pid,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            sim.place_egg_deck_top_at(host, controller, generation, true, placement_origin.clone())
        })
    }

    /// The shared body of the two egg-deck→digivolution-card placements: pop the egg-deck top,
    /// publicly reveal it (Q4856 — a NAMED `DigivolutionAdded`), insert it into `host`'s stack at
    /// the BOTTOM (`as_top == false`, §4-4-2 index 0) or the TOP dv slot (`as_top == true`, just
    /// under the host's own top card — for a breeding egg whose top IS the egg this is `len - 1`),
    /// then fire the single under-add choke (G1: the placed id is threaded so a self-reactor may
    /// gate on its trait; an egg card is never a Tamer and this is not a self-cycle). The host
    /// resolves via `find_field_instance` before disclosure (a breeding-area host is valid).
    fn place_egg_deck_top_at(
        &mut self,
        host: Iid,
        controller: Pid,
        generation: u32,
        as_top: bool,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        if controller >= 2 {
            self.refuse(None, FailReason::Malformed);
            return Ok(false);
        }
        let location = self.find_field_instance(host);
        if self.probe_reads_active()
            && !self.game.players[controller].egg_deck.is_empty()
            && location.is_none()
        {
            self.refuse(Some(host), FailReason::Gone);
            return Ok(false);
        }
        if location.is_some()
            && self
                .disclose_top(ZoneId::EggDeck(controller), Recipients::Public)
                .is_err()
        {
            return Ok(false);
        }
        // Keep the unarmed replay's removal/return lifecycle without granting information.
        let Some((card, known)) = self.take_known_top(ZoneId::EggDeck(controller)) else {
            self.refuse(Some(host), FailReason::NothingToPlace);
            return Ok(false);
        };
        let Some((hp, hzone, hix)) = location else {
            self.insert_known_card(ZoneId::EggDeck(controller), usize::MAX, card, known);
            self.refuse(Some(host), FailReason::Gone);
            return Ok(false);
        };
        let host_top = self
            .field_stack(hp, hzone, hix)
            .last()
            .and_then(|c| c.face_up().cloned());
        // Public reveal: name both the host and the placed egg card.
        self.events.push(ClientEvent::DigivolutionAdded {
            from: None,
            host: CardRef {
                iid: Some(host),
                card: host_top,
            },
            card: CardRef::named(card.number().clone()),
        });
        let placed_id = card.clone();
        let idx = if as_top {
            self.field_stack(hp, hzone, hix).len().saturating_sub(1)
        } else {
            0
        };
        // Round 2 (B3): attached-zone insert — through the one entry (ADR 0009).
        self.insert_card(ZoneId::Under(host, UnderPile::Stack), idx, card);
        self.emit_under_placed_for_host(
            host,
            controller,
            vec![placed_id],
            false,
            generation,
            placement_origin.clone(),
        )?;
        Ok(true)
    }

    /// BT22-080: move 1 digivolution card of `from_host` named `name` to the BOTTOM of
    /// `to_host`'s digivolution cards. §15-10 / §15-11-1: WHICH one is the controller's choice, so
    /// this pauses when more than one answers to the name. See
    /// [`Op::MoveNamedDigivolutionCardToHostBottom`].
    #[allow(clippy::too_many_arguments)]
    pub(super) fn move_named_digivolution_card_to_host_bottom(
        &mut self,
        from_host: Iid,
        name: &str,
        to_host: Iid,
        ask: &NamedPick,
        controller: Pid,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        if from_host == to_host {
            self.refuse(Some(to_host), FailReason::NotEligible);
            return Ok(false);
        }
        let Some((fp, fzone, fix)) = self.find_field_instance(from_host) else {
            self.refuse(Some(from_host), FailReason::Gone);
            return Ok(false);
        };
        let candidates = self.named_under_slots(fp, fzone, fix, name, ask.referrer);
        if candidates.is_empty() {
            self.refuse(Some(from_host), FailReason::NothingToActOn);
            return Ok(false); // no matching digivolution card
        }
        let cards: Vec<CardId> = candidates.iter().map(|(_, c)| c.clone()).collect();
        let picked = self
            .choose_exact_cards_in_pile(
                controller,
                cards,
                1,
                (
                    from_host,
                    candidates.iter().map(|&(slot, _)| slot).collect(),
                ),
                &ask.card,
                &ask.label,
            )?
            .and_then(|choice| choice.first().and_then(|&k| candidates.get(k)))
            .map(|&(slot, _)| slot);
        let Some(si) = picked else {
            self.refuse(Some(from_host), FailReason::NothingToActOn);
            return Ok(false);
        };
        self.atomic_step(|sim| {
            // Round 2 (B3): attached-zone removal — through the one exit (ADR 0009).
            let Some(slot) = sim.remove_stack_card(from_host, si) else {
                sim.refuse(Some(from_host), FailReason::NothingToActOn);
                return Ok(false); // defensive: the scan above just validated the slot
            };
            let Some((tp, tzone, tix)) = sim.find_field_instance(to_host) else {
                sim.insert_card(ZoneId::Trash(fp), usize::MAX, slot.card); // dest gone → don't lose the card (no-panic)
                sim.refuse(Some(to_host), FailReason::Gone);
                return Ok(false);
            };
            let to_top = sim
                .field_stack(tp, tzone, tix)
                .last()
                .and_then(|c| c.face_up().cloned());
            sim.events.push(ClientEvent::DigivolutionAdded {
                from: None,
                host: CardRef {
                    iid: Some(to_host),
                    card: to_top,
                },
                card: slot_ref(&slot),
            });
            let placed_id = slot.card.clone();
            // Round 2 (B3): attached-zone insert — through the one entry (ADR 0009).
            sim.insert_stack_card(to_host, 0, slot); // §4-4-2 BOTTOM digivolution card, face kept
            sim.emit_under_placed_for_host(
                to_host,
                controller,
                vec![placed_id],
                false,
                generation,
                placement_origin.clone(),
            )?;
            Ok(true)
        })
    }

    /// Every FACE-UP digivolution card (below the top, §4-3-2) of the field stack at `(p, zone, ix)`
    /// answering to `name`, as `(real slot index, card id)` bottom-first — the ONE "find the named
    /// under-cards" scan, so the below-the-top / name-match definition cannot drift between the
    /// paths that count them, offer them and move them.
    ///
    /// §2-3-1-2 is symmetric, so the REFERRER decides an official collision name (`name_is_for`);
    /// `None` = the op reached here without a source card, and the reading falls back to the
    /// referrer-less one.
    fn named_under_slots(
        &self,
        p: Pid,
        zone: crate::FieldZone,
        ix: usize,
        name: &str,
        referrer: Option<&'static CardDef>,
    ) -> Vec<(usize, CardId)> {
        let Some(pl) = self.game.players.get(p) else {
            return Vec::new();
        };
        let stack: &[StackCard] = match zone {
            crate::FieldZone::Battle => pl.battle.get(ix).map(|i| i.stack.as_slice()),
            crate::FieldZone::Breeding => pl.breeding.get(ix).map(|i| i.stack.as_slice()),
        }
        .unwrap_or(&[]);
        let under = stack.len().saturating_sub(1);
        (0..under)
            .filter_map(|i| {
                let card = stack.get(i).and_then(StackCard::face_up)?;
                let def = self.registry.get(card)?;
                let named = match referrer {
                    Some(r) => crate::card_def::name_is_for(r, def, name),
                    None => crate::card_def::name_is(def, name),
                };
                named.then(|| (i, card.clone()))
            })
            .collect()
    }

    /// [`Self::named_under_slots`] keyed by host instead of by field position.
    fn named_under_slots_of(
        &self,
        host: Iid,
        name: &str,
        referrer: Option<&'static CardDef>,
    ) -> Vec<(usize, CardId)> {
        match self.find_field_instance(host) {
            Some((p, zone, ix)) => self.named_under_slots(p, zone, ix, name, referrer),
            None => Vec::new(),
        }
    }

    fn under_card_is_egg(&mut self, host: Iid, index: usize) -> Result<bool, NeedDecision> {
        let zone = ZoneId::Under(host, UnderPile::Stack);
        self.probe_read_card(zone, index)?;
        Ok(super::zone_exit::card_at(self.game, zone, index)
            .and_then(|card| self.registry.get(card))
            .is_some_and(|def| def.card_type == CardType::DigiEgg))
    }

    /// (BT1-084 Omnimon): the [`Op::ReturnDigivolutionCardToHand`] executor — remove the
    /// card at `stack_index` (strictly below the top, so a digivolution card) of `host`'s stack and
    /// put it in its OWNER's HAND (the under-card is FACE UP, §4-4, so it is NAMED in the reused
    /// `Moved{BattleArea→Hand}` fact) — OR, M8 (BT8-112) `to_deck_bottom`, to the BOTTOM of
    /// its owner's deck (a HIDDEN destination → count-only `Moved{BattleArea→DeckBottom}`). No-op for
    /// an unknown host, a stack of < 2 cards (no digivolution card), or a `stack_index` that is the
    /// top / out of range. Mirror of [`Sim::play_under_card_as_digimon`] (no play / trigger). Returns
    /// `Some(owner)` ONLY when a card actually reached the HAND (so the caller fires the
    /// `When::CardAddedToHand` choke); `None` on any no-op path AND on the deck-bottom route (a deck
    /// return is not a hand-add).
    pub(super) fn return_digivolution_card_to_hand(
        &mut self,
        host: Iid,
        stack_index: usize,
        to_deck_bottom: bool,
        generation: u32,
    ) -> Result<Option<UnderCardMoved>, NeedDecision> {
        let Some((p, ix)) = self.find_instance(host) else {
            self.refuse(Some(host), FailReason::Gone);
            return Ok(None);
        };
        let len = self.game.players[p].battle[ix].stack.len();
        // Strictly below the top: need at least 2 cards, and the index must not be the top.
        if len < 2 || stack_index >= len - 1 {
            self.refuse(Some(host), FailReason::NothingToActOn);
            return Ok(None);
        }
        let visible = !self.game.players[p].battle[ix].stack[stack_index].face_down;
        let egg = self.under_card_is_egg(host, stack_index)?;
        if to_deck_bottom && !egg && !self.deck_accepts_insertion(p) {
            return Ok(None);
        }
        // A face-down slot is known to its owner alone (§4-7-10): it travels as it was known and
        // the public log names only a face-up card.
        let Some((card, known)) =
            self.take_known_card(ZoneId::Under(host, UnderPile::Stack), stack_index)
        else {
            self.refuse(Some(host), FailReason::NothingToActOn);
            return Ok(None);
        };
        // §4-19-1: an ACE digivolution card moving from under a card to the hand / deck
        // bottom fires ＜Overflow＞ (the destination is neither the field nor under a card).
        self.on_card_leaves_field(&card, p);
        let public_card = known.is_public().then(|| card.number().clone());
        let destination = if egg {
            self.events.push(ClientEvent::Moved {
                player: p,
                from: Zone::BattleArea,
                to: Zone::EggDeck,
                cards: vec![None],
                from_iid: Some(host),
            });
            let number = visible.then(|| card.number().clone());
            self.insert_routed_card(
                if to_deck_bottom {
                    ZoneId::Deck(p)
                } else {
                    ZoneId::Hand(p)
                },
                ZoneId::EggDeck(p),
                0,
                card,
                known,
            );
            // §15-1-9: the requested deck return still happened for its condition timing.
            if to_deck_bottom {
                self.emit_trigger(
                    Event::DigivolutionCardReturnedToDeckBottom {
                        host,
                        owner: p,
                        card: number,
                    },
                    generation,
                )?;
            }
            CardDestination::EggDeckBottom
        } else if to_deck_bottom {
            // M8: a deck destination is hidden → count-only `Moved` (card not named); deck bottom = 0.
            self.events.push(ClientEvent::Moved {
                player: p,
                from: Zone::BattleArea,
                to: Zone::DeckBottom,
                cards: vec![None],
                from_iid: Some(host),
            });
            self.insert_known_card(ZoneId::Deck(p), 0, card.clone(), known);
            // M3 (BT11-065 Snatchmon): this single-card op is ALSO a "[X] placed from this
            // Digimon's digivolution cards at the bottom of its owner's deck" — fire the SAME
            // host-keyed trigger the bulk `ReturnDigivolutionCardsToDeckBottom` choke fires, so
            // Snatchmon never under-counts (the BT8-112 single-card return path and the BT9 bulk path
            // are the only two under-card→deck-bottom chokes).
            self.emit_trigger(
                Event::DigivolutionCardReturnedToDeckBottom {
                    host,
                    owner: p,
                    card: visible.then(|| card.number().clone()),
                },
                generation,
            )?;
            CardDestination::DeckBottom // not a hand-add → no `CardAddedToHand`
        } else {
            self.events.push(ClientEvent::Moved {
                player: p,
                from: Zone::BattleArea,
                to: Zone::Hand,
                cards: vec![known.is_public().then(|| card.number().clone())],
                from_iid: Some(host),
            });
            self.insert_known_card(ZoneId::Hand(p), usize::MAX, card, known);
            CardDestination::Hand
        };
        Ok(Some(UnderCardMoved {
            owner: p,
            destination,
            public_card,
        }))
    }

    #[allow(clippy::too_many_arguments)] // source, placement and causing effect stay explicit
    pub(super) fn place_digivolution_cards_on_security(
        &mut self,
        host: Iid,
        stack_indices: Vec<usize>,
        bottom: bool,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
        order: PlacementOrder,
    ) -> Result<Vec<UnderCardMoved>, NeedDecision> {
        self.atomic_step(|sim| {
            if sim.read_query(|r| r.immune_to_current_effect(host, source, controller))? {
                sim.refuse_immune(host, source);
                return Ok(vec![]);
            }
            // BT9-103 Q1909/Q747: prohibit the security-placement action before any egg redirect.
            if source.is_some() && sim.cant_add_security_by_effect(controller) {
                sim.refuse(None, FailReason::PlayerLocked);
                return Ok(vec![]);
            }
            let Some((p, ix)) = sim.find_instance(host) else {
                sim.refuse(Some(host), FailReason::Gone);
                return Ok(vec![]);
            };
            let len = sim.game.players[p].battle[ix].stack.len();
            let mut eggs = Vec::new();
            let mut security = Vec::new();
            for index in stack_indices
                .into_iter()
                .filter(|&i| i < len.saturating_sub(1))
            {
                let slots = if sim.under_card_is_egg(host, index)? {
                    &mut eggs
                } else {
                    &mut security
                };
                slots.push((ZoneId::Under(host, UnderPile::Stack), index));
            }
            if !security.is_empty() && !sim.security_accepts_insertion(p) {
                security.clear();
            }
            let mut slots = sim.resolve_placement_slots(
                eggs,
                controller,
                source,
                PlacementDestination::EggDeckBottom(p),
                order,
            )?;
            slots.extend(sim.resolve_placement_slots(
                security,
                controller,
                source,
                PlacementDestination::Security(p),
                order,
            )?);
            let moved = sim.take_placement_slots(&slots);
            let mut added = 0;
            let security_index = if bottom {
                0
            } else {
                sim.game.players[p].security.len()
            };
            for (_, card, known) in &moved {
                sim.on_card_leaves_field(card, p);
                let egg = sim
                    .registry
                    .get(card)
                    .is_some_and(|d| d.card_type == CardType::DigiEgg);
                if !egg {
                    added += 1;
                }
                sim.insert_routed_card(
                    ZoneId::Security(p),
                    if egg {
                        ZoneId::EggDeck(p)
                    } else {
                        ZoneId::Security(p)
                    },
                    if egg { 0 } else { security_index },
                    card.clone(),
                    *known,
                );
            }
            let n = moved.len();
            for (to, count) in [(Zone::EggDeck, n - added), (Zone::Security, added)] {
                if count > 0 {
                    sim.events.push(ClientEvent::Moved {
                        player: p,
                        from: Zone::BattleArea,
                        to,
                        cards: vec![None; count],
                        from_iid: Some(host),
                    });
                }
            }
            if added > 0 {
                sim.emit_trigger(
                    Event::CardAddedToSecurity {
                        members: vec![(p, SecurityAdd::FaceDown { count: added })],
                    },
                    generation,
                )?;
            }
            if n == 0 {
                sim.refuse(Some(host), FailReason::NothingToActOn);
            }
            // §15-1-9: rule redirection fulfills placement; only `added` emits security-add.
            Ok(moved
                .into_iter()
                .map(|(_, card, known)| UnderCardMoved {
                    owner: p as Pid,
                    destination: if sim
                        .registry
                        .get(&card)
                        .is_some_and(|d| d.card_type == CardType::DigiEgg)
                    {
                        CardDestination::EggDeckBottom
                    } else {
                        CardDestination::Security { bottom }
                    },
                    public_card: known.is_public().then(|| card.number().clone()),
                })
                .collect())
        })
    }

    /// M6 (BT9-111): the [`Op::ReturnDigivolutionCardsToDeckBottom`] executor — return the
    /// digivolution cards at `stack_indices` of `host` to the BOTTOM of their owner's deck, all at
    /// once. Mirrors [`Sim::apply_op`]'s `Op::TrashDigivolutionAt` removal discipline: only indices
    /// strictly below the top (`< len - 1`, the digivolution cards) count; the top index / out-of-range
    /// / duplicates are silently skipped. Main-deck and Digi-Egg-deck orders are both decided
    /// before any removal; each hidden destination receives its own count-only `Moved` fact.
    /// No-op for an unknown host.
    ///
    /// Returns how many cards were really returned (0 for an unknown host / no valid
    /// digivolution index).
    pub(super) fn return_digivolution_cards_to_deck_bottom(
        &mut self,
        host: Iid,
        stack_indices: Vec<usize>,
        generation: u32,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        order: PlacementOrder,
    ) -> Result<usize, NeedDecision> {
        self.atomic_step(|sim| {
            let Some((p, ix)) = sim.find_instance(host) else {
                sim.refuse(Some(host), FailReason::Gone);
                return Ok(0);
            };
            let len = sim.game.players[p].battle[ix].stack.len();
            let mut eggs = Vec::new();
            let mut cards = Vec::new();
            for index in stack_indices
                .into_iter()
                .filter(|&i| i < len.saturating_sub(1))
            {
                let slots = if sim.under_card_is_egg(host, index)? {
                    &mut eggs
                } else {
                    &mut cards
                };
                slots.push((ZoneId::Under(host, UnderPile::Stack), index));
            }
            if !cards.is_empty() && !sim.deck_accepts_insertion(p) {
                cards.clear();
            }
            let mut slots = sim.resolve_placement_slots(
                eggs,
                controller,
                source,
                PlacementDestination::EggDeckBottom(p),
                order,
            )?;
            slots.extend(sim.resolve_placement_slots(
                cards,
                controller,
                source,
                PlacementDestination::DeckBottom(p),
                order,
            )?);
            let named: std::collections::BTreeSet<_> = sim.game.players[p].battle[ix]
                .stack
                .iter()
                .filter(|slot| !slot.face_down)
                .map(|slot| slot.card.identity)
                .collect();
            let returned: Vec<_> = sim
                .take_placement_slots(&slots)
                .into_iter()
                .map(|(_, c, k)| (c, k))
                .collect();
            if returned.is_empty() {
                // Every chosen index named the active top or a slot past the end of the stack.
                sim.refuse(Some(host), FailReason::NothingToActOn);
                return Ok(0);
            }
            let n = returned.len();
            for (card, known) in returned.iter() {
                // §4-19-1: each ACE digivolution card leaving to the deck bottom fires ＜Overflow＞.
                sim.on_card_leaves_field(card, p);
                // A face-down slot stays known to its owner alone (§4-7-10).
                let egg = sim
                    .registry
                    .get(card)
                    .is_some_and(|d| d.card_type == CardType::DigiEgg);
                sim.insert_routed_card(
                    ZoneId::Deck(p),
                    if egg {
                        ZoneId::EggDeck(p)
                    } else {
                        ZoneId::Deck(p)
                    },
                    0,
                    card.clone(),
                    *known,
                );
            }
            let returned: Vec<CardInstance> = returned.into_iter().map(|(c, _)| c).collect();
            let eggs = returned
                .iter()
                .filter(|card| {
                    sim.registry
                        .get(card)
                        .is_some_and(|d| d.card_type == CardType::DigiEgg)
                })
                .count();
            for (to, count) in [(Zone::EggDeck, eggs), (Zone::DeckBottom, n - eggs)] {
                if count > 0 {
                    sim.events.push(ClientEvent::Moved {
                        player: p,
                        from: Zone::BattleArea,
                        to,
                        cards: vec![None; count],
                        from_iid: Some(host),
                    });
                }
            }
            // §15-1-9: all successful requested deck returns satisfy the return timing,
            // including rule redirection into the Digi-Egg deck.
            for card in returned {
                sim.emit_trigger(
                    Event::DigivolutionCardReturnedToDeckBottom {
                        host,
                        owner: p,
                        card: named
                            .contains(&card.identity)
                            .then(|| card.number().clone()),
                    },
                    generation,
                )?;
            }
            Ok(n)
        })
    }

    /// A8 (ST17-10 Henry Wong): place `player`'s trash cards at `indices` under `host` as bottom
    /// digivolution cards (§4-4-2). Removes high→low so earlier removals don't shift later indices;
    /// each removed card is inserted at the bottom (index 0) of `host`'s stack (so they end up below
    /// the host's top, §8-1-2-7 NOT a digivolution → no `[When Digivolving]`). Emits a
    /// [`ClientEvent::DigivolutionAdded`] per placed card. No-op for an unknown host / out-of-range
    /// indices (those are skipped).
    /// Returns `true` iff ≥1 card was actually placed under `host` — the caller then fires the
    /// M2 `Event::UnderPlaced` trigger ONCE so `host`'s own `When::WhenUnderPlaced`
    /// observer (BT9-066 Alphamon) reacts (§8-1-2-7: a placement is not a digivolution; §15-8-3
    /// the trigger is PENDING). No-op placements (unknown host / no taken cards) return `false`.
    fn place_trash_cards_under(
        &mut self,
        player: Pid,
        host: Iid,
        indices: Vec<usize>,
        below_top: bool,
    ) -> UnderPlacement {
        // M7 (retro BT20-083): the host may sit in the battle OR the breeding area
        // (the A1 `place_under_as_digivolution` widening, extended to the trash source).
        if player >= 2 || self.find_field_instance(host).is_none() {
            return UnderPlacement::NONE;
        }
        let slots: Vec<_> = indices
            .into_iter()
            .map(|i| (ZoneId::Trash(player), i))
            .collect();
        let mut taken: Vec<_> = self
            .take_placement_slots(&slots)
            .into_iter()
            .map(|(_, c, _)| c)
            .collect();
        if below_top {
            taken.reverse();
        }
        // Place each into the host's stack (re-finding the host each time is cheap and keeps it
        // valid). The host's top stays on top; placed cards become digivolution cards. M3:
        // `below_top` = directly below the active top (`stack.len()-1`, BT6-086 "at the top of this
        // card's digivolution cards"); else the §4-4-2 default BOTTOM (index 0, ST17-10/ST19-13/BT5-047).
        let mut placed = false;
        let mut placed_ids: Vec<CardInstance> = Vec::new();
        for card in taken {
            // M7: zone-resolved host (battle OR breeding — retro BT20-083).
            let Some((hp, zone, hix)) = self.find_field_instance(host) else {
                // Host vanished mid-placement (shouldn't happen) → trash the loose card, don't drop.
                self.insert_card(ZoneId::Trash(player), usize::MAX, card);
                continue;
            };
            let host_stack = match zone {
                FieldZone::Battle => &self.game.players[hp].battle[hix].stack,
                FieldZone::Breeding => &self.game.players[hp].breeding[hix].stack,
            };
            let insert_at = if below_top {
                host_stack.len().saturating_sub(1)
            } else {
                0
            };
            let host_top = host_stack.last().and_then(|c| c.face_up().cloned());
            self.events.push(ClientEvent::DigivolutionAdded {
                from: None,
                host: CardRef {
                    iid: Some(host),
                    card: host_top,
                },
                card: CardRef::named(card.number().clone()),
            });
            placed_ids.push(card.clone());
            self.insert_card(ZoneId::Under(host, UnderPile::Stack), insert_at, card);
            placed = true;
        }
        UnderPlacement { placed, placed_ids }
    }

    /// NEW-3 (BT3-019 RagnaLoardmon): place the card at `hand_index` of `host`'s OWNER's
    /// hand "on top of `host`'s digivolution cards" — directly BELOW the active top (index
    /// `stack.len()-1`), NOT the bottom (the positional difference from `place_trash_cards_under`).
    /// §8-1-2-7: a placement is NOT a digivolution → no `[When Digivolving]`. The hand card was
    /// publicly chosen by the run, so the placement emits a NAMED `DigivolutionAdded`. No-op for an
    /// unknown host or out-of-range index.
    /// Returns `true` iff a card was actually placed under `host` — the caller then fires the
    /// M2 `Event::UnderPlaced` trigger ONCE (see [`Self::place_trash_cards_under`]).
    fn place_hand_card_under_as_digivolution(
        &mut self,
        host: Iid,
        hand_index: usize,
        bottom: bool,
    ) -> Result<UnderPlacement, NeedDecision> {
        // A1: the host may sit in the BATTLE area (the existing callers) or the BREEDING
        // area (a breeding King Drasil — BT13-093/103/110 "place a card as the bottom digivolution
        // card of King Drasil in the breeding area"). `find_field_instance` resolves battle FIRST.
        let Some((hp, hzone, hix)) = self.find_field_instance(host) else {
            return Ok(UnderPlacement::NONE);
        };
        if !zone_exit::zone_len(self.game, ZoneId::Hand(hp)).is_some_and(|len| hand_index < len) {
            return Ok(UnderPlacement::NONE);
        }
        // The actual hand slot becomes public when it enters the face-up stack.
        self.disclose_cards(ZoneId::Hand(hp), &[hand_index], Recipients::Public)?;
        let Some(card) = self.remove_card(ZoneId::Hand(hp), hand_index) else {
            return Ok(UnderPlacement::NONE);
        };
        let host_stack = self.field_stack(hp, hzone, hix);
        // M10: `bottom` = at the BOTTOM of the stack (index 0, §4-4-2); else (NEW-3)
        // directly BELOW the active top ("on top of this card's digivolution cards").
        let insert_at = if bottom {
            0
        } else {
            host_stack.len().saturating_sub(1)
        };
        let host_top = host_stack.last().and_then(|c| c.face_up().cloned());
        self.events.push(ClientEvent::DigivolutionAdded {
            from: None,
            host: CardRef {
                iid: Some(host),
                card: host_top,
            },
            card: CardRef::named(card.number().clone()),
        });
        let placed_id = card.clone();
        self.insert_card(ZoneId::Under(host, UnderPile::Stack), insert_at, card);
        Ok(UnderPlacement {
            placed: true,
            placed_ids: vec![placed_id],
        })
    }

    pub(super) fn capture_under_placement_origin(
        &mut self,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<UnderPlacementOrigin, NeedDecision> {
        Ok(UnderPlacementOrigin {
            effect: source
                .map(|source| self.capture_effect_event(source, controller))
                .transpose()?,
            field_tops: Vec::new(),
        })
    }

    /// A dual Digimon/Tamer host receives both kinds of placement trigger (Q2227, Q2229).
    pub(super) fn emit_under_placed_for_host(
        &mut self,
        host: Iid,
        by: Pid,
        placed: Vec<CardInstance>,
        self_cycle: bool,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<(), NeedDecision> {
        self.emit_under_placed_for_host_faced(
            host,
            by,
            placed,
            0,
            self_cycle,
            generation,
            placement_origin.clone(),
        )?;

        Ok(())
    }

    /// Face-down placements carry only a count (§4-7-9).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_under_placed_for_host_faced(
        &mut self,
        host: Iid,
        by: Pid,
        placed: Vec<CardInstance>,
        face_down: usize,
        self_cycle: bool,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<(), NeedDecision> {
        let placed_is_tamer = placed.iter().any(|c| {
            self.registry
                .get(c)
                .is_some_and(|d| d.card_type == CardType::Tamer)
        });
        let host_is_tamer =
            crate::FieldCard::at(self.game, self.registry, host).is_some_and(|c| c.is_tamer());
        // §4-3-1: a field Digi-Egg is treated as a Digimon, so a breeding egg host keeps the
        // digivolution-side trigger it has always had.
        let host_is_digimon = self.read_query(|reader| {
            reader
                .board
                .live_field_top(reader.registry, host)
                .is_some_and(|c| c.is_digimon())
        })?;
        let owner = self.find_field_instance(host).map(|(p, _, _)| p);
        if host_is_tamer
            && let Some(p) = owner
            && (!placed.is_empty() || face_down > 0)
        {
            self.emit_trigger(
                Event::PlacedUnderTamer {
                    tamer: host,
                    player: p,
                    cards: card_numbers(&placed),
                    face_down,
                },
                generation,
            )?;
        }
        // A surfaced Option still announces its placement before rule cleanup.
        if host_is_digimon || !host_is_tamer {
            self.emit_under_placed_typed(
                host,
                by,
                placed_is_tamer,
                PlacedUnder {
                    named: card_numbers(&placed),
                    face_down,
                },
                self_cycle,
                generation,
                placement_origin.clone(),
            )?;
        }

        Ok(())
    }

    pub(super) fn move_battle_card_under_tamer_facedown(
        &mut self,
        iid: Iid,
        tamer: Iid,
        controller: Pid,
        generation: u32,
        mut placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        if self.find_instance(iid).is_none() {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        }
        if iid == tamer
            || !crate::FieldCard::in_battle(self.game, self.registry, iid)
                .is_some_and(|c| c.is_option())
        {
            self.refuse(Some(iid), FailReason::NotEligible);
            return Ok(false);
        }
        if self.find_instance(tamer).is_none() {
            self.refuse(Some(tamer), FailReason::Gone);
            return Ok(false);
        }
        if !self.read_query(|r| {
            r.board
                .live_field_top(r.registry, tamer)
                .is_some_and(|c| c.is_tamer())
        })? {
            self.refuse(Some(tamer), FailReason::NotEligible);
            return Ok(false);
        }
        if !self.prepare_battle_move(
            iid,
            Some(controller),
            LeaveKind::PlacedUnderCard,
            generation,
        )? {
            return Ok(false);
        }
        let moved = self.commit_battle_move(
            iid,
            Some(controller),
            LeaveKind::PlacedUnderCard,
            generation,
            |sim| {
                let Some((tp, _)) = sim.find_instance(tamer) else {
                    return Ok(None);
                };
                let Some((sp, six)) = sim.find_instance(iid) else {
                    return Ok(None);
                };
                let top_facts = sim.capture_card_at_event(iid)?;
                let known = sim.top_known(iid);
                let mut inst = sim.remove_battle_instance(sp, six, PileExit::DiscloseUnder)?;
                let mut stack = std::mem::take(&mut inst.stack);
                let Some(top) = stack.pop() else {
                    return Ok(None);
                };
                let card = top.card.clone();
                sim.trash_left_under_cards(
                    sp,
                    stack.into_iter().map(|c| c.card).collect(),
                    inst.links,
                );
                sim.events.push(ClientEvent::DigivolutionAdded {
                    from: None,
                    host: sim.card_ref(tamer),
                    card: if top.face_down {
                        CardRef::hidden()
                    } else {
                        CardRef::named(card.number().clone())
                    },
                });
                placement_origin.field_tops.extend(top_facts);
                sim.insert_known_stack_card(tamer, 0, StackCard::down(top.card), known);
                sim.emit_under_placed_for_host_faced(
                    tamer,
                    tp,
                    Vec::new(),
                    1,
                    false,
                    generation,
                    placement_origin.clone(),
                )?;
                Ok(Some(BattleMove {
                    card,
                    requested: MoveDestination::Zone(ZoneId::Under(tamer, UnderPile::Stack)),
                    destination: Some(MoveDestination::Zone(ZoneId::Under(
                        tamer,
                        UnderPile::Stack,
                    ))),
                }))
            },
        )?;
        Ok(moved.is_some())
    }

    /// A1 §16-28 ＜Mind Link＞ un-link (BT14-086/087): the executor behind
    /// [`Op::PlayUnderCardAsTamer`]. Take the under-card at `stack_index` of `host` (which must sit
    /// BELOW the top — the host's own face stays) and play it back to the host owner's BATTLE area as
    /// a Tamer instance, optionally `free`. Re-validates the under-card IS a Tamer (the symmetric
    /// guard to [`Self::play_under_card_as_digimon`]'s Digimon checks) and that the controller may
    /// effect-play a Tamer at all (§15-1-3); routes through the SINGLE
    /// [`Self::enter_played_card`] play-entry path (Tamer arm — `[On Play]` + the M9 `TamerPlayed`
    /// broadcast). No-panic: an out-of-range / at-or-above-top index, an unknown host, or a non-Tamer
    /// under-card is a no-op (the card stays under the host).
    pub(super) fn play_under_card_as_tamer(
        &mut self,
        host: Iid,
        stack_index: usize,
        payment: Payment,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let Some((p, ix)) = self.find_instance(host) else {
            self.refuse(Some(host), FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        // Only a card strictly BELOW the top may be taken (the top stays as the host).
        let under_count = self.game.players[p].battle[ix]
            .stack
            .len()
            .saturating_sub(1);
        if stack_index >= under_count {
            self.refuse(Some(host), FailReason::NothingToActOn);
            return Ok(OpReport::Failed);
        }
        // §15-3 / §16-28: the un-link plays a TAMER card itself (Q2459/Q2460). Re-validate the
        // under-card is a Tamer — a non-Tamer under-card is a no-op (it stays under the host), the
        // symmetric mirror of the §8-1 Digimon checks the other play-under ops apply.
        let is_tamer = self.game.players[p].battle[ix]
            .stack
            .get(stack_index)
            .and_then(StackCard::face_up)
            .and_then(|c| self.registry.get(c))
            .is_some_and(|d| d.card_type == CardType::Tamer);
        if !is_tamer {
            self.refuse(Some(host), FailReason::NotEligible);
            return Ok(OpReport::Failed);
        }
        // G-B (BT20-020, Q6245): §15-1-3 — a prohibition beats a permission, so a player
        // barred from effect-playing Tamers can't get one back this way either. PEEK before the
        // removal so a barred card stays under the host (the shape the Digimon twin below uses).
        let barred = self.game.players[p].battle[ix]
            .stack
            .get(stack_index)
            .and_then(StackCard::face_up)
            .cloned()
            // N6: the play's source is a card under a field instance, not the trash.
            .map(|c| self.effect_play_is_blocked(p, &c, Zone::BattleArea))
            .transpose()?
            .unwrap_or(false);
        if barred {
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(OpReport::Failed);
        }
        let Some(source) =
            self.reserve_effect_play_card(p, ZoneId::Under(host, UnderPile::Stack), stack_index)
        else {
            self.refuse(Some(host), FailReason::NothingToActOn);
            return Ok(OpReport::Failed);
        };
        self.enter_reserved_played_card(p, source, None, payment, true, false, generation)
    }

    /// M9c (BT10-089 Akari / BT10-090 Zenjiro): `Op::PlayUnderTamerCardAsDigimon` — FREE-
    /// play a FACE-UP card stored under `tamer` (at `stack_idx`, which must sit BELOW the Tamer top)
    /// onto the field as a Digimon. Mirrors [`Sim::play_under_card_as_digimon`] (`free`) but the
    /// source is a Tamer's stored stack; reuses [`Sim::enter_played_card`] for the play (so `[On
    /// Play]` / the §A4 broadcast / the M5 play-by-effect lock all run through the one entry path). No-
    /// panic: an out-of-range / at-or-above-top index, or an unknown/non-Tamer `tamer`, is a no-op.
    pub(super) fn play_under_tamer_card_as_digimon(
        &mut self,
        tamer: Iid,
        stack_idx: usize,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let Some((p, ix)) = self.find_instance(tamer) else {
            self.refuse(Some(tamer), FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        // The source must be a Tamer (a card is stored UNDER a Tamer, §4-4-2) and `stack_idx` must
        // be strictly below the active top (the Tamer's own face stays).
        let is_tamer = crate::FieldCard::in_battle(self.game, self.registry, tamer)
            .is_some_and(|c| c.is_tamer());
        let under_count = self.game.players[p].battle[ix]
            .stack
            .len()
            .saturating_sub(1);
        if !is_tamer || stack_idx >= under_count {
            let reason = if is_tamer {
                FailReason::NothingToPlace
            } else {
                FailReason::NotEligible
            };
            self.refuse(Some(tamer), reason);
            return Ok(OpReport::Failed);
        }
        // M5 (BT8-097) + A3d (BT14-017): a locked player can't EFFECT-play a
        // Digimon — PEEK before removal and bail (the card stays under the Tamer) if a play-lock bars
        // it (the card-aware gate folds the player lock + the DP-threshold lock).
        let under_is_locked_digimon = self.game.players[p].battle[ix]
            .stack
            .get(stack_idx)
            .and_then(StackCard::face_up)
            .cloned()
            // N6: the play's source is a card under a battle-area Tamer, not the trash.
            .map(|c| self.effect_play_is_blocked(p, &c, Zone::BattleArea))
            .transpose()?
            .unwrap_or(false);
        if under_is_locked_digimon {
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(OpReport::Failed);
        }
        let Some(source) =
            self.reserve_effect_play_card(p, ZoneId::Under(tamer, UnderPile::Stack), stack_idx)
        else {
            self.refuse(Some(tamer), FailReason::NothingToPlace);
            return Ok(OpReport::Failed);
        };
        self.enter_reserved_played_card(
            p,
            source,
            None,
            Payment::WithoutPaying,
            true,
            false,
            generation,
        )
    }

    /// M9d (BT10-012/015/026): `Op::PlaceUnderTamerStackCardUnderDigimon` — move a FACE-UP
    /// card stored under `src_tamer` (at `src_idx`, below the Tamer top) to under the Digimon
    /// `dest_host` as a digivolution card (§4-4-2; not a digivolution, §8-1-2-7). `bottom` = at the
    /// stack bottom (index 0) vs directly below the active top. Emits a NAMED `DigivolutionAdded`
    /// (an under-Tamer card is public, §4-4). Returns `true` iff a card was actually placed (so the
    /// caller fires the host's [`Event::UnderPlaced`] with the returned card as `placed`). No-panic:
    /// unknown iids / an out-of-range or at-or-above-top `src_idx` / `src_tamer == dest_host` ⇒ `None`
    /// (no-op); on success returns the moved card id (G1,).
    pub(super) fn place_under_tamer_card_under_digimon(
        &mut self,
        src_tamer: Iid,
        src_idx: usize,
        dest_host: Iid,
        bottom: bool,
    ) -> Option<StackCard> {
        if src_tamer == dest_host {
            self.refuse(Some(dest_host), FailReason::NotEligible);
            return None;
        }
        let Some((sp, six)) = self.find_instance(src_tamer) else {
            self.refuse(Some(src_tamer), FailReason::Gone);
            return None;
        };
        // Only a card BELOW the Tamer top is a stored card (the Tamer's face stays).
        let under_count = self.game.players[sp].battle[six]
            .stack
            .len()
            .saturating_sub(1);
        if src_idx >= under_count {
            self.refuse(Some(src_tamer), FailReason::NothingToPlace);
            return None;
        }
        // The host must exist BEFORE we remove the source card (no half-applied state).
        let Some((hp, _)) = self.find_instance(dest_host) else {
            self.refuse(Some(dest_host), FailReason::Gone);
            return None;
        };
        let Some(slot) = self.remove_stack_card(src_tamer, src_idx) else {
            self.refuse(Some(src_tamer), FailReason::NothingToPlace);
            return None;
        };
        // Re-find the host (an index could shift if both are the same player's battle Vec — the
        // remove was an in-place `Vec::remove`, which keeps every other index, but re-find for safety).
        let Some((hp2, hix)) = self.find_instance(dest_host) else {
            // The host vanished (shouldn't happen — distinct iids); trash the card, don't drop it.
            self.insert_card(ZoneId::Trash(hp), usize::MAX, slot.card);
            self.refuse(Some(dest_host), FailReason::Gone);
            return None;
        };
        // §4-4-2: place at the bottom (index 0) or directly below the active top.
        let insert_at = if bottom {
            0
        } else {
            self.game.players[hp2].battle[hix]
                .stack
                .len()
                .saturating_sub(1)
        };
        // Display fact: the host gained a digivolution card by an effect (its top is unchanged);
        // a face-down card is named to no one (§4-7-9).
        self.events.push(ClientEvent::DigivolutionAdded {
            from: Some(self.card_ref(src_tamer)),
            host: self.card_ref(dest_host),
            card: slot_ref(&slot),
        });
        let moved = slot.clone();
        // (ADR 0009 red line 4): the host's pile is an ATTACHED zone — the insert goes
        // through the one entry so an `Under` anchor into it shifts. The raw `.stack.insert(..)`
        // this replaced was invisible to the zone-exit guard.
        self.insert_stack_card(dest_host, insert_at, slot);
        Some(moved)
    }

    /// M9e (BT10-093 Yuu Amano): `Op::StagePlayUnderTamerCards` — remove the FACE-UP cards
    /// at `sources` (`(tamer_iid, stack_idx)`, each below its Tamer top) from under their Tamers and
    /// STAGE them in [`crate::Game::pending_play_under_cards`]; the current play preparation takes
    /// them into its own card's stack as bottom digivolution cards after the cost is paid. A
    /// vanished / out-of-range / at-or-above-top source is skipped (so the staged count matches what
    /// was removed; the card's `run` returns `ReducePlayCost(2 * count)` over the same count it asked
    /// to stage). Indices within a single Tamer are removed high→low so earlier removals don't shift
    /// later ones.
    pub(super) fn stage_play_under_tamer_cards(
        &mut self,
        player: Pid,
        sources: &[SelectedUnderCard],
        source: Option<EffectSource<'_>>,
        controller: Pid,
        order: PlacementOrder,
    ) -> Result<OpReport, NeedDecision> {
        if player >= self.game.players.len() {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::counted(CountSubject::Cards, 0, false));
        }
        let mut slots = Vec::new();
        for &card in sources {
            let host = card.host();
            let Some((p, ix)) = self.find_instance(host) else {
                self.refuse(Some(host), FailReason::Gone);
                continue;
            };
            if p != player {
                self.refuse(Some(host), FailReason::NotEligible);
                continue;
            }
            let Some(index) = self.selected_under_position(card, FailReason::NothingToPlace) else {
                continue;
            };
            if index >= self.game.players[p].battle[ix].under_len() {
                self.refuse(Some(host), FailReason::NothingToPlace);
                continue;
            }
            slots.push((ZoneId::Under(host, UnderPile::Stack), index));
        }
        self.stage_ordered_play_cards(slots, sources.len(), source, controller, order)
    }

    pub(super) fn stage_play_cards_together(
        &mut self,
        player: Pid,
        cards: Vec<PlayStageSource>,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
        order: PlacementOrder,
    ) -> Result<OpReport, NeedDecision> {
        if player >= self.game.players.len() {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::Failed);
        }
        let requested = cards.len();
        // Leave replacements may change trash indices before staging starts.
        let trash_refs: Vec<_> = cards
            .iter()
            .filter_map(|card| match card {
                PlayStageSource::Trash(index) => {
                    super::zone_exit::card_ref_at(self.game, ZoneId::Trash(player), *index)
                        .map(|id| (*index, id))
                }
                _ => None,
            })
            .collect();
        let mut targets = Vec::new();
        for card in &cards {
            if let PlayStageSource::Battle(iid) = card
                && !targets.contains(iid)
                && !matches!(
                    self.checkpoint(
                        &Op::StagePlayBattleCardUnder { source: *iid },
                        source,
                        controller,
                        generation
                    )?,
                    Checked::DidNotRun(_)
                )
            {
                targets.push(*iid);
            }
        }
        let ready = self.prepare_battle_moves(
            &targets,
            Some(controller),
            LeaveKind::PlacedUnderCard,
            generation,
        )?;
        let mut slots = Vec::new();
        let mut targets = Vec::new();
        for card in &cards {
            match card {
                PlayStageSource::Battle(iid) if ready.contains(iid) => {
                    if !matches!(
                        self.checkpoint(
                            &Op::StagePlayBattleCardUnder { source: *iid },
                            source,
                            controller,
                            generation
                        )?,
                        Checked::DidNotRun(_)
                    ) {
                        targets.push(*iid);
                        let zone = ZoneId::Under(*iid, UnderPile::Stack);
                        if let Some(index) = super::zone_exit::zone_len(self.game, zone)
                            .and_then(|n| n.checked_sub(1))
                            && super::zone_exit::card_at(self.game, zone, index).is_some_and(
                                |card| !self.registry.get(card).is_some_and(|d| d.token),
                            )
                        {
                            slots.push((zone, index));
                        }
                    }
                }
                PlayStageSource::Trash(original) => {
                    if let Some((_, id)) = trash_refs.iter().find(|(i, _)| i == original)
                        && let Some(index) = self.game.players[player]
                            .trash
                            .iter()
                            .position(|card| card.identity == *id)
                    {
                        slots.push((ZoneId::Trash(player), index));
                    }
                }
                _ => {}
            }
        }
        let order = self.resolve_placement_copies(
            slots.clone(),
            controller,
            source,
            PlacementDestination::Under,
            order,
        )?;
        self.atomic_step(|sim| {
            let loose: Vec<_> = slots
                .into_iter()
                .filter(|(zone, _)| matches!(zone, ZoneId::Trash(_)))
                .collect();
            let mut staged: Vec<_> = sim
                .take_placement_slots(&loose)
                .into_iter()
                .map(|(_, card, _)| card)
                .collect();
            let moved = sim.commit_battle_materials(&targets, Some(controller), generation)?;
            let actual = staged.len() + moved.iter().filter(|(_, m)| m.fulfills()).count();
            staged.extend(
                moved
                    .into_iter()
                    .filter(|(_, m)| m.destination == Some(MoveDestination::PlayMaterial))
                    .map(|(_, m)| m.card),
            );
            for id in order.into_iter().rev() {
                if let Some(index) = staged.iter().position(|card| card.identity.cid == id.cid) {
                    sim.game.pending_play_under_cards.push(staged.remove(index));
                }
            }
            Ok(OpReport::counted(
                CountSubject::Cards,
                actual,
                requested > 0 && requested == actual,
            ))
        })
    }

    fn stage_ordered_play_cards(
        &mut self,
        slots: Vec<(ZoneId, usize)>,
        requested: usize,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        order: PlacementOrder,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            let named = slots.len();
            let slots = sim.resolve_placement_slots(
                slots,
                controller,
                source,
                PlacementDestination::Under,
                order,
            )?;
            let cards = sim.take_placement_slots(&slots);
            let actual = cards.len();
            sim.game
                .pending_play_under_cards
                .extend(cards.into_iter().rev().map(|(_, card, _)| card));
            let complete = requested > 0 && requested == actual;
            if actual < named {
                sim.refuse(None, FailReason::Gone);
            }
            Ok(OpReport::counted(CountSubject::Cards, actual, complete))
        })
    }

    /// Q2249/Q2250: stage the battle top and trash its former under-cards.
    pub(super) fn stage_play_battle_card_under(
        &mut self,
        source: Iid,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some(moved) = self.take_battle_material(source, Some(controller), generation)? else {
            return Ok(false);
        };
        let fulfilled = moved.fulfills();
        if moved.destination == Some(MoveDestination::PlayMaterial) {
            self.game.pending_play_under_cards.push(moved.card);
        }
        Ok(fulfilled)
    }

    /// M2 (BT15-102 Apocalymon): `Op::StagePlayTrashCardsUnder` — remove `player`'s trash
    /// cards at `indices` and STAGE them into [`crate::Game::pending_play_under_cards`], which
    /// the current play preparation takes as bottom digivolution cards of the card being played. The
    /// trash-source mirror of [`Self::stage_play_battle_card_under`]. Indices are removed high→low so
    /// earlier removals don't shift later ones; an out-of-range index is skipped.
    pub(super) fn stage_play_trash_cards_under(
        &mut self,
        player: Pid,
        indices: &[usize],
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<OpReport, NeedDecision> {
        self.stage_ordered_play_cards(
            indices
                .iter()
                .map(|&i| (ZoneId::Trash(player), i))
                .collect(),
            indices.len(),
            source,
            controller,
            PlacementOrder::Choose,
        )
    }

    /// Stage security cards together, then publish each actual removal.
    pub(super) fn stage_play_security_cards_under(
        &mut self,
        player: Pid,
        indices: &[usize],
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
        order: PlacementOrder,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            let report = sim.stage_ordered_play_cards(
                indices
                    .iter()
                    .map(|&i| (ZoneId::Security(player), i))
                    .collect(),
                indices.len(),
                source,
                controller,
                order,
            )?;
            if report.count() > 0 {
                sim.emit_trigger(
                    Event::SecurityRemoved {
                        cause: SecurityRemovalCause::EffectOtherRemoval,
                        players: vec![player],
                    },
                    generation,
                )?;
            }
            Ok(report)
        })
    }

    /// B2 (review, BT10-107 Buzzing Fist): `Op::PlaceTrashCardUnderTamer` — MOVE the card at
    /// `trash_index` of `player`'s trash to FACE UP under `tamer` (into its `stack` BELOW the top,
    /// §4-4-2 bottom), as a public DigiXros material. Re-validates `tamer` is a battle-area Tamer top
    /// before removing the card (replay-safe; a degenerate race is handled fail-closed). §4-4: a card
    /// under a Tamer is public → emits a NAMED `DigivolutionAdded` and fires the M10 `PlacedUnderTamer`
    /// self-trigger. No-op for an out-of-range `player`/`trash_index` or an unknown / non-Tamer `tamer`
    /// (the card stays in the trash).
    pub(super) fn place_trash_card_under_tamer(
        &mut self,
        player: Pid,
        trash_index: usize,
        tamer: Iid,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            if player >= sim.game.players.len() {
                sim.refuse(None, FailReason::Malformed);
                return Ok(false);
            }
            // Peek the Tamer WITHOUT consuming the trash card — only a valid destination removes it.
            let Some((tp, _tix)) = sim.find_instance(tamer) else {
                sim.refuse(Some(tamer), FailReason::Gone);
                return Ok(false);
            };
            if tp != player || !sim.read_query(|reader| reader.is_tamer_top(tamer))? {
                sim.refuse(Some(tamer), FailReason::NotEligible);
                return Ok(false); // only the player's OWN Tamer hosts the material
            }
            let Some(card) = sim.remove_card(ZoneId::Trash(player), trash_index) else {
                sim.refuse(Some(tamer), FailReason::NothingToPlace);
                return Ok(false);
            };
            // §4-4-2: bottom of the under-Tamer pile (below the active top). A bottom insert never
            // disturbs the Tamer top, so the former pop/restore bracket is unnecessary through the
            // zone exit (same final stack).
            sim.insert_card(ZoneId::Under(tamer, UnderPile::Stack), 0, card.clone());
            // §4-4: a card under a Tamer is public — name it.
            sim.events.push(ClientEvent::DigivolutionAdded {
                from: None,
                host: sim.card_ref(tamer),
                card: CardRef::named(card.number().clone()),
            });
            // M10: a card placed under the Tamer fires its self-trigger — and if that
            // Tamer is also a Digimon right now, the digivolution-side trigger too (ADR-0011).
            sim.emit_under_placed_for_host(
                tamer,
                tp,
                vec![card],
                false,
                generation,
                placement_origin.clone(),
            )?;
            Ok(true)
        })
    }

    /// §16-12: declare a nonzero peel count; Q4563 excludes digivolution-trash reactions.
    pub(super) fn op_de_digivolve(
        &mut self,
        iid: Iid,
        max: u8,
        controller: Pid,
    ) -> Result<usize, NeedDecision> {
        let take = self.prepare_de_digivolve(iid, max, controller)?;
        let peeled = self.peel_de_digivolve(iid, take)?;
        if peeled > 0 {
            self.emit_peeled_dp(iid)?;
        }
        Ok(peeled)
    }

    pub(super) fn de_digivolve_together(
        &mut self,
        targets: &[Iid],
        max: u8,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let mut ready = Vec::new();
        for &iid in targets {
            if ready.iter().any(|(id, _)| *id == iid) {
                continue;
            }
            let op = Op::DeDigivolve { iid, max };
            if !matches!(
                self.checkpoint(&op, source, controller, generation)?,
                Checked::DidNotRun(_)
            ) {
                ready.push((iid, self.prepare_de_digivolve(iid, max, controller)?));
            }
        }
        ready.sort_by_key(|(iid, _)| {
            self.find_instance(*iid)
                .is_none_or(|(p, _)| p != self.game.turn)
        });
        self.atomic_step(|sim| {
            let mut completed = Vec::new();
            for (iid, take) in ready {
                let peeled = sim.peel_de_digivolve(iid, take)?;
                completed.push((iid, peeled));
            }
            for &(iid, peeled) in &completed {
                if peeled > 0 {
                    sim.emit_peeled_dp(iid)?;
                }
            }
            Ok(targets
                .iter()
                .map(|iid| {
                    completed.iter().position(|(id, _)| id == iid).map_or(
                        OpReport::Failed,
                        |index| {
                            let (_, peeled) = completed.remove(index);
                            OpReport::peeled(*iid, peeled)
                        },
                    )
                })
                .collect())
        })
    }

    fn prepare_de_digivolve(
        &mut self,
        iid: Iid,
        max: u8,
        controller: Pid,
    ) -> Result<usize, NeedDecision> {
        let ceiling = self.read_op_query(|reader| reader.de_digivolve_peelable(iid, max))?;
        if ceiling == 0 {
            let held = self
                .find_instance(iid)
                .and_then(|(p, ix)| self.game.players.get(p).and_then(|pl| pl.battle.get(ix)))
                .map(|inst| inst.stack.len());
            self.refuse(
                Some(iid),
                match held {
                    None => FailReason::Gone,
                    Some(len) if len >= 2 && max > 0 => FailReason::LevelFloor,
                    Some(_) => FailReason::NothingToActOn,
                },
            );
            return Ok(0);
        }
        // §16-12: "Declare a number from 1 up to x; trash that many cards from the chosen
        // stack(s)". The declaration belongs to the effect's `controller` — every shipped
        // ＜De-Digivolve＞ points at an OPPONENT's Digimon, so it is never the target's owner.
        let declared = if ceiling == 1 {
            1 // one legal answer — the common `<De-Digivolve 1>` path asks nothing
        } else {
            let src = self.top_face(iid).unwrap_or_default();
            let n = self
                .choose_number_labeled(
                    controller,
                    1,
                    i32::try_from(ceiling).unwrap_or(i32::MAX),
                    NumberSense::AgainstOpponent,
                    &src,
                    &DE_DIGIVOLVE_DECLARE,
                )
                .map_err(|mut decision| {
                    decision.0.prompt.intent = PickIntent::DeDigivolve;
                    decision
                })?;
            // `choose_number_labeled` only returns numbers inside `[1, ceiling]`; the clamp is
            // belt-and-braces so a negative can never reach the `usize` peel count.
            usize::try_from(n).unwrap_or(0).min(ceiling)
        };
        // The declaration is a pause point, so re-read §16-12's floor against live state; it can
        // only shrink what was declared, never grow it.
        let take = self.read_op_query(|reader| {
            reader.de_digivolve_peelable(iid, u8::try_from(declared).unwrap_or(u8::MAX))
        })?;
        Ok(take)
    }

    /// Q1921: remove from the top; Q4563 says these are not trashed digivolution cards.
    fn peel_de_digivolve(&mut self, iid: Iid, take: usize) -> Result<usize, NeedDecision> {
        let mut peeled = 0usize;
        if let Some((p, ix)) = self.find_instance(iid) {
            let mut trashed = Vec::new();
            for _ in 0..take {
                if self.game.players[p].battle[ix].stack.len() <= 1 {
                    break;
                }
                if let Some(card) = self.remove_top_card(ZoneId::Under(iid, UnderPile::Stack)) {
                    // A4 §4-19: a ＜De-Digivolve＞ trashes from the TOP — an ACE top card (or a
                    // higher ACE digivolution card) moving to the trash fires ＜Overflow＞.
                    self.on_card_leaves_field(&card, p);
                    self.insert_card(ZoneId::Trash(p), usize::MAX, card.clone());
                    trashed.push(card);
                }
            }
            peeled = trashed.len();
            // Display fact: cards trashed from the TOP (de-digivolve) — `card_ref` reads
            // the settled, now-lowered new top (a changed face).
            if !trashed.is_empty() {
                // `card_ref(iid)` post-trash = the de-digivolved NEW top form.
                self.events.push(ClientEvent::StackTrashed {
                    card: self.card_ref(iid),
                    cards: card_numbers(&trashed),
                    de_digivolve: true,
                });
            } else {
                // §16-12 legally trashed nothing (no digivolution cards / top already
                // ≤ Lv.3) — say so, or the resolution reads as a silent failure.
                self.events.push(ClientEvent::DeDigivolveNoEffect {
                    card: self.card_ref(iid),
                });
            }
        }
        Ok(peeled)
    }

    fn emit_peeled_dp(&mut self, iid: Iid) -> Result<(), NeedDecision> {
        if self.find_instance(iid).is_some() {
            let to = self.read_op_query(|reader| reader.dp(iid))?;
            self.events.push(ClientEvent::DpChanged {
                card: self.card_ref(iid),
                to,
            });
        }
        Ok(())
    }

    /// The [`Op::SaveDigivolutionCardsUnderTamer`] arm of [`Sim::apply_op`].
    #[allow(clippy::too_many_arguments)] // source, placement and causing effect stay explicit
    pub(super) fn op_save_digivolution_cards_under_tamer(
        &mut self,
        from: Iid,
        tamer: Iid,
        cards: UnderCardSet,
        generation: u32,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        order: PlacementOrder,
    ) -> Result<OpReport, NeedDecision> {
        let placement_origin = self.capture_under_placement_origin(source, controller)?;
        let stack_indices = cards.positions(self.game, self.registry, from);
        let requested_count = match cards {
            UnderCardSet::Chosen(mut selected) => {
                selected.sort_unstable();
                selected.dedup();
                selected.len()
            }
            _ => stack_indices.len(),
        };
        self.atomic_step(|sim| {
            // M2 ＜Material Save＞: atomically MOVE the chosen digivolution under-cards
            // of `from` to the BOTTOM under `tamer`. Guards (each a no-op): same iid, missing
            // instances, a non-Tamer `tamer` top.
            if from == tamer || !sim.read_query(|reader| reader.is_tamer_top(tamer))? {
                sim.refuse(Some(tamer), FailReason::NotEligible);
                return Ok(OpReport::counted(CountSubject::Cards, 0, false));
            }
            let Some((tp, _)) = sim.find_instance(tamer) else {
                sim.refuse(Some(tamer), FailReason::Gone);
                return Ok(OpReport::counted(CountSubject::Cards, 0, false));
            };
            let Some((fp, fix)) = sim.find_instance(from) else {
                sim.refuse(Some(from), FailReason::Gone);
                return Ok(OpReport::counted(CountSubject::Cards, 0, false));
            };
            Ok({
                {
                    // Mirror `Op::TrashDigivolutionAt`'s removal discipline: only indices
                    // strictly below the active top, dedup, remove high→low so the remaining
                    // indices stay valid. `saturating_sub` keeps a `usize::MAX` index from
                    // wrapping into the top slot.
                    let len = sim.game.players[fp].battle[fix].stack.len();
                    let slots = stack_indices
                        .iter()
                        .copied()
                        .filter(|&i| i < len.saturating_sub(1))
                        .map(|i| (ZoneId::Under(from, UnderPile::Stack), i))
                        .collect();
                    let preference = sim.resolve_placement_copies(
                        slots,
                        controller,
                        source,
                        PlacementDestination::Under,
                        order,
                    )?;
                    let mut requested: Vec<usize> = stack_indices;
                    requested.sort_unstable();
                    requested.dedup();
                    let mut idxs: Vec<usize> = requested
                        .iter()
                        .copied()
                        .filter(|&i| i < len.saturating_sub(1))
                        .collect();
                    idxs.sort_unstable_by(|a, b| b.cmp(a));
                    let mut taken: Vec<StackCard> = Vec::new();
                    for i in idxs {
                        if let Some(slot) = sim.remove_stack_card(from, i) {
                            taken.push(slot);
                        }
                    }
                    // Every chosen card, or the save did not do what it says.
                    if taken.len() != requested_count {
                        sim.refuse(Some(from), FailReason::NothingToActOn);
                    }
                    let complete = !taken.is_empty() && taken.len() == requested_count;
                    let actual = taken.len();
                    // `taken` is descending-index order; reverse so the placed cards land
                    // bottom-to-top in ascending (original) order (deterministic).
                    taken.reverse();
                    if !taken.is_empty() {
                        {
                            let host = sim.card_ref(tamer);
                            for slot in &taken {
                                // §4-4: a face-up card under a Tamer is public — name it; a face-down
                                // one keeps its face and its secrecy (§4-7-9).
                                sim.events.push(ClientEvent::DigivolutionAdded {
                                    from: None,
                                    host: host.clone(),
                                    card: slot_ref(slot),
                                });
                            }
                            // §4-7-9: only a face-up card is named to the observers; a face-down
                            // one is counted.
                            let ids: Vec<CardInstance> = taken
                                .iter()
                                .filter(|s| !s.face_down)
                                .map(|s| s.card.clone())
                                .collect();
                            let face_down = taken.iter().filter(|s| s.face_down).count();
                            // §4-4-2: insert at the BOTTOM (below the Tamer top). A bottom
                            // insert never disturbs the top — no pop/restore bracket needed.
                            // Each lands at the bottom, so the highest original slot goes first
                            // and the cards keep their relative order under the Tamer.
                            for slot in taken.into_iter().rev() {
                                sim.insert_stack_card(tamer, 0, slot);
                            }
                            sim.arrange_placed_cards(
                                ZoneId::Under(tamer, UnderPile::Stack),
                                &preference,
                            );
                            // M10: each saved card placed under the Tamer fires
                            // its self-trigger (＜Material Save＞ feeds a BT10-093-shape reactor) —
                            // and the digivolution side too if that Tamer is also a Digimon (ADR-0011).
                            sim.emit_under_placed_for_host_faced(
                                tamer,
                                tp,
                                ids,
                                face_down,
                                false,
                                generation,
                                placement_origin.clone(),
                            )?;
                        }
                    }
                    OpReport::counted(CountSubject::Cards, actual, complete)
                }
            })
        })
    }

    /// The [`Op::PlaceUnderTamerFromHand`] arm of [`Sim::apply_op`].
    pub(super) fn op_place_under_tamer_from_hand(
        &mut self,
        tamer: Iid,
        hand_indices: Vec<usize>,
        generation: u32,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<OpReport, NeedDecision> {
        let placement_origin = self.capture_under_placement_origin(source, controller)?;
        self.atomic_step(|sim| {
            // N2 (ST22-07): the cards come from the Tamer's OWNER's hand ("place … from
            // your hand under your Tamer" — owner == effect controller for every user).
            let Some((p, _ix)) = sim.find_instance(tamer) else {
                sim.refuse(Some(tamer), FailReason::Gone);
                return Ok(OpReport::counted(CountSubject::Cards, 0, false));
            };
            Ok({
                let requested = hand_indices
                    .iter()
                    .copied()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len();
                sim.disclose_cards(ZoneId::Hand(p), &hand_indices, Recipients::Public)?;
                let slots = sim.order_placement_slots(
                    hand_indices
                        .into_iter()
                        .map(|i| (ZoneId::Hand(p), i))
                        .collect(),
                    controller,
                    source,
                    PlacementDestination::Under,
                )?;
                let taken: Vec<_> = sim
                    .take_placement_slots(&slots)
                    .into_iter()
                    .map(|(_, c, _)| c)
                    .collect();
                // Every chosen card, or the placement did not do what it says.
                let actual = taken.len();
                let complete = !taken.is_empty() && actual == requested;
                if !complete {
                    sim.refuse(Some(tamer), FailReason::NothingToPlace);
                }
                let host = sim.card_ref(tamer);
                for c in &taken {
                    // §4-4: a card under a Tamer is public information — name it.
                    sim.events.push(ClientEvent::DigivolutionAdded {
                        from: None,
                        host: host.clone(),
                        card: CardRef::named(c.number().clone()),
                    });
                    // §4-4-2: to the BOTTOM of the stack (the Tamer top stays last).
                    sim.insert_card(ZoneId::Under(tamer, UnderPile::Stack), 0, c.clone());
                }
                // M10: each card placed under the Tamer fires its self-trigger — and the
                // digivolution side too if that Tamer is also a Digimon (ADR-0011). Nothing placed,
                // no event.
                if !taken.is_empty() {
                    sim.emit_under_placed_for_host(
                        tamer,
                        p,
                        taken,
                        false,
                        generation,
                        placement_origin.clone(),
                    )?;
                }
                OpReport::counted(CountSubject::Cards, actual, complete)
            })
        })
    }

    /// The [`Op::PlaceUnderTamerFacedownFromHand`] arm of [`Sim::apply_op`].
    pub(super) fn op_place_under_tamer_facedown_from_hand(
        &mut self,
        tamer: Iid,
        hand_idx: usize,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            // A1 (ST23): owner's hand -> face-down store. The hand is PRIVATE, so the
            // placement fact hides the card (a count-only `DigivolutionAdded` — naming
            // it would leak the stored hand card to the opponent, §4-7-9).
            let Some((p, _)) = sim.find_instance(tamer) else {
                sim.refuse(Some(tamer), FailReason::Gone);
                return Ok(false);
            };
            {
                if !sim.read_query(|reader| reader.is_tamer_top(tamer))? {
                    sim.refuse(Some(tamer), FailReason::NotEligible);
                    return Ok(false);
                }
                {
                    let host = sim.card_ref(tamer);
                    let Some((card, known)) = sim.take_known_card(ZoneId::Hand(p), hand_idx) else {
                        sim.refuse(Some(tamer), FailReason::NothingToPlace);
                        return Ok(false);
                    };
                    sim.events.push(ClientEvent::DigivolutionAdded {
                        from: None,
                        host,
                        card: CardRef::hidden(),
                    });
                    // §4-4-2: bottom of the pile = `Vec` tail = newest.
                    // §4-4-2: a new card goes to the BOTTOM of the pile (slot 0), face down.
                    sim.insert_known_stack_card(tamer, 0, StackCard::down(card), known);
                    // M10: the PLACEMENT is public per §4-4-2, so the self-trigger fires —
                    // but the card stays face down, and §4-7-9/10 gives it no card information, so the
                    // event carries no id. (This used to hand the id over on the reasoning that the
                    // Tamer's owner may view their own stored card: true, and beside the point —
                    // viewing is not referencing, and an effect may only reference.)
                    sim.emit_under_placed_for_host_faced(
                        tamer,
                        p,
                        Vec::new(),
                        1,
                        false,
                        generation,
                        placement_origin.clone(),
                    )?;
                }
            }
            Ok(true)
        })
    }

    /// The [`Op::PlaceUnderTamerFacedownFromDeckTop`] arm of [`Sim::apply_op`].
    pub(super) fn op_place_under_tamer_facedown_from_deck_top(
        &mut self,
        tamer: Iid,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            // A1 (ST23): the Tamer controller's deck top -> face-down store (an empty
            // deck is a no-op). The deck top is private — hidden emit, like the hand
            // sibling.
            let Some((p, _)) = sim.find_instance(tamer) else {
                sim.refuse(Some(tamer), FailReason::Gone);
                return Ok(false);
            };
            if !sim.read_query(|reader| reader.is_tamer_top(tamer))? {
                sim.refuse(Some(tamer), FailReason::NotEligible);
                return Ok(false);
            }
            if sim
                .disclose_top(ZoneId::Deck(p), Recipients::Private(p))
                .is_err()
            {
                return Ok(false);
            }
            let Some((card, known)) = sim.take_known_top(ZoneId::Deck(p)) else {
                sim.refuse(Some(tamer), FailReason::NothingToPlace);
                return Ok(false);
            };
            let host = sim.card_ref(tamer);
            sim.events.push(ClientEvent::DigivolutionAdded {
                from: None,
                host,
                card: CardRef::hidden(),
            });
            // §4-4-2: a new card goes to the BOTTOM of the pile (slot 0), face down.
            sim.insert_known_stack_card(tamer, 0, StackCard::down(card), known);
            // The placement is public, the card is not (§4-7-9/10): one unnamed placement.
            sim.emit_under_placed_for_host_faced(
                tamer,
                p,
                Vec::new(),
                1,
                false,
                generation,
                placement_origin.clone(),
            )?;
            Ok(true)
        })
    }

    /// The [`Op::TrashUnderTamerFacedownBottom`] arm of [`Sim::apply_op`].
    pub(super) fn op_trash_under_tamer_facedown_bottom(
        &mut self,
        tamer: Iid,
        by: Option<EventEffect>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        if !self.read_op_query(|reader| reader.is_tamer_top(tamer))? {
            self.refuse(Some(tamer), FailReason::NotEligible);
            return Ok(false);
        }
        self.trash_bottom_facedown_card(tamer, by, generation)
    }

    /// The [`Op::TrashBottomDigivolution`] arm of [`Sim::apply_op`] — the POSITIONAL trash
    /// (「下からN枚」/「一番下」/「すべて」).
    ///
    /// Returns how many digivolution cards were really removed.
    ///
    /// `open` is the checkpoint's instruction: the stack positions this trash may take, already
    /// narrowed to the bottom `count` positions and with BT9-109's protected cards left out. Every
    /// question about whether a card may be taken — the whole-stack immunity, the per-card guard,
    /// BT10-084's replacement — is settled before this is called, so nothing here knows protection
    /// exists.
    pub(super) fn op_trash_bottom_digivolution(
        &mut self,
        iid: Iid,
        open: &[usize],
        by: Option<EventEffect>,
        generation: u32,
    ) -> Result<usize, NeedDecision> {
        self.atomic_step(|sim| {
            let source_host = sim.capture_digivolution_host(iid)?;
            let Some((p, ix)) = sim.find_instance(iid) else {
                // Nothing blocked the trash; the target simply is not on the board to take from.
                sim.refuse(Some(iid), FailReason::Gone);
                return Ok(0);
            };
            let mut removed = sim.take_stack_positions(p, ix, open);
            // Removal had to run high→low; the bottom trash reports bottom-first, which is the order
            // the stack is displayed in and the order these cards reach the trash pile.
            removed.reverse();
            let removed_count = removed.len();
            // The positional trash never carries ＜Digi-Burst＞ provenance (§16-14's
            // reminder text is a 「選んで」 printing) — hence `digiburst: false`.
            sim.settle_digivolution_cards_trashed(
                iid,
                p,
                removed,
                false,
                false,
                source_host,
                by,
                generation,
            )?;
            Ok(removed_count)
        })
    }

    /// The lowest face-down slot under `host`'s top — "the bottom face-down card" (Q4785 for a
    /// Digimon's pile, §4-4-2 for a Tamer's stored pile). `None` when no card under the top lies
    /// face down.
    fn bottom_face_down_slot(&self, host: Iid) -> Option<usize> {
        let (p, zone, ix) = self.find_field_instance(host)?;
        let inst = match zone {
            FieldZone::Battle => self.game.players.get(p)?.battle.get(ix)?,
            FieldZone::Breeding => self.game.players.get(p)?.breeding.get(ix)?,
        };
        inst.stack
            .iter()
            .take(inst.under_len())
            .position(|c| c.face_down)
    }

    /// Pull the cards at `positions` off `(p, ix)`'s stack, highest index first so the lower ones
    /// stay valid, and hand them back in that order (top-most first). Out-of-range positions and
    /// the active top are skipped: §4-3-2 makes only the cards BELOW the top digivolution cards,
    /// and `Vec::remove` panics past the end.
    fn take_stack_positions(
        &mut self,
        p: Pid,
        ix: usize,
        positions: &[usize],
    ) -> Vec<CardInstance> {
        let len = self
            .game
            .players
            .get(p)
            .and_then(|pl| pl.battle.get(ix))
            .map_or(0, |inst| inst.stack.len());
        let mut idxs: Vec<usize> = positions
            .iter()
            .copied()
            .filter(|&i| i < len.saturating_sub(1))
            .collect();
        idxs.sort_unstable_by(|a, b| b.cmp(a));
        idxs.dedup();
        let host = self
            .game
            .players
            .get(p)
            .and_then(|pl| pl.battle.get(ix))
            .map(|inst| inst.iid);
        let mut removed = Vec::new();
        if let Some(host) = host {
            for i in idxs {
                if let Some(c) = self.remove_card(ZoneId::Under(host, UnderPile::Stack), i) {
                    removed.push(c);
                }
            }
        }
        removed
    }

    /// The [`Op::TrashChosenDigivolution`] arm of [`Sim::apply_op`] — the PLAYER-CHOSEN
    /// trash (「進化元を、選んでN枚破棄」: every §16-14 ＜Digi-Burst x＞ payer plus the five
    /// BT10/BT11 cards that print the same wording without the keyword).
    ///
    /// Returns how many digivolution cards were really removed, like its positional sibling
    /// (0 when immune / every picked card guarded; the responder's count on a redirect).
    #[allow(clippy::too_many_arguments)] // distinct op parameters, not a bag
    pub(super) fn op_trash_chosen_digivolution(
        &mut self,
        iid: Iid,
        count: Declared,
        digiburst: bool,
        selected: Option<Vec<usize>>,
        open: &[usize],
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<usize, NeedDecision> {
        // Cost pickers validate payability before declaration (§15-7-4). Ordinary effect
        // targets remain selectable even when protected (§15-15-5); a replacement may also
        // change the payer. Re-read guards on the board left by that replacement.
        let Some((p, ix)) = self.find_instance(iid) else {
            return Ok(0);
        };
        // §4-3-2: every card below the active top is a digivolution card, so every one of them is
        // a candidate. The pick shows the cards, so candidate and card are collected as a pair: a
        // position that no longer resolves takes its card with it rather than shifting the mapping.
        let pile = self
            .game
            .players
            .get(p)
            .and_then(|pl| pl.battle.get(ix))
            .map_or(0, |inst| inst.stack.len().saturating_sub(1));
        // §4-7-9/10: a face-down slot is a candidate like any other; its identity is shown to
        // the chooser only when the chooser owns the pile (the owner may view it), otherwise the
        // pick shows a card back in that position.
        let mut candidates: Vec<usize> = Vec::new();
        let mut options: Vec<CardId> = Vec::new();
        let mut hidden: Vec<bool> = Vec::new();
        for pos in 0..pile {
            if let Some(slot) = self
                .game
                .players
                .get(p)
                .and_then(|pl| pl.battle.get(ix))
                .and_then(|inst| inst.stack.get(pos))
            {
                candidates.push(pos);
                let masked = slot.face_down && controller != p;
                options.push(if masked {
                    crate::decision::HIDDEN_OPTION.to_string()
                } else {
                    slot.card.number().clone()
                });
                hidden.push(masked);
            }
        }
        if candidates.is_empty() {
            return Ok(0);
        }
        let hidden = if hidden.iter().any(|&h| h) {
            hidden
        } else {
            Vec::new()
        };
        // "Trash N of this Digimon's digivolution cards": fewer candidates than `count` means the
        // player trashes what there is (the card's own §15-7-4/-5 payability gate decides whether
        // the activation was offered at all; `Applied` reports the shortfall).
        let take = (count.declared() as usize).min(candidates.len());
        // "Up to N" outside ＜Digi-Burst＞ lets the chooser take none; the keyword's own "up
        // to" is a declared number and asks for exactly what was declared.
        let min = match count {
            Declared::UpTo(_) if !digiburst => 0,
            _ => take,
        };
        let src = self.top_face(iid).unwrap_or_default();
        let label = if digiburst {
            &DIGIBURST_TRASH_PICK
        } else {
            &CHOSEN_TRASH_PICK
        };
        // The forced case (candidates == `take`) resolves with no question — the common
        // `count: 1` over a single digivolution card never pauses. Replay-safe: a pause unwinds
        // the draft before any removal.
        let chosen = if let Some(selected) = selected {
            selected
                .into_iter()
                .filter_map(|pos| candidates.iter().position(|&candidate| candidate == pos))
                .collect()
        } else {
            let Some(chosen) = self.choose_cards_labeled_masked(
                controller,
                options.clone(),
                hidden,
                Some((iid, candidates.clone())),
                min,
                take,
                &src,
                label,
            )?
            else {
                return Ok(0);
            };
            chosen
        };
        self.atomic_step(|sim| {
            let mut removed_count = 0usize;
            if let Some((p, ix)) = sim.find_instance(iid) {
                // Map the chosen option positions back to stack indices, then drop the ones the guard
                // holds: §15-15-5 — a protected card may be chosen and is simply not affected. The
                // guarded half is kept as CARDS, in pick order: that is what §15-15-5 names.
                let mut picked: Vec<usize> = Vec::new();
                let mut guarded: Vec<CardId> = Vec::new();
                for &k in &chosen {
                    let Some(&pos) = candidates.get(k) else {
                        continue;
                    };
                    if open.contains(&pos) {
                        picked.push(pos);
                    } else if let Some(card) = options.get(k) {
                        guarded.push(card.clone());
                    }
                }
                // §15-15-5 names each picked card the guard kept, whether or not the rest went; the
                // op REFUSES only when it takes nothing at all — otherwise the player who was asked
                // to pick would see a blank screen.
                if picked.is_empty() && !guarded.is_empty() {
                    sim.refuse_immune_chosen(iid, &guarded, source.map(|s| s.card));
                } else {
                    sim.say_unaffected_cards(&guarded, source.map(|s| s.card));
                }
                let by = source
                    .map(|s| sim.capture_effect_event(s, controller))
                    .transpose()?;
                let source_host = sim.capture_digivolution_host(iid)?;
                let mut removed = sim.take_stack_positions(p, ix, &picked);
                // Removal had to run high→low, but the BATCH is reported bottom-first — the order the
                // positional sibling produces and the order the stack is displayed in. Both ops feed the
                // same tail, so this keeps the `StackTrashed` list, the trash-pile insertion order and
                // the ＜Digi-Burst＞ return-window scan identical for the same set of cards, whichever op
                // took them (§15-8-3 lets the turn player order simultaneous triggers, so neither order
                // is illegal — but two orders out of one tail is a difference nobody chose).
                removed.reverse();
                removed_count = removed.len();
                // ＜Digi-Burst＞ is activated BY trashing (§16-14) and its processing condition is
                // judged by the printing: a fixed N that came up short did not activate (rulings
                // 85 / 88), an "up to N" did as soon as one card went (ruling 82).
                let activated = digiburst && count.complete(removed_count);
                sim.settle_digivolution_cards_trashed(
                    iid,
                    p,
                    removed,
                    digiburst,
                    activated,
                    source_host,
                    by,
                    generation,
                )?;
            } else {
                // Nothing above blocked the trash; the target simply is not on the board to take from.
                sim.refuse(Some(iid), FailReason::Gone);
            }
            Ok(removed_count)
        })
    }

    /// §4-8: stored cards below a Tamer are not digivolution cards.
    pub(super) fn capture_digivolution_host(
        &mut self,
        iid: Iid,
    ) -> Result<Option<CardAtEvent>, NeedDecision> {
        if self.read_query(|reader| reader.under_cards_are_digivolution_cards(iid))? {
            self.capture_card_at_event(iid)
        } else {
            Ok(None)
        }
    }

    pub(super) fn note_host_digivolution_cards_trashed(
        &mut self,
        source_host: Option<CardAtEvent>,
        iid: Iid,
        cards: &[(CardInstance, Option<usize>)],
        by: Option<EventEffect>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if let Some(source_host) = source_host {
            self.note_digivolution_cards_trashed(iid, &source_host, cards, by, generation)?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)] // victim facts and causing effect remain explicit
    fn settle_digivolution_cards_trashed(
        &mut self,
        iid: Iid,
        p: Pid,
        removed: Vec<CardInstance>,
        digiburst: bool,
        activated: bool,
        source_host: Option<CardAtEvent>,
        by: Option<EventEffect>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        // Display fact: digivolution cards trashed (the top is unchanged). Named before §4-21
        // routing — a token among them is still named here.
        if !removed.is_empty() {
            self.events.push(ClientEvent::StackTrashed {
                card: self.card_ref(iid),
                cards: card_numbers(&removed),
                de_digivolve: false,
            });
        }
        // §4-21: a token among the trashed cards leaves the game, not the trash.
        // N2: these ARE digivolution cards. M1: an explicit effect trash → `by_effect`.
        let slots = self.trash_or_remove_stack(p, removed.clone());
        let noted: Vec<(CardInstance, Option<usize>)> =
            removed.iter().cloned().zip(slots).collect();
        self.note_host_digivolution_cards_trashed(source_host, iid, &noted, by, generation)?;
        // M4: a ＜Digi-Burst＞-cost trash opens the self-return window — scan
        // the just-trashed cards for an inherited `When::TrashedAsDigiBurstCost` reactor
        // (enqueued as pending so the Digi-Burst effect resolves first, Q1155). A token
        // already left the GAME (not the trash), so it can never return — skip it.
        // M3 (BT5-056): this op IS one ＜Digi-Burst＞ activation — broadcast
        // `Event::DigiBurstActivated` ONCE here (the single activation choke; distinct
        // from the per-trashed-card `TrashedAsDigiBurstCost` above). Broadcast (no
        // subject), so `emit_trigger` delivers it board-wide; the `run` scopes via `owner`.
        // The self-return window follows the CARDS: each one went as a ＜Digi-Burst＞ cost whatever
        // the declaration's fate. Both windows follow the DECLARATION (`activated`, judged by the
        // op's `Declared`): §16-14 activates BY trashing, so a fixed N that came up short — a
        // guarded card among the picks (Q1920) — leaves the §15-7 processing condition unmet;
        // an "up to N" activated as soon as one card went (ruling 82). Nothing that ran on a
        // declaration that never activated was trashed BY the keyword, so the "when this card was
        // trashed by this Digimon's ＜Digi-Burst＞" return (BT4-008) is judged by the same
        // predicate as the broadcast — Q1155 puts that return AFTER ＜Digi-Burst＞ activates, and
        // Q1567 puts the trashed card's own triggers after the activation too. A redirect does
        // not run this handler at all: the checkpoint finishes the op with what the responder
        // gave, so the cost can be paid in full (Q2006) while neither window fires — unreachable
        // today (no ＜Digi-Burst＞ printing shares a timing with the one redirect that exists) and
        // listed. The §15-14-1 use is spent either way.
        if digiburst && activated && !removed.is_empty() {
            self.enqueue_digiburst_trash_triggers(p, &noted, generation)?;
        }
        if activated {
            self.emit_trigger(Event::DigiBurstActivated { owner: p }, generation)?;
        }

        Ok(())
    }

    /// The [`Op::PlaceFacedownAsDigivolution`] arm of [`Sim::apply_op`].
    pub(super) fn op_place_facedown_as_digivolution(
        &mut self,
        player: Pid,
        host: Iid,
        source: FacedownSource,
        controller: Pid,
        generation: u32,
        effect: Option<EffectSource<'_>>,
    ) -> Result<bool, NeedDecision> {
        let placement_origin = self.capture_under_placement_origin(effect, controller)?;
        let from_security = matches!(source, FacedownSource::SecurityTop);
        self.atomic_step(|sim| {
            // Place `player`'s card(s) FACE DOWN as `host`'s bottom digivolution cards (§4-7-9:
            // face-down slots of the one pile). `host` may sit in battle OR breeding (＜Training＞)
            // — resolved via `find_field_instance`.
            if player >= 2 {
                sim.refuse(None, FailReason::Malformed);
                return Ok(false);
            }
            let Some((hp, _, _)) = sim.find_field_instance(host) else {
                sim.refuse(Some(host), FailReason::Gone);
                return Ok(false);
            };
            Ok({
                // How many cards the source names — one for the deck top / a hand slot, the chosen
                // trash slots otherwise.
                let requested = match &source {
                    FacedownSource::DeckTop
                    | FacedownSource::SecurityTop
                    | FacedownSource::Hand { .. } => 1,
                    FacedownSource::Trash { indices, .. } => {
                        let mut idxs = indices.clone();
                        idxs.sort_unstable();
                        idxs.dedup();
                        idxs.len()
                    }
                };
                // Resolve the card(s) to place from the source zone.
                let disclosed = match &source {
                    FacedownSource::SecurityTop => {
                        sim.disclose_top(ZoneId::Security(player), Recipients::Private(hp))
                    }
                    FacedownSource::DeckTop => {
                        sim.disclose_top(ZoneId::Deck(player), Recipients::Private(hp))
                    }
                    FacedownSource::Hand { index } => {
                        sim.disclose_cards(ZoneId::Hand(player), &[*index], Recipients::Private(hp))
                    }
                    FacedownSource::Trash { .. } => Ok(()),
                };
                if disclosed.is_err() {
                    return Ok(false);
                }
                let taken: Vec<(CardInstance, KnownIdentity)> = match source {
                    FacedownSource::SecurityTop => sim
                        .take_known_top(ZoneId::Security(player))
                        .into_iter()
                        .collect(),
                    // "your deck's top card" — the deck Vec's TAIL (deck top = `pop`).
                    FacedownSource::DeckTop => sim
                        .take_known_top(ZoneId::Deck(player))
                        .into_iter()
                        .collect(),
                    FacedownSource::Hand { index } => sim
                        .take_known_card(ZoneId::Hand(player), index)
                        .into_iter()
                        .collect(),
                    FacedownSource::Trash { indices, order } => {
                        let slots = indices
                            .into_iter()
                            .map(|i| (ZoneId::Trash(player), i))
                            .collect();
                        let slots = sim.resolve_placement_slots(
                            slots,
                            controller,
                            effect,
                            PlacementDestination::Under,
                            order,
                        )?;
                        sim.take_placement_slots(&slots)
                            .into_iter()
                            .map(|(_, card, known)| (card, known))
                            .collect()
                    }
                };
                let placed_count = taken.len();
                for (card, known) in taken {
                    // Count-only display fact — identity stays HIDDEN (a face-down digivolution
                    // card, like a face-down security).
                    sim.events.push(ClientEvent::DigivolutionAdded {
                        from: None,
                        host: sim.card_ref(host),
                        card: CardRef::hidden(),
                    });
                    // §4-4-2: the bottom digivolution card = slot 0; several placed cards keep the
                    // order the op took them in (the first taken ends up highest).
                    sim.insert_known_stack_card(host, 0, StackCard::down(card), known);
                }
                // §4-4-2: the PLACEMENT itself is a public under-add (the ST23 A1 under-Tamer
                // face-down precedent fires its trigger too) — but §4-7-9 bars referencing the
                // face-down identities, so the observer sweep gets an EMPTY `placed` list:
                // count-only "when cards are placed under a Digimon" observers fire, while a
                // trait/name-gating reactor (which filters `placed`) correctly sees nothing.
                if placed_count > 0 {
                    sim.emit_under_placed_for_host_faced(
                        host,
                        controller,
                        Vec::new(),
                        placed_count,
                        false,
                        generation,
                        placement_origin.clone(),
                    )?;
                }
                if from_security && placed_count > 0 {
                    sim.emit_trigger(
                        Event::SecurityRemoved {
                            cause: SecurityRemovalCause::EffectOtherRemoval,
                            players: vec![player],
                        },
                        generation,
                    )?;
                }
                // Every named card, or the placement did not do what it says.
                let complete = placed_count > 0 && placed_count == requested;
                if !complete {
                    sim.refuse(Some(host), FailReason::NothingToPlace);
                }
                complete
            })
        })
    }

    /// The [`Op::TrashBottomFacedownDigivolution`] arm of [`Sim::apply_op`]. Returns whether a card
    /// really left a pile — on a redirect that is the responder's own bottom digivolution card,
    /// not this one's.
    pub(super) fn op_trash_bottom_facedown_digivolution(
        &mut self,
        iid: Iid,
        by: Option<EventEffect>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        if !self.read_op_query(|reader| reader.is_field_digimon(iid))? {
            self.refuse(Some(iid), FailReason::NotEligible);
            return Ok(false);
        }
        self.trash_bottom_facedown_card(iid, by, generation)
    }

    fn trash_bottom_facedown_card(
        &mut self,
        iid: Iid,
        by: Option<EventEffect>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            let Some((p, _)) = sim.find_instance(iid) else {
                sim.refuse(Some(iid), FailReason::Gone);
                return Ok(false);
            };
            let is_tamer = sim.read_query(|reader| reader.is_tamer_top(iid))?;
            let source_host = sim.capture_digivolution_host(iid)?;
            let empty_reason = if is_tamer {
                FailReason::NothingToPlace
            } else {
                FailReason::NothingToActOn
            };
            // Q4785: the first face-down digivolution card from the bottom — face-up cards below it
            // are passed over.
            let Some(slot) = sim.bottom_face_down_slot(iid) else {
                sim.refuse(Some(iid), empty_reason);
                return Ok(false);
            };
            let zone = ZoneId::Under(iid, UnderPile::Stack);
            if sim
                .disclose_cards(zone, &[slot], Recipients::Public)
                .is_err()
            {
                return Ok(false);
            }
            let Some(card) = sim.remove_card(zone, slot) else {
                sim.refuse(Some(iid), empty_reason);
                return Ok(false);
            };
            sim.events.push(ClientEvent::StackTrashed {
                card: sim.card_ref(iid),
                cards: vec![card.number().clone()],
                de_digivolve: false,
            });
            let slots = sim.trash_or_remove_stack(p, vec![card.clone()]);
            let noted: Vec<(CardInstance, Option<usize>)> =
                std::iter::once(card).zip(slots).collect();
            sim.note_host_digivolution_cards_trashed(source_host, iid, &noted, by, generation)?;

            Ok(true)
        })
    }

    /// The [`Op::TrashTopDigivolution`] arm of [`Sim::apply_op`].
    ///
    /// Returns how many digivolution cards were really removed (see
    /// [`Self::op_trash_bottom_digivolution`]).
    pub(super) fn op_trash_top_digivolution(
        &mut self,
        iid: Iid,
        open: &[usize],
        by: Option<EventEffect>,
        generation: u32,
    ) -> Result<usize, NeedDecision> {
        self.atomic_step(|sim| {
            let source_host = sim.capture_digivolution_host(iid)?;
            // `open` is the checkpoint's instruction, mirrored from the bottom handler: the top `count`
            // digivolution positions with the protected ones left out. Every question about whether a
            // card may be taken is settled before this is called.
            let mut removed_count = 0usize;
            if let Some((p, ix)) = sim.find_instance(iid) {
                // The top trash reports top-most first, which is the order `take_stack_positions`
                // removes in.
                let removed = sim.take_stack_positions(p, ix, open);
                removed_count = removed.len();
                // Display fact: digivolution cards trashed from the top of the buried pile (the
                // active top is unchanged). Named before §4-21 routing (a token is still named).
                if !removed.is_empty() {
                    sim.events.push(ClientEvent::StackTrashed {
                        card: sim.card_ref(iid),
                        cards: card_numbers(&removed),
                        de_digivolve: false,
                    });
                }
                // §4-21 token → out of game; §4-19 ＜Overflow＞ choke for an ACE among them.
                // N2: these ARE digivolution cards. M1: an explicit effect trash → `by_effect`.
                let slots = sim.trash_or_remove_stack(p, removed.clone());
                let noted: Vec<(CardInstance, Option<usize>)> =
                    removed.into_iter().zip(slots).collect();
                sim.note_host_digivolution_cards_trashed(source_host, iid, &noted, by, generation)?;
            } else {
                // Nothing blocked the trash; the target simply is not on the board to take from.
                sim.refuse(Some(iid), FailReason::Gone);
            }
            Ok(removed_count)
        })
    }

    /// The [`Op::TrashTopOfStack`] arm of [`Sim::apply_op`].
    ///
    /// Returns whether a card really left (`false` for an immune / gone target).
    pub(super) fn op_trash_top_of_stack(
        &mut self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        // BT8-110: trash the ACTIVE TOP card (the current form) — JA「上から1枚破棄」. With ≥2
        // cards the Digimon de-forms (no removal, not a deletion — the card below becomes the
        // top); with exactly 1 card the whole Digimon is removed to the trash.
        // The whole-target question is settled by the checkpoint, before this is called;
        // `controller` survives here only as the deleting player of the one-card case below.
        let mut trashed = false;
        let Some((p, ix)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        };
        {
            let len = self.game.players[p].battle[ix].stack.len();
            if len >= 2 {
                return self.atomic_step(|sim| {
                    if let Some(card) = sim.remove_top_card(ZoneId::Under(iid, UnderPile::Stack)) {
                        trashed = true;
                        // §4-19 ＜Overflow＞ / §4-21 token handling both live in
                        // `trash_or_remove_stack` below — the central leave-to-trash choke —
                        // so no `on_card_leaves_field` here (a second call double-fires
                        // Overflow's memory loss).
                        sim.events.push(ClientEvent::StackTrashed {
                            card: sim.card_ref(iid),
                            cards: vec![card.number().clone()],
                            de_digivolve: false,
                        });
                        sim.trash_or_remove_stack(p, vec![card.clone()]);
                        // The trashed card is the active top (not a digivolution card), so no
                        // §4-3-2 digivolution-card-trashed count is noted.
                        // N4: the active top was trashed → fire the board-wide
                        // `When::TopCardTrashed` observers (BT21-094); the de-formed host reads
                        // [Armor Form] from the trashed `card`.
                        sim.enqueue_top_card_trashed_observers(
                            p,
                            card.number().clone(),
                            generation,
                        )?;
                    }
                    Ok(trashed)
                });
            } else if len == 1 {
                // The top IS the whole Digimon → trashing it removes the instance. Capture the
                // trashed top BEFORE the delete so the N4 observer can still read its identity.
                let card = self.game.players[p].battle[ix].top().cloned();
                trashed = self.delete(iid, Cause::Effect, Some(controller), source, generation)?;
                if let Some(card) = card {
                    self.enqueue_top_card_trashed_observers(p, card.clone(), generation)?;
                }
                // A `delete` that refused recorded its own reason; nothing to add here.
            } else {
                // A live instance with an empty stack — defensive, no card produces it.
                self.refuse(Some(iid), FailReason::NothingToActOn);
            }
        }
        Ok(trashed)
    }

    /// The [`Op::PlaceOwnTopStackAsBottomDigivolution`] arm of [`Sim::apply_op`].
    pub(super) fn op_place_own_top_stack_as_bottom_digivolution(
        &mut self,
        iid: Iid,
        controller: Pid,
        generation: u32,
        mut placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            // G2 (BT22-006/043/044/054/069): the ＜CS-cycle＞ — move `iid`'s active TOP
            // stacked card to the BOTTOM (index 0) of its OWN stack. The card beneath becomes the
            // new active top (SAME instance, de-formed); the moved card is now a bottom
            // digivolution card. Needs ≥2 cards (a top to move + a card beneath to keep as top).
            let Some((p, ix)) = sim.find_instance(iid) else {
                sim.refuse(Some(iid), FailReason::Gone);
                return Ok(false);
            };
            if sim.game.players[p].battle[ix].stack.len() < 2 {
                sim.refuse(Some(iid), FailReason::NothingToActOn);
                return Ok(false);
            }
            {
                {
                    let top_facts = sim.capture_card_at_event(iid)?;
                    let top_ix = sim.game.players[p].battle[ix].stack.len().saturating_sub(1);
                    let Some(moved) = sim.remove_stack_card(iid, top_ix) else {
                        sim.refuse(Some(iid), FailReason::NothingToActOn);
                        return Ok(false);
                    };
                    {
                        // The moved card keeps its face (§4-7-9): a face-down top goes down unnamed.
                        let shown = slot_ref(&moved);
                        let (placed, face_down) = if moved.face_down {
                            (Vec::new(), 1)
                        } else {
                            (vec![moved.card.clone()], 0)
                        };
                        placement_origin.field_tops.extend(top_facts);
                        sim.insert_stack_card(iid, 0, moved);
                        // Display: the host gained a bottom digivolution card (its new top is read
                        // live from state).
                        sim.events.push(ClientEvent::DigivolutionAdded {
                            from: None,
                            host: sim.card_ref(iid),
                            card: shown,
                        });
                        // §15-8-3: an effect placed a Digimon card in this Digimon's digivolution
                        // cards → fire `UnderPlaced` with `self_cycle = true` so BT22-006 reacts and
                        // the new top's own [Your Turn] reactor retriggers (Q4895/4896/4907).
                        sim.emit_under_placed_for_host_faced(
                            iid,
                            controller,
                            placed,
                            face_down,
                            true,
                            generation,
                            placement_origin.clone(),
                        )?;
                    }
                }
            }
            Ok(true)
        })
    }

    /// The [`Op::TrashDigivolutionAt`] arm of [`Sim::apply_op`].
    ///
    /// Returns how many digivolution cards were really removed (see
    /// [`Self::op_trash_bottom_digivolution`]).
    pub(super) fn op_trash_digivolution_at(
        &mut self,
        iid: Iid,
        open: &[usize],
        by: Option<EventEffect>,
        generation: u32,
    ) -> Result<usize, NeedDecision> {
        self.atomic_step(|sim| {
            let source_host = sim.capture_digivolution_host(iid)?;
            // `open` is the checkpoint's instruction: the chosen set with BT9-109's protected
            // positions dropped out of it (Q1923 — a guarded card can't be trashed by ANY effect,
            // the card's own costs included; Q1922 — the unguarded choices still go, nothing moves
            // up to replace what stayed). Every question about whether a card may be taken is settled
            // before this is called.
            let mut removed_count = 0usize;
            if let Some((p, ix)) = sim.find_instance(iid) {
                // G2 (ST21-04): the player chose WHICH digivolution cards to trash. Only indices
                // strictly below the top are digivolution cards (§4-3-2); the top index and anything
                // out of range are silently skipped inside `take_stack_positions`.
                let removed = sim.take_stack_positions(p, ix, open);
                removed_count = removed.len();
                // Display fact: named before §4-21 routing (a token is still named), like
                // `Op::TrashTopDigivolution`.
                if !removed.is_empty() {
                    sim.events.push(ClientEvent::StackTrashed {
                        card: sim.card_ref(iid),
                        cards: card_numbers(&removed),
                        de_digivolve: false,
                    });
                }
                // §4-21 token → out of game; §4-19 ＜Overflow＞ choke for an ACE among them.
                // N2: these ARE digivolution cards (chosen ones). M1: explicit effect trash.
                let slots = sim.trash_or_remove_stack(p, removed.clone());
                let noted: Vec<(CardInstance, Option<usize>)> =
                    removed.into_iter().zip(slots).collect();
                sim.note_host_digivolution_cards_trashed(source_host, iid, &noted, by, generation)?;
            } else {
                // Nothing blocked the trash; the target simply is not on the board to take from.
                sim.refuse(Some(iid), FailReason::Gone);
            }
            Ok(removed_count)
        })
    }

    /// The [`Op::PlaceTrashCardsUnder`] arm of [`Sim::apply_op`].
    #[allow(clippy::too_many_arguments)] // source zone, destination and causing effect stay explicit
    pub(super) fn op_place_trash_cards_under(
        &mut self,
        player: Pid,
        host: Iid,
        indices: Vec<usize>,
        below_top: bool,
        controller: Pid,
        generation: u32,
        source: Option<EffectSource<'_>>,
        order: PlacementOrder,
    ) -> Result<OpReport, NeedDecision> {
        let placement_origin = self.capture_under_placement_origin(source, controller)?;
        self.atomic_step(|sim| {
            // All distinct requested slots must land to complete the cost (§15-7-2).
            let mut requested: Vec<usize> = indices.clone();
            requested.sort_unstable();
            requested.dedup();
            let requested = requested.len();
            let indices = if player < 2 && sim.find_field_instance(host).is_some() {
                sim.resolve_placement_slots(
                    indices
                        .into_iter()
                        .map(|i| (ZoneId::Trash(player), i))
                        .collect(),
                    controller,
                    source,
                    PlacementDestination::Under,
                    order,
                )?
                .into_iter()
                .map(|(_, i)| i)
                .collect()
            } else {
                indices
            };
            let placement = sim.place_trash_cards_under(player, host, indices, below_top);
            let actual = placement.placed_ids.len();
            let complete = requested > 0 && actual == requested;
            if !complete {
                // The placement helper answers with a bare `UnderPlacement`, and a short landing
                // has three causes; they are told apart here rather than by threading a reason back
                // through a struct two other callers share.
                sim.refuse(
                    Some(host),
                    if player >= 2 {
                        FailReason::Malformed
                    } else if sim.find_field_instance(host).is_none() {
                        FailReason::Gone
                    } else {
                        // The indices, not the host: the trash held nothing at some of them.
                        FailReason::NothingToPlace
                    },
                );
            }
            if placement.placed {
                sim.emit_under_placed_for_host(
                    host,
                    controller,
                    placement.placed_ids.clone(),
                    false,
                    generation,
                    placement_origin.clone(),
                )?;
            }
            Ok(OpReport::PlacedCards {
                host,
                cards: card_numbers(&placement.placed_ids),
                complete,
            })
        })
    }

    /// The [`Op::PlaceHandCardUnderAsDigivolution`] arm of [`Sim::apply_op`].
    pub(super) fn op_place_hand_card_under_as_digivolution(
        &mut self,
        host: Iid,
        hand_index: usize,
        bottom: bool,
        controller: Pid,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            // M2: same symmetric `UnderPlaced` emit as `Op::PlaceTrashCardsUnder`.
            // N3: thread whether the placed card was a Tamer (BT17-007/019 place a
            // [Tamer] from hand as a bottom digivolution card).
            // Returns whether the card was placed.
            let Ok(placement) = sim.place_hand_card_under_as_digivolution(host, hand_index, bottom)
            else {
                return Ok(false);
            };
            if !placement.placed {
                // Same shape as the trash-sourced sibling above: a missing host and a hand index
                // past the end are different answers behind one boolean.
                sim.refuse(
                    Some(host),
                    if sim.find_field_instance(host).is_none() {
                        FailReason::Gone
                    } else {
                        // The hand index, not the host: it points past the end of that hand.
                        FailReason::NothingToPlace
                    },
                );
            }
            if placement.placed {
                sim.emit_under_placed_for_host(
                    host,
                    controller,
                    placement.placed_ids,
                    false,
                    generation,
                    placement_origin.clone(),
                )?;
            }
            Ok(placement.placed)
        })
    }

    /// The [`Op::PlayUpToNNamedFromDigivolution`] arm of [`Sim::apply_op`]: the instances played,
    /// complete iff every card that COULD be played was — `min(count, the named cards present)`.
    /// BT22-007 Q4859/Q4860/Q4861 (grade A): with only two such cards "3, or as many as possible"
    /// is met by two; with three, all three must go; a card a play prohibition keeps under the
    /// host was attempted and not played, so the op fell short.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn op_play_up_to_n_named_from_digivolution(
        &mut self,
        host: Iid,
        name: CardId,
        count: u8,
        optional: bool,
        ask: &NamedPick,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        // Q4859-Q4861 fix the NUMBER: "N, or as many as possible" is `min(count, the named cards
        // the host holds)`, and a card a play prohibition keeps under the host still counts
        // against it. §15-10 / §15-11-1 then make WHICH of them go the controller's choice —
        // asked once, for exactly that number, over every card answering to the name.
        let candidates = self.named_under_slots_of(host, name.as_str(), ask.referrer);
        let required = (count as usize).min(candidates.len());
        let mut chosen: Vec<usize> = Vec::new();
        if required > 0 {
            let cards: Vec<CardId> = candidates.iter().map(|(_, c)| c.clone()).collect();
            let slots: Vec<usize> = candidates.iter().map(|&(slot, _)| slot).collect();
            if let Some(choice) = self
                .choose_cards_count_masked(
                    controller,
                    cards,
                    Vec::new(),
                    Some((host, slots)),
                    (required, required),
                    optional,
                    Vec::new(),
                    &ask.card,
                    &ask.label,
                )
                .map_err(|mut question| {
                    if let Some((owner, _, _)) = self.find_field_instance(host)
                        && let Err(stop) = self.read_query(|reader| {
                            reader.describe_play_options(
                                &mut question.0,
                                owner,
                                CardZone::Under,
                                None,
                                |_| true,
                            )
                        })
                    {
                        return stop;
                    }
                    question
                })?
            {
                chosen = choice
                    .iter()
                    .filter_map(|&k| candidates.get(k))
                    .map(|&(slot, _)| slot)
                    .collect();
            }
        }
        let played: Vec<Iid> = self
            .play_without_paying_together(
                chosen
                    .into_iter()
                    .map(|stack_index| PlaySource::Under {
                        card: SelectedUnderCard::at(self.game, host, stack_index),
                    })
                    .collect(),
                true,
                false,
                None,
                source,
                controller,
                generation,
            )?
            .iter()
            .filter_map(OpReport::new_instance)
            .collect();
        // Q4859-Q4861: "as many as possible" is measured against the named cards the host held
        // when the op began, capped at `count`; a barred card counts against it, and nothing
        // played is never complete.
        let complete = !played.is_empty() && played.len() == required;
        if played.is_empty() {
            let reason = if self.find_field_instance(host).is_none() {
                FailReason::Gone
            } else {
                FailReason::NothingToActOn
            };
            self.refuse(Some(host), reason);
        }
        Ok(OpReport::played_many(played, complete))
    }

    /// The [`Op::BlindPlaceOpponentHandCardUnder`] arm of [`Sim::apply_op`].
    ///
    /// Q5163 — an opponent Digimon/Tamer unaffected by this effect can't be the host — is settled
    /// at the checkpoint, ahead of this handler, so the effect's source card is not passed here.
    /// Returns whether a card was placed.
    pub(super) fn op_blind_place_opponent_hand_card_under(
        &mut self,
        host: Iid,
        controller: Pid,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            if sim.find_instance(host).is_none() {
                sim.refuse(Some(host), FailReason::Gone);
                return Ok(false);
            }
            // Blind index-0 of the host OWNER's hand → FACE-UP §4-4-2 bottom (Q5162). The helper
            // reads the host owner's hand (= the opponent's, since `host` is theirs). Empty hand →
            // NONE (no-op). Then fire whichever under-add triggers the host's CURRENT identities
            // support — both, when it is a Tamer that is also a Digimon (ADR-0011).
            let placement = sim.place_hand_card_under_as_digivolution(host, 0, true)?;
            if !placement.placed {
                // The host is on the board (checked above), so the only remaining answer is an
                // empty hand to take the blind card from — the OWNER's hand, which has nothing to do
                // with the host's own digivolution cards. Recording `NothingToActOn` here would put
                // "this Digimon has no digivolution cards" on a fully-stacked target (
                // review); the hand is what is empty.
                sim.refuse(Some(host), FailReason::NothingToPlace);
            }
            if placement.placed {
                sim.emit_under_placed_for_host(
                    host,
                    controller,
                    placement.placed_ids,
                    false,
                    generation,
                    placement_origin.clone(),
                )?;
            }
            Ok(placement.placed)
        })
    }
}

/// The public face of a moved slot: a face-down card is named to no one (§4-7-9).
fn slot_ref(slot: &StackCard) -> CardRef {
    if slot.face_down {
        CardRef::hidden()
    } else {
        CardRef::named(slot.card.number().clone())
    }
}

#[cfg(test)]
pub(super) fn stack_inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards.iter().map(|c| c.to_string().into()).collect(),
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

#[cfg(test)]
pub(super) fn bare_inst(iid: Iid, cards: &[&str]) -> Instance {
    Instance {
        iid,
        stack: cards.iter().map(|c| c.to_string().into()).collect(),
        links: Vec::new(),
        suspended: false,
        installed: Vec::new(),
        buffs: Vec::new(),
        played_this_turn: false,
        entered_turn: 0,
        entered_by_effect: false,
        digivolved_by_effect: false,
    }
}

impl Reader<'_> {
    /// A1 (ST23): whether `iid`'s top card is a Tamer — the under-Tamer storage ops only
    /// target a Tamer instance (a non-Tamer / unknown target is a no-op per their contracts).
    pub(super) fn is_tamer_top(&self, iid: Iid) -> bool {
        self.board
            .live_top(self.registry, iid)
            .is_some_and(|c| c.is_tamer())
    }
}

impl Reader<'_> {
    /// §16-12's own stopping rule, expressed ONCE and as a READ — how many cards a
    /// ＜De-Digivolve＞ may still take off `iid`'s TOP before it would have to reduce a
    /// level-3-or-lower card ("can't reduce below level 3") or run out of digivolution cards,
    /// capped at `cap`. The declaration is bounded by it and the peel takes exactly what it
    /// returns, so the number offered and the number taken cannot drift apart.
    ///
    /// Guards are deliberately NOT collected here, and the reason is STRUCTURAL rather
    /// than a property of the one shipped guarded card. / Q4563: a peel takes the cards
    /// 「上に重ねられている」 — it is not the "an effect trashes digivolution cards" category the
    /// guard's own wording names ("[X Antibody] in this Digimon's **digivolution cards**"), and by
    /// the time the strip reaches a buried guarded card that card is the TOP, so it is not a
    /// digivolution card and the carrier is not "this Digimon". What happens to it then is Q1921's
    /// §17-1-3-2-2 rule trash, which is not an effect either. (Q1920 is the ＜Digi-Burst＞ ruling —
    /// 「≪デジバースト≫による破棄も効果によるもの」 — and belongs to the positional / chosen
    /// digivolution-trash handlers, not to this walk; the pre-ruling-58 note here cited it for
    /// ＜De-Digivolve＞ and leaned on BT9-109 happening to be level-less, which ruling 58 has now
    /// removed as a stopping condition. See `docs/engine-core.md`.)
    pub(super) fn de_digivolve_peelable(&self, iid: Iid, cap: u8) -> usize {
        let Some((p, ix)) = self.find_instance(iid) else {
            return 0;
        };
        let Some(stack) = self
            .game
            .players
            .get(p)
            .and_then(|pl| pl.battle.get(ix))
            .map(|inst| &inst.stack)
        else {
            return 0;
        };
        let mut n = 0usize;
        while n < cap as usize {
            // The stack as it would stand after `n` peels; `len - 1` is the top card then.
            let len = stack.len().saturating_sub(n);
            if len <= 1 {
                // §16-12 / General Rules Q&A "De-Digivolve" No.3, SECOND half: what is left has
                // no digivolution cards under it, so there is nothing more the strip may take.
                // The stack limit is separate from the level comparison and ends the
                // strip on a level-less bottom card (`dedigivolution_level_floor_tests`, the `max: 2` Tamer case).
                break;
            }
            // The card that WOULD be the top after `n` peels, asked for its CURRENT
            // level — `LiveCard::as_if_top` is the carrier for a hypothetical top, so the day a
            // level-changing effect ships this reads it like every other level question.
            //
            // See the De-Digivolve ruling in `docs/rulings/evolution-and-movement.md`.
            // §16-12-4's "level 3 or lower" is a comparison, and a card with no
            // level answers no comparison, so ABSENCE MUST NOT STOP THE STRIP — General Rules Q&A
            // "Digimon without levels" No.5 asks outright whether a level-less Digimon holding
            // digivolution cards can be ＜De-Digivolve＞d and answers yes. §16-12-6 and BT9-107
            // Q1916 add that the strip runs to the declared number even across a card-category
            // change, "De-Digivolve" No.3 has a Tamer digivolution card trashed by it, and No.4
            // has a surfaced Tamer stay a Tamer. The retired `unwrap_or(0)` compared 0 <= 3 and
            // broke, which handed every level-less card in a stack — a Tamer among the
            // digivolution cards ("De-Digivolve" No.3's own board), a buried Option (BT9-109
            // [X Antibody]'s `[Main]` places itself as a bottom digivolution card), a level-less
            // Digimon — an immunity to ＜De-Digivolve＞ that no card face prints. (NOT ＜Save＞:
            // §16-20 places the card under a **Tamer**, and cards under a Tamer are not
            // digivolution cards at all.)
            //
            // What the strip LEAVES is not this walk's question: a surfaced Option is taken by the
            // §17-1-3-2-2 rule check on the next pass (`Sim::is_trash_target`, Q1921) and a
            // surfaced Tamer is at home in the battle area (§8-3-2-1). The floor itself stays for
            // cards that HAVE a level; §16-12-4's contested status (its own 2026-08-18 PDF lists it
            // as deleted in the revision history while still printing it) is recorded in
            // `docs/rules-questions.md`, and ruling 58 takes the reading both sides agree on.
            let top_level = stack
                .get(len - 1)
                .and_then(StackCard::face_up)
                .and_then(|c| self.registry.get(c))
                .map(|d| self.board.as_if_top(self.registry, iid, d))
                .and_then(|c| c.effective_level().raw());
            if top_level.is_some_and(|lv| lv <= 3) {
                break; // §16-12-4: can't trash from a level-3-or-lower top card
            }
            n += 1;
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::{NeedDecision, bare_inst, stack_inst};
    use crate::sim::Sim;
    use crate::sim::ops::events_of;
    use crate::*;

    #[test]
    fn security_staging_emits_one_removal_after_the_whole_batch() {
        static WATCHER: CardDef = CardDef {
            number: "T-STAGE-SECURITY-WATCHER",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WhenSecurityRemoved,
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
        let registry = Registry::new(vec![&WATCHER]);
        for (indices, removed) in [
            (vec![], 0),
            (vec![99], 0),
            (vec![0, 0, 99], 1),
            (vec![1, 0], 2),
        ] {
            let mut game = Game::new();
            game.players[0].battle.push(bare_inst(1, &[WATCHER.number]));
            game.players[0].security =
                vec![SecCard::up("ST1-02".into()), SecCard::up("ST1-03".into())];
            if removed == 2 {
                let mut sim = Sim::new(&mut game, &registry, &[]);
                assert!(
                    sim.stage_play_security_cards_under(
                        0,
                        &indices,
                        None,
                        0,
                        7,
                        PlacementOrder::Choose,
                    )
                    .is_err()
                );
                assert_eq!(sim.game.players[0].security.len(), 2);
                assert!(sim.game.pending_play_under_cards.is_empty());
                assert!(sim.game.pending.is_empty());
            }
            let answers = [Answer::Indices(vec![1, 0])];
            let mut sim = Sim::new(&mut game, &registry, &answers);
            let report = sim
                .stage_play_security_cards_under(0, &indices, None, 0, 7, PlacementOrder::Choose)
                .unwrap();
            assert_eq!(report.count(), removed);
            assert_eq!(sim.game.players[0].security.len(), 2 - removed);
            assert_eq!(sim.game.pending_play_under_cards.len(), removed);
            assert_eq!(sim.game.pending.len(), usize::from(removed > 0));
            assert!(sim.game.pending.iter().all(
                |p| matches!(&p.event, crate::LiveEvent::SecurityRemoved { players, .. } if players == &[0])
            ));
        }
    }

    static RETURN_WATCHER: CardDef = CardDef {
        number: "T-PRIVATE-RETURN-WATCHER",
        card_type: CardType::Tamer,
        effects: &[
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
            Effect::new(
                When::DigivolutionCardReturnedToDeckBottom,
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

    fn mixed_dna_stack() -> Game {
        let mut game = Game::new();
        // Kimeramon's DNA digivolution combines two level-4 lines, including both eggs.
        game.players[1].battle.push(bare_inst(
            10,
            &[
                "ST1-01", "ST1-02", "ST1-07", "ST1-01", "ST1-02", "ST1-07", "BT8-084",
            ],
        ));
        game.players[1].deck = vec!["ST1-02".into()];
        game.players[1].egg_deck = vec!["ST1-01".into()];
        game.players[1].security = vec!["ST1-02".into()];
        game.players[0]
            .battle
            .push(bare_inst(20, &[RETURN_WATCHER.number]));
        game.ensure_card_ids();
        game
    }

    fn return_registry() -> Registry {
        Registry::new(vec![
            crate::cards::card("ST1-01").unwrap(),
            crate::cards::card("ST1-02").unwrap(),
            crate::cards::card("ST1-07").unwrap(),
            crate::cards::card("BT8-084").unwrap(),
            &RETURN_WATCHER,
        ])
    }

    #[test]
    fn mixed_under_returns_wait_for_all_orders_and_preserve_physical_copies() {
        let registry = return_registry();
        let original = mixed_dna_stack();
        for (order, selected) in [
            (PlacementOrder::Choose, vec![3, 4, 0, 1, 3]),
            (PlacementOrder::Selected, vec![0, 4, 3, 1, 3]),
        ] {
            for security in [false, true] {
                for answers in [vec![], vec![Answer::Indices(vec![1, 0])]]
                    .into_iter()
                    .filter(|_| order == PlacementOrder::Choose)
                {
                    let mut game = original.clone();
                    let mut sim = Sim::new(&mut game, &registry, &answers);
                    let result = if security {
                        sim.place_digivolution_cards_on_security(
                            10,
                            selected.clone(),
                            true,
                            None,
                            0,
                            0,
                            order,
                        )
                        .map(|moved| moved.len())
                    } else {
                        sim.return_digivolution_cards_to_deck_bottom(
                            10,
                            selected.clone(),
                            0,
                            None,
                            0,
                            order,
                        )
                    };
                    let NeedDecision(question) = result.unwrap_err();
                    assert_eq!(
                        question.chooser, 0,
                        "the effect's controller orders both destinations"
                    );
                    let DecisionKind::OrderCards { options, .. } = question.kind else {
                        panic!("order");
                    };
                    assert_eq!(
                        options,
                        vec![
                            if answers.is_empty() {
                                "ST1-01"
                            } else {
                                "ST1-02"
                            };
                            2
                        ]
                    );
                    assert_eq!(
                        serde_json::to_value(&*sim.game).unwrap(),
                        serde_json::to_value(&original).unwrap()
                    );
                    assert!(
                        !sim.events
                            .iter()
                            .any(|e| matches!(e, ClientEvent::Moved { .. }))
                    );
                }
                let mut game = original.clone();
                let before = game.players[1].battle[0].stack.clone();
                let answers = if order == PlacementOrder::Choose {
                    vec![Answer::Indices(vec![1, 0]), Answer::Indices(vec![0, 1])]
                } else {
                    vec![]
                };
                let mut sim = Sim::new(&mut game, &registry, &answers);
                let count = if security {
                    sim.place_digivolution_cards_on_security(
                        10,
                        selected.clone(),
                        true,
                        None,
                        0,
                        0,
                        order,
                    )
                    .map(|moved| moved.len())
                    .unwrap()
                } else {
                    sim.return_digivolution_cards_to_deck_bottom(
                        10,
                        selected.clone(),
                        0,
                        None,
                        0,
                        order,
                    )
                    .unwrap()
                };
                assert_eq!(count, 4);
                let side = &sim.game.players[1];
                assert_eq!(
                    side.egg_deck[..2]
                        .iter()
                        .map(|c| c.identity.cid)
                        .collect::<Vec<_>>(),
                    vec![before[3].card.identity.cid, before[0].card.identity.cid]
                );
                let actual: Vec<_> = if security {
                    side.security[..2]
                        .iter()
                        .map(|c| c.card.identity.cid)
                        .collect()
                } else {
                    side.deck[..2].iter().map(|c| c.identity.cid).collect()
                };
                assert_eq!(
                    actual,
                    vec![before[1].card.identity.cid, before[4].card.identity.cid]
                );
                assert_eq!(side.battle[0].stack(), vec!["ST1-07", "ST1-07", "BT8-084"]);
                assert!(
                    sim.events
                        .iter()
                        .filter_map(|e| match e {
                            ClientEvent::Moved { cards, .. } => Some(cards),
                            _ => None,
                        })
                        .all(|cards| cards.iter().all(Option::is_none))
                );
                if security {
                    assert_eq!(
                        sim.game.pending.len(),
                        1,
                        "one aggregate security-add timing"
                    );
                    assert_eq!(
                        sim.game.pending[0].event.security_added_to(1),
                        Some(&SecurityAdd::FaceDown { count: 2 })
                    );
                } else {
                    assert!(
                        sim.game.pending.is_empty(),
                        "deck-return timing belongs to its host"
                    );
                }
            }
        }
    }

    #[test]
    fn requested_deck_returns_trigger_the_host_including_egg_redirection() {
        let registry = return_registry();
        let mut game = Game::new();
        game.players[0].battle.push(bare_inst(
            10,
            &["ST1-01", "ST1-02", "ST1-02", RETURN_WATCHER.number],
        ));
        let answers = [Answer::Indices(vec![1, 0])];
        let mut sim = Sim::new(&mut game, &registry, &answers);
        assert_eq!(
            sim.return_digivolution_cards_to_deck_bottom(
                10,
                vec![0, 1, 2],
                0,
                None,
                0,
                PlacementOrder::Choose,
            )
            .unwrap(),
            3
        );
        assert_eq!(sim.game.pending.len(), 3);
        assert!(
            sim.game
                .pending
                .iter()
                .any(|pending| matches!(&pending.event,
            crate::LiveEvent::DigivolutionCardReturnedToDeckBottom { card: Some(card), .. } if card == "ST1-01"))
        );
    }

    #[test]
    fn egg_redirects_fulfill_placement_but_storage_locked_normal_cards_do_not() {
        let registry = return_registry();
        let mut game = mixed_dna_stack();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.begin_owned_deck_reveal(1, 1).unwrap();
        let applied = sim
            .apply_sequence(
                vec![crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                    order: PlacementOrder::Choose,
                    host: 10,
                    cards: crate::UnderCardSetData::Chosen(
                        vec![0, 1]
                            .into_iter()
                            .map(|position| {
                                crate::SelectedUnderCardData::test_selected(10, position)
                            })
                            .collect(),
                    ),
                }],
                None,
                0,
                0,
            )
            .unwrap();
        assert_eq!(applied.count(0), 1);
        assert!(!applied.cost_paid());
        assert_eq!(sim.game.players[1].egg_deck.len(), 2);
        assert_eq!(sim.game.players[1].battle[0].stack().len(), 6);
        assert!(
            sim.game.pending.is_empty(),
            "egg-deck return is not a main-deck return"
        );

        let mut game = mixed_dna_stack();
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.begin_security_inspection(1).unwrap();
        let applied = sim
            .apply_sequence(
                crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                    order: PlacementOrder::Choose,
                    host: 10,
                    cards: vec![0, 1]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(10, position))
                        .collect(),
                    bottom: true,
                }
                .into_ops(),
                None,
                0,
                0,
            )
            .unwrap();
        assert_eq!(
            applied.count(0),
            1,
            "redirected egg fulfills placement without adding security"
        );
        assert!(!applied.cost_paid());
        assert_eq!(sim.game.players[1].egg_deck.len(), 2);
        assert_eq!(sim.game.players[1].battle[0].stack().len(), 6);
        assert!(sim.game.pending.is_empty());
    }

    #[test]
    fn under_private_returns_keep_hidden_knowledge_and_apply_overflow_once() {
        let registry = Registry::new(vec![
            crate::cards::card("BT21-051").unwrap(),
            crate::cards::card("ST1-02").unwrap(),
            &RETURN_WATCHER,
        ]);
        for security in [false, true] {
            let mut original = Game::new();
            original.players[1].battle.push(
                bare_inst(10, &["ST1-02", RETURN_WATCHER.number])
                    .with_facedown_digivolution(vec!["BT21-051".into()]),
            );
            original.ensure_card_ids();
            let mut game = original.clone();
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let result = if security {
                sim.place_digivolution_cards_on_security(
                    10,
                    vec![0, 1],
                    false,
                    None,
                    0,
                    0,
                    PlacementOrder::Choose,
                )
                .map(|moved| moved.len())
            } else {
                sim.return_digivolution_cards_to_deck_bottom(
                    10,
                    vec![0, 1],
                    0,
                    None,
                    0,
                    PlacementOrder::Choose,
                )
            };
            let NeedDecision(question) = result.unwrap_err();
            let DecisionKind::OrderCards { options, .. } = question.kind else {
                panic!("order");
            };
            assert_eq!(options, vec!["", "ST1-02"]);
            assert_eq!(sim.game.memory, 0);
            assert_eq!(
                sim.game.players[1].battle[0].stack,
                original.players[1].battle[0].stack
            );
            let answers = [Answer::Indices(vec![1, 0])];
            let mut game = original.clone();
            let mut sim = Sim::new(&mut game, &registry, &answers);
            if security {
                assert_eq!(
                    sim.place_digivolution_cards_on_security(
                        10,
                        vec![0, 1],
                        false,
                        None,
                        0,
                        0,
                        PlacementOrder::Choose,
                    )
                    .map(|moved| moved.len())
                    .unwrap(),
                    2
                );
            } else {
                assert_eq!(
                    sim.return_digivolution_cards_to_deck_bottom(
                        10,
                        vec![0, 1],
                        0,
                        None,
                        0,
                        PlacementOrder::Choose,
                    )
                    .unwrap(),
                    2
                );
            }
            assert_eq!(sim.game.memory, 4);
            let zone = if security {
                ZoneId::Security(1)
            } else {
                ZoneId::Deck(1)
            };
            let known = sim
                .decisions
                .information
                .capture(sim.game, zone, 0)
                .unwrap();
            assert!(!known.is_public());
            assert!(!known.visible_to(0));
            assert!(known.visible_to(1));
            assert!(!sim.events.iter().any(|event| matches!(event, ClientEvent::Revealed { cards, .. } if cards.iter().any(|c| c == "BT21-051"))));

            let mut game = original.clone();
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let mut probe = crate::sim::ProbeRun::new(0, 0);
            probe.read_stop = true;
            sim.probe = Some(probe);
            assert!(
                sim.return_digivolution_cards_to_deck_bottom(
                    10,
                    vec![0, 1],
                    0,
                    None,
                    0,
                    PlacementOrder::Choose,
                )
                .is_err()
            );
            assert_eq!(
                sim.game.players[1].battle[0].stack,
                original.players[1].battle[0].stack
            );
            assert_eq!(sim.game.memory, 0);
        }
    }

    #[test]
    fn under_security_receipts_count_fulfilled_placements_separately_from_additions() {
        let registry = return_registry();
        for (selection, count, complete) in [(vec![0, 1], 2, true), (vec![1, 1, 99], 1, false)] {
            let mut game = mixed_dna_stack();
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let applied = sim
                .apply_sequence(
                    crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                        order: PlacementOrder::Choose,
                        host: 10,
                        cards: selection
                            .into_iter()
                            .map(|position| {
                                crate::SelectedUnderCardData::test_selected(10, position)
                            })
                            .collect(),
                        bottom: true,
                    }
                    .into_ops(),
                    None,
                    0,
                    0,
                )
                .unwrap();
            assert_eq!(applied.count(0), count);
            assert_eq!(applied.cost_paid(), complete);
            assert_eq!(sim.game.players[1].security.len(), 2);
            assert_eq!(sim.game.pending.len(), 1);
            assert_eq!(
                sim.game.pending[0].event.security_added_to(1),
                Some(&SecurityAdd::FaceDown { count: 1 })
            );
        }
    }

    #[test]
    fn single_under_egg_returns_emit_only_the_requested_return_timing() {
        let registry = return_registry();
        for to_deck_bottom in [false, true] {
            let mut game = mixed_dna_stack();
            game.players[1].battle[0] = bare_inst(10, &["ST1-01", RETURN_WATCHER.number]);
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.apply_sequence(
                vec![crate::OpData::ReturnDigivolutionCardToHand {
                    card: crate::SelectedUnderCardData::test_selected(10, 0),
                    to_deck_bottom,
                }],
                None,
                0,
                0,
            )
            .unwrap();
            assert_eq!(sim.game.players[1].egg_deck.len(), 2);
            assert!(sim.game.players[1].hand.is_empty());
            assert_eq!(sim.game.players[1].deck.len(), 1);
            assert_eq!(sim.game.pending.len(), usize::from(to_deck_bottom));
        }
    }
    #[test]
    fn trash_placement_receipts_preserve_partial_counts_and_paid_completion() {
        static HOST: CardDef = CardDef {
            number: "T-PLACE-HOST",
            name: "Placement Host",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            effects: &[Effect::new(
                When::OnPlay,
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
        static MATERIAL: CardDef = CardDef {
            number: "T-PLACE-MATERIAL",
            name: "Placement Material",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&HOST, &MATERIAL]);
        for (host, indices, actual, complete) in [
            (5, vec![0, 0], 1, true),
            (5, vec![0, 9], 1, false),
            (5, vec![9], 0, false),
            (5, vec![], 0, false),
            (99, vec![0], 0, false),
        ] {
            let mut g = Game::new();
            g.players[0].battle.push(bare_inst(5, &[HOST.number]));
            g.players[0].trash = vec![MATERIAL.number.into()];
            let site = crate::sim::triggers::RunSite::new(
                &HOST.effects[0],
                Some(5),
                None,
                0,
                crate::LiveEvent::InvokedOnPlay { iid: 5 },
            );
            let mut sim = Sim::new(&mut g, &reg, &[]);
            sim.resolve_and_apply(
                crate::OutcomeData::paid_sequence(
                    vec![crate::OpData::PlaceTrashCardsUnder {
                        order: PlacementOrder::Choose,
                        player: 0,
                        host,
                        indices,
                        below_top: true,
                    }],
                    |_, _| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: 0,
                                delta: 1,
                            },
                        ]))
                    },
                ),
                &site,
                |sim, ops| {
                    let is_placement = matches!(
                        ops.first(),
                        Some(crate::OpData::PlaceTrashCardsUnder { .. })
                    );
                    let applied = sim.apply_sequence(ops, None, 0, 0)?;
                    if is_placement {
                        assert_eq!(applied.count(0), actual);
                        assert_eq!(applied.cost_paid(), complete);
                        let expected: Vec<CardId> = if actual == 1 {
                            vec![MATERIAL.number.into()]
                        } else {
                            vec![]
                        };
                        assert_eq!(
                            applied.placed_cards(0, host).cloned().collect::<Vec<_>>(),
                            expected
                        );
                        assert_eq!(
                            applied
                                .placed_cards(0, host)
                                .next()
                                .and_then(|card| reg.get(card))
                                .and_then(|d| d.level.raw()),
                            if actual == 1 { Some(4) } else { None }
                        );
                    }
                    Ok(applied)
                },
            )
            .expect("placement and benefit do not pause");
            assert_eq!(sim.game.memory, i32::from(complete));
            assert_eq!(sim.game.players[0].trash.len(), 1 - actual);
            assert_eq!(sim.game.players[0].battle[0].stack().len(), 1 + actual);
        }
    }

    #[test]
    fn dedigivolve_dp_fact_preserves_absence_and_numeric_dp() {
        let reg = crate::card_registry();
        // Mechanism fixtures: reveal a Tamer, a Digi-Egg, or a DP-bearing Digimon.
        for (under, expected) in [
            ("BT24-085", None),
            ("BT24-002", None),
            ("ST1-03", Some(2000)),
        ] {
            let mut game = Game::new();
            game.players[1]
                .battle
                .push(stack_inst(5, &[under, "ST1-07"]));
            let events = events_of(
                &mut game,
                &reg,
                vec![crate::OpData::DeDigivolve { iid: 5, max: 1 }],
            );
            let fact = events
                .iter()
                .find(|event| {
                    matches!(event,
                ClientEvent::DpChanged { card, .. } if card.iid == Some(5))
                })
                .unwrap();
            assert_eq!(
                serde_json::to_value(fact).unwrap()["DpChanged"]["to"],
                serde_json::to_value(expected).unwrap(),
                "{under}"
            );
            let restored: Game =
                serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
            assert_eq!(
                crate::state::Board::full(&restored, 0).dp(&reg, 5).raw(),
                expected
            );
        }
    }

    #[test]
    fn dedigivolve_emits_stack_trashed_and_dp_changed() {
        // The de-digivolve fact set: what was trashed AND the new top's DP (the visible
        // "it got weaker"). (Revert the DpChanged emission → fails.)
        let reg = crate::card_registry();
        let mut g = Game::new();
        g.players[1].battle.push(Instance {
            iid: 5,
            stack: vec!["ST1-03".into(), "ST1-07".into()], // Lv3 under, Lv4 top
            links: vec![],
            suspended: false,
            played_this_turn: false,
            installed: vec![],
            buffs: vec![],
            entered_by_effect: false,
            digivolved_by_effect: false,
            entered_turn: 0,
        });
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::DeDigivolve { iid: 5, max: 1 }],
        );
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::StackTrashed { cards, .. } if cards == &vec!["ST1-07".to_string()]
            )),
            "trashed top named: {evs:?}"
        );
        assert!(
            evs.iter()
                .any(|e| matches!(e, ClientEvent::DpChanged { card, .. } if card.iid == Some(5))),
            "new top's DP is a logged fact: {evs:?}"
        );
    }

    #[test]
    fn dedigivolve_with_no_digivolution_cards_logs_no_effect() {
        // §16-12: a target with no digivolution cards is legally untouched — the log must
        // still say so instead of staying silent. (Revert the DeDigivolveNoEffect emission
        // → fails.)
        let reg = crate::card_registry();
        let mut g = Game::new();
        g.players[1].battle.push(Instance {
            iid: 5,
            stack: vec!["EX12-058".into()], // a Lv.6 with NO digivolution cards
            links: vec![],
            suspended: false,
            played_this_turn: false,
            installed: vec![],
            buffs: vec![],
            entered_by_effect: false,
            digivolved_by_effect: false,
            entered_turn: 0,
        });
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::DeDigivolve { iid: 5, max: 1 }],
        );
        assert!(
            !evs.iter()
                .any(|e| matches!(e, ClientEvent::StackTrashed { .. })),
            "nothing was trashed: {evs:?}"
        );
        assert!(
            evs.iter().any(
                |e| matches!(e, ClientEvent::DeDigivolveNoEffect { card } if card.iid == Some(5))
            ),
            "the no-op is a logged fact: {evs:?}"
        );
    }

    // ── G2 (ST21-04): indexed digivolution-card trash ────────────────────────

    #[test]
    fn trash_digivolution_at_trashes_chosen_under_cards() {
        // Chosen under-cards (and ONLY those) go; the top stays; removal runs from the
        // highest index down; the StackTrashed fact names the actually-trashed cards.
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(stack_inst(1, &["T-A", "T-B", "T-C", "T-TOP"]));
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::TrashDigivolutionAt {
                iid: 1,
                stack_indices: vec![0, 2]
                    .into_iter()
                    .map(|position| crate::SelectedUnderCardData::test_selected(1, position))
                    .collect(),
                count: None,
            }],
        );
        assert_eq!(
            g.players[0].battle[0].stack(),
            vec!["T-B".to_string(), "T-TOP".to_string()],
            "the unchosen under-card and the top remain"
        );
        assert_eq!(
            g.players[0].trash,
            vec!["T-C".to_string(), "T-A".to_string()],
            "exact trash contents, removed highest index first"
        );
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::StackTrashed { cards, .. }
                    if cards == &vec!["T-C".to_string(), "T-A".to_string()]
            )),
            "one StackTrashed names the trashed cards: {evs:?}"
        );
    }

    #[test]
    fn a_selected_copy_follows_slot_shifts_but_never_another_identical_copy() {
        static CARD: CardDef = CardDef {
            number: "T-SELECTED-COPY",
            card_type: CardType::Digimon,
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        for selected_position in [0, 1] {
            let mut game = Game::new();
            game.players[0].battle.push(stack_inst(
                1,
                &[CARD.number, CARD.number, CARD.number, CARD.number],
            ));
            game.ensure_card_ids();
            let chosen = SelectedUnderCard::at(&game, 1, selected_position);
            let reference = game.players[0].battle[0].stack[selected_position]
                .card
                .identity
                .cid;
            events_of(
                &mut game,
                &registry,
                vec![
                    crate::OpData::TrashBottomDigivolution {
                        iid: 1,
                        count: Declared::Fixed(1),
                    },
                    crate::OpData::ReturnDigivolutionCardToHand {
                        card: chosen,
                        to_deck_bottom: false,
                    },
                ],
            );
            if selected_position == 0 {
                assert!(game.players[0].hand.is_empty());
                assert_eq!(game.players[0].battle[0].under_len(), 2);
            } else {
                assert_eq!(game.players[0].hand.len(), 1);
                assert_eq!(game.players[0].hand[0].identity.cid, reference);
                assert_eq!(game.players[0].battle[0].under_len(), 1);
            }
            assert!(chosen.resolve(&game).is_none());
        }
    }

    #[test]
    fn trash_digivolution_at_skips_top_dupes_and_out_of_range() {
        // The top index (the Digimon's current form), out-of-range indices and duplicates
        // are silently skipped — no-panic; a fully-skipped pick emits nothing. A missing
        // instance is a no-op too.
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_inst(1, &["T-A", "T-TOP"]));
        let evs = events_of(
            &mut g,
            &reg,
            vec![
                crate::OpData::TrashDigivolutionAt {
                    iid: 1,
                    stack_indices: vec![1, 9, usize::MAX]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(1, position))
                        .collect(),
                    count: None,
                },
                crate::OpData::TrashDigivolutionAt {
                    iid: 99,
                    stack_indices: vec![0]
                        .into_iter()
                        .map(|position| crate::SelectedUnderCardData::test_selected(99, position))
                        .collect(),
                    count: None,
                },
            ],
        );
        assert_eq!(
            g.players[0].battle[0].stack(),
            vec!["T-A".to_string(), "T-TOP".to_string()],
            "nothing trashed"
        );
        assert!(g.players[0].trash.is_empty());
        assert!(
            !evs.iter()
                .any(|e| matches!(e, ClientEvent::StackTrashed { .. })),
            "no stale StackTrashed: {evs:?}"
        );
        // Duplicate indices collapse to one removal.
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::TrashDigivolutionAt {
                iid: 1,
                stack_indices: vec![0, 0]
                    .into_iter()
                    .map(|position| crate::SelectedUnderCardData::test_selected(1, position))
                    .collect(),
                count: None,
            }],
        );
        assert_eq!(g.players[0].battle[0].stack(), vec!["T-TOP".to_string()]);
        assert_eq!(g.players[0].trash, vec!["T-A".to_string()]);
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::StackTrashed { cards, .. } if cards == &vec!["T-A".to_string()]
            )),
            "deduped to a single trashed card: {evs:?}"
        );
    }

    static G2_TOKEN: CardDef = CardDef {
        number: "T-G2TOK",
        name: "Tokenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        token: true,
        ..CardDef::EMPTY
    };
    static G2_ACE: CardDef = CardDef {
        number: "T-G2ACE",
        name: "Acemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        properties: &[Property::Overflow(3)],
        ..CardDef::EMPTY
    };

    #[test]
    fn trash_digivolution_at_routes_tokens_and_overflow() {
        // §4-21: a token under-card leaves the GAME (not the trash) — but is still named in
        // the StackTrashed fact; §4-19: an ACE under-card fires ＜Overflow＞ on the way out.
        let reg = Registry::new(vec![&G2_TOKEN, &G2_ACE]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(stack_inst(1, &["T-G2TOK", "T-G2ACE", "T-TOP"]));
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::TrashDigivolutionAt {
                iid: 1,
                stack_indices: vec![0, 1]
                    .into_iter()
                    .map(|position| crate::SelectedUnderCardData::test_selected(1, position))
                    .collect(),
                count: None,
            }],
        );
        assert_eq!(g.players[0].battle[0].stack(), vec!["T-TOP".to_string()]);
        assert_eq!(
            g.players[0].trash,
            vec!["T-G2ACE".to_string()],
            "the token left the game; only the ACE reached the trash"
        );
        assert_eq!(g.memory, -3, "＜Overflow (-3)＞ choked on the ACE's leave");
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::StackTrashed { cards, .. }
                    if cards == &vec!["T-G2ACE".to_string(), "T-G2TOK".to_string()]
            )),
            "named before §4-21 routing — the token is still named: {evs:?}"
        );
        assert!(
            evs.iter()
                .any(|e| matches!(e, ClientEvent::MemoryChanged { to: -3 })),
            "the Overflow memory loss is logged: {evs:?}"
        );
    }

    // ── N2 (ST22-07): `Op::PlaceUnderTamerFromHand` ──────────────────────────

    // N2: hand cards land at the BOTTOM of the Tamer's stack (§4-4-2, top stays the Tamer),
    // the hand shrinks by exactly the in-range indices, and each placement is a NAMED
    // `DigivolutionAdded` (§4-4: under-Tamer cards are public).
    #[test]
    fn place_under_tamer_from_hand_moves_cards_to_stack_bottom() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].battle.push(bare_inst(5, &["T-TAMER"]));
        g.players[0].hand = vec!["T-A".into(), "T-B".into(), "T-C".into()];
        let evs = super::ops::events_of_with_answers(
            &mut g,
            &reg,
            vec![crate::OpData::PlaceUnderTamerFromHand {
                tamer: 5,
                hand_indices: vec![0, 2, 9], // 9 = out of range, silently skipped
            }],
            &[Answer::Indices(vec![1, 0])],
        );
        assert_eq!(g.players[0].hand, vec!["T-B".to_string()]);
        assert_eq!(
            g.players[0].battle[0].stack(),
            vec!["T-A".to_string(), "T-C".to_string(), "T-TAMER".to_string()],
            "picked cards sit at the bottom, ascending hand order; the Tamer stays on top"
        );
        let named: Vec<String> = evs
            .iter()
            .filter_map(|e| match e {
                ClientEvent::DigivolutionAdded { card, .. } => card.card.clone(),
                _ => None,
            })
            .collect();
        assert_eq!(named.len(), 2, "one named event per placed card");
        assert!(named.contains(&"T-A".to_string()) && named.contains(&"T-C".to_string()));
    }

    // N2 no-panic: an unknown tamer iid is a full no-op (the hand is untouched).
    #[test]
    fn place_under_tamer_from_hand_unknown_tamer_is_noop() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].hand = vec!["T-A".into()];
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::PlaceUnderTamerFromHand {
                tamer: 99,
                hand_indices: vec![0],
            }],
        );
        assert_eq!(g.players[0].hand, vec!["T-A".to_string()]);
        assert!(evs.is_empty());
    }

    // ── A1/A2/A10 (ST23,): face-down under-Tamer storage ────────────

    static ST23_TAMER: CardDef = CardDef {
        number: "T-STAMER",
        name: "Storemon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        ..CardDef::EMPTY
    };
    // A Tamer whose `When::UnderTamerTrashed` reactor would draw 1 — the canary for both
    // "fires as pending on the cost trash" and "does NOT fire on the §4-7-8 leave-dump".
    static ST23_LISTENER: CardDef = CardDef {
        number: "T-SLISTEN",
        name: "Listenmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        effects: &[Effect::new(
            When::UnderTamerTrashed,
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
    static ST23_OPTION: CardDef = CardDef {
        number: "T-SOPT",
        name: "Storable Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        ..CardDef::EMPTY
    };
    static ST23_TOKEN: CardDef = CardDef {
        number: "T-STOK",
        name: "Stored Token",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        token: true,
        ..CardDef::EMPTY
    };

    fn st23_registry() -> Registry {
        Registry::new(vec![&ST23_TAMER, &ST23_LISTENER, &ST23_OPTION, &ST23_TOKEN])
    }

    // A1 ordering (§4-4-2): each placement lands at the BOTTOM of the pile (`Vec` tail =
    // newest), so placing A then B and trashing "the bottom" yields B.
    #[test]
    fn stored_facedown_push_pop_is_bottom_newest() {
        let reg = st23_registry();
        let mut g = Game::new();
        g.players[0].battle.push(bare_inst(5, &["T-STAMER"]));
        g.players[0].hand = vec!["T-A".into(), "T-B".into()];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        for _ in 0..2 {
            sim.apply_op(
                crate::OpData::PlaceUnderTamerFacedownFromHand {
                    tamer: 5,
                    hand_idx: 0,
                },
                None,
                0,
                0,
            )
            .expect("no pause");
        }
        sim.apply_op(
            crate::OpData::TrashUnderTamerFacedownBottom { tamer: 5 },
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert!(g.players[0].hand.is_empty());
        assert_eq!(
            g.players[0].battle[0].stored_facedown(),
            vec!["T-A".to_string()],
            "B (placed later = the bottom) was trashed; A remains"
        );
        assert_eq!(g.players[0].trash, vec!["T-B".to_string()]);
    }

    // A1 no-op edges: every bad input leaves the game untouched (zero-panic policy).
    #[test]
    fn under_tamer_storage_ops_noop_edges() {
        let reg = st23_registry();
        let mut g = Game::new();
        g.players[0].battle.push(bare_inst(5, &["T-STAMER"]));
        g.players[0].battle.push(bare_inst(6, &["T-SOPT"])); // an Option — NOT a Tamer
        g.players[0].battle.push(bare_inst(7, &["T-STAMER"])); // a second Tamer
        g.players[0].battle.push(bare_inst(8, &["T-SOPT"])); // a second Option
        g.players[0].hand = vec!["T-A".into()];
        g.ensure_card_ids();
        let snapshot = serde_json::to_string(&g).expect("serialize");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        for op in [
            // unknown tamer iid
            crate::OpData::PlaceUnderTamerFacedownFromHand {
                tamer: 99,
                hand_idx: 0,
            },
            // out-of-range hand index
            crate::OpData::PlaceUnderTamerFacedownFromHand {
                tamer: 5,
                hand_idx: 9,
            },
            // non-Tamer storage target
            crate::OpData::PlaceUnderTamerFacedownFromHand {
                tamer: 6,
                hand_idx: 0,
            },
            // empty deck
            crate::OpData::PlaceUnderTamerFacedownFromDeckTop { tamer: 5 },
            // unknown tamer
            crate::OpData::PlaceUnderTamerFacedownFromDeckTop { tamer: 99 },
            // self-storage
            crate::OpData::MoveThisBattleCardUnderTamerFacedown { iid: 5, tamer: 5 },
            // non-Option source (a Tamer, valid Tamer destination)
            crate::OpData::MoveThisBattleCardUnderTamerFacedown { iid: 7, tamer: 5 },
            // non-Tamer destination (valid Option source)
            crate::OpData::MoveThisBattleCardUnderTamerFacedown { iid: 6, tamer: 8 },
            // empty store
            crate::OpData::TrashUnderTamerFacedownBottom { tamer: 5 },
            // unknown tamer
            crate::OpData::TrashUnderTamerFacedownBottom { tamer: 99 },
        ] {
            sim.apply_op(op, None, 0, 0).expect("no pause");
        }
        assert!(sim.take_events().is_empty(), "no-ops log nothing");
        drop(sim);
        assert_eq!(snapshot, serde_json::to_string(&g).expect("serialize"));
        assert!(g.pending.is_empty(), "no trigger from a no-op");
    }

    // Hidden-info: the placement fact's publicity follows the SOURCE — hand and deck-top
    // are private (CardRef::hidden), a battle-area source and the reveal route are named.
    #[test]
    fn stored_facedown_event_publicity_follows_source() {
        let reg = st23_registry();
        let mut g = Game::new();
        g.players[0].battle.push(bare_inst(5, &["T-STAMER"]));
        g.players[0].battle.push(bare_inst(6, &["T-SOPT"]));
        g.players[0].hand = vec!["T-HAND".into()];
        g.players[0].deck = vec!["T-REVEAL".into(), "T-DECK".into()]; // tail = top
        let evs = events_of(
            &mut g,
            &reg,
            vec![
                crate::OpData::PlaceUnderTamerFacedownFromHand {
                    tamer: 5,
                    hand_idx: 0,
                },
                crate::OpData::PlaceUnderTamerFacedownFromDeckTop { tamer: 5 },
                crate::OpData::MoveThisBattleCardUnderTamerFacedown { iid: 6, tamer: 5 },
                crate::OpData::BeginReveal { player: 0, n: 1 },
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![crate::RevealRouteData::Under {
                        host: 5,
                        offsets: vec![DeckOffset(0)],
                        face_down: true,
                        tamer_only: true,
                    }],
                    rest: RevealRemainder::DeckBottom,
                },
            ],
        );
        let added: Vec<Option<String>> = evs
            .iter()
            .filter_map(|e| match e {
                ClientEvent::DigivolutionAdded { host, card, .. } => {
                    assert_eq!(host.iid, Some(5), "host is the Tamer");
                    Some(card.card.clone())
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            added,
            vec![
                None,                         // hand source: hidden
                None,                         // deck-top source: hidden
                Some("T-SOPT".to_string()),   // battle source: public -> named
                Some("T-REVEAL".to_string()), // revealed: public -> named
            ],
            "publicity follows the source: {evs:?}"
        );
        assert_eq!(
            g.players[0].battle[0].stored_facedown(),
            vec![
                "T-HAND".to_string(),
                "T-DECK".to_string(),
                "T-SOPT".to_string(),
                "T-REVEAL".to_string(),
            ]
        );
        assert!(
            g.players[0].battle.len() == 1,
            "the battle-area Option instance left the field"
        );
        // Trash-out: entering the public trash ends the secrecy — a NAMED StackTrashed.
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::TrashUnderTamerFacedownBottom { tamer: 5 }],
        );
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::StackTrashed { card, cards, .. }
                    if card.iid == Some(5) && cards == &vec!["T-REVEAL".to_string()]
            )),
            "trash-out is named: {evs:?}"
        );
    }

    // §4-7-8: a leaving Tamer dumps its stored pile to the owner's trash — on DELETE and on
    // BOUNCE alike — named (a public `Moved`), token-aware (§4-21: the token reaches no
    // zone and is not named), and WITHOUT `Event::UnderTamerTrashed` (the Tamer is gone;
    // the listener def proves it would have enqueued had the event been emitted).
    #[test]
    fn tamer_leave_dumps_stored_facedown_without_trigger() {
        for bounce in [false, true] {
            let reg = st23_registry();
            let mut g = Game::new();
            let mut tamer = bare_inst(5, &["T-SLISTEN"]);
            tamer.set_stored_facedown(vec!["T-A".into(), "T-STOK".into(), "T-B".into()]);
            g.players[0].battle.push(tamer);
            let op = if bounce {
                crate::OpData::ReturnToHand { iid: 5 }
            } else {
                crate::OpData::Delete { iid: 5 }
            };
            let evs = events_of(&mut g, &reg, vec![op]);
            assert!(
                g.players[0].battle.is_empty(),
                "the Tamer left (bounce={bounce})"
            );
            // The stored dump precedes the top's own §4-7-8 routing (delete -> trash;
            // bounce -> hand). The token reaches neither.
            // The pile leaves bottom first (§4-7-8), the Tamer last; the token never reaches
            // the trash.
            let expected_trash: Vec<String> = if bounce {
                vec!["T-B".into(), "T-A".into()]
            } else {
                vec!["T-B".into(), "T-A".into(), "T-SLISTEN".into()]
            };
            assert_eq!(
                g.players[0].trash, expected_trash,
                "stored cards trashed; the token left the game (bounce={bounce})"
            );
            if bounce {
                assert_eq!(g.players[0].hand, vec!["T-SLISTEN".to_string()]);
            }
            // The stored cards are slots of the Tamer's own pile (§4-7-8): they leave with the
            // Tamer's own leave, no separate dump.
            assert!(
                !evs.iter().any(|e| matches!(
                    e,
                    ClientEvent::Moved {
                        from: Zone::BattleArea,
                        to: Zone::Trash,
                        ..
                    }
                )),
                "no separate dump of the stored cards: {evs:?}"
            );
            assert!(
                !g.pending
                    .iter()
                    .any(|pe| matches!(pe.event, crate::LiveEvent::UnderTamerTrashed { .. })),
                "the leave-dump must NOT fire UnderTamerTrashed (bounce={bounce})"
            );
        }
    }

    // A2: the cost trash enqueues the Tamer's own reactor as PENDING (§15-8-3 — never
    // resolved synchronously), and a listener on ANOTHER Tamer does NOT fire (the event is
    // a self-trigger; `subject` = the trashed-from Tamer).
    #[test]
    fn under_tamer_trashed_reactor_is_pending_and_subject_scoped() {
        let reg = st23_registry();
        let mut g = Game::new();
        let mut payer = bare_inst(5, &["T-SLISTEN"]);
        payer.set_stored_facedown(vec!["T-A".into()]);
        g.players[0].battle.push(payer);
        g.players[0].battle.push(bare_inst(6, &["T-SLISTEN"])); // another listener Tamer
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::TrashUnderTamerFacedownBottom { tamer: 5 },
            Some(crate::sim::EffectSource::effect(
                "T-SLISTEN",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(
            g.pending.len(),
            1,
            "exactly the payer's own reactor enqueued"
        );
        assert_eq!(
            g.pending[0].iid,
            Some(5),
            "subject-scoped to the paying Tamer"
        );
        assert_eq!(
            g.pending[0]
                .event
                .tamer_stored_trashes()
                .collect::<Vec<_>>(),
            vec![(5, 0)]
        );
    }

    // A10 routing: hand offsets, under-Tamer offsets, and the rest (deck bottom, revealed
    // order) — plus the deterministic overlap tiebreak (to-hand wins).
    #[test]
    fn reveal_top_n_routes_to_under_tamer() {
        let reg = st23_registry();
        let mut g = Game::new();
        g.players[0].battle.push(bare_inst(5, &["T-STAMER"]));
        // deck bottom->top: A, B, C, D — reveal 4 -> [D, C, B, A] (offset 0 = D).
        g.players[0].deck = vec!["T-A".into(), "T-B".into(), "T-C".into(), "T-D".into()];
        let answers = [Answer::Indices(vec![0, 1])];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        sim.apply_sequence(
            vec![
                crate::OpData::BeginReveal { player: 0, n: 4 },
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![
                        crate::RevealRouteData::Hand(vec![DeckOffset(1)]),
                        crate::RevealRouteData::Under {
                            host: 5,
                            offsets: vec![DeckOffset(0), DeckOffset(2)],
                            face_down: true,
                            tamer_only: true,
                        },
                    ],
                    rest: RevealRemainder::DeckBottom,
                },
            ],
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(g.players[0].hand, vec!["T-C".to_string()]);
        assert_eq!(
            g.players[0].battle[0].stored_facedown(),
            vec!["T-D".to_string(), "T-B".to_string()],
            "routed face down in revealed top->bottom order"
        );
        assert_eq!(
            g.players[0].deck,
            vec!["T-A".to_string()],
            "the rest to the bottom"
        );

        // Overlap: an offset in BOTH lists goes to the HAND (deterministic tiebreak).
        let mut g = Game::new();
        g.players[0].battle.push(bare_inst(5, &["T-STAMER"]));
        g.players[0].deck = vec!["T-X".into()];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![
                crate::OpData::BeginReveal { player: 0, n: 1 },
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![
                        crate::RevealRouteData::Hand(vec![DeckOffset(0)]),
                        crate::RevealRouteData::Under {
                            host: 5,
                            offsets: vec![DeckOffset(0)],
                            face_down: true,
                            tamer_only: true,
                        },
                    ],
                    rest: RevealRemainder::DeckBottom,
                },
            ],
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(g.players[0].hand, vec!["T-X".to_string()], "to-hand wins");
        assert!(g.players[0].battle[0].stored_facedown().is_empty());

        // Fail-closed: an unknown / non-Tamer route target downgrades to "the rest".
        let mut g = Game::new();
        g.players[0].deck = vec!["T-Y".into()];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![
                crate::OpData::BeginReveal { player: 0, n: 1 },
                crate::OpData::RouteRevealed {
                    batch: RevealBatch::new(0),
                    routes: vec![crate::RevealRouteData::Under {
                        host: 99,
                        offsets: vec![DeckOffset(0)],
                        face_down: true,
                        tamer_only: true,
                    }],
                    rest: RevealRemainder::DeckBottom,
                },
            ],
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(
            g.players[0].deck,
            vec!["T-Y".to_string()],
            "vanished route target -> deck bottom, never dropped"
        );
    }

    // Old instance fields remain additive.
    #[test]
    fn pre_st23_serialized_forms_still_load() {
        let mut j = serde_json::to_value(bare_inst(1, &["T-A"])).expect("serialize");
        if let Some(obj) = j.as_object_mut() {
            obj.remove("stored_facedown");
            obj.remove("facedown_digivolution");
        }
        let inst: Instance = serde_json::from_value(j).expect("pre-A1/pre-N3 instance must load");
        assert!(inst.stored_facedown().is_empty());
        assert!(inst.facedown_digivolution().is_empty());
    }

    // `Op::ReturnDigivolutionCardToHand` removes the BOTTOM under-card of a 2+ stack
    // to the owner's hand, named in a Moved fact; the top stays. Revert the bottom-removal guard
    // (or the op) and the hand doesn't gain the card.
    #[test]
    fn return_digivolution_card_to_hand_takes_under_card() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        // stack[0] = bottom under-card, stack[1] = top.
        g.players[0]
            .battle
            .push(bare_inst(1, &["T-UNDER", "T-TOP"]));
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::ReturnDigivolutionCardToHand {
                card: crate::SelectedUnderCardData::test_selected(1, 0),
                to_deck_bottom: false,
            }],
        );
        assert_eq!(
            g.players[0].hand,
            vec!["T-UNDER".to_string()],
            "under → hand"
        );
        assert_eq!(
            g.players[0].battle[0].stack(),
            vec!["T-TOP".to_string()],
            "top stays"
        );
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::Moved { from: Zone::BattleArea, to: Zone::Hand, cards, .. }
                    if cards == &vec![Some("T-UNDER".to_string())]
            )),
            "named Moved fact (public under-card): {evs:?}"
        );
        // The top index / a single-card stack are no-ops (no underflow, nothing taken).
        let mut g2 = Game::new();
        g2.players[0].battle.push(bare_inst(2, &["T-TOP"]));
        events_of(
            &mut g2,
            &reg,
            vec![crate::OpData::ReturnDigivolutionCardToHand {
                card: crate::SelectedUnderCardData::test_selected(2, 0),
                to_deck_bottom: false,
            }],
        );
        assert!(g2.players[0].hand.is_empty(), "single-card stack: no-op");
        assert_eq!(g2.players[0].battle[0].stack().len(), 1);
    }

    #[test]
    fn moved_card_receipts_do_not_disclose_facedown_sources() {
        let registry = Registry::new(vec![]);
        for hidden in [false, true] {
            for destination in [
                CardDestination::Hand,
                CardDestination::Security { bottom: false },
                CardDestination::Security { bottom: true },
            ] {
                let mut game = Game::new();
                let host = if hidden {
                    bare_inst(1, &["T-TOP"]).with_facedown_digivolution(vec!["T-UNDER".into()])
                } else {
                    bare_inst(1, &["T-UNDER", "T-TOP"])
                };
                game.players[0].battle.push(host);
                let mut sim = Sim::new(&mut game, &registry, &[]);
                let operation = || match destination {
                    CardDestination::Security { bottom } => {
                        let card = crate::SelectedUnderCardData::test_selected(1, 0);
                        crate::OpData::Simultaneous(
                            crate::SimultaneousData::PlaceDigivolutionCardsOnSecurity {
                                order: PlacementOrder::Choose,
                                host: card.host(),
                                cards: vec![card],
                                bottom,
                            },
                        )
                    }
                    _ => crate::OpData::ReturnDigivolutionCardToHand {
                        card: crate::SelectedUnderCardData::test_selected(1, 0),
                        to_deck_bottom: false,
                    },
                };
                let applied = sim
                    .apply_sequence(vec![operation()], None, 0, 0)
                    .expect("move has no choice");
                assert_eq!(applied.destination(0), Some(destination));
                assert_eq!(
                    applied.moved_card(0).map(String::as_str),
                    if hidden { None } else { Some("T-UNDER") }
                );
                assert_eq!(
                    if destination == CardDestination::Hand {
                        sim.game.players[0].hand.len()
                    } else {
                        sim.game.players[0].security.len()
                    },
                    1
                );
                let failed = sim
                    .apply_sequence(vec![operation()], None, 0, 0)
                    .expect("top is not a source");
                assert!(!failed.took_effect(0));
                assert!(failed.moved_card(0).is_none());
            }
        }
    }
}
