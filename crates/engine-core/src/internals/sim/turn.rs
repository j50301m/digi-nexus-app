use super::*;
use crate::state::PendingEffect;

/// §4-17-2: a breeding Digimon can move if it has DP, including 0 DP.
fn breeding_movable(d: &crate::FieldCard<'_>) -> bool {
    d.is_digimon() && d.dp().raw().is_some()
}

/// A2 (BT13-089 Ravemon): the prompts for a scheduled future free play (a shared
/// engine mechanism — the scheduling card is GONE by drain time, so the prompt lives here, like the
/// spirit-cost prompt in `digivolve.rs`). `{}` would name the card, but `PromptText` is a fixed
/// string; the per-entry card is shown via the decision's source field at the drain site.
use crate::decision::prompt::catalog::engine_sim_turn::FUTURE_PLAY_GATE;
use crate::decision::prompt::catalog::engine_sim_turn::FUTURE_PLAY_PICK;

impl<'a> Sim<'a> {
    /// An engine-level (non-effect) rule decision: `chooser` picks **up to one** of
    /// `options`, or declines. Unlike [`Ctx::pick_digimons`] this never auto-resolves
    /// a single option — built-in rule choices like Block (§12) are normally optional
    /// (the defender may decline even with one eligible blocker). Mirrors the same
    /// replay machinery: consume the recorded answer or raise [`NeedDecision`].
    ///
    /// N1 §16-30 ＜Collision＞: when `force` is `true` AND `options` is non-empty,
    /// the choice is MANDATORY — `min: 1`, and a recorded EMPTY answer is rejected (re-raised) so
    /// a forced block can't be silently declined on replay. `force` is only ever `true` at the §12
    /// block step against a ＜Collision＞ attacker ("forced to block whenever possible"); every other
    /// caller (and every empty-options case, "whenever possible") passes/keeps the optional path.
    pub(super) fn choose_optional(
        &mut self,
        chooser: Pid,
        options: Vec<Iid>,
        intent: PickIntent,
        // For a block decision: the attacker + declared target, for the UI's indicator line
        // (display only). `None` for counter / retarget.
        attack: Option<(Iid, AttackTarget)>,
        force: bool,
        // Shown when `force` is set — a forced pick MUST say what forces it (the
        // §16-30 ＜Collision＞ block otherwise reads as an undeclinable mystery). Display only.
        forced_label: Option<&PromptText>,
    ) -> Result<Option<Iid>, NeedDecision> {
        if options.is_empty() {
            return Ok(None); // nothing eligible → auto-decline, no question ("whenever possible")
        }
        // N1: a forced choice (≥1 option present) requires exactly one pick; an optional one
        // accepts 0 or 1. Reject an out-of-bounds / (when forced) empty recorded answer → re-raise.
        let max_pick = 1;
        let min_pick = if force { 1 } else { 0 };
        if let Some(value) = self.read_answer(
            DecisionScope::default(),
            chooser,
            Some(Answer::Iids(Vec::new())),
            None,
            |answer| {
                if let Answer::Iids(chosen) = answer
                    && chosen.len() >= min_pick
                    && chosen.len() <= max_pick
                    && chosen.iter().all(|x| options.contains(x))
                {
                    return Some(chosen.first().copied());
                }
                None
            },
        ) {
            return Ok(value);
        }
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::ChooseDigimon {
                options,
                min: min_pick as u8,
                max: 1,
                allow_none: false,
            },
            // Engine-system rule choice (block / counter / retarget) — no card source.
            prompt: {
                let mut p = match attack {
                    Some((attacker, target)) => DecisionPrompt::block(attacker, target),
                    None => DecisionPrompt::system(intent),
                };
                if force {
                    p.label = forced_label.cloned();
                }
                p
            },
        }))
    }

    /// [`choose_optional`] carrying a `source` + `label` — for the engine-fixed
    /// KEYWORD steps (＜Vortex＞/＜Alliance＞/＜Overclock＞/＜Raid＞/＜Blocker＞), so the prompt names the
    /// keyword and what to pick instead of a bare "choose one". `source` = the keyword-bearing card.
    pub(super) fn choose_optional_labeled(
        &mut self,
        chooser: Pid,
        options: Vec<Iid>,
        intent: PickIntent,
        attack: Option<(Iid, AttackTarget)>,
        source: &str,
        label: &PromptText,
    ) -> Result<Option<Iid>, NeedDecision> {
        self.choose_optional_labeled_scoped(
            chooser,
            options,
            intent,
            attack,
            source,
            label,
            DecisionScope::default(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn choose_optional_labeled_scoped(
        &mut self,
        chooser: Pid,
        options: Vec<Iid>,
        intent: PickIntent,
        attack: Option<(Iid, AttackTarget)>,
        source: &str,
        label: &PromptText,
        scope: DecisionScope,
    ) -> Result<Option<Iid>, NeedDecision> {
        if options.is_empty() {
            return Ok(None);
        }
        if let Some(value) = self.read_answer(
            scope,
            chooser,
            Some(Answer::Iids(Vec::new())),
            None,
            |answer| {
                if let Answer::Iids(chosen) = answer
                    && chosen.len() <= 1
                    && chosen.iter().all(|x| options.contains(x))
                {
                    return Some(chosen.first().copied());
                }
                None
            },
        ) {
            return Ok(value);
        }
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::ChooseDigimon {
                options,
                min: 0,
                max: 1,
                allow_none: false,
            },
            prompt: match attack {
                Some((attacker, target)) => DecisionPrompt::block_labeled(
                    attacker,
                    target,
                    source.to_string(),
                    label.clone(),
                ),
                None => DecisionPrompt::system_labeled(intent, source.to_string(), label.clone()),
            },
        }))
    }

    /// §15-12: age a temporary modifier at the end of the turn whose `turn_count` is
    /// `ending_count`. Returns whether the buff survives (`false` = remove); survivors may
    /// downgrade in place:
    /// * `ThisTurn` → expires now.
    /// * `UntilNextTurn` ("until end of opponent's turn") → downgrade to `ThisTurn`.
    /// * `UntilEndOfTurnCount(t)` (A3 resolved) → expire iff `ending_count >= t`.
    /// * the two unresolved "next turn" durations → treated defensively as `ThisTurn`
    ///   (they are always resolved to `UntilEndOfTurnCount` at apply-time, so this is a
    ///   belt-and-braces fallback that should not be reached).
    /// * `Permanent` → stays.
    pub(super) fn age_duration(d: &mut Duration, ending_count: u32) -> bool {
        match *d {
            Duration::ThisTurn => false,
            Duration::UntilNextTurn => {
                *d = Duration::ThisTurn;
                true
            }
            Duration::UntilEndOfTurnCount(t) => ending_count < t,
            Duration::UntilEndOfYourNextTurn | Duration::UntilEndOfOpponentsNextTurn => false,
            Duration::UntilEndOfAttack(_) | Duration::Permanent => true,
        }
    }

    /// Age every temporary modifier at the end of the `ending` turn (`turn_count` =
    /// `ending_count`): instance buffs + installed effects §15-13 + A5 security buffs. The
    /// caller re-runs §17.
    pub(super) fn clear_expiring_buffs(&mut self, ending_count: u32) {
        let mut expired = Vec::new();
        for p in 0..2 {
            for zone in [FieldZone::Battle, FieldZone::Breeding] {
                for mut inst in self.game.field_states_mut(p, zone) {
                    inst.buffs
                        .age(|duration| Self::age_duration(duration, ending_count));
                    // §15-13: granted (installed) effects expire on the SAME schedule —
                    // a "gains [effect] until end of turn" must not leak into later turns.
                    for (index, ins) in inst.installed.iter_mut().enumerate().rev() {
                        if !Self::age_duration(&mut ins.expires, ending_count) {
                            expired.push((inst.iid, index));
                        }
                    }
                }
            }
            // A5: security-stack DP buffs age on the same schedule.
            self.game
                .age_security_buffs(p, |duration| Self::age_duration(duration, ending_count));
        }
        for (iid, index) in expired {
            self.remove_installed_effect(iid, index);
        }
        // M13 (BT4-098): sourceless timed keyword auras age on the same schedule — an
        // "until the end of your next turn" ＜X＞ aura lapses at its resolved turn-end (the `until`
        // was resolved at apply time like a buff `Duration`).
        self.game
            .timed_auras
            .retain_mut(|a| Self::age_duration(&mut a.until, ending_count));
        self.game
            .timed_field_restrictions
            .retain_mut(|a| Self::age_duration(&mut a.until, ending_count));
        // NEW-1 (EX1-072): sourceless timed "can't use Options" locks age on the same
        // schedule — an "until the end of their next turn" lock lapses at its resolved turn-end.
        self.game
            .timed_option_locks
            .retain_mut(|lock| Self::age_duration(&mut lock.1, ending_count));
        // The display-only DP attribution ages with the buffs it describes, and drops
        // entries for instances that have since left the board. Deliberately NOT cleaned on the
        // leave path: iids are never reused, so a stale entry can never be given to the wrong
        // Digimon, while clearing it there would race the deletion that wants to read it.
        let on_board: Vec<Iid> = (0..2)
            .flat_map(|p| {
                self.game.players[p]
                    .battle
                    .iter()
                    .chain(&self.game.players[p].breeding)
                    .map(|i| i.iid)
            })
            .collect();
        self.game.dp_attribution.retain_mut(|a| {
            Self::age_duration(&mut a.expires, ending_count) && on_board.contains(&a.iid)
        });
    }

    /// A3: resolve a "next turn" duration into a concrete [`Duration::UntilEndOfTurnCount`]
    /// at apply-time, given the current `turn_count`, current turn player, and the
    /// `holder` the buff belongs to. Other durations pass through unchanged.
    /// * "your next turn": end of the holder's next turn — `c+2` if applied on the
    ///   holder's own turn, else `c+1`.
    /// * "opponent's next turn": end of the holder-opponent's next turn — `c+1` if applied
    ///   on the holder's own turn, else `c+2`.
    pub(super) fn resolve_duration(&self, d: Duration, holder: Pid) -> Duration {
        resolve_turn_duration(d, holder, self.game.turn, self.game.turn_count)
    }

    /// §6-4 Breeding phase: the turn player may HATCH a Digi-Egg (when the breeding
    /// area is empty and the egg deck has cards), MOVE a Lv.3+ breeding Digimon to the
    /// battle area, or do NOTHING. A single mode choice over the legal options. In
    /// `manual_breeding_skip` games (production) it ALWAYS pauses — even when "nothing" is the
    /// only option — so the player sees the phase and skips it themselves; default
    /// games auto-resolve the lone "nothing". The bot seat auto-answers it. Breeding-area
    /// digivolution is a Main-phase `Action::Digivolve` (see `Sim::digivolve`'s
    /// `FieldZone::Breeding` branch); the §17 face-down/egg trash checks are deferred.
    pub(super) fn breeding_phase(&mut self, t: Pid) -> Result<(), NeedDecision> {
        let can_hatch =
            self.game.players[t].breeding.is_empty() && !self.game.players[t].egg_deck.is_empty();
        let movable = self.read_op_query(|reader| reader.breeding_move_candidate(t))?;
        // mode 0 = nothing; then hatch (if legal); then move (if legal). Labels travel with
        // the options so the UI shows what each choice does, not "Option N".
        let mut options: Vec<(u8, &str)> = vec![(0, "nothing")];
        if can_hatch {
            options.push((1, "hatch"));
        }
        if movable.is_some() {
            options.push((2, "move"));
        }
        let labels: Vec<String> = options.iter().map(|(_, l)| l.to_string()).collect();
        // In `manual_breeding_skip` games (set by production match creation) ALWAYS pause —
        // even when "nothing" is the lone option — so the player operates the breeding phase and
        // skips it manually. Default games auto-resolve a lone option (engine/tests unchanged).
        let pick = if self.game.manual_breeding_skip {
            self.ask_mode_forced(t, labels, PickIntent::Breeding)?
        } else {
            self.ask_mode(t, labels, PickIntent::Breeding)?
        };
        match options[pick].0 {
            1 => {
                self.try_hatch(t)?;
            }
            2 => {
                self.move_breeding_to_battle(t)?;
            }
            _ => {} // nothing
        }
        Ok(())
    }

    /// The [`Op::WinGame`] arm of [`Sim::apply_op`] (BT17-100): an effect declares `player` the
    /// winner (§1-2 / Q2897) — the same field a security-out / deck-out win sets. The FIRST
    /// declared win sticks: an already-decided game is not overwritten.
    pub(super) fn op_win_game(&mut self, player: Pid) -> bool {
        if player >= 2 {
            self.refuse(None, FailReason::Malformed);
            return false;
        }
        if self.game.result.is_some() {
            self.refuse(None, FailReason::NoChange);
            return false;
        }
        self.game.result = Some(crate::GameResult::Win { player });
        true
    }

    /// F §6-4: hatch the top Digi-Egg into the breeding area — ONLY when the breeding
    /// area is empty and the egg deck has cards (§6-4 one egg at a time). Emits the public
    /// `Moved{EggDeck→Breeding}` fact (the breeding area is face-up). Returns the hatched
    /// instance (`None` when ineligible). Shared by `breeding_phase` (the §6-4 phase choice) and
    /// `Op::HatchDigiEgg` (BT1-089 Mimi's effect-driven hatch).
    pub(super) fn try_hatch(&mut self, t: Pid) -> Result<Option<Iid>, NeedDecision> {
        self.atomic_step(|sim| {
            if t >= 2 {
                sim.refuse(None, FailReason::Malformed);
                return Ok(None);
            }
            if !sim.game.players[t].breeding.is_empty() {
                // §6-4: one egg at a time — the breeding area is occupied.
                sim.refuse(None, FailReason::NotEligible);
                return Ok(None);
            }
            sim.disclose_top(ZoneId::EggDeck(t), Recipients::Public)?;
            let Some(egg) = sim.remove_top_card(ZoneId::EggDeck(t)) else {
                sim.refuse(None, FailReason::Gone);
                return Ok(None);
            };
            let Some(iid) = sim.allocate_instance_id(&egg) else {
                return Ok(None);
            };
            sim.events.push(ClientEvent::Moved {
                player: t,
                from: Zone::EggDeck,
                to: Zone::Breeding,
                cards: vec![Some(egg.number().clone())],
                from_iid: None,
            });
            sim.game
                .land_field(crate::state::FieldArrival::Hatch(HatchArrival(
                    t,
                    FieldZone::Breeding,
                    Instance {
                        iid,
                        stack: vec![StackCard::up(egg)],
                        links: Vec::new(),
                        suspended: false,
                        installed: Vec::new(),
                        buffs: Vec::new(),
                        played_this_turn: false,
                        entered_turn: sim.game.turn_count,
                        entered_by_effect: false,
                        digivolved_by_effect: false,
                    },
                )));
            // (BT17-093 Tai & Kari): the §6-4 hatch broadcast — a Digi-Egg entered `t`'s
            // breeding area. The single hatch choke (breeding phase + `Op::HatchDigiEgg`), so the
            // `When::WhenHatched` trigger is single-sourced. Enqueued as PENDING (settled by the caller).
            sim.emit_trigger(Event::Hatched { player: t }, 0)?;
            Ok(Some(iid))
        })
    }

    /// F §6-4: move the FIRST Lv.3+ breeding Digimon to the battle area. Emits the
    /// public `Moved{Breeding→BattleArea}` promotion fact and fires the N1 §4-17-1 / Appendix A
    /// `[When Moving]` self-trigger (`Event::MovedToBattle`). Returns the instance it moved (no
    /// eligible Digimon ⇒ `None`). Shared by `breeding_phase` and `Op::MoveBreedingToBattle`
    /// (BT1-089 Mimi). Behaviour matches the previous inline branch exactly.
    pub(super) fn move_breeding_to_battle(&mut self, t: Pid) -> Result<Option<Iid>, NeedDecision> {
        self.atomic_step(|sim| {
            let Some(ix) = sim.read_query(|reader| reader.breeding_move_candidate(t))? else {
                sim.refuse(None, FailReason::NotEligible);
                return Ok(None);
            };
            let iid = sim.game.players[t].breeding[ix].iid;
            sim.move_breeding_instance_to_battle(iid)
        })
    }

    pub(super) fn move_breeding_instance_to_battle(
        &mut self,
        iid: Iid,
    ) -> Result<Option<Iid>, NeedDecision> {
        self.atomic_step(|sim| {
            let Some((t, FieldZone::Breeding, _)) = sim.find_field_instance(iid) else {
                sim.refuse(Some(iid), FailReason::Gone);
                return Ok(None);
            };
            if !sim.read_query(|reader| reader.breeding_can_move(iid))? {
                sim.refuse(Some(iid), FailReason::NotEligible);
                return Ok(None);
            }
            sim.move_field_instance(iid, FieldZone::Battle);
            // N1 §4-17-1 / Appendix A `[When Moving]`: the breeding→battle move is the one move the
            // engine performs — fire the moved Digimon's own self-trigger (emitted AFTER the push so
            // the responder sweep sees it on the battle area). `Event::MovedToBattle.subject()` == iid,
            // so only the moved Digimon's own `[When Moving]` fires here.
            let event = Event::MovedToBattle { iid, owner: t };
            sim.emit_trigger(event.clone(), 0)?;
            // M2 (BT5-044): the broadcast `When::WhenDigimonMovesToBattle` observers on BOTH
            // sides' OTHER instances — a card reacting to ANOTHER (incl. the opponent's, Q1328) move.
            // Fired right after the self emit (mirroring `enqueue_won_battle_observers`).
            sim.enqueue_moved_observers(iid, &event, 0)?;
            Ok(Some(iid))
        })
    }

    pub(super) fn move_battle_instance_to_breeding(
        &mut self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<Option<Iid>, NeedDecision> {
        if !self.read_query(|reader| reader.battle_can_move_to_breeding(iid, controller))? {
            self.refuse(Some(iid), FailReason::NotEligible);
            return Ok(None);
        }
        if self.read_query(|reader| reader.immune_to_current_effect(iid, source, controller))? {
            self.refuse_immune(iid, source);
            return Ok(None);
        }
        if !self.prepare_battle_move(
            iid,
            Some(controller),
            LeaveKind::MovedToBreeding,
            generation,
        )? {
            return Ok(None);
        }
        self.atomic_step(|sim| {
            // An immediate reaction can occupy the destination or change the moving Digimon.
            if !sim.read_query(|reader| reader.battle_can_move_to_breeding(iid, controller))? {
                sim.refuse(Some(iid), FailReason::NotEligible);
                return Ok(None);
            }
            if sim.read_query(|reader| reader.immune_to_current_effect(iid, source, controller))? {
                sim.refuse_immune(iid, source);
                return Ok(None);
            }
            let facts = sim.capture_card_at_event(iid)?;
            sim.move_field_instance(iid, FieldZone::Breeding);
            sim.emit_trigger(
                Event::LeftBattle {
                    members: vec![crate::state::Departure {
                        iid,
                        by_player: Some(controller),
                        battle: false,
                        kind: LeaveKind::MovedToBreeding,
                        facts,
                    }],
                },
                generation,
            )?;
            Ok(Some(iid))
        })
    }

    /// §4-17-3/4/5: keep the entity and its effects, cancel its pending activations.
    fn move_field_instance(&mut self, iid: Iid, destination: FieldZone) {
        let Some((owner, from, index)) = self.find_field_instance(iid) else {
            return;
        };
        self.game
            .pending
            .retain(|effect| effect.iid != Some(iid) || effect.kind == PendingKind::Processing);
        let inst = self.game.detach_field(owner, from, index);
        self.events.push(ClientEvent::Moved {
            player: owner,
            from: if from == FieldZone::Battle {
                Zone::BattleArea
            } else {
                Zone::Breeding
            },
            to: if destination == FieldZone::Battle {
                Zone::BattleArea
            } else {
                Zone::Breeding
            },
            cards: vec![inst.top().cloned()],
            from_iid: Some(iid),
        });
        self.game
            .land_field(crate::state::FieldArrival::Move(MoveArrival(
                owner,
                destination,
                inst,
            )));
    }

    /// The §8-1-2-1 digivolve-line COST pick: labels are the distinct costs; the prompt carries
    /// [`PickIntent::DigivolveCost`] (the UI titles it "digivolve cost", not "choose one") and
    /// the card being digivolved INTO as `source`. Single-cost auto-resolves like `ask_mode`.
    pub(super) fn ask_digivolve_cost(
        &mut self,
        chooser: Pid,
        labels: Vec<PromptText>,
        into: Option<CardId>,
        label: PromptText,
    ) -> Result<usize, NeedDecision> {
        let n = labels.len();
        if n <= 1 {
            return Ok(0);
        }
        if let Some(value) =
            self.read_answer(DecisionScope::default(), chooser, None, None, |answer| {
                if let Answer::Number(k) = answer
                    && (0..n as i32).contains(k)
                {
                    return Some(*k as usize);
                }
                None
            })
        {
            return Ok(value);
        }
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::ChooseMode {
                labels,
                target_iids: Vec::new(),
                decline: None,
            },
            prompt: DecisionPrompt {
                selection_order: Vec::new(),
                processing_label: None,
                effect_ref: None,
                cause_effect_ref: None,
                reveal_rest: None,
                source: into,
                timing: None,
                intent: PickIntent::DigivolveCost,
                counter_window: false,
                attack: None,
                inherited_from: None,
                invoked_from: None,
                link: false,
                label: Some(label),
                source_iid: None,
                prevention: None,
                cause: None,
                cause_invoked_from: None,
                cause_owner: None,
                cause_cards: Vec::new(),
                dp_explanations: Vec::new(),
                cause_timing: None,
                cause_granted: false,
                cause_inherited: false,
                cause_link: false,
                revealed: Vec::new(),
                inspection: None,
                pending_skip: None,
                unavailable_bool_answer: None,
                untrashable_options: Vec::new(),
                answer_rejection: None,
                cause_deletion: None,
                warnings: Vec::new(),
                assembly_notes: Vec::new(),
            },
        }))
    }

    /// Ask `chooser` to pick one of `labels` modes (0..len) — a "choose one" rule decision.
    /// `labels.len() <= 1` auto-resolves to 0. Mirrors the replay machinery of the `pick_*`/
    /// `choose_optional` family. `intent` must make the bare slug labels understandable on
    /// their own ([`Decision::is_explained`]); a generic mode pick belongs in
    /// [`Self::ask_mode_labeled`] instead.
    pub(super) fn ask_mode(
        &mut self,
        chooser: Pid,
        labels: Vec<String>,
        intent: PickIntent,
    ) -> Result<usize, NeedDecision> {
        if labels.len() <= 1 {
            return Ok(0);
        }
        self.ask_mode_forced(chooser, labels, intent)
    }

    /// Like [`ask_mode`] but ALWAYS pauses for a decision, even with a single option — for the
    /// breeding phase, which must stop every turn so the player skips it themselves.
    /// Other mode choices keep [`ask_mode`]'s lone-option auto-resolve. `labels` must be non-empty
    /// (index 0 is the answer for the single option).
    pub(super) fn ask_mode_forced(
        &mut self,
        chooser: Pid,
        labels: Vec<String>,
        intent: PickIntent,
    ) -> Result<usize, NeedDecision> {
        let n = labels.len();
        if let Some(value) =
            self.read_answer(DecisionScope::default(), chooser, None, None, |answer| {
                if let Answer::Number(k) = answer
                    && (0..n as i32).contains(k)
                {
                    return Some(*k as usize);
                }
                None
            })
        {
            return Ok(value);
        }
        Err(NeedDecision::new(Decision {
            chooser,
            // Engine-system mode labels are language-neutral slugs/numbers the UI
            // localizes by key — wrap uniformly, never card-authored 4-language text.
            kind: DecisionKind::ChooseMode {
                labels: labels.into_iter().map(PromptText::uniform).collect(),
                target_iids: Vec::new(),
                decline: None,
            },
            prompt: DecisionPrompt::system(intent),
        }))
    }

    /// [`ask_mode`] carrying a `source` + `label` — for the engine-fixed mode
    /// picks that pick an attack TARGET (the ＜?＞ end-of-turn / forced attack windows), so the
    /// prompt says what the choice is and which card drives it (the bare `decline / player / <iid>`
    /// labels alone read as nonsense). Same single-option auto-resolve as `ask_mode`.
    pub(super) fn ask_mode_labeled(
        &mut self,
        chooser: Pid,
        labels: Vec<String>,
        source: &str,
        label: &PromptText,
    ) -> Result<usize, NeedDecision> {
        // Engine-system mode labels are language-neutral slugs/numbers the UI localizes by key.
        let labels = labels.into_iter().map(PromptText::uniform).collect();
        self.ask_mode_labeled_targets(chooser, labels, Vec::new(), source, label)
    }

    /// [`ask_mode_labeled`] whose modes are already written in the four languages — an
    /// engine-BUILT label (a DigiXros requirement line), not a slug for the UI to look up.
    pub(super) fn ask_mode_prompts(
        &mut self,
        chooser: Pid,
        labels: Vec<PromptText>,
        source: &str,
        label: &PromptText,
    ) -> Result<usize, NeedDecision> {
        self.ask_mode_labeled_targets(chooser, labels, Vec::new(), source, label)
    }

    /// [`ask_mode_labeled`] whose modes reference field Digimon (`target_iids` parallel to
    /// `labels`, `None` for the non-Digimon slots) — the attack windows, where the UI should
    /// show the actual target card rather than the bare-iid slug.
    pub(super) fn ask_mode_labeled_targets(
        &mut self,
        chooser: Pid,
        labels: Vec<PromptText>,
        target_iids: Vec<Option<Iid>>,
        source: &str,
        label: &PromptText,
    ) -> Result<usize, NeedDecision> {
        self.ask_mode_labeled_targets_scoped(
            chooser,
            labels,
            target_iids,
            source,
            label,
            DecisionScope::default(),
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn ask_mode_labeled_targets_scoped(
        &mut self,
        chooser: Pid,
        labels: Vec<PromptText>,
        target_iids: Vec<Option<Iid>>,
        source: &str,
        label: &PromptText,
        scope: DecisionScope,
        decline: Option<usize>,
    ) -> Result<usize, NeedDecision> {
        let n = labels.len();
        if let Some(value) = self.read_answer(
            scope,
            chooser,
            decline.map(|k| Answer::Number(k as i32)),
            (n <= 1).then_some(Answer::Number(0)),
            |answer| {
                if let Answer::Number(k) = answer
                    && ((n == 0 && *k == 0) || (0..n as i32).contains(k))
                {
                    return Some(*k as usize);
                }
                None
            },
        ) {
            return Ok(value);
        }
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::ChooseMode {
                labels,
                target_iids,
                decline,
            },
            prompt: DecisionPrompt::system_labeled(
                PickIntent::ModeChoice,
                source.to_string(),
                label.clone(),
            ),
        }))
    }

    pub(super) fn pass(&mut self) -> Result<(), NeedDecision> {
        if !self.read_query(|r| r.can_pass())? {
            return Ok(());
        }
        let before = self.game.memory;
        self.game.memory = if self.game.turn == 0 { -3 } else { 3 };
        if self.game.memory != before {
            self.events.push(ClientEvent::MemoryChanged {
                to: self.game.memory,
            });
        }
        Ok(())
    }

    /// §6-6: when the turn-end condition holds, run the ending turn's processing — the
    /// `Phase::Main` arm of [`Sim::advance_phase`]: `[End of Turn]` triggers, the
    /// Vortex/Overclock/Execute/Engage windows, EOT pendings, buff aging and the handover
    /// itself — leaving the board at the NEW turn's `Phase::Unsuspend`. The new turn is NOT
    /// opened here: the action commits at the handover and the engine chains a
    /// separate [`Action::OpenTurn`] step for the opening. A §6-6-4 postponed end (memory
    /// pushed back mid-processing) returns with `phase` still `Main` — nothing committed.
    ///
    pub(super) fn end_turn_if_over(&mut self) -> Result<(), NeedDecision> {
        if self.game.result.is_some() {
            return Ok(()); // §1-2: the game is over — no more turns.
        }
        if self.game.phase == Phase::Main && self.read_query(|r| r.turn_should_end())? {
            self.advance_phase()?;
            self.settle()?;
        }
        Ok(())
    }

    /// §6-2..6-5: open the current turn — auto-advance from the freshly handed-over (or
    /// freshly set-up, turn one) Unsuspend phase up to Main, pausing on any decision raised
    /// on the way (e.g. the Breeding hatch choice, §6-4). This is the body of the
    /// system [`Action::OpenTurn`] step, chained by the engine after every handover commit —
    /// turn one opens through the very same step, so all turns are uniform. Bounded by a
    /// guard (only three phases precede Main).
    pub(crate) fn open_turn_to_main(&mut self) -> Result<(), NeedDecision> {
        let turn_count = self.game.turn_count;
        let mut guard = 0;
        // Stop at handover: the engine commits this opening before starting the next one.
        while self.game.phase != Phase::Main
            && self.game.turn_count == turn_count
            && self.game.result.is_none()
            && guard < 8
        {
            self.advance_phase()?;
            self.settle()?;
            guard += 1;
        }
        Ok(())
    }

    /// §6-1-2: advance exactly one phase. Unsuspend → Draw → Breeding → Main, and
    /// Main → (end of turn, §6-6) hand over to the other player at their Unsuspend.
    pub(super) fn advance_phase(&mut self) -> Result<(), NeedDecision> {
        // §1-2-2: a decided game has no further phase. Guarded at the entry so every caller
        // stops here — the opening loop, the turn-end check, and an external `AdvancePhase`
        // sent to a board the draw-phase deck-out left mid-opening (the api layer never
        // gates on `legal_actions`): no phase runs and no question (the hatch choice) is asked.
        if self.game.result.is_some() {
            return Ok(());
        }
        let t = self.game.turn;
        match self.game.phase {
            Phase::Unsuspend => {
                // §7-1-2-1: old placements may attack before unsuspending; new start-effect plays may not.
                let turn_count = self.game.turn_count;
                for zone in [FieldZone::Battle, FieldZone::Breeding] {
                    for inst in self.game.field_states_mut(t, zone) {
                        if inst.entered_turn < turn_count {
                            *inst.played_this_turn = false;
                        }
                    }
                }
                // §6-2-1-1: `[Start of Your Turn]` fires BEFORE unsuspending.
                self.emit_turn_player_trigger(Event::PhaseStarted(Phase::Unsuspend))?;
                // NEW (EX5-065 Sayo & Koh): `[Start of Opponent's Turn]` fires for the
                // NON-turn player at the same instant (both settle together below; §15-4-3 turn-player
                // priority orders any co-pending effects). A DISTINCT event so a `[Start of Your Turn]`
                // (`When::StartOf(Phase::Unsuspend)`) box never cross-fires — the M2 Main-phase mirror.
                self.emit_non_turn_player_trigger(Event::OpponentTurnStarted)?;
                self.settle()?;
                if self.game.result.is_some() {
                    return Ok(());
                }
                // §6-2-1-2: finish all turn-start processing before checking, still before unsuspending.
                if self.read_query(|r| r.turn_should_end())? {
                    self.events
                        .push(ClientEvent::TurnEndBeforeUnsuspend { player: t });
                    self.finish_turn()?;
                    if self.game.turn != t || self.game.result.is_some() {
                        // §6-2: this unsuspend phase has ended even without unsuspending.
                        self.consume_unsuspend_phase_markers(t, turn_count);
                        return Ok(());
                    }
                    self.events
                        .push(ClientEvent::TurnEndPostponed { player: t });
                }
                let cant_unsuspend: Vec<Iid> = self.read_op_query(|reader| {
                    reader.game.players[t]
                        .battle
                        .iter()
                        .map(|i| i.iid)
                        .filter(|&iid| reader.restricted(iid, Restriction::Unsuspend))
                        .collect()
                })?;
                // §6-2-1: unsuspend the turn player's field cards simultaneously.
                let mut to_unsuspend: Vec<Iid> = Vec::new();
                for inst in self.game.field_states_mut(t, FieldZone::Battle) {
                    if !cant_unsuspend.contains(&inst.iid) && *inst.suspended {
                        to_unsuspend.push(inst.iid);
                    }
                }
                // §16-11 `<Reboot>`: the NON-turn player's `<Reboot>` Digimon also
                // unsuspend during the opponent's unsuspend phase (gathered first to
                // avoid a borrow clash with `has_keyword`). A3: a "can't unsuspend" restriction
                // (ST17-08) blocks even ＜Reboot＞ — its window covers "until the end of their turn",
                // i.e. this opponent unsuspend phase.
                let reboots: Vec<Iid> = self.read_op_query(|reader| {
                    reader.game.players[1 - t]
                        .battle
                        .iter()
                        .map(|i| i.iid)
                        .filter(|&iid| {
                            reader.has_keyword(iid, Property::Reboot)
                                && !reader.restricted(iid, Restriction::Unsuspend)
                        })
                        .collect()
                })?;
                // §3-4-7: breeding unsuspends without ordinary battle-area observers.
                for inst in self.game.field_states_mut(t, FieldZone::Breeding) {
                    *inst.suspended = false;
                }
                to_unsuspend.extend(reboots);
                self.unsuspend_together(&to_unsuspend, 0, false)?;
                // V4: resolve any `When::WhenUnsuspended` triggers (ST18-12) now — a stable §17-1-2
                // point. A no-op for every set without such a reactor (no pending was enqueued).
                self.settle()?;
                if self.game.result.is_some() {
                    return Ok(());
                }
                self.consume_unsuspend_phase_markers(t, turn_count);
                self.game.phase = Phase::Draw;
            }
            Phase::Draw => {
                // §6-3-1-1: the first player draws 0 on their very first turn — and with no
                // draw there is no deck-out either.
                if self.game.turn_count > 0 {
                    // §1-2-3-2: a player with 0 cards in their deck at their draw phase loses —
                    // the OPPONENT wins. Judged on the deck state before drawing, as the rule is
                    // worded; an EFFECT draw on an empty deck stays a silent no-op (`op_draw`).
                    // The entry guard above guarantees `winner` is still unset here, so the
                    // write is unconditional; an out-of-range `t` neither draws nor decides
                    // anything.
                    if self.game.player(t).is_some_and(|p| p.deck.is_empty()) {
                        self.game.result = Some(crate::GameResult::Win { player: 1 - t });
                    } else {
                        self.apply_sequence(vec![Op::Draw { player: t, n: 1 }], None, t, 0)?;
                    }
                }
                if self.game.result.is_some() {
                    return Ok(());
                }
                self.game.phase = Phase::Breeding;
            }
            Phase::Breeding => {
                self.breeding_phase(t)?;
                self.game.phase = Phase::Main;
                // A1 (ST15): `[Start of Your Main Phase]` fires every time the turn reaches Main
                // (NOT gated on `turn_count`). Turn-player-only, mirroring the Unsuspend
                // `[Start of Your Turn]` emit — kept SEPARATE so a card with both boxes doesn't
                // double-fire (`When::StartOf(Phase::Main)` ≠ `When::StartOf(Phase::Unsuspend)`).
                self.emit_turn_player_trigger(Event::PhaseStarted(Phase::Main))?;
                // M2 (EX3-024 Slayerdramon): `[Start of Opponent's Main Phase]` fires for
                // the NON-turn player at the same instant (both settle together below; §15-4-3
                // turn-player priority orders any co-pending effects). A DISTINCT event so a
                // `[Start of Your Main Phase]` box never cross-fires on the opponent's Main.
                self.emit_non_turn_player_trigger(Event::OpponentMainPhaseStarted)?;
                self.settle()?;
            }
            Phase::Main => self.finish_turn()?,
        }
        Ok(())
    }

    /// A named phase is spent after all its effects, including an early handover.
    fn consume_unsuspend_phase_markers(&mut self, player: Pid, turn_count: u32) {
        self.game
            .next_unsuspend_phase_locks
            .retain(|lock| lock.player != player || !lock.due(turn_count));
        for zone in [FieldZone::Battle, FieldZone::Breeding] {
            for mut inst in self.game.field_states_mut(player, zone) {
                inst.buffs
                    .retain(|buff| !buff.unsuspend_marker_due(turn_count));
            }
        }
    }

    /// Resolve §6-6 from the current phase, retaining it if the turn end is postponed.
    fn finish_turn(&mut self) -> Result<(), NeedDecision> {
        let t = self.game.turn;
        // §6-6 end of turn: `[End of Your Turn]` (turn player) + N2
        // `[End of Opponent's Turn]` (the non-turn player reacts to THIS turn
        // ending), then hand over. Both fire at the same instant; §15-4-3 turn-player
        // priority orders any co-pending effects.
        self.queue_end_turn_keywords(t)?;
        self.emit_turn_player_trigger(Event::TurnEnded)?;
        self.emit_non_turn_player_trigger(Event::OpponentTurnEnded)?;
        self.enqueue_security_triggers(t, &Event::TurnEnded, When::EndOfTurn, 0)?;
        self.enqueue_security_triggers(
            1 - t,
            &Event::OpponentTurnEnded,
            When::EndOfOpponentTurn,
            0,
        )?;
        self.queue_end_turn_processing()?;
        self.settle()?;
        if self.game.result.is_some() {
            return Ok(());
        }
        let live: Vec<Iid> = self
            .game
            .players
            .iter()
            .flat_map(|player| player.battle.iter().chain(&player.breeding))
            .map(|card| card.iid)
            .collect();
        self.game
            .pending_eot_deletes
            .retain(|delete| live.contains(&delete.iid));
        self.game
            .pending_future_leaves
            .retain(|leave| live.contains(&leave.iid));
        self.game
            .pending_eot_returns
            .retain(|returning| live.contains(&returning.iid));
        // §6-6-4: postponing the turn end continues the original phase without aging buffs.
        if !self.read_query(|r| r.turn_should_end())? {
            return Ok(());
        }
        // §15-12: "until end of turn" modifiers expire now. A Digimon kept
        // alive only by an expiring +DP buff must then be §17-deleted — the
        // caller (run_action / advance_turn_if_over) settles right after this
        // advance_phase, and settle() now re-runs the rule check. (Recurring
        // bug: expired buff but no re-check ⇒ a 0-DP instance lingers.)
        self.clear_expiring_buffs(self.game.turn_count); // §15-12: age at this turn's end
        self.game.used_counts.clear(); // §15-14-1: per-turn use counts reset each turn
        self.game.digimon_attacked_this_turn = false; // N2: reset the per-turn attack flag
        self.game.digivolved_this_turn = false; // (BT1-007): reset the digivolve flag
        self.game.next_digivolve_discount = 0; // A8 ＜Delay＞: "this turn" discount expires
        self.game.next_digivolve_discount_cond = None;
        self.game.next_digivolve_return_effects.clear();
        self.game.no_battle_deletion_this_turn = false; // NEW-8: "for the turn" expires
        self.game.next_digisorption_window = None; // NEW-4: "this turn" window expires
        // M5 (BT8-097): the "can't play Digimon by effects until the end of THEIR
        // turn" lock clears when the LOCKED player's own turn ends (`t` is the ending turn
        // player). Set on the opponent's turn → that turn `t` is the locked player → clears
        // now (Q1776); set on your own `[Main]` → the OPPONENT is locked, so it survives your
        // handover and clears at the end of the opponent's turn. Both collapse to "clear iff
        // the ending turn is the locked one".
        if self.game.cant_play_digimon_by_effect == Some(t) {
            self.game.cant_play_digimon_by_effect = None;
        }
        // G-B (BT20-020): the Tamer-play lock clears under the SAME "clear iff the
        // ending turn is the locked one" discipline as its Digimon twin above.
        if self.game.cant_play_tamer_by_effect == Some(t) {
            self.game.cant_play_tamer_by_effect = None;
        }
        // N6 (BT23-014): the from-trash effect-play lock clears under the SAME
        // "clear iff the ending turn is the locked one" discipline as its full-zone twins.
        if self.game.cant_play_from_trash_by_effect == Some(t) {
            self.game.cant_play_from_trash_by_effect = None;
        }
        // M4 (EX3-012): the DP-thresholded one-shot play lock clears under the SAME
        // "clear iff the ending turn is the locked one" discipline (Volcanicdramon runs on the
        // controller's turn locking the OPPONENT → survives the controller's handover, clears
        // at the end of the opponent's own turn — "until the end of THEIR turn", Q6508).
        if matches!(self.game.cant_play_digimon_under_dp_by_effect, Some((p, _)) if p == t) {
            self.game.cant_play_digimon_under_dp_by_effect = None;
        }
        // GAP-14move (EX7-014): the DP-thresholded MOVE lock (its own flag) clears
        // under the SAME "clear iff the ending turn is the locked one" discipline as the play
        // twin above (Volcanicdramon runs on the controller's turn locking the OPPONENT →
        // survives the controller's handover, clears at the end of the opponent's own turn).
        if matches!(self.game.cant_move_digimon_under_dp_by_effect, Some((p, _)) if p == t) {
            self.game.cant_move_digimon_under_dp_by_effect = None;
        }
        // P2-1 (BT20-037): the "can't activate [On Play] effects until the end of
        // THEIR turn" lock clears under the same "clear iff the ending turn is the locked one"
        // discipline (BT20-037 runs on the controller's turn locking the OPPONENT, so it survives
        // the controller's handover and clears at the end of the opponent's own turn).
        if self.game.cant_on_play_effects_by == Some(t) {
            self.game.cant_on_play_effects_by = None;
        }
        // M4 (BT9-103): the "cards can't be added to opp security by opp effects
        // until the end of your opponent's turn" lock clears when the LOCKED player's own
        // turn ends — same "clear iff the ending turn is the locked one" discipline as the
        // play-by-effect lock above (Kongou's `[Main]` runs on YOUR turn locking the OPPONENT,
        // so it survives your handover and clears at the end of the opponent's turn, Q1908).
        if self.game.no_effect_security_adds_for == Some(t) {
            self.game.no_effect_security_adds_for = None;
        }
        // M5 (EX3-073): the "opponent's [Security] effects can't activate" flag holds
        // the SUPPRESSOR and lasts only their own turn ("for the turn") — cleared when the
        // SUPPRESSOR's turn ends (`t == suppressor`), unlike the "until THEIR turn" locks above.
        if self.game.security_effects_suppressed_by == Some(t) {
            self.game.security_effects_suppressed_by = None;
        }
        // GG8 (BT13-075): the "opp cost-10+ can't attack players until the end of
        // their turn" bar clears at the restricted player's own turn-end (the bar carries that
        // player). `attack_legal` also gates on `turn_count <= until`, so this is belt-and-
        // suspenders — but it keeps the flag from lingering in serialized state.
        if let Some((restricted, _)) = self.game.opp_cost10plus_cant_attack_players
            && restricted == t
        {
            self.game.opp_cost10plus_cant_attack_players = None;
        }
        // N5 (BT23-024): the "can't suspend except the highest-cost" bar clears at
        // the locked player's own turn-end — same belt-and-suspenders as the GG8 bar above
        // (`suspend_locked_by_highest_cost` also gates on `turn_count <= until`).
        if let Some((locked, _)) = self.game.opp_cant_suspend_except_highest
            && locked == t
        {
            self.game.opp_cant_suspend_except_highest = None;
        }
        self.game.pending_eot_memory.clear();
        self.game.pending_eot_returns.clear();
        self.game
            .pending_eot_deletes
            .retain(|delete| delete.expires_turn.is_none());
        self.game.turn = 1 - t;
        self.game.turn_count += 1;
        self.game.phase = Phase::Unsuspend;
        // Frame: the handover flips turn/phase and clears the per-turn locks with
        // no event of its own — give the flip a board so the UI can show the
        // turn changing hands as its own step.
        self.refresh_persistent_order()?;
        self.mark_turn_handover();
        Ok(())
    }

    /// Run ONE [`crate::FuturePlay`]: play 1 `card` from `from_zones` (hand/trash) without paying
    /// the cost — asked as "you may" for 「登場できる」 (BT13-089), unasked for 「登場させる」
    /// (EX4-058/071). A missing copy is a legal whiff (the schedule's own cost was paid when it was
    /// made). Only Hand/Trash are scanned, mirroring `cards::common::play_one_card_from_zones`.
    pub(super) fn play_scheduled_future(
        &mut self,
        fp: &FuturePlay,
        gate: Option<bool>,
        scope: DecisionScope,
        generation: u32,
        pending: &PendingEffect,
    ) -> Result<(), NeedDecision> {
        let p = fp.controller;
        if p >= 2 {
            return Ok(());
        }
        // Build the (zone, index, card) candidate list: cards in `from_zones` matching the name.
        let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
        for &zone in &fp.from_zones {
            if zone == Zone::Hand {
                self.probe_scan_zone(ZoneId::Hand(p))?;
            }
            let cards = match zone {
                Zone::Hand => &self.game.players[p].hand,
                Zone::Trash => &self.game.players[p].trash,
                _ => continue, // only private hand / public trash sources are modelled
            };
            for (i, c) in cards.iter().enumerate() {
                // Match by NAME (the usual "play 1 [Name]" form, alias-aware) OR by exact card
                // NUMBER — robust regardless of which identifier the scheduling card stored.
                if c == &fp.card
                    || self
                        .registry
                        .get(c)
                        .is_some_and(|d| crate::card_def::name_is(d, &fp.card))
                {
                    cands.push((zone, i, c.number().clone()));
                }
            }
        }
        if cands.is_empty() {
            return Ok(()); // no copy to play — a legal whiff (the cost was already paid)
        }
        // The prompts name the scheduling card (`fp.card` is a name, not a number).
        let source: &str = fp.source.as_deref().unwrap_or(&fp.card);
        // 「登場できる」 asks the labeled yes/no gate; 「登場させる」 goes straight to the pick.
        if !fp.mandatory
            && !self
                .ask_processing_gate(p, source, &FUTURE_PLAY_GATE, gate, scope)
                .map_err(|question| self.stamp_processing_prompt(pending, question))?
        {
            return Ok(());
        }
        self.push_processing_started(pending);
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let selection = self
            .choose_exact_cards_labeled(p, opts, 1, source, &FUTURE_PLAY_PICK)
            .map_err(|mut question| {
                if let DecisionKind::ChooseCards { zones, .. } = &mut question.0.kind {
                    *zones = cands
                        .iter()
                        .map(|(zone, _, _)| {
                            if *zone == Zone::Trash {
                                CardZone::Trash
                            } else {
                                CardZone::Hand
                            }
                        })
                        .collect();
                }
                if let Err(stop) = self.read_query(|reader| {
                    reader.describe_play_options(&mut question.0, p, CardZone::Hand, None, |_| true)
                }) {
                    return stop;
                }
                self.stamp_processing_prompt(pending, question)
            })?;
        let Some(pick) = selection else {
            return Ok(());
        };
        let Some(&idx) = pick.first() else {
            return Ok(());
        };
        let Some((zone, src_idx, _card)) = cands.get(idx).cloned() else {
            return Ok(());
        };
        // The shared zone-play path removes the card and plays it free — and it PEEKS the
        // effect-play lock first (§15-1-3: BT8-097 / the `NoEffectDigimonPlays` board lock /
        // BT14-017's DP threshold, plus BT23-014 when the copy comes from the trash, Q6249), so a
        // barred copy stays in its zone and the refusal is recorded. The schedule entry is
        // consumed either way: the drain took it out before this ran. `Payment::WithoutPaying` —
        // the schedule's own "by deleting this Digimon" cost was paid at scheduling time.
        // A1: the source zone rides through as the play's provenance.
        self.play_card_from_zone(
            p,
            zone,
            src_idx,
            Payment::WithoutPaying,
            true,
            false,
            generation,
        )?;
        Ok(())
    }

    /// §8-3-2-1: the top must still be a Digimon with a card underneath.
    pub(super) fn process_burst_pending(&mut self, iid: Iid) -> Result<bool, NeedDecision> {
        let Some((player, index)) = self.find_instance(iid) else {
            return Ok(false);
        };
        if self.game.players[player].battle[index].stack.len() < 2 {
            return Ok(false);
        }
        let is_digimon = self.read_op_query(|reader| {
            reader
                .board
                .live_top(reader.registry, iid)
                .is_some_and(|card| card.is_digimon())
        })?;
        if !is_digimon {
            return Ok(false);
        }
        let Some(top) = self.remove_top_card(ZoneId::Under(iid, UnderPile::Stack)) else {
            return Ok(false);
        };
        self.trash_or_remove_stack(player, vec![top]);
        Ok(true)
    }

    /// Enqueue a phase/turn-wide event's triggers, but only for the **turn player**'s
    /// cards — i.e. `[Start of Your Turn]` / `[End of Your Turn]`. (The non-turn player's
    /// `[Start of Opponent's Turn]` / `[End of Opponent's Turn]` variants ride the mirror
    /// `emit_non_turn_player_trigger` at the same phase points — wired
    /// `Event::OpponentTurnStarted` beside the Unsuspend `[Start of Your Turn]` emit.)
    pub(super) fn emit_turn_player_trigger(&mut self, event: Event) -> Result<(), NeedDecision> {
        let t = self.game.turn;
        for r in
            self.read_op_query(|reader| reader.collect_responders(&event, Category::Trigger))?
        {
            if r.controller != t {
                continue;
            }
            self.queue_pending(PendingEffect {
                display_grant: r.display_grant.clone(),
                processing: None,
                prior_position: None,
                origin: r.origin,
                sequence: 0,
                iid: r.iid,
                source: r.source,
                effect_idx: r.effect_idx,
                controller: r.controller,
                event: event.clone(),
                generation: 0,
                owned_scan: r.owned,
                added_timing: None,
                granter: r.granter,
                granted_source: r.granted_source,
                anchor: r.anchor,
                kind: PendingKind::Effect,
            })?;
        }

        Ok(())
    }

    /// N2: enqueue `event`'s responders owned by the NON-turn player only — the mirror of
    /// [`Self::emit_turn_player_trigger`], used for `[End of Opponent's Turn]` so it never
    /// disturbs the turn player's `[End of Your Turn]` effects.
    pub(super) fn emit_non_turn_player_trigger(
        &mut self,
        event: Event,
    ) -> Result<(), NeedDecision> {
        let t = self.game.turn;
        for r in
            self.read_op_query(|reader| reader.collect_responders(&event, Category::Trigger))?
        {
            if r.controller == t {
                continue;
            }
            self.queue_pending(PendingEffect {
                display_grant: r.display_grant.clone(),
                processing: None,
                prior_position: None,
                origin: r.origin,
                sequence: 0,
                iid: r.iid,
                source: r.source,
                effect_idx: r.effect_idx,
                controller: r.controller,
                event: event.clone(),
                generation: 0,
                owned_scan: r.owned,
                added_timing: None,
                granter: r.granter,
                granted_source: r.granted_source,
                anchor: r.anchor,
                kind: PendingKind::Effect,
            })?;
        }

        Ok(())
    }

    /// NEW-4: an engine-level yes/no for `chooser` carrying a card source +
    /// label (the BT3-103 ＜Digisorption＞ window's gate, which has no live field instance to read
    /// prompts off) — mirrors [`Self::choose_optional`]'s replay machinery. There is deliberately
    /// no bare variant: an unexplained yes/no fails [`Decision::is_explained`].
    pub(super) fn ask_yesno_labeled(
        &mut self,
        chooser: Pid,
        source: &str,
        label: &PromptText,
    ) -> Result<bool, NeedDecision> {
        self.ask_yesno_labeled_futile(chooser, source, label, false)
    }

    /// [`Self::ask_yesno_labeled`] that can mark the ask as one the very next rule
    /// check would undo (a DpZero-caused prevent that cannot lift DP above 0). The serial §16
    /// prevent gates use this so the single-candidate path warns like the menu does;
    /// everything else passes `false`.
    ///
    /// The mark rides the shared [`ChoiceWarning`] list rather than a `futile` flag of
    /// its own — one kind of "this does nothing" marker, whatever produced it. `option: None` is
    /// the yes/no's own answer (there is no option list to index into).
    pub(super) fn ask_yesno_labeled_futile(
        &mut self,
        chooser: Pid,
        source: &str,
        label: &PromptText,
        futile: bool,
    ) -> Result<bool, NeedDecision> {
        if let Some(value) = self.read_answer(
            DecisionScope::default(),
            chooser,
            Some(Answer::Bool(false)),
            None,
            |answer| {
                if let Answer::Bool(b) = answer {
                    return Some(*b);
                }
                None
            },
        ) {
            return Ok(value);
        }
        let mut prompt = DecisionPrompt::system_labeled(
            PickIntent::MayActivate,
            source.to_string(),
            label.clone(),
        );
        if futile {
            prompt.warnings.push(ChoiceWarning {
                blocked: None,
                source_zone: None,
                option: None,
                kind: WarningKind::NoEffect(NoEffectReason::UndoneImmediately),
                card: Some(source.to_string()),
            });
        }
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::YesNo,
            prompt,
        }))
    }

    /// NEW-4: pick EXACTLY one of `options` (the suspend target), carrying the BT3-103
    /// window's source + label. Auto-resolves a single option (forced) — like
    /// `Ctx::pick_*` it never asks when there's no real choice; `None` only when `options` is empty.
    pub(super) fn choose_required_labeled(
        &mut self,
        chooser: Pid,
        options: Vec<Iid>,
        source: &str,
        label: &PromptText,
    ) -> Result<Option<Iid>, NeedDecision> {
        if options.is_empty() {
            return Ok(None);
        }
        if options.len() == 1 {
            return Ok(options.first().copied()); // forced — no question
        }
        if let Some(value) = self.read_answer(
            DecisionScope::default(),
            chooser,
            Some(Answer::Iids(Vec::new())),
            None,
            |answer| {
                if let Answer::Iids(chosen) = answer
                    && chosen.len() == 1
                    && chosen.iter().all(|x| options.contains(x))
                {
                    return Some(chosen.first().copied());
                }
                None
            },
        ) {
            return Ok(value);
        }
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::ChooseDigimon {
                options,
                min: 1,
                max: 1,
                allow_none: false,
            },
            prompt: DecisionPrompt::system_labeled(
                PickIntent::Choose,
                source.to_string(),
                label.clone(),
            ),
        }))
    }

    /// [`Self::choose_exact_cards_labeled`] whose options are cards under ONE instance: `pile`
    /// carries the host and each option's real slot in it, so the UI can label every tile with
    /// its depth — the only thing telling two copies of one card apart.
    pub(super) fn choose_exact_cards_in_pile(
        &mut self,
        chooser: Pid,
        options: Vec<CardId>,
        count: usize,
        pile: (Iid, Vec<usize>),
        source: &str,
        label: &PromptText,
    ) -> Result<Option<Vec<usize>>, NeedDecision> {
        self.choose_cards_labeled_masked(
            chooser,
            options,
            Vec::new(),
            Some(pile),
            count,
            count,
            source,
            label,
        )
    }

    /// M2 (BT7-112 Susanoomon): pick EXACTLY `count` cards from a presented loose-card
    /// list (`options`, here the eligible hand+trash cards for the spirit place-cost), carrying a
    /// Source + label. The card is in hand (no live field instance to read prompts off), so
    /// this mirrors `choose_required_labeled` but over `ChooseCards` (index answers). Returns the
    /// chosen indices into `options`. Forced when `options.len() == count` (no real choice). `None`
    /// only when fewer than `count` candidates exist (the caller already gated legality, so this is
    /// defensive — the line wouldn't be offered).
    pub(super) fn choose_exact_cards_labeled(
        &mut self,
        chooser: Pid,
        options: Vec<CardId>,
        count: usize,
        source: &str,
        label: &PromptText,
    ) -> Result<Option<Vec<usize>>, NeedDecision> {
        self.choose_cards_labeled_masked(
            chooser,
            options,
            Vec::new(),
            None,
            count,
            count,
            source,
            label,
        )
    }

    /// Pick between `min` and `max` of `options`; `hidden[i]` marks an option whose identity the
    /// chooser may not see (the option string is then a placeholder); `pile` names the instance
    /// whose cards the options are AND each option's real slot in it — one value, because a host
    /// without the slots makes the client count the options instead, which is only the same number
    /// when the whole pile is offered. `None` when `options` cannot supply `min`; forced without a
    /// question when the whole list must go.
    #[allow(clippy::too_many_arguments)] // one window, its bounds and its labels
    pub(super) fn choose_cards_labeled_masked(
        &mut self,
        chooser: Pid,
        options: Vec<CardId>,
        hidden: Vec<bool>,
        pile: Option<(Iid, Vec<usize>)>,
        min: usize,
        max: usize,
        source: &str,
        label: &PromptText,
    ) -> Result<Option<Vec<usize>>, NeedDecision> {
        self.choose_cards_count_masked(
            chooser,
            options,
            hidden,
            pile,
            (min, max),
            false,
            Vec::new(),
            source,
            label,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn choose_cards_count_masked(
        &mut self,
        chooser: Pid,
        options: Vec<CardId>,
        hidden: Vec<bool>,
        pile: Option<(Iid, Vec<usize>)>,
        bounds: (usize, usize),
        allow_none: bool,
        untrashable: Vec<usize>,
        source: &str,
        label: &PromptText,
    ) -> Result<Option<Vec<usize>>, NeedDecision> {
        let (min, max) = bounds;
        if options.len().saturating_sub(untrashable.len()) < min {
            return Ok(None);
        }
        if !allow_none && options.len() == min && min == max {
            return Ok(Some((0..min).collect())); // forced — no question
        }
        if let Some(value) = self.read_answer(
            DecisionScope::default(),
            chooser,
            Some(Answer::Indices(Vec::new())),
            None,
            |answer| {
                if let Answer::Indices(chosen) = answer
                    && ((allow_none && chosen.is_empty()) || (min..=max).contains(&chosen.len()))
                    && chosen
                        .iter()
                        .all(|&i| i < options.len() && !untrashable.contains(&i))
                    && {
                        // No duplicate indices (each presented card chosen at most once).
                        let mut s = chosen.clone();
                        s.sort_unstable();
                        s.dedup();
                        s.len() == chosen.len()
                    }
                {
                    return Some(Some(chosen.clone()));
                }
                None
            },
        ) {
            return Ok(value);
        }
        let len = options.len();
        let (piles, positions) = match pile {
            Some((host, positions)) => (vec![host; len], positions),
            None => (Vec::new(), Vec::new()),
        };
        let mut prompt =
            DecisionPrompt::system_labeled(PickIntent::Choose, source.to_string(), label.clone());
        prompt.untrashable_options = untrashable;
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::ChooseCards {
                locations: Vec::new(),
                options,
                min: u8::try_from(min).unwrap_or(u8::MAX),
                max: u8::try_from(max).unwrap_or(u8::MAX),
                zones: Vec::new(),
                name_keys: Vec::new(),
                hidden,
                piles,
                positions,
                allow_none,
            },
            prompt,
        }))
    }

    /// §16-12: `chooser` DECLARES a number in `[min, max]`, carrying a source +
    /// label. The engine-side twin of [`Ctx::pick_number_prompt`] — the `<De-Digivolve>` declaration
    /// is made while the OP is being applied, where no `Ctx` exists (the same reason
    /// [`Self::choose_exact_cards_labeled`] exists for the cost pick).
    ///
    /// `min >= max` auto-resolves to `min` WITHOUT asking: a range holding one number is not a
    /// question, and §16-12-3 forbids declaring 0, so `<De-Digivolve 1>` is settled before the UI
    /// ever hears about it. A recorded answer outside `[min, max]` is rejected and the decision
    /// re-raised (a paused game resumed against a changed board cannot smuggle in an old number).
    pub(super) fn choose_number_labeled(
        &mut self,
        chooser: Pid,
        min: i32,
        max: i32,
        sense: NumberSense,
        source: &str,
        label: &PromptText,
    ) -> Result<i32, NeedDecision> {
        if min >= max {
            return Ok(min); // forced — no question
        }
        if let Some(value) =
            self.read_answer(DecisionScope::default(), chooser, None, None, |answer| {
                if let Answer::Number(n) = answer
                    && *n >= min
                    && *n <= max
                {
                    return Some(*n);
                }
                None
            })
        {
            return Ok(value);
        }
        Err(NeedDecision::new(Decision {
            chooser,
            kind: DecisionKind::ChooseNumber { min, max, sense },
            prompt: DecisionPrompt::system_labeled(
                PickIntent::DeclareNumber,
                source.to_string(),
                label.clone(),
            ),
        }))
    }
}

impl Reader<'_> {
    pub(super) fn resolve_duration(&self, d: Duration, holder: Pid) -> Duration {
        resolve_turn_duration(d, holder, self.board.turn(), self.board.turn_count())
    }

    /// §6-5: whether `Pass` (end the turn by handing memory to the opponent) is legal now —
    /// only in the Main phase. Shared by `pass` and `legal_actions`.
    pub(crate) fn can_pass(&self) -> bool {
        self.game.phase == Phase::Main
    }

    /// §6-1-4: compare opponent memory to the current turn-end threshold.
    pub(super) fn turn_should_end(&self) -> bool {
        // The turn ends when the NON-turn-player (`1 - turn`) has at least `threshold` memory on
        // their side. `memory_from(game, 1 - turn)` is the opponent-of-the-turn-player's signed
        // memory (`+` = their side); the default threshold is 1 — i.e. memory crossing to the
        // opponent's side ends the turn (§6-1-4). For `turn == 0` this is `memory < 0`, for
        // `turn == 1` it is `memory > 0` (the original two-branch form, now single-sourced through
        // `memory_from` so A3c can shift only the constant).
        // `turn` is always 0/1; `1usize.saturating_sub` / a wrapping concern is moot, but compute the
        // opponent with a panic-free flip (a degenerate `turn >= 2` reads as opponent 0, a no-op edge).
        let opp = if self.game.turn == 0 { 1 } else { 0 };
        let raiser = self.turn_end_raiser();
        let threshold = if raiser.is_some() { 3 } else { 1 };
        let opp_memory = crate::state::memory_from(self.game, opp);
        // The raise only BIT when the default threshold would have ended the turn here —
        // asked on every board read, it is otherwise true with nothing to show for it.
        #[cfg(test)]
        if let Some(card) = raiser
            && (1..3).contains(&opp_memory)
        {
            crate::trace::record_field("rules", card);
        }
        opp_memory >= threshold
    }

    /// Q2452: the raised turn-end threshold does not change Blitz's opponent-memory ≥1 condition.
    fn turn_end_raiser(&self) -> Option<&'static str> {
        self.rule_lock_source(|lock, holder| {
            holder == self.game.turn && matches!(lock, RuleLock::TurnEndConditionOppMemory3)
        })
    }
}

impl Reader<'_> {
    /// §6-4 breeding→battle promotion candidate: the index of the FIRST breeding Digimon that is
    /// [`breeding_movable`] AND not barred by a GAP-14move "can't move Digimon ≤N DP" lock (EX7-014).
    /// The single source shared by `breeding_phase` (offering the "move" option) and
    /// `move_breeding_to_battle` (performing it, incl. `Op::MoveBreedingToBattle`), so the DP-move lock
    /// gates BOTH the phase choice and effect-driven moves. `None` = no eligible Digimon / OOB pid.
    pub(in crate::internals) fn breeding_move_candidate(&self, t: Pid) -> Option<usize> {
        self.game
            .players
            .get(t)?
            .breeding
            .iter()
            .position(|i| self.breeding_can_move(i.iid))
    }

    pub(in crate::internals) fn battle_can_move_to_breeding(
        &self,
        iid: Iid,
        executor: Pid,
    ) -> bool {
        let Some((owner, FieldZone::Battle, _)) = crate::state::find_field_instance(self.game, iid)
        else {
            return false;
        };
        self.game
            .players
            .get(owner)
            .is_some_and(|side| side.breeding.is_empty())
            && self
                .board
                .live_field_top(self.registry, iid)
                .is_some_and(|card| breeding_movable(&card))
            && !self.cant_move_digimon_under_dp_by(executor, iid)
    }

    pub(in crate::internals) fn breeding_can_move(&self, iid: Iid) -> bool {
        matches!(
            crate::state::find_field_instance(self.game, iid),
            Some((_, FieldZone::Breeding, _))
        ) && self
            .board
            .live_field_top(self.registry, iid)
            .is_some_and(|card| breeding_movable(&card) && !self.cant_move_digimon_under_dp(iid))
    }
}

fn resolve_turn_duration(d: Duration, holder: Pid, turn: Pid, turn_count: u32) -> Duration {
    let c = turn_count;
    let on_holder_turn = turn == holder;
    match d {
        Duration::UntilEndOfYourNextTurn => Duration::UntilEndOfTurnCount(if on_holder_turn {
            c.saturating_add(2)
        } else {
            c.saturating_add(1)
        }),
        Duration::UntilEndOfOpponentsNextTurn => Duration::UntilEndOfTurnCount(if on_holder_turn {
            c.saturating_add(1)
        } else {
            c.saturating_add(2)
        }),
        other => other,
    }
}

pub(in crate::internals) struct HatchArrival(Pid, FieldZone, Instance);
impl HatchArrival {
    pub(in crate::internals) fn into_parts(self) -> (Pid, FieldZone, Instance) {
        (self.0, self.1, self.2)
    }
}

pub(in crate::internals) struct MoveArrival(Pid, FieldZone, Instance);
impl MoveArrival {
    pub(in crate::internals) fn into_parts(self) -> (Pid, FieldZone, Instance) {
        (self.0, self.1, self.2)
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    // ── N1: `[When Moving]` — the §6-4 breeding→battle move self-trigger ──

    // A Lv.3 whose `[When Moving]` draws 1 (the canary).
    static MOVER: CardDef = CardDef {
        number: "T-MOVER",
        name: "Movemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::WhenMoving,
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

    // §4-17-1 / Appendix A: the breeding→battle MOVE fires the moved Digimon's own
    // `[When Moving]`; a normal play does NOT (a play is not a move). Revert the
    // `emit_trigger(Event::MovedToBattle …)` in `breeding_phase` → the move draw disappears.
    #[test]
    fn when_moving_fires_on_breeding_move_not_on_play() {
        let reg = Registry::new(vec![&MOVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Draw;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[0].hand = vec!["T-MOVER".into()];
        g.players[0].breeding.push(inst(7, &["T-MOVER"]));
        // egg deck empty → the breeding choice is [nothing, move].
        let mut e = Engine::new(g, &reg);
        // Draw → Breeding (draws 1 for the turn).
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        // Breeding → Main: the §6-4 mode choice pauses; answer "move" (index 1).
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        match e
            .decision()
            .expect("breeding decision")
            .kind
            .selection_kind()
        {
            DecisionKind::ChooseMode { labels, .. } => {
                let slugs: Vec<&str> = labels.iter().map(|l| l.en.as_ref()).collect();
                assert_eq!(slugs, vec!["nothing", "move"]);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7),
            "the breeding Digimon moved to battle"
        );
        assert!(c.players[0].breeding.is_empty());
        // deck 5 − 1 (draw phase) − 1 (the [When Moving] trigger) = 3.
        assert_eq!(c.players[0].deck.len(), 3, "the move fired [When Moving]");
        assert_eq!(c.players[0].hand.len(), 3, "T-MOVER + 2 draws");
        // A normal PLAY of the same card is NOT a move → no extra draw.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "a play must not fire [When Moving]"
        );
    }

    // ③: in a `manual_breeding_skip` game (production), an EMPTY breeding (no hatch — egg
    // deck empty; no move — breeding empty) must STILL pause for the turn player to skip manually,
    // not auto-resolve and vanish. Reverting `ask_mode_forced` → `ask_mode` in `breeding_phase`
    // makes the lone "nothing" auto-resolve even with the flag set → the AwaitDecision below fails.
    #[test]
    fn empty_breeding_pauses_when_manual_skip_set() {
        let reg = Registry::new(vec![&MOVER]); // registry content irrelevant — breeding is empty
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Draw;
        g.turn_count = 1;
        g.memory = 5;
        g.manual_breeding_skip = true; // production match flag
        g.players[0].deck = vec!["T-FILL".into(); 5];
        // breeding empty + egg deck empty → the only breeding option is "nothing".
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle); // Draw → Breeding
        // Breeding → Main: with only "nothing" AND the flag, ③ must STILL pause rather than skip.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        match e
            .decision()
            .expect("breeding decision")
            .kind
            .selection_kind()
        {
            DecisionKind::ChooseMode { labels, .. } => {
                let slugs: Vec<&str> = labels.iter().map(|l| l.en.as_ref()).collect();
                assert_eq!(slugs, vec!["nothing"]);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        assert_eq!(
            e.committed().phase,
            Phase::Main,
            "skipping breeding advances to Main"
        );
    }

    // GAP-14move (EX7-014 Volcanicdramon): a "can't MOVE Digimon ≤N DP" lock bars the ≤N
    // breeding Digimon from graduating (§6-4-1-2), while the SEPARATE "can't PLAY" lock (EX3-012 /
    // BT14-017) must NOT — the red line. Revert `breeding_move_candidate`'s move-gate → case (a)
    // wrongly graduates and the "move" option reappears.
    #[test]
    fn move_lock_bars_breeding_promotion_but_play_lock_does_not() {
        let reg = Registry::new(vec![&MOVER]);
        // (a) MOVE lock on the ≤6000 mover → "move" is not offered; it stays in breeding.
        {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Draw;
            g.turn_count = 1;
            g.memory = 5;
            g.players[0].deck = vec!["T-FILL".into(); 5];
            g.players[0].breeding.push(inst(7, &["T-MOVER"]));
            g.cant_move_digimon_under_dp_by_effect = Some((0, 6000));
            let mut e = Engine::new(g, &reg);
            assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle); // Draw
            // Breeding: only "nothing" is legal (move barred) → auto-resolves, no pause.
            assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
            let c = e.committed();
            assert!(
                c.players[0].battle.iter().all(|i| i.iid != 7),
                "the move-locked ≤6000 Digimon did NOT graduate"
            );
            assert!(!c.players[0].breeding.is_empty(), "it stayed in breeding");
        }
        // (b) PLAY lock on the same mover (red line): it STILL graduates — play locks don't gate moves.
        {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Draw;
            g.turn_count = 1;
            g.memory = 5;
            g.players[0].deck = vec!["T-FILL".into(); 5];
            g.players[0].breeding.push(inst(7, &["T-MOVER"]));
            g.cant_play_digimon_under_dp_by_effect = Some((0, 6000));
            let mut e = Engine::new(g, &reg);
            assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle); // Draw
            // Breeding: [nothing, move] both legal → pauses; choose "move".
            assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
            assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
            assert!(
                e.committed().players[0].battle.iter().any(|i| i.iid == 7),
                "a play-only lock must NOT bar the breeding move (GAP-14move red line)"
            );
        }
    }

    // The default (flag unset, as every engine test / non-production game) keeps the old turn flow:
    // an empty breeding auto-resolves "nothing" with NO decision — so the whole engine suite is
    // unaffected by ③. (Guards against accidentally making the pause unconditional.)
    #[test]
    fn empty_breeding_auto_skips_by_default() {
        let reg = Registry::new(vec![&MOVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Draw;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].deck = vec!["T-FILL".into(); 5];
        // manual_breeding_skip defaults false.
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle); // Draw → Breeding
        // Breeding → Main: lone "nothing" auto-resolves, no decision raised.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().phase,
            Phase::Main,
            "empty breeding auto-skipped"
        );
    }
}
