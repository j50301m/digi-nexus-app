//! Timed modifiers retain provenance and expire even while immunity suppresses them.

use super::*;

/// One temporary modifier on an [`Instance`] (§15-12) — a DP change OR a granted
/// keyword (e.g. "+3000 DP" / "gains `<Blocker>` until end of turn"). Added by an
/// effect via [`Op::ModifyDp`] / [`Op::GrantKeyword`], removed on expiry.
///
/// §15-15-5 (Q6274/Q6275/Q6276): a buff applied by an effect its holder is unaffected by still
/// LANDS — it is simply DORMANT, contributing nothing to `collect_modifiers` until the immunity
/// lapses, at which point it starts applying immediately. Both directions are live facts, not
/// apply-time ones (Q6275: immunity gained AFTER the buff landed silences it too), which is why
/// the buff carries [`EffectProvenance`] rather than a "dormant" flag: the question is re-asked
/// at every read.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Buff {
    pub(crate) keyword_id: u64,
    pub kind: BuffKind,
    pub duration: Duration,
    /// The effect behind this buff, or `None` for a RULE-produced one. `None` also covers a save
    /// written before this field existed, and both fail OPEN for the same reason: with no effect
    /// to attribute, "your opponent's effects don't affect this" has nothing to bar. Fail-closed
    /// would wrongly silence every rule buff sitting on an immune card.
    ///
    #[serde(default)]
    by_effect: Option<EffectProvenance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(in crate::internals) origin: Option<FieldEffectOrigin>,
}

impl Buff {
    /// A buff the RULES produced — no effect behind it, so §15-15-5 never gates it (a keyword's
    /// engine-fixed bookkeeping, a test fixture standing in for "this is simply on the board").
    #[cfg(test)]
    pub fn rule(kind: BuffKind, duration: Duration) -> Self {
        Self {
            keyword_id: 0,
            kind,
            duration,
            by_effect: None,
            origin: None,
        }
    }

    /// A buff a resolving EFFECT applied. `by` is `None` only when no effect was resolving at all
    /// (a rule-driven op application) — the gate then has nothing to bar, exactly as
    /// `Sim::immune_to_current_effect` returns `false` on a `None` source.
    fn from_resolving(kind: BuffKind, duration: Duration, by: Option<EffectProvenance>) -> Self {
        Self {
            keyword_id: 0,
            kind,
            duration,
            by_effect: by,
            origin: None,
        }
    }

    #[cfg(test)]
    pub fn from_effect(kind: BuffKind, duration: Duration, by: Option<EffectProvenance>) -> Self {
        Self::from_resolving(kind, duration, by)
    }

    pub(in crate::internals) fn active_on_turn(&self, turn: Pid, owner: Pid) -> bool {
        match self.kind {
            BuffKind::ImmuneDuring { turn: scope, .. } => {
                crate::state::turn_scope_active(turn, owner, scope)
            }
            _ => true,
        }
    }

    pub(crate) fn has_keyword_identity(&self) -> bool {
        matches!(self.kind, BuffKind::Keyword(_) | BuffKind::AllianceExtra(_))
    }

    /// The effect behind this buff, for the §15-15-5 gate. `None` ⇒ never dormant.
    pub(crate) fn effect_provenance(&self) -> Option<EffectProvenance> {
        self.by_effect
    }

    pub(in crate::internals) fn unsuspend_marker_due(&self, turn_count: u32) -> bool {
        matches!(
            self.kind,
            BuffKind::SkipUnsuspend | BuffKind::SkipUnsuspendIfDpAtMost(_)
        ) && match self.duration {
            Duration::UntilEndOfTurnCount(turn) => turn <= turn_count,
            _ => true,
        }
    }
}

/// A modifier prepared by the buff executor, ready for live installation.
pub(in crate::internals) struct PreparedBuff(Buff);

impl PreparedBuff {
    pub(in crate::internals) fn into_buff(self) -> Buff {
        self.0
    }
}

pub(in crate::internals) struct PreparedSecurityBuff(SecurityBuff);

impl PreparedSecurityBuff {
    pub(in crate::internals) fn into_buff(self) -> SecurityBuff {
        self.0
    }
}

/// A keyword grant prepared with the resolving effect's provenance and duration.
#[derive(Clone)]
pub(super) struct KeywordGrant(Buff);

impl<'a> Sim<'a> {
    pub(super) fn apply_then_grant(&mut self, iid: Iid, grant: Option<KeywordGrant>) {
        let Some(KeywordGrant(buff)) = grant else {
            return;
        };
        let BuffKind::Keyword(keyword) = buff.kind else {
            return;
        };
        if self.find_instance(iid).is_some() {
            self.install_keyword_buff(iid, buff);
            self.events.push(ClientEvent::KeywordChanged {
                card: self.card_ref(iid),
                keyword,
            });
        }
    }

    pub(super) fn record_field_origin(
        &mut self,
        key: &str,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) {
        if let Some(src) = source {
            self.game
                .field_effect_origins
                .insert(key.into(), src.field_origin(self.registry, controller));
        } else {
            self.game.field_effect_origins.remove(key);
        }
    }

    pub(super) fn install_prepared_keyword(&mut self, iid: Iid, KeywordGrant(buff): KeywordGrant) {
        self.install_keyword_buff(iid, buff);
    }

    fn install_keyword_buff(&mut self, iid: Iid, mut buff: Buff) {
        if !matches!(buff.kind, BuffKind::Keyword(_)) {
            return;
        }
        if let Some((player, index)) = self.find_instance(iid) {
            buff.keyword_id = self.game.allocate_grant_id();
            self.game
                .field_state_mut(player, FieldZone::Battle, index)
                .buffs
                .push(PreparedBuff(buff));
        }
    }

    /// A grant over `requested` targets did what it says only when it landed on every one of
    /// them; a grant over no targets did nothing. The report carries how many it landed on.
    pub(super) fn grant_complete(&mut self, requested: usize, landed: usize) -> OpReport {
        if requested == 0 {
            self.refuse(None, FailReason::Gone);
        }
        OpReport::counted(
            CountSubject::Targets,
            landed,
            requested > 0 && landed == requested,
        )
    }

    pub(super) fn skip_unsuspends_together(
        &mut self,
        targets: &[Iid],
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let mut reports = vec![OpReport::Failed; targets.len()];
        let mut ready = Vec::new();
        for (position, &iid) in targets.iter().enumerate() {
            if targets[..position].contains(&iid) {
                continue;
            }
            match self.checkpoint(
                &Op::SkipNextUnsuspend { iid },
                source,
                controller,
                generation,
            )? {
                Checked::DidNotRun(report) => reports[position] = report,
                _ => ready.push((position, iid)),
            }
        }
        self.atomic_step(|sim| {
            for (position, iid) in ready {
                reports[position] =
                    OpReport::taken_if(sim.op_skip_next_unsuspend(iid, source, controller)?);
            }
            Ok(reports)
        })
    }

    pub(super) fn op_skip_next_unsuspend(
        &mut self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<bool, NeedDecision> {
        let Some((p, ix)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        };
        {
            // A marker created inside an already-started phase names the owner's next phase.
            let duration = self.resolve_duration(Duration::UntilEndOfYourNextTurn, p);
            let buff = self.read_op_query(|reader| {
                reader.effect_buff(BuffKind::SkipUnsuspend, duration, source, controller)
            })?;
            self.game
                .field_state_mut(p, FieldZone::Battle, ix)
                .buffs
                .push(PreparedBuff(buff));
        }
        Ok(true)
    }

    /// Q2242: the named phase covers later field arrivals, retaining its source immunity.
    pub(super) fn op_set_next_unsuspend_phase_lock(
        &mut self,
        player: Pid,
        digimon_only: bool,
        max_dp: Option<i32>,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<bool, NeedDecision> {
        if player >= 2 {
            return Ok(false);
        }
        let Duration::UntilEndOfTurnCount(phase_turn) =
            self.resolve_duration(Duration::UntilEndOfYourNextTurn, player)
        else {
            return Ok(false);
        };
        let provenance = self.read_op_query(|reader| {
            source.map(|src| src.provenance(controller, reader.board, reader.registry))
        })?;
        self.game
            .next_unsuspend_phase_locks
            .push(NextUnsuspendPhaseLock {
                digimon_only,
                origin: source.map(|src| src.field_origin(self.registry, controller)),
                player,
                provenance,
                phase_turn: Some(phase_turn),
                max_dp,
            });
        Ok(true)
    }

    /// The BT13-060 all-field restriction persists after the source leaves and is aged with auras.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn op_add_timed_field_restriction(
        &mut self,
        aura_controller: Pid,
        restriction: Restriction,
        side: AuraSide,
        recipient: FieldRecipient,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        effect_controller: Pid,
    ) -> Result<bool, NeedDecision> {
        if aura_controller >= 2 {
            return Ok(false);
        }
        let provenance = self.read_op_query(|reader| {
            source.map(|src| src.provenance(effect_controller, reader.board, reader.registry))
        })?;
        self.game
            .timed_field_restrictions
            .push(TimedFieldRestriction {
                origin: source.map(|src| src.field_origin(self.registry, effect_controller)),
                controller: aura_controller,
                restriction,
                side,
                recipient,
                provenance,
                until: self.resolve_duration(duration, aura_controller),
            });
        Ok(true)
    }

    /// The [`Op::SkipNextUnsuspendIfDpAtMost`] arm of [`Sim::apply_op`].
    pub(super) fn op_skip_next_unsuspend_if_dp_at_most(
        &mut self,
        iid: Iid,
        max_dp: i32,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<bool, NeedDecision> {
        let Some((p, ix)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        };
        {
            let duration = self.resolve_duration(Duration::UntilEndOfYourNextTurn, p);
            let buff = self.read_op_query(|reader| {
                reader.effect_buff(
                    BuffKind::SkipUnsuspendIfDpAtMost(max_dp),
                    duration,
                    source,
                    controller,
                )
            })?;
            self.game
                .field_state_mut(p, FieldZone::Battle, ix)
                .buffs
                .push(PreparedBuff(buff));
        }
        Ok(true)
    }

    /// Store a timed DP modifier; report whether it affects the target now.
    pub(super) fn op_modify_dp(
        &mut self,
        iid: Iid,
        delta: i32,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        unannounced: &super::checkpoint::Announcements,
    ) -> Result<bool, NeedDecision> {
        let Some(change) = self.prepare_dp_change(iid, delta, duration, source, controller)? else {
            return Ok(false);
        };
        self.store_dp_change(iid, change);
        if unannounced.suppresses(iid) {
            return Ok(false);
        }
        self.publish_dp_change(iid)?;
        Ok(true)
    }

    pub(super) fn modify_dp_together(
        &mut self,
        targets: &[Iid],
        delta: i32,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let mut reports = vec![OpReport::Failed; targets.len()];
        let mut ready = Vec::new();
        for (position, &iid) in targets.iter().enumerate() {
            if targets[..position].contains(&iid) {
                continue;
            }
            let op = Op::ModifyDp {
                iid,
                delta,
                duration,
            };
            let announce = match self.checkpoint(&op, source, controller, generation)? {
                Checked::DidNotRun(report) => {
                    reports[position] = report;
                    continue;
                }
                Checked::RunUnannounced(_) => false,
                _ => true,
            };
            if let Some(change) =
                self.prepare_dp_change(iid, delta, duration, source, controller)?
            {
                ready.push((position, iid, change, announce));
            }
        }
        self.atomic_step(|sim| {
            let mut announced = Vec::new();
            for (position, iid, change, announce) in ready {
                sim.store_dp_change(iid, change);
                reports[position] = OpReport::taken_if(announce);
                if announce {
                    announced.push(iid);
                }
            }
            for iid in announced {
                sim.publish_dp_change(iid)?;
            }
            Ok(reports)
        })
    }

    fn prepare_dp_change(
        &mut self,
        iid: Iid,
        delta: i32,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<Option<(Buff, Option<DpAttribution>)>, NeedDecision> {
        // §2-5-3: modifiers cannot give DP to a card without it.
        if !self.read_op_query(|reader| reader.has_dp(iid))? {
            self.refuse(Some(iid), FailReason::NotEligible);
            return Ok(None);
        }
        if self.find_instance(iid).is_none() {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(None);
        }
        let duration = self.resolve_duration(duration, controller);
        let by = self.read_op_query(|reader| {
            source.map(|src| src.provenance(controller, reader.board, reader.registry))
        })?;
        let attribution = source.map(|src| DpAttribution {
            granted: src.granted,
            effect_ref: src.effect_ref(self.registry),
            iid,
            source: src.card.to_string(),
            invoked_from: src.invoked_from.map(str::to_owned),
            source_owner: if src.granted {
                src.granter.unwrap_or(controller)
            } else {
                controller
            },
            delta,
            expires: duration,
            when: src.when,
            inherited: src.inherited,
            link: src.link,
            by_effect: by,
        });
        Ok(Some((
            Buff {
                origin: source.map(|src| src.field_origin(self.registry, controller)),
                ..Buff::from_resolving(BuffKind::Dp(delta), duration, by)
            },
            attribution,
        )))
    }

    fn store_dp_change(&mut self, iid: Iid, (buff, attribution): (Buff, Option<DpAttribution>)) {
        if let Some((owner, index)) = self.find_instance(iid) {
            self.game
                .field_state_mut(owner, FieldZone::Battle, index)
                .buffs
                .push(PreparedBuff(buff));
            if let Some(attribution) = attribution {
                self.game.dp_attribution.push(attribution);
            }
        }
    }

    fn publish_dp_change(&mut self, iid: Iid) -> Result<(), NeedDecision> {
        let card = self.card_ref(iid);
        let to = self.read_op_query(|reader| reader.dp(iid))?;
        self.events.push(ClientEvent::DpChanged { card, to });
        Ok(())
    }

    /// The [`Op::ModifyPlayCost`] arm of [`Sim::apply_op`].
    pub(super) fn op_modify_play_cost(
        &mut self,
        iid: Iid,
        delta: i32,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<bool, NeedDecision> {
        // N2 (BT16-060): the PRODUCER mirror of `Op::ModifyDp` — push a timed
        // `BuffKind::PlayCost(delta)` on the target so `effective_play_cost` (Q2647 floor)
        // observes the new cost. §15-15-5: a timed modifier, so it lands dormant on an
        // immune target and applies when the immunity lapses (parallel to `Op::ModifyDp`).
        // Q2648 (battle-area only) is intrinsic: a buff can only ride a field instance. No
        // DP gate (every Digimon has a printed play cost, and the §17 0-DP recheck is a DP
        // concern only). No-op for an unknown / non-field iid.
        let Some((p, ix)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        };
        {
            // "your/opponent's next turn" durations resolve against the EFFECT CONTROLLER,
            // like `Op::ModifyDp`.
            let duration = self.resolve_duration(duration, controller);
            let buff = self.read_op_query(|reader| {
                reader.effect_buff(BuffKind::PlayCost(delta), duration, source, controller)
            })?;
            self.game
                .field_state_mut(p, FieldZone::Battle, ix)
                .buffs
                .push(PreparedBuff(buff));
        }
        Ok(true)
    }

    /// The [`Op::GrantKeyword`] arm of [`Sim::apply_op`]. `unannounced` = the targets the player is
    /// not told about, settled at the checkpoint.
    pub(super) fn op_grant_keyword(
        &mut self,
        targets: Vec<Iid>,
        keyword: Kw,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        unannounced: &super::checkpoint::Announcements,
    ) -> Result<OpReport, NeedDecision> {
        let requested = targets.len();
        let mut landed = 0usize;
        for iid in targets {
            // §15-15-5 (Q6274): the grant LANDS on every target — "it won't be affected by
            // it, but it can be given an effect" — and starts applying when the immunity
            // lapses (Q6276). Dormancy is decided at every read, not here.
            if self.find_instance(iid).is_some() {
                landed += 1;
                // A3 §15-12: "your/opponent's next turn" is relative to the EFFECT
                // CONTROLLER, not the granted instance's owner (see ModifyDp above).
                let duration = self.resolve_duration(duration, controller);
                let buff = self.read_op_query(|reader| {
                    reader.effect_buff(BuffKind::Keyword(keyword), duration, source, controller)
                })?;
                self.install_keyword_buff(iid, buff);
                // Display fact: this target actually gained the keyword. A DORMANT grant
                // announces nothing, because §15-15-5 says the card "isn't considered to
                // HAVE that effect" (Q6274) — so the log can't claim a keyword
                // `has_keyword` would deny.
                if !unannounced.suppresses(iid) {
                    self.events.push(ClientEvent::KeywordChanged {
                        card: self.card_ref(iid),
                        keyword,
                    });
                }
            } else {
                self.refuse(Some(iid), FailReason::Gone);
            }
        }
        Ok(self.grant_complete(requested, landed))
    }

    /// The [`Op::AddColor`] arm of [`Sim::apply_op`].
    pub(super) fn op_add_color(
        &mut self,
        targets: Vec<Iid>,
        colors: Vec<Color>,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<OpReport, NeedDecision> {
        let requested = targets.len();
        let mut landed = 0usize;
        for iid in targets {
            if let Some((p, ix)) = self.find_instance(iid) {
                landed += 1;
                // §15-15-5 parallel to `Op::GrantKeyword`: a timed colour grant lands
                // dormant on an immune target rather than being dropped.
                // "your/opponent's next turn" duration resolves against the EFFECT
                // CONTROLLER (like `Op::GrantKeyword`).
                let duration = self.resolve_duration(duration, controller);
                for c in &colors {
                    let buff = self.read_op_query(|reader| {
                        reader.effect_buff(BuffKind::AddColor(*c), duration, source, controller)
                    })?;
                    self.game
                        .field_state_mut(p, FieldZone::Battle, ix)
                        .buffs
                        .push(PreparedBuff(buff));
                }
            } else {
                self.refuse(Some(iid), FailReason::Gone);
            }
        }
        Ok(self.grant_complete(requested, landed))
    }

    /// The [`Op::ModifySecurityDp`] arm of [`Sim::apply_op`].
    pub(super) fn op_modify_security_dp(
        &mut self,
        player: Pid,
        delta: i32,
        duration: Duration,
        controller: Pid,
        source: Option<EffectSource<'_>>,
    ) {
        if player < 2 {
            // A3: resolve a "next turn" duration relative to the effect controller.
            let duration = self.resolve_duration(duration, controller);
            self.game.install_security_buff(
                player,
                PreparedSecurityBuff(SecurityBuff {
                    origin: source.map(|src| src.field_origin(self.registry, controller)),
                    delta,
                    duration,
                    controller,
                }),
            );
            // Display fact: a public security-DP modifier with no field instance.
            self.events
                .push(ClientEvent::SecurityDpModified { player, delta });
        }
    }

    pub(super) fn restrict_together(
        &mut self,
        targets: &[Iid],
        restriction: Restriction,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<Vec<OpReport>, NeedDecision> {
        let mut reports = vec![OpReport::Failed; targets.len()];
        let mut ready = Vec::new();
        let buff = self.restriction_buff(restriction, duration, source, controller)?;
        for (position, &iid) in targets.iter().enumerate() {
            if targets[..position].contains(&iid) {
                continue;
            }
            let Some((owner, index)) = self.find_instance(iid) else {
                self.refuse(Some(iid), FailReason::Gone);
                continue;
            };
            let op = Op::Restrict {
                iid,
                restriction,
                duration,
            };
            let announce = match self.checkpoint(&op, source, controller, generation)? {
                Checked::DidNotRun(report) => {
                    reports[position] = report;
                    continue;
                }
                Checked::RunUnannounced(_) => false,
                _ => true,
            };
            ready.push((position, iid, owner, index, announce));
        }
        self.atomic_step(|sim| {
            for &(position, _, owner, index, _) in &ready {
                sim.game
                    .field_state_mut(owner, FieldZone::Battle, index)
                    .buffs
                    .push(PreparedBuff(buff.clone()));
                reports[position] = OpReport::Took;
            }
            for (_, iid, _, _, announce) in ready {
                if announce {
                    sim.events.push(ClientEvent::Restricted {
                        card: sim.card_ref(iid),
                        restriction,
                    });
                }
            }
            Ok(reports)
        })
    }

    /// The [`Op::Restrict`] arm of [`Sim::apply_op`]. `unannounced` = the targets the player is not
    /// told about, settled at the checkpoint.
    pub(super) fn op_restrict(
        &mut self,
        iid: Iid,
        restriction: Restriction,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        unannounced: &super::checkpoint::Announcements,
    ) -> Result<bool, NeedDecision> {
        let Some((owner, index)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        };
        let buff = self.restriction_buff(restriction, duration, source, controller)?;
        self.game
            .field_state_mut(owner, FieldZone::Battle, index)
            .buffs
            .push(PreparedBuff(buff));
        if !unannounced.suppresses(iid) {
            self.events.push(ClientEvent::Restricted {
                card: self.card_ref(iid),
                restriction,
            });
        }
        Ok(true)
    }

    fn restriction_buff(
        &mut self,
        restriction: Restriction,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<Buff, NeedDecision> {
        // §15-15-5: immunity leaves a timed restriction dormant until that immunity ends.
        let duration = self.resolve_duration(duration, controller);
        self.read_op_query(|reader| {
            reader.effect_buff(
                BuffKind::Restrict(restriction),
                duration,
                source,
                controller,
            )
        })
    }

    /// The [`Op::AllowAttackUnsuspended`] arm of [`Sim::apply_op`].
    pub(super) fn op_allow_attack_unsuspended(
        &mut self,
        iid: Iid,
        scope: AttackUnsuspendedScope,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<bool, NeedDecision> {
        let Some((p, ix)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        };
        {
            // A3: "your/opponent's next turn" resolves against the EFFECT CONTROLLER,
            // like `Op::ModifyDp`/`Op::GrantKeyword`/`Op::Restrict`.
            let duration = self.resolve_duration(duration, controller);
            let kind = match scope {
                AttackUnsuspendedScope::Any => BuffKind::AttackUnsuspended,
                AttackUnsuspendedScope::LevelAtMost(level) => {
                    BuffKind::AttackUnsuspendedLevelAtMost(level)
                }
                AttackUnsuspendedScope::NoDigivolutionCards => {
                    BuffKind::AttackUnsuspendedNoDigivolutionCards
                }
            };
            let buff = self
                .read_op_query(|reader| reader.effect_buff(kind, duration, source, controller))?;
            self.game
                .field_state_mut(p, FieldZone::Battle, ix)
                .buffs
                .push(PreparedBuff(buff));
        }
        Ok(true)
    }

    /// The [`Op::GrantImmunity`] arm of [`Sim::apply_op`].
    pub(super) fn op_grant_immunity(
        &mut self,
        targets: Vec<Iid>,
        immunity: Immunity,
        duration: Duration,
        turn: TurnScope,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<OpReport, NeedDecision> {
        let requested = targets.len();
        let duration = self.resolve_duration(duration, controller);
        let mut prepared = Vec::new();
        for iid in targets {
            if self.find_instance(iid).is_none() {
                self.refuse(Some(iid), FailReason::Gone);
                continue;
            }
            let before = self.read_op_query(|reader| reader.dp(iid))?;
            let buff = self.read_op_query(|reader| {
                let kind = match turn {
                    TurnScope::Always | TurnScope::Unmarked => BuffKind::Immune(immunity),
                    _ => BuffKind::ImmuneDuring { immunity, turn },
                };
                reader.effect_buff(kind, duration, source, controller)
            })?;
            prepared.push((iid, before, buff));
        }
        let landed = prepared.len();
        let mut changed = Vec::new();
        for (iid, before, buff) in prepared {
            if let Some((player, index)) = self.find_instance(iid) {
                self.game
                    .field_state_mut(player, FieldZone::Battle, index)
                    .buffs
                    .push(PreparedBuff(buff));
                changed.push((iid, before));
            }
        }
        for (iid, before) in changed {
            let to = self.read_op_query(|reader| reader.dp(iid))?;
            if to != before {
                self.events.push(ClientEvent::DpChanged {
                    card: self.card_ref(iid),
                    to,
                });
            }
        }
        Ok(self.grant_complete(requested, landed))
    }

    /// The [`Op::GrantSuppressCheckedOptionSecurity`] arm of [`Sim::apply_op`].
    pub(super) fn op_grant_suppress_checked_option_security(
        &mut self,
        targets: Vec<Iid>,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<OpReport, NeedDecision> {
        let requested = targets.len();
        let mut landed = 0usize;
        for iid in targets {
            // §15-15-5: a timed grant that surfaces as a `Modifier`, so it lands dormant
            // on an immune target, like other grants.
            if let Some((p, ix)) = self.find_instance(iid) {
                landed += 1;
                let duration = self.resolve_duration(duration, controller);
                let buff = self.read_op_query(|reader| {
                    reader.effect_buff(
                        BuffKind::SuppressCheckedOptionSecurity,
                        duration,
                        source,
                        controller,
                    )
                })?;
                self.game
                    .field_state_mut(p, FieldZone::Battle, ix)
                    .buffs
                    .push(PreparedBuff(buff));
            } else {
                self.refuse(Some(iid), FailReason::Gone);
            }
        }
        Ok(self.grant_complete(requested, landed))
    }

    /// The [`Op::SetBaseDp`] arm of [`Sim::apply_op`].
    pub(super) fn op_set_base_dp(
        &mut self,
        iid: Iid,
        value: i32,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        unannounced: &super::checkpoint::Announcements,
    ) -> Result<bool, NeedDecision> {
        // §15-12-2: original DP is information, not a negative DP modifier.
        let Some((p, ix)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        };
        if !self.read_op_query(|reader| reader.has_dp(iid))? {
            // §2-5-3: not a card that has DP.
            self.refuse(Some(iid), FailReason::NotEligible);
            return Ok(false);
        }
        {
            // "your/opponent's next turn" durations resolve against the EFFECT CONTROLLER,
            // like `Op::ModifyDp`.
            let duration = self.resolve_duration(duration, controller);
            let buff = self.read_op_query(|reader| {
                reader.effect_buff(BuffKind::SetBaseDp(value), duration, source, controller)
            })?;
            self.game
                .field_state_mut(p, FieldZone::Battle, ix)
                .buffs
                .push(PreparedBuff(buff));
            if unannounced.suppresses(iid) {
                return Ok(false);
            }
            let card = self.card_ref(iid);
            let to = self.read_op_query(|reader| reader.dp(iid))?;
            self.events.push(ClientEvent::DpChanged { card, to });
        }
        Ok(true)
    }

    /// The [`Op::TreatTamerAsDigimon`] arm of [`Sim::apply_op`]. `unannounced` = the targets the
    /// player is not told about, settled at the checkpoint.
    pub(super) fn op_treat_tamer_as_digimon(
        &mut self,
        iid: Iid,
        dp: i32,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        unannounced: &super::checkpoint::Announcements,
    ) -> Result<bool, NeedDecision> {
        // N4 (BT12-092 Marcus): the Tamer `iid` becomes a `dp`-DP Digimon that
        // can't digivolve, for the turn. Gate to a TAMER top (a real Digimon never needs the
        // marker; the marker must not leak a base DP onto a printed-DP top via
        // `effective_dp_from`). §15-15-5: a timed treat-as lands dormant on an immune
        // target (defensive — every real user self-targets). Pushes the treat-as marker +
        // the `Restriction::Digivolve` rider as two buffs aged — and gated — together.
        let Some((p, ix)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        };
        let is_tamer = crate::FieldCard::in_battle(self.game, self.registry, iid)
            .is_some_and(|c| c.is_tamer());
        if !is_tamer {
            self.refuse(Some(iid), FailReason::NotEligible);
            return Ok(false);
        }
        {
            {
                let duration = self.resolve_duration(duration, controller);
                let treat = self.read_op_query(|reader| {
                    reader.effect_buff(
                        BuffKind::TreatTamerAsDigimon { dp },
                        duration,
                        source,
                        controller,
                    )
                })?;
                let rider = self.read_op_query(|reader| {
                    reader.effect_buff(
                        BuffKind::Restrict(Restriction::Digivolve),
                        duration,
                        source,
                        controller,
                    )
                })?;
                self.game
                    .field_state_mut(p, FieldZone::Battle, ix)
                    .buffs
                    .push(PreparedBuff(treat));
                self.game
                    .field_state_mut(p, FieldZone::Battle, ix)
                    .buffs
                    .push(PreparedBuff(rider));
                // Display fact: the Tamer now has DP (it became a Digimon). A dormant
                // treat-as changes nothing yet, so it announces nothing.
                if !unannounced.suppresses(iid) {
                    let to = self.read_op_query(|reader| reader.dp(iid))?;
                    self.events.push(ClientEvent::DpChanged {
                        card: self.card_ref(iid),
                        to,
                    });
                }
            }
        }
        Ok(true)
    }

    /// The [`Op::OverrideCardInfo`] arm of [`Sim::apply_op`].
    #[allow(clippy::too_many_arguments)]
    pub(super) fn op_override_card_info(
        &mut self,
        targets: Vec<Iid>,
        name: Option<String>,
        colors: Vec<Color>,
        base_dp: Option<i32>,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        unannounced: &super::checkpoint::Announcements,
    ) -> Result<OpReport, NeedDecision> {
        // §15-12-2 / §15-15-5-2: timed information changes survive temporary immunity.
        let duration = self.resolve_duration(duration, controller);
        let requested = targets.len();
        let mut landed = 0usize;
        for iid in targets {
            let Some((p, ix)) = self.find_instance(iid) else {
                self.refuse(Some(iid), FailReason::Gone);
                continue;
            };
            // Q2084: changing information cannot give DP to a DP-less card.
            let has_dp = self.read_op_query(|reader| reader.has_dp(iid))?;
            let base_dp = base_dp.filter(|_| has_dp);
            let buff = self.read_op_query(|reader| {
                reader.effect_buff(
                    BuffKind::OverrideCardInfo {
                        name: name.clone(),
                        colors: colors.clone(),
                        base_dp,
                    },
                    duration,
                    source,
                    controller,
                )
            })?;
            self.game
                .field_state_mut(p, FieldZone::Battle, ix)
                .buffs
                .push(PreparedBuff(buff));
            if unannounced.suppresses(iid) {
                continue;
            }
            landed += 1;
            // One event carries every changed property; a DP-less card reports no DP.
            let dp =
                self.read_op_query(|reader| base_dp.is_some().then(|| reader.effective_dp(iid)))?;
            self.events.push(ClientEvent::CardInfoChanged {
                card: self.card_ref(iid),
                name: name.clone(),
                colors: colors.clone(),
                dp,
            });
        }
        Ok(self.grant_complete(requested, landed))
    }

    /// Shared installation for the timed-aura operations in [`Sim::apply_op`].
    #[allow(clippy::too_many_arguments)]
    pub(super) fn op_add_timed_aura(
        &mut self,
        controller: Pid,
        dp: i32,
        play_cost: i32,
        digimon_only: bool,
        suspended: Option<bool>,
        recipient: Option<AuraRecipient>,
        keyword: Option<Kw>,
        requires_keyword: Option<Kw>,
        attack_unsuspended_scope: Option<AttackUnsuspendedScope>,
        restriction: Option<Restriction>,
        immunity: Option<Immunity>,
        max_play_cost: Option<i32>,
        max_digivolution_cards: Option<usize>,
        min_level: Option<u8>,
        max_level: Option<u8>,
        required_trait: Option<String>,
        effect: Option<(CardId, usize)>,
        side: AuraSide,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        effect_controller: Pid,
    ) -> Result<(), NeedDecision> {
        // M13 (BT4-098) + M8 (BT5-103) + M12 (BT10-016) + (BT25-028): push a
        // sourceless timed aura — resolve the "next turn" duration against `controller`
        // at apply time (like `Op::GrantKeyword`), then store it; the single
        // `collect_modifiers` lands the DP/keyword/attack-unsuspended/restriction on
        // every gated Digimon of the aura's `side` (`AuraSide::Opponent` = the
        // controller's opponent's board, Q5293), incl. later-entering ones (Q6294), and
        // re-reads the `max_digivolution_cards` gate live (Q6295), while it lives.
        // No-op OOB.
        if controller < 2 {
            let until = self.resolve_duration(duration, controller);
            // (§15-15-5): record who applied the aura, exactly as `effect_buff` does for
            // a per-instance buff — the RESOLVING effect's controller (`effect_controller`, which
            // for a granted box is the recipient, the §15-15-2 authority), not the aura's own
            // `controller` field. The read-time dormancy gate re-asks the §15-1-3 question from
            // this on every fold; a `None` source (no effect resolving) fails open.
            let provenance = self.read_op_query(|reader| {
                source.map(|src| src.provenance(effect_controller, reader.board, reader.registry))
            })?;
            let id = self.game.allocate_grant_id();
            self.game.timed_auras.push(TimedAura {
                display_origin: source
                    .map(|src| src.field_origin(self.registry, effect_controller)),
                recipient,
                suspended,
                id,
                controller,
                dp,
                play_cost,
                digimon_only,
                keyword,
                requires_keyword,
                attack_unsuspended_scope,
                restriction,
                immunity,
                max_play_cost,
                max_digivolution_cards,
                min_level,
                max_level,
                required_trait,
                effect,
                side,
                provenance,
                until,
                dp_source: source.map(|src| src.dp_reduction(self.registry, effect_controller, dp)),
            });
        }
        Ok(())
    }

    /// The [`Op::GrantXrosWildcard`] arm of [`Sim::apply_op`].
    pub(super) fn op_grant_xros_wildcard(
        &mut self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<bool, NeedDecision> {
        // M9b (BT10-111): one-turn DigiXros-wildcard permission on `iid`.
        let Some((p, ix)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(false);
        };
        {
            let buff = self.read_op_query(|reader| {
                reader.effect_buff(
                    BuffKind::XrosWildcard,
                    Duration::ThisTurn,
                    source,
                    controller,
                )
            })?;
            self.game
                .field_state_mut(p, FieldZone::Battle, ix)
                .buffs
                .push(PreparedBuff(buff));
        }
        Ok(true)
    }

    /// The [`Op::GrantAllianceExtra`] arm of [`Sim::apply_op`].
    pub(super) fn op_grant_alliance_extra(
        &mut self,
        targets: Vec<Iid>,
        count: u8,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Result<OpReport, NeedDecision> {
        // Duration resolves against the granter; each additional copy uses the normal keyword fold.
        let duration = self.resolve_duration(duration, controller);
        let requested = targets.len();
        let mut landed = 0usize;
        for iid in targets {
            if let Some((p, ix)) = self.find_instance(iid) {
                landed += 1;
                let mut buff = self.read_op_query(|reader| {
                    reader.effect_buff(BuffKind::AllianceExtra(count), duration, source, controller)
                })?;
                buff.keyword_id = self.game.allocate_grant_id();
                self.game
                    .field_state_mut(p, FieldZone::Battle, ix)
                    .buffs
                    .push(PreparedBuff(buff));
            } else {
                self.refuse(Some(iid), FailReason::Gone);
            }
        }
        Ok(self.grant_complete(requested, landed))
    }
}

impl Reader<'_> {
    /// The ONE way an op applies a [`Buff`] — every buff push in this file goes through here, so
    /// none can land without the §15-15-5 provenance the read-time dormancy gate needs. What is
    /// recorded is exactly what `immune_to_current_effect` would be asked (the effect's
    /// `controller` and its source card's type), and only that: the ANSWER must not be frozen at
    /// apply time, because Q6275 makes immunity acquired later silence a buff that already landed.
    /// A `None` source = no effect was resolving, so there is nothing for §15-15-5 to bar.
    pub(super) fn prepare_keyword_grant(
        &self,
        grant: Option<(Kw, Duration)>,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Option<KeywordGrant> {
        grant.map(|(keyword, duration)| {
            KeywordGrant(self.effect_buff(
                BuffKind::Keyword(keyword),
                self.resolve_duration(duration, controller),
                source,
                controller,
            ))
        })
    }

    pub(super) fn prepare_alliance_dp(
        &self,
        attacker: Iid,
        delta: i32,
        attack_id: u64,
        controller: Pid,
    ) -> PreparedBuff {
        let card = self.card_ref(attacker).card.unwrap_or_default();
        let source = Some(EffectSource::effect(&card, BoxIdx::Keyword).on_instance(Some(attacker)));
        PreparedBuff(self.effect_buff(
            BuffKind::Dp(delta),
            Duration::UntilEndOfAttack(attack_id),
            source,
            controller,
        ))
    }

    fn effect_buff(
        &self,
        kind: BuffKind,
        duration: Duration,
        source: Option<EffectSource<'_>>,
        controller: Pid,
    ) -> Buff {
        Buff {
            origin: source.map(|src| src.field_origin(self.registry, controller)),
            ..Buff::from_resolving(
                kind,
                duration,
                source.map(|src| src.provenance(controller, self.board, self.registry)),
            )
        }
    }
}

impl crate::internals::loop_references::LoopReferences for Buff {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            keyword_id,
            kind: _,
            duration,
            by_effect,
            origin,
        } = self;
        // Display history must not establish a gameplay reference or distinguish a cycle.
        *origin = None;
        *keyword_id = mapper.grant(*keyword_id)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(duration, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(by_effect, mapper)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::sim::ops::events_of;
    use crate::sim::under_cards::bare_inst;
    use crate::*;

    static DP11K: CardDef = CardDef {
        number: "T-DP11K",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        ..CardDef::EMPTY
    };

    #[test]
    fn dp_facts_after_identity_expiry_and_link_removal_preserve_absence() {
        let reg = crate::card_registry();
        // Mechanism fixture: a linked Tamer temporarily gains DP, then loses it.
        for operation in [
            crate::OpData::TrashLinks {
                iid: 1,
                amount: LinkTrashAmount::All,
                picked: false,
            },
            crate::OpData::TrashLinkAt { iid: 1, index: 0 },
            crate::OpData::PlaceLinkCardUnder {
                iid: 1,
                picked: false,
            },
        ] {
            let mut game = Game::new();
            let mut host = bare_inst(1, &["BT12-092"]);
            host.links.push("BT24-091".into());
            game.players[0].battle.push(host);
            let facts = events_of(
                &mut game,
                &reg,
                vec![crate::OpData::TreatTamerAsDigimon {
                    iid: 1,
                    dp: 3000,
                    duration: crate::DurationData::ThisTurn,
                }],
            );
            assert!(
                facts
                    .iter()
                    .any(|e| matches!(e, ClientEvent::DpChanged { to: Some(5000), .. }))
            );
            crate::sim::Sim::new(&mut game, &reg, &[]).clear_expiring_buffs(0);
            let mut restored: Game =
                serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
            assert_eq!(
                crate::state::Board::full(&restored, 0).dp(&reg, 1).raw(),
                None
            );
            let facts = events_of(&mut restored, &reg, vec![operation]);
            assert!(
                facts
                    .iter()
                    .any(|e| matches!(e, ClientEvent::DpChanged { to: None, .. })),
                "{facts:?}"
            );
        }
    }

    #[test]
    fn dp_fact_keeps_actual_zero_numeric() {
        let reg = Registry::new(vec![&DP11K]);
        let mut game = Game::new();
        game.players[0].battle.push(bare_inst(1, &["T-DP11K"]));
        let facts = events_of(
            &mut game,
            &reg,
            vec![crate::OpData::ModifyDp {
                iid: 1,
                delta: -11000,
                duration: crate::DurationData::ThisTurn,
            }],
        );
        assert!(
            facts
                .iter()
                .any(|e| matches!(e, ClientEvent::DpChanged { to: Some(0), .. }))
        );
    }

    // Q974: DP modifiers apply after the original-DP override.
    #[test]
    fn set_base_dp_overrides_then_delta_stacks() {
        let reg = Registry::new(vec![&DP11K]);
        let mut g = Game::new();
        g.players[0].battle.push(bare_inst(1, &["T-DP11K"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000, "printed base");
        let evs = events_of(
            &mut g,
            &reg,
            vec![crate::OpData::SetBaseDp {
                iid: 1,
                value: 3000,
                duration: crate::DurationData::ThisTurn,
            }],
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "base changed to 3000"
        );
        assert!(
            evs.iter().any(
                |e| matches!(e, ClientEvent::DpChanged { card, to: Some(3000) } if card.iid == Some(1))
            ),
            "DpChanged fact: {evs:?}"
        );
        // A -1000 delta stacks on the new base (3000), not the printed 11000.
        events_of(
            &mut g,
            &reg,
            vec![crate::OpData::ModifyDp {
                iid: 1,
                delta: -1000,
                duration: crate::DurationData::ThisTurn,
            }],
        );
        assert_eq!(crate::effective_dp(&g, &reg, 1), 2000, "3000 - 1000");
    }

    fn apply_dp_test_op(
        game: &mut Game,
        reg: &Registry,
        op: Op,
        controller: Pid,
    ) -> crate::OpReport {
        let mut sim = crate::sim::Sim::new(game, reg, &[]);
        sim.apply_op(
            op,
            Some(crate::sim::EffectSource::effect(
                "BT13-099",
                crate::sim::BoxIdx::Effect(0),
            )),
            controller,
            0,
        )
        .unwrap()
    }

    #[test]
    fn dp_immunity_preserves_both_application_orders_and_expiration() {
        let reg = Registry::new(vec![&DP11K, crate::cards::card("BT13-099").unwrap()]);
        for grant_first in [false, true] {
            for (reduction_end, immunity_end) in [(6, 5), (5, 6), (5, 5)] {
                let mut game = Game::new();
                game.turn_count = 4;
                game.players[0].battle.push(bare_inst(1, &["T-DP11K"]));
                game.players[1].battle.push(bare_inst(2, &["BT13-099"]));
                let grant = crate::OpData::GrantImmunity {
                    targets: vec![1],
                    immunity: Immunity::DpReduction,
                    duration: crate::DurationData::UntilEndOfTurnCount(immunity_end),
                };
                if grant_first {
                    apply_dp_test_op(&mut game, &reg, grant.clone(), 0);
                }
                let report = apply_dp_test_op(
                    &mut game,
                    &reg,
                    crate::OpData::ModifyDp {
                        iid: 1,
                        delta: -2000,
                        duration: crate::DurationData::UntilEndOfTurnCount(reduction_end),
                    },
                    1,
                );
                assert_eq!(
                    report,
                    if grant_first {
                        crate::OpReportData::Failed
                    } else {
                        crate::OpReportData::Took
                    }
                );
                if !grant_first {
                    assert_eq!(crate::effective_dp(&game, &reg, 1), 9000);
                    apply_dp_test_op(&mut game, &reg, grant, 0);
                }
                assert_eq!(crate::effective_dp(&game, &reg, 1), 11000);
                assert_eq!(game.dp_attribution.len(), 1);
                assert!(crate::state::live_dp_reductions(&game, &reg, 1).is_empty());
                assert_eq!(
                    apply_dp_test_op(&mut game, &reg, crate::OpData::Delete { iid: 2 }, 0),
                    crate::OpReportData::Deleted(2)
                );
                assert!(game.players[1].battle.is_empty());
                let mut game: Game =
                    serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
                crate::sim::Sim::new(&mut game, &reg, &[]).clear_expiring_buffs(5);
                let active = reduction_end == 6 && immunity_end == 5;
                assert_eq!(
                    crate::effective_dp(&game, &reg, 1),
                    if active { 9000 } else { 11000 }
                );
                assert_eq!(
                    crate::state::live_dp_reductions(&game, &reg, 1).len(),
                    usize::from(active)
                );
                crate::sim::Sim::new(&mut game, &reg, &[]).clear_expiring_buffs(6);
                assert_eq!(crate::effective_dp(&game, &reg, 1), 11000);
                assert!(game.dp_attribution.is_empty());
            }
        }
    }

    #[test]
    fn dp_immunity_scopes_new_reductions_without_silencing_positive_dp() {
        let reg = Registry::new(vec![&DP11K, crate::cards::card("BT13-099").unwrap()]);
        for immunity in [
            Immunity::DpReduction,
            Immunity::DpReductionByOpponentEffects,
        ] {
            for controller in [0, 1] {
                let mut game = Game::new();
                game.players[0].battle.push(bare_inst(1, &["T-DP11K"]));
                apply_dp_test_op(
                    &mut game,
                    &reg,
                    crate::OpData::GrantImmunity {
                        targets: vec![1],
                        immunity,
                        duration: crate::DurationData::ThisTurn,
                    },
                    0,
                );
                let report = apply_dp_test_op(
                    &mut game,
                    &reg,
                    crate::OpData::ModifyDp {
                        iid: 1,
                        delta: -2000,
                        duration: crate::DurationData::UntilNextTurn,
                    },
                    controller,
                );
                let barred = immunity == Immunity::DpReduction || controller == 1;
                assert_eq!(
                    report,
                    if barred {
                        crate::OpReportData::Failed
                    } else {
                        crate::OpReportData::Took
                    }
                );
                assert_eq!(
                    apply_dp_test_op(
                        &mut game,
                        &reg,
                        crate::OpData::ModifyDp {
                            iid: 1,
                            delta: 1000,
                            duration: crate::DurationData::UntilNextTurn,
                        },
                        controller
                    ),
                    crate::OpReportData::Took
                );
                assert_eq!(
                    crate::effective_dp(&game, &reg, 1),
                    if barred { 12000 } else { 10000 }
                );
                crate::sim::Sim::new(&mut game, &reg, &[]).clear_expiring_buffs(0);
                assert_eq!(crate::effective_dp(&game, &reg, 1), 10000);
                assert_eq!(crate::state::live_dp_reductions(&game, &reg, 1).len(), 1);
            }
        }
    }

    #[test]
    fn q3158_real_red_card_restores_dp_and_replays_its_choice() {
        let reg = Registry::new(vec![
            crate::cards::card("BT19-089").unwrap(),
            crate::cards::card("BT1-013").unwrap(),
            crate::cards::card("BT13-099").unwrap(),
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 6;
        game.next_iid = 10;
        game.players[0].battle.push(bare_inst(1, &["BT1-013"]));
        game.players[0].battle.push(bare_inst(2, &["BT1-013"]));
        game.players[0].hand.push("BT19-089".into());
        apply_dp_test_op(
            &mut game,
            &reg,
            crate::OpData::ModifyDp {
                iid: 1,
                delta: -2000,
                duration: crate::DurationData::UntilEndOfTurnCount(7),
            },
            1,
        );
        assert_eq!(crate::effective_dp(&game, &reg, 1), 3000);
        let mut engine = Engine::new(game, &reg);
        let mut step = engine.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut pauses = 0;
        for _ in 0..8 {
            if step != StepResult::AwaitDecision {
                break;
            }
            pauses += 1;
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
            step = engine.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(step, StepResult::Idle);
        assert!(pauses > 0);
        assert_eq!(crate::effective_dp(engine.committed(), &reg, 1), 5000);
        assert_eq!(crate::effective_dp(engine.committed(), &reg, 2), 5000);
        let mut result = engine.committed().clone();
        crate::sim::Sim::new(&mut result, &reg, &[]).clear_expiring_buffs(4);
        assert_eq!(crate::effective_dp(&result, &reg, 1), 5000);
        crate::sim::Sim::new(&mut result, &reg, &[]).clear_expiring_buffs(5);
        assert_eq!(crate::effective_dp(&result, &reg, 1), 3000);
        assert_eq!(crate::state::live_dp_reductions(&result, &reg, 1).len(), 1);
    }

    static DP_COST: CardDef = CardDef {
        number: "T-DP-COST",
        name: "Costmon",
        card_type: CardType::Digimon,
        dp: CardNumber::new(5000),
        level: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::ModifyDp {
                            iid: ctx.self_iid.clone().unwrap(),
                            delta: -2000,
                            duration: crate::DurationData::UntilNextTurn,
                        }],
                        |ctx, _| {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::GainMemory {
                                    player: ctx.controller,
                                    delta: 3,
                                },
                            ]))
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn a_dormant_dp_cost_does_not_pay_for_its_benefit() {
        let reg = Registry::new(vec![&DP_COST]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 5;
        game.next_iid = 10;
        let mut host = bare_inst(1, &["T-DP-COST"]);
        host.buffs.push(Buff::rule(
            BuffKind::Immune(Immunity::DpReduction),
            crate::DurationData::ThisTurn,
        ));
        game.players[0].battle.push(host);
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().memory, 5);
        assert_eq!(crate::effective_dp(engine.committed(), &reg, 1), 5000);
        let mut game = engine.committed().clone();
        crate::sim::Sim::new(&mut game, &reg, &[]).clear_expiring_buffs(4);
        assert_eq!(crate::effective_dp(&game, &reg, 1), 3000);
    }

    #[test]
    fn new_reduction_wakes_when_printed_dp_immunity_is_removed() {
        let reg = Registry::new(vec![
            &DP11K,
            crate::cards::card("EX1-073").unwrap(),
            crate::cards::card("BT13-099").unwrap(),
        ]);
        let mut game = Game::new();
        game.players[0]
            .battle
            .push(bare_inst(1, &["T-DP11K", "EX1-073"]));
        assert_eq!(
            apply_dp_test_op(
                &mut game,
                &reg,
                crate::OpData::ModifyDp {
                    iid: 1,
                    delta: -2000,
                    duration: crate::DurationData::UntilNextTurn,
                },
                1
            ),
            crate::OpReportData::Failed
        );
        assert_eq!(crate::effective_dp(&game, &reg, 1), 11000);
        apply_dp_test_op(
            &mut game,
            &reg,
            crate::OpData::DeDigivolve { iid: 1, max: 1 },
            1,
        );
        assert_eq!(crate::effective_dp(&game, &reg, 1), 9000);
        let active = crate::state::live_dp_reductions(&game, &reg, 1);
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].source, "BT13-099");
    }
    #[test]
    fn timed_aura_keeps_its_keyword_while_negative_dp_is_dormant() {
        let reg = Registry::new(vec![&DP11K, crate::cards::card("BT13-099").unwrap()]);
        for sourced in [false, true] {
            for immunity in [
                Immunity::DpReduction,
                Immunity::DpReductionByOpponentEffects,
            ] {
                let mut game = Game::new();
                game.players[0].battle.push(bare_inst(1, &["T-DP11K"]));
                let op = crate::OpData::AddTimedAura {
                    suspended: None,
                    recipient: None,
                    controller: 1,
                    dp: -2000,
                    keyword: Some(Kw::Blocker),
                    effect: None,
                    requires_keyword: None,
                    attack_unsuspended_scope: None,
                    restriction: None,
                    immunity: None,
                    max_digivolution_cards: None,
                    min_level: None,
                    max_level: None,
                    required_trait: None,
                    side: AuraSide::Opponent,
                    duration: crate::DurationData::UntilNextTurn,
                };
                let source = sourced.then(|| {
                    crate::sim::EffectSource::effect("BT13-099", crate::sim::BoxIdx::Effect(0))
                });
                crate::sim::Sim::new(&mut game, &reg, &[])
                    .apply_op(op, source, 1, 0)
                    .unwrap();
                apply_dp_test_op(
                    &mut game,
                    &reg,
                    crate::OpData::GrantImmunity {
                        targets: vec![1],
                        immunity,
                        duration: crate::DurationData::ThisTurn,
                    },
                    0,
                );
                let suppressed = sourced || immunity == Immunity::DpReduction;
                assert_eq!(
                    crate::effective_dp(&game, &reg, 1),
                    if suppressed { 11000 } else { 9000 }
                );
                assert!(
                    crate::collect_modifiers(&game, &reg, 1)
                        .contains(&Modifier::Keyword(Property::Blocker))
                );
                crate::sim::Sim::new(&mut game, &reg, &[]).clear_expiring_buffs(0);
                assert_eq!(crate::effective_dp(&game, &reg, 1), 9000);
                crate::sim::Sim::new(&mut game, &reg, &[]).clear_expiring_buffs(1);
                assert_eq!(crate::effective_dp(&game, &reg, 1), 11000);
                assert!(
                    !crate::collect_modifiers(&game, &reg, 1)
                        .contains(&Modifier::Keyword(Property::Blocker))
                );
            }
        }
    }
    #[test]
    fn real_original_dp_changes_bypass_dp_immunity_but_not_effect_immunity() {
        let reg = Registry::new(vec![
            crate::cards::card("BT1-105").unwrap(),
            crate::cards::card("BT11-043").unwrap(),
            crate::cards::card("EX1-073").unwrap(),
        ]);
        for card in ["BT1-105", "BT11-043"] {
            for generally_immune in [false, true] {
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.memory = 10;
                game.next_iid = 20;
                game.players[0].battle.push(bare_inst(2, &["BT11-043"]));
                game.players[0].hand.push(card.into());
                game.players[0].trash = vec!["BT11-043".into(); 3];
                let mut target = bare_inst(1, &["EX1-073"]);
                target.buffs.push(Buff::rule(
                    BuffKind::Dp(1000),
                    crate::DurationData::ThisTurn,
                ));
                if generally_immune {
                    target.buffs.push(Buff::rule(
                        BuffKind::Immune(Immunity::OpponentAllEffects),
                        crate::DurationData::ThisTurn,
                    ));
                }
                game.players[1].battle.push(target);
                let mut engine = Engine::new(game, &reg);
                let action = if card == "BT1-105" {
                    Action::UseOption {
                        player: 0,
                        hand_idx: 0,
                    }
                } else {
                    Action::PlayFromHand { player: 0, idx: 0 }
                };
                let mut step = engine.act(action);
                for _ in 0..8 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    step = engine.answer_choice(Answer::Iids(vec![1]));
                }
                assert_eq!(step, StepResult::Idle, "{card}");
                assert_eq!(
                    crate::effective_dp(engine.committed(), &reg, 1),
                    if generally_immune { 12000 } else { 4000 },
                    "{card}"
                );
                let mut result = engine.committed().clone();
                crate::sim::Sim::new(&mut result, &reg, &[]).clear_expiring_buffs(0);
                assert_eq!(
                    crate::effective_dp(&result, &reg, 1),
                    3000,
                    "{card}: immunity expired first"
                );
                if card == "BT11-043" {
                    assert!(crate::name_matches_is(&result, &reg, 1, "スカモン"));
                    assert_eq!(
                        crate::effective_colors(&result, &reg, 1),
                        vec![Color::White]
                    );
                }
                crate::sim::Sim::new(&mut result, &reg, &[]).clear_expiring_buffs(1);
                assert_eq!(
                    crate::effective_dp(&result, &reg, 1),
                    11000,
                    "{card}: override expired"
                );
            }
        }
    }

    // Mechanism-only fixtures grant to the other player to separate recipient turn from expiry controller.
    static TURN_GRANTER: CardDef = CardDef {
        number: "T-TURN-GRANTER",
        name: "Turn granter",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GrantImmunityDuring {
                            targets: vec![ctx.game.test_reference(1)],
                            immunity: Immunity::OpponentOptionEffects,
                            turn: TurnScope::OpponentTurn,
                            duration: crate::DurationData::UntilNextTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn delete_recipient(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(1),
        }]))
    }
    static TURN_DIGIMON: CardDef = CardDef {
        number: "T-TURN-DIGIMON",
        name: "Digimon fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_recipient(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    static TURN_TAMER: CardDef = CardDef {
        number: "T-TURN-TAMER",
        name: "Tamer fixture",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_recipient(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    static TURN_OPTION: CardDef = CardDef {
        number: "T-TURN-OPTION",
        name: "Option fixture",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_recipient(ctx),
        })],
        ..CardDef::EMPTY
    };

    #[test]
    fn public_grant_keeps_recipient_turn_source_category_and_expiry_separate() {
        use crate::card_deadline_test_support as witness;
        let reg = Registry::new(vec![
            &TURN_GRANTER,
            &TURN_DIGIMON,
            &TURN_TAMER,
            &TURN_OPTION,
            crate::cards::card("ST5-02").unwrap(),
            crate::cards::card("ST1-02").unwrap(),
            crate::cards::card("ST2-02").unwrap(),
            crate::cards::card("ST3-02").unwrap(),
            crate::cards::card("ST4-02").unwrap(),
        ]);
        for granter in [0, 1] {
            let owner = 1 - granter;
            for source in ["option", "digimon", "tamer"] {
                let mut game = witness::game(granter);
                game.memory = if granter == 0 { 10 } else { -10 };
                game.players[owner].battle = vec![witness::instance(1, &["ST5-02"])];
                game.players[granter].battle = vec![
                    witness::instance(2, &["T-TURN-GRANTER"]),
                    witness::instance(3, &["T-TURN-DIGIMON"]),
                    witness::instance(4, &["T-TURN-TAMER"]),
                ];
                game.players[granter].hand = vec!["T-TURN-OPTION".into(); 2];
                let mut engine = Engine::new(game, &reg);
                assert_eq!(
                    witness::act(&mut engine, &reg, Action::ActivateMain { iid: 2 }),
                    StepResult::Idle
                );
                let action = match source {
                    "option" => Action::UseOption {
                        player: granter,
                        hand_idx: 0,
                    },
                    "digimon" => Action::ActivateMain { iid: 3 },
                    _ => Action::ActivateMain { iid: 4 },
                };
                assert_eq!(witness::act(&mut engine, &reg, action), StepResult::Idle);
                assert_eq!(
                    engine.game().players[owner]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1),
                    source == "option"
                );
                if source != "option" {
                    continue;
                }
                assert_eq!(
                    witness::act(&mut engine, &reg, Action::Pass),
                    StepResult::Idle
                );
                assert_eq!(engine.game().turn, owner);
                assert!(
                    !crate::collect_modifiers(engine.game(), &reg, 1)
                        .contains(&Modifier::Immune(Immunity::OpponentOptionEffects))
                );
                assert_eq!(
                    engine.game().players[owner].battle[0].buffs().len(),
                    1,
                    "inactive is retained until the controller-relative deadline"
                );
                for viewer in [0, 1] {
                    let view = crate::player_view(engine.game(), viewer, &reg).unwrap();
                    let rows = &view.players[owner].battle[0].lasting_effects;
                    assert_eq!(rows.len(), 1);
                    assert!(matches!(
                        rows[0].state,
                        crate::view::InstanceEffectState::Inactive
                    ));
                    assert!(
                        rows[0]
                            .origin
                            .as_ref()
                            .is_some_and(|origin| origin.card == "T-TURN-GRANTER")
                    );
                }
                assert_eq!(
                    witness::act(&mut engine, &reg, Action::Pass),
                    StepResult::Idle
                );
                assert_eq!(engine.game().turn, granter);
                assert!(engine.game().players[owner].battle[0].buffs().is_empty());
                assert_eq!(
                    witness::act(
                        &mut engine,
                        &reg,
                        Action::UseOption {
                            player: granter,
                            hand_idx: 0
                        }
                    ),
                    StepResult::Idle
                );
                assert!(engine.game().players[owner].battle.is_empty());
            }
        }
    }

    #[test]
    fn inactive_grant_does_not_shift_dormant_contribution_ranges() {
        let reg = Registry::new(vec![crate::cards::card("ST5-02").unwrap()]);
        for owner in [0, 1] {
            let mut game = Game::new();
            let mut host = bare_inst(1, &["ST5-02"]);
            let expiry = crate::DurationData::Permanent;
            host.buffs.push(Buff::rule(
                BuffKind::ImmuneDuring {
                    immunity: Immunity::OpponentOptionEffects,
                    turn: TurnScope::OpponentTurn,
                },
                expiry,
            ));
            for (delta, source_types) in [
                (
                    -1000,
                    EffectTypeSet {
                        option: true,
                        ..EffectTypeSet::EMPTY
                    },
                ),
                (
                    2000,
                    EffectTypeSet {
                        digimon: true,
                        ..EffectTypeSet::EMPTY
                    },
                ),
            ] {
                host.buffs.push(Buff::from_effect(
                    BuffKind::Dp(delta),
                    expiry,
                    Some(crate::state::EffectProvenance {
                        granter: 1 - owner,
                        source_iid: None,
                        source_types,
                    }),
                ));
            }
            host.buffs.push(Buff::rule(
                BuffKind::Immune(Immunity::OpponentDigimonEffects),
                expiry,
            ));
            game.players[owner].battle.push(host);
            for turn in [owner, 1 - owner, owner] {
                game.turn = turn;
                let restored: Game =
                    serde_json::from_slice(&serde_json::to_vec(&game).unwrap()).unwrap();
                for g in [&game, &restored] {
                    assert_eq!(
                        crate::effective_dp(g, &reg, 1),
                        if turn == owner { 3000 } else { 4000 }
                    );
                    let mods = crate::collect_modifiers(g, &reg, 1);
                    assert!(
                        !mods.contains(&Modifier::Dp(2000)),
                        "the later Digimon grant stays dormant at the correct range"
                    );
                    assert_eq!(mods.contains(&Modifier::Dp(-1000)), turn == owner);
                }
            }
        }
    }

    #[test]
    fn legacy_unmarked_immunity_wire_shape_stays_loadable() {
        let old = serde_json::json!({"keyword_id": 0, "kind": {"Immune": "OpponentOptionEffects"}, "duration": "Permanent", "by_effect": null});
        let buff: Buff = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(serde_json::to_value(&buff).unwrap(), old);
        for owner in [0, 1] {
            for turn in [0, 1] {
                assert!(buff.active_on_turn(turn, owner));
            }
        }
        let old_op = serde_json::json!({"GrantImmunity":{"targets":[1],"immunity":"OpponentOptionEffects","duration":"Permanent"}});
        let op: crate::Op = crate::OpData::GrantImmunity {
            targets: vec![1],
            immunity: Immunity::OpponentOptionEffects,
            duration: crate::DurationData::Permanent,
        };
        assert_eq!(serde_json::to_value(op).unwrap(), old_op);
    }
}
