use super::*;

/// The currently checked card, borrowed only while its check-trigger window runs.
/// Replay rebuilds it from the same pop; no second copy is installed in a zone.
#[derive(serde::Serialize)]
pub(super) struct CheckedSecurity<'a> {
    card: &'a CardInstance,
    owner: Pid,
    pub(super) resolve: &'a mut SecResolve,
}

#[derive(Clone, serde::Serialize)]
pub(super) struct CheckedSecurityState {
    card: CardInstance,
    owner: Pid,
    resolve: SecResolve,
}

impl CheckedSecurityState {
    pub(super) fn card_reference(&self) -> crate::CardRefId {
        self.card.identity
    }
    pub(super) fn window(&mut self) -> CheckedSecurity<'_> {
        CheckedSecurity {
            card: &self.card,
            owner: self.owner,
            resolve: &mut self.resolve,
        }
    }
    pub(super) fn commit(self, checked: &mut CheckedSecurity<'_>) {
        *checked.resolve = self.resolve;
    }
}

impl CheckedSecurity<'_> {
    pub(super) fn fork(&self) -> CheckedSecurityState {
        CheckedSecurityState {
            card: self.card.clone(),
            owner: self.owner,
            resolve: self.resolve.clone(),
        }
    }
    pub(super) fn consumed_pending(&self, pe: &PendingEffect) -> bool {
        matches!(self.resolve, SecResolve::ConsumedNow)
            && matches!(&pe.event, Event::OwnSecurityCardChecked { owner, card }
                if *owner == self.owner && card == self.card)
    }
}

// The §13 flipped-security ＜Blast Digivolve＞ pick — which of your Digimon to digivolve
// into the revealed security card (was a bare `system(MayActivate)`).
use crate::decision::prompt::catalog::engine_sim_security::SECURITY_BLAST;

impl<'a> Sim<'a> {
    /// §13: the checking Digimon checks `security_check_count` cards (§16-4) from
    /// `defender`'s security stack, one at a time (§13-1-3), each ultimately trashed
    /// (§13-1-8-4). Per card: resolve its `[Security]` effect (§13-1-8-2), then — if it
    /// is a Digimon — a Security-Digimon battle (§13-1-8-3). Stops early if the checker
    /// left the battle area (§13-1-5) or security runs out. The count is re-read LIVE
    /// between checks (§16-4 / Q5296 — see the loop comment); the entry snapshot below
    /// only gates the once-per-invocation N2/N6 emissions.
    ///
    /// O3 [`SecResolve`] is the per-card fate decided by [`Self::run_security_effect`].
    pub(super) fn security_check(
        &mut self,
        attacker: Iid,
        defender: Pid,
    ) -> Result<(), NeedDecision> {
        let check_window = self.game.next_pending_sequence;
        let count = self.read_query(|r| r.security_check_count(attacker))?;
        // N2 (BT12-088): "when this Digimon checks an opponent's security" — emit ONCE per
        // security-check invocation (NOT per checked card), keyed to the checker. Enqueued as PENDING
        // (§15-8-3) so it resolves after the card's [Security] effects, BEFORE its battle
        // (Q2222). Q2220: the ≥10000-DP gate is read when the trigger ACTIVATES, not now. Guarded by a
        // real check (count > 0 and the checker present), so a no-check attack emits nothing.
        if count > 0 && self.find_instance(attacker).is_some() {
            let owner = self
                .find_instance(attacker)
                .map(|(p, _)| p)
                .unwrap_or(defender);
            // N6 (BT20-005/052/055): "checks FACE-UP security cards" — peek the top `count`
            // cards (the tail is the §13 check side) BEFORE any is popped; `face_up` = at least one of
            // the to-be-checked cards is ALREADY face up. The self-trigger BT20-005 gates on it in its
            // `run`; the board broadcast below fires ONLY when it is true.
            let face_up = self.game.players[defender]
                .security
                .iter()
                .rev()
                .take(count as usize)
                .any(|s| s.faceup);
            self.emit_trigger(
                Event::SecurityChecked {
                    attacker,
                    owner,
                    face_up,
                },
                0,
            )?;
            // N6 board observer: "[Your Turn] when YOUR Digimon check face-up security cards, …" on a
            // SEPARATE instance (BT20-052/055). Subject-keyed `SecurityChecked` never reaches it, so a
            // bespoke owner-board sweep does — fired only on a face-up check.
            self.enqueue_security_checked_observers(attacker, owner, face_up, 0)?;
        }
        // Q5296 (BT23-035) / §16-4 "modifies count as soon as applied": the check bound is re-read
        // LIVE from `security_check_count` before every check — ＜Security A. +1＞ GAINED mid-attack
        // (e.g. the checker's own [When Security Removed] reactor firing off its ＜Barrier＞ trash)
        // grants ADDITIONAL checks, and a mid-attack REDUCTION stops further checks (checks already
        // performed count against the new total; they are never "un-checked"). Terminates: every
        // iteration pops one of the defender's security cards.
        let mut checks_done: u32 = 0;
        while self.game.result.is_none()
            && self.fault.get().is_none()
            && checks_done < self.read_query(|r| r.security_check_count(attacker))?
        {
            if self.find_instance(attacker).is_none() {
                break; // §13-1-5: the checker left the battle area
            }
            let Some(return_at) = self.game.players[defender].security.len().checked_sub(1) else {
                break;
            };
            self.probe_scan_card(ZoneId::Security(defender), return_at)?;
            self.disclose_cards(ZoneId::Security(defender), &[return_at], Recipients::Public)?;
            let Some(sec) = self.pop_security_card(defender) else {
                break; // security exhausted mid-check
            };
            checks_done = checks_done.saturating_add(1);
            // §13-1-6: the checked card is removed whatever its face; a face-up card simply
            // leaves (its M8 face-up flag drops with it — no special casing).
            let original = sec.clone();
            let card = sec.card;
            // M-C §13-1-6 / §15-14-5: the checked card is removed from the security stack (popping
            // it IS the removal — its later fate, trashed/played/returned, doesn't double-count).
            // Enqueue the `WhenSecurityRemoved` trigger; it resolves as a PENDING effect at this
            // card's `settle()` below (§15-4), never re-entering the check loop synchronously.
            self.emit_trigger(
                Event::SecurityRemoved {
                    cause: SecurityRemovalCause::Check,
                    players: vec![defender],
                },
                0,
            )?;
            self.enqueue_own_security_check_reactors(&card, defender)?;
            self.events.push(ClientEvent::SecurityChecked {
                attack_id: self.current_attack_id(),
                player: defender,
                revealed: CardRef::named(card.number().clone()),
            });
            // §13-1-8-2 / §15-16: a revealed `[Security]` effect activates immediately and
            // decides the revealed card's fate (O3 three-state, see [`SecResolve`]).
            // ST13-05 Durandamon: while [RagnaLoardmon], the CHECKER doesn't activate the
            // [Security] effects of Option cards it checks — skip the effect; the Option is still
            // trashed normally (§13-1-8-4). DUAL counts as Option here; its battle remains (Q7101–Q7103).
            let card_is_option = self
                .registry
                .get(&card)
                .is_some_and(CardFacts::is_option_card);
            let suppress_option_sec =
                card_is_option && self.suppresses_checked_option_security(attacker)?;
            // A revealed Option's `[Security]` effect was really skipped.
            #[cfg(test)]
            if suppress_option_sec {
                let checker_owner = self.find_instance(attacker).map(|(p, _)| p);
                crate::state::note_rule_lock(self.game, self.registry, |lock, holder| {
                    checker_owner == Some(holder)
                        && matches!(lock, RuleLock::OpponentOptionSecurity)
                });
            }
            // M5 (EX3-073 IF:FM): "none of your opponent's [Security] effects can activate
            // for the turn" — when the attacker's owner is the suppressor, EVERY revealed security
            // card's [Security] effect is skipped (Digimon/Tamer/Option alike). A revealed Security
            // Digimon still fights the §13-1-8-3 battle below (that is a §14 battle, not a [Security]
            // effect), because `SecResolve::Trash` is not `ConsumedNow`.
            let attacker_owner = self.find_instance(attacker).map(|(p, _)| p);
            let suppress_all_sec =
                attacker_owner.is_some_and(|o| self.game.security_effects_suppressed_by == Some(o));
            let mut resolve = if suppress_option_sec || suppress_all_sec {
                SecResolve::Trash
            } else {
                self.run_security_effect(&card, defender, attacker, When::Security)?
            };
            if self.game.result.is_some() || self.fault.get().is_some() {
                if self.game.result.is_some() {
                    self.finalize_terminal_checked_security(defender, return_at, original.clone());
                }
                return Ok(());
            }
            // Q2221: the owner's checked-card reactors share the pending order with
            // the checker's effects and SecurityRemoved, after the immediate Security
            // effects and before battle. The marker's actual fate stays local to this card.
            self.settle_after(
                Some(check_window),
                Some(&mut CheckedSecurity {
                    card: &card,
                    owner: defender,
                    resolve: &mut resolve,
                }),
            )?;
            if self.game.result.is_some() || self.fault.get().is_some() {
                if self.game.result.is_some() {
                    self.finalize_terminal_checked_security(defender, return_at, original.clone());
                }
                return Ok(());
            }
            // §13-1-8-3 / §14: a revealed Digimon card is a Security Digimon and battles the
            // checker (if it's still present), UNLESS it was consumed immediately (A4/M3 skip
            // the battle entirely). §14-2-3 the Security Digimon is NEVER deleted (only trashed
            // by the check), so only the checker can die; §16-9 `<Jamming>` spares the checker.
            // A5: the Security Digimon's DP includes the defender's active `security_buffs`.
            if !matches!(resolve, SecResolve::ConsumedNow)
                && let Some(sd_base) = self
                    .registry
                    .get(&card)
                    .filter(|d| d.card_type == CardType::Digimon)
                    .and_then(|d| d.dp.raw())
            {
                let sd_dp = sd_base + self.security_dp_bonus(defender)?;
                // Display-only: name the revealed card the checker is battling, so a
                // mid-battle pause (a would-be-deleted prevent gate) can say WHAT is
                // happening. A pause keeps it set on the discarded draft; the completed
                // battle clears it below.
                self.game.current_security_battle = Some(card.number().clone());
                if self.find_instance(attacker).is_some() {
                    // §13-1-8-3 is a §14 battle: include battle-only DP (opponent = the
                    // Security Digimon, which has no digivolution cards ⇒ `None`).
                    let atk_dp = self.battle_dp(attacker, None)?;
                    // Record the comparison itself, not just who is fighting. A
                    // prevent gate raised by this battle is a "pay to survive?" question, and
                    // `sd_dp` above already folded in the defender's `security_buffs` — a
                    // frontend reading printed DP would show the wrong number here.
                    self.game.current_security_battle_dp = Some(SecurityBattleDp {
                        attacker: atk_dp,
                        security: sd_dp,
                    });
                    let jamming =
                        self.read_query(|reader| reader.has_keyword(attacker, Property::Jamming))?;
                    if atk_dp <= sd_dp && !jamming {
                        // §14-2-1/-2 checker loses/ties: a battle deletion (no effect player/source).
                        self.delete(attacker, Cause::Battle, None, None, 0)?;
                    } else if atk_dp > sd_dp {
                        // D1 (Q6283): winning the §13-1-8-3 battle against a
                        // Security Digimon IS a battle win — the "wins a battle" family
                        // (`When::WhenBattleWinDetermined`) fires here too. §14-2-3 the
                        // Security Digimon is never deleted, so the older actual-deletion
                        // `Event::WonBattle` family stays silent (§16-7 "not vs Security
                        // Digimon" ＜Piercing＞ carve-out likewise untouched — this path
                        // never calls `Sim::battle`). The winner (the checker) survived
                        // by construction: a strict DP win is never deleted here.
                        // No `loser`: §13-1-8-3's loser is a Security Digimon, a security
                        // card with no `Instance`/`Iid` to name (`Player::security_buffs`
                        // exists for the same reason).
                        let event = Event::BattleWinDetermined {
                            winner: attacker,
                            loser: None,
                        };
                        self.emit_trigger(event.clone(), 0)?;
                        self.enqueue_battle_win_determined_observers(&event, 0)?;
                    }
                }
                self.game.current_security_battle = None;
                self.game.current_security_battle_dp = None;
            }
            if self.game.result.is_some() || self.fault.get().is_some() {
                if self.game.result.is_some() {
                    self.finalize_terminal_checked_security(defender, return_at, original.clone());
                }
                return Ok(());
            }
            // M7 (BT6-056 Chikurimon / BT6-111 Alphamon): "[Security] at the end of the
            // battle, …" effects resolve NOW — after the §13-1-8-3 Security-Digimon battle above,
            // before the §13-1-8-4 fate (Q1449/Q1495). Their ops (＜De-Digivolve＞, the restriction)
            // apply post-battle, and an `Op::ReturnThisSecurityCard` add-to-hand consumes the card
            // (suppressing the trash). A card consumed at reveal (A4/M3) or a suppressed-Option
            // security is skipped.
            // M5 (EX3-073): "none of your opponent's [Security] effects can activate" covers
            // BOTH timing windows — the at-reveal `When::Security` (gated above) AND this at-battle-end
            // `When::SecurityEndOfBattle`, so `suppress_all_sec` skips it too.
            if !suppress_option_sec
                && !suppress_all_sec
                && !matches!(resolve, SecResolve::ConsumedNow)
            {
                let eob =
                    self.run_security_effect(&card, defender, attacker, When::SecurityEndOfBattle)?;
                // Any non-default end-of-battle fate (ConsumedNow / PlayAfterBattle /
                // DigivolveAfterBattle) overrides the reveal-pass fate; a `Trash`
                // (the default — the EOB effect emitted only general ops) leaves `resolve` as the
                // reveal pass set it, so an at-reveal play/digivolve fate is never clobbered.
                if !matches!(eob, SecResolve::Trash) {
                    resolve = eob;
                }
            }
            if self.game.result.is_some() || self.fault.get().is_some() {
                if self.game.result.is_some() {
                    self.finalize_terminal_checked_security(defender, return_at, original.clone());
                }
                return Ok(());
            }
            match resolve {
                // A4/M3: already played to field / returned to hand — neither battled nor
                // trashed (the §13-1-8-4 trash is suppressed).
                SecResolve::ConsumedNow => {}
                // O3 (ST7-06): the Security Digimon fought above; now play it for free instead
                // of trashing it ("at the end of the battle, play this card"), firing [On Play].
                SecResolve::PlayAfterBattle { by, delete_by } => {
                    let played = self
                        .apply_with_placements(PlacementCause::Effect(by), 0, |sim| {
                            sim.play_security_card_self(&card, defender, 0)
                        })?
                        .new_instance();
                    // (BT23-025): the rider rides the instance this play REALLY made.
                    // A play the lock trashed instead returns `None`, so nothing is scheduled.
                    if let (Some(by), Some(iid)) = (delete_by, played) {
                        self.game.pending_eot_deletes.push(PendingEotDelete {
                            expires_turn: None,
                            iid,
                            // The deletion's acting player is the security's owner —
                            // the same player whose `[Security]` effect asked for the play.
                            by_player: Some(defender),
                            by: Some(*by),
                        });
                    }
                }
                // A9 (ST17-13 Magnamon): the Security Digimon fought above; now the defender MAY
                // digivolve one of their field Digimon INTO this card for free (requirements still
                // enforced). If no one does, the card is trashed (§13-1-8-4) — handled inside.
                SecResolve::DigivolveAfterBattle { by } => {
                    self.apply_with_placements(PlacementCause::Effect(by), 0, |sim| {
                        sim.digivolve_into_security_card(card, defender)
                    })?;
                }
                // §13-1-8-4: the revealed security card goes to the trash. Display fact:
                // named — SecurityChecked already made the card public.
                SecResolve::Trash => {
                    self.emit_security_card_fate(defender, &card, Zone::Trash, None);
                    let start = self.game.placements.len();
                    self.insert_card(ZoneId::Trash(defender), usize::MAX, card);
                    self.publish_placements(start, PlacementCause::Rule, 0)?;
                }
            }
            if self.game.result.is_some() {
                self.finalize_terminal_checked_security(defender, return_at, original);
                return Ok(());
            }
            self.settle_after(Some(check_window), None)?; // this check's descendants, before the next card
        }
        Ok(())
    }

    fn finalize_terminal_checked_security(&mut self, owner: Pid, index: usize, original: SecCard) {
        if self.game.owns_physical_card(&original.card) {
            return;
        }
        self.insert_security_card(owner, index, original);
        self.decisions
            .information
            .remember(ZoneId::Security(owner), index, KnownIdentity::PUBLIC);
    }

    /// Queue owner-field Top / installed observers alongside the other check triggers.
    fn enqueue_own_security_check_reactors(
        &mut self,
        card: &str,
        defender: Pid,
    ) -> Result<(), NeedDecision> {
        let Some(player) = self.game.players.get(defender) else {
            return Ok(());
        };
        let event = Event::OwnSecurityCardChecked {
            owner: defender,
            card: card.to_owned(),
        };
        let mut pending = Vec::new();
        for inst in &player.battle {
            self.scan_instance_for_when(
                inst,
                When::WhenOwnSecurityChecked,
                defender,
                &event,
                0,
                &mut pending,
            );
        }
        self.queue_effects(pending)?;

        Ok(())
    }

    pub(super) fn run_window_pending(
        &mut self,
        pe: &PendingEffect,
        gate: Option<bool>,
        checked: Option<&mut CheckedSecurity<'_>>,
    ) -> Result<(), NeedDecision> {
        if pe.processing.is_some() || !matches!(pe.kind, PendingKind::Effect) {
            self.loop_execution.record(|| {
                let mut pending = pe.clone();
                pending.sequence = 0;
                pending.generation = 0;
                pending.prior_position = None;
                let reference =
                    pending
                        .anchor
                        .and_then(ZoneAnchor::slot)
                        .and_then(|(zone, index)| {
                            super::zone_exit::card_ref_at(self.game, zone, index)
                        });
                if pending
                    .anchor
                    .is_some_and(|anchor| !matches!(anchor, ZoneAnchor::Departed))
                    && reference.is_none()
                {
                    return Err(crate::internals::loop_references::Uncertified);
                }
                pending.anchor = pending.anchor.map(ZoneAnchor::without_position);
                super::loop_execution::ExecutionFact::from_value(
                    super::loop_execution::FactKind::Keyword,
                    &(pending, reference),
                )
            });
        }

        // §15-4-5: descendants of the activated effect precede the waiting batch.
        let mut processing = pe.clone();
        processing.generation = processing.generation.saturating_add(1);
        let pe = &processing;
        if let Some(checked) = checked
            && matches!(&pe.event, Event::OwnSecurityCardChecked { owner, card }
                if *owner == checked.owner && card == checked.card)
        {
            return self.run_checked_effect_gated(pe, gate, checked);
        }
        self.run_effect_gated(pe, gate)
    }

    pub(super) fn apply_checked_reactor_ops(
        &mut self,
        ops: Vec<Op>,
        source: EffectSource<'_>,
        pe: &PendingEffect,
        checked: &mut CheckedSecurity<'_>,
    ) -> Result<Applied, NeedDecision> {
        self.apply_sequence_with(
            ops,
            Some(source),
            pe.controller,
            pe.generation,
            |sim, op| {
                if matches!(op, Op::PlayThisSecurityCard) {
                    #[cfg(test)]
                    crate::trace::record(
                        "OP",
                        Some(&format!("{}#{}", pe.source, pe.effect_idx)),
                        &op,
                    );
                    if matches!(checked.resolve, SecResolve::ConsumedNow) {
                        Ok(OpReport::Failed)
                    } else {
                        let report = sim.play_security_card_self(
                            checked.card,
                            checked.owner,
                            pe.generation,
                        )?;
                        if sim.game.result.is_none() || sim.game.owns_physical_card(checked.card) {
                            *checked.resolve = SecResolve::ConsumedNow;
                        }
                        Ok(report)
                    }
                } else {
                    sim.apply_op(op, Some(source), pe.controller, pe.generation)
                }
            },
        )
    }

    /// A9 (ST17-13 Magnamon `[Security]`): "at the end of the battle, 1 of your Digimon may
    /// digivolve into THIS card without paying the digivolution cost." Offers the defender each of
    /// their field Digimon whose top satisfies one of `card`'s printed digivolution lines (§16-26:
    /// the cost is waived, the requirements are not — reusing the ＜Blast Digivolve＞ source query),
    /// optionally picks one, and digivolves the loose `card` onto it for FREE via the shared
    /// `do_digivolve_stack` (so the §8-1-3 draw + `[When Digivolving]` fire). Declined / no eligible
    /// source → the revealed card is trashed (§13-1-8-4). The card was already popped off the
    /// security stack by the caller.
    fn digivolve_into_security_card(
        &mut self,
        card: CardInstance,
        defender: Pid,
    ) -> Result<(), NeedDecision> {
        let sources = self.read_query(|reader| reader.blast_digivolve_sources(defender, &card))?;
        if let Some(target) = self.choose_optional_labeled(
            defender,
            sources,
            PickIntent::MayActivate,
            None,
            &card,
            &SECURITY_BLAST,
        )? {
            // §16-26-style: cost waived (free), requirements already checked by the source query.
            // A4: a `[Security]` "digivolve into this card" is an effect digivolve.
            self.emit_security_card_fate(defender, &card, Zone::BattleArea, Some(target));
            self.do_digivolve_stack(defender, card.clone(), target, false, true, false, 0)?;
        } else {
            self.emit_security_card_fate(defender, &card, Zone::Trash, None);
            let start = self.game.placements.len();
            self.insert_card(ZoneId::Trash(defender), usize::MAX, card); // §13-1-8-4
            self.publish_placements(start, PlacementCause::Rule, 0)?;
        }
        Ok(())
    }

    /// The active DP bonus on `player`'s Security Digimon (§13-1-8-3): the one-shot
    /// `Op::ModifySecurityDp` buffs (A5, Σ `security_buffs`) PLUS the continuous
    /// `CardDef::security_mods` granted by `player`'s field cards (M2 — e.g. a Tamer's
    /// "[Opponent's Turn] your Security Digimon get +2000 DP"). The single place
    /// Security-Digimon DP is summed.
    pub(super) fn security_dp_bonus(&mut self, player: Pid) -> Result<i32, NeedDecision> {
        let one_shot: i32 = self.game.players[player]
            .security_buffs
            .iter()
            .map(|b| b.delta)
            .sum();
        Ok(one_shot + self.continuous_security_bonus(player)?)
    }

    /// M2 + W4: Σ active [`CardDef::security_mods`] that land on `defender`'s Security Digimon —
    /// scanning BOTH players' field cards (each instance's top + digivolution cards), gated by
    /// `active_at`/`turn` like a [`Persistent`] (turn relative to the SOURCE's controller). A mod
    /// on source-controller `src`'s field targets `defender` iff `(src == defender &&
    /// side == Yours)` (M2 ST3-12 own-security buff) OR `(src == 1-defender && side == Opponents)`
    /// (W4 ST19-03/08 opponent-security debuff).
    pub(super) fn continuous_security_bonus(&mut self, defender: Pid) -> Result<i32, NeedDecision> {
        self.read_query(|r| r.continuous_security_bonus(defender))
    }

    /// §13-1-8-2 / §15-16: run a revealed security card's `[Security]` effect(s)
    /// immediately (no pending, §15-4 precedence). Controller = the security stack's
    /// owner (`defender`); the event carries the `attacker` so the effect can reference
    /// "the attacking Digimon". (The card is not a field instance → `self_iid` is None.)
    /// Returns how the revealed card should be resolved (see [`SecResolve`]): trashed
    /// normally, consumed immediately ([`Op::PlayThisSecurityCard`] A4 /
    /// [`Op::ReturnThisSecurityCard`] M3), or played AFTER the §13-1-8-3 battle
    /// ([`Op::PlayThisSecurityCardEndOfBattle`] O3, ST7-06).
    ///
    /// `when_filter` selects WHICH `[Security]` boxes run: `When::Security` for the at-reveal
    /// effects (called before the §13-1-8-3 battle) and `When::SecurityEndOfBattle` for the
    /// "at the end of the battle" effects (M7 — called after the battle by `security_check`).
    pub(super) fn run_security_effect(
        &mut self,
        card: &CardInstance,
        defender: Pid,
        attacker: Iid,
        when_filter: When,
    ) -> Result<SecResolve, NeedDecision> {
        let Some(def) = self.registry.get(card) else {
            return Ok(SecResolve::Trash);
        };
        let security_descendants = self.game.next_pending_sequence;
        let mut resolve = SecResolve::Trash;
        for (box_i, eff) in def.effects.iter().enumerate() {
            if self.game.result.is_some() {
                break;
            }
            if eff.when != when_filter {
                continue;
            }
            // §15-14-1 is PER COPY: each checked security card is a distinct physical
            // copy checked at most once, so a `[Security]` effect just fires (no
            // game-wide `used_once` dedup — that would wrongly key two copies of the
            // same card number together).
            // The `Attacking` event is reused only as a carrier so a `[Security]` effect can
            // reference "the attacking Digimon"; `target` is unread here (the attack is on
            // the player during a security check).
            let site = RunSite::new(
                eff,
                None,
                Some(card.to_string()), // the security card is the effect's display source
                defender,
                Event::Attacking {
                    iid: attacker,
                    target: AttackTarget::Player,

                    facts: self.capture_card_at_event(attacker)?,
                },
            );
            let site = site.deferred();
            let (outcome, _) = self.run_activated_at(
                &site,
                None,
                Activation::Security {
                    source: card,
                    index: box_i,
                    timing: when_filter,
                },
                EffectSource::effect(card, BoxIdx::Effect(box_i)).acting_as(site.self_iid, None),
            )?;
            // The marker interpretation below serves step 1 and every `Then` step
            // alike (a `[Security]` two-step effect reads its step-1 report like any other).
            self.resolve_and_apply(outcome, &site, |sim, ops| {
                sim.apply_security_ops(ops, card, box_i, defender, &mut resolve)
            })?;
            self.finish_site(&site, Ok(()))?;
            if self.game.result.is_some() {
                break;
            }
            self.settle_after(Some(security_descendants), None)?;
            if self.game.result.is_some() || self.fault.get().is_some() {
                break;
            }
        }
        Ok(resolve)
    }

    /// One `[Security]` op batch of the revealed `card`, applied op by op (each op its own frame,
    /// as it always was): self-placement markers are consumed here (they name what
    /// happens to the revealed card — `resolve`), every other op applies normally with the card as
    /// its source. Each marker retains its original report index; immediate placements
    /// report the actual instance before the next op or continuation runs.
    fn apply_security_ops(
        &mut self,
        ops: Vec<Op>,
        card: &CardInstance,
        box_i: usize,
        defender: Pid,
        resolve: &mut SecResolve,
    ) -> Result<Applied, NeedDecision> {
        let mut applied = Applied::from_reports(Vec::new());
        for op in ops {
            if self.game.result.is_some() {
                break;
            }
            let by = self.capture_effect_event(
                EffectSource::effect(card.number(), BoxIdx::Effect(box_i)),
                defender,
            )?;
            let start = self.game.placements.len();
            // Self-placement variants below are consumed HERE and never reach `apply_op`;
            // only `other =>` routes onward. Without this, a card whose `[Security]` box
            // emits nothing else reads as "the engine never ran this effect".
            #[cfg(test)]
            crate::trace::record("OP", Some(&format!("{card}#{box_i}")), &op);
            match op {
                Op::PlayThisSecurityCard
                | Op::ReturnThisSecurityCard
                | Op::PlaceThisOptionInBattle
                | Op::LinkThisCard { .. }
                    if matches!(resolve, SecResolve::ConsumedNow) =>
                {
                    applied.push(OpReport::Failed);
                }
                Op::PlayThisSecurityCard => {
                    // A4: play the revealed card itself to the defender's field for
                    // free (§7-1), by its card type — suppress the §13-1-8-4 trash. The
                    // play's own report is the marker's (Q1774: a locked play trashes the
                    // card and is not a play; otherwise it names the instance).
                    let report = self.play_security_card_self(card, defender, 0)?;
                    if self.game.result.is_none() || report.took() {
                        *resolve = SecResolve::ConsumedNow;
                    }
                    applied.push(report);
                }
                Op::ReturnThisSecurityCard => {
                    // M3: add the revealed card to its owner's hand instead of
                    // trashing it — suppress the §13-1-8-4 trash. Display fact:
                    // named — the check already made the card public.
                    self.emit_security_card_fate(defender, card, Zone::Hand, None);
                    self.insert_known_card(
                        ZoneId::Hand(defender),
                        usize::MAX,
                        card.clone(),
                        KnownIdentity::PUBLIC,
                    );
                    // M10 (BUG 2): the `[Security]` effect added a card to the defender's
                    // hand (Q1658) — fire `When::CardAddedToHand` for the defender. Like the
                    // other security-check emits (`SecurityRemoved`, the battle delete) this
                    // resolves as a PENDING effect at this card's `settle()` (generation 0).
                    self.enqueue_card_added_to_hand_triggers(defender, 1, 0)?;
                    *resolve = SecResolve::ConsumedNow;
                    applied.push(OpReport::Took);
                }
                Op::PlayThisSecurityCardEndOfBattle => {
                    // O3 (ST7-06): defer the play to AFTER the §13-1-8-3 battle — don't
                    // act now. An immediate consumption (A4/M3) takes precedence if both
                    // somehow appear (the card would already be off the stack).
                    //
                    // What the re-marking below guarantees, exactly: a
                    // `DeleteThisSecurityCardAtEndOfTurn` rider already recorded IN THIS
                    // `run_security_effect` call survives a second `PlayThisSecurityCardEndOfBattle`
                    // in the same call (a later box of the same timing window, or a repeat within one
                    // box) — `resolve` is this call's local, so the carry-over is all it can reach.
                    // It does NOT span the two windows: `security_check` runs the `When::Security`
                    // pass and the `When::SecurityEndOfBattle` pass as separate calls, each starting
                    // from `SecResolve::Trash`, and any non-`Trash` end-of-battle result REPLACES the
                    // reveal-pass one wholesale. A card that asked for the deferred play from a
                    // `When::Security` box AND again from a `When::SecurityEndOfBattle` box would
                    // therefore lose the rider. No card does: all 39 files emitting this op declare
                    // only `When::Security` boxes, the 5 files with a `When::SecurityEndOfBattle` box
                    // emit neither this op nor the rider, and BT23-025 is the sole rider user. Watch
                    // this if a card ever combines the two windows — carrying the flag across them
                    // means threading it into `security_check`'s override, not this local.
                    if !matches!(resolve, SecResolve::ConsumedNow) {
                        let delete_by = match resolve {
                            SecResolve::PlayAfterBattle { delete_by, .. } => delete_by.clone(),
                            _ => None,
                        };
                        *resolve = SecResolve::PlayAfterBattle {
                            by: by.clone(),
                            delete_by,
                        };
                    }
                    applied.push(OpReport::Took);
                }
                Op::DeleteThisSecurityCardAtEndOfTurn => {
                    // (BT23-025): "At turn end, delete this Digimon" — the one the
                    // deferred play is about to create. Record it against the play instead of
                    // forecasting its iid; `security_check` applies it to the instance the play
                    // really mints, so a play the §13-1-8 lock routed to the trash (Q1774) leaves
                    // nothing scheduled. Without that play marker there is no "this Digimon".
                    if let SecResolve::PlayAfterBattle { delete_by, .. } = resolve {
                        *delete_by = Some(Box::new(self.capture_effect_event(
                            EffectSource::effect(card.number(), BoxIdx::Effect(box_i)),
                            defender,
                        )?));
                    }
                    applied.push(OpReport::Took);
                }
                Op::PlaceThisOptionInBattle => {
                    // Place at the printed step, not at the outer check's final fate.
                    let Some(iid) = self.enter_option_in_battle(defender, card.clone(), 0)? else {
                        applied.push(OpReport::Failed);
                        return Ok(applied);
                    };
                    self.emit_security_card_fate(defender, card, Zone::BattleArea, Some(iid));
                    *resolve = SecResolve::ConsumedNow;
                    applied.push(OpReport::Played(iid));
                }
                Op::LinkThisCard { target } => {
                    let report = self.link_resolving_card(card, defender, target, 0)?;
                    if report.took() {
                        *resolve = SecResolve::ConsumedNow;
                        let destination = match self.find_field_instance(target) {
                            Some((_, FieldZone::Breeding, _)) => Zone::Breeding,
                            _ => Zone::BattleArea,
                        };
                        self.emit_security_card_fate(defender, card, destination, Some(target));
                    }
                    applied.push(report);
                }
                Op::DigivolveThisSecurityCard => {
                    // A9 (ST17-13 Magnamon): defer to AFTER the §13-1-8-3 battle — then a
                    // field Digimon may digivolve into this card for free. Immediate
                    // consumption (A4/M3) takes precedence if it somehow also appeared.
                    if !matches!(resolve, SecResolve::ConsumedNow) {
                        *resolve = SecResolve::DigivolveAfterBattle { by: by.clone() };
                    }
                    applied.push(OpReport::Took);
                }
                // ST13-14: a security card's `[Security]` op is the defender's effect —
                // thread `source = card` so `Immunity::OpponentDigimonEffects` can recognise
                // it (a Digimon security card is a Digimon source).
                other => applied.extend(self.apply_effect_ops(
                    vec![other],
                    card,
                    BoxIdx::Effect(box_i),
                    None,
                    defender,
                    0,
                )?),
            }
            if self.game.result.is_none() {
                self.publish_placements(start, PlacementCause::Effect(by), 0)?;
            }
        }
        Ok(applied)
    }

    /// Q5435: effect-trash triggers share the ordinary pending-effect order.
    pub(super) fn enqueue_security_effects_from_trash(
        &mut self,
        owner: Pid,
        trash_index: usize,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        let Some(card) = self
            .game
            .players
            .get(owner)
            .and_then(|p| p.trash.get(trash_index))
            .cloned()
        else {
            return Ok(());
        };
        let Some(def) = self
            .registry
            .get(&card)
            .filter(|d| d.security_effects_on_effect_trash)
        else {
            return Ok(());
        };
        for (effect_idx, effect) in def.effects.iter().enumerate() {
            if effect.when != When::Security {
                continue;
            }
            self.queue_pending(PendingEffect {
                display_grant: None,
                processing: None,
                prior_position: None,
                origin: Some(EffectOrigin::Card(card.identity)),
                sequence: 0,
                iid: None,
                source: card.number().clone(),
                effect_idx,
                controller: owner,
                event: Event::SecurityRemoved {
                    cause: SecurityRemovalCause::EffectTrash,
                    players: vec![owner],
                },
                generation,
                owned_scan: false,
                added_timing: None,
                granter: None,
                granted_source: None,
                anchor: Some(ZoneAnchor::Trash {
                    owner,
                    ix: trash_index,
                }),
                kind: PendingKind::Effect,
            })?;
        }
        Ok(())
    }

    /// The [`Op::PlaySecurityCardSelf`] arm of [`Sim::apply_op`] (BT20-052/055): play the
    /// security card at `(player, index)` to its owner's field for free, OUTSIDE a check (the
    /// `{Security}[End of Opponent's Turn]` self-play). Pops the card, then routes through the
    /// shared self-play path so the `[On Play]` broadcasts match a normal security play.
    ///
    /// The play lock is asked BEFORE the card is popped. Q1774's "place it in the trash instead"
    /// belongs to the §13-1-8 CHECK, where the card has already left the stack and §13-1-8-4 has
    /// to put it somewhere. This card was never checked, so nothing takes it out of the stack at
    /// all: §15-1-3 (a prohibition beats the permission that would have moved it) leaves it
    /// exactly where it was.
    ///
    /// Face state is NOT the reason, because the callers do not agree on it: EX6-030 and EX6-068
    /// search the whole stack and may name a FACE-DOWN card, and a barred play leaves that one in
    /// place too. §15-14-5 ("face up in the security stack") is what lets the four `{Security}`
    /// printings that play THEMSELVES — BT20-052, BT20-055, EX11-041, EX11-043 — activate from
    /// there at all; it is not what keeps a barred card home.
    pub(super) fn op_play_security_card_self(
        &mut self,
        player: Pid,
        index: usize,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        self.probe_read_card(ZoneId::Security(player), index)?;
        let Some(peek) = self
            .game
            .players
            .get(player)
            .and_then(|pl| pl.security.get(index))
            .map(|s| s.card.clone())
        else {
            let reason = if self.game.players.get(player).is_none() {
                FailReason::Malformed
            } else {
                FailReason::Gone
            };
            self.refuse(None, reason);
            return Ok(OpReport::Failed);
        };
        // N6: this play's source zone is the security stack, never the trash.
        if self.effect_play_is_blocked(player, &peek, Zone::Security)? {
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(OpReport::Failed); // the card stays in the security stack
        }
        let known = self
            .decisions
            .information
            .capture(self.game, ZoneId::Security(player), index);
        let Some(original) = self.remove_security_card(player, index) else {
            self.refuse(None, FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        let card = original.card.clone();
        let report = self.play_security_card_self(&card, player, generation)?;
        if self.game.result.is_some() {
            if !self.game.owns_physical_card(&card) {
                self.insert_security_card(player, index, original);
                if let Some(known) = known {
                    self.decisions
                        .information
                        .remember(ZoneId::Security(player), index, known);
                }
            }
            return Ok(OpReport::Failed);
        }
        // Q6240: entry and security removal are simultaneous; include the new card.
        self.emit_trigger(
            Event::SecurityRemoved {
                players: vec![player],
                cause: SecurityRemovalCause::EffectOtherRemoval,
            },
            generation,
        )?;
        Ok(report)
    }

    pub(super) fn emit_security_card_fate(
        &mut self,
        player: Pid,
        card: &str,
        to: Zone,
        to_iid: Option<Iid>,
    ) {
        self.events.push(ClientEvent::SecurityCardMoved {
            attack_id: self.current_attack_id(),
            player,
            card: card.to_string(),
            to,
            to_iid,
        });
    }

    /// ST13-05 Durandamon inherited: whether the CHECKER `iid` currently suppresses the
    /// `[Security]` effects of Option cards it checks. TWO sources, both read here so the single
    /// `security_check` gate covers both:
    /// * the per-checker [`Modifier::SuppressCheckedOptionSecurity`] (a granted "this checker doesn't
    ///   activate the checked Option's [Security]" — ST13-05's while-[RagnaLoardmon] persistent), and
    /// * E3 (BT12-112): a board-wide [`RuleLock::OpponentOptionSecurity`] aura on the
    ///   checker's CONTROLLER's side ("[Your Turn] all of your opponent's Option [Security] effects
    ///   don't activate"). One-sided (`holder != checker_owner`), so it suppresses the OPPONENT's
    ///   Option security while the holder is the one checking.
    pub(super) fn suppresses_checked_option_security(
        &mut self,
        iid: Iid,
    ) -> Result<bool, NeedDecision> {
        self.read_query(|r| r.suppresses_checked_option_security(iid))
    }
}

impl Reader<'_> {
    pub(super) fn continuous_security_bonus(&self, defender: Pid) -> i32 {
        if defender >= self.game.players.len() {
            return 0;
        }
        let mut sum = 0;
        for src in 0..self.game.players.len() {
            for inst in &self.game.players[src].battle {
                crate::state::for_each_stack_effect_set(
                    &inst.stack,
                    self.registry,
                    self.game.turn,
                    src,
                    inst.iid,
                    |def, loc, _| {
                        for sm in def.security_mods() {
                            let targets_defender = match sm.side {
                                SecuritySide::Yours => src == defender,
                                SecuritySide::Opponents => src == 1 - defender,
                            };
                            if targets_defender
                                && sm.active_at == loc
                                && crate::state::turn_scope_active(self.game.turn, src, sm.turn)
                            {
                                let ctx = self.callback_ctx(inst.iid, src);
                                sum += (sm.apply)(&ctx);
                            }
                        }
                    },
                );
            }
        }
        sum
    }
    pub(super) fn suppresses_checked_option_security(&self, iid: Iid) -> bool {
        if self
            .collect_modifiers(iid)
            .contains(&Modifier::SuppressCheckedOptionSecurity)
        {
            return true;
        }
        // The checker's controller — the aura lands on the holder's opponent's Option security, so a
        // live aura whose holder is the checker's controller suppresses the (opponent) defender's
        // Option security. `holder != checker_owner` keeps it one-sided (it never suppresses the
        // holder's OWN Option security).
        let Some((checker_owner, _)) = self.find_instance(iid) else {
            return false;
        };
        self.rule_lock_active(|lock, holder| {
            holder == checker_owner && matches!(lock, RuleLock::OpponentOptionSecurity)
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::sim::Sim;
    use crate::sim::under_cards::bare_inst;
    use crate::*;

    #[test]
    fn checked_self_link_consumes_once_and_preserves_report_positions() {
        use super::SecResolve;
        static HOST: CardDef = CardDef {
            number: "T-LINK-HOST",
            card_type: CardType::Digimon,
            level: CardNumber::new(3),
            dp: CardNumber::new(4000),
            traits: &[crate::TypeTrait::TS],
            ..CardDef::EMPTY
        };
        let card = &crate::cards::card_bt24_092::CARD;
        let reg = Registry::new(vec![card, &HOST]);
        for breeding in [false, true] {
            let mut game = Game::new();
            let host = bare_inst(1, &["T-LINK-HOST"]);
            if breeding {
                game.players[0].breeding.push(host);
            } else {
                game.players[0].battle.push(host);
            }
            let mut sim = Sim::new(&mut game, &reg, &[]);
            let mut fate = SecResolve::Trash;
            let failed = sim
                .apply_security_ops(
                    vec![crate::OpData::LinkThisCard { target: 999 }],
                    &("BT24-092").into(),
                    0,
                    0,
                    &mut fate,
                )
                .unwrap();
            assert!(!failed.took_effect(0));
            assert!(
                matches!(fate, SecResolve::Trash),
                "a failed link leaves the normal trash fate"
            );
            let applied = sim
                .apply_security_ops(
                    vec![
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 1,
                        },
                        crate::OpData::LinkThisCard { target: 1 },
                        crate::OpData::LinkThisCard { target: 1 },
                        crate::OpData::ReturnThisSecurityCard,
                        crate::OpData::GainMemory {
                            player: 0,
                            delta: 2,
                        },
                    ],
                    &("BT24-092").into(),
                    0,
                    0,
                    &mut fate,
                )
                .unwrap();
            assert!(applied.took_effect(0));
            assert!(applied.took_effect(1));
            assert!(!applied.took_effect(2));
            assert!(!applied.took_effect(3));
            assert!(applied.took_effect(4));
            assert!(matches!(fate, SecResolve::ConsumedNow));
            assert_eq!(sim.game.memory, 3);
            let host = if breeding {
                &sim.game.players[0].breeding[0]
            } else {
                &sim.game.players[0].battle[0]
            };
            assert_eq!(host.links(), vec!["BT24-092".to_string()]);
            assert!(sim.game.players[0].hand.is_empty());
            assert!(sim.game.players[0].trash.is_empty());
        }
    }

    // A `[Security]` self-play plays the flipped card FROM THE SECURITY STACK — the
    // broadcast `Event::PlayedByEffect` this producer enqueues must carry `from_zone:
    // Some(PlayedFrom::Security)`, so a "from your trash"-scoped reactor stays closed for it
    // while the provenance stays readable. Mutate the site's threaded source to `None` → this
    // fails.
    #[test]
    fn security_self_play_broadcast_carries_security_source() {
        static PBE_OBS: CardDef = CardDef {
            number: "T-PBE-OBS",
            name: "PlayObserver",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            effects: &[Effect::new(
                When::WhenPlayedByEffect,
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
        static PLAYED: CardDef = CardDef {
            number: "T-PLAYED",
            name: "Playedmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&PBE_OBS, &PLAYED]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(bare_inst(1, &["T-PBE-OBS"]));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        // The caller has already popped the card off the security stack (the documented
        // contract) — hand it to the self-play choke directly.
        sim.play_security_card_self(&("T-PLAYED").into(), 0, 0)
            .expect("a plain security self-play pauses nothing");
        assert!(
            sim.game.pending.iter().any(|pe| pe
                .event
                .effect_plays()
                .any(|play| play.from_zone == Some(PlayedFrom::Security))),
            "the security self-play broadcast must carry the Security source"
        );
    }
}

#[cfg(test)]
mod window_tests {
    use super::*;

    static CHECKER: CardDef = CardDef {
        number: "T-CHECKER-68",
        name: "Checker",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static DEVA: CardDef = CardDef {
        number: "T-DEVA-68",
        name: "Deva",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DEVA],
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if !ctx.activation_gate(&DRAW_GATE)? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static DRAW_GATE: PromptRef = PromptRef::new(
        "draw after play?",
        "登場後にドローする？",
        "登場後抽牌？",
        "登场后抽牌？",
    );
    static OBSERVER: CardDef = CardDef {
        number: "T-OBSERVER-68",
        name: "Observer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 7,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn check_window_orders_both_players_and_keeps_older_pending_parked() {
        // Synthetic Sim scope control using the real Takuya and Baihumon handlers.
        let takuya = &crate::cards::card_bt12_088::CARD;
        let baihumon = &crate::cards::card_ex5_053::CARD;
        let registry = Registry::new(vec![takuya, baihumon, &CHECKER, &DEVA, &OBSERVER]);
        for answers in [vec![], vec![Answer::Bool(true)]] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn = 0;
            game.turn_count = 3;
            game.next_iid = 10;
            game.players[0].battle.push(Instance::new(
                1,
                vec![takuya.number.into(), CHECKER.number.into()],
            ));
            game.players[0]
                .battle
                .push(Instance::new(2, vec![OBSERVER.number.into()]));
            game.players[1]
                .battle
                .push(Instance::new(3, vec![baihumon.number.into()]));
            game.players[1].security = vec![DEVA.number.into()];
            game.players[1].deck = vec![OBSERVER.number.into()];
            let mut sim = Sim::new(&mut game, &registry, &answers);
            sim.emit_trigger(crate::LiveEvent::InvokedOnPlay { iid: 2 }, 0)
                .unwrap();
            let result = sim.security_check(1, 1);
            assert_eq!(
                sim.game.memory, 2,
                "turn player's check effect before defender's Deva play, without older +7"
            );
            assert_eq!(
                sim.game.pending.len(),
                1,
                "only the older observer's OnPlay remains"
            );
            assert_eq!(sim.game.pending[0].source, OBSERVER.number);
            if answers.is_empty() {
                let decision = *result.expect_err("the played Deva's OnPlay question").0;
                assert!(matches!(decision.kind, DecisionKind::YesNo));
                assert_eq!(decision.prompt.label.as_ref(), Some(DRAW_GATE.text()));
                assert_eq!(sim.game.players[1].battle.len(), 2);
            } else {
                result.unwrap();
                assert_eq!(sim.game.players[1].battle.len(), 2);
                assert_eq!(sim.game.players[1].battle[1].stack(), [DEVA.number]);
                assert_eq!(sim.game.players[1].hand, [OBSERVER.number]);
                assert!(sim.game.players[1].trash.is_empty());
                assert!(
                    sim.find_instance(1).is_some(),
                    "consumed Deva never battles the checker"
                );
                sim.settle().unwrap();
                assert_eq!(sim.game.memory, 9, "the parked effect still resolves later");
            }
        }
    }
    #[test]
    fn checked_card_fate_survives_engine_restore_and_invalid_child_answer() {
        let takuya = &crate::cards::card_bt12_088::CARD;
        let baihumon = &crate::cards::card_ex5_053::CARD;
        let registry = Registry::new(vec![takuya, baihumon, &CHECKER, &DEVA, &OBSERVER]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.next_iid = 10;
        game.players[0].battle.push(Instance::new(
            1,
            vec![takuya.number.into(), CHECKER.number.into()],
        ));
        game.players[0]
            .battle
            .push(Instance::new(2, vec![OBSERVER.number.into()]));
        game.players[1]
            .battle
            .push(Instance::new(3, vec![baihumon.number.into()]));
        game.players[1].security = vec![DEVA.number.into()];
        game.players[1].deck = vec![OBSERVER.number.into()];
        let action = Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            crate::legal_actions(&game, &registry)
                .expect("board query settles")
                .contains(&action)
        );
        let mut engine = Engine::new(game, &registry);
        assert_eq!(engine.act(action), StepResult::AwaitDecision);
        assert_eq!(engine.game().memory, 2);
        let question = engine.decision().cloned();
        assert_eq!(
            question.as_ref().and_then(|d| d.prompt.label.as_ref()),
            Some(DRAW_GATE.text())
        );
        let mut restored = Engine::restore(engine.snapshot(), &registry);
        assert_eq!(
            restored.answer_choice(Answer::Iids(vec![999])),
            StepResult::AwaitDecision
        );
        assert_eq!(restored.decision(), question.as_ref());
        assert_eq!(restored.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let game = restored.committed();
        assert_eq!(game.memory, 2);
        assert_eq!(
            game.players[1]
                .battle
                .iter()
                .filter(|i| i.stack_top().is_some_and(|c| c == DEVA.number))
                .count(),
            1
        );
        assert_eq!(game.players[1].hand, [OBSERVER.number]);
        assert!(game.players[1].trash.is_empty());
        assert!(game.players[0].battle.iter().any(|i| i.iid == 1));
    }

    #[test]
    fn ordinary_settle_still_accepts_an_unsequenced_legacy_pending() {
        let registry = Registry::new(vec![&OBSERVER]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![OBSERVER.number.into()]));
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.emit_trigger(crate::LiveEvent::InvokedOnPlay { iid: 1 }, 0)
            .unwrap();
        sim.game.pending[0].sequence = 0;
        sim.settle().unwrap();
        assert_eq!(sim.game.memory, 7);
        assert!(sim.game.pending.is_empty());
    }
    static ENTER_OBSERVER_SECURITY: CardDef = CardDef {
        number: "T-ENTER-OBS-68",
        name: "Deva",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(20000),
        traits: &[crate::TypeTrait::DEVA],
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Security,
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
    static RETURNED_SECURITY: CardDef = CardDef {
        number: "T-RETURN-68",
        name: "Deva",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(20000),
        traits: &[crate::TypeTrait::DEVA],
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnThisSecurityCard,
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn an_observer_played_by_security_did_not_witness_the_original_check() {
        let baihumon = &crate::cards::card_ex5_053::CARD;
        let registry = Registry::new(vec![baihumon, &CHECKER, &ENTER_OBSERVER_SECURITY]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.next_iid = 10;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![CHECKER.number.into()]));
        game.players[1].hand = vec![baihumon.number.into()];
        game.players[1].security = vec![ENTER_OBSERVER_SECURITY.number.into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.security_check(1, 1).unwrap();
        assert_eq!(sim.game.players[1].battle.len(), 1);
        assert_eq!(sim.game.players[1].battle[0].stack(), [baihumon.number]);
        assert_eq!(sim.game.players[1].trash, [ENTER_OBSERVER_SECURITY.number]);
        assert!(
            sim.game.players[0].battle.is_empty(),
            "the security Digimon still battled"
        );
    }

    #[test]
    fn consumed_checked_card_drops_its_observers_without_an_order_question() {
        let baihumon = &crate::cards::card_ex5_053::CARD;
        let registry = Registry::new(vec![baihumon, &CHECKER, &RETURNED_SECURITY]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.next_iid = 10;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![CHECKER.number.into()]));
        for iid in [2, 3] {
            game.players[1]
                .battle
                .push(Instance::new(iid, vec![baihumon.number.into()]));
        }
        game.players[1].security = vec![RETURNED_SECURITY.number.into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.security_check(1, 1).unwrap();
        assert_eq!(sim.game.players[1].hand, [RETURNED_SECURITY.number]);
        assert_eq!(sim.game.players[1].battle.len(), 2);
        assert!(sim.game.players[1].trash.is_empty());
        assert!(sim.game.pending.is_empty());
        assert!(sim.find_instance(1).is_some());
    }
    static BATCH_SAVER: CardDef = CardDef {
        number: "T-BATCH-SAVER-68",
        name: "Saver",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::WouldLeaveBoard { members } = &ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    let targets: Vec<InstanceRef> = members
                        .iter()
                        .filter(|m| {
                            [ctx.game.test_reference(2), ctx.game.test_reference(3)]
                                .contains(&m.iid)
                        })
                        .map(|m| m.iid.clone())
                        .collect();
                    if targets.is_empty() {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }],
                        replace: crate::ReplaceData::PreventLeaves { targets },
                    }))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn checked_reactor_keeps_two_deletes_in_one_prevention_frame() {
        // Synthetic interpreter control: one actual Draw cost protects both direct
        // leaves, even though the same interpreter can intercept a security marker.
        let registry = Registry::new(vec![&OBSERVER, &CHECKER, &DEVA, &BATCH_SAVER]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(Instance::new(1, vec![OBSERVER.number.into()]));
        for iid in [2, 3] {
            game.players[1]
                .battle
                .push(Instance::new(iid, vec![CHECKER.number.into()]));
        }
        game.players[1]
            .battle
            .push(Instance::new(4, vec![BATCH_SAVER.number.into()]));
        game.players[1].deck = vec![CHECKER.number.into(), CHECKER.number.into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        sim.emit_trigger(crate::LiveEvent::InvokedOnPlay { iid: 1 }, 0)
            .unwrap();
        let pe = sim.game.pending.pop().unwrap();
        let mut resolve = SecResolve::Trash;
        let mut checked = CheckedSecurity {
            card: &(DEVA.number).into(),
            owner: 0,
            resolve: &mut resolve,
        };
        sim.apply_checked_reactor_ops(
            crate::SimultaneousData::Delete {
                targets: vec![2, 3],
            }
            .into_ops(),
            EffectSource::effect(OBSERVER.number, BoxIdx::Effect(0)),
            &pe,
            &mut checked,
        )
        .unwrap();
        assert!(sim.find_instance(2).is_some() && sim.find_instance(3).is_some());
        assert_eq!(sim.game.players[1].hand, [CHECKER.number]);
        assert_eq!(sim.game.players[1].deck, [CHECKER.number]);
    }
}

impl Reader<'_> {
    /// §16-4: how many security cards `iid` checks — `1 + Σ <Security A. +x>` (printed
    /// across the stack + granted), floored at 0. Multiple instances add their values
    /// (two `+1` = +2, not combined into `+2`).
    pub(super) fn security_check_count(&self, iid: Iid) -> u32 {
        crate::state::security_attack_check_count(self.board, self.registry, iid)
    }
}

impl crate::internals::loop_references::LoopReferences for CheckedSecurityState {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            card,
            owner: _,
            resolve,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(card, mapper)?;
        match resolve {
            SecResolve::Trash | SecResolve::ConsumedNow => {}
            SecResolve::PlayAfterBattle { by, delete_by } => {
                crate::internals::loop_references::LoopReferences::map_loop_references(by, mapper)?;
                crate::internals::loop_references::LoopReferences::map_loop_references(
                    delete_by, mapper,
                )?;
            }
            SecResolve::DigivolveAfterBattle { by } => {
                crate::internals::loop_references::LoopReferences::map_loop_references(by, mapper)?
            }
        }
        Ok(())
    }
}
