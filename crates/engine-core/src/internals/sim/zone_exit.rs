//! Simulation-side disclosure, reservation and knowledge around owned zone movement.

use super::{KnownIdentity, Sim};
use crate::*;

/// A reserved source card is unavailable to selection while its play is prepared.
/// §7-1-2-3 returns this same card if play fails; that return is not a zone exit.
pub(super) struct ReservedPlayCard {
    pub(super) card: CardInstance,
    owner: Pid,
    zone: ZoneId,
    index: usize,
    faceup: bool,
    known: KnownIdentity,
    pending_sequences: Vec<u64>,
    self_observers: Vec<usize>,
    reserved_in_preview: bool,
}

pub(in crate::internals) use crate::state::zones::*;

impl Sim<'_> {
    pub(super) fn reorder_zone_slots(&mut self, zone: ZoneId, top_first: &[usize]) -> bool {
        let Some(mapping) = crate::state::zones::reorder_zone_slots(self.game, zone, top_first)
        else {
            return false;
        };
        self.decisions.information.reordered(zone, &mapping);
        true
    }

    pub(super) fn reserve_hand_play(&mut self, player: Pid, ix: usize) -> Option<ReservedPlayCard> {
        self.reserve_effect_play_card(player, ZoneId::Hand(player), ix)
    }

    /// Reserve the original copy, including pending provenance and its return destination.
    pub(super) fn reserve_effect_play_card(
        &mut self,
        owner: Pid,
        zone: ZoneId,
        ix: usize,
    ) -> Option<ReservedPlayCard> {
        self.game.ensure_pending_sequences();
        let pending_sequences = self
            .game
            .pending
            .iter()
            .filter_map(|pending| {
                (pending.anchor.and_then(ZoneAnchor::slot) == Some((zone, ix)))
                    .then_some(pending.sequence)
            })
            .collect();
        let faceup = match zone {
            ZoneId::Security(player) => self.game.players.get(player)?.security.get(ix)?.faceup,
            ZoneId::Under(host, UnderPile::Stack) => {
                !crate::state::stack_slot_face_down(self.game, host, ix)?
            }
            _ => false,
        };
        let self_observers = self.reserved_self_observers(zone, ix);
        let known = self.decisions.information.capture(self.game, zone, ix)?;
        let card = self.take_declared_card(zone, ix)?;
        Some(ReservedPlayCard {
            card,
            owner,
            zone,
            index: ix,
            faceup,
            known,
            pending_sequences,
            self_observers,
            reserved_in_preview: self.probe_reads_active(),
        })
    }

    pub(super) fn return_failed_hand_play(&mut self, _player: Pid, reserved: ReservedPlayCard) {
        self.return_failed_effect_play(reserved);
    }

    /// A reservation made before the preview question remains in flight at its stop.
    pub(super) fn return_interrupted_effect_play(&mut self, reserved: ReservedPlayCard) {
        if self.game.result.is_some() {
            self.restore_terminal_effect_play(reserved);
        } else if reserved.reserved_in_preview && self.probe.as_ref().is_some_and(|p| p.hidden_exit)
        {
            self.return_reserved_effect_play(reserved, true);
        }
    }

    pub(super) fn return_interrupted_effect_plays(&mut self, mut cards: Vec<ReservedPlayCard>) {
        cards.sort_by_key(|card| card.index);
        for card in cards {
            self.return_interrupted_effect_play(card);
        }
    }

    /// Canonical storage after a verdict does not execute the cancelled play's failure steps.
    fn restore_terminal_effect_play(&mut self, reserved: ReservedPlayCard) {
        let Some(len) = zone_len(self.game, reserved.zone) else {
            // A completed Would may have removed the original host. Retain the physical card.
            self.game.finish_declaration(reserved.card.identity);
            self.game.pending_play_under_cards.push(reserved.card);
            return;
        };
        let ix = reserved.index.min(len);
        match reserved.zone {
            ZoneId::Security(owner) => self.insert_security_card(
                owner,
                ix,
                SecCard {
                    card: reserved.card,
                    faceup: reserved.faceup,
                },
            ),
            ZoneId::Under(host, UnderPile::Stack) => self.insert_stack_card(
                host,
                ix,
                if reserved.faceup {
                    StackCard::up(reserved.card)
                } else {
                    StackCard::down(reserved.card)
                },
            ),
            _ => self.insert_card(reserved.zone, ix, reserved.card),
        }
        self.decisions
            .information
            .remember(reserved.zone, ix, reserved.known);
        self.restore_reserved_self_observers(&reserved.self_observers, reserved.zone, ix);
        for pending in &mut self.game.pending {
            if reserved.pending_sequences.contains(&pending.sequence) {
                pending.anchor = Some(ZoneAnchor::at(reserved.zone, ix));
            }
        }
    }

    pub(super) fn return_failed_effect_play(&mut self, reserved: ReservedPlayCard) {
        if self.game.result.is_some() {
            self.restore_terminal_effect_play(reserved);
        } else {
            self.return_reserved_effect_play(reserved, false);
        }
    }

    fn return_reserved_effect_play(&mut self, mut reserved: ReservedPlayCard, interrupted: bool) {
        let Some(len) = zone_len(self.game, reserved.zone) else {
            // An attached source may leave during Would; the reserved card cannot follow it.
            if let Some(departure) = &mut reserved.card.departure {
                departure.residue = true;
            }
            self.trash_or_remove_stack(reserved.owner, vec![reserved.card]);
            return;
        };
        let ix = match reserved.zone {
            ZoneId::Hand(_) | ZoneId::Trash(_) if !interrupted => len,
            ZoneId::Under(_, UnderPile::Stack) => reserved.index.min(len.saturating_sub(1)),
            _ => reserved.index.min(len),
        };
        if let ZoneId::Security(owner) = reserved.zone {
            self.insert_security_card(
                owner,
                ix,
                SecCard {
                    card: reserved.card,
                    faceup: reserved.faceup,
                },
            );
            self.decisions
                .information
                .remember(reserved.zone, ix, reserved.known);
        } else {
            self.insert_known_card(reserved.zone, ix, reserved.card, reserved.known);
        }
        self.restore_reserved_self_observers(&reserved.self_observers, reserved.zone, ix);
        // Only pre-reservation receipts regain provenance; another same-name copy stays departed.
        for pending in &mut self.game.pending {
            if reserved.pending_sequences.contains(&pending.sequence) {
                pending.anchor = Some(ZoneAnchor::at(reserved.zone, ix));
            }
        }
    }

    pub(super) fn probe_reads_active(&self) -> bool {
        self.probe
            .as_ref()
            .is_some_and(|p| p.read_stop && p.hidden_stop && p.after_answer(self.used))
    }

    fn probe_unknown_zone(&self, zone: ZoneId, ix: usize) -> bool {
        let Some(probe) = &self.probe else {
            return false;
        };
        if !probe.hidden_stop || !probe.after_answer(self.used) {
            return false;
        }
        if !zone_len(self.game, zone).is_some_and(|len| ix < len) {
            return false;
        }
        let (owner, face_up) = match zone {
            ZoneId::Hand(p) | ZoneId::Deck(p) | ZoneId::EggDeck(p) | ZoneId::Trash(p) => (p, false),
            ZoneId::Security(p) => (
                p,
                self.game
                    .players
                    .get(p)
                    .and_then(|p| p.security.get(ix))
                    .is_some_and(|s| s.faceup),
            ),
            ZoneId::Under(iid, pile) => {
                let Some((p, _, _)) = self.find_field_instance(iid) else {
                    return false;
                };
                // A stack slot is public unless it lies face down; a link card is public.
                let face_up = match pile {
                    UnderPile::Stack => {
                        crate::state::stack_slot_face_down(self.game, iid, ix) == Some(false)
                    }
                    UnderPile::Links => true,
                };
                (p, face_up)
            }
        };
        crate::state::probe_card_unknown(zone, owner, face_up, probe.chooser)
    }

    pub(super) fn probe_stop_unknown(
        &mut self,
        rollback_frame: Option<u64>,
    ) -> Result<(), NeedDecision> {
        if let Some(probe) = &mut self.probe {
            if !probe.hidden_exit {
                probe.hidden_rollback_frame = rollback_frame;
            }
            probe.hidden_exit = true;
            return Err(probe.pause(&super::PROBE_UNKNOWN));
        }
        Ok(())
    }

    pub(super) fn probe_read_card(&mut self, zone: ZoneId, ix: usize) -> Result<(), NeedDecision> {
        if self.probe.as_ref().is_some_and(|p| p.read_stop) && self.probe_unknown_zone(zone, ix) {
            return self.probe_stop_unknown(self.apply_frames.last().copied());
        }
        Ok(())
    }

    pub(super) fn probe_read_zone(&mut self, zone: ZoneId) -> Result<(), NeedDecision> {
        if self.probe.is_none() {
            return Ok(());
        }
        for ix in 0..zone_len(self.game, zone).unwrap_or(0) {
            self.probe_read_card(zone, ix)?;
        }
        Ok(())
    }

    // Read-only phases cannot undo already completed engine steps.
    pub(super) fn probe_scan_card(&mut self, zone: ZoneId, ix: usize) -> Result<(), NeedDecision> {
        if self.probe_reads_active() && self.probe_unknown_zone(zone, ix) {
            return self.probe_stop_unknown(None);
        }
        Ok(())
    }

    pub(super) fn probe_scan_zone(&mut self, zone: ZoneId) -> Result<(), NeedDecision> {
        if !self.probe_reads_active() {
            return Ok(());
        }
        for ix in 0..zone_len(self.game, zone).unwrap_or(0) {
            self.probe_scan_card(zone, ix)?;
        }
        Ok(())
    }

    pub(super) fn probe_read_attached(&mut self, iid: Iid) -> Result<(), NeedDecision> {
        let face_down: Vec<usize> = self
            .find_field_instance(iid)
            .and_then(|(p, zone, ix)| match zone {
                FieldZone::Battle => self.game.players.get(p)?.battle.get(ix),
                FieldZone::Breeding => self.game.players.get(p)?.breeding.get(ix),
            })
            .map(|inst| {
                inst.stack
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.face_down)
                    .map(|(i, _)| i)
                    .collect()
            })
            .unwrap_or_default();
        for ix in face_down {
            self.probe_scan_card(ZoneId::Under(iid, UnderPile::Stack), ix)?;
        }
        Ok(())
    }

    pub(super) fn probe_shuffle(&mut self, zone: ZoneId) -> Result<(), NeedDecision> {
        if self
            .probe
            .as_ref()
            .is_some_and(|p| p.hidden_stop && p.after_answer(self.used))
            && zone_len(self.game, zone).is_some_and(|n| n >= 2)
        {
            return self.probe_stop_unknown(self.apply_frames.last().copied());
        }
        Ok(())
    }

    /// A lawful disclosure capability. Probes stop before adopting hidden identities;
    /// positional bookkeeping in the zone-exit methods never grants information.
    pub(super) fn disclose_cards(
        &mut self,
        zone: ZoneId,
        indices: &[usize],
        recipients: super::Recipients,
    ) -> Result<(), NeedDecision> {
        for &index in indices {
            self.probe_read_card(zone, index)?;
        }
        self.decisions
            .disclose(self.game, zone, indices, recipients);
        Ok(())
    }

    pub(super) fn disclose_top(
        &mut self,
        zone: ZoneId,
        recipients: super::Recipients,
    ) -> Result<(), NeedDecision> {
        if let Some(index) = zone_len(self.game, zone).and_then(|len| len.checked_sub(1)) {
            self.disclose_cards(zone, &[index], recipients)?;
        }
        Ok(())
    }

    pub(super) fn disclose_zone(
        &mut self,
        zone: ZoneId,
        recipients: super::Recipients,
    ) -> Result<(), NeedDecision> {
        let indices: Vec<usize> = (0..zone_len(self.game, zone).unwrap_or(0)).collect();
        self.disclose_cards(zone, &indices, recipients)
    }

    /// Capture a copy's knowledge before removing its source slot. Destination callers
    /// must pass the receipt explicitly; a raw removal never implies a disclosure.
    pub(super) fn take_known_card(
        &mut self,
        zone: ZoneId,
        ix: usize,
    ) -> Option<(CardInstance, KnownIdentity)> {
        let known = self.decisions.information.capture(self.game, zone, ix)?;
        self.remove_card(zone, ix).map(|card| (card, known))
    }

    pub(super) fn take_known_top(&mut self, zone: ZoneId) -> Option<(CardInstance, KnownIdentity)> {
        self.take_known_card(zone, zone_len(self.game, zone)?.checked_sub(1)?)
    }

    /// §15-1-9/10: redirection satisfies the requested placement, not a zone increase.
    pub(super) fn insert_routed_card(
        &mut self,
        requested: ZoneId,
        destination: ZoneId,
        ix: usize,
        card: CardInstance,
        known: KnownIdentity,
    ) {
        if requested != destination && zone_len(self.game, destination).is_some() {
            self.game
                .note_placement(&card, PlacementZone::from_zone(requested, 0), true);
        }
        self.insert_known_card(destination, ix, card, known);
    }

    pub(super) fn insert_known_card(
        &mut self,
        zone: ZoneId,
        ix: usize,
        card: CardInstance,
        known: KnownIdentity,
    ) {
        let Some(len) = zone_len(self.game, zone) else {
            return;
        };
        let ix = ix.min(len);
        self.insert_card(zone, ix, card);
        self.decisions.information.remember(zone, ix, known);
    }

    /// §15-15-3: remove the selectable slot, retaining its source count until arrival.
    pub(super) fn take_declared_card(&mut self, zone: ZoneId, ix: usize) -> Option<CardInstance> {
        let known = self.decisions.information.capture(self.game, zone, ix)?;
        let owner = match zone {
            ZoneId::Hand(p)
            | ZoneId::Trash(p)
            | ZoneId::Deck(p)
            | ZoneId::EggDeck(p)
            | ZoneId::Security(p) => p,
            ZoneId::Under(host, _) => self.find_field_instance(host)?.0,
        };
        let card = self.remove_card(zone, ix)?;
        self.retain_declaration(&card, zone, owner, known);
        Some(card)
    }

    pub(super) fn retain_declaration(
        &mut self,
        card: &CardInstance,
        zone: ZoneId,
        owner: Pid,
        known: KnownIdentity,
    ) {
        let held = crate::state::DeclaredCard(
            card.identity,
            zone,
            Some((card.number().clone(), owner, known)),
        );
        if let Some((player, card, from)) = held.public_card() {
            self.events.push(ClientEvent::CardDeclared {
                player,
                card: card.clone(),
                from,
            });
        }
        self.game.declared_cards.push(held);
    }

    /// [`remove_at`] on the draft — see the module doc: the one exit for a card leaving a zone.
    pub(super) fn remove_card(&mut self, zone: ZoneId, ix: usize) -> Option<CardInstance> {
        if self.probe_read_card(zone, ix).is_err() {
            return None;
        }
        #[cfg(test)]
        let unknown = self.probe_unknown_zone(zone, ix);
        let known = self.decisions.information.capture(self.game, zone, ix)?;
        let departure = match zone {
            ZoneId::Under(host, pile) => {
                let (owner, field_zone, _) = self.find_field_instance(host)?;
                Some({
                    let top = pile == UnderPile::Stack
                        && zone_len(self.game, zone).is_some_and(|n| ix.checked_add(1) == Some(n));
                    let stored_tamer = (!top
                        && pile == UnderPile::Stack
                        && self.read_query(|reader| reader.is_tamer_top(host)).ok()?)
                    .then_some(host);
                    let facedown_digivolution = !top
                        && pile == UnderPile::Stack
                        && crate::state::stack_slot_face_down(self.game, host, ix)?
                        && self
                            .read_query(|reader| reader.is_field_digimon(host))
                            .ok()?;
                    crate::internals::zone_placement::PlacementDeparture {
                        zone: if top {
                            PlacementZone::field(owner, field_zone)
                        } else {
                            PlacementZone::from_zone(ZoneId::Under(host, pile), owner)
                        },
                        stored_tamer,
                        residue: false,
                        facedown_digivolution,
                        known,
                    }
                })
            }
            _ => Some(crate::internals::zone_placement::PlacementDeparture {
                zone: PlacementZone::from_zone(zone, 0),
                stored_tamer: None,
                residue: false,
                facedown_digivolution: false,
                known,
            }),
        };
        let mut card = remove_at(self.game, zone, ix);
        if let Some(card) = &mut card {
            self.loop_execution.record(|| {
                super::loop_execution::ExecutionFact::from_value(
                    super::loop_execution::FactKind::ZoneDeparture,
                    &(zone, card.identity),
                )
            });
            card.departure = departure;
        }
        if card.is_some() {
            self.decisions.information.removed(zone, ix);
        }
        #[cfg(test)]
        if unknown
            && card.is_some()
            && let Some(probe) = &mut self.probe
        {
            if !probe.hidden_exit {
                probe.hidden_rollback_frame = self.apply_frames.last().copied();
            }
            probe.hidden_exit = true;
        }
        card
    }

    /// [`remove_top`] on the draft (the `pop` shape).
    /// [`Self::remove_card`] for a pile slot that is about to be stacked again: the slot keeps
    /// its face, so a face-down card stays face down under its next host (§4-7-9).
    pub(super) fn remove_stack_card(&mut self, host: Iid, ix: usize) -> Option<StackCard> {
        let face_down = crate::state::stack_slot_face_down(self.game, host, ix)?;
        let card = self.remove_card(ZoneId::Under(host, UnderPile::Stack), ix)?;
        Some(if face_down {
            StackCard::down(card)
        } else {
            StackCard::up(card)
        })
    }

    pub(super) fn remove_top_card(&mut self, zone: ZoneId) -> Option<CardInstance> {
        let ix = zone_len(self.game, zone)?.checked_sub(1)?;
        self.remove_card(zone, ix)
    }

    /// [`insert_at`] on the draft — the one entry for arbitrary-position insertion.
    pub(super) fn insert_card(&mut self, zone: ZoneId, ix: usize, card: CardInstance) {
        if let Some(len) = zone_len(self.game, zone) {
            self.decisions.information.inserted(zone, ix.min(len));
        }
        insert_at(self.game, zone, ix, card)
    }

    /// [`insert_known_card`] for a stack slot with an explicit face (a face-down placement whose
    /// identity the information model keeps for whoever may know it).
    pub(super) fn insert_known_stack_card(
        &mut self,
        host: Iid,
        ix: usize,
        slot: StackCard,
        known: KnownIdentity,
    ) {
        let zone = ZoneId::Under(host, UnderPile::Stack);
        let Some(len) = zone_len(self.game, zone) else {
            return;
        };
        let ix = ix.min(len);
        self.insert_stack_card(host, ix, slot);
        self.decisions.information.remember(zone, ix, known);
    }

    /// [`insert_stack_at`] on the draft — a stack slot with an explicit face.
    pub(super) fn insert_stack_card(&mut self, host: Iid, ix: usize, slot: StackCard) {
        let zone = ZoneId::Under(host, UnderPile::Stack);
        if let Some(len) = zone_len(self.game, zone) {
            self.decisions.information.inserted(zone, ix.min(len));
        }
        insert_stack_at(self.game, host, ix, slot)
    }

    /// [`remove_security_at`] on the draft (keeps the face flag).
    pub(super) fn remove_security_card(&mut self, owner: Pid, ix: usize) -> Option<SecCard> {
        if self.probe_read_card(ZoneId::Security(owner), ix).is_err() {
            return None;
        }
        #[cfg(test)]
        let unknown = self.probe_unknown_zone(ZoneId::Security(owner), ix);
        let card = remove_security_at(self.game, owner, ix);
        if card.is_some() {
            self.decisions
                .information
                .removed(ZoneId::Security(owner), ix);
        }
        #[cfg(test)]
        if unknown
            && card.is_some()
            && let Some(probe) = &mut self.probe
        {
            if !probe.hidden_exit {
                probe.hidden_rollback_frame = self.apply_frames.last().copied();
            }
            probe.hidden_exit = true;
        }
        card
    }

    /// [`remove_security_top`] on the draft.
    pub(super) fn pop_security_card(&mut self, owner: Pid) -> Option<SecCard> {
        let ix = zone_len(self.game, ZoneId::Security(owner))?.checked_sub(1)?;
        self.remove_security_card(owner, ix)
    }

    /// [`insert_security_at`] on the draft (explicit face flag).
    pub(super) fn insert_security_card(&mut self, owner: Pid, ix: usize, sec: SecCard) {
        if let Some(len) = zone_len(self.game, ZoneId::Security(owner)) {
            self.decisions
                .information
                .inserted(ZoneId::Security(owner), ix.min(len));
        }
        insert_security_at(self.game, owner, ix, sec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declaration_disclosures_are_public_only_and_end_with_the_reservation() {
        let registry = Registry::new(vec![]);
        for public in [false, true] {
            let mut game = Game::new();
            game.players[0].hand = vec!["HELD".into(), "PRIVATE".into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            if public {
                sim.disclose_cards(ZoneId::Hand(0), &[0], super::super::Recipients::Public)
                    .unwrap();
            }
            let reserved = sim.reserve_hand_play(0, 0).unwrap();
            for seat in [0, 1] {
                let view = player_view(sim.game, seat, &registry).unwrap();
                assert_eq!(view.players[0].hand_count(), 2);
                assert_eq!(view.players[0].declared_cards.len(), usize::from(public));
                if public {
                    assert_eq!(view.players[0].declared_cards[0].card, "HELD");
                }
                if seat == 1 {
                    assert!(!serde_json::to_string(&view).unwrap().contains("PRIVATE"));
                }
            }
            let mut legacy = serde_json::to_value(&*sim.game).unwrap();
            legacy["declared_cards"][0]
                .as_array_mut()
                .unwrap()
                .truncate(2);
            let legacy: Game = serde_json::from_value(legacy).unwrap();
            let view = player_view(&legacy, 0, &registry).unwrap();
            assert_eq!(view.players[0].hand_count(), 2);
            assert!(view.players[0].declared_cards.is_empty());
            sim.return_failed_effect_play(reserved);
            assert_eq!(
                sim.events
                    .iter()
                    .filter(|event| matches!(event, ClientEvent::CardDeclared { .. }))
                    .count(),
                usize::from(public)
            );
            let view = player_view(sim.game, 0, &registry).unwrap();
            assert_eq!(view.players[0].hand_count(), 2);
            assert!(view.players[0].declared_cards.is_empty());
            assert!(matches!(&view.players[0].hand, HandView::Owned(hand) if hand.len() == 2));
        }
    }

    #[test]
    fn declared_trash_cards_keep_their_total_without_selectable_slots() {
        let registry = Registry::new(vec![]);
        let mut game = Game::new();
        game.players[0].trash = vec!["HELD".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let reserved = sim
            .reserve_effect_play_card(0, ZoneId::Trash(0), 0)
            .unwrap();
        for seat in [0, 1] {
            let view = player_view(sim.game, seat, &registry).unwrap();
            assert_eq!(view.players[0].trash_count, Some(1));
            assert!(view.players[0].trash.is_empty());
            assert_eq!(view.players[0].declared_cards[0].card, "HELD");
        }
        sim.return_failed_effect_play(reserved);
        let view = player_view(sim.game, 0, &registry).unwrap();
        assert_eq!(view.players[0].trash_count, Some(1));
        assert_eq!(view.players[0].trash, ["HELD"]);
        assert!(view.players[0].declared_cards.is_empty());
    }

    pub(super) fn pe(anchor: Option<ZoneAnchor>) -> PendingEffect {
        PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: None,
            sequence: 0,
            iid: None,
            source: "T-01".to_string(),
            effect_idx: 0,
            controller: 0,
            event: crate::LiveEvent::TurnEnded,
            generation: 0,
            owned_scan: false,
            added_timing: None,
            granter: None,
            granted_source: None,
            anchor,
            kind: PendingKind::Effect,
        }
    }

    fn game_with_trash(cards: &[&str]) -> Game {
        let mut g = Game::new();
        g.players[0].trash = cards
            .iter()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }

    #[test]
    fn declarations_preserve_counts_without_referenceable_slots_until_arrival() {
        static TOP: CardDef = CardDef {
            number: "TOP",
            card_type: CardType::Digimon,
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::AttackUnsuspended(
                        AttackUnsuspendedScope::NoDigivolutionCards,
                    )]
                }),
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&TOP]);
        for zone in [
            ZoneId::Hand(0),
            ZoneId::Deck(0),
            ZoneId::Trash(0),
            ZoneId::Security(0),
            ZoneId::Under(7, UnderPile::Stack),
            ZoneId::Under(7, UnderPile::Links),
        ] {
            let mut game = Game::new();
            game.players[0].battle = vec![Instance::new(7, vec!["TOP".into()])];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            for _ in 0..2 {
                sim.insert_card(zone, 0, "A".into());
            }
            let count = |game: &Game| {
                let board = crate::Board::full(game, 0);
                match zone {
                    ZoneId::Hand(p) => board.hand_len(p),
                    ZoneId::Deck(p) => board.deck_len(p),
                    ZoneId::Trash(p) => board.trash_len(p),
                    ZoneId::Security(p) => board.security_len(p),
                    ZoneId::Under(iid, UnderPile::Stack) => {
                        board.instance(iid).unwrap().digivolution_len()
                    }
                    ZoneId::Under(iid, UnderPile::Links) => board.instance(iid).unwrap().link_len(),
                    ZoneId::EggDeck(_) => unreachable!(),
                }
            };
            let first = sim.reserve_effect_play_card(0, zone, 0).unwrap();
            let second = sim.reserve_effect_play_card(0, zone, 0).unwrap();
            assert_ne!(first.card.identity, second.card.identity);
            assert_eq!(count(sim.game), 2);
            assert_eq!(
                zone_len(sim.game, zone),
                Some(usize::from(matches!(
                    zone,
                    ZoneId::Under(_, UnderPile::Stack)
                )))
            );
            if let ZoneId::Under(iid, UnderPile::Stack) = zone {
                let view = crate::Board::full(sim.game, 0).instance(iid).unwrap();
                assert_eq!(view.stack_len(), 3);
                assert!(view.under(&registry, 0).is_none());
                assert_eq!(view.under_cards(&registry).count(), 0);
                assert!(
                    !sim.read_query(|r| r.may_attack_unsuspended(7, iid))
                        .unwrap()
                );
            }
            let restored: Game =
                serde_json::from_str(&serde_json::to_string(sim.game).unwrap()).unwrap();
            assert!(sim.game.board_eq(&restored));
            assert_eq!(count(&restored), 2);
            let mut without_receipts = restored.clone();
            without_receipts.declared_cards.clear();
            assert!(!restored.board_eq(&without_receipts));
            sim.return_failed_effect_play(first);
            assert_eq!(count(sim.game), 2);
            assert_eq!(sim.game.declared_cards.len(), 1);
            sim.insert_card(ZoneId::Hand(1), 0, second.card);
            assert_eq!(count(sim.game), 1);
            assert!(sim.game.declared_cards.is_empty());
            assert_eq!(sim.game.hand_count(1), 1);
            let card = sim.remove_card(zone, 0).unwrap();
            assert_eq!(count(sim.game), 0, "ordinary movement is not a declaration");
            if let ZoneId::Under(iid, UnderPile::Stack) = zone {
                assert!(
                    sim.read_query(|r| r.may_attack_unsuspended(7, iid))
                        .unwrap()
                );
            }
            sim.insert_card(ZoneId::Hand(1), 0, card);
            assert!(sim.game.declared_cards.is_empty());
        }
    }

    #[test]
    fn printed_hand_and_trash_thresholds_include_declared_cards() {
        static HOST: CardDef = CardDef {
            number: "HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(2000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![
            &HOST,
            &crate::cards::card_st8_01::CARD,
            &crate::cards::card_st6_11::CARD,
        ]);
        for (under, zone, total, bonus) in [
            ("ST8-01", ZoneId::Hand(0), 8, 1000),
            ("ST6-11", ZoneId::Trash(0), 5, 2000),
        ] {
            let mut game = Game::new();
            game.players[0].battle = vec![Instance::new(7, vec![under.into(), "HOST".into()])];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            for _ in 0..total {
                sim.insert_card(zone, 0, "HOST".into());
            }
            let card = sim.take_declared_card(zone, 0).unwrap();
            assert_eq!(crate::effective_dp(sim.game, &registry, 7), 2000 + bonus);
            sim.insert_card(ZoneId::Hand(1), 0, card);
            assert_eq!(crate::effective_dp(sim.game, &registry, 7), 2000);
        }
    }

    #[test]
    fn both_players_trash_thresholds_include_a_declared_card() {
        static GUILMON: CardDef = CardDef {
            number: "GUILMON",
            name: "ギルモン",
            card_type: CardType::Digimon,
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let growlmon = &crate::cards::card_bt21_076::CARD;
        let megidramon = &crate::cards::card_bt21_079::CARD;
        let registry = Registry::new(vec![growlmon, megidramon, &GUILMON]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        game.players[0].battle = vec![Instance::new(7, vec!["BT21-076".into()])];
        game.players[0].hand = vec!["BT21-079".into()];
        game.players[0].trash = vec!["GUILMON".into()];
        game.players[1].trash = vec!["FILLER".into(); 9];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let declared = sim.take_declared_card(ZoneId::Trash(1), 0).unwrap();
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        for (def, timing) in [
            (growlmon, When::WhenAttacking),
            (megidramon, When::OnDeletion),
        ] {
            let ctx = Ctx::new(
                sim.game,
                &registry,
                Some(7),
                Some(def.number.into()),
                0,
                crate::LiveEvent::AttackEnded { attacker: 7 },
                timing,
                None,
                None,
                None,
                &answers,
                0,
            );
            let effect = def.effects.iter().find(|e| e.when == timing).unwrap();
            let ctx = crate::ActivationCtx::new(ctx);
            let outcome = effect.test_run(&ctx).unwrap();
            match timing {
                When::WhenAttacking => assert!(matches!(
                    outcome,
                    crate::OutcomeData::Sequence(ref ops) if matches!(ops.as_slice(),
                        [crate::OpData::EffectDigivolveFromHand {
                            payment, ..
                        }] if payment.resolve(ctx.runtime_board(), &registry, 7, false) == Payment::PrintedCost { discount: 1 })
                )),
                When::OnDeletion => assert!(matches!(
                    outcome,
                    crate::OutcomeData::Sequence(ref ops) if matches!(ops.as_slice(),
                        [crate::OpData::PlayCardFromZone { index: 0, .. }])
                )),
                _ => unreachable!(),
            }
        }
        sim.insert_card(ZoneId::Hand(1), 0, declared);
    }

    #[test]
    fn option_declaration_ends_before_its_first_main_effect() {
        static OPTION: CardDef = CardDef {
            number: "OPTION",
            card_type: CardType::Option,
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    assert_eq!(ctx.game.hand_len(ctx.controller), 1);
                    Ok(crate::OutcomeData::Nothing)
                },
            })],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&OPTION]);
        let mut game = Game::new();
        game.players[0].hand = vec!["OPTION".into(), "OTHER".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let source = sim.reserve_hand_play(0, 0).unwrap();
        assert_eq!(sim.game.hand_count(0), 2);
        sim.pay_cost(0, 2).unwrap();
        assert_eq!(sim.game.hand_count(0), 2);
        sim.use_option_card(
            0,
            source.card,
            false,
            crate::OptionUseFacts::new(CardNumber::new(0)),
        )
        .unwrap();
        assert!(sim.game.declared_cards.is_empty());
        assert_eq!(sim.game.hand_count(0), 1);
    }

    #[test]
    fn failed_effect_play_restores_original_zone_face_and_pending_copy() {
        for zone in [
            ZoneId::Deck(0),
            ZoneId::Security(0),
            ZoneId::Under(7, UnderPile::Stack),
        ] {
            let mut game = Game::new();
            game.players[0].deck = vec!["A".into(), "A".into(), "C".into()];
            game.players[0].security = vec![
                SecCard::down("A".into()),
                SecCard::up("A".into()),
                SecCard::down("C".into()),
            ];
            game.players[0].battle = vec![Instance::new(
                7,
                vec!["A".into(), "A".into(), "C".into(), "TOP".into()],
            )];
            game.pending = vec![
                pe(Some(ZoneAnchor::at(zone, 0))),
                pe(Some(ZoneAnchor::at(zone, 1))),
            ];
            let registry = Registry::new(vec![]);
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.disclose_cards(zone, &[1], super::super::Recipients::Public)
                .unwrap();
            let source = sim.reserve_effect_play_card(0, zone, 1).unwrap();
            assert_eq!(source.card, "A");
            assert_eq!(sim.game.pending[1].anchor, Some(ZoneAnchor::Departed));
            assert_eq!(
                sim.remove_card(zone, 1).as_ref().map(|card| card.as_str()),
                Some("C")
            );
            sim.return_failed_effect_play(source);
            assert_eq!(sim.game.pending[0].anchor, Some(ZoneAnchor::at(zone, 0)));
            assert_eq!(sim.game.pending[1].anchor, Some(ZoneAnchor::at(zone, 1)));
            match zone {
                ZoneId::Deck(_) => assert_eq!(sim.game.players[0].deck, ["A", "A"]),
                ZoneId::Security(_) => {
                    assert_eq!(sim.game.players[0].security.len(), 2);
                    assert!(!sim.game.players[0].security[0].faceup);
                    assert!(sim.game.players[0].security[1].faceup);
                }
                _ => assert_eq!(sim.game.players[0].battle[0].stack(), ["A", "A", "TOP"]),
            }
        }
    }

    #[test]
    fn failed_declaration_returns_only_its_original_pending_copy() {
        let mut game = Game::new();
        game.players[0].hand = vec!["A".into(), "A".into()];
        game.pending = vec![
            pe(Some(ZoneAnchor::Hand { owner: 0, ix: 0 })),
            pe(Some(ZoneAnchor::Hand { owner: 0, ix: 1 })),
            pe(Some(ZoneAnchor::Departed)),
        ];
        let registry = Registry::new(vec![]);
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let source = sim.reserve_hand_play(0, 0).expect("declared card");
        assert_eq!(sim.game.pending[0].anchor, Some(ZoneAnchor::Departed));
        // The other same-name copy really leaves while this play is being prepared.
        assert_eq!(
            sim.remove_card(ZoneId::Hand(0), 0)
                .as_ref()
                .map(|card| card.as_str()),
            Some("A")
        );
        sim.insert_known_card(ZoneId::Hand(0), 0, "B".into(), KnownIdentity::PUBLIC);
        sim.return_failed_hand_play(0, source);
        assert_eq!(sim.game.players[0].hand, ["B", "A"]);
        assert_eq!(
            sim.game.pending[0].anchor,
            Some(ZoneAnchor::Hand { owner: 0, ix: 1 })
        );
        assert_eq!(sim.game.pending[1].anchor, Some(ZoneAnchor::Departed));
        assert_eq!(sim.game.pending[2].anchor, Some(ZoneAnchor::Departed));
    }

    #[test]
    fn removing_the_anchored_slot_departs_the_pending() {
        let mut g = game_with_trash(&["A", "B", "C"]);
        g.pending
            .push(pe(Some(ZoneAnchor::Trash { owner: 0, ix: 1 })));
        let removed = remove_at(&mut g, ZoneId::Trash(0), 1);
        assert_eq!(removed.as_ref().map(|card| card.as_str()), Some("B"));
        assert_eq!(g.pending[0].anchor, Some(ZoneAnchor::Departed));
    }

    #[test]
    fn removing_a_lower_slot_shifts_a_higher_anchor_down() {
        let mut g = game_with_trash(&["A", "B", "C"]);
        g.pending
            .push(pe(Some(ZoneAnchor::Trash { owner: 0, ix: 2 })));
        remove_at(&mut g, ZoneId::Trash(0), 0);
        assert_eq!(
            g.pending[0].anchor,
            Some(ZoneAnchor::Trash { owner: 0, ix: 1 })
        );
    }

    #[test]
    fn removing_a_higher_slot_leaves_a_lower_anchor_alone() {
        let mut g = game_with_trash(&["A", "B", "C"]);
        g.pending
            .push(pe(Some(ZoneAnchor::Trash { owner: 0, ix: 0 })));
        remove_at(&mut g, ZoneId::Trash(0), 2);
        assert_eq!(
            g.pending[0].anchor,
            Some(ZoneAnchor::Trash { owner: 0, ix: 0 })
        );
    }

    #[test]
    fn inserting_at_or_below_shifts_the_anchor_up() {
        let mut g = game_with_trash(&["A", "B"]);
        g.pending
            .push(pe(Some(ZoneAnchor::Trash { owner: 0, ix: 1 })));
        insert_at(&mut g, ZoneId::Trash(0), 0, ("X".to_string()).into());
        assert_eq!(g.players[0].trash, vec!["X", "A", "B"]);
        assert_eq!(
            g.pending[0].anchor,
            Some(ZoneAnchor::Trash { owner: 0, ix: 2 })
        );
        // Inserting ABOVE the anchor moves nothing.
        insert_at(&mut g, ZoneId::Trash(0), 3, ("Y".to_string()).into());
        assert_eq!(
            g.pending[0].anchor,
            Some(ZoneAnchor::Trash { owner: 0, ix: 2 })
        );
    }

    #[test]
    fn an_out_of_range_removal_is_a_no_op_and_moves_no_anchor() {
        let mut g = game_with_trash(&["A"]);
        g.pending
            .push(pe(Some(ZoneAnchor::Trash { owner: 0, ix: 0 })));
        assert_eq!(remove_at(&mut g, ZoneId::Trash(0), 5), None);
        assert_eq!(remove_at(&mut g, ZoneId::Trash(9), 0), None);
        assert_eq!(g.players[0].trash, vec!["A"]);
        assert_eq!(
            g.pending[0].anchor,
            Some(ZoneAnchor::Trash { owner: 0, ix: 0 })
        );
    }

    #[test]
    fn a_departed_anchor_is_never_revived_by_a_later_insert() {
        // §3-1-3-1: a card re-entering a zone is a NEW card — crossed out stays crossed out.
        let mut g = game_with_trash(&["A"]);
        g.pending
            .push(pe(Some(ZoneAnchor::Trash { owner: 0, ix: 0 })));
        let card = remove_at(&mut g, ZoneId::Trash(0), 0).expect("existing card");
        assert_eq!(g.pending[0].anchor, Some(ZoneAnchor::Departed));
        insert_at(&mut g, ZoneId::Trash(0), 0, card);
        assert_eq!(g.pending[0].anchor, Some(ZoneAnchor::Departed));
    }

    #[test]
    fn an_insert_beyond_the_tail_clamps_to_a_push() {
        let mut g = game_with_trash(&["A"]);
        insert_at(&mut g, ZoneId::Trash(0), 99, ("B".to_string()).into());
        assert_eq!(g.players[0].trash, vec!["A", "B"]);
    }

    #[test]
    fn under_pile_removal_rewrites_an_under_anchor() {
        let mut g = Game::new();
        let mut inst = Instance::new(
            7,
            vec!["D-01".to_string(), "D-02".to_string(), "D-03".to_string()],
        );
        inst.links.push(("L-01".to_string()).into());
        g.players[0].battle.push(inst);
        g.pending.push(pe(Some(ZoneAnchor::Under {
            host: 7,
            pile: UnderPile::Stack,
            ix: 2,
        })));
        let removed = remove_at(&mut g, ZoneId::Under(7, UnderPile::Stack), 0);
        assert_eq!(removed.as_ref().map(|card| card.as_str()), Some("D-01"));
        assert_eq!(
            g.pending[0].anchor,
            Some(ZoneAnchor::Under {
                host: 7,
                pile: UnderPile::Stack,
                ix: 1
            })
        );
        // A different pile of the same host is a different zone.
        remove_at(&mut g, ZoneId::Under(7, UnderPile::Links), 0);
        assert_eq!(
            g.pending[0].anchor,
            Some(ZoneAnchor::Under {
                host: 7,
                pile: UnderPile::Stack,
                ix: 1
            })
        );
    }

    #[test]
    fn security_removal_keeps_the_face_flag_and_rewrites_anchors() {
        let mut g = Game::new();
        g.players[1].security = vec![SecCard::down("S-01".into()), SecCard::up("S-02".into())];
        g.pending
            .push(pe(Some(ZoneAnchor::Security { owner: 1, ix: 1 })));
        let sec = remove_security_at(&mut g, 1, 0);
        assert_eq!(
            sec.map(|s| (s.card, s.faceup)),
            Some(("S-01".into(), false))
        );
        assert_eq!(
            g.pending[0].anchor,
            Some(ZoneAnchor::Security { owner: 1, ix: 0 })
        );
        let top = remove_security_top(&mut g, 1);
        assert_eq!(top.map(|s| s.faceup), Some(true));
        assert_eq!(g.pending[0].anchor, Some(ZoneAnchor::Departed));
    }

    #[test]
    fn shuffle_preserves_pending_copies_and_rng_in_each_zone() {
        // Synthetic deck anchors exercise the shared locator, not a printed deck effect.
        for zone in [ZoneId::Deck(0), ZoneId::Security(0)] {
            for count in [0, 1, 8] {
                for seed in 0..8 {
                    let mut game = game_with_trash(&["A"]);
                    game.rng = seed;
                    game.players[0].deck = vec!["A".into(); count];
                    game.players[0].security = vec![SecCard::up("A".into()); count];
                    game.ensure_card_ids();
                    let copies: Vec<_> = (0..count)
                        .map(|ix| card_ref_at(&game, zone, ix).unwrap())
                        .collect();
                    for (ix, identity) in copies.iter().enumerate() {
                        let mut pending = pe(Some(ZoneAnchor::at(zone, ix)));
                        pending.origin = Some(EffectOrigin::Card(*identity));
                        game.pending.push(pending);
                    }
                    let untouched = [
                        Some(ZoneAnchor::Trash { owner: 0, ix: 0 }),
                        Some(ZoneAnchor::Deck { owner: 1, ix: 0 }),
                        Some(ZoneAnchor::Departed),
                        None,
                    ];
                    game.pending.extend(untouched.map(pe));
                    let mut expected = copies.clone();
                    let mut expected_rng = seed;
                    crate::state::shuffle(&mut expected_rng, &mut expected);
                    match zone {
                        ZoneId::Deck(p) => game.shuffle_deck(p),
                        ZoneId::Security(p) => game.shuffle_security(p),
                        _ => unreachable!(),
                    }
                    assert_eq!(game.rng, expected_rng);
                    assert_eq!(
                        (0..count)
                            .map(|ix| card_ref_at(&game, zone, ix).unwrap())
                            .collect::<Vec<_>>(),
                        expected
                    );
                    for (pending, identity) in game.pending.iter().zip(&copies) {
                        let (actual_zone, ix) = pending.anchor.unwrap().slot().unwrap();
                        assert_eq!(actual_zone, zone);
                        assert_eq!(card_ref_at(&game, zone, ix), Some(*identity));
                        assert_eq!(pending.origin, Some(EffectOrigin::Card(*identity)));
                    }
                    assert_eq!(
                        game.pending[count..]
                            .iter()
                            .map(|pending| pending.anchor)
                            .collect::<Vec<_>>(),
                        untouched
                    );
                    if matches!(zone, ZoneId::Security(_)) {
                        assert!(game.players[0].security.iter().all(|card| !card.faceup));
                    } else {
                        assert!(game.players[0].security.iter().all(|card| card.faceup));
                    }
                }
            }
        }
    }

    #[test]
    fn shuffle_after_cross_area_return_does_not_revive_the_old_pending() {
        for zone in [ZoneId::Deck(0), ZoneId::Security(0)] {
            let mut game = Game::new();
            game.players[0].deck = vec!["A".into(); 4];
            game.players[0].security = vec![SecCard::up("A".into()); 4];
            game.ensure_card_ids();
            let departed = card_ref_at(&game, zone, 1).unwrap();
            let survivor = card_ref_at(&game, zone, 2).unwrap();
            game.pending = vec![
                pe(Some(ZoneAnchor::at(zone, 1))),
                pe(Some(ZoneAnchor::at(zone, 2))),
            ];
            let card = remove_at(&mut game, zone, 1).unwrap();
            insert_at(&mut game, ZoneId::Trash(0), 0, card);
            let card = remove_at(&mut game, ZoneId::Trash(0), 0).unwrap();
            insert_at(&mut game, zone, 3, card);
            let returned = card_ref_at(&game, zone, 3).unwrap();
            assert_eq!(returned.cid, departed.cid);
            assert_ne!(returned.generation, departed.generation);
            match zone {
                ZoneId::Deck(p) => game.shuffle_deck(p),
                ZoneId::Security(p) => game.shuffle_security(p),
                _ => unreachable!(),
            }
            assert_eq!(game.pending[0].anchor, Some(ZoneAnchor::Departed));
            let (_, ix) = game.pending[1].anchor.unwrap().slot().unwrap();
            assert_eq!(card_ref_at(&game, zone, ix), Some(survivor));
            let saved = serde_json::to_value(&game).unwrap();
            let mut restored: Game = serde_json::from_value(saved.clone()).unwrap();
            restored.ensure_card_ids();
            assert_eq!(serde_json::to_value(&restored).unwrap(), saved);
            assert_eq!(card_ref_at(&restored, zone, ix), Some(survivor));
        }
    }

    #[test]
    fn invalid_player_shuffle_changes_neither_cards_pending_nor_rng() {
        let mut game = game_with_trash(&["A"]);
        game.pending.push(pe(Some(ZoneAnchor::Departed)));
        let before = serde_json::to_value(&game).unwrap();
        game.shuffle_deck(usize::MAX);
        game.shuffle_security(usize::MAX);
        assert_eq!(serde_json::to_value(game).unwrap(), before);
    }
}

#[cfg(test)]
mod card_lifecycle_tests {
    use super::*;

    #[test]
    fn hand_activation_digivolves_with_the_selected_second_copy() {
        static BASE: CardDef = CardDef {
            number: "T-BASE",
            card_type: CardType::Digimon,
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            colors: &[Color::Red],
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-INTO",
            card_type: CardType::Digimon,
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            digivolve: &[DigivolveReq {
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    let Some(hand_index) = ctx.activating_hand_idx() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::BlastDigivolve {
                            target: ctx.game.test_reference(1),
                            hand_index,
                            payment: Payment::WithoutPaying,
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BASE, &INTO]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![BASE.number.into()]));
        game.players[0].hand = vec![INTO.number.into(), INTO.number.into()];
        game.players[0].deck = vec![BASE.number.into()];
        game.ensure_card_ids();
        let first = game.players[0].hand[0].identity;
        let second = game.players[0].hand[1].identity;
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 1
            }),
            StepResult::Idle
        );
        let game = engine.committed();
        assert_eq!(game.players[0].hand[0].identity, first);
        assert_eq!(
            game.players[0].battle[0]
                .stack
                .last()
                .unwrap()
                .card
                .identity
                .cid,
            second.cid
        );
    }

    #[test]
    fn security_sweep_follows_sources_after_a_lower_slot_leaves() {
        static SOURCE: CardDef = CardDef {
            number: "T-SECURITY-SOURCE",
            effects: &[Effect::new(
                When::WhenYouAttack,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let mut ops = Vec::new();
                        if ctx.security_slot().is_some_and(|(_, index)| index > 0) {
                            ops.push(crate::OpData::MoveToHand {
                                player: 0,
                                zone: CardZone::Security,
                                indices: vec![0],
                            });
                        }
                        ops.push(crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        });
                        Ok(crate::OutcomeData::Sequence(ops))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&SOURCE]);
        let mut game = Game::new();
        game.players[0].security = vec![
            SecCard::up(SOURCE.number.into()),
            SecCard::up(SOURCE.number.into()),
        ];
        let mut sim = Sim::new(&mut game, &registry, &[Answer::Number(0)]);
        let upper = sim.game.players[0].security[1].card.identity;
        sim.game.players[0]
            .battle
            .push(Instance::new(1, vec![SOURCE.number.into()]));
        sim.emit_attacking(1, crate::AttackTargetData::Player, 0)
            .unwrap();
        sim.settle().unwrap();
        assert_eq!(
            sim.game.memory, 1,
            "the shifted upper source must not activate twice"
        );
        assert_eq!(sim.game.players[0].security[0].card.identity, upper);
        assert_eq!(sim.game.players[0].hand.len(), 1);
    }

    #[test]
    fn digiburst_returns_both_identical_sources() {
        static BURSTER: CardDef = CardDef {
            number: "T-BURST-TWO",
            name: "Burster",
            card_type: CardType::Digimon,
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashChosenDigivolution {
                                iid: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                                count: Declared::Fixed(2),
                                digiburst: true,
                                selected: None,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![
            &BURSTER,
            crate::card_registry().get("BT4-008").unwrap(),
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        game.players[0].battle.push(Instance::new(
            1,
            vec!["BT4-008".into(), "BT4-008".into(), BURSTER.number.into()],
        ));
        game.ensure_card_ids();
        let copies: Vec<_> = game.players[0].battle[0].stack[..2]
            .iter()
            .map(|c| c.card.identity.cid)
            .collect();
        let mut engine = Engine::new(game, &registry);
        let mut result = engine.act(Action::ActivateMain { iid: 1 });
        for _ in 0..8 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0, 1]),
                other => panic!("unexpected decision: {other:?}"),
            };
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        assert!(engine.committed().players[0].trash.is_empty());
        let hand = &engine.committed().players[0].hand;
        assert_eq!(hand.len(), 2);
        assert!(
            copies
                .iter()
                .all(|cid| hand.iter().any(|c| c.identity.cid == *cid))
        );
    }

    #[test]
    fn phoenixmon_returns_the_selected_deleted_copy_and_cancels_its_pending() {
        let registry = crate::card_registry();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 20;
        game.players[0].hand = vec!["BT23-015".into()];
        game.players[1].trash = vec!["BT14-038".into()];
        game.players[1]
            .battle
            .push(Instance::new(10, vec!["BT14-038".into()]));
        game.ensure_card_ids();
        let old = game.players[1].trash[0].identity;
        let deleted = game.players[1].battle[0].stack[0].card.identity.cid;
        let mut engine = Engine::new(game, &registry);
        let mut result = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut picked = false;
        for _ in 0..12 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![10]),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, &vec!["BT14-038".to_string(); 2]);
                    picked = true;
                    Answer::Indices(vec![1])
                }
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                other => panic!("unexpected decision: {other:?}"),
            };
            result = engine.answer_choice(answer);
        }
        assert!(picked);
        assert_eq!(result, StepResult::Idle);
        let player = &engine.committed().players[1];
        assert_eq!(player.trash.len(), 1);
        assert_eq!(player.trash[0].identity, old);
        assert_eq!(player.deck[0].identity.cid, deleted);
        assert!(
            player.security.is_empty(),
            "returned Etemon cannot activate its deletion effect"
        );
    }

    #[test]
    fn crossing_areas_keeps_the_copy_and_replaces_its_rules_lifetime() {
        let mut game = Game::new();
        game.players[0].hand = vec!["A".into(), "A".into()];
        game.ensure_card_ids();
        let first = game.players[0].hand[0].identity;
        let other = game.players[0].hand[1].identity;
        assert_ne!(first.cid, other.cid);

        let card = remove_at(&mut game, ZoneId::Hand(0), 0).expect("first copy");
        insert_at(&mut game, ZoneId::Trash(0), usize::MAX, card);
        let trashed = game.players[0].trash[0].identity;
        assert_eq!(first.cid, trashed.cid);
        assert_ne!(first, trashed);
        assert_eq!(game.players[0].hand[0].identity, other);

        let card = remove_at(&mut game, ZoneId::Trash(0), 0).expect("same copy");
        insert_at(&mut game, ZoneId::Hand(0), usize::MAX, card);
        let returned = game.players[0].hand[1].identity;
        assert_eq!(first.cid, returned.cid);
        assert_ne!(trashed, returned);
        let restored: Game = serde_json::from_str(&serde_json::to_string(&game).unwrap()).unwrap();
        assert_eq!(restored.players[0].hand, game.players[0].hand);
    }

    #[test]
    fn reserving_and_returning_a_card_preserves_its_lifetime() {
        let mut game = Game::new();
        game.players[0].hand = vec!["A".into(), "A".into()];
        let registry = Registry::new(vec![]);
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let before = sim.game.players[0].hand[0].identity;
        let reserved = sim.reserve_hand_play(0, 0).expect("reserved source");
        assert_eq!(reserved.card.identity, before);
        sim.return_failed_hand_play(0, reserved);
        assert_eq!(sim.game.players[0].hand[1].identity, before);
    }

    #[test]
    fn rearranging_stack_cards_keeps_both_physical_and_rules_identity() {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["A".into(), "B".into(), "T".into()]));
        game.ensure_card_ids();
        let before = game.players[0].battle[0].stack[0].card.identity;
        let zone = ZoneId::Under(1, UnderPile::Stack);
        let card = remove_at(&mut game, zone, 0).expect("under card");
        insert_at(&mut game, zone, 1, card);
        assert_eq!(game.players[0].battle[0].stack[1].card.identity, before);
    }

    #[test]
    fn dna_sources_keep_their_physical_copies_but_start_new_lifetimes() {
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["A".into(), "A".into()]));
        let registry = Registry::new(vec![]);
        let mut sim = Sim::new(&mut game, &registry, &[]);
        let before: Vec<_> = sim.game.players[0].battle[0]
            .stack
            .iter()
            .map(|c| c.card.identity)
            .collect();
        let cards = sim.take_instance_stack(1).expect("DNA source");
        for (old, card) in before.into_iter().zip(cards) {
            assert_eq!(old.cid, card.card.identity.cid);
            assert_ne!(old, card.card.identity);
        }
    }
    #[test]
    fn eater_allowance_follows_the_used_copy_when_either_sibling_leaves() {
        static BODY: CardDef = CardDef {
            number: "T-EATER-BODY",
            name: "Eater",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            traits: &[crate::TypeTrait::TEST_EATER],
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&BODY, &crate::cards::card_bt22_079::CARD]);
        for remove_index in [0, 1] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 10;
            game.players[0].hand = vec!["T-EATER-BODY".into(); 2];
            game.players[0].breeding.push(Instance::new(
                1,
                vec!["BT22-079".into(), "BT22-079".into(), "T-EATER-BODY".into()],
            ));
            let answers = [Answer::Number(0), Answer::Bool(false)];
            let mut sim = Sim::new(&mut game, &reg, &answers);
            sim.run_action(&Action::PlayFromHand { player: 0, idx: 0 })
                .unwrap();
            assert_eq!(
                sim.game.memory, 6,
                "exactly the first copy reduced the play"
            );
            let first = sim.game.players[0].breeding[0].stack[0].card.identity;
            let second = sim.game.players[0].breeding[0].stack[1].card.identity;
            assert_eq!(
                sim.effect_copy_position(Some(EffectOrigin::Card(first)), Some(1))
                    .unwrap()
                    .en,
                "Digivolution card 1"
            );
            assert_eq!(
                sim.effect_copy_position(Some(EffectOrigin::Card(second)), Some(1))
                    .unwrap()
                    .en,
                "Digivolution card 2"
            );
            let taken = sim
                .remove_card(ZoneId::Under(1, UnderPile::Stack), remove_index)
                .unwrap();
            sim.insert_card(ZoneId::Trash(0), 0, taken);
            let kept = sim.game.players[0].breeding[0].stack[0].card.identity;
            assert_eq!(kept, if remove_index == 0 { second } else { first });
            drop(sim);
            // The actual saved ledger, not a reconstruction from the current stack length.
            game = serde_json::from_str(&serde_json::to_string(&game).unwrap()).unwrap();
            game.memory = 10;
            let answer = [Answer::Bool(true)];
            let mut sim = Sim::new(&mut game, &reg, &answer);
            sim.run_action(&Action::PlayFromHand { player: 0, idx: 0 })
                .unwrap();
            assert_eq!(
                sim.game.memory,
                if remove_index == 0 { 6 } else { 5 },
                "removing the spent copy leaves the fresh copy; removing the fresh one never refills the spent one"
            );
            assert!(sim.take_fault().is_none());
        }
    }

    #[test]
    fn an_off_field_source_never_uses_a_newer_same_number_copy() {
        use crate::internals::sim::triggers::RunSite;
        static BODY: CardDef = CardDef {
            number: "T-EXACT-TRASH",
            card_type: CardType::Option,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Trash,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(match ctx.source_trash_index() {
                            Some(index) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::MoveToHand {
                                    player: ctx.controller,
                                    zone: CardZone::Trash,
                                    indices: vec![index],
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let mut game = Game::new();
        game.players[0].trash = vec!["T-EXACT-TRASH".into(); 2];
        let reg = Registry::new(vec![&BODY]);
        let mut sim = Sim::new(&mut game, &reg, &[]);
        let first = sim.game.players[0].trash[0].identity;
        let second = sim.game.players[0].trash[1].identity;
        let site = RunSite::new(
            &BODY.effects[0],
            None,
            Some(BODY.number.into()),
            0,
            crate::LiveEvent::TurnEnded,
        )
        .at_trash(0, 0, first);
        let outcome = sim.run_at(&site).unwrap();
        sim.resolve_and_apply(outcome, &site, |sim, ops| {
            sim.apply_effect_ops(
                ops,
                BODY.number,
                crate::sim::BoxIdx::Effect(0),
                site.self_iid,
                0,
                0,
            )
        })
        .unwrap();
        assert_eq!(sim.game.players[0].hand[0].identity.cid, first.cid);
        assert_eq!(sim.game.players[0].trash[0].identity, second);
    }
    #[test]
    fn terminal_missing_host_ends_the_cancelled_declaration() {
        let registry = crate::card_registry();
        for failed in [false, true] {
            let mut game = Game::new();
            game.players[0].battle = vec![Instance::new(7, vec!["ST1-02".into(), "ST1-03".into()])];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let reserved = sim
                .reserve_effect_play_card(0, ZoneId::Under(7, UnderPile::Stack), 0)
                .unwrap();
            let identity = reserved.card.identity;
            sim.apply_sequence(
                vec![Op::Delete { iid: 7 }, Op::WinGame { player: 1 }],
                None,
                0,
                0,
            )
            .unwrap();
            assert!(sim.game.players[0].battle.is_empty());
            if failed {
                sim.return_failed_effect_play(reserved);
            } else {
                sim.return_interrupted_effect_play(reserved);
            }
            assert!(
                sim.game
                    .pending_play_under_cards
                    .iter()
                    .any(|card| card.identity == identity)
            );
            assert!(sim.game.declared_cards.is_empty());
            for seat in [0, 1] {
                assert!(
                    player_view(sim.game, seat, &registry).unwrap().players[0]
                        .declared_cards
                        .is_empty()
                );
            }
        }
    }

    #[test]
    fn terminal_reservation_restoration_preserves_slot_face_knowledge_pending_and_copy() {
        let registry = crate::card_registry();
        for zone in [
            ZoneId::Hand(0),
            ZoneId::Trash(0),
            ZoneId::Security(0),
            ZoneId::Under(7, UnderPile::Stack),
        ] {
            for failed in [false, true] {
                let mut game = Game::new();
                game.players[0].hand = vec!["ST1-02".into(), "ST1-03".into(), "ST1-04".into()];
                game.players[0].trash = vec!["ST1-02".into(), "ST1-03".into(), "ST1-04".into()];
                game.players[0].security = vec![
                    SecCard::up("ST1-02".into()),
                    SecCard::down("ST1-03".into()),
                    SecCard::up("ST1-04".into()),
                ];
                game.players[0].battle = vec![Instance::new(7, vec!["ST1-04".into()])];
                let mut sim = Sim::new(&mut game, &registry, &[]);
                if matches!(zone, ZoneId::Under(_, _)) {
                    sim.insert_stack_card(7, 0, StackCard::up("ST1-02".into()));
                    sim.insert_stack_card(7, 1, StackCard::down("ST1-03".into()));
                }
                sim.disclose_cards(zone, &[1], super::super::Recipients::Private(0))
                    .unwrap();
                sim.game
                    .push_pending(super::tests::pe(Some(ZoneAnchor::at(zone, 1))))
                    .unwrap();
                let original = serde_json::to_value(&sim.game.players[0]).unwrap();
                let original_id = card_ref_at(sim.game, zone, 1).unwrap();
                let original_known = sim
                    .decisions
                    .information
                    .capture(sim.game, zone, 1)
                    .unwrap();
                let sequence = sim.game.pending[0].sequence;
                let reserved = sim.reserve_effect_play_card(0, zone, 1).unwrap();
                assert_eq!(reserved.card.identity, original_id);
                assert_eq!(sim.game.pending[0].anchor, Some(ZoneAnchor::Departed));
                assert!(
                    sim.apply_sequence(vec![Op::WinGame { player: 1 }], None, 0, 0)
                        .unwrap()
                        .took_effect(0)
                );
                let prefix_events = sim.events.clone();
                if failed {
                    sim.return_failed_effect_play(reserved);
                } else {
                    sim.return_interrupted_effect_play(reserved);
                }
                assert_eq!(sim.game.winner(), Some(1));
                assert_eq!(
                    serde_json::to_value(&sim.game.players[0]).unwrap(),
                    original
                );
                assert_eq!(card_ref_at(sim.game, zone, 1), Some(original_id));
                assert_eq!(
                    sim.decisions.information.capture(sim.game, zone, 1),
                    Some(original_known)
                );
                assert_eq!(sim.game.pending[0].sequence, sequence);
                assert_eq!(sim.game.pending[0].anchor, Some(ZoneAnchor::at(zone, 1)));
                assert!(sim.game.declared_cards.is_empty());
                assert_eq!(sim.events, prefix_events);
            }
        }
    }
}
