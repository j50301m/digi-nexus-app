//! Effect plays retain their reserved source until entry completes.

use super::*;

impl Sim<'_> {
    /// Q2530–Q2533: breeding entry has no On Play/played triggers, but retains play locks.
    pub(in crate::internals::sim) fn play_card_to_breeding(
        &mut self,
        player: Pid,
        from: Zone,
        index: usize,
        payment: Payment,
        generation: u32,
    ) -> Result<Option<Iid>, NeedDecision> {
        if self
            .game
            .players
            .get(player)
            .is_none_or(|side| !side.breeding.is_empty())
        {
            self.refuse(None, FailReason::NotEligible);
            return Ok(None);
        }
        let (zone, origin) = match from {
            Zone::Hand => (ZoneId::Hand(player), PlayedFrom::Hand),
            Zone::Trash => (ZoneId::Trash(player), PlayedFrom::Trash),
            _ => {
                self.refuse(None, FailReason::Malformed);
                return Ok(None);
            }
        };
        self.probe_read_card(zone, index)?;
        let card = match zone {
            ZoneId::Hand(_) => self.game.players[player].hand.get(index),
            _ => self.game.players[player].trash.get(index),
        }
        .cloned();
        let Some(card) = card else {
            self.refuse(None, FailReason::Gone);
            return Ok(None);
        };
        if !self
            .registry
            .get(&card)
            .is_some_and(|d| d.card_type == CardType::Digimon)
            || self.effect_play_is_blocked(player, &card, from)?
        {
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(None);
        }
        self.disclose_cards(zone, &[index], Recipients::Public)?;
        let Some(source) = self.reserve_effect_play_card(player, zone, index) else {
            return Ok(None);
        };
        let prepared = match self.prepare_effect_play_in(
            player,
            &source.card,
            from,
            entry::PlayOrigin::effect(Some(origin)),
            payment,
            Zone::Breeding,
            generation,
        ) {
            Ok(Some(prepared)) => prepared,
            Ok(None) => {
                self.return_failed_effect_play(source);
                return Ok(None);
            }
            Err(question) => {
                self.return_interrupted_effect_play(source);
                return Err(question);
            }
        };
        if !self.game.players[player].breeding.is_empty()
            || prepared
                .amount
                .is_some_and(|amount| !self.preparation_can_pay(player, amount))
        {
            self.trash_or_remove_stack(player, prepared.preparation.under_cards);
            self.return_failed_effect_play(source);
            return Ok(None);
        }
        let under = prepared.preparation.under_cards.clone();
        let result = self.atomic_step(|sim| {
            if let Some(amount) = prepared.amount {
                sim.pay_cost(player, amount)?;
            }
            let Some(entry) = prepared.entry.ready_in_breeding(prepared.preparation) else {
                return Ok(None);
            };
            Ok(sim
                .enter_play_batch(vec![entry], generation)?
                .first()
                .copied())
        });
        if result.is_err() {
            self.game.pending_play_under_cards.extend(under);
            self.return_interrupted_effect_play(source);
        }
        result
    }

    /// `Op::PlayUnderCardAsDigimon`: take the card at `stack_index` (which must be UNDER
    /// the top) of `host`'s stack and play it as a fresh battle-area Digimon, optionally
    /// `free`. No-panic: an out-of-range host/index is a no-op.
    ///
    /// A1: `host` is resolved via `find_field_instance` — BATTLE area FIRST (so the
    /// existing battle-host callers BT13-027/032/040/096 are unchanged), then the BREEDING area (the
    /// King Drasil breeding engine, BT13-019/110/112). The under-card is removed from whichever area
    /// the host was found in; the played card always enters the **battle** area. `trigger_on_play`
    /// (false ⇒ skip the played card's `[On Play]`, BT13-110 ＜Delay＞) and `then_grant` (grant the
    /// freshly-played instance a keyword for the duration, BT13-110 ＜Rush＞) mirror
    /// [`Op::PlayCardFromZone`]; `controller` is the EFFECT CONTROLLER (the "your/opponent's next
    /// turn" duration anchor for `then_grant`).
    #[allow(clippy::too_many_arguments)]
    /// Reports `Played(iid)` for the battle instance the under-card became, `Failed` for every
    /// no-op / blocked path (unknown host, bad index, play-locked, unknown or non-playable card
    /// type), so a counting caller (`Op::PlayUpToNNamedFromDigivolution`, Q4860 "as many as
    /// possible") never spends a slot on a play that didn't happen.
    pub(in crate::internals::sim) fn play_under_card_as_digimon(
        &mut self,
        host: Iid,
        stack_index: usize,
        payment: Payment,
        trigger_on_play: bool,
        then_grant: Option<KeywordGrant>,
        // NEW-9 (EX11-058): this play-from-under is the ＜Decode＞ reaction — threaded onto
        // `Event::AnyPlayed { by_decode }`. Only `decode_reaction`'s two call sites pass `true`.
        by_decode: bool,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        // A1: battle host FIRST (regression-safe for the existing callers), then breeding.
        let Some((p, zone, ix)) = self.find_field_instance(host) else {
            self.refuse(Some(host), FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        let from_zone = self
            .read_query(|r| r.is_field_digimon(host))?
            .then_some(PlayedFrom::DigivolutionCards);
        // Only a card beneath the top may be taken (the top stays as the host Digimon).
        let under_count = self.field_stack(p, zone, ix).len().saturating_sub(1);
        if stack_index >= under_count {
            self.refuse(Some(host), FailReason::NothingToActOn);
            return Ok(OpReport::Failed);
        }
        // M5 (BT8-097) + A3d (BT14-017): a locked player can't EFFECT-play a
        // Digimon — PEEK the under-card before removal and bail if a play-lock bars it (the card-aware
        // gate folds the player lock + the DP-threshold lock; a non-Digimon under-card is never
        // blocked). The host owner `p` is the would-be player ("play a card under one of YOUR
        // Digimon").
        let under_is_locked_digimon = self
            .field_stack(p, zone, ix)
            .get(stack_index)
            .and_then(StackCard::face_up)
            .cloned()
            // N6: the play's source is a card under a FIELD instance, not the trash.
            .map(|c| self.effect_play_is_blocked(p, &c, Zone::BattleArea))
            .transpose()?
            .unwrap_or(false);
        if under_is_locked_digimon {
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(OpReport::Failed);
        }
        let Some(source) =
            self.reserve_effect_play_card(p, ZoneId::Under(host, UnderPile::Stack), stack_index)
        else {
            self.refuse(Some(host), FailReason::NothingToActOn);
            return Ok(OpReport::Failed);
        };
        let Some(def) = self.registry.get(&source.card) else {
            self.return_failed_effect_play(source);
            self.refuse(Some(host), FailReason::Malformed);
            return Ok(OpReport::Failed);
        };
        if !matches!(
            def.card_type,
            CardType::Digimon | CardType::DigiEgg | CardType::Tamer
        ) {
            self.return_failed_effect_play(source);
            self.refuse(Some(host), FailReason::NotEligible);
            return Ok(OpReport::Failed);
        }
        let origin = if by_decode {
            entry::PlayOrigin::decode(from_zone)
        } else {
            entry::PlayOrigin::effect(from_zone)
        };
        let prepared = match self.prepare_effect_play(
            p,
            &source.card,
            Zone::BattleArea,
            origin,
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
        if prepared
            .amount
            .is_some_and(|amount| amount > 10 + crate::memory_from(&*self.game, p))
        {
            self.trash_or_remove_stack(p, prepared.preparation.under_cards);
            self.return_failed_effect_play(source);
            return Ok(OpReport::Failed);
        }
        if let Some(amount) = prepared.amount {
            self.pay_cost(p, amount)?;
        }
        let report =
            self.enter_prepared_effect_card(prepared, trigger_on_play, false, generation)?;
        if let Some(iid) = report.new_instance() {
            self.apply_then_grant(iid, then_grant);
        }
        Ok(report)
    }

    /// A4 / ST1-12 sec: place the revealed security `card` onto `owner`'s field for free
    /// (no play cost). A Digimon/DigiEgg/Tamer enters the battle area (an `[On Play]`
    /// fires); an Option is used + trashed. The card was already popped off the security
    /// stack by the caller and is NOT trashed.
    ///
    /// Reports `Played(iid)` for the instance the play minted — so a caller carrying a rider for
    /// "the Digimon this play created" (BT23-025) can name it — `Took` for an Option used, and
    /// `Failed` when a play lock routed the card to the trash instead (Q1774).
    pub(in crate::internals::sim) fn play_security_card_self(
        &mut self,
        card: &CardInstance,
        owner: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        if self.game.result.is_some() {
            return Ok(OpReport::Failed);
        }
        let Some(def) = self.registry.get(card) else {
            self.refuse(None, FailReason::Malformed);
            return Ok(OpReport::Failed);
        };
        // M5 (BT8-097) + A3d (BT14-017): a play-locked `owner` can't EFFECT-play a
        // Digimon — Q1774's exact case ("[Security] at the end of the battle, play this card" while
        // Crimson Blaze is live → the Digimon "is placed in the trash"). A CHECKED card was already
        // popped off the security stack by the caller, so route it to the trash here (§13-1-8-4)
        // instead of playing it; the `{Security}` self-play outside a check never reaches this line
        // with its card off the stack (`Sim::op_play_security_card_self` asks the lock first).
        // The card-aware gate folds the player lock + the DP-threshold lock (Digimon) AND
        // the Tamer lock (G-B `cant_play_tamer_by_effect`); only Option/DigiEgg plays pass freely.
        // N6: a security self-play's source zone is the security stack, never the trash.
        if self.effect_play_is_blocked(owner, card, Zone::Security)? {
            // Display fact: the prevented Digimon goes to the trash (named — already revealed).
            self.emit_security_card_fate(owner, card, Zone::Trash, None);
            let start = self.game.placements.len();
            self.insert_card(ZoneId::Trash(owner), usize::MAX, card.clone());
            self.publish_placements(start, PlacementCause::Rule, generation)?;
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(OpReport::Failed);
        }
        let entry =
            entry::PlayOrigin::effect(Some(PlayedFrom::Security)).declare(owner, card.clone());
        let mut played: Option<Iid> = None;
        match def.card_type {
            CardType::Digimon | CardType::DigiEgg | CardType::Tamer => {
                let preparation = PlayPreparation {
                    reduction: 0,
                    under_tamer: 0,
                    trash: 0,
                    under_cards: Vec::new(),
                    xros_material_count: None,
                };
                self.emit_security_card_fate(
                    owner,
                    card,
                    Zone::BattleArea,
                    Some(self.game.next_iid),
                );
                let entered =
                    self.enter_play_batch(vec![entry.ready(preparation, true, false)], generation)?;
                played = entered.first().copied();
            }
            CardType::Option => {
                for (box_i, eff) in def
                    .effects
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.is_use_main())
                {
                    if self.game.result.is_some() {
                        break;
                    }
                    let site =
                        RunSite::new(eff, None, Some(card.to_string()), owner, Event::TurnEnded);
                    let (outcome, _) = self.run_activated_at(
                        &site,
                        None,
                        Activation::PlayedOption { source: card },
                        EffectSource::effect(card, BoxIdx::Effect(box_i))
                            .acting_as(site.self_iid, None),
                    )?;
                    // ST13-14: tag the ops with this Option as the source (see ops.rs).
                    self.resolve_and_apply(outcome, &site, |sim, ops| {
                        sim.apply_effect_ops(
                            ops,
                            card,
                            BoxIdx::Effect(box_i),
                            site.self_iid,
                            owner,
                            generation,
                        )
                    })?;
                }
                if self.game.result.is_some() {
                    return Ok(OpReport::Failed);
                }
                self.emit_security_card_fate(owner, card, Zone::Trash, None);
                let start = self.game.placements.len();
                self.insert_card(ZoneId::Trash(owner), usize::MAX, card.clone());
                self.publish_placements(start, PlacementCause::Rule, generation)?;
            }
        }
        Ok(OpReport::play(played, true))
    }
}
