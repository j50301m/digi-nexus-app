pub(in crate::internals) use entry::PlayArrival;
pub use entry::{CardPlay, CardPlayData, CardPlayFacts, CardPlayFactsData};
mod batch;
mod effect_entry;
pub(super) mod entry;
mod material;
use entry::{DeclaredEntry, PlayOrigin};
pub(super) mod payable;

use super::*;

// Select once from printed provenance. Proof checkpoints retain the same program
// that actual dispatch uses, including ordinary callbacks that prevent certification.
#[derive(Clone)]
struct PlayResponder {
    responder: Responder,
    effect: Option<&'static Effect>,
    stage: Option<&'static UnderTamerStage>,
    event: Event,
    member: Option<usize>,
}

#[derive(Clone, Copy, Default, serde::Serialize)]
struct PlayWindow {
    reduction: i32,
    under_tamer: usize,
    trash: usize,
}

pub(super) struct PlayPreparation {
    pub(super) reduction: i32,
    pub(super) under_tamer: usize,
    pub(super) trash: usize,
    pub(super) under_cards: Vec<CardInstance>,
    pub(super) xros_material_count: Option<usize>,
}

struct PreparedEffectPlay {
    entry: DeclaredEntry,
    preparation: PlayPreparation,
    amount: Option<i32>,
}

struct PreparedHandPlay {
    entry: DeclaredEntry,
    source: zone_exit::ReservedPlayCard,
    preparation: PlayPreparation,
    amount: Option<i32>,
}

use crate::decision::prompt::catalog::engine_sim_play::PLAY_REACTIONS;

use crate::decision::prompt::catalog::engine_sim_play::ARTS_DIGIVOLVE_PICK;

impl<'a> Sim<'a> {
    /// Record provenance only for an executed refusal; candidate filtering stays read-only.
    pub(super) fn effect_play_is_blocked(
        &mut self,
        player: Pid,
        card: &str,
        from: Zone,
    ) -> Result<bool, NeedDecision> {
        if self.probe.is_none() {
            return self.read_query(|r| r.cant_effect_play_card(player, card, from));
        }
        let block = self.read_query(|r| r.effect_play_block(player, card, from))?;
        let blocked = block.is_some();
        if let Some(block) = block {
            self.note_blocked_processing(block);
        }
        Ok(blocked)
    }

    /// §4-2-2 / §7-1-3 / §8-1-3 / §9-1-9: `player` pays `cost` memory — the marker
    /// moves toward the OPPONENT'S side by `cost`. Memory is tracked from p0's view
    /// (`+` = p0's side), so p0 paying moves it negative and p1 paying moves it
    /// positive. Callers must establish affordability before paying: crossing zero
    /// is allowed, exceeding the opponent's 10 is not. The turn ends after resolution
    /// when memory remains on the opponent's side (§6-1-4).
    pub(super) fn pay_cost(&mut self, player: Pid, cost: i32) -> Result<(), NeedDecision> {
        let before = self.game.memory;
        self.game.memory =
            crate::state::clamp_memory(self.game.memory + if player == 0 { -cost } else { cost });
        // Log the most common memory swing (paying to play/digivolve) so the resolution
        // feed reflects it — `pay_cost` mutates memory directly, not via `Op::GainMemory`.
        if self.game.memory != before {
            self.events.push(ClientEvent::MemoryChanged {
                to: self.game.memory,
            });
        }
        self.refresh_persistent_order()
    }

    /// M4 (BT9-103 Kongou): whether `player` is currently barred from EFFECT-DRIVEN
    /// security ADDS (the turn-level [`Game::no_effect_security_adds_for`] lock holds their pid).
    /// Consulted at every effect-driven security-add choke (`source.is_some()`); a §13 check /
    /// shuffle (`source == None`) is never locked. The structural twin of
    /// [`Self::cant_play_digimon_by_effect`]'s turn-flag half.
    pub(super) fn cant_add_security_by_effect(&self, player: Pid) -> bool {
        self.game.no_effect_security_adds_for == Some(player)
    }

    /// §4-20: optionally replace the used Option's trash with a free digivolution.
    pub(super) fn try_arts_digivolve(
        &mut self,
        player: Pid,
        card: &CardInstance,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some(def) = self.registry.get(card) else {
            return Ok(false);
        };
        // Candidate sources: the player's field Digimon whose top card satisfies a line.
        let sources: Vec<Iid> = self.read_query(|reader| {
            reader.game.players[player]
                .battle
                .iter()
                .filter(|inst| {
                    // The printed line reads the source's current colours and name.
                    reader
                        .board
                        .live_top(reader.registry, inst.iid)
                        .is_some_and(|f| {
                            def.digivolve
                                .iter()
                                .any(|req| digivolve_line_ok_for(req, &f, SourceMatch::AsIs))
                        })
                })
                .map(|i| i.iid)
                .collect()
        })?;
        // §18-2-2: declining keeps the normal Option trash.
        let Some(src) = self.choose_optional_labeled(
            player,
            sources,
            PickIntent::ArtsDigivolve,
            None,
            card,
            &ARTS_DIGIVOLVE_PICK,
        )?
        else {
            return Ok(false);
        };
        if self.find_instance(src).is_none() {
            return Ok(false);
        }
        // §4-20 is a rule digivolution even when the Option was used by an effect.
        self.do_digivolve_stack(player, card.clone(), src, false, false, false, generation)
    }

    pub(crate) fn hand_play_prefix_payable(
        game: &Game,
        registry: &Registry,
        player: Pid,
        idx: usize,
        answers: &[Answer],
    ) -> bool {
        Reader::new(game, registry).can_play_from_hand(player, idx)
            && matches!(
                payable::hand_play(game, registry, player, idx, answers),
                payable::Payability::Payable | payable::Payability::Unknown
            )
    }

    pub(super) fn play_from_hand(&mut self, player: Pid, idx: usize) -> Result<(), NeedDecision> {
        // §6-5: only the turn player acts, only in the Main phase. An illegal request
        // is a no-op (a real UI never offers it).
        if self.probe_reads_active() && player == self.game.turn && self.game.phase == Phase::Main {
            self.probe_read_card(ZoneId::Hand(player), idx)?;
        }
        if !self.read_query(|r| r.can_play_from_hand(player, idx))? {
            // (A3d BT14-017): a play was actually submitted and refused. Gated on the lock
            // being the reason — `can_play_from_hand` says no for plenty of other reasons.
            #[cfg(test)]
            if let Some(card) = self.game.players[player].hand.get(idx).cloned()
                && self.read_query(|r| r.cant_play_digimon_under_dp(player, &card))?
            {
                let card_dp = self.registry.get(&card).and_then(|d| d.dp.raw());
                crate::state::note_rule_lock(self.game, self.registry, |lock, holder| {
                    holder != player
                        && matches!(lock, RuleLock::OpponentCantPlayDigimonUnderDp { dp }
                                if card_dp.is_some_and(|v| v <= *dp))
                });
            }
            return Ok(());
        }
        if self.probe.is_none()
            && !Self::hand_play_prefix_payable(self.game, self.registry, player, idx, &[])
        {
            return Ok(());
        }
        let Some(prepared) = self.prepare_hand_play(player, idx, 0)? else {
            return Ok(());
        };
        let PreparedHandPlay {
            source,
            preparation,
            amount: paid,
            entry,
        } = prepared;
        if paid.is_some_and(|amount| amount > 10 + crate::memory_from(&*self.game, player)) {
            // §7-1-2-3: keep actual Would processing, but neither pay nor enter.
            self.return_failed_hand_play(player, source);
            // §7-2-2-11: materials already placed under a failed play are trashed.
            self.trash_or_remove_stack(player, preparation.under_cards);
            return Ok(());
        }
        #[cfg(test)]
        let card = source.card;
        #[cfg(test)]
        let reduction = preparation.reduction;
        #[cfg(test)]
        let printed = self.read_query(|r| r.play_cost_of(&card))?;
        #[cfg(test)]
        let reduction_denied = self
            .registry
            .get(&card)
            .is_some_and(|d| !d.play_cost_mods.is_empty())
            && self.read_query(|r| r.play_cost_reduction_suppressed())?;
        if let Some(paid) = paid {
            self.pay_cost(player, paid)?;
        }
        #[cfg(test)]
        if printed.map(|p| (p - reduction).max(0)) != paid {
            crate::trace::record_field("play_cost_mods", &card);
        }
        #[cfg(test)]
        if reduction_denied {
            crate::state::note_rule_lock(self.game, self.registry, |lock, _holder| {
                matches!(lock, RuleLock::PlayCostReduction)
            });
        }
        self.enter_play_batch(vec![entry.ready(preparation, true, false)], 0)?;
        Ok(())
    }

    /// Shared declaration preparation ends before payment, entry and OnPlay processing.
    fn prepare_hand_play(
        &mut self,
        player: Pid,
        idx: usize,
        generation: u32,
    ) -> Result<Option<PreparedHandPlay>, NeedDecision> {
        self.with_payment_preparation(
            player,
            |sim| sim.prepare_hand_play_inner(player, idx, generation),
            |prepared| prepared.amount,
        )
    }

    fn prepare_hand_play_inner(
        &mut self,
        player: Pid,
        idx: usize,
        generation: u32,
    ) -> Result<Option<PreparedHandPlay>, NeedDecision> {
        self.disclose_cards(ZoneId::Hand(player), &[idx], Recipients::Public)?;
        let Some(source) = self.reserve_hand_play(player, idx) else {
            return Ok(None);
        };
        let entry = PlayOrigin::normal(PlayedFrom::Hand).declare(player, source.card.clone());
        let preparation = self.prepare_play(player, entry.card(), entry.from(), generation)?;
        if self.game.result.is_some() {
            self.return_failed_hand_play(player, source);
            self.game
                .pending_play_under_cards
                .extend(preparation.under_cards);
            return Ok(None);
        }
        // Would costs can change both the price's board condition and reduction locks.
        let cost = self.read_query(|r| r.effective_play_cost(player, &source.card))?;
        let amount = cost.map(|cost| (cost - preparation.reduction).max(0));
        Ok(Some(PreparedHandPlay {
            entry,
            source,
            preparation,
            amount,
        }))
    }

    pub(super) fn prepare_play(
        &mut self,
        player: Pid,
        card: &CardInstance,
        from_zone: Option<PlayedFrom>,
        generation: u32,
    ) -> Result<PlayPreparation, NeedDecision> {
        // Each nested play owns its staged cards. Restore the enclosing preparation even
        // when a decision pauses this draft; replay will rebuild this play's local result.
        let parent_cards = std::mem::take(&mut self.game.pending_play_under_cards);
        let result = self.poll_play_window(player, card, from_zone, generation);
        let under_cards = std::mem::replace(&mut self.game.pending_play_under_cards, parent_cards);
        match result {
            Ok(window) => Ok(PlayPreparation {
                reduction: window.reduction,
                under_tamer: window.under_tamer,
                trash: window.trash,
                under_cards,
                xros_material_count: None,
            }),
            Err(decision) => {
                // Keep detached materials in the paused draft. Resume replays the preparation
                // from its committed base, so these are not consumed a second time.
                self.game.pending_play_under_cards.extend(under_cards);
                Err(decision)
            }
        }
    }

    pub(super) fn prepared_play_stack(
        &mut self,
        iid: Iid,
        card: CardInstance,
        mut under_cards: Vec<CardInstance>,
    ) -> Vec<CardInstance> {
        for under in &under_cards {
            self.events.push(ClientEvent::DigivolutionAdded {
                from: None,
                host: CardRef {
                    iid: Some(iid),
                    card: Some(card.number().clone()),
                },
                card: CardRef::named(under.number().clone()),
            });
        }
        under_cards.push(card);
        under_cards
    }

    fn play_responder(
        &self,
        responder: Responder,
        event: Event,
        member: Option<usize>,
    ) -> PlayResponder {
        let effect = self.resolve(&responder.source, responder.effect_idx);
        let stage = effect.and_then(Effect::under_tamer_stage);
        PlayResponder {
            responder,
            effect,
            stage,
            event,
            member,
        }
    }

    /// Resolve the play's immediate responders before payment. Costs and ordinary processing
    /// still execute under a reduction lock; only a successfully paid reduction is clamped.
    /// Each eligible responder runs once, with its printed source retained across continuations.
    #[cfg(test)]
    pub(super) fn poll_would_be_played(
        &mut self,
        player: Pid,
        card: &CardInstance,
        generation: u32,
    ) -> Result<i32, NeedDecision> {
        self.poll_play_window(player, card, Some(PlayedFrom::Hand), generation)
            .map(|window| window.reduction)
    }

    fn poll_play_window(
        &mut self,
        player: Pid,
        card: &CardInstance,
        from_zone: Option<PlayedFrom>,
        generation: u32,
    ) -> Result<PlayWindow, NeedDecision> {
        let event = Event::WouldBePlayed {
            members: vec![PlayDeclaration {
                from_zone,
                player,
                card: card.number().clone(),
            }],
        };
        // Field responders and the declared card share one immediate window.
        let mut responders =
            self.read_query(|reader| reader.collect_responders(&event, Category::Immediate))?;
        responders.extend(self.would_be_played_on_card_responders(card, player));
        let responders: Vec<_> = responders
            .into_iter()
            .map(|r| self.play_responder(r, event.clone(), Some(0)))
            .collect();
        self.poll_play_responders(
            player,
            card,
            &responders,
            0,
            PlayWindow::default(),
            [false; 2],
            generation,
        )
    }

    // Both real preparation and proof suffixes use this exact responder loop. A proof
    // retains the original list even when earlier responders change the battlefield.
    #[allow(clippy::too_many_arguments)]
    fn poll_play_responders(
        &mut self,
        player: Pid,
        card: &CardId,
        responders: &[PlayResponder],
        start: usize,
        window: PlayWindow,
        declined: [bool; 2],
        generation: u32,
    ) -> Result<PlayWindow, NeedDecision> {
        let (windows, _) = self.poll_play_programs(
            responders.iter().skip(start).cloned().collect(),
            vec![window],
            Some((player, card)),
            declined,
            generation,
        )?;
        Ok(windows.into_iter().next().unwrap_or_default())
    }

    fn poll_play_programs(
        &mut self,
        mut remaining: Vec<PlayResponder>,
        mut windows: Vec<PlayWindow>,
        proof: Option<(Pid, &CardId)>,
        mut declined: [bool; 2],
        generation: u32,
    ) -> Result<(Vec<PlayWindow>, Vec<Vec<CardInstance>>), NeedDecision> {
        let mut materials = vec![Vec::new(); windows.len()];
        let root = self.begin_immediate_cause();
        let result = (|| {
            while !remaining.is_empty() {
                if let Some((player, card)) = proof
                    && let Some(window) = windows.first().copied()
                    && let Some(stop) = self
                        .payment_boundary(player, card, &remaining, 0, window, declined, generation)
                {
                    return Err(stop);
                }
                let Some((position, gate)) = self.next_immediate(
                    remaining.iter().map(|p| (&p.responder, &p.event)),
                    &mut declined,
                    &PLAY_REACTIONS,
                )?
                else {
                    break;
                };
                let program = remaining.remove(position);
                let r = &program.responder;
                let Some(eff) = program.effect else {
                    continue;
                };
                let site = RunSite::new(
                    eff,
                    r.iid,
                    Some(r.source.clone()),
                    r.controller,
                    program.event.clone(),
                );
                let source = r
                    .effect_source(eff, self.board(self.game.turn), self.registry)
                    .acting_as(site.self_iid, None);
                let result = self.apply_in_run(&site, |sim| {
                    let (outcome, activated) = sim.run_activated_at(
                        &site,
                        gate,
                        Activation::Responder {
                            source: &r.source,
                            index: r.effect_idx,
                            origin: r.origin.clone(),
                        },
                        source,
                    )?;
                    let (outcome, chain) = sim.resolve_body(outcome, &site, |sim, ops| {
                        sim.apply_sequence(ops, Some(source), r.controller, generation)
                    })?;
                    let before_declaration = (outcome
                        .costless_replacement(ReplacementWindow::PlayCost)
                        && !activated
                        && sim.probe_reads_active())
                    .then(|| {
                        (
                            sim.game.clone(),
                            sim.events.len(),
                            sim.loop_births.clone(),
                            sim.loop_execution.checkpoint(),
                        )
                    });
                    if let Some(crate::PendingReplacement {
                        cost_sequence: cost,
                        replace,
                    }) = outcome.accept(sim, ReplacementWindow::PlayCost)
                    {
                        // Only a play-cost reduction is meaningful in this window; a mis-scoped
                        // leave replacement is skipped without paying its cost or burning its OPT.
                        let (targets, n, under_tamer, trash) = match &replace {
                            Replace::ReducePlayCost(n) => {
                                (program.member.into_iter().collect::<Vec<_>>(), *n, 0, 0)
                            }
                            Replace::PermitDigiXros {
                                members,
                                reduction,
                                under_tamer,
                                trash,
                            } => {
                                let targets = if let Some(index) = program.member {
                                    members.contains(&0).then_some(index).into_iter().collect()
                                } else {
                                    members.clone()
                                };
                                (targets, *reduction, *under_tamer, *trash)
                            }
                            _ => return Ok(()),
                        };
                        // A reducer with no "by X" cost emits no op, so the coverage trace would report
                        // this card's whole effect as never executed. The accepted replacement IS its
                        // board result — record it as one.
                        #[cfg(test)]
                        crate::trace::record(
                            "RPL",
                            Some(&format!("{}#{}", r.source, r.effect_idx)),
                            &replace,
                        );
                        // Accepting the reduction IS the declaration, so the use and the line go
                        // through the one rule — a §15-7-2 unmet line below then always has an
                        // activation line above it. Named before the cost's facts land.

                        // §15-7-2 / §16-10: pay the "by X" cost now; once paid the reduction is
                        // mandatory. Then keep polling — overlapping instances all apply.
                        // §15-7-2: the entire cost must succeed.
                        let had_cost = !cost.is_empty();
                        let Some(applied) =
                            sim.apply_replacement_cost(cost, source, r.controller, generation)?
                        else {
                            return Ok(());
                        };
                        if !applied.cost_paid() {
                            // §15-7-2: a reduction whose cost was not executed is not granted — say so,
                            // or the full cost that follows reads as if the card never answered.
                            let (actor, _) = sim.prevent_src(r.iid, &r.source, eff.active_at);
                            sim.say_processing_condition_unmet(actor, r.controller);
                            return Ok(());
                        }
                        // Read locks after the cost: it may have removed their source.
                        let suppressed = if n > 0 {
                            match sim.read_query(|r| r.play_cost_reduction_block()) {
                                Ok(block) => block,
                                Err(question) => {
                                    if let Some((game, events, births, execution)) =
                                        before_declaration
                                    {
                                        *sim.game = game;
                                        sim.loop_births = births;
                                        sim.loop_execution.rollback(execution);
                                        sim.events.truncate(events);
                                    }
                                    return Err(question);
                                }
                            }
                        } else {
                            None
                        };
                        if suppressed.is_some() && under_tamer == 0 && trash == 0 {
                            sim.note_suppressed_replacement(
                                &site,
                                chain,
                                had_cost,
                                suppressed.clone(),
                            );
                        }
                        for (index, window) in windows.iter_mut().enumerate() {
                            if targets.contains(&index) {
                                window.under_tamer = window.under_tamer.saturating_add(under_tamer);
                                window.trash = window.trash.saturating_add(trash);
                                if suppressed.is_none() {
                                    window.reduction = window.reduction.saturating_add(n.max(0));
                                }
                            }
                        }
                    }
                    Ok(())
                });
                self.finish_site(&site, result)?;
                if proof.is_none()
                    && let Some(index) = program.member
                    && let Some(target) = materials.get_mut(index)
                {
                    target.extend(std::mem::take(&mut self.game.pending_play_under_cards));
                }
            }
            Ok(())
        })();
        self.finish_immediate_cause(root);
        if let Err(question) = result {
            self.game
                .pending_play_under_cards
                .extend(materials.into_iter().flatten());
            return Err(question);
        }
        Ok((windows, materials))
    }

    /// M7 (BT5-085 Armageddemon): `When::WouldBePlayed` immediates printed on the
    /// CARD BEING PLAYED itself (the card text "when this card would be played from your hand …").
    /// The off-field mirror of N1 pool-3 (`would_digivolve_on_card_responders`): `iid: None`, so the
    /// poll loop's `find_instance` skip is bypassed, the `run` reads `card` as its source, and the
    /// §15-14-1 allowance belongs to this copy’s rules identity. Gated on `ActiveAt::Hand` (the played card is in the
    /// hand) so only a hand-box `When::WouldBePlayed` fires here. BT5-085's run returns
    /// `Outcome::Prevent { cost_sequence: [Op::Delete(a chosen [Diaboromon])], replace: ReducePlayCost(12) }`.
    fn would_be_played_on_card_responders(
        &self,
        card: &CardInstance,
        player: Pid,
    ) -> Vec<Responder> {
        let mut out = Vec::new();
        if let Some(def) = self.registry.get(card) {
            for (idx, eff) in def.effects.iter().enumerate() {
                if eff.when == When::WouldBePlayed && eff.active_at == ActiveAt::Hand {
                    out.push(Responder {
                        display_grant: None,
                        origin: Some(EffectOrigin::Card(card.identity)),
                        iid: None,
                        source: card.number().clone(),
                        effect_idx: idx,
                        controller: player,
                        owned: false,
                        granter: None,
                        granted_source: None,
                        anchor: None,
                    });
                }
            }
        }
        out
    }

    /// G6 (BT12-102 Great Maelstrom) §9-1 would-USE poll: `player` is about to USE `card`
    /// as an Option — the §9-1 mirror of [`Self::poll_play_window`]. TWO responder pools,
    /// concatenated and run through the one loop (the M6-BT4 + M7-BT5 `WouldBePlayed` shape):
    /// * B2 (BT25-049 Armalizamon / BT25-090 Tomoro Tenma): battle-area
    ///   `When::WouldBeUsed` immediates (Top / Inherited / installed, via the standard broadcast
    ///   sweep) — each `run` scopes own-side (`player == controller`) and gates on the used
    ///   `card`'s def (the [Glowing Dawn] trait), with its own §15-14-1 allowance.
    /// * the used card's own off-field boxes, with explicit hand-only effects gated by origin.
    ///
    /// Each may pay its `Outcome::Prevent::cost` ("by placing 1 …" / "by trashing the bottom
    /// face-down card …") and contribute [`Replace::ReduceUseCost`]. Returns the summed reduction
    /// (§16-10: overlapping responders stack), floored-at-0 at the use site. A2 (Solarmon): while
    /// play-cost reduction is suppressed the window never opens (an option use cost reduction is a
    /// cost reduction). The common Option opens an empty poll (cheap `is_empty`).
    pub(super) fn poll_would_be_used(
        &mut self,
        player: Pid,
        card: &CardInstance,
        zone: CardZone,
        generation: u32,
    ) -> Result<i32, NeedDecision> {
        let root = self.begin_immediate_cause();
        let result = (|| {
            let event = Event::WouldBeUsed {
                player,
                card: card.number().clone(),
            };
            let mut responders =
                self.read_query(|reader| reader.collect_responders(&event, Category::Immediate))?;
            responders.extend(self.would_be_used_on_card_responders(card, player, zone));
            if responders.is_empty() {
                return Ok(0);
            }
            let mut reduction: i32 = 0;
            let mut declined = [false; 2];
            while let Some((position, gate)) = self.next_immediate(
                responders.iter().map(|r| (r, &event)),
                &mut declined,
                &triggers::IMMEDIATE_REACTIONS,
            )? {
                let r = responders.remove(position);
                // An earlier responder's cost ops may have removed this one from the field
                // (`find_field_instance`: battle OR breeding, matching the `WouldBePlayed` poll).
                if r.iid
                    .is_some_and(|id| self.find_field_instance(id).is_none())
                {
                    continue;
                }
                let Some(eff) = self.resolve(&r.source, r.effect_idx) else {
                    continue;
                };
                // §15-14-1: skip an already-spent (at-cap) box — field-keyed for a board responder,
                // `(None, card, idx)` for the used card's own off-field box.
                if self.at_cap(&r.source, r.effect_idx, eff, r.origin.clone()) {
                    continue;
                }
                // An off-field (`iid: None`) self-card responder names its own card as the display
                // source; an on-field one takes its source from the acting instance's face.
                let off_field = r.iid.is_none().then(|| r.source.clone());
                let site = RunSite::new(eff, r.iid, off_field, r.controller, event.clone())
                    .with_program(r.source.clone());
                let source = r
                    .effect_source(eff, self.board(self.game.turn), self.registry)
                    .acting_as(site.self_iid, None);
                let result = self.apply_in_run(&site, |sim| {
                    let (outcome, _) = sim.run_activated_at(
                        &site,
                        gate,
                        Activation::Responder {
                            source: &r.source,
                            index: r.effect_idx,
                            origin: r.origin.clone(),
                        },
                        source,
                    )?;
                    let (outcome, _chain) = sim.resolve_body(outcome, &site, |sim, ops| {
                        sim.apply_sequence(ops, Some(source), r.controller, generation)
                    })?;
                    if let Some(crate::PendingReplacement {
                        cost_sequence: cost,
                        replace,
                    }) = outcome.accept(sim, ReplacementWindow::UseCost)
                    {
                        // Only a use-cost reduction is meaningful here; a mis-scoped replacement is skipped
                        // without paying its cost or burning its OPT.
                        let Replace::ReduceUseCost(n) = replace else {
                            return Ok(());
                        };
                        // See the play-cost reducer above: an accepted reduction with an empty cost is a
                        // board change that produces no op, and would read as an effect that never ran.
                        #[cfg(test)]
                        crate::trace::record(
                            "RPL",
                            Some(&format!("{}#{}", r.source, r.effect_idx)),
                            &Replace::ReduceUseCost(n),
                        );
                        // See the play-cost reducer above: accepting the reduction is the declaration,
                        // so the use and the line go through the one rule and the §15-7-2 pair holds.

                        // §15-7-2 / §16-10: pay the "by X" cost now; once paid the reduction is mandatory.
                        // (§15-7-2): reduce only when the cost went through in full.
                        let Some(applied) =
                            sim.apply_replacement_cost(cost, source, r.controller, generation)?
                        else {
                            return Ok(());
                        };
                        if !applied.cost_paid() {
                            // §15-7-2: a reduction whose cost was not executed is not granted — say so,
                            // or the full cost that follows reads as if the card never answered.
                            let (actor, _) = sim.prevent_src(r.iid, &r.source, eff.active_at);
                            sim.say_processing_condition_unmet(actor, r.controller);
                            return Ok(());
                        }
                        reduction = reduction.saturating_add(n.max(0));
                    }
                    Ok(())
                });
                self.finish_site(&site, result)?;
            }
            Ok(reduction)
        })();
        self.finish_immediate_cause(root);
        result
    }

    /// Self-card windows are separate from field responders; only explicit hand effects require Hand.
    fn would_be_used_on_card_responders(
        &self,
        card: &CardInstance,
        player: Pid,
        zone: CardZone,
    ) -> Vec<Responder> {
        let mut out = Vec::new();
        if let Some(def) = self.registry.get(card) {
            for (idx, eff) in def.effects.iter().enumerate() {
                if eff.when == When::WouldBeUsed
                    && (eff.active_at == ActiveAt::IncomingOptionUse
                        || (zone == CardZone::Hand && eff.active_at == ActiveAt::Hand))
                {
                    out.push(Responder {
                        display_grant: None,
                        origin: Some(EffectOrigin::Card(card.identity)),
                        iid: None,
                        source: card.number().clone(),
                        effect_idx: idx,
                        controller: player,
                        owned: false,
                        granter: None,
                        granted_source: None,
                        anchor: None,
                    });
                }
            }
        }
        out
    }

    /// M7 (BT9-029/042/054): activate the `[Hand][Main]` effect of `player`'s hand card
    /// `hand_idx` (a `When::Main` + `ActiveAt::Hand` effect). Unlike [`Self::activate_main`] the
    /// source is the HAND card (no field instance), so it runs OFF-FIELD (`self_iid == None`) with
    /// the activating `hand_idx` threaded into the [`Ctx`] so the `run` can place THE activating
    /// card. §15-14-1 allowance belongs to this hand copy’s rules identity. No-op if illegal.
    pub(super) fn activate_hand_main(
        &mut self,
        player: Pid,
        hand_idx: usize,
    ) -> Result<(), NeedDecision> {
        if !self.read_op_query(|reader| reader.can_activate_hand_main(player, hand_idx))? {
            return Ok(());
        }
        let Some(card) = self
            .game
            .players
            .get(player)
            .and_then(|p| p.hand.get(hand_idx).cloned())
        else {
            return Ok(());
        };
        let available = self
            .read_op_query(|r| r.off_field_main_boxes(&card, player, ActiveAt::Hand, hand_idx))?;
        let chosen = if available.len() <= 1 {
            0
        } else {
            let labels = available
                .iter()
                .map(|(idx, _)| self.invoked_effect_label(&card, *idx))
                .collect();
            self.ask_mode_prompts(player, labels, &card, &effect_box::ACTIVATE_BOX_PICK)?
        };
        if let Some((idx, eff)) = available.into_iter().nth(chosen) {
            // Run OFF-FIELD with the activating hand index threaded in. `Event::MainActivated { iid: None }`
            // is a placeholder timing (a Main activation carries no event); the run reads `When` for
            // its display timing (as `activate_main` does). The `[Hand][Main]` placement ops re-read
            // the hand by index, so a pause/replay (which unwinds the draft) re-applies cleanly.
            let site = RunSite::new(
                eff,
                None,
                Some(card.number().clone()),
                player,
                Event::MainActivated { iid: None },
            )
            .at_hand(hand_idx, card.identity);
            let (outcome, _) = self.run_activated_at(
                &site,
                None,
                Activation::OffFieldMain {
                    source: &card,
                    index: idx,
                    origin: EffectOrigin::Card(card.identity),
                },
                EffectSource::effect(&card, BoxIdx::Effect(idx)).acting_as(site.self_iid, None),
            )?;
            self.resolve_and_apply(outcome, &site, |sim, ops| {
                sim.apply_effect_ops(ops, &card, BoxIdx::Effect(idx), site.self_iid, player, 0)
            })?;
        }
        Ok(())
    }

    /// M13 (BT24-076; retro BT20-096) Q5653: activate the `{Trash}[Main]` effect of
    /// `player`'s trash card `trash_idx` (a `When::Main` + `ActiveAt::Trash` effect). The
    /// trash-zone mirror of [`Self::activate_hand_main`], with an exact source reference through
    /// each continuation. Uses belong to this card's current rules lifetime.
    pub(super) fn activate_trash_main(
        &mut self,
        player: Pid,
        trash_idx: usize,
    ) -> Result<(), NeedDecision> {
        if !self.read_op_query(|reader| reader.can_activate_trash_main(player, trash_idx))? {
            return Ok(());
        }
        let Some(card) = self
            .game
            .players
            .get(player)
            .and_then(|p| p.trash.get(trash_idx).cloned())
        else {
            return Ok(());
        };
        let available = self
            .read_op_query(|r| r.off_field_main_boxes(&card, player, ActiveAt::Trash, trash_idx))?;
        let chosen = if available.len() <= 1 {
            0
        } else {
            let labels = available
                .iter()
                .map(|(idx, _)| self.invoked_effect_label(&card, *idx))
                .collect();
            self.ask_mode_prompts(player, labels, &card, &effect_box::ACTIVATE_BOX_PICK)?
        };
        if let Some((idx, eff)) = available.into_iter().nth(chosen) {
            // Run OFF-FIELD. `Event::MainActivated { iid: None }` is a placeholder timing (a Main activation
            // carries no event); the run reads `When` for its display timing (as `activate_main`
            // does). The `{Trash}` ops re-locate the card by id, so a pause/replay (which unwinds
            // the draft) re-applies cleanly.
            let site = RunSite::new(
                eff,
                None,
                Some(card.number().clone()),
                player,
                Event::MainActivated { iid: None },
            )
            .at_trash(player, trash_idx, card.identity);
            let (outcome, _) = self.run_activated_at(
                &site,
                None,
                Activation::OffFieldMain {
                    source: &card,
                    index: idx,
                    origin: EffectOrigin::Card(card.identity),
                },
                EffectSource::effect(&card, BoxIdx::Effect(idx)).acting_as(site.self_iid, None),
            )?;
            self.resolve_and_apply(outcome, &site, |sim, ops| {
                sim.apply_effect_ops(ops, &card, BoxIdx::Effect(idx), site.self_iid, player, 0)
            })?;
        }
        Ok(())
    }

    pub(super) fn activate_main(&mut self, iid: Iid) -> Result<(), NeedDecision> {
        // §6-5/§15-8-4: a `[Main]` activation is the turn player's Main-phase action on a
        // top card that declares a `[Main]` effect (no-op otherwise).
        if !self.read_op_query(|reader| reader.can_activate_main(iid))? {
            return Ok(());
        }
        // M2: resolve battle OR breeding (＜Training＞ / Negamon `{Breeding}[Main]`).
        let Some((p, zone, ix)) = self.find_field_instance(iid) else {
            return Ok(());
        };
        let available = self.read_op_query(|r| r.main_boxes(p, zone, ix))?;
        let chosen = if available.len() <= 1 {
            0
        } else {
            let labels = available
                .iter()
                .map(|source| self.invoked_effect_label(&source.source, source.effect_idx))
                .collect();
            self.ask_mode_prompts(
                p,
                labels,
                &self.top_face(iid).unwrap_or_default(),
                &effect_box::ACTIVATE_BOX_PICK,
            )?
        };
        if let Some(source) = available.into_iter().nth(chosen) {
            self.run_effect(&source.into_pending(Event::MainActivated { iid: Some(iid) }))?;
        }
        Ok(())
    }
}

impl Reader<'_> {
    pub(super) fn effect_play_block(
        &self,
        player: Pid,
        card: &str,
        from: Zone,
    ) -> Option<BlockedProcessing> {
        if !self.cant_effect_play_card(player, card, from) {
            return None;
        }
        let source = self
            .registry
            .get(card)
            .filter(|d| d.card_type == CardType::Digimon)
            .and_then(|d| {
                self.blocking_rule_source(|lock, holder| {
                    *lock == RuleLock::NoEffectDigimonPlays
                        || (holder != player
                            && matches!(lock, RuleLock::OpponentCantPlayDigimonUnderDp { dp }
                        if d.dp.raw().is_some_and(|value| value <= *dp)))
                })
            });
        Some(BlockedProcessing {
            action: BlockedAction::EffectPlay,
            source,
        })
    }

    /// §6-5/§7-1: whether `player` may play hand card `idx` now — turn player, Main
    /// phase, index in range and no play prohibition. Payment feasibility is checked by
    /// the shared preparation runner, independently of this eligibility predicate.
    pub(crate) fn can_play_from_hand(&self, player: Pid, idx: usize) -> bool {
        if player != self.game.turn || self.game.phase != Phase::Main {
            return false;
        }
        // §7-1: only Digimon and Tamer cards are PLAYED to the field. An Option card is
        // USED (`UseOption`, §9-1), never played — listing `PlayFromHand` for it would put
        // a junk, effect-less instance on the board. A DigiEgg is hatched from the egg
        // deck, never played from hand.
        let Some(card) = self.game.players.get(player).and_then(|p| p.hand.get(idx)) else {
            return false;
        };
        let Some(d) = self.registry.get(card) else {
            return false;
        };
        if !matches!(d.card_type, CardType::Digimon | CardType::Tamer) {
            return false;
        }
        // §4-6-2: a DUAL card's `card_type` IS Digimon, but the two ways to use one are digivolving
        // with its Digimon information and using its Option information — its own top-left line
        // reads `Can't play to the field.` Offering `PlayFromHand` here put an action on the board
        // that the printed card forbids ([`CardDef::cant_be_played_to_the_field`]); the Option use
        // (`can_use_option`) and the digivolve path are untouched.
        if d.cant_be_played_to_the_field() {
            return false;
        }
        // A3d (BT14-017 Dinorexmon, Q2380): a HARD play-from-hand of a low-DP Digimon is
        // blocked by an opponent's live DP-threshold play-lock (the §7-1 hard-play half — the
        // effect-play half is gated at `cant_effect_play_card`). `legal_actions` never offers
        // it (and `play_from_hand` re-checks via `can_play_from_hand`, so the choke is single-sourced).
        !self.cant_play_digimon_under_dp(player, card)
    }

    /// §15-8-4: whether `iid`'s top card has a `[Main]` effect its controller may activate
    /// now — turn player, Main phase, and the top card declares a `When::Main` /
    /// `ActiveAt::Top` effect **whose `[Once Per Turn]` quota isn't already spent**
    /// (§15-14-1) **and whose `condition` gate reads true** (§15-8-4: an activation whose
    /// requirement can't be met can't be declared — e.g. ＜Digi-Burst N＞ without N
    /// digivolution cards to trash, §16-14). So `legal_actions` never offers an
    /// effect-less, already-used, or condition-failed activation (which `run_effect` /
    /// `run_at` would silently no-op). Shared by `activate_main` and `legal_actions`.
    pub(crate) fn can_activate_main(&self, iid: Iid) -> bool {
        // M2: a `[Main]` may sit on a battle OR a breeding Digimon (＜Training＞ / Negamon
        // `{Breeding}[Main]`); `main_boxes` gates breeding on `main_in_breeding`.
        let Some((p, zone, ix)) = self.find_field_instance(iid) else {
            return false;
        };
        if p != self.game.turn || self.game.phase != Phase::Main {
            return false;
        }
        let inst = match zone {
            FieldZone::Battle => self.game.players[p].battle.get(ix),
            FieldZone::Breeding => self.game.players[p].breeding.get(ix),
        };
        let Some(inst) = inst else {
            return false;
        };
        if inst.stack.last().is_none() {
            return false; // an empty stack has no box to activate
        }
        // A8 §16-17 ＜Delay＞: an Option placed in the battle area can't be activated the turn it
        // entered play (breeding never holds Options, so this gate is battle-only).
        if zone == FieldZone::Battle
            && inst.entered_turn == self.game.turn_count
            && self
                .board
                .live_field_top(self.registry, inst.iid)
                .is_some_and(|c| c.is_option())
        {
            return false;
        }
        // §15-14-1 / B: an exhausted (at-cap) or condition-failed box would run as a
        // no-op — offer the action only if ≥1 box passes both gates. The box list itself comes
        // from the ONE `main_boxes` enumeration shared with `activate_main`.
        !self.main_boxes(p, zone, ix).is_empty()
    }

    /// Main actions and explicit invocations enumerate the same held effects.
    fn main_boxes(&self, p: Pid, zone: FieldZone, ix: usize) -> Vec<Responder> {
        let inst = self.game.players.get(p).and_then(|pl| match zone {
            FieldZone::Battle => pl.battle.get(ix),
            FieldZone::Breeding => pl.breeding.get(ix),
        });
        inst.map_or_else(Vec::new, |inst| {
            self.held_effect_boxes(inst.iid, When::Main)
                .into_iter()
                .filter(|source| {
                    self.registry
                        .get(&source.source)
                        .and_then(|d| d.effects.get(source.effect_idx))
                        .is_some_and(|eff| {
                            self.field_activation_condition_ok(
                                eff,
                                source,
                                Event::MainActivated {
                                    iid: Some(inst.iid),
                                },
                            )
                        })
                })
                .collect()
        })
    }

    /// Only a known-false declaration condition removes an option; private contents stay unknown.
    pub(super) fn field_activation_condition_ok(
        &self,
        eff: &Effect,
        responder: &Responder,
        event: Event,
    ) -> bool {
        let controller = responder.controller;
        let private_reads = crate::state::ProbeReads::new(controller, 0, 0, true);
        let reads = self.board.probe_reads().unwrap_or(&private_reads);
        let ctx = Ctx::new(
            self.game,
            self.registry,
            responder.iid,
            Some(responder.source.clone()),
            controller,
            event,
            eff.when,
            None,
            None,
            None,
            &[],
            0,
        )
        .with_rules_source(Some(responder.effect_source(
            eff,
            self.board.for_viewer(self.game.turn),
            self.registry,
        )))
        .with_probe_reads(Some(reads))
        .with_read_fault(self.board.read_fault());
        // Unknown private contents cannot remove a declaration from the player's choices.
        eff.declaration_available(&ctx) || reads.stopped.get()
    }

    /// M7 (BT9-029/042/054) §15-8-4: whether `player` may activate the `[Hand][Main]`
    /// effect of their hand card `hand_idx` now — turn player, Main phase, the
    /// hand card is a Digimon declaring a `When::Main` + `ActiveAt::Hand` effect whose §15-14-1 OPT
    /// quota for this copy isn't spent and whose `condition` gate reads true. The single
    /// legality source shared by [`Sim::activate_hand_main`] and [`crate::legal_actions`], so a
    /// listed action is never a no-op (the gating mirrors `can_activate_main` for a field `[Main]`).
    pub(crate) fn can_activate_hand_main(&self, player: Pid, hand_idx: usize) -> bool {
        if player != self.game.turn || self.game.phase != Phase::Main {
            return false;
        }
        let Some(card) = self.hand_card(player, hand_idx) else {
            return false;
        };
        self.registry.get(card).is_some_and(|def| {
            // §7-1 / §9-1: only a Digimon/Tamer card is "played"; a `[Hand][Main]` box authored on a
            // Digimon is the M7 surface (an Option is USED via `UseOption`, never hand-Main-activated).
            matches!(def.card_type, CardType::Digimon | CardType::Tamer)
                && !self
                    .off_field_main_boxes(card, player, ActiveAt::Hand, hand_idx)
                    .is_empty()
        })
    }

    /// M13 (BT24-076; retro BT20-096) §15-8-4: whether `player` may activate the
    /// `{Trash}[Main]` effect of their trash card `trash_idx` now — turn player, Main phase, no
    /// pending turn end, the trash card declares a `When::Main` + `ActiveAt::Trash` effect whose
    /// §15-14-1 OPT quota for this copy isn't spent and whose `condition` gate reads
    /// true. NO card-type gate, unlike the hand mirror: an Option's `{Trash}[Main]` is ACTIVATED
    /// (Q5653), never §9-1 "used" (use only happens from the hand — no conflicting surface). The
    /// single legality source shared by [`Sim::activate_trash_main`] and [`crate::legal_actions`].
    pub(crate) fn can_activate_trash_main(&self, player: Pid, trash_idx: usize) -> bool {
        if player != self.game.turn || self.game.phase != Phase::Main {
            return false;
        }
        let Some(card) = self
            .game
            .players
            .get(player)
            .and_then(|p| p.trash.get(trash_idx))
        else {
            return false;
        };
        !self
            .off_field_main_boxes(card, player, ActiveAt::Trash, trash_idx)
            .is_empty()
    }

    fn off_field_main_boxes(
        &self,
        card: &CardInstance,
        player: Pid,
        zone: ActiveAt,
        index: usize,
    ) -> Vec<(usize, &'static Effect)> {
        self.registry.get(card).map_or_else(Vec::new, |def| {
            def.effects
                .iter()
                .enumerate()
                .filter(|(idx, eff)| {
                    eff.when == When::Main
                        && eff.active_at == zone
                        && !self.at_cap(card, *idx, eff, Some(EffectOrigin::Card(card.identity)))
                        && match zone {
                            ActiveAt::Hand => {
                                self.hand_main_condition_ok(eff, *idx, card, player, index)
                            }
                            ActiveAt::Trash => {
                                self.trash_main_condition_ok(eff, *idx, card, player, index)
                            }
                            _ => false,
                        }
                })
                .collect()
        })
    }

    /// The §15-8-4 `condition` gate of one `{Trash}[Main]` effect — the trash twin of
    /// [`Self::hand_main_condition_ok`] (off-field, no activating index: the run self-locates
    /// its copy by card id), so a trash-Main's legality and execution can't disagree.
    fn trash_main_condition_ok(
        &self,
        eff: &Effect,
        effect_index: usize,
        card: &CardId,
        controller: Pid,
        trash_idx: usize,
    ) -> bool {
        let private_reads = crate::state::ProbeReads::new(controller, 0, 0, true);
        let reads = self.board.probe_reads().unwrap_or(&private_reads);
        let ctx = Ctx::new(
            self.game,
            self.registry,
            None,               // off-field: the source is a trash card, no instance
            Some(card.clone()), // display source = the activating card
            controller,
            Event::MainActivated { iid: None }, // placeholder timing (Main carries none)
            eff.when,
            None,
            None,
            None,
            &[],
            0,
        )
        .with_rules_source(Some(
            EffectSource::effect(card, BoxIdx::Effect(effect_index))
                .resolving(eff.when, eff.active_at),
        ))
        .with_probe_reads(Some(reads))
        .with_read_fault(self.board.read_fault())
        .with_deletion_source(Some(crate::state::ZoneAnchor::Trash {
            owner: controller,
            ix: trash_idx,
        }));
        // Unknown private contents cannot remove a declaration from the player's choices.
        eff.declaration_available(&ctx) || reads.stopped.get()
    }

    /// The §15-8-4 `condition` gate of one `[Hand][Main]` effect — the OFF-FIELD twin of
    /// [`Self::field_activation_condition_ok`] (no `self_iid`; the activating `hand_idx` threaded in), so a
    /// hand-Main's legality and execution can't disagree.
    fn hand_main_condition_ok(
        &self,
        eff: &Effect,
        effect_index: usize,
        card: &CardId,
        controller: Pid,
        hand_idx: usize,
    ) -> bool {
        let private_reads = crate::state::ProbeReads::new(controller, 0, 0, true);
        let reads = self.board.probe_reads().unwrap_or(&private_reads);
        let ctx = Ctx::new(
            self.game,
            self.registry,
            None,               // off-field: the source is a hand card, no instance
            Some(card.clone()), // display source = the activating card
            controller,
            Event::MainActivated { iid: None }, // placeholder timing (Main carries none)
            eff.when,
            None,
            None,
            Some(hand_idx),
            &[],
            0,
        )
        .with_rules_source(Some(
            EffectSource::effect(card, BoxIdx::Effect(effect_index))
                .resolving(eff.when, eff.active_at),
        ))
        .with_probe_reads(Some(reads))
        .with_read_fault(self.board.read_fault());
        // Unknown private contents cannot remove a declaration from the player's choices.
        eff.declaration_available(&ctx) || reads.stopped.get()
    }

    /// The play / use cost a card pays from `player`'s hand, by card number. `None` = the card
    /// HAS no play cost — ruling 57 invariant B: that does not make the play illegal (§1-4-4-5
    /// lets a Token be played with no play cost in its card information), it just means there is
    /// no amount to reduce or hand over. NOT a cost of 0.
    fn play_cost_of(&self, card: &str) -> Option<i32> {
        self.registry.get(card).and_then(|d| d.play_cost.raw())
    }

    /// A2 (ST12-03 Solarmon): whether a live [`RuleLock::PlayCostReduction`] source on EITHER
    /// side declares "Players can't reduce play costs". While true, the play-cost reduction
    /// paths (`play_cost_mods` and the §7-2-2-1 DigiXros per-material reduction) are skipped.
    /// The lock binds BOTH players, so the holder is irrelevant here — the rest of the gating
    /// (top card only, turn window) lives in the one `rule_lock_active` scan.
    pub(super) fn play_cost_reduction_suppressed(&self) -> bool {
        self.rule_lock_active(|lock, _holder| matches!(lock, RuleLock::PlayCostReduction))
    }

    pub(super) fn play_cost_reduction_block(&self) -> Option<BlockedProcessing> {
        self.blocking_rule_source(|lock, _| matches!(lock, RuleLock::PlayCostReduction))
            .map(|source| BlockedProcessing {
                action: BlockedAction::PlayCostReduction,
                source: Some(source),
            })
    }

    /// A3d (BT14-017 Dinorexmon): whether `player` is barred from playing the Digimon
    /// `card` right now by a live [`RuleLock::OpponentCantPlayDigimonUnderDp { dp }`] held by their
    /// OPPONENT (`holder != player`) — the §7-1 hard-play gate AND every effect-driven play choke read
    /// this single board scan. Judged on `card`'s BASE/PRINTED DP (Q2382: an entry-boost beyond `dp`
    /// is still blocked, because the printed DP gates it); a non-Digimon card has no `dp` and is never
    /// blocked. The lock's own `[All Turns]` window + the "opponent has ≥1 memory" condition live in
    /// the carrier's `RuleEffect` (consumed by `rule_lock_active`); only the `card_dp <= dp` test
    /// lives here (the predicate sees the lock payload). Returns `false` for an unknown card.
    pub(super) fn cant_play_digimon_under_dp(&self, player: Pid, card: &str) -> bool {
        let Some(card_dp) = self.registry.get(card).and_then(|d| {
            // Only a Digimon's printed DP gates; a Tamer/Option/egg has no DP → never blocked.
            (d.card_type == CardType::Digimon).then_some(d.dp)?.raw()
        }) else {
            return false;
        };
        // M4 (EX3-012 Volcanicdramon, Q6508): the ONE-SHOT effect-set turn flag —
        // `player` is barred if it holds them with a `dp` cap the card's printed DP is ≤ to.
        // Folded into THIS single scan (not a parallel path) so it gates the same hard-play +
        // effect-play + breeding-play chokes as the persistent Dinorexmon aura below.
        if matches!(self.game.cant_play_digimon_under_dp_by_effect, Some((p, dp)) if p == player && card_dp <= dp)
        {
            return true;
        }
        self.rule_lock_active(|lock, holder| {
            holder != player
                && matches!(lock, RuleLock::OpponentCantPlayDigimonUnderDp { dp } if card_dp <= *dp)
        })
    }

    /// The move prohibition reads the moving Digimon's effective DP (§4-17).
    pub(super) fn cant_move_digimon_under_dp(&self, iid: Iid) -> bool {
        let Some((owner, _, _)) = crate::state::find_field_instance(self.game, iid) else {
            return false;
        };
        self.cant_move_digimon_under_dp_by(owner, iid)
    }

    pub(super) fn cant_move_digimon_under_dp_by(&self, executor: Pid, iid: Iid) -> bool {
        let Some(card_dp) = self
            .board
            .live_field_top(self.registry, iid)
            .and_then(|card| card.dp().raw())
        else {
            return false;
        };
        matches!(self.game.cant_move_digimon_under_dp_by_effect, Some((p, dp)) if p == executor && card_dp <= dp)
    }

    /// (BT17-092 Menoa): whether `player`'s newly-played Tamer's own `[On Play]` is
    /// SUPPRESSED — `player`'s OPPONENT holds a live `RuleLock::OpponentTamerOnPlay` ("[All Turns]
    /// while you have [Eosmon], none of your opponent's Tamers' [On Play] activate"). The
    /// `[All Turns]` window + the "[Eosmon] on the holder's field" condition live in the carrier's
    /// `RuleEffect` (consumed inside `rule_lock_active`); only the one-sided "holder is `player`'s
    /// opponent" scope lives here (mirrors [`Self::cant_play_digimon_under_dp`]). Consulted at the
    /// single Tamer-`Event::Played` emit choke — when `true`, the played Tamer's `[On Play]` is not
    /// enqueued (the broadcast `WhenTamerPlayed` is unaffected).
    pub(super) fn opponent_tamer_on_play_suppressed(&self, player: Pid) -> bool {
        self.rule_lock_active(|lock, holder| {
            holder != player && matches!(lock, RuleLock::OpponentTamerOnPlay)
        })
    }

    pub(super) fn effective_play_cost(&self, player: Pid, card: &str) -> Option<i32> {
        let reduction = if self.play_cost_reduction_suppressed() {
            0
        } else {
            self.card_cost_mod_reduction(player, card)
        };
        Some((self.play_cost_of(card)? - reduction).max(0))
    }

    /// Printed modifiers also reduce Option use costs; play-only locks are checked by the caller.
    pub(super) fn card_cost_mod_reduction(&self, player: Pid, card: &str) -> i32 {
        let Some(def) = self.registry.get(card) else {
            return 0;
        };
        if def.play_cost_mods.is_empty() {
            return 0;
        }
        // The card is leaving the hand to be played, so it has no live field instance:
        // `self_iid` is a sentinel the conditions don't read (they ask about the controller's
        // board, e.g. "you have a green Digimon in play").
        let ctx = self.callback_ctx(Iid::MAX, player);
        def.play_cost_mods
            .iter()
            .map(|m| (m.reduction)(&ctx))
            .sum::<i32>()
            .max(0)
    }

    /// B2 §4-22: whether `player` has, on the field, a card satisfying EACH color in
    /// `colors`. "The field" (§3-4-6) is BOTH the battle and the breeding areas, so a
    /// breeding-area Digimon counts too (the color requirement is a use-cost gate, not an
    /// effect referencing/affecting/choosing the card — so §3-4-7's breeding-area
    /// restrictions don't apply). Empty `colors` ⇒ always met. A single multicolor card
    /// can satisfy multiple colors.
    pub(super) fn color_requirement_met(&self, player: Pid, colors: &[Color]) -> bool {
        let Some(pl) = self.game.players.get(player) else {
            return false;
        };
        // NEW-5: a BATTLE-area card satisfies a colour requirement by its EFFECTIVE
        // colours (printed ∪ "also treated as [colour]"), so a treated-as-blue Digimon satisfies a
        // "blue" Use requirement. A BREEDING-area Digi-Egg has no live persistents (§3-4-7 cards
        // can't activate/grant), so its colours are exactly the printed ones — read directly.
        // §4-22: any FIELD card that carries a colour — a Digimon, a Digi-Egg or a Tamer. Two
        // arms, not three: `is_field_digimon` IS §4-3-1's "Digimon card OR Digi-Egg card", so
        // spelling the egg out again would tell the next reader it is not already in there.
        let card_type_ok = |d: &crate::FieldCard<'_>| d.is_digimon() || d.is_tamer();
        colors.iter().all(|&need| {
            let battle_has = pl.battle.iter().any(|inst| {
                self.board
                    .live_top(self.registry, inst.iid)
                    .is_some_and(|c| card_type_ok(&c))
                    && self
                        .board
                        .effective_colors(self.registry, inst.iid)
                        .contains(&need)
            });
            let breeding_has = pl.breeding.iter().any(|inst| {
                self.board
                    .live_field_top(self.registry, inst.iid)
                    .is_some_and(|c| card_type_ok(&c) && c.has_color(need))
            });
            battle_has || breeding_has
        })
    }
}

impl<'a> Sim<'a> {
    /// §4-21: tokens are declared and played together, using the normal Would window.
    pub(super) fn create_tokens(
        &mut self,
        player: Pid,
        token: &str,
        count: u8,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        if player >= self.game.players.len()
            || count == 0
            || self.registry.get(token).is_none_or(|card| !card.token)
        {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::played_many(Vec::new(), false));
        }
        // Q3652: the effect's executor bears the play lock, even on an opponent's token.
        if self.effect_play_is_blocked(controller, token, Zone::BattleArea)? {
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(OpReport::played_many(Vec::new(), false));
        }
        let cards: Vec<_> = (0..count)
            .map(|_| self.game.allocate_generated_card(token.into()))
            .collect();
        for card in &cards {
            self.loop_births.record_token(card, player);
        }
        let entries: Vec<_> = cards
            .iter()
            .map(|card| PlayOrigin::effect(None).declare(player, card.clone()))
            .collect();
        let event = Event::WouldBePlayed {
            members: cards
                .iter()
                .map(|card| PlayDeclaration {
                    player: controller,
                    card: card.number().clone(),
                    from_zone: None,
                })
                .collect(),
        };
        let mut programs: Vec<_> = self
            .read_query(|r| r.collect_responders(&event, Category::Immediate))?
            .into_iter()
            .map(|r| self.play_responder(r, event.clone(), (count == 1).then_some(0)))
            .collect();
        for (index, card) in cards.iter().enumerate() {
            let own = Event::WouldBePlayed {
                members: vec![PlayDeclaration {
                    player: controller,
                    card: card.number().clone(),
                    from_zone: None,
                }],
            };
            programs.extend(
                self.would_be_played_on_card_responders(card, controller)
                    .into_iter()
                    .map(|r| self.play_responder(r, own.clone(), Some(index))),
            );
        }
        let parent = std::mem::take(&mut self.game.pending_play_under_cards);
        let prepared = self.poll_play_programs(
            programs,
            vec![PlayWindow::default(); cards.len()],
            None,
            [false; 2],
            generation,
        );
        let orphaned = std::mem::replace(&mut self.game.pending_play_under_cards, parent);
        let (_, materials) = match prepared {
            Ok(prepared) => prepared,
            Err(question) => {
                self.game.pending_play_under_cards.extend(orphaned);
                return Err(question);
            }
        };
        if self.game.result.is_some() {
            self.game.pending_play_under_cards.extend(orphaned);
            self.game
                .pending_play_under_cards
                .extend(materials.into_iter().flatten());
            return Ok(OpReport::played_many(Vec::new(), false));
        }
        let allowed = self
            .effect_play_is_blocked(controller, token, Zone::BattleArea)
            .map(|blocked| !blocked);
        let allowed = match allowed {
            Ok(allowed) => allowed,
            Err(question) => {
                self.game
                    .pending_play_under_cards
                    .extend(materials.into_iter().flatten());
                return Err(question);
            }
        };
        if !allowed {
            for under in materials {
                self.trash_or_remove_stack(player, under);
            }
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(OpReport::played_many(Vec::new(), false));
        }
        self.atomic_step(|sim| {
            let entries = entries
                .into_iter()
                .zip(materials)
                .map(|(entry, under_cards)| {
                    entry.ready(
                        PlayPreparation {
                            reduction: 0,
                            under_tamer: 0,
                            trash: 0,
                            under_cards,
                            xros_material_count: None,
                        },
                        true,
                        false,
                    )
                })
                .collect();
            let minted = sim.enter_play_batch(entries, generation)?;
            Ok(OpReport::played_many(minted, true))
        })
    }

    /// B5 / `<Fortitude>` (§16-27): play the card at `index` of `player`'s `zone` to the
    /// field by its card type, paying per [`Payment`] (skipped, printed − discount, or a
    /// specified amount). A Digimon/DigiEgg/Tamer becomes a new battle-area instance; an Option is *used*
    /// (its `[Main]` runs then it is trashed). The card leaves its source zone first (§9-1-4 /
    /// §7-1-2-3).
    #[allow(clippy::too_many_arguments)] // the play parameters are all distinct, not a bag
    ///
    /// Returns the play's [`OpReport`] — `Played(iid)` for a new field instance, `Took`
    /// for an Option used, `Failed` when the play was blocked (lock / bad index) and the card
    /// stayed in its zone.
    pub(super) fn play_card_from_zone(
        &mut self,
        player: Pid,
        zone: Zone,
        index: usize,
        payment: Payment,
        trigger_on_play: bool,
        enters_suspended: bool,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        if player >= 2 {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::Failed);
        }
        // M5 (BT8-097): a locked player can't EFFECT-play a Digimon — PEEK the source card
        // type and bail BEFORE removing it, so the card stays put in its source zone (a Tamer / Option
        // play is unaffected). Reading the zone slot first avoids the "card removed then dropped" hazard.
        match zone {
            Zone::Hand => self.probe_read_card(ZoneId::Hand(player), index)?,
            Zone::Security => self.probe_read_card(ZoneId::Security(player), index)?,
            Zone::DeckTop | Zone::DeckBottom => {
                self.probe_read_card(ZoneId::Deck(player), index)?
            }
            _ => {}
        }
        let peek = match zone {
            Zone::Hand => self.game.players[player].hand.get(index),
            Zone::Trash => self.game.players[player].trash.get(index),
            Zone::Security => self.game.players[player]
                .security
                .get(index)
                .map(|s| &s.card),
            Zone::DeckTop | Zone::DeckBottom => self.game.players[player].deck.get(index),
            Zone::EggDeck | Zone::Breeding | Zone::BattleArea => None,
        };
        // M5 (BT8-097) + A3d (BT14-017): the card-aware play gate folds the player
        // lock + the DP-threshold lock (a non-Digimon card is never blocked).
        let is_locked_digimon = peek
            .cloned()
            // N6: the op's own `zone` IS the play's source zone (a `Zone::Trash` play folds the
            // BT23-014 from-trash lock; every other zone is unaffected).
            .map(|c| self.effect_play_is_blocked(player, &c, zone))
            .transpose()?
            .unwrap_or(false);
        if is_locked_digimon {
            // The lock is on the PLAYING PLAYER (folded with the BT14-017 DP threshold and the
            // BT23-014 from-trash lock), not on the card sitting in the zone.
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(OpReport::Failed); // the Digimon play is blocked; the card stays put.
        }
        let source_zone = match zone {
            Zone::Hand => Some(ZoneId::Hand(player)),
            Zone::Security => Some(ZoneId::Security(player)),
            Zone::DeckTop | Zone::DeckBottom => Some(ZoneId::Deck(player)),
            _ => None,
        };
        if let Some(source_zone) = source_zone {
            self.disclose_cards(source_zone, &[index], Recipients::Public)?;
        }
        let source_zone = match zone {
            Zone::Hand => ZoneId::Hand(player),
            Zone::Trash => ZoneId::Trash(player),
            Zone::Security => ZoneId::Security(player),
            Zone::DeckTop | Zone::DeckBottom => ZoneId::Deck(player),
            Zone::EggDeck | Zone::Breeding | Zone::BattleArea => {
                self.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            }
        };
        let Some(source) = self.reserve_effect_play_card(player, source_zone, index) else {
            self.refuse(None, FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        // A1: the op's `zone` IS the play's source — carry it onto the broadcast so
        // "from your trash"-scoped reactors see the right provenance. Deck top/bottom fold into
        // the one `Deck` source (card wordings never scope an end). The display-only zones are
        // unreachable here (the removal above already returned `None` for them).
        let from_zone = match zone {
            Zone::Hand => Some(PlayedFrom::Hand),
            Zone::Trash => Some(PlayedFrom::Trash),
            Zone::Security => Some(PlayedFrom::Security),
            Zone::DeckTop | Zone::DeckBottom => Some(PlayedFrom::Deck),
            Zone::EggDeck | Zone::Breeding | Zone::BattleArea => None,
        };
        self.enter_reserved_played_card(
            player,
            source,
            from_zone,
            payment,
            trigger_on_play,
            enters_suspended,
            generation,
        )
    }

    /// The caller owns the reserved card until success and handles a failed play's return.
    #[allow(clippy::too_many_arguments)]
    #[cfg(test)]
    pub(super) fn enter_played_card(
        &mut self,
        player: Pid,
        card: &CardInstance,
        from_zone: Option<PlayedFrom>,
        payment: Payment,
        trigger_on_play: bool,
        enters_suspended: bool,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let from = match from_zone {
            Some(PlayedFrom::Hand) => Zone::Hand,
            Some(PlayedFrom::Trash) => Zone::Trash,
            Some(PlayedFrom::Deck) => Zone::DeckTop,
            Some(PlayedFrom::Security) => Zone::Security,
            _ => Zone::BattleArea,
        };
        let Some(prepared) = self.prepare_effect_play(
            player,
            card,
            from,
            PlayOrigin::effect(from_zone),
            payment,
            generation,
        )?
        else {
            return Ok(crate::OpReportData::Failed);
        };
        self.enter_prepared_play(prepared, trigger_on_play, enters_suspended, generation)
    }

    #[allow(clippy::too_many_arguments)]
    fn enter_prepared_play(
        &mut self,
        prepared: PreparedEffectPlay,
        trigger_on_play: bool,
        enters_suspended: bool,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let player = prepared.entry.player();
        if prepared
            .amount
            .is_some_and(|amount| amount > 10 + crate::memory_from(&*self.game, player))
        {
            self.trash_or_remove_stack(player, prepared.preparation.under_cards);
            return Ok(OpReport::Failed);
        }
        if let Some(amount) = prepared.amount {
            self.pay_cost(player, amount)?;
        }
        self.enter_prepared_effect_card(prepared, trigger_on_play, enters_suspended, generation)
    }

    /// Return an unentered source on pause without undoing completed Would effects.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn enter_reserved_played_card(
        &mut self,
        player: Pid,
        source: zone_exit::ReservedPlayCard,
        from_zone: Option<PlayedFrom>,
        payment: Payment,
        trigger_on_play: bool,
        enters_suspended: bool,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let from = match from_zone {
            Some(PlayedFrom::Hand) => Zone::Hand,
            Some(PlayedFrom::Trash) => Zone::Trash,
            Some(PlayedFrom::Deck) => Zone::DeckTop,
            Some(PlayedFrom::Security) => Zone::Security,
            _ => Zone::BattleArea,
        };
        let prepared = match self.prepare_effect_play(
            player,
            &source.card,
            from,
            PlayOrigin::effect(from_zone),
            payment,
            generation,
        ) {
            Ok(Some(prepared)) => prepared,
            Ok(None) => {
                self.return_failed_effect_play(source);
                return Ok(OpReport::Failed);
            }
            Err(question) => {
                self.return_interrupted_effect_play(source);
                return Err(question);
            }
        };
        let report =
            self.enter_prepared_play(prepared, trigger_on_play, enters_suspended, generation)?;
        if !report.took()
            && !(self.game.result.is_some() && self.game.owns_physical_card(&source.card))
        {
            self.return_failed_effect_play(source);
        }
        Ok(report)
    }

    /// Prepare only: neither payment nor entry belongs to the proof endpoint.
    fn prepare_effect_play(
        &mut self,
        player: Pid,
        card: &CardInstance,
        from: Zone,
        origin: PlayOrigin,
        payment: Payment,
        generation: u32,
    ) -> Result<Option<PreparedEffectPlay>, NeedDecision> {
        self.prepare_effect_play_in(
            player,
            card,
            from,
            origin,
            payment,
            Zone::BattleArea,
            generation,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_effect_play_in(
        &mut self,
        player: Pid,
        card: &CardInstance,
        from: Zone,
        origin: PlayOrigin,
        payment: Payment,
        destination: Zone,
        generation: u32,
    ) -> Result<Option<PreparedEffectPlay>, NeedDecision> {
        let entry = origin.declare(player, card.clone());
        self.with_payment_preparation(
            player,
            |sim| {
                if sim.game.players.get(player).is_none() {
                    sim.refuse(None, FailReason::Malformed);
                    return Ok(None);
                }
                let Some(def) = sim.registry.get(card) else {
                    sim.refuse(None, FailReason::Malformed);
                    return Ok(None);
                };
                // Option use retains its separate runner and never opens WouldBePlayed.
                let mut preparation = if def.card_type == CardType::Option {
                    PlayPreparation {
                        reduction: 0,
                        under_tamer: 0,
                        trash: 0,
                        under_cards: Vec::new(),
                        xros_material_count: None,
                    }
                } else {
                    sim.prepare_play(player, entry.card(), entry.from(), generation)?
                };
                if sim.game.result.is_some() {
                    sim.game
                        .pending_play_under_cards
                        .extend(preparation.under_cards);
                    return Ok(None);
                }
                let pricing = (|| {
                    let mut groups = sim.effect_play_materials(
                        &[super::xros_link::SpecialPlayRequest {
                            player,
                            card: card.number().clone(),
                            allowances: (preparation.under_tamer, preparation.trash),
                            payment,
                            reduction: preparation.reduction,
                            destination,
                        }],
                        generation,
                    )?;
                    if let Some(materials) = groups.pop() {
                        preparation.xros_material_count = materials.xros_count;
                        preparation.under_cards.extend(materials.cards);
                        preparation.reduction =
                            preparation.reduction.saturating_add(materials.reduction);
                    }
                    if sim.effect_play_is_blocked(player, card, from)? {
                        sim.refuse(None, FailReason::PlayerLocked);
                        return Ok(None);
                    }
                    let amount = sim.read_query(|r| {
                        r.special_play_cost(player, card, payment, preparation.reduction)
                    })?;
                    Ok(Some(amount))
                })();
                match pricing {
                    Ok(Some(amount)) => Ok(Some(PreparedEffectPlay {
                        entry,
                        preparation,
                        amount,
                    })),
                    Ok(None) => {
                        sim.trash_or_remove_stack(player, preparation.under_cards);
                        Ok(None)
                    }
                    Err(pause) => {
                        sim.game
                            .pending_play_under_cards
                            .extend(preparation.under_cards);
                        Err(pause)
                    }
                }
            },
            |prepared| prepared.amount,
        )
    }

    /// Both ordinary loose-card and held-public-card entry share these actual landing facts.
    /// Preparation has already run; this never repeats Would or drains another play's materials.
    #[allow(clippy::too_many_arguments)]
    fn enter_prepared_effect_card(
        &mut self,
        prepared: PreparedEffectPlay,
        trigger_on_play: bool,
        enters_suspended: bool,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let PreparedEffectPlay {
            entry, preparation, ..
        } = prepared;
        let player = entry.player();
        let card = entry.card().clone();
        let Some(def) = self.registry.get(&card) else {
            // Preserve the loose card and already-paid materials on a malformed entry.
            self.insert_card(ZoneId::Trash(player), usize::MAX, card);
            self.trash_or_remove_stack(player, preparation.under_cards);
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::Failed);
        };
        let report = match def.card_type {
            CardType::Digimon | CardType::DigiEgg | CardType::Tamer => {
                let entered = self.enter_play_batch(
                    vec![entry.ready(preparation, trigger_on_play, enters_suspended)],
                    generation,
                )?;
                entered
                    .first()
                    .copied()
                    .map_or(OpReport::Failed, OpReport::Played)
            }
            CardType::Option => {
                // §9-1: run its [Main] then trash (no color requirement for a free play
                // from an effect — §4-22 applies only to *using* from hand). A ＜Delay＞ payload
                // (`ActiveAt::Top`) self-guards on `self_iid` (None here) so it no-ops.
                for (box_i, eff) in def
                    .effects
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.when == When::Main)
                {
                    if self.game.result.is_some() {
                        break;
                    }
                    let site = RunSite::new(
                        eff,
                        None,
                        Some(card.number().clone()),
                        player,
                        Event::TurnEnded,
                    );
                    let (outcome, _) = self.run_activated_at(
                        &site,
                        None,
                        Activation::PlayedOption { source: &card },
                        EffectSource::effect(&card, BoxIdx::Effect(box_i))
                            .acting_as(site.self_iid, None),
                    )?;
                    // ST13-14: the ops belong to THIS Option (an Option is not a Digimon, so the
                    // immunity never trips) — set the source so a stale outer effect's source
                    // doesn't leak in.
                    self.resolve_and_apply(outcome, &site, |sim, ops| {
                        sim.apply_effect_ops(
                            ops,
                            &card,
                            BoxIdx::Effect(box_i),
                            site.self_iid,
                            player,
                            generation,
                        )
                    })?;
                }
                if self.game.result.is_some() {
                    return Ok(OpReport::Failed);
                }
                self.insert_card(ZoneId::Trash(player), usize::MAX, card);
                OpReport::Took
            }
        };
        Ok(report)
    }

    /// A public card stays in its owned slot throughout Would. No temporary hand/trash move
    /// is visible to responders, and a refused play remains available for the printed remainder.
    pub(super) fn play_owned_revealed(
        &mut self,
        batch: RevealBatch,
        offset: DeckOffset,
        trigger_on_play: bool,
        enters_suspended: bool,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        self.play_owned_card(
            batch,
            offset.0,
            Payment::WithoutPaying,
            false,
            trigger_on_play,
            enters_suspended,
            generation,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn play_owned_card(
        &mut self,
        batch: RevealBatch,
        offset: usize,
        payment: Payment,
        inspected: bool,
        trigger_on_play: bool,
        enters_suspended: bool,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let owned = if inspected {
            self.game.owned_reveal(batch.0).filter(|owned| {
                owned.security.as_ref().is_some_and(|metadata| {
                    metadata.kind == crate::state::SecurityRevealKind::PrivateInspection
                })
            })
        } else {
            self.game.owned_deck_reveal(batch.0)
        };
        let Some(owned) = owned else {
            self.refuse(None, FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        let player = owned.player;
        if self.game.players.get(player).is_none() {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::Failed);
        }
        let Some(card) = owned.slots.get(offset).and_then(Option::as_ref).cloned() else {
            self.refuse(None, FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        if !self.registry.get(&card).is_some_and(|def| {
            matches!(def.card_type, CardType::Digimon | CardType::Tamer)
                && !def.cant_be_played_to_the_field()
        }) {
            self.refuse(None, FailReason::NotEligible);
            return Ok(OpReport::Failed);
        }
        let zone = if inspected {
            Zone::Security
        } else {
            Zone::DeckTop
        };
        if self.effect_play_is_blocked(player, &card, zone)? {
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(OpReport::Failed);
        }
        if inspected && !self.disclose_inspected_security(batch.0, offset)? {
            self.refuse(None, FailReason::Gone);
            return Ok(OpReport::Failed);
        }
        let Some(prepared) = self.prepare_effect_play(
            player,
            &card,
            zone,
            PlayOrigin::effect(Some(if inspected {
                PlayedFrom::Security
            } else {
                PlayedFrom::Deck
            })),
            payment,
            generation,
        )?
        else {
            return Ok(OpReport::Failed);
        };
        if prepared
            .amount
            .is_some_and(|amount| amount > 10 + crate::memory_from(&*self.game, player))
        {
            self.trash_or_remove_stack(player, prepared.preparation.under_cards);
            return Ok(OpReport::Failed);
        }
        if self
            .game
            .owned_reveal(batch.0)
            .and_then(|held| held.slots.get(offset))
            .and_then(Option::as_ref)
            != Some(&card)
        {
            self.refuse(None, FailReason::Gone);
            self.trash_or_remove_stack(player, prepared.preparation.under_cards);
            return Ok(OpReport::Failed);
        }
        let taken = self.atomic_step(|sim| {
            let card = sim
                .game
                .owned_reveal_slot_mut(batch.0)
                .and_then(Option::as_mut)
                .and_then(|held| held.slots.get_mut(offset))
                .and_then(Option::take);
            let Some(card) = card else {
                return Ok(None);
            };
            if let Some(amount) = prepared.amount {
                sim.pay_cost(player, amount)?;
            }
            Ok(Some(card))
        });
        match taken {
            Ok(Some(_)) => {}
            Ok(None) => {
                self.trash_or_remove_stack(player, prepared.preparation.under_cards);
                self.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            }
            Err(question) => {
                self.game
                    .pending_play_under_cards
                    .extend(prepared.preparation.under_cards);
                return Err(question);
            }
        };
        let report = self.enter_prepared_effect_card(
            prepared,
            trigger_on_play,
            enters_suspended,
            generation,
        )?;
        if self.game.result.is_some() && !self.game.owns_physical_card(&card) {
            if let Some(slot) = self
                .game
                .owned_reveal_slot_mut(batch.0)
                .and_then(Option::as_mut)
                .and_then(|held| held.slots.get_mut(offset))
            {
                *slot = Some(card);
            }
            return Ok(OpReport::Failed);
        }
        if inspected {
            // Q6240: observers include a Tamer entering from the removed security slot.
            self.emit_trigger(
                Event::SecurityRemoved {
                    players: vec![player],
                    cause: SecurityRemovalCause::EffectOtherRemoval,
                },
                generation,
            )?;
        }
        Ok(report)
    }

    /// A4: the SINGLE choke for "an Option `card` enters `player`'s battle area as an
    /// Option instance" (a ＜Delay＞ place via `Op::PlaceThisOptionInBattle`, the `[Security]` place,
    /// or a place-from-trash). Pushes the Option instance (`entered_turn = turn_count` drives the
    /// §16-17 same-turn ＜Delay＞ activation lockout), emits the `Played` display fact, AND fires the
    /// broadcast [`Event::OptionPlacedInBattle`] (the King Drasil A4 trigger). The three former
    /// landing sites all funnel through here so the Instance push + the broadcast emit stay
    /// single-sourced (anti-additive-creep). Returns the new instance's `Iid`.
    pub(super) fn enter_option_in_battle(
        &mut self,
        player: Pid,
        card: CardInstance,
        generation: u32,
    ) -> Result<Option<Iid>, NeedDecision> {
        let Some(iid) = self.allocate_instance_id(&card) else {
            return Ok(None);
        };
        // Display fact: the Option entered the battle area (same landing as a ＜Delay＞ place /
        // place-from-trash, which all logged `Played` before this consolidation).
        self.events.push(ClientEvent::Played {
            player,
            card: CardRef {
                iid: Some(iid),
                card: Some(card.number().clone()),
            },
        });
        self.game
            .land_field(crate::state::FieldArrival::Option(OptionArrival(
                player,
                FieldZone::Battle,
                Instance {
                    iid,
                    stack: vec![StackCard::up(card)],
                    links: Vec::new(),
                    suspended: false,
                    installed: Vec::new(),
                    buffs: Vec::new(),
                    played_this_turn: true,
                    entered_turn: self.game.turn_count,
                    entered_by_effect: false,
                    digivolved_by_effect: false,
                },
            )));
        // A4: the broadcast "a [Royal Knight] Option was placed in the battle area" (BT13-007's
        // inherited memory gain). Subject-less broadcast; the reactor scopes via the Option's trait.
        self.emit_trigger(
            Event::OptionPlacedInBattle { iid, owner: player },
            generation,
        )?;
        Ok(Some(iid))
    }

    /// (BT17-100, Q2899): the executor behind [`Op::PlaceUnderOptionInBattle`] — the
    /// DIGIVOLUTION-CARD source of the placed-Option family. Takes the Option at `dvc_index` of
    /// `host`'s stack (strictly below the top) and lands it through the same single
    /// [`Self::enter_option_in_battle`] choke the ＜Delay＞ / trash / hand sources use, so the
    /// `OptionPlacedInBattle` broadcast and the §16-17 `entered_turn` lockout stay single-sourced.
    ///
    /// Placement, NOT a play (§16-17 vs §7-1): no cost is paid, the placed Option's `[On Play]`
    /// never fires and no `Event::AnyPlayed` is emitted — unlike the Digimon-typed
    /// [`Self::play_under_card_as_digimon`]. `host` is resolved battle-area first then breeding
    /// (matching that sibling); the Option always lands in the host controller's BATTLE area.
    /// No-panic: an unknown host, a `dvc_index` that is not strictly below the top, or a non-Option
    /// card there is a silent no-op (the card stays under the host).
    pub(super) fn place_under_option_in_battle(
        &mut self,
        host: Iid,
        dvc_index: usize,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            let Some((p, zone, ix)) = sim.find_field_instance(host) else {
                sim.refuse(Some(host), FailReason::Gone);
                return Ok(false);
            };
            // Only a card BENEATH the top is a digivolution card (the top is the Digimon itself).
            let under_count = sim.field_stack(p, zone, ix).len().saturating_sub(1);
            if dvc_index >= under_count {
                sim.refuse(Some(host), FailReason::NothingToActOn);
                return Ok(false);
            }
            // PEEK before removal (the `cloned` ends the &mut borrow so the registry read is legal).
            let is_option = sim
                .field_stack(p, zone, ix)
                .get(dvc_index)
                .and_then(|c| c.face_up().cloned())
                .and_then(|c| sim.registry.get(&c))
                .is_some_and(|d| d.card_type == CardType::Option);
            if !is_option {
                sim.refuse(Some(host), FailReason::NotEligible);
                return Ok(false);
            }
            // Round 2 (B3): attached-zone removal — through the one exit (ADR 0009).
            let Some(card) = sim.remove_card(ZoneId::Under(host, UnderPile::Stack), dvc_index)
            else {
                sim.refuse(Some(host), FailReason::NothingToActOn);
                return Ok(false); // defensive: `under_count` just validated the slot
            };
            Ok(sim.enter_option_in_battle(p, card, generation)?.is_some())
        })
    }

    /// The [`Op::PlayCardFromZone`] arm of [`Sim::apply_op`].
    #[allow(clippy::too_many_arguments)]
    pub(super) fn op_play_card_from_zone(
        &mut self,
        player: Pid,
        zone: Zone,
        index: usize,
        payment: Payment,
        trigger_on_play: bool,
        then_grant: Option<(Kw, Duration)>,
        enters_suspended: bool,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let report = self.play_card_from_zone(
            player,
            zone,
            index,
            payment,
            trigger_on_play,
            enters_suspended,
            generation,
        )?;
        if let Some(played_iid) = report.new_instance() {
            let grant = self.read_query(|reader| {
                reader.prepare_keyword_grant(then_grant, source, controller)
            })?;
            self.apply_then_grant(played_iid, grant);
        }
        Ok(report)
    }
}

impl Reader<'_> {
    pub(super) fn cant_play_digimon_by_effect(&self, player: Pid) -> bool {
        // M3 (BT9-033/047): EITHER the one-sided BT8-097 turn flag holds `player`, OR a live
        // `[All Turns]` "Players can't play Digimon by effects" continuous lock (`RuleLock::NoEffectDigimonPlays`)
        // is on the board. The lock is SYMMETRIC (binds both players), so its mere presence bars every
        // player — the `holder` is irrelevant. Routed through the single `rule_lock_active` scan (the
        // one home of the `CardDef::rules` family), feeding the SAME choke — no parallel restriction
        // system.
        self.game.cant_play_digimon_by_effect == Some(player)
            || self.rule_lock_active(|lock, _holder| *lock == RuleLock::NoEffectDigimonPlays)
    }
    pub(super) fn cant_play_tamer_by_effect(&self, player: Pid) -> bool {
        self.game.cant_play_tamer_by_effect == Some(player)
    }
    pub(super) fn cant_play_from_trash_by_effect(&self, player: Pid) -> bool {
        self.game.cant_play_from_trash_by_effect == Some(player)
    }
    pub(in crate::internals) fn cant_effect_play_card(
        &self,
        player: Pid,
        card: &str,
        from: Zone,
    ) -> bool {
        let Some(def) = self.registry.get(card) else {
            return false; // unknown card → not gated (it can't be played anyway)
        };
        // §4-6-2 (see `can_play_from_hand`): "play 1 Digimon card …" cannot reach a DUAL card
        // either — the refusal is the printed card's, not a lock's, so it holds for every player.
        if def.cant_be_played_to_the_field() {
            return true;
        }
        let card_type = def.card_type;
        let from_trash_locked = from == Zone::Trash && self.cant_play_from_trash_by_effect(player);
        match card_type {
            // `cant_play_digimon_under_dp` re-checks the Digimon card-type internally (so a future
            // direct caller stays correct); the redundant gate here is cheap and keeps THIS choke's
            // contract self-evident.
            CardType::Digimon => {
                let blocked = self.cant_play_digimon_by_effect(player)
                    || self.cant_play_digimon_under_dp(player, card)
                    || from_trash_locked;
                // This choke is reached only from an effect-driven play attempt, never
                // from `legal_actions` — so a block here is a play the lock actually stopped.
                #[cfg(test)]
                if blocked && self.board.probe_reads().is_none() {
                    let card_dp = self.registry.get(card).and_then(|d| d.dp.raw());
                    crate::state::note_rule_lock(self.game, self.registry, |lock, holder| {
                        *lock == RuleLock::NoEffectDigimonPlays
                            || (holder != player
                                && matches!(lock, RuleLock::OpponentCantPlayDigimonUnderDp { dp }
                                    if card_dp.is_some_and(|v| v <= *dp)))
                    });
                }
                blocked
            }
            CardType::Tamer => self.cant_play_tamer_by_effect(player) || from_trash_locked,
            CardType::Option | CardType::DigiEgg => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::sim::Sim;
    use crate::*;

    // M6 mechanism tests (ST20-12/13 shape): a Tamer whose `When::WouldBePlayed`
    // immediate mirrors the real card contract — `[Your Turn]`, own hand, the played card is
    // a Digimon with the [ADVENTURE] trait, self not suspended (fail-closed), optional
    // yes/no, then "by suspending this Tamer, reduce the play cost by 1" (§16-10 shape).
    static ADV_TAMER: CardDef = CardDef {
        number: "T-ADVT",
        name: "Adventure Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some((player, card)) = ctx.event.single_play() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    // [Your Turn] + "from YOUR hand".
                    if *player != ctx.controller || ctx.game.turn() != ctx.controller {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    // "any Digimon cards with the [ADVENTURE] trait".
                    let played_ok = ctx.registry.raw().get(card).is_some_and(|d| {
                        d.card_type == CardType::Digimon
                            && crate::card_def::base_traits(d).any(|t| t == "アドベンチャー")
                    });
                    if !played_ok {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    let Some(iid) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    // Fail-closed: an already-suspended Tamer can't pay the suspend cost (§15-7-2).
                    let suspended = ctx.game.instance(&iid).is_none_or(|i| i.suspended());
                    if suspended {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    if !ctx.activation_gate(&super::PLAY_REACTIONS)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::Suspend { iid }],
                        replace: crate::ReplaceData::ReducePlayCost(1),
                    }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // The played card: an [ADVENTURE] Digimon, play cost 4.
    static ADV_DIGI: CardDef = CardDef {
        number: "T-ADVD",
        name: "Adventuremon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A cheap [ADVENTURE] Digimon for the §1-3-9 floor test.
    static CHEAP_ADV: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A trait-less Digimon — the Tamer's own gate must decline it.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An A2 Solarmon stand-in: "Players can't reduce play costs."
    static SOLAR: CardDef = CardDef {
        number: "T-SOLAR",
        name: "Lockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::PlayCostReduction,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: Iid, card: &str, suspended: bool) -> Instance {
        Instance {
            iid,
            stack: vec![StackCard::up((card.to_string()).into())],
            links: Vec::new(),
            suspended,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        }
    }

    fn registry() -> Registry {
        Registry::new(vec![&ADV_TAMER, &ADV_DIGI, &CHEAP_ADV, &PLAIN, &SOLAR])
    }

    /// p0's turn, Main phase, memory deep on p0's side (10) so paying never flips the turn,
    /// `hand_card` in p0's hand. The memory delta after the play IS the paid cost.
    fn game_with_hand(hand_card: &str) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec![(hand_card.to_string()).into()];
        g
    }

    fn tamer_suspended(g: &Game, iid: Iid) -> bool {
        g.players[0]
            .battle
            .iter()
            .find(|i| i.iid == iid)
            .is_some_and(|i| i.suspended)
    }

    // M6: yes → the Tamer suspends (the §16-10-shape "by X" cost) and the play pays 1 less
    // (memory delta 3, not 4). The yes/no pauses the engine — the answer arriving later
    // proves the replay model works inside the window.
    #[test]
    fn single_tamer_yes_suspends_and_reduces_cost_by_one() {
        let reg = registry();
        let mut g = game_with_hand("T-ADVD");
        g.players[0].battle.push(inst(5, "T-ADVT", false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "paid 4 - 1 = 3");
        assert!(tamer_suspended(c, 5), "the suspend cost was paid");
        assert!(
            c.players[0].battle.iter().any(|i| i.stack() == ["T-ADVD"]),
            "the Digimon was played"
        );
    }

    // M6 §15-7-2: declining the optional "by X" pays nothing and reduces nothing.
    #[test]
    fn single_tamer_no_pays_full_cost_without_suspending() {
        let reg = registry();
        let mut g = game_with_hand("T-ADVD");
        g.players[0].battle.push(inst(5, "T-ADVT", false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 4, "full cost paid");
        assert!(!tamer_suspended(c, 5), "no cost paid on decline");
    }

    // M6 §16-10 "multiple instances overlap": two willing Tamers stack to −2. Two separate
    // pauses (one per Tamer) replay correctly with accumulating answers.
    #[test]
    fn two_tamers_stack_to_minus_two() {
        let reg = registry();
        let mut g = game_with_hand("T-ADVD");
        g.players[0].battle.push(inst(5, "T-ADVT", false));
        g.players[0].battle.push(inst(6, "T-ADVT", false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "paid 4 - 2 = 2");
        assert!(tamer_suspended(c, 5) && tamer_suspended(c, 6));
    }

    // M6 §1-3-9: the reduction can't push the cost below 0 — two −1s on a cost-1 play pay 0
    // (both costs are still paid; §16-10 lets every instance overlap).
    #[test]
    fn reduction_floors_at_zero() {
        let reg = registry();
        let mut g = game_with_hand("T-CHEAP");
        g.players[0].battle.push(inst(5, "T-ADVT", false));
        g.players[0].battle.push(inst(6, "T-ADVT", false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10, "cost 1 - 2 floors at 0");
        assert!(tamer_suspended(c, 5) && tamer_suspended(c, 6));
    }

    // M6 fail-closed: a suspended Tamer can't pay "by suspending this Tamer" — no decision,
    // full cost.
    #[test]
    fn suspended_tamer_does_not_open_the_window() {
        let reg = registry();
        let mut g = game_with_hand("T-ADVD");
        g.players[0].battle.push(inst(5, "T-ADVT", true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no decision is offered"
        );
        assert_eq!(e.committed().memory, 10 - 4, "full cost paid");
    }

    // A reduction lock denies the benefit, not the optional processing condition.
    #[test]
    fn play_cost_reduction_suppression_preserves_payment_choice() {
        let reg = registry();
        let mut g = game_with_hand("T-ADVD");
        g.players[0].battle.push(inst(5, "T-ADVT", false));
        g.players[1].battle.push(inst(20, "T-SOLAR", false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the optional cost can still be chosen"
        );
        assert!(
            e.probe_choice_warnings()
                .iter()
                .any(|w| w.kind == WarningKind::NoEffect(NoEffectReason::PaidForNothing))
        );
        assert_eq!(
            e.probe_choice_warnings()
                .iter()
                .find_map(|w| w.blocked.clone()),
            Some(BlockedProcessing {
                action: BlockedAction::PlayCostReduction,
                source: Some(BlockingSource {
                    controller: Some(1),
                    card: "T-SOLAR".into(),
                    turn: TurnScope::Always
                }),
            })
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 4, "full cost paid");
        assert!(tamer_suspended(c, 5));
    }

    // M6 card-side gate: a played Digimon WITHOUT the trait never reaches the yes/no.
    #[test]
    fn traitless_play_does_not_ask() {
        let reg = registry();
        let mut g = game_with_hand("T-PLAIN");
        g.players[0].battle.push(inst(5, "T-ADVT", false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 4, "full cost paid");
        assert!(!tamer_suspended(c, 5));
    }

    // M6 card-side gate: the OPPONENT's play (their turn, their hand) never triggers p0's
    // Tamer ([Your Turn] / "your hand" both fail).
    #[test]
    fn opponents_play_does_not_trigger() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -10; // deep on p1's side so paying never flips the turn
        g.players[1].hand = vec![("T-ADVD".to_string()).into()];
        g.players[0].battle.push(inst(5, "T-ADVT", false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, -10 + 4, "p1 paid the full cost");
        assert!(!tamer_suspended(c, 5));
    }

    // §7-1-2-2 / §15-7-5: free play still opens Would; payment stays waived.
    #[test]
    fn free_effect_play_keeps_optional_cost_without_charging_memory() {
        let reg = registry();
        for accept in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.players[0].trash = vec![("T-ADVD".to_string()).into()];
            g.players[0].battle.push(inst(5, "T-ADVT", false));
            g.next_iid = 100;
            let mut paused = g.clone();
            assert!(
                Sim::new(&mut paused, &reg, &[])
                    .play_card_from_zone(0, Zone::Trash, 0, Payment::WithoutPaying, true, false, 0)
                    .is_err()
            );
            let answers = [Answer::Bool(accept)];
            let mut sim = Sim::new(&mut g, &reg, &answers);
            let report = sim
                .play_card_from_zone(0, Zone::Trash, 0, Payment::WithoutPaying, true, false, 0)
                .unwrap();
            assert_eq!(report.new_instance(), Some(100));
            assert_eq!(g.memory, 10);
            assert_eq!(tamer_suspended(&g, 5), accept);
        }
    }
}

#[cfg(test)]
mod would_play_flow_tests {
    use super::*;

    static ASK: PromptRef = PromptRef::new("Continue", "続ける", "繼續", "继续");
    static BODY: CardDef = CardDef {
        number: "T-WP-BODY",
        name: "Body",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RESPONDER: CardDef = CardDef {
        number: "T-WP-RESP",
        name: "Responder",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    let p = ctx.controller;
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::Draw { player: p, n: 1 }],
                        move |ctx, applied| {
                            assert_eq!(applied.count(0), 1);
                            if !ctx.pick_yesno_prompt(&ASK)? {
                                return Ok(crate::OutcomeData::Nothing);
                            }
                            Ok(crate::OutcomeData::paid_sequence(
                                vec![
                                    crate::OpData::Suspend {
                                        iid: ctx.game.test_reference(6),
                                    },
                                    crate::OpData::Suspend {
                                        iid: ctx.game.test_reference(7),
                                    },
                                ],
                                move |_ctx, paid| {
                                    assert!(paid.cost_paid());
                                    Ok(crate::OutcomeData::then_sequence(
                                        vec![crate::OpData::Draw { player: p, n: 1 }],
                                        move |ctx, drawn| {
                                            assert_eq!(drawn.count(0), 1);
                                            Ok(if ctx.pick_yesno_prompt(&ASK)? {
                                                crate::OutcomeData::Sequence(vec![
                                                    crate::OpData::Draw { player: p, n: 1 },
                                                ])
                                            } else {
                                                crate::OutcomeData::Nothing
                                            })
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
    static REDUCER: CardDef = CardDef {
        number: "T-WP-RED",
        name: "Reducer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    let p = ctx.controller;
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::Draw { player: p, n: 1 }],
                        move |ctx, _| {
                            Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![
                                    crate::OpData::Suspend {
                                        iid: ctx.game.test_reference(6),
                                    },
                                    crate::OpData::Suspend {
                                        iid: ctx.game.test_reference(7),
                                    },
                                ],
                                replace: crate::ReplaceData::ReducePlayCost(2),
                            }))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static MOVING_LOCK: CardDef = CardDef {
        number: "T-WP-LOCK",
        name: "Moving lock",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::PlayCostReduction,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        effects: &[Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(5),
                        }],
                        replace: crate::ReplaceData::ReducePlayCost(2),
                    }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn reduction_lock_removed_by_its_actual_cost_is_read_fresh() {
        let reg = Registry::new(vec![&BODY, &MOVING_LOCK]);
        let mut g = board();
        *g.players[0].battle[0].stack_mut() = vec![MOVING_LOCK.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 8);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == MOVING_LOCK.number)
        );
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 5));
    }
    #[test]
    fn nested_paid_partial_or_zero_cost_blocks_only_its_benefit() {
        let reg = Registry::new(vec![&BODY, &RESPONDER]);
        for already_suspended in [1, 2] {
            let mut g = board();
            for i in 0..already_suspended {
                g.players[0].battle[i + 1].suspended = true;
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
            assert_eq!(e.committed().players[0].hand.len(), 1);
            assert_eq!(e.committed().memory, 6);
            assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 100));
        }
    }
    fn board() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 2;
        g.next_iid = 100;
        g.players[0].hand = vec![BODY.number.into()];
        g.players[0].deck = vec![BODY.number.into(); 4];
        for (iid, card) in [(5, RESPONDER.number), (6, BODY.number), (7, BODY.number)] {
            let mut i = Instance::new(iid, vec![card.into()]);
            i.played_this_turn = false;
            g.players[0].battle.push(i);
        }
        g
    }
    #[test]
    fn nested_paid_then_restores_invalid_and_last_no() {
        let reg = Registry::new(vec![&BODY, &RESPONDER]);
        for finish in [false, true] {
            let mut e = Engine::new(board(), &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert_eq!(e.game().players[0].hand.len(), 1);
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(e.game().players[0].hand.len(), 2);
            assert!(e.game().players[0].battle[1].suspended);
            let snapshot = serde_json::to_string(&e.snapshot()).unwrap();
            e = Engine::restore(
                serde_json::from_str::<Continuation>(&snapshot).unwrap(),
                &reg,
            );
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![999])),
                StepResult::AwaitDecision
            );
            assert_eq!(serde_json::to_string(&e.snapshot()).unwrap(), snapshot);
            assert_eq!(e.answer_choice(Answer::Bool(finish)), StepResult::Idle);
            assert_eq!(e.committed().players[0].hand.len(), 2 + usize::from(finish));
            assert_eq!(
                e.committed()
                    .used_counts
                    .iter()
                    .find(|((_, card, index), _)| card == RESPONDER.number && *index == 0)
                    .map(|(_, count)| count),
                Some(&1)
            );
        }
    }
    #[test]
    fn then_prevent_partial_cost_never_reduces_or_double_spends() {
        let reg = Registry::new(vec![&BODY, &REDUCER]);
        for already_suspended in [0, 1, 2] {
            let mut g = board();
            *g.players[0].battle[0].stack_mut() = vec![REDUCER.number.into()];
            for i in 0..already_suspended {
                g.players[0].battle[i + 1].suspended = true;
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::Idle
            );
            assert_eq!(
                e.committed().memory,
                if already_suspended == 0 { 8 } else { 6 }
            );
            assert_eq!(
                e.committed()
                    .used_counts
                    .iter()
                    .find(|((_, card, index), _)| card == REDUCER.number && *index == 0)
                    .map(|(_, count)| count),
                Some(&1)
            );
            assert_eq!(e.committed().players[0].hand.len(), 1);
        }
    }
}

#[cfg(test)]
mod play_payment_tests {
    use super::*;

    fn real_registry() -> Registry {
        Registry::new(
            ["BT5-085", "BT2-082", "BT8-071", "ST1-03"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        )
    }

    fn armageddemon_board(memory: i32, locked: bool) -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = memory;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT5-085".into()];
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT2-082".into()]));
        if locked {
            g.players[1]
                .battle
                .push(Instance::new(2, vec!["BT8-071".into()]));
        }
        for p in &mut g.players {
            p.deck = vec!["ST1-03".into(); 5];
            p.security = vec!["ST1-03".into(); 3];
        }
        g
    }

    #[test]
    fn real_locked_unpayable_play_is_absent_and_direct_action_cannot_enter() {
        let reg = real_registry();
        let mut initial = armageddemon_board(0, true);
        initial.ensure_card_ids();
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            !crate::legal_actions(&initial, &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut e = Engine::new(initial.clone(), &reg);
        assert_eq!(e.act(action), StepResult::Idle);
        assert_eq!(
            serde_json::to_value(e.committed()).unwrap(),
            serde_json::to_value(&initial).unwrap()
        );
    }

    #[test]
    fn real_payable_locked_play_keeps_yes_and_no_and_pays_fifteen() {
        let reg = real_registry();
        for pay_cost in [false, true] {
            let initial = armageddemon_board(10, true);
            let action = Action::PlayFromHand { player: 0, idx: 0 };
            assert!(
                crate::legal_actions(&initial, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut e = Engine::new(initial, &reg);
            assert_eq!(e.act(action), StepResult::AwaitDecision);
            let result = e.answer_choice(if pay_cost {
                Answer::Iids(vec![1])
            } else {
                Answer::Bool(false)
            });
            assert_eq!(result, StepResult::Idle);
            assert_eq!(e.committed().memory, -5);
            assert!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack() == ["BT5-085"])
            );
            assert_eq!(
                e.committed().players[0].battle.iter().any(|i| i.iid == 1),
                !pay_cost
            );
        }
    }

    #[test]
    fn real_required_reduction_cannot_be_declined_to_force_unpayable_play() {
        let reg = real_registry();
        let initial = armageddemon_board(0, false);
        let mut e = Engine::new(initial, &reg);
        let mut result = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while result == StepResult::AwaitDecision {
            let snapshot = serde_json::to_value(e.snapshot()).unwrap();
            let kind = e.decision().unwrap().kind.selection_kind().clone();
            // §1-3-11-3: only the reduced price can be paid, so the cost is required.
            assert_eq!(
                e.answer_choice(Answer::Bool(false)),
                StepResult::AwaitDecision
            );
            assert_eq!(serde_json::to_value(e.snapshot()).unwrap(), snapshot);
            result = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                other => panic!("unexpected payment choice: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(e.committed().memory, -3);
        assert!(e.committed().players[0].hand.is_empty());
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 1));
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == ["BT5-085"])
        );
    }
}

#[cfg(test)]
mod played_result_tests {
    use super::*;

    static OUTER: CardDef = CardDef {
        number: "T-PLAY-OUTER",
        name: "Outer",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static INNER: CardDef = CardDef {
        number: "T-PLAY-INNER",
        name: "Inner",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RESPONDER: CardDef = CardDef {
        number: "T-PLAY-RESP",
        name: "Responder",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if !matches!(ctx.event.single_play(), Some((_, card)) if card == OUTER.number) {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Trash,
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
    fn keyword_rider_follows_actual_play_after_nested_would_play() {
        let reg = Registry::new(vec![&OUTER, &INNER, &RESPONDER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(Instance::new(1, vec![RESPONDER.number.into()]));
        g.players[0].trash = vec![OUTER.number.into(), INNER.number.into()];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let report = sim
            .apply_sequence(
                vec![crate::OpData::PlayCardFromZone {
                    player: 0,
                    zone: Zone::Trash,
                    index: 0,
                    payment: Payment::FULL,
                    trigger_on_play: true,
                    then_grant: Some((Kw::Rush, crate::DurationData::ThisTurn)),
                    enters_suspended: false,
                }],
                None,
                0,
                0,
            )
            .unwrap();
        assert_eq!(report.played(), vec![101]);
        assert_eq!(sim.game.players[0].battle[1].stack(), [INNER.number]);
        assert_eq!(sim.game.players[0].battle[2].stack(), [OUTER.number]);
        assert!(!crate::has_keyword(sim.game, &reg, 100, Property::Rush));
        assert!(crate::has_keyword(sim.game, &reg, 101, Property::Rush));
    }

    #[test]
    fn effect_play_shortfall_retains_source_and_memory_for_either_payer() {
        let registry = Registry::new(vec![&OUTER]);
        for player in [0, 1] {
            let mut game = Game::new();
            game.memory = if player == 0 { -7 } else { 7 };
            game.players[player].hand = vec![OUTER.number.into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let report = sim
                .play_card_from_zone(player, Zone::Hand, 0, Payment::FULL, true, false, 0)
                .unwrap();
            assert!(
                !report.took(),
                "a cost of four cannot be paid with capacity three"
            );
            assert_eq!(crate::memory_from(&*sim.game, player), -7);
            assert_eq!(sim.game.players[player].hand, [OUTER.number]);
            assert!(sim.game.players[player].battle.is_empty());
            assert!(sim.game.players[player].trash.is_empty());
            assert!(
                !sim.events
                    .iter()
                    .any(|event| matches!(event, ClientEvent::Played { .. }))
            );
        }
    }

    #[test]
    fn effect_play_exact_capacity_and_without_paying_remain_distinct() {
        let registry = Registry::new(vec![&OUTER]);
        for (payment, memory, expected) in [
            (Payment::FULL, -6, -10),
            (Payment::Specified(2), -8, -10),
            (Payment::WithoutPaying, -10, -10),
        ] {
            let mut game = Game::new();
            game.memory = memory;
            game.players[0].hand = vec![OUTER.number.into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            assert!(
                sim.play_card_from_zone(0, Zone::Hand, 0, payment, true, false, 0,)
                    .unwrap()
                    .took()
            );
            assert_eq!(sim.game.memory, expected);
            assert!(sim.game.players[0].hand.is_empty());
            assert_eq!(sim.game.players[0].battle[0].stack(), [OUTER.number]);
        }
    }

    #[test]
    fn effect_play_prices_after_nested_would_changes_the_board() {
        static VARIABLE: CardDef = CardDef {
            number: "T-PLAY-OUTER",
            name: "Variable",
            card_type: CardType::Digimon,
            play_cost: CardNumber::new(14),
            play_cost_mods: &[PlayCostMod {
                reduction: |ctx| ctx.game.battle(ctx.controller).count() as i32,
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&VARIABLE, &INNER, &RESPONDER]);
        let mut game = Game::new();
        game.memory = 0;
        game.next_iid = 100;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![RESPONDER.number.into()]));
        game.players[0].hand = vec![VARIABLE.number.into()];
        game.players[0].trash = vec![INNER.number.into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        assert!(
            sim.play_card_from_zone(
                0,
                Zone::Hand,
                0,
                Payment::PrintedCost { discount: 8 },
                true,
                false,
                0,
            )
            .unwrap()
            .took()
        );
        assert_eq!(sim.game.memory, -4);
        assert_eq!(sim.game.players[0].battle[1].stack(), [INNER.number]);
        assert_eq!(sim.game.players[0].battle[2].stack(), [VARIABLE.number]);
        let payments: Vec<_> = sim
            .events
            .iter()
            .filter_map(|event| {
                if let ClientEvent::MemoryChanged { to } = event {
                    Some(*to)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(payments, [-4]);
        // At capacity three the same fresh cost four must fail after the nested free play.
        let mut game = Game::new();
        game.memory = -7;
        game.next_iid = 100;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![RESPONDER.number.into()]));
        game.players[0].hand = vec![VARIABLE.number.into()];
        game.players[0].trash = vec![INNER.number.into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        assert!(
            !sim.play_card_from_zone(
                0,
                Zone::Hand,
                0,
                Payment::PrintedCost { discount: 8 },
                true,
                false,
                0,
            )
            .unwrap()
            .took()
        );
        assert_eq!(sim.game.memory, -7);
        assert_eq!(sim.game.players[0].battle.len(), 2);
        assert_eq!(sim.game.players[0].battle[1].stack(), [INNER.number]);
        assert_eq!(sim.game.players[0].hand, [VARIABLE.number]);
    }

    #[test]
    fn effect_play_discount_obeys_live_reduction_lock() {
        static LOCK: CardDef = CardDef {
            number: "T-EFFECT-PLAY-LOCK",
            name: "Lock",
            card_type: CardType::Digimon,
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::PlayCostReduction,
                condition: RuleEffect::UNCONDITIONAL,
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&OUTER, &LOCK]);
        let mut game = Game::new();
        game.memory = 6;
        game.next_iid = 2;
        game.players[1]
            .battle
            .push(Instance::new(1, vec![LOCK.number.into()]));
        game.players[0].hand = vec![OUTER.number.into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        assert!(
            sim.play_card_from_zone(
                0,
                Zone::Hand,
                0,
                Payment::PrintedCost { discount: 3 },
                true,
                false,
                0,
            )
            .unwrap()
            .took()
        );
        assert_eq!(
            sim.game.memory, 2,
            "a live lock denies the effect's discount"
        );
    }

    #[test]
    fn effect_payment_restores_at_would_without_repaying_ordinary_play_or_forcing_parent_tail() {
        static COST: PromptRef = PromptRef::new("Reduce?", "軽減？", "減費？", "减费？");
        static TAIL: PromptRef = PromptRef::new("Parent tail?", "後続？", "父尾？", "父尾？");
        static HOST: CardDef = CardDef {
            number: "T-EFFECT-PAY-HOST",
            name: "Host",
            card_type: CardType::Tamer,
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![
                                crate::OpData::GainMemory {
                                    player: ctx.controller,
                                    delta: -8,
                                },
                                crate::OpData::PlayCardFromZone {
                                    player: ctx.controller,
                                    zone: Zone::Hand,
                                    index: 0,
                                    payment: Payment::FULL,
                                    trigger_on_play: true,
                                    enters_suspended: false,
                                    then_grant: None,
                                },
                            ],
                            |ctx, _| {
                                if ctx.pick_yesno_prompt(&TAIL)? {
                                    Ok(crate::OutcomeData::Sequence(vec![
                                        crate::OpData::GainMemory {
                                            player: ctx.controller,
                                            delta: 1,
                                        },
                                    ]))
                                } else {
                                    Ok(crate::OutcomeData::Nothing)
                                }
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static REDUCER: CardDef = CardDef {
            number: "T-EFFECT-PAY-REDUCER",
            name: "Reducer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !matches!(ctx.event.single_play(), Some((_, card)) if card == OUTER.number)
                        {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        if !ctx.activation_gate(&COST)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: ctx
                                .pick_from_iids_prompt(
                                    vec![ctx.self_iid.clone().unwrap()],
                                    1,
                                    1,
                                    &PromptRef::position(0),
                                )?
                                .into_iter()
                                .map(|iid| crate::OpData::Suspend { iid })
                                .collect(),
                            replace: crate::ReplaceData::ReducePlayCost(2),
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&HOST, &OUTER, &REDUCER]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 4;
        game.next_iid = 2;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![REDUCER.number.into()]));
        game.players[0].hand = vec![HOST.number.into(), OUTER.number.into()];
        game.players[1].deck = vec![OUTER.number.into(); 2];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // The only payable Yes is automatic; the actual material choice still pauses.
        assert!(matches!(
            &engine.decision().unwrap().kind,
            DecisionKind::ChooseDigimon { options, min: 1, max: 1 , ..} if options == &[1]
        ));
        assert!(!engine.game().players[0].battle[0].suspended);
        assert_eq!(engine.game().memory, -7);
        assert_eq!(engine.game().players[0].battle.len(), 2);
        let snapshot = serde_json::to_value(engine.snapshot()).unwrap();
        let decision = engine.decision().unwrap().clone();
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![999])),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision(), Some(&decision));
        assert_eq!(serde_json::to_value(engine.snapshot()).unwrap(), snapshot);
        let mut engine = Engine::restore(serde_json::from_value(snapshot).unwrap(), &registry);
        assert_eq!(engine.game().memory, -7);
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().prompt.label.as_ref().unwrap().en,
            TAIL.en
        );
        assert_eq!(engine.game().memory, -9);
        assert!(engine.game().players[0].battle[0].suspended);
        assert_eq!(engine.game().players[0].battle.len(), 3);
        let _ = engine.answer_choice(Answer::Bool(false));
        assert_eq!(engine.game().memory, -9);
        assert!(engine.game().players[0].hand.is_empty());
        assert_eq!(
            engine.game().players[0]
                .battle
                .iter()
                .filter(|instance| instance
                    .stack()
                    .last()
                    .is_some_and(|card| card == HOST.number))
                .count(),
            1
        );
    }

    #[test]
    fn failed_under_play_after_host_leaves_trashes_real_ace_with_one_overflow() {
        static HOST: CardDef = CardDef {
            number: "T-FAILED-UNDER-HOST",
            name: "Host",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        assert!(
                            matches!(ctx.event.single_play(), Some((_, card)) if card == "BT16-013")
                        );
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.self_iid.clone().unwrap(),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let ace = crate::cards::card("BT16-013").unwrap();
        let registry = Registry::new(vec![&HOST, ace]);
        let mut game = Game::new();
        game.memory = -4;
        game.next_iid = 2;
        game.players[0].battle = vec![Instance::new(
            1,
            vec![ace.number.into(), HOST.number.into()],
        )];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let report = sim
            .play_under_card_as_digimon(1, 0, Payment::FULL, true, None, false, 0)
            .unwrap();
        assert!(!report.took());
        assert!(sim.game.players[0].battle.is_empty());
        assert_eq!(sim.game.players[0].trash, [HOST.number, ace.number]);
        assert_eq!(
            sim.game.memory, -8,
            "unpaid play retains memory, then ACE exits its lost under source once"
        );
        let events = sim.take_events();
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, ClientEvent::MemoryChanged { to: -8 }))
                .count(),
            1
        );
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, ClientEvent::Played { .. }))
        );
    }

    #[test]
    fn under_play_prepares_materials_and_keeps_decode_and_rider_on_actual_instance() {
        static STAGE: CardDef = CardDef {
            number: "T-UNDER-PLAY-STAGE",
            name: "Stage",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::StagePlayUnderTamerCards {
                                order: PlacementOrder::Choose,
                                player: ctx.controller,
                                sources: vec![(1, 0)]
                                    .into_iter()
                                    .map(|(host, position)| {
                                        crate::SelectedUnderCardData::test_selected(
                                            ctx.game.test_reference(host),
                                            position,
                                        )
                                    })
                                    .collect(),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static OBS: CardDef = CardDef {
            number: "T-UNDER-PLAY-OBS",
            name: "Observer",
            card_type: CardType::Digimon,
            effects: &[Effect::new(
                When::WhenPlayed,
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
        let registry = Registry::new(vec![&OUTER, &INNER, &STAGE, &OBS]);
        let mut game = Game::new();
        game.memory = 10;
        game.next_iid = 100;
        game.players[0].battle = vec![
            Instance::new(1, vec![INNER.number.into(), STAGE.number.into()]),
            Instance::new(2, vec![OUTER.number.into(), OBS.number.into()]),
        ];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let report = sim
            .play_under_card_as_digimon(
                2,
                0,
                Payment::FULL,
                true,
                sim.reader().prepare_keyword_grant(
                    Some((Kw::Rush, crate::DurationData::ThisTurn)),
                    None,
                    0,
                ),
                true,
                0,
            )
            .unwrap();
        assert_eq!(report.new_instance(), Some(100));
        assert_eq!(sim.game.memory, 6);
        assert_eq!(sim.game.players[0].battle[0].stack(), [STAGE.number]);
        assert_eq!(sim.game.players[0].battle[1].stack(), [OBS.number]);
        assert_eq!(
            sim.game.players[0].battle[2].stack(),
            [INNER.number, OUTER.number]
        );
        assert!(crate::has_keyword(sim.game, &registry, 100, Property::Rush));
        assert!(!crate::has_keyword(sim.game, &registry, 2, Property::Rush));
        assert!(sim.game.pending.iter().any(|pe| {
            pe.event
                .effect_plays()
                .any(|play| play.iid == 100 && play.from_digivolution() && play.by_decode)
        }));
        assert!(sim.game.pending_play_under_cards.is_empty());
    }

    static STAGE_ASK: PromptRef = PromptRef::new("Stage", "置く", "放置", "放置");
    static STAGER: CardDef = CardDef {
        number: "T-PLAY-STAGER",
        name: "Stager",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some((_, card)) = ctx.event.single_play() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if card != OUTER.number && card != INNER.number {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    if card == INNER.number && !ctx.activation_gate(&STAGE_ASK)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    let mut ops = vec![crate::OpData::StagePlayUnderTamerCards {
                        order: PlacementOrder::Choose,
                        player: ctx.controller,
                        sources: vec![(1, 0)]
                            .into_iter()
                            .map(|(host, position)| {
                                crate::SelectedUnderCardData::test_selected(
                                    ctx.game.test_reference(host),
                                    position,
                                )
                            })
                            .collect(),
                    }];
                    if card == OUTER.number {
                        ops.push(crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Trash,
                            index: 0,
                            payment: Payment::FULL,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        });
                    }
                    Ok(crate::OutcomeData::Sequence(ops))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn nested_preparations_attach_only_their_own_materials() {
        let reg = Registry::new(vec![&OUTER, &INNER, &STAGER]);
        for payment in [Some(Payment::FULL), None, Some(Payment::WithoutPaying)] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 10;
            g.next_iid = 100;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "outer-material".into(),
                    "inner-material".into(),
                    STAGER.number.into(),
                ],
            ));
            g.players[0].trash = vec![INNER.number.into()];
            if payment.is_none() {
                g.players[0].hand = vec![OUTER.number.into()];
            } else {
                g.players[0].trash.insert(0, OUTER.number.into());
            }
            let answers = [Answer::Bool(true)];
            let mut sim = Sim::new(&mut g, &reg, &answers);
            if let Some(payment) = payment {
                assert_eq!(
                    sim.play_card_from_zone(0, Zone::Trash, 0, payment, true, false, 0)
                        .unwrap()
                        .new_instance(),
                    Some(101),
                );
            } else {
                sim.play_from_hand(0, 0).unwrap();
            }
            assert_eq!(
                sim.game.players[0].battle[1].stack(),
                ["inner-material", INNER.number]
            );
            assert_eq!(
                sim.game.players[0].battle[2].stack(),
                ["outer-material", OUTER.number]
            );
            assert!(sim.game.pending_play_under_cards.is_empty());
            assert_eq!(
                sim.game.memory,
                if payment == Some(Payment::WithoutPaying) {
                    7
                } else {
                    3
                }
            );
        }
    }

    #[test]
    fn nested_preparation_pause_keeps_materials_and_restores_without_duplication() {
        let reg = Registry::new(vec![&OUTER, &INNER, &STAGER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(Instance::new(
            1,
            vec![
                "outer-material".into(),
                "inner-material".into(),
                STAGER.number.into(),
            ],
        ));
        g.players[0].hand = vec![OUTER.number.into()];
        g.players[0].trash = vec![INNER.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.game().pending_play_under_cards, ["outer-material"]);
        let saved = serde_json::to_value(e.snapshot()).unwrap();
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![999])),
            StepResult::AwaitDecision
        );
        assert_eq!(serde_json::to_value(e.snapshot()).unwrap(), saved);
        let mut restored = Engine::restore(serde_json::from_value(saved).unwrap(), &reg);
        assert_eq!(restored.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let final_game = restored.committed();
        assert_eq!(
            final_game.players[0].battle[1].stack(),
            ["inner-material", INNER.number]
        );
        assert_eq!(
            final_game.players[0].battle[2].stack(),
            ["outer-material", OUTER.number]
        );
        assert!(final_game.pending_play_under_cards.is_empty());
    }

    #[test]
    fn option_use_does_not_enter_a_play_preparation() {
        static OPTION: CardDef = CardDef {
            number: "T-PLAY-OUTER",
            name: "Option",
            card_type: CardType::Option,
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&OPTION, &INNER, &RESPONDER]);
        let mut g = Game::new();
        g.memory = 10;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(Instance::new(1, vec![RESPONDER.number.into()]));
        g.players[0].trash = vec![OPTION.number.into(), INNER.number.into()];
        let mut sim = Sim::new(&mut g, &reg, &[]);
        assert!(
            sim.play_card_from_zone(0, Zone::Trash, 0, Payment::WithoutPaying, true, false, 0)
                .unwrap()
                .took()
        );
        assert_eq!(sim.game.players[0].battle.len(), 1);
        assert_eq!(sim.game.players[0].trash, [INNER.number, OPTION.number]);
        assert_eq!(sim.game.memory, 10);
    }
    // Direct malformed-entry control, not a reachable true-card scenario: both callers
    // normally validate the immutable Registry before reaching this private landing.
    #[test]
    fn malformed_prepared_entry_preserves_card_and_paid_materials() {
        let reg = Registry::new(vec![&INNER]);
        let mut g = Game::new();
        g.next_iid = 100;
        g.memory = 3;
        let mut sim = Sim::new(&mut g, &reg, &[]);
        let report = sim
            .enter_prepared_effect_card(
                PreparedEffectPlay {
                    entry: PlayOrigin::effect(Some(PlayedFrom::Deck))
                        .declare(0, "missing-card".into()),
                    preparation: PlayPreparation {
                        reduction: 0,
                        under_tamer: 0,
                        trash: 0,
                        under_cards: vec![INNER.number.into()],
                        xros_material_count: None,
                    },
                    amount: None,
                },
                true,
                false,
                0,
            )
            .unwrap();
        assert!(matches!(report, crate::OpReportData::Failed));
        assert_eq!(sim.game.players[0].trash, ["missing-card", INNER.number]);
        assert!(sim.game.players[0].battle.is_empty());
        assert_eq!(sim.game.next_iid, 100);
        assert_eq!(sim.game.memory, 3);
        assert!(sim.game.pending_play_under_cards.is_empty());
        assert!(
            !sim.events
                .iter()
                .any(|e| matches!(e, ClientEvent::Played { .. }))
        );
    }
}

pub(in crate::internals) struct OptionArrival(Pid, FieldZone, Instance);
impl OptionArrival {
    pub(in crate::internals) fn into_parts(self) -> (Pid, FieldZone, Instance) {
        (self.0, self.1, self.2)
    }
}

#[cfg(test)]
mod token_definition_tests {
    use crate::*;

    static TOKEN: CardDef = CardDef {
        number: "T-CREATE-TRUE-TOKEN",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        token: true,
        ..CardDef::EMPTY
    };
    static ORDINARY: CardDef = CardDef {
        number: "T-CREATE-ORDINARY",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static ACTOR: CardDef = CardDef {
        number: "T-CREATE-TOKEN-ACTOR",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::CreateToken {
                            player: ctx.controller,
                            token: if ctx.game.memory() == 1 {
                                TOKEN.number
                            } else {
                                ORDINARY.number
                            }
                            .into(),
                            count: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn create_token_requires_a_token_definition_without_spending_identity() {
        let registry = Registry::new(vec![&TOKEN, &ORDINARY, &ACTOR]);
        for valid in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 1;
            game.memory = i32::from(valid);
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(Instance::new(10, vec![ACTOR.number.into()]));
            for player in &mut game.players {
                player.deck = vec![ORDINARY.number.into(); 2];
                player.security = vec![SecCard::down(ORDINARY.number.into())];
            }
            let engine = Engine::new(game, &registry);
            let before_cid = engine.committed().next_cid;
            let saved = serde_json::to_value(engine.snapshot()).unwrap();
            let mut engine = Engine::restore(serde_json::from_value(saved).unwrap(), &registry);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 10 }),
                StepResult::Idle
            );
            let game = engine.committed();
            assert_eq!(game.players[0].battle.len(), if valid { 2 } else { 1 });
            assert_eq!(game.next_iid, if valid { 101 } else { 100 });
            assert_eq!(game.next_cid, before_cid + u64::from(valid));
            assert_eq!(
                engine
                    .events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::Played { .. })),
                valid
            );
            assert!(game.result.is_none());
            for viewer in [0, 1] {
                assert!(player_view(game, viewer, &registry).is_ok());
            }
        }
    }
}
