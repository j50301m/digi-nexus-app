use super::*;

/// Where the top card of a bounced field instance goes (the only difference between
/// [`Op::ReturnToHand`] and [`Op::ReturnToDeckBottom`]).
#[derive(Clone, Copy)]
enum TopDest {
    Hand,
    DeckBottom,
    /// M8 (BT24-061): the deck TOP (`Vec` tail — the next draw).
    DeckTop,
}

#[derive(Clone, Copy)]
pub(super) enum FieldDestination {
    Hand,
    Deck { top: bool },
    Security { top: bool, face_up: bool },
    Under { host: Iid },
}

impl FieldDestination {
    fn operation(self, iid: Iid) -> Op {
        match self {
            Self::Hand => Op::ReturnToHand { iid },
            Self::Deck { top } => Op::ReturnToDeckBottom { iid, top },
            Self::Security { top, face_up } => Op::FieldToSecurity { iid, top, face_up },
            Self::Under { host } => Op::PlaceUnderAsDigivolution { source: iid, host },
        }
    }
    fn leave_kind(self) -> LeaveKind {
        match self {
            Self::Hand | Self::Deck { .. } => LeaveKind::ReturnedToHandOrDeck,
            Self::Security { .. } => LeaveKind::MovedToSecurity,
            Self::Under { .. } => LeaveKind::PlacedUnderCard,
        }
    }
}

pub(super) struct UnderPlacementExtras {
    pub order: PlacementOrder,
    pub slots: Vec<(ZoneId, usize)>,
    pub preference: Vec<CardRefId>,
    pub requested: usize,
}

impl<'a> Sim<'a> {
    fn apply_simultaneous(
        &mut self,
        batch: Simultaneous,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let reports = match batch {
            Simultaneous::PlaceDigivolutionCardsOnSecurity {
                host,
                cards,
                bottom,
                order,
            } => {
                let requested = cards.len();
                let stack_indices = cards
                    .into_iter()
                    .filter(|card| card.host == host)
                    .filter_map(|card| card.resolve(self.game))
                    .collect();
                let actual = self.place_digivolution_cards_on_security(
                    host,
                    stack_indices,
                    bottom,
                    source,
                    controller,
                    generation,
                    order,
                )?;
                vec![if requested == 1 {
                    actual.into_iter().next().map_or(OpReport::Failed, |moved| {
                        OpReport::moved_to(moved.destination, moved.public_card)
                    })
                } else {
                    OpReport::dv_removed(host, requested, actual.len())
                }]
            }
            Simultaneous::StagePlayCardsUnder {
                player,
                cards,
                order,
            } => {
                vec![self.stage_play_cards_together(
                    player, cards, source, controller, generation, order,
                )?]
            }
            Simultaneous::SkipNextUnsuspend { targets } => {
                self.skip_unsuspends_together(&targets, source, controller, generation)?
            }
            Simultaneous::Restrict {
                targets,
                restriction,
                duration,
            } => self.restrict_together(
                &targets,
                restriction,
                duration,
                source,
                controller,
                generation,
            )?,
            Simultaneous::MoveStackTops {
                targets,
                count,
                destination,
            } => {
                self.move_stack_tops(&targets, count, destination, source, controller, generation)?
            }
            Simultaneous::ReturnCardsToDeckTop {
                player,
                cards,
                order,
            } => self.return_cards_to_deck_top(player, cards, source, controller, order)?,
            Simultaneous::ReturnTrashToDeck {
                selections,
                bottom,
                order,
            } => {
                vec![
                    self.return_trash_to_deck_together(
                        selections, bottom, source, controller, order,
                    )?,
                ]
            }
            Simultaneous::TrashHands { selections } => {
                self.trash_hands_together(selections, generation)?
            }
            Simultaneous::ModifyDp {
                targets,
                delta,
                duration,
            } => {
                self.modify_dp_together(&targets, delta, duration, source, controller, generation)?
            }
            Simultaneous::LinkWithoutPaying { placements } => {
                self.link_cards_together(placements, source, controller, generation)?
            }
            Simultaneous::TrashSecurity { targets } => {
                self.trash_security_together(&targets, generation)?
            }
            Simultaneous::TrashOptions { targets } => self.apply_protected_together(
                &targets,
                source,
                controller,
                generation,
                |iid| Op::TrashOptionInBattle { iid },
                |sim, allowed| sim.trash_battle_options_together(allowed, generation),
            )?,
            Simultaneous::TrashDigivolution(trash) => {
                return self.trash_digivolution_together(trash, source, controller, generation);
            }
            Simultaneous::PlaceCardsUnder { host, cards, order } => {
                self.place_cards_under_together(host, cards, source, controller, generation, order)?
            }
            Simultaneous::PlayWithoutPaying {
                sources,
                trigger_on_play,
                enters_suspended,
                then_grant,
            } => {
                let grant = self.read_query(|reader| {
                    reader.prepare_keyword_grant(then_grant, source, controller)
                })?;
                self.play_without_paying_together(
                    sources,
                    trigger_on_play,
                    enters_suspended,
                    grant,
                    source,
                    controller,
                    generation,
                )?
            }

            Simultaneous::DeDigivolve { targets, max } => {
                self.de_digivolve_together(&targets, max, source, controller, generation)?
            }
            Simultaneous::Delete { targets } => self.delete_together(
                &targets,
                Cause::Effect,
                Some(controller),
                source,
                generation,
            )?,
            Simultaneous::Suspend { targets } => {
                self.suspend_together(&targets, source, controller, generation)?
            }
            Simultaneous::Unsuspend { targets } => self.apply_protected_together(
                &targets,
                source,
                controller,
                generation,
                |iid| Op::Unsuspend { iid },
                |sim, allowed| sim.unsuspend_together(allowed, generation, true),
            )?,
            Simultaneous::ReturnToHand { targets } => self.move_field_together(
                &targets,
                FieldDestination::Hand,
                source,
                controller,
                generation,
            )?,
            Simultaneous::ReturnToDeck { targets, top } => self.move_field_together(
                &targets,
                FieldDestination::Deck { top },
                source,
                controller,
                generation,
            )?,
            Simultaneous::FieldToSecurity {
                targets,
                top,
                face_up,
            } => self.move_field_together(
                &targets,
                FieldDestination::Security { top, face_up },
                source,
                controller,
                generation,
            )?,
            Simultaneous::PlaceUnder { targets, host } => self.move_field_together(
                &targets,
                FieldDestination::Under { host },
                source,
                controller,
                generation,
            )?,
        };
        if self.game.result.is_some() {
            return Ok(OpReport::Simultaneous {
                members: reports,
                complete: false,
            });
        }
        Ok(OpReport::simultaneous(reports))
    }

    /// Check each yes/no member before committing one simultaneous change.
    pub(super) fn apply_protected_together(
        &mut self,
        targets: &[Iid],
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
        member: impl Fn(Iid) -> Op,
        commit: impl FnOnce(&mut Self, &[Iid]) -> Result<Vec<OpReport>, NeedDecision>,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let mut allowed = Vec::new();
        for &iid in targets {
            if self.game.result.is_some() {
                break;
            }
            if !allowed.contains(&iid)
                && !matches!(
                    self.checkpoint(&member(iid), source, controller, generation)?,
                    Checked::DidNotRun(_)
                )
            {
                allowed.push(iid);
            }
        }
        if self.game.result.is_some() {
            return Ok(vec![OpReport::Failed; targets.len()]);
        }
        let reports = commit(self, &allowed)?;
        let mut results: Vec<_> = allowed.into_iter().zip(reports).collect();
        Ok(targets
            .iter()
            .map(|iid| {
                results
                    .iter()
                    .position(|(member, _)| member == iid)
                    .map(|index| results.remove(index).1)
                    .unwrap_or(OpReport::Failed)
            })
            .collect())
    }

    pub(super) fn return_to_hand_by_rule(
        &mut self,
        iid: Iid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.return_battle_card(iid, TopDest::Hand, None, None, generation)
            .map(|report| report.took())
    }

    fn return_battle_card(
        &mut self,
        iid: Iid,
        dest: TopDest,
        by_player: Option<Pid>,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        if !self.prepare_battle_move(iid, by_player, LeaveKind::ReturnedToHandOrDeck, generation)? {
            return Ok(OpReport::Failed);
        }
        if let Some(controller) = by_player {
            let op = match dest {
                TopDest::Hand => Op::ReturnToHand { iid },
                _ => Op::ReturnToDeckBottom {
                    iid,
                    top: matches!(dest, TopDest::DeckTop),
                },
            };
            if matches!(
                self.checkpoint(&op, source, controller, generation)?,
                Checked::DidNotRun(_)
            ) {
                return Ok(OpReport::Failed);
            }
        }
        self.commit_return_battle_card(iid, dest, by_player, generation)
    }

    pub(super) fn move_field_together(
        &mut self,
        targets: &[Iid],
        destination: FieldDestination,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        self.move_field_with_under_cards(targets, destination, source, controller, generation, None)
    }

    pub(super) fn move_field_with_under_cards(
        &mut self,
        targets: &[Iid],
        destination: FieldDestination,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
        mut extra: Option<UnderPlacementExtras>,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let mut placement_origin = self.capture_under_placement_origin(source, controller)?;
        let loose_copies: Vec<_> = extra
            .as_ref()
            .into_iter()
            .flat_map(|e| &e.slots)
            .filter_map(|&(zone, index)| {
                super::zone_exit::card_ref_at(self.game, zone, index).map(|id| (zone, id))
            })
            .collect();
        let mut allowed = Vec::new();
        for &iid in targets {
            let op = destination.operation(iid);
            if !allowed.contains(&iid)
                && self.field_destination_allowed(iid, destination, source, controller)
                && self.battle_move_allowed(iid)?
                && !matches!(
                    self.checkpoint(&op, source, controller, generation)?,
                    Checked::DidNotRun(_)
                )
            {
                allowed.push(iid);
            }
        }
        let prevented = self.prevent_leaves(
            &allowed,
            None,
            Some(controller),
            false,
            destination.leave_kind(),
            generation,
        )?;
        if self.game.result.is_some() {
            return Ok(vec![OpReport::Failed; targets.len()]);
        }
        let mut departures = Vec::new();
        for (&iid, &prevented) in allowed.iter().zip(&prevented) {
            if prevented {
                self.refuse(Some(iid), FailReason::Prevented);
                continue;
            }
            let op = destination.operation(iid);
            if self.field_destination_allowed(iid, destination, source, controller)
                && self.battle_move_allowed(iid)?
                && !matches!(
                    self.checkpoint(&op, source, controller, generation)?,
                    Checked::DidNotRun(_)
                )
            {
                departures.push(Departure {
                    iid,
                    by_player: Some(controller),
                    battle: false,
                    kind: destination.leave_kind(),
                    facts: self.capture_card_at_event(iid)?,
                });
            }
        }
        // A leave replacement can shift a loose source; never substitute the new occupant.
        if let Some(extra) = &mut extra {
            extra.slots = loose_copies
                .into_iter()
                .filter_map(|(zone, id)| {
                    (0..super::zone_exit::zone_len(self.game, zone).unwrap_or(0))
                        .find(|&i| super::zone_exit::card_ref_at(self.game, zone, i) == Some(id))
                        .map(|i| (zone, i))
                })
                .collect();
        }
        let mut plans: Vec<(usize, ZoneId, (ZoneId, usize))> = Vec::new();
        if let Some(extra) = &extra
            && let FieldDestination::Under { host } = destination
        {
            for &(zone, index) in &extra.slots {
                self.disclose_cards(zone, &[index], Recipients::Public)?;
                if let Some(id) = super::zone_exit::card_ref_at(self.game, zone, index) {
                    let position = extra
                        .preference
                        .iter()
                        .position(|c| c.cid == id.cid)
                        .unwrap_or(usize::MAX);
                    plans.push((
                        position,
                        ZoneId::Under(host, UnderPile::Stack),
                        (zone, index),
                    ));
                }
            }
        }
        for departure in &departures {
            let iid = departure.iid;
            let Some((owner, _, _)) = self.find_field_instance(iid) else {
                continue;
            };
            let requested = match destination {
                FieldDestination::Hand => ZoneId::Hand(owner),
                FieldDestination::Deck { .. } => ZoneId::Deck(owner),
                FieldDestination::Security { .. } => ZoneId::Security(owner),
                FieldDestination::Under { host } => ZoneId::Under(host, UnderPile::Stack),
            };
            let Some(zone) = self.field_card_destination(iid, requested) else {
                continue;
            };
            if matches!(zone, ZoneId::Hand(_) | ZoneId::Trash(_)) {
                continue;
            }
            let from = ZoneId::Under(iid, UnderPile::Stack);
            if let Some(index) =
                super::zone_exit::zone_len(self.game, from).and_then(|n| n.checked_sub(1))
            {
                let id = super::zone_exit::card_ref_at(self.game, from, index);
                let position = extra
                    .as_ref()
                    .and_then(|e| {
                        e.preference
                            .iter()
                            .position(|c| id.is_some_and(|id| c.cid == id.cid))
                    })
                    .or_else(|| targets.iter().position(|t| *t == iid))
                    .unwrap_or(usize::MAX);
                plans.push((position, zone, (from, index)));
            }
        }
        plans.sort_by_key(|(position, _, _)| *position);
        let mut orders = Vec::new();
        for &(_, zone, _) in &plans {
            if orders.iter().any(|(z, _)| *z == zone) {
                continue;
            }
            let order_destination = match zone {
                ZoneId::EggDeck(p)
                    if matches!(destination, FieldDestination::Deck { top: true }) =>
                {
                    PlacementDestination::EggDeckTop(p)
                }
                ZoneId::EggDeck(p) => PlacementDestination::EggDeckBottom(p),
                ZoneId::Deck(p) if matches!(destination, FieldDestination::Deck { top: true }) => {
                    PlacementDestination::DeckTop(p)
                }
                ZoneId::Deck(p) => PlacementDestination::DeckBottom(p),
                ZoneId::Security(p) => PlacementDestination::Security(p),
                _ => PlacementDestination::Under,
            };
            let slots = plans
                .iter()
                .filter(|(_, z, _)| *z == zone)
                .map(|(_, _, slot)| *slot)
                .collect();
            orders.push((
                zone,
                self.resolve_placement_copies(
                    slots,
                    controller,
                    source,
                    order_destination,
                    extra
                        .as_ref()
                        .map_or(PlacementOrder::Choose, |extra| extra.order),
                )?,
            ));
        }
        // §4-19-5: simultaneous Overflow starts with the turn player.
        departures.sort_by_key(|d| d.facts.as_ref().is_none_or(|f| f.owner != self.game.turn));
        self.atomic_step(|sim| {
            let mut committed = Vec::new();
            let mut members = Vec::new();
            let mut returned = Vec::new();
            let mut hand_added = [0; 2];
            let mut security_added: [Vec<CardId>; 2] = [Vec::new(), Vec::new()];
            let mut under_added = Vec::new();
            let mut hidden_under = 0;
            let mut extra_report = None;
            if let Some(extra) = &extra {
                let cards = if let FieldDestination::Under { host } = destination {
                    if sim.find_field_instance(host).is_some() {
                        for &(zone, index) in &extra.slots {
                            sim.disclose_cards(zone, &[index], Recipients::Public)?;
                        }
                        let cards = sim.take_placement_slots(&extra.slots);
                        for (zone, card, known) in &cards {
                            if let ZoneId::Under(source, UnderPile::Links) = zone {
                                let to = sim.read_query(|reader| reader.dp(*source))?;
                                sim.events.push(ClientEvent::DpChanged {
                                    card: sim.card_ref(*source),
                                    to,
                                });
                            }
                            sim.insert_known_stack_card(
                                host,
                                0,
                                StackCard::up(card.clone()),
                                *known,
                            );
                            sim.events.push(ClientEvent::DigivolutionAdded {
                                from: None,
                                host: sim.card_ref(host),
                                card: CardRef::named(card.number().clone()),
                            });
                            under_added.push(card.clone());
                        }
                        cards.len()
                    } else {
                        0
                    }
                } else {
                    0
                };
                extra_report = Some(OpReport::counted(
                    CountSubject::Cards,
                    cards,
                    cards == extra.requested,
                ));
            }
            for departure in departures {
                let moved = match destination {
                    FieldDestination::Hand => {
                        sim.move_returned_card(departure.iid, TopDest::Hand)?
                    }
                    FieldDestination::Deck { top } => sim.move_returned_card(
                        departure.iid,
                        if top {
                            TopDest::DeckTop
                        } else {
                            TopDest::DeckBottom
                        },
                    )?,
                    FieldDestination::Security { top, face_up } => {
                        let moved = sim.move_field_to_security(departure.iid, top, face_up)?;
                        if let Some(ref moved) = moved
                            && let Some(MoveDestination::Zone(ZoneId::Security(owner))) =
                                moved.destination
                            && let Some(cards) = security_added.get_mut(owner)
                        {
                            cards.push(moved.card.number().clone());
                        }
                        moved
                    }
                    FieldDestination::Under { host } => {
                        let moved = sim.move_field_under(departure.iid, host)?;
                        if let Some((ref moved, face_down)) = moved
                            && matches!(
                                moved.destination,
                                Some(MoveDestination::Zone(ZoneId::Under(_, _)))
                            )
                        {
                            if let Some(facts) = &departure.facts {
                                placement_origin.field_tops.push(facts.clone());
                            }
                            if face_down {
                                hidden_under += 1;
                            } else {
                                under_added.push(moved.card.clone());
                            }
                        }
                        moved.map(|(moved, _)| moved)
                    }
                };
                if let Some(ref moved) = moved {
                    if let Some(MoveDestination::Zone(ZoneId::Hand(owner))) = moved.destination {
                        hand_added[owner] += 1;
                    }
                    if let MoveDestination::Zone(ZoneId::Hand(owner)) = moved.requested
                        && moved.fulfills()
                    {
                        returned.push(ReturnedCard {
                            iid: departure.iid,
                            owner,
                            card: moved.card.number().clone(),
                            facts: departure.facts.clone(),
                        });
                    }
                }
                let report = if moved.as_ref().is_some_and(|m| m.fulfills()) {
                    OpReport::LeftField {
                        iid: departure.iid,
                        facts: departure.facts.clone().map(Box::new),
                    }
                } else {
                    OpReport::Failed
                };
                committed.push((departure.iid, report));
                if moved.is_some() {
                    members.push(departure);
                }
            }
            for (zone, copies) in orders {
                sim.arrange_placed_cards(zone, &copies);
            }
            sim.publish_hand_returns(returned, hand_added, true, generation)?;
            if let FieldDestination::Security { face_up, .. } = destination {
                let members: Vec<_> = security_added
                    .into_iter()
                    .enumerate()
                    .filter(|(_, cards)| !cards.is_empty())
                    .map(|(player, cards)| (player, SecurityAdd::placed(face_up, cards)))
                    .collect();
                if !members.is_empty() {
                    sim.emit_trigger(Event::CardAddedToSecurity { members }, generation)?;
                }
            }
            if let FieldDestination::Under { host } = destination
                && (!under_added.is_empty() || hidden_under != 0)
            {
                sim.emit_under_placed_for_host_faced(
                    host,
                    controller,
                    under_added,
                    hidden_under,
                    false,
                    generation,
                    placement_origin.clone(),
                )?;
            }
            if !members.is_empty() {
                sim.emit_trigger(Event::LeftBattle { members }, generation)?;
            }
            let mut reports: Vec<_> = targets
                .iter()
                .map(|iid| {
                    committed
                        .iter()
                        .position(|(i, _)| i == iid)
                        .map(|index| committed.remove(index).1)
                        .unwrap_or(OpReport::Failed)
                })
                .collect();
            reports.extend(extra_report);
            Ok(reports)
        })
    }

    fn field_destination_allowed(
        &mut self,
        iid: Iid,
        destination: FieldDestination,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> bool {
        match destination {
            FieldDestination::Security { .. }
                if source.is_some() && self.cant_add_security_by_effect(controller) =>
            {
                self.refuse(None, FailReason::PlayerLocked);
                false
            }
            FieldDestination::Under { host }
                if iid == host || self.find_field_instance(host).is_none() =>
            {
                self.refuse(Some(host), FailReason::NotEligible);
                false
            }
            _ => true,
        }
    }

    fn commit_return_battle_card(
        &mut self,
        iid: Iid,
        dest: TopDest,
        by_player: Option<Pid>,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let facts = self.capture_card_at_event(iid)?;
        let moved = self.commit_battle_move(
            iid,
            by_player,
            LeaveKind::ReturnedToHandOrDeck,
            generation,
            |sim| sim.move_returned_card(iid, dest),
        )?;
        if let Some(ref moved) = moved
            && let MoveDestination::Zone(ZoneId::Hand(owner)) = moved.requested
            && moved.fulfills()
        {
            let mut hand_added = [0; 2];
            if moved.destination == Some(MoveDestination::Zone(ZoneId::Hand(owner))) {
                hand_added[owner] = 1;
            }
            self.publish_hand_returns(
                vec![ReturnedCard {
                    iid,
                    owner,
                    card: moved.card.number().clone(),
                    facts: facts.clone(),
                }],
                hand_added,
                by_player.is_some(),
                generation,
            )?;
        }
        Ok(if moved.is_some_and(|m| m.fulfills()) {
            OpReport::LeftField {
                iid,
                facts: facts.map(Box::new),
            }
        } else {
            OpReport::Failed
        })
    }

    fn publish_hand_returns(
        &mut self,
        members: Vec<ReturnedCard>,
        hand_added: [usize; 2],
        by_effect: bool,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        // §15-1-9/10: redirected returns satisfy return conditions, but do not grow a hand.
        self.enqueue_card_returned_to_hand_triggers(members, generation)?;
        if by_effect {
            for (owner, count) in hand_added.into_iter().enumerate() {
                if count > 0 {
                    self.enqueue_card_added_to_hand_triggers(owner, count, generation)?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn field_card_destination(&self, iid: Iid, requested: ZoneId) -> Option<ZoneId> {
        let (owner, _, _) = self.find_field_instance(iid)?;
        let zone = ZoneId::Under(iid, UnderPile::Stack);
        let index = super::zone_exit::zone_len(self.game, zone)?.checked_sub(1)?;
        let top = super::zone_exit::card_at(self.game, zone, index)?;
        let definition = self.registry.get(top);
        if definition.is_some_and(|d| d.token) {
            return None;
        }
        if !matches!(requested, ZoneId::Under(_, _))
            && definition.is_some_and(|d| d.card_type == CardType::DigiEgg)
        {
            Some(ZoneId::EggDeck(owner))
        } else {
            Some(requested)
        }
    }

    fn move_returned_card(
        &mut self,
        iid: Iid,
        dest: TopDest,
    ) -> Result<Option<BattleMove>, NeedDecision> {
        let Some((p, ix)) = self.find_instance(iid) else {
            return Ok(None);
        };
        let destination = self.field_card_destination(
            iid,
            match dest {
                TopDest::Hand => ZoneId::Hand(p),
                _ => ZoneId::Deck(p),
            },
        );
        let egg = destination == Some(ZoneId::EggDeck(p));
        if destination == Some(ZoneId::Deck(p)) && !self.deck_accepts_insertion(p) {
            return Ok(None);
        }
        let known = self.top_known(iid);
        let mut inst = self.remove_battle_instance(p, ix, PileExit::DiscloseUnder)?;
        let mut stack = std::mem::take(&mut inst.stack);
        let Some(top) = stack.pop() else {
            return Ok(None);
        };
        let moved = BattleMove {
            card: top.card.clone(),
            requested: MoveDestination::Zone(match dest {
                TopDest::Hand => ZoneId::Hand(p),
                _ => ZoneId::Deck(p),
            }),
            destination: destination.map(MoveDestination::Zone),
        };
        if let Some(zone) = destination {
            let to = match zone {
                ZoneId::EggDeck(_) => Zone::EggDeck,
                ZoneId::Hand(_) => Zone::Hand,
                _ if matches!(dest, TopDest::DeckTop) => Zone::DeckTop,
                _ => Zone::DeckBottom,
            };
            self.events.push(ClientEvent::LeftField {
                reason: Some(LeaveReason::EffectMove),
                card: CardRef {
                    iid: Some(iid),
                    card: (!top.face_down).then(|| top.card.number().clone()),
                },
                to,
                attack_id: self.current_attack_id(),
            });
            self.on_card_leaves_field(&top.card, p);
            let index =
                if matches!(dest, TopDest::DeckBottom) || (egg && matches!(dest, TopDest::Hand)) {
                    0
                } else {
                    usize::MAX
                };
            self.insert_routed_card(
                match dest {
                    TopDest::Hand => ZoneId::Hand(p),
                    _ => ZoneId::Deck(p),
                },
                zone,
                index,
                top.card,
                known,
            );
        } else {
            self.game.note_placement(
                &top.card,
                PlacementZone::from_zone(
                    match dest {
                        TopDest::Hand => ZoneId::Hand(p),
                        _ => ZoneId::Deck(p),
                    },
                    p,
                ),
                true,
            );
        }
        self.trash_left_under_cards(p, stack.into_iter().map(|c| c.card).collect(), inst.links);
        Ok(Some(moved))
    }

    /// Explicit breeding-area removal; no ordinary battle-area triggers observe it.
    fn remove_breeding_digimon_by_effect(
        &mut self,
        iid: Iid,
        delete: bool,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            let Some((p, zone, ix)) = sim.find_field_instance(iid) else {
                sim.refuse(Some(iid), FailReason::Gone);
                return Ok(false);
            };
            if zone != FieldZone::Breeding {
                sim.refuse(Some(iid), FailReason::NotEligible);
                return Ok(false);
            }
            let protected = sim.read_query(|reader| {
                reader.immune_to_current_effect(iid, source, controller)
                    || if delete {
                        reader.protected_from_deletion(iid, Cause::Effect, Some(controller))
                    } else {
                        reader
                            .collect_modifiers(iid)
                            .contains(&Modifier::Immune(Immunity::TrashByEffects))
                    }
            })?;
            if protected {
                sim.refuse_immune(iid, source);
                return Ok(false);
            }
            if delete {
                let inst = sim.remove_breeding_instance(p, ix, PileExit::Disclose)?;
                sim.events.push(ClientEvent::Deleted {
                    dp_explanation: None,
                    card: CardRef {
                        iid: Some(iid),
                        card: inst.top().cloned(),
                    },
                    cause: Cause::Effect,
                    by: source.map(|source| source.card.to_owned()),
                    attack_id: sim.current_attack_id(),
                    by_cards: Vec::new(),
                });
                sim.trash_whole_stack(p, inst.stack, inst.links);
            } else {
                sim.trash_breeding_pile(p, ix)?;
            }
            Ok(true)
        })
    }

    // ── apply ops ──

    /// Apply a batch of ops. `source` is the card whose effect produced them (`Some` for an
    /// effect's ops via [`Sim::apply_effect_ops`], `None` for engine/rule-driven ops) — threaded to
    /// `apply_op` for the §15-1-3 narrow immunity check and the G1 memory-gain lock, never read
    /// for anything else.
    ///
    /// Returns the batch's [`Applied`] report — each op's own verdict, in op order — so a
    /// `Then` continuation / a `Prevent` cost gate can read what really happened. Callers that do
    /// not care simply drop it.
    pub(super) fn apply_sequence(
        &mut self,
        ops: Vec<Op>,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<Applied, NeedDecision> {
        let source = source.map(|src| {
            src.with_registered_box(self.registry)
                .with_source_fallback(self.board(self.game.turn), self.registry)
        });
        self.apply_sequence_with(ops, source, controller, generation, |sim, op| {
            sim.apply_op(op, source, controller, generation)
        })
    }

    /// Interpret context-local markers without splitting the original simultaneity
    /// frame, report positions, pause attribution or unknown-information rollback.
    pub(super) fn apply_sequence_with(
        &mut self,
        ops: Vec<Op>,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
        mut apply: impl FnMut(&mut Self, Op) -> Result<OpReport, NeedDecision>,
    ) -> Result<Applied, NeedDecision> {
        let mut result = Ok(());
        let mut applied = Applied::from_reports(Vec::new());
        for op in ops {
            // §1-2-6: a verdict ends processing before the next operation or its reads.
            if self.game.result.is_some() {
                break;
            }
            self.refresh_persistent_order()?;
            let frame = self.next_frame;
            self.next_frame += 1;
            self.apply_frames.push(frame);
            self.restrict_probe_pending();
            let before = self
                .probe
                .as_ref()
                .filter(|p| p.hidden_stop && p.after_answer(self.used))
                .map(|_| {
                    (
                        self.game.clone(),
                        self.events.len(),
                        self.refusals.len(),
                        self.notes.len(),
                        self.frames.len(),
                        self.fault.get(),
                        self.used,
                        self.loop_births.clone(),
                        self.loop_execution.checkpoint(),
                    )
                });
            // Record the player-facing fact after this op's application. `post_event` reads
            // the settled board; facts whose identity an op destroys (a field-leave: bounce /
            // return-to-deck / field→security) are emitted inside the op handler itself, where
            // it can confirm the move actually happened (an immune target no-ops and logs
            // nothing). Either way the log is a pure write-only observation that never feeds
            // back into resolution. If the op pauses, this `Sim` (and its partial log) is
            // dropped, so nothing ships early.
            self.loop_execution.record(|| {
                super::loop_execution::ExecutionFact::operation(self.game, &op, source, controller)
            });
            let observed = op.clone();
            let first_attack = self.game.next_attack_id;
            let cause = source
                .map(|src| self.capture_effect_event(src, controller))
                .transpose()?
                .map_or(PlacementCause::Rule, PlacementCause::Effect);
            let outcome = self
                .apply_with_placements(cause, generation, |sim| apply(sim, op))
                .and_then(|report| {
                    self.refresh_persistent_order()?;
                    Ok(report)
                });
            self.apply_frames.pop();
            if let Some(src) = source {
                for (_, attack) in &mut self.pending_effect_attacks {
                    attack.retain_cause(first_attack, self.registry, src, controller);
                }
            }
            if let Some(probe) = &mut self.probe
                && probe.hidden_exit
            {
                if probe.hidden_rollback_frame == Some(frame)
                    && let Some((
                        game,
                        events,
                        refusals,
                        notes,
                        frames,
                        fault,
                        used,
                        births,
                        execution,
                    )) = before
                {
                    *self.game = game;
                    self.loop_births = births;
                    self.loop_execution.rollback(execution);
                    self.events.truncate(events);
                    self.refusals.truncate(refusals);
                    self.notes.truncate(notes);
                    self.frames.truncate(frames);
                    self.fault.set(self.fault.get().or(fault));
                    self.used = used;
                    probe.hidden_rollback_frame = None;
                }
                // A child already handled its stop; ancestors retain its public prefix.
                result = Err(probe.pause(&PROBE_UNKNOWN));
                break;
            }
            let report = match outcome {
                Ok(report) => report,
                Err(mut e) => {
                    if let Some(src) = source {
                        PauseCause::new(src, controller, self.registry).stamp(&mut e.0);
                    }
                    result = Err(e);
                    break; // a pause: the draft unwinds whole (pop below keeps invariants tidy)
                }
            };
            self.loop_execution
                .record(|| super::loop_execution::ExecutionFact::result(&report));
            let event = self.post_event(&observed, &report);
            applied.push(report);
            if let Some(event) = event {
                self.events.push(event);
            }
        }
        // Frame: one op batch fully applied = one settled board (top-level batches only —
        // a nested batch's pop leaves the outer frame open and the mark is suppressed).
        // A paused batch marks nothing: the draft is discarded whole.
        result?;
        self.mark_settled();
        Ok(applied)
    }

    /// A [`ClientEvent`] read from the board AFTER `op` applied. Deletions are logged at
    /// the central deletion site instead (see [`Sim::delete`]); ops with no salient UI
    /// fact return `None`.
    pub(super) fn post_event(&self, op: &Op, report: &OpReport) -> Option<ClientEvent> {
        Some(match *op {
            Op::Draw { player, .. } => {
                let n = u8::try_from(report.count()).ok()?;
                if n == 0 {
                    return None;
                }
                ClientEvent::Drew { player, n }
            }
            // Op::GainMemory / Op::SetMemory: the `MemoryChanged` display fact is emitted inside
            // the op handler — and ONLY on a real marker move — so a G1-suppressed or no-change
            // gain logs nothing (handler-side emission).
            // Op::Suspend / Op::Unsuspend: the display fact is emitted at the single
            // transition point (`Sim::suspend` / `Sim::unsuspend`) — and ONLY on a real
            // transition — so no post-event here (it would double-emit, and would also
            // wrongly report a no-op re-suspend).
            // Op::ModifyDp: the `DpChanged` display fact is emitted inside `op_modify_dp` —
            // and ONLY when the modifier really lands — so a DP-less target, a printed "can't
            // have its DP reduced", or a vanished target logs nothing.
            // Op::SetBaseDp: C makes a base-DP change the same display fact, and it is
            // emitted inside `op_set_base_dp` for the same reason. Here it was written for every
            // dispatched op, so an override refused for "can't have its DP reduced" still told the
            // player "→ N DP" — with the number it already had.
            // Op::MoveToHand emits its Moved fact inside `apply_op` itself: per-card publicity
            // (a hidden deck / face-down security source must NOT name the card to the shared
            // event stream) is only known there, before the source zone forgets it.
            // Op::ToSecurityFromDeck / Op::ToSecurityFromTrash: the `Moved` fact is emitted INSIDE the
            // handler (only on the actually-added count) so an M4-suppressed (BT9-103) effect add logs
            // nothing — a `post_event` here would blindly report the requested move.
            _ => return None,
        })
    }

    /// Apply one op. `source` = the card whose effect produced this op (`None` for engine/rule
    /// ops); passed on to the §15-1-3 narrow immunity check (`immune_to_current_effect`), to
    /// `delete` for an effect deletion, and to the G1 memory-gain lock
    /// (`memory_gain_suppressed`). No other behaviour depends on it.
    ///
    /// Every arm reports what its op did ([`OpReport`]) — the exhaustive match here is the
    /// type-level guarantee that a NEW op cannot forget to say so. The verdict is the HANDLER's:
    /// an arm forwards what its handler returned (`OpReport::taken_if` over the handler's boolean,
    /// or the report itself) and never writes `Took` for it. The only arms that answer `Took`
    /// themselves are the turn-level flag / lock / schedule pushes, which no rule and no card can
    /// leave undone; the census in `sim/actual_operation_outcomes_tests.rs` is exhaustive over `Op` and says which.
    pub(super) fn apply_op(
        &mut self,
        op: Op,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        if let Some(attack) = op.attack_duration()
            && self.current_attack_id() != Some(attack)
        {
            self.refuse(None, FailReason::Gone);
            return Ok(OpReport::Failed);
        }
        if self.game.result.is_some() {
            return Ok(OpReport::Failed);
        }
        let cause = source
            .map(|source| self.capture_effect_event(source, controller))
            .transpose()?
            .map_or(PlacementCause::Rule, PlacementCause::Effect);
        self.apply_with_placements(cause, generation, |sim| {
            sim.execute_op(op, source, controller, generation)
        })
    }

    fn execute_op(
        &mut self,
        op: Op,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        #[cfg(test)]
        crate::trace::record("OP", source.as_ref().map(|s| s.traced()).as_deref(), &op);
        // Whether the target is protected is asked HERE, once, for every op — never by the code
        // below that performs one (`sim/checkpoint.rs`). A refused op never reaches its handler,
        // and reports what its caller reads rather than a verdict the caller has to interpret; a
        // partly-protected one reaches its handler REWRITTEN, so the handler performs an action
        // rather than filtering one.
        // `unannounced` is the third answer: the op happens in full, and the cards listed are the
        // ones the player is not told about (§15-15-5 — a dormant modifier has not happened yet).
        // Empty for all but the three timed-buff ops whose classification says so.
        // `open` is the fourth: the stack positions a digivolution-card trash may take, once
        // BT9-109's per-card guard and BT10-084's replacement have both been settled. Empty for
        // every op that takes nothing off a stack.
        let selected_cards = match &op {
            Op::TrashChosenDigivolution {
                iid,
                selected: Some(slots),
                ..
            } => {
                if slots.iter().any(|card| card.host != *iid) {
                    return Ok(OpReport::Failed);
                }
                Some(
                    slots
                        .iter()
                        .filter_map(|&slot| {
                            super::zone_exit::card_ref_at(
                                self.game,
                                ZoneId::Under(*iid, UnderPile::Stack),
                                slot.resolve(self.game)?,
                            )
                        })
                        .collect::<Vec<_>>(),
                )
            }
            _ => None,
        };
        let checked = self.checkpoint(&op, source, controller, generation)?;
        if self.game.result.is_some() {
            return Ok(OpReport::Failed);
        }
        let targets_reduced = matches!(&checked, Checked::RunInstead(..));
        let (op, unannounced, open) = match checked {
            Checked::Run(announcements) => (op, announcements, Vec::new()),
            Checked::RunInstead(rewritten, announcements) => {
                (*rewritten, announcements, Vec::new())
            }
            Checked::RunUnannounced(cards) => (op, cards, Vec::new()),
            Checked::RunOn(positions, announcements) => (op, announcements, positions),
            Checked::DidNotRun(report) => return Ok(report),
        };
        let mut report: OpReport = match op {
            Op::BeginSecurityReveal { player } => {
                self.begin_public_security_reveal(player, source, controller)?
            }
            Op::ReturnRevealedSecurity { card } => {
                self.return_public_security_reveal(card, source, controller)?
            }
            Op::BeginHandReveal { player, index } => {
                if player != controller || player >= 2 {
                    self.refuse(None, FailReason::Malformed);
                    OpReport::Failed
                } else {
                    self.begin_owned_hand_reveal(player, index)?
                }
            }
            Op::PlaceRevealedHandOnSecurity { card } => {
                self.place_revealed_hand_on_security(card, controller, generation)?
            }
            Op::BeginReveal { player, n } => {
                if player >= 2 {
                    self.refuse(None, FailReason::Malformed);
                    OpReport::Failed
                } else {
                    let batch = self.begin_owned_deck_reveal(player, n)?;
                    match self.game.owned_reveal(batch) {
                        Some(owned) => OpReport::RevealBatch {
                            batch: RevealBatch::new(batch),
                            revealed: owned.slots.len(),
                            complete: owned.slots.len() == usize::from(n),
                        },
                        None => OpReport::Failed,
                    }
                }
            }
            Op::InspectSecurity { player } => {
                if player != controller {
                    self.refuse(None, FailReason::Malformed);
                    return Ok(OpReport::Failed);
                }
                let handle = self.begin_security_inspection(player)?;
                match self.game.owned_reveal(handle) {
                    Some(batch) => OpReport::RevealBatch {
                        batch: RevealBatch::new(handle),
                        revealed: batch.slots.len(),
                        complete: true,
                    },
                    None => OpReport::Failed,
                }
            }
            Op::AddInspectedSecurityToHand { batch, index } => {
                self.add_inspected_security_to_hand(batch, index, controller, generation)?
            }
            Op::FinishSecurityInspection { batch } => {
                OpReport::taken_if(self.finish_security_inspection(batch.0, true))
            }
            Op::DigivolveInspectedSecurity {
                batch,
                index,
                target,
                payment,
            } => {
                OpReport::taken_if(self.digivolve_inspected_security(
                    batch, index, target, payment, source, generation,
                )?)
            }
            Op::PlayInspectedSecurity {
                batch,
                index,
                trigger_on_play,
                enters_suspended,
            } => self.play_owned_card(
                batch,
                index,
                Payment::WithoutPaying,
                true,
                trigger_on_play,
                enters_suspended,
                generation,
            )?,
            Op::ReturnRevealed {
                batch,
                to_top_offsets,
            } => self.return_owned_revealed(batch, &to_top_offsets, None, controller, source)?,
            Op::ReturnRevealedOrdered {
                batch,
                to_top_offsets,
                to_bottom_offsets,
            } => self.return_owned_revealed(
                batch,
                &to_top_offsets,
                Some(&to_bottom_offsets),
                controller,
                source,
            )?,
            Op::TrashRevealed { batch } => {
                if let Some(owned) = self.game.owned_deck_reveal(batch.0) {
                    let actual = owned.slots.iter().flatten().count();
                    self.finish_owned_deck_reveal(batch.0, Zone::Trash);
                    OpReport::counted(CountSubject::Cards, actual, true)
                } else {
                    self.refuse(None, FailReason::Gone);
                    OpReport::Failed
                }
            }
            Op::AddRevealedToHand { batch, offsets } => self.move_owned_revealed(
                batch,
                offsets,
                CardZone::Hand,
                controller,
                generation,
                source,
            )?,
            Op::TrashSelectedRevealed { batch, offsets } => self.move_owned_revealed(
                batch,
                offsets,
                CardZone::Trash,
                controller,
                generation,
                source,
            )?,
            Op::PlaceRevealedUnder {
                batch,
                offsets,
                host,
                below_top,
            } => self.place_owned_revealed_under(
                batch, offsets, host, below_top, false, controller, generation, source,
            )?,
            Op::PlaceRevealedOnSecurity { batch, offsets } => self.move_owned_revealed(
                batch,
                offsets,
                CardZone::Security,
                controller,
                generation,
                source,
            )?,
            Op::PlayRevealedCard {
                batch,
                offset,
                trigger_on_play,
                enters_suspended,
            } => self.play_owned_revealed(
                batch,
                offset,
                trigger_on_play,
                enters_suspended,
                generation,
            )?,
            Op::PlayRevealedCardWithPayment {
                batch,
                offset,
                payment,
                trigger_on_play,
                enters_suspended,
            } => self.play_owned_card(
                batch,
                offset.0,
                payment,
                false,
                trigger_on_play,
                enters_suspended,
                generation,
            )?,
            Op::DigivolveRevealed {
                batch,
                offset,
                target,
            } => OpReport::taken_if(
                self.digivolve_owned_revealed(batch, offset, target, generation)?,
            ),
            Op::Draw { player, n } => self.op_draw(player, n, source, generation)?,
            Op::GainMemory { player, delta } => self.op_gain_memory(player, delta, source),
            Op::SetMemory { player, value } => {
                OpReport::taken_if(self.op_set_memory(player, value, source)?)
            }
            Op::Simultaneous(batch) => {
                self.apply_simultaneous(batch, source, controller, generation)?
            }
            Op::Delete { iid } => self.delete_report(
                iid,
                Cause::Effect,
                Some(controller),
                source,
                generation,
                None,
            )?,
            Op::DeleteWithFacts { iid, read } => self.delete_report(
                iid,
                Cause::Effect,
                Some(controller),
                source,
                generation,
                Some(read),
            )?,
            Op::SuspendForDigisorption { iid } => {
                self.suspend_for_digisorption(iid, source, controller, generation)?
            }
            Op::Suspend { iid } => {
                // §15-1-3 ST13-14 (an opponent Digimon effect can't suspend an immune target) is
                // settled at the checkpoint, which refuses before this match. The block-cost /
                // Evade self-suspends call `self.suspend` directly rather than this op, so they
                // are outside that too, exactly as before. V3: `by_effect = true` — an
                // `Op::Suspend` is the one suspend route that is "an effect suspending" (ST18-05
                // Muchomon keys on it). took effect only on a REAL transition ("can't
                // suspend", or already suspended ⇒ nothing was suspended).
                // `Sim::suspend` records its own refusals (prohibition / already suspended / gone).
                let suspended = self.suspend(iid, generation, true)?;
                OpReport::taken_if(suspended)
            }
            Op::Unsuspend { iid } => {
                // M4: an EFFECT-driven unsuspend is also taxed (Q1597) — `unsuspend` may
                // pause for the tax gate, so thread the `?` (the op-apply loop is replay-safe).
                // V4: emits Event::Unsuspended on the transition.
                OpReport::taken_if(self.unsuspend(iid, generation)?)
            }
            Op::SwitchAttackTarget { target } => {
                let changed = self.set_current_target(target, generation)?;
                if changed {
                    self.announce_target_switch();
                }
                OpReport::taken_if(changed)
            }
            Op::EndTheAttack => OpReport::taken_if(self.op_end_the_attack()),
            Op::SkipNextUnsuspend { iid } => {
                OpReport::taken_if(self.op_skip_next_unsuspend(iid, source, controller)?)
            }
            Op::SkipNextUnsuspendIfDpAtMost { iid, max_dp } => OpReport::taken_if(
                self.op_skip_next_unsuspend_if_dp_at_most(iid, max_dp, source, controller)?,
            ),
            Op::SetNextUnsuspendPhaseLock {
                player,
                digimon_only,
                max_dp,
            } => OpReport::taken_if(self.op_set_next_unsuspend_phase_lock(
                player,
                digimon_only,
                max_dp,
                source,
                controller,
            )?),
            Op::AddTimedFieldRestriction {
                controller: aura_controller,
                restriction,
                side,
                recipient,
                duration,
            } => OpReport::taken_if(self.op_add_timed_field_restriction(
                aura_controller,
                restriction,
                side,
                recipient,
                duration,
                source,
                controller,
            )?),
            Op::GrantEffect {
                targets,
                source: program,
                effect_idx,
                expires,
            } => self.op_grant_effect(targets, program, effect_idx, expires, controller, source),
            Op::ModifyDp {
                iid,
                delta,
                duration,
            } => OpReport::taken_if(self.op_modify_dp(
                iid,
                delta,
                duration,
                source,
                controller,
                &unannounced,
            )?),
            Op::ModifyPlayCost {
                iid,
                delta,
                duration,
            } => OpReport::taken_if(
                self.op_modify_play_cost(iid, delta, duration, source, controller)?,
            ),
            Op::GrantKeyword {
                targets,
                keyword,
                duration,
            } => {
                self.op_grant_keyword(targets, keyword, duration, source, controller, &unannounced)?
            }
            Op::AddColor {
                targets,
                colors,
                duration,
            } => self.op_add_color(targets, colors, duration, source, controller)?,
            Op::ReturnToHand { iid } => {
                self.return_battle_card(iid, TopDest::Hand, Some(controller), source, generation)?
            }
            Op::ReturnToDeckBottom { iid, top } => self.return_battle_card(
                iid,
                if top {
                    TopDest::DeckTop
                } else {
                    TopDest::DeckBottom
                },
                Some(controller),
                source,
                generation,
            )?,
            Op::ToSecurityFromDeck { player, n } => {
                self.op_to_security_from_deck(player, n, source, controller, generation)?
            }
            Op::TrashTopDeck { player, n } => {
                self.op_trash_top_deck(player, n, source, controller, generation)?
            }
            Op::DeDigivolve { iid, max } => {
                // All three protection questions this arm used to be guarded by are settled at the
                // checkpoint, which refuses before this match is reached: M6 (BT11-069) "isn't
                // affected by ＜De-Digivolve＞ effects" — which is not source-scoped, so it also
                // stops the controller's own peel — §15-1-3 ST13-14 / M7 "an opponent
                // Digimon/Option effect can't affect it", and N5 (BT21-060) "their effects can't
                // trash this Digimon's stacked cards", which reaches a peel because Q4563 covers
                // the cards stacked above too.
                // `actual` = cards really peeled; a ＜De-Digivolve＞ that was not blocked took
                // effect even when §16-12 stopped it early. `controller` is the player §16-12
                // hands the declaration to. Q4563: a peel takes the cards stacked ABOVE and is
                // not "digivolution cards being trashed", so it reports under its own subject.
                let actual = self.op_de_digivolve(iid, max, controller)?;
                OpReport::peeled(iid, actual)
            }
            Op::MoveToHand {
                player,
                zone,
                indices,
            } => self.op_move_to_hand(player, zone, indices, source, controller, generation)?,
            Op::TrashFromHand { player, indices } => {
                self.op_trash_from_hand(player, indices, generation)?
            }
            Op::ModifySecurityDp {
                player,
                delta,
                duration,
            } => {
                self.op_modify_security_dp(player, delta, duration, controller, source);
                OpReport::Took
            }
            Op::PlayCardFromZone {
                player,
                zone,
                index,
                payment,
                trigger_on_play,
                then_grant,
                enters_suspended,
            } => {
                // `Played(iid)` for the new instance (a continuation reads it on the
                // post-op board, Q1494), `Failed` for a play-locked card that stayed in its zone.
                self.op_play_card_from_zone(
                    player,
                    zone,
                    index,
                    payment,
                    trigger_on_play,
                    then_grant,
                    enters_suspended,
                    source,
                    controller,
                    generation,
                )?
            }

            Op::SaveDigivolutionCardsUnderTamer {
                from,
                tamer,
                cards,
                order,
            } => self.op_save_digivolution_cards_under_tamer(
                from, tamer, cards, generation, source, controller, order,
            )?,
            Op::PlaceUnderTamerFromHand {
                tamer,
                hand_indices,
            } => self.op_place_under_tamer_from_hand(
                tamer,
                hand_indices,
                generation,
                source,
                controller,
            )?,
            Op::PlaceUnderTamerFacedownFromHand { tamer, hand_idx } => OpReport::taken_if({
                let placement_origin = self.capture_under_placement_origin(source, controller)?;
                self.op_place_under_tamer_facedown_from_hand(
                    tamer,
                    hand_idx,
                    generation,
                    placement_origin,
                )
            }?),
            Op::PlaceUnderTamerFacedownFromDeckTop { tamer } => OpReport::taken_if({
                let placement_origin = self.capture_under_placement_origin(source, controller)?;
                self.op_place_under_tamer_facedown_from_deck_top(
                    tamer,
                    generation,
                    placement_origin,
                )
            }?),
            Op::MoveThisBattleCardUnderTamerFacedown { iid, tamer } => OpReport::taken_if({
                let placement_origin = self.capture_under_placement_origin(source, controller)?;
                self.move_battle_card_under_tamer_facedown(
                    iid,
                    tamer,
                    controller,
                    generation,
                    placement_origin,
                )
            }?),
            Op::TrashUnderTamerFacedownBottom { tamer } => {
                let by = source
                    .map(|s| self.capture_effect_event(s, controller))
                    .transpose()?;
                OpReport::taken_if(
                    self.op_trash_under_tamer_facedown_bottom(tamer, by, generation)?,
                )
            }
            Op::TrashLinks {
                iid,
                amount,
                picked,
            } => self.op_trash_links(iid, amount, picked, generation, source)?,
            Op::TrashLinkAt { iid, index } => {
                OpReport::taken_if(self.op_trash_link_at(iid, index, generation)?)
            }
            Op::PlaceSelectedLinkUnder {
                source: from,
                index,
                host,
            } => OpReport::simultaneous(self.place_cards_under_together(
                host,
                vec![UnderCardPlacement::Link {
                    source: from,
                    index,
                }],
                source,
                controller,
                generation,
                PlacementOrder::Selected,
            )?),
            Op::PlaceLinkCardUnder { iid, picked } => OpReport::taken_if({
                let placement_origin = self.capture_under_placement_origin(source, controller)?;
                self.op_place_link_card_under(iid, picked, generation, placement_origin, source)
            }?),
            Op::TrashBottomDigivolution { iid, count } => {
                // `actual` = how many of the positions the checkpoint left open really went;
                // complete by the printing's own rule (§15-7-3 for a fixed N, "N or more" for
                // EX2-055's threshold, an empty pile for "all of them").
                let by = source
                    .map(|s| self.capture_effect_event(s, controller))
                    .transpose()?;
                let actual = self.op_trash_bottom_digivolution(iid, &open, by, generation)?;
                // §4-3-2: what the pile still holds below the active top.
                let left = self.find_instance(iid).map_or(0, |(p, i)| {
                    self.game.players[p].battle[i].stack.len().saturating_sub(1)
                });
                OpReport::counted(
                    CountSubject::DigivolutionCards { host: iid },
                    actual,
                    count.complete_with(actual, left),
                )
            }
            Op::TrashChosenDigivolution {
                iid,
                count,
                digiburst,
                selected: _,
            } => {
                let selected = selected_cards.map(|cards| {
                    self.find_instance(iid).map_or_else(Vec::new, |(p, ix)| {
                        let host = &self.game.players[p].battle[ix];
                        cards
                            .iter()
                            .filter_map(|id| {
                                host.stack
                                    .iter()
                                    .take(host.under_len())
                                    .position(|slot| slot.card.identity == *id)
                            })
                            .collect()
                    })
                });
                // The payment selects its exact amount before this operation (§15-7-3).
                let actual = self.op_trash_chosen_digivolution(
                    iid, count, digiburst, selected, &open, source, controller, generation,
                )?;
                let left = self.find_instance(iid).map_or(0, |(p, i)| {
                    self.game.players[p].battle[i].stack.len().saturating_sub(1)
                });
                OpReport::counted(
                    CountSubject::DigivolutionCards { host: iid },
                    actual,
                    count.complete_with(actual, left),
                )
            }
            Op::PlaceFacedownAsDigivolution {
                player,
                host,
                source: card_source,
            } => OpReport::taken_if(self.op_place_facedown_as_digivolution(
                player,
                host,
                card_source,
                controller,
                generation,
                source,
            )?),
            Op::TrashBottomFacedownDigivolution { iid } => {
                // Whole-stack immunity and a redirect are settled at the checkpoint; an empty pile
                // still means nothing was trashed here.
                let by = source
                    .map(|s| self.capture_effect_event(s, controller))
                    .transpose()?;
                OpReport::taken_if(self.op_trash_bottom_facedown_digivolution(iid, by, generation)?)
            }
            Op::PlayLinkCardAsDigimon { host, link_index } => {
                self.op_play_link_card_as_digimon(host, link_index, generation)?
            }
            Op::Restrict {
                iid,
                restriction,
                duration,
            } => OpReport::taken_if(self.op_restrict(
                iid,
                restriction,
                duration,
                source,
                controller,
                &unannounced,
            )?),
            Op::PlayUnderCardAsDigimon {
                card,
                payment,
                trigger_on_play,
                then_grant,
            } => {
                let host = card.host;
                let stack_index =
                    match self.selected_under_position(card, FailReason::NothingToActOn) {
                        Some(position) => position,
                        None => return Ok(OpReport::Failed),
                    };
                let grant = self.read_op_query(|reader| {
                    reader.prepare_keyword_grant(then_grant, source, controller)
                })?;
                self.play_under_card_as_digimon(
                    host,
                    stack_index,
                    payment,
                    trigger_on_play,
                    grant,
                    false,
                    generation,
                )?
            }
            Op::PlayUnderCardAsTamer { card, payment } => {
                let Some(position) = self.selected_under_position(card, FailReason::NothingToActOn)
                else {
                    return Ok(OpReport::Failed);
                };
                self.play_under_card_as_tamer(card.host, position, payment, generation)
            }?,
            Op::RouteRevealed {
                batch,
                routes,
                rest,
            } => self.route_owned_revealed(batch, routes, source, rest, controller, generation)?,

            Op::TrashSecurityTop { player, n } => {
                self.op_trash_security_top(player, n, generation)?
            }
            Op::TrashThisSecurityCardAt { player, index } => {
                OpReport::taken_if(self.trash_security_card_at(player, index, generation)?)
            }
            Op::PlaceThisSecurityCardUnder { card, host } => {
                if !self.decisions.can_use_card(
                    self.applying_read_root,
                    ZoneId::Security(card.owner),
                    card.reference,
                ) {
                    self.refuse(None, FailReason::Gone);
                    return Ok(OpReport::Failed);
                }
                let Some(index) = card.position(self.game, controller) else {
                    self.refuse(None, FailReason::Gone);
                    return Ok(OpReport::Failed);
                };
                let placement_origin = self.capture_under_placement_origin(source, controller)?;
                OpReport::taken_if(self.place_security_card_under(
                    card.owner,
                    index,
                    host,
                    controller,
                    generation,
                    placement_origin,
                )?)
            }
            Op::DnaDigivolve {
                hand_idx,
                sources,
                then,
            } => self.op_dna_digivolve(
                controller,
                hand_idx,
                sources,
                then,
                source.map_or(DecisionScope::default(), |s| s.decision_scope),
                generation,
            )?,
            Op::DnaDigivolveFromTrash { trash_idx, sources } => {
                self.op_dna_digivolve_from_trash(controller, trash_idx, sources, generation)?
            }
            Op::DnaDigivolveMixedZone {
                hand_index,
                sources,
            } => {
                // N4 (BT18-015/073 `[On Deletion]`): effect-driven DNA digivolve into a HAND
                // card fusing two battle-OR-trash sources (free; the executor re-validates the DnaReq
                // and no-ops on any mismatch). `generation` threads the resolving effect's ordering.
                OpReport::entered(
                    self.dna_digivolve_mixed_zone(controller, hand_index, sources, generation)?,
                )
            }
            Op::ToSecurityFromTrash {
                player,
                index,
                top,
                face_up,
            } => OpReport::taken_if(self.op_to_security_from_trash(
                player, index, top, face_up, source, controller, generation,
            )?),
            Op::ShuffleSecurity { player } => OpReport::taken_if(self.op_shuffle_security(player)),
            Op::InspectOwnTop { zone, prompt } => {
                self.inspect_own_top(zone, &prompt, controller, source)?
            }
            Op::RevealHandCard { player, index } => {
                if player != controller {
                    self.refuse(None, FailReason::Malformed);
                    return Ok(OpReport::Failed);
                }
                OpReport::taken_if(self.reveal_hand_card(player, index)?)
            }
            Op::RevealSecurityCard { player, index } => {
                OpReport::taken_if(self.reveal_security_card(player, index)?)
            }
            Op::SearchSecurityToHand {
                player,
                any_traits,
                card_type,
                prompt,
            } => {
                // Private inspection → selected public reveal → add to hand. The caller owns
                // the final shuffle. The private pick replays through the op-apply cursor.
                OpReport::taken_if(self.search_security_to_hand(
                    player,
                    super::security_ops::SecurityWant {
                        any_traits: &any_traits,
                        card_type,
                    },
                    &prompt,
                    controller,
                    generation,
                    source,
                )?)
            }
            Op::FieldToSecurity { iid, top, face_up } => {
                // Took effect iff the instance really left the field.
                let moved =
                    self.op_field_to_security(iid, top, face_up, source, controller, generation)?;
                OpReport::taken_if(moved)
            }
            Op::FlipSecurityFaceUp { player } => {
                OpReport::taken_if(self.op_flip_security_face_up(player, generation)?)
            }
            Op::FlipSecurityFaceDown { player } => {
                OpReport::taken_if(self.op_flip_security_face_down(player))
            }
            Op::AllowAttackUnsuspended {
                iid,
                scope,
                duration,
            } => OpReport::taken_if(
                self.op_allow_attack_unsuspended(iid, scope, duration, source, controller)?,
            ),
            Op::TrashOptionInBattle { iid } => OpReport::taken_if(
                self.trash_battle_options_together(&[iid], generation)?
                    .first()
                    .is_some_and(OpReport::took),
            ),
            Op::AddNextDigivolveDiscount { delta } => {
                // A8 ＜Delay＞ payload: a one-shot, this-turn digivolve-cost discount.
                self.game.next_digivolve_discount =
                    self.game.next_digivolve_discount.saturating_add(delta);
                OpReport::Took
            }
            Op::PlaceUnderAsDigivolution {
                source: place_source,
                host,
            } => {
                // Took effect iff the source really went under the host (a vanished
                // either is a no-op; a protected source or host never reaches the handler).
                self.place_under_as_digivolution(
                    place_source,
                    host,
                    source,
                    controller,
                    generation,
                )?
            }
            Op::MindLink { tamer, host } => {
                // A1 §16-28 (BT14-086/087): add the §16-28 "host has no Tamer under it"
                // precondition, then DELEGATE the move to the shared `place_under_as_digivolution`
                // (source = the Tamer, host = the Digimon). Fail-closed: a host that is not a battle
                // Digimon owned by `controller`, or already carries a Tamer under it, is a no-op (the
                // Tamer stays on the field). The card's own candidate filter applies the same gate;
                // re-checking here keeps the index-driven op from trusting a stale pick.
                let host_ok =
                    self.read_op_query(|reader| reader.mind_link_host_ok(host, controller))?;
                if !host_ok {
                    // The §16-28 gate is a shared `&self` predicate returning one boolean; the two
                    // shapes behind it are told apart here (`place_under_as_digivolution` records
                    // its own refusals when the gate passes).
                    let reason = if self.find_instance(host).is_none() {
                        FailReason::Gone
                    } else {
                        FailReason::NotEligible
                    };
                    self.refuse(Some(host), reason);
                }
                let linked = host_ok
                    && self
                        .place_under_as_digivolution(tamer, host, source, controller, generation)?
                        .took();
                OpReport::taken_if(linked)
            }

            Op::GrantImmunity {
                targets,
                immunity,
                duration,
            } => self.op_grant_immunity(
                targets,
                immunity,
                duration,
                TurnScope::Unmarked,
                source,
                controller,
            )?,
            Op::GrantImmunityDuring {
                targets,
                immunity,
                turn,
                duration,
            } => self.op_grant_immunity(targets, immunity, duration, turn, source, controller)?,
            Op::GrantSuppressCheckedOptionSecurity { targets, duration } => self
                .op_grant_suppress_checked_option_security(targets, duration, source, controller)?,
            Op::ReturnHandToDeckTop { player, index } => {
                OpReport::taken_if(self.op_return_hand_to_deck_top(player, index))
            }

            Op::ReturnDigiEggsToBottom {
                player,
                sources,
                count,
                order,
            } => self
                .op_return_digi_eggs_to_bottom(player, sources, count, controller, source, order)?,
            Op::PlaceCardsOnDeckBottom {
                player,
                cards,
                order,
            } => self.op_place_cards_on_deck_bottom(player, cards, source, controller, order)?,
            Op::PlaceOptionFromTrashInBattle { player, index } => {
                self.place_option_from_trash_in_battle(player, index, generation)?
            }
            Op::PlaceOptionFromHandInBattle { player, hand_index } => {
                self.place_option_from_hand_in_battle(player, hand_index, generation)?
            }
            Op::PlaceUnderOptionInBattle { card } => OpReport::taken_if({
                let Some(position) = self.selected_under_position(card, FailReason::NothingToActOn)
                else {
                    return Ok(OpReport::Failed);
                };
                self.place_under_option_in_battle(card.host, position, generation)
            }?),
            Op::ForceAttack {
                attacker,
                end_of_turn,
                suspend,
                digimon_only,
            } => {
                // A5: the granted "This Digimon attacks" — re-enter the shared attack flow (which
                // emits AttackDeclared and runs the whole §11 procedure). Pausable / replay-safe.
                // M9 (BT13-077): `end_of_turn` waives the §16-16 turn-end gate (the forced attack
                // resolves in the `[End of Opponent's Turn]` window). N8 (BT23-070 Q5342):
                // `suspend: false` = "attacks without suspending", declarable even while suspended.
                // M10 (BT24-051 Q5641): `digimon_only` drops the player from the pool.
                OpReport::taken_if(self.force_attack(
                    attacker,
                    end_of_turn,
                    suspend,
                    digimon_only,
                    generation,
                )?)
            }
            Op::BlastDigivolve {
                target,
                hand_index,
                payment,
            } => OpReport::taken_if(
                self.blast_digivolve(controller, target, hand_index, payment, source, generation)?,
            ),
            Op::BlastDnaDigivolve {
                hand_index,
                field_source,
                hand_source,
            } => {
                // (BT17-078): the DNA ＜Blast Digivolve＞ — a free, turn-gate-bypassing
                // DNA digivolve of one field Digimon + one hand card into the ACE in hand.
                OpReport::entered(self.blast_dna_digivolve(
                    controller,
                    hand_index,
                    field_source,
                    hand_source,
                    generation,
                )?)
            }
            Op::UseOptionFree {
                player,
                source,
                payment,
                used_to_security,
                waive_color,
            } => {
                // N3: re-enter the §9-1 option-use core (the `Op::ForceAttack` reentry pattern,
                // pausable / replay-safe). No phase/turn gate; A4: `Payment::PrintedCost` pays the
                // use cost − discount floor 0 (`WithoutPaying` = free). §4-22 colours bind UNLESS `waive_color` (M13,
                // BT10-039 "without meeting its color requirements") — re-validated fail-closed inside
                // the executor. M14 (BT10-041): `used_to_security` redirects the §9-1-5 used-Option
                // from the trash to security-top face-down.
                OpReport::taken_if(self.use_option_free(
                    player,
                    source,
                    payment,
                    used_to_security,
                    waive_color,
                    generation,
                )?)
            }
            Op::ActivateOptionSideMain { card } => {
                // D7 (BT25-104, Q6496/Q6497/Q6498): run the DUAL card's Option-side
                // `[Main]` directly — an Option-card effect but NOT a "use" (no cost, no
                // OptionUsed/WouldBeUsed, no §9-1-5 trash). Pausable (the ForceAttack reentry
                // pattern).
                OpReport::taken_if(self.activate_option_side_main(controller, card, generation)?)
            }
            Op::EndOfTurnAttack { attacker, suspend } => {
                // N11b (ST22-08): the OPTIONAL end-of-turn attack — same shared §11 flow under
                // `AttackFlags::END_OF_TURN` (turn-end gate waived, sickness NOT). G4 (BT12-083):
                // `suspend = false` uses `END_OF_TURN_NO_SUSPEND` (no declaration suspend + may
                // attack while suspended, Q4998). Pausable.
                OpReport::taken_if(self.end_of_turn_attack(
                    attacker,
                    suspend,
                    source.map_or(DecisionScope::default(), |s| s.decision_scope),
                    generation,
                )?)
            }
            Op::Blitz { attacker } => OpReport::taken_if(self.blitz_attack(
                attacker,
                source.map_or(DecisionScope::default(), |s| s.decision_scope),
                generation,
            )?),
            Op::OptionalDigimonAttack {
                attacker,
                scope,
                end_of_turn,
            } => {
                // M8 (BT4-090 Chaosmon) / M5 (BT11-107): the OPTIONAL granted attack —
                // `AttackFlags::NORMAL` (sickness NOT waived, Q1241), `scope`-restricted targets
                // (Digimon-only Q1243 / player-only Q2137), honouring the attacker's
                // `AttackUnsuspended` permission. N (BT17-084): `end_of_turn` swaps to
                // `AttackFlags::END_OF_TURN` (the §16-16 turn-end gate waived). Pausable / replay-safe.
                OpReport::taken_if(self.optional_granted_attack(
                    attacker,
                    scope,
                    end_of_turn,
                    source.map_or(DecisionScope::default(), |s| s.decision_scope),
                    generation,
                )?)
            }
            Op::BattleByEffect {
                attacker,
                target,
                comparison,
            } => {
                // C1 (BT25-020/057/058): the effect-initiated §14 battle — the
                // `Sim::battle` core only (no §11 attack shell). Deletions are `Cause::Battle`;
                // `WonBattle` + observers fire from the one battle emit point. Fail-closed on
                // either iid not being a distinct field Digimon.
                OpReport::taken_if(self.battle_by_effect(attacker, target, comparison, generation)?)
            }
            Op::TrashTopDigivolution { iid, count } => {
                // `actual` = how many of the open positions really went; complete iff
                // all `count` did.
                let by = source
                    .map(|s| self.capture_effect_event(s, controller))
                    .transpose()?;
                let actual = self.op_trash_top_digivolution(iid, &open, by, generation)?;
                OpReport::dv_removed(iid, count as usize, actual)
            }
            Op::TrashTopOfStack { iid } => {
                // Took effect iff a card really left the stack (immune / gone ⇒ not).
                let trashed = self.op_trash_top_of_stack(iid, source, controller, generation)?;
                OpReport::taken_if(trashed)
            }
            Op::PlaceOwnTopStackAsBottomDigivolution { iid } => OpReport::taken_if({
                let placement_origin = self.capture_under_placement_origin(source, controller)?;
                self.op_place_own_top_stack_as_bottom_digivolution(
                    iid,
                    controller,
                    generation,
                    placement_origin,
                )
            }?),
            Op::PlaceTopOfThisOnSecurityFacedown { iid } | Op::TopCardToSecurity { iid } => {
                OpReport::taken_if(
                    self.op_top_card_to_security(iid, source, controller, generation)?,
                )
            }
            Op::TrashDigivolutionAt {
                iid,
                stack_indices,
                count,
            } => {
                // `requested` = the cards the effect chose, which is the payload's own
                // size — a guard that leaves fewer open, or a Tactimon redirect (E-5)
                // that removes fewer leaves a fixed selected payment incomplete (§15-7-3).
                let requested = stack_indices.len();
                let by = source
                    .map(|s| self.capture_effect_event(s, controller))
                    .transpose()?;
                let actual = self.op_trash_digivolution_at(iid, &open, by, generation)?;
                match count {
                    Some(count) => {
                        let left = self.find_instance(iid).map_or(0, |(p, i)| {
                            self.game.players[p].battle[i].stack.len().saturating_sub(1)
                        });
                        OpReport::counted(
                            CountSubject::DigivolutionCards { host: iid },
                            actual,
                            count.complete_with(actual, left),
                        )
                    }
                    None => OpReport::dv_removed(iid, requested, actual),
                }
            }
            Op::DigivolveFromUnderTamer {
                target,
                card,
                payment,
            } => OpReport::taken_if({
                let Some(position) = self.selected_under_position(card, FailReason::NothingToPlace)
                else {
                    return Ok(OpReport::Failed);
                };
                self.digivolve_from_under_tamer(
                    target, card.host, position, payment, source, generation,
                )
            }?),
            Op::EffectDigivolveFromHand {
                controller,
                target,
                hand_index,
                payment,
                requirements,
                lines,
                line_cost_cap,
            } => OpReport::taken_if(self.effect_digivolve(
                controller,
                target,
                ZoneId::Hand(controller),
                hand_index,
                payment,
                &requirements,
                lines,
                line_cost_cap,
                source,
                generation,
            )?),
            Op::EffectDigivolveFromTrash {
                controller,
                target,
                trash_index,
                payment,
                requirements,
                lines,
                line_cost_cap,
            } => OpReport::taken_if(self.effect_digivolve(
                controller,
                target,
                ZoneId::Trash(controller),
                trash_index,
                payment,
                &requirements,
                lines,
                line_cost_cap,
                source,
                generation,
            )?),
            Op::DigivolveFromSecurity {
                target,
                sec_index,
                payment,
            } => {
                // A3b (BT14-033/093): digivolve `target` INTO its owner's security card at
                // `sec_index` — `payment` decides only whether the §2-3-5 digivolution cost is
                // paid; the requirements are re-validated via the shared settle either way (Q1740).
                OpReport::taken_if(
                    self.digivolve_from_security(target, sec_index, payment, source, generation)?,
                )
            }
            Op::AppFusionByEffect {
                player,
                target,
                source: fuse_source,
                link_from,
            } => {
                // S1 (BT21-084 Haru): effect-driven §8-4 app fusion — re-validate the
                // requirement via the un-gated matcher, then share the player path's mutation.
                // M17 (BT24-087): the into-card may come from the hand OR the trash.
                OpReport::taken_if(self.app_fusion_by_effect(
                    player,
                    fuse_source,
                    target,
                    link_from,
                    generation,
                )?)
            }
            Op::SpiritEvolveByEffect {
                controller,
                target,
                hand_index,
            } => {
                // S2 (BT21-091): effect-driven, cost-waived Spirit Evolution onto a Tamer.
                OpReport::taken_if(
                    self.spirit_evolve_by_effect(controller, target, hand_index, generation)?,
                )
            }
            Op::PlaceTrashCardsUnder {
                player,
                host,
                indices,
                below_top,
                order,
            } => {
                // Took effect iff the cards really went under the host.
                self.op_place_trash_cards_under(
                    player, host, indices, below_top, controller, generation, source, order,
                )?
            }
            Op::PlaceHandCardUnderAsDigivolution {
                host,
                hand_index,
                bottom,
            } => {
                // Took effect iff the card really went under the host.
                OpReport::taken_if({
                    let placement_origin =
                        self.capture_under_placement_origin(source, controller)?;
                    self.op_place_hand_card_under_as_digivolution(
                        host,
                        hand_index,
                        bottom,
                        controller,
                        generation,
                        placement_origin,
                    )
                }?)
            }
            Op::LinkCard {
                host,
                source,
                discount,
            } => {
                // L1-7b (ST22-12): link from the host owner's hand / the host's own
                // digivolution cards onto `host`, paying cost − discount (floor 0); the
                // §10-1 condition is re-validated fail-closed inside the executor. B1
                // the remainder cost opens the `WouldLink` window (may pause).
                OpReport::taken_if(self.link_card_with_payment(
                    host,
                    source,
                    Payment::PrintedCost { discount },
                    Some(controller),
                    generation,
                )?)
            }
            Op::LinkCardWithPayment {
                host,
                source,
                payment,
            } => OpReport::taken_if(self.link_card_with_payment(
                host,
                source,
                payment,
                Some(controller),
                generation,
            )?),
            // Handled specially inside `run_security_effect` (it owns the revealed card +
            // the "suppress trash" flag) and `use_option` (A8 place-in-battle, M8
            // place-face-up-on-security, L1-6 link-this-card, M9 place-under-Digimon);
            // reaching apply_op means there was no such context, so they are no-ops. A9
            // `DigivolveThisSecurityCard` is likewise owned by `security_check`.
            Op::PlayThisSecurityCard
            | Op::ReturnThisSecurityCard
            | Op::PlayThisSecurityCardEndOfBattle
            | Op::DeleteThisSecurityCardAtEndOfTurn
            | Op::PlaceThisOptionInBattle
            | Op::PlaceThisOptionUnderDigimon { .. }
            | Op::PlaceThisCardFaceUpOnSecurity
            | Op::PlaceThisCardFaceUpOnSecurityBottom
            | Op::PlaceThisCardFaceDownOnSecurity
            | Op::PlaceThisCardFaceDownOnSecurityBottom
            | Op::LinkThisCard { .. }
            | Op::DigivolveThisSecurityCard => {
                self.refuse(None, FailReason::NoContext);
                OpReport::Failed
            }
            Op::PlaySecurityCardSelf { player, index } => {
                self.op_play_security_card_self(player, index, generation)?
            }
            Op::CreateToken {
                player,
                token,
                count,
            } => self.create_tokens(player, &token, count, controller, generation)?,
            Op::GainMemoryAtEndOfTurn { player, delta } => {
                OpReport::taken_if(self.op_gain_memory_at_end_of_turn(player, delta, source)?)
            }
            Op::DeleteAtEndOfTurn { iid, duration } => {
                // M1 (BT6-087/088): SCHEDULE the deletion — no immediate delete, no event
                // yet. The card's `run` already gated on the §15-3/Q1474 security snapshot, so this
                // op pushes unconditionally. The queued iid is deleted at the genuine turn handover
                // (`Sim::apply_pending_eot_deletes`), where the normal delete path emits `Deleted`
                // and fires `[On Deletion]`. An out-of-range / gone iid is a no-op at drain time, so
                // it is never validated here (mirrors `Op::GainMemoryAtEndOfTurn`).
                // The scheduling effect's `controller` rides along, because the drain runs
                // a turn later with no other way to name the deletion's acting player (§15-1-3's
                // opponent-scoped deletion immunity keys on it).
                let by = source
                    .map(|source| self.capture_effect_event(source, controller))
                    .transpose()?;
                self.game.pending_eot_deletes.push(PendingEotDelete {
                    expires_turn: (duration == EndOfTurnDuration::ThisTurn)
                        .then_some(self.game.turn_count),
                    iid,
                    by_player: Some(controller),
                    by,
                });
                OpReport::Took
            }
            Op::ScheduleFuturePlay {
                card,
                from_zones,
                mandatory,
            } => {
                // A2 (BT13-089 Ravemon): SCHEDULE a one-shot free play for the NEXT end of
                // the controller's opponent's turn (= `turn_count + 1`). The card's `run` already paid
                // the §15-7 "by deleting this Digimon" cost + checked the [Bird]/[Avian] condition (a
                // separate `Op::Delete` in the same batch), so this pushes unconditionally — the
                // schedule must outlive the now-deleted source (mirror of `Op::DeleteAtEndOfTurn`).
                let by = source
                    .map(|source| self.capture_effect_event(source, controller))
                    .transpose()?;
                self.game.pending_future_play.push(FuturePlay {
                    controller,
                    when_turn_count: self.game.turn_count.saturating_add(1),
                    card,
                    from_zones,
                    mandatory,
                    source: source.map(|s| s.card.to_string()),
                    by,
                });
                OpReport::Took
            }
            Op::ScheduleFutureLeave {
                iid,
                repeat,
                when_turn_count,
                kind,
                at,
            } => {
                // Preserve the originating effect when its reserved processing resolves later.
                let by = source
                    .map(|source| self.capture_effect_event(source, controller))
                    .transpose()?;
                self.game.pending_future_leaves.push(FutureLeave {
                    repeat,
                    controller,
                    when_turn_count,
                    iid,
                    kind,
                    at,
                    by,
                });
                OpReport::Took
            }
            Op::SetBaseDp {
                iid,
                value,
                duration,
            } => OpReport::taken_if(self.op_set_base_dp(
                iid,
                value,
                duration,
                source,
                controller,
                &unannounced,
            )?),
            Op::TreatTamerAsDigimon { iid, dp, duration } => {
                OpReport::taken_if(self.op_treat_tamer_as_digimon(
                    iid,
                    dp,
                    duration,
                    source,
                    controller,
                    &unannounced,
                )?)
            }
            Op::OverrideCardInfo {
                targets,
                name,
                colors,
                base_dp,
                duration,
            } => self.op_override_card_info(
                targets,
                name.map(crate::NameOverride::into_name),
                colors,
                base_dp,
                duration,
                source,
                controller,
                &unannounced,
            )?,
            Op::ReturnDigivolutionCardToHand {
                card,
                to_deck_bottom,
            } => self.atomic_step(|sim| {
                // M10 (BUG 2): a digivolution card returned to its owner's HAND by an effect is "an
                // effect adds a card to your hand" (Q1658) — fire `When::CardAddedToHand` ONCE for
                // the OWNER whose hand grew. The executor returns that owner only when a card was
                // actually moved AND it went to the hand (M8: a deck-bottom return does NOT add to
                // hand → it returns `None`); gate on `source.is_some()` (this op is always
                // effect-driven, but keep the rule/effect discipline uniform with the other chokes).
                let moved = {
                    let Some(position) =
                        sim.selected_under_position(card, FailReason::NothingToActOn)
                    else {
                        return Ok(OpReport::Failed);
                    };
                    sim.return_digivolution_card_to_hand(
                        card.host,
                        position,
                        to_deck_bottom,
                        generation,
                    )
                }?;
                let Some(moved) = moved else {
                    return Ok(OpReport::Failed);
                };
                if source.is_some() && moved.destination == CardDestination::Hand {
                    sim.enqueue_card_added_to_hand_triggers(moved.owner, 1, generation)?;
                }
                Ok(OpReport::moved_to(moved.destination, moved.public_card))
            })?,
            Op::ReturnDigivolutionCardsToDeckBottom { host, cards, order } => {
                let stack_indices = cards.positions(self.game, self.registry, host);
                let requested = match &cards {
                    UnderCardSet::Chosen(selected) => selected.len(),
                    _ => stack_indices.len(),
                };
                let actual = self.return_digivolution_cards_to_deck_bottom(
                    host,
                    stack_indices,
                    generation,
                    source,
                    controller,
                    order,
                )?;
                OpReport::dv_removed(host, requested, actual)
            }

            Op::HatchDigiEgg { player } => OpReport::entered(self.try_hatch(player)?),
            Op::MoveBreedingToBattle { player } => {
                OpReport::entered(self.move_breeding_to_battle(player)?)
            }
            Op::MoveBreedingInstanceToBattle { iid } => {
                OpReport::entered(self.move_breeding_instance_to_battle(iid)?)
            }
            Op::MoveBattleInstanceToBreeding { iid } => OpReport::entered(
                self.move_battle_instance_to_breeding(iid, source, controller, generation)?,
            ),
            Op::WinGame { player } => {
                // Surfaced via `player_view`, no new ClientEvent.
                OpReport::taken_if(self.op_win_game(player))
            }
            Op::PlayHandCardToBreeding {
                player,
                hand_index,
                payment,
            } => OpReport::entered(self.play_card_to_breeding(
                player,
                Zone::Hand,
                hand_index,
                payment,
                generation,
            )?),
            Op::PlayTrashCardToBreeding {
                player,
                trash_index,
                payment,
            } => OpReport::entered(self.play_card_to_breeding(
                player,
                Zone::Trash,
                trash_index,
                payment,
                generation,
            )?),
            Op::SetNextDigivolveDiscountConditional { player, cond } => {
                if player < 2 {
                    let returns = cond.return_at_eot;
                    let by = source
                        .map(|source| self.capture_effect_event(source, controller))
                        .transpose()?;
                    // NEW-4 (EX1-033 Tentomon, Q3220): if a conditional discount with the
                    // SAME predicate (colour/levels/traits/return flag) is already standing, ACCUMULATE
                    // its `delta` ("reduce by 1 for EACH time that Digimon attacked") instead of
                    // overwriting; a different predicate replaces (single "next time" window).
                    match &mut self.game.next_digivolve_discount_cond {
                        Some(existing)
                            if existing.color == cond.color
                                && existing.from_level == cond.from_level
                                && existing.to_level == cond.to_level
                                && existing.to_traits == cond.to_traits
                                && existing.return_at_eot == cond.return_at_eot =>
                        {
                            existing.delta = existing.delta.saturating_add(cond.delta);
                        }
                        _ => {
                            self.game.next_digivolve_discount_cond = Some(cond);
                            self.game.next_digivolve_return_effects.clear();
                        }
                    }
                    if returns && let Some(by) = by {
                        self.game.next_digivolve_return_effects.push(by);
                    }
                }
                OpReport::Took
            }
            Op::SetNoBattleDeletionThisTurn => {
                // NEW-8: set the turn-level "no battle deletion" flag (reset at turn end).
                self.game.no_battle_deletion_this_turn = true;
                self.record_field_origin("no_battle_deletion_this_turn", source, controller);
                OpReport::Took
            }
            Op::SetOpponentCantPlayDigimonByEffect { player } => {
                // M5 (BT8-097): bar `player` from effect-driven Digimon plays for the rest
                // of their turn. No-op for an out-of-range pid (the lock simply isn't set).
                if player < 2 {
                    self.game.cant_play_digimon_by_effect = Some(player);
                    self.record_field_origin("cant_play_digimon_by_effect", source, controller);
                }
                OpReport::Took
            }
            Op::SetOpponentCantPlayDigimonUnderDpByEffect { player, dp } => {
                // M4 (EX3-012, Q6508): bar `player` from playing Digimon with ≤`dp` DP for
                // the rest of their turn (the DP-thresholded one-shot twin). No-op for an OOB pid.
                if player < 2 {
                    self.game.cant_play_digimon_under_dp_by_effect = Some((player, dp));
                    self.record_field_origin(
                        "cant_play_digimon_under_dp_by_effect",
                        source,
                        controller,
                    );
                }
                OpReport::Took
            }
            Op::SetOpponentCantMoveDigimonUnderDpByEffect { player, dp } => {
                // Blocks breeding-to-battle movement (§6-4-1-2) for Digimon with ≤`dp` DP.
                // The movement lock is separate from the play lock.
                if player < 2 {
                    self.game.cant_move_digimon_under_dp_by_effect = Some((player, dp));
                    self.record_field_origin(
                        "cant_move_digimon_under_dp_by_effect",
                        source,
                        controller,
                    );
                }
                OpReport::Took
            }
            Op::SetOpponentCantPlayTamerByEffect { player } => {
                // G-B (BT20-020): bar `player` from effect-driven TAMER plays for the rest
                // of their turn (the Tamer twin of the Digimon lock above). No-op for an OOB pid.
                if player < 2 {
                    self.game.cant_play_tamer_by_effect = Some(player);
                    self.record_field_origin("cant_play_tamer_by_effect", source, controller);
                }
                OpReport::Took
            }
            Op::SetOpponentCantActivateOnPlay { player } => {
                // P2-1 (BT20-037, Q4348): bar `player` from activating [On Play] effects for
                // the rest of their turn — the player-scoped twin of the per-instance OnPlayEffects
                // restriction, so a card played LATER that turn is barred too. No-op for an OOB pid.
                if player < 2 {
                    self.game.cant_on_play_effects_by = Some(player);
                    self.record_field_origin("cant_on_play_effects_by", source, controller);
                }
                OpReport::Took
            }
            Op::SetOpponentCantAddSecurityByEffect { player } => {
                // M4 (BT9-103): bar `player` from effect-driven security ADDS for the rest
                // of their turn (the structural twin of the lock above). No-op for an OOB pid.
                if player < 2 {
                    self.game.no_effect_security_adds_for = Some(player);
                    self.record_field_origin("no_effect_security_adds_for", source, controller);
                }
                OpReport::Took
            }
            Op::SuppressOpponentSecurityEffects { player } => {
                // M5 (EX3-073): record `player` as the SUPPRESSOR — their opponent's
                // [Security] effects can't activate for the rest of `player`'s turn. No-op for OOB pid.
                if player < 2 {
                    self.game.security_effects_suppressed_by = Some(player);
                    self.record_field_origin("security_effects_suppressed_by", source, controller);
                }
                OpReport::Took
            }
            Op::SetNextDigisorptionWindow { window } => {
                let Some(source) = source else {
                    return Ok(OpReport::Failed);
                };
                let declaration = window.declaration;
                self.game.next_digisorption_window = Some(DigisorptionWindow {
                    color: declaration.color,
                    from_level: None,
                    to_level: None,
                    reduce: declaration.reduce,
                    source: source.card.into(),
                    cost: declaration.cost,
                    gate: declaration.gate.text().clone(),
                    pick: declaration.pick.text().clone(),
                });
                OpReport::Took
            }
            Op::AddTimedAura {
                suspended,
                recipient,
                // The aura's OWN controller (the "you" its side is relative to) — distinct from
                // `apply_op`'s `controller` param (the resolving effect's controller), which the
                // Provenance records.
                controller: aura_controller,
                dp,
                keyword,
                requires_keyword,
                attack_unsuspended_scope,
                restriction,
                immunity,
                max_digivolution_cards,
                min_level,
                max_level,
                required_trait,
                effect,
                side,
                duration,
            } => {
                self.op_add_timed_aura(
                    aura_controller,
                    dp,
                    0,
                    true,
                    suspended,
                    recipient,
                    keyword,
                    requires_keyword,
                    attack_unsuspended_scope,
                    restriction,
                    immunity,
                    None,
                    max_digivolution_cards,
                    min_level,
                    max_level,
                    required_trait,
                    effect,
                    side,
                    duration,
                    source,
                    controller,
                )?;
                OpReport::Took
            }
            Op::AddTimedDigimonAura {
                max_level,
                suspended,
                controller: aura_controller,
                dp,
                restriction,
                max_digivolution_cards,
                side,
                duration,
            } => {
                self.op_add_timed_aura(
                    aura_controller,
                    dp,
                    0,
                    true,
                    suspended,
                    None,
                    None,
                    None,
                    None,
                    restriction,
                    None,
                    None,
                    max_digivolution_cards,
                    None,
                    max_level,
                    None,
                    None,
                    side,
                    duration,
                    source,
                    controller,
                )?;
                OpReport::Took
            }
            Op::AddTimedPlayCost {
                controller: aura_controller,
                delta,
                side,
                duration,
            } => {
                self.op_add_timed_aura(
                    aura_controller,
                    0,
                    delta,
                    false,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    side,
                    duration,
                    source,
                    controller,
                )?;
                OpReport::Took
            }
            Op::AddTimedPlayCostRestriction {
                controller: aura_controller,
                max_play_cost,
                restriction,
                side,
                duration,
            } => {
                self.op_add_timed_aura(
                    aura_controller,
                    0,
                    0,
                    false,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(restriction),
                    None,
                    Some(max_play_cost),
                    None,
                    None,
                    None,
                    None,
                    None,
                    side,
                    duration,
                    source,
                    controller,
                )?;
                OpReport::Took
            }
            Op::LockOpponentOption { player, duration } => {
                // NEW-1 (EX1-072): push a sourceless timed "can't use Options" lock on
                // `player`. Resolve the "next turn" duration relative to the LOCKED player (the lock
                // says "until the end of THEIR next turn"). No-op OOB.
                if player < 2 {
                    let until = self.resolve_duration(duration, player);
                    self.game
                        .timed_option_locks
                        .push(crate::state::TimedOptionLock(
                            player,
                            until,
                            source.map(|src| src.field_origin(self.registry, controller)),
                        ));
                }
                OpReport::Took
            }
            Op::ActivateEffectBox {
                target_iid,
                invocation,
                when,
                include_under,
                only_bottom,
                only_top_under,
            } => {
                // M5 (BT10-110/112): invoke one of `target_iid`'s matching boxes as THIS
                // card's effect — pick one (if several), then finish it inline through the shared
                // resolver. May pause for any child pick (replay-safe via the op-apply cursor). M2
                // (BT15-102): `only_bottom` scopes candidates to the just-placed bottom card;
                // M4 (EX9-073): `only_top_under` scopes to the just-placed top-under card.
                OpReport::taken_if(self.activate_effect_box(
                    target_iid,
                    invocation,
                    source,
                    when,
                    include_under,
                    only_bottom,
                    only_top_under,
                    controller,
                    generation,
                )?)
            }
            Op::ActivateOwnSecurityEffectBox { iid } => OpReport::taken_if(
                self.activate_own_security_effect_box(iid, controller, generation)?,
            ),
            Op::ActivateSecurityEffectBox {
                invocation,
                player,
                sec_index,
                when,
            } => {
                // N3 (BT23-060): invoke one `when` box of a FACE-UP security card as THIS
                // card's effect — the security-zone sibling of `Op::ActivateEffectBox`. May pause
                // for the box pick (replay-recorded via the op-apply cursor).
                OpReport::taken_if(self.activate_security_effect_box(
                    player, sec_index, invocation, source, when, controller, generation,
                )?)
            }
            Op::RevealAllSecurityChoose {
                player,
                destination,
            } => OpReport::taken_if(self.reveal_all_security_choose(
                player,
                destination,
                controller,
                generation,
            )?),
            Op::GrantXrosWildcard { iid } => {
                OpReport::taken_if(self.op_grant_xros_wildcard(iid, source, controller)?)
            }
            Op::GrantAllianceExtra {
                targets,
                count,
                duration,
            } => self.op_grant_alliance_extra(targets, count, duration, source, controller)?,
            Op::DigiXrosFromTrash {
                player,
                trash_idx,
                materials,
            } => {
                // M9a (BT10-104): effect-driven DigiXros from the trash (trash materials
                // allowed) — routes through the shared `digixros_core` (`trash_allowed = true`).
                self.digixros_from_trash(player, trash_idx, &materials, generation)?
            }
            Op::PlayUnderTamerCardAsDigimon { card } => {
                // M9c (BT10-089/090): free-play a face-up card stored under a Tamer.
                {
                    let Some(position) =
                        self.selected_under_position(card, FailReason::NothingToPlace)
                    else {
                        return Ok(OpReport::Failed);
                    };
                    self.play_under_tamer_card_as_digimon(card.host, position, generation)
                }?
            }
            Op::PlaceUnderTamerStackCardUnderDigimon {
                card,
                dest_host,
                bottom,
            } => self.atomic_step(|sim| {
                let placement_origin = sim.capture_under_placement_origin(source, controller)?;
                // M9d (BT10-012/015/026): move an under-Tamer card under a Digimon.
                // G1: thread the moved card id (a self-reactor may gate on its trait).
                let moved = {
                    let Some(position) =
                        sim.selected_under_position(card, FailReason::NothingToPlace)
                    else {
                        return Ok(OpReport::Failed);
                    };
                    sim.place_under_tamer_card_under_digimon(card.host, position, dest_host, bottom)
                };
                if let Some(slot) = &moved {
                    // §4-7-9: a face-down card moves unnamed.
                    let (placed, face_down) = if slot.face_down {
                        (Vec::new(), 1)
                    } else {
                        (vec![slot.card.clone()], 0)
                    };
                    sim.emit_under_placed_for_host_faced(
                        dest_host,
                        controller,
                        placed,
                        face_down,
                        false,
                        generation,
                        placement_origin.clone(),
                    )?;
                }
                Ok(OpReport::taken_if(moved.is_some()))
            })?,
            Op::StagePlayUnderTamerCards {
                player,
                sources,
                order,
            } => {
                // M9e (BT10-093): stage under-Tamer cards as the to-be-played card's bottom
                // digivolution cards (drained by `play_from_hand` after the cost is paid).
                self.stage_play_under_tamer_cards(player, &sources, source, controller, order)?
            }
            Op::StagePlayBattleCardUnder { source } => {
                // G7 (BT12-112): stage a battle-area Digimon's top as the to-be-played card's
                // bottom digivolution card (its own under-cards trashed, Q2250).
                OpReport::taken_if(
                    self.stage_play_battle_card_under(source, controller, generation)?,
                )
            }
            Op::StagePlayTrashCardsUnder { player, indices } => {
                // M2 (BT15-102): stage trash cards as the to-be-played card's bottom
                // digivolution cards (the trash-source mirror of the battle/under-tamer stage ops).
                self.stage_play_trash_cards_under(player, &indices, source, controller)?
            }
            Op::StagePlaySecurityCardsUnder {
                player,
                indices,
                order,
            } => {
                // NEW-4 (EX10-061 Apocalymon): the security-source mirror.
                self.stage_play_security_cards_under(
                    player, &indices, source, controller, generation, order,
                )?
            }
            Op::PlaceTrashCardUnderTamer {
                player,
                trash_index,
                tamer,
            } => OpReport::taken_if({
                let placement_origin = self.capture_under_placement_origin(source, controller)?;
                self.place_trash_card_under_tamer(
                    player,
                    trash_index,
                    tamer,
                    generation,
                    placement_origin,
                )
            }?),
            Op::RevealEggDeckTopUnderHost { host } => OpReport::taken_if({
                let placement_origin = self.capture_under_placement_origin(source, controller)?;
                self.reveal_egg_deck_top_under_host(host, controller, generation, placement_origin)
            }?),
            Op::PlaceEggDeckTopAsTopDigivolution { host, egg } => OpReport::taken_if({
                if !self.decisions.can_use_card(
                    self.applying_read_root,
                    ZoneId::EggDeck(egg.owner),
                    egg.reference,
                ) || egg.current_top(self.game, controller).is_none()
                {
                    self.refuse(Some(host), FailReason::NothingToPlace);
                    return Ok(OpReport::Failed);
                }
                let placement_origin = self.capture_under_placement_origin(source, controller)?;
                self.place_egg_deck_top_as_top_digivolution(
                    host,
                    controller,
                    generation,
                    placement_origin,
                )
            }?),
            // §2-3-1-2 is symmetric, so the name these two ops carry is read FOR the card that
            // printed it; that card is also what the pick they raise names as its source.
            Op::PlayUpToNNamedFromDigivolution {
                host,
                name,
                count,
                pick,
                optional,
            } => {
                let ask = NamedPick::of(self.registry, source, pick.text().clone());
                self.op_play_up_to_n_named_from_digivolution(
                    host, name, count, optional, &ask, source, controller, generation,
                )?
            }
            Op::MoveNamedDigivolutionCardToHostBottom {
                from_host,
                name,
                to_host,
                pick,
            } => {
                let ask = NamedPick::of(self.registry, source, pick.text().clone());
                OpReport::taken_if({
                    let placement_origin =
                        self.capture_under_placement_origin(source, controller)?;
                    self.move_named_digivolution_card_to_host_bottom(
                        from_host,
                        &name,
                        to_host,
                        &ask,
                        controller,
                        generation,
                        placement_origin,
                    )
                }?)
            }
            Op::BlindReturnOpponentHandToDeckBottom { chooser, keep } => {
                self.blind_return_opponent_hand_to_deck_bottom(chooser, keep, source)?
            }
            Op::BlindPlaceOpponentHandCardUnder { host } => {
                // Took effect iff a card really went under the host (a protected host
                // never reaches the handler).
                let placed = {
                    let placement_origin =
                        self.capture_under_placement_origin(source, controller)?;
                    self.op_blind_place_opponent_hand_card_under(
                        host,
                        controller,
                        generation,
                        placement_origin,
                    )
                }?;
                OpReport::taken_if(placed)
            }
            Op::PlaceHandCardOnSecurityTopFacedown {
                player,
                index,
                bottom,
                face_up,
            } => OpReport::taken_if(self.op_place_hand_card_on_security_top_facedown(
                player, index, bottom, face_up, source, controller, generation,
            )?),
            Op::DeleteBreedingDigimon { iid } => {
                if self.remove_breeding_digimon_by_effect(iid, true, source, controller)? {
                    OpReport::Deleted(iid)
                } else {
                    OpReport::Failed
                }
            }
            Op::TrashBreedingDigimon { iid } => OpReport::taken_if(
                self.remove_breeding_digimon_by_effect(iid, false, source, controller)?,
            ),
            Op::MoveStackTop {
                iid,
                count,
                destination,
            } => OpReport::simultaneous(self.move_stack_tops(
                &[iid],
                count,
                destination,
                source,
                controller,
                generation,
            )?),
            Op::SecurityTopToDeckBottom { player } => {
                self.security_top_to_deck_bottom(player, generation)?
            }
            Op::ReturnTopOfStackToHand { iid } => OpReport::simultaneous(self.move_stack_tops(
                &[iid],
                1,
                StackTopDestination::Hand,
                source,
                controller,
                generation,
            )?),
            Op::SetOpponentCost10PlusCantAttackPlayers { player, until } => {
                // GG8 (BT13-075 Q2312): a turn-level retroactive bar (re-evaluated in `attack_legal`).
                if player < 2 {
                    self.game.opp_cost10plus_cant_attack_players = Some((player, until.count()));
                    self.record_field_origin(
                        "opp_cost10plus_cant_attack_players",
                        source,
                        controller,
                    );
                }
                OpReport::Took
            }
            Op::SetOpponentCantSuspendExceptHighestCost { player, until } => {
                // N5 (BT23-024 Q5250/Q5251): a turn-level LIVE bar — the highest-cost exemption is
                // re-computed at every `Restriction::Suspend` read, never snapshotted per-iid.
                if player < 2 {
                    self.game.opp_cant_suspend_except_highest = Some((player, until.count()));
                    self.record_field_origin("opp_cant_suspend_except_highest", source, controller);
                }
                OpReport::Took
            }
            Op::SetOpponentCantPlayFromTrashByEffect { player } => {
                // N6 (BT23-014 Q5226): the from-trash-scoped effect-play lock (Digimon AND Tamers).
                if player < 2 {
                    self.game.cant_play_from_trash_by_effect = Some(player);
                    self.record_field_origin("cant_play_from_trash_by_effect", source, controller);
                }
                OpReport::Took
            }
        };
        // WhichCards handlers only see the surviving targets. Their actual count is valid,
        // but satisfying that smaller list cannot complete the original request. LogOnly's
        // RunUnannounced does not reduce targets: those modifiers were lawfully installed.
        if targets_reduced && let OpReport::Counted { complete, .. } = &mut report {
            *complete = false;
        }
        Ok(report)
    }

    pub(super) fn field_stack(&self, p: Pid, zone: FieldZone, ix: usize) -> &[StackCard] {
        match zone {
            FieldZone::Battle => &self.game.players[p].battle[ix].stack,
            FieldZone::Breeding => &self.game.players[p].breeding[ix].stack,
        }
    }
}

#[cfg(test)]
/// Run `ops` on `g` and return the emitted events.
pub(super) fn events_of(g: &mut Game, reg: &Registry, ops: Vec<Op>) -> Vec<ClientEvent> {
    events_of_with_answers(g, reg, ops, &[])
}

#[cfg(test)]
pub(super) fn events_of_with_answers(
    g: &mut Game,
    reg: &Registry,
    ops: Vec<Op>,
    answers: &[Answer],
) -> Vec<ClientEvent> {
    let mut sim = Sim::new(g, reg, answers);
    sim.apply_sequence(ops, None, 0, 0).expect("no pause");
    sim.take_events().to_vec()
}

#[cfg(test)]
mod tests {
    use super::events_of;
    use crate::sim::Sim;
    use crate::sim::under_cards::bare_inst;
    use crate::*;

    #[test]
    fn breeding_play_attack_lock_survives_moving_and_expires_next_turn() {
        let reg = Registry::new(crate::cards::all_cards());
        for (specified, next_turn) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 10;
            game.players[0].hand = vec!["EX5-022".into()];
            let mut sim = Sim::new(&mut game, &reg, &[]);
            sim.apply_op(
                crate::OpData::PlayHandCardToBreeding {
                    player: 0,
                    hand_index: 0,
                    payment: Payment::WithoutPaying,
                },
                None,
                0,
                0,
            )
            .unwrap();
            let iid = sim.game.players[0].breeding[0].iid;
            if next_turn {
                sim.game.turn_count += 2;
                sim.game.phase = Phase::Unsuspend;
                sim.advance_phase().unwrap();
                sim.game.phase = Phase::Main;
            }
            let op = if specified {
                crate::OpData::MoveBreedingInstanceToBattle { iid }
            } else {
                crate::OpData::MoveBreedingToBattle { player: 0 }
            };
            sim.apply_op(op, None, 0, 0).unwrap();
            assert_eq!(sim.game.players[0].battle[0].played_this_turn, !next_turn);
            assert_eq!(
                crate::legal_actions(sim.game, &reg).expect("board query settles").iter().any(
                    |action| matches!(action, Action::Attack { attacker, .. } if *attacker == iid)
                ),
                next_turn
            );
        }
    }

    #[test]
    fn breeding_delete_reports_deletion_and_its_source_but_trash_does_not() {
        let reg = Registry::new(crate::cards::all_cards());
        for delete in [false, true] {
            let mut game = Game::new();
            game.players[0]
                .breeding
                .push(Instance::new(1, vec!["BT13-007".to_string()]));
            let mut sim = Sim::new(&mut game, &reg, &[]);
            let op = if delete {
                crate::OpData::DeleteBreedingDigimon { iid: 1 }
            } else {
                crate::OpData::TrashBreedingDigimon { iid: 1 }
            };
            let applied = sim
                .apply_sequence(
                    vec![op],
                    Some(super::EffectSource::effect(
                        "BT13-080",
                        crate::sim::BoxIdx::Effect(0),
                    )),
                    0,
                    0,
                )
                .unwrap();
            assert_eq!(applied.deleted(1), delete);
            assert_eq!(applied.deleted_count(), usize::from(delete));
            assert_eq!(sim.events.iter().any(|event| matches!(event, ClientEvent::Deleted { card, cause: Cause::Effect, by: Some(source), .. } if card.iid == Some(1) && source == "BT13-080")), delete);
        }
    }

    #[test]
    fn breeding_stray_rule_preserves_eggs_zero_dp_and_effect_placed_cards() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut game = Game::new();
        game.players[0].breeding = vec![
            Instance::new(1, vec!["BT1-085".to_string()]),
            Instance::new(2, vec!["BT1-085".to_string()]).with_effect_placement(),
            Instance::new(3, vec!["EX9-005".to_string()]),
            Instance::new(4, vec!["BT18-086".to_string()]),
        ];
        let mut sim = Sim::new(&mut game, &reg, &[]);
        assert!(sim.rule_check_step().expect("no pause"));
        assert_eq!(
            sim.game.players[0]
                .breeding
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![2, 3, 4]
        );
        assert_eq!(sim.game.players[0].trash.len(), 1);
        assert!(!sim.rule_check_step().expect("stable rule check"));
    }

    #[test]
    fn negamon_blocks_standard_and_effect_digivolution() {
        static INTO: CardDef = CardDef {
            number: "T-NEGA-INTO",
            name: "Into",
            card_type: CardType::Digimon,
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            colors: &[Color::Black],
            digivolve: &[DigivolveReq {
                level: Some(2),
                colors: &[Color::Black],
                cost: 0,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let mut cards = crate::cards::all_cards();
        cards.push(&INTO);
        let reg = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.players[0]
            .breeding
            .push(Instance::new(1, vec!["EX9-005".to_string()]));
        game.players[0].hand = vec!["T-NEGA-INTO".into()];
        let engine = Engine::new(game, &reg);
        assert!(
            !crate::legal_actions(engine.committed(), &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::Digivolve { target: 1, .. }))
        );
        let mut game = engine.committed().clone();
        let mut sim = Sim::new(&mut game, &reg, &[]);
        let report = sim
            .apply_op(
                crate::OpData::EffectDigivolveFromHand {
                    controller: 0,
                    target: 1,
                    hand_index: 0,
                    payment: Payment::WithoutPaying,
                    requirements: RequirementMode::IGNORE_ALL,
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                },
                None,
                0,
                0,
            )
            .expect("no prompt");
        assert!(matches!(report, crate::OpReportData::Failed));
        assert_eq!(sim.game.players[0].hand.len(), 1);
    }

    #[test]
    fn breeding_removal_respects_negamon_and_reports_failure() {
        let reg = Registry::new(crate::cards::all_cards());
        for delete in [false, true] {
            for number in ["EX9-005", "BT13-007"] {
                let mut game = Game::new();
                game.players[0]
                    .breeding
                    .push(Instance::new(1, vec![number.to_string()]));
                let mut sim = Sim::new(&mut game, &reg, &[]);
                let op = if delete {
                    crate::OpData::DeleteBreedingDigimon { iid: 1 }
                } else {
                    crate::OpData::TrashBreedingDigimon { iid: 1 }
                };
                let report = sim.apply_op(op, None, 0, 0).expect("no decision");
                assert_eq!(
                    matches!(report, crate::OpReportData::Failed),
                    number == "EX9-005"
                );
                assert_eq!(
                    sim.game.players[0].breeding.len(),
                    usize::from(number == "EX9-005")
                );
            }
        }
    }

    #[test]
    fn breeding_digivolution_does_not_notify_ordinary_board_observers() {
        let reg = Registry::new(crate::cards::all_cards());
        for breeding in [false, true] {
            let mut game = Game::new();
            game.players[0]
                .battle
                .push(Instance::new(9, vec!["ST14-11".into()]));
            let target = Instance::new(1, vec!["ST14-02".into()]);
            if breeding {
                game.players[0].breeding.push(target);
            } else {
                game.players[0].battle.push(target);
            }
            let mut sim = Sim::new(&mut game, &reg, &[]);
            sim.emit_digivolved(1, false, false, false, None, true, 0)
                .unwrap();
            assert_eq!(sim.game.pending.iter().any(|p| p.iid == Some(9)), !breeding);
        }
    }

    #[test]
    fn breeding_move_cancels_only_the_moved_carriers_pending_effects() {
        let reg = Registry::new(crate::cards::all_cards());
        for specified in [false, true] {
            let mut game = Game::new();
            game.players[0].breeding = vec![
                Instance::new(1, vec!["EX10-013".into()]),
                Instance::new(2, vec!["EX10-013".into()]),
            ];
            let mut sim = Sim::new(&mut game, &reg, &[]);
            for iid in [1, 2] {
                sim.emit_digivolved(iid, false, false, false, None, true, 0)
                    .unwrap();
                assert!(sim.game.pending.iter().any(|p| p.iid == Some(iid)));
            }
            let op = if specified {
                crate::OpData::MoveBreedingInstanceToBattle { iid: 1 }
            } else {
                crate::OpData::MoveBreedingToBattle { player: 0 }
            };
            sim.apply_op(op, None, 0, 0).unwrap();
            assert!(!sim.game.pending.iter().any(|p| p.iid == Some(1)));
            assert!(sim.game.pending.iter().any(|p| p.iid == Some(2)));
            assert_eq!(sim.game.players[0].battle[0].iid, 1);
        }
    }

    #[test]
    fn specified_move_requires_dp_and_preserves_card_identity_and_pose() {
        let reg = Registry::new(crate::cards::all_cards());
        for number in ["EX9-005", "BT18-086", "EX2-007", "EX10-013"] {
            let mut game = Game::new();
            game.players[0].breeding = vec![
                Instance::new(1, vec!["EX10-013".to_string()]),
                Instance::new(2, vec![number.to_string()]),
            ];
            game.players[0].breeding[1].suspended = true;
            game.ensure_card_ids();
            let identity = game.players[0].breeding[1].stack[0].card.identity;
            let mut sim = Sim::new(&mut game, &reg, &[]);
            let report = sim
                .apply_op(
                    crate::OpData::MoveBreedingInstanceToBattle { iid: 2 },
                    None,
                    0,
                    0,
                )
                .expect("no decision");
            let can_move = number != "EX9-005";
            assert_eq!(matches!(report, crate::OpReportData::Failed), !can_move);
            assert_eq!(sim.game.players[0].breeding[0].iid, 1);
            if can_move {
                let moved = &sim.game.players[0].battle[0];
                assert_eq!(moved.iid, 2);
                assert_eq!(moved.stack[0].card.identity, identity);
                assert!(moved.suspended);
            }
        }
    }

    // M8: the `PlaceThisCardFaceUpOnSecurity` marker outside its owning `use_option`
    // context (no in-flight card) is a no-op, never a panic.
    #[test]
    fn place_faceup_marker_out_of_context_is_noop() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].security = vec!["T-A".into()];
        g.ensure_card_ids();
        let snapshot = serde_json::to_string(&g).expect("serialize");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(crate::OpData::PlaceThisCardFaceUpOnSecurity, None, 0, 0)
            .expect("no pause");
        drop(sim);
        let after = serde_json::to_string(&g).expect("serialize");
        assert_eq!(snapshot, after, "out-of-context marker changed nothing");
    }

    // An out-of-range player id in a zone-moving op (a card-author slip —
    // `Pid` is a bare usize) must be a NO-OP, never an index panic into `[Player; 2]`.
    #[test]
    fn out_of_range_pid_ops_are_noops() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].deck = vec!["A".into(), "B".into()];
        g.players[0].hand = vec!["C".into()];
        g.ensure_card_ids();
        let snapshot = serde_json::to_string(&g).expect("serialize");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        for op in [
            crate::OpData::Draw { player: 9, n: 2 },
            crate::OpData::ToSecurityFromDeck { player: 9, n: 1 },
            crate::OpData::MoveToHand {
                player: 9,
                zone: CardZone::Deck,
                indices: vec![0],
            },
        ] {
            sim.apply_op(op, None, 0, 0).expect("no pause");
        }
        drop(sim);
        let after = serde_json::to_string(&g).expect("serialize");
        assert_eq!(snapshot, after, "bad-pid ops changed nothing");
    }

    // ── : emission completeness at the op level ──────────────────────

    #[test]
    fn place_under_tamer_and_security_ops_emit_facts() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].battle.push(Instance {
            iid: 3,
            stack: vec!["T-TAMER".into()],
            links: vec![],
            suspended: false,
            played_this_turn: false,
            installed: vec![],
            buffs: vec![],
            entered_by_effect: false,
            digivolved_by_effect: false,
            entered_turn: 0,
        });
        g.players[1].security = vec!["T-S1".into(), "T-S2".into()];
        g.players[0].hand = vec!["T-U".into()];
        let evs = events_of(
            &mut g,
            &reg,
            vec![
                crate::OpData::PlaceUnderTamerFromHand {
                    tamer: 3,
                    hand_indices: vec![0],
                },
                crate::OpData::ModifySecurityDp {
                    player: 1,
                    delta: 3000,
                    duration: crate::DurationData::ThisTurn,
                },
                crate::OpData::ShuffleSecurity { player: 1 },
            ],
        );
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::DigivolutionAdded { host, card, .. }
                    if host.iid == Some(3) && card.card.as_deref() == Some("T-U")
            )),
            "under-Tamer placement logged: {evs:?}"
        );
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::SecurityDpModified {
                    player: 1,
                    delta: 3000
                }
            )),
            "security DP modifier logged: {evs:?}"
        );
        assert!(
            evs.iter()
                .any(|e| matches!(e, ClientEvent::SecurityShuffled { player: 1 })),
            "security shuffle logged: {evs:?}"
        );
    }

    #[test]
    fn ops_path_suspend_emits_exactly_once() {
        // The single-source invariant for the OPS path: an effect-driven Op::Suspend yields
        // exactly one SuspendChanged (the transition point) — re-adding a post_event arm for
        // Op::Suspend would double-emit and fail here. (Lens-3 review coverage gap.)
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[1].battle.push(Instance {
            iid: 4,
            stack: vec!["T-X".into()],
            links: vec![],
            suspended: false,
            played_this_turn: false,
            installed: vec![],
            buffs: vec![],
            entered_by_effect: false,
            digivolved_by_effect: false,
            entered_turn: 0,
        });
        let evs = events_of(&mut g, &reg, vec![crate::OpData::Suspend { iid: 4 }]);
        let n = evs
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    ClientEvent::SuspendChanged {
                        suspended: true,
                        ..
                    }
                )
            })
            .count();
        assert_eq!(
            n, 1,
            "exactly one display fact per real transition: {evs:?}"
        );
        // And an already-suspended target is a no-op with NO fact (real-transition-only).
        let evs = events_of(&mut g, &reg, vec![crate::OpData::Suspend { iid: 4 }]);
        assert!(
            !evs.iter()
                .any(|e| matches!(e, ClientEvent::SuspendChanged { .. })),
            "no fact for a no-op re-suspend: {evs:?}"
        );
    }

    // G3: the `PlaceThisCardFaceUpOnSecurityBottom` marker outside its owning `use_option`
    // context (no in-flight card) is a no-op, never a panic.
    #[test]
    fn place_faceup_bottom_marker_out_of_context_is_noop() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        g.players[0].security = vec!["T-A".into()];
        g.ensure_card_ids();
        let snapshot = serde_json::to_string(&g).expect("serialize");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::PlaceThisCardFaceUpOnSecurityBottom,
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        let after = serde_json::to_string(&g).expect("serialize");
        assert_eq!(snapshot, after, "out-of-context marker changed nothing");
    }

    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3F",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        // N1 `[When Moving]` self-trigger, so the move enqueues a pending effect to assert on.
        effects: &[Effect::new(
            When::WhenMoving,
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

    // F: `Op::HatchDigiEgg` hatches into an empty breeding area; `Op::MoveBreedingToBattle`
    // promotes a Lv.3+ breeding Digimon (firing the N1 MovedToBattle trigger). Revert the
    // helper extraction / op wiring and neither happens.
    #[test]
    fn effect_driven_hatch_and_move() {
        let reg = Registry::new(vec![&EGG, &LV3]);
        let mut g = Game::new();
        g.players[0].egg_deck = vec!["T-EGG".into()];
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::HatchDigiEgg { player: 0 }],
        );
        assert_eq!(g.players[0].breeding.len(), 1, "hatched into breeding");
        assert_eq!(g.players[0].breeding[0].stack(), vec!["T-EGG".to_string()]);
        assert!(g.players[0].egg_deck.is_empty(), "egg consumed");
        assert!(
            evs.iter().any(|e| matches!(
                e,
                ClientEvent::Moved {
                    from: Zone::EggDeck,
                    to: Zone::Breeding,
                    ..
                }
            )),
            "hatch Moved fact: {evs:?}"
        );

        // A Lv.3 breeding Digimon moves to battle; the MovedToBattle trigger fires (pending).
        let mut g2 = Game::new();
        g2.players[0].breeding.push(bare_inst(5, &["T-LV3F"]));
        let mut sim = Sim::new(&mut g2, &reg, &[]);
        sim.apply_op(
            crate::OpData::MoveBreedingToBattle { player: 0 },
            None,
            0,
            0,
        )
        .expect("no pause");
        let evs2 = sim.take_events();
        assert!(g2.players[0].breeding.is_empty(), "left breeding");
        assert_eq!(g2.players[0].battle.len(), 1, "entered battle");
        assert_eq!(g2.players[0].battle[0].iid, 5);
        assert!(
            evs2.iter().any(|e| matches!(
                e,
                ClientEvent::Moved {
                    from: Zone::Breeding,
                    to: Zone::BattleArea,
                    ..
                }
            )),
            "move Moved fact: {evs2:?}"
        );
        assert!(
            g2.pending
                .iter()
                .any(|pe| matches!(pe.event, crate::LiveEvent::MovedToBattle { iid: 5, .. })),
            "N1 [When Moving] trigger enqueued: {:?}",
            g2.pending
        );

        // Hatch is a no-op when breeding is already occupied; move is a no-op with no Lv.3+.
        let mut g3 = Game::new();
        g3.players[0].egg_deck = vec!["T-EGG".into()];
        g3.players[0].breeding.push(bare_inst(9, &["T-EGG"]));
        events_of(
            &mut g3,
            &reg,
            vec![crate::OpData::HatchDigiEgg { player: 0 }],
        );
        assert_eq!(g3.players[0].breeding.len(), 1, "no double-hatch");
        assert_eq!(g3.players[0].egg_deck.len(), 1, "egg untouched");
    }

    // G: `Op::SetNextDigivolveDiscountConditional` stores the condition in `Game`.
    #[test]
    fn set_conditional_digivolve_discount_stores_cond() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        let cond = DigivolveDiscountCond {
            color: Some(Color::Green),
            from_level: Some(5),
            to_level: Some(6),
            to_traits: Vec::new(),
            delta: 4,
            return_at_eot: false,
        };
        events_of(
            &mut g,
            &reg,
            vec![crate::OpData::SetNextDigivolveDiscountConditional {
                player: 0,
                cond: cond.clone(),
            }],
        );
        assert_eq!(g.next_digivolve_discount_cond, Some(cond));
    }
}
