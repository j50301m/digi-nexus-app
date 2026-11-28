use super::*;
use crate::decision::prompt::catalog::engine_sim_deletion::LINK_TRIM;
use crate::label_wording as wording;
use crate::state::PendingEffect;

/// M9a: where the DigiXros card itself lives, so [`Sim::digixros_core`] removes it from
/// the right zone. The player `Action::DigiXros` plays it from hand (`Hand`); the effect-driven
/// [`Op::DigiXrosFromTrash`] plays it from trash (`Trash`). Not serialized (a transient call
/// argument, never stored on `Game`).
#[derive(Clone, Copy, Debug)]
pub(super) enum XrosCardSource {
    Hand(usize),
    Trash(usize),
}

pub(super) struct PreparedXrosMaterial {
    member: usize,
    player: Pid,
    material: XrosMaterial,
    zone: ZoneId,
    handle: usize,
}

#[derive(Clone, Copy)]
pub(super) enum MaterialPlayMode {
    DigiXros(i32),
    Assembly(i32),
}

impl MaterialPlayMode {
    pub(super) fn amount(&self, placed: usize, selected: usize) -> i32 {
        match self {
            Self::DigiXros(n) => n.saturating_mul(placed as i32),
            Self::Assembly(n) if placed == selected => *n,
            Self::Assembly(_) => 0,
        }
    }
}

pub(super) struct SpecialPlayRequest {
    pub player: Pid,
    pub card: CardId,
    pub allowances: (usize, usize),
    pub payment: Payment,
    pub reduction: i32,
    pub destination: Zone,
}

#[derive(Default)]
pub(super) struct SpecialPlayMaterials {
    pub cards: Vec<CardInstance>,
    pub reduction: i32,
    pub xros_count: Option<usize>,
}

#[derive(Default)]
struct OptionPlacement {
    placed: bool,
    from: Option<Zone>,
}

enum ResolvingOptionOrigin {
    Reserved(zone_exit::ReservedPlayCard),
    Revealed {
        batch: RevealBatch,
        offset: DeckOffset,
    },
    #[cfg(test)]
    RuntimeFixture,
}

impl<'a> Sim<'a> {
    pub(super) fn link(
        &mut self,
        player: Pid,
        source: LinkSource,
        target: Iid,
    ) -> Result<(), NeedDecision> {
        // §6-5/§10-1: legality + link cost (no-op if illegal).
        if self.probe_reads_active() {
            if self.find_instance(target).is_none_or(|(p, _)| p != player)
                || !self.read_op_query(|reader| reader.is_field_digimon(target))?
            {
                return Ok(());
            }
            if player == self.game.turn
                && self.game.phase == Phase::Main
                && let LinkSource::Hand(i) = source
            {
                self.probe_read_card(ZoneId::Hand(player), i)?;
            }
        }
        let Some(_) = self.read_query(|r| r.link_plan(player, source, target))? else {
            return Ok(());
        };
        if self.find_instance(target).is_none() {
            return Ok(());
        }
        let source = match source {
            LinkSource::Hand(index) => LinkCardSource::Hand(index),
            LinkSource::Battle { battle } => LinkCardSource::Battle { iid: battle },
        };
        self.link_card_with_payment(target, source, Payment::FULL, None, 0)?;
        Ok(())
    }

    pub(super) fn poll_would_link(
        &mut self,
        host: Iid,
        card: &CardId,
        generation: u32,
    ) -> Result<i32, NeedDecision> {
        let Some((owner, _, _)) = self.find_field_instance(host) else {
            return Ok(0);
        };
        self.poll_would_link_members(
            vec![LinkedCard {
                host,
                owner,
                card: card.clone(),
            }],
            generation,
        )
    }

    fn poll_would_link_members(
        &mut self,
        members: Vec<LinkedCard>,
        generation: u32,
    ) -> Result<i32, NeedDecision> {
        let root = self.begin_immediate_cause();
        let result = (|| {
            let hosts: Vec<_> = members.iter().map(|m| m.host).collect();
            let event = Event::WouldLink { members };
            let mut responders = self.read_query(|reader| {
                reader
                    .collect_responders(&event, Category::Immediate)
                    .into_iter()
                    .filter(|r| r.iid.is_some_and(|host| hosts.contains(&host)))
                    .collect::<Vec<_>>()
            })?;
            let mut reduction: i32 = 0;
            let mut declined = [false; 2];
            while let Some((position, gate)) = self.next_immediate(
                responders.iter().map(|r| (r, &event)),
                &mut declined,
                &triggers::IMMEDIATE_REACTIONS,
            )? {
                let r = responders.remove(position);
                // An earlier responder's cost ops may have removed this one from the field.
                if r.iid
                    .is_some_and(|id| self.find_field_instance(id).is_none())
                {
                    continue;
                }
                let Some(eff) = self.resolve(&r.source, r.effect_idx) else {
                    continue;
                };
                if self.at_cap(&r.source, r.effect_idx, eff, r.origin.clone()) {
                    continue; // §15-14-1: already used this turn
                }
                let site = RunSite::new(eff, r.iid, None, r.controller, event.clone())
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
                    }) = outcome.accept(sim, ReplacementWindow::LinkCost)
                    {
                        // Only a link-cost reduction is meaningful in this window; a mis-scoped
                        // replacement is skipped without paying its cost or burning its OPT.
                        let Replace::ReduceLinkCost(n) = replace else {
                            return Ok(());
                        };
                        #[cfg(test)]
                        crate::trace::record(
                            "RPL",
                            Some(&format!("{}#{}", r.source, r.effect_idx)),
                            &Replace::ReduceLinkCost(n),
                        );

                        // §15-7-2 / §16-10: pay the "by X" cost now; once paid the reduction is
                        // mandatory. Then keep polling — overlapping instances all apply.

                        // §15-7-2: a short payment grants no reduction.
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
                        // A negative n would smuggle a cost INCREASE through a reduction window —
                        // an authoring error; clamp it out (fail-safe).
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

    /// Attach an in-flight card for free after validating its current link requirement.
    pub(super) fn link_resolving_card(
        &mut self,
        card: &CardInstance,
        player: Pid,
        target: Iid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let card = card.clone();
        if !self.read_query(|reader| reader.link_condition_ok(&card, player, target))? {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(OpReport::Failed);
        }
        self.complete_link(player, target, card, generation)?;
        Ok(OpReport::Took)
    }

    /// All link entry paths publish only after their complete attachment set lands.
    pub(super) fn complete_link(
        &mut self,
        player: Pid,
        host: Iid,
        card: CardInstance,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            sim.prepare_link_capacity(&[host])?;
            let Some(member) = sim.attach_link(player, host, card) else {
                return Ok(false);
            };
            sim.publish_links(vec![member], generation)?;
            Ok(true)
        })
    }

    /// §4-9-5: over-capacity Link entry discards as many OLD links as incoming cards.
    fn prepare_link_capacity(&mut self, hosts: &[Iid]) -> Result<(), NeedDecision> {
        let mut unique = hosts.to_vec();
        unique.sort_unstable();
        unique.dedup();
        unique.sort_by_key(|iid| {
            self.find_field_instance(*iid)
                .map(|(p, _, _)| p != self.game.turn)
        });
        let mut trims = Vec::new();
        for host in unique {
            let Some((owner, _, _)) = self.find_field_instance(host) else {
                continue;
            };
            let Some(inst) = crate::state::field_instance(self.game, host) else {
                continue;
            };
            let old = inst.links.clone();
            let incoming = hosts.iter().filter(|&&iid| iid == host).count();
            if old.len().saturating_add(incoming) <= self.read_query(|r| r.link_limit(host))? {
                continue;
            }
            let chosen = self
                .choose_exact_link_cards(
                    owner,
                    card_numbers(&old),
                    incoming.min(old.len()),
                    (host, (0..old.len()).collect()),
                    None,
                    &LINK_TRIM,
                )?
                .unwrap_or_default();
            trims.push((
                host,
                owner,
                chosen
                    .into_iter()
                    .filter_map(|i| old.get(i).cloned())
                    .collect::<Vec<_>>(),
            ));
        }
        // Resolve every owner's choice before changing any host.
        for (host, owner, cards) in trims {
            self.trash_link_copies(host, owner, &cards);
        }
        Ok(())
    }

    pub(super) fn trash_link_copies(
        &mut self,
        host: Iid,
        owner: Pid,
        cards: &[CardInstance],
    ) -> bool {
        let mut indices: Vec<_> = crate::state::field_instance(self.game, host)
            .into_iter()
            .flat_map(|inst| inst.links.iter())
            .enumerate()
            .filter(|(_, card)| cards.iter().any(|c| c.identity == card.identity))
            .map(|(index, _)| index)
            .collect();
        indices.sort_unstable_by(|a, b| b.cmp(a));
        let removed: Vec<_> = indices
            .into_iter()
            .filter_map(|index| self.remove_card(ZoneId::Under(host, UnderPile::Links), index))
            .collect();
        if removed.is_empty() {
            return false;
        }
        self.events.push(ClientEvent::StackTrashed {
            card: self.card_ref(host),
            cards: card_numbers(&removed),
            de_digivolve: false,
        });
        self.trash_or_remove_stack(owner, removed);
        true
    }

    fn attach_link(
        &mut self,
        player: Pid,
        host: Iid,
        card: CardInstance,
    ) -> Option<(LinkedCard, CardRefId)> {
        let Some((owner, _, _)) = self.find_field_instance(host) else {
            self.trash_or_remove_stack(player.min(1), vec![card]);
            return None;
        };
        self.events.push(ClientEvent::LinkAdded {
            host: self.card_ref(host),
            card: CardRef::named(card.number().clone()),
        });
        let number = card.number().clone();
        self.insert_card(ZoneId::Under(host, UnderPile::Links), usize::MAX, card);
        let (p, zone, ix) = self.find_field_instance(host)?;
        let inst = match zone {
            FieldZone::Battle => self.game.players.get(p)?.battle.get(ix)?,
            FieldZone::Breeding => self.game.players.get(p)?.breeding.get(ix)?,
        };
        Some((
            LinkedCard {
                host,
                owner,
                card: number,
            },
            inst.links.last()?.identity,
        ))
    }

    fn publish_links(
        &mut self,
        attached: Vec<(LinkedCard, CardRefId)>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        let mut members = Vec::new();
        for (member, origin) in attached {
            // §3-4-7: a breeding link has no trigger timing.
            if self.find_instance(member.host).is_none() {
                continue;
            }
            if let Some(def) = self.registry.get(&member.card) {
                for (effect_idx, eff) in def.effects.iter().enumerate() {
                    if !eff.when.responds_to(When::WhenLinking) || eff.active_at != ActiveAt::Link {
                        continue;
                    }
                    self.queue_pending(PendingEffect {
                        display_grant: None,
                        processing: None,
                        prior_position: None,
                        origin: Some(EffectOrigin::Card(origin)),
                        sequence: 0,
                        iid: Some(member.host),
                        source: member.card.clone(),
                        effect_idx,
                        controller: member.owner,
                        event: Event::Linked {
                            members: vec![member.clone()],
                        },
                        generation,
                        owned_scan: true,
                        added_timing: None,
                        granter: None,
                        granted_source: None,
                        anchor: None,
                        kind: PendingKind::Effect,
                    })?;
                }
            }
            members.push(member);
        }
        self.enqueue_any_linked_observers(members, generation)
    }

    pub(super) fn link_cards_together(
        &mut self,
        placements: Vec<LinkPlacement>,
        effect: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let mut reports = vec![OpReport::Failed; placements.len()];
        let mut selected = Vec::new();
        let mut seen = Vec::new();
        for (position, placement) in placements.into_iter().enumerate() {
            let (host, stack, index) = match placement {
                LinkPlacement::Hand { host, index } | LinkPlacement::Trash { host, index } => {
                    (host, None, index)
                }
                LinkPlacement::Digivolution { host, card } => (
                    host,
                    Some(card.host),
                    match card.resolve(self.game) {
                        Some(position) => position,
                        None => continue,
                    },
                ),
            };
            let mut barred = false;
            for target in std::iter::once(host).chain(stack.filter(|&iid| iid != host)) {
                if self.read_query(|r| r.immune_to_current_effect(target, effect, controller))? {
                    self.refuse_immune(target, effect);
                    barred = true;
                }
            }
            if barred {
                continue;
            }
            let Some((owner, _, _)) = self.find_field_instance(host) else {
                continue;
            };
            let zone = match placement {
                LinkPlacement::Hand { .. } => ZoneId::Hand(owner),
                LinkPlacement::Trash { .. } => ZoneId::Trash(owner),
                LinkPlacement::Digivolution { card, .. } => {
                    ZoneId::Under(card.host, UnderPile::Stack)
                }
            };
            if seen.contains(&(zone, index)) {
                continue;
            }
            seen.push((zone, index));
            if stack.is_some_and(|source| {
                self.find_field_instance(source)
                    .is_none_or(|(p, _, _)| p != owner)
                    || zone_exit::zone_len(self.game, zone)
                        .is_none_or(|n| index >= n.saturating_sub(1))
                    || crate::state::stack_slot_face_down(self.game, source, index) != Some(false)
            }) {
                continue;
            }
            self.probe_read_card(zone, index)?;
            let Some(card) = zone_exit::card_at(self.game, zone, index).cloned() else {
                continue;
            };
            if !self.read_query(|r| r.link_condition_ok(&card, owner, host))? {
                continue;
            }
            selected.push((position, host, owner, zone, index));
        }
        // Reserve every selected copy before any immediate effect can consume its source slot.
        selected.sort_by_key(|(_, _, _, zone, index)| {
            (
                match zone {
                    ZoneId::Hand(owner) => (0, *owner as u64),
                    ZoneId::Trash(owner) => (1, *owner as u64),
                    ZoneId::Under(host, _) => (2, *host as u64),
                    _ => (3, 0),
                },
                std::cmp::Reverse(*index),
            )
        });
        let mut reserved = Vec::new();
        for (position, host, owner, zone, index) in selected {
            if let Err(error) = self.disclose_cards(zone, &[index], Recipients::Public) {
                for (_, _, _, card) in reserved.into_iter().rev() {
                    self.return_interrupted_effect_play(card);
                }
                return Err(error);
            }
            if let Some(card) = self.reserve_effect_play_card(owner, zone, index) {
                reserved.push((position, host, owner, card));
            }
        }
        let declarations = reserved
            .iter()
            .map(|(_, host, owner, source)| LinkedCard {
                host: *host,
                owner: *owner,
                card: source.card.number().clone(),
            })
            .collect();
        let preparation = (|| {
            self.poll_would_link_members(declarations, generation)?;
            if self.game.result.is_some() {
                return Ok(vec![false; reserved.len()]);
            }
            reserved
                .iter()
                .map(|(_, host, owner, source)| {
                    self.read_query(|r| r.link_condition_ok(&source.card, *owner, *host))
                })
                .collect::<Result<Vec<_>, _>>()
        })();
        let ready = match preparation {
            Ok(ready) => ready,
            Err(error) => {
                for (_, _, _, source) in reserved.into_iter().rev() {
                    self.return_interrupted_effect_play(source);
                }
                return Err(error);
            }
        };
        let mut landing = Vec::new();
        for (source, ready) in reserved.into_iter().zip(ready).rev() {
            if ready {
                landing.push(source);
            } else {
                self.return_failed_effect_play(source.3);
            }
        }
        if self.game.result.is_some() {
            return Ok(reports);
        }
        let result = self.atomic_step(|sim| {
            sim.prepare_link_capacity(
                &landing
                    .iter()
                    .map(|(_, host, _, _)| *host)
                    .collect::<Vec<_>>(),
            )?;
            let mut attached = Vec::new();
            for (position, host, owner, source) in &landing {
                if let Some(member) = sim.attach_link(*owner, *host, source.card.clone()) {
                    reports[*position] = OpReport::Took;
                    attached.push(member);
                }
            }
            sim.publish_links(attached, generation)?;
            Ok(reports)
        });
        if result.is_err() {
            for (_, _, _, source) in landing {
                self.return_interrupted_effect_play(source);
            }
        }
        result
    }

    /// Resolve the real source once; Would cannot consume a second same-named copy.
    pub(super) fn link_card_with_payment(
        &mut self,
        host: Iid,
        source: LinkCardSource,
        payment: Payment,
        by_player: Option<Pid>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some((hp, _, _)) = self.find_field_instance(host) else {
            self.refuse(Some(host), FailReason::Gone);
            return Ok(false);
        };
        // NEW-1: a `Battle` source Digimon linking into ITSELF would destroy the host — no-op
        // ("1 of your OTHER Digimon"; the host must survive to receive the link card).
        if let LinkCardSource::Battle { iid } = source
            && iid == host
        {
            self.refuse(Some(host), FailReason::NotEligible);
            return Ok(false);
        }
        // Resolve stack locations by iid, including breeding; never retain a battle index.
        let stack_loc = |sim: &Self| -> Option<(Iid, usize)> {
            let (src, index) = match source {
                LinkCardSource::OwnStack(card) if card.host == host => {
                    (host, card.resolve(sim.game)?)
                }
                LinkCardSource::SourceStack { card } => (card.host, card.resolve(sim.game)?),
                _ => return None,
            };
            let (owner, _, _) = sim.find_field_instance(src)?;
            let len = zone_exit::zone_len(sim.game, ZoneId::Under(src, UnderPile::Stack))?;
            (owner == hp && index < len.saturating_sub(1)).then_some((src, index))
        };
        if !self.read_query(|r| {
            r.board
                .live_field_top(r.registry, host)
                .is_some_and(|card| card.is_digimon())
        })? {
            self.refuse(Some(host), FailReason::NotEligible);
            return Ok(false);
        }
        if let LinkCardSource::Hand(i) = source {
            self.probe_read_card(ZoneId::Hand(hp), i)?;
        }
        let card = match source {
            LinkCardSource::Hand(i) => self.game.players[hp].hand.get(i).cloned(),
            LinkCardSource::Trash(ti) => self.game.players[hp].trash.get(ti).cloned(),
            LinkCardSource::OwnStack(_) | LinkCardSource::SourceStack { .. } => stack_loc(self)
                .and_then(|(src, si)| {
                    let (p, zone, ix) = self.find_field_instance(src)?;
                    let inst = match zone {
                        FieldZone::Battle => self.game.players[p].battle.get(ix)?,
                        FieldZone::Breeding => self.game.players[p].breeding.get(ix)?,
                    };
                    inst.stack
                        .get(si)
                        .filter(|c| !c.face_down)
                        .map(|c| c.card.clone())
                }),
            // NEW-1: the whole battle instance's TOP card becomes the link card. Peek only if
            // the source is the host owner's battle Digimon (§10-1-1 "your Digimon").
            LinkCardSource::Battle { iid } => self
                .find_instance(iid)
                .filter(|&(sp, _)| sp == hp)
                .and_then(|(sp, six)| {
                    self.game.players[sp].battle[six]
                        .stack
                        .last()
                        .map(|slot| slot.card.clone())
                }),
        };
        let Some(card) = card else {
            self.refuse(Some(host), FailReason::NothingToPlace);
            return Ok(false);
        };
        let Some(cost) = self.read_query(|r| match source {
            LinkCardSource::Battle { iid } => {
                let live = r.board.live_top(r.registry, iid)?;
                r.link_req_for(&live, hp, host).map(|req| req.cost)
            }
            _ => r
                .registry
                .get(&card)
                .and_then(|def| r.link_req_for(def, hp, host))
                .map(|req| req.cost),
        })?
        else {
            self.refuse(Some(host), FailReason::NotEligible);
            return Ok(false);
        };
        // Hold loose sources without inventing a hand slot. Failed payment restores this copy.
        let slot = match source {
            LinkCardSource::Hand(index) => {
                self.disclose_cards(ZoneId::Hand(hp), &[index], Recipients::Public)?;
                Some((ZoneId::Hand(hp), index))
            }
            LinkCardSource::Trash(index) => Some((ZoneId::Trash(hp), index)),
            LinkCardSource::OwnStack(_) | LinkCardSource::SourceStack { .. } => {
                stack_loc(self).map(|(src, index)| (ZoneId::Under(src, UnderPile::Stack), index))
            }
            LinkCardSource::Battle { .. } => None,
        };
        let reserved =
            slot.and_then(|(zone, index)| self.reserve_effect_play_card(hp, zone, index));
        if slot.is_some() && reserved.is_none() {
            return Ok(false);
        }
        let prepared = self.with_payment_preparation(
            hp,
            |sim| {
                let reduction = sim.poll_would_link(host, &card, generation)?;
                if sim.game.result.is_some() {
                    return Ok(None);
                }
                let amount = payment.amount(Some(cost), reduction);
                if amount.is_some_and(|cost| !sim.preparation_can_pay(hp, cost)) {
                    return Ok(None);
                }
                Ok(Some(amount))
            },
            |amount| *amount,
        );
        let amount = match prepared {
            Ok(amount) => amount,
            Err(question) => {
                if let Some(reserved) = reserved {
                    self.return_interrupted_effect_play(reserved);
                }
                return Err(question);
            }
        };
        let Some(amount) = amount else {
            if let Some(reserved) = reserved {
                self.return_failed_effect_play(reserved);
            }
            return Ok(false);
        };
        // A battle source stays intact until payment is known to fit. Would may remove it.
        if let LinkCardSource::Battle { iid } = source {
            let still_source = self.find_instance(iid).is_some_and(|(p, index)| {
                p == hp
                    && self.game.players[p].battle[index]
                        .stack
                        .last()
                        .is_some_and(|slot| slot.card == card)
            });
            if !still_source {
                self.refuse(Some(iid), FailReason::Gone);
                return Ok(false);
            }
        }
        if let LinkCardSource::Battle { iid } = source {
            if let Some(amount) = amount {
                self.pay_cost(hp, amount)?;
            }
            if !self.prepare_battle_move(iid, by_player, LeaveKind::Linked, generation)? {
                return Ok(false);
            }
            if self.find_field_instance(host).is_none() {
                return Ok(false);
            }
            let moved =
                self.commit_battle_move(iid, by_player, LeaveKind::Linked, generation, |sim| {
                    let Some((sp, six)) = sim.find_instance(iid) else {
                        return Ok(None);
                    };
                    if sim.game.players[sp].battle[six]
                        .stack
                        .last()
                        .is_none_or(|top| top.card != card)
                    {
                        return Ok(None);
                    }
                    let mut inst = sim.remove_battle_instance(sp, six, PileExit::Disclose)?;
                    let mut stack = std::mem::take(&mut inst.stack);
                    let Some(top) = stack.pop() else {
                        return Ok(None);
                    };
                    sim.trash_left_under_cards(
                        sp,
                        stack.into_iter().map(|c| c.card).collect(),
                        inst.links,
                    );
                    let placed = !sim.registry.get(&top.card).is_some_and(|d| d.token)
                        && sim.complete_link(hp, host, top.card.clone(), generation)?;
                    Ok(Some(BattleMove {
                        card: top.card,
                        requested: MoveDestination::Zone(ZoneId::Under(host, UnderPile::Links)),
                        destination: placed.then_some(MoveDestination::Zone(ZoneId::Under(
                            host,
                            UnderPile::Links,
                        ))),
                    }))
                })?;
            return Ok(moved.is_some_and(|m| m.destination.is_some()));
        }
        let result = self.atomic_step(|sim| {
            if let Some(amount) = amount {
                sim.pay_cost(hp, amount)?;
            }
            sim.complete_link(hp, host, card, generation)
        });
        if result.is_err()
            && let Some(reserved) = reserved
        {
            self.return_interrupted_effect_play(reserved);
        }
        result
    }

    /// §7-2 player DigiXros (`Action::DigiXros`): play the hand DigiXros card `hand_idx`. Routes
    /// through the shared [`Self::digixros_core`] with `trash_allowed = false`.
    /// Consumed materials leave their under-cards as rule residue (§4-7-8).
    pub(super) fn digixros(
        &mut self,
        player: Pid,
        hand_idx: usize,
        materials: &[XrosMaterial],
    ) -> Result<(), NeedDecision> {
        if self.probe_reads_active() && player == self.game.turn && self.game.phase == Phase::Main {
            self.probe_read_card(ZoneId::Hand(player), hand_idx)?;
        }
        if !self.read_query(|r| r.can_initiate_digixros(player, hand_idx))? {
            return Ok(());
        }
        self.digixros_core(player, XrosCardSource::Hand(hand_idx), materials, false, 0)?;
        Ok(())
    }

    /// Choose a requirement, then its fresh materials under group and source-zone caps.
    /// The real answer parser rechecks assignment and source eligibility.
    #[allow(clippy::too_many_arguments)]
    fn collect_xros_materials(
        &mut self,
        player: Pid,
        def: &'static CardDef,
        source_card: &CardId,
        allowances: (usize, usize),
        optional: bool,
        reserved: &[(ZoneId, usize)],
        pricing: (Payment, i32, Zone),
    ) -> Result<Option<(&'static XrosReq, Vec<XrosMaterial>)>, NeedDecision> {
        if !def.digixros.is_empty() {
            self.probe_read_zone(ZoneId::Hand(player))?;
        }
        let lines = def.digixros;
        // Avoid offering a requirement with no currently eligible materials.
        let viable: Vec<usize> = self.read_query(|reader| {
            lines
                .iter()
                .enumerate()
                .filter(|(_, req)| {
                    let cands: Vec<_> = reader
                        .enumerate_xros_candidates(player, req, allowances)
                        .into_iter()
                        .filter(|c| {
                            reader
                                .material_slot(player, c.material)
                                .is_some_and(|slot| !reserved.contains(&slot))
                        })
                        .collect();
                    let constraints = reader.xros_constraints(req, &cands, allowances);
                    (0..cands.len()).any(|i| constraints.accepts(&[i]))
                })
                .map(|(i, _)| i)
                .collect()
        })?;
        let req = match viable.as_slice() {
            [] => return Ok(None),
            [only] => match lines.get(*only) {
                Some(r) => r,
                None => return Ok(None),
            },
            _ => {
                let labels: Vec<PromptText> = viable
                    .iter()
                    .filter_map(|&i| lines.get(i).map(|req| xros_line_label(def.number, req)))
                    .collect();
                let k = self.ask_mode_prompts(player, labels, source_card, &XROS_LINE)?;
                match viable.get(k).and_then(|&i| lines.get(i)) {
                    Some(r) => r,
                    None => return Ok(None),
                }
            }
        };
        let cands = self.read_query(|r| {
            r.enumerate_xros_candidates(player, req, allowances)
                .into_iter()
                .filter(|c| {
                    r.material_slot(player, c.material)
                        .is_some_and(|slot| !reserved.contains(&slot))
                })
                .collect::<Vec<_>>()
        })?;
        if cands.is_empty() {
            return Ok(None);
        }
        let constraints = self.read_query(|r| r.xros_constraints(req, &cands, allowances))?;
        let min = usize::from(!optional);
        let ix = crate::decision::gateway::read(
            self.answers,
            &mut self.used,
            Some(&self.decisions),
            AnswerPolicy {
                chooser: player,
                scope: DecisionScope::default(),
                decline: None,
                automatic: None,
            },
            |answer| match answer {
                Answer::Indices(ix) if ix.len() >= min && constraints.accepts(ix) => {
                    Some(ix.clone())
                }
                _ => None,
            },
        );
        let Some(ix) = ix else {
            let preview = self.read_query(|r| {
                r.material_preview(
                    player,
                    source_card,
                    pricing.0,
                    pricing.1,
                    MaterialPlayMode::DigiXros(req.cost_reduction),
                    constraints
                        .capacities
                        .iter()
                        .sum::<usize>()
                        .min(cands.len()),
                    pricing.2,
                )
            })?;
            return Err(NeedDecision::new(Decision {
                chooser: player,
                kind: DecisionKind::ChooseMaterials {
                    options: cands.iter().map(|c| c.display.clone()).collect(),
                    zones: cands.iter().map(|c| c.zone).collect(),
                    locations: cands.iter().map(MaterialCandidate::location).collect(),
                    requirements: req
                        .materials
                        .iter()
                        .map(|spec| {
                            GroupLabel::Text(xros_spec_label(
                                def.number,
                                spec,
                                Distinct::for_sole_slot(req),
                                spec.max,
                            ))
                        })
                        .collect(),
                    constraints,
                    min,
                    optional,
                    preview: Some(preview),
                },
                prompt: DecisionPrompt::system_labeled(
                    PickIntent::Choose,
                    source_card.clone(),
                    if optional {
                        XROS_OPTIONAL_MATERIALS.text().clone()
                    } else {
                        XROS_MATERIALS.text().clone()
                    },
                ),
            }));
        };
        if ix.is_empty() {
            return Ok(None);
        }
        Ok(Some((
            req,
            ix.into_iter()
                .filter_map(|i| cands.get(i).map(|c| c.material))
                .collect(),
        )))
    }

    fn order_xros_materials(
        &mut self,
        player: Pid,
        card: &CardId,
        req: &XrosReq,
        materials: Vec<XrosMaterial>,
        allowances: (usize, usize),
    ) -> Result<Option<Vec<XrosMaterial>>, NeedDecision> {
        let (cands, constraints, selected) = self.read_query(|r| {
            let cands = r.enumerate_xros_candidates(player, req, allowances);
            let constraints = r.xros_constraints(req, &cands, allowances);
            let selected = r.xros_indices(player, &materials, &cands);
            (cands, constraints, selected)
        })?;
        let Some(selected) = selected else {
            return Ok(None);
        };
        self.order_materials(player, card, cands, constraints, selected)
    }

    pub(super) fn order_materials(
        &mut self,
        player: Pid,
        card: &CardId,
        cands: Vec<MaterialCandidate>,
        constraints: MaterialConstraints,
        selected: Vec<usize>,
    ) -> Result<Option<Vec<XrosMaterial>>, NeedDecision> {
        Ok(self
            .order_material_indices(player, card, &cands, constraints, selected, &XROS_ORDER)?
            .map(|order| {
                order
                    .into_iter()
                    .rev()
                    .filter_map(|i| cands.get(i).map(|c| c.material))
                    .collect()
            }))
    }

    /// The shared top-first order choice; callers retain ownership of the physical materials.
    pub(super) fn order_material_indices(
        &mut self,
        player: Pid,
        card: &CardId,
        cands: &[MaterialCandidate],
        constraints: MaterialConstraints,
        selected: Vec<usize>,
        prompt: &PromptText,
    ) -> Result<Option<Vec<usize>>, NeedDecision> {
        let Some(default) = constraints.complete_order(&selected, &[]) else {
            return Ok(None);
        };
        let order = if constraints.needs_order(&selected) {
            let answer = crate::decision::gateway::read(
                self.answers,
                &mut self.used,
                Some(&self.decisions),
                AnswerPolicy {
                    chooser: player,
                    scope: DecisionScope::default(),
                    decline: None,
                    automatic: None,
                },
                |answer| match answer {
                    Answer::Indices(ix)
                        if ix.len() == selected.len()
                            && constraints.complete_order(&selected, ix).as_ref() == Some(ix) =>
                    {
                        Some(ix.clone())
                    }
                    _ => None,
                },
            );
            match answer {
                Some(order) => order,
                None => {
                    return Err(NeedDecision::new(Decision {
                        chooser: player,
                        kind: DecisionKind::OrderCards {
                            options: cands.iter().map(|c| c.display.clone()).collect(),
                            zones: cands.iter().map(|c| c.zone).collect(),
                            locations: cands.iter().map(MaterialCandidate::location).collect(),
                            constraints,
                            selected,
                        },
                        prompt: DecisionPrompt::system_labeled(
                            PickIntent::Choose,
                            card.clone(),
                            prompt.clone(),
                        ),
                    }));
                }
            }
        } else {
            default
        };
        Ok(Some(order))
    }

    /// Hand and effect-driven Trash use the same Would, material validation and pricing.
    pub(super) fn digixros_core(
        &mut self,
        player: Pid,
        source: XrosCardSource,
        declared: &[XrosMaterial],
        by_effect: bool,
        generation: u32,
    ) -> Result<Option<Iid>, NeedDecision> {
        let prepared = self.prepare_material_play(
            player,
            source,
            declared,
            by_effect,
            |sim, card, preparation, declared| {
                let Some(def) = sim.registry.get(card) else {
                    return Ok(None);
                };
                if def.digixros.is_empty()
                    || def.cant_be_played_to_the_field()
                    || sim.read_query(|r| r.cant_play_digimon_under_dp(player, card))?
                    || (by_effect && sim.effect_play_is_blocked(player, card, Zone::Trash)?)
                {
                    return Ok(None);
                }
                let trash = if by_effect
                    || sim.read_query(|r| r.printed_xros_trash_allowed(player, def))?
                {
                    usize::MAX
                } else {
                    preparation.trash
                };
                let allowances = (preparation.under_tamer, trash);
                let (req, materials) = if declared.is_empty() {
                    let Some(chosen) = sim.collect_xros_materials(
                        player,
                        def,
                        card,
                        allowances,
                        false,
                        &[],
                        (Payment::FULL, preparation.reduction, Zone::BattleArea),
                    )?
                    else {
                        return Ok(None);
                    };
                    chosen
                } else {
                    let Some(req) = sim.read_query(|r| {
                        def.digixros.iter().find(|req| {
                            r.xros_materials_accepted(player, declared, req, allowances)
                        })
                    })?
                    else {
                        return Ok(None);
                    };
                    (req, declared.to_vec())
                };
                if !sim.read_query(|r| {
                    r.xros_materials_accepted(player, &materials, req, allowances)
                })? {
                    return Ok(None);
                }
                let Some(materials) =
                    sim.order_xros_materials(player, card, req, materials, allowances)?
                else {
                    return Ok(None);
                };
                let reduction = MaterialPlayMode::DigiXros(req.cost_reduction);
                Ok(Some((materials, reduction)))
            },
            generation,
        )?;
        let Some(prepared) = prepared else {
            return Ok(None);
        };
        self.enter_prepared_material_play(prepared, generation)
    }

    pub(super) fn prepare_xros_materials(
        &mut self,
        groups: &[(Pid, Vec<XrosMaterial>)],
        handles: &mut Vec<usize>,
        generation: u32,
    ) -> Result<Vec<PreparedXrosMaterial>, NeedDecision> {
        let mut selected = Vec::new();
        for (member, (player, materials)) in groups.iter().enumerate() {
            for &material in materials {
                let Some((zone, index)) =
                    self.read_op_query(|r| r.material_slot(*player, material))?
                else {
                    continue;
                };
                let Some(handle) = self
                    .decisions
                    .information
                    .track_private(self.game, zone, index, *player)
                else {
                    continue;
                };
                handles.push(handle);
                selected.push(PreparedXrosMaterial {
                    member,
                    player: *player,
                    material,
                    zone,
                    handle,
                });
            }
        }
        for player in 0..self.game.players.len() {
            let hand: Vec<_> = selected
                .iter()
                .filter_map(|selected| {
                    (selected.zone == ZoneId::Hand(player))
                        .then(|| {
                            self.decisions
                                .information
                                .tracked_slot(selected.handle)
                                .map(|(_, i)| i)
                        })
                        .flatten()
                })
                .collect();
            self.disclose_cards(ZoneId::Hand(player), &hand, Recipients::Public)?;
        }
        let battle: Vec<_> = selected
            .iter()
            .filter_map(|selected| match selected.material {
                XrosMaterial::Battle(iid) | XrosMaterial::Wildcard(iid) => Some(iid),
                _ => None,
            })
            .collect();
        let ready =
            self.prepare_battle_moves(&battle, None, LeaveKind::PlacedUnderCard, generation)?;
        selected.retain(|selected| match selected.material {
            XrosMaterial::Battle(iid) | XrosMaterial::Wildcard(iid) => ready.contains(&iid),
            _ => true,
        });
        Ok(selected)
    }

    pub(super) fn take_xros_materials(
        &mut self,
        selected: Vec<PreparedXrosMaterial>,
        count: usize,
        generation: u32,
    ) -> Result<Vec<(Vec<CardInstance>, usize)>, NeedDecision> {
        let mut battle = Vec::new();
        for selected in &selected {
            if let XrosMaterial::Battle(iid) | XrosMaterial::Wildcard(iid) = selected.material
                && let Some(slot) = self.decisions.information.tracked_slot(selected.handle)
                && slot.0 == selected.zone
                && self.read_query(|r| r.material_slot(selected.player, selected.material))?
                    == Some(slot)
            {
                battle.push(iid);
            }
        }
        let mut moved = self.commit_battle_materials(&battle, None, generation)?;
        let mut groups = vec![(Vec::new(), 0usize); count];
        for selected in selected {
            let Some((placed, placed_count)) = groups.get_mut(selected.member) else {
                continue;
            };
            if let XrosMaterial::Battle(iid) | XrosMaterial::Wildcard(iid) = selected.material {
                if let Some(index) = moved.iter().position(|(id, _)| *id == iid) {
                    let (_, card) = moved.remove(index);
                    *placed_count += usize::from(card.fulfills());
                    if card.destination == Some(MoveDestination::PlayMaterial) {
                        placed.push(card.card);
                    }
                }
                continue;
            }
            let Some((zone, index)) = self.decisions.information.tracked_slot(selected.handle)
            else {
                continue;
            };
            if zone == selected.zone
                && let Some(card) = self.remove_card(zone, index)
            {
                *placed_count += 1;
                placed.push(card);
            }
        }
        Ok(groups)
    }

    /// §7-2-2-3: choose every material before any placement changes the board.
    pub(super) fn effect_play_materials(
        &mut self,
        plays: &[SpecialPlayRequest],
        generation: u32,
    ) -> Result<Vec<SpecialPlayMaterials>, NeedDecision> {
        let mut reserved = Vec::new();
        let mut groups = Vec::new();
        let mut modes = Vec::new();
        for play in plays {
            let SpecialPlayRequest {
                player,
                card,
                allowances,
                payment,
                reduction,
                destination,
            } = play;
            let Some(def) = self.registry.get(card) else {
                groups.push((*player, Vec::new()));
                modes.push((MaterialPlayMode::DigiXros(0), 0));
                continue;
            };
            let (materials, mode) = if let Some(req) = &def.assembly {
                let materials = self
                    .choose_assembly_materials(
                        *player,
                        card,
                        req,
                        &[],
                        &reserved,
                        (*payment, *reduction, *destination),
                    )?
                    .unwrap_or_default();
                let discount = if materials.is_empty() {
                    0
                } else {
                    req.discount
                };
                (materials, MaterialPlayMode::Assembly(discount))
            } else {
                let trash = if self.read_query(|r| r.printed_xros_trash_allowed(*player, def))? {
                    usize::MAX
                } else {
                    allowances.1
                };
                let allowances = (allowances.0, trash);
                match self.collect_xros_materials(
                    *player,
                    def,
                    card,
                    allowances,
                    true,
                    &reserved,
                    (*payment, *reduction, *destination),
                )? {
                    Some((req, materials)) => (
                        self.order_xros_materials(*player, card, req, materials, allowances)?
                            .unwrap_or_default(),
                        MaterialPlayMode::DigiXros(req.cost_reduction),
                    ),
                    None => (Vec::new(), MaterialPlayMode::DigiXros(0)),
                }
            };
            for material in &materials {
                if let Some(slot) = self.read_query(|r| r.material_slot(*player, *material))? {
                    reserved.push(slot);
                }
            }
            modes.push((mode, materials.len()));
            groups.push((*player, materials));
        }
        let mut handles = Vec::new();
        let result = (|| {
            let mut selected = self.prepare_xros_materials(&groups, &mut handles, generation)?;
            // §7-3-2-4/7: a lost Assembly material prevents the entire placement, not the play.
            // Other members' WouldLeave processing may have moved one of its reserved copies.
            for (member, (mode, required)) in modes.iter_mut().enumerate() {
                if !matches!(mode, MaterialPlayMode::Assembly(_)) {
                    continue;
                }
                let present = selected
                    .iter()
                    .filter(|m| {
                        m.member == member
                            && self
                                .decisions
                                .information
                                .tracked_slot(m.handle)
                                .is_some_and(|(zone, _)| zone == m.zone)
                    })
                    .count();
                if present != *required {
                    selected.retain(|m| m.member != member);
                    *mode = MaterialPlayMode::Assembly(0);
                }
            }
            let before = self.probe_reads_active().then(|| {
                (
                    self.game.clone(),
                    self.decisions.information.clone(),
                    self.events.len(),
                    self.refusals.len(),
                    self.notes.len(),
                    self.loop_births.clone(),
                    self.loop_execution.checkpoint(),
                )
            });
            let result = self.take_xros_materials(selected, plays.len(), generation);
            if result.is_err()
                && let Some((game, information, events, refusals, notes, births, execution)) =
                    before
            {
                *self.game = game;
                self.loop_births = births;
                self.loop_execution.rollback(execution);
                self.decisions.information = information;
                self.events.truncate(events);
                self.refusals.truncate(refusals);
                self.notes.truncate(notes);
                if let Some(probe) = &mut self.probe {
                    probe.hidden_rollback_frame = None;
                }
            }
            result
        })();
        for handle in handles {
            self.decisions.information.release_tracked(handle);
        }
        result.map(|groups| {
            groups
                .into_iter()
                .zip(modes)
                .map(|((cards, count), (mode, selected))| SpecialPlayMaterials {
                    reduction: mode.amount(count, selected),
                    xros_count: matches!(mode, MaterialPlayMode::DigiXros(_))
                        .then_some(count)
                        .filter(|n| *n > 0),
                    cards,
                })
                .collect()
        })
    }

    /// M9a (BT10-104 Immortal Ruler): the executor behind [`Op::DigiXrosFromTrash`] — an
    /// effect-driven DigiXros playing the Xros card from `player`'s trash, with TRASH materials
    /// allowed. Resolves the trash card's `CardDef` and routes through the one
    /// [`Self::digixros_core`] (`trash_allowed = true`). No-op for an out-of-range index / a card
    /// with no `[DigiXros]`. Reports the Digimon the DigiXros played.
    pub(super) fn digixros_from_trash(
        &mut self,
        player: Pid,
        trash_idx: usize,
        materials: &[XrosMaterial],
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        if player >= self.game.players.len() {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::Failed);
        }
        let Some(card) = self.game.players[player].trash.get(trash_idx).cloned() else {
            self.refuse(None, FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        if self.registry.get(&card).is_none() {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::Failed);
        }
        Ok(OpReport::entered(self.digixros_core(
            player,
            XrosCardSource::Trash(trash_idx),
            materials,
            true,
            generation,
        )?))
    }

    pub(super) fn use_option(&mut self, player: Pid, hand_idx: usize) -> Result<(), NeedDecision> {
        // M4 (BT8-057): "your opponent can't use Option cards" — a no-op if `player` is
        // locked (defense-in-depth: `legal_actions` already drops it via `can_use_option`, but a
        // directly-submitted action must also be refused, never partially applied).
        if self.read_query(|r| r.option_use_locked(player))? {
            // A use was actually submitted and refused — not merely enumerated.
            #[cfg(test)]
            crate::state::note_rule_lock(self.game, self.registry, |lock, holder| {
                holder != player && matches!(lock, RuleLock::OpponentUseOption)
            });
            return Ok(());
        }
        // §6-5/§9-1: legality (turn/phase/colour) + the use cost (no-op if illegal).
        if self.probe_reads_active() && player == self.game.turn && self.game.phase == Phase::Main {
            self.probe_read_card(ZoneId::Hand(player), hand_idx)?;
        }
        let Some(_) = self.read_query(|r| r.use_option_plan(player, hand_idx))? else {
            return Ok(());
        };
        self.use_option_free(
            player,
            OptionUseSource::Hand(hand_idx),
            Payment::FULL,
            false,
            false,
            0,
        )
        .map(|_| ())
    }

    fn pay_option_use(
        &mut self,
        player: Pid,
        card: &CardInstance,
        zone: CardZone,
        payment: Payment,
        generation: u32,
    ) -> Result<Option<OptionUseFacts>, NeedDecision> {
        let prepared = self.with_payment_preparation(
            player,
            |sim| {
                // §9-1-6: immediate processing precedes payment and the use-cost snapshot.
                let would_use = sim.poll_would_be_used(player, card, zone, generation)?;
                if sim.game.result.is_some() {
                    return Ok(None);
                }
                let (facts, base, reduction) = sim.read_query(|r| {
                    let def = r.registry.get(card);
                    let cost = def.map_or(CardNumber::ABSENT, |d| {
                        r.board.option_use_cost(r.registry, player, zone, d)
                    });
                    let base =
                        def.and_then(|d| option_payment_base(r.board, r.registry, player, zone, d));
                    let reduction = r.card_cost_mod_reduction(player, card);
                    (OptionUseFacts::new(cost), base, reduction)
                })?;
                let paid = payment.amount(base, reduction.saturating_add(would_use));
                if paid.is_some_and(|cost| !sim.preparation_can_pay(player, cost)) {
                    return Ok(None);
                }
                #[cfg(test)]
                if payment.amount(base, would_use) != paid {
                    crate::trace::record_field("play_cost_mods", card);
                }
                Ok(Some((facts, paid)))
            },
            |(_, paid)| *paid,
        )?;
        let Some((facts, paid)) = prepared else {
            return Ok(None);
        };
        if let Some(paid) = paid {
            self.pay_cost(player, paid)?;
        }
        Ok(Some(facts))
    }

    /// Shared use declaration: validate the source, reserve it, prepare payment, then resolve Main.
    /// Effect-driven uses waive phase/turn limits; Payment and waive_color carry only explicit waivers.
    pub(super) fn use_option_free(
        &mut self,
        player: Pid,
        source: OptionUseSource,
        payment: Payment,
        used_to_security: bool,
        waive_color: bool,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        if player >= self.game.players.len() {
            self.refuse(None, FailReason::Malformed);
            return Ok(false);
        }
        // M4 (BT8-057): "your opponent can't use Option cards" applies to an EFFECT-driven
        // use too (§9-1 "using" is the gated act regardless of how it is initiated) — a no-op if
        // `player` is locked. The ＜Delay＞ `ActivateMain` path is separate and never routes here.
        if self.read_query(|r| r.option_use_locked(player))? {
            // A use was actually submitted and refused — not merely enumerated.
            #[cfg(test)]
            crate::state::note_rule_lock(self.game, self.registry, |lock, holder| {
                holder != player && matches!(lock, RuleLock::OpponentUseOption)
            });
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(false);
        }
        // Peek + validate WITHOUT consuming yet — only a fully valid source leaves its zone.
        if let OptionUseSource::Hand(i) = source {
            self.probe_read_card(ZoneId::Hand(player), i)?;
        }
        let card = match source {
            OptionUseSource::Hand(i) => self.game.players[player].hand.get(i).cloned(),
            OptionUseSource::Trash(i) => self.game.players[player].trash.get(i).cloned(),
            OptionUseSource::Revealed { batch, offset } => self
                .game
                .owned_deck_reveal(batch.0)
                .filter(|owned| owned.player == player)
                .and_then(|owned| owned.slots.get(offset.0))
                .and_then(Option::as_ref)
                .cloned(),
            OptionUseSource::UnderInstance { card } => {
                let host = card.host;
                let Some(stack_idx) = card.resolve(self.game) else {
                    return Ok(false);
                };
                self.find_instance(host).and_then(|(p, ix)| {
                    if p != player {
                        return None; // only cards stored under the user's OWN Tamer
                    }
                    let stack = &self.game.players[p].battle[ix].stack;
                    // Only a card BELOW the top is a stored card — the Tamer's face stays.
                    (stack_idx < stack.len().saturating_sub(1))
                        .then(|| {
                            stack
                                .get(stack_idx)
                                .filter(|c| !c.face_down)
                                .map(|c| c.card.clone())
                        })
                        .flatten()
                })
            }
        };
        let Some(card) = card else {
            match source {
                OptionUseSource::Hand(_)
                | OptionUseSource::Trash(_)
                | OptionUseSource::Revealed { .. } => self.refuse(None, FailReason::Gone),
                OptionUseSource::UnderInstance { card } => {
                    let host = card.host;
                    let reason = if self.find_instance(host).is_none() {
                        FailReason::Gone
                    } else {
                        FailReason::NothingToActOn
                    };
                    self.refuse(Some(host), reason);
                }
            }
            return Ok(false);
        };
        let Some(def) = self.registry.get(&card) else {
            self.refuse(None, FailReason::Malformed);
            return Ok(false);
        };
        // §9-1: usable as an Option — a DUAL card's Option side, or an Option-type card.
        if def.dual.is_none() && def.card_type != CardType::Option {
            self.refuse(None, FailReason::NotEligible);
            return Ok(false);
        }
        // §4-22: the colour requirement is NOT part of the waived COST — it binds unless this
        // effect explicitly waives it (M13, BT10-039 "without meeting its color requirements").
        if !waive_color && !self.read_query(|r| r.option_color_ok(player, def))? {
            self.refuse(None, FailReason::NotEligible);
            return Ok(false);
        }
        let from = match source {
            OptionUseSource::Hand(_) => Zone::Hand,
            OptionUseSource::Trash(_) => Zone::Trash,
            OptionUseSource::Revealed { .. } => Zone::DeckTop,
            OptionUseSource::UnderInstance { .. } => Zone::BattleArea,
        };
        // Hold the declared card through payment; §9-1-4 ends the declaration at Main.
        let cost_zone = match source {
            OptionUseSource::Hand(_) => CardZone::Hand,
            OptionUseSource::Trash(_) => CardZone::Trash,
            OptionUseSource::Revealed { .. } => CardZone::Deck,
            OptionUseSource::UnderInstance { .. } => CardZone::Under,
        };
        // Probe before removing the source: an unknown price must not consume a hidden card.
        self.read_op_query(|r| {
            (
                r.board.option_use_cost(r.registry, player, cost_zone, def),
                option_payment_base(r.board, r.registry, player, cost_zone, def),
            )
        })?;
        let reserved = match source {
            OptionUseSource::Hand(i) => {
                self.disclose_cards(ZoneId::Hand(player), &[i], Recipients::Public)?;
                self.reserve_effect_play_card(player, ZoneId::Hand(player), i)
            }
            OptionUseSource::Trash(i) => {
                self.reserve_effect_play_card(player, ZoneId::Trash(player), i)
            }
            OptionUseSource::UnderInstance { card } => {
                let Some(stack_idx) = card.resolve(self.game) else {
                    return Ok(false);
                };
                self.reserve_effect_play_card(
                    player,
                    ZoneId::Under(card.host, UnderPile::Stack),
                    stack_idx,
                )
            }
            // Like revealed evolution, retain the owned slot until payment succeeds.
            OptionUseSource::Revealed { .. } => None,
        };
        if reserved.is_none() && !matches!(source, OptionUseSource::Revealed { .. }) {
            return Ok(false);
        }
        let facts = match self.pay_option_use(player, &card, cost_zone, payment, generation) {
            Ok(Some(facts)) => facts,
            Ok(None) => {
                // §9-1-8: return the declared card; completed immediate processing remains.
                if let Some(reserved) = reserved {
                    self.return_failed_effect_play(reserved);
                }
                return Ok(false);
            }
            Err(question) => {
                if let Some(reserved) = reserved {
                    self.return_interrupted_effect_play(reserved);
                }
                return Err(question);
            }
        };
        if let OptionUseSource::Revealed { batch, offset } = source {
            let Some(card) = self.take_owned_revealed_card(batch.0, offset.0) else {
                return Ok(false);
            };
            self.retain_declaration(&card, ZoneId::Deck(player), player, KnownIdentity::PUBLIC);
        }
        let origin = if let Some(reserved) = reserved {
            ResolvingOptionOrigin::Reserved(reserved)
        } else if let OptionUseSource::Revealed { batch, offset } = source {
            ResolvingOptionOrigin::Revealed { batch, offset }
        } else {
            return Ok(false);
        };
        self.use_option_card_from(
            player,
            card,
            used_to_security,
            from,
            facts,
            generation,
            origin,
        )?;
        Ok(true)
    }

    /// The §9-1-4/-5 option-USE core, shared by `Action::UseOption` and every effect-driven use
    /// ([`Op::UseOptionFree`]). The CALLER has already gated legality (turn/phase/colour as
    /// applicable), reserved `card` from its source zone, and paid any
    /// cost (§9-1-9). This runs the `[Main]` boxes, honours the placement-marker family
    /// (place-in-battle §16-17 / face-up-on-security top & bottom) and ＜Arts Digivolve＞ (§4-20),
    /// applies the §9-1-5 trash unless a marker placed the card, and fires the single
    /// [`Event::OptionUsed`] emit (N4). `[Security]` Option resolution and ＜Delay＞ `ActivateMain`
    /// never come through here — they are not "uses" (§4-22), so they never emit `OptionUsed`.
    /// D7 (BT25-104, Q6496/Q6497/Q6498): the [`crate::Op::ActivateOptionSideMain`]
    /// executor — "Activate 1 [Main] effect on this card's Option side". Runs the DUAL
    /// `card`'s [`DualSide::option_effect`] `[Main]` box(es) directly, applying their ops with
    /// the OPTION-SIDE source typing ([`Sim::apply_option_side_ops`] — Q6498: Digimon-effect
    /// immunity does not block them, Option-effect immunity does). Per Q6497 this is NOT a
    /// "use": no use cost, no §4-22 colour gate, no `Event::OptionUsed`, no `WouldBeUsed`
    /// window, no §9-1-5 trash, and none of the used-card placement markers apply (the card
    /// stays where it is — for BT25-104, on the field as a Digimon). Pausable / replay-safe
    /// (the `Op::ForceAttack` reentry pattern). A non-DUAL / unknown `card` is a no-op.
    pub(super) fn activate_option_side_main(
        &mut self,
        player: Pid,
        card: CardId,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let main: &'static [Effect] = match self.registry.get(&card).and_then(|d| d.dual.as_ref()) {
            Some(dual) => dual.option_effect,
            None => {
                // A card the registry does not know is malformed input; a known card without an
                // Option side has no `[Main]` to activate.
                let reason = if self.registry.get(&card).is_none() {
                    FailReason::Malformed
                } else {
                    FailReason::NotEligible
                };
                self.refuse(None, reason);
                return Ok(false);
            }
        };
        // Chain spine: name the Option side resolving (the activating Digimon box already
        // logged its own activation via `run_effect`). The use itself is the activation (§9-1):
        // the line is written before its boxes run, whatever they answer.
        let activation = self.begin_option_activation(&card, player, main);
        for (box_i, eff) in main.iter().enumerate().filter(|(_, e)| e.is_use_main()) {
            if self.game.result.is_some() {
                break;
            }
            // The card is not resolving as a field instance here (`self_iid = None` — the
            // Option-side body reads `controller`/board only, like a §9-1 use).
            let site = RunSite::new(eff, None, Some(card.clone()), player, Event::TurnEnded);
            let (outcome, _) = self.run_activated_at(
                &site,
                None,
                Activation::UsedOption(&activation),
                EffectSource::option_side(&card, BoxIdx::DualOption(box_i)),
            )?;
            self.resolve_and_apply(outcome, &site, |sim, ops| {
                sim.apply_option_side_ops(ops, &card, BoxIdx::DualOption(box_i), player, generation)
            })?;
        }
        Ok(true)
    }

    #[cfg(test)]
    pub(super) fn use_option_card(
        &mut self,
        player: Pid,
        card: CardInstance,
        // M14 (BT10-041 Sakuyamon: Maid Mode): when `true`, the §9-1-5 used-Option that
        // WOULD be trashed instead lands FACE DOWN on top of `player`'s security stack (§3-1-3-5).
        // Q1960/Q5451: this redirect applies ONLY to the trash-bound landing — every other landing
        // (place-in-battle / link / face-up-on-security / Arts-Digivolve) consumed the card already
        // and supersedes the redirect.
        used_to_security: bool,
        facts: OptionUseFacts,
    ) -> Result<(), NeedDecision> {
        self.use_option_card_from(
            player,
            card,
            used_to_security,
            Zone::Hand,
            facts,
            0,
            ResolvingOptionOrigin::RuntimeFixture,
        )
    }

    #[allow(clippy::too_many_arguments)] // The original source receipt follows the same physical Option.
    fn use_option_card_from(
        &mut self,
        player: Pid,
        card: CardInstance,
        used_to_security: bool,
        from: Zone,
        facts: OptionUseFacts,
        generation: u32,
        origin: ResolvingOptionOrigin,
    ) -> Result<(), NeedDecision> {
        // §9-1-4: the Option leaves its source area when its first Main effect activates.
        self.game.finish_declaration(card.identity);
        self.refresh_persistent_order()?;
        // The `[Main]` list: a DUAL card's Option side, else the card's printed effects (§9-1).
        // The caller validated usability; an unregistered card degenerates to "no boxes → trash".
        // `from_dual` decides the box ANCHOR family below: `dual.option_effect[i]` and
        // `effects[i]` are different slices, so the same `i` names different printed boxes.
        let (main, from_dual): (&'static [Effect], bool) = match self.registry.get(&card) {
            Some(def) => match &def.dual {
                Some(dual) => (dual.option_effect, true),
                None => (def.effects, false),
            },
            None => (&[], false),
        };
        // The chain spine: name the Option being used (owned by the player using it).
        // The use itself is the activation (§9-1): the line is written before its `[Main]`
        // boxes run, whatever they answer — the replay path below does not log this itself.
        let activation = self.begin_option_activation(&card, player, main);
        // Only use-time Main boxes participate; Delay has a separate field activation.
        let mut placement = OptionPlacement {
            from: Some(from),
            ..OptionPlacement::default()
        };
        let mut landed = false;
        for (box_i, eff) in main.iter().enumerate().filter(|(_, e)| e.is_use_main()) {
            if self.game.result.is_some() {
                break;
            }
            let box_idx = if from_dual {
                BoxIdx::DualOption(box_i)
            } else {
                BoxIdx::Effect(box_i)
            };
            // Run synchronously via the replay path; the Option is not a field
            // instance (self_iid = None). `[Counter]` (§11-3) Option timing deferred.
            let site = RunSite::new(
                eff,
                None,
                Some(card.number().clone()),
                player,
                Event::TurnEnded,
            );
            let site = site.deferred();
            let (outcome, _) = self.run_activated_at(
                &site,
                None,
                Activation::UsedOption(&activation),
                EffectSource::option_side(&card, box_idx),
            )?;
            let mut current = OptionPlacement {
                placed: placement.placed,
                from: Some(from),
            };
            // The marker interpretation serves step 1 and every `Then` step alike.
            self.resolve_and_apply(outcome, &site, |sim, ops| {
                // A8 §16-17: a `PlaceThisOptionInBattle` marker suppresses the §9-1-5 trash and
                // turns the used card into a battle-area Option instance instead. M8 (ST20-15) /
                // G3 (ST21-15): the `PlaceThisCardFaceUpOnSecurity{,Bottom}` markers likewise
                // suppress the trash and send the used card FACE UP onto its user's security
                // stack (top / bottom). A card sets at most one.
                let mut real_ops = Vec::with_capacity(ops.len());
                let mut applied = Applied::from_reports(Vec::new());
                for op in ops {
                    if sim.game.result.is_some() {
                        break;
                    }
                    if matches!(
                        op,
                        Op::PlaceThisOptionInBattle
                            | Op::PlaceThisOptionUnderDigimon { .. }
                            | Op::PlaceThisCardFaceUpOnSecurity
                            | Op::PlaceThisCardFaceUpOnSecurityBottom
                            | Op::PlaceThisCardFaceDownOnSecurity
                            | Op::PlaceThisCardFaceDownOnSecurityBottom
                    ) {
                        // Keep each report at the op's original index and land before any following
                        // op or Then can inspect the board. Only one marker may consume this card.
                        applied.extend(sim.apply_option_side_ops(
                            std::mem::take(&mut real_ops),
                            &card,
                            box_idx,
                            player,
                            generation,
                        )?);
                        if sim.game.result.is_some() {
                            break;
                        }
                        #[cfg(test)]
                        crate::trace::record(
                            "OP",
                            Some(&format!("{}#{}", card, box_idx.suffix())),
                            &op,
                        );
                        let report = if current.placed {
                            OpReport::Failed
                        } else {
                            sim.place_used_option_now(player, &card, from, op, generation)?
                        };
                        current.placed |= report.took();
                        applied.push(report);
                    } else if let Op::LinkThisCard { target } = op {
                        // Attach immediately, as with the placement markers above:
                        // subsequent ops in the SAME box must read the post-link board (the
                        // link DP is live, the C-2 prediction contract). Flush the ops queued
                        // so far first so in-box op order is preserved. Free (no cost), but
                        // the §10-1 `[Link Condition]` still binds against the target's
                        // CURRENT top: a failing target (or a second marker) is a no-op and
                        // the card falls through to the §9-1-5 trash.
                        // D7: a DUAL card's Option side types as an OPTION effect (Q6498).
                        applied.extend(sim.apply_option_side_ops(
                            std::mem::take(&mut real_ops),
                            &card,
                            box_idx,
                            player,
                            generation,
                        )?);
                        if sim.game.result.is_some() {
                            break;
                        }
                        #[cfg(test)]
                        crate::trace::record(
                            "OP",
                            Some(&format!("{}#{}", card, box_idx.suffix())),
                            &op,
                        );
                        let report = if current.placed {
                            sim.refuse(Some(target), FailReason::NotEligible);
                            OpReport::Failed
                        } else {
                            sim.link_resolving_card(&card, player, target, generation)?
                        };
                        current.placed |= report.took();
                        applied.push(report);
                    } else {
                        real_ops.push(op);
                    }
                }
                // ST13-14 + D7 (Q6498): tag the ops with this card as an OPTION-SIDE
                // source — a plain Option types identically to before, and a DUAL card's
                // Option-side [Main] now correctly types as an Option effect (its printed
                // `card_type` is Digimon, which used to trip the opponent-Digimon immunity).
                if sim.game.result.is_none() {
                    applied.extend(
                        sim.apply_option_side_ops(real_ops, &card, box_idx, player, generation)?,
                    );
                }
                Ok(applied)
            })?;
            placement.placed = current.placed;
            if self.game.result.is_some() {
                self.finish_site(&site, Ok(()))?;
                break;
            }
            // §9-1-5: the first Main's completion owns the used Option's immediate landing.
            if !landed {
                self.land_used_option(
                    player,
                    &card,
                    &placement,
                    used_to_security,
                    facts.clone(),
                    generation,
                )?;
                landed = true;
                placement.placed = true;
            }
            self.finish_site(&site, Ok(()))?;
        }
        if self.game.result.is_some() {
            self.finalize_terminal_option(&card, origin);
            return Ok(());
        }
        if !landed {
            self.land_used_option(
                player,
                &card,
                &placement,
                used_to_security,
                facts,
                generation,
            )?;
        }
        Ok(())
    }

    fn finalize_terminal_option(&mut self, card: &CardInstance, origin: ResolvingOptionOrigin) {
        if self.game.owns_physical_card(card) {
            return;
        }
        match origin {
            ResolvingOptionOrigin::Reserved(reserved) => {
                self.return_interrupted_effect_play(reserved)
            }
            ResolvingOptionOrigin::Revealed { batch, offset } => {
                let slot = self
                    .game
                    .owned_deck_reveal(batch.0)
                    .and_then(|held| held.slots.get(offset.0));
                if slot.is_some_and(Option::is_none)
                    && let Some(slot) = self
                        .game
                        .owned_reveal_slot_mut(batch.0)
                        .and_then(Option::as_mut)
                        .and_then(|held| held.slots.get_mut(offset.0))
                {
                    *slot = Some(card.clone());
                } else {
                    self.game.pending_play_under_cards.push(card.clone());
                }
            }
            #[cfg(test)]
            ResolvingOptionOrigin::RuntimeFixture => {
                // Runtime test callers without a reservation still retain physical ownership.
                self.game.pending_play_under_cards.push(card.clone());
                self.game.ensure_card_ids();
            }
        }
    }

    /// A self-placement marker consumes the in-flight Option now, at its own report slot.
    fn place_used_option_now(
        &mut self,
        player: Pid,
        card: &CardInstance,
        from: Zone,
        op: Op,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        Ok(match op {
            Op::PlaceThisOptionInBattle => self
                .enter_option_in_battle(player, card.clone(), generation)?
                .map_or(OpReport::Failed, OpReport::Played),
            Op::PlaceThisOptionUnderDigimon { host } => {
                let placement_origin = self.capture_under_placement_origin(
                    Some(EffectSource::option_side(card.number(), BoxIdx::Keyword)),
                    player,
                )?;
                OpReport::taken_if(self.bury_used_option_under(
                    host,
                    card.clone(),
                    player,
                    generation,
                    placement_origin,
                )?)
            }
            Op::PlaceThisCardFaceUpOnSecurity
            | Op::PlaceThisCardFaceUpOnSecurityBottom
            | Op::PlaceThisCardFaceDownOnSecurity
            | Op::PlaceThisCardFaceDownOnSecurityBottom => {
                if self.cant_add_security_by_effect(player) {
                    self.refuse(None, FailReason::PlayerLocked);
                    return Ok(OpReport::Failed);
                }
                if !self.security_accepts_insertion(player) {
                    return Ok(OpReport::Failed);
                }
                let faceup = !matches!(
                    op,
                    Op::PlaceThisCardFaceDownOnSecurity | Op::PlaceThisCardFaceDownOnSecurityBottom
                );
                let bottom = matches!(
                    op,
                    Op::PlaceThisCardFaceUpOnSecurityBottom
                        | Op::PlaceThisCardFaceDownOnSecurityBottom
                );
                if faceup {
                    self.insert_security_card(
                        player,
                        if bottom { 0 } else { usize::MAX },
                        SecCard::up(card.clone()),
                    );
                } else {
                    // The used card is public even when its destination is face down.
                    self.insert_known_card(
                        ZoneId::Security(player),
                        if bottom { 0 } else { usize::MAX },
                        card.clone(),
                        KnownIdentity::PUBLIC,
                    );
                }
                self.events.push(ClientEvent::Moved {
                    player,
                    from,
                    to: Zone::Security,
                    cards: vec![faceup.then(|| card.number().clone())],
                    from_iid: None,
                });
                self.emit_trigger(
                    Event::CardAddedToSecurity {
                        members: vec![(
                            player,
                            SecurityAdd::placed(faceup, vec![card.number().clone()]),
                        )],
                    },
                    generation,
                )?;
                OpReport::Took
            }
            _ => unreachable!("only self-placement markers reach this handler"),
        })
    }

    /// Only an Option still in flight needs its default landing. Explicit markers already landed.
    fn land_used_option(
        &mut self,
        player: Pid,
        card: &CardInstance,
        placement: &OptionPlacement,
        used_to_security: bool,
        facts: OptionUseFacts,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if self.game.result.is_some() {
            return Ok(());
        }
        let from = placement.from.unwrap_or(Zone::Hand);
        if !placement.placed {
            let arts = self
                .registry
                .get(card)
                .is_some_and(|def| def.properties.contains(&Property::ArtsDigivolve));
            let digivolved = arts && self.try_arts_digivolve(player, card, generation)?;
            if self.game.result.is_some() {
                return Ok(());
            }
            if !digivolved {
                if used_to_security
                    && !self.cant_add_security_by_effect(player)
                    && self.security_accepts_insertion(player)
                {
                    self.place_used_option_now(
                        player,
                        card,
                        from,
                        Op::PlaceThisCardFaceDownOnSecurity,
                        generation,
                    )?;
                } else {
                    if arts {
                        self.events.push(ClientEvent::Moved {
                            player,
                            from,
                            to: Zone::Trash,
                            cards: vec![Some(card.number().clone())],
                            from_iid: None,
                        });
                    }
                    self.insert_card(ZoneId::Trash(player), usize::MAX, card.clone());
                }
            }
        }
        if self.game.result.is_some() {
            return Ok(());
        }
        // One use event, after the actual landing, with all triggered boxes still pending.
        self.emit_trigger(
            Event::OptionUsed {
                player,
                facts,
                card: card.number().clone(),
            },
            generation,
        )?;
        Ok(())
    }

    /// M9 (BT9-109 X Antibody `[Main]`): bury the IN-FLIGHT used Option `card` under
    /// `host` as its BOTTOM digivolution card (§4-4-2 index 0). Re-validates `host` is a battle-area
    /// Digimon (the card's `run` already filtered, but a degenerate board race is handled
    /// fail-closed): on success it inserts `card`, emits the named [`ClientEvent::DigivolutionAdded`]
    /// (the card was a public hand→use card), fires [`Event::UnderPlaced`] (M2) so `host`'s "when a
    /// digivolution card is placed under this Digimon" trigger fires, and returns `true` (the §9-1-5
    /// trash is suppressed). Returns `false` for an unknown / non-Digimon `host` so the caller falls
    /// through to the trash — never a panic, never a dropped card.
    fn bury_used_option_under(
        &mut self,
        host: Iid,
        card: CardInstance,
        by_player: Pid,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
    ) -> Result<bool, NeedDecision> {
        if self.find_instance(host).is_none() {
            return Ok(false);
        }
        // BT9-109 prints "1 of your Digimon", not "1 of your Digimon cards" — the §4-3
        // current-state question (ADR-0010), asked of the host as it stands.
        let host_is_digimon = self.read_query(|reader| {
            reader
                .board
                .live_top(reader.registry, host)
                .is_some_and(|c| c.is_digimon())
        })?;
        if !host_is_digimon {
            return Ok(false);
        }
        self.events.push(ClientEvent::DigivolutionAdded {
            from: None,
            host: self.card_ref(host),
            card: CardRef::named(card.number().clone()),
        });
        let placed_id = card.clone();
        self.insert_card(ZoneId::Under(host, UnderPile::Stack), 0, card);
        // M2: §15-8-3 "when a digivolution card is placed under this Digimon BY YOUR effect" — `by`
        // is the EFFECT CONTROLLER (the Option's user), the value the consumers match on. M4
        // routes through the single `emit_under_placed_for_host` choke so the
        // opponent-observer sweep fires here too — and, per ADR-0011, so does the under-Tamer side
        // when this host is a Tamer as well. G1: thread the buried Option's id (a
        // self-reactor may gate on the placed card — an Option is never a self-cycle).
        self.emit_under_placed_for_host(
            host,
            by_player,
            vec![placed_id],
            false,
            generation,
            placement_origin.clone(),
        )?;
        Ok(true)
    }

    /// M9 (ST14-12 Rivals' Barrage): the executor behind [`Op::PlaceOptionFromTrashInBattle`].
    /// Moves `player`'s trash card at `index` into the Battle Area as a placed Option instance —
    /// the SAME landing an in-hand ＜Delay＞ use reaches (`use_option`'s `place_in_battle`), but
    /// sourced from the trash ("When this card is trashed from your deck, you may place it in the
    /// battle area"). `entered_turn = turn_count` locks out same-turn ＜Delay＞ activation
    /// (§16-17, like a hand-used Delay).
    /// No-panic: an out-of-range index or a non-Option card is a no-op
    /// (the card stays in the trash).
    pub(super) fn place_option_from_trash_in_battle(
        &mut self,
        player: Pid,
        index: usize,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            if player >= sim.game.players.len() {
                sim.refuse(None, FailReason::Malformed);
                return Ok(OpReport::Failed);
            }
            let is_option = sim.game.players[player]
                .trash
                .get(index)
                .and_then(|c| sim.registry.get(c))
                .is_some_and(|d| d.card_type == CardType::Option);
            if !is_option {
                let reason = if sim.game.players[player].trash.get(index).is_none() {
                    FailReason::Gone
                } else {
                    FailReason::NotEligible
                };
                sim.refuse(None, reason);
                return Ok(OpReport::Failed);
            }
            let Some(card) = sim.remove_card(ZoneId::Trash(player), index) else {
                sim.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            };
            // A4: the single `enter_option_in_battle` choke pushes the instance + emits the
            // `OptionPlacedInBattle` broadcast (the place-from-trash ＜Delay＞ home, ST14-12).
            Ok(sim
                .enter_option_in_battle(player, card, generation)?
                .map_or(OpReport::Failed, OpReport::Played))
        })
    }

    /// N3 (BT19): the executor behind [`Op::PlaceOptionFromHandInBattle`] — the HAND-source
    /// sibling of [`Self::place_option_from_trash_in_battle`]. Moves `player`'s hand card at `index`
    /// into the Battle Area as a placed Option through the SAME single `enter_option_in_battle` choke.
    /// No-panic: an out-of-range index or a non-Option card is a no-op (the card stays in hand).
    pub(super) fn place_option_from_hand_in_battle(
        &mut self,
        player: Pid,
        index: usize,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            if player >= sim.game.players.len() {
                sim.refuse(None, FailReason::Malformed);
                return Ok(OpReport::Failed);
            }
            if sim.probe_read_card(ZoneId::Hand(player), index).is_err() {
                return Ok(OpReport::Failed);
            }
            let is_option = sim.game.players[player]
                .hand
                .get(index)
                .and_then(|c| sim.registry.get(c))
                .is_some_and(|d| d.card_type == CardType::Option);
            if !is_option {
                let reason = if sim.game.players[player].hand.get(index).is_none() {
                    FailReason::Gone
                } else {
                    FailReason::NotEligible
                };
                sim.refuse(None, reason);
                return Ok(OpReport::Failed);
            }
            if sim
                .disclose_cards(ZoneId::Hand(player), &[index], Recipients::Public)
                .is_err()
            {
                return Ok(OpReport::Failed);
            }
            let Some(card) = sim.remove_card(ZoneId::Hand(player), index) else {
                sim.refuse(None, FailReason::Gone);
                return Ok(OpReport::Failed);
            };
            Ok(sim
                .enter_option_in_battle(player, card, generation)?
                .map_or(OpReport::Failed, OpReport::Played))
        })
    }
}

impl Reader<'_> {
    /// §10-1: the link cost if `player` may link from `source` onto `target` now — turn
    /// player, Main phase, the source card declares a `[Link]` box (§10-1-1: only such a
    /// card can be linked; the source is a hand card or one of the player's OWN battle
    /// cards), and the `[Link Condition]` accepts `target`'s top ([`Self::link_req_for`]).
    /// A battle source can't link onto itself (it leaves the field to become the link
    /// card) and a face-down source has no card information (§4-7-9). `None` ⇒ illegal
    /// (no-op). The single legality source shared by `link` and `legal_actions`. (The
    /// `[When linking would occur]` immediate §10-1-2-3 is the B1 `When::WouldLink` window,
    /// polled at the pay sites by `Sim::poll_would_link` — the cost here is the UNREDUCED
    /// §10-1-3 cost, so the projection may overstate by an optional discount, like the M6
    /// `WouldBePlayed` projections; `[When Linking]` triggers fire from `Sim::complete_link`.)
    pub(super) fn link_plan(&self, player: Pid, source: LinkSource, target: Iid) -> Option<i32> {
        if player != self.game.turn || self.game.phase != Phase::Main {
            return None;
        }
        // §10-1 (M16): the PLAYER link action targets a BATTLE-area Digimon only — the
        // Q5682/Q5685 "on the field" widening applies to EFFECT links (`Op::LinkThisCard`),
        // never this action (its reminder text stays battle-area). The gate is spelled once per
        // arm because the two arms carry DIFFERENT carriers (a loose hand card vs the board's
        // live top) and there is no one type to bind them to.
        match source {
            LinkSource::Hand(i) => {
                let def = self.registry.get(self.hand_card(player, i)?)?;
                self.find_instance(target)?;
                Some(self.link_req_for(def, player, target)?.cost)
            }
            LinkSource::Battle { battle } => {
                let (sp, _) = self.find_instance(battle)?;
                if sp != player || battle == target {
                    return None;
                }
                // Round 3: the source's `[Link]` box is asked of the card ON THE BOARD.
                // Resolving `stack.last()` against the registry answered about the PRINT of
                // whatever id sat on top, which is the shape exists to remove — and the
                // one this guard's forward-only window had never been able to see.
                let live = self.board.live_top(self.registry, battle)?;
                self.find_instance(target)?;
                Some(self.link_req_for(&live, player, target)?.cost)
            }
        }
    }

    /// L1: the `[Link]` requirement of `def` IF it may link onto `target` — `target` is
    /// `player`'s own face-up battle-area Digimon (§4-3-1 incl. egg; §4-7-9 a face-down
    /// card can't be referenced) and the `[Link Condition]` accepts its CURRENT top
    /// ([`crate::sim::link_req_ok`]). The condition gate shared by the action plan and
    /// the free/marker links (`Op::LinkThisCard` / `Op::LinkCard`), which waive the cost
    /// but never the condition.
    /// M16 (Q5682/Q5685): `target` may sit in the battle OR the BREEDING area — an
    /// effect link ("link this card to 1 of your Digimon **on the field**") reaches a breeding
    /// Digimon. The battle branch is unchanged (incl. the `TreatTamerAsDigimon`-aware
    /// `is_field_digimon`); a breeding target is gated on its PRINTED top type (a breeding card
    /// carries no live persistents, §3-4-7). The player `Action::Link` stays battle-only via the
    /// explicit gate in [`Self::link_plan`] (§10-1).
    pub(super) fn link_req_for<'d>(
        &self,
        def: &'d impl CardFacts,
        player: Pid,
        target: Iid,
    ) -> Option<&'d LinkReq> {
        let lr = def.link()?;
        let (tp, zone, ti) = self.find_field_instance(target)?;
        if tp != player {
            return None;
        }
        let inst = match zone {
            FieldZone::Battle => {
                let inst = &self.game.players[tp].battle[ti];
                if !self.is_field_digimon(target) {
                    return None;
                }
                inst
            }
            FieldZone::Breeding => {
                let inst = &self.game.players[tp].breeding[ti];
                let is_digimon = self
                    .board
                    .live_field_top(self.registry, inst.iid)
                    .is_some_and(|c| c.is_digimon());
                if !is_digimon {
                    return None;
                }
                inst
            }
        };
        // The §10-1 condition asks the LINK TARGET's name — read off the instance
        // (`FieldCard::at` covers battle and breeding with the caller's observation and read budget).
        inst.stack.last()?; // keep the "unreadable top ⇒ no link" guard explicit
        let top = self.board.live_field_top(self.registry, target)?;
        link_req_ok(lr, &top).then_some(lr)
    }

    /// L1: whether the loose card `card` (in hand / being used) may link onto `target` —
    /// the condition-only gate of [`Self::link_req_for`] (no cost, no phase).
    pub(crate) fn link_condition_ok(&self, card: &CardId, player: Pid, target: Iid) -> bool {
        self.registry
            .get(card)
            .and_then(|d| self.link_req_for(d, player, target))
            .is_some()
    }

    /// §10-1 the same question about the CURRENT TOP of BATTLE instance `iid` — the board-source
    /// form, asked by iid so the caller never holds that top's printed id (a `[Link]` box is
    /// printed structure, so the live top answers it exactly as its print would).
    pub(crate) fn link_condition_ok_top(&self, iid: Iid, player: Pid, target: Iid) -> bool {
        let Some(top) = self.board.live_top(self.registry, iid) else {
            return false;
        };
        self.link_req_for(&top, player, target).is_some()
    }

    pub(crate) fn can_link(&self, player: Pid, source: LinkSource, target: Iid) -> bool {
        self.link_plan(player, source, target).is_some()
    }

    /// §7-2 DigiXros: play the hand DigiXros card `hand_idx`, placing `materials` (hand
    /// cards / battle Digimon) under it; the play cost is reduced by the per-card value
    /// (§7-2-2-1). §7-2-2-4: a declared DigiXros can't place 0 cards. The materials must
    /// match the requirement's named slots; placed-from-battle Digimon are removed first
    /// (their own under-cards trashed, §7-2-2-7). An illegal request is a no-op.
    /// §7-2: whether `player` may *initiate* a DigiXros with hand card `hand_idx` — turn
    /// player, Main phase, index in range, and the card declares `[DigiXros]` requirements.
    /// `legal_actions` lists initiators only (materials are a combinatorial subset); the
    /// full §7-2-2 material legality (name match + own field Digimon) is validated by
    /// `digixros` itself on submit, so an over-permissive initiator can never bypass a rule.
    fn has_xros_wildcard(&self, iid: Iid) -> bool {
        self.collect_modifiers(iid)
            .iter()
            .any(|m| matches!(m, Modifier::XrosWildcard))
    }

    /// One candidate per physical copy, carrying every naturally matching requirement.
    fn enumerate_xros_candidates(
        &self,
        player: Pid,
        req: &XrosReq,
        allowances: (usize, usize),
    ) -> Vec<MaterialCandidate> {
        let mut out: Vec<MaterialCandidate> = Vec::new();
        let Some(side) = self.game.players.get(player) else {
            return out;
        };
        // Each candidate is matched AS IT STANDS. Off the field (hand / under a Tamer /
        // trash) there is no instance behind it, so its print IS its current information.
        let matching = |m: crate::LiveCard<'_>| -> Vec<usize> {
            req.materials
                .iter()
                .enumerate()
                .filter_map(|(i, s)| s.matches(&m).then_some(i))
                .collect()
        };
        let loose_match = |c: &CardId| -> Vec<usize> {
            self.registry
                .get(c)
                .map(|d| matching(crate::LiveCard::loose(d)))
                .unwrap_or_default()
        };
        for (i, c) in self.board.for_viewer(player).own_hand().iter().enumerate() {
            let groups = loose_match(c);
            if !groups.is_empty() {
                out.push(MaterialCandidate {
                    material: XrosMaterial::Hand(i),
                    display: c.clone(),
                    zone: CardZone::Hand,
                    groups,
                    wildcard: false,
                });
            }
        }
        for inst in &side.battle {
            if !self.is_field_digimon(inst.iid) {
                continue;
            }
            let Some(top) = inst.top() else {
                continue;
            };
            // A battle-area material is matched as it STANDS (an effect may have recoloured or
            // renamed it).
            let Some(live) = self.board.live_top(self.registry, inst.iid) else {
                continue;
            };
            let groups = matching(live.into_card());
            let wildcard =
                !req.distinct_names && !req.distinct_numbers && self.has_xros_wildcard(inst.iid);
            if !groups.is_empty() || wildcard {
                out.push(MaterialCandidate {
                    material: if groups.is_empty() {
                        XrosMaterial::Wildcard(inst.iid)
                    } else {
                        XrosMaterial::Battle(inst.iid)
                    },
                    display: top.clone(),
                    zone: CardZone::Battle,
                    groups,
                    wildcard,
                });
            }
        }
        if allowances.0 > 0 {
            for inst in &side.battle {
                // M9a stores live under a TAMER's top card (`xros_materials_accepted` indexes below-top).
                let is_tamer = self
                    .board
                    .live_top(self.registry, inst.iid)
                    .is_some_and(|c| c.is_tamer());
                if !is_tamer {
                    continue;
                }
                for si in 0..inst.stack.len().saturating_sub(1) {
                    let Some(c) = inst.stack.get(si).and_then(StackCard::face_up) else {
                        continue;
                    };
                    let groups = loose_match(c);
                    if !groups.is_empty() {
                        out.push(MaterialCandidate {
                            material: XrosMaterial::UnderTamer(inst.iid, si),
                            display: c.clone(),
                            zone: CardZone::UnderTamer,
                            groups,
                            wildcard: false,
                        });
                    }
                }
            }
        }
        if allowances.1 > 0 {
            for (i, c) in side.trash.iter().enumerate() {
                let groups = loose_match(c);
                if !groups.is_empty() {
                    out.push(MaterialCandidate {
                        material: XrosMaterial::Trash(i),
                        display: c.number().clone(),
                        zone: CardZone::Trash,
                        groups,
                        wildcard: false,
                    });
                }
            }
        }
        out
    }

    pub(crate) fn can_initiate_digixros(&self, player: Pid, hand_idx: usize) -> bool {
        if !self.can_play_from_hand(player, hand_idx) {
            return false;
        }
        let Some(def) = self
            .hand_card(player, hand_idx)
            .and_then(|card| self.registry.get(card))
        else {
            return false;
        };
        if def.digixros.is_empty() {
            return false;
        }
        let trash = if self.printed_xros_trash_allowed(player, def) {
            usize::MAX
        } else {
            0
        };
        def.digixros.iter().any(|req| {
            let cands = self.enumerate_xros_candidates(player, req, (0, trash));
            let constraints = self.xros_constraints(req, &cands, (0, trash));
            cands.iter().enumerate().any(|(i, candidate)| {
                candidate.material != XrosMaterial::Hand(hand_idx) && constraints.accepts(&[i])
            })
        }) || self.material_play_has_would_window(def)
    }

    // Only reject a currently empty pool when no Would effect can change it.
    fn material_play_has_would_window(&self, def: &CardDef) -> bool {
        def.effects
            .iter()
            .any(|effect| effect.when == When::WouldBePlayed && effect.active_at == ActiveAt::Hand)
            || self.game.players.iter().any(|side| {
                side.battle.iter().any(|instance| {
                    !self
                        .held_effect_boxes(instance.iid, When::WouldBePlayed)
                        .is_empty()
                }) || side
                    .breeding
                    .iter()
                    .flat_map(|instance| instance.face_up_ids())
                    .any(|card| {
                        self.registry.get(card).is_some_and(|def| {
                            def.effects.iter().any(|effect| {
                                effect.when == When::WouldBePlayed
                                    && effect.active_at == ActiveAt::Breeding
                            })
                        })
                    })
            })
    }

    fn printed_xros_trash_allowed(&self, player: Pid, def: &CardDef) -> bool {
        def.properties.contains(&Property::TrashDigiXrosMaterials)
            || def.xros_trash_condition.is_some_and(|condition| {
                condition(&PersistentCtx::on_board(
                    self.board.for_viewer(player),
                    self.registry,
                    Iid::MAX,
                    player,
                ))
            })
    }

    fn xros_indices(
        &self,
        player: Pid,
        materials: &[XrosMaterial],
        cands: &[MaterialCandidate],
    ) -> Option<Vec<usize>> {
        materials
            .iter()
            .map(|&material| {
                let slot = self.material_slot(player, material)?;
                cands
                    .iter()
                    .position(|c| self.material_slot(player, c.material) == Some(slot))
            })
            .collect()
    }

    fn xros_constraints(
        &self,
        req: &XrosReq,
        cands: &[MaterialCandidate],
        allowances: (usize, usize),
    ) -> MaterialConstraints {
        let cards: Vec<_> = cands
            .iter()
            .map(|c| match c.material {
                XrosMaterial::Battle(iid) | XrosMaterial::Wildcard(iid) => self
                    .board
                    .live_top(self.registry, iid)
                    .map(crate::FieldCard::into_card),
                _ => self.registry.get(&c.display).map(crate::LiveCard::loose),
            })
            .collect();
        let mut conflicts = Vec::new();
        for (i, a) in cards.iter().enumerate() {
            for (j, b) in cards.iter().enumerate().skip(i + 1) {
                if let (Some(a), Some(b)) = (a, b)
                    && ((req.distinct_names && a.same_name_as(b))
                        || (req.distinct_numbers && a.same_number_as(b)))
                {
                    conflicts.push([i, j]);
                }
            }
        }
        MaterialConstraints {
            eligible: cands.iter().map(|c| c.groups.clone()).collect(),
            capacities: req.materials.iter().map(|s| s.max as usize).collect(),
            wildcards: cands
                .iter()
                .enumerate()
                .filter_map(|(i, c)| c.wildcard.then_some(i))
                .collect(),
            conflicts,
            limits: [
                (CardZone::UnderTamer, allowances.0),
                (CardZone::Trash, allowances.1),
            ]
            .into_iter()
            .filter(|(_, max)| *max != usize::MAX)
            .map(|(zone, max)| MaterialLimit {
                min: 0,
                indices: cands
                    .iter()
                    .enumerate()
                    .filter_map(|(i, c)| (c.zone == zone).then_some(i))
                    .collect(),
                max,
            })
            .collect(),
        }
    }

    fn xros_materials_accepted(
        &self,
        player: Pid,
        materials: &[XrosMaterial],
        req: &XrosReq,
        allowances: (usize, usize),
    ) -> bool {
        if materials.is_empty() {
            return false;
        }
        let cands = self.enumerate_xros_candidates(player, req, allowances);
        self.xros_indices(player, materials, &cands)
            .is_some_and(|indices| {
                self.xros_constraints(req, &cands, allowances)
                    .accepts(&indices)
            })
    }

    pub(super) fn special_play_cost(
        &self,
        player: Pid,
        card: &str,
        payment: Payment,
        reduction: i32,
    ) -> Option<i32> {
        let locked = self.play_cost_reduction_suppressed();
        let payment = match payment {
            Payment::PrintedCost { .. } if locked => Payment::PrintedCost { discount: 0 },
            other => other,
        };
        payment.amount(
            self.effective_play_cost(player, card),
            if locked { 0 } else { reduction },
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn material_preview(
        &self,
        player: Pid,
        card: &str,
        payment: Payment,
        reduction: i32,
        mode: MaterialPlayMode,
        max: usize,
        destination: Zone,
    ) -> MaterialPreview {
        MaterialPreview {
            costs: (0..=max)
                .map(|n| {
                    self.special_play_cost(
                        player,
                        card,
                        payment,
                        reduction.saturating_add(if n == 0 { 0 } else { mode.amount(n, max) }),
                    )
                })
                .collect(),
            destination,
        }
    }

    /// M1 §7-3: whether `player` may initiate an Assembly with hand card `hand_idx` — turn player,
    /// Main phase, and the card declares an `[Assembly]` requirement. The
    /// full §7-3-2 material fit is re-validated by `Sim::assembly` on submit (mirrors DigiXros).
    pub(crate) fn can_initiate_assembly(&self, player: Pid, hand_idx: usize) -> bool {
        player == self.game.turn
            && self.game.phase == Phase::Main
            && self
                .hand_card(player, hand_idx)
                .and_then(|c| self.registry.get(c))
                // §4-6-2: an Assembly PLAYS the hand card to the field (§7-3) — see the twin note
                // in `can_initiate_digixros`.
                .filter(|d| !d.cant_be_played_to_the_field())
                .filter(|def| def.assembly.is_some())
                .is_some_and(|def| {
                    if self.material_play_has_would_window(def) {
                        return true;
                    }
                    let Some(req) = def.assembly.as_ref() else {
                        return false;
                    };
                    // Beyond "declares [Assembly]", the trash must admit an EXACT fill
                    // (§7-3-2-4) — a template that could only ever no-op is withheld from
                    // `legal_actions` (the bot used to no-op-loop on it; a human got a dead
                    // button).
                    let trash_defs: Vec<&'static CardDef> = self
                        .game
                        .players
                        .get(player)
                        .map(|side| {
                            side.trash
                                .iter()
                                .filter_map(|c| self.registry.get(c))
                                .collect()
                        })
                        .unwrap_or_default();
                    super::assembly::assembly_fillable(&trash_defs, req, def)
                })
    }

    /// §9-1: use a hand card as an Option — run its `[Main]` then trash it (§9-1-5).
    /// The `[Main]` list is the card's [`DualSide::option_effect`] (a DUAL card used as
    /// an Option) or, for a plain Option card, its [`CardDef::effects`]. **Which side a
    /// DUAL card takes is decided purely by the action** (`UseOption` ⇒ Option side;
    /// `PlayFromHand`/`Digivolve` ⇒ Digimon side) — no per-effect side tag. The card
    /// leaves the hand before resolving (§9-1-4 "not in any area").
    /// B2 §9-1-1/§4-22: the Option's **color requirements** must be met (a field
    /// Digimon/Tamer matching EACH of its colors) or the use is illegal (§9-1-8 returns to
    /// origin). A7 §4-20: a DUAL card with `[Arts Digivolve]` may, instead of being
    /// trashed (§9-1-5), be digivolved into for free by one of your field cards.
    /// §9-1/§4-22: the `[Main]` effect list + use cost if `player` may use hand card
    /// `hand_idx` as an Option now — turn player, Main phase, index in range, the card is
    /// usable as an Option (a DUAL card's Option side, or an Option-type card), and its
    /// §4-22 color requirement is met (a field Digimon/Tamer matching EACH color). The
    /// effects are all `&'static` (do not borrow `self`). `None` ⇒ illegal (§9-1-8 no-op).
    /// The single legality source shared by `use_option` and `legal_actions`.
    pub(super) fn use_option_plan(
        &self,
        player: Pid,
        hand_idx: usize,
    ) -> Option<(&'static [Effect], i32)> {
        if player != self.game.turn || self.game.phase != Phase::Main {
            return None;
        }
        let card = self.hand_card(player, hand_idx)?;
        let def = self.registry.get(card)?;
        // §2-7 use cost via the one `option_use_cost` (shared with the A4 discounted use). A card
        // with NO use cost pays nothing — ruling 57 invariant B: absence of a cost never makes the
        // action illegal, it just leaves nothing to pay.
        let cost = option_payment_base(self.board, self.registry, player, CardZone::Hand, def)
            .unwrap_or(0);
        let plan: (&'static [Effect], i32) = if let Some(dual) = &def.dual {
            (dual.option_effect, cost)
        } else if def.card_type == CardType::Option {
            (def.effects, cost)
        } else {
            return None; // not usable as an Option
        };
        self.option_color_ok(player, def).then_some(plan)
    }

    /// B2 §4-22: every color of the Option must be matched by a field Digimon/Tamer — UNLESS
    /// A6 the card declares a `color_waiver` predicate that reads true (ST12-16 "while you have
    /// a [Huckmon/Sistermon/Royal Knight] Digimon, you may use this without meeting its color
    /// requirements"). The card is in hand / stored (no field instance) → `self_iid` is the
    /// `Iid::MAX` sentinel; the predicate asks about the controller's board. The single colour
    /// gate shared by `use_option_plan` (the action path) and the N3 `Op::UseOptionFree` handler
    /// ("without paying the cost" never waives the colours).
    pub(crate) fn option_color_ok(&self, player: Pid, def: &CardDef) -> bool {
        let waived = def.color_waiver.is_some_and(|f| {
            let ctx = self.callback_ctx(Iid::MAX, player);
            f(&ctx)
        });
        waived
            || def.use_requirement.is_some_and(|accept| {
                self.board
                    .battle(player)
                    .chain(self.board.breeding(player))
                    .any(|instance| {
                        self.board
                            .live_field_top(self.registry, instance.iid())
                            .is_some_and(|card| {
                                (card.is_digimon() || card.is_tamer()) && accept(&card)
                            })
                    })
            })
            || self
                .color_requirement_met(player, def.dual.as_ref().map_or(def.colors, |d| d.colors))
    }

    pub(crate) fn can_use_option(&self, player: Pid, hand_idx: usize) -> bool {
        // M4 (BT8-057 Shivamon): "your opponent can't use Option cards" — a one-sided
        // `OpponentUseOption` lock on `player`'s opponent makes USING an Option illegal (so
        // `legal_actions` never offers `Action::UseOption`). Checked before the plan so a locked use
        // is never listed. ＜Delay＞ `ActivateMain` on a placed Option is a SEPARATE action (Q1737),
        // unaffected.
        !self.option_use_locked(player) && self.use_option_plan(player, hand_idx).is_some()
    }

    /// M4 (BT8-057): whether `actor` is currently barred from USING Option cards — a live
    /// [`RuleLock::OpponentUseOption`] source sits on `actor`'s OPPONENT's side (`holder != actor`,
    /// one-sided like `OpponentMemoryGain`/`OpponentDigivolveCostReduction`). The top-card/turn/
    /// suspend-condition gating lives in the one `rule_lock_active` scan. Consulted by both the
    /// `Action::UseOption` legality (`can_use_option`) and the effect-driven `Op::UseOptionFree`.
    pub(super) fn option_use_locked(&self, actor: Pid) -> bool {
        // NEW-1 (EX1-072): a Game-level timed lock on `actor` bars USING Options too — the
        // sourceless, duration-bounded sibling of the field-source `RuleLock::OpponentUseOption`.
        self.game
            .timed_option_locks
            .iter()
            .any(|lock| lock.0 == actor)
            || self.rule_lock_active(|lock, holder| {
                holder != actor && matches!(lock, RuleLock::OpponentUseOption)
            })
    }
}

/// Payment-only changes (Q1501) are applied after the card's current use cost is read.
pub(in crate::internals) fn option_payment_base(
    board: Board<'_>,
    registry: &Registry,
    player: Pid,
    zone: CardZone,
    def: &CardDef,
) -> Option<i32> {
    let current = board.option_use_cost(registry, player, zone, def).raw()?;
    let cost = if zone == CardZone::Hand {
        def.option_payment_cost.map_or(current, |compute| {
            compute(&PersistentCtx::on_board(
                board.for_viewer(player),
                registry,
                Iid::MAX,
                player,
            ))
        })
    } else {
        current
    };
    Some(cost.max(0))
}

pub(super) struct MaterialCandidate {
    pub(super) material: XrosMaterial,
    pub(super) display: CardId,
    pub(super) zone: CardZone,
    pub(super) groups: Vec<usize>,
    pub(super) wildcard: bool,
}

impl MaterialCandidate {
    pub(super) fn location(&self) -> Option<PickLocation> {
        match self.material {
            XrosMaterial::Battle(iid) | XrosMaterial::Wildcard(iid) => Some(PickLocation {
                iid,
                position: None,
            }),
            XrosMaterial::UnderTamer(iid, position) => Some(PickLocation {
                iid,
                position: Some(position),
            }),
            _ => None,
        }
    }
}

/// The heading of one material slot, written the way that slot's own line prints it in each
/// language — the grouped pick's section header.
///
/// The modifiers stand where the face puts them: ja and zh before the noun head, joined the way
/// each face joins them (BT17-057 「特徴に「サイボーグ型」を持つLv.5のデジモンカード」 /
/// 「擁有「生化型」特徵Lv.5的數碼寶貝卡」 / 「拥有“改造型”特征的Lv.5数码宝贝卡牌」), English the level
/// and colour before the head and the rest after "w/" ("Lv.5 Digimon card w/[Cyborg] trait";
/// EX3-014 "Digimon cards w/different names and [Dragon], [saur], or [Ceratopsian] …"). A name,
/// a trait, a fragment and the ＜Save＞ read are each that language's sentence (`label_wording`);
/// a colour is the swatch plus that language's colour word, as the §8-1-2-1 label prints it.
/// `distinct` folds the line's 「名称の異なる」 / 「カードナンバーの異なる」 in when this slot is the
/// line's only one, so the sole heading states the whole requirement; a multi-slot line keeps
/// them on the line label. `count` is the slot's `max` when the caller counts it (the line
/// label), else 1. `referrer` is the DigiXros card: a split spelling follows its own face.
///
/// A slot that carries its own [`XrosMaterialSpec::heading`] prints it verbatim instead — the
/// author quoted the whole slot, count and constraint included, off the card's own faces.
fn xros_spec_label(
    referrer: &str,
    spec: &XrosMaterialSpec,
    distinct: Distinct,
    count: u8,
) -> PromptText {
    if let Some(heading) = spec.heading {
        return heading.text().clone();
    }
    let render = |language: usize| {
        // The sentence-shaped modifiers, in the order the faces print them.
        let mut sentences: Vec<String> = Vec::new();
        match spec.name {
            NameRequirement::Any => {}
            NameRequirement::Contains([name]) => {
                sentences.push(wording::name_contains(referrer, name, language))
            }
            NameRequirement::Contains(names) => {
                sentences.push(wording::name_contains_any(referrer, names, language))
            }
            NameRequirement::Exact([name]) => {
                sentences.push(wording::name_exact(referrer, name, language))
            }
            NameRequirement::Exact(names) => {
                sentences.push(wording::name_exact_any(referrer, names, language))
            }
        }
        if !spec.traits.is_empty() {
            sentences.push(wording::trait_any(referrer, spec.traits, language));
        }
        if !spec.any_traits.is_empty() {
            sentences.push(wording::trait_any(referrer, spec.any_traits, language));
        }
        if !spec.trait_fragments.is_empty() {
            sentences.push(wording::trait_fragment_any(
                referrer,
                spec.trait_fragments,
                language,
            ));
        }
        if spec.prints_save {
            sentences.push(wording::save_in_text(language));
        }
        let colors: Option<String> = (!spec.colors.is_empty()).then(|| {
            spec.colors
                .iter()
                .map(|color| {
                    format!(
                        "{} {}",
                        crate::card_def::color_swatch(*color),
                        crate::card_def::color_word(*color, language)
                    )
                })
                .collect::<Vec<_>>()
                .join("/")
        });
        let level = spec.level.map(wording::level);
        let head = spec.card_type.map(|card_type| {
            if count > 1 {
                wording::card_type_words(card_type, language)
            } else {
                wording::card_type_word(card_type, language).to_string()
            }
        });
        let names = distinct
            .names
            .then(|| wording::distinct_names(language).to_string());
        // 「カードナンバーの異なる特徴に「合成型」を持つLv.4のデジモンカード」 (BT19-070): the
        // number constraint leads the slot where 「名称の異なる」 follows the sentences.
        let numbers = distinct
            .numbers
            .then(|| wording::distinct_numbers(language).to_string());
        let text = match language {
            // 「特徴に「竜」を含む名称の異なるデジモンカード」, 「特徴に「X」を持つLv.5のデジモンカード」,
            // 「青のデジモンカード」: の after a level or a colour, nothing after a sentence.
            1 => {
                let mut text = colors.map(|c| format!("{c}の")).unwrap_or_default();
                text.push_str(numbers.as_deref().unwrap_or_default());
                text.push_str(&sentences.concat());
                text.push_str(names.as_deref().unwrap_or_default());
                if let Some(level) = &level {
                    text.push_str(level);
                    if head.is_some() {
                        text.push('の');
                    }
                }
                text.push_str(head.as_deref().unwrap_or_default());
                text
            }
            // 「含有「龍」特徵名稱不同的數碼寶貝卡」, 「擁有「生化型」特徵Lv.5的數碼寶貝卡」,
            // 「藍色的數碼寶貝卡」, 「卡片編號不同擁有「合成型」特徵Lv.4的數碼寶貝卡」: 的 before the
            // head whenever anything precedes it.
            2 => {
                let mut text = colors.unwrap_or_default();
                text.push_str(numbers.as_deref().unwrap_or_default());
                text.push_str(&sentences.concat());
                text.push_str(names.as_deref().unwrap_or_default());
                text.push_str(level.as_deref().unwrap_or_default());
                if let Some(head) = &head {
                    if !text.is_empty() {
                        text.push('的');
                    }
                    text.push_str(head);
                }
                text
            }
            // 「特征中包含“龙”且名称不同的数码宝贝卡牌」, 「拥有“改造型”特征的Lv.5数码宝贝卡牌」,
            // 「Lv.3的数码宝贝卡牌」, 「蓝色数码宝贝卡牌」, 「卡牌编号不同且拥有“合成型”特征的Lv.4
            // 数码宝贝卡牌」: clauses joined with 且, then 的, then the level and the head; a bare
            // level takes 的, a bare colour nothing.
            3 => {
                let mut text = colors.unwrap_or_default();
                let mut clauses: Vec<String> = Vec::new();
                clauses.extend(numbers);
                clauses.extend(sentences);
                clauses.extend(names);
                let clauses = clauses.join("且");
                text.push_str(&clauses);
                if !clauses.is_empty() && (level.is_some() || head.is_some()) {
                    text.push('的');
                }
                if let Some(level) = &level {
                    text.push_str(level);
                    if clauses.is_empty() && head.is_some() {
                        text.push('的');
                    }
                }
                text.push_str(head.as_deref().unwrap_or_default());
                text
            }
            // "Lv.5 Digimon card w/[Cyborg] trait", "Digimon cards w/different names and …",
            // "Lv.4 Digimon card w/[Composite] trait and different card numbers", "[Shoutmon]": level,
            // colour, head, then the rest after "w/" joined with "and".
            _ => {
                let mut lead: Vec<String> = Vec::new();
                lead.extend(level.clone());
                lead.extend(colors);
                lead.extend(head.clone());
                let strip = |d: String| d.strip_prefix("w/").map(str::to_string).unwrap_or(d);
                let mut rest: Vec<String> = Vec::new();
                rest.extend(names.map(strip));
                rest.extend(sentences);
                rest.extend(numbers.map(strip));
                match (lead.is_empty(), rest.is_empty()) {
                    (_, true) => lead.join(" "),
                    (true, false) => rest.join(" and "),
                    (false, false) => format!("{} w/{}", lead.join(" "), rest.join(" and ")),
                }
            }
        };
        if text.is_empty() {
            return ["any", "指定なし", "無指定", "无指定"][language.min(3)].to_string();
        }
        if count > 1 {
            wording::counted(&text, count, language)
        } else {
            text
        }
    };
    PromptText::owned(render(0), render(1), render(2), render(3))
}

/// The cross-material constraints a line prints (§7-2, 「名称の異なる」 / 「カードナンバーの
/// 異なる」), as the sole slot's heading folds them in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Distinct {
    names: bool,
    numbers: bool,
}

impl Distinct {
    const NONE: Distinct = Distinct {
        names: false,
        numbers: false,
    };

    /// The line's constraints when `spec` is its only slot (the heading is then where the
    /// requirement is stated), nothing otherwise (the line label spells them out after the
    /// slots).
    fn for_sole_slot(req: &XrosReq) -> Distinct {
        if req.materials.len() == 1 {
            Distinct {
                names: req.distinct_names,
                numbers: req.distinct_numbers,
            }
        } else {
            Distinct::NONE
        }
    }
}

/// A one-line summary of a whole requirement line, slots joined the way the face joins them
/// (「シャウトモン」×「バリスタモン」), a slot that takes more than one card counted the way its
/// face counts it (「デジモンカード5枚」, "5 Digimon cards"), and the line's 「名称の異なる」 /
/// 「カードナンバーの異なる」 constraint inside a sole slot's heading or, for several slots,
/// spelled out after them — the multi-line card's line-choice labels.
fn xros_line_label(referrer: &str, req: &XrosReq) -> PromptText {
    let sole = req.materials.len() == 1;
    let render = |language: usize| {
        let mut text = req
            .materials
            .iter()
            .map(|spec| {
                let spec_label =
                    xros_spec_label(referrer, spec, Distinct::for_sole_slot(req), spec.max);
                [
                    &spec_label.en,
                    &spec_label.ja,
                    &spec_label.zh_hant,
                    &spec_label.zh_hans,
                ][language.min(3)]
                .to_string()
            })
            .collect::<Vec<_>>()
            .join("×");
        if !sole {
            for (printed, word) in [
                (req.distinct_names, wording::distinct_names(language)),
                (req.distinct_numbers, wording::distinct_numbers(language)),
            ] {
                if printed {
                    text.push_str(" · ");
                    text.push_str(word);
                }
            }
        }
        text
    };
    PromptText::owned(render(0), render(1), render(2), render(3))
}

/// Test-only: every DigiXros heading the engine COMPOSES for this card — one per requirement
/// line, one per material slot. A slot's authored [`XrosMaterialSpec::heading`] is quoted off
/// the card's own face and held there by `cards::guard`, so it is not in this list (its
/// brackets can hold a word the display table has no row for, such as [SW]).
#[cfg(test)]
pub(crate) fn every_xros_label(def: &CardDef) -> Vec<PromptText> {
    def.digixros
        .iter()
        .flat_map(|req| {
            let composed = req.materials.iter().all(|spec| spec.heading.is_none());
            composed
                .then(|| xros_line_label(def.number, req))
                .into_iter()
                .chain(
                    req.materials
                        .iter()
                        .filter(|spec| spec.heading.is_none())
                        .map(move |spec| {
                            xros_spec_label(def.number, spec, Distinct::for_sole_slot(req), 1)
                        }),
                )
        })
        .collect()
}

/// Engine-level prompts for the interactive DigiXros collection (no per-card author).
use crate::decision::prompt::catalog::engine_sim_xros_link::XROS_LINE;
use crate::decision::prompt::catalog::engine_sim_xros_link::XROS_MATERIALS;
use crate::decision::prompt::catalog::engine_sim_xros_link::XROS_OPTIONAL_MATERIALS;

use crate::decision::prompt::catalog::engine_sim_xros_link::XROS_ORDER;

use crate::decision::prompt::catalog::engine_sim_xros_link::LINK_PLACE_UNDER_PICK;
use crate::decision::prompt::catalog::engine_sim_xros_link::LINK_TRASH_PICK;

impl<'a> Sim<'a> {
    /// Keep link slots and effect origin without changing the shared answer validator.
    pub(super) fn choose_exact_link_cards(
        &mut self,
        chooser: Pid,
        options: Vec<CardId>,
        count: usize,
        pile: (Iid, Vec<usize>),
        source: Option<EffectSource<'_>>,
        label: &PromptText,
    ) -> Result<Option<Vec<usize>>, NeedDecision> {
        let (host, positions) = pile;
        let top = self.top_face(host).unwrap_or_default();
        self.choose_exact_cards_labeled(chooser, options, count, &top, label)
            .map_err(|mut need| {
                if let DecisionKind::ChooseCards {
                    locations, zones, ..
                } = &mut need.0.kind
                {
                    *locations = positions
                        .into_iter()
                        .map(|position| {
                            Some(PickLocation {
                                iid: host,
                                position: Some(position),
                            })
                        })
                        .collect();
                    *zones = vec![CardZone::Link; locations.len()];
                    if let Some(source) = source {
                        let mut prompt =
                            self.effect_prompt(Some(source), PickIntent::Choose, label);
                        prompt.effect_ref = source.effect_ref(self.registry);
                        need.0.prompt = prompt;
                    }
                }
                need
            })
    }

    /// The [`Op::TrashLinks`] arm of [`Sim::apply_op`]: how many link cards really went, and
    /// whether that met `amount` — `Exact(n)` needs exactly `n` and takes NOTHING from a host
    /// holding fewer (§15-7-3: a "by trashing N" cost is not performed in part), `All` is met
    /// when the pile is emptied and fails on an empty one.
    pub(super) fn op_trash_links(
        &mut self,
        iid: Iid,
        amount: LinkTrashAmount,
        picked: bool,
        generation: u32,
        source: Option<EffectSource<'_>>,
    ) -> Result<OpReport, NeedDecision> {
        let subject = CountSubject::LinkCards { host: iid };
        let Some((p, ix)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(OpReport::counted(subject, 0, false));
        };
        let held = self.game.players[p].battle[ix].links.len();
        let take = match amount {
            LinkTrashAmount::Exact(n) => n as usize,
            LinkTrashAmount::All => held,
        };
        if take == 0 || held < take {
            // Nothing to take, or fewer than the exact amount: the cost is not paid at all.
            self.refuse(Some(iid), FailReason::NothingToPlace);
            return Ok(OpReport::counted(subject, 0, false));
        }
        let mut trashed = Vec::new();
        let links = self.game.players[p].battle[ix].links.clone();
        // A pause must precede every removal so the whole choice can replay.
        let chosen: Option<Vec<usize>> = if picked && held > take {
            self.choose_exact_link_cards(
                p,
                card_numbers(&links),
                take,
                (iid, (0..links.len()).collect()),
                source,
                &LINK_TRASH_PICK,
            )?
        } else {
            None // oldest-first (the legacy trim / the forced case)
        };
        self.atomic_step(|sim| {
            if let Some((p, _ix)) = sim.find_instance(iid) {
                match chosen {
                    Some(mut idxs) => {
                        // Remove high→low so lower indices stay valid.
                        idxs.sort_unstable_by(|a, b| b.cmp(a));
                        idxs.dedup();
                        for i in idxs {
                            if let Some(c) =
                                sim.remove_card(ZoneId::Under(iid, UnderPile::Links), i)
                            {
                                // §4-19-1 ＜Overflow＞ + §4-21 token routing — the same
                                // choke every stack-teardown site uses for links.
                                sim.trash_or_remove_stack(p, vec![c.clone()]);
                                trashed.push(c);
                            }
                        }
                    }
                    None => {
                        for _ in 0..take {
                            let Some(c) = sim.remove_card(ZoneId::Under(iid, UnderPile::Links), 0)
                            else {
                                break;
                            };
                            // §4-19-1 ＜Overflow＞ + §4-21 token routing (see above).
                            sim.trash_or_remove_stack(p, vec![c.clone()]);
                            trashed.push(c);
                        }
                    }
                }
            }
            let actual = trashed.len();
            let complete = actual == take;
            if !complete {
                sim.refuse(Some(iid), FailReason::NothingToPlace);
            }
            // Display fact: link cards trashed from `iid` (its top is unchanged).
            if !trashed.is_empty() {
                sim.events.push(ClientEvent::StackTrashed {
                    card: sim.card_ref(iid),
                    cards: card_numbers(&trashed),
                    de_digivolve: false,
                });
                // Removing Link cards can change the host's DP.
                if sim.find_instance(iid).is_some() {
                    let to = sim.read_query(|reader| reader.dp(iid))?;
                    sim.events.push(ClientEvent::DpChanged {
                        card: sim.card_ref(iid),
                        to,
                    });
                }
                // NEW-1: ≥1 link card reached the trash by this effect → the
                // reactive "when effects trash link cards" trigger (Cometmon / Yujin Ozora …).
                sim.note_link_cards_trashed(iid, p, generation)?;
            }
            Ok(OpReport::counted(subject, actual, complete))
        })
    }

    /// The [`Op::TrashLinkAt`] arm of [`Sim::apply_op`].
    pub(super) fn op_trash_link_at(
        &mut self,
        iid: Iid,
        index: usize,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.atomic_step(|sim| {
            // D3 (BT25-085): trash the exact link card the CARD-side pick chose
            // (see the op doc). Out-of-range = no-op (no-panic).
            let Some((p, _)) = sim.find_instance(iid) else {
                sim.refuse(Some(iid), FailReason::Gone);
                return Ok(false);
            };
            {
                let Some(c) = sim.remove_card(ZoneId::Under(iid, UnderPile::Links), index) else {
                    sim.refuse(Some(iid), FailReason::NothingToPlace);
                    return Ok(false);
                };
                {
                    // §4-19-1 ＜Overflow＞ + §4-21 token routing — the same choke every
                    // stack-teardown site uses for links.
                    sim.trash_or_remove_stack(p, vec![c.clone()]);
                    // Display facts: the link card trashed from `iid` (top unchanged) and
                    // the host's post-trash DP (a link card contributes link DP).
                    sim.events.push(ClientEvent::StackTrashed {
                        card: sim.card_ref(iid),
                        cards: vec![c.number().clone()],
                        de_digivolve: false,
                    });
                    let to = sim.read_query(|reader| reader.dp(iid))?;
                    sim.events.push(ClientEvent::DpChanged {
                        card: sim.card_ref(iid),
                        to,
                    });
                    // NEW-1: one link card reached the trash by this effect.
                    sim.note_link_cards_trashed(iid, p, generation)?;
                }
            }
            Ok(true)
        })
    }

    /// The [`Op::PlaceLinkCardUnder`] arm of [`Sim::apply_op`].
    pub(super) fn op_place_link_card_under(
        &mut self,
        iid: Iid,
        picked: bool,
        generation: u32,
        placement_origin: UnderPlacementOrigin,
        source: Option<EffectSource<'_>>,
    ) -> Result<bool, NeedDecision> {
        // Q5823: moving a link under the host also triggers under-card observers.
        let Some((p, ix)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        };
        {
            let links = self.game.players[p].battle[ix].links.clone();
            if links.is_empty() {
                self.refuse(Some(iid), FailReason::NothingToPlace);
                return Ok(false);
            }
            {
                // Owner picks WHICH link card only when >1 exists (a pause here unwinds the draft
                // before any removal — replay-safe). The forced/single case takes the oldest (0).
                let chosen_idx: usize = if picked && links.len() > 1 {
                    self.choose_exact_link_cards(
                        p,
                        card_numbers(&links),
                        1,
                        (iid, (0..links.len()).collect()),
                        source,
                        &LINK_PLACE_UNDER_PICK,
                    )?
                    .and_then(|idxs| idxs.first().copied())
                    .unwrap_or(0)
                } else {
                    0
                };
                self.atomic_step(|sim| {
                    if sim.find_instance(iid).is_none() {
                        sim.refuse(Some(iid), FailReason::Gone);
                        return Ok(false);
                    }
                    {
                        let Some(card) =
                            sim.remove_card(ZoneId::Under(iid, UnderPile::Links), chosen_idx)
                        else {
                            sim.refuse(Some(iid), FailReason::NothingToPlace);
                            return Ok(false);
                        };
                        {
                            // §4-4-2: BOTTOM digivolution card (index 0, below the host's top).
                            sim.insert_card(ZoneId::Under(iid, UnderPile::Stack), 0, card.clone());
                            // Display facts: a digivolution card was added (top unchanged) and the
                            // host's DP changed (the moved card no longer contributes link DP).
                            sim.events.push(ClientEvent::DigivolutionAdded {
                                from: None,
                                host: sim.card_ref(iid),
                                card: CardRef::named(card.number().clone()),
                            });
                            let to = sim.read_query(|reader| reader.dp(iid))?;
                            sim.events.push(ClientEvent::DpChanged {
                                card: sim.card_ref(iid),
                                to,
                            });
                            // Q5823 §15-5-3 / §15-8-3: fire the host's `When::WhenUnderPlaced` self
                            // trigger + the board under-add observer sweep (the single choke).
                            sim.emit_under_placed_for_host(
                                iid,
                                p,
                                vec![card],
                                false,
                                generation,
                                placement_origin.clone(),
                            )?;
                        }
                    }
                    Ok(true)
                })
            }
        }
    }

    /// The [`Op::PlayLinkCardAsDigimon`] arm of [`Sim::apply_op`].
    ///
    /// Every no-op path here REPORTS. The arm used to answer [`OpReport::Took`]
    /// unconditionally, so "play 1 of this Digimon's link cards" on an Option link card looked, to
    /// `Applied` and to the probe, exactly like a play that happened. The candidate list
    /// is deliberately NOT pre-filtered (owner ruling 2026-08-23 ㉞: "play 1 of this Digimon's link
    /// cards" takes every link card as a candidate, and the Play procedure decides legality —
    /// becoming a link card does not turn an Option into a Digimon card), which is precisely why
    /// the refusal has to be recorded: it is the only channel that can tell the player why the
    /// candidate they picked did nothing.
    ///
    /// §4-6-2: a DUAL card is refused here too. This engine models one as `CardType::Digimon`
    /// with a [`DualSide`], and [`crate::CardDef::cant_be_played_to_the_field`] carries its printed
    /// "Can't play to the field" — a refusal the CARD makes, so it reads `NotEligible`, not a
    /// lock's `PlayerLocked`.
    pub(super) fn op_play_link_card_as_digimon(
        &mut self,
        host: Iid,
        link_index: usize,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        // N6 (BT22-075 Fakemon): play one of `host`'s link cards as a Digimon (free),
        // removing it from `links` and entering it through the shared play machinery.
        // Only the owner is needed now: the link pile is reached by host iid through the zone
        // entry/exit, never by a `battle[ix]` index (/ ADR 0009).
        let Some((p, ix)) = self.find_instance(host) else {
            self.refuse(Some(host), FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        // PEEK the link card while it is still linked: both refusals below leave it in the pile,
        // and the ORDER is the point — what the card IS comes before what the player may do.
        let peeked = self
            .game
            .players
            .get(p)
            .and_then(|pl| pl.battle.get(ix))
            .and_then(|inst| inst.links.get(link_index))
            .cloned();
        // §7-1 + §4-6-2: only a Digimon card that may be played to the field enters this way. A
        // Tamer / Option link card and a DUAL card are refused by what they are, so the reason is
        // `NotEligible`. Asking the lock first answered `PlayerLocked` for a Tamer link card under
        // the Tamer lock and for every DUAL card — neither is the lock's doing.
        let playable = peeked
            .as_deref()
            .and_then(|c| self.registry.get(c))
            .map(|d| d.card_type == CardType::Digimon && !d.cant_be_played_to_the_field());
        if playable == Some(false) {
            self.refuse(Some(host), FailReason::NotEligible);
            return Ok(OpReport::Failed);
        }
        // M5 (BT8-097) + A3d (BT14-017): §15-1-3 — a prohibition beats a
        // permission, so a barred Digimon card stays a link card.
        // A1: a link card (§10-1) sits in no zone a play wording scopes.
        let barred = peeked
            .map(|c| self.effect_play_is_blocked(p, &c, Zone::BattleArea))
            .transpose()?
            .unwrap_or(false);
        if barred {
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(OpReport::Failed);
        }
        let Some(source) =
            self.reserve_effect_play_card(p, ZoneId::Under(host, UnderPile::Links), link_index)
        else {
            self.refuse(Some(host), FailReason::Gone);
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
}

#[cfg(test)]
mod tests {
    use super::{Distinct, xros_line_label, xros_spec_label};
    use crate::sim::Sim;
    use crate::*;

    #[test]
    fn rb_and_p_materials_conflict_when_the_line_requires_different_numbers() {
        // Mechanism fixture: these Lv.3 prints do not qualify for X7 Superior Mode's real slots.
        let registry = crate::card_registry();
        let mut game = Game::new();
        game.players[0].hand = vec!["RB1-004".into(), "P-009".into(), "RB1-006".into()];
        let candidates: Vec<_> = ["RB1-004", "P-009", "RB1-006"]
            .iter()
            .enumerate()
            .map(|(idx, card)| super::MaterialCandidate {
                material: crate::XrosMaterialData::Hand(idx),
                display: (*card).into(),
                zone: CardZone::Hand,
                groups: vec![0],
                wildcard: false,
            })
            .collect();
        static SPEC: XrosMaterialSpec = XrosMaterialSpec {
            max: 3,
            ..XrosMaterialSpec::EMPTY
        };
        let req = XrosReq {
            materials: std::slice::from_ref(&SPEC),
            cost_reduction: 1,
            distinct_names: false,
            distinct_numbers: true,
        };
        let reader = crate::sim::Reader::new(&game, &registry);
        let constraints = reader.xros_constraints(&req, &candidates, (0, 0));
        assert!(!constraints.accepts(&[0, 1]));
        assert!(constraints.accepts(&[0, 2]));
        assert!(constraints.accepts(&[1, 2]));
        assert_eq!(game.players[0].hand.len(), 3);
    }

    #[test]
    fn two_real_kings_each_replace_one_material_requirement() {
        let registry = crate::card_registry();
        for by_effect in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 10;
            game.turn_count = 3;
            game.next_iid = 100;
            game.players[0].battle = vec![Instance::new(1, vec!["BT10-092".into()])];
            game.players[0].hand = vec![
                "BT10-111".into(),
                "BT10-111".into(),
                if by_effect { "BT10-104" } else { "BT10-066" }.into(),
            ];
            if by_effect {
                game.players[0].trash = vec!["BT10-066".into()];
            }
            for side in &mut game.players {
                side.deck = vec!["ST1-03".into(); 10];
            }
            let mut engine = Engine::new(game, &registry);
            for _ in 0..2 {
                let mut result = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
                while result == StepResult::AwaitDecision {
                    let answer = match engine.decision().unwrap().kind.selection_kind().clone() {
                        DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
                        DecisionKind::ChooseDigimon { min: 0, .. } => Answer::Iids(vec![]),
                        DecisionKind::ChooseCards { min: 0, .. } => Answer::Indices(vec![]),
                        ref other => panic!("unexpected {other:?}"),
                    };
                    result = engine.answer_choice(answer);
                }
                assert_eq!(result, StepResult::Idle);
            }
            assert_eq!(engine.committed().memory, 0);
            let mut result = engine.act(if by_effect {
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                }
            } else {
                Action::DigiXros {
                    player: 0,
                    hand_idx: 0,
                    materials: vec![],
                }
            });
            let mut answers = 0;
            let mut saw_materials = false;
            let mut saw_order = false;
            while result == StepResult::AwaitDecision {
                answers += 1;
                assert!(answers < 12);
                let answer = match engine.decision().unwrap().kind.selection_kind() {
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                    DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                    DecisionKind::ChooseMaterials {
                        options,
                        constraints,
                        ..
                    } => {
                        assert_eq!(options, &["BT10-111", "BT10-111"]);
                        assert_eq!(constraints.eligible, [Vec::<usize>::new(), Vec::new()]);
                        assert_eq!(constraints.wildcards, [0, 1]);
                        assert!(constraints.accepts(&[0, 1]));
                        assert!(!constraints.accepts(&[0, 0]));
                        saw_materials = true;
                        Answer::Indices(vec![0, 1])
                    }
                    DecisionKind::OrderCards { .. } => {
                        saw_order = true;
                        Answer::Indices(vec![0, 1])
                    }
                    kind => panic!("unexpected decision: {kind:?}"),
                };
                engine = Engine::restore(
                    serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap())
                        .unwrap(),
                    &registry,
                );
                result = engine.answer_choice(answer);
            }
            assert_eq!(result, StepResult::Idle);
            assert!(saw_materials && saw_order);
            let played = engine.committed().players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some("BT10-066"))
                .unwrap();
            assert_eq!(
                played.face_up_ids().map(String::as_str).collect::<Vec<_>>(),
                ["BT10-111", "BT10-111", "BT10-066"]
            );
            assert!(
                !engine.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 100 || i.iid == 101)
            );
            assert_eq!(engine.committed().memory, -4);
        }
    }

    #[test]
    fn real_material_order_survives_rejection_restore_and_replay() {
        let registry = crate::card_registry();
        for top_first in [vec![0, 1], vec![1, 0]] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 10;
            game.turn_count = 3;
            game.next_iid = 100;
            game.players[0].hand = vec!["EX3-014".into(), "BT1-015".into(), "BT1-016".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::DigiXros {
                    player: 0,
                    hand_idx: 0,
                    materials: vec![
                        crate::XrosMaterialData::Hand(1),
                        crate::XrosMaterialData::Hand(2)
                    ]
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                engine.decision().unwrap().kind,
                DecisionKind::OrderCards { .. }
            ));
            let before = engine.snapshot();
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![0, 0])),
                StepResult::AwaitDecision
            );
            assert_eq!(engine.committed().players[0].hand.len(), 3);
            assert_eq!(engine.committed().memory, 10);
            engine = Engine::restore(
                serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap()).unwrap(),
                &registry,
            );
            let mut answers = vec![Answer::Indices(top_first.clone())];
            let mut result = engine.answer_choice(answers[0].clone());
            while result == StepResult::AwaitDecision {
                assert!(answers.len() < 10);
                let answer = match engine.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
                    ref kind => panic!("unexpected follow-up: {kind:?}"),
                };
                answers.push(answer.clone());
                result = engine.answer_choice(answer);
            }
            assert_eq!(result, StepResult::Idle);
            let expected: Vec<_> = top_first
                .iter()
                .rev()
                .map(|&i| ["BT1-015", "BT1-016"][i])
                .chain(["EX3-014"])
                .collect();
            assert_eq!(
                engine.committed().players[0].battle[0]
                    .face_up_ids()
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
                expected
            );
            assert_eq!(engine.committed().memory, 1);
            assert!(engine.committed().players[0].hand.is_empty());
            let replay = Engine::restore(Continuation { answers, ..before }, &registry);
            assert_eq!(
                serde_json::to_value(replay.committed()).unwrap(),
                serde_json::to_value(engine.committed()).unwrap()
            );
        }
    }

    /// The material heading a player reads while placing DigiXros materials: every modifier is
    /// that language's own sentence, standing where its faces put it — before the noun head in
    /// ja and zh, after "w/" in English — and the colour is the swatch plus that language's
    /// colour word, the shape the §8-1-2-1 requirement label uses, because a player meets the
    /// two in the same dialog.
    #[test]
    fn a_material_spec_heading_is_written_in_all_four_languages() {
        static SPEC: XrosMaterialSpec = XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            colors: &[Color::Blue],
            name: crate::NameRequirement::Exact(&["グレイモン"]),
            traits: &["クロスハート"],
            level: Some(4),
            prints_save: true,
            max: 1,
            ..XrosMaterialSpec::EMPTY
        };
        let label = xros_spec_label("T-XROS", &SPEC, Distinct::NONE, 1);
        assert_eq!(
            [
                label.en.as_ref(),
                label.ja.as_ref(),
                label.zh_hant.as_ref(),
                label.zh_hans.as_ref()
            ],
            [
                "Lv.4 🔵 Blue Digimon card w/[Greymon] and [Xros Heart] trait and ＜Save＞ in text",
                "🔵 青の「グレイモン」特徴に「クロスハート」を持つ≪セーブ≫の記述があるLv.4のデジモンカード",
                "🔵 藍色「暴龍獸」擁有「Xros Heart」特徵有記載《儲存》Lv.4的數碼寶貝卡",
                "🔵 蓝色“暴龙兽”且拥有“Xros Heart”特征且记述有《保存》的Lv.4数码宝贝卡牌",
            ]
        );
    }

    /// BT17-057's second slot, in each language exactly as its face prints the slot.
    #[test]
    fn a_slot_heading_is_the_faces_own_word_order() {
        static SPEC: XrosMaterialSpec = XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            traits: &["サイボーグ型"],
            level: Some(5),
            ..XrosMaterialSpec::EMPTY
        };
        let label = xros_spec_label("BT17-057", &SPEC, Distinct::NONE, 1);
        assert_eq!(label.en.as_ref(), "Lv.5 Digimon card w/[Cyborg] trait");
        assert_eq!(
            label.ja.as_ref(),
            "特徴に「サイボーグ型」を持つLv.5のデジモンカード"
        );
        assert_eq!(label.zh_hant.as_ref(), "擁有「生化型」特徵Lv.5的數碼寶貝卡");
        assert_eq!(label.zh_hans.as_ref(), "拥有“改造型”特征的Lv.5数码宝贝卡牌");
    }

    /// A whole requirement line is the same reading, once per slot, joined with the face's ×,
    /// a multi-card slot counted the way the face counts it and, with several slots, the
    /// 「名称の異なる」 constraint spelled out after them.
    #[test]
    fn a_requirement_line_heading_repeats_that_reading_per_slot() {
        static MATERIALS: [XrosMaterialSpec; 2] = [
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["グレイモン"]),
                max: 1,
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                card_type: Some(CardType::Digimon),
                any_traits: &["クロスハート", "ブルーフレア"],
                max: 2,
                ..XrosMaterialSpec::EMPTY
            },
        ];
        static REQ: XrosReq = XrosReq {
            materials: &MATERIALS,
            cost_reduction: 0,
            distinct_numbers: false,
            distinct_names: true,
        };
        let label = xros_line_label("T-XROS", &REQ);
        assert_eq!(
            label.en.as_ref(),
            "[Greymon]×2 Digimon cards w/[Xros Heart] or [Blue Flare] trait · w/different names"
        );
        assert_eq!(
            label.zh_hant.as_ref(),
            "「暴龍獸」×2張擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡 · 名稱不同"
        );
        assert_eq!(
            label.ja.as_ref(),
            "「グレイモン」×特徴に「クロスハート」/「ブルーフレア」を持つデジモンカード2枚 · 名称の異なる"
        );
        assert_eq!(
            label.zh_hans.as_ref(),
            "“暴龙兽”×2张拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌 · 名称不同"
        );
    }

    /// EX3-014's sole slot carries the line's 「名称の異なる」 in its own heading — the window's
    /// prompt is the engine's, so the heading is where the requirement is stated — and its
    /// line label counts the five the way each face does. The fragment is that language's own
    /// sentence, the English one the enumeration its face prints.
    #[test]
    fn a_fragment_slot_heading_is_the_faces_sentence() {
        static SPEC: XrosMaterialSpec = XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            trait_fragments: &["竜"],
            max: 5,
            ..XrosMaterialSpec::EMPTY
        };
        let label = xros_spec_label(
            "EX3-014",
            &SPEC,
            Distinct {
                names: true,
                numbers: false,
            },
            1,
        );
        assert_eq!(
            label.en.as_ref(),
            "Digimon card w/different names and [Dragon], [saur], or [Ceratopsian] in any trait"
        );
        assert_eq!(
            label.ja.as_ref(),
            "特徴に「竜」を含む名称の異なるデジモンカード"
        );
        assert_eq!(label.zh_hant.as_ref(), "含有「龍」特徵名稱不同的數碼寶貝卡");
        assert_eq!(
            label.zh_hans.as_ref(),
            "特征中包含“龙”且名称不同的数码宝贝卡牌"
        );
        static REQ: XrosReq = XrosReq {
            materials: std::slice::from_ref(&SPEC),
            cost_reduction: 2,
            distinct_numbers: false,
            distinct_names: true,
        };
        let line = xros_line_label("EX3-014", &REQ);
        assert_eq!(
            line.en.as_ref(),
            "5 Digimon cards w/different names and [Dragon], [saur], or [Ceratopsian] in any trait"
        );
        assert_eq!(
            line.ja.as_ref(),
            "特徴に「竜」を含む名称の異なるデジモンカード5枚"
        );
        assert_eq!(
            line.zh_hant.as_ref(),
            "5張含有「龍」特徵名稱不同的數碼寶貝卡"
        );
        assert_eq!(
            line.zh_hans.as_ref(),
            "5张特征中包含“龙”且名称不同的数码宝贝卡牌"
        );
    }

    /// BT19-070's sole slot folds the line's 「カードナンバーの異なる」 in where each face puts it —
    /// leading the slot in ja / zh-Hant, the first 且-clause in zh-Hans, after "w/" in English —
    /// and the line label counts the three; the ja and zh-Hans line labels are the face's own
    /// line verbatim.
    #[test]
    fn a_sole_slot_heading_states_the_lines_card_number_constraint() {
        static SPEC: XrosMaterialSpec = XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            traits: &["合成型"],
            level: Some(4),
            max: 3,
            ..XrosMaterialSpec::EMPTY
        };
        static REQ: XrosReq = XrosReq {
            materials: std::slice::from_ref(&SPEC),
            cost_reduction: 1,
            distinct_numbers: true,
            distinct_names: false,
        };
        let label = xros_spec_label("BT19-070", &SPEC, Distinct::for_sole_slot(&REQ), 1);
        assert_eq!(
            label.ja.as_ref(),
            "カードナンバーの異なる特徴に「合成型」を持つLv.4のデジモンカード"
        );
        assert_eq!(
            label.zh_hant.as_ref(),
            "卡片編號不同擁有「合成型」特徵Lv.4的數碼寶貝卡"
        );
        assert_eq!(
            label.zh_hans.as_ref(),
            "卡牌编号不同且拥有“合成型”特征的Lv.4数码宝贝卡牌"
        );
        assert_eq!(
            label.en.as_ref(),
            "Lv.4 Digimon card w/[Composite] trait and different card numbers"
        );
        let line = xros_line_label("BT19-070", &REQ);
        assert_eq!(
            line.ja.as_ref(),
            "カードナンバーの異なる特徴に「合成型」を持つLv.4のデジモンカード3枚"
        );
        assert_eq!(
            line.zh_hans.as_ref(),
            "3张卡牌编号不同且拥有“合成型”特征的Lv.4数码宝贝卡牌"
        );
        assert_eq!(
            line.en.as_ref(),
            "3 Lv.4 Digimon cards w/[Composite] trait and different card numbers"
        );
        // A multi-slot line keeps the constraint on the line label, after the slots.
        static TWO: [XrosMaterialSpec; 2] = [
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["グレイモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ガルルモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ];
        static TWO_REQ: XrosReq = XrosReq {
            materials: &TWO,
            cost_reduction: 0,
            distinct_numbers: true,
            distinct_names: false,
        };
        let two = xros_line_label("T-XROS", &TWO_REQ);
        assert_eq!(
            two.ja.as_ref(),
            "「グレイモン」×「ガルルモン」 · カードナンバーの異なる"
        );
        assert_eq!(
            two.en.as_ref(),
            "[Greymon]×[Garurumon] · w/different card numbers"
        );
        assert_eq!(
            xros_spec_label("T-XROS", &TWO[0], Distinct::for_sole_slot(&TWO_REQ), 1)
                .ja
                .as_ref(),
            "「グレイモン」"
        );
    }

    /// BT21-030's unbounded slot (`u8::MAX`) is counted ∞ the way the face counts it, and the
    /// whole ja / zh-Hant / zh-Hans line labels are the face's own line verbatim.
    #[test]
    fn an_unbounded_slot_is_counted_the_way_the_face_counts_it() {
        static SPEC: XrosMaterialSpec = XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            any_traits: &["クロスハート", "ブルーフレア"],
            max: u8::MAX,
            ..XrosMaterialSpec::EMPTY
        };
        static REQ: XrosReq = XrosReq {
            materials: std::slice::from_ref(&SPEC),
            cost_reduction: 1,
            distinct_numbers: true,
            distinct_names: false,
        };
        let line = xros_line_label("BT21-030", &REQ);
        assert_eq!(
            line.ja.as_ref(),
            "カードナンバーの異なる特徴に「クロスハート」/「ブルーフレア」を持つデジモンカード∞枚"
        );
        assert_eq!(
            line.zh_hant.as_ref(),
            "∞張卡片編號不同擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡"
        );
        assert_eq!(
            line.zh_hans.as_ref(),
            "∞张卡牌编号不同且拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌"
        );
        assert_eq!(
            line.en.as_ref(),
            "∞ Digimon cards w/[Xros Heart] or [Blue Flare] trait and different card numbers"
        );
    }

    /// A slot with its own authored heading prints it verbatim — as the slot heading and as the
    /// sole-slot line label alike — whatever the data fields would have composed.
    #[test]
    fn an_authored_slot_heading_is_printed_verbatim() {
        static HEADING: crate::HeadingRef = crate::HeadingRef::fixture(PromptText::new(
            "Lv.5 or lower Digimon card w/[Gokuumon] in text or w/[SW] trait",
            "Lv.5以下の、「ゴクウモン」の記述があるか特徴「SW」を持つデジモンカード",
            "Lv.5以下、有記載「孫悟空獸」或擁有「SW」特徵的數碼寶貝卡",
            "等级不高于Lv.5，且记述有“悟空兽”或拥有“SW”特征的数码宝贝卡牌",
        ));
        static SPEC: XrosMaterialSpec = XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            is: Some(|_| true),
            heading: Some(&HEADING),
            ..XrosMaterialSpec::EMPTY
        };
        static REQ: XrosReq = XrosReq {
            materials: std::slice::from_ref(&SPEC),
            cost_reduction: 2,
            distinct_numbers: false,
            distinct_names: false,
        };
        let slot = xros_spec_label("EX12-015", &SPEC, Distinct::for_sole_slot(&REQ), 1);
        let line = xros_line_label("EX12-015", &REQ);
        for label in [slot, line] {
            assert_eq!(label.ja.as_ref(), HEADING.ja.as_ref());
            assert_eq!(label.zh_hant.as_ref(), HEADING.zh_hant.as_ref());
            assert_eq!(label.zh_hans.as_ref(), HEADING.zh_hans.as_ref());
            assert_eq!(label.en.as_ref(), HEADING.en.as_ref());
        }
    }

    /// BT10-013's zh-Hant face writes 「多路路獸」 and 「弩機獸」 where the pool's rows write 多魯路獸
    /// and 弩炮獸: its DigiXros headings say what its face says, and a card that prints the row's
    /// spelling (BT19-033 for ドルルモン) still reads the row.
    #[test]
    fn a_material_heading_spells_a_name_the_way_the_digixros_card_does() {
        static DORULUMON: XrosMaterialSpec = XrosMaterialSpec {
            name: crate::NameRequirement::Exact(&["ドルルモン"]),
            max: 1,
            ..XrosMaterialSpec::EMPTY
        };
        assert_eq!(
            xros_spec_label("BT10-013", &DORULUMON, Distinct::NONE, 1)
                .zh_hant
                .as_ref(),
            "「多路路獸」"
        );
        assert_eq!(
            xros_spec_label("BT19-033", &DORULUMON, Distinct::NONE, 1)
                .zh_hant
                .as_ref(),
            "「多魯路獸」"
        );
        assert_eq!(
            xros_spec_label("BT10-013", &DORULUMON, Distinct::NONE, 1)
                .zh_hans
                .as_ref(),
            "“多鲁路兽”"
        );
    }

    #[test]
    fn mixed_zone_material_names_read_the_field_copy_as_it_stands() {
        let registry = Registry::new(vec![&XPART_A, &XPART_B, &XROS]);
        let req = XrosReq {
            materials: &[XrosMaterialSpec::EMPTY, XrosMaterialSpec::EMPTY],
            cost_reduction: 1,
            distinct_names: true,
            distinct_numbers: false,
        };
        for (hand, renamed, accepted) in [
            ("T-XPARTB", "Partmon B", false),
            ("T-XPARTA", "Partmon B", true),
        ] {
            let mut game = Game::new();
            game.players[0].hand = vec![hand.into()];
            let mut field = Instance::new(1, vec!["T-XPARTA".into()]);
            field.buffs_mut().push(Buff::rule(
                BuffKind::OverrideCardInfo {
                    name: Some(renamed.into()),
                    colors: vec![],
                    base_dp: None,
                },
                crate::DurationData::ThisTurn,
            ));
            game.players[0].battle.push(field);
            let sim = Sim::new(&mut game, &registry, &[]);
            assert_eq!(
                sim.reader().xros_materials_accepted(
                    0,
                    &[
                        crate::XrosMaterialData::Battle(1),
                        crate::XrosMaterialData::Hand(0)
                    ],
                    &req,
                    (0, 0)
                ),
                accepted
            );
            assert!(sim.reader().dna_material_named(
                0,
                crate::DnaSourceData::Field(1),
                &XROS,
                "Partmon B"
            ));
            assert!(!sim.reader().dna_material_named(
                0,
                crate::DnaSourceData::Field(1),
                &XROS,
                "Partmon A"
            ));
        }
    }

    // ===== Interactive DigiXros material collection =====

    // "DigiXros -3: Partmon A x1 + Partmon B x1", play cost 8.
    static XROS: CardDef = CardDef {
        number: "T-XROS",
        name: "Xrosmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(8),
        digixros: &[XrosReq {
            materials: &[
                XrosMaterialSpec {
                    name: crate::NameRequirement::Exact(&["Partmon A"]),
                    ..XrosMaterialSpec::EMPTY
                },
                XrosMaterialSpec {
                    name: crate::NameRequirement::Exact(&["Partmon B"]),
                    ..XrosMaterialSpec::EMPTY
                },
            ],
            cost_reduction: 3,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };
    static XPART_A: CardDef = CardDef {
        number: "T-XPARTA",
        name: "Partmon A",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static XPART_B: CardDef = CardDef {
        number: "T-XPARTB",
        name: "Partmon B",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn xros_choices_identify_the_exact_visible_host_and_filtered_pile_slot() {
        static TAMER: CardDef = CardDef {
            number: "T-MATERIAL-HOST",
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&XROS, &XPART_A, &XPART_B, &TAMER]);
        let mut game = Game::new();
        game.players[0].hand = vec![XPART_A.number.into()];
        game.players[0].battle = vec![
            Instance::new(1, vec![XPART_A.number.into()]),
            Instance::new(2, vec![XPART_A.number.into()]),
            Instance::new(
                3,
                vec![
                    TAMER.number.into(),
                    XPART_A.number.into(),
                    TAMER.number.into(),
                ],
            ),
            Instance::new(4, vec![XPART_A.number.into(), TAMER.number.into()]),
        ];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let question = sim
            .collect_xros_materials(
                0,
                &XROS,
                &XROS.number.into(),
                (usize::MAX, 0),
                true,
                &[],
                (Payment::FULL, 0, Zone::BattleArea),
            )
            .err()
            .expect("material choice");
        let DecisionKind::ChooseMaterials { locations, .. } = question.0.kind else {
            panic!("materials")
        };
        assert_eq!(
            locations,
            vec![
                None,
                Some(crate::PickLocationData {
                    iid: 1,
                    position: None
                }),
                Some(crate::PickLocationData {
                    iid: 2,
                    position: None
                }),
                Some(crate::PickLocationData {
                    iid: 3,
                    position: Some(1)
                }),
                Some(crate::PickLocationData {
                    iid: 4,
                    position: Some(0)
                }),
            ]
        );
    }

    fn xros_inst(iid: Iid, card: &str) -> Instance {
        Instance {
            iid,
            stack: vec![StackCard::up((card.to_string()).into())],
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

    #[test]
    fn material_exit_removes_the_lock_before_pricing_and_can_make_play_affordable() {
        static LOCK_PART: CardDef = CardDef {
            number: "T-LOCK-PART",
            name: "Partmon A",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::PlayCostReduction,
                condition: RuleEffect::UNCONDITIONAL,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&XROS, &LOCK_PART]);
        for remaining_lock in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = -5;
            game.next_iid = 10;
            game.players[0].hand = vec!["T-XROS".into()];
            game.players[0].battle.push(xros_inst(1, "T-LOCK-PART"));
            if remaining_lock {
                game.players[1].battle.push(xros_inst(2, "T-LOCK-PART"));
            }
            let mut engine = Engine::new(game, &reg);
            assert_eq!(
                engine.act(Action::DigiXros {
                    player: 0,
                    hand_idx: 0,
                    materials: vec![crate::XrosMaterialData::Battle(1)]
                }),
                StepResult::Idle
            );
            let game = engine.committed();
            if remaining_lock {
                assert_eq!(game.memory, -5);
                assert_eq!(game.players[0].hand, ["T-XROS"]);
                assert_eq!(game.players[0].trash, ["T-LOCK-PART"]);
                assert!(
                    game.players[0].battle.is_empty(),
                    "placed material stays spent when full payment fails"
                );
            } else {
                assert_eq!(
                    game.memory, -10,
                    "fresh price is 8 - 3 after the material's lock leaves"
                );
                assert_eq!(game.players[0].battle[0].stack(), ["T-LOCK-PART", "T-XROS"]);
            }
        }
    }

    #[test]
    fn would_stage_precedes_fresh_materials_and_is_not_a_xros_material() {
        static GATE: PromptRef = PromptRef::new("Stage?", "下に置く？", "放到下面？", "放到下方？");
        static INCOMING: CardDef = CardDef {
            number: "T-STAGED-XROS",
            name: "Staged Xros",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            play_cost: CardNumber::new(8),
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            digixros: XROS.digixros,
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(material_count) = ctx.event.digixros_material_count() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: material_count as i32,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static STAGER: CardDef = CardDef {
            number: "T-XROS-STAGER",
            name: "Stager",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(if ctx.activation_gate(&GATE)? {
                            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![crate::OpData::StagePlayBattleCardUnder {
                                    source: ctx.game.test_reference(1),
                                }],
                                replace: crate::ReplaceData::PermitDigiXros {
                                    members: vec![0],
                                    reduction: 1,
                                    under_tamer: 0,
                                    trash: usize::MAX,
                                },
                            })
                        } else {
                            crate::OutcomeData::Nothing
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&INCOMING, &STAGER, &XPART_A, &XPART_B]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        game.next_iid = 10;
        game.players[0].hand = vec![INCOMING.number.into()];
        game.players[0].battle = vec![
            Instance::new(1, vec![XPART_A.number.into(), XPART_B.number.into()]),
            Instance::new(2, vec![STAGER.number.into()]),
        ];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: Vec::new()
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            engine.decision().unwrap().kind,
            DecisionKind::YesNo
        ));
        assert_eq!(
            engine.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseMaterials {
            options,
            zones,
            constraints,
            ..
        } = &engine.decision().unwrap().kind
        else {
            panic!("fresh material pick");
        };
        assert_eq!(options, &[XPART_A.number]);
        assert_eq!(zones, &[CardZone::Trash]);
        assert_eq!(
            constraints.limits,
            vec![crate::MaterialLimit {
                min: 0,
                indices: vec![],
                max: 0
            }]
        );
        assert_eq!(
            engine.answer_choice(Answer::Indices(vec![0])),
            StepResult::Idle
        );
        assert_eq!(
            engine.committed().memory,
            7,
            "pay 8-1-3, then count only the one actual Xros material"
        );
        let instance = engine.committed().players[0]
            .battle
            .iter()
            .find(|instance| instance.iid == 10)
            .unwrap();
        assert_eq!(
            instance.stack(),
            [XPART_B.number, XPART_A.number, INCOMING.number]
        );
        assert!(engine.events().iter().any(|event| matches!(event, ClientEvent::DigivolutionAdded { host, card, .. } if host.iid == Some(10) && card.card.as_deref() == Some(XPART_B.number))));
    }

    #[test]
    fn material_overflow_is_paid_once_before_the_final_capacity_check() {
        let reg = Registry::new(vec![&XROS, &XPART_A, &crate::cards::card_bt16_013::CARD]);
        for (memory, played) in [(-2, false), (-1, true)] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = memory;
            game.next_iid = 10;
            game.players[0].hand = vec!["T-XROS".into()];
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["BT16-013".into(), "T-XPARTA".into()]));
            let mut engine = Engine::new(game, &reg);
            assert_eq!(
                engine.act(Action::DigiXros {
                    player: 0,
                    hand_idx: 0,
                    materials: vec![crate::XrosMaterialData::Battle(1)]
                }),
                StepResult::Idle
            );
            let game = engine.committed();
            assert_eq!(game.memory, if played { -10 } else { -6 });
            assert_eq!(game.players[0].battle.len(), usize::from(played));
            assert_eq!(
                game.players[0]
                    .trash
                    .iter()
                    .filter(|card| card.as_str() == "BT16-013")
                    .count(),
                1
            );
            if played {
                assert!(game.players[0].hand.is_empty());
                assert_eq!(game.players[0].battle[0].stack(), ["T-XPARTA", "T-XROS"]);
            } else {
                assert_eq!(game.players[0].hand, ["T-XROS"]);
                assert_eq!(game.players[0].trash, ["BT16-013", "T-XPARTA"]);
            }
        }
    }

    #[test]
    fn specified_hand_material_stays_private_during_would_and_does_not_rebind() {
        static GATE: PromptRef = PromptRef::new(
            "Trash the first hand card?",
            "最初の手札を破棄する？",
            "廢棄第一張手牌？",
            "废弃第一张手牌？",
        );
        static OBSERVER: CardDef = CardDef {
            number: "T-OBSERVER",
            name: "Observer",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.activation_gate(&GATE)? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::TrashFromHand {
                                player: 0,
                                indices: vec![0],
                            }],
                            replace: crate::ReplaceData::ReducePlayCost(0),
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&XROS, &XPART_A, &OBSERVER]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        game.next_iid = 10;
        game.players[0].hand = vec!["T-XROS".into(), "T-XPARTA".into(), "T-XPARTA".into()];
        game.players[0].battle.push(xros_inst(1, "T-OBSERVER"));
        let action = Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::Hand(1)],
        };
        let mut draft = game.clone();
        let mut sim = Sim::new(&mut draft, &reg, &[]);
        assert!(sim.run_action(&action).is_err());
        assert!(
            !sim.decisions
                .information
                .capture(sim.game, ZoneId::Hand(0), 0)
                .unwrap()
                .is_public()
        );
        assert!(
            !sim.decisions
                .information
                .capture(sim.game, ZoneId::Hand(0), 1)
                .unwrap()
                .is_public()
        );
        for answer in [false, true] {
            let mut engine = Engine::new(game.clone(), &reg);
            assert_eq!(engine.act(action.clone()), StepResult::AwaitDecision);
            let question = engine.decision().cloned();
            assert_eq!(
                engine.answer_choice(Answer::Iids(vec![999])),
                StepResult::AwaitDecision
            );
            assert_eq!(engine.decision(), question.as_ref());
            let snapshot =
                serde_json::from_str(&serde_json::to_string(&engine.snapshot()).unwrap()).unwrap();
            let mut restored = Engine::restore(snapshot, &reg);
            assert_eq!(
                restored.answer_choice(Answer::Bool(answer)),
                StepResult::Idle
            );
            let game = restored.committed();
            if answer {
                assert_eq!(game.memory, 10);
                // Failed reservations return to the hand's end, preserving the other copy.
                assert_eq!(game.players[0].hand, ["T-XPARTA", "T-XROS"]);
                assert_eq!(game.players[0].trash, ["T-XPARTA"]);
                assert_eq!(
                    game.players[0].battle.len(),
                    1,
                    "the other identical copy cannot replace the spent selection"
                );
            } else {
                assert_eq!(game.memory, 5);
                assert_eq!(game.players[0].hand, ["T-XPARTA"]);
                assert_eq!(
                    game.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 10)
                        .unwrap()
                        .stack(),
                    ["T-XPARTA", "T-XROS"]
                );
            }
        }
    }

    // The empty TEMPLATE action pauses on ONE grouped, zone-tagged pick (min_total 1)
    // spanning every legal source, and the answered pick lands the DigiXros with the per-material
    // cost reduction. Revert the interactive branch in `Sim::digixros` → Idle, no play → fails.
    #[test]
    fn empty_template_raises_grouped_pick_and_plays() {
        let reg = Registry::new(vec![&XROS, &XPART_A, &XPART_B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["T-XROS".into(), "T-XPARTA".into()];
        g.players[0].battle.push(xros_inst(1, "T-XPARTB"));
        g.next_iid = 2;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: Vec::new(),
        });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the template pauses on the material pick"
        );
        match e
            .decision()
            .expect("pending grouped pick")
            .kind
            .selection_kind()
        {
            DecisionKind::ChooseMaterials {
                options,
                constraints,
                zones,
                min: min_total,
                ..
            } => {
                assert_eq!(
                    options,
                    &vec!["T-XPARTA".to_string(), "T-XPARTB".into()],
                    "hand + battle candidates, in source order"
                );
                assert_eq!(
                    zones,
                    &vec![CardZone::Hand, CardZone::Battle],
                    "each candidate is zone-tagged"
                );
                assert_eq!(*min_total, 1, "§7-2-2-4: at least one material");
                assert_eq!(constraints.capacities, vec![1, 1]);
                assert_eq!(constraints.eligible, vec![vec![0], vec![1]]);
            }
            k => panic!("expected ChooseGrouped, got {k:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        let inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-XROS"))
            .expect("Xrosmon landed");
        assert_eq!(inst.stack().len(), 3, "both materials placed underneath");
        assert!(
            c.players[0].hand.is_empty(),
            "hand material + the Xros card left the hand"
        );
        assert_eq!(c.memory, 3 - (8 - 3 * 2), "cost 8 − 3 per material × 2");
    }

    // An all-empty answer is REJECTED by the min_total validator — the engine re-asks
    // instead of committing a zero-material no-op (§7-2-2-4 guarded at the pick itself; like
    // every pick, a non-conforming answer never advances the cursor — the UI/bot only submit
    // conforming answers, enforced by the FE picker and `match-ai::construct_answer`).
    #[test]
    fn grouped_pick_rejects_empty_answer() {
        let reg = Registry::new(vec![&XROS, &XPART_A]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["T-XROS".into(), "T-XPARTA".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: Vec::new(),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(Vec::new())),
            StepResult::AwaitDecision,
            "an empty pick violates min_total and re-asks"
        );
        assert!(
            matches!(
                &e.decision().expect("still pending").kind,
                DecisionKind::ChooseMaterials { min: 1, .. }
            ),
            "the same grouped pick is re-raised, nothing committed"
        );
        assert!(e.committed().players[0].battle.is_empty());
    }

    // Review lens finding: a multi-line card whose FIRST line has no candidates must not
    // offer that line — with exactly one viable line the mode ask is skipped and the material
    // pick is raised directly. Revert the viable-line filter in `collect_xros_materials` → the
    // first decision is a ChooseMode over BOTH lines → fails.
    #[test]
    fn multi_line_template_offers_only_viable_lines() {
        static XROS2: CardDef = CardDef {
            number: "T-XROS2",
            name: "Twolinemon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(8),
            digixros: &[
                XrosReq {
                    materials: &[XrosMaterialSpec {
                        name: crate::NameRequirement::Exact(&["Nonexistmon"]),
                        ..XrosMaterialSpec::EMPTY
                    }],
                    cost_reduction: 3,
                    distinct_numbers: false,
                    distinct_names: false,
                },
                XrosReq {
                    materials: &[XrosMaterialSpec {
                        name: crate::NameRequirement::Exact(&["Partmon A"]),
                        ..XrosMaterialSpec::EMPTY
                    }],
                    cost_reduction: 3,
                    distinct_numbers: false,
                    distinct_names: false,
                },
            ],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&XROS2, &XPART_A]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["T-XROS2".into(), "T-XPARTA".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: Vec::new(),
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("pending").kind.selection_kind() {
            DecisionKind::ChooseMaterials { requirements, .. } => {
                assert_eq!(
                    requirements.len(),
                    1,
                    "straight to the ONE viable line's material pick"
                );
                let GroupLabel::Text(heading) = &requirements[0] else {
                    panic!("a material slot heading is engine-built text");
                };
                assert_eq!(heading.en.as_ref(), "[Partmon A]");
            }
            k => panic!("expected ChooseGrouped (mode ask skipped), got {k:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].battle.len(),
            1,
            "the pick lands the play"
        );
    }

    // A DigiXros hand template with NO usable material anywhere is withheld from
    // `legal_actions` (it used to surface, then silently no-op). Revert the existence clause in
    // `Reader::can_initiate_digixros` → the action appears → fails.
    #[test]
    fn xros_template_withheld_without_candidates() {
        let reg = Registry::new(vec![&XROS, &XPART_A]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["T-XROS".into()];
        let has_xros = legal_actions(&g, &reg)
            .expect("board query settles")
            .into_iter()
            .any(|a| matches!(a, Action::DigiXros { .. }));
        assert!(!has_xros, "no material candidate anywhere ⇒ no template");
        // With one usable hand material it surfaces again.
        g.players[0].hand.push("T-XPARTA".into());
        let has_xros = legal_actions(&g, &reg)
            .expect("board query settles")
            .into_iter()
            .any(|a| matches!(a, Action::DigiXros { .. }));
        assert!(has_xros);
    }

    // M8 (ST20-15 shape): an Option whose `[Main]` returns the
    // `PlaceThisCardFaceUpOnSecurity` marker is NOT trashed — the used card itself lands
    // FACE UP on TOP of its user's security stack, and the public `Moved{to: Security}`
    // event names it (§15-14-5 / §3-1-3). Revert the marker handling and the card is
    // trashed instead → this fails.
    static PLACER: CardDef = CardDef {
        number: "T-PLACER",
        name: "Placemon's Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisCardFaceUpOnSecurity,
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    static GREEN: CardDef = CardDef {
        number: "T-GREEN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    #[test]
    fn use_option_place_this_card_faceup_on_security() {
        let reg = Registry::new(vec![&PLACER, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["T-PLACER".into()];
        // §4-22 colour requirement: a green field Digimon.
        g.players[0].battle.push(Instance {
            iid: 1,
            stack: vec!["T-GREEN".into()],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        g.players[0].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.is_empty(),
            "the §9-1-5 trash is suppressed"
        );
        assert_eq!(c.players[0].security.len(), 2);
        let top = c.players[0].security.last().expect("top security card");
        assert_eq!(
            top.card, "T-PLACER",
            "the used card is the TOP security card"
        );
        assert!(top.faceup, "placed face UP");
        assert!(
            !c.players[0].security[0].faceup,
            "the pre-existing card stays face down"
        );
        // The public fact names the (face-up ⇒ public) card.
        assert!(e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::Moved { player: 0, to: Zone::Security, cards, .. }
                if cards == &vec![Some("T-PLACER".to_string())]
        )));
    }

    // G3 (ST21-15 shape): the BOTTOM marker — the used Option lands FACE UP at index 0 (the
    // last card a §13 check would reveal), the existing top stays put, the §9-1-5 trash is
    // suppressed, and the public `Moved{to: Security}` names it. Revert the bottom-marker
    // handling in `use_option` and the card is trashed instead → this fails.
    static BOTTOM_PLACER: CardDef = CardDef {
        number: "T-BPLACER",
        name: "Placemon's Bottom Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisCardFaceUpOnSecurityBottom,
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    #[test]
    fn use_option_place_this_card_faceup_on_security_bottom() {
        let reg = Registry::new(vec![&BOTTOM_PLACER, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["T-BPLACER".into()];
        // §4-22 colour requirement: a green field Digimon.
        g.players[0].battle.push(Instance {
            iid: 1,
            stack: vec!["T-GREEN".into()],
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        g.players[0].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.is_empty(),
            "the §9-1-5 trash is suppressed"
        );
        assert_eq!(c.players[0].security.len(), 2);
        let bottom = &c.players[0].security[0];
        assert_eq!(
            bottom.card, "T-BPLACER",
            "the used card is the BOTTOM security card (index 0)"
        );
        assert!(bottom.faceup, "placed face UP");
        let top = c.players[0].security.last().expect("top security card");
        assert_eq!(top.card, "T-SEC", "the pre-existing TOP is unchanged");
        assert!(!top.faceup, "the pre-existing card stays face down");
        // The public fact names the (face-up ⇒ public) card.
        assert!(e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::Moved { player: 0, to: Zone::Security, cards, .. }
                if cards == &vec![Some("T-BPLACER".to_string())]
        )));
    }

    // ── N3/N4: the option-use core + `Op::UseOptionFree` + `Event::OptionUsed` ──

    fn inst(iid: Iid, cards: &[&str]) -> Instance {
        Instance {
            iid,
            stack: cards
                .iter()
                .map(|c| StackCard::up((c.to_string()).into()))
                .collect(),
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

    // A plain green Option: `[Main]` draw 1 (the on-use canary).
    static DRAW_OPT: CardDef = CardDef {
        number: "T-DOPT",
        name: "Draw Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A green Digimon that reacts to "when you use an Option card" (draw 1 = the canary);
    // it also satisfies the green §4-22 colour requirement.
    static OPT_LISTENER: CardDef = CardDef {
        number: "T-OLIS",
        name: "Listengreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::WhenOptionUsed,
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

    // N4: the action use emits `Event::OptionUsed` through the single core — a
    // `When::WhenOptionUsed` listener reacts. Revert the `emit_trigger(Event::OptionUsed …)`
    // in `use_option_card` → the listener draw disappears → fails.
    #[test]
    fn action_use_emits_option_used_listener_reacts() {
        let reg = Registry::new(vec![&DRAW_OPT, &OPT_LISTENER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["T-DOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].battle.push(inst(1, &["T-OLIS"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].trash, vec!["T-DOPT".to_string()], "§9-1-5");
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "the option's own draw + the OptionUsed listener's draw"
        );
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // N3 + A7 §4-20: an option-use consumed by ＜Arts Digivolve＞ still emits the single
    // `OptionUsed` — §4-20 overwrites ONLY the §9-1-5 trash, the USE itself happened, so a
    // `When::WhenOptionUsed` listener reacts to the post-use board. Revert the N3 refactor's
    // fall-through (emit after the arts-digivolve branch in `use_option_card`) → the
    // listener draw disappears → fails.
    static ARTS_DUAL: CardDef = CardDef {
        number: "T-ADUAL",
        name: "Artsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        dual: Some(DualSide {
            name: "Test Option",
            colors: &[Color::Green],
            use_cost: CardNumber::new(1),
            option_effect: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            })],
        }),
        properties: &[Property::ArtsDigivolve],
        ..CardDef::EMPTY
    };

    static ARTS_TIMING: CardDef = CardDef {
        number: "T-ARTS-TIMING",
        name: "Arts timing fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        digivolve: ARTS_DUAL.digivolve,
        dual: Some(DualSide {
            name: "Timing option",
            colors: &[Color::Green],
            use_cost: CardNumber::new(1),
            option_effect: &[],
        }),
        properties: &[Property::ArtsDigivolve],
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.game.own_hand().len() == 1
                })),
                run: |ctx| {
                    Ok(OutcomeData::Sequence(vec![OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static ARTS_HAND_LISTENER: CardDef = CardDef {
        number: "T-ARTS-HAND-LISTENER",
        name: "Effect hand addition listener",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        effects: &[Effect::new(
            When::CardAddedToHand,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(OutcomeData::Sequence(vec![OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static ARTS_DRAW_SURVIVAL: CardDef = CardDef {
        number: "T-ARTS-SURVIVAL",
        name: "Bonus draw rule-check fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        digivolve: ARTS_DUAL.digivolve,
        dual: Some(DualSide {
            name: "Survival option",
            colors: &[Color::Green],
            use_cost: CardNumber::new(1),
            option_effect: &[],
        }),
        properties: &[Property::ArtsDigivolve],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|ctx| {
                if ctx.game.hand_len(ctx.controller) == 0 {
                    vec![Modifier::Dp(-5000)]
                } else {
                    vec![]
                }
            }),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn arts_bonus_precedes_trigger_conditions_and_is_not_an_effect_hand_addition() {
        let reg = Registry::new(vec![
            &ARTS_TIMING,
            &ARTS_HAND_LISTENER,
            &OPT_LISTENER,
            &GREEN,
        ]);
        let mut game = arts_bonus_game(4);
        game.players[0].hand = vec!["T-ARTS-TIMING".into()];
        game.players[0].battle.push(inst(2, &["T-OLIS"]));
        game.players[0]
            .battle
            .push(inst(3, &["T-ARTS-HAND-LISTENER"]));
        game.ensure_next_iid(4);
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let mut step = engine.answer_choice(Answer::Iids(vec![1]));
        for _ in 0..8 {
            if step != StepResult::AwaitDecision {
                break;
            }
            step = match &engine.decision().unwrap().kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    engine.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => panic!("only pending effect ordering may remain"),
            };
        }
        assert_eq!(step, StepResult::Idle);
        let game = engine.committed();
        assert_eq!(
            game.memory, 6,
            "use -1, post-bonus trigger +1, effect hand addition +1"
        );
        assert_eq!(
            game.players[0].hand.len(),
            2,
            "bonus draw and the OptionUsed listener draw"
        );
        assert_eq!(game.players[0].deck.len(), 2);
    }

    #[test]
    fn arts_bonus_precedes_the_zero_dp_rule_check() {
        let reg = Registry::new(vec![&ARTS_DRAW_SURVIVAL, &GREEN]);
        let mut game = arts_bonus_game(4);
        game.players[0].hand = vec!["T-ARTS-SURVIVAL".into()];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![1])),
            StepResult::Idle
        );
        let game = engine.committed();
        assert_eq!(game.players[0].hand.len(), 1);
        assert_eq!(game.players[0].deck.len(), 3);
        assert_eq!(
            game.players[0].battle[0].stack().len(),
            2,
            "drawing first keeps the evolved card above zero DP"
        );
        assert!(game.players[0].trash.is_empty());
    }

    static ACTUAL_DRAW_TWO: CardDef = CardDef {
        number: "T-ACTUAL-DRAW-TWO",
        name: "Partial draw fixture",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(OutcomeData::Sequence(vec![OpData::Draw {
                    player: ctx.controller,
                    n: 2,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    #[test]
    fn actual_draw_partial_effect_logs_the_one_card_added() {
        let reg = Registry::new(vec![&ACTUAL_DRAW_TWO, &GREEN]);
        let mut game = arts_bonus_game(1);
        game.players[0].hand = vec!["T-ACTUAL-DRAW-TWO".into()];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[0].hand.len(), 1);
        let events = engine.event_log().project(EventViewer::Seat(0));
        let drawn: Vec<_> = events
            .iter()
            .filter_map(|event| match event {
                ClientEvent::Drew { player: 0, n } => Some(*n),
                _ => None,
            })
            .collect();
        assert_eq!(drawn, vec![1]);
    }

    #[test]
    fn actual_draw_empty_arts_logs_no_cards_added() {
        let reg = Registry::new(vec![&ARTS_DUAL, &GREEN]);
        let mut engine = Engine::new(arts_bonus_game(0), &reg);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![1])),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].hand.is_empty());
        assert!(
            engine
                .event_log()
                .project(EventViewer::Seat(0))
                .iter()
                .all(|event| !matches!(event, ClientEvent::Drew { .. }))
        );
    }

    fn arts_bonus_game(deck_cards: usize) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 5;
        game.players[0].hand = vec!["T-ADUAL".into()];
        game.players[0].deck = vec!["T-GREEN".into(); deck_cards];
        game.players[0].battle.push(inst(1, &["T-GREEN"]));
        game.ensure_next_iid(2);
        game
    }

    #[test]
    fn arts_bonus_draws_once_after_restored_acceptance() {
        let reg = Registry::new(vec![&ARTS_DUAL, &GREEN]);
        let mut engine = Engine::new(arts_bonus_game(4), &reg);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.game().players[0].hand.len(), 1);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(engine.resume(Answer::Iids(vec![1])), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(
            game.players[0].hand.len(),
            2,
            "Option draw plus one digivolution bonus"
        );
        assert_eq!(game.players[0].deck.len(), 2);
        assert_eq!(
            game.players[0].battle[0].stack(),
            vec!["T-GREEN".to_string(), "T-ADUAL".to_string()]
        );
        assert!(game.players[0].trash.is_empty());
        assert_eq!(game.memory, 4);
    }

    #[test]
    fn arts_bonus_decline_keeps_only_the_option_draw() {
        let reg = Registry::new(vec![&ARTS_DUAL, &GREEN]);
        let mut engine = Engine::new(arts_bonus_game(4), &reg);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(engine.resume(Answer::Iids(vec![])), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(game.players[0].hand.len(), 1);
        assert_eq!(game.players[0].deck.len(), 3);
        assert_eq!(
            game.players[0].battle[0].stack(),
            vec!["T-GREEN".to_string()]
        );
        assert_eq!(game.players[0].trash, vec!["T-ADUAL".to_string()]);
        assert_eq!(game.memory, 4);
    }

    #[test]
    fn arts_bonus_empty_deck_still_completes_main_phase_digivolution() {
        let reg = Registry::new(vec![&ARTS_DUAL, &GREEN]);
        let mut engine = Engine::new(arts_bonus_game(0), &reg);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.resume(Answer::Iids(vec![1])), StepResult::Idle);
        let game = engine.committed();
        assert!(game.players[0].hand.is_empty());
        assert!(game.players[0].deck.is_empty());
        assert_eq!(game.players[0].battle[0].stack().len(), 2);
        assert!(game.players[0].trash.is_empty());
        assert!(game.result.is_none());
    }

    #[test]
    fn arts_bonus_real_shinegreymon_can_play_the_tamer_just_drawn() {
        let reg = card_registry();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 10;
        game.players[0].battle.push(inst(1, &["ST24-06"]));
        game.players[0].hand = vec!["ST24-07".into()];
        game.players[0].deck = vec!["ST1-03".into(), "ST24-13".into()];
        game.ensure_next_iid(2);
        let mut engine = Engine::new(game, &reg);
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            legal_actions(engine.game(), &reg)
                .unwrap()
                .contains(&action)
        );
        assert_eq!(engine.act(action), StepResult::AwaitDecision);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(
            engine.resume(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.game().players[0].hand, vec!["ST24-13".to_string()]);
        let decision = engine.decision().unwrap();
        assert_eq!(decision.prompt.source_iid, Some(1));
        assert!(
            matches!(decision.kind.selection_kind(), DecisionKind::ChooseCards { options, .. } if options == &vec!["ST24-13".to_string()])
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        let mut step = engine.answer_choice(Answer::Indices(vec![0]));
        for _ in 0..8 {
            if step != StepResult::AwaitDecision {
                break;
            }
            step = match &engine.decision().unwrap().kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    engine.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => engine.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(step, StepResult::Idle);
        let game = engine.committed();
        assert!(
            game.players[0]
                .battle
                .iter()
                .any(|card| card.top().is_some_and(|top| top == "ST24-13"))
        );
        assert!(game.players[0].hand.is_empty());
        assert_eq!(game.players[0].deck.len(), 1);
        assert!(game.players[0].trash.is_empty());
    }

    #[test]
    fn arts_digivolve_use_emits_option_used() {
        let reg = Registry::new(vec![&ARTS_DUAL, &OPT_LISTENER, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["T-ADUAL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].battle.push(inst(1, &["T-GREEN"])); // the arts-digivolve source
        g.players[0].battle.push(inst(2, &["T-OLIS"])); // the OptionUsed listener
        let mut e = Engine::new(g, &reg);
        // Use the DUAL's Option side; §4-20 then offers an arts-digivolve source.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        // Both green Lv.3s qualify; digivolve onto the NON-listener so the listener's
        // `WhenOptionUsed` box stays on its top and can react.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-GREEN".to_string(), "T-ADUAL".to_string()],
            "the arts digivolve resolved (free stack-on-top)"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "§4-20 overwrote the §9-1-5 trash"
        );
        assert_eq!(
            c.players[0].hand.len(),
            3,
            "Option draw, digivolution bonus, and one OptionUsed listener draw"
        );
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // N4 negative: a ＜Delay＞-style `ActivateMain` on a battle-area Option is NOT a "use"
    // (§4-22 "activating an Option card's effects without using it") — the listener must not
    // react. Wrongly emitting `OptionUsed` from `activate_main` would draw 2 here → fails.
    static FIELD_OPT: CardDef = CardDef {
        number: "T-FOPT",
        name: "Field Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::Main,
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

    #[test]
    fn activate_main_on_battle_option_does_not_emit_option_used() {
        let reg = Registry::new(vec![&FIELD_OPT, &OPT_LISTENER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].battle.push(inst(1, &["T-OLIS"]));
        g.players[0].battle.push(inst(2, &["T-FOPT"])); // placed an earlier turn
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "only the activated [Main]'s own draw — no OptionUsed listener draw"
        );
    }

    // N3: `Op::UseOptionFree` runs the full use core with NO phase/turn gate and NO cost —
    // usable from inside [When Attacking]/counter windows (here: opponent's turn, Breeding
    // phase). Memory must not move; the §9-1-5 trash and the option's [Main] still apply, and
    // the `OptionUsed` trigger is enqueued for the listener.
    #[test]
    fn use_option_free_ignores_phase_turn_and_cost() {
        let reg = Registry::new(vec![&DRAW_OPT, &OPT_LISTENER]);
        let mut g = Game::new();
        g.turn = 1; // NOT the user's turn
        g.phase = Phase::Breeding; // NOT the Main phase
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].hand = vec!["T-DOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].battle.push(inst(1, &["T-OLIS"]));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::UseOptionFree {
                player: 0,
                source: crate::OptionUseSourceData::Hand(0),
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            },
            Some(crate::sim::EffectSource::effect(
                "T-SRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            5,
        )
        .expect("no pause");
        drop(sim);
        assert!(g.pending.iter().all(|pending| pending.generation == 5));
        assert_eq!(g.players[0].trash, vec!["T-DOPT".to_string()], "§9-1-5");
        assert_eq!(
            g.players[0].hand.len(),
            1,
            "the option's own [Main] draw ran"
        );
        assert_eq!(g.memory, 0, "free: no cost paid");
        assert_eq!(
            g.pending.len(),
            1,
            "the OptionUsed trigger is enqueued for the listener"
        );
        assert!(g.pending.iter().all(
            |p| matches!(&p.event, crate::LiveEvent::OptionUsed { player: 0, card, .. } if card == "T-DOPT")
        ));
    }

    // N3 §4-22: "without paying the cost" waives ONLY the cost — with no green field card (and
    // no `color_waiver`) the free use is a fail-closed no-op.
    #[test]
    fn use_option_free_colour_requirement_still_binds() {
        let reg = Registry::new(vec![&DRAW_OPT, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["T-DOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // No green field Digimon/Tamer at all.
        g.ensure_card_ids();
        let snapshot = serde_json::to_string(&g).expect("serialize");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::UseOptionFree {
                player: 0,
                source: crate::OptionUseSourceData::Hand(0),
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            },
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        let after = serde_json::to_string(&g).expect("serialize");
        assert_eq!(snapshot, after, "colour-failing free use changed nothing");
    }

    // N3 (ST22-07 shape): an `UnderTamer` source consumes a card stored BELOW the Tamer's top —
    // the Tamer card itself stays on top, the stored Option is used (its [Main] runs, §9-1-5
    // trash).
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTAMER",
        name: "Green Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    #[test]
    fn use_option_free_under_tamer_consumes_stored_card() {
        let reg = Registry::new(vec![&DRAW_OPT, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // Stack: stored option at index 0 (below), the Tamer face on top.
        g.players[0].battle.push(inst(5, &["T-DOPT", "T-GTAMER"]));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::UseOptionFree {
                player: 0,
                source: crate::OptionUseSourceData::UnderInstance {
                    card: crate::SelectedUnderCardData::test_selected(5, 0),
                },
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            },
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        let tamer = &g.players[0].battle[0];
        assert_eq!(tamer.stack(), vec!["T-GTAMER".to_string()], "the top stays");
        assert_eq!(g.players[0].trash, vec!["T-DOPT".to_string()], "§9-1-5");
        assert_eq!(g.players[0].hand.len(), 1, "the stored option's [Main] ran");
    }

    // ── L1: the ＜Link＞ system ─────────────────────────────────────

    // A [Link] Tamer: condition "your Lv.4+ [Fairy] Digimon", cost 2, link DP +2000,
    // [Link Effect] ＜Blocker＞, [When Linking] draw 1.
    static LINKER: CardDef = CardDef {
        number: "T-LINKER",
        name: "Linkmon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        link: Some(LinkReq {
            min_level: Some(4),
            traits: &["妖精型"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 2000,
        persistent: &[Persistent {
            active_at: ActiveAt::Link,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Keyword(Property::Blocker)]),
        }],
        effects: &[Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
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
    static FAIRY4: CardDef = CardDef {
        number: "T-FAIRY4",
        name: "Fairymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        traits: &[crate::TypeTrait::FAIRY],
        ..CardDef::EMPTY
    };
    static FAIRY3: CardDef = CardDef {
        number: "T-FAIRY3",
        name: "Fairlymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        traits: &[crate::TypeTrait::FAIRY],
        ..CardDef::EMPTY
    };
    static BEAST4: CardDef = CardDef {
        number: "T-BEAST4",
        name: "Beastmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };

    fn link_registry() -> Registry {
        Registry::new(vec![&LINKER, &FAIRY4, &FAIRY3, &BEAST4])
    }

    fn link_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g
    }

    // L1-1: the `LinkReq` condition gates the action — level (Lv.4+) and trait (AND over
    // effective traits) both bind; a qualifying target pays the link cost and the card
    // lands in `links` with the public `LinkAdded` fact. The `[When Linking]` trigger
    // (enqueued by `complete_link`) draws 1.
    #[test]
    fn link_action_validates_condition_and_pays_cost() {
        let reg = link_registry();
        let mut g = link_game();
        g.players[0].hand = vec!["T-LINKER".into()];
        g.players[0].battle.push(inst(1, &["T-FAIRY4"]));
        g.players[0].battle.push(inst(2, &["T-FAIRY3"]));
        g.players[0].battle.push(inst(3, &["T-BEAST4"]));
        // Enumeration: only the Lv.4 [Fairy] target qualifies.
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        let link_to = |target: Iid| Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target,
        };
        assert!(legal.contains(&link_to(1)), "Lv.4 [Fairy] qualifies");
        assert!(!legal.contains(&link_to(2)), "Lv.3 fails the level gate");
        assert!(!legal.contains(&link_to(3)), "[Beast] fails the trait gate");
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(link_to(1)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].links, vec!["T-LINKER".to_string()]);
        assert_eq!(c.memory, 3, "the §10-1-3 link cost was paid");
        assert_eq!(c.players[0].hand.len(), 1, "the [When Linking] draw");
        assert_eq!(c.players[0].deck.len(), 4);
        assert!(e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::LinkAdded { host, card }
                if host.iid == Some(1) && card.card.as_deref() == Some("T-LINKER")
        )));
        // An illegal submission (the level-failing target) is a no-op.
        let snapshot = serde_json::to_string(e.committed()).expect("serialize");
        assert_eq!(e.act(link_to(2)), StepResult::Idle);
        let after = serde_json::to_string(e.committed()).expect("serialize");
        assert_eq!(snapshot, after, "a condition-failing link is a no-op");
    }

    // L1-5 load-bearing filter: a host that ALREADY carries a link card with `[When
    // Linking]` gains a second one: the old Link is discarded before the new copy draws.
    #[test]
    fn when_linking_fires_only_for_just_linked_card_and_trim_runs() {
        let reg = link_registry();
        let mut g = link_game();
        g.players[0].hand = vec!["T-LINKER".into()];
        let mut host = inst(1, &["T-FAIRY4"]);
        host.links.push("T-LINKER".into()); // pre-existing link card, same [When Linking]
        g.players[0].battle.push(host);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "exactly ONE [When Linking] draw — the pre-existing link card must not re-fire"
        );
        assert_eq!(c.players[0].deck.len(), 4);
        // §4-9-5: the only old Link was discarded.
        assert_eq!(c.players[0].battle[0].links.len(), 1);
        assert_eq!(c.players[0].trash, vec!["T-LINKER".to_string()]);
        assert!(
            e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::StackTrashed { card, cards, .. }
                    if card.iid == Some(1) && cards == &vec!["T-LINKER".to_string()]
            )),
            "the trim emits the StackTrashed display fact"
        );
    }

    // §15-14-1: each linked copy owns its allowance, even on the same host.
    static OPT_LINKER: CardDef = CardDef {
        number: "T-OPTLINK",
        name: "Optlinkmon",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Keyword(Property::LinkPlus(1))]
            }),
        }],
        effects: &[Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 1,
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

    #[test]
    fn when_linking_once_per_turn_is_independent_for_each_copy() {
        let reg = Registry::new(vec![&OPT_LINKER, &FAIRY4]);
        let mut g = link_game();
        g.players[0].hand = vec!["T-OPTLINK".into(), "T-OPTLINK".into()];
        g.players[0]
            .battle
            .push(inst(1, &["T-OPTLINK", "T-FAIRY4"]));
        let mut e = Engine::new(g, &reg);
        let act = Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        };
        assert_eq!(e.act(act.clone()), StepResult::Idle);
        assert_eq!(e.act(act), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].links.len(), 2, "both copies linked");
        assert_eq!(c.players[0].hand.len(), 2, "each linked copy draws once");
        assert_eq!(c.players[0].deck.len(), 3);
    }

    // L1-7a: a BATTLE-AREA source — the whole instance leaves the field (§4-7-8: its
    // under-cards and its own link cards are trashed), its TOP card becomes the link card,
    // the cost is paid, and `LinkAdded` is emitted. Linking onto itself is illegal.
    #[test]
    fn link_from_battle_source_moves_top_and_trashes_unders() {
        let reg = link_registry();
        let mut g = link_game();
        g.players[0].battle.push(inst(1, &["T-FAIRY4"]));
        let mut src = inst(2, &["T-UNDER", "T-LINKER"]);
        src.links.push("T-OLDLINK".into());
        g.players[0].battle.push(src);
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(legal.contains(&Action::Link {
            player: 0,
            source: LinkSource::Battle { battle: 2 },
            target: 1,
        }));
        assert!(
            !legal.iter().any(|a| matches!(
                a,
                Action::Link {
                    source: LinkSource::Battle { battle: 2 },
                    target: 2,
                    ..
                }
            )),
            "a battle source can't link onto itself"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Link {
                player: 0,
                source: LinkSource::Battle { battle: 2 },
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].battle.len(), 1, "the source instance left");
        assert_eq!(c.players[0].battle[0].links, vec!["T-LINKER".to_string()]);
        let mut trash = c.players[0].trash.clone();
        trash.sort_by(|a, b| a.number().cmp(b.number()));
        assert_eq!(
            trash,
            vec!["T-OLDLINK".to_string(), "T-UNDER".to_string()],
            "§4-7-8: the source's under-cards + link cards are trashed"
        );
        assert_eq!(c.memory, 3, "the link cost was paid");
        assert_eq!(c.players[0].hand.len(), 1, "the [When Linking] draw");
        assert!(
            e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::LinkAdded { host, .. } if host.iid == Some(1)))
        );
    }

    // L1 serde: a pre-L1 serialized `Action::Link` (`hand_idx` field, bare number) still
    // deserializes (the field alias + untagged `LinkSource::Hand`); the battle source
    // round-trips. Revert the alias/untagged shape and this fails to parse.
    #[test]
    fn old_link_action_hand_idx_still_deserializes() {
        let old = r#"{"Link":{"player":0,"hand_idx":2,"target":5}}"#;
        let a: Action = serde_json::from_str(old).expect("old Link action must load");
        assert_eq!(
            a,
            Action::Link {
                player: 0,
                source: LinkSource::Hand(2),
                target: 5,
            }
        );
        let b = Action::Link {
            player: 1,
            source: LinkSource::Battle { battle: 7 },
            target: 3,
        };
        let s = serde_json::to_string(&b).expect("serialize");
        assert_eq!(serde_json::from_str::<Action>(&s).expect("round trip"), b);
    }

    // L1-6: the `Op::LinkThisCard` marker attaches the used Option IMMEDIATELY — a
    // subsequent op in the SAME box (a ForceAttack battle) reads the post-link board
    // (3000 + 2000 link DP = 5000 beats the 4000 defender). Deferring the attach to the
    // end of the use would lose the battle → this fails. The §9-1-5 trash is suppressed.
    static SELF_LINK: CardDef = CardDef {
        number: "T-SLINK",
        name: "Selflink Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        link: Some(LinkReq {
            min_level: Some(4),
            traits: &["妖精型"],
            name: None,
            cost: 2, // waived by the marker (free link) — only the condition binds

            name_exact: None,
            in_text: None,
        }),
        link_dp: 2000,
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::LinkThisCard {
                        target: ctx.game.test_reference(1),
                    },
                    crate::OpData::ForceAttack {
                        attacker: ctx.game.test_reference(1),
                        end_of_turn: false,
                        suspend: true,
                        digimon_only: false,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    static DEF4000: CardDef = CardDef {
        number: "T-DEF4000",
        name: "Defendermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };

    #[test]
    fn link_this_card_marker_attaches_immediately_for_same_box_ops() {
        let reg = Registry::new(vec![&SELF_LINK, &FAIRY4, &DEF4000]);
        let mut g = link_game();
        g.players[0].hand = vec!["T-SLINK".into()];
        g.players[0].battle.push(inst(1, &["T-FAIRY4"]));
        let mut def = inst(9, &["T-DEF4000"]);
        def.suspended = true; // a legal §11-2-7-1 Digimon target
        g.players[1].battle.push(def);
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // ForceAttack offers [Player, Digimon(9)] — pick the Digimon (index 1), then
        // decline anything else (no block/counter exists here, but stay robust).
        assert_eq!(r, StepResult::AwaitDecision);
        let mut r = e.answer_choice(Answer::Number(1));
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].links,
            vec!["T-SLINK".to_string()],
            "the marker linked the used card"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SLINK".to_string()),
            "the §9-1-5 trash is suppressed"
        );
        assert!(
            c.players[1].battle.is_empty(),
            "5000 (3000 + 2000 link DP) beats 4000 — the link DP was live for the same-box attack"
        );
        assert_eq!(
            c.players[0].battle.len(),
            1,
            "the linked attacker survives the battle"
        );
        assert_eq!(
            c.memory, 4,
            "only the option's use cost — the marker link is free"
        );
    }

    // L1-6: "without paying the cost" never waives the CONDITION — a Lv.3 target fails the
    // marker's `[Link Condition]`, so nothing links and the used Option takes the normal
    // §9-1-5 trash.
    static SELF_LINK_ONLY: CardDef = CardDef {
        number: "T-SLINKO",
        name: "Selflink Only Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        link: Some(LinkReq {
            min_level: Some(4),
            traits: &["妖精型"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 2000,
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::LinkThisCard {
                        target: ctx.game.test_reference(1),
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    #[test]
    fn link_this_card_marker_condition_still_binds() {
        let reg = Registry::new(vec![&SELF_LINK_ONLY, &FAIRY3]);
        let mut g = link_game();
        g.players[0].hand = vec!["T-SLINKO".into()];
        g.players[0].battle.push(inst(1, &["T-FAIRY3"])); // Lv.3: fails min_level 4
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].battle[0].links.is_empty(), "no link happened");
        assert_eq!(
            c.players[0].trash,
            vec!["T-SLINKO".to_string()],
            "the failed marker falls through to the §9-1-5 trash"
        );
    }

    // L1-7b `Op::LinkCard`: an `OwnStack` source removes the right digivolution card
    // (below the top) and links it to the host with the cost discounted (2 − 2 = 0 here);
    // a hand source pays cost − discount floored at 0; the condition is re-validated
    // fail-closed (a Lv.3 host links nothing).
    #[test]
    fn op_link_card_discounts_cost_and_consumes_the_right_source() {
        let reg = link_registry();
        let mut g = link_game();
        // Host: T-LINKER stored as a digivolution card UNDER the Lv.4 [Fairy] top.
        g.players[0].battle.push(inst(1, &["T-LINKER", "T-FAIRY4"]));
        g.players[0].hand = vec!["T-LINKER".into()];
        {
            let mut sim = Sim::new(&mut g, &reg, &[]);
            // OwnStack(0): cost 2 − discount 2 = 0 → no memory move.
            sim.apply_op(
                crate::OpData::LinkCard {
                    host: 1,
                    source: crate::LinkCardSourceData::OwnStack(
                        crate::SelectedUnderCardData::test_selected(1, 0),
                    ),
                    discount: 2,
                },
                Some(crate::sim::EffectSource::effect(
                    "T-SRC",
                    crate::sim::BoxIdx::Effect(0),
                )),
                0,
                0,
            )
            .expect("no pause");
            // Hand(0): cost 2 − discount 5 floors at 0 (§1-3-9).
            sim.apply_op(
                crate::OpData::LinkCard {
                    host: 1,
                    source: crate::LinkCardSourceData::Hand(0),
                    discount: 5,
                },
                Some(crate::sim::EffectSource::effect(
                    "T-SRC",
                    crate::sim::BoxIdx::Effect(0),
                )),
                0,
                0,
            )
            .expect("no pause");
        }
        assert_eq!(g.players[0].battle[0].stack(), vec!["T-FAIRY4".to_string()]);
        assert_eq!(g.players[0].battle[0].links, vec!["T-LINKER".to_string()]);
        assert_eq!(g.players[0].trash, vec!["T-LINKER".to_string()]);
        assert!(g.players[0].hand.is_empty());
        assert_eq!(g.memory, 5, "0-cost links move no memory");
        // A partial discount still pays the remainder: fresh hand copy, discount 1 → pay 1.
        g.players[0].battle[0].links.clear();
        g.players[0].hand = vec!["T-LINKER".into()];
        {
            let mut sim = Sim::new(&mut g, &reg, &[]);
            sim.apply_op(
                crate::OpData::LinkCard {
                    host: 1,
                    source: crate::LinkCardSourceData::Hand(0),
                    discount: 1,
                },
                Some(crate::sim::EffectSource::effect(
                    "T-SRC",
                    crate::sim::BoxIdx::Effect(0),
                )),
                0,
                0,
            )
            .expect("no pause");
        }
        assert_eq!(g.memory, 4, "cost 2 − 1 = 1 paid");
    }

    // M19 (BT24-077/079): `SourceStack` links a card from the ACTING Digimon's
    // digivolution cards to a DIFFERENT one of your Digimon. The card leaves the acting Digimon's
    // stack (not the target's) and lands on the target's links; the §10-1 condition re-validates
    // against the TARGET host. Revert-proof: without the SourceStack arm the peek returns None and
    // nothing moves.
    #[test]
    fn op_link_card_source_stack_links_from_acting_digimon_to_another_host() {
        let reg = link_registry();
        let mut g = link_game();
        // Target host (iid 1): a Lv.4 [Fairy] Digimon — satisfies T-LINKER's [Link Condition].
        g.players[0].battle.push(inst(1, &["T-FAIRY4"]));
        // Acting Digimon (iid 2): carries T-LINKER as a digivolution card UNDER its own top.
        g.players[0].battle.push(inst(2, &["T-LINKER", "T-BEAST4"]));
        {
            let mut sim = Sim::new(&mut g, &reg, &[]);
            sim.apply_op(
                crate::OpData::LinkCard {
                    host: 1,
                    source: crate::LinkCardSourceData::SourceStack {
                        card: crate::SelectedUnderCardData::test_selected(2, 0),
                    },
                    discount: 2,
                },
                Some(crate::sim::EffectSource::effect(
                    "T-BEAST4",
                    crate::sim::BoxIdx::Effect(0),
                )),
                0,
                0,
            )
            .expect("no pause");
        }
        assert_eq!(
            g.players[0].battle[0].links,
            vec!["T-LINKER".to_string()],
            "the card linked onto the DIFFERENT target host"
        );
        assert_eq!(
            g.players[0].battle[1].stack(),
            vec!["T-BEAST4".to_string()],
            "the card left the ACTING Digimon's digivolution stack"
        );
        assert!(
            g.players[0].battle[0].stack() == vec!["T-FAIRY4".to_string()],
            "the target host's own stack is untouched"
        );
    }

    // NEW-1 (EX11-027 Maquinamon): a `Battle` source links a WHOLE battle-area Digimon's
    // TOP card onto a DIFFERENT host — the source instance leaves the field, its top becomes the link
    // card, its under-cards are trashed (§4-7-8). Self-link (source == host) is a no-op. Revert-proof:
    // without the `Battle` arm the peek/consume return None and nothing moves.
    #[test]
    fn op_link_card_battle_source_moves_whole_instance_top_to_another_host() {
        let reg = link_registry();
        let mut g = link_game();
        // Target host (iid 1): a Lv.4 [Fairy] Digimon — satisfies T-LINKER's [Link Condition].
        g.players[0].battle.push(inst(1, &["T-FAIRY4"]));
        // Source Digimon (iid 2): its TOP is T-LINKER, over one digivolution card (T-BEAST4).
        g.players[0].battle.push(inst(2, &["T-BEAST4", "T-LINKER"]));
        {
            let mut sim = Sim::new(&mut g, &reg, &[]);
            // Self-link guard: linking the host into ITSELF is a no-op (host must survive).
            sim.apply_op(
                crate::OpData::LinkCard {
                    host: 1,
                    source: crate::LinkCardSourceData::Battle { iid: 1 },
                    discount: 99,
                },
                Some(crate::sim::EffectSource::effect(
                    "T-SRC",
                    crate::sim::BoxIdx::Effect(0),
                )),
                0,
                0,
            )
            .expect("no pause");
            sim.apply_op(
                crate::OpData::LinkCard {
                    host: 1,
                    source: crate::LinkCardSourceData::Battle { iid: 2 },
                    discount: 99,
                },
                Some(crate::sim::EffectSource::effect(
                    "T-SRC",
                    crate::sim::BoxIdx::Effect(0),
                )),
                0,
                0,
            )
            .expect("no pause");
        }
        assert_eq!(
            g.players[0].battle.len(),
            1,
            "the source instance left the field; only the host remains"
        );
        assert_eq!(
            g.players[0].battle[0].stack(),
            vec!["T-FAIRY4".to_string()],
            "the host (not the source) is the surviving instance"
        );
        assert_eq!(
            g.players[0].battle[0].links,
            vec!["T-LINKER".to_string()],
            "the source's TOP became the host's link card"
        );
        assert!(
            g.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-BEAST4".to_string()),
            "the source's under digivolution card was trashed (§4-7-8)"
        );
        assert_eq!(g.memory, 5, "discount 99 → linked for free, no memory paid");
    }

    // NEW-3 (EX11-027 [Link Effect]): `Op::PlaceLinkCardUnder` moves 1 of the host's link
    // cards to the BOTTOM (index 0) of its digivolution stack — the "place link card as bottom
    // digivolution card" prevent cost. Revert-proof: without the handler the link stays put.
    #[test]
    fn op_place_link_card_under_moves_link_to_stack_bottom() {
        let reg = link_registry();
        let mut g = link_game();
        // Host (iid 1): top T-FAIRY4, one link card T-LINKER.
        let mut host = inst(1, &["T-FAIRY4"]);
        host.links.push("T-LINKER".into());
        g.players[0].battle.push(host);
        {
            let mut sim = Sim::new(&mut g, &reg, &[]);
            sim.apply_op(
                crate::OpData::PlaceLinkCardUnder {
                    iid: 1,
                    picked: false,
                },
                Some(crate::sim::EffectSource::effect(
                    "T-SRC",
                    crate::sim::BoxIdx::Effect(0),
                )),
                0,
                0,
            )
            .expect("no pause (single link → no pick)");
        }
        assert!(
            g.players[0].battle[0].links.is_empty(),
            "the link card left the links"
        );
        assert_eq!(
            g.players[0].battle[0].stack(),
            vec!["T-LINKER".to_string(), "T-FAIRY4".to_string()],
            "the link card was inserted at the BOTTOM (index 0), below the host's top"
        );
    }

    // L1-7b fail-closed: the condition binds (a Lv.3 host), the OwnStack TOP index is not
    // a digivolution card, and an unknown host is a no-op — nothing moves.
    #[test]
    fn op_link_card_invalid_sources_are_noops() {
        let reg = link_registry();
        let mut g = link_game();
        g.players[0].battle.push(inst(1, &["T-LINKER", "T-FAIRY3"])); // Lv.3 top
        g.players[0].hand = vec!["T-LINKER".into()];
        g.ensure_card_ids();
        let snapshot = serde_json::to_string(&g).expect("serialize");
        {
            let mut sim = Sim::new(&mut g, &reg, &[]);
            for op in [
                // condition fails (Lv.3 host)
                crate::OpData::LinkCard {
                    host: 1,
                    source: crate::LinkCardSourceData::Hand(0),
                    discount: 0,
                },
                // the TOP index is not a digivolution card
                crate::OpData::LinkCard {
                    host: 1,
                    source: crate::LinkCardSourceData::OwnStack(
                        crate::SelectedUnderCardData::test_selected(1, 1),
                    ),
                    discount: 0,
                },
                // unknown host
                crate::OpData::LinkCard {
                    host: 99,
                    source: crate::LinkCardSourceData::Hand(0),
                    discount: 0,
                },
            ] {
                sim.apply_op(op, None, 0, 0).expect("no pause");
            }
        }
        let after = serde_json::to_string(&g).expect("serialize");
        assert_eq!(snapshot, after, "invalid LinkCard sources changed nothing");
    }

    // N3 no-panic: out-of-range hand index, the Tamer TOP index (not a stored card), an
    // unknown tamer iid, an out-of-range player — all fail-closed no-ops.
    #[test]
    fn use_option_free_invalid_sources_are_noops() {
        let reg = Registry::new(vec![&DRAW_OPT, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].hand = vec!["T-DOPT".into()];
        g.players[0].battle.push(inst(5, &["T-DOPT", "T-GTAMER"]));
        g.ensure_card_ids();
        let snapshot = serde_json::to_string(&g).expect("serialize");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        for op in [
            crate::OpData::UseOptionFree {
                player: 0,
                source: crate::OptionUseSourceData::Hand(9),
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            },
            crate::OpData::UseOptionFree {
                player: 0,
                // index 1 IS the top (the Tamer itself) — not a stored card → no-op.
                source: crate::OptionUseSourceData::UnderInstance {
                    card: crate::SelectedUnderCardData::test_selected(5, 1),
                },
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            },
            crate::OpData::UseOptionFree {
                player: 0,
                source: crate::OptionUseSourceData::UnderInstance {
                    card: crate::SelectedUnderCardData::test_selected(99, 0),
                },
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            },
            crate::OpData::UseOptionFree {
                player: 9,
                source: crate::OptionUseSourceData::Hand(0),
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            },
        ] {
            sim.apply_op(op, None, 0, 0).expect("no pause");
        }
        drop(sim);
        let after = serde_json::to_string(&g).expect("serialize");
        assert_eq!(snapshot, after, "invalid free-use sources changed nothing");
    }

    // ── A4: `Op::UseOptionFree.discount` — a DISCOUNTED (not waived) use ──

    // A4: `discount: Some(n)` pays the printed play cost − n after the source is consumed —
    // NOT 0, NOT the full cost. The [Main] and the §9-1-5 trash behave like any use. Revert
    // the discount payment in `use_option_free` (always free) → the memory assertion fails.
    #[test]
    fn use_option_free_discount_pays_reduced_cost() {
        let reg = Registry::new(vec![&DRAW_OPT, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["T-DOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].battle.push(inst(1, &["T-GREEN"])); // §4-22 green requirement
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::UseOptionFree {
                player: 0,
                source: crate::OptionUseSourceData::Hand(0),
                payment: Payment::PrintedCost { discount: 1 },
                used_to_security: false,
                waive_color: false,
            },
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(g.players[0].trash, vec!["T-DOPT".to_string()], "§9-1-5");
        assert_eq!(g.players[0].hand.len(), 1, "the option's own [Main] draw");
        assert_eq!(g.memory, 10 - 1, "paid printed 2 − discount 1 = 1");
    }

    // A4 §1-3-9: a discount exceeding the cost pays 0 — and `None` keeps the original free
    // behaviour (both leave memory untouched).
    #[test]
    fn use_option_free_discount_floors_at_zero_and_none_is_free() {
        for payment in [
            Payment::PrintedCost { discount: 99 },
            Payment::WithoutPaying,
        ] {
            let reg = Registry::new(vec![&DRAW_OPT, &GREEN]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.memory = 10;
            g.players[0].hand = vec!["T-DOPT".into()];
            g.players[0].deck = vec!["T-FILL".into(); 3];
            g.players[0].battle.push(inst(1, &["T-GREEN"]));
            let mut sim = Sim::new(&mut g, &reg, &[]);
            sim.apply_op(
                crate::OpData::UseOptionFree {
                    player: 0,
                    source: crate::OptionUseSourceData::Hand(0),
                    payment,
                    used_to_security: false,
                    waive_color: false,
                },
                None,
                0,
                0,
            )
            .expect("no pause");
            drop(sim);
            assert_eq!(g.players[0].trash, vec!["T-DOPT".to_string()]);
            assert_eq!(g.memory, 10, "nothing paid ({payment:?})");
        }
    }

    // A4: a DUAL card used with a discount pays its Option-side `use_cost` − n (the
    // `option_use_cost` derivation), NOT its Digimon-side play cost. ARTS_DUAL: play 5 /
    // use 1 — a discount of 1 pays 0, proving the use-cost (not play-cost) base. The
    // arts-digivolve offer is declined (Iids([])) so only the use itself is measured.
    #[test]
    fn use_option_free_discount_dual_pays_use_cost_base() {
        let reg = Registry::new(vec![&ARTS_DUAL, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["T-ADUAL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].battle.push(inst(1, &["T-GREEN"]));
        // Decline the §4-20 arts-digivolve offer so the card lands in the trash.
        let answers = [Answer::Iids(vec![])];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        sim.apply_op(
            crate::OpData::UseOptionFree {
                player: 0,
                source: crate::OptionUseSourceData::Hand(0),
                payment: Payment::PrintedCost { discount: 1 },
                used_to_security: false,
                waive_color: false,
            },
            None,
            0,
            0,
        )
        .expect("answer supplied");
        drop(sim);
        assert_eq!(g.players[0].trash, vec!["T-ADUAL".to_string()]);
        assert_eq!(
            g.memory, 10,
            "paid use_cost 1 − discount 1 = 0 (not play 5 − 1)"
        );
    }

    // A4 §4-22: the discount waives no colour requirement — with no green field card the
    // discounted use is the same fail-closed no-op as the free one (nothing paid, nothing
    // consumed).
    #[test]
    fn use_option_free_discount_colour_still_binds() {
        let reg = Registry::new(vec![&DRAW_OPT, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["T-DOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // No green field Digimon/Tamer at all.
        g.ensure_card_ids();
        let snapshot = serde_json::to_string(&g).expect("serialize");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::UseOptionFree {
                player: 0,
                source: crate::OptionUseSourceData::Hand(0),
                payment: Payment::PrintedCost { discount: 1 },
                used_to_security: false,
                waive_color: false,
            },
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        let after = serde_json::to_string(&g).expect("serialize");
        assert_eq!(
            snapshot, after,
            "colour-failing discounted use changed nothing"
        );
    }

    // §4-19-1 regression: a link card leaving from under a card to the trash must fire the
    // ＜Overflow＞ choke — `TrashLinkAt` / `TrashLinks` pushed straight to the trash, skipping
    // `trash_or_remove_stack` (unlike every stack-teardown site, which routes links through it).
    // No printed Overflow ACE carries a link line today, but battle→link effects exist
    // (BT25-075 / EX11-027/033/073), so an ACE can reach `links` and the miss would be silent.
    static LINK_ACE: CardDef = CardDef {
        number: "T-LACE",
        name: "Linkacemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        properties: &[Property::Overflow(4)],
        ..CardDef::EMPTY
    };
    static LINK_HOST: CardDef = CardDef {
        number: "T-LHOST",
        name: "Linkhostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };

    fn linked_board(links: &[&str]) -> Game {
        let mut g = Game::new();
        g.players[0].battle.push(Instance {
            iid: 1,
            stack: vec!["T-LHOST".into()],
            links: links
                .iter()
                .map(|c| c.to_string())
                .map(Into::into)
                .collect(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        });
        g
    }

    // ===== round 3: the report a card file actually reads =====

    // An Option card that has been made a LINK card. Playing it "as a Digimon" can never happen
    // (§7-1: only a Digimon card enters the field that way, owner ruling ㉞), so the op must say so.
    static OPT_LINK: CardDef = CardDef {
        number: "T-OPTLK",
        name: "Optionlinkmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // The Digimon twin — the same op on this one really plays, so the fixture is not vacuous.
    static DGM_LINK: CardDef = CardDef {
        number: "T-DGMLK",
        name: "Digimonlinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // A Tamer made a link card. §7-1 keeps it off the field by its card type — the reason must
    // survive a Tamer play lock being live at the same time (BT20-020, Q6245).
    static TMR_LINK: CardDef = CardDef {
        number: "T-TMRLK",
        name: "Tamerlinkmon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // §4-6-2: a DUAL card prints "Can't play to the field". The engine models it as a Digimon
    // card, so only `cant_be_played_to_the_field` separates it from `DGM_LINK`.
    static DUAL_LINK: CardDef = CardDef {
        number: "T-DUALLK",
        name: "Duallinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        dual: Some(DualSide {
            name: "Test Option",
            colors: &[Color::Purple],
            use_cost: CardNumber::new(3),
            option_effect: &[],
        }),
        ..CardDef::EMPTY
    };

    // A `[Main]` two-step: play this Digimon's link card in step 1, then read the
    // REPORT — gaining 1 memory only when the play did NOT take effect. That gain is the whole
    // observable: it is `applied.took_effect(0)`, and nothing else in the batch can produce it.
    static TWO_STEP: CardDef = CardDef {
        number: "T-2STEP",
        name: "Twostepmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::PlayLinkCardAsDigimon {
                            host: me.clone(),
                            link_index: 0,
                        }],
                        move |ctx, applied| {
                            Ok(if applied.took_effect(0) {
                                crate::OutcomeData::Nothing
                            } else {
                                crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                                    player: ctx.controller,
                                    delta: 1,
                                }])
                            })
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn two_step_board(link: &str) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["T-2STEP".into()]).with_links(vec![link.into()]));
        g
    }

    /// The continuation reads the operation report. Playing an Option link card
    /// as a Digimon must return `Failed` so the follow-up does not gain memory.
    #[test]
    fn an_option_link_card_reports_failed_to_the_continuation_not_just_a_refusal() {
        let reg = Registry::new(vec![&TWO_STEP, &OPT_LINK, &DGM_LINK]);
        let mut e = Engine::new(two_step_board("T-OPTLK"), &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(r, StepResult::Idle, "the effect is fully determined");
        let c = e.committed();
        assert_eq!(
            c.memory, 1,
            "the continuation saw `!took_effect(0)` — the Option link card was not played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OPTLK")),
            "and it really did not enter the battle area"
        );
    }

    /// The negative control for the test above: the same op on a DIGIMON link card takes effect,
    /// so the continuation sees `took_effect(0)` and adds nothing. Without this, a handler that
    /// answered `Failed` for everything would pass.
    #[test]
    fn a_digimon_link_card_reports_took_so_the_continuation_adds_nothing() {
        let reg = Registry::new(vec![&TWO_STEP, &OPT_LINK, &DGM_LINK]);
        let mut e = Engine::new(two_step_board("T-DGMLK"), &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(r, StepResult::Idle, "the effect is fully determined");
        let c = e.committed();
        assert_eq!(c.memory, 0, "the play took effect, so no memory was gained");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DGMLK")),
            "the Digimon link card entered the battle area"
        );
    }

    /// §15-1-3: a prohibition beats a permission. With a play lock live (BT14-017, Q2380 — an
    /// effect-play of a Digimon at or under the named DP is barred), the op stops BEFORE the link
    /// card leaves the pile: it is still a link card, nothing entered the battle area, the
    /// continuation reads `Failed`, and the handler says why.
    ///
    /// Revert proof: delete the `barred` peek in `op_play_link_card_as_digimon` → red (the locked
    /// card is played and the memory gain is gone).
    #[test]
    fn a_play_lock_leaves_the_link_card_linked() {
        let reg = Registry::new(vec![&TWO_STEP, &OPT_LINK, &DGM_LINK]);
        let mut g = two_step_board("T-DGMLK");
        g.cant_play_digimon_under_dp_by_effect = Some((0, 3000)); // T-DGMLK is DP 2000
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 1,
            "the continuation saw `!took_effect(0)` — the locked link card was not played"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| crate::card_numbers(&i.links)),
            Some(vec!["T-DGMLK".into()]),
            "the barred card is still a link card"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DGMLK")),
            "nothing entered the battle area"
        );

        // The other half of the channel: the player is told what stopped it.
        let mut g = two_step_board("T-DGMLK");
        g.cant_play_digimon_under_dp_by_effect = Some((0, 3000));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::PlayLinkCardAsDigimon {
                host: 1,
                link_index: 0,
            },
            None,
            0,
            0,
        )
        .expect("no pause");
        assert!(
            sim.refusals
                .contains(&Refusal::new(None, FailReason::PlayerLocked)),
            "the lock is recorded: {:?}",
            sim.refusals
        );
    }

    /// §7-1: WHAT THE CARD IS is asked before WHAT THE PLAYER MAY DO. A Tamer link card is not a
    /// Digimon card, so the op refuses it for its card type even while the BT20-020 Tamer play
    /// lock (Q6245) is live — a `PlayerLocked` there would name the wrong reason, and lifting the
    /// lock would not make the play legal. The card stays linked either way.
    ///
    /// Revert proof: move the `playable` read back below the `barred` peek → red
    /// (`NotEligible` becomes `PlayerLocked`).
    #[test]
    fn a_tamer_link_card_is_refused_for_its_card_type_not_for_the_tamer_lock() {
        let reg = Registry::new(vec![&TWO_STEP, &TMR_LINK]);
        let mut g = two_step_board("T-TMRLK");
        g.cant_play_tamer_by_effect = Some(0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 1,
            "the continuation saw `!took_effect(0)` — the Tamer link card was not played"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| crate::card_numbers(&i.links)),
            Some(vec!["T-TMRLK".into()]),
            "the refused card is still a link card"
        );

        let mut g = two_step_board("T-TMRLK");
        g.cant_play_tamer_by_effect = Some(0);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::PlayLinkCardAsDigimon {
                host: 1,
                link_index: 0,
            },
            None,
            0,
            0,
        )
        .expect("no pause");
        assert!(
            sim.refusals
                .contains(&Refusal::new(Some(1), FailReason::NotEligible)),
            "the card type is the reason: {:?}",
            sim.refusals
        );
        assert!(
            !sim.refusals
                .iter()
                .any(|r| r.reason == FailReason::PlayerLocked),
            "the Tamer lock is not what stopped it: {:?}",
            sim.refusals
        );
    }

    /// §4-6-2: a DUAL card can't be played to the field at all, and that refusal is the printed
    /// card's own — `NotEligible`, with no lock anywhere on the board.
    ///
    /// Revert proof: drop `&& !d.cant_be_played_to_the_field()` from the `playable` read → red;
    /// the §4-6-2 branch of the lock gate then answers, and the refusal reads `PlayerLocked`.
    #[test]
    fn a_dual_link_card_is_never_played_to_the_field() {
        let reg = Registry::new(vec![&TWO_STEP, &DUAL_LINK]);
        let mut e = Engine::new(two_step_board("T-DUALLK"), &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 1,
            "the continuation saw `!took_effect(0)` — the DUAL link card was not played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DUALLK")),
            "nothing entered the battle area"
        );

        let mut g = two_step_board("T-DUALLK");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::PlayLinkCardAsDigimon {
                host: 1,
                link_index: 0,
            },
            None,
            0,
            0,
        )
        .expect("no pause");
        assert!(
            sim.refusals
                .contains(&Refusal::new(Some(1), FailReason::NotEligible)),
            "the printed card refuses the play: {:?}",
            sim.refusals
        );
    }

    fn memory_changed(events: &[ClientEvent]) -> Vec<i32> {
        events
            .iter()
            .filter_map(|e| match e {
                ClientEvent::MemoryChanged { to } => Some(*to),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn trash_link_at_fires_overflow_choke() {
        let reg = Registry::new(vec![&LINK_ACE, &LINK_HOST]);
        let mut g = linked_board(&["T-LACE"]);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(crate::OpData::TrashLinkAt { iid: 1, index: 0 }, None, 0, 0)
            .expect("no pause");
        let mem = memory_changed(&sim.take_events());
        drop(sim);
        assert!(
            g.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-LACE".to_string())
        );
        assert_eq!(
            g.memory, -4,
            "the link ACE's ＜Overflow (-4)＞ fired once (p0-signed)"
        );
        assert_eq!(mem, vec![-4], "exactly ONE MemoryChanged");
    }

    #[test]
    fn trash_links_oldest_first_fires_overflow_choke() {
        let reg = Registry::new(vec![&LINK_ACE, &LINK_HOST]);
        let mut g = linked_board(&["T-LACE"]);
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::TrashLinks {
                iid: 1,
                amount: LinkTrashAmount::Exact(1),
                picked: false,
            },
            None,
            0,
            0,
        )
        .expect("no pause");
        let mem = memory_changed(&sim.take_events());
        drop(sim);
        assert!(
            g.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-LACE".to_string())
        );
        assert_eq!(
            g.memory, -4,
            "the link ACE's ＜Overflow (-4)＞ fired once (p0-signed)"
        );
        assert_eq!(mem, vec![-4], "exactly ONE MemoryChanged");
    }

    #[test]
    fn trash_links_picked_fires_overflow_choke() {
        let reg = Registry::new(vec![&LINK_ACE, &LINK_HOST]);
        // TWO links so `picked` actually asks — the pre-canned answer picks the ACE (index 0).
        let mut g = linked_board(&["T-LACE", "T-LHOST"]);
        let answers = [Answer::Indices(vec![0])];
        let mut sim = Sim::new(&mut g, &reg, &answers);
        sim.apply_op(
            crate::OpData::TrashLinks {
                iid: 1,
                amount: LinkTrashAmount::Exact(1),
                picked: true,
            },
            None,
            0,
            0,
        )
        .expect("the pick is pre-answered");
        let mem = memory_changed(&sim.take_events());
        drop(sim);
        assert!(
            g.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-LACE".to_string())
        );
        assert_eq!(
            g.memory, -4,
            "the link ACE's ＜Overflow (-4)＞ fired once (p0-signed)"
        );
        assert_eq!(mem, vec![-4], "exactly ONE MemoryChanged");
    }
}

#[cfg(test)]
mod information_tests {
    use super::*;

    /// Synthetic landing seam, not a real-card effect sequence.
    #[test]
    fn used_public_option_retains_receipt_without_covering_duplicate() {
        let registry = crate::card_registry();
        for redirect in [false, true] {
            let mut game = Game::new();
            game.players[0].security = vec![SecCard::down("ST1-16".into())];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let mut placement = OptionPlacement::default();
            if !redirect {
                placement.placed = sim
                    .place_used_option_now(
                        0,
                        &"ST1-16".into(),
                        Zone::Hand,
                        crate::OpData::PlaceThisCardFaceDownOnSecurity,
                        0,
                    )
                    .unwrap()
                    .took();
            }
            sim.land_used_option(
                0,
                &"ST1-16".into(),
                &placement,
                redirect,
                OptionUseFacts::new(CardNumber::new(8)),
                0,
            )
            .unwrap();
            sim.decisions.cover(0, &[11]);
            sim.decisions.cover(1, &[21]);
            assert!(sim.op_flip_security_face_up(0, 1).unwrap());
            assert!(sim.decisions.covers(DecisionScope::pending(0, 11), 0));
            assert!(sim.decisions.covers(DecisionScope::pending(1, 21), 1));
            assert!(sim.op_flip_security_face_up(0, 0).unwrap());
            assert!(!sim.decisions.covers(DecisionScope::pending(0, 11), 0));
            assert!(!sim.decisions.covers(DecisionScope::pending(1, 21), 1));
        }
    }
}

#[cfg(test)]
mod link_payment_tests {
    use super::*;

    const HOST_DEF: CardDef = CardDef {
        number: "T-LP-HOST",
        name: "PaymentHost",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = HOST_DEF;
    static LINK: CardDef = CardDef {
        number: "T-LP-LINK",
        name: "PaymentLink",
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: Some("PaymentHost"),
            cost: 4,
            name_exact: None,
            in_text: None,
        }),
        effects: &[Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: 0,
                        n: 1,
                    }]))
                },
            },
        )],
        ..HOST_DEF
    };
    static EXPENSIVE: CardDef = CardDef {
        number: "T-LP-EXPENSIVE",
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 101,
            name_exact: None,
            in_text: None,
        }),
        ..HOST_DEF
    };
    static TAMER: CardDef = CardDef {
        number: "T-LP-TAMER",
        card_type: CardType::Tamer,
        ..HOST_DEF
    };
    static REDUCER: CardDef = CardDef {
        number: "T-LP-REDUCER",
        effects: &[Effect::new(
            When::WouldLink,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::Draw { player: 0, n: 1 }],
                        replace: crate::ReplaceData::ReduceLinkCost(1),
                    }))
                },
            },
        )],
        ..HOST_DEF
    };
    static VANISH: CardDef = CardDef {
        number: "T-LP-VANISH",
        effects: &[Effect::new(
            When::WouldLink,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(5),
                        }],
                        replace: crate::ReplaceData::ReduceLinkCost(1),
                    }))
                },
            },
        )],
        ..HOST_DEF
    };
    static SHIFT: CardDef = CardDef {
        number: "T-LP-SHIFT",
        effects: &[Effect::new(
            When::WouldLink,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(1),
                        }],
                        replace: crate::ReplaceData::ReduceLinkCost(1),
                    }))
                },
            },
        )],
        ..HOST_DEF
    };

    static LINKER: CardDef = CardDef {
        number: "T-LP-LINKER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![ctx.test_expose_op(op(
                            crate::LinkCardSourceData::Trash(0),
                            Payment::WithoutPaying,
                        ))],
                        |_, applied| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: 0,
                                    delta: if applied.took_effect(0) { 1 } else { 2 },
                                },
                            ]))
                        },
                    ))
                },
            },
        )],
        ..HOST_DEF
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &HOST, &LINK, &EXPENSIVE, &TAMER, &REDUCER, &VANISH, &SHIFT, &LINKER,
        ])
    }

    fn board(host: &str, breeding: bool) -> Game {
        let mut game = Game::new();
        game.memory = 10;
        game.phase = Phase::Main;
        game.next_iid = 20;
        let inst = Instance::new(5, vec![host.into()]);
        if breeding {
            game.players[0].breeding.push(inst);
        } else {
            game.players[0].battle.push(inst);
        }
        game
    }

    fn op(source: LinkCardSource, payment: Payment) -> Op {
        crate::OpData::LinkCardWithPayment {
            host: 5,
            source,
            payment,
        }
    }

    #[test]
    fn shared_link_payment_consumes_each_real_source_once_in_both_host_areas() {
        let reg = registry();
        for breeding in [false, true] {
            for source in [
                crate::LinkCardSourceData::Hand(0),
                crate::LinkCardSourceData::Trash(0),
                crate::LinkCardSourceData::OwnStack(crate::SelectedUnderCardData::test_selected(
                    5, 0,
                )),
                crate::LinkCardSourceData::SourceStack {
                    card: crate::SelectedUnderCardData::test_selected(1, 0),
                },
                crate::LinkCardSourceData::Battle { iid: 1 },
            ] {
                let mut game = board("T-LP-HOST", breeding);
                match source {
                    crate::LinkCardSourceData::Hand(_) => {
                        game.players[0].hand.push("T-LP-LINK".into())
                    }
                    crate::LinkCardSourceData::Trash(_) => {
                        game.players[0].trash.push("T-LP-LINK".into())
                    }
                    crate::LinkCardSourceData::OwnStack(_) => {
                        let inst = if breeding {
                            &mut game.players[0].breeding[0]
                        } else {
                            &mut game.players[0].battle[0]
                        };
                        inst.stack_mut().insert(0, "T-LP-LINK".into());
                    }
                    crate::LinkCardSourceData::SourceStack { .. } => game.players[0].battle.push(
                        Instance::new(1, vec!["T-LP-LINK".into(), "T-LP-HOST".into()]),
                    ),
                    crate::LinkCardSourceData::Battle { .. } => game.players[0].battle.push(
                        Instance::new(1, vec!["T-LP-HOST".into(), "T-LP-LINK".into()])
                            .with_links(vec!["T-LP-HOST".into()]),
                    ),
                }
                let mut sim = Sim::new(&mut game, &reg, &[]);
                assert!(
                    sim.apply_op(op(source, Payment::WithoutPaying), None, 0, 0)
                        .unwrap()
                        .took()
                );
                let side = &sim.game.players[0];
                let instances = side.battle.iter().chain(side.breeding.iter());
                let host = instances.clone().find(|i| i.iid == 5).unwrap();
                assert_eq!(host.links, vec!["T-LP-LINK".to_string()]);
                let remaining = side
                    .hand
                    .iter()
                    .chain(side.trash.iter())
                    .map(CardInstance::number)
                    .chain(
                        instances
                            .flat_map(|i| i.stack().into_iter())
                            .collect::<Vec<_>>()
                            .iter(),
                    )
                    .filter(|c| c.as_str() == "T-LP-LINK")
                    .count();
                assert_eq!(remaining, 0, "source {source:?}, breeding {breeding}");
                assert_eq!(
                    sim.game.pending.len(),
                    usize::from(!breeding),
                    "breeding does not trigger When Linking"
                );
                assert_eq!(sim.game.memory, 10);
                if matches!(source, crate::LinkCardSourceData::Battle { .. }) {
                    assert_eq!(sim.game.players[0].trash, vec!["T-LP-HOST".to_string(); 2]);
                }
                assert_eq!(
                    sim.events
                        .iter()
                        .filter(|e| matches!(e, ClientEvent::LinkAdded { .. }))
                        .count(),
                    1
                );
            }
        }
    }

    #[test]
    fn shared_link_payment_free_discount_and_specified_keep_would_independent() {
        let reg = registry();
        for (payment, memory) in [
            (Payment::WithoutPaying, 10),
            (Payment::PrintedCost { discount: 2 }, 9),
            (Payment::Specified(6), 5),
        ] {
            let mut game = board("T-LP-REDUCER", false);
            game.players[0].trash = vec!["T-LP-LINK".into(); 2];
            game.players[0].deck.push("T-LP-HOST".into());
            let mut sim = Sim::new(&mut game, &reg, &[]);
            assert!(
                sim.apply_op(op(crate::LinkCardSourceData::Trash(0), payment), None, 0, 0)
                    .unwrap()
                    .took()
            );
            assert_eq!(sim.game.memory, memory);
            assert_eq!(
                sim.game.players[0].hand,
                vec!["T-LP-HOST".to_string()],
                "Would cost ran even for free"
            );
            assert_eq!(sim.game.players[0].trash, vec!["T-LP-LINK".to_string()]);
            if payment == Payment::WithoutPaying {
                assert!(
                    !sim.events
                        .iter()
                        .any(|e| matches!(e, ClientEvent::MemoryChanged { .. }))
                );
            }
        }
    }

    #[test]
    fn shared_link_payment_legacy_99_remains_a_discount_not_free() {
        let reg = registry();
        for legacy in [false, true] {
            let mut game = board("T-LP-HOST", false);
            game.players[0].hand.push("T-LP-EXPENSIVE".into());
            let mut sim = Sim::new(&mut game, &reg, &[]);
            let operation = if legacy {
                crate::OpData::LinkCard {
                    host: 5,
                    source: crate::LinkCardSourceData::Hand(0),
                    discount: 99,
                }
            } else {
                op(crate::LinkCardSourceData::Hand(0), Payment::WithoutPaying)
            };
            assert!(sim.apply_op(operation, None, 0, 0).unwrap().took());
            assert_eq!(sim.game.memory, if legacy { 8 } else { 10 });
        }
    }

    #[test]
    fn shared_link_payment_invalid_sources_and_hosts_do_not_consume_or_pay() {
        let reg = registry();
        for (host, source) in [
            ("T-LP-TAMER", crate::LinkCardSourceData::Hand(0)),
            ("T-LP-LINK", crate::LinkCardSourceData::Hand(0)),
            ("T-LP-HOST", crate::LinkCardSourceData::Hand(2)),
            ("T-LP-HOST", crate::LinkCardSourceData::Trash(0)),
            (
                "T-LP-HOST",
                crate::LinkCardSourceData::OwnStack(crate::SelectedUnderCardData::test_selected(
                    5, 0,
                )),
            ),
            (
                "T-LP-HOST",
                crate::LinkCardSourceData::SourceStack {
                    card: crate::SelectedUnderCardData::test_selected(9, 0),
                },
            ),
            ("T-LP-HOST", crate::LinkCardSourceData::Battle { iid: 5 }),
            ("T-LP-HOST", crate::LinkCardSourceData::Battle { iid: 9 }),
            ("T-LP-HOST", crate::LinkCardSourceData::Battle { iid: 1 }),
        ] {
            for breeding in [false, true] {
                let mut game = board(host, breeding);
                game.players[0].hand.push("T-LP-LINK".into());
                game.players[0]
                    .battle
                    .push(Instance::new(1, vec!["T-LP-TAMER".into()]));
                game.players[1].battle.push(Instance::new(
                    9,
                    vec!["T-LP-LINK".into(), "T-LP-HOST".into()],
                ));
                game.ensure_card_ids();
                let before = serde_json::to_value(&game).unwrap();
                let mut sim = Sim::new(&mut game, &reg, &[]);
                assert!(
                    !sim.apply_op(op(source, Payment::FULL), None, 0, 0)
                        .unwrap()
                        .took()
                );
                assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
                assert!(
                    !sim.events
                        .iter()
                        .any(|e| matches!(e, ClientEvent::LinkAdded { .. }))
                );
            }
        }
        let mut game = Game::new();
        game.players[0].hand.push("T-LP-LINK".into());
        let mut sim = Sim::new(&mut game, &reg, &[]);
        assert!(
            !sim.apply_op(
                op(crate::LinkCardSourceData::Hand(0), Payment::WithoutPaying),
                None,
                0,
                0
            )
            .unwrap()
            .took()
        );
        assert_eq!(sim.game.players[0].hand.len(), 1);
    }

    #[test]
    fn shared_link_payment_requires_the_full_amount_and_preserves_unpaid_sources() {
        let reg = registry();
        for payer in [0, 1] {
            for source in [
                crate::LinkCardSourceData::Hand(0),
                crate::LinkCardSourceData::Trash(0),
                crate::LinkCardSourceData::OwnStack(crate::SelectedUnderCardData::test_selected(
                    5, 0,
                )),
                crate::LinkCardSourceData::SourceStack {
                    card: crate::SelectedUnderCardData::test_selected(1, 0),
                },
                crate::LinkCardSourceData::Battle { iid: 1 },
            ] {
                for (payment, takes) in [
                    (Payment::FULL, false),
                    (Payment::Specified(3), false),
                    (Payment::PrintedCost { discount: 2 }, true),
                    (Payment::WithoutPaying, true),
                ] {
                    let mut game = board("T-LP-HOST", false);
                    match source {
                        crate::LinkCardSourceData::Hand(_) => {
                            game.players[0].hand.push("T-LP-LINK".into())
                        }
                        crate::LinkCardSourceData::Trash(_) => {
                            game.players[0].trash.push("T-LP-LINK".into())
                        }
                        crate::LinkCardSourceData::OwnStack(_) => game.players[0].battle[0]
                            .stack_mut()
                            .insert(0, "T-LP-LINK".into()),
                        crate::LinkCardSourceData::SourceStack { .. } => {
                            game.players[0].battle.push(Instance::new(
                                1,
                                vec!["T-LP-LINK".into(), "T-LP-HOST".into()],
                            ))
                        }
                        crate::LinkCardSourceData::Battle { .. } => game.players[0].battle.push(
                            Instance::new(1, vec!["T-LP-HOST".into(), "T-LP-LINK".into()])
                                .with_links(vec!["T-LP-HOST".into()]),
                        ),
                    }
                    if payer == 1 {
                        game.players.swap(0, 1);
                    }
                    game.memory = if payer == 0 { -8 } else { 8 };
                    game.ensure_card_ids();
                    let before = serde_json::to_value(&game).unwrap();
                    let mut sim = Sim::new(&mut game, &reg, &[]);
                    assert_eq!(
                        sim.apply_op(op(source, payment), None, payer, 0)
                            .unwrap()
                            .took(),
                        takes
                    );
                    if !takes {
                        assert_eq!(
                            serde_json::to_value(&*sim.game).unwrap(),
                            before,
                            "{payer} {source:?} {payment:?}"
                        );
                        assert!(!sim.events.iter().any(|e| matches!(
                            e,
                            ClientEvent::MemoryChanged { .. } | ClientEvent::LinkAdded { .. }
                        )));
                    } else {
                        let expected = if payment == Payment::WithoutPaying {
                            8
                        } else {
                            10
                        };
                        assert_eq!(
                            sim.game.memory,
                            if payer == 0 { -expected } else { expected }
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn shared_link_payment_prices_after_would_and_excludes_unpayable_actions() {
        let reg = registry();
        for (memory, takes) in [(-7, true), (-8, false)] {
            let mut game = board("T-LP-REDUCER", false);
            game.memory = memory;
            game.players[0].trash.push("T-LP-LINK".into());
            game.players[0].deck.push("T-LP-HOST".into());
            let mut sim = Sim::new(&mut game, &reg, &[]);
            assert_eq!(
                sim.apply_op(
                    op(crate::LinkCardSourceData::Trash(0), Payment::FULL),
                    None,
                    0,
                    0
                )
                .unwrap()
                .took(),
                takes
            );
            assert_eq!(sim.game.memory, if takes { -10 } else { -8 });
            assert_eq!(
                sim.game.players[0].hand,
                vec!["T-LP-HOST".to_string()],
                "Would happened once"
            );
            assert_eq!(sim.game.players[0].trash.len(), usize::from(!takes));
        }
        for source in [LinkSource::Hand(0), LinkSource::Battle { battle: 1 }] {
            let mut game = board("T-LP-HOST", false);
            match source {
                LinkSource::Hand(_) => game.players[0].hand.push("T-LP-EXPENSIVE".into()),
                LinkSource::Battle { .. } => game.players[0]
                    .battle
                    .push(Instance::new(1, vec!["T-LP-EXPENSIVE".into()])),
            }
            let action = Action::Link {
                player: 0,
                source,
                target: 5,
            };
            assert!(
                !crate::legal_actions(&game, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            game.ensure_card_ids();
            let before = serde_json::to_value(&game).unwrap();
            let mut sim = Sim::new(&mut game, &reg, &[]);
            sim.link(0, source, 5).unwrap();
            assert_eq!(serde_json::to_value(&*sim.game).unwrap(), before);
        }
    }

    #[test]
    fn shared_link_payment_engine_continuation_sees_actual_attachment_after_would() {
        let reg = registry();
        for (host, expected_memory) in [("T-LP-SHIFT", 6), ("T-LP-VANISH", 7)] {
            let mut game = board(host, false);
            game.memory = 5;
            game.players[0]
                .battle
                .insert(0, Instance::new(1, vec!["T-LP-HOST".into()]));
            game.players[0]
                .battle
                .push(Instance::new(10, vec!["T-LP-LINKER".into()]));
            game.players[0].trash.push("T-LP-LINK".into());
            let mut engine = Engine::new(game, &reg);
            assert_eq!(
                engine.act(Action::ActivateMain { iid: 10 }),
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, expected_memory);
            assert_eq!(
                engine
                    .events()
                    .iter()
                    .filter(|e| matches!(e, ClientEvent::LinkAdded { .. }))
                    .count(),
                usize::from(host == "T-LP-SHIFT")
            );
        }
    }

    #[test]
    fn shared_link_payment_would_relocates_host_by_iid_and_reports_disappearance() {
        let reg = registry();
        for (host, takes) in [("T-LP-SHIFT", true), ("T-LP-VANISH", false)] {
            let mut game = board(host, false);
            game.players[0]
                .battle
                .insert(0, Instance::new(1, vec!["T-LP-HOST".into()]));
            game.players[0].trash = vec!["T-LP-LINK".into(); 2];
            let mut sim = Sim::new(&mut game, &reg, &[]);
            assert_eq!(
                sim.apply_op(
                    op(crate::LinkCardSourceData::Trash(0), Payment::WithoutPaying),
                    None,
                    0,
                    0
                )
                .unwrap()
                .took(),
                takes
            );
            assert_eq!(
                sim.events
                    .iter()
                    .filter(|e| matches!(e, ClientEvent::LinkAdded { .. }))
                    .count(),
                usize::from(takes)
            );
            assert_eq!(sim.game.players[0].trash.len(), if takes { 1 } else { 2 });
            assert_eq!(sim.game.memory, 10);
            if takes {
                assert_eq!(sim.game.players[0].battle[0].iid, 5);
                assert_eq!(
                    sim.game.players[0].battle[0].links,
                    vec!["T-LP-LINK".to_string()]
                );
            } else {
                assert!(
                    sim.game.players[0]
                        .battle
                        .iter()
                        .all(|i| i.links.is_empty())
                );
            }
        }
    }
}

#[cfg(test)]
mod option_completion_tests {
    use crate::sim::{PROBE_EFFECT, ProbeRun, Sim};
    use crate::*;

    static MARKER: CardDef = CardDef {
        number: "T-OPTION-COMPLETION-MARKER",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-OPTION-COMPLETION-ATTACKER",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let completed = ctx.game.trash(ctx.controller).len() == 1
                        && ctx
                            .game
                            .instance(&ctx.game.test_reference(3))
                            .is_some_and(|i| i.suspended())
                        && ctx.game.battle(ctx.controller).count() != 4;
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: if completed { 1 } else { 3 },
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T-OPTION-COMPLETION-OPTION",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ForceAttack {
                        attacker: ctx.game.test_reference(1),
                        end_of_turn: false,
                        suspend: true,
                        digimon_only: false,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    static QUESTION: PromptRef = PromptRef::new("Attack?", "アタック？", "攻擊？", "攻击？");
    static QUESTION_OPTION: CardDef = CardDef {
        number: "T-OPTION-COMPLETION-QUESTION",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                ctx.pick_yesno_prompt(&QUESTION)?;
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ForceAttack {
                        attacker: ctx.game.test_reference(1),
                        end_of_turn: false,
                        suspend: true,
                        digimon_only: false,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T-OPTION-COMPLETION-DRIVER",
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
                        crate::OpData::UseOptionFree {
                            player: ctx.controller,
                            source: crate::OptionUseSourceData::Hand(0),
                            payment: Payment::WithoutPaying,
                            used_to_security: false,
                            waive_color: false,
                        },
                        crate::OpData::Suspend {
                            iid: ctx.game.test_reference(3),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    static DUAL: CardDef = CardDef {
        number: "T-OPTION-COMPLETION-DUAL",
        card_type: CardType::Digimon,
        dual: Some(DualSide {
            name: "Completion dual",
            colors: &[Color::Red],
            use_cost: CardNumber::new(0),
            option_effect: OPTION.effects,
        }),
        ..CardDef::EMPTY
    };
    static DUAL_DRIVER: CardDef = CardDef {
        number: "T-OPTION-COMPLETION-DUAL-DRIVER",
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
                        crate::OpData::ActivateOptionSideMain {
                            card: DUAL.number.into(),
                        },
                        crate::OpData::Suspend {
                            iid: ctx.game.test_reference(3),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    static PLAY_DRIVER: CardDef = CardDef {
        number: "T-OPTION-COMPLETION-PLAY-DRIVER",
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
                        crate::OpData::PlayCardFromZone {
                            player: 0,
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                        crate::OpData::Suspend {
                            iid: ctx.game.test_reference(3),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RESPONDER: CardDef = CardDef {
        number: "T-OPTION-COMPLETION-RESPONDER",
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
                        crate::OpData::ForceAttack {
                            attacker: ctx.game.test_reference(1),
                            end_of_turn: false,
                            suspend: true,
                            digimon_only: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn completion_registry() -> Registry {
        Registry::new(vec![
            &MARKER,
            &ATTACKER,
            &OPTION,
            &DRIVER,
            &DUAL,
            &DUAL_DRIVER,
            &PLAY_DRIVER,
            &RESPONDER,
            &QUESTION_OPTION,
        ])
    }

    fn completion_board(mode: u8) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 1;
        game.memory = 3;
        game.next_iid = 4;
        game.players[0].battle = vec![
            Instance::new(1, vec![ATTACKER.number.into()]),
            Instance::new(
                2,
                vec![
                    match mode {
                        2 => DUAL_DRIVER.number,
                        3 => PLAY_DRIVER.number,
                        _ => DRIVER.number,
                    }
                    .into(),
                ],
            ),
            Instance::new(3, vec![MARKER.number.into()]),
        ];
        game.players[0].battle[2].suspended = mode == 0 || mode == 4;
        if mode >= 2 {
            game.players[0].trash = vec![MARKER.number.into()];
            if mode >= 3 {
                game.players[0].hand = vec![MARKER.number.into()];
                game.players[0]
                    .battle
                    .push(Instance::new(4, vec![RESPONDER.number.into()]));
                game.next_iid = 5;
            }
        } else {
            game.players[0].hand = vec![OPTION.number.into()];
        }
        for player in &mut game.players {
            player.deck = vec![MARKER.number.into(); 2];
            player.security = vec![SecCard::down(MARKER.number.into())];
        }
        game
    }

    fn assert_option_completes_before_attack(mode: u8) {
        let registry = completion_registry();
        let game = completion_board(mode);
        let engine = Engine::new(game, &registry);
        let saved = serde_json::to_value(engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_value(saved).unwrap(), &registry);
        let action = if mode == 4 {
            Action::PlayFromHand { player: 0, idx: 0 }
        } else if mode != 0 {
            Action::ActivateMain { iid: 2 }
        } else {
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            }
        };
        assert_eq!(engine.act(action), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(
            game.memory, 4,
            "attack observed unfinished effect processing"
        );
        assert!(game.players[0].battle[2].suspended);
        assert_eq!(game.players[0].trash.len(), 1);
        assert_eq!(
            game.players[0].trash[0],
            if mode >= 2 {
                MARKER.number
            } else {
                OPTION.number
            }
        );
        assert!(game.players[1].security.is_empty());
        assert!(game.current_attack.is_none());
        assert!(game.result.is_none());
        for viewer in [0, 1] {
            assert!(player_view(game, viewer, &registry).is_ok());
        }
    }

    #[test]
    fn used_option_lands_before_its_attack_triggers_activate() {
        assert_option_completes_before_attack(0);
    }

    #[test]
    fn option_attack_waits_for_the_parent_effect_tail() {
        assert_option_completes_before_attack(1);
    }

    #[test]
    fn invoked_option_side_attack_waits_for_the_parent_effect_tail() {
        assert_option_completes_before_attack(2);
    }

    #[test]
    fn immediate_responder_attack_waits_for_the_parent_effect_tail() {
        assert_option_completes_before_attack(3);
    }

    #[test]
    fn immediate_responder_attack_waits_for_standalone_play_entry() {
        assert_option_completes_before_attack(4);
    }

    #[test]
    fn child_question_probe_does_not_drain_the_unfinished_parent_attack() {
        let registry = completion_registry();
        let mut initial = completion_board(1);
        initial.players[0].hand = vec![QUESTION_OPTION.number.into()];
        let action = Action::ActivateMain { iid: 2 };
        let mut actual = initial.clone();
        let mut sim = Sim::new(&mut actual, &registry, &[]);
        let question = sim.run_action(&action).unwrap_err();
        assert_eq!(question.0.kind, DecisionKind::YesNo);
        let scope = sim.asking_read_scope;
        assert!(scope.is_some());

        let mut preview = initial.clone();
        let answers = [Answer::Bool(true)];
        let mut sim = Sim::new(&mut preview, &registry, &answers);
        let mut probe = ProbeRun::new(0, 0);
        probe.asking_read_scope = scope;
        sim.probe = Some(probe);
        let pause = sim.run_action(&action).unwrap_err();
        assert_eq!(pause.0.prompt.label.as_ref().unwrap().en, PROBE_EFFECT.en);
        assert!(sim.take_fault().is_none());
        assert_eq!(
            sim.game.memory, 3,
            "the child preview cannot activate attack triggers"
        );
        assert!(!sim.game.players[0].battle[2].suspended);
        assert_eq!(sim.game.players[0].trash, [QUESTION_OPTION.number]);
        assert_eq!(sim.game.players[1].security.len(), 1);

        let mut engine = Engine::new(initial, &registry);
        assert_eq!(engine.act(action), StepResult::AwaitDecision);
        let saved = serde_json::to_value(engine.snapshot()).unwrap();
        engine = Engine::restore(serde_json::from_value(saved).unwrap(), &registry);
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(engine.committed().memory, 4);
    }
}

impl Reader<'_> {
    pub(super) fn material_slot(
        &self,
        player: Pid,
        material: XrosMaterial,
    ) -> Option<(ZoneId, usize)> {
        match material {
            XrosMaterial::Hand(index) => Some((ZoneId::Hand(player), index)),
            XrosMaterial::Trash(index) => Some((ZoneId::Trash(player), index)),
            XrosMaterial::Battle(iid) | XrosMaterial::Wildcard(iid) => {
                let (owner, index) = self.find_instance(iid)?;
                let instance = self.game.players.get(owner)?.battle.get(index)?;
                (owner == player && self.is_field_digimon(iid)).then_some((
                    ZoneId::Under(iid, UnderPile::Stack),
                    instance.stack.len().checked_sub(1)?,
                ))
            }
            XrosMaterial::UnderTamer(iid, index) => {
                let (owner, position) = self.find_instance(iid)?;
                let instance = self.game.players.get(owner)?.battle.get(position)?;
                (owner == player
                    && index < instance.stack.len().saturating_sub(1)
                    && self
                        .board
                        .live_top(self.registry, iid)
                        .is_some_and(|d| d.is_tamer()))
                .then_some((ZoneId::Under(iid, UnderPile::Stack), index))
            }
        }
    }
}

impl Reader<'_> {
    /// A1 §16-28 ＜Mind Link＞ precondition (BT14-086/087): may `controller` ＜Mind Link＞ a
    /// Tamer under `host` right now? `host` must be a BATTLE-area Digimon owned by `controller` whose
    /// digivolution cards contain NO Tamer card ("a Digimon that has NO Tamer cards in its
    /// digivolution cards"). The whole-stack-below-top Tamer scan is the single
    /// [`crate::state::host_has_tamer_under`] board-read. A breeding-area / opponent / non-Digimon /
    /// unknown host fails closed (no link).
    pub(super) fn mind_link_host_ok(&self, host: Iid, controller: Pid) -> bool {
        let Some((p, _)) = self.find_instance(host) else {
            return false; // not a battle-area instance
        };
        if p != controller {
            return false; // "1 of YOUR Digimon"
        }
        // §16-28 splits the two halves in one sentence: the host is "a Digimon" (the §4-3
        // current-state question — ADR-0010), while what may not already sit underneath is
        // "Tamer CARDS" (the card category, below).
        let host_is_digimon = self
            .board
            .live_top(self.registry, host)
            .is_some_and(|c| c.is_digimon());
        // §16-28 "no Tamer cards in its digivolution cards" — the card category, and §4-7-7 gives
        // a digivolution card no current state to read anyway (the single board-read).
        host_is_digimon && !crate::state::host_has_tamer_under(self.game, self.registry, host)
    }
}
