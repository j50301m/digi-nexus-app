//! Fixed deck-trash members, immediate reactions, and actual arrivals.
use super::*;
use crate::{DeckTrashBatch, DeckTrashCard, DeckTrashDestination};

impl Sim<'_> {
    pub(super) fn op_trash_top_deck(
        &mut self,
        player: Pid,
        n: u8,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let Some(deck) = self.game.players.get(player).map(|p| &p.deck) else {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::counted(CountSubject::Cards, 0, false));
        };
        // Synthetic contract, not an official deck-replacement ruling: freeze members,
        // never refill a prevented or departed position from the remaining deck.
        let mut batch = DeckTrashBatch {
            player,
            cards: deck
                .iter()
                .rev()
                .take(usize::from(n))
                .enumerate()
                .map(|(position, card)| DeckTrashCard {
                    reference: card.identity,
                    position,
                })
                .collect(),
        };
        let by = source
            .map(|s| self.capture_effect_event(s, controller))
            .transpose()?;
        let root = self.begin_immediate_cause();
        let result = (|| {
            let prevented = if batch.cards.is_empty() {
                0
            } else {
                self.poll_deck_trash(
                    &mut batch,
                    by.clone(),
                    source.is_some_and(|s| s.overwrite_processing),
                    generation,
                )?
            };
            if self.game.result.is_some() {
                return Ok(OpReport::counted(CountSubject::Cards, 0, false));
            }
            self.atomic_step(|sim| {
                let mut trashed = Vec::new();
                for member in &batch.cards {
                    let Some(index) = sim.deck_trash_position(player, *member) else {
                        continue;
                    };
                    if sim
                        .disclose_cards(ZoneId::Deck(player), &[index], Recipients::Public)
                        .is_err()
                    {
                        break;
                    }
                    if let Some(card) = sim.remove_card(ZoneId::Deck(player), index) {
                        let number = card.number().clone();
                        sim.insert_card(ZoneId::Trash(player), usize::MAX, card);
                        trashed.push((
                            number,
                            sim.game.players[player].trash.len().saturating_sub(1),
                        ));
                    }
                }
                if !trashed.is_empty() {
                    sim.events.push(ClientEvent::Moved {
                        player,
                        from: Zone::DeckTop,
                        to: Zone::Trash,
                        cards: trashed.iter().map(|(card, _)| Some(card.clone())).collect(),
                        from_iid: None,
                    });
                    sim.enqueue_deck_trashed_triggers(player, &trashed, by, generation)?;
                }
                let complete = trashed.len() == usize::from(n);
                if !complete {
                    sim.refuse(
                        None,
                        if prevented > 0 {
                            FailReason::Prevented
                        } else {
                            FailReason::Gone
                        },
                    );
                }
                Ok(OpReport::counted(
                    CountSubject::Cards,
                    trashed.len(),
                    complete,
                ))
            })
        })();
        self.finish_immediate_cause(root);
        result
    }

    fn deck_trash_position(&self, player: Pid, member: DeckTrashCard) -> Option<usize> {
        self.game
            .players
            .get(player)?
            .deck
            .iter()
            .position(|card| card.identity == member.reference)
    }

    fn poll_deck_trash(
        &mut self,
        batch: &mut DeckTrashBatch,
        by: Option<EventEffect>,
        overwrite: bool,
        generation: u32,
    ) -> Result<usize, NeedDecision> {
        let event = Event::WouldTrashDeck {
            batch: batch.clone(),
            by: by.clone(),
        };
        // Q7196: newly entering sources missed this event; only conditions are rechecked.
        let mut programs =
            self.read_query(|r| r.collect_responders(&event, Category::Immediate))?;
        let mut declined = [false; 2];
        let mut prevented = 0;
        loop {
            if self.game.result.is_some() {
                break;
            }
            batch
                .cards
                .retain(|card| self.deck_trash_position(batch.player, *card).is_some());
            // §18-2-4 excludes another overwrite, not ordinary immediate reactions.
            programs.retain(|responder| {
                let key = triggers::pending_key(
                    &responder.clone().into_pending(event.clone()),
                    self.registry,
                );
                !self
                    .immediate_window
                    .as_ref()
                    .is_some_and(|window| window.deck_fired.contains(&key))
                    && self
                        .resolve(&responder.source, responder.effect_idx)
                        .is_some_and(|effect| {
                            effect.when == When::BeforeDeckTrash
                                || (!overwrite && !batch.cards.is_empty())
                        })
            });
            let event = Event::WouldTrashDeck {
                batch: batch.clone(),
                by: by.clone(),
            };
            let Some((index, gate)) = self.next_immediate(
                programs.iter().map(|r| (r, &event)),
                &mut declined,
                &triggers::IMMEDIATE_REACTIONS,
            )?
            else {
                break;
            };
            let responder = programs.remove(index);
            let key = triggers::pending_key(
                &responder.clone().into_pending(event.clone()),
                self.registry,
            );
            if let Some(window) = &mut self.immediate_window {
                window.deck_fired.push(key);
            }
            prevented +=
                self.run_deck_trash_responder(&responder, event, gate, batch, generation)?;
        }
        Ok(prevented)
    }

    fn run_deck_trash_responder(
        &mut self,
        responder: &Responder,
        event: Event,
        gate: Option<bool>,
        batch: &mut DeckTrashBatch,
        generation: u32,
    ) -> Result<usize, NeedDecision> {
        let Some(effect) = self.resolve(&responder.source, responder.effect_idx) else {
            return Ok(0);
        };
        let site = if let Some(iid) = responder.iid {
            RunSite::board_responder(
                effect,
                iid,
                responder.source.clone(),
                self.top_face(iid),
                responder.controller,
                event,
            )
        } else {
            RunSite::new(
                effect,
                None,
                Some(responder.source.clone()),
                responder.controller,
                event,
            )
        };
        let source = responder
            .effect_source(effect, self.board(self.game.turn), self.registry)
            .acting_as(site.self_iid, None);
        let result = self.apply_in_run(&site, |sim| {
            let (outcome, _) = sim.run_activated_at(
                &site,
                gate,
                Activation::Responder {
                    source: &responder.source,
                    index: responder.effect_idx,
                    origin: responder.origin.clone(),
                },
                source,
            )?;
            let (outcome, _) = sim.resolve_body(outcome, &site, |sim, ops| {
                sim.apply_sequence(ops, Some(source), responder.controller, generation)
            })?;
            if effect.when == When::BeforeDeckTrash {
                return Ok(0);
            }
            let Some(crate::PendingReplacement {
                cost_sequence,
                replace: Replace::DeckTrash { cards, destination },
            }) = outcome.accept(sim, ReplacementWindow::DeckTrash)
            else {
                return Ok(0);
            };
            if !sim.pay_prevent_cost(cost_sequence, source, responder.controller, generation)? {
                return Ok(0);
            }
            // Only this batch's still-live, unreplaced members may be consumed.
            let selected: Vec<_> = batch
                .cards
                .iter()
                .copied()
                .filter(|card| {
                    cards.contains(card) && sim.deck_trash_position(batch.player, *card).is_some()
                })
                .collect();
            let cause =
                PlacementCause::Effect(sim.capture_effect_event(source, responder.controller)?);
            sim.apply_with_placements(cause, generation, |sim| {
                sim.atomic_step(|sim| {
                    let mut moved = 0;
                    for member in &selected {
                        if destination == DeckTrashDestination::Hand {
                            let Some(index) = sim.deck_trash_position(batch.player, *member) else {
                                continue;
                            };
                            sim.disclose_cards(
                                ZoneId::Deck(batch.player),
                                &[index],
                                Recipients::Private(batch.player),
                            )?;
                            if let Some((card, known)) =
                                sim.take_known_card(ZoneId::Deck(batch.player), index)
                            {
                                sim.insert_known_card(
                                    ZoneId::Hand(batch.player),
                                    usize::MAX,
                                    card,
                                    known,
                                );
                                moved += 1;
                            }
                        }
                    }
                    if moved > 0 {
                        sim.events.push(ClientEvent::Moved {
                            player: batch.player,
                            from: Zone::DeckTop,
                            to: Zone::Hand,
                            cards: vec![None; moved],
                            from_iid: None,
                        });
                        sim.enqueue_card_added_to_hand_triggers(batch.player, moved, generation)?;
                    }
                    Ok(())
                })
            })?;
            batch.cards.retain(|card| !selected.contains(card));
            Ok(selected.len())
        });
        self.finish_site(&site, result)
    }
}
