//! Effect-driven economy ops — draw and the §4-1 memory marker, including the
//! G1 (ST21-02) memory-gain suppression shared by every gain-shaped op.

use super::*;

impl<'a> Sim<'a> {
    /// G1 (ST21-02): whether a memory GAIN by `gainer` is locked right now — `source` is a
    /// non-Tamer card's effect, AND a live [`RuleLock::OpponentMemoryGain`] source sits on
    /// `gainer`'s OPPONENT's side ("YOUR OPPONENT can't gain memory…" — the lock never binds
    /// its own controller, hence `holder != gainer`), OR — C5 (BT25-079) — a live
    /// SYMMETRIC [`RuleLock::MemoryGain`] sits ANYWHERE ("PLAYERS can't gain memory…", no
    /// holder gate). `source == None` is rule processing (pass / pay-cost / turn handover
    /// write `game.memory` directly anyway) — never locked; a Tamer-sourced effect is exempt
    /// regardless of whose Tamer (the printed "other than by Tamer effects"). The
    /// top-card/turn gating lives in the one `rule_lock_active` scan, so the lock lapses
    /// automatically when the carrier leaves / becomes a digivolution card.
    pub(super) fn memory_gain_suppressed(
        &mut self,
        gainer: Pid,
        source: Option<EffectSource<'_>>,
    ) -> Result<bool, NeedDecision> {
        let Some(src) = source else {
            return Ok(false); // rule processing is not an effect
        };
        // D7: an Option-side source is never a Tamer effect (a DUAL card prints Digimon
        // anyway, so both typings agree — the printed read below stays authoritative).
        if self
            .registry
            .get(src.card)
            .is_some_and(|d| d.card_type == CardType::Tamer)
        {
            return Ok(false); // Tamer effects are exempt, whoever controls the Tamer
        }
        let pred = |lock: &RuleLock, holder: Pid| match lock {
            RuleLock::OpponentMemoryGain => holder != gainer,
            RuleLock::MemoryGain => true,
            _ => false,
        };
        // Recorded HERE and not at a `can_*` predicate — all three callers are op
        // applications, so a `true` is a gain the lock actually stopped.
        let locked = self.read_query(|r| r.rule_lock_active(pred))?;
        #[cfg(test)]
        crate::state::note_rule_lock(self.game, self.registry, pred);
        Ok(locked)
    }

    /// The [`Op::Draw`] arm of [`Sim::apply_op`]: how many cards were drawn, complete iff all `n`.
    pub(super) fn op_draw(
        &mut self,
        player: Pid,
        n: u8,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        self.atomic_step(|sim| {
            // B1: out-of-range pid (a card-author slip) → no-op, never an index panic (the zone
            // exit re-validates the player).
            let mut drew = 0usize;
            for _ in 0..n {
                if let Some(index) = sim
                    .game
                    .players
                    .get(player)
                    .and_then(|p| p.deck.len().checked_sub(1))
                    && sim
                        .disclose_cards(ZoneId::Deck(player), &[index], Recipients::Private(player))
                        .is_err()
                {
                    break;
                }
                if let Some((card, known)) = sim.take_known_top(ZoneId::Deck(player)) {
                    sim.insert_known_card(ZoneId::Hand(player), usize::MAX, card, known);
                    drew += 1;
                }
            }
            // M10: an EFFECT draw ("…trigger ＜Draw 1＞", a card's `Op::Draw`) is "an effect adds
            // a card to your hand" — fire `When::CardAddedToHand` ONCE for the player whose hand
            // grew (§4-27 batch). `source.is_some()` distinguishes it from the rule turn-draw /
            // the §8-1-3 digivolve draw / mulligan (all `source == None`, Q1658). Only when ≥1
            // card was actually drawn (an empty deck adds nothing).
            if source.is_some() && drew > 0 {
                sim.enqueue_card_added_to_hand_triggers(player, drew, generation)?;
            }
            // "Draw N": all N, or the deck ran out (an out-of-range player draws nothing).
            let complete = drew == n as usize;
            if !complete {
                let reason = if sim.game.players.get(player).is_none() {
                    FailReason::Malformed
                } else {
                    FailReason::Gone
                };
                sim.refuse(None, reason);
            }
            Ok(OpReport::counted(CountSubject::Cards, drew, complete))
        })
    }

    /// The [`Op::GainMemory`] arm of [`Sim::apply_op`]: how many steps the marker really moved,
    /// complete iff all of `delta`. §1-4-2-2 stops the marker at 10, so a gain that reaches the
    /// bound part-way reports the steps it did move and that it fell short (evidence grade B:
    /// the stop is the rule, the completeness is the report's own definition).
    pub(super) fn op_gain_memory(
        &mut self,
        player: Pid,
        delta: i32,
        source: Option<EffectSource<'_>>,
    ) -> OpReport {
        // B1: out-of-range pid → no-op. G1 (ST21-02): a positive delta is a memory GAIN
        // (§4-1-4, marker toward the gainer's side) — under a live lock a non-Tamer
        // effect gain is a full no-op (no marker move, no `MemoryChanged`). A loss
        // (delta <= 0) is never gated. Emission lives here (not `post_event`) so a
        // suppressed or no-change gain logs nothing, like `Op::SetMemory`.
        if player >= 2 {
            self.refuse(None, FailReason::Malformed);
            return OpReport::counted(CountSubject::Memory, 0, false);
        }
        let locked = if delta > 0 {
            match self.memory_gain_suppressed(player, source) {
                Ok(locked) => locked,
                Err(_) => return OpReport::Failed,
            }
        } else {
            false
        };
        if locked {
            self.refuse(None, FailReason::PlayerLocked);
            return OpReport::counted(CountSubject::Memory, 0, false);
        }
        let before = self.game.memory;
        self.game.memory =
            crate::state::clamp_memory(self.game.memory + if player == 0 { delta } else { -delta });
        let moved = self.game.memory.abs_diff(before) as usize;
        if moved == 0 {
            // §1-4-2: the marker stops at ±10, so a gain at the bound (or a gain of 0) moves
            // nothing — the same nothing `Op::SetMemory` refuses.
            self.refuse(None, FailReason::NoChange);
            return OpReport::counted(CountSubject::Memory, 0, false);
        }
        self.events.push(ClientEvent::MemoryChanged {
            to: self.game.memory,
        });
        // A gain of 0 asks for nothing and has already been refused above, so `requested > 0`.
        let requested = delta.unsigned_abs() as usize;
        OpReport::counted(CountSubject::Memory, moved, moved == requested)
    }

    /// The [`Op::SetMemory`] arm of [`Sim::apply_op`].
    pub(super) fn op_set_memory(
        &mut self,
        player: Pid,
        value: i32,
        source: Option<EffectSource<'_>>,
    ) -> Result<bool, NeedDecision> {
        // A2: absolute placement on `player`'s side (p0-signed internal marker). Emit the
        // `MemoryChanged` display fact here (not via `post_event`) so it fires ONLY when
        // the marker actually moved — a "set to 3" that's already 3 logs nothing.
        if player >= 2 {
            self.refuse(None, FailReason::Malformed);
            return Ok(false);
        }
        // G1 (ST21-02): a set that would INCREASE this player's memory FROM THEIR
        // PERSPECTIVE is a gain (§4-1-4) — suppressed under a live lock. A set that
        // decreases (or leaves) it still applies.
        let current = if player == 0 {
            self.game.memory
        } else {
            -self.game.memory
        };
        if value > current && self.memory_gain_suppressed(player, source)? {
            // Suppressed gain: no marker move, no event.
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(false);
        }
        let to = crate::state::clamp_memory(if player == 0 { value } else { -value });
        if self.game.memory == to {
            // The marker already sits there — nothing to set.
            self.refuse(None, FailReason::NoChange);
            return Ok(false);
        }
        self.game.memory = to;
        self.events.push(ClientEvent::MemoryChanged { to });
        Ok(true)
    }

    /// The [`Op::GainMemoryAtEndOfTurn`] arm of [`Sim::apply_op`].
    pub(super) fn op_gain_memory_at_end_of_turn(
        &mut self,
        player: Pid,
        delta: i32,
        source: Option<EffectSource<'_>>,
    ) -> Result<bool, NeedDecision> {
        // Q1097: suppressing the gain does not cancel the scheduled loss.
        if player >= 2 {
            self.refuse(None, FailReason::Malformed);
            return Ok(false);
        }
        let by = source
            .map(|source| self.capture_effect_event(source, player))
            .transpose()?;
        self.game
            .pending_eot_memory
            .push(crate::state::PendingMemory { player, delta, by });
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use crate::sim::Sim;
    use crate::sim::ops::events_of;
    use crate::sim::under_cards::stack_inst;
    use crate::*;

    // ── G1 (ST21-02): memory-gain lock ───────────────────────────────────────

    static MEM_LOCK: CardDef = CardDef {
        number: "T-MEMLOCK",
        name: "Lockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::OpponentMemoryGain,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..CardDef::EMPTY
    };
    // A `[Your Turn]` flavour for the turn-scope gate.
    static MEM_LOCK_YT: CardDef = CardDef {
        number: "T-MEMLOCK-YT",
        name: "Lockmon YT",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::YourTurn,
            lock: RuleLock::OpponentMemoryGain,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..CardDef::EMPTY
    };
    static MEM_SRC: CardDef = CardDef {
        number: "T-MEMSRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static MEM_TAMER: CardDef = CardDef {
        number: "T-MEMTAMER",
        name: "Tamerson",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };

    fn mem_lock_registry() -> Registry {
        Registry::new(vec![&MEM_LOCK, &MEM_LOCK_YT, &MEM_SRC, &MEM_TAMER])
    }

    /// P0 holds `lock_card` as a battle-area top → P1 is the locked gainer.
    fn mem_lock_game(lock_card: &str) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_inst(1, &[lock_card]));
        g
    }

    #[test]
    fn memory_gain_suppression_blocks_non_tamer_effect_gain() {
        // ST21-02: "Your opponent can't gain memory other than by Tamer effects." A
        // Digimon-sourced gain for the locked player is a FULL no-op: no marker move and
        // no `MemoryChanged` in the log (a value-unchanged event would be a stale fact).
        let reg = mem_lock_registry();
        let mut g = mem_lock_game("T-MEMLOCK");
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::GainMemory {
                player: 1,
                delta: 2,
            }],
        );
        // (events_of applies with source None — re-run with the effect source.)
        assert_eq!(g.memory, -2, "source None (rule op) is never locked");
        assert!(
            evs.iter()
                .any(|e| matches!(e, ClientEvent::MemoryChanged { to: -2 })),
            "rule-op gain logged: {evs:?}"
        );
        let mut g = mem_lock_game("T-MEMLOCK");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![crate::OpData::GainMemory {
                player: 1,
                delta: 2,
            }],
            Some(crate::sim::EffectSource::effect(
                "T-MEMSRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        let evs = sim.take_events();
        drop(sim);
        assert_eq!(g.memory, 0, "the locked non-Tamer gain is a no-op");
        assert!(
            !evs.iter()
                .any(|e| matches!(e, ClientEvent::MemoryChanged { .. })),
            "a suppressed gain emits NOTHING: {evs:?}"
        );
        // §4-1-4: a memory LOSS for the locked player is untouched by the gain lock.
        let mut g = mem_lock_game("T-MEMLOCK");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![crate::OpData::GainMemory {
                player: 1,
                delta: -2,
            }],
            Some(crate::sim::EffectSource::effect(
                "T-MEMSRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(g.memory, 2, "a loss still applies under the lock");
    }

    #[test]
    fn memory_gain_suppression_exempts_tamer_source() {
        // "other than by Tamer effects": a Tamer-sourced gain passes, whoever's Tamer it is.
        let reg = mem_lock_registry();
        let mut g = mem_lock_game("T-MEMLOCK");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![crate::OpData::GainMemory {
                player: 1,
                delta: 2,
            }],
            Some(crate::sim::EffectSource::effect(
                "T-MEMTAMER",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        let evs = sim.take_events();
        drop(sim);
        assert_eq!(g.memory, -2, "a Tamer-effect gain is exempt");
        assert!(
            evs.iter()
                .any(|e| matches!(e, ClientEvent::MemoryChanged { to: -2 })),
            "the applied gain is logged: {evs:?}"
        );
    }

    #[test]
    fn memory_gain_suppression_does_not_bind_its_holder() {
        // Direction: the lock lands on the HOLDER's OPPONENT only — the holder's own
        // non-Tamer effect gains are unaffected. (Revert the `holder != gainer` direction
        // check in `memory_gain_suppressed` and this fails.)
        let reg = mem_lock_registry();
        let mut g = mem_lock_game("T-MEMLOCK");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![crate::OpData::GainMemory {
                player: 0,
                delta: 2,
            }],
            Some(crate::sim::EffectSource::effect(
                "T-MEMSRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("no pause");
        let evs = sim.take_events();
        drop(sim);
        assert_eq!(g.memory, 2, "the lock holder's own gains are unaffected");
        assert!(
            evs.iter()
                .any(|e| matches!(e, ClientEvent::MemoryChanged { to: 2 })),
            "the holder's gain is logged: {evs:?}"
        );
    }

    #[test]
    fn memory_gain_suppression_works_with_lock_on_player_one() {
        // Mirror of the shared fixture (which always parks the lock on P0): the lock sits
        // on P1's battle area, so P0 is the locked gainer and P1 — the holder — keeps its
        // own gains. Anchors the both-sides `rule_lock_active` scan: skipping player 1 as
        // a source would let P0's gain through and fail this test.
        let reg = mem_lock_registry();
        let mut g = Game::new();
        g.turn = 0;
        g.players[1].battle.push(stack_inst(1, &["T-MEMLOCK"]));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![crate::OpData::GainMemory {
                player: 0,
                delta: 2,
            }],
            Some(crate::sim::EffectSource::effect(
                "T-MEMSRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(g.memory, 0, "P0's non-Tamer gain is locked by P1's rule");
        let mut g = Game::new();
        g.turn = 0;
        g.players[1].battle.push(stack_inst(1, &["T-MEMLOCK"]));
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![crate::OpData::GainMemory {
                player: 1,
                delta: 2,
            }],
            Some(crate::sim::EffectSource::effect(
                "T-MEMSRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(
            g.memory, -2,
            "the holder's own non-Tamer gain still applies"
        );
    }

    #[test]
    fn memory_gain_suppression_does_not_gate_rule_processing() {
        // §6-5-1 pass / turn handover write `game.memory` directly — rule processing is
        // not an effect. P0 (the lock holder) passes; the benefit lands on the LOCKED
        // player P1 and must still happen.
        let reg = mem_lock_registry();
        let mut g = mem_lock_game("T-MEMLOCK");
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        g.players[0].deck = vec!["T-MEMSRC".into(), "T-MEMSRC".into()];
        g.players[1].deck = vec!["T-MEMSRC".into(), "T-MEMSRC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.turn, 1, "the turn handed over");
        assert_eq!(
            c.memory, -3,
            "the §6-5-1 pass marker move reached the locked player"
        );
    }

    #[test]
    fn memory_gain_suppression_respects_turn_scope() {
        // A `[Your Turn]` lock (holder P0) is live only on P0's turn.
        let reg = mem_lock_registry();
        let gain = crate::OpData::GainMemory {
            player: 1,
            delta: 2,
        };
        let mut g = mem_lock_game("T-MEMLOCK-YT"); // g.turn = 0: the holder's turn → live
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![gain.clone()],
            Some(crate::sim::EffectSource::effect(
                "T-MEMSRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(g.memory, 0, "[Your Turn] lock live on the holder's turn");
        let mut g = mem_lock_game("T-MEMLOCK-YT");
        g.turn = 1; // the locked player's turn → the [Your Turn] window is closed
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![gain],
            Some(crate::sim::EffectSource::effect(
                "T-MEMSRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(g.memory, -2, "lock dormant outside its turn window");
    }

    #[test]
    fn memory_gain_suppression_gates_set_memory_increase_only() {
        // An `Op::SetMemory` that would INCREASE the locked player's memory (their
        // perspective) is a gain (§4-1-4) → suppressed, no event; a DECREASE still applies.
        let reg = mem_lock_registry();
        let mut g = mem_lock_game("T-MEMLOCK");
        g.memory = -2; // P1 sits at 2 from their perspective
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![crate::OpData::SetMemory {
                player: 1,
                value: 5,
            }],
            Some(crate::sim::EffectSource::effect(
                "T-MEMSRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        let evs = sim.take_events();
        drop(sim);
        assert_eq!(g.memory, -2, "a set that would increase is suppressed");
        assert!(
            !evs.iter()
                .any(|e| matches!(e, ClientEvent::MemoryChanged { .. })),
            "a suppressed set emits NOTHING: {evs:?}"
        );
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.apply_sequence(
            vec![crate::OpData::SetMemory {
                player: 1,
                value: 1,
            }],
            Some(crate::sim::EffectSource::effect(
                "T-MEMSRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        let evs = sim.take_events();
        drop(sim);
        assert_eq!(g.memory, -1, "a set that decreases still applies");
        assert!(
            evs.iter()
                .any(|e| matches!(e, ClientEvent::MemoryChanged { to: -1 })),
            "the applied decrease is logged: {evs:?}"
        );
    }

    // Scheduling changes no memory; each end timing processes the retained entry.
    #[test]
    fn gain_memory_at_end_of_turn_schedules_only() {
        let reg = Registry::new(vec![]);
        let mut g = Game::new();
        let before = g.memory;
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::GainMemoryAtEndOfTurn {
                player: 0,
                delta: -3,
            }],
        );
        assert_eq!(g.memory, before, "no immediate marker move");
        assert!(
            !evs.iter()
                .any(|e| matches!(e, ClientEvent::MemoryChanged { .. })),
            "no event yet: {evs:?}"
        );
        assert_eq!(
            g.pending_eot_memory,
            vec![crate::state::PendingMemory {
                player: 0,
                delta: -3,
                by: None
            }],
            "loss queued"
        );
        // One end timing applies it once without consuming the schedule.
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.queue_end_turn_processing().unwrap();
        sim.settle().unwrap();
        let evs2 = sim.take_events();
        assert_eq!(g.memory, before - 3, "p0 side loses 3");
        assert_eq!(g.pending_eot_memory.len(), 1, "retained until handover");
        assert!(
            evs2.iter()
                .any(|e| matches!(e, ClientEvent::MemoryChanged { .. })),
            "MemoryChanged at end timing: {evs2:?}"
        );
    }

    // Q1097: a memory-gain lock does not cancel a scheduled memory loss.
    #[test]
    fn deferred_eot_loss_survives_suppression_of_the_paired_gain() {
        let reg = mem_lock_registry();
        // P0 holds the lock → P1 (a non-Tamer source) is the locked gainer (the BT1-021 pattern).
        let mut g = mem_lock_game("T-MEMLOCK");
        let mut sim = Sim::new(&mut g, &reg, &[]);
        // The card emits the gain (suppressed) + the deferred loss, both from "T-MEMSRC" (a Digimon).
        sim.apply_sequence(
            vec![
                crate::OpData::GainMemory {
                    player: 1,
                    delta: 3,
                },
                crate::OpData::GainMemoryAtEndOfTurn {
                    player: 1,
                    delta: -3,
                },
            ],
            Some(crate::sim::EffectSource::effect(
                "T-MEMSRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(g.memory, 0, "the gain was G1-suppressed (no marker move)");
        assert_eq!(
            g.pending_eot_memory
                .iter()
                .map(|pending| (pending.player, pending.delta))
                .collect::<Vec<_>>(),
            vec![(1, -3)],
            "Q1097: the loss remains scheduled even though the gain was suppressed"
        );
        let mut sim = Sim::new(&mut g, &reg, &[]);
        sim.queue_end_turn_processing().unwrap();
        sim.settle().unwrap();
        assert_eq!(g.memory, 3, "the blocked gainer still loses 3 at turn end");

        // Control: with NO lock, the same pair gains immediately and schedules the loss.
        let mut g2 = Game::new();
        let mut sim2 = Sim::new(&mut g2, &reg, &[]);
        sim2.apply_sequence(
            vec![
                crate::OpData::GainMemory {
                    player: 1,
                    delta: 3,
                },
                crate::OpData::GainMemoryAtEndOfTurn {
                    player: 1,
                    delta: -3,
                },
            ],
            Some(crate::sim::EffectSource::effect(
                "T-MEMSRC",
                crate::sim::BoxIdx::Effect(0),
            )),
            1,
            0,
        )
        .expect("no pause");
        drop(sim2);
        assert_eq!(
            g2.memory, -3,
            "p1 gained 3 (marker to p1's side = -3 from p0 view)"
        );
        assert_eq!(
            g2.pending_eot_memory
                .iter()
                .map(|pending| (pending.player, pending.delta))
                .collect::<Vec<_>>(),
            vec![(1usize, -3i32)],
            "loss scheduled"
        );
    }
}
