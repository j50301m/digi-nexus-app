use super::*;
use crate::card_def::identity::CardIdentity;

// Descriptive prompts for the engine-fixed KEYWORD / rule decision steps (they used to
// raise a bare `system(PickIntent)` — "decline / player / 6" with no context). Each names the
// keyword + the choice; the call site passes the keyword-bearing card as the prompt `source`.
use crate::decision::prompt::catalog::engine_sim_attack::FORCE_ATTACK_TARGET;
use crate::decision::prompt::catalog::engine_sim_attack::RAID_RETARGET;
use crate::decision::prompt::catalog::engine_sim_attack::VORTEX_ATTACK;
// NEW-2 (EX11-062 Shoto Kazama): the ＜Vortex＞ offer widened by a "can also attack players"
// permission — the opponent player joins the Digimon targets.
use crate::decision::prompt::catalog::engine_sim_attack::EXECUTE_ATTACK;
use crate::decision::prompt::catalog::engine_sim_attack::VORTEX_ATTACK_ANY;
// NEW-1 (EX12-019/060) ＜Engage＞: the unrestricted end-of-turn attack offer.
// zh terms are the OFFICIAL card-face ones (hk: 《突襲》 / cn: 《急袭》) — an invented
// translation here reads as a keyword the player has never seen on any card.
use crate::decision::prompt::catalog::engine_sim_attack::ALLIANCE_ALLY;
use crate::decision::prompt::catalog::engine_sim_attack::BLITZ_ATTACK;
use crate::decision::prompt::catalog::engine_sim_attack::COLLISION_FORCED_BLOCK;
use crate::decision::prompt::catalog::engine_sim_attack::COUNTER;
use crate::decision::prompt::catalog::engine_sim_attack::ENGAGE_ATTACK;
use crate::decision::prompt::catalog::engine_sim_attack::OPTIONAL_ANY_ATTACK;
use crate::decision::prompt::catalog::engine_sim_attack::OPTIONAL_DIGIMON_ATTACK;
use crate::decision::prompt::catalog::engine_sim_attack::OVERCLOCK_SACRIFICE;
// M4 (BT7-055 Ebonwumon): the granted unsuspend tax — a per-instance gate at the single
// unsuspend choke (Q1596-1600). The owner decides whether to pay and which hand cards to trash.
use crate::decision::prompt::catalog::engine_sim_attack::UNSUSPEND_TAX_GATE;
use crate::decision::prompt::catalog::engine_sim_attack::UNSUSPEND_TAX_TRASH;

/// A3 §11-3 / §16-26: one offered Counter option at counter timing — a battle-area `[Counter]`
/// effect on a field instance, OR a `{Hand}[Counter]` card in the defender's hand (a ＜Blast
/// Digivolve＞). Threaded through `choose_counter` so a hand card (no field iid) and a field
/// instance share one optional pick, while §11-3-2 "only ONE Counter per attack" still holds.
#[derive(Clone, Copy)]
enum CounterOption {
    /// A battle-area instance whose top/inherited effect is a `[Counter]`.
    Field(Iid),
    /// The defender's hand card at this index, a `{Hand}[Counter]` (＜Blast Digivolve＞).
    Hand(usize),
}

/// N11b: the §11 attack-legality waivers, bundled. ＜Vortex＞'s old single
/// `end_of_turn_keyword` bool waived BOTH the §16-16 turn-end gate AND §7-1-2-1 summoning
/// sickness; ST22-08's plain "[End of Your Turn] this Digimon may attack" must waive only the
/// former, so the two waivers are independent flags. `suspend_on_declare` rides along so
/// legality can apply the N8 §11-2-5 "can't declare with a Digimon that can't suspend" gate
/// only to attacks that DO suspend.
#[derive(Clone, Copy, serde::Serialize)]
pub(crate) struct AttackFlags {
    /// Effect-granted declarations can occur outside the Main phase (§6-6-2).
    pub(crate) by_effect: bool,
    /// Waive the §16-16 "turn would end → only ＜Blitz＞ attacks" gate (this attack IS the
    /// end-of-turn window).
    pub(crate) bypass_turn_end: bool,
    /// Waive §7-1-2-1 summoning sickness ("can attack the turn it was played").
    pub(crate) bypass_sickness: bool,
    /// The §11-2 declaration suspends the attacker (＜Overclock＞ §16-34 attacks "without
    /// suspending" and passes false).
    pub(crate) suspend_on_declare: bool,
    /// G4 (BT12-083 Arresterdramon:SM Q4998): waive the §11-2-5 "the attacker must be
    /// UNSUSPENDED" legality gate, so a "may attack without suspending" effect may attack EVEN WHILE
    /// already suspended, including ＜Overclock＞ (§16-34).
    pub(crate) bypass_suspended: bool,
    /// N1 (BT20-072/079) §16-38 ＜Execute＞: waive the §11-2-7-1 "a Digimon target must be
    /// SUSPENDED" rule. Execute and a scoped effect permission can set this for one declaration;
    /// it does not grant a persistent `may_attack_unsuspended` modifier to the attacker.
    pub(crate) allow_unsuspended_target: bool,
    /// NEW-8 (EX11-068 Violet Inboots): this attack is the §16-38 ＜Execute＞ end-of-turn
    /// attack — threaded onto `Event::Attacking { by_execute }` so a reactor can scope "if attacking by
    /// ＜Execute＞ …". Only `EXECUTE` sets it (a dedicated flag, NOT a reuse of `allow_unsuspended_target`,
    /// whose meaning is the target-rule waiver — keeping the two concepts separable).
    pub(crate) by_execute: bool,
    pub(crate) by_blitz: bool,
}

impl AttackFlags {
    /// A normal §11-2 Main-phase action.
    pub(crate) const NORMAL: AttackFlags = AttackFlags {
        by_effect: false,
        bypass_turn_end: false,
        bypass_sickness: false,
        suspend_on_declare: true,
        bypass_suspended: false,
        allow_unsuspended_target: false,
        by_execute: false,
        by_blitz: false,
    };
    /// An effect can declare after memory crosses zero (Q1240). Other legality still applies.
    pub(crate) const EFFECT: AttackFlags = AttackFlags {
        by_effect: true,
        bypass_turn_end: true,
        ..Self::NORMAL
    };

    fn effect_scope(scope: OptionalAttackScope) -> Self {
        Self {
            allow_unsuspended_target: matches!(
                scope,
                OptionalAttackScope::DigimonIncludingUnsuspended
            ),
            ..Self::EFFECT
        }
    }

    /// V1 §16-33 ＜Vortex＞: waives sickness + the turn-end gate, suspends normally.
    pub(crate) const VORTEX: AttackFlags = AttackFlags {
        by_effect: true,
        bypass_turn_end: true,
        bypass_sickness: true,
        suspend_on_declare: true,
        bypass_suspended: false,
        allow_unsuspended_target: false,
        by_execute: false,
        by_blitz: false,
    };
    /// §16-34: attacks a player without suspending; ordinary play-turn restrictions remain.
    pub(crate) const OVERCLOCK: AttackFlags = AttackFlags {
        by_effect: true,
        bypass_turn_end: true,
        bypass_sickness: false,
        suspend_on_declare: false,
        bypass_suspended: true,
        allow_unsuspended_target: false,
        by_execute: false,
        by_blitz: false,
    };
    /// N11b (ST22-08): "[End of Your Turn] this Digimon may attack" — only the turn-end gate
    /// is waived (no "can attack the turn it was played" text), suspends normally.
    pub(crate) const END_OF_TURN: AttackFlags = AttackFlags {
        by_effect: true,
        bypass_turn_end: true,
        bypass_sickness: false,
        suspend_on_declare: true,
        bypass_suspended: false,
        allow_unsuspended_target: false,
        by_execute: false,
        by_blitz: false,
    };
    /// G4 (BT12-083 Arresterdramon:SM Q4998): "[End of Your Turn] this Digimon may attack
    /// WITHOUT suspending" — the turn-end gate is waived AND the attack does not suspend on declare
    /// AND it may be declared EVEN WHILE the attacker is already suspended (`bypass_suspended`).
    /// Summoning sickness still applies (no "can attack the turn it was played" text).
    pub(crate) const END_OF_TURN_NO_SUSPEND: AttackFlags = AttackFlags {
        by_effect: true,
        bypass_turn_end: true,
        bypass_sickness: false,
        suspend_on_declare: false,
        bypass_suspended: true,
        allow_unsuspended_target: false,
        by_execute: false,
        by_blitz: false,
    };
    /// §16-38: suspends to attack even an unsuspended opponent Digimon, then deletes itself.
    pub(crate) const EXECUTE: AttackFlags = AttackFlags {
        by_effect: true,
        bypass_turn_end: true,
        bypass_sickness: false,
        suspend_on_declare: true,
        bypass_suspended: false,
        allow_unsuspended_target: true,
        by_execute: true,
        by_blitz: false,
    };
}

/// The remainder of a declared attack, resumed after its enclosing effect finishes.
#[derive(Clone, serde::Serialize)]
pub(super) struct AttackContinuation {
    attack_id: u64,
    attacker: Iid,
    flags: AttackFlags,
    owner: Option<Pid>,
    cause: Option<PauseCause>,
    execute_effect: Option<EventEffect>,
    generation: u32,
}

impl AttackContinuation {
    pub(super) fn retain_cause(
        &mut self,
        first_attack: u64,
        registry: &Registry,
        source: EffectSource<'_>,
        controller: Pid,
    ) {
        if self.attack_id >= first_attack && self.cause.is_none() {
            self.cause = Some(PauseCause::new(source, controller, registry));
        }
    }
}

impl<'a> Sim<'a> {
    /// Complete an ordinary action or keyword attack. A pause keeps the in-flight draft;
    /// successful completion clears this attack and its modifiers.
    /// Effect ops share declaration but finish their attack after the enclosing effect body.
    pub(super) fn attack(
        &mut self,
        attacker: Iid,
        target: AttackTarget,
        flags: AttackFlags,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some(attack) = self.declare_attack(attacker, target, flags, generation)? else {
            return Ok(false);
        };
        self.finish_attack(attack)?;
        Ok(true)
    }

    fn effect_attack(
        &mut self,
        attacker: Iid,
        target: AttackTarget,
        flags: AttackFlags,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some(attack) = self.declare_attack(attacker, target, flags, generation)? else {
            return Ok(false);
        };
        // No effect root: resume after the enclosing rule processing completes.
        self.pending_effect_attacks
            .push((self.applying_completion_root, attack));
        Ok(true)
    }

    pub(super) fn finish_effect_attacks(
        &mut self,
        root: Option<usize>,
    ) -> Result<(), NeedDecision> {
        let Some(root) = root else {
            return Ok(());
        };
        self.drain_effect_attacks(Some(root))
    }

    pub(super) fn finish_rule_attacks(&mut self) -> Result<(), NeedDecision> {
        self.drain_effect_attacks(None)
    }

    fn drain_effect_attacks(&mut self, root: Option<usize>) -> Result<(), NeedDecision> {
        while let Some(index) = self
            .pending_effect_attacks
            .iter()
            .position(|(owner, _)| *owner == root)
        {
            let (_, attack) = self.pending_effect_attacks.remove(index);
            self.finish_attack(attack)?;
        }
        Ok(())
    }

    fn finish_attack(&mut self, attack: AttackContinuation) -> Result<(), NeedDecision> {
        let AttackContinuation {
            attack_id,
            attacker,
            flags,
            owner,
            cause,
            execute_effect,
            generation,
        } = attack;
        let mut result = self.run_attack(attacker).map(|proceeds| {
            if !proceeds && self.game.result.is_none() {
                self.attack_ready(attacker, false);
            }
        });
        if result.is_ok() && self.game.result.is_none() && flags.by_execute {
            result = self
                .delete_scheduled(attacker, owner, execute_effect, generation)
                .and_then(|_| self.settle());
        }
        if let (Some(cause), Err(pause)) = (&cause, &mut result) {
            cause.stamp(&mut pause.0);
        }
        // A paused draft keeps the current attack. Replay rebuilds the continuation.
        if result.is_ok() {
            self.clear_attack_modifiers(attack_id);
            self.game.current_attack = None;
        }
        result
    }

    fn declare_attack(
        &mut self,
        attacker: Iid,
        target: AttackTarget,
        flags: AttackFlags,
        generation: u32,
    ) -> Result<Option<AttackContinuation>, NeedDecision> {
        // §11-1/§11-2-7: an illegal declaration is a no-op (a real UI never offers it).
        if !self.read_query(|r| r.attack_legal(attacker, target, flags))? {
            self.refuse(Some(attacker), FailReason::NotEligible);
            return Ok(None);
        }
        let attacker_card = self.top_face(attacker);
        let attacker_owner = self.find_instance(attacker).map(|(p, _)| p);
        let execute_effect = match (&attacker_card, attacker_owner) {
            (Some(card), Some(owner)) if flags.by_execute => Some(self.capture_effect_event(
                EffectSource::effect(card, BoxIdx::Keyword).on_instance(Some(attacker)),
                owner,
            )?),
            _ => None,
        };
        let target_card = match target {
            AttackTarget::Digimon(t) => self.top_face(t),
            AttackTarget::Player => None,
        };
        let attack_id = self.game.next_attack_id;
        let Some(next) = attack_id.checked_add(1) else {
            self.fault.set(Some(EngineFault::InvalidCardIdentity));
            return Ok(None);
        };
        self.game.next_attack_id = next;
        self.game.current_attack = Some(AttackState {
            attack_id,
            attacker,
            target,
            attacker_card,
            // The declared target is also the current one until a switch moves it — the
            // `declared_*` pair is the immutable copy `set_current_target` never touches.
            target_card: target_card.clone(),
            declared_target: Some(target),
            declared_target_card: target_card,
            ended: false,
            piercing_pending: false,
            // NEW-8 (EX11-068 Violet Inboots): record whether this is the §16-38 ＜Execute＞
            // attack, so a `When::WhenYouAttack` reactor can read it off `Game::current_attack` (live
            // through the `run_attack` settle where the reactor resolves). Cheaper than an
            // `Event::Attacking` field (100+ explicit match/construction sites across the corpus).
            by_execute: flags.by_execute,
        });
        self.game.digimon_attacked_this_turn = true;
        let target_ref = match target {
            AttackTarget::Digimon(iid) => Some(self.card_ref(iid)),
            AttackTarget::Player => None,
        };
        self.events.push(ClientEvent::AttackDeclared {
            attack_id: Some(attack_id),
            owner: attacker_owner,
            attacker: self.card_ref(attacker),
            target: target_ref,
            switched: false,
            by_blitz: flags.by_blitz,
        });
        if flags.suspend_on_declare {
            self.suspend(attacker, generation, false)?;
        }
        self.mark_settled();
        self.emit_attacking(attacker, target, generation)?;
        Ok(Some(AttackContinuation {
            attack_id,
            attacker,
            flags,
            owner: attacker_owner,
            cause: None,
            execute_effect,
            generation,
        }))
    }

    /// End-of-attack processing (including Execute) has completed, even if the attacker left.
    fn clear_attack_modifiers(&mut self, attack_id: u64) {
        let keep = |duration: Duration| duration != Duration::UntilEndOfAttack(attack_id);
        let mut expired = Vec::new();
        for mut inst in self.game.all_field_states_mut() {
            inst.buffs.retain(|buff| keep(buff.duration));
            for (index, effect) in inst.installed.iter().enumerate().rev() {
                if !keep(effect.expires) {
                    expired.push((inst.iid, index));
                }
            }
        }
        for (iid, index) in expired {
            self.remove_installed_effect(iid, index);
        }
        self.game.timed_auras.retain(|aura| keep(aura.until));
        self.game
            .timed_field_restrictions
            .retain(|restriction| keep(restriction.until));
        for player in 0..2 {
            self.game
                .age_security_buffs(player, |duration| keep(*duration));
        }
        self.game.timed_option_locks.retain(|lock| keep(lock.1));
        self.game.dp_attribution.retain(|entry| keep(entry.expires));
    }

    /// The [`Op::EndTheAttack`] arm of [`Sim::apply_op`] (BT5-111): flag the in-flight attack as
    /// ended (§11-2-7 / §11-6); `run_attack` checks the flag after the `[When Attacking]` /
    /// counter point and short-circuits to the §11-6 end. Outside an attack there is nothing
    /// to end.
    pub(super) fn op_end_the_attack(&mut self) -> bool {
        let Some(a) = self.game.current_attack.as_mut() else {
            self.refuse(None, FailReason::NoContext);
            return false;
        };
        if a.ended {
            self.refuse(None, FailReason::NoChange);
            return false;
        }
        a.ended = true;
        true
    }

    /// V5: the in-flight attack's CURRENT target (`None` only outside an attack — defensive).
    fn current_target(&self) -> Option<AttackTarget> {
        self.game.current_attack.as_ref().map(|a| a.target)
    }

    pub(super) fn current_attack_id(&self) -> Option<u64> {
        self.game.current_attack.as_ref().map(|a| a.attack_id)
    }

    /// M5: whether the in-flight attack has been "ended" by an effect
    /// ([`Op::EndTheAttack`]). `false` outside an attack (defensive).
    fn current_attack_ended(&self) -> bool {
        self.game.current_attack.as_ref().is_some_and(|a| a.ended)
    }

    /// Each actual change triggers immediately; derived effects wait until the body completes.
    pub(super) fn set_current_target(
        &mut self,
        target: AttackTarget,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some(attack) = self.game.current_attack.as_ref() else {
            self.refuse(None, FailReason::NoContext);
            return Ok(false);
        };
        let attacker = attack.attacker;
        // §11-2-7-3: the current target cannot be selected again.
        if attack.target == target {
            self.refuse(Some(attacker), FailReason::NoChange);
            return Ok(false);
        }
        if self.read_query(|reader| reader.attack_target_locked())? {
            self.refuse(Some(attacker), FailReason::Prohibited);
            return Ok(false);
        }
        let target_card = match target {
            AttackTarget::Digimon(t) => self.top_face(t),
            AttackTarget::Player => None,
        };
        if let Some(attack) = self.game.current_attack.as_mut() {
            attack.target = target;
            attack.target_card = target_card;
        }
        self.emit_trigger(Event::TargetSwitched { attacker }, generation)?;
        Ok(true)
    }

    /// Piercing triggers with battle effects; its resolved processing happens later (Q3931).
    fn enqueue_piercing(
        &mut self,
        event: &Event,
        winner_owner: Option<Pid>,
        loser_owner: Option<Pid>,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        let Event::WonBattle { winner, .. } = event else {
            return Ok(());
        };
        let Some(attack) = self
            .game
            .current_attack
            .as_ref()
            .filter(|a| a.attacker == *winner)
        else {
            return Ok(());
        };
        let attack_id = attack.attack_id;
        let Some(controller) = winner_owner.filter(|p| loser_owner.is_some_and(|q| q != *p)) else {
            return Ok(());
        };
        if !self.read_query(|r| r.has_keyword(*winner, Property::Piercing))? {
            return Ok(());
        }
        let Some(source) = self.top_face(*winner) else {
            return Ok(());
        };
        self.queue_pending(PendingEffect {
            display_grant: None,
            processing: None,
            prior_position: None,
            origin: None,
            sequence: 0,
            iid: Some(*winner),
            source,
            effect_idx: 0,
            controller,
            event: event.clone(),
            generation,
            owned_scan: false,
            added_timing: None,
            granter: None,
            granted_source: None,
            anchor: None,
            kind: PendingKind::Piercing { attack_id },
        })
    }

    pub(super) fn activate_piercing(
        &mut self,
        pe: &PendingEffect,
        attack_id: u64,
    ) -> Result<(), NeedDecision> {
        if !self.read_query(|r| r.piercing_pending_is_live(pe, attack_id))? {
            return Ok(());
        }
        let Some(iid) = pe.iid else {
            return Ok(());
        };
        if let Some(attack) = self.game.current_attack.as_mut() {
            attack.piercing_pending = true;
        }
        self.events.push(ClientEvent::KeywordActivated {
            card: self.card_ref(iid),
            keyword: Kw::Piercing,
            inherited_from: None,
            attack_id: Some(attack_id),
        });
        Ok(())
    }

    /// Effects and Raid display the new target; blocking has its own display fact.
    pub(super) fn announce_target_switch(&mut self) {
        let Some(attack) = self.game.current_attack.as_ref() else {
            return;
        };
        let attacker = attack.attacker;
        let target = match attack.target {
            AttackTarget::Digimon(t) => Some(self.card_ref(t)),
            AttackTarget::Player => None,
        };
        self.events.push(ClientEvent::AttackDeclared {
            attack_id: self.current_attack_id(),
            owner: self.find_instance(attacker).map(|(p, _)| p),
            attacker: self.card_ref(attacker),
            target,
            switched: true,
            by_blitz: false,
        });
    }

    /// §11 attack processing reads the live target; declaration facts remain in the attack state.
    fn run_attack(&mut self, attacker: Iid) -> Result<bool, NeedDecision> {
        // The attacker's owner (== the turn player; `attack_legal` checked it) drives the defender
        // side and the §11-5-1-2 win check below.
        let Some((ap, _)) = self.find_instance(attacker) else {
            return Ok(false);
        };
        self.settle()?;
        // §11-2-7-4 / §11-5-1-4: if the attacker left the battle area, the attack fails.
        if self.game.result.is_some() || self.find_instance(attacker).is_none() {
            return Ok(false);
        }
        // M5 (BT5-111 box3): a `When::WhenOpponentAttacks` reactor resolving in the settle
        // above may have "ended the attack" (§11-2-7 / §11-6, Q1388). If so, short-circuit straight
        // to §11-6 end — SKIP ＜Alliance＞/＜Raid＞/Counter/Block/battle/security (the attack does not
        // succeed), but still run the `[End of Attack]` tail (Q1390). It's a timing change, not a
        // target, so it works even vs an effect-immune attacker (Q1389: nothing targets the attacker).
        if self.current_attack_ended() {
            return self.end_of_attack(attacker).map(|()| false);
        }
        let defender = 1 - ap;
        // §11-3 Counter Timing: the non-turn player may activate ONE `[Counter]` (§11-3-2) — a
        // battle-area `[Counter]` OR a `{Hand}[Counter]` (A3 ＜Blast Digivolve＞).
        self.probe_scan_zone(ZoneId::Hand(defender))?;
        let reads = self.live_reads(None, false);
        let counters = self.all_counter_options(defender, reads.as_ref());
        self.finish_live_reads(reads.as_ref())?;
        // §11-3-1 "may": the window IS the declaration (ruling 87 — a click activates), so it is
        // the only place the defender can decline. A lone hand counter used to be run without it,
        // which forced ＜Blast DNA Digivolve＞ (BT20-045/BT20-081): those have no optional pick to
        // decline through, so the player had no way to say no.
        if let Some(c) = self.choose_counter(defender, counters)? {
            self.activate_counter_option(c, defender)?;
            self.settle()?;
            if self.game.result.is_some() || self.find_instance(attacker).is_none() {
                return Ok(false);
            }
            // Q6490/Q6491 (BT25-103): a `[Counter]` effect may `Op::EndTheAttack` —
            // the same short-circuit as the `[When Attacking]` point above: skip block/battle/
            // security, still run the §11-6 `[End of Attack]` tail.
            if self.current_attack_ended() {
                return self.end_of_attack(attacker).map(|()| false);
            }
        }
        // §11-4 / §12 Block timing. §12-1-5 the current attack-target Digimon can't block itself;
        // whether a block can happen at all is `block_switch_barred`. Read the CURRENT target.
        let current = self.current_target(); // always `Some` here (set by the `attack` wrapper)
        let blockers: Vec<Iid> = self.read_query(|reader| {
            if reader.block_switch_barred() {
                Vec::new()
            } else {
                // §12-1-1 (BT1-034): "can't be blocked by opponent Digimon with no
                // digivolution cards" — excludes only the bare blockers, not those with sources.
                let no_dv_unblockable =
                    reader.restricted(attacker, Restriction::UnblockableByNoDigivolutionCards);
                reader.game.players[defender]
                    .battle
                    .iter()
                    .filter(|i| !i.suspended)
                    .map(|i| i.iid)
                    .filter(|&iid| {
                        reader.has_keyword(iid, Property::Blocker)
                        && reader.is_field_digimon(iid) // §12-1-1 a Blocker Digimon (§4-3-1 incl. egg)
                        && Some(AttackTarget::Digimon(iid)) != current
                        && !reader.restricted(iid, Restriction::Block) // "can't block until …"
                        // N8 §12-1-4: blocking suspends (§12-1-7) — a Digimon that can't
                        // suspend can't be declared a blocker.
                        && !reader.restricted(iid, Restriction::Suspend)
                        // §12-1-1: a no-digivolution-cards blocker is excluded when the
                        // attacker carries the BT1-034 restriction (a blocker WITH sources can still block).
                        && !(no_dv_unblockable
                            && reader
                                .find_instance(iid)
                                .map(|(p, ix)| reader.game.players[p].battle[ix].stack.len())
                                .unwrap_or(0)
                                <= 1)
                    })
                    .collect()
            }
        })?;
        let block_ctx = current.map(|t| (attacker, t));
        // N1 §16-30 ＜Collision＞: while a ＜Collision＞ Digimon is attacking, the opponent is "forced
        // to block whenever possible". Force the §12 block decision (the defender still chooses WHICH
        // blocker) when the attacker carries ＜Collision＞ and ≥1 legal blocker exists; with no legal
        // blocker the empty-options path already auto-declines ("whenever possible" = no-op).
        let force_block = self
            .read_query(|reader| reader.has_keyword(attacker, Property::Collision))?
            && !blockers.is_empty();
        if let Some(blk) = self.choose_optional(
            defender,
            blockers,
            PickIntent::Block,
            block_ctx,
            force_block,
            Some(&COLLISION_FORCED_BLOCK),
        )? {
            self.suspend(blk, 0, false)?; // §12-1-7 block cost, not an effect (V3)
            // §12-1-1 switch target. DEFENCE, NOT A LIVE BUG: `block_switch_barred` above already
            // empties the blocker list under the target lock, and nothing between that read and
            // this line can turn the lock on (the block pick asks a question, the §12-1-7 suspend
            // runs no effect) — so the choke cannot refuse here today. The ＜Raid＞ window earlier
            // in this function already honours the same `set_current_target` contract, and a
            // contract honoured at one of its two call sites is how it rots: if a future lock
            // source ever reaches this point, the block must announce NOTHING rather than run
            // `[When Blocked]` / ＜Blocker＞ / `[When attack target switched]` reactors for a
            // redirect that never happened. Note the §12-1-7 suspend above is already paid by
            // then — unfixable here, and precisely why the offer is suppressed upfront instead.
            if self.set_current_target(AttackTarget::Digimon(blk), 0)? {
                // Display fact: the attack was redirected to the blocker (both still on the field).
                let attacker_ref = self.card_ref(attacker);
                let blocker_ref = self.card_ref(blk);
                self.events.push(ClientEvent::Blocked {
                    attack_id: self.current_attack_id(),
                    attacker: attacker_ref,
                    blocker: blocker_ref,
                });
                self.emit_trigger(Event::Blocked { iid: attacker }, 0)?; // [When Blocked] on attacker
                // N3: the defender USED ＜Blocker＞ to block (ST5-14 Tai) — distinct from the generic
                // Suspended event so a non-block suspend never triggers it.
                self.emit_trigger(
                    Event::Blocking {
                        blocker: blk,
                        owner: defender,
                    },
                    0,
                )?;
            }
            self.settle()?;
            // §11-2-7-4: if the attacker left during block processing, attack fails.
            if self.game.result.is_some() || self.find_instance(attacker).is_none() {
                return Ok(false);
            }
            // BT16-032 ＜Collision＞ Q2627/Q2628: a `[When attack target switched]` reactor (run by the
            // settle above) may `Op::EndTheAttack`. As with the `[When Attacking]` short-circuit (above),
            // an ended attack skips block-battle/security and goes straight to the §11-6 `[End of Attack]`.
            if self.current_attack_ended() {
                return self.end_of_attack(attacker).map(|()| false);
            }
        }
        let proceeds = match self.current_target() {
            Some(AttackTarget::Player) => true,
            Some(AttackTarget::Digimon(target)) => self.find_instance(target).is_some(),
            None => false,
        };
        if proceeds {
            self.attack_ready(attacker, true);
        }
        match self.current_target() {
            // Defensive: an attack with no current target (never reached in practice) just ends.
            None => {}
            Some(AttackTarget::Player) => {
                if self.game.security_count(defender) == 0 {
                    // §11-5-1-2 / §1-2-3-1: 0 security → the attacker's controller wins, UNLESS the
                    // attacker can perform no security checks (`<Security A. -x>` to 0) → just ends.
                    if self.read_query(|r| r.security_check_count(attacker))? > 0 {
                        self.game.result = Some(crate::GameResult::Win { player: ap });
                    }
                } else {
                    self.security_check(attacker, defender)?;
                }
            }
            // §11-5-1-3 / §14: a battle occurs.
            Some(AttackTarget::Digimon(t)) => {
                self.battle(attacker, t, BattleComparison::Rules, 0)?;
                // §14-2-4 / §16-7: battle-triggered effects resolve BEFORE `<Piercing>`.
                self.settle()?;
                if self.game.result.is_some() {
                    return Ok(false);
                }
                // Q3931: consume scheduled processing, not the attacker's current keyword.
                if self
                    .game
                    .current_attack
                    .as_ref()
                    .is_some_and(|a| a.piercing_pending)
                    && self.find_instance(attacker).is_some()
                {
                    self.security_check(attacker, defender)?;
                }
            }
        }
        self.end_of_attack(attacker).map(|()| proceeds) // §11-6 End of Attack
    }

    /// Public presentation boundary, separate from effect-initiated battles.
    fn attack_ready(&mut self, attacker: Iid, proceeds: bool) {
        let Some(attack_id) = self.current_attack_id() else {
            return;
        };
        let target = match self.current_target() {
            Some(AttackTarget::Digimon(iid)) => Some(self.card_ref(iid)),
            _ => None,
        };
        self.events.push(ClientEvent::AttackReady {
            attack_id,
            attacker: self.card_ref(attacker),
            target,
            proceeds,
        });
    }

    /// A10 §11-6 End of Attack: emit the attacker's `[End of Attack]` — only if it is STILL on the
    /// field (per glossary "not if it lost / left play during the attack") — then settle. The single
    /// §11-6 tail, shared by the normal `run_attack` end AND the M5 (BT5-111) "end the attack"
    /// short-circuit (Q1390: `[End of Attack]` still fires when an effect ends the attack).
    fn end_of_attack(&mut self, attacker: Iid) -> Result<(), NeedDecision> {
        if self.game.result.is_some() {
            return Ok(());
        }
        if self.find_instance(attacker).is_some() {
            self.emit_trigger(Event::AttackEnded { attacker }, 0)?;
            self.settle()?;
        }
        Ok(())
    }

    /// §14: compare the two cards' DP — higher wins, lower loses, **equal ⇒ both
    /// lose** (§14-2-1); the loser(s) are deleted (§14-2-2). Returns whether the
    /// **attack target** `b` was deleted (for `<Piercing>`). (Security Digimon never
    /// deleted §14-2-3, `<Jamming>` §16-9 deferred.)
    ///
    /// §16-35 ＜Iceclad＞: if EITHER battler carries ＜Iceclad＞, the §14 comparison
    /// uses each side's NUMBER OF DIGIVOLUTION CARDS (§4-3-2, face-down ones included) instead of DP — higher count
    /// wins, lower loses, equal = both lose. Only the WINNER/LOSER decision changes; ＜Retaliation＞,
    /// the §14-2-2 deletions, and the `WonBattle` emit all key off who lost (unchanged). This is the
    /// Digimon-vs-Digimon arm only; the §13-1-8-3 Security-Digimon path never calls `battle()`, so
    /// the §16-35 "except vs Security Digimon" carve-out holds for free.
    pub(super) fn battle(
        &mut self,
        a: Iid,
        b: Iid,
        comparison: BattleComparison,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        // §16-35 ＜Iceclad＞: the metric is digivolution-card count, not DP, when either side
        // carries the icon; `digivolution_card_count` is the one §4-3-2 count.
        let iceclad = self.read_query(|reader| reader.has_keyword(a, Property::Iceclad))?
            || self.read_query(|reader| reader.has_keyword(b, Property::Iceclad))?;
        let (a_loses, b_loses) = if comparison == BattleComparison::DigivolutionCards || iceclad {
            let ca = crate::cards::common::digivolution_card_count(&*self.game, a);
            let cb = crate::cards::common::digivolution_card_count(&*self.game, b);
            (ca <= cb, cb <= ca)
        } else {
            // §14: each side's DP includes any battle-only conditional bonus vs the opponent.
            let dpa = self.battle_dp(a, Some(b))?;
            let dpb = self.battle_dp(b, Some(a))?;
            (dpa <= dpb, dpb <= dpa)
        };
        let owner_a = self.find_instance(a).map(|(p, _)| p);
        let owner_b = self.find_instance(b).map(|(p, _)| p);
        let a_top = self.top_face(a);
        let b_top = self.top_face(b);
        // §14-2-2: a double-KO deletes both battlers SIMULTANEOUSLY — one §15-8 batch of their
        // own, so the D4 batch-prevent shields key on THIS frame. The fresh frame also detaches
        // the battle deletions from an enclosing effect's op batch (`Op::BattleByEffect` /
        // `Op::ForceAttack` run inside `apply_sequence`): a battle is not an effect (Q5956), so a
        // shield paid for that effect's own leaves never covers a battle loser. The §16-13
        // Retaliation resolves later as a separate effect outside this frame.
        // Popped before `?`-propagation for tidiness only — a pause unwinds the whole draft.
        let frame = self.next_frame;
        self.next_frame += 1;
        self.apply_frames.push(frame);
        let deletions = (|| {
            let targets: Vec<_> = [(a, a_loses), (b, b_loses)]
                .into_iter()
                .filter_map(|(iid, loses)| loses.then_some(iid))
                .collect();
            let a_facts = self.capture_card_at_event(a)?;
            let b_facts = self.capture_card_at_event(b)?;
            let mut captured =
                self.prepare_deletions(&targets, Cause::Battle, None, None, generation)?;
            for member in &mut captured {
                let (iid, facts) = if member.iid() == a {
                    (b, b_facts.clone())
                } else {
                    (a, a_facts.clone())
                };
                member.battle_facts = facts.map(|facts| BattleCounterpart { iid, facts });
            }
            // §16-13: only a single deleted battler can retaliate.
            if let [only] = captured.as_mut_slice() {
                only.battle_opponent = Some(if only.iid() == a { b } else { a });
            }
            let reports = self.commit_deletions(captured, None, generation)?;
            Ok((
                reports
                    .iter()
                    .any(|(iid, report)| *iid == a && report.took()),
                reports
                    .iter()
                    .any(|(iid, report)| *iid == b && report.took()),
            ))
        })();
        self.apply_frames.pop();
        let (a_deleted, b_deleted) = deletions?;
        // Battle outcomes share the batch supplied by the enclosing processing.
        let triggered_generation = generation;
        if b_deleted {
            self.emit_deleted_another(a, vec![b], Cause::Battle, triggered_generation)?;
        }
        if a_deleted {
            self.emit_deleted_another(b, vec![a], Cause::Battle, triggered_generation)?;
        }
        // Winning and deletion effects share the same pending batch (Q6284).
        if b_deleted && self.find_instance(a).is_some() {
            // N4: `a` won — the loser `b`'s pre-deletion top lets the reactor read its level.
            let event = Event::WonBattle {
                winner: a,
                loser_top: b_top.clone().unwrap_or_default(),
            };
            self.enqueue_piercing(&event, owner_a, owner_b, triggered_generation)?;
            self.emit_trigger(event.clone(), triggered_generation)?;
            self.enqueue_won_battle_observers(&event, triggered_generation)?; // NEW-9: ally observers (BT3-094)
        }
        if a_deleted && self.find_instance(b).is_some() {
            let event = Event::WonBattle {
                winner: b,
                loser_top: a_top.clone().unwrap_or_default(),
            };
            self.enqueue_piercing(&event, owner_b, owner_a, triggered_generation)?;
            self.emit_trigger(event.clone(), triggered_generation)?;
            self.enqueue_won_battle_observers(&event, triggered_generation)?; // NEW-9: ally observers (BT3-094)
        }
        // D1 (Q6282/Q6286): the "wins a battle" family fires at the WIN DETERMINATION
        // — the §14-2-1 comparison verdict (a STRICT win; a tie has no winner) — regardless of
        // whether the loser's deletion was actually carried out (a prevented deletion still
        // fires it, Q6286; the loser's would-be-deleted/would-leave immediates already resolved
        // inside `delete`, Q6285). The winner must still be on the field (Q6337: a simultaneous
        // winner deletion never fires it; Retaliation instead waits in this batch).
        if b_loses && !a_loses && self.find_instance(a).is_some() {
            let event = Event::BattleWinDetermined {
                winner: a,
                loser: Some(b),
            };
            self.emit_trigger(event.clone(), triggered_generation)?;
            self.enqueue_battle_win_determined_observers(&event, triggered_generation)?; // D1: ally observers (BT25-020)
        }
        if a_loses && !b_loses && self.find_instance(b).is_some() {
            let event = Event::BattleWinDetermined {
                winner: b,
                loser: Some(a),
            };
            self.emit_trigger(event.clone(), triggered_generation)?;
            self.enqueue_battle_win_determined_observers(&event, triggered_generation)?; // D1: ally observers (BT25-020)
        }
        Ok(b_deleted)
    }

    /// §14 battle without a new attack shell. A deletion by an in-flight attacker still
    /// feeds its Piercing gate (Q6280/Q6281); vanished or non-Digimon participants no-op.
    pub(super) fn battle_by_effect(
        &mut self,
        attacker: Iid,
        target: Iid,
        comparison: BattleComparison,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        if attacker == target
            || !self.read_op_query(|reader| reader.is_field_digimon(attacker))?
            || !self.read_op_query(|reader| reader.is_field_digimon(target))?
        {
            let culprit = if attacker == target
                || !self.read_op_query(|reader| reader.is_field_digimon(attacker))?
            {
                attacker
            } else {
                target
            };
            self.refuse(Some(culprit), FailReason::NotEligible);
            return Ok(false);
        }
        // Display fact: name both battlers BEFORE the §14-2-2 deletions (a deleted card
        // can't be queried) — there is no AttackDeclared for an effect battle.
        let attacker_ref = self.card_ref(attacker);
        let target_ref = self.card_ref(target);
        self.events.push(ClientEvent::BattleByEffect {
            attacker: attacker_ref,
            target: target_ref,
            comparison,
        });
        self.battle(attacker, target, comparison, generation)?;
        Ok(true)
    }

    /// §14: DP for a battle = effective DP (§2-5) plus any battle-only conditional bonus
    /// ([`CardDef::battle_mods`]) against the `opponent` (`None` = a §13-1-8-3 Security
    /// Digimon), floored at 0. The general `effective_dp` is deliberately left untouched
    /// so a battle-conditional bonus never leaks into filters / §17.
    pub(super) fn battle_dp(
        &mut self,
        iid: Iid,
        opponent: Option<Iid>,
    ) -> Result<i32, NeedDecision> {
        Ok((self.read_query(|reader| reader.effective_dp(iid))?
            + self.battle_bonus(iid, opponent)?)
        .max(0))
    }

    /// Sum of active [`CardDef::battle_mods`] on `iid` — scanning its top + digivolution
    /// cards, gated by `active_at`/`turn` like a [`Persistent`] — evaluated against the
    /// battle `opponent`.
    pub(super) fn battle_bonus(
        &mut self,
        iid: Iid,
        opponent: Option<Iid>,
    ) -> Result<i32, NeedDecision> {
        self.read_query(|r| r.battle_bonus(iid, opponent))
    }

    /// §11-3: the `owner`'s battle-area Digimon that have at least one `[Counter]`
    /// effect live (top or inherited) — the Counter-timing options, each paired with whether
    /// activating it would resolve to NOTHING (the viability probe).
    ///
    /// That probe used to hide such a Digimon. It no longer does — 「他是合法選項只是
    /// 不會發生效果，還是要讓玩家知道」 — it marks it, and the defender decides. What stays
    /// filtered is the §15-14-1 use cap: an effect already used its allowance this turn CANNOT
    /// be activated, which is not a choice being taken away but a button that does not exist.
    ///
    /// The distinction is worth the marker because activating costs something real: §11-3-2
    /// allows only ONE `[Counter]` per attack (Q6850), and `choose_counter` is asked exactly
    /// once — so spending it on an inert one silently forfeits the other.
    pub(super) fn counter_options(
        &self,
        owner: Pid,
        reads: Option<&crate::state::ProbeReads>,
    ) -> Vec<(Iid, bool)> {
        let Some(pl) = self.game.players.get(owner) else {
            return Vec::new();
        };
        pl.battle
            .iter()
            .filter_map(|inst| {
                let candidates = self.field_counter_pending(inst.iid, reads);
                if candidates.is_empty() {
                    return None;
                }
                let no_effect = candidates.iter().all(|pe| {
                    EffectProbe::decision(self, owner, reads)
                        .pending(pe)
                        .is_proven_dead()
                });
                Some((inst.iid, no_effect))
            })
            .collect()
    }

    /// All live Counter boxes, including installed, linked and absorbed effects.
    fn field_counter_pending(
        &self,
        iid: Iid,
        reads: Option<&crate::state::ProbeReads>,
    ) -> Vec<PendingEffect> {
        Reader::on(
            self.board(self.game.turn).with_probe_reads(reads),
            self.registry,
        )
        .counter_boxes(iid)
        .into_iter()
        .map(|source| source.into_pending(Event::TurnEnded))
        .collect()
    }

    /// A counter declaration spends this attack's one activation on the chosen box.
    pub(super) fn activate_counter(&mut self, iid: Iid) -> Result<(), NeedDecision> {
        let candidates = self.read_op_query(|reader| reader.counter_boxes(iid))?;
        let Some(first) = candidates.first() else {
            return Ok(());
        };
        let chosen = if candidates.len() == 1 {
            0
        } else {
            let labels = candidates
                .iter()
                .map(|source| self.invoked_effect_label(&source.source, source.effect_idx))
                .collect();
            self.ask_mode_prompts(
                first.controller,
                labels,
                &self.top_face(iid).unwrap_or_default(),
                &effect_box::ACTIVATE_BOX_PICK,
            )
            .map_err(|mut decision| {
                decision.0.prompt.intent = PickIntent::MayActivate;
                decision.0.prompt.counter_window = true;
                decision.0.prompt.warnings = candidates
                    .iter()
                    .enumerate()
                    .filter_map(|(option, source)| {
                        let pending = source.clone().into_pending(Event::TurnEnded);
                        EffectProbe::decision(self, first.controller, None)
                            .pending(&pending)
                            .is_proven_dead()
                            .then(|| ChoiceWarning {
                                option: Some(option),
                                blocked: None,
                                source_zone: None,
                                card: Some(source.source.clone()),
                                kind: WarningKind::NoEffect(NoEffectReason::ResolvesToNothing),
                            })
                    })
                    .collect();
                decision
            })?
        };
        if let Some(source) = candidates.into_iter().nth(chosen) {
            self.run_effect_declared(&source.into_pending(Event::TurnEnded))?;
        }
        Ok(())
    }

    /// A3 §11-3: every Counter option for `defender` at counter timing — battle-area `[Counter]`
    /// instances followed by `{Hand}[Counter]` cards. The single combined list `choose_counter`
    /// offers (§11-3-2 caps the activation to one across both kinds).
    /// Each entry carries whether activating it would resolve to nothing — false for
    /// every hand ＜Blast Digivolve＞: that list is already built from cards with a legal
    /// digivolution source, so activating one always digivolves something.
    fn all_counter_options(
        &self,
        defender: Pid,
        reads: Option<&crate::state::ProbeReads>,
    ) -> Vec<(CounterOption, bool)> {
        let mut out: Vec<(CounterOption, bool)> = self
            .counter_options(defender, reads)
            .into_iter()
            .map(|(iid, no_effect)| (CounterOption::Field(iid), no_effect))
            .collect();
        if reads.is_some_and(|r| r.stopped.get()) {
            return out;
        }
        out.extend(
            Reader::on(self.board(defender).with_probe_reads(reads), self.registry)
                .hand_counter_options(defender)
                .into_iter()
                .map(|ix| (CounterOption::Hand(ix), false)),
        );
        out
    }

    /// A3 §11-3: `defender` optionally picks ONE Counter (§11-3-1 "may") from `options`, or
    /// declines. Each option is named by its source card (a field instance's top, or the hand
    /// card) and presented as a `ChooseCards` list (answer = `Indices(vec![k])` to pick the k-th,
    /// `Indices(vec![])` to decline) — a hand card has no field iid, so a `ChooseDigimon` over iids
    /// can't represent it. Replay-safe like `choose_optional`. `None` ⇒ no options / declined.
    fn choose_counter(
        &mut self,
        defender: Pid,
        options: Vec<(CounterOption, bool)>,
    ) -> Result<Option<CounterOption>, NeedDecision> {
        if options.is_empty() {
            return Ok(None);
        }
        // Build a display card list (the counter sources), in the same order as `options`.
        let cards: Vec<CardId> = options
            .iter()
            .filter_map(|(o, _)| match o {
                CounterOption::Field(iid) => self.top_face(*iid),
                CounterOption::Hand(idx) => self
                    .game
                    .players
                    .get(defender)
                    .and_then(|pl| pl.hand.get(*idx))
                    .map(|card| card.number().clone()),
            })
            .collect();
        // `filter_map` could drop an option if its card vanished — but options come from a fresh
        // board read, so `cards.len() == options.len()`. Guard defensively anyway.
        if cards.len() != options.len() {
            return Ok(None);
        }
        if let Some(value) = self.read_answer(
            DecisionScope::default(),
            defender,
            Some(Answer::Indices(Vec::new())),
            None,
            |answer| {
                if let Answer::Indices(ix) = answer {
                    // 0 = decline, 1 = pick that single option (max 1 per §11-3-2).
                    if ix.len() <= 1 && ix.iter().all(|&i| i < options.len()) {
                        return Some(ix.first().map(|&i| options[i].0));
                    }
                }
                None
            },
        ) {
            return Ok(value);
        }
        // Zone-tag each option so the UI sections "field [Counter] effects" apart from
        // "hand ＜Blast Digivolve＞ ACEs" — the two mean very different plays.
        let zones: Vec<CardZone> = options
            .iter()
            .map(|(o, _)| match o {
                CounterOption::Field(_) => CardZone::Battle,
                CounterOption::Hand(_) => CardZone::Hand,
            })
            .collect();
        // An offer that would resolve to nothing is listed and marked here rather
        // than dropped upstream. Stamped on the decision itself (not left to the delivery
        // layer's probe) because the probe reads refusals by iid, and these options are CARDS
        // — the viability answer belongs to the site that already computed it.
        let mut prompt =
            DecisionPrompt::system_with_label(PickIntent::MayActivate, COUNTER.text().clone());
        prompt.counter_window = true;
        prompt.warnings = options
            .iter()
            .enumerate()
            .zip(cards.iter())
            .filter(|((_, (_, no_effect)), _)| *no_effect)
            .map(|((i, _), card)| ChoiceWarning {
                blocked: None,
                source_zone: None,
                option: Some(i),
                kind: WarningKind::NoEffect(NoEffectReason::ResolvesToNothing),
                card: Some(card.clone()),
            })
            .collect();
        Err(NeedDecision::new(Decision {
            chooser: defender,
            kind: DecisionKind::ChooseCards {
                locations: Vec::new(),
                options: cards,
                min: 0,
                max: 1,
                zones,
                name_keys: Vec::new(),
                hidden: Vec::new(),
                piles: Vec::new(),
                positions: Vec::new(),
                allow_none: false,
            },
            prompt,
        }))
    }

    /// A3 §11-3-2: activate the chosen Counter — a battle-area `[Counter]` or a `{Hand}[Counter]`
    /// ＜Blast Digivolve＞. Only ONE per attack (the caller offers a single pick).
    fn activate_counter_option(
        &mut self,
        option: CounterOption,
        defender: Pid,
    ) -> Result<(), NeedDecision> {
        match option {
            CounterOption::Field(iid) => self.activate_counter(iid),
            CounterOption::Hand(idx) => self.activate_hand_counter(defender, idx),
        }
    }

    /// A3 §16-26: run the `{Hand}[Counter]` effect of `owner`'s hand card at `idx` (a ＜Blast
    /// Digivolve＞). The card's `When::Counter` + `ActiveAt::Hand` effect `run` picks the
    /// battle-area source and returns `Op::BlastDigivolve`. Resolved as a pending effect via the
    /// shared `run_effect`, so the ops/decision machinery is not duplicated. No-op if the index /
    /// effect is gone (re-validated).
    fn activate_hand_counter(&mut self, owner: Pid, idx: usize) -> Result<(), NeedDecision> {
        self.probe_read_card(ZoneId::Hand(owner), idx)?;
        let Some(card) = self
            .game
            .players
            .get(owner)
            .and_then(|pl| pl.hand.get(idx))
            .cloned()
        else {
            return Ok(());
        };
        let Some(def) = self.registry.get(&card) else {
            return Ok(());
        };
        for (eff_idx, eff) in def.effects.iter().enumerate() {
            if eff.when == When::Counter && eff.active_at == ActiveAt::Hand {
                // A hand card has no field instance: `iid: None`. `controller` = the activator, so
                // the effect's `Ctx::controller` / `Op::BlastDigivolve` resolve against `owner`.
                // Anchored to the hand slot the counter rides — if that card leaves
                // the hand while this pending is in flight, `run_effect` refuses it (§15-4-4
                // / Q6819: the hand line of the ㉝ ruling).
                let pe = PendingEffect {
                    display_grant: None,
                    processing: None,
                    prior_position: None,
                    origin: Some(EffectOrigin::Card(card.identity)),
                    sequence: 0,
                    iid: None,
                    source: card.number().clone(),
                    effect_idx: eff_idx,
                    controller: owner,
                    event: Event::TurnEnded, // placeholder; [Counter] carries none
                    generation: 0,
                    owned_scan: false,
                    added_timing: None,
                    granter: None,
                    granted_source: None,
                    anchor: Some(ZoneAnchor::Hand { owner, ix: idx }),
                    kind: PendingKind::Effect,
                };
                // The pick in the counter window is the declaration (see `activate_counter`).
                self.run_effect_declared(&pe)?;
                return Ok(()); // §11-3-2: only one [Counter] per attack
            }
        }
        Ok(())
    }

    /// A mandatory effect attack: the controller chooses a legal target, without a decline.
    /// Declaration pays an attack cost; its continuation waits for the original effect body.
    pub(super) fn force_attack(
        &mut self,
        attacker: Iid,
        _end_of_turn: bool,
        suspend: bool,
        digimon_only: bool,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        // D6 (Q6408): "a new attack declaration can't be made during an attack" —
        // an effect-granted attack resolving MID-ATTACK (a pending drained at an in-attack
        // settle point, e.g. the 2nd of two simultaneous [End of Your Turn] grants) is a
        // no-op. §11 player attacks can't nest at the action level; this gates the op-driven
        // declarations only.
        if self.game.current_attack.is_some() {
            self.refuse(Some(attacker), FailReason::Prohibited);
            return Ok(false);
        }
        let Some((ap, _)) = self.find_instance(attacker) else {
            self.refuse(Some(attacker), FailReason::Gone);
            return Ok(false);
        };
        // The legacy end-of-turn field remains loadable, but every effect attack may cross zero.
        let flags = AttackFlags {
            suspend_on_declare: suspend,
            bypass_suspended: !suspend,
            ..AttackFlags::EFFECT
        };
        let mut targets = self.legal_attack_targets(attacker, ap, flags)?;
        // M10 (BT24-051 Q5641): a "this Digimon attacks an opponent's Digimon" force
        // never targets the player. Filtered AFTER the one legality source (`attack_legal`), so
        // the remaining Digimon targets are still fully validated; none left ⇒ unable ⇒ no-op.
        if digimon_only {
            targets.retain(|t| matches!(t, AttackTarget::Digimon(_)));
        }
        let chosen = match targets.len() {
            0 => {
                // Can't legally attack this turn.
                self.refuse(Some(attacker), FailReason::NotEligible);
                return Ok(false);
            }
            1 => targets[0],
            _ => {
                // The controller picks which legal target to attack (forced to attack, free to
                // choose target). No decline slot — the attack itself is mandatory.
                let src = self.top_face(attacker).unwrap_or_default();
                match self.ask_attack_target(
                    ap,
                    &targets,
                    false,
                    &src,
                    &FORCE_ATTACK_TARGET,
                    DecisionScope::default(),
                )? {
                    Some(t) => t,
                    None => {
                        // A defensive out-of-range answer.
                        self.refuse(None, FailReason::Malformed);
                        return Ok(false);
                    }
                }
            }
        };
        // Declaration uses the same suspension and target rules as the other attack paths.
        self.effect_attack(attacker, chosen, flags, generation)
    }

    /// The legal §11-2-7-1 targets for `attacker` (owner `ap`) under `flags`, via the one
    /// legality source (`attack_legal`): the opponent player (if legal) followed by each
    /// attackable opponent Digimon. Deterministic order. Shared by [`Self::force_attack`]
    /// and [`Self::end_of_turn_attack`].
    fn legal_attack_targets(
        &mut self,
        attacker: Iid,
        ap: Pid,
        flags: AttackFlags,
    ) -> Result<Vec<AttackTarget>, NeedDecision> {
        self.read_query(|r| r.legal_attack_targets(attacker, ap, flags))
    }

    /// The one attack-window target offer: present `targets` as a mode pick — an optional
    /// leading `decline` slot ("may" windows), then `player` / each Digimon target — carrying
    /// every Digimon mode's iid ([`DecisionKind::ChooseMode`]'s `target_iids`) so the UI can
    /// render the actual card instead of a bare number. Returns the chosen target; `None` =
    /// declined or a defensive out-of-range answer. A mandatory single-target offer
    /// auto-resolves (`ask_mode_labeled_targets`'s `n <= 1` path).
    fn ask_attack_target(
        &mut self,
        chooser: Pid,
        targets: &[AttackTarget],
        decline: bool,
        source: &str,
        label: &PromptText,
        scope: DecisionScope,
    ) -> Result<Option<AttackTarget>, NeedDecision> {
        let mut labels = Vec::with_capacity(targets.len() + 1);
        let mut target_iids = Vec::with_capacity(targets.len() + 1);
        if decline {
            labels.push("decline".to_string());
            target_iids.push(None);
        }
        for t in targets {
            match t {
                AttackTarget::Player => {
                    labels.push("player".to_string());
                    target_iids.push(None);
                }
                AttackTarget::Digimon(iid) => {
                    labels.push(iid.to_string());
                    target_iids.push(Some(*iid));
                }
            }
        }
        let k = self.ask_mode_labeled_targets_scoped(
            chooser,
            // Slugs the UI localizes by key (`decline` / `player` / an iid), not display text.
            labels.into_iter().map(PromptText::uniform).collect(),
            target_iids,
            source,
            label,
            scope,
            decline.then_some(0),
        )?;
        let base = usize::from(decline);
        Ok(k.checked_sub(base).and_then(|i| targets.get(i)).copied())
    }

    /// N11b `Op::EndOfTurnAttack` executor (ST22-08 "[End of Your Turn] This Digimon may
    /// attack"): an OPTIONAL attack under [`AttackFlags::END_OF_TURN`] — §11-2-7-1 the player
    /// AND suspended opponent Digimon are both legal targets (unlike the Digimon-only ＜Vortex＞
    /// window); only the §16-16 turn-end gate is waived (summoning sickness still applies). One
    /// mode pick: 0 = decline ("may"), 1.. = the legal targets. No legal target ⇒ a silent no-op.
    pub(super) fn end_of_turn_attack(
        &mut self,
        attacker: Iid,
        suspend: bool,
        decision_scope: DecisionScope,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        // D6 (Q6408): "a new attack declaration can't be made during an attack" —
        // an effect-granted attack resolving MID-ATTACK (a pending drained at an in-attack
        // settle point, e.g. the 2nd of two simultaneous [End of Your Turn] grants) is a
        // no-op. §11 player attacks can't nest at the action level; this gates the op-driven
        // declarations only.
        if self.game.current_attack.is_some() {
            self.refuse(Some(attacker), FailReason::Prohibited);
            return Ok(false);
        }
        let Some((ap, _)) = self.find_instance(attacker) else {
            self.refuse(Some(attacker), FailReason::Gone);
            return Ok(false);
        };
        // G4 (BT12-083): the "without suspending" flavour waives the suspend-on-declare AND the
        // §11-2-5 "must be unsuspended" gate (Q4998); the default N11b flavour suspends normally.
        let flags = if suspend {
            AttackFlags::END_OF_TURN
        } else {
            AttackFlags::END_OF_TURN_NO_SUSPEND
        };
        let targets = self.legal_attack_targets(attacker, ap, flags)?;
        if targets.is_empty() {
            self.refuse(Some(attacker), FailReason::NotEligible);
            return Ok(false); // can't legally attack → nothing to offer
        }
        let src = self.top_face(attacker).unwrap_or_default();
        let Some(target) = self.ask_attack_target(
            ap,
            &targets,
            true,
            &src,
            &OPTIONAL_ANY_ATTACK,
            decision_scope,
        )?
        else {
            return Ok(false); // declined (or a defensive out-of-range answer)
        };
        self.effect_attack(attacker, target, flags, generation)
    }

    /// §16-16: resolve the optional processing now, without creating a lasting attack window.
    pub(super) fn blitz_attack(
        &mut self,
        attacker: Iid,
        decision_scope: DecisionScope,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some((owner, _)) = self.find_instance(attacker) else {
            return Ok(false);
        };
        if crate::state::memory_from(&*self.game, owner) >= 0 {
            return Ok(false);
        }
        let flags = AttackFlags {
            by_blitz: true,
            ..AttackFlags::EFFECT
        };
        let targets = self.legal_attack_targets(attacker, owner, flags)?;
        if targets.is_empty() {
            return Ok(false);
        }
        let source = self.top_face(attacker).unwrap_or_default();
        let Some(target) = self.ask_attack_target(
            owner,
            &targets,
            true,
            &source,
            &BLITZ_ATTACK,
            decision_scope,
        )?
        else {
            return Ok(false);
        };
        self.effect_attack(attacker, target, flags, generation)
    }

    /// Optional effect-attack target selection; the waiver applies only to this declaration.
    pub(super) fn optional_granted_attack(
        &mut self,
        attacker: Iid,
        scope: OptionalAttackScope,
        _end_of_turn: bool,
        decision_scope: DecisionScope,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        // D6 (Q6408): "a new attack declaration can't be made during an attack" —
        // an effect-granted attack resolving MID-ATTACK (a pending drained at an in-attack
        // settle point, e.g. the 2nd of two simultaneous [End of Your Turn] grants) is a
        // no-op. §11 player attacks can't nest at the action level; this gates the op-driven
        // declarations only.
        if self.game.current_attack.is_some() {
            self.refuse(Some(attacker), FailReason::Prohibited);
            return Ok(false);
        }
        let Some((ap, _)) = self.find_instance(attacker) else {
            self.refuse(Some(attacker), FailReason::Gone);
            return Ok(false);
        };
        let flags = AttackFlags::effect_scope(scope);
        let src = self.top_face(attacker).unwrap_or_default();
        let mut attacked = false;
        match scope {
            OptionalAttackScope::Player => {
                // Q2137 player-only: the single legal target is the opponent player, so there is no
                // "which target" choice — the op simply executes the attack (the "may" is the
                // card-side gate that chose this attacker, BT9-095/BT11-107). `attack_legal` still
                // binds (sickness / can't-attack-players — Q2135): an illegal attacker is a no-op.
                if self.read_query(|r| r.attack_legal(attacker, AttackTarget::Player, flags))? {
                    attacked =
                        self.effect_attack(attacker, AttackTarget::Player, flags, generation)?;
                } else {
                    self.refuse(Some(attacker), FailReason::NotEligible);
                }
            }
            OptionalAttackScope::Digimon | OptionalAttackScope::DigimonIncludingUnsuspended => {
                // Opponent Digimon targets only (NEVER the player, Q1243) — re-read the board fresh;
                // legality runs through the one `attack_legal` (AttackUnsuspended / sickness /
                // restrictions all apply).
                let targets: Vec<Iid> = self.read_query(|r| {
                    r.game.players[1 - ap]
                        .battle
                        .iter()
                        .map(|i| i.iid)
                        .filter(|&dt| r.attack_legal(attacker, AttackTarget::Digimon(dt), flags))
                        .collect()
                })?;
                if targets.is_empty() {
                    self.refuse(Some(attacker), FailReason::NotEligible);
                    return Ok(false); // can't legally attack a Digimon → nothing to offer
                }
                if let Some(target) = self.choose_optional_labeled_scoped(
                    ap,
                    targets,
                    PickIntent::Choose,
                    None,
                    &src,
                    &OPTIONAL_DIGIMON_ATTACK,
                    decision_scope,
                )? {
                    attacked = self.effect_attack(
                        attacker,
                        AttackTarget::Digimon(target),
                        flags,
                        generation,
                    )?;
                }
            }
            OptionalAttackScope::Any => {
                // C2 (BT25-057 "Then, it may attack." — no target wording): the two
                // narrow pools COMBINED, through the same one `attack_legal` (§11-2-7-1
                // suspended-only Digimon targets, sickness, restrictions). One mode pick with a
                // decline slot, mirroring `end_of_turn_attack`'s target offer.
                let targets = self.legal_attack_targets(attacker, ap, flags)?;
                if targets.is_empty() {
                    self.refuse(Some(attacker), FailReason::NotEligible);
                    return Ok(false); // can't legally attack anything → nothing to offer
                }
                if let Some(target) = self.ask_attack_target(
                    ap,
                    &targets,
                    true,
                    &src,
                    &OPTIONAL_ANY_ATTACK,
                    decision_scope,
                )? {
                    attacked = self.effect_attack(attacker, target, flags, generation)?;
                }
            }
        }
        Ok(attacked)
    }

    /// §15-8-3-6: capture holders once, before any end-of-turn effect resolves.
    pub(super) fn queue_end_turn_keywords(&mut self, player: Pid) -> Result<(), NeedDecision> {
        let pending = self.read_query(|reader| {
            let mut pending = Vec::new();
            for inst in reader
                .game
                .players
                .get(player)
                .into_iter()
                .flat_map(|p| &p.battle)
            {
                for ability in reader.keyword_abilities(inst.iid) {
                    let copy = ability.copy;
                    let kind = match ability.property {
                        Property::Vortex => PendingKind::Vortex {
                            copy,
                            active_at: ability.active_at,
                        },
                        Property::Overclock { .. } => PendingKind::Overclock {
                            copy,
                            active_at: ability.active_at,
                        },
                        Property::Execute => PendingKind::Execute {
                            copy,
                            active_at: ability.active_at,
                        },
                        Property::Engage => PendingKind::Engage {
                            copy,
                            active_at: ability.active_at,
                        },
                        _ => continue,
                    };
                    pending.push(PendingEffect {
                        display_grant: None,
                        processing: None,
                        prior_position: None,
                        origin: ability.origin,
                        sequence: 0,
                        iid: Some(inst.iid),
                        source: ability.source,
                        effect_idx: 0,
                        controller: player,
                        event: Event::TurnEnded,
                        generation: 0,
                        owned_scan: false,
                        added_timing: None,
                        granter: ability.granter,
                        granted_source: None,
                        anchor: None,
                        kind,
                    });
                }
            }
            pending
        })?;
        self.queue_effects(pending)
    }

    pub(super) fn end_turn_keyword(
        &mut self,
        pending: &PendingEffect,
        gate: Option<bool>,
    ) -> Result<(), NeedDecision> {
        if gate == Some(false) {
            return Ok(());
        }
        let Some(iid) = pending.iid else {
            return Ok(());
        };
        let Some(ability) =
            self.read_query(|reader| reader.pending_keyword_ability(iid, pending.kind.clone()))?
        else {
            return Ok(());
        };
        match pending.kind {
            PendingKind::Vortex { .. } => {
                self.vortex_attack(pending.controller, iid, pending.generation)
            }
            PendingKind::Overclock { .. } => {
                let Property::Overclock { trait_ } = ability.property else {
                    return Ok(());
                };
                self.overclock_attack(pending.controller, iid, trait_, pending.generation)
            }
            PendingKind::Execute { .. } => {
                self.execute_attack(pending.controller, iid, pending.generation)
            }
            PendingKind::Engage { .. } => {
                self.engage_attack(pending.controller, iid, pending.generation)
            }
            _ => Ok(()),
        }
    }

    /// §16-23/24 share the declaration window and the normal pending source checks.
    pub(super) fn queue_attack_keywords(
        &mut self,
        attacker: Iid,
        event: &Event,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        let Some(attack_id) = self.current_attack_id() else {
            return Ok(());
        };
        let Some((controller, _)) = self.find_instance(attacker) else {
            return Ok(());
        };
        let pending = self.read_query(|reader| {
            reader
                .keyword_abilities(attacker)
                .into_iter()
                .filter_map(|ability| {
                    let kind = match ability.property {
                        Property::Alliance => PendingKind::Alliance {
                            attack_id,
                            copy: ability.copy,
                            active_at: ability.active_at,
                        },
                        Property::Raid => PendingKind::Raid {
                            attack_id,
                            copy: ability.copy,
                            active_at: ability.active_at,
                        },
                        _ => return None,
                    };
                    Some(PendingEffect {
                        display_grant: None,
                        processing: None,
                        prior_position: None,
                        origin: ability.origin,
                        sequence: 0,
                        iid: Some(attacker),
                        source: ability.source,
                        effect_idx: 0,
                        controller,
                        event: event.clone(),
                        generation,
                        owned_scan: false,
                        added_timing: None,
                        granter: ability.granter,
                        granted_source: None,
                        anchor: None,
                        kind,
                    })
                })
                .collect::<Vec<_>>()
        })?;
        self.queue_effects(pending)
    }

    pub(super) fn attack_keyword(
        &mut self,
        pending: &PendingEffect,
        gate: Option<bool>,
    ) -> Result<(), NeedDecision> {
        if gate == Some(false) {
            return Ok(());
        }
        let Some(attacker) = pending.iid else {
            return Ok(());
        };
        if self
            .read_query(|reader| reader.pending_keyword_ability(attacker, pending.kind.clone()))?
            .is_none()
        {
            return Ok(());
        }
        match pending.kind {
            PendingKind::Alliance { .. } => self.alliance_step(attacker, pending.generation),
            PendingKind::Raid { .. } => {
                let candidates = self
                    .read_query(|reader| reader.highest_dp_unsuspended(1 - pending.controller))?;
                if let Some(new_target) = self.choose_optional_labeled(
                    pending.controller,
                    candidates,
                    PickIntent::Choose,
                    None,
                    &pending.source,
                    &RAID_RETARGET,
                )? && self
                    .set_current_target(AttackTarget::Digimon(new_target), pending.generation)?
                {
                    self.announce_target_switch();
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Resolve one pending vortex attack after the player orders it.
    pub(super) fn vortex_attack(
        &mut self,
        t: Pid,
        attacker: Iid,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        // The legal §11-2-7-1 targets for this ＜Vortex＞ attack (opponent's attackable Digimon),
        // re-read each iteration. If the attacker can't legally attack (left / suspended / no
        // suspended opponent Digimon), it offers nothing.
        let digimon_targets: Vec<Iid> = self.read_query(|reader| {
            reader.game.players[1 - t]
                .battle
                .iter()
                .map(|i| i.iid)
                .filter(|&dt| {
                    reader.attack_legal(attacker, AttackTarget::Digimon(dt), AttackFlags::VORTEX)
                })
                .collect()
        })?;
        let src = self.top_face(attacker).unwrap_or_default();
        // NEW-2 (EX11-062 Shoto Kazama): a live "your ＜Vortex＞ can also attack players" permission
        // ADDS the opponent player to the offer (a mixed mode pick with a decline slot). Without it
        // the window stays Digimon-only with its exact prior offer (revert-safe).
        if self.read_query(|reader| reader.may_vortex_attack_player(attacker))?
            && self.read_query(|reader| {
                reader.attack_legal(attacker, AttackTarget::Player, AttackFlags::VORTEX)
            })?
        {
            let mut targets: Vec<AttackTarget> = digimon_targets
                .into_iter()
                .map(AttackTarget::Digimon)
                .collect();
            targets.push(AttackTarget::Player);
            if let Some(target) = self.ask_attack_target(
                t,
                &targets,
                true,
                &src,
                &VORTEX_ATTACK_ANY,
                DecisionScope::default(),
            )? {
                self.attack(attacker, target, AttackFlags::VORTEX, generation)?;
            }
            return Ok(());
        }
        if digimon_targets.is_empty() {
            return Ok(());
        }
        // §16-33 is optional ("may"): the controller picks one of the legal Digimon targets or
        // declines (`choose_optional` → `None`). Then re-enter the shared pausable `attack`.
        if let Some(target) = self.choose_optional_labeled(
            t,
            digimon_targets,
            PickIntent::Choose,
            None,
            &src,
            &VORTEX_ATTACK,
        )? {
            // ＜Vortex＞ attacks a Digimon and suspends normally (§16-33 only waives the
            // summoning-sickness / turn-end gates, not the declaration suspend).
            self.attack(
                attacker,
                AttackTarget::Digimon(target),
                AttackFlags::VORTEX,
                generation,
            )?;
        }
        Ok(())
    }

    /// Resolve one pending overclock attack after the player orders it.
    pub(super) fn overclock_attack(
        &mut self,
        t: Pid,
        attacker: Iid,
        trait_: &'static str,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        // §15-7-5: a payable condition may be performed even when the attack cannot follow.
        if self.find_instance(attacker).is_none() {
            return Ok(());
        }
        let src = self.top_face(attacker).unwrap_or_default();
        let source = EffectSource::effect(&src, BoxIdx::Keyword).on_instance(Some(attacker));
        // §16-34 cost candidates: your Tokens OR your OTHER Digimon with `trait_` (≠ the attacker).
        let sacrifices: Vec<Iid> = self.read_query(|reader| {
            reader.game.players[t]
                .battle
                .iter()
                .map(|i| i.iid)
                .filter(|&iid| {
                    iid != attacker
                        && reader.is_field_digimon(iid)
                        && reader.overclock_cost_ok(iid, trait_, t, Some(source))
                })
                .collect()
        })?;
        if sacrifices.is_empty() {
            return Ok(()); // §16-34 cost unpayable ⇒ can't ＜Overclock＞
        }
        // §15-7 "by deleting" is optional — pick a sacrifice or decline the whole keyword.
        if let Some(sac) = self.choose_optional_labeled(
            t,
            sacrifices,
            PickIntent::MayActivate,
            None,
            &src,
            &OVERCLOCK_SACRIFICE,
        )? {
            // §16-34 / Q2378: finish the paid attack declaration before draining other EOT effects.
            let paid = self.delete(sac, Cause::Overclock, Some(t), Some(source), generation)?;
            if !paid {
                return Ok(());
            }
            if self.read_query(|reader| {
                reader.attack_legal(attacker, AttackTarget::Player, AttackFlags::OVERCLOCK)
            })? {
                self.attack(
                    attacker,
                    AttackTarget::Player,
                    AttackFlags::OVERCLOCK,
                    generation,
                )?;
            }
        }
        Ok(())
    }

    /// Resolve one pending execute attack after the player orders it.
    pub(super) fn execute_attack(
        &mut self,
        t: Pid,
        attacker: Iid,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if self.find_instance(attacker).is_none() {
            return Ok(()); // left the field during a prior ＜Execute＞ this turn
        }
        // The legal §11-2-7-1 targets under EXECUTE (player + opponent Digimon, suspended OR
        // unsuspended), re-read each iteration via the one `attack_legal` source.
        let targets = self.legal_attack_targets(attacker, t, AttackFlags::EXECUTE)?;
        if targets.is_empty() {
            return Ok(()); // can't legally attack → nothing to offer (no attack ⇒ no self-deletion)
        }
        let src = self.top_face(attacker).unwrap_or_default();
        let Some(target) = self.ask_attack_target(
            t,
            &targets,
            true,
            &src,
            &EXECUTE_ATTACK,
            DecisionScope::default(),
        )?
        else {
            return Ok(()); // declined (or defensive out-of-range) → no attack, no deletion
        };
        self.attack(attacker, target, AttackFlags::EXECUTE, generation)?;
        Ok(())
    }

    /// Resolve one pending engage attack after the player orders it.
    pub(super) fn engage_attack(
        &mut self,
        t: Pid,
        attacker: Iid,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if self.find_instance(attacker).is_none() {
            return Ok(()); // left the field during a prior end-of-turn attack
        }
        let targets = self.legal_attack_targets(attacker, t, AttackFlags::END_OF_TURN)?;
        if targets.is_empty() {
            return Ok(()); // can't legally attack anything → nothing to offer
        }
        let src = self.top_face(attacker).unwrap_or_default();
        let Some(target) = self.ask_attack_target(
            t,
            &targets,
            true,
            &src,
            &ENGAGE_ATTACK,
            DecisionScope::default(),
        )?
        else {
            return Ok(()); // declined (or defensive out-of-range)
        };
        // `attack` allocates this exact next id; emit the keyword gate before its attack
        // declaration so the client can present ＜Engage＞ before the card attacks.
        self.events.push(ClientEvent::KeywordActivated {
            card: self.card_ref(attacker),
            keyword: Kw::Engage,
            inherited_from: None,
            attack_id: Some(self.game.next_attack_id),
        });
        self.attack(attacker, target, AttackFlags::END_OF_TURN, generation)?;
        Ok(())
    }

    /// §16-24 ＜Alliance＞ (ST17-03 grant / ST17-09 Cherubimon): the engine-fixed "when this Digimon
    /// attacks" step. If `attacker` has ＜Alliance＞, its controller MAY suspend 1 of their OTHER
    /// (unsuspended, field) Digimon; if they do, the suspended Digimon's effective DP **at suspension**
    /// is added to the attacker as a fixed snapshot, even if the ally leaves. Both this DP bonus
    /// and ＜Security A. +1＞ last for this attack. Declining or having no eligible ally pays nothing.
    pub(super) fn alliance_step(
        &mut self,
        attacker: Iid,
        generation: u32,
    ) -> Result<(), NeedDecision> {
        if !self.read_query(|reader| reader.has_keyword(attacker, Property::Alliance))? {
            return Ok(());
        }
        self.alliance_pump_once(attacker, generation)
    }

    /// Each pending Alliance copy pays separately and finishes before derived triggers resolve.
    fn alliance_pump_once(&mut self, attacker: Iid, generation: u32) -> Result<(), NeedDecision> {
        let Some((ap, _)) = self.find_instance(attacker) else {
            return Ok(());
        };
        // "1 of your OTHER Digimon" that can be suspended (unsuspended, a field Digimon §4-3-1).
        // N8 §15-7-2 fail-closed: a "can't suspend" Digimon can't pay the §16-24 suspend cost,
        // so it is never offered.
        let src = self.top_face(attacker).unwrap_or_default();
        let source = Some(EffectSource::effect(&src, BoxIdx::Keyword).on_instance(Some(attacker)));
        let allies: Vec<Iid> = self.read_query(|reader| {
            reader.game.players[ap]
                .battle
                .iter()
                .filter(|i| i.iid != attacker && !i.suspended)
                .map(|i| i.iid)
                .filter(|&iid| {
                    reader.is_field_digimon(iid)
                        && crate::card_def::can_pay_suspend(
                            reader.board,
                            reader.registry,
                            ap,
                            source,
                            iid,
                        )
                })
                .collect()
        })?;
        let Some(ally) = self.choose_optional_labeled(
            ap,
            allies,
            PickIntent::MayActivate,
            None,
            &src,
            &ALLIANCE_ALLY,
        )?
        else {
            return Ok(()); // §16-24 "by suspending" is optional → declined / none eligible
        };
        let Some(attack_id) = self.current_attack_id() else {
            return Ok(());
        };
        // Name WHO fired ＜Alliance＞ before its facts land — the ally's suspend and
        // the attacker's DP/`＜Security A.＞` pump otherwise show up causeless in the log.
        let attacker_ref = self.card_ref(attacker);
        self.events.push(ClientEvent::KeywordActivated {
            card: attacker_ref,
            keyword: Kw::Alliance,
            inherited_from: None,
            attack_id: self.current_attack_id(),
        });
        if !self
            .apply_sequence(vec![Op::Suspend { iid: ally }], source, ap, generation)?
            .took_effect(0)
        {
            return Ok(());
        }
        // Snapshot the actual suspended DP, including continuous effects, before reactors run.
        let dp = self.read_query(|reader| reader.effective_dp(ally))?;
        // (suspend itself emits the SuspendChanged display fact)
        // M1 (EX4-032/033/034): the §16-24 suspend cost was just paid — fire the dedicated
        // `AllianceSuspended` broadcast so a Terriermon/Lopmon `[Your Turn] When ＜Alliance＞ suspends
        // …` inherited reactor can respond (the generic `Event::Suspended` above can't tell an
        // Alliance suspend from an attack-declaration one, so a distinct event is required).
        self.emit_trigger(Event::AllianceSuspended { owner: ap }, generation)?;
        // The mandatory benefit (§16-24): a FIXED +DP buff on the attacker (not recomputed if the
        // ally leaves) and ＜Security A. +1＞, both for this attack.
        if let Some((p, ix)) = self.find_instance(attacker) {
            // §15-15-5 provenance: ＜Alliance＞ is the ATTACKER's own keyword effect, so the
            // granter is the attacker's controller and the source is the attacker's own card.
            // Both benefits land on the attacker itself, so the dormancy gate (opponent-effects
            // only) can never bar them — recorded truthfully all the same, because a `rule` label
            // here would be a claim that no effect was involved.
            let (buff, grant) = self.read_query(|reader| {
                let card = reader.card_ref(attacker).card.unwrap_or_default();
                let source =
                    Some(EffectSource::effect(&card, BoxIdx::Keyword).on_instance(Some(attacker)));
                (
                    reader.prepare_alliance_dp(attacker, dp, attack_id, ap),
                    reader.prepare_keyword_grant(
                        Some((Kw::SecurityAttack(1), Duration::UntilEndOfAttack(attack_id))),
                        source,
                        ap,
                    ),
                )
            })?;
            self.game
                .field_state_mut(p, FieldZone::Battle, ix)
                .buffs
                .push(buff);
            // Alliance publishes its own combined display facts below.
            if let Some(grant) = grant {
                self.install_prepared_keyword(attacker, grant);
            }
            let to = self.read_query(|reader| reader.dp(attacker))?;
            self.events.push(ClientEvent::DpChanged {
                card: self.card_ref(attacker),
                to,
            });
            self.events.push(ClientEvent::KeywordChanged {
                card: self.card_ref(attacker),
                keyword: Kw::SecurityAttack(1),
            });
        }
        Ok(())
    }

    pub(super) fn suspend(
        &mut self,
        iid: Iid,
        generation: u32,
        by_effect: bool,
    ) -> Result<bool, NeedDecision> {
        Ok(self
            .change_orientation(&[iid], true, by_effect, generation)?
            .first()
            .is_some_and(OpReport::took))
    }

    pub(super) fn suspend_together(
        &mut self,
        targets: &[Iid],
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        self.apply_protected_together(
            targets,
            source,
            controller,
            generation,
            |iid| Op::Suspend { iid },
            |sim, allowed| sim.change_orientation(allowed, true, true, generation),
        )
    }

    pub(super) fn unsuspend(&mut self, iid: Iid, generation: u32) -> Result<bool, NeedDecision> {
        Ok(self
            .unsuspend_together(&[iid], generation, true)?
            .first()
            .is_some_and(OpReport::took))
    }

    pub(super) fn unsuspend_together(
        &mut self,
        targets: &[Iid],
        generation: u32,
        by_effect: bool,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let mut allowed = Vec::new();
        for &iid in targets {
            if !allowed.contains(&iid) && self.prepare_unsuspend(iid, generation)? {
                allowed.push(iid);
            }
        }
        let reports = self.change_orientation(&allowed, false, by_effect, generation)?;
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

    /// Q1598: each owner may pay the tax before the simultaneous unsuspend.
    fn prepare_unsuspend(&mut self, iid: Iid, generation: u32) -> Result<bool, NeedDecision> {
        let Some((p, ix)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        };
        if !self.game.players[p].battle[ix].suspended {
            self.refuse(Some(iid), FailReason::NoChange);
            return Ok(false);
        }
        if self.read_op_query(|reader| reader.restricted(iid, Restriction::Unsuspend))? {
            self.refuse(Some(iid), FailReason::Prohibited);
            return Ok(false);
        }
        let tax = self
            .read_op_query(|reader| reader.collect_modifiers(iid))?
            .iter()
            .filter(|m| matches!(m, Modifier::UnsuspendTax))
            .count();
        if tax > 0 {
            let source = self.top_face(iid).unwrap_or_default();
            if !self.ask_yesno_labeled(p, &source, &UNSUSPEND_TAX_GATE)? {
                return Ok(false);
            }
            if self.probe_reads_active() && self.game.players[p].hand.len() < tax {
                return Ok(false);
            }
            self.probe_read_zone(ZoneId::Hand(p))?;
            let hand = card_numbers(&self.game.players[p].hand);
            let Some(indices) =
                self.choose_exact_cards_labeled(p, hand, tax, &source, &UNSUSPEND_TAX_TRASH)?
            else {
                return Ok(false);
            };
            if !self.pay_unsuspend_tax(p, indices, generation)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn change_orientation(
        &mut self,
        targets: &[Iid],
        suspended: bool,
        by_effect: bool,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        self.atomic_step(|sim| {
            let restriction = if suspended {
                Restriction::Suspend
            } else {
                Restriction::Unsuspend
            };
            let mut members = Vec::new();
            let mut accepted = Vec::new();
            let mut reports = Vec::new();
            for &iid in targets {
                let Some((owner, zone, ix)) = sim.find_field_instance(iid) else {
                    sim.refuse(Some(iid), FailReason::Gone);
                    reports.push(OpReport::Failed);
                    continue;
                };
                let inst = match zone {
                    FieldZone::Battle => &sim.game.players[owner].battle[ix],
                    FieldZone::Breeding => &sim.game.players[owner].breeding[ix],
                };
                if accepted.contains(&iid) || inst.suspended == suspended {
                    sim.refuse(Some(iid), FailReason::NoChange);
                    reports.push(OpReport::Failed);
                    continue;
                }
                if sim.read_query(|r| r.restricted(iid, restriction))? {
                    sim.refuse(Some(iid), FailReason::Prohibited);
                    reports.push(OpReport::Failed);
                    continue;
                }
                accepted.push(iid);
                reports.push(OpReport::taken_if(true));
            }
            for &iid in &accepted {
                if let Some((owner, zone, ix)) = sim.find_field_instance(iid) {
                    match zone {
                        FieldZone::Battle => {
                            *sim.game
                                .field_state_mut(owner, FieldZone::Battle, ix)
                                .suspended = suspended
                        }
                        FieldZone::Breeding => {
                            *sim.game
                                .field_state_mut(owner, FieldZone::Breeding, ix)
                                .suspended = suspended
                        }
                    }
                    sim.events.push(ClientEvent::SuspendChanged {
                        card: sim.card_ref(iid),
                        suspended,
                    });
                }
            }
            sim.refresh_persistent_order()?;
            // Q6262: orientation and its continuous modifiers change at the same instant.
            for iid in accepted {
                let Some((owner, _, _)) = sim.find_field_instance(iid) else {
                    continue;
                };
                if let Some(facts) =
                    sim.read_query(|r| CardAtEvent::capture_on(r.board, r.registry, iid))?
                {
                    members.push(Suspension {
                        iid,
                        owner,
                        by_effect,
                        facts,
                    });
                }
            }
            if !members.is_empty() {
                let event = if suspended {
                    Event::Suspended { members }
                } else {
                    Event::Unsuspended { members }
                };
                sim.emit_trigger(event, generation)?;
            }
            Ok(reports)
        })
    }

    fn pay_unsuspend_tax(
        &mut self,
        player: Pid,
        indices: Vec<usize>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        Ok(self
            .apply_sequence(
                vec![Op::TrashFromHand { player, indices }],
                None,
                player,
                generation,
            )?
            .cost_paid())
    }
}

impl Reader<'_> {
    /// Declaration conditions filter candidates; processing viability only adds a warning.
    fn counter_boxes(&self, iid: Iid) -> Vec<Responder> {
        self.held_effect_boxes(iid, When::Counter)
            .into_iter()
            .filter(|source| {
                self.registry
                    .get(&source.source)
                    .and_then(|def| def.effects.get(source.effect_idx))
                    .is_some_and(|eff| {
                        self.field_activation_condition_ok(eff, source, Event::TurnEnded)
                    })
            })
            .collect()
    }

    pub(super) fn pending_keyword_ability(
        &self,
        iid: Iid,
        kind: PendingKind,
    ) -> Option<crate::state::KeywordAbility> {
        if let PendingKind::Alliance { attack_id, .. } | PendingKind::Raid { attack_id, .. } = &kind
            && !self.game.current_attack.as_ref().is_some_and(|attack| {
                attack.attack_id == *attack_id && attack.attacker == iid && !attack.ended
            })
        {
            return None;
        }
        let copy = kind.clone().keyword_copy()?;
        self.keyword_abilities(iid).into_iter().find(|ability| {
            ability.copy == copy
                && matches!(
                    (kind.clone(), ability.property),
                    (PendingKind::Alliance { .. }, Property::Alliance)
                        | (PendingKind::Raid { .. }, Property::Raid)
                        | (PendingKind::Vortex { .. }, Property::Vortex)
                        | (PendingKind::Overclock { .. }, Property::Overclock { .. })
                        | (PendingKind::Execute { .. }, Property::Execute)
                        | (PendingKind::Engage { .. }, Property::Engage)
                )
        })
    }

    pub(super) fn has_pending_keyword(&self, iid: Iid, kind: PendingKind) -> bool {
        self.pending_keyword_ability(iid, kind).is_some()
    }

    /// §11: whether `attacker` may declare an attack on `target` now. §11-1-2 only the turn
    /// player attacks; a Tamer can't (§4-3-1: a field Digi-Egg counts as a Digimon); §11-2-5
    /// the attacker must be unsuspended (able to suspend); §7-1-2-1 it can't attack the turn
    /// it was played unless `<Rush>` (§16-15/§1-3-1); it must not be restricted from
    /// attacking. §11-2-7-1: a Digimon target must be one of the OPPONENT's **suspended**
    /// field Digimon that can be attacked (the `CardType::Digimon` gate is load-bearing — a
    /// suspended Tamer would otherwise be dragged into a 0-DP battle). The single legality
    /// source shared by `attack` and `legal_actions`.
    pub(crate) fn can_attack(&self, attacker: Iid, target: AttackTarget) -> bool {
        self.attack_legal(attacker, target, AttackFlags::NORMAL)
    }

    /// Fresh candidates for an effect attack, using this Reader's information budget.
    /// A current attack forbids another declaration; no prospective unsuspension or Rush is assumed.
    pub(crate) fn can_effect_attack(&self, attacker: Iid, scope: OptionalAttackScope) -> bool {
        if self.game.current_attack.is_some() {
            return false;
        }
        let Some((owner, _)) = self.find_instance(attacker) else {
            return false;
        };
        let flags = AttackFlags::effect_scope(scope);
        match scope {
            OptionalAttackScope::Player => self.attack_legal(attacker, AttackTarget::Player, flags),
            OptionalAttackScope::Any => {
                !self.legal_attack_targets(attacker, owner, flags).is_empty()
            }
            OptionalAttackScope::Digimon | OptionalAttackScope::DigimonIncludingUnsuspended => {
                self.game.players[1 - owner].battle.iter().any(|target| {
                    self.attack_legal(attacker, AttackTarget::Digimon(target.iid), flags)
                })
            }
        }
    }

    /// §11 legality under the [`AttackFlags`] waivers. `bypass_sickness` waives ONLY §7-1-2-1
    /// summoning sickness ("can attack the turn it was played", ＜Vortex＞);
    /// `bypass_turn_end` waives ONLY the §16-16 "turn would end" gate (the end-of-turn attack
    /// IS that window — also the N11b ST22-08 effect attack). Only ordinary actions require
    /// Main phase; effect-granted attacks retain the current phase (§6-6-2). Turn ownership,
    /// attacker orientation/restrictions and target legality still apply.
    pub(super) fn attack_legal(
        &self,
        attacker: Iid,
        target: AttackTarget,
        flags: AttackFlags,
    ) -> bool {
        // §11-2-4: no declaration can begin inside another attack.
        if self.game.current_attack.is_some() {
            return false;
        }
        let Some((ap, ai)) = self.find_instance(attacker) else {
            return false;
        };
        let inst = &self.game.players[ap].battle[ai];
        // §7-1-2-1: only an explicit play-turn permission or ＜Rush＞ bypasses this lock.
        let played_locked = !flags.bypass_sickness
            && inst.played_this_turn
            && !self.has_keyword(attacker, Property::Rush);
        if ap != self.game.turn
            || (self.game.phase != Phase::Main && !flags.by_effect)
            || !self.is_field_digimon(attacker)
            // G4 (BT12-083 Q4998): a "may attack without suspending" effect may declare even while
            // the attacker is already suspended; every other attack still requires unsuspended.
            || (inst.suspended && !flags.bypass_suspended)
            || played_locked
            || self.restricted(attacker, Restriction::Attack)
        // "can't attack until …"
        {
            return false;
        }
        // N8 §11-2-5: "can't declare with a Digimon that can't suspend" — the §11-2
        // declaration suspends the attacker, so a Suspend-restricted Digimon can't declare.
        // An ＜Overclock＞ attack is "without suspending" (`suspend_on_declare = false`) and
        // stays legal.
        if flags.suspend_on_declare && self.restricted(attacker, Restriction::Suspend) {
            return false;
        }
        if !flags.bypass_turn_end && self.turn_should_end() {
            return false;
        }
        match target {
            // O2 §11-2-7: "can't attack players" forbids only a player-targeted attack.
            AttackTarget::Player => {
                if self.restricted(attacker, Restriction::AttackPlayers)
                    || self.restricted(attacker, Restriction::OnlyAttackSuspended)
                {
                    return false;
                }
                // GG8 (BT13-075 Alphamon Q2312): the RETROACTIVE bar — `attacker`'s controller is the
                // restricted side, the bar is still live (turn_count ≤ until), and `attacker`'s play
                // cost is ≥ 10 (read fresh = re-evaluated, so a Digimon that climbed to ≥10 since the
                // box resolved is barred too).
                //
                // "play cost 10 or more" reads the play cost the field Digimon HAS RIGHT
                // NOW — the single `effective_play_cost` source, not the top card's print. The two
                // axes stay apart (rules-research 2026-08-25 ㊴/㊴-補): a reduction paid AT PLAY
                // ("支払う登場コスト -X", `play_cost_mods` / `Replace::ReducePlayCost`) never enters
                // `Modifier::PlayCost` and so is correctly invisible here (Q1785: "regardless of the
                // cost actually paid"), while an effect that changes the Digimon's play-cost
                // INFORMATION does count — Q2647's subject is "that Digimon's play cost", and
                // BT16-060's own next clause reads "play cost 4 or less" off the same value. Whole
                // pool with such an effect: BT16-060, EX10-033. Grade A− (Q2647's wording applied to
                // BT13-075's "10 or more"; no BT13-075-specific ruling on this direction).
                if let Some((restricted, until)) = self.game.opp_cost10plus_cant_attack_players
                    && restricted == ap
                    && self.game.turn_count <= until
                    && self
                        .board
                        .effective_play_cost(self.registry, attacker)
                        .raw()
                        .is_some_and(|c| c >= 10)
                {
                    return false;
                }
            }
            AttackTarget::Digimon(t) => {
                // N9 (BT23-051) §11-2-7: "can't attack your opponent's Digimon" forbids
                // only a Digimon-targeted DECLARATION — the mirror of the `AttackPlayers` gate.
                if self.restricted(attacker, Restriction::AttackDigimon) {
                    return false;
                }
                // §11-2-7-1: the target is an OPPONENT field Digimon (§4-3-1 incl. egg) that can
                // be attacked — normally it must be **suspended**, but A3 ST12-08 SaviorHuckmon's
                // "may also attack unsuspended Digimon" relaxes that for the buffed attacker.
                let opp = self.find_instance(t).is_some_and(|(tp, _)| tp != ap);
                let suspended = self
                    .find_instance(t)
                    .is_some_and(|(tp, ti)| self.game.players[tp].battle[ti].suspended);
                let targetable = opp
                    // §15-1-3: prohibitions beat every declaration permission, including Execute.
                    && (suspended || !self.restricted(attacker, Restriction::OnlyAttackSuspended))
                    && self.is_field_digimon(t)
                    && !self.cannot_be_attacked(t) // §15-1-3 "can't be attacked" still wins
                    && !self.security_attacker_barred_from(attacker, t) // M11 (BT10-042 Venusmon)
                    // N1 §16-38 ＜Execute＞: the keyword's own waiver also opens an unsuspended target.
                    && (suspended
                        || flags.allow_unsuspended_target
                        || (flags.by_blitz && self.collect_modifiers(attacker).contains(&Modifier::BlitzAttackUnsuspended))
                        || self.may_attack_unsuspended(attacker, t));
                if !targetable {
                    return false; // §11-2-7: not a legal target
                }
            }
        }
        true
    }

    /// A3 §11-2-7 (ST12-08 SaviorHuckmon / N3 BT2-051 RustTyrannomon): whether `attacker` may
    /// attack the UNSUSPENDED `target` via a "may also attack unsuspended Digimon" permission. Read
    /// through the single `collect_modifiers` fold (board-static `Persistent` grants + one-shot
    /// `BuffKind::AttackUnsuspended` both surface as `Modifier::AttackUnsuspended(scope)`). M7
    /// (BT7-095 Blue Hawaii Death): an `Any`-scope permission opens any unsuspended target;
    /// a `NoDigivolutionCards`-scope one opens it only when the target has no digivolution cards
    /// (`stack.len() <= 1`). The narrow permission alone never reaches a stacked target.
    pub(super) fn may_attack_unsuspended(&self, attacker: Iid, target: Iid) -> bool {
        let target_has_no_digivolution = self
            .board
            .instance(target)
            .is_some_and(|inst| inst.digivolution_len() == 0);
        self.collect_modifiers(attacker).iter().any(|m| match m {
            Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any) => true,
            Modifier::AttackUnsuspended(AttackUnsuspendedScope::NoDigivolutionCards) => {
                target_has_no_digivolution
            }
            Modifier::AttackUnsuspended(AttackUnsuspendedScope::LevelAtMost(level)) => self
                .board
                .live_top(self.registry, target)
                .and_then(|card| card.effective_level().raw())
                .is_some_and(|target_level| target_level <= *level),
            _ => false,
        })
    }

    /// NEW-2 (EX11-062 Shoto Kazama): whether `attacker`'s ＜Vortex＞ end-of-turn attack may
    /// also target the opponent PLAYER — a `Modifier::VortexAttackPlayer` permission surfaced through the
    /// single `collect_modifiers` fold (a board-static `Persistent` grant). Read ONLY in `vortex_step`.
    pub(super) fn may_vortex_attack_player(&self, attacker: Iid) -> bool {
        self.collect_modifiers(attacker)
            .contains(&Modifier::VortexAttackPlayer)
    }

    /// §11-2-7: whether `iid` currently can't be chosen as an attack target.
    pub(super) fn cannot_be_attacked(&self, iid: Iid) -> bool {
        self.collect_modifiers(iid)
            .contains(&Modifier::Immune(Immunity::BeingAttacked))
    }

    /// M11 (BT10-042 Venusmon): whether `attacker` is barred from declaring an attack
    /// against the DEFENDER `target` because the defender carries
    /// [`CardDef::cant_be_attacked_by_security_attacker`] AND `attacker` currently HAS ＜Security
    /// Attack＞ (any sign, Q1966). Defender-keyed (NOT a global attacker restriction) and far narrower
    /// than [`Immunity::BeingAttacked`] (which is unconditional): the bar is conditional on the
    /// SPECIFIC attacker's effective ＜Sec A.＞ (Q1969). The `[Opponent's Turn]` window is implicit — an
    /// attack happens on the attacker's turn, which is the defender owner's opponent's turn. Read
    /// fresh here (NOT inside `collect_modifiers`), so the attacker's effective ＜Sec A.＞ read does not
    /// recurse.
    ///
    /// §15-15-5: the bar is an effect of the DEFENDER's card landing on the ATTACKER, so
    /// an attacker that "isn't affected by the effects of your opponent's Digimon" is not barred.
    /// Both halves of BT10-042's one printed sentence therefore answer to the same immunity — Q1963
    /// states the sentence as one package the opponent's Digimon are subject to: "all of your
    /// opponent's Digimon with either ＜Security Attack +1＞ or ＜Security Attack -1＞ are affected
    /// by 'can't attack this Digimon and can't activate [When Attacking] and [When Digivolving]
    /// effects.'", and Q4303 defines the immunity as "This effect prevents Digimon from being
    /// affected by effects." Q1969 fixes the bar as one on DECLARING ("It prevents Digimon with
    /// ＜Security Attack＞ from declaring the attack"), i.e. processing aimed at the attacker rather
    /// than a change of timing (Q2628) or a player-subject prohibition (Q2320).
    ///
    /// Asked through the shared [`crate::state::live_effect_is_dormant`] rather than a second
    /// hand-written copy of the criterion. Source side / card type come from the DEFENDER (the card
    /// printing the flag), exactly as the persistent gate fills `EffectProvenance` from the
    /// persistent's own controller and `def.card_type`.
    fn security_attacker_barred_from(&self, attacker: Iid, target: Iid) -> bool {
        let Some(def) = self.board.live_top(self.registry, target) else {
            return false;
        };
        if !def.cant_be_attacked_by_security_attacker()
            || !self.board.has_security_attack(self.registry, attacker)
        {
            return false;
        }
        let Some((defender_side, _)) = self.find_instance(target) else {
            return false;
        };
        !self.board.effect_is_dormant(
            self.registry,
            attacker,
            EffectProvenance {
                source_iid: Some(target),
                granter: defender_side,
                // The ONE mapping, asked of the DEFENDER's own instance (the card
                // printing the flag) — so a treated-as-Digimon defender is recorded as both.
                source_types: crate::sim::EffectSource::effect(def.number(), BoxIdx::Keyword)
                    .on_instance(Some(target))
                    .card_types(self.board, self.registry),
            },
        )
    }

    /// §11-1-2 / §12-1: whether `iid` currently can't take action `r` ("can't attack /
    /// can't block until …") — the single [`crate::state::restriction_active`] fold (an active
    /// [`Modifier::Restrict`], plus the N5 live suspend board lock for `Restriction::Suspend`).
    pub(super) fn restricted(&self, iid: Iid, r: Restriction) -> bool {
        self.board.restricted(self.registry, iid, r)
    }
}

impl Reader<'_> {
    fn legal_attack_targets(
        &self,
        attacker: Iid,
        ap: Pid,
        flags: AttackFlags,
    ) -> Vec<AttackTarget> {
        let mut targets: Vec<AttackTarget> = Vec::new();
        if self.attack_legal(attacker, AttackTarget::Player, flags) {
            targets.push(AttackTarget::Player);
        }
        let Some(opp) = self.game.players.get(1 - ap) else {
            return targets;
        };
        for t in opp.battle.iter().map(|i| i.iid).collect::<Vec<_>>() {
            if self.attack_legal(attacker, AttackTarget::Digimon(t), flags) {
                targets.push(AttackTarget::Digimon(t));
            }
        }
        targets
    }

    pub(super) fn battle_bonus(&self, iid: Iid, opponent: Option<Iid>) -> i32 {
        let Some((p, ix)) = self.find_instance(iid) else {
            return 0;
        };
        let mut sum = 0;
        crate::state::for_each_stack_effect_set(
            &self.game.players[p].battle[ix].stack,
            self.registry,
            self.game.turn,
            p,
            iid,
            |def, loc, _| {
                for bm in def.battle_mods() {
                    if bm.active_at == loc
                        && crate::state::turn_scope_active(self.game.turn, p, bm.turn)
                    {
                        let ctx = BattleCtx::on_board(
                            self.board.for_viewer(p),
                            self.registry,
                            iid,
                            p,
                            opponent,
                        );
                        sum += (bm.apply)(&ctx);
                    }
                }
            },
        );
        sum
    }
}

impl Reader<'_> {
    /// §11-2-7-2/3: whether the in-flight attack's target can't change — the ONE answer behind
    /// both consumers (the `set_current_target` choke that refuses the switch, and the §12-1-1
    /// blocker offer that must not even be raised).
    ///
    /// ONE source, read off the ATTACKER: the persistent [`Restriction::AttackTargetChange`]
    /// (Q6081/Q2280) — printed as a `[Your Turn]` continuous box, or granted for a
    /// stated duration by a resolving effect. deleted the per-attack twin
    /// (`AttackState::no_switch` / `Op::SetAttackNoSwitch`): no printed card in the corpus scopes
    /// this lock to a single attack, so re-reading the live restriction here IS the printed
    /// meaning — including for a lock granted or lost mid-attack.
    ///
    /// `false` outside an attack (defensive).
    pub(super) fn attack_target_locked(&self) -> bool {
        let Some(a) = self.game.current_attack.as_ref() else {
            return false;
        };
        // §11-2-7-4: an attacker outside the battle area cannot change targets.
        self.find_instance(a.attacker).is_none()
            || self.restricted(a.attacker, Restriction::AttackTargetChange)
    }
    /// §12-1-1: whether the block switch can't happen AT ALL, so no ＜Blocker＞ is even offered.
    /// Two grounds, and they are DIFFERENT questions — which is why they stay two values rather
    /// than merging into one restriction:
    ///
    /// 1. [`Self::attack_target_locked`] — this attack's target can't change by any route, and a
    ///    block IS a §12-1-1 target switch. Suppressing the offer here is not a second
    ///    enforcement path but a cost problem: the §12-1-7 block cost is paid BEFORE the switch
    ///    (`self.suspend(blk, …)` runs ahead of `set_current_target`), so a blocker offered under
    ///    the lock would suspend for a redirect the choke then refuses. The ＜Raid＞ / effect
    ///    switches carry no such cost and are stopped at the choke alone.
    /// 2. ＜Unblockable＞ ([`Restriction::Unblockable`], ST8-09) — a BLOCK-ONLY bar that leaves
    ///    every other §11-2-7-2/3 switch legal, so it is strictly weaker than (1).
    ///
    /// A future source of "this attack admits no blocker" extends exactly one of the two: a
    /// general target lock goes into `attack_target_locked`, a block-specific one goes here.
    /// The PARTIAL block bar ([`Restriction::UnblockableByNoDigivolutionCards`]) belongs to
    /// neither — it thins the candidate list instead of emptying the offer, and lives in the
    /// candidate filter at the call site.
    ///
    /// Takes no attacker: both halves read the SAME in-flight attacker out of
    /// `game.current_attack`, so there is no parameter to pass the wrong `Iid` through.
    pub(super) fn block_switch_barred(&self) -> bool {
        let Some(a) = self.game.current_attack.as_ref() else {
            return false; // outside an attack there is no block to bar (defensive)
        };
        self.attack_target_locked() || self.restricted(a.attacker, Restriction::Unblockable)
    }
    /// §16-23: `owner`'s **unsuspended** battle-area Digimon tied for the highest
    /// effective DP (empty if none) — the `<Raid>` target candidates.
    pub(super) fn highest_dp_unsuspended(&self, owner: Pid) -> Vec<Iid> {
        let unsuspended: Vec<Iid> = self.game.players[owner]
            .battle
            .iter()
            .filter(|i| !i.suspended)
            .map(|i| i.iid)
            .filter(|&iid| self.is_field_digimon(iid) && !self.cannot_be_attacked(iid))
            .collect();
        match unsuspended.iter().map(|&iid| self.effective_dp(iid)).max() {
            Some(top) => unsuspended
                .into_iter()
                .filter(|&iid| self.effective_dp(iid) == top)
                .collect(),
            None => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    fn presentation_game(attacker: &[&str], defender: &[&str]) -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, attacker, false));
        g.players[1].battle.push(inst(2, defender, true));
        for player in &mut g.players {
            player.deck = vec!["ST1-03".into(); 5];
            player.security = vec!["ST1-03".into(); 3];
        }
        g
    }

    #[test]
    fn attack_ready_waits_for_effect_deletion_and_final_block_target() {
        let reg = card_registry();
        let mut g = presentation_game(&["ST7-09"], &["BT2-069", "BT2-073"]);
        g.players[1].battle.push(inst(3, &["ST1-06"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert!(e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::Deleted {
                cause: Cause::Effect,
                ..
            }
        )));
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::AttackReady { .. }))
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().prompt.intent, PickIntent::Block);
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::AttackReady { .. }))
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        assert!(e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::AttackReady {
                proceeds: true,
                target: Some(CardRef { iid: Some(3), .. }),
                ..
            }
        )));
    }

    #[test]
    fn attack_ready_precedes_battle_deletion_even_when_its_effect_pauses() {
        let reg = card_registry();
        let mut e = Engine::new(
            presentation_game(&["ST1-09"], &["BT2-069", "BT2-072"]),
            &reg,
        );
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        let ready = e
            .events()
            .iter()
            .position(|ev| matches!(ev, ClientEvent::AttackReady { proceeds: true, .. }))
            .unwrap();
        let deleted = e
            .events()
            .iter()
            .position(|ev| matches!(ev, ClientEvent::Deleted { .. }))
            .unwrap();
        assert!(ready < deleted);
        let prefix = e.events().to_vec();
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(&e.events()[..prefix.len()], prefix.as_slice());
        assert_eq!(
            e.events()
                .iter()
                .filter(|ev| matches!(ev, ClientEvent::AttackReady { .. }))
                .count(),
            1
        );
    }

    #[test]
    fn attack_ready_does_not_confuse_an_effect_battle_with_the_attack() {
        let reg = card_registry();
        let mut g = presentation_game(&["BT25-020"], &["BT2-069", "BT2-073"]);
        g.players[0].battle.push(inst(4, &["ST1-09"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![4])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert!(
            e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::BattleByEffect { .. }))
        );
        assert!(e.events().iter().any(|ev| matches!(
            ev,
            ClientEvent::Deleted {
                cause: Cause::Battle,
                ..
            }
        )));
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::AttackReady { .. }))
        );
    }

    #[test]
    fn attack_ready_cancels_a_self_deleted_attacker_without_a_lunge_boundary() {
        let reg = card_registry();
        let mut e = Engine::new(presentation_game(&["BT14-102"], &["ST1-09"]), &reg);
        let mut result = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..12 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseMode { .. } => Answer::Number(1),
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![2]),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected choice {other:?}"),
            };
            result = e.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        assert!(e.committed().players[0].battle.is_empty());
        let markers: Vec<_> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::AttackReady { proceeds, .. } => Some(*proceeds),
                _ => None,
            })
            .collect();
        assert_eq!(markers, vec![false]);
    }

    #[test]
    fn only_effect_attacks_can_declare_outside_main() {
        use super::{AttackFlags, Reader};
        let reg = card_registry();
        let mut g = Game::new();
        g.memory = 1;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["ST1-11"], false));
        g.players[1].battle.push(inst(2, &["EX5-025"], true));
        for phase in [Phase::Unsuspend, Phase::Draw, Phase::Breeding, Phase::Main] {
            g.phase = phase;
            let r = Reader::new(&g, &reg);
            assert_eq!(
                r.can_attack(1, crate::AttackTargetData::Player),
                phase == Phase::Main
            );
            for flags in [
                AttackFlags::EFFECT,
                AttackFlags::END_OF_TURN,
                AttackFlags::END_OF_TURN_NO_SUSPEND,
                AttackFlags::VORTEX,
                AttackFlags::OVERCLOCK,
                AttackFlags::EXECUTE,
            ] {
                assert!(r.attack_legal(1, crate::AttackTargetData::Digimon(2), flags));
                assert!(
                    !r.attack_legal(2, crate::AttackTargetData::Player, flags),
                    "effects still require the turn player's attacker"
                );
            }
        }
    }

    #[test]
    fn effect_battle_outcomes_keep_the_supplied_processing_generation() {
        let registry = Registry::new(vec![
            crate::cards::card("BT25-058").unwrap(),
            crate::cards::card("BT13-065").unwrap(),
        ]);
        for generation in [1, 4] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.next_iid = 20;
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["BT25-058".into()]));
            game.players[1]
                .battle
                .push(Instance::new(10, vec!["BT13-065".into()]));
            let mut sim = super::Sim::new(&mut game, &registry, &[]);
            sim.emit_trigger(crate::LiveEvent::InvokedOnPlay { iid: 1 }, generation)
                .unwrap();
            sim.apply_op(
                crate::OpData::BattleByEffect {
                    attacker: 1,
                    target: 10,
                    comparison: BattleComparison::Rules,
                },
                None,
                0,
                generation.saturating_add(1),
            )
            .unwrap();
            let (_, chooser, positions) = sim.pending_batch(None).unwrap();
            assert_eq!(
                chooser, 1,
                "the derived opponent deletion resolves before old turn-player effects"
            );
            assert!(
                positions
                    .iter()
                    .all(|&i| sim.game.pending[i].source == "BT13-065"
                        && sim.game.pending[i].generation == generation.saturating_add(1))
            );
        }
    }

    // ── F1/F2 regression fixtures ──
    // A 3000-DP attacker carrying ＜Retaliation＞.
    static RETAL: CardDef = CardDef {
        number: "T-RETAL",
        name: "Retalmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Retaliation],
        ..CardDef::EMPTY
    };
    // A 5000-DP Digimon that "isn't affected by the effects of your opponent's Digimon".
    static IMMUNE_FX: CardDef = CardDef {
        number: "T-IMMFX",
        name: "Immunemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };
    // An ＜Overclock (Puppet)＞ holder and a [Puppet] sacrifice that "can't be deleted".
    static OC: CardDef = CardDef {
        number: "T-OC",
        name: "クロックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        properties: &[Property::Overclock {
            trait_: "パペット型",
        }],
        ..CardDef::EMPTY
    };
    static SAC_IMMUNE: CardDef = CardDef {
        number: "T-SAC",
        name: "Sacmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::PUPPET],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Immune(Immunity::Deletion)]),
        }],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance {
            iid,
            stack: cards
                .iter()
                .map(|c| StackCard::up((c.to_string()).into()))
                .collect(),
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

    #[test]
    fn turn_player_wins_and_piercing_activate_before_opposing_retaliation() {
        let registry = Registry::new(vec![
            crate::cards::card("BT3-111").unwrap(),
            crate::cards::card("BT25-048").unwrap(),
            crate::cards::card("BT2-074").unwrap(),
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.next_iid = 20;
        game.players[0]
            .battle
            .push(inst(1, &["BT25-048", "BT3-111"], false));
        game.players[0].deck.push("BT2-074".into());
        game.players[1].battle.push(inst(10, &["BT2-074"], true));
        game.players[1].security.push("BT2-074".into());
        let mut engine = Engine::new(game, &registry);
        let mut result = engine.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        for _ in 0..16 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
            let answer = match engine.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                _ => Answer::Bool(false),
            };
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            engine.committed().players[0].hand.len(),
            1,
            "the surviving winner draws before Retaliation activates"
        );
        assert!(engine.committed().players[0].battle.is_empty());
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(
            engine.committed().players[1].security.len(),
            1,
            "no attacker remains to perform the scheduled check"
        );
        let piercing = engine
            .events()
            .iter()
            .position(|e| {
                matches!(
                    e,
                    ClientEvent::KeywordActivated {
                        keyword: Kw::Piercing,
                        ..
                    }
                )
            })
            .unwrap();
        let retaliation = engine
            .events()
            .iter()
            .position(|e| {
                matches!(
                    e,
                    ClientEvent::KeywordActivated {
                        keyword: Kw::Retaliation,
                        ..
                    }
                )
            })
            .unwrap();
        assert!(piercing < retaliation);
    }

    #[test]
    fn simultaneous_double_ko_does_not_trigger_retaliation() {
        let registry = Registry::new(vec![crate::cards::card("BT2-074").unwrap()]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.next_iid = 20;
        game.players[0].battle.push(inst(1, &["BT2-074"], false));
        game.players[1].battle.push(inst(10, &["BT2-074"], true));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10)
            }),
            StepResult::Idle
        );
        assert!(
            engine
                .committed()
                .players
                .iter()
                .all(|p| p.battle.is_empty())
        );
        assert!(!engine.events().iter().any(|e| matches!(
            e,
            ClientEvent::KeywordActivated {
                keyword: Kw::Retaliation,
                ..
            }
        )));
    }

    #[test]
    fn replaying_the_retaliator_first_cancels_its_anchored_retaliation() {
        let registry = Registry::new(vec![
            &SEC,
            crate::cards::card("BT3-111").unwrap(),
            crate::cards::card("BT2-074").unwrap(),
        ]);
        for replay_first in [true, false] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.next_iid = 20;
            let mut retaliator = inst(1, &["T-SEC", "BT2-074"], false);
            retaliator.buffs.push(Buff::rule(
                BuffKind::Keyword(Kw::Fortitude),
                crate::DurationData::Permanent,
            ));
            game.players[0].battle.push(retaliator);
            game.players[1].battle.push(inst(10, &["BT3-111"], true));
            let mut engine = Engine::new(game, &registry);
            let mut result = engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            });
            let mut chose = false;
            for _ in 0..16 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
                engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &registry);
                let answer = match engine.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        let keyword = if replay_first {
                            "Fortitude"
                        } else {
                            "Retaliation"
                        };
                        let index = options
                            .iter()
                            .position(|e| e.keyword.as_deref() == Some(keyword))
                            .unwrap();
                        chose = true;
                        Answer::Number(index as i32)
                    }
                    _ => Answer::Bool(false),
                };
                result = engine.answer_choice(answer);
            }
            assert!(chose);
            assert_eq!(result, StepResult::Idle);
            assert_eq!(engine.committed().players[0].battle.len(), 1);
            assert_ne!(engine.committed().players[0].battle[0].iid, 1);
            assert_eq!(
                engine.committed().players[1].battle.len(),
                usize::from(replay_first)
            );
            assert_eq!(
                engine.events().iter().any(|e| matches!(
                    e,
                    ClientEvent::KeywordActivated {
                        keyword: Kw::Retaliation,
                        ..
                    }
                )),
                !replay_first
            );
        }
    }

    // §16-13 a ＜Retaliation＞ deletion is the retaliator's (Digimon) EFFECT, so
    // a target with `Immunity::OpponentDigimonEffects` must survive it. Revert the fix
    // (retaliation `source: None` again) and `immune_to_current_effect` short-circuits →
    // the defender dies → this fails.
    #[test]
    fn retaliation_respects_opponent_digimon_effects_immunity() {
        let reg = Registry::new(vec![&RETAL, &IMMUNE_FX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-RETAL"], false));
        g.players[1].battle.push(inst(10, &["T-IMMFX"], true)); // suspended ⇒ attackable
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // The 3000 attacker lost the battle and was deleted …
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        // … and its retaliation could NOT delete the immune 5000 defender.
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10));
    }

    #[test]
    fn attack_events_share_one_transaction_id() {
        let reg = Registry::new(vec![&RETAL, &IMMUNE_FX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-RETAL"], false));
        g.players[1].battle.push(inst(10, &["T-IMMFX"], true));
        let mut e = Engine::new(g, &reg);

        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );

        let attack_ids: Vec<u64> = e
            .events()
            .iter()
            .filter_map(|event| match event {
                ClientEvent::AttackDeclared { attack_id, .. }
                | ClientEvent::Deleted { attack_id, .. } => *attack_id,
                _ => None,
            })
            .collect();
        assert_eq!(attack_ids, vec![1, 1]);
    }

    #[test]
    fn security_check_shares_the_attack_transaction_id() {
        let reg = Registry::new(vec![&RETAL, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-RETAL"], false));
        g.players[1].security.push(SecCard::down("T-SEC".into()));
        let mut e = Engine::new(g, &reg);

        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );

        let attack_ids: Vec<u64> = e
            .events()
            .iter()
            .filter_map(|event| match event {
                ClientEvent::AttackDeclared { attack_id, .. }
                | ClientEvent::SecurityChecked { attack_id, .. }
                | ClientEvent::SecurityCardMoved { attack_id, .. } => *attack_id,
                _ => None,
            })
            .collect();
        assert_eq!(attack_ids, vec![1, 1, 1]);
    }

    #[test]
    fn overclock_does_not_offer_a_known_immune_sacrifice() {
        let reg = Registry::new(vec![&OC, &SAC_IMMUNE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-OC"], false));
        g.players[0].battle.push(inst(2, &["T-SAC"], false));
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 2, "no security check ran");
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "immune sacrifice still on the field"
        );
        assert_eq!(c.turn, 1, "turn handed over normally");
    }

    // ── N8 (ST22-09): Restriction::Suspend enforcement points ────────────────

    // A plain attacker / blocker / victim trio for the N8 tests.
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static ALLIANCE_ATK: CardDef = CardDef {
        number: "T-ALNC",
        name: "Alliancemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Alliance],
        ..CardDef::EMPTY
    };
    static EVADER: CardDef = CardDef {
        number: "T-EVD",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    fn restrict_suspend(g: &mut Game, owner: Pid, iid: Iid, duration: Duration) {
        if let Some(inst) = g.players[owner].battle.iter_mut().find(|i| i.iid == iid) {
            inst.buffs.push(Buff::rule(
                BuffKind::Restrict(Restriction::Suspend),
                duration,
            ));
        }
    }

    // N8(b) §11-2-5: a Digimon that can't suspend can't DECLARE a (suspending) attack — the
    // declaration is illegal, so the attack is a complete no-op (no security check, no
    // suspend). Revert the `suspend_on_declare && restricted(.., Suspend)` gate in
    // `attack_legal` and the security drops to 0 → this fails.
    #[test]
    fn suspend_restricted_digimon_cannot_declare_attack() {
        let reg = Registry::new(vec![&ATK, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-ATK"], false));
        g.players[1].security = vec!["T-SEC".into()];
        restrict_suspend(&mut g, 0, 1, crate::DurationData::ThisTurn);
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 1, .. })),
            "legal_actions must not offer the illegal declaration"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 1, "no security check ran");
        assert!(
            !c.players[0].battle[0].suspended,
            "the attacker never suspended"
        );
    }

    // N8(c) §12-1-4: blocking suspends (§12-1-7), so a Suspend-restricted ＜Blocker＞ is not a
    // candidate — with it as the only blocker, no block decision is offered at all.
    #[test]
    fn suspend_restricted_blocker_is_not_offered() {
        let reg = Registry::new(vec![&ATK, &BLK, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-ATK"], false));
        g.players[1].battle.push(inst(10, &["T-BLK"], false));
        g.players[1].security = vec!["T-SEC".into()];
        restrict_suspend(&mut g, 1, 10, crate::DurationData::ThisTurn);
        let mut e = Engine::new(g, &reg);
        // Without the restriction this pauses on the block choice; with it the attack
        // resolves straight through to the security check.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 0, "the check ran unblocked");
        assert!(
            !c.players[1].battle[0].suspended,
            "the restricted blocker never suspended"
        );
    }

    // N8(a) the hard backstop: an effect's `Op::Suspend` against a restricted instance is a
    // no-op (§15-1-3: the prohibiting effect wins).
    #[test]
    fn op_suspend_on_restricted_instance_is_noop() {
        let reg = Registry::new(vec![&ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].battle.push(inst(1, &["T-ATK"], false));
        restrict_suspend(&mut g, 0, 1, crate::DurationData::ThisTurn);
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(crate::OpData::Suspend { iid: 1 }, None, 1, 0)
            .expect("no pause");
        drop(sim);
        assert!(!g.players[0].battle[0].suspended, "the suspend was refused");
    }

    #[test]
    fn alliance_bonus_survives_pause_but_not_the_next_attack() {
        static END: PromptRef = PromptRef::new("End?", "終了する？", "結束？", "结束？");
        static ATTACKER: CardDef = CardDef {
            number: "T-ALNC-READY",
            name: "Alliance Ready",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(12000),
            properties: &[Property::Alliance],
            effects: &[
                Effect::new(
                    When::Main,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| {
                            Ok(crate::OutcomeData::Sequence(
                                ctx.self_iid
                                    .clone()
                                    .map(|iid| crate::OpData::Unsuspend { iid })
                                    .into_iter()
                                    .collect(),
                            ))
                        },
                    },
                ),
                Effect::new(
                    When::EndOfAttack,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| {
                            let _ = ctx.pick_yesno_prompt(&END)?;
                            Ok(crate::OutcomeData::Nothing)
                        },
                    },
                ),
            ],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &ATTACKER,
            &crate::cards::card_st17_03::CARD,
            &crate::cards::card_st4_07::CARD,
            &BLK,
            &SEC,
        ]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-ALNC-READY"], false));
        g.players[0]
            .battle
            .push(inst(2, &["ST17-03", "ST4-07"], false));
        g.players[1].battle.push(inst(3, &["T-BLK"], false));
        g.players[1].security = vec!["T-SEC".into(); 4];
        let mut engine = Engine::new(g, &reg);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert_eq!(crate::effective_dp(engine.game(), &reg, 1), 19000);
        assert!(crate::has_keyword(
            engine.game(),
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
        let snapshot = serde_json::to_string(&engine.snapshot()).expect("snapshot");
        let mut restored = Engine::restore(serde_json::from_str(&snapshot).expect("decode"), &reg);
        let decision = engine.decision().cloned();
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![99])),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.decision(), decision.as_ref());
        assert_eq!(crate::effective_dp(engine.game(), &reg, 1), 19000);
        for game in [&mut engine, &mut restored] {
            assert_eq!(
                game.answer_choice(Answer::Iids(vec![])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                crate::effective_dp(game.game(), &reg, 1),
                19000,
                "End of Attack still has the bonus"
            );
            assert_eq!(game.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert_eq!(game.committed().players[1].security.len(), 2);
            assert_eq!(
                crate::effective_dp(game.committed(), &reg, 1),
                12000,
                "Alliance ends with this attack"
            );
            assert!(!crate::has_keyword(
                game.committed(),
                &reg,
                1,
                Property::SecurityAttack(1)
            ));
            assert_eq!(game.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
            assert_eq!(
                game.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                game.answer_choice(Answer::Iids(vec![])),
                StepResult::AwaitDecision
            );
            assert_eq!(game.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert_eq!(
                game.committed().players[1].security.len(),
                1,
                "no second Alliance payment or bonus"
            );
        }
    }

    #[test]
    fn attack_expiry_keeps_other_durations_when_attacker_leaves() {
        static LEAVER: CardDef = CardDef {
            number: "T-ATTACK-LEAVER",
            name: "Attack Leaver",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(attack) = ctx.game.current_attack() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyDp {
                                iid: ctx.game.test_reference(2),
                                delta: 5000,
                                duration: crate::DurationData::UntilEndOfAttack(
                                    attack.attack_id.clone(),
                                ),
                            },
                            crate::OpData::ModifySecurityDp {
                                player: 1,
                                delta: 5000,
                                duration: crate::DurationData::UntilEndOfAttack(attack.attack_id),
                            },
                            crate::OpData::Delete {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&LEAVER, &ALLY, &SEC]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_attack_id = 8;
        g.players[0]
            .battle
            .push(inst(1, &["T-ATTACK-LEAVER"], false));
        let mut ally = inst(2, &["T-ALLY"], false);
        ally.buffs.push(Buff::rule(
            BuffKind::Dp(1000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(ally);
        g.players[1].security = vec!["T-SEC".into(); 2];
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        assert!(
            sim.attack(
                1,
                crate::AttackTargetData::Player,
                super::AttackFlags::NORMAL,
                0
            )
            .expect("attack")
        );
        assert!(sim.find_instance(1).is_none());
        assert_eq!(sim.current_attack_id(), None);
        assert_eq!(
            sim.reader().effective_dp(2),
            3000,
            "only the turn-long bonus survives"
        );
        assert!(sim.game.players[1].security_buffs.is_empty());
        assert_eq!(sim.game.players[1].security.len(), 2);
        let applied = sim
            .apply_sequence(
                vec![
                    Op::ModifyDp {
                        iid: 2,
                        delta: 5000,
                        duration: Duration::UntilEndOfAttack(8),
                    },
                    Op::Simultaneous(Simultaneous::ModifyDp {
                        targets: vec![2],
                        delta: 5000,
                        duration: Duration::UntilEndOfAttack(8),
                    }),
                ],
                None,
                0,
                0,
            )
            .expect("expired duration settles without another decision");
        assert!(!applied.took_effect(0));
        assert!(!applied.took_effect(1));
        assert_eq!(sim.reader().effective_dp(2), 3000);
    }

    // N8(d) §15-7-2 fail-closed (＜Alliance＞): a Suspend-restricted ally can't pay the §16-24
    // suspend cost, so it is never offered — with it as the only other Digimon, the attack
    // resolves with no Alliance question.
    #[test]
    fn suspend_restricted_ally_is_not_offered_for_alliance() {
        let reg = Registry::new(vec![&ALLIANCE_ATK, &ALLY, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-ALNC"], false));
        g.players[0].battle.push(inst(2, &["T-ALLY"], false));
        g.players[1].security = vec!["T-SEC".into()];
        restrict_suspend(&mut g, 0, 2, crate::DurationData::ThisTurn);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "no Alliance offer — the only ally can't pay"
        );
        let c = e.committed();
        assert!(!c.players[0].battle[1].suspended, "ally never suspended");
        assert_eq!(c.players[1].security.len(), 0, "the attack itself ran");
    }

    // N8(d) §15-7-2 fail-closed (＜Evade＞): "by suspending it" is unpayable under the
    // restriction, so the would-be-deleted Evade question is not asked and the loser dies.
    // The defender is UNSUSPENDED (so Evade WOULD be payable without the restriction) and
    // made attackable via the A3 "may attack unsuspended" permission on the attacker.
    // Revert the `restricted(.., Suspend)` gate in `keyword_prevent_leave` and this pauses
    // on the Evade yes/no instead of resolving → fails.
    #[test]
    fn suspend_restricted_evade_is_not_offered() {
        let reg = Registry::new(vec![&ATK, &EVADER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-ATK"], false));
        g.players[0].battle[0].buffs.push(Buff::rule(
            BuffKind::AttackUnsuspended,
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(inst(10, &["T-EVD"], false)); // unsuspended ⇒ Evade payable
        restrict_suspend(&mut g, 1, 10, crate::DurationData::UntilNextTurn);
        let mut e = Engine::new(g, &reg);
        // 3000 vs 2000: the Evader loses; the restriction silences the Evade offer.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Evader was deleted without an Evade offer"
        );
    }

    // N8 duration: the `[Security]`-box wording "can't suspend until the end of your next
    // turn" — applied via `Op::Restrict { duration: UntilEndOfYourNextTurn }` (resolved
    // against the effect controller) it still binds on the holder's NEXT turn and lapses
    // after it: the restricted Digimon can't attack on its next turn, then can.
    #[test]
    fn suspend_restriction_until_end_of_your_next_turn_expires() {
        let reg = Registry::new(vec![&ATK, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-ATK"], false));
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        // The turn draw needs a card: an empty deck is a §1-2-3-2 loss at the draw phase.
        g.players[0].deck = vec!["T-ATK".into(); 2];
        g.players[1].deck = vec!["T-SEC".into(); 2];
        // P1's effect restricts P0's Digimon on P0's turn — "until the end of your (p1's)
        // next turn" resolves to the end of turn_count 2 (p1's next turn).
        {
            let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
            sim.apply_op(
                crate::OpData::Restrict {
                    iid: 1,
                    restriction: Restriction::Suspend,
                    duration: crate::DurationData::UntilEndOfYourNextTurn,
                },
                None,
                1,
                0,
            )
            .expect("no pause");
        }
        let mut e = Engine::new(g, &reg);
        // Still p0's turn: restricted → the attack is a no-op.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 2);
        // p0 passes (ends turn 1) → p1 passes (ends turn 2, the restriction expires).
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        assert_eq!(e.committed().turn, 0, "back on p0's turn");
        // The restriction lapsed: the attack now declares and checks security.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 1);
    }

    // ── N11b (ST22-08): the optional end-of-turn attack (`Op::EndOfTurnAttack`) ──

    // A Digimon whose `[End of Your Turn]` effect offers the N11b attack.
    static EOT: CardDef = CardDef {
        number: "T-EOT",
        name: "Eotmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        effects: &[Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(iid) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::EndOfTurnAttack {
                            attacker: iid.clone(),
                            suspend: true,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // N11b: at end of turn the EOT attack is legal PAST the §16-16 turn-end gate (memory on
    // the opponent's side), and §11-2-7-1 both the player and a suspended opponent Digimon
    // are offered. Picking the Digimon fights the battle and the attacker suspends (the
    // declaration suspend is NOT waived). Revert `bypass_turn_end` and no target is legal →
    // no decision → this fails.
    #[test]
    fn end_of_turn_attack_offers_player_and_suspended_digimon() {
        let reg = Registry::new(vec![&EOT, &ATK, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-EOT"], false));
        g.players[1].battle.push(inst(10, &["T-ATK"], true)); // suspended ⇒ a legal target
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        // Pass ends the turn → the [End of Your Turn] effect runs → the optional mode pick:
        // 0 = decline, then "player", then the suspended Digimon.
        assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
        match e.decision().expect("paused").kind.selection_kind() {
            DecisionKind::ChooseMode { labels, .. } => {
                let slugs: Vec<&str> = labels.iter().map(|l| l.en.as_ref()).collect();
                assert_eq!(
                    slugs,
                    vec!["decline", "player", "10"],
                    "decline + player + the suspended Digimon are offered"
                );
            }
            other => panic!("expected ChooseMode, got {other:?}"),
        }
        // Pick the Digimon target (mode 2): 5000 vs 3000 → the target dies.
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the end-of-turn battle deleted the target"
        );
        assert_eq!(c.players[1].security.len(), 1, "no player attack happened");
        assert_eq!(c.turn, 1, "the turn then handed over");
    }

    // N11b: declining (mode 0) attacks nothing.
    #[test]
    fn end_of_turn_attack_can_be_declined() {
        let reg = Registry::new(vec![&EOT, &ATK, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-EOT"], false));
        g.players[1].battle.push(inst(10, &["T-ATK"], true));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(c.players[1].security.len(), 1);
        assert_eq!(c.turn, 1);
    }

    // NEW-2 (EX11-062 Shoto Kazama): a live `Modifier::VortexAttackPlayer` grant widens the
    // ＜Vortex＞ end-of-turn window to also offer the opponent PLAYER. This fixture prints ＜Vortex＞ and
    // grants itself the marker unconditionally (`Scope::This`) — the board condition is the card's job.
    static VORTEX_PLAYER: CardDef = CardDef {
        number: "T-VXP",
        name: "Vortexmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        properties: &[Property::Vortex],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::VortexAttackPlayer]),
        }],
        ..CardDef::EMPTY
    };

    // Revert-proof: drop the `vortex_step` `may_vortex_attack_player` branch (or the marker) and the
    // window offers no "player" → `saw_player` stays false and the security is untouched.
    #[test]
    fn vortex_attack_player_offered_when_marker_live() {
        let reg = Registry::new(vec![&VORTEX_PLAYER, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(inst(1, &["T-VXP"], false));
        // Opponent has NO unsuspended Digimon (empty battle) — the only ＜Vortex＞ target is the player.
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_player = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    if let Some(k) = labels.iter().position(|l| l.en == "player") {
                        saw_player = true;
                        e.answer_choice(Answer::Number(k as i32))
                    } else {
                        e.answer_choice(Answer::Number(0))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_player,
            "the ＜Vortex＞ window offered the player once the marker was live"
        );
        assert!(
            e.committed().players[1].security.is_empty(),
            "the vortex attack on the player checked (removed) the security card"
        );
    }

    // ── N1 (§16-30 ＜Collision＞): force-block at the §12 block step ──────────────
    // A 5000-DP attacker carrying ＜Collision＞ (the printed icon; half (a) Blocker-grant is on the
    // real card, half (b) force-block is the engine behaviour this icon declares).
    static COLLIDER: CardDef = CardDef {
        number: "T-COL",
        name: "Collidemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        properties: &[Property::Collision],
        ..CardDef::EMPTY
    };

    // §16-30 half (b): while a ＜Collision＞ Digimon attacks (engine half tested with the opponent's
    // Digimon carrying PRINTED ＜Blocker＞), the defender is FORCED to block whenever possible — the
    // §12 block decision is mandatory (`min == 1`), so the defender can't decline. Revert the
    // `force_block` branch in `run_attack` (or the `min_pick`/empty-answer reject in
    // `choose_optional`) and the block decision is `min == 0` / the empty decline is accepted →
    // this fails (the security check runs unblocked and the assertions below break).
    #[test]
    fn collision_forces_the_block() {
        // Build the same ＜Collision＞-attacker board (a helper so the two sub-checks below — the
        // forced `min`/reject inspection and the resolved-block outcome — each get a FRESH engine,
        // since a rejected answer stays in the replay answer list and would poison a later resume).
        let board = || {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.players[0].battle.push(inst(1, &["T-COL"], false));
            g.players[1].battle.push(inst(10, &["T-BLK"], false)); // unsuspended printed Blocker
            g.players[1].security = vec!["T-SEC".into()];
            g
        };
        let reg = Registry::new(vec![&COLLIDER, &BLK, &SEC]);

        // (1) The block decision is MANDATORY: `min == 1`, and an empty (decline) answer is rejected
        // (re-raised), not silently accepted — a forced block can't be declined on replay.
        let mut e = Engine::new(board(), &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
            "the block step pauses on the ＜Collision＞ forced block"
        );
        match e.decision().expect("block decision").kind.selection_kind() {
            DecisionKind::ChooseDigimon {
                options, min, max, ..
            } => {
                assert!(options.contains(&10), "the printed Blocker is offered");
                assert_eq!(
                    *min, 1,
                    "＜Collision＞ makes the block mandatory (min == 1)"
                );
                assert_eq!(*max, 1);
            }
            other => panic!("expected the block ChooseDigimon, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![])),
            StepResult::AwaitDecision,
            "an empty decline of a forced block is rejected (still awaiting the block)"
        );

        // (2) Picking the only legal blocker satisfies the forced block: the attack is redirected to
        // the blocker (a battle), so the PLAYER attack never reaches the security check.
        let mut e2 = Engine::new(board(), &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
        );
        assert_eq!(e2.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e2.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the player attack was blocked, so no security check ran"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000 blocker lost to the 5000 ＜Collision＞ attacker and was deleted"
        );
    }

    // Control: WITHOUT ＜Collision＞ the same block step is DECLINABLE (`min == 0`) — the defender
    // may decline even with a legal blocker (§12 is normally optional). This is the half the
    // `force_block` change must NOT affect; together with the test above it pins the behaviour.
    #[test]
    fn non_collision_block_is_declinable() {
        let reg = Registry::new(vec![&ATK, &BLK, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-ATK"], false)); // plain attacker, no ＜Collision＞
        g.players[1].battle.push(inst(10, &["T-BLK"], false));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
        );
        match e.decision().expect("block decision").kind.selection_kind() {
            DecisionKind::ChooseDigimon { min, max, .. } => {
                assert_eq!(*min, 0, "a normal block is optional (min == 0)");
                assert_eq!(*max, 1);
            }
            other => panic!("expected the block ChooseDigimon, got {other:?}"),
        }
        // Declining is accepted → the attack proceeds to the security check unblocked.
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        assert_eq!(
            e.committed().players[1].security.len(),
            0,
            "the declined block let the player attack check the 1 security"
        );
    }

    // N11b: summoning sickness is NOT waived (no "can attack the turn it was played" text,
    // unlike ＜Vortex＞) — a just-played EOT Digimon has no legal target and offers nothing.
    // Revert the flag split (waive sickness like Vortex) and a decision appears → this fails.
    #[test]
    fn end_of_turn_attack_respects_summoning_sickness() {
        let reg = Registry::new(vec![&EOT, &ATK, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        let mut me = inst(1, &["T-EOT"], false);
        me.played_this_turn = true; // §7-1-2-1: played this turn
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(10, &["T-ATK"], true));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::Idle, "nothing to offer");
        let c = e.committed();
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(c.players[1].security.len(), 1);
    }

    // ── measurement: does activating a [Counter] that RESOLVES TO NOTHING burn the
    // §11-3 window? Two comments in this file's family disagree about this (this file's
    // `counter_options` doc vs `effect_probe.rs`) — measure instead of
    // trusting either. Q6850 (EX12-055) is the official anchor for "only 1 [Counter] per attack".

    static COUNTER_FIXTURE_ATK: CardDef = CardDef {
        number: "T-S440ATK",
        name: "S440Attacker",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static COUNTER_FIXTURE_TARGET: CardDef = CardDef {
        number: "T-S440TGT",
        name: "S440Target",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    static COUNTER_FIXTURE_GATE_A: PromptRef = PromptRef::new(
        "Delete this Digimon?",
        "このデジモンを消滅させる？",
        "要消滅這隻數碼寶貝嗎？",
        "要消灭这只数码宝贝吗？",
    );

    // COUNTER_A: a REAL "may" [Counter]. It probes LIVE — the dry run (gate pre-answered YES)
    // falls straight through to an unconditional `Op::Delete`, so `EffectProbe` sees
    // non-empty ops and offers it. Answered "no" for REAL, it resolves to `Outcome::Nothing` —
    // the "activated but did nothing" case this measurement is about.
    fn counter_a(ctx: &ActivationCtx) -> RunResult {
        if !ctx.activation_gate(&COUNTER_FIXTURE_GATE_A)? {
            return Ok(crate::OutcomeData::Nothing);
        }
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: me.clone(),
        }]))
    }
    static COUNTER_FIXTURE_COUNTER_A: CardDef = CardDef {
        number: "T-S440CTRA",
        name: "S440CounterA",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Counter,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // so a real bump_use, if it happened, would be observable
                condition: None,
                run: |ctx| counter_a(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    // COUNTER_B: an UNCONDITIONAL [Counter] — no gate, always deletes itself when actually run.
    // The "genuinely live" second option: if it ever gets to run for real, iid 3 disappears.
    fn counter_b(ctx: &Ctx) -> RunResult {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: me.clone(),
        }]))
    }
    static COUNTER_FIXTURE_COUNTER_B: CardDef = CardDef {
        number: "T-S440CTRB",
        name: "S440CounterB",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Counter,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| counter_b(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    // Control: B ALONE is genuinely live — picking it deletes itself for real. Rules out "B was
    // secretly always dead" as the explanation for it surviving in the next test.
    #[test]
    fn counter_b_alone_is_genuinely_live() {
        let reg = Registry::new(vec![
            &COUNTER_FIXTURE_ATK,
            &COUNTER_FIXTURE_COUNTER_B,
            &COUNTER_FIXTURE_TARGET,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-S440ATK"], false));
        g.players[1].battle.push(inst(3, &["T-S440CTRB"], false));
        g.players[1].battle.push(inst(4, &["T-S440TGT"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(4),
            }),
            StepResult::AwaitDecision,
            "the counter offer pauses"
        );
        let mut r = e.answer_choice(Answer::Indices(vec![0])); // the sole offered option
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0)); // any attack follow-ups
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "B's unconditional [Counter] deleted itself when actually activated"
        );
    }

    // The pick in the §11-3 window IS the declaration (ruling 87): A's printed gate is not asked
    // a second time, A's effect resolves at once, and B — genuinely live — never gets a chance in
    // the same window (§11-3-2: one `[Counter]` per attack; `choose_counter` is asked once).
    #[test]
    fn picking_a_probed_live_counter_declares_it_and_burns_the_11_3_window() {
        let reg = Registry::new(vec![
            &COUNTER_FIXTURE_ATK,
            &COUNTER_FIXTURE_COUNTER_A,
            &COUNTER_FIXTURE_COUNTER_B,
            &COUNTER_FIXTURE_TARGET,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-S440ATK"], false));
        g.players[1].battle.push(inst(2, &["T-S440CTRA"], false));
        g.players[1].battle.push(inst(3, &["T-S440CTRB"], false));
        g.players[1].battle.push(inst(4, &["T-S440TGT"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(4),
            }),
            StepResult::AwaitDecision,
            "the counter offer pauses"
        );
        match e
            .decision()
            .expect("counter decision")
            .kind
            .selection_kind()
        {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options.len(),
                    2,
                    "both A and B must probe LIVE and be offered: {options:?}"
                );
            }
            other => panic!("expected the §11-3 ChooseCards menu, got {other:?}"),
        }
        let mut r = e.answer_choice(Answer::Indices(vec![0]));
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            assert!(
                !matches!(kind, DecisionKind::YesNo),
                "the menu pick is the declaration — A's own gate is not asked again: {kind:?}"
            );
            r = e.answer_choice(Answer::Number(0)); // any attack follow-ups (battle, etc.)
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "A was declared by the pick and its effect deleted it"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "B never got a chance to run: the §11-3 window closed on the pick"
        );
    }
}

#[cfg(test)]
mod unsuspend_tax_cost_tests {
    use super::*;

    #[test]
    fn unsuspend_tax_requires_complete_actual_trash() {
        static CARD: CardDef = CardDef {
            number: "T-TAX-COST",
            name: "Tax cost",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD]);
        // Stale selected indices exercise the real payment handler, not a legal
        // player's permission to deliberately pay only part of an exact cost.
        for (indices, removed, complete) in [
            (vec![2, 3], 0, false),
            (vec![0, 3], 1, false),
            (vec![0, 1], 2, true),
        ] {
            let mut game = Game::new();
            game.players[0].hand = vec![CARD.number.into(), CARD.number.into()];
            let mut sim = Sim::new(&mut game, &registry, &[]);
            assert_eq!(sim.pay_unsuspend_tax(0, indices, 0).unwrap(), complete);
            assert_eq!(sim.game.players[0].trash.len(), removed);
            assert_eq!(sim.game.players[0].hand.len(), 2 - removed);
        }
    }
}

impl Reader<'_> {
    /// §16-34 / §15-7-4: a matching token or trait card must be deletable as the cost.
    pub(super) fn overclock_cost_ok(
        &self,
        iid: Iid,
        trait_: &str,
        controller: Pid,
        source: Option<EffectSource<'_>>,
    ) -> bool {
        let Some(def) = self.board.live_top(self.registry, iid) else {
            return false;
        };
        (def.is_token() || def.has_trait(trait_))
            && !self.immune_to_current_effect(iid, source, controller)
            && !self.protected_from_deletion(iid, Cause::Overclock, Some(controller))
    }
}

impl Reader<'_> {
    /// A hand Counter requires a legal source for its printed evolution method.
    /// Blast DNA also needs its named pair; an ordinary evolution line cannot substitute.
    pub(super) fn hand_counter_options(&self, owner: Pid) -> Vec<usize> {
        let Some(_pl) = self.game.players.get(owner) else {
            return Vec::new();
        };
        self.board
            .for_viewer(owner)
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, card)| {
                self.registry.get(card).is_some_and(|d| {
                    d.effects
                        .iter()
                        .any(|e| e.when == When::Counter && e.active_at == ActiveAt::Hand)
                        && if d.blast_dna.is_some() {
                            crate::sim::blast_dna_digivolve_sources(
                                self.board,
                                self.registry,
                                owner,
                                card,
                            )
                        } else {
                            !self.blast_digivolve_sources(owner, card).is_empty()
                        }
                })
            })
            .map(|(i, _)| i)
            .collect()
    }
}

impl Reader<'_> {
    pub(super) fn piercing_pending_is_live(&self, pe: &PendingEffect, attack_id: u64) -> bool {
        pe.iid.is_some_and(|iid| {
            self.game
                .current_attack
                .as_ref()
                .is_some_and(|a| a.attack_id == attack_id && a.attacker == iid)
                && self.find_instance(iid).is_some()
                && self.has_keyword(iid, Property::Piercing)
        })
    }
}

#[cfg(test)]
mod rule_attack_probe_tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-RULE-ATTACK-PROBE",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 2,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-RULE-ATTACK-PROBE-OTHER",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };

    #[test]
    fn completed_rule_batch_survives_unknown_counter_and_security_reads() {
        let registry = Registry::new(vec![&ATTACKER, &OTHER]);
        for hand_scan in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 6;
            game.players[0]
                .battle
                .push(Instance::new(1, vec![ATTACKER.number.into()]));
            game.players[1]
                .battle
                .push(Instance::new(2, vec![OTHER.number.into()]));
            if hand_scan {
                game.players[1].hand.push(OTHER.number.into());
            } else {
                game.players[1]
                    .security
                    .push(SecCard::down(OTHER.number.into()));
            }
            let mut sim = Sim::new(&mut game, &registry, &[]);
            sim.used = 1;
            let mut probe = ProbeRun::new(0, 0);
            probe.effect_stop = false;
            sim.probe = Some(probe);
            sim.apply_sequence(
                vec![
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 1,
                    },
                    crate::OpData::ForceAttack {
                        attacker: 1,
                        end_of_turn: false,
                        suspend: true,
                        digimon_only: false,
                    },
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 9,
                    },
                ],
                None,
                0,
                0,
            )
            .unwrap();
            let pause = sim.settle().unwrap_err();
            assert_eq!(pause.0.prompt.label.as_ref().unwrap().en, PROBE_UNKNOWN.en);
            assert_eq!(
                sim.game.memory, 10,
                "the whole completed batch survives before attack disclosure"
            );
            assert!(sim.game.players[0].battle[0].suspended);
            assert!(sim.events.iter().any(|event| matches!(
                event,
                ClientEvent::SuspendChanged {
                    suspended: true,
                    ..
                }
            )));
            assert!(
                sim.events
                    .iter()
                    .all(|event| !matches!(event, ClientEvent::SecurityChecked { .. }))
            );
            assert!(sim.apply_frames.is_empty());
        }
    }
}
