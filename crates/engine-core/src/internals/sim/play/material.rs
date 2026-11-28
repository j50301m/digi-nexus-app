//! Material plays own preparation, payment, and entry.

use super::*;
use crate::sim::xros_link::{MaterialPlayMode, XrosCardSource};

pub(in crate::internals::sim) struct PreparedMaterialPlay {
    entry: DeclaredEntry,
    source: zone_exit::ReservedPlayCard,
    preparation: PlayPreparation,
    materials: Vec<CardInstance>,
    amount: Option<i32>,
}

impl PreparedMaterialPlay {
    #[cfg(test)]
    pub(in crate::internals::sim) fn material_count(&self) -> usize {
        self.materials.len()
    }
}

impl Sim<'_> {
    /// The source and declared copies stay operation-local across Would replay.
    pub(in crate::internals::sim) fn prepare_material_play(
        &mut self,
        player: Pid,
        source: XrosCardSource,
        declared: &[XrosMaterial],
        by_effect: bool,
        select: impl FnOnce(
            &mut Self,
            &CardId,
            &PlayPreparation,
            &[XrosMaterial],
        )
            -> Result<Option<(Vec<XrosMaterial>, MaterialPlayMode)>, NeedDecision>,
        generation: u32,
    ) -> Result<Option<PreparedMaterialPlay>, NeedDecision> {
        let (zone, index) = match source {
            XrosCardSource::Hand(index) => (ZoneId::Hand(player), index),
            XrosCardSource::Trash(index) => (ZoneId::Trash(player), index),
        };
        let from = match source {
            XrosCardSource::Hand(_) => PlayedFrom::Hand,
            XrosCardSource::Trash(_) => PlayedFrom::Trash,
        };
        let origin = if by_effect {
            PlayOrigin::effect(Some(from))
        } else {
            PlayOrigin::normal(from)
        };
        let mut tracked = Vec::new();
        let mut material_handles = Vec::new();
        let result = self.with_payment_preparation(
            player,
            |sim| {
                let mut slots = Vec::new();
                for &material in declared {
                    let Some(slot) =
                        sim.read_op_query(|reader| reader.material_slot(player, material))?
                    else {
                        sim.refuse(None, FailReason::NotEligible);
                        return Ok(None);
                    };
                    if slot == (zone, index)
                        || slots.contains(&slot)
                        || zone_exit::zone_len(sim.game, slot.0).is_none_or(|len| slot.1 >= len)
                    {
                        sim.refuse(None, FailReason::NotEligible);
                        return Ok(None);
                    }
                    slots.push(slot);
                }
                // The submitted Hand choice is not disclosed until material placement.
                for (material, (zone, index)) in declared.iter().zip(slots) {
                    sim.probe_read_card(zone, index)?;
                    let Some(handle) = sim
                        .decisions
                        .information
                        .track_private(sim.game, zone, index, player)
                    else {
                        return Ok(None);
                    };
                    tracked.push((*material, handle));
                }
                sim.disclose_cards(zone, &[index], Recipients::Public)?;
                let Some(source) = sim.reserve_effect_play_card(player, zone, index) else {
                    return Ok(None);
                };
                let entry = origin.declare(player, source.card.clone());
                let preparation =
                    match sim.prepare_play(player, entry.card(), entry.from(), generation) {
                        Ok(preparation) => preparation,
                        Err(question) => {
                            sim.return_interrupted_effect_play(source);
                            return Err(question);
                        }
                    };
                let selected = (|| {
                    let mut fresh = Vec::new();
                    for &(material, handle) in &tracked {
                        let Some((zone, index)) = sim.decisions.information.tracked_slot(handle)
                        else {
                            return Ok(None);
                        };
                        let material = match (material, zone) {
                            (XrosMaterial::Hand(_), ZoneId::Hand(owner)) if owner == player => {
                                XrosMaterial::Hand(index)
                            }
                            (XrosMaterial::Trash(_), ZoneId::Trash(owner)) if owner == player => {
                                XrosMaterial::Trash(index)
                            }
                            (
                                XrosMaterial::UnderTamer(host, _),
                                ZoneId::Under(iid, UnderPile::Stack),
                            ) if host == iid => XrosMaterial::UnderTamer(iid, index),
                            (m @ (XrosMaterial::Battle(_) | XrosMaterial::Wildcard(_)), _)
                                if sim.read_query(|reader| reader.material_slot(player, m))?
                                    == Some((zone, index)) =>
                            {
                                m
                            }
                            _ => return Ok(None),
                        };
                        fresh.push(material);
                    }
                    select(sim, &source.card, &preparation, &fresh)
                })();
                match selected {
                    Ok(Some((materials, reduction))) => {
                        let selected = match sim.prepare_xros_materials(
                            &[(player, materials.clone())],
                            &mut material_handles,
                            generation,
                        ) {
                            Ok(selected) => selected,
                            Err(question) => {
                                sim.game
                                    .pending_play_under_cards
                                    .extend(preparation.under_cards);
                                sim.return_interrupted_effect_play(source);
                                return Err(question);
                            }
                        };
                        // Material placement is synchronous; leave reactions are already complete.
                        let before = sim.probe_reads_active().then(|| {
                            (
                                sim.game.clone(),
                                sim.decisions.information.clone(),
                                sim.events.len(),
                                sim.refusals.len(),
                                sim.notes.len(),
                                sim.loop_births.clone(),
                                sim.loop_execution.checkpoint(),
                            )
                        });
                        let placement = sim
                            .take_xros_materials(selected, 1, generation)
                            .map(|mut groups| groups.pop().unwrap_or_default());
                        let (placed, placed_count) = match placement {
                            Ok(placed) => placed,
                            Err(question) => {
                                if let Some((
                                    game,
                                    information,
                                    events,
                                    refusals,
                                    notes,
                                    births,
                                    execution,
                                )) = before
                                {
                                    *sim.game = game;
                                    sim.loop_births = births;
                                    sim.loop_execution.rollback(execution);
                                    sim.decisions.information = information;
                                    sim.events.truncate(events);
                                    sim.refusals.truncate(refusals);
                                    sim.notes.truncate(notes);
                                    if let Some(probe) = &mut sim.probe {
                                        probe.hidden_rollback_frame = None;
                                    }
                                }
                                sim.game
                                    .pending_play_under_cards
                                    .extend(preparation.under_cards);
                                sim.return_interrupted_effect_play(source);
                                return Err(question);
                            }
                        };
                        // §7-2-3 / §7-3-3: material exits precede fresh pricing and payment.
                        let amount = sim.read_query(|reader| {
                            let from = match zone {
                                ZoneId::Trash(_) => Zone::Trash,
                                _ => Zone::Hand,
                            };
                            let block = if by_effect {
                                reader.effect_play_block(player, &source.card, from)
                            } else {
                                None
                            };
                            let allowed = !reader.cant_play_digimon_under_dp(player, &source.card)
                                && block.is_none();
                            (
                                allowed,
                                reader.special_play_cost(
                                    player,
                                    &source.card,
                                    Payment::FULL,
                                    preparation.reduction.saturating_add(
                                        reduction.amount(placed_count, materials.len()),
                                    ),
                                ),
                                block,
                            )
                        });
                        let (allowed, amount, block) = match amount {
                            Ok(amount) => amount,
                            Err(question) => {
                                if let Some((
                                    game,
                                    information,
                                    events,
                                    refusals,
                                    notes,
                                    births,
                                    execution,
                                )) = before
                                {
                                    *sim.game = game;
                                    sim.loop_births = births;
                                    sim.loop_execution.rollback(execution);
                                    sim.decisions.information = information;
                                    sim.events.truncate(events);
                                    sim.refusals.truncate(refusals);
                                    sim.notes.truncate(notes);
                                    if let Some(probe) = &mut sim.probe {
                                        probe.hidden_rollback_frame = None;
                                    }
                                } else {
                                    sim.game.pending_play_under_cards.extend(placed);
                                }
                                sim.game
                                    .pending_play_under_cards
                                    .extend(preparation.under_cards);
                                sim.return_interrupted_effect_play(source);
                                return Err(question);
                            }
                        };
                        if let Some(block) = block {
                            sim.note_blocked_processing(block);
                        }
                        if !allowed
                            || amount.is_some_and(|cost| !sim.preparation_can_pay(player, cost))
                        {
                            sim.return_failed_effect_play(source);
                            sim.trash_or_remove_stack(player, placed);
                            sim.trash_or_remove_stack(player, preparation.under_cards);
                            return Ok(None);
                        }
                        let mut preparation = preparation;
                        preparation.xros_material_count = match reduction {
                            MaterialPlayMode::DigiXros(_) if placed_count > 0 => Some(placed_count),
                            _ => None,
                        };
                        Ok(Some(PreparedMaterialPlay {
                            entry,
                            source,
                            preparation,
                            materials: placed,
                            amount,
                        }))
                    }
                    Ok(_) => {
                        sim.return_failed_effect_play(source);
                        sim.trash_or_remove_stack(player, preparation.under_cards);
                        Ok(None)
                    }
                    Err(question) => {
                        sim.return_interrupted_effect_play(source);
                        sim.game
                            .pending_play_under_cards
                            .extend(preparation.under_cards);
                        Err(question)
                    }
                }
            },
            |prepared| prepared.amount,
        );
        for (_, handle) in tracked {
            self.decisions.information.release_tracked(handle);
        }
        for handle in material_handles {
            self.decisions.information.release_tracked(handle);
        }
        result
    }

    pub(in crate::internals::sim) fn enter_prepared_material_play(
        &mut self,
        prepared: PreparedMaterialPlay,
        generation: u32,
    ) -> Result<Option<Iid>, NeedDecision> {
        let PreparedMaterialPlay {
            entry,
            source,
            mut preparation,
            materials: placed,
            amount,
        } = prepared;
        let player = entry.player();
        let held = self.probe_reads_active().then(|| {
            let mut held = preparation.under_cards.clone();
            held.extend(placed.iter().cloned());
            held
        });
        let result = self.atomic_step(|sim| {
            if let Some(cost) = amount {
                sim.pay_cost(player, cost)?;
            }
            preparation.under_cards.extend(placed);
            let entered =
                sim.enter_play_batch(vec![entry.ready(preparation, true, false)], generation)?;
            Ok(entered.first().copied())
        });
        if result.is_err() {
            if let Some(held) = held {
                self.game.pending_play_under_cards.extend(held);
            }
            self.return_interrupted_effect_play(source);
        }
        result
    }
}
